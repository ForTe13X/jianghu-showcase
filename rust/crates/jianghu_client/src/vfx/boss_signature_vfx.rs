//! Wave-22 (`M130`, Track `W22-5`): `Jiansheng` 64-Sword 3-Tier Bagua Lotus Mandala,
//! `Dugu Jiujian` 9-Break Counter Flash & 12-Style Wuxia Boss Pantheon Signature VFX Pools.
//!
//! Zero-allocation, `NotShadowCaster`, pre-allocated GPU pools initialized once during
//! `vfx::init_vfx` and driven strictly read-only from `SimWorld`:
//! 1. **64-Sword 3-Tier Bagua Lotus Mandala** (`16` Inner `r=1.15/0.82m` + `20` Middle counter-spin
//!    `r=1.88/1.08m` + `28` Outer sunburst `r=2.68/1.30m`, `y >= 1.24m`, camera clearance `>= 2.80m`)
//!    driven live from `BossPhaseDomainState` (`AmbientFloating -> ShatterFocus ->
//!    AwakeningLotusRise -> SpiralConvergencePoJian -> SovereignSunburstMandala`).
//! 2. **Octagonal Bagua Altar + `凝时剑域` Obsidian-Cyan Sword Domain Ring** backed linearly
//!    (`is_srgb = false`, `Rgba8Unorm`) by `vfx/boss_styles/jiansheng_bagua_mandala.png`.
//! 3. **`DuguJiujian` 9-Break Counter & `凌波残影` Focus-Dilation Slash Cards** backed linearly by
//!    `vfx/boss_styles/dugu_nine_break_slash.png`.
//! 4. **12-Style Boss Domain Decals & Signature Burst Cards** backed linearly by the 2×2 quad-atlas
//!    `vfx/boss_styles/boss_domain_decals_atlas.png` (Q1 Guqin, Q2 Frost Fan, Q3 Storm Hammer,
//!    Q4 Whip/Dragon) and every `BossStyleProfile`'s non-magenta FORMA 3-swatch palette.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::{
    asset::RenderAssetUsages,
    ecs::system::SystemParam,
    gltf::GltfAssetLabel,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    math::Affine2,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use jianghu_sim::{
    BossTelegraphShape, SimWorld,
    wuxia_boss_gauntlet::{
        BossChoreoBeat, BossMartialStyleId, BossPhaseDomainState, BossSignatureVfxKind,
        BossSkillMoveId, FormaSwatchPalette, JIANSHENG_ARC_SPAN_DEG, JIANSHENG_CAMERA_CLEARANCE_MM,
        JIANSHENG_MANDALA_SWORD_TOTAL, JIANSHENG_MIN_BLADE_Y_MM, LINGBO_FOCUS_DILATION_BPS,
        MandalaStage, jiansheng_mandala_ring_specs,
    },
};

use super::{BattleShaderTextures, calibrate_vfx_hdr_rgb};
use crate::{actors::m, framing::PlayView};

/// Relative asset path for `Jiansheng`'s octagonal Bagua lotus mandala altar (512×512 linear RGBA8).
pub const BOSS_JIANSHENG_BAGUA_MANDALA_REL: &str = "vfx/boss_styles/jiansheng_bagua_mandala.png";
/// Relative asset path for `Dugu Jiujian`'s 9-Break coaxial slash & shatter map (512×512 linear RGBA8).
pub const BOSS_DUGU_NINE_BREAK_SLASH_REL: &str = "vfx/boss_styles/dugu_nine_break_slash.png";
/// Relative asset path for the 2×2 Boss Domain Decals quad-atlas (512×512 linear RGBA8).
pub const BOSS_DOMAIN_DECALS_ATLAS_REL: &str = "vfx/boss_styles/boss_domain_decals_atlas.png";
/// Wave-23 Contract-A Copernicus 2.0 dry-brush calligraphic ground telegraph (512×512 linear RGBA8).
pub const BOSS_CALLIGRAPHY_INK_TELEGRAPH_REL: &str =
    "vfx/boss_styles/calligraphy_ink_telegraph.png";
/// Wave-23 Contract-A Copernicus 2.0 tectonic cracked-earth fissure ground map (512×512 linear RGBA8).
pub const BOSS_CRACKED_EARTH_FISSURE_REL: &str = "vfx/boss_styles/cracked_earth_fissure.png";

/// Fixed pre-allocated floating Jian blade count for `Jiansheng`'s Phase-3 Bagua Lotus Mandala (`64`).
pub const MANDALA_SWORD_POOL_CAP: usize = JIANSHENG_MANDALA_SWORD_TOTAL as usize;
/// Fixed pre-allocated `DuguJiujian` 9-Break / `ClashBind` slash card pool slots.
pub const DUGU_NINE_BREAK_POOL_CAP: usize = 4;
/// Fixed pre-allocated 12-style ground domain decal slots.
pub const BOSS_DOMAIN_DECAL_POOL_CAP: usize = 4;
/// Fixed pre-allocated 12-style signature burst card slots.
pub const BOSS_SIGNATURE_BURST_POOL_CAP: usize = 8;
/// Fixed pre-allocated Wave-23 Houdini 22 3D martial VFX prop slots (`12`, zero runtime allocs).
pub const BOSS_3D_PROP_POOL_CAP: usize = 12;
/// Total zero-churn pre-allocated boss signature VFX entities (`64 + 2 + 4 + 4 + 8 + 12 = 94`).
#[allow(dead_code)]
pub const TOTAL_PREALLOCATED_BOSS_VFX_ENTITIES: usize = MANDALA_SWORD_POOL_CAP
    + 2
    + DUGU_NINE_BREAK_POOL_CAP
    + BOSS_DOMAIN_DECAL_POOL_CAP
    + BOSS_SIGNATURE_BURST_POOL_CAP
    + BOSS_3D_PROP_POOL_CAP;

/// Ten Contract-A (`W23-2`) native Houdini 22.0.508 procedural 3D boss martial VFX meshes
/// (`rust/assets/vfx/boss_3d/*.glb`, unified `Mesh0/Primitive0` with finite normals, UVs & `COLOR_0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Boss3dMeshKind {
    SculptedSongJian = 0,
    CalligraphicSlashRibbon = 1,
    MoltenFissureRidge = 2,
    SpearVortexHelix = 3,
    FrostCrystalLance = 4,
    WhipDragonCoil = 5,
    GuqinSonicCrescent = 6,
    VajraBronzeBellLattice = 7,
    TwinDaggerInkCross = 8,
    PalmDragonSpiral = 9,
}

impl Boss3dMeshKind {
    pub const COUNT: usize = 10;
    pub const ALL: [Self; Self::COUNT] = [
        Self::SculptedSongJian,
        Self::CalligraphicSlashRibbon,
        Self::MoltenFissureRidge,
        Self::SpearVortexHelix,
        Self::FrostCrystalLance,
        Self::WhipDragonCoil,
        Self::GuqinSonicCrescent,
        Self::VajraBronzeBellLattice,
        Self::TwinDaggerInkCross,
        Self::PalmDragonSpiral,
    ];

    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }

    #[inline]
    pub const fn rel_path(self) -> &'static str {
        match self {
            Self::SculptedSongJian => "vfx/boss_3d/sculpted_song_jian.glb",
            Self::CalligraphicSlashRibbon => "vfx/boss_3d/calligraphic_slash_ribbon.glb",
            Self::MoltenFissureRidge => "vfx/boss_3d/molten_fissure_ridge.glb",
            Self::SpearVortexHelix => "vfx/boss_3d/spear_vortex_helix.glb",
            Self::FrostCrystalLance => "vfx/boss_3d/frost_crystal_lance.glb",
            Self::WhipDragonCoil => "vfx/boss_3d/whip_dragon_coil.glb",
            Self::GuqinSonicCrescent => "vfx/boss_3d/guqin_sonic_crescent.glb",
            Self::VajraBronzeBellLattice => "vfx/boss_3d/vajra_bronze_bell_lattice.glb",
            Self::TwinDaggerInkCross => "vfx/boss_3d/twin_dagger_ink_cross.glb",
            Self::PalmDragonSpiral => "vfx/boss_3d/palm_dragon_spiral.glb",
        }
    }

    /// True when this GLB carries metallic forged steel/bronze PBR surface calibration.
    #[inline]
    pub const fn is_metallic_forged(self) -> bool {
        matches!(self, Self::SculptedSongJian | Self::VajraBronzeBellLattice)
    }

    /// True when this GLB represents solid physical stone/glacial crystal (opaque lit PBR).
    #[inline]
    pub const fn is_physical_solid(self) -> bool {
        matches!(
            self,
            Self::SculptedSongJian
                | Self::MoltenFissureRidge
                | Self::FrostCrystalLance
                | Self::VajraBronzeBellLattice
        )
    }
}

/// Minimum height above boss ground plane for any mandala blade (`1.24 m`).
pub const MANDALA_MIN_BLADE_Y_M: f32 = JIANSHENG_MIN_BLADE_Y_MM as f32 * 0.001;
/// Minimum world-space clearance from the active camera eye (`2.80 m`).
pub const MANDALA_CAMERA_CLEARANCE_M: f32 = JIANSHENG_CAMERA_CLEARANCE_MM as f32 * 0.001;
/// Starting angle (`-58°`) of the `296°` horseshoe-wheel halo arc (`-58°..+238°`).
const MANDALA_ARC_START_RAD: f32 = -58.0_f32.to_radians();
/// Total angular span (`296°`) of the horseshoe-wheel halo arc.
const MANDALA_ARC_SPAN_RAD: f32 = (JIANSHENG_ARC_SPAN_DEG as f32).to_radians();

/// Four quadrants of Houdini 22 `boss_domain_decals_atlas.png` (2×2 quad-atlas, 4px zero-border/tile).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BossDomainAtlasQuad {
    /// Q1 (top-left): Sonic Guqin (`天魔八音琴`) concentric ink-gold Chladni acoustic waves.
    GuqinWaves = 0,
    /// Q2 (top-right): Frost War-Fan (`寒霜折扇`) 6-fold ice-needle burst & vortex.
    FrostFanNeedles = 1,
    /// Q3 (bottom-left): Storm War-Hammer (`雷霆重锤`) radial lightning-fissure impact crater.
    StormHammerCrater = 2,
    /// Q4 (bottom-right): Crimson Soft-Whip / Golden Dragon-Qi dual spiral qi vortex.
    WhipDragonSpiral = 3,
}

impl BossDomainAtlasQuad {
    /// Exact 2×2 atlas UV `Affine2` mapping `[0,1]^2` into the target quadrant with zero bleed.
    #[inline]
    #[must_use]
    pub fn uv_transform(self) -> Affine2 {
        let idx = self as u8;
        let col = f32::from(idx & 1);
        let row = f32::from((idx >> 1) & 1);
        Affine2::from_scale_angle_translation(
            Vec2::splat(0.5),
            0.0,
            Vec2::new(col * 0.5, row * 0.5),
        )
    }
}

/// Authoritative linear texture source bound onto a boss style's domain decal & burst cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BossDecalTextureSource {
    BaguaMandala,
    NineBreakSlash,
    AtlasQuad(BossDomainAtlasQuad),
    CalligraphyInkTelegraph,
    CrackedEarthFissure,
}

/// Visual VFX descriptor mapping each of the 12 `BossMartialStyleId` archetypes onto its linear
/// Houdini texture, 2×2 UV quadrant, bespoke Contract-A 3D VFX meshes, non-magenta FORMA 3-swatch
/// palette, and domain choreography.
#[derive(Clone, Copy, Debug)]
pub struct BossStyleVfxDescriptor {
    #[allow(dead_code)]
    pub style_id: BossMartialStyleId,
    #[allow(dead_code)]
    pub signature_vfx: BossSignatureVfxKind,
    pub palette: FormaSwatchPalette,
    #[allow(dead_code)]
    pub decal_source: BossDecalTextureSource,
    pub burst_source: BossDecalTextureSource,
    #[allow(dead_code)]
    pub primary_3d_mesh: Boss3dMeshKind,
    pub secondary_3d_mesh: Boss3dMeshKind,
    pub ground_telegraph_map: BossDecalTextureSource,
    pub domain_radius_m: f32,
    pub burst_radius_m: f32,
    pub spin_speed_rad_s: f32,
    pub vertical_slash_cards: bool,
    pub domain_tint_hdr: [f32; 3],
}

/// Returns the deterministic visual VFX descriptor for any of the 12 Pantheon boss styles.
#[must_use]
pub fn descriptor_for_style(style: BossMartialStyleId) -> BossStyleVfxDescriptor {
    let profile = style.profile();
    let palette = profile.palette;
    let clamped_core = calibrate_vfx_hdr_rgb(palette.core_hdr, 1.58);
    let (
        decal_source,
        burst_source,
        primary_3d_mesh,
        secondary_3d_mesh,
        ground_telegraph_map,
        domain_radius_m,
        burst_radius_m,
        spin_speed_rad_s,
        vertical_slash_cards,
    ) = match profile.signature_vfx {
        BossSignatureVfxKind::NineBreakVoidSlash => (
            BossDecalTextureSource::NineBreakSlash,
            BossDecalTextureSource::NineBreakSlash,
            Boss3dMeshKind::CalligraphicSlashRibbon,
            Boss3dMeshKind::SculptedSongJian,
            BossDecalTextureSource::CalligraphyInkTelegraph,
            3.10,
            2.45,
            0.85,
            true,
        ),
        BossSignatureVfxKind::BaguaSixtyFourSwordMandala => (
            BossDecalTextureSource::BaguaMandala,
            BossDecalTextureSource::NineBreakSlash,
            Boss3dMeshKind::SculptedSongJian,
            Boss3dMeshKind::CalligraphicSlashRibbon,
            BossDecalTextureSource::CalligraphyInkTelegraph,
            4.35,
            2.75,
            0.42,
            true,
        ),
        BossSignatureVfxKind::EmberCleaveFissure => (
            BossDecalTextureSource::AtlasQuad(BossDomainAtlasQuad::StormHammerCrater),
            BossDecalTextureSource::NineBreakSlash,
            Boss3dMeshKind::MoltenFissureRidge,
            Boss3dMeshKind::CalligraphicSlashRibbon,
            BossDecalTextureSource::CrackedEarthFissure,
            3.45,
            2.35,
            0.55,
            true,
        ),
        BossSignatureVfxKind::PhoenixMultiThrustCone => (
            BossDecalTextureSource::AtlasQuad(BossDomainAtlasQuad::FrostFanNeedles),
            BossDecalTextureSource::NineBreakSlash,
            Boss3dMeshKind::SpearVortexHelix,
            Boss3dMeshKind::CalligraphicSlashRibbon,
            BossDecalTextureSource::CalligraphyInkTelegraph,
            3.60,
            2.60,
            1.35,
            true,
        ),
        BossSignatureVfxKind::FrostGaleNeedleVolley => (
            BossDecalTextureSource::AtlasQuad(BossDomainAtlasQuad::FrostFanNeedles),
            BossDecalTextureSource::AtlasQuad(BossDomainAtlasQuad::FrostFanNeedles),
            Boss3dMeshKind::FrostCrystalLance,
            Boss3dMeshKind::CalligraphicSlashRibbon,
            BossDecalTextureSource::CalligraphyInkTelegraph,
            3.55,
            2.30,
            1.65,
            false,
        ),
        BossSignatureVfxKind::ShadowInkCrossBlink => (
            BossDecalTextureSource::NineBreakSlash,
            BossDecalTextureSource::NineBreakSlash,
            Boss3dMeshKind::TwinDaggerInkCross,
            Boss3dMeshKind::CalligraphicSlashRibbon,
            BossDecalTextureSource::CalligraphyInkTelegraph,
            2.95,
            2.15,
            -1.85,
            true,
        ),
        BossSignatureVfxKind::BronzeWhirlwindBellDome => (
            BossDecalTextureSource::AtlasQuad(BossDomainAtlasQuad::GuqinWaves),
            BossDecalTextureSource::AtlasQuad(BossDomainAtlasQuad::GuqinWaves),
            Boss3dMeshKind::VajraBronzeBellLattice,
            Boss3dMeshKind::MoltenFissureRidge,
            BossDecalTextureSource::CrackedEarthFissure,
            3.70,
            2.40,
            1.10,
            false,
        ),
        BossSignatureVfxKind::StormHammerSeismicCrater => (
            BossDecalTextureSource::AtlasQuad(BossDomainAtlasQuad::StormHammerCrater),
            BossDecalTextureSource::AtlasQuad(BossDomainAtlasQuad::StormHammerCrater),
            Boss3dMeshKind::MoltenFissureRidge,
            Boss3dMeshKind::VajraBronzeBellLattice,
            BossDecalTextureSource::CrackedEarthFissure,
            3.95,
            2.75,
            0.28,
            false,
        ),
        BossSignatureVfxKind::DragonTaijiQiVortex => (
            BossDecalTextureSource::AtlasQuad(BossDomainAtlasQuad::WhipDragonSpiral),
            BossDecalTextureSource::AtlasQuad(BossDomainAtlasQuad::WhipDragonSpiral),
            Boss3dMeshKind::PalmDragonSpiral,
            Boss3dMeshKind::CalligraphicSlashRibbon,
            BossDecalTextureSource::CalligraphyInkTelegraph,
            3.85,
            2.60,
            1.45,
            false,
        ),
        BossSignatureVfxKind::SolarArrowVolleyRain => (
            BossDecalTextureSource::AtlasQuad(BossDomainAtlasQuad::FrostFanNeedles),
            BossDecalTextureSource::NineBreakSlash,
            Boss3dMeshKind::PalmDragonSpiral,
            Boss3dMeshKind::SpearVortexHelix,
            BossDecalTextureSource::CalligraphyInkTelegraph,
            3.80,
            2.45,
            0.92,
            true,
        ),
        BossSignatureVfxKind::CrimsonWhipSnareArc => (
            BossDecalTextureSource::AtlasQuad(BossDomainAtlasQuad::WhipDragonSpiral),
            BossDecalTextureSource::AtlasQuad(BossDomainAtlasQuad::WhipDragonSpiral),
            Boss3dMeshKind::WhipDragonCoil,
            Boss3dMeshKind::CalligraphicSlashRibbon,
            BossDecalTextureSource::CalligraphyInkTelegraph,
            4.05,
            2.65,
            -1.72,
            true,
        ),
        BossSignatureVfxKind::SonicGuqinInkWave => (
            BossDecalTextureSource::AtlasQuad(BossDomainAtlasQuad::GuqinWaves),
            BossDecalTextureSource::AtlasQuad(BossDomainAtlasQuad::GuqinWaves),
            Boss3dMeshKind::GuqinSonicCrescent,
            Boss3dMeshKind::CalligraphicSlashRibbon,
            BossDecalTextureSource::CalligraphyInkTelegraph,
            4.20,
            2.75,
            0.76,
            false,
        ),
    };
    BossStyleVfxDescriptor {
        style_id: style,
        signature_vfx: profile.signature_vfx,
        palette,
        decal_source,
        burst_source,
        primary_3d_mesh,
        secondary_3d_mesh,
        ground_telegraph_map,
        domain_radius_m,
        burst_radius_m,
        spin_speed_rad_s,
        vertical_slash_cards,
        domain_tint_hdr: clamped_core,
    }
}

/// Unified slot tag placed on all 94 pre-allocated boss signature VFX entities so a single ECS
/// query animates every slot in-place with zero `B0001` aliasing conflicts against `vfx.rs`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossSignatureVfxSlot {
    /// One of the 64 sculpted Song `Jian` blades (`tier 0=Inner 16, 1=Middle 20, 2=Outer 28`).
    MandalaSword { index: u8, tier: u8, tier_index: u8 },
    /// Ground-hugging octagonal Bagua lotus altar beneath `Jiansheng`.
    JianshengBaguaAltar,
    /// Subtle obsidian-cyan `凝时剑域` / `凌波残影` temporal domain perimeter whisper.
    JianshengDomainRing,
    /// `Dugu Jiujian` 9-Break counter flash & `ClashBind` steel-lock slash card (`0..4`).
    DuguNineBreak(u8),
    /// Ground-projected 12-style boss domain & Copernicus ink/fissure decal quad (`0..4`).
    BossDomainDecal(u8),
    /// Aerial/radial 12-style signature burst card (`0..8`).
    BossSignatureBurst(u8),
    /// Wave-23 Houdini 22 procedural 3D boss martial VFX geometry prop (`0..12`).
    Style3dProp(u8),
}

#[derive(Clone, Copy, Debug, Default)]
struct ActiveBossBurstSlot {
    active: bool,
    spawn_time_s: f32,
    lifetime_s: f32,
    origin: Vec3,
    yaw_rad: f32,
    roll_rad: f32,
    start_scale: f32,
    end_scale: f32,
    vertical_card: bool,
    tint_hdr: [f32; 3],
    source: Option<BossDecalTextureSource>,
}

#[derive(Clone, Copy, Debug)]
struct ActiveBoss3dPropSlot {
    active: bool,
    mesh_kind: Boss3dMeshKind,
    spawn_time_s: f32,
    lifetime_s: f32,
    origin: Vec3,
    velocity: Vec3,
    yaw_rad: f32,
    pitch_rad: f32,
    roll_rad: f32,
    spin_yaw_rad_s: f32,
    spin_roll_rad_s: f32,
    start_scale: Vec3,
    end_scale: Vec3,
    tint_rgb: [f32; 3],
    emissive_hdr: [f32; 3],
    max_alpha: f32,
}

impl Default for ActiveBoss3dPropSlot {
    fn default() -> Self {
        Self {
            active: false,
            mesh_kind: Boss3dMeshKind::CalligraphicSlashRibbon,
            spawn_time_s: 0.0,
            lifetime_s: 0.45,
            origin: Vec3::ZERO,
            velocity: Vec3::ZERO,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
            roll_rad: 0.0,
            spin_yaw_rad_s: 0.0,
            spin_roll_rad_s: 0.0,
            start_scale: Vec3::ONE,
            end_scale: Vec3::ONE,
            tint_rgb: [1.0, 1.0, 1.0],
            emissive_hdr: [0.35, 0.35, 0.35],
            max_alpha: 0.88,
        }
    }
}

/// Zero-alloc resource owning all pre-allocated GPU material handles & slot state for the
/// `Jiansheng` 64-Sword Bagua Lotus Mandala, `Dugu Jiujian` 9-Break, 10 Houdini 22 3D VFX meshes,
/// and 12-Style multi-beat Boss Choreography VFX pools.
#[derive(Resource)]
pub struct BossSignatureVfxPool {
    pub textures_bound: bool,
    pub boss_3d_meshes_checked: bool,
    pub using_baked_boss_3d_meshes: bool,
    pub mesh_3d_handles: [Handle<Mesh>; Boss3dMeshKind::COUNT],
    pub mandala_tier_mats: [Handle<StandardMaterial>; 3],
    pub bagua_altar_mat: Handle<StandardMaterial>,
    pub domain_ring_mat: Handle<StandardMaterial>,
    pub dugu_mats: [Handle<StandardMaterial>; DUGU_NINE_BREAK_POOL_CAP],
    pub domain_decal_mats: [Handle<StandardMaterial>; BOSS_DOMAIN_DECAL_POOL_CAP],
    pub burst_mats: [Handle<StandardMaterial>; BOSS_SIGNATURE_BURST_POOL_CAP],
    pub prop_3d_mats: [Handle<StandardMaterial>; BOSS_3D_PROP_POOL_CAP],
    dugu_slots: [ActiveBossBurstSlot; DUGU_NINE_BREAK_POOL_CAP],
    burst_slots: [ActiveBossBurstSlot; BOSS_SIGNATURE_BURST_POOL_CAP],
    prop_3d_slots: [ActiveBoss3dPropSlot; BOSS_3D_PROP_POOL_CAP],
    dugu_cursor: usize,
    burst_cursor: usize,
    prop_3d_cursor: usize,
    last_trigger_tick: u64,
    last_skill_id: u16,
    last_cancel_mult: u8,
    last_shatter_ticks: u8,
    last_choreo_transitions: u32,
    last_clash_sparks: u16,
    pub active_mandala_swords_rendered: u8,
    pub active_3d_props_rendered: u8,
    pub total_nine_break_flashes: u32,
    pub total_style_bursts_triggered: u32,
    pub total_3d_props_triggered: u32,
}

/// Snapshot of the highest-priority live boss encounter driving the signature VFX pools.
#[derive(Clone, Copy, Debug)]
struct LiveBossVfxFocus {
    style_id: BossMartialStyleId,
    pos: Vec3,
    yaw_rad: f32,
    target_pos: Vec3,
    phase: u8,
    windup_active: bool,
    windup_progress: f32,
    domain: BossPhaseDomainState,
}

/// Single `SystemParam` bundle injected into `vfx::tick_vfx_and_pools` (`0` `B0001` conflicts).
#[derive(SystemParam)]
pub struct BossSignatureVfxSyncParams<'w, 's> {
    pub pool: Option<ResMut<'w, BossSignatureVfxPool>>,
    pub battle_tex: Option<Res<'w, BattleShaderTextures>>,
    pub asset_server: Option<Res<'w, AssetServer>>,
    pub view: Option<Res<'w, PlayView>>,
    pub slot_q: Query<
        'w,
        's,
        (
            &'static BossSignatureVfxSlot,
            &'static mut Mesh3d,
            &'static mut Transform,
            &'static mut Visibility,
        ),
    >,
}

/// Builds a crisp sculpted Northern Song double-edged `Jian` blade mesh (blade taper, spine ridge,
/// flared bronze crossguard, hilt & pommel) shared across all 64 Mandala slots (`1` `Handle<Mesh>`).
#[must_use]
pub fn build_mandala_jian_blade_mesh() -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(28);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(28);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(28);
    let mut indices: Vec<u32> = Vec::with_capacity(72);

    // Double-edged diamond cross-section blade along +Y (hilt -0.22..0.0, guard 0.0..0.05, blade 0.05..1.05).
    let mut push_tri = |a: [f32; 3], b: [f32; 3], c: [f32; 3], va: f32, vb: f32, vc: f32| {
        let base = positions.len() as u32;
        let ab = Vec3::from_array(b) - Vec3::from_array(a);
        let ac = Vec3::from_array(c) - Vec3::from_array(a);
        let n = ab.cross(ac).normalize_or(Vec3::Z).to_array();
        positions.extend_from_slice(&[a, b, c]);
        normals.extend_from_slice(&[n, n, n]);
        uvs.extend_from_slice(&[[0.5, va], [0.0, vb], [1.0, vc]]);
        indices.extend_from_slice(&[base, base + 1, base + 2]);
    };

    // Blade facets (4 long tapered diamond planes from guard y=0.05 to tip y=1.08)
    let tip = [0.0, 1.08, 0.0];
    let left = [-0.042, 0.05, 0.0];
    let right = [0.042, 0.05, 0.0];
    let front = [0.0, 0.05, 0.018];
    let back = [0.0, 0.05, -0.018];
    push_tri(front, right, tip, 0.0, 0.0, 1.0);
    push_tri(right, back, tip, 0.0, 0.0, 1.0);
    push_tri(back, left, tip, 0.0, 0.0, 1.0);
    push_tri(left, front, tip, 0.0, 0.0, 1.0);

    // Flared Jian crossguard (`剑格`) diamond wings at y=0.02..0.06
    let g_l = [-0.12, 0.04, 0.0];
    let g_r = [0.12, 0.04, 0.0];
    let g_t = [0.0, 0.075, 0.024];
    let g_b = [0.0, 0.005, 0.024];
    let g_tb = [0.0, 0.075, -0.024];
    let g_bb = [0.0, 0.005, -0.024];
    push_tri(g_l, g_b, g_t, 0.0, 0.1, 0.1);
    push_tri(g_b, g_r, g_t, 0.0, 0.1, 0.1);
    push_tri(g_r, g_bb, g_tb, 0.0, 0.1, 0.1);
    push_tri(g_bb, g_l, g_tb, 0.0, 0.1, 0.1);

    // Tapered hilt & pommel spike (`-0.22..0.02`)
    let pommel = [0.0, -0.22, 0.0];
    let h_l = [-0.022, 0.02, 0.0];
    let h_r = [0.022, 0.02, 0.0];
    let h_f = [0.0, 0.02, 0.016];
    let h_b = [0.0, 0.02, -0.016];
    push_tri(h_f, pommel, h_r, 0.0, 0.0, 0.0);
    push_tri(h_r, pommel, h_b, 0.0, 0.0, 0.0);
    push_tri(h_b, pommel, h_l, 0.0, 0.0, 0.0);
    push_tri(h_l, pommel, h_f, 0.0, 0.0, 0.0);

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn configure_linear_boss_vfx_sampler(img: &mut Image) {
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        address_mode_w: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
}

/// Deterministic linear RGBA8 fallback for `jiansheng_bagua_mandala.png` (clean 4px zero-border).
#[must_use]
pub fn build_fallback_jiansheng_bagua_mandala_image() -> Image {
    const DIM: usize = 128;
    let mut data = vec![0u8; DIM * DIM * 4];
    for y in 4..(DIM - 4) {
        let ny = (y as f32 / (DIM - 1) as f32) * 2.0 - 1.0;
        for x in 4..(DIM - 4) {
            let nx = (x as f32 / (DIM - 1) as f32) * 2.0 - 1.0;
            let r = nx.hypot(ny);
            if r > 0.92 {
                continue;
            }
            let ang = ny.atan2(nx);
            let oct = (ang * 4.0).cos().abs().powf(0.35);
            let ring_outer = (-(r - 0.80 * (0.94 + 0.06 * oct)).abs() * 28.0).exp();
            let ring_mid = (-(r - 0.54).abs() * 34.0).exp();
            let ring_inner = (-(r - 0.24).abs() * 36.0).exp();
            let petals =
                ((ang * 8.0).cos() * 0.5 + 0.5).powf(2.0) * (-(r - 0.40).abs() * 14.0).exp();
            let notches =
                ((ang * 32.0).cos() * 0.5 + 0.5).powf(4.0) * (-(r - 0.70).abs() * 24.0).exp();
            let e = (ring_outer * 0.95
                + ring_mid * 0.78
                + ring_inner * 0.85
                + petals * 0.65
                + notches * 0.55)
                .clamp(0.0, 1.0);
            let i = (y * DIM + x) * 4;
            data[i] = ((e * 0.55 + ring_inner * 0.42).clamp(0.0, 1.0) * 255.0) as u8;
            data[i + 1] = ((e * 0.94).clamp(0.0, 1.0) * 255.0) as u8;
            data[i + 2] = ((e * 0.84).clamp(0.0, 1.0) * 255.0) as u8;
            data[i + 3] = (e * 255.0) as u8;
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: DIM as u32,
            height: DIM as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    );
    configure_linear_boss_vfx_sampler(&mut img);
    img
}

/// Deterministic linear RGBA8 fallback for `dugu_nine_break_slash.png` (clean 4px zero-border).
#[must_use]
pub fn build_fallback_dugu_nine_break_slash_image() -> Image {
    const DIM: usize = 128;
    let mut data = vec![0u8; DIM * DIM * 4];
    let cos_a = (-16.0_f32).to_radians().cos();
    let sin_a = (-16.0_f32).to_radians().sin();
    for y in 4..(DIM - 4) {
        let ny = (y as f32 / (DIM - 1) as f32) * 2.0 - 1.0;
        for x in 4..(DIM - 4) {
            let nx = (x as f32 / (DIM - 1) as f32) * 2.0 - 1.0;
            let r = nx.hypot(ny);
            if r > 0.92 {
                continue;
            }
            let rx = nx * cos_a - ny * sin_a;
            let ry = nx * sin_a + ny * cos_a;
            let main_slash = (-ry.abs() * 24.0).exp() * (1.0 - (rx.abs() / 0.90).powi(2)).max(0.0);
            let ang = ny.atan2(nx);
            let nine_rays =
                ((ang * 4.5).cos().abs().powf(8.0)) * (-(r - 0.36).abs() * 5.0).exp() * 0.52;
            let e = (main_slash + nine_rays).clamp(0.0, 1.0);
            let i = (y * DIM + x) * 4;
            data[i] = ((e * 0.78).clamp(0.0, 1.0) * 255.0) as u8;
            data[i + 1] = ((e * 0.90).clamp(0.0, 1.0) * 255.0) as u8;
            data[i + 2] = (e * 255.0) as u8;
            data[i + 3] = (e * 255.0) as u8;
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: DIM as u32,
            height: DIM as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    );
    configure_linear_boss_vfx_sampler(&mut img);
    img
}

/// Deterministic linear RGBA8 fallback for 2×2 `boss_domain_decals_atlas.png` (4px zero-border/tile).
#[must_use]
pub fn build_fallback_boss_domain_decals_atlas_image() -> Image {
    const DIM: usize = 128;
    const TILE: usize = DIM / 2;
    let mut data = vec![0u8; DIM * DIM * 4];
    for q in 0..4usize {
        let ox = (q & 1) * TILE;
        let oy = ((q >> 1) & 1) * TILE;
        for ly in 4..(TILE - 4) {
            let ny = (ly as f32 / (TILE - 1) as f32) * 2.0 - 1.0;
            for lx in 4..(TILE - 4) {
                let nx = (lx as f32 / (TILE - 1) as f32) * 2.0 - 1.0;
                let r = nx.hypot(ny);
                if r > 0.88 {
                    continue;
                }
                let ang = ny.atan2(nx);
                let (rgb, e) = match q {
                    // Q1: Guqin concentric acoustic waves
                    0 => {
                        let rings = ((r * 22.0).sin().abs().powf(5.0)) * (1.0 - r);
                        ([0.92, 0.82, 0.44], rings)
                    }
                    // Q2: Frost War-Fan 6-fold needles
                    1 => {
                        let spokes = ((ang * 6.0).cos().abs().powf(6.0)) * (1.0 - r * 0.85);
                        ([0.36, 0.90, 0.84], spokes)
                    }
                    // Q3: Storm Hammer lightning fissures
                    2 => {
                        let crack = ((ang * 5.0 + r * 6.0).sin().abs().powf(7.0)) * (1.0 - r * 0.8);
                        ([0.78, 0.84, 0.98], crack)
                    }
                    // Q4: Crimson Whip / Golden Dragon dual spiral
                    _ => {
                        let spiral =
                            ((ang * 2.0 - r * 14.0).cos() * 0.5 + 0.5).powf(4.0) * (1.0 - r * 0.75);
                        ([0.94, 0.52, 0.24], spiral)
                    }
                };
                let e = e.clamp(0.0, 1.0);
                let idx = ((oy + ly) * DIM + (ox + lx)) * 4;
                data[idx] = (rgb[0] * e * 255.0) as u8;
                data[idx + 1] = (rgb[1] * e * 255.0) as u8;
                data[idx + 2] = (rgb[2] * e * 255.0) as u8;
                data[idx + 3] = (e * 255.0) as u8;
            }
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: DIM as u32,
            height: DIM as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    );
    configure_linear_boss_vfx_sampler(&mut img);
    img
}

/// Deterministic linear RGBA8 fallback for Contract-A `calligraphy_ink_telegraph.png` (4px zero-border).
#[must_use]
pub fn build_fallback_calligraphy_ink_telegraph_image() -> Image {
    const DIM: usize = 128;
    let mut data = vec![0u8; DIM * DIM * 4];
    for y in 4..(DIM - 4) {
        let ny = (y as f32 / (DIM - 1) as f32) * 2.0 - 1.0;
        for x in 4..(DIM - 4) {
            let nx = (x as f32 / (DIM - 1) as f32) * 2.0 - 1.0;
            let r = nx.hypot(ny);
            if r > 0.90 {
                continue;
            }
            let ang = ny.atan2(nx);
            let arc = (1.0 - (ang.abs() / 2.15).powi(2)).max(0.0);
            let bristle = 0.55 + 0.45 * ((ang * 14.0 + r * 26.0).sin().abs());
            let stroke = (-(r - 0.72).abs() * 18.0).exp() * arc * bristle;
            let rim = (-(r - 0.77).abs() * 34.0).exp() * arc;
            let a = (stroke * 0.85 + rim * 0.55).clamp(0.0, 1.0);
            let idx = (y * DIM + x) * 4;
            data[idx] = ((stroke * 0.65 + rim * 0.35).clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 1] = ((rim * 0.82 + stroke * 0.42).clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 2] = ((stroke * 0.25).clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 3] = (a * 255.0) as u8;
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: DIM as u32,
            height: DIM as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    );
    configure_linear_boss_vfx_sampler(&mut img);
    img
}

/// Deterministic linear RGBA8 fallback for Contract-A `cracked_earth_fissure.png` (4px zero-border).
#[must_use]
pub fn build_fallback_cracked_earth_fissure_image() -> Image {
    const DIM: usize = 128;
    let mut data = vec![0u8; DIM * DIM * 4];
    for y in 4..(DIM - 4) {
        let ny = (y as f32 / (DIM - 1) as f32) * 2.0 - 1.0;
        for x in 4..(DIM - 4) {
            let nx = (x as f32 / (DIM - 1) as f32) * 2.0 - 1.0;
            let r = nx.hypot(ny);
            if r > 0.88 {
                continue;
            }
            let ang = ny.atan2(nx);
            let radial_cracks = (ang * 7.0 + r * 3.5).cos().abs().powf(18.0) * (1.0 - r * 0.85);
            let ring_crater = (-(r - 0.28).abs() * 28.0).exp();
            let seam = (radial_cracks + ring_crater * 0.85).clamp(0.0, 1.0);
            let idx = (y * DIM + x) * 4;
            data[idx] = ((seam * 0.92).clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 1] = ((seam * 0.52).clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 2] = ((ring_crater * 0.35).clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 3] = (seam * 255.0) as u8;
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: DIM as u32,
            height: DIM as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    );
    configure_linear_boss_vfx_sampler(&mut img);
    img
}

/// Pre-allocates all 94 zero-churn `NotShadowCaster` entities for the `Jiansheng` 64-Sword Bagua
/// Lotus Mandala, `Dugu Jiujian` 9-Break slash cards, 10 Contract-A Houdini 22 3D VFX prop slots,
/// and 12-Style Boss Domain/Burst pools.
pub fn init_boss_signature_vfx_pools(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    decal_quad: &Handle<Mesh>,
    ring_razor: &Handle<Mesh>,
) {
    let jian_fallback_mesh = meshes.add(build_mandala_jian_blade_mesh());
    // Distinct clean-clone fallback meshes per Contract-A 3D slot; automatically upgraded in-place
    // on first live sync frame to `rust/assets/vfx/boss_3d/*.glb` (`Mesh0/Primitive0`)!
    let mesh_3d_handles: [Handle<Mesh>; Boss3dMeshKind::COUNT] = std::array::from_fn(|i| match i {
        0 => jian_fallback_mesh.clone(),
        1 | 5 | 6 | 8 => decal_quad.clone(),
        _ => jian_fallback_mesh.clone(),
    });
    let ring_specs = jiansheng_mandala_ring_specs();

    // Wave-23 anti-slop metallic forged Song steel PBR materials for the 64 Sculpted Song Jian
    // swords: white base lets `sculpted_song_jian.glb`'s `COLOR_0` steel/bronze/cinnabar shine
    // with restrained edge qi emissive (NEVER blinding uniform white hair-needles!).
    let tier_cfgs: [([f32; 3], [f32; 3]); 3] = [
        ([0.96, 0.98, 0.98], [0.22, 0.44, 0.40]),
        ([0.94, 0.97, 1.00], [0.18, 0.36, 0.48]),
        ([1.00, 0.96, 0.88], [0.46, 0.36, 0.16]),
    ];
    let mandala_tier_mats = std::array::from_fn(|t| {
        let (base, em) = tier_cfgs[t];
        materials.add(StandardMaterial {
            base_color: Color::srgb(base[0], base[1], base[2]),
            emissive: LinearRgba::new(em[0], em[1], em[2], 1.0),
            metallic: 0.84,
            perceptual_roughness: 0.26,
            ..default()
        })
    });

    // 1. Pre-allocate 64 floating Jian blades (`16` Inner + `20` Middle + `28` Outer = `64`)
    let mut flat_idx = 0u8;
    for (tier_u, spec) in ring_specs.iter().enumerate() {
        for local_i in 0..spec.sword_count {
            commands.spawn((
                BossSignatureVfxSlot::MandalaSword {
                    index: flat_idx,
                    tier: tier_u as u8,
                    tier_index: local_i,
                },
                Mesh3d(mesh_3d_handles[Boss3dMeshKind::SculptedSongJian.index()].clone()),
                MeshMaterial3d(mandala_tier_mats[tier_u].clone()),
                NotShadowCaster,
                Transform::from_xyz(0.0, -200.0, 0.0),
                Visibility::Hidden,
            ));
            flat_idx = flat_idx.saturating_add(1);
        }
    }
    debug_assert_eq!(flat_idx as usize, MANDALA_SWORD_POOL_CAP);

    // 2. Pooled Octagonal Bagua Altar Decal (1 entity — restrained AlphaMode::Blend, zero floor washout!)
    let bagua_altar_mat = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(0.72, 1.05, 0.94, 0.44),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        double_sided: true,
        cull_mode: None,
        depth_bias: 3.0,
        ..default()
    });
    commands.spawn((
        BossSignatureVfxSlot::JianshengBaguaAltar,
        Mesh3d(decal_quad.clone()),
        MeshMaterial3d(bagua_altar_mat.clone()),
        NotShadowCaster,
        Transform::from_xyz(0.0, -200.0, 0.0),
        Visibility::Hidden,
    ));

    // 3. Pooled `凝时剑域` Obsidian-Cyan Sword Domain Horizon Whisper (1 entity — restrained Blend)
    let domain_ring_mat = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(0.18, 0.92, 1.08, 0.34),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        double_sided: true,
        cull_mode: None,
        depth_bias: 2.5,
        ..default()
    });
    commands.spawn((
        BossSignatureVfxSlot::JianshengDomainRing,
        Mesh3d(ring_razor.clone()),
        MeshMaterial3d(domain_ring_mat.clone()),
        NotShadowCaster,
        Transform::from_xyz(0.0, -200.0, 0.0),
        Visibility::Hidden,
    ));

    // 4. Pooled `Dugu Jiujian` 9-Break Counter & `ClashBind` Slash Cards (`4` entities)
    let dugu_mats = std::array::from_fn(|i| {
        let mat = materials.add(StandardMaterial {
            base_color: Color::linear_rgba(1.25, 1.42, 1.58, 0.72),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            double_sided: true,
            cull_mode: None,
            depth_bias: 3.2,
            ..default()
        });
        commands.spawn((
            BossSignatureVfxSlot::DuguNineBreak(i as u8),
            Mesh3d(decal_quad.clone()),
            MeshMaterial3d(mat.clone()),
            NotShadowCaster,
            Transform::from_xyz(0.0, -200.0, 0.0),
            Visibility::Hidden,
        ));
        mat
    });

    // 5. Pooled 12-Style Boss Ground Domain & Copernicus Ink/Fissure Decals (`4` entities, Blend!)
    let domain_decal_mats = std::array::from_fn(|i| {
        let mat = materials.add(StandardMaterial {
            base_color: Color::linear_rgba(0.95, 0.86, 0.58, 0.46),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            double_sided: true,
            cull_mode: None,
            depth_bias: 2.8,
            ..default()
        });
        commands.spawn((
            BossSignatureVfxSlot::BossDomainDecal(i as u8),
            Mesh3d(decal_quad.clone()),
            MeshMaterial3d(mat.clone()),
            NotShadowCaster,
            Transform::from_xyz(0.0, -200.0, 0.0),
            Visibility::Hidden,
        ));
        mat
    });

    // 6. Pooled 12-Style Boss Signature Burst Cards (`8` entities)
    let burst_mats = std::array::from_fn(|i| {
        let mat = materials.add(StandardMaterial {
            base_color: Color::linear_rgba(1.15, 0.98, 0.65, 0.56),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            double_sided: true,
            cull_mode: None,
            depth_bias: 3.0,
            ..default()
        });
        commands.spawn((
            BossSignatureVfxSlot::BossSignatureBurst(i as u8),
            Mesh3d(decal_quad.clone()),
            MeshMaterial3d(mat.clone()),
            NotShadowCaster,
            Transform::from_xyz(0.0, -200.0, 0.0),
            Visibility::Hidden,
        ));
        mat
    });

    // 7. Wave-23 (`W23-5`): Pooled Bespoke 3D Houdini 22 Boss Martial VFX Props (`12` entities)
    let prop_3d_mats = std::array::from_fn(|i| {
        let mat = materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 1.0, 1.0, 0.88),
            emissive: LinearRgba::new(0.45, 0.38, 0.24, 1.0),
            metallic: 0.0,
            perceptual_roughness: 0.38,
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        commands.spawn((
            BossSignatureVfxSlot::Style3dProp(i as u8),
            Mesh3d(mesh_3d_handles[Boss3dMeshKind::CalligraphicSlashRibbon.index()].clone()),
            MeshMaterial3d(mat.clone()),
            NotShadowCaster,
            Transform::from_xyz(0.0, -200.0, 0.0),
            Visibility::Hidden,
        ));
        mat
    });

    commands.insert_resource(BossSignatureVfxPool {
        textures_bound: false,
        boss_3d_meshes_checked: false,
        using_baked_boss_3d_meshes: false,
        mesh_3d_handles,
        mandala_tier_mats,
        bagua_altar_mat,
        domain_ring_mat,
        dugu_mats,
        domain_decal_mats,
        burst_mats,
        prop_3d_mats,
        dugu_slots: [ActiveBossBurstSlot::default(); DUGU_NINE_BREAK_POOL_CAP],
        burst_slots: [ActiveBossBurstSlot::default(); BOSS_SIGNATURE_BURST_POOL_CAP],
        prop_3d_slots: [ActiveBoss3dPropSlot::default(); BOSS_3D_PROP_POOL_CAP],
        dugu_cursor: 0,
        burst_cursor: 0,
        prop_3d_cursor: 0,
        last_trigger_tick: u64::MAX,
        last_skill_id: u16::MAX,
        last_cancel_mult: 1,
        last_shatter_ticks: 0,
        last_choreo_transitions: 0,
        last_clash_sparks: 0,
        active_mandala_swords_rendered: 0,
        active_3d_props_rendered: 0,
        total_nine_break_flashes: 0,
        total_style_bursts_triggered: 0,
        total_3d_props_triggered: 0,
    });
}

/// Minimum horizontal clearance (`m`) keeping boss 3D VFX (slash ribbons, ice lances,
/// whip coils, fissure ridges, spear helixes) cleanly outside boss & hero actor capsules (`W25-2`/`P2-8`).
pub const BOSS_VFX_ACTOR_CLEARANCE_M: f32 = 1.22;
/// Maximum translucent alpha for non-solid boss 3D VFX meshes (`CalligraphicSlashRibbon`,
/// `SpearVortexHelix`, `MoltenFissureRidge`, `WhipDragonCoil`, `FrostCrystalLance`) so silhouettes
/// stay crisp and never produce opaque cream slabs or cardboard cones (`W25-P2`, `P2-8`).
pub const BOSS_VFX_MAX_TRANSLUCENT_ALPHA: f32 = 0.34;
/// Minimum horizontal radial clearance (`m`) keeping all 64 of Jiansheng's `MandalaSword`s
/// outside his own head/shoulders/torso cylinder (`W25-2`).
pub const MANDALA_BOSS_TORSO_CLEARANCE_M: f32 = 1.05;
/// Minimum horizontal radial clearance (`m`) keeping incoming volley swords clear of Hero's body.
pub const MANDALA_TARGET_CLEARANCE_M: f32 = 0.95;

/// Pushes a 3D boss VFX anchor horizontally outside both `boss_pos` and `target_pos` actor
/// capsules (`r >= min_clearance_m`), preventing slash ribbons, frost lances, and whip coils
/// from slicing through actor chests, faces, or legs (`W25-2`).
#[must_use]
pub fn push_vfx_clear_of_actor_capsules(
    mut pos: Vec3,
    boss_pos: Vec3,
    target_pos: Vec3,
    min_clearance_m: f32,
) -> Vec3 {
    let min_r = min_clearance_m.max(0.5);
    let forward_fallback =
        Vec2::new(target_pos.x - boss_pos.x, target_pos.z - boss_pos.z).normalize_or(Vec2::Y);
    for (i, center) in [boss_pos, target_pos].iter().enumerate() {
        let delta = Vec2::new(pos.x - center.x, pos.z - center.z);
        let dist = delta.length();
        if dist < min_r {
            let dir = if dist > 1e-4 {
                delta / dist
            } else if i == 0 {
                forward_fallback
            } else {
                Vec2::new(-forward_fallback.y, forward_fallback.x)
            };
            let pushed = Vec2::new(center.x, center.z) + dir * (min_r + 0.04);
            pos.x = pushed.x;
            pos.z = pushed.y;
        }
    }
    let db = Vec2::new(pos.x - boss_pos.x, pos.z - boss_pos.z);
    if db.length() < min_r {
        let side = Vec2::new(-forward_fallback.y, forward_fallback.x);
        let dir = if db.dot(side) >= 0.0 { side } else { -side };
        let pushed = Vec2::new(boss_pos.x, boss_pos.z) + dir * (min_r + 0.05);
        pos.x = pushed.x;
        pos.z = pushed.y;
    }
    pos
}

/// Pure deterministic world-space pose solver for one of `Jiansheng`'s 64 floating Jian blades.
/// Strictly enforces:
/// - 3 concentric counter-rotating `296°` horseshoe-wheel rings (`16 + 20 + 28 = 64`)
/// - Height floor `world_pos.y >= boss_pos.y + 1.24 m` (`JIANSHENG_MIN_BLADE_Y_MM`)
/// - Strict radial boss torso/head (`>= 1.05 m`) & target (`>= 0.95 m`) clearance (`W25-2`)
/// - Camera clearance `>= 2.80 m` (`JIANSHENG_CAMERA_CLEARANCE_MM`) to guarantee zero lens clipping.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn compute_mandala_sword_pose(
    flat_index: u8,
    tier: u8,
    tier_index: u8,
    boss_pos: Vec3,
    boss_yaw_rad: f32,
    target_pos: Vec3,
    cam_pos: Option<Vec3>,
    domain: BossPhaseDomainState,
    sim_time: f32,
) -> Option<(Vec3, Quat, Vec3)> {
    let stage = domain.mandala_stage;
    if stage == MandalaStage::Inactive || domain.mandala_active_swords == 0 {
        return None;
    }
    let specs = jiansheng_mandala_ring_specs();
    let spec = *specs.get(usize::from(tier))?;

    // Determine whether this blade index is active in the current MandalaStage.
    match stage {
        MandalaStage::Inactive => return None,
        MandalaStage::AmbientFloating => {
            // Phase 1 (`一境 · 情意七剑`): 8 evenly spaced Inner blades flanking the grandmaster.
            if tier != 0 || !tier_index.is_multiple_of(2) {
                return None;
            }
        }
        MandalaStage::ShatterFocus => {
            // Phase 2 (`二境 · 破剑试锋`): all 16 Inner blades flared wide.
            if tier != 0 {
                return None;
            }
        }
        MandalaStage::AwakeningLotusRise
        | MandalaStage::SpiralConvergencePoJian
        | MandalaStage::SovereignSunburstMandala => {
            if flat_index >= domain.mandala_active_swords {
                return None;
            }
        }
    }

    let count = f32::from(spec.sword_count.max(1));
    let frac = if spec.sword_count <= 1 {
        0.5
    } else {
        f32::from(tier_index) / (count - 1.0)
    };

    // Counter-rotating angular oscillation (`+1` Inner/Outer, `-1` Middle).
    let spin_rate = match stage {
        MandalaStage::AmbientFloating => 0.16,
        MandalaStage::ShatterFocus => 0.34,
        MandalaStage::AwakeningLotusRise => 0.48,
        MandalaStage::SpiralConvergencePoJian => 0.92,
        MandalaStage::SovereignSunburstMandala => 0.62,
        MandalaStage::Inactive => 0.0,
    };
    let spin_wave = (sim_time * spin_rate * f32::from(spec.spin_dir)).sin() * 0.24;
    let theta = MANDALA_ARC_START_RAD + frac * MANDALA_ARC_SPAN_RAD + spin_wave;

    let rx = spec.radius_x_mm as f32 * 0.001;
    let ry = spec.radius_y_mm as f32 * 0.001;
    let z_back = -(0.52 + spec.z_depth_mm as f32 * 0.001);

    let stage_expand = match stage {
        MandalaStage::AmbientFloating => 0.88,
        MandalaStage::ShatterFocus => 1.04,
        MandalaStage::AwakeningLotusRise => {
            let rise_u = (f32::from(domain.mandala_phase_ticks) / 36.0).clamp(0.0, 1.0);
            0.78 + 0.28 * rise_u
        }
        MandalaStage::SpiralConvergencePoJian => 0.94,
        MandalaStage::SovereignSunburstMandala => 1.12,
        MandalaStage::Inactive => 0.0,
    };

    // Horseshoe wheel sits directly behind `Jiansheng`'s shoulders facing the duelist.
    let hub_y = match stage {
        MandalaStage::AmbientFloating => 1.92,
        MandalaStage::ShatterFocus => 2.08,
        MandalaStage::AwakeningLotusRise => {
            let rise_u = (f32::from(domain.mandala_phase_ticks) / 36.0).clamp(0.0, 1.0);
            1.68 + 0.56 * rise_u
        }
        MandalaStage::SpiralConvergencePoJian => 2.22,
        MandalaStage::SovereignSunburstMandala => 2.34,
        MandalaStage::Inactive => 1.90,
    };

    let bob =
        (sim_time * (2.2 + f32::from(tier) * 0.45) + f32::from(flat_index) * 0.47).sin() * 0.07;
    let local_x = theta.cos() * rx * stage_expand;
    let local_y = (hub_y + theta.sin() * ry * stage_expand + bob).max(MANDALA_MIN_BLADE_Y_M);
    let local_z = z_back * stage_expand;

    let basis = Quat::from_rotation_y(boss_yaw_rad);
    let mut world_pos = boss_pos + basis * Vec3::new(local_x, local_y, local_z);

    // Wave-23 (`W23-5`): Drive sequential Phase-3 64-sword launch volleys directly from
    // `domain.choreo.volley_wave_index` (`1..=4`) during live `JianshengSixtyFourVolley` strikes!
    // Keeps poised halo blades strictly behind `Jiansheng` when idle/winding up (`wave == 0` or
    // non-strike), then surges Inner 16 -> Middle 20 -> Outer 28 -> All-64 Spiral Convergence!
    let volley_wave = domain.choreo.volley_wave_index;
    let volley_active =
        volley_wave >= 1 && matches!(domain.choreo.beat, BossChoreoBeat::ActiveStrikeBeat { .. });
    let mut volley_surge = 0.0_f32;
    if volley_active {
        let beat_u = (f32::from(domain.choreo.beat_progress_bps()) / 10_000.0).clamp(0.0, 1.0);
        let tier_launched = match volley_wave {
            1 => tier == 0,
            2 => tier <= 1,
            3 => true,
            _ => true,
        };
        if tier_launched {
            let phase_delay = (f32::from(tier_index) / count) * 0.28;
            let u = ((beat_u - phase_delay) / (1.0 - phase_delay)).clamp(0.0, 1.0);
            let arc_u = (u * PI).sin();
            volley_surge = if volley_wave >= 4 {
                // Wave 4: radial spiral convergence orbiting directly toward `target_pos`
                0.78 * arc_u
            } else {
                0.62 * arc_u
            };
            let target_aim = target_pos + Vec3::Y * (1.35 + f32::from(tier) * 0.26);
            let spiral_ang = theta + u * 1.45 * f32::from(spec.spin_dir);
            let lateral = basis * Vec3::new(spiral_ang.cos() * 0.42 * arc_u, arc_u * 0.36, 0.0);
            world_pos = world_pos.lerp(target_aim, volley_surge) + lateral;
        }
    }

    // Strict hard height floor (`>= boss_pos.y + 1.24 m`)
    world_pos.y = world_pos.y.max(boss_pos.y + MANDALA_MIN_BLADE_Y_M);

    // Wave-25 (`W25-2`): Strict radial torso/head clearance on ALL 64 Mandala swords so neither
    // halo orbits NOR Phase-3 launched volleys can pierce Jiansheng's own head/shoulders/torso
    // or Hero's body capsule!
    if world_pos.y < boss_pos.y + 2.45 {
        let delta_b = Vec2::new(world_pos.x - boss_pos.x, world_pos.z - boss_pos.z);
        let dist_b = delta_b.length();
        if dist_b < MANDALA_BOSS_TORSO_CLEARANCE_M {
            let fallback = basis * Vec3::new(theta.cos(), 0.0, -0.85);
            let dir = if dist_b > 1e-4 {
                delta_b / dist_b
            } else {
                Vec2::new(fallback.x, fallback.z).normalize_or(Vec2::X)
            };
            world_pos.x = boss_pos.x + dir.x * (MANDALA_BOSS_TORSO_CLEARANCE_M + 0.04);
            world_pos.z = boss_pos.z + dir.y * (MANDALA_BOSS_TORSO_CLEARANCE_M + 0.04);
        }
    }
    if volley_active && world_pos.y < target_pos.y + 2.25 {
        let delta_t = Vec2::new(world_pos.x - target_pos.x, world_pos.z - target_pos.z);
        let dist_t = delta_t.length();
        if dist_t < MANDALA_TARGET_CLEARANCE_M {
            let dir = if dist_t > 1e-4 {
                delta_t / dist_t
            } else {
                Vec2::new(theta.cos(), theta.sin()).normalize_or(Vec2::X)
            };
            world_pos.x = target_pos.x + dir.x * (MANDALA_TARGET_CLEARANCE_M + 0.04);
            world_pos.z = target_pos.z + dir.y * (MANDALA_TARGET_CLEARANCE_M + 0.04);
        }
    }

    // Strict camera clearance guard (`>= 2.80 m`) preventing near-lens blade occlusion.
    if let Some(eye) = cam_pos {
        let to_blade = world_pos - eye;
        let dist = to_blade.length();
        if dist < MANDALA_CAMERA_CLEARANCE_M {
            let push_dir = if dist > 1e-4 {
                to_blade / dist
            } else {
                (boss_pos - eye).normalize_or(Vec3::Z)
            };
            world_pos = eye + push_dir * (MANDALA_CAMERA_CLEARANCE_M + 0.06);
            world_pos.y = world_pos.y.max(boss_pos.y + MANDALA_MIN_BLADE_Y_M);
            if world_pos.y < boss_pos.y + 2.45 {
                let db = Vec2::new(world_pos.x - boss_pos.x, world_pos.z - boss_pos.z);
                if db.length() < MANDALA_BOSS_TORSO_CLEARANCE_M {
                    let dir =
                        db.normalize_or(Vec2::new(theta.cos(), theta.sin()).normalize_or(Vec2::X));
                    world_pos.x = boss_pos.x + dir.x * (MANDALA_BOSS_TORSO_CLEARANCE_M + 0.04);
                    world_pos.z = boss_pos.z + dir.y * (MANDALA_BOSS_TORSO_CLEARANCE_M + 0.04);
                }
            }
            if world_pos.distance(eye) < MANDALA_CAMERA_CLEARANCE_M - 1e-3 {
                return None;
            }
        }
    }

    world_pos.y = world_pos.y.max(boss_pos.y + MANDALA_MIN_BLADE_Y_M);

    // Blade orientation:
    // - Launched volley / `SpiralConvergencePoJian`: tips lock razor-sharp onto `target_pos`
    // - `SovereignSunburstMandala`: blades fan outward like a solar lotus halo
    // - Earlier phases: poised vertical-radial crest blades framing `Jiansheng`
    let aim_dir = if volley_surge > 0.08 {
        ((target_pos + Vec3::Y * 1.18) - world_pos).normalize_or(basis * Vec3::Z)
    } else {
        match stage {
            MandalaStage::SpiralConvergencePoJian => {
                ((target_pos + Vec3::Y * 1.15) - world_pos).normalize_or(basis * Vec3::Z)
            }
            MandalaStage::SovereignSunburstMandala => (basis
                * Vec3::new(theta.cos(), theta.sin() * 0.72 + 0.18, 0.24))
            .normalize_or(Vec3::Y),
            _ => (basis * Vec3::new(theta.cos() * 0.35, 0.92, 0.18)).normalize_or(Vec3::Y),
        }
    };
    let rot = Quat::from_rotation_arc(Vec3::Y, aim_dir);
    let base_scale = (f32::from(spec.scale_bps) / 10_000.0).clamp(0.84, 1.18);
    let scale = Vec3::new(base_scale, base_scale * 1.08, base_scale);
    Some((world_pos, rot, scale))
}

/// Resolves the highest-priority active boss encounter (Legend Boss > Mountain Trial > Outer Boss)
/// strictly read-only from `SimWorld`.
fn resolve_live_boss_vfx_focus(sim: &SimWorld) -> Option<LiveBossVfxFocus> {
    // Wave-25 (`W25-2`): Never emit boss combat VFX, ribbons, crystals, or whips during portraits!
    if super::is_boss_portrait_active(sim) {
        return None;
    }
    let hero_pos = Vec3::new(
        m(sim.player.x_mm),
        m(sim.player.elevation_mm),
        m(sim.player.z_mm),
    );
    if let Some(b) = sim.wuxia_gauntlet.active_boss()
        && b.hp > 0
        && b.attack_cd_ticks < crate::showcase::BOSS_PORTRAIT_POSE_CD_THRESHOLD
    {
        // `wuxia_boss_gauntlet.rs:535-536` defines forward as `(sin_bps(yaw_u16), cos_bps(yaw_u16))`
        // (`0 = +Z`, `16384 = +X`), matching `Quat::from_rotation_y(+yaw_rad) * Vec3::Z`!
        let yaw_rad = (f32::from(b.yaw_u16) / 65_536.0) * TAU;
        let windup_progress = if b.active_windup_ticks > 0 {
            1.0 - (f32::from(b.active_windup_ticks) / f32::from(b.active_windup_total.max(1)))
                .clamp(0.0, 1.0)
        } else {
            0.0
        };
        return Some(LiveBossVfxFocus {
            style_id: b.kind.martial_style(),
            pos: Vec3::new(m(b.x_mm), m(b.elevation_mm), m(b.z_mm)),
            yaw_rad,
            target_pos: hero_pos,
            phase: b.phase,
            windup_active: b.active_windup_ticks > 0,
            windup_progress,
            domain: b.domain_state(),
        });
    }
    if let Some(tb) = sim.mountain_trials.bosses.iter().find(|b| {
        b.sparring_active
            && b.hp > 0
            && b.attack_cd_ticks < crate::showcase::BOSS_PORTRAIT_POSE_CD_THRESHOLD
    }) {
        // `mountain_trials.rs:449,511-512` uses `atan2_u16(dz, dx)` with forward `(cos, 0, sin)`
        // (`0 = +X`, `16384 = +Z`), so `FRAC_PI_2 - theta` aligns `Quat::from_rotation_y(yaw_rad) * Vec3::Z`!
        let yaw_rad = FRAC_PI_2 - (f32::from(tb.yaw_u16) / 65_536.0) * TAU;
        return Some(LiveBossVfxFocus {
            style_id: tb.domain.style_id,
            pos: Vec3::new(m(tb.x_mm), m(tb.elevation_mm), m(tb.z_mm)),
            yaw_rad,
            target_pos: hero_pos,
            phase: tb.phase,
            windup_active: tb.attack_cd_ticks <= 14,
            windup_progress: if tb.attack_cd_ticks <= 14 {
                1.0 - (f32::from(tb.attack_cd_ticks) / 14.0)
            } else {
                0.0
            },
            domain: tb.domain,
        });
    }
    if let Some(active_idx) = sim.outer_bosses_crypts.active_boss_idx
        && let Some(ob) = sim.outer_bosses_crypts.bosses.get(usize::from(active_idx))
        && ob.engaged
        && !ob.defeated
        && ob.hp > 0
    {
        let style_id = BossMartialStyleId::for_outer_boss_region(ob.region);
        let bpos = Vec3::new(m(ob.x_mm), m(ob.elev_mm), m(ob.z_mm));
        let to_hero = hero_pos - bpos;
        // Matches `actors.rs` (`to_hero.x.atan2(to_hero.z)` -> `Quat::from_rotation_y(yaw_rad) * Vec3::Z == to_hero.normalize()`).
        let yaw_rad = to_hero.x.atan2(to_hero.z);
        return Some(LiveBossVfxFocus {
            style_id,
            pos: bpos,
            yaw_rad,
            target_pos: hero_pos,
            phase: ob.phase,
            windup_active: ob.windup_ticks > 0,
            windup_progress: if ob.windup_ticks > 0 {
                1.0 - (f32::from(ob.windup_ticks) / f32::from(ob.windup_total.max(1)))
                    .clamp(0.0, 1.0)
            } else {
                0.0
            },
            domain: ob.domain,
        });
    }
    None
}

fn texture_and_uv_for_source(
    btex: &BattleShaderTextures,
    source: BossDecalTextureSource,
) -> (Handle<Image>, Affine2) {
    match source {
        BossDecalTextureSource::BaguaMandala => {
            (btex.boss_jiansheng_bagua_mandala.clone(), Affine2::IDENTITY)
        }
        BossDecalTextureSource::NineBreakSlash => {
            (btex.boss_dugu_nine_break_slash.clone(), Affine2::IDENTITY)
        }
        BossDecalTextureSource::AtlasQuad(quad) => {
            (btex.boss_domain_decals_atlas.clone(), quad.uv_transform())
        }
        BossDecalTextureSource::CalligraphyInkTelegraph => (
            btex.boss_calligraphy_ink_telegraph.clone(),
            Affine2::IDENTITY,
        ),
        BossDecalTextureSource::CrackedEarthFissure => {
            (btex.boss_cracked_earth_fissure.clone(), Affine2::IDENTITY)
        }
    }
}

/// Maps any Contract-C `BossTelegraphShape` onto its authoritative Copernicus 2.0 ground decal map.
#[inline]
#[must_use]
pub fn ground_map_for_telegraph_shape(shape: BossTelegraphShape) -> BossDecalTextureSource {
    match shape {
        BossTelegraphShape::EarthFissureLine | BossTelegraphShape::VajraDomeWave => {
            BossDecalTextureSource::CrackedEarthFissure
        }
        BossTelegraphShape::MandalaVolleyRing => BossDecalTextureSource::BaguaMandala,
        _ => BossDecalTextureSource::CalligraphyInkTelegraph,
    }
}

/// Selects the exact Contract-A Houdini 22 3D VFX mesh & choreography motion for a `BossSkillMoveId`.
#[must_use]
pub fn mesh_kind_for_boss_move(move_id: BossSkillMoveId) -> Boss3dMeshKind {
    match move_id {
        BossSkillMoveId::DuguFeintPoJian => Boss3dMeshKind::CalligraphicSlashRibbon,
        BossSkillMoveId::DuguZongJueChain => Boss3dMeshKind::SculptedSongJian,
        BossSkillMoveId::JianshengQingyiCadence => Boss3dMeshKind::CalligraphicSlashRibbon,
        BossSkillMoveId::JianshengSixtyFourVolley => Boss3dMeshKind::SculptedSongJian,
        BossSkillMoveId::BawangDelayedCleave | BossSkillMoveId::BawangMoltenFissure => {
            Boss3dMeshKind::MoltenFissureRidge
        }
        BossSkillMoveId::BainiaoFiveThrustFlurry | BossSkillMoveId::BainiaoSpiralDrill => {
            Boss3dMeshKind::SpearVortexHelix
        }
        BossSkillMoveId::HanshuangGalePush | BossSkillMoveId::HanshuangIceLanceFan => {
            Boss3dMeshKind::FrostCrystalLance
        }
        BossSkillMoveId::YingmeiInkBlinkFlank | BossSkillMoveId::YingmeiTwinCrossCut => {
            Boss3dMeshKind::TwinDaggerInkCross
        }
        BossSkillMoveId::XiangmoPoleVaultSlam | BossSkillMoveId::XiangmoVajraBellDome => {
            Boss3dMeshKind::VajraBronzeBellLattice
        }
        BossSkillMoveId::LeitingLeapQuake => Boss3dMeshKind::MoltenFissureRidge,
        BossSkillMoveId::LeitingConcentricShock => Boss3dMeshKind::VajraBronzeBellLattice,
        BossSkillMoveId::XianglongDragonSpiral | BossSkillMoveId::XianglongTaijiRepulse => {
            Boss3dMeshKind::PalmDragonSpiral
        }
        BossSkillMoveId::LuoriBackflipVolley => Boss3dMeshKind::PalmDragonSpiral,
        BossSkillMoveId::LuoriCloudPiercerShot => Boss3dMeshKind::SpearVortexHelix,
        BossSkillMoveId::ChilianSnarePullCrack | BossSkillMoveId::ChilianCoiledLashArc => {
            Boss3dMeshKind::WhipDragonCoil
        }
        BossSkillMoveId::TianmoThreeChordWall | BossSkillMoveId::TianmoSoulShatterTide => {
            Boss3dMeshKind::GuqinSonicCrescent
        }
    }
}

fn push_3d_prop(pool: &mut BossSignatureVfxPool, slot_cfg: ActiveBoss3dPropSlot) {
    let idx = pool.prop_3d_cursor % BOSS_3D_PROP_POOL_CAP;
    pool.prop_3d_cursor = pool.prop_3d_cursor.wrapping_add(1);
    pool.prop_3d_slots[idx] = slot_cfg;
    pool.total_3d_props_triggered = pool.total_3d_props_triggered.saturating_add(1);
}

/// Emits style-authentic sculpted Houdini 22 3D martial VFX geometry for the active `BossSkillMoveId`
/// and `BossChoreoBeat` (`ActiveStrikeBeat`, `WindupPose`, `PhaseShiftStance`, `ClashBind`).
fn emit_choreo_3d_props_for_focus(
    pool: &mut BossSignatureVfxPool,
    f: LiveBossVfxFocus,
    desc: BossStyleVfxDescriptor,
    sim_time: f32,
) {
    let choreo = f.domain.choreo;
    let mv = choreo.active_move;
    let mesh_kind = if matches!(choreo.beat, BossChoreoBeat::PhaseShiftStance) {
        desc.secondary_3d_mesh
    } else {
        mesh_kind_for_boss_move(mv)
    };
    let fwd = (Quat::from_rotation_y(f.yaw_rad) * Vec3::Z).normalize_or(Vec3::Z);
    let right = Vec3::Y.cross(fwd).normalize_or(Vec3::X);
    let strike_idx = match choreo.beat {
        BossChoreoBeat::ActiveStrikeBeat { idx, .. } => idx,
        _ => choreo.current_strike_idx,
    };
    let sign = if strike_idx.is_multiple_of(2) {
        1.0_f32
    } else {
        -1.0_f32
    };
    let em = calibrate_vfx_hdr_rgb(
        [
            desc.palette.core_hdr[0] * 0.34,
            desc.palette.core_hdr[1] * 0.34,
            desc.palette.core_hdr[2] * 0.34,
        ],
        1.32,
    );
    let tint = [
        (0.55 + desc.palette.mid_hue[0] * 0.45).clamp(0.25, 1.0),
        (0.55 + desc.palette.mid_hue[1] * 0.45).clamp(0.25, 1.0),
        (0.55 + desc.palette.mid_hue[2] * 0.45).clamp(0.25, 1.0),
    ];

    match mesh_kind {
        Boss3dMeshKind::CalligraphicSlashRibbon => {
            // Wave-25 (`W25-2`/`P2-8`): Push slash ribbon radially past BOTH actor capsules
            // (`r >= 1.22 m`) and cap alpha `<= 0.30` with sleeker scale so calligraphic ink-jade
            // arcs NEVER look like solid white bananas or cardboard cutouts!
            let (rib_tint, rib_em, rib_alpha) = if f.style_id == BossMartialStyleId::DuguJiujian {
                ([0.78, 0.90, 0.88], [0.50, 0.64, 0.60], 0.30)
            } else {
                (tint, [em[0] * 0.64, em[1] * 0.64, em[2] * 0.64], 0.30)
            };
            let origin = push_vfx_clear_of_actor_capsules(
                f.pos + fwd * 1.32 + Vec3::Y * (1.20 + sign * 0.14),
                f.pos,
                f.target_pos,
                BOSS_VFX_ACTOR_CLEARANCE_M,
            );
            push_3d_prop(
                pool,
                ActiveBoss3dPropSlot {
                    active: true,
                    mesh_kind,
                    spawn_time_s: sim_time,
                    lifetime_s: 0.42,
                    origin,
                    velocity: fwd * 2.0,
                    yaw_rad: f.yaw_rad - sign * 0.45,
                    pitch_rad: sign * 0.22,
                    roll_rad: sign * 0.30,
                    spin_yaw_rad_s: sign * 4.0,
                    spin_roll_rad_s: 0.0,
                    start_scale: Vec3::splat(0.56),
                    end_scale: Vec3::splat(0.96),
                    tint_rgb: rib_tint,
                    emissive_hdr: rib_em,
                    max_alpha: rib_alpha,
                },
            );
        }
        Boss3dMeshKind::SculptedSongJian => {
            // Twin flanking phantom forged Jian blades darting cleanly on Dugu/Jiansheng chains!
            for s in [-1.0_f32, 1.0_f32] {
                push_3d_prop(
                    pool,
                    ActiveBoss3dPropSlot {
                        active: true,
                        mesh_kind,
                        spawn_time_s: sim_time,
                        lifetime_s: 0.54,
                        origin: f.pos + right * (s * 0.85) + Vec3::Y * 1.48 - fwd * 0.25,
                        velocity: fwd * 5.4,
                        yaw_rad: f.yaw_rad,
                        pitch_rad: FRAC_PI_2 - 0.12,
                        roll_rad: s * 0.28,
                        spin_yaw_rad_s: 0.0,
                        spin_roll_rad_s: s * 3.8,
                        start_scale: Vec3::splat(1.05),
                        end_scale: Vec3::splat(1.18),
                        tint_rgb: [1.0, 1.0, 1.0],
                        emissive_hdr: [em[0] * 0.65, em[1] * 0.65, em[2] * 0.65],
                        max_alpha: 0.96,
                    },
                );
            }
        }
        Boss3dMeshKind::MoltenFissureRidge => {
            // Wave-25 Pass-2 (`P2-8`, `bp 14.2-14.5s`): Push cleaved fissure wave strictly outside
            // BOTH boss & hero actor capsules (`r >= 1.22 m`) and render as a low, mineral-tinted
            // translucent shock ridge (`alpha <= 0.32`, `AlphaMode::Blend`) instead of an opaque
            // cream-white slab swallowing Niefu's legs!
            let fan_angles: &[f32] = if matches!(mv, BossSkillMoveId::LeitingLeapQuake) {
                &[-0.55, 0.0, 0.55]
            } else {
                &[0.0]
            };
            let ridge_tint = [
                (0.24 + desc.palette.mid_hue[0] * 0.38).clamp(0.18, 0.68),
                (0.26 + desc.palette.mid_hue[1] * 0.40).clamp(0.18, 0.72),
                (0.28 + desc.palette.mid_hue[2] * 0.40).clamp(0.18, 0.76),
            ];
            for &ang in fan_angles {
                let yaw = f.yaw_rad + ang;
                let dir = Quat::from_rotation_y(yaw) * Vec3::Z;
                let origin = push_vfx_clear_of_actor_capsules(
                    f.pos + dir * 1.48 + Vec3::Y * 0.02,
                    f.pos,
                    f.target_pos,
                    BOSS_VFX_ACTOR_CLEARANCE_M,
                );
                push_3d_prop(
                    pool,
                    ActiveBoss3dPropSlot {
                        active: true,
                        mesh_kind,
                        spawn_time_s: sim_time,
                        lifetime_s: 0.68,
                        origin,
                        velocity: Vec3::ZERO,
                        yaw_rad: yaw,
                        pitch_rad: 0.0,
                        roll_rad: 0.0,
                        spin_yaw_rad_s: 0.0,
                        spin_roll_rad_s: 0.0,
                        start_scale: Vec3::new(0.62, 0.12, 0.32),
                        end_scale: Vec3::new(0.86, 0.56, 0.92),
                        tint_rgb: ridge_tint,
                        emissive_hdr: [em[0] * 0.52, em[1] * 0.44, em[2] * 0.34],
                        max_alpha: 0.32,
                    },
                );
            }
        }
        Boss3dMeshKind::SpearVortexHelix => {
            // Wave-25 Pass-2 (`P2-8`, `npc_rom 9.6-10.4s, 11.62s`): Sleek translucent bronze-gold
            // spear vortex (`alpha = 0.28`, compact scale, clamped velocity inside arena walls)
            // replacing the oversized pale-cream spiral cone!
            let origin = push_vfx_clear_of_actor_capsules(
                f.pos + fwd * 1.38 + Vec3::Y * 1.14,
                f.pos,
                f.target_pos,
                BOSS_VFX_ACTOR_CLEARANCE_M,
            );
            let vortex_tint = [
                (0.42 + desc.palette.mid_hue[0] * 0.42).clamp(0.24, 0.84),
                (0.36 + desc.palette.mid_hue[1] * 0.40).clamp(0.22, 0.78),
                (0.26 + desc.palette.mid_hue[2] * 0.36).clamp(0.18, 0.72),
            ];
            push_3d_prop(
                pool,
                ActiveBoss3dPropSlot {
                    active: true,
                    mesh_kind,
                    spawn_time_s: sim_time,
                    lifetime_s: 0.44,
                    origin,
                    velocity: fwd * 2.1,
                    yaw_rad: f.yaw_rad + sign * 0.08,
                    pitch_rad: 0.0,
                    roll_rad: f32::from(strike_idx) * 0.72,
                    spin_yaw_rad_s: 0.0,
                    spin_roll_rad_s: 8.5 * sign,
                    start_scale: Vec3::new(0.42, 0.42, 0.36),
                    end_scale: Vec3::new(0.68, 0.68, 0.80),
                    tint_rgb: vortex_tint,
                    emissive_hdr: [em[0] * 0.60, em[1] * 0.56, em[2] * 0.48],
                    max_alpha: 0.28,
                },
            );
        }
        Boss3dMeshKind::FrostCrystalLance => {
            // Wave-25 (`W25-2`): 3 translucent faceted glacial crystal clusters erupting strictly
            // outside BOTH boss & hero actor capsules (`r >= 1.22 m`, `alpha = 0.32`, `Blend`!)
            // — eliminating opaque white pyramids clipping Liu Guyan's legs (`V2 2.5s`)!
            for (k, &ang) in [-0.52_f32, 0.0, 0.52].iter().enumerate() {
                let yaw = f.yaw_rad + ang;
                let dir = Quat::from_rotation_y(yaw) * Vec3::Z;
                let dist = 1.90 + (k as f32) * 0.52;
                let origin = push_vfx_clear_of_actor_capsules(
                    f.pos + dir * dist + Vec3::Y * 0.02,
                    f.pos,
                    f.target_pos,
                    BOSS_VFX_ACTOR_CLEARANCE_M,
                );
                push_3d_prop(
                    pool,
                    ActiveBoss3dPropSlot {
                        active: true,
                        mesh_kind,
                        spawn_time_s: sim_time,
                        lifetime_s: 0.76,
                        origin,
                        velocity: Vec3::ZERO,
                        yaw_rad: yaw,
                        pitch_rad: 0.14,
                        roll_rad: ang * 0.22,
                        spin_yaw_rad_s: 0.0,
                        spin_roll_rad_s: 0.0,
                        start_scale: Vec3::new(0.46, 0.12, 0.46),
                        end_scale: Vec3::new(0.78, 0.96, 0.78),
                        tint_rgb: [0.58, 0.86, 0.98],
                        emissive_hdr: [em[0] * 0.36, em[1] * 0.56, em[2] * 0.72],
                        max_alpha: 0.32,
                    },
                );
            }
        }
        Boss3dMeshKind::TwinDaggerInkCross => {
            let origin = push_vfx_clear_of_actor_capsules(
                f.pos.lerp(f.target_pos, 0.52) + Vec3::Y * 1.24,
                f.pos,
                f.target_pos,
                BOSS_VFX_ACTOR_CLEARANCE_M,
            );
            push_3d_prop(
                pool,
                ActiveBoss3dPropSlot {
                    active: true,
                    mesh_kind,
                    spawn_time_s: sim_time,
                    lifetime_s: 0.44,
                    origin,
                    velocity: fwd * 1.8,
                    yaw_rad: f.yaw_rad,
                    pitch_rad: 0.0,
                    roll_rad: sign * 0.22,
                    spin_yaw_rad_s: 0.0,
                    spin_roll_rad_s: sign * 1.4,
                    start_scale: Vec3::splat(0.60),
                    end_scale: Vec3::splat(1.16),
                    tint_rgb: tint,
                    emissive_hdr: [em[0] * 0.72, em[1] * 0.72, em[2] * 0.72],
                    max_alpha: 0.32,
                },
            );
        }
        Boss3dMeshKind::VajraBronzeBellLattice => {
            // Open-lattice sculpted Song bronze temple bell descending & resonating around boss
            push_3d_prop(
                pool,
                ActiveBoss3dPropSlot {
                    active: true,
                    mesh_kind,
                    spawn_time_s: sim_time,
                    lifetime_s: 0.86,
                    origin: f.pos + Vec3::Y * 0.06,
                    velocity: Vec3::ZERO,
                    yaw_rad: f.yaw_rad,
                    pitch_rad: 0.0,
                    roll_rad: 0.0,
                    spin_yaw_rad_s: 0.85,
                    spin_roll_rad_s: 0.0,
                    start_scale: Vec3::new(0.88, 1.08, 0.88),
                    end_scale: Vec3::new(1.32, 1.02, 1.32),
                    tint_rgb: [1.0, 0.96, 0.88],
                    emissive_hdr: [em[0] * 0.55, em[1] * 0.45, em[2] * 0.22],
                    max_alpha: 0.94,
                },
            );
        }
        Boss3dMeshKind::PalmDragonSpiral => {
            let origin = push_vfx_clear_of_actor_capsules(
                f.pos + fwd * 1.25 + Vec3::Y * 0.08,
                f.pos,
                f.target_pos,
                BOSS_VFX_ACTOR_CLEARANCE_M,
            );
            push_3d_prop(
                pool,
                ActiveBoss3dPropSlot {
                    active: true,
                    mesh_kind,
                    spawn_time_s: sim_time,
                    lifetime_s: 0.66,
                    origin,
                    velocity: fwd * 2.4 + Vec3::Y * 0.45,
                    yaw_rad: f.yaw_rad,
                    pitch_rad: 0.0,
                    roll_rad: 0.0,
                    spin_yaw_rad_s: 5.2 * sign,
                    spin_roll_rad_s: 0.0,
                    start_scale: Vec3::new(0.64, 0.55, 0.64),
                    end_scale: Vec3::new(1.06, 1.02, 1.06),
                    tint_rgb: tint,
                    emissive_hdr: [em[0] * 0.72, em[1] * 0.72, em[2] * 0.72],
                    max_alpha: 0.32,
                },
            );
        }
        Boss3dMeshKind::WhipDragonCoil => {
            // Wave-25 (`W25-2`): Sleek translucent cinnabar-oxblood whip-lash S-helix unfurling
            // strictly clear of Crimson Lady's face/torso (`r >= 1.22 m`, `alpha = 0.32`)!
            let origin = push_vfx_clear_of_actor_capsules(
                f.pos + fwd * 1.32 + Vec3::Y * 1.16,
                f.pos,
                f.target_pos,
                BOSS_VFX_ACTOR_CLEARANCE_M,
            );
            push_3d_prop(
                pool,
                ActiveBoss3dPropSlot {
                    active: true,
                    mesh_kind,
                    spawn_time_s: sim_time,
                    lifetime_s: 0.50,
                    origin,
                    velocity: fwd * 2.4,
                    yaw_rad: f.yaw_rad + sign * 0.16,
                    pitch_rad: 0.0,
                    roll_rad: sign * 0.32,
                    spin_yaw_rad_s: sign * 1.5,
                    spin_roll_rad_s: sign * 2.2,
                    start_scale: Vec3::new(0.56, 0.56, 0.42),
                    end_scale: Vec3::new(0.88, 0.86, 1.24),
                    tint_rgb: [0.88, 0.24, 0.22],
                    emissive_hdr: [em[0] * 0.64, em[1] * 0.42, em[2] * 0.34],
                    max_alpha: 0.32,
                },
            );
        }
        Boss3dMeshKind::GuqinSonicCrescent => {
            let origin = push_vfx_clear_of_actor_capsules(
                f.pos + fwd * 1.32 + Vec3::Y * (1.12 + f32::from(strike_idx % 3) * 0.16),
                f.pos,
                f.target_pos,
                BOSS_VFX_ACTOR_CLEARANCE_M,
            );
            push_3d_prop(
                pool,
                ActiveBoss3dPropSlot {
                    active: true,
                    mesh_kind,
                    spawn_time_s: sim_time,
                    lifetime_s: 0.58,
                    origin,
                    velocity: fwd * 5.2,
                    yaw_rad: f.yaw_rad,
                    pitch_rad: 0.0,
                    roll_rad: sign * 0.16,
                    spin_yaw_rad_s: 0.0,
                    spin_roll_rad_s: 0.0,
                    start_scale: Vec3::new(0.70, 0.72, 0.70),
                    end_scale: Vec3::new(1.36, 0.98, 1.18),
                    tint_rgb: tint,
                    emissive_hdr: [em[0] * 0.72, em[1] * 0.72, em[2] * 0.72],
                    max_alpha: 0.32,
                },
            );
        }
    }
}

/// Zero-churn per-frame synchronization driving all 94 pre-allocated boss signature VFX slots
/// from `SimWorld` (64 sculpted Song Jian Mandala swords, Bagua altar, `凝时剑域`, `Dugu` 9-Break,
/// `ClashBind` weapon-lock sparks, 10 Contract-A Houdini 22 3D VFX meshes, and Copernicus ground decals).
pub fn sync_boss_signature_vfx(
    sim: &SimWorld,
    materials: &mut Assets<StandardMaterial>,
    params: &mut BossSignatureVfxSyncParams<'_, '_>,
) {
    let Some(pool) = params.pool.as_deref_mut() else {
        return;
    };
    let sim_time = sim.tick as f32 / 60.0;

    // Reset burst timers cleanly if the simulation clock rewound (world reload / new rehearsal).
    if pool.last_trigger_tick != u64::MAX && sim.tick < pool.last_trigger_tick {
        pool.dugu_slots = [ActiveBossBurstSlot::default(); DUGU_NINE_BREAK_POOL_CAP];
        pool.burst_slots = [ActiveBossBurstSlot::default(); BOSS_SIGNATURE_BURST_POOL_CAP];
        pool.prop_3d_slots = [ActiveBoss3dPropSlot::default(); BOSS_3D_PROP_POOL_CAP];
        pool.last_skill_id = u16::MAX;
        pool.last_cancel_mult = 1;
        pool.last_shatter_ticks = 0;
        pool.last_choreo_transitions = 0;
        pool.last_clash_sparks = 0;
    }

    // Bind Contract-A Houdini 22 3D Boss VFX GLBs (`Mesh0/Primitive0`) once from disk with zero
    // `AssetLoadError`s on clean clones! Immediately upgrades all 64 MandalaSword slots to
    // `sculpted_song_jian.glb` (fuller, cloud-scroll guard & cinnabar tassel).
    let mut upgraded_mandala_mesh = false;
    if !pool.boss_3d_meshes_checked
        && let Some(server) = params.asset_server.as_deref()
    {
        pool.boss_3d_meshes_checked = true;
        let assets_root = crate::ktx2_runtime::active_asset_root();
        let mut loaded_count = 0usize;
        for kind in Boss3dMeshKind::ALL {
            if assets_root.join(kind.rel_path()).is_file() {
                pool.mesh_3d_handles[kind.index()] = server.load(
                    GltfAssetLabel::Primitive {
                        mesh: 0,
                        primitive: 0,
                    }
                    .from_asset(kind.rel_path()),
                );
                loaded_count += 1;
                if kind == Boss3dMeshKind::SculptedSongJian {
                    upgraded_mandala_mesh = true;
                }
            }
        }
        pool.using_baked_boss_3d_meshes = loaded_count == Boss3dMeshKind::COUNT;
    }

    // Bind linear Houdini 22 boss style textures once after `BattleShaderTextures` initializes.
    if !pool.textures_bound
        && let Some(btex) = params.battle_tex.as_deref()
    {
        if let Some(mut mat) = materials.get_mut(&pool.bagua_altar_mat) {
            mat.base_color_texture = Some(btex.boss_jiansheng_bagua_mandala.clone());
        }
        for h in &pool.dugu_mats {
            if let Some(mut mat) = materials.get_mut(h) {
                mat.base_color_texture = Some(btex.boss_dugu_nine_break_slash.clone());
            }
        }
        for h in &pool.domain_decal_mats {
            if let Some(mut mat) = materials.get_mut(h) {
                mat.base_color_texture = Some(btex.boss_calligraphy_ink_telegraph.clone());
            }
        }
        for h in &pool.burst_mats {
            if let Some(mut mat) = materials.get_mut(h) {
                mat.base_color_texture = Some(btex.boss_domain_decals_atlas.clone());
            }
        }
        pool.textures_bound = true;
    }

    let hide_overworld = crate::tomb_render::is_subterranean_active(sim);
    let portrait_quiet = super::is_boss_portrait_active(sim);
    let focus = if hide_overworld || portrait_quiet {
        None
    } else {
        resolve_live_boss_vfx_focus(sim)
    };
    if portrait_quiet {
        for slot in &mut pool.dugu_slots {
            slot.active = false;
        }
        for slot in &mut pool.burst_slots {
            slot.active = false;
        }
        for slot in &mut pool.prop_3d_slots {
            slot.active = false;
        }
    }
    let cam_pos = params.view.as_deref().map(PlayView::camera_position);

    // Emit style-authentic 3D Houdini VFX geometry & transient bursts driven by `BossChoreoBeat`,
    // `BossSkillMoveId`, `ClashBind` weapon-lock sparks, 9-Break cancel chains & shatter pulses.
    if let Some(f) = focus {
        let desc = descriptor_for_style(f.style_id);
        let choreo = f.domain.choreo;
        let skill_changed = f.domain.active_skill_id != pool.last_skill_id;
        let choreo_advanced = choreo.transitions_total != pool.last_choreo_transitions;
        let clash_triggered = choreo.clash_sparks_count > pool.last_clash_sparks
            || (choreo_advanced && matches!(choreo.beat, BossChoreoBeat::ClashBind { .. }));
        let cancel_escalated = f.domain.cancel_chain_mult > pool.last_cancel_mult;
        let shatter_started = f.domain.arena_shatter_pulse_ticks > pool.last_shatter_ticks;
        let lingbo_active =
            f.domain.time_freeze_ticks > 0 && f.domain.dilation_bps <= LINGBO_FOCUS_DILATION_BPS;
        let active_beat_hit = choreo_advanced
            && matches!(
                choreo.beat,
                BossChoreoBeat::ActiveStrikeBeat { .. } | BossChoreoBeat::PhaseShiftStance
            );
        let periodic_duel_pulse = (f.windup_active && f.windup_progress > 0.72
            || choreo.beat.is_active_strike())
            && sim.tick.saturating_sub(pool.last_trigger_tick) >= 18;

        // 1. Physical `ClashBind` weapon-lock spark flash (Deflect / Mikiri / 9-Break payoff!)
        if clash_triggered {
            let clash_mid = push_vfx_clear_of_actor_capsules(
                f.pos.lerp(f.target_pos, 0.48) + Vec3::Y * 1.28,
                f.pos,
                f.target_pos,
                BOSS_VFX_ACTOR_CLEARANCE_M,
            );
            let idx = pool.dugu_cursor % DUGU_NINE_BREAK_POOL_CAP;
            pool.dugu_cursor = pool.dugu_cursor.wrapping_add(1);
            pool.dugu_slots[idx] = ActiveBossBurstSlot {
                active: true,
                spawn_time_s: sim_time,
                lifetime_s: 0.34,
                origin: clash_mid,
                yaw_rad: f.yaw_rad,
                roll_rad: -0.35 + (idx as f32) * 0.58,
                start_scale: 0.65,
                end_scale: 2.35,
                vertical_card: true,
                tint_hdr: [1.35, 1.18, 0.78],
                source: Some(BossDecalTextureSource::NineBreakSlash),
            };
            pool.total_nine_break_flashes = pool.total_nine_break_flashes.saturating_add(1);
            push_3d_prop(
                pool,
                ActiveBoss3dPropSlot {
                    active: true,
                    mesh_kind: Boss3dMeshKind::CalligraphicSlashRibbon,
                    spawn_time_s: sim_time,
                    lifetime_s: 0.34,
                    origin: clash_mid,
                    velocity: Vec3::ZERO,
                    yaw_rad: f.yaw_rad + 0.32,
                    pitch_rad: 0.26,
                    roll_rad: -0.42,
                    spin_yaw_rad_s: 5.8,
                    spin_roll_rad_s: 0.0,
                    start_scale: Vec3::splat(0.48),
                    end_scale: Vec3::splat(0.92),
                    tint_rgb: [0.92, 0.88, 0.78],
                    emissive_hdr: [0.95, 0.80, 0.42],
                    max_alpha: 0.30,
                },
            );
            pool.last_trigger_tick = sim.tick;
        }

        // 2. Dugu Jiujian 9-Break / Focus-Dilation counter arcs
        if (f.style_id == BossMartialStyleId::DuguJiujian || lingbo_active)
            && (skill_changed || cancel_escalated || active_beat_hit || shatter_started)
        {
            let idx = pool.dugu_cursor % DUGU_NINE_BREAK_POOL_CAP;
            pool.dugu_cursor = pool.dugu_cursor.wrapping_add(1);
            let boost = 1.0 + f32::from(f.domain.cancel_chain_mult.saturating_sub(1)) * 0.14;
            let raw_tint = if f.style_id == BossMartialStyleId::DuguJiujian {
                [0.92 * boost, 1.00 * boost, 0.94 * boost]
            } else {
                [
                    desc.palette.core_hdr[0] * 0.40 * boost,
                    desc.palette.core_hdr[1] * 0.40 * boost,
                    desc.palette.core_hdr[2] * 0.40 * boost,
                ]
            };
            let tint = calibrate_vfx_hdr_rgb(raw_tint, 1.48);
            pool.dugu_slots[idx] = ActiveBossBurstSlot {
                active: true,
                spawn_time_s: sim_time,
                lifetime_s: if lingbo_active { 0.42 } else { 0.30 },
                origin: f.pos.lerp(f.target_pos, 0.42) + Vec3::Y * 1.18,
                yaw_rad: f.yaw_rad,
                roll_rad: -0.28 + (idx as f32) * 0.44,
                start_scale: 0.68,
                end_scale: (desc.burst_radius_m * boost).clamp(1.55, 2.85),
                vertical_card: true,
                tint_hdr: tint,
                source: Some(BossDecalTextureSource::NineBreakSlash),
            };
            pool.total_nine_break_flashes = pool.total_nine_break_flashes.saturating_add(1);
            pool.last_trigger_tick = sim.tick;
        }

        // 3. Bespoke 3D Houdini 22 Boss Martial VFX Props driven live by `BossSkillMoveId` & beats!
        if active_beat_hit || skill_changed || shatter_started || periodic_duel_pulse {
            emit_choreo_3d_props_for_focus(pool, f, desc, sim_time);

            let idx = pool.burst_cursor % BOSS_SIGNATURE_BURST_POOL_CAP;
            pool.burst_cursor = pool.burst_cursor.wrapping_add(1);
            let tint = calibrate_vfx_hdr_rgb(
                [
                    desc.palette.core_hdr[0] * 0.34 + desc.palette.mid_hue[0] * 0.42,
                    desc.palette.core_hdr[1] * 0.34 + desc.palette.mid_hue[1] * 0.42,
                    desc.palette.core_hdr[2] * 0.34 + desc.palette.mid_hue[2] * 0.42,
                ],
                1.52,
            );
            pool.burst_slots[idx] = ActiveBossBurstSlot {
                active: true,
                spawn_time_s: sim_time,
                lifetime_s: 0.42,
                origin: f.pos
                    + Vec3::Y
                        * if desc.vertical_slash_cards {
                            1.14
                        } else {
                            0.12
                        },
                yaw_rad: f.yaw_rad + (idx as f32) * 0.62,
                roll_rad: if desc.vertical_slash_cards {
                    0.24 - (idx % 2) as f32 * 0.48
                } else {
                    0.0
                },
                start_scale: 0.60,
                end_scale: desc.burst_radius_m * 0.88,
                vertical_card: desc.vertical_slash_cards,
                tint_hdr: tint,
                source: Some(desc.burst_source),
            };
            pool.total_style_bursts_triggered = pool.total_style_bursts_triggered.saturating_add(1);
            pool.last_trigger_tick = sim.tick;
        }

        pool.last_skill_id = f.domain.active_skill_id;
        pool.last_cancel_mult = f.domain.cancel_chain_mult;
        pool.last_shatter_ticks = f.domain.arena_shatter_pulse_ticks;
        pool.last_choreo_transitions = choreo.transitions_total;
        pool.last_clash_sparks = choreo.clash_sparks_count;
    }

    // Update Mandala tier metallic PBR emissive subtly when `凝时剑域` time-freeze engages
    // (preserves sculpted Song steel, bronze guard & cinnabar tassel contrast!).
    if let Some(f) = focus
        && f.style_id == BossMartialStyleId::Jiansheng
    {
        let freeze_mix = if f.domain.time_freeze_ticks > 0 {
            1.0_f32
        } else {
            0.0_f32
        };
        let volley_boost = if f.domain.choreo.volley_wave_index >= 1 {
            1.35_f32
        } else {
            1.0_f32
        };
        for (tier_u, mat_h) in pool.mandala_tier_mats.iter().enumerate() {
            if let Some(mut mat) = materials.get_mut(mat_h) {
                let base_em = match tier_u {
                    0 => Vec3::new(0.22, 0.44, 0.40),
                    1 => Vec3::new(0.18, 0.36, 0.48),
                    _ => Vec3::new(0.46, 0.36, 0.16),
                };
                let freeze_em = Vec3::new(0.18, 0.92, 1.08);
                let blended = base_em.lerp(freeze_em, freeze_mix * 0.65) * volley_boost;
                mat.emissive = LinearRgba::new(blended.x, blended.y, blended.z, 1.0);
            }
        }
    }

    let mut active_swords = 0u8;
    let mut active_3d_props = 0u8;
    let btex_ref = params.battle_tex.as_deref();
    let jian_mesh_h = pool.mesh_3d_handles[Boss3dMeshKind::SculptedSongJian.index()].clone();

    for (slot, mut mesh3d, mut tf, mut vis) in &mut params.slot_q {
        match *slot {
            BossSignatureVfxSlot::MandalaSword {
                index,
                tier,
                tier_index,
            } => {
                if upgraded_mandala_mesh {
                    mesh3d.0 = jian_mesh_h.clone();
                }
                if let Some(f) = focus
                    && f.style_id == BossMartialStyleId::Jiansheng
                    && let Some((pos, rot, scale)) = compute_mandala_sword_pose(
                        index,
                        tier,
                        tier_index,
                        f.pos,
                        f.yaw_rad,
                        f.target_pos,
                        cam_pos,
                        f.domain,
                        sim_time,
                    )
                {
                    tf.translation = pos;
                    tf.rotation = rot;
                    tf.scale = scale;
                    *vis = Visibility::Visible;
                    active_swords = active_swords.saturating_add(1);
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            BossSignatureVfxSlot::JianshengBaguaAltar => {
                if let Some(f) = focus
                    && f.style_id == BossMartialStyleId::Jiansheng
                    && f.domain.mandala_stage != MandalaStage::Inactive
                {
                    let radius = match f.domain.mandala_stage {
                        MandalaStage::AmbientFloating => 2.45,
                        MandalaStage::ShatterFocus => 3.25,
                        MandalaStage::AwakeningLotusRise => 3.95,
                        MandalaStage::SpiralConvergencePoJian => 4.45,
                        MandalaStage::SovereignSunburstMandala => 4.80,
                        MandalaStage::Inactive => 0.0,
                    };
                    let freeze_active = f.domain.time_freeze_ticks > 0;
                    tf.translation = f.pos + Vec3::Y * 0.045;
                    tf.rotation =
                        Quat::from_rotation_y(sim_time * if freeze_active { 0.65 } else { 0.28 });
                    tf.scale = Vec3::new(radius, 1.0, radius);
                    if let Some(mut mat) = materials.get_mut(&pool.bagua_altar_mat) {
                        let col = if freeze_active {
                            // Restrained obsidian-cyan Bagua ink resonance (zero floor washout!)
                            Color::linear_rgba(0.22, 1.05, 1.24, 0.46)
                        } else {
                            Color::linear_rgba(0.82, 1.08, 0.88, 0.38)
                        };
                        mat.base_color = col;
                    }
                    *vis = Visibility::Visible;
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            BossSignatureVfxSlot::JianshengDomainRing => {
                if let Some(f) = focus
                    && f.domain.time_freeze_ticks > 0
                {
                    let pulse = 1.0 + (sim_time * 3.6).sin() * 0.04;
                    let radius = if f.style_id == BossMartialStyleId::Jiansheng {
                        5.15 * pulse
                    } else {
                        3.55 * pulse
                    };
                    tf.translation = f.pos + Vec3::Y * 0.07;
                    tf.rotation = Quat::from_rotation_y(-sim_time * 0.52);
                    tf.scale = Vec3::new(radius, 1.0, radius);
                    if let Some(mut mat) = materials.get_mut(&pool.domain_ring_mat) {
                        mat.base_color = Color::linear_rgba(0.16, 0.96, 1.12, 0.32);
                    }
                    *vis = Visibility::Visible;
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            BossSignatureVfxSlot::DuguNineBreak(idx) => {
                let s = &mut pool.dugu_slots[usize::from(idx)];
                if !s.active {
                    *vis = Visibility::Hidden;
                    continue;
                }
                let age = sim_time - s.spawn_time_s;
                if age < 0.0 || age >= s.lifetime_s {
                    s.active = false;
                    *vis = Visibility::Hidden;
                    continue;
                }
                let u = (age / s.lifetime_s.max(0.05)).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - u).powi(3);
                let env = super::c1_vfx_envelope(u, 0.16);
                let sc =
                    (s.start_scale + (s.end_scale - s.start_scale) * ease) * (0.42 + 0.58 * env);
                let alpha = (env * 0.44).clamp(0.0, 0.44);
                let arc_curl = Quat::from_rotation_y(s.yaw_rad)
                    * Vec3::new((u * PI).sin() * 0.10, (u * PI).sin() * 0.08, ease * 0.16);
                tf.translation = s.origin + arc_curl;
                tf.rotation = Quat::from_rotation_y(s.yaw_rad)
                    * Quat::from_rotation_x(FRAC_PI_2)
                    * Quat::from_rotation_z(s.roll_rad + u * 0.24);
                tf.scale = Vec3::new(sc.max(0.05), 1.0, (sc * 0.78).max(0.05));
                if let Some(mut mat) = materials.get_mut(&pool.dugu_mats[usize::from(idx)]) {
                    mat.base_color =
                        Color::linear_rgba(s.tint_hdr[0], s.tint_hdr[1], s.tint_hdr[2], alpha);
                }
                *vis = Visibility::Visible;
            }
            BossSignatureVfxSlot::BossDomainDecal(idx) => {
                // Slot 0 renders the Copernicus 2.0 calligraphic dry-brush or tectonic cracked-earth
                // ground decal matching the active move's `BossTelegraphShape` (zero neon floor disc!);
                // slots 1..4 remain cleanly hidden.
                if idx == 0
                    && let Some(f) = focus
                    && f.style_id != BossMartialStyleId::Jiansheng
                    && (f.windup_active
                        || f.domain.choreo.beat.is_active_strike()
                        || matches!(
                            f.domain.choreo.beat,
                            BossChoreoBeat::ApproachFeint
                                | BossChoreoBeat::WindupPose
                                | BossChoreoBeat::PhaseShiftStance
                        ))
                {
                    let desc = descriptor_for_style(f.style_id);
                    let ground_src = if f.domain.choreo.telegraph_shape.is_bespoke_signature() {
                        ground_map_for_telegraph_shape(f.domain.choreo.telegraph_shape)
                    } else {
                        desc.ground_telegraph_map
                    };
                    let phase_mul = 1.0 + f32::from(f.phase.saturating_sub(1)) * 0.12;
                    let radius = desc.domain_radius_m * phase_mul;
                    let beat_u =
                        (f32::from(f.domain.choreo.beat_progress_bps()) / 10_000.0).clamp(0.0, 1.0);
                    let pulse = 0.72 + 0.24 * beat_u;
                    tf.translation = f.pos + Vec3::Y * 0.04;
                    tf.rotation =
                        Quat::from_rotation_y(f.yaw_rad + beat_u * desc.spin_speed_rad_s * 0.18);
                    tf.scale = Vec3::new(radius, 1.0, radius);
                    if let Some(mut mat) = materials.get_mut(&pool.domain_decal_mats[0]) {
                        if let Some(btex) = btex_ref {
                            let (tex_h, uv) = texture_and_uv_for_source(btex, ground_src);
                            mat.base_color_texture = Some(tex_h);
                            mat.uv_transform = uv;
                        }
                        let alpha = (0.34 + 0.18 * beat_u).clamp(0.0, 0.52);
                        mat.base_color = Color::linear_rgba(
                            desc.domain_tint_hdr[0] * 0.78 * pulse,
                            desc.domain_tint_hdr[1] * 0.78 * pulse,
                            desc.domain_tint_hdr[2] * 0.78 * pulse,
                            alpha,
                        );
                    }
                    *vis = Visibility::Visible;
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            BossSignatureVfxSlot::BossSignatureBurst(idx) => {
                let s = &mut pool.burst_slots[usize::from(idx)];
                if !s.active {
                    *vis = Visibility::Hidden;
                    continue;
                }
                let age = sim_time - s.spawn_time_s;
                if age < 0.0 || age >= s.lifetime_s {
                    s.active = false;
                    *vis = Visibility::Hidden;
                    continue;
                }
                let u = (age / s.lifetime_s.max(0.05)).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - u).powi(3);
                let env = super::c1_vfx_envelope(u, 0.15);
                let sc =
                    (s.start_scale + (s.end_scale - s.start_scale) * ease) * (0.45 + 0.55 * env);
                let alpha = (env * 0.46).clamp(0.0, 0.46);
                let arc_lift = (u * PI).sin() * 0.14 + ease * 0.18;
                tf.translation = s.origin + Vec3::Y * arc_lift;
                tf.rotation = if s.vertical_card {
                    Quat::from_rotation_y(s.yaw_rad)
                        * Quat::from_rotation_x(FRAC_PI_2 - 0.18)
                        * Quat::from_rotation_z(s.roll_rad + u * 0.18)
                } else {
                    Quat::from_rotation_y(s.yaw_rad + ease * PI * 0.58)
                };
                tf.scale = Vec3::new(sc.max(0.05), 1.0, sc.max(0.05));
                if let Some(mut mat) = materials.get_mut(&pool.burst_mats[usize::from(idx)]) {
                    if let Some(btex) = btex_ref
                        && let Some(src) = s.source
                    {
                        let (tex_h, uv) = texture_and_uv_for_source(btex, src);
                        mat.base_color_texture = Some(tex_h);
                        mat.uv_transform = uv;
                    }
                    mat.base_color =
                        Color::linear_rgba(s.tint_hdr[0], s.tint_hdr[1], s.tint_hdr[2], alpha);
                }
                *vis = Visibility::Visible;
            }
            BossSignatureVfxSlot::Style3dProp(idx) => {
                let s = &mut pool.prop_3d_slots[usize::from(idx)];
                if !s.active {
                    *vis = Visibility::Hidden;
                    continue;
                }
                let age = sim_time - s.spawn_time_s;
                if age < 0.0 || age >= s.lifetime_s {
                    s.active = false;
                    *vis = Visibility::Hidden;
                    continue;
                }
                let u = (age / s.lifetime_s.max(0.05)).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - u).powi(3);
                // Smooth C1 ease-in/out opacity & scale envelope (`#1507` — zero instant spawn/despawn pop!).
                let fade = super::c1_vfx_envelope(u, 0.15);
                let target_mesh = pool.mesh_3d_handles[s.mesh_kind.index()].clone();
                if mesh3d.0 != target_mesh {
                    mesh3d.0 = target_mesh;
                }
                // Curved calligraphic advection on traveling ribbons/whips/helixes/crescents!
                let curve_offset = if s.velocity.length_squared() > 0.25 {
                    let sign = if s.roll_rad >= 0.0 { 1.0_f32 } else { -1.0_f32 };
                    Quat::from_rotation_y(s.yaw_rad)
                        * Vec3::new((u * PI).sin() * 0.14 * sign, (u * PI).sin() * 0.10, 0.0)
                } else {
                    Vec3::ZERO
                };
                let travel_age = s.lifetime_s * (u * 0.65 + ease * 0.35);
                tf.translation = s.origin + s.velocity * travel_age + curve_offset;
                tf.rotation = Quat::from_rotation_y(s.yaw_rad + s.spin_yaw_rad_s * travel_age)
                    * Quat::from_rotation_x(s.pitch_rad)
                    * Quat::from_rotation_z(s.roll_rad + s.spin_roll_rad_s * travel_age);
                let scale_env = 0.35 + 0.65 * fade;
                tf.scale = s.start_scale.lerp(s.end_scale, ease) * scale_env;
                if let Some(mut mat) = materials.get_mut(&pool.prop_3d_mats[usize::from(idx)]) {
                    let is_solid = s.mesh_kind.is_physical_solid()
                        && !matches!(
                            s.mesh_kind,
                            Boss3dMeshKind::FrostCrystalLance | Boss3dMeshKind::MoltenFissureRidge
                        );
                    mat.metallic = if s.mesh_kind.is_metallic_forged() {
                        0.85
                    } else {
                        0.0
                    };
                    mat.perceptual_roughness = match s.mesh_kind {
                        Boss3dMeshKind::MoltenFissureRidge => 0.76,
                        Boss3dMeshKind::FrostCrystalLance => 0.14,
                        Boss3dMeshKind::SculptedSongJian
                        | Boss3dMeshKind::VajraBronzeBellLattice => 0.28,
                        _ => 0.38,
                    };
                    let max_cap = if is_solid {
                        0.98
                    } else {
                        BOSS_VFX_MAX_TRANSLUCENT_ALPHA
                    };
                    let eff_alpha = (s.max_alpha * fade).clamp(0.02, max_cap);
                    mat.alpha_mode = if is_solid && eff_alpha > 0.85 {
                        AlphaMode::Opaque
                    } else {
                        AlphaMode::Blend
                    };
                    mat.base_color =
                        Color::srgba(s.tint_rgb[0], s.tint_rgb[1], s.tint_rgb[2], eff_alpha);
                    mat.emissive = LinearRgba::new(
                        s.emissive_hdr[0] * fade,
                        s.emissive_hdr[1] * fade,
                        s.emissive_hdr[2] * fade,
                        1.0,
                    );
                }
                *vis = Visibility::Visible;
                active_3d_props = active_3d_props.saturating_add(1);
            }
        }
    }

    pool.active_mandala_swords_rendered = active_swords;
    pool.active_3d_props_rendered = active_3d_props;
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::ContentRegistry;
    use jianghu_sim::WuxiaLegendBossId;

    #[test]
    fn w22_boss_vfx_64_sword_mandala_zero_alloc_pool_and_geometry_invariants() {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.init_resource::<Assets<Image>>();
        world.insert_resource(PlayView::default());

        let (decal_quad, ring_razor) = {
            let mut meshes = world.resource_mut::<Assets<Mesh>>();
            (
                meshes.add(Plane3d::default().mesh().size(2.0, 2.0).build()),
                meshes.add(crate::actors::build_ring_mesh(0.935, 1.0, 44)),
            )
        };
        world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
            world.resource_scope(|world, mut mats: Mut<Assets<StandardMaterial>>| {
                let mut commands = world.commands();
                init_boss_signature_vfx_pools(
                    &mut commands,
                    &mut meshes,
                    &mut mats,
                    &decal_quad,
                    &ring_razor,
                );
                world.flush();
            });
        });

        let total_slots = world.query::<&BossSignatureVfxSlot>().iter(&world).count();
        assert_eq!(total_slots, TOTAL_PREALLOCATED_BOSS_VFX_ENTITIES);
        assert_eq!(
            world
                .query_filtered::<&BossSignatureVfxSlot, With<NotShadowCaster>>()
                .iter(&world)
                .count(),
            TOTAL_PREALLOCATED_BOSS_VFX_ENTITIES,
            "EVERY pre-allocated boss VFX entity must carry NotShadowCaster"
        );
        let sword_count = world
            .query::<&BossSignatureVfxSlot>()
            .iter(&world)
            .filter(|s| matches!(s, BossSignatureVfxSlot::MandalaSword { .. }))
            .count();
        assert_eq!(
            sword_count, 64,
            "Jiansheng Mandala pool must pre-allocate strictly 64 swords"
        );

        // Verify all 3 Phase-3 Mandala stages obey `y >= boss_y + 1.24m` & camera clearance `>= 2.80m`.
        let boss_pos = Vec3::new(10.0, 1.2, -4.0);
        let target_pos = Vec3::new(10.0, 1.2, 0.5);
        let cam_pos = Vec3::new(10.0, 2.4, 3.8);
        let specs = jiansheng_mandala_ring_specs();

        for (stage, expected_visible) in [
            (MandalaStage::AmbientFloating, 8usize),
            (MandalaStage::ShatterFocus, 16usize),
            (MandalaStage::AwakeningLotusRise, 64usize),
            (MandalaStage::SpiralConvergencePoJian, 64usize),
            (MandalaStage::SovereignSunburstMandala, 64usize),
        ] {
            let mut domain = BossPhaseDomainState::new_for_style(BossMartialStyleId::Jiansheng, 3);
            domain.mandala_stage = stage;
            domain.mandala_active_swords = expected_visible as u8;
            domain.mandala_phase_ticks = 36;

            let mut visible = 0usize;
            let mut flat = 0u8;
            for (tier_u, sp) in specs.iter().enumerate() {
                for li in 0..sp.sword_count {
                    if let Some((pos, rot, scale)) = compute_mandala_sword_pose(
                        flat,
                        tier_u as u8,
                        li,
                        boss_pos,
                        0.0,
                        target_pos,
                        Some(cam_pos),
                        domain,
                        2.5,
                    ) {
                        visible += 1;
                        assert!(
                            pos.y >= boss_pos.y + MANDALA_MIN_BLADE_Y_M - 1e-4,
                            "Mandala blade {flat} height {:.3} < {:.3}",
                            pos.y,
                            boss_pos.y + MANDALA_MIN_BLADE_Y_M
                        );
                        assert!(
                            pos.distance(cam_pos) >= MANDALA_CAMERA_CLEARANCE_M - 1e-3,
                            "Mandala blade {flat} cam dist {:.3} < {:.3}",
                            pos.distance(cam_pos),
                            MANDALA_CAMERA_CLEARANCE_M
                        );
                        assert!(rot.is_finite() && scale.is_finite());
                    }
                    flat += 1;
                }
            }
            assert_eq!(
                visible, expected_visible,
                "Stage {stage:?} active sword count mismatch"
            );
        }
    }

    #[test]
    fn w22_boss_vfx_all_12_styles_map_distinct_non_magenta_palettes_and_linear_decals() {
        let mut quads_seen = std::collections::BTreeSet::new();
        let mut descriptors = Vec::new();
        for style in BossMartialStyleId::ALL {
            let desc = descriptor_for_style(style);
            assert!(
                desc.palette.is_valid_non_magenta(),
                "style {:?} palette must be strictly non-magenta",
                style
            );
            assert!(
                !FormaSwatchPalette::is_magenta_rgb(desc.domain_tint_hdr),
                "style {:?} clamped domain_tint_hdr must be strictly non-magenta",
                style
            );
            if let BossDecalTextureSource::AtlasQuad(q) = desc.decal_source {
                quads_seen.insert(q as u8);
            }
            descriptors.push(desc);
        }
        assert_eq!(descriptors.len(), 12);
        assert_eq!(
            quads_seen.len(),
            4,
            "All 4 quadrants of boss_domain_decals_atlas.png (Q1..Q4) must be wired across the 12 styles"
        );

        // Verify all 12 styles have pairwise separated palettes or decal sources.
        for i in 0..descriptors.len() {
            for j in (i + 1)..descriptors.len() {
                let d2 = descriptors[i]
                    .palette
                    .squared_distance(&descriptors[j].palette);
                assert!(
                    d2 > 0.04,
                    "styles {:?} and {:?} palettes too close (d2={d2:.4})",
                    descriptors[i].style_id,
                    descriptors[j].style_id
                );
            }
        }

        // Verify linear non-sRGB Rgba8Unorm format & clean 4px zero border on all 3 fallbacks.
        for (name, img) in [
            ("bagua", build_fallback_jiansheng_bagua_mandala_image()),
            ("dugu", build_fallback_dugu_nine_break_slash_image()),
            ("atlas", build_fallback_boss_domain_decals_atlas_image()),
        ] {
            assert_eq!(
                img.texture_descriptor.format,
                TextureFormat::Rgba8Unorm,
                "{name} fallback must be linear Rgba8Unorm (is_srgb = false)"
            );
            let w = img.width() as usize;
            let bytes = img.data.as_ref().expect("image bytes");
            for y in 0..w {
                for x in 0..w {
                    if x < 4 || y < 4 || x >= w - 4 || y >= w - 4 {
                        let a = bytes[(y * w + x) * 4 + 3];
                        assert_eq!(a, 0, "{name} fallback border pixel ({x},{y}) must be 0");
                    }
                }
            }
        }
    }

    #[test]
    fn w22_boss_vfx_live_jiansheng_and_dugu_sync_zero_churn_and_zero_b0001() {
        let mut sim = SimWorld::new(42, 64, 8, &ContentRegistry::default());
        sim.step(jianghu_sim::PlayerIntent {
            start_legend_duel: Some(WuxiaLegendBossId::Jiansheng as u8),
            ..Default::default()
        });
        // Escalate Jiansheng into Phase 3 (`剑二十三 · 64剑八卦剑轮 + 凝时剑域`)
        {
            let b = &mut sim.wuxia_gauntlet.bosses[WuxiaLegendBossId::Jiansheng.index()];
            b.phase = 3;
            b.domain.on_phase_shift(3);
            for _ in 0..42 {
                b.domain.step_tick(3, 1);
            }
        }
        sim.tick = 120;

        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>();
        app.init_resource::<Assets<StandardMaterial>>();
        app.init_resource::<Assets<Image>>();
        app.insert_resource(PlayView::default());
        app.insert_resource(crate::SimRes(sim));

        let (decal_quad, ring_razor) = {
            let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
            (
                meshes.add(Plane3d::default().mesh().size(2.0, 2.0).build()),
                meshes.add(crate::actors::build_ring_mesh(0.935, 1.0, 44)),
            )
        };
        app.world_mut()
            .resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
                world.resource_scope(|world, mut mats: Mut<Assets<StandardMaterial>>| {
                    let mut commands = world.commands();
                    init_boss_signature_vfx_pools(
                        &mut commands,
                        &mut meshes,
                        &mut mats,
                        &decal_quad,
                        &ring_razor,
                    );
                    world.flush();
                });
            });
        let btex = {
            let mut imgs = app.world_mut().resource_mut::<Assets<Image>>();
            BattleShaderTextures::load_or_fallback(None, &mut imgs)
        };
        app.insert_resource(btex);

        fn run_sync(
            sim: Res<crate::SimRes>,
            mut mats: ResMut<Assets<StandardMaterial>>,
            mut params: BossSignatureVfxSyncParams,
        ) {
            sync_boss_signature_vfx(&sim.0, &mut mats, &mut params);
        }

        app.add_systems(Update, run_sync);
        let entities_before = app.world().entities().len();
        app.update();
        assert_eq!(
            app.world().entities().len(),
            entities_before,
            "sync_boss_signature_vfx must allocate ZERO runtime entities"
        );
        let pool = app.world().resource::<BossSignatureVfxPool>();
        assert!(pool.textures_bound);
        assert_eq!(
            pool.active_mandala_swords_rendered, 64,
            "Phase-3 Jiansheng must render all 64 Bagua Lotus Mandala swords"
        );
    }

    #[test]
    fn w22_boss_vfx_yaw_alignment_and_mandala_behind_boss_across_all_3_boss_categories() {
        let content = ContentRegistry::default();
        let bearings: [(i32, i32, &str); 5] = [
            (4_000, 0, "East (+X)"),
            (-4_000, 0, "West (-X)"),
            (0, 4_000, "South (+Z)"),
            (3_000, 3_000, "Diagonal (+X,+Z)"),
            (-3_200, 2_400, "Diagonal (-X,+Z)"),
        ];
        let specs = jiansheng_mandala_ring_specs();

        // 1. Legend Bosses (`wuxia_boss_gauntlet.rs`: `atan2_u16(dx, dz)`, `0 = +Z`, `16384 = +X`)
        for (dx_mm, dz_mm, label) in bearings {
            let mut sim = SimWorld::new(42, 64, 8, &content);
            sim.step(jianghu_sim::PlayerIntent {
                start_legend_duel: Some(WuxiaLegendBossId::Jiansheng as u8),
                ..Default::default()
            });
            let idx = WuxiaLegendBossId::Jiansheng.index();
            let (bx, bz, by) = {
                let b = &mut sim.wuxia_gauntlet.bosses[idx];
                b.yaw_u16 = jianghu_core::atan2_u16(dx_mm, dz_mm);
                b.phase = 3;
                b.domain.on_phase_shift(3);
                for _ in 0..42 {
                    b.domain.step_tick(3, 1);
                }
                (b.x_mm, b.z_mm, b.elevation_mm)
            };
            sim.player.x_mm = bx + dx_mm;
            sim.player.z_mm = bz + dz_mm;
            sim.player.elevation_mm = by;

            let focus = resolve_live_boss_vfx_focus(&sim).expect("Legend focus");
            let to_hero = Vec3::new(dx_mm as f32, 0.0, dz_mm as f32).normalize();
            let fwd = (Quat::from_rotation_y(focus.yaw_rad) * Vec3::Z).normalize();
            assert!(
                fwd.dot(to_hero) > 0.99,
                "Legend {label} yaw_rad={:.3} mismatch: fwd={fwd:?} vs to_hero={to_hero:?}",
                focus.yaw_rad
            );

            // Verify all 64 Mandala blades spawn strictly BEHIND Jiansheng relative to Hero!
            let mut flat = 0u8;
            for (tier_u, sp) in specs.iter().enumerate() {
                for li in 0..sp.sword_count {
                    let (blade_pos, _, _) = compute_mandala_sword_pose(
                        flat,
                        tier_u as u8,
                        li,
                        focus.pos,
                        focus.yaw_rad,
                        focus.target_pos,
                        None,
                        focus.domain,
                        1.5,
                    )
                    .expect("Phase-3 blade visible");
                    let rel = blade_pos - focus.pos;
                    let along_hero = Vec3::new(rel.x, 0.0, rel.z).dot(to_hero);
                    assert!(
                        along_hero < -0.10,
                        "Legend {label} blade {flat} spawned in front of Jiansheng (dot={along_hero:.3})"
                    );
                    flat += 1;
                }
            }
            assert_eq!(flat, 64);
        }

        // 2. Mountain Trial Bosses (`mountain_trials.rs`: `atan2_u16(dz, dx)`, `0 = +X`, `16384 = +Z`)
        for (dx_mm, dz_mm, label) in bearings {
            let mut sim = SimWorld::new(42, 64, 8, &content);
            let tb = &mut sim.mountain_trials.bosses[0];
            tb.sparring_active = true;
            tb.hp = tb.max_hp;
            tb.yaw_u16 = jianghu_core::atan2_u16(dz_mm, dx_mm);
            let (bx, bz, by) = (tb.x_mm, tb.z_mm, tb.elevation_mm);
            sim.player.x_mm = bx + dx_mm;
            sim.player.z_mm = bz + dz_mm;
            sim.player.elevation_mm = by;

            let focus = resolve_live_boss_vfx_focus(&sim).expect("Mountain Trial focus");
            let to_hero = Vec3::new(dx_mm as f32, 0.0, dz_mm as f32).normalize();
            let fwd = (Quat::from_rotation_y(focus.yaw_rad) * Vec3::Z).normalize();
            assert!(
                fwd.dot(to_hero) > 0.99,
                "Mountain Trial {label} yaw_rad={:.3} mismatch: fwd={fwd:?} vs to_hero={to_hero:?}",
                focus.yaw_rad
            );
        }

        // 3. Outer Frontier Bosses (`actors.rs`: `to_hero.x.atan2(to_hero.z)`)
        for (dx_mm, dz_mm, label) in bearings {
            let mut sim = SimWorld::new(42, 64, 8, &content);
            sim.outer_bosses_crypts.active_boss_idx = Some(4);
            let ob = &mut sim.outer_bosses_crypts.bosses[4];
            ob.engaged = true;
            ob.defeated = false;
            ob.hp = ob.max_hp;
            let (bx, bz, by) = (ob.x_mm, ob.z_mm, ob.elev_mm);
            sim.player.x_mm = bx + dx_mm;
            sim.player.z_mm = bz + dz_mm;
            sim.player.elevation_mm = by;

            let focus = resolve_live_boss_vfx_focus(&sim).expect("Outer Boss focus");
            let to_hero = Vec3::new(dx_mm as f32, 0.0, dz_mm as f32).normalize();
            let fwd = (Quat::from_rotation_y(focus.yaw_rad) * Vec3::Z).normalize();
            assert!(
                fwd.dot(to_hero) > 0.99,
                "Outer Frontier {label} yaw_rad={:.3} mismatch: fwd={fwd:?} vs to_hero={to_hero:?}",
                focus.yaw_rad
            );
        }
    }

    #[test]
    fn w23_boss_vfx_all_10_houdini_3d_meshes_24_moves_and_copernicus_maps_bound_with_zero_allocs() {
        // 1. All 10 Contract-A 3D GLBs must be actively covered across the 24 BossSkillMoveIds.
        let mut meshes_seen = std::collections::BTreeSet::new();
        for mv in BossSkillMoveId::ALL {
            meshes_seen.insert(mesh_kind_for_boss_move(mv) as u8);
        }
        assert_eq!(
            meshes_seen.len(),
            Boss3dMeshKind::COUNT,
            "All 10 Contract-A Houdini 22 3D VFX meshes must be wired across the 24 BossSkillMoveIds"
        );

        // 2. Verify both new Copernicus ground telegraph fallbacks are linear Rgba8Unorm with 4px=0 borders.
        for (name, img) in [
            (
                "calligraphy_ink_telegraph",
                build_fallback_calligraphy_ink_telegraph_image(),
            ),
            (
                "cracked_earth_fissure",
                build_fallback_cracked_earth_fissure_image(),
            ),
        ] {
            assert_eq!(
                img.texture_descriptor.format,
                TextureFormat::Rgba8Unorm,
                "{name} fallback must be linear Rgba8Unorm"
            );
            let w = img.width() as usize;
            let bytes = img.data.as_ref().expect("image bytes");
            for y in 0..w {
                for x in 0..w {
                    if x < 4 || y < 4 || x >= w - 4 || y >= w - 4 {
                        assert_eq!(bytes[(y * w + x) * 4 + 3], 0);
                    }
                }
            }
        }

        // 3. Verify Phase-3 Jiansheng sequential 64-sword volley (`volley_wave_index 1..=4`) surges
        //    launched blades forward during `ActiveStrikeBeat` while honoring height & cam clearance.
        let boss_pos = Vec3::new(0.0, 1.0, 0.0);
        let target_pos = Vec3::new(0.0, 1.0, 5.5);
        let cam_pos = Vec3::new(0.0, 2.5, 9.2);
        let mut domain = BossPhaseDomainState::new_for_style(BossMartialStyleId::Jiansheng, 3);
        domain.on_phase_shift(3);
        for _ in 0..42 {
            domain.step_tick(3, 1);
        }
        domain
            .choreo
            .begin_move(BossSkillMoveId::JianshengSixtyFourVolley, 0);
        domain.choreo.enter_active_strike_beat(2, 3, 14);
        domain.choreo.beat_ticks_elapsed = 7;
        assert_eq!(domain.choreo.volley_wave_index, 4);
        let (launched_pos, rot, scale) = compute_mandala_sword_pose(
            0,
            0,
            0,
            boss_pos,
            0.0,
            target_pos,
            Some(cam_pos),
            domain,
            1.2,
        )
        .expect("launched volley blade visible");
        assert!(
            launched_pos.z > boss_pos.z + 0.5,
            "Wave-4 volley blade must surge forward toward target (+Z), got z={:.2}",
            launched_pos.z
        );
        assert!(launched_pos.y >= boss_pos.y + MANDALA_MIN_BLADE_Y_M - 1e-4);
        assert!(launched_pos.distance(cam_pos) >= MANDALA_CAMERA_CLEARANCE_M - 1e-3);
        assert!(rot.is_finite() && scale.is_finite());

        // 4. Verify live `ClashBind` + `ActiveStrikeBeat` drives `Style3dProp` with 0 runtime allocs.
        let mut sim = SimWorld::new(42, 64, 8, &ContentRegistry::default());
        sim.step(jianghu_sim::PlayerIntent {
            start_legend_duel: Some(WuxiaLegendBossId::NieBuTwinTempest as u8),
            ..Default::default()
        });
        {
            let b = &mut sim.wuxia_gauntlet.bosses[WuxiaLegendBossId::NieBuTwinTempest.index()];
            b.domain
                .choreo
                .begin_move(BossSkillMoveId::BawangMoltenFissure, 0);
            b.domain.choreo.enter_active_strike_beat(0, 2, 14);
        }
        sim.tick = 180;

        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>();
        app.init_resource::<Assets<StandardMaterial>>();
        app.init_resource::<Assets<Image>>();
        app.insert_resource(PlayView::default());
        app.insert_resource(crate::SimRes(sim));
        let (decal_quad, ring_razor) = {
            let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
            (
                meshes.add(Plane3d::default().mesh().size(2.0, 2.0).build()),
                meshes.add(crate::actors::build_ring_mesh(0.935, 1.0, 44)),
            )
        };
        app.world_mut()
            .resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
                world.resource_scope(|world, mut mats: Mut<Assets<StandardMaterial>>| {
                    let mut commands = world.commands();
                    init_boss_signature_vfx_pools(
                        &mut commands,
                        &mut meshes,
                        &mut mats,
                        &decal_quad,
                        &ring_razor,
                    );
                    world.flush();
                });
            });
        let btex = {
            let mut imgs = app.world_mut().resource_mut::<Assets<Image>>();
            BattleShaderTextures::load_or_fallback(None, &mut imgs)
        };
        app.insert_resource(btex);

        fn run_sync(
            sim: Res<crate::SimRes>,
            mut mats: ResMut<Assets<StandardMaterial>>,
            mut params: BossSignatureVfxSyncParams,
        ) {
            sync_boss_signature_vfx(&sim.0, &mut mats, &mut params);
        }
        app.add_systems(Update, run_sync);
        let entities_before = app.world().entities().len();
        app.update();
        assert_eq!(app.world().entities().len(), entities_before);
        let pool = app.world().resource::<BossSignatureVfxPool>();
        assert!(
            pool.active_3d_props_rendered >= 1 && pool.total_3d_props_triggered >= 1,
            "ActiveStrikeBeat must emit & render Houdini 22 3D boss VFX prop slot"
        );

        // Trigger ClashBind and verify steel-clash spark fires with 0 entity churn!
        {
            let mut sim_res = app.world_mut().resource_mut::<crate::SimRes>();
            let b =
                &mut sim_res.0.wuxia_gauntlet.bosses[WuxiaLegendBossId::NieBuTwinTempest.index()];
            b.domain.choreo.enter_clash_bind(8, 22);
            sim_res.0.tick += 2;
        }
        app.update();
        assert_eq!(app.world().entities().len(), entities_before);
        let pool = app.world().resource::<BossSignatureVfxPool>();
        assert!(
            pool.total_nine_break_flashes >= 1,
            "ClashBind must fire immediate clash-spark feedback"
        );
    }

    #[test]
    fn w25_boss_3d_vfx_and_mandala_swords_clear_actor_capsules_and_suppress_during_portraits() {
        let boss_pos = Vec3::new(0.0, 1.0, 0.0);
        let target_pos = Vec3::new(0.0, 1.0, 2.2);

        // 1. SlashRibbon, FrostCrystalLance, and WhipDragonCoil strictly clear boss & target (`r >= 1.15 m`) and alpha <= 0.42!
        let mut pool = BossSignatureVfxPool {
            mandala_tier_mats: std::array::from_fn(|_| Handle::default()),
            bagua_altar_mat: Handle::default(),
            domain_ring_mat: Handle::default(),
            domain_decal_mats: std::array::from_fn(|_| Handle::default()),
            dugu_mats: std::array::from_fn(|_| Handle::default()),
            burst_mats: std::array::from_fn(|_| Handle::default()),
            prop_3d_mats: std::array::from_fn(|_| Handle::default()),
            mesh_3d_handles: std::array::from_fn(|_| Handle::default()),
            boss_3d_meshes_checked: true,
            using_baked_boss_3d_meshes: false,
            dugu_slots: [ActiveBossBurstSlot::default(); DUGU_NINE_BREAK_POOL_CAP],
            dugu_cursor: 0,
            burst_slots: [ActiveBossBurstSlot::default(); BOSS_SIGNATURE_BURST_POOL_CAP],
            burst_cursor: 0,
            prop_3d_slots: [ActiveBoss3dPropSlot::default(); BOSS_3D_PROP_POOL_CAP],
            prop_3d_cursor: 0,
            last_skill_id: u16::MAX,
            last_cancel_mult: 1,
            last_shatter_ticks: 0,
            last_trigger_tick: 0,
            last_choreo_transitions: 0,
            last_clash_sparks: 0,
            textures_bound: true,
            active_mandala_swords_rendered: 0,
            active_3d_props_rendered: 0,
            total_nine_break_flashes: 0,
            total_style_bursts_triggered: 0,
            total_3d_props_triggered: 0,
        };
        for (style, mv, expect_kind) in [
            (
                BossMartialStyleId::DuguJiujian,
                BossSkillMoveId::DuguFeintPoJian,
                Boss3dMeshKind::CalligraphicSlashRibbon,
            ),
            (
                WuxiaLegendBossId::LiuGuyun.martial_style(),
                BossSkillMoveId::HanshuangIceLanceFan,
                Boss3dMeshKind::FrostCrystalLance,
            ),
            (
                WuxiaLegendBossId::MurongQinglian.martial_style(),
                BossSkillMoveId::ChilianCoiledLashArc,
                Boss3dMeshKind::WhipDragonCoil,
            ),
            (
                WuxiaLegendBossId::NieBuTwinTempest.martial_style(),
                BossSkillMoveId::BawangMoltenFissure,
                Boss3dMeshKind::MoltenFissureRidge,
            ),
            (
                WuxiaLegendBossId::XiongZhenShanhe.martial_style(),
                BossSkillMoveId::BainiaoSpiralDrill,
                Boss3dMeshKind::SpearVortexHelix,
            ),
        ] {
            pool.prop_3d_slots = [ActiveBoss3dPropSlot::default(); BOSS_3D_PROP_POOL_CAP];
            let mut domain = BossPhaseDomainState::new_for_style(style, 3);
            domain.choreo.active_move = mv;
            domain.choreo.beat = BossChoreoBeat::ActiveStrikeBeat { idx: 0, total: 12 };
            let focus = LiveBossVfxFocus {
                style_id: style,
                pos: boss_pos,
                yaw_rad: 0.0,
                target_pos,
                phase: 2,
                windup_active: false,
                windup_progress: 0.0,
                domain,
            };
            emit_choreo_3d_props_for_focus(&mut pool, focus, descriptor_for_style(style), 1.0);
            let emitted: Vec<_> = pool
                .prop_3d_slots
                .iter()
                .filter(|s| s.active && s.mesh_kind == expect_kind)
                .collect();
            assert!(!emitted.is_empty(), "expected emitted {expect_kind:?}");
            for s in emitted {
                let d_boss = Vec2::new(s.origin.x - boss_pos.x, s.origin.z - boss_pos.z).length();
                assert!(
                    d_boss >= BOSS_VFX_ACTOR_CLEARANCE_M - 1e-3,
                    "{expect_kind:?} must clear boss capsule >= {BOSS_VFX_ACTOR_CLEARANCE_M} m (got {d_boss:.3} m)"
                );
                assert!(
                    s.max_alpha <= BOSS_VFX_MAX_TRANSLUCENT_ALPHA + 1e-4,
                    "{expect_kind:?} alpha must stay <= {BOSS_VFX_MAX_TRANSLUCENT_ALPHA} (got {:.2})",
                    s.max_alpha
                );
            }
        }

        // 2. All 64 Jiansheng Mandala swords clear boss torso/head (`>= 1.05 m`) and floor (`>= 1.24 m`)
        //    even during active Phase-3 SpiralConvergencePoJian volleys!
        let mut js_dom = BossPhaseDomainState::new_for_style(BossMartialStyleId::Jiansheng, 3);
        js_dom.on_phase_shift(3);
        js_dom.mandala_stage = MandalaStage::SpiralConvergencePoJian;
        js_dom.mandala_active_swords = 64;
        js_dom.choreo.beat = BossChoreoBeat::ActiveStrikeBeat { idx: 1, total: 8 };
        for wave in 1..=4u8 {
            js_dom.choreo.volley_wave_index = wave;
            let mut flat = 0u8;
            for (tier, spec) in jiansheng_mandala_ring_specs().iter().enumerate() {
                for ti in 0..spec.sword_count {
                    let (wpos, _, _) = compute_mandala_sword_pose(
                        flat,
                        tier as u8,
                        ti,
                        boss_pos,
                        0.0,
                        target_pos,
                        Some(Vec3::new(0.0, 2.2, 6.5)),
                        js_dom,
                        2.4,
                    )
                    .expect("mandala sword visible");
                    assert!(
                        wpos.y >= boss_pos.y + MANDALA_MIN_BLADE_Y_M - 1e-4,
                        "Mandala sword #{flat} (wave {wave}) dipped below floor clearance: y={:.3}",
                        wpos.y
                    );
                    if wpos.y < boss_pos.y + 2.45 {
                        let d_boss = Vec2::new(wpos.x - boss_pos.x, wpos.z - boss_pos.z).length();
                        assert!(
                            d_boss >= MANDALA_BOSS_TORSO_CLEARANCE_M - 1e-3,
                            "Mandala sword #{flat} (wave {wave}) pierced Jiansheng torso: d={d_boss:.3} m"
                        );
                    }
                    flat += 1;
                }
            }
        }

        // 3. Portrait beat suppresses live boss VFX focus completely!
        let mut sim = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        let js_idx = WuxiaLegendBossId::Jiansheng.index();
        sim.wuxia_gauntlet.bosses[js_idx].engaged = true;
        sim.wuxia_gauntlet.bosses[js_idx].hp = 1_500;
        sim.wuxia_gauntlet.bosses[js_idx].attack_cd_ticks =
            crate::showcase::BOSS_PORTRAIT_POSE_CD_THRESHOLD;
        assert!(
            resolve_live_boss_vfx_focus(&sim).is_none(),
            "Portrait boss beat must suppress all live boss VFX focus"
        );
    }
}
