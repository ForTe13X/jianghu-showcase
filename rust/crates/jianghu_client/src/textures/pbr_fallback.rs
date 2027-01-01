//! Deterministic clean-clone procedural PBR triple & Song prop fallback synthesizer (`SYS-01`/`VIS-01`).
//!
//! When gitignored high-res `.ktx2` maps or `pbr/props/*.glb` models are absent on a clean clone
//! (and no `rust/assets/pbr/portable/` drop-in pack is installed), this module synthesizes rich,
//! tileable or clamped `128x128` PBR image triples:
//! - Calibrated sRGB albedo with authentic Song architectural/botanical micro-grain (zero flat clay)
//! - Unit-length Sobel tangent-space OpenGL normal map (`Rgba8Unorm`, linear, `+Y` up)
//! - Calibrated linear ARM map (`R = AO`, `G = perceptual_roughness`, `B = metallic`)
//!
//! Also synthesizes safe multi-part procedural `WorldAsset` props for the 4 gitignored `pbr/props/*.glb` slots.

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

/// Procedural PBR fallback texture resolution (fast startup, rich micro-grain detail).
pub const FALLBACK_PBR_SIZE: u32 = 128;

/// Synthesized `(albedo sRGB, OpenGL normal linear, ARM linear)` image triple.
pub struct ProceduralPbrTripleImages {
    pub diffuse: Image,
    pub normal: Image,
    pub arm: Image,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MaterialArchetype {
    GrassMeadow,
    ForestEarth,
    AshlarStone,
    GlazedCeramic,
    RedBrick,
    PlasterLimewash,
    WoodTimber,
    TreeBark,
    FoliageSpray,
    FabricLeather,
    ForgedMetal,
    WeatheringDecal,
}

#[derive(Clone, Copy)]
struct MaterialRecipe {
    archetype: MaterialArchetype,
    base_rgb: [f32; 3],
    accent_rgb: [f32; 3],
    rough_base: f32,
    rough_span: f32,
    metallic: f32,
    normal_strength: f32,
    freq: i32,
}

/// Deterministic FNV-1a 32-bit seed from an asset stem.
#[inline]
fn stem_seed(stem: &str) -> u32 {
    let mut h = 2_166_136_261u32;
    for b in stem.bytes() {
        h ^= u32::from(b);
        h = h.wrapping_mul(16_777_619);
    }
    h
}

/// Deterministic cross-platform integer PCG hash returning `[0.0, 1.0)`.
#[inline]
fn pcg_u32(v: u32) -> u32 {
    let state = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((state >> ((state >> 28).wrapping_add(4))) ^ state).wrapping_mul(277_803_737);
    (word >> 22) ^ word
}

#[inline]
fn hash2_seeded(x: i32, y: i32, seed: u32) -> f32 {
    let ix = x as u32;
    let iy = y as u32;
    let h = pcg_u32(ix ^ pcg_u32(iy.wrapping_add(0x9e37_79b9)) ^ seed);
    (h & 0x00FF_FFFF) as f32 * (1.0 / 16_777_216.0)
}

fn tile_noise(u: f32, v: f32, period: i32, seed: u32) -> f32 {
    let p = period.max(1);
    let x = u * p as f32;
    let y = v * p as f32;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let x0 = ix.rem_euclid(p);
    let x1 = (ix + 1).rem_euclid(p);
    let y0 = iy.rem_euclid(p);
    let y1 = (iy + 1).rem_euclid(p);
    let a = hash2_seeded(x0, y0, seed);
    let b = hash2_seeded(x1, y0, seed);
    let c = hash2_seeded(x0, y1, seed);
    let d = hash2_seeded(x1, y1, seed);
    let ab = a + (b - a) * sx;
    let cd = c + (d - c) * sx;
    ab + (cd - ab) * sy
}

fn fbm_tile(u: f32, v: f32, base: i32, seed: u32) -> f32 {
    tile_noise(u, v, base, seed) * 0.54
        + tile_noise(u, v, base * 2, seed.wrapping_add(101)) * 0.30
        + tile_noise(u, v, base * 4, seed.wrapping_add(313)) * 0.16
}

fn recipe_for_stem(stem: &str) -> MaterialRecipe {
    let s = stem.to_ascii_lowercase();
    if s.contains("spray") || s.contains("bough") || s.contains("understory") {
        let birch = s.contains("birch");
        return MaterialRecipe {
            archetype: MaterialArchetype::FoliageSpray,
            base_rgb: if birch {
                [0.24, 0.38, 0.18]
            } else if s.contains("understory") {
                [0.26, 0.34, 0.16]
            } else {
                [0.18, 0.33, 0.15]
            },
            accent_rgb: if birch {
                [0.42, 0.52, 0.24]
            } else {
                [0.32, 0.44, 0.20]
            },
            rough_base: 0.66,
            rough_span: 0.18,
            metallic: 0.0,
            normal_strength: 2.2,
            freq: 8,
        };
    }
    if s.contains("curb-gutter")
        || s.contains("leaf-scatter")
        || s.contains("plinth-moss")
        || s.contains("plinth-damp")
        || s.contains("mud-track")
        || s.contains("puddle")
    {
        let (base_rgb, accent_rgb, rough_base) = if s.contains("moss") {
            ([0.16, 0.26, 0.12], [0.28, 0.35, 0.16], 0.86)
        } else if s.contains("leaf") {
            ([0.46, 0.31, 0.14], [0.64, 0.42, 0.16], 0.78)
        } else if s.contains("puddle") {
            ([0.14, 0.20, 0.22], [0.22, 0.28, 0.30], 0.16)
        } else if s.contains("damp") {
            ([0.16, 0.15, 0.13], [0.24, 0.22, 0.19], 0.42)
        } else {
            ([0.24, 0.20, 0.15], [0.34, 0.28, 0.21], 0.88)
        };
        return MaterialRecipe {
            archetype: MaterialArchetype::WeatheringDecal,
            base_rgb,
            accent_rgb,
            rough_base,
            rough_span: 0.18,
            metallic: 0.0,
            normal_strength: 1.8,
            freq: 8,
        };
    }
    if s.contains("steel") || s.contains("bronze") || s.contains("brass") || s.contains("shanwen") {
        let (base_rgb, accent_rgb, rough_base, metallic) = if s.contains("brass") {
            ([0.76, 0.61, 0.30], [0.58, 0.45, 0.21], 0.30, 0.90)
        } else if s.contains("bronze") {
            // Warm antique cast Song bronze with subtle patina (never murky greenish!)
            ([0.62, 0.48, 0.28], [0.46, 0.38, 0.24], 0.36, 0.86)
        } else if s.contains("shanwen") {
            ([0.42, 0.44, 0.48], [0.68, 0.58, 0.34], 0.32, 0.88)
        } else {
            ([0.58, 0.61, 0.65], [0.42, 0.45, 0.49], 0.28, 0.92)
        };
        return MaterialRecipe {
            archetype: MaterialArchetype::ForgedMetal,
            base_rgb,
            accent_rgb,
            rough_base,
            rough_span: 0.16,
            metallic,
            normal_strength: 2.8,
            freq: 10,
        };
    }
    if s.contains("roof")
        || s.contains("kawara")
        || s.contains("glazed")
        || s.contains("celadon")
        || s.contains("quarry")
        || s.contains("terrazzo")
    {
        let (base_rgb, accent_rgb, rough_base) = if s.contains("celadon") {
            ([0.44, 0.58, 0.53], [0.58, 0.69, 0.64], 0.48)
        } else if s.contains("glazed") {
            ([0.24, 0.31, 0.35], [0.34, 0.42, 0.46], 0.80)
        } else if s.contains("terrazzo") {
            ([0.64, 0.61, 0.56], [0.48, 0.46, 0.42], 0.64)
        } else if s.contains("quarry") {
            ([0.44, 0.32, 0.25], [0.34, 0.24, 0.19], 0.80)
        } else {
            ([0.23, 0.26, 0.29], [0.33, 0.36, 0.40], 0.84)
        };
        return MaterialRecipe {
            archetype: MaterialArchetype::GlazedCeramic,
            base_rgb,
            accent_rgb,
            rough_base,
            rough_span: 0.14,
            metallic: 0.0,
            normal_strength: 3.2,
            freq: 8,
        };
    }
    if s.contains("red_brick") || s.contains("brick") {
        return MaterialRecipe {
            archetype: MaterialArchetype::RedBrick,
            base_rgb: [0.48, 0.25, 0.19],
            accent_rgb: [0.36, 0.19, 0.15],
            rough_base: 0.84,
            rough_span: 0.12,
            metallic: 0.0,
            normal_strength: 3.0,
            freq: 8,
        };
    }
    if s.contains("plaster") || s.contains("limewash") {
        return MaterialRecipe {
            archetype: MaterialArchetype::PlasterLimewash,
            base_rgb: [0.76, 0.72, 0.64],
            accent_rgb: [0.56, 0.51, 0.43],
            rough_base: 0.87,
            rough_span: 0.10,
            metallic: 0.0,
            normal_strength: 1.8,
            freq: 6,
        };
    }
    if s.contains("bark") {
        let birch = s.contains("birch");
        return MaterialRecipe {
            archetype: MaterialArchetype::TreeBark,
            base_rgb: if birch {
                [0.72, 0.69, 0.63]
            } else {
                [0.37, 0.29, 0.21]
            },
            accent_rgb: if birch {
                [0.20, 0.18, 0.15]
            } else {
                [0.10, 0.075, 0.055]
            },
            rough_base: 0.88,
            rough_span: 0.10,
            metallic: 0.0,
            normal_strength: 2.8,
            freq: 8,
        };
    }
    if s.contains("wood")
        || s.contains("plank")
        || s.contains("oak")
        || s.contains("parquet")
        || s.contains("timber")
        || s.contains("lacquer")
    {
        let (base_rgb, accent_rgb, rough_base) = if s.contains("lacquer") {
            ([0.36, 0.15, 0.11], [0.24, 0.10, 0.08], 0.66)
        } else if s.contains("harbor") || s.contains("weathered") {
            ([0.34, 0.28, 0.22], [0.24, 0.20, 0.16], 0.86)
        } else if s.contains("parquet") {
            ([0.48, 0.34, 0.21], [0.36, 0.24, 0.14], 0.74)
        } else {
            ([0.44, 0.32, 0.20], [0.31, 0.22, 0.13], 0.82)
        };
        return MaterialRecipe {
            archetype: MaterialArchetype::WoodTimber,
            base_rgb,
            accent_rgb,
            rough_base,
            rough_span: 0.16,
            metallic: 0.0,
            normal_strength: 2.6,
            freq: 8,
        };
    }
    if s.contains("brocade")
        || s.contains("twill")
        || s.contains("knit")
        || s.contains("leather")
        || s.contains("fur")
        || s.contains("parasol")
    {
        let (base_rgb, accent_rgb, rough_base) = if s.contains("leather") {
            ([0.34, 0.22, 0.14], [0.24, 0.15, 0.10], 0.72)
        } else if s.contains("brocade") || s.contains("parasol") {
            ([0.56, 0.46, 0.34], [0.42, 0.34, 0.24], 0.80)
        } else if s.contains("fur") {
            ([0.46, 0.38, 0.28], [0.30, 0.24, 0.18], 0.88)
        } else {
            ([0.58, 0.54, 0.46], [0.46, 0.42, 0.35], 0.88)
        };
        return MaterialRecipe {
            archetype: MaterialArchetype::FabricLeather,
            base_rgb,
            accent_rgb,
            rough_base,
            rough_span: 0.14,
            metallic: 0.0,
            normal_strength: 2.0,
            freq: 12,
        };
    }
    if s.contains("grass") || s.contains("pasture") || s.contains("turf") {
        return MaterialRecipe {
            archetype: MaterialArchetype::GrassMeadow,
            base_rgb: [0.16, 0.25, 0.11],
            accent_rgb: [0.39, 0.49, 0.22],
            rough_base: 0.85,
            rough_span: 0.12,
            metallic: 0.0,
            normal_strength: 2.6,
            freq: 10,
        };
    }
    if s.contains("forest")
        || s.contains("woodland")
        || s.contains("loam")
        || s.contains("silt")
        || s.contains("mulch")
        || s.contains("mud")
        || s.contains("gravel")
    {
        let (base_rgb, accent_rgb) = if s.contains("gravel") {
            ([0.50, 0.46, 0.39], [0.38, 0.35, 0.30])
        } else if s.contains("silt") {
            ([0.34, 0.33, 0.27], [0.24, 0.25, 0.20])
        } else {
            ([0.32, 0.26, 0.19], [0.23, 0.19, 0.14])
        };
        return MaterialRecipe {
            archetype: MaterialArchetype::ForestEarth,
            base_rgb,
            accent_rgb,
            rough_base: 0.88,
            rough_span: 0.10,
            metallic: 0.0,
            normal_strength: 2.6,
            freq: 10,
        };
    }

    // Ashlar masonry, cliff strata, flagstones, setts, courtyard stone
    let (base_rgb, accent_rgb, rough_base) = if s.contains("mossy") {
        ([0.40, 0.42, 0.37], [0.25, 0.33, 0.21], 0.84)
    } else if s.contains("clay-setts") {
        ([0.48, 0.38, 0.30], [0.36, 0.28, 0.22], 0.86)
    } else if s.contains("cliff") || s.contains("granite") {
        ([0.42, 0.41, 0.39], [0.30, 0.30, 0.28], 0.88)
    } else if s.contains("limestone") || s.contains("ashlar") {
        ([0.58, 0.56, 0.51], [0.46, 0.44, 0.39], 0.86)
    } else {
        ([0.47, 0.47, 0.45], [0.35, 0.36, 0.35], 0.84)
    };
    MaterialRecipe {
        archetype: MaterialArchetype::AshlarStone,
        base_rgb,
        accent_rgb,
        rough_base,
        rough_span: 0.12,
        metallic: 0.0,
        // Calmed relief (`1.85` vs `3.1`) keeps ashlar & flagstones tactile without noisy high-freq clutter (`A2`)
        normal_strength: 1.85,
        freq: 8,
    }
}

/// Evaluates height `h in [0,1]`, albedo RGBA `[f32; 4]`, AO `[0,1]`, roughness `[0,1]`, metallic `[0,1]`.
fn sample_material_pixel(
    u: f32,
    v: f32,
    recipe: MaterialRecipe,
    seed: u32,
) -> (f32, [f32; 4], f32, f32, f32) {
    let n_coarse = fbm_tile(u, v, recipe.freq, seed);
    let n_fine = tile_noise(u, v, recipe.freq * 4, seed.wrapping_add(733));
    let n_micro = tile_noise(u, v, recipe.freq * 8, seed.wrapping_add(1499));
    let mix_c = |a: [f32; 3], b: [f32; 3], t: f32| -> [f32; 3] {
        let k = t.clamp(0.0, 1.0);
        [
            a[0] + (b[0] - a[0]) * k,
            a[1] + (b[1] - a[1]) * k,
            a[2] + (b[2] - a[2]) * k,
        ]
    };

    match recipe.archetype {
        MaterialArchetype::AshlarStone => {
            let rows = 4.0f32;
            let cols = 2.0f32;
            let ry = (v * rows).floor() as i32;
            let shift = if ry.rem_euclid(2) == 0 { 0.0 } else { 0.5 };
            let cx = (u * cols + shift).floor() as i32;
            let lu = (u * cols + shift).fract();
            let lv = (v * rows).fract();
            let jx = lu.min(1.0 - lu);
            let jy = lv.min(1.0 - lv);
            let edge = (jx * 0.5).min(jy);
            let bevel = (edge / 0.085).clamp(0.0, 1.0);
            let block_var =
                hash2_seeded(cx.rem_euclid(cols as i32), ry.rem_euclid(rows as i32), seed);
            let h = (0.30 + 0.50 * bevel + (n_coarse - 0.5) * 0.13 + (n_fine - 0.5) * 0.06)
                .clamp(0.0, 1.0);
            let stone_col = mix_c(
                recipe.base_rgb,
                recipe.accent_rgb,
                block_var * 0.45 + n_coarse * 0.35,
            );
            let mortar = [
                recipe.accent_rgb[0] * 0.74,
                recipe.accent_rgb[1] * 0.74,
                recipe.accent_rgb[2] * 0.72,
            ];
            let rgb = mix_c(mortar, stone_col, bevel);
            let grain = 0.94 + n_fine * 0.09 + (n_micro - 0.5) * 0.05;
            let ao = (0.64 + 0.36 * bevel * (0.88 + 0.12 * n_coarse)).clamp(0.48, 1.0);
            let rough =
                (recipe.rough_base + (0.5 - n_coarse) * recipe.rough_span + (1.0 - bevel) * 0.10)
                    .clamp(0.28, 0.96);
            (
                h,
                [rgb[0] * grain, rgb[1] * grain, rgb[2] * grain, 1.0],
                ao,
                rough,
                recipe.metallic,
            )
        }
        MaterialArchetype::RedBrick => {
            let rows = 8.0f32;
            let cols = 4.0f32;
            let ry = (v * rows).floor() as i32;
            let shift = if ry.rem_euclid(2) == 0 { 0.0 } else { 0.5 };
            let cx = (u * cols + shift).floor() as i32;
            let lu = (u * cols + shift).fract();
            let lv = (v * rows).fract();
            let edge = (lu.min(1.0 - lu) * 0.6).min(lv.min(1.0 - lv));
            let bevel = (edge / 0.08).clamp(0.0, 1.0);
            let brick_var =
                hash2_seeded(cx.rem_euclid(cols as i32), ry.rem_euclid(rows as i32), seed);
            let h = (0.14 + 0.70 * bevel + (n_fine - 0.5) * 0.14).clamp(0.0, 1.0);
            let brick_col = mix_c(
                recipe.base_rgb,
                recipe.accent_rgb,
                brick_var * 0.7 + n_coarse * 0.3,
            );
            let mortar = [0.56, 0.53, 0.47];
            let rgb = mix_c(mortar, brick_col, bevel);
            let grain = 0.92 + (n_micro - 0.5) * 0.14;
            let ao = (0.55 + 0.45 * bevel).clamp(0.42, 1.0);
            let rough = (recipe.rough_base + (0.5 - n_fine) * recipe.rough_span).clamp(0.45, 0.96);
            (
                h,
                [rgb[0] * grain, rgb[1] * grain, rgb[2] * grain, 1.0],
                ao,
                rough,
                0.0,
            )
        }
        MaterialArchetype::GlazedCeramic => {
            // Scalloped Song barrel roof tile courses with subtle glaze micro-crazing
            let course_u = (u * 6.0).fract();
            let course_v = (v * 5.0).fract();
            let arch = (course_u * std::f32::consts::PI).sin().powf(0.75);
            let lap = (course_v / 0.16).clamp(0.0, 1.0);
            let h = (0.20 + 0.55 * arch * lap + (n_coarse - 0.5) * 0.12 + (n_fine - 0.5) * 0.06)
                .clamp(0.0, 1.0);
            let rgb = mix_c(
                recipe.accent_rgb,
                recipe.base_rgb,
                0.25 + 0.55 * arch + 0.20 * n_coarse,
            );
            let shade = (0.64 + 0.44 * lap * (0.45 + 0.55 * arch)) * (0.92 + 0.16 * n_fine);
            let ao = (0.58 + 0.42 * lap * (0.65 + 0.35 * arch)).clamp(0.45, 1.0);
            let rough =
                (recipe.rough_base + (1.0 - arch) * 0.12 + (n_coarse - 0.5) * recipe.rough_span)
                    .clamp(0.42, 0.94);
            (
                h,
                [rgb[0] * shade, rgb[1] * shade, rgb[2] * shade, 1.0],
                ao,
                rough,
                recipe.metallic,
            )
        }
        MaterialArchetype::PlasterLimewash => {
            let trowel = fbm_tile(u * 1.0, v * 0.5, 4, seed.wrapping_add(19));
            let sand = (n_micro - 0.5) * 0.14;
            let h = (0.48 + (trowel - 0.5) * 0.32 + (n_fine - 0.5) * 0.18 + sand).clamp(0.0, 1.0);
            let contrast_t = ((trowel - 0.5) * 1.85 + 0.5).clamp(0.0, 1.0);
            let rgb = mix_c(
                recipe.accent_rgb,
                recipe.base_rgb,
                0.18 + 0.66 * contrast_t + 0.16 * n_coarse,
            );
            let tone = 0.86 + 0.24 * contrast_t + (n_fine - 0.5) * 0.12 + sand * 0.4;
            let ao = (0.78 + 0.22 * contrast_t).clamp(0.60, 1.0);
            let rough = (recipe.rough_base + (0.5 - trowel) * recipe.rough_span).clamp(0.68, 0.96);
            (
                h,
                [rgb[0] * tone, rgb[1] * tone, rgb[2] * tone, 1.0],
                ao,
                rough,
                0.0,
            )
        }
        MaterialArchetype::WoodTimber => {
            let planks = 4.0f32;
            let py = (v * planks).floor() as i32;
            let lv = (v * planks).fract();
            let seam = (lv.min(1.0 - lv) / 0.055).clamp(0.0, 1.0);
            let plank_id = hash2_seeded(py.rem_euclid(planks as i32), 7, seed);
            let grain_wave = fbm_tile(u * 0.5 + plank_id * 0.37, v * 4.0, 6, seed.wrapping_add(55));
            let rings = ((grain_wave * 10.0 + u * 2.0).sin() * 0.5 + 0.5) * 0.5 + n_fine * 0.5;
            let h = (0.18 + 0.62 * seam + (rings - 0.5) * 0.18).clamp(0.0, 1.0);
            let wood_col = mix_c(
                recipe.accent_rgb,
                recipe.base_rgb,
                0.25 + 0.50 * rings + 0.25 * plank_id,
            );
            let rgb = [
                wood_col[0] * (0.42 + 0.58 * seam),
                wood_col[1] * (0.42 + 0.58 * seam),
                wood_col[2] * (0.42 + 0.58 * seam),
            ];
            let ao = (0.50 + 0.50 * seam).clamp(0.40, 1.0);
            let rough = (recipe.rough_base + (0.5 - rings) * recipe.rough_span).clamp(0.32, 0.92);
            (h, [rgb[0], rgb[1], rgb[2], 1.0], ao, rough, 0.0)
        }
        MaterialArchetype::TreeBark => {
            let ridge = fbm_tile(u * 3.0, v * 0.5, 6, seed);
            let ridge_hi = ((ridge - 0.5) * 2.2 + 0.5).clamp(0.0, 1.0);
            let fissure = (ridge_hi * ridge_hi).clamp(0.0, 1.0);
            let h = (0.10 + 0.76 * fissure + (n_fine - 0.5) * 0.14).clamp(0.0, 1.0);
            let rgb = mix_c(
                recipe.accent_rgb,
                recipe.base_rgb,
                fissure * 0.82 + n_fine * 0.18,
            );
            let shade = 0.64 + 0.62 * fissure;
            let ao = (0.42 + 0.58 * fissure).clamp(0.35, 1.0);
            let rough = (recipe.rough_base + (1.0 - fissure) * recipe.rough_span).clamp(0.70, 0.96);
            (
                h,
                [rgb[0] * shade, rgb[1] * shade, rgb[2] * shade, 1.0],
                ao,
                rough,
                0.0,
            )
        }
        MaterialArchetype::GrassMeadow => {
            let blade = tile_noise(u * 2.0, v * 0.5, 24, seed.wrapping_add(41));
            let tuft = fbm_tile(u, v, 8, seed);
            let blade_hi = ((blade - 0.5) * 2.1 + 0.5).clamp(0.0, 1.0);
            let h = (0.14 + 0.56 * blade_hi + 0.30 * tuft).clamp(0.0, 1.0);
            let rgb = mix_c(
                recipe.base_rgb,
                recipe.accent_rgb,
                0.30 * tuft + 0.55 * blade_hi + 0.15 * n_micro,
            );
            let shade = 0.72 + 0.52 * h;
            let ao = (0.52 + 0.48 * h).clamp(0.42, 1.0);
            let rough =
                (recipe.rough_base + (0.5 - blade_hi) * recipe.rough_span).clamp(0.68, 0.96);
            (
                h,
                [rgb[0] * shade, rgb[1] * shade, rgb[2] * shade, 1.0],
                ao,
                rough,
                0.0,
            )
        }
        MaterialArchetype::ForestEarth => {
            let pebble = tile_noise(u, v, 20, seed.wrapping_add(89));
            let pebble_hi = ((pebble - 0.5) * 1.9 + 0.5).clamp(0.0, 1.0);
            let h = (0.16 + 0.44 * n_coarse + 0.30 * pebble_hi + 0.10 * n_micro).clamp(0.0, 1.0);
            let rgb = mix_c(
                recipe.accent_rgb,
                recipe.base_rgb,
                0.45 * n_coarse + 0.40 * pebble_hi + 0.15 * n_micro,
            );
            let shade = 0.72 + 0.54 * h;
            let ao = (0.54 + 0.46 * h).clamp(0.42, 1.0);
            let rough =
                (recipe.rough_base + (0.5 - pebble_hi) * recipe.rough_span).clamp(0.72, 0.96);
            (
                h,
                [rgb[0] * shade, rgb[1] * shade, rgb[2] * shade, 1.0],
                ao,
                rough,
                0.0,
            )
        }
        MaterialArchetype::FabricLeather => {
            let warp = (u * 48.0 * std::f32::consts::TAU).sin() * 0.5 + 0.5;
            let weft = (v * 48.0 * std::f32::consts::TAU).sin() * 0.5 + 0.5;
            let twill = ((u + v) * 24.0 * std::f32::consts::TAU).sin() * 0.5 + 0.5;
            let weave = warp * 0.35 + weft * 0.35 + twill * 0.30;
            let h = (0.24 + 0.52 * weave + (n_coarse - 0.5) * 0.24).clamp(0.0, 1.0);
            let rgb = mix_c(
                recipe.accent_rgb,
                recipe.base_rgb,
                0.20 + 0.60 * weave + 0.20 * n_coarse,
            );
            let shade = 0.78 + 0.44 * weave;
            let ao = (0.70 + 0.30 * weave).clamp(0.56, 1.0);
            let rough = (recipe.rough_base + (0.5 - weave) * recipe.rough_span).clamp(0.42, 0.94);
            (
                h,
                [rgb[0] * shade, rgb[1] * shade, rgb[2] * shade, 1.0],
                ao,
                rough,
                0.0,
            )
        }
        MaterialArchetype::ForgedMetal => {
            // Subtle lamellar / hammered metallic dimple grain
            let scale_u = (u * 8.0).fract() - 0.5;
            let scale_v = (v * 8.0).fract() - 0.5;
            let lamellar =
                (1.0 - (scale_u * scale_u + scale_v * scale_v).sqrt() * 1.45).clamp(0.0, 1.0);
            let h = (0.22 + 0.48 * lamellar + 0.20 * n_coarse + 0.10 * n_micro).clamp(0.0, 1.0);
            let rgb = mix_c(
                recipe.accent_rgb,
                recipe.base_rgb,
                0.20 + 0.60 * lamellar + 0.20 * n_fine,
            );
            let shade = 0.62 + 0.64 * lamellar;
            let ao = (0.58 + 0.42 * lamellar).clamp(0.46, 1.0);
            let rough =
                (recipe.rough_base + (0.5 - n_coarse) * recipe.rough_span).clamp(0.18, 0.62);
            (
                h,
                [rgb[0] * shade, rgb[1] * shade, rgb[2] * shade, 1.0],
                ao,
                rough,
                recipe.metallic,
            )
        }
        MaterialArchetype::FoliageSpray => {
            // Clamped organic branching leaf cluster with real alpha cutout gaps!
            let px = u * 2.0 - 1.0;
            let py = v * 2.0 - 1.0;
            let stem_w = 0.045 * (0.5 + 0.5 * v);
            let stem_curve = (v * 4.2).sin() * 0.08;
            let on_stem = (px - stem_curve).abs() < stem_w && v > 0.12 && v < 0.98;
            let mut leaf_mask = 0.0f32;
            let mut leaf_shade = 0.5f32;
            // 11 organic overlapping botanical leaves arranged along the twig
            for k in 0..11 {
                let fk = k as f32;
                let side = if k % 2 == 0 { -1.0 } else { 1.0 };
                let lx = side * (0.14 + hash2_seeded(k, 3, seed) * 0.44);
                let ly = -0.70 + (fk / 10.0) * 1.32 + (hash2_seeded(k, 9, seed) - 0.5) * 0.12;
                let ang = side * (0.45 + hash2_seeded(k, 17, seed) * 0.55);
                let dx = px - lx;
                let dy = py - ly;
                let rx = dx * ang.cos() + dy * ang.sin();
                let ry = -dx * ang.sin() + dy * ang.cos();
                let d = ((rx / 0.24).powi(2) + (ry / 0.13).powi(2)).sqrt();
                let edge_n = (n_fine - 0.5) * 0.16;
                let m = ((1.0 - (d + edge_n)) * 5.0).clamp(0.0, 1.0);
                if m > leaf_mask {
                    leaf_mask = m;
                    leaf_shade = 0.35
                        + 0.65 * (1.0 - d.clamp(0.0, 1.0))
                        + (hash2_seeded(k, 29, seed) - 0.5) * 0.25;
                }
            }
            let alpha = if on_stem { 1.0 } else { leaf_mask };
            let rgb = if on_stem && leaf_mask < 0.4 {
                [0.26, 0.20, 0.13]
            } else {
                mix_c(
                    recipe.base_rgb,
                    recipe.accent_rgb,
                    (leaf_shade * 0.75 + n_coarse * 0.25).clamp(0.0, 1.0),
                )
            };
            let shade = if on_stem && leaf_mask < 0.4 {
                0.85 + 0.25 * n_fine
            } else {
                0.66 + 0.64 * leaf_shade * (0.75 + 0.50 * n_coarse)
            };
            let h = (0.20 + 0.68 * alpha * (0.65 + 0.35 * leaf_shade)).clamp(0.0, 1.0);
            let ao = (0.60 + 0.40 * leaf_shade).clamp(0.45, 1.0);
            let rough = (recipe.rough_base + (0.5 - n_fine) * recipe.rough_span).clamp(0.42, 0.90);
            (
                h,
                [rgb[0] * shade, rgb[1] * shade, rgb[2] * shade, alpha],
                ao,
                rough,
                0.0,
            )
        }
        MaterialArchetype::WeatheringDecal => {
            // Soft radially-feathered weathering patch (guaranteed zero square-border sticker seam)
            let dx = u * 2.0 - 1.0;
            let dy = v * 2.0 - 1.0;
            let r = (dx * dx + dy * dy).sqrt();
            let edge_fade = ((0.94 - r) / 0.46).clamp(0.0, 1.0);
            let patch = (edge_fade * edge_fade * (0.45 + 0.85 * n_coarse)).clamp(0.0, 0.88);
            let alpha = if r > 0.96 { 0.0 } else { patch };
            let rgb = mix_c(
                recipe.base_rgb,
                recipe.accent_rgb,
                0.5 * n_coarse + 0.5 * n_fine,
            );
            let shade = 0.64 + 0.62 * n_coarse;
            let h = (0.35 + 0.50 * n_coarse + 0.15 * n_micro).clamp(0.0, 1.0);
            let ao = (0.70 + 0.30 * (1.0 - patch * 0.4)).clamp(0.50, 1.0);
            let rough = (recipe.rough_base + (0.5 - n_fine) * recipe.rough_span).clamp(0.12, 0.96);
            (
                h,
                [rgb[0] * shade, rgb[1] * shade, rgb[2] * shade, alpha],
                ao,
                rough,
                0.0,
            )
        }
    }
}

fn build_sobel_normal_map(
    heights: &[f32],
    size: u32,
    strength: f32,
    mode: ImageAddressMode,
) -> Vec<u8> {
    let s = size as i32;
    let sample = |x: i32, y: i32| -> f32 {
        let (sx, sy) = if mode == ImageAddressMode::Repeat {
            (x.rem_euclid(s), y.rem_euclid(s))
        } else {
            (x.clamp(0, s - 1), y.clamp(0, s - 1))
        };
        heights[(sy as u32 * size + sx as u32) as usize]
    };

    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..s {
        for x in 0..s {
            let tl = sample(x - 1, y - 1);
            let t = sample(x, y - 1);
            let tr = sample(x + 1, y - 1);
            let l = sample(x - 1, y);
            let r = sample(x + 1, y);
            let bl = sample(x - 1, y + 1);
            let b = sample(x, y + 1);
            let br = sample(x + 1, y + 1);

            let dx = (tr + 2.0 * r + br) - (tl + 2.0 * l + bl);
            let dy = (bl + 2.0 * b + br) - (tl + 2.0 * t + tr);
            // OpenGL tangent-space normal convention (+Y up, matching `-nor_gl.ktx2`),
            // slope-clamped so steep furrows stay strictly forward-facing (`nz >= 0.24`).
            let gx = (-dx * strength).clamp(-2.8, 2.8);
            let gy = (dy * strength).clamp(-2.8, 2.8);
            let n = Vec3::new(gx, gy, 1.0).normalize();
            out.push(((n.x * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8);
            out.push(((n.y * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8);
            out.push(((n.z * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8);
            out.push(255);
        }
    }
    out
}

fn wrap_image(data: Vec<u8>, size: u32, format: TextureFormat, mode: ImageAddressMode) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: mode,
        address_mode_v: mode,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    img
}

/// Deterministically synthesizes a rich `128x128` PBR triple (`albedo`, unit-length Sobel `normal`,
/// calibrated `ARM`) for any gitignored PBR material stem.
pub fn synthesize_pbr_triple(stem: &str, mode: ImageAddressMode) -> ProceduralPbrTripleImages {
    let size = FALLBACK_PBR_SIZE;
    let recipe = recipe_for_stem(stem);
    let seed = stem_seed(stem);
    let px_count = (size * size) as usize;
    let mut heights = Vec::with_capacity(px_count);
    let mut diff_bytes = Vec::with_capacity(px_count * 4);
    let mut arm_bytes = Vec::with_capacity(px_count * 4);

    let inv = 1.0 / size as f32;
    for y in 0..size {
        let v = (y as f32 + 0.5) * inv;
        for x in 0..size {
            let u = (x as f32 + 0.5) * inv;
            let (h, rgba, ao, rough, metal) = sample_material_pixel(u, v, recipe, seed);
            heights.push(h);
            diff_bytes.push((rgba[0].clamp(0.0, 1.0) * 255.0).round() as u8);
            diff_bytes.push((rgba[1].clamp(0.0, 1.0) * 255.0).round() as u8);
            diff_bytes.push((rgba[2].clamp(0.0, 1.0) * 255.0).round() as u8);
            diff_bytes.push((rgba[3].clamp(0.0, 1.0) * 255.0).round() as u8);

            arm_bytes.push((ao.clamp(0.0, 1.0) * 255.0).round() as u8);
            arm_bytes.push((rough.clamp(0.0, 1.0) * 255.0).round() as u8);
            arm_bytes.push((metal.clamp(0.0, 1.0) * 255.0).round() as u8);
            arm_bytes.push(255);
        }
    }

    let norm_bytes = build_sobel_normal_map(&heights, size, recipe.normal_strength, mode);
    ProceduralPbrTripleImages {
        diffuse: wrap_image(diff_bytes, size, TextureFormat::Rgba8UnormSrgb, mode),
        normal: wrap_image(norm_bytes, size, TextureFormat::Rgba8Unorm, mode),
        arm: wrap_image(arm_bytes, size, TextureFormat::Rgba8Unorm, mode),
    }
}

/// Deterministically synthesizes a seamless multi-directional capillary-wave tangent-space water
/// normal map (`128x128`, linear `Rgba8Unorm`, `+Y` up) when `pbr/water-nor_gl.ktx2` is absent.
pub fn synthesize_water_normal_image() -> Image {
    let size = FALLBACK_PBR_SIZE;
    let mut heights = Vec::with_capacity((size * size) as usize);
    let tau = std::f32::consts::TAU;
    let inv = 1.0 / size as f32;
    let seed = stem_seed("song_water_normal");
    for y in 0..size {
        let v = y as f32 * inv;
        for x in 0..size {
            let u = x as f32 * inv;
            let w1 = ((u * 2.0 + v * 1.0) * tau).sin() * 0.28;
            let w2 = ((u * 3.0 - v * 2.0) * tau + 1.1).sin() * 0.22;
            let w3 = ((u * 5.0 + v * 4.0) * tau + 2.4).cos() * 0.14;
            let w4 = ((u * 7.0 - v * 6.0) * tau + 0.7).sin() * 0.08;
            let chop = (fbm_tile(u, v, 8, seed) - 0.5) * 0.28;
            heights.push((0.5 + w1 + w2 + w3 + w4 + chop).clamp(0.0, 1.0));
        }
    }
    let norm_bytes = build_sobel_normal_map(&heights, size, 2.1, ImageAddressMode::Repeat);
    wrap_image(
        norm_bytes,
        size,
        TextureFormat::Rgba8Unorm,
        ImageAddressMode::Repeat,
    )
}

/// Synthesizes a safe, clean-clone procedural `WorldAsset` for any absent `pbr/props/*.glb` prop
/// (`market-crates`, `gallery-stoneware`, `marsh-rug`, `river-print`) using `AssetServer::add`
/// so all mesh/material dependencies resolve cleanly with zero `AssetLoadError`s.
pub fn synthesize_fallback_prop_world(
    prop_name: &str,
    asset_server: &AssetServer,
) -> Handle<WorldAsset> {
    let mut w = World::new();
    match prop_name {
        "market-crates" => {
            let timber = asset_server.add(StandardMaterial {
                base_color: Color::srgb(0.46, 0.34, 0.22),
                perceptual_roughness: 0.88,
                reflectance: 0.22,
                ..default()
            });
            let trim = asset_server.add(StandardMaterial {
                base_color: Color::srgb(0.28, 0.21, 0.14),
                perceptual_roughness: 0.84,
                reflectance: 0.24,
                ..default()
            });
            let hemp = asset_server.add(StandardMaterial {
                base_color: Color::srgb(0.64, 0.56, 0.43),
                perceptual_roughness: 0.94,
                reflectance: 0.18,
                ..default()
            });
            let box_m = asset_server.add(Mesh::from(Cuboid::from_length(1.0)));
            let sack_m = asset_server.add(Mesh::from(Sphere::new(0.5)));
            // Main slatted wooden market crate resting cleanly at y = 0..0.44
            w.spawn((
                Mesh3d(box_m.clone()),
                MeshMaterial3d(timber.clone()),
                Transform::from_xyz(-0.08, 0.22, 0.0).with_scale(Vec3::new(0.54, 0.44, 0.42)),
            ));
            // Raised timber corner slats
            for sx in [-0.34f32, 0.18] {
                w.spawn((
                    Mesh3d(box_m.clone()),
                    MeshMaterial3d(trim.clone()),
                    Transform::from_xyz(sx, 0.22, 0.0).with_scale(Vec3::new(0.05, 0.46, 0.45)),
                ));
            }
            // Secondary angled cargo crate
            w.spawn((
                Mesh3d(box_m.clone()),
                MeshMaterial3d(timber),
                Transform::from_xyz(0.26, 0.16, 0.06)
                    .with_rotation(Quat::from_rotation_y(0.24))
                    .with_scale(Vec3::new(0.32, 0.32, 0.30)),
            ));
            // Tied grain sack resting atop main crate
            w.spawn((
                Mesh3d(sack_m),
                MeshMaterial3d(hemp),
                Transform::from_xyz(-0.08, 0.50, -0.02).with_scale(Vec3::new(0.36, 0.18, 0.28)),
            ));
        }
        "gallery-stoneware" => {
            let celadon = asset_server.add(StandardMaterial {
                base_color: Color::srgb(0.46, 0.58, 0.54),
                perceptual_roughness: 0.48,
                reflectance: 0.34,
                ..default()
            });
            let brown_glaze = asset_server.add(StandardMaterial {
                base_color: Color::srgb(0.34, 0.23, 0.16),
                perceptual_roughness: 0.52,
                reflectance: 0.32,
                ..default()
            });
            let stand_mat = asset_server.add(StandardMaterial {
                base_color: Color::srgb(0.24, 0.16, 0.11),
                perceptual_roughness: 0.82,
                reflectance: 0.24,
                ..default()
            });
            let cyl = asset_server.add(Mesh::from(Cylinder::new(0.5, 1.0)));
            let sph = asset_server.add(Mesh::from(Sphere::new(0.5)));
            // Low carved stand
            w.spawn((
                Mesh3d(cyl.clone()),
                MeshMaterial3d(stand_mat),
                Transform::from_xyz(0.0, 0.03, 0.0).with_scale(Vec3::new(0.38, 0.06, 0.38)),
            ));
            // Tall Longquan celadon vase (body + neck)
            w.spawn((
                Mesh3d(sph.clone()),
                MeshMaterial3d(celadon.clone()),
                Transform::from_xyz(-0.06, 0.18, -0.03).with_scale(Vec3::new(0.16, 0.24, 0.16)),
            ));
            w.spawn((
                Mesh3d(cyl.clone()),
                MeshMaterial3d(celadon),
                Transform::from_xyz(-0.06, 0.32, -0.03).with_scale(Vec3::new(0.07, 0.12, 0.07)),
            ));
            // Shouldered Jian-ware stoneware amphora jar
            w.spawn((
                Mesh3d(sph),
                MeshMaterial3d(brown_glaze.clone()),
                Transform::from_xyz(0.09, 0.14, 0.05).with_scale(Vec3::new(0.18, 0.18, 0.18)),
            ));
            w.spawn((
                Mesh3d(cyl),
                MeshMaterial3d(brown_glaze),
                Transform::from_xyz(0.09, 0.24, 0.05).with_scale(Vec3::new(0.08, 0.06, 0.08)),
            ));
        }
        "marsh-rug" => {
            let reed = asset_server.add(StandardMaterial {
                base_color: Color::srgb(0.52, 0.45, 0.34),
                perceptual_roughness: 0.92,
                reflectance: 0.18,
                ..default()
            });
            let border = asset_server.add(StandardMaterial {
                base_color: Color::srgb(0.24, 0.31, 0.36),
                perceptual_roughness: 0.90,
                reflectance: 0.20,
                ..default()
            });
            let box_m = asset_server.add(Mesh::from(Cuboid::from_length(1.0)));
            // Flat woven floor rug staying flush to the floor plane (zero obstruction!)
            w.spawn((
                Mesh3d(box_m.clone()),
                MeshMaterial3d(border),
                Transform::from_xyz(0.0, 0.006, 0.0).with_scale(Vec3::new(1.72, 0.012, 1.14)),
            ));
            w.spawn((
                Mesh3d(box_m),
                MeshMaterial3d(reed),
                Transform::from_xyz(0.0, 0.009, 0.0).with_scale(Vec3::new(1.52, 0.010, 0.94)),
            ));
        }
        "river-print" => {
            let frame_mat = asset_server.add(StandardMaterial {
                base_color: Color::srgb(0.24, 0.14, 0.09),
                perceptual_roughness: 0.80,
                reflectance: 0.24,
                ..default()
            });
            let paper_mat = asset_server.add(StandardMaterial {
                base_color: Color::srgb(0.76, 0.72, 0.62),
                perceptual_roughness: 0.90,
                reflectance: 0.18,
                ..default()
            });
            let ink_band = asset_server.add(StandardMaterial {
                base_color: Color::srgb(0.22, 0.27, 0.28),
                perceptual_roughness: 0.88,
                reflectance: 0.20,
                ..default()
            });
            let box_m = asset_server.add(Mesh::from(Cuboid::from_length(1.0)));
            // Wall-mounted horizontal framed Song river scroll facing +Z
            w.spawn((
                Mesh3d(box_m.clone()),
                MeshMaterial3d(frame_mat),
                Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(0.88, 0.54, 0.03)),
            ));
            w.spawn((
                Mesh3d(box_m.clone()),
                MeshMaterial3d(paper_mat),
                Transform::from_xyz(0.0, 0.0, 0.014).with_scale(Vec3::new(0.78, 0.44, 0.012)),
            ));
            w.spawn((
                Mesh3d(box_m),
                MeshMaterial3d(ink_band),
                Transform::from_xyz(0.0, -0.06, 0.020).with_scale(Vec3::new(0.70, 0.14, 0.006)),
            ));
        }
        _ => {
            let timber = asset_server.add(StandardMaterial {
                base_color: Color::srgb(0.44, 0.34, 0.24),
                perceptual_roughness: 0.88,
                reflectance: 0.22,
                ..default()
            });
            let box_m = asset_server.add(Mesh::from(Cuboid::from_length(1.0)));
            w.spawn((
                Mesh3d(box_m),
                MeshMaterial3d(timber),
                Transform::from_xyz(0.0, 0.20, 0.0).with_scale(Vec3::new(0.40, 0.40, 0.40)),
            ));
        }
    }
    asset_server.add(WorldAsset::new(w))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image_bytes(img: &Image) -> &[u8] {
        img.data.as_deref().expect("procedural image data present")
    }

    #[test]
    fn procedural_pbr_triples_have_unit_normals_non_uniform_albedo_and_calibrated_arm() {
        let stems: &[(&str, ImageAddressMode, bool)] = &[
            ("grass_ground", ImageAddressMode::Repeat, false),
            ("auditorium-plaster", ImageAddressMode::Repeat, false),
            ("song-cinema-ashlar-wall", ImageAddressMode::Repeat, false),
            ("song-cinema-glazed-tile", ImageAddressMode::Repeat, false),
            ("red_brick_03", ImageAddressMode::Repeat, false),
            ("song_lacquer_timber", ImageAddressMode::Repeat, false),
            ("oak-bark", ImageAddressMode::Repeat, false),
            ("char_song_brocade", ImageAddressMode::Repeat, false),
            ("song_forged_steel", ImageAddressMode::Repeat, true),
            ("song_verdigris_bronze", ImageAddressMode::Repeat, true),
            ("brass", ImageAddressMode::Repeat, true),
            ("char_shanwen_armor", ImageAddressMode::Repeat, true),
            ("song-cinema-flagstone", ImageAddressMode::Repeat, false),
            ("oak-spray", ImageAddressMode::ClampToEdge, false),
            ("curb-gutter-dirt-01", ImageAddressMode::ClampToEdge, false),
        ];

        for &(stem, mode, expect_metal) in stems {
            let triple = synthesize_pbr_triple(stem, mode);
            let diff = image_bytes(&triple.diffuse);
            let norm = image_bytes(&triple.normal);
            let arm = image_bytes(&triple.arm);
            let expected_len = (FALLBACK_PBR_SIZE * FALLBACK_PBR_SIZE * 4) as usize;
            assert_eq!(diff.len(), expected_len, "{stem} diffuse size");
            assert_eq!(norm.len(), expected_len, "{stem} normal size");
            assert_eq!(arm.len(), expected_len, "{stem} arm size");

            // 1. Albedo must be non-uniform (zero flat clay!)
            let mut sum_luma = 0.0f64;
            let mut sum_sq = 0.0f64;
            let mut opaque_count = 0usize;
            let mut transparent_count = 0usize;
            for px in diff.chunks_exact(4) {
                if px[3] >= 200 {
                    opaque_count += 1;
                } else if px[3] == 0 {
                    transparent_count += 1;
                }
                let luma = (0.2126 * f64::from(px[0])
                    + 0.7152 * f64::from(px[1])
                    + 0.0722 * f64::from(px[2]))
                    / 255.0;
                sum_luma += luma;
                sum_sq += luma * luma;
            }
            let n = (FALLBACK_PBR_SIZE * FALLBACK_PBR_SIZE) as f64;
            let mean = sum_luma / n;
            let std_dev = (sum_sq / n - mean * mean).max(0.0).sqrt();
            assert!(
                std_dev > 0.015,
                "{stem} albedo too flat (std_dev={std_dev:.4})"
            );
            if stem == "oak-spray" {
                assert!(opaque_count > 1_500 && transparent_count > 1_500);
            }
            if stem == "curb-gutter-dirt-01" {
                // Corner pixel of clamped decal must be fully transparent (zero square sticker edge)
                assert_eq!(diff[3], 0);
            }

            // 2. Every normal texel must decode to a unit-length tangent-space normal with real relief
            let mut max_len_err = 0.0f32;
            let mut max_xy = 0.0f32;
            for px in norm.chunks_exact(4) {
                let nx = (f32::from(px[0]) / 255.0) * 2.0 - 1.0;
                let ny = (f32::from(px[1]) / 255.0) * 2.0 - 1.0;
                let nz = (f32::from(px[2]) / 255.0) * 2.0 - 1.0;
                let len = (nx * nx + ny * ny + nz * nz).sqrt();
                max_len_err = max_len_err.max((len - 1.0).abs());
                max_xy = max_xy.max(nx.hypot(ny));
                assert!(nz > 0.10, "{stem} normal inverted/degenerate nz={nz}");
            }
            assert!(
                max_len_err < 0.03,
                "{stem} normal not unit-length (max_len_err={max_len_err:.4})"
            );
            assert!(
                max_xy > 0.06,
                "{stem} normal map is flat (max_xy={max_xy:.4})"
            );

            // 3. ARM calibration (metallic vs dielectric, reasonable roughness & AO)
            let mut metal_sum = 0u64;
            for px in arm.chunks_exact(4) {
                assert!(px[0] >= 80, "{stem} AO too dark: {}", px[0]);
                assert!(
                    (25..=250).contains(&px[1]),
                    "{stem} roughness out of bounds: {}",
                    px[1]
                );
                metal_sum += u64::from(px[2]);
            }
            let mean_metal = metal_sum as f64 / n;
            if expect_metal {
                assert!(
                    mean_metal > 180.0,
                    "{stem} expected metallic > 180, got {mean_metal:.1}"
                );
            } else {
                assert!(
                    mean_metal < 20.0,
                    "{stem} expected dielectric metal < 20, got {mean_metal:.1}"
                );
            }
        }
    }

    #[test]
    fn procedural_water_normal_map_is_unit_length_and_rippled() {
        let img = synthesize_water_normal_image();
        let bytes = image_bytes(&img);
        assert_eq!(
            bytes.len(),
            (FALLBACK_PBR_SIZE * FALLBACK_PBR_SIZE * 4) as usize
        );
        let mut max_xy = 0.0f32;
        for px in bytes.chunks_exact(4) {
            let nx = (f32::from(px[0]) / 255.0) * 2.0 - 1.0;
            let ny = (f32::from(px[1]) / 255.0) * 2.0 - 1.0;
            let nz = (f32::from(px[2]) / 255.0) * 2.0 - 1.0;
            let len = (nx * nx + ny * ny + nz * nz).sqrt();
            assert!((len - 1.0).abs() < 0.03);
            assert!(nz > 0.25);
            max_xy = max_xy.max(nx.hypot(ny));
        }
        assert!(
            max_xy > 0.12,
            "water normal must contain visible wave slope"
        );
    }

    #[test]
    fn brass_and_bronze_fallbacks_are_warm_metallic_and_ashlar_is_calm() {
        for stem in ["brass", "song_verdigris_bronze"] {
            let triple = synthesize_pbr_triple(stem, ImageAddressMode::Repeat);
            let diff = image_bytes(&triple.diffuse);
            let arm = image_bytes(&triple.arm);
            let n = (FALLBACK_PBR_SIZE * FALLBACK_PBR_SIZE) as f64;
            let (mut r_sum, mut g_sum, mut b_sum, mut m_sum) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
            for (d, a) in diff.chunks_exact(4).zip(arm.chunks_exact(4)) {
                r_sum += f64::from(d[0]);
                g_sum += f64::from(d[1]);
                b_sum += f64::from(d[2]);
                m_sum += f64::from(a[2]);
            }
            let (mr, mg, mb, mm) = (r_sum / n, g_sum / n, b_sum / n, m_sum / n);
            assert!(
                mr > mg && mg > mb,
                "{stem} must have warm bronze/brass hue (R={mr:.1} > G={mg:.1} > B={mb:.1}), never greenish"
            );
            assert!(mm > 200.0, "{stem} must be metallic (mean={mm:.1})");
        }

        let flag = synthesize_pbr_triple("song-cinema-flagstone", ImageAddressMode::Repeat);
        let diff = image_bytes(&flag.diffuse);
        let n = (FALLBACK_PBR_SIZE * FALLBACK_PBR_SIZE) as f64;
        let (mut sum, mut sq) = (0.0f64, 0.0f64);
        for px in diff.chunks_exact(4) {
            let y =
                (0.2126 * f64::from(px[0]) + 0.7152 * f64::from(px[1]) + 0.0722 * f64::from(px[2]))
                    / 255.0;
            sum += y;
            sq += y * y;
        }
        let mean = sum / n;
        let std_dev = (sq / n - mean * mean).max(0.0).sqrt();
        assert!(
            (0.018..=0.095).contains(&std_dev),
            "calmed AshlarStone fallback should avoid harsh tiling noise (std_dev={std_dev:.4})"
        );
    }

    #[test]
    fn w19_pbr_triple_and_fallbacks_prevent_double_roughness_dielectric_metal_and_plastic_rim() {
        use crate::textures::{PbrTriple, SongWeatheredFacadeMaterial, SongWetPavementMaterial};

        // 1. Verify `PbrTriple` factories stop double-roughness collapse, zero dielectric metallic,
        //    and clamp dielectric reflectance cleanly <= 0.34 (never Bevy default 0.50 plastic rim!).
        let triple = PbrTriple {
            diffuse: Handle::default(),
            normal: Handle::default(),
            arm: Handle::default(),
            diffuse_from_server: false,
            normal_from_server: false,
            arm_from_server: false,
        };
        let mut std_mats = Assets::<StandardMaterial>::default();
        let mut wet_mats = Assets::<SongWetPavementMaterial>::default();
        let mut fac_mats = Assets::<SongWeatheredFacadeMaterial>::default();

        // Matte stone/brick/roof/timber (`0.48..0.86` with accidental `0.02..0.18` dielectric metallic)
        for &(req_rough, req_metal) in &[
            (0.48_f32, 0.16_f32),
            (0.64, 0.04),
            (0.78, 0.02),
            (0.86, 0.0),
        ] {
            let h = triple.to_material(&mut std_mats, Color::WHITE, req_rough, req_metal);
            let m = std_mats.get(&h).unwrap();
            assert_eq!(
                m.metallic, 0.0,
                "dielectric ({req_rough}, {req_metal}) must zero metallic"
            );
            assert!(
                m.perceptual_roughness >= 0.94,
                "dielectric ({req_rough}) ARM roughness multiplier must stay >= 0.94 (got {})",
                m.perceptual_roughness
            );
            assert!(
                m.reflectance <= 0.34 && m.reflectance >= 0.16,
                "dielectric ({req_rough}) reflectance must sit in [0.16, 0.34] (got {})",
                m.reflectance
            );
        }

        // True forged metal (`metallic = 0.76`) retains full metallic response!
        let bronze_h = triple.to_material(&mut std_mats, Color::WHITE, 0.36, 0.76);
        let bronze = std_mats.get(&bronze_h).unwrap();
        assert!((bronze.metallic - 0.76).abs() < 1e-4);
        assert!(bronze.perceptual_roughness >= 0.74);

        // Wet pavement & weathered facade factories also prevent double-roughness & plastic rim!
        let wet_h = triple.to_wet_pavement_material(&mut wet_mats, Color::WHITE, 0.76, 0.04, 1.0);
        let wet = wet_mats.get(&wet_h).unwrap();
        assert_eq!(wet.base.metallic, 0.0);
        assert!((wet.base.perceptual_roughness - 1.0).abs() < 1e-4);
        assert!(wet.base.reflectance <= 0.24);

        let fac_h = triple.to_weathered_facade_material(
            &mut fac_mats,
            Color::WHITE,
            0.72,
            0.06,
            0.8,
            0.6,
            0.5,
            1.0,
            0.5,
            1.2,
            0.8,
        );
        let fac = fac_mats.get(&fac_h).unwrap();
        assert_eq!(fac.base.metallic, 0.0);
        assert!((fac.base.perceptual_roughness - 1.0).abs() < 1e-4);
        assert!(fac.base.reflectance <= 0.24);

        // 2. Fallback synthesized dry roof/brick/cobble/timber ARM maps have 0 metallic and dry
        //    mean roughness >= 0.78 (no rubber collapse on clean clones either!).
        for stem in [
            "song-cinema-glazed-tile",
            "roof_tiles",
            "red_brick_03",
            "corner-clay-setts",
            "door-timber",
            "auditorium-plaster",
        ] {
            let synth = synthesize_pbr_triple(stem, ImageAddressMode::Repeat);
            let arm = image_bytes(&synth.arm);
            let n = (FALLBACK_PBR_SIZE * FALLBACK_PBR_SIZE) as f64;
            let mean_r = arm
                .chunks_exact(4)
                .map(|p| f64::from(p[1]) / 255.0)
                .sum::<f64>()
                / n;
            let max_m = arm.chunks_exact(4).map(|p| p[2]).max().unwrap_or(0);
            assert_eq!(max_m, 0, "{stem} fallback ARM must have 0 metallic");
            assert!(
                mean_r >= 0.76,
                "{stem} fallback ARM dry mean roughness must be >= 0.76 (got {mean_r:.3})"
            );
        }
    }
}
