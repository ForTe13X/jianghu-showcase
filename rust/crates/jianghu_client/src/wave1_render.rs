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
use jianghu_world::{TreeKind, WorldRegionId, linan as lake};
pub(crate) mod west_lake;
use west_lake::m;

use crate::{
    SimRes,
    actors::{
        ALL_CARRIED_PROP_KINDS, CarriedPropPalette, Hm08AnimLibrary,
        compute_carried_prop_transform, spawn_carried_prop_geometry,
    },
    chargen_v2::PreservedActorPropChild,
    foliage_arch::{
        build_bamboo_spray_card, build_botanical_tree_meshes, build_understory_tuft_mesh,
        tiled_box_mesh, with_tangents,
    },
    textures::{ProceduralTextures, SongWaterExt, SongWaterMaterial, SongWaterParams},
    world_render::{HarborJunkVis, OverworldGroundSlab, RegionEntityScope},
};

#[derive(Component)]
pub(crate) struct LakeResident(pub u8, pub Option<Handle<WorldAsset>>, Option<Entity>);

impl LakeResident {
    // Costume and movement are keyed to identity. Zhang's rig is
    // shared with a second resident who keeps his own cap and gait.
    pub(crate) const BOATMAN: u8 = 27;

    pub(crate) fn new(id: u8, hat: Option<Handle<WorldAsset>>) -> Self {
        Self(id, hat, None)
    }
}

// Role assignment is keyed to simulation identity, independent of spawn
// order. Gu wears a work coat and a woven sun hat instead of a uniform.
pub(crate) fn lake_role(id: u8) -> Option<usize> {
    match id {
        24 | 28 => Some(1),                    // poet and bell keeper
        25 | 26 => Some(0),                    // Song and Qian
        LakeResident::BOATMAN | 29 => Some(2), // boatman and silk merchant
        _ => None,
    }
}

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

/// Marker on outer-city `Wave1RegionalCitizenVis` roots once all 9 sculpted `CarriedPropKind`
/// assemblies have been lazily attached inside a `-FRAC_PI_2` `PreservedActorPropChild` pivot (`W4`).
#[derive(Component)]
pub struct RegionalCarriedPropsBound;

/// Coordinate-frame pivot (`-FRAC_PI_2` around Y) mapping `+X`-forward `NpcRoot` carried-prop
/// sockets onto `+Z`-forward `Wave1RegionalCitizenVis` space across all 18 outer macro-cities.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionalCarriedPropPivot;

/// One sculpted carried 3D prop attached to an outer-city `RegionalCitizenLive` (`R15–R31`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionalCarriedPropVisual {
    pub citizen_idx: usize,
    pub kind: jianghu_sim::CarriedPropKind,
}

/// Wave-8 (`PARITY-4`): Sculpted Song oiled-paper rain umbrella attached to an outer-city
/// `RegionalCitizenLive` (`R15–R31`, never `LinanWestLake`), toggled strictly via
/// `SimWorld::outer_citizen_should_hold_umbrella(citizen_idx)`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionalRainUmbrellaVisual {
    pub citizen_idx: usize,
}

/// Wave-8 (`PARITY-4`): Unified rain-umbrella predicate for outer-city citizens (`R15–R31`),
/// delegating directly to `SimWorld::outer_citizen_should_hold_umbrella(citizen_idx)` while
/// keeping `LinanWestLake` exact swept-clearance untouched and avoiding cargo-prop overlap.
#[inline]
#[must_use]
pub fn outer_citizen_umbrella_visible(sim: &SimWorld, citizen_idx: usize) -> bool {
    let Some(rc) = sim.life_sim.regional_citizens.get(citizen_idx) else {
        return false;
    };
    rc.region != WorldRegionId::LinanWestLake
        && rc.carried_prop == jianghu_sim::CarriedPropKind::None
        && sim.outer_citizen_should_hold_umbrella(citizen_idx)
}

/// Spawns all 9 sculpted Northern Song `CarriedPropKind` visual assemblies plus a rain-umbrella
/// visual onto an outer-city `Wave1RegionalCitizenVis` root inside a `PreservedActorPropChild`
/// pivot rotated `-FRAC_PI_2` so every prop aligns identically with the `+Z` forward citizen rig!
pub fn spawn_regional_carried_props(
    commands: &mut Commands,
    root_e: Entity,
    citizen_idx: usize,
    pal: &CarriedPropPalette,
) {
    commands.entity(root_e).with_children(|root| {
        root.spawn((
            RegionalCarriedPropPivot,
            PreservedActorPropChild,
            Transform::from_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)),
            Visibility::Inherited,
        ))
        .with_children(|pivot| {
            for kind in ALL_CARRIED_PROP_KINDS {
                let mut prop_root = pivot.spawn((
                    RegionalCarriedPropVisual { citizen_idx, kind },
                    PreservedActorPropChild,
                    compute_carried_prop_transform(kind, 0, false),
                    Visibility::Hidden,
                ));
                spawn_carried_prop_geometry(&mut prop_root, kind, pal, None);
            }
            // Sculpted Song oiled-paper rain umbrella (`油纸伞`) held aloft by right hand (`+Z`)
            pivot
                .spawn((
                    RegionalRainUmbrellaVisual { citizen_idx },
                    PreservedActorPropChild,
                    Transform::from_xyz(0.22, 1.18, 0.25),
                    Visibility::Hidden,
                ))
                .with_children(|umb| {
                    // Slender bamboo handle shaft
                    umb.spawn((
                        Mesh3d(pal.cyl.clone()),
                        MeshMaterial3d(pal.dark_wood_mat.clone()),
                        Transform::from_xyz(0.0, 0.34, 0.0)
                            .with_scale(Vec3::new(0.022, 0.96, 0.022)),
                    ));
                    // Flared oiled-paper parasol canopy (`NotShadowCaster` prevents dark blob)
                    umb.spawn((
                        Mesh3d(pal.sphere.clone()),
                        MeshMaterial3d(pal.bamboo_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.80, 0.0).with_scale(Vec3::new(0.92, 0.22, 0.92)),
                    ));
                    // Lacquered top finial cap
                    umb.spawn((
                        Mesh3d(pal.cyl.clone()),
                        MeshMaterial3d(pal.lacquer_mat.clone()),
                        Transform::from_xyz(0.0, 0.91, 0.0)
                            .with_scale(Vec3::new(0.065, 0.045, 0.065)),
                    ));
                });
        });
    });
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

const CHENGDU_BAMBOO_GROVES: &[(f32, f32)] = &[
    (26.5f32, 4.5f32),
    (29.0, 11.0),
    (25.0, -4.5),
    (-26.5, 2.5),
    (-29.0, 12.0),
    (-24.5, -7.5),
];

const CHENGDU_TREES: &[(f32, f32, u8, f32, f32)] = &[
    (-28.0f32, 21.0f32, 0u8, 1.46f32, 0.3f32),
    (29.5, 20.5, 0, 1.46, 1.5),
    (-15.0, -18.0, 1, 1.08, 0.8),
    (15.0, -18.0, 1, 1.08, 2.2),
    (-27.0, -19.0, 2, 1.54, 1.1),
    (27.0, -19.0, 2, 1.56, 2.4),
    (-38.0, -14.0, 3, 1.48, 0.6),
    (38.0, -14.0, 3, 1.48, 1.9),
    (-38.0, 4.0, 0, 1.50, 2.7),
    (38.0, 4.0, 0, 1.50, 0.9),
    (-18.0, -29.0, 2, 1.60, 1.4),
    (0.0, -30.0, 3, 1.55, 0.4),
    (18.0, -29.0, 2, 1.60, 2.1),
    (-32.0, -28.0, 2, 1.62, 0.7),
    (32.0, -28.0, 2, 1.62, 1.8),
];

const DUNHUANG_POPLARS: &[(f32, f32, f32, f32)] = &[
    (12.5f32, -6.8f32, 1.42f32, 0.5f32),
    (31.8, -5.0, 1.54, 1.4),
    (33.5, 11.8, 1.46, 2.3),
    (22.0, 15.6, 1.38, 0.9),
    (-25.5, 13.5, 1.44, 1.8),
];

/// Authoritative world-space `(x_m, z_m)` coordinates of all Wave-1 broadleaf trees & bamboo culms (`R14–R16`).
#[cfg(test)]
pub(crate) fn macro_city_flora_world_coords(region: WorldRegionId) -> Option<Vec<(f32, f32)>> {
    match region {
        WorldRegionId::LinanWestLake => {
            use lake::grove::{BANK, Growth};
            let coords = BANK
                .iter()
                .filter(|t| !matches!(t.growth, Growth::WeepingWillow | Growth::Bamboo))
                .map(|t| (m(t.centre.0), m(t.centre.1)))
                .collect();
            Some(coords)
        }
        WorldRegionId::ChengduBrocade => {
            let (cx, cz) = (-3_200.0f32, 1_650.0f32);
            let mut coords =
                Vec::with_capacity(CHENGDU_TREES.len() + CHENGDU_BAMBOO_GROVES.len() * 7);
            for &(tx, tz, _, _, _) in CHENGDU_TREES {
                coords.push((cx + tx, cz + tz));
            }
            for &(glx, glz) in CHENGDU_BAMBOO_GROVES {
                let gx = cx + glx;
                let gz = cz + glz;
                for k in 0..7usize {
                    let ang = k as f32 * 0.90 + (gx * 0.13);
                    let rad = 0.65 + (k % 3) as f32 * 0.62;
                    coords.push((gx + ang.cos() * rad, gz + ang.sin() * rad));
                }
            }
            Some(coords)
        }
        WorldRegionId::DunhuangMogao => {
            let (cx, cz) = (-4_800.0f32, -2_100.0f32);
            let coords = DUNHUANG_POPLARS
                .iter()
                .map(|&(tx, tz, _, _)| (cx + tx, cz + tz))
                .collect();
            Some(coords)
        }
        _ => None,
    }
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
        base_color: Color::srgb(0.63, 0.65, 0.66),
        base_color_texture: Some(tex.slate_yard.diffuse.clone()),
        normal_map_texture: Some(tex.slate_yard.normal.clone()),
        occlusion_texture: Some(tex.slate_yard.arm.clone()),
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
    let tree_well_curb_mat =
        tex.cinema_cliff_granite
            .to_material(materials, Color::srgb(0.62, 0.63, 0.61), 0.84, 0.0);
    let tree_well_soil_mat =
        tex.garden_mulch
            .to_material(materials, Color::srgb(0.24, 0.19, 0.14), 0.94, 0.0);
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
        let (cx, cy, cz) = (m(lake::X), m(lake::SHORE_Y), m(lake::Z));
        west_lake::spawn(
            commands,
            meshes,
            materials,
            west_lake::Finishes {
                grass: &grass_mat,
                paving: &flagstone_mat,
                limestone: &curb_stone_mat,
                stone: &mossy_stone_mat,
                timber: &timber_pier_mat,
                paper: &tex.lantern_paper,
                cloth: &tex.linen_fabric,
                silt: &silt_bed_mat,
            },
        );

        let basin = lake::WATER;
        let westlake_water_mat = water_materials.add(SongWaterMaterial {
            base: StandardMaterial {
                // One scene copy for shallow refraction and local reflections.
                specular_transmission: 0.18,
                thickness: 0.115,
                ior: 1.333,
                base_color: Color::srgba(0.04, 0.27, 0.25, 0.88),
                perceptual_roughness: 0.11,
                reflectance: 0.48,
                alpha_mode: AlphaMode::Blend,
                ..default()
            },
            extension: SongWaterExt {
                water: SongWaterParams {
                    deep_color: Vec4::new(0.007, 0.035, 0.049, 1.36),
                    shallow_color: Vec4::new(0.024, 0.092, 0.086, 0.32),
                    flow_params: Vec4::new(0.19, 0.065, 0.045, 0.167),
                    bounds_z: Vec4::new(m(basin.north), m(basin.south), 0.05, 0.0),
                    speed_mps: Vec4::W,
                    ..default()
                },
                water_normal_map: tex.water_normal.clone(),
            },
        });
        water_handles.push(westlake_water_mat.clone());
        let lake_surf = meshes.add(build_tiled_water_plane(
            m(basin.right - basin.left) + 0.12,
            m(basin.south - basin.north) + 0.12,
            2.8,
        ));
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            Mesh3d(lake_surf),
            MeshMaterial3d(westlake_water_mat),
            Transform::from_xyz(
                m(basin.left + basin.right) * 0.5,
                m(lake::WATER_Y),
                m(basin.north + basin.south) * 0.5,
            ),
            NotShadowCaster,
        ));

        west_lake::fittings(commands, tex);

        // 5. Three Real-Scale `三潭印月` Stone Lake Lanterns (~2.55 m above West Lake surface!)
        for &(lx, lz, lyaw) in &[
            (
                m(lake::WEST_STONE_LANTERNS[0].0),
                m(lake::WEST_STONE_LANTERNS[0].1),
                0.25f32,
            ),
            (
                m(lake::EAST_STONE_LANTERN.0),
                m(lake::EAST_STONE_LANTERN.1),
                -0.35,
            ),
            (
                m(lake::WEST_STONE_LANTERNS[1].0),
                m(lake::WEST_STONE_LANTERNS[1].1),
                0.10,
            ),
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
        for (bi, ((x, z), byaw)) in lake::HOUSEBOATS.into_iter().zip([0.62, -0.58]).enumerate() {
            let (bx, bz) = (m(x), m(z));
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

        // The same planting list supplies bank collision and both kinds of tree.
        use lake::grove::{BANK, Growth};
        for tree in BANK {
            let (bm, lm, lmat) = match tree.growth {
                Growth::WeepingWillow | Growth::Bamboo => continue,
                Growth::Peach => (
                    peach_bark_h.clone(),
                    peach_leaf_h.clone(),
                    peach_leaf_mat.clone(),
                ),
                Growth::Pine => (
                    pine_bark_h.clone(),
                    pine_leaf_h.clone(),
                    pine_leaf_mat.clone(),
                ),
                Growth::Maple => (
                    maple_bark_h.clone(),
                    maple_leaf_h.clone(),
                    maple_leaf_mat.clone(),
                ),
                Growth::Willow => (
                    willow_bark_h.clone(),
                    willow_leaf_h.clone(),
                    willow_leaf_mat.clone(),
                ),
            };
            let tx = m(tree.centre.0);
            let tz = m(tree.centre.1);
            if crate::botaniq_flora::flora_blocked_by_macro_interior(
                reg,
                tx,
                tz,
                crate::botaniq_flora::MACRO_INTERIOR_FLORA_MARGIN_M,
            ) {
                continue;
            }
            let tf = Transform::from_xyz(tx, cy, tz)
                .with_rotation(Quat::from_rotation_y(m(tree.yaw_mrad)))
                .with_scale(Vec3::splat(m(tree.scale_permille)));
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
            let side = if ti < 18 { -45.0f32 } else { 26.0f32 };
            let ox = ((ti % 18) as f32 - 8.5) * 5.8 + (ti as f32 * 1.7).sin() * 1.4;
            let oz = side + (ti as f32 * 2.3).cos() * 3.5;
            if crate::botaniq_flora::flora_blocked_by_macro_interior(
                reg,
                cx + ox,
                cz + oz,
                crate::botaniq_flora::MACRO_INTERIOR_TUFT_MARGIN_M,
            ) {
                continue;
            }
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
                    ..default()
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
        //    Wave-13 (`M121`): Automatically seat plaza-interior groves & trees in flush-joint
        //    dressed-granite tree-well planters (`0.38 m` curb + dark loam soil, `NotShadowCaster`)!
        for &(glx, glz) in CHENGDU_BAMBOO_GROVES {
            let gx = cx + glx;
            let gz = cz + glz;
            let on_plaza = crate::botaniq_flora::is_on_outer_macro_plaza(reg, gx, gz);
            let mut spawned_any_culm = false;
            let root_lift = if on_plaza {
                crate::botaniq_flora::TREE_WELL_ROOT_LIFT_M
            } else {
                0.0
            };
            for k in 0..7usize {
                let ang = k as f32 * 0.90 + (gx * 0.13);
                let raw_rad = 0.65 + (k % 3) as f32 * 0.62;
                let rad = if on_plaza { raw_rad.min(1.18) } else { raw_rad };
                let bx = gx + ang.cos() * rad;
                let bz = gz + ang.sin() * rad;
                if crate::botaniq_flora::flora_blocked_by_macro_interior(
                    reg,
                    bx,
                    bz,
                    crate::botaniq_flora::MACRO_INTERIOR_FLORA_MARGIN_M,
                ) {
                    continue;
                }
                spawned_any_culm = true;
                let h_sc = 0.88 + (k % 4) as f32 * 0.14;
                commands.spawn((
                    OverworldGroundSlab,
                    RegionEntityScope(reg),
                    Mesh3d(bamboo_culm_h.clone()),
                    MeshMaterial3d(bamboo_culm_mat.clone()),
                    Transform::from_xyz(bx, cy + root_lift + 3.8 * h_sc, bz)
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
                        Transform::from_xyz(bx, cy + root_lift + hy * h_sc, bz)
                            .with_rotation(Quat::from_rotation_y(ang * 1.7 + r_off + tier as f32))
                            .with_scale(Vec3::splat(lsc)),
                    ));
                }
            }
            if on_plaza && spawned_any_culm {
                crate::macro_streaming::macro_interior_render::spawn_standalone_granite_tree_well(
                    commands,
                    meshes,
                    tree_well_curb_mat.clone(),
                    curb_stone_mat.clone(),
                    tree_well_soil_mat.clone(),
                    Some(reg),
                    Vec3::new(gx, cy, gz),
                    1.62,
                    1.62,
                );
            }
        }
        // Dense mature 9-11m Sichuan basin trees framing Jiaozi Bureau, brocade looms & riverside (`芙蓉城`)
        for &(ltx, ltz, sp, sc, yaw) in CHENGDU_TREES {
            let tx = cx + ltx;
            let tz = cz + ltz;
            if crate::botaniq_flora::flora_blocked_by_macro_interior(
                reg,
                tx,
                tz,
                crate::botaniq_flora::MACRO_INTERIOR_FLORA_MARGIN_M,
            ) {
                continue;
            }
            let on_plaza = crate::botaniq_flora::is_on_outer_macro_plaza(reg, tx, tz);
            let tree_y = if on_plaza {
                crate::macro_streaming::macro_interior_render::spawn_standalone_granite_tree_well(
                    commands,
                    meshes,
                    tree_well_curb_mat.clone(),
                    curb_stone_mat.clone(),
                    tree_well_soil_mat.clone(),
                    Some(reg),
                    Vec3::new(tx, cy, tz),
                    1.12,
                    1.12,
                );
                cy + crate::botaniq_flora::TREE_WELL_ROOT_LIFT_M
            } else {
                cy
            };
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
            let tf = Transform::from_xyz(tx, tree_y, tz)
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
            if crate::botaniq_flora::flora_blocked_by_macro_interior(
                reg,
                cx + ox,
                cz + oz,
                crate::botaniq_flora::MACRO_INTERIOR_TUFT_MARGIN_M,
            ) {
                continue;
            }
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
                    ..default()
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
        for &(ltx, ltz, sc, yaw) in DUNHUANG_POPLARS {
            let tx = cx + ltx;
            let tz = cz + ltz;
            if crate::botaniq_flora::flora_blocked_by_macro_interior(
                reg,
                tx,
                tz,
                crate::botaniq_flora::MACRO_INTERIOR_FLORA_MARGIN_M,
            ) {
                continue;
            }
            let on_plaza = crate::botaniq_flora::is_on_outer_macro_plaza(reg, tx, tz);
            let tree_y = if on_plaza {
                crate::macro_streaming::macro_interior_render::spawn_standalone_granite_tree_well(
                    commands,
                    meshes,
                    tree_well_curb_mat.clone(),
                    curb_stone_mat.clone(),
                    tree_well_soil_mat.clone(),
                    Some(reg),
                    Vec3::new(tx, cy, tz),
                    1.12,
                    1.12,
                );
                cy + crate::botaniq_flora::TREE_WELL_ROOT_LIFT_M
            } else {
                cy
            };
            let tf = Transform::from_xyz(tx, tree_y, tz)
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
        let archetype = lake_role(rc.id).unwrap_or(idx % hm08_pool.len());
        let glb_h = hm08_pool[archetype].clone();
        let x = rc.x_mm as f32 * 0.001;
        let y = regional_height(rc.region, rc.y_mm);
        let z = rc.z_mm as f32 * 0.001;
        let yaw = (f32::from(rc.yaw_u16) / 65_536.0) * std::f32::consts::TAU;
        // M75 (`v39` Organic Stature Diversity): deterministic `0.955..=1.045` height scale (zero clone uniformity!)
        let stature = 0.955 + ((usize::from(rc.id) * 37 + archetype * 13) % 10) as f32 * 0.01;
        let mut root = commands.spawn((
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
                .with_rotation(regional_rotation(rc.region, yaw))
                .with_scale(Vec3::splat(stature)),
        ));
        if rc.region == WorldRegionId::LinanWestLake {
            root.insert((
                crate::actors::presence::Presence::default(),
                LakeResident::new(
                    rc.id,
                    (rc.id == LakeResident::BOATMAN).then(|| tex.glb_linan_douli.clone()),
                ),
            ));
        }
    }
}

pub(crate) fn regional_height(region: WorldRegionId, y: i32) -> f32 {
    regional_citizen_render_y(region, y, false)
}

/// Wave-8 (`PARITY-4`): Resolves an outer-city `RegionalCitizenLive`'s 3D vertical render height
/// from `rc.y_mm` and `rc.is_indoors` (flush on M102 indoor floors & Lin'an causeway/pier support).
#[inline]
#[must_use]
pub(crate) fn regional_citizen_render_y(region: WorldRegionId, y_mm: i32, is_indoors: bool) -> f32 {
    m(y_mm)
        + if region == WorldRegionId::LinanWestLake || is_indoors {
            0.0
        } else {
            0.02
        }
}

pub(crate) fn regional_rotation(_region: WorldRegionId, yaw: f32) -> Quat {
    // Both HM08 and `song_citizen_72j_base.glb` face +Z in mesh bind space, while simulation
    // yaw zero faces +X (`vel = (cos(yaw), 0, sin(yaw))`). Applying `FRAC_PI_2 - yaw` across
    // all 31 regions eliminates the 90-degree sideways crab-walk in outer cities (`MOT-03`).
    Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 - yaw)
}

/// Evaluates the world-space horizontal forward unit vector `(x, z)` of a regional citizen mesh
/// (`+Z` bind forward) for `region` and simulation heading `yaw_u16` (`MOT-03`).
#[allow(dead_code)]
#[must_use]
pub fn regional_citizen_mesh_forward_xz(region: WorldRegionId, yaw_u16: u16) -> Vec2 {
    let yaw = (f32::from(yaw_u16) / 65_536.0) * std::f32::consts::TAU;
    let fwd = regional_rotation(region, yaw) * Vec3::Z;
    Vec2::new(fwd.x, fwd.z).normalize_or_zero()
}

/// Regional HM08 / 72J actors share this projection across all 18 streamed outer macro-cities.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_wave1_regional_citizens(
    mut commands: Commands,
    sim: Res<SimRes>,
    dt_step: Res<crate::FrameSimDelta>,
    hm08_lib: Option<Res<Hm08AnimLibrary>>,
    (names, children_q): (Query<&Name>, Query<&Children>),
    mut prop_assets: (
        Option<ResMut<Assets<Mesh>>>,
        Option<ResMut<Assets<StandardMaterial>>>,
        Local<Option<CarriedPropPalette>>,
    ),
    mut anim_q: Query<(&mut AnimationPlayer, Option<&mut AnimationTransitions>)>,
    mut q: Query<(
        Entity,
        &mut Wave1RegionalCitizenVis,
        &mut Transform,
        Option<&mut LakeResident>,
        Has<RegionalCarriedPropsBound>,
    )>,
    mut prop_q: Query<
        (&RegionalCarriedPropVisual, &mut Transform, &mut Visibility),
        (
            Without<Wave1RegionalCitizenVis>,
            Without<RegionalRainUmbrellaVisual>,
        ),
    >,
    mut umbrella_q: Query<
        (&RegionalRainUmbrellaVisual, &mut Transform, &mut Visibility),
        (
            Without<Wave1RegionalCitizenVis>,
            Without<RegionalCarriedPropVisual>,
        ),
    >,
) {
    // No new simulation sample during readback or between real-time ticks.
    // A duplicate transform is not an instruction to blend back to idle.
    if dt_step.seconds <= 0.0 {
        return;
    }
    let citizens = &sim.0.life_sim.regional_citizens;
    let dt = dt_step.seconds.max(1.0 / 60.0);
    let (ref mut meshes_opt, ref mut materials_opt, ref mut pal_cache) = prop_assets;
    for (root_e, mut vis, mut tf, mut identity, has_carried_props) in &mut q {
        if let Some(stable) = identity.as_deref()
            && citizens.get(vis.citizen_idx).map(|c| c.id) != Some(stable.0)
        {
            let Some(idx) = citizens.iter().position(|c| c.id == stable.0) else {
                continue;
            };
            vis.citizen_idx = idx;
        }
        let Some(rc) = citizens.get(vis.citizen_idx) else {
            continue;
        };
        let x = rc.x_mm as f32 * 0.001;
        let z = rc.z_mm as f32 * 0.001;
        let disp_mps = (x - vis.last_x).hypot(z - vis.last_z) / dt;
        vis.last_x = x;
        vis.last_z = z;
        let yaw = (f32::from(rc.yaw_u16) / 65_536.0) * std::f32::consts::TAU;
        vis.base_y = regional_citizen_render_y(rc.region, rc.y_mm, rc.is_indoors);
        tf.translation = Vec3::new(x, vis.base_y, z);
        tf.rotation = regional_rotation(rc.region, yaw);

        // Wave-7 (`W4`): Lazily attach sculpted carried-prop assemblies across all 18 outer macro-cities
        // while keeping `LinanWestLake` (`LakeResident`) bit-exact & untouched!
        if identity.is_none()
            && rc.region != WorldRegionId::LinanWestLake
            && !has_carried_props
            && let (Some(meshes), Some(materials)) =
                (meshes_opt.as_deref_mut(), materials_opt.as_deref_mut())
        {
            let pal =
                pal_cache.get_or_insert_with(|| CarriedPropPalette::from_assets(meshes, materials));
            spawn_regional_carried_props(&mut commands, root_e, vis.citizen_idx, pal);
            commands.entity(root_e).insert(RegionalCarriedPropsBound);
        }

        // Bind & play real HM08 skeletal Idle(0) / Walk(1) clips once glTF scene descendants spawn!
        let Some(lib) = hm08_lib.as_ref() else {
            continue;
        };
        // The reducer sets dwell_ticks on departure, before reaching the
        // destination. Only physical travel should drive the gait. Exclude
        // discontinuous placements and sub-millimetre quantization noise.
        let walking = disp_mps > 0.05 && disp_mps < 6.0;
        let nat_walk_mps = match vis.archetype {
            0 => 1.10f32, // Lin Wan (162.5cm)
            1 => 1.17,    // Scholar Su (176cm)
            2 => 1.14,    // Merchant Zhang (171.5cm)
            _ => 1.22,    // Constable Zhan (183cm)
        };
        let cadence_detune = 0.94 + ((usize::from(rc.id) * 17) % 13) as f32 * 0.01;
        let clip_speed = if walking {
            (disp_mps / (nat_walk_mps * 1.06)).clamp(0.32, 1.54)
        } else {
            cadence_detune
        };
        // Residents can accelerate after setting out. Retiming the current
        // clip avoids both a repeated tree walk and a phase reset on every
        // frame of the approach. Losing the bound player triggers a rebind.
        if let Some(resident) = identity.as_deref()
            && vis.anim_bound
            && walking
            && vis.last_walking
        {
            let walk = lib.nodes[vis.archetype][1];
            if let Some(actor) = resident.2
                && let Ok((mut player, Some(transitions))) = anim_q.get_mut(actor)
                && transitions.get_main_animation() == Some(walk)
                && let Some(active) = player.animation_mut(walk)
            {
                active.set_speed(clip_speed);
                continue;
            }
            vis.anim_bound = false;
        }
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
                                .seek_to((rc.id as f32 * 0.37) % if walking { 1.10 } else { 1.8 });
                            commands.entity(desc).insert((
                                AnimationGraphHandle(graph_h.clone()),
                                tr,
                                crate::actors::Hm08Gait::for_actor(lib, vis.archetype),
                                crate::actors::footing::LakeFeet::actor(root_e),
                            ));
                            if let Some(hat) =
                                identity.as_deref().and_then(|stable| stable.1.as_ref())
                            {
                                for piece in children_q.iter_descendants(root_e) {
                                    let Ok(name) = names.get(piece) else { continue };
                                    if name.as_str().ends_with("_RuanjiaoFutou")
                                        || name.as_str().ends_with("_SongFacialHair")
                                    {
                                        commands.entity(piece).insert(Visibility::Hidden);
                                    } else if name.as_str() == "Head" {
                                        commands.spawn((
                                            ChildOf(piece),
                                            WorldAssetRoot(hat.clone()),
                                            // Baked in the merchant rig's bind head frame.
                                            Transform::IDENTITY,
                                            Visibility::Inherited,
                                        ));
                                    }
                                }
                            }
                        }
                        Some(mut tr) => {
                            // A fading node may still be playing when the
                            // resident reverses the transition.
                            if tr.get_main_animation() != Some(node)
                                || !player.is_playing_animation(node)
                            {
                                tr.play(&mut player, node, std::time::Duration::from_millis(340))
                                    .repeat()
                                    .set_speed(clip_speed);
                            }
                        }
                    }
                    if let Some(stable) = &mut identity {
                        stable.2 = Some(desc);
                    }
                    vis.anim_bound = true;
                    vis.last_walking = walking;
                    break;
                }
            }
        }
    }

    // Wave-7 (`W4`): Toggle & animate carried 3D props across all outer-city `RegionalCitizenLive`
    // residents visiting `MacroCivicAnnex`es (hiding props while resting/sleeping, bathing, or in latrine stalls).
    for (prop_vis, mut ptf, mut pvis) in &mut prop_q {
        let Some(rc) = citizens.get(prop_vis.citizen_idx) else {
            *pvis = Visibility::Hidden;
            continue;
        };
        let suppress = crate::actors::suppresses_carried_prop(rc.goal);
        let show = !suppress
            && rc.carried_prop != jianghu_sim::CarriedPropKind::None
            && rc.carried_prop == prop_vis.kind;
        *pvis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if show {
            let moving = rc.speed_mm_s > 60;
            *ptf = compute_carried_prop_transform(prop_vis.kind, rc.gait_phase_u16, moving);
        }
    }

    // Wave-8 (`PARITY-4`): Toggle & gently sway outer-city oiled-paper umbrellas strictly via
    // `SimWorld::outer_citizen_should_hold_umbrella(citizen_idx)` (`0` umbrellas indoors or in Lin'an!).
    for (umb, mut utf, mut uvis) in &mut umbrella_q {
        let show = outer_citizen_umbrella_visible(&sim.0, umb.citizen_idx);
        *uvis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if show && let Some(rc) = citizens.get(umb.citizen_idx) {
            let phase = (f32::from(rc.gait_phase_u16) / 65_536.0) * std::f32::consts::TAU;
            let bob = if rc.speed_mm_s > 60 {
                (phase * 2.0).cos().abs() * 0.018
            } else {
                0.0
            };
            let sway = if rc.speed_mm_s > 60 {
                phase.sin() * 0.05
            } else {
                0.0
            };
            *utf = Transform::from_xyz(0.22, 1.18 + bob, 0.25)
                .with_rotation(Quat::from_rotation_z(-sway));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::ContentRegistry;
    use jianghu_sim::SimWorld;

    #[test]
    fn mot03_outer_macro_cities_align_mesh_forward_with_velocity_across_all_31_regions() {
        // Every single region (including all 18 outer macro cities R14..R31) and every heading
        // around the 360-deg circle must satisfy `cos(mesh_fwd, vel_xz) >= 0.92` (zero crab-walk!).
        assert_eq!(WorldRegionId::ALL.len(), 31);
        for region in WorldRegionId::ALL {
            for step in 0..16u32 {
                let yaw_u16 = ((step * 4_096) & 0xFFFF) as u16;
                let yaw_rad = (f32::from(yaw_u16) / 65_536.0) * std::f32::consts::TAU;
                let vel_dir = Vec2::new(yaw_rad.cos(), yaw_rad.sin());
                let mesh_fwd = regional_citizen_mesh_forward_xz(region, yaw_u16);
                let align_cos = mesh_fwd.dot(vel_dir);
                assert!(
                    align_cos >= 0.92,
                    "MOT-03 crab-walk detected in {region:?} at yaw_u16={yaw_u16}: cos={align_cos:.4}"
                );
            }
        }

        // End-to-end ECS verification on outer macro citizens (e.g. WuchangYellowCrane & JingdezhenKiln)
        let mut world = World::new();
        let mut sim = SimWorld::new(42, 400, 64, &ContentRegistry::default());
        assert!(!sim.life_sim.regional_citizens.is_empty());
        sim.life_sim.regional_citizens[0].region = WorldRegionId::WuchangYellowCrane;
        sim.life_sim.regional_citizens[0].x_mm = -400_000;
        sim.life_sim.regional_citizens[0].z_mm = 1_750_000;
        // Heading due south (+Z, yaw_u16 = 16384 -> vel_dir = (0, +1))
        sim.life_sim.regional_citizens[0].yaw_u16 = 16_384;

        let e = world
            .spawn((
                Wave1RegionalCitizenVis {
                    citizen_idx: 0,
                    archetype: 0,
                    base_y: 8.42,
                    last_x: -400.0,
                    last_z: 1_749.5,
                    anim_bound: false,
                    last_walking: true,
                },
                Transform::from_xyz(-400.0, 8.42, 1_749.5),
            ))
            .id();
        world.insert_resource(SimRes(sim));
        world.insert_resource(crate::FrameSimDelta {
            seconds: 1.0 / 60.0,
            move_requested: false,
        });

        world
            .run_system_cached(sync_wave1_regional_citizens)
            .expect("sync_wave1_regional_citizens");

        let rot = world.entity(e).get::<Transform>().unwrap().rotation;
        let fwd = (rot * Vec3::Z).xz().normalize_or_zero();
        assert!(
            fwd.dot(Vec2::new(0.0, 1.0)) >= 0.99,
            "Wuchang citizen walking +Z must face +Z (got {fwd:?})"
        );
    }

    #[test]
    fn w7_outer_macro_citizens_carry_all_props_across_18_cities_with_zero_crab_walk() {
        use jianghu_sim::{CarriedPropKind as K, LiveActivityGoal as G};

        let mut world = World::new();
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());

        let mut sim = SimWorld::new(42, 400, 64, &ContentRegistry::default());
        assert!(sim.life_sim.regional_citizens.len() >= 3);

        // Citizen 0: Wuchang outer macro-city resident hauling `GrainFlourSack` south (+Z)
        sim.life_sim.regional_citizens[0].region = WorldRegionId::WuchangYellowCrane;
        sim.life_sim.regional_citizens[0].goal = G::HaulingLogistics;
        sim.life_sim.regional_citizens[0].carried_prop = K::GrainFlourSack;
        sim.life_sim.regional_citizens[0].speed_mm_s = 1_200;
        sim.life_sim.regional_citizens[0].yaw_u16 = 16_384; // due +Z

        // Citizen 1: Chengdu outer macro-city resident fetching water with `WaterBucketYoke`
        sim.life_sim.regional_citizens[1].region = WorldRegionId::ChengduBrocade;
        sim.life_sim.regional_citizens[1].goal = G::FetchingWater;
        sim.life_sim.regional_citizens[1].carried_prop = K::WaterBucketYoke;
        sim.life_sim.regional_citizens[1].speed_mm_s = 1_100;
        sim.life_sim.regional_citizens[1].yaw_u16 = 0; // due +X

        // Citizen 2: LinanWestLake resident (`LakeResident`) must stay 100% untouched!
        sim.life_sim.regional_citizens[2].region = WorldRegionId::LinanWestLake;
        sim.life_sim.regional_citizens[2].carried_prop = K::WaterBucketYoke;
        let lake_id = sim.life_sim.regional_citizens[2].id;

        let e_wuchang = world
            .spawn((
                Wave1RegionalCitizenVis {
                    citizen_idx: 0,
                    archetype: 2,
                    base_y: 8.42,
                    last_x: 0.0,
                    last_z: 0.0,
                    anim_bound: false,
                    last_walking: true,
                },
                Transform::IDENTITY,
                Visibility::Visible,
            ))
            .id();
        let e_chengdu = world
            .spawn((
                Wave1RegionalCitizenVis {
                    citizen_idx: 1,
                    archetype: 0,
                    base_y: 3.22,
                    last_x: 0.0,
                    last_z: 0.0,
                    anim_bound: false,
                    last_walking: true,
                },
                Transform::IDENTITY,
                Visibility::Visible,
            ))
            .id();
        let e_lake = world
            .spawn((
                Wave1RegionalCitizenVis {
                    citizen_idx: 2,
                    archetype: 1,
                    base_y: 1.50,
                    last_x: 0.0,
                    last_z: 0.0,
                    anim_bound: false,
                    last_walking: false,
                },
                LakeResident::new(lake_id, None),
                Transform::IDENTITY,
                Visibility::Visible,
            ))
            .id();

        world.insert_resource(SimRes(sim));
        world.insert_resource(crate::FrameSimDelta {
            seconds: 1.0 / 60.0,
            move_requested: false,
        });

        let mut sched = Schedule::default();
        sched.add_systems(sync_wave1_regional_citizens);
        // Pass 1 lazily attaches the 9 sculpted carried-prop assemblies; pass 2 toggles visibility & transforms!
        sched.run(&mut world);
        sched.run(&mut world);

        assert!(
            world
                .entity(e_wuchang)
                .contains::<RegionalCarriedPropsBound>()
        );
        assert!(
            world
                .entity(e_chengdu)
                .contains::<RegionalCarriedPropsBound>()
        );
        assert!(
            !world.entity(e_lake).contains::<RegionalCarriedPropsBound>(),
            "LinanWestLake LakeResident must remain bit-exact untouched"
        );

        let visible_props: Vec<(usize, K)> = world
            .query::<(&RegionalCarriedPropVisual, &Visibility)>()
            .iter(&world)
            .filter(|(_, vis)| **vis == Visibility::Visible)
            .map(|(p, _)| (p.citizen_idx, p.kind))
            .collect();
        assert_eq!(visible_props.len(), 2);
        assert!(visible_props.contains(&(0, K::GrainFlourSack)));
        assert!(visible_props.contains(&(1, K::WaterBucketYoke)));

        // Switching citizen 0 to `SleepingIndoors` and citizen 1 to `BathingWashing` hides their carried props!
        world.resource_mut::<SimRes>().0.life_sim.regional_citizens[0].goal = G::SleepingIndoors;
        sched.run(&mut world);
        let visible_after_sleep: Vec<(usize, K)> = world
            .query::<(&RegionalCarriedPropVisual, &Visibility)>()
            .iter(&world)
            .filter(|(_, vis)| **vis == Visibility::Visible)
            .map(|(p, _)| (p.citizen_idx, p.kind))
            .collect();
        assert_eq!(visible_after_sleep, vec![(1, K::WaterBucketYoke)]);

        world.resource_mut::<SimRes>().0.life_sim.regional_citizens[1].goal = G::BathingWashing;
        sched.run(&mut world);
        let visible_after_bath = world
            .query::<(&RegionalCarriedPropVisual, &Visibility)>()
            .iter(&world)
            .filter(|(_, vis)| **vis == Visibility::Visible)
            .count();
        assert_eq!(
            visible_after_bath, 0,
            "BathingWashing must suppress carried props so buckets never clip steam tubs"
        );

        // Confirm universal `+FRAC_PI_2 - yaw` alignment remains crab-walk free (`cos >= 0.99`)
        let wuchang_fwd = (world.entity(e_wuchang).get::<Transform>().unwrap().rotation * Vec3::Z)
            .xz()
            .normalize_or_zero();
        let chengdu_fwd = (world.entity(e_chengdu).get::<Transform>().unwrap().rotation * Vec3::Z)
            .xz()
            .normalize_or_zero();
        assert!(wuchang_fwd.dot(Vec2::new(0.0, 1.0)) >= 0.99);
        assert!(chengdu_fwd.dot(Vec2::new(1.0, 0.0)) >= 0.99);

        // Wave-8 (`PARITY-4`): Outer-city rain umbrella & indoor `y_mm` parity!
        {
            let sim_mut = &mut world.resource_mut::<SimRes>().0;
            sim_mut.weather.wetness_bps = 7_500;
            sim_mut.weather.precip_bps = 4_000;
            // Citizen 0 (Wuchang): empty-handed outdoors commuting -> umbrella opens!
            sim_mut.life_sim.regional_citizens[0].goal = G::Commuting;
            sim_mut.life_sim.regional_citizens[0].carried_prop = K::None;
            sim_mut.life_sim.regional_citizens[0].is_indoors = false;
            sim_mut.life_sim.regional_citizens[0].y_mm = 8_400;
            // Citizen 1 (Chengdu): indoors inside M102 hall -> umbrella MUST stay hidden & Y flush!
            sim_mut.life_sim.regional_citizens[1].goal = G::WorkingCraft;
            sim_mut.life_sim.regional_citizens[1].carried_prop = K::None;
            sim_mut.life_sim.regional_citizens[1].is_indoors = true;
            sim_mut.life_sim.regional_citizens[1].y_mm = 3_200;
        }
        sched.run(&mut world);

        let visible_umbrellas: Vec<usize> = world
            .query::<(&RegionalRainUmbrellaVisual, &Visibility)>()
            .iter(&world)
            .filter(|(_, vis)| **vis == Visibility::Visible)
            .map(|(u, _)| u.citizen_idx)
            .collect();
        assert_eq!(
            visible_umbrellas,
            vec![0],
            "Only outdoor empty-handed Wuchang citizen opens rain umbrella; indoor Chengdu citizen stays dry"
        );
        let chengdu_y = world
            .entity(e_chengdu)
            .get::<Transform>()
            .unwrap()
            .translation
            .y;
        assert!(
            (chengdu_y - 3.20).abs() < 1e-4,
            "Indoor outer-city citizen must render flush at exact rc.y_mm (3.20 m, got {chengdu_y:.4} m)"
        );

        // Wave-9 (`VAR-3`): Outer macro-city citizens inherit all 7 new carried props (e.g.
        // `PeddlerPoleRack` & `ScholarFoldingFan`) automatically with zero crab-walk & Lake untouched!
        {
            let sim_mut = &mut world.resource_mut::<SimRes>().0;
            sim_mut.weather.wetness_bps = 0;
            sim_mut.weather.precip_bps = 0;
            sim_mut.life_sim.regional_citizens[0].goal = G::PeddlingWares;
            sim_mut.life_sim.regional_citizens[0].carried_prop = K::PeddlerPoleRack;
            sim_mut.life_sim.regional_citizens[0].is_indoors = false;
            sim_mut.life_sim.regional_citizens[1].goal = G::PlayingGoChess;
            sim_mut.life_sim.regional_citizens[1].carried_prop = K::ScholarFoldingFan;
            sim_mut.life_sim.regional_citizens[1].is_indoors = false;
        }
        sched.run(&mut world);
        let visible_w9_props: Vec<(usize, K)> = world
            .query::<(&RegionalCarriedPropVisual, &Visibility)>()
            .iter(&world)
            .filter(|(_, vis)| **vis == Visibility::Visible)
            .map(|(p, _)| (p.citizen_idx, p.kind))
            .collect();
        assert_eq!(visible_w9_props.len(), 2);
        assert!(visible_w9_props.contains(&(0, K::PeddlerPoleRack)));
        assert!(visible_w9_props.contains(&(1, K::ScholarFoldingFan)));
        assert!(
            !world.entity(e_lake).contains::<RegionalCarriedPropsBound>(),
            "LinanWestLake LakeResident must stay untouched after Wave-9 prop expansion"
        );
    }
}
