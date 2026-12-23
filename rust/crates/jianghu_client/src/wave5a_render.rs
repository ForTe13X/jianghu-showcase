//! M94 Wave 5A Corridor City Graduations — Three Iconic Song Cities (`24 -> 27` Playable Regions!).
//!
//! Spawns on demand via `MacroRegionStreamer` (`<= 3` active macro-regions in VRAM simultaneously!):
//!   - **R25 `Jingdezhen Imperial Kilns · 景德镇御窑`** (`Jiangnan East / 江南东路`, `+3,600 m, +2,400 m`, `y = 4.60 m`):
//!     Sculpted vaulted brick dragon-kiln & Qingbai porcelain drying rack (`m94_jingdezhen_dragon_kiln_chimney.glb`),
//!     Imperial Porcelain Inspector Hall (`御窑署`), flanking stoneware workshops, Chang River porcelain barge wharf
//!     (`SongWaterMaterial`), lantern promenade & 6 live HM08 Song kiln masters & porcelain merchants.
//!   - **R26 `Wuchang Yellow Crane Tower · 武昌黄鹤楼`** (`Jinghu North / 荆湖北路`, `-400 m, +1,750 m`, `y = 8.40 m`):
//!     Sculpted Yellow Crane Chu bronze bell pavilion (`m94_yellow_crane_bronze_bell_tower.glb`),
//!     elevated Yangtze bluff multi-tier pagoda hall (`黄鹤楼`), emerald Yangtze-Han confluence waterfront
//!     (`SongWaterMaterial` + buoyant grain ferry & painted Huafang), poetry terrace lanterns & 6 live HM08 citizens.
//!   - **R27 `Lushan White Deer Academy · 庐山白鹿洞`** (`Jiangnan West / 江南西路`, `+3,400 m, +4,200 m`, `y = 12.60 m`):
//!     Sculpted moss-weathered Lushan granite academy gate (`m94_lushan_white_deer_stone_gate.glb`),
//!     Classical White Deer Lecture Hall (`白鹿洞礼圣殿`), mountain pine, crimson maple & bamboo sanctuary groves,
//!     granite cliff crags, stone lanterns, incense censers & 6 live HM08 scholars & cloud-mist tea masters.

use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_sim::SimWorld;
use jianghu_world::{TreeKind, WorldRegionId};

use crate::{
    foliage_arch::{build_botanical_tree_meshes, tiled_box_mesh},
    textures::{ProceduralTextures, SongWaterExt, SongWaterMaterial, SongWaterParams},
    wave1_render::{Wave1RegionalCitizenVis, build_tiled_water_plane},
    world_render::{HarborJunkVis, OverworldGroundSlab, RegionEntityScope},
};

/// Hero scale for Wuchang's towering Yellow Crane main pagoda (`20.9 m * 1.35 ~= 28.2 m`) so
/// the `320..190 m` horizon skyline proxy dissolves seamlessly into the real 3D landmark (`V5b`).
pub const WUCHANG_YELLOW_CRANE_PAGODA_SCALE: f32 = 1.35;
/// Local XZ offset `(dx_m, dz_m)` of Wuchang's `1.35×` Yellow Crane Pagoda relative to the city
/// anchor `(-400, 1750)`, keeping `>= 3.2 m` clean clearance north of the M102 cutaway hall (`V2b`).
pub const WUCHANG_YELLOW_CRANE_PAGODA_OFFSET_XZ_M: (f32, f32) = (-11.5, -28.5);

const JINGDEZHEN_TREES: &[(f32, f32, u8, f32, f32)] = &[
    (-22.0f32, 11.0f32, 3u8, 1.50f32, 0.4f32),
    (22.0, 11.0, 3, 1.52, 2.1),
    (-24.0, -10.0, 0, 1.56, 1.0),
    (24.0, -10.0, 1, 1.58, 2.5),
    (-16.0, -24.0, 1, 1.62, 0.7),
    (16.0, -24.0, 0, 1.58, 1.8),
];

const WUCHANG_TREES: &[(f32, f32, u8, f32, f32)] = &[
    (-23.0f32, 8.0f32, 3u8, 1.54f32, 0.3f32),
    (23.0, 8.0, 3, 1.56, 2.4),
    (-24.0, -10.0, 0, 1.58, 1.2),
    (24.0, -10.0, 1, 1.58, 2.8),
    (-16.0, -26.0, 1, 1.66, 0.6),
    (16.0, -26.0, 2, 1.62, 1.9),
];

const LUSHAN_TREES: &[(f32, f32, u8, f32, f32)] = &[
    (-16.5f32, 7.0f32, 0u8, 1.54f32, 0.5f32),
    (17.5, 7.5, 1, 1.58, 2.2),
    (-18.0, -7.5, 1, 1.64, 1.1),
    (20.0, -9.5, 0, 1.58, 2.6),
    (-12.0, -21.0, 2, 1.66, 0.8),
    (12.0, -21.0, 1, 1.64, 1.9),
];

/// Authoritative `(center_xz, local_tree_specs)` table for Wave-5A outer regions (`R25–R27`).
#[cfg(test)]
pub(crate) fn macro_city_tree_specs(
    region: WorldRegionId,
) -> Option<crate::botaniq_flora::MacroCityTreeTable> {
    match region {
        WorldRegionId::JingdezhenKiln => Some(((3_600.0, 2_400.0), JINGDEZHEN_TREES)),
        WorldRegionId::WuchangYellowCrane => Some(((-400.0, 1_750.0), WUCHANG_TREES)),
        WorldRegionId::LushanWhiteDeer => Some(((3_400.0, 4_200.0), LUSHAN_TREES)),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub fn spawn_wave5a_single_region(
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
    let cliff_granite_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.58, 0.57, 0.53),
        base_color_texture: Some(tex.cinema_cliff_granite.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_cliff_granite.normal.clone()),
        occlusion_texture: Some(tex.cinema_cliff_granite.arm.clone()),
        perceptual_roughness: 0.88,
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

    // Botanical tree meshes shared cleanly across the spawned Wave 5A region
    let bark_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.54, 0.45, 0.35),
        base_color_texture: Some(tex.deep_bark.diffuse.clone()),
        normal_map_texture: Some(tex.deep_bark.normal.clone()),
        occlusion_texture: Some(tex.deep_bark.arm.clone()),
        perceptual_roughness: 0.92,
        ..default()
    });
    let maple_leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.80, 0.34, 0.22),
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
    let (maple_t, maple_c) = build_botanical_tree_meshes(TreeKind::PeachBlossom);
    let (pine_t, pine_c) = build_botanical_tree_meshes(TreeKind::Pine);
    let (cypress_t, cypress_c) = build_botanical_tree_meshes(TreeKind::CliffCypress);
    let (willow_t, willow_c) = build_botanical_tree_meshes(TreeKind::Willow);
    let tree_meshes = [
        (meshes.add(maple_t), meshes.add(maple_c), maple_leaf_mat),
        (
            meshes.add(pine_t),
            meshes.add(pine_c),
            pine_leaf_mat.clone(),
        ),
        (meshes.add(cypress_t), meshes.add(cypress_c), pine_leaf_mat),
        (meshes.add(willow_t), meshes.add(willow_c), green_leaf_mat),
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
    // 1. R25 `Jingdezhen Imperial Kilns · 景德镇御窑` (`江南东路`, +3600, 4.6, +2400)
    // =========================================================================
    if target == WorldRegionId::JingdezhenKiln {
        let reg = WorldRegionId::JingdezhenKiln;
        let (cx, cy, cz) = (3_600.0f32, 4.60f32, 2_400.0f32);

        // Woodland apron & stepped Imperial Kiln Courtyard terrace
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(160.0, 0.36, 160.0, 12.0))),
            MeshMaterial3d(woodland_mat.clone()),
            Transform::from_xyz(cx, cy - 0.20, cz),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(76.0, 0.14, 54.0, 5.2))),
            MeshMaterial3d(flagstone_mat.clone()),
            Transform::from_xyz(cx, cy - 0.03, cz - 2.0),
        ));
        // Chang River stone quay retaining curb (`cz + 22.0`) + animated porcelain shipping river south of quay
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(120.0, 0.62, 2.2, 4.0))),
            MeshMaterial3d(ashlar_wall_mat.clone()),
            Transform::from_xyz(cx, cy + 0.12, cz + 23.0),
        ));
        let chang_water = water_materials.add(SongWaterMaterial {
            base: StandardMaterial {
                base_color: Color::srgba(0.14, 0.36, 0.38, 0.92),
                perceptual_roughness: 0.16,
                reflectance: 0.65,
                alpha_mode: AlphaMode::Blend,
                ..default()
            },
            extension: SongWaterExt {
                water: SongWaterParams {
                    deep_color: Vec4::new(0.022, 0.135, 0.165, 1.0),
                    shallow_color: Vec4::new(0.082, 0.320, 0.305, 0.88),
                    flow_params: Vec4::new(0.95, 0.22, 0.28, 0.14),
                    bounds_z: Vec4::new(cz + 23.5, cz + 78.0, 0.65, 0.0),
                    ..default()
                },
                water_normal_map: tex.water_normal.clone(),
            },
        });
        water_handles.push(chang_water.clone());
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            NotShadowCaster,
            Mesh3d(meshes.add(build_tiled_water_plane(148.0, 52.0, 6.0))),
            MeshMaterial3d(chang_water),
            Transform::from_xyz(cx, cy + 0.10, cz + 50.0),
        ));

        // HERO CENTERPIECE: Sculpted M94 Jingdezhen Vaulted Dragon-Kiln & Qingbai Porcelain Rack!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m94_jingdezhen_dragon_kiln_chimney.clone()),
            Transform::from_xyz(cx - 1.5, cy + 0.04, cz - 2.5)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI + 0.18)),
        ));
        // Secondary dragon-kiln workshop battery on the east terrace
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m94_jingdezhen_dragon_kiln_chimney.clone()),
            Transform::from_xyz(cx + 12.5, cy + 0.04, cz - 7.5)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI - 0.28))
                .with_scale(Vec3::splat(0.92)),
        ));
        // Imperial Porcelain Superintendent Hall & Celadon Drying Racks
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_emei_golden_hall.clone()),
            Transform::from_xyz(cx - 1.0, cy + 0.04, cz - 19.0).with_scale(Vec3::splat(0.76)),
        ));
        for &(kx, kz, yaw) in &[
            (-11.5f32, 3.5f32, 0.35f32),
            (9.0, 4.0, -0.35),
            (-13.5, -6.0, 0.62),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m48_dragon_kiln_rack.clone()),
                Transform::from_xyz(cx + kx, cy + 0.04, cz + kz)
                    .with_rotation(Quat::from_rotation_y(yaw)),
            ));
        }
        // Porcelain cargo crane & buoyant porcelain river barge on the Chang River
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m56_harbor_crane.clone()),
            Transform::from_xyz(cx + 13.5, cy + 0.04, cz + 19.0)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI))
                .with_scale(Vec3::splat(0.86)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_grain_barge.clone()),
            Transform::from_xyz(cx + 3.0, cy + 0.04, cz + 31.5)
                .with_rotation(Quat::from_rotation_y(-0.14))
                .with_scale(Vec3::splat(1.04)),
            HarborJunkVis {
                base_pos: Vec3::new(cx + 3.0, cy + 0.04, cz + 31.5),
                base_yaw: -0.14,
                phase: 1.2,
                scale: 1.04,
            },
        ));
        for &(lx, lz) in &[(-9.0f32, 9.5f32), (8.5, 9.5), (-8.0, -9.0), (8.0, -9.0)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_stone_lantern.clone()),
                Transform::from_xyz(cx + lx, cy + 0.04, cz + lz),
            ));
        }
        for &(tx, tz, kind, sc, yaw) in JINGDEZHEN_TREES {
            spawn_tree(commands, reg, cx + tx, cy - 0.04, cz + tz, kind, sc, yaw);
        }
        for &(lx, ly, lz, inten) in &[
            (cx - 1.5, cy + 3.8, cz - 0.5, 34_000.0),
            (cx + 12.5, cy + 3.6, cz - 5.5, 28_000.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                PointLight {
                    color: Color::srgb(1.0, 0.78, 0.46),
                    intensity: inten,
                    range: 28.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(lx, ly, lz),
            ));
        }
    }

    // =========================================================================
    // 2. R26 `Wuchang Yellow Crane Tower · 武昌黄鹤楼` (`荆湖北路`, -400, 8.4, +1750)
    // =========================================================================
    if target == WorldRegionId::WuchangYellowCrane {
        let reg = WorldRegionId::WuchangYellowCrane;
        let (cx, cy, cz) = (-400.0f32, 8.40f32, 1_750.0f32);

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
            Mesh3d(meshes.add(tiled_box_mesh(78.0, 0.14, 46.0, 5.2))),
            MeshMaterial3d(courtyard_mat.clone()),
            Transform::from_xyz(cx, cy - 0.03, cz - 6.0),
        ));
        // Yangtze River stone balustrade seawall (`cz + 15.5`) + emerald Yangtze-Han confluence water south!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(124.0, 0.72, 2.2, 4.0))),
            MeshMaterial3d(ashlar_wall_mat.clone()),
            Transform::from_xyz(cx, cy + 0.14, cz + 15.5),
        ));
        let han_water = water_materials.add(SongWaterMaterial {
            base: StandardMaterial {
                base_color: Color::srgba(0.11, 0.34, 0.37, 0.92),
                perceptual_roughness: 0.16,
                reflectance: 0.68,
                alpha_mode: AlphaMode::Blend,
                ..default()
            },
            extension: SongWaterExt {
                water: SongWaterParams {
                    deep_color: Vec4::new(0.018, 0.125, 0.160, 1.02),
                    shallow_color: Vec4::new(0.072, 0.315, 0.295, 0.88),
                    flow_params: Vec4::new(1.12, 0.24, 0.30, 0.15),
                    bounds_z: Vec4::new(cz + 16.0, cz + 78.0, 0.70, 0.0),
                    ..default()
                },
                water_normal_map: tex.water_normal.clone(),
            },
        });
        water_handles.push(han_water.clone());
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            NotShadowCaster,
            Mesh3d(meshes.add(build_tiled_water_plane(156.0, 62.0, 6.0))),
            MeshMaterial3d(han_water),
            Transform::from_xyz(cx, cy + 0.10, cz + 46.5),
        ));

        // HERO CENTERPIECE: Sculpted M94 Yellow Crane Chu Bronze Bell Tower (`黄鹤楼鸣钟亭`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m94_yellow_crane_bronze_bell_tower.clone()),
            Transform::from_xyz(cx + 0.5, cy + 0.04, cz - 3.5)
                .with_rotation(Quat::from_rotation_y(0.16)),
        ));
        // Towering 3-tier Yellow Crane main pagoda behind on Snake Hill bluff (`~28.2 m`, `V5b`/`V2b`)!
        let (pagoda_dx, pagoda_dz) = WUCHANG_YELLOW_CRANE_PAGODA_OFFSET_XZ_M;
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m69_leifeng_pagoda.clone()),
            Transform::from_xyz(cx + pagoda_dx, cy + 0.04, cz + pagoda_dz)
                .with_scale(Vec3::splat(WUCHANG_YELLOW_CRANE_PAGODA_SCALE)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_rest_pavilion.clone()),
            Transform::from_xyz(cx + 15.0, cy + 0.04, cz - 8.5)
                .with_rotation(Quat::from_rotation_y(-0.34))
                .with_scale(Vec3::splat(1.08)),
        ));
        // Buoyant Yangtze poetry Huafang & nine-province grain barge floating cleanly south of seawall
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m69_westlake_huafang.clone()),
            Transform::from_xyz(cx - 9.0, cy + 0.04, cz + 25.5)
                .with_rotation(Quat::from_rotation_y(0.20))
                .with_scale(Vec3::splat(0.96)),
            HarborJunkVis {
                base_pos: Vec3::new(cx - 9.0, cy + 0.04, cz + 25.5),
                base_yaw: 0.20,
                phase: 0.5,
                scale: 0.96,
            },
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_grain_barge.clone()),
            Transform::from_xyz(cx + 12.0, cy + 0.04, cz + 30.0)
                .with_rotation(Quat::from_rotation_y(-0.18))
                .with_scale(Vec3::splat(1.04)),
            HarborJunkVis {
                base_pos: Vec3::new(cx + 12.0, cy + 0.04, cz + 30.0),
                base_yaw: -0.18,
                phase: 2.3,
                scale: 1.04,
            },
        ));
        for &(lx, lz) in &[(-9.5f32, 9.5f32), (10.5, 9.5), (-7.5, -8.0), (8.5, -8.0)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_stone_lantern.clone()),
                Transform::from_xyz(cx + lx, cy + 0.04, cz + lz),
            ));
        }
        for &(bx, bz) in &[(-4.8f32, 2.5f32), (5.8, 2.5)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m44_incense_brazier.clone()),
                Transform::from_xyz(cx + bx, cy + 0.04, cz + bz).with_scale(Vec3::splat(1.08)),
            ));
        }
        for &(tx, tz, kind, sc, yaw) in WUCHANG_TREES {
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
            Transform::from_xyz(cx + 0.5, cy + 4.2, cz - 1.5),
        ));
    }

    // =========================================================================
    // 3. R27 `Lushan White Deer Academy · 庐山白鹿洞` (`江南西路`, +3400, 12.6, +4200)
    // =========================================================================
    if target == WorldRegionId::LushanWhiteDeer {
        let reg = WorldRegionId::LushanWhiteDeer;
        let (cx, cy, cz) = (3_400.0f32, 12.60f32, 4_200.0f32);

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
            Mesh3d(meshes.add(tiled_box_mesh(70.0, 0.14, 62.0, 5.0))),
            MeshMaterial3d(mossy_flagstone_mat),
            Transform::from_xyz(cx, cy - 0.03, cz),
        ));
        // Lushan Five-Old-Peaks organic sculpted Taihu granite crag outcrops & mountain pine clusters
        // (zero boxy rectangular slabs — authentic jagged Song mountain monolith silhouettes!)
        for &(rx, rz, sx, sy, sz, yaw) in &[
            (-22.5f32, -16.5f32, 3.2f32, 4.4f32, 2.8f32, 0.42f32),
            (-18.5, -20.0, 2.6, 3.6, 2.4, 1.35),
            (-26.0, -11.5, 2.4, 3.0, 2.2, 2.18),
            (22.5, -16.0, 3.3, 4.6, 2.9, -0.54),
            (18.5, -19.5, 2.7, 3.7, 2.5, -1.62),
            (26.0, -11.0, 2.4, 3.1, 2.3, 0.88),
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
        // Keep `cliff_granite_mat` cleanly utilized as subtle stepped stone plinths beneath the academy braziers
        for &(bx, bz) in &[(-5.4f32, -4.5f32), (5.4, -4.5)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(1.55, 0.16, 1.55, 1.2))),
                MeshMaterial3d(cliff_granite_mat.clone()),
                Transform::from_xyz(cx + bx, cy + 0.04, cz + bz),
            ));
        }

        // HERO CENTERPIECE: Sculpted M94 Lushan White Deer Grotto Stone Academy Gate (`白鹿洞石牌坊`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m94_lushan_white_deer_stone_gate.clone()),
            Transform::from_xyz(cx, cy + 0.04, cz + 2.5),
        ));
        // Classical White Deer Lecture Hall (`礼圣殿`) & East Reading Pavilion behind the gate
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_emei_golden_hall.clone()),
            Transform::from_xyz(cx, cy + 0.04, cz - 12.5).with_scale(Vec3::splat(0.76)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_rest_pavilion.clone()),
            Transform::from_xyz(cx + 15.5, cy + 0.04, cz - 2.0)
                .with_rotation(Quat::from_rotation_y(-0.32))
                .with_scale(Vec3::splat(1.06)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m47_guzheng_stage.clone()),
            Transform::from_xyz(cx - 11.0, cy + 0.04, cz - 3.0)
                .with_rotation(Quat::from_rotation_y(0.45))
                .with_scale(Vec3::splat(1.02)),
        ));
        for &(lx, lz) in &[(-8.5f32, 9.0f32), (8.5, 9.0), (-8.5, -5.0), (8.5, -5.0)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_stone_lantern.clone()),
                Transform::from_xyz(cx + lx, cy + 0.04, cz + lz),
            ));
        }
        for &(bx, bz) in &[(-5.4f32, -4.5f32), (5.4, -4.5)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m44_incense_brazier.clone()),
                Transform::from_xyz(cx + bx, cy + 0.04, cz + bz).with_scale(Vec3::splat(1.06)),
            ));
        }
        for &(tx, tz, kind, sc, yaw) in LUSHAN_TREES {
            spawn_tree(commands, reg, cx + tx, cy - 0.04, cz + tz, kind, sc, yaw);
        }
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            PointLight {
                color: Color::srgb(1.0, 0.86, 0.60),
                intensity: 30_000.0,
                range: 28.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(cx, cy + 4.4, cz + 1.5),
        ));
    }

    // =========================================================================
    // Live HM08 Skinned Citizens for the Streamed Wave-5A Region (`6` Citizens per city!)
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

    #[test]
    fn v5b_wuchang_yellow_crane_pagoda_scale_matches_skyline_monument() {
        const {
            assert!(WUCHANG_YELLOW_CRANE_PAGODA_SCALE >= 1.30);
        }
        let approx_height_m = 20.9_f32 * WUCHANG_YELLOW_CRANE_PAGODA_SCALE;
        assert!(
            approx_height_m >= 27.5,
            "Wuchang Yellow Crane real 3D pagoda must reach >= 27.5m (got {approx_height_m:.2}m)"
        );
    }

    #[test]
    fn v2b_wuchang_yellow_crane_pagoda_footprint_clears_m102_cutaway_interior() {
        let interior = jianghu_world::build_macro_city_interior(WorldRegionId::WuchangYellowCrane)
            .expect("Wuchang M102 cutaway interior");
        let (dx, dz) = WUCHANG_YELLOW_CRANE_PAGODA_OFFSET_XZ_M;
        let pagoda_x = -400.0_f32 + dx;
        let pagoda_z = 1_750.0_f32 + dz;
        // `glb_m69_leifeng_pagoda` base plinth is 11.3 × 11.3 m at scale 1.0 -> half-width 7.63 m at 1.35×
        let half_w = 11.3_f32 * 0.5 * WUCHANG_YELLOW_CRANE_PAGODA_SCALE;
        let p_min_x = pagoda_x - half_w;
        let p_max_x = pagoda_x + half_w;
        let p_min_z = pagoda_z - half_w;
        let p_max_z = pagoda_z + half_w;

        let b_min_x = interior.footprint_min_x_mm as f32 / 1_000.0;
        let b_max_x = interior.footprint_max_x_mm as f32 / 1_000.0;
        let b_min_z = interior.footprint_min_z_mm as f32 / 1_000.0;
        let b_max_z = interior.footprint_max_z_mm as f32 / 1_000.0;

        let sep_x = (p_min_x - b_max_x).max(b_min_x - p_max_x).max(0.0);
        let sep_z = (p_min_z - b_max_z).max(b_min_z - p_max_z).max(0.0);
        let clearance_m = sep_x.hypot(sep_z);
        assert!(
            clearance_m >= 2.5,
            "Wuchang 1.35x Yellow Crane Pagoda plinth ({p_min_x:.2}..{p_max_x:.2}, {p_min_z:.2}..{p_max_z:.2}) must maintain >= 2.5m clearance from M102 interior ({b_min_x:.2}..{b_max_x:.2}, {b_min_z:.2}..{b_max_z:.2}), got {clearance_m:.2}m"
        );
    }
}
