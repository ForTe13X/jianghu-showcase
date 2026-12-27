//! M38 Live Ring 0/1 (`24 m`) Northern Song Continent Chunk Streamer (Pass 2 Photorealistic Edition)
//!
//! Streams deterministic `24 m × 24 m` procedural Song countryside chunks (`9×9` active neighborhood
//! = `216 m × 216 m` around the hero) strictly outside the handcrafted `±248 m` Qinghe Hero Hub:
//! - `7×7` (`4 m` step) terrain mesh with `-2.5 m` outer skirts smoothly welding into Ring 2/3 clipmaps
//! - Imperial Post-Road (`官道`) flagstone paving slabs & stone milestones (`里碑`)
//! - Rural Song farmhouses (`杏花村` grammar), wayside tea-sheds (`路旁茶寮`), stone paifangs,
//!   frontier watchtowers, timber ferry docks, and hidden PCG ancient tomb entrances — ALL topped with
//!   true curved upturned *Yingzao Fashi* flying-eave Song hip roofs (`foliage_arch`)!
//! - All 8 botanical twisting multi-limb alpha-cutout leaf-spray Song tree species (`Willow`, `Pine`,
//!   `Maple`, `Ginkgo`, `Birch`, `HuYangPoplar`, `CliffCypress`, `PeachBlossom`) + crossed prairie
//!   grass understory tufts (ZERO sphere lollipop trees!)
//! - Roadside animated 27-joint + 10-FACS HM08 Northern Song travelers & villagers!

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use jianghu_world::{
    CONTINENT_CHUNK_GRID, CONTINENT_CHUNK_M, CONTINENT_CHUNK_SUBDIV, ChunkRoadSlab, ChunkShrubKind,
    ChunkStructureKind, ChunkStructurePlacement, ChunkTravelerPlacement, ContinentBridgeSpan,
    ContinentChunkSpec, EXPANSION_MACRO_DESCRIPTORS, GEO_RIVER_WATER_Y_M, TreeKind,
    continent_highway_bridges, continent_highway_bridges_for_seed, generate_song_continent_chunk,
    is_chunk_inside_hero_hub, nearest_regional_stamp, sample_continent_ground_height_m,
    sample_imperial_road, sample_song_macro_geology,
};
use rustc_hash::{FxHashMap, FxHashSet};

use crate::{
    SimRes,
    botaniq_flora::{
        BotaniqWindTree, SharedBotaniqWindMats,
        grass_lawn::{
            GRASS_ALPHA_CUTOFF, build_curved_grass_batch_mesh, generate_chunk_verge_grass,
            grass_visibility_range, shrub_visibility_range,
        },
    },
    foliage_arch::{
        TREE_SILHOUETTE_VARIANTS, build_botanical_tree_meshes_variant, build_curved_song_roof_mesh,
        build_song_hip_ridges_mesh, with_tangents,
    },
    textures::{PbrTriple, ProceduralTextures, SongMaterialFactory},
    world_render::OverworldGroundSlab,
};

/// Active Ring 0/1 chunk streaming radius (`4` => `9×9 = 81` chunks = `216 m × 216 m`).
pub const RING01_STREAM_RADIUS: i32 = 4;
/// Ring 0/1 chunk unload radius (`RING01_STREAM_RADIUS + 1 = 5`), creating a 1-chunk (`24 m`)
/// hysteresis margin so oscillating across a chunk border never evicts & immediately reloads chunks (`ADV-05`).
pub const RING01_UNLOAD_RADIUS: i32 = RING01_STREAM_RADIUS + 1;
const MAX_CHUNKS_COMMITTED_PER_FRAME: usize = 6;
const CHUNK_SKIRT_DROP_M: f32 = 2.5;

#[derive(Component)]
#[allow(dead_code)]
pub struct StreamedContinentChunk {
    pub coord: IVec2,
}

#[derive(Resource)]
pub struct ContinentChunkStreamer {
    pub seed: u64,
    pub last_center: Option<IVec2>,
    pub active_chunks: FxHashMap<IVec2, Entity>,
    pub pending_coords: Vec<IVec2>,
    pub total_streamed_in: u64,
    pub total_evicted: u64,
    pub active_stamp_label: String,
    // Shared zero-alloc PBR meshes & materials for fast chunk spawning
    terrain_mat: Handle<StandardMaterial>,
    road_mat: Handle<StandardMaterial>,
    plaster_mat: Handle<StandardMaterial>,
    roof_mat: Handle<StandardMaterial>,
    ridge_mat: Handle<StandardMaterial>,
    timber_mat: Handle<StandardMaterial>,
    stone_mat: Handle<StandardMaterial>,
    banner_mat: Handle<StandardMaterial>,
    tomb_glow_mat: Handle<StandardMaterial>,
    bark_mat: Handle<StandardMaterial>,
    birch_bark_mat: Handle<StandardMaterial>,
    rock_mat: Handle<StandardMaterial>,
    grass_verge_fallback_mat: Handle<StandardMaterial>,
    flower_verge_fallback_mat: Handle<StandardMaterial>,
    tree_foliage_mats: [Handle<StandardMaterial>; 8],
    tree_meshes: [[(Handle<Mesh>, Handle<Mesh>); TREE_SILHOUETTE_VARIANTS]; 8],
    farmhouse_roof_mesh: Handle<Mesh>,
    farmhouse_ridge_mesh: Handle<Mesh>,
    teashed_roof_mesh: Handle<Mesh>,
    teashed_ridge_mesh: Handle<Mesh>,
    watchtower_roof_mesh: Handle<Mesh>,
    watchtower_ridge_mesh: Handle<Mesh>,
    cube_mesh: Handle<Mesh>,
    highway_slab_mesh: Handle<Mesh>,
    cyl_mesh: Handle<Mesh>,
    rock_mesh: Handle<Mesh>,
    glb_tea_table: Handle<WorldAsset>,
    glb_stone_paifang: Handle<WorldAsset>,
    glb_tomb_arch: Handle<WorldAsset>,
    glb_stone_lantern: Handle<WorldAsset>,
    glb_hitching_post: Handle<WorldAsset>,
    // Wave-12 (`M120`) Botaniq seasonal tree & understory shrub GLBs
    glb_m120_song_maple: Handle<WorldAsset>,
    glb_m120_golden_ginkgo: Handle<WorldAsset>,
    glb_m120_peach_blossom: Handle<WorldAsset>,
    glb_m120_camellia_shrub: Handle<WorldAsset>,
    glb_m120_woodland_fern: Handle<WorldAsset>,
    glb_m120_wildflower_sedge: Handle<WorldAsset>,
    glb_m73_peony_shrub: Handle<WorldAsset>,
    glb_m73_lotus_reed: Handle<WorldAsset>,
    /// HM08 Northern Song character GLBs spawned at regional village/tea-shed stamps!
    hm08_traveler_glbs: [Handle<WorldAsset>; 5],
}

fn make_spray_mat(
    materials: &mut Assets<StandardMaterial>,
    triple: &PbrTriple,
    tint: [f32; 3],
    cutoff: f32,
    trans: f32,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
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
}

fn tree_kind_index(kind: TreeKind) -> usize {
    match kind {
        TreeKind::Willow => 0,
        TreeKind::Pine => 1,
        TreeKind::Maple => 2,
        TreeKind::Ginkgo => 3,
        TreeKind::Birch => 4,
        TreeKind::HuYangPoplar => 5,
        TreeKind::CliffCypress => 6,
        TreeKind::PeachBlossom => 7,
    }
}

/// Wave-11 (`V8`): Builds a tangent-bearing unit cuboid (`1 × 1 × 1 m`) whose top/bottom roadway
/// face UVs repeat `(repeat_u × repeat_v)` (default `6.0 × 2.0` across a `24 m × 6 m` highway slab)
/// so imperial post-roads (`官道`) and bridge decks show crisp, properly tiled compacted earth &
/// stonework instead of `24×` stretched unit-cube textures.
#[must_use]
pub fn build_tiled_highway_slab_mesh(repeat_u: f32, repeat_v: f32) -> Mesh {
    let mut mesh: Mesh = Cuboid::new(1.0, 1.0, 1.0).into();
    let normals: Vec<[f32; 3]> = mesh
        .attribute(Mesh::ATTRIBUTE_NORMAL)
        .and_then(bevy::mesh::VertexAttributeValues::as_float3)
        .map(<[[f32; 3]]>::to_vec)
        .unwrap_or_default();
    if let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
    {
        for (uv, nrm) in uvs.iter_mut().zip(normals.iter()) {
            if nrm[1].abs() > 0.5 {
                uv[0] *= repeat_u;
                uv[1] *= repeat_v;
            } else if nrm[2].abs() > 0.5 {
                uv[0] *= repeat_u;
                uv[1] *= 0.35;
            } else {
                uv[0] *= repeat_v;
                uv[1] *= 0.35;
            }
        }
    }
    with_tangents(mesh)
}

pub fn init_continent_chunk_streamer(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    seed: u64,
    start_x_mm: i32,
    start_z_mm: i32,
) {
    let terrain_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(tex.field_loam.diffuse.clone()),
        normal_map_texture: Some(tex.field_loam.normal.clone()),
        occlusion_texture: Some(tex.field_loam.arm.clone()),
        metallic_roughness_texture: Some(tex.field_loam.arm.clone()),
        perceptual_roughness: 0.90,
        metallic: 0.0,
        ..default()
    });
    let song_mats = SongMaterialFactory::from_textures(tex, materials);
    let road_mat = song_mats.compacted_road_earth;
    let plaster_mat =
        tex.plaster_wall
            .to_material(materials, Color::srgb(0.90, 0.87, 0.81), 0.86, 0.0);
    let roof_mat =
        tex.kawara_tile
            .to_material(materials, Color::srgb(0.36, 0.40, 0.46), 0.68, 0.05);
    let ridge_mat =
        tex.fortress_ashlar
            .to_material(materials, Color::srgb(0.46, 0.48, 0.52), 0.78, 0.04);
    let timber_mat = tex
        .aged_wood
        .to_material(materials, Color::srgb(0.46, 0.30, 0.20), 0.78, 0.0);
    let stone_mat =
        tex.fortress_ashlar
            .to_material(materials, Color::srgb(0.62, 0.61, 0.57), 0.85, 0.0);
    let banner_mat =
        tex.linen_fabric
            .to_material(materials, Color::srgb(0.76, 0.22, 0.16), 0.76, 0.0);
    let tomb_glow_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.86, 0.72),
        emissive: LinearRgba::new(0.45, 2.2, 1.8, 1.0),
        perceptual_roughness: 0.25,
        ..default()
    });
    let bark_mat = tex
        .deep_bark
        .to_material(materials, Color::srgb(0.84, 0.78, 0.70), 0.94, 0.0);
    let birch_bark_mat =
        tex.birch_bark_pbr
            .to_material(materials, Color::srgb(0.96, 0.94, 0.90), 0.86, 0.0);
    let rock_mat =
        tex.cliff_strata
            .to_material(materials, Color::srgb(0.54, 0.52, 0.48), 0.88, 0.0);

    let tree_foliage_mats = [
        make_spray_mat(materials, &tex.birch_spray, [0.44, 0.52, 0.36], 0.34, 0.42), // Willow
        make_spray_mat(
            materials,
            &tex.woodland_bough,
            [0.30, 0.40, 0.30],
            0.36,
            0.36,
        ), // Pine
        make_spray_mat(materials, &tex.oak_spray, [0.68, 0.30, 0.20], 0.34, 0.44), // Maple (Report 60 backlit!)
        make_spray_mat(materials, &tex.birch_spray, [0.76, 0.64, 0.30], 0.34, 0.44), // Ginkgo
        make_spray_mat(materials, &tex.birch_spray, [0.58, 0.64, 0.38], 0.36, 0.42), // Birch
        make_spray_mat(materials, &tex.oak_spray, [0.80, 0.58, 0.22], 0.34, 0.42), // HuYangPoplar
        make_spray_mat(
            materials,
            &tex.woodland_bough,
            [0.24, 0.35, 0.28],
            0.36,
            0.36,
        ), // CliffCypress
        make_spray_mat(materials, &tex.birch_spray, [0.82, 0.58, 0.64], 0.34, 0.44), // PeachBlossom
    ];

    let grass_verge_fallback_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(tex.botaniq_grass_blades_albedo.clone()),
        normal_map_texture: Some(tex.botaniq_grass_blades_normal.clone()),
        perceptual_roughness: 0.84,
        reflectance: 0.24,
        diffuse_transmission: 0.42,
        alpha_mode: AlphaMode::Mask(GRASS_ALPHA_CUTOFF),
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let flower_verge_fallback_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(tex.botaniq_wildflower_spray_albedo.clone()),
        normal_map_texture: Some(tex.botaniq_wildflower_spray_normal.clone()),
        perceptual_roughness: 0.78,
        reflectance: 0.24,
        diffuse_transmission: 0.42,
        alpha_mode: AlphaMode::Mask(GRASS_ALPHA_CUTOFF),
        cull_mode: None,
        double_sided: true,
        ..default()
    });

    let all_kinds = [
        TreeKind::Willow,
        TreeKind::Pine,
        TreeKind::Maple,
        TreeKind::Ginkgo,
        TreeKind::Birch,
        TreeKind::HuYangPoplar,
        TreeKind::CliffCypress,
        TreeKind::PeachBlossom,
    ];
    let tree_meshes = all_kinds.map(|k| {
        std::array::from_fn(|v| {
            let (tr, ca) = build_botanical_tree_meshes_variant(k, v as u8);
            (meshes.add(tr), meshes.add(ca))
        })
    });

    // Authentic curved upturned *Yingzao Fashi* Song hip roofs for streamed rural architecture!
    let farmhouse_roof_mesh = meshes.add(build_curved_song_roof_mesh(8.4, 6.2, 1.85, true));
    let farmhouse_ridge_mesh = meshes.add(build_song_hip_ridges_mesh(8.4, 6.2, 1.85, true));
    let teashed_roof_mesh = meshes.add(build_curved_song_roof_mesh(7.8, 6.4, 1.75, true));
    let teashed_ridge_mesh = meshes.add(build_song_hip_ridges_mesh(7.8, 6.4, 1.75, true));
    let watchtower_roof_mesh = meshes.add(build_curved_song_roof_mesh(6.8, 6.8, 2.05, true));
    let watchtower_ridge_mesh = meshes.add(build_song_hip_ridges_mesh(6.8, 6.8, 2.05, true));

    let mut streamer = ContinentChunkStreamer {
        seed,
        last_center: None,
        active_chunks: FxHashMap::default(),
        pending_coords: Vec::new(),
        total_streamed_in: 0,
        total_evicted: 0,
        active_stamp_label: "清河镇 · 汴河核心".to_owned(),
        terrain_mat,
        road_mat,
        plaster_mat,
        roof_mat,
        ridge_mat,
        timber_mat,
        stone_mat,
        banner_mat,
        tomb_glow_mat,
        bark_mat,
        birch_bark_mat,
        rock_mat,
        grass_verge_fallback_mat,
        flower_verge_fallback_mat,
        tree_foliage_mats,
        tree_meshes,
        farmhouse_roof_mesh,
        farmhouse_ridge_mesh,
        teashed_roof_mesh,
        teashed_ridge_mesh,
        watchtower_roof_mesh,
        watchtower_ridge_mesh,
        cube_mesh: meshes.add(with_tangents(Cuboid::new(1.0, 1.0, 1.0).into())),
        highway_slab_mesh: meshes.add(build_tiled_highway_slab_mesh(6.0, 2.0)),
        cyl_mesh: meshes.add(with_tangents(Cylinder::new(0.5, 1.0).into())),
        rock_mesh: meshes.add(with_tangents(Sphere::new(0.5).mesh().ico(2).unwrap())),
        glb_tea_table: tex.glb_tea_table.clone(),
        glb_stone_paifang: tex.glb_stone_paifang.clone(),
        glb_tomb_arch: tex.glb_tomb_portal_arch.clone(),
        glb_stone_lantern: tex.glb_stone_lantern.clone(),
        glb_hitching_post: tex.glb_horse_hitching_post.clone(),
        glb_m120_song_maple: tex.glb_m120_song_maple.clone(),
        glb_m120_golden_ginkgo: tex.glb_m120_golden_ginkgo.clone(),
        glb_m120_peach_blossom: tex.glb_m120_peach_blossom.clone(),
        glb_m120_camellia_shrub: tex.glb_m120_camellia_shrub.clone(),
        glb_m120_woodland_fern: tex.glb_m120_woodland_fern.clone(),
        glb_m120_wildflower_sedge: tex.glb_m120_wildflower_sedge.clone(),
        glb_m73_peony_shrub: tex.glb_m73_botaniq_peony_shrub.clone(),
        glb_m73_lotus_reed: tex.glb_m73_botaniq_lotus_reed_cluster.clone(),
        hm08_traveler_glbs: [
            tex.glb_m38_heroine_linwan.clone(),
            tex.glb_m38_scholar_su.clone(),
            tex.glb_m38_merchant_zhang.clone(),
            tex.glb_m38_constable_zhan.clone(),
            tex.glb_m38_warlord_hu.clone(),
        ],
    };

    let cx = (start_x_mm / 1000).div_euclid(CONTINENT_CHUNK_M);
    let cz = (start_z_mm / 1000).div_euclid(CONTINENT_CHUNK_M);
    refresh_pending_ring01(&mut streamer, IVec2::new(cx, cz), commands);
    commands.insert_resource(streamer);
}

/// Protective Ring-0/1 exclusion margin (`12 m`) around every outer macro-city's leveled pad
/// (`bounds_half_m + 12 m`) so streamed `24 m` countryside chunks never intrude into any of the
/// `18/18` outer macro-cities (`R14–R31`).
pub const MACRO_CHUNK_EXCLUSION_MARGIN_M: i32 = 12;

/// Returns `true` if the `24 m × 24 m` countryside chunk `(cx, cz)` overlaps the protected pad
/// of any of the `18/18` outer Northern Song macro-cities (`R14–R31`).
pub fn is_chunk_inside_macro_region(cx: i32, cz: i32) -> bool {
    let chunk_min_x = cx * CONTINENT_CHUNK_M;
    let chunk_max_x = chunk_min_x + CONTINENT_CHUNK_M;
    let chunk_min_z = cz * CONTINENT_CHUNK_M;
    let chunk_max_z = chunk_min_z + CONTINENT_CHUNK_M;

    EXPANSION_MACRO_DESCRIPTORS.iter().any(|desc| {
        let ax_m = desc.anchor_mm.0 / 1000;
        let az_m = desc.anchor_mm.1 / 1000;
        let hx_m = (desc.bounds_half_mm.0 / 1000) + MACRO_CHUNK_EXCLUSION_MARGIN_M;
        let hz_m = (desc.bounds_half_mm.1 / 1000) + MACRO_CHUNK_EXCLUSION_MARGIN_M;
        chunk_max_x > ax_m - hx_m
            && chunk_min_x < ax_m + hx_m
            && chunk_max_z > az_m - hz_m
            && chunk_min_z < az_m + hz_m
    })
}

/// Detected stone-arch highway river bridge (`官道石拱桥`) spanning a river/water channel inside a `24 m` chunk.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChunkHighwayBridgeSpan {
    pub center_x_m: f32,
    pub center_z_m: f32,
    pub deck_y_m: f32,
    pub yaw_rad: f32,
    pub span_length_m: f32,
    pub deck_width_m: f32,
    pub pier_drop_m: f32,
}

/// Converts a canonical W6-1 `ContinentBridgeSpan` into the chunk renderer's grounded
/// `ChunkHighwayBridgeSpan` (`Glue 3` single source of truth matching physics & collision).
///
/// Derives `deck_y_m` strictly from W6-1's canonical `mid_deck_mm` (never raw un-parted
/// mountain `geo.elevation_m`, preventing floating sky-monoliths in parted sightline corridors!).
#[inline]
fn bridge_span_from_waygraph(br: &ContinentBridgeSpan) -> ChunkHighwayBridgeSpan {
    let center_x_m = br.center_x_mm as f32 * 0.001;
    let center_z_m = br.center_z_mm as f32 * 0.001;
    let mid_deck_mm = (br.abutment_y_mm + br.end_abutment_y_mm) / 2 + br.crown_rise_mm;
    let mid_deck_m = mid_deck_mm as f32 * 0.001;
    let deck_y_m = mid_deck_m.max(GEO_RIVER_WATER_Y_M + 1.15);
    let yaw_rad = (br.dir_z_bps as f32).atan2(br.dir_x_bps as f32);
    let span_length_m = ((br.length_mm + br.ramp_mm * 2) as f32 * 0.001).clamp(16.0, 64.0);
    let deck_width_m = ((br.half_width_mm * 2) as f32 * 0.001).clamp(6.8, 12.0);
    let pier_drop_m = (deck_y_m - (GEO_RIVER_WATER_Y_M - 2.5)).clamp(4.2, 14.5);
    ChunkHighwayBridgeSpan {
        center_x_m,
        center_z_m,
        deck_y_m,
        yaw_rad,
        span_length_m,
        deck_width_m,
        pier_drop_m,
    }
}

/// Detects whether an Imperial Post-Road (`官道`) crosses a river or water channel inside `spec`
/// and computes the grounded stone-arch bridge span (`ChunkHighwayBridgeSpan`), prioritizing
/// W6-1's canonical `continent_highway_bridges()` SSOT so rendered arches align 1:1 with
/// physics/collision bridge spans.
pub fn detect_chunk_highway_bridge(
    seed: u64,
    spec: &ContinentChunkSpec,
) -> Option<ChunkHighwayBridgeSpan> {
    let min_x = spec.origin_x_m;
    let max_x = spec.origin_x_m + CONTINENT_CHUNK_M as f32;
    let min_z = spec.origin_z_m;
    let max_z = spec.origin_z_m + CONTINENT_CHUNK_M as f32;
    let chunk_mid_x = min_x + CONTINENT_CHUNK_M as f32 * 0.5;
    let chunk_mid_z = min_z + CONTINENT_CHUNK_M as f32 * 0.5;

    let owned_bridges;
    let ssot_bridges: &[ContinentBridgeSpan] = if seed == 42 {
        continent_highway_bridges()
    } else {
        owned_bridges = continent_highway_bridges_for_seed(seed);
        &owned_bridges
    };

    let mut nearby_ssot_bridge = false;
    for br in ssot_bridges {
        let bx = br.center_x_mm as f32 * 0.001;
        let bz = br.center_z_mm as f32 * 0.001;
        if bx >= min_x && bx < max_x && bz >= min_z && bz < max_z {
            return Some(bridge_span_from_waygraph(br));
        }
        let half_reach = ((br.length_mm + br.ramp_mm * 2) as f32 * 0.0005).max(16.0) + 12.0;
        if (bx - chunk_mid_x).abs() <= half_reach && (bz - chunk_mid_z).abs() <= half_reach {
            nearby_ssot_bridge = true;
        }
    }
    if nearby_ssot_bridge {
        // Adjacent chunk already owns this canonical bridge span — do not duplicate it!
        return None;
    }

    let mut sum_x = 0.0_f32;
    let mut sum_z = 0.0_f32;
    let mut max_road_y = f32::NEG_INFINITY;
    let mut chosen_yaw = 0.0_f32;
    let mut hits = 0usize;

    for slab in &spec.road_slabs {
        let geo = sample_song_macro_geology(seed, slab.x_m.round() as i32, slab.z_m.round() as i32);
        if geo.is_water {
            sum_x += slab.x_m;
            sum_z += slab.z_m;
            max_road_y = max_road_y.max(slab.y_m);
            if hits == 0 {
                chosen_yaw = slab.yaw_rad;
            }
            hits += 1;
        }
    }

    if hits == 0 {
        for iz in 0..3 {
            let wz = spec.origin_z_m + 4.0 + iz as f32 * 8.0;
            for ix in 0..3 {
                let wx = spec.origin_x_m + 4.0 + ix as f32 * 8.0;
                let (road_dist_m, yaw_rad) = sample_imperial_road(wx, wz);
                if road_dist_m <= 6.5 {
                    let geo = sample_song_macro_geology(seed, wx.round() as i32, wz.round() as i32);
                    if geo.is_water {
                        let gy = sample_continent_ground_height_m(seed, wx, wz);
                        sum_x += wx;
                        sum_z += wz;
                        max_road_y = max_road_y.max(gy);
                        if hits == 0 {
                            chosen_yaw = yaw_rad;
                        }
                        hits += 1;
                    }
                }
            }
        }
    }

    if hits == 0 {
        return None;
    }

    let inv = 1.0 / hits as f32;
    let deck_y_m = (max_road_y + 0.25)
        .min(max_road_y + 0.85)
        .max(GEO_RIVER_WATER_Y_M + 1.15);
    let pier_drop_m = (deck_y_m - (GEO_RIVER_WATER_Y_M - 2.5)).clamp(4.2, 14.5);

    Some(ChunkHighwayBridgeSpan {
        center_x_m: sum_x * inv,
        center_z_m: sum_z * inv,
        deck_y_m,
        yaw_rad: chosen_yaw,
        span_length_m: 26.0,
        deck_width_m: 7.2,
        pier_drop_m,
    })
}

/// Plans Ring 0/1 chunk evictions and pending loads with explicit load/unload hysteresis (`ADV-05`).
///
/// Chunks within Chebyshev radius `<= load_radius` of `center` (outside hero hub & macro regions)
/// are queued to load when absent; active chunks are only evicted once their Chebyshev distance
/// exceeds `unload_radius.max(load_radius)` (or if inside an excluded hero-hub/macro footprint).
pub fn plan_ring01_chunk_update(
    center: IVec2,
    active: &FxHashSet<IVec2>,
    load_radius: i32,
    unload_radius: i32,
) -> (Vec<IVec2>, Vec<IVec2>) {
    let eff_unload = unload_radius.max(load_radius);
    let mut desired_load = FxHashSet::default();
    for dz in -load_radius..=load_radius {
        for dx in -load_radius..=load_radius {
            let c = IVec2::new(center.x + dx, center.y + dz);
            if !is_chunk_inside_hero_hub(c.x, c.y) && !is_chunk_inside_macro_region(c.x, c.y) {
                desired_load.insert(c);
            }
        }
    }
    let to_evict: Vec<IVec2> = active
        .iter()
        .copied()
        .filter(|c| {
            let dx = (c.x - center.x).abs();
            let dz = (c.y - center.y).abs();
            dx > eff_unload
                || dz > eff_unload
                || is_chunk_inside_hero_hub(c.x, c.y)
                || is_chunk_inside_macro_region(c.x, c.y)
        })
        .collect();
    let mut to_load: Vec<IVec2> = desired_load
        .into_iter()
        .filter(|c| !active.contains(c))
        .collect();
    // Stream closest chunks first (reverse order because `pending_coords.pop()` takes from the back).
    to_load.sort_by_key(|c| {
        let d = *c - center;
        (std::cmp::Reverse(d.x * d.x + d.y * d.y), c.x, c.y)
    });
    (to_evict, to_load)
}

fn refresh_pending_ring01(st: &mut ContinentChunkStreamer, center: IVec2, commands: &mut Commands) {
    st.last_center = Some(center);
    let active_keys: FxHashSet<IVec2> = st.active_chunks.keys().copied().collect();
    let (to_evict, to_load) = plan_ring01_chunk_update(
        center,
        &active_keys,
        RING01_STREAM_RADIUS,
        RING01_UNLOAD_RADIUS,
    );
    for c in to_evict {
        if let Some(ent) = st.active_chunks.remove(&c) {
            commands.entity(ent).despawn();
            st.total_evicted += 1;
        }
    }
    st.pending_coords = to_load;
}

fn build_chunk_terrain_mesh(spec: &ContinentChunkSpec, seed: u64) -> Mesh {
    let g = CONTINENT_CHUNK_GRID;
    let step = CONTINENT_CHUNK_M as f32 / CONTINENT_CHUNK_SUBDIV as f32;
    let mut positions = Vec::with_capacity(g * g + g * 4);
    let mut normals = Vec::with_capacity(g * g + g * 4);
    let mut uvs = Vec::with_capacity(g * g + g * 4);
    let mut colors = Vec::with_capacity(g * g + g * 4);
    let mut indices =
        Vec::with_capacity(CONTINENT_CHUNK_SUBDIV * CONTINENT_CHUNK_SUBDIV * 6 + g * 24);

    for gz in 0..g {
        for gx in 0..g {
            let lx = gx as f32 * step;
            let lz = gz as f32 * step;
            let wx = spec.origin_x_m + lx;
            let wz = spec.origin_z_m + lz;
            let idx = gz * g + gx;
            let h = spec.elev_m[idx];
            let hl = sample_continent_ground_height_m(seed, wx - 2.0, wz);
            let hr = sample_continent_ground_height_m(seed, wx + 2.0, wz);
            let hd = sample_continent_ground_height_m(seed, wx, wz - 2.0);
            let hu = sample_continent_ground_height_m(seed, wx, wz + 2.0);
            let n = Vec3::new(hl - hr, 4.0, hd - hu).normalize_or(Vec3::Y);
            positions.push([lx, h, lz]);
            normals.push(n.to_array());
            uvs.push([wx * 0.24, wz * 0.24]);
            colors.push(spec.vertex_colors[idx]);
        }
    }

    for gz in 0..CONTINENT_CHUNK_SUBDIV {
        for gx in 0..CONTINENT_CHUNK_SUBDIV {
            let i00 = (gz * g + gx) as u32;
            let i10 = i00 + 1;
            let i01 = i00 + g as u32;
            let i11 = i01 + 1;
            indices.extend_from_slice(&[i00, i01, i10, i10, i01, i11]);
        }
    }

    // Add outer `-2.5 m` edge skirts around all 4 edges for watertight Ring 0/1 <-> Ring 2 stitching
    let mut add_skirt = |edge_indices: &[usize], flip: bool| {
        let base = positions.len() as u32;
        for &top_i in edge_indices {
            let mut p = positions[top_i];
            p[1] -= CHUNK_SKIRT_DROP_M;
            positions.push(p);
            normals.push(normals[top_i]);
            uvs.push(uvs[top_i]);
            colors.push(colors[top_i]);
        }
        for k in 0..(edge_indices.len() - 1) {
            let t0 = edge_indices[k] as u32;
            let t1 = edge_indices[k + 1] as u32;
            let b0 = base + k as u32;
            let b1 = base + k as u32 + 1;
            if flip {
                indices.extend_from_slice(&[t0, b0, t1, t1, b0, b1]);
            } else {
                indices.extend_from_slice(&[t0, t1, b0, t1, b1, b0]);
            }
        }
    };
    let north: Vec<usize> = (0..g).collect();
    let south: Vec<usize> = (0..g).map(|x| (g - 1) * g + x).collect();
    let west: Vec<usize> = (0..g).map(|z| z * g).collect();
    let east: Vec<usize> = (0..g).map(|z| z * g + (g - 1)).collect();
    add_skirt(&north, false);
    add_skirt(&south, true);
    add_skirt(&west, true);
    add_skirt(&east, false);

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    with_tangents(mesh)
}

/// Longitudinal overlap (`+0.85 m`) added to each pitched continent highway slab so consecutive
/// sloped slabs knit together seamlessly without dark grass slits (`ODY-V9`).
pub const ROAD_SLAB_OVERLAP_M: f32 = 0.85;
/// Buried stone curb skirt depth (`0.62 m >= 0.55 m`) beneath every sloped highway slab so downhill
/// and cross-slope road lips never float above terrain (`ODY-V9`).
pub const ROAD_SLAB_CURB_SKIRT_DEPTH_M: f32 = 0.62;

/// Computes conforming sloped flagstone deck & buried stone curb skirt transforms for one continent
/// highway `ChunkRoadSlab` (`ODY-V9`), sampling endpoint terrain heights along the slab axis so
/// `2°–6°` hillsides render as a continuous stone-curbed post-road rather than flat stair steps.
pub fn compute_pitched_road_slab_transforms(
    seed: u64,
    slab: &ChunkRoadSlab,
    bridge_opt: Option<ChunkHighwayBridgeSpan>,
    origin_x_m: f32,
    origin_z_m: f32,
) -> (Transform, Transform) {
    let on_bridge = bridge_opt.filter(|br| {
        (slab.x_m - br.center_x_m).hypot(slab.z_m - br.center_z_m) <= br.span_length_m * 0.50
    });
    let ext_len = slab.length_m + ROAD_SLAB_OVERLAP_M;
    let half_len = ext_len * 0.5;
    let (y_mid, pitch_z, sloped_len) = if let Some(br) = on_bridge {
        (slab.y_m.max(br.deck_y_m), 0.0_f32, ext_len)
    } else {
        // Local `+X` rotated by `Quat::from_rotation_y(-yaw)` maps to world `(cos(yaw), 0, sin(yaw))`.
        let fwd_x = slab.yaw_rad.cos();
        let fwd_z = slab.yaw_rad.sin();
        let y0 = sample_continent_ground_height_m(
            seed,
            slab.x_m - fwd_x * half_len,
            slab.z_m - fwd_z * half_len,
        );
        let y1 = sample_continent_ground_height_m(
            seed,
            slab.x_m + fwd_x * half_len,
            slab.z_m + fwd_z * half_len,
        );
        let y_c = sample_continent_ground_height_m(seed, slab.x_m, slab.z_m);
        let dy = y1 - y0;
        let pitch = dy.atan2(ext_len).clamp(-0.32, 0.32);
        let avg_y = ((y0 + y1) * 0.5).max(y_c) + 0.03;
        (avg_y, pitch, ext_len.hypot(dy))
    };

    let rot = Quat::from_rotation_y(-slab.yaw_rad) * Quat::from_rotation_z(pitch_z);
    let deck_pos = Vec3::new(slab.x_m - origin_x_m, y_mid - 0.05, slab.z_m - origin_z_m);
    let deck_tf = Transform::from_translation(deck_pos)
        .with_rotation(rot)
        .with_scale(Vec3::new(sloped_len, 0.18, slab.width_m));

    // Buried stone curb skirt (`0.62 m` deep, `+0.42 m` wider than carriageway) grounds downhill &
    // cross-slope lips solidly into hillsides with crisp Song stone curbing along both road edges.
    let skirt_offset = rot * Vec3::new(0.0, -(ROAD_SLAB_CURB_SKIRT_DEPTH_M * 0.5 + 0.03), 0.0);
    let skirt_tf = Transform::from_translation(deck_pos + skirt_offset)
        .with_rotation(rot)
        .with_scale(Vec3::new(
            sloped_len,
            ROAD_SLAB_CURB_SKIRT_DEPTH_M,
            slab.width_m + 0.42,
        ));
    (deck_tf, skirt_tf)
}

/// Resolves exact visual floor elevation for a streamed roadside HM08 traveler so NPCs standing on
/// raised `WaysideTeaShed` stone plinths (`+0.25 * scale m`) or `TimberDock` decks (`+0.405 m`)
/// never sink knee-deep into the plinth (`ODY-V3`).
pub fn resolve_chunk_traveler_ground_y(
    tv: &ChunkTravelerPlacement,
    structures: &[ChunkStructurePlacement],
) -> f32 {
    let mut y = tv.y_m;
    for s in structures {
        let dx = tv.x_m - s.x_m;
        let dz = tv.z_m - s.z_m;
        let cos_y = s.yaw_rad.cos();
        let sin_y = s.yaw_rad.sin();
        let lx = dx * cos_y + dz * sin_y;
        let lz = -dx * sin_y + dz * cos_y;
        match s.kind {
            // Stone plinth is `6.8 × 5.4 m` scaled by `s.scale`, top at `s.y_m + 0.25 * s.scale`.
            ChunkStructureKind::WaysideTeaShed
                if lx.abs() <= 3.55 * s.scale && lz.abs() <= 2.85 * s.scale =>
            {
                y = y.max(s.y_m + 0.25 * s.scale);
            }
            // Timber pier deck is `9.5 × 4.2 m`, top at `s.y_m + 0.18 + 0.225 = s.y_m + 0.405`.
            ChunkStructureKind::TimberDock if lx.abs() <= 4.85 && lz.abs() <= 2.20 => {
                y = y.max(s.y_m + 0.405);
            }
            _ => {}
        }
    }
    y
}

/// Wave-12 (`M120`): Computes steep-slope trunk grounding sink offset (`m`), whether a steep
/// conifer needs a mossy granite root-collar boulder (`slope > 24°` on `Pine` / `CliffCypress`),
/// and the local downhill unit vector in XZ.
#[must_use]
pub fn compute_tree_slope_grounding(
    seed: u64,
    x_m: f32,
    z_m: f32,
    kind: TreeKind,
    scale: f32,
) -> (f32, bool, Vec2) {
    const D: f32 = 0.8;
    let hx0 = sample_continent_ground_height_m(seed, x_m - D, z_m);
    let hx1 = sample_continent_ground_height_m(seed, x_m + D, z_m);
    let hz0 = sample_continent_ground_height_m(seed, x_m, z_m - D);
    let hz1 = sample_continent_ground_height_m(seed, x_m, z_m + D);
    let dh_dx = (hx1 - hx0) / (2.0 * D);
    let dh_dz = (hz1 - hz0) / (2.0 * D);
    let slope_tan = dh_dx.hypot(dh_dz);
    let slope_deg = slope_tan.atan().to_degrees();
    let trunk_radius = 0.36 * scale.max(0.5);
    let sink_y = if slope_deg > 18.0 {
        -(slope_tan * trunk_radius + 0.18)
    } else {
        -0.10
    };
    let needs_collar = slope_deg > 24.0 && matches!(kind, TreeKind::Pine | TreeKind::CliffCypress);
    let downhill = Vec2::new(-dh_dx, -dh_dz).normalize_or_zero();
    (sink_y, needs_collar, downhill)
}

fn spawn_chunk_entity(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    st: &ContinentChunkStreamer,
    shared_wind: Option<&SharedBotaniqWindMats>,
    spec: &ContinentChunkSpec,
) -> Entity {
    let terrain_mesh = meshes.add(build_chunk_terrain_mesh(spec, st.seed));
    let ox = spec.origin_x_m;
    let oz = spec.origin_z_m;

    commands
        .spawn((
            StreamedContinentChunk {
                coord: IVec2::new(spec.cx, spec.cz),
            },
            OverworldGroundSlab,
            Transform::from_xyz(ox, 0.0, oz),
            Visibility::Visible,
        ))
        .with_children(|root| {
            // 1. High-resolution `4 m` Ring 0/1 sculpted Song countryside terrain mesh
            root.spawn((
                Mesh3d(terrain_mesh),
                MeshMaterial3d(st.terrain_mat.clone()),
                Transform::IDENTITY,
                NotShadowCaster,
            ));

            // 2. Imperial Post-Road (`官道`) sloped flagstone slabs + buried stone curb skirts + River Bridges (`ODY-V9`)
            let bridge_opt = detect_chunk_highway_bridge(st.seed, spec);
            for slab in &spec.road_slabs {
                let (deck_tf, skirt_tf) =
                    compute_pitched_road_slab_transforms(st.seed, slab, bridge_opt, ox, oz);
                root.spawn((
                    Mesh3d(st.highway_slab_mesh.clone()),
                    MeshMaterial3d(st.road_mat.clone()),
                    deck_tf,
                    NotShadowCaster,
                ));
                root.spawn((
                    Mesh3d(st.cube_mesh.clone()),
                    MeshMaterial3d(st.stone_mat.clone()),
                    skirt_tf,
                    NotShadowCaster,
                ));
            }
            if let Some(br) = bridge_opt {
                let bx = br.center_x_m - ox;
                let by = br.deck_y_m;
                let bz = br.center_z_m - oz;
                let brot = Quat::from_rotation_y(-br.yaw_rad);
                root.spawn((
                    Transform::from_xyz(bx, by, bz).with_rotation(brot),
                    Visibility::Inherited,
                ))
                .with_children(|b| {
                    // Main flagstone bridge roadway deck & cambered stone arch voussoir girder
                    b.spawn((
                        Mesh3d(st.highway_slab_mesh.clone()),
                        MeshMaterial3d(st.road_mat.clone()),
                        Transform::from_xyz(0.0, -0.14, 0.0).with_scale(Vec3::new(
                            br.span_length_m,
                            0.36,
                            br.deck_width_m,
                        )),
                    ));
                    b.spawn((
                        Mesh3d(st.cube_mesh.clone()),
                        MeshMaterial3d(st.stone_mat.clone()),
                        Transform::from_xyz(0.0, -0.62, 0.0).with_scale(Vec3::new(
                            br.span_length_m * 0.92,
                            0.64,
                            br.deck_width_m + 0.36,
                        )),
                    ));
                    // Cutwater river piers plunging solidly below riverbed (zero floating bridge!)
                    let pier_span = (br.span_length_m * 0.32).clamp(6.0, 20.0);
                    for px in [-pier_span, 0.0_f32, pier_span] {
                        b.spawn((
                            Mesh3d(st.cube_mesh.clone()),
                            MeshMaterial3d(st.stone_mat.clone()),
                            Transform::from_xyz(px, -br.pier_drop_m * 0.5 - 0.55, 0.0).with_scale(
                                Vec3::new(2.15, br.pier_drop_m, br.deck_width_m + 0.75),
                            ),
                        ));
                    }
                    // Carved Northern Song stone balustrades, newel posts & bridgehead stone lanterns
                    let rail_z = br.deck_width_m * 0.5 - 0.22;
                    let newel_half = (br.span_length_m * 0.44).clamp(7.0, 26.0);
                    for side in [-1.0_f32, 1.0_f32] {
                        let rz = side * rail_z;
                        b.spawn((
                            Mesh3d(st.cube_mesh.clone()),
                            MeshMaterial3d(st.stone_mat.clone()),
                            Transform::from_xyz(0.0, 0.44, rz).with_scale(Vec3::new(
                                br.span_length_m,
                                0.78,
                                0.32,
                            )),
                        ));
                        for frac in [-1.0_f32, -0.5, 0.0, 0.5, 1.0] {
                            b.spawn((
                                Mesh3d(st.cube_mesh.clone()),
                                MeshMaterial3d(st.ridge_mat.clone()),
                                Transform::from_xyz(frac * newel_half, 0.62, rz)
                                    .with_scale(Vec3::new(0.46, 1.16, 0.46)),
                            ));
                        }
                        b.spawn((
                            WorldAssetRoot(st.glb_stone_lantern.clone()),
                            Transform::from_xyz(0.0, 0.05, side * (rail_z + 0.12)),
                        ));
                    }
                });
            }

            // 3. Procedural Northern Song Rural Structures topped with true curved *Yingzao Fashi* roofs!
            for s in &spec.structures {
                let lx = s.x_m - ox;
                let ly = s.y_m;
                let lz = s.z_m - oz;
                let rot = Quat::from_rotation_y(-s.yaw_rad);
                match s.kind {
                    ChunkStructureKind::RuralFarmhouse => {
                        root.spawn((
                            Transform::from_xyz(lx, ly, lz)
                                .with_rotation(rot)
                                .with_scale(Vec3::splat(s.scale)),
                            Visibility::Inherited,
                        ))
                        .with_children(|b| {
                            // Stone foundation plinth extending underground so slopes never float
                            b.spawn((
                                Mesh3d(st.cube_mesh.clone()),
                                MeshMaterial3d(st.stone_mat.clone()),
                                Transform::from_xyz(0.0, -0.35, 0.0)
                                    .with_scale(Vec3::new(7.4, 1.4, 5.2)),
                            ));
                            // Whitewashed Song plaster main walls
                            b.spawn((
                                Mesh3d(st.cube_mesh.clone()),
                                MeshMaterial3d(st.plaster_mat.clone()),
                                Transform::from_xyz(0.0, 1.85, 0.0)
                                    .with_scale(Vec3::new(6.8, 3.0, 4.6)),
                            ));
                            // Timber corner columns, eave beam & dark doorway
                            for sx in [-3.35, 3.35] {
                                for sz in [-2.25, 2.25] {
                                    b.spawn((
                                        Mesh3d(st.cyl_mesh.clone()),
                                        MeshMaterial3d(st.timber_mat.clone()),
                                        Transform::from_xyz(sx, 1.85, sz)
                                            .with_scale(Vec3::new(0.24, 3.1, 0.24)),
                                    ));
                                }
                            }
                            b.spawn((
                                Mesh3d(st.cube_mesh.clone()),
                                MeshMaterial3d(st.timber_mat.clone()),
                                Transform::from_xyz(0.0, 1.32, 2.34)
                                    .with_scale(Vec3::new(1.35, 2.1, 0.14)),
                            ));
                            // True curved upturned *Yingzao Fashi* sweeping Song hip roof + ridge!
                            b.spawn((
                                Mesh3d(st.farmhouse_roof_mesh.clone()),
                                MeshMaterial3d(st.roof_mat.clone()),
                                Transform::from_xyz(0.0, 3.32, 0.0),
                            ));
                            b.spawn((
                                Mesh3d(st.farmhouse_ridge_mesh.clone()),
                                MeshMaterial3d(st.ridge_mat.clone()),
                                Transform::from_xyz(0.0, 3.32, 0.0),
                            ));
                        });
                    }
                    ChunkStructureKind::WaysideTeaShed => {
                        root.spawn((
                            Transform::from_xyz(lx, ly, lz)
                                .with_rotation(rot)
                                .with_scale(Vec3::splat(s.scale)),
                            Visibility::Inherited,
                        ))
                        .with_children(|t| {
                            t.spawn((
                                Mesh3d(st.cube_mesh.clone()),
                                MeshMaterial3d(st.stone_mat.clone()),
                                Transform::from_xyz(0.0, -0.35, 0.0)
                                    .with_scale(Vec3::new(6.8, 1.2, 5.4)),
                            ));
                            for sx in [-2.85, 2.85] {
                                for sz in [-2.15, 2.15] {
                                    t.spawn((
                                        Mesh3d(st.cyl_mesh.clone()),
                                        MeshMaterial3d(st.timber_mat.clone()),
                                        Transform::from_xyz(sx, 1.75, sz)
                                            .with_scale(Vec3::new(0.24, 3.1, 0.24)),
                                    ));
                                }
                            }
                            // True curved upturned Song pavilion hip roof + wine/tea pennant banner!
                            t.spawn((
                                Mesh3d(st.teashed_roof_mesh.clone()),
                                MeshMaterial3d(st.roof_mat.clone()),
                                Transform::from_xyz(0.0, 3.24, 0.0),
                            ));
                            t.spawn((
                                Mesh3d(st.teashed_ridge_mesh.clone()),
                                MeshMaterial3d(st.ridge_mat.clone()),
                                Transform::from_xyz(0.0, 3.24, 0.0),
                            ));
                            t.spawn((
                                Mesh3d(st.cyl_mesh.clone()),
                                MeshMaterial3d(st.timber_mat.clone()),
                                Transform::from_xyz(3.45, 2.45, 2.55)
                                    .with_scale(Vec3::new(0.10, 4.8, 0.10)),
                            ));
                            t.spawn((
                                Mesh3d(st.cube_mesh.clone()),
                                MeshMaterial3d(st.banner_mat.clone()),
                                Transform::from_xyz(3.45, 3.85, 2.85)
                                    .with_scale(Vec3::new(0.08, 1.35, 0.56)),
                            ));
                            t.spawn((
                                WorldAssetRoot(st.glb_tea_table.clone()),
                                Transform::from_xyz(-0.8, 0.25, 0.0),
                            ));
                            t.spawn((
                                WorldAssetRoot(st.glb_hitching_post.clone()),
                                Transform::from_xyz(-3.8, 0.0, 2.2),
                            ));
                        });
                    }
                    ChunkStructureKind::StonePaifang => {
                        root.spawn((
                            WorldAssetRoot(st.glb_stone_paifang.clone()),
                            Transform::from_xyz(lx, ly - 0.15, lz)
                                .with_rotation(rot)
                                .with_scale(Vec3::splat(s.scale)),
                        ));
                    }
                    ChunkStructureKind::HiddenTombEntrance => {
                        root.spawn((
                            Transform::from_xyz(lx, ly, lz)
                                .with_rotation(rot)
                                .with_scale(Vec3::splat(s.scale)),
                            Visibility::Inherited,
                        ))
                        .with_children(|tm| {
                            tm.spawn((
                                WorldAssetRoot(st.glb_tomb_arch.clone()),
                                Transform::from_xyz(0.0, -0.15, 0.0),
                            ));
                            tm.spawn((
                                Mesh3d(st.cube_mesh.clone()),
                                MeshMaterial3d(st.tomb_glow_mat.clone()),
                                Transform::from_xyz(0.0, 1.95, -0.25)
                                    .with_scale(Vec3::new(1.8, 3.2, 0.25)),
                                NotShadowCaster,
                            ));
                            for sx in [-3.1, 3.1] {
                                tm.spawn((
                                    WorldAssetRoot(st.glb_stone_lantern.clone()),
                                    Transform::from_xyz(sx, -0.1, 2.6),
                                ));
                            }
                        });
                    }
                    ChunkStructureKind::FrontierWatchtower => {
                        root.spawn((
                            Transform::from_xyz(lx, ly, lz)
                                .with_rotation(rot)
                                .with_scale(Vec3::splat(s.scale)),
                            Visibility::Inherited,
                        ))
                        .with_children(|w| {
                            w.spawn((
                                Mesh3d(st.cube_mesh.clone()),
                                MeshMaterial3d(st.stone_mat.clone()),
                                Transform::from_xyz(0.0, 2.1, 0.0)
                                    .with_scale(Vec3::new(5.4, 5.8, 5.4)),
                            ));
                            w.spawn((
                                Mesh3d(st.cube_mesh.clone()),
                                MeshMaterial3d(st.timber_mat.clone()),
                                Transform::from_xyz(0.0, 6.2, 0.0)
                                    .with_scale(Vec3::new(4.4, 2.8, 4.4)),
                            ));
                            w.spawn((
                                Mesh3d(st.watchtower_roof_mesh.clone()),
                                MeshMaterial3d(st.roof_mat.clone()),
                                Transform::from_xyz(0.0, 7.5, 0.0),
                            ));
                            w.spawn((
                                Mesh3d(st.watchtower_ridge_mesh.clone()),
                                MeshMaterial3d(st.ridge_mat.clone()),
                                Transform::from_xyz(0.0, 7.5, 0.0),
                            ));
                        });
                    }
                    ChunkStructureKind::StoneMilestone => {
                        root.spawn((
                            Transform::from_xyz(lx, ly, lz).with_rotation(rot),
                            Visibility::Inherited,
                        ))
                        .with_children(|m| {
                            m.spawn((
                                Mesh3d(st.cube_mesh.clone()),
                                MeshMaterial3d(st.stone_mat.clone()),
                                Transform::from_xyz(0.0, 0.12, 0.0)
                                    .with_scale(Vec3::new(1.15, 0.55, 0.72)),
                            ));
                            m.spawn((
                                Mesh3d(st.cube_mesh.clone()),
                                MeshMaterial3d(st.stone_mat.clone()),
                                Transform::from_xyz(0.0, 1.05, 0.0)
                                    .with_scale(Vec3::new(0.66, 1.55, 0.24)),
                            ));
                        });
                    }
                    ChunkStructureKind::TimberDock => {
                        root.spawn((
                            Mesh3d(st.cube_mesh.clone()),
                            MeshMaterial3d(st.timber_mat.clone()),
                            Transform::from_xyz(lx, ly + 0.18, lz)
                                .with_rotation(rot)
                                .with_scale(Vec3::new(9.5, 0.45, 4.2)),
                        ));
                        root.spawn((
                            WorldAssetRoot(st.glb_stone_lantern.clone()),
                            Transform::from_xyz(lx + 3.8, ly + 0.35, lz),
                        ));
                    }
                }
            }

            // 4. Authentic 8-Species Botanical Twisting Multi-Limb Trees (3 silhouette variants +
            //    W12-A `m120_botaniq` seasonal GLBs + slope grounding & mossy granite root-collars!)
            for (ti, tr) in spec.trees.iter().enumerate() {
                let lx = tr.x_m - ox;
                let ly = tr.y_m;
                let lz = tr.z_m - oz;
                let (sink_y, needs_collar, downhill) =
                    compute_tree_slope_grounding(st.seed, tr.x_m, tr.z_m, tr.kind, tr.scale);
                let hash_v = (tr.x_m.to_bits().wrapping_mul(31)
                    ^ tr.z_m.to_bits().wrapping_mul(17))
                .wrapping_add(ti as u32);
                let hero_glb = match tr.kind {
                    TreeKind::Maple if hash_v % 5 < 2 => Some(&st.glb_m120_song_maple),
                    TreeKind::Ginkgo if hash_v % 5 < 2 => Some(&st.glb_m120_golden_ginkgo),
                    TreeKind::PeachBlossom if hash_v % 5 < 2 => Some(&st.glb_m120_peach_blossom),
                    _ => None,
                };
                if let Some(glb) = hero_glb {
                    root.spawn((
                        BotaniqWindTree {
                            base_yaw: tr.yaw_rad,
                            sway_amp: 0.022,
                            phase: tr.x_m * 0.17 + tr.z_m * 0.13,
                        },
                        WorldAssetRoot(glb.clone()),
                        Transform::from_xyz(lx, ly + sink_y, lz)
                            .with_rotation(Quat::from_rotation_y(tr.yaw_rad))
                            .with_scale(Vec3::splat(tr.scale * 0.96)),
                    ));
                } else {
                    let ki = tree_kind_index(tr.kind);
                    let variant = (hash_v as usize) % TREE_SILHOUETTE_VARIANTS;
                    let (ref trunk_m, ref canopy_m) = st.tree_meshes[ki][variant];
                    let bark = if tr.kind == TreeKind::Birch {
                        st.birch_bark_mat.clone()
                    } else {
                        st.bark_mat.clone()
                    };
                    let tf = Transform::from_xyz(lx, ly + sink_y, lz)
                        .with_rotation(Quat::from_rotation_y(tr.yaw_rad))
                        .with_scale(Vec3::splat(tr.scale * 0.96));
                    root.spawn((Mesh3d(trunk_m.clone()), MeshMaterial3d(bark), tf));
                    if let Some(sw) = shared_wind {
                        root.spawn((
                            Mesh3d(canopy_m.clone()),
                            MeshMaterial3d(sw.tree_mat(tr.kind)),
                            tf,
                        ));
                    } else {
                        root.spawn((
                            Mesh3d(canopy_m.clone()),
                            MeshMaterial3d(st.tree_foliage_mats[ki].clone()),
                            tf,
                        ));
                    }
                }
                if needs_collar {
                    // Mossy granite root-collar boulder anchoring steep cliffside pines & cypresses
                    let b_sc = Vec3::new(0.88, 0.56, 0.78) * tr.scale.clamp(0.75, 1.35);
                    root.spawn((
                        Mesh3d(st.rock_mesh.clone()),
                        MeshMaterial3d(st.rock_mat.clone()),
                        Transform::from_xyz(
                            lx + downhill.x * 0.36,
                            ly + sink_y + 0.08,
                            lz + downhill.y * 0.36,
                        )
                        .with_rotation(Quat::from_rotation_y(tr.yaw_rad + 0.7))
                        .with_scale(b_sc),
                    ));
                }
            }

            // 4b. Wave-12 (`M120`): Habitat-derived understory shrubs & riparian reeds (`spec.shrubs`)
            //     using W12-A `m120_botaniq/*.glb` + M73 Botaniq GLBs (`NotShadowCaster`, `180..240 m`).
            for sh in &spec.shrubs {
                let sx = sh.x_mm as f32 * 0.001;
                let sy = sh.y_mm as f32 * 0.001;
                let sz = sh.z_mm as f32 * 0.001;
                let sc = (sh.scale_bps as f32 / 10_000.0).clamp(0.55, 1.45);
                let yaw = sh.yaw_u16 as f32 / 65_536.0 * std::f32::consts::TAU;
                let glb = match sh.kind {
                    ChunkShrubKind::CamelliaTeaShrub => &st.glb_m120_camellia_shrub,
                    ChunkShrubKind::WoodlandFernAzalea => &st.glb_m120_woodland_fern,
                    ChunkShrubKind::WildflowerSedge => &st.glb_m120_wildflower_sedge,
                    ChunkShrubKind::RiverReedClump => &st.glb_m73_lotus_reed,
                    ChunkShrubKind::PeonyCourtyardShrub => &st.glb_m73_peony_shrub,
                };
                root.spawn((
                    WorldAssetRoot(glb.clone()),
                    Transform::from_xyz(sx - ox, sy - 0.06, sz - oz)
                        .with_rotation(Quat::from_rotation_y(yaw))
                        .with_scale(Vec3::splat(sc)),
                    NotShadowCaster,
                    shrub_visibility_range(),
                ));
            }

            // 4c. Wave-12 (`M120`): 1-draw-call GPU curved multi-blade verge grass & wildflowers
            //     populating `spec.verge_zones` (`5.2..11.5 m` shoulders, riparian belts, grove edges)!
            let (verge_grass, verge_flowers) = generate_chunk_verge_grass(st.seed, spec);
            if !verge_grass.is_empty() {
                let gm = meshes.add(build_curved_grass_batch_mesh(&verge_grass));
                if let Some(sw) = shared_wind {
                    root.spawn((
                        Mesh3d(gm),
                        MeshMaterial3d(sw.grass_blade_mat.clone()),
                        Transform::IDENTITY,
                        NotShadowCaster,
                        grass_visibility_range(),
                    ));
                } else {
                    root.spawn((
                        Mesh3d(gm),
                        MeshMaterial3d(st.grass_verge_fallback_mat.clone()),
                        Transform::IDENTITY,
                        NotShadowCaster,
                        grass_visibility_range(),
                    ));
                }
            }
            if !verge_flowers.is_empty() {
                let fm = meshes.add(build_curved_grass_batch_mesh(&verge_flowers));
                if let Some(sw) = shared_wind {
                    root.spawn((
                        Mesh3d(fm),
                        MeshMaterial3d(sw.wildflower_spray_mat.clone()),
                        Transform::IDENTITY,
                        NotShadowCaster,
                        grass_visibility_range(),
                    ));
                } else {
                    root.spawn((
                        Mesh3d(fm),
                        MeshMaterial3d(st.flower_verge_fallback_mat.clone()),
                        Transform::IDENTITY,
                        NotShadowCaster,
                        grass_visibility_range(),
                    ));
                }
            }

            // 5. Grounded Natural Stratified Field Rocks (compact scale so boulders never obstruct cameras)
            for rk in &spec.rocks {
                let sc = Vec3::from_array(rk.scale_xyz) * 0.58;
                root.spawn((
                    Mesh3d(st.rock_mesh.clone()),
                    MeshMaterial3d(st.rock_mat.clone()),
                    Transform::from_xyz(rk.x_m - ox, rk.y_m + sc.y * 0.18, rk.z_m - oz)
                        .with_rotation(Quat::from_rotation_y(rk.yaw_rad))
                        .with_scale(sc),
                ));
            }

            // 6. Regional Stamp & Post-Road HM08 Northern Song Travelers (live C2 NLA + 10-FACS)!
            for tv in &spec.travelers {
                let arch = tv.archetype % 5;
                let glb = st.hm08_traveler_glbs[arch as usize].clone();
                let mood = match arch {
                    2 => 1, // Joyful merchant
                    3 => 2, // Focused constable
                    4 => 3, // Fierce guard/scout
                    _ => 0, // Serene maiden/scholar
                };
                let tv_y = resolve_chunk_traveler_ground_y(tv, &spec.structures);
                root.spawn((
                    crate::actors::Hm08NpcRig {
                        sim_idx: usize::MAX,
                        archetype: arch,
                        mood,
                        active_clip: 0,
                        clip_time: (tv.seed & 0xFF) as f32 * 0.04,
                        seed_phase: (tv.seed & 0xFF) as f32 * 0.13,
                    },
                    WorldAssetRoot(glb),
                    Transform::from_xyz(tv.x_m - ox, tv_y, tv.z_m - oz)
                        .with_rotation(Quat::from_rotation_y(-tv.yaw_rad)),
                ));
            }
        })
        .id()
}

/// Continuously streams `9×9` Ring 0/1 (`24 m`) procedural Northern Song countryside chunks
/// within a strict per-frame budget (`<= 6` chunks/frame) as the hero explores across the `24 km` continent.
pub fn sync_continent_chunk_streamer(
    mut commands: Commands,
    sim_res: Res<SimRes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut st: ResMut<ContinentChunkStreamer>,
    shared_wind: Option<Res<SharedBotaniqWindMats>>,
) {
    let sim = &sim_res.0;
    if crate::tomb_render::is_subterranean_active(sim) {
        return;
    }
    let px_m = sim.player.x_mm as f32 * 0.001;
    let pz_m = sim.player.z_mm as f32 * 0.001;
    let center = IVec2::new(
        (sim.player.x_mm / 1000).div_euclid(CONTINENT_CHUNK_M),
        (sim.player.z_mm / 1000).div_euclid(CONTINENT_CHUNK_M),
    );
    if st.last_center != Some(center) {
        refresh_pending_ring01(&mut st, center, &mut commands);
        if px_m.abs() <= 248.0 && pz_m.abs() <= 248.0 {
            st.active_stamp_label = "清河镇 · 汴河核心".to_owned();
        } else {
            let (stamp, dist_m) = nearest_regional_stamp(px_m, pz_m);
            if dist_m <= 160.0 {
                st.active_stamp_label = format!("{} · {}", stamp.circuit_zh, stamp.name_zh);
            } else {
                st.active_stamp_label = format!(
                    "{} · 官道旷野 ({}m)",
                    stamp.circuit_zh,
                    dist_m.round() as i32
                );
            }
        }
    }

    let mut committed = 0usize;
    while committed < MAX_CHUNKS_COMMITTED_PER_FRAME {
        let Some(coord) = st.pending_coords.pop() else {
            break;
        };
        if st.active_chunks.contains_key(&coord) {
            continue;
        }
        let spec = generate_song_continent_chunk(st.seed, coord.x, coord.y);
        let ent = spawn_chunk_entity(
            &mut commands,
            &mut meshes,
            &st,
            shared_wind.as_deref(),
            &spec,
        );
        st.active_chunks.insert(coord, ent);
        st.total_streamed_in += 1;
        committed += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simulate_border_oscillation(load_radius: i32, unload_radius: i32) -> (usize, usize) {
        let center_a = IVec2::new(40, 40);
        let center_b = IVec2::new(41, 40);
        let mut active: FxHashSet<IVec2> = FxHashSet::default();
        let mut ever_evicted: FxHashSet<IVec2> = FxHashSet::default();
        let mut total_evicted = 0usize;
        let mut wasted_reloads = 0usize;

        // Initial load at center_a
        let (_, init_load) =
            plan_ring01_chunk_update(center_a, &active, load_radius, unload_radius);
        for c in init_load {
            active.insert(c);
        }

        // 20 alternating border crossings between center_a and center_b
        for step in 0..20 {
            let center = if step % 2 == 0 { center_b } else { center_a };
            let (evict, load) =
                plan_ring01_chunk_update(center, &active, load_radius, unload_radius);
            for c in evict {
                if active.remove(&c) {
                    ever_evicted.insert(c);
                    total_evicted += 1;
                }
            }
            for c in load {
                if ever_evicted.contains(&c) {
                    wasted_reloads += 1;
                }
                active.insert(c);
            }
        }
        (wasted_reloads, total_evicted)
    }

    #[test]
    fn adv05_chunk_stream_hysteresis_zero_wasted_reloads_on_20_border_crossings() {
        assert_eq!(RING01_UNLOAD_RADIUS, RING01_STREAM_RADIUS + 1);

        let (wasted, evicted) =
            simulate_border_oscillation(RING01_STREAM_RADIUS, RING01_UNLOAD_RADIUS);
        assert_eq!(
            wasted, 0,
            "1-chunk hysteresis band must prevent all wasted chunk reloads across 20 crossings"
        );
        assert_eq!(
            evicted, 0,
            "border oscillation within hysteresis band must trigger zero premature evictions"
        );

        // Negative control: without hysteresis (`unload == load`), border oscillation thrashes!
        let (no_hyst_wasted, no_hyst_evicted) =
            simulate_border_oscillation(RING01_STREAM_RADIUS, RING01_STREAM_RADIUS);
        assert!(
            no_hyst_wasted > 0 && no_hyst_evicted > 0,
            "negative control without hysteresis must reproduce chunk thrashing"
        );

        // Far-travel sanity check: leaving unload radius cleanly evicts stale chunks
        let mut active: FxHashSet<IVec2> = FxHashSet::default();
        let (_, init_load) = plan_ring01_chunk_update(
            IVec2::new(40, 40),
            &active,
            RING01_STREAM_RADIUS,
            RING01_UNLOAD_RADIUS,
        );
        for c in init_load {
            active.insert(c);
        }
        let (far_evict, _) = plan_ring01_chunk_update(
            IVec2::new(50, 40),
            &active,
            RING01_STREAM_RADIUS,
            RING01_UNLOAD_RADIUS,
        );
        assert!(
            !far_evict.is_empty(),
            "traveling outside RING01_UNLOAD_RADIUS must evict out-of-range chunks"
        );
    }

    #[test]
    fn b5_chunk_stream_excludes_all_18_macro_city_pads_and_builds_river_highway_bridges() {
        use jianghu_world::{ChunkRoadSlab, WorldRegionId};

        assert_eq!(EXPANSION_MACRO_DESCRIPTORS.len(), 18);
        let empty_active: FxHashSet<IVec2> = FxHashSet::default();
        let mut checked_wuchang = false;
        let mut checked_jingdezhen = false;

        for desc in &EXPANSION_MACRO_DESCRIPTORS {
            let reg = desc.world_region.expect("macro descriptor region");
            if reg == WorldRegionId::WuchangYellowCrane {
                checked_wuchang = true;
            }
            if reg == WorldRegionId::JingdezhenKiln {
                checked_jingdezhen = true;
            }
            let ax_m = desc.anchor_mm.0 / 1000;
            let az_m = desc.anchor_mm.1 / 1000;
            let center_chunk = IVec2::new(
                ax_m.div_euclid(CONTINENT_CHUNK_M),
                az_m.div_euclid(CONTINENT_CHUNK_M),
            );
            assert!(
                is_chunk_inside_macro_region(center_chunk.x, center_chunk.y),
                "{reg:?} anchor chunk {center_chunk:?} must be excluded from countryside chunk streaming"
            );

            let (_, to_load) = plan_ring01_chunk_update(
                center_chunk,
                &empty_active,
                RING01_STREAM_RADIUS + 2,
                RING01_UNLOAD_RADIUS + 2,
            );
            let hx_m = (desc.bounds_half_mm.0 / 1000) + MACRO_CHUNK_EXCLUSION_MARGIN_M;
            let hz_m = (desc.bounds_half_mm.1 / 1000) + MACRO_CHUNK_EXCLUSION_MARGIN_M;
            for c in &to_load {
                let c_min_x = c.x * CONTINENT_CHUNK_M;
                let c_max_x = c_min_x + CONTINENT_CHUNK_M;
                let c_min_z = c.y * CONTINENT_CHUNK_M;
                let c_max_z = c_min_z + CONTINENT_CHUNK_M;
                let overlaps = c_max_x > ax_m - hx_m
                    && c_min_x < ax_m + hx_m
                    && c_max_z > az_m - hz_m
                    && c_min_z < az_m + hz_m;
                assert!(
                    !overlaps,
                    "chunk {c:?} illegally intruded into {reg:?} protected pad"
                );
            }
        }
        assert!(checked_wuchang && checked_jingdezhen);

        // Scan imperial highway chunks to verify real water crossings generate grounded stone-arch bridges
        // and dry highway chunks do not spawn false bridges.
        let seed = 42_u64;
        let mut water_bridge: Option<ChunkHighwayBridgeSpan> = None;
        let mut dry_road_saw_none = false;

        for step in 14..180 {
            let wz = step as f32 * CONTINENT_CHUNK_M as f32 + 12.0;
            let ns_x = jianghu_world::north_south_imperial_road_x(wz);
            let cx = (ns_x.floor() as i32).div_euclid(CONTINENT_CHUNK_M);
            let cz = step;
            if is_chunk_inside_macro_region(cx, cz) || is_chunk_inside_hero_hub(cx, cz) {
                continue;
            }
            let spec = generate_song_continent_chunk(seed, cx, cz);
            if spec.road_slabs.is_empty() {
                continue;
            }
            match detect_chunk_highway_bridge(seed, &spec) {
                Some(br) => {
                    water_bridge = Some(br);
                }
                None => {
                    dry_road_saw_none = true;
                }
            }
            if water_bridge.is_some() && dry_road_saw_none {
                break;
            }
        }

        // If the north-south trunk segment 14..180 happened to stay on high ground, also scan east-west trunk
        if water_bridge.is_none() {
            for step in -180_i32..180_i32 {
                if step.abs() < 14 {
                    continue;
                }
                let wx = step as f32 * CONTINENT_CHUNK_M as f32 + 12.0;
                let ew_z = jianghu_world::east_west_imperial_road_z(wx);
                let cx = step;
                let cz = (ew_z.floor() as i32).div_euclid(CONTINENT_CHUNK_M);
                if is_chunk_inside_macro_region(cx, cz) || is_chunk_inside_hero_hub(cx, cz) {
                    continue;
                }
                let spec = generate_song_continent_chunk(seed, cx, cz);
                if let Some(br) = detect_chunk_highway_bridge(seed, &spec) {
                    water_bridge = Some(br);
                    break;
                }
            }
        }

        // Deterministic fallback probe over any macro river channel if trunk highways skirted canyons
        if water_bridge.is_none() {
            for cz in 16..160 {
                for cx in -80..80 {
                    let wx = cx as f32 * 24.0 + 12.0;
                    let wz = cz as f32 * 24.0 + 12.0;
                    if sample_song_macro_geology(seed, wx.round() as i32, wz.round() as i32)
                        .is_water
                    {
                        let mut synth = generate_song_continent_chunk(seed, cx, cz);
                        synth.road_slabs.push(ChunkRoadSlab {
                            x_m: wx,
                            y_m: 0.4,
                            z_m: wz,
                            yaw_rad: 0.25,
                            length_m: 8.6,
                            width_m: 6.4,
                        });
                        water_bridge = detect_chunk_highway_bridge(seed, &synth);
                        break;
                    }
                }
                if water_bridge.is_some() {
                    break;
                }
            }
        }

        assert!(
            dry_road_saw_none,
            "dry highway chunks must not spawn river bridges"
        );
        let br = water_bridge.expect("water-crossing highway chunk must build a stone-arch bridge");
        assert!(
            br.deck_y_m >= GEO_RIVER_WATER_Y_M + 1.15,
            "bridge deck must clear river water surface (deck_y={:.2})",
            br.deck_y_m
        );
        assert!(br.deck_width_m >= 6.4);
        assert!(br.pier_drop_m >= 4.2);
    }

    #[test]
    fn w6_glue_chunk_stream_highway_bridges_align_with_waygraph_ssot() {
        let bridges = continent_highway_bridges();
        assert!(
            !bridges.is_empty(),
            "W6-1 continent_highway_bridges() must provide canonical river bridges"
        );
        let mut matched = 0usize;
        for br in bridges {
            let bx_m = br.center_x_mm as f32 * 0.001;
            let bz_m = br.center_z_mm as f32 * 0.001;
            let cx = (bx_m.floor() as i32).div_euclid(CONTINENT_CHUNK_M);
            let cz = (bz_m.floor() as i32).div_euclid(CONTINENT_CHUNK_M);
            if is_chunk_inside_hero_hub(cx, cz) || is_chunk_inside_macro_region(cx, cz) {
                continue;
            }
            let spec = generate_song_continent_chunk(42, cx, cz);
            let rendered = detect_chunk_highway_bridge(42, &spec)
                .expect("owning chunk must resolve canonical W6-1 ContinentBridgeSpan");
            assert!(
                (rendered.center_x_m - bx_m).abs() < 0.05
                    && (rendered.center_z_m - bz_m).abs() < 0.05,
                "rendered bridge ({:.2}, {:.2}) must align 1:1 with SSOT ({:.2}, {:.2})",
                rendered.center_x_m,
                rendered.center_z_m,
                bx_m,
                bz_m
            );
            let expected_yaw = (br.dir_z_bps as f32).atan2(br.dir_x_bps as f32);
            assert!(
                (rendered.yaw_rad - expected_yaw).abs() < 1e-4,
                "bridge yaw mismatch: got {:.4}, expected {:.4}",
                rendered.yaw_rad,
                expected_yaw
            );
            let mid_deck_m =
                ((br.abutment_y_mm + br.end_abutment_y_mm) / 2 + br.crown_rise_mm) as f32 * 0.001;
            assert!(
                (rendered.deck_y_m - mid_deck_m).abs() <= 0.65,
                "V1 bridge deck_y_m ({:.2}) must stay grounded within 0.65m of canonical mid_deck_m ({:.2}) at ({:.1}, {:.1})",
                rendered.deck_y_m,
                mid_deck_m,
                bx_m,
                bz_m
            );
            assert!(rendered.deck_y_m >= GEO_RIVER_WATER_Y_M + 1.15);
            assert!(rendered.deck_width_m >= 6.8);
            assert!((4.2..=14.5).contains(&rendered.pier_drop_m));
            matched += 1;
        }
        assert!(
            matched > 0,
            "at least one non-hub canonical W6-1 bridge must stream via chunk_stream"
        );
    }

    #[test]
    fn ody_v9_pitched_road_slabs_conform_to_slope_with_buried_curb_skirt() {
        let seed = 42_u64;
        let mut saw_sloped_slab = false;

        // Scan real sloped continent highway chunks along Qinghe -> Wuchang (`z = 300..1600 m`)
        for cz in 14..68 {
            let wz = cz as f32 * CONTINENT_CHUNK_M as f32 + 12.0;
            let ns_x = jianghu_world::north_south_imperial_road_x(wz);
            let cx = (ns_x.floor() as i32).div_euclid(CONTINENT_CHUNK_M);
            if is_chunk_inside_hero_hub(cx, cz) || is_chunk_inside_macro_region(cx, cz) {
                continue;
            }
            let spec = generate_song_continent_chunk(seed, cx, cz);
            let br = detect_chunk_highway_bridge(seed, &spec);
            for slab in &spec.road_slabs {
                let (deck_tf, skirt_tf) = compute_pitched_road_slab_transforms(
                    seed,
                    slab,
                    br,
                    spec.origin_x_m,
                    spec.origin_z_m,
                );
                assert!(
                    deck_tf.scale.x >= slab.length_m + 0.80,
                    "road slab must include >= 0.8 m overlap (got {:.2} vs {:.2})",
                    deck_tf.scale.x,
                    slab.length_m
                );
                assert!(
                    skirt_tf.scale.y >= 0.55 && skirt_tf.scale.z >= slab.width_m + 0.30,
                    "curb skirt must plunge >= 0.55 m deep and frame road edges (got {:?})",
                    skirt_tf.scale
                );
                assert!(
                    skirt_tf.translation.y < deck_tf.translation.y - 0.25,
                    "curb skirt must sit below road deck (deck_y={:.2}, skirt_y={:.2})",
                    deck_tf.translation.y,
                    skirt_tf.translation.y
                );
                let end_pos = deck_tf.translation
                    + deck_tf.rotation * Vec3::new(deck_tf.scale.x * 0.5, 0.0, 0.0);
                let start_pos = deck_tf.translation
                    - deck_tf.rotation * Vec3::new(deck_tf.scale.x * 0.5, 0.0, 0.0);
                let dy_slab = (end_pos.y - start_pos.y).abs();
                if dy_slab > 0.12 {
                    saw_sloped_slab = true;
                    // Verify sloped endpoints closely conform to sampled endpoint terrain heights
                    let y0_ref = sample_continent_ground_height_m(
                        seed,
                        spec.origin_x_m + start_pos.x,
                        spec.origin_z_m + start_pos.z,
                    );
                    let y1_ref = sample_continent_ground_height_m(
                        seed,
                        spec.origin_x_m + end_pos.x,
                        spec.origin_z_m + end_pos.z,
                    );
                    assert!(
                        (start_pos.y - y0_ref).abs() <= 0.45 && (end_pos.y - y1_ref).abs() <= 0.45,
                        "sloped road slab endpoints must conform to hillside terrain (start={:.2} vs {:.2}, end={:.2} vs {:.2})",
                        start_pos.y,
                        y0_ref,
                        end_pos.y,
                        y1_ref
                    );
                }
            }
        }
        assert!(
            saw_sloped_slab,
            "continent highway scan must exercise pitched non-zero-slope road slabs"
        );
    }

    #[test]
    fn ody_v3_chunk_travelers_at_wayside_teashed_stand_atop_stone_plinth() {
        // Cuiping Wayside Tea-Shed stamp at `(12, 312)` -> chunk `(0, 13)`
        let spec = generate_song_continent_chunk(42, 0, 13);
        let teashed = spec
            .structures
            .iter()
            .find(|s| s.kind == ChunkStructureKind::WaysideTeaShed)
            .expect("Cuiping chunk must contain WaysideTeaShed");
        let plinth_top_y = teashed.y_m + 0.25 * teashed.scale;
        let mut lifted_count = 0usize;
        for tv in &spec.travelers {
            let y = resolve_chunk_traveler_ground_y(tv, &spec.structures);
            let on_plinth = (tv.x_m - teashed.x_m).abs() <= 3.55 * teashed.scale
                && (tv.z_m - teashed.z_m).abs() <= 2.85 * teashed.scale;
            if on_plinth {
                assert!(
                    (y - plinth_top_y).abs() < 1e-3,
                    "traveler atop WaysideTeaShed plinth must stand at y={plinth_top_y:.3}, got {y:.3}"
                );
                lifted_count += 1;
            }
        }
        assert!(
            lifted_count >= 1,
            "at least one WaysideTeaShed traveler must be lifted onto the raised stone plinth"
        );
    }

    #[test]
    fn w11_highway_slab_mesh_has_tiled_uvs_and_tangents() {
        let mesh = build_tiled_highway_slab_mesh(6.0, 2.0);
        assert!(
            mesh.attribute(Mesh::ATTRIBUTE_TANGENT).is_some(),
            "highway slab mesh must carry tangent attribute for PBR normal mapping"
        );
        let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) =
            mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("highway slab must have Float32x2 UV_0");
        };
        let max_u = uvs.iter().map(|uv| uv[0]).fold(0.0_f32, f32::max);
        let max_v = uvs.iter().map(|uv| uv[1]).fold(0.0_f32, f32::max);
        assert!(
            (max_u - 6.0).abs() < 1e-4 && (max_v - 2.0).abs() < 1e-4,
            "highway top-face UVs must tile 6.0x2.0 instead of stretched 1x1 (got {max_u:.2}x{max_v:.2})"
        );
    }

    #[test]
    fn w12_steep_slope_grounding_sinks_trunks_and_adds_conifer_collar_boulder() {
        let seed = 42u64;
        // Probe mountain flanks around Taishan / Jianmen / Lushan to verify real steep slope triggers
        let mut steep_sink_found = false;
        let mut conifer_collar_found = false;
        let mut flat_ground_found = false;
        for gx in -120..=120 {
            let x = 3_400.0 + gx as f32 * 4.0;
            let z = -1_500.0 + (gx % 25) as f32 * 18.0;
            let (sink_p, collar_p, _) =
                compute_tree_slope_grounding(seed, x, z, TreeKind::Pine, 1.0);
            let (_, collar_m, _) = compute_tree_slope_grounding(seed, x, z, TreeKind::Maple, 1.0);
            assert!(
                !collar_m,
                "broadleaf Maple must never trigger cliffside conifer root-collar boulder"
            );
            if (sink_p - (-0.10)).abs() < 1e-5 {
                flat_ground_found = true;
            }
            if sink_p < -0.28 {
                steep_sink_found = true;
            }
            if collar_p {
                conifer_collar_found = true;
                assert!(
                    sink_p < -0.32,
                    "steep >24° conifer must also sink trunk deeply into slope (got {sink_p:.3})"
                );
            }
        }
        assert!(
            flat_ground_found && steep_sink_found && conifer_collar_found,
            "slope grounding must cover flat (-0.10 m), >18° deep sink, and >24° conifer root-collar boulders (flat={flat_ground_found}, steep={steep_sink_found}, collar={conifer_collar_found})"
        );
    }
}
