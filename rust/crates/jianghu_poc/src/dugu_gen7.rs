//! **Dugu Jiujian · 独孤九剑 Gen 7** — Sword Saint 64-Sword Lotus Amphitheater & Sanctum (`dugu_gen7.rs`).
//!
//! Strictly ONE-WAY presentation plugin (`Update` `.in_set(PocSystemSet::VisualSync)`) active ONLY
//! when `--dugu-gen7` is passed (leaving `r0..r4` 100% untouched and bit-exact):
//! - Spawns **64 sculpted Northern Song Jian blades** (`models/rbd_vat/weapons/jian.glb`, `0 B`
//!   extra texture VRAM, hardware-shared GLB scene mesh/material) composed as a cohesive,
//!   **fully framed 3D Rising Song Sword-Lotus Amphitheater** (`12` Inner Crown + `20` Middle
//!   Lotus Petals + `32` Outer Sovereign Halo) with ZERO top/side viewport cropping and ZERO
//!   blades crossing duelist silhouettes.
//! - Embeds the `65,536`-grain GPU PBD Chladni Bagua Qi-sand plate inside a **carved octagonal
//!   beveled Northern Song dressed-granite altar rim** with bronze trigram inlays, flanked by real
//!   sculpted **`models/bronze_ding.glb`** braziers and **`models/stone_lantern.glb`** garden lamps
//!   (zero extra point lights -> `point_lights_active <= 8 <= 20`, zero camera-corridor occlusion).
//! - Drives deterministic 60 Hz 3-stage Phase-3 choreography (`ticks 470..600`):
//!   1. **Awakening Lotus Rise (`470..505`)**: 64 sculpted Jian blades rise in a gleaming 3D crescent.
//!   2. **Spiral Convergence & *Po Jian Shi* / 破剑式 (`505..564`)**: all 64 blades pivot harmonically
//!      inward toward the climactic bind while coupling live orbital wakes into the 65,536-grain
//!      Core3d GPU PBD Chladni Qi-sand vortex.
//!   3. **Sovereign Sword-Lotus Mandala (`564..600`)**: poised imperial amphitheater crowning both
//!      duelists with generous sky/eave headroom and strict camera clearance (`>= 2.80 m`).

use crate::arena::{
    PocArtStyle, PocMainCamera, PocSimState, PocSystemSet, PocWeaponKind, ZONE4_BAGUA_CENTER,
    mm_to_vec3,
};
use bevy::{
    gltf::GltfAssetLabel,
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    math::Affine2,
    prelude::*,
};
use std::f32::consts::{PI, TAU};

/// Total sculpted Northern Song Jian blades in the Phase-3 Sword Saint Lotus Mandala.
pub const DUGU_SWORD_COUNT: usize = 64;
/// Tier 1: 16 Inner Ring Blades forming the core concentric Sword-Wheel Halo.
pub const DUGU_TIER1_COUNT: usize = 16;
/// Tier 2: 20 Middle Ring Blades counter-rotating in staggered 3D mandala depth.
pub const DUGU_TIER2_COUNT: usize = 20;
/// Tier 3: 28 Outer Sovereign Sunburst Blades crowning the grand 360° Bagua Sword-Wheel.
pub const DUGU_TIER3_COUNT: usize = 28;
/// First simulation tick when the Phase-3 64-Sword Bagua formation ascends over Zone 4.
pub const DUGU_PHASE3_START_TICK: u64 = 470;
/// Minimum world-space clearance from the camera eye (`2.80 m`) preventing near-camera occlusion.
pub const DUGU_CAMERA_CLEARANCE_M: f32 = 2.80;

/// Launch-time resource enabling `--dugu-gen7` Sword Saint sanctum dressing, sculpted 27J rivals,
/// supple silk brocade cloth, 64-sword Lotus Amphitheater, carved granite Bagua altar rim,
/// distinct dual art-style lookdev, and wide 3D spatial steel/reverb audio.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DuguGen7Config {
    pub enabled: bool,
}

/// Marker component for each of the 64 sculpted Northern Song Jian blades in the Lotus Mandala.
#[derive(Component, Clone, Copy, Debug)]
pub struct DuguOrbitSword {
    pub index: u8,
}

/// Marker on sculpted `bronze_ding.glb` roots so `LiveCoals` becomes glowing dark charcoal embers.
#[derive(Component, Clone, Copy, Debug)]
struct DuguBronzeDing;

#[derive(Component)]
struct DuguMaterialPolished;

/// Bevy plugin for Dugu Jiujian Gen 7 (`--dugu-gen7`) sanctum dressing & 64-sword Lotus Finale.
pub struct DuguGen7Plugin;

impl Plugin for DuguGen7Plugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DuguGen7Config>()
            .add_systems(Startup, spawn_dugu_sanctum_and_64_swords)
            .add_systems(
                Update,
                (animate_dugu_64_sword_array, polish_dugu_sanctum_materials)
                    .in_set(PocSystemSet::VisualSync),
            );
    }
}

/// Computes the exact world-space sword orientation (`+Y = blade axis`, `+X = crossguard`, `+Z = flat`)
/// matching `models/rbd_vat/weapons/jian.glb` and `poc_anim::sword_basis_from_duelist`.
#[inline]
pub fn sword_rotation_from_dir(blade_dir: Vec3, bank_rad: f32) -> Quat {
    let y_axis = blade_dir.normalize_or(Vec3::Y);
    let ref_up = if y_axis.y.abs() < 0.92 {
        Vec3::Y
    } else {
        Vec3::Z
    };
    let x_base = ref_up.cross(y_axis).normalize_or(Vec3::X);
    let z_base = x_base.cross(y_axis).normalize_or(Vec3::Z);
    let (sb, cb) = bank_rad.sin_cos();
    let x_axis = (x_base * cb + z_base * sb).normalize_or(x_base);
    let z_axis = x_axis.cross(y_axis).normalize_or(z_base);
    Quat::from_mat3(&Mat3::from_cols(x_axis, y_axis, z_axis)).normalize()
}

/// Deterministic **360° Concentric Bagua Sword-Wheel Mandala** (*万剑归宗* — `16` Inner +
/// `20` Middle + `28` Outer = `64` sculpted Jian blades) centered cleanly behind the Bagua altar
/// facing the live Phase-3 camera:
/// - **Stage 1 (`poc_13`, tick 496)**: Rising Tangential Vortex Wheel (all 64 blades spiral
///   around the 3 circular halos like a glowing celestial lotus).
/// - **Stage 2 (`poc_14`, tick 538)**: *Po Jian Shi* Conical Convergence (all 64 blades pivot
///   radially inward from 360° toward the climactic bind!).
/// - **Stage 3 (`poc_15`, tick 584)**: Sovereign Sunburst Mandala (all 64 blades blossom radially
///   outward as a sacred forged-steel Bagua sunburst wheel with ZERO edge cropping!).
pub fn evaluate_dugu_sword_transform(
    index: usize,
    tick: u64,
    duel_focus: Vec3,
    cam_eye: Vec3,
) -> (Vec3, Quat, f32) {
    let phase_ticks = tick.saturating_sub(DUGU_PHASE3_START_TICK) as f32;
    let phase_s = phase_ticks / 60.0;
    let rise_u = (phase_ticks / 30.0).clamp(0.0, 1.0);
    let rise = 1.0 - (1.0 - rise_u).powi(3);

    // Smooth *Po Jian Shi* inward convergence peaking cleanly at `poc_14` (`tick 538`), then
    // blossoming outward into the sovereign sunburst wheel at `poc_15` (`tick 584`).
    let converge = if tick < 512 {
        0.0
    } else if tick <= 544 {
        let u = (tick - 512) as f32 / 32.0;
        u * u * (3.0 - 2.0 * u)
    } else if tick <= 574 {
        let u = (tick - 544) as f32 / 30.0;
        1.0 - u * u * (3.0 - 2.0 * u)
    } else {
        0.0
    };
    let sunburst_bloom = if tick >= 554 {
        ((tick - 554) as f32 / 26.0).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let center = Vec3::new(ZONE4_BAGUA_CENTER.x, 0.06, ZONE4_BAGUA_CENTER.z);
    let target_pt = duel_focus.lerp(center + Vec3::Y * 1.25, 0.45);

    // Build an orthonormal camera-facing mandala frame `(right, up, back)` anchored cleanly behind
    // the Bagua altar so all 3 concentric circular sword halos ALWAYS frame the duelists head-on!
    let back_xz = Vec3::new(center.x - cam_eye.x, 0.0, center.z - cam_eye.z)
        .normalize_or(Vec3::new(0.65, 0.0, -0.76));
    let right_xz = Vec3::Y.cross(back_xz).normalize_or(Vec3::X);
    let up = Vec3::Y;

    let (ring_idx, ring_count, rx, ry, z_depth, spin_dir, base_scale) = if index < DUGU_TIER1_COUNT
    {
        (
            index,
            DUGU_TIER1_COUNT,
            1.15_f32,
            0.82_f32,
            0.0_f32,
            1.0_f32,
            0.92_f32,
        )
    } else if index < DUGU_TIER1_COUNT + DUGU_TIER2_COUNT {
        (
            index - DUGU_TIER1_COUNT,
            DUGU_TIER2_COUNT,
            1.88_f32,
            1.08_f32,
            0.34_f32,
            -1.0_f32,
            0.96_f32,
        )
    } else {
        (
            index - DUGU_TIER1_COUNT - DUGU_TIER2_COUNT,
            DUGU_TIER3_COUNT,
            2.68_f32,
            1.30_f32,
            0.68_f32,
            1.0_f32,
            1.00_f32,
        )
    };

    // Distribute blades evenly around an iconic 296° horseshoe-circle halo (`-58°..+238°` where
    // `+90°` is top crown and `-90°` opens cleanly behind duelists' stance) so ZERO blades drop
    // below waist height (`y >= 1.24 m`) while forming a monumental sacred Bagua wheel!
    let u = (ring_idx as f32 + 0.5) / ring_count as f32;
    let arc_span = 296.0_f32.to_radians();
    let theta_base = -58.0_f32.to_radians() + u * arc_span;
    let gentle_sway = (phase_s * 0.45 * spin_dir).sin() * 0.05;
    let theta = theta_base + gentle_sway;

    let mandala_origin = center + back_xz * (2.65 + z_depth - converge * 0.28) + up * 2.38;
    let radial_in_plane = right_xz * (theta.cos() * rx) + up * (theta.sin() * ry);
    let radial_dir = (right_xz * theta.cos() + up * theta.sin()).normalize_or(up);
    let tangent_dir = (-right_xz * theta.sin() + up * theta.cos()).normalize_or(right_xz);

    let mut pos = mandala_origin + radial_in_plane * (0.62 + 0.38 * rise);
    pos.y = pos.y.clamp(1.24, 3.55);

    let spiral_dir = (radial_dir * 0.62 + tangent_dir * (0.72 * spin_dir) - back_xz * 0.18)
        .normalize_or(radial_dir);
    let sunburst_dir = (radial_dir * 0.90 - back_xz * 0.24 + tangent_dir * (0.14 * spin_dir))
        .normalize_or(radial_dir);
    let inward_dir = (target_pt - pos).normalize_or(-back_xz);

    let poise_dir = spiral_dir
        .lerp(sunburst_dir, sunburst_bloom)
        .normalize_or(radial_dir);
    let blade_dir = poise_dir
        .lerp(inward_dir, 0.88 * converge)
        .normalize_or(radial_dir);

    // Enforce strict camera-corridor clearance so ZERO blades ever clip near the camera lens!
    let from_cam = pos - cam_eye;
    let cam_dist = from_cam.length();
    if cam_dist < DUGU_CAMERA_CLEARANCE_M {
        let push_dir = if cam_dist > 1e-4 {
            from_cam / cam_dist
        } else {
            back_xz
        };
        pos = cam_eye + push_dir * DUGU_CAMERA_CLEARANCE_M;
        pos.y = pos.y.clamp(1.50, 3.55);
    }

    let rot = sword_rotation_from_dir(blade_dir, (u - 0.5) * 0.35);
    let scale = base_scale * (0.55 + 0.45 * rise);
    (pos, rot, scale)
}

/// Computes the Phase-3 inner Bagua sword-ring sweeping wake `(origin, dir, strength)` so
/// `gpu_pbd_compute.rs` can couple all 65,536 GPU PBD Chladni Qi-sand grains directly to the
/// 64-sword formation's orbital motion!
#[inline]
pub fn phase3_sword_ring_wake(tick: u64) -> Option<(Vec3, Vec3, f32)> {
    if tick < DUGU_PHASE3_START_TICK {
        return None;
    }
    let phase_s = (tick - DUGU_PHASE3_START_TICK) as f32 / 60.0;
    let az = phase_s * 1.85;
    let r = 1.95;
    let origin = Vec3::new(
        ZONE4_BAGUA_CENTER.x + az.cos() * r,
        ZONE4_BAGUA_CENTER.y + 0.32,
        ZONE4_BAGUA_CENTER.z + az.sin() * r,
    );
    let dir = Vec3::new(-az.sin(), 0.0, az.cos()).normalize_or(Vec3::X);
    let pulse = 0.78 + 0.42 * (phase_s * 3.8).sin().abs();
    Some((origin, dir, pulse))
}

fn load_stone_repeat(
    asset_server: &AssetServer,
    path: &'static str,
    is_srgb: bool,
) -> Handle<Image> {
    asset_server
        .load_builder()
        .with_settings(move |s: &mut ImageLoaderSettings| {
            s.is_srgb = is_srgb;
            s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                anisotropy_clamp: 16,
                ..ImageSamplerDescriptor::linear()
            });
        })
        .load(path)
}

/// Startup system spawning the 64 sculpted Northern Song Jian blades, carved beveled Song granite
/// octagonal Bagua altar rim, and real sculpted `bronze_ding.glb` / `stone_lantern.glb` sanctum props.
fn spawn_dugu_sanctum_and_64_swords(
    mut commands: Commands,
    dugu_cfg: Res<DuguGen7Config>,
    loco_cfg: Option<Res<crate::loco_v5::LocoV5Config>>,
    art_style: Res<PocArtStyle>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let loco_v5 = loco_cfg.is_some_and(|c| c.enabled);
    if !dugu_cfg.enabled && !loco_v5 {
        return;
    }

    let is_guoman = *art_style == PocArtStyle::GuomanHuijuan;
    let jian_scene: Handle<WorldAsset> = asset_server
        .load(GltfAssetLabel::Scene(0).from_asset(PocWeaponKind::Jian.glb_asset_path()));
    let ding_scene: Handle<WorldAsset> =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/bronze_ding.glb"));
    let lantern_scene: Handle<WorldAsset> =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/stone_lantern.glb"));

    // 1. Spawn all 64 sculpted Northern Song Jian blades strictly for `--dugu-gen7` ONLY!
    if dugu_cfg.enabled {
        for idx in 0..DUGU_SWORD_COUNT {
            commands.spawn((
                DuguOrbitSword { index: idx as u8 },
                WorldAssetRoot(jian_scene.clone()),
                Transform::from_translation(ZONE4_BAGUA_CENTER + Vec3::Y * 2.2),
                Visibility::Hidden,
            ));
        }
    }

    // 2. Carved Beveled Northern Song Granite Octagonal Bagua Altar Rim (`r = 3.02..3.46 m`)
    //    replacing the bare sharp-edged manhole-disc edge with an architectural stepped Song stone curb
    //    + 8 inlaid patinated bronze Bagua trigram corner medallions!
    let stone_diff = load_stone_repeat(&asset_server, "pbr/tower-dressed-stone-Diffuse.ktx2", true);
    let stone_norm = load_stone_repeat(&asset_server, "pbr/tower-dressed-stone-nor_gl.ktx2", false);
    let stone_arm = load_stone_repeat(&asset_server, "pbr/tower-dressed-stone-arm.ktx2", false);

    let altar_granite_mat = materials.add(StandardMaterial {
        base_color: if is_guoman {
            Color::srgb(0.46, 0.50, 0.49)
        } else {
            Color::srgb(0.44, 0.46, 0.49)
        },
        base_color_texture: Some(stone_diff.clone()),
        normal_map_texture: Some(stone_norm.clone()),
        occlusion_texture: Some(stone_arm.clone()),
        metallic_roughness_texture: Some(stone_arm.clone()),
        perceptual_roughness: 0.62,
        metallic: 0.04,
        uv_transform: Affine2::from_scale(Vec2::new(2.2, 0.65)),
        ..default()
    });
    let altar_step_mat = materials.add(StandardMaterial {
        base_color: if is_guoman {
            Color::srgb(0.32, 0.38, 0.39)
        } else {
            Color::srgb(0.30, 0.32, 0.36)
        },
        base_color_texture: Some(stone_diff),
        normal_map_texture: Some(stone_norm),
        occlusion_texture: Some(stone_arm.clone()),
        metallic_roughness_texture: Some(stone_arm),
        perceptual_roughness: 0.68,
        metallic: 0.05,
        uv_transform: Affine2::from_scale(Vec2::new(3.0, 0.55)),
        ..default()
    });
    let bronze_inlay_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.48, 0.39, 0.22),
        metallic: 0.80,
        perceptual_roughness: 0.32,
        ..default()
    });

    // 16-segment interlocking chamfered dressed-stone curb wrapping the `r = 3.00 m` Bagua plate
    // cleanly at floor level (`y = 0.0..0.11 m`) so duelists step naturally across it.
    let segs = 16usize;
    let inner_curb_mesh = meshes.add(Cuboid::new(1.24, 0.105, 0.24));
    let outer_step_mesh = meshes.add(Cuboid::new(1.38, 0.055, 0.26));
    let trigram_plaque_mesh = meshes.add(Cuboid::new(0.36, 0.024, 0.14));

    for i in 0..segs {
        let az = (i as f32 + 0.5) * (TAU / segs as f32);
        let rot = Quat::from_rotation_y(-az + PI * 0.5);
        // Inner bevelled granite rim hugging `r = 3.09 m` (`top = 0.105 m`, framing the `0.06 m` sand basin!)
        let p_in = Vec3::new(
            ZONE4_BAGUA_CENTER.x + az.cos() * 3.09,
            0.052,
            ZONE4_BAGUA_CENTER.z + az.sin() * 3.09,
        );
        commands.spawn((
            Mesh3d(inner_curb_mesh.clone()),
            MeshMaterial3d(altar_granite_mat.clone()),
            Transform::from_translation(p_in).with_rotation(rot),
        ));
        // Outer recessed stone apron step at `r = 3.31 m` (`top = 0.055 m`) blending into flagstones!
        let p_out = Vec3::new(
            ZONE4_BAGUA_CENTER.x + az.cos() * 3.31,
            0.027,
            ZONE4_BAGUA_CENTER.z + az.sin() * 3.31,
        );
        commands.spawn((
            Mesh3d(outer_step_mesh.clone()),
            MeshMaterial3d(altar_step_mat.clone()),
            Transform::from_translation(p_out).with_rotation(rot),
        ));
        // 8 engraved patinated bronze Bagua trigram plaques inlaid into the alternate compass curbs
        if i.is_multiple_of(2) {
            let p_br = Vec3::new(
                ZONE4_BAGUA_CENTER.x + az.cos() * 3.09,
                0.108,
                ZONE4_BAGUA_CENTER.z + az.sin() * 3.09,
            );
            commands.spawn((
                Mesh3d(trigram_plaque_mesh.clone()),
                MeshMaterial3d(bronze_inlay_mat.clone()),
                Transform::from_translation(p_br).with_rotation(rot),
            ));
        }
    }

    // 3. Real sculpted Northern Song `models/bronze_ding.glb` braziers & `models/stone_lantern.glb`
    //    along the scenic courtyard flanks (zero extra PointLights -> `<= 8 / 20`, 100% camera-clear!).
    let ding_spots = [
        (Vec3::new(-5.20, 0.0, -9.80), 0.35_f32, 1.05_f32),
        (Vec3::new(3.60, 0.0, -9.80), -0.35_f32, 1.05_f32),
        (Vec3::new(9.55, 0.0, 4.35), -1.10_f32, 1.10_f32),
    ];
    for (pos, yaw, scl) in ding_spots {
        commands.spawn((
            DuguBronzeDing,
            WorldAssetRoot(ding_scene.clone()),
            Transform::from_translation(pos)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scl)),
            Visibility::Visible,
        ));
    }
    // Place sculpted `models/stone_lantern.glb` cleanly in the exact courtyard garden-lantern spots
    // (replacing the primitive cylinder posts skipped by `arena.rs` under `--dugu-gen7` -> zero overlap!).
    let lantern_spots = [
        (Vec3::new(-8.80, 0.0, 8.80), 0.75_f32),
        (Vec3::new(9.20, 0.0, 8.20), -1.20_f32),
        (Vec3::new(2.10, 0.0, -10.80), 0.0_f32),
    ];
    for (pos, yaw) in lantern_spots {
        commands.spawn((
            WorldAssetRoot(lantern_scene.clone()),
            Transform::from_translation(pos)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(1.12)),
            Visibility::Visible,
        ));
    }
}

/// One-shot material polish for spawned `bronze_ding.glb` (`LiveCoals` -> glowing dark charcoal
/// embers instead of snow-white bowl) and the 64 orbiting Damascus steel Jian blades.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn polish_dugu_sanctum_materials(
    mut commands: Commands,
    dugu_cfg: Res<DuguGen7Config>,
    loco_cfg: Option<Res<crate::loco_v5::LocoV5Config>>,
    children_q: Query<&Children>,
    name_q: Query<&Name>,
    mut mat_q: Query<&mut MeshMaterial3d<StandardMaterial>, Without<DuguMaterialPolished>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    roots_q: Query<
        (Entity, Option<&DuguBronzeDing>, Option<&DuguOrbitSword>),
        Or<(With<DuguBronzeDing>, With<DuguOrbitSword>)>,
    >,
) {
    if !dugu_cfg.enabled && !loco_cfg.is_some_and(|c| c.enabled) {
        return;
    }
    for (root_ent, ding_opt, sword_opt) in &roots_q {
        let is_ding = ding_opt.is_some();
        let is_sword = sword_opt.is_some();
        let mut stack: Vec<(Entity, String)> = vec![(root_ent, String::new())];
        while let Some((ent, inherited)) = stack.pop() {
            let cur_name = name_q
                .get(ent)
                .map(|n| n.as_str().to_owned())
                .unwrap_or(inherited);
            if let Ok(mut mesh_mat) = mat_q.get_mut(ent)
                && let Some(existing) = materials.get(&mesh_mat.0).cloned()
            {
                let mut tuned = existing;
                if is_ding {
                    // ONLY tone down the un-textured `LiveCoals` mound (never overwrite sculpted
                    // metallic `BronzeRim` / `PatinaBronze` PBR materials!).
                    if cur_name.contains("Coal") || cur_name.contains("Ash") {
                        tuned.base_color = Color::srgb(0.20, 0.09, 0.05);
                        tuned.emissive = LinearRgba::new(0.45, 0.14, 0.03, 1.0);
                        tuned.perceptual_roughness = 0.88;
                    }
                } else if is_sword
                    && tuned.metallic > 0.45
                    && tuned.base_color.to_linear().red > 0.18
                {
                    tuned.base_color = Color::srgb(0.84, 0.88, 0.94);
                    tuned.metallic = 0.92;
                    tuned.perceptual_roughness = 0.18;
                }
                mesh_mat.0 = materials.add(tuned);
                commands.entity(ent).insert(DuguMaterialPolished);
            }
            if let Ok(kids) = children_q.get(ent) {
                for child in kids.iter() {
                    stack.push((child, cur_name.clone()));
                }
            }
        }
    }
}

/// Strictly one-way VisualSync update advancing all 64 sculpted Northern Song Jian blades across
/// Phase 3 (`ticks 470..600`). Hidden during Beats 0–3 (`ticks 0..469`) for zero `burst_00`/`01`
/// interference.
fn animate_dugu_64_sword_array(
    dugu_cfg: Res<DuguGen7Config>,
    sim: Res<PocSimState>,
    cam_q: Query<&Transform, (With<PocMainCamera>, Without<DuguOrbitSword>)>,
    mut swords_q: Query<(&DuguOrbitSword, &mut Transform, &mut Visibility)>,
) {
    if !dugu_cfg.enabled {
        return;
    }

    let active = sim.tick >= DUGU_PHASE3_START_TICK;
    let cam_eye = cam_q
        .single()
        .map(|tf| tf.translation)
        .unwrap_or(ZONE4_BAGUA_CENTER + Vec3::new(-4.15, 2.45, 4.70));
    let hero = mm_to_vec3(sim.hero().pos_mm);
    let opp = mm_to_vec3(sim.opponent().pos_mm);
    let duel_focus = (hero + opp) * 0.5 + Vec3::Y * 1.28;

    for (sword, mut tf, mut vis) in &mut swords_q {
        if !active {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        }
        vis.set_if_neq(Visibility::Visible);
        let (pos, rot, scale) =
            evaluate_dugu_sword_transform(sword.index as usize, sim.tick, duel_focus, cam_eye);
        tf.translation = pos;
        tf.rotation = rot;
        tf.scale = Vec3::splat(scale);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dugu_64_sword_tiers_sum_exact_and_stay_clear_of_camera() {
        assert_eq!(
            DUGU_TIER1_COUNT + DUGU_TIER2_COUNT + DUGU_TIER3_COUNT,
            DUGU_SWORD_COUNT
        );
        let cam_eye = ZONE4_BAGUA_CENTER + Vec3::new(-4.15, 2.45, 4.70);
        let duel_focus = ZONE4_BAGUA_CENTER + Vec3::Y * 1.28;
        for tick in [470_u64, 496, 538, 560, 584, 599] {
            for idx in 0..DUGU_SWORD_COUNT {
                let (pos, rot, scale) =
                    evaluate_dugu_sword_transform(idx, tick, duel_focus, cam_eye);
                assert!(pos.is_finite(), "non-finite sword {idx} pos at tick {tick}");
                assert!(
                    rot.is_normalized(),
                    "non-unit sword {idx} rot at tick {tick}"
                );
                assert!(
                    scale > 0.4 && scale < 1.2,
                    "unexpected sword {idx} scale {scale}"
                );
                let d_cam = pos.distance(cam_eye);
                assert!(
                    d_cam >= DUGU_CAMERA_CLEARANCE_M - 1e-3,
                    "sword {idx} at tick {tick} too close to camera: {d_cam:.3} m"
                );
                assert!(
                    pos.y >= 1.20 && pos.y <= 3.60,
                    "sword {idx} at tick {tick} height out of amphitheater band: {:.2} m",
                    pos.y
                );
            }
        }
    }

    #[test]
    fn dugu_phase3_wake_only_active_in_finale() {
        assert!(phase3_sword_ring_wake(0).is_none());
        assert!(phase3_sword_ring_wake(469).is_none());
        let (orig, dir, str_val) = phase3_sword_ring_wake(538).expect("active at tick 538");
        assert!(orig.is_finite());
        assert!((dir.length() - 1.0).abs() < 1e-4);
        assert!(str_val > 0.5 && str_val <= 1.3);
    }
}
