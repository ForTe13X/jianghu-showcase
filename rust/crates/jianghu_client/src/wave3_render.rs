//! M71 Big Regional Expansion — Wave 3 Capstone Continent Macro-Regions (`19 -> 21` Playable Regions — 100% Complete!).
//!
//! Spawns on demand via `MacroRegionStreamer` (`<= 3` active macro-regions in VRAM simultaneously!):
//!   - **R20 `广州番坊 · 南海波斯市`** (`+1,600 m, +4,600 m`, `y = 0.80 m`):
//!     Iconic cylindrical Huaisheng Guangta lighthouse minaret (`怀圣光塔`, `22.4 m`),
//!     colonnaded Maritime Silk Road *Fanfang* spice bazaar (`广州蕃坊`), sparkling UV-tiled
//!     Pearl River deepwater harbor, 4-pontoon Archimedean buoyant Indian Ocean lateen-sail
//!     Arab *dhow* (`大食蕃舶`) & Song *Fuchuan* trading junk, subtropical banyans & 6 live HM08 citizens.
//!   - **R21 `东岳泰山 · 十八盘南天门`** (`+3,400 m, -1,500 m`, `y = 18.50 m`):
//!     Eighteen Bends ascending granite stairway (`十八盘`), monumental Southern Gate of Heaven
//!     (`南天门`, `14.15 m`, imperial yellow-amber glazed tiles), Imperial Song Emperor Zhenzong
//!     *Fengshan* Stone Terrace & Stele Altar (`玉皇顶封禅坛` / `东岳泰山`), organic Taishan granite
//!     crags, ancient twisted alpine pines, Tianjie Daoist Tea Pavilion & 6 live HM08 citizens.

use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_sim::SimWorld;
use jianghu_world::{TreeKind, WorldRegionId};

use crate::{
    foliage_arch::{build_botanical_tree_meshes, build_understory_tuft_mesh, tiled_box_mesh},
    textures::{ProceduralTextures, SongWaterExt, SongWaterMaterial, SongWaterParams},
    wave1_render::{Wave1RegionalCitizenVis, build_tiled_water_plane},
    world_render::{HarborJunkVis, OverworldGroundSlab, RegionEntityScope},
};

const GUANGZHOU_TREES: &[(f32, f32, u8, f32, f32)] = &[
    (-28.0, -15.0, 0u8, 1.64f32, 0.4f32),
    (-27.5, -2.5, 0, 1.56, 1.8),
    (-9.5, -22.5, 0, 1.62, 2.4),
    (18.0, -23.0, 0, 1.60, 0.9),
    (31.0, -14.5, 1, 1.52, 1.3),
    (32.5, -1.5, 0, 1.58, 2.7),
    (-32.0, 6.0, 1, 1.48, 0.6),
    (34.0, 8.5, 1, 1.50, 2.1),
    (2.0, -26.5, 2, 1.56, 1.5),
    (-20.0, -24.0, 1, 1.48, 3.0),
];

const TAISHAN_TREES: &[(f32, f32, u8, f32, f32)] = &[
    (-11.5, 4.5, 2u8, 1.58f32, 0.5f32),
    (11.5, 4.5, 2, 1.56, 2.2),
    (-18.0, 17.5, 3, 1.54, 1.2),
    (18.0, 17.5, 3, 1.52, 2.8),
    (-23.5, -18.0, 2, 1.62, 0.8),
    (26.5, -18.5, 2, 1.60, 1.9),
    (-9.5, -29.0, 3, 1.66, 0.3),
    (12.5, -31.0, 2, 1.64, 2.4),
    (0.0, 26.5, 2, 1.50, 1.4),
    (-29.0, 2.0, 3, 1.58, 0.7),
    (29.0, 2.0, 3, 1.58, 2.1),
];

/// Authoritative `(center_xz, local_tree_specs)` table for Wave-3 outer regions (`R20–R21`).
#[cfg(test)]
pub(crate) fn macro_city_tree_specs(
    region: WorldRegionId,
) -> Option<crate::botaniq_flora::MacroCityTreeTable> {
    match region {
        WorldRegionId::GuangzhouFanfang => Some(((1_600.0, 4_600.0), GUANGZHOU_TREES)),
        WorldRegionId::TaishanAscent => Some(((3_400.0, -1_500.0), TAISHAN_TREES)),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_wave3_single_region(
    target: WorldRegionId,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    water_materials: &mut Assets<SongWaterMaterial>,
    water_handles: &mut Vec<Handle<SongWaterMaterial>>,
    tex: &ProceduralTextures,
    sim: &SimWorld,
) {
    // High-fidelity 1024px M63 Cinematic PBR materials (`cinema_*` + `mossy_flagstone` + `woodland`)
    let woodland_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.62, 0.72, 0.50),
        base_color_texture: Some(tex.woodland.diffuse.clone()),
        normal_map_texture: Some(tex.woodland.normal.clone()),
        occlusion_texture: Some(tex.woodland.arm.clone()),
        perceptual_roughness: 0.90,
        ..default()
    });
    let alpine_earth_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.66, 0.65, 0.56),
        base_color_texture: Some(tex.woodland.diffuse.clone()),
        normal_map_texture: Some(tex.woodland.normal.clone()),
        occlusion_texture: Some(tex.woodland.arm.clone()),
        perceptual_roughness: 0.90,
        ..default()
    });
    let quay_flagstone_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.78, 0.76, 0.70),
        base_color_texture: Some(tex.cinema_flagstone.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_flagstone.normal.clone()),
        occlusion_texture: Some(tex.cinema_flagstone.arm.clone()),
        perceptual_roughness: 0.80,
        ..default()
    });
    let mossy_flagstone_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.78, 0.70),
        base_color_texture: Some(tex.mossy_flagstone.diffuse.clone()),
        normal_map_texture: Some(tex.mossy_flagstone.normal.clone()),
        occlusion_texture: Some(tex.mossy_flagstone.arm.clone()),
        perceptual_roughness: 0.82,
        ..default()
    });
    let summit_courtyard_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.75, 0.74, 0.69),
        base_color_texture: Some(tex.cinema_courtyard.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_courtyard.normal.clone()),
        occlusion_texture: Some(tex.cinema_courtyard.arm.clone()),
        perceptual_roughness: 0.82,
        ..default()
    });
    let ashlar_wall_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.74, 0.73, 0.69),
        base_color_texture: Some(tex.cinema_ashlar_wall.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_ashlar_wall.normal.clone()),
        occlusion_texture: Some(tex.cinema_ashlar_wall.arm.clone()),
        perceptual_roughness: 0.82,
        ..default()
    });
    let timber_jetty_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.58, 0.44, 0.30),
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
    let banyan_leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.62, 0.34),
        base_color_texture: Some(tex.birch_spray.diffuse.clone()),
        occlusion_texture: Some(tex.birch_spray.arm.clone()),
        perceptual_roughness: 0.78,
        diffuse_transmission: 0.30,
        alpha_mode: AlphaMode::Mask(0.34),
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let blossom_leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.62, 0.66),
        base_color_texture: Some(tex.birch_spray.diffuse.clone()),
        occlusion_texture: Some(tex.birch_spray.arm.clone()),
        perceptual_roughness: 0.76,
        diffuse_transmission: 0.32,
        alpha_mode: AlphaMode::Mask(0.34),
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let pine_leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.48, 0.34),
        base_color_texture: Some(tex.woodland_bough.diffuse.clone()),
        occlusion_texture: Some(tex.woodland_bough.arm.clone()),
        perceptual_roughness: 0.84,
        diffuse_transmission: 0.22,
        alpha_mode: AlphaMode::Mask(0.36),
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let tuft_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.44, 0.60, 0.32),
        base_color_texture: Some(tex.prairie_understory.diffuse.clone()),
        occlusion_texture: Some(tex.prairie_understory.arm.clone()),
        perceptual_roughness: 0.84,
        diffuse_transmission: 0.24,
        alpha_mode: AlphaMode::Mask(0.36),
        double_sided: true,
        cull_mode: None,
        ..default()
    });

    let (willow_trunk, willow_canopy) = build_botanical_tree_meshes(TreeKind::Willow);
    let (peach_trunk, peach_canopy) = build_botanical_tree_meshes(TreeKind::PeachBlossom);
    let (pine_trunk, pine_canopy) = build_botanical_tree_meshes(TreeKind::Pine);
    let (cypress_trunk, cypress_canopy) = build_botanical_tree_meshes(TreeKind::CliffCypress);
    let willow_trunk_h = meshes.add(willow_trunk);
    let willow_canopy_h = meshes.add(willow_canopy);
    let peach_trunk_h = meshes.add(peach_trunk);
    let peach_canopy_h = meshes.add(peach_canopy);
    let pine_trunk_h = meshes.add(pine_trunk);
    let pine_canopy_h = meshes.add(pine_canopy);
    let cypress_trunk_h = meshes.add(cypress_trunk);
    let cypress_canopy_h = meshes.add(cypress_canopy);
    let tuft_mesh_h = meshes.add(build_understory_tuft_mesh());

    let tree_well_curb_mat =
        tex.cinema_cliff_granite
            .to_material(materials, Color::srgb(0.62, 0.63, 0.61), 0.84, 0.0);
    let tree_well_coping_mat =
        tex.limestone
            .to_material(materials, Color::srgb(0.66, 0.65, 0.61), 0.82, 0.0);
    let tree_well_soil_mat =
        tex.garden_mulch
            .to_material(materials, Color::srgb(0.24, 0.19, 0.14), 0.94, 0.0);

    let spawn_tree = |commands: &mut Commands,
                      meshes: &mut Assets<Mesh>,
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
        let on_plaza = crate::botaniq_flora::is_on_outer_macro_plaza(reg, x, z);
        let tree_y = if on_plaza {
            let base_y =
                crate::botaniq_flora::outer_macro_city_center(reg).map_or(y, |(_, cy, _)| cy);
            crate::macro_streaming::macro_interior_render::spawn_standalone_granite_tree_well(
                commands,
                meshes,
                tree_well_curb_mat.clone(),
                tree_well_coping_mat.clone(),
                tree_well_soil_mat.clone(),
                Some(reg),
                Vec3::new(x, base_y, z),
                1.12,
                1.12,
            );
            base_y + crate::botaniq_flora::TREE_WELL_ROOT_LIFT_M
        } else {
            y
        };
        let (th, ch, lm) = match kind {
            0 => (&willow_trunk_h, &willow_canopy_h, &banyan_leaf_mat),
            1 => (&peach_trunk_h, &peach_canopy_h, &blossom_leaf_mat),
            2 => (&pine_trunk_h, &pine_canopy_h, &pine_leaf_mat),
            _ => (&cypress_trunk_h, &cypress_canopy_h, &pine_leaf_mat),
        };
        let tf = Transform::from_xyz(x, tree_y, z)
            .with_rotation(Quat::from_rotation_y(yaw))
            .with_scale(Vec3::splat(scale));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(th.clone()),
            MeshMaterial3d(bark_mat.clone()),
            tf,
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(ch.clone()),
            MeshMaterial3d(lm.clone()),
            tf,
        ));
    };

    // =========================================================================
    // REGION 20 (M71 Wave 3 Capstone): `广州番坊 · 南海波斯市` (`+1,600, 0.80, +4,600`)
    // =========================================================================
    if target == WorldRegionId::GuangzhouFanfang {
        let reg = WorldRegionId::GuangzhouFanfang;
        let (cx, cy, cz) = (1_600.0f32, 0.80f32, 4_600.0f32);

        // Subtropical Lingnan shoreline grounds North/East/West of Pearl River Harbor (`tile_m = 2.6`)
        for &(ox, oz, w, d) in &[
            (0.0, -40.0, 156.0, 74.0),
            (-56.0, 22.0, 44.0, 62.0),
            (56.0, 22.0, 44.0, 62.0),
            (0.0, 62.0, 156.0, 32.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(w, 0.26, d, 2.6))),
                MeshMaterial3d(woodland_mat.clone()),
                Transform::from_xyz(cx + ox, cy - 0.15, cz + oz),
            ));
        }

        // Paved Fanfang Spice-Bazaar & Harbor Quay Plaza (`z = cz - 26 .. cz + 4.0`, crisp `2.0 m` flagstone!)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(70.0, 0.22, 30.0, 2.0))),
            MeshMaterial3d(quay_flagstone_mat.clone()),
            Transform::from_xyz(cx, cy - 0.08, cz - 11.0),
        ));
        // Ashlar Pearl River sea-wall embankment (`z = cz + 4.0`) + twin timber mooring jetties
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(74.0, 0.56, 1.10, 1.9))),
            MeshMaterial3d(ashlar_wall_mat.clone()),
            Transform::from_xyz(cx, cy + 0.16, cz + 4.0),
        ));
        for &jx in &[-21.5f32, 21.5] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(4.2, 0.36, 15.0, 2.0))),
                MeshMaterial3d(timber_jetty_mat.clone()),
                Transform::from_xyz(cx + jx, cy + 0.18, cz + 11.5),
            ));
        }

        // Pearl River Deepwater Harbor (`珠江海埠`): alluvial silt bed + UV-tiled South China Sea turquoise water!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(78.0, 0.12, 42.0, 4.0))),
            MeshMaterial3d(silt_bed_mat.clone()),
            Transform::from_xyz(cx, cy - 0.14, cz + 25.0),
        ));
        let pearl_water = water_materials.add(SongWaterMaterial {
            base: StandardMaterial {
                base_color: Color::srgba(0.05, 0.29, 0.31, 0.88),
                perceptual_roughness: 0.11,
                reflectance: 0.48,
                alpha_mode: AlphaMode::Blend,
                ..default()
            },
            extension: SongWaterExt {
                water: SongWaterParams {
                    deep_color: Vec4::new(0.015, 0.125, 0.165, 1.05),
                    shallow_color: Vec4::new(0.055, 0.295, 0.290, 0.88),
                    flow_params: Vec4::new(0.92, 0.20, 0.28, 0.14),
                    bounds_z: Vec4::new(cz + 4.0, cz + 46.0, 0.65, 0.0),
                    ..default()
                },
                water_normal_map: tex.water_normal.clone(),
            },
        });
        water_handles.push(pearl_water.clone());
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            NotShadowCaster,
            Mesh3d(meshes.add(build_tiled_water_plane(78.0, 42.0, 2.8))),
            MeshMaterial3d(pearl_water),
            Transform::from_xyz(cx, cy - 0.05, cz + 25.0),
        ));

        // Hero Monument #1: Iconic Cylindrical Huaisheng Guangta Lighthouse Minaret (`怀圣光塔`, `22.43 m`!)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m71_guangzhou_guangta.clone()),
            Transform::from_xyz(cx - 17.5, cy + 0.02, cz - 11.0),
        ));

        // Hero Monument #2: Maritime Silk Road Colonnaded Spice Bazaar Hall (`广州蕃坊`, `9.91 m`!)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m71_fanfang_bazaar_hall.clone()),
            Transform::from_xyz(cx + 4.5, cy + 0.02, cz - 12.5),
        ));

        // Hero Vessel #3: Buoyant Indian Ocean Lateen-Sail Arab *Dhow* (`大食蕃舶`, `12.8 m`, 4-pontoon!)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m71_arab_dhow_ship.clone()),
            Transform::from_xyz(cx - 4.0, cy - 0.36, cz + 16.5)
                .with_rotation(Quat::from_rotation_y(0.88)),
            HarborJunkVis {
                base_pos: Vec3::new(cx - 4.0, cy - 0.36, cz + 16.5),
                base_yaw: 0.88,
                phase: 0.6,
                scale: 1.00,
            },
        ));
        // Song *Fuchuan* Ocean Junk (`大宋福船`) moored beside East jetty with 4-pontoon buoyancy!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m56_fuchuan_junk.clone()),
            Transform::from_xyz(cx + 15.0, cy - 0.16, cz + 19.5)
                .with_rotation(Quat::from_rotation_y(-0.68))
                .with_scale(Vec3::splat(0.82)),
            HarborJunkVis {
                base_pos: Vec3::new(cx + 15.0, cy - 0.16, cz + 19.5),
                base_yaw: -0.68,
                phase: 2.3,
                scale: 0.82,
            },
        ));

        // Lingnan Harbor Crane, Cantonese Lychee-Tea Pavilion, Spice Stalls, Amphorae & Crates!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m56_harbor_crane.clone()),
            Transform::from_xyz(cx + 18.8, cy + 0.02, cz + 1.8)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI))
                .with_scale(Vec3::splat(0.88)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_rest_pavilion.clone()),
            Transform::from_xyz(cx + 24.0, cy + 0.02, cz - 9.5)
                .with_rotation(Quat::from_rotation_y(-0.32))
                .with_scale(Vec3::splat(1.06)),
        ));
        for &(tx, tz, yaw) in &[
            (-6.5f32, -3.5f32, 0.18f32),
            (13.5, -3.2, -0.22),
            (-16.5, -1.0, 0.35),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m39_night_market_stall.clone()),
                Transform::from_xyz(cx + tx, cy + 0.02, cz + tz)
                    .with_rotation(Quat::from_rotation_y(yaw)),
            ));
        }
        for &(ax, az) in &[(-1.2f32, -4.5f32), (9.8, -4.5), (17.5, -2.5), (-11.2, 0.8)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_amphora_cluster.clone()),
                Transform::from_xyz(cx + ax, cy + 0.02, cz + az),
            ));
        }
        for &(kx, kz, yaw) in &[(13.2f32, 1.5f32, 0.2f32), (-14.5, 1.8, -0.3)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.prop_market_crates.clone()),
                Transform::from_xyz(cx + kx, cy + 0.02, cz + kz)
                    .with_rotation(Quat::from_rotation_y(yaw)),
            ));
        }
        for &ox in &[-2.8f32, 11.8] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_incense_censer.clone()),
                Transform::from_xyz(cx + ox, cy + 0.02, cz - 6.8),
            ));
        }
        for &(lx, lz) in &[
            (-24.0f32, 2.2f32),
            (-8.0, 2.2),
            (8.0, 2.2),
            (25.0, 2.2),
            (-12.0, -14.0),
            (16.0, -14.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_stone_lantern.clone()),
                Transform::from_xyz(cx + lx, cy + 0.02, cz + lz),
            ));
        }

        // Lush subtropical Lingnan banyans, kapok-blossom trees & harbor granite outcrops
        for &(tx, tz, kind, sc, yaw) in GUANGZHOU_TREES {
            spawn_tree(
                commands,
                meshes,
                reg,
                cx + tx,
                cy - 0.04,
                cz + tz,
                kind,
                sc,
                yaw,
            );
        }
        for i in 0..22usize {
            let ux = cx - 38.0 + (i as f32) * 3.6;
            let uz = cz - 27.5 - (i % 3) as f32 * 2.8;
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
                    .with_rotation(Quat::from_rotation_y(i as f32 * 0.85))
                    .with_scale(Vec3::splat(1.22 + (i % 3) as f32 * 0.16)),
            ));
        }

        // Warm harbor beacon & Fanfang colonnade sky-bounce illumination
        for &(lx, ly, lz, inten) in &[
            (cx - 17.5, cy + 21.0, cz - 11.0, 38_000.0),
            (cx + 4.5, cy + 4.5, cz - 6.5, 44_000.0),
            (cx - 17.5, cy + 4.8, cz - 5.5, 32_000.0),
            (cx + 22.0, cy + 4.0, cz - 6.0, 26_000.0),
            (cx - 4.0, cy + 5.8, cz + 14.5, 36_000.0),
            (cx + 15.0, cy + 5.2, cz + 13.5, 28_000.0),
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
    // REGION 21 (M71 Wave 3 Capstone): `东岳泰山 · 十八盘南天门` (`+3,400, 18.50, -1,500`)
    // =========================================================================
    if target == WorldRegionId::TaishanAscent {
        let reg = WorldRegionId::TaishanAscent;
        let (cx, cy, cz) = (3_400.0f32, 18.50f32, -1_500.0f32);

        // Sacred alpine Mount Tai ground apron (`tex.woodland` granite-earth at crisp `2.2 m` tiling!)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(160.0, 0.26, 160.0, 2.2))),
            MeshMaterial3d(alpine_earth_mat.clone()),
            Transform::from_xyz(cx, cy - 0.15, cz),
        ));

        // Upper Tianjie Summit & Imperial Fengshan Terrace (`tex.cinema_courtyard`, `tile_m = 2.0`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(62.0, 0.22, 34.0, 2.0))),
            MeshMaterial3d(summit_courtyard_mat.clone()),
            Transform::from_xyz(cx, cy - 0.08, cz - 19.0),
        ));
        // South Pilgrim Gathering Terrace below Southern Gate of Heaven (`tex.mossy_flagstone`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(44.0, 0.22, 26.0, 2.0))),
            MeshMaterial3d(mossy_flagstone_mat.clone()),
            Transform::from_xyz(cx, cy - 0.08, cz + 12.0),
        ));

        // Iconic Eighteen Bends Ceremonial Granite Approach (`泰山十八盘石阶`, M75 flush-welded
        // at `cy + 0.01 m` matching `南天门` archway & sim `y = 18.50 m` so zero ankles ever sink!)
        for step in 0..8usize {
            let sz = cz + 16.5 - (step as f32) * 2.1;
            let sh = 0.08f32;
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(7.4, sh, 2.02, 1.8))),
                MeshMaterial3d(quay_flagstone_mat.clone()),
                Transform::from_xyz(cx, cy - 0.03, sz),
            ));
        }
        // Flanking ashlar Eighteen Bends stone balustrades & pilgrim lanterns
        for &sx in &[-4.1f32, 4.1] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(0.56, 1.10, 18.5, 1.6))),
                MeshMaterial3d(ashlar_wall_mat.clone()),
                Transform::from_xyz(cx + sx, cy + 0.52, cz + 9.0),
            ));
            for &sz in &[2.0f32, 9.5, 16.5] {
                commands.spawn((
                    OverworldGroundSlab,
                    RegionEntityScope(reg),
                    WorldAssetRoot(tex.glb_stone_lantern.clone()),
                    Transform::from_xyz(cx + sx * 1.35, cy + 0.02, cz + sz),
                ));
            }
        }

        // Hero Monument #1: Monumental Southern Gate of Heaven (`南天门 · 摩空阁`, `14.15 m`, imperial gold roof!)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m71_taishan_nantianmen.clone()),
            Transform::from_xyz(cx, cy, cz - 5.5),
        ));
        // Flanking granite pass retaining walls welding `南天门` cleanly into towering Taishan granite crags!
        for &side in &[-1.0f32, 1.0] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(16.0, 5.8, 4.2, 1.8))),
                MeshMaterial3d(ashlar_wall_mat.clone()),
                Transform::from_xyz(cx + side * 15.2, cy + 2.85, cz - 5.5),
            ));
        }

        // Hero Monument #2: Imperial Song Zhenzong *Fengshan* Altar & Stele (`玉皇顶封禅台` / `东岳泰山`, `9.01 m`!)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m71_taishan_fengshan_altar.clone()),
            Transform::from_xyz(cx + 13.5, cy + 0.02, cz - 21.5)
                .with_rotation(Quat::from_rotation_y(-0.22)),
        ));

        // North-West Tianjie Daoist Tea Pavilion (`天街望云亭`), Imperial Sword Stele & Ritual Braziers
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_rest_pavilion.clone()),
            Transform::from_xyz(cx - 14.5, cy + 0.02, cz - 19.5)
                .with_rotation(Quat::from_rotation_y(0.28))
                .with_scale(Vec3::splat(1.10)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_sword_stele.clone()),
            Transform::from_xyz(cx - 2.5, cy + 0.02, cz - 23.0),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_tea_table.clone()),
            Transform::from_xyz(cx - 9.2, cy + 0.02, cz - 17.2),
        ));
        for &(bx, bz) in &[(-5.2f32, 1.5f32), (5.2, 1.5), (4.5, -16.5)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m44_incense_brazier.clone()),
                Transform::from_xyz(cx + bx, cy + 0.02, cz + bz),
            ));
        }
        for &(ox, yaw) in &[(-5.6f32, 0.0f32), (5.6, 0.0)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m44_stone_lion.clone()),
                Transform::from_xyz(cx + ox, cy + 0.02, cz + 18.2)
                    .with_rotation(Quat::from_rotation_y(yaw)),
            ));
        }

        // Organic Multi-Facet Sculpted Mount Tai Granite Crag Monoliths framing the mountain gorge & summit!
        for &(rx, rz, sx, sy, sz, yaw) in &[
            (-24.5f32, -8.5f32, 6.8f32, 9.6f32, 6.0f32, 0.35f32),
            (24.5, -8.5, 6.8, 9.6, 6.0, -0.42),
            (-26.5, -28.5, 6.2, 8.4, 5.6, 1.15),
            (28.5, -28.0, 6.5, 8.8, 5.8, -1.08),
            (0.0, -35.0, 8.4, 9.5, 6.2, 0.18),
            (-16.5, 8.5, 3.2, 3.8, 3.0, 0.90),
            (16.5, 8.5, 3.2, 3.8, 3.0, -0.95),
            (25.5, 16.0, 2.8, 3.2, 2.6, 2.10),
            (-25.5, 16.0, 2.8, 3.2, 2.6, -2.05),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_taihu_rock.clone()),
                Transform::from_xyz(cx + rx, cy - 0.15, cz + rz)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::new(sx, sy, sz)),
            ));
        }

        // Ancient Gnarled Taishan Greeting Pines & Cliff Cypresses (`泰山迎客松 / 五大夫松`)
        for &(tx, tz, kind, sc, yaw) in TAISHAN_TREES {
            spawn_tree(
                commands,
                meshes,
                reg,
                cx + tx,
                cy - 0.04,
                cz + tz,
                kind,
                sc,
                yaw,
            );
        }
        for i in 0..24usize {
            let ang = (i as f32) * 0.261_799;
            let r = 27.5 + (i % 4) as f32 * 4.5;
            let ux = cx + ang.cos() * r;
            let uz = cz - 4.0 + ang.sin() * r * 0.85;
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
                    .with_rotation(Quat::from_rotation_y(ang * 1.9))
                    .with_scale(Vec3::splat(1.18 + (i % 3) as f32 * 0.16)),
            ));
        }

        // Warm golden summit & gatehouse architectural bounce illumination
        for &(lx, ly, lz, inten) in &[
            (cx, cy + 6.2, cz - 1.5, 46_000.0),
            (cx, cy + 5.6, cz + 3.5, 36_000.0),
            (cx + 13.5, cy + 5.8, cz - 17.5, 46_000.0),
            (cx - 14.5, cy + 4.4, cz - 16.5, 42_000.0),
            (cx, cy + 4.5, cz + 11.0, 28_000.0),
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
    // Live HM08 Skinned Citizens for the Streamed Wave-3 Region (`6` Named Citizens per region!)
    // Reuses `Wave1RegionalCitizenVis` so `sync_wave1_regional_citizens` runs real Idle/Walk clips!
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
