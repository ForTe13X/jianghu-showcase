//! M91 Wave 4 Frontier Expansion — Three Remaining Macro Planned Song Circuits (`21 -> 24` Playable Regions!).
//!
//! Spawns on demand via `MacroRegionStreamer` (`<= 3` active macro-regions in VRAM simultaneously!):
//!   - **R22 `南岳衡山 · 岳麓书院`** (`荆湖南路`, `-400 m, +3,500 m`, `y = 11.40 m`):
//!     Sculpted Imperial Yuelu Academy ceremonial bluestone arch (`m91_yuelu_academy_stele_arch.glb`),
//!     Hexi Lecture Hall (`赫曦台`), flanked scholar pavilions, bronze incense censers, guqin recital
//!     table, fiery red-maple & cliff-cypress autumn groves & 6 live HM08 Song scholars/pilgrims.
//!   - **R23 `剑门雄关 · 蜀道天梯`** (`利州路`, `-3,600 m, -200 m`, `y = 14.80 m`):
//!     Soaring twin vertical Shu-gorge cliffs flanking the narrow Golden Ox stone plank-road
//!     (`金牛古道`), monumental Jianmen Fortress Gatehouse (`剑门雄关`), sculpted wolf-smoke iron
//!     cliff-beacon braziers (`m91_jianmen_cliff_beacon_braziers.glb`), cantilevered timber galleries,
//!     gnarled cliff cypresses & 6 live HM08 Song garrison soldiers and Shu silk-muleteers.
//!   - **R24 `白帝孤城 · 瞿塘夔门`** (`夔州路`, `-1,850 m, +2,650 m`, `y = 6.20 m`):
//!     Monumental twin Qutang Gorge stone portals (`夔门天下雄`) rising above an animated emerald
//!     `SongWaterMaterial` Yangtze river gorge, sculpted cast-iron river-blockade chain capstan
//!     (`m91_baidi_river_iron_chain_capstan.glb`), elevated Baidi Temple (`白帝庙`), 2 buoyant
//!     Shu-gorge wooden river barges, bamboo/peach/pine groves & 6 live HM08 Yangtze boatmen/poets.

use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_sim::SimWorld;
use jianghu_world::{TreeKind, WorldRegionId};

use crate::{
    companion_render::{
        GUQIN_ZITHER_SUPPORT_HEIGHT_M, GUQIN_ZITHER_TRESTLE_HALF_XZ, build_relic_trestle_mesh,
    },
    foliage_arch::{build_botanical_tree_meshes, build_understory_tuft_mesh, tiled_box_mesh},
    textures::{ProceduralTextures, SongWaterExt, SongWaterMaterial, SongWaterParams},
    wave1_render::{Wave1RegionalCitizenVis, build_tiled_water_plane},
    world_render::{HarborJunkVis, OverworldGroundSlab, RegionEntityScope},
};

const HENGSHAN_YUELU_TREES: &[(f32, f32, u8, f32, f32)] = &[
    (-13.5f32, 13.5f32, 0u8, 1.48f32, 0.4f32),
    (13.5, 13.5, 0, 1.52, 2.3),
    (-24.0, -4.0, 0, 1.60, 1.1),
    (24.0, -4.0, 0, 1.56, 2.9),
    (-20.0, -20.0, 1, 1.66, 0.7),
    (20.0, -20.0, 1, 1.64, 1.9),
    (-27.0, 9.0, 2, 1.50, 0.3),
    (27.0, 9.0, 2, 1.50, 2.6),
    (0.0, 23.0, 0, 1.44, 1.5),
    (-10.0, -24.5, 0, 1.58, 0.9),
    (10.0, -24.5, 2, 1.62, 2.1),
];

const JIANMEN_PASS_TREES: &[(f32, f32, u8, f32, f32)] = &[
    (-13.8f32, 16.5f32, 2u8, 1.56f32, 0.5f32),
    (13.8, 16.5, 1, 1.58, 2.2),
    (-15.5, -2.5, 2, 1.48, 1.2),
    (15.5, -2.5, 2, 1.50, 2.8),
    (-11.0, -24.0, 1, 1.66, 0.7),
    (11.0, -24.0, 1, 1.66, 1.8),
    (-22.0, 26.0, 2, 1.62, 0.4),
    (22.0, 26.0, 1, 1.60, 2.4),
];

const BAIDI_GORGES_TREES: &[(f32, f32, u8, f32, f32)] = &[
    (-24.0f32, 7.5f32, 3u8, 1.50f32, 0.4f32),
    (24.0, 7.5, 3, 1.52, 2.3),
    (-22.0, -9.0, 0, 1.48, 1.1),
    (22.0, -9.0, 1, 1.58, 2.6),
    (-14.0, -24.0, 1, 1.62, 0.7),
    (14.0, -24.0, 2, 1.64, 1.9),
];

/// Authoritative `(center_xz, local_tree_specs)` table for Wave-4 outer regions (`R22–R24`).
#[cfg(test)]
pub(crate) fn macro_city_tree_specs(
    region: WorldRegionId,
) -> Option<crate::botaniq_flora::MacroCityTreeTable> {
    match region {
        WorldRegionId::HengshanYuelu => Some(((-400.0, 3_500.0), HENGSHAN_YUELU_TREES)),
        WorldRegionId::JianmenPass => Some(((-3_600.0, -200.0), JIANMEN_PASS_TREES)),
        WorldRegionId::BaidiThreeGorges => Some(((-1_850.0, 2_650.0), BAIDI_GORGES_TREES)),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_wave4_single_region(
    target: WorldRegionId,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    water_materials: &mut Assets<SongWaterMaterial>,
    water_handles: &mut Vec<Handle<SongWaterMaterial>>,
    tex: &ProceduralTextures,
    sim: &SimWorld,
) {
    let woodland_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.58, 0.66, 0.44),
        base_color_texture: Some(tex.woodland.diffuse.clone()),
        normal_map_texture: Some(tex.woodland.normal.clone()),
        occlusion_texture: Some(tex.woodland.arm.clone()),
        perceptual_roughness: 0.90,
        ..default()
    });
    let flagstone_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.75, 0.70),
        base_color_texture: Some(tex.cinema_flagstone.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_flagstone.normal.clone()),
        occlusion_texture: Some(tex.cinema_flagstone.arm.clone()),
        perceptual_roughness: 0.80,
        ..default()
    });
    let mossy_flagstone_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.74, 0.77, 0.69),
        base_color_texture: Some(tex.mossy_flagstone.diffuse.clone()),
        normal_map_texture: Some(tex.mossy_flagstone.normal.clone()),
        occlusion_texture: Some(tex.mossy_flagstone.arm.clone()),
        perceptual_roughness: 0.82,
        ..default()
    });
    let courtyard_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.75, 0.74, 0.69),
        base_color_texture: Some(tex.cinema_courtyard.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_courtyard.normal.clone()),
        occlusion_texture: Some(tex.cinema_courtyard.arm.clone()),
        perceptual_roughness: 0.82,
        ..default()
    });
    let cliff_granite_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.60, 0.58, 0.54),
        base_color_texture: Some(tex.cinema_cliff_granite.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_cliff_granite.normal.clone()),
        occlusion_texture: Some(tex.cinema_cliff_granite.arm.clone()),
        perceptual_roughness: 0.88,
        ..default()
    });
    let ashlar_wall_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.72, 0.71, 0.67),
        base_color_texture: Some(tex.cinema_ashlar_wall.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_ashlar_wall.normal.clone()),
        occlusion_texture: Some(tex.cinema_ashlar_wall.arm.clone()),
        perceptual_roughness: 0.82,
        ..default()
    });
    let timber_plank_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.56, 0.42, 0.28),
        base_color_texture: Some(tex.cinema_harbor_timber.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_harbor_timber.normal.clone()),
        occlusion_texture: Some(tex.cinema_harbor_timber.arm.clone()),
        perceptual_roughness: 0.80,
        ..default()
    });
    let silt_bed_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.14, 0.16),
        base_color_texture: Some(tex.alluvial_silt.diffuse.clone()),
        perceptual_roughness: 0.96,
        ..default()
    });
    let bark_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.54, 0.45, 0.35),
        base_color_texture: Some(tex.deep_bark.diffuse.clone()),
        normal_map_texture: Some(tex.deep_bark.normal.clone()),
        occlusion_texture: Some(tex.deep_bark.arm.clone()),
        perceptual_roughness: 0.92,
        ..default()
    });
    let maple_leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.82, 0.34, 0.22),
        base_color_texture: Some(tex.birch_spray.diffuse.clone()),
        occlusion_texture: Some(tex.birch_spray.arm.clone()),
        perceptual_roughness: 0.78,
        diffuse_transmission: 0.28,
        alpha_mode: AlphaMode::Mask(0.34),
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let pine_leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.28, 0.47, 0.33),
        base_color_texture: Some(tex.woodland_bough.diffuse.clone()),
        occlusion_texture: Some(tex.woodland_bough.arm.clone()),
        perceptual_roughness: 0.84,
        diffuse_transmission: 0.22,
        alpha_mode: AlphaMode::Mask(0.36),
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let green_leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.38, 0.62, 0.34),
        base_color_texture: Some(tex.birch_spray.diffuse.clone()),
        occlusion_texture: Some(tex.birch_spray.arm.clone()),
        perceptual_roughness: 0.78,
        diffuse_transmission: 0.28,
        alpha_mode: AlphaMode::Mask(0.34),
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let tuft_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.58, 0.32),
        base_color_texture: Some(tex.prairie_understory.diffuse.clone()),
        occlusion_texture: Some(tex.prairie_understory.arm.clone()),
        perceptual_roughness: 0.84,
        diffuse_transmission: 0.24,
        alpha_mode: AlphaMode::Mask(0.36),
        double_sided: true,
        cull_mode: None,
        ..default()
    });

    let (maple_trunk, maple_canopy) = build_botanical_tree_meshes(TreeKind::PeachBlossom);
    let (pine_trunk, pine_canopy) = build_botanical_tree_meshes(TreeKind::Pine);
    let (cypress_trunk, cypress_canopy) = build_botanical_tree_meshes(TreeKind::CliffCypress);
    let (willow_trunk, willow_canopy) = build_botanical_tree_meshes(TreeKind::Willow);
    let maple_trunk_h = meshes.add(maple_trunk);
    let maple_canopy_h = meshes.add(maple_canopy);
    let pine_trunk_h = meshes.add(pine_trunk);
    let pine_canopy_h = meshes.add(pine_canopy);
    let cypress_trunk_h = meshes.add(cypress_trunk);
    let cypress_canopy_h = meshes.add(cypress_canopy);
    let willow_trunk_h = meshes.add(willow_trunk);
    let willow_canopy_h = meshes.add(willow_canopy);
    let tuft_mesh_h = meshes.add(build_understory_tuft_mesh());

    let spawn_tree = |commands: &mut Commands,
                      reg: WorldRegionId,
                      x: f32,
                      y: f32,
                      z: f32,
                      kind: u8,
                      scale: f32,
                      yaw: f32| {
        if crate::botaniq_flora::flora_blocked_by_macro_interior(
            reg,
            x,
            z,
            crate::botaniq_flora::MACRO_INTERIOR_FLORA_MARGIN_M,
        ) {
            return;
        }
        let (th, ch, lm) = match kind {
            0 => (&maple_trunk_h, &maple_canopy_h, &maple_leaf_mat),
            1 => (&pine_trunk_h, &pine_canopy_h, &pine_leaf_mat),
            2 => (&cypress_trunk_h, &cypress_canopy_h, &pine_leaf_mat),
            _ => (&willow_trunk_h, &willow_canopy_h, &green_leaf_mat),
        };
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(th.clone()),
            MeshMaterial3d(bark_mat.clone()),
            Transform::from_xyz(x, y, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(ch.clone()),
            MeshMaterial3d(lm.clone()),
            Transform::from_xyz(x, y, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
        ));
    };

    // =========================================================================
    // R22: `南岳衡山 · 岳麓书院` (`荆湖南路`, `-400 m, +3,500 m`, `y = 11.40 m`)
    // =========================================================================
    if target == WorldRegionId::HengshanYuelu {
        let reg = WorldRegionId::HengshanYuelu;
        let (cx, cy, cz) = (-400.0f32, 11.40f32, 3_500.0f32);

        // Mountain woodland terrace & bluestone Yuelu Academy central plaza
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(160.0, 0.30, 160.0, 6.0))),
            MeshMaterial3d(woodland_mat.clone()),
            Transform::from_xyz(cx, cy - 0.16, cz),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(54.0, 0.22, 56.0, 3.6))),
            MeshMaterial3d(courtyard_mat.clone()),
            Transform::from_xyz(cx, cy - 0.08, cz - 2.0),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(12.0, 0.24, 34.0, 2.8))),
            MeshMaterial3d(mossy_flagstone_mat.clone()),
            Transform::from_xyz(cx, cy - 0.06, cz + 4.0),
        ));

        // HERO CENTERPIECE: Sculpted M91 Imperial Yuelu Academy Bluestone Memorial Arch (`岳麓书院石牌坊`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m91_yuelu_academy_stele_arch.clone()),
            Transform::from_xyz(cx, cy + 0.02, cz + 0.5),
        ));

        // North Hexi Lecture Hall (`赫曦台`) & East/West Aiwan Maple Tea Pavilions
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m59_daxiong_hall.clone()),
            Transform::from_xyz(cx, cy + 0.04, cz - 14.0).with_scale(Vec3::splat(0.74)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_rest_pavilion.clone()),
            Transform::from_xyz(cx + 15.5, cy + 0.02, cz + 3.5)
                .with_rotation(Quat::from_rotation_y(-0.42))
                .with_scale(Vec3::splat(1.08)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m70_peony_garden_pavilion.clone()),
            Transform::from_xyz(cx - 16.0, cy + 0.02, cz + 2.5)
                .with_rotation(Quat::from_rotation_y(0.38))
                .with_scale(Vec3::splat(0.86)),
        ));
        // Scholar recital guqin stand on a grounded Song timber trestle (matching its +0.74 m GLB origin),
        // bronze incense censers, stone guardian lions & academy lanterns
        let guqin_xf = Transform::from_xyz(cx + 7.2, cy + 0.03, cz - 2.4)
            .with_rotation(Quat::from_rotation_y(-0.30));
        let guqin_trestle_mat =
            tex.aged_wood
                .to_material(materials, Color::srgb(0.46, 0.30, 0.18), 0.72, 0.0);
        let guqin_trestle_mesh = meshes.add(build_relic_trestle_mesh(
            GUQIN_ZITHER_TRESTLE_HALF_XZ.0,
            GUQIN_ZITHER_TRESTLE_HALF_XZ.1,
            GUQIN_ZITHER_SUPPORT_HEIGHT_M,
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m89_guqin_zither_prop.clone()),
            guqin_xf,
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(guqin_trestle_mesh),
            MeshMaterial3d(guqin_trestle_mat),
            guqin_xf,
        ));
        for &sx in &[-3.6f32, 3.6] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m44_stone_lion.clone()),
                Transform::from_xyz(cx + sx, cy + 0.02, cz + 8.6)
                    .with_rotation(Quat::from_rotation_y(0.0)),
            ));
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m87_bronze_incense_censer.clone()),
                Transform::from_xyz(cx + sx * 1.35, cy + 0.02, cz - 6.8),
            ));
        }
        for &(lx, lz) in &[
            (-9.2f32, 11.5f32),
            (9.2, 11.5),
            (-9.2, -1.5),
            (9.2, -1.5),
            (-11.5, -11.0),
            (11.5, -11.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_stone_lantern.clone()),
                Transform::from_xyz(cx + lx, cy + 0.02, cz + lz),
            ));
        }

        // Organic Hengshan mountain foothills & pine-crowned rocky crags (low enough for open sky horizon!)
        for &(rx, ry_off, rz, sx, sy, sz, yaw) in &[
            (
                -28.0f32, 2.2f32, -32.0f32, 16.0f32, 5.2f32, 12.0f32, 0.35f32,
            ),
            (0.0, 3.0, -39.0, 22.0, 6.8, 14.0, -0.12),
            (29.0, 2.4, -31.0, 16.5, 5.6, 12.0, -0.32),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(sx, sy, sz, 4.2))),
                MeshMaterial3d(cliff_granite_mat.clone()),
                Transform::from_xyz(cx + rx, cy + ry_off, cz + rz)
                    .with_rotation(Quat::from_rotation_y(yaw)),
            ));
        }

        // Autumn Crimson Maples (`岳麓红枫`) & Ancient Hengshan Cypresses framing the courtyard
        for &(tx, tz, kind, sc, yaw) in HENGSHAN_YUELU_TREES {
            spawn_tree(commands, reg, cx + tx, cy - 0.04, cz + tz, kind, sc, yaw);
        }
        for i in 0..20usize {
            let ang = (i as f32) * 0.314_159;
            let r = 24.0 + (i % 4) as f32 * 3.8;
            let ux = cx + ang.cos() * r;
            let uz = cz + ang.sin() * r;
            if crate::botaniq_flora::flora_blocked_by_macro_interior(
                reg,
                ux,
                uz,
                crate::botaniq_flora::MACRO_INTERIOR_TUFT_MARGIN_M,
            ) {
                continue;
            }
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                NotShadowCaster,
                Mesh3d(tuft_mesh_h.clone()),
                MeshMaterial3d(tuft_mat.clone()),
                Transform::from_xyz(ux, cy - 0.02, uz)
                    .with_rotation(Quat::from_rotation_y(ang * 1.7))
                    .with_scale(Vec3::splat(1.16)),
            ));
        }
        for &(lx, ly, lz, inten) in &[
            (cx, cy + 5.8, cz + 4.5, 42_000.0),
            (cx, cy + 6.4, cz - 10.5, 48_000.0),
            (cx + 14.5, cy + 4.8, cz + 3.0, 32_000.0),
            (cx - 14.5, cy + 4.8, cz + 3.0, 32_000.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                PointLight {
                    color: Color::srgb(1.0, 0.84, 0.56),
                    intensity: inten,
                    range: 34.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(lx, ly, lz),
            ));
        }
    }

    // =========================================================================
    // R23: `剑门雄关 · 蜀道天梯` (`利州路`, `-3,600 m, -200 m`, `y = 14.80 m`)
    // =========================================================================
    if target == WorldRegionId::JianmenPass {
        let reg = WorldRegionId::JianmenPass;
        let (cx, cy, cz) = (-3_600.0f32, 14.80f32, -200.0f32);

        // Mountain canyon floor & Golden Ox flagstone pass highway (`金牛古道`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(160.0, 0.30, 160.0, 6.0))),
            MeshMaterial3d(woodland_mat.clone()),
            Transform::from_xyz(cx, cy - 0.16, cz),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(34.0, 0.24, 72.0, 3.4))),
            MeshMaterial3d(flagstone_mat.clone()),
            Transform::from_xyz(cx, cy - 0.06, cz),
        ));

        // Stepped sunlit Jianmen twin cliff walls (`剑门绝壁`, spaced wide enough to let golden sun flood the pass!)
        for &(rx, ry_off, rz, sx, sy, sz, yaw) in &[
            (
                -29.0f32, 5.5f32, -10.0f32, 14.0f32, 11.5f32, 34.0f32, 0.10f32,
            ),
            (29.0, 5.5, -10.0, 14.0, 11.5, 34.0, -0.10),
            (-36.0, 9.0, -18.0, 16.0, 18.0, 26.0, 0.16),
            (36.0, 9.0, -18.0, 16.0, 18.0, 26.0, -0.16),
            (-24.0, 6.0, -38.0, 18.0, 12.5, 14.0, 0.18),
            (24.0, 6.0, -38.0, 18.0, 12.5, 14.0, -0.18),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(sx, sy, sz, 4.4))),
                MeshMaterial3d(cliff_granite_mat.clone()),
                Transform::from_xyz(cx + rx, cy + ry_off, cz + rz)
                    .with_rotation(Quat::from_rotation_y(yaw)),
            ));
        }

        // Cantilevered Shu Cliffside Timber Plank-Road Galleries (`金牛崖壁栈道`) hugging both cliff flanks
        for &sx in &[-16.2f32, 16.2] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(2.6, 0.35, 36.0, 2.2))),
                MeshMaterial3d(timber_plank_mat.clone()),
                Transform::from_xyz(cx + sx, cy + 4.8, cz + 4.0),
            ));
            for k in -2..=3 {
                commands.spawn((
                    OverworldGroundSlab,
                    RegionEntityScope(reg),
                    Mesh3d(meshes.add(tiled_box_mesh(0.28, 4.9, 0.28, 1.5))),
                    MeshMaterial3d(timber_plank_mat.clone()),
                    Transform::from_xyz(cx + sx * 0.94, cy + 2.35, cz + (k as f32) * 6.0),
                ));
            }
        }

        // Monumental Jianmen Mountain-Pass Fortress Gatehouse (`剑门雄关箭楼`) spanning the gorge
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m71_taishan_nantianmen.clone()),
            Transform::from_xyz(cx, cy + 0.02, cz - 11.5).with_scale(Vec3::splat(1.04)),
        ));
        // Connecting stone curtain wings tying the gatehouse cleanly into both cliff walls
        for &sx in &[-13.5f32, 13.5] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(8.5, 6.2, 3.2, 2.4))),
                MeshMaterial3d(ashlar_wall_mat.clone()),
                Transform::from_xyz(cx + sx, cy + 3.0, cz - 11.5),
            ));
        }

        // HERO CENTERPIECES: Pair of Sculpted M91 Jianmen Wolf-Smoke Iron Cliff-Beacon Braziers (`剑门狼烟烽火台`)
        for &(bx, bz, yaw) in &[(9.2f32, 3.2f32, -0.35f32), (-9.2, 3.2, 0.35)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m91_jianmen_cliff_beacon_braziers.clone()),
                Transform::from_xyz(cx + bx, cy + 0.02, cz + bz)
                    .with_rotation(Quat::from_rotation_y(yaw)),
            ));
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                PointLight {
                    color: Color::srgb(1.0, 0.56, 0.18),
                    intensity: 44_000.0,
                    range: 24.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(cx + bx, cy + 3.9, cz + bz),
            ));
        }

        // Shu merchant supply crates, war drums & pass post-station canopy
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m39_night_market_stall.clone()),
            Transform::from_xyz(cx - 11.5, cy + 0.02, cz + 11.5)
                .with_rotation(Quat::from_rotation_y(0.45)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_war_drum.clone()),
            Transform::from_xyz(cx + 6.5, cy + 0.02, cz - 4.8),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.prop_market_crates.clone()),
            Transform::from_xyz(cx + 11.2, cy + 0.02, cz + 11.0)
                .with_rotation(Quat::from_rotation_y(-0.30)),
        ));

        // Gnarled Shu Cliff Cypresses & Mountain Pines clinging to the pass terraces
        for &(tx, tz, kind, sc, yaw) in JIANMEN_PASS_TREES {
            spawn_tree(commands, reg, cx + tx, cy - 0.04, cz + tz, kind, sc, yaw);
        }
        for &(lx, ly, lz, inten) in &[
            (cx, cy + 7.2, cz - 7.5, 86_000.0),
            (cx, cy + 5.8, cz + 4.5, 72_000.0),
            (cx - 10.0, cy + 5.2, cz - 2.0, 56_000.0),
            (cx + 10.0, cy + 5.2, cz - 2.0, 56_000.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                PointLight {
                    color: Color::srgb(1.0, 0.82, 0.54),
                    intensity: inten,
                    range: 36.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(lx, ly, lz),
            ));
        }
    }

    // =========================================================================
    // R24: `白帝孤城 · 瞿塘夔门` (`夔州路`, `-1,850 m, +2,650 m`, `y = 6.20 m`)
    // =========================================================================
    if target == WorldRegionId::BaidiThreeGorges {
        let reg = WorldRegionId::BaidiThreeGorges;
        let (cx, cy, cz) = (-1_850.0f32, 6.20f32, 2_650.0f32);

        // Yangtze river gorge rocky shore & elevated Baidi promontory stone bastion quay
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(160.0, 0.30, 86.0, 6.0))),
            MeshMaterial3d(woodland_mat.clone()),
            Transform::from_xyz(cx, cy - 0.16, cz - 28.0),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(54.0, 0.36, 36.0, 3.4))),
            MeshMaterial3d(flagstone_mat.clone()),
            Transform::from_xyz(cx, cy - 0.14, cz - 6.0),
        ));
        // Heavy stone quay retaining seawall framing the Yangtze Qutang Gorge waterfront (`z = cz + 11.8`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(56.0, 0.72, 1.40, 2.6))),
            MeshMaterial3d(ashlar_wall_mat.clone()),
            Transform::from_xyz(cx, cy + 0.16, cz + 11.8),
        ));

        // Animated Emerald `SongWaterMaterial` Yangtze Qutang Gorge River Channel (`z = cz + 12..+72 m`, ABOVE terrain pad!)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(156.0, 0.12, 68.0, 8.0))),
            MeshMaterial3d(silt_bed_mat),
            Transform::from_xyz(cx, cy + 0.01, cz + 44.0),
        ));
        let yangtze_water = water_materials.add(SongWaterMaterial {
            base: StandardMaterial {
                base_color: Color::srgba(0.06, 0.30, 0.30, 0.90),
                perceptual_roughness: 0.11,
                reflectance: 0.52,
                alpha_mode: AlphaMode::Blend,
                ..default()
            },
            extension: SongWaterExt {
                water: SongWaterParams {
                    deep_color: Vec4::new(0.018, 0.120, 0.155, 1.05),
                    shallow_color: Vec4::new(0.068, 0.310, 0.285, 0.88),
                    flow_params: Vec4::new(1.18, 0.24, 0.32, 0.16),
                    bounds_z: Vec4::new(cz + 11.5, cz + 78.0, 0.72, 0.0),
                    ..default()
                },
                water_normal_map: tex.water_normal.clone(),
            },
        });
        water_handles.push(yangtze_water.clone());
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            NotShadowCaster,
            Mesh3d(meshes.add(build_tiled_water_plane(154.0, 66.0, 6.0))),
            MeshMaterial3d(yangtze_water),
            Transform::from_xyz(cx, cy + 0.12, cz + 44.0),
        ));

        // Low mossy riverside shoreline crags well behind the temple (open Yangtze valley & distant mountains unobstructed!)
        for &(rx, ry_off, rz, sx, sy, sz, yaw) in &[
            (
                -48.0f32, 2.2f32, -18.0f32, 14.0f32, 5.2f32, 16.0f32, 0.24f32,
            ),
            (48.0, 2.2, -18.0, 14.0, 5.2, 16.0, -0.24),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(sx, sy, sz, 4.6))),
                MeshMaterial3d(cliff_granite_mat.clone()),
                Transform::from_xyz(cx + rx, cy + ry_off, cz + rz)
                    .with_rotation(Quat::from_rotation_y(yaw)),
            ));
        }

        // HERO CENTERPIECE: Sculpted M91 Qutang Gorge Iron-Chain River Blockade Capstan (`夔门锁江铁柱绞盘`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m91_baidi_river_iron_chain_capstan.clone()),
            Transform::from_xyz(cx + 6.8, cy + 0.04, cz + 6.5)
                .with_rotation(Quat::from_rotation_y(-1.15)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m91_baidi_river_iron_chain_capstan.clone()),
            Transform::from_xyz(cx - 8.2, cy + 0.04, cz + 6.8)
                .with_rotation(Quat::from_rotation_y(-1.95)),
        ));

        // Elevated Baidi Temple (`白帝庙托孤堂`) & Viewing Poetry Pavilion overlooking Qutang Gorge!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_emei_golden_hall.clone()),
            Transform::from_xyz(cx, cy + 0.04, cz - 14.5).with_scale(Vec3::splat(0.78)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_rest_pavilion.clone()),
            Transform::from_xyz(cx - 17.0, cy + 0.04, cz + 2.5)
                .with_rotation(Quat::from_rotation_y(0.32))
                .with_scale(Vec3::splat(1.06)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m56_harbor_crane.clone()),
            Transform::from_xyz(cx + 16.5, cy + 0.04, cz + 7.2)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI))
                .with_scale(Vec3::splat(0.84)),
        ));

        // 2 Buoyant Yangtze Shu-Gorge River Barges floating on the emerald Qutang Gorge channel (`y = cy + 0.04`)!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m69_westlake_huafang.clone()),
            Transform::from_xyz(cx - 7.5, cy + 0.04, cz + 23.0)
                .with_rotation(Quat::from_rotation_y(0.18))
                .with_scale(Vec3::splat(0.95)),
            HarborJunkVis {
                base_pos: Vec3::new(cx - 7.5, cy + 0.04, cz + 23.0),
                base_yaw: 0.18,
                phase: 0.7,
                scale: 0.95,
            },
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_grain_barge.clone()),
            Transform::from_xyz(cx + 12.5, cy + 0.04, cz + 28.0)
                .with_rotation(Quat::from_rotation_y(-0.24))
                .with_scale(Vec3::splat(1.02)),
            HarborJunkVis {
                base_pos: Vec3::new(cx + 12.5, cy + 0.04, cz + 28.0),
                base_yaw: -0.24,
                phase: 2.1,
                scale: 1.02,
            },
        ));

        // Quay lanterns, bronze censers & Three Gorges riverside peach/willow/pine trees
        for &(lx, lz) in &[(-14.0f32, 9.5f32), (-2.0, 9.5), (12.0, 9.5), (0.0, -5.0)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_stone_lantern.clone()),
                Transform::from_xyz(cx + lx, cy + 0.04, cz + lz),
            ));
        }
        for &(tx, tz, kind, sc, yaw) in BAIDI_GORGES_TREES {
            spawn_tree(commands, reg, cx + tx, cy - 0.04, cz + tz, kind, sc, yaw);
        }
        for &(lx, ly, lz, inten) in &[
            (cx, cy + 6.4, cz - 11.0, 48_000.0),
            (cx + 6.5, cy + 4.4, cz + 7.5, 36_000.0),
            (cx - 8.0, cy + 4.4, cz + 7.5, 36_000.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                PointLight {
                    color: Color::srgb(1.0, 0.84, 0.56),
                    intensity: inten,
                    range: 34.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(lx, ly, lz),
            ));
        }
    }

    // =========================================================================
    // Live HM08 Skinned Citizens for the Streamed Wave-4 Region (`6` Named Citizens per region!)
    // =========================================================================
    let hm08_pool = [
        tex.glb_m38_scholar_su.clone(),
        tex.glb_m38_heroine_linwan.clone(),
        tex.glb_m38_constable_zhan.clone(),
        tex.glb_m38_merchant_zhang.clone(),
    ];
    for (idx, rc) in sim.life_sim.regional_citizens.iter().enumerate() {
        if rc.region != target {
            continue;
        }
        let archetype = idx % hm08_pool.len();
        let glb_h = hm08_pool[archetype].clone();
        let x = rc.x_mm as f32 * 0.001;
        let y = rc.y_mm as f32 * 0.001 + 0.02;
        let z = rc.z_mm as f32 * 0.001;
        let yaw = (f32::from(rc.yaw_u16) / 65_536.0) * std::f32::consts::TAU;
        let stature = 0.955 + ((idx * 37 + archetype * 13) % 10) as f32 * 0.01;
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(rc.region),
            Wave1RegionalCitizenVis {
                citizen_idx: idx,
                archetype,
                base_y: y,
                last_x: x,
                last_z: z,
                anim_bound: false,
                last_walking: false,
            },
            WorldAssetRoot(glb_h),
            Transform::from_xyz(x, y, z)
                .with_rotation(Quat::from_rotation_y(-yaw))
                .with_scale(Vec3::splat(stature)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn yuelu_guqin_trestle_supports_full_zither_footprint_at_exact_serving_height() {
        let (hw, hd) = GUQIN_ZITHER_TRESTLE_HALF_XZ;
        assert!(hw >= 0.64 && hd >= 0.22);
        let mesh = build_relic_trestle_mesh(hw, hd, GUQIN_ZITHER_SUPPORT_HEIGHT_M);
        let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("yuelu guqin trestle missing positions");
        };
        let min_y = pos.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let max_y = pos.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
        assert!(min_y.abs() < 1e-4, "trestle must start at y=0, got {min_y}");
        assert!(
            (max_y - GUQIN_ZITHER_SUPPORT_HEIGHT_M).abs() < 1e-4,
            "trestle top {max_y} must equal guqin bottom {GUQIN_ZITHER_SUPPORT_HEIGHT_M}"
        );
    }
}
