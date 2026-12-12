//! Spawns the expanded 7-district Northern Song cutaway world backed by synced 1024×1024 Zstd
//! KTX2 PBR material triples, 12 headless Blender-baked GLB models, animated `song_water.wesl`
//! canal and lotus pond shaders, octagonal gazebos, 3-storey watchtower, crop terraces, undulating
//! terrain knolls, 5-species mixed forest, 360+ groundcover tufts, soaring egrets, and fireflies.

use crate::{
    foliage_arch::{
        build_bamboo_spray_card, build_botanical_tree_meshes, build_curved_oct_roof_mesh,
        build_egret_body_mesh, build_egret_wing_mesh, build_understory_tuft_mesh,
        spawn_ceremonial_medallions, spawn_curated_interior_dressing, spawn_curved_song_roof,
        spawn_distant_karst_mountains, spawn_outer_canal_splines, spawn_weathering_decals,
        tiled_box_mesh, with_tangents,
    },
    textures::{ProceduralTextures, SongWaterExt, SongWaterMaterial, SongWaterParams},
};
use bevy::{
    camera::Exposure,
    light::AtmosphereEnvironmentMapLight,
    pbr::{DistanceFog, ExtendedMaterial},
    post_process::bloom::Bloom,
    prelude::*,
};
use jianghu_world::{
    BuildingId, CropStyle, FloorStyle, GroundCoverKind, PropKind, SettlementScene, TreeKind,
    WorldRegionId,
};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CutawayRule {
    /// Building roof assembly: hidden whenever the player is inside `building_id`.
    Roof,
    /// Front cutaway wall/partition on `floor_level`: hidden while inside on floor `<= floor_level`,
    /// shown when outside or when standing on a higher storey above it.
    FrontWall { floor_level: u8 },
    /// Upper-storey floor slab, back walls, pillars, and upper staircases (`floor_level >= 1`):
    /// hidden while inside on a lower storey (`player_floor < floor_level`), shown outside or once reached.
    UpperStorey { floor_level: u8 },
}

#[derive(Component)]
pub struct CutawayGroup {
    pub building_id: BuildingId,
    pub rule: CutawayRule,
}

impl CutawayGroup {
    pub const fn roof(building_id: BuildingId) -> Self {
        Self {
            building_id,
            rule: CutawayRule::Roof,
        }
    }

    pub const fn front_wall(building_id: BuildingId, floor_level: u8) -> Self {
        Self {
            building_id,
            rule: CutawayRule::FrontWall { floor_level },
        }
    }

    pub const fn upper_storey(building_id: BuildingId, floor_level: u8) -> Self {
        Self {
            building_id,
            rule: CutawayRule::UpperStorey { floor_level },
        }
    }

    #[inline]
    pub fn is_hidden(&self, active_building: Option<BuildingId>, player_floor: u8) -> bool {
        if active_building != Some(self.building_id) {
            return false;
        }
        match self.rule {
            CutawayRule::Roof => true,
            CutawayRule::FrontWall { floor_level } => player_floor <= floor_level,
            CutawayRule::UpperStorey { floor_level } => player_floor < floor_level,
        }
    }
}

#[derive(Component)]
pub struct PropIntactRoot {
    pub prop_idx: usize,
}

#[derive(Component)]
pub struct PropRemnantRoot {
    pub prop_idx: usize,
}

#[derive(Component)]
pub struct LanternPointLight {
    pub prop_idx: usize,
    pub base_intensity: f32,
}

#[derive(Component)]
pub struct BannerFlutter {
    pub base_x: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct BoatBob {
    pub base_y: f32,
    pub base_rot: Quat,
    pub phase: f32,
}

#[derive(Component)]
pub struct SoaringEgret {
    pub center: Vec2,
    pub rx: f32,
    pub rz: f32,
    pub height: f32,
    pub speed: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct EgretWing {
    pub side: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct FireflyMote {
    pub base: Vec3,
    pub phase: f32,
}

#[derive(Component)]
pub struct BrazierFlame {
    pub base_y: f32,
    pub phase: f32,
    pub base_scale: Vec3,
}

#[derive(Component)]
pub struct ResourceNodeVis {
    pub idx: usize,
    pub base_y: f32,
}

#[derive(Component)]
pub struct ClueNodeVis {
    pub id: u8,
    pub floor_level: u8,
    pub building_id: Option<BuildingId>,
    pub base_y: f32,
}

/// M18 rising hearth/smithy chimney smoke wisp looping softly upward into the Song sky.
#[derive(Component)]
pub struct ChimneySmokeWisp {
    pub origin: Vec3,
    pub phase: f32,
    pub rise_m: f32,
    pub speed: f32,
}

/// M18 drifting autumn maple leaf / lotus blossom petal floating across gardens & wetlands.
#[derive(Component)]
pub struct DriftingPetal {
    pub center: Vec3,
    pub phase: f32,
    pub span: f32,
}

/// M18 expanding translucent canal wake ring trailing behind a cruising Northern Song barge.
#[derive(Component)]
pub struct BoatWakeRing {
    pub phase: f32,
}

/// M20 glowing breakable upper-storey carved lattice window (`飞身破窗`).
#[derive(Component)]
pub struct BreakableWindowVis {
    pub id: u8,
    pub building_id: BuildingId,
    pub floor_level: u8,
}

/// M20 animated alpine waterfall sheet & splash foam ring on Wudang mountain cliffs.
#[derive(Component)]
pub struct WaterfallFoam {
    pub base_y: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct SunLight;

#[derive(Component)]
pub struct DuskLampLight {
    pub base_intensity: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct CruisingBoatVis {
    pub idx: usize,
}

#[derive(Resource, Default)]
pub struct TimeOfDay {
    /// `0.0` = sunlit golden afternoon, `0.55` = amber sunset, `0.90..1.0` = lantern-lit Song dusk.
    pub phase: f32,
    pub target_phase: f32,
}

#[derive(Resource)]
pub struct AtmosphereHandles {
    pub window_mat: Handle<StandardMaterial>,
}

#[derive(Resource)]
pub struct WaterHandles(pub Vec<Handle<SongWaterMaterial>>);

#[inline]
fn m(mm: i32) -> f32 {
    mm as f32 * 0.001
}

#[inline]
fn yaw_to_quat(yaw_u16: u16) -> Quat {
    Quat::from_rotation_y(-(f32::from(yaw_u16) / 65_536.0) * TAU)
}

#[allow(clippy::too_many_lines)]
pub fn spawn_settlement(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    water_materials: &mut Assets<SongWaterMaterial>,
    tex: &ProceduralTextures,
    scene: &SettlementScene,
) {
    let cube_m = meshes.add(with_tangents(Cuboid::from_length(1.0).into()));
    let cyl_m = meshes.add(with_tangents(Cylinder::new(1.0, 1.0).into()));
    let sphere_m = meshes.add(with_tangents(Sphere::new(1.0).mesh().uv(24, 14)));
    let cone_m = meshes.add(with_tangents(Cone::new(1.0, 1.0).into()));

    // --- 1. Meadow countryside ground slabs split cleanly across the straight central Qinghe canal ---
    let canal_n = m(scene.canal_min_z);
    let canal_s = m(scene.canal_max_z);
    let world_half = 235.0f32;
    let north_depth = world_half + canal_n;
    let south_depth = world_half - canal_s;
    let ground_mat = tex
        .pasture
        .to_material(materials, Color::srgb(0.84, 0.88, 0.78), 0.94, 0.0);
    let north_mesh = tiled_plane(
        meshes,
        world_half * 2.0,
        north_depth,
        (world_half * 2.0 / 9.2).max(1.0),
        (north_depth / 9.2).max(1.0),
    );
    commands.spawn((
        Mesh3d(north_mesh),
        MeshMaterial3d(ground_mat.clone()),
        Transform::from_xyz(0.0, -0.02, -world_half + north_depth * 0.5),
    ));
    let south_mesh = tiled_plane(
        meshes,
        world_half * 2.0,
        south_depth,
        (world_half * 2.0 / 9.2).max(1.0),
        (south_depth / 9.2).max(1.0),
    );
    commands.spawn((
        Mesh3d(south_mesh),
        MeshMaterial3d(ground_mat.clone()),
        Transform::from_xyz(0.0, -0.02, canal_s + south_depth * 0.5),
    ));

    // --- 2. Custom WESL animated water (`song_water.wesl` + scanned `water-nor_gl.ktx2`) ---
    let canal_c = (canal_n + canal_s) * 0.5;
    let canal_w = canal_s - canal_n;
    let straight_half = 58.0f32;
    let canal_water_mat = water_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgb(0.06, 0.24, 0.26),
            perceptual_roughness: 0.08,
            reflectance: 0.88,
            ..default()
        },
        extension: SongWaterExt {
            water: SongWaterParams {
                deep_color: Vec4::new(0.018, 0.095, 0.125, 1.0),
                shallow_color: Vec4::new(0.055, 0.235, 0.235, 0.82),
                flow_params: Vec4::new(0.96, 0.24, 0.36, 0.16),
                bounds_z: Vec4::new(canal_n, canal_s, 0.78, 0.0),
            },
            water_normal_map: tex.water_normal.clone(),
        },
    });
    let canal_mesh = tiled_plane(meshes, straight_half * 2.0, canal_w + 0.6, 18.0, 2.0);
    commands.spawn((
        Mesh3d(canal_mesh),
        MeshMaterial3d(canal_water_mat.clone()),
        Transform::from_xyz(0.0, -0.22, canal_c),
    ));
    // Fill outer canal corridor ground past the stone lock-weirs so curved spline wings sit cleanly on top
    let outer_fill_w = world_half - straight_half;
    for dir_sign in [-1.0f32, 1.0] {
        commands.spawn((
            Mesh3d(tiled_plane(
                meshes,
                outer_fill_w + 1.0,
                canal_w + 0.8,
                (outer_fill_w / 9.2).max(1.0),
                1.5,
            )),
            MeshMaterial3d(ground_mat.clone()),
            Transform::from_xyz(
                dir_sign * (straight_half + outer_fill_w * 0.5),
                -0.02,
                canal_c,
            ),
        ));
    }

    // Recessed stone quay walls & coping ledges lining the grand central canal
    let bank_mat = tex
        .limestone
        .to_material(materials, Color::srgb(0.56, 0.54, 0.49), 0.88, 0.0);
    let coping_mat =
        tex.slate_yard
            .to_material(materials, Color::srgb(0.80, 0.78, 0.72), 0.78, 0.0);
    let bank_mesh = meshes.add(tiled_box_mesh(straight_half * 2.0, 0.56, 0.54, 2.2));
    let coping_mesh = meshes.add(tiled_box_mesh(straight_half * 2.0, 0.11, 0.68, 2.2));
    for bz in [canal_n - 0.06, canal_s + 0.06] {
        commands.spawn((
            Mesh3d(bank_mesh.clone()),
            MeshMaterial3d(bank_mat.clone()),
            Transform::from_xyz(0.0, -0.21, bz),
        ));
        commands.spawn((
            Mesh3d(coping_mesh.clone()),
            MeshMaterial3d(coping_mat.clone()),
            Transform::from_xyz(0.0, 0.06, bz),
        ));
    }
    // Traditional stone lock-weir sills bridging central straight quay to outer curving spline canal bends
    for dir_sign in [-1.0f32, 1.0] {
        commands.spawn((
            Mesh3d(cube_m.clone()),
            MeshMaterial3d(coping_mat.clone()),
            Transform::from_xyz(dir_sign * straight_half, -0.04, canal_c).with_scale(Vec3::new(
                0.75,
                0.38,
                canal_w + 1.1,
            )),
        ));
    }
    spawn_outer_canal_splines(
        commands,
        meshes,
        canal_water_mat.clone(),
        bank_mat.clone(),
        ground_mat,
        canal_c,
        canal_w,
    );
    spawn_distant_karst_mountains(commands, meshes, materials, tex);

    // Recessed Qixia Scholar Garden emerald lotus pond using `song_water.wesl`
    let p_w = m(scene.pond.max_x - scene.pond.min_x);
    let p_d = m(scene.pond.max_z - scene.pond.min_z);
    let p_cx = m(scene.pond.min_x + scene.pond.max_x) * 0.5;
    let p_cz = m(scene.pond.min_z + scene.pond.max_z) * 0.5;
    let pond_water_mat = water_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgb(0.11, 0.38, 0.34),
            perceptual_roughness: 0.12,
            ..default()
        },
        extension: SongWaterExt {
            water: SongWaterParams {
                deep_color: Vec4::new(0.03, 0.17, 0.15, 1.0),
                shallow_color: Vec4::new(0.10, 0.39, 0.31, 0.85),
                flow_params: Vec4::new(0.45, 0.35, 0.16, 0.22),
                bounds_z: Vec4::new(m(scene.pond.min_z), m(scene.pond.max_z), 0.72, 0.0),
            },
            water_normal_map: tex.water_normal.clone(),
        },
    });
    // Placed slightly above lawn plane with stone rim curbing all 4 sides for zero z-fighting.
    commands.spawn((
        Mesh3d(tiled_plane(meshes, p_w, p_d, 4.0, 3.0)),
        MeshMaterial3d(pond_water_mat.clone()),
        Transform::from_xyz(p_cx, 0.035, p_cz),
    ));
    for (ox, oz, sx, sz) in [
        (0.0, -p_d * 0.5, p_w + 0.7, 0.52),
        (0.0, p_d * 0.5, p_w + 0.7, 0.52),
        (-p_w * 0.5, 0.0, 0.52, p_d),
        (p_w * 0.5, 0.0, 0.52, p_d),
    ] {
        commands.spawn((
            Mesh3d(cube_m.clone()),
            MeshMaterial3d(coping_mat.clone()),
            Transform::from_xyz(p_cx + ox, 0.10, p_cz + oz).with_scale(Vec3::new(sx, 0.20, sz)),
        ));
    }
    commands.insert_resource(WaterHandles(vec![canal_water_mat, pond_water_mat]));

    // --- 3. Floor & Biome Paving Zones (tangent-mapped 1024×1024 KTX2 normal + ARM PBR triples) ---
    let mat_flagstone =
        tex.park_setts
            .to_material(materials, Color::srgb(0.54, 0.52, 0.48), 0.80, 0.0);
    let mat_courtyard =
        tex.flagstone
            .to_material(materials, Color::srgb(0.52, 0.50, 0.46), 0.84, 0.0);
    let mat_setts = tex
        .clay_setts
        .to_material(materials, Color::srgb(0.62, 0.57, 0.50), 0.82, 0.0);
    let mat_pine = materials.add(StandardMaterial {
        base_color: Color::srgb(0.64, 0.54, 0.42),
        base_color_texture: Some(tex.reading_oak.diffuse.clone()),
        normal_map_texture: Some(tex.reading_oak.normal.clone()),
        occlusion_texture: Some(tex.reading_oak.arm.clone()),
        metallic_roughness_texture: Some(tex.reading_oak.arm.clone()),
        perceptual_roughness: 0.44,
        reflectance: 0.48,
        ..default()
    });
    let mat_oak = tex
        .oak_plank
        .to_material(materials, Color::srgb(0.64, 0.58, 0.50), 0.48, 0.0);
    let mat_celadon = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.78, 0.74),
        base_color_texture: Some(tex.celadon_tile.clone()),
        perceptual_roughness: 0.40,
        reflectance: 0.50,
        ..default()
    });
    let mat_slate = tex
        .slate_yard
        .to_material(materials, Color::srgb(0.50, 0.53, 0.58), 0.76, 0.0);
    let mat_brick = tex
        .red_brick
        .to_material(materials, Color::srgb(0.58, 0.44, 0.38), 0.84, 0.0);
    let mat_bridge_stone =
        tex.flagstone
            .to_material(materials, Color::srgb(0.56, 0.54, 0.50), 0.76, 0.0);
    let mat_bridge_timber =
        tex.oak_timber
            .to_material(materials, Color::srgb(0.62, 0.52, 0.40), 0.74, 0.0);
    let mat_gravel = tex
        .gravel
        .to_material(materials, Color::srgb(0.66, 0.64, 0.58), 0.94, 0.0);
    let mat_apron =
        tex.yard_drain_stone
            .to_material(materials, Color::srgb(0.46, 0.45, 0.41), 0.74, 0.0);
    let mat_lawn = tex
        .lawn
        .to_material(materials, Color::srgb(0.62, 0.72, 0.54), 0.92, 0.0);
    let mat_woodland =
        tex.forest_litter
            .to_material(materials, Color::srgb(0.64, 0.61, 0.53), 0.95, 0.0);
    let mat_dirt = tex
        .dirt
        .to_material(materials, Color::srgb(0.66, 0.58, 0.48), 0.95, 0.0);
    let mat_farm = tex
        .dry_loam
        .to_material(materials, Color::srgb(0.56, 0.45, 0.35), 0.96, 0.0);

    for f in &scene.floors {
        let w = m(f.max_x - f.min_x);
        let d = m(f.max_z - f.min_z);
        let cx = m(f.min_x + f.max_x) * 0.5;
        let cz = m(f.min_z + f.max_z) * 0.5;
        let y = m(f.y_mm);
        let (mat, tile_m) = match f.style {
            FloorStyle::FlagstoneStreet => (mat_flagstone.clone(), 1.85),
            FloorStyle::CourtyardStone => (mat_courtyard.clone(), 2.1),
            FloorStyle::ClaySettsLane => (mat_setts.clone(), 2.0),
            FloorStyle::WarmPinePlank => (mat_pine.clone(), 2.2),
            FloorStyle::OakParlorPlank => (mat_oak.clone(), 2.3),
            FloorStyle::CeladonParlorTile => (mat_celadon.clone(), 2.4),
            FloorStyle::ConstableSlate => (mat_slate.clone(), 2.2),
            FloorStyle::ForgeBrick => (mat_brick.clone(), 2.0),
            FloorStyle::BridgeStone => (mat_bridge_stone.clone(), 2.1),
            FloorStyle::BridgeTimber => (mat_bridge_timber.clone(), 2.1),
            FloorStyle::GravelGarden => (mat_gravel.clone(), 2.4),
            FloorStyle::RiverApron => (mat_apron.clone(), 1.75),
            FloorStyle::ManicuredLawn => (mat_lawn.clone(), 4.8),
            FloorStyle::WoodlandFloor => (mat_woodland.clone(), 4.2),
            FloorStyle::DirtTrail => (mat_dirt.clone(), 3.6),
            FloorStyle::FarmlandSoil => (mat_farm.clone(), 3.2),
        };
        let mut fl_cmd = commands.spawn((
            Mesh3d(tiled_plane(
                meshes,
                w,
                d,
                (w / tile_m).max(1.0),
                (d / tile_m).max(1.0),
            )),
            MeshMaterial3d(mat),
            Transform::from_xyz(cx, y, cz),
        ));
        if f.floor_level > 0
            && let Some(bid) = f.building_id
        {
            fl_cmd.insert(CutawayGroup::upper_storey(bid, f.floor_level));
            // Structural timber deck thickness beneath upper-storey walkable slabs
            commands.spawn((
                CutawayGroup::upper_storey(bid, f.floor_level),
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(mat_bridge_timber.clone()),
                Transform::from_xyz(cx, y - 0.14, cz).with_scale(Vec3::new(
                    w + 0.08,
                    0.24,
                    d + 0.08,
                )),
            ));
        }
        if matches!(f.style, FloorStyle::BridgeStone | FloorStyle::BridgeTimber) {
            commands.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(if f.style == FloorStyle::BridgeStone {
                    bank_mat.clone()
                } else {
                    mat_bridge_timber.clone()
                }),
                Transform::from_xyz(cx, y - 0.23, cz).with_scale(Vec3::new(w + 0.24, 0.42, d)),
            ));
        }
    }

    // --- 4. Shared architectural PBR materials ---
    let plinth_mat =
        tex.slate_yard
            .to_material(materials, Color::srgb(0.48, 0.48, 0.46), 0.88, 0.0);
    let parapet_mat = coping_mat.clone();
    let lattice_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.lattice_window.clone()),
        emissive: LinearRgba::new(0.68, 0.44, 0.16, 1.0),
        perceptual_roughness: 0.62,
        ..default()
    });
    commands.insert_resource(AtmosphereHandles {
        window_mat: lattice_mat.clone(),
    });
    let dark_timber_mat =
        tex.aged_wood
            .to_material(materials, Color::srgb(0.36, 0.22, 0.15), 0.72, 0.0);
    let door_timber_mat =
        tex.door_timber
            .to_material(materials, Color::srgb(0.76, 0.20, 0.16), 0.50, 0.0);
    let ridge_gold_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.80, 0.64, 0.30),
        metallic: 0.65,
        perceptual_roughness: 0.32,
        ..default()
    });
    let crimson_col_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.58, 0.14, 0.11),
        perceptual_roughness: 0.44,
        reflectance: 0.38,
        ..default()
    });
    let slate_col_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.24, 0.34),
        perceptual_roughness: 0.50,
        ..default()
    });
    let jade_col_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.38, 0.30),
        perceptual_roughness: 0.48,
        ..default()
    });
    let scroll_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.ink_screen.clone()),
        perceptual_roughness: 0.76,
        ..default()
    });
    let garden_wall_mat =
        tex.limewash
            .to_material(materials, Color::srgb(0.74, 0.71, 0.64), 0.88, 0.0);
    let garden_cap_mat =
        tex.roof_slate
            .to_material(materials, Color::srgb(0.36, 0.40, 0.46), 0.68, 0.0);
    let fire_core_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.66, 0.22),
        emissive: LinearRgba::new(18.0, 7.2, 1.2, 1.0),
        ..default()
    });

    // --- 5. Walls (permanent stone plinth + upper plaster bay with instant front-wall cutaway) ---
    for w in &scene.walls {
        let sx = m(w.max_x - w.min_x);
        let sz = m(w.max_z - w.min_z);
        let cx = m(w.min_x + w.max_x) * 0.5;
        let cz = m(w.min_z + w.max_z) * 0.5;
        let full_h = m(w.height_mm);

        if w.is_stone_parapet {
            commands.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(parapet_mat.clone()),
                Transform::from_xyz(cx, full_h * 0.5 + 0.14, cz)
                    .with_scale(Vec3::new(sx, full_h, sz)),
            ));
            continue;
        }
        if w.is_garden_wall {
            let gw_mesh = meshes.add(tiled_box_mesh(sx, full_h - 0.18, sz, 2.8));
            commands.spawn((
                Mesh3d(meshes.add(tiled_box_mesh(sx + 0.06, 0.36, sz + 0.06, 2.0))),
                MeshMaterial3d(plinth_mat.clone()),
                Transform::from_xyz(cx, 0.18, cz),
            ));
            commands.spawn((
                Mesh3d(gw_mesh),
                MeshMaterial3d(garden_wall_mat.clone()),
                Transform::from_xyz(cx, full_h * 0.5 + 0.12, cz),
            ));
            commands.spawn((
                Mesh3d(meshes.add(tiled_box_mesh(sx + 0.30, 0.20, sz + 0.30, 1.8))),
                MeshMaterial3d(garden_cap_mat.clone()),
                Transform::from_xyz(cx, full_h + 0.14, cz),
            ));
            continue;
        }

        let building = w
            .building_id
            .and_then(|id| scene.buildings.iter().find(|b| b.id == id));
        let tint = building
            .map(|b| b.plaster_tint)
            .unwrap_or([0.88, 0.84, 0.75]);
        let wall_mat = tex.limewash.to_material(
            materials,
            Color::srgb(tint[0] * 0.78, tint[1] * 0.77, tint[2] * 0.74),
            0.88,
            0.0,
        );
        let is_shell = building.is_some_and(|b| b.is_background_shell);
        let base_y = m(w.base_y_mm);
        let plinth_h = if is_shell {
            0.56
        } else if w.floor_level > 0 {
            0.28
        } else {
            0.42
        };
        let mut plinth = commands.spawn((
            Mesh3d(meshes.add(tiled_box_mesh(sx + 0.04, plinth_h, sz + 0.04, 2.0))),
            MeshMaterial3d(if w.floor_level > 0 {
                dark_timber_mat.clone()
            } else {
                plinth_mat.clone()
            }),
            Transform::from_xyz(cx, base_y + plinth_h * 0.5, cz),
        ));
        if w.floor_level > 0
            && let Some(bid) = w.building_id
        {
            plinth.insert(CutawayGroup::upper_storey(bid, w.floor_level));
        }
        let upper_h = (full_h - plinth_h).max(0.2);
        let upper_mesh = meshes.add(tiled_box_mesh(sx, upper_h, sz, 2.8));
        let mut upper = commands.spawn((
            Mesh3d(upper_mesh),
            MeshMaterial3d(if w.is_partition {
                dark_timber_mat.clone()
            } else {
                wall_mat
            }),
            Transform::from_xyz(cx, base_y + plinth_h + upper_h * 0.5, cz),
        ));
        if let Some(bid) = w.building_id {
            if w.cutaway_front {
                upper.insert(CutawayGroup::front_wall(bid, w.floor_level));
            } else if w.floor_level > 0 {
                upper.insert(CutawayGroup::upper_storey(bid, w.floor_level));
            }
        }
        let mut beam = commands.spawn((
            Mesh3d(cube_m.clone()),
            MeshMaterial3d(dark_timber_mat.clone()),
            Transform::from_xyz(cx, base_y + full_h, cz).with_scale(Vec3::new(
                sx + 0.14,
                0.22,
                sz + 0.14,
            )),
        ));
        if let Some(bid) = w.building_id {
            if w.cutaway_front {
                beam.insert(CutawayGroup::front_wall(bid, w.floor_level));
            } else if w.floor_level > 0 {
                beam.insert(CutawayGroup::upper_storey(bid, w.floor_level));
            }
        }
        // Subtle glowing warm ground-floor windows on background district shells for lively depth!
        if is_shell && sx > 7.0 && sz > 4.0 {
            commands.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(lattice_mat.clone()),
                Transform::from_xyz(cx, 1.75, cz + sz * 0.5 + 0.03).with_scale(Vec3::new(
                    sx * 0.58,
                    1.05,
                    0.06,
                )),
            ));
            commands.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(lattice_mat.clone()),
                Transform::from_xyz(cx + sx * 0.5 + 0.03, 1.75, cz).with_scale(Vec3::new(
                    0.06,
                    1.05,
                    sz * 0.52,
                )),
            ));
        }
        if w.has_lattice_window && !w.is_partition {
            let horiz = sx >= sz;
            let span = if horiz { sx } else { sz };
            if span >= 3.4 {
                let count = ((span / 3.4).floor() as i32).clamp(1, 3);
                for k in 0..count {
                    let off = ((k as f32 + 0.5) / count as f32 - 0.5) * (span - 1.4);
                    let (wx, wz, wsx, wsz) = if horiz {
                        (cx + off, cz, 1.52, sz + 0.09)
                    } else {
                        (cx, cz + off, sx + 0.09, 1.52)
                    };
                    let mut win = commands.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(lattice_mat.clone()),
                        Transform::from_xyz(wx, base_y + 1.78, wz)
                            .with_scale(Vec3::new(wsx, 1.32, wsz)),
                    ));
                    if let Some(bid) = w.building_id {
                        if w.cutaway_front {
                            win.insert(CutawayGroup::front_wall(bid, w.floor_level));
                        } else if w.floor_level > 0 {
                            win.insert(CutawayGroup::upper_storey(bid, w.floor_level));
                        }
                    }
                }
            }
        }
    }

    // Calligraphy landscape scrolls mounted along interior north back walls
    for &(sx, sz) in &[(-8.8, -12.11), (3.2, -12.11), (15.0, -10.11)] {
        commands.spawn((
            Mesh3d(cube_m.clone()),
            MeshMaterial3d(scroll_mat.clone()),
            Transform::from_xyz(sx, 2.05, sz).with_scale(Vec3::new(2.2, 1.58, 0.06)),
        ));
    }

    // --- 6. *Yingzao Fashi* lacquered columns ---
    for c in &scene.columns {
        let r = m(c.radius_mm);
        let h = m(c.height_mm);
        let col_mat = match c.building_id {
            Some(1) => slate_col_mat.clone(),
            Some(2) => jade_col_mat.clone(),
            Some(id)
                if scene
                    .buildings
                    .iter()
                    .find(|b| b.id == id)
                    .is_some_and(|b| {
                        b.use_slate_roof && !b.is_background_shell && b.min_z < -44_000
                    }) =>
            {
                jade_col_mat.clone()
            }
            _ => crimson_col_mat.clone(),
        };
        let base_y = m(c.base_y_mm);
        let mut base = commands.spawn((
            Mesh3d(cyl_m.clone()),
            MeshMaterial3d(parapet_mat.clone()),
            Transform::from_xyz(m(c.x_mm), base_y + 0.16, m(c.z_mm)).with_scale(Vec3::new(
                r * 1.28,
                0.30,
                r * 1.28,
            )),
        ));
        if c.floor_level > 0
            && let Some(bid) = c.building_id
        {
            base.insert(CutawayGroup::upper_storey(bid, c.floor_level));
        }
        let mut shaft = commands.spawn((
            Mesh3d(cyl_m.clone()),
            MeshMaterial3d(col_mat),
            Transform::from_xyz(m(c.x_mm), base_y + h * 0.5 + 0.06, m(c.z_mm))
                .with_scale(Vec3::new(r, h, r)),
        ));
        if let Some(bid) = c.building_id {
            if c.cutaway_front {
                shaft.insert(CutawayGroup::front_wall(bid, c.floor_level));
            } else if c.floor_level > 0 {
                shaft.insert(CutawayGroup::upper_storey(bid, c.floor_level));
            }
        }
    }

    // --- 6b. Walkable Multi-Storey Timber Staircases (`scene.stairs`) ---
    for st in &scene.stairs {
        let sx0 = m(st.min_x);
        let sx1 = m(st.max_x);
        let sz0 = m(st.min_z);
        let sz1 = m(st.max_z);
        let y0 = m(st.base_y_mm);
        let y1 = m(st.top_y_mm);
        let w = (sx1 - sx0).max(0.4);
        let d = (sz1 - sz0).max(0.4);
        let steps = 11usize;
        let mut root = commands.spawn((Transform::default(), Visibility::Visible));
        if st.from_floor > 0 {
            root.insert(CutawayGroup::upper_storey(st.building_id, st.from_floor));
        }
        root.with_children(|p| {
            for k in 0..steps {
                let frac = (k as f32 + 0.5) / steps as f32;
                let ty = y0 + (y1 - y0) * frac;
                let step_h = ((y1 - y0) / steps as f32).max(0.18);
                let (tx, tz, sw, sd) = match st.ascend_axis {
                    0 => (
                        sx0 + w * frac,
                        (sz0 + sz1) * 0.5,
                        w / steps as f32 + 0.06,
                        d - 0.14,
                    ),
                    1 => (
                        sx1 - w * frac,
                        (sz0 + sz1) * 0.5,
                        w / steps as f32 + 0.06,
                        d - 0.14,
                    ),
                    2 => (
                        (sx0 + sx1) * 0.5,
                        sz0 + d * frac,
                        w - 0.14,
                        d / steps as f32 + 0.06,
                    ),
                    _ => (
                        (sx0 + sx1) * 0.5,
                        sz1 - d * frac,
                        w - 0.14,
                        d / steps as f32 + 0.06,
                    ),
                };
                p.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(mat_oak.clone()),
                    Transform::from_xyz(tx, ty - step_h * 0.35, tz)
                        .with_scale(Vec3::new(sw, step_h, sd)),
                ));
                // Handrail post along the south/open banister edge
                if k % 3 == 0 || k + 1 == steps {
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(crimson_col_mat.clone()),
                        Transform::from_xyz(tx, ty + 0.48, sz1 - 0.09)
                            .with_scale(Vec3::new(0.09, 0.96, 0.09)),
                    ));
                }
            }
            // Sloped crimson timber banister rail
            let rail_len = ((w * w) + (y1 - y0) * (y1 - y0)).sqrt();
            let slope = (y1 - y0).atan2(w);
            let rot_z = if st.ascend_axis == 1 { -slope } else { slope };
            p.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(dark_timber_mat.clone()),
                Transform::from_xyz((sx0 + sx1) * 0.5, (y0 + y1) * 0.5 + 0.90, sz1 - 0.09)
                    .with_rotation(Quat::from_rotation_z(rot_z))
                    .with_scale(Vec3::new(rail_len, 0.10, 0.12)),
            ));
        });
    }

    // --- 7. Scanned KTX2 barrel-tile & slate sweeping curved Song roofs ---
    for b in &scene.buildings {
        let w = m(b.max_x - b.min_x);
        let d = m(b.max_z - b.min_z);
        let cx = m(b.min_x + b.max_x) * 0.5;
        let cz = m(b.min_z + b.max_z) * 0.5;
        let b_elev_y = m(scene.building_base_y_mm(b.id));
        let base_y = b_elev_y + m(b.wall_height_mm) + 0.10;
        let src_roof = if b.use_slate_roof {
            &tex.roof_slate
        } else {
            &tex.roof_tile
        };
        let roof_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(
                b.roof_tint[0] * 1.16,
                b.roof_tint[1] * 1.18,
                b.roof_tint[2] * 1.24,
            ),
            base_color_texture: Some(src_roof.diffuse.clone()),
            normal_map_texture: Some(src_roof.normal.clone()),
            occlusion_texture: Some(src_roof.arm.clone()),
            metallic_roughness_texture: Some(src_roof.arm.clone()),
            perceptual_roughness: 0.64,
            reflectance: 0.42,
            ..default()
        });
        let trim_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(b.trim_tint[0], b.trim_tint[1], b.trim_tint[2]),
            perceptual_roughness: 0.50,
            ..default()
        });
        let upper_plaster = tex.limewash.to_material(
            materials,
            Color::srgb(
                b.plaster_tint[0] * 0.78,
                b.plaster_tint[1] * 0.77,
                b.plaster_tint[2] * 0.74,
            ),
            0.88,
            0.0,
        );
        // Authentic Northern Song glazed charcoal-slate ceramic roof ridges with muted bronze chiwen finials
        let is_featured = !b.is_background_shell;
        let ridge_ceramic_mat = if is_featured {
            tex.slate_yard
                .to_material(materials, Color::srgb(0.28, 0.30, 0.33), 0.46, 0.18)
        } else {
            tex.slate_yard
                .to_material(materials, Color::srgb(0.36, 0.37, 0.39), 0.62, 0.06)
        };
        let finial_bronze_mat = if is_featured {
            tex.brass
                .to_material(materials, Color::srgb(0.64, 0.50, 0.25), 0.36, 0.72)
        } else {
            ridge_ceramic_mat.clone()
        };

        let floors_count = scene.building_floors_count(b.id);
        let roof_base_y = if floors_count >= 3 {
            b_elev_y + m(b.wall_height_mm) * 2.0 + 3.02
        } else if floors_count == 2 {
            b_elev_y + m(b.wall_height_mm) + 3.12
        } else {
            base_y
        };
        let mut root_cmd = commands.spawn((
            Transform::from_xyz(cx, roof_base_y, cz),
            Visibility::Visible,
        ));
        if !b.is_background_shell {
            root_cmd.insert(CutawayGroup::roof(b.id));
        }
        root_cmd.with_children(|p| {
            if floors_count >= 2 {
                // Multi-storey playable Song pavilion/winehouse crowning sweeping roof (exterior facade walls
                // are real walkable upper storeys spawned above; eaves trim crowns the top floor cleanly).
                let top_w = if floors_count >= 3 { w - 2.4 } else { w };
                let top_d = if floors_count >= 3 { d - 1.8 } else { d };
                spawn_curved_song_roof(
                    p,
                    meshes,
                    &cube_m,
                    roof_mat.clone(),
                    trim_mat.clone(),
                    dark_timber_mat.clone(),
                    ridge_ceramic_mat.clone(),
                    finial_bronze_mat.clone(),
                    top_w + 2.85,
                    top_d + 2.85,
                    0.0,
                    2.35,
                    true,
                );
                // Sweeping decorative lower-tier pagoda cornice skirts along exterior eave lines
                for tier in 1..floors_count {
                    let dy = -3.12 * f32::from(tier);
                    let ew = w + 1.8;
                    let ed = d + 1.8;
                    for &(ox, oz, sx, sz) in &[
                        (0.0, -ed * 0.5 + 0.5, ew, 1.05),
                        (0.0, ed * 0.5 - 0.5, ew, 1.05),
                        (-ew * 0.5 + 0.5, 0.0, 1.05, ed - 1.8),
                        (ew * 0.5 - 0.5, 0.0, 1.05, ed - 1.8),
                    ] {
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(roof_mat.clone()),
                            Transform::from_xyz(ox, dy, oz).with_scale(Vec3::new(sx, 0.28, sz)),
                        ));
                    }
                }
            } else {
                spawn_curved_song_roof(
                    p,
                    meshes,
                    &cube_m,
                    roof_mat.clone(),
                    trim_mat.clone(),
                    dark_timber_mat.clone(),
                    ridge_ceramic_mat.clone(),
                    finial_bronze_mat.clone(),
                    w + 2.55,
                    d + 2.55,
                    0.0,
                    if b.has_upper_gallery { 1.32 } else { 2.25 },
                    !b.has_upper_gallery,
                );
                if b.has_upper_gallery {
                    let uw = w * 0.72;
                    let ud = d * 0.68;
                    let up_mesh = meshes.add(tiled_box_mesh(uw, 1.95, ud, 2.8));
                    p.spawn((
                        Mesh3d(up_mesh),
                        MeshMaterial3d(upper_plaster),
                        Transform::from_xyz(0.0, 1.95, 0.0),
                    ));
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(lattice_mat.clone()),
                        Transform::from_xyz(0.0, 2.02, 0.0).with_scale(Vec3::new(
                            uw + 0.08,
                            0.86,
                            ud * 0.72,
                        )),
                    ));
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(lattice_mat.clone()),
                        Transform::from_xyz(0.0, 2.02, 0.0).with_scale(Vec3::new(
                            uw * 0.76,
                            0.86,
                            ud + 0.08,
                        )),
                    ));
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(trim_mat.clone()),
                        Transform::from_xyz(0.0, 1.24, 0.0).with_scale(Vec3::new(
                            uw + 0.96,
                            0.42,
                            ud + 0.96,
                        )),
                    ));
                    spawn_curved_song_roof(
                        p,
                        meshes,
                        &cube_m,
                        roof_mat,
                        trim_mat.clone(),
                        dark_timber_mat.clone(),
                        ridge_ceramic_mat,
                        finial_bronze_mat,
                        uw + 2.85,
                        ud + 2.85,
                        2.88,
                        2.15,
                        true,
                    );
                }
            }
            if !b.banner_text.is_empty() {
                let px = if b.id == 0 { -1.4 } else { 0.0 };
                let banner_y = base_y - roof_base_y - 0.25;
                p.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(trim_mat),
                    Transform::from_xyz(px, banner_y, d * 0.5 + 0.46)
                        .with_scale(Vec3::new(2.85, 0.76, 0.18)),
                ));
                p.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(ridge_gold_mat.clone()),
                    Transform::from_xyz(px, banner_y, d * 0.5 + 0.46)
                        .with_scale(Vec3::new(2.48, 0.44, 0.22)),
                ));
            }
        });

        // Glowing brick forge furnace masonry & chimney inside Xuantie Blacksmith Smithy
        if b.has_forge_hearth {
            commands.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(mat_brick.clone()),
                Transform::from_xyz(cx, 1.15, m(b.min_z) + 1.05)
                    .with_scale(Vec3::new(2.8, 2.2, 1.35)),
            ));
            commands.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(fire_core_mat.clone()),
                Transform::from_xyz(cx, 1.05, m(b.min_z) + 1.48)
                    .with_scale(Vec3::new(1.35, 0.78, 0.65)),
            ));
            commands.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(mat_brick.clone()),
                Transform::from_xyz(cx, 3.85, m(b.min_z) + 0.95)
                    .with_scale(Vec3::new(1.25, 3.6, 1.05)),
            ));
        }

        // Tall bamboo-pole tavern crimson wine pennant (酒旗)
        if b.id == 0 {
            let flag_mat = materials.add(StandardMaterial {
                base_color: Color::srgb(0.86, 0.19, 0.14),
                emissive: LinearRgba::new(0.28, 0.05, 0.02, 1.0),
                perceptual_roughness: 0.72,
                ..default()
            });
            commands.spawn((
                Mesh3d(cyl_m.clone()),
                MeshMaterial3d(dark_timber_mat.clone()),
                Transform::from_xyz(-7.1, 2.9, 1.98).with_scale(Vec3::new(0.07, 5.8, 0.07)),
            ));
            commands.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(flag_mat),
                Transform::from_xyz(-7.62, 4.75, 1.98).with_scale(Vec3::new(0.94, 1.78, 0.06)),
                BannerFlutter {
                    base_x: -7.62,
                    phase: 0.0,
                },
            ));
        }
    }

    // --- 8. Ornate Octagonal Open Viewing Pavilions (*八角亭*, concave curved upturned roofs) ---
    let pav_roof_mat =
        tex.roof_tile
            .to_material(materials, Color::srgb(0.42, 0.62, 0.58), 0.60, 0.0);
    let oct_roof = meshes.add(build_curved_oct_roof_mesh());
    let oct_cyl = meshes.add(with_tangents(
        Cylinder::new(1.0, 1.0).mesh().resolution(8).into(),
    ));
    for gz in &scene.gazebos {
        let r = m(gz.radius_mm);
        commands
            .spawn((
                Transform::from_xyz(m(gz.x_mm), 0.0, m(gz.z_mm)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(oct_cyl.clone()),
                    MeshMaterial3d(coping_mat.clone()),
                    Transform::from_xyz(0.0, 0.16, 0.0).with_scale(Vec3::new(
                        r + 0.35,
                        0.34,
                        r + 0.35,
                    )),
                ));
                p.spawn((
                    Mesh3d(oct_cyl.clone()),
                    MeshMaterial3d(mat_bridge_timber.clone()),
                    Transform::from_xyz(0.0, 0.29, 0.0).with_scale(Vec3::new(r, 0.10, r)),
                ));
                for k in 0..8 {
                    let a = (k as f32 / 8.0) * TAU;
                    let (px, pz) = (a.cos() * (r - 0.36), a.sin() * (r - 0.36));
                    p.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(crimson_col_mat.clone()),
                        Transform::from_xyz(px, 1.82, pz).with_scale(Vec3::new(0.11, 3.05, 0.11)),
                    ));
                    if k % 2 == 0 {
                        p.spawn((
                            WorldAssetRoot(tex.glb_song_lantern.clone()),
                            Transform::from_xyz(a.cos() * (r + 0.18), 2.95, a.sin() * (r + 0.18))
                                .with_scale(Vec3::splat(0.68)),
                        ));
                    }
                }
                p.spawn((
                    Mesh3d(oct_cyl.clone()),
                    MeshMaterial3d(crimson_col_mat.clone()),
                    Transform::from_xyz(0.0, 3.35, 0.0).with_scale(Vec3::new(
                        r + 0.12,
                        0.24,
                        r + 0.12,
                    )),
                ));
                p.spawn((
                    Mesh3d(oct_roof.clone()),
                    MeshMaterial3d(pav_roof_mat.clone()),
                    Transform::from_xyz(0.0, 3.38, 0.0).with_scale(Vec3::new(
                        r + 1.48,
                        1.55,
                        r + 1.48,
                    )),
                ));
                p.spawn((
                    Mesh3d(oct_roof.clone()),
                    MeshMaterial3d(pav_roof_mat.clone()),
                    Transform::from_xyz(0.0, 4.52, 0.0).with_scale(Vec3::new(
                        r * 0.68 + 0.68,
                        1.56,
                        r * 0.68 + 0.68,
                    )),
                ));
                p.spawn((
                    Mesh3d(sphere_m.clone()),
                    MeshMaterial3d(ridge_gold_mat.clone()),
                    Transform::from_xyz(0.0, 6.24, 0.0).with_scale(Vec3::new(0.24, 0.40, 0.24)),
                ));
            });
    }

    // --- 9. Towering 3-Storey `清河更楼` (Song Bell / Watchtower Landmark) ---
    let tower_roof_mat =
        tex.roof_tile
            .to_material(materials, Color::srgb(0.56, 0.64, 0.78), 0.66, 0.0);
    let tower_plaster =
        tex.plaster_wall
            .to_material(materials, Color::srgb(0.92, 0.87, 0.77), 0.86, 0.0);
    for wt in &scene.watchtowers {
        let hs = m(wt.half_span_mm);
        commands
            .spawn((
                Transform::from_xyz(m(wt.x_mm), 0.0, m(wt.z_mm)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                // Stone fortress podium base
                p.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(bank_mat.clone()),
                    Transform::from_xyz(0.0, 1.55, 0.0).with_scale(Vec3::new(
                        hs * 2.0,
                        3.1,
                        hs * 2.0,
                    )),
                ));
                // 3 progressively tapered crimson & plaster gallery stories
                for (tier, &(y, span, h)) in [
                    (3.1, hs * 1.65, 2.7),
                    (5.9, hs * 1.30, 2.5),
                    (8.5, hs * 0.96, 2.2),
                ]
                .iter()
                .enumerate()
                {
                    if tier < 2 {
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(tower_plaster.clone()),
                            Transform::from_xyz(0.0, y + h * 0.5, 0.0)
                                .with_scale(Vec3::new(span, h, span)),
                        ));
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(lattice_mat.clone()),
                            Transform::from_xyz(0.0, y + h * 0.55, 0.0).with_scale(Vec3::new(
                                span + 0.08,
                                1.05,
                                span * 0.62,
                            )),
                        ));
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(lattice_mat.clone()),
                            Transform::from_xyz(0.0, y + h * 0.55, 0.0).with_scale(Vec3::new(
                                span * 0.62,
                                1.05,
                                span + 0.08,
                            )),
                        ));
                    } else {
                        // Open timber bell chamber housing cast-bronze imperial night bell
                        for sx in [-span * 0.44, span * 0.44] {
                            for sz in [-span * 0.44, span * 0.44] {
                                p.spawn((
                                    Mesh3d(cyl_m.clone()),
                                    MeshMaterial3d(crimson_col_mat.clone()),
                                    Transform::from_xyz(sx, y + h * 0.5, sz)
                                        .with_scale(Vec3::new(0.13, h, 0.13)),
                                ));
                            }
                        }
                        p.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(ridge_gold_mat.clone()),
                            Transform::from_xyz(0.0, y + h * 0.52, 0.0)
                                .with_scale(Vec3::new(0.62, 1.05, 0.62)),
                        ));
                    }
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(crimson_col_mat.clone()),
                        Transform::from_xyz(0.0, y + 0.24, 0.0).with_scale(Vec3::new(
                            span + 0.85,
                            0.42,
                            span + 0.85,
                        )),
                    ));
                    let tower_ridge_mat = tex.slate_yard.to_material(
                        materials,
                        Color::srgb(0.26, 0.28, 0.32),
                        0.48,
                        0.16,
                    );
                    spawn_curved_song_roof(
                        p,
                        meshes,
                        &cube_m,
                        tower_roof_mat.clone(),
                        crimson_col_mat.clone(),
                        dark_timber_mat.clone(),
                        tower_ridge_mat,
                        ridge_gold_mat.clone(),
                        span + 2.55,
                        span + 2.55,
                        y + h,
                        if tier == 2 { 2.25 } else { 1.15 },
                        tier == 2,
                    );
                }
            });
    }

    // --- 10. Blender-baked `stone_paifang.glb` gates, `sampan_boat.glb` riverboats, `taihu_rock.glb` ---
    for gate in &scene.gates {
        commands.spawn((
            WorldAssetRoot(tex.glb_stone_paifang.clone()),
            Transform::from_xyz(m(gate.x_mm), 0.02, m(gate.z_mm))
                .with_rotation(yaw_to_quat(gate.yaw_u16))
                .with_scale(Vec3::splat(1.22)),
        ));
    }
    for boat in &scene.boats {
        let base_rot = yaw_to_quat(boat.yaw_u16);
        commands.spawn((
            WorldAssetRoot(tex.glb_sampan_boat.clone()),
            Transform::from_xyz(m(boat.x_mm), -0.17, m(boat.z_mm))
                .with_rotation(base_rot)
                .with_scale(Vec3::splat(1.12)),
            BoatBob {
                base_y: -0.17,
                base_rot,
                phase: boat.phase,
            },
        ));
    }

    // --- 10b. M3 Arched *Hongqiao* Rainbow Bridge, Granite Curbs, Promenade Lamps, Curved Walks & Coves ---
    for br in &scene.bridges {
        if !br.is_timber {
            let bx = m(br.min_x + br.max_x) * 0.5;
            commands.spawn((
                WorldAssetRoot(tex.glb_hongqiao_bridge.clone()),
                Transform::from_xyz(bx, 0.0, 15.7),
            ));
            for (k, &(ox, oz)) in [
                (-2.56f32, -4.20f32),
                (2.56, -4.20),
                (-2.56, 4.20),
                (2.56, 4.20),
            ]
            .iter()
            .enumerate()
            {
                commands.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.68, 0.24),
                        intensity: 28_000.0,
                        range: 13.5,
                        ..default()
                    },
                    Transform::from_xyz(bx + ox, 2.82, 15.7 + oz),
                    DuskLampLight {
                        base_intensity: 88_000.0,
                        phase: k as f32 * 1.7,
                    },
                ));
            }
        }
    }
    let curb_mat = coping_mat.clone();
    let bollard_mat = plinth_mat.clone();
    for curb in &scene.curbs {
        let sx = m(curb.max_x - curb.min_x);
        let sz = m(curb.max_z - curb.min_z);
        let sh = m(curb.height_mm);
        let cx = m(curb.min_x + curb.max_x) * 0.5;
        let cz = m(curb.min_z + curb.max_z) * 0.5;
        commands.spawn((
            Mesh3d(if curb.is_bollard {
                cyl_m.clone()
            } else {
                cube_m.clone()
            }),
            MeshMaterial3d(if curb.is_bollard {
                bollard_mat.clone()
            } else {
                curb_mat.clone()
            }),
            Transform::from_xyz(cx, sh * 0.5, cz).with_scale(if curb.is_bollard {
                Vec3::new(sx * 0.52, sh, sz * 0.52)
            } else {
                Vec3::new(sx, sh, sz)
            }),
        ));
    }
    for (idx, lamp) in scene.promenade_lamps.iter().enumerate() {
        let lx = m(lamp.x_mm);
        let ly = m(lamp.y_mm);
        let lz = m(lamp.z_mm);
        commands.spawn((
            WorldAssetRoot(tex.glb_promenade_lamp.clone()),
            Transform::from_xyz(lx, ly, lz),
        ));
        if lamp.emit_point_light {
            commands.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.70, 0.28),
                    intensity: 24_000.0,
                    range: 12.0,
                    ..default()
                },
                Transform::from_xyz(lx, ly + 2.48, lz),
                DuskLampLight {
                    base_intensity: 76_000.0,
                    phase: idx as f32 * 1.15,
                },
            ));
        }
    }
    for seg in &scene.curved_paths {
        let len = m(seg.length_mm);
        let w = m(seg.width_mm);
        let y = m(seg.y_mm);
        let rot = yaw_to_quat(seg.yaw_u16);
        let center = Vec3::new(m(seg.cx_mm), y, m(seg.cz_mm));
        commands
            .spawn((
                Transform::from_translation(center).with_rotation(rot),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(if seg.is_curbed {
                        mat_bridge_stone.clone()
                    } else {
                        mat_gravel.clone()
                    }),
                    Transform::from_scale(Vec3::new(len, 0.045, w)),
                ));
                if seg.is_curbed {
                    for side in [-0.5f32, 0.5] {
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(curb_mat.clone()),
                            Transform::from_xyz(0.0, 0.036, side * (w + 0.14))
                                .with_scale(Vec3::new(len + 0.04, 0.085, 0.16)),
                        ));
                    }
                }
            });
    }
    for cove in &scene.cove_banks {
        let rx = m(cove.rx_mm);
        let rz = m(cove.rz_mm);
        let cx = m(cove.cx_mm);
        let cz = m(cove.cz_mm);
        commands.spawn((
            Mesh3d(cyl_m.clone()),
            MeshMaterial3d(bank_mat.clone()),
            Transform::from_xyz(cx, -0.14, cz).with_scale(Vec3::new(rx + 0.25, 0.36, rz + 0.25)),
        ));
        commands.spawn((
            Mesh3d(cyl_m.clone()),
            MeshMaterial3d(mat_lawn.clone()),
            Transform::from_xyz(cx, 0.04, cz).with_scale(Vec3::new(rx, 0.09, rz)),
        ));
    }
    let moss_rock_mat =
        tex.slate_yard
            .to_material(materials, Color::srgb(0.46, 0.50, 0.44), 0.92, 0.0);
    for rock in &scene.rocks {
        let sc = rock.scale_bps as f32 / 10_000.0;
        let ry = m(scene.terrain_height_at(rock.x_mm, rock.z_mm, 20_000).0);
        if rock.is_taihu {
            commands.spawn((
                WorldAssetRoot(tex.glb_taihu_rock.clone()),
                Transform::from_xyz(m(rock.x_mm), ry - 0.02, m(rock.z_mm))
                    .with_rotation(yaw_to_quat(rock.yaw_u16))
                    .with_scale(Vec3::splat(sc)),
            ));
        } else {
            commands.spawn((
                Mesh3d(sphere_m.clone()),
                MeshMaterial3d(moss_rock_mat.clone()),
                Transform::from_xyz(m(rock.x_mm), ry + sc * 0.42, m(rock.z_mm))
                    .with_rotation(yaw_to_quat(rock.yaw_u16))
                    .with_scale(Vec3::new(sc * 1.1, sc * 0.68, sc * 0.85)),
            ));
        }
    }

    // --- 11. Undulating Elevated Terrain Mounds & Ridges ---
    let mound_mats = [
        tex.grass
            .to_material(materials, Color::srgb(0.80, 0.89, 0.72), 0.94, 0.0),
        tex.woodland
            .to_material(materials, Color::srgb(0.68, 0.76, 0.60), 0.96, 0.0),
        tex.dirt
            .to_material(materials, Color::srgb(0.76, 0.69, 0.54), 0.96, 0.0),
        tex.lawn
            .to_material(materials, Color::srgb(0.78, 0.94, 0.70), 0.92, 0.0),
    ];
    for md in &scene.mounds {
        let mh = m(md.height_mm);
        let mat = mound_mats[md.style as usize].clone();
        commands.spawn((
            Mesh3d(sphere_m.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(m(md.x_mm), -mh * 0.35, m(md.z_mm)).with_scale(Vec3::new(
                m(md.rx_mm),
                mh * 1.35,
                m(md.rz_mm),
            )),
        ));
    }

    // --- 12. Golden Wheat Terraces, Contoured Tea-Bush Rows & Medicinal Herb Beds ---
    let wheat_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.foliage_leaf.clone()),
        base_color: Color::srgb(0.72, 0.57, 0.20),
        perceptual_roughness: 0.90,
        ..default()
    });
    let tea_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.foliage_leaf.clone()),
        base_color: Color::srgb(0.24, 0.52, 0.24),
        perceptual_roughness: 0.86,
        ..default()
    });
    let herb_a = materials.add(StandardMaterial {
        base_color_texture: Some(tex.foliage_leaf.clone()),
        base_color: Color::srgb(0.28, 0.58, 0.40),
        perceptual_roughness: 0.86,
        ..default()
    });
    let herb_b = materials.add(StandardMaterial {
        base_color_texture: Some(tex.foliage_leaf.clone()),
        base_color: Color::srgb(0.58, 0.44, 0.76),
        perceptual_roughness: 0.82,
        ..default()
    });
    for cp in &scene.crops {
        let w = m(cp.max_x - cp.min_x);
        let d = m(cp.max_z - cp.min_z);
        let cx = m(cp.min_x + cp.max_x) * 0.5;
        let rows = usize::from(cp.rows.max(1));
        let pitch = d / rows as f32;
        for r in 0..rows {
            let rz = m(cp.min_z) + (r as f32 + 0.5) * pitch;
            let (mat, h, thick) = match cp.style {
                CropStyle::GoldenWheat => (wheat_mat.clone(), 0.78, pitch * 0.68),
                CropStyle::TeaHedge => (tea_mat.clone(), 0.68, pitch * 0.62),
                CropStyle::MedicinalHerb => (
                    if r % 2 == 0 {
                        herb_a.clone()
                    } else {
                        herb_b.clone()
                    },
                    0.42,
                    pitch * 0.58,
                ),
            };
            commands.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(mat),
                Transform::from_xyz(cx, h * 0.5, rz).with_scale(Vec3::new(w, h, thick)),
            ));
        }
    }

    // --- 13. Rustic Timber & Bamboo Pasture Fences ---
    let bamboo_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.25, 0.56, 0.24),
        perceptual_roughness: 0.58,
        ..default()
    });
    for f in &scene.fences {
        let p0 = Vec2::new(m(f.x0_mm), m(f.z0_mm));
        let p1 = Vec2::new(m(f.x1_mm), m(f.z1_mm));
        let delta = p1 - p0;
        let len = delta.length();
        let mid = p0.midpoint(p1);
        let rot = Quat::from_rotation_y(-delta.y.atan2(delta.x));
        let fmat = if f.is_bamboo {
            bamboo_mat.clone()
        } else {
            mat_bridge_timber.clone()
        };
        for ry in [0.42, 0.84] {
            commands.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(fmat.clone()),
                Transform::from_xyz(mid.x, ry, mid.y)
                    .with_rotation(rot)
                    .with_scale(Vec3::new(len, 0.08, 0.08)),
            ));
        }
        let posts = ((len / 2.2).ceil() as usize).max(2);
        for k in 0..=posts {
            let pos = p0.lerp(p1, k as f32 / posts as f32);
            commands.spawn((
                Mesh3d(cyl_m.clone()),
                MeshMaterial3d(fmat.clone()),
                Transform::from_xyz(pos.x, 0.54, pos.y).with_scale(Vec3::new(0.065, 1.08, 0.065)),
            ));
        }
    }

    // --- 14. Two-Tone Bazaar Cloth-Awning Stalls ---
    for (idx, st) in scene.stalls.iter().enumerate() {
        let sx = m(st.half_w_mm) * 2.0;
        let sz = m(st.half_d_mm) * 2.0;
        let cx = m(st.x_mm);
        let cz = m(st.z_mm);
        let cloth = tex.linen_fabric.to_material(
            materials,
            Color::srgb(
                st.canopy_rgb[0] * 0.70,
                st.canopy_rgb[1] * 0.70,
                st.canopy_rgb[2] * 0.70,
            ),
            0.88,
            0.0,
        );
        let stripe = tex.linen_fabric.to_material(
            materials,
            Color::srgb(
                st.stripe_rgb[0] * 0.70,
                st.stripe_rgb[1] * 0.70,
                st.stripe_rgb[2] * 0.70,
            ),
            0.88,
            0.0,
        );
        for dx in [-sx * 0.46, sx * 0.46] {
            for dz in [-sz * 0.44, sz * 0.44] {
                let h = if dz < 0.0 { 2.58 } else { 2.20 };
                commands.spawn((
                    Mesh3d(cyl_m.clone()),
                    MeshMaterial3d(dark_timber_mat.clone()),
                    Transform::from_xyz(cx + dx, h * 0.5, cz + dz)
                        .with_scale(Vec3::new(0.065, h, 0.065)),
                ));
            }
        }
        let awning_mesh = meshes.add(tiled_box_mesh(sx + 0.50, 0.09, sz + 0.56, 0.85));
        let stripe_mesh = meshes.add(tiled_box_mesh(sx * 0.28, 0.04, sz + 0.58, 0.85));
        commands.spawn((
            Mesh3d(awning_mesh),
            MeshMaterial3d(cloth.clone()),
            Transform::from_xyz(cx, 2.42, cz).with_rotation(Quat::from_rotation_x(0.14)),
        ));
        commands.spawn((
            Mesh3d(stripe_mesh),
            MeshMaterial3d(stripe.clone()),
            Transform::from_xyz(cx, 2.47, cz).with_rotation(Quat::from_rotation_x(0.14)),
        ));
        commands.spawn((
            Mesh3d(cube_m.clone()),
            MeshMaterial3d(cloth),
            Transform::from_xyz(cx, 2.11, cz + sz * 0.5 + 0.22).with_scale(Vec3::new(
                sx + 0.50,
                0.28,
                0.08,
            )),
            BannerFlutter {
                base_x: cx,
                phase: idx as f32 * 1.4,
            },
        ));
    }

    // --- 15. Five-Species Botanical Mixed Forest (multi-limb bark + spherical-normal alpha-cutout spray cards) ---
    let trunk_mat =
        tex.oak_bark_pbr
            .to_material(materials, Color::srgb(0.76, 0.68, 0.58), 0.94, 0.0);
    let birch_trunk =
        tex.birch_bark_pbr
            .to_material(materials, Color::srgb(0.98, 0.96, 0.92), 0.86, 0.0);
    let spray_mat = |mats: &mut Assets<StandardMaterial>,
                     triple: &crate::textures::PbrTriple,
                     tint: [f32; 3],
                     cutoff: f32,
                     trans: f32| {
        mats.add(StandardMaterial {
            base_color: Color::srgb(tint[0], tint[1], tint[2]),
            base_color_texture: Some(triple.diffuse.clone()),
            normal_map_texture: None,
            occlusion_texture: Some(triple.arm.clone()),
            perceptual_roughness: 0.84,
            reflectance: 0.24,
            diffuse_transmission: trans,
            alpha_mode: AlphaMode::Mask(cutoff),
            cull_mode: None,
            double_sided: true,
            ..default()
        })
    };
    let willow_mat = spray_mat(materials, &tex.birch_spray, [0.46, 0.58, 0.33], 0.34, 0.28);
    let pine_mat = spray_mat(
        materials,
        &tex.woodland_bough,
        [0.32, 0.46, 0.30],
        0.36,
        0.22,
    );
    let maple_mat = spray_mat(materials, &tex.oak_spray, [0.84, 0.29, 0.16], 0.34, 0.28);
    let ginkgo_mat = spray_mat(materials, &tex.birch_spray, [0.92, 0.76, 0.24], 0.34, 0.30);
    let birch_mat = spray_mat(materials, &tex.birch_spray, [0.68, 0.78, 0.36], 0.36, 0.30);
    let bamboo_spray_mat = spray_mat(materials, &tex.birch_spray, [0.34, 0.58, 0.30], 0.36, 0.28);
    let bamboo_card_mesh = meshes.add(build_bamboo_spray_card());

    let (willow_tr, willow_ca) = build_botanical_tree_meshes(TreeKind::Willow);
    let (pine_tr, pine_ca) = build_botanical_tree_meshes(TreeKind::Pine);
    let (maple_tr, maple_ca) = build_botanical_tree_meshes(TreeKind::Maple);
    let (ginkgo_tr, ginkgo_ca) = build_botanical_tree_meshes(TreeKind::Ginkgo);
    let (birch_tr, birch_ca) = build_botanical_tree_meshes(TreeKind::Birch);
    let tree_meshes = [
        (meshes.add(willow_tr), meshes.add(willow_ca)),
        (meshes.add(pine_tr), meshes.add(pine_ca)),
        (meshes.add(maple_tr), meshes.add(maple_ca)),
        (meshes.add(ginkgo_tr), meshes.add(ginkgo_ca)),
        (meshes.add(birch_tr), meshes.add(birch_ca)),
    ];

    for tree in &scene.trees {
        let s = tree.scale_bps as f32 / 10_000.0;
        let is_birch = tree.kind == TreeKind::Birch;
        let (slot, cmat) = match tree.kind {
            TreeKind::Willow => (0, willow_mat.clone()),
            TreeKind::Pine => (1, pine_mat.clone()),
            TreeKind::Maple => (2, maple_mat.clone()),
            TreeKind::Ginkgo => (3, ginkgo_mat.clone()),
            TreeKind::Birch => (4, birch_mat.clone()),
        };
        let yaw_hash = ((tree.x_mm.wrapping_mul(73) ^ tree.z_mm.wrapping_mul(191)) & 0xFFFF) as f32
            / 65_536.0
            * TAU;
        let ty = m(scene.terrain_height_at(tree.x_mm, tree.z_mm, 20_000).0);
        commands
            .spawn((
                Transform::from_xyz(m(tree.x_mm), ty, m(tree.z_mm))
                    .with_rotation(Quat::from_rotation_y(yaw_hash))
                    .with_scale(Vec3::splat(s)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(tree_meshes[slot].0.clone()),
                    MeshMaterial3d(if is_birch {
                        birch_trunk.clone()
                    } else {
                        trunk_mat.clone()
                    }),
                ));
                p.spawn((Mesh3d(tree_meshes[slot].1.clone()), MeshMaterial3d(cmat)));
            });
    }

    // --- 16. Groundcover: Alpha-Masked Botanical Understory Cards, Lotus Pads/Blooms & Wildflowers ---
    let understory_mesh = meshes.add(build_understory_tuft_mesh());
    let understory_mat = |mats: &mut Assets<StandardMaterial>, tint: [f32; 3]| {
        mats.add(StandardMaterial {
            base_color: Color::srgb(tint[0], tint[1], tint[2]),
            base_color_texture: Some(tex.prairie_understory.diffuse.clone()),
            normal_map_texture: None,
            occlusion_texture: Some(tex.prairie_understory.arm.clone()),
            perceptual_roughness: 0.88,
            alpha_mode: AlphaMode::Mask(0.42),
            cull_mode: None,
            double_sided: false,
            ..default()
        })
    };
    let reed_mat = understory_mat(materials, [0.46, 0.58, 0.34]);
    let fern_mat = understory_mat(materials, [0.34, 0.52, 0.30]);
    let tuft_mat = understory_mat(materials, [0.48, 0.62, 0.34]);
    let lotus_pad_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.44, 0.23),
        perceptual_roughness: 0.56,
        ..default()
    });
    let lotus_pink_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.94, 0.52, 0.64),
        emissive: LinearRgba::new(0.45, 0.14, 0.22, 1.0),
        perceptual_roughness: 0.52,
        ..default()
    });
    let fl_gold = materials.add(StandardMaterial {
        base_color: Color::srgb(0.94, 0.80, 0.28),
        perceptual_roughness: 0.78,
        ..default()
    });
    let fl_white = materials.add(StandardMaterial {
        base_color: Color::srgb(0.94, 0.92, 0.86),
        perceptual_roughness: 0.78,
        ..default()
    });
    let fl_indigo = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.52, 0.86),
        perceptual_roughness: 0.78,
        ..default()
    });

    for gc in &scene.ground_cover {
        let sc = gc.scale_bps as f32 / 10_000.0;
        let base_p = Vec3::new(m(gc.x_mm), m(gc.y_mm), m(gc.z_mm));
        let rot = yaw_to_quat(gc.yaw_u16);
        match gc.kind {
            GroundCoverKind::LotusPad | GroundCoverKind::LotusBloom => {
                commands.spawn((
                    Mesh3d(cyl_m.clone()),
                    MeshMaterial3d(lotus_pad_mat.clone()),
                    Transform::from_xyz(base_p.x, 0.055, base_p.z).with_scale(Vec3::new(
                        0.42 * sc,
                        0.025,
                        0.42 * sc,
                    )),
                ));
                if gc.kind == GroundCoverKind::LotusBloom {
                    commands.spawn((
                        Mesh3d(cone_m.clone()),
                        MeshMaterial3d(lotus_pink_mat.clone()),
                        Transform::from_xyz(base_p.x, 0.16, base_p.z).with_scale(Vec3::new(
                            0.22 * sc,
                            0.24 * sc,
                            0.22 * sc,
                        )),
                    ));
                }
            }
            GroundCoverKind::RiverReed => {
                commands.spawn((
                    Mesh3d(understory_mesh.clone()),
                    MeshMaterial3d(reed_mat.clone()),
                    Transform::from_translation(base_p)
                        .with_rotation(rot)
                        .with_scale(Vec3::new(0.88 * sc, 1.32 * sc, 0.88 * sc)),
                ));
            }
            GroundCoverKind::WoodlandFern => {
                commands.spawn((
                    Mesh3d(understory_mesh.clone()),
                    MeshMaterial3d(fern_mat.clone()),
                    Transform::from_translation(base_p)
                        .with_rotation(rot)
                        .with_scale(Vec3::new(0.95 * sc, 0.62 * sc, 0.95 * sc)),
                ));
            }
            GroundCoverKind::LawnTuft => {
                commands.spawn((
                    Mesh3d(understory_mesh.clone()),
                    MeshMaterial3d(tuft_mat.clone()),
                    Transform::from_translation(base_p)
                        .with_rotation(rot)
                        .with_scale(Vec3::new(0.68 * sc, 0.50 * sc, 0.68 * sc)),
                ));
            }
            GroundCoverKind::WildflowerGold
            | GroundCoverKind::WildflowerWhite
            | GroundCoverKind::WildflowerIndigo => {
                let fm = match gc.kind {
                    GroundCoverKind::WildflowerGold => fl_gold.clone(),
                    GroundCoverKind::WildflowerWhite => fl_white.clone(),
                    _ => fl_indigo.clone(),
                };
                for (ox, oz, s_mul) in [(0.0, 0.0, 1.0), (0.14, 0.09, 0.78), (-0.11, 0.12, 0.72)] {
                    commands.spawn((
                        Mesh3d(sphere_m.clone()),
                        MeshMaterial3d(fm.clone()),
                        Transform::from_translation(
                            base_p + Vec3::new(ox * sc, 0.09 * sc, oz * sc),
                        )
                        .with_scale(Vec3::new(
                            0.085 * sc * s_mul,
                            0.065 * sc,
                            0.085 * sc * s_mul,
                        )),
                    ));
                }
            }
        }
    }

    // --- 17. Destructible Props (Blender GLB models paired with persistent ruined remnants!) ---
    let mat_lacquer = materials.add(StandardMaterial {
        base_color: Color::srgb(0.45, 0.21, 0.12),
        perceptual_roughness: 0.46,
        ..default()
    });
    let mat_crate = tex
        .aged_wood
        .to_material(materials, Color::srgb(0.92, 0.78, 0.56), 0.84, 0.0);
    let mat_bale = materials.add(StandardMaterial {
        base_color: Color::srgb(0.74, 0.64, 0.44),
        perceptual_roughness: 0.94,
        ..default()
    });
    let mat_screen = materials.add(StandardMaterial {
        base_color_texture: Some(tex.ink_screen.clone()),
        perceptual_roughness: 0.72,
        ..default()
    });
    let mat_steel = materials.add(StandardMaterial {
        base_color: Color::srgb(0.80, 0.84, 0.90),
        metallic: 0.88,
        perceptual_roughness: 0.24,
        ..default()
    });
    let mat_iron = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.22, 0.24),
        metallic: 0.84,
        perceptual_roughness: 0.36,
        ..default()
    });
    let mat_target_red = materials.add(StandardMaterial {
        base_color: Color::srgb(0.82, 0.18, 0.14),
        perceptual_roughness: 0.82,
        ..default()
    });
    let mat_remnant_wood = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.22, 0.13),
        perceptual_roughness: 0.90,
        ..default()
    });
    let mat_remnant_clay = materials.add(StandardMaterial {
        base_color: Color::srgb(0.50, 0.29, 0.16),
        perceptual_roughness: 0.85,
        ..default()
    });

    let mat_brazier_outer = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.36, 0.06, 0.88),
        emissive: LinearRgba::new(5.8, 1.65, 0.16, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let mat_brazier_inner = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.86, 0.36, 0.94),
        emissive: LinearRgba::new(8.2, 4.8, 0.95, 1.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        ..default()
    });
    for (idx, prop) in scene.props.iter().enumerate() {
        let base_pos = Vec3::new(m(prop.x_mm), m(prop.y_mm), m(prop.z_mm));
        let rot = yaw_to_quat(prop.yaw_u16);
        let w = m(prop.width_mm);
        let d = m(prop.depth_mm);

        commands
            .spawn((
                PropIntactRoot { prop_idx: idx },
                Transform::from_translation(base_pos).with_rotation(rot),
                Visibility::Visible,
            ))
            .with_children(|p| match prop.kind {
                PropKind::WineJar => {
                    p.spawn(WorldAssetRoot(tex.glb_wine_jar.clone()));
                }
                PropKind::WineVat => {
                    p.spawn(WorldAssetRoot(tex.glb_wine_vat.clone()));
                }
                PropKind::TeaTable => {
                    p.spawn(WorldAssetRoot(tex.glb_tea_table.clone()));
                }
                PropKind::BronzeBrazier => {
                    p.spawn(WorldAssetRoot(tex.glb_bronze_ding.clone()));
                    p.spawn((
                        BrazierFlame {
                            base_y: 0.98,
                            phase: idx as f32 * 1.73,
                            base_scale: Vec3::new(0.20, 0.44, 0.20),
                        },
                        Mesh3d(cone_m.clone()),
                        MeshMaterial3d(mat_brazier_outer.clone()),
                        bevy::light::NotShadowCaster,
                        Transform::from_xyz(0.0, 0.98, 0.0).with_scale(Vec3::new(0.20, 0.44, 0.20)),
                    ));
                    p.spawn((
                        BrazierFlame {
                            base_y: 0.94,
                            phase: idx as f32 * 2.41 + 0.8,
                            base_scale: Vec3::new(0.11, 0.30, 0.11),
                        },
                        Mesh3d(cone_m.clone()),
                        MeshMaterial3d(mat_brazier_inner.clone()),
                        bevy::light::NotShadowCaster,
                        Transform::from_xyz(0.0, 0.94, 0.0).with_scale(Vec3::new(0.11, 0.30, 0.11)),
                    ));
                }
                PropKind::HangingLantern => {
                    p.spawn(WorldAssetRoot(tex.glb_song_lantern.clone()));
                }
                PropKind::StoneLantern => {
                    p.spawn(WorldAssetRoot(tex.glb_stone_lantern.clone()));
                }
                PropKind::WarDrum => {
                    p.spawn(WorldAssetRoot(tex.glb_war_drum.clone()));
                }
                PropKind::ApothecaryCabinet => {
                    p.spawn(WorldAssetRoot(tex.glb_apothecary_cabinet.clone()));
                }
                PropKind::StreetLantern => {
                    p.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(dark_timber_mat.clone()),
                        Transform::from_xyz(0.0, 1.5, 0.0).with_scale(Vec3::new(0.085, 3.0, 0.085)),
                    ));
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(dark_timber_mat.clone()),
                        Transform::from_xyz(0.34, 2.88, 0.0)
                            .with_scale(Vec3::new(0.76, 0.08, 0.08)),
                    ));
                    p.spawn((
                        WorldAssetRoot(tex.glb_song_lantern.clone()),
                        Transform::from_xyz(0.64, 2.50, 0.0).with_scale(Vec3::splat(0.86)),
                    ));
                }
                PropKind::WoodBench => {
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mat_lacquer.clone()),
                        Transform::from_xyz(0.0, 0.44, 0.0).with_scale(Vec3::new(1.05, 0.09, 0.34)),
                    ));
                    for lx in [-0.38, 0.38] {
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(dark_timber_mat.clone()),
                            Transform::from_xyz(lx, 0.21, 0.0)
                                .with_scale(Vec3::new(0.09, 0.42, 0.28)),
                        ));
                    }
                }
                PropKind::ServingCounter => {
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mat_lacquer.clone()),
                        Transform::from_xyz(0.0, 0.52, 0.0).with_scale(Vec3::new(w, 1.04, d)),
                    ));
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(dark_timber_mat.clone()),
                        Transform::from_xyz(0.0, 1.07, 0.0).with_scale(Vec3::new(
                            w + 0.14,
                            0.10,
                            d + 0.16,
                        )),
                    ));
                }
                PropKind::StallTable => {
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mat_crate.clone()),
                        Transform::from_xyz(0.0, 0.44, 0.0).with_scale(Vec3::new(2.2, 0.82, 0.92)),
                    ));
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mat_lacquer.clone()),
                        Transform::from_xyz(0.0, 0.88, 0.0).with_scale(Vec3::new(2.35, 0.09, 1.05)),
                    ));
                }
                PropKind::InkScreen => {
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mat_screen.clone()),
                        Transform::from_xyz(0.0, 1.08, 0.0).with_scale(Vec3::new(w, 1.98, 0.10)),
                    ));
                    for fx in [-w * 0.42, w * 0.42] {
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(dark_timber_mat.clone()),
                            Transform::from_xyz(fx, 0.10, 0.0)
                                .with_scale(Vec3::new(0.14, 0.18, 0.52)),
                        ));
                    }
                }
                PropKind::BambooClump => {
                    for &(ox, oz, h, lx, lz) in &[
                        (-0.18, -0.14, 4.2, 0.06, -0.04),
                        (0.16, 0.12, 4.9, -0.05, 0.06),
                        (0.02, -0.02, 3.7, 0.03, 0.05),
                    ] {
                        p.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(bamboo_mat.clone()),
                            Transform::from_xyz(ox, h * 0.5, oz)
                                .with_rotation(Quat::from_euler(EulerRot::XYZ, lx, 0.0, lz))
                                .with_scale(Vec3::new(0.076, h, 0.076)),
                        ));
                        let (tx, tz) = (ox + lz * 1.8, oz + lx * 1.8);
                        for fi in 0..3 {
                            let fa = fi as f32 * 2.09 + ox * 4.0;
                            let fy = h - 0.12 - fi as f32 * 0.52;
                            p.spawn((
                                Mesh3d(bamboo_card_mesh.clone()),
                                MeshMaterial3d(bamboo_spray_mat.clone()),
                                Transform::from_xyz(tx + fa.cos() * 0.28, fy, tz + fa.sin() * 0.28)
                                    .with_rotation(
                                        Quat::from_rotation_y(-fa) * Quat::from_rotation_z(-0.28),
                                    ),
                            ));
                        }
                    }
                }
                PropKind::TimberCrate => {
                    p.spawn((
                        WorldAssetRoot(tex.prop_market_crates.clone()),
                        Transform::from_scale(Vec3::splat(1.38)),
                    ));
                }
                PropKind::CargoBale => {
                    p.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(mat_bale.clone()),
                        Transform::from_xyz(0.0, 0.38, 0.0)
                            .with_rotation(Quat::from_rotation_z(1.57))
                            .with_scale(Vec3::new(0.38, 0.96, 0.38)),
                    ));
                    p.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(dark_timber_mat.clone()),
                        Transform::from_xyz(0.0, 0.38, 0.0)
                            .with_rotation(Quat::from_rotation_z(1.57))
                            .with_scale(Vec3::new(0.40, 0.10, 0.40)),
                    ));
                }
                PropKind::WeaponRack => {
                    for lx in [-0.62, 0.62] {
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(dark_timber_mat.clone()),
                            Transform::from_xyz(lx, 0.72, 0.0)
                                .with_scale(Vec3::new(0.11, 1.44, 0.18)),
                        ));
                    }
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(dark_timber_mat.clone()),
                        Transform::from_xyz(0.0, 1.16, 0.0).with_scale(Vec3::new(1.38, 0.10, 0.12)),
                    ));
                    for bx in [-0.36, 0.0, 0.36] {
                        p.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(dark_timber_mat.clone()),
                            Transform::from_xyz(bx, 1.02, 0.0)
                                .with_scale(Vec3::new(0.035, 1.85, 0.035)),
                        ));
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mat_steel.clone()),
                            Transform::from_xyz(bx, 1.92, 0.0)
                                .with_scale(Vec3::new(0.11, 0.48, 0.03)),
                        ));
                    }
                }
                PropKind::DoorLeaf => {
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(door_timber_mat.clone()),
                        Transform::from_xyz(0.0, 1.38, 0.0).with_scale(Vec3::new(w, 2.76, d)),
                    ));
                    p.spawn((
                        Mesh3d(sphere_m.clone()),
                        MeshMaterial3d(ridge_gold_mat.clone()),
                        Transform::from_xyz(0.0, 1.32, 0.0).with_scale(Vec3::new(
                            0.14,
                            0.14,
                            d + 0.05,
                        )),
                    ));
                }
                PropKind::ForgeAnvil => {
                    p.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(trunk_mat.clone()),
                        Transform::from_xyz(0.0, 0.30, 0.0).with_scale(Vec3::new(0.36, 0.60, 0.36)),
                    ));
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mat_iron.clone()),
                        Transform::from_xyz(0.0, 0.72, 0.0).with_scale(Vec3::new(0.92, 0.28, 0.38)),
                    ));
                    p.spawn((
                        Mesh3d(cone_m.clone()),
                        MeshMaterial3d(mat_iron.clone()),
                        Transform::from_xyz(0.58, 0.76, 0.0)
                            .with_rotation(Quat::from_rotation_z(-1.57))
                            .with_scale(Vec3::new(0.14, 0.38, 0.14)),
                    ));
                }
                PropKind::TrainingDummy => {
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(dark_timber_mat.clone()),
                        Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::new(0.72, 0.14, 0.72)),
                    ));
                    p.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(mat_crate.clone()),
                        Transform::from_xyz(0.0, 0.92, 0.0).with_scale(Vec3::new(0.17, 1.65, 0.17)),
                    ));
                    for &(ay, rot_y) in &[(1.28, 0.35), (1.16, -0.35), (0.88, 0.0)] {
                        p.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(dark_timber_mat.clone()),
                            Transform::from_xyz(0.0, ay, 0.28)
                                .with_rotation(Quat::from_euler(EulerRot::YXZ, rot_y, 1.45, 0.0))
                                .with_scale(Vec3::new(0.05, 0.56, 0.05)),
                        ));
                    }
                }
                PropKind::ArcheryTarget => {
                    p.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(mat_bale.clone()),
                        Transform::from_xyz(0.0, 1.12, 0.0)
                            .with_rotation(Quat::from_rotation_x(1.42))
                            .with_scale(Vec3::new(0.56, 0.20, 0.56)),
                    ));
                    p.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(mat_target_red.clone()),
                        Transform::from_xyz(0.0, 1.12, 0.04)
                            .with_rotation(Quat::from_rotation_x(1.42))
                            .with_scale(Vec3::new(0.24, 0.21, 0.24)),
                    ));
                    for lx in [-0.36, 0.36] {
                        p.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(dark_timber_mat.clone()),
                            Transform::from_xyz(lx, 0.56, -0.14)
                                .with_rotation(Quat::from_rotation_x(0.22))
                                .with_scale(Vec3::new(0.05, 1.24, 0.05)),
                        ));
                    }
                }
                PropKind::Haystack => {
                    p.spawn((
                        Mesh3d(cone_m.clone()),
                        MeshMaterial3d(wheat_mat.clone()),
                        Transform::from_xyz(0.0, 0.88, 0.0).with_scale(Vec3::new(1.06, 1.76, 1.06)),
                    ));
                }
                PropKind::PowderKeg => {
                    // Vermilion lacquer Song gunpowder cask (`火药桶`) with iron hoops & glowing fuse
                    p.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(mat_target_red.clone()),
                        Transform::from_xyz(0.0, 0.44, 0.0).with_scale(Vec3::new(0.36, 0.86, 0.36)),
                    ));
                    for &hy in &[0.22f32, 0.66] {
                        p.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(mat_iron.clone()),
                            Transform::from_xyz(0.0, hy, 0.0)
                                .with_scale(Vec3::new(0.39, 0.075, 0.39)),
                        ));
                    }
                    p.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(dark_timber_mat.clone()),
                        Transform::from_xyz(0.0, 0.88, 0.0).with_scale(Vec3::new(0.34, 0.04, 0.34)),
                    ));
                    p.spawn((
                        Mesh3d(cone_m.clone()),
                        MeshMaterial3d(fire_core_mat.clone()),
                        Transform::from_xyz(0.0, 1.02, 0.0).with_scale(Vec3::new(0.11, 0.24, 0.11)),
                    ));
                }
                PropKind::MerchantCart => {
                    p.spawn(WorldAssetRoot(tex.glb_oxcart.clone()));
                }
                PropKind::InnBed => {
                    // Northern Song carved mahogany lodging bed with brocade quilt, bolster & 4 canopy posts
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(dark_timber_mat.clone()),
                        Transform::from_xyz(0.0, 0.24, 0.0).with_scale(Vec3::new(w, 0.44, d)),
                    ));
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mat_celadon.clone()),
                        Transform::from_xyz(0.0, 0.50, 0.0).with_scale(Vec3::new(
                            w - 0.18,
                            0.14,
                            d - 0.18,
                        )),
                    ));
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(crimson_col_mat.clone()),
                        Transform::from_xyz(0.18, 0.56, 0.0).with_scale(Vec3::new(
                            w * 0.58,
                            0.10,
                            d - 0.24,
                        )),
                    ));
                    p.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(ridge_gold_mat.clone()),
                        Transform::from_xyz(-w * 0.34, 0.62, 0.0)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(0.13, d * 0.62, 0.13)),
                    ));
                    for &(px, pz) in &[
                        (-w * 0.46, -d * 0.45),
                        (w * 0.46, -d * 0.45),
                        (-w * 0.46, d * 0.45),
                        (w * 0.46, d * 0.45),
                    ] {
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(dark_timber_mat.clone()),
                            Transform::from_xyz(px, 0.92, pz)
                                .with_scale(Vec3::new(0.10, 1.84, 0.10)),
                        ));
                    }
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(dark_timber_mat.clone()),
                        Transform::from_xyz(-w * 0.46, 0.90, 0.0).with_scale(Vec3::new(
                            0.08,
                            0.96,
                            d - 0.16,
                        )),
                    ));
                }
            });

        let rem_y = if prop.floor_level > 0 {
            m(i32::from(prop.floor_level) * 3_450 + 52)
        } else {
            m(prop.y_mm.min(60))
        };
        commands
            .spawn((
                PropRemnantRoot { prop_idx: idx },
                Transform::from_translation(Vec3::new(base_pos.x, rem_y, base_pos.z))
                    .with_rotation(rot),
                Visibility::Hidden,
            ))
            .with_children(|p| match prop.kind {
                PropKind::BambooClump => {
                    for &(ox, oz, h) in &[
                        (-0.18, -0.14, 0.44),
                        (0.16, 0.12, 0.58),
                        (0.02, -0.02, 0.34),
                    ] {
                        p.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(bamboo_mat.clone()),
                            Transform::from_xyz(ox, h * 0.5, oz)
                                .with_scale(Vec3::new(0.086, h, 0.086)),
                        ));
                    }
                }
                PropKind::WineJar | PropKind::WineVat => {
                    for &(ox, oz, ry) in &[(-0.18, 0.10, 0.4), (0.20, -0.08, 1.8), (0.0, 0.22, 2.6)]
                    {
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mat_remnant_clay.clone()),
                            Transform::from_xyz(ox, 0.05, oz)
                                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.25, ry, 0.15))
                                .with_scale(Vec3::new(0.24, 0.06, 0.18)),
                        ));
                    }
                }
                _ => {
                    for &(ox, oz, ry, len) in &[
                        (-0.24, 0.12, 0.45, 0.68),
                        (0.22, -0.14, 1.92, 0.62),
                        (0.02, 0.04, 1.12, 0.52),
                    ] {
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mat_remnant_wood.clone()),
                            Transform::from_xyz(ox, 0.05, oz)
                                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.08, ry, 0.12))
                                .with_scale(Vec3::new(len, 0.06, 0.14)),
                        ));
                    }
                }
            });
    }

    spawn_weathering_decals(commands, meshes, materials, tex, scene);
    spawn_ceremonial_medallions(commands, meshes, materials, tex);
    spawn_curated_interior_dressing(commands, tex);

    // --- 17b. M14 Regional Post-Station / Ferry Waypost Kiosks (`驿站 / 渡口`) ---
    let waypost_ring_mat = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(0.32, 2.2, 1.75, 0.55),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let ring_mesh = meshes.add(Annulus::new(1.15, 1.42));
    for (w_idx, wp) in scene.wayposts.iter().enumerate() {
        let wx = m(wp.x_mm);
        let wz = m(wp.z_mm);
        commands
            .spawn((Transform::from_xyz(wx, 0.02, wz), Visibility::Visible))
            .with_children(|p| {
                // Carved stone base pad + twin crimson Song waypost pillars + overhanging tiled gable
                p.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(plinth_mat.clone()),
                    Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::new(2.1, 0.20, 1.5)),
                ));
                for sx in [-0.72f32, 0.72] {
                    p.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(crimson_col_mat.clone()),
                        Transform::from_xyz(sx, 1.45, 0.0).with_scale(Vec3::new(0.11, 2.6, 0.11)),
                    ));
                }
                p.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(garden_cap_mat.clone()),
                    Transform::from_xyz(0.0, 2.86, 0.0).with_scale(Vec3::new(2.55, 0.28, 1.85)),
                ));
                p.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(ridge_gold_mat.clone()),
                    Transform::from_xyz(0.0, 3.06, 0.0).with_scale(Vec3::new(2.1, 0.12, 0.18)),
                ));
                p.spawn((
                    BannerFlutter {
                        base_x: 0.92,
                        phase: w_idx as f32 * 1.4,
                    },
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(door_timber_mat.clone()),
                    Transform::from_xyz(0.92, 1.92, 0.0).with_scale(Vec3::new(0.46, 1.15, 0.04)),
                ));
                p.spawn((
                    WorldAssetRoot(tex.glb_song_lantern.clone()),
                    Transform::from_xyz(0.0, 2.15, 0.0).with_scale(Vec3::splat(0.84)),
                ));
                p.spawn((
                    Mesh3d(ring_mesh.clone()),
                    MeshMaterial3d(waypost_ring_mat.clone()),
                    bevy::light::NotShadowCaster,
                    Transform::from_xyz(0.0, 0.06, 0.0)
                        .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
                ));
            });
    }

    // --- 17c. M15 Gatherable Herbs, Food Materials & Ore Nodes (`scene.resource_nodes`) ---
    let node_mats: Vec<Handle<StandardMaterial>> = jianghu_core::MaterialKind::ALL
        .iter()
        .map(|mk| {
            let c = mk.color_rgb();
            materials.add(StandardMaterial {
                base_color: Color::srgb(c[0], c[1], c[2]),
                emissive: LinearRgba::new(c[0] * 0.75, c[1] * 0.75, c[2] * 0.75, 1.0),
                perceptual_roughness: 0.42,
                metallic: if matches!(
                    mk,
                    jianghu_core::MaterialKind::ColdIronOre
                        | jianghu_core::MaterialKind::CinnabarOre
                ) {
                    0.55
                } else {
                    0.05
                },
                ..default()
            })
        })
        .collect();
    let glint_ring_m = meshes.add(Annulus::new(0.42, 0.56));
    let glint_mat = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(1.9, 1.6, 0.55, 0.52),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    for (idx, nd) in scene.resource_nodes.iter().enumerate() {
        let nx = m(nd.x_mm);
        let ny = m(nd.y_mm);
        let nz = m(nd.z_mm);
        let nmat = node_mats[(nd.material_u8 as usize) % node_mats.len()].clone();
        commands
            .spawn((
                ResourceNodeVis { idx, base_y: ny },
                Transform::from_xyz(nx, ny, nz),
                Visibility::Visible,
            ))
            .with_children(|p| {
                // Soft golden-jade ground gather ring
                p.spawn((
                    Mesh3d(glint_ring_m.clone()),
                    MeshMaterial3d(glint_mat.clone()),
                    bevy::light::NotShadowCaster,
                    Transform::from_xyz(0.0, 0.05, 0.0)
                        .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
                ));
                match nd.material_u8 {
                    // Herbs (Honeysuckle, Ginseng, Reishi): leafy rosette + glowing botanical blossoms/caps
                    0..=2 => {
                        p.spawn((
                            Mesh3d(sphere_m.clone()),
                            MeshMaterial3d(bamboo_mat.clone()),
                            Transform::from_xyz(0.0, 0.22, 0.0)
                                .with_scale(Vec3::new(0.48, 0.26, 0.48)),
                        ));
                        for &(ox, oy, oz, r) in &[
                            (0.0, 0.44, 0.0, 0.20f32),
                            (0.20, 0.34, 0.14, 0.15),
                            (-0.18, 0.32, -0.14, 0.14),
                        ] {
                            p.spawn((
                                Mesh3d(sphere_m.clone()),
                                MeshMaterial3d(nmat.clone()),
                                Transform::from_xyz(ox, oy, oz).with_scale(Vec3::new(
                                    r,
                                    r * 0.65,
                                    r,
                                )),
                            ));
                        }
                    }
                    // Bamboo Shoot: clustered crisp conical emerald shoots
                    3 => {
                        for &(ox, oz, h) in &[
                            (-0.14, 0.06, 0.68f32),
                            (0.14, -0.08, 0.56),
                            (0.02, 0.14, 0.48),
                        ] {
                            p.spawn((
                                Mesh3d(cone_m.clone()),
                                MeshMaterial3d(nmat.clone()),
                                Transform::from_xyz(ox, h * 0.5, oz)
                                    .with_scale(Vec3::new(0.16, h, 0.16)),
                            ));
                        }
                    }
                    // Canal Carp / Lotus Root: aquatic basket + silver fish / pink lotus cluster
                    4 | 5 => {
                        p.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(mat_crate.clone()),
                            Transform::from_xyz(0.0, 0.22, 0.0)
                                .with_scale(Vec3::new(0.38, 0.38, 0.38)),
                        ));
                        p.spawn((
                            Mesh3d(sphere_m.clone()),
                            MeshMaterial3d(nmat.clone()),
                            Transform::from_xyz(0.0, 0.48, 0.0)
                                .with_scale(Vec3::new(0.34, 0.18, 0.24)),
                        ));
                    }
                    // Cold Iron / Cinnabar Mineral Ores: rugged rock + protruding metallic crystals
                    _ => {
                        p.spawn((
                            Mesh3d(sphere_m.clone()),
                            MeshMaterial3d(moss_rock_mat.clone()),
                            Transform::from_xyz(0.0, 0.28, 0.0)
                                .with_scale(Vec3::new(0.56, 0.38, 0.50)),
                        ));
                        for &(ox, oz, rot_z, h) in &[
                            (-0.12, 0.05, 0.22f32, 0.54f32),
                            (0.16, -0.06, -0.26, 0.48),
                            (0.02, 0.14, 0.10, 0.42),
                        ] {
                            p.spawn((
                                Mesh3d(cone_m.clone()),
                                MeshMaterial3d(nmat.clone()),
                                Transform::from_xyz(ox, 0.36 + h * 0.25, oz)
                                    .with_rotation(Quat::from_rotation_z(rot_z))
                                    .with_scale(Vec3::new(0.15, h, 0.15)),
                            ));
                        }
                    }
                }
            });
    }

    // --- 17c. M16 Multi-Region Site Investigation Clue Scroll Plinths (`勘察证物`) ---
    let clue_scroll_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.90, 0.74),
        emissive: LinearRgba::new(1.45, 1.12, 0.42, 1.0),
        perceptual_roughness: 0.48,
        ..default()
    });
    let clue_halo_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.86, 0.34, 0.88),
        emissive: LinearRgba::new(4.2, 3.1, 0.75, 1.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        ..default()
    });
    let clue_wood_mat =
        tex.oak_timber
            .to_material(materials, Color::srgb(0.46, 0.27, 0.15), 0.74, 0.0);
    for clue in &scene.clue_nodes {
        let cx = m(clue.x_mm);
        let cy = m(clue.y_mm);
        let cz = m(clue.z_mm);
        let bid = scene
            .building_containing(clue.x_mm, clue.z_mm)
            .map(|b| b.id);
        let init_vis = if bid.is_some() {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        commands
            .spawn((
                ClueNodeVis {
                    id: clue.id,
                    floor_level: clue.floor_level,
                    building_id: bid,
                    base_y: cy,
                },
                Transform::from_xyz(cx, cy, cz),
                init_vis,
            ))
            .with_children(|p| {
                // Carved lectern plinth
                p.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(clue_wood_mat.clone()),
                    Transform::from_xyz(0.0, 0.34, 0.0).with_scale(Vec3::new(0.56, 0.68, 0.42)),
                ));
                // Tilted glowing Song archival scroll / stone tablet
                p.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(clue_scroll_mat.clone()),
                    Transform::from_xyz(0.0, 0.84, 0.0)
                        .with_rotation(Quat::from_euler(EulerRot::YXZ, 0.35, 0.32, 0.0))
                        .with_scale(Vec3::new(0.46, 0.06, 0.32)),
                ));
                // Shimmering champagne-gold floating diamond beacon
                p.spawn((
                    Mesh3d(sphere_m.clone()),
                    MeshMaterial3d(clue_halo_mat.clone()),
                    bevy::light::NotShadowCaster,
                    Transform::from_xyz(0.0, 1.44, 0.0).with_scale(Vec3::new(0.14, 0.24, 0.14)),
                ));
                p.spawn((
                    Mesh3d(cyl_m.clone()),
                    MeshMaterial3d(clue_halo_mat.clone()),
                    bevy::light::NotShadowCaster,
                    Transform::from_xyz(0.0, 0.04, 0.0).with_scale(Vec3::new(0.72, 0.02, 0.72)),
                ));
            });
    }

    // --- 17d. M20 Elevated Mountain Cliff Terraces (`武当山`), Sky-Gallery Bridges (`御街飞桥`),
    //          Carved Mountain Stairways, Waterfalls, & Breakable High-Rise Windows (`飞身破窗`) ---
    let cliff_granite_mat =
        tex.slate_yard
            .to_material(materials, Color::srgb(0.40, 0.44, 0.42), 0.92, 0.0);
    let cliff_moss_mat =
        tex.woodland
            .to_material(materials, Color::srgb(0.46, 0.56, 0.44), 0.94, 0.0);
    let cliff_top_stone_mat =
        tex.flagstone
            .to_material(materials, Color::srgb(0.84, 0.86, 0.84), 0.82, 0.0);
    let cliff_celadon_mat =
        tex.slate_yard
            .to_material(materials, Color::srgb(0.70, 0.80, 0.78), 0.68, 0.04);
    let sky_bridge_rail_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.68, 0.16, 0.12),
        perceptual_roughness: 0.44,
        ..default()
    });
    let taiji_jade_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.58, 0.52),
        emissive: LinearRgba::new(0.14, 0.46, 0.40, 1.0),
        perceptual_roughness: 0.50,
        ..default()
    });
    let taiji_ivory_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.90, 0.84),
        perceptual_roughness: 0.56,
        ..default()
    });
    for plat in &scene.terrain_platforms {
        let w = m(plat.max_x - plat.min_x);
        let d = m(plat.max_z - plat.min_z);
        let cx = m(plat.min_x + plat.max_x) * 0.5;
        let cz = m(plat.min_z + plat.max_z) * 0.5;
        let top_y = m(plat.top_y_mm);
        if plat.is_mountain_cliff {
            let body_h = top_y + 0.55;
            // Solid sculpted alpine cliff mass reaching cleanly into the valley floor
            commands.spawn((
                Mesh3d(meshes.add(tiled_box_mesh(w + 0.45, body_h, d + 0.45, 4.2))),
                MeshMaterial3d(cliff_granite_mat.clone()),
                Transform::from_xyz(cx, top_y - body_h * 0.5 - 0.03, cz),
            ));
            // Stepped Song carved-ashlar granite buttress pilasters & mossy stone ledges along exposed cliff face
            let steps_x = ((w / 6.5).round() as i32).clamp(2, 7);
            for k in 0..=steps_x {
                let frac = k as f32 / steps_x as f32;
                let rx = m(plat.min_x) + 1.0 + frac * (w - 2.0);
                // Keep clear of waterfall chutes & stair approaches
                let near_wf = scene
                    .waterfalls
                    .iter()
                    .any(|wf| (rx - m(wf.x_mm)).abs() < m(wf.width_mm) * 0.75 + 1.4);
                let near_ramp = scene
                    .terrain_ramps
                    .iter()
                    .any(|rmp| rx >= m(rmp.min_x) - 1.2 && rx <= m(rmp.max_x) + 1.2);
                if near_wf || near_ramp {
                    continue;
                }
                let pier_h = body_h * 0.96;
                commands.spawn((
                    Mesh3d(meshes.add(tiled_box_mesh(1.45, pier_h, 0.92, 2.2))),
                    MeshMaterial3d(cliff_granite_mat.clone()),
                    Transform::from_xyz(rx, top_y - pier_h * 0.5 - 0.05, m(plat.max_z) + 0.36),
                ));
                commands.spawn((
                    Mesh3d(meshes.add(tiled_box_mesh(2.35, body_h * 0.34, 1.65, 2.4))),
                    MeshMaterial3d(cliff_moss_mat.clone()),
                    Transform::from_xyz(rx, top_y - body_h + body_h * 0.17, m(plat.max_z) + 0.72),
                ));
            }
            // Walkable top paving deck
            let deck_mat = if matches!(plat.style, FloorStyle::CeladonParlorTile) {
                cliff_celadon_mat.clone()
            } else {
                cliff_top_stone_mat.clone()
            };
            commands.spawn((
                Mesh3d(tiled_plane(
                    meshes,
                    w,
                    d,
                    (w / 3.0).max(1.0),
                    (d / 3.0).max(1.0),
                )),
                MeshMaterial3d(deck_mat),
                Transform::from_xyz(cx, top_y + 0.015, cz),
            ));
            // Carved stone Taoist cliff balustrade coping along outer east & west edges
            for side_x in [m(plat.min_x) + 0.25, m(plat.max_x) - 0.25] {
                commands.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(parapet_mat.clone()),
                    Transform::from_xyz(side_x, top_y + 0.46, cz).with_scale(Vec3::new(
                        0.32,
                        0.92,
                        d - 0.5,
                    )),
                ));
            }
            // Ceremonial engraved Taiji courtyard medallion on Wudang Tier 2 (`紫霄演武台`)
            if plat.id == 1 {
                commands.spawn((
                    Mesh3d(cyl_m.clone()),
                    MeshMaterial3d(taiji_ivory_mat.clone()),
                    Transform::from_xyz(cx, top_y + 0.03, cz).with_scale(Vec3::new(5.4, 0.04, 5.4)),
                ));
                commands.spawn((
                    Mesh3d(cyl_m.clone()),
                    MeshMaterial3d(taiji_jade_mat.clone()),
                    Transform::from_xyz(cx, top_y + 0.04, cz).with_scale(Vec3::new(4.8, 0.04, 4.8)),
                ));
                commands.spawn((
                    Mesh3d(cyl_m.clone()),
                    MeshMaterial3d(taiji_ivory_mat.clone()),
                    Transform::from_xyz(cx - 1.35, top_y + 0.055, cz)
                        .with_scale(Vec3::new(1.55, 0.04, 1.55)),
                ));
                commands.spawn((
                    Mesh3d(cyl_m.clone()),
                    MeshMaterial3d(cliff_granite_mat.clone()),
                    Transform::from_xyz(cx + 1.35, top_y + 0.055, cz)
                        .with_scale(Vec3::new(1.55, 0.04, 1.55)),
                ));
            }
            // M22 Stormveil-Inspired Northern Song Fortress Battlements (`听风悬城`) crenellated merlons & bastions!
            if plat.region == WorldRegionId::WindcliffCitadel && matches!(plat.id, 5 | 7 | 8) {
                let merlon_mat = cliff_granite_mat.clone();
                // Outer crenellations along west edge of West Battlement & Summit, east edge of East Battlement & Summit
                if matches!(plat.id, 5 | 8) {
                    let mx = m(plat.min_x) + 0.35;
                    let cnt = ((d / 2.2).floor() as i32).max(2);
                    for k in 0..cnt {
                        let mz =
                            m(plat.min_z) + 1.1 + k as f32 * (d - 2.2) / (cnt - 1).max(1) as f32;
                        commands.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(merlon_mat.clone()),
                            Transform::from_xyz(mx, top_y + 1.18, mz)
                                .with_scale(Vec3::new(0.44, 0.68, 0.96)),
                        ));
                    }
                }
                if matches!(plat.id, 7 | 8) {
                    let mx = m(plat.max_x) - 0.35;
                    let cnt = ((d / 2.2).floor() as i32).max(2);
                    for k in 0..cnt {
                        let mz =
                            m(plat.min_z) + 1.1 + k as f32 * (d - 2.2) / (cnt - 1).max(1) as f32;
                        commands.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(merlon_mat.clone()),
                            Transform::from_xyz(mx, top_y + 1.18, mz)
                                .with_scale(Vec3::new(0.44, 0.68, 0.96)),
                        ));
                    }
                }
                // Grand northern bastion merlons + crimson citadel pennants framing the `8.4 m` Summit Boss Arena!
                if plat.id == 8 {
                    let mz = m(plat.min_z) + 0.38;
                    let cnt = ((w / 2.4).floor() as i32).max(4);
                    for k in 0..cnt {
                        let mx =
                            m(plat.min_x) + 1.2 + k as f32 * (w - 2.4) / (cnt - 1).max(1) as f32;
                        commands.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(merlon_mat.clone()),
                            Transform::from_xyz(mx, top_y + 1.22, mz)
                                .with_scale(Vec3::new(1.08, 0.78, 0.48)),
                        ));
                    }
                    // Four corner stone bastion watch-turrets + towering war banners crowning `听风绝顶`!
                    for &(bx, bz) in &[
                        (m(plat.min_x) + 1.6, m(plat.min_z) + 1.6),
                        (m(plat.max_x) - 1.6, m(plat.min_z) + 1.6),
                        (m(plat.min_x) + 1.6, m(plat.max_z) - 1.6),
                        (m(plat.max_x) - 1.6, m(plat.max_z) - 1.6),
                    ] {
                        commands.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(merlon_mat.clone()),
                            Transform::from_xyz(bx, top_y + 1.35, bz)
                                .with_scale(Vec3::new(2.2, 2.7, 2.2)),
                        ));
                        commands.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(dark_timber_mat.clone()),
                            Transform::from_xyz(bx, top_y + 4.4, bz)
                                .with_scale(Vec3::new(0.08, 4.2, 0.08)),
                        ));
                        commands.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(sky_bridge_rail_mat.clone()),
                            Transform::from_xyz(bx + 0.52, top_y + 5.2, bz)
                                .with_scale(Vec3::new(1.05, 1.95, 0.06)),
                        ));
                    }
                    // Ceremonial engraved bronze-stone Boss Arena dueling circle on `听风绝顶 · 啸天校场`
                    commands.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(taiji_ivory_mat.clone()),
                        Transform::from_xyz(-124.0, top_y + 0.03, -139.0)
                            .with_scale(Vec3::new(9.6, 0.04, 9.6)),
                    ));
                    commands.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(cliff_granite_mat.clone()),
                        Transform::from_xyz(-124.0, top_y + 0.045, -139.0)
                            .with_scale(Vec3::new(8.4, 0.04, 8.4)),
                    ));
                    commands.spawn((
                        PointLight {
                            color: Color::srgb(1.0, 0.68, 0.34),
                            intensity: 880_000.0,
                            range: 34.0,
                            ..default()
                        },
                        Transform::from_xyz(-124.0, top_y + 5.2, -139.0),
                    ));
                }
            }
        } else {
            // Metropolitan Sky-Gallery Cornice Bridge (`御街飞桥檐廊`) spanning imperial avenue
            commands.spawn((
                Mesh3d(meshes.add(tiled_box_mesh(w, 0.34, d, 2.2))),
                MeshMaterial3d(mat_bridge_timber.clone()),
                Transform::from_xyz(cx, top_y - 0.16, cz),
            ));
            // Crimson timber structural piers flanking the avenue (clear 14m traffic arch underneath!)
            for px in [m(plat.min_x) + 0.45, m(plat.max_x) - 0.45] {
                for pz in [m(plat.min_z) + 0.35, m(plat.max_z) - 0.35] {
                    commands.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(crimson_col_mat.clone()),
                        Transform::from_xyz(px, top_y * 0.5, pz)
                            .with_scale(Vec3::new(0.26, top_y, 0.26)),
                    ));
                }
            }
            // Ornate vermilion Song timber balustrades along north & south bridge edges
            for pz in [m(plat.min_z) + 0.12, m(plat.max_z) - 0.12] {
                commands.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(sky_bridge_rail_mat.clone()),
                    Transform::from_xyz(cx, top_y + 0.52, pz).with_scale(Vec3::new(
                        w - 0.2,
                        0.12,
                        0.14,
                    )),
                ));
                let posts = ((w / 2.0).round() as i32).max(2);
                for k in 0..=posts {
                    let bx = m(plat.min_x) + (k as f32 / posts as f32) * w;
                    commands.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(dark_timber_mat.clone()),
                        Transform::from_xyz(bx, top_y + 0.28, pz)
                            .with_scale(Vec3::new(0.11, 0.56, 0.11)),
                    ));
                }
            }
            // Glowing crimson street lanterns hanging beneath the sky-bridge arch!
            for lx in [cx - 4.5, cx, cx + 4.5] {
                commands.spawn((
                    Mesh3d(sphere_m.clone()),
                    MeshMaterial3d(fire_core_mat.clone()),
                    Transform::from_xyz(lx, top_y - 0.62, cz)
                        .with_scale(Vec3::new(0.24, 0.34, 0.24)),
                ));
            }
        }
    }

    // Outdoor carved limestone mountain stairways (`scene.terrain_ramps`)
    for ramp in &scene.terrain_ramps {
        let x0 = m(ramp.min_x);
        let x1 = m(ramp.max_x);
        let z0 = m(ramp.min_z);
        let z1 = m(ramp.max_z);
        let y0 = m(ramp.base_y_mm);
        let y1 = m(ramp.top_y_mm);
        let w = (x1 - x0).max(0.6);
        let d = (z1 - z0).max(0.6);
        let steps = usize::from(ramp.step_count.max(6));
        for k in 0..steps {
            let frac = (k as f32 + 0.5) / steps as f32;
            let top_step_y = y0 + (y1 - y0) * frac;
            let step_col_h = (top_step_y - y0).max(0.25) + 0.35;
            let (tx, tz, sw, sd) = match ramp.ascend_axis {
                0 => (x0 + w * frac, (z0 + z1) * 0.5, w / steps as f32 + 0.08, d),
                1 => (x1 - w * frac, (z0 + z1) * 0.5, w / steps as f32 + 0.08, d),
                2 => ((x0 + x1) * 0.5, z0 + d * frac, w, d / steps as f32 + 0.08),
                _ => ((x0 + x1) * 0.5, z1 - d * frac, w, d / steps as f32 + 0.08),
            };
            commands.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(cliff_top_stone_mat.clone()),
                Transform::from_xyz(tx, top_step_y - step_col_h * 0.5, tz)
                    .with_scale(Vec3::new(sw, step_col_h, sd)),
            ));
        }
        // Flanking stone stair curbs + bronze-crowned post finials
        for side_x in [x0 - 0.24, x1 + 0.24] {
            let span_len = (d * d + (y1 - y0) * (y1 - y0)).sqrt();
            let pitch = (y1 - y0).atan2(d);
            let rot_x = if ramp.ascend_axis == 3 { pitch } else { -pitch };
            commands.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(parapet_mat.clone()),
                Transform::from_xyz(side_x, (y0 + y1) * 0.5 + 0.32, (z0 + z1) * 0.5)
                    .with_rotation(Quat::from_rotation_x(rot_x))
                    .with_scale(Vec3::new(0.42, 0.68, span_len)),
            ));
        }
    }

    // Alpine Wudang Cliff Waterfalls (`scene.waterfalls`) — proudly terraced with turquoise ribbon,
    // white cascading water-veil streaks, emerald plunge basin & animated splash mist
    let waterfall_sheet_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.24, 0.72, 0.82, 0.76),
        emissive: LinearRgba::new(0.26, 0.84, 1.04, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let waterfall_streak_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.90, 0.97, 1.0, 0.56),
        emissive: LinearRgba::new(0.85, 1.15, 1.25, 1.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let waterfall_foam_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.86, 0.95, 0.98, 0.68),
        emissive: LinearRgba::new(0.70, 0.98, 1.10, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let plunge_pool_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.14, 0.54, 0.64, 0.76),
        emissive: LinearRgba::new(0.08, 0.34, 0.44, 1.0),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.14,
        ..default()
    });
    for (idx, wf) in scene.waterfalls.iter().enumerate() {
        let wx = m(wf.x_mm);
        let wz = m(wf.z_mm) + 0.52;
        let y_top = m(wf.top_y_mm);
        let y_bot = m(wf.bottom_y_mm);
        let h = (y_top - y_bot).max(0.8);
        let w = m(wf.width_mm);
        commands.spawn((
            Mesh3d(cube_m.clone()),
            MeshMaterial3d(waterfall_sheet_mat.clone()),
            bevy::light::NotShadowCaster,
            Transform::from_xyz(wx, y_top + 0.04, wz - 0.68).with_scale(Vec3::new(w, 0.14, 1.55)),
        ));
        commands.spawn((
            Mesh3d(cube_m.clone()),
            MeshMaterial3d(waterfall_sheet_mat.clone()),
            bevy::light::NotShadowCaster,
            Transform::from_xyz(wx, y_bot + h * 0.5, wz)
                .with_rotation(Quat::from_rotation_x(-0.12))
                .with_scale(Vec3::new(w, h + 0.15, 0.24)),
        ));
        for s in -1..=1 {
            commands.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(waterfall_streak_mat.clone()),
                bevy::light::NotShadowCaster,
                Transform::from_xyz(wx + s as f32 * (w * 0.28), y_bot + h * 0.52, wz + 0.14)
                    .with_rotation(Quat::from_rotation_x(-0.12))
                    .with_scale(Vec3::new(w * 0.16, h * 0.94, 0.08)),
            ));
        }
        commands.spawn((
            Mesh3d(cyl_m.clone()),
            MeshMaterial3d(plunge_pool_mat.clone()),
            Transform::from_xyz(wx, y_bot + 0.05, wz + 0.85).with_scale(Vec3::new(
                w * 0.78,
                0.08,
                1.55,
            )),
        ));
        commands.spawn((
            WaterfallFoam {
                base_y: y_bot + 0.28,
                phase: idx as f32 * 1.9,
            },
            Mesh3d(sphere_m.clone()),
            MeshMaterial3d(waterfall_foam_mat.clone()),
            bevy::light::NotShadowCaster,
            Transform::from_xyz(wx, y_bot + 0.28, wz + 0.62).with_scale(Vec3::new(
                w * 0.68,
                0.42,
                0.96,
            )),
        ));
    }

    // Breakable High-Rise Carved Song Lattice Windows (`scene.breakable_windows`)
    let breakable_pane_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.lattice_window.clone()),
        base_color: Color::srgb(1.0, 0.92, 0.74),
        emissive: LinearRgba::new(2.35, 1.68, 0.52, 1.0),
        perceptual_roughness: 0.42,
        ..default()
    });
    for bw in &scene.breakable_windows {
        let wx = m(bw.x_mm);
        let wz = m(bw.z_mm);
        let wy = m(bw.base_y_mm) + m(bw.height_mm) * 0.52;
        let ww = m(bw.width_mm);
        let wh = m(bw.height_mm);
        let (sx, sz) = if bw.along_x { (ww, 0.24) } else { (0.24, ww) };
        // Permanent crimson lacquer outer window jamb frame (stays intact after shattering!)
        let mut frame = commands.spawn((Transform::from_xyz(wx, wy, wz), Visibility::Visible));
        frame.insert(CutawayGroup::front_wall(bw.building_id, bw.floor_level));
        frame.with_children(|p| {
            // Top lintel + bottom sill
            let (lsx, lsz) = if bw.along_x {
                (ww + 0.28, 0.38)
            } else {
                (0.38, ww + 0.28)
            };
            p.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(crimson_col_mat.clone()),
                Transform::from_xyz(0.0, wh * 0.5 + 0.08, 0.0)
                    .with_scale(Vec3::new(lsx, 0.16, lsz)),
            ));
            p.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(crimson_col_mat.clone()),
                Transform::from_xyz(0.0, -wh * 0.5 - 0.06, 0.0)
                    .with_scale(Vec3::new(lsx, 0.14, lsz)),
            ));
        });
        // Luminous golden carved-lattice pane that shatters & disappears on `轻功破窗`!
        commands.spawn((
            BreakableWindowVis {
                id: bw.id,
                building_id: bw.building_id,
                floor_level: bw.floor_level,
            },
            Mesh3d(cube_m.clone()),
            MeshMaterial3d(breakable_pane_mat.clone()),
            Transform::from_xyz(wx, wy, wz).with_scale(Vec3::new(sx, wh, sz)),
            Visibility::Visible,
        ));
    }

    // --- 18. Warm lantern & forge point lights (calibrated for physical EV100 exposure) ---
    for light in &scene.lights {
        let base_i = light.intensity * 3.6;
        commands.spawn((
            PointLight {
                color: Color::srgb(light.rgb[0], light.rgb[1], light.rgb[2]),
                intensity: base_i,
                range: light.range_m,
                ..default()
            },
            Transform::from_xyz(m(light.x_mm), m(light.y_mm), m(light.z_mm)),
            LanternPointLight {
                prop_idx: light.prop_id as usize,
                base_intensity: base_i,
            },
        ));
    }

    // --- 19. Ambient soaring white canal egrets (*白鹭*, sculpted swept-wing silhouettes) & fireflies ---
    let egret_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.92, 0.89),
        perceptual_roughness: 0.72,
        cull_mode: None,
        ..default()
    });
    let egret_body_m = meshes.add(build_egret_body_mesh());
    let egret_wing_l = meshes.add(build_egret_wing_mesh(-1.0));
    let egret_wing_r = meshes.add(build_egret_wing_mesh(1.0));
    for i in 0..12 {
        let phase = i as f32 * 0.92;
        let center = match i % 3 {
            0 => Vec2::new(-2.0, 15.6),
            1 => Vec2::new(19.5, 33.5),
            _ => Vec2::new(-26.0, 22.0),
        };
        commands
            .spawn((
                SoaringEgret {
                    center,
                    rx: 13.0 + (i % 4) as f32 * 4.5,
                    rz: 7.5 + (i % 3) as f32 * 3.0,
                    height: 8.2 + (i % 4) as f32 * 1.4,
                    speed: 0.28 + (i % 3) as f32 * 0.06,
                    phase,
                },
                Transform::from_xyz(center.x, 9.0, center.y),
                Visibility::Visible,
            ))
            .with_children(|b| {
                b.spawn((
                    Mesh3d(egret_body_m.clone()),
                    MeshMaterial3d(egret_mat.clone()),
                ));
                b.spawn((
                    EgretWing { side: -1.0, phase },
                    Mesh3d(egret_wing_l.clone()),
                    MeshMaterial3d(egret_mat.clone()),
                    Transform::from_xyz(0.02, 0.02, -0.02),
                ));
                b.spawn((
                    EgretWing { side: 1.0, phase },
                    Mesh3d(egret_wing_r.clone()),
                    MeshMaterial3d(egret_mat.clone()),
                    Transform::from_xyz(0.02, 0.02, 0.02),
                ));
            });
    }
    let firefly_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.92, 0.42),
        emissive: LinearRgba::new(16.0, 12.2, 2.8, 1.0),
        unlit: true,
        ..default()
    });
    for i in 0..64 {
        let fi = i as f32;
        let base = match i % 4 {
            0 => Vec3::new(
                10.5 + (fi * 3.7).rem_euclid(19.0),
                1.15 + (fi * 0.41).fract() * 1.4,
                24.5 + (fi * 5.3).rem_euclid(16.0),
            ),
            1 => Vec3::new(
                -28.0 + (fi * 4.1).rem_euclid(14.0),
                1.25 + (fi * 0.37).fract() * 1.8,
                -14.0 + (fi * 3.9).rem_euclid(14.0),
            ),
            2 => Vec3::new(
                44.0 + (fi * 4.7).rem_euclid(26.0),
                1.05 + (fi * 0.49).fract() * 1.3,
                18.2 + (fi * 3.1).rem_euclid(9.5),
            ),
            _ => Vec3::new(
                -24.0 + (fi * 7.1).rem_euclid(56.0),
                0.85 + (fi * 0.53).fract() * 1.2,
                11.4 + if i % 2 == 0 { 0.0 } else { 8.4 },
            ),
        };
        commands.spawn((
            FireflyMote {
                base,
                phase: fi * 1.37,
            },
            Mesh3d(sphere_m.clone()),
            MeshMaterial3d(firefly_mat.clone()),
            Transform::from_translation(base).with_scale(Vec3::splat(0.068)),
        ));
    }

    // --- 20. M18 Rising Hearth/Smithy Chimney Smoke Wisps & Drifting Autumn Maple/Blossom Petals ---
    let smoke_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.84, 0.80, 0.74, 0.24),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    for &(sx, sy, sz, rise) in &[
        (38.0, 4.9, -9.8, 3.6f32),  // `玄铁打铁铺` brick furnace chimney
        (-8.6, 7.6, -11.4, 3.2f32), // `清河酒楼` kitchen hearth
        (30.4, 4.4, -9.6, 2.8f32),  // `回春堂药坊` herbal decoction stove
    ] {
        for k in 0..6 {
            commands.spawn((
                ChimneySmokeWisp {
                    origin: Vec3::new(sx, sy, sz),
                    phase: k as f32 / 6.0,
                    rise_m: rise,
                    speed: 0.22 + (k % 3) as f32 * 0.03,
                },
                Mesh3d(sphere_m.clone()),
                MeshMaterial3d(smoke_mat.clone()),
                bevy::light::NotShadowCaster,
                Transform::from_xyz(sx, sy, sz).with_scale(Vec3::splat(0.32)),
            ));
        }
    }
    let maple_petal_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.28, 0.16),
        perceptual_roughness: 0.65,
        cull_mode: None,
        ..default()
    });
    let blossom_petal_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.78, 0.82),
        perceptual_roughness: 0.60,
        cull_mode: None,
        ..default()
    });
    for i in 0..36 {
        let fi = i as f32;
        let center = match i % 3 {
            0 => Vec3::new(
                12.0 + (fi * 3.9).rem_euclid(16.0),
                4.8,
                26.0 + (fi * 5.7).rem_euclid(26.0),
            ), // Qixia Garden & Academy forecourt
            1 => Vec3::new(
                -30.0 + (fi * 4.3).rem_euclid(14.0),
                4.6,
                -15.0 + (fi * 3.7).rem_euclid(12.0),
            ), // West Mountain Herb Valley
            _ => Vec3::new(
                45.0 + (fi * 4.9).rem_euclid(22.0),
                4.2,
                21.0 + (fi * 3.1).rem_euclid(8.0),
            ), // South Fishery promenade
        };
        let pmat = if i % 2 == 0 {
            maple_petal_mat.clone()
        } else {
            blossom_petal_mat.clone()
        };
        commands.spawn((
            DriftingPetal {
                center,
                phase: fi * 0.77,
                span: 3.4 + (i % 4) as f32 * 0.6,
            },
            Mesh3d(cube_m.clone()),
            MeshMaterial3d(pmat),
            bevy::light::NotShadowCaster,
            Transform::from_translation(center).with_scale(Vec3::new(0.11, 0.015, 0.07)),
        ));
    }
}

fn tiled_plane(meshes: &mut Assets<Mesh>, w: f32, d: f32, rep_u: f32, rep_v: f32) -> Handle<Mesh> {
    let mut mesh = Plane3d::default().mesh().size(w, d).build();
    if let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
    {
        for uv in uvs {
            uv[0] *= rep_u;
            uv[1] *= rep_v;
        }
    }
    meshes.add(with_tangents(mesh))
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn sync_settlement_state(
    sim_res: Res<crate::SimRes>,
    water_handles: Res<WaterHandles>,
    mut water_mats: ResMut<Assets<SongWaterMaterial>>,
    mut cutaways: Query<
        (&CutawayGroup, &mut Visibility),
        (Without<PropIntactRoot>, Without<PropRemnantRoot>),
    >,
    mut intact_q: Query<
        (&PropIntactRoot, &mut Visibility, &mut Transform),
        (
            Without<PropRemnantRoot>,
            Without<BannerFlutter>,
            Without<BoatBob>,
            Without<SoaringEgret>,
            Without<EgretWing>,
            Without<FireflyMote>,
            Without<BrazierFlame>,
        ),
    >,
    mut remnant_q: Query<(&PropRemnantRoot, &mut Visibility), Without<PropIntactRoot>>,
    mut lights_q: Query<(&LanternPointLight, &mut PointLight)>,
    mut banners_q: Query<
        (&BannerFlutter, &mut Transform),
        (
            Without<PropIntactRoot>,
            Without<BoatBob>,
            Without<SoaringEgret>,
            Without<EgretWing>,
            Without<FireflyMote>,
            Without<BrazierFlame>,
        ),
    >,
    mut boats_q: Query<
        (&BoatBob, &mut Transform),
        (
            Without<PropIntactRoot>,
            Without<BannerFlutter>,
            Without<SoaringEgret>,
            Without<EgretWing>,
            Without<FireflyMote>,
            Without<BrazierFlame>,
        ),
    >,
    mut egrets_q: Query<
        (&SoaringEgret, &mut Transform),
        (
            Without<PropIntactRoot>,
            Without<BannerFlutter>,
            Without<BoatBob>,
            Without<EgretWing>,
            Without<FireflyMote>,
            Without<BrazierFlame>,
        ),
    >,
    mut wings_q: Query<
        (&EgretWing, &mut Transform),
        (
            Without<PropIntactRoot>,
            Without<BannerFlutter>,
            Without<BoatBob>,
            Without<SoaringEgret>,
            Without<FireflyMote>,
            Without<BrazierFlame>,
        ),
    >,
    mut flies_q: Query<
        (&FireflyMote, &mut Transform),
        (
            Without<PropIntactRoot>,
            Without<BannerFlutter>,
            Without<BoatBob>,
            Without<SoaringEgret>,
            Without<EgretWing>,
            Without<BrazierFlame>,
        ),
    >,
    mut flames_q: Query<
        (&BrazierFlame, &mut Transform),
        (
            Without<PropIntactRoot>,
            Without<BannerFlutter>,
            Without<BoatBob>,
            Without<SoaringEgret>,
            Without<EgretWing>,
            Without<FireflyMote>,
        ),
    >,
) {
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    for h in &water_handles.0 {
        if let Some(mut wm) = water_mats.get_mut(h) {
            wm.extension.water.bounds_z.w = t;
        }
    }

    let active_b = sim.player.active_building;
    let p_floor = sim.player.floor_level;
    for (group, mut vis) in &mut cutaways {
        *vis = if group.is_hidden(active_b, p_floor) {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    for (tag, mut vis, mut tf) in &mut intact_q {
        let prop = &sim.scene.props[tag.prop_idx];
        let hide_cutaway_prop = matches!(prop.kind, PropKind::HangingLantern | PropKind::DoorLeaf)
            && prop.building_id.is_some()
            && prop.building_id == active_b
            && prop.floor_level == p_floor;
        let hide_upper_prop =
            prop.floor_level > 0 && (active_b != prop.building_id || p_floor < prop.floor_level);
        *vis = if prop.is_destroyed || hide_cutaway_prop || hide_upper_prop {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        if !prop.is_destroyed {
            let jitter = if prop.hit_flash > 0 {
                ((sim.tick as i32 % 2) * 2 - 1) as f32 * 0.09
            } else {
                0.0
            };
            tf.translation.x = m(prop.x_mm) + jitter;
            tf.translation.z = m(prop.z_mm) - jitter * 0.6;
        }
    }
    for (tag, mut vis) in &mut remnant_q {
        let prop = &sim.scene.props[tag.prop_idx];
        let hide_upper =
            prop.floor_level > 0 && (active_b != prop.building_id || p_floor < prop.floor_level);
        *vis = if prop.is_destroyed && !hide_upper {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (lp, mut light) in &mut lights_q {
        if sim.scene.props[lp.prop_idx].is_destroyed {
            light.intensity = 0.0;
        } else {
            light.intensity =
                lp.base_intensity * (1.0 + (t * 7.3 + lp.prop_idx as f32 * 1.9).sin() * 0.09);
        }
    }
    for (b, mut tf) in &mut banners_q {
        let sway = (t * 3.6 + b.phase).sin();
        tf.translation.x = b.base_x + sway * 0.08;
        tf.rotation = Quat::from_rotation_z(sway * 0.12);
    }
    for (boat, mut tf) in &mut boats_q {
        tf.translation.y = boat.base_y + (t * 1.85 + boat.phase).sin() * 0.055;
        tf.rotation = boat.base_rot
            * Quat::from_euler(
                EulerRot::XYZ,
                (t * 1.45 + boat.phase).sin() * 0.04,
                0.0,
                (t * 1.15 + boat.phase).cos() * 0.025,
            );
    }
    for (eg, mut tf) in &mut egrets_q {
        let a = t * eg.speed + eg.phase;
        let x = eg.center.x + a.cos() * eg.rx;
        let z = eg.center.y + a.sin() * eg.rz;
        let vx = -a.sin() * eg.rx;
        let vz = a.cos() * eg.rz;
        tf.translation = Vec3::new(x, eg.height + (t * 1.6 + eg.phase).sin() * 0.45, z);
        tf.rotation = Quat::from_rotation_y(-vz.atan2(vx)) * Quat::from_rotation_x(-0.18);
    }
    for (w, mut tf) in &mut wings_q {
        let flap = (t * 6.4 + w.phase).sin() * 0.42 * w.side;
        tf.rotation = Quat::from_rotation_x(flap);
    }
    for (ff, mut tf) in &mut flies_q {
        tf.translation = ff.base
            + Vec3::new(
                (t * 1.7 + ff.phase).sin() * 0.65,
                (t * 2.6 + ff.phase * 1.3).cos() * 0.36,
                (t * 1.3 + ff.phase * 0.7).cos() * 0.65,
            );
        let pulse = 0.045 + ((t * 5.2 + ff.phase).sin() * 0.5 + 0.5) * 0.055;
        tf.scale = Vec3::splat(pulse);
    }
    for (fl, mut tf) in &mut flames_q {
        let lick = (t * 11.4 + fl.phase).sin() * 0.24 + (t * 17.8 + fl.phase * 1.7).cos() * 0.11;
        let sway = (t * 8.2 + fl.phase).cos() * 0.14;
        let sy = (1.0 + lick).clamp(0.68, 1.42);
        tf.scale = Vec3::new(
            fl.base_scale.x * (1.0 - lick * 0.26),
            fl.base_scale.y * sy,
            fl.base_scale.z * (1.0 + lick * 0.18),
        );
        tf.translation.y = fl.base_y + (sy - 1.0) * fl.base_scale.y * 0.45;
        tf.rotation = Quat::from_euler(EulerRot::XYZ, sway * 0.6, t * 2.2 + fl.phase, sway);
    }
}

pub fn spawn_m3_cruising_boats(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    boats: &[jianghu_sim::SimBoat],
) {
    let wake_mesh = meshes.add(crate::actors::build_ring_mesh(0.76, 1.0, 24));
    let wake_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.84, 0.94, 0.96, 0.34),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        depth_bias: 2.0,
        ..default()
    });
    for (idx, b) in boats.iter().enumerate() {
        let model = if b.is_barge {
            tex.glb_grain_barge.clone()
        } else {
            tex.glb_sampan_boat.clone()
        };
        let prow_x = if b.is_barge { 3.06 } else { 2.66 };
        commands
            .spawn((
                CruisingBoatVis { idx },
                Transform::from_xyz(m(b.x_mm), -0.18, m(b.z_mm))
                    .with_rotation(yaw_to_quat(b.yaw_u16)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn(WorldAssetRoot(model));
                // M18 trailing expanding canal water wake ripples behind stern
                for k in 0..2 {
                    p.spawn((
                        BoatWakeRing {
                            phase: idx as f32 * 0.37 + k as f32 * 0.5,
                        },
                        Mesh3d(wake_mesh.clone()),
                        MeshMaterial3d(wake_mat.clone()),
                        bevy::light::NotShadowCaster,
                        Transform::from_xyz(-2.6, 0.24, 0.0).with_scale(Vec3::new(0.8, 1.0, 0.55)),
                    ));
                }
                if idx < 3 {
                    p.spawn((
                        PointLight {
                            color: Color::srgb(1.0, 0.66, 0.22),
                            intensity: 18_000.0,
                            range: 10.5,
                            ..default()
                        },
                        Transform::from_xyz(prow_x, 1.24, 0.0),
                        DuskLampLight {
                            base_intensity: 68_000.0,
                            phase: idx as f32 * 2.3,
                        },
                    ));
                }
            });
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_m3_atmosphere_and_traffic(
    sim_res: Res<crate::SimRes>,
    tod: Res<TimeOfDay>,
    atmo: Res<AtmosphereHandles>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), With<SunLight>>,
    mut cam_fx_q: Query<
        (
            &mut Bloom,
            &mut Exposure,
            &mut AtmosphereEnvironmentMapLight,
            &mut DistanceFog,
        ),
        With<Camera3d>,
    >,
    mut dusk_lights_q: Query<(&DuskLampLight, &mut PointLight)>,
    mut cruise_q: Query<(&CruisingBoatVis, &mut Transform), Without<SunLight>>,
) {
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    let p = tod.phase.clamp(0.0, 1.0);

    // Physical 3-stop Northern Song atmosphere curve: sunlit afternoon (0.0) -> amber sunset (0.55) -> indigo lantern dusk (1.0)
    let sunset = (1.0 - ((p - 0.52) / 0.48).abs()).clamp(0.0, 1.0);
    let dusk_sq = p * p;

    clear.0 = Color::srgb(
        (0.46 + sunset * 0.24 - dusk_sq * 0.41).clamp(0.02, 1.0),
        (0.58 - sunset * 0.14 - dusk_sq * 0.49).clamp(0.03, 1.0),
        (0.70 - sunset * 0.30 - dusk_sq * 0.50).clamp(0.06, 1.0),
    );
    let reg_tint = sim.active_region.atmosphere_tint_rgb();
    ambient.color = Color::srgb(
        ((0.74 + sunset * 0.24 - dusk_sq * 0.36) * reg_tint[0]).clamp(0.05, 1.0),
        ((0.84 - sunset * 0.10 - dusk_sq * 0.34) * reg_tint[1]).clamp(0.05, 1.0),
        ((0.96 - sunset * 0.28 - dusk_sq * 0.04) * reg_tint[2]).clamp(0.05, 1.0),
    );
    ambient.brightness = 165.0 * (1.0 - p * 0.42);

    if let Ok((mut sun, mut stf)) = sun_q.single_mut() {
        sun.color = Color::srgb(
            1.0 - dusk_sq * 0.42,
            0.94 - sunset * 0.22 - dusk_sq * 0.24,
            0.82 - sunset * 0.40 + dusk_sq * 0.16,
        );
        sun.illuminance = 50_000.0 * (1.0 - p).powf(1.38) + 2_200.0 * p;
        let elev = 46.0 - p * 22.0;
        let yaw = p * 0.65;
        let pos = Quat::from_rotation_y(yaw) * Vec3::new(34.0, elev, 22.0);
        *stf = Transform::from_translation(pos).looking_at(Vec3::ZERO, Vec3::Y);
    }
    if let Ok((mut bloom, mut exposure, mut env_ibl, mut fog)) = cam_fx_q.single_mut() {
        exposure.ev100 = 12.15 - p * 2.50;
        env_ibl.intensity = 1.02 * (1.0 - p * 0.84);
        bloom.intensity = 0.09 + p * 0.21;
        fog.color = Color::srgba(
            (0.68 + sunset * 0.16 - dusk_sq * 0.60).clamp(0.04, 1.0),
            (0.77 - sunset * 0.15 - dusk_sq * 0.65).clamp(0.06, 1.0),
            (0.85 - sunset * 0.38 - dusk_sq * 0.64).clamp(0.10, 1.0),
            1.0,
        );
        fog.directional_light_color = Color::srgba(
            1.0 - dusk_sq * 0.45,
            0.92 - sunset * 0.20 - dusk_sq * 0.30,
            0.78 - sunset * 0.36 + dusk_sq * 0.14,
            0.35 * (1.0 - dusk_sq * 0.6),
        );
    }
    if let Some(mut wm) = std_mats.get_mut(&atmo.window_mat) {
        let boost = 1.5 + sunset * 3.6 + dusk_sq * 9.5;
        wm.emissive = LinearRgba::new(0.68 * boost, 0.43 * boost, 0.15 * boost, 1.0);
    }
    let lamp_mul = (0.34 + sunset * 1.9 + dusk_sq * 4.4) * 2.75;
    for (dl, mut pl) in &mut dusk_lights_q {
        let flicker = 1.0 + (t * 6.1 + dl.phase).sin() * 0.08;
        pl.intensity = dl.base_intensity * lamp_mul * flicker;
    }
    for (cb, mut tf) in &mut cruise_q {
        let Some(b) = sim.cruising_boats.get(cb.idx) else {
            continue;
        };
        let ph = (f32::from(b.phase_u16) / 65_536.0) * TAU;
        tf.translation = Vec3::new(m(b.x_mm), -0.18 + ph.sin() * 0.045, m(b.z_mm));
        tf.rotation = yaw_to_quat(b.yaw_u16)
            * Quat::from_euler(
                EulerRot::XYZ,
                (ph * 0.85).sin() * 0.032,
                0.0,
                (ph * 0.62).cos() * 0.02,
            );
    }
}

pub fn sync_resource_nodes(
    sim_res: Res<crate::SimRes>,
    mut q: Query<(&ResourceNodeVis, &mut Visibility, &mut Transform)>,
) {
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    for (rv, mut vis, mut tf) in &mut q {
        let harvested = sim.node_harvested.get(rv.idx).copied().unwrap_or(true);
        if harvested {
            *vis = Visibility::Hidden;
        } else {
            *vis = Visibility::Visible;
            tf.translation.y = rv.base_y + (t * 2.4 + rv.idx as f32 * 0.9).sin() * 0.035;
        }
    }
}

pub fn sync_clue_nodes(
    sim_res: Res<crate::SimRes>,
    mut q: Query<(&ClueNodeVis, &mut Visibility, &mut Transform)>,
) {
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    for (cv, mut vis, mut tf) in &mut q {
        let inspected = (sim.hero_build.pantry.clues_found & (1u8 << cv.id)) != 0;
        let occluded = cv.building_id.is_some_and(|bid| {
            sim.player.active_building != Some(bid) || sim.player.floor_level != cv.floor_level
        });
        if inspected || occluded {
            *vis = Visibility::Hidden;
        } else {
            *vis = Visibility::Visible;
            tf.translation.y = cv.base_y + (t * 2.8 + f32::from(cv.id) * 1.1).sin() * 0.04;
            tf.rotation = Quat::from_rotation_y(t * 0.65);
        }
    }
}

/// Animates M18 atmospheric world life: rising hearth chimney smoke, drifting petals & barge wakes.
#[allow(clippy::type_complexity)]
pub fn sync_m18_ambient_vfx(
    sim_res: Res<crate::SimRes>,
    mut smoke_q: Query<
        (&ChimneySmokeWisp, &mut Transform),
        (Without<DriftingPetal>, Without<BoatWakeRing>),
    >,
    mut petal_q: Query<
        (&DriftingPetal, &mut Transform),
        (Without<ChimneySmokeWisp>, Without<BoatWakeRing>),
    >,
    mut wake_q: Query<
        (&BoatWakeRing, &mut Transform),
        (Without<ChimneySmokeWisp>, Without<DriftingPetal>),
    >,
) {
    let t = sim_res.0.tick as f32 / 60.0;
    for (sm, mut tf) in &mut smoke_q {
        let u = (t * sm.speed + sm.phase).fract();
        let drift_x = u * 1.15 + (t * 1.4 + sm.phase * TAU).sin() * 0.24 * u;
        let drift_z = (t * 1.1 + sm.phase * TAU).cos() * 0.22 * u;
        tf.translation = sm.origin + Vec3::new(drift_x, u * sm.rise_m, drift_z);
        let bell = (u * std::f32::consts::PI).sin();
        let sc = 0.24 + u * 0.68 * bell.max(0.25);
        tf.scale = Vec3::new(sc, sc * 0.72, sc);
    }
    for (pt, mut tf) in &mut petal_q {
        let u = (t * 0.14 + pt.phase).fract();
        let y = pt.center.y * (1.0 - u) + 0.18;
        let sway_x = (t * 1.6 + pt.phase * 3.1).sin() * pt.span * 0.45 + u * 1.4;
        let sway_z = (t * 1.2 + pt.phase * 2.3).cos() * pt.span * 0.35;
        tf.translation = Vec3::new(pt.center.x + sway_x, y, pt.center.z + sway_z);
        tf.rotation = Quat::from_euler(
            EulerRot::YXZ,
            t * 2.2 + pt.phase,
            (t * 3.1 + pt.phase).sin() * 0.8,
            (t * 2.6 + pt.phase).cos() * 0.6,
        );
    }
    for (wk, mut tf) in &mut wake_q {
        let u = (t * 0.65 + wk.phase).fract();
        tf.translation.x = -2.2 - u * 2.4;
        tf.translation.y = 0.22;
        let sx = 0.65 + u * 1.65;
        let sz = 0.45 + u * 1.15;
        tf.scale = Vec3::new(sx, 1.0, sz);
    }
}

/// Synchronizes M20 breakable high-rise windows (hiding shattered panes or active cutaway facades)
/// and pulses Wudang alpine waterfall splash foam clouds.
#[allow(clippy::type_complexity)]
pub fn sync_m20_world_dynamics(
    sim_res: Res<crate::SimRes>,
    mut win_q: Query<(&BreakableWindowVis, &mut Visibility), Without<WaterfallFoam>>,
    mut foam_q: Query<(&WaterfallFoam, &mut Transform), Without<BreakableWindowVis>>,
) {
    let sim = &sim_res.0;
    let active_b = sim.player.active_building;
    let p_floor = sim.player.floor_level;
    for (bwv, mut vis) in &mut win_q {
        let broken = sim
            .scene
            .breakable_windows
            .iter()
            .find(|w| w.id == bwv.id)
            .is_none_or(|w| w.is_broken);
        let cutaway_hidden = active_b == Some(bwv.building_id) && p_floor <= bwv.floor_level;
        *vis = if broken || cutaway_hidden {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    let t = sim.tick as f32 / 60.0;
    for (wf, mut tf) in &mut foam_q {
        let pulse = 1.0 + (t * 6.4 + wf.phase).sin() * 0.14;
        tf.translation.y = wf.base_y + (t * 4.8 + wf.phase).cos() * 0.07;
        tf.scale.y = 0.36 * pulse;
    }
}
