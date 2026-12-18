//! M73 — High-Density Multi-Stratum Botaniq Vegetation & Ecological Enrichment Engine.
//!
//! Transforms all 8 dynamically streamed Song Continent macro-regions (`R14–R21`) AND the Qinghe
//! Core Hub into lush, dense, multi-layered Northern Song landscapes (`千里江山`) using:
//!   - **Stratum 1 (Meadow Grass & Alpine/Steppe Tussock Mega-Batch)**: 680–960 curved 3-plane
//!     star-crossed botanical tufts per region merged into **1 single GPU draw call** with vertex-color
//!     chlorophyll variation & strict exclusion masking away from stone plazas, roads & canals.
//!   - **Stratum 2 (Understory Ferns & Wildflower Mega-Batch)**: 280–420 lush fern rosettes &
//!     wildflower bursts hugging stone borders, tree rings & hill skirts in **1 single draw call**.
//!   - **Stratum 3 (Riparian Reed, Cattail & Aquatic Lotus Belt)**: 160–240 shoreline sedge/reed
//!     clusters + floating emerald lotus pads (`1` batched draw call) + hero `m73_botaniq_lotus_reed_cluster.glb`.
//!   - **Stratum 4 (Mid-Story Sculpted Bamboo Groves & Peony/Azalea Shrubs)**: hero Blender GLBs
//!     (`m73_botaniq_bamboo_grove.glb`, `m73_botaniq_peony_shrub.glb`) framing garden & forest edges.
//!   - **Stratum 5 (Botaniq Signature Canopy Trees)**: hero alpha-cutout multi-bough Blender GLBs
//!     (`m73_botaniq_weeping_willow.glb`, `m73_botaniq_taishan_pine.glb`, `m73_botaniq_lingnan_banyan.glb`)
//!     densely blanketing embankments, groves, and rolling outer hills while respecting camera vistas.
//!
//! Every macro-region entity is tagged with `RegionEntityScope(target)` so M71's strict `<= 3` GPU
//! residency LRU streamer despawns 100% of a region's botanical ecosystem atomically on eviction!

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use jianghu_world::WorldRegionId;
use std::f32::consts::TAU;

use crate::{
    SimRes,
    foliage_arch::with_tangents,
    textures::{BotaniqWindExt, BotaniqWindMaterial, BotaniqWindParams, ProceduralTextures},
    world_render::{OverworldGroundSlab, RegionEntityScope},
};

/// M74 Wind-Driven Canopy Sway marker attached to hero Botaniq trees & bamboo groves
/// (rotates gently around ground root pivot with zero vertical displacement!).
#[derive(Component, Clone, Copy)]
pub struct BotaniqWindTree {
    pub base_yaw: f32,
    pub sway_amp: f32,
    pub phase: f32,
}

/// Deterministic fast hash returning `[0.0, 1.0)`.
#[inline]
fn hash01(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x & 0x00FF_FFFF) as f32 / 16_777_216.0
}

#[derive(Clone, Copy)]
struct ExclusionRect {
    min_x: f32,
    max_x: f32,
    min_z: f32,
    max_z: f32,
}

impl ExclusionRect {
    const fn new(min_x: f32, max_x: f32, min_z: f32, max_z: f32) -> Self {
        Self {
            min_x,
            max_x,
            min_z,
            max_z,
        }
    }

    #[inline]
    fn contains(&self, lx: f32, lz: f32) -> bool {
        lx >= self.min_x && lx <= self.max_x && lz >= self.min_z && lz <= self.max_z
    }
}

struct TuftInstance {
    pos: Vec3,
    w: f32,
    h: f32,
    yaw: f32,
    color: [f32; 4],
}

/// Merges hundreds of curved 3-plane star-crossed botanical tufts into ONE single GPU-friendly mesh
/// with skyward-biased smooth normals, vertex color variation, and valid tangents (`1` draw call!).
fn build_batched_tuft_mesh(tufts: &[TuftInstance]) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(tufts.len() * 12);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(tufts.len() * 12);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(tufts.len() * 12);
    let mut colors: Vec<[f32; 4]> = Vec::with_capacity(tufts.len() * 12);
    let mut indices: Vec<u32> = Vec::with_capacity(tufts.len() * 18);

    for t in tufts {
        let hw = t.w * 0.5;
        let h = t.h;
        for plane in 0..3usize {
            let ang = t.yaw + (plane as f32) * (std::f32::consts::PI / 3.0);
            let ca = ang.cos();
            let sa = ang.sin();
            // Gentle outward splay for organic crown volume (zero rigid X-cards!)
            let nx = -sa * 0.14;
            let nz = ca * 0.14;
            let base = positions.len() as u32;
            let p0 = t.pos + Vec3::new(-ca * hw, 0.0, -sa * hw);
            let p1 = t.pos + Vec3::new(ca * hw, 0.0, sa * hw);
            let p2 = t.pos + Vec3::new(ca * hw * 1.16 + nx, h, sa * hw * 1.16 + nz);
            let p3 = t.pos + Vec3::new(-ca * hw * 1.16 + nx, h, -sa * hw * 1.16 + nz);
            positions.extend_from_slice(&[
                p0.to_array(),
                p1.to_array(),
                p2.to_array(),
                p3.to_array(),
            ]);
            // Soft skyward-biased botanical normals eliminate harsh card shading seams!
            let n_bot = Vec3::new(nx * 0.6, 0.94, nz * 0.6).normalize().to_array();
            let n_top = Vec3::new(nx * 0.35, 0.98, nz * 0.35).normalize().to_array();
            normals.extend_from_slice(&[n_bot, n_bot, n_top, n_top]);
            uvs.extend_from_slice(&[[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
            // Subtle ambient-occlusion darkening at tuft base -> brighter sunlit tips!
            let c_bot = [t.color[0] * 0.72, t.color[1] * 0.74, t.color[2] * 0.70, 1.0];
            let c_top = t.color;
            colors.extend_from_slice(&[c_bot, c_bot, c_top, c_top]);
            indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }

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

fn spawn_batched_carpet(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mat: Handle<BotaniqWindMaterial>,
    tufts: &[TuftInstance],
    scope: Option<WorldRegionId>,
) {
    if tufts.is_empty() {
        return;
    }
    let mesh = meshes.add(build_batched_tuft_mesh(tufts));
    if let Some(reg) = scope {
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(reg),
            NotShadowCaster,
            Mesh3d(mesh),
            MeshMaterial3d(mat),
            Transform::IDENTITY,
        ));
    } else {
        commands.spawn((
            OverworldGroundSlab,
            NotShadowCaster,
            Mesh3d(mesh),
            MeshMaterial3d(mat),
            Transform::IDENTITY,
        ));
    }
}

/// Generates deterministic dense non-clipping meadow grass & fern/wildflower scatter around `(cx, cy, cz)`.
#[allow(clippy::too_many_arguments)]
fn scatter_region_meadow_and_understory(
    seed_base: u32,
    cx: f32,
    cy: f32,
    cz: f32,
    half_span_m: f32,
    grass_target: usize,
    flower_target: usize,
    exclusions: &[ExclusionRect],
    grass_palette: &[[f32; 3]],
    flower_palette: &[[f32; 3]],
    grass_h_range: (f32, f32),
) -> (Vec<TuftInstance>, Vec<TuftInstance>) {
    let mut grass = Vec::with_capacity(grass_target);
    let mut flowers = Vec::with_capacity(flower_target);

    let mut attempt = 0u32;
    while grass.len() < grass_target && attempt < (grass_target as u32) * 7 {
        attempt += 1;
        let h1 = hash01(seed_base.wrapping_add(attempt.wrapping_mul(3)));
        let h2 = hash01(seed_base.wrapping_add(attempt.wrapping_mul(3) + 1));
        let h3 = hash01(seed_base.wrapping_add(attempt.wrapping_mul(3) + 2));
        let lx = (h1 * 2.0 - 1.0) * half_span_m;
        let lz = (h2 * 2.0 - 1.0) * half_span_m;
        if exclusions.iter().any(|r| r.contains(lx, lz)) {
            continue;
        }
        // Subtle organic meadow clumping: bias slightly toward outer hillsides & plaza edges
        let pal = grass_palette[(attempt as usize) % grass_palette.len()];
        let v_var = 0.86 + h3 * 0.28;
        let w = 0.95 + hash01(seed_base ^ (attempt * 17)) * 0.95;
        let h = grass_h_range.0
            + hash01(seed_base ^ (attempt * 29)) * (grass_h_range.1 - grass_h_range.0);
        grass.push(TuftInstance {
            pos: Vec3::new(cx + lx, cy - 0.04, cz + lz),
            w,
            h,
            yaw: h3 * TAU,
            color: [
                (pal[0] * v_var).min(1.0),
                (pal[1] * v_var).min(1.0),
                (pal[2] * v_var).min(1.0),
                1.0,
            ],
        });
    }

    let mut f_att = 0u32;
    let f_seed = seed_base ^ 0x464C_5752;
    while flowers.len() < flower_target && f_att < (flower_target as u32) * 8 {
        f_att += 1;
        let h1 = hash01(f_seed.wrapping_add(f_att.wrapping_mul(5)));
        let h2 = hash01(f_seed.wrapping_add(f_att.wrapping_mul(5) + 1));
        let h3 = hash01(f_seed.wrapping_add(f_att.wrapping_mul(5) + 2));
        let lx = (h1 * 2.0 - 1.0) * (half_span_m * 0.88);
        let lz = (h2 * 2.0 - 1.0) * (half_span_m * 0.88);
        if exclusions.iter().any(|r| r.contains(lx, lz)) {
            continue;
        }
        let pal = flower_palette[(f_att as usize) % flower_palette.len()];
        let v_var = 0.90 + h3 * 0.22;
        flowers.push(TuftInstance {
            pos: Vec3::new(cx + lx, cy - 0.02, cz + lz),
            w: 0.72 + h3 * 0.56,
            h: 0.52 + hash01(f_seed ^ (f_att * 31)) * 0.48,
            yaw: h3 * TAU,
            color: [
                (pal[0] * v_var).min(1.0),
                (pal[1] * v_var).min(1.0),
                (pal[2] * v_var).min(1.0),
                1.0,
            ],
        });
    }

    (grass, flowers)
}

/// Spawns a complete 5-stratum Botaniq botanical ecosystem for a dynamically streamed macro-region (`R14–R21`).
/// Called directly by `MacroRegionStreamer` when spawning a region so LRU eviction cleans every entity!
#[allow(clippy::too_many_lines)]
pub fn spawn_macro_region_botaniq_ecosystem(
    target: WorldRegionId,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    wind_materials: &mut Assets<BotaniqWindMaterial>,
    tex: &ProceduralTextures,
) {
    let make_carpet_mat = |wind_materials: &mut Assets<BotaniqWindMaterial>,
                           spray: &crate::textures::PbrTriple,
                           rough: f32,
                           bend_scale: f32,
                           flower_preserve: f32| {
        wind_materials.add(BotaniqWindMaterial {
            base: StandardMaterial {
                base_color: Color::WHITE,
                base_color_texture: Some(spray.diffuse.clone()),
                occlusion_texture: Some(spray.arm.clone()),
                perceptual_roughness: rough,
                diffuse_transmission: 0.42,
                alpha_mode: AlphaMode::Mask(0.34),
                double_sided: true,
                cull_mode: None,
                ..default()
            },
            extension: BotaniqWindExt {
                wind_cfg: BotaniqWindParams {
                    wind_params: Vec4::new(0.0, 0.30, 0.84, 0.54),
                    season_params: Vec4::new(0.0, 0.0, bend_scale, flower_preserve),
                },
            },
        })
    };

    let meadow_mat = make_carpet_mat(wind_materials, &tex.prairie_understory, 0.84, 1.00, 0.15);
    let understory_mat = make_carpet_mat(wind_materials, &tex.birch_spray, 0.78, 0.85, 0.92);
    let reed_mat = make_carpet_mat(wind_materials, &tex.prairie_understory, 0.80, 1.42, 0.20);

    let spawn_glb = |commands: &mut Commands,
                     glb: &Handle<WorldAsset>,
                     x: f32,
                     y: f32,
                     z: f32,
                     scale: f32,
                     yaw: f32| {
        let sway_amp = if glb.id() == tex.glb_m73_botaniq_bamboo_grove.id() {
            0.036
        } else if glb.id() == tex.glb_m73_botaniq_weeping_willow.id() {
            0.026
        } else if glb.id() == tex.glb_m73_botaniq_taishan_pine.id()
            || glb.id() == tex.glb_m73_botaniq_lingnan_banyan.id()
        {
            0.018
        } else {
            0.0
        };
        let mut ent = commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(target),
            WorldAssetRoot(glb.clone()),
            Transform::from_xyz(x, y, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
        ));
        if sway_amp > 0.0 {
            ent.insert(BotaniqWindTree {
                base_yaw: yaw,
                sway_amp,
                phase: x * 0.17 + z * 0.13,
            });
        }
    };

    match target {
        // =====================================================================
        // R14: `临安西湖 · 雷峰苏堤` — Jiangnan Weeping Willows, Bamboo Groves & Blooming Lotus!
        // =====================================================================
        WorldRegionId::LinanWestLake => {
            let (cx, cy, cz) = (1_850.0f32, 1.50f32, 2_200.0f32);
            let excl = [
                ExclusionRect::new(-57.0, 57.0, -44.0, 32.0), // West Lake open water + Leifeng pad
                ExclusionRect::new(-74.0, 74.0, 7.0, 17.0),   // Paved Su Causeway
                ExclusionRect::new(-96.0, -50.0, -86.0, -40.0), // west court
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                7314,
                cx,
                cy,
                cz,
                84.0,
                880,
                340,
                &excl,
                &[[0.36, 0.62, 0.28], [0.46, 0.68, 0.30], [0.28, 0.54, 0.26]],
                &[[0.88, 0.56, 0.68], [0.84, 0.74, 0.34], [0.48, 0.74, 0.40]],
                (0.42, 0.96),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));

            // Dense shoreline cattail reeds & aquatic lotus pads ringing West Lake!
            let mut reeds = Vec::with_capacity(430);
            for i in 0..180usize {
                let t = i as f32 / 180.0;
                let (lx, lz) = if i < 90 {
                    (
                        -52.0 + (i as f32 / 90.0) * 104.0,
                        -41.5 + hash01(i as u32 + 9) * 3.0,
                    )
                } else {
                    let s = if i % 2 == 0 { -52.5 } else { 52.5 };
                    (
                        s + hash01(i as u32 + 19) * 2.6 - 1.3,
                        -40.0 + ((i - 90) as f32 / 90.0) * 68.0,
                    )
                };
                if (7.2..16.6).contains(&lz) {
                    continue;
                }
                reeds.push(TuftInstance {
                    pos: Vec3::new(cx + lx, cy - 0.08, cz + lz),
                    w: 1.05 + hash01(i as u32 * 13) * 0.65,
                    h: 0.85 + hash01(i as u32 * 23) * 0.78,
                    yaw: t * TAU * 7.0,
                    color: [0.32, 0.58, 0.30, 1.0],
                });
            }
            // Shallow shelves around the landings. Leave the bridge opening,
            // the pier throat, the two skiff tracks and the barge turns clear.
            for i in 0..248u32 {
                let p = hash01(i + 710);
                let v = hash01(i + 931);
                let s = if i % 2 == 0 { -1.0 } else { 1.0 };
                let (a, b) = match i {
                    0..=71 => (s * (2.9 + p * 8.6), -12.85 + v * v * 1.5),
                    72..=137 => (s * (12.2 + v * v * 1.7), -14.0 - p * 20.0),
                    138..=203 => (s * (1.0 + p * 50.0), 21.6 - v * v * 2.25),
                    _ => (s * (26.7 + p * 18.0), 7.35 - v * 1.36),
                };
                if (7.5..24.5).contains(&a) && b > 16.0 {
                    continue;
                }
                reeds.push(TuftInstance {
                    pos: Vec3::new(cx + a, cy - 0.11, cz + b),
                    w: 0.62 + 0.74 * v,
                    h: 0.42 + 0.53 * hash01(i + 1179),
                    yaw: p * TAU,
                    color: [0.26 + 0.12 * v, 0.42 + 0.13 * p, 0.22, 1.0],
                });
            }
            spawn_batched_carpet(commands, meshes, reed_mat, &reeds, Some(target));

            // Hero Botaniq Lotus-Reed clusters (`接天莲叶无穷碧`) along shoreline & Leifeng promontory!
            for &(lx, lz, sc, yaw) in &[
                (-16.0, -14.0, 1.15f32, 0.4f32),
                (16.0, -14.0, 1.18, 1.8),
                (-28.0, -24.0, 1.24, 2.5),
                (28.0, -24.0, 1.22, 0.9),
                (-33.0, 4.8, 1.12, 1.2),
                (33.0, 4.7, 1.14, 2.8),
                (-25.0, 5.4, 1.05, 0.6),
                (28.7, 5.9, 1.08, 2.1),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_lotus_reed_cluster,
                    cx + lx,
                    cy - 0.10,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            use jianghu_world::linan::{
                self as lake,
                grove::{BANK, Growth},
            };
            for tree in BANK {
                let asset = match tree.growth {
                    Growth::WeepingWillow => &tex.glb_m73_botaniq_weeping_willow,
                    Growth::Bamboo => &tex.glb_m73_botaniq_bamboo_grove,
                    _ => continue,
                };
                spawn_glb(
                    commands,
                    asset,
                    tree.centre.0 as f32 / 1000.,
                    lake::SHORE_Y as f32 / 1000. - 0.04,
                    tree.centre.1 as f32 / 1000.,
                    tree.scale_permille as f32 / 1000.,
                    tree.yaw_mrad as f32 / 1000.,
                );
            }
            // Keep the soft border below the parapet and off the pavilion.
            for &(lx, lz, sc, yaw) in &[
                (-16.0, 23.7, 0.92f32, 0.4f32),
                (22.1, 19.9, 0.95, 1.9),
                (-10.65, -13.90, 0.82, 2.6),
                (10.65, -13.90, 0.80, 0.8),
            ] {
                let Some(floor) =
                    lake::support(lake::X + (lx * 1000.) as i32, lake::Z + (lz * 1000.) as i32)
                else {
                    continue;
                };
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_peony_shrub,
                    cx + lx,
                    floor.y_mm as f32 / 1000.,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }

        // =====================================================================
        // R15: `成都锦官 · 交子竹坊` — Dense Sichuan Emerald Bamboo Forest (`蜀南翠竹`) & Jinjiang Reeds!
        // =====================================================================
        WorldRegionId::ChengduBrocade => {
            let (cx, cy, cz) = (-3_200.0f32, 3.20f32, 1_650.0f32);
            let excl = [
                ExclusionRect::new(-36.5, 36.5, -23.5, 24.5), // Shu-Stone Jiaozi Plaza & Silk Quarter
                ExclusionRect::new(-96.0, 96.0, 22.0, 48.0),  // Jinjiang River open water channel
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                7315,
                cx,
                cy,
                cz,
                84.0,
                920,
                340,
                &excl,
                &[[0.30, 0.60, 0.28], [0.40, 0.66, 0.32], [0.24, 0.52, 0.26]],
                &[[0.86, 0.52, 0.64], [0.90, 0.76, 0.36], [0.38, 0.72, 0.44]],
                (0.45, 1.05),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));

            // Jinjiang River (`濯锦江`) shoreline cattail reeds & lotus pads (outside piers!)
            let mut reeds = Vec::with_capacity(180);
            for i in 0..180usize {
                let north = i % 2 == 0;
                let lx = -62.0 + (i as f32 / 180.0) * 124.0;
                if north && ((lx + 17.0).abs() < 5.5 || (lx - 15.0).abs() < 5.5) {
                    continue;
                }
                let lz = if north { 23.2 } else { 46.8 };
                reeds.push(TuftInstance {
                    pos: Vec3::new(
                        cx + lx,
                        cy - 0.12,
                        cz + lz + hash01(i as u32 * 11) * 0.9 - 0.45,
                    ),
                    w: 0.96 + hash01(i as u32 * 17) * 0.54,
                    h: 0.78 + hash01(i as u32 * 23) * 0.72,
                    yaw: hash01(i as u32 * 31) * TAU,
                    color: [0.30, 0.58, 0.28, 1.0],
                });
            }
            spawn_batched_carpet(commands, meshes, reed_mat, &reeds, Some(target));

            // Hero Botaniq Jinjiang Lotus-Reed clusters along the river banks!
            for &(lx, lz, sc, yaw) in &[
                (-30.0, 23.4, 1.08f32, 0.5f32),
                (-4.0, 23.4, 1.05, 1.7),
                (28.0, 23.4, 1.10, 2.4),
                (-24.0, 46.6, 1.14, 0.9),
                (6.0, 46.6, 1.12, 2.1),
                (34.0, 46.6, 1.15, 1.3),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_lotus_reed_cluster,
                    cx + lx,
                    cy - 0.12,
                    cz + lz,
                    sc,
                    yaw,
                );
            }

            // Lush Sichuan Bamboo Forest (`望江翠竹`) encircling Jiaozi Hall & river banks!
            for &(lx, lz, sc, yaw) in &[
                (-42.0, -28.0, 1.24f32, 0.4f32),
                (-26.0, -30.0, 1.28, 1.2),
                (-10.0, -32.0, 1.30, 2.1),
                (10.0, -32.0, 1.30, 0.8),
                (26.0, -30.0, 1.26, 1.9),
                (42.0, -28.0, 1.24, 2.7),
                (-40.0, -8.0, 1.22, 0.5),
                (40.0, -8.0, 1.22, 1.6),
                (-40.0, 12.0, 1.20, 2.3),
                (40.0, 12.0, 1.20, 1.1),
                (-34.0, 52.0, 1.24, 0.7),
                (0.0, 54.0, 1.26, 1.8),
                (34.0, 52.0, 1.24, 2.9),
                (-54.0, -18.0, 1.32, 1.4),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_bamboo_grove,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            for &(lx, lz, sc, yaw) in &[
                (-38.0, -20.0, 1.18f32, 0.5f32),
                (38.0, -20.0, 1.22, 1.9),
                (-44.0, 18.0, 1.18, 2.4),
                (44.0, 18.0, 1.20, 0.8),
                (-20.0, 51.0, 1.22, 1.3),
                (22.0, 51.0, 1.22, 2.6),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_weeping_willow,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            for &(lx, lz, sc, yaw) in &[
                (-37.5, 16.0, 0.94f32, 0.4f32),
                (37.5, 16.0, 0.96, 1.8),
                (-37.5, -16.0, 0.92, 2.5),
                (37.5, -16.0, 0.90, 1.1),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_peony_shrub,
                    cx + lx,
                    cy,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }

        // =====================================================================
        // R16: `河西敦煌 · 鸣沙石窟` — Desert Saxaul Scrub + Lush Crescent Spring Oasis Reeds & Palms!
        // =====================================================================
        WorldRegionId::DunhuangMogao => {
            let (cx, cy, cz) = (-4_800.0f32, 6.40f32, -2_100.0f32);
            let excl = [
                ExclusionRect::new(-28.0, 20.0, -22.0, 26.0), // Silk Road Caravan Plaza
                ExclusionRect::new(10.0, 36.0, -6.0, 14.0),   // Crescent Spring Water
                ExclusionRect::new(-55.0, 55.0, -45.0, -16.0), // Mogao Sandstone Cliffs
            ];
            let (scrub, oasis_flora) = scatter_region_meadow_and_understory(
                7316,
                cx,
                cy,
                cz,
                76.0,
                560,
                180,
                &excl,
                &[[0.58, 0.52, 0.32], [0.48, 0.48, 0.28], [0.64, 0.56, 0.34]],
                &[[0.74, 0.62, 0.28], [0.46, 0.58, 0.30], [0.68, 0.52, 0.30]],
                (0.34, 0.78),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &scrub, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &oasis_flora, Some(target));

            // Lush Oasis Cattail Reed & Lotus Belt tightly hugging Crescent Spring (`月牙泉`)!
            let mut oasis_reeds = Vec::with_capacity(110);
            for i in 0..110usize {
                let ang = (i as f32 / 110.0) * TAU;
                let rx = 12.2 + hash01(i as u32 * 11) * 2.4;
                let rz = 9.0 + hash01(i as u32 * 17) * 2.0;
                oasis_reeds.push(TuftInstance {
                    pos: Vec3::new(
                        cx + 22.0 + ang.cos() * rx,
                        cy - 0.06,
                        cz + 4.0 + ang.sin() * rz,
                    ),
                    w: 0.92 + hash01(i as u32 * 23) * 0.52,
                    h: 0.72 + hash01(i as u32 * 29) * 0.68,
                    yaw: ang + 0.5,
                    color: [0.42, 0.62, 0.28, 1.0],
                });
            }
            spawn_batched_carpet(commands, meshes, reed_mat, &oasis_reeds, Some(target));

            // Hero Botaniq Oasis Reed-Lotus Clusters around Crescent Spring shoreline!
            for &(lx, lz, sc, yaw) in &[
                (11.5, 4.5, 1.05f32, 0.4f32),
                (14.5, -3.5, 1.08, 1.6),
                (29.5, -3.0, 1.12, 2.4),
                (32.0, 6.0, 1.10, 0.9),
                (22.5, 12.5, 1.06, 2.1),
                (14.5, 11.8, 1.04, 1.1),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_lotus_reed_cluster,
                    cx + lx,
                    cy - 0.06,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            // Golden oasis willow & hardy desert groves around Crescent Spring East bank
            for &(lx, lz, sc, yaw) in &[
                (35.0, 14.0, 1.08f32, 0.6f32),
                (38.0, -4.0, 1.12, 2.1),
                (-36.0, 16.0, 1.04, 1.2),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_weeping_willow,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }

        // =====================================================================
        // R17: `洛阳龙门 · 伊水石窟` — Imperial Peony Gardens, Riverside Willows, Bamboo & Yi River Reeds!
        // =====================================================================
        WorldRegionId::LuoyangLongmen => {
            let (cx, cy, cz) = (-1_450.0f32, 2.80f32, -1_600.0f32);
            let excl = [
                ExclusionRect::new(-34.5, 34.5, -26.5, 31.5), // Grotto plaza, Yi River & Peony court (keep flagstones spotless!)
                ExclusionRect::new(-70.0, 70.0, -5.8, 5.8),   // Yi River open water channel
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                7317,
                cx,
                cy,
                cz,
                82.0,
                880,
                380,
                &excl,
                &[[0.36, 0.60, 0.28], [0.46, 0.66, 0.30], [0.30, 0.54, 0.26]],
                &[[0.86, 0.36, 0.44], [0.90, 0.76, 0.36], [0.70, 0.38, 0.62]],
                (0.42, 0.96),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));

            // Yi River shoreline cattail reeds & lotus pads (outside central bridge span!)
            let mut reeds = Vec::with_capacity(170);
            for i in 0..170usize {
                let side = if i % 2 == 0 { -5.3 } else { 5.3 };
                let lx = -58.0 + (i as f32 / 170.0) * 116.0;
                if lx.abs() < 6.5 {
                    continue;
                }
                reeds.push(TuftInstance {
                    pos: Vec3::new(
                        cx + lx,
                        cy - 0.12,
                        cz + side + hash01(i as u32 * 7) * 0.9 - 0.45,
                    ),
                    w: 0.98 + hash01(i as u32 * 13) * 0.58,
                    h: 0.78 + hash01(i as u32 * 19) * 0.74,
                    yaw: hash01(i as u32 * 31) * TAU,
                    color: [0.34, 0.58, 0.28, 1.0],
                });
            }
            spawn_batched_carpet(commands, meshes, reed_mat, &reeds, Some(target));

            // Hero Botaniq Yi River Lotus-Reed Clusters
            for &(lx, lz, sc, yaw) in &[
                (-16.0, 5.2, 1.05f32, 0.5f32),
                (16.0, 5.2, 1.08, 1.9),
                (-28.0, -5.2, 1.12, 2.5),
                (28.0, -5.2, 1.14, 0.8),
                (-38.0, 5.4, 1.15, 1.2),
                (38.0, 5.4, 1.16, 2.7),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_lotus_reed_cluster,
                    cx + lx,
                    cy - 0.14,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            // Extra sculpted Luoyang Imperial Peony Shrubs on the grassy perimeter (strictly off flagstones & cart lane!)
            for &(lx, lz, sc, yaw) in &[
                (35.5, 18.5, 0.96f32, 0.4f32),
                (-35.5, 18.5, 0.96, 1.8),
                (35.5, -13.5, 0.92, 2.6),
                (-35.5, -13.5, 0.92, 1.0),
                (-10.5, -10.5, 0.86, 0.7),
                (10.5, -10.5, 0.88, 2.2),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_peony_shrub,
                    cx + lx,
                    cy,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            // Botaniq Weeping Willows & Bamboo Groves on outer river banks & hillsides (clear of central S avenue!)
            for &(lx, lz, sc, yaw) in &[
                (-32.0, 12.0, 1.18f32, 0.4f32),
                (32.0, 12.0, 1.20, 2.1),
                (-42.0, 24.0, 1.26, 1.3),
                (42.0, 24.0, 1.24, 2.8),
                (-34.0, -14.0, 1.22, 0.7),
                (34.0, -14.0, 1.22, 1.9),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_weeping_willow,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            for &(lx, lz, sc, yaw) in &[
                (-29.0, 28.0, 1.20f32, 0.6f32),
                (29.0, 28.0, 1.22, 1.7),
                (-46.0, -8.0, 1.26, 2.5),
                (46.0, -8.0, 1.26, 0.9),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_bamboo_grove,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }

        // =====================================================================
        // R18: `扬州二十四桥 · 漕运盐坊` — Lush Jiangnan Willow Embankments, Bamboo, Ferns & Canal Reeds!
        // =====================================================================
        WorldRegionId::YangzhouCanal => {
            let (cx, cy, cz) = (2_100.0f32, 1.20f32, 650.0f32);
            let excl = [
                ExclusionRect::new(-32.5, 32.5, -39.0, 39.0), // Grand Canal + West Promenade + East Wharf
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                7318,
                cx,
                cy,
                cz,
                82.0,
                940,
                380,
                &excl,
                &[[0.34, 0.62, 0.28], [0.44, 0.68, 0.30], [0.28, 0.54, 0.26]],
                &[[0.88, 0.56, 0.68], [0.88, 0.76, 0.34], [0.46, 0.74, 0.42]],
                (0.45, 1.02),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));

            // Lush Cattail Reeds & Floating Lotus Clusters hugging Grand Canal outer banks!
            let mut reeds = Vec::with_capacity(180);
            for i in 0..180usize {
                let side = if i % 2 == 0 { -8.6 } else { 8.6 };
                let lz = -37.0 + (i as f32 / 180.0) * 74.0;
                // Keep Twenty-Four Bridge (`z+4.5`) & Pound-Lock (`z-14.5`) arches clear!
                if (lz - 4.5).abs() < 4.0 || (lz + 14.5).abs() < 4.5 {
                    continue;
                }
                reeds.push(TuftInstance {
                    pos: Vec3::new(
                        cx + side + hash01(i as u32 * 9) * 0.5 - 0.25,
                        cy - 0.12,
                        cz + lz,
                    ),
                    w: 0.92 + hash01(i as u32 * 13) * 0.48,
                    h: 0.72 + hash01(i as u32 * 17) * 0.66,
                    yaw: hash01(i as u32 * 29) * TAU,
                    color: [0.30, 0.58, 0.30, 1.0],
                });
            }
            spawn_batched_carpet(commands, meshes, reed_mat, &reeds, Some(target));

            // Hero Botaniq Lotus-Reed clusters right beside Yangzhou's Twenty-Four Bridge & Pound-Lock!
            for &(lx, lz, sc, yaw) in &[
                (-8.4, 12.0, 1.05f32, 0.4f32),
                (8.4, 12.0, 1.08, 1.8),
                (-8.4, -3.5, 1.04, 2.5),
                (8.4, -3.5, 1.06, 0.9),
                (-8.4, 26.5, 1.12, 1.3),
                (8.4, 26.5, 1.10, 2.7),
                (-8.4, -26.5, 1.12, 0.6),
                (8.4, -26.5, 1.10, 2.0),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_lotus_reed_cluster,
                    cx + lx,
                    cy - 0.12,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            // Dense Botaniq Weeping Willow & Emerald Bamboo Groves framing BOTH embankments & North/South horizon!
            for &(lx, lz, sc, yaw) in &[
                (-35.0, -24.0, 1.24f32, 0.4f32),
                (-37.0, 0.0, 1.20, 1.6),
                (-35.0, 24.0, 1.22, 2.8),
                (35.0, -24.0, 1.22, 0.9),
                (37.0, 0.0, 1.26, 2.1),
                (35.0, 24.0, 1.20, 1.3),
                (-22.0, -45.0, 1.28, 0.7),
                (22.0, -45.0, 1.28, 2.4),
                (-24.0, 45.0, 1.26, 1.9),
                (24.0, 45.0, 1.26, 0.3),
                (-54.0, -14.0, 1.34, 1.1),
                (54.0, -14.0, 1.34, 2.6),
                (-54.0, 16.0, 1.32, 0.5),
                (54.0, 16.0, 1.32, 2.0),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_weeping_willow,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            for &(lx, lz, sc, yaw) in &[
                (-42.0, -34.0, 1.22f32, 0.5f32),
                (-44.0, 12.0, 1.24, 1.8),
                (42.0, -34.0, 1.22, 2.3),
                (44.0, 12.0, 1.24, 0.7),
                (-34.0, 38.0, 1.20, 1.5),
                (34.0, 38.0, 1.20, 2.9),
                (-44.0, -10.0, 1.18, 0.2),
                (44.0, -10.0, 1.18, 1.6),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_bamboo_grove,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            // Sculpted Jiangnan Peony & Garden Shrubs lining the stone promenade borders
            for &(lx, lz, sc, yaw) in &[
                (-29.0, 16.0, 0.92f32, 0.4f32),
                (-29.0, -8.0, 0.90, 1.9),
                (29.0, 16.0, 0.94, 2.5),
                (29.0, -8.0, 0.92, 0.8),
                (-24.0, 34.0, 0.96, 1.3),
                (24.0, 34.0, 0.96, 2.7),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_peony_shrub,
                    cx + lx,
                    cy,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }

        // =====================================================================
        // R19: `燕云雄关 · 居庸烽燧` — Windswept Northern Steppe Feather-Grass & Mountain Pines!
        // =====================================================================
        WorldRegionId::YanyunPass => {
            let (cx, cy, cz) = (-650.0f32, 9.80f32, -3_900.0f32);
            let excl = [
                ExclusionRect::new(-30.0, 30.0, -19.0, 27.0), // Garrison slate plaza + Great Wall
                ExclusionRect::new(-5.5, 5.5, -36.0, 36.0),   // Imperial Military Post-Road
            ];
            let (steppe, alpine_fl) = scatter_region_meadow_and_understory(
                7319,
                cx,
                cy,
                cz,
                78.0,
                840,
                260,
                &excl,
                &[[0.58, 0.54, 0.32], [0.46, 0.50, 0.28], [0.64, 0.58, 0.34]],
                &[[0.76, 0.64, 0.30], [0.48, 0.56, 0.32], [0.74, 0.46, 0.38]],
                (0.38, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &steppe, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &alpine_fl, Some(target));

            // Windswept Botaniq Mountain Pines framing the Great Wall ridge & watchtower flanks!
            for &(lx, lz, sc, yaw) in &[
                (-38.0, -24.0, 1.24f32, 0.4f32),
                (38.0, -24.0, 1.26, 2.2),
                (-46.0, -4.0, 1.20, 1.5),
                (46.0, -4.0, 1.22, 2.8),
                (-36.0, 30.0, 1.18, 0.8),
                (36.0, 30.0, 1.18, 1.9),
                (-22.0, -34.0, 1.30, 0.3),
                (22.0, -34.0, 1.30, 2.5),
                (-54.0, 16.0, 1.26, 1.1),
                (54.0, 16.0, 1.26, 2.9),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_taishan_pine,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }

        // =====================================================================
        // R20: `广州番坊 · 南海波斯市` — Subtropical Aerial-Root Lingnan Banyans, Bamboo & Tropical Flora!
        // =====================================================================
        WorldRegionId::GuangzhouFanfang => {
            let (cx, cy, cz) = (1_600.0f32, 0.80f32, 4_600.0f32);
            let excl = [
                ExclusionRect::new(-32.0, 34.0, -22.0, 4.0), // Fanfang Bazaar Quay & Guangta Plaza
                ExclusionRect::new(-85.0, 85.0, 3.5, 58.0),  // Pearl River Harbor Water
            ];
            let (grass, tropical) = scatter_region_meadow_and_understory(
                7320,
                cx,
                cy,
                cz,
                82.0,
                860,
                360,
                &excl,
                &[[0.26, 0.58, 0.28], [0.34, 0.64, 0.30], [0.22, 0.50, 0.26]],
                &[[0.88, 0.32, 0.30], [0.92, 0.68, 0.26], [0.32, 0.72, 0.42]],
                (0.48, 1.12),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &tropical, Some(target));

            // Lush Subtropical Pearl River East/West Shoreline Reeds & Lotus Clusters!
            let mut shore_reeds = Vec::with_capacity(140);
            for i in 0..140usize {
                let lx = if i < 70 {
                    -72.0 + (i as f32 / 70.0) * 38.0
                } else {
                    36.0 + ((i - 70) as f32 / 70.0) * 38.0
                };
                shore_reeds.push(TuftInstance {
                    pos: Vec3::new(cx + lx, cy - 0.08, cz + 4.2 + hash01(i as u32 * 13) * 1.4),
                    w: 1.05 + hash01(i as u32 * 17) * 0.55,
                    h: 0.85 + hash01(i as u32 * 23) * 0.72,
                    yaw: hash01(i as u32 * 31) * TAU,
                    color: [0.28, 0.58, 0.30, 1.0],
                });
            }
            spawn_batched_carpet(commands, meshes, reed_mat, &shore_reeds, Some(target));

            // Hero Botaniq Aerial-Root Lingnan Banyans (`岭南古榕`) framing the Fanfang Harbor Backdrop!
            for &(lx, lz, sc, yaw) in &[
                (-38.0, -14.0, 1.24f32, 0.4f32),
                (-34.0, -28.0, 1.32, 1.7),
                (-8.0, -32.0, 1.36, 2.5),
                (16.0, -30.0, 1.34, 0.9),
                (38.0, -18.0, 1.26, 2.1),
                (42.0, -2.0, 1.20, 1.2),
                (-46.0, -2.0, 1.22, 2.8),
                (-22.0, -46.0, 1.42, 0.6),
                (6.0, -48.0, 1.44, 1.8),
                (34.0, -44.0, 1.38, 2.9),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_lingnan_banyan,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            // Subtropical Bamboo Groves, Tropical Hibiscus/Peony Shrubs & Shoreline Lotus-Reeds!
            for &(lx, lz, sc, yaw) in &[
                (-28.0, -25.0, 1.22f32, 0.5f32),
                (28.0, -25.0, 1.24, 1.9),
                (44.0, -28.0, 1.28, 2.6),
                (-48.0, -26.0, 1.26, 1.1),
                (2.0, -34.0, 1.22, 0.8),
                (-16.0, -34.0, 1.20, 2.2),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_bamboo_grove,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            for &(lx, lz, sc, yaw) in &[
                (-26.0, -9.0, 0.94f32, 0.4f32),
                (27.0, -10.0, 0.96, 1.7),
                (-10.0, -21.0, 0.92, 2.4),
                (18.0, -21.0, 0.94, 0.9),
                (33.0, 1.0, 0.90, 2.1),
                (-31.0, 1.0, 0.90, 1.2),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_peony_shrub,
                    cx + lx,
                    cy,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            for &(lx, lz, sc, yaw) in &[
                (-38.0, 5.2, 1.14f32, 0.6f32),
                (-52.0, 5.5, 1.18, 2.0),
                (38.0, 5.2, 1.14, 1.3),
                (52.0, 5.5, 1.18, 2.7),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_lotus_reed_cluster,
                    cx + lx,
                    cy - 0.10,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }

        // =====================================================================
        // R21: `东岳泰山 · 十八盘南天门` — Iconic Windswept Taishan Greeting Pines (`迎客松`) & Alpine Flora!
        // =====================================================================
        WorldRegionId::TaishanAscent => {
            let (cx, cy, cz) = (3_400.0f32, 18.50f32, -1_500.0f32);
            let excl = [
                ExclusionRect::new(-32.5, 32.5, -36.5, -2.0), // Upper Tianjie Summit & Fengshan Terrace
                ExclusionRect::new(-28.5, 28.5, -2.0, 30.5), // South Pilgrim Forecourt & Eighteen Bends (spotless flagstones!)
            ];
            let (alpine_grass, alpine_flowers) = scatter_region_meadow_and_understory(
                7321,
                cx,
                cy,
                cz,
                78.0,
                840,
                320,
                &excl,
                &[[0.34, 0.52, 0.28], [0.42, 0.56, 0.30], [0.28, 0.46, 0.26]],
                &[[0.86, 0.46, 0.56], [0.88, 0.74, 0.34], [0.44, 0.64, 0.36]],
                (0.38, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &alpine_grass, Some(target));
            spawn_batched_carpet(
                commands,
                meshes,
                understory_mat,
                &alpine_flowers,
                Some(target),
            );

            // Iconic Windswept Botaniq Taishan Greeting Pines (`泰山迎客苍松`) clinging to summit crags & ridges!
            for &(lx, lz, sc, yaw) in &[
                (-19.0, 8.0, 1.16f32, 0.4f32),
                (19.0, 8.0, 1.16, 2.7),
                (-34.0, -14.0, 1.28, 1.1),
                (34.0, -14.0, 1.28, 2.1),
                (-36.0, -34.0, 1.34, 0.6),
                (36.0, -34.0, 1.34, 2.5),
                (-16.0, -40.0, 1.36, 1.5),
                (18.0, -40.0, 1.36, 2.9),
                (-32.0, 24.0, 1.22, 0.8),
                (32.0, 24.0, 1.22, 2.2),
                (-48.0, 4.0, 1.30, 1.3),
                (48.0, 4.0, 1.30, 2.8),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_taishan_pine,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            // Alpine rhododendron / cliff peony shrubs & summit bamboo accent groves (strictly on mountain soil/crags!)
            for &(lx, lz, sc, yaw) in &[
                (-29.5, 14.5, 0.92f32, 0.4f32),
                (29.5, 14.5, 0.92, 1.9),
                (-33.5, -20.0, 0.94, 2.4),
                (33.5, -20.0, 0.94, 0.9),
                (-16.0, -37.5, 0.90, 1.5),
                (16.0, -37.5, 0.90, 2.8),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_peony_shrub,
                    cx + lx,
                    cy,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            for &(lx, lz, sc, yaw) in &[
                (-38.0, 16.0, 1.12f32, 0.5f32),
                (38.0, 16.0, 1.12, 2.1),
                (-28.0, -38.0, 1.18, 1.4),
                (28.0, -38.0, 1.18, 2.6),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_bamboo_grove,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }
        // R22: `南岳衡山 · 岳麓书院` — Hunan Bamboo Groves, Peony Courtyard Borders & Scholar Pines!
        WorldRegionId::HengshanYuelu => {
            let (cx, cy, cz) = (-400.0f32, 11.40f32, 3_500.0f32);
            let excl = [ExclusionRect::new(-28.0, 28.0, -30.0, 26.0)];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9122,
                cx,
                cy,
                cz,
                74.0,
                760,
                280,
                &excl,
                &[[0.36, 0.54, 0.28], [0.46, 0.50, 0.26], [0.30, 0.48, 0.26]],
                &[[0.84, 0.36, 0.24], [0.88, 0.64, 0.26], [0.42, 0.62, 0.34]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
            for &(lx, lz, sc, yaw) in &[
                (-28.0f32, 16.0f32, 1.18f32, 0.4f32),
                (28.0, 16.0, 1.18, 2.2),
                (-30.0, -14.0, 1.24, 1.1),
                (30.0, -14.0, 1.24, 2.6),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_bamboo_grove,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            for &(lx, lz, sc, yaw) in &[
                (-11.5f32, 8.2f32, 0.92f32, 0.5f32),
                (11.5, 8.2, 0.92, 1.8),
                (-12.5, -5.5, 0.96, 2.5),
                (12.5, -5.5, 0.96, 0.9),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_peony_shrub,
                    cx + lx,
                    cy,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }
        // R23: `剑门雄关 · 蜀道天梯` — Cliffside Shu Pines & Rocky Pass Bamboo!
        WorldRegionId::JianmenPass => {
            let (cx, cy, cz) = (-3_600.0f32, 14.80f32, -200.0f32);
            let excl = [ExclusionRect::new(-22.0, 22.0, -38.0, 38.0)];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9123,
                cx,
                cy,
                cz,
                74.0,
                680,
                220,
                &excl,
                &[[0.32, 0.48, 0.28], [0.40, 0.52, 0.28], [0.28, 0.44, 0.25]],
                &[[0.82, 0.68, 0.34], [0.74, 0.44, 0.32], [0.40, 0.58, 0.34]],
                (0.38, 0.86),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
            for &(lx, lz, sc, yaw) in &[
                (-18.5f32, 12.0f32, 1.20f32, 0.6f32),
                (18.5, 12.0, 1.20, 2.4),
                (-19.0, -18.0, 1.26, 1.3),
                (19.0, -18.0, 1.26, 2.8),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_taishan_pine,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }
        // R24: `白帝孤城 · 瞿塘夔门` — Yangtze Gorge Bamboo, Willows & Riverside Reeds!
        WorldRegionId::BaidiThreeGorges => {
            let (cx, cy, cz) = (-1_850.0f32, 6.20f32, 2_650.0f32);
            let excl = [
                ExclusionRect::new(-30.0, 30.0, -28.0, 14.0), // Baidi Stone Quay & Temple
                ExclusionRect::new(-76.0, 76.0, 10.0, 72.0),  // Yangtze Qutang Gorge River Water
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9124,
                cx,
                cy,
                cz,
                76.0,
                700,
                240,
                &excl,
                &[[0.34, 0.54, 0.30], [0.42, 0.58, 0.32], [0.28, 0.48, 0.28]],
                &[[0.88, 0.54, 0.58], [0.86, 0.74, 0.36], [0.40, 0.62, 0.38]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
            for &(lx, lz, sc, yaw) in &[
                (-28.0f32, 4.0f32, 1.18f32, 0.5f32),
                (28.0, 4.0, 1.18, 2.3),
                (-26.0, -18.0, 1.22, 1.2),
                (26.0, -18.0, 1.22, 2.7),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_bamboo_grove,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            for &(lx, lz, sc, yaw) in &[
                (-22.0f32, 14.0f32, 1.04f32, 0.4f32),
                (22.0, 14.0, 1.04, 2.1),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_lotus_reed_cluster,
                    cx + lx,
                    cy + 0.06,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }
        // R25: `Jingdezhen Imperial Kilns · 景德镇御窑` — Chang River Bamboo, Willows & Shoreline Reeds!
        WorldRegionId::JingdezhenKiln => {
            let (cx, cy, cz) = (3_600.0f32, 4.60f32, 2_400.0f32);
            let excl = [
                ExclusionRect::new(-38.0, 38.0, -30.0, 24.5), // Kiln courtyard & quay
                ExclusionRect::new(-80.0, 80.0, 22.5, 80.0),  // Chang River water
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9425,
                cx,
                cy,
                cz,
                76.0,
                700,
                240,
                &excl,
                &[[0.34, 0.56, 0.30], [0.42, 0.60, 0.32], [0.28, 0.48, 0.28]],
                &[[0.86, 0.58, 0.62], [0.88, 0.76, 0.38], [0.42, 0.66, 0.38]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
            for &(lx, lz, sc, yaw) in &[
                (-28.0f32, 8.0f32, 1.18f32, 0.5f32),
                (28.0, 8.0, 1.18, 2.3),
                (-26.0, -18.0, 1.22, 1.1),
                (26.0, -18.0, 1.22, 2.6),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_bamboo_grove,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            for &(lx, lz, sc, yaw) in &[
                (-24.0f32, 25.0f32, 1.04f32, 0.4f32),
                (24.0, 25.0, 1.04, 2.1),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_lotus_reed_cluster,
                    cx + lx,
                    cy + 0.06,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }
        // R26: `Wuchang Yellow Crane Tower · 武昌黄鹤楼` — Snake Hill Pines, Yangtze Willows & Reeds!
        WorldRegionId::WuchangYellowCrane => {
            let (cx, cy, cz) = (-400.0f32, 8.40f32, 1_750.0f32);
            let excl = [
                ExclusionRect::new(-39.0, 39.0, -30.0, 17.0), // Yellow Crane terrace & seawall
                ExclusionRect::new(-80.0, 80.0, 15.0, 80.0),  // Yangtze-Han confluence water
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9426,
                cx,
                cy,
                cz,
                76.0,
                700,
                240,
                &excl,
                &[[0.34, 0.54, 0.30], [0.44, 0.58, 0.32], [0.28, 0.48, 0.26]],
                &[[0.88, 0.64, 0.30], [0.84, 0.46, 0.52], [0.40, 0.62, 0.36]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
            for &(lx, lz, sc, yaw) in &[
                (-28.0f32, 4.0f32, 1.18f32, 0.4f32),
                (28.0, 4.0, 1.18, 2.2),
                (-24.0, -22.0, 1.24, 1.0),
                (24.0, -22.0, 1.24, 2.5),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_bamboo_grove,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            for &(lx, lz, sc, yaw) in &[
                (-24.0f32, 17.5f32, 1.04f32, 0.6f32),
                (24.0, 17.5, 1.04, 2.0),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_lotus_reed_cluster,
                    cx + lx,
                    cy + 0.06,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }
        // R27: `Lushan White Deer Academy · 庐山白鹿洞` — Cloud-Mist Pines, Bamboo Sanctuary & Peony Borders!
        WorldRegionId::LushanWhiteDeer => {
            let (cx, cy, cz) = (3_400.0f32, 12.60f32, 4_200.0f32);
            let excl = [ExclusionRect::new(-35.0, 35.0, -32.0, 32.0)];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9427,
                cx,
                cy,
                cz,
                76.0,
                760,
                280,
                &excl,
                &[[0.32, 0.52, 0.28], [0.42, 0.54, 0.28], [0.28, 0.46, 0.26]],
                &[[0.84, 0.42, 0.30], [0.88, 0.68, 0.32], [0.42, 0.64, 0.36]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
            for &(lx, lz, sc, yaw) in &[
                (-28.0f32, 12.0f32, 1.20f32, 0.5f32),
                (28.0, 12.0, 1.20, 2.2),
                (-28.0, -14.0, 1.24, 1.1),
                (28.0, -14.0, 1.24, 2.6),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_taishan_pine,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            for &(lx, lz, sc, yaw) in &[
                (-12.0f32, 8.5f32, 0.92f32, 0.5f32),
                (12.0, 8.5, 0.92, 1.8),
                (-12.5, -6.0, 0.96, 2.5),
                (12.5, -6.0, 0.96, 0.9),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_peony_shrub,
                    cx + lx,
                    cy,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }
        // R28: `Bianhe Grand Canal Lock · 汴河运河大闸` — Canal Reeds, Bank Meadows & Willows!
        WorldRegionId::BianheCanalLock => {
            let (cx, cy, cz) = (1_450.0f32, 2.40f32, -1_600.0f32);
            let excl = [
                ExclusionRect::new(-78.0, 78.0, -78.0, -9.5),
                ExclusionRect::new(-40.0, 40.0, -12.0, 34.0),
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9628,
                cx,
                cy,
                cz,
                76.0,
                680,
                220,
                &excl,
                &[[0.36, 0.54, 0.30], [0.46, 0.58, 0.32], [0.30, 0.48, 0.26]],
                &[[0.88, 0.68, 0.30], [0.82, 0.48, 0.46], [0.40, 0.62, 0.36]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
            for &(lx, lz, sc, yaw) in &[
                (-24.0f32, -13.0f32, 1.06f32, 0.5f32),
                (24.0, -13.0, 1.06, 2.1),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_lotus_reed_cluster,
                    cx + lx,
                    cy + 0.06,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            for &(lx, lz, sc, yaw) in &[
                (-28.0f32, 14.0f32, 1.18f32, 0.4f32),
                (28.0, 14.0, 1.18, 2.2),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_bamboo_grove,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }
        // R29: `Cangzhou Imperial Salt Granary · 沧州御河盐仓` — River Reeds, Coastal Pines & Salt Meadows!
        WorldRegionId::CangzhouSaltGranary => {
            let (cx, cy, cz) = (1_550.0f32, 3.20f32, -3_750.0f32);
            let excl = [
                ExclusionRect::new(-78.0, 78.0, -78.0, -10.5),
                ExclusionRect::new(-40.0, 40.0, -12.0, 34.0),
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9629,
                cx,
                cy,
                cz,
                76.0,
                680,
                220,
                &excl,
                &[[0.38, 0.54, 0.30], [0.48, 0.56, 0.32], [0.32, 0.48, 0.28]],
                &[[0.86, 0.66, 0.32], [0.80, 0.52, 0.42], [0.42, 0.60, 0.36]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
            for &(lx, lz, sc, yaw) in &[
                (-24.0f32, -14.0f32, 1.04f32, 0.6f32),
                (24.0, -14.0, 1.04, 2.0),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_lotus_reed_cluster,
                    cx + lx,
                    cy + 0.06,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            for &(lx, lz, sc, yaw) in &[
                (-28.0f32, 14.0f32, 1.20f32, 0.5f32),
                (28.0, 14.0, 1.20, 2.3),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_taishan_pine,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }
        // R30: `Luzhou Tea-Horse Imperial Post · 庐州茶马驿城` — Huainan Tea Hills, Pines & Peony Borders!
        WorldRegionId::LuzhouTeaPost => {
            let (cx, cy, cz) = (4_100.0f32, 5.40f32, 500.0f32);
            let excl = [ExclusionRect::new(-38.0, 38.0, -32.0, 32.0)];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9630,
                cx,
                cy,
                cz,
                76.0,
                740,
                260,
                &excl,
                &[[0.34, 0.54, 0.28], [0.44, 0.56, 0.30], [0.28, 0.48, 0.26]],
                &[[0.86, 0.44, 0.32], [0.88, 0.68, 0.30], [0.42, 0.64, 0.36]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
            for &(lx, lz, sc, yaw) in &[
                (-28.0f32, 12.0f32, 1.20f32, 0.5f32),
                (28.0, 12.0, 1.20, 2.2),
                (-28.0, -14.0, 1.24, 1.1),
                (28.0, -14.0, 1.24, 2.6),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_taishan_pine,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            for &(lx, lz, sc, yaw) in &[
                (-12.0f32, 8.5f32, 0.92f32, 0.5f32),
                (12.0, 8.5, 0.92, 1.8),
                (-12.5, -6.5, 0.96, 2.5),
                (12.5, -6.5, 0.96, 0.9),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_peony_shrub,
                    cx + lx,
                    cy,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }
        // R31: `Zigong Zhuotong Bamboo Salt Well · 自贡卓筒盐井` — Dense Sichuan Bamboo Canyon & Valley Pines!
        WorldRegionId::ZigongSaltWell => {
            let (cx, cy, cz) = (-3_400.0f32, 7.60f32, 3_600.0f32);
            let excl = [ExclusionRect::new(-38.0, 38.0, -32.0, 32.0)];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9631,
                cx,
                cy,
                cz,
                76.0,
                760,
                260,
                &excl,
                &[[0.30, 0.52, 0.28], [0.40, 0.56, 0.30], [0.26, 0.46, 0.24]],
                &[[0.84, 0.64, 0.32], [0.78, 0.46, 0.48], [0.38, 0.62, 0.34]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
            for &(lx, lz, sc, yaw) in &[
                (-26.0f32, 10.0f32, 1.26f32, 0.4f32),
                (26.0, 10.0, 1.26, 2.1),
                (-26.0, -14.0, 1.30, 1.0),
                (26.0, -14.0, 1.30, 2.5),
                (-16.0, -24.0, 1.24, 0.8),
                (16.0, -24.0, 1.24, 1.9),
            ] {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_bamboo_grove,
                    cx + lx,
                    cy - 0.04,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
            for &(lx, lz, sc, yaw) in &[(-12.5f32, 8.5f32, 0.92f32, 0.6f32), (12.5, 8.5, 0.92, 1.9)]
            {
                spawn_glb(
                    commands,
                    &tex.glb_m73_botaniq_peony_shrub,
                    cx + lx,
                    cy,
                    cz + lz,
                    sc,
                    yaw,
                );
            }
        }
        _ => {}
    }
}

/// Core Hub (`清河镇 · 虹桥 · 栖霞书院`) Botaniq Enrichment — adds dense meadow grass, canal reeds,
/// lotus pond blooms, weeping willows, bamboo groves & sculpted peony gardens at startup!
pub fn spawn_core_hub_botaniq_enrichment(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    wind_materials: &mut Assets<BotaniqWindMaterial>,
    tex: &ProceduralTextures,
) {
    let meadow_mat = wind_materials.add(BotaniqWindMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(tex.prairie_understory.diffuse.clone()),
            occlusion_texture: Some(tex.prairie_understory.arm.clone()),
            perceptual_roughness: 0.84,
            diffuse_transmission: 0.42,
            alpha_mode: AlphaMode::Mask(0.34),
            double_sided: true,
            cull_mode: None,
            ..default()
        },
        extension: BotaniqWindExt {
            wind_cfg: BotaniqWindParams {
                wind_params: Vec4::new(0.0, 0.30, 0.84, 0.54),
                season_params: Vec4::new(0.0, 0.0, 1.00, 0.15),
            },
        },
    });
    let flower_mat = wind_materials.add(BotaniqWindMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(tex.birch_spray.diffuse.clone()),
            occlusion_texture: Some(tex.birch_spray.arm.clone()),
            perceptual_roughness: 0.78,
            diffuse_transmission: 0.42,
            alpha_mode: AlphaMode::Mask(0.34),
            double_sided: true,
            cull_mode: None,
            ..default()
        },
        extension: BotaniqWindExt {
            wind_cfg: BotaniqWindParams {
                wind_params: Vec4::new(0.0, 0.30, 0.84, 0.54),
                season_params: Vec4::new(0.0, 0.0, 0.85, 0.92),
            },
        },
    });

    // Exclude Qinghe central paved plaza, buildings, Grand Canal (`z 11..20`), and Qixia Pond
    let excl = [
        ExclusionRect::new(-38.0, 38.0, -24.0, 44.0), // Core Qinghe town & Qixia courtyard
        ExclusionRect::new(-85.0, 85.0, 10.5, 21.0),  // Grand Canal shipping corridor
        ExclusionRect::new(-8.0, 8.0, -68.0, 72.0),   // Main N-S imperial post-road
    ];
    let (grass, flowers) = scatter_region_meadow_and_understory(
        7300,
        0.0,
        0.0,
        0.0,
        74.0,
        820,
        300,
        &excl,
        &[[0.36, 0.62, 0.28], [0.46, 0.68, 0.30], [0.28, 0.54, 0.26]],
        &[[0.88, 0.58, 0.66], [0.90, 0.78, 0.36], [0.46, 0.74, 0.42]],
        (0.42, 0.96),
    );
    spawn_batched_carpet(commands, meshes, meadow_mat, &grass, None);
    spawn_batched_carpet(commands, meshes, flower_mat, &flowers, None);

    // Qinghe Canal & Qixia Lotus Pond Botaniq Hero Lotus-Reed Clusters!
    for &(x, y, z, sc, yaw) in &[
        (-16.5, -0.20, 13.0, 0.95f32, 0.4f32),
        (-28.0, -0.20, 18.6, 1.02, 1.7),
        (16.5, -0.20, 13.0, 0.95, 2.5),
        (28.0, -0.20, 18.6, 1.02, 0.9),
        (-42.0, -0.20, 13.2, 1.08, 1.3),
        (42.0, -0.20, 13.2, 1.08, 2.8),
        (15.2, 0.02, 31.2, 0.82, 0.6), // Qixia Scholar Garden Lotus Pond!
        (23.2, 0.02, 36.8, 0.85, 2.1),
        (22.8, 0.02, 30.8, 0.80, 1.4),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m73_botaniq_lotus_reed_cluster.clone()),
            Transform::from_xyz(x, y, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(sc)),
        ));
    }

    // Qinghe Canal Weeping Willows, Qixia Bamboo Groves & Sculpted Garden Peony Shrubs!
    for &(x, z, sc, yaw) in &[
        (-36.0, 10.2, 1.12f32, 0.5f32),
        (36.0, 10.2, 1.14, 2.1),
        (-46.0, 21.8, 1.18, 1.3),
        (46.0, 21.8, 1.16, 2.8),
        (-52.0, -12.0, 1.22, 0.8),
        (52.0, -12.0, 1.22, 1.9),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            BotaniqWindTree {
                base_yaw: yaw,
                sway_amp: 0.026,
                phase: x * 0.17 + z * 0.13,
            },
            WorldAssetRoot(tex.glb_m73_botaniq_weeping_willow.clone()),
            Transform::from_xyz(x, -0.04, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(sc)),
        ));
    }
    for &(x, z, sc, yaw) in &[
        (32.5, 34.0, 1.14f32, 0.6f32),
        (32.5, 42.5, 1.18, 1.9),
        (-42.0, -26.0, 1.20, 2.5),
        (-48.0, -16.0, 1.18, 0.9),
        (48.0, 32.0, 1.22, 1.4),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            BotaniqWindTree {
                base_yaw: yaw,
                sway_amp: 0.036,
                phase: x * 0.19 + z * 0.11,
            },
            WorldAssetRoot(tex.glb_m73_botaniq_bamboo_grove.clone()),
            Transform::from_xyz(x, -0.04, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(sc)),
        ));
    }
    for &(x, z, sc, yaw) in &[
        (13.5, 28.5, 0.88f32, 0.4f32),
        (25.5, 28.5, 0.88, 1.8),
        (13.5, 40.5, 0.90, 2.6),
        (25.5, 40.5, 0.90, 0.9),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m73_botaniq_peony_shrub.clone()),
            Transform::from_xyz(x, 0.0, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(sc)),
        ));
    }
}

/// M74 Live Wind Gust & Four-Season Botanical Synchronizer:
/// Updates all `BotaniqWindMaterial` GPU uniforms (wind gusts, season tint, rain sheen) AND
/// smoothly tilts `BotaniqWindTree` canopies around their root pivot in unison with `WeatherRegime`.
pub fn sync_botaniq_wind_and_seasons(
    sim_res: Res<SimRes>,
    mut wind_materials: ResMut<Assets<BotaniqWindMaterial>>,
    mut tree_q: Query<(&BotaniqWindTree, &mut Transform)>,
) {
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    let season_u8 = if sim.festivals.manual_override_ticks > 0 {
        sim.festivals.active as u8
    } else {
        jianghu_sim::weather::SongSeason::from_day(sim.day_count) as u8
    };
    let season_f = f32::from(season_u8);
    let (wind_str, wetness, wdir_x, wdir_z) = match sim.weather.regime {
        jianghu_sim::WeatherRegime::ClearSunlit => (0.30f32, 0.0f32, 0.84f32, 0.54f32),
        jianghu_sim::WeatherRegime::GoldenAfterglow => (0.36, 0.0, 0.78, 0.62),
        jianghu_sim::WeatherRegime::MountainMist => (0.48, 0.25, 0.65, 0.76),
        jianghu_sim::WeatherRegime::AlpineSnow => (0.58, 0.18, -0.70, 0.71),
        jianghu_sim::WeatherRegime::JiangnanRain => (0.82, 0.80, 0.88, 0.47),
        jianghu_sim::WeatherRegime::MonsoonSquall => (1.32, 0.96, 0.94, -0.34),
    };

    for (_, mat) in wind_materials.iter_mut() {
        mat.extension.wind_cfg.wind_params = Vec4::new(t, wind_str, wdir_x, wdir_z);
        mat.extension.wind_cfg.season_params.x = season_f;
        mat.extension.wind_cfg.season_params.y = wetness;
    }

    // Gentle root-pivoted canopy breathing on tall Botaniq hero trees & bamboo groves!
    for (tree, mut tf) in &mut tree_q {
        let gust = (t * (1.25 + wind_str * 0.65) + tree.phase).sin() * 0.72
            + (t * 2.75 + tree.phase * 1.9).cos() * 0.28;
        let lean = (0.28 + 0.72 * gust) * tree.sway_amp * wind_str;
        let pitch = lean * wdir_z;
        let roll = -lean * wdir_x;
        tf.rotation = Quat::from_rotation_y(tree.base_yaw)
            * Quat::from_euler(EulerRot::XYZ, pitch, 0.0, roll);
    }
}
