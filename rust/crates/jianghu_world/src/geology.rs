//! Real-geomorphology deterministic heightfield, erosion, hydrology, and biome ecology engine.
//!
//! Models Region 8 (`祁连大漠 · 沧浪雪峰`, `x: 112..240 m, z: -162..-34 m`) using physical
//! landscape-evolution principles:
//! 1. **Tectonic uplift + ridged multifractal alpine peaks** with horizontal sedimentary strata.
//! 2. **Stream Power Law hydraulic incision** ($E = K A^{0.45} S^{0.95}$) via exact D8 flow
//!    accumulation and topological high-to-low sediment transport/alluvial deposition.
//! 3. **Thermal weathering / talus slumping** respecting material angles of repose (`32°` sand,
//!    `34°` scree talus, `52°` stratified cliff bedrock).
//! 4. **Aeolian geomorphology**: asymmetric wind-sculpted barchan/transverse sand dunes (`~11°`
//!    stoss, `~31°` slip face), fluted red-sandstone yardangs (`雅丹`), and a groundwater-fed
//!    crescent desert oasis (`月牙泉`).
//! 5. **Elevational, slope, aspect, and Topographic Wetness Index (`TWI`) biome zonation** with
//!    quantitative ecology coverage and Shannon-Wiener diversity metrics ($H'$).

use crate::settlement::{GroundCoverDef, GroundCoverKind, RockDef, TreeDef, TreeKind};
use jianghu_core::RngStream;
use serde::{Deserialize, Serialize};

/// Grid dimension (`129 × 129` vertices = `128 m × 128 m` at `1.0 m` geological sampling).
pub const GEO_GRID_N: usize = 129;
pub const GEO_CELL_M: f32 = 1.0;
pub const GEO_MIN_X_M: f32 = 112.0;
pub const GEO_MIN_Z_M: f32 = -162.0;
pub const GEO_MAX_X_M: f32 = GEO_MIN_X_M + (GEO_GRID_N - 1) as f32 * GEO_CELL_M; // 240.0 m
pub const GEO_MAX_Z_M: f32 = GEO_MIN_Z_M + (GEO_GRID_N - 1) as f32 * GEO_CELL_M; // -34.0 m
pub const GEO_RIVER_WATER_Y_M: f32 = 1.45;
pub const GEO_OASIS_WATER_Y_M: f32 = 0.88;
pub const GEO_OASIS_CX_M: f32 = 194.0;
pub const GEO_OASIS_CZ_M: f32 = -58.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum GeoBiome {
    RiverChannel = 0,
    RiparianBank = 1,
    TemperateBroadleaf = 2,
    MontaneConifer = 3,
    AlpineScree = 4,
    AlpineSnowPeak = 5,
    DesertDune = 6,
    SandstoneYardang = 7,
    DesertOasis = 8,
}

impl GeoBiome {
    pub const COUNT: usize = 9;

    #[inline]
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::RiverChannel => "沧浪激流河道",
            Self::RiparianBank => "河滩鹅卵石岸",
            Self::TemperateBroadleaf => "秦巴阔叶林带",
            Self::MontaneConifer => "高山针叶松林",
            Self::AlpineScree => "寒岩砾石碎屑带",
            Self::AlpineSnowPeak => "祁连积雪岩峰",
            Self::DesertDune => "鸣沙风蚀沙丘",
            Self::SandstoneYardang => "赤岩雅丹地貌",
            Self::DesertOasis => "瀚海月牙绿洲",
        }
    }

    #[inline]
    pub const fn code(self) -> &'static str {
        match self {
            Self::RiverChannel => "river_channel",
            Self::RiparianBank => "riparian_bank",
            Self::TemperateBroadleaf => "temperate_broadleaf",
            Self::MontaneConifer => "montane_conifer",
            Self::AlpineScree => "alpine_scree",
            Self::AlpineSnowPeak => "alpine_snow_peak",
            Self::DesertDune => "desert_dune",
            Self::SandstoneYardang => "sandstone_yardang",
            Self::DesertOasis => "desert_oasis",
        }
    }
}

/// Quantitative geomorphology & ecological biodiversity summary verified by tests and QA reports.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GeoEcologyMetrics {
    pub area_hectares: f32,
    pub max_elevation_m: f32,
    pub mean_elevation_m: f32,
    pub mean_slope_deg: f32,
    pub steep_cliff_pct: f32,
    pub max_flow_accum_cells: f32,
    pub biome_pct: [f32; GeoBiome::COUNT],
    pub tree_count: usize,
    pub understory_count: usize,
    pub boulder_count: usize,
    pub tree_density_per_ha: f32,
    pub understory_density_per_ha: f32,
    pub shannon_biome_diversity: f32,
    pub shannon_tree_diversity: f32,
}

/// Continuous sculpted geological heightfield with pre-baked hydrology, normals, splat weights,
/// and ecological flora/boulder distributions.
#[derive(Clone, Debug)]
pub struct GeoTerrainField {
    pub grid_n: usize,
    pub min_x_m: f32,
    pub min_z_m: f32,
    pub cell_m: f32,
    /// Height in meters (`grid_n * grid_n`, row-major `iz * grid_n + ix`).
    pub height_m: Vec<f32>,
    /// World-space surface normals `[nx, ny, nz]`.
    pub normal: Vec<[f32; 3]>,
    /// Slope angle in degrees (`0..90`).
    pub slope_deg: Vec<f32>,
    /// Topographic Wetness Index `TWI = ln((a + 1) / (tan(beta) + 0.025))`.
    pub twi: Vec<f32>,
    /// Per-vertex PBR shader weights: `[aridity/desert, wetness/riparian, alpine_snow, rock_strata]`.
    pub splat: Vec<[f32; 4]>,
    /// Dominant ecological biome per cell.
    pub biome: Vec<GeoBiome>,
    /// Quantitative geomorphology & biodiversity audit metrics.
    pub metrics: GeoEcologyMetrics,
}

#[inline]
fn hash2(ix: i32, iz: i32, seed: u32) -> f32 {
    let mut h = (ix as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((iz as u32).wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_442_695_041));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    (h & 0x00FF_FFFF) as f32 / 16_777_215.0
}

#[inline]
fn vnoise(x: f32, z: f32, seed: u32) -> f32 {
    let ix = x.floor() as i32;
    let iz = z.floor() as i32;
    let fx = x - ix as f32;
    let fz = z - iz as f32;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uz = fz * fz * (3.0 - 2.0 * fz);
    let a = hash2(ix, iz, seed);
    let b = hash2(ix + 1, iz, seed);
    let c = hash2(ix, iz + 1, seed);
    let d = hash2(ix + 1, iz + 1, seed);
    (a + (b - a) * ux) + ((c + (d - c) * ux) - (a + (b - a) * ux)) * uz
}

fn fbm(x: f32, z: f32, octaves: usize, seed: u32) -> f32 {
    let mut sum = 0.0f32;
    let mut amp = 0.5f32;
    let mut freq = 1.0f32;
    let mut norm = 0.0f32;
    for o in 0..octaves {
        sum += vnoise(x * freq, z * freq, seed.wrapping_add(o as u32 * 97)) * amp;
        norm += amp;
        freq *= 2.04;
        amp *= 0.5;
    }
    sum / norm.max(1e-5)
}

fn ridged_fbm(x: f32, z: f32, octaves: usize, seed: u32) -> f32 {
    let mut sum = 0.0f32;
    let mut amp = 0.52f32;
    let mut freq = 1.0f32;
    let mut weight = 1.0f32;
    let mut norm = 0.0f32;
    for o in 0..octaves {
        let n = vnoise(x * freq, z * freq, seed.wrapping_add(o as u32 * 131));
        let mut r = 1.0 - (n * 2.0 - 1.0).abs();
        r = r * r * weight;
        weight = (r * 1.85).clamp(0.18, 1.0);
        sum += r * amp;
        norm += amp;
        freq *= 2.12;
        amp *= 0.48;
    }
    sum / norm.max(1e-5)
}

/// Centerline `z` coordinate (in meters) of the meandering incised Canglang gorge river at `x_m`.
#[inline]
pub fn river_center_z(x_m: f32) -> f32 {
    let u = (x_m - 120.0) / 112.0;
    -96.0
        + (u * std::f32::consts::TAU * 0.95).sin() * 11.5
        + (u * std::f32::consts::TAU * 1.9 + 0.6).cos() * 3.8
}

/// Half-width (in meters) of the active river channel (wider in braided shoal bends).
#[inline]
pub fn river_half_width(x_m: f32) -> f32 {
    let bend = ((x_m - 120.0) * 0.085).sin().abs();
    5.4 + bend * 2.4
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl GeoTerrainField {
    /// Generates the complete eroded heightfield, hydrology, biome classification, and ecological
    /// flora/boulder placements for Region 8 (`祁连大漠 · 沧浪雪峰`).
    pub fn generate(
        seed: u32,
        rng: &mut RngStream,
    ) -> (Self, Vec<TreeDef>, Vec<GroundCoverDef>, Vec<RockDef>) {
        let n = GEO_GRID_N;
        let total = n * n;
        let mut h = vec![0.0f32; total];
        let mut aridity = vec![0.0f32; total];
        let mut rock_hardness = vec![0.5f32; total];

        // 1. TECTONIC BASE TOPOGRAPHY: Alpine Massif (N) + Meandering River Gorge (Mid) + Aeolian Desert (S)
        for iz in 0..n {
            let z = GEO_MIN_Z_M + iz as f32 * GEO_CELL_M;
            for ix in 0..n {
                let x = GEO_MIN_X_M + ix as f32 * GEO_CELL_M;
                let idx = iz * n + ix;

                // Smooth border blend (10 m apron) so outer perimeter welds seamlessly at y = 0.0 m
                let edge_x = ((x - GEO_MIN_X_M).min(GEO_MAX_X_M - x) / 11.0).clamp(0.0, 1.0);
                let edge_z = ((z - GEO_MIN_Z_M).min(GEO_MAX_Z_M - z) / 11.0).clamp(0.0, 1.0);
                let border_mask = smoothstep(0.0, 1.0, edge_x) * smoothstep(0.0, 1.0, edge_z);

                // Province blend: river centerline separates alpine north from arid desert south
                let rz = river_center_z(x);
                let dist_to_river = z - rz; // negative = north alpine, positive = south desert
                let arid_t = smoothstep(-2.0, 22.0, dist_to_river);
                aridity[idx] = arid_t;

                // --- A. North Qilian Alpine Peaks (ridged multifractal twin summits + saddle pass) ---
                let north_mask = smoothstep(4.0, -14.0, dist_to_river);
                let d_peak_w = ((x - 148.0).hypot(z + 137.0) / 30.0).min(1.5);
                let d_peak_e = ((x - 204.0).hypot(z + 134.0) / 34.0).min(1.5);
                let dome_w = (1.0 - smoothstep(0.0, 1.15, d_peak_w)).powf(1.35);
                let dome_e = (1.0 - smoothstep(0.0, 1.20, d_peak_e)).powf(1.30);
                let ridge = ridged_fbm(x * 0.032, z * 0.032, 5, seed ^ 0xA11E);
                let fine_crag = fbm(x * 0.11, z * 0.11, 3, seed ^ 0xC4A9);
                let raw_alpine = (dome_w * 19.5 + dome_e * 23.2 + north_mask * 3.8)
                    * (0.52 + 0.64 * ridge)
                    + fine_crag * 1.85 * north_mask;
                // Horizontal sedimentary geological strata stepping (resistant limestone beds every ~3.4 m)
                let strata_wave =
                    (raw_alpine * 1.85 + fbm(x * 0.04, z * 0.04, 2, seed) * 2.2).sin();
                let alpine_h = raw_alpine + strata_wave * 0.38 * north_mask;

                // --- B. South Hexi Aeolian Desert Dunes (sweeping 26 m Dunhuang Mingsha crescent dunes) & Yardangs ---
                let desert_mask = smoothstep(4.0, 18.0, dist_to_river);
                // Real barchan/transverse dunes span ~24-32 m wavelength so slip faces span 7-9 vertices smoothly!
                let warp = (fbm(x * 0.018, z * 0.018, 3, seed ^ 0xD00E) - 0.5) * 26.0;
                let wind_coord = (x * 0.72 + z * 0.69 + warp) * 0.038;
                let phase = wind_coord.rem_euclid(1.0);
                // Smooth C1 asymmetric Aeolian profile: 0..0.68 gentle stoss (~11 deg), 0.68..1.0 curved slip face (~27 deg)
                let dune_wave = if phase < 0.68 {
                    let u = phase / 0.68;
                    u * u * (3.0 - 2.0 * u)
                } else {
                    let u = (phase - 0.68) / 0.32;
                    1.0 - (u * u * (3.0 - 2.0 * u))
                };
                // Secondary sweeping dune swell perpendicular to main crest for realistic star/barchan curvature
                let cross_swell =
                    fbm(x * 0.036 + 11.0, z * 0.036 - 7.0, 3, seed ^ 0x5A1D) * 0.65 + 0.35;
                let mut desert_h =
                    desert_mask * (1.80 + dune_wave * 5.8 * cross_swell + fine_crag * 0.45);

                // Two wind-carved red sandstone Yardang mesas (`雅丹地貌`) elongated along NW-SE wind axis!
                let yardang_contrib = |cx: f32, cz: f32, len: f32, wid: f32, peak_h: f32| -> f32 {
                    let dx = x - cx;
                    let dz = z - cz;
                    // Rotate into NW-SE wind axis
                    let along = (dx * 0.78 + dz * 0.62) / len;
                    let across = (-dx * 0.62 + dz * 0.78) / wid;
                    let dist = along.hypot(across);
                    let mesa = 1.0 - smoothstep(0.38, 1.05, dist);
                    let terrace = (mesa * 2.6).min(1.0);
                    let fluted = 0.88 + 0.12 * (across * 5.5 + fine_crag * 1.8).sin().abs();
                    terrace.powf(0.62) * peak_h * fluted
                };
                let y1 = yardang_contrib(152.0, -56.0, 15.5, 7.2, 9.4);
                let y2 = yardang_contrib(216.0, -70.0, 13.5, 6.4, 8.2);
                let yardang_h = y1.max(y2);
                desert_h = desert_h.max(yardang_h);

                // --- C. Desert Crescent Oasis Depression (`月牙泉`, centered at 194, -58) ---
                let ox = x - GEO_OASIS_CX_M;
                let oz = z - GEO_OASIS_CZ_M;
                let oasis_r = (ox / 13.5).hypot(oz / 9.2);
                let oasis_cut = 1.0 - smoothstep(0.55, 1.35, oasis_r);
                let oasis_bowl = 0.12 + 0.95 * smoothstep(0.42, 1.15, oasis_r);

                // --- D. Combine mountain, foothills, desert & carve incised meandering river gorge ---
                let mut elev = (alpine_h + desert_h) * border_mask;
                if oasis_cut > 0.01 {
                    elev = elev * (1.0 - oasis_cut) + oasis_bowl * oasis_cut;
                }

                // Meandering fluvial river channel incision with asymmetric cut-bank vs point-bar!
                let rw = river_half_width(x);
                let rd = dist_to_river.abs();
                if rd < rw * 2.6 && x > GEO_MIN_X_M + 4.0 && x < GEO_MAX_X_M - 4.0 {
                    // Curvature determines which side is steeper cut-bank vs gentle point-bar shoal
                    let slope_curv = ((x - 120.0) / 112.0 * std::f32::consts::TAU * 0.95).sin();
                    let asym = if (dist_to_river * slope_curv) > 0.0 {
                        0.82 // Outer cut-bank: steeper eroded cliff
                    } else {
                        1.28 // Inner point-bar: wider gentle cobble beach
                    };
                    let eff_d = rd / (rw * asym);
                    let channel_t = 1.0 - smoothstep(0.58, 1.65, eff_d);
                    let bed_h = 0.35 + 0.25 * fbm(x * 0.22, z * 0.22, 2, seed ^ 0xB3D);
                    elev = elev * (1.0 - channel_t) + bed_h * channel_t;
                }

                // Keep flat landing pad right around the Region 8 Waypost (`128 m, -72 m`)
                let wp_d = (x - 128.0).hypot(z + 72.0);
                if wp_d < 8.5 {
                    let wt = 1.0 - smoothstep(4.2, 8.5, wp_d);
                    elev = elev * (1.0 - wt) + 2.15 * wt;
                }

                h[idx] = elev.max(0.0);
                // Resistant rock strata resist hydraulic erosion slightly more, preserving natural steps
                rock_hardness[idx] = if yardang_h > 2.5 {
                    0.85
                } else {
                    0.35 + 0.50 * (0.5 + 0.5 * strata_wave)
                };
            }
        }

        // 2. REAL GEOMORPHOLOGY: STREAM POWER LAW HYDRAULIC INCISION (`E = K A^m S^n`) + THERMAL TALUS
        let mut accum = vec![1.0f32; total];
        let mut receiver = vec![usize::MAX; total];
        let mut order: Vec<usize> = (0..total).collect();
        let dirs: [(isize, isize, f32); 8] = [
            (-1, 0, 1.0),
            (1, 0, 1.0),
            (0, -1, 1.0),
            (0, 1, 1.0),
            (-1, -1, std::f32::consts::SQRT_2),
            (1, -1, std::f32::consts::SQRT_2),
            (-1, 1, std::f32::consts::SQRT_2),
            (1, 1, std::f32::consts::SQRT_2),
        ];

        for iter in 0..24 {
            // 2a. D8 steepest-descent flow routing
            for iz in 1..(n - 1) {
                for ix in 1..(n - 1) {
                    let idx = iz * n + ix;
                    let hc = h[idx];
                    let mut best_slope = 0.0f32;
                    let mut best_nb = usize::MAX;
                    for &(dx, dz, dist) in &dirs {
                        let nb = ((iz as isize + dz) as usize) * n + ((ix as isize + dx) as usize);
                        let s = (hc - h[nb]) / (dist * GEO_CELL_M);
                        if s > best_slope {
                            best_slope = s;
                            best_nb = nb;
                        }
                    }
                    receiver[idx] = best_nb;
                }
            }
            // High-to-low sort for exact upstream drainage area accumulation `A`
            order.sort_unstable_by(|&a, &b| h[b].total_cmp(&h[a]));
            accum.fill(1.0);
            for &idx in &order {
                let nb = receiver[idx];
                if nb != usize::MAX {
                    accum[nb] += accum[idx];
                }
            }
            // 2b. Stream Power Law incision (`E = K * A^0.45 * S^0.95`) + alluvial fan deposition
            let mut dh = vec![0.0f32; total];
            for iz in 2..(n - 2) {
                for ix in 2..(n - 2) {
                    let idx = iz * n + ix;
                    let nb = receiver[idx];
                    if nb == usize::MAX || h[idx] <= 1.25 {
                        continue;
                    }
                    let drop = (h[idx] - h[nb]).max(0.0);
                    let s = drop / GEO_CELL_M;
                    let a = accum[idx];
                    // Arid desert receives lower rainfall -> weaker fluvial incision than alpine massif
                    let climate_k = 0.0115 * (1.0 - 0.65 * aridity[idx]);
                    let k_erode = climate_k * (1.22 - 0.55 * rock_hardness[idx]);
                    let incise = (k_erode * a.powf(0.45) * s.powf(0.95)).min(drop * 0.42);
                    dh[idx] -= incise;
                    // Deposit portion of eroded sediment onto gentle valley aprons / alluvial fans
                    if s < 0.14 {
                        dh[nb] += incise * 0.34;
                    }
                }
            }
            for i in 0..total {
                h[i] = (h[i] + dh[i]).max(0.0);
            }

            // 2c. Thermal weathering / talus slumping toward material angle of repose
            if iter % 2 == 0 {
                let mut tdh = vec![0.0f32; total];
                for iz in 2..(n - 2) {
                    for ix in 2..(n - 2) {
                        let idx = iz * n + ix;
                        let talus_tan = if aridity[idx] > 0.65 {
                            if rock_hardness[idx] > 0.78 {
                                1.18 // Yardang sandstone cliff (~50°)
                            } else {
                                0.625 // Aeolian sand slip-face repose (~32°)
                            }
                        } else if h[idx] > 14.5 {
                            1.12 // Alpine granite/limestone crag (~48°)
                        } else {
                            0.675 // Talus scree / colluvium angle of repose (~34°)
                        };
                        let hc = h[idx];
                        for &(dx, dz, dist) in &dirs {
                            let nb =
                                ((iz as isize + dz) as usize) * n + ((ix as isize + dx) as usize);
                            let diff = hc - h[nb];
                            let max_diff = talus_tan * dist * GEO_CELL_M;
                            if diff > max_diff {
                                let transfer = (diff - max_diff) * 0.095;
                                tdh[idx] -= transfer;
                                tdh[nb] += transfer;
                            }
                        }
                    }
                }
                for i in 0..total {
                    h[i] = (h[i] + tdh[i]).max(0.0);
                }
            }
        }

        // Grade a clean, gently feathered earthen terrace pad beside `月牙泉` Oasis (`162..174 m, -66..-57 m`)
        // so the Silk Road Caravanserai sits flush above oasis water with zero dune or river clipping.
        for iz in 0..n {
            let z = GEO_MIN_Z_M + iz as f32 * GEO_CELL_M;
            for ix in 0..n {
                let x = GEO_MIN_X_M + ix as f32 * GEO_CELL_M;
                let dx = (x - 168.0).abs() - 8.6;
                let dz = (z + 61.5).abs() - 6.8;
                let dist = dx.max(0.0).hypot(dz.max(0.0));
                if dist < 5.5 {
                    let wt = 1.0 - smoothstep(0.0, 5.5, dist);
                    let idx = iz * n + ix;
                    h[idx] = h[idx] * (1.0 - wt) + 2.05 * wt;
                }
            }
        }

        // 3. FINAL HYDROLOGY (TWI), NORMALS, SLOPES, BIOME ZONATION & PBR SPLAT WEIGHTS
        let mut normal = vec![[0.0, 1.0, 0.0]; total];
        let mut slope_deg = vec![0.0f32; total];
        let mut twi = vec![0.0f32; total];
        let mut splat = vec![[0.0f32; 4]; total];
        let mut biome = vec![GeoBiome::TemperateBroadleaf; total];
        let mut biome_counts = [0usize; GeoBiome::COUNT];
        let mut max_elev = 0.0f32;
        let mut sum_elev = 0.0f32;
        let mut sum_slope = 0.0f32;
        let mut steep_cells = 0usize;
        let mut max_accum = 1.0f32;

        for iz in 0..n {
            let z = GEO_MIN_Z_M + iz as f32 * GEO_CELL_M;
            for ix in 0..n {
                let x = GEO_MIN_X_M + ix as f32 * GEO_CELL_M;
                let idx = iz * n + ix;
                let ix0 = ix.saturating_sub(1);
                let ix1 = (ix + 1).min(n - 1);
                let iz0 = iz.saturating_sub(1);
                let iz1 = (iz + 1).min(n - 1);
                let gx = (h[iz * n + ix1] - h[iz * n + ix0]) / ((ix1 - ix0).max(1) as f32);
                let gz = (h[iz1 * n + ix] - h[iz0 * n + ix]) / ((iz1 - iz0).max(1) as f32);
                let inv_len = 1.0 / (gx * gx + 1.0 + gz * gz).sqrt();
                let nx = -gx * inv_len;
                let ny = inv_len;
                let nz = -gz * inv_len;
                normal[idx] = [nx, ny, nz];
                let tan_beta = gx.hypot(gz);
                let sdeg = tan_beta.atan().to_degrees();
                slope_deg[idx] = sdeg;

                let a = accum[idx];
                max_accum = max_accum.max(a);
                let cell_twi = ((a + 1.0) / (tan_beta + 0.025)).ln();
                twi[idx] = cell_twi;

                let y = h[idx];
                max_elev = max_elev.max(y);
                sum_elev += y;
                sum_slope += sdeg;
                if sdeg >= 34.0 {
                    steep_cells += 1;
                }

                // Distance to river & oasis for riparian wetness + groundwater oasis classification
                let rd = (z - river_center_z(x)).abs();
                let rw = river_half_width(x);
                let oasis_d = ((x - GEO_OASIS_CX_M) / 14.5).hypot((z - GEO_OASIS_CZ_M) / 10.0);
                let in_river = rd < rw * 0.92 && y <= GEO_RIVER_WATER_Y_M + 0.12;
                let near_river = rd < rw * 1.65 && y <= GEO_RIVER_WATER_Y_M + 1.65;
                let in_oasis = oasis_d < 1.12 && y <= GEO_OASIS_WATER_Y_M + 1.35;

                // Shaded north-facing aspect (`nz < 0`) retains alpine snow ~2.2 m lower than sun-baked S face
                let north_aspect_bonus = (-nz).max(0.0) * 2.2;
                let eff_snow_elev = y + north_aspect_bonus;

                let arid = aridity[idx];
                let b = if in_river {
                    GeoBiome::RiverChannel
                } else if in_oasis {
                    GeoBiome::DesertOasis
                } else if near_river || (cell_twi > 5.8 && y < 3.6 && arid < 0.45) {
                    GeoBiome::RiparianBank
                } else if arid > 0.56 {
                    if sdeg > 29.0 && y > 3.6 {
                        GeoBiome::SandstoneYardang
                    } else {
                        GeoBiome::DesertDune
                    }
                } else if eff_snow_elev > 15.8 && sdeg < 46.0 {
                    GeoBiome::AlpineSnowPeak
                } else if y > 12.2 || sdeg > 34.0 {
                    GeoBiome::AlpineScree
                } else if y > 5.8 {
                    GeoBiome::MontaneConifer
                } else {
                    GeoBiome::TemperateBroadleaf
                };
                biome[idx] = b;
                biome_counts[b as usize] += 1;

                // Continuous PBR shader splat weights: [aridity, wetness, snow, rock_exposure]
                let w_arid = if in_oasis {
                    0.18
                } else if near_river {
                    arid * 0.25
                } else {
                    arid
                };
                let w_wet = if in_river || in_oasis {
                    1.0
                } else if near_river {
                    smoothstep(rw * 1.8, rw * 0.85, rd) * 0.92
                } else {
                    smoothstep(4.2, 6.8, cell_twi) * (1.0 - arid) * 0.55
                };
                let w_snow = smoothstep(13.8, 17.6, eff_snow_elev) * smoothstep(50.0, 26.0, sdeg);
                let w_rock = smoothstep(23.0, 38.0, sdeg).max(smoothstep(11.5, 16.5, y) * 0.55);
                splat[idx] = [
                    w_arid.clamp(0.0, 1.0),
                    w_wet.clamp(0.0, 1.0),
                    w_snow.clamp(0.0, 1.0),
                    w_rock.clamp(0.0, 1.0),
                ];
            }
        }

        // 4. ECOLOGICAL FLORA & GEOLOGICAL BOULDER PLACEMENT (Gated by Slope, Elevation, TWI & Biome!)
        let mut trees = Vec::with_capacity(220);
        let mut cover = Vec::with_capacity(520);
        let mut rocks = Vec::with_capacity(140);
        let mut tree_species_counts = [0usize; 8];

        // Tree canopy scatter (~180-220 trees respecting treeline & slope stability)
        for iz in (4..(n - 4)).step_by(4) {
            for ix in (4..(n - 4)).step_by(4) {
                let jx = (rng.range_i32(-140, 140) as f32) * 0.01;
                let jz = (rng.range_i32(-140, 140) as f32) * 0.01;
                let wx = (GEO_MIN_X_M + ix as f32 + jx).clamp(GEO_MIN_X_M + 4.0, GEO_MAX_X_M - 4.0);
                let wz = (GEO_MIN_Z_M + iz as f32 + jz).clamp(GEO_MIN_Z_M + 4.0, GEO_MAX_Z_M - 4.0);
                // Keep Region 8 Waypost landing & Silk Road Oasis Caravanserai terrace clear
                if (wx - 128.0).hypot(wz + 72.0) < 6.5
                    || ((159.0..=176.5).contains(&wx) && (-68.5..=-54.5).contains(&wz))
                {
                    continue;
                }
                let ci = ((wz - GEO_MIN_Z_M).round() as usize).min(n - 1) * n
                    + ((wx - GEO_MIN_X_M).round() as usize).min(n - 1);
                let b = biome[ci];
                let sdeg = slope_deg[ci];
                let y = h[ci];

                let tree_choice: Option<(TreeKind, i32)> = match b {
                    GeoBiome::TemperateBroadleaf if sdeg < 24.0 && rng.chance_bps(5_600) => {
                        let k = match rng.range_i32(0, 11) {
                            0..=3 => TreeKind::Pine,
                            4..=5 => TreeKind::Birch,
                            6..=7 => TreeKind::Maple,
                            8..=9 => TreeKind::Ginkgo,
                            _ => TreeKind::PeachBlossom,
                        };
                        Some((k, rng.range_i32(9_400, 13_800)))
                    }
                    GeoBiome::MontaneConifer if sdeg < 30.0 && y < 15.2 => {
                        // Conifer density tapers naturally approaching alpine treeline (~15 m)
                        let chance = if y > 11.8 { 3_100 } else { 5_800 };
                        if rng.chance_bps(chance) {
                            let k = if y > 11.2 || rng.chance_bps(3_200) {
                                TreeKind::CliffCypress
                            } else if rng.chance_bps(7_600) {
                                TreeKind::Pine
                            } else {
                                TreeKind::Birch
                            };
                            let sc = if y > 11.8 {
                                rng.range_i32(7_400, 10_600) // Wind-stunted subalpine cliff cypress
                            } else {
                                rng.range_i32(9_800, 14_200)
                            };
                            Some((k, sc))
                        } else {
                            None
                        }
                    }
                    GeoBiome::RiparianBank if sdeg < 20.0 && rng.chance_bps(3_400) => {
                        let k = if rng.chance_bps(7_200) {
                            TreeKind::Willow
                        } else {
                            TreeKind::PeachBlossom
                        };
                        Some((k, rng.range_i32(9_200, 12_600)))
                    }
                    GeoBiome::DesertOasis
                        if y > GEO_OASIS_WATER_Y_M + 0.08
                            && sdeg < 22.0
                            && rng.chance_bps(4_800) =>
                    {
                        // Golden Euphrates desert poplar (`胡杨金木`) / oasis willow ring
                        let k = if rng.chance_bps(6_800) {
                            TreeKind::HuYangPoplar
                        } else {
                            TreeKind::Willow
                        };
                        Some((k, rng.range_i32(8_800, 12_200)))
                    }
                    _ => None,
                };
                if let Some((kind, sc)) = tree_choice {
                    let sp_idx = match kind {
                        TreeKind::Willow => 0,
                        TreeKind::Pine => 1,
                        TreeKind::Maple => 2,
                        TreeKind::Ginkgo => 3,
                        TreeKind::Birch => 4,
                        TreeKind::HuYangPoplar => 5,
                        TreeKind::CliffCypress => 6,
                        TreeKind::PeachBlossom => 7,
                    };
                    tree_species_counts[sp_idx] += 1;
                    trees.push(TreeDef {
                        x_mm: (wx * 1000.0) as i32,
                        z_mm: (wz * 1000.0) as i32,
                        scale_bps: sc,
                        kind,
                    });
                }
            }
        }

        // Understory vegetation & talus scree boulders (~440 tufts + ~100 geological rocks)
        for iz in (3..(n - 3)).step_by(3) {
            for ix in (3..(n - 3)).step_by(3) {
                let wx = (GEO_MIN_X_M + ix as f32 + rng.range_i32(-90, 90) as f32 * 0.01)
                    .clamp(GEO_MIN_X_M + 3.0, GEO_MAX_X_M - 3.0);
                let wz = (GEO_MIN_Z_M + iz as f32 + rng.range_i32(-90, 90) as f32 * 0.01)
                    .clamp(GEO_MIN_Z_M + 3.0, GEO_MAX_Z_M - 3.0);
                let ci = ((wz - GEO_MIN_Z_M).round() as usize).min(n - 1) * n
                    + ((wx - GEO_MIN_X_M).round() as usize).min(n - 1);
                let b = biome[ci];
                let sdeg = slope_deg[ci];
                let y = h[ci];

                // Talus boulders & river cobbles anchored specifically by geological slope/channel
                if (((21.0..=38.0).contains(&sdeg) && rng.chance_bps(1_450))
                    || (b == GeoBiome::RiparianBank && rng.chance_bps(1_150))
                    || (b == GeoBiome::SandstoneYardang && rng.chance_bps(1_950)))
                    && !((160.0..=176.0).contains(&wx) && (-68.0..=-55.0).contains(&wz))
                    && rocks.len() < 120
                {
                    rocks.push(RockDef {
                        x_mm: (wx * 1000.0) as i32,
                        z_mm: (wz * 1000.0) as i32,
                        scale_bps: rng.range_i32(8_200, 16_800),
                        yaw_u16: (rng.next_u32() & 0xFFFF) as u16,
                        is_taihu: false,
                    });
                }

                // Biome-specific groundcover flora
                let gc_kind = match b {
                    GeoBiome::RiparianBank | GeoBiome::DesertOasis
                        if y > 0.72 && rng.chance_bps(4_200) =>
                    {
                        Some(GroundCoverKind::RiverReed)
                    }
                    GeoBiome::TemperateBroadleaf if sdeg < 26.0 && rng.chance_bps(3_800) => {
                        Some(if rng.chance_bps(5_500) {
                            GroundCoverKind::WoodlandFern
                        } else if rng.chance_bps(3_200) {
                            GroundCoverKind::WildflowerGold
                        } else {
                            GroundCoverKind::LawnTuft
                        })
                    }
                    GeoBiome::MontaneConifer if sdeg < 30.0 && rng.chance_bps(2_600) => {
                        Some(if rng.chance_bps(6_000) {
                            GroundCoverKind::WoodlandFern
                        } else {
                            GroundCoverKind::LawnTuft
                        })
                    }
                    GeoBiome::AlpineScree if sdeg < 28.0 && y < 15.0 && rng.chance_bps(1_300) => {
                        Some(GroundCoverKind::WildflowerIndigo)
                    }
                    _ => None,
                };
                if let Some(kind) = gc_kind
                    && cover.len() < 480
                {
                    cover.push(GroundCoverDef {
                        x_mm: (wx * 1000.0) as i32,
                        z_mm: (wz * 1000.0) as i32,
                        y_mm: (y * 1000.0) as i32,
                        scale_bps: rng.range_i32(8_200, 14_200),
                        yaw_u16: (rng.next_u32() & 0xFFFF) as u16,
                        kind,
                    });
                }
            }
        }

        // 5. COMPUTE QUANTITATIVE ECOLOGY & SHANNON-WIENER DIVERSITY METRICS
        let total_f = total as f32;
        let area_ha = ((n - 1) as f32 * GEO_CELL_M).powi(2) / 10_000.0; // 1.6384 ha
        let mut biome_pct = [0.0f32; GeoBiome::COUNT];
        let mut h_biome = 0.0f32;
        for (i, &cnt) in biome_counts.iter().enumerate() {
            let p = cnt as f32 / total_f;
            biome_pct[i] = p * 100.0;
            if p > 1e-6 {
                h_biome -= p * p.ln();
            }
        }
        let mut h_tree = 0.0f32;
        let t_tot = trees.len().max(1) as f32;
        for &cnt in &tree_species_counts {
            let p = cnt as f32 / t_tot;
            if p > 1e-6 {
                h_tree -= p * p.ln();
            }
        }

        let metrics = GeoEcologyMetrics {
            area_hectares: area_ha,
            max_elevation_m: max_elev,
            mean_elevation_m: sum_elev / total_f,
            mean_slope_deg: sum_slope / total_f,
            steep_cliff_pct: (steep_cells as f32 / total_f) * 100.0,
            max_flow_accum_cells: max_accum,
            biome_pct,
            tree_count: trees.len(),
            understory_count: cover.len(),
            boulder_count: rocks.len(),
            tree_density_per_ha: trees.len() as f32 / area_ha,
            understory_density_per_ha: cover.len() as f32 / area_ha,
            shannon_biome_diversity: h_biome,
            shannon_tree_diversity: h_tree,
        };

        let field = Self {
            grid_n: n,
            min_x_m: GEO_MIN_X_M,
            min_z_m: GEO_MIN_Z_M,
            cell_m: GEO_CELL_M,
            height_m: h,
            normal,
            slope_deg,
            twi,
            splat,
            biome,
            metrics,
        };
        (field, trees, cover, rocks)
    }

    /// Lightweight empty placeholder used before `apply_m24_qilian_wilds` runs.
    pub fn empty() -> Self {
        Self {
            grid_n: 0,
            min_x_m: GEO_MIN_X_M,
            min_z_m: GEO_MIN_Z_M,
            cell_m: GEO_CELL_M,
            height_m: Vec::new(),
            normal: Vec::new(),
            slope_deg: Vec::new(),
            twi: Vec::new(),
            splat: Vec::new(),
            biome: Vec::new(),
            metrics: GeoEcologyMetrics::default(),
        }
    }

    #[inline]
    pub fn contains_mm(&self, x_mm: i32, z_mm: i32) -> bool {
        if self.grid_n < 2 {
            return false;
        }
        let x = x_mm as f32 * 0.001;
        let z = z_mm as f32 * 0.001;
        let max_x = self.min_x_m + (self.grid_n - 1) as f32 * self.cell_m;
        let max_z = self.min_z_m + (self.grid_n - 1) as f32 * self.cell_m;
        x >= self.min_x_m && x <= max_x && z >= self.min_z_m && z <= max_z
    }

    /// Exact bilinear height sample in millimeters (`None` outside the geological preserve).
    pub fn sample_height_mm(&self, x_mm: i32, z_mm: i32) -> Option<i32> {
        if self.grid_n < 2 {
            return None;
        }
        let fx = (x_mm as f32 * 0.001 - self.min_x_m) / self.cell_m;
        let fz = (z_mm as f32 * 0.001 - self.min_z_m) / self.cell_m;
        let max_i = (self.grid_n - 1) as f32;
        if fx < 0.0 || fx > max_i || fz < 0.0 || fz > max_i {
            return None;
        }
        let ix = (fx.floor() as usize).min(self.grid_n - 2);
        let iz = (fz.floor() as usize).min(self.grid_n - 2);
        let tx = (fx - ix as f32).clamp(0.0, 1.0);
        let tz = (fz - iz as f32).clamp(0.0, 1.0);
        let n = self.grid_n;
        let h00 = self.height_m[iz * n + ix];
        let h10 = self.height_m[iz * n + ix + 1];
        let h01 = self.height_m[(iz + 1) * n + ix];
        let h11 = self.height_m[(iz + 1) * n + ix + 1];
        let hx0 = h00 + (h10 - h00) * tx;
        let hx1 = h01 + (h11 - h01) * tx;
        let y_m = hx0 + (hx1 - hx0) * tz;
        Some((y_m * 1000.0).round() as i32)
    }

    /// Returns `(slope_deg, biome)` at world `(x_mm, z_mm)` if inside the geological preserve.
    pub fn sample_ecology(&self, x_mm: i32, z_mm: i32) -> Option<(f32, GeoBiome)> {
        if self.grid_n < 2 {
            return None;
        }
        let fx = (x_mm as f32 * 0.001 - self.min_x_m) / self.cell_m;
        let fz = (z_mm as f32 * 0.001 - self.min_z_m) / self.cell_m;
        let max_i = (self.grid_n - 1) as f32;
        if fx < 0.0 || fx > max_i || fz < 0.0 || fz > max_i {
            return None;
        }
        let ix = (fx.round() as usize).min(self.grid_n - 1);
        let iz = (fz.round() as usize).min(self.grid_n - 1);
        let idx = iz * self.grid_n + ix;
        Some((self.slope_deg[idx], self.biome[idx]))
    }
}

/// M37 Compressed Playable Northern Song Continent Spine (`24 km × 24 km`, `±12,000 m`),
/// shared deterministically between M37 Async Ring 2/3 Distant Terrain Clipmaps and M38 Chunk Streaming.
pub const SONG_CONTINENT_HALF_M: i32 = 12_000;
/// Radius around origin `(0, 0)` smoothly stamped flat for the handcrafted M1–M36 Hero Hub (`±276 m`).
pub const HERO_HUB_STAMP_RADIUS_M: f32 = 276.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SongLithology {
    Granite,
    Limestone,
    Sandstone,
    Shale,
    Alluvium,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SongMacroBiome {
    AlpineSnowPeak,
    SubalpineConifer,
    BambooHighland,
    JiangnanAlluvial,
    CentralPlainsLoam,
    HexiRainShadowDesert,
    RedrockBadlands,
    RiverGorge,
}

#[derive(Clone, Copy, Debug)]
pub struct SongMacroGeologySample {
    pub elevation_m: f32,
    pub lithology: SongLithology,
    pub biome: SongMacroBiome,
    pub moisture_01: f32,
    pub temperature_c: f32,
    pub is_water: bool,
    pub snow_01: f32,
}

#[inline]
fn macro_hash01(seed: u64, salt: u64, ix: i32, iz: i32) -> f64 {
    let k = seed
        ^ salt
        ^ (u64::from(ix as u32).wrapping_mul(0x9E37_79B9_7F4A_7C15))
        ^ (u64::from(iz as u32).wrapping_mul(0xBF58_476D_1CE4_E5B9));
    let h = jianghu_core::rng::mix_u64(k);
    ((h >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
}

#[inline]
fn macro_smooth_noise(seed: u64, salt: u64, x_m: f64, z_m: f64, cell_m: f64) -> f64 {
    let fx = x_m / cell_m;
    let fz = z_m / cell_m;
    let ix = fx.floor() as i32;
    let iz = fz.floor() as i32;
    let tx = fx - f64::from(ix);
    let tz = fz - f64::from(iz);
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sz = tz * tz * (3.0 - 2.0 * tz);
    let a = macro_hash01(seed, salt, ix, iz);
    let b = macro_hash01(seed, salt, ix + 1, iz);
    let c = macro_hash01(seed, salt, ix, iz + 1);
    let d = macro_hash01(seed, salt, ix + 1, iz + 1);
    let top = a + (b - a) * sx;
    let bot = c + (d - c) * sx;
    top + (bot - top) * sz
}

#[inline]
fn macro_ridged(n: f64) -> f64 {
    let r = 1.0 - (2.0 * n - 1.0).abs();
    r * r
}

#[inline]
fn macro_smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Evaluates the deterministic `24 km × 24 km` Northern Song compressed continent macro-geology
/// spine (`geology_v3`-style anisotropic orogeny, tilted 3D strata, upwind rain-shadow Hexi desert,
/// Jiangnan karst ridges & incised gorges), smoothly blended to `0.0 m` inside the handcrafted
/// M1–M36 Hero Hub (`±276 m`) so Ring 0 hero stamps and Async Ring 2/3 clipmaps share one truth.
pub fn sample_song_macro_geology(seed: u64, x_m: i32, z_m: i32) -> SongMacroGeologySample {
    const SALT_WARP_X: u64 = 0x4C22_9981_0A31;
    const SALT_WARP_Z: u64 = 0x5D33_AA92_1B42;
    const SALT_CORDILLERA: u64 = 0x91A4_3310_7E01;
    const SALT_STRATA: u64 = 0x7712_B804_CC53;
    const SALT_CANYON: u64 = 0x33F1_6620_DD64;
    const SALT_DUNES: u64 = 0x88E2_4419_EE75;
    const SALT_KARST: u64 = 0x62C9_1107_FF86;

    let fx = f64::from(x_m);
    let fz = f64::from(z_m);

    // Hero-Hub stamp fade: 0.0 inside `±276 m` (chebyshev box), rising smoothly to 1.0 by `420 m`.
    let hub_dist = fx.abs().max(fz.abs());
    let hub_blend = macro_smoothstep(f64::from(HERO_HUB_STAMP_RADIUS_M), 440.0, hub_dist);

    // 1. Domain-warped anisotropic Qinling-Taihang-Wudang Cordillera spine (north/northwest `z < -260 m`)
    let wx = (macro_smooth_noise(seed, SALT_WARP_X, fx, fz, 1_400.0) - 0.5) * 420.0;
    let wz = (macro_smooth_noise(seed, SALT_WARP_Z, fx, fz, 1_400.0) - 0.5) * 420.0;
    let sx = (fx + wx) * 0.86 - (fz + wz) * 0.51;
    let sz = (fx + wx) * 0.28 + (fz + wz) * 0.44;

    let r0 = macro_ridged(macro_smooth_noise(seed, SALT_CORDILLERA, sx, sz, 1_650.0));
    let r1 = macro_ridged(macro_smooth_noise(
        seed,
        SALT_CORDILLERA ^ 0x101,
        sx,
        sz,
        620.0,
    ));
    let r2 = macro_ridged(macro_smooth_noise(
        seed,
        SALT_CORDILLERA ^ 0x202,
        fx + wx,
        fz + wz,
        240.0,
    ));

    let north_alpine_belt = macro_smoothstep(-260.0, -980.0, fz);
    let west_foothill_belt =
        macro_smoothstep(-260.0, -920.0, fx) * (1.0 - macro_smoothstep(350.0, 950.0, fz));
    let mountain_envelope = (north_alpine_belt + west_foothill_belt * 0.55).clamp(0.0, 1.15);
    let orogeny_m =
        mountain_envelope * (75.0 + r0 * 280.0 + r1 * 155.0 * (0.4 + 0.6 * r0) + r2 * 64.0);

    // 2. East/NE Rain-Shadow Hexi Corridor & Redrock Badlands (`x > 300 m`, extending Region 8)
    let rain_shadow =
        macro_smoothstep(290.0, 960.0, fx) * (1.0 - macro_smoothstep(220.0, 720.0, fz));
    let mesa_raw = macro_smooth_noise(seed, SALT_STRATA, fx + wx, fz + wz, 560.0);
    let mesa_step =
        ((mesa_raw * 5.0).floor() + macro_smoothstep(0.35, 0.65, (mesa_raw * 5.0).fract())) / 5.0;
    let badlands_m = rain_shadow * macro_smoothstep(-650.0, 180.0, fz) * mesa_step * 96.0;
    let dune_phase = (fx * 0.024
        + fz * 0.011
        + (macro_smooth_noise(seed, SALT_DUNES, fx, fz, 260.0) - 0.5) * 4.2)
        .sin();
    let dune_m =
        rain_shadow * (1.0 - north_alpine_belt * 0.7) * ((dune_phase * 0.5 + 0.5).powf(1.4) * 28.0);

    // 3. South/SE Jiangnan Karst Hills & Alluvial Canal Delta (`z > 300 m`, framing Suzhou)
    let jiangnan_south = macro_smoothstep(290.0, 920.0, fz);
    let karst_n = macro_ridged(macro_smooth_noise(
        seed,
        SALT_KARST,
        fx + wx * 0.5,
        fz + wz * 0.5,
        480.0,
    ));
    let karst_m = jiangnan_south * (14.0 + karst_n * karst_n * 142.0);

    // 4. Meandering incised river canyon carving across foothills & plains
    let canyon_wave = macro_smooth_noise(seed, SALT_CANYON, fx + wx, fz + wz, 1_250.0);
    let canyon_center = (canyon_wave - 0.5).abs();
    let canyon_channel = 1.0 - macro_smoothstep(0.0, 0.048, canyon_center);
    let canyon_wall = 1.0 - macro_smoothstep(0.024, 0.115, canyon_center);
    let canyon_cut_m =
        (canyon_channel * 0.68 + canyon_wall * 0.32) * (18.0 + mountain_envelope * 68.0);

    // 5. Rolling Song basin relief + M40 real satellite SRTM China DEM macro-staircase envelope
    //    (multiplied by `hub_blend` so inner ±248 m Qinghe Hero Hub stays strictly flat 0.0 m!)
    //    + 3D tilted sedimentary rock strata benches
    let (srtm_macro_m, _srtm_cell) =
        crate::survey_dem::SongChinaDem::canonical().sample_compressed_continent_relief_m(fx, fz);
    let rolling_m =
        macro_smooth_noise(seed, SALT_STRATA ^ 0x33, fx, fz, 840.0) * 26.0 + srtm_macro_m * 0.24;
    let raw_elev = (rolling_m + orogeny_m + badlands_m + dune_m + karst_m - canyon_cut_m).max(-3.0);
    let strata_coord = raw_elev * 0.045 + fx * 0.0012 - fz * 0.0006;
    let strata_wave = (strata_coord * std::f64::consts::TAU).sin() * 0.5 + 0.5;
    let ledge_m = (strata_wave - 0.5) * (2.5 + mountain_envelope * 9.0 + rain_shadow * 6.5);
    let elevation_m = ((raw_elev + ledge_m) * hub_blend).clamp(-3.5, 780.0) as f32;

    // 6. Lapse-rate temperature (-6.5 C/km amplified for compressed peaks) + rain-shadow moisture
    let temperature_c =
        (17.5 - elevation_m * 0.042 + (jiangnan_south * 3.5) as f32).clamp(-16.0, 28.0);
    let moisture_01 = (0.58 + jiangnan_south as f32 * 0.28 + canyon_wall as f32 * 0.22
        - rain_shadow as f32 * 0.46)
        .clamp(0.05, 0.98);
    let is_water =
        hub_blend > 0.25 && (elevation_m <= 0.85 || (canyon_channel > 0.62 && elevation_m < 14.0));
    let snow_01 = ((elevation_m - 260.0) / 135.0).clamp(0.0, 1.0);

    let lithology = if elevation_m > 210.0 {
        SongLithology::Granite
    } else if rain_shadow > 0.42 {
        SongLithology::Sandstone
    } else if karst_m > 38.0 {
        SongLithology::Limestone
    } else if canyon_wall > 0.35 {
        SongLithology::Shale
    } else {
        SongLithology::Alluvium
    };

    let biome = if is_water {
        SongMacroBiome::RiverGorge
    } else if snow_01 > 0.52 {
        SongMacroBiome::AlpineSnowPeak
    } else if elevation_m > 165.0 {
        SongMacroBiome::SubalpineConifer
    } else if rain_shadow > 0.48 && badlands_m > 24.0 {
        SongMacroBiome::RedrockBadlands
    } else if rain_shadow > 0.42 && moisture_01 < 0.28 {
        SongMacroBiome::HexiRainShadowDesert
    } else if elevation_m > 58.0 && moisture_01 >= 0.45 {
        SongMacroBiome::BambooHighland
    } else if jiangnan_south > 0.35 {
        SongMacroBiome::JiangnanAlluvial
    } else {
        SongMacroBiome::CentralPlainsLoam
    };

    SongMacroGeologySample {
        elevation_m,
        lithology,
        biome,
        moisture_01,
        temperature_c,
        is_water,
        snow_01,
    }
}

/// Pure-integer hash returning `0..=10_000` bps for deterministic 2D lattice noise (`0` floats).
#[inline]
fn int_lattice_bps(seed: u64, salt: u64, ix: i32, iz: i32) -> i64 {
    let k = seed
        ^ salt
        ^ (u64::from(ix as u32).wrapping_mul(0x9E37_79B9_7F4A_7C15))
        ^ (u64::from(iz as u32).wrapping_mul(0xBF58_476D_1CE4_E5B9));
    (jianghu_core::rng::mix_u64(k) % 10_001) as i64
}

/// Pure-integer smooth bilinear value noise on `cell_m` grid returning `0..=10_000` bps.
#[inline]
fn int_value_noise_bps(seed: u64, salt: u64, x_m: i32, z_m: i32, cell_m: i32) -> i64 {
    let cell = cell_m.max(1);
    let ix = x_m.div_euclid(cell);
    let iz = z_m.div_euclid(cell);
    let fx = i64::from(x_m.rem_euclid(cell)) * 1_000 / i64::from(cell);
    let fz = i64::from(z_m.rem_euclid(cell)) * 1_000 / i64::from(cell);
    // Cubic Hermite smoothstep in per-mille: `t*t*(3 - 2*t)` scaled cleanly to `0..=1_000`.
    let sx = (fx * fx * (3_000 - 2 * fx)) / 1_000_000;
    let sz = (fz * fz * (3_000 - 2 * fz)) / 1_000_000;
    let a = int_lattice_bps(seed, salt, ix, iz);
    let b = int_lattice_bps(seed, salt, ix + 1, iz);
    let c = int_lattice_bps(seed, salt, ix, iz + 1);
    let d = int_lattice_bps(seed, salt, ix + 1, iz + 1);
    let top = a + ((b - a) * sx) / 1_000;
    let bot = c + ((d - c) * sx) / 1_000;
    (top + ((bot - top) * sz) / 1_000).clamp(0, 10_000)
}

/// Deterministic pure-integer 2-octave forest grove density field (`0..=10_000` bps) creating
/// organic clumped Song woodland groves and open sunlit meadow glades (`0` floats, `0` `.sqrt()`).
#[inline]
pub fn sample_forest_grove_density_bps(seed: u64, x_m: i32, z_m: i32) -> u16 {
    const SALT_MACRO_GROVE: u64 = 0x5712_F04E_5701;
    const SALT_DETAIL_GLADE: u64 = 0x5712_F04E_5702;
    let broad = int_value_noise_bps(seed, SALT_MACRO_GROVE, x_m, z_m, 96);
    let detail = int_value_noise_bps(seed, SALT_DETAIL_GLADE, x_m, z_m, 36);
    let blended = (broad * 68 + detail * 32) / 100;
    blended.clamp(0, 10_000) as u16
}

/// Deterministically selects a habitat-matched Northern Song woodland or ornamental `TreeKind`
/// from continental biome, elevation, moisture (`0..=10_000` bps), temperature (°C), and integer hash.
#[inline]
pub fn pick_song_biome_tree_kind(
    biome: SongMacroBiome,
    elev_m: i32,
    moisture_bps: u16,
    temp_c: i32,
    hash: u64,
) -> TreeKind {
    let roll = (hash % 100) as u8;
    match biome {
        SongMacroBiome::BambooHighland => {
            if elev_m >= 95 {
                match roll {
                    0..=34 => TreeKind::Pine,
                    35..=59 => TreeKind::CliffCypress,
                    60..=79 => TreeKind::Maple,
                    80..=91 => TreeKind::Birch,
                    _ => TreeKind::Ginkgo,
                }
            } else {
                match roll {
                    0..=27 => TreeKind::Pine,
                    28..=49 => TreeKind::Maple,
                    50..=67 => TreeKind::Birch,
                    68..=81 => TreeKind::CliffCypress,
                    82..=91 => TreeKind::Ginkgo,
                    _ => TreeKind::PeachBlossom,
                }
            }
        }
        SongMacroBiome::SubalpineConifer => {
            if temp_c <= 6 || elev_m >= 210 {
                match roll {
                    0..=52 => TreeKind::Pine,
                    53..=84 => TreeKind::CliffCypress,
                    _ => TreeKind::Birch,
                }
            } else {
                match roll {
                    0..=39 => TreeKind::Pine,
                    40..=67 => TreeKind::CliffCypress,
                    68..=84 => TreeKind::Birch,
                    _ => TreeKind::Maple,
                }
            }
        }
        SongMacroBiome::JiangnanAlluvial => {
            if moisture_bps >= 7_800 {
                match roll {
                    0..=33 => TreeKind::Willow,
                    34..=55 => TreeKind::PeachBlossom,
                    56..=74 => TreeKind::Ginkgo,
                    75..=89 => TreeKind::Maple,
                    _ => TreeKind::Pine,
                }
            } else {
                match roll {
                    0..=24 => TreeKind::Willow,
                    25..=47 => TreeKind::PeachBlossom,
                    48..=69 => TreeKind::Ginkgo,
                    70..=87 => TreeKind::Maple,
                    _ => TreeKind::Pine,
                }
            }
        }
        SongMacroBiome::CentralPlainsLoam => match roll {
            0..=23 => TreeKind::Ginkgo,
            24..=45 => TreeKind::Maple,
            46..=63 => TreeKind::PeachBlossom,
            64..=79 => TreeKind::Willow,
            80..=91 => TreeKind::Pine,
            _ => TreeKind::Birch,
        },
        SongMacroBiome::RiverGorge => match roll {
            0..=37 => TreeKind::Willow,
            38..=63 => TreeKind::Pine,
            64..=83 => TreeKind::Maple,
            _ => TreeKind::CliffCypress,
        },
        SongMacroBiome::HexiRainShadowDesert | SongMacroBiome::RedrockBadlands => {
            if elev_m >= 55 && roll >= 80 {
                TreeKind::CliffCypress
            } else {
                TreeKind::HuYangPoplar
            }
        }
        SongMacroBiome::AlpineSnowPeak => TreeKind::CliffCypress,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::{RngService, RngStreamId};

    #[test]
    fn song_macro_geology_spine_is_deterministic_flat_at_hub_and_diverse_across_continent() {
        let a = sample_song_macro_geology(42, -480, -1200);
        let b = sample_song_macro_geology(42, -480, -1200);
        assert_eq!(a.elevation_m.to_bits(), b.elevation_m.to_bits());
        assert_eq!(a.biome, b.biome);

        // Hero hub `(0, 0)` and inner `±246 m` arena stay strictly flat (`0.0 m`) so handcrafted stamps never clip.
        let hub = sample_song_macro_geology(42, 0, 0);
        assert!(
            hub.elevation_m.abs() < 0.01,
            "hub must be flat: {}",
            hub.elevation_m
        );
        let edge = sample_song_macro_geology(42, 240, -240);
        assert!(
            edge.elevation_m.abs() < 0.01,
            "inner hub edge must stay flat: {}",
            edge.elevation_m
        );

        // Sweeping macro biomes emerge beyond the hero hub across the 24 km continent.
        let mut max_alpine = 0.0f32;
        let mut has_desert = false;
        let mut has_jiangnan = false;
        let mut has_snow = false;
        for z in (-2_400..=2_400).step_by(120) {
            for x in (-2_400..=2_400).step_by(120) {
                let s = sample_song_macro_geology(42, x, z);
                max_alpine = max_alpine.max(s.elevation_m);
                if matches!(
                    s.biome,
                    SongMacroBiome::HexiRainShadowDesert | SongMacroBiome::RedrockBadlands
                ) {
                    has_desert = true;
                }
                if s.biome == SongMacroBiome::JiangnanAlluvial {
                    has_jiangnan = true;
                }
                if s.biome == SongMacroBiome::AlpineSnowPeak {
                    has_snow = true;
                }
            }
        }
        assert!(
            max_alpine > 280.0,
            "expected alpine cordillera > 280 m, got {max_alpine}"
        );
        assert!(
            has_snow,
            "expected snow-capped alpine peaks beyond northern corridor"
        );
        assert!(
            has_desert,
            "expected Hexi rain-shadow desert/badlands east of cordillera"
        );
        assert!(
            has_jiangnan,
            "expected Jiangnan alluvial basin south of Qinghe"
        );
    }

    #[test]
    fn geological_erosion_and_biome_ecology_metrics_are_physical_and_deterministic() {
        let mut r1 = RngService::new(2401);
        let (g1, t1, c1, k1) = GeoTerrainField::generate(2401, r1.stream(RngStreamId::World));
        let mut r2 = RngService::new(2401);
        let (g2, t2, c2, k2) = GeoTerrainField::generate(2401, r2.stream(RngStreamId::World));

        assert_eq!(g1.height_m, g2.height_m);
        assert_eq!(t1.len(), t2.len());
        assert_eq!(c1.len(), c2.len());
        assert_eq!(k1.len(), k2.len());

        let m = &g1.metrics;
        assert!(
            m.max_elevation_m >= 18.0 && m.max_elevation_m <= 34.0,
            "alpine peaks must reach realistic relief, got {:.2} m",
            m.max_elevation_m
        );
        assert!(
            m.max_flow_accum_cells >= 25.0,
            "Stream Power Law D8 flow must accumulate dendritic channels, got {}",
            m.max_flow_accum_cells
        );
        assert!(
            m.shannon_biome_diversity >= 1.45,
            "multi-biome geological terrain must exhibit high Shannon diversity H', got {:.3}",
            m.shannon_biome_diversity
        );
        assert!(
            m.shannon_tree_diversity >= 0.85,
            "ecological forest must mix multiple species across elevation zones, got {:.3}",
            m.shannon_tree_diversity
        );
        // Verify all 4 major landforms exist simultaneously: snow peaks, river, dunes, oasis!
        assert!(m.biome_pct[GeoBiome::AlpineSnowPeak as usize] > 1.0);
        assert!(m.biome_pct[GeoBiome::RiverChannel as usize] > 2.0);
        assert!(m.biome_pct[GeoBiome::DesertDune as usize] > 10.0);
        assert!(m.biome_pct[GeoBiome::DesertOasis as usize] > 0.5);
        assert!(m.biome_pct[GeoBiome::MontaneConifer as usize] > 3.0);
    }

    #[test]
    fn w12_forest_grove_noise_and_biome_species_are_deterministic_and_diverse() {
        let mut min_bps = u16::MAX;
        let mut max_bps = 0u16;
        for z in (-600..=600).step_by(32) {
            for x in (-600..=600).step_by(32) {
                let d1 = sample_forest_grove_density_bps(42, x, z);
                let d2 = sample_forest_grove_density_bps(42, x, z);
                assert_eq!(d1, d2);
                assert!(d1 <= 10_000);
                min_bps = min_bps.min(d1);
                max_bps = max_bps.max(d1);
            }
        }
        assert!(
            max_bps - min_bps >= 3_500,
            "grove noise must create both open glades and dense woodlands (min={min_bps}, max={max_bps})"
        );

        let mut jiangnan_kinds = [false; 8];
        for i in 0..120u64 {
            let k = pick_song_biome_tree_kind(
                SongMacroBiome::JiangnanAlluvial,
                22,
                8_200,
                19,
                jianghu_core::rng::mix_u64(42 ^ i),
            );
            jiangnan_kinds[k as usize] = true;
        }
        assert!(jiangnan_kinds[TreeKind::Willow as usize]);
        assert!(jiangnan_kinds[TreeKind::PeachBlossom as usize]);
        assert!(jiangnan_kinds[TreeKind::Ginkgo as usize]);
        assert!(jiangnan_kinds[TreeKind::Maple as usize]);
    }
}
