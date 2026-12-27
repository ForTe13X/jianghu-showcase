//! M70 Big Regional Expansion — Wave 2 Continent Macro-Regions (`16 -> 19` Playable Regions).
//!
//! Spawns three culturally, architecturally, and ecologically distinct Northern Song macro-regions
//! across the `24 km × 24 km` continent with strict `>= 1,570 m` zero-horizon-bleed separation:
//!   - **R17 `洛阳龙门 · 伊水石窟`** (`-1,450 m, -1,600 m`, `y = 2.80 m`):
//!     Monumental carved limestone Vairocana Buddha grotto (`奉先寺卢舍那大佛龛`, `16.9 m` tall),
//!     stratified Longmen gorge cliffs, UV-tiled Yi River (`伊水`) & stone crossing bridge,
//!     octagonal Royal Peony Garden pavilion (`国色天香`) surrounded by blooming crimson/gold peonies,
//!     West-Capital Poetry Society hall & 6 live animated HM08 Luoyang citizens.
//!   - **R18 `扬州二十四桥 · 漕运盐坊`** (`+2,100 m, +650 m`, `y = 1.20 m`):
//!     Iconic white-marble Twenty-Four Moon Bridge (`二十四桥`) spanning the UV-tiled Grand Canal (`大运河`),
//!     Northern Song pound-lock sluice gate (`真州复闸` — Qiao Weiyue, 984 CE), 2 four-pontoon
//!     Archimedean buoyant canal vessels, Lianghuai Salt-Guild inspection wharf & harbor crane,
//!     Slender West Lake weeping-willow promenade & 6 live animated HM08 Yangzhou citizens.
//!   - **R19 `燕云雄关 · 居庸烽燧`** (`-650 m, -3,900 m`, `y = 9.80 m`):
//!     Commanding ashlar frontier pass gatehouse (`居庸雄关`, vaulted `4.8 m × 4.4 m` pass archway +
//!     double-eave watchtower), flanking Great Wall curtain ramparts & rugged Yanshan granite crags,
//!     frontier smoke beacon tower (`烽燧台`) with glowing ember brazier, Northern Song Tea-Horse Bazaar
//!     (`茶马互市`) with warhorses & garrison tents, and 6 live animated HM08 Yanyun citizens.
//!
//! All entities carry `OverworldGroundSlab` + `RegionEntityScope(WorldRegionId)` and adhere strictly
//! to `AR7_METRIC_SCALE_PARITY` anchored to the `1.72 m` HM08 citizen.

use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_sim::SimWorld;
use jianghu_world::{TreeKind, WorldRegionId};

use crate::{
    SimRes,
    actors::build_ring_mesh,
    foliage_arch::{build_botanical_tree_meshes, build_understory_tuft_mesh, tiled_box_mesh},
    textures::{ProceduralTextures, SongWaterExt, SongWaterMaterial, SongWaterParams},
    wave1_render::{Wave1RegionalCitizenVis, build_tiled_water_plane},
    world_render::{HarborJunkVis, OverworldGroundSlab, RegionEntityScope},
};

/// M83 Destructible cantilevered Song timber war-balcony (`敌楼木栈`) along Yanyun Fortress walls.
#[derive(Component, Clone, Copy, Debug)]
pub struct M83CitadelBalconyVis {
    pub idx: usize,
    pub base_pos: Vec3,
}

/// M83 Stormveil vertical rooftop Qinggong shortcut ring & barred-gate loop marker.
#[derive(Component, Clone, Copy, Debug)]
pub struct M83CitadelShortcutVis {
    pub idx: usize,
    pub base_pos: Vec3,
}

/// M83 Tiered Set-Synergy Imperial War-Vault Chest rarity pillar beacon (`珍品 / 绝品 / 传世`).
#[derive(Component, Clone, Copy, Debug)]
pub struct M83CitadelChestBeacon {
    pub idx: usize,
    pub base_height: f32,
}

/// M83 Towering subterranean/sanctum `镇岳铁浮屠 · 幽冥战尊` Iron Pagoda Dreadlord Boss visual.
#[derive(Component, Clone, Copy, Debug)]
pub struct M83IronPagodaBossVis {
    pub base_pos: Vec3,
}

/// Deterministic collapse transform `(offset_y, pitch_rad, scale_xyz)` for a shattered M83 timber balcony.
#[must_use]
pub fn eval_m83_balcony_collapse(collapsed: bool, collapse_ticks: u16) -> (f32, f32, Vec3) {
    if !collapsed {
        return (0.0, 0.0, Vec3::ONE);
    }
    let u = (f32::from(collapse_ticks) / 28.0).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - u) * (1.0 - u);
    let drop_y = -0.92 * ease;
    let pitch = 0.42 * ease;
    let sc = Vec3::new(1.0 + 0.06 * ease, 1.0 - 0.56 * ease, 1.0 + 0.08 * ease);
    (drop_y, pitch, sc)
}

const LUOYANG_TREES: &[(f32, f32, u8, f32, f32)] = &[
    (-24.0, 7.5, 0u8, 1.50f32, 0.4f32),
    (-10.5, 6.2, 0, 1.44, 1.2),
    (10.5, 6.2, 0, 1.48, 2.1),
    (25.0, 7.2, 0, 1.56, 3.0),
    (26.5, 19.5, 1, 1.46, 0.8),
    (-25.5, 20.0, 1, 1.42, 2.5),
    (-20.0, -7.8, 2, 1.54, 0.6),
    (20.0, -7.8, 2, 1.58, 1.9),
    (-30.0, -9.5, 3, 1.52, 2.8),
    (30.0, -9.5, 3, 1.50, 0.3),
    (-16.0, 26.0, 2, 1.56, 1.4),
    (16.0, 26.0, 2, 1.60, 2.2),
];

const YANGZHOU_TREES: &[(f32, f32, u8, f32, f32)] = &[
    (-12.2, 23.0, 0u8, 1.56f32, 0.4f32),
    (-12.2, 0.5, 0, 1.50, 1.5),
    (-12.2, -19.5, 0, 1.54, 2.3),
    (12.2, 24.0, 0, 1.52, 0.9),
    (12.2, -20.5, 0, 1.58, 2.8),
    (-26.5, 15.0, 1, 1.46, 0.6),
    (-26.5, -6.0, 1, 1.44, 2.0),
    (27.5, 18.0, 1, 1.48, 1.2),
    (27.5, -14.0, 2, 1.52, 2.6),
    (-28.0, -24.0, 2, 1.56, 0.3),
];

const YANYUN_TREES: &[(f32, f32, u8, f32, f32)] = &[
    (-26.5, -5.0, 2u8, 1.50f32, 0.5f32),
    (-28.0, 14.0, 3, 1.54, 1.7),
    (28.0, -6.0, 2, 1.52, 2.4),
    (27.5, 11.5, 3, 1.48, 0.9),
    (33.0, 2.0, 2, 1.56, 1.8),
    (36.0, 15.0, 3, 1.52, 0.6),
    (-18.0, 25.0, 2, 1.58, 1.3),
    (18.0, 25.0, 2, 1.56, 2.8),
    (-32.0, -23.0, 3, 1.60, 0.4),
    (32.0, -23.0, 3, 1.60, 2.1),
    (8.0, 29.0, 2, 1.48, 1.1),
    (-8.0, 29.0, 3, 1.48, 2.5),
];

/// Authoritative `(center_xz, local_tree_specs)` table for Wave-2 outer regions (`R17–R19`).
#[cfg(test)]
pub(crate) fn macro_city_tree_specs(
    region: WorldRegionId,
) -> Option<crate::botaniq_flora::MacroCityTreeTable> {
    match region {
        WorldRegionId::LuoyangLongmen => Some(((-1_450.0, -1_600.0), LUOYANG_TREES)),
        WorldRegionId::YangzhouCanal => Some(((2_100.0, 650.0), YANGZHOU_TREES)),
        WorldRegionId::YanyunPass => Some(((-650.0, -3_900.0), YANYUN_TREES)),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_wave2_single_region(
    target: WorldRegionId,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    water_materials: &mut Assets<SongWaterMaterial>,
    water_handles: &mut Vec<Handle<SongWaterMaterial>>,
    tex: &ProceduralTextures,
    sim: &SimWorld,
) {
    // Shared high-fidelity PBR materials (tactile mossy flagstones, setts, limestone cliffs & woodland!)
    let woodland_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.68, 0.75, 0.56),
        base_color_texture: Some(tex.woodland.diffuse.clone()),
        normal_map_texture: Some(tex.woodland.normal.clone()),
        occlusion_texture: Some(tex.woodland.arm.clone()),
        perceptual_roughness: 0.90,
        ..default()
    });
    let steppe_ground_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.68, 0.64, 0.50),
        base_color_texture: Some(tex.woodland.diffuse.clone()),
        normal_map_texture: Some(tex.woodland.normal.clone()),
        occlusion_texture: Some(tex.woodland.arm.clone()),
        perceptual_roughness: 0.90,
        ..default()
    });
    let mossy_flagstone_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.78, 0.71),
        base_color_texture: Some(tex.mossy_flagstone.diffuse.clone()),
        normal_map_texture: Some(tex.mossy_flagstone.normal.clone()),
        occlusion_texture: Some(tex.mossy_flagstone.arm.clone()),
        perceptual_roughness: 0.82,
        ..default()
    });
    let canal_wharf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.75, 0.70),
        base_color_texture: Some(tex.cinema_flagstone.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_flagstone.normal.clone()),
        occlusion_texture: Some(tex.cinema_flagstone.arm.clone()),
        perceptual_roughness: 0.80,
        ..default()
    });
    let frontier_slate_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.74, 0.72, 0.67),
        base_color_texture: Some(tex.cinema_courtyard.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_courtyard.normal.clone()),
        occlusion_texture: Some(tex.cinema_courtyard.arm.clone()),
        perceptual_roughness: 0.82,
        ..default()
    });
    let ashlar_stone_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.74, 0.73, 0.69),
        base_color_texture: Some(tex.cinema_ashlar_wall.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_ashlar_wall.normal.clone()),
        occlusion_texture: Some(tex.cinema_ashlar_wall.arm.clone()),
        perceptual_roughness: 0.82,
        ..default()
    });
    let silt_bed_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.06, 0.14, 0.14),
        base_color_texture: Some(tex.alluvial_silt.diffuse.clone()),
        perceptual_roughness: 0.96,
        ..default()
    });
    let mulch_soil_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.25, 0.19),
        base_color_texture: Some(tex.woodland.diffuse.clone()),
        normal_map_texture: Some(tex.woodland.normal.clone()),
        perceptual_roughness: 0.94,
        ..default()
    });
    let timber_rail_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.58, 0.44, 0.30),
        base_color_texture: Some(tex.weathered_plank.diffuse.clone()),
        normal_map_texture: Some(tex.weathered_plank.normal.clone()),
        perceptual_roughness: 0.80,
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
    let willow_leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.66, 0.34),
        base_color_texture: Some(tex.birch_spray.diffuse.clone()),
        occlusion_texture: Some(tex.birch_spray.arm.clone()),
        perceptual_roughness: 0.80,
        diffuse_transmission: 0.30,
        alpha_mode: AlphaMode::Mask(0.34),
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let peach_leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.64, 0.72),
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
        base_color: Color::srgb(0.30, 0.46, 0.32),
        base_color_texture: Some(tex.woodland_bough.diffuse.clone()),
        occlusion_texture: Some(tex.woodland_bough.arm.clone()),
        perceptual_roughness: 0.84,
        diffuse_transmission: 0.22,
        alpha_mode: AlphaMode::Mask(0.36),
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let grass_tuft_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.46, 0.60, 0.32),
        base_color_texture: Some(tex.prairie_understory.diffuse.clone()),
        occlusion_texture: Some(tex.prairie_understory.arm.clone()),
        perceptual_roughness: 0.84,
        diffuse_transmission: 0.24,
        alpha_mode: AlphaMode::Mask(0.36),
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let steppe_tuft_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.66, 0.60, 0.40),
        base_color_texture: Some(tex.prairie_understory.diffuse.clone()),
        occlusion_texture: Some(tex.prairie_understory.arm.clone()),
        perceptual_roughness: 0.88,
        diffuse_transmission: 0.20,
        alpha_mode: AlphaMode::Mask(0.36),
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    // Shared botanical tree & tuft meshes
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
            0 => (&willow_trunk_h, &willow_canopy_h, &willow_leaf_mat),
            1 => (&peach_trunk_h, &peach_canopy_h, &peach_leaf_mat),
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
    // REGION 17 (M70 Wave 2): `洛阳龙门 · 伊水石窟` (`-1,450, 2.80, -1,600`)
    // =========================================================================
    if target == WorldRegionId::LuoyangLongmen {
        let reg = WorldRegionId::LuoyangLongmen;
        let (cx, cy, cz) = (-1_450.0f32, 2.80f32, -1_600.0f32);

        // Outer woodland skirt framed around the Yi River valley (`tile_m = 3.4`)
        for &(ox, oz, w, d) in &[
            (0.0, -40.0, 152.0, 56.0),
            (0.0, 40.0, 152.0, 56.0),
            (-54.0, 0.0, 44.0, 40.0),
            (54.0, 0.0, 44.0, 40.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(w, 0.24, d, 3.4))),
                MeshMaterial3d(woodland_mat.clone()),
                Transform::from_xyz(cx + ox, cy - 0.14, cz + oz),
            ));
        }

        // North Longmen Grotto Terrace & South Peony Garden Courtyard (`tex.mossy_flagstone`, `tile_m = 2.1`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(64.0, 0.20, 22.0, 2.1))),
            MeshMaterial3d(mossy_flagstone_mat.clone()),
            Transform::from_xyz(cx, cy - 0.08, cz - 15.5),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(66.0, 0.20, 24.0, 2.1))),
            MeshMaterial3d(mossy_flagstone_mat.clone()),
            Transform::from_xyz(cx, cy - 0.08, cz + 16.5),
        ));

        // Yi River (`伊水`): recessed alluvial silt bed + UV-tiled SongWaterMaterial channel (`68 m × 8.8 m`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(68.0, 0.12, 9.2, 4.0))),
            MeshMaterial3d(silt_bed_mat.clone()),
            Transform::from_xyz(cx, cy - 0.14, cz),
        ));
        let yi_water = water_materials.add(SongWaterMaterial {
            base: StandardMaterial {
                base_color: Color::srgba(0.06, 0.25, 0.27, 0.88),
                perceptual_roughness: 0.12,
                reflectance: 0.48,
                alpha_mode: AlphaMode::Blend,
                ..default()
            },
            extension: SongWaterExt {
                water: SongWaterParams {
                    deep_color: Vec4::new(0.015, 0.110, 0.135, 1.05),
                    shallow_color: Vec4::new(0.055, 0.255, 0.245, 0.88),
                    flow_params: Vec4::new(0.82, 0.18, 0.26, 0.14),
                    bounds_z: Vec4::new(cz - 5.0, cz + 5.0, 0.65, 0.0),
                    ..default()
                },
                water_normal_map: tex.water_normal.clone(),
            },
        });
        water_handles.push(yi_water.clone());
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            NotShadowCaster,
            Mesh3d(meshes.add(build_tiled_water_plane(68.0, 8.8, 2.8))),
            MeshMaterial3d(yi_water),
            Transform::from_xyz(cx, cy - 0.05, cz),
        ));

        // Stone Yi River embankment curbs (`z = ±4.5 m`) + central stone crossing bridge (`x = cx`)
        for &sz in &[-4.55f32, 4.55] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(66.0, 0.44, 0.75, 2.2))),
                MeshMaterial3d(ashlar_stone_mat.clone()),
                Transform::from_xyz(cx, cy + 0.14, cz + sz),
            ));
        }
        // Graceful stone bridge crossing Yi River from Peony Garden to Longmen Grottoes
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(5.2, 0.46, 10.6, 1.8))),
            MeshMaterial3d(canal_wharf_mat.clone()),
            Transform::from_xyz(cx, cy + 0.34, cz),
        ));
        for &bx in &[-2.42f32, 2.42] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(0.28, 0.88, 10.4, 1.6))),
                MeshMaterial3d(ashlar_stone_mat.clone()),
                Transform::from_xyz(cx + bx, cy + 0.92, cz),
            ));
        }

        // Hero Monument #1: Carved Limestone Vairocana Buddha Grotto (`奉先寺卢舍那大佛龛`, `16.9 m` tall)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m70_longmen_buddha_niche.clone()),
            Transform::from_xyz(cx, cy, cz - 17.5).with_scale(Vec3::splat(1.05)),
        ));
        // Flanking sculpted organic Longmen Gorge limestone crag monoliths framing the Buddha shrine!
        // Uses real multi-facet sculpted rock geometry instead of flat geometric frustums!
        for &(rx, rz, sx, sy, sz, yaw) in &[
            (-13.8f32, -19.5f32, 6.2f32, 9.2f32, 5.4f32, 0.35f32),
            (13.8, -19.5, 6.2, 9.2, 5.4, -0.42),
            (-22.5, -16.8, 5.6, 7.2, 5.0, 1.10),
            (22.5, -16.8, 5.6, 7.2, 5.0, -1.15),
            (-11.2, -13.0, 1.85, 2.05, 1.85, 0.80),
            (11.2, -13.0, 1.85, 2.05, 1.85, -0.90),
            (-18.5, -13.5, 2.25, 2.60, 2.10, 2.10),
            (18.5, -13.5, 2.25, 2.60, 2.10, -2.05),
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

        // Ceremonial incense censers, stone lanterns & twin civic stone lions framing the grotto plaza
        for &ox in &[-5.6f32, 5.6] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_incense_censer.clone()),
                Transform::from_xyz(cx + ox, cy + 0.02, cz - 10.5),
            ));
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_stone_lantern.clone()),
                Transform::from_xyz(cx + ox * 1.65, cy + 0.02, cz - 7.0),
            ));
        }
        for &(ox, yaw) in &[(-4.4f32, 0.0f32), (4.4, 0.0)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m44_stone_lion.clone()),
                Transform::from_xyz(cx + ox, cy + 0.02, cz + 7.2)
                    .with_rotation(Quat::from_rotation_y(yaw)),
            ));
        }

        // Hero Monument #2: Royal Peony Garden Octagonal Pavilion (`国色天香亭`, East South Bank)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m70_peony_garden_pavilion.clone()),
            Transform::from_xyz(cx + 15.0, cy + 0.02, cz + 13.5)
                .with_rotation(Quat::from_rotation_y(-0.35)),
        ));
        // West-Capital Luoyang Poetry Society (`西京洛阳诗社`) timber pavilion & guqin salon
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_rest_pavilion.clone()),
            Transform::from_xyz(cx - 15.5, cy + 0.02, cz + 14.5)
                .with_rotation(Quat::from_rotation_y(0.32))
                .with_scale(Vec3::splat(1.06)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_guqin_stand.clone()),
            Transform::from_xyz(cx - 11.2, cy + 0.02, cz + 13.2),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_tea_table.clone()),
            Transform::from_xyz(cx + 9.2, cy + 0.02, cz + 15.6),
        ));

        // M73: 4 Sculpted Botaniq Imperial Luoyang Peony Planter Beds (`姚黄 / 魏紫 / 洛阳红`) —
        // replaces legacy icosphere bushes with multi-petal alpha-cutout `m73_botaniq_peony_shrub.glb`!
        for (bi, &(px, pz)) in [(7.5f32, 9.2f32), (22.5, 9.2), (7.5, 19.6), (-7.5, 10.0)]
            .iter()
            .enumerate()
        {
            if crate::botaniq_flora::flora_blocked_by_macro_interior(
                reg,
                cx + px,
                cz + pz,
                crate::botaniq_flora::MACRO_INTERIOR_FLORA_MARGIN_M,
            ) {
                continue;
            }
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(5.2, 0.36, 3.0, 1.8))),
                MeshMaterial3d(ashlar_stone_mat.clone()),
                Transform::from_xyz(cx + px, cy + 0.16, cz + pz),
            ));
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(4.6, 0.30, 2.4, 1.6))),
                MeshMaterial3d(mulch_soil_mat.clone()),
                Transform::from_xyz(cx + px, cy + 0.22, cz + pz),
            ));
            for (si, &(fx, fz, sc)) in [
                (-1.45f32, -0.12f32, 0.80f32),
                (0.0, 0.15, 0.88),
                (1.45, -0.10, 0.82),
            ]
            .iter()
            .enumerate()
            {
                if crate::botaniq_flora::flora_blocked_by_macro_interior(
                    reg,
                    cx + px + fx,
                    cz + pz + fz,
                    crate::botaniq_flora::MACRO_INTERIOR_FLORA_MARGIN_M,
                ) {
                    continue;
                }
                commands.spawn((
                    OverworldGroundSlab,
                    RegionEntityScope(reg),
                    WorldAssetRoot(tex.glb_m73_botaniq_peony_shrub.clone()),
                    Transform::from_xyz(cx + px + fx, cy + 0.34, cz + pz + fz)
                        .with_rotation(Quat::from_rotation_y(
                            (bi as f32) * 1.15 + (si as f32) * 1.95,
                        ))
                        .with_scale(Vec3::splat(sc)),
                ));
            }
        }

        // Mature Song willows, peach trees, pines & lush understory tufts framing Yi River & gardens
        for &(tx, tz, kind, sc, yaw) in LUOYANG_TREES {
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
            let r = 27.0 + (i % 4) as f32 * 4.5;
            let ux = cx + ang.cos() * r;
            let uz = cz + ang.sin() * r * 0.88;
            if (uz - cz).abs() < 6.0
                || crate::botaniq_flora::flora_blocked_by_macro_interior(
                    reg,
                    ux,
                    uz,
                    crate::botaniq_flora::MACRO_INTERIOR_TUFT_MARGIN_M,
                )
            {
                continue;
            }
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                NotShadowCaster,
                Mesh3d(tuft_mesh_h.clone()),
                MeshMaterial3d(grass_tuft_mat.clone()),
                Transform::from_xyz(ux, cy - 0.02, uz)
                    .with_rotation(Quat::from_rotation_y(ang * 1.9))
                    .with_scale(Vec3::splat(1.15 + (i % 3) as f32 * 0.16)),
            ));
        }

        // Warm shrine, Buddha niche & Peony Pavilion sky-bounce fill illumination (eliminates crushed shadows!)
        for &(lx, ly, lz, inten) in &[
            (cx, cy + 7.5, cz - 12.5, 52_000.0),
            (cx - 8.5, cy + 5.0, cz - 12.0, 32_000.0),
            (cx + 8.5, cy + 5.0, cz - 12.0, 32_000.0),
            (cx + 15.0, cy + 2.8, cz + 13.5, 68_000.0),
            (cx + 11.5, cy + 4.4, cz + 17.5, 54_000.0),
            (cx + 19.0, cy + 4.6, cz + 16.5, 42_000.0),
            (cx - 15.5, cy + 3.6, cz + 14.5, 28_000.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                PointLight {
                    color: Color::srgb(1.0, 0.86, 0.62),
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
    // REGION 18 (M70 Wave 2): `扬州二十四桥 · 漕运盐坊` (`+2,100, 1.20, +650`)
    // =========================================================================
    if target == WorldRegionId::YangzhouCanal {
        let reg = WorldRegionId::YangzhouCanal;
        let (cx, cy, cz) = (2_100.0f32, 1.20f32, 650.0f32);

        // Outer Jiangnan woodland embankments framing East & West of the Grand Canal (`tile_m = 3.4`)
        for &(ox, oz, w, d) in &[
            (-48.0, 0.0, 56.0, 148.0),
            (48.0, 0.0, 56.0, 148.0),
            (0.0, -56.0, 42.0, 36.0),
            (0.0, 56.0, 42.0, 36.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(w, 0.24, d, 3.4))),
                MeshMaterial3d(woodland_mat.clone()),
                Transform::from_xyz(cx + ox, cy - 0.14, cz + oz),
            ));
        }

        // West Willow Tea Promenade (`tex.mossy_flagstone`) & East Lianghuai Salt-Guild Wharf (`tex.park_setts`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(22.0, 0.22, 74.0, 2.1))),
            MeshMaterial3d(mossy_flagstone_mat.clone()),
            Transform::from_xyz(cx - 20.5, cy - 0.08, cz),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(22.0, 0.22, 74.0, 2.0))),
            MeshMaterial3d(canal_wharf_mat.clone()),
            Transform::from_xyz(cx + 20.5, cy - 0.08, cz),
        ));

        // Grand Canal (`大运河`): recessed silt bed + UV-tiled SongWaterMaterial channel (`18.4 m × 78 m`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(19.0, 0.12, 78.0, 4.0))),
            MeshMaterial3d(silt_bed_mat.clone()),
            Transform::from_xyz(cx, cy - 0.14, cz),
        ));
        let canal_water = water_materials.add(SongWaterMaterial {
            base: StandardMaterial {
                base_color: Color::srgba(0.05, 0.27, 0.28, 0.88),
                perceptual_roughness: 0.11,
                reflectance: 0.48,
                alpha_mode: AlphaMode::Blend,
                ..default()
            },
            extension: SongWaterExt {
                water: SongWaterParams {
                    deep_color: Vec4::new(0.012, 0.118, 0.145, 1.05),
                    shallow_color: Vec4::new(0.048, 0.275, 0.260, 0.88),
                    flow_params: Vec4::new(0.88, 0.16, 0.26, 0.14),
                    bounds_z: Vec4::new(cz - 39.0, cz + 39.0, 0.65, 0.0),
                    ..default()
                },
                water_normal_map: tex.water_normal.clone(),
            },
        });
        water_handles.push(canal_water.clone());
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            NotShadowCaster,
            Mesh3d(meshes.add(build_tiled_water_plane(18.6, 78.0, 2.8))),
            MeshMaterial3d(canal_water),
            Transform::from_xyz(cx, cy - 0.05, cz),
        ));

        // Ashlar stone canal quay walls along both banks (`x = ±9.45 m`)
        for &qx in &[-9.45f32, 9.45] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(0.95, 0.48, 76.0, 2.2))),
                MeshMaterial3d(ashlar_stone_mat.clone()),
                Transform::from_xyz(cx + qx, cy + 0.14, cz),
            ));
        }

        // Hero Monument #1: Iconic White-Marble Twenty-Four Moon Bridge (`二十四桥`, spanning X cleanly!)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m70_yangzhou_24bridge.clone()),
            Transform::from_xyz(cx, cy, cz + 4.5),
        ));

        // Hero Monument #2: Northern Song Grand Canal Pound-Lock Gate (`真州复闸`, Qiao Weiyue 984 CE)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m70_canal_lock_gate.clone()),
            Transform::from_xyz(cx, cy, cz - 14.5),
        ));
        // Stone lock-wing masonry abutments bridging `m70_canal_lock_gate` cleanly into the canal quays
        for &sx in &[-7.8f32, 7.8] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(3.2, 3.6, 6.2, 2.0))),
                MeshMaterial3d(ashlar_stone_mat.clone()),
                Transform::from_xyz(cx + sx, cy + 1.80, cz - 14.5),
            ));
        }

        // 2 Four-Pontoon Archimedean Buoyant Canal Vessels (`HarborJunkVis`) gliding cleanly in open canal!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m69_westlake_huafang.clone()),
            Transform::from_xyz(cx - 1.2, cy - 0.34, cz + 21.5)
                .with_rotation(Quat::from_rotation_y(0.05))
                .with_scale(Vec3::splat(0.94)),
            HarborJunkVis {
                base_pos: Vec3::new(cx - 1.2, cy - 0.34, cz + 21.5),
                base_yaw: 0.05,
                phase: 0.9,
                scale: 0.94,
            },
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_grain_barge.clone()),
            Transform::from_xyz(cx + 0.6, cy - 0.14, cz - 5.2)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::splat(0.95)),
            HarborJunkVis {
                base_pos: Vec3::new(cx + 0.6, cy - 0.14, cz - 5.2),
                base_yaw: std::f32::consts::FRAC_PI_2,
                phase: 2.7,
                scale: 0.95,
            },
        ));

        // East Bank: Lianghuai Salt-Guild Inspection Hall (`两淮盐运司`) + Wharf Crane + Salt/Grain Crates
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m56_shibosi_hall.clone()),
            Transform::from_xyz(cx + 21.0, cy + 0.02, cz + 8.0)
                .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::splat(0.86)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m56_harbor_crane.clone()),
            Transform::from_xyz(cx + 11.4, cy + 0.02, cz - 5.5)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::splat(0.88)),
        ));
        for &(ox, oz, yaw) in &[
            (13.2f32, 11.5f32, 0.2f32),
            (13.8, 15.2, -0.3),
            (13.5, -1.5, 0.4),
            (16.0, -9.5, 0.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.prop_market_crates.clone()),
                Transform::from_xyz(cx + ox, cy + 0.02, cz + oz)
                    .with_rotation(Quat::from_rotation_y(yaw)),
            ));
        }
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m39_night_market_stall.clone()),
            Transform::from_xyz(cx + 17.0, cy + 0.02, cz + 19.5)
                .with_rotation(Quat::from_rotation_y(-0.25)),
        ));

        // West Bank: Slender West Lake Willow Promenade & Huaiyang Morning Tea Pavilion (`瘦西湖茶楼`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m54_rest_pavilion.clone()),
            Transform::from_xyz(cx - 18.5, cy + 0.02, cz + 10.5)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::splat(1.08)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m39_night_market_stall.clone()),
            Transform::from_xyz(cx - 17.5, cy + 0.02, cz - 7.5)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
        ));
        for &(ox, oz) in &[(-12.8f32, 13.5f32), (-12.8, 18.0), (-12.8, -2.5)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_tea_table.clone()),
                Transform::from_xyz(cx + ox, cy + 0.02, cz + oz),
            ));
        }
        for &(ox, oz) in &[
            (-10.5f32, 9.5f32),
            (10.5, 9.5),
            (-10.5, -9.5),
            (10.5, -9.5),
            (-10.5, 22.0),
            (10.5, 22.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_stone_lantern.clone()),
                Transform::from_xyz(cx + ox, cy + 0.02, cz + oz),
            ));
        }

        // Iconic Yangzhou weeping willows & peach blossoms lining the Grand Canal embankments!
        for &(tx, tz, kind, sc, yaw) in YANGZHOU_TREES {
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
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let ux = cx + side * (29.0 + (i % 3) as f32 * 4.2);
            let uz = cz - 30.0 + (i as f32) * 2.8;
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
                MeshMaterial3d(grass_tuft_mat.clone()),
                Transform::from_xyz(ux, cy - 0.02, uz)
                    .with_rotation(Quat::from_rotation_y(i as f32 * 0.7))
                    .with_scale(Vec3::splat(1.18 + (i % 3) as f32 * 0.14)),
            ));
        }

        // Warm canal wharf, bridge & lock lanterns
        for &(lx, ly, lz, inten) in &[
            (cx, cy + 5.8, cz + 4.5, 22_000.0),
            (cx, cy + 6.4, cz - 14.5, 22_000.0),
            (cx - 17.0, cy + 3.4, cz + 10.5, 16_000.0),
            (cx + 18.5, cy + 3.6, cz + 8.0, 18_000.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                PointLight {
                    color: Color::srgb(1.0, 0.80, 0.44),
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
    // REGION 19 (M70 Wave 2): `燕云雄关 · 居庸烽燧` (`-650, 9.80, -3,900`)
    // =========================================================================
    if target == WorldRegionId::YanyunPass {
        let reg = WorldRegionId::YanyunPass;
        let (cx, cy, cz) = (-650.0f32, 9.80f32, -3_900.0f32);

        // Rugged Northern steppe mountain-pass ground apron (`tex.woodland` steppe-olive at crisp 2.2m tiling!)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(156.0, 0.24, 156.0, 2.2))),
            MeshMaterial3d(steppe_ground_mat.clone()),
            Transform::from_xyz(cx, cy - 0.14, cz),
        ));

        // Central slate-stone garrison parade & horse-bazaar plaza (`tex.slate_yard`, `tile_m = 2.1`)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(58.0, 0.20, 44.0, 2.1))),
            MeshMaterial3d(frontier_slate_mat.clone()),
            Transform::from_xyz(cx, cy - 0.08, cz + 4.0),
        ));
        // Imperial military post-road leading straight through the vaulted `居庸雄关` archway!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(6.4, 0.22, 64.0, 1.9))),
            MeshMaterial3d(canal_wharf_mat.clone()),
            Transform::from_xyz(cx, cy - 0.05, cz - 2.0),
        ));

        // Hero Monument #1: Commanding Ashlar Frontier Pass Fortress Gate (`居庸雄关`, `14.51 m` tall)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m70_yanyun_fortress_gate.clone()),
            Transform::from_xyz(cx, cy, cz - 13.5),
        ));

        // Flanking Northern Song Great Wall curtain wings + buttress piers & crenellated merlons (tight 1.8m ashlar UVs!)
        for &side in &[-1.0f32, 1.0] {
            let wall_cx = cx + side * 21.5;
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                Mesh3d(meshes.add(tiled_box_mesh(27.0, 6.2, 4.6, 1.8))),
                MeshMaterial3d(ashlar_stone_mat.clone()),
                Transform::from_xyz(wall_cx, cy + 3.05, cz - 13.5),
            ));
            // Vertical ashlar buttress pilasters breaking up the curtain wall rhythmically
            for &bx in &[12.0f32, 19.5, 27.0] {
                commands.spawn((
                    OverworldGroundSlab,
                    RegionEntityScope(reg),
                    Mesh3d(meshes.add(tiled_box_mesh(1.9, 6.3, 1.1, 1.6))),
                    MeshMaterial3d(ashlar_stone_mat.clone()),
                    Transform::from_xyz(cx + side * bx, cy + 3.10, cz - 10.9),
                ));
            }
            for m in 0..9usize {
                let mx = cx + side * (10.2 + m as f32 * 2.8);
                commands.spawn((
                    OverworldGroundSlab,
                    RegionEntityScope(reg),
                    Mesh3d(meshes.add(tiled_box_mesh(1.35, 1.15, 0.65, 1.3))),
                    MeshMaterial3d(ashlar_stone_mat.clone()),
                    Transform::from_xyz(mx, cy + 6.70, cz - 11.45),
                ));
            }
        }
        // Organic multi-facet sculpted Yanshan granite crag monoliths behind & flanking the Great Wall
        // (zero smooth geometric pyramids or pitch-black shadow walls!)
        for &(rx, rz, sx, sy, sz, yaw) in &[
            (-24.0f32, -23.5f32, 7.0f32, 9.5f32, 6.2f32, 0.42f32),
            (24.0, -23.5, 7.0, 9.5, 6.2, -0.50),
            (-36.5, -16.0, 6.4, 8.2, 5.8, 1.25),
            (36.5, -16.0, 6.4, 8.2, 5.8, -1.18),
            (32.5, -2.5, 3.4, 4.2, 3.2, 0.88),
            (35.0, 7.5, 3.0, 3.4, 2.8, 2.05),
            (-34.0, 5.5, 3.2, 3.8, 3.0, -1.65),
            (26.5, -8.0, 1.85, 2.15, 1.80, 0.30),
            (25.5, 4.5, 1.55, 1.70, 1.55, 1.40),
            (-24.0, -8.5, 1.75, 1.95, 1.70, -0.75),
            (29.5, -9.0, 1.35, 1.45, 1.35, 2.30),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_taihu_rock.clone()),
                Transform::from_xyz(cx + rx, cy - 0.12, cz + rz)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::new(sx, sy, sz)),
            ));
        }

        // Hero Monument #2: Frontier Signal Beacon Tower (`烽燧台`, `11.23 m` tall) on East watch terrace
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(8.4, 0.80, 8.4, 2.2))),
            MeshMaterial3d(ashlar_stone_mat.clone()),
            Transform::from_xyz(cx + 18.5, cy + 0.36, cz - 1.5),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_m70_frontier_beacon_tower.clone()),
            Transform::from_xyz(cx + 18.5, cy + 0.74, cz - 1.5)
                .with_rotation(Quat::from_rotation_y(-0.22)),
        ));

        // West Courtyard: Northern Song Tea-Horse Frontier Bazaar (`北境茶马互市`)!
        // Timber corral fence + 3 tethered Song warhorses (`1.00x` metric scale parity!)
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(meshes.add(tiled_box_mesh(11.0, 0.16, 0.16, 2.0))),
            MeshMaterial3d(timber_rail_mat.clone()),
            Transform::from_xyz(cx - 15.5, cy + 1.05, cz + 1.5),
        ));
        for &(hx, hz, yaw) in &[
            (-18.5f32, 4.5f32, 0.65f32),
            (-14.8, 5.2, 0.20),
            (-11.4, 4.2, -0.45),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_song_warhorse.clone()),
                Transform::from_xyz(cx + hx, cy + 0.02, cz + hz)
                    .with_rotation(Quat::from_rotation_y(yaw)),
            ));
        }
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_horse_hitching_post.clone()),
            Transform::from_xyz(cx - 15.0, cy + 0.02, cz + 2.0),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_firewood_stack.clone()),
            Transform::from_xyz(cx - 21.5, cy + 0.02, cz + 5.0),
        ));
        // Bazaar tents, military siege ballista, war drums, supply carts & glowing frontier braziers
        for &(tx, tz, yaw) in &[
            (-16.0f32, 13.5f32, 0.15f32),
            (-8.5, 15.0, -0.18),
            (13.5, 13.0, -0.40),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m39_night_market_stall.clone()),
                Transform::from_xyz(cx + tx, cy + 0.02, cz + tz)
                    .with_rotation(Quat::from_rotation_y(yaw)),
            ));
        }
        for &(ox, oz) in &[(-5.6f32, -6.5f32), (5.6, -6.5), (12.0, 4.5)] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_m44_incense_brazier.clone()),
                Transform::from_xyz(cx + ox, cy + 0.02, cz + oz),
            ));
        }
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_siege_ballista.clone()),
            Transform::from_xyz(cx + 8.5, cy + 0.02, cz - 7.8)
                .with_rotation(Quat::from_rotation_y(0.25)),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_war_drum.clone()),
            Transform::from_xyz(cx - 8.5, cy + 0.02, cz - 7.8),
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            WorldAssetRoot(tex.glb_oxcart.clone()),
            Transform::from_xyz(cx + 8.5, cy + 0.02, cz + 17.0)
                .with_rotation(Quat::from_rotation_y(0.45)),
        ));

        // Hardy Northern alpine pines, cliff cypresses & golden-dry steppe grass tufts (dense frontier ecology!)
        for &(tx, tz, kind, sc, yaw) in YANYUN_TREES {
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
            let uz = cz + 4.0 + ang.sin() * r * 0.85;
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
                MeshMaterial3d(steppe_tuft_mat.clone()),
                Transform::from_xyz(ux, cy - 0.02, uz)
                    .with_rotation(Quat::from_rotation_y(ang * 2.1))
                    .with_scale(Vec3::splat(1.12 + (i % 3) as f32 * 0.16)),
            ));
        }

        // Warm signal beacon fire glow & fortress pass sky-bounce fill illumination
        for &(lx, ly, lz, inten) in &[
            (cx + 18.5, cy + 10.9, cz - 1.8, 42_000.0),
            (cx + 15.5, cy + 5.2, cz + 2.5, 34_000.0),
            (cx, cy + 6.2, cz - 8.5, 36_000.0),
            (cx - 14.5, cy + 3.6, cz + 8.0, 24_000.0),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                PointLight {
                    color: Color::srgb(1.0, 0.78, 0.48),
                    intensity: inten,
                    range: 34.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(lx, ly, lz),
            ));
        }

        // =====================================================================
        // M83 Stormveil-Grade Multi-Storey Citadel Raid (`镇岳天堡 · 飞檐破关`):
        //   - 6 Destructible Timber War-Balconies (`1F` & `2F` Great Wall galleries)
        //   - 4 Rooftop Qinggong Shortcut & One-Way Barred-Gate Loop Rings
        //   - 3 Tiered Set-Synergy Imperial War-Vault Chests (`Rare / Epic / Mythic`)
        //   - Secret West Bastion Underground Tomb Portal (`燕云地宫 · 铁浮屠玄陵`)
        //   - Towering `镇岳铁浮屠 · 幽冥战尊` Dreadlord Guarding the Inner Sanctum!
        // =====================================================================
        let ring_m = meshes.add(build_ring_mesh(0.74, 1.0, 28));
        let beam_m = meshes.add(Cylinder::new(0.24, 1.0));
        let shortcut_mat = materials.add(StandardMaterial {
            base_color: Color::srgba(0.26, 0.94, 0.78, 0.85),
            emissive: LinearRgba::new(0.45, 2.8, 2.2, 1.0),
            unlit: true,
            cull_mode: None,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
        let boss_ring_mat = materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.36, 0.14, 0.86),
            emissive: LinearRgba::new(3.6, 1.1, 0.25, 1.0),
            unlit: true,
            cull_mode: None,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });

        // 1. Six Destructible Song Timber War-Balconies (`m83_timber_war_balcony.glb`)
        for (idx, b) in sim.citadel_raid.balconies.iter().enumerate() {
            let base_pos = Vec3::new(
                b.x_mm as f32 * 0.001,
                b.y_mm as f32 * 0.001,
                b.z_mm as f32 * 0.001,
            );
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                M83CitadelBalconyVis { idx, base_pos },
                WorldAssetRoot(tex.glb_m83_timber_war_balcony.clone()),
                Transform::from_translation(base_pos),
            ));
        }

        // 2. Four Interconnected Stormveil Qinggong Shortcut & Barred-Gate Loop Markers
        for (idx, sc) in sim.citadel_raid.shortcuts.iter().enumerate() {
            let base_pos = Vec3::new(
                sc.x_mm as f32 * 0.001,
                sc.y_mm as f32 * 0.001 + 0.14,
                sc.z_mm as f32 * 0.001,
            );
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                M83CitadelShortcutVis { idx, base_pos },
                NotShadowCaster,
                Mesh3d(ring_m.clone()),
                MeshMaterial3d(shortcut_mat.clone()),
                Transform::from_translation(base_pos).with_scale(Vec3::splat(1.25)),
            ));
        }

        // 3. Three Lootable Tiered Set-Synergy Imperial War-Vault Chests (`m83_imperial_set_vault_chest.glb`)
        for (idx, ch) in sim.citadel_raid.chests.iter().enumerate() {
            let pos = Vec3::new(
                ch.x_mm as f32 * 0.001,
                ch.y_mm as f32 * 0.001,
                ch.z_mm as f32 * 0.001,
            );
            let rgb = ch.rarity.color_rgb();
            let beam_h = match idx {
                0 => 4.2,
                1 => 5.2,
                _ => 6.4,
            };
            let beam_mat = materials.add(StandardMaterial {
                base_color: Color::srgba(rgb[0], rgb[1], rgb[2], 0.42),
                emissive: LinearRgba::new(rgb[0] * 3.2, rgb[1] * 3.2, rgb[2] * 3.2, 1.0),
                alpha_mode: AlphaMode::Add,
                unlit: true,
                cull_mode: None,
                ..default()
            });
            commands
                .spawn((
                    OverworldGroundSlab,
                    RegionEntityScope(reg),
                    WorldAssetRoot(tex.glb_m83_imperial_set_vault_chest.clone()),
                    Transform::from_translation(pos),
                ))
                .with_children(|p| {
                    p.spawn((
                        M83CitadelChestBeacon {
                            idx,
                            base_height: beam_h,
                        },
                        NotShadowCaster,
                        Mesh3d(beam_m.clone()),
                        MeshMaterial3d(beam_mat),
                        Transform::from_xyz(0.0, beam_h * 0.5 + 0.5, 0.0)
                            .with_scale(Vec3::new(1.0, beam_h, 1.0)),
                    ));
                    p.spawn((
                        PointLight {
                            color: Color::srgb(rgb[0], rgb[1], rgb[2]),
                            intensity: 16_000.0,
                            range: 12.0,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(0.0, 1.65, 0.0),
                    ));
                });
        }

        // 4. Secret West Bastion Underground Tomb Portal (`燕云地宫 · 铁浮屠玄陵`, `glb_tomb_portal_arch`)
        commands
            .spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                WorldAssetRoot(tex.glb_tomb_portal_arch.clone()),
                Transform::from_xyz(cx - 12.5, cy, cz - 8.2)
                    .with_rotation(Quat::from_rotation_y(0.18))
                    .with_scale(Vec3::splat(1.12)),
            ))
            .with_children(|p| {
                p.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.44, 0.18),
                        intensity: 26_000.0,
                        range: 18.0,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 2.35, 1.1),
                ));
            });

        // 5. Towering `镇岳铁浮屠 · 幽冥战尊` Armored Citadel-Crypt Boss (`m83_iron_pagoda_boss_statue.glb`)
        let boss_pos = Vec3::new(
            sim.citadel_raid.iron_pagoda_boss.x_mm as f32 * 0.001,
            sim.citadel_raid.iron_pagoda_boss.y_mm as f32 * 0.001,
            sim.citadel_raid.iron_pagoda_boss.z_mm as f32 * 0.001,
        );
        commands
            .spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                M83IronPagodaBossVis { base_pos: boss_pos },
                WorldAssetRoot(tex.glb_m83_iron_pagoda_boss_statue.clone()),
                Transform::from_translation(boss_pos),
            ))
            .with_children(|p| {
                p.spawn((
                    NotShadowCaster,
                    Mesh3d(ring_m.clone()),
                    MeshMaterial3d(boss_ring_mat),
                    Transform::from_xyz(0.0, 0.16, 0.0).with_scale(Vec3::splat(2.15)),
                ));
                p.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.42, 0.16),
                        intensity: 24_000.0,
                        range: 18.0,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 2.6, 0.8),
                ));
            });
    }

    // =========================================================================
    // Live HM08 Skinned Citizens for All 3 Wave-2 Regions (`18` Named Citizens!)
    // Reuses `Wave1RegionalCitizenVis` so `sync_wave1_regional_citizens` runs full
    // skeletal `Hm08AnimLibrary` Idle/Walk clips across Wave 1 + Wave 2 automatically!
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

/// M83 Per-frame Stormveil Multi-Storey Citadel Raid Synchronizer:
/// Animates destructible timber war-balcony collapses, pulsing Qinggong shortcut rings,
/// tiered Imperial War-Vault rarity beacons, and the 3-phase `镇岳铁浮屠` Boss!
#[allow(clippy::type_complexity)]
pub fn sync_m83_citadel_raid(
    sim_res: Res<SimRes>,
    mut balcony_q: Query<
        (&M83CitadelBalconyVis, &mut Transform),
        (
            Without<M83CitadelShortcutVis>,
            Without<M83CitadelChestBeacon>,
            Without<M83IronPagodaBossVis>,
        ),
    >,
    mut shortcut_q: Query<
        (&M83CitadelShortcutVis, &mut Transform),
        (
            Without<M83CitadelBalconyVis>,
            Without<M83CitadelChestBeacon>,
            Without<M83IronPagodaBossVis>,
        ),
    >,
    mut beacon_q: Query<
        (&M83CitadelChestBeacon, &mut Transform),
        (
            Without<M83CitadelBalconyVis>,
            Without<M83CitadelShortcutVis>,
            Without<M83IronPagodaBossVis>,
        ),
    >,
    mut boss_q: Query<
        (&M83IronPagodaBossVis, &mut Transform),
        (
            Without<M83CitadelBalconyVis>,
            Without<M83CitadelShortcutVis>,
            Without<M83CitadelChestBeacon>,
        ),
    >,
) {
    let raid = &sim_res.0.citadel_raid;
    let t = sim_res.0.tick as f32 / 60.0;

    for (bv, mut tf) in &mut balcony_q {
        if let Some(b) = raid.balconies.get(bv.idx) {
            let (dy, pitch, sc) = eval_m83_balcony_collapse(b.collapsed, b.collapse_ticks);
            tf.translation = Vec3::new(bv.base_pos.x, bv.base_pos.y + dy, bv.base_pos.z);
            tf.rotation = Quat::from_rotation_x(pitch);
            tf.scale = sc;
        }
    }

    for (sv, mut tf) in &mut shortcut_q {
        let unlocked = raid.shortcuts.get(sv.idx).is_some_and(|s| s.unlocked);
        let pulse = 1.0 + (t * 3.2 + sv.idx as f32).sin() * 0.10;
        let sc = if unlocked { 1.48 * pulse } else { 1.05 * pulse };
        tf.translation = Vec3::new(
            sv.base_pos.x,
            sv.base_pos.y + (t * 2.4 + sv.idx as f32).sin() * 0.04,
            sv.base_pos.z,
        );
        tf.rotation = Quat::from_rotation_y(t * 0.9 + sv.idx as f32);
        tf.scale = Vec3::splat(sc);
    }

    for (cb, mut tf) in &mut beacon_q {
        let opened = raid.chests.get(cb.idx).is_some_and(|c| c.opened);
        if opened {
            tf.scale = Vec3::ZERO;
        } else {
            let pulse = 0.88 + 0.16 * (t * 3.8 + cb.idx as f32 * 1.4).sin().abs();
            tf.scale = Vec3::new(pulse, cb.base_height, pulse);
        }
    }

    let b = &raid.iron_pagoda_boss;
    for (bv, mut tf) in &mut boss_q {
        if b.defeated {
            tf.translation = Vec3::new(bv.base_pos.x, bv.base_pos.y - 0.55, bv.base_pos.z);
            tf.rotation = Quat::from_rotation_x(0.72);
            tf.scale = Vec3::splat(0.92);
        } else {
            let phase_sc = match b.phase {
                1 => 1.00,
                2 => 1.10,
                _ => 1.18,
            };
            let bob = if b.awakened {
                (t * 3.0).sin().abs() * 0.10
            } else {
                0.0
            };
            let yaw = if b.awakened {
                (t * 0.55).sin() * 0.24
            } else {
                0.0
            };
            tf.translation = Vec3::new(bv.base_pos.x, bv.base_pos.y + bob, bv.base_pos.z);
            tf.rotation = Quat::from_rotation_y(yaw);
            tf.scale = Vec3::splat(phase_sc);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m83_balcony_collapse_kinematics_stay_bounded_and_monotonic() {
        let (dy0, p0, s0) = eval_m83_balcony_collapse(false, 0);
        assert_eq!(dy0, 0.0);
        assert_eq!(p0, 0.0);
        assert_eq!(s0, Vec3::ONE);

        let (dy_mid, p_mid, s_mid) = eval_m83_balcony_collapse(true, 10);
        let (dy_end, p_end, s_end) = eval_m83_balcony_collapse(true, 60);
        assert!(dy_mid < 0.0 && dy_end < dy_mid && dy_end >= -1.0);
        assert!(p_mid > 0.0 && p_end >= p_mid && p_end <= 0.5);
        assert!(s_end.y < s_mid.y && s_end.y >= 0.40);
    }
}
