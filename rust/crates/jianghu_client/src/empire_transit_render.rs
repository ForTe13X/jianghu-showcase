//! M72 Dynamic Region-Scoped Imperial Convoy Renderer (`大宋万里水陆漕运商旅网`).
//!
//! Spawns live 3D Grand Canal Grain Barges (`大宋官漕粮船`), Bactrian Silk-Road Camel Trains
//! (`丝路双峰骆驼商队`, 2 camels in file!), Northern Song Covered Tribute Ox-Carts (`官驿辎重车`),
//! and Maritime Silk-Road *Dhow*/*Fuchuan* vessels ONLY inside dynamically streamed macro-regions
//! (`RegionEntityScope`), so M71's strict `<= 3` GPU macro-region eviction cleans them automatically
//! with zero VRAM leaks!

use bevy::prelude::*;
use jianghu_sim::{SimWorld, TransitVisualKind};
use jianghu_world::WorldRegionId;
use std::f32::consts::TAU;

use crate::{
    SimRes,
    actors::Hm08AnimLibrary,
    textures::ProceduralTextures,
    world_render::{OverworldGroundSlab, RegionEntityScope},
};

/// M74 Playable Real-Time Convoy Ambush Raider visual pool (3 skinned HM08 armored raiders).
#[derive(Component)]
pub struct ConvoyAmbushRaiderVis {
    pub raider_idx: usize,
    pub archetype: usize,
    pub anim_bound: bool,
    pub last_moving: bool,
}

#[derive(Component)]
pub struct ImperialConvoyVis {
    pub convoy_id: usize,
    /// `0` = lead vessel/cart/camel, `1` = trailing companion camel (`3.6 m` behind along heading).
    pub follower_idx: u8,
}

/// Called by `MacroRegionStreamer` whenever a continent macro-region (`R14–R21`) spawns on demand.
/// Every convoy entity is tagged with `RegionEntityScope(target)` for automatic LRU GPU eviction.
pub fn spawn_region_imperial_convoys(
    target: WorldRegionId,
    commands: &mut Commands,
    tex: &ProceduralTextures,
    sim: &SimWorld,
) {
    for (idx, c) in sim.empire_transit.convoys.iter().enumerate() {
        if c.anchor_region != target {
            continue;
        }
        let (glb, scale, followers): (Handle<WorldAsset>, f32, u8) = match c.visual {
            TransitVisualKind::GrainBarge => (tex.glb_m72_grand_canal_grain_barge.clone(), 0.92, 1),
            TransitVisualKind::CamelCaravan => {
                (tex.glb_m72_silk_road_camel_caravan.clone(), 1.04, 2)
            }
            TransitVisualKind::ImperialOxCart => (tex.glb_m72_imperial_ox_cart.clone(), 1.00, 1),
            TransitVisualKind::ArabDhow => (tex.glb_m71_arab_dhow_ship.clone(), 0.94, 1),
            TransitVisualKind::SongFuchuan => (tex.glb_m56_fuchuan_junk.clone(), 0.78, 1),
        };
        let x = c.local_x_mm as f32 * 0.001;
        let y = c.lane_y_mm as f32 * 0.001;
        let z = c.local_z_mm as f32 * 0.001;
        let yaw_rad = (f32::from(c.local_yaw_u16) / 65_536.0) * TAU;

        for f_idx in 0..followers {
            let trail = f32::from(f_idx) * 3.6;
            let fx = x - yaw_rad.cos() * trail;
            let fz = z - yaw_rad.sin() * trail;
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(target),
                ImperialConvoyVis {
                    convoy_id: idx,
                    follower_idx: f_idx,
                },
                WorldAssetRoot(glb.clone()),
                Transform::from_xyz(fx, y, fz)
                    .with_rotation(Quat::from_rotation_y(-yaw_rad))
                    .with_scale(Vec3::splat(scale)),
            ));
        }
    }
}

/// Computes a waterborne vessel's world rotation by applying hydrostatic `(roll_rad, pitch_rad)`
/// in the vessel's heading frame (`+X` forward, `+Z` starboard) BEFORE its static mesh-axis
/// alignment `model_yaw_offset` (e.g. `SongFuchuan`'s `+FRAC_PI_2`), ensuring positive pitch always
/// lifts the bow and positive roll always banks port-up for every ship mesh regardless of export axis.
#[inline]
pub fn compute_waterborne_vessel_rotation(
    yaw_rad: f32,
    model_yaw_offset: f32,
    pitch_rad: f32,
    roll_rad: f32,
) -> Quat {
    Quat::from_rotation_y(-yaw_rad)
        * Quat::from_euler(EulerRot::XYZ, roll_rad, 0.0, pitch_rad)
        * Quat::from_rotation_y(model_yaw_offset)
}

/// Synchronizes every resident imperial convoy entity with deterministic `SimWorld.empire_transit`
/// positions, applying 4-pontoon Archimedean hydrostatic heave/pitch/roll to Grand Canal barges &
/// maritime ships and smooth stride gait/axle sway to Silk-Road camel trains & tribute ox-carts.
pub fn sync_empire_transit_convoys(
    sim_res: Res<SimRes>,
    mut q: Query<(&ImperialConvoyVis, &mut Transform)>,
) {
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    let swell_mul = if sim.weather.regime == jianghu_sim::WeatherRegime::MonsoonSquall {
        1.65
    } else {
        1.0
    };

    for (vis, mut tf) in &mut q {
        let Some(c) = sim.empire_transit.convoys.get(vis.convoy_id) else {
            continue;
        };
        let yaw_rad = (f32::from(c.local_yaw_u16) / 65_536.0) * TAU;
        let trail = f32::from(vis.follower_idx) * 3.6;
        let x = c.local_x_mm as f32 * 0.001 - yaw_rad.cos() * trail;
        let z = c.local_z_mm as f32 * 0.001 - yaw_rad.sin() * trail;
        let base_y = c.lane_y_mm as f32 * 0.001;
        let ph =
            (f32::from(c.motion_phase_u16) / 65_536.0) * TAU + f32::from(vis.follower_idx) * 1.9;

        if c.mode.is_waterborne() {
            // 4-pontoon Archimedean hydrostatic wave sampling for realistic barge & vessel heave/pitch/roll
            let sample_wave = |wx: f32, wz: f32| -> f32 {
                let w1 = (t * 1.35 + wx * 0.24 + wz * 0.18 + ph * 0.25).sin() * 0.048;
                let w2 = (t * 2.15 - wx * 0.31 + wz * 0.29).cos() * 0.024;
                (w1 + w2) * swell_mul
            };
            let fwd_x = yaw_rad.cos();
            let fwd_z = yaw_rad.sin();
            let rgt_x = -fwd_z;
            let rgt_z = fwd_x;
            let h_bow = sample_wave(x + fwd_x * 3.8, z + fwd_z * 3.8);
            let h_stern = sample_wave(x - fwd_x * 3.8, z - fwd_z * 3.8);
            let h_port = sample_wave(x + rgt_x * 1.3, z + rgt_z * 1.3);
            let h_stbd = sample_wave(x - rgt_x * 1.3, z - rgt_z * 1.3);
            let heave = 0.25 * (h_bow + h_stern + h_port + h_stbd);
            let pitch = ((h_bow - h_stern) / 7.6).clamp(-0.08, 0.08);
            let roll = ((h_port - h_stbd) / 2.6).clamp(-0.09, 0.09);

            let draft = match c.visual {
                TransitVisualKind::GrainBarge => -0.24,
                TransitVisualKind::ArabDhow => -0.28,
                TransitVisualKind::SongFuchuan => -0.08,
                _ => 0.0,
            };
            // `glb_m72_grand_canal_grain_barge` faces +X; `glb_m71_arab_dhow_ship` & `fuchuan` face +X/+Z respectively
            let model_yaw_offset = match c.visual {
                TransitVisualKind::ArabDhow => 0.0,
                TransitVisualKind::SongFuchuan => std::f32::consts::FRAC_PI_2,
                _ => 0.0,
            };
            tf.translation = Vec3::new(x, base_y + draft + heave, z);
            tf.rotation =
                compute_waterborne_vessel_rotation(yaw_rad, model_yaw_offset, pitch, roll);
        } else {
            // Smooth desert camel pacing gait or timber cart rolling axle bounce
            let bob = (ph * 2.0).sin().abs()
                * if c.visual == TransitVisualKind::CamelCaravan {
                    0.042
                } else {
                    0.018
                };
            let sway = (ph).sin()
                * if c.visual == TransitVisualKind::CamelCaravan {
                    0.035
                } else {
                    0.014
                };
            tf.translation = Vec3::new(x, base_y + 0.02 + bob, z);
            tf.rotation = Quat::from_rotation_y(-yaw_rad) * Quat::from_rotation_x(sway);
        }
    }
}

/// M74: Spawns the reusable 3-raider skinned HM08 combatant pool (hidden when no ambush is active).
pub fn spawn_convoy_ambush_raiders(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
) {
    let ring_mesh = meshes.add(Annulus::new(0.58, 0.78));
    let ring_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.92, 0.16, 0.12, 0.72),
        emissive: LinearRgba::new(2.2, 0.25, 0.18, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    for idx in 0..3usize {
        let (glb, archetype, scale) = if idx == 0 {
            (tex.glb_m38_warlord_hu.clone(), 4usize, 1.04f32)
        } else {
            (tex.glb_m38_constable_zhan.clone(), 3usize, 0.98f32)
        };
        commands
            .spawn((
                OverworldGroundSlab,
                ConvoyAmbushRaiderVis {
                    raider_idx: idx,
                    archetype,
                    anim_bound: false,
                    last_moving: false,
                },
                WorldAssetRoot(glb),
                Transform::from_xyz(0.0, -40.0, 0.0).with_scale(Vec3::splat(scale)),
                Visibility::Hidden,
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh3d(ring_mesh.clone()),
                    MeshMaterial3d(ring_mat.clone()),
                    Transform::from_xyz(0.0, 0.06, 0.0)
                        .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
                ));
            });
    }
}

/// M74: Synchronizes live skinned HM08 Convoy Ambush Raiders with `SimWorld.empire_transit.active_ambush`
/// (real skeletal Idle/Walk clips, zero bind pose, knockback hit-jolt & clean visibility toggling).
pub fn sync_convoy_ambush_raiders(
    mut commands: Commands,
    sim_res: Res<SimRes>,
    hm08_lib: Option<Res<Hm08AnimLibrary>>,
    children_q: Query<&Children>,
    mut anim_q: Query<(&mut AnimationPlayer, Option<&mut AnimationTransitions>)>,
    mut q: Query<(
        Entity,
        &mut ConvoyAmbushRaiderVis,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    let active_amb = sim_res.0.empire_transit.active_ambush.as_ref();
    for (root_e, mut vis, mut tf, mut visibility) in &mut q {
        let Some(r) = active_amb
            .and_then(|a| a.raiders.get(vis.raider_idx))
            .filter(|r| r.alive)
        else {
            *visibility = Visibility::Hidden;
            continue;
        };
        *visibility = Visibility::Visible;
        let x = r.x_mm as f32 * 0.001;
        let y = r.y_mm as f32 * 0.001;
        let z = r.z_mm as f32 * 0.001;
        let yaw = (f32::from(r.yaw_u16) / 65_536.0) * TAU;
        let hit_jolt = if r.hit_flash > 0 {
            (r.hit_flash as f32 * 0.025).sin() * 0.14
        } else {
            0.0
        };
        tf.translation = Vec3::new(x, y + 0.01, z);
        tf.rotation = Quat::from_rotation_y(-yaw) * Quat::from_rotation_x(hit_jolt);

        let Some(lib) = hm08_lib.as_ref() else {
            continue;
        };
        let moving = r.attack_cd > 6 || r.hit_flash == 0;
        if !vis.anim_bound || moving != vis.last_moving {
            let clip_idx = if moving { 1 } else { 0 };
            let graph_h = &lib.graphs[vis.archetype];
            let node = lib.nodes[vis.archetype][clip_idx];
            for desc in children_q.iter_descendants(root_e) {
                if let Ok((mut player, transitions_opt)) = anim_q.get_mut(desc) {
                    match transitions_opt {
                        None => {
                            let mut tr = AnimationTransitions::new();
                            tr.play(&mut player, node, std::time::Duration::ZERO)
                                .repeat()
                                .seek_to((vis.raider_idx as f32 * 0.45) % 1.6);
                            commands
                                .entity(desc)
                                .insert((AnimationGraphHandle(graph_h.clone()), tr));
                        }
                        Some(mut tr) => {
                            if !player.is_playing_animation(node) {
                                tr.play(&mut player, node, std::time::Duration::from_millis(140))
                                    .repeat();
                            }
                        }
                    }
                    vis.anim_bound = true;
                    vis.last_moving = moving;
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t4_fuchuan_hydrostatic_pitch_and_roll_match_grain_barge_world_axes() {
        let yaw = 0.42_f32;
        let pitch = 0.07_f32;
        let roll = 0.06_f32;

        // GrainBarge bow faces local +X (`model_yaw_offset = 0.0`);
        // SongFuchuan bow faces local +Z (`model_yaw_offset = +FRAC_PI_2`, since Ry(+PI/2)*Z = +X).
        let barge_rot = compute_waterborne_vessel_rotation(yaw, 0.0, pitch, 0.0);
        let fuchuan_rot =
            compute_waterborne_vessel_rotation(yaw, std::f32::consts::FRAC_PI_2, pitch, 0.0);

        let barge_bow = barge_rot * Vec3::X;
        let fuchuan_bow = fuchuan_rot * Vec3::Z;
        assert!(
            barge_bow.y > 0.05 && (barge_bow - fuchuan_bow).length() < 1e-5,
            "positive pitch must lift SongFuchuan bow identically to GrainBarge: barge={barge_bow:?} fuchuan={fuchuan_bow:?}"
        );

        // Starboard vector: for GrainBarge (+X fwd), starboard is +Z; for SongFuchuan (+Z fwd),
        // Ry(+PI/2)*(-X) = +Z, so starboard is local -X. Both must bank identically on roll.
        let barge_roll_rot = compute_waterborne_vessel_rotation(yaw, 0.0, 0.0, roll);
        let fuchuan_roll_rot =
            compute_waterborne_vessel_rotation(yaw, std::f32::consts::FRAC_PI_2, 0.0, roll);
        let barge_stbd = barge_roll_rot * Vec3::Z;
        let fuchuan_stbd = fuchuan_roll_rot * Vec3::NEG_X;
        assert!(
            (barge_stbd - fuchuan_stbd).length() < 1e-5 && barge_stbd.y.abs() > 0.04,
            "positive roll must bank SongFuchuan identically to GrainBarge: barge={barge_stbd:?} fuchuan={fuchuan_stbd:?}"
        );
    }
}
