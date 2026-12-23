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
    companion_render::{
        CELADON_TUREEN_SUPPORT_HEIGHT_M, CELADON_TUREEN_TRESTLE_HALF_XZ,
        WOK_STAND_SUPPORT_HEIGHT_M, WOK_STAND_TRESTLE_HALF_XZ, build_relic_trestle_mesh,
    },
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
    let trestle_mat =
        tex.aged_wood
            .to_material(materials, Color::srgb(0.44, 0.29, 0.17), 0.74, 0.0);
    // The Qinghe stands have dedicated trestles in world_render::market; Qixia & Yanyun culinary
    // stations receive matching grounded Song timber trestles under their serving-height GLBs.
    {
        let (wx, wz, yaw) = (18.2, 25.8, 0.25);
        let wy = m(scene
            .terrain_height_at((wx * 1000.0) as i32, (wz * 1000.0) as i32, 30_000)
            .0);
        let wok_xf = Transform::from_xyz(wx, wy, wz).with_rotation(Quat::from_rotation_y(yaw));
        commands.spawn((
            WorldAssetRoot(tex.glb_m90_bronze_wok_ladle_stand.clone()),
            wok_xf,
            Visibility::Visible,
        ));
        let wok_trestle = meshes.add(build_relic_trestle_mesh(
            WOK_STAND_TRESTLE_HALF_XZ.0,
            WOK_STAND_TRESTLE_HALF_XZ.1,
            WOK_STAND_SUPPORT_HEIGHT_M,
        ));
        commands.spawn((
            Mesh3d(wok_trestle),
            MeshMaterial3d(trestle_mat.clone()),
            wok_xf,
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

    let tureen_trestle = meshes.add(build_relic_trestle_mesh(
        CELADON_TUREEN_TRESTLE_HALF_XZ.0,
        CELADON_TUREEN_TRESTLE_HALF_XZ.1,
        CELADON_TUREEN_SUPPORT_HEIGHT_M,
    ));
    let tureen_sites: [(f32, f32, f32); 2] = [
        (20.6, 25.8, -0.28),      // Qixia Academy Moon-Gate Lotus Banquet Stand
        (-649.0, -3_901.5, 0.22), // Yanyun Pass Vanguard Feast Stand
    ];
    for &(tx, tz, yaw) in &tureen_sites {
        let ty = m(scene
            .terrain_height_at((tx * 1000.0) as i32, (tz * 1000.0) as i32, 45_000)
            .0);
        let tureen_xf = Transform::from_xyz(tx, ty, tz).with_rotation(Quat::from_rotation_y(yaw));
        commands.spawn((
            WorldAssetRoot(tex.glb_m90_celadon_banquet_tureen.clone()),
            tureen_xf,
            Visibility::Visible,
        ));
        commands.spawn((
            Mesh3d(tureen_trestle.clone()),
            MeshMaterial3d(trestle_mat.clone()),
            tureen_xf,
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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn culinary_relic_trestles_match_wok_and_tureen_serving_heights() {
        for (name, (hw, hd), expected_h, glb_min_half_x, glb_min_half_z) in [
            (
                "bronze_wok_ladle_stand",
                WOK_STAND_TRESTLE_HALF_XZ,
                WOK_STAND_SUPPORT_HEIGHT_M,
                0.59,
                0.422,
            ),
            (
                "celadon_banquet_tureen",
                CELADON_TUREEN_TRESTLE_HALF_XZ,
                CELADON_TUREEN_SUPPORT_HEIGHT_M,
                0.464,
                0.464,
            ),
        ] {
            assert!(hw >= glb_min_half_x, "{name} trestle too narrow on X");
            assert!(hd >= glb_min_half_z, "{name} trestle too narrow on Z");
            let mesh = build_relic_trestle_mesh(hw, hd, expected_h);
            let Some(VertexAttributeValues::Float32x3(pos)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("{name} trestle missing positions");
            };
            let min_y = pos.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
            let max_y = pos.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
            assert!(min_y.abs() < 1e-4, "{name} min_y={min_y}");
            assert!(
                (max_y - expected_h).abs() < 1e-4,
                "{name} max_y={max_y} != {expected_h}"
            );
        }
    }
}
