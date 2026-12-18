//! Companions use the same HM08 characters as their named roles in the world.
//! Their simulation trail drives all root motion. The ring follows the actor.

use crate::{
    SimRes,
    actors::{Hm08AnimLibrary, Hm08Gait, build_ring_mesh, m, sim_yaw_rad},
    textures::ProceduralTextures,
};
use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_sim::{COMPANION_COUNT, CompanionId};
use jianghu_world::{SettlementScene, TOMB_FLOOR_Y_MM};

#[derive(Component)]
pub struct CompanionActorVis {
    pub idx: usize,
    pub archetype: usize,
    pub player: Option<Entity>,
    gait: usize,
    pace: f32,
    facing: bool,
}

#[derive(Component)]
pub struct CompanionComboAuraVis {
    pub idx: usize,
}

/// Spawns the 3 named Song companion actors and the 2 sculpted M89 companion relic props at iconic sites.
pub fn spawn_m89_companions_and_relics(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    scene: &SettlementScene,
) {
    // The market display is part of the shared street plan.
    for (asset, x, z, yaw, altitude) in [
        (&tex.glb_m89_guqin_zither_prop, 19.8, 31.6, -0.45, 30_000),
        (
            &tex.glb_m89_iron_chain_hook_weapon,
            -647.2,
            -3_902.5,
            0.25,
            45_000,
        ),
    ] {
        let y = m(scene
            .terrain_height_at((x * 1000.) as i32, (z * 1000.) as i32, altitude)
            .0);
        commands.spawn((
            WorldAssetRoot(asset.clone()),
            Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::Visible,
        ));
    }
    let ring_mesh = meshes.add(build_ring_mesh(0.76, 1.0, 32));
    let aura_colors = [
        (
            Color::srgba(0.24, 0.96, 0.82, 0.85),
            LinearRgba::new(0.45, 2.8, 2.3, 1.0),
        ),
        (
            Color::srgba(0.96, 0.82, 0.34, 0.85),
            LinearRgba::new(2.8, 2.2, 0.65, 1.0),
        ),
        (
            Color::srgba(0.98, 0.42, 0.20, 0.85),
            LinearRgba::new(3.0, 1.1, 0.40, 1.0),
        ),
    ];

    for (idx, &(tint, glow)) in aura_colors.iter().enumerate().take(COMPANION_COUNT) {
        let id = CompanionId::from_u8(idx as u8);
        let aura_mat = materials.add(StandardMaterial {
            base_color: tint,
            emissive: glow,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        });
        let (asset, archetype) = match id {
            CompanionId::LinWan => (&tex.glb_m38_heroine_linwan, 0),
            CompanionId::SuShusheng => (&tex.glb_m38_scholar_su, 1),
            CompanionId::ZhanButou => (&tex.glb_m38_constable_zhan, 3),
        };
        commands
            .spawn((
                CompanionActorVis {
                    idx,
                    archetype,
                    player: None,
                    gait: 0,
                    pace: 0.,
                    facing: false,
                },
                WorldAssetRoot(asset.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .with_children(|p| {
                // Luminous Co-op Combo Martial Resonance Ring at companion feet
                p.spawn((
                    CompanionComboAuraVis { idx },
                    Mesh3d(ring_mesh.clone()),
                    MeshMaterial3d(aura_mat),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::splat(1.2)),
                    Visibility::Hidden,
                ));
            });
    }
}

// At 30 Hz a frame includes two accepted moves. The final 60 Hz
// velocity alone may describe only the second half of a sharp turn or
// a slide. Use the same displacement as the feet, even on a duplicate
// frame. First sight and a region jump start from the new velocity.
fn pace(motion: Option<Vec2>, dt: f32, previous: f32, latest: f32) -> f32 {
    let Some(delta) = motion else { return latest };
    if dt <= 0. {
        return previous;
    }
    let mean = delta.length() / dt;
    if mean > 12. { latest } else { mean }
}

/// Synchronizes the 3 companion visual transforms & co-op combo resonance auras with `SimWorld::companion_squad`.
#[allow(clippy::too_many_arguments)]
pub fn sync_m89_companions_and_auras(
    sim_res: Res<SimRes>,
    mut commands: Commands,
    dt: Res<crate::FrameSimDelta>,
    library: Res<Hm08AnimLibrary>,
    children: Query<&Children>,
    mut players: Query<(&mut AnimationPlayer, Option<&mut AnimationTransitions>)>,
    mut actor_q: Query<(
        Entity,
        &mut CompanionActorVis,
        &mut Transform,
        &mut Visibility,
    )>,
    mut aura_q: Query<
        (&CompanionComboAuraVis, &mut Transform, &mut Visibility),
        Without<CompanionActorVis>,
    >,
) {
    let sim = &sim_res.0;
    let squad = &sim.companion_squad;
    let in_tomb = sim.active_tomb.active_inside;

    for (root, mut vis_c, mut tf, mut vis) in &mut actor_q {
        let Some(member) = squad.members.get(vis_c.idx) else {
            continue;
        };
        if !member.recruited {
            *vis = Visibility::Hidden;
            vis_c.facing = false;
            continue;
        }
        *vis = Visibility::Inherited;
        let wx = m(member.x_mm);
        let wz = m(member.z_mm);
        let ground_y = if in_tomb {
            m(TOMB_FLOOR_Y_MM)
        } else {
            m(sim
                .scene
                .terrain_height_at(member.x_mm, member.z_mm, 45_000)
                .0)
        };
        let motion = vis_c
            .facing
            .then(|| Vec2::new(wx, wz) - tf.translation.xz());
        let speed = pace(
            motion,
            dt.seconds,
            vis_c.pace,
            m(member.vx_mm).hypot(m(member.vz_mm)),
        );
        vis_c.pace = speed;
        tf.translation = Vec3::new(wx, ground_y, wz);
        let facing =
            Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 + sim_yaw_rad(member.yaw_u16));
        tf.rotation = if vis_c.facing {
            tf.rotation
                .slerp(facing, 1.0 - (-14.0 * dt.seconds.max(0.0)).exp())
        } else {
            facing
        };
        vis_c.facing = true;

        // Resolve the animation controller once. A scene reload invalidates the
        // cached generational entity and triggers a new lookup.
        let Some(pe) = vis_c.player.filter(|&e| players.contains(e)).or_else(|| {
            children
                .iter_descendants(root)
                .find(|&e| players.contains(e))
        }) else {
            continue;
        };
        vis_c.player = Some(pe);
        let Ok((mut player, transitions)) = players.get_mut(pe) else {
            continue;
        };
        let ai = vis_c.archetype;
        let (gait, rate) =
            if library.runs[ai].is_some() && speed > if vis_c.gait == 2 { 2.05 } else { 2.45 } {
                (2, (speed / [1.84, 2.04, 2.0, 2.10][ai]).clamp(0.76, 2.20))
            } else if speed > 0.09 {
                (1, (speed / [1.19, 1.27, 1.24, 1.33][ai]).clamp(0.32, 1.65))
            } else {
                (0, 0.93 + 0.035 * vis_c.idx as f32)
            };
        vis_c.gait = gait;
        let node = if gait == 2 {
            library.runs[ai].unwrap_or(library.nodes[ai][1])
        } else {
            library.nodes[ai][gait]
        };
        if let Some(mut tr) = transitions {
            if tr.get_main_animation() != Some(node) || !player.is_playing_animation(node) {
                let seek = Hm08Gait::for_actor(&library, ai).match_step(&player, &tr, node);
                let next = tr.play(&mut player, node, std::time::Duration::from_millis(200));
                next.repeat();
                if let Some(t) = seek {
                    next.set_seek_time(t);
                }
            }
            if let Some(active) = player.animation_mut(node) {
                active.set_speed(rate);
            }
        } else {
            let mut tr = AnimationTransitions::new();
            tr.play(&mut player, node, std::time::Duration::ZERO)
                .repeat()
                .set_speed(rate)
                .set_seek_time(0.3 * vis_c.idx as f32);
            commands.entity(pe).insert((
                AnimationGraphHandle(library.graphs[ai].clone()),
                tr,
                Hm08Gait::for_actor(&library, ai),
                crate::actors::footing::LakeFeet::actor(root),
            ));
        }
    }

    for (aura_c, mut tf, mut vis) in &mut aura_q {
        let Some(member) = squad.members.get(aura_c.idx) else {
            continue;
        };
        if !member.recruited || member.active_combo_ticks == 0 {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        let prog = 1.0 - (f32::from(member.active_combo_ticks) / 48.0).clamp(0.0, 1.0);
        let r = 1.15 + prog * 2.45;
        tf.scale = Vec3::new(r, 1.0, r);
        tf.rotation = Quat::from_rotation_y(prog * std::f32::consts::TAU * 1.5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn linan_cadence_uses_the_complete_render_step_through_a_deflection() {
        let dt = 1. / 30.;
        // A 40 mm two-tick advance with a 2.5 m/s final tick is a walk.
        let speed = pace(Some(Vec2::new(0.024, 0.032)), dt, 0., 2.5);
        assert!((speed - 1.2).abs() < 0.0001);
        assert_eq!(pace(Some(Vec2::ZERO), 0., speed, 0.), speed);
        assert_eq!(pace(Some(Vec2::ZERO), dt, speed, 2.5), 0.);
        assert_eq!(pace(None, dt, 0., 1.5), 1.5);
        assert_eq!(pace(Some(Vec2::X * 50.), dt, speed, 0.), 0.);
    }
}
