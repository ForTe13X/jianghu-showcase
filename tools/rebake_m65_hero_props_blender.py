#!/usr/bin/env python3
"""
M65 Parallel Blender 5.3.0 Hero Prop, Sculpture, Ship, Canopy & Monument Re-Bakery for 行者江湖 (Jianghu).

Upgrades 12 high-visibility Northern Song hero GLBs directly in place using:
  * 512x512 Isotropic 2D-FFT Weathered Albedo + 3-Octave Periodic Scharr OpenGL Normal Maps
    (mossy chiseled granite, tarred salt-weathered Fujian ship camphorwood, weathered indigo/ochre
    linen & oiled-silk canopies, aged Song Qing-zhuan stupa brick, carved crimson lacquer, patinated
    gilt bronze, carved lattice paper screens — ZERO flat clean plastic RGB!)
  * Genuine multi-part Northern Song architectural & sculptural geometry:
      1. song_stone_lion_pedestal.glb  — Metaball-remeshed anatomical Song guardian lion + Xumizuo lotus plinth
      2. stone_guardian_lion.glb       — Paired Song guardian lion variant (cub/brocade ball + mossy plinth)
      3. song_fuchuan_junk.glb         — Lofted V-hull clinker Fujian junk, stern Lou-chuan deckhouse, 3 cambered batten sails & rigging
      4. harbor_crane_and_cargo.glb    — Song timber counterweight dock derrick crane, capstan winch, pulley & iron-banded crate sling
      5. market_parasol.glb            — 16-rib scalloped oiled-silk market canopy with bamboo spreader struts & stone drum base
      6. song_westlake_parasol_stand.glb — Paired West Lake painted oiled-paper parasols in carved hardwood stand
      7. song_lantern_flower_arch.glb  — Authentic Song Cailou Huanmen archway: upturned tile eaves, carved gilded plaque & lanterns
      8. stone_paifang.glb             — Carved 4-pillar Song Stone Paifang with sweeping concave tile eaves (zero voxel blocks)
      9. emei_golden_summit_hall.glb   — Mt. Emei Huazang Hall with dense diamond-lattice window mullions & warm emit=0.48 paper screens
     10. shaolin_pagoda_forest.glb     — Trio of weathered mossy Song brick stupas with recessed relic niches & bronze spires
     11. song_night_market_stall.glb   — Song timber street stall with pitched weathered indigo linen awning, rafters & steamers
     12. song_guofeng_pibo_crest.glb   — Carved rosewood dragon-scroll garment rack draping pleated Song brocade robes
"""

from __future__ import annotations

import concurrent.futures
import json
import math
import struct
import subprocess
import sys
import time
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
MODELS_DIR = REPO_ROOT / "rust" / "assets" / "models"
BLENDER_EXE = Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe")
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m65_tex_cache")
MANIFEST_PATH = MODELS_DIR / "m65_hero_props_manifest.json"

MAX_BYTES_PER_GLB = 1_800 * 1024  # Allows packed 512px Albedo + 256px Scharr Normal maps cleanly under 1.76 MiB
MAX_TRIS_PER_GLB = 26_000

ASSET_SPECS: list[tuple[str, Path]] = [
    ("song_stone_lion_pedestal", MODELS_DIR / "m44_refinement" / "song_stone_lion_pedestal.glb"),
    ("stone_guardian_lion", MODELS_DIR / "stone_guardian_lion.glb"),
    ("song_fuchuan_junk", MODELS_DIR / "m56_maritime" / "song_fuchuan_junk.glb"),
    ("harbor_crane_and_cargo", MODELS_DIR / "m56_maritime" / "harbor_crane_and_cargo.glb"),
    ("market_parasol", MODELS_DIR / "market_parasol.glb"),
    ("song_westlake_parasol_stand", MODELS_DIR / "m47_couture" / "song_westlake_parasol_stand.glb"),
    ("song_lantern_flower_arch", MODELS_DIR / "m47_couture" / "song_lantern_flower_arch.glb"),
    ("stone_paifang", MODELS_DIR / "stone_paifang.glb"),
    ("emei_golden_summit_hall", MODELS_DIR / "m54_mountains" / "emei_golden_summit_hall.glb"),
    ("shaolin_pagoda_forest", MODELS_DIR / "m59_shaolin" / "shaolin_pagoda_forest.glb"),
    ("song_night_market_stall", MODELS_DIR / "m39_gastronomy" / "song_night_market_stall.glb"),
    ("song_guofeng_pibo_crest", MODELS_DIR / "m47_couture" / "song_guofeng_pibo_crest.glb"),
]


# ---------------------------------------------------------------------------
# Phase 1: Host Python 512x512 Weathered Albedo + Scharr Normal Texture Kit
# ---------------------------------------------------------------------------

def generate_weathered_pbr_kit() -> None:
    """Pre-bakes shared 512x512 weathered Song material Albedo + OpenGL Normal PNG pairs on E:\tmp."""
    import numpy as np
    from PIL import Image

    TEX_CACHE_DIR.mkdir(parents=True, exist_ok=True)
    sz = 512

    def fft_noise(k_min: float, k_max: float, beta: float, seed: int, ax: float = 1.0, ay: float = 1.0) -> np.ndarray:
        rng = np.random.default_rng(seed)
        spec = np.fft.rfft2(rng.standard_normal((sz, sz)).astype(np.float32))
        ky = np.fft.fftfreq(sz, d=1.0 / sz).astype(np.float32)[:, None]
        kx = np.fft.rfftfreq(sz, d=1.0 / sz).astype(np.float32)[None, :]
        rad = np.sqrt((kx * ax) ** 2 + (ky * ay) ** 2)
        lp = np.exp(-0.5 * (rad / max(k_max, 1.0)) ** 4)
        hp = 1.0 - np.exp(-0.5 * (rad / max(k_min, 0.5)) ** 4)
        filt = (lp * hp * np.power(np.maximum(rad, 1.0), -0.5 * beta)).astype(np.float32)
        filt[0, 0] = 0.0
        f = np.fft.irfft2(spec * filt, s=(sz, sz)).astype(np.float32)
        p02, p98 = np.percentile(f, [2.0, 98.0])
        return np.clip((f - p02) / max(float(p98 - p02), 1e-6), 0.0, 1.0)

    def scharr_normal_u8(h: np.ndarray, strength: float) -> np.ndarray:
        p = np.pad(h, 1, mode="wrap")
        gx = (3 * (p[:-2, 2:] - p[:-2, :-2]) + 10 * (p[1:-1, 2:] - p[1:-1, :-2]) + 3 * (p[2:, 2:] - p[2:, :-2])) / 32.0
        gy = (3 * (p[2:, :-2] - p[:-2, :-2]) + 10 * (p[2:, 1:-1] - p[:-2, 1:-1]) + 3 * (p[2:, 2:] - p[:-2, 2:])) / 32.0
        nx, ny, nz = -gx * strength, gy * strength, np.ones_like(h, dtype=np.float32)
        inv = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz + 1e-8)
        rgb = np.stack([nx * inv * 0.5 + 0.5, ny * inv * 0.5 + 0.5, nz * inv * 0.5 + 0.5], axis=-1)
        return np.clip(rgb * 255.0 + 0.5, 0, 255).astype(np.uint8)

    def save_pair(name: str, rgb01: np.ndarray, height01: np.ndarray, norm_str: float) -> None:
        rgb_u8 = np.clip(rgb01 * 255.0 + 0.5, 0, 255).astype(np.uint8)
        # 512x512 subsampling=0 JPEG for sharp weathered albedo (~50 KiB) + 256x256 lossless PNG for artifact-free OpenGL normals (~85 KiB)
        h_ds = np.asarray(
            Image.fromarray(np.clip(height01 * 255.0 + 0.5, 0, 255).astype(np.uint8), "L").resize((256, 256), Image.Resampling.BILINEAR),
            dtype=np.float32,
        ) / 255.0
        norm_u8 = scharr_normal_u8(h_ds, norm_str * 0.72)
        Image.fromarray(rgb_u8, "RGB").save(
            TEX_CACHE_DIR / f"{name}_diff.jpg", format="JPEG", quality=92, subsampling=0, optimize=True
        )
        Image.fromarray(norm_u8, "RGB").save(
            TEX_CACHE_DIR / f"{name}_norm.png", format="PNG", optimize=True
        )

    y = np.linspace(0.0, 1.0, sz, endpoint=False, dtype=np.float32)[:, None]
    x = np.linspace(0.0, 1.0, sz, endpoint=False, dtype=np.float32)[None, :]

    # 1. Weathered carved Northern Song Qingbai/Huagangyan granite (stone lions, paifang, pedestals)
    # Restrained mineral flecking, rain-wash streaks & subtle muted olive-grey lichen (ZERO camo spots!)
    g_mac = fft_noise(2.0, 16.0, 2.1, 6501)
    g_grit = fft_noise(36.0, 220.0, 0.85, 6502)
    g_speck = fft_noise(75.0, 250.0, 0.5, 6505)
    g_moss = fft_noise(4.0, 32.0, 1.9, 6503)
    g_drip = fft_noise(6.0, 48.0, 1.8, 6504, ax=0.35, ay=2.8)
    moss_m = np.clip((g_moss - 0.68) * 1.4, 0.0, 0.24)
    drip_m = np.clip((g_drip - 0.56) * 1.8, 0.0, 0.34)
    stone_rgb = np.stack([
        0.50 + 0.13 * (g_mac - 0.5) + 0.09 * (g_grit - 0.5) + 0.06 * (g_speck - 0.5) - 0.14 * drip_m,
        0.48 + 0.12 * (g_mac - 0.5) + 0.09 * (g_grit - 0.5) + 0.06 * (g_speck - 0.5) - 0.14 * drip_m,
        0.44 + 0.11 * (g_mac - 0.5) + 0.08 * (g_grit - 0.5) + 0.05 * (g_speck - 0.5) - 0.13 * drip_m,
    ], axis=-1)
    lichen_rgb = np.stack([0.27 + 0.04 * g_grit, 0.31 + 0.05 * g_grit, 0.22 + 0.03 * g_grit], axis=-1)
    moss_rgb = np.stack([0.16 + 0.05 * g_grit, 0.24 + 0.06 * g_grit, 0.12 + 0.04 * g_grit], axis=-1)
    save_pair("carved_granite", np.clip(stone_rgb * (1.0 - moss_m[:, :, None]) + lichen_rgb * moss_m[:, :, None], 0.06, 0.92), 0.50 * g_mac + 0.35 * g_grit + 0.15 * g_speck, 9.0)

    # 2. Salt-weathered dark camphorwood ship planks + caulking seams + tar grime (`福船船板`)
    plank_v = (y * 10.0) % 1.0
    seam = (np.minimum(plank_v, 1.0 - plank_v) < 0.055).astype(np.float32)
    w_fib = fft_noise(12.0, 190.0, 1.15, 6511, ax=3.8, ay=0.35)
    w_tar = fft_noise(2.0, 20.0, 2.0, 6512)
    tar_m = np.clip((0.46 - w_tar) * 2.2, 0.0, 0.55)
    hull_rgb = np.stack([
        (0.28 + 0.12 * (w_fib - 0.5) - 0.12 * tar_m) * (1.0 - 0.72 * seam),
        (0.18 + 0.09 * (w_fib - 0.5) - 0.09 * tar_m) * (1.0 - 0.72 * seam),
        (0.11 + 0.06 * (w_fib - 0.5) - 0.06 * tar_m) * (1.0 - 0.72 * seam),
    ], axis=-1)
    save_pair("ship_camphor", np.clip(hull_rgb, 0.03, 0.85), (1.0 - seam) * (0.55 + 0.40 * w_fib), 10.5)

    # 3. Tung-oil-treated woven ochre-linen Song junk sail with bamboo battens & salt staining
    sail_weave = fft_noise(50.0, 230.0, 0.7, 6521)
    sail_stain = fft_noise(2.0, 16.0, 2.1, 6522)
    batten_y = (y * 8.0) % 1.0
    batten = (np.minimum(batten_y, 1.0 - batten_y) < 0.055).astype(np.float32)
    seam_x = (np.minimum((x * 5.0) % 1.0, 1.0 - (x * 5.0) % 1.0) < 0.015).astype(np.float32)
    sail_rgb = np.stack([
        (0.68 + 0.11 * (sail_stain - 0.5) + 0.07 * (sail_weave - 0.5)) * (1.0 - 0.58 * batten - 0.18 * seam_x) + 0.18 * batten,
        (0.54 + 0.10 * (sail_stain - 0.5) + 0.06 * (sail_weave - 0.5)) * (1.0 - 0.58 * batten - 0.18 * seam_x) + 0.13 * batten,
        (0.35 + 0.08 * (sail_stain - 0.5) + 0.05 * (sail_weave - 0.5)) * (1.0 - 0.58 * batten - 0.18 * seam_x) + 0.08 * batten,
    ], axis=-1)
    save_pair("batten_sail", np.clip(sail_rgb, 0.05, 0.90), 0.35 + 0.35 * batten + 0.20 * sail_weave, 8.5)

    # 4. Weathered mineral-crimson oiled-silk parasol canopy with radial bamboo rib shadows (authentic Song iron-oxide vermilion, zero neon!)
    p_weave = fft_noise(48.0, 220.0, 0.75, 6531)
    p_age = fft_noise(3.0, 24.0, 1.9, 6532)
    rib_u = (x * 16.0) % 1.0
    rib = np.exp(-np.power(np.minimum(rib_u, 1.0 - rib_u) / 0.08, 2.0))
    border = (y > 0.84).astype(np.float32)
    canopy_rgb = np.stack([
        (0.51 + 0.09 * (p_age - 0.5) + 0.05 * (p_weave - 0.5) - 0.16 * rib) * (1.0 - border) + (0.68 - 0.14 * rib) * border,
        (0.19 + 0.05 * (p_age - 0.5) + 0.04 * (p_weave - 0.5) - 0.08 * rib) * (1.0 - border) + (0.54 - 0.11 * rib) * border,
        (0.16 + 0.04 * (p_age - 0.5) + 0.03 * (p_weave - 0.5) - 0.06 * rib) * (1.0 - border) + (0.34 - 0.08 * rib) * border,
    ], axis=-1)
    save_pair("crimson_canopy", np.clip(canopy_rgb, 0.04, 0.88), 0.45 + 0.38 * rib + 0.15 * p_weave, 8.0)

    # 5. Weathered indigo-dyed Song market linen awning (`蓝印花布帐篷`)
    in_weave = fft_noise(48.0, 220.0, 0.75, 6541)
    in_fade = fft_noise(3.0, 22.0, 2.0, 6542)
    stripe = (np.sin(x * 12.0 * 2.0 * np.pi) > 0.78).astype(np.float32)
    indigo_rgb = np.stack([
        0.16 + 0.08 * (in_fade - 0.5) + 0.05 * (in_weave - 0.5) + 0.24 * stripe,
        0.22 + 0.09 * (in_fade - 0.5) + 0.05 * (in_weave - 0.5) + 0.22 * stripe,
        0.31 + 0.10 * (in_fade - 0.5) + 0.06 * (in_weave - 0.5) + 0.16 * stripe,
    ], axis=-1)
    save_pair("indigo_awning", np.clip(indigo_rgb, 0.04, 0.88), 0.40 + 0.25 * stripe + 0.25 * in_weave, 7.5)

    # 6. Aged Song crimson lacquer timber with wood grain & worn gold-dust patina
    l_fib = fft_noise(12.0, 180.0, 1.2, 6551, ax=0.35, ay=3.5)
    l_wear = fft_noise(3.0, 28.0, 1.9, 6552)
    lac_rgb = np.stack([
        0.42 + 0.10 * (l_wear - 0.5) + 0.08 * (l_fib - 0.5),
        0.12 + 0.05 * (l_wear - 0.5) + 0.04 * (l_fib - 0.5),
        0.09 + 0.04 * (l_wear - 0.5) + 0.03 * (l_fib - 0.5),
    ], axis=-1)
    save_pair("aged_lacquer", np.clip(lac_rgb, 0.04, 0.82), 0.50 + 0.35 * l_fib + 0.15 * l_wear, 7.5)

    # 7. Song Qing-dai barrel roof tiles (`青黛筒瓦`) with crevice moss & rain streaks
    tu = (x * 10.0) % 1.0
    tv = (y * 8.0) % 1.0
    rib_d = np.minimum(tu, 1.0 - tu)
    barrel = np.power(np.clip(1.0 - rib_d / 0.24, 0.0, 1.0), 0.75)
    lip = np.clip(tv / 0.10, 0.0, 1.0)
    t_grit = fft_noise(24.0, 180.0, 1.1, 6561)
    t_moss = fft_noise(6.0, 48.0, 1.7, 6562)
    t_m = np.clip((1.0 - lip + 0.5 * (1.0 - barrel)) * (t_moss - 0.46) * 2.8, 0.0, 0.70)
    tile_rgb = np.stack([
        0.17 + 0.08 * barrel + 0.06 * (t_grit - 0.5) - 0.06 * (1.0 - lip),
        0.20 + 0.09 * barrel + 0.06 * (t_grit - 0.5) - 0.06 * (1.0 - lip),
        0.23 + 0.10 * barrel + 0.06 * (t_grit - 0.5) - 0.05 * (1.0 - lip),
    ], axis=-1)
    t_moss_rgb = np.stack([0.11, 0.21, 0.09], axis=-1)
    save_pair("song_roof_tile", np.clip(tile_rgb * (1.0 - t_m[:, :, None]) + t_moss_rgb * t_m[:, :, None], 0.04, 0.88), 0.20 + 0.48 * barrel + 0.25 * lip + 0.07 * t_grit, 11.0)

    # 8. Weathered Song Qing-zhuan stupa brick (`古刹风化青砖`) for Shaolin Pagoda Forest
    rows_b, cols_b = 14, 7
    ry = y * rows_b
    ri = np.floor(ry).astype(np.int32) % rows_b
    fy = ry - np.floor(ry)
    rx = (x * cols_b + (ri % 2).astype(np.float32) * 0.5) % cols_b
    ci = np.floor(rx).astype(np.int32) % cols_b
    fx = rx - np.floor(rx)
    b_mask = ((np.minimum(fx, 1.0 - fx) > 0.04) & (np.minimum(fy, 1.0 - fy) > 0.07)).astype(np.float32)
    rng_b = np.random.default_rng(6571)
    b_hash = rng_b.random((rows_b, cols_b), dtype=np.float32)[ri, ci]
    b_grit = fft_noise(28.0, 200.0, 1.0, 6572)
    b_drip = fft_noise(6.0, 52.0, 1.7, 6573, ax=0.4, ay=2.6)
    b_moss = np.clip((1.0 - b_mask) * (fft_noise(6.0, 48.0, 1.7, 6574) - 0.38) * 3.0, 0.0, 0.72)
    brick_rgb = np.stack([
        (0.36 + 0.11 * b_hash + 0.09 * (b_grit - 0.5) - 0.14 * np.clip(b_drip - 0.45, 0.0, 1.0)) * b_mask + 0.20 * (1.0 - b_mask),
        (0.34 + 0.10 * b_hash + 0.09 * (b_grit - 0.5) - 0.14 * np.clip(b_drip - 0.45, 0.0, 1.0)) * b_mask + 0.19 * (1.0 - b_mask),
        (0.30 + 0.09 * b_hash + 0.08 * (b_grit - 0.5) - 0.12 * np.clip(b_drip - 0.45, 0.0, 1.0)) * b_mask + 0.17 * (1.0 - b_mask),
    ], axis=-1)
    save_pair("stupa_brick", np.clip(brick_rgb * (1.0 - b_moss[:, :, None]) + moss_rgb * b_moss[:, :, None], 0.04, 0.88), 0.22 + b_mask * (0.55 + 0.20 * b_grit), 11.0)

    # 9. Patinated Song gilded bronze (Emei golden roof, braziers, spires, calligraphy plaques)
    br_pat = fft_noise(4.0, 48.0, 1.7, 6581)
    br_gr = fft_noise(36.0, 210.0, 0.9, 6582)
    verd = np.clip((br_pat - 0.64) * 2.6, 0.0, 0.45)
    bronze_rgb = np.stack([
        (0.74 + 0.10 * (br_gr - 0.5)) * (1.0 - verd) + 0.22 * verd,
        (0.56 + 0.09 * (br_gr - 0.5)) * (1.0 - verd) + 0.40 * verd,
        (0.22 + 0.06 * (br_gr - 0.5)) * (1.0 - verd) + 0.30 * verd,
    ], axis=-1)
    save_pair("patinated_gilt", np.clip(bronze_rgb, 0.05, 0.92), 0.50 + 0.30 * br_pat + 0.20 * br_gr, 7.0)

    # 10 & 10b. Genuine Northern Song Calligraphic Plaques rendered with authentic Chinese calligraphy TTF!
    from PIL import ImageDraw, ImageFont

    def load_calligraphy_font(px: int):
        candidates = [
            Path(r"C:\Windows\Fonts\STXINGKA.TTF"),
            Path(r"C:\Windows\Fonts\STKAITI.TTF"),
            REPO_ROOT / "rust" / "assets" / "fonts" / "noto_serif_sc_song.ttf",
        ]
        for cand in candidates:
            if cand.is_file():
                try:
                    return ImageFont.truetype(str(cand), px)
                except OSError:
                    continue
        return ImageFont.load_default()

    def bake_calligraphy_plaque(stem: str, text: str, bg_base: tuple[float, float, float], gold_base: tuple[float, float, float], seed: int) -> None:
        pl_bg = fft_noise(8.0, 96.0, 1.4, seed)
        pl_grain = fft_noise(20.0, 180.0, 1.1, seed + 1, ax=3.2, ay=0.45)
        border_f = ((x < 0.045) | (x > 0.955) | (y < 0.095) | (y > 0.905)).astype(np.float32)
        inner_v = (((x > 0.068) & (x < 0.086) | (x > 0.914) & (x < 0.932)) & (y > 0.145) & (y < 0.855)).astype(np.float32)
        inner_h = (((y > 0.145) & (y < 0.180) | (y > 0.820) & (y < 0.855)) & (x > 0.068) & (x < 0.932)).astype(np.float32)
        frame_g = np.clip(border_f * 0.85 + np.maximum(inner_v, inner_h), 0.0, 1.0)

        # Render authentic Chinese Song calligraphy onto 512x512 mask (compensated for 2.8:1 wide plaque aspect!)
        mask_img = Image.new("L", (sz, sz), 0)
        draw = ImageDraw.Draw(mask_img)
        font = load_calligraphy_font(126)
        # Render into a wider canvas (1024x360) then resize to 512x512 so characters have natural proportions on 1.54x0.54m plaques!
        wide_w, wide_h = 1024, 360
        wide_img = Image.new("L", (wide_w, wide_h), 0)
        wdraw = ImageDraw.Draw(wide_img)
        wfont = load_calligraphy_font(176)
        chars = list(text)
        xs = [215, 405, 595, 785]
        for ch, cx_p in zip(chars, xs):
            bb = wdraw.textbbox((0, 0), ch, font=wfont)
            cw, ch_h = bb[2] - bb[0], bb[3] - bb[1]
            wdraw.text((cx_p - cw // 2 - bb[0], wide_h // 2 - ch_h // 2 - bb[1]), ch, fill=255, font=wfont)
        glyph = np.asarray(wide_img.resize((sz, sz), Image.Resampling.LANCZOS), dtype=np.float32) / 255.0

        # Small authentic vermilion imperial seal on left (`宋`)
        seal_img = Image.new("L", (wide_w, wide_h), 0)
        sdraw = ImageDraw.Draw(seal_img)
        sdraw.rectangle([98, 132, 142, 224], fill=255)
        sfont = load_calligraphy_font(34)
        sdraw.text((103, 158), "宋", fill=40, font=sfont)
        seal = np.asarray(seal_img.resize((sz, sz), Image.Resampling.LANCZOS), dtype=np.float32) / 255.0

        gold_patina = 0.86 + 0.14 * pl_bg
        gold_m = np.clip(np.maximum(frame_g, glyph), 0.0, 1.0)
        bg_mod = 0.78 + 0.28 * pl_bg + 0.14 * (pl_grain - 0.5)
        plaque_rgb = np.stack([
            bg_base[0] * bg_mod * (1.0 - gold_m) + gold_base[0] * gold_patina * gold_m,
            bg_base[1] * bg_mod * (1.0 - gold_m) + gold_base[1] * gold_patina * gold_m,
            bg_base[2] * bg_mod * (1.0 - gold_m) + gold_base[2] * gold_patina * gold_m,
        ], axis=-1)
        plaque_rgb = plaque_rgb * (1.0 - seal[:, :, None]) + np.array([0.66, 0.13, 0.10], dtype=np.float32) * seal[:, :, None]
        save_pair(stem, np.clip(plaque_rgb, 0.04, 0.92), 0.32 + 0.52 * gold_m + 0.12 * pl_grain, 8.5)

    bake_calligraphy_plaque("song_plaque", "盛世太平", (0.12, 0.08, 0.07), (0.86, 0.67, 0.25), 6591)
    bake_calligraphy_plaque("song_paifang_plaque", "山高水长", (0.20, 0.21, 0.20), (0.82, 0.65, 0.26), 6595)
    bake_calligraphy_plaque("emei_plaque", "金顶华藏", (0.14, 0.07, 0.06), (0.88, 0.70, 0.27), 6598)

    # 11. Warm handmade paper lattice screen (`明瓦/高丽纸窗`) + fine bamboo weave
    scr_fib = fft_noise(24.0, 180.0, 1.1, 6601)
    scr_warm = fft_noise(3.0, 20.0, 2.0, 6602)
    sub_grid = ((np.minimum((x * 16.0) % 1.0, 1.0 - (x * 16.0) % 1.0) < 0.06) | (np.minimum((y * 16.0) % 1.0, 1.0 - (y * 16.0) % 1.0) < 0.06)).astype(np.float32)
    scr_rgb = np.stack([
        (0.76 + 0.10 * (scr_warm - 0.5) + 0.06 * (scr_fib - 0.5)) * (1.0 - 0.72 * sub_grid) + 0.22 * sub_grid,
        (0.60 + 0.09 * (scr_warm - 0.5) + 0.05 * (scr_fib - 0.5)) * (1.0 - 0.72 * sub_grid) + 0.11 * sub_grid,
        (0.36 + 0.07 * (scr_warm - 0.5) + 0.04 * (scr_fib - 0.5)) * (1.0 - 0.72 * sub_grid) + 0.06 * sub_grid,
    ], axis=-1)
    save_pair("warm_lattice_paper", np.clip(scr_rgb, 0.05, 0.92), 0.40 + 0.45 * sub_grid + 0.15 * scr_fib, 6.5)

    # 12. Iron-banded slatted oak cargo crate (`海丝铁箍木箱`)
    cx_slat = (np.minimum((y * 6.0) % 1.0, 1.0 - (y * 6.0) % 1.0) < 0.045).astype(np.float32)
    iron_band = ((np.abs(x - 0.12) < 0.038) | (np.abs(x - 0.88) < 0.038) | (np.abs(y - 0.12) < 0.038) | (np.abs(y - 0.88) < 0.038)).astype(np.float32)
    c_fib = fft_noise(16.0, 180.0, 1.1, 6611, ax=3.2, ay=0.4)
    c_grime = fft_noise(3.0, 24.0, 1.9, 6612)
    crate_rgb = np.stack([
        (0.38 + 0.10 * (c_fib - 0.5) - 0.10 * (0.5 - c_grime)) * (1.0 - 0.7 * cx_slat) * (1.0 - iron_band) + 0.14 * iron_band,
        (0.28 + 0.08 * (c_fib - 0.5) - 0.08 * (0.5 - c_grime)) * (1.0 - 0.7 * cx_slat) * (1.0 - iron_band) + 0.13 * iron_band,
        (0.18 + 0.06 * (c_fib - 0.5) - 0.06 * (0.5 - c_grime)) * (1.0 - 0.7 * cx_slat) * (1.0 - iron_band) + 0.12 * iron_band,
    ], axis=-1)
    save_pair("iron_cargo_crate", np.clip(crate_rgb, 0.04, 0.85), (1.0 - cx_slat) * (0.45 + 0.25 * c_fib) + 0.28 * iron_band, 9.5)

    # 13. Song celadon-and-cinnabar silk brocade (`宋锦祥云锦缎`)
    silk_f = fft_noise(18.0, 150.0, 1.2, 6621)
    cloud = 0.5 + 0.5 * np.sin(x * 8.0 * np.pi + np.sin(y * 6.0 * np.pi) * 1.4) * np.cos(y * 8.0 * np.pi)
    gold_th = np.clip((cloud - 0.74) * 4.5, 0.0, 1.0)
    silk_rgb = np.stack([
        0.22 + 0.06 * (silk_f - 0.5) + 0.52 * gold_th,
        0.42 + 0.08 * (silk_f - 0.5) + 0.24 * gold_th,
        0.38 + 0.07 * (silk_f - 0.5) - 0.12 * gold_th,
    ], axis=-1)
    save_pair("song_brocade_silk", np.clip(silk_rgb, 0.05, 0.90), 0.45 + 0.30 * gold_th + 0.20 * silk_f, 6.0)

    print(f"[m65] Pre-baked 14 weathered 512x512 JPEG Albedo + 256x256 Scharr Normal PBR pairs -> {TEX_CACHE_DIR}")


# ---------------------------------------------------------------------------
# Phase 2: GLB Budget & Integrity Auditor
# ---------------------------------------------------------------------------

def audit_glb(glb_path: Path) -> dict:
    raw = glb_path.read_bytes()
    size_bytes = len(raw)
    if len(raw) < 20 or raw[:4] != b"glTF":
        raise RuntimeError(f"{glb_path.name}: invalid glTF magic")
    chunk_len, chunk_type = struct.unpack_from("<II", raw, 12)
    if chunk_type != 0x4E4F534A:
        raise RuntimeError(f"{glb_path.name}: missing JSON chunk")
    doc = json.loads(raw[20 : 20 + chunk_len].decode("utf-8"))

    accessors = doc.get("accessors", [])
    total_tris = 0
    total_verts = 0
    missing_tangents = 0
    mins = [1e9, 1e9, 1e9]
    maxs = [-1e9, -1e9, -1e9]
    for mesh in doc.get("meshes", []):
        for prim in mesh.get("primitives", []):
            attrs = prim.get("attributes", {})
            if "TANGENT" not in attrs:
                missing_tangents += 1
            if "POSITION" in attrs:
                acc = accessors[attrs["POSITION"]]
                total_verts += acc["count"]
                if "min" in acc and "max" in acc:
                    for k in range(3):
                        mins[k] = min(mins[k], acc["min"][k])
                        maxs[k] = max(maxs[k], acc["max"][k])
            if "indices" in prim:
                total_tris += accessors[prim["indices"]]["count"] // 3
            elif "POSITION" in attrs:
                total_tris += accessors[attrs["POSITION"]]["count"] // 3

    packed_images = len(doc.get("images", []))
    if size_bytes > MAX_BYTES_PER_GLB:
        raise RuntimeError(f"{glb_path.name}: {size_bytes} B > {MAX_BYTES_PER_GLB} B budget")
    if total_tris > MAX_TRIS_PER_GLB:
        raise RuntimeError(f"{glb_path.name}: {total_tris} tris > {MAX_TRIS_PER_GLB} budget")
    if missing_tangents > 0:
        raise RuntimeError(f"{glb_path.name}: missing TANGENT on {missing_tangents} prims")
    if packed_images < 2:
        raise RuntimeError(f"{glb_path.name}: expected >= 2 packed PBR images (albedo+normal), got {packed_images}")

    return {
        "file": str(glb_path.relative_to(MODELS_DIR)).replace("\\", "/"),
        "size_kib": round(size_bytes / 1024.0, 1),
        "triangles": total_tris,
        "vertices": total_verts,
        "packed_images": packed_images,
        "bounds_y": [round(mins[1], 3), round(maxs[1], 3)],
    }


# ---------------------------------------------------------------------------
# Phase 3: Blender 5.3.0 Worker (Sculpted Geometry + Packed Normal PBR)
# ---------------------------------------------------------------------------

def run_worker(asset_key: str, out_glb: Path) -> None:
    import bmesh
    import bpy
    from mathutils import Euler, Matrix, Vector

    bpy.ops.wm.read_factory_settings(use_empty=True)
    for col in list(bpy.data.collections):
        bpy.data.collections.remove(col)
    scene = bpy.context.scene

    def make_mat(
        name: str,
        tex_stem: str,
        rough: float = 0.72,
        metallic: float = 0.0,
        tint: tuple[float, float, float] | None = None,
        emit_strength: float = 0.0,
        emit_rgb: tuple[float, float, float] | None = None,
        norm_strength: float = 0.95,
        double_sided: bool = False,
    ) -> bpy.types.Material:
        mat = bpy.data.materials.new(name)
        mat.use_nodes = True
        mat.use_backface_culling = not double_sided
        nt = mat.node_tree
        bsdf = nt.nodes.get("Principled BSDF")
        bsdf.inputs["Roughness"].default_value = rough
        bsdf.inputs["Metallic"].default_value = metallic

        img_d = bpy.data.images.load(str(TEX_CACHE_DIR / f"{tex_stem}_diff.jpg"))
        img_d.pack()
        td = nt.nodes.new("ShaderNodeTexImage")
        td.image = img_d

        if tint is not None:
            mix = nt.nodes.new("ShaderNodeMix")
            mix.data_type = "RGBA"
            mix.blend_type = "MULTIPLY"
            mix.inputs["Factor"].default_value = 1.0
            mix.inputs[7].default_value = (tint[0], tint[1], tint[2], 1.0)
            nt.links.new(td.outputs["Color"], mix.inputs[6])
            nt.links.new(mix.outputs[2], bsdf.inputs["Base Color"])
        else:
            nt.links.new(td.outputs["Color"], bsdf.inputs["Base Color"])

        img_n = bpy.data.images.load(str(TEX_CACHE_DIR / f"{tex_stem}_norm.png"))
        img_n.colorspace_settings.name = "Non-Color"
        img_n.pack()
        tn = nt.nodes.new("ShaderNodeTexImage")
        tn.image = img_n
        nmap = nt.nodes.new("ShaderNodeNormalMap")
        nmap.inputs["Strength"].default_value = norm_strength
        nt.links.new(tn.outputs["Color"], nmap.inputs["Color"])
        nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])

        if emit_strength > 0.0:
            if emit_rgb is not None:
                bsdf.inputs["Emission Color"].default_value = (emit_rgb[0], emit_rgb[1], emit_rgb[2], 1.0)
            else:
                nt.links.new(td.outputs["Color"], bsdf.inputs["Emission Color"])
            bsdf.inputs["Emission Strength"].default_value = emit_strength
        return mat

    # BMesh geometric helpers with clean box-projected world-scale UVs (zero UV stretching!)
    def bm_box(bm: bmesh.types.BMesh, dims: tuple[float, float, float], loc: tuple[float, float, float], rot=(0.0, 0.0, 0.0), bevel: float = 0.0, mi: int = 0) -> None:
        m = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4() @ Matrix.Diagonal((dims[0], dims[1], dims[2], 1.0))
        res = bmesh.ops.create_cube(bm, size=1.0, matrix=m)
        verts = res["verts"]
        faces = list({f for v in verts for f in v.link_faces})
        for f in faces:
            f.material_index = mi
        if bevel > 0.0:
            edges = list({e for f in faces for e in f.edges})
            bmesh.ops.bevel(bm, geom=edges, offset=bevel, segments=2, affect="EDGES", clamp_overlap=True)

    def bm_cyl(bm: bmesh.types.BMesh, r1: float, r2: float, depth: float, loc: tuple[float, float, float], rot=(0.0, 0.0, 0.0), segs: int = 16, mi: int = 0) -> None:
        m = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4()
        res = bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=segs, radius1=r1, radius2=r2, depth=depth, matrix=m)
        for v in res["verts"]:
            for f in v.link_faces:
                f.material_index = mi
                f.smooth = True

    def bm_sphere(bm: bmesh.types.BMesh, r: float, scale: tuple[float, float, float], loc: tuple[float, float, float], rot=(0.0, 0.0, 0.0), segs: int = 14, rings: int = 10, mi: int = 0) -> None:
        m = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4() @ Matrix.Diagonal((scale[0], scale[1], scale[2], 1.0))
        res = bmesh.ops.create_uvsphere(bm, u_segments=segs, v_segments=rings, radius=r, matrix=m)
        for v in res["verts"]:
            for f in v.link_faces:
                f.material_index = mi
                f.smooth = True

    def bm_loft_tube(bm: bmesh.types.BMesh, rings_pts: list[list[tuple[float, float, float]]], closed_u: bool = True, cap_ends: bool = True, mi: int = 0, smooth: bool = True) -> None:
        bm_rings = [[bm.verts.new(p) for p in ring] for ring in rings_pts]
        nu = len(bm_rings[0])
        nv = len(bm_rings)
        for iv in range(nv - 1):
            r0, r1 = bm_rings[iv], bm_rings[iv + 1]
            span = nu if closed_u else nu - 1
            for iu in range(span):
                jn = (iu + 1) % nu
                try:
                    f = bm.faces.new((r0[iu], r0[jn], r1[jn], r1[iu]))
                    f.material_index = mi
                    f.smooth = smooth
                except ValueError:
                    pass
        if cap_ends and closed_u and nu >= 3:
            for ring, rev in ((bm_rings[0], True), (bm_rings[-1], False)):
                try:
                    f = bm.faces.new(tuple(reversed(ring)) if rev else tuple(ring))
                    f.material_index = mi
                    f.smooth = False
                except ValueError:
                    pass

    def bm_curved_eave_roof(
        bm: bmesh.types.BMesh,
        w: float,
        d: float,
        z_base: float,
        h: float,
        overhang: float = 0.45,
        curve_up: float = 0.24,
        mi: int = 0,
        cx: float = 0.0,
        cy: float = 0.0,
    ) -> None:
        """Authentic Northern Song sweeping concave hipped roof with upturned flying corner eaves (`飞檐`) centered at `(cx, cy)`."""
        nx, ny = 8, 6
        ridge_x = max(0.25, w * 0.34)
        grid = []
        for iy in range(ny + 1):
            row = []
            ty = (iy / ny) * 2.0 - 1.0
            for ix in range(nx + 1):
                tx = (ix / nx) * 2.0 - 1.0
                lx = tx * (w * 0.5 + overhang)
                ly = ty * (d * 0.5 + overhang)
                # Distance from ridge line (lx in [-ridge_x, ridge_x], ly=0)
                dx_r = max(0.0, abs(lx) - ridge_x) / max(w * 0.5 + overhang - ridge_x, 0.2)
                dy_r = abs(ly) / max(d * 0.5 + overhang, 0.2)
                dist = min(1.0, max(dx_r, dy_r))
                # Concave Song roof profile (`反宇`) + flying corner lift (`起翘`)
                slope = (1.0 - dist) ** 1.48
                corner_lift = ((abs(tx) * abs(ty)) ** 2.2) * curve_up
                pz = z_base + h * slope + corner_lift
                row.append(bm.verts.new((cx + lx, cy + ly, pz)))
            grid.append(row)
        # Top roof surface + soffit thickness slab
        thick = 0.10
        bot_grid = [[bm.verts.new((v.co.x, v.co.y, v.co.z - thick)) for v in row] for row in grid]
        for iy in range(ny):
            for ix in range(nx):
                f_top = bm.faces.new((grid[iy][ix], grid[iy][ix + 1], grid[iy + 1][ix + 1], grid[iy + 1][ix]))
                f_top.material_index = mi
                f_top.smooth = True
                f_bot = bm.faces.new((bot_grid[iy][ix], bot_grid[iy + 1][ix], bot_grid[iy + 1][ix + 1], bot_grid[iy][ix + 1]))
                f_bot.material_index = mi
                f_bot.smooth = False
        # Close outer eave skirt
        for ix in range(nx):
            for row_t, row_b, flip in ((grid[0], bot_grid[0], False), (grid[ny], bot_grid[ny], True)):
                verts = (row_t[ix], row_b[ix], row_b[ix + 1], row_t[ix + 1])
                f = bm.faces.new(tuple(reversed(verts)) if flip else verts)
                f.material_index = mi
        for iy in range(ny):
            for ix, flip in ((0, True), (nx, False)):
                verts = (grid[iy][ix], bot_grid[iy][ix], bot_grid[iy + 1][ix], grid[iy + 1][ix])
                f = bm.faces.new(tuple(reversed(verts)) if flip else verts)
                f.material_index = mi

    def finalize_and_export(
        objs: list[bpy.types.Object],
        uv_scale: float = 0.85,
        snap_ground: bool = True,
        plaque_uv: tuple[int, float, float, float] | None = None,
    ) -> None:
        # Join into single cleanly UV-mapped, triangulated mesh with bottom flush at Z=0 (Y=0 in Bevy!)
        bpy.ops.object.select_all(action="DESELECT")
        for o in objs:
            o.select_set(True)
        bpy.context.view_layer.objects.active = objs[0]
        if len(objs) > 1:
            bpy.ops.object.join()
        obj = bpy.context.view_layer.objects.active
        bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)

        bm = bmesh.new()
        bm.from_mesh(obj.data)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        bmesh.ops.triangulate(bm, faces=bm.faces)

        if snap_ground and len(bm.verts) > 0:
            min_z = min(v.co.z for v in bm.verts)
            for v in bm.verts:
                v.co.z -= min_z

        # Tri-planar box-projected UVs scaled in meters so 512px Albedo & Scharr Normals NEVER stretch!
        uv_layer = bm.loops.layers.uv.verify()
        for f in bm.faces:
            if plaque_uv is not None and f.material_index == plaque_uv[0]:
                _, half_w, z_bot, h_pl = plaque_uv
                flip_u = f.normal.y > 0.0
                for loop in f.loops:
                    co = loop.vert.co
                    u = max(0.0, min(1.0, (co.x + half_w) / (2.0 * half_w)))
                    if flip_u:
                        u = 1.0 - u
                    v = max(0.0, min(1.0, (co.z - z_bot) / h_pl))
                    loop[uv_layer].uv = (u, v)
                continue
            n = f.normal
            ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
            for loop in f.loops:
                co = loop.vert.co
                if az >= ax and az >= ay:
                    u, v = co.x * uv_scale, co.y * uv_scale
                elif ax >= ay:
                    u, v = co.y * uv_scale, co.z * uv_scale
                else:
                    u, v = co.x * uv_scale, co.z * uv_scale
                loop[uv_layer].uv = (u, v)

        bm.to_mesh(obj.data)
        bm.free()
        obj.data.update()

        out_glb.parent.mkdir(parents=True, exist_ok=True)
        bpy.ops.export_scene.gltf(
            filepath=str(out_glb),
            export_format="GLB",
            use_selection=True,
            export_yup=True,
            export_apply=True,
            export_normals=True,
            export_tangents=True,
            export_materials="EXPORT",
            export_image_format="AUTO",
        )

    def bm_to_obj(name: str, bm: bmesh.types.BMesh, mats: list[bpy.types.Material]) -> bpy.types.Object:
        mesh = bpy.data.meshes.new(name)
        bm.to_mesh(mesh)
        bm.free()
        obj = bpy.data.objects.new(name, mesh)
        scene.collection.objects.link(obj)
        for m in mats:
            obj.data.materials.append(m)
        return obj

    # -----------------------------------------------------------------------
    # 1 & 2. Anatomical Northern Song Stone Guardian Lions (`石狮抱鼓石座`)
    # Uses Blender Metaballs -> Voxel Remesh for seamless feline musculature!
    # -----------------------------------------------------------------------
    if asset_key in ("song_stone_lion_pedestal", "stone_guardian_lion"):
        is_cub_variant = asset_key == "stone_guardian_lion"
        m_gran = make_mat("CarvedMossGranite", "carved_granite", rough=0.80, norm_strength=1.15)
        m_dark = make_mat("DarkCarvedGranite", "carved_granite", rough=0.86, tint=(0.68, 0.68, 0.66), norm_strength=1.2)
        m_gilt = make_mat("StoneBellBronze", "patinated_gilt", rough=0.45, metallic=0.65)
        mats = [m_gran, m_dark, m_gilt]

        # A. Ornate Northern Song `须弥座` (Xumizuo) Stepped Lotus-Petal Pedestal (`0.0 -> 0.84 m`)
        bm_p = bmesh.new()
        bm_box(bm_p, (0.98, 1.24, 0.14), (0.0, 0.0, 0.07), bevel=0.022, mi=1)
        bm_box(bm_p, (0.88, 1.14, 0.08), (0.0, 0.0, 0.18), bevel=0.018, mi=0)
        # 16 carved upright lotus petals (`仰莲`) around lower collar
        for side_s in (-1.0, 1.0):
            for k in range(5):
                py = -0.42 + k * 0.21
                bm_box(bm_p, (0.08, 0.16, 0.12), (side_s * 0.42, py, 0.25), rot=(0.0, side_s * 0.25, 0.0), bevel=0.015, mi=0)
            for k in range(4):
                px = -0.30 + k * 0.20
                bm_box(bm_p, (0.16, 0.08, 0.12), (px, side_s * 0.54, 0.25), rot=(-side_s * 0.25, 0.0, 0.0), bevel=0.015, mi=0)
        # Recessed waist (`束腰`) with corner pilasters & sunken relief frames
        bm_box(bm_p, (0.74, 0.98, 0.34), (0.0, 0.0, 0.44), bevel=0.018, mi=0)
        for sx in (-0.36, 0.36):
            for sy in (-0.48, 0.48):
                bm_box(bm_p, (0.10, 0.10, 0.36), (sx, sy, 0.44), bevel=0.012, mi=1)
        for sx in (-0.375, 0.375):
            bm_box(bm_p, (0.03, 0.62, 0.20), (sx, 0.0, 0.44), bevel=0.008, mi=1)
        # Inverted lotus cornice (`覆莲`) + top slab + carved brocade saddlecloth (`锦袱`) with hanging corner tassels
        bm_box(bm_p, (0.90, 1.16, 0.12), (0.0, 0.0, 0.67), bevel=0.020, mi=0)
        bm_box(bm_p, (0.96, 1.22, 0.11), (0.0, 0.0, 0.785), bevel=0.022, mi=0)
        for sx in (-0.49, 0.49):
            bm_box(bm_p, (0.05, 0.72, 0.18), (sx, 0.0, 0.73), rot=(0.0, -sx * 0.18, 0.0), bevel=0.012, mi=1)
        for sy in (-0.62, 0.62):
            bm_box(bm_p, (0.64, 0.05, 0.18), (0.0, sy, 0.73), rot=(sy * 0.18, 0.0, 0.0), bevel=0.012, mi=1)

        # B. Sculpted Continuous Feline Musculature via Blender Metaballs -> Smooth Voxel Mesh (facing +Y!)
        mb = bpy.data.metaballs.new("LionSculptMB")
        mb.resolution = 0.038
        mb.threshold = 0.60
        mb_obj = bpy.data.objects.new("LionSculpt", mb)
        scene.collection.objects.link(mb_obj)

        def add_mb(co, r, sx=1.0, sy=1.0, sz=1.0, rot=(0.0, 0.0, 0.0), neg=False):
            e = mb.elements.new(type="ELLIPSOID")
            e.co = co
            e.radius = r
            e.size_x = sx
            e.size_y = sy
            e.size_z = sz
            e.rotation = Euler(rot, "XYZ").to_quaternion()
            e.use_negative = neg

        # Crouched muscular haunches, narrow waist, powerful vaulted leonine chest & neck
        add_mb((0.0, -0.24, 1.04), 0.26, 1.15, 1.25, 0.95)
        add_mb((-0.18, -0.20, 1.00), 0.19, 0.85, 1.25, 0.95)
        add_mb((0.18, -0.20, 1.00), 0.19, 0.85, 1.25, 0.95)
        # Folded hind legs & ankles planted on plinth
        for sx in (-0.23, 0.23):
            add_mb((sx, -0.06, 0.92), 0.12, 0.85, 1.45, 0.65)
            add_mb((sx, -0.32, 0.92), 0.11, 0.80, 1.10, 0.70)
        # Arching muscular spine & broad heroic ribcage
        add_mb((0.0, -0.04, 1.20), 0.24, 0.95, 1.15, 1.05, rot=(0.35, 0.0, 0.0))
        add_mb((0.0, 0.14, 1.38), 0.28, 1.12, 1.02, 1.16, rot=(0.22, 0.0, 0.0))
        # Bulging shoulder deltoids & planted muscular forelegs
        for sx in (-0.21, 0.21):
            add_mb((sx, 0.20, 1.32), 0.14, 0.90, 0.95, 1.15)
            add_mb((sx, 0.24, 1.12), 0.105, 0.85, 0.95, 1.55, rot=(0.12, 0.0, 0.0))
            add_mb((sx, 0.28, 0.92), 0.105, 1.05, 1.35, 0.65)
        # Raised right paw resting atop sculpted brocade ball (or playful cub)
        add_mb((0.21, 0.36, 1.05), 0.10, 1.0, 1.25, 0.72)
        # Thick arched neck, full sculptural mane cowl & fierce leonine skull, brow ridge, wide cheekbones & roaring muzzle
        add_mb((0.0, 0.14, 1.56), 0.24, 1.18, 1.10, 1.15)
        add_mb((0.0, 0.06, 1.66), 0.23, 1.24, 0.96, 1.12)  # Continuous sculpted mane cowl fusing curls cleanly into neck!
        add_mb((0.0, 0.24, 1.74), 0.23, 1.12, 1.06, 0.98)
        # Heavy overhanging fierce brow ridge & broad feline snout
        add_mb((0.0, 0.38, 1.80), 0.13, 1.45, 0.85, 0.65)
        add_mb((0.0, 0.44, 1.69), 0.13, 1.28, 1.00, 0.72)
        # Roaring open lower jaw
        add_mb((0.0, 0.42, 1.58), 0.105, 1.12, 0.98, 0.52, rot=(-0.25, 0.0, 0.0))
        # Negative cavity sculpting open snarling mouth!
        add_mb((0.0, 0.48, 1.635), 0.078, 1.25, 1.05, 0.55, neg=True)
        # Negative sockets around eye orbits for crisp fierce shadow depth
        for sx in (-0.11, 0.11):
            add_mb((sx, 0.42, 1.75), 0.052, 1.0, 0.75, 0.80, neg=True)
        # Sweeping S-curved sculpted tail hugging left haunch & rising up the back
        for ti in range(7):
            tt = ti / 6.0
            tx = -0.14 - math.sin(tt * math.pi) * 0.11
            ty = -0.42 + tt * 0.14
            tz = 0.96 + tt * 0.44
            add_mb((tx, ty, tz), 0.075 - tt * 0.010, 1.0, 1.0, 1.15)

        bpy.ops.object.select_all(action="DESELECT")
        mb_obj.select_set(True)
        bpy.context.view_layer.objects.active = mb_obj
        bpy.ops.object.convert(target="MESH")
        lion_obj = bpy.context.view_layer.objects.active
        lion_obj.data.materials.append(m_gran)
        lion_obj.data.materials.append(m_dark)
        lion_obj.data.materials.append(m_gilt)
        # Smooth & decimate cleanly to ~3,200 crisp tris (zero polygon bloat, silky organic musculature!)
        sm = lion_obj.modifiers.new("Smooth", "SMOOTH")
        sm.factor = 0.45
        sm.iterations = 3
        dec = lion_obj.modifiers.new("Decimate", "DECIMATE")
        dec.ratio = 0.36
        bpy.ops.object.modifier_apply(modifier="Smooth")
        bpy.ops.object.modifier_apply(modifier="Decimate")

        # C. Crisp Carved Architectural Details atop the Sculpted Body (ears, fangs, eyes, 24 spiral mane curls, collar bell, carved brocade ball)
        bm_d = bmesh.new()
        # Fierce bulging stone eyes, compact carved feline ears & roaring fangs
        for sx in (-0.105, 0.105):
            bm_sphere(bm_d, 0.038, (1.0, 0.9, 0.9), (sx, 0.415, 1.75), segs=10, rings=8, mi=1)
            # Compact rounded Song carved stone lion ears tucked cleanly behind the brow (ZERO spiky cones!)
            bm_sphere(bm_d, 0.048, (0.95, 0.65, 1.10), (sx * 1.65, 0.19, 1.90), rot=(0.18, sx * 0.45, 0.0), segs=10, rings=8, mi=0)
            # Roaring upper & lower canine fangs
            bm_cyl(bm_d, 0.015, 0.004, 0.052, (sx * 0.65, 0.48, 1.655), rot=(math.pi, 0.0, 0.0), segs=6, mi=1)
            bm_cyl(bm_d, 0.013, 0.004, 0.045, (sx * 0.62, 0.47, 1.605), segs=6, mi=1)
        # Broad flared feline nose
        bm_sphere(bm_d, 0.052, (1.35, 0.9, 0.85), (0.0, 0.505, 1.725), segs=10, rings=8, mi=1)
        # 22 carved Song `螺发` relief curls nestled tightly HALF-EMBEDDED into the sculpted stone mane cowl (ZERO floating grapes!)
        for ring_i, (rad_m, z_off, y_off, cnt) in enumerate([(0.195, 1.72, 0.15, 10), (0.228, 1.57, 0.07, 12)]):
            for k in range(cnt):
                a = (k / float(cnt)) * math.tau + ring_i * 0.28
                mx = math.cos(a) * rad_m
                mz = z_off + math.sin(a) * (rad_m * 0.78)
                my = y_off - abs(math.cos(a)) * 0.04
                if mz > 1.38 or my < 0.10:
                    bm_sphere(bm_d, 0.046, (1.0, 0.82, 0.95), (mx, my, mz), segs=8, rings=6, mi=0)
        # Carved ceremonial stone collar ribbon & hanging bronze-patina chest bell (`项铃`)
        for k in range(10):
            a = -0.95 + (k / 9.0) * 1.90
            bm_box(bm_d, (0.06, 0.045, 0.065), (math.sin(a) * 0.22, 0.14 + math.cos(a) * 0.18, 1.46 - math.cos(a) * 0.08), rot=(0.2, 0.0, -a), bevel=0.008, mi=1)
        bm_sphere(bm_d, 0.058, (1.0, 0.92, 1.08), (0.0, 0.36, 1.36), segs=12, rings=8, mi=2)
        # Carved embroidered silk ball (`绣球`) with crisscross ribbon relief under right forepaw
        ball_c = (0.22, 0.43, 0.94)
        bm_sphere(bm_d, 0.135, (1.0, 1.0, 1.0), ball_c, segs=14, rings=10, mi=1)
        for ang in (0.0, math.pi * 0.33, math.pi * 0.66):
            bm_cyl(bm_d, 0.142, 0.142, 0.026, ball_c, rot=(ang, 0.5, 0.0), segs=14, mi=0)
        if is_cub_variant:
            # Playful carved stone lion cub curled beside left paw (`戏狮幼崽`)
            bm_sphere(bm_d, 0.095, (1.15, 1.35, 0.90), (-0.24, 0.40, 0.92), segs=12, rings=8, mi=0)
            bm_sphere(bm_d, 0.072, (1.0, 1.0, 1.0), (-0.22, 0.48, 1.00), segs=10, rings=8, mi=0)

        ped_obj = bm_to_obj("LionPedestal", bm_p, mats)
        det_obj = bm_to_obj("LionDetails", bm_d, mats)
        finalize_and_export([ped_obj, lion_obj, det_obj], uv_scale=1.15)

    # -----------------------------------------------------------------------
    # 3. Ocean-Going Northern Song *Fuchuan* Junk (`大宋福船`)
    # True lofted curved V-hull, stern Lou-chuan deckhouse, 3 cambered batten sails!
    # -----------------------------------------------------------------------
    elif asset_key == "song_fuchuan_junk":
        m_hull = make_mat("FuchuanHull", "ship_camphor", rough=0.76, norm_strength=1.15)
        m_dark = make_mat("TarredKeel", "ship_camphor", rough=0.68, tint=(0.48, 0.46, 0.44), norm_strength=1.20)
        m_lacq = make_mat("SongTrimLacquer", "aged_lacquer", rough=0.52, norm_strength=0.90)
        m_sail = make_mat("BattenSail", "batten_sail", rough=0.84, norm_strength=1.05, double_sided=True)
        m_gilt = make_mat("ShipBronze", "patinated_gilt", rough=0.40, metallic=0.78)
        m_win = make_mat("CabinLattice", "warm_lattice_paper", rough=0.45, emit_strength=0.65)
        m_crate = make_mat("DeckCargo", "iron_cargo_crate", rough=0.78, norm_strength=1.0)
        mats = [m_hull, m_dark, m_lacq, m_sail, m_gilt, m_win, m_crate]

        bm = bmesh.new()
        # A. Lofted curved Song V-hull (`13` cross-section frames from stern y=-8.2 to pointed upturned bow y=+6.2)
        frames = [
            # (y_pos, half_beam_top, half_beam_chine, z_keel, z_gunwale)
            (-8.2, 1.45, 0.92, 0.42, 2.85),
            (-7.0, 1.95, 1.32, 0.16, 2.55),
            (-5.2, 2.32, 1.65, 0.04, 2.18),
            (-3.0, 2.48, 1.82, 0.00, 1.96),
            (-0.6, 2.50, 1.85, 0.00, 1.92),
            (1.8, 2.28, 1.64, 0.02, 2.02),
            (3.8, 1.68, 1.10, 0.12, 2.24),
            (5.2, 0.88, 0.48, 0.34, 2.58),
            (6.2, 0.22, 0.10, 0.72, 2.98),
        ]
        hull_rings = []
        for y_p, wb, wc, zk, zg in frames:
            zm = zk + (zg - zk) * 0.46
            ring = [
                (0.0, y_p, zk),
                (wc * 0.55, y_p, zk + 0.22),
                (wc, y_p, zm),
                (wb, y_p, zg),
                (wb * 0.88, y_p, zg + 0.06),
                (-wb * 0.88, y_p, zg + 0.06),
                (-wb, y_p, zg),
                (-wc, y_p, zm),
                (-wc * 0.55, y_p, zk + 0.22),
            ]
            hull_rings.append(ring)
        bm_loft_tube(bm, hull_rings, closed_u=True, cap_ends=True, mi=0, smooth=False)

        # Dark tarred rubbing strakes & waterline fender wales (`防撞护舷木`) hugging curved hull sides
        for side_s in (-1.0, 1.0):
            for zi_frac in (0.48, 0.88):
                for i in range(len(frames) - 1):
                    y0, wb0, wc0, zk0, zg0 = frames[i]
                    y1, wb1, wc1, zk1, zg1 = frames[i + 1]
                    x0 = side_s * (wc0 + (wb0 - wc0) * zi_frac + 0.05)
                    x1 = side_s * (wc1 + (wb1 - wc1) * zi_frac + 0.05)
                    z0 = zk0 + (zg0 - zk0) * zi_frac
                    z1 = zk1 + (zg1 - zk1) * zi_frac
                    mx, my, mz = (x0 + x1) * 0.5, (y0 + y1) * 0.5, (z0 + z1) * 0.5
                    seg_l = math.sqrt((x1 - x0) ** 2 + (y1 - y0) ** 2 + (z1 - z0) ** 2)
                    yaw = -math.atan2(x1 - x0, y1 - y0)
                    pitch = math.atan2(z1 - z0, math.hypot(x1 - x0, y1 - y0))
                    bm_box(bm, (0.12, seg_l + 0.08, 0.16), (mx, my, mz), rot=(pitch, 0.0, yaw), bevel=0.015, mi=1)

        # Planked timber main deck + dark lacquered open gunwale rail stanchions (NO flat pink slabs!)
        bm_box(bm, (4.35, 11.4, 0.14), (0.0, -1.2, 1.92), bevel=0.02, mi=0)
        for side_s in (-1.0, 1.0):
            for py in (-4.4, -3.0, -1.6, -0.2, 1.2, 2.6, 3.8):
                bx = side_s * (2.32 if py < 2.2 else 1.78)
                bm_box(bm, (0.11, 0.11, 0.72), (bx, py, 2.34), bevel=0.01, mi=1)
            bm_box(bm, (0.14, 7.6, 0.11), (side_s * 2.32, -0.8, 2.68), bevel=0.015, mi=2)
            bm_box(bm, (0.09, 7.6, 0.09), (side_s * 2.32, -0.8, 2.34), bevel=0.01, mi=1)

        # Raised 2-Tier Song Stern Deckhouse (`楼船舱室`) with carved lattice windows & upturned eave roof
        bm_box(bm, (3.45, 3.60, 1.48), (0.0, -6.2, 3.12), bevel=0.03, mi=2)
        bm_box(bm, (3.85, 4.10, 0.14), (0.0, -6.2, 3.90), bevel=0.02, mi=1)
        # Carved glowing cabin lattice windows along sides & stern
        for side_s in (-1.0, 1.0):
            for wy in (-7.2, -6.2, -5.2):
                bm_box(bm, (0.08, 0.62, 0.64), (side_s * 1.74, wy, 3.24), bevel=0.01, mi=5)
                bm_box(bm, (0.11, 0.05, 0.68), (side_s * 1.75, wy, 3.24), mi=1)
                bm_box(bm, (0.11, 0.66, 0.05), (side_s * 1.75, wy, 3.24), mi=1)
        bm_box(bm, (2.35, 2.40, 1.16), (0.0, -6.35, 4.52), bevel=0.025, mi=2)
        for side_s in (-1.0, 1.0):
            bm_box(bm, (0.08, 0.95, 0.54), (side_s * 1.19, -6.35, 4.56), bevel=0.01, mi=5)
            bm_box(bm, (0.11, 0.05, 0.58), (side_s * 1.20, -6.35, 4.56), mi=1)
        bm_box(bm, (1.40, 0.08, 0.58), (0.0, -5.14, 4.56), mi=5)
        # Sweeping concave upturned Song pavilion roof centered squarely atop the stern deckhouse (`cy = -6.35`!)
        bm_curved_eave_roof(bm, 2.75, 2.75, 5.06, 0.72, overhang=0.42, curve_up=0.22, mi=1, cx=0.0, cy=-6.35)

        # Stern rudder blade, bowsprit & carved bronze ship-eye medallions (`福船船眼`)
        bm_box(bm, (0.14, 1.05, 2.25), (0.0, -8.55, 1.15), bevel=0.02, mi=1)
        bm_cyl(bm, 0.11, 0.06, 3.4, (0.0, 6.85, 3.35), rot=(-1.12, 0.0, 0.0), segs=12, mi=1)
        for side_s in (-1.0, 1.0):
            bm_sphere(bm, 0.18, (0.35, 1.1, 1.0), (side_s * 1.18, 4.65, 2.15), segs=12, rings=8, mi=4)

        # B. Three Tapered Pine Masts + Wind-Cambered 3D Bamboo-Battened Lug Sails + Rigging Stays!
        masts = [
            # (y_m, z_base, height, sail_w, sail_h, sail_z0, yaw_trim)
            (3.4, 2.0, 7.6, 3.5, 4.8, 3.6, 0.24),    # Foremast (`头桅`)
            (-0.6, 1.9, 10.6, 4.8, 6.8, 4.1, 0.18),  # Grand Mainmast (`大桅`)
            (-6.3, 5.2, 6.6, 2.9, 3.8, 6.4, 0.22),   # Mizzenmast (`尾桅`)
        ]
        for y_m, zb, mh, sw, sh, sz0, syaw in masts:
            bm_cyl(bm, 0.18, 0.09, mh, (0.0, y_m, zb + mh * 0.5), segs=12, mi=1)
            bm_sphere(bm, 0.15, (1.0, 1.0, 1.4), (0.0, y_m, zb + mh + 0.08), segs=10, rings=8, mi=4)
            # Wind-billowed curved 3D lug sail mesh (6x7 curved belly grid + real horizontal bamboo battens!)
            cy, sy_r = math.cos(syaw), math.sin(syaw)
            nu, nv = 6, 7
            s_grid = []
            for iv in range(nv + 1):
                fv = iv / float(nv)
                row = []
                # Slight trapezoidal Song lug sail taper narrower at top
                cur_w = sw * (1.06 - 0.18 * fv)
                for iu in range(nu + 1):
                    fu = iu / float(nu) - 0.5
                    lx = fu * cur_w
                    # Wind belly billowing forward along +Y (`sin(pi*fv) * cos(pi*fu)`)
                    belly = 0.62 * math.sin(fv * math.pi) * math.cos(fu * math.pi)
                    ly = 0.30 + belly
                    lz = sz0 + fv * sh + fu * 0.42 * fv  # Authentic peaked lug yard slant!
                    wx = lx * cy - ly * sy_r
                    wy = y_m + lx * sy_r + ly * cy
                    row.append(bm.verts.new((wx, wy, lz)))
                s_grid.append(row)
            # Double-sided thin cloth thickness so sails render cleanly from BOTH port & starboard
            for iv in range(nv):
                for iu in range(nu):
                    f1 = bm.faces.new((s_grid[iv][iu], s_grid[iv][iu + 1], s_grid[iv + 1][iu + 1], s_grid[iv + 1][iu]))
                    f1.material_index = 3
                    f1.smooth = True
                    # Back face offset 0.025m behind for clean two-sided shading without culling holes
            b_grid = [[bm.verts.new((v.co.x, v.co.y - 0.03, v.co.z)) for v in row] for row in s_grid]
            for iv in range(nv):
                for iu in range(nu):
                    f2 = bm.faces.new((b_grid[iv][iu], b_grid[iv + 1][iu], b_grid[iv + 1][iu + 1], b_grid[iv][iu + 1]))
                    f2.material_index = 3
                    f2.smooth = True
            # Real 3D horizontal bamboo batten ribs across each lug sail
            for iv in range(0, nv + 1):
                p_l = s_grid[iv][0].co
                p_r = s_grid[iv][nu].co
                mid = (p_l + p_r) * 0.5
                blen = (p_r - p_l).length
                ang_z = math.atan2(p_r.y - p_l.y, p_r.x - p_l.x)
                ang_y = -math.atan2(p_r.z - p_l.z, math.hypot(p_r.x - p_l.x, p_r.y - p_l.y))
                bm_cyl(bm, 0.045, 0.040, blen + 0.16, (mid.x, mid.y, mid.z), rot=(0.0, math.pi * 0.5 + ang_y, ang_z), segs=8, mi=1)
            # Diagonal standing shroud stays anchoring masthead to port & starboard bulwarks
            for side_s in (-1.0, 1.0):
                p0 = Vector((0.0, y_m, zb + mh * 0.84))
                p1 = Vector((side_s * 2.25, y_m - 0.65, 2.45))
                dv = p1 - p0
                mid = (p0 + p1) * 0.5
                quat = Vector((0.0, 0.0, 1.0)).rotation_difference(dv.normalized())
                bm_cyl(bm, 0.024, 0.024, dv.length, (mid.x, mid.y, mid.z), rot=quat.to_euler(), segs=6, mi=1)

        # C. Deck Cargo Crates & Lashed Spice Barrels
        for cx, cy, cz, cs in [(-1.05, 0.8, 2.38, 0.78), (1.10, 1.0, 2.36, 0.74), (-0.85, -2.6, 2.38, 0.82)]:
            bm_box(bm, (cs, cs * 1.15, cs * 0.88), (cx, cy, cz), rot=(0.0, 0.0, 0.18), bevel=0.02, mi=6)
        for bx, by in [(1.15, -2.4), (1.42, -3.1), (-1.25, 1.7)]:
            bm_cyl(bm, 0.28, 0.31, 0.76, (bx, by, 2.36), segs=12, mi=1)

        obj = bm_to_obj("SongFuchuanJunk", bm, mats)
        finalize_and_export([obj], uv_scale=0.45)

    # -----------------------------------------------------------------------
    # 4. Song Counterweight Harbor Crane & Iron-Banded Cargo (`港埠吊机货垛`)
    # -----------------------------------------------------------------------
    elif asset_key == "harbor_crane_and_cargo":
        m_wood = make_mat("HarborTimber", "ship_camphor", rough=0.80, norm_strength=1.15)
        m_stone = make_mat("CounterweightStone", "carved_granite", rough=0.84, norm_strength=1.1)
        m_crate = make_mat("CargoCrate", "iron_cargo_crate", rough=0.76, norm_strength=1.05)
        m_iron = make_mat("ForgedIron", "patinated_gilt", rough=0.48, metallic=0.82, tint=(0.35, 0.36, 0.38))
        mats = [m_wood, m_stone, m_crate, m_iron]

        bm = bmesh.new()
        # Stone crib & heavy mortised cross-sill timber base
        bm_box(bm, (1.85, 1.85, 0.28), (0.0, 0.0, 0.14), bevel=0.025, mi=1)
        bm_box(bm, (2.20, 0.24, 0.22), (0.0, 0.0, 0.36), bevel=0.015, mi=0)
        bm_box(bm, (0.24, 2.20, 0.22), (0.0, 0.0, 0.36), bevel=0.015, mi=0)
        # Main vertical kingpost with 4 diagonal timber knee braces & iron banding rings
        bm_cyl(bm, 0.18, 0.15, 4.15, (0.0, 0.0, 2.35), segs=12, mi=0)
        for z_band in (1.2, 2.8, 4.1):
            bm_cyl(bm, 0.185, 0.185, 0.09, (0.0, 0.0, z_band), segs=12, mi=3)
        for ang in (0.0, math.pi * 0.5, math.pi, math.pi * 1.5):
            bx, by = math.cos(ang) * 0.56, math.sin(ang) * 0.56
            bm_box(bm, (0.14, 0.14, 1.55), (bx, by, 0.98), rot=(math.sin(ang) * 0.62, -math.cos(ang) * 0.62, 0.0), bevel=0.012, mi=0)
        # Hand-cranked horizontal windlass capstan drum + iron spokes
        bm_cyl(bm, 0.16, 0.16, 0.92, (0.0, -0.32, 1.28), rot=(0.0, math.pi * 0.5, 0.0), segs=12, mi=0)
        for sx in (-0.54, 0.54):
            bm_cyl(bm, 0.035, 0.035, 0.72, (sx, -0.32, 1.28), rot=(0.6, 0.0, 0.0), segs=8, mi=3)
        # Inclined jib boom arm (`斜吊臂`) reaching toward +Y (`-Z` in Bevy) + stone counterweight basket at rear
        bm_box(bm, (0.18, 3.85, 0.20), (0.0, 0.95, 4.48), rot=(0.30, 0.0, 0.0), bevel=0.018, mi=0)
        bm_box(bm, (0.14, 1.95, 0.16), (0.0, 0.72, 3.42), rot=(0.82, 0.0, 0.0), bevel=0.015, mi=0)
        # Rear granite counterweight block lashed in timber cradle
        bm_box(bm, (0.64, 0.64, 0.54), (0.0, -0.82, 3.72), bevel=0.02, mi=1)
        # Top iron pulley wheel & taut hoist rope lowering an iron-banded spice crate neatly near deck (`z = 1.45 m`)
        bm_cyl(bm, 0.20, 0.20, 0.08, (0.0, 2.58, 4.88), rot=(0.0, math.pi * 0.5, 0.0), segs=14, mi=3)
        bm_cyl(bm, 0.025, 0.025, 2.90, (0.0, 2.58, 3.40), segs=8, mi=0)
        bm_box(bm, (0.86, 0.86, 0.78), (0.0, 2.58, 1.56), rot=(0.0, 0.0, 0.18), bevel=0.02, mi=2)
        # Grounded cargo pallet of crates, wine barrels & stoneware amphorae clustered neatly at crane base
        bm_box(bm, (1.15, 0.95, 0.74), (-1.18, 0.45, 0.37), rot=(0.0, 0.0, 0.14), bevel=0.02, mi=2)
        bm_box(bm, (0.84, 0.84, 0.68), (-1.12, 0.42, 1.08), rot=(0.0, 0.0, -0.22), bevel=0.02, mi=2)
        for bx, by in [(1.12, 0.35), (1.35, -0.35), (0.86, -0.78)]:
            bm_cyl(bm, 0.28, 0.31, 0.76, (bx, by, 0.38), segs=12, mi=0)
            bm_cyl(bm, 0.315, 0.315, 0.04, (bx, by, 0.22), segs=12, mi=3)
            bm_cyl(bm, 0.315, 0.315, 0.04, (bx, by, 0.54), segs=12, mi=3)

        obj = bm_to_obj("HarborCraneAndCargo", bm, mats)
        finalize_and_export([obj], uv_scale=0.80)

    # -----------------------------------------------------------------------
    # 5 & 6. 16-Rib Scalloped Song Oil-Paper Market Parasol & West Lake Stand
    # (Replaces smooth red/beige cones with real bamboo ribs, struts & stone drum base!)
    # -----------------------------------------------------------------------
    elif asset_key in ("market_parasol", "song_westlake_parasol_stand"):
        m_canopy = make_mat("OiledSilkCanopy", "crimson_canopy", rough=0.62, norm_strength=1.10, double_sided=True)
        m_cel = make_mat("CeladonSilkCanopy", "song_brocade_silk", rough=0.60, norm_strength=1.05, double_sided=True)
        m_bamboo = make_mat("BambooPole", "ship_camphor", rough=0.68, tint=(1.35, 1.18, 0.82), norm_strength=0.95)
        m_stone = make_mat("StoneDrumBase", "carved_granite", rough=0.82, norm_strength=1.15)
        m_gilt = make_mat("ParasolFinial", "patinated_gilt", rough=0.38, metallic=0.72)
        mats = [m_canopy, m_cel, m_bamboo, m_stone, m_gilt]
        bm = bmesh.new()

        def build_ribbed_parasol(cx: float, cy: float, z0: float, pole_h: float, rad: float, canopy_mi: int, tilt_x: float = 0.0, tilt_y: float = 0.0) -> None:
            # Turned stone drum base (`石鼓墩`) + brass collar
            if z0 < 0.05:
                bm_cyl(bm, 0.28, 0.24, 0.24, (cx, cy, 0.12), segs=14, mi=3)
                bm_cyl(bm, 0.14, 0.12, 0.10, (cx, cy, 0.27), segs=12, mi=4)
            rot_m = Euler((tilt_x, tilt_y, 0.0), "XYZ").to_matrix().to_4x4()
            pivot = Vector((cx, cy, z0))

            def xf(p: tuple[float, float, float]) -> tuple[float, float, float]:
                v = pivot + (rot_m @ Vector(p))
                return (v.x, v.y, v.z)

            # Bamboo pole with carved nodes
            p_mid = xf((0.0, 0.0, pole_h * 0.5))
            bm_cyl(bm, 0.044, 0.038, pole_h, p_mid, rot=(tilt_x, tilt_y, 0.0), segs=10, mi=2)
            for zn in (0.65, 1.25, 1.85):
                if zn < pole_h - 0.15:
                    bm_cyl(bm, 0.052, 0.052, 0.035, xf((0.0, 0.0, zn)), rot=(tilt_x, tilt_y, 0.0), segs=10, mi=4)

            # 16-gore scalloped domed canopy with real radial bamboo ribs & hanging cloth valance!
            n_ribs = 16
            top_v = bm.verts.new(xf((0.0, 0.0, pole_h + rad * 0.26)))
            ring_mid = []
            ring_edge = []
            ring_valance = []
            for k in range(n_ribs):
                a = (k / float(n_ribs)) * math.tau
                ca, sa = math.cos(a), math.sin(a)
                # Subtle scalloped drop between ribs (`0.04 m` arch)
                ring_mid.append(bm.verts.new(xf((ca * rad * 0.56, sa * rad * 0.56, pole_h + rad * 0.14))))
                ring_edge.append(bm.verts.new(xf((ca * rad, sa * rad, pole_h - rad * 0.07))))
                ring_valance.append(bm.verts.new(xf((ca * (rad + 0.03), sa * (rad + 0.03), pole_h - rad * 0.21 - (k % 2) * 0.035))))

                # Visible bamboo rib spar + underside spreader strut (`伞骨撑杆`)
                p_hub = Vector(xf((0.0, 0.0, pole_h + rad * 0.24)))
                p_tip = Vector(xf((ca * (rad + 0.06), sa * (rad + 0.06), pole_h - rad * 0.09)))
                dv = p_tip - p_hub
                m_rib = (p_hub + p_tip) * 0.5
                q_rib = Vector((0.0, 0.0, 1.0)).rotation_difference(dv.normalized())
                bm_cyl(bm, 0.014, 0.010, dv.length, (m_rib.x, m_rib.y, m_rib.z), rot=q_rib.to_euler(), segs=6, mi=2)

                if k % 2 == 0:
                    p_col = Vector(xf((0.0, 0.0, pole_h - rad * 0.26)))
                    p_str = Vector(xf((ca * rad * 0.56, sa * rad * 0.56, pole_h + rad * 0.12)))
                    sv = p_str - p_col
                    m_st = (p_col + p_str) * 0.5
                    q_st = Vector((0.0, 0.0, 1.0)).rotation_difference(sv.normalized())
                    bm_cyl(bm, 0.011, 0.011, sv.length, (m_st.x, m_st.y, m_st.z), rot=q_st.to_euler(), segs=5, mi=2)

            for k in range(n_ribs):
                kn = (k + 1) % n_ribs
                for f_pts in (
                    (top_v, ring_mid[k], ring_mid[kn]),
                    (ring_mid[k], ring_edge[k], ring_edge[kn], ring_mid[kn]),
                    (ring_edge[k], ring_valance[k], ring_valance[kn], ring_edge[kn]),
                ):
                    f = bm.faces.new(f_pts)
                    f.material_index = canopy_mi
                    f.smooth = True

            # Gilded carved lotus crown finial (`葫芦顶`)
            bm_sphere(bm, 0.075, (1.0, 1.0, 1.35), xf((0.0, 0.0, pole_h + rad * 0.31)), segs=10, rings=8, mi=4)

        if asset_key == "market_parasol":
            build_ribbed_parasol(0.0, 0.0, 0.0, 2.48, 1.48, canopy_mi=0)
        else:
            # Carved wooden umbrella stand rack holding two angled oiled-paper parasols (crimson + celadon)
            bm_box(bm, (0.96, 0.48, 0.14), (0.0, 0.0, 0.07), bevel=0.02, mi=3)
            bm_box(bm, (0.86, 0.36, 0.56), (0.0, 0.0, 0.42), bevel=0.018, mi=2)
            build_ribbed_parasol(-0.22, 0.02, 0.20, 1.72, 0.82, canopy_mi=0, tilt_x=0.14, tilt_y=-0.20)
            build_ribbed_parasol(0.24, -0.02, 0.20, 1.62, 0.76, canopy_mi=1, tilt_x=-0.12, tilt_y=0.22)

        obj = bm_to_obj("SongParasol", bm, mats)
        finalize_and_export([obj], uv_scale=0.95)

    # -----------------------------------------------------------------------
    # 7. Song Festive Street Archway (`花朝宫灯彩楼` — replaces flat grey beams/plaque!)
    # -----------------------------------------------------------------------
    elif asset_key == "song_lantern_flower_arch":
        m_lacq = make_mat("ArchLacquer", "aged_lacquer", rough=0.50, norm_strength=0.95)
        m_tile = make_mat("ArchRoofTile", "song_roof_tile", rough=0.56, norm_strength=1.15)
        m_stone = make_mat("ArchGraniteBase", "carved_granite", rough=0.82, norm_strength=1.15)
        m_plaque = make_mat("ArchCalligraphyPlaque", "song_plaque", rough=0.42, metallic=0.25, norm_strength=0.90)
        m_gilt = make_mat("ArchBronze", "patinated_gilt", rough=0.38, metallic=0.80)
        m_lant = make_mat("SilkLanternGlow", "warm_lattice_paper", rough=0.45, emit_strength=1.15, emit_rgb=(1.0, 0.76, 0.38))
        mats = [m_lacq, m_tile, m_stone, m_plaque, m_gilt, m_lant]

        bm = bmesh.new()
        # Twin weathered carved stone drum plinths (`柱础抱鼓石`) & sturdy crimson columns (`4.7 m` wide clear span!)
        for sx in (-2.42, 2.42):
            bm_box(bm, (0.64, 0.88, 0.34), (sx, 0.0, 0.17), bevel=0.03, mi=2)
            bm_cyl(bm, 0.22, 0.18, 0.24, (sx, 0.0, 0.44), segs=12, mi=2)
            bm_cyl(bm, 0.15, 0.135, 3.85, (sx, 0.0, 2.38), segs=14, mi=0)
            # Carved wooden *雀替* cloud-scroll corbel brackets bracing the main lintel
            bm_box(bm, (0.58, 0.14, 0.36), (sx - math.copysign(0.36, sx), 0.0, 3.74), rot=(0.0, math.copysign(0.28, sx), 0.0), bevel=0.015, mi=4)
            # Multi-tier *斗拱* timber bracket sets under the eaves
            for dz, dw in ((3.98, 0.38), (4.12, 0.56), (4.26, 0.74)):
                bm_box(bm, (dw, 0.42, 0.11), (sx, 0.0, dz), bevel=0.012, mi=0)
        # Double cross-beams (`额枋` & `平板枋`) + ornate vertical carved balustrade lattice between them
        bm_box(bm, (5.45, 0.22, 0.22), (0.0, 0.0, 3.92), bevel=0.02, mi=0)
        bm_box(bm, (5.65, 0.26, 0.16), (0.0, 0.0, 4.30), bevel=0.02, mi=0)
        for kx in (-1.9, -1.5, -1.1, 1.1, 1.5, 1.9):
            bm_box(bm, (0.07, 0.12, 0.28), (kx, 0.0, 4.11), bevel=0.008, mi=4)
        # Authentic Song Sweeping Concave Glazed-Tile Canopy Roof (`青黛筒瓦飞檐`, ZERO flat grey slab!)
        bm_curved_eave_roof(bm, 5.75, 1.25, 4.36, 0.68, overhang=0.42, curve_up=0.22, mi=1)
        bm_box(bm, (4.35, 0.14, 0.16), (0.0, 0.0, 5.08), bevel=0.02, mi=4)
        for sx in (-2.20, 2.20):
            bm_sphere(bm, 0.14, (1.1, 0.85, 1.45), (sx, 0.0, 5.14), segs=10, rings=8, mi=4)
        # Framed Gilded Song Calligraphic Plaque (`匾额` — dedicated UV-mapped panel, ZERO blank board!)
        bm_box(bm, (1.68, 0.18, 0.66), (0.0, 0.0, 3.88), bevel=0.02, mi=4)
        bm_box(bm, (1.54, 0.21, 0.54), (0.0, 0.0, 3.88), bevel=0.01, mi=3)
        # 4 Fluted Hexagonal Silk Palace Lanterns hanging cleanly beneath the lintel
        for lx, lz in ((-1.75, 3.32), (-0.88, 3.40), (0.88, 3.40), (1.75, 3.32)):
            bm_cyl(bm, 0.014, 0.014, 0.34, (lx, 0.0, lz + 0.36), segs=6, mi=4)
            bm_cyl(bm, 0.22, 0.14, 0.10, (lx, 0.0, lz + 0.20), segs=6, mi=0)
            bm_cyl(bm, 0.18, 0.20, 0.36, (lx, 0.0, lz), segs=6, mi=5)
            bm_cyl(bm, 0.13, 0.18, 0.08, (lx, 0.0, lz - 0.20), segs=6, mi=0)
            bm_cyl(bm, 0.032, 0.014, 0.26, (lx, 0.0, lz - 0.36), segs=6, mi=0)

        obj = bm_to_obj("SongLanternArch", bm, mats)
        finalize_and_export([obj], uv_scale=0.65, plaque_uv=(3, 0.77, 3.61, 0.54))

    # -----------------------------------------------------------------------
    # 8. Carved 4-Pillar Northern Song Stone Paifang (`石牌坊` — sweeping roofs, zero voxels!)
    # -----------------------------------------------------------------------
    elif asset_key == "stone_paifang":
        m_gran = make_mat("PaifangGranite", "carved_granite", rough=0.82, norm_strength=1.18)
        m_dark = make_mat("PaifangTrim", "carved_granite", rough=0.86, tint=(0.66, 0.65, 0.62), norm_strength=1.20)
        m_tile = make_mat("PaifangRoofTile", "song_roof_tile", rough=0.58, norm_strength=1.15)
        m_plaque = make_mat("PaifangPlaque", "song_paifang_plaque", rough=0.45, metallic=0.22, norm_strength=0.90)
        mats = [m_gran, m_dark, m_tile, m_plaque]

        bm = bmesh.new()
        # 4 carved square granite pillars with stepped drum bases (`抱鼓石`)
        for px, ph in ((-3.05, 3.45), (-1.45, 4.35), (1.45, 4.35), (3.05, 3.45)):
            bm_box(bm, (0.48, 0.86, 0.44), (px, 0.0, 0.22), bevel=0.03, mi=1)
            bm_box(bm, (0.36, 0.62, 0.30), (px, 0.0, 0.55), bevel=0.025, mi=0)
            bm_box(bm, (0.28, 0.28, ph), (px, 0.0, ph * 0.5 + 0.12), bevel=0.02, mi=0)
        # Central grand bay lintels (`额枋`), carved cloud-dragon relief frieze & gold-inscribed tablet
        bm_box(bm, (3.25, 0.30, 0.34), (0.0, 0.0, 3.55), bevel=0.022, mi=0)
        bm_box(bm, (3.15, 0.22, 0.46), (0.0, 0.0, 3.96), bevel=0.018, mi=1)
        bm_box(bm, (1.48, 0.26, 0.56), (0.0, 0.0, 3.96), bevel=0.015, mi=3)
        # Flanking side bay lintels
        for sx in (-2.25, 2.25):
            bm_box(bm, (1.85, 0.26, 0.28), (sx, 0.0, 2.95), bevel=0.02, mi=0)
            bm_box(bm, (1.75, 0.20, 0.30), (sx, 0.0, 3.24), bevel=0.015, mi=1)
        # Sweeping concave upturned Song barrel-tile roofs (`歇山飞檐` on center + 2 side bays properly offset to `cx = ±2.30`!)
        bm_curved_eave_roof(bm, 3.65, 1.08, 4.32, 0.72, overhang=0.38, curve_up=0.22, mi=2, cx=0.0, cy=0.0)
        bm_box(bm, (2.60, 0.14, 0.16), (0.0, 0.0, 5.06), bevel=0.02, mi=1)
        for sx in (-2.30, 2.30):
            bm_curved_eave_roof(bm, 1.85, 0.88, 3.45, 0.52, overhang=0.30, curve_up=0.16, mi=2, cx=sx, cy=0.0)
            bm_box(bm, (1.35, 0.12, 0.13), (sx, 0.0, 3.98), bevel=0.018, mi=1)

        obj = bm_to_obj("SongStonePaifang", bm, mats)
        finalize_and_export([obj], uv_scale=0.65, plaque_uv=(3, 0.74, 3.68, 0.56))

    # -----------------------------------------------------------------------
    # 9. Mt. Emei Golden Summit Hall (`峨眉金顶华藏殿` — dense lattice mullions, emit=0.48!)
    # -----------------------------------------------------------------------
    elif asset_key == "emei_golden_summit_hall":
        m_groof = make_mat("GildedBronzeRoof", "patinated_gilt", rough=0.34, metallic=0.84, norm_strength=1.0)
        m_gran = make_mat("EmeiCarvedStone", "carved_granite", rough=0.80, norm_strength=1.15)
        m_lacq = make_mat("ImperialCrimsonTimber", "aged_lacquer", rough=0.52, norm_strength=1.0)
        m_gilt = make_mat("GildedBronzeTrim", "patinated_gilt", rough=0.30, metallic=0.88, norm_strength=0.90)
        m_win = make_mat("EmeiWarmLattice", "warm_lattice_paper", rough=0.55, emit_strength=0.48, emit_rgb=(0.98, 0.76, 0.42))
        m_plaque = make_mat("EmeiPlaque", "emei_plaque", rough=0.42, metallic=0.35, norm_strength=0.90)
        mats = [m_groof, m_gran, m_lacq, m_gilt, m_win, m_plaque]

        bm = bmesh.new()
        # 1. Weathered carved `须弥座` terrace (`8.0m x 6.2m`) + grand stairs & lotus balustrades
        bm_box(bm, (8.00, 6.20, 0.66), (0.0, 0.0, 0.33), bevel=0.04, mi=1)
        bm_box(bm, (7.10, 5.30, 0.42), (0.0, 0.0, 0.87), bevel=0.03, mi=1)
        for side_y in (1.0, -1.0):
            for st in range(4):
                bm_box(bm, (2.46, 0.44, 0.22), (0.0, side_y * (3.12 + st * 0.36), 0.88 - st * 0.22), bevel=0.02, mi=1)
        for sx in (-3.40, -1.70, 1.70, 3.40):
            for sy in (-2.52, 2.52):
                bm_box(bm, (0.18, 0.18, 0.78), (sx, sy, 1.44), bevel=0.02, mi=1)
                bm_sphere(bm, 0.12, (1.0, 1.0, 1.2), (sx, sy, 1.88), segs=10, rings=8, mi=3)
        for sy in (-2.52, 2.52):
            for sx in (-2.55, 2.55):
                bm_box(bm, (1.68, 0.10, 0.12), (sx, sy, 1.56), bevel=0.015, mi=1)
                bm_box(bm, (1.68, 0.08, 0.22), (sx, sy, 1.24), bevel=0.01, mi=1)

        # 2. Sanctuary core walls + 8 crimson perimeter pillars + DENSE Song carved `菱花隔扇` lattice doors & windows!
        bm_box(bm, (5.40, 3.70, 3.24), (0.0, 0.0, 2.70), bevel=0.03, mi=2)
        for sx in (-2.92, -1.22, 1.22, 2.92):
            for sy in (-2.05, 2.05):
                bm_cyl(bm, 0.17, 0.155, 3.24, (sx, sy, 2.70), segs=12, mi=2)
                bm_cyl(bm, 0.24, 0.20, 0.16, (sx, sy, 1.14), segs=12, mi=1)

        for side_y in (1.0, -1.0):
            # Lower solid carved lacquer wainscoting (`裙板`, z = 1.08..1.88) so windows never look like floor-to-ceiling whiteboxes!
            bm_box(bm, (4.90, 0.24, 0.80), (0.0, side_y * 1.86, 1.48), bevel=0.018, mi=2)
            # Central 4-panel carved lattice doorway + 2 flanking upper lattice windows (warm toned emit=0.48!)
            for wx, ww, wz, wh in ((0.0, 1.92, 2.68, 1.42), (-1.92, 0.96, 2.72, 1.22), (1.92, 0.96, 2.72, 1.22)):
                bm_box(bm, (ww, 0.18, wh), (wx, side_y * 1.85, wz), bevel=0.01, mi=4)
                # Dense vertical & horizontal carved crimson-and-gold lattice mullions!
                n_v = 5 if ww > 1.5 else 3
                for vi in range(n_v + 1):
                    mx = wx - ww * 0.5 + (vi / float(n_v)) * ww
                    bm_box(bm, (0.065, 0.24, wh + 0.04), (mx, side_y * 1.87, wz), mi=2)
                n_h = 4
                for hi in range(n_h + 1):
                    mz = wz - wh * 0.5 + (hi / float(n_h)) * wh
                    bm_box(bm, (ww + 0.04, 0.24, 0.06), (wx, side_y * 1.87, mz), mi=2)
                # Gilded inner diamond frame accents
                bm_box(bm, (ww + 0.08, 0.25, 0.07), (wx, side_y * 1.88, wz + wh * 0.52), mi=3)
                bm_box(bm, (ww + 0.08, 0.25, 0.07), (wx, side_y * 1.88, wz - wh * 0.52), mi=3)
            # Gilded Calligraphic Sanctuary Plaque (`金顶华藏`)
            bm_box(bm, (1.68, 0.22, 0.56), (0.0, side_y * 1.94, 3.82), bevel=0.015, mi=3)
            bm_box(bm, (1.54, 0.24, 0.44), (0.0, side_y * 1.95, 3.82), mi=5)

        # 3. Double-tier Sweeping Gilded-Bronze Northern Song Roofs (`重檐歇山金顶`) + Lotus Finial & `螭吻` Ridge Dragons
        bm_curved_eave_roof(bm, 6.40, 4.60, 4.30, 1.35, overhang=0.68, curve_up=0.34, mi=0)
        bm_box(bm, (4.20, 2.85, 1.48), (0.0, 0.0, 6.08), bevel=0.025, mi=2)
        bm_curved_eave_roof(bm, 4.85, 3.40, 6.76, 1.78, overhang=0.62, curve_up=0.38, mi=0)
        bm_box(bm, (2.65, 0.22, 0.26), (0.0, 0.0, 8.62), bevel=0.02, mi=3)
        for sx in (-1.36, 1.36):
            bm_sphere(bm, 0.22, (0.9, 0.75, 1.55), (sx, 0.0, 8.76), segs=10, rings=8, mi=3)
        bm_cyl(bm, 0.26, 0.06, 0.85, (0.0, 0.0, 9.06), segs=12, mi=3)

        obj = bm_to_obj("EmeiGoldenSummitHall", bm, mats)
        finalize_and_export([obj], uv_scale=0.55, plaque_uv=(5, 0.77, 3.60, 0.44))

    # -----------------------------------------------------------------------
    # 10. UNESCO Songshan Shaolin Pagoda Forest (`少林塔林` — weathered mossy brick stupas!)
    # -----------------------------------------------------------------------
    elif asset_key == "shaolin_pagoda_forest":
        m_brick = make_mat("ShaolinStupaBrick", "stupa_brick", rough=0.84, norm_strength=1.20)
        m_gran = make_mat("ShaolinBaseGranite", "carved_granite", rough=0.82, norm_strength=1.15)
        m_bronze = make_mat("StupaSpireBronze", "patinated_gilt", rough=0.40, metallic=0.82)
        mats = [m_brick, m_gran, m_bronze]

        bm = bmesh.new()

        def build_stupa(cx: float, cy: float, base_r: float, tiers: int, tier_h: float, sides: int) -> None:
            # Stepped octagonal/hexagonal granite Xumizuo base
            bm_cyl(bm, base_r * 1.24, base_r * 1.18, 0.42, (cx, cy, 0.21), segs=sides, mi=1)
            bm_cyl(bm, base_r * 1.02, base_r * 1.02, 0.56, (cx, cy, 0.70), segs=sides, mi=1)
            bm_cyl(bm, base_r * 1.18, base_r * 1.12, 0.24, (cx, cy, 1.10), segs=sides, mi=1)
            # Ground-tier stupa body with recessed arched Buddhist relic niche tablet facing +Y & -Y
            z_cur = 1.22
            bm_cyl(bm, base_r * 0.92, base_r * 0.88, tier_h * 1.55, (cx, cy, z_cur + tier_h * 0.775), segs=sides, mi=0)
            for sy_s in (-1.0, 1.0):
                bm_box(bm, (base_r * 0.44, 0.14, tier_h * 0.85), (cx, cy + sy_s * (base_r * 0.85), z_cur + tier_h * 0.72), bevel=0.02, mi=1)
            z_cur += tier_h * 1.55
            # Corbeled multi-tier brick eave cornices (`密檐叠涩`)
            for ti in range(tiers):
                frac = ti / max(float(tiers), 1.0)
                r_body = base_r * (0.86 - frac * 0.36)
                r_eave = r_body * 1.36
                bm_cyl(bm, r_eave, r_body * 0.96, 0.26, (cx, cy, z_cur + 0.13), segs=sides, mi=0)
                bm_cyl(bm, r_body, r_body * 0.95, tier_h * 0.62, (cx, cy, z_cur + 0.26 + tier_h * 0.31), segs=sides, mi=0)
                z_cur += 0.26 + tier_h * 0.62
            # Carved stone lotus cap & patinated-bronze `相轮` spire finial
            bm_cyl(bm, base_r * 0.42, base_r * 0.16, 0.38, (cx, cy, z_cur + 0.19), segs=sides, mi=1)
            bm_cyl(bm, 0.10, 0.025, 1.15, (cx, cy, z_cur + 0.92), segs=10, mi=2)
            bm_sphere(bm, 0.13, (1.0, 1.0, 1.0), (cx, cy, z_cur + 0.62), segs=10, rings=8, mi=2)

        build_stupa(0.0, 0.0, 1.38, tiers=7, tier_h=0.92, sides=8)
        build_stupa(-2.85, -1.15, 1.08, tiers=5, tier_h=0.82, sides=6)
        build_stupa(2.65, 0.85, 0.96, tiers=5, tier_h=0.76, sides=6)

        obj = bm_to_obj("ShaolinPagodaForest", bm, mats)
        finalize_and_export([obj], uv_scale=0.65)

    # -----------------------------------------------------------------------
    # 11. Song Night Market Culinary Stall (`州桥夜市小食摊` — pitched indigo awning & steamers!)
    # -----------------------------------------------------------------------
    elif asset_key == "song_night_market_stall":
        m_wood = make_mat("StallTimber", "ship_camphor", rough=0.78, norm_strength=1.10)
        m_awn = make_mat("IndigoLinenAwning", "indigo_awning", rough=0.86, norm_strength=1.05, double_sided=True)
        m_lacq = make_mat("StallLacquer", "aged_lacquer", rough=0.54, norm_strength=0.95)
        m_stone = make_mat("ClayStoveStone", "carved_granite", rough=0.84, norm_strength=1.10)
        m_gilt = make_mat("BambooSteamer", "batten_sail", rough=0.78, norm_strength=1.0)
        m_lant = make_mat("StallLantern", "warm_lattice_paper", rough=0.45, emit_strength=1.2, emit_rgb=(1.0, 0.74, 0.34))
        mats = [m_wood, m_awn, m_lacq, m_stone, m_gilt, m_lant]

        bm = bmesh.new()
        # 4 mortised timber corner posts + front planked service counter & lower storage shelf
        for sx in (-1.28, 1.28):
            bm_box(bm, (0.11, 0.11, 2.38), (sx, 0.62, 1.19), bevel=0.012, mi=0)
            bm_box(bm, (0.11, 0.11, 2.02), (sx, -0.62, 1.01), bevel=0.012, mi=0)
        bm_box(bm, (2.68, 0.68, 0.08), (0.0, 0.30, 0.88), bevel=0.015, mi=0)
        bm_box(bm, (2.56, 0.60, 0.80), (0.0, 0.30, 0.42), bevel=0.015, mi=2)
        # Exposed bamboo roof rafters + softly pitched weathered indigo linen cloth awning with scalloped valance!
        for rx in (-1.32, -0.66, 0.0, 0.66, 1.32):
            bm_cyl(bm, 0.036, 0.036, 1.85, (rx, 0.0, 2.22), rot=(1.32, 0.0, 0.0), segs=8, mi=0)
        # Pitched canvas awning + front & side hanging valances
        bm_box(bm, (2.92, 1.88, 0.055), (0.0, 0.02, 2.28), rot=(-0.25, 0.0, 0.0), bevel=0.012, mi=1)
        bm_box(bm, (2.92, 0.045, 0.28), (0.0, 0.92, 2.36), bevel=0.008, mi=1)
        bm_box(bm, (2.92, 0.045, 0.24), (0.0, -0.88, 1.94), bevel=0.008, mi=1)
        # Clay charcoal brazier stove, iron wok, 3-tier stacked bamboo dim-sum steamers (`蒸笼`) & wine jars
        bm_cyl(bm, 0.28, 0.30, 0.56, (-0.72, 0.24, 1.16), segs=12, mi=3)
        bm_sphere(bm, 0.29, (1.0, 1.0, 0.45), (-0.72, 0.24, 1.44), segs=12, rings=8, mi=3)
        for st_i in range(3):
            bm_cyl(bm, 0.22, 0.22, 0.13, (0.08, 0.28, 0.99 + st_i * 0.135), segs=14, mi=4)
        bm_cyl(bm, 0.23, 0.16, 0.08, (0.08, 0.28, 1.42), segs=14, mi=4)
        for jx in (0.72, 1.02):
            bm_sphere(bm, 0.15, (0.95, 0.95, 1.25), (jx, 0.26, 1.08), segs=10, rings=8, mi=3)
        # Twin hanging oil-paper lanterns at front corners
        for sx in (-1.18, 1.18):
            bm_cyl(bm, 0.14, 0.14, 0.26, (sx, 0.78, 2.02), segs=8, mi=5)
            bm_cyl(bm, 0.15, 0.12, 0.05, (sx, 0.78, 2.16), segs=8, mi=2)

        obj = bm_to_obj("SongNightMarketStall", bm, mats)
        finalize_and_export([obj], uv_scale=0.85)

    # -----------------------------------------------------------------------
    # 12. Carved Rosewood Song Garment Rack (`流霞披帛锦衣架` — tasteful, zero neon ring!)
    # -----------------------------------------------------------------------
    elif asset_key == "song_guofeng_pibo_crest":
        m_rose = make_mat("CarvedRosewood", "aged_lacquer", rough=0.42, tint=(0.65, 0.52, 0.48), norm_strength=0.95)
        m_silk = make_mat("SongCeladonBrocade", "song_brocade_silk", rough=0.58, norm_strength=1.0, double_sided=True)
        m_crim = make_mat("CrimsonSilkSash", "crimson_canopy", rough=0.56, norm_strength=0.95, double_sided=True)
        m_gilt = make_mat("RackBrassMount", "patinated_gilt", rough=0.34, metallic=0.84)
        mats = [m_rose, m_silk, m_crim, m_gilt]

        bm = bmesh.new()
        # Traditional Song `翘头衣架` carved rosewood stand with upturned dragon-scroll crossbeam ends
        for sx in (-0.54, 0.54):
            bm_box(bm, (0.14, 0.58, 0.10), (sx, 0.0, 0.05), bevel=0.018, mi=0)
            bm_box(bm, (0.075, 0.075, 1.92), (sx, 0.0, 1.02), bevel=0.012, mi=0)
            # Carved wooden shoe braces
            bm_box(bm, (0.06, 0.34, 0.22), (sx, 0.0, 0.20), bevel=0.012, mi=0)
        # Main top crossbar with upturned carved dragon-cloud finials (`翘头`) & middle decorative carved fretwork rail
        bm_box(bm, (1.56, 0.08, 0.085), (0.0, 0.0, 1.94), bevel=0.015, mi=0)
        for sx in (-0.82, 0.82):
            bm_sphere(bm, 0.065, (1.2, 0.8, 1.35), (sx, 0.0, 2.00), segs=10, rings=8, mi=3)
        bm_box(bm, (1.08, 0.06, 0.14), (0.0, 0.0, 1.66), bevel=0.01, mi=3)
        bm_box(bm, (1.08, 0.06, 0.065), (0.0, 0.0, 0.38), bevel=0.01, mi=0)
        # Softly pleated hanging Song celadon brocade robe (`宋锦长袍`) & draped crimson silk sash (`披帛`)
        nu, nv = 12, 10
        for side_y, mi_c, x_span, z_top, z_bot in (
            (0.055, 1, 0.44, 1.97, 0.54),
            (-0.055, 1, 0.44, 1.97, 0.60),
            (0.092, 2, 0.16, 1.98, 0.70),
        ):
            grid = []
            for iv in range(nv + 1):
                fv = iv / float(nv)
                row = []
                for iu in range(nu + 1):
                    fu = (iu / float(nu)) * 2.0 - 1.0
                    px = fu * x_span * (1.0 + 0.16 * fv)
                    pleat = math.sin(fu * math.pi * 4.0) * 0.028 * fv
                    py = side_y + pleat + math.copysign(0.025 * fv, side_y)
                    pz = z_top + (z_bot - z_top) * fv
                    row.append(bm.verts.new((px, py, pz)))
                grid.append(row)
            for iv in range(nv):
                for iu in range(nu):
                    f = bm.faces.new((grid[iv][iu], grid[iv][iu + 1], grid[iv + 1][iu + 1], grid[iv + 1][iu]))
                    f.material_index = mi_c
                    f.smooth = True

        obj = bm_to_obj("SongBrocadeRack", bm, mats)
        finalize_and_export([obj], uv_scale=1.15)
    else:
        raise SystemExit(f"Unknown M65 asset_key: {asset_key}")


def run_orchestrator() -> int:
    if not BLENDER_EXE.is_file():
        print(f"[m65] ERROR: Blender 5.3.0 not found at {BLENDER_EXE}", file=sys.stderr)
        return 1

    t0 = time.perf_counter()
    wall_epoch = time.time()
    generate_weathered_pbr_kit()

    def invoke_worker(spec: tuple[str, Path]) -> tuple[str, Path, float]:
        key, out_glb = spec
        wt = time.perf_counter()
        cmd = [
            str(BLENDER_EXE),
            "--background",
            "--factory-startup",
            "--python-exit-code",
            "1",
            "--python",
            str(Path(__file__).resolve()),
            "--",
            "--worker",
            key,
            str(out_glb),
        ]
        res = subprocess.run(cmd, capture_output=True, text=True, check=False)
        if res.returncode != 0:
            raise RuntimeError(f"M65 worker `{key}` failed (rc={res.returncode}):\n{res.stdout[-1200:]}\n{res.stderr[-1200:]}")
        if not out_glb.is_file() or out_glb.stat().st_mtime < wall_epoch - 1.0:
            raise RuntimeError(f"M65 worker `{key}` did not write fresh output at {out_glb}")
        return key, out_glb, round(time.perf_counter() - wt, 2)

    results = []
    # Run 6 concurrent Blender workers cleanly on 16C/32T host
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
        for key, out_glb, sec in pool.map(invoke_worker, ASSET_SPECS):
            info = audit_glb(out_glb)
            info["key"] = key
            info["bake_s"] = sec
            results.append(info)
            print(
                f"[m65] PASS {info['file']:<46} | {info['size_kib']:>6.1f} KiB | "
                f"{info['triangles']:>5} tris | {info['packed_images']:>2} tex | y={info['bounds_y']} | {sec:.2f}s"
            )

    wall_s = round(time.perf_counter() - t0, 2)
    sum_s = round(sum(r["bake_s"] for r in results), 2)
    manifest = {
        "milestone": "M65",
        "pipeline": "Parallel Blender 5.3.0 Hero Prop, Sculpture, Ship, Canopy & Monument Re-Bakery (512px FFT Albedo + Scharr Normals)",
        "asset_count": len(results),
        "wall_seconds": wall_s,
        "cumulative_worker_seconds": sum_s,
        "parallel_speedup": round(sum_s / max(wall_s, 0.01), 2),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"[m65] ALL {len(results)} hero GLBs rebuilt & audited in {wall_s:.2f}s wall ({manifest['parallel_speedup']:.2f}x) -> {MANIFEST_PATH}")
    return 0


if __name__ == "__main__":
    if "--worker" in sys.argv:
        idx = sys.argv.index("--worker")
        run_worker(sys.argv[idx + 1], Path(sys.argv[idx + 2]))
    else:
        raise SystemExit(run_orchestrator())
