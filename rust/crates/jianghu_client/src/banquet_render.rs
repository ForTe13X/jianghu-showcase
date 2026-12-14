//! M92 — 3D Visual Renderer for Seasonal Song Tavern Banquet & Culinary Tournaments (`御宴食神大会`).
//!
//! Spawns the 2 Blender 5.3 sculpted Song banquet tournament hero GLBs
//! (`m92_imperial_banquet_judge_dais.glb` imperial judge table & silk landscape screen +
//! `m92_heirloom_spice_treasure_chest.glb` brass-bound camphor-wood spice & cookware trophy coffer)
//! flush on open sunlit stone plazas at Qinghe Winehouse West Plaza and Bianjing Fanlou Avenue,
//! plus a subtle golden imperial celebration shimmer ring synchronized with
//! `SimWorld::banquet_tournament`!

use crate::{
    SimRes,
    actors::{build_ring_mesh, m},
    textures::ProceduralTextures,
};
use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_world::SettlementScene;

#[derive(Component)]
pub struct BanquetTrophyHaloVis;

/// Spawns M92 sculpted Imperial Banquet Judge Daises & Heirloom Spice Treasure Chests flush on terrain.
pub fn spawn_m92_banquet_venues(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    scene: &SettlementScene,
) {
    let venue_sites: [(f32, f32, f32, f32, f32, f32); 2] = [
        // (dais_x, dais_z, dais_yaw, chest_x, chest_z, chest_yaw)
        // Qinghe Grand Avenue East — facing east (+X) down open sunlit cobblestone promenade, zero willow/canal occlusion!
        (8.6, 7.6, 1.48, 9.0, 9.5, 1.24),
        // Bianjing Fanlou Imperial Boulevard — framed by twin boulevard lions (105.8/116.2, 104.2), archway & 3F Fanlou behind
        (109.7, 103.4, 0.08, 112.1, 103.6, -0.22),
    ];

    for &(dx, dz, dyaw, cx, cz, cyaw) in &venue_sites {
        let dy = m(scene
            .terrain_height_at((dx * 1000.0) as i32, (dz * 1000.0) as i32, 30_000)
            .0);
        commands.spawn((
            WorldAssetRoot(tex.glb_m92_imperial_banquet_judge_dais.clone()),
            Transform::from_xyz(dx, dy, dz).with_rotation(Quat::from_rotation_y(dyaw)),
            Visibility::Visible,
        ));
        let cy = m(scene
            .terrain_height_at((cx * 1000.0) as i32, (cz * 1000.0) as i32, 30_000)
            .0);
        commands.spawn((
            WorldAssetRoot(tex.glb_m92_heirloom_spice_treasure_chest.clone()),
            Transform::from_xyz(cx, cy, cz).with_rotation(Quat::from_rotation_y(cyaw)),
            Visibility::Visible,
        ));
        commands.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.90, 0.76),
                intensity: 6_500.0,
                range: 8.5,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz((dx + cx) * 0.5, dy + 2.3, (dz + cz) * 0.5 + 0.9),
        ));
    }

    // Subtle animated gilded ring during tournament verdicts & heirloom awards
    let ring_m = meshes.add(build_ring_mesh(0.84, 1.0, 32));
    let halo_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.84, 0.34, 0.72),
        emissive: LinearRgba::new(2.2, 1.65, 0.42, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        BanquetTrophyHaloVis,
        Mesh3d(ring_m),
        MeshMaterial3d(halo_mat),
        NotShadowCaster,
        Transform::from_xyz(-8.4, 0.14, 9.6),
        Visibility::Hidden,
    ));
}

/// Animates the golden imperial tournament halo smoothly around the hero during banquet judging & awards.
pub fn sync_m92_banquet_celebration(
    sim_res: Res<SimRes>,
    mut halo_q: Query<(&mut Transform, &mut Visibility), With<BanquetTrophyHaloVis>>,
) {
    let sim = &sim_res.0;
    let bt = &sim.banquet_tournament;
    for (mut tf, mut vis) in &mut halo_q {
        if bt.visual_celebration_ticks == 0 || sim.active_tomb.active_inside {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let wx = m(sim.player.x_mm);
        let wz = m(sim.player.z_mm);
        let wy = m(sim.player.elevation_mm);
        let prog = 1.0 - (f32::from(bt.visual_celebration_ticks) / 120.0).clamp(0.0, 1.0);
        let radius = 1.25 + (prog * std::f32::consts::TAU).sin().abs() * 0.55;
        tf.translation = Vec3::new(wx, wy + 0.12 + prog * 0.22, wz);
        tf.scale = Vec3::new(radius, 1.0, radius);
        tf.rotation = Quat::from_rotation_y(-prog * std::f32::consts::TAU * 1.5);
    }
}
