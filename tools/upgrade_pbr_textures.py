#!/usr/bin/env python3
r"""
M28 High-Resolution Photorealistic PBR Material Upgrade Pipeline (ADR-0016).

1. Curates 13 genuine scanned 512x512..2048x2048 Zstd KTX2 PBR triples from the sibling
   `E:\Dev\Bevy\survival-lab-audit\bevy-survival-lab\assets\kits\surfaces` library into
   `rust/assets/pbr/` (alluvial silt, fortress ashlar masonry, running-bond stone, quarry tiles,
   grand parquet, celadon terrazzo, field loam, deep bark, mulch, woven twill/knit, stitched leather).
2. Synthesizes 5 tileable 1024x1024..2048x2048 full-mipmap UASTC+Zstd KTX2 PBR triples
   (Diffuse sRGB + OpenGL Tangent Normal + AO/Roughness/Metallic) via NumPy + `toktx`:
     - `song_cliff_strata`   (2048x2048) stratified mountain granite/sandstone with crevices & lichen
     - `song_celadon_glaze`  (1024x1024) Longquan celadon porcelain floor tile with glaze craquelure
     - `song_forged_steel`   (1024x1024) folded Damascus/lamellar iron armor & weapons
     - `song_verdigris_bronze` (1024x1024) cast Song ritual bronze with recessed verdigris patina
     - `song_lacquer_timber` (1024x1024) cathedral-grain chestnut/cinnabar lacquered Song joinery
"""

from __future__ import annotations

import math
import os
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image

REPO_ROOT = Path(__file__).resolve().parent.parent
PBR_DIR = REPO_ROOT / "rust" / "assets" / "pbr"
SIBLING_SURFACES = Path(r"E:\Dev\Bevy\survival-lab-audit\bevy-survival-lab\assets\kits\surfaces")
TOKTX_EXE = Path(r"E:\Tools\ktx\bin\toktx.exe")
KTX_EXE = Path(r"E:\Tools\ktx\bin\ktx.exe")
SCRATCH_DIR = Path(r"E:\tmp\jianghu\pbr_bake")

CURATED_SIBLING_STEMS = [
    "natural-alluvial-silt",
    "exterior_wall_cladding_02",
    "mill-running-bond",
    "kitchen129-quarry",
    "cinema150-block-parquet",
    "living128-parquet",
    "terrazzo_tiles",
    "field-loam",
    "grounded-bark",
    "garden-mulch",
    "bank-tobacco-twill",
    "person-boot-leather",
    "person-everyday-knit",
]


def import_sibling_surfaces() -> int:
    copied = 0
    if not SIBLING_SURFACES.is_dir():
        print(f"[pbr] sibling surfaces dir missing ({SIBLING_SURFACES}), skipping import")
        return 0
    for stem in CURATED_SIBLING_STEMS:
        for suffix in ("Diffuse", "nor_gl", "arm"):
            src = SIBLING_SURFACES / f"{stem}-{suffix}.ktx2"
            dst = PBR_DIR / src.name
            if not src.is_file():
                print(f"[pbr] WARNING missing sibling file: {src}")
                continue
            if not dst.is_file() or dst.stat().st_size != src.stat().st_size:
                shutil.copy2(src, dst)
                copied += 1
    print(f"[pbr] imported/verified {len(CURATED_SIBLING_STEMS)} sibling PBR triples ({copied} copied)")
    return copied


def periodic_value_noise(n: int, period: int, seed: int) -> np.ndarray:
    """Fast vectorized seamless periodic value noise on an n x n grid."""
    rng = np.random.default_rng(seed)
    grid = rng.random((period, period), dtype=np.float32)
    coords = np.linspace(0.0, float(period), n, endpoint=False, dtype=np.float32)
    ix = np.floor(coords).astype(np.int32)
    fx = coords - ix
    sx = fx * fx * (3.0 - 2.0 * fx)
    ix0 = ix % period
    ix1 = (ix + 1) % period

    g00 = grid[np.ix_(ix0, ix0)]
    g10 = grid[np.ix_(ix0, ix1)]
    g01 = grid[np.ix_(ix1, ix0)]
    g11 = grid[np.ix_(ix1, ix1)]

    top = g00 + (g10 - g00) * sx[None, :]
    bot = g01 + (g11 - g01) * sx[None, :]
    return top + (bot - top) * sx[:, None]


def periodic_fbm(n: int, octaves: list[tuple[int, float]], seed: int) -> np.ndarray:
    acc = np.zeros((n, n), dtype=np.float32)
    w_sum = 0.0
    for i, (per, w) in enumerate(octaves):
        acc += periodic_value_noise(n, per, seed + i * 97) * w
        w_sum += w
    return acc / max(w_sum, 1e-6)


def periodic_aniso_noise(n: int, py: int, px: int, seed: int) -> np.ndarray:
    """Anisotropic seamless value noise (different frequency in Y vs X)."""
    rng = np.random.default_rng(seed)
    grid = rng.random((py, px), dtype=np.float32)
    cy = np.linspace(0.0, float(py), n, endpoint=False, dtype=np.float32)
    cx = np.linspace(0.0, float(px), n, endpoint=False, dtype=np.float32)
    iy = np.floor(cy).astype(np.int32)
    ix = np.floor(cx).astype(np.int32)
    fy = cy - iy
    fx = cx - ix
    sy = fy * fy * (3.0 - 2.0 * fy)
    sx = fx * fx * (3.0 - 2.0 * fx)
    iy0, iy1 = iy % py, (iy + 1) % py
    ix0, ix1 = ix % px, (ix + 1) % px
    g00 = grid[np.ix_(iy0, ix0)]
    g10 = grid[np.ix_(iy0, ix1)]
    g01 = grid[np.ix_(iy1, ix0)]
    g11 = grid[np.ix_(iy1, ix1)]
    top = g00 + (g10 - g00) * sx[None, :]
    bot = g01 + (g11 - g01) * sx[None, :]
    return top + (bot - top) * sy[:, None]


def height_to_normal_gl(h: np.ndarray, strength: float) -> np.ndarray:
    """Computes seamless OpenGL (+Y up) tangent-space normal map from heightfield [0..1]."""
    dx = (np.roll(h, -1, axis=1) - np.roll(h, 1, axis=1)) * 0.5 * strength
    dy = (np.roll(h, -1, axis=0) - np.roll(h, 1, axis=0)) * 0.5 * strength
    nx = -dx
    ny = dy  # OpenGL tangent space: +Y points upward (opposite image row +Y)
    nz = np.ones_like(h, dtype=np.float32)
    inv_len = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz + 1e-8)
    rgb = np.stack([nx * inv_len * 0.5 + 0.5, ny * inv_len * 0.5 + 0.5, nz * inv_len * 0.5 + 0.5], axis=-1)
    return np.clip(rgb * 255.0 + 0.5, 0, 255).astype(np.uint8)


def encode_ktx2(png_path: Path, out_ktx2: Path, is_srgb: bool, is_normal: bool = False) -> None:
    # Two-stage encode -> transcode to native GPU BC7 + Zstd so Bevy's built-in KTX2 loader
    # uploads all 3 channels (including full XYZ OpenGL tangent normals!) directly to Vulkan
    # with zero BC5 two-component swizzle corruption or runtime Basis transcoding dependency.
    tmp_uastc = SCRATCH_DIR / f"{out_ktx2.stem}.uastc.ktx2"
    cmd_enc = [
        str(TOKTX_EXE),
        "--t2",
        "--encode",
        "uastc",
        "--uastc_quality",
        "2",
        "--genmipmap",
        "--assign_oetf",
        "srgb" if is_srgb else "linear",
        str(tmp_uastc),
        str(png_path),
    ]
    res = subprocess.run(cmd_enc, capture_output=True, text=True)
    if res.returncode != 0:
        raise RuntimeError(f"toktx failed for {out_ktx2.name}: {res.stderr or res.stdout}")

    cmd_tc = [
        str(KTX_EXE),
        "transcode",
        "--target",
        "bc7",
        "--zstd",
        "12",
        str(tmp_uastc),
        str(out_ktx2),
    ]
    res2 = subprocess.run(cmd_tc, capture_output=True, text=True)
    if res2.returncode != 0:
        raise RuntimeError(f"ktx transcode (bc7) failed for {out_ktx2.name}: {res2.stderr or res2.stdout}")
    if tmp_uastc.is_file():
        tmp_uastc.unlink()


def save_and_encode_triple(
    stem: str,
    diff_u8: np.ndarray,
    norm_u8: np.ndarray,
    arm_u8: np.ndarray,
) -> None:
    SCRATCH_DIR.mkdir(parents=True, exist_ok=True)
    p_diff = SCRATCH_DIR / f"{stem}-Diffuse.png"
    p_norm = SCRATCH_DIR / f"{stem}-nor_gl.png"
    p_arm = SCRATCH_DIR / f"{stem}-arm.png"
    Image.fromarray(diff_u8, mode="RGB").save(p_diff)
    Image.fromarray(norm_u8, mode="RGB").save(p_norm)
    Image.fromarray(arm_u8, mode="RGB").save(p_arm)

    encode_ktx2(p_diff, PBR_DIR / f"{stem}-Diffuse.ktx2", is_srgb=True, is_normal=False)
    encode_ktx2(p_norm, PBR_DIR / f"{stem}-nor_gl.ktx2", is_srgb=False, is_normal=True)
    encode_ktx2(p_arm, PBR_DIR / f"{stem}-arm.ktx2", is_srgb=False, is_normal=False)
    print(f"[pbr] encoded {stem} ({diff_u8.shape[1]}x{diff_u8.shape[0]} UASTC+Zstd mipmapped KTX2)")


def synth_song_cliff_strata(n: int = 2048) -> None:
    """2048x2048 geological stratified cliff granite/sandstone with horizontal beds, joints & lichen."""
    y = np.linspace(0.0, 1.0, n, endpoint=False, dtype=np.float32)[:, None]
    x = np.linspace(0.0, 1.0, n, endpoint=False, dtype=np.float32)[None, :]

    warp = periodic_fbm(n, [(4, 0.55), (8, 0.30), (16, 0.15)], seed=101)
    strata_coord = (y + (warp - 0.5) * 0.085) * 2.0 * np.pi
    strata = (
        0.46 * np.sin(strata_coord * 6.0)
        + 0.28 * np.sin(strata_coord * 14.0 + 1.3)
        + 0.16 * np.sin(strata_coord * 29.0 - 0.7)
        + 0.10 * np.sin(strata_coord * 58.0 + 2.1)
    )
    strata01 = np.clip(strata * 0.5 + 0.5, 0.0, 1.0)

    # Vertical tectonic fracture joints + faceted rock spall
    crack_field = periodic_aniso_noise(n, 6, 14, seed=202) * 0.6 + periodic_fbm(n, [(16, 0.6), (32, 0.4)], seed=203) * 0.4
    cracks = np.clip(1.0 - np.abs(crack_field - 0.50) * 18.0, 0.0, 1.0) ** 2.2
    bed_seams = np.clip(1.0 - np.abs(np.sin(strata_coord * 7.0)) * 7.5, 0.0, 1.0) ** 2.0
    crevice = np.clip(np.maximum(cracks * 0.85, bed_seams * 0.72), 0.0, 1.0)

    macro = periodic_fbm(n, [(6, 0.50), (12, 0.32), (24, 0.18)], seed=303)
    grit = periodic_fbm(n, [(64, 0.45), (128, 0.35), (256, 0.20)], seed=404)

    height = np.clip(0.55 * strata01 + 0.28 * macro + 0.17 * grit - 0.34 * crevice, 0.0, 1.0)

    # Mineral palette: cool weathered granite slate + warm iron-ochre sandstone bands + subtle alpine lichen
    warm_band = np.clip((strata01 - 0.38) * 2.1, 0.0, 1.0)
    lichen = np.clip((periodic_fbm(n, [(12, 0.5), (32, 0.5)], seed=505) - 0.64) * 5.0, 0.0, 1.0) * (1.0 - crevice)

    r = 0.36 + 0.15 * warm_band + 0.07 * (grit - 0.5) - 0.18 * crevice - 0.05 * lichen
    g = 0.35 + 0.11 * warm_band + 0.06 * (grit - 0.5) - 0.17 * crevice + 0.03 * lichen
    b = 0.33 + 0.05 * warm_band + 0.05 * (grit - 0.5) - 0.15 * crevice - 0.04 * lichen
    # Subtle micro-quartz mineral sparkle specks
    quartz = (periodic_value_noise(n, 256, seed=606) > 0.965).astype(np.float32) * 0.09
    r = np.clip(r + quartz, 0.04, 0.90)
    g = np.clip(g + quartz, 0.04, 0.90)
    b = np.clip(b + quartz, 0.04, 0.90)

    diff_u8 = np.stack([r, g, b], axis=-1)
    diff_u8 = np.clip(diff_u8 * 255.0 + 0.5, 0, 255).astype(np.uint8)
    norm_u8 = height_to_normal_gl(height, strength=7.5)

    ao = np.clip(1.0 - crevice * 0.62 - (1.0 - height) * 0.18, 0.22, 1.0)
    rough = np.clip(0.84 + crevice * 0.12 - quartz * 2.8 + (grit - 0.5) * 0.10, 0.55, 0.98)
    metal = np.zeros_like(ao)
    arm_u8 = np.clip(np.stack([ao, rough, metal], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    save_and_encode_triple("song_cliff_strata", diff_u8, norm_u8, arm_u8)


def synth_song_celadon_glaze(n: int = 1024) -> None:
    """1024x1024 Longquan celadon porcelain floor tiles with mortar joints & fine glaze craquelure."""
    tiles = 4
    yy = np.linspace(0.0, float(tiles), n, endpoint=False, dtype=np.float32)
    xx = np.linspace(0.0, float(tiles), n, endpoint=False, dtype=np.float32)
    fy = yy - np.floor(yy)
    fx = xx - np.floor(xx)
    ty = np.floor(yy).astype(np.int32)
    tx = np.floor(xx).astype(np.int32)

    edge_dist = np.minimum(np.minimum(fx[None, :], 1.0 - fx[None, :]), np.minimum(fy[:, None], 1.0 - fy[:, None]))
    mortar = np.clip((0.028 - edge_dist) / 0.028, 0.0, 1.0)
    bevel = np.clip((edge_dist - 0.028) / 0.036, 0.0, 1.0)

    # Per-tile tonal variation
    rng = np.random.default_rng(777)
    tile_var = rng.uniform(-0.045, 0.045, size=(tiles, tiles)).astype(np.float32)
    t_shift = tile_var[np.ix_(ty, tx)]

    # Fine Longquan ice-crackle craquelure (`冰裂纹`)
    crackle_a = periodic_fbm(n, [(24, 0.55), (48, 0.45)], seed=781)
    crackle_b = periodic_fbm(n, [(32, 0.50), (64, 0.50)], seed=782)
    crackle = np.clip(1.0 - np.abs(crackle_a - crackle_b) * 28.0, 0.0, 1.0) ** 3.0 * (1.0 - mortar)

    glaze_cloud = periodic_fbm(n, [(8, 0.55), (20, 0.30), (48, 0.15)], seed=789)
    height = np.clip(0.20 + 0.72 * bevel + 0.08 * glaze_cloud - 0.07 * crackle - 0.25 * mortar, 0.0, 1.0)

    # Authentic luminous Song Longquan jade-celadon (`梅子青 / 粉青`) with crisp mortar joints
    r = (0.50 + t_shift + 0.08 * (glaze_cloud - 0.5)) * (1.0 - mortar) + 0.24 * mortar - 0.10 * crackle
    g = (0.60 + t_shift + 0.09 * (glaze_cloud - 0.5)) * (1.0 - mortar) + 0.24 * mortar - 0.11 * crackle
    b = (0.56 + t_shift + 0.07 * (glaze_cloud - 0.5)) * (1.0 - mortar) + 0.22 * mortar - 0.09 * crackle

    diff_u8 = np.clip(np.stack([r, g, b], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    norm_u8 = height_to_normal_gl(height, strength=4.2)

    ao = np.clip(1.0 - mortar * 0.55 - crackle * 0.14 - (1.0 - bevel) * 0.12, 0.30, 1.0)
    rough = np.clip(0.28 + 0.12 * (1.0 - glaze_cloud) + 0.58 * mortar + 0.20 * crackle, 0.18, 0.94)
    metal = np.full_like(ao, 0.04)
    arm_u8 = np.clip(np.stack([ao, rough, metal], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    save_and_encode_triple("song_celadon_glaze", diff_u8, norm_u8, arm_u8)


def synth_song_forged_steel(n: int = 1024) -> None:
    """1024x1024 hand-forged Song folded iron/steel with brushed striations & hammer dimples."""
    brush = periodic_aniso_noise(n, 8, 96, seed=811) * 0.55 + periodic_aniso_noise(n, 16, 192, seed=812) * 0.45
    hammer = periodic_fbm(n, [(12, 0.55), (24, 0.30), (48, 0.15)], seed=813)
    fold = np.sin((periodic_fbm(n, [(6, 0.6), (16, 0.4)], seed=814) * 14.0)) * 0.5 + 0.5
    pitting = np.clip((0.26 - periodic_fbm(n, [(32, 0.5), (96, 0.5)], seed=815)) * 5.0, 0.0, 1.0)

    height = np.clip(0.45 * hammer + 0.30 * brush + 0.25 * fold - 0.28 * pitting, 0.0, 1.0)
    base = 0.46 + 0.14 * (fold - 0.5) + 0.09 * (brush - 0.5) - 0.22 * pitting
    r = np.clip(base * 0.96, 0.08, 0.85)
    g = np.clip(base * 0.99, 0.08, 0.88)
    b = np.clip(base * 1.04, 0.09, 0.92)

    diff_u8 = np.clip(np.stack([r, g, b], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    norm_u8 = height_to_normal_gl(height, strength=3.6)

    ao = np.clip(1.0 - pitting * 0.52 - (1.0 - hammer) * 0.12, 0.35, 1.0)
    rough = np.clip(0.30 + 0.18 * (1.0 - brush) + 0.38 * pitting, 0.18, 0.88)
    metal = np.clip(0.92 - pitting * 0.45, 0.35, 0.98)
    arm_u8 = np.clip(np.stack([ao, rough, metal], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    save_and_encode_triple("song_forged_steel", diff_u8, norm_u8, arm_u8)


def synth_song_verdigris_bronze(n: int = 1024) -> None:
    """1024x1024 cast Northern Song ritual bronze with burnished gold ridges & verdigris patina."""
    patina_n = periodic_fbm(n, [(8, 0.45), (20, 0.35), (56, 0.20)], seed=901)
    grain = periodic_fbm(n, [(32, 0.5), (96, 0.5)], seed=902)
    y = np.linspace(0.0, 1.0, n, endpoint=False, dtype=np.float32)[:, None]
    x = np.linspace(0.0, 1.0, n, endpoint=False, dtype=np.float32)[None, :]
    # Subtle recessed Song *leiwen* meander relief band
    relief = (np.sin(y * 2.0 * np.pi * 8.0) * np.cos(x * 2.0 * np.pi * 8.0)) * 0.5 + 0.5
    recess = np.clip((0.55 - relief) * 2.2, 0.0, 1.0)
    verdigris = np.clip((patina_n - 0.52) * 3.4 * (0.45 + 0.55 * recess), 0.0, 1.0)

    height = np.clip(0.55 * relief + 0.30 * grain + 0.15 * patina_n, 0.0, 1.0)
    br_r = 0.54 + 0.12 * (grain - 0.5)
    br_g = 0.42 + 0.10 * (grain - 0.5)
    br_b = 0.22 + 0.06 * (grain - 0.5)
    r = br_r * (1.0 - verdigris) + 0.24 * verdigris
    g = br_g * (1.0 - verdigris) + 0.44 * verdigris
    b = br_b * (1.0 - verdigris) + 0.37 * verdigris

    diff_u8 = np.clip(np.stack([r, g, b], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    norm_u8 = height_to_normal_gl(height, strength=3.4)

    ao = np.clip(1.0 - recess * 0.28 - verdigris * 0.18, 0.40, 1.0)
    rough = np.clip(0.28 + 0.46 * verdigris + 0.14 * (1.0 - grain), 0.20, 0.90)
    metal = np.clip(0.88 - 0.72 * verdigris, 0.08, 0.96)
    arm_u8 = np.clip(np.stack([ao, rough, metal], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    save_and_encode_triple("song_verdigris_bronze", diff_u8, norm_u8, arm_u8)


def synth_song_lacquer_timber(n: int = 1024) -> None:
    """1024x1024 hand-planed Song hardwood planks with cathedral woodgrain & satin lacquer."""
    planks = 6
    x = np.linspace(0.0, float(planks), n, endpoint=False, dtype=np.float32)
    fx = x - np.floor(x)
    px = np.floor(x).astype(np.int32)
    seam_dist = np.minimum(fx, 1.0 - fx)
    seam = np.clip((0.024 - seam_dist) / 0.024, 0.0, 1.0)[None, :]

    rng = np.random.default_rng(955)
    plank_shift = rng.uniform(-0.05, 0.05, size=(planks,)).astype(np.float32)[px][None, :]

    ring_warp = periodic_aniso_noise(n, 4, 12, seed=956)
    y = np.linspace(0.0, 1.0, n, endpoint=False, dtype=np.float32)[:, None]
    ring = np.sin((x[None, :] * 3.2 + ring_warp * 2.6 + np.sin(y * 2.0 * np.pi) * 0.35) * 2.0 * np.pi) * 0.5 + 0.5
    fiber = periodic_aniso_noise(n, 8, 128, seed=957) * 0.65 + periodic_aniso_noise(n, 16, 256, seed=958) * 0.35

    height = np.clip(0.45 * ring + 0.55 * fiber - 0.36 * seam, 0.0, 1.0)
    tone = 0.50 + 0.18 * (ring - 0.5) + 0.12 * (fiber - 0.5) + plank_shift
    r = np.clip((0.46 * tone) * (1.0 - seam) + 0.11 * seam, 0.05, 0.85)
    g = np.clip((0.30 * tone) * (1.0 - seam) + 0.07 * seam, 0.04, 0.72)
    b = np.clip((0.20 * tone) * (1.0 - seam) + 0.05 * seam, 0.03, 0.60)

    diff_u8 = np.clip(np.stack([r, g, b], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    norm_u8 = height_to_normal_gl(height, strength=4.0)

    ao = np.clip(1.0 - seam * 0.62 - (1.0 - fiber) * 0.12, 0.25, 1.0)
    rough = np.clip(0.38 + 0.22 * (1.0 - ring) + 0.45 * seam, 0.26, 0.94)
    metal = np.zeros_like(ao)
    arm_u8 = np.clip(np.stack([ao, rough, metal], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    save_and_encode_triple("song_lacquer_timber", diff_u8, norm_u8, arm_u8)


def synth_song_weathered_plaster(n: int = 1024) -> None:
    """1024x1024 Song whitewashed lime plaster with vertical rain streaks & base damp moss (Fab-inspired)."""
    trowel = periodic_fbm(n, [(8, 0.45), (20, 0.30), (64, 0.25)], seed=1101)
    rain = periodic_aniso_noise(n, 4, 48, seed=1102) * 0.65 + periodic_aniso_noise(n, 8, 96, seed=1103) * 0.35
    grain = periodic_fbm(n, [(48, 0.5), (128, 0.5)], seed=1104)
    y = np.linspace(0.0, 1.0, n, endpoint=False, dtype=np.float32)[:, None]
    # Stronger rain grime near top eaves & damp olive moss creeping near bottom base
    top_grime = np.clip((0.28 - y) * 3.5, 0.0, 1.0) * np.clip((rain - 0.36) * 2.6, 0.0, 1.0)
    bot_moss = np.clip((y - 0.72) * 3.8, 0.0, 1.0) * np.clip((trowel - 0.32) * 2.8, 0.0, 1.0)
    streaks = np.clip((rain - 0.52) * 2.2, 0.0, 1.0) * 0.42

    height = np.clip(0.55 * trowel + 0.30 * grain + 0.15 * bot_moss - 0.12 * streaks, 0.0, 1.0)
    base = 0.80 + 0.11 * (trowel - 0.5) + 0.05 * (grain - 0.5) - 0.18 * top_grime - 0.12 * streaks
    r = np.clip(base * (1.0 - bot_moss * 0.68) + 0.24 * bot_moss, 0.12, 0.94)
    g = np.clip((base * 0.98) * (1.0 - bot_moss * 0.52) + 0.34 * bot_moss, 0.14, 0.93)
    b = np.clip((base * 0.92) * (1.0 - bot_moss * 0.76) + 0.18 * bot_moss, 0.10, 0.89)

    diff_u8 = np.clip(np.stack([r, g, b], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    norm_u8 = height_to_normal_gl(height, strength=3.4)
    ao = np.clip(1.0 - top_grime * 0.32 - bot_moss * 0.28 - streaks * 0.18, 0.38, 1.0)
    rough = np.clip(0.76 + 0.14 * (1.0 - trowel) + 0.10 * bot_moss, 0.58, 0.96)
    metal = np.zeros_like(ao)
    arm_u8 = np.clip(np.stack([ao, rough, metal], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    save_and_encode_triple("song_weathered_plaster", diff_u8, norm_u8, arm_u8)


def synth_song_mossy_flagstone(n: int = 1024) -> None:
    """1024x1024 beveled courtyard flagstones with dark mortar grime & moss-filled crevices."""
    rows, cols = 6, 4
    y = np.linspace(0.0, float(rows), n, endpoint=False, dtype=np.float32)[:, None]
    x = np.linspace(0.0, float(cols), n, endpoint=False, dtype=np.float32)[None, :]
    row_i = np.floor(y).astype(np.int32)
    x_stagger = (x + (row_i % 2) * 0.5) % float(cols)
    col_i = np.floor(x_stagger).astype(np.int32)
    fy = y - np.floor(y)
    fx = x_stagger - np.floor(x_stagger)
    edge = np.minimum(np.minimum(fx, 1.0 - fx), np.minimum(fy, 1.0 - fy))
    grout = np.clip((0.055 - edge) / 0.055, 0.0, 1.0)
    bevel = np.clip((0.12 - edge) / 0.12, 0.0, 1.0) * 0.24

    rng = np.random.default_rng(1205)
    slab_tint = rng.uniform(-0.08, 0.08, size=(rows, cols)).astype(np.float32)[row_i, col_i]
    stone_n = periodic_fbm(n, [(12, 0.40), (32, 0.35), (96, 0.25)], seed=1206)
    moss_n = periodic_fbm(n, [(8, 0.50), (24, 0.35), (64, 0.15)], seed=1207)
    moss = np.clip((grout * 1.15 + bevel * 0.45) * np.clip((moss_n - 0.34) * 3.0, 0.0, 1.0), 0.0, 1.0)

    height = np.clip(0.68 + 0.26 * (stone_n - 0.5) - bevel - grout * 0.48 + moss * 0.12, 0.0, 1.0)
    base = 0.48 + slab_tint + 0.16 * (stone_n - 0.5) - grout * 0.28
    r = np.clip(base * 0.99 * (1.0 - moss) + 0.22 * moss, 0.06, 0.85)
    g = np.clip(base * 0.98 * (1.0 - moss) + 0.34 * moss, 0.07, 0.85)
    b = np.clip(base * 0.93 * (1.0 - moss) + 0.17 * moss, 0.06, 0.82)

    diff_u8 = np.clip(np.stack([r, g, b], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    norm_u8 = height_to_normal_gl(height, strength=5.4)
    ao = np.clip(1.0 - grout * 0.65 - bevel * 0.22, 0.22, 1.0)
    rough = np.clip(0.56 + 0.24 * (1.0 - stone_n) + 0.28 * grout + 0.18 * moss, 0.36, 0.96)
    metal = np.zeros_like(ao)
    arm_u8 = np.clip(np.stack([ao, rough, metal], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    save_and_encode_triple("song_mossy_flagstone", diff_u8, norm_u8, arm_u8)


def synth_song_kawara_tile(n: int = 1024) -> None:
    """1024x1024 scalloped dark-charcoal Song glazed clay roof tiles with ridge sheen & light moss."""
    cols, rows = 14, 12
    x = np.linspace(0.0, float(cols), n, endpoint=False, dtype=np.float32)[None, :]
    y = np.linspace(0.0, float(rows), n, endpoint=False, dtype=np.float32)[:, None]
    fx = x - np.floor(x)
    fy = y - np.floor(y)
    # Semicircular barrel-tile flute profile + horizontal lap shadow
    flute = np.sin(fx * np.pi)
    lap = np.clip((0.12 - fy) / 0.12, 0.0, 1.0)
    wear = periodic_fbm(n, [(12, 0.45), (36, 0.35), (96, 0.20)], seed=1301)
    moss = np.clip((1.0 - flute) * np.clip((wear - 0.58) * 3.5, 0.0, 1.0), 0.0, 1.0)

    height = np.clip(0.25 + 0.58 * flute - 0.26 * lap + 0.08 * (wear - 0.5), 0.0, 1.0)
    base = 0.20 + 0.12 * flute + 0.07 * (wear - 0.5) - 0.09 * lap
    r = np.clip(base * 0.94 * (1.0 - moss * 0.6) + 0.22 * moss, 0.04, 0.65)
    g = np.clip(base * 0.98 * (1.0 - moss * 0.45) + 0.32 * moss, 0.05, 0.68)
    b = np.clip(base * 1.08 * (1.0 - moss * 0.72) + 0.18 * moss, 0.05, 0.72)

    diff_u8 = np.clip(np.stack([r, g, b], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    norm_u8 = height_to_normal_gl(height, strength=5.8)
    ao = np.clip(0.55 + 0.45 * flute - 0.32 * lap, 0.18, 1.0)
    rough = np.clip(0.42 + 0.26 * (1.0 - flute) + 0.24 * moss, 0.26, 0.92)
    metal = np.full_like(ao, 0.06)
    arm_u8 = np.clip(np.stack([ao, rough, metal], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    save_and_encode_triple("song_kawara_tile", diff_u8, norm_u8, arm_u8)


def synth_song_brocade_parasol(n: int = 1024) -> None:
    """1024x1024 finely ribbed oiled-paper & silk brocade texture for Song market parasols & banners."""
    weave = periodic_aniso_noise(n, 16, 128, seed=1401) * 0.5 + periodic_aniso_noise(n, 128, 16, seed=1402) * 0.5
    ribs = np.abs(np.sin(np.linspace(0.0, 24.0 * np.pi, n, endpoint=False, dtype=np.float32)))[None, :]
    y = np.linspace(0.0, 1.0, n, endpoint=False, dtype=np.float32)[:, None]
    border = np.clip((0.12 - np.minimum(y, 1.0 - y)) / 0.12, 0.0, 1.0)

    height = np.clip(0.42 + 0.34 * ribs + 0.18 * (weave - 0.5), 0.0, 1.0)
    r = np.clip((0.72 + 0.12 * (weave - 0.5)) * (1.0 - border * 0.2) + 0.78 * border * 0.2, 0.15, 0.95)
    g = np.clip((0.26 + 0.08 * (weave - 0.5)) * (1.0 - border * 0.55) + 0.64 * border * 0.55, 0.10, 0.90)
    b = np.clip((0.18 + 0.06 * (weave - 0.5)) * (1.0 - border * 0.40) + 0.26 * border * 0.40, 0.08, 0.85)

    diff_u8 = np.clip(np.stack([r, g, b], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    norm_u8 = height_to_normal_gl(height, strength=3.0)
    ao = np.broadcast_to(np.clip(0.75 + 0.25 * ribs, 0.45, 1.0), (n, n))
    rough = np.clip(0.46 + 0.18 * (1.0 - weave), 0.30, 0.80)
    metal = np.broadcast_to(np.clip(border * 0.32, 0.0, 0.40), (n, n))
    arm_u8 = np.clip(np.stack([ao, rough, metal], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    save_and_encode_triple("song_brocade_parasol", diff_u8, norm_u8, arm_u8)


def synth_char_song_brocade(n: int = 1024) -> None:
    """M33 Fab-grade Northern Song silk damask brocade (`宋锦云纹织锦`) with gold-thread cloud motifs."""
    rng = np.random.default_rng(3301)
    y = np.linspace(0.0, 1.0, n, endpoint=False)[:, None]
    x = np.linspace(0.0, 1.0, n, endpoint=False)[None, :]
    # Fine silk satin warp/weft weave + subtle cloth drape folds
    warp = np.sin(x * math.tau * 96.0) * 0.5 + 0.5
    weft = np.sin(y * math.tau * 96.0) * 0.5 + 0.5
    weave = 0.55 * warp + 0.45 * weft
    drape = periodic_fbm(n, [(3, 0.60), (6, 0.28), (12, 0.12)], 3301)
    # Interlocking Song cloud-scroll (`如意云纹`) embroidery medallion grid
    gx = (x * 8.0) % 1.0 - 0.5
    gy = (y * 8.0) % 1.0 - 0.5
    rad = np.sqrt(gx * gx + gy * gy)
    ang = np.arctan2(gy, gx)
    petal = 0.28 + 0.06 * np.cos(ang * 4.0) + 0.03 * np.sin(ang * 8.0)
    ring_emb = np.exp(-((rad - petal) / 0.032) ** 2)
    inner_dot = np.exp(-((rad - 0.08) / 0.028) ** 2)
    lattice = np.exp(-((np.abs(gx) + np.abs(gy) - 0.48) / 0.025) ** 2)
    gold_thread = np.clip(ring_emb * 0.85 + inner_dot * 0.70 + lattice * 0.55, 0.0, 1.0)
    height = np.clip(0.45 + 0.22 * drape + 0.12 * weave + 0.24 * gold_thread, 0.0, 1.0)

    # Neutral luminous ivory-silk base so Bevy uniform tints multiply cleanly + warm gilt thread accents
    base = 0.78 + 0.14 * (drape - 0.5) + 0.06 * (weave - 0.5)
    r = np.clip(base * (1.0 - 0.25 * gold_thread) + 0.96 * 0.25 * gold_thread, 0.15, 0.98)
    g = np.clip(base * (1.0 - 0.25 * gold_thread) + 0.84 * 0.25 * gold_thread, 0.15, 0.96)
    b = np.clip(base * (1.0 - 0.28 * gold_thread) + 0.52 * 0.28 * gold_thread, 0.15, 0.94)

    diff_u8 = np.clip(np.stack([r, g, b], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    norm_u8 = height_to_normal_gl(height, strength=3.4)
    ao = np.clip(0.76 + 0.22 * drape + 0.06 * gold_thread, 0.45, 1.0)
    rough = np.clip(0.56 - 0.22 * gold_thread - 0.06 * weave, 0.24, 0.78)
    metal = np.clip(0.02 + 0.58 * gold_thread, 0.0, 0.68)
    arm_u8 = np.clip(np.stack([ao, rough, metal], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    save_and_encode_triple("char_song_brocade", diff_u8, norm_u8, arm_u8)


def synth_char_shanwen_armor(n: int = 1024) -> None:
    """M33 Fab-grade Northern Song `山文甲` interlocking lamellar steel armor with rivets & patina."""
    rng = np.random.default_rng(3302)
    y = np.linspace(0.0, 1.0, n, endpoint=False)[:, None]
    x = np.linspace(0.0, 1.0, n, endpoint=False)[None, :]
    cols, rows = 14.0, 18.0
    row_idx = np.floor(y * rows)
    u = ((x * cols + 0.5 * (row_idx % 2.0)) % 1.0) - 0.5
    v = (y * rows) % 1.0
    # Shanwen (`山`) interlocking triple-prong metallic lamellar leaf shape
    prong = np.clip(1.0 - np.abs(u) * 2.25, 0.0, 1.0)
    arch = np.clip(1.0 - ((v - 0.52) * 1.95) ** 2, 0.0, 1.0)
    y_rib = np.exp(-((np.abs(u) - 0.24 * np.clip(v, 0.1, 1.0)) / 0.065) ** 2)
    plate_h = np.clip(0.35 + 0.52 * prong * arch + 0.18 * y_rib, 0.0, 1.0)
    seam = np.clip((1.0 - np.abs(v - 0.04) / 0.045), 0.0, 1.0)
    rivet = np.exp(-((u * u + (v - 0.80) ** 2) / 0.0042))
    hammer = periodic_fbm(n, [(16, 0.45), (40, 0.35), (88, 0.20)], 3302)
    height = np.clip(plate_h * (1.0 - 0.55 * seam) + 0.22 * rivet + 0.08 * (hammer - 0.5), 0.0, 1.0)

    # Scuffed gunmetal-steel body + bright worn bevels + brass rivets + dark recess oil patina
    patina = np.clip(0.28 + 0.58 * plate_h * (1.0 - 0.65 * seam) + 0.12 * (hammer - 0.5), 0.08, 0.94)
    r = np.clip(patina * 0.68 + rivet * 0.44, 0.08, 0.96)
    g = np.clip(patina * 0.70 + rivet * 0.34, 0.08, 0.94)
    b = np.clip(patina * 0.74 + rivet * 0.08, 0.08, 0.92)

    diff_u8 = np.clip(np.stack([r, g, b], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    norm_u8 = height_to_normal_gl(height, strength=6.0)
    ao = np.clip(0.45 + 0.55 * plate_h * (1.0 - 0.70 * seam), 0.20, 1.0)
    rough = np.clip(0.46 - 0.24 * y_rib - 0.16 * rivet + 0.26 * seam + 0.10 * (hammer - 0.5), 0.14, 0.85)
    metal = np.clip(0.84 - 0.45 * seam + 0.12 * rivet, 0.25, 0.98)
    arm_u8 = np.clip(np.stack([ao, rough, metal], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    save_and_encode_triple("char_shanwen_armor", diff_u8, norm_u8, arm_u8)


def synth_char_worn_leather(n: int = 1024) -> None:
    """M33 Fab-grade full-grain stitched saddle & harness leather (`精制鞍革`) with edge scuffs."""
    rng = np.random.default_rng(3303)
    y = np.linspace(0.0, 1.0, n, endpoint=False)[:, None]
    x = np.linspace(0.0, 1.0, n, endpoint=False)[None, :]
    pores = periodic_fbm(n, [(28, 0.45), (64, 0.35), (128, 0.20)], 3303)
    creases = periodic_fbm(n, [(4, 0.55), (10, 0.30), (20, 0.15)], 3313)
    # Double-row waxed saddle stitching along borders
    stitch_y = np.exp(-((np.abs((y * 4.0) % 1.0 - 0.08)) / 0.012) ** 2) * (np.sin(x * math.tau * 48.0) > 0.1)
    stitch_y2 = np.exp(-((np.abs((y * 4.0) % 1.0 - 0.92)) / 0.012) ** 2) * (np.sin(x * math.tau * 48.0) > 0.1)
    stitch = np.clip(stitch_y + stitch_y2, 0.0, 1.0)
    height = np.clip(0.50 + 0.22 * (pores - 0.5) + 0.18 * (creases - 0.5) + 0.26 * stitch, 0.0, 1.0)

    r = np.clip(0.32 + 0.14 * (creases - 0.5) + 0.06 * (pores - 0.5) + 0.42 * stitch, 0.10, 0.90)
    g = np.clip(0.20 + 0.10 * (creases - 0.5) + 0.04 * (pores - 0.5) + 0.38 * stitch, 0.06, 0.85)
    b = np.clip(0.13 + 0.06 * (creases - 0.5) + 0.03 * (pores - 0.5) + 0.26 * stitch, 0.04, 0.72)

    diff_u8 = np.clip(np.stack([r, g, b], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    norm_u8 = height_to_normal_gl(height, strength=4.2)
    ao = np.clip(0.68 + 0.30 * creases - 0.12 * (1.0 - pores), 0.35, 1.0)
    rough = np.clip(0.54 + 0.24 * (1.0 - creases) + 0.14 * stitch, 0.32, 0.88)
    metal = np.full((n, n), 0.04, dtype=np.float32)
    arm_u8 = np.clip(np.stack([ao, rough, metal], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    save_and_encode_triple("char_worn_leather", diff_u8, norm_u8, arm_u8)


def synth_creature_fur_scales(n: int = 1024) -> None:
    """M33 Fab-grade organic directional coat fur & micro-scale normal/roughness triple for wildlife & mounts."""
    rng = np.random.default_rng(3304)
    y = np.linspace(0.0, 1.0, n, endpoint=False)[:, None]
    x = np.linspace(0.0, 1.0, n, endpoint=False)[None, :]
    # Fine anisotropic directional hair strands + organic tuft flow
    flow = periodic_fbm(n, [(6, 0.55), (14, 0.30), (28, 0.15)], 3304)
    strands = np.sin((x * 110.0 + flow * 6.5) * math.tau) * 0.5 + 0.5
    tufts = np.sin((y * 34.0 + flow * 2.4) * math.tau) * 0.5 + 0.5
    fine = periodic_fbm(n, [(32, 0.45), (64, 0.35), (128, 0.20)], 3314)
    height = np.clip(0.35 + 0.34 * strands * (0.65 + 0.35 * tufts) + 0.24 * fine, 0.0, 1.0)

    # Neutral warm coat albedo so species-specific tints (chestnut horse, tiger ochre, deer russet, dragon jade) shine
    val = np.clip(0.74 + 0.20 * (height - 0.5) + 0.10 * (flow - 0.5), 0.30, 0.98)
    diff_u8 = np.clip(np.stack([val, val * 0.98, val * 0.95], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    norm_u8 = height_to_normal_gl(height, strength=4.6)
    ao = np.clip(0.62 + 0.36 * height, 0.30, 1.0)
    rough = np.clip(0.58 - 0.18 * strands + 0.16 * (1.0 - flow), 0.32, 0.84)
    metal = np.full((n, n), 0.03, dtype=np.float32)
    arm_u8 = np.clip(np.stack([ao, rough, metal], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
    save_and_encode_triple("creature_fur_scales", diff_u8, norm_u8, arm_u8)


def main() -> int:
    PBR_DIR.mkdir(parents=True, exist_ok=True)
    m33_only = "--m33-only" in sys.argv
    if not m33_only:
        import_sibling_surfaces()
    if not TOKTX_EXE.is_file():
        print(f"[pbr] ERROR: toktx not found at {TOKTX_EXE}", file=sys.stderr)
        return 1
    if not m33_only:
        synth_song_cliff_strata(2048)
        synth_song_celadon_glaze(1024)
        synth_song_forged_steel(1024)
        synth_song_verdigris_bronze(1024)
        synth_song_lacquer_timber(1024)
        synth_song_weathered_plaster(1024)
        synth_song_mossy_flagstone(1024)
        synth_song_kawara_tile(1024)
        synth_song_brocade_parasol(1024)
    synth_char_song_brocade(1024)
    synth_char_shanwen_armor(1024)
    synth_char_worn_leather(1024)
    synth_creature_fur_scales(1024)
    shutil.rmtree(SCRATCH_DIR, ignore_errors=True)
    print("[pbr] All high-resolution KTX2 PBR materials ready.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
