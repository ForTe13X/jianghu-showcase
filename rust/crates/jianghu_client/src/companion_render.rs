//! Companions use the same HM08 characters as their named roles in the world.
//! Their simulation trail drives all root motion. The ring follows the actor.

use crate::{
    SimRes,
    actors::{Hm08AnimLibrary, Hm08Gait, build_ring_mesh, m, sim_yaw_rad},
    textures::ProceduralTextures,
};
use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_sim::{COMPANION_COUNT, CompanionId};
use jianghu_world::SettlementScene;

#[derive(Component)]
pub struct CompanionActorVis {
    pub idx: usize,
    pub archetype: usize,
    pub player: Option<Entity>,
    pub umbrella: Option<Entity>,
    gait: usize,
    pace: f32,
    facing: bool,
}

#[derive(Component)]
pub struct CompanionComboAuraVis {
    pub idx: usize,
}

/// Wave-8 (`PARITY-4`): Sculpted Song oiled-paper rain umbrella socketed to a companion's `R_Hand`,
/// driven strictly by W8-6A's unified `SimWorld::companion_should_hold_umbrella(idx)`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompanionRainUmbrellaVis {
    pub idx: usize,
}

/// Wave-8 (`PARITY-4`): Unified companion umbrella visibility predicate delegating directly to
/// `SimWorld::companion_should_hold_umbrella(idx)` (`CharacterWeatherGear::should_hold_umbrella`).
#[inline]
#[must_use]
pub fn companion_umbrella_visible(sim: &jianghu_sim::SimWorld, idx: usize) -> bool {
    let Some(member) = sim.companion_squad.members.get(idx) else {
        return false;
    };
    member.recruited && member.active_combo_ticks == 0 && sim.companion_should_hold_umbrella(idx)
}

/// Serving-height bottom offset (`y_min` in meters) and trestle footprint for elevated M89/M90
/// tabletop relic GLBs that start above ground (matching `world_render/market.rs` joinery).
pub(crate) const GUQIN_ZITHER_SUPPORT_HEIGHT_M: f32 = 0.74;
pub(crate) const GUQIN_ZITHER_TRESTLE_HALF_XZ: (f32, f32) = (0.70, 0.30);
pub(crate) const CHAIN_HOOK_STAND_SUPPORT_HEIGHT_M: f32 = 0.07;
pub(crate) const CHAIN_HOOK_STAND_HALF_XZ: (f32, f32) = (0.50, 0.50);
pub(crate) const WOK_STAND_SUPPORT_HEIGHT_M: f32 = 0.38;
pub(crate) const WOK_STAND_TRESTLE_HALF_XZ: (f32, f32) = (0.66, 0.48);
pub(crate) const CELADON_TUREEN_SUPPORT_HEIGHT_M: f32 = 0.64;
pub(crate) const CELADON_TUREEN_TRESTLE_HALF_XZ: (f32, f32) = (0.54, 0.54);

/// Builds a grounded Northern Song timber trestle or stepped plinth mesh in local space
/// (`y in [0.0, support_height]`) so elevated serving-height relic GLBs rest flush on real joinery
/// at arbitrary world yaw angles without levitating.
pub(crate) fn build_relic_trestle_mesh(half_w: f32, half_d: f32, support_height: f32) -> Mesh {
    let h = support_height.max(0.02);
    let w = half_w.max(0.14);
    let d = half_d.max(0.14);
    let mut batch = crate::joinery::Batch::default();

    if h <= 0.12 {
        // Low stepped Song display plinth matching `market.rs` stand base (`y = 0.0 .. h`).
        let lower_h = h * 0.48;
        let upper_h = h - lower_h;
        batch.block(
            Vec3::new(0.0, lower_h * 0.5, 0.0),
            Vec3::new(2.0 * (w + 0.03), lower_h, 2.0 * (d + 0.03)),
        );
        batch.block(
            Vec3::new(0.0, lower_h + upper_h * 0.5, 0.0),
            Vec3::new(2.0 * w, upper_h, 2.0 * d),
        );
        return batch.mesh();
    }

    let slab_h = 0.064_f32.min(h * 0.35);
    let leg_top = h - slab_h;
    batch.block(
        Vec3::new(0.0, h - slab_h * 0.5, 0.0),
        Vec3::new(2.0 * w, slab_h, 2.0 * d),
    );

    let lx = (w - 0.078).max(0.08);
    let lz = (d - 0.065).max(0.08);
    let foot_h = 0.034_f32.min(leg_top * 0.20);
    let neck_h = 0.046_f32.min(leg_top * 0.30);
    let capital_h = (leg_top - 0.046).max(neck_h + 0.01).min(leg_top - 0.005);

    for dx in [-lx, lx] {
        for dz in [-lz, lz] {
            batch.post(
                Vec3::new(dx, 0.0, dz),
                &[
                    (0.0, 0.051),
                    (foot_h, 0.051),
                    (neck_h, 0.041),
                    (capital_h, 0.041),
                    (leg_top, 0.050),
                ],
            );
        }
    }

    let stretch_y = (h * 0.18).clamp(0.085, 0.140).min(leg_top - 0.05);
    for dx in [-lx, lx] {
        batch.block(
            Vec3::new(dx, stretch_y, 0.0),
            Vec3::new(0.052, 0.038, lz * 2.0),
        );
    }
    for dz in [-lz, lz] {
        batch.block(
            Vec3::new(0.0, stretch_y, dz),
            Vec3::new(lx * 2.0, 0.038, 0.048),
        );
    }

    let apron_h = (leg_top * 0.24)
        .clamp(0.048, 0.098)
        .min((leg_top - stretch_y - 0.03).max(0.03));
    let apron_y = leg_top - apron_h * 0.5;
    for dz in [-lz, lz] {
        batch.block(
            Vec3::new(0.0, apron_y, dz),
            Vec3::new(lx * 2.0, apron_h, 0.040),
        );
    }
    for dx in [-lx, lx] {
        batch.block(
            Vec3::new(dx, apron_y, 0.0),
            Vec3::new(0.040, apron_h, lz * 2.0),
        );
    }

    batch.mesh()
}

/// Spawns the 3 named Song companion actors and the 2 sculpted M89 companion relic props at iconic sites.
pub fn spawn_m89_companions_and_relics(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    scene: &SettlementScene,
) {
    let trestle_mat =
        tex.aged_wood
            .to_material(materials, Color::srgb(0.46, 0.30, 0.18), 0.72, 0.0);
    // The Qinghe market display is part of the shared street plan; outer relic sites receive
    // matching Northern Song timber trestles/plinths under their serving-height GLB origins.
    for (asset, x, z, yaw, altitude, half_xz, support_h) in [
        (
            &tex.glb_m89_guqin_zither_prop,
            19.8,
            31.6,
            -0.45,
            30_000,
            GUQIN_ZITHER_TRESTLE_HALF_XZ,
            GUQIN_ZITHER_SUPPORT_HEIGHT_M,
        ),
        (
            &tex.glb_m89_iron_chain_hook_weapon,
            -647.2,
            -3_902.5,
            0.25,
            45_000,
            CHAIN_HOOK_STAND_HALF_XZ,
            CHAIN_HOOK_STAND_SUPPORT_HEIGHT_M,
        ),
    ] {
        let y = m(scene
            .terrain_height_at((x * 1000.) as i32, (z * 1000.) as i32, altitude)
            .0);
        let xf = Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(yaw));
        commands.spawn((WorldAssetRoot(asset.clone()), xf, Visibility::Visible));
        let trestle_mesh = meshes.add(build_relic_trestle_mesh(half_xz.0, half_xz.1, support_h));
        commands.spawn((
            Mesh3d(trestle_mesh),
            MeshMaterial3d(trestle_mat.clone()),
            xf,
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
                    umbrella: None,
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

/// Synchronizes the 3 companion visual transforms, 3D elevation (`CompanionMember::y_mm`),
/// rain-umbrella hand-prop parity, & co-op combo resonance auras with `SimWorld::companion_squad`.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_m89_companions_and_auras(
    sim_res: Res<SimRes>,
    mut commands: Commands,
    dt: Res<crate::FrameSimDelta>,
    library: Res<Hm08AnimLibrary>,
    tex: Option<Res<ProceduralTextures>>,
    (names, children): (Query<&Name>, Query<&Children>),
    mut players: Query<(&mut AnimationPlayer, Option<&mut AnimationTransitions>)>,
    mut actor_q: Query<(
        Entity,
        &mut CompanionActorVis,
        &mut Transform,
        &mut Visibility,
    )>,
    mut aura_q: Query<
        (&CompanionComboAuraVis, &mut Transform, &mut Visibility),
        (
            Without<CompanionActorVis>,
            Without<CompanionRainUmbrellaVis>,
        ),
    >,
    mut umbrella_q: Query<
        (&CompanionRainUmbrellaVis, &mut Visibility),
        (Without<CompanionActorVis>, Without<CompanionComboAuraVis>),
    >,
) {
    let sim = &sim_res.0;
    let squad = &sim.companion_squad;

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
        let ground_y = resolve_companion_member_y_m(sim, member);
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

        // Wave-8 (`PARITY-4`): Socket sculpted Song oiled-paper rain umbrella onto `R_Hand` once
        // the HM08 skeleton loads, toggled strictly by `companion_umbrella_visible(sim, idx)`.
        if vis_c.umbrella.is_none_or(|ue| !umbrella_q.contains(ue))
            && let Some(ref tex_res) = tex
            && let Some(hand_e) = children
                .iter_descendants(root)
                .find(|&e| names.get(e).is_ok_and(|n| n.as_str() == "R_Hand"))
        {
            let umb_kind = crate::biomech_v11::SongHandPropKind::OiledPaperUmbrella;
            let umb_vis = if companion_umbrella_visible(sim, vis_c.idx) {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
            let ue = commands
                .spawn((
                    ChildOf(hand_e),
                    CompanionRainUmbrellaVis { idx: vis_c.idx },
                    WorldAssetRoot(tex_res.glb_m85_hand_props[umb_kind as usize].clone()),
                    umb_kind.hand_socket_transform(),
                    umb_vis,
                ))
                .id();
            vis_c.umbrella = Some(ue);
        }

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

    for (umb, mut vis) in &mut umbrella_q {
        *vis = if companion_umbrella_visible(sim, umb.idx) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

/// Wave-8 (`PARITY-4`): Resolves a `CompanionMember`'s true 3D standing elevation (`m`),
/// honoring subterranean M88 tomb / M106 outer crypt floors, indoor storeys & `清河酒楼` 2F stairs
/// (`member.floor_level > 0 || member.is_indoors` -> exact `member.y_mm`), and outdoor bridges/terraces!
#[inline]
pub(crate) fn resolve_companion_member_y_m(
    sim: &jianghu_sim::SimWorld,
    member: &jianghu_sim::CompanionMember,
) -> f32 {
    if let Some(floor_mm) = crate::actors::active_subterranean_floor_mm(sim) {
        return m(floor_mm);
    }
    if member.floor_level > 0 || member.is_indoors {
        return m(member.y_mm);
    }
    resolve_companion_ground_y_m(sim, member.x_mm, member.z_mm).max(m(member.y_mm))
}

/// Resolves companion standing floor elevation (`m`), tracking active M88 tomb (`-18.0 m`),
/// active M106 outer secret crypt (`crypt.floor_elev_mm`, e.g. `-5.0 m` in Jingdezhen), or
/// overworld terrain elevation.
#[inline]
pub(crate) fn resolve_companion_ground_y_m(
    sim: &jianghu_sim::SimWorld,
    x_mm: i32,
    z_mm: i32,
) -> f32 {
    if let Some(floor_mm) = crate::actors::active_subterranean_floor_mm(sim) {
        m(floor_mm)
    } else {
        m(sim.scene.terrain_height_at(x_mm, z_mm, 45_000).0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn mesh_y_bounds(mesh: &Mesh) -> (f32, f32) {
        let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("trestle mesh missing Float32x3 positions");
        };
        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for &[x, y, z] in pos {
            assert!(x.is_finite() && y.is_finite() && z.is_finite());
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        (min_y, max_y)
    }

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

    #[test]
    fn companion_relic_trestles_ground_at_zero_and_reach_exact_relic_bottom() {
        for (name, (hw, hd), h) in [
            (
                "guqin_zither",
                GUQIN_ZITHER_TRESTLE_HALF_XZ,
                GUQIN_ZITHER_SUPPORT_HEIGHT_M,
            ),
            (
                "chain_hook_stand",
                CHAIN_HOOK_STAND_HALF_XZ,
                CHAIN_HOOK_STAND_SUPPORT_HEIGHT_M,
            ),
        ] {
            let mesh = build_relic_trestle_mesh(hw, hd, h);
            let (min_y, max_y) = mesh_y_bounds(&mesh);
            assert!(
                min_y.abs() < 1e-4,
                "{name} trestle must rest flush on ground y=0, got min_y={min_y}"
            );
            assert!(
                (max_y - h).abs() < 1e-4,
                "{name} trestle top must reach {h} m, got max_y={max_y}"
            );
            assert!(
                mesh.attribute(Mesh::ATTRIBUTE_NORMAL).is_some(),
                "{name} missing normals"
            );
            assert!(
                mesh.attribute(Mesh::ATTRIBUTE_UV_0).is_some(),
                "{name} missing UVs"
            );
            assert!(
                mesh.attribute(Mesh::ATTRIBUTE_TANGENT).is_some(),
                "{name} missing tangents"
            );
        }
    }

    #[test]
    fn companion_ground_y_tracks_m106_outer_crypt_and_m88_tomb_floors() {
        use jianghu_sim::{PlayerIntent, SimWorld, sim::OuterBossCryptIntent};
        use jianghu_world::{TOMB_FLOOR_Y_MM, WorldRegionId};

        let mut sim = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        sim.travel_to_region(WorldRegionId::JingdezhenKiln);
        let crypt_idx = sim
            .outer_bosses_crypts
            .index_for_region(WorldRegionId::JingdezhenKiln)
            .expect("JingdezhenKiln M106 crypt");
        sim.step(PlayerIntent {
            outer_boss_crypt_action: Some(OuterBossCryptIntent::DiscoverCrypt(crypt_idx)),
            ..Default::default()
        });
        sim.step(PlayerIntent {
            outer_boss_crypt_action: Some(OuterBossCryptIntent::EnterCrypt(crypt_idx)),
            ..Default::default()
        });

        let crypt = &sim.outer_bosses_crypts.crypts[usize::from(crypt_idx)];
        let y_crypt = resolve_companion_ground_y_m(&sim, sim.player.x_mm, sim.player.z_mm);
        let expected_crypt_y = m(crypt.floor_elev_mm);
        assert!(
            (y_crypt - expected_crypt_y).abs() < 1e-4,
            "Companion inside M106 outer crypt must stand on crypt floor {expected_crypt_y:.3} m, got {y_crypt:.3} m"
        );

        sim.step(PlayerIntent {
            outer_boss_crypt_action: Some(OuterBossCryptIntent::ExitCrypt),
            ..Default::default()
        });
        sim.active_tomb.active_inside = true;
        let y_tomb = resolve_companion_ground_y_m(&sim, sim.player.x_mm, sim.player.z_mm);
        assert!(
            (y_tomb - m(TOMB_FLOOR_Y_MM)).abs() < 1e-4,
            "Companion inside M88 tomb must stand on TOMB_FLOOR_Y_MM ({:.3} m), got {y_tomb:.3} m",
            m(TOMB_FLOOR_Y_MM)
        );
    }

    #[test]
    fn w8_parity4_companion_2f_stair_elevation_and_rain_umbrella_match_sim() {
        use jianghu_sim::SimWorld;

        let mut sim = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        let (inn_x, inn_z) = jianghu_sim::life_sim::TownVenue::WinehouseInn2F.pos_mm();
        sim.companion_squad.members[0].recruited = true;
        sim.companion_squad.members[0].x_mm = inn_x;
        sim.companion_squad.members[0].z_mm = inn_z;
        sim.companion_squad.members[0].y_mm = 3_520;
        sim.companion_squad.members[0].floor_level = 1;
        sim.companion_squad.members[0].is_indoors = true;

        // 2F Winehouse Inn companion renders at exact 3.52 m (never flattened to 0.0 m!)
        let y_2f = resolve_companion_member_y_m(&sim, &sim.companion_squad.members[0]);
        assert!(
            (y_2f - 3.52).abs() < 1e-4,
            "Companion on 2F inn floor must render at member.y_mm = 3.52 m (got {y_2f:.3} m)"
        );

        // Rain outdoors vs indoors vs tomb vs combo: strictly matches `companion_should_hold_umbrella`!
        sim.weather.wetness_bps = 7_200;
        sim.weather.precip_bps = 4_000;
        assert!(
            !companion_umbrella_visible(&sim, 0),
            "Indoor companion on 2F inn floor must never open rain umbrella"
        );
        sim.companion_squad.members[0].floor_level = 0;
        sim.companion_squad.members[0].is_indoors = false;
        assert!(
            companion_umbrella_visible(&sim, 0),
            "Recruited outdoor companion in rain must open oiled-paper umbrella"
        );
        sim.active_tomb.active_inside = true;
        assert!(
            !companion_umbrella_visible(&sim, 0),
            "Companion inside subterranean M88 tomb must never open umbrella"
        );
        sim.active_tomb.active_inside = false;
        sim.companion_squad.members[0].active_combo_ticks = 20;
        assert!(
            !companion_umbrella_visible(&sim, 0),
            "Companion executing martial co-op combo hides umbrella"
        );
        sim.companion_squad.members[0].active_combo_ticks = 0;
        sim.weather.wetness_bps = 1_000;
        sim.weather.precip_bps = 0;
        assert!(
            !companion_umbrella_visible(&sim, 0),
            "Sunny-day companion must never open umbrella"
        );
    }
}
