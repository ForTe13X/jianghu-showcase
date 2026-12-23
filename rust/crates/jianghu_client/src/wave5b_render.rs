//! M96 Wave 5B Final Graduation — Four Song Empire Cities Completing `100.0%` 23/23 Circuits (`27 -> 31` Playable Regions!).
//!
//! Spawns on demand via `MacroRegionStreamer` (`<= 3` active macro-regions in VRAM simultaneously!):
//!   - **R28 `Bianhe Grand Canal Lock · 汴河运河大闸`** (`Jingdong West / 京东西路`, `+1,450 m, -1,600 m`, `y = 2.40 m`):
//!     Sculpted double pound-lock sluice & timber winch (`m96_bianhe_double_sluice_winch.glb`),
//!     Canal Grain Superintendent Hall, harbor crane, shimmering Bianhe Canal (`SongWaterMaterial`),
//!     buoyant imperial grain barges & 6 live HM08 lockkeepers and boatmen.
//!   - **R29 `Cangzhou Imperial Salt Granary · 沧州御河盐仓`** (`Hebei East / 河北东路`, `+1,550 m, -3,750 m`, `y = 3.20 m`):
//!     Sculpted maritime salt granary watchtower (`m96_cangzhou_salt_granary_tower.glb`),
//!     salt-tax customs hall, weighing scale desk, Imperial River (`御河`) waterfront with buoyant salt barges
//!     & 6 live HM08 salt commissioners and river pilots.
//!   - **R30 `Luzhou Tea-Horse Imperial Post · 庐州茶马驿城`** (`Huainan West / 淮南西路`, `+4,100 m, +500 m`, `y = 5.40 m`):
//!     Sculpted imperial tea-horse relay archway (`m96_luzhou_tea_horse_relay_arch.glb`),
//!     Courier & Tea Guild Hall, Lu'an tasting pavilion, dispatch notice board, Taihu karst hill outcrops
//!     & 6 live HM08 couriers, tea masters, and Huainan merchants.
//!   - **R31 `Zigong Zhuotong Bamboo Salt Well · 自贡卓筒盐井`** (`Zizhou / 梓州路`, `-3,400 m, +3,600 m`, `y = 7.60 m`):
//!     Sculpted Northern Song deep-drilled bamboo salt-well derrick (`m96_zigong_zhuotong_salt_derrick.glb`),
//!     twin-well Sichuan brine yard, brine-boiling salt kiln pavilion, karst crags, bamboo forest
//!     & 6 live HM08 salt-well drillers and Shu salt traders.

use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_sim::SimWorld;
use jianghu_world::{TreeKind, WorldRegionId};

use crate::{
    foliage_arch::{build_botanical_tree_meshes, tiled_box_mesh},
    textures::{ProceduralTextures, SongWaterExt, SongWaterMaterial, SongWaterParams},
    wave1_render::{Wave1RegionalCitizenVis, build_tiled_water_plane},
    world_render::{HarborJunkVis, OverworldGroundSlab, RegionEntityScope},
};

const BIANHE_TREES: &[(f32, f32, u8, f32, f32)] = &[
    (-23.0f32, 10.0f32, 3u8, 1.54f32, 0.4f32),
    (23.5, 10.5, 3, 1.56, 2.3),
    (-25.0, -5.0, 1, 1.58, 1.2),
    (24.5, -5.0, 0, 1.54, 2.6),
    (-21.0, 22.0, 1, 1.60, 0.8),
    (21.0, 22.0, 3, 1.58, 1.9),
];

const CANGZHOU_TREES: &[(f32, f32, u8, f32, f32)] = &[
    (-23.5f32, 9.5f32, 1u8, 1.56f32, 0.5f32),
    (23.5, 9.5, 3, 1.54, 2.2),
    (-24.5, -6.0, 2, 1.60, 1.3),
    (24.5, -6.0, 1, 1.58, 2.7),
    (-20.0, 22.0, 1, 1.62, 0.7),
    (20.0, 22.0, 2, 1.60, 2.0),
];

const LUZHOU_TREES: &[(f32, f32, u8, f32, f32)] = &[
    (-17.5f32, 7.5f32, 0u8, 1.54f32, 0.5f32),
    (18.0, 7.5, 1, 1.58, 2.2),
    (-19.5, -8.5, 1, 1.62, 1.1),
    (20.0, -9.0, 0, 1.58, 2.6),
    (-13.0, -21.5, 2, 1.66, 0.8),
    (13.0, -21.5, 1, 1.64, 1.9),
];

const ZIGONG_TREES: &[(f32, f32, u8, f32, f32)] = &[
    (-18.5f32, 8.0f32, 1u8, 1.56f32, 0.4f32),
    (18.5, 8.0, 2, 1.58, 2.3),
    (-20.0, -8.5, 2, 1.62, 1.2),
    (20.0, -9.0, 1, 1.60, 2.6),
    (-12.5, -21.5, 1, 1.66, 0.7),
    (12.5, -21.5, 2, 1.64, 1.9),
];

/// Authoritative `(center_xz, local_tree_specs)` table for Wave-5B outer regions (`R28–R31`).
#[cfg(test)]
pub(crate) fn macro_city_tree_specs(
    region: WorldRegionId,
) -> Option<crate::botaniq_flora::MacroCityTreeTable> {
    match region {
        WorldRegionId::BianheCanalLock => Some(((1_450.0, -1_600.0), BIANHE_TREES)),
        WorldRegionId::CangzhouSaltGranary => Some(((1_550.0, -3_750.0), CANGZHOU_TREES)),
        WorldRegionId::LuzhouTeaPost => Some(((4_100.0, 500.0), LUZHOU_TREES)),
        WorldRegionId::ZigongSaltWell => Some(((-3_400.0, 3_600.0), ZIGONG_TREES)),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub fn spawn_wave5b_single_region(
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
        base_color: Color::srgb(0.56, 0.65, 0.44),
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
        base_color: Color::srgb(0.73, 0.76, 0.69),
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
    let ashlar_wall_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.71, 0.70, 0.66),
        base_color_texture: Some(tex.cinema_ashlar_wall.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_ashlar_wall.normal.clone()),
        occlusion_texture: Some(tex.cinema_ashlar_wall.arm.clone()),
        perceptual_roughness: 0.82,
        ..default()
    });
    let river_silt_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.04, 0.12, 0.13),
        perceptual_roughness: 0.95,
        reflectance: 0.10,
        ..default()
    });

    // Botanical tree meshes shared cleanly across the spawned Wave 5B region
    let bark_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.54, 0.45, 0.35),
        base_color_texture: Some(tex.deep_bark.diffuse.clone()),
        normal_map_texture: Some(tex.deep_bark.normal.clone()),
        occlusion_texture: Some(tex.deep_bark.arm.clone()),
        perceptual_roughness: 0.92,
        ..default()
    });
    let autumn_leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.80, 0.38, 0.24),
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
    let willow_leaf_mat = materials.add(StandardMaterial {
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
    let (autumn_t, autumn_c) = build_botanical_tree_meshes(TreeKind::PeachBlossom);
    let (pine_t, pine_c) = build_botanical_tree_meshes(TreeKind::Pine);
    let (cypress_t, cypress_c) = build_botanical_tree_meshes(TreeKind::CliffCypress);
    let (willow_t, willow_c) = build_botanical_tree_meshes(TreeKind::Willow);
    let tree_meshes = [
        (meshes.add(autumn_t), meshes.add(autumn_c), autumn_leaf_mat),
        (
            meshes.add(pine_t),
            meshes.add(pine_c),
            pine_leaf_mat.clone(),
        ),
        (meshes.add(cypress_t), meshes.add(cypress_c), pine_leaf_mat),
        (meshes.add(willow_t), meshes.add(willow_c), willow_leaf_mat),
    ];
    let spawn_tree = |commands: &mut Commands,
                      reg: WorldRegionId,
                      x: f32,
                      y: f32,
                      z: f32,
                      kind: u8,
                      sc: f32,
                      yaw: f32| {
        if crate::botaniq_flora::flora_blocked_by_macro_interior(
            reg,
            x,
            z,
            crate::botaniq_flora::MACRO_INTERIOR_FLORA_MARGIN_M,
        ) {
            return;
        }
        let (tm, cm, lmat) = &tree_meshes[(kind as usize) % tree_meshes.len()];
        let tf = Transform::from_xyz(x, y, z)
            .with_rotation(Quat::from_rotation_y(yaw))
            .with_scale(Vec3::splat(sc));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(tm.clone()),
            MeshMaterial3d(bark_mat.clone()),
            tf,
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(cm.clone()),
            MeshMaterial3d(lmat.clone()),
            tf,
        ));
    };

    // =========================================================================
    // 1. R28 `Bianhe Grand Canal Lock · 汴河运河大闸` (`京东西路`, +1450, 2.4, -1600)
    // =========================================================================
    if target == WorldRegionId::BianheCanalLock {
        let reg = WorldRegionId::BianheCanalLock;
        let (cx, cy, cz) = (1_450.0f32, 2.40f32, -1_600.0f32);

        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(162.0, 0.36, 162.0, 12.0))),
            MeshMaterial3d(woodland_mat.clone()),
            Transform::from_xyz(cx, cy - 0.20, cz),
        ));
        // Sunlit flagstone canal quay strictly south of the north seawall (`cz - 10.5`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(78.0, 0.14, 44.0, 5.2))),
            MeshMaterial3d(flagstone_mat.clone()),
            Transform::from_xyz(cx, cy - 0.03, cz + 11.0),
        ));
        // Bianhe Canal stone retaining seawall (`cz - 10.5`) + animated jade canal water north!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(132.0, 0.68, 2.2, 4.0))),
            MeshMaterial3d(ashlar_wall_mat.clone()),
            Transform::from_xyz(cx, cy + 0.14, cz - 10.5),
        ));
        // Deep dark silt river-bed slab underneath Bianhe Canal so SongWaterMaterial reads as rich emerald jade!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(156.0, 0.08, 56.0, 10.0))),
            MeshMaterial3d(river_silt_mat.clone()),
            Transform::from_xyz(cx, cy + 0.01, cz - 39.0),
        ));
        let bianhe_water = water_materials.add(SongWaterMaterial {
            base: StandardMaterial {
                base_color: Color::srgba(0.038, 0.23, 0.23, 0.92),
                perceptual_roughness: 0.22,
                reflectance: 0.34,
                alpha_mode: AlphaMode::Blend,
                ..default()
            },
            extension: SongWaterExt {
                water: SongWaterParams {
                    deep_color: Vec4::new(0.010, 0.112, 0.128, 1.05),
                    shallow_color: Vec4::new(0.042, 0.252, 0.235, 0.88),
                    flow_params: Vec4::new(0.78, 0.18, 0.26, 0.14),
                    bounds_z: Vec4::new(cz - 68.0, cz - 11.0, 0.65, 0.0),
                    ..default()
                },
                water_normal_map: tex.water_normal.clone(),
            },
        });
        water_handles.push(bianhe_water.clone());
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            NotShadowCaster,
            Mesh3d(meshes.add(build_tiled_water_plane(156.0, 56.0, 2.8))),
            MeshMaterial3d(bianhe_water),
            Transform::from_xyz(cx, cy + 0.10, cz - 39.0),
        ));

        // HERO CENTERPIECE: Sculpted M96 Bianhe Double Pound-Lock Sluice & Timber Winch Gate!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m96_bianhe_double_sluice_winch.clone()),
            Transform::from_xyz(cx - 0.6, cy + 0.04, cz - 2.2)
                .with_rotation(Quat::from_rotation_y(0.14)),
        ));
        // Canal Grain Superintendent Hall & East Wharf Cargo Crane
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_emei_golden_hall.clone()),
            Transform::from_xyz(cx - 15.5, cy + 0.04, cz - 2.8)
                .with_rotation(Quat::from_rotation_y(0.28))
                .with_scale(Vec3::splat(0.72)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m56_harbor_crane.clone()),
            Transform::from_xyz(cx + 12.5, cy + 0.04, cz - 7.8)
                .with_rotation(Quat::from_rotation_y(0.20))
                .with_scale(Vec3::splat(0.88)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_rest_pavilion.clone()),
            Transform::from_xyz(cx + 15.5, cy + 0.04, cz + 6.5)
                .with_rotation(Quat::from_rotation_y(-0.36))
                .with_scale(Vec3::splat(1.04)),
        ));
        // Buoyant Imperial Grain Barge & Canal Ferry floating on the Bianhe Canal behind the sluice!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_grain_barge.clone()),
            Transform::from_xyz(cx + 6.5, cy + 0.04, cz - 20.0)
                .with_rotation(Quat::from_rotation_y(-0.12))
                .with_scale(Vec3::splat(1.06)),
            HarborJunkVis {
                base_pos: Vec3::new(cx + 6.5, cy + 0.04, cz - 20.0),
                base_yaw: -0.12,
                phase: 0.7,
                scale: 1.06,
            },
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m69_westlake_huafang.clone()),
            Transform::from_xyz(cx - 12.0, cy + 0.04, cz - 24.5)
                .with_rotation(Quat::from_rotation_y(0.18))
                .with_scale(Vec3::splat(0.96)),
            HarborJunkVis {
                base_pos: Vec3::new(cx - 12.0, cy + 0.04, cz - 24.5),
                base_yaw: 0.18,
                phase: 2.1,
                scale: 0.96,
            },
        ));
        for &(lx, lz) in &[(-8.5f32, 8.0f32), (8.5, 8.0), (-8.5, -7.0), (8.5, -7.0)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_stone_lantern.clone()),
                Transform::from_xyz(cx + lx, cy + 0.04, cz + lz),
            ));
        }
        for &(bx, bz) in &[(-5.2f32, 3.0f32), (5.2, 3.0)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m44_incense_brazier.clone()),
                Transform::from_xyz(cx + bx, cy + 0.04, cz + bz).with_scale(Vec3::splat(1.06)),
            ));
        }
        for &(tx, tz, kind, sc, yaw) in BIANHE_TREES {
            spawn_tree(commands, reg, cx + tx, cy - 0.04, cz + tz, kind, sc, yaw);
        }
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            PointLight {
                color: Color::srgb(1.0, 0.84, 0.56),
                intensity: 34_000.0,
                range: 30.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(cx - 0.6, cy + 4.4, cz - 0.8),
        ));
    }

    // =========================================================================
    // 2. R29 `Cangzhou Imperial Salt Granary · 沧州御河盐仓` (`河北东路`, +1550, 3.2, -3750)
    // =========================================================================
    if target == WorldRegionId::CangzhouSaltGranary {
        let reg = WorldRegionId::CangzhouSaltGranary;
        let (cx, cy, cz) = (1_550.0f32, 3.20f32, -3_750.0f32);

        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(162.0, 0.36, 162.0, 12.0))),
            MeshMaterial3d(woodland_mat.clone()),
            Transform::from_xyz(cx, cy - 0.20, cz),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(78.0, 0.14, 44.0, 5.2))),
            MeshMaterial3d(courtyard_mat.clone()),
            Transform::from_xyz(cx, cy - 0.03, cz + 10.5),
        ));
        // Imperial River (`御河`) stone embankment (`cz - 11.5`) + Bohai salt transport waterway north!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(132.0, 0.70, 2.2, 4.0))),
            MeshMaterial3d(ashlar_wall_mat.clone()),
            Transform::from_xyz(cx, cy + 0.14, cz - 11.5),
        ));
        // Deep dark silt river-bed slab underneath Imperial River (`御河`) for authentic deep teal-jade water!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(156.0, 0.08, 56.0, 10.0))),
            MeshMaterial3d(river_silt_mat),
            Transform::from_xyz(cx, cy + 0.01, cz - 40.0),
        ));
        let yuhe_water = water_materials.add(SongWaterMaterial {
            base: StandardMaterial {
                base_color: Color::srgba(0.035, 0.21, 0.24, 0.92),
                perceptual_roughness: 0.22,
                reflectance: 0.34,
                alpha_mode: AlphaMode::Blend,
                ..default()
            },
            extension: SongWaterExt {
                water: SongWaterParams {
                    deep_color: Vec4::new(0.010, 0.105, 0.135, 1.05),
                    shallow_color: Vec4::new(0.038, 0.240, 0.242, 0.88),
                    flow_params: Vec4::new(0.80, 0.18, 0.26, 0.14),
                    bounds_z: Vec4::new(cz - 68.0, cz - 12.0, 0.65, 0.0),
                    ..default()
                },
                water_normal_map: tex.water_normal.clone(),
            },
        });
        water_handles.push(yuhe_water.clone());
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            NotShadowCaster,
            Mesh3d(meshes.add(build_tiled_water_plane(156.0, 56.0, 2.8))),
            MeshMaterial3d(yuhe_water),
            Transform::from_xyz(cx, cy + 0.10, cz - 40.0),
        ));

        // HERO CENTERPIECE: Sculpted M96 Cangzhou Imperial Salt Granary Watchtower (`沧州御河盐仓楼`)!
        // Rotate by PI so front timber doorway, brass plaque, stone steps & stacked salt bales face the south plaza!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m96_cangzhou_salt_granary_tower.clone()),
            Transform::from_xyz(cx - 0.8, cy + 0.04, cz - 2.6)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI + 0.18)),
        ));
        // Salt-Tax Customs Hall, Guild Scale Desk & Harbor Salt Crane
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_emei_golden_hall.clone()),
            Transform::from_xyz(cx - 15.5, cy + 0.04, cz - 4.0)
                .with_rotation(Quat::from_rotation_y(0.24))
                .with_scale(Vec3::splat(0.72)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m95_guild_commission_scale_desk.clone()),
            Transform::from_xyz(cx + 6.4, cy + 0.04, cz + 1.8)
                .with_rotation(Quat::from_rotation_y(-0.24)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m56_harbor_crane.clone()),
            Transform::from_xyz(cx + 13.5, cy + 0.04, cz - 8.5)
                .with_rotation(Quat::from_rotation_y(0.18))
                .with_scale(Vec3::splat(0.88)),
        ));
        // Buoyant salt-tribute barges along the Imperial River
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_grain_barge.clone()),
            Transform::from_xyz(cx + 8.5, cy + 0.04, cz - 21.5)
                .with_rotation(Quat::from_rotation_y(-0.16))
                .with_scale(Vec3::splat(1.06)),
            HarborJunkVis {
                base_pos: Vec3::new(cx + 8.5, cy + 0.04, cz - 21.5),
                base_yaw: -0.16,
                phase: 1.4,
                scale: 1.06,
            },
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m69_westlake_huafang.clone()),
            Transform::from_xyz(cx - 10.5, cy + 0.04, cz - 25.0)
                .with_rotation(Quat::from_rotation_y(0.22))
                .with_scale(Vec3::splat(0.96)),
            HarborJunkVis {
                base_pos: Vec3::new(cx - 10.5, cy + 0.04, cz - 25.0),
                base_yaw: 0.22,
                phase: 2.8,
                scale: 0.96,
            },
        ));
        for &(lx, lz) in &[(-9.0f32, 8.5f32), (9.5, 8.5), (-8.5, -7.5), (9.0, -7.5)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_stone_lantern.clone()),
                Transform::from_xyz(cx + lx, cy + 0.04, cz + lz),
            ));
        }
        for &(tx, tz, kind, sc, yaw) in CANGZHOU_TREES {
            spawn_tree(commands, reg, cx + tx, cy - 0.04, cz + tz, kind, sc, yaw);
        }
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            PointLight {
                color: Color::srgb(1.0, 0.85, 0.58),
                intensity: 34_000.0,
                range: 30.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(cx - 0.8, cy + 4.6, cz - 0.8),
        ));
    }

    // =========================================================================
    // 3. R30 `Luzhou Tea-Horse Imperial Post · 庐州茶马驿城` (`淮南西路`, +4100, 5.4, +500)
    // =========================================================================
    if target == WorldRegionId::LuzhouTeaPost {
        let reg = WorldRegionId::LuzhouTeaPost;
        let (cx, cy, cz) = (4_100.0f32, 5.40f32, 500.0f32);

        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(162.0, 0.36, 162.0, 12.0))),
            MeshMaterial3d(woodland_mat.clone()),
            Transform::from_xyz(cx, cy - 0.20, cz),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(74.0, 0.14, 62.0, 5.0))),
            MeshMaterial3d(courtyard_mat),
            Transform::from_xyz(cx, cy - 0.03, cz),
        ));
        // Sculpted Huainan hill outcrops framing the northern relay horizon (clear of east pavilion roof!)
        for &(rx, rz, sx, sy, sz, yaw) in &[
            (-24.0f32, -20.5f32, 3.0f32, 4.0f32, 2.6f32, 0.45f32),
            (26.5, -22.5, 3.1, 4.2, 2.7, -0.52),
            (-29.5, -14.0, 2.3, 2.8, 2.1, 1.42),
            (31.0, -14.5, 2.3, 2.9, 2.2, -1.35),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_taihu_rock.clone()),
                Transform::from_xyz(cx + rx, cy - 0.10, cz + rz)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::new(sx, sy, sz)),
            ));
        }

        // HERO CENTERPIECE: Sculpted M96 Luzhou Tea-Horse Imperial Relay Archway (`庐州茶马驿牌坊`)!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m96_luzhou_tea_horse_relay_arch.clone()),
            Transform::from_xyz(cx, cy + 0.04, cz + 1.5),
        ));
        // Imperial Courier & Tea Guild Hall behind the arch + Lu'an Tasting Pavilion + Dispatch Board
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_emei_golden_hall.clone()),
            Transform::from_xyz(cx, cy + 0.04, cz - 13.5).with_scale(Vec3::splat(0.76)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_rest_pavilion.clone()),
            Transform::from_xyz(cx + 15.0, cy + 0.04, cz - 3.5)
                .with_rotation(Quat::from_rotation_y(-0.34))
                .with_scale(Vec3::splat(1.06)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m95_imperial_bounty_notice_board.clone()),
            Transform::from_xyz(cx - 9.5, cy + 0.04, cz + 3.0)
                .with_rotation(Quat::from_rotation_y(0.32)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m47_guzheng_stage.clone()),
            Transform::from_xyz(cx - 13.5, cy + 0.04, cz - 5.5)
                .with_rotation(Quat::from_rotation_y(0.42))
                .with_scale(Vec3::splat(1.02)),
        ));
        for &(lx, lz) in &[(-8.5f32, 9.0f32), (8.5, 9.0), (-8.5, -5.5), (8.5, -5.5)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_stone_lantern.clone()),
                Transform::from_xyz(cx + lx, cy + 0.04, cz + lz),
            ));
        }
        for &(bx, bz) in &[(-5.2f32, -4.5f32), (5.2, -4.5)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m44_incense_brazier.clone()),
                Transform::from_xyz(cx + bx, cy + 0.04, cz + bz).with_scale(Vec3::splat(1.06)),
            ));
        }
        for &(tx, tz, kind, sc, yaw) in LUZHOU_TREES {
            spawn_tree(commands, reg, cx + tx, cy - 0.04, cz + tz, kind, sc, yaw);
        }
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            PointLight {
                color: Color::srgb(1.0, 0.86, 0.58),
                intensity: 32_000.0,
                range: 28.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(cx, cy + 4.4, cz + 1.0),
        ));
    }

    // =========================================================================
    // 4. R31 `Zigong Zhuotong Bamboo Salt Well · 自贡卓筒盐井` (`梓州路`, -3400, 7.6, +3600)
    // =========================================================================
    if target == WorldRegionId::ZigongSaltWell {
        let reg = WorldRegionId::ZigongSaltWell;
        let (cx, cy, cz) = (-3_400.0f32, 7.60f32, 3_600.0f32);

        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(162.0, 0.36, 162.0, 12.0))),
            MeshMaterial3d(woodland_mat),
            Transform::from_xyz(cx, cy - 0.20, cz),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(74.0, 0.14, 60.0, 5.0))),
            MeshMaterial3d(mossy_flagstone_mat),
            Transform::from_xyz(cx, cy - 0.03, cz),
        ));
        // Sichuan karst valley rock crags framing the northern bamboo canyon (clear of east salt-kiln pavilion!)
        for &(rx, rz, sx, sy, sz, yaw) in &[
            (-24.5f32, -20.5f32, 3.2f32, 4.5f32, 2.8f32, 0.40f32),
            (26.5, -22.5, 3.2, 4.4, 2.9, -0.58),
            (-29.5, -14.0, 2.5, 3.2, 2.2, 1.95),
            (31.0, -14.5, 2.4, 3.1, 2.2, -1.68),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_taihu_rock.clone()),
                Transform::from_xyz(cx + rx, cy - 0.10, cz + rz)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::new(sx, sy, sz)),
            ));
        }

        // HERO CENTERPIECE: Sculpted M96 Zigong Zhuotong Bamboo Salt-Well Derrick (`自贡卓筒天车盐井`)!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m96_zigong_zhuotong_salt_derrick.clone()),
            Transform::from_xyz(cx - 0.5, cy + 0.04, cz - 2.0)
                .with_rotation(Quat::from_rotation_y(0.22)),
        ));
        // Second bamboo derrick on the west brine terrace (authentic multi-well Shu salt valley!)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m96_zigong_zhuotong_salt_derrick.clone()),
            Transform::from_xyz(cx - 12.5, cy + 0.04, cz - 9.5)
                .with_rotation(Quat::from_rotation_y(-0.24))
                .with_scale(Vec3::splat(0.90)),
        ));
        // Zizhou Salt Guild Exchange Hall, Brine-Boiling Pavilion & Salt-Pan Drying Racks
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_emei_golden_hall.clone()),
            Transform::from_xyz(cx + 1.5, cy + 0.04, cz - 17.5).with_scale(Vec3::splat(0.72)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_rest_pavilion.clone()),
            Transform::from_xyz(cx + 13.5, cy + 0.04, cz - 6.0)
                .with_rotation(Quat::from_rotation_y(-0.34))
                .with_scale(Vec3::splat(1.06)),
        ));
        for &(kx, kz, yaw) in &[(-11.0f32, 3.8f32, 0.36f32), (9.5, 4.2, -0.34)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m48_dragon_kiln_rack.clone()),
                Transform::from_xyz(cx + kx, cy + 0.04, cz + kz)
                    .with_rotation(Quat::from_rotation_y(yaw)),
            ));
        }
        for &(lx, lz) in &[(-8.5f32, 9.0f32), (8.5, 9.0), (-8.5, -6.0), (8.5, -6.0)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_stone_lantern.clone()),
                Transform::from_xyz(cx + lx, cy + 0.04, cz + lz),
            ));
        }
        for &(bx, bz) in &[(-4.8f32, 3.2f32), (5.2, 3.2)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m44_incense_brazier.clone()),
                Transform::from_xyz(cx + bx, cy + 0.04, cz + bz).with_scale(Vec3::splat(1.06)),
            ));
        }
        for &(tx, tz, kind, sc, yaw) in ZIGONG_TREES {
            spawn_tree(commands, reg, cx + tx, cy - 0.04, cz + tz, kind, sc, yaw);
        }
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            PointLight {
                color: Color::srgb(1.0, 0.80, 0.48),
                intensity: 34_000.0,
                range: 30.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(cx - 0.5, cy + 4.2, cz - 0.4),
        ));
    }

    // =========================================================================
    // Live HM08 Skinned Citizens for the Streamed Wave-5B Region (`6` Citizens per city!)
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
