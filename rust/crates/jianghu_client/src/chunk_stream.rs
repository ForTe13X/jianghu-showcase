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
    CONTINENT_CHUNK_GRID, CONTINENT_CHUNK_M, CONTINENT_CHUNK_SUBDIV, ChunkStructureKind,
    ContinentChunkSpec, TreeKind, generate_song_continent_chunk, is_chunk_inside_hero_hub,
    nearest_regional_stamp, sample_continent_ground_height_m,
};
use rustc_hash::{FxHashMap, FxHashSet};

use crate::{
    SimRes,
    foliage_arch::{
        build_botanical_tree_meshes, build_curved_song_roof_mesh, build_song_hip_ridges_mesh,
        build_understory_tuft_mesh, with_tangents,
    },
    textures::{PbrTriple, ProceduralTextures},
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
    grass_tuft_mat: Handle<StandardMaterial>,
    tree_foliage_mats: [Handle<StandardMaterial>; 8],
    tree_meshes: [(Handle<Mesh>, Handle<Mesh>); 8],
    grass_tuft_mesh: Handle<Mesh>,
    farmhouse_roof_mesh: Handle<Mesh>,
    farmhouse_ridge_mesh: Handle<Mesh>,
    teashed_roof_mesh: Handle<Mesh>,
    teashed_ridge_mesh: Handle<Mesh>,
    watchtower_roof_mesh: Handle<Mesh>,
    watchtower_ridge_mesh: Handle<Mesh>,
    cube_mesh: Handle<Mesh>,
    cyl_mesh: Handle<Mesh>,
    rock_mesh: Handle<Mesh>,
    glb_tea_table: Handle<WorldAsset>,
    glb_stone_paifang: Handle<WorldAsset>,
    glb_tomb_arch: Handle<WorldAsset>,
    glb_stone_lantern: Handle<WorldAsset>,
    glb_hitching_post: Handle<WorldAsset>,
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
    let road_mat = tex
        .flagstone
        .to_material(materials, Color::srgb(0.84, 0.80, 0.72), 0.84, 0.0);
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
    let grass_tuft_mat = make_spray_mat(
        materials,
        &tex.prairie_understory,
        [0.44, 0.54, 0.30],
        0.38,
        0.40,
    );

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
        let (tr, ca) = build_botanical_tree_meshes(k);
        (meshes.add(tr), meshes.add(ca))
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
        grass_tuft_mat,
        tree_foliage_mats,
        tree_meshes,
        grass_tuft_mesh: meshes.add(build_understory_tuft_mesh()),
        farmhouse_roof_mesh,
        farmhouse_ridge_mesh,
        teashed_roof_mesh,
        teashed_ridge_mesh,
        watchtower_roof_mesh,
        watchtower_ridge_mesh,
        cube_mesh: meshes.add(with_tangents(Cuboid::new(1.0, 1.0, 1.0).into())),
        cyl_mesh: meshes.add(with_tangents(Cylinder::new(0.5, 1.0).into())),
        rock_mesh: meshes.add(with_tangents(Sphere::new(0.5).mesh().ico(2).unwrap())),
        glb_tea_table: tex.glb_tea_table.clone(),
        glb_stone_paifang: tex.glb_stone_paifang.clone(),
        glb_tomb_arch: tex.glb_tomb_portal_arch.clone(),
        glb_stone_lantern: tex.glb_stone_lantern.clone(),
        glb_hitching_post: tex.glb_horse_hitching_post.clone(),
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

fn is_chunk_inside_macro_region(cx: i32, cz: i32) -> bool {
    let wx = cx * CONTINENT_CHUNK_M + CONTINENT_CHUNK_M / 2;
    let wz = cz * CONTINENT_CHUNK_M + CONTINENT_CHUNK_M / 2;
    const MACRO_CENTERS: [(i32, i32); 8] = [
        // Wave 1 (M69)
        (1_850, 2_200),
        (-3_200, 1_650),
        (-4_800, -2_100),
        // Wave 2 (M70)
        (-1_450, -1_600),
        (2_100, 650),
        (-650, -3_900),
        // Wave 3 Capstone (M71)
        (1_600, 4_600),
        (3_400, -1_500),
    ];
    MACRO_CENTERS
        .iter()
        .any(|&(mx, mz)| (wx - mx).abs() <= 78 && (wz - mz).abs() <= 78)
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

fn spawn_chunk_entity(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    st: &ContinentChunkStreamer,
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

            // 2. Imperial Post-Road (`官道`) flagstone paving slabs
            for slab in &spec.road_slabs {
                root.spawn((
                    Mesh3d(st.cube_mesh.clone()),
                    MeshMaterial3d(st.road_mat.clone()),
                    Transform::from_xyz(slab.x_m - ox, slab.y_m + 0.04, slab.z_m - oz)
                        .with_rotation(Quat::from_rotation_y(-slab.yaw_rad))
                        .with_scale(Vec3::new(slab.length_m, 0.14, slab.width_m)),
                    NotShadowCaster,
                ));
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
                            Visibility::Visible,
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
                            Visibility::Visible,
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
                            Visibility::Visible,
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
                            Visibility::Visible,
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
                            Visibility::Visible,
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

            // 4. Authentic 8-Species Botanical Twisting Multi-Limb Trees + Alpha-Cutout Leaf Spray Cards!
            for tr in &spec.trees {
                let lx = tr.x_m - ox;
                let ly = tr.y_m;
                let lz = tr.z_m - oz;
                let ki = tree_kind_index(tr.kind);
                let (ref trunk_m, ref canopy_m) = st.tree_meshes[ki];
                let bark = if tr.kind == TreeKind::Birch {
                    st.birch_bark_mat.clone()
                } else {
                    st.bark_mat.clone()
                };
                let tf = Transform::from_xyz(lx, ly - 0.10, lz)
                    .with_rotation(Quat::from_rotation_y(tr.yaw_rad))
                    .with_scale(Vec3::splat(tr.scale * 0.96));
                root.spawn((Mesh3d(trunk_m.clone()), MeshMaterial3d(bark), tf));
                root.spawn((
                    Mesh3d(canopy_m.clone()),
                    MeshMaterial3d(st.tree_foliage_mats[ki].clone()),
                    tf,
                ));
                // Pair botanical understory grass tufts around tree bases for grounded naturalism!
                root.spawn((
                    Mesh3d(st.grass_tuft_mesh.clone()),
                    MeshMaterial3d(st.grass_tuft_mat.clone()),
                    Transform::from_xyz(lx + 0.85, ly - 0.02, lz - 0.55)
                        .with_rotation(Quat::from_rotation_y(tr.yaw_rad + 1.1))
                        .with_scale(Vec3::splat(1.15)),
                    NotShadowCaster,
                ));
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
                    Transform::from_xyz(tv.x_m - ox, tv.y_m, tv.z_m - oz)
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
        let ent = spawn_chunk_entity(&mut commands, &mut meshes, &st, &spec);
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
}
