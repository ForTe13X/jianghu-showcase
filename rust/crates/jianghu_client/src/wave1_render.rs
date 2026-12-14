//! M69 Big Regional Expansion — Wave 1 Continent Macro-Regions (`13 -> 16` Playable Regions).
//!
//! Spawns three culturally, architecturally, and ecologically distinct Northern Song macro-regions
//! across the `24 km × 24 km` continent with strict `>= 1,570 m` zero-horizon-bleed separation:
//!   - **R14 `临安西湖 · 苏堤烟柳`** (`+1,850 m, +2,200 m`, `y = 1.50 m`):
//!     Refractive UV-tiled emerald West Lake, Su Causeway & stone bridge, `雷峰夕照` 5-storey pagoda,
//!     3 unobstructed `三潭印月` lake lanterns, 2 four-pontoon Archimedean buoyant `西湖画舫`,
//!     Longjing Tea Pavilion, weeping willows & peach blossoms.
//!   - **R15 `成都锦官 · 望江竹市`** (`-3,200 m, +1,650 m`, `y = 3.20 m`):
//!     `益州交子务` (world's first paper-currency exchange hall, 1024 CE), twin stone lions,
//!     Shu-stone plaza, refractive UV-tiled Jinjiang River (`濯锦江`) & brocade-washing piers,
//!     silk loom & dye quarter, lush multi-tiered Wangjiang bamboo grove & teahouse.
//!   - **R16 `河西敦煌 · 鸣沙石窟`** (`-4,800 m, -2,100 m`, `y = 6.40 m`):
//!     `莫高禅窟` 9-storey timber cliff sanctuary nestled into sculpted tapered Gansu sandstone
//!     mesa cliffs, shimmering UV-tiled Crescent Oasis Pool (`鸣沙月牙泉`), Silk Road Bactrian
//!     camel caravan (`3` sculpted pack camels), *caravanserai* bazaar, and desert Euphrates poplars.
//!
//! Every entity is tagged with `OverworldGroundSlab` + `RegionEntityScope(WorldRegionId)` so
//! `ActiveRegionResidency` tracks active residency cleanly, and all 18 Wave-1 live HM08 citizens
//! run full skeletal Idle/Walk clips via `Hm08AnimLibrary` (zero bind A-pose/T-pose!).

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use jianghu_sim::SimWorld;
use jianghu_world::{TreeKind, WorldRegionId};

use crate::{
    SimRes,
    actors::Hm08AnimLibrary,
    foliage_arch::{
        build_bamboo_spray_card, build_botanical_tree_meshes, build_understory_tuft_mesh,
        tiled_box_mesh, with_tangents,
    },
    textures::{ProceduralTextures, SongWaterExt, SongWaterMaterial, SongWaterParams},
    world_render::{HarborJunkVis, OverworldGroundSlab, RegionEntityScope},
};

/// Live HM08 skinned regional citizen bound 1-to-1 to `SimWorld::life_sim.regional_citizens`.
#[derive(Component)]
pub struct Wave1RegionalCitizenVis {
    pub citizen_idx: usize,
    pub archetype: usize,
    pub base_y: f32,
    pub last_x: f32,
    pub last_z: f32,
    pub anim_bound: bool,
    pub last_walking: bool,
}

/// Builds a crisp world-scale UV-tiled water plane mesh with tangents so `SongWaterMaterial`
/// renders realistic `~1.5 m` ripples instead of stretched single-tile UV blotches.
pub(crate) fn build_tiled_water_plane(width: f32, depth: f32, tile_m: f32) -> Mesh {
    let hw = width * 0.5;
    let hd = depth * 0.5;
    let u = (width / tile_m).max(1.0);
    let v = (depth / tile_m).max(1.0);
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [-hw, 0.0, -hd],
            [hw, 0.0, -hd],
            [hw, 0.0, hd],
            [-hw, 0.0, hd],
        ],
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 4]);
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[0.0, 0.0], [u, 0.0], [u, v], [0.0, v]],
    );
    mesh.insert_indices(Indices::U32(vec![0, 2, 1, 0, 3, 2]));
    with_tangents(mesh)
}

/// Builds a naturally tapered, eroded Gansu sandstone mesa / yardang buttress frustum (zero boxy cubes!)
/// with world-scale rock strata UVs and tangents.
pub(crate) fn build_sandstone_mesa_mesh(
    base_w: f32,
    base_d: f32,
    top_w: f32,
    top_d: f32,
    height: f32,
    tile_m: f32,
) -> Mesh {
    let bx = base_w * 0.5;
    let bz = base_d * 0.5;
    let tx = top_w * 0.5;
    let tz = top_d * 0.5;
    let mut pos = Vec::new();
    let mut nor = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();

    let mut push_quad = |p0: [f32; 3], p1: [f32; 3], p2: [f32; 3], p3: [f32; 3], w: f32, h: f32| {
        let base = pos.len() as u32;
        let a = Vec3::from_array(p0);
        let b = Vec3::from_array(p1);
        let d = Vec3::from_array(p3);
        let n = (b - a).cross(d - a).normalize_or_zero();
        let nn = [n.x, n.y, n.z];
        let u = (w / tile_m).max(0.5);
        let v = (h / tile_m).max(0.5);
        pos.extend_from_slice(&[p0, p1, p2, p3]);
        nor.extend_from_slice(&[nn; 4]);
        uv.extend_from_slice(&[[0.0, v], [u, v], [u, 0.0], [0.0, 0.0]]);
        idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    // Front (+Z), Back (-Z), Right (+X), Left (-X), Top (+Y)
    push_quad(
        [-bx, 0.0, bz],
        [bx, 0.0, bz],
        [tx, height, tz],
        [-tx, height, tz],
        base_w,
        height,
    );
    push_quad(
        [bx, 0.0, -bz],
        [-bx, 0.0, -bz],
        [-tx, height, -tz],
        [tx, height, -tz],
        base_w,
        height,
    );
    push_quad(
        [bx, 0.0, bz],
        [bx, 0.0, -bz],
        [tx, height, -tz],
        [tx, height, tz],
        base_d,
        height,
    );
    push_quad(
        [-bx, 0.0, -bz],
        [-bx, 0.0, bz],
        [-tx, height, tz],
        [-tx, height, -tz],
        base_d,
        height,
    );
    push_quad(
        [-tx, height, tz],
        [tx, height, tz],
        [tx, height, -tz],
        [-tx, height, -tz],
        top_w,
        top_d,
    );

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nor);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_indices(Indices::U32(idx));
    with_tangents(mesh)
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_wave1_single_region(
    target: WorldRegionId,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    water_materials: &mut Assets<SongWaterMaterial>,
    water_handles: &mut Vec<Handle<SongWaterMaterial>>,
    tex: &ProceduralTextures,
    sim: &SimWorld,
) {
    // Shared high-fidelity PBR materials (tactile stone setts, forest litter & woodland detail!)
    let grass_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.68, 0.76, 0.56),
        base_color_texture: Some(tex.woodland.diffuse.clone()),
        normal_map_texture: Some(tex.woodland.normal.clone()),
        occlusion_texture: Some(tex.woodland.arm.clone()),
        perceptual_roughness: 0.90,
        ..default()
    });
    let flagstone_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.80, 0.73),
        base_color_texture: Some(tex.park_setts.diffuse.clone()),
        normal_map_texture: Some(tex.park_setts.normal.clone()),
        occlusion_texture: Some(tex.park_setts.arm.clone()),
        perceptual_roughness: 0.82,
        ..default()
    });
    let mossy_stone_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.78, 0.70),
        base_color_texture: Some(tex.mossy_flagstone.diffuse.clone()),
        normal_map_texture: Some(tex.mossy_flagstone.normal.clone()),
        occlusion_texture: Some(tex.mossy_flagstone.arm.clone()),
        perceptual_roughness: 0.82,
        ..default()
    });
    let shu_courtyard_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.82, 0.76, 0.67),
        base_color_texture: Some(tex.slate_yard.diffuse.clone()),
        normal_map_texture: Some(tex.slate_yard.normal.clone()),
        occlusion_texture: Some(tex.slate_yard.arm.clone()),
        perceptual_roughness: 0.84,
        ..default()
    });
    let curb_stone_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.66, 0.65, 0.61),
        base_color_texture: Some(tex.limestone.diffuse.clone()),
        normal_map_texture: Some(tex.limestone.normal.clone()),
        occlusion_texture: Some(tex.limestone.arm.clone()),
        perceptual_roughness: 0.84,
        ..default()
    });
    let timber_pier_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.64, 0.50, 0.36),
        base_color_texture: Some(tex.weathered_plank.diffuse.clone()),
        normal_map_texture: Some(tex.weathered_plank.normal.clone()),
        occlusion_texture: Some(tex.weathered_plank.arm.clone()),
        perceptual_roughness: 0.82,
        ..default()
    });
    let silt_bed_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.06, 0.14, 0.13),
        base_color_texture: Some(tex.alluvial_silt.diffuse.clone()),
        perceptual_roughness: 0.96,
        ..default()
    });
    let desert_sand_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.68, 0.56),
        base_color_texture: Some(tex.gravel.diffuse.clone()),
        normal_map_texture: Some(tex.gravel.normal.clone()),
        occlusion_texture: Some(tex.gravel.arm.clone()),
        perceptual_roughness: 0.92,
        ..default()
    });
    let desert_plaza_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.74, 0.65, 0.54),
        base_color_texture: Some(tex.clay_setts.diffuse.clone()),
        normal_map_texture: Some(tex.clay_setts.normal.clone()),
        occlusion_texture: Some(tex.clay_setts.arm.clone()),
        perceptual_roughness: 0.85,
        ..default()
    });
    let cliff_sandstone_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.75, 0.58, 0.44),
        base_color_texture: Some(tex.cliff_strata.diffuse.clone()),
        normal_map_texture: Some(tex.cliff_strata.normal.clone()),
        occlusion_texture: Some(tex.cliff_strata.arm.clone()),
        perceptual_roughness: 0.88,
        ..default()
    });
    let bark_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.56, 0.46, 0.36),
        base_color_texture: Some(tex.deep_bark.diffuse.clone()),
        normal_map_texture: Some(tex.deep_bark.normal.clone()),
        perceptual_roughness: 0.90,
        ..default()
    });
    let bamboo_culm_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.62, 0.26),
        perceptual_roughness: 0.54,
        reflectance: 0.38,
        ..default()
    });

    // Shared botanical tree meshes & Song mineral-pigment alpha-cutout spray materials
    let (willow_bark, willow_leaf) = build_botanical_tree_meshes(TreeKind::Willow);
    let willow_bark_h = meshes.add(willow_bark);
    let willow_leaf_h = meshes.add(willow_leaf);
    let willow_leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.40, 0.65, 0.34),
        base_color_texture: Some(tex.birch_spray.diffuse.clone()),
        occlusion_texture: Some(tex.birch_spray.arm.clone()),
        perceptual_roughness: 0.80,
        diffuse_transmission: 0.30,
        alpha_mode: AlphaMode::Mask(0.34),
        cull_mode: None,
        double_sided: true,
        ..default()
    });

    let (peach_bark, peach_leaf) = build_botanical_tree_meshes(TreeKind::PeachBlossom);
    let peach_bark_h = meshes.add(peach_bark);
    let peach_leaf_h = meshes.add(peach_leaf);
    let peach_leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.62, 0.72),
        base_color_texture: Some(tex.birch_spray.diffuse.clone()),
        occlusion_texture: Some(tex.birch_spray.arm.clone()),
        perceptual_roughness: 0.76,
        diffuse_transmission: 0.32,
        alpha_mode: AlphaMode::Mask(0.34),
        cull_mode: None,
        double_sided: true,
        ..default()
    });

    let (poplar_bark, poplar_leaf) = build_botanical_tree_meshes(TreeKind::HuYangPoplar);
    let poplar_bark_h = meshes.add(poplar_bark);
    let poplar_leaf_h = meshes.add(poplar_leaf);
    let poplar_leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.68, 0.22),
        base_color_texture: Some(tex.oak_spray.diffuse.clone()),
        occlusion_texture: Some(tex.oak_spray.arm.clone()),
        perceptual_roughness: 0.78,
        diffuse_transmission: 0.28,
        alpha_mode: AlphaMode::Mask(0.34),
        cull_mode: None,
        double_sided: true,
        ..default()
    });

    let bamboo_spray_h = meshes.add(build_bamboo_spray_card());
    let bamboo_leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.64, 0.28),
        base_color_texture: Some(tex.birch_spray.diffuse.clone()),
        occlusion_texture: Some(tex.birch_spray.arm.clone()),
        perceptual_roughness: 0.76,
        diffuse_transmission: 0.30,
        alpha_mode: AlphaMode::Mask(0.34),
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let bamboo_culm_h = meshes.add(with_tangents(Cylinder::new(0.042, 7.6).into()));
    let tuft_mesh_h = meshes.add(build_understory_tuft_mesh());
    let tuft_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.46, 0.58, 0.30),
        base_color_texture: Some(tex.prairie_understory.diffuse.clone()),
        occlusion_texture: Some(tex.prairie_understory.arm.clone()),
        perceptual_roughness: 0.84,
        diffuse_transmission: 0.24,
        alpha_mode: AlphaMode::Mask(0.36),
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let (pine_bark, pine_leaf) = build_botanical_tree_meshes(TreeKind::Pine);
    let pine_bark_h = meshes.add(pine_bark);
    let pine_leaf_h = meshes.add(pine_leaf);
    let pine_leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.44, 0.32),
        base_color_texture: Some(tex.woodland_bough.diffuse.clone()),
        occlusion_texture: Some(tex.woodland_bough.arm.clone()),
        perceptual_roughness: 0.84,
        diffuse_transmission: 0.20,
        alpha_mode: AlphaMode::Mask(0.36),
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let (maple_bark, maple_leaf) = build_botanical_tree_meshes(TreeKind::Maple);
    let maple_bark_h = meshes.add(maple_bark);
    let maple_leaf_h = meshes.add(maple_leaf);
    let maple_leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.30, 0.18),
        base_color_texture: Some(tex.oak_spray.diffuse.clone()),
        occlusion_texture: Some(tex.oak_spray.arm.clone()),
        perceptual_roughness: 0.80,
        diffuse_transmission: 0.28,
        alpha_mode: AlphaMode::Mask(0.34),
        cull_mode: None,
        double_sided: true,
        ..default()
    });

    // =========================================================================
    // R14: 临安西湖 · 苏堤烟柳 (`+1,850 m, y = 1.50 m, +2,200 m`)
    // =========================================================================
    if target == WorldRegionId::LinanWestLake {
        let reg = WorldRegionId::LinanWestLake;
        let cx = 1_850.0f32;
        let cy = 1.50f32;
        let cz = 2_200.0f32;

        // 1. Lush textured woodland West Lake surrounding shore ring (`±96 m`, crisp 3.4m tiling)
        let shore_n = meshes.add(tiled_box_mesh(192.0, 0.50, 56.0, 3.4));
        let shore_s = meshes.add(tiled_box_mesh(192.0, 0.50, 74.0, 3.4));
        let shore_w = meshes.add(tiled_box_mesh(44.0, 0.50, 64.0, 3.4));
        let shore_e = meshes.add(tiled_box_mesh(44.0, 0.50, 64.0, 3.4));
        for (msh, px, pz) in [
            (shore_n, cx, cz - 68.0),
            (shore_s, cx, cz + 59.0),
            (shore_w, cx - 74.0, cz - 8.0),
            (shore_e, cx + 74.0, cz - 8.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(msh),
                MeshMaterial3d(grass_mat.clone()),
                Transform::from_xyz(px, cy - 0.25, pz),
            ));
        }

        // 2. Emerald West Lake deep silt bed (`y = 1.36`) & UV-tiled sparkling SongWaterMaterial (`y = 1.45`)
        let lake_bed = meshes.add(tiled_box_mesh(112.0, 0.08, 74.0, 10.0));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(lake_bed),
            MeshMaterial3d(silt_bed_mat.clone()),
            Transform::from_xyz(cx, cy - 0.14, cz - 6.0),
        ));
        let westlake_water_mat = water_materials.add(SongWaterMaterial {
            base: StandardMaterial {
                base_color: Color::srgba(0.04, 0.27, 0.25, 0.88),
                perceptual_roughness: 0.11,
                reflectance: 0.48,
                alpha_mode: AlphaMode::Blend,
                ..default()
            },
            extension: SongWaterExt {
                water: SongWaterParams {
                    deep_color: Vec4::new(0.010, 0.115, 0.125, 1.05),
                    shallow_color: Vec4::new(0.042, 0.260, 0.235, 0.88),
                    flow_params: Vec4::new(0.75, 0.18, 0.28, 0.14),
                    bounds_z: Vec4::new(cz - 42.0, cz + 30.0, 0.65, 0.0),
                },
                water_normal_map: tex.water_normal.clone(),
            },
        });
        water_handles.push(westlake_water_mat.clone());
        let lake_surf = meshes.add(build_tiled_water_plane(110.0, 72.0, 2.8));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(lake_surf),
            MeshMaterial3d(westlake_water_mat),
            Transform::from_xyz(cx, cy - 0.05, cz - 6.0),
            NotShadowCaster,
        ));

        // 3. Paved Stone Su Causeway (`苏堤`), Leifeng South Promontory & East Tea Terrace (crisp 2.0m stone setts!)
        let causeway_ew = meshes.add(tiled_box_mesh(142.0, 0.28, 8.2, 2.0));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(causeway_ew),
            MeshMaterial3d(flagstone_mat.clone()),
            Transform::from_xyz(cx, cy - 0.12, cz + 12.0),
        ));
        let curb_ew = meshes.add(tiled_box_mesh(142.0, 0.34, 0.42, 2.0));
        for z_off in [8.05f32, 15.95f32] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(curb_ew.clone()),
                MeshMaterial3d(curb_stone_mat.clone()),
                Transform::from_xyz(cx, cy + 0.03, cz + z_off),
            ));
        }
        // Central dressed-stone promontory for Leifeng Pagoda (`南屏雷峰台`)
        let pagoda_pad = meshes.add(tiled_box_mesh(24.0, 0.34, 22.0, 2.2));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(pagoda_pad),
            MeshMaterial3d(mossy_stone_mat.clone()),
            Transform::from_xyz(cx, cy - 0.14, cz - 24.0),
        ));
        // West Timber Boat Pier (`画舫渡口`)
        let west_pier = meshes.add(tiled_box_mesh(7.0, 0.24, 7.5, 1.8));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(west_pier),
            MeshMaterial3d(timber_pier_mat.clone()),
            Transform::from_xyz(cx - 14.0, cy - 0.10, cz + 4.8),
        ));
        let east_terrace = meshes.add(tiled_box_mesh(16.0, 0.28, 13.0, 2.0));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(east_terrace),
            MeshMaterial3d(mossy_stone_mat.clone()),
            Transform::from_xyz(cx + 16.0, cy - 0.11, cz + 15.0),
        ));
        for &(px, pz, yaw) in &[
            (cx + 8.6f32, cz + 15.2f32, 0.4f32),
            (cx - 16.5, cz + 14.8, -0.3),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.prop_market_crates.clone()),
                Transform::from_xyz(px, cy + 0.02, pz)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::splat(1.05)),
            ));
        }

        // 4. Monumental `雷峰夕照` Five-Storey Pagoda (24.3 m real-scale landmark!) + Civic Lions (1.75 m) + Lanterns
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m69_leifeng_pagoda.clone()),
            Transform::from_xyz(cx, cy + 0.02, cz - 24.0).with_scale(Vec3::splat(1.18)),
        ));
        for sx in [-5.8f32, 5.8f32] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m44_stone_lion.clone()),
                Transform::from_xyz(cx + sx, cy + 0.02, cz - 16.2).with_scale(Vec3::splat(0.94)),
            ));
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m44_archway_lantern.clone()),
                Transform::from_xyz(cx + sx * 1.45, cy + 0.02, cz - 14.8)
                    .with_scale(Vec3::splat(1.00)),
            ));
        }
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m44_incense_brazier.clone()),
            Transform::from_xyz(cx, cy + 0.02, cz - 15.6).with_scale(Vec3::splat(0.95)),
        ));

        // 5. Three Real-Scale `三潭印月` Stone Lake Lanterns (~2.55 m above West Lake surface!)
        for &(lx, lz, lyaw) in &[
            (cx - 12.8f32, cz - 2.6f32, 0.25f32),
            (cx + 12.8, cz - 2.6, -0.35),
            (cx - 5.4, cz - 10.6, 0.10),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m69_santan_lantern.clone()),
                Transform::from_xyz(lx, cy - 0.18, lz)
                    .with_rotation(Quat::from_rotation_y(lyaw))
                    .with_scale(Vec3::splat(0.62)),
            ));
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                PointLight {
                    color: Color::srgb(1.00, 0.80, 0.42),
                    intensity: 14_000.0,
                    range: 18.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(lx, cy + 1.55, lz),
            ));
        }

        // 6. Two 4-Pontoon Archimedean Buoyant `西湖画舫` floating cleanly out on open West Lake!
        for (bi, &(bx, bz, byaw)) in [
            (cx - 21.5f32, cz - 7.8f32, 0.62f32),
            (cx + 21.5, cz - 8.5, -0.58),
        ]
        .iter()
        .enumerate()
        {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                HarborJunkVis {
                    base_pos: Vec3::new(bx, cy - 0.36, bz),
                    base_yaw: byaw,
                    phase: bi as f32 * 2.4 + 0.7,
                    scale: 0.94,
                },
                WorldAssetRoot(tex.glb_m69_westlake_huafang.clone()),
                Transform::from_xyz(bx, cy - 0.36, bz)
                    .with_rotation(Quat::from_rotation_y(byaw))
                    .with_scale(Vec3::splat(0.94)),
            ));
        }

        // 7. Longjing Tea Pavilion (`龙井品茗阁`) & Lakeside Market Stalls
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_rest_pavilion.clone()),
            Transform::from_xyz(cx + 17.5, cy + 0.02, cz + 17.0)
                .with_rotation(Quat::from_rotation_y(-0.35))
                .with_scale(Vec3::splat(1.08)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m48_tea_roaster.clone()),
            Transform::from_xyz(cx + 12.2, cy + 0.02, cz + 15.8)
                .with_rotation(Quat::from_rotation_y(0.28))
                .with_scale(Vec3::splat(1.05)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m39_diancha_tea.clone()),
            Transform::from_xyz(cx + 17.5, cy + 0.88, cz + 17.0).with_scale(Vec3::splat(1.10)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m47_parasol_stand.clone()),
            Transform::from_xyz(cx - 9.8, cy + 0.02, cz + 15.4).with_scale(Vec3::splat(1.05)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m39_night_market_stall.clone()),
            Transform::from_xyz(cx - 21.5, cy + 0.02, cz + 15.8)
                .with_rotation(Quat::from_rotation_y(0.12))
                .with_scale(Vec3::splat(1.02)),
        ));

        // 8. Rich Jiangnan Shoreline Forest: Mature 9-11m Willows/Pines/Maples + 5m Peach Blossoms (`苏堤烟柳·南屏红枫`)
        // Note: foreground camera corridor around `(cx+5, cz+19)` kept strictly unobstructed for Beat 3!
        for &(tx, tz, sp, sc, yaw) in &[
            (cx - 32.0f32, cz + 17.8f32, 0u8, 1.44f32, 0.4f32),
            (cx - 24.5, cz + 18.2, 1, 1.04, 1.2),
            (cx - 14.5, cz + 18.5, 0, 1.42, 2.1),
            (cx - 4.0, cz + 19.5, 1, 1.04, 0.9),
            (cx + 26.5, cz + 18.0, 0, 1.48, 0.8),
            (cx + 33.5, cz + 17.2, 1, 1.06, 1.9),
            (cx - 28.0, cz - 24.0, 0, 1.50, 0.6),
            (cx - 18.5, cz - 29.0, 1, 1.12, 2.5),
            (cx + 18.5, cz - 29.0, 1, 1.12, 1.1),
            (cx + 28.0, cz - 24.0, 0, 1.52, 2.9),
            (cx - 36.0, cz - 6.0, 0, 1.56, 0.3),
            (cx + 36.0, cz - 6.0, 0, 1.54, 1.7),
            // Lush Nanping woodland grove framing the north shore behind Leifeng Pagoda!
            (cx - 42.0, cz - 42.0, 2, 1.62, 0.5),
            (cx - 28.0, cz - 46.0, 3, 1.52, 1.3),
            (cx - 15.0, cz - 48.0, 2, 1.64, 2.2),
            (cx + 15.0, cz - 48.0, 2, 1.60, 0.8),
            (cx + 28.0, cz - 46.0, 3, 1.54, 1.9),
            (cx + 42.0, cz - 42.0, 2, 1.64, 2.7),
            (cx - 50.0, cz - 28.0, 3, 1.48, 1.1),
            (cx + 50.0, cz - 28.0, 3, 1.50, 2.4),
            (cx - 56.0, cz + 4.0, 2, 1.54, 0.2),
            (cx + 56.0, cz + 4.0, 2, 1.52, 1.5),
        ] {
            let (bm, lm, lmat) = match sp {
                1 => (
                    peach_bark_h.clone(),
                    peach_leaf_h.clone(),
                    peach_leaf_mat.clone(),
                ),
                2 => (
                    pine_bark_h.clone(),
                    pine_leaf_h.clone(),
                    pine_leaf_mat.clone(),
                ),
                3 => (
                    maple_bark_h.clone(),
                    maple_leaf_h.clone(),
                    maple_leaf_mat.clone(),
                ),
                _ => (
                    willow_bark_h.clone(),
                    willow_leaf_h.clone(),
                    willow_leaf_mat.clone(),
                ),
            };
            let tf = Transform::from_xyz(tx, cy, tz)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(sc));
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(bm),
                MeshMaterial3d(bark_mat.clone()),
                tf,
            ));
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(lm),
                MeshMaterial3d(lmat),
                tf,
            ));
        }
        for ti in 0..36usize {
            let side = if ti < 18 { -42.0f32 } else { 19.5f32 };
            let ox = ((ti % 18) as f32 - 8.5) * 5.8 + (ti as f32 * 1.7).sin() * 1.4;
            let oz = side + (ti as f32 * 2.3).cos() * 3.5;
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(tuft_mesh_h.clone()),
                MeshMaterial3d(tuft_mat.clone()),
                Transform::from_xyz(cx + ox, cy + 0.02, cz + oz)
                    .with_rotation(Quat::from_rotation_y(ti as f32 * 0.9))
                    .with_scale(Vec3::splat(1.15 + (ti % 3) as f32 * 0.25)),
                NotShadowCaster,
            ));
        }

        // Warm sunset pagoda & causeway point lights
        for &(lx, ly, lz, inten) in &[
            (cx, cy + 7.5, cz - 17.5, 28_000.0f32),
            (cx + 16.5, cy + 3.6, cz + 15.5, 18_000.0),
            (cx - 14.0, cy + 3.4, cz + 12.0, 16_000.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                PointLight {
                    color: Color::srgb(1.00, 0.80, 0.44),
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
    // R15: 成都锦官 · 望江竹市 (`-3,200 m, y = 3.20 m, +1,650 m`)
    // =========================================================================
    if target == WorldRegionId::ChengduBrocade {
        let reg = WorldRegionId::ChengduBrocade;
        let cx = -3_200.0f32;
        let cy = 3.20f32;
        let cz = 1_650.0f32;

        // 1. Lush textured Sichuan Basin surrounding grounds (`±96 m`, crisp 3.4m tiling)
        let north_earth = meshes.add(tiled_box_mesh(192.0, 0.50, 118.0, 3.4));
        let south_earth = meshes.add(tiled_box_mesh(192.0, 0.50, 52.0, 3.4));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(north_earth),
            MeshMaterial3d(grass_mat.clone()),
            Transform::from_xyz(cx, cy - 0.25, cz - 37.0),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(south_earth),
            MeshMaterial3d(grass_mat.clone()),
            Transform::from_xyz(cx, cy - 0.25, cz + 72.0),
        ));

        // 2. Central Tactile Shu-Stone Jiaozi Plaza (`益州交子广场`: mossy Sichuan stone slabs + clay-brick walks!)
        let shu_plaza = meshes.add(tiled_box_mesh(70.0, 0.24, 52.0, 2.2));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(shu_plaza),
            MeshMaterial3d(mossy_stone_mat.clone()),
            Transform::from_xyz(cx, cy - 0.10, cz + 4.0),
        ));
        let axial_walk = meshes.add(tiled_box_mesh(9.2, 0.05, 28.0, 2.0));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(axial_walk),
            MeshMaterial3d(shu_courtyard_mat.clone()),
            Transform::from_xyz(cx, cy + 0.025, cz + 11.0),
        ));
        let cross_walk = meshes.add(tiled_box_mesh(56.0, 0.04, 7.6, 2.0));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(cross_walk),
            MeshMaterial3d(shu_courtyard_mat.clone()),
            Transform::from_xyz(cx, cy + 0.02, cz + 14.2),
        ));
        let river_curb = meshes.add(tiled_box_mesh(160.0, 0.36, 0.65, 2.0));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(river_curb),
            MeshMaterial3d(curb_stone_mat.clone()),
            Transform::from_xyz(cx, cy + 0.04, cz + 23.0),
        ));
        for &(px, pz, yaw, is_jar) in &[
            (cx - 10.5f32, cz + 9.2f32, 0.3f32, false),
            (cx - 22.8, cz + 7.2, -0.5, true),
            (cx + 9.8, cz + 9.8, 0.4, true),
            (cx + 15.5, cz + 18.2, -0.2, false),
            (cx - 5.2, cz + 18.8, 0.6, false),
            (cx + 5.6, cz + 19.0, -0.4, true),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(if is_jar {
                    tex.prop_stoneware.clone()
                } else {
                    tex.prop_market_crates.clone()
                }),
                Transform::from_xyz(px, cy + 0.02, pz)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::splat(1.12)),
            ));
        }

        // 3. Recessed Jinjiang River (`濯锦江`) with UV-tiled sapphire-jade water + Timber Piers
        let river_bed = meshes.add(tiled_box_mesh(192.0, 0.08, 26.0, 10.0));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(river_bed),
            MeshMaterial3d(silt_bed_mat.clone()),
            Transform::from_xyz(cx, cy - 0.14, cz + 35.0),
        ));
        let jinjiang_water_mat = water_materials.add(SongWaterMaterial {
            base: StandardMaterial {
                base_color: Color::srgba(0.04, 0.24, 0.30, 0.88),
                perceptual_roughness: 0.11,
                reflectance: 0.48,
                alpha_mode: AlphaMode::Blend,
                ..default()
            },
            extension: SongWaterExt {
                water: SongWaterParams {
                    deep_color: Vec4::new(0.012, 0.100, 0.155, 1.05),
                    shallow_color: Vec4::new(0.045, 0.245, 0.275, 0.88),
                    flow_params: Vec4::new(1.10, 0.22, 0.32, 0.16),
                    bounds_z: Vec4::new(cz + 22.5, cz + 47.5, 0.65, 0.0),
                },
                water_normal_map: tex.water_normal.clone(),
            },
        });
        water_handles.push(jinjiang_water_mat.clone());
        let river_surf = meshes.add(build_tiled_water_plane(192.0, 24.5, 2.8));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(river_surf),
            MeshMaterial3d(jinjiang_water_mat),
            Transform::from_xyz(cx, cy - 0.05, cz + 35.0),
            NotShadowCaster,
        ));
        let wash_pier = meshes.add(tiled_box_mesh(6.4, 0.24, 7.5, 1.8));
        for px in [cx - 17.0f32, cx + 15.0f32] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(wash_pier.clone()),
                MeshMaterial3d(timber_pier_mat.clone()),
                Transform::from_xyz(px, cy - 0.08, cz + 25.5),
            ));
        }

        // 4. Monumental `益州交子务` Official Paper-Currency Bureau Hall (1024 CE) + Lions + Lanterns
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m69_jiaozi_bureau.clone()),
            Transform::from_xyz(cx, cy + 0.02, cz - 8.0).with_scale(Vec3::splat(1.10)),
        ));
        for sx in [-5.0f32, 5.0f32] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m44_stone_lion.clone()),
                Transform::from_xyz(cx + sx, cy + 0.02, cz - 0.2).with_scale(Vec3::splat(0.94)),
            ));
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m44_archway_lantern.clone()),
                Transform::from_xyz(cx + sx * 1.65, cy + 0.02, cz + 0.8)
                    .with_scale(Vec3::splat(1.00)),
            ));
        }
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m44_incense_brazier.clone()),
            Transform::from_xyz(cx, cy + 0.02, cz + 1.2).with_scale(Vec3::splat(0.94)),
        ));

        // 5. West Shu-Brocade Loom & Dye Quarter (`濯锦江蜀锦坊`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m48_silk_loom.clone()),
            Transform::from_xyz(cx - 18.5, cy + 0.02, cz + 8.5)
                .with_rotation(Quat::from_rotation_y(0.35))
                .with_scale(Vec3::splat(1.12)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m48_dye_vats.clone()),
            Transform::from_xyz(cx - 14.2, cy + 0.02, cz + 13.8)
                .with_rotation(Quat::from_rotation_y(0.18))
                .with_scale(Vec3::splat(1.08)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m47_pibo_crest.clone()),
            Transform::from_xyz(cx - 21.5, cy + 0.02, cz + 15.2)
                .with_rotation(Quat::from_rotation_y(0.55))
                .with_scale(Vec3::splat(1.10)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m44_produce_cart.clone()),
            Transform::from_xyz(cx - 11.5, cy + 0.02, cz + 17.5)
                .with_rotation(Quat::from_rotation_y(-0.42))
                .with_scale(Vec3::splat(1.02)),
        ));

        // 6. East Wangjiang Bamboo Teahouse & Sichuan Spice Market (`望江竹林茶馆`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_rest_pavilion.clone()),
            Transform::from_xyz(cx + 18.0, cy + 0.02, cz + 9.5)
                .with_rotation(Quat::from_rotation_y(-0.32))
                .with_scale(Vec3::splat(1.08)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m39_diancha_tea.clone()),
            Transform::from_xyz(cx + 18.0, cy + 0.88, cz + 9.5).with_scale(Vec3::splat(1.12)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m47_parasol_stand.clone()),
            Transform::from_xyz(cx + 12.2, cy + 0.02, cz + 14.5).with_scale(Vec3::splat(1.06)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m39_night_market_stall.clone()),
            Transform::from_xyz(cx + 21.8, cy + 0.02, cz + 16.5)
                .with_rotation(Quat::from_rotation_y(-0.45))
                .with_scale(Vec3::splat(1.05)),
        ));

        // 7. Lush Multi-Tiered Wangjiang Emerald Bamboo Groves (`望江翠竹`) + Hibiscus/Peach Trees
        for &(gx, gz) in &[
            (cx + 26.5f32, cz + 4.5f32),
            (cx + 29.0, cz + 11.0),
            (cx + 25.0, cz - 4.5),
            (cx - 26.5, cz + 2.5),
            (cx - 29.0, cz + 12.0),
            (cx - 24.5, cz - 7.5),
        ] {
            for k in 0..7usize {
                let ang = k as f32 * 0.90 + (gx * 0.13);
                let rad = 0.65 + (k % 3) as f32 * 0.62;
                let bx = gx + ang.cos() * rad;
                let bz = gz + ang.sin() * rad;
                let h_sc = 0.88 + (k % 4) as f32 * 0.14;
                commands.spawn((
                    OverworldGroundSlab,
                    RegionEntityScope(reg),
                    Mesh3d(bamboo_culm_h.clone()),
                    MeshMaterial3d(bamboo_culm_mat.clone()),
                    Transform::from_xyz(bx, cy + 3.8 * h_sc, bz)
                        .with_rotation(Quat::from_euler(
                            EulerRot::XYZ,
                            ang.sin() * 0.06,
                            ang,
                            ang.cos() * 0.05,
                        ))
                        .with_scale(Vec3::new(1.0, h_sc, 1.0)),
                ));
                // 3-tier feathery leaf canopy sprays along slender 7.6m bamboo culms!
                for (tier, &(hy, r_off, lsc)) in [
                    (4.2f32, 0.0f32, 1.10f32),
                    (5.6, 1.05, 1.28),
                    (6.9, 2.15, 1.15),
                ]
                .iter()
                .enumerate()
                {
                    commands.spawn((
                        OverworldGroundSlab,
                        RegionEntityScope(reg),
                        Mesh3d(bamboo_spray_h.clone()),
                        MeshMaterial3d(bamboo_leaf_mat.clone()),
                        Transform::from_xyz(bx, cy + hy * h_sc, bz)
                            .with_rotation(Quat::from_rotation_y(ang * 1.7 + r_off + tier as f32))
                            .with_scale(Vec3::splat(lsc)),
                    ));
                }
            }
        }
        // Dense mature 9-11m Sichuan basin trees framing Jiaozi Bureau, brocade looms & riverside (`芙蓉城`)
        for &(tx, tz, sp, sc, yaw) in &[
            (cx - 28.0f32, cz + 21.0f32, 0u8, 1.46f32, 0.3f32),
            (cx + 29.5, cz + 20.5, 0, 1.46, 1.5),
            (cx - 15.0, cz - 18.0, 1, 1.08, 0.8),
            (cx + 15.0, cz - 18.0, 1, 1.08, 2.2),
            (cx - 27.0, cz - 19.0, 2, 1.54, 1.1),
            (cx + 27.0, cz - 19.0, 2, 1.56, 2.4),
            (cx - 38.0, cz - 14.0, 3, 1.48, 0.6),
            (cx + 38.0, cz - 14.0, 3, 1.48, 1.9),
            (cx - 38.0, cz + 4.0, 0, 1.50, 2.7),
            (cx + 38.0, cz + 4.0, 0, 1.50, 0.9),
            (cx - 18.0, cz - 29.0, 2, 1.60, 1.4),
            (cx + 0.0, cz - 30.0, 3, 1.55, 0.4),
            (cx + 18.0, cz - 29.0, 2, 1.60, 2.1),
            (cx - 32.0, cz - 28.0, 2, 1.62, 0.7),
            (cx + 32.0, cz - 28.0, 2, 1.62, 1.8),
        ] {
            let (bm, lm, lmat) = match sp {
                1 => (
                    peach_bark_h.clone(),
                    peach_leaf_h.clone(),
                    peach_leaf_mat.clone(),
                ),
                2 => (
                    pine_bark_h.clone(),
                    pine_leaf_h.clone(),
                    pine_leaf_mat.clone(),
                ),
                3 => (
                    maple_bark_h.clone(),
                    maple_leaf_h.clone(),
                    maple_leaf_mat.clone(),
                ),
                _ => (
                    willow_bark_h.clone(),
                    willow_leaf_h.clone(),
                    willow_leaf_mat.clone(),
                ),
            };
            let tf = Transform::from_xyz(tx, cy, tz)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(sc));
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(bm),
                MeshMaterial3d(bark_mat.clone()),
                tf,
            ));
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(lm),
                MeshMaterial3d(lmat),
                tf,
            ));
        }
        for ti in 0..32usize {
            let ox = ((ti % 16) as f32 - 7.5) * 5.2;
            let oz = if ti < 16 { -24.0f32 } else { 21.8f32 } + (ti as f32 * 1.9).sin() * 1.8;
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(tuft_mesh_h.clone()),
                MeshMaterial3d(tuft_mat.clone()),
                Transform::from_xyz(cx + ox, cy + 0.02, cz + oz)
                    .with_rotation(Quat::from_rotation_y(ti as f32 * 0.8))
                    .with_scale(Vec3::splat(1.15 + (ti % 3) as f32 * 0.25)),
                NotShadowCaster,
            ));
        }

        // Warm Jiaozi Bureau & Teahouse lantern point lights
        for &(lx, ly, lz, inten) in &[
            (cx, cy + 5.8, cz - 2.0, 26_000.0f32),
            (cx - 17.0, cy + 3.8, cz + 11.5, 16_000.0),
            (cx + 18.0, cy + 3.8, cz + 10.5, 18_000.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                PointLight {
                    color: Color::srgb(1.00, 0.78, 0.40),
                    intensity: inten,
                    range: 26.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(lx, ly, lz),
            ));
        }
    }

    // =========================================================================
    // R16: 河西敦煌 · 鸣沙石窟 (`-4,800 m, y = 6.40 m, -2,100 m`)
    // =========================================================================
    if target == WorldRegionId::DunhuangMogao {
        let reg = WorldRegionId::DunhuangMogao;
        let cx = -4_800.0f32;
        let cy = 6.40f32;
        let cz = -2_100.0f32;

        // 1. Hexi Desert Sand Apron (`±96 m`, leaving recessed east Crescent Spring basin)
        let sand_w = meshes.add(tiled_box_mesh(112.0, 0.50, 192.0, 9.0));
        let sand_e = meshes.add(tiled_box_mesh(54.0, 0.50, 192.0, 9.0));
        let sand_mid_n = meshes.add(tiled_box_mesh(28.0, 0.50, 90.0, 9.0));
        let sand_mid_s = meshes.add(tiled_box_mesh(28.0, 0.50, 82.0, 9.0));
        for (msh, px, pz) in [
            (sand_w, cx - 40.0, cz),
            (sand_e, cx + 69.0, cz),
            (sand_mid_n, cx + 28.0, cz - 51.0),
            (sand_mid_s, cx + 28.0, cz + 55.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(msh),
                MeshMaterial3d(desert_sand_mat.clone()),
                Transform::from_xyz(px, cy - 0.25, pz),
            ));
        }

        // 2. Central Red-Sandstone Silk Road Caravan Plaza (`河西丝路石坪`)
        let oasis_plaza = meshes.add(tiled_box_mesh(44.0, 0.24, 42.0, 2.8));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(oasis_plaza),
            MeshMaterial3d(desert_plaza_mat.clone()),
            Transform::from_xyz(cx - 4.0, cy - 0.10, cz + 2.0),
        ));

        // 3. Sculpted Tapered Gansu Sandstone Mesas & Eroded Yardang Cliff Escarpments (open sunny framing!)
        for &(rx, rz, bw, bd, tw, td, h, yaw) in &[
            (
                cx,
                cz - 32.0f32,
                72.0f32,
                22.0f32,
                46.0f32,
                11.0f32,
                23.0f32,
                0.0f32,
            ),
            (cx - 33.0, cz - 25.5, 34.0, 20.0, 16.0, 9.5, 17.5, 0.16),
            (cx + 33.0, cz - 25.5, 34.0, 20.0, 16.0, 9.5, 18.0, -0.16),
            (cx - 48.0, cz - 15.0, 24.0, 22.0, 9.0, 10.0, 11.5, 0.30),
            (cx + 48.0, cz - 15.0, 24.0, 22.0, 9.0, 10.0, 12.2, -0.30),
            // Eroded talus apron shelves along cliff foot
            (cx - 21.0, cz - 20.5, 18.0, 10.0, 11.0, 5.0, 6.2, 0.12),
            (cx + 21.0, cz - 20.5, 18.0, 10.0, 11.0, 5.0, 6.5, -0.12),
        ] {
            let mesa_m = meshes.add(build_sandstone_mesa_mesh(bw, bd, tw, td, h, 5.5));
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(mesa_m),
                MeshMaterial3d(cliff_sandstone_mat.clone()),
                Transform::from_xyz(rx, cy - 0.20, rz).with_rotation(Quat::from_rotation_y(yaw)),
            ));
        }

        // 4. Shimmering UV-Tiled Turquoise Crescent Spring Oasis Pool (`鸣沙月牙泉`) at `(cx + 22, cz + 4)`
        let oasis_bed = meshes.add(tiled_box_mesh(24.0, 0.08, 18.0, 6.0));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(oasis_bed),
            MeshMaterial3d(silt_bed_mat.clone()),
            Transform::from_xyz(cx + 22.0, cy - 0.14, cz + 4.0),
        ));
        let oasis_water_mat = water_materials.add(SongWaterMaterial {
            base: StandardMaterial {
                base_color: Color::srgba(0.05, 0.38, 0.38, 0.88),
                perceptual_roughness: 0.10,
                reflectance: 0.48,
                alpha_mode: AlphaMode::Blend,
                ..default()
            },
            extension: SongWaterExt {
                water: SongWaterParams {
                    deep_color: Vec4::new(0.014, 0.170, 0.195, 1.05),
                    shallow_color: Vec4::new(0.070, 0.365, 0.340, 0.88),
                    flow_params: Vec4::new(0.42, 0.12, 0.22, 0.12),
                    bounds_z: Vec4::new(cz - 5.0, cz + 13.0, 0.55, 0.0),
                },
                water_normal_map: tex.water_normal.clone(),
            },
        });
        water_handles.push(oasis_water_mat.clone());
        let oasis_surf = meshes.add(build_tiled_water_plane(23.5, 17.5, 2.6));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(oasis_surf),
            MeshMaterial3d(oasis_water_mat),
            Transform::from_xyz(cx + 22.0, cy - 0.05, cz + 4.0),
            NotShadowCaster,
        ));
        // Metric-parity Stone Well (`鸣沙义井`, 0.70x -> authentic ~0.82m waist curb & ~2.4m roof!)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_stone_well.clone()),
            Transform::from_xyz(cx + 12.2, cy + 0.02, cz + 4.5).with_scale(Vec3::splat(0.70)),
        ));

        // 5. Monumental `莫高禅窟` Nine-Storey Cliff Grotto Sanctuary (19.8m towering cliff shrine!) + Braziers
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m69_mogao_grotto.clone()),
            Transform::from_xyz(cx, cy + 0.02, cz - 18.0).with_scale(Vec3::splat(1.20)),
        ));
        for sx in [-6.8f32, 6.8f32] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m44_archway_lantern.clone()),
                Transform::from_xyz(cx + sx, cy + 0.02, cz - 10.5).with_scale(Vec3::splat(1.00)),
            ));
        }
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m44_incense_brazier.clone()),
            Transform::from_xyz(cx, cy + 0.02, cz - 10.2).with_scale(Vec3::splat(0.96)),
        ));

        // 6. Silk Road Bactrian Pack Camel Caravan (`3` real-scale 2.18m camels carrying Shu silk & lapis!)
        for &(kx, kz, kyaw, ksc) in &[
            (cx - 7.8f32, cz + 5.8f32, 0.52f32, 1.00f32),
            (cx - 3.2, cz + 10.8, 0.78, 0.98),
            (cx + 3.6, cz + 8.4, 1.18, 1.00),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m69_silkroad_camel.clone()),
                Transform::from_xyz(kx, cy + 0.02, kz)
                    .with_rotation(Quat::from_rotation_y(kyaw))
                    .with_scale(Vec3::splat(ksc)),
            ));
        }

        // 7. Silk Road *Caravanserai* Bazaar (`敦煌胡商驿馆`) on West Courtyard
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m39_night_market_stall.clone()),
            Transform::from_xyz(cx - 17.5, cy + 0.02, cz + 6.5)
                .with_rotation(Quat::from_rotation_y(0.45))
                .with_scale(Vec3::splat(1.08)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m47_parasol_stand.clone()),
            Transform::from_xyz(cx - 14.2, cy + 0.02, cz + 12.2).with_scale(Vec3::splat(1.08)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m44_produce_cart.clone()),
            Transform::from_xyz(cx - 12.0, cy + 0.02, cz + 2.0)
                .with_rotation(Quat::from_rotation_y(0.68))
                .with_scale(Vec3::splat(1.06)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m48_dye_vats.clone()),
            Transform::from_xyz(cx - 18.8, cy + 0.02, cz - 1.5)
                .with_rotation(Quat::from_rotation_y(0.25))
                .with_scale(Vec3::splat(1.08)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.prop_market_crates.clone()),
            Transform::from_xyz(cx - 13.5, cy + 0.02, cz + 7.2).with_scale(Vec3::splat(1.15)),
        ));

        // 8. Mature 9-11m Golden-Leaf Desert Euphrates Poplars (`胡杨`) framing Crescent Spring Oasis
        for &(tx, tz, sc, yaw) in &[
            (cx + 12.5f32, cz - 6.8f32, 1.42f32, 0.5f32),
            (cx + 31.8, cz - 5.0, 1.54, 1.4),
            (cx + 33.5, cz + 11.8, 1.46, 2.3),
            (cx + 22.0, cz + 15.6, 1.38, 0.9),
            (cx - 25.5, cz + 13.5, 1.44, 1.8),
        ] {
            let tf = Transform::from_xyz(tx, cy, tz)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(sc));
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(poplar_bark_h.clone()),
                MeshMaterial3d(bark_mat.clone()),
                tf,
            ));
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(poplar_leaf_h.clone()),
                MeshMaterial3d(poplar_leaf_mat.clone()),
                tf,
            ));
        }

        // Warm sanctuary, sandstone cliff desert-bounce fill & oasis campfire point lights
        for &(lx, ly, lz, inten) in &[
            (cx, cy + 6.5, cz - 12.0, 28_000.0f32),
            (cx - 12.0, cy + 8.0, cz - 13.5, 24_000.0),
            (cx + 12.0, cy + 8.0, cz - 13.5, 24_000.0),
            (cx - 15.5, cy + 3.6, cz + 7.5, 18_000.0),
            (cx + 15.0, cy + 3.2, cz + 5.0, 16_000.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                PointLight {
                    color: Color::srgb(1.00, 0.76, 0.36),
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
    // Live HM08 Skinned Citizens for All 3 Wave-1 Regions (`18` Named Citizens!)
    // Ordered identically to `Hm08AnimLibrary` (`0:heroine, 1:scholar, 2:merchant, 3:constable`).
    // =========================================================================
    let hm08_pool = [
        tex.glb_m38_heroine_linwan.clone(),
        tex.glb_m38_scholar_su.clone(),
        tex.glb_m38_merchant_zhang.clone(),
        tex.glb_m38_constable_zhan.clone(),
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
        // M75 (`v39` Organic Stature Diversity): deterministic `0.955..=1.045` height scale (zero clone uniformity!)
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

/// Syncs the 18 live HM08 Wave-1 regional citizens' positions, facing & real skeletal Idle/Walk clips!
pub fn sync_wave1_regional_citizens(
    mut commands: Commands,
    sim: Res<SimRes>,
    dt_step: Res<crate::FrameSimDelta>,
    hm08_lib: Option<Res<Hm08AnimLibrary>>,
    children_q: Query<&Children>,
    mut anim_q: Query<(&mut AnimationPlayer, Option<&mut AnimationTransitions>)>,
    mut q: Query<(Entity, &mut Wave1RegionalCitizenVis, &mut Transform)>,
) {
    let citizens = &sim.0.life_sim.regional_citizens;
    let dt = dt_step.seconds.max(1.0 / 60.0);
    for (root_e, mut vis, mut tf) in &mut q {
        let Some(rc) = citizens.get(vis.citizen_idx) else {
            continue;
        };
        let x = rc.x_mm as f32 * 0.001;
        let z = rc.z_mm as f32 * 0.001;
        let disp_mps = (x - vis.last_x).hypot(z - vis.last_z) / dt;
        vis.last_x = x;
        vis.last_z = z;
        let yaw = (f32::from(rc.yaw_u16) / 65_536.0) * std::f32::consts::TAU;
        tf.translation = Vec3::new(x, vis.base_y, z);
        tf.rotation = Quat::from_rotation_y(-yaw);

        // Bind & play real HM08 skeletal Idle(0) / Walk(1) clips once glTF scene descendants spawn!
        let Some(lib) = hm08_lib.as_ref() else {
            continue;
        };
        let walking = rc.dwell_ticks == 0;
        let nat_walk_mps = match vis.archetype {
            0 => 1.10f32, // Lin Wan (162.5cm)
            1 => 1.17,    // Scholar Su (176cm)
            2 => 1.14,    // Merchant Zhang (171.5cm)
            _ => 1.22,    // Constable Zhan (183cm)
        };
        let cadence_detune = 0.94 + ((vis.citizen_idx * 17) % 13) as f32 * 0.01;
        let v_mps = if disp_mps > 0.05 && disp_mps < 6.0 {
            disp_mps
        } else {
            nat_walk_mps * cadence_detune
        };
        let clip_speed = if walking {
            (v_mps / nat_walk_mps).clamp(0.32, 1.48)
        } else {
            cadence_detune
        };
        if !vis.anim_bound || walking != vis.last_walking {
            let clip_idx = if walking { 1 } else { 0 };
            let graph_h = &lib.graphs[vis.archetype];
            let node = lib.nodes[vis.archetype][clip_idx];
            for desc in children_q.iter_descendants(root_e) {
                if let Ok((mut player, transitions_opt)) = anim_q.get_mut(desc) {
                    match transitions_opt {
                        None => {
                            let mut tr = AnimationTransitions::new();
                            tr.play(&mut player, node, std::time::Duration::ZERO)
                                .repeat()
                                .set_speed(clip_speed)
                                .seek_to((vis.citizen_idx as f32 * 0.37) % 1.8);
                            commands
                                .entity(desc)
                                .insert((AnimationGraphHandle(graph_h.clone()), tr));
                        }
                        Some(mut tr) => {
                            if !player.is_playing_animation(node) {
                                tr.play(&mut player, node, std::time::Duration::from_millis(340))
                                    .repeat()
                                    .set_speed(clip_speed);
                            }
                        }
                    }
                    vis.anim_bound = true;
                    vis.last_walking = walking;
                    break;
                }
            }
        }
    }
}
