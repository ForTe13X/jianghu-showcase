//! M90 — 3D Visual Renderer for Song Culinary Mastery (`神级庖厨`).
//!
//! Spawns the 2 Blender 5.3 sculpted Song culinary hero GLBs (`m90_bronze_wok_ladle_stand.glb`
//! masonry wok hearth & `m90_song_celadon_banquet_tureen.glb` imperial Ru-ware celadon banquet
//! stand) across Qinghe Winehouse Plaza, Qixia Academy Courtyard, and Linan West Lake Tea Pier,
//! plus a live golden wok-aroma & celadon steam shimmer ring synchronized with
//! `SimWorld::culinary_mastery`!

use crate::{
    SimRes,
    actors::{build_ring_mesh, m},
    textures::ProceduralTextures,
};
use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_world::SettlementScene;

#[derive(Component)]
pub struct CulinaryAromaHaloVis;

/// Spawns M90 sculpted Master Wok Hearths & Imperial Ru-Ware Celadon Banquet Tureens flush on terrain.
pub fn spawn_m90_culinary_stations(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    scene: &SettlementScene,
) {
    let wok_sites: [(f32, f32, f32); 2] = [
        (0.6, 9.4, -0.25),  // Qinghe Winehouse Open Sunlit Cobblestone Plaza
        (18.2, 25.8, 0.25), // Qixia Academy North Moon-Gate Gravel Forecourt
    ];
    for &(wx, wz, yaw) in &wok_sites {
        let wy = m(scene
            .terrain_height_at((wx * 1000.0) as i32, (wz * 1000.0) as i32, 30_000)
            .0);
        commands.spawn((
            WorldAssetRoot(tex.glb_m90_bronze_wok_ladle_stand.clone()),
            Transform::from_xyz(wx, wy, wz).with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::Visible,
        ));
        commands.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.62, 0.24),
                intensity: 18_000.0,
                range: 7.5,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(wx - 0.15, wy + 0.92, wz),
        ));
    }

    let tureen_sites: [(f32, f32, f32); 3] = [
        (2.1, 9.8, 0.30),    // Qinghe Winehouse Imperial Tasting Stand (clear of fruit cart)
        (20.6, 25.8, -0.28), // Qixia Academy Moon-Gate Lotus Banquet Stand
        (-649.0, -3_901.5, 0.22), // Yanyun Pass Vanguard Feast Stand
    ];
    for &(tx, tz, yaw) in &tureen_sites {
        let ty = m(scene
            .terrain_height_at((tx * 1000.0) as i32, (tz * 1000.0) as i32, 45_000)
            .0);
        commands.spawn((
            WorldAssetRoot(tex.glb_m90_celadon_banquet_tureen.clone()),
            Transform::from_xyz(tx, ty, tz).with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::Visible,
        ));
    }

    // Live animated golden wok-hei / celadon aroma ring pulsing around hero when cooking/tasting!
    let ring_m = meshes.add(build_ring_mesh(0.78, 1.0, 32));
    let aroma_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.98, 0.78, 0.28, 0.82),
        emissive: LinearRgba::new(2.8, 1.9, 0.45, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        CulinaryAromaHaloVis,
        Mesh3d(ring_m),
        MeshMaterial3d(aroma_mat),
        NotShadowCaster,
        Transform::from_xyz(-2.2, 0.12, 8.8),
        Visibility::Hidden,
    ));
}

/// Animates the golden culinary mastery aroma ring smoothly around the hero during live cooking & tasting.
pub fn sync_m90_culinary_aroma(
    sim_res: Res<SimRes>,
    mut halo_q: Query<(&mut Transform, &mut Visibility), With<CulinaryAromaHaloVis>>,
) {
    let sim = &sim_res.0;
    let cm = &sim.culinary_mastery;
    for (mut tf, mut vis) in &mut halo_q {
        if cm.visual_aroma_ticks == 0 || sim.active_tomb.active_inside {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let wx = m(sim.player.x_mm);
        let wz = m(sim.player.z_mm);
        let wy = m(sim.player.elevation_mm);
        let prog = 1.0 - (f32::from(cm.visual_aroma_ticks) / 150.0).clamp(0.0, 1.0);
        let radius = 1.15 + (prog * std::f32::consts::TAU).sin().abs() * 0.65;
        tf.translation = Vec3::new(wx, wy + 0.14 + prog * 0.28, wz);
        tf.scale = Vec3::new(radius, 1.0, radius);
        tf.rotation = Quat::from_rotation_y(prog * std::f32::consts::TAU * 2.0);
    }
}
