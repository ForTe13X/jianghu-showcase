//! Spawns the expanded 7-district Northern Song cutaway world backed by synced 1024×1024 Zstd
//! KTX2 PBR material triples, 12 headless Blender-baked GLB models, animated `song_water.wesl`
//! canal and lotus pond shaders, octagonal gazebos, 3-storey watchtower, crop terraces, undulating
//! terrain knolls, 5-species mixed forest, 360+ groundcover tufts, soaring egrets, and fireflies.

mod floors;
pub(crate) mod hongqiao;
mod mist;
mod prop_pose;
mod walls;

use crate::{
    botaniq_flora::{
        BotaniqWindTree, PendingWindFoliage, WindFoliageSlot,
        grass_lawn::{
            GRASS_ALPHA_CUTOFF, build_curved_single_tuft_mesh, build_curved_wildflower_spray_mesh,
            grass_visibility_range,
        },
    },
    foliage_arch::{
        TREE_SILHOUETTE_VARIANTS, build_bamboo_spray_card, build_botanical_tree_meshes_variant,
        build_curved_oct_roof_mesh, build_egret_body_mesh, build_egret_wing_mesh,
        spawn_ceremonial_medallions, spawn_curated_interior_dressing, spawn_curved_song_roof,
        spawn_outer_canal_splines, spawn_weathering_decals, tiled_box_mesh, with_tangents,
    },
    textures::{
        GeoTerrainExt, GeoTerrainMaterial, GeoTerrainParams, ProceduralTextures,
        SongLatticeWindowExt, SongLatticeWindowMaterial, SongWaterExt, SongWaterMaterial,
        SongWaterParams, SongWeatheredFacadeExt, SongWeatheredFacadeMaterial,
        SongWeatheredFacadeParams, SongWetPavementMaterial, SongWindowParams,
    },
};
use bevy::{
    asset::RenderAssetUsages,
    camera::Exposure,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    light::{AtmosphereEnvironmentMapLight, FogVolume},
    mesh::{Indices, PrimitiveTopology},
    pbr::{DistanceFog, ExtendedMaterial},
    post_process::{
        bloom::Bloom,
        dof::{DepthOfField, DepthOfFieldMode},
        effect_stack::Vignette,
    },
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use jianghu_world::qinghe::layout;
use jianghu_world::{
    BuildingId, CropStyle, FloorStyle, GEO_MAX_X_M, GEO_MAX_Z_M, GEO_MIN_X_M, GEO_MIN_Z_M,
    GEO_OASIS_CX_M, GEO_OASIS_CZ_M, GEO_OASIS_WATER_Y_M, GEO_RIVER_WATER_Y_M, GeoBiome,
    GeoTerrainField, GroundCoverKind, PropKind, SettlementScene, TreeKind, WorldRegionId,
    river_center_z, river_half_width,
};
use std::f32::consts::TAU;
mod awning;
mod cart;
mod market;
mod sky;
#[path = "world_street_props.rs"]
pub(crate) mod world_street_props;
pub(crate) use sky::sync_festival_sky_lanterns;

/// Gossamer mountain cloud-mist material alphas (`[gold_top, amber_mid, chasm_mist]`) for Emei &
/// Huashan so horizontal valley vistas read as delicate ink-wash mist rather than solid spheres (`V6c`).
pub const EMEI_CLOUD_PUFF_ALPHAS: [f32; 3] = [0.26, 0.24, 0.22];
/// Vertical elevation lift (`+4.0 m`) raising Emei/Huashan cloud ribbons above Suzhou sightlines (`V6c`).
pub const EMEI_CLOUD_PUFF_Y_LIFT_M: f32 = 4.0;
/// Vertical squash factor flattening spherical cloud puffs into layered Song mountain mist strata (`V6c`).
pub const EMEI_CLOUD_PUFF_Y_FLATTEN: f32 = 0.45;

/// Wave-14 (`M122`, `tour_15/16`): Deepened cool cavern slate `ClearColor` RGB restoring
/// dramatic torchlit chiaroscuro (`mean_luma ~60`) while keeping `SHADOW_CRUSH < 2%`.
pub const SUBTERRANEAN_CRYPT_CLEAR_RGB: [f32; 3] = [0.08, 0.10, 0.13];
/// Wave-14 (`M122`, `tour_15/16`): Calibrated subterranean ambient fill brightness (cd/m^2).
pub const SUBTERRANEAN_CRYPT_AMBIENT_BRIGHTNESS: f32 = 520.0;
/// Wave-14 (`M122`, `tour_15/16`): Restrained subterranean directional rim illuminance (lux).
pub const SUBTERRANEAN_CRYPT_SUN_ILLUMINANCE: f32 = 7_200.0;
/// Wave-14 (`M122`, `tour_15/16`): Restrained subterranean IBL intensity for chiaroscuro depth.
pub const SUBTERRANEAN_CRYPT_IBL_INTENSITY: f32 = 0.88;
/// Wave-19 Pass #2 (`W19-P2A`, `#1162 P0-1`): Pure-Lambertian-diffuse outdoor daylight
/// `GlobalAmbientLight` brightness (`1_160.0`, lifted from R1 `620.0`, still below M126 `1_400.0`).
/// Because Bevy `GlobalAmbientLight` is 100% diffuse with zero specular contribution, this restores
/// luminous Song shadow/interior legibility and cool sky balance without returning rubber glare.
pub const DAYLIGHT_GLOBAL_AMBIENT_BRIGHTNESS: f32 = 1_160.0;
/// Wave-19 Pass #2 (`W19-P2A`, `#1162 P0-1`): Calibrated outdoor daylight
/// `AtmosphereEnvironmentMapLight` IBL intensity (`1.58`, balanced between R1 `1.15` and M126
/// `2.34`) providing rich atmospheric fill while staying ~44% below M126 sky specular washout.
pub const DAYLIGHT_SKY_IBL_INTENSITY: f32 = 1.58;
/// Wave-19 Pass #2 (`W19-P2A`, `#1162 P0-1`): Pure-Lambertian diffuse indoor ArchViz bounce lift
/// for ordinary non-tavern Song rooms (`LivingDay` residences, `HorizonOdyssey` tower rooms) where
/// direct sunlight is occluded by roofs/walls and lower IBL would otherwise crush shadow corners.
pub const INDOOR_ARCHVIZ_AMBIENT_LIFT: f32 = 220.0;
/// Wave-19 Pass #2 (`W19-P2A`, `#1162 P0-2`): Calm matte fired-clay roof albedo tint scale
/// (trimmed from `1.24..1.32 -> 1.04`) so sunlit Song barrel-tile roofs never blow out in morning sun.
pub const CLAY_ROOF_TINT_MULTIPLIER: f32 = 1.04;
/// Wave-19 Pass #2 (`W19-P2A`, `#1162 P0-2`): Matte fired-clay roof dielectric reflectance (`0.12`,
/// Bevy `f90 ~ 0.11`) eliminating grazing sky/sun mirror glare on curved `living_05` tiles.
pub const CLAY_ROOF_REFLECTANCE: f32 = 0.12;
/// Wave-14 (`M122`, `sota_vfx_16`): Flush `-X` plane (m) of Song timber wainscoting/mullions
/// dressing the solid east partition wall (`x = 0.38..0.62, z = -12.2..-8.2`) in `清河酒楼 1F`.
pub(crate) const TAVERN_1F_EAST_PARTITION_DRESSING_X_M: f32 = 0.35;
/// Wave-14 (`M122`, `sota_vfx_16`): Center `(x, z)` (m) of the woven Northern Song brocade grand-aisle
/// runner inside `清河酒楼 1F 大堂` (clear of crane rug at `(-5.6, -6.1)` & east tables at `x = -2.2`).
pub(crate) const TAVERN_1F_AISLE_RUNNER_XZ: (f32, f32) = (-3.55, -4.20);

/// Wave-13 (`M121`, `tour_07.png` D2): Minimum horizontal clearance (m) between any rendered
/// `SettlementScene::trees` trunk and an exterior market `StallDef` or ground-level craft/market
/// `PropDef` (e.g., Suzhou's `(-21.0, 160.0)` crimson Song maple colliding at `0.63 m` with
/// `PropKind::SilkLoom` at `(-21.6, 159.8)`).
pub(crate) const SCENE_TREE_OBSTACLE_CLEARANCE_M: f32 = 1.85;

#[inline]
fn is_paved_plaza_tree_well_floor(style: FloorStyle) -> bool {
    matches!(
        style,
        FloorStyle::FlagstoneStreet
            | FloorStyle::CourtyardStone
            | FloorStyle::ClaySettsLane
            | FloorStyle::QuarryHallStone
            | FloorStyle::FortressAshlar
            | FloorStyle::MossyPlazaFlagstone
    )
}

/// Returns `true` when world `(tx, tz)` collides with any `StallDef`, ground-level exterior
/// craft/market `PropDef`, or `BuildingDef` inside `scene`.
#[must_use]
pub(crate) fn scene_tree_collides_obstacle(scene: &SettlementScene, tx: f32, tz: f32) -> bool {
    for st in &scene.stalls {
        let sx = m(st.x_mm);
        let sz = m(st.z_mm);
        let hw = m(st.half_w_mm).max(0.8) + SCENE_TREE_OBSTACLE_CLEARANCE_M;
        let hd = m(st.half_d_mm).max(0.8) + SCENE_TREE_OBSTACLE_CLEARANCE_M;
        if (tx - sx).abs() < hw && (tz - sz).abs() < hd {
            return true;
        }
    }
    for p in &scene.props {
        if p.is_destroyed || p.building_id.is_some() || p.floor_level != 0 {
            continue;
        }
        if matches!(p.kind, PropKind::FruitOrchardTree) {
            continue;
        }
        let px = m(p.x_mm);
        let pz = m(p.z_mm);
        let min_r = (m(p.kind.radius_mm()).max(0.75) + 1.05).max(SCENE_TREE_OBSTACLE_CLEARANCE_M);
        let dx = tx - px;
        let dz = tz - pz;
        if dx * dx + dz * dz < min_r * min_r {
            return true;
        }
    }
    // Water channel, pond, creek, bridge & pier exclusion so relocated trees never hop into water!
    if tx.abs() <= 125.0 && tz >= m(scene.canal_min_z) - 1.0 && tz <= m(scene.canal_max_z) + 1.0 {
        return true;
    }
    if tx >= m(scene.pond.min_x) - 1.0
        && tx <= m(scene.pond.max_x) + 1.0
        && tz >= m(scene.pond.min_z) - 1.0
        && tz <= m(scene.pond.max_z) + 1.0
    {
        return true;
    }
    for cr in &scene.woodland_creeks {
        if tx >= m(cr.min_x) - 1.0
            && tx <= m(cr.max_x) + 1.0
            && tz >= m(cr.min_z) - 1.0
            && tz <= m(cr.max_z) + 1.0
        {
            return true;
        }
    }
    for br in &scene.bridges {
        if tx >= m(br.min_x) - 1.2
            && tx <= m(br.max_x) + 1.2
            && tz >= m(scene.canal_min_z) - 2.6
            && tz <= m(scene.canal_max_z) + 2.6
        {
            return true;
        }
    }
    for pr in &scene.piers {
        if tx >= m(pr.min_x) - 1.0
            && tx <= m(pr.max_x) + 1.0
            && tz >= m(pr.min_z) - 1.0
            && tz <= m(pr.max_z) + 1.0
        {
            return true;
        }
    }
    if scene
        .terrain_height_at((tx * 1000.0) as i32, (tz * 1000.0) as i32, 30_000)
        .0
        < -150
    {
        return true;
    }
    for b in &scene.buildings {
        let pad = 1.25;
        if tx > m(b.min_x) - pad
            && tx < m(b.max_x) + pad
            && tz > m(b.min_z) - pad
            && tz < m(b.max_z) + pad
        {
            return true;
        }
    }
    false
}

/// Resolves a `SettlementScene::trees` world `(tx, tz)` placement: relocates any non-canal tree
/// colliding with a stall, craft loom/bench (`SilkLoom`), or building onto the nearest clear spot,
/// and reports `(resolved_x, resolved_z, needs_granite_tree_well)`.
#[must_use]
pub(crate) fn resolve_scene_tree_placement(
    scene: &SettlementScene,
    tree: &jianghu_world::TreeDef,
) -> Option<(f32, f32, bool)> {
    let raw_x = m(tree.x_mm);
    let raw_z = m(tree.z_mm);
    let is_canal_cutaway_willow =
        tree.kind == TreeKind::Willow && raw_x.abs() <= 54.0 && (4.0..=28.0).contains(&raw_z);
    if is_canal_cutaway_willow {
        return Some((raw_x, raw_z, false));
    }
    let (tx, tz) = if !scene_tree_collides_obstacle(scene, raw_x, raw_z) {
        (raw_x, raw_z)
    } else {
        let mut found = None;
        'search: for &rad in &[3.2f32, 4.4, 5.8, 7.2] {
            for step in 0..12u32 {
                let ang = std::f32::consts::PI + (step as f32) * (TAU / 12.0);
                let cx = raw_x + ang.cos() * rad;
                let cz = raw_z + ang.sin() * rad;
                if !scene_tree_collides_obstacle(scene, cx, cz) {
                    found = Some((cx, cz));
                    break 'search;
                }
            }
        }
        found?
    };
    let x_mm = (tx * 1000.0).round() as i32;
    let z_mm = (tz * 1000.0).round() as i32;
    let on_paved_plaza = scene.floors.iter().any(|f| {
        f.building_id.is_none()
            && f.floor_level == 0
            && is_paved_plaza_tree_well_floor(f.style)
            && x_mm >= f.min_x
            && x_mm <= f.max_x
            && z_mm >= f.min_z
            && z_mm <= f.max_z
    });
    Some((tx, tz, on_paved_plaza))
}

/// Delicate translucent 3D rain streak scale (`ODY-V12`) replacing thick unlit poles.
pub(crate) const RAIN_STREAK_SCALE: Vec3 = Vec3::new(0.0045, 0.62, 0.0045);
/// Subtle rain streak opacity (`ODY-V12`).
pub(crate) const RAIN_STREAK_ALPHA: f32 = 0.24;
/// Camera near-cull radius (meters) preventing foreground rain streaks from flashing across lens (`ODY-V12`).
pub(crate) const RAIN_NEAR_CULL_M: f32 = 2.4;

/// Returns `true` when a 3D rain particle falls inside the camera near-cull envelope (`< 2.4 m`).
#[inline]
pub(crate) fn rain_particle_culled_near_camera(drop_pos: Vec3, cam_pos: Vec3) -> bool {
    drop_pos.distance_squared(cam_pos) < RAIN_NEAR_CULL_M * RAIN_NEAR_CULL_M
}

/// Returns `true` when `(building_id, floor_level)` already owns at least one sculpted
/// `PropKind::HangingLantern`, so `ArchVizCeiling` skips spawning fallback yellow ceiling spheres (`ODY-V1`).
#[inline]
pub(crate) fn floor_has_sculpted_hanging_lantern(
    scene: &SettlementScene,
    building_id: BuildingId,
    floor_level: u8,
) -> bool {
    scene.props.iter().any(|p| {
        p.kind == PropKind::HangingLantern
            && p.building_id == Some(building_id)
            && p.floor_level == floor_level
    })
}

/// Builds a smooth `16^3 R8Unorm` radial/ellipsoidal 3D falloff density texture for localized
/// `FogVolume` AABBs (`ODY-V4` + Wave-11 `V5`): zeroes the entire outer voxel shell (`x/y/z in {0, 15}`)
/// and applies a steeper `smooth^3` falloff strictly inside `r <= 0.76` so perspective views NEVER
/// exhibit a hard translucent glass wall against open sky!
pub(crate) fn build_radial_fog_density_texture() -> Image {
    const DIM: usize = 16;
    let mut data = Vec::with_capacity(DIM * DIM * DIM);
    for z in 0..DIM {
        let nz = ((z as f32 + 0.5) / DIM as f32) * 2.0 - 1.0;
        for y in 0..DIM {
            let ny = ((y as f32 + 0.5) / DIM as f32) * 2.0 - 1.0;
            for x in 0..DIM {
                if x == 0 || x == DIM - 1 || y == 0 || y == DIM - 1 || z == 0 || z == DIM - 1 {
                    data.push(0);
                    continue;
                }
                let nx = ((x as f32 + 0.5) / DIM as f32) * 2.0 - 1.0;
                let r = (nx * nx + ny * ny + nz * nz).sqrt();
                let t = ((0.76 - r) / 0.76).clamp(0.0, 1.0);
                let smooth = t * t * (3.0 - 2.0 * t);
                let val = (smooth * smooth * smooth * 255.0).round().clamp(0.0, 255.0) as u8;
                data.push(val);
            }
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: DIM as u32,
            height: DIM as u32,
            depth_or_array_layers: DIM as u32,
        },
        TextureDimension::D3,
        data,
        TextureFormat::R8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        address_mode_w: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

/// Tuple `(fx, fy, fz, sx, sy, sz, fog_color, base_density)` for localized ground/water mist.
pub(crate) type FogVolumeSpec = (f32, f32, f32, f32, f32, f32, Color, f32);

/// Wave-11 (`V5`): Canonical ground/water-hugging localized `FogVolume` placements across Northern
/// Song landmarks — strictly clamped to `sy <= 6.5 m` and `fy <= 2.2 m` so no fog AABB ever
/// protrudes above rooflines into open sky as a vertical translucent glass curtain!
pub(crate) fn localized_fog_volume_specs() -> [FogVolumeSpec; 8] {
    [
        // 1. Qinghe Rainbow Bridge & canal mist (`清河虹桥晨岚`)
        (
            0.0,
            1.8,
            4.0,
            52.0,
            5.8,
            42.0,
            Color::srgb(0.90, 0.88, 0.84),
            0.0085,
        ),
        // 2. Suzhou Peach-Blossom Terrace river haze (`姑苏水榭烟岚`)
        (
            0.0,
            2.0,
            160.0,
            54.0,
            6.0,
            46.0,
            Color::srgb(0.88, 0.90, 0.92),
            0.0090,
        ),
        // 3. Bianjing Imperial Boulevard & Fanlou lantern mist (`汴京樊楼灯岚`)
        (
            111.0,
            2.1,
            102.0,
            50.0,
            6.2,
            52.0,
            Color::srgb(0.95, 0.86, 0.76),
            0.0080,
        ),
        // 4. Quanzhou Maritime Harbor bay sea-spray haze (`刺桐碧湾海雾`)
        (
            54.0,
            2.2,
            -184.0,
            68.0,
            6.4,
            56.0,
            Color::srgb(0.80, 0.90, 0.96),
            0.0110,
        ),
        // 5. Mt. Huashan foot-valley stream mist (`华山谷溪云岚`)
        (
            -202.0,
            2.1,
            134.0,
            54.0,
            6.4,
            50.0,
            Color::srgb(0.84, 0.90, 0.98),
            0.0110,
        ),
        // 6. Mt. Emei foothill valley mist (`峨眉麓谷云岚`)
        (
            201.0,
            2.0,
            106.0,
            58.0,
            6.2,
            58.0,
            Color::srgb(0.96, 0.90, 0.80),
            0.0075,
        ),
        // 7. Songshan Shaolin valley incense mist (`少林禅烟谷岚`)
        (
            -208.0,
            2.1,
            -186.0,
            56.0,
            6.4,
            64.0,
            Color::srgb(0.94, 0.88, 0.78),
            0.0090,
        ),
        // 8. Windcliff Fortress gorge stream mist (`听风悬城峡雾`)
        (
            -124.0,
            2.0,
            -152.0,
            54.0,
            6.2,
            54.0,
            Color::srgb(0.82, 0.86, 0.92),
            0.0100,
        ),
    ]
}

/// Wave-11 (`V4`): Fireflies are strictly nocturnal/dusk creatures (`solar_phase >= 0.68`) —
/// never spawning opaque yellow dots during bright `晴朗` daylight!
#[inline]
#[must_use]
pub(crate) fn is_firefly_night_window(solar_phase_01: f32) -> bool {
    solar_phase_01 >= 0.68
}

/// Builds a tangent-bearing crossed-quad vertical sprite mesh (`width` × `height`, `y in [0..height]`)
/// for alpha-feathered fire plumes (`vfx_flame_plume`) & rising bathhouse steam cards (`vfx_smoke_wisp`),
/// replacing literal solid orange cones & translucent snowman spheres (`V4` / `P4.2`).
pub(crate) fn build_crossed_flame_quad_mesh(width: f32, height: f32) -> Mesh {
    use bevy::{
        asset::RenderAssetUsages,
        mesh::{Indices, PrimitiveTopology},
    };
    let hw = width * 0.5;
    let mut positions = Vec::with_capacity(8);
    let mut normals = Vec::with_capacity(8);
    let mut uvs = Vec::with_capacity(8);
    let mut indices = Vec::with_capacity(12);
    for &(dx, dz, nx, nz) in &[(hw, 0.0f32, 0.0f32, 1.0f32), (0.0, hw, 1.0, 0.0)] {
        let base = positions.len() as u32;
        // v = 1.0 at bottom root (y=0), v = 0.0 at flickering tip (y=height)
        positions.push([-dx, 0.0, -dz]);
        positions.push([dx, 0.0, dz]);
        positions.push([dx, height, dz]);
        positions.push([-dx, height, -dz]);
        for _ in 0..4 {
            normals.push([nx, 0.0, nz]);
        }
        uvs.push([0.0, 1.0]);
        uvs.push([1.0, 1.0]);
        uvs.push([1.0, 0.0]);
        uvs.push([0.0, 0.0]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    with_tangents(mesh)
}

/// Wave-11 (`P1.1`): Pure 3D camera-to-hero sightline & near-lens cutaway predicate shared across
/// Qinghe `CutawayGroup` and all 18 outer M102 `MacroCutawayWallVis` interiors!
/// Returns `true` when an interior wall/partition AABB either intersects the camera-to-hero sightline
/// (`t in [-0.15, 0.94]`) or crowds within `0.72 m` of the camera lens on the hero-camera side, while
/// preserving back & side architectural walls strictly beyond the hero (`t > 0.96`).
#[inline]
#[must_use]
pub(crate) fn should_hide_archviz_cutaway_box(
    cam_pos: Vec3,
    hero_pos: Vec3,
    box_center: Vec3,
    box_half: Vec3,
) -> bool {
    let seg = hero_pos - cam_pos;
    let seg_len = seg.length();
    if seg_len < 1e-3 {
        return false;
    }
    let dir = seg / seg_len;
    let pad = Vec3::new(0.28, 0.22, 0.28);
    let bmin = box_center - (box_half + pad);
    let bmax = box_center + (box_half + pad);

    // 1. Exact 3D slab ray-AABB test along `cam_pos -> hero_pos` (`t in [-0.15, 0.94]`)
    let mut tmin = -0.15f32;
    let mut tmax = 0.94f32;
    for axis in 0..3 {
        let o = cam_pos[axis];
        let d = seg[axis];
        if d.abs() < 1e-6 {
            if o < bmin[axis] || o > bmax[axis] {
                tmin = 2.0;
                break;
            }
        } else {
            let inv = 1.0 / d;
            let mut t0 = (bmin[axis] - o) * inv;
            let mut t1 = (bmax[axis] - o) * inv;
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
            }
            tmin = tmin.max(t0);
            tmax = tmax.min(t1);
            if tmin > tmax {
                break;
            }
        }
    }
    if tmin <= tmax {
        return true;
    }

    // 2. Near-lens camera-plane occlusion guard: hide walls crowding the camera lens (`<= 0.72 m`)
    //    unless they sit cleanly behind the hero as the room's architectural backdrop!
    let near_pad = box_half + Vec3::new(0.72, 0.35, 0.72);
    let rel_cam = (cam_pos - box_center).abs();
    if rel_cam.x <= near_pad.x && rel_cam.y <= near_pad.y && rel_cam.z <= near_pad.z {
        let along_hero = (box_center - hero_pos).dot(dir);
        if along_hero <= 0.35 {
            return true;
        }
    }
    false
}

/// Maximum rendered thickness (meters) of a `PropKind::DoorLeaf` timber panel so a mis-sized
/// prop can never turn into a 1.6 m solid cube or extrude its brass knob into a horizontal spear.
pub(crate) const MAX_DOOR_LEAF_DEPTH_M: f32 = 0.24;

/// Horizontal walk-up distance (meters) within which a `DoorLeaf` on the player's floor swings
/// open / hides automatically across BOTH IsometricOrtho and Horizon Chase (`ArchVizPerspective`).
pub(crate) const DOOR_AUTO_OPEN_RADIUS_M: f32 = 2.4;

#[inline]
pub(crate) fn clamped_door_leaf_depth_m(raw_depth_m: f32) -> f32 {
    raw_depth_m.clamp(0.06, MAX_DOOR_LEAF_DEPTH_M)
}

#[inline]
pub(crate) fn clamped_door_knob_depth_m(raw_depth_m: f32) -> f32 {
    clamped_door_leaf_depth_m(raw_depth_m) + 0.05
}

/// Returns `true` when an intact `PropKind::DoorLeaf` should hide/open for unobstructed walk-in
/// and interior visibility (applies in BOTH IsometricOrtho and Horizon Chase / ArchVizPerspective).
#[inline]
#[allow(clippy::too_many_arguments)]
pub(crate) fn should_hide_door_leaf(
    prop_building: Option<BuildingId>,
    prop_floor: u8,
    prop_x_mm: i32,
    prop_z_mm: i32,
    active_building: Option<BuildingId>,
    player_floor: u8,
    player_x_mm: i32,
    player_z_mm: i32,
) -> bool {
    if prop_floor != player_floor {
        return false;
    }
    if prop_building.is_some() && prop_building == active_building {
        return true;
    }
    let dx_m = (player_x_mm - prop_x_mm) as f32 * 0.001;
    let dz_m = (player_z_mm - prop_z_mm) as f32 * 0.001;
    dx_m.hypot(dz_m) < DOOR_AUTO_OPEN_RADIUS_M
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CutawayRule {
    /// Building roof assembly: hidden whenever the player is inside `building_id`.
    Roof,
    /// Front cutaway wall/partition on `floor_level`: hidden while inside on floor `<= floor_level`,
    /// shown when outside or when standing on a higher storey above it.
    FrontWall { floor_level: u8 },
    /// Side/back/partition wall inside a walkable building: stays visible in `IsometricOrtho`, and
    /// dynamically cuts away ONLY when blocking the camera-to-hero sightline in `ArchVizPerspective`!
    InteriorWall { floor_level: u8 },
    /// Upper-storey floor slab, back walls, pillars, and upper staircases (`floor_level >= 1`):
    /// hidden while inside on a lower storey (`player_floor < floor_level`), shown outside or once reached.
    UpperStorey { floor_level: u8 },
}

#[derive(Component)]
pub struct CutawayGroup {
    pub building_id: BuildingId,
    pub rule: CutawayRule,
    /// Optional world-space AABB `(center, half_extents)` enabling live camera-to-hero sightline
    /// cutaway in `CameraMode::ArchVizPerspective` (Horizon Chase) (`P1.1`).
    pub cutaway_box: Option<(Vec3, Vec3)>,
}

impl CutawayGroup {
    pub const fn roof(building_id: BuildingId) -> Self {
        Self {
            building_id,
            rule: CutawayRule::Roof,
            cutaway_box: None,
        }
    }

    pub const fn front_wall(building_id: BuildingId, floor_level: u8) -> Self {
        Self {
            building_id,
            rule: CutawayRule::FrontWall { floor_level },
            cutaway_box: None,
        }
    }

    pub const fn interior_wall(building_id: BuildingId, floor_level: u8) -> Self {
        Self {
            building_id,
            rule: CutawayRule::InteriorWall { floor_level },
            cutaway_box: None,
        }
    }

    pub const fn upper_storey(building_id: BuildingId, floor_level: u8) -> Self {
        Self {
            building_id,
            rule: CutawayRule::UpperStorey { floor_level },
            cutaway_box: None,
        }
    }

    #[inline]
    pub const fn with_box(mut self, center: Vec3, half_extents: Vec3) -> Self {
        self.cutaway_box = Some((center, half_extents));
        self
    }

    #[inline]
    pub fn is_hidden(&self, active_building: Option<BuildingId>, player_floor: u8) -> bool {
        if active_building != Some(self.building_id) {
            return false;
        }
        match self.rule {
            CutawayRule::Roof => true,
            CutawayRule::FrontWall { floor_level } => player_floor <= floor_level,
            CutawayRule::InteriorWall { .. } => false,
            CutawayRule::UpperStorey { floor_level } => player_floor < floor_level,
        }
    }

    /// Wave-11 (`P1.1`): Live camera-to-hero sightline cutaway in `CameraMode::ArchVizPerspective`
    /// (Horizon Chase). Hides walls/partitions blocking the camera-to-hero ray or crowding the lens
    /// while preserving far architectural walls, wainscoting, scroll shelves, and timber roofs!
    #[inline]
    pub fn is_hidden_archviz(
        &self,
        active_building: Option<BuildingId>,
        player_floor: u8,
        cam_pos: Option<Vec3>,
        hero_pos: Vec3,
    ) -> bool {
        if active_building != Some(self.building_id) {
            return false;
        }
        let Some(cp) = cam_pos else {
            return false;
        };
        let Some((bc, bh)) = self.cutaway_box else {
            return false;
        };
        match self.rule {
            CutawayRule::FrontWall { floor_level } | CutawayRule::InteriorWall { floor_level } => {
                player_floor <= floor_level && should_hide_archviz_cutaway_box(cp, hero_pos, bc, bh)
            }
            CutawayRule::UpperStorey { floor_level } => {
                player_floor < floor_level
                    && (should_hide_archviz_cutaway_box(cp, hero_pos, bc, bh)
                        || (cp.y >= bc.y - bh.y - 0.35
                            && (cp.x - bc.x).abs() <= bh.x + 0.55
                            && (cp.z - bc.z).abs() <= bh.z + 0.55))
            }
            CutawayRule::Roof => {
                cp.y >= bc.y - bh.y - 0.35
                    && (cp.x - bc.x).abs() <= bh.x + 0.90
                    && (cp.z - bc.z).abs() <= bh.z + 0.90
            }
        }
    }
}

#[derive(Component)]
pub struct PropIntactRoot {
    pub prop_idx: usize,
    rest_rotation: Quat,
}

#[derive(Component)]
pub struct PropRemnantRoot {
    pub prop_idx: usize,
}

/// Wave-12 (`M120`): Interior plaster/wainscoting liner thickness (`0.028 m`, down from `0.045 m`)
/// paired with `LATTICE_WINDOW_WALL_PROTRUSION_M = 0.11 m` (`+0.055 m` half-protrusion) for a
/// guaranteed `+27 mm` (`0.027 m`) clean Z-clearance eliminating coplanar window-liner Z-fighting!
pub(crate) const INTERIOR_WALL_LINER_THICKNESS_M: f32 = 0.028;
pub(crate) const LATTICE_WINDOW_WALL_PROTRUSION_M: f32 = 0.11;
/// Wave-12 (`M120`): Distance gate (`58 m`) for per-frame lantern flicker `PointLight` writes.
pub(crate) const LANTERN_FLICKER_DISTANCE_M: f32 = 58.0;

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

/// M68 Big Regional Expansion GPU Residency Scope Tag (`<= 3` active macro-regions resident).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionEntityScope(pub WorldRegionId);

/// M68/M71 Active Region Streaming Residency Tracker (`<= 3` continent macro-regions loaded concurrently).
#[derive(Resource, Clone, Debug)]
pub struct ActiveRegionResidency {
    pub active_region: WorldRegionId,
    pub max_resident_macros: usize,
    pub resident_macros_count: usize,
    pub peak_resident_macros: usize,
    pub spawns_total: u32,
    pub evictions_total: u32,
    pub tracked_scoped_entities: usize,
}

impl Default for ActiveRegionResidency {
    fn default() -> Self {
        Self {
            active_region: WorldRegionId::QingheTown,
            max_resident_macros: 3,
            resident_macros_count: 0,
            peak_resident_macros: 0,
            spawns_total: 0,
            evictions_total: 0,
            tracked_scoped_entities: 0,
        }
    }
}

/// M68/M71 Keeps `ActiveRegionResidency` synced with player region & scoped GPU entities.
pub fn sync_active_region_residency(
    sim: Res<crate::SimRes>,
    mut residency: ResMut<ActiveRegionResidency>,
    scoped_q: Query<&RegionEntityScope>,
) {
    residency.active_region = sim.0.scene.region_at(sim.0.player.x_mm, sim.0.player.z_mm);
    let active = residency.active_region;
    residency.tracked_scoped_entities = scoped_q.iter().filter(|s| s.0 == active).count();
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
    pub is_outer: bool,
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

/// M34 marker on overworld ground apron slabs so entering a subterranean Tomb-City (`y = -18 m`)
/// cleanly hides the overhead earth slab above the camera with zero z-fighting or occlusion!
#[derive(Component)]
pub struct OverworldGroundSlab;

/// Tag for distant Emei / Huashan flattened mountain cloud-mist puffs (`|x| >= 110 m`) so they
/// stay cleanly hidden while viewing Qinghe Town (`|x| < 110 m`, zero horizon "UFO pancake" bleed!)
/// while rendering 100% faithfully when visiting Emei Summit or Huashan Cliffs.
#[derive(Component)]
pub struct SacredMountainCloudPuff;

#[derive(Component)]
pub struct DuskLampLight {
    pub base_intensity: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct CruisingBoatVis {
    pub idx: usize,
}

/// M56 Ocean-going Northern Song *Fuchuan* merchant junk bobbing in Quanzhou Port bay.
#[derive(Component)]
pub struct HarborJunkVis {
    pub base_pos: Vec3,
    pub base_yaw: f32,
    pub phase: f32,
    pub scale: f32,
}

/// M56 Zero-allocation 3D GPU Weather Particle Pool (96 wind-slanted rain streaks / alpine snowflakes).
#[derive(Component)]
pub struct WeatherParticleVis {
    pub idx: u16,
    pub seed_x: f32,
    pub seed_z: f32,
    pub seed_y: f32,
}

/// M60 Zero-allocation 3D Northern Song Rising *Kongming* Sky-Lantern Pool (48 festival lanterns).
#[derive(Component)]
pub struct FestivalLanternVis {
    pub idx: u8,
    pub seed_x: f32,
    pub seed_z: f32,
    pub seed_y: f32,
}

#[derive(Resource, Default)]
pub struct TimeOfDay {
    /// `0.0` = sunlit golden afternoon, `0.55` = amber sunset, `0.90..1.0` = lantern-lit Song dusk.
    pub phase: f32,
    pub target_phase: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ArchVizPose {
    pub eye_pos: [f32; 3],
    pub look_target: [f32; 3],
    pub fov_deg: f32,
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CameraMode {
    /// Default Gameplay Mode: Original Project Zomboid / `survival-lab-audit` Isometric Orthographic
    /// Cutaway View (`等距实战模式`, crisp roof/wall cutaway, gameplay-clean HUD).
    #[default]
    IsometricOrtho,
    /// Dev / Maintenance / Showcase Mode: Real-Estate & Cinematic ArchViz Perspective View
    /// (`建筑检视与运维模式`, full enclosed ceilings, interactive elevation/pitch/FOV inspection,
    /// live housing-agency & Report-70 gap telemetry).
    ArchVizPerspective,
}

impl CameraMode {
    #[inline]
    pub const fn is_archviz(self) -> bool {
        matches!(self, Self::ArchVizPerspective)
    }

    #[inline]
    pub const fn toggle(self) -> Self {
        match self {
            Self::IsometricOrtho => Self::ArchVizPerspective,
            Self::ArchVizPerspective => Self::IsometricOrtho,
        }
    }

    /// Compact top-right camera mode pill label (`[F10]` live synced across `Zh -> Bilingual -> En`).
    #[inline]
    pub const fn pill_label(self, locale: jianghu_core::UiLocale) -> &'static str {
        match (self, locale) {
            (Self::IsometricOrtho, jianghu_core::UiLocale::Zh) => "等距实战 [F10]",
            (Self::ArchVizPerspective, jianghu_core::UiLocale::Zh) => "建筑检视 [F10]",
            (Self::IsometricOrtho, jianghu_core::UiLocale::Bilingual) => "ISO·等距 [F10]",
            (Self::ArchVizPerspective, jianghu_core::UiLocale::Bilingual) => "ArchViz·检视 [F10]",
            (Self::IsometricOrtho, jianghu_core::UiLocale::En) => "ISO Play [F10]",
            (Self::ArchVizPerspective, jianghu_core::UiLocale::En) => "ArchViz Dev [F10]",
        }
    }

    #[inline]
    pub const fn switch_label(self, locale: jianghu_core::UiLocale) -> &'static str {
        self.pill_label(locale)
    }
}

#[derive(Component)]
pub struct ArchVizCeiling;

#[derive(Resource)]
pub struct AtmosphereHandles {
    pub window_mat: Handle<SongLatticeWindowMaterial>,
}

#[derive(Resource)]
pub struct WaterHandles(pub Vec<Handle<SongWaterMaterial>>);

/// M62 Live outdoor wet-pavement material handles driven by `SimWorld.weather` (Report 48 bimodal rain puddles).
#[derive(Resource, Default)]
pub struct WetPavementHandles(pub Vec<Handle<SongWetPavementMaterial>>);

/// M64 Live world-space weathered architectural facade, roof, plinth & cliff handles driven by `SimWorld.weather`.
#[derive(Resource, Default)]
pub struct WeatheredFacadeHandles(pub Vec<Handle<SongWeatheredFacadeMaterial>>);

/// M62 Live geological terrain material handles driven by `SimWorld.weather`.
#[derive(Resource, Default)]
pub struct GeoTerrainHandles(pub Vec<Handle<GeoTerrainMaterial>>);

/// M62 Live `[F9]` / `--cinematic` `2.39:1` CinemaScope Director Mode, optical `DepthOfField`,
/// clean-HUD toggle, and Song-calligraphy theatrical intertitle card state (Report 49).
#[derive(Resource, Default, Clone, Debug)]
pub struct CinemaScopeState {
    pub active: bool,
    pub hud_clean: bool,
    pub dof_focal_override: Option<f32>,
    pub title_card: Option<(&'static str, &'static str)>,
}

#[inline]
fn m(mm: i32) -> f32 {
    mm as f32 * 0.001
}

// Outer cities receive the party in the middle of a through-lane.
// Seat a brass rim at the support used by travel_to_region. Let it span
// the paving courses (up to 40 mm) so it cannot hover on thinner roads.
const RIM_DEPTH: f32 = 0.08;
fn arrival_rim(scene: &SettlementScene, wp: &jianghu_world::WaypostDef) -> Option<Transform> {
    if !wp.region.is_continent_macro() {
        return None;
    }
    let floor = scene.terrain_height_at(wp.x_mm, wp.z_mm, 45_000).0;
    let paving = if wp.region == WorldRegionId::LinanWestLake {
        0.
    } else {
        0.04
    };
    let y = m(floor) + paving + 0.006 - 0.5 * RIM_DEPTH;
    Some(
        Transform::from_xyz(m(wp.x_mm), y, m(wp.z_mm))
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    )
}

fn roof_elevation(base: f32, wall: f32, floors: u8) -> f32 {
    match floors {
        3.. => base + wall * 2.0 + 3.02,
        2 => base + wall + 3.12,
        _ => base + wall + 0.10,
    }
}

#[inline]
fn yaw_to_quat(yaw_u16: u16) -> Quat {
    Quat::from_rotation_y(-(f32::from(yaw_u16) / 65_536.0) * TAU)
}

#[allow(clippy::too_many_lines, clippy::too_many_arguments)]
pub fn spawn_settlement(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    water_materials: &mut Assets<SongWaterMaterial>,
    geo_materials: &mut Assets<GeoTerrainMaterial>,
    window_materials: &mut Assets<SongLatticeWindowMaterial>,
    wet_materials: &mut Assets<SongWetPavementMaterial>,
    facade_materials: &mut Assets<SongWeatheredFacadeMaterial>,
    leaf_materials: &mut Assets<crate::willow::Leaves>,
    tex: &ProceduralTextures,
    scene: &SettlementScene,
) {
    let mut tracked_facades: Vec<Handle<SongWeatheredFacadeMaterial>> = Vec::with_capacity(64);
    let cube_m = meshes.add(with_tangents(Cuboid::from_length(1.0).into()));
    let cyl_m = meshes.add(with_tangents(Cylinder::new(1.0, 1.0).into()));
    let sphere_m = meshes.add(with_tangents(Sphere::new(1.0).mesh().uv(24, 14)));
    let cone_m = meshes.add(with_tangents(Cone::new(1.0, 1.0).into()));
    let boulder_m = meshes.add(build_geological_boulder_mesh());

    // --- 1. Meadow countryside ground slabs split cleanly across Qinghe canal & Region 8 GeoTerrainField ---
    let canal_n = m(scene.canal_min_z);
    let canal_s = m(scene.canal_max_z);
    let world_half = 278.0f32;
    let north_depth = world_half + canal_n;
    let south_depth = world_half - canal_s;
    let ground_mat = tex
        .pasture
        .to_material(materials, Color::srgb(0.76, 0.80, 0.70), 0.94, 0.0);
    // M64 World-space weathered pasture/meadow slab (organic earth/moss/clover tonal variation, zero flat golf-green!)
    let weathered_ground_mat = tex.pasture.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.82, 0.84, 0.74),
        0.94,
        0.0,
        0.92,
        0.65,
        0.0,
        0.58,
        0.82,
        0.4,
        0.85,
    );
    tracked_facades.push(weathered_ground_mat.clone());
    // Split the northern countryside slab cleanly around Region 8 (`x: 112..240, z: -162..-34`) so the
    // incised river gorge & desert oasis bowl never z-fight against flat ground.
    let gx0 = GEO_MIN_X_M + 0.2;
    let gx1 = GEO_MAX_X_M - 0.2;
    let gz0 = GEO_MIN_Z_M + 0.2;
    let gz1 = GEO_MAX_Z_M - 0.2;
    for &(x0, x1, z0, z1) in &[
        (-world_half, gx0, -world_half, canal_n), // Main West + Central North apron
        (gx1, world_half, -world_half, canal_n),  // Far East apron past Region 8
        (gx0, gx1, -world_half, gz0),             // Far North apron behind Qilian peaks
        (gx0, gx1, gz1, canal_n),                 // South-of-desert strip down to canal
    ] {
        let sw = (x1 - x0).max(1.0);
        let sd = (z1 - z0).max(1.0);
        let patch = tiled_plane(meshes, sw, sd, (sw / 8.8).max(1.0), (sd / 8.8).max(1.0));
        commands.spawn((
            OverworldGroundSlab,
            Mesh3d(patch),
            MeshMaterial3d(weathered_ground_mat.clone()),
            Transform::from_xyz((x0 + x1) * 0.5, -0.02, (z0 + z1) * 0.5),
        ));
    }
    let _ = north_depth;
    let south_mesh = tiled_plane(
        meshes,
        world_half * 2.0,
        south_depth,
        (world_half * 2.0 / 8.8).max(1.0),
        (south_depth / 8.8).max(1.0),
    );
    commands.spawn((
        OverworldGroundSlab,
        Mesh3d(south_mesh),
        MeshMaterial3d(weathered_ground_mat),
        Transform::from_xyz(0.0, -0.02, canal_s + south_depth * 0.5),
    ));

    // --- 2. Custom WESL depth-refracted water (`song_water.wesl` + scanned `water-nor_gl.ktx2`) ---
    let canal_c = (canal_n + canal_s) * 0.5;
    let canal_w = canal_s - canal_n;
    let straight_half = 58.0f32;
    let canal_bed_mat =
        tex.alluvial_silt
            .to_material(materials, Color::srgb(0.24, 0.28, 0.25), 0.94, 0.0);
    // Real submerged stone/silt canal bed so `DepthPrepass` computes physical column depth
    // (~0.40 m shallow quay shoulders sloping down to ~1.46 m central shipping channel).
    commands.spawn((
        OverworldGroundSlab,
        Mesh3d(tiled_plane(
            meshes,
            straight_half * 2.0 + 4.0,
            canal_w + 1.2,
            16.0,
            2.0,
        )),
        MeshMaterial3d(canal_bed_mat.clone()),
        Transform::from_xyz(0.0, -1.68, canal_c),
    ));
    for shoulder_z in [canal_n + 0.95, canal_s - 0.95] {
        commands.spawn((
            OverworldGroundSlab,
            Mesh3d(tiled_plane(meshes, straight_half * 2.0, 2.1, 16.0, 1.0)),
            MeshMaterial3d(canal_bed_mat.clone()),
            Transform::from_xyz(0.0, -0.62, shoulder_z),
        ));
    }
    let canal_water_mat = water_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgba(0.06, 0.24, 0.26, 0.92),
            perceptual_roughness: 0.06,
            reflectance: 0.88,
            alpha_mode: AlphaMode::Blend,
            ..default()
        },
        extension: SongWaterExt {
            water: SongWaterParams {
                deep_color: Vec4::new(0.016, 0.088, 0.118, 1.05),
                shallow_color: Vec4::new(0.062, 0.245, 0.235, 0.88),
                flow_params: Vec4::new(0.96, 0.24, 0.36, 0.16),
                bounds_z: Vec4::new(canal_n, canal_s, 0.72, 0.0),
                ..default()
            },
            water_normal_map: tex.water_normal.clone(),
        },
    });
    let canal_mesh = tiled_plane(meshes, straight_half * 2.0, canal_w + 0.6, 18.0, 2.0);
    commands.spawn((
        OverworldGroundSlab,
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
    // M37: Replaced legacy static karst cones with Async Ring 2/3 Distant Terrain Clipmaps (`distant_lod.rs`).

    // Recessed Qixia Scholar Garden emerald lotus pond using depth-refracted `song_water.wesl` (`is_pool`)
    let p_w = m(scene.pond.max_x - scene.pond.min_x);
    let p_d = m(scene.pond.max_z - scene.pond.min_z);
    let p_cx = m(scene.pond.min_x + scene.pond.max_x) * 0.5;
    let p_cz = m(scene.pond.min_z + scene.pond.max_z) * 0.5;
    let pond_water_mat = water_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgba(0.11, 0.38, 0.34, 0.90),
            perceptual_roughness: 0.07,
            reflectance: 0.82,
            alpha_mode: AlphaMode::Blend,
            ..default()
        },
        extension: SongWaterExt {
            water: SongWaterParams {
                deep_color: Vec4::new(0.028, 0.165, 0.145, 1.0),
                shallow_color: Vec4::new(0.10, 0.39, 0.31, 0.92),
                flow_params: Vec4::new(0.45, 0.35, 0.16, 0.22),
                bounds_z: Vec4::new(-999.0, 999.0, 0.04, 0.0),
                ..default()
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
    let (geo_river_water_mat, geo_oasis_water_mat, geo_terrain_mat) = spawn_m24_geological_terrain(
        commands,
        meshes,
        water_materials,
        geo_materials,
        tex,
        &scene.geo_field,
    );
    commands.insert_resource(WaterHandles(vec![
        canal_water_mat,
        pond_water_mat,
        geo_river_water_mat,
        geo_oasis_water_mat,
    ]));
    commands.insert_resource(GeoTerrainHandles(vec![geo_terrain_mat]));

    // M62/Wave-11 (`V5`): Ground/water-hugging Localized Volumetric Mist `FogVolume` AABBs
    // (`sy <= 6.5 m`, `fy <= 2.2 m`, outer voxel shell strictly 0 with `smooth^3` falloff inside
    // `r <= 0.76`, perspective density reduced 41%) — zero translucent glass curtains against sky!
    let rooms = mist::enclosures(scene);
    let mut fog_volume_entities = Vec::with_capacity(8);
    for (fx, fy, fz, sx, sy, sz, col, density) in localized_fog_volume_specs() {
        let fog_ent = commands
            .spawn((
                OverworldGroundSlab,
                FogVolume {
                    fog_color: col,
                    density_factor: density * 0.85,
                    absorption: 0.12,
                    scattering: 0.40,
                    scattering_asymmetry: 0.62,
                    light_tint: Color::WHITE,
                    light_intensity: 0.88,
                    ..default()
                },
                Transform::from_xyz(fx, fy, fz).with_scale(Vec3::new(sx, sy, sz)),
            ))
            .id();
        fog_volume_entities.push((fog_ent, Vec3::new(fx, fy, fz), Vec3::new(sx, sy, sz)));
    }
    commands.queue(move |world: &mut World| {
        let radial = build_radial_fog_density_texture();
        let shared = world.resource_mut::<Assets<Image>>().add(radial.clone());
        for (ent, center, size) in fog_volume_entities {
            let texture = match mist::outside(&radial, center, size, &rooms) {
                Some(img) => world.resource_mut::<Assets<Image>>().add(img),
                None => shared.clone(),
            };
            if let Some(mut volume) = world.get_mut::<FogVolume>(ent) {
                volume.density_texture = Some(texture);
            }
        }
    });

    // --- 3. Floor & Biome Paving Zones (tangent-mapped 1024×1024 KTX2 normal + ARM PBR triples) ---
    // M63: Upgraded Song hero outdoor paving to 1024px Isotropic-FFT Retinex + 3-Octave Scharr PBR triples
    // (`cinema_flagstone`, `cinema_courtyard`, `cinema_harbor_timber`) with zero border seam & crisp interior grain!
    let mat_flagstone =
        tex.cinema_flagstone
            .to_material(materials, Color::srgb(0.84, 0.84, 0.80), 1.0, 0.0);
    let mat_courtyard =
        tex.cinema_courtyard
            .to_material(materials, Color::srgb(0.82, 0.80, 0.74), 1.0, 0.0);
    let mat_setts = tex
        .clay_setts
        .to_material(materials, Color::srgb(0.62, 0.57, 0.50), 1.0, 0.0);
    // Use the fine-grained board set already loaded with the settlement.
    // The warm tint compensates for its neutral diffuse texture.
    let mat_pine = tex
        .wood_floor
        .to_material(materials, Color::srgb(0.68, 0.49, 0.30), 0.90, 0.0);
    let mat_oak =
        tex.inlaid_parquet
            .to_material(materials, Color::srgb(0.68, 0.60, 0.50), 0.88, 0.0);
    let mat_celadon =
        tex.celadon_glaze
            .to_material(materials, Color::srgb(0.84, 0.88, 0.85), 0.52, 0.0);
    let mat_slate = tex
        .slate_yard
        .to_material(materials, Color::srgb(0.50, 0.53, 0.58), 1.0, 0.0);
    let mat_brick = tex
        .red_brick
        .to_material(materials, Color::srgb(0.58, 0.44, 0.38), 1.0, 0.0);
    let mat_bridge_stone =
        tex.cinema_flagstone
            .to_material(materials, Color::srgb(0.76, 0.74, 0.70), 1.0, 0.0);
    let mat_bridge_timber =
        tex.cinema_harbor_timber
            .to_material(materials, Color::srgb(0.82, 0.74, 0.64), 0.94, 0.0);
    let mat_gravel =
        tex.garden_mulch
            .to_material(materials, Color::srgb(0.68, 0.63, 0.56), 1.0, 0.0);
    let mat_apron =
        tex.alluvial_silt
            .to_material(materials, Color::srgb(0.56, 0.53, 0.48), 1.0, 0.0);
    let mat_lawn = tex
        .lawn
        .to_material(materials, Color::srgb(0.56, 0.65, 0.48), 1.0, 0.0);
    let mat_woodland =
        tex.forest_floor
            .to_material(materials, Color::srgb(0.62, 0.59, 0.51), 1.0, 0.0);
    let mat_dirt = tex
        .dirt
        .to_material(materials, Color::srgb(0.66, 0.58, 0.48), 1.0, 0.0);
    let mat_farm = tex
        .field_loam
        .to_material(materials, Color::srgb(0.58, 0.48, 0.38), 1.0, 0.0);
    let mat_fortress_ashlar =
        tex.slate_yard
            .to_material(materials, Color::srgb(0.64, 0.63, 0.60), 1.0, 0.0);
    let mat_quarry_hall =
        tex.quarry_tile
            .to_material(materials, Color::srgb(0.66, 0.59, 0.50), 0.92, 0.0);
    let mat_imperial_parquet =
        tex.weathered_plank
            .to_material(materials, Color::srgb(0.58, 0.44, 0.30), 0.88, 0.0);
    let mat_jade_marble =
        tex.cinema_courtyard
            .to_material(materials, Color::srgb(0.88, 0.87, 0.82), 0.86, 0.0);
    let mat_mossy_plaza =
        tex.cinema_flagstone
            .to_material(materials, Color::srgb(0.92, 0.92, 0.88), 1.0, 0.0);

    // M62/M63 Report-48 Bimodal Patchy Rain-Puddle Outdoor Pavements backed by M63 1K Scharr PBR triples
    // Wave-19 (`W19-3`, `#1120` Tile A/8): ARM drives dry matte roughness (`1.0`, `metallic: 0.0`,
    // `reflectance: 0.22..0.28`) so dry clay brick alleys & flagstones never glare like wet epoxy!
    let wet_flagstone = tex.cinema_flagstone.to_wet_pavement_material(
        wet_materials,
        Color::srgb(0.84, 0.84, 0.80),
        1.0,
        0.0,
        1.0,
    );
    let wet_courtyard = tex.cinema_courtyard.to_wet_pavement_material(
        wet_materials,
        Color::srgb(0.82, 0.80, 0.74),
        1.0,
        0.0,
        1.05,
    );
    let wet_setts = tex.clay_setts.to_wet_pavement_material(
        wet_materials,
        Color::srgb(0.62, 0.57, 0.50),
        1.0,
        0.0,
        1.15,
    );
    let wet_slate = tex.slate_yard.to_wet_pavement_material(
        wet_materials,
        Color::srgb(0.50, 0.53, 0.58),
        1.0,
        0.0,
        1.0,
    );
    let wet_bridge_stone = tex.cinema_flagstone.to_wet_pavement_material(
        wet_materials,
        Color::srgb(0.76, 0.74, 0.70),
        1.0,
        0.0,
        1.20,
    );
    let wet_bridge_timber = tex.cinema_harbor_timber.to_wet_pavement_material(
        wet_materials,
        Color::srgb(0.82, 0.74, 0.64),
        1.0,
        0.0,
        1.30,
    );
    let wet_apron = tex.alluvial_silt.to_wet_pavement_material(
        wet_materials,
        Color::srgb(0.56, 0.53, 0.48),
        1.0,
        0.0,
        0.95,
    );
    let wet_fortress_ashlar = tex.slate_yard.to_wet_pavement_material(
        wet_materials,
        Color::srgb(0.64, 0.63, 0.60),
        1.0,
        0.0,
        0.95,
    );
    let wet_jade_marble = tex.cinema_courtyard.to_wet_pavement_material(
        wet_materials,
        Color::srgb(0.88, 0.87, 0.82),
        1.0,
        0.0,
        1.10,
    );
    let wet_mossy_plaza = tex.cinema_flagstone.to_wet_pavement_material(
        wet_materials,
        Color::srgb(0.92, 0.92, 0.88),
        1.0,
        0.0,
        1.0,
    );
    let wet_cliff_top_stone = tex.cinema_courtyard.to_wet_pavement_material(
        wet_materials,
        Color::srgb(0.84, 0.82, 0.78),
        1.0,
        0.0,
        1.0,
    );
    let wet_cliff_celadon = tex.celadon_glaze.to_wet_pavement_material(
        wet_materials,
        Color::srgb(0.76, 0.82, 0.80),
        0.64,
        0.0,
        1.15,
    );
    commands.insert_resource(WetPavementHandles(vec![
        wet_flagstone.clone(),
        wet_courtyard.clone(),
        wet_setts.clone(),
        wet_slate.clone(),
        wet_bridge_stone.clone(),
        wet_bridge_timber.clone(),
        wet_apron.clone(),
        wet_fortress_ashlar.clone(),
        wet_jade_marble.clone(),
        wet_mossy_plaza.clone(),
        wet_cliff_top_stone.clone(),
        wet_cliff_celadon.clone(),
    ]));

    for f in &scene.floors {
        let w = m(f.max_x - f.min_x);
        let d = m(f.max_z - f.min_z);
        let cx = m(f.min_x + f.max_x) * 0.5;
        let cz = m(f.min_z + f.max_z) * 0.5;
        let y = m(f.y_mm);
        let surface = floors::surface(meshes, f);
        let outdoor_wet = if f.building_id.is_none() {
            match f.style {
                FloorStyle::FlagstoneStreet => Some(wet_flagstone.clone()),
                FloorStyle::CourtyardStone => Some(wet_courtyard.clone()),
                FloorStyle::ClaySettsLane => Some(wet_setts.clone()),
                FloorStyle::ConstableSlate => Some(wet_slate.clone()),
                FloorStyle::BridgeStone => Some(wet_bridge_stone.clone()),
                FloorStyle::BridgeTimber => Some(wet_bridge_timber.clone()),
                FloorStyle::RiverApron => Some(wet_apron.clone()),
                FloorStyle::FortressAshlar => Some(wet_fortress_ashlar.clone()),
                FloorStyle::JadeMarbleDais => Some(wet_jade_marble.clone()),
                FloorStyle::MossyPlazaFlagstone => Some(wet_mossy_plaza.clone()),
                _ => None,
            }
        } else {
            None
        };
        let mut fl_cmd = if let Some(wmat) = outdoor_wet {
            commands.spawn((
                Mesh3d(surface),
                MeshMaterial3d(wmat),
                Transform::from_xyz(cx, y, cz),
            ))
        } else {
            let mat = match f.style {
                FloorStyle::FlagstoneStreet => mat_flagstone.clone(),
                FloorStyle::CourtyardStone => mat_courtyard.clone(),
                FloorStyle::ClaySettsLane => mat_setts.clone(),
                FloorStyle::WarmPinePlank => mat_pine.clone(),
                FloorStyle::OakParlorPlank => mat_oak.clone(),
                FloorStyle::CeladonParlorTile => mat_celadon.clone(),
                FloorStyle::ConstableSlate => mat_slate.clone(),
                FloorStyle::ForgeBrick => mat_brick.clone(),
                FloorStyle::BridgeStone => mat_bridge_stone.clone(),
                FloorStyle::BridgeTimber => mat_bridge_timber.clone(),
                FloorStyle::GravelGarden => mat_gravel.clone(),
                FloorStyle::RiverApron => mat_apron.clone(),
                FloorStyle::ManicuredLawn => mat_lawn.clone(),
                FloorStyle::WoodlandFloor => mat_woodland.clone(),
                FloorStyle::DirtTrail => mat_dirt.clone(),
                FloorStyle::FarmlandSoil => mat_farm.clone(),
                FloorStyle::FortressAshlar => mat_fortress_ashlar.clone(),
                FloorStyle::QuarryHallStone => mat_quarry_hall.clone(),
                FloorStyle::ImperialParquet => mat_imperial_parquet.clone(),
                FloorStyle::JadeMarbleDais => mat_jade_marble.clone(),
                FloorStyle::MossyPlazaFlagstone => mat_mossy_plaza.clone(),
            };
            commands.spawn((
                Mesh3d(surface),
                MeshMaterial3d(mat),
                Transform::from_xyz(cx, y, cz),
            ))
        };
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

    // --- 4. Shared architectural PBR materials (M64 world-space weathered facades/plinths/parapets!) ---
    let plinth_mat = tex.slate_yard.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.56, 0.55, 0.52),
        0.88,
        0.0,
        1.10,
        1.05,
        0.85,
        1.05,
        0.65,
        1.55,
        0.80,
    );
    tracked_facades.push(plinth_mat.clone());
    let parapet_mat = tex.cinema_flagstone.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.84, 0.82, 0.78),
        0.84,
        0.0,
        1.05,
        1.05,
        0.95,
        0.95,
        0.60,
        1.45,
        0.95,
    );
    tracked_facades.push(parapet_mat.clone());
    let lattice_mat = window_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(tex.lattice_window.clone()),
            perceptual_roughness: 0.42,
            reflectance: 0.32,
            ..default()
        },
        extension: SongLatticeWindowExt {
            win_cfg: SongWindowParams {
                interior_params: Vec4::new(1.85, 0.95, 0.44, 0.88),
                reflection_params: Vec4::new(0.76, 0.84, 0.92, 0.62),
            },
        },
    });
    commands.insert_resource(AtmosphereHandles {
        window_mat: lattice_mat.clone(),
    });
    let dark_timber_mat =
        tex.weathered_plank
            .to_material(materials, Color::srgb(0.36, 0.24, 0.17), 0.92, 0.0);
    let door_timber_mat =
        tex.weathered_plank
            .to_material(materials, Color::srgb(0.52, 0.22, 0.17), 0.88, 0.0);
    let ridge_gold_mat =
        tex.brass
            .to_material(materials, Color::srgb(0.76, 0.61, 0.30), 0.36, 0.72);
    let crimson_col_mat =
        tex.weathered_plank
            .to_material(materials, Color::srgb(0.54, 0.16, 0.12), 0.88, 0.0);
    let slate_col_mat =
        tex.weathered_plank
            .to_material(materials, Color::srgb(0.24, 0.29, 0.36), 0.88, 0.0);
    let jade_col_mat =
        tex.weathered_plank
            .to_material(materials, Color::srgb(0.21, 0.36, 0.30), 0.88, 0.0);
    let scroll_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.ink_screen.clone()),
        perceptual_roughness: 0.88,
        reflectance: 0.20,
        ..default()
    });
    let song_factory = crate::textures::SongMaterialFactory::from_textures(tex, materials);
    let garden_wall_mat = tex.cinema_ashlar_wall.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.94, 0.92, 0.88),
        1.0,
        0.0,
        1.05,
        0.90,
        1.00,
        1.05,
        0.78,
        1.45,
        0.55,
    );
    tracked_facades.push(garden_wall_mat.clone());
    // Wave-11 (`V8`) + Wave-19 (`W19-3`): Full ARM roughness (`1.0`, `metallic: 0.0`) so courtyard
    // wall caps read as dry fired clay rather than mirror-chrome strips (`living_11`).
    let garden_cap_mat = tex.cinema_glazed_tile.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.84, 0.88, 0.91),
        1.0,
        0.0,
        0.85,
        1.05,
        0.65,
        1.10,
        0.55,
        0.8,
        1.15,
    );
    if let Some(mut mat) = facade_materials.get_mut(&garden_cap_mat) {
        mat.base.reflectance = CLAY_ROOF_REFLECTANCE;
    }
    tracked_facades.push(garden_cap_mat.clone());
    let fire_core_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.66, 0.24),
        base_color_texture: Some(tex.red_brick.diffuse.clone()),
        emissive: LinearRgba::new(11.0, 4.8, 0.95, 1.0),
        perceptual_roughness: 0.88,
        reflectance: 0.18,
        ..default()
    });

    // --- 5. Walls (permanent stone plinth + upper plaster bay with instant front-wall cutaway) ---
    let mut wall_assets = walls::WallAssets::default();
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
            let gw_mesh = wall_assets.panel(meshes, sx, full_h - 0.18, sz, 2.8);
            commands.spawn((
                Mesh3d(wall_assets.panel(meshes, sx + 0.06, 0.36, sz + 0.06, 2.0)),
                MeshMaterial3d(plinth_mat.clone()),
                Transform::from_xyz(cx, 0.18, cz),
            ));
            commands.spawn((
                Mesh3d(gw_mesh),
                MeshMaterial3d(garden_wall_mat.clone()),
                Transform::from_xyz(cx, full_h * 0.5 + 0.12, cz),
            ));
            commands.spawn((
                Mesh3d(wall_assets.panel(meshes, sx + 0.30, 0.20, sz + 0.30, 1.8)),
                MeshMaterial3d(garden_cap_mat.clone()),
                Transform::from_xyz(cx, full_h + 0.14, cz),
            ));
            continue;
        }

        let building = w
            .building_id
            .and_then(|id| scene.buildings.iter().find(|b| b.id == id));
        let is_shell = building.is_some_and(|b| b.is_background_shell);
        let base_y = m(w.base_y_mm);
        let plinth_h = if is_shell {
            0.56
        } else if w.floor_level > 0 {
            0.28
        } else {
            0.42
        };
        let plinth_mesh = wall_assets.panel(meshes, sx + 0.04, plinth_h, sz + 0.04, 2.0);
        let mut plinth = if w.floor_level > 0 {
            commands.spawn((
                Mesh3d(plinth_mesh),
                MeshMaterial3d(dark_timber_mat.clone()),
                Transform::from_xyz(cx, base_y + plinth_h * 0.5, cz),
            ))
        } else {
            commands.spawn((
                Mesh3d(plinth_mesh),
                MeshMaterial3d(plinth_mat.clone()),
                Transform::from_xyz(cx, base_y + plinth_h * 0.5, cz),
            ))
        };
        let wall_box_center = Vec3::new(cx, base_y + full_h * 0.5, cz);
        let wall_box_half = Vec3::new(sx * 0.5, full_h * 0.5, sz * 0.5);
        let wall_cutaway_tag = |bid: BuildingId| -> CutawayGroup {
            let g = if w.cutaway_front {
                CutawayGroup::front_wall(bid, w.floor_level)
            } else if w.floor_level > 0 {
                CutawayGroup::upper_storey(bid, w.floor_level)
            } else {
                CutawayGroup::interior_wall(bid, w.floor_level)
            };
            g.with_box(wall_box_center, wall_box_half)
        };
        if let Some(bid) = w.building_id {
            if w.floor_level > 0 {
                plinth.insert(
                    CutawayGroup::upper_storey(bid, w.floor_level)
                        .with_box(wall_box_center, wall_box_half),
                );
            } else if !is_shell {
                plinth.insert(wall_cutaway_tag(bid));
            }
        }
        let upper_h = (full_h - plinth_h).max(0.2);
        let lattice = walls::Lattice::new(sx.max(sz), w.has_lattice_window && !w.is_partition);
        if w.is_partition {
            let dado_h = (1.05 - plinth_h).clamp(0.25, upper_h * 0.55);
            let top_h = (upper_h - dado_h).max(0.20);
            let (dado_m, top_m) =
                wall_assets.interior(meshes, Vec3::new(sx, dado_h, sz), top_h, lattice);
            let mut dado = commands.spawn((
                Mesh3d(dado_m),
                MeshMaterial3d(song_factory.dark_wainscoting.clone()),
                Transform::from_xyz(cx, base_y + plinth_h + dado_h * 0.5, cz),
            ));
            if let Some(bid) = w.building_id {
                dado.insert(wall_cutaway_tag(bid));
            }
            let mut top = commands.spawn((
                Mesh3d(top_m),
                MeshMaterial3d(song_factory.warm_interior_plaster.clone()),
                Transform::from_xyz(cx, base_y + plinth_h + dado_h + top_h * 0.5, cz),
            ));
            if let Some(bid) = w.building_id {
                top.insert(wall_cutaway_tag(bid));
            }
        } else {
            let finish = walls::Finish::of(building);
            let tile = finish.tile();
            let wall_mat = wall_assets.facade(finish, &mut tracked_facades, || {
                finish.make(tex, facade_materials)
            });
            let upper_mesh = wall_assets.panel(meshes, sx, upper_h, sz, tile);
            let mut upper = commands.spawn((
                Mesh3d(upper_mesh),
                MeshMaterial3d(wall_mat),
                Transform::from_xyz(cx, base_y + plinth_h + upper_h * 0.5, cz),
            ));
            if let Some(bid) = w.building_id
                && (!is_shell || w.cutaway_front || w.floor_level > 0)
            {
                upper.insert(wall_cutaway_tag(bid));
            }
            // Wave-11 (`P4.1`): Separate clean interior room lining (dark Song cypress wainscoting
            // `h=1.05 m` + warm Song limewash plaster) from exterior weathered brick facades on
            // every walkable Qinghe interior wall!
            if !is_shell && let Some(b) = building {
                let b_cx = m(b.min_x + b.max_x) * 0.5;
                let b_cz = m(b.min_z + b.max_z) * 0.5;
                let horiz = sx >= sz;
                let liner_t = INTERIOR_WALL_LINER_THICKNESS_M;
                let (lx, lz, lsx, lsz) = if horiz {
                    let inward = if b_cz >= cz { 1.0 } else { -1.0 };
                    (
                        cx,
                        cz + inward * (sz * 0.5 + liner_t * 0.5),
                        (sx - 0.14).max(0.4),
                        liner_t,
                    )
                } else {
                    let inward = if b_cx >= cx { 1.0 } else { -1.0 };
                    (
                        cx + inward * (sx * 0.5 + liner_t * 0.5),
                        cz,
                        liner_t,
                        (sz - 0.14).max(0.4),
                    )
                };
                let dado_h = 1.05f32.min(full_h * 0.45);
                let plaster_h = (full_h - dado_h - 0.12).max(0.25);
                let (dado_mesh, plaster_mesh) =
                    wall_assets.interior(meshes, Vec3::new(lsx, dado_h, lsz), plaster_h, lattice);
                commands.spawn((
                    wall_cutaway_tag(b.id),
                    Mesh3d(dado_mesh),
                    MeshMaterial3d(song_factory.dark_wainscoting.clone()),
                    bevy::light::NotShadowCaster,
                    Transform::from_xyz(lx, base_y + dado_h * 0.5, lz),
                ));
                commands.spawn((
                    wall_cutaway_tag(b.id),
                    Mesh3d(plaster_mesh),
                    MeshMaterial3d(song_factory.warm_interior_plaster.clone()),
                    bevy::light::NotShadowCaster,
                    Transform::from_xyz(lx, base_y + dado_h + plaster_h * 0.5, lz),
                ));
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
        if let Some(bid) = w.building_id
            && (!is_shell || w.cutaway_front || w.floor_level > 0)
        {
            beam.insert(wall_cutaway_tag(bid));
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
        for off in lattice.offsets() {
            let (wx, wz, wsx, wsz) = if sx >= sz {
                (
                    cx + off,
                    cz,
                    walls::WINDOW_WIDTH,
                    sz + LATTICE_WINDOW_WALL_PROTRUSION_M,
                )
            } else {
                (
                    cx,
                    cz + off,
                    sx + LATTICE_WINDOW_WALL_PROTRUSION_M,
                    walls::WINDOW_WIDTH,
                )
            };
            let mut win =
                commands.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(lattice_mat.clone()),
                    Transform::from_xyz(wx, base_y + walls::WINDOW_CENTER, wz)
                        .with_scale(Vec3::new(wsx, walls::WINDOW_HEIGHT, wsz)),
                ));
            if let Some(bid) = w.building_id
                && (!is_shell || w.cutaway_front || w.floor_level > 0)
            {
                win.insert(wall_cutaway_tag(bid));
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
                // Wave-25 (`W25-3`): Seat each stair tread so its top face sits flush at `ty`
                // (`ty - step_h * 0.50` center + `step_h * 0.50` half-height == `ty`), matching
                // `sample_stair_and_elevation` with 0 mm systematic shin/ankle burial!
                p.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(mat_oak.clone()),
                    Transform::from_xyz(tx, ty - step_h * 0.50, tz)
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
            &tex.cinema_glazed_tile
        };
        // Wave-19 Pass #2 (`W19-P2A`, `#1162 P0-2` Tile 9 `living_05` mirror roof):
        // Calm `roof_tint` (`1.24..1.32 -> 1.04`), full ARM roughness (`1.0`), and matte fired-clay
        // reflectance (`0.12`, Bevy `f90 ~ 0.11`) eliminate grazing solar mirror glare.
        let roof_mat = facade_materials.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: Color::srgb(
                    b.roof_tint[0] * CLAY_ROOF_TINT_MULTIPLIER,
                    b.roof_tint[1] * CLAY_ROOF_TINT_MULTIPLIER,
                    b.roof_tint[2] * CLAY_ROOF_TINT_MULTIPLIER,
                ),
                base_color_texture: Some(src_roof.diffuse.clone()),
                normal_map_texture: Some(src_roof.normal.clone()),
                occlusion_texture: Some(src_roof.arm.clone()),
                metallic_roughness_texture: Some(src_roof.arm.clone()),
                perceptual_roughness: 1.0,
                reflectance: CLAY_ROOF_REFLECTANCE,
                metallic: 0.0,
                ..default()
            },
            extension: SongWeatheredFacadeExt {
                facade_cfg: SongWeatheredFacadeParams {
                    weather_params: Vec4::new(0.0, 0.88, 1.05, 0.72),
                    aging_params: Vec4::new(0.95, 0.58, 0.5, 1.25),
                    gi_bounce_params: Vec4::new(0.28, 0.25, 0.20, 1.0),
                },
            },
        });
        tracked_facades.push(roof_mat.clone());
        let trim_mat = tex.door_timber.to_material_calibrated(
            materials,
            Color::srgb(b.trim_tint[0], b.trim_tint[1], b.trim_tint[2]),
            0.90,
            0.0,
            0.24,
        );
        let upper_plaster = tex.cinema_ashlar_wall.to_weathered_facade_material(
            facade_materials,
            Color::srgb(
                b.plaster_tint[0] * 0.96,
                b.plaster_tint[1] * 0.94,
                b.plaster_tint[2] * 0.90,
            ),
            1.0,
            0.0,
            1.00,
            0.72,
            1.05,
            1.00,
            0.76,
            1.25,
            0.40,
        );
        tracked_facades.push(upper_plaster.clone());
        // Authentic Northern Song stoneware charcoal-slate roof ridges (`metallic: 0.0`,
        // `perceptual_roughness: 0.58`, `reflectance: 0.34`) with muted bronze chiwen finials.
        let is_featured = !b.is_background_shell;
        let ridge_ceramic_mat = if is_featured {
            tex.slate_yard.to_material_calibrated(
                materials,
                Color::srgb(0.28, 0.30, 0.33),
                0.58,
                0.0,
                0.34,
            )
        } else {
            tex.slate_yard.to_material_calibrated(
                materials,
                Color::srgb(0.36, 0.37, 0.39),
                0.76,
                0.0,
                0.26,
            )
        };
        let finial_bronze_mat = if is_featured {
            tex.brass
                .to_material(materials, Color::srgb(0.64, 0.50, 0.25), 0.36, 0.72)
        } else {
            ridge_ceramic_mat.clone()
        };

        let floors_count = scene.building_floors_count(b.id);
        let roof_base_y = roof_elevation(b_elev_y, m(b.wall_height_mm), floors_count);
        let mut root_cmd = commands.spawn((
            Transform::from_xyz(cx, roof_base_y, cz),
            Visibility::Visible,
        ));
        if !b.is_background_shell {
            root_cmd.insert(CutawayGroup::roof(b.id).with_box(
                Vec3::new(cx, roof_base_y + 1.15, cz),
                Vec3::new(w * 0.5 + 1.45, 1.35, d * 0.5 + 1.45),
            ));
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

        // M37/Wave-11 ArchViz Enclosed Song Interior Ceilings (clean limewash plaster slab +
        // carved dark-cypress rafters — zero `weathered_plaster` green mold bands!)
        if !b.is_background_shell {
            let ceiling_plaster_mat = song_factory.warm_interior_plaster.clone();
            for fl in 0..floors_count {
                let inset = if fl >= 2 { 1.2 } else { 0.0 };
                let cw = (w - inset * 2.0).max(2.6);
                let cd = (d - inset * 2.0).max(2.6);
                let ceil_y = if fl == 0 {
                    b_elev_y + m(b.wall_height_mm) - 0.10
                } else {
                    b_elev_y + m(b.wall_height_mm) + 3.12 * f32::from(fl) - 0.10
                };
                let has_sculpted_lantern = floor_has_sculpted_hanging_lantern(scene, b.id, fl);
                commands
                    .spawn((
                        ArchVizCeiling,
                        Transform::from_xyz(cx, ceil_y, cz),
                        Visibility::Hidden,
                    ))
                    .with_children(|cp| {
                        cp.spawn((
                            Mesh3d(meshes.add(tiled_box_mesh(cw - 0.25, 0.12, cd - 0.25, 2.4))),
                            MeshMaterial3d(ceiling_plaster_mat.clone()),
                            Transform::IDENTITY,
                        ));
                        let beam_count = ((cw / 2.6).floor() as i32).clamp(2, 6);
                        for bi in 0..beam_count {
                            let frac = (bi as f32 + 0.5) / beam_count as f32 - 0.5;
                            let bx = frac * (cw - 0.9);
                            cp.spawn((
                                Mesh3d(cube_m.clone()),
                                MeshMaterial3d(dark_timber_mat.clone()),
                                Transform::from_xyz(bx, -0.14, 0.0).with_scale(Vec3::new(
                                    0.18,
                                    0.22,
                                    cd - 0.35,
                                )),
                            ));
                        }
                        for pz_s in [-cd * 0.26, cd * 0.26] {
                            cp.spawn((
                                Mesh3d(cube_m.clone()),
                                MeshMaterial3d(dark_timber_mat.clone()),
                                Transform::from_xyz(0.0, -0.22, pz_s).with_scale(Vec3::new(
                                    cw - 0.45,
                                    0.14,
                                    0.16,
                                )),
                            ));
                        }
                        // ODY-V1: Never spawn unlit yellow ceiling egg spheres where sculpted
                        // `PropKind::HangingLantern`s exist; fall back to sculpted Song lanterns only.
                        if !has_sculpted_lantern {
                            for lx in [-cw * 0.22, cw * 0.22] {
                                cp.spawn((
                                    WorldAssetRoot(tex.glb_song_lantern.clone()),
                                    Transform::from_xyz(lx, -0.58, 0.0)
                                        .with_scale(Vec3::splat(0.76)),
                                ));
                            }
                        }
                        // Spawn warm architectural interior bounce lamps only on flagship showcase halls
                        // (keeping real-time ArchViz fast and richly lit like real-estate photography!).
                        let is_flagship_hall = b.id == 0
                            || b.name_zh.contains("醉仙楼")
                            || b.name_zh.contains("栖霞")
                            || b.name_zh.contains("王座");
                        if is_flagship_hall && fl == 0 {
                            for lx in [-cw * 0.24, cw * 0.24] {
                                cp.spawn((
                                    PointLight {
                                        color: Color::srgb(1.0, 0.84, 0.62),
                                        intensity: 24_000.0,
                                        range: (cw.max(cd) * 1.55).clamp(14.0, 26.0),
                                        shadow_maps_enabled: false,
                                        ..default()
                                    },
                                    Transform::from_xyz(lx, -0.72, 0.0),
                                ));
                            }
                        }
                    });
            }
        }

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
                base_color: Color::srgb(0.84, 0.22, 0.16),
                base_color_texture: Some(tex.linen_fabric.diffuse.clone()),
                normal_map_texture: Some(tex.linen_fabric.normal.clone()),
                occlusion_texture: Some(tex.linen_fabric.arm.clone()),
                metallic_roughness_texture: Some(tex.linen_fabric.arm.clone()),
                emissive: LinearRgba::new(0.18, 0.04, 0.02, 1.0),
                perceptual_roughness: 1.0,
                reflectance: 0.22,
                metallic: 0.0,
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
    let pav_roof_mat = tex.cinema_glazed_tile.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.74, 0.90, 0.88),
        1.0,
        0.0,
        0.85,
        1.05,
        0.68,
        1.00,
        0.55,
        0.5,
        1.25,
    );
    if let Some(mut mat) = facade_materials.get_mut(&pav_roof_mat) {
        mat.base.reflectance = CLAY_ROOF_REFLECTANCE;
    }
    tracked_facades.push(pav_roof_mat.clone());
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
    let tower_roof_mat = tex.cinema_glazed_tile.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.82, 0.88, 0.96),
        1.0,
        0.0,
        0.88,
        1.05,
        0.74,
        0.95,
        0.55,
        0.5,
        1.25,
    );
    if let Some(mut mat) = facade_materials.get_mut(&tower_roof_mat) {
        mat.base.reflectance = CLAY_ROOF_REFLECTANCE;
    }
    tracked_facades.push(tower_roof_mat.clone());
    let tower_plaster = tex.cinema_ashlar_wall.to_weathered_facade_material(
        facade_materials,
        Color::srgb(1.00, 0.96, 0.88),
        0.86,
        0.0,
        1.05,
        0.75,
        1.05,
        0.95,
        0.78,
        1.50,
        0.45,
    );
    tracked_facades.push(tower_plaster.clone());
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
                    let tower_ridge_mat = tex.slate_yard.to_material_calibrated(
                        materials,
                        Color::srgb(0.26, 0.28, 0.32),
                        0.58,
                        0.0,
                        0.34,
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
    for span in hongqiao::spans(scene) {
        commands.spawn((
            WorldAssetRoot(tex.glb_hongqiao_bridge.clone()),
            Transform::from_translation(span.origin),
        ));
        for (k, pos) in span.lamps().into_iter().enumerate() {
            commands.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.68, 0.24),
                    intensity: 28_000.0,
                    range: 13.5,
                    ..default()
                },
                Transform::from_translation(pos),
                DuskLampLight {
                    base_intensity: 88_000.0,
                    phase: k as f32 * 1.7,
                },
            ));
        }
    }

    // The two curbs, bridge entrance and arcade share the world plan.
    market::spawn(commands, meshes, materials, tex, &dark_timber_mat);
    // 2. Zhouqiao Night Market Twin Gastronomy Stalls (`州桥夜市小食摊` on unobstructed Hongqiao South Plaza — wok, steamers, braised geese, ice tub!)
    commands.spawn((
        OverworldGroundSlab,
        WorldAssetRoot(tex.glb_m39_night_market_stall.clone()),
        Transform::from_xyz(-1.7, 0.0, 25.0).with_rotation(Quat::from_rotation_y(-0.16)),
    ));
    commands.spawn((
        OverworldGroundSlab,
        WorldAssetRoot(tex.glb_m39_night_market_stall.clone()),
        Transform::from_xyz(-6.7, 0.0, 25.0).with_rotation(Quat::from_rotation_y(0.18)),
    ));
    // Warm hearth lantern glow illuminating the Zhouqiao Night Market stalls
    commands.spawn((
        OverworldGroundSlab,
        PointLight {
            color: Color::srgb(1.0, 0.62, 0.24),
            intensity: 48_000.0,
            range: 16.0,
            ..default()
        },
        Transform::from_xyz(-4.2, 2.55, 24.0),
        DuskLampLight {
            base_intensity: 125_000.0,
            phase: 2.3,
        },
    ));
    // Zhouqiao's outdoor tasting table on the far bank.
    {
        let (fx, fz, fyaw) = (-4.2, 24.4, 0.06);
        commands
            .spawn((
                OverworldGroundSlab,
                Transform::from_xyz(fx, 0.0, fz).with_rotation(Quat::from_rotation_y(fyaw)),
                Visibility::Visible,
            ))
            .with_children(|t| {
                t.spawn((
                    WorldAssetRoot(tex.glb_tea_table.clone()),
                    Transform::from_scale(Vec3::new(1.32, 1.0, 1.18)),
                ));
                t.spawn((
                    WorldAssetRoot(tex.glb_m39_banquet_feast.clone()),
                    Transform::from_xyz(0.0, 0.78, 0.0).with_scale(Vec3::splat(1.25)),
                ));
                t.spawn((
                    WorldAssetRoot(tex.glb_m39_lacquer_foodbox.clone()),
                    Transform::from_xyz(0.76, 0.0, 0.14).with_scale(Vec3::splat(1.18)),
                ));
            });
    }
    crate::confectionery::spawn(commands, meshes, materials, tex);

    // --- 10c-m44. M44 Continuous High-Fidelity Blender 5.3 Hero PBR Assets across Northern Song Regions ---
    // Note: Blender +Y front maps to Bevy -Z under glTF export, so `+PI` faces south (+Z) into rooms/plazas!
    // 1. `御膳双灶铁釜` Imperial Dual-Wok Hearth (`清河酒楼 1F` kitchen alcove, `汴京御街` east curb & `州桥夜市`)
    for (hx, hy, hz, hyaw, hsc) in [
        (-5.6f32, 0.0f32, -6.9f32, std::f32::consts::PI, 0.88f32),
        (116.4, 0.0, 108.8, std::f32::consts::FRAC_PI_2, 1.0),
        (-9.2, 0.0, 24.4, std::f32::consts::PI + 0.42, 0.96),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m44_wok_hearth.clone()),
            Transform::from_xyz(hx, hy, hz)
                .with_rotation(Quat::from_rotation_y(hyaw))
                .with_scale(Vec3::splat(hsc)),
        ));
    }
    // 2. `总督秘库珍器柜` Viceroy Culinary Treasure Vault (`清河酒楼 1F` display alcove & `汴京 · 樊楼` arcade)
    for (vx, vy, vz, vyaw, vsc) in [
        (
            1.0f32,
            0.0f32,
            -7.4f32,
            std::f32::consts::PI - 0.18,
            0.86f32,
        ),
        (106.2, 0.0, 96.4, -std::f32::consts::FRAC_PI_2, 1.0),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m44_viceroy_vault.clone()),
            Transform::from_xyz(vx, vy, vz)
                .with_rotation(Quat::from_rotation_y(vyaw))
                .with_scale(Vec3::splat(vsc)),
        ));
    }
    // 3. `北宋翘檐宫灯柱` Carved Street Archway Palace Lantern Standards (`清河长街`, `汴京御街`, `州桥夜市`)
    for (lx, ly, lz, lyaw) in [
        (106.4, 0.0, 112.5, std::f32::consts::FRAC_PI_2),
        (115.6, 0.0, 112.5, -std::f32::consts::FRAC_PI_2),
        (106.4, 0.0, 99.5, std::f32::consts::FRAC_PI_2),
        (115.6, 0.0, 99.5, -std::f32::consts::FRAC_PI_2),
        (-0.2, 0.0, 22.8, 0.0),
        (-8.2, 0.0, 22.8, 0.0),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m44_archway_lantern.clone()),
            Transform::from_xyz(lx, ly, lz).with_rotation(Quat::from_rotation_y(lyaw)),
        ));
    }
    // 4. `清明市集菜果手推车` Spoked-Wheel Song Produce Handcarts (`清河长街`, `汴京御街`, `州桥夜市`)
    for (cx, cy, cz, cyaw) in [(107.0, 0.0, 107.6, 0.28), (-2.0, 0.0, 21.8, -0.55)] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m44_produce_cart.clone()),
            Transform::from_xyz(cx, cy, cz).with_rotation(Quat::from_rotation_y(cyaw)),
        ));
    }
    // 5. `石狮抱鼓石座` Sculpted Granite Guardian Lions (`清河酒楼`, `汴京 · 樊楼`, `听风悬城`, `姑苏桃花坞`)
    //    (Blender `+Y` front -> Bevy `-Z` front @ yaw=0, `+Z` south @ yaw=PI, `+X` east @ -PI/2, `-X` west @ +PI/2)
    for (sx, sy, sz, syaw, use_cub) in [
        // Bianjing Imperial Boulevard flanking Fanlou pair (facing inward across 御街!)
        (105.8, 0.0, 104.2, -std::f32::consts::FRAC_PI_2, false),
        (116.2, 0.0, 104.2, std::f32::consts::FRAC_PI_2, true),
        // Windcliff Iron Citadel forecourt guardians (facing south `+Z`!)
        (-116.8, 0.0, -79.2, std::f32::consts::PI - 0.12, false),
        (-130.8, 0.0, -79.2, std::f32::consts::PI + 0.12, true),
        // Suzhou `醉仙楼` inner stair guardians (facing south `+Z` into plaza!)
        (-4.8, 0.0, 154.0, std::f32::consts::PI - 0.12, false),
        (4.8, 0.0, 154.0, std::f32::consts::PI + 0.12, true),
    ] {
        let lion_h = if use_cub {
            tex.glb_stone_guardian_lion.clone()
        } else {
            tex.glb_m44_stone_lion.clone()
        };
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(lion_h),
            Transform::from_xyz(sx, sy, sz).with_rotation(Quat::from_rotation_y(syaw)),
        ));
    }
    // 6. `鎏金博山铜鼎香炉` Pierced Patinated-Bronze *Boshan* Tripod Braziers (`清河`, `汴京`, `武当云台`, `听风悬城`)
    for (bx, by, bz, bsc) in [
        (115.4, 0.0, 102.6, 1.0),
        (-111.5, 7.4, 84.5, 1.08),
        (-118.5, 7.4, 84.5, 1.08),
        (-121.2, 0.0, -78.8, 1.05),
        (-126.4, 0.0, -78.8, 1.05),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m44_incense_brazier.clone()),
            Transform::from_xyz(bx, by, bz).with_scale(Vec3::splat(bsc)),
        ));
    }

    // --- 10c-m47. M47 Diegetic Enrichment & Tasteful Guofeng Pop-Wuxia Couture Hero PBR Assets ---
    // Blending 70% Northern Song craftsmanship + 30% radiant *Guofeng* aesthetics with strict
    // dignity guardrails (front faces Blender +Y -> Bevy -Z, so `+PI` faces south `+Z`).
    // 1. `流霞披帛锦衣架` Carved Rosewood Song Brocade Garment Racks (M66: sheltered cleanly under gallery eaves & parlors!)
    for (px, py, pz, pyaw, psc) in [
        // Inside `听竹雅间` tea parlor
        (2.4, 0.055, -5.8, std::f32::consts::PI - 0.35, 0.92),
        // Sheltered under Bianjing west shopfront veranda arcade
        (105.6, 0.0, 101.6, -std::f32::consts::FRAC_PI_2, 1.00),
        // Sheltered under Suzhou `醉仙楼` pavilion eave
        (-2.8, 0.0, 154.2, std::f32::consts::PI + 0.16, 1.00),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m47_pibo_crest.clone()),
            Transform::from_xyz(px, py, pz)
                .with_rotation(Quat::from_rotation_y(pyaw))
                .with_scale(Vec3::splat(psc)),
        ));
    }
    // 2. `幽兰香粉阁` Northern Song Cosmetics, Flower-Dew Perfume & Jade-Comb Atelier Stalls (M66: eave-sheltered or canopy-shaded!)
    for (rx, ry, rz, ryaw, rsc) in [
        // Zhouqiao artisan bazaar (paired with dedicated 16-rib oiled-silk canopy immediately beside!)
        (-0.2, 0.0, 26.2, std::f32::consts::PI - 0.65, 1.0),
        // Bianjing east arcade alcove
        (115.6, 0.0, 108.6, std::f32::consts::FRAC_PI_2, 1.0),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m47_rouge_atelier.clone()),
            Transform::from_xyz(rx, ry, rz)
                .with_rotation(Quat::from_rotation_y(ryaw))
                .with_scale(Vec3::splat(rsc)),
        ));
    }
    // M66: Protective 16-rib oiled-silk canopy shading the Zhouqiao cosmetics atelier + twin Bianjing merchant stalls
    commands.spawn((
        OverworldGroundSlab,
        WorldAssetRoot(tex.glb_market_parasol.clone()),
        Transform::from_xyz(0.5, 0.0, 26.5).with_scale(Vec3::splat(1.12)),
    ));
    for (mx, mz, myaw) in [
        (105.4f32, 111.8f32, -std::f32::consts::FRAC_PI_2),
        (116.4, 100.6, std::f32::consts::FRAC_PI_2),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m39_night_market_stall.clone()),
            Transform::from_xyz(mx, 0.0, mz).with_rotation(Quat::from_rotation_y(myaw)),
        ));
    }
    // 3. `雅乐古筝台` Carved Rosewood 13-Bridge *Guzheng* Music Pavilion Stages
    for (gx, gy, gz, gyaw, gsc) in [
        (
            -7.2f32,
            0.0f32,
            26.6f32,
            std::f32::consts::PI + 0.65,
            1.0f32,
        ),
        (115.2, 0.0, 105.8, std::f32::consts::FRAC_PI_2, 1.02),
        (5.4, 0.0, 158.2, std::f32::consts::PI - 0.48, 1.04),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m47_guzheng_stage.clone()),
            Transform::from_xyz(gx, gy, gz)
                .with_rotation(Quat::from_rotation_y(gyaw))
                .with_scale(Vec3::splat(gsc)),
        ));
    }
    // 4. `西湖油纸伞架` Painted Peach-Blossom & Celadon Oil-Paper Parasol Stands
    for (ux, uy, uz, uyaw, usc) in [
        (-5.8, 0.0, 156.8, std::f32::consts::PI + 0.50, 1.06),
        (107.2, 0.0, 111.0, -std::f32::consts::FRAC_PI_2, 1.04),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m47_parasol_stand.clone()),
            Transform::from_xyz(ux, uy, uz)
                .with_rotation(Quat::from_rotation_y(uyaw))
                .with_scale(Vec3::splat(usc)),
        ));
    }
    // 5. `流光锦绣彩幡` Embroidered Brocade Crane-Finial Silk Street Banners
    for (fx, fy, fz, fyaw) in [
        (-8.2, 0.0, 12.2, 0.0),
        (106.4, 0.0, 109.2, -std::f32::consts::FRAC_PI_2),
        (115.6, 0.0, 109.2, std::f32::consts::FRAC_PI_2),
        (-5.2, 0.0, 161.4, std::f32::consts::PI),
        (5.2, 0.0, 161.4, std::f32::consts::PI),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m47_silk_banner.clone()),
            Transform::from_xyz(fx, fy, fz).with_rotation(Quat::from_rotation_y(fyaw)),
        ));
    }
    // 6. `花朝宫灯彩楼` Song Festive Street Archways (`盛世太平` Calligraphy, 4.7 m clear span — M66 adds Bianjing Imperial Boulevard!)
    for (ax, ay, az, ayaw, asc) in [
        (
            hongqiao::SOUTH_ARCH_XZ.0,
            0.0,
            hongqiao::SOUTH_ARCH_XZ.1,
            std::f32::consts::PI,
            1.0,
        ),
        (0.0, 0.0, 162.8, std::f32::consts::PI, 1.0),
        (111.0, 0.0, 95.8, std::f32::consts::PI, 1.16),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m47_lantern_arch.clone()),
            Transform::from_xyz(ax, ay, az)
                .with_rotation(Quat::from_rotation_y(ayaw))
                .with_scale(Vec3::splat(asc)),
        ));
    }

    // Companion workshops in other districts.
    use std::f32::consts::{FRAC_PI_2, PI};
    for (model, x, z, yaw) in [
        (&tex.glb_m48_silk_loom, -7.4, 159., PI + 0.50),
        (&tex.glb_m48_dragon_kiln_rack, 106.6, 114.2, -FRAC_PI_2),
        (&tex.glb_m48_jade_lathe, 115.2, 114.2, -FRAC_PI_2),
        (&tex.glb_m48_tea_roaster, 1.6, 24.4, PI - 0.85),
        (&tex.glb_m48_herb_cabinet, 106.4, 98.4, -FRAC_PI_2),
        (&tex.glb_m48_dye_vats, 7.4, 159.8, PI - 0.55),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(model.clone()),
            Transform::from_xyz(x, 0., z).with_rotation(Quat::from_rotation_y(yaw)),
        ));
    }

    // --- 10c-m54. M54/M55 Sacred Mountains: Mt. Huashan (`西岳华山`) & Mt. Emei (`峨眉金顶云海`) ---
    // 1. Contorted Huashan Cliff Pines (`华山迎客苍松`) firmly anchored onto granite ledges & summits
    for (x, y, z, yaw, sc) in [
        (-209.5f32, 9.0f32, 172.0f32, 0.45f32, 1.35f32),
        (-194.2, 9.0, 175.5, -2.55, 1.25),
        (-206.8, 29.5, 161.5, 0.25, 1.45), // Anchored firmly on West Gorge cliff rim
        (-197.0, 27.5, 155.5, 2.85, 1.35), // Anchored firmly on East Gorge cliff rim
        (-205.2, 26.8, 143.0, 0.15, 1.36), // Anchored onto sculpted granite rock spur beside Canglongling!
        (-198.8, 28.4, 140.5, 3.00, 1.30), // Anchored onto sculpted granite rock spur beside Canglongling!
        (-213.5, 32.0, 122.0, 0.65, 1.55), // Framing Huashan Siguo Cliff (`思过崖`)
        (-190.5, 32.0, 122.5, -2.35, 1.48),
        (191.5, 12.0, 171.0, 0.50, 1.30), // Emei Elephant-Bathing Pool pines
        (210.5, 12.0, 172.0, -2.60, 1.28),
        (189.0, 36.0, 124.0, 0.72, 1.45), // Emei Sheshen Cliff summit pines
        (213.0, 36.0, 124.5, -2.42, 1.42),
        (193.2, 36.0, 118.2, 0.95, 1.18), // Framing Sheshen Cliff left overlook
        (208.8, 36.0, 118.2, -2.15, 1.18), // Framing Sheshen Cliff right overlook
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m54_cliff_pine.clone()),
            Transform::from_xyz(x, y, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(sc)),
        ));
    }
    // 1b. Warm Golden Mountain Shrine PointLights illuminating `千尺幢`, `回心亭`, `苍龙岭`, `华山剑碑` & `峨眉金顶`!
    for (lx, ly, lz, col, inten, rng) in [
        (
            -202.0f32,
            11.4f32,
            174.5f32,
            Color::srgb(1.00, 0.72, 0.34),
            14_000.0f32,
            16.0f32,
        ),
        (
            -202.0,
            14.8,
            164.5,
            Color::srgb(1.00, 0.74, 0.36),
            18_000.0,
            18.0,
        ),
        (
            -202.0,
            19.6,
            158.0,
            Color::srgb(1.00, 0.76, 0.40),
            18_000.0,
            18.0,
        ),
        (
            -202.0,
            27.6,
            143.0,
            Color::srgb(1.00, 0.78, 0.44),
            15_000.0,
            16.0,
        ),
        (
            -202.0,
            34.8,
            127.0,
            Color::srgb(1.00, 0.80, 0.42),
            20_000.0,
            22.0,
        ),
        (
            194.5,
            14.6,
            171.5,
            Color::srgb(1.00, 0.74, 0.36),
            14_000.0,
            16.0,
        ),
        (
            201.0,
            39.2,
            128.0,
            Color::srgb(1.00, 0.82, 0.44),
            24_000.0,
            24.0,
        ),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            PointLight {
                color: col,
                intensity: inten,
                range: rng,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(lx, ly, lz),
        ));
    }
    // 2. Forged Iron Chain Bollards (`千尺幢 & 苍龙岭 & 雷洞坪 铁索柱`) lining sheer stairs & ridges
    for step_i in 0..5usize {
        let t = step_i as f32 / 4.0;
        // Huashan `千尺幢` steep gorge iron chains (`z: 168 -> 156, y: 9.4 -> 21.4`)
        let hz = 168.0 - t * 12.0;
        let hy = 9.4 + t * 12.0;
        for sx in [-204.2f32, -199.8f32] {
            commands.spawn((
                OverworldGroundSlab,
                WorldAssetRoot(tex.glb_m54_iron_chain.clone()),
                Transform::from_xyz(sx, hy, hz).with_rotation(Quat::from_rotation_y(0.0)),
            ));
        }
        // Huashan `苍龙岭` knife-edge ridge iron chains (`z: 149 -> 137, y: 22.5 -> 31.5`)
        let cz = 149.0 - t * 12.0;
        let cy = 22.5 + t * 9.0;
        for sx in [-203.7f32, -200.3f32] {
            commands.spawn((
                OverworldGroundSlab,
                WorldAssetRoot(tex.glb_m54_iron_chain.clone()),
                Transform::from_xyz(sx, cy, cz).with_rotation(Quat::from_rotation_y(0.0)),
            ));
        }
        // Emei `雷洞坪` cloud-piercing stairs iron chains (`z: 164 -> 146, y: 13.5 -> 34.0`)
        let ez = 164.0 - t * 18.0;
        let ey = 13.5 + t * 20.5;
        for sx in [197.8f32, 204.2f32] {
            commands.spawn((
                OverworldGroundSlab,
                WorldAssetRoot(tex.glb_m54_iron_chain.clone()),
                Transform::from_xyz(sx, ey, ez).with_rotation(Quat::from_rotation_y(0.0)),
            ));
        }
    }
    // 3. Cantilevered Pilgrim Rest Pavilions (`回心亭`, `思过崖亭`, `洗象池亭`)
    for (x, y, z, yaw, sc) in [
        (-202.0f32, 9.0f32, 174.5f32, 0.0f32, 1.15f32), // Huashan `回心石亭`
        (-212.0, 32.0, 129.0, 0.40, 1.10),              // Huashan `思过崖观峰亭`
        (194.5, 12.0, 171.5, 0.25, 1.18),               // Emei `洗象池歇脚亭`
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m54_rest_pavilion.clone()),
            Transform::from_xyz(x, y, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(sc)),
        ));
    }
    // 4. Huashan Sword-Sect Compound (`华山剑碑` + `华山剑阁` + Hanging Bell + Braziers at y = 32.0 m!)
    commands.spawn((
        OverworldGroundSlab,
        WorldAssetRoot(tex.glb_m54_sword_stele.clone()),
        Transform::from_xyz(-202.0, 32.0, 124.5)
            .with_rotation(Quat::from_rotation_y(0.0))
            .with_scale(Vec3::splat(1.25)),
    ));
    commands.spawn((
        OverworldGroundSlab,
        WorldAssetRoot(tex.glb_hanging_bell.clone()),
        Transform::from_xyz(-193.5, 32.0, 128.5).with_scale(Vec3::splat(1.15)),
    ));
    for (bx, by, bz) in [
        (-206.5f32, 32.0f32, 129.5f32),
        (-197.5, 32.0, 129.5),
        (196.0, 36.0, 128.5),
        (206.0, 36.0, 128.5),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m44_incense_brazier.clone()),
            Transform::from_xyz(bx, by, bz).with_scale(Vec3::splat(1.15)),
        ));
    }
    // 5. Emei Golden Summit Sanctuary (`峨眉金顶华藏殿`, gleaming gilded bronze double-eave roof @ y = 36.0 m!)
    //    `yaw = 0.0` aligns Blender's ornate gilded doorway, balustrade steps & plaque straight toward `-Z` (`舍身崖`)!
    commands.spawn((
        OverworldGroundSlab,
        WorldAssetRoot(tex.glb_m54_emei_golden_hall.clone()),
        Transform::from_xyz(201.0, 36.0, 134.5)
            .with_rotation(Quat::from_rotation_y(0.0))
            .with_scale(Vec3::splat(1.42)),
    ));
    // M66: Warm golden sanctuary terrace sky-bounce light illuminating the north-facing `金顶华藏` plaque,
    // carved lattice mullions, pillars & steps (eliminating back-lit shadow crush on the summit sanctuary!)
    commands.spawn((
        OverworldGroundSlab,
        PointLight {
            color: Color::srgb(1.00, 0.88, 0.68),
            intensity: 54_000.0,
            range: 24.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(201.0, 40.5, 127.0),
    ));
    // Emei Golden Summit guardians facing `-Z` toward `舍身崖`, subtly angled inward toward central pilgrim stair axis
    for (lx, ly, lz, lyaw, use_cub) in [
        (196.2f32, 36.0f32, 125.0f32, -0.20f32, false),
        (205.8, 36.0, 125.0, 0.20, true),
    ] {
        let lion_h = if use_cub {
            tex.glb_stone_guardian_lion.clone()
        } else {
            tex.glb_m44_stone_lion.clone()
        };
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(lion_h),
            Transform::from_xyz(lx, ly, lz).with_rotation(Quat::from_rotation_y(lyaw)),
        ));
    }
    // 6. Emei Carved Stone Pilgrimage Incense Stupas (`洗象池石经幢`) along `九十九道拐`, `洗象池` & `舍身崖`
    for (x, y, z, yaw) in [
        (195.0f32, 0.0f32, 196.5f32, 0.0f32),
        (207.0, 0.0, 196.5, 0.0),
        (196.0, 6.2, 186.0, 0.4),
        (206.0, 6.2, 186.0, -0.4),
        (206.5, 12.0, 171.5, 0.2),
        (195.5, 22.0, 156.0, 0.0),
        (206.5, 22.0, 156.0, 0.0),
        (195.6, 36.0, 116.8, 0.0),
        (206.4, 36.0, 116.8, 0.0),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m54_incense_pagoda.clone()),
            Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(yaw)),
        ));
    }
    // 7. Sculpted Multi-Faceted Mesozoic Granite Monolith Spires & Canyon Crag Buttresses
    //    (replaces smooth cones & wraps vertical canyon faces in organic fractured Huashan/Emei cliffs!)
    let granite_spire_mat = tex.cinema_cliff_granite.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.98, 0.96, 0.92),
        0.84,
        0.02,
        1.08,
        0.95,
        1.22,
        0.52,
        0.68,
        2.20,
        0.85,
    );
    tracked_facades.push(granite_spire_mat.clone());
    let emei_crag_mat = tex.cinema_cliff_granite.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.72, 0.82, 0.68),
        0.86,
        0.01,
        1.05,
        1.15,
        1.15,
        0.55,
        0.60,
        2.20,
        1.05,
    );
    tracked_facades.push(emei_crag_mat.clone());
    let crag_meshes = [
        meshes.add(build_stratified_granite_peak_mesh(5501)),
        meshes.add(build_stratified_granite_peak_mesh(5502)),
        meshes.add(build_stratified_granite_peak_mesh(5503)),
    ];
    // 7a. Distant & flanking Huashan granite monolith spires + canyon-corner rock buttresses + Canglongling pine spurs
    for (idx, (sx, sy, sz, rx, h_s, rz, yaw)) in [
        // Towering outer Huashan monolith peaks (`莲花峰`, `落雁峰`, `玉女峰`)
        (
            -228.0f32, 0.0f32, 134.0f32, 14.0f32, 48.0f32, 13.0f32, 0.35f32,
        ),
        (-176.0, 0.0, 132.0, 13.0, 44.0, 12.5, -0.55),
        (-220.0, 0.0, 106.0, 15.5, 46.0, 13.5, 0.80),
        (-184.0, 0.0, 102.0, 14.5, 43.0, 13.0, -0.25),
        (-202.0, 0.0, 90.0, 18.0, 42.0, 15.0, 0.15),
        (-242.0, 0.0, 156.0, 15.0, 40.0, 13.5, 1.10),
        (-164.0, 0.0, 158.0, 14.0, 38.0, 13.0, -0.80),
        // Canyon-wall rock buttresses clothing the rectangular corners of `千尺幢` granite flanks
        // (seated strictly outside `回心石亭坪` x:-212..-192, z:169..180 for unobstructed sightlines!)
        (-221.5, 0.0, 168.5, 11.2, 33.5, 9.2, 0.20),
        (-182.5, 0.0, 168.5, 11.2, 31.5, 9.2, -0.35),
        (-226.0, 0.0, 162.0, 9.5, 34.0, 11.5, 0.90),
        (-178.0, 0.0, 162.0, 9.5, 32.0, 11.5, -0.95),
        (-216.0, 0.0, 153.5, 10.2, 33.0, 9.4, 1.45),
        (-188.0, 0.0, 153.5, 10.2, 31.0, 9.4, -1.25),
        // Solid granite cliff spurs rising directly underneath the two leaning `苍龙岭` cliff pines (ZERO floating!)
        (-205.5, 0.0, 143.0, 3.0, 27.6, 3.0, 0.40),
        (-198.5, 0.0, 140.5, 3.0, 29.2, 3.0, -0.70),
    ]
    .iter()
    .enumerate()
    {
        commands.spawn((
            OverworldGroundSlab,
            Mesh3d(crag_meshes[idx % crag_meshes.len()].clone()),
            MeshMaterial3d(granite_spire_mat.clone()),
            Transform::from_xyz(*sx, *sy, *sz)
                .with_rotation(Quat::from_rotation_y(*yaw))
                .with_scale(Vec3::new(*rx, *h_s, *rz)),
        ));
    }
    // 7b. Lush verdant Sichuan cliff crag buttresses clothing Mt. Emei's flanks & framing the Golden Summit horizon!
    for (idx, (sx, sy, sz, rx, h_s, rz, yaw)) in [
        (
            178.0f32, 0.0f32, 176.0f32, 13.0f32, 29.0f32, 11.5f32, 0.45f32,
        ),
        (224.0, 0.0, 176.0, 13.0, 30.0, 11.5, -0.45),
        (175.0, 0.0, 154.0, 14.5, 33.0, 13.0, 1.10),
        (227.0, 0.0, 154.0, 14.5, 34.0, 13.0, -1.10),
        (170.0, 0.0, 128.0, 15.0, 39.5, 13.5, 0.65),
        (232.0, 0.0, 128.0, 15.0, 41.0, 13.5, -0.65),
        (172.0, 0.0, 96.0, 18.0, 34.0, 16.0, 0.30),
        (230.0, 0.0, 96.0, 18.0, 35.0, 16.0, -0.30),
        (201.0, 0.0, 158.0, 12.0, 32.0, 10.0, 0.0),
    ]
    .iter()
    .enumerate()
    {
        commands.spawn((
            OverworldGroundSlab,
            Mesh3d(crag_meshes[(idx + 1) % crag_meshes.len()].clone()),
            MeshMaterial3d(emei_crag_mat.clone()),
            Transform::from_xyz(*sx, *sy, *sz)
                .with_rotation(Quat::from_rotation_y(*yaw))
                .with_scale(Vec3::new(*rx, *h_s, *rz)),
        ));
    }
    // 8. Multi-Layer Volumetric Golden Sea of Clouds (`金顶云海` at Mt. Emei & Valley Mist beneath Huashan `苍龙岭`)
    //    + Gossamer Concentric Emei Buddha's Halo (`峨眉佛光` / Brocken Spectre optical rings) off `舍身崖`!
    let cloud_gold_top_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.00, 0.92, 0.78, EMEI_CLOUD_PUFF_ALPHAS[0]),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let cloud_amber_mid_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.95, 0.88, 0.82, EMEI_CLOUD_PUFF_ALPHAS[1]),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let cloud_mist_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.86, 0.91, 0.96, EMEI_CLOUD_PUFF_ALPHAS[2]),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let cloud_puff_mesh = meshes.add(Sphere::new(1.0).mesh().ico(3).unwrap());
    // Emei Golden Sea of Clouds (`y = 25..32 m`, gossamer flattened ink-wash mountain mist beneath `舍身崖`, `V6c`)
    for (ci, (cx, cy, cz, rx, ry, rz)) in [
        (201.0f32, 23.2f32, 99.0f32, 16.0f32, 4.8f32, 13.0f32),
        (184.0, 25.4, 102.0, 17.5, 5.8, 14.0),
        (218.0, 25.8, 104.0, 17.5, 5.6, 14.5),
        (168.0, 23.8, 114.0, 16.0, 4.6, 13.0),
        (234.0, 24.0, 116.0, 16.0, 4.8, 13.0),
        (192.0, 26.8, 86.0, 19.0, 6.2, 15.0),
        (212.0, 27.2, 84.0, 18.5, 6.0, 14.5),
        (174.0, 24.6, 78.0, 21.0, 5.4, 16.0),
        (228.0, 25.0, 76.0, 21.0, 5.6, 16.0),
        (201.0, 21.8, 110.5, 13.5, 3.6, 9.5),
        (188.0, 22.8, 111.0, 12.0, 4.0, 9.0),
        (214.0, 23.0, 111.5, 12.0, 4.0, 9.0),
        (201.0, 26.2, 72.0, 24.0, 5.8, 16.5),
        (158.0, 24.2, 92.0, 20.0, 5.0, 16.0),
        (244.0, 24.5, 92.0, 20.0, 5.0, 16.0),
    ]
    .iter()
    .enumerate()
    {
        let mat = if ci % 2 == 0 {
            cloud_gold_top_mat.clone()
        } else {
            cloud_amber_mid_mat.clone()
        };
        commands.spawn((
            OverworldGroundSlab,
            SacredMountainCloudPuff,
            Mesh3d(cloud_puff_mesh.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(*cx, *cy + EMEI_CLOUD_PUFF_Y_LIFT_M, *cz).with_scale(Vec3::new(
                *rx * 1.12,
                *ry * EMEI_CLOUD_PUFF_Y_FLATTEN,
                *rz * 1.12,
            )),
            bevy::light::NotShadowCaster,
            bevy::light::NotShadowReceiver,
        ));
    }
    // Huashan Cool Granite Chasm Cloud-Mist (`y = 20..24 m`, gossamer flattened mist beneath `苍龙岭`, `V6c`)
    for (cx, cy, cz, rx, ry, rz) in [
        (-216.0f32, 16.5f32, 142.0f32, 14.0f32, 3.6f32, 14.0f32),
        (-188.0, 16.0, 144.0, 14.0, 3.4, 14.0),
        (-202.0, 18.0, 106.0, 26.0, 4.8, 16.0),
        (-226.0, 19.5, 112.0, 18.0, 4.2, 14.0),
        (-178.0, 19.0, 112.0, 18.0, 4.0, 14.0),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            SacredMountainCloudPuff,
            Mesh3d(cloud_puff_mesh.clone()),
            MeshMaterial3d(cloud_mist_mat.clone()),
            Transform::from_xyz(cx, cy + EMEI_CLOUD_PUFF_Y_LIFT_M, cz).with_scale(Vec3::new(
                rx * 1.12,
                ry * EMEI_CLOUD_PUFF_Y_FLATTEN,
                rz * 1.12,
            )),
            bevy::light::NotShadowCaster,
            bevy::light::NotShadowReceiver,
        ));
    }
    // Gossamer Atmospheric Emei Buddha's Halo (`峨眉佛光` / Brocken Spectre delicate concentric optical rings!)
    // Bevy 0.20 `Torus::new(inner_radius, outer_radius)` -> delicate 0.18..0.24 m thin ethereal rings!
    for (inner_r, outer_r, col) in [
        (3.88f32, 4.14f32, Color::srgba(1.00, 0.80, 0.34, 0.36)),
        (4.18, 4.42, Color::srgba(0.60, 0.94, 0.66, 0.28)),
        (4.46, 4.68, Color::srgba(0.50, 0.78, 1.00, 0.24)),
        (4.72, 4.92, Color::srgba(0.84, 0.62, 0.98, 0.18)),
    ] {
        let halo_mat = materials.add(StandardMaterial {
            base_color: col,
            emissive: LinearRgba::new(
                col.to_srgba().red * 1.9,
                col.to_srgba().green * 1.9,
                col.to_srgba().blue * 1.9,
                1.0,
            ),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
        commands.spawn((
            OverworldGroundSlab,
            Mesh3d(meshes.add(Torus::new(inner_r, outer_r))),
            MeshMaterial3d(halo_mat),
            Transform::from_xyz(201.0, 32.2, 102.5)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ));
    }

    // --- 10c-m56. Region 12: Quanzhou Maritime Silk Road Port (`泉州刺桐港 · 市舶司`) & 3D Weather Pool ---
    // 1. Deep-emerald South China Sea harbor water (`泉州刺桐湾`, strictly ABOVE the `0.0 m` overworld
    //    slab at `y = +0.08 m`, spanning `x: -20..128 m, z: -279..-167 m` beneath the `0.26 m` stone quay
    //    and `0.50 m` timber jetties so all 3 Song *Fuchuan* ocean junks float on refractive sea water!)
    let harbor_water_mat = water_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgba(0.018, 0.165, 0.245, 0.96),
            perceptual_roughness: 0.06,
            reflectance: 0.92,
            alpha_mode: AlphaMode::Blend,
            ..default()
        },
        extension: SongWaterExt {
            water: SongWaterParams {
                deep_color: Vec4::new(0.008, 0.065, 0.135, 1.0),
                shallow_color: Vec4::new(0.022, 0.155, 0.220, 0.96),
                // Low foam coefficient (`0.04`) & deep-sea bias (`0.03`) so the 0.08m slab reads as deep South China Sea!
                flow_params: Vec4::new(0.45, 0.36, 0.04, 0.28),
                bounds_z: Vec4::new(-999.0, 999.0, 0.03, 0.0),
                ..default()
            },
            water_normal_map: tex.water_normal.clone(),
        },
    });
    commands.spawn((
        OverworldGroundSlab,
        Mesh3d(tiled_plane(meshes, 148.0, 112.0, 22.0, 16.0)),
        MeshMaterial3d(harbor_water_mat.clone()),
        Transform::from_xyz(54.0, 0.08, -223.0),
    ));
    // Sculpted granite seawall parapet coping & jetty timber pilings standing into the emerald bay
    let seawall_stone_mat = tex.cinema_flagstone.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.72, 0.71, 0.68),
        0.84,
        0.0,
        1.15,
        1.15,
        0.95,
        0.90,
        0.62,
        1.40,
        0.95,
    );
    tracked_facades.push(seawall_stone_mat.clone());
    let piling_wood_mat =
        tex.cinema_harbor_timber
            .to_material(materials, Color::srgb(0.52, 0.42, 0.34), 0.86, 0.0);
    let seawall_mesh = meshes.add(Cuboid::new(72.0, 0.36, 1.2));
    let piling_mesh = meshes.add(Cylinder::new(0.16, 0.82));
    commands.spawn((
        OverworldGroundSlab,
        Mesh3d(seawall_mesh),
        MeshMaterial3d(seawall_stone_mat),
        Transform::from_xyz(54.0, 0.18, -168.2),
    ));
    for jx in [36.4f32, 43.6, 64.4, 71.6] {
        for jz in [-172.0f32, -179.0, -186.0, -193.2] {
            commands.spawn((
                OverworldGroundSlab,
                Mesh3d(piling_mesh.clone()),
                MeshMaterial3d(piling_wood_mat.clone()),
                Transform::from_xyz(jx, 0.36, jz),
            ));
        }
    }
    // 2. Maritime Trade Superintendency Hall (`泉州市舶司官厅`) elevated flush on the `0.26 m` stone quay!
    commands.spawn((
        OverworldGroundSlab,
        WorldAssetRoot(tex.glb_m56_shibosi_hall.clone()),
        Transform::from_xyz(54.0, 0.28, -153.5)
            .with_rotation(Quat::from_rotation_y(0.0))
            .with_scale(Vec3::splat(1.26)),
    ));
    // 3. Twin 5-storey Quanzhou Kaiyuan-style Granite Harbor Pagodas (`泉州东西石塔`, 17 m maritime beacons!)
    for (px, pz, pyaw) in [(27.5f32, -156.5f32, 0.18f32), (80.5, -156.5, -0.18)] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m56_stone_pagoda.clone()),
            Transform::from_xyz(px, 0.28, pz)
                .with_rotation(Quat::from_rotation_y(pyaw))
                .with_scale(Vec3::splat(1.06)),
        ));
    }
    // 3b. M66: Maritime Guardian Stone Lions flanking `市舶司` Customs Hall entrance (facing `-Z` toward harbor bay!)
    for (lx, lz, lyaw, use_cub) in [
        (48.2f32, -159.4f32, -0.16f32, false),
        (59.8, -159.4, 0.16, true),
    ] {
        let lion_h = if use_cub {
            tex.glb_stone_guardian_lion.clone()
        } else {
            tex.glb_m44_stone_lion.clone()
        };
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(lion_h),
            Transform::from_xyz(lx, 0.28, lz).with_rotation(Quat::from_rotation_y(lyaw)),
        ));
    }
    // 4. Four Song Counterweight Timber Dockside Cranes (M66: jib booms swing OUTWARD directly over the berthed Fuchuan ships,
    //    keeping both central timber jetty promenades completely unobstructed!)
    for (cx, cy, cz, cyaw) in [
        (37.4f32, 0.50f32, -177.5f32, 1.48f32),
        (37.4, 0.50, -187.5, 1.66),
        (70.6, 0.50, -177.5, -1.48),
        (70.6, 0.50, -187.5, -1.66),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m56_harbor_crane.clone()),
            Transform::from_xyz(cx, cy, cz)
                .with_rotation(Quat::from_rotation_y(cyaw))
                .with_scale(Vec3::splat(1.04)),
        ));
    }
    // 5. Three Ocean-Going Northern Song *Fuchuan* Merchant Junks (`大宋福船`) floating directly on the `0.08 m` sea!
    for (idx, (jx, jy, jz, jyaw, jsc)) in [
        (29.8f32, 0.04f32, -184.5f32, 0.14f32, 1.08f32),
        (78.2, 0.04, -184.5, -0.16, 1.08),
        (54.0, 0.04, -206.5, 1.18, 1.28),
    ]
    .iter()
    .enumerate()
    {
        commands.spawn((
            OverworldGroundSlab,
            HarborJunkVis {
                base_pos: Vec3::new(*jx, *jy, *jz),
                base_yaw: *jyaw,
                phase: idx as f32 * 2.1,
                scale: *jsc,
            },
            WorldAssetRoot(tex.glb_m56_fuchuan_junk.clone()),
            Transform::from_xyz(*jx, *jy, *jz)
                .with_rotation(Quat::from_rotation_y(*jyaw))
                .with_scale(Vec3::splat(*jsc)),
        ));
    }
    // 6. Warm Coastal Harbor Beacon & Customs Plaza PointLights
    for (lx, ly, lz, inten, rng) in [
        (54.0f32, 4.2f32, -159.0f32, 22_000.0f32, 24.0f32),
        (27.5, 15.5, -156.5, 18_000.0, 22.0),
        (80.5, 15.5, -156.5, 18_000.0, 22.0),
        (40.0, 3.6, -182.0, 14_000.0, 18.0),
        (68.0, 3.6, -182.0, 14_000.0, 18.0),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            PointLight {
                color: Color::srgb(1.00, 0.78, 0.38),
                intensity: inten,
                range: rng,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(lx, ly, lz),
        ));
    }
    // 7. M59 Region 13 — Songshan Shaolin Monastery & Bodhidharma Cave (`嵩山少林 · 达摩石窟`)!
    // 7a. Twin UNESCO Pagoda Forest clusters (`少林塔林`) flanking the lower monastery courtyard (`0 m`)
    for (px, pz, pyaw) in [(-222.5f32, -151.0f32, 0.22f32), (-193.5, -151.0, -0.22)] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m59_pagoda_forest.clone()),
            Transform::from_xyz(px, 0.04, pz)
                .with_rotation(Quat::from_rotation_y(pyaw))
                .with_scale(Vec3::splat(1.12)),
        ));
    }
    // 7b. Two *Meihuazhuang* plum-blossom balance stake & bronze temple bell training yards (`14.0 m`)
    for (sx, sz, syaw) in [
        (-220.0f32, -178.0f32, 0.0f32),
        (-196.0, -178.0, std::f32::consts::PI),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m59_training_stakes.clone()),
            Transform::from_xyz(sx, 14.02, sz)
                .with_rotation(Quat::from_rotation_y(syaw))
                .with_scale(Vec3::splat(1.06)),
        ));
    }
    // 7c. Monumental double-eave `大雄宝殿` (facing `+Z` toward ascending pilgrims via `PI` rotation;
    // shifted cleanly back to `-206.8` @ `0.96` so front stairs end at `-200.57` with zero courtyard clipping!)
    commands.spawn((
        OverworldGroundSlab,
        WorldAssetRoot(tex.glb_m59_daxiong_hall.clone()),
        Transform::from_xyz(-208.0, 26.02, -206.8)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI))
            .with_scale(Vec3::splat(0.96)),
    ));
    // M66: Welcoming guardian stone lions flanking Shaolin Mountain Gate `石牌坊` (facing `+Z` south!)
    for (lx, lz, yaw, use_cub) in [
        (-213.6f32, -144.8f32, std::f32::consts::PI - 0.16, false),
        (-202.4, -144.8, std::f32::consts::PI + 0.16, true),
    ] {
        let lion_h = if use_cub {
            tex.glb_stone_guardian_lion.clone()
        } else {
            tex.glb_m44_stone_lion.clone()
        };
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(lion_h),
            Transform::from_xyz(lx, 0.04, lz)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(1.06)),
        ));
    }
    // Guardian stone lions & gilded bronze incense censers flanking the `大雄宝殿` martial terrace (`26.0 m`)
    // M66 root-cause fix: `PI ± 0.18` faces `+Z` outward toward ascending pilgrims (previously `±0.15` faced temple wall!)
    for (lx, lz, yaw, use_cub) in [
        (-214.5f32, -198.2f32, std::f32::consts::PI - 0.18, false),
        (-201.5, -198.2, std::f32::consts::PI + 0.18, true),
    ] {
        let lion_h = if use_cub {
            tex.glb_stone_guardian_lion.clone()
        } else {
            tex.glb_m44_stone_lion.clone()
        };
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(lion_h),
            Transform::from_xyz(lx, 26.02, lz)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(1.08)),
        ));
    }
    for (bx, bz) in [(-213.2f32, -200.0f32), (-202.8, -200.0), (-210.8, -216.2)] {
        let by = if bz < -210.0 { 34.02 } else { 26.02 };
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m44_incense_brazier.clone()),
            Transform::from_xyz(bx, by, bz).with_scale(Vec3::splat(1.15)),
        ));
    }
    // 7d. `五乳峰 · 达摩面壁石窟` (`34.0 m`, facing `+Z` toward pilgrims!)
    commands.spawn((
        OverworldGroundSlab,
        WorldAssetRoot(tex.glb_m59_dharma_cave.clone()),
        Transform::from_xyz(-208.0, 34.02, -219.6)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI))
            .with_scale(Vec3::splat(1.22)),
    ));
    // 7e. Stratified Songshan quartz-sandstone mountain peaks flanking the monastery & Wuru Peak
    let songshan_peak_mesh = meshes.add(build_stratified_granite_peak_mesh(5901));
    let songshan_peak_mat = tex.cinema_cliff_granite.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.80, 0.74, 0.66),
        0.86,
        0.0,
        1.10,
        0.95,
        1.25,
        0.50,
        0.72,
        2.40,
        0.85,
    );
    tracked_facades.push(songshan_peak_mat.clone());
    for (mx, my, mz, msx, msy, msz, myaw) in [
        (
            -241.0f32, 0.0f32, -188.0f32, 13.5f32, 42.0f32, 13.0f32, 0.4f32,
        ),
        (-175.0, 0.0, -188.0, 13.0, 40.0, 12.5, -0.5),
        (-237.0, 0.0, -219.0, 15.0, 48.0, 14.0, 0.8),
        (-179.0, 0.0, -219.0, 14.5, 46.0, 13.5, -0.7),
        (-208.0, 0.0, -238.0, 18.0, 52.0, 15.0, 0.1),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            Mesh3d(songshan_peak_mesh.clone()),
            MeshMaterial3d(songshan_peak_mat.clone()),
            Transform::from_xyz(mx, my, mz)
                .with_rotation(Quat::from_rotation_y(myaw))
                .with_scale(Vec3::new(msx, msy, msz)),
        ));
    }
    // 7f. Warm Monastery Sanctuary & Dharma Cave PointLights
    for (lx, ly, lz, inten, rng) in [
        (-208.0f32, 4.4f32, -148.0f32, 18_000.0f32, 22.0f32),
        (-208.0, 17.8, -178.0, 20_000.0, 22.0),
        (-208.0, 30.8, -198.0, 28_000.0, 26.0),
        (-208.0, 38.2, -217.0, 24_000.0, 24.0),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            PointLight {
                color: Color::srgb(1.00, 0.80, 0.42),
                intensity: inten,
                range: rng,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(lx, ly, lz),
        ));
    }

    // 8. M56 Zero-Allocation 3D GPU Weather Particle Pool (96 delicate rain streaks / alpine snowflakes, `ODY-V12`)
    let weather_drop_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let weather_drop_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.84, 0.90, 0.98, RAIN_STREAK_ALPHA),
        emissive: LinearRgba::BLACK,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    for i in 0..96u16 {
        let fi = f32::from(i);
        let sx = ((fi * 17.31).sin()) * 16.5;
        let sz = ((fi * 23.77).cos()) * 16.5;
        let sy = ((fi * 7.13).sin() * 0.5 + 0.5) * 16.0;
        commands.spawn((
            WeatherParticleVis {
                idx: i,
                seed_x: sx,
                seed_z: sz,
                seed_y: sy,
            },
            Mesh3d(weather_drop_mesh.clone()),
            MeshMaterial3d(weather_drop_mat.clone()),
            Transform::from_xyz(0.0, -40.0, 0.0),
            Visibility::Hidden,
        ));
    }

    sky::lanterns(commands, meshes, materials, &tex.lantern_paper);

    // --- 10d. M39 Rich Northern Song Calligraphic Signage (`匾额 / 酒旗 / 楹联 / 水牌 / 中堂画轴`) BOTH Outdoors & Indoors! ---
    let sign_quad = meshes.add(Rectangle::new(1.0, 1.0));
    let sign_pole_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.26, 0.16, 0.09),
        perceptual_roughness: 0.86,
        reflectance: 0.22,
        ..default()
    });
    let sign_mats: [Handle<StandardMaterial>; 14] = std::array::from_fn(|idx| {
        let is_cloth = (6..=9).contains(&idx);
        materials.add(StandardMaterial {
            base_color_texture: Some(tex.m39_signage[idx].clone()),
            perceptual_roughness: if is_cloth { 0.90 } else { 0.68 },
            reflectance: if is_cloth { 0.20 } else { 0.28 },
            cull_mode: None,
            // Subtle warm museum readability under indoor/dusk lanterns without neon washout
            emissive: LinearRgba::new(0.045, 0.038, 0.026, 1.0),
            ..default()
        })
    });
    let spawn_sign = |commands: &mut Commands,
                      mat_idx: usize,
                      pos: Vec3,
                      yaw: f32,
                      w: f32,
                      h: f32,
                      with_pole: bool| {
        commands.spawn((
            OverworldGroundSlab,
            Mesh3d(sign_quad.clone()),
            MeshMaterial3d(sign_mats[mat_idx].clone()),
            Transform::from_translation(pos)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::new(w, h, 1.0)),
        ));
        if with_pole {
            let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
            let back = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
            if w > 1.5 {
                // Wide Song street plaque (`州桥夜市` / `建盏茶坊`): authentic twin side archway posts so
                // ZERO vertical pole ever crosses in front of the golden calligraphy characters!
                for side in [-1.0f32, 1.0f32] {
                    let p_xz = pos + right * (side * w * 0.51);
                    commands.spawn((
                        OverworldGroundSlab,
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(sign_pole_mat.clone()),
                        Transform::from_xyz(p_xz.x, (pos.y + h * 0.56) * 0.5, p_xz.z)
                            .with_scale(Vec3::new(0.055, pos.y + h * 0.56, 0.055)),
                    ));
                }
            } else {
                // Vertical shop flag / wine banner (`酒旗`): timber mast set cleanly 0.08 m behind cloth!
                let p_xz = pos + back * m(layout::FLAG_OFFSET);
                commands.spawn((
                    OverworldGroundSlab,
                    Mesh3d(cyl_m.clone()),
                    MeshMaterial3d(sign_pole_mat.clone()),
                    Transform::from_xyz(p_xz.x, (pos.y + h * 0.56) * 0.5, p_xz.z)
                        .with_scale(Vec3::new(0.042, pos.y + h * 0.56, 0.042)),
                ));
            }
            commands.spawn((
                OverworldGroundSlab,
                Mesh3d(cyl_m.clone()),
                MeshMaterial3d(sign_pole_mat.clone()),
                Transform::from_xyz(pos.x, pos.y + h * 0.52, pos.z)
                    .with_rotation(
                        Quat::from_rotation_y(yaw)
                            * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                    )
                    .with_scale(Vec3::new(0.036, w * 1.16, 0.036)),
            ));
        }
    };

    // EXTERIOR GRAND PLAQUES (`匾额`), DOORWAY COUPLETS (`楹联`) & STREET BANNERS (`酒旗 / 招幌`):
    // 1. `清河酒楼` Main Street South Facade (`z = 0.5 m`): grand plaque cleanly framed below eave beam + twin crimson doorway couplets + tall wine flag!
    spawn_sign(
        commands,
        0,
        Vec3::new(-4.40, 2.74, 0.78),
        0.0,
        2.50,
        0.78,
        false,
    );
    spawn_sign(
        commands,
        10,
        Vec3::new(-6.05, 1.56, 0.72),
        0.0,
        0.40,
        1.44,
        false,
    );
    spawn_sign(
        commands,
        11,
        Vec3::new(-2.75, 1.56, 0.72),
        0.0,
        0.40,
        1.44,
        false,
    );
    let sign_pos = |(x, z), h| Vec3::new(m(x), h, m(z));
    spawn_sign(
        commands,
        7,
        sign_pos(layout::WINE_FLAG, 2.35),
        0.,
        0.72,
        1.72,
        true,
    );
    spawn_sign(
        commands,
        6,
        sign_pos(layout::BREAKFAST_FLAG, 2.05),
        0.,
        0.68,
        1.64,
        true,
    );
    let plaque = layout::TEA_SIGN;
    spawn_sign(
        commands,
        1,
        sign_pos(
            (plaque.centre.0, plaque.centre.1 + plaque.half.1 + 1),
            m(layout::PLAQUE_BOTTOM + layout::PLAQUE_TOP) * 0.5,
        ),
        0.,
        m(plaque.half.0 * 2 - 86),
        m(layout::PLAQUE_TOP - layout::PLAQUE_BOTTOM - 86),
        false,
    );
    spawn_sign(
        commands,
        8,
        sign_pos(layout::TEA_FLAG, 2.05),
        0.,
        0.68,
        1.64,
        true,
    );
    // 4. `州桥夜市` Hongqiao South Plaza Overhead Plaque + Ice-Drink & Snack Banners (100% willow-free plaza!)
    spawn_sign(
        commands,
        5,
        Vec3::new(-4.20, 3.05, 24.30),
        std::f32::consts::PI,
        2.65,
        0.92,
        true,
    );
    spawn_sign(
        commands,
        9,
        Vec3::new(-0.15, 2.05, 24.50),
        std::f32::consts::PI + 0.18,
        0.68,
        1.64,
        true,
    );
    spawn_sign(
        commands,
        6,
        Vec3::new(-8.25, 2.05, 24.50),
        std::f32::consts::PI - 0.16,
        0.68,
        1.64,
        true,
    );
    // 5. `回春堂药坊`, `玄铁打铁铺` & `栖霞书院` Exterior Plaques
    spawn_sign(
        commands,
        2,
        Vec3::new(28.5, 2.94, -2.16),
        0.0,
        2.35,
        0.82,
        false,
    );
    spawn_sign(
        commands,
        3,
        Vec3::new(38.1, 2.90, -2.16),
        0.0,
        2.35,
        0.82,
        false,
    );
    spawn_sign(
        commands,
        4,
        Vec3::new(21.0, 3.12, 31.10),
        std::f32::consts::PI,
        2.45,
        0.86,
        false,
    );

    // INTERIOR CALLIGRAPHY SCROLLS (`中堂立轴`), TAVERN MENU BOARDS (`樊楼时令水牌`) & INDOOR FEASTS:
    // 6. Inside `清河酒楼 1F 大堂` (solid north plaster walls `x in [-12..-6]` and `[-3..0.3]` + east partition wall `x = 0.28` — 100% clear of stairs & folding screens!)
    spawn_sign(
        commands,
        12,
        Vec3::new(-1.35, 1.82, -12.16),
        0.0,
        1.42,
        1.90,
        false,
    ); // `樊楼正店 · 时令水牌` squarely on solid north-east plaster wall!
    spawn_sign(
        commands,
        13,
        Vec3::new(-7.60, 1.84, -12.16),
        0.0,
        1.28,
        1.92,
        false,
    ); // `大江东去 / 东坡猪肉颂` silk scroll on solid north-west plaster wall!
    spawn_sign(
        commands,
        0,
        Vec3::new(-4.50, 2.96, -12.14),
        0.0,
        2.20,
        0.72,
        false,
    ); // Indoor gilt plaque cleanly framed above north doorway lintel
    spawn_sign(
        commands,
        13,
        Vec3::new(0.28, 1.84, -7.20),
        -std::f32::consts::FRAC_PI_2,
        1.28,
        1.92,
        false,
    ); // Side partition Su Dongpo scroll right beside the east flagship banquet table!
    // Wave-14 (`M122`, `sota_vfx_16`): Dress the solid north-east partition wall
    // (`x = 0.38..0.62, z = -12.2..-8.2`) and central grand-aisle planks of `清河酒楼 1F 大堂`
    // with authentic Northern Song tavern carpentry (`隔扇护墙 / 水牌`) and a woven Song brocade
    // aisle runner (`NotShadowCaster`, zero walk-space or table overlap) so `center_flat < 28%`!
    spawn_sign(
        commands,
        12,
        Vec3::new(TAVERN_1F_EAST_PARTITION_DRESSING_X_M - 0.03, 1.82, -10.20),
        -std::f32::consts::FRAC_PI_2,
        1.24,
        1.84,
        false,
    );
    let tavern_gilt_trim_mat =
        tex.brass
            .to_material(materials, Color::srgb(0.82, 0.64, 0.28), 0.38, 0.72);
    // Flush carved dark-timber wainscoting dado rail, upper frieze cornice & 4 vertical Song mullions
    for &(y_pos, h_size, z_pos, d_size) in &[
        (0.92f32, 0.09f32, -10.20f32, 3.70f32),
        (2.68, 0.10, -10.20, 3.70),
        (0.46, 0.84, -11.45, 0.74),
        (0.46, 0.84, -8.95, 0.74),
        (1.40, 2.66, -11.85, 0.07),
        (1.40, 2.66, -11.05, 0.07),
        (1.40, 2.66, -9.35, 0.07),
        (1.40, 2.66, -8.55, 0.07),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            bevy::light::NotShadowCaster,
            Mesh3d(cube_m.clone()),
            MeshMaterial3d(dark_timber_mat.clone()),
            Transform::from_xyz(TAVERN_1F_EAST_PARTITION_DRESSING_X_M, y_pos, z_pos)
                .with_scale(Vec3::new(0.055, h_size, d_size)),
        ));
    }
    // Flanking Song gilt-bronze lattice transoms breaking up the upper plaster bays
    for &z_bay in &[-11.45f32, -8.95f32] {
        for &y_bar in &[1.62f32, 2.26f32] {
            commands.spawn((
                OverworldGroundSlab,
                bevy::light::NotShadowCaster,
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(tavern_gilt_trim_mat.clone()),
                Transform::from_xyz(TAVERN_1F_EAST_PARTITION_DRESSING_X_M - 0.015, y_bar, z_bay)
                    .with_scale(Vec3::new(0.032, 0.055, 0.68)),
            ));
        }
    }
    // Woven Northern Song crimson-gold brocade grand-aisle runner down `清河酒楼 1F 大堂`
    let tavern_runner_mat =
        tex.char_song_brocade
            .to_material(materials, Color::srgb(0.68, 0.24, 0.18), 0.78, 0.0);
    let (rx, rz) = TAVERN_1F_AISLE_RUNNER_XZ;
    commands.spawn((
        OverworldGroundSlab,
        bevy::light::NotShadowCaster,
        Mesh3d(tiled_plane(meshes, 1.65, 5.80, 2.0, 6.0)),
        MeshMaterial3d(tavern_runner_mat),
        Transform::from_xyz(rx, 0.058, rz),
    ));
    for sx in [rx - 0.84, rx + 0.84] {
        commands.spawn((
            OverworldGroundSlab,
            bevy::light::NotShadowCaster,
            Mesh3d(tiled_plane(meshes, 0.09, 5.80, 1.0, 8.0)),
            MeshMaterial3d(tavern_gilt_trim_mat.clone()),
            Transform::from_xyz(sx, 0.060, rz),
        ));
    }
    // Indoor 1F Flagship Banquet Feasts (`(-2.2, -4.8)` & `(-8.8, -6.4)`) are parented directly
    // beneath their real `PropKind::TeaTable` `PropIntactRoot` below so breaking the table drops/
    // hides the tabletop dishes atomically (zero mid-air floating tabletop/plates!).
    // 7. Inside `清河酒楼 2F 临江雅阁` (`y = 3.45 m` floor)
    spawn_sign(
        commands,
        13,
        Vec3::new(-4.40, 5.18, -12.12),
        0.0,
        1.28,
        1.92,
        false,
    );
    spawn_sign(
        commands,
        1,
        Vec3::new(-7.40, 5.45, -12.12),
        0.0,
        1.95,
        0.68,
        false,
    );
    // 8. Inside `回春堂药坊` & `玄铁打铁铺` & `栖霞书院` interior walls
    spawn_sign(
        commands,
        2,
        Vec3::new(28.5, 2.35, -10.86),
        0.0,
        2.10,
        0.74,
        false,
    );
    spawn_sign(
        commands,
        13,
        Vec3::new(26.2, 1.75, -10.86),
        0.0,
        1.15,
        1.72,
        false,
    );
    spawn_sign(
        commands,
        3,
        Vec3::new(38.1, 2.35, -10.46),
        0.0,
        2.10,
        0.74,
        false,
    );
    spawn_sign(
        commands,
        13,
        Vec3::new(21.0, 1.90, 36.80),
        std::f32::consts::PI,
        1.26,
        1.88,
        false,
    );
    let curb_mat = parapet_mat.clone();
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
        tex.cliff_strata
            .to_material(materials, Color::srgb(0.76, 0.78, 0.74), 0.90, 0.0);
    let desert_rock_mat =
        tex.cliff_strata
            .to_material(materials, Color::srgb(0.92, 0.62, 0.44), 0.88, 0.0);
    for rock in &scene.rocks {
        let sc = rock.scale_bps as f32 / 10_000.0;
        let ry = m(scene.terrain_height_at(rock.x_mm, rock.z_mm, 30_000).0);
        if rock.is_taihu {
            commands.spawn((
                WorldAssetRoot(tex.glb_taihu_rock.clone()),
                Transform::from_xyz(m(rock.x_mm), ry - 0.02, m(rock.z_mm))
                    .with_rotation(yaw_to_quat(rock.yaw_u16))
                    .with_scale(Vec3::splat(sc)),
            ));
        } else {
            let is_arid = scene
                .geo_field
                .sample_ecology(rock.x_mm, rock.z_mm)
                .is_some_and(|(_, b)| {
                    matches!(b, GeoBiome::DesertDune | GeoBiome::SandstoneYardang)
                });
            commands.spawn((
                Mesh3d(boulder_m.clone()),
                MeshMaterial3d(if is_arid {
                    desert_rock_mat.clone()
                } else {
                    moss_rock_mat.clone()
                }),
                Transform::from_xyz(m(rock.x_mm), ry + sc * 0.28, m(rock.z_mm))
                    .with_rotation(yaw_to_quat(rock.yaw_u16))
                    .with_scale(Vec3::new(sc * 1.15, sc * 0.68, sc * 0.92)),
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

    // --- 12. Golden Wheat Terraces, Contoured Tea-Bush Rows & Medicinal Herb Beds (`ODY-V14`) ---
    // Low dark tilled soil ridges topped with curved multi-blade botanical tufts (zero raw neon cubes!).
    let understory_mesh = meshes.add(build_curved_single_tuft_mesh());
    let crop_soil_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.26, 0.20, 0.14),
        perceptual_roughness: 0.95,
        reflectance: 0.18,
        ..default()
    });
    let make_crop_tuft_mat = |mats: &mut Assets<StandardMaterial>, tint: [f32; 3]| {
        mats.add(StandardMaterial {
            base_color: Color::srgb(tint[0], tint[1], tint[2]),
            base_color_texture: Some(tex.prairie_understory.diffuse.clone()),
            occlusion_texture: Some(tex.prairie_understory.arm.clone()),
            perceptual_roughness: 0.90,
            reflectance: 0.20,
            alpha_mode: AlphaMode::Mask(0.38),
            cull_mode: None,
            double_sided: true,
            ..default()
        })
    };
    let wheat_mat = make_crop_tuft_mat(materials, [0.76, 0.62, 0.24]);
    let tea_mat = make_crop_tuft_mat(materials, [0.24, 0.46, 0.22]);
    let herb_a = make_crop_tuft_mat(materials, [0.30, 0.50, 0.34]);
    let herb_b = make_crop_tuft_mat(materials, [0.46, 0.40, 0.54]);
    for (cp_idx, cp) in scene.crops.iter().enumerate() {
        let w = m(cp.max_x - cp.min_x);
        let d = m(cp.max_z - cp.min_z);
        let cx = m(cp.min_x + cp.max_x) * 0.5;
        let x0 = m(cp.min_x);
        let rows = usize::from(cp.rows.max(1));
        let pitch = d / rows as f32;
        let tufts_per_row = ((w / 0.92).round() as usize).clamp(2, 16);
        let step_x = w / tufts_per_row as f32;
        for r in 0..rows {
            let rz = m(cp.min_z) + (r as f32 + 0.5) * pitch;
            let (mat, h, thick) = match cp.style {
                CropStyle::GoldenWheat => (wheat_mat.clone(), 0.78, pitch * 0.62),
                CropStyle::TeaHedge => (tea_mat.clone(), 0.66, pitch * 0.58),
                CropStyle::MedicinalHerb => (
                    if r % 2 == 0 {
                        herb_a.clone()
                    } else {
                        herb_b.clone()
                    },
                    0.44,
                    pitch * 0.52,
                ),
            };
            // Grounded dark tilled soil bed ridge
            commands.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(crop_soil_mat.clone()),
                Transform::from_xyz(cx, 0.06, rz).with_scale(Vec3::new(w, 0.12, thick)),
            ));
            // Multi-blade botanical crop tufts arrayed along the soil ridge
            for k in 0..tufts_per_row {
                let tx = x0 + (k as f32 + 0.5) * step_x;
                let hash = ((cp_idx * 31 + r * 17 + k * 13) as f32 * 0.618_034).fract();
                let tuft_w = (step_x * 1.15).clamp(0.58, 1.18);
                let tuft_h = h * (0.88 + hash * 0.24);
                let tuft_d = (thick * 1.12).clamp(0.42, 1.05);
                commands.spawn((
                    Mesh3d(understory_mesh.clone()),
                    MeshMaterial3d(mat.clone()),
                    bevy::light::NotShadowCaster,
                    Transform::from_xyz(tx, 0.10, rz)
                        .with_rotation(Quat::from_rotation_y(hash * TAU))
                        .with_scale(Vec3::new(tuft_w, tuft_h, tuft_d)),
                ));
            }
        }
    }

    // --- 13. Rustic Timber & Bamboo Pasture Fences ---
    let bamboo_mat =
        tex.oak_bark_pbr
            .to_material(materials, Color::srgb(0.36, 0.48, 0.28), 0.72, 0.0);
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

    // Linen and timber share the same bearing lines as the street survey.
    awning::spawn(
        commands,
        meshes,
        materials,
        tex,
        &dark_timber_mat,
        &scene.stalls,
    );

    // --- 15. Eight-Species Botanical Mixed Forest (multi-limb deep bark + spherical-normal alpha-cutout spray cards) ---
    let trunk_mat = tex
        .deep_bark
        .to_material(materials, Color::srgb(0.84, 0.78, 0.70), 0.94, 0.0);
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
    // M85 Report 60 + v44 A20: Backlit translucent Song foliage (`0.42–0.44` broadleaf / `0.36` conifer)
    let willow_mat = spray_mat(materials, &tex.birch_spray, [0.44, 0.52, 0.36], 0.34, 0.42);
    let pine_mat = spray_mat(
        materials,
        &tex.woodland_bough,
        [0.30, 0.40, 0.30],
        0.36,
        0.36,
    );
    let maple_mat = spray_mat(materials, &tex.oak_spray, [0.68, 0.30, 0.20], 0.34, 0.44);
    let ginkgo_mat = spray_mat(materials, &tex.birch_spray, [0.76, 0.64, 0.30], 0.34, 0.44);
    let birch_mat = spray_mat(materials, &tex.birch_spray, [0.58, 0.64, 0.38], 0.36, 0.42);
    let huyang_mat = spray_mat(materials, &tex.oak_spray, [0.80, 0.58, 0.22], 0.34, 0.42);
    let cypress_mat = spray_mat(
        materials,
        &tex.woodland_bough,
        [0.24, 0.35, 0.28],
        0.36,
        0.36,
    );
    let peach_mat = spray_mat(materials, &tex.birch_spray, [0.80, 0.58, 0.62], 0.34, 0.44);
    let bamboo_spray_mat = spray_mat(materials, &tex.birch_spray, [0.34, 0.48, 0.32], 0.36, 0.42);
    let bamboo_card_mesh = meshes.add(build_bamboo_spray_card());

    let all_tree_kinds = [
        TreeKind::Willow,
        TreeKind::Pine,
        TreeKind::Maple,
        TreeKind::Ginkgo,
        TreeKind::Birch,
        TreeKind::HuYangPoplar,
        TreeKind::CliffCypress,
        TreeKind::PeachBlossom,
    ];
    let (willow_tr0, willow_ca0) = build_botanical_tree_meshes_variant(TreeKind::Willow, 0);
    let leaves = leaf_materials.add(crate::willow::Leaves {
        base: materials.get(&willow_mat).unwrap().clone(),
        extension: default(),
    });
    let mut bank = crate::willow::Canopies::new(leaves, &willow_ca0);
    let mut willow_variants: [(Handle<Mesh>, Handle<Mesh>); TREE_SILHOUETTE_VARIANTS] = [
        (meshes.add(willow_tr0), meshes.add(willow_ca0)),
        (Handle::default(), Handle::default()),
        (Handle::default(), Handle::default()),
    ];
    for (v, slot) in willow_variants.iter_mut().enumerate().skip(1) {
        let (tr, ca) = build_botanical_tree_meshes_variant(TreeKind::Willow, v as u8);
        *slot = (meshes.add(tr), meshes.add(ca));
    }
    let tree_meshes: [[(Handle<Mesh>, Handle<Mesh>); TREE_SILHOUETTE_VARIANTS]; 8] =
        std::array::from_fn(|ki| {
            if ki == 0 {
                willow_variants.clone()
            } else {
                std::array::from_fn(|v| {
                    let (tr, ca) = build_botanical_tree_meshes_variant(all_tree_kinds[ki], v as u8);
                    (meshes.add(tr), meshes.add(ca))
                })
            }
        });

    let tree_well_curb_mat =
        tex.cinema_cliff_granite
            .to_material(materials, Color::srgb(0.62, 0.63, 0.61), 0.84, 0.0);
    let tree_well_coping_mat =
        tex.limestone
            .to_material(materials, Color::srgb(0.66, 0.65, 0.61), 0.82, 0.0);
    let tree_well_soil_mat =
        tex.garden_mulch
            .to_material(materials, Color::srgb(0.24, 0.19, 0.14), 0.94, 0.0);

    for tree in &scene.trees {
        let Some((tx, tz, needs_tree_well)) = resolve_scene_tree_placement(scene, tree) else {
            continue;
        };
        let s = tree.scale_bps as f32 / 10_000.0;
        let is_birch = tree.kind == TreeKind::Birch;
        let (slot, cmat) = match tree.kind {
            TreeKind::Willow => (0, willow_mat.clone()),
            TreeKind::Pine => (1, pine_mat.clone()),
            TreeKind::Maple => (2, maple_mat.clone()),
            TreeKind::Ginkgo => (3, ginkgo_mat.clone()),
            TreeKind::Birch => (4, birch_mat.clone()),
            TreeKind::HuYangPoplar => (5, huyang_mat.clone()),
            TreeKind::CliffCypress => (6, cypress_mat.clone()),
            TreeKind::PeachBlossom => (7, peach_mat.clone()),
        };
        let yaw_hash = ((tree.x_mm.wrapping_mul(73) ^ tree.z_mm.wrapping_mul(191)) & 0xFFFF) as f32
            / 65_536.0
            * TAU;
        let variant = ((tree.x_mm.wrapping_mul(17) ^ tree.z_mm.wrapping_mul(31)).unsigned_abs()
            as usize)
            % TREE_SILHOUETTE_VARIANTS;
        let base_ty = m(scene
            .terrain_height_at((tx * 1000.0) as i32, (tz * 1000.0) as i32, 30_000)
            .0);
        let ty = if needs_tree_well {
            crate::macro_streaming::macro_interior_render::spawn_standalone_granite_tree_well(
                commands,
                meshes,
                tree_well_curb_mat.clone(),
                tree_well_coping_mat.clone(),
                tree_well_soil_mat.clone(),
                None,
                Vec3::new(tx, base_ty, tz),
                1.05,
                1.05,
            );
            base_ty + crate::botaniq_flora::TREE_WELL_ROOT_LIFT_M
        } else {
            base_ty
        };
        let is_canal_cutaway_willow =
            tree.kind == TreeKind::Willow && tx.abs() <= 54.0 && (4.0..=28.0).contains(&tz);
        let mut root_cmd = commands.spawn((
            Transform::from_xyz(tx, ty, tz)
                .with_rotation(Quat::from_rotation_y(yaw_hash))
                .with_scale(Vec3::splat(s)),
            Visibility::Visible,
        ));
        if is_canal_cutaway_willow {
            root_cmd.insert(BotaniqWindTree {
                base_yaw: yaw_hash,
                sway_amp: 0.022,
                phase: tx * 0.17 + tz * 0.13,
            });
        }
        root_cmd.with_children(|p| {
            let mesh_v = if is_canal_cutaway_willow { 0 } else { variant };
            p.spawn((
                Mesh3d(tree_meshes[slot][mesh_v].0.clone()),
                MeshMaterial3d(if is_birch {
                    birch_trunk.clone()
                } else {
                    trunk_mat.clone()
                }),
            ));
            let foliage = Mesh3d(tree_meshes[slot][mesh_v].1.clone());
            if is_canal_cutaway_willow {
                bank.include(Vec3::new(tx, ty, tz), s);
                p.spawn((foliage, MeshMaterial3d(bank.material.clone())));
            } else {
                p.spawn((
                    foliage,
                    MeshMaterial3d(cmat),
                    PendingWindFoliage(WindFoliageSlot::Tree(tree.kind)),
                ));
            }
        });
    }
    commands.insert_resource(bank);

    // --- 16. Groundcover: Wave-12 Curved Multi-Blade Grass, Wildflower Spray Cards & Lotus ---
    let grass_card_mat = |mats: &mut Assets<StandardMaterial>, tint: [f32; 3]| {
        mats.add(StandardMaterial {
            base_color: Color::srgb(tint[0], tint[1], tint[2]),
            base_color_texture: Some(tex.botaniq_grass_blades_albedo.clone()),
            normal_map_texture: Some(tex.botaniq_grass_blades_normal.clone()),
            perceptual_roughness: 0.84,
            reflectance: 0.24,
            diffuse_transmission: 0.42,
            alpha_mode: AlphaMode::Mask(GRASS_ALPHA_CUTOFF),
            cull_mode: None,
            double_sided: true,
            ..default()
        })
    };
    let wildflower_card_mat = |mats: &mut Assets<StandardMaterial>, tint: [f32; 3]| {
        mats.add(StandardMaterial {
            base_color: Color::srgb(tint[0], tint[1], tint[2]),
            base_color_texture: Some(tex.botaniq_wildflower_spray_albedo.clone()),
            normal_map_texture: Some(tex.botaniq_wildflower_spray_normal.clone()),
            perceptual_roughness: 0.78,
            reflectance: 0.24,
            diffuse_transmission: 0.42,
            alpha_mode: AlphaMode::Mask(GRASS_ALPHA_CUTOFF),
            cull_mode: None,
            double_sided: true,
            ..default()
        })
    };
    let curved_tuft_mesh = meshes.add(build_curved_single_tuft_mesh());
    let wildflower_spray_mesh = meshes.add(build_curved_wildflower_spray_mesh());
    let reed_mat = grass_card_mat(materials, [0.90, 0.96, 0.84]);
    let fern_mat = grass_card_mat(materials, [0.80, 0.94, 0.80]);
    let tuft_mat = grass_card_mat(materials, [0.94, 0.98, 0.90]);
    let lotus_pad_mat =
        tex.oak_spray
            .to_material(materials, Color::srgb(0.22, 0.46, 0.25), 0.56, 0.0);
    let fl_gold = wildflower_card_mat(materials, [1.00, 0.97, 0.88]);
    let fl_white = wildflower_card_mat(materials, [0.98, 0.98, 0.96]);
    let fl_indigo = wildflower_card_mat(materials, [0.92, 0.95, 1.00]);

    for gc in &scene.ground_cover {
        let sc = gc.scale_bps as f32 / 10_000.0;
        let base_p = Vec3::new(m(gc.x_mm), m(gc.y_mm), m(gc.z_mm));
        let rot = yaw_to_quat(gc.yaw_u16);
        match gc.kind {
            GroundCoverKind::LotusBloom => {
                // M77: Sculpted Blender 5.3.0 24-petal Song lotus blossom + notched lily pads
                // (completely replacing legacy primitive pink cones in Qixia Lotus Pond!)
                commands.spawn((
                    OverworldGroundSlab,
                    WorldAssetRoot(tex.glb_m77_floating_lotus_bloom.clone()),
                    Transform::from_xyz(base_p.x, 0.038, base_p.z)
                        .with_rotation(rot)
                        .with_scale(Vec3::splat(0.94 * sc)),
                ));
            }
            GroundCoverKind::LotusPad => {
                // M77: Enrich every 3rd pad with a blooming Song lotus cluster, and keep
                // remaining floating pads low & organic right on the sunlit water surface!
                if ((gc.x_mm.abs() + gc.z_mm.abs()) / 500) % 3 == 0 {
                    commands.spawn((
                        OverworldGroundSlab,
                        WorldAssetRoot(tex.glb_m77_floating_lotus_bloom.clone()),
                        Transform::from_xyz(base_p.x, 0.038, base_p.z)
                            .with_rotation(rot)
                            .with_scale(Vec3::splat(0.76 * sc)),
                    ));
                } else {
                    commands.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(lotus_pad_mat.clone()),
                        Transform::from_xyz(base_p.x, 0.044, base_p.z).with_scale(Vec3::new(
                            0.38 * sc,
                            0.016,
                            0.38 * sc,
                        )),
                    ));
                }
            }
            GroundCoverKind::RiverReed => {
                commands.spawn((
                    Mesh3d(curved_tuft_mesh.clone()),
                    MeshMaterial3d(reed_mat.clone()),
                    PendingWindFoliage(WindFoliageSlot::Reed),
                    bevy::light::NotShadowCaster,
                    grass_visibility_range(),
                    Transform::from_translation(base_p)
                        .with_rotation(rot)
                        .with_scale(Vec3::new(0.88 * sc, 1.32 * sc, 0.88 * sc)),
                ));
            }
            GroundCoverKind::WoodlandFern => {
                commands.spawn((
                    Mesh3d(curved_tuft_mesh.clone()),
                    MeshMaterial3d(fern_mat.clone()),
                    PendingWindFoliage(WindFoliageSlot::Fern),
                    bevy::light::NotShadowCaster,
                    grass_visibility_range(),
                    Transform::from_translation(base_p)
                        .with_rotation(rot)
                        .with_scale(Vec3::new(0.95 * sc, 0.62 * sc, 0.95 * sc)),
                ));
            }
            GroundCoverKind::LawnTuft => {
                commands.spawn((
                    Mesh3d(curved_tuft_mesh.clone()),
                    MeshMaterial3d(tuft_mat.clone()),
                    PendingWindFoliage(WindFoliageSlot::Grass),
                    bevy::light::NotShadowCaster,
                    grass_visibility_range(),
                    Transform::from_translation(base_p)
                        .with_rotation(rot)
                        .with_scale(Vec3::new(0.68 * sc, 0.44 * sc, 0.68 * sc)),
                ));
            }
            GroundCoverKind::WildflowerGold
            | GroundCoverKind::WildflowerWhite
            | GroundCoverKind::WildflowerIndigo => {
                // Wave-12 (`M120`): Curved alpha-cutout wildflower spray cards (`botaniq_wildflower_spray`)
                // replacing legacy literal `Sphere` blobs!
                let fm = match gc.kind {
                    GroundCoverKind::WildflowerGold => fl_gold.clone(),
                    GroundCoverKind::WildflowerWhite => fl_white.clone(),
                    _ => fl_indigo.clone(),
                };
                commands.spawn((
                    Mesh3d(wildflower_spray_mesh.clone()),
                    MeshMaterial3d(fm),
                    PendingWindFoliage(WindFoliageSlot::Wildflower),
                    bevy::light::NotShadowCaster,
                    grass_visibility_range(),
                    Transform::from_translation(base_p)
                        .with_rotation(rot)
                        .with_scale(Vec3::splat(0.92 * sc)),
                ));
            }
        }
    }

    // --- 17. Destructible Props (Blender GLB models paired with persistent ruined remnants!) ---
    let mat_lacquer = song_factory.lacquer_wood.clone();
    let mat_crate = tex
        .aged_wood
        .to_material(materials, Color::srgb(0.92, 0.78, 0.56), 0.84, 0.0);
    let mat_bale =
        tex.linen_fabric
            .to_material(materials, Color::srgb(0.66, 0.56, 0.40), 0.92, 0.0);
    let mat_screen = song_factory.shanshui_ink_silk.clone();
    let mat_steel = song_factory.brushed_steel.clone();
    let mat_iron = tex
        .bare_steel
        .to_material(materials, Color::srgb(0.24, 0.26, 0.28), 0.38, 0.84);
    let mat_target_red =
        tex.linen_fabric
            .to_material(materials, Color::srgb(0.76, 0.22, 0.18), 0.82, 0.0);
    let mat_remnant_wood = song_factory.dark_wainscoting.clone();
    let mat_remnant_clay =
        tex.red_brick
            .to_material(materials, Color::srgb(0.52, 0.32, 0.20), 0.85, 0.0);

    // Wave-11 (`V4` / `P4.2`): Crossed-quad alpha-feathered `vfx_flame_plume` + ember charcoal bed
    // replacing literal solid orange `Cone` pyramids across ALL braziers & alchemy furnaces!
    let flame_quad_m = meshes.add(build_crossed_flame_quad_mesh(1.0, 1.0));
    let mat_brazier_embers = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.16, 0.08),
        base_color_texture: Some(tex.red_brick.diffuse.clone()),
        emissive: LinearRgba::new(2.2, 0.65, 0.12, 1.0),
        perceptual_roughness: 0.90,
        reflectance: 0.18,
        ..default()
    });
    let mat_brazier_outer = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.78, 0.36, 0.92),
        base_color_texture: Some(tex.vfx_flame_plume.clone()),
        emissive: LinearRgba::new(3.4, 1.45, 0.28, 1.0),
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        unlit: true,
        ..default()
    });
    let mat_brazier_inner = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.90, 0.54, 0.86),
        base_color_texture: Some(tex.vfx_flame_plume.clone()),
        emissive: LinearRgba::new(4.2, 2.4, 0.62, 1.0),
        alpha_mode: AlphaMode::Add,
        double_sided: true,
        cull_mode: None,
        unlit: true,
        ..default()
    });
    let mat_orchard_leaf = spray_mat(materials, &tex.oak_spray, [0.34, 0.56, 0.24], 0.34, 0.30);
    let mat_orchard_peach =
        tex.plaster_wall
            .to_material(materials, Color::srgb(0.88, 0.44, 0.30), 0.78, 0.0);
    let mat_orchard_citrus =
        tex.plaster_wall
            .to_material(materials, Color::srgb(0.90, 0.58, 0.18), 0.76, 0.0);
    let mat_stage_brocade =
        tex.char_song_brocade
            .to_material(materials, Color::srgb(0.56, 0.42, 0.36), 0.86, 0.0);
    let street_props = world_street_props::StreetPropAssets::build(meshes, materials, tex);
    let civic_fixtures = CivicFixtureAssets::build(meshes, materials, tex);
    let stall_wares = StallWareAssets::build(meshes, materials, tex);
    for (idx, prop) in scene.props.iter().enumerate() {
        let base_pos = Vec3::new(m(prop.x_mm), m(prop.y_mm), m(prop.z_mm));
        let rot = yaw_to_quat(prop.yaw_u16);
        let w = m(prop.width_mm);
        let d = m(prop.depth_mm);

        commands
            .spawn((
                PropIntactRoot {
                    prop_idx: idx,
                    rest_rotation: rot,
                },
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
                    // Flagship `清河酒楼 1F` banquet feasts (`(-2.2, -4.8)` & `(-8.8, -6.4)`)
                    // parented under `PropIntactRoot` (`base_pos.y = 0.05` + `0.75` == `0.80 m`)
                    // so shattering the table atomically hides the dishes (zero floating bowls!).
                    if ((base_pos.x + 2.2).abs() < 0.35 && (base_pos.z + 4.8).abs() < 0.35)
                        || ((base_pos.x + 8.8).abs() < 0.35 && (base_pos.z + 6.4).abs() < 0.35)
                    {
                        p.spawn((
                            WorldAssetRoot(tex.glb_m39_banquet_feast.clone()),
                            Transform::from_xyz(0.0, 0.75, 0.0).with_scale(Vec3::splat(1.30)),
                        ));
                    }
                }
                PropKind::BronzeBrazier => {
                    p.spawn(WorldAssetRoot(tex.glb_bronze_ding.clone()));
                    // Glowing charcoal ember bed nestled inside the bronze cauldron bowl
                    p.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(mat_brazier_embers.clone()),
                        bevy::light::NotShadowCaster,
                        Transform::from_xyz(0.0, 0.78, 0.0).with_scale(Vec3::new(0.42, 0.08, 0.42)),
                    ));
                    p.spawn((
                        BrazierFlame {
                            base_y: 0.80,
                            phase: idx as f32 * 1.73,
                            base_scale: Vec3::new(0.36, 0.46, 0.36),
                        },
                        Mesh3d(flame_quad_m.clone()),
                        MeshMaterial3d(mat_brazier_outer.clone()),
                        bevy::light::NotShadowCaster,
                        Transform::from_xyz(0.0, 0.80, 0.0).with_scale(Vec3::new(0.36, 0.46, 0.36)),
                    ));
                    p.spawn((
                        BrazierFlame {
                            base_y: 0.80,
                            phase: idx as f32 * 2.41 + 0.8,
                            base_scale: Vec3::new(0.22, 0.32, 0.22),
                        },
                        Mesh3d(flame_quad_m.clone()),
                        MeshMaterial3d(mat_brazier_inner.clone()),
                        bevy::light::NotShadowCaster,
                        Transform::from_xyz(0.0, 0.80, 0.0)
                            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4))
                            .with_scale(Vec3::new(0.22, 0.32, 0.22)),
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
                    let top_w = w + 0.14;
                    let top_d = d + 0.16;
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mat_lacquer.clone()),
                        Transform::from_xyz(0.0, 0.52, 0.0).with_scale(Vec3::new(w, 1.04, d)),
                    ));
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(dark_timber_mat.clone()),
                        Transform::from_xyz(0.0, 1.07, 0.0)
                            .with_scale(Vec3::new(top_w, 0.10, top_d)),
                    ));
                    let theme =
                        classify_stall_ware_theme(scene, prop.building_id, prop.x_mm, prop.z_mm);
                    let _ = spawn_stall_tabletop_wares(
                        p,
                        theme,
                        &stall_wares,
                        1.12,
                        top_w,
                        top_d,
                        idx as u32,
                    );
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
                    let theme =
                        classify_stall_ware_theme(scene, prop.building_id, prop.x_mm, prop.z_mm);
                    let _ = spawn_stall_tabletop_wares(
                        p,
                        theme,
                        &stall_wares,
                        0.925,
                        2.35,
                        1.05,
                        idx as u32,
                    );
                }
                PropKind::InkScreen => {
                    // Wave-11 (`P4.2`): Sculpted 4-panel hinged folding wood-framed *shanshui* screen
                    // (`四扇围屏`) angled in a graceful zigzag with rosewood stiles & feet!
                    let leaf_w = (w * 0.255).clamp(0.42, 0.68);
                    for (li, &(ang, z_off)) in [
                        (-0.18f32, 0.055f32),
                        (0.10, -0.025),
                        (-0.10, -0.025),
                        (0.18, 0.055),
                    ]
                    .iter()
                    .enumerate()
                    {
                        let lx = ((li as f32) - 1.5) * (leaf_w * 0.96);
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mat_screen.clone()),
                            Transform::from_xyz(lx, 1.08, z_off)
                                .with_rotation(Quat::from_rotation_y(ang))
                                .with_scale(Vec3::new(leaf_w, 1.94, 0.065)),
                        ));
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mat_lacquer.clone()),
                            Transform::from_xyz(lx, 0.12, z_off)
                                .with_rotation(Quat::from_rotation_y(ang))
                                .with_scale(Vec3::new(leaf_w + 0.02, 0.18, 0.10)),
                        ));
                    }
                    for fx in [-w * 0.42, w * 0.42] {
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(dark_timber_mat.clone()),
                            Transform::from_xyz(fx, 0.08, 0.04)
                                .with_scale(Vec3::new(0.12, 0.16, 0.48)),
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
                    world_street_props::spawn_cargo_cask(p, &street_props);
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
                    let door_d = clamped_door_leaf_depth_m(d);
                    let knob_z = clamped_door_knob_depth_m(d);
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(door_timber_mat.clone()),
                        Transform::from_xyz(0.0, 1.38, 0.0).with_scale(Vec3::new(w, 2.76, door_d)),
                    ));
                    p.spawn((
                        Mesh3d(sphere_m.clone()),
                        MeshMaterial3d(ridge_gold_mat.clone()),
                        Transform::from_xyz(0.0, 1.32, 0.0)
                            .with_scale(Vec3::new(0.14, 0.14, knob_z)),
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
                    // Vermilion lacquer Song gunpowder cask (`火药桶`) with sculpted staves, iron hoops & glowing fuse
                    world_street_props::spawn_powder_keg(p, &street_props, &cone_m, &fire_core_mat);
                }
                PropKind::MerchantCart
                    if (prop.x_mm, prop.z_mm) == jianghu_world::qinghe::CART
                        && prop.yaw_u16 == 0 =>
                {
                    for (batch, finish) in cart::cart(materials, tex) {
                        p.spawn((Mesh3d(meshes.add(batch.mesh())), MeshMaterial3d(finish)));
                    }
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
                PropKind::ImperialThrone => {
                    p.spawn(WorldAssetRoot(tex.glb_imperial_throne.clone()));
                }
                PropKind::ScrollBookshelf => {
                    p.spawn(WorldAssetRoot(tex.glb_scroll_bookshelf.clone()));
                }
                PropKind::StoneStupaBrazier => {
                    p.spawn(WorldAssetRoot(tex.glb_stone_stupa_brazier.clone()));
                    p.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(mat_brazier_embers.clone()),
                        bevy::light::NotShadowCaster,
                        Transform::from_xyz(0.0, 1.18, 0.0).with_scale(Vec3::new(0.52, 0.09, 0.52)),
                    ));
                    p.spawn((
                        BrazierFlame {
                            base_y: 1.20,
                            phase: idx as f32 * 1.91,
                            base_scale: Vec3::new(0.46, 0.60, 0.46),
                        },
                        Mesh3d(flame_quad_m.clone()),
                        MeshMaterial3d(mat_brazier_outer.clone()),
                        bevy::light::NotShadowCaster,
                        Transform::from_xyz(0.0, 1.20, 0.0).with_scale(Vec3::new(0.46, 0.60, 0.46)),
                    ));
                    p.spawn((
                        BrazierFlame {
                            base_y: 1.20,
                            phase: idx as f32 * 2.71 + 0.5,
                            base_scale: Vec3::new(0.28, 0.42, 0.28),
                        },
                        Mesh3d(flame_quad_m.clone()),
                        MeshMaterial3d(mat_brazier_inner.clone()),
                        bevy::light::NotShadowCaster,
                        Transform::from_xyz(0.0, 1.20, 0.0)
                            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4))
                            .with_scale(Vec3::new(0.28, 0.42, 0.28)),
                    ));
                }
                PropKind::SiegeBallista => {
                    p.spawn((
                        WorldAssetRoot(tex.glb_siege_ballista.clone()),
                        Transform::from_scale(Vec3::splat(1.30)),
                    ));
                }
                PropKind::AlchemyFurnace => {
                    p.spawn(WorldAssetRoot(tex.glb_alchemy_furnace.clone()));
                    p.spawn((
                        BrazierFlame {
                            base_y: 1.38,
                            phase: idx as f32 * 1.37,
                            base_scale: Vec3::new(0.24, 0.34, 0.24),
                        },
                        Mesh3d(flame_quad_m.clone()),
                        MeshMaterial3d(mat_brazier_inner.clone()),
                        bevy::light::NotShadowCaster,
                        Transform::from_xyz(0.0, 1.38, 0.0).with_scale(Vec3::new(0.24, 0.34, 0.24)),
                    ));
                }
                PropKind::BanquetTable => {
                    p.spawn(WorldAssetRoot(tex.glb_banquet_table.clone()));
                }
                PropKind::GuqinStand => {
                    p.spawn(WorldAssetRoot(tex.glb_guqin_stand.clone()));
                }
                PropKind::BronzeBellStand => {
                    p.spawn(WorldAssetRoot(tex.glb_hanging_bell.clone()));
                }
                PropKind::StoneGuardianLion => {
                    p.spawn((
                        WorldAssetRoot(tex.glb_stone_guardian_lion.clone()),
                        Transform::from_scale(Vec3::splat(1.18)),
                    ));
                }
                PropKind::MarketParasol => {
                    p.spawn((
                        WorldAssetRoot(tex.glb_market_parasol.clone()),
                        Transform::from_scale(Vec3::splat(1.12)),
                    ));
                }
                PropKind::StorytellerStage => {
                    p.spawn((
                        WorldAssetRoot(tex.glb_storyteller_stage.clone()),
                        Transform::from_scale(Vec3::splat(1.06)),
                    ));
                    // Wave-11 (`P4.2` / `living_12`): Aligned strictly to measured `storyteller_stage.glb`
                    // bounds at scale 1.06 (`-Z` audience front, `+Z` rear `SilkPanel` at `z = 1.287..1.341`,
                    // `Deck` top at `y = 0.731`, existing `GoldPlaque` at `y = 3.625, z = -1.463`,
                    // side `Rail_±1.86` at `x = ±1.972, y = 1.134..1.240`):
                    // 1. Rear *shanshui* silk backdrop cleanly proud of `+Z` red `SilkPanel` (`z = 1.22..1.26`)
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mat_screen.clone()),
                        bevy::light::NotShadowCaster,
                        Transform::from_xyz(0.0, 2.20, 1.24)
                            .with_scale(Vec3::new(3.26, 2.08, 0.04)),
                    ));
                    // 2. Front `-Z` Song brocade canopy valance seated cleanly below GLB's `GoldPlaque`
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mat_stage_brocade.clone()),
                        bevy::light::NotShadowCaster,
                        Transform::from_xyz(0.0, 3.22, -1.44)
                            .with_scale(Vec3::new(3.74, 0.34, 0.08)),
                    ));
                    // 3. Patterned Song brocade stage carpet flush atop `Deck` (`y = 0.731..0.761`)
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mat_stage_brocade.clone()),
                        bevy::light::NotShadowCaster,
                        Transform::from_xyz(0.0, 0.746, 0.0)
                            .with_scale(Vec3::new(3.20, 0.03, 2.40)),
                    ));
                    // 4. Carved lacquer balustrade infill panels seated cleanly under GLB rails (`y = 0.74..1.12`)
                    for &side in &[-1.97f32, 1.97] {
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mat_lacquer.clone()),
                            Transform::from_xyz(side, 0.93, 0.0)
                                .with_scale(Vec3::new(0.07, 0.38, 2.68)),
                        ));
                    }
                }
                PropKind::FruitOrchardTree => {
                    // Botanical gnarled trunk + alpha-cutout orchard foliage cards (zero cartoon spheres!)
                    // laden with 18 glossy hanging peaches & mandarins within picking reach.
                    let ov = idx % TREE_SILHOUETTE_VARIANTS;
                    p.spawn((
                        Mesh3d(tree_meshes[2][ov].0.clone()),
                        MeshMaterial3d(trunk_mat.clone()),
                        Transform::from_scale(Vec3::splat(0.70)),
                    ));
                    p.spawn((
                        Mesh3d(tree_meshes[2][ov].1.clone()),
                        MeshMaterial3d(mat_orchard_leaf.clone()),
                        Transform::from_scale(Vec3::splat(0.70)),
                    ));
                    let fmat = if idx % 3 == 1 {
                        mat_orchard_citrus.clone()
                    } else {
                        mat_orchard_peach.clone()
                    };
                    for fi in 0..18u32 {
                        let a = fi as f32 * 2.399_963 + (idx as f32) * 0.61;
                        let rad = 0.72 + ((fi * 5) % 9) as f32 * 0.135;
                        let fy = 1.72 + ((fi * 7) % 10) as f32 * 0.145;
                        let fs = 0.115 + (fi % 3) as f32 * 0.014;
                        p.spawn((
                            Mesh3d(sphere_m.clone()),
                            MeshMaterial3d(fmat.clone()),
                            Transform::from_xyz(a.cos() * rad, fy, a.sin() * rad)
                                .with_scale(Vec3::new(fs, fs * 1.08, fs)),
                        ));
                    }
                }
                PropKind::AmphoraCluster => {
                    p.spawn((
                        WorldAssetRoot(tex.glb_amphora_cluster.clone()),
                        Transform::from_scale(Vec3::splat(1.16)),
                    ));
                }
                PropKind::StoneWell => {
                    p.spawn((
                        WorldAssetRoot(tex.glb_stone_well.clone()),
                        Transform::from_scale(Vec3::splat(1.14)),
                    ));
                }
                PropKind::WaterCistern => {
                    world_street_props::spawn_water_cistern(p, &street_props);
                }
                PropKind::OilPressVat => {
                    world_street_props::spawn_oil_press_vat(p, &street_props);
                }
                PropKind::IncenseCenser => {
                    p.spawn((
                        WorldAssetRoot(tex.glb_incense_censer.clone()),
                        Transform::from_scale(Vec3::splat(1.16)),
                    ));
                    p.spawn((
                        PointLight {
                            color: Color::srgb(1.0, 0.78, 0.54),
                            intensity: 4_200.0,
                            range: 5.5,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(0.0, 1.35, 0.0),
                    ));
                }
                PropKind::HerbDryingRack => {
                    p.spawn((
                        WorldAssetRoot(tex.glb_herb_drying_rack.clone()),
                        Transform::from_scale(Vec3::splat(1.14)),
                    ));
                }
                PropKind::SilkLoom => {
                    p.spawn((
                        WorldAssetRoot(tex.glb_m48_silk_loom.clone()),
                        Transform::from_scale(Vec3::splat(1.04)),
                    ));
                }
                PropKind::TeaKettleStove => {
                    p.spawn((
                        WorldAssetRoot(tex.glb_tea_kettle_stove.clone()),
                        Transform::from_scale(Vec3::splat(1.18)),
                    ));
                    p.spawn((
                        PointLight {
                            color: Color::srgb(1.0, 0.76, 0.48),
                            intensity: 3_800.0,
                            range: 4.5,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(-0.22, 1.05, 0.0),
                    ));
                }
                PropKind::HorseHitchingPost => {
                    p.spawn((
                        WorldAssetRoot(tex.glb_horse_hitching_post.clone()),
                        Transform::from_scale(Vec3::splat(1.14)),
                    ));
                }
                PropKind::JadeDisplayPedestal => {
                    p.spawn((
                        WorldAssetRoot(tex.glb_jade_display_pedestal.clone()),
                        Transform::from_scale(Vec3::splat(1.18)),
                    ));
                    p.spawn((
                        PointLight {
                            color: Color::srgb(0.24, 0.92, 0.68),
                            intensity: 5_400.0,
                            range: 5.5,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(0.0, 1.48, 0.0),
                    ));
                }
                PropKind::FirewoodStack => {
                    p.spawn((
                        WorldAssetRoot(tex.glb_firewood_stack.clone()),
                        Transform::from_scale(Vec3::splat(1.14)),
                    ));
                }
                PropKind::TimberLatrineStall
                | PropKind::BathSteamTub
                | PropKind::WashBasinStand
                | PropKind::WatermillStone
                | PropKind::GranarySackStack
                | PropKind::ClothBoltRack
                | PropKind::TheaterBenchRow
                | PropKind::NightsoilWaterYoke => {
                    let _ = spawn_civic_fixture_prop(p, prop.kind, &civic_fixtures);
                }
            });

        let rem_y = m(prop.y_mm.max(20));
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

    // --- 17a. M32 Overhead Catenary Paper-Lantern Ropes (`彩灯长索` — Fab Megapack Inspired) ---
    let rope_mat = song_factory.dark_wainscoting.clone();
    for span in &scene.catenary_lanterns {
        let p0 = Vec3::new(m(span.x0_mm), m(span.y0_mm), m(span.z0_mm));
        let p1 = Vec3::new(m(span.x1_mm), m(span.y1_mm), m(span.z1_mm));
        // Wave-11 (`V8` / `living_01`): Anchor any catenary endpoint not anchored to a building
        // eave onto a grounded dark-timber lantern support post so zero cables stab into empty sky!
        for endpoint in [p0, p1] {
            let near_eave = scene.buildings.iter().any(|b| {
                let x0 = m(b.min_x) - 1.35;
                let x1 = m(b.max_x) + 1.35;
                let z0 = m(b.min_z) - 1.35;
                let z1 = m(b.max_z) + 1.35;
                endpoint.x >= x0 && endpoint.x <= x1 && endpoint.z >= z0 && endpoint.z <= z1
            });
            if !near_eave && endpoint.y > 0.5 {
                let post_h = endpoint.y + 0.18;
                commands.spawn((
                    Mesh3d(cyl_m.clone()),
                    MeshMaterial3d(dark_timber_mat.clone()),
                    Transform::from_xyz(endpoint.x, post_h * 0.5, endpoint.z)
                        .with_scale(Vec3::new(0.11, post_h, 0.11)),
                ));
                commands.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(song_factory.granite_stone.clone()),
                    Transform::from_xyz(endpoint.x, 0.14, endpoint.z)
                        .with_scale(Vec3::new(0.32, 0.28, 0.32)),
                ));
            }
        }
        let sag = m(span.sag_mm);
        let segs = 12usize;
        for s in 0..segs {
            let t0 = s as f32 / segs as f32;
            let t1 = (s + 1) as f32 / segs as f32;
            let a = p0.lerp(p1, t0) - Vec3::Y * (4.0 * sag * t0 * (1.0 - t0));
            let b = p0.lerp(p1, t1) - Vec3::Y * (4.0 * sag * t1 * (1.0 - t1));
            let diff = b - a;
            let len = diff.length();
            if len > 0.05 {
                let mid = (a + b) * 0.5;
                let rot = Quat::from_rotation_arc(Vec3::Y, diff / len);
                commands.spawn((
                    Mesh3d(cyl_m.clone()),
                    MeshMaterial3d(rope_mat.clone()),
                    Transform::from_translation(mid)
                        .with_rotation(rot)
                        .with_scale(Vec3::new(0.024, len, 0.024)),
                ));
            }
        }
        let n = usize::from(span.lantern_count.max(2));
        for k in 0..n {
            let u = (k as f32 + 0.5) / n as f32;
            let pos = p0.lerp(p1, u) - Vec3::Y * (4.0 * sag * u * (1.0 - u) + 0.28);
            commands.spawn((
                WorldAssetRoot(tex.glb_catenary_lantern.clone()),
                Transform::from_translation(pos).with_scale(Vec3::splat(1.08)),
            ));
        }
    }

    // --- 17b. M14 Regional Post-Station / Ferry Waypost Kiosks (`驿站 / 渡口`) ---
    let waypost_ring_mat = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(0.32, 2.2, 1.75, 0.55),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let ring_mesh = meshes.add(Annulus::new(1.15, 1.42));
    let rim = meshes.add(with_tangents(
        Extrusion::new(Annulus::new(1.25, 1.30), RIM_DEPTH).into(),
    ));
    for (w_idx, wp) in scene.wayposts.iter().enumerate() {
        // The Qinghe lantern arch is the waypost. Putting a second
        // roof, plinth and marker on the travel point blocks the exit.
        if wp.region == WorldRegionId::QingheTown {
            continue;
        }
        let wx = m(wp.x_mm);
        let wz = m(wp.z_mm);
        if let Some(pose) = arrival_rim(scene, wp) {
            commands.spawn((
                OverworldGroundSlab,
                Mesh3d(rim.clone()),
                MeshMaterial3d(ridge_gold_mat.clone()),
                bevy::light::NotShadowCaster,
                pose,
            ));
            continue;
        }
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
            let is_ore = matches!(
                mk,
                jianghu_core::MaterialKind::ColdIronOre | jianghu_core::MaterialKind::CinnabarOre
            );
            let src = if is_ore {
                &tex.limestone
            } else {
                &tex.oak_spray
            };
            materials.add(StandardMaterial {
                base_color: Color::srgb(c[0], c[1], c[2]),
                base_color_texture: Some(src.diffuse.clone()),
                normal_map_texture: Some(src.normal.clone()),
                occlusion_texture: Some(src.arm.clone()),
                metallic_roughness_texture: Some(src.arm.clone()),
                emissive: LinearRgba::new(c[0] * 0.45, c[1] * 0.45, c[2] * 0.45, 1.0),
                perceptual_roughness: if is_ore { 0.82 } else { 1.0 },
                reflectance: if is_ore { 0.42 } else { 0.22 },
                metallic: if is_ore { 0.55 } else { 0.0 },
                ..default()
            })
        })
        .collect();
    let glint_ring_m = meshes.add(Annulus::new(0.42, 0.52));
    let glint_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.84, 0.70, 0.36, 0.24),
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
                // Subtle warm woven-straw gather glint (zero harsh white neon halo on stone!)
                p.spawn((
                    Mesh3d(glint_ring_m.clone()),
                    MeshMaterial3d(glint_mat.clone()),
                    bevy::light::NotShadowCaster,
                    Transform::from_xyz(0.0, 0.04, 0.0)
                        .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::splat(0.76)),
                ));
                match nd.material_u8 {
                    // Herbs (Honeysuckle, Ginseng, Reishi, SnowLotus, LongjingTea): leafy rosette + blossoms/caps
                    0..=2 | 8 | 11 => {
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
                    // Canal Carp / Lotus Root / Camel Date / Mutton Cut: market hamper + specialty produce
                    4 | 5 | 9 | 10 => {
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
                    // M34 root-cause fix: Orchard Fruits (14=Peach, 15=Mandarin, 16=Pear) render as woven
                    // bamboo harvest baskets brimming with glossy ripe fruit (NOT grey spiky ore balls!)
                    14..=16 => {
                        p.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(mat_crate.clone()),
                            Transform::from_xyz(0.0, 0.19, 0.0)
                                .with_scale(Vec3::new(0.42, 0.36, 0.42)),
                        ));
                        let f_mat = if nd.material_u8 == 15 {
                            mat_orchard_citrus.clone()
                        } else {
                            mat_orchard_peach.clone()
                        };
                        for &(ox, oy, oz, r) in &[
                            (0.0, 0.44, 0.0, 0.135f32),
                            (0.14, 0.40, 0.11, 0.12),
                            (-0.15, 0.39, 0.08, 0.12),
                            (0.08, 0.39, -0.14, 0.115),
                            (-0.11, 0.41, -0.12, 0.115),
                        ] {
                            p.spawn((
                                Mesh3d(sphere_m.clone()),
                                MeshMaterial3d(f_mat.clone()),
                                Transform::from_xyz(ox, oy, oz).with_scale(Vec3::splat(r)),
                            ));
                        }
                    }
                    // Cold Iron / Cinnabar Mineral Ores: fractured granite boulder + protruding metallic crystals
                    _ => {
                        p.spawn((
                            Mesh3d(boulder_m.clone()),
                            MeshMaterial3d(moss_rock_mat.clone()),
                            Transform::from_xyz(0.0, 0.26, 0.0)
                                .with_scale(Vec3::new(0.54, 0.36, 0.48)),
                        ));
                        for &(ox, oz, rot_z, h) in &[
                            (-0.12, 0.05, 0.22f32, 0.50f32),
                            (0.16, -0.06, -0.26, 0.44),
                            (0.02, 0.14, 0.10, 0.38),
                        ] {
                            p.spawn((
                                Mesh3d(cone_m.clone()),
                                MeshMaterial3d(nmat.clone()),
                                Transform::from_xyz(ox, 0.34 + h * 0.25, oz)
                                    .with_rotation(Quat::from_rotation_z(rot_z))
                                    .with_scale(Vec3::new(0.13, h, 0.13)),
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
        perceptual_roughness: 0.84,
        reflectance: 0.20,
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
    let cliff_granite_mat = tex.cinema_cliff_granite.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.98, 0.96, 0.93),
        0.88,
        0.0,
        1.12,
        1.00,
        1.25,
        0.54,
        0.68,
        2.10,
        0.95,
    );
    tracked_facades.push(cliff_granite_mat.clone());
    let fortress_wall_mat = tex.cinema_ashlar_wall.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.86, 0.84, 0.80),
        0.84,
        0.0,
        1.15,
        0.95,
        1.15,
        0.75,
        0.72,
        1.85,
        0.80,
    );
    tracked_facades.push(fortress_wall_mat.clone());
    let cliff_moss_mat =
        tex.woodland
            .to_material(materials, Color::srgb(0.42, 0.50, 0.38), 0.94, 0.0);
    let cliff_top_stone_mat = tex.cinema_courtyard.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.86, 0.84, 0.78),
        0.80,
        0.0,
        1.10,
        0.98,
        0.90,
        0.92,
        0.72,
        1.20,
        0.95,
    );
    tracked_facades.push(cliff_top_stone_mat.clone());
    // Wave-19 (`W19-3`, `#1120` Tile 7 red Lego bridge rail): aged painted timber (`0.92`, `0.28`)
    // instead of `0.46 * arm.g` injection-molded glossy plastic!
    let sky_bridge_rail_mat = tex.aged_wood.to_material_calibrated(
        materials,
        Color::srgb(0.66, 0.20, 0.14),
        0.92,
        0.0,
        0.28,
    );
    let taiji_jade_mat =
        tex.celadon_glaze
            .to_material(materials, Color::srgb(0.42, 0.64, 0.58), 0.60, 0.0);
    let taiji_ivory_mat =
        tex.terrazzo_marble
            .to_material(materials, Color::srgb(0.82, 0.80, 0.75), 0.86, 0.0);
    for plat in &scene.terrain_platforms {
        let w = m(plat.max_x - plat.min_x);
        let d = m(plat.max_z - plat.min_z);
        let cx = m(plat.min_x + plat.max_x) * 0.5;
        let cz = m(plat.min_z + plat.max_z) * 0.5;
        let top_y = m(plat.top_y_mm);
        if plat.is_mountain_cliff {
            let body_h = top_y + 0.55;
            let wall_body_mat = if plat.region == WorldRegionId::WindcliffCitadel
                && matches!(plat.id, 5 | 7 | 8 | 9 | 11 | 12)
            {
                fortress_wall_mat.clone()
            } else {
                cliff_granite_mat.clone()
            };
            // Solid sculpted alpine cliff / dressed fortress bastion mass reaching cleanly into the valley floor
            commands.spawn((
                Mesh3d(meshes.add(tiled_box_mesh(w + 0.45, body_h, d + 0.45, 4.2))),
                MeshMaterial3d(wall_body_mat),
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
            // Walkable top paving deck (M62 wet-puddle capable outdoor sacred/fortress terrace!)
            let deck_mat = match plat.style {
                FloorStyle::CeladonParlorTile => wet_cliff_celadon.clone(),
                FloorStyle::JadeMarbleDais => wet_jade_marble.clone(),
                FloorStyle::FortressAshlar => wet_fortress_ashlar.clone(),
                FloorStyle::MossyPlazaFlagstone => wet_mossy_plaza.clone(),
                _ => wet_cliff_top_stone.clone(),
            };
            commands.spawn((
                Mesh3d(tiled_plane(
                    meshes,
                    w,
                    d,
                    (w / 1.85).max(1.0),
                    (d / 1.85).max(1.0),
                )),
                MeshMaterial3d(deck_mat),
                Transform::from_xyz(cx, top_y + 0.015, cz),
            ));
            // Carved stone Taoist cliff balustrade coping along outer east & west edges (world-scale tiled UVs!)
            let bal_mesh = meshes.add(tiled_box_mesh(0.32, 0.92, (d - 0.5).max(0.5), 2.0));
            for side_x in [m(plat.min_x) + 0.25, m(plat.max_x) - 0.25] {
                commands.spawn((
                    Mesh3d(bal_mesh.clone()),
                    MeshMaterial3d(parapet_mat.clone()),
                    Transform::from_xyz(side_x, top_y + 0.46, cz),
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
            // M22/M29 Stormveil-Inspired Northern Song Fortress Battlements (`听风悬城` + `凌霄绝顶天堡`) crenellated merlons & bastions!
            if plat.region == WorldRegionId::WindcliffCitadel
                && matches!(plat.id, 5 | 7 | 8 | 11 | 12)
            {
                let merlon_mat = fortress_wall_mat.clone();
                let side_merlon_m = meshes.add(tiled_box_mesh(0.44, 0.68, 0.96, 1.4));
                let north_merlon_m = meshes.add(tiled_box_mesh(1.08, 0.78, 0.48, 1.4));
                let turret_m = meshes.add(tiled_box_mesh(2.2, 2.7, 2.2, 1.8));
                // Outer crenellations along west edge of West Battlement, Summit & Peak Acropolis
                if matches!(plat.id, 5 | 8 | 12) {
                    let mx = m(plat.min_x) + 0.35;
                    let cnt = ((d / 2.2).floor() as i32).max(2);
                    for k in 0..cnt {
                        let mz =
                            m(plat.min_z) + 1.1 + k as f32 * (d - 2.2) / (cnt - 1).max(1) as f32;
                        commands.spawn((
                            Mesh3d(side_merlon_m.clone()),
                            MeshMaterial3d(merlon_mat.clone()),
                            Transform::from_xyz(mx, top_y + 1.18, mz),
                        ));
                    }
                }
                if matches!(plat.id, 7 | 8 | 11 | 12) {
                    let mx = m(plat.max_x) - 0.35;
                    let cnt = ((d / 2.2).floor() as i32).max(2);
                    for k in 0..cnt {
                        let mz =
                            m(plat.min_z) + 1.1 + k as f32 * (d - 2.2) / (cnt - 1).max(1) as f32;
                        commands.spawn((
                            Mesh3d(side_merlon_m.clone()),
                            MeshMaterial3d(merlon_mat.clone()),
                            Transform::from_xyz(mx, top_y + 1.18, mz),
                        ));
                    }
                }
                // Grand northern bastion merlons + 4 Corner Watch-Bastion Pavilions crowning Peak Castle (`plat.id == 12`)!
                if plat.id == 12 {
                    let mz = m(plat.min_z) + 0.38;
                    let cnt = ((w / 2.4).floor() as i32).max(4);
                    for k in 0..cnt {
                        let mx =
                            m(plat.min_x) + 1.2 + k as f32 * (w - 2.4) / (cnt - 1).max(1) as f32;
                        commands.spawn((
                            Mesh3d(north_merlon_m.clone()),
                            MeshMaterial3d(merlon_mat.clone()),
                            Transform::from_xyz(mx, top_y + 1.22, mz),
                        ));
                    }
                    let pav_base_m = meshes.add(tiled_box_mesh(4.8, 3.2, 4.8, 2.2));
                    let pav_roof_mat = tex.roof_slate.to_material(
                        materials,
                        Color::srgb(0.22, 0.26, 0.32),
                        0.72,
                        0.05,
                    );
                    let pav_roof_m = meshes.add(crate::foliage_arch::build_curved_song_roof_mesh(
                        6.4, 6.4, 2.35, true,
                    ));
                    for (ci, &(bx, bz)) in [
                        (m(plat.min_x) + 2.8, m(plat.min_z) + 2.8),
                        (m(plat.max_x) - 2.8, m(plat.min_z) + 2.8),
                        (m(plat.min_x) + 2.8, m(plat.max_z) - 2.8),
                        (m(plat.max_x) - 2.8, m(plat.max_z) - 2.8),
                    ]
                    .iter()
                    .enumerate()
                    {
                        // Dressed ashlar corner bastion tower
                        commands.spawn((
                            Mesh3d(pav_base_m.clone()),
                            MeshMaterial3d(merlon_mat.clone()),
                            Transform::from_xyz(bx, top_y + 1.6, bz),
                        ));
                        // Four crimson Song watch-gallery columns atop the bastion
                        for &(ox, oz) in &[(-1.6, -1.6), (1.6, -1.6), (-1.6, 1.6), (1.6, 1.6)] {
                            commands.spawn((
                                Mesh3d(cyl_m.clone()),
                                MeshMaterial3d(crimson_col_mat.clone()),
                                Transform::from_xyz(bx + ox, top_y + 4.45, bz + oz)
                                    .with_scale(Vec3::new(0.16, 2.55, 0.16)),
                            ));
                        }
                        // Upturned *Yingzao Fashi* curved corner pavilion slate roof + gilded finial
                        commands.spawn((
                            Mesh3d(pav_roof_m.clone()),
                            MeshMaterial3d(pav_roof_mat.clone()),
                            Transform::from_xyz(bx, top_y + 5.70, bz),
                        ));
                        commands.spawn((
                            Mesh3d(sphere_m.clone()),
                            MeshMaterial3d(ridge_gold_mat.clone()),
                            Transform::from_xyz(bx, top_y + 8.15, bz)
                                .with_scale(Vec3::new(0.24, 0.36, 0.24)),
                        ));
                        // Fluttering imperial war banner beside each corner bastion
                        commands.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(dark_timber_mat.clone()),
                            Transform::from_xyz(bx, top_y + 9.2, bz)
                                .with_scale(Vec3::new(0.07, 2.4, 0.07)),
                        ));
                        commands.spawn((
                            BannerFlutter {
                                base_x: bx + 0.56,
                                phase: ci as f32 * 1.65,
                            },
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(sky_bridge_rail_mat.clone()),
                            Transform::from_xyz(bx + 0.56, top_y + 9.6, bz)
                                .with_scale(Vec3::new(1.12, 1.85, 0.06)),
                        ));
                    }
                    // Imperial Crimson-Gold Woven Brocade Carpet Runner down `凌霄王座大殿` center aisle!
                    let brocade_carpet_mat = tex.woven_twill.to_material(
                        materials,
                        Color::srgb(0.56, 0.14, 0.11),
                        0.78,
                        0.04,
                    );
                    let brocade_trim_mat =
                        tex.brass
                            .to_material(materials, Color::srgb(0.84, 0.66, 0.28), 0.36, 0.72);
                    commands.spawn((
                        Mesh3d(tiled_plane(meshes, 3.8, 14.8, 2.0, 8.0)),
                        MeshMaterial3d(brocade_carpet_mat),
                        Transform::from_xyz(-124.0, top_y + 0.082, -166.8),
                    ));
                    for sx in [-126.05f32, -121.95] {
                        commands.spawn((
                            Mesh3d(tiled_plane(meshes, 0.24, 14.8, 1.0, 12.0)),
                            MeshMaterial3d(brocade_trim_mat.clone()),
                            Transform::from_xyz(sx, top_y + 0.085, -166.8),
                        ));
                    }
                    // Engraved Ceremonial Jade-Stone Forecourt Medallion on Peak Acropolis (`凌霄天阶`)
                    commands.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(taiji_jade_mat.clone()),
                        Transform::from_xyz(-124.0, top_y + 0.03, -155.2)
                            .with_scale(Vec3::new(3.6, 0.04, 3.6)),
                    ));
                    // Soaring high-altitude white cranes circling Peak Castle (`凌霄绝顶`) & Qilian Snowpeaks!
                    let crane_mat = materials.add(world_street_props::egret_plumage_material());
                    let crane_body = meshes.add(build_egret_body_mesh());
                    let crane_wing_l = meshes.add(build_egret_wing_mesh(-1.0));
                    let crane_wing_r = meshes.add(build_egret_wing_mesh(1.0));
                    for (bi, &(ox, oz, alt, rx, rz, spd)) in [
                        (-124.0f32, -166.0f32, 26.8f32, 22.0f32, 15.0f32, 0.28f32),
                        (-120.0, -148.0, 24.2, 18.0, 13.0, -0.32),
                        (194.0, -130.0, 27.4, 24.0, 17.0, 0.24),
                    ]
                    .iter()
                    .enumerate()
                    {
                        let phase = bi as f32 * 2.1;
                        commands
                            .spawn((
                                SoaringEgret {
                                    center: Vec2::new(ox, oz),
                                    rx,
                                    rz,
                                    height: world_street_props::enforce_egret_roof_clearance(alt),
                                    speed: spd,
                                    phase,
                                },
                                Transform::from_xyz(ox, alt, oz).with_scale(Vec3::splat(1.35)),
                                Visibility::Visible,
                            ))
                            .with_children(|bird| {
                                bird.spawn((
                                    Mesh3d(crane_body.clone()),
                                    MeshMaterial3d(crane_mat.clone()),
                                ));
                                bird.spawn((
                                    EgretWing {
                                        side: -1.0,
                                        phase,
                                        is_outer: false,
                                    },
                                    Mesh3d(crane_wing_l.clone()),
                                    MeshMaterial3d(crane_mat.clone()),
                                ));
                                bird.spawn((
                                    EgretWing {
                                        side: 1.0,
                                        phase,
                                        is_outer: false,
                                    },
                                    Mesh3d(crane_wing_r.clone()),
                                    MeshMaterial3d(crane_mat.clone()),
                                ));
                            });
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
                            Mesh3d(north_merlon_m.clone()),
                            MeshMaterial3d(merlon_mat.clone()),
                            Transform::from_xyz(mx, top_y + 1.22, mz),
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
                            Mesh3d(turret_m.clone()),
                            MeshMaterial3d(merlon_mat.clone()),
                            Transform::from_xyz(bx, top_y + 1.35, bz),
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
            // Metropolitan Sky-Gallery Cornice Bridge / Harbor Jetty (`御街飞桥` / `刺桐栈桥`) with M62 wet timber sheen!
            commands.spawn((
                Mesh3d(meshes.add(tiled_box_mesh(w, 0.34, d, 2.2))),
                MeshMaterial3d(wet_bridge_timber.clone()),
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
                Mesh3d(meshes.add(tiled_box_mesh(sw, step_col_h, sd, 1.8))),
                MeshMaterial3d(cliff_top_stone_mat.clone()),
                Transform::from_xyz(tx, top_step_y - step_col_h * 0.5, tz),
            ));
        }
        // Flanking stone stair curbs + bronze-crowned post finials
        let span_len = (d * d + (y1 - y0) * (y1 - y0)).sqrt();
        let curb_m = meshes.add(tiled_box_mesh(0.42, 0.68, span_len.max(0.5), 1.8));
        for side_x in [x0 - 0.24, x1 + 0.24] {
            let pitch = (y1 - y0).atan2(d);
            let rot_x = if ramp.ascend_axis == 3 { pitch } else { -pitch };
            commands.spawn((
                Mesh3d(curb_m.clone()),
                MeshMaterial3d(parapet_mat.clone()),
                Transform::from_xyz(side_x, (y0 + y1) * 0.5 + 0.32, (z0 + z1) * 0.5)
                    .with_rotation(Quat::from_rotation_x(rot_x)),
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
        reflectance: 0.72,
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
        perceptual_roughness: 0.56,
        reflectance: 0.30,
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

    // --- 18. Warm lantern & forge point lights (calibrated beeswax candle for physical EV100) ---
    for light in &scene.lights {
        let base_i = (light.intensity * 2.2).min(24_000.0);
        let c = crate::guoman_style::calibrate_beeswax_lantern_rgb(Vec3::from_array(light.rgb));
        commands.spawn((
            PointLight {
                color: Color::srgb(c.x, c.y, c.z),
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

    // --- 19. Ambient soaring white canal egrets (*白鹭*, sculpted articulated 2-stage feathered wings
    //         clearing all bridge/shop/watchtower roofs) + perched dock piling egrets & fireflies ---
    let egret_base = world_street_props::egret_plumage_material();
    let qinghe_egret_orbits: [(Vec2, f32, f32, f32, f32);
        world_street_props::QINGHE_SOARING_EGRET_COUNT] = [
        (Vec2::new(-8.0, 28.0), 16.0, 8.5, 17.6, 0.24),
        (Vec2::new(22.0, 31.0), 19.0, 11.0, 18.8, -0.22),
        (Vec2::new(-28.0, 24.0), 18.0, 10.5, 19.6, 0.26),
        (Vec2::new(8.0, 29.5), 21.0, 11.0, 20.4, -0.20),
        (Vec2::new(-14.0, 34.0), 17.5, 10.0, 18.1, 0.23),
    ];
    for (i, &(center, rx, rz, raw_height, speed)) in qinghe_egret_orbits.iter().enumerate() {
        let egret_mat = materials.add(egret_base.clone());
        let phase = i as f32 * 1.26;
        let height = world_street_props::enforce_egret_roof_clearance(raw_height);
        commands
            .spawn((
                SoaringEgret {
                    center,
                    rx,
                    rz,
                    height,
                    speed,
                    phase,
                },
                sky::Flight(egret_mat.clone()),
                Transform::from_xyz(center.x, height, center.y),
                Visibility::Visible,
            ))
            .with_children(|b| {
                b.spawn((
                    Mesh3d(street_props.egret_body.clone()),
                    MeshMaterial3d(egret_mat.clone()),
                ));
                for (side, inner_mesh, outer_mesh) in [
                    (
                        -1.0f32,
                        street_props.egret_inner_l.clone(),
                        street_props.egret_outer_l.clone(),
                    ),
                    (
                        1.0f32,
                        street_props.egret_inner_r.clone(),
                        street_props.egret_outer_r.clone(),
                    ),
                ] {
                    b.spawn((
                        EgretWing {
                            side,
                            phase,
                            is_outer: false,
                        },
                        Mesh3d(inner_mesh),
                        MeshMaterial3d(egret_mat.clone()),
                        Transform::from_xyz(0.02, 0.02, 0.02 * side),
                        Visibility::Inherited,
                    ))
                    .with_children(|inner| {
                        inner.spawn((
                            EgretWing {
                                side,
                                phase,
                                is_outer: true,
                            },
                            Mesh3d(outer_mesh),
                            MeshMaterial3d(egret_mat.clone()),
                            Transform::from_xyz(
                                0.0,
                                0.045,
                                world_street_props::EGRET_WRIST_SPAN_M * side,
                            ),
                        ));
                    });
                }
            });
    }
    world_street_props::spawn_canal_mooring_pilings_and_perched_egrets(
        commands,
        materials,
        &street_props,
    );
    // Wave-11 (`V4`): Delicate `0.018 m` soft alpha-feathered nocturnal fireflies (strictly gated
    // to dusk/night `tod.phase >= 0.68`, replacing giant opaque `0.068 m` yellow ping-pong spheres!)
    let firefly_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.94, 0.56, 0.85),
        base_color_texture: Some(tex.vfx_aura_flare.clone()),
        emissive: LinearRgba::new(3.2, 2.7, 0.70, 1.0),
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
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
            bevy::light::NotShadowCaster,
            Transform::from_translation(base).with_scale(Vec3::ZERO),
        ));
    }

    // --- 20. M18 Rising Hearth/Smithy Chimney Smoke Wisps & Drifting Autumn Maple/Blossom Petals ---
    // Wave-25 (`W25-3`): Replace stacked vertical white spheres with soft alpha-feathered
    // crossed-quad smoke wisps (`alpha = 0.10`, gentler rise & organic lateral drift) so no hard
    // white vertical steam/smoke tube clips tavern rafters or sky!
    let smoke_wisp_card_m = meshes.add(build_crossed_flame_quad_mesh(1.0, 1.0));
    let smoke_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.84, 0.80, 0.74, 0.10),
        base_color_texture: Some(tex.vfx_smoke_wisp.clone()),
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        unlit: true,
        ..default()
    });
    for &(sx, sy, sz, rise) in &[
        (38.0, 4.9, -9.8, 2.5f32),  // `玄铁打铁铺` brick furnace chimney
        (-8.6, 7.6, -11.4, 2.2f32), // `清河酒楼` kitchen hearth
        (30.4, 4.4, -9.6, 2.0f32),  // `回春堂药坊` herbal decoction stove
    ] {
        for k in 0..5 {
            commands.spawn((
                ChimneySmokeWisp {
                    origin: Vec3::new(sx, sy, sz),
                    phase: k as f32 / 5.0,
                    rise_m: rise,
                    speed: 0.18 + (k % 3) as f32 * 0.025,
                },
                Mesh3d(smoke_wisp_card_m.clone()),
                MeshMaterial3d(smoke_mat.clone()),
                bevy::light::NotShadowCaster,
                bevy::light::NotShadowReceiver,
                Transform::from_xyz(sx, sy, sz).with_scale(Vec3::splat(0.28)),
            ));
        }
    }
    let maple_petal_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.28, 0.16),
        perceptual_roughness: 0.82,
        reflectance: 0.20,
        cull_mode: None,
        ..default()
    });
    let blossom_petal_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.78, 0.82),
        perceptual_roughness: 0.80,
        reflectance: 0.20,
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
    commands.insert_resource(WeatheredFacadeHandles(tracked_facades));
}

fn tiled_plane(meshes: &mut Assets<Mesh>, w: f32, d: f32, rep_u: f32, rep_v: f32) -> Handle<Mesh> {
    offset_plane(meshes, w, d, Vec2::ZERO, Vec2::new(rep_u, rep_v))
}

fn offset_plane(
    meshes: &mut Assets<Mesh>,
    w: f32,
    d: f32,
    origin: Vec2,
    repeat: Vec2,
) -> Handle<Mesh> {
    let mut mesh = Plane3d::default().mesh().size(w, d).build();
    if let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
    {
        for uv in uvs {
            uv[0] = origin.x + uv[0] * repeat.x;
            uv[1] = origin.y + uv[1] * repeat.y;
        }
    }
    meshes.add(with_tangents(mesh))
}

/// Wall visibility follows the play camera after it has moved, independently
/// of the earlier water, actor and prop updates.
#[allow(clippy::type_complexity)]
pub(crate) fn sync_settlement_cutaway(
    sim_res: Res<crate::SimRes>,
    cam_mode: Res<CameraMode>,
    view: Res<crate::framing::PlayView>,
    mut cutaways: Query<
        (&CutawayGroup, &mut Visibility),
        (
            Without<PropIntactRoot>,
            Without<PropRemnantRoot>,
            Without<ArchVizCeiling>,
        ),
    >,
    mut archviz_ceilings: Query<
        &mut Visibility,
        (
            With<ArchVizCeiling>,
            Without<CutawayGroup>,
            Without<PropIntactRoot>,
            Without<PropRemnantRoot>,
        ),
    >,
) {
    let sim = &sim_res.0;
    let active_b = sim.player.active_building;
    let p_floor = sim.player.floor_level;
    let is_archviz = *cam_mode == CameraMode::ArchVizPerspective;
    let in_tomb = crate::tomb_render::is_subterranean_active(sim);
    for (group, mut vis) in &mut cutaways {
        let hide = if is_archviz {
            group.is_hidden_archviz(active_b, p_floor, view.hero.eye, view.hero.wall_target())
        } else {
            group.is_hidden(active_b, p_floor)
        };
        *vis = if hide {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    let ceil_vis = if is_archviz && !in_tomb {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for mut vis in &mut archviz_ceilings {
        *vis = ceil_vis;
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn sync_settlement_state(
    sim_res: Res<crate::SimRes>,
    cam_mode: Res<CameraMode>,
    water_handles: Res<WaterHandles>,
    mut water_mats: ResMut<Assets<SongWaterMaterial>>,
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
    tod_opt: Option<Res<TimeOfDay>>,
) {
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    let tod_phase = tod_opt.as_deref().map_or(0.0, |td| td.phase);
    for h in &water_handles.0 {
        if let Some(mut wm) = water_mats.get_mut(h) {
            wm.extension.water.bounds_z.w = t;
            if wm.extension.water.speed_mps.w > 0. {
                crate::wave1_render::west_lake::skiff::update_wakes(&mut wm.extension.water, sim);
            }
        }
    }

    let active_b = sim.player.active_building;
    let p_floor = sim.player.floor_level;
    let px_mm = sim.player.x_mm;
    let pz_mm = sim.player.z_mm;
    let is_archviz = *cam_mode == CameraMode::ArchVizPerspective;
    for (tag, mut vis, mut tf) in &mut intact_q {
        let prop = &sim.scene.props[tag.prop_idx];
        let hide_cutaway_prop = match prop.kind {
            PropKind::DoorLeaf => should_hide_door_leaf(
                prop.building_id,
                prop.floor_level,
                prop.x_mm,
                prop.z_mm,
                active_b,
                p_floor,
                px_mm,
                pz_mm,
            ),
            PropKind::HangingLantern => {
                !is_archviz
                    && prop.building_id.is_some()
                    && prop.building_id == active_b
                    && prop.floor_level == p_floor
            }
            _ => false,
        };
        let hide_upper_prop = !is_archviz
            && prop.floor_level > 0
            && (active_b != prop.building_id || p_floor < prop.floor_level);
        *vis = if prop.is_destroyed || hide_cutaway_prop || hide_upper_prop {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        if !prop.is_destroyed {
            let pose = prop_pose::intact(sim, tag, prop);
            tf.set_if_neq(pose);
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
    let lantern_flicker_sq = LANTERN_FLICKER_DISTANCE_M * LANTERN_FLICKER_DISTANCE_M;
    let hero_x_m = m(px_mm);
    let hero_z_m = m(pz_mm);
    for (lp, mut light) in &mut lights_q {
        let prop = &sim.scene.props[lp.prop_idx];
        if prop.is_destroyed {
            if light.intensity != 0.0 {
                light.intensity = 0.0;
            }
            continue;
        }
        let dx = m(prop.x_mm) - hero_x_m;
        let dz = m(prop.z_mm) - hero_z_m;
        if dx * dx + dz * dz <= lantern_flicker_sq {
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
        let vx = -a.sin() * eg.rx * eg.speed;
        let vz = a.cos() * eg.rz * eg.speed;
        let bob = (t * 1.35 + eg.phase).sin() * world_street_props::EGRET_VERTICAL_BOB_AMPLITUDE_M;
        let safe_y = world_street_props::enforce_egret_roof_clearance(eg.height) + bob;
        let kin = world_street_props::eval_egret_wingbeat(eg.phase, t);
        let bank_roll = (0.14 + 0.07 * kin.glide_factor) * eg.speed.signum();
        let glide_pitch = (t * 1.35 + eg.phase).cos() * 0.05;
        tf.translation = Vec3::new(x, safe_y, z);
        tf.rotation = Quat::from_rotation_y(-vz.atan2(vx))
            * Quat::from_rotation_z(glide_pitch)
            * Quat::from_rotation_x(bank_roll);
    }
    for (w, mut tf) in &mut wings_q {
        let kin = world_street_props::eval_egret_wingbeat(w.phase, t);
        let flap = if w.is_outer {
            kin.outer_wrist_rad * w.side
        } else {
            kin.inner_flap_rad * w.side
        };
        tf.rotation = Quat::from_rotation_x(flap);
    }
    let firefly_night = is_firefly_night_window(tod_phase);
    for (ff, mut tf) in &mut flies_q {
        if !firefly_night {
            tf.scale = Vec3::ZERO;
            continue;
        }
        tf.translation = ff.base
            + Vec3::new(
                (t * 1.7 + ff.phase).sin() * 0.65,
                (t * 2.6 + ff.phase * 1.3).cos() * 0.36,
                (t * 1.3 + ff.phase * 0.7).cos() * 0.65,
            );
        let pulse = 0.012 + ((t * 5.2 + ff.phase).sin() * 0.5 + 0.5) * 0.010;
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
#[derive(bevy::ecs::system::SystemParam)]
pub struct AtmoMaterialParams<'w> {
    atmo: Res<'w, AtmosphereHandles>,
    wet_handles: Res<'w, WetPavementHandles>,
    facade_handles: Res<'w, WeatheredFacadeHandles>,
    geo_handles: Res<'w, GeoTerrainHandles>,
    window_mats: ResMut<'w, Assets<SongLatticeWindowMaterial>>,
    wet_mats: ResMut<'w, Assets<SongWetPavementMaterial>>,
    facade_mats: ResMut<'w, Assets<SongWeatheredFacadeMaterial>>,
    geo_mats: ResMut<'w, Assets<GeoTerrainMaterial>>,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_m3_atmosphere_and_traffic(
    sim_res: Res<crate::SimRes>,
    tod: Res<TimeOfDay>,
    cam_mode: Res<CameraMode>,
    cinema: Res<CinemaScopeState>,
    gi_state: Res<crate::interior_gi_m87::AfterlightGiState>,
    mut mats: AtmoMaterialParams,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), With<SunLight>>,
    mut cam_fx_q: Query<
        (
            &Transform,
            &mut Bloom,
            &mut Exposure,
            &mut AtmosphereEnvironmentMapLight,
            &mut DistanceFog,
            &mut Vignette,
            Option<&mut DepthOfField>,
        ),
        (
            With<Camera3d>,
            With<IsDefaultUiCamera>,
            Without<SunLight>,
            Without<CruisingBoatVis>,
            Without<HarborJunkVis>,
            Without<WeatherParticleVis>,
        ),
    >,
    mut dusk_lights_q: Query<(&DuskLampLight, &mut PointLight)>,
    mut cruise_q: Query<
        (&CruisingBoatVis, &mut Transform),
        (
            Without<SunLight>,
            Without<HarborJunkVis>,
            Without<WeatherParticleVis>,
        ),
    >,
    mut junk_q: Query<
        (&HarborJunkVis, &mut Transform),
        (
            Without<SunLight>,
            Without<CruisingBoatVis>,
            Without<WeatherParticleVis>,
        ),
    >,
    mut weather_q: Query<
        (&WeatherParticleVis, &mut Transform, &mut Visibility),
        (
            Without<SunLight>,
            Without<CruisingBoatVis>,
            Without<HarborJunkVis>,
            Without<OverworldGroundSlab>,
            Without<crate::tomb_render::OuterCryptSubterraneanVis>,
        ),
    >,
    mut slab_q: Query<
        (&mut Visibility, Option<&SacredMountainCloudPuff>),
        (
            With<OverworldGroundSlab>,
            Without<crate::tomb_render::OuterCryptSubterraneanVis>,
        ),
    >,
    mut crypt_sub_q: Query<
        &mut Visibility,
        (
            With<crate::tomb_render::OuterCryptSubterraneanVis>,
            Without<OverworldGroundSlab>,
            Without<WeatherParticleVis>,
        ),
    >,
) {
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    let p = tod.phase.clamp(0.0, 1.0);
    let in_tomb = crate::tomb_render::is_subterranean_active(sim);
    let in_outer_crypt = sim.outer_bosses_crypts.active_crypt_idx.is_some();
    let show_sacred_clouds = !in_tomb && sim.player.x_mm.abs() >= 110_000;
    for (mut vis, cloud_puff) in &mut slab_q {
        *vis = if in_tomb || (cloud_puff.is_some() && !show_sacred_clouds) {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    for mut vis in &mut crypt_sub_q {
        *vis = if in_outer_crypt {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }

    if in_tomb {
        // M35/M106 Subterranean PCG Tomb-City & Outer Secret Crypt chiaroscuro torch-lit obsidian/jade
        // cavern cinematography (deep cool cavern shadows vs warm braziers & glowing jade arrays).
        let theme_rgb = if sim.active_tomb.active_inside {
            sim.active_tomb.layout.site.meta().theme_rgb
        } else {
            [0.24, 0.34, 0.42]
        };
        let gi_sky = gi_state.active_cube.sky_ceiling_bounce();
        let gi_warm = gi_state.active_cube.warm_floor_bounce();
        // Wave-14 (`M122`, `tour_15/16`): Deepened cool cavern slate clear & restrained ambient/IBL
        // restore dramatic torchlit chiaroscuro (`mean_luma ~60`) while keeping `SHADOW_CRUSH < 2%`.
        clear.0 = Color::srgb(
            SUBTERRANEAN_CRYPT_CLEAR_RGB[0],
            SUBTERRANEAN_CRYPT_CLEAR_RGB[1],
            SUBTERRANEAN_CRYPT_CLEAR_RGB[2],
        );
        ambient.color = Color::srgb(
            (theme_rgb[0] * 0.82 + gi_warm.x * 0.24 + 0.16).clamp(0.28, 0.52),
            (theme_rgb[1] * 0.96 + gi_sky.y * 0.28 + 0.20).clamp(0.34, 0.60),
            (theme_rgb[2] * 1.14 + gi_sky.z * 0.32 + 0.24).clamp(0.40, 0.70),
        );
        ambient.brightness = SUBTERRANEAN_CRYPT_AMBIENT_BRIGHTNESS;
        if let Ok((mut sun, mut stf)) = sun_q.single_mut() {
            sun.color = Color::srgb(0.60, 0.78, 0.94);
            sun.illuminance = SUBTERRANEAN_CRYPT_SUN_ILLUMINANCE;
            *stf = Transform::from_xyz(26.0, 38.0, 20.0).looking_at(Vec3::ZERO, Vec3::Y);
        }
        if let Ok((_, mut bloom, mut exposure, mut env_ibl, mut fog, mut vig, mut dof_opt)) =
            cam_fx_q.single_mut()
        {
            exposure.ev100 = (gi_state.calibrated_ev100 - 0.50).max(8.45);
            env_ibl.intensity = SUBTERRANEAN_CRYPT_IBL_INTENSITY;
            bloom.intensity = 0.15;
            fog.color = Color::srgba(0.052, 0.068, 0.092, 1.0);
            fog.directional_light_color = Color::srgba(0.32, 0.62, 0.82, 0.30);
            vig.intensity = if cinema.active { 0.24 } else { 0.16 };
            if let Some(ref mut dof) = dof_opt {
                dof.aperture_f_stops = 64.0;
            }
        }
        for (_, _, mut wvis) in &mut weather_q {
            *wvis = Visibility::Hidden;
        }
        return;
    }

    // Physical 3-stop Northern Song atmosphere curve + M56 Dynamic Weather & Season Modulation!
    let sunset = (1.0 - ((p - 0.52) / 0.48).abs()).clamp(0.0, 1.0);
    let dusk_sq = p * p;
    let weather_regime = sim.weather.regime;
    let is_rain = matches!(
        weather_regime,
        jianghu_sim::WeatherRegime::JiangnanRain | jianghu_sim::WeatherRegime::MonsoonSquall
    );
    let is_snow = weather_regime == jianghu_sim::WeatherRegime::AlpineSnow;
    let is_afterglow = weather_regime == jianghu_sim::WeatherRegime::GoldenAfterglow;
    let fog_fac = f32::from(sim.weather.fog_density_bps) * 0.0001;
    let (w_sun_mul, w_amb_tint, w_fog_tint): (f32, [f32; 3], [f32; 3]) = match weather_regime {
        jianghu_sim::WeatherRegime::ClearSunlit => (1.00, [1.00, 1.00, 1.00], [1.00, 1.00, 1.00]),
        jianghu_sim::WeatherRegime::MountainMist => (0.90, [0.94, 0.98, 1.04], [0.90, 0.95, 1.02]),
        jianghu_sim::WeatherRegime::JiangnanRain => (0.80, [0.88, 0.94, 1.04], [0.76, 0.84, 0.94]),
        jianghu_sim::WeatherRegime::AlpineSnow => (0.86, [0.92, 0.96, 1.06], [0.90, 0.95, 1.04]),
        jianghu_sim::WeatherRegime::MonsoonSquall => (0.74, [0.84, 0.92, 1.02], [0.70, 0.80, 0.90]),
        jianghu_sim::WeatherRegime::GoldenAfterglow => {
            (1.04, [1.06, 0.99, 0.92], [1.05, 0.95, 0.86])
        }
    };

    clear.0 = Color::srgb(
        ((0.46 + sunset * 0.18 - dusk_sq * 0.36) * w_fog_tint[0]).clamp(0.05, 1.0),
        ((0.58 - sunset * 0.10 - dusk_sq * 0.42) * w_fog_tint[1]).clamp(0.06, 1.0),
        ((0.70 - sunset * 0.22 - dusk_sq * 0.42) * w_fog_tint[2]).clamp(0.10, 1.0),
    );
    // M72 Rayleigh Cool Sky-Dome Hemisphere Bounce Fill V3:
    // Calibrated cool-azure sky fill (+10% ambient, +6% sky IBL, 55.5k lux golden sun) lifts crushed blacks
    // cleanly into p05 ~16-24 without ever washing out dynamic range (dr ~165) or midtone micro-contrast!
    let reg_tint = sim.active_region.atmosphere_tint_rgb();
    ambient.color = Color::srgb(
        ((0.68 + sunset * 0.18 - dusk_sq * 0.24) * reg_tint[0] * w_amb_tint[0]).clamp(0.16, 1.0),
        ((0.81 - sunset * 0.04 - dusk_sq * 0.23) * reg_tint[1] * w_amb_tint[1]).clamp(0.18, 1.0),
        ((0.99 - sunset * 0.15 - dusk_sq * 0.05) * reg_tint[2] * w_amb_tint[2]).clamp(0.25, 1.0),
    );
    let indoor_archviz = *cam_mode == CameraMode::ArchVizPerspective && sim.player.is_indoors;
    let overcast_fill =
        match weather_regime {
            jianghu_sim::WeatherRegime::JiangnanRain
            | jianghu_sim::WeatherRegime::MonsoonSquall => 1.11,
            jianghu_sim::WeatherRegime::MountainMist
            | jianghu_sim::WeatherRegime::GoldenAfterglow => 1.04,
            _ => 0.98,
        };
    ambient.brightness = (DAYLIGHT_GLOBAL_AMBIENT_BRIGHTNESS * (1.0 - p * 0.76) + 145.0 * p)
        * (0.90 + fog_fac * 0.14)
        * overcast_fill
        + if indoor_archviz {
            INDOOR_ARCHVIZ_AMBIENT_LIFT
        } else {
            0.0
        };

    if let Ok((mut sun, mut stf)) = sun_q.single_mut() {
        let ag_warm = if is_afterglow { 0.06 } else { 0.0 };
        sun.color = Color::srgb(
            (1.0 - dusk_sq * 0.34 + ag_warm).clamp(0.28, 1.0),
            (0.95 - sunset * 0.14 - dusk_sq * 0.18).clamp(0.28, 1.0),
            (0.86 - sunset * 0.24 + dusk_sq * 0.12 - ag_warm).clamp(0.46, 1.0),
        );
        sun.illuminance = (57_000.0 * (1.0 - p).powf(1.24) + 3_800.0 * p) * w_sun_mul;
        let elev = 36.0 - p * 15.0;
        let yaw = p * 0.65;
        let pos = Quat::from_rotation_y(yaw) * Vec3::new(42.0, elev, 26.0);
        *stf = Transform::from_translation(pos).looking_at(Vec3::ZERO, Vec3::Y);
    }
    let mut cam_pos_world: Option<Vec3> = None;
    if let Ok((cam_tf, mut bloom, mut exposure, mut env_ibl, mut fog, mut vig, mut dof_opt)) =
        cam_fx_q.single_mut()
    {
        cam_pos_world = Some(cam_tf.translation);
        exposure.ev100 = gi_state.calibrated_ev100;
        env_ibl.intensity =
            (DAYLIGHT_SKY_IBL_INTENSITY * (1.0 - p * 0.72) + 0.30 * p) * (0.93 + w_sun_mul * 0.11);
        // M62 Report-48 Optical Halation (`FOG_GLOW` equivalent via `Bloom::NATURAL`)
        let cinema_bloom = if cinema.active { 0.032 } else { 0.0 };
        bloom.intensity = 0.085 + p * 0.12 + if is_afterglow { 0.025 } else { 0.0 } + cinema_bloom;
        vig.intensity = if cinema.active {
            0.18
        } else {
            0.12 + dusk_sq * 0.06
        };
        // Under the shop's blind only part of the sky is visible.
        // Leave the street camera and its weather adaptation alone.
        let under_blind = sim.active_region == WorldRegionId::QingheTown
            && sim.counter.phase != jianghu_sim::sim::confection::Sale::Ready
            && cam_mode.is_archviz()
            && cinema.active
            && cinema.dof_focal_override.is_some();
        if under_blind {
            ambient.brightness *= 0.68;
            env_ibl.intensity *= 0.57;
            bloom.intensity *= 0.41;
            vig.intensity = 0.235;
        }
        // Only a directed focus pull may enter portrait range. Let the
        // interactive view retain its previous deep focus and safety floor.
        if let Some(ref mut dof) = dof_opt {
            if cinema.active && *cam_mode == CameraMode::ArchVizPerspective {
                let hero_p = Vec3::new(
                    m(sim.player.x_mm),
                    m(sim.player.elevation_mm) + 1.25,
                    m(sim.player.z_mm),
                );
                let dist = if let Some(d) = cinema.dof_focal_override {
                    d.clamp(0.65, 65.0)
                } else {
                    cam_tf.translation.distance(hero_p).clamp(4., 65.)
                };
                dof.mode = DepthOfFieldMode::Bokeh;
                dof.focal_distance = dist;
                dof.aperture_f_stops = if under_blind && dist > 1.2 {
                    2.5
                } else if dist < 3.5 {
                    3.2
                } else {
                    8.0
                };
                dof.max_circle_of_confusion_diameter = if under_blind {
                    12.
                } else if dist < 3.5 {
                    9.0
                } else {
                    4.5
                };
                dof.max_depth = 140.0;
            } else {
                dof.aperture_f_stops = 64.0;
                dof.max_circle_of_confusion_diameter = 0.0;
            }
        }
        fog.color = Color::srgba(
            ((0.68 + sunset * 0.16 - dusk_sq * 0.60) * w_fog_tint[0]).clamp(0.04, 1.0),
            ((0.77 - sunset * 0.15 - dusk_sq * 0.65) * w_fog_tint[1]).clamp(0.06, 1.0),
            ((0.85 - sunset * 0.38 - dusk_sq * 0.64) * w_fog_tint[2]).clamp(0.10, 1.0),
            1.0,
        );
        fog.directional_light_color = Color::srgba(
            (1.0 - dusk_sq * 0.45) * w_fog_tint[0],
            (0.92 - sunset * 0.20 - dusk_sq * 0.30) * w_fog_tint[1],
            (0.78 - sunset * 0.36 + dusk_sq * 0.14) * w_fog_tint[2],
            (0.35 + fog_fac * 0.25) * (1.0 - dusk_sq * 0.55),
        );
        if jianghu_world::linan::SITE.contains(sim.player.x_mm, sim.player.z_mm) {
            // Keep the warm key on the masonry. A cooler, less luminous
            // distance veil separates the far bank in the lower lake views.
            let daylight = 1. - dusk_sq;
            exposure.ev100 += 0.25 * daylight;
            bloom.intensity *= 0.62;
            fog.color = Color::srgba(
                0.08 + 0.48 * daylight,
                0.11 + 0.54 * daylight,
                0.17 + 0.51 * daylight,
                1.,
            );
            fog.directional_light_color = Color::srgba(0.89, 0.84, 0.70, 0.16 * daylight);
        }
    }

    // M62 Report-48 Bimodal Patchy Rain-Puddle Live Weather Coupling (`SongWetPavementMaterial` + `GeoTerrainMaterial`)
    let (wetness, rain_rate): (f32, f32) = match weather_regime {
        jianghu_sim::WeatherRegime::ClearSunlit => (0.0, 0.0),
        jianghu_sim::WeatherRegime::MountainMist => (0.36, 0.0),
        jianghu_sim::WeatherRegime::AlpineSnow => (0.26, 0.0),
        jianghu_sim::WeatherRegime::GoldenAfterglow => (0.62, 0.0), // Post-rain golden mirror puddles!
        jianghu_sim::WeatherRegime::JiangnanRain => (0.86, 0.72),
        jianghu_sim::WeatherRegime::MonsoonSquall => (1.00, 1.00),
    };
    let night_glow = (sunset * 0.55 + dusk_sq * 1.05).clamp(0.0, 1.0);
    let puddle_rgb = Vec3::new(
        (0.68 + sunset * 0.42 + dusk_sq * 0.28) * w_fog_tint[0],
        (0.76 + sunset * 0.12 - dusk_sq * 0.12) * w_fog_tint[1],
        (0.86 - sunset * 0.28 - dusk_sq * 0.32) * w_fog_tint[2],
    )
    .clamp(Vec3::splat(0.15), Vec3::splat(1.4));
    for h in &mats.wet_handles.0 {
        if let Some(mut wm) = mats.wet_mats.get_mut(h) {
            let ps = wm.extension.wet_cfg.puddle_tint.w;
            wm.extension.wet_cfg.weather_params = Vec4::new(wetness, rain_rate, t, night_glow);
            wm.extension.wet_cfg.puddle_tint =
                Vec4::new(puddle_rgb.x, puddle_rgb.y, puddle_rgb.z, ps);
        }
    }
    mats.facade_handles
        .set_wetness(&mut mats.facade_mats, wetness);
    for h in &mats.geo_handles.0 {
        if let Some(mut gm) = mats.geo_mats.get_mut(h) {
            gm.extension.geo.weather = Vec4::new(wetness, rain_rate, t, night_glow);
        }
    }
    if let Some(mut wm) = mats.window_mats.get_mut(&mats.atmo.window_mat) {
        let glow = 0.52 + sunset * 1.45 + dusk_sq * 3.10;
        let lit_share = (0.34 + sunset * 0.24 + dusk_sq * 0.36).clamp(0.30, 0.88);
        wm.extension.win_cfg.interior_params = Vec4::new(1.85, glow, lit_share, 0.88);
        wm.extension.win_cfg.reflection_params = Vec4::new(
            (0.76 + sunset * 0.18 - dusk_sq * 0.48).clamp(0.12, 1.0),
            (0.84 - sunset * 0.12 - dusk_sq * 0.52).clamp(0.14, 1.0),
            (0.92 - sunset * 0.34 - dusk_sq * 0.46).clamp(0.20, 1.0),
            0.62,
        );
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
    // M68 Multi-Pontoon Archimedean Hydrostatic Buoyancy on Quanzhou Port *Fuchuan* ocean junks!
    // Distilled from Survival-Lab Report 54 (Exp 3B): samples composite wave height at 4 hull
    // pontoons (bow, stern, port, starboard) to derive genuine heave, pitch & heel roll!
    let swell_amp = if weather_regime == jianghu_sim::WeatherRegime::MonsoonSquall {
        1.75
    } else {
        1.0
    };
    let sample_ocean_h = |wx: f32, wz: f32, phase: f32| -> f32 {
        let w1 = (t * 1.18 + wx * 0.22 + wz * 0.14 + phase).sin() * 0.085;
        let w2 = (t * 1.92 - wx * 0.16 + wz * 0.31 + phase * 1.3).cos() * 0.042;
        (w1 + w2) * swell_amp
    };
    for (hj, mut tf) in &mut junk_q {
        let half_len = 5.4 * hj.scale;
        let half_beam = 1.9 * hj.scale;
        let (sy, cy) = hj.base_yaw.sin_cos();
        let fwd = Vec2::new(sy, cy);
        let right = Vec2::new(cy, -sy);
        let bx = hj.base_pos.x;
        let bz = hj.base_pos.z;
        let h_bow = sample_ocean_h(bx + fwd.x * half_len, bz + fwd.y * half_len, hj.phase);
        let h_stern = sample_ocean_h(bx - fwd.x * half_len, bz - fwd.y * half_len, hj.phase);
        let h_port = sample_ocean_h(bx - right.x * half_beam, bz - right.y * half_beam, hj.phase);
        let h_stbd = sample_ocean_h(bx + right.x * half_beam, bz + right.y * half_beam, hj.phase);
        let heave = 0.25 * (h_bow + h_stern + h_port + h_stbd);
        let pitch = ((h_bow - h_stern) / (2.0 * half_len.max(0.5)))
            .atan()
            .clamp(-0.075, 0.075);
        let roll = ((h_stbd - h_port) / (2.0 * half_beam.max(0.5)))
            .atan()
            .clamp(-0.095, 0.095);
        tf.translation = Vec3::new(bx, hj.base_pos.y + heave, bz);
        tf.rotation =
            Quat::from_rotation_y(hj.base_yaw) * Quat::from_euler(EulerRot::XYZ, pitch, 0.0, roll);
        tf.scale = Vec3::splat(hj.scale);
    }
    // M56 Animate 96 3D GPU Weather Particles (slanted rain streaks or spiraling alpine snowflakes!)
    let px = m(sim.player.x_mm);
    let py = m(sim.player.elevation_mm);
    let pz = m(sim.player.z_mm);
    let wx = f32::from(sim.weather.wind_x_bps) * 0.0001;
    let wz = f32::from(sim.weather.wind_z_bps) * 0.0001;
    let show_weather = (is_rain || is_snow) && !sim.player.is_indoors;
    for (wp, mut tf, mut vis) in &mut weather_q {
        if !show_weather {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let fi = f32::from(wp.idx);
        if is_rain {
            let fall_spd = if weather_regime == jianghu_sim::WeatherRegime::MonsoonSquall {
                16.5
            } else {
                12.5
            };
            let h_mod = (wp.seed_y - t * fall_spd).rem_euclid(16.0);
            let drift_x = (wp.seed_x + t * wx * 5.2).rem_euclid(32.0) - 16.0;
            let drift_z = (wp.seed_z + t * wz * 5.2).rem_euclid(32.0) - 16.0;
            let drop_pos = Vec3::new(px + drift_x, py + h_mod + 0.4, pz + drift_z);
            if cam_pos_world.is_some_and(|cpos| rain_particle_culled_near_camera(drop_pos, cpos)) {
                *vis = Visibility::Hidden;
                continue;
            }
            tf.translation = drop_pos;
            tf.rotation = Quat::from_euler(EulerRot::XYZ, wz * 0.34, 0.0, -wx * 0.34);
            tf.scale = RAIN_STREAK_SCALE;
        } else {
            // Soft drifting alpine snowflakes spiraling gently in mountain wind
            let h_mod = (wp.seed_y - t * 2.15).rem_euclid(16.0);
            let swirl_x = (t * 1.4 + fi * 0.7).sin() * 0.85;
            let swirl_z = (t * 1.1 + fi * 1.1).cos() * 0.85;
            let drift_x = (wp.seed_x + t * wx * 1.8 + swirl_x).rem_euclid(32.0) - 16.0;
            let drift_z = (wp.seed_z + t * wz * 1.8 + swirl_z).rem_euclid(32.0) - 16.0;
            tf.translation = Vec3::new(px + drift_x, py + h_mod + 0.5, pz + drift_z);
            tf.rotation = Quat::from_euler(EulerRot::XYZ, t * 0.8 + fi, t * 1.1, fi * 0.3);
            let s = 0.095 + (fi % 3.0) * 0.028;
            tf.scale = Vec3::splat(s);
        }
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
        let drift_x = u * 1.35 + (t * 1.2 + sm.phase * TAU).sin() * 0.34 * u;
        let drift_z = (t * 0.95 + sm.phase * TAU).cos() * 0.30 * u;
        tf.translation = sm.origin + Vec3::new(drift_x, u * sm.rise_m, drift_z);
        let bell = (u * std::f32::consts::PI).sin();
        let sc = (0.18 + u * 0.56) * bell;
        tf.scale = Vec3::new(sc, sc * 0.65, sc);
        tf.rotation = Quat::from_rotation_y(t * 0.35 + sm.phase * TAU);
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

/// Faceted fractured-stone geological boulder mesh (replaces cartoon spheres across river banks,
/// alpine talus scree, and desert sandstone yardangs).
fn build_geological_boulder_mesh() -> Mesh {
    let lat = 7usize;
    let lon = 10usize;
    let mut ring_pts = Vec::with_capacity((lat + 1) * (lon + 1));
    for iy in 0..=lat {
        let v = iy as f32 / lat as f32;
        let phi = v * std::f32::consts::PI;
        let sy = phi.sin();
        let cy = phi.cos();
        for ix in 0..=lon {
            let u = ix as f32 / lon as f32;
            let theta = u * TAU;
            let sx = theta.cos() * sy;
            let sz = theta.sin() * sy;
            // Deterministic angular cleavage displacement for natural fractured granite/sandstone planes
            let disp = 0.86
                + 0.16 * (theta * 3.0 + phi * 2.0).sin()
                + 0.11 * (theta * 5.0 - phi * 4.0).cos()
                + 0.08 * (sy * 7.0 + theta * 2.0).sin();
            ring_pts.push((
                Vec3::new(sx * disp, cy * disp, sz * disp),
                [u * 3.0, v * 3.0],
            ));
        }
    }
    let mut pos = Vec::new();
    let mut norm = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();
    let stride = lon + 1;
    let mut push_tri = |a: (Vec3, [f32; 2]), b: (Vec3, [f32; 2]), c: (Vec3, [f32; 2])| {
        let centroid = (a.0 + b.0 + c.0) / 3.0;
        let raw_n = (b.0 - a.0).cross(c.0 - a.0);
        // Guarantee strictly outward CCW winding so boulders are solid chiseled rock, never inside-out!
        let (v0, v1, v2) = if raw_n.dot(centroid) < 0.0 {
            (a, c, b)
        } else {
            (a, b, c)
        };
        let n = (v1.0 - v0.0).cross(v2.0 - v0.0).normalize_or_zero();
        let n = if n.length_squared() < 1e-4 {
            Vec3::Y
        } else {
            n
        };
        let base = pos.len() as u32;
        pos.push(v0.0.to_array());
        pos.push(v1.0.to_array());
        pos.push(v2.0.to_array());
        norm.push(n.to_array());
        norm.push(n.to_array());
        norm.push(n.to_array());
        uv.push(v0.1);
        uv.push(v1.1);
        uv.push(v2.1);
        idx.extend_from_slice(&[base, base + 1, base + 2]);
    };
    for iy in 0..lat {
        for ix in 0..lon {
            let p00 = ring_pts[iy * stride + ix];
            let p10 = ring_pts[iy * stride + ix + 1];
            let p01 = ring_pts[(iy + 1) * stride + ix];
            let p11 = ring_pts[(iy + 1) * stride + ix + 1];
            if iy > 0 {
                push_tri(p00, p01, p10);
            }
            if iy + 1 < lat {
                push_tri(p10, p01, p11);
            }
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_indices(Indices::U32(idx));
    with_tangents(mesh)
}

/// Builds the continuous `129 × 129` sculpted geological mesh for Region 8 (`祁连大漠 · 沧浪雪峰`)
/// encoding `[aridity, wetness, snow, rock]` in `ATTRIBUTE_COLOR` for `terrain_geo.wesl`.
fn build_geo_terrain_mesh(field: &GeoTerrainField) -> Mesh {
    let n = field.grid_n;
    let total = n * n;
    let mut pos = Vec::with_capacity(total);
    let mut norm = Vec::with_capacity(total);
    let mut uv = Vec::with_capacity(total);
    let mut col = Vec::with_capacity(total);
    for iz in 0..n {
        let z = field.min_z_m + iz as f32 * field.cell_m;
        for ix in 0..n {
            let x = field.min_x_m + ix as f32 * field.cell_m;
            let idx = iz * n + ix;
            pos.push([x, field.height_m[idx], z]);
            norm.push(field.normal[idx]);
            uv.push([x * 0.25, z * 0.25]);
            col.push(field.splat[idx]);
        }
    }
    let mut indices = Vec::with_capacity((n - 1) * (n - 1) * 6);
    for iz in 0..(n - 1) {
        for ix in 0..(n - 1) {
            let i00 = (iz * n + ix) as u32;
            let i10 = i00 + 1;
            let i01 = ((iz + 1) * n + ix) as u32;
            let i11 = i01 + 1;
            // CCW skyward winding (+Z x +X = +Y)
            indices.extend_from_slice(&[i00, i01, i11, i00, i11, i10]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    mesh.insert_indices(Indices::U32(indices));
    with_tangents(mesh)
}

/// M55 Procedural Multi-Tiered Fractured Granite Monolith Crag Mesh (`西岳花岗岩千仞绝峰` / `峨眉青崖`):
/// builds a unit-height (`y: 0..1`) irregular 9-faceted vertical-jointed mountain peak with stepped
/// geological ledges, asymmetric craggy summit shoulders, crisp flat-faceted rocky normals, and
/// world-proportional UVs so cliff strata textures stay razor-sharp without cone pinching!
fn build_stratified_granite_peak_mesh(seed: u32) -> Mesh {
    let sides = 9usize;
    let rings: [(f32, f32); 6] = [
        (0.00, 1.00),
        (0.24, 0.88),
        (0.50, 0.74),
        (0.74, 0.52),
        (0.91, 0.28),
        (1.00, 0.08),
    ];
    let mut ring_pts: Vec<Vec<Vec3>> = Vec::with_capacity(rings.len());
    for (ri, &(y_frac, base_r)) in rings.iter().enumerate() {
        let mut pts = Vec::with_capacity(sides);
        // Subtle asymmetric tectonic lean per ring
        let lean_x = (y_frac * 0.22) * ((seed as f32 * 1.37).sin());
        let lean_z = (y_frac * 0.18) * ((seed as f32 * 2.11).cos());
        for s in 0..sides {
            let ang = (s as f32 / sides as f32) * std::f32::consts::TAU
                + (ri as f32) * 0.14
                + (seed as f32) * 0.41;
            let h1 = ((s as f32 * 3.7 + ri as f32 * 2.1 + seed as f32 * 1.9).sin()) * 0.24;
            let h2 = ((s as f32 * 7.3 - ri as f32 * 4.3 + seed as f32 * 0.7).cos()) * 0.14;
            let r = (base_r * (1.0 + h1 + h2)).max(0.05);
            let y_jit = if ri > 0 && ri < rings.len() - 1 {
                ((s as f32 * 5.1 + seed as f32 * 2.7).sin()) * 0.045
            } else {
                0.0
            };
            pts.push(Vec3::new(
                lean_x + ang.cos() * r,
                (y_frac + y_jit).clamp(0.0, 1.0),
                lean_z + ang.sin() * r,
            ));
        }
        ring_pts.push(pts);
    }

    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut norm: Vec<[f32; 3]> = Vec::new();
    let mut uv: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let mut push_tri = |a: Vec3, b: Vec3, c: Vec3, ua: [f32; 2], ub: [f32; 2], uc: [f32; 2]| {
        let n = (b - a).cross(c - a).normalize_or_zero();
        let n = if n.length_squared() < 0.01 {
            Vec3::Y
        } else {
            n
        };
        let base = pos.len() as u32;
        pos.extend_from_slice(&[a.to_array(), b.to_array(), c.to_array()]);
        norm.extend_from_slice(&[n.to_array(); 3]);
        uv.extend_from_slice(&[ua, ub, uc]);
        indices.extend_from_slice(&[base, base + 1, base + 2]);
    };

    for ri in 0..(rings.len() - 1) {
        let v0 = rings[ri].0 * 6.0;
        let v1 = rings[ri + 1].0 * 6.0;
        for s in 0..sides {
            let sn = (s + 1) % sides;
            let u0 = (s as f32 / sides as f32) * 5.0;
            let u1 = ((s + 1) as f32 / sides as f32) * 5.0;
            let p00 = ring_pts[ri][s];
            let p10 = ring_pts[ri][sn];
            let p01 = ring_pts[ri + 1][s];
            let p11 = ring_pts[ri + 1][sn];
            // Counter-clockwise outward-facing cliff facet quads
            push_tri(p00, p01, p11, [u0, v0], [u0, v1], [u1, v1]);
            push_tri(p00, p11, p10, [u0, v0], [u1, v1], [u1, v0]);
        }
    }
    // Irregular jagged crag summit cap
    let top_ring = &ring_pts[rings.len() - 1];
    let apex = Vec3::new(
        0.16 * (seed as f32 * 1.37).sin(),
        1.03,
        0.14 * (seed as f32 * 2.11).cos(),
    );
    for s in 0..sides {
        let sn = (s + 1) % sides;
        push_tri(
            top_ring[s],
            apex,
            top_ring[sn],
            [0.0, 5.8],
            [0.5, 6.2],
            [1.0, 5.8],
        );
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_indices(Indices::U32(indices));
    with_tangents(mesh)
}

/// Curved meandering alpine river water ribbon matching `geology::river_center_z(x)` & `river_half_width(x)`.
fn build_meandering_river_mesh() -> Mesh {
    let segs = 64usize;
    let x_start = GEO_MIN_X_M + 1.2;
    let x_end = GEO_MAX_X_M - 1.2;
    let mut pos = Vec::with_capacity((segs + 1) * 2);
    let mut norm = Vec::with_capacity((segs + 1) * 2);
    let mut uv = Vec::with_capacity((segs + 1) * 2);
    let mut indices = Vec::with_capacity(segs * 6);
    for s in 0..=segs {
        let t = s as f32 / segs as f32;
        let x = x_start + (x_end - x_start) * t;
        let cz = river_center_z(x);
        let hw = river_half_width(x) + 2.6; // tucked beneath sloped cut-banks for zero shoreline seam
        pos.push([x, GEO_RIVER_WATER_Y_M, cz - hw]);
        pos.push([x, GEO_RIVER_WATER_Y_M, cz + hw]);
        norm.push([0.0, 1.0, 0.0]);
        norm.push([0.0, 1.0, 0.0]);
        uv.push([t * 14.0, 0.0]);
        uv.push([t * 14.0, 2.0]);
        if s < segs {
            let b = (s * 2) as u32;
            // b = north_cur, b+1 = south_cur (+Z), b+2 = north_next (+X), b+3 = south_next (+X,+Z)
            indices.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_indices(Indices::U32(indices));
    with_tangents(mesh)
}

fn spawn_m24_geological_terrain(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    water_materials: &mut Assets<SongWaterMaterial>,
    geo_materials: &mut Assets<GeoTerrainMaterial>,
    tex: &ProceduralTextures,
    field: &GeoTerrainField,
) -> (
    Handle<SongWaterMaterial>,
    Handle<SongWaterMaterial>,
    Handle<GeoTerrainMaterial>,
) {
    let terrain_mat = geo_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.90,
            reflectance: 0.20,
            metallic: 0.0,
            ..default()
        },
        extension: GeoTerrainExt {
            geo: GeoTerrainParams {
                hydrology: Vec4::new(GEO_RIVER_WATER_Y_M, GEO_OASIS_WATER_Y_M, 0.045, 0.92),
                aeolian: Vec4::new(0.72, 0.69, 0.34, 0.85),
                weather: Vec4::ZERO,
            },
            rock_diff: tex.cliff_strata.diffuse.clone(),
            rock_norm: tex.cliff_strata.normal.clone(),
            sand_diff: tex.alluvial_silt.diffuse.clone(),
            sand_norm: tex.alluvial_silt.normal.clone(),
            forest_diff: tex.woodland.diffuse.clone(),
            forest_norm: tex.woodland.normal.clone(),
            grass_diff: tex.pasture.diffuse.clone(),
            grass_norm: tex.pasture.normal.clone(),
        },
    });
    commands.spawn((
        Mesh3d(meshes.add(build_geo_terrain_mesh(field))),
        MeshMaterial3d(terrain_mat.clone()),
        Transform::IDENTITY,
    ));

    // Glacial turquoise incised Canglang gorge river (`沧浪激流河道`) with DepthPrepass refraction
    let river_mat = water_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgba(0.05, 0.25, 0.30, 0.92),
            perceptual_roughness: 0.055,
            reflectance: 0.92,
            alpha_mode: AlphaMode::Blend,
            ..default()
        },
        extension: SongWaterExt {
            water: SongWaterParams {
                deep_color: Vec4::new(0.015, 0.095, 0.145, 1.0),
                shallow_color: Vec4::new(0.055, 0.275, 0.295, 0.95),
                flow_params: Vec4::new(0.95, 0.18, 0.62, 0.24),
                bounds_z: Vec4::new(-999.0, 999.0, 0.72, 0.0),
                ..default()
            },
            water_normal_map: tex.water_normal.clone(),
        },
    });
    commands.spawn((
        OverworldGroundSlab,
        Mesh3d(meshes.add(build_meandering_river_mesh())),
        MeshMaterial3d(river_mat.clone()),
        Transform::IDENTITY,
    ));

    // Groundwater-fed Desert Crescent Oasis (`月牙泉`) emerald spring pool (`is_pool`)
    let oasis_mat = water_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgba(0.06, 0.32, 0.30, 0.90),
            perceptual_roughness: 0.065,
            reflectance: 0.90,
            alpha_mode: AlphaMode::Blend,
            ..default()
        },
        extension: SongWaterExt {
            water: SongWaterParams {
                deep_color: Vec4::new(0.020, 0.145, 0.140, 1.0),
                shallow_color: Vec4::new(0.085, 0.345, 0.285, 0.88),
                flow_params: Vec4::new(0.32, 0.48, 0.14, 0.28),
                bounds_z: Vec4::new(-999.0, 999.0, 0.04, 0.0),
                ..default()
            },
            water_normal_map: tex.water_normal.clone(),
        },
    });
    commands.spawn((
        OverworldGroundSlab,
        Mesh3d(tiled_plane(meshes, 23.0, 18.0, 5.0, 4.0)),
        MeshMaterial3d(oasis_mat.clone()),
        Transform::from_xyz(GEO_OASIS_CX_M, GEO_OASIS_WATER_Y_M, GEO_OASIS_CZ_M),
    ));

    (river_mat, oasis_mat, terrain_mat)
}

/// Shared tangent-bearing procedural meshes & calibrated Northern Song PBR materials for the
/// 8 Wave-7 living-world civic fixtures (`PropKind 48..55`), reused across both Qinghe
/// (`world_render.rs`) and all 18 outer macro cities (`macro_interior_render.rs`).
pub(crate) struct CivicFixtureAssets {
    pub cube: Handle<Mesh>,
    pub cyl: Handle<Mesh>,
    pub sphere: Handle<Mesh>,
    pub ring: Handle<Mesh>,
    pub steam_card: Handle<Mesh>,
    pub cedar_wood: Handle<StandardMaterial>,
    pub lacquer_wood: Handle<StandardMaterial>,
    pub aged_timber: Handle<StandardMaterial>,
    pub bamboo_pole: Handle<StandardMaterial>,
    pub iron_hoop: Handle<StandardMaterial>,
    pub hammered_bronze: Handle<StandardMaterial>,
    pub mill_granite: Handle<StandardMaterial>,
    pub mill_groove_stone: Handle<StandardMaterial>,
    pub burlap_sack: Handle<StandardMaterial>,
    pub linen_towel: Handle<StandardMaterial>,
    pub silk_indigo: Handle<StandardMaterial>,
    pub silk_cinnabar: Handle<StandardMaterial>,
    pub silk_celadon: Handle<StandardMaterial>,
    pub silk_ochre: Handle<StandardMaterial>,
    pub warm_bath_water: Handle<StandardMaterial>,
    pub steam_wisp: Handle<StandardMaterial>,
    pub flour_dust: Handle<StandardMaterial>,
}

/// Builds a unit-diameter (`1.0 m` XZ), unit-height (`1.0 m` Y) tangent-bearing torus hoop/rim
/// mesh so `Transform::with_scale(Vec3::new(dia_x, thickness_y_m, dia_z))` maps 1:1 to meters!
fn build_unit_height_ring_mesh() -> Mesh {
    let mut mesh: Mesh = Torus::new(0.45, 0.50).into();
    mesh.scale_by(Vec3::new(1.0, 20.0, 1.0));
    with_tangents(mesh)
}

impl CivicFixtureAssets {
    pub(crate) fn build(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        tex: &ProceduralTextures,
    ) -> Self {
        Self {
            cube: meshes.add(with_tangents(Cuboid::from_length(1.0).into())),
            cyl: meshes.add(with_tangents(Cylinder::new(0.5, 1.0).into())),
            sphere: meshes.add(with_tangents(Sphere::new(0.5).mesh().ico(2).unwrap())),
            ring: meshes.add(build_unit_height_ring_mesh()),
            steam_card: meshes.add(build_crossed_flame_quad_mesh(1.0, 1.0)),
            cedar_wood: tex.oak_plank.to_material(
                materials,
                Color::srgb(0.74, 0.56, 0.36),
                0.90,
                0.0,
            ),
            lacquer_wood: tex.door_timber.to_material(
                materials,
                Color::srgb(0.44, 0.24, 0.15),
                0.76,
                0.0,
            ),
            aged_timber: tex.aged_wood.to_material(
                materials,
                Color::srgb(0.38, 0.27, 0.18),
                0.92,
                0.0,
            ),
            bamboo_pole: tex.oak_plank.to_material(
                materials,
                Color::srgb(0.76, 0.66, 0.38),
                0.86,
                0.0,
            ),
            iron_hoop: tex.roof_slate.to_material(
                materials,
                Color::srgb(0.20, 0.21, 0.23),
                0.48,
                0.78,
            ),
            hammered_bronze: tex.brass.to_material(
                materials,
                Color::srgb(0.68, 0.50, 0.26),
                0.34,
                0.76,
            ),
            mill_granite: tex.limestone.to_material(
                materials,
                Color::srgb(0.58, 0.57, 0.54),
                1.0,
                0.0,
            ),
            mill_groove_stone: tex.cinema_flagstone.to_material(
                materials,
                Color::srgb(0.45, 0.44, 0.42),
                1.0,
                0.0,
            ),
            burlap_sack: tex.linen_fabric.to_material(
                materials,
                Color::srgb(0.74, 0.65, 0.48),
                1.0,
                0.0,
            ),
            linen_towel: tex.linen_fabric.to_material(
                materials,
                Color::srgb(0.86, 0.83, 0.76),
                1.0,
                0.0,
            ),
            silk_indigo: tex.linen_fabric.to_material(
                materials,
                Color::srgb(0.18, 0.30, 0.48),
                0.86,
                0.0,
            ),
            silk_cinnabar: tex.linen_fabric.to_material(
                materials,
                Color::srgb(0.68, 0.22, 0.18),
                0.86,
                0.0,
            ),
            silk_celadon: tex.linen_fabric.to_material(
                materials,
                Color::srgb(0.42, 0.62, 0.54),
                0.86,
                0.0,
            ),
            silk_ochre: tex.linen_fabric.to_material(
                materials,
                Color::srgb(0.80, 0.68, 0.42),
                0.86,
                0.0,
            ),
            warm_bath_water: materials.add(StandardMaterial {
                base_color: Color::srgba(0.18, 0.48, 0.46, 0.82),
                perceptual_roughness: 0.12,
                reflectance: 0.65,
                alpha_mode: AlphaMode::Blend,
                ..default()
            }),
            // Wave-11 (`V4` / `P4.2`) + Wave-25 (`W25-3`): Soft low-alpha feathered rising steam mist cards
            steam_wisp: materials.add(StandardMaterial {
                base_color: Color::srgba(0.94, 0.96, 0.98, 0.08),
                base_color_texture: Some(tex.vfx_smoke_wisp.clone()),
                emissive: LinearRgba::new(0.012, 0.015, 0.018, 1.0),
                perceptual_roughness: 0.98,
                alpha_mode: AlphaMode::Blend,
                double_sided: true,
                cull_mode: None,
                unlit: true,
                ..default()
            }),
            flour_dust: tex.plaster_wall.to_material(
                materials,
                Color::srgb(0.90, 0.87, 0.78),
                0.95,
                0.0,
            ),
        }
    }

    #[cfg(test)]
    pub(crate) fn headless_default(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        let mut solid = |r: f32, g: f32, b: f32, rough: f32, metal: f32| {
            materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                perceptual_roughness: rough,
                metallic: metal,
                ..default()
            })
        };
        Self {
            cube: meshes.add(with_tangents(Cuboid::from_length(1.0).into())),
            cyl: meshes.add(with_tangents(Cylinder::new(0.5, 1.0).into())),
            sphere: meshes.add(with_tangents(Sphere::new(0.5).mesh().ico(2).unwrap())),
            ring: meshes.add(build_unit_height_ring_mesh()),
            steam_card: meshes.add(build_crossed_flame_quad_mesh(1.0, 1.0)),
            cedar_wood: solid(0.74, 0.56, 0.36, 0.70, 0.02),
            lacquer_wood: solid(0.44, 0.24, 0.15, 0.56, 0.05),
            aged_timber: solid(0.38, 0.27, 0.18, 0.78, 0.02),
            bamboo_pole: solid(0.76, 0.66, 0.38, 0.58, 0.03),
            iron_hoop: solid(0.20, 0.21, 0.23, 0.48, 0.78),
            hammered_bronze: solid(0.68, 0.50, 0.26, 0.34, 0.76),
            mill_granite: solid(0.58, 0.57, 0.54, 0.86, 0.03),
            mill_groove_stone: solid(0.45, 0.44, 0.42, 0.88, 0.02),
            burlap_sack: solid(0.74, 0.65, 0.48, 0.90, 0.0),
            linen_towel: solid(0.86, 0.83, 0.76, 0.84, 0.0),
            silk_indigo: solid(0.18, 0.30, 0.48, 0.62, 0.02),
            silk_cinnabar: solid(0.68, 0.22, 0.18, 0.60, 0.02),
            silk_celadon: solid(0.42, 0.62, 0.54, 0.58, 0.02),
            silk_ochre: solid(0.80, 0.68, 0.42, 0.62, 0.02),
            flour_dust: solid(0.90, 0.86, 0.76, 0.95, 0.0),
            warm_bath_water: materials.add(StandardMaterial {
                base_color: Color::srgba(0.18, 0.48, 0.46, 0.82),
                perceptual_roughness: 0.12,
                alpha_mode: AlphaMode::Blend,
                ..default()
            }),
            steam_wisp: materials.add(StandardMaterial {
                base_color: Color::srgba(0.94, 0.96, 0.98, 0.09),
                alpha_mode: AlphaMode::Blend,
                double_sided: true,
                cull_mode: None,
                unlit: true,
                ..default()
            }),
        }
    }
}

/// Returns `true` when `kind` is one of the 8 Wave-7 living-world civic fixtures (`PropKind 48..55`).
#[inline]
pub(crate) const fn is_civic_fixture_prop(kind: PropKind) -> bool {
    matches!(
        kind,
        PropKind::TimberLatrineStall
            | PropKind::BathSteamTub
            | PropKind::WashBasinStand
            | PropKind::WatermillStone
            | PropKind::GranarySackStack
            | PropKind::ClothBoltRack
            | PropKind::TheaterBenchRow
            | PropKind::NightsoilWaterYoke
    )
}

/// Spawns a grounded, multi-part Northern Song PBR assembly for `PropKind 48..55` under `p`
/// and returns the number of child mesh primitives spawned.
pub(crate) fn spawn_civic_fixture_prop(
    p: &mut ChildSpawnerCommands,
    kind: PropKind,
    a: &CivicFixtureAssets,
) -> usize {
    let mut parts = 0usize;
    let mut part = |mesh: &Handle<Mesh>, mat: &Handle<StandardMaterial>, tf: Transform| {
        p.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), tf));
        parts += 1;
    };

    match kind {
        PropKind::TimberLatrineStall => {
            // Slatted cedar floorboard platform (grounded flush on y = 0.0)
            part(
                &a.cube,
                &a.aged_timber,
                Transform::from_xyz(0.0, 0.05, 0.0).with_scale(Vec3::new(1.22, 0.10, 1.18)),
            );
            // Four corner mortised posts
            for &(sx, sz) in &[
                (-0.56f32, -0.54f32),
                (0.56, -0.54),
                (-0.56, 0.54),
                (0.56, 0.54),
            ] {
                part(
                    &a.cube,
                    &a.lacquer_wood,
                    Transform::from_xyz(sx, 1.01, sz).with_scale(Vec3::new(0.08, 2.02, 0.08)),
                );
            }
            // Rear and side timber privacy walls
            part(
                &a.cube,
                &a.cedar_wood,
                Transform::from_xyz(0.0, 0.92, -0.54).with_scale(Vec3::new(1.08, 1.62, 0.06)),
            );
            for sx in [-0.56f32, 0.56] {
                part(
                    &a.cube,
                    &a.cedar_wood,
                    Transform::from_xyz(sx, 0.92, 0.0).with_scale(Vec3::new(0.06, 1.62, 1.04)),
                );
            }
            // Carved Song ventilation transom bar + top cornice cap
            part(
                &a.cube,
                &a.lacquer_wood,
                Transform::from_xyz(0.0, 1.84, 0.54).with_scale(Vec3::new(1.12, 0.08, 0.07)),
            );
            part(
                &a.cube,
                &a.aged_timber,
                Transform::from_xyz(0.0, 2.02, 0.0).with_scale(Vec3::new(1.26, 0.09, 1.22)),
            );
            // Slatted front privacy swing door + bronze latch
            part(
                &a.cube,
                &a.cedar_wood,
                Transform::from_xyz(-0.08, 0.92, 0.54)
                    .with_rotation(Quat::from_rotation_y(0.14))
                    .with_scale(Vec3::new(0.84, 1.48, 0.05)),
            );
            part(
                &a.cube,
                &a.hammered_bronze,
                Transform::from_xyz(0.28, 0.96, 0.57).with_scale(Vec3::new(0.08, 0.04, 0.04)),
            );
            // Interior lidded cedar bench box
            part(
                &a.cube,
                &a.cedar_wood,
                Transform::from_xyz(0.0, 0.30, -0.26).with_scale(Vec3::new(0.96, 0.42, 0.44)),
            );
            part(
                &a.cube,
                &a.lacquer_wood,
                Transform::from_xyz(0.0, 0.53, -0.26).with_scale(Vec3::new(0.98, 0.05, 0.46)),
            );
        }
        PropKind::BathSteamTub => {
            // Circular stone drainage base pad
            part(
                &a.cyl,
                &a.mill_granite,
                Transform::from_xyz(0.0, 0.04, 0.0).with_scale(Vec3::new(1.48, 0.08, 1.48)),
            );
            // Coopered honey-cedar stave soaking tub body + carved top rim lip
            part(
                &a.cyl,
                &a.cedar_wood,
                Transform::from_xyz(0.0, 0.45, 0.0).with_scale(Vec3::new(1.42, 0.78, 1.42)),
            );
            part(
                &a.ring,
                &a.lacquer_wood,
                Transform::from_xyz(0.0, 0.83, 0.0).with_scale(Vec3::new(1.42, 0.16, 1.42)),
            );
            // Forged-iron tension barrel hoops
            for hy in [0.28f32, 0.62] {
                part(
                    &a.ring,
                    &a.iron_hoop,
                    Transform::from_xyz(0.0, hy, 0.0).with_scale(Vec3::new(1.45, 0.09, 1.45)),
                );
            }
            // Mortised two-tier cedar entry footstool with side cheek stringers on +Z front
            part(
                &a.cube,
                &a.cedar_wood,
                Transform::from_xyz(0.0, 0.21, 0.86).with_scale(Vec3::new(0.56, 0.055, 0.24)),
            );
            part(
                &a.cube,
                &a.cedar_wood,
                Transform::from_xyz(0.0, 0.42, 0.70).with_scale(Vec3::new(0.54, 0.055, 0.22)),
            );
            for &sx in &[-0.24f32, 0.24] {
                part(
                    &a.cube,
                    &a.lacquer_wood,
                    Transform::from_xyz(sx, 0.11, 0.86).with_scale(Vec3::new(0.055, 0.22, 0.22)),
                );
                part(
                    &a.cube,
                    &a.lacquer_wood,
                    Transform::from_xyz(sx, 0.21, 0.70).with_scale(Vec3::new(0.055, 0.42, 0.20)),
                );
            }
            // Warm emerald-jade soaking bathwater surface
            p.spawn((
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(a.warm_bath_water.clone()),
                bevy::light::NotShadowCaster,
                Transform::from_xyz(0.0, 0.74, 0.0).with_scale(Vec3::new(1.26, 0.04, 1.26)),
            ));
            parts += 1;
            // Wave-11 (`V4` / `P4.2`): Soft alpha-feathered rising mist cards (`tex.vfx_smoke_wisp`)
            // replacing stacked snowman sphere balls over every soaking tub!
            for &(ox, oy, oz, sw, sh, yaw) in &[
                (-0.16f32, 0.76f32, 0.08f32, 0.62f32, 0.56f32, 0.35f32),
                (0.18, 0.82, -0.10, 0.56, 0.62, 1.45),
                (-0.02, 0.90, 0.02, 0.68, 0.68, 2.55),
            ] {
                p.spawn((
                    Mesh3d(a.steam_card.clone()),
                    MeshMaterial3d(a.steam_wisp.clone()),
                    bevy::light::NotShadowCaster,
                    bevy::light::NotShadowReceiver,
                    Transform::from_xyz(ox, oy, oz)
                        .with_rotation(Quat::from_rotation_y(yaw))
                        .with_scale(Vec3::new(sw, sh, sw)),
                ));
                parts += 1;
            }
        }
        PropKind::WashBasinStand => {
            // Front two tapered legs (`0.80 m`) + rear two tall towel-rail posts (`1.44 m`)
            for sx in [-0.22f32, 0.22] {
                part(
                    &a.cube,
                    &a.lacquer_wood,
                    Transform::from_xyz(sx, 0.40, 0.20).with_scale(Vec3::new(0.055, 0.80, 0.055)),
                );
                part(
                    &a.cube,
                    &a.lacquer_wood,
                    Transform::from_xyz(sx, 0.72, -0.20).with_scale(Vec3::new(0.055, 1.44, 0.055)),
                );
            }
            // Lower cross-stretcher shelf + cedar soapberry dish
            part(
                &a.cube,
                &a.aged_timber,
                Transform::from_xyz(0.0, 0.24, 0.0).with_scale(Vec3::new(0.46, 0.04, 0.42)),
            );
            part(
                &a.cube,
                &a.cedar_wood,
                Transform::from_xyz(0.08, 0.30, 0.04).with_scale(Vec3::new(0.16, 0.08, 0.12)),
            );
            // Basin cradle ring + hammered bronze washbasin bowl + rolled rim + clear water
            part(
                &a.ring,
                &a.lacquer_wood,
                Transform::from_xyz(0.0, 0.78, 0.0).with_scale(Vec3::new(0.50, 0.08, 0.50)),
            );
            part(
                &a.cyl,
                &a.hammered_bronze,
                Transform::from_xyz(0.0, 0.82, 0.0).with_scale(Vec3::new(0.50, 0.14, 0.50)),
            );
            part(
                &a.ring,
                &a.hammered_bronze,
                Transform::from_xyz(0.0, 0.88, 0.0).with_scale(Vec3::new(0.54, 0.07, 0.54)),
            );
            // Carved hardwood towel rail + draped bleached-linen hand towel
            part(
                &a.cube,
                &a.lacquer_wood,
                Transform::from_xyz(0.0, 1.42, -0.20).with_scale(Vec3::new(0.66, 0.055, 0.06)),
            );
            part(
                &a.cube,
                &a.linen_towel,
                Transform::from_xyz(0.0, 1.18, -0.18).with_scale(Vec3::new(0.34, 0.44, 0.035)),
            );
            p.spawn((
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(a.warm_bath_water.clone()),
                bevy::light::NotShadowCaster,
                Transform::from_xyz(0.0, 0.87, 0.0).with_scale(Vec3::new(0.42, 0.02, 0.42)),
            ));
            parts += 1;
        }
        PropKind::WatermillStone => {
            // Heavy circular dressed granite pedestal plinth
            part(
                &a.cyl,
                &a.mill_granite,
                Transform::from_xyz(0.0, 0.18, 0.0).with_scale(Vec3::new(1.66, 0.36, 1.66)),
            );
            // Wooden flour-catching trough rim + pale milled flour bed
            part(
                &a.ring,
                &a.aged_timber,
                Transform::from_xyz(0.0, 0.40, 0.0).with_scale(Vec3::new(1.62, 0.18, 1.62)),
            );
            part(
                &a.cyl,
                &a.flour_dust,
                Transform::from_xyz(0.0, 0.38, 0.0).with_scale(Vec3::new(1.50, 0.04, 1.50)),
            );
            // Grooved lower bedstone + dark seam groove + radial-dressed upper runner stone
            part(
                &a.cyl,
                &a.mill_granite,
                Transform::from_xyz(0.0, 0.50, 0.0).with_scale(Vec3::new(1.28, 0.26, 1.28)),
            );
            part(
                &a.cyl,
                &a.mill_groove_stone,
                Transform::from_xyz(0.0, 0.64, 0.0).with_scale(Vec3::new(1.30, 0.04, 1.30)),
            );
            part(
                &a.cyl,
                &a.mill_granite,
                Transform::from_xyz(0.0, 0.79, 0.0).with_scale(Vec3::new(1.26, 0.28, 1.26)),
            );
            // Wave-11 (`P4.2` / `living_08`): Carved radial granite dressing ribs & forged-iron hoop
            // around runner stone + tapered iron-banded timber grain hopper (zero flat orange cube!)
            part(
                &a.ring,
                &a.iron_hoop,
                Transform::from_xyz(0.0, 0.80, 0.0).with_scale(Vec3::new(1.29, 0.07, 1.29)),
            );
            for ri in 0..6 {
                let ang = ri as f32 * (std::f32::consts::PI / 6.0);
                part(
                    &a.cube,
                    &a.mill_groove_stone,
                    Transform::from_xyz(0.0, 0.935, 0.0)
                        .with_rotation(Quat::from_rotation_y(ang))
                        .with_scale(Vec3::new(1.18, 0.025, 0.045)),
                );
            }
            // Cast-bronze central spindle & iron rynd hub
            part(
                &a.cyl,
                &a.hammered_bronze,
                Transform::from_xyz(0.0, 0.98, 0.0).with_scale(Vec3::new(0.24, 0.20, 0.24)),
            );
            // Flared 4-plank tapered wooden grain-feed hopper + iron corner bands + grain bed
            for &(ox, oz, rx, rz, sx, sz) in &[
                (0.0f32, 0.23f32, 0.28f32, 0.0f32, 0.56f32, 0.045f32),
                (0.0, -0.23, -0.28, 0.0, 0.56, 0.045),
                (0.23, 0.0, 0.0, -0.28, 0.045, 0.56),
                (-0.23, 0.0, 0.0, 0.28, 0.045, 0.56),
            ] {
                part(
                    &a.cube,
                    &a.aged_timber,
                    Transform::from_xyz(ox, 1.24, oz)
                        .with_rotation(Quat::from_euler(EulerRot::XYZ, rx, 0.0, rz))
                        .with_scale(Vec3::new(sx, 0.38, sz)),
                );
            }
            part(
                &a.cube,
                &a.flour_dust,
                Transform::from_xyz(0.0, 1.32, 0.0).with_scale(Vec3::new(0.42, 0.06, 0.42)),
            );
            part(
                &a.ring,
                &a.iron_hoop,
                Transform::from_xyz(0.0, 1.36, 0.0).with_scale(Vec3::new(0.62, 0.045, 0.62)),
            );
            for sx in [-0.42f32, 0.42] {
                part(
                    &a.cube,
                    &a.lacquer_wood,
                    Transform::from_xyz(sx, 1.06, 0.0).with_scale(Vec3::new(0.06, 0.46, 0.08)),
                );
            }
            // Flanking plump burlap grain sack beside the millstone trough
            part(
                &a.sphere,
                &a.burlap_sack,
                Transform::from_xyz(-0.92, 0.26, 0.46).with_scale(Vec3::new(0.46, 0.52, 0.38)),
            );
            // Radial hardwood sweep arm + turned grip handle
            part(
                &a.cube,
                &a.lacquer_wood,
                Transform::from_xyz(0.44, 0.90, 0.0).with_scale(Vec3::new(1.54, 0.09, 0.09)),
            );
            part(
                &a.cyl,
                &a.bamboo_pole,
                Transform::from_xyz(1.14, 1.01, 0.0).with_scale(Vec3::new(0.055, 0.26, 0.055)),
            );
        }
        PropKind::GranarySackStack => {
            // Raised damp-proof timber dunnage skids + plank deck
            for sz in [-0.38f32, 0.0, 0.38] {
                part(
                    &a.cube,
                    &a.aged_timber,
                    Transform::from_xyz(0.0, 0.045, sz).with_scale(Vec3::new(1.24, 0.09, 0.10)),
                );
            }
            part(
                &a.cube,
                &a.cedar_wood,
                Transform::from_xyz(0.0, 0.115, 0.0).with_scale(Vec3::new(1.26, 0.05, 1.00)),
            );
            // Tier 1: three plump burlap grain sacks
            for &(ox, oz, yaw) in &[
                (-0.32f32, -0.20f32, 0.12f32),
                (0.28, -0.18, -0.15),
                (-0.08, 0.24, 0.08),
            ] {
                part(
                    &a.sphere,
                    &a.burlap_sack,
                    Transform::from_xyz(ox, 0.30, oz)
                        .with_rotation(Quat::from_rotation_y(yaw))
                        .with_scale(Vec3::new(0.56, 0.34, 0.44)),
                );
            }
            // Tier 2: two cross-stacked burlap sacks
            for &(ox, oz, yaw) in &[(-0.18f32, -0.02f32, 1.48f32), (0.20, 0.02, 1.62)] {
                part(
                    &a.sphere,
                    &a.burlap_sack,
                    Transform::from_xyz(ox, 0.56, oz)
                        .with_rotation(Quat::from_rotation_y(yaw))
                        .with_scale(Vec3::new(0.52, 0.30, 0.40)),
                );
            }
            // Tier 3: upright tied top grain sack + hemp tie collar
            part(
                &a.cyl,
                &a.burlap_sack,
                Transform::from_xyz(0.0, 0.86, -0.02).with_scale(Vec3::new(0.36, 0.40, 0.34)),
            );
            part(
                &a.ring,
                &a.aged_timber,
                Transform::from_xyz(0.0, 1.03, -0.02).with_scale(Vec3::new(0.22, 0.06, 0.22)),
            );
            // Wooden Song grain-measure scoop box (`斗`) + pale grain top
            part(
                &a.cube,
                &a.lacquer_wood,
                Transform::from_xyz(0.42, 0.24, 0.32).with_scale(Vec3::new(0.26, 0.20, 0.26)),
            );
            part(
                &a.cube,
                &a.flour_dust,
                Transform::from_xyz(0.42, 0.345, 0.32).with_scale(Vec3::new(0.21, 0.02, 0.21)),
            );
        }
        PropKind::ClothBoltRack => {
            // Twin footed Song hardwood display rack uprights + top cornice bar
            for sx in [-0.62f32, 0.62] {
                part(
                    &a.cube,
                    &a.lacquer_wood,
                    Transform::from_xyz(sx, 0.04, 0.0).with_scale(Vec3::new(0.10, 0.08, 0.68)),
                );
                part(
                    &a.cube,
                    &a.lacquer_wood,
                    Transform::from_xyz(sx, 0.83, 0.0).with_scale(Vec3::new(0.08, 1.58, 0.08)),
                );
            }
            part(
                &a.cube,
                &a.lacquer_wood,
                Transform::from_xyz(0.0, 1.64, 0.0).with_scale(Vec3::new(1.44, 0.09, 0.10)),
            );
            // Three horizontal dowel support bars
            for by in [0.46f32, 0.92, 1.38] {
                part(
                    &a.cyl,
                    &a.aged_timber,
                    Transform::from_xyz(0.0, by, 0.0)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(0.045, 1.24, 0.045)),
                );
            }
            // Four rolled Song mineral-dye silk bolts (indigo, ochre, cinnabar, celadon)
            for &(ox, oy, oz, len, mat_idx) in &[
                (-0.28f32, 0.46f32, 0.0f32, 0.52f32, 0usize),
                (0.28, 0.46, 0.0, 0.52, 3),
                (0.0, 0.92, 0.0, 1.08, 1),
                (0.0, 1.38, 0.0, 1.08, 2),
            ] {
                let mat = match mat_idx {
                    0 => &a.silk_indigo,
                    1 => &a.silk_cinnabar,
                    2 => &a.silk_celadon,
                    _ => &a.silk_ochre,
                };
                part(
                    &a.cyl,
                    mat,
                    Transform::from_xyz(ox, oy, oz)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(0.19, len, 0.19)),
                );
            }
            // Draped silk fabric swatches cascading down the front of the rack
            part(
                &a.cube,
                &a.silk_cinnabar,
                Transform::from_xyz(-0.26, 0.64, 0.10).with_scale(Vec3::new(0.34, 0.56, 0.025)),
            );
            part(
                &a.cube,
                &a.silk_celadon,
                Transform::from_xyz(0.24, 1.08, 0.10).with_scale(Vec3::new(0.38, 0.60, 0.025)),
            );
        }
        PropKind::TheaterBenchRow => {
            // Three mortised trestle leg supports + lower foot-stretcher rail
            for sx in [-0.68f32, 0.0, 0.68] {
                part(
                    &a.cube,
                    &a.aged_timber,
                    Transform::from_xyz(sx, 0.22, 0.0).with_scale(Vec3::new(0.08, 0.44, 0.36)),
                );
            }
            part(
                &a.cube,
                &a.aged_timber,
                Transform::from_xyz(0.0, 0.14, 0.0).with_scale(Vec3::new(1.44, 0.06, 0.07)),
            );
            // Broad beveled Song theater seat plank + decorative front apron (facing `-Z` toward stage!)
            part(
                &a.cube,
                &a.lacquer_wood,
                Transform::from_xyz(0.0, 0.46, 0.0).with_scale(Vec3::new(1.74, 0.07, 0.38)),
            );
            part(
                &a.cube,
                &a.cedar_wood,
                Transform::from_xyz(0.0, 0.40, -0.16).with_scale(Vec3::new(1.66, 0.06, 0.03)),
            );
            // Rear backrest stiles, carved top rail, and rear tea-cup ledge on `+Z` so audience faces `-Z` stage
            for sx in [-0.68f32, 0.68] {
                part(
                    &a.cube,
                    &a.lacquer_wood,
                    Transform::from_xyz(sx, 0.64, 0.17).with_scale(Vec3::new(0.07, 0.36, 0.055)),
                );
            }
            part(
                &a.cube,
                &a.lacquer_wood,
                Transform::from_xyz(0.0, 0.78, 0.17).with_scale(Vec3::new(1.74, 0.08, 0.055)),
            );
            part(
                &a.cube,
                &a.cedar_wood,
                Transform::from_xyz(0.0, 0.62, 0.22).with_scale(Vec3::new(1.66, 0.04, 0.10)),
            );
        }
        PropKind::NightsoilWaterYoke => {
            // Low timber ground resting cradle
            part(
                &a.cube,
                &a.aged_timber,
                Transform::from_xyz(0.0, 0.03, 0.0).with_scale(Vec3::new(0.54, 0.06, 0.24)),
            );
            // Twin iron-hooped lidded cedar buckets suspended at both ends of the bamboo yoke
            for sx in [-0.52f32, 0.52] {
                part(
                    &a.cyl,
                    &a.cedar_wood,
                    Transform::from_xyz(sx, 0.22, 0.0).with_scale(Vec3::new(0.34, 0.44, 0.34)),
                );
                for hy in [0.12f32, 0.33] {
                    part(
                        &a.ring,
                        &a.iron_hoop,
                        Transform::from_xyz(sx, hy, 0.0).with_scale(Vec3::new(0.36, 0.045, 0.36)),
                    );
                }
                part(
                    &a.cyl,
                    &a.aged_timber,
                    Transform::from_xyz(sx, 0.455, 0.0).with_scale(Vec3::new(0.36, 0.04, 0.36)),
                );
                part(
                    &a.cyl,
                    &a.burlap_sack,
                    Transform::from_xyz(sx, 0.62, 0.0).with_scale(Vec3::new(0.022, 0.32, 0.022)),
                );
            }
            // Seasoned arched bamboo carrying pole (`扁担`)
            part(
                &a.cube,
                &a.bamboo_pole,
                Transform::from_xyz(0.0, 0.78, 0.0).with_scale(Vec3::new(1.44, 0.048, 0.072)),
            );
        }
        _ => {}
    }
    parts
}

/// Venue/district-themed Northern Song tabletop ware display archetype (`VAR-5`) populating
/// `PropKind::StallTable` and `PropKind::ServingCounter` tops with sculpted multi-part PBR wares.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum StallWareTheme {
    SilkTextile,
    Apothecary,
    TavernTeaFood,
    GranaryWatermill,
    BathhouseSanitationTemple,
    CraftsPorcelain,
    CraftsCalligraphy,
    CraftsIronware,
}

#[cfg(test)]
pub(crate) const ALL_STALL_WARE_THEMES: [StallWareTheme; 8] = [
    StallWareTheme::SilkTextile,
    StallWareTheme::Apothecary,
    StallWareTheme::TavernTeaFood,
    StallWareTheme::GranaryWatermill,
    StallWareTheme::BathhouseSanitationTemple,
    StallWareTheme::CraftsPorcelain,
    StallWareTheme::CraftsCalligraphy,
    StallWareTheme::CraftsIronware,
];

/// Shared unit-bounded (`[-0.5, +0.5]^3`) tangent-bearing meshes and calibrated Northern Song PBR
/// materials for tabletop wares displayed on `PropKind::StallTable` and `PropKind::ServingCounter`.
pub(crate) struct StallWareAssets {
    pub cube: Handle<Mesh>,
    pub cyl: Handle<Mesh>,
    pub sphere: Handle<Mesh>,
    pub cone: Handle<Mesh>,
    pub ring: Handle<Mesh>,
    pub silk_indigo: Handle<StandardMaterial>,
    pub silk_cinnabar: Handle<StandardMaterial>,
    pub silk_celadon: Handle<StandardMaterial>,
    pub silk_ochre: Handle<StandardMaterial>,
    pub bamboo_weave: Handle<StandardMaterial>,
    pub cedar_wood: Handle<StandardMaterial>,
    pub dark_lacquer: Handle<StandardMaterial>,
    pub vermilion_lacquer: Handle<StandardMaterial>,
    pub celadon_glaze: Handle<StandardMaterial>,
    pub cobalt_porcelain: Handle<StandardMaterial>,
    pub brass_burnished: Handle<StandardMaterial>,
    pub forged_steel: Handle<StandardMaterial>,
    pub cast_iron: Handle<StandardMaterial>,
    pub inkstone_slate: Handle<StandardMaterial>,
    pub herb_mugwort: Handle<StandardMaterial>,
    pub paper_cream: Handle<StandardMaterial>,
    pub bamboo_paper: Handle<StandardMaterial>,
    pub rice_ivory: Handle<StandardMaterial>,
    pub millet_gold: Handle<StandardMaterial>,
    pub pastry_gold: Handle<StandardMaterial>,
    pub soapberry_amber: Handle<StandardMaterial>,
    pub incense_brown: Handle<StandardMaterial>,
    pub burlap_sachet: Handle<StandardMaterial>,
    pub lamp_wick: Handle<StandardMaterial>,
}

impl StallWareAssets {
    pub(crate) fn build(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        tex: &ProceduralTextures,
    ) -> Self {
        fn flat(
            materials: &mut Assets<StandardMaterial>,
            r: f32,
            g: f32,
            b: f32,
            rough: f32,
            metal: f32,
        ) -> Handle<StandardMaterial> {
            let cal_metal = crate::textures::PbrTriple::calibrate_dielectric_metallic(metal);
            let cal_refl =
                crate::textures::PbrTriple::calibrate_dielectric_reflectance(rough, cal_metal);
            materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                perceptual_roughness: rough,
                reflectance: cal_refl,
                metallic: cal_metal,
                ..default()
            })
        }
        Self {
            cube: meshes.add(with_tangents(Cuboid::from_length(1.0).into())),
            cyl: meshes.add(with_tangents(Cylinder::new(0.5, 1.0).into())),
            sphere: meshes.add(with_tangents(Sphere::new(0.5).mesh().ico(2).unwrap())),
            cone: meshes.add(with_tangents(Cone::new(0.5, 1.0).into())),
            ring: meshes.add(build_unit_height_ring_mesh()),
            silk_indigo: tex.linen_fabric.to_material(
                materials,
                Color::srgb(0.18, 0.30, 0.48),
                0.86,
                0.0,
            ),
            silk_cinnabar: tex.linen_fabric.to_material(
                materials,
                Color::srgb(0.68, 0.22, 0.18),
                0.86,
                0.0,
            ),
            silk_celadon: tex.linen_fabric.to_material(
                materials,
                Color::srgb(0.42, 0.62, 0.54),
                0.86,
                0.0,
            ),
            silk_ochre: tex.linen_fabric.to_material(
                materials,
                Color::srgb(0.80, 0.66, 0.38),
                0.86,
                0.0,
            ),
            bamboo_weave: tex.oak_plank.to_material(
                materials,
                Color::srgb(0.76, 0.64, 0.38),
                0.88,
                0.0,
            ),
            cedar_wood: tex.oak_plank.to_material(
                materials,
                Color::srgb(0.66, 0.48, 0.30),
                0.90,
                0.0,
            ),
            dark_lacquer: tex.door_timber.to_material(
                materials,
                Color::srgb(0.28, 0.16, 0.11),
                0.72,
                0.0,
            ),
            vermilion_lacquer: tex.door_timber.to_material(
                materials,
                Color::srgb(0.64, 0.18, 0.13),
                0.70,
                0.0,
            ),
            celadon_glaze: tex.celadon_glaze.to_material(
                materials,
                Color::srgb(0.64, 0.78, 0.72),
                0.48,
                0.0,
            ),
            cobalt_porcelain: tex.celadon_glaze.to_material(
                materials,
                Color::srgb(0.86, 0.89, 0.92),
                0.46,
                0.0,
            ),
            brass_burnished: tex.brass.to_material(
                materials,
                Color::srgb(0.76, 0.58, 0.26),
                0.30,
                0.80,
            ),
            forged_steel: flat(materials, 0.76, 0.80, 0.84, 0.26, 0.88),
            cast_iron: flat(materials, 0.22, 0.24, 0.26, 0.48, 0.78),
            inkstone_slate: tex.roof_slate.to_material(
                materials,
                Color::srgb(0.18, 0.20, 0.23),
                0.76,
                0.0,
            ),
            herb_mugwort: flat(materials, 0.32, 0.46, 0.28, 0.90, 0.0),
            paper_cream: tex.linen_fabric.to_material(
                materials,
                Color::srgb(0.90, 0.86, 0.76),
                1.0,
                0.0,
            ),
            bamboo_paper: flat(materials, 0.82, 0.75, 0.58, 0.90, 0.0),
            rice_ivory: flat(materials, 0.92, 0.90, 0.84, 0.92, 0.0),
            millet_gold: flat(materials, 0.86, 0.72, 0.34, 0.90, 0.0),
            pastry_gold: flat(materials, 0.78, 0.56, 0.28, 0.84, 0.0),
            soapberry_amber: flat(materials, 0.56, 0.38, 0.20, 0.68, 0.0),
            incense_brown: flat(materials, 0.46, 0.30, 0.18, 0.88, 0.0),
            burlap_sachet: tex.linen_fabric.to_material(
                materials,
                Color::srgb(0.72, 0.63, 0.47),
                1.0,
                0.0,
            ),
            lamp_wick: materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.82, 0.42),
                emissive: LinearRgba::new(2.8, 1.45, 0.32, 1.0),
                unlit: true,
                ..default()
            }),
        }
    }

    #[cfg(test)]
    pub(crate) fn headless_default(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        let mut solid = |r: f32, g: f32, b: f32, rough: f32, metal: f32| {
            materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                perceptual_roughness: rough,
                metallic: metal,
                ..default()
            })
        };
        Self {
            cube: meshes.add(with_tangents(Cuboid::from_length(1.0).into())),
            cyl: meshes.add(with_tangents(Cylinder::new(0.5, 1.0).into())),
            sphere: meshes.add(with_tangents(Sphere::new(0.5).mesh().ico(2).unwrap())),
            cone: meshes.add(with_tangents(Cone::new(0.5, 1.0).into())),
            ring: meshes.add(build_unit_height_ring_mesh()),
            silk_indigo: solid(0.18, 0.30, 0.48, 0.62, 0.02),
            silk_cinnabar: solid(0.68, 0.22, 0.18, 0.60, 0.02),
            silk_celadon: solid(0.42, 0.62, 0.54, 0.58, 0.02),
            silk_ochre: solid(0.80, 0.66, 0.38, 0.62, 0.02),
            bamboo_weave: solid(0.76, 0.64, 0.38, 0.70, 0.02),
            cedar_wood: solid(0.66, 0.48, 0.30, 0.68, 0.02),
            dark_lacquer: solid(0.28, 0.16, 0.11, 0.42, 0.05),
            vermilion_lacquer: solid(0.64, 0.18, 0.13, 0.38, 0.04),
            celadon_glaze: solid(0.64, 0.78, 0.72, 0.22, 0.04),
            cobalt_porcelain: solid(0.86, 0.89, 0.92, 0.20, 0.04),
            brass_burnished: solid(0.76, 0.58, 0.26, 0.30, 0.80),
            forged_steel: solid(0.76, 0.80, 0.84, 0.26, 0.88),
            cast_iron: solid(0.22, 0.24, 0.26, 0.48, 0.78),
            inkstone_slate: solid(0.18, 0.20, 0.23, 0.44, 0.06),
            herb_mugwort: solid(0.32, 0.46, 0.28, 0.88, 0.0),
            paper_cream: solid(0.90, 0.86, 0.76, 0.86, 0.0),
            bamboo_paper: solid(0.82, 0.75, 0.58, 0.90, 0.0),
            rice_ivory: solid(0.92, 0.90, 0.84, 0.92, 0.0),
            millet_gold: solid(0.86, 0.72, 0.34, 0.90, 0.0),
            pastry_gold: solid(0.78, 0.56, 0.28, 0.78, 0.0),
            soapberry_amber: solid(0.56, 0.38, 0.20, 0.62, 0.02),
            incense_brown: solid(0.46, 0.30, 0.18, 0.86, 0.0),
            burlap_sachet: solid(0.72, 0.63, 0.47, 0.90, 0.0),
            lamp_wick: solid(1.0, 0.82, 0.42, 0.50, 0.0),
        }
    }
}

/// Maps a Chinese venue or stall label (`BuildingDef::name_zh` or `StallDef::label`) to its
/// authentic Northern Song tabletop ware display archetype (`VAR-5`).
pub(crate) fn classify_label_to_stall_ware_theme(label: &str) -> Option<StallWareTheme> {
    if label.contains("丝")
        || label.contains("绸")
        || label.contains("缎")
        || label.contains("布")
        || label.contains("织")
        || label.contains("染")
        || label.contains("帛")
        || label.contains("锦")
    {
        return Some(StallWareTheme::SilkTextile);
    }
    if label.contains("药") || label.contains("医") || label.contains("春堂") {
        return Some(StallWareTheme::Apothecary);
    }
    if label.contains("粮")
        || label.contains("仓")
        || label.contains("磨")
        || label.contains("米")
        || label.contains("盐")
        || label.contains("麦")
    {
        return Some(StallWareTheme::GranaryWatermill);
    }
    if label.contains("混堂")
        || label.contains("浴")
        || label.contains("净房")
        || label.contains("寺")
        || label.contains("庙")
        || label.contains("刹")
        || label.contains("观")
        || label.contains("禅")
        || label.contains("祠")
    {
        return Some(StallWareTheme::BathhouseSanitationTemple);
    }
    if label.contains("书") || label.contains("画") || label.contains("院") || label.contains("墨")
    {
        return Some(StallWareTheme::CraftsCalligraphy);
    }
    if label.contains("铁")
        || label.contains("兵")
        || label.contains("锻")
        || label.contains("铸")
        || label.contains("巡")
    {
        return Some(StallWareTheme::CraftsIronware);
    }
    if label.contains("瓷") || label.contains("窑") || label.contains("陶") {
        return Some(StallWareTheme::CraftsPorcelain);
    }
    if label.contains("酒")
        || label.contains("茶")
        || label.contains("食")
        || label.contains("樊楼")
        || label.contains("瓦舍")
        || label.contains("戏")
        || label.contains("鲜")
        || label.contains("藕")
        || label.contains("鱼")
        || label.contains("早市")
        || label.contains("夜市")
        || label.contains("茗")
        || label.contains("楼")
        || label.contains("轩")
        || label.contains("客栈")
    {
        return Some(StallWareTheme::TavernTeaFood);
    }
    None
}

/// Deterministically resolves the tabletop ware theme for any `PropKind::StallTable` or
/// `PropKind::ServingCounter` from its owning `BuildingDef`, nearest `StallDef`, or world coords.
pub(crate) fn classify_stall_ware_theme(
    scene: &SettlementScene,
    building_id: Option<BuildingId>,
    x_mm: i32,
    z_mm: i32,
) -> StallWareTheme {
    if let Some(bid) = building_id
        && let Some(b) = scene.buildings.iter().find(|b| b.id == bid)
        && let Some(theme) = classify_label_to_stall_ware_theme(b.name_zh)
    {
        return theme;
    }
    let mut best_stall: Option<(i64, &str)> = None;
    for st in &scene.stalls {
        let dx = i64::from(st.x_mm - x_mm);
        let dz = i64::from(st.z_mm - z_mm);
        if dx.abs() <= 3_500 && dz.abs() <= 3_500 {
            let d2 = dx * dx + dz * dz;
            if best_stall.is_none_or(|(best_d2, _)| d2 < best_d2) {
                best_stall = Some((d2, st.label));
            }
        }
    }
    if let Some((_, lbl)) = best_stall
        && let Some(theme) = classify_label_to_stall_ware_theme(lbl)
    {
        return theme;
    }
    let h = ((x_mm.wrapping_mul(31) ^ z_mm.wrapping_mul(17)).unsigned_abs()) % 6;
    match h {
        0 => StallWareTheme::TavernTeaFood,
        1 => StallWareTheme::SilkTextile,
        2 => StallWareTheme::Apothecary,
        3 => StallWareTheme::CraftsPorcelain,
        4 => StallWareTheme::CraftsCalligraphy,
        _ => StallWareTheme::GranaryWatermill,
    }
}

/// Spawns deterministic, venue-themed sculpted multi-part Song PBR wares seated strictly flush
/// atop a `PropKind::StallTable` or `PropKind::ServingCounter` (`VAR-5`), keeping every mesh inside
/// `[-top_w * 0.5, +top_w * 0.5] × [-top_d * 0.5, +top_d * 0.5]` with zero collision changes.
pub(crate) fn spawn_stall_tabletop_wares(
    p: &mut ChildSpawnerCommands,
    theme: StallWareTheme,
    a: &StallWareAssets,
    table_y: f32,
    top_w: f32,
    top_d: f32,
    seed: u32,
) -> usize {
    let sx = (top_w * 0.5 - 0.22).clamp(0.24, 0.90);
    let sz = (top_d * 0.5 - 0.18).clamp(0.14, 0.32);
    let flip = if seed.is_multiple_of(2) {
        1.0f32
    } else {
        -1.0f32
    };
    let lx = -sx * 0.62 * flip;
    let mx = sx * 0.02 * flip;
    let rx = sx * 0.62 * flip;
    let mut parts = 0usize;

    // Places a unit-bounded (`[-0.5, +0.5]^3`) mesh so its exact rotated bottom sits at
    // `table_y + y_off`, guaranteeing 0.000 m floating and 0.000 m slab penetration!
    let mut put = |mesh: &Handle<Mesh>,
                   mat: &Handle<StandardMaterial>,
                   x: f32,
                   y_off: f32,
                   z: f32,
                   rot: Quat,
                   scale: Vec3| {
        let half_y = ((rot * Vec3::X).y.abs() * scale.x
            + (rot * Vec3::Y).y.abs() * scale.y
            + (rot * Vec3::Z).y.abs() * scale.z)
            * 0.5;
        p.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            bevy::light::NotShadowCaster,
            Transform::from_xyz(x, table_y + y_off + half_y, z)
                .with_rotation(rot)
                .with_scale(scale),
        ));
        parts += 1;
    };

    match theme {
        StallWareTheme::SilkTextile => {
            // Left bay: pyramid of 3 rolled dyed Song silk bolts (indigo, cinnabar, celadon) + brass ties
            let bolt_rot = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            put(
                &a.cyl,
                &a.silk_indigo,
                lx - 0.065,
                0.0,
                -sz * 0.10,
                bolt_rot,
                Vec3::new(0.115, 0.32, 0.115),
            );
            put(
                &a.cyl,
                &a.silk_cinnabar,
                lx + 0.065,
                0.0,
                -sz * 0.08,
                bolt_rot,
                Vec3::new(0.115, 0.32, 0.115),
            );
            put(
                &a.cyl,
                &a.silk_celadon,
                lx,
                0.095,
                -sz * 0.09,
                bolt_rot,
                Vec3::new(0.11, 0.31, 0.11),
            );
            for bx in [lx - 0.065, lx + 0.065] {
                put(
                    &a.ring,
                    &a.brass_burnished,
                    bx,
                    0.0,
                    -sz * 0.09,
                    bolt_rot,
                    Vec3::new(0.122, 0.024, 0.122),
                );
            }
            // Center bay: folded dyed brocade stack + carved tailor's wooden yardstick (`尺`)
            put(
                &a.cube,
                &a.silk_ochre,
                mx,
                0.0,
                -sz * 0.14,
                Quat::from_rotation_y(0.06),
                Vec3::new(0.28, 0.048, 0.22),
            );
            put(
                &a.cube,
                &a.silk_indigo,
                mx,
                0.048,
                -sz * 0.14,
                Quat::from_rotation_y(-0.05),
                Vec3::new(0.26, 0.044, 0.20),
            );
            put(
                &a.cube,
                &a.silk_cinnabar,
                mx,
                0.092,
                -sz * 0.14,
                Quat::from_rotation_y(0.08),
                Vec3::new(0.24, 0.038, 0.18),
            );
            put(
                &a.cube,
                &a.cedar_wood,
                mx,
                0.0,
                sz * 0.44,
                Quat::from_rotation_y(-0.08),
                Vec3::new(0.42, 0.016, 0.036),
            );
            put(
                &a.cube,
                &a.brass_burnished,
                mx - 0.19,
                0.002,
                sz * 0.45,
                Quat::from_rotation_y(-0.08),
                Vec3::new(0.032, 0.018, 0.038),
            );
            // Right bay: standing bamboo embroidery hoop (`绣绷`) with stretched cream silk & crimson motif
            put(
                &a.cube,
                &a.cedar_wood,
                rx,
                0.0,
                0.0,
                Quat::IDENTITY,
                Vec3::new(0.14, 0.028, 0.10),
            );
            let hoop_rot = Quat::from_euler(EulerRot::XYZ, 1.38, 0.18 * flip, 0.0);
            put(
                &a.ring,
                &a.bamboo_weave,
                rx,
                0.022,
                -0.01,
                hoop_rot,
                Vec3::new(0.22, 0.024, 0.22),
            );
            put(
                &a.cyl,
                &a.paper_cream,
                rx,
                0.032,
                -0.01,
                hoop_rot,
                Vec3::new(0.195, 0.008, 0.195),
            );
            put(
                &a.cyl,
                &a.silk_cinnabar,
                rx,
                0.098,
                0.006,
                hoop_rot,
                Vec3::new(0.065, 0.010, 0.065),
            );
        }
        StallWareTheme::Apothecary => {
            // Left bay: twin glazed celadon & cobalt apothecary medicine jars with dark-wood lids
            for &(ox, oz, h, dia, is_cobalt) in &[
                (-0.085f32, -sz * 0.12, 0.22f32, 0.14f32, false),
                (0.085, sz * 0.14, 0.18, 0.125, true),
            ] {
                let jar_mat = if is_cobalt {
                    &a.cobalt_porcelain
                } else {
                    &a.celadon_glaze
                };
                put(
                    &a.cyl,
                    jar_mat,
                    lx + ox,
                    0.0,
                    oz,
                    Quat::IDENTITY,
                    Vec3::new(dia, h, dia),
                );
                put(
                    &a.cyl,
                    &a.dark_lacquer,
                    lx + ox,
                    h,
                    oz,
                    Quat::IDENTITY,
                    Vec3::new(dia * 0.78, 0.036, dia * 0.78),
                );
                put(
                    &a.cube,
                    &a.vermilion_lacquer,
                    lx + ox,
                    h * 0.34,
                    oz + dia * 0.48,
                    Quat::IDENTITY,
                    Vec3::new(0.048, 0.068, 0.012),
                );
            }
            // Center bay: Northern Song brass balance herb scale (`戥秤`)
            put(
                &a.cube,
                &a.dark_lacquer,
                mx,
                0.0,
                -sz * 0.08,
                Quat::IDENTITY,
                Vec3::new(0.14, 0.026, 0.10),
            );
            put(
                &a.cyl,
                &a.brass_burnished,
                mx,
                0.026,
                -sz * 0.08,
                Quat::IDENTITY,
                Vec3::new(0.022, 0.24, 0.022),
            );
            put(
                &a.cube,
                &a.brass_burnished,
                mx,
                0.245,
                -sz * 0.08,
                Quat::from_rotation_z(0.05),
                Vec3::new(0.28, 0.014, 0.014),
            );
            for &(side, dy) in &[(-0.125f32, 0.12f32), (0.125, 0.132)] {
                put(
                    &a.cyl,
                    &a.brass_burnished,
                    mx + side,
                    dy,
                    -sz * 0.08,
                    Quat::IDENTITY,
                    Vec3::new(0.082, 0.016, 0.082),
                );
            }
            // Right bay: dried mugwort herb bundles + paper-wrapped remedy packets tied with red cord
            let bundle_rot =
                Quat::from_euler(EulerRot::XYZ, 0.0, 0.25, std::f32::consts::FRAC_PI_2);
            put(
                &a.cyl,
                &a.herb_mugwort,
                rx - 0.04,
                0.0,
                -sz * 0.20,
                bundle_rot,
                Vec3::new(0.082, 0.24, 0.082),
            );
            put(
                &a.cyl,
                &a.herb_mugwort,
                rx + 0.03,
                0.068,
                -sz * 0.14,
                Quat::from_euler(EulerRot::XYZ, 0.0, -0.18, std::f32::consts::FRAC_PI_2),
                Vec3::new(0.076, 0.23, 0.076),
            );
            for &(px, pz, py) in &[
                (rx - 0.06, sz * 0.30, 0.0f32),
                (rx + 0.06, sz * 0.28, 0.0),
                (rx, sz * 0.29, 0.040),
            ] {
                put(
                    &a.cube,
                    &a.paper_cream,
                    px,
                    py,
                    pz,
                    Quat::from_rotation_y(0.14),
                    Vec3::new(0.105, 0.038, 0.095),
                );
            }
            put(
                &a.cube,
                &a.silk_cinnabar,
                rx,
                0.078,
                sz * 0.29,
                Quat::from_rotation_y(0.14),
                Vec3::new(0.108, 0.008, 0.014),
            );
        }
        StallWareTheme::TavernTeaFood => {
            // Left bay: 2-tier woven bamboo steamer basket (`竹蒸笼`) with domed lid & handle
            put(
                &a.cyl,
                &a.bamboo_weave,
                lx,
                0.0,
                -sz * 0.06,
                Quat::IDENTITY,
                Vec3::new(0.26, 0.11, 0.26),
            );
            put(
                &a.ring,
                &a.cedar_wood,
                lx,
                0.095,
                -sz * 0.06,
                Quat::IDENTITY,
                Vec3::new(0.27, 0.022, 0.27),
            );
            put(
                &a.cyl,
                &a.bamboo_weave,
                lx,
                0.11,
                -sz * 0.06,
                Quat::IDENTITY,
                Vec3::new(0.25, 0.105, 0.25),
            );
            put(
                &a.cone,
                &a.bamboo_weave,
                lx,
                0.212,
                -sz * 0.06,
                Quat::IDENTITY,
                Vec3::new(0.26, 0.072, 0.26),
            );
            // Center bay: lacquered vermilion dim-sum tray holding golden pastries + spice bowl
            put(
                &a.cube,
                &a.vermilion_lacquer,
                mx,
                0.0,
                sz * 0.08,
                Quat::from_rotation_y(0.05),
                Vec3::new(0.32, 0.024, 0.24),
            );
            for &(bx, bz) in &[
                (-0.075f32, -0.045f32),
                (0.055, -0.048),
                (-0.065, 0.052),
                (0.068, 0.046),
            ] {
                put(
                    &a.sphere,
                    &a.pastry_gold,
                    mx + bx,
                    0.022,
                    sz * 0.08 + bz,
                    Quat::IDENTITY,
                    Vec3::new(0.085, 0.048, 0.085),
                );
            }
            put(
                &a.cyl,
                &a.cobalt_porcelain,
                mx,
                0.0,
                -sz * 0.54,
                Quat::IDENTITY,
                Vec3::new(0.095, 0.052, 0.095),
            );
            // Right bay: glazed wine flagon (`执壶`), celadon tea caddy & twin tea cups
            put(
                &a.cyl,
                &a.celadon_glaze,
                rx - 0.07,
                0.0,
                -sz * 0.14,
                Quat::IDENTITY,
                Vec3::new(0.11, 0.16, 0.11),
            );
            put(
                &a.cyl,
                &a.brass_burnished,
                rx - 0.07,
                0.16,
                -sz * 0.14,
                Quat::IDENTITY,
                Vec3::new(0.078, 0.028, 0.078),
            );
            put(
                &a.sphere,
                &a.cobalt_porcelain,
                rx + 0.08,
                0.0,
                -sz * 0.04,
                Quat::IDENTITY,
                Vec3::new(0.115, 0.15, 0.115),
            );
            put(
                &a.cyl,
                &a.cobalt_porcelain,
                rx + 0.08,
                0.13,
                -sz * 0.04,
                Quat::IDENTITY,
                Vec3::new(0.042, 0.095, 0.042),
            );
            for cx in [rx - 0.04, rx + 0.05] {
                put(
                    &a.cyl,
                    &a.celadon_glaze,
                    cx,
                    0.0,
                    sz * 0.42,
                    Quat::IDENTITY,
                    Vec3::new(0.058, 0.046, 0.058),
                );
            }
        }
        StallWareTheme::GranaryWatermill => {
            // Left bay: wooden grain-measure `斗` filled with heaped ivory rice + iron rim
            put(
                &a.cube,
                &a.cedar_wood,
                lx,
                0.0,
                -sz * 0.05,
                Quat::from_rotation_y(0.08),
                Vec3::new(0.24, 0.19, 0.24),
            );
            put(
                &a.cube,
                &a.cast_iron,
                lx,
                0.172,
                -sz * 0.05,
                Quat::from_rotation_y(0.08),
                Vec3::new(0.252, 0.022, 0.252),
            );
            put(
                &a.cone,
                &a.rice_ivory,
                lx,
                0.185,
                -sz * 0.05,
                Quat::IDENTITY,
                Vec3::new(0.21, 0.088, 0.21),
            );
            // Center bay: carved wooden flour scoop (`面瓢`) + millet & well-salt sample dishes
            put(
                &a.cyl,
                &a.cedar_wood,
                mx - 0.03,
                0.0,
                sz * 0.24,
                Quat::from_rotation_y(0.35),
                Vec3::new(0.11, 0.055, 0.14),
            );
            put(
                &a.cube,
                &a.cedar_wood,
                mx + 0.07,
                0.024,
                sz * 0.30,
                Quat::from_rotation_y(0.35),
                Vec3::new(0.15, 0.024, 0.028),
            );
            put(
                &a.cyl,
                &a.dark_lacquer,
                mx - 0.08,
                0.0,
                -sz * 0.34,
                Quat::IDENTITY,
                Vec3::new(0.125, 0.038, 0.125),
            );
            put(
                &a.cone,
                &a.millet_gold,
                mx - 0.08,
                0.034,
                -sz * 0.34,
                Quat::IDENTITY,
                Vec3::new(0.105, 0.042, 0.105),
            );
            put(
                &a.cyl,
                &a.dark_lacquer,
                mx + 0.08,
                0.0,
                -sz * 0.32,
                Quat::IDENTITY,
                Vec3::new(0.12, 0.038, 0.12),
            );
            put(
                &a.cone,
                &a.rice_ivory,
                mx + 0.08,
                0.034,
                -sz * 0.32,
                Quat::IDENTITY,
                Vec3::new(0.10, 0.040, 0.10),
            );
            // Right bay: trio of knotted spice/salt/grain sachets with red inspection seals
            for &(ox, oz, sc, mat_burlap) in &[
                (-0.075f32, -sz * 0.12, 1.0f32, true),
                (0.075, -sz * 0.08, 0.92, false),
                (0.0, sz * 0.26, 0.88, true),
            ] {
                let sm = if mat_burlap {
                    &a.burlap_sachet
                } else {
                    &a.paper_cream
                };
                put(
                    &a.sphere,
                    sm,
                    rx + ox,
                    0.0,
                    oz,
                    Quat::IDENTITY,
                    Vec3::new(0.13 * sc, 0.145 * sc, 0.13 * sc),
                );
                put(
                    &a.cyl,
                    &a.silk_cinnabar,
                    rx + ox,
                    0.135 * sc,
                    oz,
                    Quat::IDENTITY,
                    Vec3::new(0.044 * sc, 0.022 * sc, 0.044 * sc),
                );
            }
        }
        StallWareTheme::BathhouseSanitationTemple => {
            // Left bay: woven bamboo basket of soapberry cakes & mugwort bath-herb sachets
            put(
                &a.cyl,
                &a.bamboo_weave,
                lx,
                0.0,
                0.0,
                Quat::IDENTITY,
                Vec3::new(0.24, 0.10, 0.24),
            );
            put(
                &a.ring,
                &a.cedar_wood,
                lx,
                0.088,
                0.0,
                Quat::IDENTITY,
                Vec3::new(0.25, 0.020, 0.25),
            );
            for &(ox, oz, is_herb) in &[
                (-0.055f32, -0.035f32, false),
                (0.052, -0.025, true),
                (-0.01, 0.050, false),
                (0.045, 0.040, true),
            ] {
                put(
                    &a.sphere,
                    if is_herb {
                        &a.herb_mugwort
                    } else {
                        &a.soapberry_amber
                    },
                    lx + ox,
                    0.076,
                    oz,
                    Quat::IDENTITY,
                    Vec3::new(0.085, 0.058, 0.078),
                );
            }
            // Center bay: neatly stacked bamboo paper (`竹筹草纸`) + folded ivory & celadon linen towels
            put(
                &a.cube,
                &a.bamboo_paper,
                mx - 0.09,
                0.0,
                -sz * 0.05,
                Quat::from_rotation_y(0.04),
                Vec3::new(0.16, 0.075, 0.20),
            );
            put(
                &a.cube,
                &a.paper_cream,
                mx + 0.09,
                0.0,
                -sz * 0.05,
                Quat::from_rotation_y(-0.05),
                Vec3::new(0.17, 0.045, 0.21),
            );
            put(
                &a.cube,
                &a.silk_celadon,
                mx + 0.09,
                0.045,
                -sz * 0.05,
                Quat::from_rotation_y(0.03),
                Vec3::new(0.16, 0.042, 0.20),
            );
            // Right bay: agarwood temple incense bundles + hammered-bronze saucer oil lamp (`油灯`)
            let inc_rot = Quat::from_euler(EulerRot::XYZ, 0.0, 0.22, std::f32::consts::FRAC_PI_2);
            put(
                &a.cyl,
                &a.incense_brown,
                rx - 0.06,
                0.0,
                -sz * 0.16,
                inc_rot,
                Vec3::new(0.058, 0.24, 0.058),
            );
            put(
                &a.cyl,
                &a.vermilion_lacquer,
                rx - 0.06,
                0.0,
                -sz * 0.16,
                inc_rot,
                Vec3::new(0.064, 0.052, 0.064),
            );
            put(
                &a.cyl,
                &a.brass_burnished,
                rx + 0.08,
                0.0,
                sz * 0.18,
                Quat::IDENTITY,
                Vec3::new(0.125, 0.024, 0.125),
            );
            put(
                &a.cyl,
                &a.brass_burnished,
                rx + 0.08,
                0.024,
                sz * 0.18,
                Quat::IDENTITY,
                Vec3::new(0.036, 0.092, 0.036),
            );
            put(
                &a.cyl,
                &a.brass_burnished,
                rx + 0.08,
                0.114,
                sz * 0.18,
                Quat::IDENTITY,
                Vec3::new(0.095, 0.026, 0.095),
            );
            put(
                &a.sphere,
                &a.lamp_wick,
                rx + 0.08,
                0.138,
                sz * 0.18,
                Quat::IDENTITY,
                Vec3::new(0.028, 0.038, 0.028),
            );
        }
        StallWareTheme::CraftsPorcelain => {
            // Left bay: Song celadon double-gourd vase on carved dark-timber plinth
            put(
                &a.cyl,
                &a.dark_lacquer,
                lx,
                0.0,
                -sz * 0.08,
                Quat::IDENTITY,
                Vec3::new(0.15, 0.032, 0.15),
            );
            put(
                &a.sphere,
                &a.celadon_glaze,
                lx,
                0.028,
                -sz * 0.08,
                Quat::IDENTITY,
                Vec3::new(0.145, 0.145, 0.145),
            );
            put(
                &a.sphere,
                &a.celadon_glaze,
                lx,
                0.148,
                -sz * 0.08,
                Quat::IDENTITY,
                Vec3::new(0.105, 0.11, 0.105),
            );
            put(
                &a.cyl,
                &a.celadon_glaze,
                lx,
                0.245,
                -sz * 0.08,
                Quat::IDENTITY,
                Vec3::new(0.044, 0.075, 0.044),
            );
            // Center bay: nested celadon porcelain bowls + cobalt ceramic ewer
            for (bi, &dia) in [0.16f32, 0.145, 0.13].iter().enumerate() {
                put(
                    &a.cyl,
                    &a.celadon_glaze,
                    mx - 0.07,
                    bi as f32 * 0.048,
                    sz * 0.10,
                    Quat::IDENTITY,
                    Vec3::new(dia, 0.056, dia),
                );
            }
            put(
                &a.cyl,
                &a.cobalt_porcelain,
                mx + 0.10,
                0.0,
                -sz * 0.12,
                Quat::IDENTITY,
                Vec3::new(0.12, 0.18, 0.12),
            );
            put(
                &a.cyl,
                &a.cobalt_porcelain,
                mx + 0.10,
                0.175,
                -sz * 0.12,
                Quat::IDENTITY,
                Vec3::new(0.055, 0.068, 0.055),
            );
            // Right bay: woven bamboo conical `douli` hat (`斗笠`) atop lacquered trinket box
            put(
                &a.cube,
                &a.vermilion_lacquer,
                rx,
                0.0,
                0.0,
                Quat::from_rotation_y(0.12),
                Vec3::new(0.20, 0.085, 0.18),
            );
            put(
                &a.cone,
                &a.bamboo_weave,
                rx,
                0.082,
                0.0,
                Quat::IDENTITY,
                Vec3::new(0.32, 0.13, 0.32),
            );
            put(
                &a.ring,
                &a.dark_lacquer,
                rx,
                0.082,
                0.0,
                Quat::IDENTITY,
                Vec3::new(0.325, 0.016, 0.325),
            );
        }
        StallWareTheme::CraftsCalligraphy => {
            // Left bay: trio of rolled calligraphy scrolls (`卷轴`) with dark-timber roller knobs
            let scroll_rot =
                Quat::from_euler(EulerRot::XYZ, 0.0, 0.12, std::f32::consts::FRAC_PI_2);
            for &(oy, oz) in &[(0.0f32, -sz * 0.24), (0.0, sz * 0.06), (0.052, -sz * 0.09)] {
                put(
                    &a.cyl,
                    &a.paper_cream,
                    lx,
                    oy,
                    oz,
                    scroll_rot,
                    Vec3::new(0.054, 0.28, 0.054),
                );
                put(
                    &a.cyl,
                    &a.dark_lacquer,
                    lx,
                    oy,
                    oz,
                    scroll_rot,
                    Vec3::new(0.024, 0.33, 0.024),
                );
            }
            // Center bay: carved Duan slate inkstone (`砚台`), pine-soot inkstick, Xuan paper & brass paperweight
            put(
                &a.cube,
                &a.inkstone_slate,
                mx - 0.06,
                0.0,
                -sz * 0.16,
                Quat::from_rotation_y(-0.08),
                Vec3::new(0.16, 0.028, 0.22),
            );
            put(
                &a.cube,
                &a.cast_iron,
                mx - 0.04,
                0.028,
                -sz * 0.04,
                Quat::from_rotation_y(0.32),
                Vec3::new(0.026, 0.018, 0.105),
            );
            put(
                &a.cube,
                &a.paper_cream,
                mx + 0.10,
                0.0,
                sz * 0.14,
                Quat::from_rotation_y(0.04),
                Vec3::new(0.18, 0.032, 0.24),
            );
            put(
                &a.cube,
                &a.brass_burnished,
                mx + 0.10,
                0.032,
                sz * 0.14,
                Quat::from_rotation_y(0.04),
                Vec3::new(0.14, 0.016, 0.024),
            );
            // Right bay: upright carved bamboo brush pot (`笔筒`) holding 3 brushes
            put(
                &a.cyl,
                &a.bamboo_weave,
                rx,
                0.0,
                -sz * 0.06,
                Quat::IDENTITY,
                Vec3::new(0.125, 0.17, 0.125),
            );
            for &(ox, oz, tilt) in &[
                (-0.022f32, -0.012f32, 0.16f32),
                (0.024, 0.010, -0.14),
                (0.0, -0.020, 0.06),
            ] {
                put(
                    &a.cyl,
                    &a.cedar_wood,
                    rx + ox,
                    0.06,
                    -sz * 0.06 + oz,
                    Quat::from_rotation_z(tilt),
                    Vec3::new(0.014, 0.23, 0.014),
                );
            }
        }
        StallWareTheme::CraftsIronware => {
            // Left bay: forged steel cleaver (`菜刀`) & short blade on timber rack + oilstone whetstone
            put(
                &a.cube,
                &a.cedar_wood,
                lx,
                0.0,
                -sz * 0.12,
                Quat::IDENTITY,
                Vec3::new(0.28, 0.045, 0.12),
            );
            put(
                &a.cube,
                &a.forged_steel,
                lx - 0.04,
                0.045,
                -sz * 0.12,
                Quat::from_rotation_y(0.06),
                Vec3::new(0.17, 0.014, 0.088),
            );
            put(
                &a.cyl,
                &a.dark_lacquer,
                lx + 0.095,
                0.045,
                -sz * 0.12,
                Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                Vec3::new(0.028, 0.11, 0.028),
            );
            put(
                &a.cube,
                &a.inkstone_slate,
                lx,
                0.0,
                sz * 0.34,
                Quat::from_rotation_y(-0.08),
                Vec3::new(0.20, 0.042, 0.072),
            );
            // Center bay: hand-forged cast-iron hearth pot & brass door-knocker rings on linen cloth
            put(
                &a.cube,
                &a.burlap_sachet,
                mx,
                0.0,
                0.0,
                Quat::IDENTITY,
                Vec3::new(0.28, 0.010, 0.26),
            );
            put(
                &a.cyl,
                &a.cast_iron,
                mx - 0.04,
                0.010,
                -sz * 0.08,
                Quat::IDENTITY,
                Vec3::new(0.175, 0.11, 0.175),
            );
            put(
                &a.ring,
                &a.brass_burnished,
                mx + 0.075,
                0.010,
                sz * 0.18,
                Quat::IDENTITY,
                Vec3::new(0.095, 0.020, 0.095),
            );
            put(
                &a.ring,
                &a.cast_iron,
                mx + 0.065,
                0.030,
                sz * 0.16,
                Quat::IDENTITY,
                Vec3::new(0.090, 0.020, 0.090),
            );
            // Right bay: forged steel travel blade & stacked ironware vessels + woven bamboo hat
            put(
                &a.cyl,
                &a.cast_iron,
                rx - 0.04,
                0.0,
                -sz * 0.10,
                Quat::IDENTITY,
                Vec3::new(0.13, 0.16, 0.13),
            );
            put(
                &a.ring,
                &a.brass_burnished,
                rx - 0.04,
                0.145,
                -sz * 0.10,
                Quat::IDENTITY,
                Vec3::new(0.138, 0.020, 0.138),
            );
            put(
                &a.cube,
                &a.forged_steel,
                rx + 0.06,
                0.0,
                sz * 0.22,
                Quat::from_rotation_y(-0.24),
                Vec3::new(0.22, 0.014, 0.042),
            );
            put(
                &a.cube,
                &a.brass_burnished,
                rx - 0.03,
                0.0,
                sz * 0.20,
                Quat::from_rotation_y(-0.24),
                Vec3::new(0.024, 0.028, 0.062),
            );
        }
    }

    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outer_wayposts_mark_the_landing_below_the_ankle() {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 64, 16, &jianghu_core::ContentRegistry::default());
        for region in WorldRegionId::ALL {
            let post = sim
                .scene
                .wayposts
                .iter()
                .find(|p| p.region == region)
                .unwrap();
            let rim = arrival_rim(&sim.scene, post);
            if !region.is_continent_macro() {
                assert!(rim.is_none());
                continue;
            }
            let pose = rim.unwrap();
            assert_eq!(pose.translation.xz(), Vec2::new(m(post.x_mm), m(post.z_mm)));
            sim.travel_to_region(region);
            assert_eq!(sim.active_region, region);
            let top = pose.transform_point(Vec3::Z * (0.5 * RIM_DEPTH)).y;
            let height = top - crate::actors::resolve_player_render_base_y_m(&sim);
            assert!((0.005..=0.047).contains(&height), "{region:?}: {height} m");
        }
    }

    #[test]
    fn wave2_soaring_egrets_enforce_roof_clearance_and_articulate_two_stage_wings() {
        let mut world = World::new();
        let content = jianghu_core::ContentRegistry::load_or_empty(std::path::Path::new(".."));
        let sim = jianghu_sim::SimWorld::new(42, 64, 16, &content);
        world.insert_resource(crate::SimRes(sim));
        world.insert_resource(CameraMode::IsometricOrtho);
        world.insert_resource(WaterHandles(Vec::new()));
        world.insert_resource(Assets::<SongWaterMaterial>::default());

        let bird = world
            .spawn((
                SoaringEgret {
                    center: Vec2::new(-4.0, 20.5),
                    rx: 16.5,
                    rz: 9.5,
                    height: 8.2, // intentionally low input must be clamped above Qinghe roofs!
                    speed: 0.24,
                    phase: 0.4,
                },
                Transform::IDENTITY,
            ))
            .id();
        let inner_r = world
            .spawn((
                EgretWing {
                    side: 1.0,
                    phase: 0.4,
                    is_outer: false,
                },
                Transform::IDENTITY,
            ))
            .id();
        let outer_r = world
            .spawn((
                EgretWing {
                    side: 1.0,
                    phase: 0.4,
                    is_outer: true,
                },
                Transform::IDENTITY,
            ))
            .id();

        let mut schedule = Schedule::default();
        schedule.add_systems(sync_settlement_state);

        // Advance simulation ticks across a full wingbeat burst + glide window
        let mut saw_distinct_inner_outer = false;
        for step in 0..180 {
            world.resource_mut::<crate::SimRes>().0.tick = step * 3;
            schedule.run(&mut world);
            let bird_tf = world.entity(bird).get::<Transform>().unwrap();
            assert!(
                bird_tf.translation.y >= world_street_props::EGRET_MIN_ROOF_CLEARANCE_M,
                "Egret dropped below roof clearance: y={:.2} < {:.2}",
                bird_tf.translation.y,
                world_street_props::EGRET_MIN_ROOF_CLEARANCE_M
            );
            let in_rot = world.entity(inner_r).get::<Transform>().unwrap().rotation;
            let out_rot = world.entity(outer_r).get::<Transform>().unwrap().rotation;
            if in_rot.angle_between(out_rot) > 0.05 {
                saw_distinct_inner_outer = true;
            }
        }
        assert!(
            saw_distinct_inner_outer,
            "Outer wrist wing must flex independently with phase lag relative to inner wing"
        );
    }

    #[test]
    fn v6c_emei_and_huashan_cloud_puffs_are_gossamer_and_flattened() {
        const {
            assert!(EMEI_CLOUD_PUFF_Y_LIFT_M >= 4.0);
            assert!(EMEI_CLOUD_PUFF_Y_FLATTEN <= 0.55);
        }
        for alpha in EMEI_CLOUD_PUFF_ALPHAS {
            assert!(
                (0.22..=0.28).contains(&alpha),
                "cloud puff alpha must be gossamer 0.22..=0.28 (got {alpha})"
            );
        }
    }

    #[test]
    fn w7_civic_fixture_props_48_to_55_spawn_grounded_multipart_pbr_assemblies() {
        // Verify normalized `build_unit_height_ring_mesh()` has exact 1.0 m Y-height & tangents
        let ring = build_unit_height_ring_mesh();
        let ring_pos = ring
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .expect("ring positions");
        let (mut ry_min, mut ry_max) = (f32::INFINITY, f32::NEG_INFINITY);
        for p in ring_pos {
            ry_min = ry_min.min(p[1]);
            ry_max = ry_max.max(p[1]);
        }
        assert!(
            ((ry_max - ry_min) - 1.0).abs() < 0.05,
            "normalized ring Y-height must be ~1.0m (got {:.3}m)",
            ry_max - ry_min
        );
        assert!(ring.attribute(Mesh::ATTRIBUTE_TANGENT).is_some());

        let civic_kinds = [
            PropKind::TimberLatrineStall,
            PropKind::BathSteamTub,
            PropKind::WashBasinStand,
            PropKind::WatermillStone,
            PropKind::GranarySackStack,
            PropKind::ClothBoltRack,
            PropKind::TheaterBenchRow,
            PropKind::NightsoilWaterYoke,
        ];
        let mut world = World::new();
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        let assets = world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
            let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
            CivicFixtureAssets::headless_default(&mut meshes, &mut materials)
        });

        for kind in civic_kinds {
            assert!(
                is_civic_fixture_prop(kind),
                "{kind:?} must be recognized as a Wave-7 civic fixture"
            );
            let mut spawned_parts = 0usize;
            let root = {
                let mut q = bevy::ecs::world::CommandQueue::default();
                let id = {
                    let mut commands = Commands::new(&mut q, &world);
                    commands
                        .spawn((Transform::IDENTITY, Visibility::Visible))
                        .with_children(|p| {
                            spawned_parts = spawn_civic_fixture_prop(p, kind, &assets);
                        })
                        .id()
                };
                q.apply(&mut world);
                id
            };
            assert!(
                spawned_parts >= 8,
                "{kind:?} must build a sculpted multi-part assembly (>= 8 parts, got {spawned_parts})"
            );
            let children: Vec<Entity> = world
                .get::<Children>(root)
                .expect("civic fixture children")
                .iter()
                .collect();
            assert_eq!(children.len(), spawned_parts);

            let mut min_bottom = f32::INFINITY;
            let mut max_top = f32::NEG_INFINITY;
            for child in children {
                let tf = world.get::<Transform>(child).expect("child mesh transform");
                assert!(
                    tf.translation.is_finite() && tf.scale.is_finite() && tf.rotation.is_finite(),
                    "{kind:?} child transform must be finite"
                );
                let half_y = ((tf.rotation * Vec3::X).y.abs() * tf.scale.x.abs()
                    + (tf.rotation * Vec3::Y).y.abs() * tf.scale.y.abs()
                    + (tf.rotation * Vec3::Z).y.abs() * tf.scale.z.abs())
                    * 0.5;
                let bottom = tf.translation.y - half_y;
                let top = tf.translation.y + half_y;
                min_bottom = min_bottom.min(bottom);
                max_top = max_top.max(top);
                if kind == PropKind::TheaterBenchRow && tf.translation.y > 0.65 {
                    assert!(
                        tf.translation.z > 0.10,
                        "TheaterBenchRow backrest must sit on +Z rear so audience faces -Z stage (z={:.3})",
                        tf.translation.z
                    );
                }
            }
            assert!(
                (-0.05..=0.16).contains(&min_bottom),
                "{kind:?} must sit grounded flush on floor y=0 (min_bottom={min_bottom:.3})"
            );
            assert!(
                max_top >= 0.70,
                "{kind:?} must have authentic human-scale height (max_top={max_top:.3})"
            );
            world.despawn(root);
        }
    }

    #[test]
    fn w7b_door_leaf_clamps_knob_spear_and_opens_within_240cm_in_horizon_chase() {
        // 1. Even if a malformed prop passes 1.6 m depth, door leaf & brass knob Z stay thin.
        assert!((clamped_door_leaf_depth_m(1.60) - MAX_DOOR_LEAF_DEPTH_M).abs() < 1e-5);
        assert!(clamped_door_knob_depth_m(1.60) <= 0.29 + 1e-5);
        assert!((clamped_door_leaf_depth_m(0.18) - 0.18).abs() < 1e-5);
        assert!((clamped_door_knob_depth_m(0.18) - 0.23).abs() < 1e-5);

        // 2. Inside the building on the same floor: door opens/hides regardless of distance or camera mode.
        assert!(should_hide_door_leaf(
            Some(9),
            0,
            41_600,
            40_800,
            Some(9),
            0,
            41_600,
            34_000,
        ));
        // 3. Approaching from outside within 2.4 m on the same floor: door auto-opens cleanly.
        assert!(should_hide_door_leaf(
            Some(9),
            0,
            41_600,
            40_800,
            None,
            0,
            41_600,
            42_900,
        ));
        // 4. Outside and >= 2.4 m away: exterior door stays closed/visible from street view.
        assert!(!should_hide_door_leaf(
            Some(9),
            0,
            41_600,
            40_800,
            None,
            0,
            41_600,
            44_000,
        ));
        // 5. Different floor (e.g. player upstairs on 2F directly above 1F doorway): 1F door untouched.
        assert!(!should_hide_door_leaf(
            Some(9),
            0,
            41_600,
            40_800,
            Some(9),
            1,
            41_600,
            40_800,
        ));
    }

    #[test]
    fn w8_ody_v1_v4_v12_fog_density_lantern_guard_and_delicate_rain_streaks() {
        // ODY-V4: `16^3 R8Unorm` radial 3D fog texture fades strictly to 0 on every AABB boundary
        // while staying richly populated in the core.
        let img = build_radial_fog_density_texture();
        assert_eq!(img.texture_descriptor.dimension, TextureDimension::D3);
        assert_eq!(img.texture_descriptor.format, TextureFormat::R8Unorm);
        assert_eq!(img.texture_descriptor.size.width, 16);
        assert_eq!(img.texture_descriptor.size.height, 16);
        assert_eq!(img.texture_descriptor.size.depth_or_array_layers, 16);
        let bytes = img.data.as_ref().expect("3D fog density bytes");
        assert_eq!(bytes.len(), 16 * 16 * 16);
        // Core voxel (8, 8, 8) is bright; every corner & face-edge voxel is 0 (zero hard glass box!).
        let center_idx = 8 * 256 + 8 * 16 + 8;
        assert!(
            bytes[center_idx] >= 200,
            "fog core must be bright, got {}",
            bytes[center_idx]
        );
        for z in 0..16usize {
            for y in 0..16usize {
                for x in 0..16usize {
                    if x == 0 || x == 15 || y == 0 || y == 15 || z == 0 || z == 15 {
                        assert_eq!(
                            bytes[z * 256 + y * 16 + x],
                            0,
                            "outer AABB boundary voxel ({x},{y},{z}) must be 0 to prevent hard fog cube edges"
                        );
                    }
                }
            }
        }

        // ODY-V1: Every Qinghe cutaway building floor with a sculpted `HangingLantern` is detected
        // so `ArchVizCeiling` skips fallback ceiling spheres.
        let mut rng = jianghu_core::RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let cutaway_with_lanterns = scene
            .buildings
            .iter()
            .filter(|b| {
                !b.is_background_shell && floor_has_sculpted_hanging_lantern(&scene, b.id, 0)
            })
            .count();
        assert!(
            cutaway_with_lanterns >= 10,
            "expected >= 10 Qinghe cutaway buildings to have sculpted floor-0 HangingLanterns, got {cutaway_with_lanterns}"
        );

        // ODY-V12: Delicate rain streaks and < 2.4 m camera near-cull guard.
        const {
            assert!(RAIN_STREAK_SCALE.x <= 0.006 && RAIN_STREAK_SCALE.z <= 0.006);
            assert!(RAIN_STREAK_SCALE.y >= 0.50 && RAIN_STREAK_SCALE.y <= 0.70);
            assert!(RAIN_STREAK_ALPHA <= 0.28);
        }
        assert!(rain_particle_culled_near_camera(
            Vec3::new(1.0, 2.0, 1.0),
            Vec3::new(0.0, 2.0, 0.0),
        ));
        assert!(!rain_particle_culled_near_camera(
            Vec3::new(3.0, 2.0, 0.0),
            Vec3::new(0.0, 2.0, 0.0),
        ));
    }

    #[test]
    fn w9_stall_tables_and_serving_counters_display_diverse_grounded_song_wares() {
        let mut world = World::new();
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        let assets = world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
            let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
            StallWareAssets::headless_default(&mut meshes, &mut materials)
        });

        // 1. Verify ALL 8 `StallWareTheme` archetypes spawn grounded, tabletop-bounded Song PBR
        //    wares across both `StallTable` (2.35×1.05, y=0.925) and narrow/wide `ServingCounter`s.
        let surface_cases = [
            ("StallTable", 0.925f32, 2.35f32, 1.05f32),
            ("NarrowServingCounter", 1.12, 1.40, 0.80),
            ("WideServingCounter", 1.12, 3.20, 0.96),
        ];
        for (ti, &theme) in ALL_STALL_WARE_THEMES.iter().enumerate() {
            for &(surf_name, table_y, top_w, top_d) in &surface_cases {
                let mut spawned = 0usize;
                let root = {
                    let mut q = bevy::ecs::world::CommandQueue::default();
                    let id = {
                        let mut commands = Commands::new(&mut q, &world);
                        commands
                            .spawn((Transform::IDENTITY, Visibility::Visible))
                            .with_children(|p| {
                                spawned = spawn_stall_tabletop_wares(
                                    p, theme, &assets, table_y, top_w, top_d, ti as u32,
                                );
                            })
                            .id()
                    };
                    q.apply(&mut world);
                    id
                };
                assert!(
                    spawned >= 10,
                    "{theme:?} on {surf_name} must spawn >= 10 sculpted ware parts (got {spawned})"
                );
                let kids: Vec<Entity> = world
                    .get::<Children>(root)
                    .expect("ware children")
                    .iter()
                    .collect();
                assert_eq!(kids.len(), spawned);

                let mut min_bottom = f32::INFINITY;
                let mut max_top = f32::NEG_INFINITY;
                for child in kids {
                    let tf = world.get::<Transform>(child).expect("ware transform");
                    assert!(
                        tf.translation.is_finite()
                            && tf.rotation.is_finite()
                            && tf.scale.is_finite(),
                        "{theme:?} on {surf_name} produced non-finite transform"
                    );
                    let hx = ((tf.rotation * Vec3::X).x.abs() * tf.scale.x
                        + (tf.rotation * Vec3::Y).x.abs() * tf.scale.y
                        + (tf.rotation * Vec3::Z).x.abs() * tf.scale.z)
                        * 0.5;
                    let hy = ((tf.rotation * Vec3::X).y.abs() * tf.scale.x
                        + (tf.rotation * Vec3::Y).y.abs() * tf.scale.y
                        + (tf.rotation * Vec3::Z).y.abs() * tf.scale.z)
                        * 0.5;
                    let hz = ((tf.rotation * Vec3::X).z.abs() * tf.scale.x
                        + (tf.rotation * Vec3::Y).z.abs() * tf.scale.y
                        + (tf.rotation * Vec3::Z).z.abs() * tf.scale.z)
                        * 0.5;
                    let bottom = tf.translation.y - hy;
                    let top = tf.translation.y + hy;
                    assert!(
                        bottom >= table_y - 0.015,
                        "{theme:?} on {surf_name} sank below tabletop ({bottom:.4} < {table_y:.4})"
                    );
                    assert!(
                        tf.translation.x.abs() + hx <= top_w * 0.5 + 0.02,
                        "{theme:?} on {surf_name} overhung X edge ({:.3} + {:.3} > {:.3})",
                        tf.translation.x.abs(),
                        hx,
                        top_w * 0.5
                    );
                    assert!(
                        tf.translation.z.abs() + hz <= top_d * 0.5 + 0.02,
                        "{theme:?} on {surf_name} overhung Z edge ({:.3} + {:.3} > {:.3})",
                        tf.translation.z.abs(),
                        hz,
                        top_d * 0.5
                    );
                    min_bottom = min_bottom.min(bottom);
                    max_top = max_top.max(top);
                }
                assert!(
                    (min_bottom - table_y).abs() <= 0.015,
                    "{theme:?} on {surf_name} must rest flush on tabletop y={table_y:.3} (min_bottom={min_bottom:.4})"
                );
                let ware_h = max_top - table_y;
                assert!(
                    (0.14..=0.55).contains(&ware_h),
                    "{theme:?} on {surf_name} tabletop silhouette height must be 0.14..=0.55 m (got {ware_h:.3})"
                );
                world.despawn(root);
            }
        }

        // 2. Verify live `SettlementScene::build_qinghe` classifies every real `StallTable` and
        //    `ServingCounter` into authentic diverse venue themes and keeps all wares in-bounds!
        assert_eq!(
            classify_label_to_stall_ware_theme("锦绣织染布庄"),
            Some(StallWareTheme::SilkTextile)
        );
        assert_eq!(
            classify_label_to_stall_ware_theme("回春堂药坊"),
            Some(StallWareTheme::Apothecary)
        );
        assert_eq!(
            classify_label_to_stall_ware_theme("清河酒楼"),
            Some(StallWareTheme::TavernTeaFood)
        );
        assert_eq!(
            classify_label_to_stall_ware_theme("清河水磨粮仓"),
            Some(StallWareTheme::GranaryWatermill)
        );
        assert_eq!(
            classify_label_to_stall_ware_theme("清泉混堂 · 公共浴堂"),
            Some(StallWareTheme::BathhouseSanitationTemple)
        );
        assert_eq!(
            classify_label_to_stall_ware_theme("少林古刹"),
            Some(StallWareTheme::BathhouseSanitationTemple)
        );
        assert_eq!(
            classify_label_to_stall_ware_theme("官窑青瓷坊"),
            Some(StallWareTheme::CraftsPorcelain)
        );
        assert_eq!(
            classify_label_to_stall_ware_theme("书画摊"),
            Some(StallWareTheme::CraftsCalligraphy)
        );
        assert_eq!(
            classify_label_to_stall_ware_theme("铁器摊"),
            Some(StallWareTheme::CraftsIronware)
        );

        let mut rng = jianghu_core::RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let mut seen_themes = std::collections::BTreeSet::new();
        let mut tables_checked = 0usize;
        for (idx, prop) in scene.props.iter().enumerate() {
            if !matches!(prop.kind, PropKind::StallTable | PropKind::ServingCounter) {
                continue;
            }
            tables_checked += 1;
            let theme = classify_stall_ware_theme(&scene, prop.building_id, prop.x_mm, prop.z_mm);
            seen_themes.insert(theme as u8);
            let (table_y, top_w, top_d) = match prop.kind {
                PropKind::StallTable => (0.925f32, 2.35f32, 1.05f32),
                _ => (1.12f32, m(prop.width_mm) + 0.14, m(prop.depth_mm) + 0.16),
            };
            let mut count = 0usize;
            let root = {
                let mut q = bevy::ecs::world::CommandQueue::default();
                let id = {
                    let mut commands = Commands::new(&mut q, &world);
                    commands
                        .spawn((Transform::IDENTITY, Visibility::Visible))
                        .with_children(|p| {
                            count = spawn_stall_tabletop_wares(
                                p, theme, &assets, table_y, top_w, top_d, idx as u32,
                            );
                        })
                        .id()
                };
                q.apply(&mut world);
                id
            };
            assert!(count >= 10);
            for child in world.get::<Children>(root).unwrap().iter() {
                let tf = world.get::<Transform>(child).unwrap();
                let hx = ((tf.rotation * Vec3::X).x.abs() * tf.scale.x
                    + (tf.rotation * Vec3::Y).x.abs() * tf.scale.y
                    + (tf.rotation * Vec3::Z).x.abs() * tf.scale.z)
                    * 0.5;
                let hz = ((tf.rotation * Vec3::X).z.abs() * tf.scale.x
                    + (tf.rotation * Vec3::Y).z.abs() * tf.scale.y
                    + (tf.rotation * Vec3::Z).z.abs() * tf.scale.z)
                    * 0.5;
                assert!(
                    tf.translation.x.abs() + hx <= top_w * 0.5 + 0.02,
                    "real {:?} #{idx} ({theme:?}) overhung X edge",
                    prop.kind
                );
                assert!(
                    tf.translation.z.abs() + hz <= top_d * 0.5 + 0.02,
                    "real {:?} #{idx} ({theme:?}) overhung Z edge",
                    prop.kind
                );
            }
            world.despawn(root);
        }
        assert!(
            tables_checked >= 18,
            "expected >= 18 real StallTable/ServingCounter props in build_qinghe, got {tables_checked}"
        );
        assert!(
            seen_themes.len() >= 6,
            "expected >= 6 distinct tabletop ware themes across Qinghe/Bianjing/wharf venues, got {}",
            seen_themes.len()
        );
    }

    #[test]
    fn w11_cutaway_horizon_chase_and_macro_interior_hide_occluding_walls() {
        // 1. Qinghe Horizon Chase (`ArchVizPerspective`) camera-to-hero sightline cutaway:
        //    South wall between camera (z=6.2) and hero (z=2.0) MUST hide; North back wall (z=-2.5)
        //    strictly beyond the hero MUST stay visible!
        let cam = Vec3::new(0.0, 2.1, 6.2);
        let hero = Vec3::new(0.0, 1.15, 2.0);
        let south_front = CutawayGroup::front_wall(7, 0)
            .with_box(Vec3::new(0.0, 1.6, 4.2), Vec3::new(4.5, 1.6, 0.20));
        let mid_partition = CutawayGroup::interior_wall(7, 0)
            .with_box(Vec3::new(0.0, 1.6, 3.6), Vec3::new(2.0, 1.6, 0.16));
        let north_back = CutawayGroup::interior_wall(7, 0)
            .with_box(Vec3::new(0.0, 1.6, -2.5), Vec3::new(4.5, 1.6, 0.20));

        assert!(
            south_front.is_hidden_archviz(Some(7), 0, Some(cam), hero),
            "front wall blocking camera-to-hero sightline must hide in Horizon Chase"
        );
        assert!(
            mid_partition.is_hidden_archviz(Some(7), 0, Some(cam), hero),
            "interior partition blocking camera-to-hero sightline must hide in Horizon Chase"
        );
        assert!(
            !north_back.is_hidden_archviz(Some(7), 0, Some(cam), hero),
            "far North architectural backdrop wall beyond hero must remain visible"
        );
        // Outside building (`active_building = None`): all walls remain visible!
        assert!(!south_front.is_hidden_archviz(None, 0, Some(cam), hero));
        // IsometricOrtho rule preserves `InteriorWall` visible while hiding `FrontWall`!
        assert!(south_front.is_hidden(Some(7), 0));
        assert!(!mid_partition.is_hidden(Some(7), 0));

        // 2. Outer M102 `sync_macro_interior_cutaway` live ECS schedule check (0 B0001 conflicts):
        let mut world = World::new();
        let reg = jianghu_core::ContentRegistry::default();
        let mut sim = jianghu_sim::SimWorld::new(42, 0, 0, &reg);
        sim.active_region = WorldRegionId::WuchangYellowCrane;
        sim.player.x_mm = 0;
        sim.player.elevation_mm = 0;
        sim.player.z_mm = 2_000;
        sim.player.active_building = Some(7);
        world.insert_resource(crate::SimRes(sim));
        world.insert_resource(CameraMode::ArchVizPerspective);
        world.init_resource::<crate::framing::PlayView>();
        let local_front = world.spawn((south_front, Visibility::Visible)).id();
        let local_back = world.spawn((north_back, Visibility::Visible)).id();
        // An earlier preview camera and the stale global pose look the other way.
        world.spawn((Camera3d::default(), Transform::from_xyz(0., 2., -6.)));
        let camera = world
            .spawn((
                Camera3d::default(),
                IsDefaultUiCamera,
                Transform::from_translation(cam),
                GlobalTransform::from_xyz(0., 2., -6.),
            ))
            .id();
        let occluding_wall = world
            .spawn((
                crate::macro_streaming::macro_interior_render::MacroCutawayWallVis {
                    region: WorldRegionId::WuchangYellowCrane,
                    room_id: 0,
                    center: Vec3::new(0.0, 1.6, 4.2),
                    half_extents: Vec3::new(4.0, 1.6, 0.20),
                },
                Visibility::Visible,
            ))
            .id();
        let far_wall = world
            .spawn((
                crate::macro_streaming::macro_interior_render::MacroCutawayWallVis {
                    region: WorldRegionId::WuchangYellowCrane,
                    room_id: 0,
                    center: Vec3::new(0.0, 1.6, -2.8),
                    half_extents: Vec3::new(4.0, 1.6, 0.20),
                },
                Visibility::Visible,
            ))
            .id();
        let mut sched = Schedule::default();
        sched.add_systems(
            (
                crate::framing::resolve_view,
                sync_settlement_cutaway,
                crate::macro_streaming::macro_interior_render::sync_macro_interior_cutaway,
            )
                .chain(),
        );
        sched.run(&mut world);

        assert_eq!(
            *world.get::<Visibility>(occluding_wall).unwrap(),
            Visibility::Hidden,
            "sync_macro_interior_cutaway must hide occluding M102 hall wall in Horizon Chase"
        );
        assert_eq!(
            *world.get::<Visibility>(far_wall).unwrap(),
            Visibility::Inherited,
            "sync_macro_interior_cutaway must preserve far architectural M102 hall backdrop wall via Visibility::Inherited"
        );
        assert_eq!(
            *world.get::<Visibility>(local_front).unwrap(),
            Visibility::Hidden
        );
        assert_eq!(
            *world.get::<Visibility>(local_back).unwrap(),
            Visibility::Visible
        );
        world.get_mut::<Transform>(camera).unwrap().translation.z = -6.;
        sched.run(&mut world);
        assert_eq!(
            *world.get::<Visibility>(occluding_wall).unwrap(),
            Visibility::Inherited
        );
        assert_eq!(
            *world.get::<Visibility>(far_wall).unwrap(),
            Visibility::Hidden
        );
        assert_eq!(
            *world.get::<Visibility>(local_front).unwrap(),
            Visibility::Visible
        );
        assert_eq!(
            *world.get::<Visibility>(local_back).unwrap(),
            Visibility::Hidden
        );
    }

    #[test]
    fn w11_fog_volumes_stay_below_rooflines_and_fireflies_night_only() {
        // 1. All 8 localized `FogVolume`s stay strictly ground/water-hugging (`sy <= 6.5 m`,
        //    `fy <= 2.2 m`) so no fog AABB ever cuts across open sky above rooflines (`V5`).
        let specs = localized_fog_volume_specs();
        assert_eq!(specs.len(), 8);
        for (i, &(_fx, fy, _fz, _sx, sy, _sz, _col, density)) in specs.iter().enumerate() {
            assert!(
                fy <= 2.2 + 1e-4,
                "FogVolume #{i} center y={fy} must stay <= 2.2 m below rooflines"
            );
            assert!(
                sy <= 6.5 + 1e-4,
                "FogVolume #{i} height sy={sy} must stay <= 6.5 m below rooflines"
            );
            assert!(density > 0.0 && density <= 0.015);
        }

        // 2. Verify `16^3` fog density texture zeroes outer shell AND fades smoothly to 0 beyond r=0.76.
        let img = build_radial_fog_density_texture();
        let bytes = img.data.as_ref().expect("3D fog bytes");
        for z in 0..16usize {
            let nz = ((z as f32 + 0.5) / 16.0) * 2.0 - 1.0;
            for y in 0..16usize {
                let ny = ((y as f32 + 0.5) / 16.0) * 2.0 - 1.0;
                for x in 0..16usize {
                    let nx = ((x as f32 + 0.5) / 16.0) * 2.0 - 1.0;
                    let r = (nx * nx + ny * ny + nz * nz).sqrt();
                    let val = bytes[z * 256 + y * 16 + x];
                    if x == 0 || x == 15 || y == 0 || y == 15 || z == 0 || z == 15 || r >= 0.76 {
                        assert_eq!(
                            val, 0,
                            "outer/r>=0.76 voxel ({x},{y},{z}) r={r:.3} must be 0, got {val}"
                        );
                    }
                }
            }
        }

        // 3. Fireflies are strictly disabled in daylight (`< 0.68`) and active only at dusk/night!
        for day_phase in [0.0f32, 0.15, 0.35, 0.50, 0.67] {
            assert!(
                !is_firefly_night_window(day_phase),
                "fireflies must be hidden during daylight phase={day_phase}"
            );
        }
        for night_phase in [0.68f32, 0.78, 0.90, 1.0] {
            assert!(
                is_firefly_night_window(night_phase),
                "fireflies should activate during dusk/night phase={night_phase}"
            );
        }
    }

    #[test]
    fn w12_window_liner_clearance_is_27mm_and_lantern_flicker_gated_to_58m() {
        // Interior liner inward face sits at `wall_half + INTERIOR_WALL_LINER_THICKNESS_M` (`0.028 m`),
        // while lattice window inward face sits at `wall_half + LATTICE_WINDOW_WALL_PROTRUSION_M * 0.5`
        // (`0.055 m`) -> guaranteed `+27 mm` Z-clearance eliminating exact 0.000 mm coplanar Z-fighting!
        let window_half_out = LATTICE_WINDOW_WALL_PROTRUSION_M * 0.5;
        let clearance_mm = (window_half_out - INTERIOR_WALL_LINER_THICKNESS_M) * 1000.0;
        assert!(
            (clearance_mm - 27.0).abs() < 1e-3,
            "window-to-liner Z-clearance must equal +27 mm (got {clearance_mm:.2} mm)"
        );
        assert!(
            (LANTERN_FLICKER_DISTANCE_M - 58.0).abs() < 1e-4,
            "lantern flicker per-frame intensity writes must be distance-gated to 58 m"
        );
    }

    #[test]
    fn w13_suzhou_market_trees_clear_all_stalls_and_subterranean_clear_lifted() {
        // 1. Subterranean crypt clear color calibrated to deep cavern slate `[0.08, 0.10, 0.13]` (`tour_15/16`)!
        assert_eq!(SUBTERRANEAN_CRYPT_CLEAR_RGB, [0.08, 0.10, 0.13]);

        // 2. Suzhou's exact `tour_07.png` crimson Song maple at `(-21.0, 160.0)` collides with
        //    `PropKind::SilkLoom` at `(-21.6, 159.8)`; verify `resolve_scene_tree_placement`
        //    relocates it cleanly off the loom & stalls AND seats it in a granite tree-well!
        let mut rng = jianghu_core::RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        assert!(
            scene_tree_collides_obstacle(&scene, -21.0, 160.0),
            "raw Suzhou maple (-21.0, 160.0) must be detected as colliding with SilkLoom (-21.6, 159.8)"
        );
        // Water channel safety guard: Grand Canal & Qixia Lotus Pond must reject tree relocation!
        assert!(
            scene_tree_collides_obstacle(&scene, 0.0, 15.5),
            "Grand Canal water channel must be blocked from tree relocation"
        );
        assert!(
            scene_tree_collides_obstacle(
                &scene,
                m((scene.pond.min_x + scene.pond.max_x) / 2),
                m((scene.pond.min_z + scene.pond.max_z) / 2),
            ),
            "Qixia Lotus Pond must be blocked from tree relocation"
        );
        let suzhou_maple = scene
            .trees
            .iter()
            .find(|t| t.x_mm == -21_000 && t.z_mm == 160_000 && t.kind == TreeKind::Maple)
            .expect("expected Suzhou (-21, 160) crimson Song maple in SettlementScene");
        let (rx, rz, needs_well) = resolve_scene_tree_placement(&scene, suzhou_maple)
            .expect("Suzhou crimson maple must resolve to a clear nearby placement");
        assert!(
            (rx - (-21.0)).hypot(rz - 160.0) >= 2.0,
            "Suzhou crimson maple must relocate away from SilkLoom (-21.6, 159.8), got ({rx:.2}, {rz:.2})"
        );
        assert!(
            !scene_tree_collides_obstacle(&scene, rx, rz),
            "resolved Suzhou maple ({rx:.2}, {rz:.2}) must clear all stalls, looms & buildings"
        );
        assert!(
            needs_well,
            "resolved Suzhou maple ({rx:.2}, {rz:.2}) on flagstone market plaza must receive a granite tree-well"
        );

        // 3. Verify EVERY resolved non-canal tree across the entire SettlementScene clears ALL stalls & looms!
        let mut resolved_count = 0usize;
        for tree in &scene.trees {
            let Some((tx, tz, _)) = resolve_scene_tree_placement(&scene, tree) else {
                continue;
            };
            resolved_count += 1;
            let is_canal_willow =
                tree.kind == TreeKind::Willow && tx.abs() <= 54.0 && (4.0..=28.0).contains(&tz);
            if !is_canal_willow {
                assert!(
                    !scene_tree_collides_obstacle(&scene, tx, tz),
                    "resolved {:?} at ({tx:.2}, {tz:.2}) still collided with a stall/prop/building!",
                    tree.kind
                );
            }
        }
        assert!(
            resolved_count >= 100,
            "expected healthy resolved tree population (resolved={resolved_count})"
        );
    }

    #[test]
    fn w14_subterranean_chiaroscuro_lighting_and_tavern_relief_bounds() {
        // 1. Subterranean crypt atmosphere calibrated for torchlit chiaroscuro without shadow crush
        assert_eq!(SUBTERRANEAN_CRYPT_CLEAR_RGB, [0.08, 0.10, 0.13]);
        const {
            assert!(SUBTERRANEAN_CRYPT_AMBIENT_BRIGHTNESS >= 420.0);
            assert!(SUBTERRANEAN_CRYPT_AMBIENT_BRIGHTNESS <= 600.0);
            assert!(SUBTERRANEAN_CRYPT_SUN_ILLUMINANCE >= 5_500.0);
            assert!(SUBTERRANEAN_CRYPT_SUN_ILLUMINANCE <= 9_000.0);
            assert!(SUBTERRANEAN_CRYPT_IBL_INTENSITY >= 0.70);
            assert!(SUBTERRANEAN_CRYPT_IBL_INTENSITY <= 1.05);
        }

        // 2. Tavern 1F east partition dressing sits flush against solid partition wall (`x = 0.38`)
        //    and grand-aisle brocade runner clears both the crane rug (`x = -5.6`) & east tables (`x = -2.2`).
        let (rx, rz) = TAVERN_1F_AISLE_RUNNER_XZ;
        const {
            assert!(
                TAVERN_1F_EAST_PARTITION_DRESSING_X_M < 0.38
                    && TAVERN_1F_EAST_PARTITION_DRESSING_X_M > 0.25,
                "tavern 1F partition dressing must sit flush against x=0.38 wall without intruding on hall"
            );
        }
        assert!(
            rx - 0.88 > -4.60 && rx + 0.88 < -2.45,
            "tavern 1F brocade aisle runner x={rx:.2} must sit cleanly in the unobstructed grand aisle"
        );
        assert!(
            (-5.0..=-3.2).contains(&rz),
            "tavern 1F brocade aisle runner z={rz:.2} must center along the 1F hall axis"
        );
    }

    #[test]
    fn w19_daylight_ibl_and_ambient_ceilings_prevent_sky_specular_washout() {
        const {
            assert!(DAYLIGHT_GLOBAL_AMBIENT_BRIGHTNESS == 1_160.0);
            assert!(DAYLIGHT_SKY_IBL_INTENSITY == 1.58);
            assert!(INDOOR_ARCHVIZ_AMBIENT_LIFT >= 180.0 && INDOOR_ARCHVIZ_AMBIENT_LIFT <= 300.0);
            assert!(CLAY_ROOF_TINT_MULTIPLIER == 1.04);
            assert!(CLAY_ROOF_REFLECTANCE == 0.12);
        }
    }
}
