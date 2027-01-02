//! Layered HDR emissive + sumi-ink wuxia martial VFX, dynamic impact flash lighting,
//! pre-allocated bouncing fracture debris pool, and persistent painted aftermath floor decals.

use crate::{
    actors::{build_ring_mesh, m, sim_yaw_quat},
    loco_sota::{FootSurface, LocomotionStepEvent, StepEventKind},
    textures::ProceduralTextures,
};
use bevy::{
    asset::RenderAssetUsages,
    image::{
        ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler,
        ImageSamplerDescriptor,
    },
    light::NotShadowCaster,
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Extent3d, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
        TextureDimension, TextureFormat,
    },
    shader::ShaderRef,
};
use jianghu_core::WeaponClass;
use jianghu_sim::{
    BossTelegraphShape, CombatBeatKind, DecalKind, ParryPhase, SimVfxKind, SkillFieldKind,
    StrikePhase, SubstancePoolKind, WeaponFamily as SimWeaponFamily,
};
use jianghu_world::PropMaterial;
use rustc_hash::FxHashMap;

pub mod boss_signature_vfx;
mod ground;
pub(crate) mod reload;
pub(crate) mod trail;
pub(crate) use ground::GroundArea;

/// Effects with no stored Y share the active room floor or terrain beneath
/// the action. Pools with an explicit surface elevation keep their own Y.
pub(crate) fn field_floor(sim: &jianghu_sim::SimWorld, x_mm: i32, z_mm: i32) -> f32 {
    m(
        crate::actors::active_subterranean_floor_mm(sim).unwrap_or_else(|| {
            sim.scene
                .terrain_height_at(x_mm, z_mm, sim.player.elevation_mm + 1_500)
                .0
        }),
    )
}

#[derive(ShaderType, Clone, Debug)]
pub struct WuxiaVfxParams {
    pub core_hdr: Vec4,
    pub rim_color: Vec4,
    pub scroll_params: Vec4,
    pub shape_params: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct WuxiaVfxMaterial {
    #[uniform(0)]
    pub fx: WuxiaVfxParams,
}

impl Material for WuxiaVfxMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/wuxia_vfx.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}

/// Wave-21 FORMA (`MmflSP0Q3Yo`): Formalized 3-swatch Northern Song weapon-school palette.
/// - `core_hdr`: near-white incandescent forged-steel core (`> 1.25`) reserved strictly for outer ~12% leading edge.
/// - `mid_hue`: authentic elemental mid-body hue (zero garish neon/magenta!).
/// - `outer_wisp`: deep ink/charcoal-ash trailing wisp & contour anchoring value contrast.
/// - `light_tint`: normalized RGB tint driving the dynamic pooled VFX Core `PointLight`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormaWeaponPalette {
    pub core_hdr: [f32; 3],
    pub mid_hue: [f32; 3],
    pub outer_wisp: [f32; 3],
    pub light_tint: [f32; 3],
    pub core_width_frac: f32,
}

impl FormaWeaponPalette {
    #[must_use]
    pub const fn for_weapon_family(family: SimWeaponFamily) -> Self {
        match family {
            // Jian: white-hot silver core -> cool celadon-jade/ice-cyan mid -> deep ink-indigo wisps
            SimWeaponFamily::Jian => Self {
                core_hdr: [1.62, 1.72, 1.80],
                mid_hue: [0.22, 0.74, 0.78],
                outer_wisp: [0.035, 0.060, 0.135],
                light_tint: [0.42, 0.88, 0.92],
                core_width_frac: 0.12,
            },
            // Dadao: forged-white core -> hot vermilion-amber ember mid -> dark charcoal-ember ash wisps
            SimWeaponFamily::Dadao => Self {
                core_hdr: [1.88, 1.56, 1.18],
                mid_hue: [1.15, 0.48, 0.10],
                outer_wisp: [0.090, 0.040, 0.025],
                light_tint: [1.00, 0.52, 0.16],
                core_width_frac: 0.14,
            },
            // Qiang: needle-white core -> crisp azure-gold thrust streak -> fine wind filaments
            SimWeaponFamily::Qiang => Self {
                core_hdr: [1.80, 1.78, 1.58],
                mid_hue: [0.44, 0.72, 0.96],
                outer_wisp: [0.095, 0.135, 0.180],
                light_tint: [0.68, 0.84, 1.00],
                core_width_frac: 0.11,
            },
            // Tieshan: jade-silver razor rim -> Song malachite-emerald whirlwind -> deep pine-ink wisps
            SimWeaponFamily::Tieshan => Self {
                core_hdr: [1.54, 1.76, 1.56],
                mid_hue: [0.18, 0.78, 0.50],
                outer_wisp: [0.030, 0.090, 0.065],
                light_tint: [0.34, 0.92, 0.62],
                core_width_frac: 0.12,
            },
            // Tiegon: burnished bronze-white core -> antique bronze-ochre earth shock -> dark umber-dust wisps
            SimWeaponFamily::Tiegon => Self {
                core_hdr: [1.82, 1.66, 1.24],
                mid_hue: [0.94, 0.68, 0.24],
                outer_wisp: [0.110, 0.075, 0.035],
                light_tint: [0.98, 0.76, 0.34],
                core_width_frac: 0.14,
            },
            // Shuangbi: forged-white cinnabar glint -> Song cinnabar-crimson lacquer (G > B: zero magenta!) -> obsidian wisps
            SimWeaponFamily::Shuangbi => Self {
                core_hdr: [1.84, 1.46, 1.32],
                mid_hue: [0.94, 0.16, 0.14],
                outer_wisp: [0.100, 0.025, 0.022],
                light_tint: [0.98, 0.30, 0.22],
                core_width_frac: 0.11,
            },
            // Unarmed: warm golden-white core -> imperial amber-gold qi -> warm sumi-sepia wisps
            SimWeaponFamily::Unarmed => Self {
                core_hdr: [1.80, 1.72, 1.38],
                mid_hue: [0.96, 0.74, 0.26],
                outer_wisp: [0.140, 0.100, 0.040],
                light_tint: [1.00, 0.84, 0.42],
                core_width_frac: 0.13,
            },
        }
    }
}

/// Wave-21 FORMA (`MmflSP0Q3Yo`): Monotonic combo-beat escalation (`Light1 < Light2 < Light3 <= Heavy`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComboBeatVfxScale {
    /// Crescent ribbon wake span multiplier (`0.74` tight razor Light1 -> `1.22` swept Heavy).
    pub crescent_width_mul: f32,
    /// Outer ~12% HDR leading-edge core intensity multiplier.
    pub core_hdr_mul: f32,
    /// Mid-body qi/streak luminance & alpha multiplier.
    pub mid_body_mul: f32,
    /// Branching outer qi/wind tendril weight along outer rim (`forma_v < 0.22`).
    pub tendril_weight: f32,
    /// Dynamic VFX Core `PointLight` peak energy multiplier.
    pub light_energy_mul: f32,
    /// True for finisher/heavy beats launching a detached **"Tight Convex Front, Eroding Wispy Wake"** `剑气` arc!
    pub emits_sword_wave_arc: bool,
}

impl ComboBeatVfxScale {
    #[must_use]
    pub const fn for_beat(beat: CombatBeatKind) -> Self {
        match beat {
            CombatBeatKind::Light1 => Self {
                crescent_width_mul: 0.74,
                core_hdr_mul: 0.92,
                mid_body_mul: 0.76,
                tendril_weight: 0.16,
                light_energy_mul: 0.72,
                emits_sword_wave_arc: false,
            },
            CombatBeatKind::Light2 => Self {
                crescent_width_mul: 0.94,
                core_hdr_mul: 1.04,
                mid_body_mul: 0.94,
                tendril_weight: 0.56,
                light_energy_mul: 0.92,
                emits_sword_wave_arc: false,
            },
            CombatBeatKind::Light3 => Self {
                crescent_width_mul: 1.12,
                core_hdr_mul: 1.18,
                mid_body_mul: 1.12,
                tendril_weight: 0.92,
                light_energy_mul: 1.14,
                emits_sword_wave_arc: true,
            },
            CombatBeatKind::Heavy => Self {
                crescent_width_mul: 1.22,
                core_hdr_mul: 1.26,
                mid_body_mul: 1.20,
                tendril_weight: 1.00,
                light_energy_mul: 1.28,
                emits_sword_wave_arc: true,
            },
            CombatBeatKind::Lunge => Self {
                crescent_width_mul: 0.88,
                core_hdr_mul: 1.14,
                mid_body_mul: 0.98,
                tendril_weight: 0.72,
                light_energy_mul: 1.05,
                emits_sword_wave_arc: true,
            },
            CombatBeatKind::Riposte => Self {
                crescent_width_mul: 1.16,
                core_hdr_mul: 1.24,
                mid_body_mul: 1.15,
                tendril_weight: 0.96,
                light_energy_mul: 1.25,
                emits_sword_wave_arc: true,
            },
            CombatBeatKind::Ultimate => Self {
                crescent_width_mul: 1.25,
                core_hdr_mul: 1.30,
                mid_body_mul: 1.24,
                tendril_weight: 1.00,
                light_energy_mul: 1.35,
                emits_sword_wave_arc: true,
            },
        }
    }
}

/// Wave-21 FORMA Rule #3: Single pre-allocated zero-alloc transient VFX Core `PointLight` component.
/// Tracks active hero weapon-tip / clash impact world position, auto-tinted to the active weapon's
/// `mid_hue` swatch (`Anticipation ~15% -> ActiveStrike/ActiveDeflect/HitStop 100% -> FollowThrough
/// smooth exponential decay -> Idle 0.0`).
#[derive(Component, Clone, Debug, Default)]
pub struct FormaCombatCoreLight {
    pub current_norm: f32,
    pub last_active_pos: Vec3,
    pub clash_anchor_pos: Option<Vec3>,
    pub clash_age_s: f32,
    pub clash_duration_s: f32,
    pub last_weapon: SimWeaponFamily,
}

/// Pure input snapshot for [`eval_forma_core_light`].
#[derive(Clone, Copy, Debug)]
pub struct FormaCoreLightInput {
    pub weapon: SimWeaponFamily,
    pub beat: CombatBeatKind,
    pub strike_phase: StrikePhase,
    pub strike_progress_01: f32,
    pub parry_phase: ParryPhase,
    pub hitstop_ticks: u8,
    pub is_indoors: bool,
    pub clash_active_01: f32,
    pub prev_norm: f32,
    pub dt_s: f32,
}

/// Calibrated output of [`eval_forma_core_light`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormaCoreLightOutput {
    pub norm: f32,
    pub lumens: f32,
    pub range_m: f32,
    pub color_rgb: [f32; 3],
    pub visible: bool,
}

/// Evaluates the deterministic FORMA dynamic core `PointLight` intensity, physical lumens, range,
/// and weapon-school auto-tinted RGB (`Idle == 0.0`, `Anticipation ~15%`, `ActiveStrike / ActiveDeflect /
/// HitStop == 100%`, smooth exponential `FollowThrough` decay).
#[must_use]
pub fn eval_forma_core_light(input: FormaCoreLightInput) -> FormaCoreLightOutput {
    let palette = FormaWeaponPalette::for_weapon_family(input.weapon);
    let beat = ComboBeatVfxScale::for_beat(input.beat);
    let prog = input.strike_progress_01.clamp(0.0, 1.0);
    let dt = input.dt_s.max(0.0);

    let clash_norm = input.clash_active_01.clamp(0.0, 1.0);
    let is_parry_peak = matches!(
        input.parry_phase,
        ParryPhase::ActiveDeflect | ParryPhase::ParryRecoil
    );
    let is_hitstop = input.hitstop_ticks > 0;

    let norm = if is_hitstop || is_parry_peak || clash_norm > 0.72 {
        1.0
    } else {
        match input.strike_phase {
            StrikePhase::ActiveStrike => {
                // Explosive active strike peak (`0.88..1.00`, cresting cleanly at mid-arc!)
                let apex = (prog * std::f32::consts::PI).sin().max(0.0);
                (0.88 + 0.12 * apex).max(clash_norm)
            }
            StrikePhase::Anticipation => {
                // Coiled Anticipation charge glow (`~12%..18%`, centered cleanly on `~15%`)
                let s = prog * prog * (3.0 - 2.0 * prog);
                (0.11 + 0.08 * s).max(clash_norm * 0.85)
            }
            StrikePhase::FollowThrough => {
                // Smooth exponential FollowThrough decay (`1.0 -> ~0.015`)
                let exp_curve = (-prog * 4.2).exp();
                let dt_decay = if dt > 0.0 {
                    input.prev_norm * (-dt * 14.0).exp()
                } else {
                    exp_curve
                };
                exp_curve
                    .min(dt_decay.max(exp_curve * 0.75))
                    .max(clash_norm)
            }
            StrikePhase::CancelRecovery => {
                let decayed = if dt > 0.0 {
                    input.prev_norm * (-dt * 20.0).exp()
                } else {
                    0.0
                };
                decayed.max(clash_norm)
            }
            StrikePhase::None => {
                if clash_norm > 0.02 {
                    clash_norm
                } else if matches!(input.parry_phase, ParryPhase::RiposteWindow) {
                    0.16
                } else {
                    // Strict idle zeroing: ZERO idle scene pollution!
                    0.0
                }
            }
        }
    };

    let clean_norm = if norm < 0.008 {
        0.0
    } else {
        norm.clamp(0.0, 1.0)
    };
    let peak_cap = if input.is_indoors { 42_000.0 } else { 82_000.0 };
    let peak_lumens = (56_000.0 * beat.light_energy_mul).clamp(24_000.0, peak_cap);
    let lumens = if clean_norm <= 0.0 {
        0.0
    } else {
        peak_lumens * clean_norm
    };
    let base_range = if input.is_indoors { 5.4 } else { 7.6 };
    let range_m = (base_range * (0.72 + 0.28 * beat.light_energy_mul.min(1.25))).clamp(4.2, 9.2);

    // Auto-tint directly from weapon `mid_hue` (`light_tint`), blending a subtle forged-steel spark
    // on parry recoil / clash peak while preserving unmistakable weapon-school color identity!
    let steel_blend = if is_parry_peak || clash_norm > 0.65 {
        0.34
    } else {
        0.0
    };
    let steel = [1.0_f32, 0.90, 0.70];
    let color_rgb = [
        (palette.light_tint[0] * (1.0 - steel_blend) + steel[0] * steel_blend).clamp(0.05, 1.0),
        (palette.light_tint[1] * (1.0 - steel_blend) + steel[1] * steel_blend).clamp(0.05, 1.0),
        (palette.light_tint[2] * (1.0 - steel_blend) + steel[2] * steel_blend).clamp(0.05, 1.0),
    ];

    FormaCoreLightOutput {
        norm: clean_norm,
        lumens,
        range_m,
        color_rgb,
        visible: clean_norm > 0.0,
    }
}

/// Wave-16 (`W16-3`) + Wave-21 (`W21-2` FORMA): Uniform parameters for [`WuxiaBladeRibbonMaterial`]
/// (`wuxia_blade_ribbon.wesl`).
#[derive(ShaderType, Clone, Copy, Debug)]
pub struct WuxiaBladeRibbonParams {
    /// `rgb` = near-white forged-steel leading core linear HDR (outer ~12%), `a` = opacity multiplier (`0..1`).
    pub core_hdr: Vec4,
    /// `rgb` = weapon-school `mid_hue` linear HDR, `a` = normalized tip speed (`0..1`).
    pub body_hdr: Vec4,
    /// `rgb` = deep dark `outer_wisp` / sumi-ink calligraphy contour color, `a` = ink contour weight (`0..1`).
    pub rim_ink: Vec4,
    /// `x` = `sim_time`, `y` = optical-flow warp strength, `z` = UV scroll speed, `w` = erosion (`0..1`).
    pub flow_cfg: Vec4,
    /// `x` = soft_depth_fade_m, `y` = core_width (`0.10..0.16` outer leading band), `z` = fwidth_contour_px, `w` = `lake_return` span.
    pub style_cfg: Vec4,
    /// Wave-21 FORMA (`MmflSP0Q3Yo`):
    /// `x` = `outer_tendril_weight` (`0..1`), `y` = `inward_erosion_steepness` (`1.6..3.2`),
    /// `z` = `streak_detail_weight` (`0.55..1.0`), `w` = `beat_energy` (`0.72..1.35`).
    pub forma_cfg: Vec4,
}

impl WuxiaBladeRibbonParams {
    /// Per-weapon FORMA 3-swatch Northern Song blade-ribbon palette (default `Light2` baseline).
    #[must_use]
    pub fn for_weapon_class(class: WeaponClass) -> Self {
        Self::for_weapon_and_beat(
            SimWeaponFamily::from_weapon_class(class),
            CombatBeatKind::Light2,
        )
    }

    /// Per-weapon + combo-beat FORMA 3-swatch blade-ribbon parameters (`Light1 < Light2 < Light3 <= Heavy`).
    #[must_use]
    pub fn for_weapon_and_beat(family: SimWeaponFamily, beat: CombatBeatKind) -> Self {
        let pal = FormaWeaponPalette::for_weapon_family(family);
        let scale = ComboBeatVfxScale::for_beat(beat);
        let core = calibrate_vfx_hdr_rgb(
            [
                pal.core_hdr[0] * scale.core_hdr_mul,
                pal.core_hdr[1] * scale.core_hdr_mul,
                pal.core_hdr[2] * scale.core_hdr_mul,
            ],
            2.15,
        );
        let body = calibrate_vfx_hdr_rgb(
            [
                pal.mid_hue[0] * scale.mid_body_mul,
                pal.mid_hue[1] * scale.mid_body_mul,
                pal.mid_hue[2] * scale.mid_body_mul,
            ],
            1.35,
        );
        Self {
            core_hdr: Vec4::new(core[0], core[1], core[2], 0.86),
            body_hdr: Vec4::new(body[0], body[1], body[2], 0.72),
            rim_ink: Vec4::new(
                pal.outer_wisp[0],
                pal.outer_wisp[1],
                pal.outer_wisp[2],
                0.62,
            ),
            flow_cfg: Vec4::new(0.0, 0.11, 1.95, 0.0),
            style_cfg: Vec4::new(0.28, pal.core_width_frac, 1.55, 1.38),
            forma_cfg: Vec4::new(
                scale.tendril_weight,
                2.35 - (scale.crescent_width_mul - 0.74).clamp(0.0, 0.55) * 0.45,
                0.85,
                scale.light_energy_mul,
            ),
        }
    }

    /// Blends an optional skill spectral HDR tint gently into the weapon's base profile while
    /// preserving the forged-steel highlight & AgX ceiling.
    pub fn apply_skill_tint(&mut self, skill_hdr_rgb: [f32; 3], weight: f32) {
        let w = weight.clamp(0.0, 0.65);
        let cal = calibrate_vfx_hdr_rgb(skill_hdr_rgb, 1.65);
        let body = self
            .body_hdr
            .truncate()
            .lerp(Vec3::from_array(cal) * 0.72, w);
        let core = self
            .core_hdr
            .truncate()
            .lerp(Vec3::from_array(cal) * 1.15, w * 0.55);
        self.body_hdr = body.extend(self.body_hdr.w);
        self.core_hdr = core.extend(self.core_hdr.w);
    }
}

impl Default for WuxiaBladeRibbonParams {
    fn default() -> Self {
        Self::for_weapon_class(WeaponClass::Jian)
    }
}

/// Wave-16 (`W16-3`) + Wave-21 (`W21-2` FORMA): Universal Houdini-backed optical-flow & FORMA
/// 3-tier swept blade ribbon material (`rust/assets/shaders/wuxia_blade_ribbon.wesl`).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct WuxiaBladeRibbonMaterial {
    #[uniform(0)]
    pub ribbon: WuxiaBladeRibbonParams,
    #[texture(1)]
    #[sampler(2)]
    pub ink_flow_tex: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub flow_uv_tex: Handle<Image>,
    #[texture(5)]
    #[sampler(6)]
    pub forma_edge_streak_tex: Handle<Image>,
    #[texture(7)]
    #[sampler(8)]
    pub forma_qi_tendrils_tex: Handle<Image>,
}

impl Material for WuxiaBladeRibbonMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/wuxia_blade_ribbon.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// Wave-16 (`W16-3`) + Wave-21 (`W21-2` FORMA): Uniform parameters for [`WuxiaShockwaveRefractMaterial`]
/// (`wuxia_shockwave_refract.wesl`).
#[derive(ShaderType, Clone, Copy, Debug)]
pub struct WuxiaShockwaveRefractParams {
    /// `rgb` = primary shockwave / convex sword-wave leading core HDR, `a` = opacity (`0..1`).
    pub rim_hdr: Vec4,
    /// `rgb` = secondary chromatic dispersion / weapon `mid_hue` wake tint, `a` = radial chromatic UV split (`0.008..0.036`).
    pub chroma_hdr: Vec4,
    /// `x` = expansion/travel progress (`0..1`), `y` = ring thickness (`0.045..0.075`), `z` = refract strength, `w` = `sim_time`.
    pub wave_cfg: Vec4,
    /// `x` = soft_depth_fade_m, `y` = fresnel_power, `z` = heat_shimmer_freq, `w` = `lake_return` span.
    pub fade_cfg: Vec4,
    /// Wave-21 FORMA (`MmflSP0Q3Yo`):
    /// `x` = `arc_mode` (`0.0` radial Mach shock-ripple, `1.0` detached convex-front `剑气` crescent arc),
    /// `y` = `arc_half_angle_rad` (`~1.12..1.32`), `z` = `outer_tendril_weight` (`0..1`), `w` = `outer_wisp_darken` (`0..1`).
    pub forma_arc_cfg: Vec4,
}

impl Default for WuxiaShockwaveRefractParams {
    fn default() -> Self {
        Self {
            rim_hdr: Vec4::new(1.18, 1.32, 1.48, 0.32),
            chroma_hdr: Vec4::new(1.36, 0.86, 0.44, 0.018),
            wave_cfg: Vec4::new(0.25, 0.060, 0.62, 0.0),
            fade_cfg: Vec4::new(0.38, 2.2, 14.0, 1.24),
            forma_arc_cfg: Vec4::new(0.0, 1.18, 0.0, 0.65),
        }
    }
}

/// Wave-16 (`W16-3`) + Wave-21 (`W21-2` FORMA): Universal Houdini-backed air-refraction shockwave
/// & detached convex-front `剑气` arc material (`rust/assets/shaders/wuxia_shockwave_refract.wesl`).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct WuxiaShockwaveRefractMaterial {
    #[uniform(0)]
    pub shock: WuxiaShockwaveRefractParams,
    #[texture(1)]
    #[sampler(2)]
    pub refract_tex: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub arc_erosion_tex: Handle<Image>,
    #[texture(5)]
    #[sampler(6)]
    pub arc_tendrils_tex: Handle<Image>,
}

impl Material for WuxiaShockwaveRefractMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/wuxia_shockwave_refract.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// Tracked Houdini 22.0.508 Indie battle VFX asset relative paths (matching W16-2 `#913` & W21-1 `#1273`).
pub const BATTLE_BLADE_SLASH_INK_FLOW_REL: &str = "vfx/battle/blade_slash_ink_flow.png";
pub const BATTLE_BLADE_SLASH_FLOW_UV_REL: &str = "vfx/battle/blade_slash_flow_uv.png";
pub const BATTLE_QI_SHOCKWAVE_REFRACT_REL: &str = "vfx/battle/qi_shockwave_refract.png";
pub const BATTLE_FORMA_EDGE_STREAK_EROSION_REL: &str = "vfx/battle/forma_edge_streak_erosion.png";
pub const BATTLE_FORMA_QI_TENDRILS_ALPHA_REL: &str = "vfx/battle/forma_qi_tendrils_alpha.png";
pub const BATTLE_FORMA_ANAMORPHIC_CLASH_REL: &str = "vfx/battle/forma_anamorphic_clash.png";

/// Shared Houdini-or-procedural texture handles for [`WuxiaBladeRibbonMaterial`],
/// [`WuxiaShockwaveRefractMaterial`], and the FORMA anamorphic steel-clash flare pool
/// (zero `AssetLoadError`s on clean clones!).
#[derive(Resource, Clone, Debug)]
pub struct BattleShaderTextures {
    pub blade_ink_flow: Handle<Image>,
    pub blade_flow_uv: Handle<Image>,
    #[allow(dead_code)] // Consumed by Phase-2 `W16-6` shockwave emitters & tests.
    pub shockwave_refract: Handle<Image>,
    pub forma_edge_streak_erosion: Handle<Image>,
    pub forma_qi_tendrils_alpha: Handle<Image>,
    pub forma_anamorphic_clash: Handle<Image>,
    pub boss_jiansheng_bagua_mandala: Handle<Image>,
    pub boss_dugu_nine_break_slash: Handle<Image>,
    pub boss_domain_decals_atlas: Handle<Image>,
    pub boss_calligraphy_ink_telegraph: Handle<Image>,
    pub boss_cracked_earth_fissure: Handle<Image>,
    #[allow(dead_code)] // Telemetry flag inspected by Phase-2 `W16-6` & `W16-7`.
    pub using_baked_houdini: bool,
    #[allow(dead_code)]
    // True when all 3 Wave-21 FORMA Houdini 22 Copernicus maps loaded from disk.
    pub using_baked_forma: bool,
    #[allow(dead_code)]
    // True when all 3 Wave-22 Houdini 22 Boss-Style Copernicus maps loaded linearly from disk.
    pub using_baked_boss_styles: bool,
    #[allow(dead_code)]
    // True when both Wave-23 Contract-A Copernicus ground telegraph maps loaded linearly from disk.
    pub using_baked_boss_telegraph_maps: bool,
}

fn battle_vfx_sampler_descriptor(repeat_u: bool) -> ImageSamplerDescriptor {
    let addr_u = if repeat_u {
        ImageAddressMode::Repeat
    } else {
        ImageAddressMode::ClampToEdge
    };
    ImageSamplerDescriptor {
        address_mode_u: addr_u,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    }
}

fn configure_battle_vfx_sampler(img: &mut Image, repeat_u: bool) {
    img.sampler = ImageSampler::Descriptor(battle_vfx_sampler_descriptor(repeat_u));
}

/// Loads a linear (`is_srgb = false`) Houdini battle VFX texture with explicit wrap/filter sampler
/// settings so neutral `128/255 = 0.5` optical-flow & radial-refraction RG maps never suffer sRGB
/// gamma skew (`#920`) and FORMA U-tiling streak/tendril maps wrap seamlessly (`#1274`).
fn load_linear_battle_vfx_png(
    asset_server: &AssetServer,
    rel_path: &'static str,
    repeat_u: bool,
) -> Handle<Image> {
    asset_server
        .load_builder()
        .with_settings(move |s: &mut ImageLoaderSettings| {
            s.is_srgb = false;
            s.sampler = ImageSampler::Descriptor(battle_vfx_sampler_descriptor(repeat_u));
        })
        .load(rel_path)
}

/// Procedural clean-clone fallback matching `#913` `blade_slash_ink_flow.png` RGBA8 contract:
/// `R` = forged-steel leading core, `G` = billowing ink/qi filament density,
/// `B` = organic edge-erosion mask, `A` = smooth alpha falloff.
#[must_use]
pub fn build_fallback_blade_slash_ink_flow_image() -> Image {
    let (w, h) = (128u32, 64u32);
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let v = (y as f32 + 0.5) / h as f32; // 0 = hilt, 1 = tip
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32; // 0 = tail, 1 = leading blade edge
            let f1 =
                (u * 15.0 + v * 9.0 + (v * std::f32::consts::TAU).sin() * 1.4).sin() * 0.5 + 0.5;
            let f2 = (u * 29.0 - v * 17.0 + (u * 2.0 * std::f32::consts::TAU).cos() * 0.9).sin()
                * 0.5
                + 0.5;
            let brush = (0.62 * f1 + 0.38 * f2).clamp(0.0, 1.0);

            let tip_core = ((v - 0.55) / 0.40).clamp(0.0, 1.0);
            let lead_core = ((u - 0.62) / 0.36).clamp(0.0, 1.0);
            let r_core = (tip_core * 0.65 + lead_core * 0.80 * tip_core.max(0.35)).clamp(0.0, 1.0);

            let g_ink = (0.28 + 0.72 * brush * (0.40 + 0.60 * u)).clamp(0.0, 1.0);
            let b_erode = (0.18 + 0.82 * (brush * 0.65 + u * 0.35)).clamp(0.0, 1.0);
            let across_env = (v * std::f32::consts::PI).sin().max(0.0).powf(0.65);
            let along_env = u.powf(0.55) * (1.0 - ((u - 0.94) / 0.06).clamp(0.0, 1.0) * 0.25);
            let a_alpha = (across_env * along_env * (0.45 + 0.55 * brush)).clamp(0.0, 1.0);

            let idx = ((y * w + x) * 4) as usize;
            data[idx] = (r_core * 255.0).round() as u8;
            data[idx + 1] = (g_ink * 255.0).round() as u8;
            data[idx + 2] = (b_erode * 255.0).round() as u8;
            data[idx + 3] = (a_alpha * 255.0).round() as u8;
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    configure_battle_vfx_sampler(&mut img, false);
    img
}

/// Procedural clean-clone fallback matching `#913` `blade_slash_flow_uv.png` RGBA8 contract:
/// `RG` = optical flow centered at `0.5`, `B` = vorticity/curl detail, `A` = `1.0`.
#[must_use]
pub fn build_fallback_blade_slash_flow_uv_image() -> Image {
    let (w, h) = (64u32, 32u32);
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let v = (y as f32 + 0.5) / h as f32;
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32;
            // Flow sweeps backward along -U with gentle outward tip vortex curl along +V
            let vx = (-0.65 - 0.25 * (v * std::f32::consts::TAU).cos()).clamp(-1.0, 1.0);
            let vy = (0.35
                * (u * 2.0 * std::f32::consts::TAU + v * std::f32::consts::TAU).sin()
                * (v - 0.45))
                .clamp(-1.0, 1.0);
            let vort = (0.5 + 0.5 * (u * 18.84 + v * 9.42).sin()).clamp(0.0, 1.0);
            let idx = ((y * w + x) * 4) as usize;
            data[idx] = ((vx * 0.5 + 0.5) * 255.0).round() as u8;
            data[idx + 1] = ((vy * 0.5 + 0.5) * 255.0).round() as u8;
            data[idx + 2] = (vort * 255.0).round() as u8;
            data[idx + 3] = 255u8;
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    configure_battle_vfx_sampler(&mut img, true);
    img
}

/// Procedural clean-clone fallback matching `#913` `qi_shockwave_refract.png` RGBA8 contract:
/// `RG` = OpenGL radial refraction normal centered at `0.5`, `B` = shockwave rim mask, `A` = falloff.
#[must_use]
pub fn build_fallback_qi_shockwave_refract_image() -> Image {
    let size = 64u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        let ny = ((y as f32 + 0.5) / size as f32) * 2.0 - 1.0;
        for x in 0..size {
            let nx = ((x as f32 + 0.5) / size as f32) * 2.0 - 1.0;
            let r = nx.hypot(ny);
            let (rx, ry) = if r > 1e-4 {
                (nx / r, ny / r)
            } else {
                (0.0, 0.0)
            };
            // Smooth radial wave profile peaking around r = 0.68
            let d = (r - 0.68) / 0.18;
            let slope = (-d * (-0.5 * d * d).exp()).clamp(-1.0, 1.0);
            let rim = ((-0.5 * ((r - 0.72) / 0.085).powi(2)).exp()).clamp(0.0, 1.0);
            let falloff = (1.0 - ((r - 0.75) / 0.24).clamp(0.0, 1.0)).clamp(0.0, 1.0)
                * (r / 0.22).clamp(0.0, 1.0);
            let idx = ((y * size + x) * 4) as usize;
            data[idx] = ((rx * slope * 0.5 + 0.5) * 255.0).round() as u8;
            data[idx + 1] = ((ry * slope * 0.5 + 0.5) * 255.0).round() as u8;
            data[idx + 2] = (rim * 255.0).round() as u8;
            data[idx + 3] = (falloff * 255.0).round() as u8;
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    configure_battle_vfx_sampler(&mut img, false);
    img
}

/// Procedural clean-clone fallback matching `#1273` `forma_edge_streak_erosion.png` RGBA8 contract:
/// - `R`: razor-crisp leading-edge streak density (`V=0.0..0.15` taut bright leading edge -> rapid
///   jagged fibrous directional streak decay inward toward `V=1.0`, seamless U-tiling).
/// - `G`: multi-scale Worley/FBM erosion mask for smooth `smoothstep` rear dissolution of sword waves.
/// - `B`: high-frequency directional velocity streak filaments for slash interior energy.
/// - `A`: combined crisp leading-edge + eroding tail alpha envelope.
#[must_use]
pub fn build_fallback_forma_edge_streak_erosion_image() -> Image {
    let size = 128u32;
    let tau = std::f32::consts::TAU;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32; // 0 = outer leading edge, 1 = inward erosion tail
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            // Strictly periodic harmonics in U for seamless U-tiling!
            let s1 = (u * tau * 3.0 + (v * tau * 1.5).sin() * 0.9).sin() * 0.5 + 0.5;
            let s2 = (u * tau * 7.0 - v * 9.5 + (u * tau * 2.0).cos() * 0.8).sin() * 0.5 + 0.5;
            let s3 = (u * tau * 17.0 + v * 6.0).sin() * 0.5 + 0.5;
            let s4 = (u * tau * 29.0 - v * 14.0).cos() * 0.5 + 0.5;

            let jagged_offset = 0.045 * (s1 - 0.5) + 0.032 * (s2 - 0.5);
            let v_warped = (v + jagged_offset).clamp(0.0, 1.0);

            // R: razor-crisp leading edge in V = 0.0..0.15 decaying sharply inward
            let lead_rise = (v / 0.025).clamp(0.0, 1.0);
            let lead_ridge = (-((v_warped - 0.065) / 0.075).powi(2)).exp();
            let inward_fibers = (1.0 - v_warped).powf(2.6) * (0.45 + 0.55 * s3);
            let r_lead = (lead_rise * (lead_ridge * 0.95 + inward_fibers * 0.42)).clamp(0.0, 1.0);

            // G: multi-scale cellular/fibrous erosion mask
            let cell_a = ((u * tau * 5.0).sin() * (v * tau * 3.0).cos()).abs();
            let cell_b = ((u * tau * 11.0 + 1.2).cos() * (v * tau * 6.0 + 0.7).sin()).abs();
            let g_erode = (0.34 * s1 + 0.28 * s2 + 0.22 * (1.0 - cell_a) + 0.16 * (1.0 - cell_b))
                .clamp(0.0, 1.0);

            // B: high-frequency directional velocity streak filaments
            let b_streak = (0.42 * s3 + 0.36 * s4 + 0.22 * s2)
                .powf(1.25)
                .clamp(0.0, 1.0);

            // A: combined taut leading edge + steeply eroding inward alpha envelope
            let a_env = (lead_rise
                * (lead_ridge * 0.85 + (1.0 - v_warped).powf(1.9) * (0.35 + 0.65 * b_streak)))
                .clamp(0.0, 1.0);

            let idx = ((y * size + x) * 4) as usize;
            data[idx] = (r_lead * 255.0).round() as u8;
            data[idx + 1] = (g_erode * 255.0).round() as u8;
            data[idx + 2] = (b_streak * 255.0).round() as u8;
            data[idx + 3] = (a_env * 255.0).round() as u8;
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    configure_battle_vfx_sampler(&mut img, true);
    img
}

/// Procedural clean-clone fallback matching `#1273` `forma_qi_tendrils_alpha.png` RGBA8 contract:
/// high-frequency branching electric/qi filament tendrils (Worley-style ridge forks, seamless U-tiling)
/// concentrated along the outer rim (`V = 0.04..0.42`) for crisp silhouette breakup.
#[must_use]
pub fn build_fallback_forma_qi_tendrils_alpha_image() -> Image {
    let size = 128u32;
    let tau = std::f32::consts::TAU;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            // Curl-distorted periodic branching ridge forks (F2-F1 style sharp hairline ridges)
            let curl =
                0.06 * (u * tau * 4.0 + v * 7.0).sin() + 0.03 * (u * tau * 9.0 - v * 13.0).cos();
            let u_w = u + curl;
            let fork_a = (1.0 - ((u_w * tau * 6.0 + v * 11.0).sin()).abs()).powf(7.5);
            let fork_b = (1.0 - ((u_w * tau * 11.0 - v * 17.0 + 1.1).sin()).abs()).powf(9.0);
            let fork_c = (1.0 - ((u_w * tau * 19.0 + v * 9.0 - 0.7).cos()).abs()).powf(11.0);
            let raw_ridge = (fork_a * 0.75 + fork_b * 0.65 + fork_c * 0.45).clamp(0.0, 1.0);

            // Outer-rim band (`V = 0.03..0.48`, zero seam at V=0 and V=1)
            let rim_in = ((v - 0.02) / 0.06).clamp(0.0, 1.0);
            let rim_out = (1.0 - ((v - 0.14) / 0.44).clamp(0.0, 1.0)).powf(1.5);
            let val = (raw_ridge * rim_in * rim_out).clamp(0.0, 1.0);

            let byte = (val * 255.0).round() as u8;
            let idx = ((y * size + x) * 4) as usize;
            data[idx] = byte;
            data[idx + 1] = byte;
            data[idx + 2] = byte;
            data[idx + 3] = byte;
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    configure_battle_vfx_sampler(&mut img, true);
    img
}

/// Procedural clean-clone fallback matching `#1273` `forma_anamorphic_clash.png` RGBA8 contract:
/// razor-sharp horizontal anamorphic steel-clash flare cross + tight radial forged-steel spark
/// needles with strict `0` black border falloff (zero rectangular quad clipping!).
#[must_use]
pub fn build_fallback_forma_anamorphic_clash_image() -> Image {
    let size = 128u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        let dy = ((y as f32 + 0.5) / size as f32) * 2.0 - 1.0;
        for x in 0..size {
            let dx = ((x as f32 + 0.5) / size as f32) * 2.0 - 1.0;
            let r = dx.hypot(dy);
            let edge_fade = (1.0 - ((r - 0.72) / 0.22).clamp(0.0, 1.0)).powf(2.0);
            let box_fade =
                (1.0 - ((dx.abs().max(dy.abs()) - 0.80) / 0.14).clamp(0.0, 1.0)).powf(2.0);
            let border = edge_fade * box_fade;

            // 1. Razor-sharp horizontal anamorphic steel-clash streak
            let h_core = (-(dy * dy) / 0.0011).exp() * (-(dx.abs()) / 0.38).exp();
            let h_halo = (-(dy * dy) / 0.0055).exp() * (-(dx.abs()) / 0.52).exp() * 0.42;

            // 2. Crisp short vertical steel cross-glint (NOT a round dandelion blob!)
            let v_glint = (-(dx * dx) / 0.0016).exp() * (-(dy.abs()) / 0.18).exp() * 0.78;

            // 3. Tight pin-point white-hot impact nucleus
            let nucleus = (-(r * r) / 0.0045).exp() * 0.95;

            // 4. 10 razor-thin radial forged-steel spark needles
            let ang = dy.atan2(dx);
            let needles_a = (ang * 5.0 + 0.35).cos().abs().powf(34.0);
            let needles_b = (ang * 7.0 - 0.92).cos().abs().powf(42.0);
            let needle_radial =
                (-(r - 0.30).powi(2) / 0.065).exp() * ((r - 0.06) / 0.10).clamp(0.0, 1.0);
            let sparks = (needles_a * 0.75 + needles_b * 0.55) * needle_radial * 0.85;

            let intensity =
                ((h_core + h_halo + v_glint + nucleus + sparks) * border).clamp(0.0, 1.0);
            // White-hot horizontal core + warm forged-steel gold spark wings (zero orange puffball!)
            let core_frac = ((h_core + nucleus + v_glint * 0.7) * border).clamp(0.0, 1.0);
            let r_ch = intensity;
            let g_ch = intensity * (0.76 + 0.24 * core_frac);
            let b_ch = intensity * (0.48 + 0.52 * core_frac);

            let idx = ((y * size + x) * 4) as usize;
            data[idx] = (r_ch * 255.0).round() as u8;
            data[idx + 1] = (g_ch * 255.0).round() as u8;
            data[idx + 2] = (b_ch * 255.0).round() as u8;
            data[idx + 3] = (intensity * 255.0).round() as u8;
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    configure_battle_vfx_sampler(&mut img, false);
    img
}

impl BattleShaderTextures {
    /// Loads tracked Houdini 22.0.508 battle VFX & Wave-21 FORMA textures when present on disk,
    /// falling back deterministically per-map to calibrated procedural RGBA8 images with zero
    /// `AssetLoadError`s on clean clones!
    pub fn load_or_fallback(
        asset_server: Option<&AssetServer>,
        images: &mut Assets<Image>,
    ) -> Self {
        let assets_root = crate::ktx2_runtime::active_asset_root();
        let disk_ok = [
            BATTLE_BLADE_SLASH_INK_FLOW_REL,
            BATTLE_BLADE_SLASH_FLOW_UV_REL,
            BATTLE_QI_SHOCKWAVE_REFRACT_REL,
        ]
        .iter()
        .all(|rel| assets_root.join(rel).is_file());

        let (blade_ink_flow, blade_flow_uv, shockwave_refract, using_baked_houdini) =
            if disk_ok && let Some(server) = asset_server {
                (
                    load_linear_battle_vfx_png(server, BATTLE_BLADE_SLASH_INK_FLOW_REL, false),
                    load_linear_battle_vfx_png(server, BATTLE_BLADE_SLASH_FLOW_UV_REL, true),
                    load_linear_battle_vfx_png(server, BATTLE_QI_SHOCKWAVE_REFRACT_REL, false),
                    true,
                )
            } else {
                (
                    images.add(build_fallback_blade_slash_ink_flow_image()),
                    images.add(build_fallback_blade_slash_flow_uv_image()),
                    images.add(build_fallback_qi_shockwave_refract_image()),
                    false,
                )
            };

        let mut load_or_fb =
            |rel: &'static str, repeat_u: bool, fb: fn() -> Image| -> (Handle<Image>, bool) {
                if assets_root.join(rel).is_file()
                    && let Some(server) = asset_server
                {
                    (load_linear_battle_vfx_png(server, rel, repeat_u), true)
                } else {
                    (images.add(fb()), false)
                }
            };

        let (forma_edge_streak_erosion, forma_streak_disk) = load_or_fb(
            BATTLE_FORMA_EDGE_STREAK_EROSION_REL,
            true,
            build_fallback_forma_edge_streak_erosion_image,
        );
        let (forma_qi_tendrils_alpha, forma_tendril_disk) = load_or_fb(
            BATTLE_FORMA_QI_TENDRILS_ALPHA_REL,
            true,
            build_fallback_forma_qi_tendrils_alpha_image,
        );
        let (forma_anamorphic_clash, forma_clash_disk) = load_or_fb(
            BATTLE_FORMA_ANAMORPHIC_CLASH_REL,
            false,
            build_fallback_forma_anamorphic_clash_image,
        );
        let (boss_jiansheng_bagua_mandala, boss_bagua_disk) = load_or_fb(
            boss_signature_vfx::BOSS_JIANSHENG_BAGUA_MANDALA_REL,
            false,
            boss_signature_vfx::build_fallback_jiansheng_bagua_mandala_image,
        );
        let (boss_dugu_nine_break_slash, boss_dugu_disk) = load_or_fb(
            boss_signature_vfx::BOSS_DUGU_NINE_BREAK_SLASH_REL,
            false,
            boss_signature_vfx::build_fallback_dugu_nine_break_slash_image,
        );
        let (boss_domain_decals_atlas, boss_atlas_disk) = load_or_fb(
            boss_signature_vfx::BOSS_DOMAIN_DECALS_ATLAS_REL,
            false,
            boss_signature_vfx::build_fallback_boss_domain_decals_atlas_image,
        );
        let (boss_calligraphy_ink_telegraph, boss_ink_tg_disk) = load_or_fb(
            boss_signature_vfx::BOSS_CALLIGRAPHY_INK_TELEGRAPH_REL,
            false,
            boss_signature_vfx::build_fallback_calligraphy_ink_telegraph_image,
        );
        let (boss_cracked_earth_fissure, boss_fissure_tg_disk) = load_or_fb(
            boss_signature_vfx::BOSS_CRACKED_EARTH_FISSURE_REL,
            false,
            boss_signature_vfx::build_fallback_cracked_earth_fissure_image,
        );

        Self {
            blade_ink_flow,
            blade_flow_uv,
            shockwave_refract,
            forma_edge_streak_erosion,
            forma_qi_tendrils_alpha,
            forma_anamorphic_clash,
            boss_jiansheng_bagua_mandala,
            boss_dugu_nine_break_slash,
            boss_domain_decals_atlas,
            boss_calligraphy_ink_telegraph,
            boss_cracked_earth_fissure,
            using_baked_houdini,
            using_baked_forma: forma_streak_disk && forma_tendril_disk && forma_clash_disk,
            using_baked_boss_styles: boss_bagua_disk && boss_dugu_disk && boss_atlas_disk,
            using_baked_boss_telegraph_maps: boss_ink_tg_disk && boss_fissure_tg_disk,
        }
    }
}

/// Per-frame battle, evade, ribbon, and Houdini VFX telemetry row emitted to
/// `battle_telemetry.jsonl` and audited by `tools/qa/battle_vfx_audit.py`.
///
/// Field names match `tools/qa/battle_vfx_audit.py` verbatim so Phase-2 tracks
/// (`W16-5` actors/motion graph, `W16-6` Houdini VFX/foley, `W16-7` showcase/track_qa)
/// share one strongly-typed ECS contract without file overlap.
#[allow(dead_code)]
#[derive(Resource, Clone, Debug, serde::Serialize)]
pub struct BattleTelemetrySample {
    pub frame: u32,
    pub tick: u64,
    pub weapon_family: &'static str,
    pub strike_phase: &'static str,
    pub evade_dir: &'static str,
    pub evade_phase: &'static str,
    pub parry_phase: &'static str,
    pub static_scissor_lock: bool,
    pub blade_tip_ang_vel_dps: f32,
    pub hitstop_ticks: u16,
    pub hitstop_ms: f32,
    pub hitstop_active: bool,
    pub target_hit_react: &'static str,
    pub target_hit_react_frames: u32,
    pub instant_corpse_teleports: u32,
    pub frozen_apose_boss_hits: u32,
    pub ribbon_subsamples_per_frame: u32,
    pub active_ribbon_emitters: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vfx_onset_latency_frames: Option<u32>,
    pub houdini_vfx_events_count: u64,
    pub max_joint_pop_deg: f32,
    pub foot_ground_gap_mm: f32,
    /// Wave-20 (`W20-2`, `#1214`/`#1215`): Honest post-`BattleMotionGraph` geometric pelvis yaw (`deg`).
    #[serde(default)]
    pub pelvis_yaw_deg: f32,
    /// Wave-20 (`W20-2`, `#1214`/`#1215`): Honest post-`BattleMotionGraph` geometric thorax yaw (`deg`).
    #[serde(default)]
    pub thorax_yaw_deg: f32,
    /// Wave-20 (`W20-2`, `#1214`/`#1215`): Measured forward strike lunge / step-in excursion (`m`).
    #[serde(default)]
    pub lunge_disp_m: f32,
    /// Wave-20 (`W20-2`, `#1214`/`#1215`): Peak geometric L/R elbow flexion (`deg`) post-combat IK.
    #[serde(default)]
    pub elbow_flex_deg: f32,
    /// Wave-24 (`M132`) Contract C: Protagonist shoulder pitch excursion (`deg`).
    #[serde(default)]
    pub shoulder_pitch_deg: f32,
    /// Wave-24 (`M132`) Contract C: Protagonist shoulder lateral abduction excursion (`deg`).
    #[serde(default)]
    pub shoulder_abd_deg: f32,
    /// Wave-24 (`M132`) Contract C: Protagonist peak 3-axis clavicle elevation/protraction (`deg`).
    #[serde(default)]
    pub clavicle_elev_deg: f32,
    /// Wave-24 (`M132`) Contract C: Protagonist thoracic forward flexion/extension pitch (`deg`).
    #[serde(default)]
    pub spine_pitch_deg: f32,
    /// Wave-24 (`M132`) Contract C: Protagonist thoracic lateral roll/bank (`deg`).
    #[serde(default)]
    pub spine_roll_deg: f32,
    /// Wave-24 (`M132`) Contract C: Protagonist pelvis lateral roll (`deg`).
    #[serde(default)]
    pub pelvis_roll_deg: f32,
    /// Wave-24 (`M132`) Contract C: Protagonist vertical pelvis drop below standing rest (`m`).
    #[serde(default)]
    pub pelvis_drop_m: f32,
    /// Wave-24 (`M132`) Contract C: Protagonist peak hip flexion (`deg`).
    #[serde(default)]
    pub hip_flex_deg: f32,
    /// Wave-24 (`M132`) Contract C: Protagonist distal wrist whip snap angle (`deg`).
    #[serde(default)]
    pub wrist_whip_deg: f32,
    /// Wave-24 (`M132`) Contract C: Protagonist left elbow geometric flexion (`deg`).
    #[serde(default)]
    pub l_elbow_flex_deg: f32,
    /// Wave-24 (`M132`) Contract C: Protagonist right elbow geometric flexion (`deg`).
    #[serde(default)]
    pub r_elbow_flex_deg: f32,
    /// Wave-24 (`M132`) Contract C: Protagonist asymmetric off-hand counterbalance angle (`deg`).
    #[serde(default)]
    pub offhand_counter_deg: f32,
    /// Wave-24 (`M132`) Contract C: Nearest engaged boss thoracic twist excursion (`deg`).
    #[serde(default)]
    pub boss_spine_twist_deg: f32,
    /// Wave-24 (`M132`) Contract C: Nearest engaged boss vertical pelvis travel (`m`, +drop / -pounce rise).
    #[serde(default)]
    pub boss_pelvis_drop_m: f32,
    /// Wave-24 (`M132`) Contract C: Nearest engaged boss peak shoulder excursion (`deg`).
    #[serde(default)]
    pub boss_shoulder_exc_deg: f32,
    /// Wave-24 (`M132`) Contract C: Nearest engaged boss peak knee flexion (`deg`).
    #[serde(default)]
    pub boss_knee_flex_deg: f32,
}

/// Compact zero-allocation Wave-24 (`M132`) Contract C combat ROM reading bundle published by
/// `BattleMotionGraph` from the final post-slew 25-bone `WorldSkeletonPose`.
#[derive(Clone, Copy, Debug, Default)]
pub struct BattleRomTelemetry {
    pub shoulder_pitch_deg: f32,
    pub shoulder_abd_deg: f32,
    pub clavicle_elev_deg: f32,
    pub spine_pitch_deg: f32,
    pub spine_roll_deg: f32,
    pub pelvis_roll_deg: f32,
    pub pelvis_drop_m: f32,
    pub hip_flex_deg: f32,
    pub wrist_whip_deg: f32,
    pub l_elbow_flex_deg: f32,
    pub r_elbow_flex_deg: f32,
    pub offhand_counter_deg: f32,
    pub shoulder_exc_deg: f32,
}

impl Default for BattleTelemetrySample {
    fn default() -> Self {
        Self {
            frame: 0,
            tick: 0,
            weapon_family: "unarmed",
            strike_phase: "none",
            evade_dir: "none",
            evade_phase: "none",
            parry_phase: "none",
            static_scissor_lock: false,
            blade_tip_ang_vel_dps: 0.0,
            hitstop_ticks: 0,
            hitstop_ms: 0.0,
            hitstop_active: false,
            target_hit_react: "none",
            target_hit_react_frames: 0,
            instant_corpse_teleports: 0,
            frozen_apose_boss_hits: 0,
            ribbon_subsamples_per_frame: 0,
            active_ribbon_emitters: 0,
            vfx_onset_latency_frames: None,
            houdini_vfx_events_count: 0,
            max_joint_pop_deg: 0.0,
            foot_ground_gap_mm: 0.0,
            pelvis_yaw_deg: 0.0,
            thorax_yaw_deg: 0.0,
            lunge_disp_m: 0.0,
            elbow_flex_deg: 0.0,
            shoulder_pitch_deg: 0.0,
            shoulder_abd_deg: 0.0,
            clavicle_elev_deg: 0.0,
            spine_pitch_deg: 0.0,
            spine_roll_deg: 0.0,
            pelvis_roll_deg: 0.0,
            pelvis_drop_m: 0.0,
            hip_flex_deg: 0.0,
            wrist_whip_deg: 0.0,
            l_elbow_flex_deg: 0.0,
            r_elbow_flex_deg: 0.0,
            offhand_counter_deg: 0.0,
            boss_spine_twist_deg: 0.0,
            boss_pelvis_drop_m: 0.0,
            boss_shoulder_exc_deg: 0.0,
            boss_knee_flex_deg: 0.0,
        }
    }
}

/// Shared Wave-16 (`M124`) Phase-2 ECS telemetry bus bridging `W16-5` (`BattleMotionGraph`),
/// `W16-3` (`vfx/trail.rs`), `W16-6` (`sota_vfx` Houdini VFX), and `W16-7` (`track_qa.rs`).
#[allow(dead_code)]
#[derive(Resource, Clone, Debug, Default)]
pub struct BattleTelemetryBus {
    pub latest: BattleTelemetrySample,
    pub vfx_events_emitted: u64,
    pub max_vfx_onset_latency_frames: u32,
    pub hitstop_events: u32,
    pub target_react_frames: u32,
    pub last_updated_frame: u32,
}

#[allow(dead_code)]
impl BattleTelemetryBus {
    /// Resets per-frame transient counters at the start of a simulation/capture frame while
    /// preserving cumulative capture counters (`vfx_events_emitted`, `hitstop_events`, etc.).
    pub fn begin_frame(&mut self, frame: u32, tick: u64) {
        self.last_updated_frame = frame;
        self.latest.frame = frame;
        self.latest.tick = tick;
        self.latest.vfx_onset_latency_frames = None;
        self.latest.instant_corpse_teleports = 0;
        self.latest.frozen_apose_boss_hits = 0;
        self.latest.houdini_vfx_events_count = self.vfx_events_emitted;
        self.latest.pelvis_yaw_deg = 0.0;
        self.latest.thorax_yaw_deg = 0.0;
        self.latest.lunge_disp_m = 0.0;
        self.latest.elbow_flex_deg = 0.0;
        self.latest.shoulder_pitch_deg = 0.0;
        self.latest.shoulder_abd_deg = 0.0;
        self.latest.clavicle_elev_deg = 0.0;
        self.latest.spine_pitch_deg = 0.0;
        self.latest.spine_roll_deg = 0.0;
        self.latest.pelvis_roll_deg = 0.0;
        self.latest.pelvis_drop_m = 0.0;
        self.latest.hip_flex_deg = 0.0;
        self.latest.wrist_whip_deg = 0.0;
        self.latest.l_elbow_flex_deg = 0.0;
        self.latest.r_elbow_flex_deg = 0.0;
        self.latest.offhand_counter_deg = 0.0;
        self.latest.boss_spine_twist_deg = 0.0;
        self.latest.boss_pelvis_drop_m = 0.0;
        self.latest.boss_shoulder_exc_deg = 0.0;
        self.latest.boss_knee_flex_deg = 0.0;
    }

    /// Publishes per-frame combat motion, directional evade, parry, hitstop, target reaction,
    /// and `loco_sota <-> battle` continuity readings from `BattleMotionGraph` (`W16-5`).
    #[allow(clippy::too_many_arguments)]
    pub fn record_motion_sample(
        &mut self,
        weapon_family: &'static str,
        strike_phase: &'static str,
        evade_dir: &'static str,
        evade_phase: &'static str,
        parry_phase: &'static str,
        static_scissor_lock: bool,
        blade_tip_ang_vel_dps: f32,
        hitstop_ticks: u16,
        target_hit_react: &'static str,
        target_hit_react_frames: u32,
        max_joint_pop_deg: f32,
        foot_ground_gap_mm: f32,
    ) {
        let was_hitstop = self.latest.hitstop_active;
        let hitstop_active = hitstop_ticks > 0;
        if hitstop_active && !was_hitstop {
            self.hitstop_events = self.hitstop_events.saturating_add(1);
        }
        if target_hit_react != "none" && !target_hit_react.is_empty() {
            self.target_react_frames = self.target_react_frames.saturating_add(1);
        }
        self.latest.weapon_family = weapon_family;
        self.latest.strike_phase = strike_phase;
        self.latest.evade_dir = evade_dir;
        self.latest.evade_phase = evade_phase;
        self.latest.parry_phase = parry_phase;
        self.latest.static_scissor_lock = static_scissor_lock;
        self.latest.blade_tip_ang_vel_dps = if blade_tip_ang_vel_dps.is_finite() {
            blade_tip_ang_vel_dps.abs()
        } else {
            0.0
        };
        self.latest.hitstop_ticks = hitstop_ticks;
        self.latest.hitstop_ms = f32::from(hitstop_ticks) * (1000.0 / 60.0);
        self.latest.hitstop_active = hitstop_active;
        self.latest.target_hit_react = target_hit_react;
        self.latest.target_hit_react_frames = target_hit_react_frames;
        self.latest.max_joint_pop_deg = if max_joint_pop_deg.is_finite() {
            max_joint_pop_deg.abs()
        } else {
            0.0
        };
        self.latest.foot_ground_gap_mm = if foot_ground_gap_mm.is_finite() {
            foot_ground_gap_mm.abs()
        } else {
            0.0
        };
        self.latest.houdini_vfx_events_count = self.vfx_events_emitted;
    }

    /// Wave-20 (`W20-2`, `#1214`/`#1215`): Records honest post-`BattleMotionGraph` geometric
    /// pelvis/thorax commitment, forward step-in lunge excursion, and live elbow flexion so
    /// `combat_athletics_audit.py` measures true combat kinematics rather than stale pre-combat idle!
    pub fn record_post_combat_pose(
        &mut self,
        pelvis_yaw_deg: f32,
        thorax_yaw_deg: f32,
        lunge_disp_m: f32,
        elbow_flex_deg: f32,
    ) {
        self.latest.pelvis_yaw_deg = if pelvis_yaw_deg.is_finite() {
            pelvis_yaw_deg
        } else {
            0.0
        };
        self.latest.thorax_yaw_deg = if thorax_yaw_deg.is_finite() {
            thorax_yaw_deg
        } else {
            0.0
        };
        self.latest.lunge_disp_m = if lunge_disp_m.is_finite() {
            lunge_disp_m.max(0.0)
        } else {
            0.0
        };
        self.latest.elbow_flex_deg = if elbow_flex_deg.is_finite() {
            elbow_flex_deg.clamp(0.0, 160.0)
        } else {
            0.0
        };
    }

    /// Wave-24 (`M132`) Contract C: Publishes honest post-solve protagonist combat ROM metrics.
    pub fn record_w24_rom_sample(&mut self, rom: BattleRomTelemetry) {
        let fin = |v: f32| if v.is_finite() { v } else { 0.0 };
        self.latest.shoulder_pitch_deg = fin(rom.shoulder_pitch_deg).clamp(-180.0, 180.0);
        self.latest.shoulder_abd_deg = fin(rom.shoulder_abd_deg).clamp(0.0, 180.0);
        self.latest.clavicle_elev_deg = fin(rom.clavicle_elev_deg).clamp(-45.0, 45.0);
        self.latest.spine_pitch_deg = fin(rom.spine_pitch_deg).clamp(-90.0, 90.0);
        self.latest.spine_roll_deg = fin(rom.spine_roll_deg).clamp(-90.0, 90.0);
        self.latest.pelvis_roll_deg = fin(rom.pelvis_roll_deg).clamp(-90.0, 90.0);
        self.latest.pelvis_drop_m = fin(rom.pelvis_drop_m).clamp(-0.65, 0.75);
        self.latest.hip_flex_deg = fin(rom.hip_flex_deg).clamp(0.0, 155.0);
        self.latest.wrist_whip_deg = fin(rom.wrist_whip_deg).clamp(0.0, 120.0);
        self.latest.l_elbow_flex_deg = fin(rom.l_elbow_flex_deg).clamp(0.0, 160.0);
        self.latest.r_elbow_flex_deg = fin(rom.r_elbow_flex_deg).clamp(0.0, 160.0);
        self.latest.offhand_counter_deg = fin(rom.offhand_counter_deg).clamp(0.0, 180.0);
    }

    /// Wave-24 (`M132`) Contract C: Publishes nearest active boss full-body ROM metrics.
    pub fn record_w24_boss_rom(
        &mut self,
        boss_spine_twist_deg: f32,
        boss_pelvis_drop_m: f32,
        boss_shoulder_exc_deg: f32,
        boss_knee_flex_deg: f32,
    ) {
        let fin = |v: f32| if v.is_finite() { v } else { 0.0 };
        self.latest.boss_spine_twist_deg = fin(boss_spine_twist_deg).abs().clamp(0.0, 180.0);
        self.latest.boss_pelvis_drop_m = fin(boss_pelvis_drop_m).clamp(-0.65, 0.75);
        self.latest.boss_shoulder_exc_deg = fin(boss_shoulder_exc_deg).clamp(0.0, 180.0);
        self.latest.boss_knee_flex_deg = fin(boss_knee_flex_deg).clamp(0.0, 160.0);
    }

    /// Publishes per-frame 4× Hermite blade ribbon sub-sample span count (`W16-3`/`W16-6`).
    pub fn record_ribbon_sample(&mut self, subsamples_per_frame: u32, active_emitters: u32) {
        self.latest.ribbon_subsamples_per_frame = subsamples_per_frame;
        self.latest.active_ribbon_emitters = active_emitters;
    }

    /// Records a Houdini 22 battle VFX emission and its frame onset latency (`<= 2` frames target).
    pub fn record_vfx_emission(&mut self, onset_latency_frames: u32) {
        self.vfx_events_emitted = self.vfx_events_emitted.saturating_add(1);
        self.max_vfx_onset_latency_frames =
            self.max_vfx_onset_latency_frames.max(onset_latency_frames);
        self.latest.vfx_onset_latency_frames = Some(
            self.latest
                .vfx_onset_latency_frames
                .map_or(onset_latency_frames, |prev| prev.max(onset_latency_frames)),
        );
        self.latest.houdini_vfx_events_count = self.vfx_events_emitted;
    }

    /// Records non-tautological combat visual anomalies (instant 1-frame corpse snap or frozen A-pose boss hit).
    pub fn record_anomaly(&mut self, instant_corpse_teleport: bool, frozen_apose_boss_hit: bool) {
        if instant_corpse_teleport {
            self.latest.instant_corpse_teleports =
                self.latest.instant_corpse_teleports.saturating_add(1);
        }
        if frozen_apose_boss_hit {
            self.latest.frozen_apose_boss_hits =
                self.latest.frozen_apose_boss_hits.saturating_add(1);
        }
    }

    /// Produces a serialized-ready per-frame snapshot for `track_qa.rs` (`battle_telemetry.jsonl`).
    #[must_use]
    pub fn snapshot_for_frame(&self, frame: u32, tick: u64) -> BattleTelemetrySample {
        let mut s = self.latest.clone();
        s.frame = frame;
        s.tick = tick;
        s.houdini_vfx_events_count = self.vfx_events_emitted;
        s
    }
}

#[derive(Component)]
pub struct AnimatedWuxiaMat {
    pub handle: Handle<WuxiaVfxMaterial>,
    pub age: f32,
    pub lifetime: f32,
    pub base_cut: f32,
}

#[derive(Clone, Copy)]
pub enum VfxMotion {
    BladeSweep {
        spin_speed: f32,
        forward_speed: f32,
        yaw_rad: f32,
    },
    WhirlSpin {
        spin_speed: f32,
        start_s: f32,
        end_s: f32,
    },
    BurstExpand {
        start_s: f32,
        end_s: f32,
        rise_speed: f32,
    },
    ThunderColumn {
        base_r: f32,
    },
    FrostErupt {
        final_scale: f32,
    },
    PierceBeam,
    FadeGhost,
    /// M20 `丐帮 · 天下无狗` articulated 3D ground-breaching roaring spirit dragon segment!
    DragonSurge {
        center: Vec3,
        orbit_angle: f32,
        seg_idx: u8,
        radial_span: f32,
        arch_height: f32,
        base_scale: f32,
        start_delay: f32,
    },
    /// M21 `武当星宿 · 北斗神兽天象阵` towering translucent 3D celestial mythic guardian rising over the star chart!
    MythicAscend {
        base_pos: Vec3,
        yaw_rad: f32,
    },
    /// M21 `大理天龙 · 中冲剑` high-caliber horizontal Qi bazooka beam corridor expanding & dissipating!
    BazookaHold,
}

#[derive(Component)]
pub struct ActiveVfx {
    pub age: f32,
    pub lifetime: f32,
    pub motion: VfxMotion,
}

#[derive(Component)]
pub struct FlashPointLight {
    pub age: f32,
    pub lifetime: f32,
    pub peak_intensity: f32,
}

#[derive(Component)]
pub struct DebrisSlot {
    pub idx: usize,
}

/// Pre-allocated zero-churn concentric sole puddle-ripple ring slot (`W15-6A`).
#[derive(Component)]
pub struct SoleRippleEntity(pub usize);

pub const MAX_SOLE_RIPPLES: usize = 16;

/// Pre-allocated zero-churn Wave-24 (`M132`) blue-celadon spectral perfect-dodge afterimage echo.
#[derive(Component)]
pub struct SpectralDodgeEchoEntity {
    pub idx: usize,
    pub mat: Handle<WuxiaVfxMaterial>,
}

/// Fixed bounded capacity for pre-allocated spectral dodge afterimage echoes (`NotShadowCaster`).
pub const MAX_SPECTRAL_DODGE_ECHOES: usize = 8;
/// Strict Wave-25 HDR luminance ceiling for spectral dodge echoes (pure blue-celadon, 0% magenta).
pub const SPECTRAL_DODGE_ECHO_MAX_HDR: f32 = 1.25;
/// Base linear HDR color (`(R, G, B, alpha)`) for blue-celadon spectral afterimage echoes
/// (`<= 1.25` HDR, `alpha = 0.24` translucent mist veil, `0%` magenta).
pub const SPECTRAL_DODGE_ECHO_CORE_HDR: Vec4 = Vec4::new(0.18, 0.92, 1.18, 0.24);
/// Deep pine-ink shadow silhouette rim for crisp readability against bright Song plazas.
pub const SPECTRAL_DODGE_ECHO_RIM_COLOR: Vec4 = Vec4::new(0.02, 0.12, 0.16, 0.18);
/// Rearward offset (`m`) placing spectral dodge echoes strictly behind dodge velocity so they
/// NEVER intersect the Hero's legs, shins, or robe hem (`V3 6.75s`).
pub const SPECTRAL_DODGE_ECHO_REAR_OFFSET_M: f32 = 0.55;
/// `wuxia_vfx.wesl` Mode 7 (`Soft Fresnel Ink-Ribbon Translucent Qi Veil`, hollow center `0.04`).
pub const SPECTRAL_DODGE_ECHO_SHADER_MODE: f32 = 7.0;

/// Computes the world-space rear trail offset (`-0.55 m` behind active evade velocity / direction)
/// so spectral dodge echoes never overlap Hero's legs or shin geometry.
#[must_use]
pub fn compute_dodge_echo_rear_offset(
    vel_x_mm: i32,
    vel_z_mm: i32,
    yaw_u16: u16,
    evade_dir: jianghu_sim::combat_style::EvadeDirection,
) -> Vec3 {
    let vel_xz = Vec3::new(m(vel_x_mm), 0.0, m(vel_z_mm));
    let travel_dir = if vel_xz.length_squared() > 0.04 {
        vel_xz.normalize()
    } else {
        let yaw = crate::actors::sim_yaw_rad(yaw_u16);
        let fwd = Vec3::new(yaw.cos(), 0.0, -yaw.sin()).normalize_or(Vec3::X);
        let right = Vec3::new(-fwd.z, 0.0, fwd.x);
        match evade_dir {
            jianghu_sim::combat_style::EvadeDirection::Forward => fwd,
            jianghu_sim::combat_style::EvadeDirection::Backward => -fwd,
            jianghu_sim::combat_style::EvadeDirection::Left => -right,
            jianghu_sim::combat_style::EvadeDirection::Right => right,
        }
    };
    -travel_dir * SPECTRAL_DODGE_ECHO_REAR_OFFSET_M
}

/// Smooth C1 Hermite ease-in + C2 quintic ease-out VFX opacity/scale envelope (`W25-2` `#1507`):
/// guarantees `env(0) = 0`, `env'(0) = 0`, `env(ease_in) = 1`, `env'(ease_in) = 0`, `env(1) = 0`,
/// and `env'(1) = 0` so pooled VFX spawns and despawns flow like liquid ink with ZERO instant pops!
#[inline]
#[must_use]
pub fn c1_vfx_envelope(u: f32, ease_in_frac: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    let ei = ease_in_frac.clamp(0.05, 0.45);
    if u < ei {
        let t = u / ei;
        t * t * (3.0 - 2.0 * t)
    } else {
        let t = ((u - ei) / (1.0 - ei)).clamp(0.0, 1.0);
        let inv = 1.0 - t;
        inv * inv * inv * (1.0 + 3.0 * t + 6.0 * t * t)
    }
}

/// Wave-25 (`W25-2`): Strict water-surface predicate gating live water-splash & puddle bursts
/// exclusively to standing water (`FootSurface::Water`) — zero splashes on dry timber/stone!
#[inline]
#[must_use]
pub(crate) const fn is_water_surface(surface: FootSurface) -> bool {
    matches!(surface, FootSurface::Water)
}

/// Returns `true` whenever a Legend Boss or Mountain Trial Grandmaster is in a calm showcase
/// portrait beat (`attack_cd_ticks >= BOSS_PORTRAIT_POSE_CD_THRESHOLD`), suppressing stray
/// combat VFX, lightning streaks, telegraphs, and afterimage trails cleanly.
#[must_use]
pub(crate) fn is_boss_portrait_active(sim: &jianghu_sim::SimWorld) -> bool {
    let thr = crate::showcase::BOSS_PORTRAIT_POSE_CD_THRESHOLD;
    sim.wuxia_gauntlet
        .bosses
        .iter()
        .any(|b| b.engaged && b.hp > 0 && b.attack_cd_ticks >= thr)
        || sim
            .mountain_trials
            .bosses
            .iter()
            .any(|b| b.sparring_active && b.hp > 0 && b.attack_cd_ticks >= thr)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SpectralDodgeEchoSlot {
    pub active: bool,
    pub pos: Vec3,
    pub yaw: f32,
    pub bank_rad: f32,
    pub pitch_rad: f32,
    pub crouch_m: f32,
    pub age: f32,
    pub lifetime: f32,
}

/// Zero-allocation pre-allocated GPU pool of sleek blue-celadon spectral dodge afterimage echoes
/// (`W24-3`, *Phantom Blade Zero* `1:50` low trailing-blade evade afterimage).
#[derive(Resource, Clone, Debug)]
pub struct SpectralDodgeEchoPool {
    pub slots: [SpectralDodgeEchoSlot; MAX_SPECTRAL_DODGE_ECHOES],
    pub cursor: usize,
    pub emit_cooldown_s: f32,
    pub total_emitted: u64,
}

impl Default for SpectralDodgeEchoPool {
    fn default() -> Self {
        Self::new()
    }
}

impl SpectralDodgeEchoPool {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            slots: [SpectralDodgeEchoSlot {
                active: false,
                pos: Vec3::ZERO,
                yaw: 0.0,
                bank_rad: 0.0,
                pitch_rad: 0.0,
                crouch_m: 0.0,
                age: 0.0,
                lifetime: 0.28,
            }; MAX_SPECTRAL_DODGE_ECHOES],
            cursor: 0,
            emit_cooldown_s: 0.0,
            total_emitted: 0,
        }
    }

    /// Emits one blue-celadon spectral afterimage echo at the combatant's crouched evade pose.
    pub fn emit(
        &mut self,
        pos: Vec3,
        yaw: f32,
        bank_rad: f32,
        pitch_rad: f32,
        crouch_m: f32,
    ) -> usize {
        let idx = self.cursor % MAX_SPECTRAL_DODGE_ECHOES;
        self.cursor = self.cursor.wrapping_add(1);
        self.slots[idx] = SpectralDodgeEchoSlot {
            active: true,
            pos,
            yaw,
            bank_rad: bank_rad.clamp(-0.65, 0.65),
            pitch_rad: pitch_rad.clamp(-0.55, 0.75),
            crouch_m: crouch_m.clamp(0.0, 0.36),
            age: 0.0,
            lifetime: 0.28,
        };
        self.total_emitted = self.total_emitted.saturating_add(1);
        idx
    }

    /// Advances active spectral echoes and emits new trailing silhouettes during Hero evades
    /// (`EvadePhase::Launch | EvadePhase::Glide`). Zero heap allocations!
    pub fn step_for_sim(&mut self, sim: &jianghu_sim::SimWorld, dt: f32) {
        if dt > 0.0 {
            self.emit_cooldown_s = (self.emit_cooldown_s - dt).max(0.0);
            for slot in &mut self.slots {
                if !slot.active {
                    continue;
                }
                slot.age += dt;
                if slot.age >= slot.lifetime {
                    slot.active = false;
                }
            }
        }
        let st = &sim.player.combat_style_state;
        let emitting = matches!(
            st.evade_phase,
            jianghu_sim::combat_style::EvadePhase::Launch
                | jianghu_sim::combat_style::EvadePhase::Glide
        );
        if !emitting {
            self.emit_cooldown_s = 0.0;
            return;
        }
        if self.emit_cooldown_s <= 0.0 {
            let p = &sim.player;
            let rear_off =
                compute_dodge_echo_rear_offset(p.vel_x_mm, p.vel_z_mm, p.yaw_u16, st.evade_dir);
            let pos = Vec3::new(
                m(p.x_mm) + rear_off.x,
                crate::actors::resolve_player_render_base_y_m(sim),
                m(p.z_mm) + rear_off.z,
            );
            let yaw = crate::actors::sim_yaw_rad(p.yaw_u16) + std::f32::consts::FRAC_PI_2;
            let (bank_rad, pitch_rad) = match st.evade_dir {
                jianghu_sim::combat_style::EvadeDirection::Left => (-0.42, 0.28),
                jianghu_sim::combat_style::EvadeDirection::Right => (0.42, 0.28),
                jianghu_sim::combat_style::EvadeDirection::Forward => (0.0, 0.42),
                jianghu_sim::combat_style::EvadeDirection::Backward => (0.0, -0.24),
            };
            let crouch_m = if st.evade_phase == jianghu_sim::combat_style::EvadePhase::Glide {
                0.26
            } else {
                0.22
            };
            self.emit(pos, yaw, bank_rad, pitch_rad, crouch_m);
            self.emit_cooldown_s = 0.044;
        }
    }
}

/// Builds a smooth 12-segment sleek martial silhouette & curved ink-mist veil mesh
/// (created ONCE during `init_vfx`, zero runtime allocations!) rendered with `wuxia_vfx.wesl`
/// Mode `7.0` Fresnel hollow-core translucency — zero jagged 4-sided crystal facets (`V3 6.75s`)!
fn build_spectral_dodge_echo_mesh() -> Mesh {
    // 1. Smooth 12-segment organic cloak/mist silhouette shell (6 vertical rings x 12 radial segs).
    let rings: &[(f32, f32, f32, f32)] = &[
        // (y_m, half_w_x, depth_z, z_shift_m)
        (0.24, 0.24, 0.16, -0.18),
        (0.56, 0.21, 0.14, -0.12),
        (0.90, 0.23, 0.15, -0.04),
        (1.20, 0.21, 0.13, 0.02),
        (1.42, 0.14, 0.10, 0.04),
        (1.58, 0.06, 0.06, 0.05),
    ];
    let segs = 12usize;
    let ring_verts = rings.len() * (segs + 1);
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(ring_verts + 18);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(ring_verts + 18);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(ring_verts + 18);
    let mut indices: Vec<u32> = Vec::with_capacity((rings.len() - 1) * segs * 6 + 48);

    for (r_idx, &(y, rx, rz, z_off)) in rings.iter().enumerate() {
        let v = r_idx as f32 / (rings.len() - 1) as f32;
        for s in 0..=segs {
            let a = (s as f32 / segs as f32) * std::f32::consts::TAU;
            let (sa, ca) = a.sin_cos();
            let p = [sa * rx, y, ca * rz + z_off];
            let n = Vec3::new(sa * rz, 0.12 * rx, ca * rx).normalize_or(Vec3::Z);
            positions.push(p);
            normals.push(n.to_array());
            uvs.push([s as f32 / segs as f32, v]);
        }
    }
    let stride = (segs + 1) as u32;
    for r in 0..(rings.len() as u32 - 1) {
        for s in 0..segs as u32 {
            let a = r * stride + s;
            let b = a + 1;
            let c = (r + 1) * stride + s;
            let d = c + 1;
            indices.extend_from_slice(&[a, b, d, a, d, c]);
        }
    }

    // 2. Smooth multi-station curved trailing ink-mist ribbon streaming behind the cloak (-Z).
    let base = positions.len() as u32;
    let ribbon_steps = 8usize;
    for k in 0..=ribbon_steps {
        let u = k as f32 / ribbon_steps as f32;
        let z = -0.14 - u * 0.92;
        let x_curve = -0.14 - (u * std::f32::consts::FRAC_PI_2).sin() * 0.18;
        let y_mid = 0.78 - u * 0.14 + (u * std::f32::consts::PI).sin() * 0.05;
        let half_h = 0.14 * (1.0 - u * 0.65);
        let n = Vec3::new(0.85, 0.42, 0.30).normalize();
        positions.push([x_curve, y_mid - half_h, z]);
        normals.push(n.to_array());
        uvs.push([u, 0.15]);
        positions.push([x_curve + 0.04, y_mid + half_h, z]);
        normals.push(n.to_array());
        uvs.push([u, 0.85]);
    }
    for k in 0..ribbon_steps as u32 {
        let a = base + k * 2;
        let b = a + 1;
        let c = a + 2;
        let d = a + 3;
        indices.extend_from_slice(&[a, c, d, a, d, b]);
    }

    let mut mesh = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(bevy::mesh::Indices::U32(indices));
    mesh
}

#[derive(Clone, Copy, Debug, Default)]
struct SoleRippleState {
    active: bool,
    pos: Vec3,
    age: f32,
    lifetime: f32,
    start_radius: f32,
    end_radius: f32,
    yaw: f32,
}

/// Zero-churn pool of restrained ground-flat concentric water ripple rings (`W15-6A`),
/// triggered strictly at `LocomotionStepEvent::world_pos` on `Water` or rain-slicked `Stone`.
#[derive(Resource, Clone, Debug)]
pub struct SoleRipplePool {
    slots: Vec<SoleRippleState>,
    cursor: usize,
    last_vfx_frame_seq: u64,
    pub total_emitted: u64,
}

impl Default for SoleRipplePool {
    fn default() -> Self {
        Self::new()
    }
}

impl SoleRipplePool {
    #[must_use]
    pub fn new() -> Self {
        Self {
            slots: vec![SoleRippleState::default(); MAX_SOLE_RIPPLES],
            cursor: 0,
            last_vfx_frame_seq: 0,
            total_emitted: 0,
        }
    }

    /// Returns `true` only when live gameplay allows rain-slicked non-water stone puddle splashes.
    /// Wave-25 (`W25-2`): Strictly returns `false` in live gameplay so water-spray, foam, and
    /// puddle ripple bursts fire EXCLUSIVELY on `FootSurface::Water` (zero stray white splashes
    /// on wooden tavern floors or dry plaza cobblestones in `V4 12.5s/16.0s/18.5s`!).
    #[inline]
    #[must_use]
    pub fn is_rain_wet_surface(sim: &jianghu_sim::SimWorld) -> bool {
        let _ = sim;
        false
    }

    /// Emits restrained concentric ripple ring(s) strictly at `ev.world_pos` if policy allows.
    pub fn emit_for_step(&mut self, ev: &LocomotionStepEvent, is_rain_wet: bool) -> usize {
        let decision = classify_locomotion_step_vfx(ev, is_rain_wet);
        if !decision.emit_ripple || !ev.world_pos.is_finite() {
            return 0;
        }
        let ring_count = if ev.surface == FootSurface::Water
            && matches!(
                ev.kind,
                StepEventKind::HeelStrike | StepEventKind::PivotScuff
            ) {
            2
        } else {
            1
        };
        let mut spawned = 0usize;
        for r in 0..ring_count {
            let idx = self.cursor % self.slots.len();
            self.cursor = self.cursor.wrapping_add(1);
            let scale_boost = 0.80 + 0.45 * decision.intensity + r as f32 * 0.14;
            let start_r = 0.085 + r as f32 * 0.035;
            let end_r = (0.28 + 0.16 * scale_boost).clamp(0.24, 0.54);
            let life = (0.44 + 0.16 * decision.intensity + r as f32 * 0.09).clamp(0.36, 0.68);
            self.slots[idx] = SoleRippleState {
                active: true,
                pos: Vec3::new(
                    ev.world_pos.x,
                    ev.world_pos.y + 0.016 + r as f32 * 0.002,
                    ev.world_pos.z,
                ),
                age: r as f32 * 0.04,
                lifetime: life,
                start_radius: start_r,
                end_radius: end_r,
                yaw: (ev.tick as f32 * 0.73 + r as f32 * 1.57) % std::f32::consts::TAU,
            };
            self.total_emitted = self.total_emitted.saturating_add(1);
            spawned += 1;
        }
        spawned
    }

    #[cfg(test)]
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.slots.iter().filter(|s| s.active).count()
    }

    #[cfg(test)]
    pub(crate) fn active_positions(&self) -> Vec<Vec3> {
        self.slots
            .iter()
            .filter(|s| s.active)
            .map(|s| s.pos)
            .collect()
    }
}

/// Shared emission policy deciding restrained sole dust puffs vs subtle puddle ripples (`W15-6A`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocomotionStepVfxDecision {
    pub emit_dust: bool,
    pub emit_ripple: bool,
    pub intensity: f32,
}

#[must_use]
pub fn classify_locomotion_step_vfx(
    ev: &LocomotionStepEvent,
    is_rain_wet: bool,
) -> LocomotionStepVfxDecision {
    let speed = if ev.impact_speed_mps.is_finite() {
        ev.impact_speed_mps.max(0.0)
    } else {
        0.0
    };
    let speed_norm = ((speed - 1.2) / 4.8).clamp(0.0, 1.0);
    match ev.surface {
        FootSurface::Water => {
            let intensity = match ev.kind {
                StepEventKind::HeelStrike => (0.50 + 0.50 * speed_norm).clamp(0.35, 1.0),
                StepEventKind::PivotScuff => (0.62 + 0.38 * speed_norm).clamp(0.45, 1.0),
                StepEventKind::ToeOff => (0.30 + 0.35 * speed_norm).clamp(0.25, 0.70),
            };
            LocomotionStepVfxDecision {
                emit_dust: false,
                emit_ripple: true,
                intensity,
            }
        }
        FootSurface::Stone if is_rain_wet => {
            let emit_ripple = matches!(
                ev.kind,
                StepEventKind::HeelStrike | StepEventKind::PivotScuff
            ) || speed >= 3.2;
            let intensity = if emit_ripple {
                (0.34 + 0.48 * speed_norm).clamp(0.28, 0.85)
            } else {
                0.0
            };
            LocomotionStepVfxDecision {
                emit_dust: false,
                emit_ripple,
                intensity,
            }
        }
        FootSurface::Dirt => {
            let (emit_dust, intensity) = match ev.kind {
                StepEventKind::PivotScuff => (true, (0.62 + 0.38 * speed_norm).clamp(0.55, 1.0)),
                StepEventKind::HeelStrike if speed >= 2.0 => {
                    (true, (0.36 + 0.64 * speed_norm).clamp(0.35, 1.0))
                }
                StepEventKind::ToeOff if speed >= 3.4 => {
                    (true, (0.28 + 0.48 * speed_norm).clamp(0.28, 0.78))
                }
                _ => (false, 0.0),
            };
            LocomotionStepVfxDecision {
                emit_dust,
                emit_ripple: false,
                intensity,
            }
        }
        FootSurface::Stone => {
            let (emit_dust, intensity) = match ev.kind {
                StepEventKind::PivotScuff => (true, (0.48 + 0.40 * speed_norm).clamp(0.42, 0.90)),
                StepEventKind::HeelStrike if speed >= 3.2 => {
                    (true, (0.32 + 0.54 * speed_norm).clamp(0.30, 0.86))
                }
                StepEventKind::ToeOff if speed >= 4.6 => {
                    (true, (0.26 + 0.36 * speed_norm).clamp(0.25, 0.64))
                }
                _ => (false, 0.0),
            };
            LocomotionStepVfxDecision {
                emit_dust,
                emit_ripple: false,
                intensity,
            }
        }
        FootSurface::Grass => {
            let emit_dust = ev.kind == StepEventKind::PivotScuff && speed >= 2.8;
            LocomotionStepVfxDecision {
                emit_dust,
                emit_ripple: false,
                intensity: if emit_dust {
                    (0.30 + 0.30 * speed_norm).clamp(0.28, 0.60)
                } else {
                    0.0
                },
            }
        }
        FootSurface::Timber => LocomotionStepVfxDecision {
            emit_dust: false,
            emit_ripple: false,
            intensity: 0.0,
        },
    }
}

#[derive(Component)]
pub struct BossTelegraphSlot {
    pub idx: usize,
    pub mat: Handle<WuxiaVfxMaterial>,
}

/// M21 `丐帮 · 飞龙在天` persistent orbiting 3D Chinese golden-crimson dragon illusion sentry segment!
#[derive(Component)]
pub struct FeilongOrbitSentry {
    pub dragon_idx: u8,
    pub seg_idx: u8,
    pub base_scale: f32,
}

#[derive(Component)]
pub struct SkillFieldVisual {
    pub kind: SkillFieldKind,
    pub radius: f32,
    pub base_y: f32,
}

pub type SpawnedPoolEntry = (
    Entity,
    SubstancePoolKind,
    Handle<WuxiaVfxMaterial>,
    Option<Handle<WuxiaVfxMaterial>>,
);

#[cfg_attr(test, derive(Default))]
#[derive(Resource)]
pub struct VfxAssets {
    pub crescent_ink: Handle<Mesh>,
    pub crescent_slim: Handle<Mesh>,
    pub crossed_card: Handle<Mesh>,
    pub open_beam_tube: Handle<Mesh>,
    pub ring_thin: Handle<Mesh>,
    pub ring_razor: Handle<Mesh>,
    pub ring_thick: Handle<Mesh>,
    pub cube: Handle<Mesh>,
    pub cyl: Handle<Mesh>,
    pub cone: Handle<Mesh>,
    pub sphere: Handle<Mesh>,
    pub decal_quad: Handle<Mesh>,
    pub ink_mat: Handle<StandardMaterial>,
    pub ink_splash_mat: Handle<StandardMaterial>,
    pub scorch_blast_mat: Handle<StandardMaterial>,
    pub molten_crack_mat: Handle<StandardMaterial>,
    pub white_hot_mat: Handle<StandardMaterial>,
    pub bagua_jade_mat: Handle<StandardMaterial>,
    pub bagua_gold_mat: Handle<StandardMaterial>,
    pub bagua_fire_mat: Handle<StandardMaterial>,
    pub bagua_thunder_mat: Handle<StandardMaterial>,
    pub flame_plume_mat: Handle<StandardMaterial>,
    pub frost_shard_mat: Handle<StandardMaterial>,
    pub aura_flare_gold_mat: Handle<StandardMaterial>,
    pub debris_mats: [Handle<StandardMaterial>; 9],
    pub ember_mat: Handle<StandardMaterial>,
    pub decal_mats: FxHashMap<u8, Handle<StandardMaterial>>,
    pub spawned_decals: FxHashMap<u32, Entity>,
    pub spawned_fields: FxHashMap<u32, Entity>,
    /// M33 sculpted Blender 5.3 Mythic Azure Spirit Dragon (`盘云应龙`) + M77/M79 sculpted ultimates.
    pub glb_spirit_dragon: Handle<WorldAsset>,
    pub glb_m77_tianxia_earth_dragon: Handle<WorldAsset>,
    pub glb_m77_beidou_mythic_guardian: Handle<WorldAsset>,
    pub glb_m79_golden_buddha_bell: Handle<WorldAsset>,
    pub glb_m79_frost_crystal_lotus: Handle<WorldAsset>,
    pub glb_m79_jade_flying_sword: Handle<WorldAsset>,
    #[allow(dead_code)] // Retired opaque Xiongba gyro-orb; kept for ProceduralTextures parity.
    pub glb_m80_xiongba_sanfen_sphere: Handle<WorldAsset>,
    pub glb_m80_perilous_kanji_seal: Handle<WorldAsset>,
    pub spawned_pools: FxHashMap<u32, SpawnedPoolEntry>,
}

/// Custom smoothly tapered double-sided crescent blade ribbon with arc UVs centered facing `+X`.
fn build_crescent_ribbon(inner_r: f32, outer_r: f32, arc_rad: f32, segments: usize) -> Mesh {
    let mut positions = Vec::with_capacity((segments + 1) * 2);
    let mut normals = Vec::with_capacity((segments + 1) * 2);
    let mut uvs = Vec::with_capacity((segments + 1) * 2);
    let mut indices = Vec::with_capacity(segments * 12);
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let a = -arc_rad * 0.5 + t * arc_rad;
        let taper = (t * std::f32::consts::PI).sin().powf(0.55);
        let r_out = inner_r + (outer_r - inner_r) * (0.28 + 0.72 * taper);
        let r_in = inner_r + (outer_r - inner_r) * (1.0 - taper) * 0.42;
        let tilt_y = (t - 0.5) * 0.16;
        let (c, s) = (a.cos(), a.sin());
        positions.push([c * r_in, -tilt_y, s * r_in]);
        positions.push([c * r_out, tilt_y, s * r_out]);
        normals.push([0.0, 1.0, 0.0]);
        normals.push([0.0, 1.0, 0.0]);
        uvs.push([t, 0.0]);
        uvs.push([t, 1.0]);
    }
    for i in 0..segments as u32 {
        let b = i * 2;
        // Double-sided winding so unculled custom WESL shader ribbons remain crisp at every tilt
        indices.extend_from_slice(&[
            b,
            b + 3,
            b + 1,
            b,
            b + 2,
            b + 3,
            b,
            b + 1,
            b + 3,
            b,
            b + 3,
            b + 2,
        ]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Three intersecting vertical alpha-card fins (`0° / 60° / 120°`, anchored at `y = 0..1`) so
/// painted flame tongues and fractured crystal sprites read rich & volumetric from oblique angles.
fn build_crossed_card_mesh() -> Mesh {
    let mut positions = Vec::with_capacity(12);
    let mut normals = Vec::with_capacity(12);
    let mut uvs = Vec::with_capacity(12);
    let mut indices = Vec::with_capacity(36);
    for fin in 0..3 {
        let a = (fin as f32) * (std::f32::consts::PI / 3.0);
        let (c, s) = (a.cos() * 0.5, a.sin() * 0.5);
        let b = (fin * 4) as u32;
        positions.push([-c, 0.0, -s]);
        positions.push([c, 0.0, s]);
        positions.push([c, 1.0, s]);
        positions.push([-c, 1.0, -s]);
        for _ in 0..4 {
            normals.push([0.0, 1.0, 0.0]);
        }
        uvs.push([0.0, 1.0]);
        uvs.push([1.0, 1.0]);
        uvs.push([1.0, 0.0]);
        uvs.push([0.0, 0.0]);
        indices.extend_from_slice(&[
            b,
            b + 1,
            b + 2,
            b,
            b + 2,
            b + 3,
            b,
            b + 2,
            b + 1,
            b,
            b + 3,
            b + 2,
        ]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Double-sided open-ended unit cylinder (`y ∈ [0, 1]`, `uv.y = y`) for soft-faded vertical silk
/// aura pillars with zero flat top/bottom disk caps.
fn build_open_beam_tube(segments: usize) -> Mesh {
    let mut positions = Vec::with_capacity((segments + 1) * 2);
    let mut normals = Vec::with_capacity((segments + 1) * 2);
    let mut uvs = Vec::with_capacity((segments + 1) * 2);
    let mut indices = Vec::with_capacity(segments * 12);
    for i in 0..=segments {
        let u = i as f32 / segments as f32;
        let a = u * std::f32::consts::TAU;
        let (c, s) = (a.cos(), a.sin());
        positions.push([c, 0.0, s]);
        positions.push([c, 1.0, s]);
        normals.push([c, 0.0, s]);
        normals.push([c, 0.0, s]);
        uvs.push([u, 0.0]);
        uvs.push([u, 1.0]);
    }
    for i in 0..segments as u32 {
        let b = i * 2;
        indices.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
        indices.extend_from_slice(&[b, b + 3, b + 1, b, b + 2, b + 3]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

pub fn init_vfx(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    wuxia_mats: &mut Assets<WuxiaVfxMaterial>,
    tex: &ProceduralTextures,
    debris_capacity: usize,
) {
    let cube = meshes.add(Cuboid::from_length(1.0));
    let cyl = meshes.add(Cylinder::new(1.0, 1.0));
    let cone = meshes.add(Cone::new(1.0, 1.0));
    let sphere = meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap());
    let crescent_ink = meshes.add(build_crescent_ribbon(0.24, 1.15, 2.65, 28));
    let crescent_slim = meshes.add(build_crescent_ribbon(0.66, 1.05, 2.24, 28));
    let crossed_card = meshes.add(build_crossed_card_mesh());
    let open_beam_tube = meshes.add(build_open_beam_tube(24));
    let ring_thin = meshes.add(build_ring_mesh(0.84, 1.0, 36));
    let ring_razor = meshes.add(build_ring_mesh(0.935, 1.0, 44));
    let ring_thick = meshes.add(build_ring_mesh(0.56, 1.0, 36));
    let decal_quad = meshes.add(Plane3d::default().mesh().size(2.0, 2.0).build());

    let ink_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.03, 0.035, 0.05, 0.72),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let ink_splash_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.decal_ink.clone()),
        base_color: Color::srgba(0.04, 0.05, 0.07, 0.86),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let scorch_blast_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.decal_scorch.clone()),
        base_color: Color::srgba(0.16, 0.09, 0.06, 0.82),
        emissive: LinearRgba::new(0.95, 0.26, 0.03, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let molten_crack_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.decal_molten_crack.clone()),
        base_color: Color::WHITE,
        emissive: LinearRgba::new(5.2, 1.35, 0.08, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        depth_bias: 3.0,
        ..default()
    });
    let white_hot_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.96, 0.88, 0.82),
        emissive: LinearRgba::new(2.85, 2.55, 2.05, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let mk_sprite = |mats: &mut Assets<StandardMaterial>,
                     img: Handle<Image>,
                     base: Color,
                     emissive: LinearRgba,
                     add: bool,
                     bias: f32| {
        mats.add(StandardMaterial {
            base_color_texture: Some(img),
            base_color: base,
            emissive,
            alpha_mode: if add {
                AlphaMode::Add
            } else {
                AlphaMode::Blend
            },
            unlit: true,
            cull_mode: None,
            depth_bias: bias,
            ..default()
        })
    };
    let bagua_jade_mat = mk_sprite(
        materials,
        tex.vfx_bagua_array.clone(),
        Color::srgba(0.22, 0.94, 0.74, 0.94),
        LinearRgba::new(0.28, 2.15, 1.62, 1.0),
        false,
        3.0,
    );
    let bagua_gold_mat = mk_sprite(
        materials,
        tex.vfx_bagua_array.clone(),
        Color::srgba(0.98, 0.82, 0.36, 0.88),
        LinearRgba::new(2.20, 1.55, 0.32, 1.0),
        true,
        3.4,
    );
    let bagua_fire_mat = mk_sprite(
        materials,
        tex.vfx_bagua_array.clone(),
        Color::srgba(1.0, 0.48, 0.14, 0.84),
        LinearRgba::new(2.75, 0.92, 0.12, 1.0),
        true,
        3.2,
    );
    let bagua_thunder_mat = mk_sprite(
        materials,
        tex.vfx_bagua_array.clone(),
        Color::srgba(0.28, 0.68, 1.0, 0.90),
        LinearRgba::new(0.65, 1.65, 3.85, 1.0),
        false,
        3.2,
    );
    let flame_plume_mat = mk_sprite(
        materials,
        tex.vfx_flame_plume.clone(),
        Color::srgba(1.0, 0.96, 0.88, 0.96),
        LinearRgba::new(2.65, 1.05, 0.16, 1.0),
        false,
        2.0,
    );
    let frost_shard_mat = mk_sprite(
        materials,
        tex.vfx_frost_shard.clone(),
        Color::srgba(0.64, 0.92, 1.0, 0.95),
        LinearRgba::new(0.32, 1.48, 2.62, 1.0),
        false,
        2.0,
    );
    let aura_flare_gold_mat = mk_sprite(
        materials,
        tex.vfx_spark_streak.clone(),
        Color::linear_rgba(2.20, 1.35, 0.42, 0.88),
        LinearRgba::BLACK,
        true,
        2.5,
    );

    let debris_rgbs: [[f32; 3]; 9] = [
        [0.64, 0.35, 0.18], // Ceramic
        [0.48, 0.22, 0.12], // LacquerWood
        [0.88, 0.84, 0.74], // PaperScreen
        [0.28, 0.64, 0.27], // Bamboo
        [0.24, 0.22, 0.20], // IronBrazier
        [0.92, 0.24, 0.15], // SilkLantern
        [0.60, 0.44, 0.25], // TimberCrate
        [0.68, 0.72, 0.78], // WeaponRack
        [0.58, 0.16, 0.12], // TimberDoor
    ];
    let debris_mats = std::array::from_fn(|i| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(debris_rgbs[i][0], debris_rgbs[i][1], debris_rgbs[i][2]),
            perceptual_roughness: 0.76,
            ..default()
        })
    });
    let ember_mat = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(4.8, 2.25, 0.36, 1.0),
        unlit: true,
        ..default()
    });

    let mut decal_mats = FxHashMap::default();
    let pairs: &[(DecalKind, Handle<Image>, LinearRgba)] = &[
        (
            DecalKind::WineSpill,
            tex.decal_wine.clone(),
            LinearRgba::BLACK,
        ),
        (
            DecalKind::ScorchMark,
            tex.decal_molten_crack.clone(),
            LinearRgba::new(0.85, 0.22, 0.02, 1.0),
        ),
        (
            DecalKind::FrostCrust,
            tex.decal_frost.clone(),
            LinearRgba::new(0.18, 0.56, 0.78, 1.0),
        ),
        (
            DecalKind::InkSlash,
            tex.decal_ink.clone(),
            LinearRgba::BLACK,
        ),
        (
            DecalKind::ThunderSeal,
            tex.decal_thunder.clone(),
            LinearRgba::new(0.22, 0.92, 2.05, 1.0),
        ),
        (
            DecalKind::SnareWeb,
            tex.decal_snare.clone(),
            LinearRgba::new(0.28, 0.20, 0.06, 1.0),
        ),
        (
            DecalKind::WoodDust,
            tex.decal_dust.clone(),
            LinearRgba::BLACK,
        ),
    ];
    for (kind, img, em) in pairs {
        decal_mats.insert(
            *kind as u8,
            materials.add(StandardMaterial {
                base_color_texture: Some(img.clone()),
                emissive: *em,
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                depth_bias: 2.0,
                ..default()
            }),
        );
    }

    // Pre-allocate bounded debris shard entities (zero runtime spawn/despawn churn).
    for idx in 0..debris_capacity {
        commands.spawn((
            DebrisSlot { idx },
            Mesh3d(cube.clone()),
            MeshMaterial3d(debris_mats[0].clone()),
            Transform::default(),
            Visibility::Hidden,
        ));
    }

    // Pre-allocate bounded ground-flat water puddle ripple rings (`W15-6A`, zero runtime churn).
    let sole_ripple_mat = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(0.24, 0.34, 0.38, 0.14),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        depth_bias: 2.0,
        ..default()
    });
    for idx in 0..MAX_SOLE_RIPPLES {
        commands.spawn((
            SoleRippleEntity(idx),
            Mesh3d(ring_thin.clone()),
            MeshMaterial3d(sole_ripple_mat.clone()),
            NotShadowCaster,
            Transform::default(),
            Visibility::Hidden,
        ));
    }
    commands.insert_resource(SoleRipplePool::new());
    // Pre-allocate bounded Wave-25 translucent Mode-7 blue-celadon spectral dodge echoes
    // (`NotShadowCaster`, smooth 12-segment silhouette/mist veil, zero runtime churn).
    let dodge_echo_mesh = meshes.add(build_spectral_dodge_echo_mesh());
    for idx in 0..MAX_SPECTRAL_DODGE_ECHOES {
        let echo_mat = wuxia_mats.add(WuxiaVfxMaterial {
            fx: WuxiaVfxParams {
                core_hdr: SPECTRAL_DODGE_ECHO_CORE_HDR,
                rim_color: SPECTRAL_DODGE_ECHO_RIM_COLOR,
                scroll_params: Vec4::new(1.6, 1.1, 3.0, 0.0),
                shape_params: Vec4::new(0.20, SPECTRAL_DODGE_ECHO_SHADER_MODE, 0.24, 0.0),
            },
        });
        commands.spawn((
            SpectralDodgeEchoEntity {
                idx,
                mat: echo_mat.clone(),
            },
            Mesh3d(dodge_echo_mesh.clone()),
            MeshMaterial3d(echo_mat),
            NotShadowCaster,
            Transform::default(),
            Visibility::Hidden,
        ));
    }
    commands.insert_resource(SpectralDodgeEchoPool::new());
    commands.insert_resource(BattleTelemetryBus::default());
    // Wave-22 (`W22-5`): Pre-allocate zero-churn 64-Sword Bagua Lotus Mandala, `Dugu Jiujian`
    // 9-Break slash cards & 12-Style Boss Domain/Burst pools (`82` `NotShadowCaster` entities).
    boss_signature_vfx::init_boss_signature_vfx_pools(
        commands,
        meshes,
        materials,
        &decal_quad,
        &ring_razor,
    );

    // Reserve one additional slot for the independent gauntlet windup.
    for idx in 0..jianghu_sim::sim::GROUND_WARNING_SLOTS {
        let tg_mat = wuxia_mats.add(WuxiaVfxMaterial {
            fx: WuxiaVfxParams {
                core_hdr: Vec4::new(1.45, 0.36, 0.18, 0.58),
                rim_color: Vec4::new(0.22, 0.05, 0.04, 0.18),
                scroll_params: Vec4::new(1.2, 1.6, 4.5, 0.0),
                shape_params: Vec4::new(0.0, 8.0, 0.06, 0.8),
            },
        });
        commands.spawn((
            BossTelegraphSlot {
                idx,
                mat: tg_mat.clone(),
            },
            Mesh3d(decal_quad.clone()),
            MeshMaterial3d(tg_mat),
            NotShadowCaster,
            Transform::default(),
            Visibility::Hidden,
        ));
    }

    // M76 Upgraded `丐帮 · 飞龙在天`: twin sculpted Blender 5.3.0 Celestial Jade-Gold Chinese Dragon
    // GLBs (`seg_idx == 0`) with warm golden-jade aura lights + 7 delicate trailing spirit-spark wisps!
    let fl_jade_mat = hdr_mat(materials, [0.22, 0.96, 0.72], [0.65, 3.6, 2.5], 0.58, true);
    let fl_gold_mat = hdr_mat(materials, [1.0, 0.90, 0.36], [3.8, 2.7, 0.52], 0.62, true);
    for dragon_idx in 0u8..2 {
        for seg_idx in 0u8..8 {
            let frac = f32::from(seg_idx) / 7.0;
            let base_scale = if seg_idx == 0 {
                1.20
            } else {
                (0.13 - frac * 0.085).max(0.04)
            };
            let mut ec = commands.spawn((
                FeilongOrbitSentry {
                    dragon_idx,
                    seg_idx,
                    base_scale,
                },
                Transform::default(),
                Visibility::Hidden,
            ));
            if seg_idx == 0 {
                ec.with_children(|hd| {
                    hd.spawn((
                        WorldAssetRoot(tex.glb_m76_celestial_jade_dragon.clone()),
                        Transform::IDENTITY,
                    ));
                    hd.spawn((
                        PointLight {
                            color: Color::srgb(0.45, 1.0, 0.78),
                            intensity: 26_000.0,
                            range: 11.5,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(0.0, 0.35, -0.45),
                    ));
                });
            } else {
                let wisp_mat = if seg_idx % 2 == 1 {
                    fl_gold_mat.clone()
                } else {
                    fl_jade_mat.clone()
                };
                ec.with_children(|seg| {
                    seg.spawn((
                        Mesh3d(sphere.clone()),
                        MeshMaterial3d(wisp_mat),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(0.85, 0.72, 1.85)),
                    ));
                });
            }
        }
    }

    commands.insert_resource(VfxAssets {
        crescent_ink,
        crescent_slim,
        crossed_card,
        open_beam_tube,
        ring_thin,
        ring_razor,
        ring_thick,
        cube,
        cyl,
        cone,
        sphere,
        decal_quad,
        ink_mat,
        ink_splash_mat,
        scorch_blast_mat,
        molten_crack_mat,
        white_hot_mat,
        bagua_jade_mat,
        bagua_gold_mat,
        bagua_fire_mat,
        bagua_thunder_mat,
        flame_plume_mat,
        frost_shard_mat,
        aura_flare_gold_mat,
        debris_mats,
        ember_mat,
        decal_mats,
        spawned_decals: FxHashMap::default(),
        spawned_fields: FxHashMap::default(),
        glb_spirit_dragon: tex.glb_spirit_dragon.clone(),
        glb_m77_tianxia_earth_dragon: tex.glb_m77_tianxia_earth_dragon.clone(),
        glb_m77_beidou_mythic_guardian: tex.glb_m77_beidou_mythic_guardian.clone(),
        glb_m79_golden_buddha_bell: tex.glb_m79_golden_buddha_bell.clone(),
        glb_m79_frost_crystal_lotus: tex.glb_m79_frost_crystal_lotus.clone(),
        glb_m79_jade_flying_sword: tex.glb_m79_jade_flying_sword.clone(),
        glb_m80_xiongba_sanfen_sphere: tex.glb_m80_xiongba_sanfen_sphere.clone(),
        glb_m80_perilous_kanji_seal: tex.glb_m80_perilous_kanji_seal.clone(),
        spawned_pools: FxHashMap::default(),
    });
}

/// Hue-preserving soft HDR peak limiter so combat VFX rings, ribbons & shells retain saturated
/// Song ink/mineral pigment under AgX without clipping plaza arenas to blinding whiteout.
#[inline]
pub fn calibrate_vfx_hdr_rgb(rgb: [f32; 3], max_peak: f32) -> [f32; 3] {
    let limit = max_peak.max(0.25);
    let r = rgb[0].max(0.0);
    let g = rgb[1].max(0.0);
    let b = rgb[2].max(0.0);
    let peak = r.max(g).max(b);
    if peak <= limit || peak <= 1e-5 {
        return [r, g, b];
    }
    let scale = limit / peak;
    [r * scale, g * scale, b * scale]
}

/// Calibrates transient combat `FlashPointLight` lumens into the physical EV100 envelope
/// (`16k..140k lm`) so multi-skill strikes accentuate nearby stonework without whiteout flash.
#[inline]
pub fn calibrate_vfx_flash_lumens(raw_peak: f32) -> f32 {
    if raw_peak <= 0.0 {
        return 0.0;
    }
    (raw_peak * 0.36).clamp(16_000.0, 140_000.0)
}

pub(crate) fn hdr_mat(
    materials: &mut Assets<StandardMaterial>,
    c: [f32; 3],
    h: [f32; 3],
    alpha: f32,
    additive: bool,
) -> Handle<StandardMaterial> {
    let max_hdr = if additive { 3.1 } else { 3.6 };
    let clamped = calibrate_vfx_hdr_rgb([h[0] * 0.88, h[1] * 0.88, h[2] * 0.88], max_hdr);
    let eff_alpha = if additive {
        (alpha * 0.72).clamp(0.08, 0.76)
    } else {
        alpha.clamp(0.08, 0.94)
    };
    materials.add(StandardMaterial {
        base_color: Color::srgba(c[0], c[1], c[2], eff_alpha),
        emissive: LinearRgba::new(clamped[0], clamped[1], clamped[2], 1.0),
        alpha_mode: if additive {
            AlphaMode::Add
        } else {
            AlphaMode::Blend
        },
        unlit: true,
        cull_mode: None,
        ..default()
    })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn wuxia_brush_mat(
    wuxia_mats: &mut Assets<WuxiaVfxMaterial>,
    hdr_rgb: [f32; 3],
    alpha: f32,
    rim_rgb: [f32; 3],
    ink_width: f32,
    scroll: [f32; 3],
    radial: bool,
    base_cut: f32,
) -> Handle<WuxiaVfxMaterial> {
    let clamped = calibrate_vfx_hdr_rgb(
        [hdr_rgb[0] * 0.82, hdr_rgb[1] * 0.82, hdr_rgb[2] * 0.82],
        2.9,
    );
    wuxia_mats.add(WuxiaVfxMaterial {
        fx: WuxiaVfxParams {
            core_hdr: Vec4::new(clamped[0], clamped[1], clamped[2], alpha.clamp(0.10, 0.94)),
            rim_color: Vec4::new(rim_rgb[0], rim_rgb[1], rim_rgb[2], ink_width),
            scroll_params: Vec4::new(scroll[0], scroll[1], scroll[2], 0.0),
            shape_params: Vec4::new(base_cut, if radial { 1.0 } else { 0.0 }, 0.08, 0.0),
        },
    })
}

/// Mode-7 soft Fresnel ink-ribbon translucent energy shell (`wuxia_vfx.wesl`) replacing opaque
/// additive spheres/domes so combat silhouettes and plaza paving stay crisp and readable.
#[allow(clippy::too_many_arguments)]
pub fn wuxia_fresnel_shell_mat(
    wuxia_mats: &mut Assets<WuxiaVfxMaterial>,
    hdr_rgb: [f32; 3],
    alpha: f32,
    ink_rim_rgb: [f32; 3],
    ink_width: f32,
    scroll: [f32; 3],
    base_cut: f32,
) -> Handle<WuxiaVfxMaterial> {
    let clamped = calibrate_vfx_hdr_rgb(
        [hdr_rgb[0] * 0.72, hdr_rgb[1] * 0.72, hdr_rgb[2] * 0.72],
        2.4,
    );
    wuxia_mats.add(WuxiaVfxMaterial {
        fx: WuxiaVfxParams {
            core_hdr: Vec4::new(clamped[0], clamped[1], clamped[2], alpha.clamp(0.16, 0.78)),
            rim_color: Vec4::new(ink_rim_rgb[0], ink_rim_rgb[1], ink_rim_rgb[2], ink_width),
            scroll_params: Vec4::new(scroll[0], scroll[1], scroll[2], 0.0),
            shape_params: Vec4::new(base_cut, 7.0, 0.18, 0.0),
        },
    })
}

/// Wave-25 Pass-2 (`P2-9`): Remaps thunder/lightning secondary particle bursts away from
/// magenta-violet `VioletSpark` needles (`[1.45, 0.92, 3.05]`, which pushed `sota_vfx_15.png`
/// to `0.3306% > 0.25%` magenta!) toward cool electric cerulean-silver streaks (`FrostSpikeFan`)
/// so `sota_vfx` hits `forma 6/6 PASS` (`magenta < 0.15%`).
#[inline]
#[must_use]
pub fn particle_burst_kind_for_vfx(kind: SimVfxKind) -> SimVfxKind {
    match kind {
        SimVfxKind::ThunderSkyBolt
        | SimVfxKind::StormJudgementUltimate
        | SimVfxKind::SuperconductChain => SimVfxKind::FrostSpikeFan,
        other => other,
    }
}

/// Wave-25 Pass-2 (`P2-9`): Shifts any magenta-biased (`R > G` with high `B`) lightning/storm
/// HDR tint into cool electric sky-indigo / silver-celadon (`R <= 0.65 * G < B`).
#[inline]
#[must_use]
pub fn sanitize_lightning_hdr_rgb(kind: SimVfxKind, rgb: [f32; 3]) -> [f32; 3] {
    if matches!(
        kind,
        SimVfxKind::ThunderSkyBolt
            | SimVfxKind::StormJudgementUltimate
            | SimVfxKind::SuperconductChain
    ) && rgb[0] > rgb[1] * 0.65
    {
        let g = rgb[1].max(rgb[0] * 0.85).max(0.40);
        let b = rgb[2].max(g * 1.45);
        [g * 0.52, g, b]
    } else {
        rgb
    }
}

#[allow(clippy::too_many_arguments)]
pub fn drain_and_spawn_vfx(
    mut commands: Commands,
    mut sim_res: ResMut<crate::SimRes>,
    mut cues: ResMut<crate::frame_cues::FrameCues>,
    mut particles: ResMut<crate::particles::ParticlePool>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut wuxia_mats: ResMut<Assets<WuxiaVfxMaterial>>,
    assets: Res<VfxAssets>,
    battle_tex: Option<Res<BattleShaderTextures>>,
    mut sota_bridge: Option<ResMut<crate::sota_vfx::SotaVfxBridge>>,
    active_flash_q: Query<&FlashPointLight>,
) {
    let sim = &mut sim_res.0;
    cues.collect(sim);
    // Wave-25 (`W25-2`): Suppress all combat VFX, flash lights, particles & SOTA lightning arcs
    // during calm boss portrait beats (`BOSS_PORTRAIT_POSE_CD_THRESHOLD`, killing cyan streaks
    // piercing Crimson Lady's right eye and Xiongba's shin!).
    if is_boss_portrait_active(sim) {
        sim.vfx_queue.clear();
        if let Some(bridge) = sota_bridge.as_deref_mut() {
            bridge.pending_requests.clear();
        }
        return;
    }
    let sota_active = sota_bridge.is_some();
    let mut live_flash_lights = active_flash_q.iter().count();
    for ev in &sim.vfx_queue {
        let pos = Vec3::new(m(ev.x_mm), m(ev.y_mm), m(ev.z_mm));
        let rot = sim_yaw_quat(ev.yaw_u16);
        let yaw_rad = -(f32::from(ev.yaw_u16) / 65_536.0) * std::f32::consts::TAU;
        let r = m(ev.radius_mm).max(0.6);
        particles.burst_for_vfx(
            particle_burst_kind_for_vfx(ev.kind),
            pos,
            yaw_rad,
            r,
            ev.charge_stage,
            sim.combat_physics_v2_enabled,
        );
        let stage_boost =
            1.15 + f32::from(ev.charge_stage) * 0.34 + if ev.empowered { 0.48 } else { 0.0 };
        let h = sanitize_lightning_hdr_rgb(
            ev.kind,
            [
                ev.hdr_rgb[0] * stage_boost,
                ev.hdr_rgb[1] * stage_boost,
                ev.hdr_rgb[2] * stage_boost,
            ],
        );
        if ev.kind != SimVfxKind::GuqinResonance
            && let Some(bridge) = sota_bridge.as_deref_mut()
        {
            bridge
                .pending_requests
                .push(crate::sota_vfx::SotaVfxRequest {
                    kind: ev.kind,
                    pos,
                    yaw_rad,
                    radius_m: r,
                    hdr_rgb: h,
                    charge_stage: ev.charge_stage,
                });
        }
        // M35 Hyperbolic Mythological Radiance Flash (capped inside the `<= 20` active PointLight budget!)
        if !sota_active
            && live_flash_lights < 2
            && let Some(myth) = crate::wuxia_mythos::manifestation_for_vfx(ev.kind)
        {
            let max_c = myth.core_hdr[0]
                .max(myth.core_hdr[1])
                .max(myth.core_hdr[2])
                .max(1.0);
            let light_rgb = Color::srgb(
                (myth.core_hdr[0] / max_c).clamp(0.15, 1.0),
                (myth.core_hdr[1] / max_c).clamp(0.15, 1.0),
                (myth.core_hdr[2] / max_c).clamp(0.15, 1.0),
            );
            let myth_lumens = calibrate_vfx_flash_lumens(myth.flash_lumens * 0.55);
            commands.spawn((
                PointLight {
                    color: light_rgb,
                    intensity: myth_lumens,
                    range: myth.flash_range_m.min(18.0),
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(pos + Vec3::Y * 1.45),
                FlashPointLight {
                    age: 0.0,
                    lifetime: 0.36,
                    peak_intensity: myth_lumens,
                },
            ));
            live_flash_lights += 1;
        }
        // Only five fallback meshes consume this material. In particular a
        // particle-only cue should never allocate a material per frame.
        let make_core =
            |assets: &mut Assets<StandardMaterial>| hdr_mat(assets, ev.color_rgb, h, 0.94, true);

        match ev.kind {
            SimVfxKind::BladeArcWave => {
                if sota_active {
                    continue;
                }
                // 5-layer chromatic calligraphic cleave: dark sumi rim + saturated teal-jade body + razor glint
                let brush_mat = wuxia_brush_mat(
                    &mut wuxia_mats,
                    [h[0] * 0.62, h[1] * 0.68, h[2] * 0.66],
                    0.96,
                    [0.010, 0.018, 0.022],
                    0.24,
                    [3.8, 1.1, 6.4],
                    false,
                    0.16,
                );
                let edge_glint = hdr_mat(
                    &mut materials,
                    [0.72, 1.0, 0.90],
                    [0.75, 2.85, 2.25],
                    0.82,
                    true,
                );
                let deep_jade = hdr_mat(
                    &mut materials,
                    [0.06, 0.48, 0.40],
                    [0.08, 0.92, 0.72],
                    0.80,
                    false,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos)
                            .with_rotation(rot)
                            .with_scale(Vec3::splat(r)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.34,
                            motion: VfxMotion::BladeSweep {
                                spin_speed: 3.4,
                                forward_speed: 6.8,
                                yaw_rad,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.crescent_ink.clone()),
                            MeshMaterial3d(assets.ink_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(-0.08, -0.04, 0.0).with_scale(Vec3::splat(1.09)),
                        ));
                        p.spawn((
                            Mesh3d(assets.crescent_ink.clone()),
                            MeshMaterial3d(brush_mat.clone()),
                            AnimatedWuxiaMat {
                                handle: brush_mat,
                                age: 0.0,
                                lifetime: 0.34,
                                base_cut: 0.16,
                            },
                            NotShadowCaster,
                            Transform::from_xyz(-0.02, 0.0, 0.0).with_scale(Vec3::splat(1.04)),
                        ));
                        p.spawn((
                            Mesh3d(assets.crescent_slim.clone()),
                            MeshMaterial3d(edge_glint),
                            NotShadowCaster,
                            Transform::from_xyz(0.05, 0.06, 0.0).with_scale(Vec3::splat(0.99)),
                        ));
                        p.spawn((
                            Mesh3d(assets.crescent_slim.clone()),
                            MeshMaterial3d(deep_jade),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.16, 0.0)
                                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.24, 0.22, -0.16))
                                .with_scale(Vec3::splat(0.84)),
                        ));
                    });
                spawn_flash(
                    &mut commands,
                    pos,
                    ev.color_rgb,
                    115_000.0 * stage_boost,
                    10.5,
                    0.22,
                );
            }
            SimVfxKind::WhirlwindVortex => {
                if sota_active {
                    continue;
                }
                // Strict 5-layer MFF chromatic AgX stack — preserves crisp negative space and rich
                // emerald-jade pigment (zero full-disc additive overlay or flat neutral-white fill).
                let emerald_brush = wuxia_brush_mat(
                    &mut wuxia_mats,
                    [0.14, 1.55, 0.96],
                    0.94,
                    [0.008, 0.020, 0.018],
                    0.28,
                    [4.8, -1.3, 6.2],
                    false,
                    0.22,
                );
                let deep_pine_arc = hdr_mat(
                    &mut materials,
                    [0.04, 0.34, 0.25],
                    [0.05, 0.68, 0.44],
                    0.88,
                    false,
                );
                let gold_razor = hdr_mat(
                    &mut materials,
                    [0.98, 0.80, 0.34],
                    [2.65, 1.82, 0.36],
                    0.82,
                    true,
                );
                let leaf_mote = hdr_mat(
                    &mut materials,
                    [0.18, 0.86, 0.56],
                    [0.32, 1.95, 1.12],
                    0.92,
                    false,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(r * 0.46)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.44,
                            motion: VfxMotion::WhirlSpin {
                                spin_speed: 14.5,
                                start_s: r * 0.50,
                                end_s: r * 1.15,
                            },
                        },
                    ))
                    .with_children(|p| {
                        // Layer 1: faint crisp dark sumi-ink ground footprint
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.ink_splash_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, -0.18, 0.0).with_scale(Vec3::splat(0.92)),
                        ));
                        // Layer 2: dark sumi-ink outer dry-brush trailing arcs (high contrast outline)
                        for k in 0..2 {
                            p.spawn((
                                Mesh3d(assets.crescent_slim.clone()),
                                MeshMaterial3d(assets.ink_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(0.0, -0.02 + k as f32 * 0.16, 0.0)
                                    .with_rotation(
                                        Quat::from_rotation_y(
                                            k as f32 * std::f32::consts::PI + 0.24,
                                        ) * Quat::from_rotation_x(0.10),
                                    )
                                    .with_scale(Vec3::splat(1.08)),
                            ));
                        }
                        // Layer 3: two slender separated saturated emerald-jade crescent blades (`Blend`)
                        p.spawn((
                            Mesh3d(assets.crescent_slim.clone()),
                            MeshMaterial3d(emerald_brush.clone()),
                            AnimatedWuxiaMat {
                                handle: emerald_brush.clone(),
                                age: 0.0,
                                lifetime: 0.44,
                                base_cut: 0.22,
                            },
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.06, 0.0)
                                .with_rotation(Quat::from_rotation_x(0.11))
                                .with_scale(Vec3::splat(1.03)),
                        ));
                        p.spawn((
                            Mesh3d(assets.crescent_slim.clone()),
                            MeshMaterial3d(emerald_brush),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.24, 0.0)
                                .with_rotation(
                                    Quat::from_rotation_y(std::f32::consts::PI)
                                        * Quat::from_rotation_x(-0.12),
                                )
                                .with_scale(Vec3::splat(0.92)),
                        ));
                        p.spawn((
                            Mesh3d(assets.crescent_slim.clone()),
                            MeshMaterial3d(deep_pine_arc),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.14, 0.0)
                                .with_rotation(Quat::from_rotation_y(1.45))
                                .with_scale(Vec3::splat(0.76)),
                        ));
                        // Layer 4: single razor-thin antique-gold highlight rim (no wide white bloom)
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(gold_razor.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.19, 0.0).with_scale(Vec3::splat(1.01)),
                        ));
                        // Layer 5: orbiting chromatic jade needle flecks & swirling bamboo motes
                        for k in 0..8 {
                            let a = (k as f32 / 8.0) * std::f32::consts::TAU;
                            let rad = if k % 2 == 0 { 1.07 } else { 0.80 };
                            let yy = 0.04 + (k % 4) as f32 * 0.10;
                            let mat = if k % 3 == 0 {
                                gold_razor.clone()
                            } else {
                                leaf_mote.clone()
                            };
                            p.spawn((
                                Mesh3d(assets.cube.clone()),
                                MeshMaterial3d(mat),
                                NotShadowCaster,
                                Transform::from_xyz(a.cos() * rad, yy, a.sin() * rad)
                                    .with_rotation(
                                        Quat::from_rotation_y(-a + 0.25)
                                            * Quat::from_rotation_z(0.18),
                                    )
                                    .with_scale(Vec3::new(0.045, 0.018, 0.22)),
                            ));
                        }
                    });
                spawn_flash(
                    &mut commands,
                    pos,
                    [0.16, 0.84, 0.58],
                    110_000.0 * stage_boost,
                    11.0,
                    0.24,
                );
            }
            SimVfxKind::FireMeteorLotus => {
                if sota_active {
                    continue;
                }
                // Organic painted curl-warped roaring flame plume eruption over obsidian magma fissure + Bagua fire ring
                let gold_mat = hdr_mat(
                    &mut materials,
                    [1.0, 0.76, 0.24],
                    [3.8, 1.9, 0.30],
                    0.86,
                    true,
                );
                let dark_ember_ring = hdr_mat(
                    &mut materials,
                    [0.98, 0.34, 0.06],
                    [3.4, 0.86, 0.10],
                    0.84,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(r * 0.42)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.52,
                            motion: VfxMotion::BurstExpand {
                                start_s: r * 0.50,
                                end_s: r * 1.18,
                                rise_speed: 0.28,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.scorch_blast_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, -0.02, 0.0).with_scale(Vec3::splat(0.98)),
                        ));
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.molten_crack_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.04, 0.0).with_scale(Vec3::splat(1.52)),
                        ));
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.bagua_fire_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.07, 0.0).with_scale(Vec3::splat(1.06)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(dark_ember_ring),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.11, 0.0).with_scale(Vec3::splat(1.08)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(gold_mat),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.15, 0.0).with_scale(Vec3::splat(0.64)),
                        ));
                        p.spawn((
                            Mesh3d(assets.crossed_card.clone()),
                            MeshMaterial3d(assets.flame_plume_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.02, 0.0)
                                .with_scale(Vec3::new(0.88, 1.48, 0.88)),
                        ));
                        for k in 0..8 {
                            let a = (k as f32 / 8.0) * std::f32::consts::TAU;
                            let outer = k % 2 == 0;
                            let dist = if outer { 0.54 } else { 0.28 };
                            let w_sp = if outer { 0.64 } else { 0.52 };
                            let h_sp = if outer { 1.22 } else { 0.98 };
                            p.spawn((
                                Mesh3d(assets.crossed_card.clone()),
                                MeshMaterial3d(assets.flame_plume_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(a.cos() * dist, 0.02, a.sin() * dist)
                                    .with_rotation(
                                        Quat::from_rotation_y(-a + k as f32 * 0.45)
                                            * Quat::from_rotation_z(if outer {
                                                -0.44
                                            } else {
                                                -0.22
                                            }),
                                    )
                                    .with_scale(Vec3::new(w_sp, h_sp, w_sp)),
                            ));
                        }
                        if !sim.combat_physics_v2_enabled {
                            p.spawn((
                                Mesh3d(assets.decal_quad.clone()),
                                MeshMaterial3d(assets.aura_flare_gold_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(0.0, 0.24, 0.0).with_scale(Vec3::splat(0.76)),
                            ));
                        }
                    });
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 1.6,
                    [1.0, 0.46, 0.14],
                    340_000.0 * stage_boost,
                    15.5,
                    0.38,
                );
            }
            SimVfxKind::FrostSpikeFan => {
                if sota_active {
                    continue;
                }
                // Chromatic cobalt-cerulean frost spears over dry-brush sumi-frost sweep (zero white wash)
                let ice_bright = hdr_mat(
                    &mut materials,
                    [0.36, 0.82, 0.98],
                    [0.72, 2.35, 3.65],
                    0.90,
                    false,
                );
                let ice_deep = hdr_mat(
                    &mut materials,
                    [0.10, 0.42, 0.72],
                    [0.18, 0.96, 1.95],
                    0.92,
                    false,
                );
                let frost_brush = wuxia_brush_mat(
                    &mut wuxia_mats,
                    [0.32, 1.48, 2.65],
                    0.88,
                    [0.015, 0.04, 0.10],
                    0.26,
                    [3.2, -1.6, 6.8],
                    false,
                    0.20,
                );
                let frost_rim = hdr_mat(
                    &mut materials,
                    [0.54, 0.90, 1.0],
                    [0.95, 2.40, 3.60],
                    0.62,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos)
                            .with_rotation(rot)
                            .with_scale(Vec3::splat(0.2)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.52,
                            motion: VfxMotion::FrostErupt {
                                final_scale: 1.0 + f32::from(ev.charge_stage) * 0.14,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.crescent_ink.clone()),
                            MeshMaterial3d(frost_brush.clone()),
                            AnimatedWuxiaMat {
                                handle: frost_brush,
                                age: 0.0,
                                lifetime: 0.52,
                                base_cut: 0.20,
                            },
                            NotShadowCaster,
                            Transform::from_xyz(0.3, 0.10, 0.0).with_scale(Vec3::splat(r * 1.04)),
                        ));
                        p.spawn((
                            Mesh3d(assets.crescent_slim.clone()),
                            MeshMaterial3d(frost_rim),
                            NotShadowCaster,
                            Transform::from_xyz(0.32, 0.16, 0.0).with_scale(Vec3::splat(r * 0.96)),
                        ));
                        // 13 jagged faceted glacial spears radiating across the 92° cone (+X forward)
                        for row in 0..3 {
                            let dist = r * (0.30 + row as f32 * 0.28);
                            let count = 3 + row * 2;
                            for k in 0..count {
                                let frac = if count == 1 {
                                    0.0
                                } else {
                                    k as f32 / (count - 1) as f32 - 0.5
                                };
                                let a = frac * 1.48;
                                let h_spike =
                                    1.25 + row as f32 * 0.68 + if k % 2 == 0 { 0.35 } else { 0.0 };
                                let w_spike = 0.78 + row as f32 * 0.26;
                                p.spawn((
                                    Mesh3d(assets.crossed_card.clone()),
                                    MeshMaterial3d(assets.frost_shard_mat.clone()),
                                    NotShadowCaster,
                                    Transform::from_xyz(a.cos() * dist, 0.0, a.sin() * dist)
                                        .with_rotation(
                                            Quat::from_rotation_y(-a + k as f32 * 0.5)
                                                * Quat::from_rotation_z(-0.30),
                                        )
                                        .with_scale(Vec3::new(w_spike, h_spike * 1.24, w_spike)),
                                ));
                                let _ = (&ice_bright, &ice_deep);
                            }
                        }
                    });
                spawn_flash(
                    &mut commands,
                    pos + Vec3::new(yaw_rad.cos() * 2.4, 1.2, -yaw_rad.sin() * 2.4),
                    [0.24, 0.72, 0.98],
                    135_000.0 * stage_boost,
                    12.5,
                    0.30,
                );
            }
            SimVfxKind::ThunderSkyBolt => {
                if sota_active {
                    continue;
                }
                let core_mat = make_core(&mut materials);
                let thunder_ring = wuxia_brush_mat(
                    &mut wuxia_mats,
                    [1.25, 2.85, 7.20],
                    0.92,
                    [0.02, 0.05, 0.12],
                    0.18,
                    [4.8, -3.4, 7.6],
                    true,
                    0.18,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.48,
                            motion: VfxMotion::ThunderColumn { base_r: r },
                        },
                    ))
                    .with_children(|p| {
                        // 512×512 Daoist `八卦雷阵` calligraphy ground rune + branching dielectric lightning forks
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.bagua_thunder_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.06, 0.0).with_scale(Vec3::splat(r * 1.14)),
                        ));
                        for &(orig, knee, tip) in &[
                            (
                                Vec3::new(0.42, 2.7, -0.28),
                                Vec3::new(1.38, 1.85, -0.52),
                                Vec3::new(2.25, 0.58, -1.28),
                            ),
                            (
                                Vec3::new(-0.38, 5.4, 0.34),
                                Vec3::new(-1.26, 4.15, 1.18),
                                Vec3::new(-2.58, 2.38, 1.48),
                            ),
                            (
                                Vec3::new(0.48, 8.2, -0.24),
                                Vec3::new(1.62, 6.85, 0.36),
                                Vec3::new(2.74, 4.95, 1.42),
                            ),
                            (
                                Vec3::new(-0.28, 11.1, 0.28),
                                Vec3::new(-1.42, 9.65, -0.46),
                                Vec3::new(-2.38, 7.82, -1.62),
                            ),
                        ] {
                            for (a, b, w) in [(orig, knee, 0.068f32), (knee, tip, 0.036)] {
                                let d = b - a;
                                let l = d.length();
                                p.spawn((
                                    Mesh3d(assets.cyl.clone()),
                                    MeshMaterial3d(assets.white_hot_mat.clone()),
                                    NotShadowCaster,
                                    Transform::from_translation(a.midpoint(b))
                                        .with_rotation(Quat::from_rotation_arc(Vec3::Y, d / l))
                                        .with_scale(Vec3::new(w, l, w)),
                                ));
                            }
                        }
                        if !sim.combat_physics_v2_enabled {
                            p.spawn((
                                Mesh3d(assets.decal_quad.clone()),
                                MeshMaterial3d(assets.aura_flare_gold_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(0.0, 0.22, 0.0)
                                    .with_scale(Vec3::splat(r * 0.85)),
                            ));
                        }
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(thunder_ring.clone()),
                            AnimatedWuxiaMat {
                                handle: thunder_ring,
                                age: 0.0,
                                lifetime: 0.48,
                                base_cut: 0.18,
                            },
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::splat(r * 1.34)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_thin.clone()),
                            MeshMaterial3d(core_mat.clone()),
                            Transform::from_xyz(0.0, 0.12, 0.0).with_scale(Vec3::splat(r * 0.96)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_thin.clone()),
                            MeshMaterial3d(assets.white_hot_mat.clone()),
                            Transform::from_xyz(0.0, 0.18, 0.0).with_scale(Vec3::splat(r * 0.56)),
                        ));
                        // Continuous vertex-linked jagged heavenly lightning bolt descending from sky
                        let pts = [
                            Vec3::new(0.00, 0.0, 0.00),
                            Vec3::new(0.42, 2.7, -0.28),
                            Vec3::new(-0.38, 5.4, 0.34),
                            Vec3::new(0.48, 8.2, -0.24),
                            Vec3::new(-0.28, 11.1, 0.28),
                            Vec3::new(0.24, 14.2, -0.18),
                            Vec3::new(0.00, 17.5, 0.00),
                        ];
                        for pair in pts.windows(2) {
                            let (a, b) = (pair[0], pair[1]);
                            let delta = b - a;
                            let len = delta.length();
                            let q = Quat::from_rotation_arc(Vec3::Y, delta / len);
                            let mid = a.midpoint(b);
                            p.spawn((
                                Mesh3d(assets.cyl.clone()),
                                MeshMaterial3d(assets.white_hot_mat.clone()),
                                NotShadowCaster,
                                Transform::from_translation(mid)
                                    .with_rotation(q)
                                    .with_scale(Vec3::new(0.22, len * 1.05, 0.22)),
                            ));
                            p.spawn((
                                Mesh3d(assets.cyl.clone()),
                                MeshMaterial3d(core_mat.clone()),
                                NotShadowCaster,
                                Transform::from_translation(mid)
                                    .with_rotation(q)
                                    .with_scale(Vec3::new(0.58, len * 1.04, 0.58)),
                            ));
                        }
                        // 6 jagged diagonal lightning branch forks whipping off the central bolt
                        for k in 0..6 {
                            let a = (k as f32 / 6.0) * std::f32::consts::TAU + 0.35;
                            let y = 1.6 + (k as f32) * 1.35;
                            p.spawn((
                                Mesh3d(assets.cube.clone()),
                                MeshMaterial3d(assets.white_hot_mat.clone()),
                                Transform::from_xyz(a.cos() * 1.05, y, a.sin() * 1.05)
                                    .with_rotation(
                                        Quat::from_rotation_y(-a) * Quat::from_rotation_z(-0.58),
                                    )
                                    .with_scale(Vec3::new(0.16, 3.3, 0.16)),
                            ));
                        }
                        // Ascending shock collar halfway up column
                        p.spawn((
                            Mesh3d(assets.ring_thick.clone()),
                            MeshMaterial3d(core_mat.clone()),
                            Transform::from_xyz(0.0, 1.85, 0.0).with_scale(Vec3::splat(r * 0.68)),
                        ));
                    });
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 3.0,
                    [0.72, 0.64, 1.0],
                    560_000.0 * stage_boost,
                    20.0,
                    0.38,
                );
            }
            SimVfxKind::MeridianPierceCone => {
                if sota_active {
                    continue;
                }
                let core_mat = make_core(&mut materials);
                commands
                    .spawn((
                        Transform::from_translation(pos).with_rotation(rot),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.40,
                            motion: VfxMotion::PierceBeam,
                        },
                    ))
                    .with_children(|p| {
                        // Razor glowing lance needle oriented forward along +X
                        p.spawn((
                            Mesh3d(assets.cone.clone()),
                            MeshMaterial3d(assets.white_hot_mat.clone()),
                            Transform::from_xyz(0.0, 0.0, 0.0)
                                .with_rotation(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2))
                                .with_scale(Vec3::new(0.44, r * 1.65, 0.44)),
                        ));
                        p.spawn((
                            Mesh3d(assets.cone.clone()),
                            MeshMaterial3d(core_mat.clone()),
                            Transform::from_xyz(-0.35, 0.0, 0.0)
                                .with_rotation(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2))
                                .with_scale(Vec3::new(0.86, r * 1.9, 0.86)),
                        ));
                        // 3 vertical sonic pressure rings piercing along axis
                        for k in 0..3 {
                            let x = -1.6 + k as f32 * 1.45;
                            let rr = 0.75 + k as f32 * 0.48;
                            p.spawn((
                                Mesh3d(assets.ring_thin.clone()),
                                MeshMaterial3d(if k == 1 {
                                    assets.ink_mat.clone()
                                } else {
                                    core_mat.clone()
                                }),
                                Transform::from_xyz(x, 0.0, 0.0)
                                    .with_rotation(Quat::from_rotation_z(
                                        std::f32::consts::FRAC_PI_2,
                                    ))
                                    .with_scale(Vec3::splat(rr)),
                            ));
                        }
                    });
                spawn_flash(
                    &mut commands,
                    pos,
                    ev.color_rgb,
                    260_000.0 * stage_boost,
                    13.0,
                    0.28,
                );
            }
            SimVfxKind::SnareNetBurst => {
                if sota_active {
                    continue;
                }
                let core_mat = make_core(&mut materials);
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(0.35)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.46,
                            motion: VfxMotion::BurstExpand {
                                start_s: 0.55,
                                end_s: r * 1.02,
                                rise_speed: -0.25,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.ring_thin.clone()),
                            MeshMaterial3d(core_mat.clone()),
                            Transform::IDENTITY,
                        ));
                        for k in -2..=2 {
                            let off = k as f32 * 0.34;
                            p.spawn((
                                Mesh3d(assets.cube.clone()),
                                MeshMaterial3d(core_mat.clone()),
                                Transform::from_xyz(0.0, 0.04, off)
                                    .with_scale(Vec3::new(1.88, 0.05, 0.06)),
                            ));
                            p.spawn((
                                Mesh3d(assets.cube.clone()),
                                MeshMaterial3d(core_mat.clone()),
                                Transform::from_xyz(off, 0.04, 0.0)
                                    .with_scale(Vec3::new(0.06, 0.05, 1.88)),
                            ));
                        }
                        for k in 0..8 {
                            let a = (k as f32 / 8.0) * std::f32::consts::TAU;
                            p.spawn((
                                Mesh3d(assets.sphere.clone()),
                                MeshMaterial3d(assets.white_hot_mat.clone()),
                                Transform::from_xyz(a.cos() * 0.98, 0.08, a.sin() * 0.98)
                                    .with_scale(Vec3::splat(0.11)),
                            ));
                        }
                    });
            }
            SimVfxKind::QiEmpowerDome => {
                if sota_active {
                    continue;
                }
                let qi_ring = wuxia_brush_mat(
                    &mut wuxia_mats,
                    [7.2, 5.6, 1.8],
                    0.92,
                    [0.06, 0.04, 0.01],
                    0.16,
                    [2.4, -2.0, 5.6],
                    true,
                    0.16,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(r * 0.35)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.56,
                            motion: VfxMotion::WhirlSpin {
                                spin_speed: 6.2,
                                start_s: r * 0.42,
                                end_s: r * 1.06,
                            },
                        },
                    ))
                    .with_children(|p| {
                        // Soft Fresnel ink-ribbon translucent Qi shell (zero whiteout dome!)
                        let dome_shell = wuxia_fresnel_shell_mat(
                            &mut wuxia_mats,
                            [h[0] * 0.65, h[1] * 0.62, h[2] * 0.58],
                            0.62,
                            [0.03, 0.025, 0.02],
                            0.24,
                            [2.6, 1.8, 4.8],
                            0.14,
                        );
                        let soft_ring_mat = hdr_mat(
                            &mut materials,
                            ev.color_rgb,
                            [h[0] * 0.58, h[1] * 0.58, h[2] * 0.58],
                            0.58,
                            false,
                        );
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(qi_ring.clone()),
                            AnimatedWuxiaMat {
                                handle: qi_ring,
                                age: 0.0,
                                lifetime: 0.56,
                                base_cut: 0.16,
                            },
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.06, 0.0).with_scale(Vec3::splat(1.38)),
                        ));
                        p.spawn((
                            Mesh3d(assets.sphere.clone()),
                            MeshMaterial3d(dome_shell.clone()),
                            AnimatedWuxiaMat {
                                handle: dome_shell,
                                age: 0.0,
                                lifetime: 0.56,
                                base_cut: 0.14,
                            },
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.34, 0.0)
                                .with_scale(Vec3::new(0.76, 0.58, 0.76)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_thick.clone()),
                            MeshMaterial3d(soft_ring_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::splat(1.04)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(assets.white_hot_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.44, 0.0).with_scale(Vec3::splat(0.84)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(soft_ring_mat),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.82, 0.0).with_scale(Vec3::splat(0.58)),
                        ));
                    });
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 1.4,
                    ev.color_rgb,
                    340_000.0,
                    15.0,
                    0.42,
                );
            }
            SimVfxKind::DashAfterimage => {
                if sota_active {
                    continue;
                }
                let ghost = hdr_mat(
                    &mut materials,
                    ev.color_rgb,
                    [h[0] * 0.8, h[1] * 0.8, h[2] * 0.8],
                    0.58,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_rotation(rot),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.38,
                            motion: VfxMotion::FadeGhost,
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.cone.clone()),
                            MeshMaterial3d(ghost.clone()),
                            Transform::from_xyz(0.0, 0.72, 0.0)
                                .with_scale(Vec3::new(0.38, 0.92, 0.42)),
                        ));
                        p.spawn((
                            Mesh3d(assets.cube.clone()),
                            MeshMaterial3d(ghost.clone()),
                            Transform::from_xyz(0.0, 1.18, 0.0)
                                .with_scale(Vec3::new(0.34, 0.54, 0.48)),
                        ));
                        p.spawn((
                            Mesh3d(assets.cone.clone()),
                            MeshMaterial3d(ghost),
                            Transform::from_xyz(0.0, 1.78, 0.0)
                                .with_scale(Vec3::new(0.60, 0.32, 0.60)),
                        ));
                    });
            }
            SimVfxKind::ChargeStageGlint | SimVfxKind::DeflectRing => {
                if sota_active {
                    continue;
                }
                // Wave-21 FORMA Rule #3: Replace flat white concentric ground rings & blocky cube
                // crosses with a razor horizontal anamorphic steel-clash flare cross!
                let clash_mat = if let Some(btex) = battle_tex.as_deref() {
                    materials.add(StandardMaterial {
                        base_color_texture: Some(btex.forma_anamorphic_clash.clone()),
                        base_color: Color::linear_rgba(1.92, 1.62, 1.12, 0.94),
                        alpha_mode: AlphaMode::Add,
                        unlit: true,
                        double_sided: true,
                        cull_mode: None,
                        depth_bias: 3.0,
                        ..default()
                    })
                } else {
                    assets.aura_flare_gold_mat.clone()
                };
                commands
                    .spawn((
                        Transform::from_translation(pos)
                            .with_rotation(rot)
                            .with_scale(Vec3::splat(0.32)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.22,
                            motion: VfxMotion::BurstExpand {
                                start_s: 0.38,
                                end_s: (r * 0.92).clamp(0.55, 1.15),
                                rise_speed: 0.12,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.crossed_card.clone()),
                            MeshMaterial3d(clash_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, -0.35, 0.0)
                                .with_scale(Vec3::new(1.85, 0.72, 1.85)),
                        ));
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(clash_mat),
                            NotShadowCaster,
                            Transform::from_rotation(Quat::from_rotation_x(
                                std::f32::consts::FRAC_PI_2,
                            ))
                            .with_scale(Vec3::new(1.45, 1.0, 0.62)),
                        ));
                    });
                spawn_flash(&mut commands, pos, [1.0, 0.88, 0.62], 145_000.0, 9.0, 0.18);
            }
            SimVfxKind::HitSpark => {
                if sota_active {
                    continue;
                }
                // Wave-21 FORMA Rule #3: Replace chunky cartoon orange starbursts & white cube bars
                // with razor anamorphic forged-steel clash cross + crisp directional needles!
                let clash_mat = if let Some(btex) = battle_tex.as_deref() {
                    materials.add(StandardMaterial {
                        base_color_texture: Some(btex.forma_anamorphic_clash.clone()),
                        base_color: Color::linear_rgba(1.88, 1.48, 0.86, 0.92),
                        alpha_mode: AlphaMode::Add,
                        unlit: true,
                        double_sided: true,
                        cull_mode: None,
                        depth_bias: 3.0,
                        ..default()
                    })
                } else {
                    assets.aura_flare_gold_mat.clone()
                };
                commands
                    .spawn((
                        Transform::from_translation(pos)
                            .with_rotation(rot)
                            .with_scale(Vec3::splat(0.28)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.18,
                            motion: VfxMotion::BurstExpand {
                                start_s: 0.30,
                                end_s: (r * 0.78).clamp(0.42, 0.92),
                                rise_speed: 0.35,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.crossed_card.clone()),
                            MeshMaterial3d(clash_mat),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, -0.32, 0.0)
                                .with_scale(Vec3::new(1.55, 0.62, 1.55)),
                        ));
                    });
            }
            SimVfxKind::PropShatterPuff => {
                if sota_active {
                    continue;
                }
                let puff_shell = wuxia_fresnel_shell_mat(
                    &mut wuxia_mats,
                    if ev.empowered {
                        [2.4, 1.1, 0.32]
                    } else {
                        [
                            ev.color_rgb[0] * 0.65,
                            ev.color_rgb[1] * 0.62,
                            ev.color_rgb[2] * 0.56,
                        ]
                    },
                    if ev.empowered { 0.56 } else { 0.38 },
                    [0.05, 0.04, 0.035],
                    0.22,
                    [2.2, 1.6, 5.2],
                    0.18,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos)
                            .with_rotation(rot)
                            .with_scale(Vec3::splat(0.30)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.22,
                            motion: VfxMotion::BurstExpand {
                                start_s: 0.25,
                                end_s: r * 0.78,
                                rise_speed: 0.85,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.ink_splash_mat.clone()),
                            NotShadowCaster,
                            Transform::from_scale(Vec3::splat(0.42)),
                        ));
                        p.spawn((
                            Mesh3d(assets.sphere.clone()),
                            MeshMaterial3d(puff_shell.clone()),
                            AnimatedWuxiaMat {
                                handle: puff_shell,
                                age: 0.0,
                                lifetime: 0.22,
                                base_cut: 0.18,
                            },
                            NotShadowCaster,
                            Transform::from_scale(Vec3::new(0.45, 0.32, 0.45)),
                        ));
                    });
            }
            SimVfxKind::SwordRainUltimate => {
                if sota_active {
                    continue;
                }
                // Page I `绝学` · 万剑归宗 dry-brush emerald sumi-ink & antique-gold sword-array shockwave
                let ult_brush = wuxia_brush_mat(
                    &mut wuxia_mats,
                    [0.14, 1.52, 1.06],
                    0.92,
                    [0.008, 0.018, 0.018],
                    0.30,
                    [4.4, -1.2, 6.6],
                    false,
                    0.24,
                );
                let jade_ring = hdr_mat(
                    &mut materials,
                    [0.12, 0.78, 0.62],
                    [0.24, 1.90, 1.45],
                    0.82,
                    false,
                );
                let gold_rim = hdr_mat(
                    &mut materials,
                    [0.98, 0.80, 0.34],
                    [2.80, 1.96, 0.38],
                    0.86,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(r * 0.45)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.72,
                            motion: VfxMotion::WhirlSpin {
                                spin_speed: 5.4,
                                start_s: r * 0.58,
                                end_s: r * 1.15,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.bagua_jade_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.03, 0.0).with_scale(Vec3::splat(1.06)),
                        ));
                        if !sim.combat_physics_v2_enabled {
                            p.spawn((
                                Mesh3d(assets.decal_quad.clone()),
                                MeshMaterial3d(assets.aura_flare_gold_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::splat(0.76)),
                            ));
                        }
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(gold_rim.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::splat(1.02)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(jade_ring),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.12, 0.0).with_scale(Vec3::splat(0.66)),
                        ));
                        for k in 0..2 {
                            let a = k as f32 * std::f32::consts::PI;
                            p.spawn((
                                Mesh3d(assets.crescent_slim.clone()),
                                MeshMaterial3d(ult_brush.clone()),
                                AnimatedWuxiaMat {
                                    handle: ult_brush.clone(),
                                    age: 0.0,
                                    lifetime: 0.72,
                                    base_cut: 0.24,
                                },
                                NotShadowCaster,
                                Transform::from_xyz(0.0, 0.16 + k as f32 * 0.18, 0.0)
                                    .with_rotation(Quat::from_rotation_y(a)),
                            ));
                        }
                    });
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 2.4,
                    [0.18, 0.86, 0.68],
                    165_000.0,
                    16.0,
                    0.48,
                );
            }
            SimVfxKind::MagmaCalderaUltimate => {
                if sota_active {
                    continue;
                }
                // Page II `绝学` · 九阳焚天阵 expanding obsidian-lava fissure burst
                let crimson = hdr_mat(
                    &mut materials,
                    [0.92, 0.18, 0.04],
                    [3.6, 0.58, 0.06],
                    0.92,
                    false,
                );
                let gold = hdr_mat(
                    &mut materials,
                    [1.0, 0.72, 0.20],
                    [4.2, 2.0, 0.28],
                    0.86,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(r * 0.42)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.74,
                            motion: VfxMotion::BurstExpand {
                                start_s: r * 0.52,
                                end_s: r * 1.24,
                                rise_speed: 0.28,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.molten_crack_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.04, 0.0).with_scale(Vec3::splat(1.38)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(gold),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.14, 0.0).with_scale(Vec3::splat(1.06)),
                        ));
                        for k in 0..8 {
                            let a = (k as f32 / 8.0) * std::f32::consts::TAU;
                            p.spawn((
                                Mesh3d(assets.cone.clone()),
                                MeshMaterial3d(crimson.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(a.cos() * 0.72, 0.48, a.sin() * 0.72)
                                    .with_rotation(
                                        Quat::from_rotation_y(-a) * Quat::from_rotation_z(-0.52),
                                    )
                                    .with_scale(Vec3::new(0.14, 1.35, 0.10)),
                            ));
                        }
                    });
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 2.2,
                    [1.0, 0.42, 0.12],
                    360_000.0,
                    19.0,
                    0.58,
                );
            }
            SimVfxKind::StormJudgementUltimate => {
                if sota_active {
                    continue;
                }
                // Page III `绝学` · 九霄引雷劫 overhead electric sky-indigo judgement shockwave (`P2-9`)
                let storm_indigo = hdr_mat(
                    &mut materials,
                    [0.26, 0.66, 1.0],
                    [0.85, 1.95, 4.40],
                    0.88,
                    false,
                );
                let rim = hdr_mat(
                    &mut materials,
                    [0.64, 0.88, 1.0],
                    [1.35, 2.65, 5.20],
                    0.82,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(r * 0.48)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.70,
                            motion: VfxMotion::WhirlSpin {
                                spin_speed: 8.4,
                                start_s: r * 0.56,
                                end_s: r * 1.18,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(rim),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::splat(1.06)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_thin.clone()),
                            MeshMaterial3d(storm_indigo),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.14, 0.0).with_scale(Vec3::splat(0.62)),
                        ));
                    });
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 2.8,
                    [0.38, 0.74, 1.0],
                    320_000.0,
                    18.0,
                    0.52,
                );
            }
            SimVfxKind::MeltReactionBurst => {
                if sota_active {
                    continue;
                }
                // Distinct dual-tone thermal detonation (vermilion ember petals + sharp ice-azure ring)
                let fire_mat = hdr_mat(
                    &mut materials,
                    [0.98, 0.36, 0.10],
                    [3.9, 1.25, 0.16],
                    0.92,
                    false,
                );
                let frost_mat = hdr_mat(
                    &mut materials,
                    [0.32, 0.86, 1.0],
                    [0.9, 2.9, 4.1],
                    0.88,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(0.4)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.50,
                            motion: VfxMotion::BurstExpand {
                                start_s: r * 0.36,
                                end_s: r * 1.08,
                                rise_speed: 0.65,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(frost_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::splat(1.06)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_thin.clone()),
                            MeshMaterial3d(fire_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.18, 0.0).with_scale(Vec3::splat(0.74)),
                        ));
                        for k in 0..6 {
                            let a = (k as f32 / 6.0) * std::f32::consts::TAU;
                            let mat = if k % 2 == 0 {
                                fire_mat.clone()
                            } else {
                                frost_mat.clone()
                            };
                            p.spawn((
                                Mesh3d(assets.cone.clone()),
                                MeshMaterial3d(mat),
                                NotShadowCaster,
                                Transform::from_xyz(a.cos() * 0.45, 0.32, a.sin() * 0.45)
                                    .with_rotation(
                                        Quat::from_rotation_y(-a) * Quat::from_rotation_z(-0.72),
                                    )
                                    .with_scale(Vec3::new(0.11, 0.78, 0.08)),
                            ));
                        }
                    });
                spawn_flash(&mut commands, pos, [1.0, 0.54, 0.22], 220_000.0, 12.0, 0.32);
            }
            SimVfxKind::SuperconductChain => {
                if sota_active {
                    continue;
                }
                let arc_mat = hdr_mat(
                    &mut materials,
                    [0.58, 0.78, 1.0],
                    [2.0, 3.0, 5.8],
                    0.90,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(0.5)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.42,
                            motion: VfxMotion::BurstExpand {
                                start_s: r * 0.40,
                                end_s: r * 1.05,
                                rise_speed: 0.35,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(arc_mat.clone()),
                            NotShadowCaster,
                        ));
                        for k in 0..4 {
                            let a = (k as f32 / 4.0) * std::f32::consts::PI;
                            p.spawn((
                                Mesh3d(assets.cube.clone()),
                                MeshMaterial3d(arc_mat.clone()),
                                NotShadowCaster,
                                Transform::from_rotation(Quat::from_rotation_y(a))
                                    .with_scale(Vec3::new(1.85, 0.04, 0.04)),
                            ));
                        }
                    });
            }
            SimVfxKind::CancelFlash => {
                if sota_active {
                    continue;
                }
                // Sleek jade-gold delay-cancel (`dc`) snap ring around the hero
                let dc_mat = hdr_mat(
                    &mut materials,
                    [0.24, 0.94, 0.78],
                    [0.68, 3.1, 2.45],
                    0.88,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(0.45)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.26,
                            motion: VfxMotion::BurstExpand {
                                start_s: 0.55,
                                end_s: r,
                                rise_speed: 0.25,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(dc_mat),
                            NotShadowCaster,
                        ));
                    });
            }
            SimVfxKind::ChestLootBurst => {
                // Soft vertical Fresnel + silk-shimmer WESL triumph pillar (zero blunt top cutoff)
                // layered with glowing gilded flare & ground `八卦` rune seal on chest open.
                let outer_silk = wuxia_mats.add(WuxiaVfxMaterial {
                    fx: WuxiaVfxParams {
                        core_hdr: Vec4::new(h[0] * 0.72, h[1] * 0.72, h[2] * 0.72, 0.76),
                        rim_color: Vec4::new(
                            ev.color_rgb[0] * 1.15,
                            ev.color_rgb[1] * 0.68,
                            ev.color_rgb[2] * 0.22,
                            0.12,
                        ),
                        scroll_params: Vec4::new(1.4, 2.8, 5.2, 0.0),
                        shape_params: Vec4::new(0.0, 2.0, 0.15, 0.0),
                    },
                });
                let inner_core = wuxia_mats.add(WuxiaVfxMaterial {
                    fx: WuxiaVfxParams {
                        core_hdr: Vec4::new(h[0] * 1.12, h[1] * 1.05, h[2] * 0.92, 0.94),
                        rim_color: Vec4::new(h[0] * 0.65, h[1] * 0.50, h[2] * 0.20, 0.08),
                        scroll_params: Vec4::new(-2.0, 4.1, 7.4, 0.6),
                        shape_params: Vec4::new(0.0, 2.0, 0.12, 0.0),
                    },
                });
                commands
                    .spawn((
                        Transform::from_translation(pos),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.96,
                            motion: VfxMotion::ThunderColumn { base_r: r },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.open_beam_tube.clone()),
                            MeshMaterial3d(outer_silk.clone()),
                            AnimatedWuxiaMat {
                                handle: outer_silk,
                                age: 0.0,
                                lifetime: 0.96,
                                base_cut: 0.0,
                            },
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.08, 0.0)
                                .with_scale(Vec3::new(0.86, 6.8, 0.86)),
                        ));
                        p.spawn((
                            Mesh3d(assets.open_beam_tube.clone()),
                            MeshMaterial3d(inner_core.clone()),
                            AnimatedWuxiaMat {
                                handle: inner_core,
                                age: 0.0,
                                lifetime: 0.96,
                                base_cut: 0.0,
                            },
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.08, 0.0)
                                .with_scale(Vec3::new(0.34, 8.6, 0.34)),
                        ));
                        if !sim.combat_physics_v2_enabled {
                            p.spawn((
                                Mesh3d(assets.decal_quad.clone()),
                                MeshMaterial3d(assets.aura_flare_gold_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(0.0, 0.38, 0.0).with_scale(Vec3::splat(2.7)),
                            ));
                        }
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.bagua_gold_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::splat(2.3)),
                        ));
                    });
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 1.8,
                    ev.color_rgb,
                    290_000.0,
                    16.0,
                    0.62,
                );
            }
            SimVfxKind::QinggongLeapRing => {
                if sota_active {
                    continue;
                }
                // Crisp trait-tinted silk-wind cloud-step ring + rising inner qi ring beneath hero's boots
                let ring_outer = hdr_mat(&mut materials, ev.color_rgb, h, 0.90, true);
                let ring_inner = hdr_mat(
                    &mut materials,
                    [0.98, 0.99, 1.0],
                    [h[0] * 1.15, h[1] * 1.15, h[2] * 1.15],
                    0.82,
                    true,
                );
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(ring_outer),
                    NotShadowCaster,
                    Transform::from_translation(pos + Vec3::Y * 0.08).with_scale(Vec3::splat(0.38)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.44,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.40,
                            end_s: r * 1.35,
                            rise_speed: 0.55,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.ring_thin.clone()),
                    MeshMaterial3d(ring_inner),
                    NotShadowCaster,
                    Transform::from_translation(pos + Vec3::Y * 0.22).with_scale(Vec3::splat(0.28)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.36,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.28,
                            end_s: r * 0.92,
                            rise_speed: 1.85,
                        },
                    },
                ));
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 0.6,
                    ev.color_rgb,
                    64_000.0,
                    7.5,
                    0.26,
                );
            }
            SimVfxKind::GaibangDragonAoE => {
                // ASTONISHING `丐帮绝学 · 天下无狗` (TLBB Homage):
                // Tectonic emerald-gold Bagua earth-rupture + 14 obsidian-jade ground spikes +
                // THREE colossal articulated 3D coiling Spirit Dragons bursting & roaring up through the ground!
                let ground_center = Vec3::new(pos.x, (pos.y - 0.55).max(0.06), pos.z);
                let jade_ring = hdr_mat(
                    &mut materials,
                    [0.16, 0.98, 0.66],
                    [0.36, 3.85, 2.35],
                    0.94,
                    true,
                );
                let gold_ring = hdr_mat(
                    &mut materials,
                    [1.0, 0.84, 0.28],
                    [3.95, 2.75, 0.46],
                    0.92,
                    true,
                );
                let dragon_wisp_mat = hdr_mat(
                    &mut materials,
                    [0.16, 0.98, 0.68],
                    [0.44, 3.65, 2.25],
                    0.62,
                    true,
                );
                let dragon_gold_mat = hdr_mat(
                    &mut materials,
                    [1.0, 0.86, 0.30],
                    [3.95, 2.65, 0.42],
                    0.78,
                    true,
                );
                let earth_spike_mat = hdr_mat(
                    &mut materials,
                    [0.06, 0.22, 0.18],
                    [0.14, 1.18, 0.76],
                    0.94,
                    false,
                );
                // 1. Massive expanding ground-shatter shockwave rings & counter-rotating emerald/gold Bagua seals
                commands.spawn((
                    Mesh3d(assets.decal_quad.clone()),
                    MeshMaterial3d(assets.bagua_jade_mat.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground_center + Vec3::Y * 0.05)
                        .with_scale(Vec3::splat(r * 0.52)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 1.65,
                        motion: VfxMotion::WhirlSpin {
                            spin_speed: 2.2,
                            start_s: r * 0.55,
                            end_s: r * 1.18,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.decal_quad.clone()),
                    MeshMaterial3d(assets.bagua_gold_mat.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground_center + Vec3::Y * 0.08)
                        .with_scale(Vec3::splat(r * 0.38)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 1.55,
                        motion: VfxMotion::WhirlSpin {
                            spin_speed: -3.1,
                            start_s: r * 0.38,
                            end_s: r * 0.88,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.ring_thick.clone()),
                    MeshMaterial3d(jade_ring.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground_center + Vec3::Y * 0.14)
                        .with_scale(Vec3::splat(1.0)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.78,
                        motion: VfxMotion::BurstExpand {
                            start_s: 1.1,
                            end_s: r * 1.32,
                            rise_speed: 0.35,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(gold_ring.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground_center + Vec3::Y * 0.30)
                        .with_scale(Vec3::splat(0.9)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.92,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.9,
                            end_s: r * 1.48,
                            rise_speed: 1.45,
                        },
                    },
                ));
                // 2. 14 Jagged obsidian-jade tectonic earth shards erupting radially from the torn ground
                for k in 0..14 {
                    let a = (k as f32 / 14.0) * std::f32::consts::TAU + yaw_rad;
                    let dist = r * if k % 2 == 0 { 0.82 } else { 0.46 };
                    let h_spike = if k % 2 == 0 { 2.35 } else { 1.68 };
                    commands.spawn((
                        Mesh3d(assets.cone.clone()),
                        MeshMaterial3d(if k % 3 == 0 {
                            dragon_gold_mat.clone()
                        } else {
                            earth_spike_mat.clone()
                        }),
                        NotShadowCaster,
                        Transform::from_translation(
                            ground_center
                                + Vec3::new(a.cos() * dist, h_spike * 0.38, a.sin() * dist),
                        )
                        .with_rotation(Quat::from_rotation_y(-a) * Quat::from_rotation_z(-0.28))
                        .with_scale(Vec3::new(0.42, h_spike, 0.42)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 1.25,
                            motion: VfxMotion::FrostErupt {
                                final_scale: 0.52 + (k % 3) as f32 * 0.14,
                            },
                        },
                    ));
                }
                // 3. M77 THREE sculpted Blender 5.3.0 Earth-Breaching Emerald-Gold Spirit Dragons
                //    evenly spaced 120° apart framing the fractured Bagua array + delicate trailing qi wisps!
                let dragon_specs: &[(f32, f32, f32, f32)] = &[
                    (0.35, (r * 0.92).max(5.9), 4.10, 0.00),
                    (
                        0.35 + std::f32::consts::TAU / 3.0,
                        (r * 0.92).max(5.9),
                        4.55,
                        0.02,
                    ),
                    (
                        0.35 + std::f32::consts::TAU * 2.0 / 3.0,
                        (r * 0.92).max(5.9),
                        3.85,
                        0.04,
                    ),
                ];
                for &(ang_off, radial_span, arch_height, start_delay) in dragon_specs {
                    let orbit_angle = yaw_rad + ang_off;
                    for seg_idx in 0u8..6 {
                        let frac = f32::from(seg_idx) / 5.0;
                        let base_scale = if seg_idx == 0 {
                            1.18
                        } else {
                            (0.18 - frac * 0.12).max(0.05)
                        };
                        let init_p = dragon_surge_pos(
                            ground_center,
                            orbit_angle,
                            radial_span,
                            arch_height,
                            0.01,
                        );
                        let motion = VfxMotion::DragonSurge {
                            center: ground_center,
                            orbit_angle,
                            seg_idx,
                            radial_span,
                            arch_height,
                            base_scale,
                            start_delay,
                        };
                        if seg_idx == 0 {
                            commands
                                .spawn((
                                    Transform::from_translation(init_p)
                                        .with_scale(Vec3::splat(base_scale)),
                                    Visibility::Visible,
                                    ActiveVfx {
                                        age: 0.0,
                                        lifetime: 1.95,
                                        motion,
                                    },
                                ))
                                .with_children(|hd| {
                                    hd.spawn((
                                        WorldAssetRoot(assets.glb_m77_tianxia_earth_dragon.clone()),
                                        Transform::IDENTITY,
                                    ));
                                    hd.spawn((
                                        PointLight {
                                            color: Color::srgb(0.36, 1.0, 0.68),
                                            intensity: 38_000.0,
                                            range: 14.0,
                                            shadow_maps_enabled: false,
                                            ..default()
                                        },
                                        Transform::from_xyz(0.0, 0.4, -0.6),
                                    ));
                                });
                        } else {
                            let wisp_mat = if seg_idx % 2 == 1 {
                                dragon_gold_mat.clone()
                            } else {
                                dragon_wisp_mat.clone()
                            };
                            commands
                                .spawn((
                                    Transform::from_translation(init_p)
                                        .with_scale(Vec3::splat(base_scale)),
                                    Visibility::Visible,
                                    ActiveVfx {
                                        age: 0.0,
                                        lifetime: 1.95,
                                        motion,
                                    },
                                ))
                                .with_children(|seg| {
                                    seg.spawn((
                                        Mesh3d(assets.sphere.clone()),
                                        MeshMaterial3d(wisp_mat),
                                        NotShadowCaster,
                                        Transform::from_scale(Vec3::new(0.85, 0.72, 1.95)),
                                    ));
                                });
                        }
                    }
                }
                spawn_flash(
                    &mut commands,
                    ground_center + Vec3::Y * 3.0,
                    [0.24, 1.0, 0.68],
                    850_000.0,
                    26.0,
                    1.45,
                );
            }
            SimVfxKind::FeilongOrbitBurst => {
                // `丐帮 · 飞龙在天` blazing golden-vermilion dragon-aura activation burst!
                let gold_ring = hdr_mat(
                    &mut materials,
                    [1.0, 0.80, 0.24],
                    [4.2, 2.6, 0.45],
                    0.92,
                    true,
                );
                let crim_ring = hdr_mat(
                    &mut materials,
                    [1.0, 0.36, 0.12],
                    [3.8, 1.15, 0.20],
                    0.88,
                    true,
                );
                commands.spawn((
                    Mesh3d(assets.ring_thick.clone()),
                    MeshMaterial3d(gold_ring),
                    NotShadowCaster,
                    Transform::from_translation(pos).with_scale(Vec3::splat(0.8)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.62,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.85,
                            end_s: r * 1.18,
                            rise_speed: 0.9,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(crim_ring),
                    NotShadowCaster,
                    Transform::from_translation(pos + Vec3::Y * 0.45).with_scale(Vec3::splat(0.6)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.72,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.70,
                            end_s: r * 1.32,
                            rise_speed: 1.6,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.decal_quad.clone()),
                    MeshMaterial3d(assets.bagua_gold_mat.clone()),
                    NotShadowCaster,
                    Transform::from_translation(Vec3::new(pos.x, (pos.y - 0.80).max(0.08), pos.z))
                        .with_scale(Vec3::splat(r * 0.52)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.95,
                        motion: VfxMotion::WhirlSpin {
                            spin_speed: 3.6,
                            start_s: r * 0.58,
                            end_s: r * 1.04,
                        },
                    },
                ));
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 1.2,
                    [1.0, 0.72, 0.20],
                    420_000.0,
                    18.0,
                    0.65,
                );
            }
            SimVfxKind::LiumaiWaveCast => {
                if sota_active {
                    continue;
                }
                // Crisp high-tempo cyan finger-Qi muzzle flash ring
                let muzzle_mat = hdr_mat(
                    &mut materials,
                    [0.24, 0.90, 1.0],
                    [1.4, 4.8, 6.2],
                    0.88,
                    true,
                );
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(muzzle_mat),
                    NotShadowCaster,
                    Transform::from_translation(pos)
                        .with_rotation(rot * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::splat(0.28)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.22,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.26,
                            end_s: 1.22,
                            rise_speed: 0.0,
                        },
                    },
                ));
            }
            SimVfxKind::ZhongchongBazooka => {
                // COLOSSAL `大理天龙 · 中冲剑 · 破军重炮`: 16 m piercing Qi bazooka railgun corridor!
                let beam_len = r.clamp(12.0, 17.0);
                let core_white = hdr_mat(
                    &mut materials,
                    [1.0, 0.95, 0.82],
                    [7.2, 5.4, 2.2],
                    0.96,
                    true,
                );
                let outer_crim = hdr_mat(
                    &mut materials,
                    [1.0, 0.34, 0.10],
                    [5.8, 1.75, 0.28],
                    0.88,
                    true,
                );
                let shock_gold = hdr_mat(
                    &mut materials,
                    [1.0, 0.84, 0.28],
                    [5.2, 3.6, 0.65],
                    0.92,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_rotation(rot),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.86,
                            motion: VfxMotion::BazookaHold,
                        },
                    ))
                    .with_children(|b| {
                        // Inner white-hot railgun beam core (`+X` forward via -PI/2 Z rotation of Y-up tube)
                        b.spawn((
                            Mesh3d(assets.open_beam_tube.clone()),
                            MeshMaterial3d(core_white.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.4, 0.0, 0.0)
                                .with_rotation(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2))
                                .with_scale(Vec3::new(0.42, beam_len, 0.42)),
                        ));
                        // Blazing crimson-vermilion outer bazooka cannon energy sheath
                        b.spawn((
                            Mesh3d(assets.open_beam_tube.clone()),
                            MeshMaterial3d(outer_crim.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.3, 0.0, 0.0)
                                .with_rotation(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2))
                                .with_scale(Vec3::new(1.12, beam_len + 0.4, 1.12)),
                        ));
                        // Soft Fresnel ink-ribbon muzzle flare shell right in front of caster
                        let muzzle_shell = wuxia_fresnel_shell_mat(
                            &mut wuxia_mats,
                            [2.6, 1.35, 0.48],
                            0.64,
                            [0.14, 0.03, 0.02],
                            0.20,
                            [4.2, -2.6, 5.4],
                            0.14,
                        );
                        b.spawn((
                            Mesh3d(assets.sphere.clone()),
                            MeshMaterial3d(muzzle_shell.clone()),
                            AnimatedWuxiaMat {
                                handle: muzzle_shell,
                                age: 0.0,
                                lifetime: 0.42,
                                base_cut: 0.14,
                            },
                            NotShadowCaster,
                            Transform::from_xyz(0.75, 0.0, 0.0).with_scale(Vec3::splat(0.86)),
                        ));
                        // 6 crisp hollow high-caliber recoil shockwave rings floating clear above floor!
                        for k in 0..6 {
                            let dx = 1.6 + k as f32 * 2.50;
                            let ring_r = 0.72 + (k as f32) * 0.08;
                            b.spawn((
                                Mesh3d(assets.ring_razor.clone()),
                                MeshMaterial3d(if k % 2 == 0 {
                                    shock_gold.clone()
                                } else {
                                    outer_crim.clone()
                                }),
                                NotShadowCaster,
                                Transform::from_xyz(dx, 0.0, 0.0)
                                    .with_rotation(Quat::from_rotation_z(
                                        std::f32::consts::FRAC_PI_2,
                                    ))
                                    .with_scale(Vec3::splat(ring_r)),
                            ));
                        }
                    });
                let mid_beam = pos + Vec3::new(yaw_rad.cos() * 6.5, 0.6, -yaw_rad.sin() * 6.5);
                spawn_flash(
                    &mut commands,
                    mid_beam,
                    [1.0, 0.48, 0.16],
                    760_000.0,
                    24.0,
                    0.72,
                );
            }
            SimVfxKind::ShaoshangControlPulse => {
                if sota_active {
                    continue;
                }
                // SLEEK, LOW-PROFILE `大理天龙 · 少商剑 · 绝脉寒波`:
                // Razor-clean ground-hugging indigo-cyan tactical control pulse (zero vertical clutter!)
                let ground_p = Vec3::new(pos.x, pos.y + 0.04, pos.z);
                let pulse_outer = hdr_mat(
                    &mut materials,
                    [0.32, 0.72, 1.0],
                    [1.1, 3.2, 5.8],
                    0.86,
                    true,
                );
                let pulse_inner = hdr_mat(
                    &mut materials,
                    [0.64, 0.88, 1.0],
                    [1.8, 3.8, 5.2],
                    0.74,
                    true,
                );
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(pulse_outer),
                    NotShadowCaster,
                    Transform::from_translation(ground_p).with_scale(Vec3::splat(0.5)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.56,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.65,
                            end_s: r * 1.08,
                            rise_speed: 0.08,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.ring_thin.clone()),
                    MeshMaterial3d(pulse_inner),
                    NotShadowCaster,
                    Transform::from_translation(ground_p + Vec3::Y * 0.04)
                        .with_scale(Vec3::splat(0.4)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.48,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.45,
                            end_s: r * 0.72,
                            rise_speed: 0.04,
                        },
                    },
                ));
                spawn_flash(
                    &mut commands,
                    ground_p + Vec3::Y * 0.7,
                    [0.34, 0.72, 1.0],
                    160_000.0,
                    12.0,
                    0.42,
                );
            }
            SimVfxKind::GuqinResonance => {
                // The musician's pulse lives on the rig. The travelling
                // filaments originate at the simulation's strike midpoint.
                if live_flash_lights < 2 {
                    spawn_flash(&mut commands, pos, ev.color_rgb, 8_000., 3.2, 0.24);
                    live_flash_lights += 1;
                }
            }
            SimVfxKind::StarChartMythicArray => {
                // ASTONISHING `武当星宿 · 北斗神兽天象阵`:
                // 1) Rotating Big Dipper (`北斗七星`) Astrology Constellation Floor Chart
                // 2) Towering 3D Translucent Celestial Mythic Spirit Guardian (`白虎 / 麒麟` Illusion)
                // 3) Sky-Falling Celestial Starlight Swords!
                let ground_center = Vec3::new(pos.x, pos.y.max(0.08), pos.z);
                let star_azure = hdr_mat(
                    &mut materials,
                    [0.38, 0.72, 1.0],
                    [1.6, 3.4, 6.2],
                    0.90,
                    true,
                );
                // 1. Expanding astral zodiac halo rings around Big Dipper chart
                commands.spawn((
                    Mesh3d(assets.ring_thick.clone()),
                    MeshMaterial3d(star_azure),
                    NotShadowCaster,
                    Transform::from_translation(ground_center + Vec3::Y * 0.08)
                        .with_scale(Vec3::splat(1.2)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.92,
                        motion: VfxMotion::BurstExpand {
                            start_s: 1.2,
                            end_s: r * 1.12,
                            rise_speed: 0.25,
                        },
                    },
                ));
                // 2. M77 Towering Sculpted Blender 5.3.0 Astral Star-Qilin / White-Tiger Guardian
                //    with floating Seven-Star Big Dipper Crown (`武当星宿 · 北斗神兽天象阵`)!
                let heroic_yaw = -0.68f32;
                let heroic_rot = Quat::from_rotation_y(heroic_yaw);
                commands
                    .spawn((
                        Transform::from_translation(ground_center + Vec3::Y * 1.8)
                            .with_rotation(heroic_rot)
                            .with_scale(Vec3::splat(0.64)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 2.35,
                            motion: VfxMotion::MythicAscend {
                                base_pos: ground_center,
                                yaw_rad: heroic_yaw,
                            },
                        },
                    ))
                    .with_children(|m_ent| {
                        m_ent.spawn((
                            WorldAssetRoot(assets.glb_m77_beidou_mythic_guardian.clone()),
                            Transform::IDENTITY,
                        ));
                        m_ent.spawn((
                            PointLight {
                                color: Color::srgb(0.42, 0.78, 1.0),
                                intensity: 64_000.0,
                                range: 18.0,
                                shadow_maps_enabled: false,
                                ..default()
                            },
                            Transform::from_xyz(0.5, 1.8, 0.0),
                        ));
                    });
                spawn_flash(
                    &mut commands,
                    ground_center + Vec3::Y * 4.0,
                    [0.54, 0.76, 1.0],
                    860_000.0,
                    28.0,
                    1.65,
                );
            }
            SimVfxKind::LingboMirageRing => {
                if sota_active {
                    continue;
                }
                // `逍遥派 · 凌波洛神阵`: 5 luminous jade-ink mirage clones + twin sweeping lotus waves
                let jade_core = hdr_mat(
                    &mut materials,
                    [0.28, 0.94, 0.86],
                    [1.4, 5.2, 4.6],
                    0.84,
                    true,
                );
                let jade_rim = hdr_mat(
                    &mut materials,
                    [0.68, 1.0, 0.94],
                    [2.2, 5.8, 5.4],
                    0.92,
                    true,
                );
                let ground = Vec3::new(
                    pos.x,
                    if let Some(floor_mm) = crate::actors::active_subterranean_floor_mm(sim) {
                        m(floor_mm) + 0.08
                    } else {
                        pos.y.max(0.08)
                    },
                    pos.z,
                );
                commands.spawn((
                    Mesh3d(assets.ring_thick.clone()),
                    MeshMaterial3d(jade_rim.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground + Vec3::Y * 0.08)
                        .with_scale(Vec3::splat(1.0)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.85,
                        motion: VfxMotion::BurstExpand {
                            start_s: 1.0,
                            end_s: r * 1.12,
                            rise_speed: 0.2,
                        },
                    },
                ));
                for k in 0..5 {
                    let ang = k as f32 * (std::f32::consts::TAU / 5.0);
                    let mp =
                        ground + Vec3::new(ang.cos() * (r * 0.62), 0.95, ang.sin() * (r * 0.62));
                    commands.spawn((
                        Mesh3d(assets.cyl.clone()),
                        MeshMaterial3d(jade_core.clone()),
                        NotShadowCaster,
                        Transform::from_translation(mp)
                            .with_rotation(Quat::from_rotation_y(-ang))
                            .with_scale(Vec3::new(0.42, 1.85, 0.28)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 1.15,
                            motion: VfxMotion::FadeGhost,
                        },
                    ));
                    commands.spawn((
                        Mesh3d(assets.sphere.clone()),
                        MeshMaterial3d(jade_rim.clone()),
                        NotShadowCaster,
                        Transform::from_translation(mp + Vec3::Y * 1.05)
                            .with_scale(Vec3::splat(0.24)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 1.15,
                            motion: VfxMotion::FadeGhost,
                        },
                    ));
                }
                spawn_flash(
                    &mut commands,
                    ground + Vec3::Y * 2.2,
                    [0.24, 0.94, 0.86],
                    520_000.0,
                    20.0,
                    0.85,
                );
            }
            SimVfxKind::GoldenPalmBellDome => {
                // M79 `少林寺 · 达摩金钟掌`: Sculpted Blender 5.3.0 Song cast-bronze temple bell
                // (`m79_golden_buddha_bell.glb`, 5,108 tris, scalloped lotus rim + dragon finial)
                // + resonant bronze shockwave rings & lotus-seal floor aura!
                let bell_bronze = hdr_mat(
                    &mut materials,
                    [0.92, 0.68, 0.20],
                    [1.6, 1.05, 0.18],
                    0.82,
                    false,
                );
                let bell_rim = hdr_mat(
                    &mut materials,
                    [1.0, 0.86, 0.38],
                    [2.4, 1.75, 0.36],
                    0.62,
                    true,
                );
                let ground = Vec3::new(
                    pos.x,
                    if let Some(floor_mm) = crate::actors::active_subterranean_floor_mm(sim) {
                        m(floor_mm) + 0.08
                    } else {
                        pos.y.max(0.08)
                    },
                    pos.z,
                );
                // Engraved golden lotus-seal floor ring + sculpted Shaolin bronze temple bell
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(bell_bronze.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground + Vec3::Y * 0.10)
                        .with_scale(Vec3::splat(r * 0.68)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 1.45,
                        motion: VfxMotion::WhirlSpin {
                            spin_speed: 1.2,
                            start_s: r * 0.56,
                            end_s: r * 0.74,
                        },
                    },
                ));
                let bell_scale = (r / 5.4).clamp(0.86, 1.22);
                commands.spawn((
                    WorldAssetRoot(assets.glb_m79_golden_buddha_bell.clone()),
                    Transform::from_translation(ground + Vec3::Y * 0.04)
                        .with_scale(Vec3::splat(bell_scale * 0.90)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 1.55,
                        motion: VfxMotion::WhirlSpin {
                            spin_speed: 0.55,
                            start_s: bell_scale * 0.92,
                            end_s: bell_scale * 1.06,
                        },
                    },
                ));
                // 3 crisp razor-thin resonant bronze shock rings (bounded inside bell aura — zero screen washout!)
                for ring_i in 0..3 {
                    commands.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(bell_rim.clone()),
                        NotShadowCaster,
                        Transform::from_translation(
                            ground + Vec3::Y * (0.16 + ring_i as f32 * 0.82),
                        )
                        .with_scale(Vec3::splat(1.2)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.85 + ring_i as f32 * 0.16,
                            motion: VfxMotion::BurstExpand {
                                start_s: 1.5 + ring_i as f32 * 0.30,
                                end_s: r * (0.58 + ring_i as f32 * 0.08),
                                rise_speed: 1.15,
                            },
                        },
                    ));
                }
                spawn_flash(
                    &mut commands,
                    ground + Vec3::Y * 3.2,
                    [1.0, 0.82, 0.28],
                    185_000.0,
                    18.0,
                    1.25,
                );
            }
            SimVfxKind::FrostLotusEruption => {
                // M79 `峨眉派 · 冰魄广寒莲`: Sculpted Blender 5.3.0 3-tier 24-petal glacial frost lotus
                // (`m79_frost_crystal_lotus.glb`, 2,072 tris, hexagonal crystal dais + glacial spurs)!
                let ice_core = hdr_mat(
                    &mut materials,
                    [0.82, 0.96, 1.0],
                    [3.0, 5.4, 7.4],
                    0.92,
                    true,
                );
                let ground = Vec3::new(
                    pos.x,
                    if let Some(floor_mm) = crate::actors::active_subterranean_floor_mm(sim) {
                        m(floor_mm) + 0.08
                    } else {
                        pos.y.max(0.08)
                    },
                    pos.z,
                );
                commands.spawn((
                    Mesh3d(assets.ring_thick.clone()),
                    MeshMaterial3d(ice_core.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground + Vec3::Y * 0.08)
                        .with_scale(Vec3::splat(1.0)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 1.15,
                        motion: VfxMotion::BurstExpand {
                            start_s: 1.0,
                            end_s: r * 1.10,
                            rise_speed: 0.32,
                        },
                    },
                ));
                let lotus_scale = (r / 3.8).clamp(0.95, 1.55);
                commands.spawn((
                    WorldAssetRoot(assets.glb_m79_frost_crystal_lotus.clone()),
                    Transform::from_translation(ground + Vec3::Y * 0.04).with_scale(Vec3::new(
                        lotus_scale,
                        lotus_scale * 0.12,
                        lotus_scale,
                    )),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 1.60,
                        motion: VfxMotion::FrostErupt {
                            final_scale: lotus_scale,
                        },
                    },
                ));
                spawn_flash(
                    &mut commands,
                    ground + Vec3::Y * 2.6,
                    [0.56, 0.92, 1.0],
                    720_000.0,
                    24.0,
                    1.35,
                );
            }
            SimVfxKind::PeachBlossomDance => {
                // `姑苏醉仙 · 落英醉仙舞`: swirling crimson-pink peach blossom tempest + dual sword ribbons
                let petal_pink = hdr_mat(
                    &mut materials,
                    [1.0, 0.54, 0.72],
                    [5.8, 2.2, 3.8],
                    0.90,
                    true,
                );
                let blossom_gold = hdr_mat(
                    &mut materials,
                    [1.0, 0.84, 0.52],
                    [6.2, 4.4, 1.8],
                    0.92,
                    true,
                );
                let ground = Vec3::new(
                    pos.x,
                    if let Some(floor_mm) = crate::actors::active_subterranean_floor_mm(sim) {
                        m(floor_mm) + 0.10
                    } else {
                        pos.y.max(0.10)
                    },
                    pos.z,
                );
                for tier in 0..3 {
                    commands.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(if tier == 1 {
                            blossom_gold.clone()
                        } else {
                            petal_pink.clone()
                        }),
                        NotShadowCaster,
                        Transform::from_translation(ground + Vec3::Y * (0.45 + tier as f32 * 1.15))
                            .with_rotation(Quat::from_euler(
                                EulerRot::XYZ,
                                0.14 * (tier as f32 - 1.0),
                                0.0,
                                0.10,
                            ))
                            .with_scale(Vec3::splat(r * (0.62 + tier as f32 * 0.20))),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 1.25,
                            motion: VfxMotion::WhirlSpin {
                                spin_speed: 6.2 - tier as f32 * 1.1,
                                start_s: r * 0.42,
                                end_s: r * (0.95 + tier as f32 * 0.14),
                            },
                        },
                    ));
                }
                for k in 0..16 {
                    let ang = k as f32 * (std::f32::consts::TAU / 16.0);
                    let pr = r * (0.28 + (k % 4) as f32 * 0.20);
                    let py = 0.75 + (k % 5) as f32 * 0.65;
                    commands.spawn((
                        Mesh3d(assets.crescent_ink.clone()),
                        MeshMaterial3d(petal_pink.clone()),
                        NotShadowCaster,
                        Transform::from_translation(
                            ground + Vec3::new(ang.cos() * pr, py, ang.sin() * pr),
                        )
                        .with_rotation(Quat::from_euler(EulerRot::YXZ, -ang, 0.45, 0.35))
                        .with_scale(Vec3::splat(0.95)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 1.10,
                            motion: VfxMotion::BladeSweep {
                                spin_speed: 4.8,
                                forward_speed: 1.2,
                                yaw_rad: ang,
                            },
                        },
                    ));
                }
                spawn_flash(
                    &mut commands,
                    ground + Vec3::Y * 2.4,
                    [1.0, 0.56, 0.74],
                    760_000.0,
                    24.0,
                    1.15,
                );
            }
            SimVfxKind::ActivityEmoteBurst => {
                if sota_active && sim.combat_physics_v2_enabled {
                    continue;
                }
                // Crisp lightweight luminous ring / aroma halo marking all 13 living-world activities
                let act_mat = hdr_mat(&mut materials, ev.color_rgb, ev.hdr_rgb, 0.86, true);
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(act_mat),
                    NotShadowCaster,
                    Transform::from_translation(pos).with_scale(Vec3::splat(0.45)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.78,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.45,
                            end_s: r.min(2.1),
                            rise_speed: 1.15,
                        },
                    },
                ));
            }
            SimVfxKind::AzureDragonTornado => {
                // M33 `武当神兽 · 苍龙破九霄`: sculpted Blender 5.3 Mythic Azure-Gold Winged Dragon (`盘云应龙`)
                // ascending inside a custom WESL Mode-6 domain-warped volumetric swirling storm tornado!
                let ground = Vec3::new(
                    pos.x,
                    if let Some(floor_mm) = crate::actors::active_subterranean_floor_mm(sim) {
                        m(floor_mm) + 0.08
                    } else {
                        pos.y.max(0.08)
                    },
                    pos.z,
                );
                commands.spawn((
                    WorldAssetRoot(assets.glb_spirit_dragon.clone()),
                    Transform::from_translation(ground + Vec3::Y * 0.35)
                        .with_rotation(Quat::from_rotation_y(yaw_rad - 0.65))
                        .with_scale(Vec3::splat(1.38)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 2.35,
                        motion: VfxMotion::MythicAscend {
                            base_pos: ground + Vec3::Y * 0.25,
                            yaw_rad: yaw_rad - 0.65,
                        },
                    },
                ));
                // Inner & outer Mode-6 volumetric swirling cyan-gold tornado sheaths
                for (rad_m, h_m, core, rim, scroll_x) in [
                    (
                        r * 0.44,
                        7.4,
                        Vec4::new(0.42, 2.85, 3.65, 0.78),
                        Vec4::new(0.06, 0.26, 0.42, 0.20),
                        4.2,
                    ),
                    (
                        r * 0.74,
                        5.8,
                        Vec4::new(2.85, 2.25, 0.52, 0.56),
                        Vec4::new(0.14, 0.52, 0.64, 0.24),
                        -3.4,
                    ),
                ] {
                    let vmat = wuxia_mats.add(WuxiaVfxMaterial {
                        fx: WuxiaVfxParams {
                            core_hdr: core,
                            rim_color: rim,
                            scroll_params: Vec4::new(scroll_x, 2.8, 4.6, 0.0),
                            shape_params: Vec4::new(0.28, 6.0, 0.22, 0.0),
                        },
                    });
                    commands.spawn((
                        Mesh3d(assets.open_beam_tube.clone()),
                        MeshMaterial3d(vmat.clone()),
                        NotShadowCaster,
                        Transform::from_translation(ground + Vec3::Y * 0.10)
                            .with_scale(Vec3::new(rad_m, h_m, rad_m)),
                        AnimatedWuxiaMat {
                            handle: vmat,
                            age: 0.0,
                            lifetime: 2.10,
                            base_cut: 0.24,
                        },
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 2.10,
                            motion: VfxMotion::WhirlSpin {
                                spin_speed: scroll_x * 0.45,
                                start_s: 0.85,
                                end_s: 1.12,
                            },
                        },
                    ));
                }
                let az_ring = hdr_mat(
                    &mut materials,
                    [0.34, 0.92, 1.0],
                    [2.4, 5.8, 7.4],
                    0.94,
                    true,
                );
                for ri in 0..3 {
                    commands.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(az_ring.clone()),
                        NotShadowCaster,
                        Transform::from_translation(ground + Vec3::Y * (0.14 + ri as f32 * 0.95))
                            .with_scale(Vec3::splat(1.2)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 1.25 + ri as f32 * 0.22,
                            motion: VfxMotion::BurstExpand {
                                start_s: 1.4,
                                end_s: r * (1.05 + ri as f32 * 0.14),
                                rise_speed: 1.85,
                            },
                        },
                    ));
                }
                spawn_flash(
                    &mut commands,
                    ground + Vec3::Y * 4.4,
                    [0.36, 0.92, 1.0],
                    1_050_000.0,
                    32.0,
                    1.65,
                );
            }
            SimVfxKind::SubstanceReactionBurst => {
                if sota_active {
                    continue;
                }
                // Mode-6 volumetric fire/frost/lightning/jade plume + shockwave ring
                let ground = Vec3::new(
                    pos.x,
                    if let Some(floor_mm) = crate::actors::active_subterranean_floor_mm(sim) {
                        m(floor_mm) + 0.08
                    } else {
                        pos.y.max(0.08)
                    },
                    pos.z,
                );
                let vmat = wuxia_mats.add(WuxiaVfxMaterial {
                    fx: WuxiaVfxParams {
                        core_hdr: Vec4::new(h[0] * 0.58, h[1] * 0.58, h[2] * 0.58, 0.86),
                        rim_color: Vec4::new(
                            ev.color_rgb[0] * 0.24,
                            ev.color_rgb[1] * 0.24,
                            ev.color_rgb[2] * 0.24,
                            0.22,
                        ),
                        scroll_params: Vec4::new(3.2, 3.6, 5.2, 0.0),
                        shape_params: Vec4::new(0.24, 6.0, 0.22, 0.0),
                    },
                });
                commands.spawn((
                    Mesh3d(assets.open_beam_tube.clone()),
                    MeshMaterial3d(vmat.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground + Vec3::Y * 0.08).with_scale(Vec3::new(
                        r * 0.42,
                        3.8,
                        r * 0.42,
                    )),
                    AnimatedWuxiaMat {
                        handle: vmat,
                        age: 0.0,
                        lifetime: 1.15,
                        base_cut: 0.22,
                    },
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 1.15,
                        motion: VfxMotion::WhirlSpin {
                            spin_speed: 2.2,
                            start_s: 0.65,
                            end_s: 1.18,
                        },
                    },
                ));
                let rmat = hdr_mat(&mut materials, ev.color_rgb, h, 0.92, true);
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(rmat),
                    NotShadowCaster,
                    Transform::from_translation(ground + Vec3::Y * 0.14)
                        .with_scale(Vec3::splat(0.7)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.92,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.8,
                            end_s: r * 1.12,
                            rise_speed: 0.95,
                        },
                    },
                ));
                spawn_flash(
                    &mut commands,
                    ground + Vec3::Y * 1.8,
                    ev.color_rgb,
                    680_000.0,
                    22.0,
                    0.95,
                );
            }
            SimVfxKind::HoofDustPuff => {
                let dmat = hdr_mat(
                    &mut materials,
                    [0.72, 0.64, 0.52],
                    [0.52, 0.46, 0.36],
                    0.42,
                    false,
                );
                commands.spawn((
                    Mesh3d(assets.ring_thin.clone()),
                    MeshMaterial3d(dmat),
                    NotShadowCaster,
                    Transform::from_translation(pos).with_scale(Vec3::splat(0.32)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.45,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.32,
                            end_s: 1.05,
                            rise_speed: 0.35,
                        },
                    },
                ));
            }
            SimVfxKind::PerilousWarningSeal => {
                if sota_active && sim.combat_physics_v2_enabled {
                    continue;
                }
                // M80 Sekiro crimson-gold sculpted 3D `危` Perilous attack crest flaring overhead!
                let warn_ring = hdr_mat(
                    &mut materials,
                    [1.0, 0.16, 0.12],
                    [4.2, 0.42, 0.24],
                    0.85,
                    true,
                );
                commands.spawn((
                    WorldAssetRoot(assets.glb_m80_perilous_kanji_seal.clone()),
                    Transform::from_translation(pos + Vec3::Y * 0.45).with_scale(Vec3::splat(0.95)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.92,
                        motion: VfxMotion::WhirlSpin {
                            spin_speed: 0.35,
                            start_s: 0.85,
                            end_s: 1.28,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(warn_ring),
                    NotShadowCaster,
                    Transform::from_translation(pos).with_scale(Vec3::splat(0.8)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.58,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.75,
                            end_s: 2.35,
                            rise_speed: 0.35,
                        },
                    },
                ));
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 0.5,
                    [1.0, 0.18, 0.12],
                    140_000.0,
                    12.0,
                    0.48,
                );
            }
            SimVfxKind::SanfenTriElementSphere => {
                // Wave-23 (`W23-5` anti-slop): Strictly Xiongba (`XiongZhenShanhe`) Phase-3 ONLY!
                // NEVER photobomb `Jiansheng`'s 64-sword Mandala or any other boss, and replace the
                // blinding opaque gyro-orb GLB with 3 translucent counter-orbiting Song silk qi-ribbons!
                let is_xiongba_p3 = sim.wuxia_gauntlet.active_boss().is_some_and(|b| {
                    b.kind == jianghu_sim::WuxiaLegendBossId::XiongZhenShanhe && b.phase >= 3
                });
                if !is_xiongba_p3 {
                    continue;
                }
                let ribbon_cfgs: [([f32; 3], [f32; 3], f32, f32); 3] = [
                    // Frost-jade wind ribbon
                    ([0.24, 0.88, 0.82], [0.06, 0.14, 0.16], 0.35, 1.8),
                    // Warm gold-amber cloud ribbon
                    ([1.42, 1.04, 0.34], [0.16, 0.10, 0.04], 0.92, -2.2),
                    // Pale misty celadon ice ribbon
                    ([0.78, 1.28, 1.36], [0.08, 0.12, 0.15], 1.48, 2.5),
                ];
                let orb_scale = (r / 5.4).clamp(0.82, 1.22);
                for (idx, (core_rgb, rim_rgb, y_off, spin)) in ribbon_cfgs.into_iter().enumerate() {
                    let c = calibrate_vfx_hdr_rgb(core_rgb, 1.55);
                    let rmat = wuxia_mats.add(WuxiaVfxMaterial {
                        fx: WuxiaVfxParams {
                            core_hdr: Vec4::new(c[0], c[1], c[2], 0.42),
                            rim_color: Vec4::new(rim_rgb[0], rim_rgb[1], rim_rgb[2], 0.24),
                            scroll_params: Vec4::new(2.2, 1.4, 4.2, idx as f32 * 0.9),
                            shape_params: Vec4::new(0.16, 0.0, 0.18, 1.0),
                        },
                    });
                    let tilt_x = match idx {
                        0 => 0.32,
                        1 => -0.44,
                        _ => 0.18,
                    };
                    let tilt_z = match idx {
                        0 => -0.24,
                        1 => 0.36,
                        _ => -0.38,
                    };
                    commands.spawn((
                        Mesh3d(assets.crescent_slim.clone()),
                        MeshMaterial3d(rmat),
                        NotShadowCaster,
                        Transform::from_translation(pos + Vec3::Y * y_off)
                            .with_rotation(Quat::from_euler(
                                EulerRot::YXZ,
                                idx as f32 * 2.094,
                                tilt_x,
                                tilt_z,
                            ))
                            .with_scale(Vec3::splat(orb_scale * (1.15 + idx as f32 * 0.16))),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 1.45,
                            motion: VfxMotion::WhirlSpin {
                                spin_speed: spin,
                                start_s: orb_scale * (1.05 + idx as f32 * 0.14),
                                end_s: orb_scale * (1.42 + idx as f32 * 0.16),
                            },
                        },
                    ));
                }
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 1.25,
                    [0.82, 0.76, 0.44],
                    46_000.0,
                    11.0,
                    0.85,
                );
            }
            SimVfxKind::SeeThroughCounterFlash => {
                if sota_active && sim.combat_physics_v2_enabled {
                    continue;
                }
                // M80 Black Myth: Wukong `识破重击` / Mikiri Crimson-Gold Counter Shockwave!
                let see_gold = hdr_mat(
                    &mut materials,
                    [1.0, 0.72, 0.20],
                    [4.2, 2.6, 0.45],
                    0.88,
                    true,
                );
                let see_crimson = hdr_mat(
                    &mut materials,
                    [1.0, 0.26, 0.16],
                    [4.6, 0.85, 0.32],
                    0.86,
                    true,
                );
                for (k, mat_h) in [(0, see_gold), (1, see_crimson)] {
                    commands.spawn((
                        Mesh3d(assets.crescent_slim.clone()),
                        MeshMaterial3d(mat_h),
                        NotShadowCaster,
                        Transform::from_translation(pos)
                            .with_rotation(
                                Quat::from_rotation_y(yaw_rad + k as f32 * 0.85)
                                    * Quat::from_rotation_z(0.32 - k as f32 * 0.64),
                            )
                            .with_scale(Vec3::splat(1.4)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.56,
                            motion: VfxMotion::BurstExpand {
                                start_s: 1.2,
                                end_s: (r * 0.68).clamp(2.2, 3.8),
                                rise_speed: 0.4,
                            },
                        },
                    ));
                }
                spawn_flash(&mut commands, pos, [1.0, 0.62, 0.18], 165_000.0, 14.0, 0.42);
            }
            SimVfxKind::ShadowCloneDecoy => {
                if sota_active && sim.combat_physics_v2_enabled {
                    continue;
                }
                // M80 Black Myth: Wukong `聚形散气` Golden Phantom Decoy Burst!
                let ghost_gold = hdr_mat(
                    &mut materials,
                    [1.0, 0.86, 0.34],
                    [3.6, 2.8, 0.65],
                    0.82,
                    true,
                );
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(ghost_gold.clone()),
                    NotShadowCaster,
                    Transform::from_translation(pos).with_scale(Vec3::splat(0.9)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.72,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.9,
                            end_s: 2.9,
                            rise_speed: 1.05,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.open_beam_tube.clone()),
                    MeshMaterial3d(ghost_gold),
                    NotShadowCaster,
                    Transform::from_translation(pos - Vec3::Y * 0.85)
                        .with_scale(Vec3::new(0.46, 1.85, 0.46)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.68,
                        motion: VfxMotion::FadeGhost,
                    },
                ));
            }
            SimVfxKind::DeathblowExecution => {
                if sota_active && sim.combat_physics_v2_enabled {
                    continue;
                }
                // M80 Sekiro/Wuxia `破防绝杀` Cinematic Crimson-Gold Deathblow Finisher Cross!
                let db_crimson = hdr_mat(
                    &mut materials,
                    [1.0, 0.14, 0.12],
                    [5.4, 0.62, 0.32],
                    0.92,
                    true,
                );
                let db_gold = hdr_mat(
                    &mut materials,
                    [1.0, 0.84, 0.28],
                    [4.4, 3.2, 0.55],
                    0.88,
                    true,
                );
                for (ang_z, mat_h) in [(0.52f32, db_crimson.clone()), (-0.52, db_gold.clone())] {
                    commands.spawn((
                        Mesh3d(assets.crescent_slim.clone()),
                        MeshMaterial3d(mat_h),
                        NotShadowCaster,
                        Transform::from_translation(pos)
                            .with_rotation(
                                Quat::from_rotation_y(yaw_rad) * Quat::from_rotation_z(ang_z),
                            )
                            .with_scale(Vec3::splat(1.6)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.78,
                            motion: VfxMotion::BurstExpand {
                                start_s: 1.5,
                                end_s: (r * 0.74).clamp(2.8, 4.4),
                                rise_speed: 0.3,
                            },
                        },
                    ));
                }
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(db_crimson),
                    NotShadowCaster,
                    Transform::from_translation(pos).with_scale(Vec3::splat(1.2)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.85,
                        motion: VfxMotion::BurstExpand {
                            start_s: 1.1,
                            end_s: (r * 0.80).clamp(3.0, 4.8),
                            rise_speed: 0.45,
                        },
                    },
                ));
                spawn_flash(&mut commands, pos, [1.0, 0.24, 0.14], 210_000.0, 18.0, 0.62);
            }
        }
    }
    sim.vfx_queue.clear();
}

/// Evaluates the 3D ground-breaching helical surge path of a `丐帮 · 天下无狗` spirit dragon.
#[inline]
fn dragon_surge_pos(
    center: Vec3,
    orbit_angle: f32,
    radial_span: f32,
    arch_height: f32,
    phase: f32,
) -> Vec3 {
    let p = phase.clamp(0.0, 1.0);
    let r =
        1.45 + (radial_span - 1.45) * p.powf(0.66) + (p * std::f32::consts::TAU * 1.5).sin() * 0.65;
    let swirl = orbit_angle + p * 3.85;
    let breach = if p < 0.08 {
        -0.95 + (p / 0.08) * 2.15
    } else {
        let arch = (p * std::f32::consts::PI).sin().powf(0.55);
        let serpentine = (p * std::f32::consts::TAU * 2.0).sin() * 0.85;
        (0.55 + arch_height * arch + serpentine).max(0.32)
    };
    center + Vec3::new(swirl.cos() * r, breach, swirl.sin() * r)
}

fn spawn_flash(
    commands: &mut Commands,
    pos: Vec3,
    rgb: [f32; 3],
    peak: f32,
    range: f32,
    lifetime: f32,
) {
    let scaled_peak = calibrate_vfx_flash_lumens(peak);
    commands.spawn((
        PointLight {
            color: Color::srgb(rgb[0], rgb[1], rgb[2]),
            intensity: scaled_peak,
            range: range.min(18.0),
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(pos),
        FlashPointLight {
            age: 0.0,
            lifetime,
            peak_intensity: scaled_peak,
        },
    ));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn tick_vfx_and_pools(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    mut assets: ResMut<VfxAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut wuxia_mats: ResMut<Assets<WuxiaVfxMaterial>>,
    dt_step: Res<crate::FrameSimDelta>,
    sota_bridge: Option<Res<crate::sota_vfx::SotaVfxBridge>>,
    (step_vfx_opt, mut sole_ripples_opt, mut dodge_echoes_opt): (
        Option<Res<crate::acoustics_3d::LocomotionStepVfxFrame>>,
        Option<ResMut<SoleRipplePool>>,
        Option<ResMut<SpectralDodgeEchoPool>>,
    ),
    mut boss_sig_vfx: boss_signature_vfx::BossSignatureVfxSyncParams,
    mut vfx_q: Query<
        (Entity, &mut ActiveVfx, &mut Transform),
        (
            Without<SoleRippleEntity>,
            Without<SpectralDodgeEchoEntity>,
            Without<boss_signature_vfx::BossSignatureVfxSlot>,
        ),
    >,
    mut field_q: Query<
        (&SkillFieldVisual, &mut Transform),
        (
            Without<ActiveVfx>,
            Without<DebrisSlot>,
            Without<SoleRippleEntity>,
            Without<SpectralDodgeEchoEntity>,
            Without<boss_signature_vfx::BossSignatureVfxSlot>,
        ),
    >,
    mut wuxia_q: Query<&mut AnimatedWuxiaMat>,
    mut flash_q: Query<(Entity, &mut FlashPointLight, &mut PointLight)>,
    mut debris_q: Query<
        (
            &DebrisSlot,
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        (
            Without<ActiveVfx>,
            Without<SkillFieldVisual>,
            Without<SoleRippleEntity>,
            Without<SpectralDodgeEchoEntity>,
            Without<boss_signature_vfx::BossSignatureVfxSlot>,
        ),
    >,
    (mut sole_ripple_q, mut dodge_echo_q): (
        Query<
            (&SoleRippleEntity, &mut Transform, &mut Visibility),
            (
                Without<ActiveVfx>,
                Without<SkillFieldVisual>,
                Without<DebrisSlot>,
                Without<SpectralDodgeEchoEntity>,
                Without<boss_signature_vfx::BossSignatureVfxSlot>,
            ),
        >,
        Query<
            (&SpectralDodgeEchoEntity, &mut Transform, &mut Visibility),
            (
                Without<ActiveVfx>,
                Without<SkillFieldVisual>,
                Without<DebrisSlot>,
                Without<SoleRippleEntity>,
                Without<boss_signature_vfx::BossSignatureVfxSlot>,
            ),
        >,
    ),
) {
    let sim = &sim_res.0;
    let dt = dt_step.seconds;
    if dt > 0.0 {
        for mut am in &mut wuxia_q {
            am.age += dt;
            let u = (am.age / am.lifetime).clamp(0.0, 1.0);
            if let Some(mut mat) = wuxia_mats.get_mut(&am.handle) {
                mat.fx.scroll_params.w = am.age;
                mat.fx.shape_params.x = am.base_cut + u * u * (0.90 - am.base_cut);
            }
        }
        for (ent, mut vfx, mut tf) in &mut vfx_q {
            vfx.age += dt;
            if vfx.age >= vfx.lifetime {
                commands.entity(ent).try_despawn();
                continue;
            }
            let u = (vfx.age / vfx.lifetime).clamp(0.0, 1.0);
            let ease_out = 1.0 - (1.0 - u).powi(3);
            let env = c1_vfx_envelope(u, 0.14);
            match vfx.motion {
                VfxMotion::BladeSweep {
                    spin_speed,
                    forward_speed,
                    yaw_rad,
                } => {
                    tf.rotation *= Quat::from_rotation_y(spin_speed * dt);
                    // Curved calligraphic forward-and-lateral advection (`W25-2` fluidity).
                    let speed_mul = 1.0 - u * 0.55;
                    let curl = (u * std::f32::consts::PI).cos() * 0.22 * forward_speed * dt;
                    tf.translation.x +=
                        yaw_rad.cos() * forward_speed * dt * speed_mul - yaw_rad.sin() * curl;
                    tf.translation.z -=
                        yaw_rad.sin() * forward_speed * dt * speed_mul + yaw_rad.cos() * curl;
                    let fade_s = (0.38 + 0.62 * env) * (1.0 + ease_out * 0.24);
                    let flat = (1.0 - u * 0.62).max(0.14);
                    tf.scale = Vec3::new(
                        tf.scale.x.max(1.0) * (1.0 + dt * 0.42),
                        flat * fade_s,
                        tf.scale.z.max(1.0) * (1.0 + dt * 0.42),
                    );
                }
                VfxMotion::WhirlSpin {
                    spin_speed,
                    start_s,
                    end_s,
                } => {
                    tf.rotation *= Quat::from_rotation_y(spin_speed * dt);
                    let s = (start_s + (end_s - start_s) * ease_out) * (0.45 + 0.55 * env);
                    let h = (1.0 - u * 0.62).max(0.18);
                    tf.scale = Vec3::new(s.max(0.06), (s * h).max(0.05), s.max(0.06));
                }
                VfxMotion::BurstExpand {
                    start_s,
                    end_s,
                    rise_speed,
                } => {
                    let s = start_s + (end_s - start_s) * ease_out;
                    let smooth_scale = (s * (0.28 + 0.72 * env)).max(0.05);
                    tf.scale = Vec3::splat(smooth_scale);
                    let next_y = tf.translation.y + rise_speed * dt;
                    if sim.combat_physics_v2_enabled {
                        // Clamp shock-ring Y cleanly to `<= local_floor + 1.45 m` so no ring ever
                        // drifts overhead like a floating halo above an actor's hat!
                        let floor_y = m(sim
                            .scene
                            .terrain_height_at(
                                (tf.translation.x * 1000.0).round() as i32,
                                (tf.translation.z * 1000.0).round() as i32,
                                sim.player.elevation_mm + 1_500,
                            )
                            .0);
                        tf.translation.y = next_y.min(floor_y + 1.45);
                    } else {
                        tf.translation.y = next_y;
                    }
                }
                VfxMotion::ThunderColumn { base_r } => {
                    let thin = (1.0 - u * 0.86).max(0.08);
                    let flicker = if ((vfx.age * 60.0) as i32) % 2 == 0 {
                        1.15
                    } else {
                        0.85
                    };
                    tf.scale = Vec3::new(thin * flicker, 1.0, thin * flicker);
                    tf.rotation = Quat::from_rotation_y(vfx.age * 9.5 + base_r);
                }
                VfxMotion::FrostErupt { final_scale } => {
                    let pop = (u / 0.22).min(1.0);
                    let melt = if u > 0.72 {
                        1.0 - (u - 0.72) / 0.28
                    } else {
                        1.0
                    };
                    tf.scale =
                        Vec3::new(final_scale, final_scale * pop * melt.max(0.05), final_scale);
                }
                VfxMotion::PierceBeam => {
                    let thin = (1.0 - u * 0.82).max(0.08);
                    tf.scale = Vec3::new(1.0 + ease_out * 0.38, thin, thin);
                }
                VfxMotion::FadeGhost => {
                    let s = (1.0 - u * 0.72).max(0.12);
                    tf.scale = Vec3::new(s, 1.0 + u * 0.14, s);
                }
                VfxMotion::DragonSurge {
                    center,
                    orbit_angle,
                    seg_idx,
                    radial_span,
                    arch_height,
                    base_scale,
                    start_delay,
                } => {
                    let lag = if seg_idx == 0 {
                        start_delay
                    } else {
                        start_delay + 0.16 + f32::from(seg_idx - 1) * 0.036
                    };
                    let phase = (vfx.age - lag) / (vfx.lifetime * 0.74);
                    if phase <= 0.0 || phase >= 1.02 {
                        tf.scale = Vec3::splat(0.001);
                    } else {
                        let p_now =
                            dragon_surge_pos(center, orbit_angle, radial_span, arch_height, phase);
                        let p_next = dragon_surge_pos(
                            center,
                            orbit_angle,
                            radial_span,
                            arch_height,
                            (phase + 0.024).min(1.0),
                        );
                        let fade_in = (phase / 0.06).min(1.0);
                        let fade_out = if phase > 0.82 {
                            (1.0 - (phase - 0.82) / 0.20).max(0.02)
                        } else {
                            1.0
                        };
                        let pulse = 1.0 + (phase * 18.0 - f32::from(seg_idx) * 0.42).sin() * 0.07;
                        tf.translation = p_now;
                        if p_now.distance_squared(p_next) > 1e-5 {
                            tf.look_at(p_next, Vec3::Y);
                        }
                        tf.scale = Vec3::splat(base_scale * fade_in * fade_out * pulse);
                    }
                }
                VfxMotion::MythicAscend { base_pos, yaw_rad } => {
                    let rise = (u / 0.24).min(1.0);
                    let smooth_rise = 1.0 - (1.0 - rise) * (1.0 - rise);
                    let fade_out = if u > 0.76 {
                        (1.0 - (u - 0.76) / 0.24).max(0.02)
                    } else {
                        1.0
                    };
                    let bob = (u * 10.5).sin() * 0.24;
                    tf.translation = base_pos + Vec3::Y * (1.85 + smooth_rise * 1.95 + bob);
                    tf.rotation = Quat::from_rotation_y(yaw_rad + (u * 2.2).sin() * 0.14);
                    tf.scale = Vec3::splat((0.64 + smooth_rise * 0.42) * fade_out);
                }
                VfxMotion::BazookaHold => {
                    let punch = (u / 0.12).min(1.0);
                    let decay = if u > 0.58 {
                        (1.0 - (u - 0.58) / 0.42).max(0.02)
                    } else {
                        1.0
                    };
                    let radial = (0.72 + punch * 0.48) * decay;
                    tf.scale = Vec3::new(0.42 + punch * 0.58, radial, radial);
                }
            }
        }
        for (ent, mut fl, mut light) in &mut flash_q {
            fl.age += dt;
            if fl.age >= fl.lifetime {
                commands.entity(ent).try_despawn();
            } else {
                let u = 1.0 - (fl.age / fl.lifetime);
                light.intensity = fl.peak_intensity * u * u;
            }
        }
    }

    let sota_debris_active = sota_bridge.as_deref().is_some_and(|b| b.sota_debris_active);
    let sota_decals_active = sota_bridge.as_deref().is_some_and(|b| b.sota_decals_active);

    // Sync bounded debris pool (Wave U4: hidden when 1-draw AVX2 XPBD sculpted debris is active!)
    for (slot, mut tf, mut vis, mut mat_h) in &mut debris_q {
        if sota_debris_active {
            *vis = Visibility::Hidden;
            continue;
        }
        let Some(d) = sim.debris.get(slot.idx) else {
            continue;
        };
        if !d.active {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let s = f32::from(d.scale_mm) * 0.001;
        tf.translation = Vec3::new(m(d.x_mm), m(d.y_mm), m(d.z_mm));
        tf.rotation = Quat::from_euler(
            EulerRot::YXZ,
            f32::from(d.yaw_u16) * 0.0001,
            f32::from(d.pitch_u16) * 0.0001,
            0.0,
        );
        tf.scale = if d.is_ember {
            Vec3::splat(s * 0.9)
        } else if d.material == PropMaterial::Bamboo || d.material == PropMaterial::LacquerWood {
            Vec3::new(s * 1.9, s * 0.36, s * 0.48)
        } else {
            Vec3::new(s, s * 0.45, s * 0.88)
        };
        let desired = if d.is_ember {
            &assets.ember_mat
        } else {
            &assets.debris_mats[(d.material as usize).min(8)]
        };
        if mat_h.0 != *desired {
            mat_h.0 = desired.clone();
        }
    }

    // Sync persistent aftermath floor decals (Wave U4: delegated to 1-draw `ShaderBuffer` POM decals!)
    if sota_decals_active {
        for (_, ent) in assets.spawned_decals.drain() {
            commands.entity(ent).try_despawn();
        }
    } else {
        let live_ids: Vec<u32> = sim.decals.iter().map(|d| d.id).collect();
        assets.spawned_decals.retain(|id, ent| {
            if live_ids.contains(id) {
                true
            } else {
                commands.entity(*ent).try_despawn();
                false
            }
        });
        for (order, dec) in sim.decals.iter().enumerate() {
            if assets.spawned_decals.contains_key(&dec.id) {
                continue;
            }
            let Some(mat) = assets.decal_mats.get(&(dec.kind as u8)) else {
                continue;
            };
            let r = m(dec.radius_mm);
            let y = m(dec.y_mm) + (order as f32 % 16.0) * 0.0012;
            let ent = commands
                .spawn((
                    Mesh3d(assets.decal_quad.clone()),
                    MeshMaterial3d(mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(m(dec.x_mm), y, m(dec.z_mm))
                        .with_rotation(sim_yaw_quat(dec.yaw_u16))
                        .with_scale(Vec3::new(r, 1.0, r)),
                ))
                .id();
            assets.spawned_decals.insert(dec.id, ent);
        }
    }

    // Sync independent lingering `SimSkillField` formations (`dc` fields + `绝学` domains)
    // A running field can outlive a switch to physical combat. Retire
    // the original cards on takeover, even if the sim ID stays the same.
    let uses_cards = |kind| {
        !sim.combat_physics_v2_enabled
            || !matches!(
                kind,
                SkillFieldKind::FlameCaldera
                    | SkillFieldKind::MagmaDomainUlt
                    | SkillFieldKind::FrostStorm
                    | SkillFieldKind::ThunderArray
            )
    };
    assets.spawned_fields.retain(|id, ent| {
        if sim
            .skill_fields
            .iter()
            .any(|f| f.id == *id && uses_cards(f.kind))
        {
            true
        } else {
            commands.entity(*ent).try_despawn();
            false
        }
    });
    let t_sec = sim.tick as f32 / 60.0;
    for f in sim.skill_fields.iter().filter(|f| uses_cards(f.kind)) {
        if let Some(&ent) = assets.spawned_fields.get(&f.id) {
            if let Ok((vis, mut tf)) = field_q.get_mut(ent) {
                let life =
                    (f32::from(f.age_ticks) / f32::from(f.duration_ticks.max(1))).clamp(0.0, 1.0);
                let fade = if life > 0.80 {
                    (1.0 - (life - 0.80) / 0.20).max(0.08)
                } else {
                    (life / 0.08).min(1.0)
                };
                let spin = match vis.kind {
                    SkillFieldKind::SwordRainUlt => 1.85,
                    SkillFieldKind::MagmaDomainUlt => -0.95,
                    SkillFieldKind::StormJudgementUlt => 2.40,
                    SkillFieldKind::FrostStorm => 1.55,
                    SkillFieldKind::FlameCaldera => -0.80,
                    SkillFieldKind::ThunderArray => 1.90,
                    SkillFieldKind::DragonGroundRoar => 1.45,
                    SkillFieldKind::StarChartDomain => 0.42,
                    SkillFieldKind::FrostLotusField => 0.85,
                    SkillFieldKind::PeachBlossomCyclone => 2.65,
                    SkillFieldKind::AzureDragonVortex => 3.10,
                };
                let bob = match vis.kind {
                    SkillFieldKind::SwordRainUlt | SkillFieldKind::StarChartDomain => {
                        ((t_sec * 9.0).sin().abs()) * -0.45
                    }
                    _ => 0.0,
                };
                tf.translation.y = vis.base_y + bob.max(-0.02);
                tf.rotation = Quat::from_rotation_y(t_sec * spin);
                // Keep uniform scale on the field root so tilted vertical spirit blades never shear!
                let _ = vis.radius;
                tf.scale = Vec3::splat(fade);
            }
            continue;
        }
        let r = m(f.radius_mm).max(1.2);
        let field_base_y = field_floor(sim, f.x_mm, f.z_mm) + 0.09;
        let root_ent = commands
            .spawn((
                SkillFieldVisual {
                    kind: f.kind,
                    radius: r,
                    base_y: field_base_y,
                },
                Transform::from_xyz(m(f.x_mm), field_base_y, m(f.z_mm)),
                Visibility::Visible,
            ))
            .with_children(|p| match f.kind {
                SkillFieldKind::FlameCaldera => {
                    let rim = hdr_mat(
                        &mut materials,
                        [0.98, 0.40, 0.10],
                        [3.0, 0.98, 0.14],
                        0.78,
                        true,
                    );
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(rim),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    for k in 0..6 {
                        let a = (k as f32 / 6.0) * std::f32::consts::TAU;
                        let rad = r * if k % 2 == 0 { 0.78 } else { 0.42 };
                        let sc = if k % 2 == 0 { 1.18 } else { 0.92 };
                        p.spawn((
                            Mesh3d(assets.crossed_card.clone()),
                            MeshMaterial3d(assets.flame_plume_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(a.cos() * rad, 0.02, a.sin() * rad)
                                .with_rotation(Quat::from_rotation_y(a + 0.5))
                                .with_scale(Vec3::new(sc * 0.88, sc * 1.15, sc * 0.88)),
                        ));
                    }
                }
                SkillFieldKind::FrostStorm => {
                    let rim = hdr_mat(
                        &mut materials,
                        [0.28, 0.78, 0.98],
                        [0.65, 2.05, 3.15],
                        0.78,
                        true,
                    );
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(rim),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    for k in 0..6 {
                        let a = (k as f32 / 6.0) * std::f32::consts::TAU;
                        let rad = r * 0.74;
                        p.spawn((
                            Mesh3d(assets.crossed_card.clone()),
                            MeshMaterial3d(assets.frost_shard_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(a.cos() * rad, 0.02, a.sin() * rad)
                                .with_rotation(
                                    Quat::from_rotation_y(-a) * Quat::from_rotation_z(-0.18),
                                )
                                .with_scale(Vec3::new(0.76, 1.38, 0.76)),
                        ));
                    }
                }
                SkillFieldKind::ThunderArray => {
                    // Wave-25 Pass-2 (`P2-9`): Cool electric sky-indigo / silver-celadon (`R < G < B`)
                    // replacing magenta-violet (`[0.64, 0.48, 1.0]`, `[2.1, 1.4, 4.2]`).
                    let rim = hdr_mat(
                        &mut materials,
                        [0.26, 0.68, 1.0],
                        [0.78, 1.85, 3.80],
                        0.80,
                        true,
                    );
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(rim.clone()),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    for k in 0..4 {
                        let a = (k as f32 / 4.0) * std::f32::consts::TAU;
                        let rad = r * 0.78;
                        p.spawn((
                            Mesh3d(assets.cube.clone()),
                            MeshMaterial3d(rim.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(a.cos() * rad, 1.25, a.sin() * rad)
                                .with_scale(Vec3::new(0.09, 2.45, 0.09)),
                        ));
                    }
                }
                SkillFieldKind::SwordRainUlt => {
                    // Monumental `万剑归宗` vertical razor-sharp celadon-steel & gilded spirit sword rain
                    let rim_gold = hdr_mat(
                        &mut materials,
                        [0.96, 0.80, 0.36],
                        [2.75, 1.94, 0.40],
                        0.88,
                        true,
                    );
                    let rim_jade = hdr_mat(
                        &mut materials,
                        [0.12, 0.76, 0.60],
                        [0.24, 1.95, 1.48],
                        0.86,
                        false,
                    );
                    let blade_steel = hdr_mat(
                        &mut materials,
                        [0.80, 0.96, 0.92],
                        [0.75, 2.15, 1.85],
                        0.96,
                        false,
                    );
                    let blade_ink = hdr_mat(
                        &mut materials,
                        [0.04, 0.24, 0.22],
                        [0.04, 0.55, 0.46],
                        0.90,
                        false,
                    );
                    let guard_gold = hdr_mat(
                        &mut materials,
                        [0.96, 0.78, 0.30],
                        [2.1, 1.48, 0.30],
                        0.98,
                        false,
                    );
                    p.spawn((
                        Mesh3d(assets.decal_quad.clone()),
                        MeshMaterial3d(assets.bagua_jade_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.02, 0.0).with_scale(Vec3::new(
                            r * 1.06,
                            1.0,
                            r * 1.06,
                        )),
                    ));
                    p.spawn((
                        Mesh3d(assets.decal_quad.clone()),
                        MeshMaterial3d(assets.bagua_gold_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.04, 0.0)
                            .with_rotation(Quat::from_rotation_y(0.39))
                            .with_scale(Vec3::new(r * 0.70, 1.0, r * 0.70)),
                    ));
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(rim_gold.clone()),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(rim_jade),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.05, 0.0).with_scale(Vec3::new(
                            r * 0.64,
                            1.0,
                            r * 0.64,
                        )),
                    ));
                    // M79: 18 sculpted Blender 5.3.0 Song Longquan Jade-Gold Flying Jian (`m79_jade_flying_sword.glb`)
                    // plunging tip-down (-Y via -PI/2 X-rotation from -Z forward!) across the Bagua sword array!
                    for k in 0..18 {
                        let ring_idx = k % 3;
                        let rad = r * match ring_idx {
                            0 => 0.84,
                            1 => 0.52,
                            _ => 0.24,
                        };
                        let a = (k as f32 / 18.0) * std::f32::consts::TAU + ring_idx as f32 * 0.42;
                        let height_y = 2.05 + ((k * 37) % 10) as f32 * 0.38;
                        let sw_scale = if ring_idx == 2 { 1.48 } else { 1.15 };
                        let sx = a.cos() * rad;
                        let sz = a.sin() * rad;
                        p.spawn((
                            WorldAssetRoot(assets.glb_m79_jade_flying_sword.clone()),
                            Transform::from_xyz(sx, height_y, sz)
                                .with_rotation(
                                    Quat::from_rotation_y(-a)
                                        * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
                                )
                                .with_scale(Vec3::splat(sw_scale)),
                        ));
                    }
                    // Towering central sculpted sovereign Song Longquan Jade Greatsword
                    p.spawn((
                        WorldAssetRoot(assets.glb_m79_jade_flying_sword.clone()),
                        Transform::from_xyz(0.0, 3.85, 0.0)
                            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::splat(2.45)),
                    ));
                    let _ = (blade_steel, blade_ink, guard_gold);
                }
                SkillFieldKind::MagmaDomainUlt => {
                    let rim_gold = hdr_mat(
                        &mut materials,
                        [1.0, 0.74, 0.22],
                        [3.4, 1.75, 0.24],
                        0.88,
                        true,
                    );
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(rim_gold),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    p.spawn((
                        Mesh3d(assets.decal_quad.clone()),
                        MeshMaterial3d(assets.molten_crack_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.02, 0.0).with_scale(Vec3::new(
                            r * 1.06,
                            1.0,
                            r * 1.06,
                        )),
                    ));
                    p.spawn((
                        Mesh3d(assets.decal_quad.clone()),
                        MeshMaterial3d(assets.bagua_fire_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.045, 0.0).with_scale(Vec3::new(
                            r * 0.94,
                            1.0,
                            r * 0.94,
                        )),
                    ));
                    for k in 0..10 {
                        let a = (k as f32 / 10.0) * std::f32::consts::TAU;
                        let rad = r * if k % 2 == 0 { 0.80 } else { 0.44 };
                        let h = if k % 2 == 0 { 2.85 } else { 2.15 };
                        p.spawn((
                            Mesh3d(assets.crossed_card.clone()),
                            MeshMaterial3d(assets.flame_plume_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(a.cos() * rad, 0.02, a.sin() * rad)
                                .with_rotation(Quat::from_rotation_y(a))
                                .with_scale(Vec3::new(h * 0.68, h, h * 0.68)),
                        ));
                    }
                }
                SkillFieldKind::StormJudgementUlt => {
                    let storm_indigo = hdr_mat(
                        &mut materials,
                        [0.28, 0.68, 1.0],
                        [0.82, 1.90, 4.20],
                        0.84,
                        true,
                    );
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(storm_indigo.clone()),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    for k in 0..6 {
                        let a = (k as f32 / 6.0) * std::f32::consts::TAU;
                        let rad = r * 0.72;
                        p.spawn((
                            Mesh3d(assets.open_beam_tube.clone()),
                            MeshMaterial3d(storm_indigo.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(a.cos() * rad, 0.05, a.sin() * rad)
                                .with_scale(Vec3::new(0.24, 6.8, 0.24)),
                        ));
                    }
                }
                SkillFieldKind::DragonGroundRoar => {
                    // Lingering `丐帮 · 天下无狗` fractured emerald-gold Bagua dragon aura vortex
                    let jade_rim = hdr_mat(
                        &mut materials,
                        [0.18, 0.96, 0.66],
                        [0.42, 3.25, 2.05],
                        0.90,
                        true,
                    );
                    let gold_rim = hdr_mat(
                        &mut materials,
                        [1.0, 0.84, 0.30],
                        [3.20, 2.25, 0.42],
                        0.88,
                        true,
                    );
                    p.spawn((
                        Mesh3d(assets.decal_quad.clone()),
                        MeshMaterial3d(assets.bagua_jade_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.02, 0.0).with_scale(Vec3::new(
                            r * 1.04,
                            1.0,
                            r * 1.04,
                        )),
                    ));
                    p.spawn((
                        Mesh3d(assets.decal_quad.clone()),
                        MeshMaterial3d(assets.bagua_gold_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.045, 0.0)
                            .with_rotation(Quat::from_rotation_y(0.52))
                            .with_scale(Vec3::new(r * 0.72, 1.0, r * 0.72)),
                    ));
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(jade_rim.clone()),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(gold_rim.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.06, 0.0).with_scale(Vec3::new(
                            r * 0.62,
                            1.0,
                            r * 0.62,
                        )),
                    ));
                    for k in 0..8 {
                        let a = (k as f32 / 8.0) * std::f32::consts::TAU;
                        let rad = r * 0.80;
                        p.spawn((
                            Mesh3d(assets.open_beam_tube.clone()),
                            MeshMaterial3d(if k % 2 == 0 {
                                jade_rim.clone()
                            } else {
                                gold_rim.clone()
                            }),
                            NotShadowCaster,
                            Transform::from_xyz(a.cos() * rad, 0.05, a.sin() * rad)
                                .with_scale(Vec3::new(0.18, 3.2, 0.18)),
                        ));
                    }
                }
                SkillFieldKind::StarChartDomain => {
                    // M21 `武当星宿 · 北斗神兽天象阵`: Authentic 7-star Big Dipper (`北斗七星`) Astrology
                    // Constellation Chart + Radiant Star Beams + 14 Falling Starlight Celestial Swords!
                    let star_gold = hdr_mat(
                        &mut materials,
                        [1.0, 0.88, 0.36],
                        [4.8, 3.4, 0.72],
                        0.96,
                        true,
                    );
                    let star_azure = hdr_mat(
                        &mut materials,
                        [0.36, 0.72, 1.0],
                        [1.4, 3.2, 5.8],
                        0.88,
                        true,
                    );
                    let star_blade = hdr_mat(
                        &mut materials,
                        [0.72, 0.90, 1.0],
                        [1.6, 3.4, 5.6],
                        0.95,
                        false,
                    );
                    // Outer zodiac rings + subtle Bagua star compass
                    p.spawn((
                        Mesh3d(assets.decal_quad.clone()),
                        MeshMaterial3d(assets.bagua_gold_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.03, 0.0).with_scale(Vec3::new(
                            r * 0.96,
                            1.0,
                            r * 0.96,
                        )),
                    ));
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(star_azure.clone()),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(star_gold.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.04, 0.0).with_scale(Vec3::new(
                            r * 0.72,
                            1.0,
                            r * 0.72,
                        )),
                    ));
                    // 7 luminous Big Dipper (`北斗七星`) stars + connecting golden starlight beams!
                    let dipper: [(f32, f32); 7] = [
                        (-0.68, -0.22), // 天枢 Dubhe
                        (-0.46, 0.24),  // 天璇 Merak
                        (-0.08, 0.22),  // 天玑 Phecda
                        (-0.14, -0.14), // 天权 Megrez
                        (0.22, -0.22),  // 玉衡 Alioth
                        (0.50, -0.10),  // 开阳 Mizar
                        (0.74, 0.18),   // 摇光 Alkaid
                    ];
                    let pts: Vec<Vec3> = dipper
                        .iter()
                        .map(|&(ux, uz)| Vec3::new(ux * r, 0.14, uz * r))
                        .collect();
                    for &sp in &pts {
                        p.spawn((
                            Mesh3d(assets.sphere.clone()),
                            MeshMaterial3d(star_gold.clone()),
                            NotShadowCaster,
                            Transform::from_translation(sp).with_scale(Vec3::splat(0.32)),
                        ));
                        p.spawn((
                            Mesh3d(assets.open_beam_tube.clone()),
                            MeshMaterial3d(star_azure.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(sp.x, 0.06, sp.z)
                                .with_scale(Vec3::new(0.14, 4.4, 0.14)),
                        ));
                    }
                    // Connect sequential Big Dipper stars (plus bowl closing edge 0..3)
                    let edges: [(usize, usize); 7] =
                        [(0, 1), (1, 2), (2, 3), (3, 0), (3, 4), (4, 5), (5, 6)];
                    for &(ia, ib) in &edges {
                        let a = pts[ia];
                        let b = pts[ib];
                        let d = b - a;
                        let len = d.length().max(0.01);
                        p.spawn((
                            Mesh3d(assets.cyl.clone()),
                            MeshMaterial3d(star_gold.clone()),
                            NotShadowCaster,
                            Transform::from_translation(a.midpoint(b))
                                .with_rotation(Quat::from_rotation_arc(Vec3::Y, d / len))
                                .with_scale(Vec3::new(0.075, len, 0.075)),
                        ));
                    }
                    // M79: 14 sculpted Blender 5.3.0 Starlight Celestial `jian` Swords plunging across the Big Dipper chart!
                    for k in 0..14 {
                        let a = (k as f32 / 14.0) * std::f32::consts::TAU + 0.25;
                        let rad = r * if k % 2 == 0 { 0.82 } else { 0.44 };
                        let hy = 2.4 + ((k * 31) % 7) as f32 * 0.55;
                        p.spawn((
                            WorldAssetRoot(assets.glb_m79_jade_flying_sword.clone()),
                            Transform::from_xyz(a.cos() * rad, hy, a.sin() * rad)
                                .with_rotation(
                                    Quat::from_rotation_y(-a)
                                        * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
                                )
                                .with_scale(Vec3::splat(1.25)),
                        ));
                    }
                    let _ = star_blade;
                }
                SkillFieldKind::FrostLotusField => {
                    let ice_rim = hdr_mat(
                        &mut materials,
                        [0.56, 0.92, 1.0],
                        [2.2, 4.8, 7.2],
                        0.88,
                        true,
                    );
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(ice_rim.clone()),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    // M79 sculpted 24-petal Frost Crystal Lotus crowning the persistent freezing domain!
                    let f_scale = (r / 4.0).clamp(0.85, 1.35);
                    p.spawn((
                        WorldAssetRoot(assets.glb_m79_frost_crystal_lotus.clone()),
                        Transform::from_xyz(0.0, 0.04, 0.0).with_scale(Vec3::splat(f_scale)),
                    ));
                }
                SkillFieldKind::PeachBlossomCyclone => {
                    let pink_rim = hdr_mat(
                        &mut materials,
                        [1.0, 0.56, 0.72],
                        [5.4, 2.2, 3.8],
                        0.88,
                        true,
                    );
                    let gold_rim = hdr_mat(
                        &mut materials,
                        [1.0, 0.86, 0.48],
                        [5.2, 3.8, 1.6],
                        0.86,
                        true,
                    );
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(pink_rim.clone()),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(gold_rim),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.45, 0.0).with_scale(Vec3::new(
                            r * 0.68,
                            1.0,
                            r * 0.68,
                        )),
                    ));
                }
                SkillFieldKind::AzureDragonVortex => {
                    // M34 root-cause fix: replace flat arcade horizontal rings with a grounded Bagua
                    // sigil + translucent helical ascending qi vortex funnel + subtle rim aura!
                    let az_rim = hdr_mat(
                        &mut materials,
                        [0.24, 0.82, 0.90],
                        [0.95, 2.45, 2.85],
                        0.62,
                        true,
                    );
                    let swirl_mat = wuxia_mats.add(WuxiaVfxMaterial {
                        fx: WuxiaVfxParams {
                            core_hdr: Vec4::new(0.28, 1.65, 2.15, 0.54),
                            rim_color: Vec4::new(0.06, 0.22, 0.28, 0.22),
                            scroll_params: Vec4::new(3.8, 2.6, 4.8, t_sec),
                            shape_params: Vec4::new(0.30, 6.0, 0.24, 0.0),
                        },
                    });
                    p.spawn((
                        Mesh3d(assets.decal_quad.clone()),
                        MeshMaterial3d(assets.bagua_jade_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.03, 0.0).with_scale(Vec3::new(
                            r * 0.96,
                            1.0,
                            r * 0.96,
                        )),
                    ));
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(az_rim),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.05, 0.0).with_scale(Vec3::new(
                            r * 0.92,
                            1.0,
                            r * 0.92,
                        )),
                    ));
                    p.spawn((
                        Mesh3d(assets.open_beam_tube.clone()),
                        MeshMaterial3d(swirl_mat),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.12, 0.0).with_scale(Vec3::new(
                            r * 0.42,
                            4.6,
                            r * 0.42,
                        )),
                    ));
                }
            })
            .id();
        assets.spawned_fields.insert(f.id, root_ent);
    }

    // Tick zero-churn pooled concentric sole puddle-ripple rings (`W15-6A` + `W25-2` Water-only gate).
    let portrait_quiet = is_boss_portrait_active(sim);
    let allow_water_ripples = !portrait_quiet
        && !sim.player.is_indoors
        && !crate::tomb_render::is_subterranean_active(sim);
    if let Some(ref mut ripples) = sole_ripples_opt {
        let is_rain_wet = SoleRipplePool::is_rain_wet_surface(sim);
        if portrait_quiet {
            for slot in &mut ripples.slots {
                slot.active = false;
            }
        } else if let Some(step_vfx) = step_vfx_opt.as_deref()
            && step_vfx.frame_seq != ripples.last_vfx_frame_seq
        {
            ripples.last_vfx_frame_seq = step_vfx.frame_seq;
            if allow_water_ripples {
                for ev in &step_vfx.events {
                    if is_water_surface(ev.surface) {
                        ripples.emit_for_step(ev, is_rain_wet);
                    }
                }
            }
        }
        if dt > 0.0 {
            for slot in &mut ripples.slots {
                if !slot.active {
                    continue;
                }
                slot.age += dt;
                if slot.age >= slot.lifetime {
                    slot.active = false;
                }
            }
        }
        for (ent_slot, mut tf, mut vis) in &mut sole_ripple_q {
            let slot = ripples.slots[ent_slot.0];
            if !slot.active || portrait_quiet {
                *vis = Visibility::Hidden;
                continue;
            }
            let u = (slot.age / slot.lifetime.max(0.05)).clamp(0.0, 1.0);
            let ease_out = 1.0 - (1.0 - u).powi(3);
            let radius = slot.start_radius + (slot.end_radius - slot.start_radius) * ease_out;
            // Smooth C1 ease-in/out bloom & dissolve envelope (zero spawn/despawn corner pop!).
            let env = c1_vfx_envelope(u, 0.14);
            let s = (radius * (0.24 + 0.76 * env)).max(0.03);
            tf.translation = slot.pos;
            tf.rotation = Quat::from_rotation_y(slot.yaw + u * 0.35);
            tf.scale = Vec3::new(s, 1.0, s);
            *vis = Visibility::Visible;
        }
    }

    // Tick zero-churn Wave-25 translucent Mode-7 rear-offset blue-celadon dodge echoes with
    // smooth C1 ease-in/out opacity/scale envelopes & curved ink-mist advection (`#1507`).
    if let Some(ref mut echoes) = dodge_echoes_opt {
        if portrait_quiet {
            for slot in &mut echoes.slots {
                slot.active = false;
            }
            echoes.emit_cooldown_s = 0.0;
        } else {
            echoes.step_for_sim(sim, dt);
        }
        for (ent_slot, mut tf, mut vis) in &mut dodge_echo_q {
            let slot = echoes.slots[ent_slot.idx];
            if !slot.active || portrait_quiet {
                *vis = Visibility::Hidden;
                continue;
            }
            let u = (slot.age / slot.lifetime.max(0.05)).clamp(0.0, 1.0);
            let env = c1_vfx_envelope(u, 0.16);
            let ease_out = 1.0 - (1.0 - u).powi(3);
            let rot = Quat::from_rotation_y(slot.yaw)
                * Quat::from_euler(EulerRot::YXZ, 0.0, slot.pitch_rad, slot.bank_rad);
            let ink_curl_local = Vec3::new(
                (u * std::f32::consts::PI).sin() * 0.06 * slot.bank_rad.signum(),
                -slot.crouch_m * 0.55 + ease_out * 0.08,
                -ease_out * 0.14,
            );
            tf.translation = slot.pos + Quat::from_rotation_y(slot.yaw) * ink_curl_local;
            tf.rotation = rot;
            let y_scale = (1.0 - slot.crouch_m * 0.78).clamp(0.72, 1.0) * (0.86 + 0.14 * env);
            let stretch = (0.88 + 0.12 * env) * (1.0 + ease_out * 0.24);
            tf.scale = Vec3::new(
                (0.88 + 0.12 * env) * (0.94 + ease_out * 0.06),
                y_scale,
                stretch,
            );
            if let Some(mut mat) = wuxia_mats.get_mut(&ent_slot.mat) {
                mat.fx.core_hdr = Vec4::new(
                    SPECTRAL_DODGE_ECHO_CORE_HDR
                        .x
                        .min(SPECTRAL_DODGE_ECHO_MAX_HDR),
                    SPECTRAL_DODGE_ECHO_CORE_HDR
                        .y
                        .min(SPECTRAL_DODGE_ECHO_MAX_HDR),
                    SPECTRAL_DODGE_ECHO_CORE_HDR
                        .z
                        .min(SPECTRAL_DODGE_ECHO_MAX_HDR),
                    SPECTRAL_DODGE_ECHO_CORE_HDR.w * env,
                );
                mat.fx.rim_color = Vec4::new(
                    SPECTRAL_DODGE_ECHO_RIM_COLOR.x,
                    SPECTRAL_DODGE_ECHO_RIM_COLOR.y,
                    SPECTRAL_DODGE_ECHO_RIM_COLOR.z,
                    SPECTRAL_DODGE_ECHO_RIM_COLOR.w * env,
                );
                mat.fx.scroll_params.w = slot.age;
                mat.fx.shape_params = Vec4::new(
                    0.22 + (1.0 - env) * 0.70,
                    SPECTRAL_DODGE_ECHO_SHADER_MODE,
                    0.24,
                    0.0,
                );
            }
            *vis = Visibility::Visible;
        }
    }

    // Wave-22 (`W22-5`): Zero-churn 64-Sword Bagua Lotus Mandala, `Dugu Jiujian` 9-Break & 12-Style Boss VFX sync.
    boss_signature_vfx::sync_boss_signature_vfx(sim, &mut materials, &mut boss_sig_vfx);
}

/// Project the current strike zones onto the ground, even between simulation steps.
pub fn sync_boss_telegraphs(
    sim_res: Res<crate::SimRes>,
    mut wuxia_mats: ResMut<Assets<WuxiaVfxMaterial>>,
    mut slot_q: Query<(&BossTelegraphSlot, &mut Transform, &mut Visibility)>,
) {
    let sim = &sim_res.0;
    let portrait_quiet = is_boss_portrait_active(sim);
    let t = sim.tick as f32 / 60.0;
    for (slot, mut tf, mut vis) in &mut slot_q {
        if portrait_quiet {
            *vis = Visibility::Hidden;
            continue;
        }
        let Some(tg) = sim.boss_ground_warning(slot.idx) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let r = m(tg.radius_mm).max(0.8);
        let prog = (f32::from(tg.age_ticks) / f32::from(tg.windup_ticks.max(1))).clamp(0.0, 1.0);
        let ground_y = if let Some(floor_mm) = crate::actors::active_subterranean_floor_mm(sim) {
            m(floor_mm)
        } else {
            m(sim.scene.terrain_height_at(tg.x_mm, tg.z_mm, 50_000).0)
        };
        *vis = Visibility::Visible;
        tf.translation = Vec3::new(m(tg.x_mm), ground_y + 0.11, m(tg.z_mm));
        tf.rotation = sim_yaw_quat(tg.yaw_u16);
        tf.scale = Vec3::new(r, 1.0, r);
        if let Some(mut mat) = wuxia_mats.get_mut(&slot.mat) {
            let half_arc_rad =
                (f32::from(tg.shape.default_half_arc_u16()) / 65_536.0) * std::f32::consts::TAU;
            let mode = match tg.shape {
                BossTelegraphShape::Circle => 3.0f32,
                BossTelegraphShape::Cone { .. } => 4.0,
                BossTelegraphShape::CalligraphyArc => 8.0,
                BossTelegraphShape::EarthFissureLine => 9.0,
                BossTelegraphShape::VortexDrillCone => 10.0,
                BossTelegraphShape::CrystalFanVolley => 11.0,
                BossTelegraphShape::InkCrossFlank => 12.0,
                BossTelegraphShape::VajraDomeWave => 13.0,
                BossTelegraphShape::SonicCrescentWall => 14.0,
                BossTelegraphShape::WhipSnareTether => 15.0,
                BossTelegraphShape::MandalaVolleyRing => 16.0,
            };
            // Wave-23 (`W23-5` anti-slop): Strictly restrained calligraphic/tectonic HDR (<= 1.65)
            // and hollow alpha (<= 0.60) so arena stonework & martial silhouettes never wash out!
            let (raw_core, rim_rgb) = if let Some(legend_id) =
                jianghu_sim::WuxiaLegendBossId::from_caster_id(tg.caster_idx)
            {
                let pal = legend_id.forma_palette();
                (
                    [
                        pal.core_hdr[0] * 0.42,
                        pal.core_hdr[1] * 0.42,
                        pal.core_hdr[2] * 0.42,
                    ],
                    [
                        pal.outer_wisp[0] * 0.36,
                        pal.outer_wisp[1] * 0.36,
                        pal.outer_wisp[2] * 0.36,
                    ],
                )
            } else if tg.caster_idx == jianghu_sim::MOUNTAIN_BOSS_CASTER_BASE + 1
                || tg.caster_idx == jianghu_sim::MOUNTAIN_BOSS_CASTER_BASE + 2
            {
                if tg.caster_idx == jianghu_sim::MOUNTAIN_BOSS_CASTER_BASE + 2 {
                    ([1.52, 0.92, 0.24], [0.22, 0.11, 0.04])
                } else if tg.enraged {
                    ([1.56, 1.08, 0.30], [0.24, 0.14, 0.05])
                } else {
                    ([1.42, 0.98, 0.34], [0.18, 0.12, 0.05])
                }
            } else if tg.is_palace {
                if tg.enraged {
                    ([1.48, 0.48, 0.28], [0.16, 0.06, 0.05])
                } else {
                    ([0.28, 1.28, 1.12], [0.05, 0.14, 0.14])
                }
            } else if tg.enraged {
                ([1.58, 0.38, 0.18], [0.22, 0.05, 0.04])
            } else {
                ([1.45, 0.34, 0.18], [0.18, 0.05, 0.04])
            };
            let c = calibrate_vfx_hdr_rgb(raw_core, 1.62);
            mat.fx.core_hdr = Vec4::new(c[0], c[1], c[2], 0.58);
            mat.fx.rim_color = Vec4::new(rim_rgb[0], rim_rgb[1], rim_rgb[2], 0.18);
            mat.fx.scroll_params.w = t;
            mat.fx.shape_params = Vec4::new(prog, mode, 0.06, half_arc_rad);
        }
    }
}

/// M21 `丐帮 · 飞龙在天`: smoothly revolves twin 16-segment 3D golden-crimson Chinese dragon
/// illusion sentries around the hero whenever `sim.player.feilong_sentry_ticks > 0`!
pub fn sync_feilong_orbit_sentries(
    sim_res: Res<crate::SimRes>,
    mut q: Query<(&FeilongOrbitSentry, &mut Transform, &mut Visibility)>,
) {
    let sim = &sim_res.0;
    let rem = sim.player.feilong_sentry_ticks;
    if rem == 0 {
        for (_, _, mut vis) in &mut q {
            *vis = Visibility::Hidden;
        }
        return;
    }
    let t = sim.tick as f32 / 60.0;
    let fade = if rem < 36 {
        (f32::from(rem) / 36.0).clamp(0.05, 1.0)
    } else {
        1.0
    };
    let center = Vec3::new(
        m(sim.player.x_mm),
        m(sim.player.elevation_mm) + 1.48,
        m(sim.player.z_mm),
    );
    let orbit_r = 3.25f32;
    let omega = 2.85f32;
    for (seg, mut tf, mut vis) in &mut q {
        *vis = Visibility::Visible;
        let phase_off = f32::from(seg.dragon_idx) * std::f32::consts::PI;
        let lag = if seg.seg_idx == 0 {
            0.0
        } else {
            0.66 + f32::from(seg.seg_idx - 1) * 0.14
        };
        let a = t * omega + phase_off - lag;
        let a_next = a + 0.16;
        let y_wave = (t * 5.2 + phase_off - f32::from(seg.seg_idx) * 0.38).sin() * 0.48;
        let y_next = (t * 5.2 + phase_off - (f32::from(seg.seg_idx) - 0.8) * 0.38).sin() * 0.48;
        let r_mod = orbit_r + (t * 3.8 - f32::from(seg.seg_idx) * 0.25).cos() * 0.24;
        let p_now = center + Vec3::new(a.cos() * r_mod, y_wave, a.sin() * r_mod);
        let p_next = center + Vec3::new(a_next.cos() * r_mod, y_next, a_next.sin() * r_mod);
        tf.translation = p_now;
        if p_now.distance_squared(p_next) > 1e-5 {
            tf.look_at(p_next, Vec3::Y);
            if seg.seg_idx == 0 {
                // Majestic serpentine bank-roll as the sculpted jade-gold dragon sweeps around the Hero!
                tf.rotate_local_z((t * 3.6 + phase_off).cos() * 0.24);
            }
        }
        tf.scale = Vec3::splat(seg.base_scale * fade);
    }
}

/// M33 — Synchronizes interactive physical `SubstancePool`s with custom WESL Mode-5 volumetric
/// liquid/oil/ice/fire/lightning surfaces and Mode-6 rising flame/mist/steam plumes.
pub fn sync_substance_pools(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    mut assets: ResMut<VfxAssets>,
    mut wuxia_mats: ResMut<Assets<WuxiaVfxMaterial>>,
) {
    let sim = &sim_res.0;
    // Wave `U4`: When SOTA combat VFX (`combat_physics_v2_enabled`) is active, skip legacy giant
    // flat opaque `SubstancePool` floor slabs so crisp `wuxia_pom_decal.wesl` fissures, wet pools,
    // 6-way elemental plumes, and weathered Song floors shine with zero `FLAT_SURFACE` washout!
    if sim.combat_physics_v2_enabled {
        for (_, (ent, _, _, _)) in assets.spawned_pools.drain() {
            commands.entity(ent).try_despawn();
        }
        return;
    }
    let t = sim.tick as f32 / 60.0;
    let active_ids: Vec<(u32, SubstancePoolKind)> =
        sim.substance_pools.iter().map(|p| (p.id, p.kind)).collect();
    // Despawn expired or state-transformed pools (e.g. LampOil -> FireSea, Water -> IceSheet)
    assets.spawned_pools.retain(|&id, (ent, kind, _, _)| {
        let keep = active_ids.iter().any(|&(aid, ak)| aid == id && ak == *kind);
        if !keep {
            commands.entity(*ent).despawn();
        }
        keep
    });

    for pool in &sim.substance_pools {
        let life =
            (f32::from(pool.age_ticks) / f32::from(pool.duration_ticks.max(1))).clamp(0.0, 1.0);
        let fade_cut = if life > 0.80 {
            ((life - 0.80) / 0.20).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if let Some((_, _, surf_h, plume_h)) = assets.spawned_pools.get(&pool.id) {
            if let Some(mut mat) = wuxia_mats.get_mut(surf_h) {
                mat.fx.scroll_params.w = t;
                mat.fx.shape_params.x = fade_cut;
            }
            if let Some(ph) = plume_h
                && let Some(mut mat) = wuxia_mats.get_mut(ph)
            {
                mat.fx.scroll_params.w = t;
                mat.fx.shape_params.x = (0.28 + fade_cut * 0.60).clamp(0.0, 0.94);
            }
            continue;
        }
        let (core, rim, scroll, plume_opt) = match pool.kind {
            SubstancePoolKind::Water => (
                Vec4::new(0.18, 0.56, 0.72, 0.58),
                Vec4::new(0.04, 0.14, 0.24, 0.14),
                Vec4::new(0.55, 0.48, 5.4, t),
                None,
            ),
            SubstancePoolKind::Alcohol => (
                Vec4::new(0.46, 0.28, 0.10, 0.54),
                Vec4::new(0.16, 0.08, 0.03, 0.14),
                Vec4::new(0.40, 0.35, 4.6, t),
                None,
            ),
            SubstancePoolKind::LampOil => (
                // Physically dark viscous tung-oil sheen with subtle bronze iridescence (zero opaque white!)
                Vec4::new(0.12, 0.08, 0.04, 0.74),
                Vec4::new(0.03, 0.02, 0.015, 0.18),
                Vec4::new(0.22, 0.18, 4.2, t),
                None,
            ),
            SubstancePoolKind::IceSheet => (
                // Translucent frosted ice glaze revealing paved stone beneath + icy crystalline rim
                Vec4::new(0.52, 1.12, 1.55, 0.62),
                Vec4::new(0.16, 0.36, 0.54, 0.16),
                Vec4::new(0.14, 0.12, 7.2, t),
                Some((
                    Vec4::new(0.42, 0.95, 1.42, 0.32),
                    Vec4::new(0.12, 0.32, 0.50, 0.20),
                    1.35,
                )),
            ),
            SubstancePoolKind::FireSea => (
                // Dark charred scorch bed with restrained incandescent ember veins (zero neon oversat!)
                Vec4::new(1.38, 0.46, 0.14, 0.62),
                Vec4::new(0.10, 0.04, 0.02, 0.18),
                Vec4::new(1.65, 1.30, 5.8, t),
                Some((
                    Vec4::new(1.58, 0.62, 0.18, 0.56),
                    Vec4::new(0.32, 0.08, 0.03, 0.20),
                    2.15,
                )),
            ),
            SubstancePoolKind::ElectrifiedWater => (
                Vec4::new(0.52, 0.98, 2.35, 0.68),
                Vec4::new(0.08, 0.16, 0.42, 0.18),
                Vec4::new(2.6, -2.1, 6.8, t),
                Some((
                    Vec4::new(0.75, 1.25, 2.85, 0.52),
                    Vec4::new(0.16, 0.26, 0.68, 0.22),
                    2.25,
                )),
            ),
            SubstancePoolKind::HerbalMist => (
                Vec4::new(0.22, 0.86, 0.44, 0.50),
                Vec4::new(0.06, 0.26, 0.14, 0.16),
                Vec4::new(0.52, 0.42, 4.2, t),
                Some((
                    Vec4::new(0.26, 0.96, 0.50, 0.42),
                    Vec4::new(0.08, 0.28, 0.16, 0.20),
                    2.10,
                )),
            ),
            SubstancePoolKind::CharcoalEmbers => (
                Vec4::new(1.65, 0.44, 0.08, 0.68),
                Vec4::new(0.09, 0.04, 0.03, 0.18),
                Vec4::new(0.75, 0.62, 6.2, t),
                None,
            ),
            SubstancePoolKind::SteamCloud => (
                Vec4::new(0.74, 0.80, 0.86, 0.42),
                Vec4::new(0.32, 0.38, 0.44, 0.18),
                Vec4::new(0.85, 1.05, 3.8, t),
                Some((
                    Vec4::new(0.72, 0.78, 0.86, 0.38),
                    Vec4::new(0.34, 0.40, 0.48, 0.22),
                    2.60,
                )),
            ),
        };
        let surf_mat = wuxia_mats.add(WuxiaVfxMaterial {
            fx: WuxiaVfxParams {
                core_hdr: core,
                rim_color: rim,
                scroll_params: scroll,
                shape_params: Vec4::new(0.0, 5.0, 0.12, 0.0),
            },
        });
        let plume_mat_h = plume_opt.map(|(pc, pr, _)| {
            wuxia_mats.add(WuxiaVfxMaterial {
                fx: WuxiaVfxParams {
                    core_hdr: pc,
                    rim_color: pr,
                    scroll_params: Vec4::new(2.2, 2.4, 4.4, t),
                    shape_params: Vec4::new(0.28, 6.0, 0.22, 0.0),
                },
            })
        });
        let r = m(pool.radius_mm).max(1.2);
        let py = if pool.y_mm < -2_000 {
            m(pool.y_mm) + 0.08
        } else {
            m(pool.y_mm.max(24)) + 0.06
        };
        let root_ent = commands
            .spawn((
                Transform::from_xyz(m(pool.x_mm), py, m(pool.z_mm)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(assets.decal_quad.clone()),
                    MeshMaterial3d(surf_mat.clone()),
                    NotShadowCaster,
                    Transform::from_scale(Vec3::new(r * 2.1, 1.0, r * 2.1)),
                ));
                if let (Some((_, _, ph)), Some(pm)) = (plume_opt, plume_mat_h.clone()) {
                    p.spawn((
                        Mesh3d(assets.open_beam_tube.clone()),
                        MeshMaterial3d(pm),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.05, 0.0).with_scale(Vec3::new(
                            r * 0.72,
                            ph,
                            r * 0.72,
                        )),
                    ));
                }
            })
            .id();
        assets
            .spawned_pools
            .insert(pool.id, (root_ent, pool.kind, surf_mat, plume_mat_h));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vfx_hdr_calibration_preserves_hue_and_prevents_whiteout() {
        let clamped = calibrate_vfx_hdr_rgb([11.5, 4.6, 1.15], 3.1);
        assert!((clamped[0] - 3.1).abs() < 1e-4);
        // Hue ratios preserved identically (`r:g:b = 10:4:1`)
        assert!(((clamped[0] / clamped[1]) - (11.5 / 4.6)).abs() < 1e-4);
        assert!(((clamped[0] / clamped[2]) - (11.5 / 1.15)).abs() < 1e-4);

        let untouched = calibrate_vfx_hdr_rgb([0.6, 1.8, 1.2], 3.1);
        assert_eq!(untouched, [0.6, 1.8, 1.2]);
    }

    #[test]
    fn vfx_flash_lumens_stay_bounded_below_whiteout_envelope() {
        // Previously `1_050_000 * 4.0 = 4_200_000` lm blinded the entire plaza
        assert!(calibrate_vfx_flash_lumens(1_050_000.0) <= 140_000.0);
        assert!(calibrate_vfx_flash_lumens(340_000.0) <= 140_000.0);
        assert!(calibrate_vfx_flash_lumens(90_000.0) >= 16_000.0);
        assert_eq!(calibrate_vfx_flash_lumens(0.0), 0.0);
    }

    #[test]
    fn fresnel_ink_shell_material_uses_mode_7_and_capped_hdr() {
        let mut wuxia_mats = Assets::<WuxiaVfxMaterial>::default();
        let h = wuxia_fresnel_shell_mat(
            &mut wuxia_mats,
            [9.0, 6.0, 2.0],
            0.95,
            [0.03, 0.02, 0.02],
            0.24,
            [2.6, 1.8, 4.8],
            0.14,
        );
        let mat = wuxia_mats.get(&h).unwrap();
        assert!((mat.fx.shape_params.y - 7.0).abs() < 1e-5);
        assert!(mat.fx.core_hdr.x <= 2.41);
        assert!(mat.fx.core_hdr.w <= 0.78);
    }

    #[test]
    fn w15_sole_ripple_pool_zero_churn_ground_anchored_and_rain_aware() {
        let mut pool = SoleRipplePool::new();
        assert_eq!(pool.active_count(), 0);
        let water_pos = Vec3::new(-3.2, 0.0, 12.4);
        let stone_pos = Vec3::new(1.5, 0.1, -2.0);

        // Water HeelStrike emits 2 concentric rings strictly at water_pos.
        let n_water = pool.emit_for_step(
            &LocomotionStepEvent {
                tick: 5,
                kind: StepEventKind::HeelStrike,
                foot: crate::loco_sota::FootSide::Left,
                world_pos: water_pos,
                impact_speed_mps: 3.0,
                surface: FootSurface::Water,
                on_stairs: false,
            },
            false,
        );
        assert_eq!(n_water, 2);
        for p in pool.active_positions() {
            assert!(p.xz().distance(water_pos.xz()) < 1e-4);
            assert!((p.y - water_pos.y) > 0.01 && (p.y - water_pos.y) < 0.03);
        }

        // Dry Stone emits 0 ripples; rain-slicked Stone emits 1 ripple.
        assert_eq!(
            pool.emit_for_step(
                &LocomotionStepEvent {
                    tick: 6,
                    kind: StepEventKind::HeelStrike,
                    foot: crate::loco_sota::FootSide::Right,
                    world_pos: stone_pos,
                    impact_speed_mps: 3.0,
                    surface: FootSurface::Stone,
                    on_stairs: false,
                },
                false,
            ),
            0
        );
        assert_eq!(
            pool.emit_for_step(
                &LocomotionStepEvent {
                    tick: 7,
                    kind: StepEventKind::HeelStrike,
                    foot: crate::loco_sota::FootSide::Right,
                    world_pos: stone_pos,
                    impact_speed_mps: 3.0,
                    surface: FootSurface::Stone,
                    on_stairs: false,
                },
                true,
            ),
            1
        );
        assert_eq!(pool.active_count(), 3);
    }

    #[test]
    fn w16_battle_shader_fallback_textures_match_houdini22_rgba8_contracts() {
        let ink = build_fallback_blade_slash_ink_flow_image();
        assert_eq!(ink.texture_descriptor.size.width, 128);
        assert_eq!(ink.texture_descriptor.size.height, 64);
        assert_eq!(ink.texture_descriptor.format, TextureFormat::Rgba8Unorm);
        let ink_bytes = ink.data.as_ref().expect("ink flow pixel data");
        let r_max = ink_bytes.iter().step_by(4).copied().max().unwrap_or(0);
        let g_max = ink_bytes
            .iter()
            .skip(1)
            .step_by(4)
            .copied()
            .max()
            .unwrap_or(0);
        let b_max = ink_bytes
            .iter()
            .skip(2)
            .step_by(4)
            .copied()
            .max()
            .unwrap_or(0);
        let a_max = ink_bytes
            .iter()
            .skip(3)
            .step_by(4)
            .copied()
            .max()
            .unwrap_or(0);
        assert!(r_max > 180 && g_max > 160 && b_max > 180 && a_max > 180);

        let flow = build_fallback_blade_slash_flow_uv_image();
        let flow_bytes = flow.data.as_ref().expect("flow uv pixel data");
        // Optical flow centered at 0.5 must exhibit non-constant RG vectors and alpha = 255.
        let flow_r_min = flow_bytes.iter().step_by(4).copied().min().unwrap_or(255);
        let flow_r_max = flow_bytes.iter().step_by(4).copied().max().unwrap_or(0);
        let flow_a_min = flow_bytes
            .iter()
            .skip(3)
            .step_by(4)
            .copied()
            .min()
            .unwrap_or(0);
        assert!(flow_r_max > flow_r_min && flow_a_min == 255);

        let refract = build_fallback_qi_shockwave_refract_image();
        let ref_bytes = refract.data.as_ref().expect("refract pixel data");
        let ref_r_min = ref_bytes.iter().step_by(4).copied().min().unwrap_or(255);
        let ref_r_max = ref_bytes.iter().step_by(4).copied().max().unwrap_or(0);
        let rim_max = ref_bytes
            .iter()
            .skip(2)
            .step_by(4)
            .copied()
            .max()
            .unwrap_or(0);
        assert!(ref_r_min < 100 && ref_r_max > 155 && rim_max > 220);

        // Per-weapon spectral profiles cover all 6 weapon classes with distinct finite HDR colors.
        let classes = [
            WeaponClass::Jian,
            WeaponClass::Dadao,
            WeaponClass::Qiang,
            WeaponClass::Tieshan,
            WeaponClass::Tiegon,
            WeaponClass::Shuangbi,
        ];
        for c in classes {
            let mut p = WuxiaBladeRibbonParams::for_weapon_class(c);
            assert!(p.core_hdr.is_finite() && p.body_hdr.is_finite() && p.rim_ink.is_finite());
            p.apply_skill_tint([6.0, 2.0, 0.5], 0.45);
            assert!(p.core_hdr.max_element() <= 2.2);
        }
        assert!(matches!(
            WuxiaBladeRibbonMaterial::fragment_shader(),
            ShaderRef::Path(p) if p.path().to_string_lossy() == "shaders/wuxia_blade_ribbon.wesl"
        ));
        assert!(matches!(
            WuxiaShockwaveRefractMaterial::fragment_shader(),
            ShaderRef::Path(p) if p.path().to_string_lossy() == "shaders/wuxia_shockwave_refract.wesl"
        ));
        // Verify sampler wrap modes: ClampToEdge for ink_flow & shockwave, Repeat-U for scrolled flow_uv.
        let clamp_desc = battle_vfx_sampler_descriptor(false);
        assert_eq!(clamp_desc.address_mode_u, ImageAddressMode::ClampToEdge);
        assert_eq!(clamp_desc.address_mode_v, ImageAddressMode::ClampToEdge);
        let repeat_desc = battle_vfx_sampler_descriptor(true);
        assert_eq!(repeat_desc.address_mode_u, ImageAddressMode::Repeat);
        assert_eq!(repeat_desc.address_mode_v, ImageAddressMode::ClampToEdge);
    }

    #[test]
    fn w16_battle_telemetry_bus_serializes_exact_audit_schema() {
        let mut bus = BattleTelemetryBus::default();
        bus.begin_frame(42, 42);
        bus.record_motion_sample(
            "jian",
            "activestrike",
            "right",
            "glide",
            "activedeflect",
            false,
            640.0,
            3,
            "stagger",
            8,
            12.4,
            1.25,
        );
        bus.record_ribbon_sample(4, 2);
        bus.record_vfx_emission(1);
        bus.record_anomaly(false, false);
        let snap = bus.snapshot_for_frame(42, 42);
        assert_eq!(bus.hitstop_events, 1);
        assert_eq!(bus.target_react_frames, 1);
        assert_eq!(bus.vfx_events_emitted, 1);
        assert_eq!(bus.max_vfx_onset_latency_frames, 1);

        let val = serde_json::to_value(&snap).expect("BattleTelemetrySample JSON");
        for key in [
            "frame",
            "tick",
            "weapon_family",
            "strike_phase",
            "evade_dir",
            "evade_phase",
            "parry_phase",
            "static_scissor_lock",
            "blade_tip_ang_vel_dps",
            "hitstop_ticks",
            "hitstop_ms",
            "hitstop_active",
            "target_hit_react",
            "target_hit_react_frames",
            "instant_corpse_teleports",
            "frozen_apose_boss_hits",
            "ribbon_subsamples_per_frame",
            "active_ribbon_emitters",
            "vfx_onset_latency_frames",
            "houdini_vfx_events_count",
            "max_joint_pop_deg",
            "foot_ground_gap_mm",
        ] {
            assert!(
                val.get(key).is_some(),
                "missing BattleTelemetrySample field `{key}`"
            );
        }
        assert_eq!(val["strike_phase"], "activestrike");
        assert_eq!(val["ribbon_subsamples_per_frame"], 4);
        assert_eq!(val["vfx_onset_latency_frames"], 1);
        assert_eq!(val["houdini_vfx_events_count"], 1);
    }

    #[test]
    fn w21_forma_vfx_weapon_palettes_have_distinct_3swatch_triads_and_zero_magenta() {
        let families = SimWeaponFamily::ALL;
        let palettes: Vec<(SimWeaponFamily, FormaWeaponPalette)> = families
            .iter()
            .copied()
            .map(|f| (f, FormaWeaponPalette::for_weapon_family(f)))
            .collect();

        for (fam, pal) in &palettes {
            // 1. FORMA Rule #1: Leading-edge core HDR strictly > 1.25 and brighter than mid_hue > outer_wisp
            let core_peak = pal.core_hdr[0].max(pal.core_hdr[1]).max(pal.core_hdr[2]);
            let mid_peak = pal.mid_hue[0].max(pal.mid_hue[1]).max(pal.mid_hue[2]);
            let wisp_peak = pal.outer_wisp[0]
                .max(pal.outer_wisp[1])
                .max(pal.outer_wisp[2]);
            assert!(
                core_peak > 1.25,
                "{fam:?} core_hdr peak {core_peak} must exceed 1.25 HDR for razor leading edge"
            );
            assert!(
                core_peak > mid_peak && mid_peak > wisp_peak * 2.5,
                "{fam:?} must obey 3-tier value hierarchy (core={core_peak:.2} > mid={mid_peak:.2} >> wisp={wisp_peak:.2})"
            );
            // Outer leading edge band stays tightly constrained to 10-15% (`0.10..=0.15`)
            assert!(
                (0.10..=0.15).contains(&pal.core_width_frac),
                "{fam:?} core_width_frac {} must lie in 10..15%",
                pal.core_width_frac
            );
            // Zero garish neon/magenta (`R > 0.5 && B > 0.35 && G < B * 0.72` is forbidden!)
            for rgb in [pal.core_hdr, pal.mid_hue, pal.outer_wisp, pal.light_tint] {
                let magenta_like = rgb[0] > 0.50 && rgb[2] > 0.35 && rgb[1] < rgb[2] * 0.72;
                assert!(
                    !magenta_like,
                    "{fam:?} swatch {rgb:?} must never read as garish neon/magenta"
                );
            }
        }

        // Verify distinct chromatic separation across primary weapon schools (Jian vs Dadao vs Qiang vs Tieshan vs Shuangbi)
        let primary = [
            SimWeaponFamily::Jian,
            SimWeaponFamily::Dadao,
            SimWeaponFamily::Qiang,
            SimWeaponFamily::Tieshan,
            SimWeaponFamily::Tiegon,
            SimWeaponFamily::Shuangbi,
        ];
        for i in 0..primary.len() {
            for j in (i + 1)..primary.len() {
                let a = Vec3::from_array(FormaWeaponPalette::for_weapon_family(primary[i]).mid_hue);
                let b = Vec3::from_array(FormaWeaponPalette::for_weapon_family(primary[j]).mid_hue);
                let dist = a.distance(b);
                assert!(
                    dist >= 0.24,
                    "weapon schools {:?} and {:?} mid_hue must stay visually distinct (dist={dist:.3})",
                    primary[i],
                    primary[j]
                );
            }
        }
    }

    #[test]
    fn w21_forma_vfx_combo_beat_escalation_is_strictly_monotonic_and_launches_finisher_waves() {
        let l1 = ComboBeatVfxScale::for_beat(CombatBeatKind::Light1);
        let l2 = ComboBeatVfxScale::for_beat(CombatBeatKind::Light2);
        let l3 = ComboBeatVfxScale::for_beat(CombatBeatKind::Light3);
        let hv = ComboBeatVfxScale::for_beat(CombatBeatKind::Heavy);

        assert!(l1.crescent_width_mul < l2.crescent_width_mul);
        assert!(l2.crescent_width_mul < l3.crescent_width_mul);
        assert!(l3.crescent_width_mul < hv.crescent_width_mul);

        assert!(l1.core_hdr_mul < l2.core_hdr_mul);
        assert!(l2.core_hdr_mul < l3.core_hdr_mul);
        assert!(l3.core_hdr_mul < hv.core_hdr_mul);

        assert!(l1.tendril_weight < l2.tendril_weight);
        assert!(l2.tendril_weight < l3.tendril_weight);
        assert!(l3.tendril_weight < hv.tendril_weight);

        assert!(l1.light_energy_mul < l2.light_energy_mul);
        assert!(l2.light_energy_mul < l3.light_energy_mul);
        assert!(l3.light_energy_mul < hv.light_energy_mul);

        assert!(!l1.emits_sword_wave_arc && !l2.emits_sword_wave_arc);
        assert!(l3.emits_sword_wave_arc && hv.emits_sword_wave_arc);
    }

    #[test]
    fn w21_forma_vfx_dynamic_core_point_light_curve_is_zero_at_idle_and_weapon_tinted() {
        // 1. Idle -> strictly 0.0 lumens, hidden (zero idle scene pollution!)
        let idle = eval_forma_core_light(FormaCoreLightInput {
            weapon: SimWeaponFamily::Jian,
            beat: CombatBeatKind::Light1,
            strike_phase: StrikePhase::None,
            strike_progress_01: 0.0,
            parry_phase: ParryPhase::None,
            hitstop_ticks: 0,
            is_indoors: false,
            clash_active_01: 0.0,
            prev_norm: 0.0,
            dt_s: 1.0 / 60.0,
        });
        assert_eq!(idle.norm, 0.0);
        assert_eq!(idle.lumens, 0.0);
        assert!(!idle.visible);

        // 2. Anticipation charge -> ~15% of peak (strictly in 0.10..=0.22)
        let antic = eval_forma_core_light(FormaCoreLightInput {
            weapon: SimWeaponFamily::Jian,
            beat: CombatBeatKind::Heavy,
            strike_phase: StrikePhase::Anticipation,
            strike_progress_01: 0.5,
            parry_phase: ParryPhase::None,
            hitstop_ticks: 0,
            is_indoors: false,
            clash_active_01: 0.0,
            prev_norm: 0.0,
            dt_s: 1.0 / 60.0,
        });
        assert!(
            (0.10..=0.22).contains(&antic.norm),
            "Anticipation charge norm {} must sit around ~15%",
            antic.norm
        );
        assert!(antic.visible && antic.lumens > 0.0);

        // 3. ActiveStrike / ActiveDeflect / HitStop -> explosive 100% peak!
        let active_peak = eval_forma_core_light(FormaCoreLightInput {
            weapon: SimWeaponFamily::Jian,
            beat: CombatBeatKind::Heavy,
            strike_phase: StrikePhase::ActiveStrike,
            strike_progress_01: 0.5,
            parry_phase: ParryPhase::None,
            hitstop_ticks: 0,
            is_indoors: false,
            clash_active_01: 0.0,
            prev_norm: antic.norm,
            dt_s: 1.0 / 60.0,
        });
        let deflect_peak = eval_forma_core_light(FormaCoreLightInput {
            weapon: SimWeaponFamily::Jian,
            beat: CombatBeatKind::Heavy,
            strike_phase: StrikePhase::None,
            strike_progress_01: 0.0,
            parry_phase: ParryPhase::ActiveDeflect,
            hitstop_ticks: 0,
            is_indoors: false,
            clash_active_01: 0.0,
            prev_norm: 0.0,
            dt_s: 1.0 / 60.0,
        });
        let hitstop_peak = eval_forma_core_light(FormaCoreLightInput {
            weapon: SimWeaponFamily::Dadao,
            beat: CombatBeatKind::Heavy,
            strike_phase: StrikePhase::FollowThrough,
            strike_progress_01: 0.3,
            parry_phase: ParryPhase::None,
            hitstop_ticks: 3,
            is_indoors: false,
            clash_active_01: 0.0,
            prev_norm: 0.8,
            dt_s: 1.0 / 60.0,
        });
        assert!((active_peak.norm - 1.0).abs() < 1e-4);
        assert!((deflect_peak.norm - 1.0).abs() < 1e-4);
        assert!((hitstop_peak.norm - 1.0).abs() < 1e-4);
        assert!(active_peak.lumens > antic.lumens * 4.5);

        // 4. Smooth exponential FollowThrough decay monotonically decreasing toward 0
        let mut prev = active_peak.norm;
        let mut prev_lum = active_peak.lumens;
        for step in [0.15_f32, 0.45, 0.75, 0.98] {
            let ft = eval_forma_core_light(FormaCoreLightInput {
                weapon: SimWeaponFamily::Jian,
                beat: CombatBeatKind::Heavy,
                strike_phase: StrikePhase::FollowThrough,
                strike_progress_01: step,
                parry_phase: ParryPhase::None,
                hitstop_ticks: 0,
                is_indoors: false,
                clash_active_01: 0.0,
                prev_norm: prev,
                dt_s: 1.0 / 60.0,
            });
            assert!(
                ft.lumens < prev_lum,
                "FollowThrough at prog={step} must decay monotonically ({} < {})",
                ft.lumens,
                prev_lum
            );
            prev = ft.norm;
            prev_lum = ft.lumens;
        }
        assert!(prev < 0.08, "late FollowThrough must decay smoothly near 0");

        // 5. Auto-tinted strictly to active weapon's mid_hue (Jian cool cyan-jade vs Dadao hot amber)
        assert!(
            active_peak.color_rgb[2] > active_peak.color_rgb[0] * 1.5,
            "Jian core light must be cool celadon-jade ({:?})",
            active_peak.color_rgb
        );
        assert!(
            hitstop_peak.color_rgb[0] > hitstop_peak.color_rgb[2] * 2.5,
            "Dadao core light must be warm vermilion-amber ({:?})",
            hitstop_peak.color_rgb
        );
    }

    #[test]
    fn w21_forma_vfx_procedural_fallbacks_satisfy_rgba8_and_clean_border_contracts() {
        let streak = build_fallback_forma_edge_streak_erosion_image();
        assert_eq!(streak.texture_descriptor.format, TextureFormat::Rgba8Unorm);
        let s_bytes = streak.data.as_ref().unwrap();
        let w = streak.texture_descriptor.size.width as usize;
        let h = streak.texture_descriptor.size.height as usize;
        // Outer leading edge (top rows V < 0.15) must have significantly higher R density than inner tail (bottom rows V > 0.75)
        let top_r: f32 = (0..(h / 8))
            .flat_map(|y| (0..w).map(move |x| f32::from(s_bytes[(y * w + x) * 4])))
            .sum::<f32>()
            / ((h / 8) * w) as f32;
        let bot_r: f32 = ((h * 3 / 4)..h)
            .flat_map(|y| (0..w).map(move |x| f32::from(s_bytes[(y * w + x) * 4])))
            .sum::<f32>()
            / ((h - h * 3 / 4) * w) as f32;
        assert!(
            top_r > bot_r * 3.0 && top_r > 80.0,
            "forma_edge_streak_erosion leading edge R ({top_r:.1}) must dominate inward tail ({bot_r:.1})"
        );

        let tendrils = build_fallback_forma_qi_tendrils_alpha_image();
        assert_eq!(
            tendrils.texture_descriptor.format,
            TextureFormat::Rgba8Unorm
        );
        let t_bytes = tendrils.data.as_ref().unwrap();
        let t_max = t_bytes
            .iter()
            .skip(3)
            .step_by(4)
            .copied()
            .max()
            .unwrap_or(0);
        let t_min = t_bytes
            .iter()
            .skip(3)
            .step_by(4)
            .copied()
            .min()
            .unwrap_or(255);
        assert!(t_max > 140 && t_min == 0);

        let clash = build_fallback_forma_anamorphic_clash_image();
        assert_eq!(clash.texture_descriptor.format, TextureFormat::Rgba8Unorm);
        let c_bytes = clash.data.as_ref().unwrap();
        let cw = clash.texture_descriptor.size.width as usize;
        let ch = clash.texture_descriptor.size.height as usize;
        // Center must be crisp white-hot (> 210), and ALL border pixels must be exact 0 (zero quad clipping!)
        let center_a = c_bytes[((ch / 2) * cw + (cw / 2)) * 4 + 3];
        assert!(
            center_a > 210,
            "clash nucleus alpha {center_a} must be crisp"
        );
        for x in 0..cw {
            assert_eq!(c_bytes[x * 4 + 3], 0, "top border must be 0");
            assert_eq!(
                c_bytes[((ch - 1) * cw + x) * 4 + 3],
                0,
                "bottom border must be 0"
            );
        }
        for y in 0..ch {
            assert_eq!(c_bytes[(y * cw) * 4 + 3], 0, "left border must be 0");
            assert_eq!(
                c_bytes[(y * cw + (cw - 1)) * 4 + 3],
                0,
                "right border must be 0"
            );
        }
    }

    #[test]
    fn w23_boss_vfx_telegraphs_all_11_shapes_subdued_hdr_and_no_neon_floor_bloat() {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        sim.combat_physics_v2_enabled = false;

        let all_shapes: [(BossTelegraphShape, f32); 11] = [
            (BossTelegraphShape::Circle, 3.0),
            (
                BossTelegraphShape::Cone {
                    half_arc_u16: 8_192,
                },
                4.0,
            ),
            (BossTelegraphShape::CalligraphyArc, 8.0),
            (BossTelegraphShape::EarthFissureLine, 9.0),
            (BossTelegraphShape::VortexDrillCone, 10.0),
            (BossTelegraphShape::CrystalFanVolley, 11.0),
            (BossTelegraphShape::InkCrossFlank, 12.0),
            (BossTelegraphShape::VajraDomeWave, 13.0),
            (BossTelegraphShape::SonicCrescentWall, 14.0),
            (BossTelegraphShape::WhipSnareTether, 15.0),
            (BossTelegraphShape::MandalaVolleyRing, 16.0),
        ];

        let mut app = App::new();
        app.init_resource::<Assets<WuxiaVfxMaterial>>();
        app.insert_resource(crate::SimRes(sim));
        let mat_h = app
            .world_mut()
            .resource_mut::<Assets<WuxiaVfxMaterial>>()
            .add(WuxiaVfxMaterial {
                fx: WuxiaVfxParams {
                    core_hdr: Vec4::ZERO,
                    rim_color: Vec4::ZERO,
                    scroll_params: Vec4::ZERO,
                    shape_params: Vec4::ZERO,
                },
            });
        app.world_mut().spawn((
            BossTelegraphSlot {
                idx: 0,
                mat: mat_h.clone(),
            },
            Transform::default(),
            Visibility::Hidden,
        ));
        app.add_systems(Update, sync_boss_telegraphs);

        for (shape, expected_mode) in all_shapes {
            {
                let mut sim_res = app.world_mut().resource_mut::<crate::SimRes>();
                let px = sim_res.0.player.x_mm;
                let pz = sim_res.0.player.z_mm;
                sim_res.0.boss_telegraphs.clear();
                sim_res
                    .0
                    .boss_telegraphs
                    .push(jianghu_sim::sim::SimBossTelegraph {
                        id: 1,
                        caster_idx: jianghu_sim::WuxiaLegendBossId::Jiansheng.caster_id(),
                        shape,
                        x_mm: px,
                        z_mm: pz,
                        yaw_u16: 0,
                        radius_mm: 5_400,
                        age_ticks: 10,
                        windup_ticks: 24,
                        damage: 200,
                        is_palace: false,
                        is_fortress: false,
                        enraged: true,
                        title_zh: "剑二十三",
                    });
            }
            app.update();

            let mats = app.world().resource::<Assets<WuxiaVfxMaterial>>();
            let fx = &mats.get(&mat_h).expect("telegraph mat").fx;
            assert!(
                (fx.shape_params.y - expected_mode).abs() < 1e-3,
                "shape {shape:?} expected shader mode {expected_mode}, got {}",
                fx.shape_params.y
            );
            let peak_rgb = fx.core_hdr.x.max(fx.core_hdr.y).max(fx.core_hdr.z);
            assert!(
                peak_rgb <= 1.65,
                "shape {shape:?} HDR peak {peak_rgb:.2} must stay <= 1.65 (anti-slop neon cap!)"
            );
            assert!(
                fx.core_hdr.w <= 0.62,
                "shape {shape:?} alpha {:.2} must stay <= 0.62",
                fx.core_hdr.w
            );
        }
    }

    #[test]
    fn w24_contract_c_battle_telemetry_emits_all_16_rom_keys_and_spectral_dodge_echo_pool_is_blue_celadon()
     {
        // 1. Contract C telemetry serialization: all 16 Wave-24 ROM keys present and accurate.
        let mut bus = BattleTelemetryBus::default();
        bus.begin_frame(42, 120);
        bus.record_w24_rom_sample(BattleRomTelemetry {
            shoulder_pitch_deg: 64.5,
            shoulder_abd_deg: 72.0,
            clavicle_elev_deg: 21.5,
            spine_pitch_deg: 34.0,
            spine_roll_deg: -14.5,
            pelvis_roll_deg: -8.0,
            pelvis_drop_m: 0.27,
            hip_flex_deg: 58.0,
            wrist_whip_deg: 28.5,
            l_elbow_flex_deg: 94.0,
            r_elbow_flex_deg: 112.0,
            offhand_counter_deg: 126.0,
            shoulder_exc_deg: 108.0,
        });
        bus.record_w24_boss_rom(68.0, -0.22, 124.0, 98.0);
        let snap = bus.snapshot_for_frame(42, 120);
        let val = serde_json::to_value(&snap).expect("BattleTelemetrySample Contract C JSON");
        let obj = val.as_object().expect("JSON object");
        for key in [
            "shoulder_pitch_deg",
            "shoulder_abd_deg",
            "clavicle_elev_deg",
            "spine_pitch_deg",
            "spine_roll_deg",
            "pelvis_roll_deg",
            "pelvis_drop_m",
            "hip_flex_deg",
            "wrist_whip_deg",
            "l_elbow_flex_deg",
            "r_elbow_flex_deg",
            "offhand_counter_deg",
            "boss_spine_twist_deg",
            "boss_pelvis_drop_m",
            "boss_shoulder_exc_deg",
            "boss_knee_flex_deg",
        ] {
            assert!(
                obj.contains_key(key),
                "missing Contract C BattleTelemetrySample key `{key}`"
            );
        }
        assert!((snap.pelvis_drop_m - 0.27).abs() < 1e-3);
        assert!((snap.boss_spine_twist_deg - 68.0).abs() < 1e-3);
        assert!((snap.boss_pelvis_drop_m + 0.22).abs() < 1e-3);
        assert!((snap.boss_knee_flex_deg - 98.0).abs() < 1e-3);

        // 2. Blue-celadon spectral dodge echo palette invariants (`HDR <= 1.6`, `0%` magenta!).
        let peak_hdr = SPECTRAL_DODGE_ECHO_CORE_HDR
            .x
            .max(SPECTRAL_DODGE_ECHO_CORE_HDR.y)
            .max(SPECTRAL_DODGE_ECHO_CORE_HDR.z);
        assert!(
            peak_hdr <= SPECTRAL_DODGE_ECHO_MAX_HDR,
            "spectral dodge echo HDR {peak_hdr:.2} must stay <= {SPECTRAL_DODGE_ECHO_MAX_HDR}"
        );
        assert!(
            SPECTRAL_DODGE_ECHO_CORE_HDR.z > SPECTRAL_DODGE_ECHO_CORE_HDR.x * 4.0
                && SPECTRAL_DODGE_ECHO_CORE_HDR.y > SPECTRAL_DODGE_ECHO_CORE_HDR.x * 3.0,
            "spectral dodge echo must be pure blue-celadon with 0% magenta"
        );
        assert!(SPECTRAL_DODGE_ECHO_CORE_HDR.w <= 0.48);

        // 3. Zero-alloc pool trigger on Hero lateral evade (`EvadePhase::Glide`).
        let mut sim =
            jianghu_sim::SimWorld::new(2026, 64, 8, &jianghu_core::ContentRegistry::default());
        sim.player.combat_style_state.evade_dir = jianghu_sim::combat_style::EvadeDirection::Left;
        sim.player.combat_style_state.evade_phase = jianghu_sim::combat_style::EvadePhase::Glide;
        let mut pool = SpectralDodgeEchoPool::new();
        for _ in 0..10 {
            pool.step_for_sim(&sim, 1.0 / 60.0);
        }
        assert!(
            pool.total_emitted >= 3,
            "lateral evade must emit >= 3 overlapping spectral echoes (got {})",
            pool.total_emitted
        );
        assert!(
            pool.slots
                .iter()
                .any(|s| s.active && s.bank_rad < -0.35 && s.crouch_m >= 0.25)
        );
        // Mesh builds cleanly with valid triangles.
        let mesh = build_spectral_dodge_echo_mesh();
        assert!(mesh.count_vertices() >= 20);

        // 4. Zero-B0001 ECS schedule smoke check: `tick_vfx_and_pools` runs with `SpectralDodgeEchoEntity`
        //    and `SpectralDodgeEchoPool` alongside `SoleRippleEntity` / `ActiveVfx` / `DebrisSlot`!
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<WuxiaVfxMaterial>>()
            .init_resource::<Assets<Image>>()
            .insert_resource(crate::SimRes(sim))
            .insert_resource(crate::FrameSimDelta {
                seconds: 1.0 / 60.0,
                move_requested: false,
            })
            .insert_resource(SoleRipplePool::new())
            .insert_resource(SpectralDodgeEchoPool::new());
        let echo_mat = app
            .world_mut()
            .resource_mut::<Assets<WuxiaVfxMaterial>>()
            .add(WuxiaVfxMaterial {
                fx: WuxiaVfxParams {
                    core_hdr: SPECTRAL_DODGE_ECHO_CORE_HDR,
                    rim_color: SPECTRAL_DODGE_ECHO_RIM_COLOR,
                    scroll_params: Vec4::new(1.6, 1.1, 3.0, 0.0),
                    shape_params: Vec4::new(0.14, 0.0, 0.30, 0.0),
                },
            });
        let echo_ent = app
            .world_mut()
            .spawn((
                SpectralDodgeEchoEntity {
                    idx: 0,
                    mat: echo_mat.clone(),
                },
                Transform::default(),
                Visibility::Hidden,
            ))
            .id();
        // Verify `tick_vfx_and_pools` initializes with zero B0001 parameter conflicts!
        let mut schedule = Schedule::default();
        schedule.add_systems(tick_vfx_and_pools);
        schedule
            .initialize(app.world_mut())
            .expect("tick_vfx_and_pools zero B0001");
        let _ = echo_ent;
    }

    #[test]
    fn w25_spectral_dodge_echo_mode7_rear_offset_portrait_suppression_and_water_only_splashes() {
        // 1. Sleek 12-segment translucent Mode-7 dodge echo (`alpha in [0.18, 0.28]`, HDR <= 1.25).
        assert_eq!(SPECTRAL_DODGE_ECHO_SHADER_MODE, 7.0);
        assert!(
            (0.18..=0.28).contains(&SPECTRAL_DODGE_ECHO_CORE_HDR.w),
            "echo alpha must be softly translucent in [0.18, 0.28], got {}",
            SPECTRAL_DODGE_ECHO_CORE_HDR.w
        );
        const {
            assert!(SPECTRAL_DODGE_ECHO_MAX_HDR <= 1.25);
        }
        let mesh = build_spectral_dodge_echo_mesh();
        assert!(
            mesh.count_vertices() >= 80,
            "smooth 12-segment cloak + curved mist veil must have >= 80 vertices (no 4-sided crystal!)"
        );

        // 2. Rearward offset `-0.55 m` behind dodge velocity prevents leg/shin overlap!
        let mut sim =
            jianghu_sim::SimWorld::new(2027, 64, 8, &jianghu_core::ContentRegistry::default());
        sim.player.x_mm = 10_000;
        sim.player.z_mm = 4_000;
        sim.player.vel_x_mm = 6_000; // dodging along +X
        sim.player.vel_z_mm = 0;
        sim.player.combat_style_state.evade_dir =
            jianghu_sim::combat_style::EvadeDirection::Forward;
        sim.player.combat_style_state.evade_phase = jianghu_sim::combat_style::EvadePhase::Glide;
        let mut echoes = SpectralDodgeEchoPool::new();
        echoes.step_for_sim(&sim, 1.0 / 60.0);
        let first = echoes
            .slots
            .iter()
            .find(|s| s.active)
            .expect("expected active dodge echo");
        let hero_xz = Vec2::new(m(sim.player.x_mm), m(sim.player.z_mm));
        let echo_xz = Vec2::new(first.pos.x, first.pos.z);
        assert!(
            (hero_xz.x - echo_xz.x - SPECTRAL_DODGE_ECHO_REAR_OFFSET_M).abs() < 0.02,
            "echo must trail -{SPECTRAL_DODGE_ECHO_REAR_OFFSET_M} m behind +X dodge velocity (hero={hero_xz:?}, echo={echo_xz:?})"
        );

        // 3. Dry-floor & indoor water-splash gate: `is_rain_wet_surface` returns `false` even in rain!
        sim.weather.regime = jianghu_sim::WeatherRegime::JiangnanRain;
        sim.player.is_indoors = false;
        assert!(
            !SoleRipplePool::is_rain_wet_surface(&sim),
            "live gameplay must gate water splashes strictly to FootSurface::Water (no dry-floor splashes)"
        );

        // 4. Smooth C1 VFX spawn/despawn envelope (`#1507` fluidity — zero pop-in/pop-out!).
        assert_eq!(c1_vfx_envelope(0.0, 0.16), 0.0);
        assert!((c1_vfx_envelope(0.16, 0.16) - 1.0).abs() < 1e-5);
        assert_eq!(c1_vfx_envelope(1.0, 0.16), 0.0);
        let mut prev = 0.0_f32;
        for step in 1..=100 {
            let v = c1_vfx_envelope(step as f32 / 100.0, 0.16);
            assert!(
                (v - prev).abs() < 0.14,
                "C1 VFX envelope must be smooth without step pops"
            );
            prev = v;
        }

        // 5. Portrait beat VFX suppression (`is_boss_portrait_active`) triggers cleanly for Legend & Mountain portraits.
        assert!(!is_boss_portrait_active(&sim));
        sim.wuxia_gauntlet.bosses[0].engaged = true;
        sim.wuxia_gauntlet.bosses[0].hp = 1_000;
        sim.wuxia_gauntlet.bosses[0].attack_cd_ticks =
            crate::showcase::BOSS_PORTRAIT_POSE_CD_THRESHOLD;
        assert!(is_boss_portrait_active(&sim));
        sim.wuxia_gauntlet.bosses[0].engaged = false;
        assert!(!is_boss_portrait_active(&sim));
        sim.mountain_trials.bosses[2].sparring_active = true;
        sim.mountain_trials.bosses[2].hp = 1_000;
        sim.mountain_trials.bosses[2].attack_cd_ticks =
            crate::showcase::BOSS_PORTRAIT_POSE_CD_THRESHOLD;
        assert!(is_boss_portrait_active(&sim));
    }

    #[test]
    fn w25p2_thunder_and_storm_vfx_stay_cool_indigo_zero_magenta_spike() {
        // 1. Secondary particle burst for thunder/storm/superconduct never spawns magenta VioletSpark.
        for kind in [
            SimVfxKind::ThunderSkyBolt,
            SimVfxKind::StormJudgementUltimate,
            SimVfxKind::SuperconductChain,
        ] {
            let mapped = particle_burst_kind_for_vfx(kind);
            assert_eq!(
                mapped,
                SimVfxKind::FrostSpikeFan,
                "{kind:?} must remap away from magenta VioletSpark bursts"
            );
            let clean = sanitize_lightning_hdr_rgb(kind, [4.2, 3.1, 9.8]);
            assert!(
                clean[0] < clean[1] * 0.70 && clean[1] < clean[2],
                "{kind:?} sanitized HDR must stay cool electric indigo-blue (R < 0.7*G < B), got {clean:?}"
            );
        }
        // Non-thunder VFX (e.g. fire lotus) remain completely untouched!
        let fire = sanitize_lightning_hdr_rgb(SimVfxKind::FireMeteorLotus, [4.0, 1.4, 0.2]);
        assert_eq!(fire, [4.0, 1.4, 0.2]);
    }
}
