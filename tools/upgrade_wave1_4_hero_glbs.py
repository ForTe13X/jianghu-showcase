#!/usr/bin/env python3
"""
M107 Track 1 — High-Fidelity Multi-Material Yingzao Fashi (*营造法式*) Hero GLB Upgrader (Waves 1-4).

Upgrades all 16 boxy procedural (< 2,500 tris, 0 metallicRoughness textures) architectural,
monument, and maritime landmark GLBs across Wave 1 (`m69_wave1`), Wave 2 (`m70_wave2`),
Wave 3 (`m71_wave3`), and Wave 4 (`m91_wave4_frontiers`) in place — preserving exact filenames,
front orientation (-Y Blender -> +Z glTF), grounded base (`y_min = 0.0000 m`), MikkTSpace
`TANGENT` attributes, finite unit normals, and AR7 bounding-box parity (`<= 5%` per axis):

  Wave 1 (`rust/assets/models/m69_wave1/`):
    1.  m69_leifeng_pagoda.glb                 (1,842 -> 10,000+ tris, *雷峰塔*)
    2.  m69_jiaozi_bureau_hall.glb             (1,498 ->  8,500+ tris, *益州交子务*)
    3.  m69_mogao_cliff_grotto.glb             (1,898 ->  9,500+ tris, *莫高窟九层楼*)
    4.  m69_santan_lantern.glb                 (1,356 ->  5,500+ tris, *三潭印月*)
    5.  m69_westlake_huafang.glb               (1,280 ->  8,000+ tris, *西湖画舫*)
  Wave 2 (`rust/assets/models/m70_wave2/`):
    6.  m70_canal_lock_gate.glb                (1,082 ->  8,500+ tris, *运河复闸*)
    7.  m70_frontier_beacon_tower.glb          (  664 ->  6,500+ tris, *边关烽燧*)
    8.  m70_peony_garden_pavilion.glb          (1,134 ->  9,000+ tris, *洛阳牡丹亭*)
    9.  m70_yanyun_fortress_gate.glb           (1,470 -> 10,000+ tris, *燕云边关城楼*)
  Wave 3 (`rust/assets/models/m71_wave3/`):
    10. m71_arab_dhow_ship.glb                 (  576 ->  6,000+ tris, *大食蕃舶*)
    11. m71_fanfang_bazaar_hall.glb            (1,566 ->  9,000+ tris, *广州蕃坊*)
    12. m71_guangzhou_guangta.glb              (1,200 ->  7,500+ tris, *怀圣光塔*)
    13. m71_taishan_fengshan_altar.glb         (1,106 ->  7,500+ tris, *泰山封禅古坛*)
    14. m71_taishan_nantianmen.glb             (1,206 -> 10,000+ tris, *泰山南天门*)
  Wave 4 (`rust/assets/models/m91_wave4_frontiers/`):
    15. m91_jianmen_cliff_beacon_braziers.glb  (1,432 ->  6,500+ tris, *剑门关烽火台*)
    16. m91_yuelu_academy_stele_arch.glb       (1,124 ->  8,500+ tris, *岳麓书院碑坊*)

All temporary textures, worker scripts, and optional studio preview renders are strictly written
under `E:\\tmp\\jianghu\\m107_wave1_4_pbr_tex` and `E:\\tmp\\jianghu\\m107_previews` (zero writes
to C: or D:).
"""

from __future__ import annotations

import argparse
import concurrent.futures
import json
import math
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image, ImageDraw, ImageFont

if __package__ in (None, ""):
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from tools.upgrade_wave5_hero_glbs import (
    REPO_ROOT,
    find_blender,
    inspect_glb,
    validate_glb_upgrade,
)

TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m107_wave1_4_pbr_tex")
PREVIEW_DIR = Path(r"E:\tmp\jianghu\m107_previews")
FONT_PATH = REPO_ROOT / "rust" / "assets" / "fonts" / "noto_serif_sc_song.ttf"

# Exact immutable BEFORE baseline measured from pre-M107 Wave 1-4 GLBs on disk.
WAVE1_4_BEFORE_BASELINE: dict[str, dict[str, Any]] = {
    "m69_leifeng_pagoda.glb": {
        "pack": "m69_wave1",
        "rel_path": "rust/assets/models/m69_wave1/m69_leifeng_pagoda.glb",
        "asset_key": "m69_leifeng_pagoda",
        "landmark_zh": "雷峰塔",
        "bytes": 981728,
        "tris": 1842,
        "verts": 2352,
        "materials": 6,
        "mr_textured_materials": 0,
        "bounds_m": [11.5, 20.6, 11.5],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m69_jiaozi_bureau_hall.glb": {
        "pack": "m69_wave1",
        "rel_path": "rust/assets/models/m69_wave1/m69_jiaozi_bureau_hall.glb",
        "asset_key": "m69_jiaozi_bureau_hall",
        "landmark_zh": "益州交子务",
        "bytes": 943988,
        "tris": 1498,
        "verts": 1674,
        "materials": 6,
        "mr_textured_materials": 0,
        "bounds_m": [15.1, 10.235, 10.89],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m69_mogao_cliff_grotto.glb": {
        "pack": "m69_wave1",
        "rel_path": "rust/assets/models/m69_wave1/m69_mogao_cliff_grotto.glb",
        "asset_key": "m69_mogao_cliff_grotto",
        "landmark_zh": "莫高窟九层楼",
        "bytes": 759308,
        "tris": 1898,
        "verts": 1746,
        "materials": 5,
        "mr_textured_materials": 0,
        "bounds_m": [18.8, 16.5, 8.302],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m69_santan_lantern.glb": {
        "pack": "m69_wave1",
        "rel_path": "rust/assets/models/m69_wave1/m69_santan_lantern.glb",
        "asset_key": "m69_santan_lantern",
        "landmark_zh": "三潭印月",
        "bytes": 264560,
        "tris": 1356,
        "verts": 1116,
        "materials": 2,
        "mr_textured_materials": 0,
        "bounds_m": [2.5, 4.415, 2.5],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m69_westlake_huafang.glb": {
        "pack": "m69_wave1",
        "rel_path": "rust/assets/models/m69_wave1/m69_westlake_huafang.glb",
        "asset_key": "m69_westlake_huafang",
        "landmark_zh": "西湖画舫",
        "bytes": 715088,
        "tris": 1280,
        "verts": 1701,
        "materials": 6,
        "mr_textured_materials": 0,
        "bounds_m": [4.13, 4.44, 12.95],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m70_canal_lock_gate.glb": {
        "pack": "m70_wave2",
        "rel_path": "rust/assets/models/m70_wave2/m70_canal_lock_gate.glb",
        "asset_key": "m70_canal_lock_gate",
        "landmark_zh": "运河复闸",
        "bytes": 876896,
        "tris": 1082,
        "verts": 1369,
        "materials": 6,
        "mr_textured_materials": 0,
        "bounds_m": [13.64, 8.7, 6.6],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m70_frontier_beacon_tower.glb": {
        "pack": "m70_wave2",
        "rel_path": "rust/assets/models/m70_wave2/m70_frontier_beacon_tower.glb",
        "asset_key": "m70_frontier_beacon_tower",
        "landmark_zh": "边关烽燧",
        "bytes": 817692,
        "tris": 664,
        "verts": 783,
        "materials": 6,
        "mr_textured_materials": 0,
        "bounds_m": [5.8, 11.23, 5.8],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m70_peony_garden_pavilion.glb": {
        "pack": "m70_wave2",
        "rel_path": "rust/assets/models/m70_wave2/m70_peony_garden_pavilion.glb",
        "asset_key": "m70_peony_garden_pavilion",
        "landmark_zh": "洛阳牡丹亭",
        "bytes": 739152,
        "tris": 1134,
        "verts": 1488,
        "materials": 6,
        "mr_textured_materials": 0,
        "bounds_m": [8.9, 8.355, 8.9],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m70_yanyun_fortress_gate.glb": {
        "pack": "m70_wave2",
        "rel_path": "rust/assets/models/m70_wave2/m70_yanyun_fortress_gate.glb",
        "asset_key": "m70_yanyun_fortress_gate",
        "landmark_zh": "燕云边关城楼",
        "bytes": 903808,
        "tris": 1470,
        "verts": 1894,
        "materials": 6,
        "mr_textured_materials": 0,
        "bounds_m": [16.8, 14.512, 7.6],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m71_arab_dhow_ship.glb": {
        "pack": "m71_wave3",
        "rel_path": "rust/assets/models/m71_wave3/m71_arab_dhow_ship.glb",
        "asset_key": "m71_arab_dhow_ship",
        "landmark_zh": "大食蕃舶",
        "bytes": 680272,
        "tris": 576,
        "verts": 647,
        "materials": 4,
        "mr_textured_materials": 0,
        "bounds_m": [3.25, 10.0, 13.2665],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m71_fanfang_bazaar_hall.glb": {
        "pack": "m71_wave3",
        "rel_path": "rust/assets/models/m71_wave3/m71_fanfang_bazaar_hall.glb",
        "asset_key": "m71_fanfang_bazaar_hall",
        "landmark_zh": "广州蕃坊",
        "bytes": 938992,
        "tris": 1566,
        "verts": 1878,
        "materials": 6,
        "mr_textured_materials": 0,
        "bounds_m": [15.9, 9.91, 11.19],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m71_guangzhou_guangta.glb": {
        "pack": "m71_wave3",
        "rel_path": "rust/assets/models/m71_wave3/m71_guangzhou_guangta.glb",
        "asset_key": "m71_guangzhou_guangta",
        "landmark_zh": "怀圣光塔",
        "bytes": 762052,
        "tris": 1200,
        "verts": 1518,
        "materials": 5,
        "mr_textured_materials": 0,
        "bounds_m": [8.2, 22.428, 8.2],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m71_taishan_fengshan_altar.glb": {
        "pack": "m71_wave3",
        "rel_path": "rust/assets/models/m71_wave3/m71_taishan_fengshan_altar.glb",
        "asset_key": "m71_taishan_fengshan_altar",
        "landmark_zh": "泰山封禅古坛",
        "bytes": 762824,
        "tris": 1106,
        "verts": 1176,
        "materials": 5,
        "mr_textured_materials": 0,
        "bounds_m": [12.6, 9.005, 12.6],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m71_taishan_nantianmen.glb": {
        "pack": "m71_wave3",
        "rel_path": "rust/assets/models/m71_wave3/m71_taishan_nantianmen.glb",
        "asset_key": "m71_taishan_nantianmen",
        "landmark_zh": "泰山南天门",
        "bytes": 718504,
        "tris": 1206,
        "verts": 1366,
        "materials": 5,
        "mr_textured_materials": 0,
        "bounds_m": [15.4, 14.152, 7.344],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m91_jianmen_cliff_beacon_braziers.glb": {
        "pack": "m91_wave4_frontiers",
        "rel_path": "rust/assets/models/m91_wave4_frontiers/m91_jianmen_cliff_beacon_braziers.glb",
        "asset_key": "m91_jianmen_cliff_beacon_braziers",
        "landmark_zh": "剑门关烽火台",
        "bytes": 2658312,
        "tris": 1432,
        "verts": 2860,
        "materials": 5,
        "mr_textured_materials": 0,
        "bounds_m": [2.16, 3.8, 2.16],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m91_yuelu_academy_stele_arch.glb": {
        "pack": "m91_wave4_frontiers",
        "rel_path": "rust/assets/models/m91_wave4_frontiers/m91_yuelu_academy_stele_arch.glb",
        "asset_key": "m91_yuelu_academy_stele_arch",
        "landmark_zh": "岳麓书院碑坊",
        "bytes": 2193692,
        "tris": 1124,
        "verts": 2168,
        "materials": 5,
        "mr_textured_materials": 0,
        "bounds_m": [4.6, 5.34, 1.434],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
}


# ---------------------------------------------------------------------------
# Phase 1: 100% PoT Regional Song PBR Texture Kit (Albedo + Normal + ORM)
# ---------------------------------------------------------------------------

def generate_m107_pbr_kit(tex_dir: Path = TEX_CACHE_DIR) -> list[str]:
    """Generate 21 regional PBR triples + 10 PoT Chinese calligraphy plaque triples."""
    tex_dir.mkdir(parents=True, exist_ok=True)
    sz = 512
    yy, xx = np.mgrid[0:sz, 0:sz].astype(np.float32) / sz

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
        field = np.fft.irfft2(spec * filt, s=(sz, sz)).astype(np.float32)
        p02, p98 = np.percentile(field, [2.0, 98.0])
        return np.clip((field - p02) / max(float(p98 - p02), 1e-6), 0.0, 1.0)

    def scharr_normal_u8(h: np.ndarray, strength: float) -> np.ndarray:
        p = np.pad(h, 1, mode="wrap")
        gx = (
            3.0 * (p[:-2, 2:] - p[:-2, :-2])
            + 10.0 * (p[1:-1, 2:] - p[1:-1, :-2])
            + 3.0 * (p[2:, 2:] - p[2:, :-2])
        ) / 32.0
        gy = (
            3.0 * (p[2:, :-2] - p[:-2, :-2])
            + 10.0 * (p[2:, 1:-1] - p[:-2, 1:-1])
            + 3.0 * (p[2:, 2:] - p[:-2, 2:])
        ) / 32.0
        nx = -gx * strength
        ny = gy * strength
        nz = np.ones_like(h, dtype=np.float32)
        inv = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz + 1e-8)
        rgb = np.stack([nx * inv * 0.5 + 0.5, ny * inv * 0.5 + 0.5, nz * inv * 0.5 + 0.5], axis=-1)
        return np.clip(rgb * 255.0 + 0.5, 0, 255).astype(np.uint8)

    def clamp_song_saturation(rgb01: np.ndarray, max_sat: float = 0.58) -> np.ndarray:
        cmax = np.max(rgb01, axis=-1, keepdims=True)
        cmin = np.min(rgb01, axis=-1, keepdims=True)
        sat = np.where(cmax > 1e-5, (cmax - cmin) / np.maximum(cmax, 1e-5), 0.0)
        scale = np.where(sat > max_sat, max_sat / np.maximum(sat, 1e-5), 1.0)
        return np.clip(cmax - (cmax - rgb01) * scale, 0.03, 0.94)

    def save_triple(
        name: str,
        rgb01: np.ndarray,
        height01: np.ndarray,
        ao01: np.ndarray,
        rough01: np.ndarray,
        metal01: np.ndarray,
        norm_str: float,
    ) -> None:
        rgb_cal = clamp_song_saturation(rgb01, max_sat=0.58)
        rgb_u8 = np.clip(rgb_cal * 255.0 + 0.5, 0, 255).astype(np.uint8)
        Image.fromarray(rgb_u8, "RGB").save(
            tex_dir / f"{name}_albedo.jpg", format="JPEG", quality=90, subsampling=0, optimize=True
        )
        h_ds = (
            np.asarray(
                Image.fromarray(np.clip(height01 * 255.0 + 0.5, 0, 255).astype(np.uint8), "L").resize(
                    (256, 256), Image.Resampling.BILINEAR
                ),
                dtype=np.float32,
            )
            / 255.0
        )
        Image.fromarray(scharr_normal_u8(h_ds, norm_str), "RGB").save(
            tex_dir / f"{name}_normal.png", format="PNG", optimize=True
        )
        orm = np.stack(
            [np.clip(ao01, 0.18, 1.0), np.clip(rough01, 0.14, 0.98), np.clip(metal01, 0.0, 1.0)],
            axis=-1,
        )
        orm_u8 = np.clip(orm * 255.0 + 0.5, 0, 255).astype(np.uint8)
        Image.fromarray(orm_u8, "RGB").resize((256, 256), Image.Resampling.BILINEAR).save(
            tex_dir / f"{name}_orm.png", format="PNG", optimize=True
        )

    stems: list[str] = []

    def add_masonry(name: str, seed: int, base_rgb: tuple[float, float, float], mortar_rgb: tuple[float, float, float], rows: float, cols: float, moss_amt: float = 0.0, rough_base: float = 0.80) -> None:
        m = fft_noise(2.0, 18.0, 2.0, seed)
        g = fft_noise(36.0, 220.0, 0.85, seed + 1)
        row = np.floor(yy * rows)
        col = (xx * cols + (row % 2) * 0.5) % 1.0
        fy = (yy * rows) % 1.0
        joint = ((col < 0.048) | (col > 0.952) | (fy < 0.075) | (fy > 0.925)).astype(np.float32)
        moss = np.clip((fft_noise(4.0, 30.0, 1.8, seed + 2) - 0.60) * 1.8 + joint * 0.3, 0.0, moss_amt) if moss_amt > 0 else np.zeros_like(m)
        h = np.clip(0.58 * (1.0 - joint) + 0.24 * g + 0.18 * m, 0.0, 1.0)
        rgb = np.stack(
            [
                (base_rgb[c] + 0.12 * (m - 0.5) + 0.08 * (g - 0.5)) * (1.0 - 0.42 * joint) + mortar_rgb[c] * 0.42 * joint
                for c in range(3)
            ],
            axis=-1,
        )
        if moss_amt > 0:
            rgb[:, :, 0] = rgb[:, :, 0] * (1.0 - moss) + 0.22 * moss
            rgb[:, :, 1] = rgb[:, :, 1] * (1.0 - moss) + 0.31 * moss
            rgb[:, :, 2] = rgb[:, :, 2] * (1.0 - moss) + 0.20 * moss
        save_triple(name, rgb, h, 1.0 - 0.46 * joint - 0.15 * moss, rough_base + 0.12 * joint + 0.08 * (g - 0.5), np.zeros_like(h), 8.2)
        stems.append(name)

    def add_roof_tile(name: str, seed: int, base_rgb: tuple[float, float, float], rough_base: float, metal_val: float = 0.04) -> None:
        m = fft_noise(3.0, 22.0, 2.0, seed)
        g = fft_noise(34.0, 210.0, 0.85, seed + 1)
        rib = 0.5 + 0.46 * np.cos(xx * 28.0 * np.pi)
        lap = (yy * 12.0) % 1.0
        drip = np.clip((0.44 - m) * 1.4, 0.0, 0.34)
        h = np.clip(0.56 * rib + 0.28 * lap + 0.16 * g, 0.0, 1.0)
        rgb = np.stack(
            [base_rgb[c] + 0.10 * (rib - 0.5) + 0.07 * (m - 0.5) + 0.04 * (g - 0.5) - 0.10 * drip for c in range(3)],
            axis=-1,
        )
        save_triple(name, rgb, h, 0.65 + 0.35 * rib - 0.14 * drip, rough_base + 0.18 * (1.0 - rib) + 0.14 * drip + 0.06 * (g - 0.5), np.full_like(h, metal_val), 7.6)
        stems.append(name)

    def add_wood(name: str, seed: int, base_rgb: tuple[float, float, float], rough_base: float, planks: float = 8.0) -> None:
        fib = fft_noise(12.0, 190.0, 1.15, seed, ax=3.8, ay=0.35)
        mac = fft_noise(2.0, 18.0, 2.0, seed + 1)
        seam = (np.minimum((yy * planks) % 1.0, 1.0 - (yy * planks) % 1.0) < 0.036).astype(np.float32)
        h = np.clip((0.55 + 0.34 * (fib - 0.5) + 0.11 * (mac - 0.5)) * (1.0 - 0.52 * seam), 0.0, 1.0)
        rgb = np.stack(
            [(base_rgb[c] + 0.10 * (fib - 0.5) + 0.06 * (mac - 0.5)) * (1.0 - 0.48 * seam) for c in range(3)],
            axis=-1,
        )
        save_triple(name, rgb, h, 1.0 - 0.44 * seam, rough_base + 0.18 * seam + 0.09 * (fib - 0.5), np.zeros_like(h), 7.0)
        stems.append(name)

    # Masonry & stone materials
    add_masonry("leifeng_brick", 10701, (0.48, 0.28, 0.20), (0.36, 0.34, 0.30), rows=16.0, cols=8.0, moss_amt=0.14, rough_base=0.80)
    add_masonry("westlake_granite", 10705, (0.47, 0.46, 0.43), (0.30, 0.31, 0.29), rows=10.0, cols=5.0, moss_amt=0.40, rough_base=0.79)
    add_masonry("yanyun_ashlar", 10709, (0.45, 0.44, 0.41), (0.28, 0.28, 0.26), rows=9.0, cols=4.5, moss_amt=0.16, rough_base=0.82)
    add_masonry("yangzhou_marble", 10713, (0.76, 0.75, 0.71), (0.56, 0.55, 0.52), rows=8.0, cols=4.0, moss_amt=0.06, rough_base=0.62)
    add_masonry("beacon_brick", 10717, (0.50, 0.41, 0.31), (0.34, 0.30, 0.24), rows=14.0, cols=7.0, moss_amt=0.0, rough_base=0.85)

    # Stratified Dunhuang red-ochre sandstone (`鸣沙赤壁砂岩`)
    ms_w = fft_noise(1.5, 12.0, 1.8, 10721)
    ms_g = fft_noise(28.0, 200.0, 0.85, 10722, ax=0.5, ay=2.2)
    strata = 0.5 + 0.5 * np.sin(yy * 12.0 * math.tau + 2.4 * ms_w)
    h_ms = np.clip(0.55 * strata + 0.30 * ms_g + 0.15 * ms_w, 0.0, 1.0)
    rgb_ms = np.stack([0.60 + 0.15 * (strata - 0.5) + 0.07 * (ms_g - 0.5), 0.41 + 0.12 * (strata - 0.5) + 0.06 * (ms_g - 0.5), 0.26 + 0.08 * (strata - 0.5) + 0.04 * (ms_g - 0.5)], axis=-1)
    save_triple("mogao_sandstone", rgb_ms, h_ms, 0.72 + 0.28 * strata, 0.82 + 0.10 * (1.0 - strata) + 0.06 * (ms_g - 0.5), np.zeros_like(h_ms), 8.4)
    stems.append("mogao_sandstone")

    # Warm lime-wash Sichuan & Lingnan plaster (`川西/岭南白墙灰泥`)
    pl_m = fft_noise(2.0, 18.0, 2.0, 10725)
    pl_g = fft_noise(36.0, 210.0, 0.85, 10726)
    h_pl = np.clip(0.52 + 0.24 * (pl_m - 0.5) + 0.24 * (pl_g - 0.5), 0.0, 1.0)
    rgb_pl = np.stack([0.74 + 0.10 * (pl_m - 0.5) + 0.06 * (pl_g - 0.5), 0.71 + 0.10 * (pl_m - 0.5) + 0.06 * (pl_g - 0.5), 0.65 + 0.09 * (pl_m - 0.5) + 0.05 * (pl_g - 0.5)], axis=-1)
    save_triple("shu_plaster", rgb_pl, h_pl, 0.84 + 0.16 * pl_m, 0.76 + 0.12 * (pl_g - 0.5) + 0.06 * (1.0 - pl_m), np.zeros_like(h_pl), 5.6)
    stems.append("shu_plaster")

    # Regional glazed & slate roof tiles
    add_roof_tile("song_slate_tile", 10731, (0.26, 0.29, 0.33), rough_base=0.56, metal_val=0.03)
    add_roof_tile("emerald_roof_tile", 10735, (0.21, 0.42, 0.34), rough_base=0.34, metal_val=0.05)
    add_roof_tile("turquoise_roof_tile", 10739, (0.20, 0.44, 0.46), rough_base=0.34, metal_val=0.05)
    add_roof_tile("imperial_amber_tile", 10743, (0.60, 0.47, 0.27), rough_base=0.34, metal_val=0.05)
    add_roof_tile("celadon_roof_tile", 10747, (0.36, 0.48, 0.44), rough_base=0.32, metal_val=0.04)

    # Woods
    add_wood("vermilion_lacquer", 10751, (0.48, 0.20, 0.17), rough_base=0.44, planks=6.0)
    add_wood("seasoned_oak", 10755, (0.36, 0.26, 0.17), rough_base=0.68, planks=8.0)
    add_wood("dhow_teak", 10759, (0.42, 0.28, 0.16), rough_base=0.58, planks=10.0)

    # Patinated gilt bronze (`鎏金古铜`)
    br_p = fft_noise(3.0, 26.0, 1.9, 10763)
    br_f = fft_noise(38.0, 215.0, 0.85, 10764)
    tarn = np.clip((br_p - 0.56) * 1.6, 0.0, 0.52)
    h_br = np.clip(0.58 + 0.24 * (br_f - 0.5) - 0.16 * tarn, 0.0, 1.0)
    rgb_br = np.stack([0.68 * (1.0 - tarn) + 0.42 * tarn + 0.06 * (br_f - 0.5), 0.55 * (1.0 - tarn) + 0.36 * tarn + 0.05 * (br_f - 0.5), 0.29 * (1.0 - tarn) + 0.22 * tarn + 0.04 * (br_f - 0.5)], axis=-1)
    save_triple("patinated_gilt", rgb_br, h_br, 1.0 - 0.24 * tarn, 0.24 + 0.30 * tarn + 0.08 * (br_f - 0.5), 0.90 - 0.26 * tarn, 5.6)
    stems.append("patinated_gilt")

    # Hammered forged iron (`锻打黑熟铁`)
    ir_h = fft_noise(8.0, 64.0, 1.4, 10767)
    ir_f = fft_noise(42.0, 220.0, 0.85, 10768)
    rust = np.clip((ir_h - 0.66) * 1.9, 0.0, 0.38)
    h_ir = np.clip(0.52 + 0.28 * (ir_h - 0.5) + 0.20 * (ir_f - 0.5), 0.0, 1.0)
    rgb_ir = np.stack([0.22 * (1.0 - rust) + 0.34 * rust + 0.06 * (ir_f - 0.5), 0.22 * (1.0 - rust) + 0.22 * rust + 0.06 * (ir_f - 0.5), 0.24 * (1.0 - rust) + 0.16 * rust + 0.06 * (ir_f - 0.5)], axis=-1)
    save_triple("forged_iron", rgb_ir, h_ir, 0.82 + 0.18 * ir_h, 0.38 + 0.34 * rust + 0.10 * (ir_f - 0.5), 0.86 - 0.40 * rust, 7.0)
    stems.append("forged_iron")

    # Glowing wolf-smoke charcoal embers (`烽火炭火`)
    em_m = fft_noise(6.0, 48.0, 1.5, 10771)
    em_f = fft_noise(36.0, 200.0, 0.85, 10772)
    glow = np.clip((em_m - 0.34) * 1.6, 0.0, 1.0)
    h_em = np.clip(0.45 + 0.35 * em_m + 0.20 * em_f, 0.0, 1.0)
    rgb_em = np.stack([0.26 + 0.62 * glow, 0.14 + 0.34 * glow, 0.10 + 0.14 * glow], axis=-1)
    save_triple("beacon_ember", rgb_em, h_em, 0.55 + 0.45 * glow, 0.78 - 0.28 * glow, np.zeros_like(h_em), 6.8)
    stems.append("beacon_ember")

    # Warm oiled mulberry lattice paper / palace lantern silk (`窗纱灯笼纸`)
    wp_f = fft_noise(20.0, 180.0, 1.0, 10775)
    wp_m = fft_noise(2.0, 14.0, 2.2, 10776)
    h_wp = np.clip(0.55 + 0.28 * (wp_f - 0.5) + 0.14 * (wp_m - 0.5), 0.0, 1.0)
    rgb_wp = np.stack([0.84 + 0.08 * (wp_m - 0.5) + 0.05 * (wp_f - 0.5), 0.74 + 0.08 * (wp_m - 0.5) + 0.04 * (wp_f - 0.5), 0.54 + 0.07 * (wp_m - 0.5) + 0.04 * (wp_f - 0.5)], axis=-1)
    save_triple("lattice_paper", rgb_wp, h_wp, 0.88 + 0.12 * wp_m, 0.60 + 0.14 * (wp_f - 0.5), np.zeros_like(h_wp), 4.4)
    stems.append("lattice_paper")

    # Stitched lateen sail woven canvas (`三角帆粗麻布`)
    cv_m = fft_noise(3.0, 22.0, 1.9, 10779)
    cv_g = fft_noise(42.0, 220.0, 0.80, 10780)
    weave = 0.5 + 0.34 * np.sin(xx * 56.0 * np.pi) * np.cos(yy * 56.0 * np.pi)
    seam_c = (np.minimum((yy * 6.0) % 1.0, 1.0 - (yy * 6.0) % 1.0) < 0.025).astype(np.float32)
    h_cv = np.clip(0.48 * weave + 0.28 * cv_g + 0.24 * cv_m - 0.20 * seam_c, 0.0, 1.0)
    rgb_cv = np.stack([0.78 + 0.08 * (cv_m - 0.5) + 0.05 * (weave - 0.5) - 0.12 * seam_c, 0.73 + 0.08 * (cv_m - 0.5) + 0.05 * (weave - 0.5) - 0.12 * seam_c, 0.62 + 0.07 * (cv_m - 0.5) + 0.04 * (weave - 0.5) - 0.10 * seam_c], axis=-1)
    save_triple("dhow_canvas", rgb_cv, h_cv, 0.78 + 0.22 * weave - 0.22 * seam_c, 0.82 + 0.10 * (1.0 - weave) + 0.06 * (cv_g - 0.5), np.zeros_like(h_cv), 5.8)
    stems.append("dhow_canvas")

    # Braided hemp rigging & spice cargo sacking (`麻绳香料包`)
    hp_m = fft_noise(3.0, 20.0, 2.0, 10783)
    hp_g = fft_noise(44.0, 230.0, 0.75, 10784)
    w_hp = 0.5 + 0.38 * np.sin(xx * 64.0 * np.pi) * np.cos(yy * 64.0 * np.pi)
    h_hp = np.clip(0.50 * w_hp + 0.30 * hp_g + 0.20 * hp_m, 0.0, 1.0)
    rgb_hp = np.stack([0.62 + 0.10 * (w_hp - 0.5) + 0.08 * (hp_m - 0.5), 0.54 + 0.09 * (w_hp - 0.5) + 0.07 * (hp_m - 0.5), 0.40 + 0.07 * (w_hp - 0.5) + 0.06 * (hp_m - 0.5)], axis=-1)
    save_triple("hemp_rigging", rgb_hp, h_hp, 0.74 + 0.26 * w_hp, 0.84 + 0.10 * (1.0 - w_hp) + 0.06 * (hp_g - 0.5), np.zeros_like(h_hp), 6.4)
    stems.append("hemp_rigging")

    # 10 True-PoT (512x256 Albedo + 256x256 Normal + 256x256 ORM) Song Calligraphy Plaque Triples
    plaque_specs = [
        ("plaque_leifeng", "雷峰夕照", (34, 20, 16)),
        ("plaque_jiaozi", "益州交子务", (28, 22, 18)),
        ("plaque_mogao", "莫高禅窟", (42, 22, 16)),
        ("plaque_canallock", "漕运船闸", (24, 30, 34)),
        ("plaque_peony", "国色天香", (24, 38, 30)),
        ("plaque_yanyun", "居庸雄关", (32, 24, 20)),
        ("plaque_fanfang", "广州蕃坊", (20, 38, 42)),
        ("plaque_taishan", "东岳泰山", (46, 20, 18)),
        ("plaque_nantianmen", "南天门", (48, 22, 18)),
        ("plaque_yuelu", "岳麓书院", (54, 20, 18)),
    ]
    for pname, text, bg_rgb in plaque_specs:
        pw, ph = 512, 256
        py_g, px_g = np.mgrid[0:ph, 0:pw].astype(np.int64)
        grain = ((((px_g * 374761393) ^ (py_g * 668265263)) & 0xFF).astype(np.float32) / 255.0 - 0.5) * 14.0
        wave = np.sin(py_g.astype(np.float32) * 0.16) * 5.0
        arr = np.empty((ph, pw, 3), dtype=np.uint8)
        for c in range(3):
            arr[:, :, c] = np.clip(bg_rgb[c] + grain + wave, 0, 255).astype(np.uint8)
        im = Image.fromarray(arr, "RGB")
        draw = ImageDraw.Draw(im)
        draw.rectangle([10, 10, pw - 11, ph - 11], outline=(204, 164, 78), width=6)
        draw.rectangle([22, 22, pw - 23, ph - 23], outline=(146, 52, 36), width=3)
        fsize = 96 if len(text) <= 3 else (82 if len(text) == 4 else 68)
        font = ImageFont.truetype(str(FONT_PATH), fsize) if FONT_PATH.is_file() else ImageFont.load_default()
        bb = draw.textbbox((0, 0), text, font=font)
        tw, th = bb[2] - bb[0], bb[3] - bb[1]
        tx = (pw - tw) // 2 - bb[0]
        ty = (ph - th) // 2 - bb[1]
        draw.text((tx + 2, ty + 2), text, fill=(68, 44, 14), font=font)
        draw.text((tx, ty), text, fill=(236, 196, 98), font=font)
        im.save(tex_dir / f"{pname}_albedo.jpg", format="JPEG", quality=92, subsampling=0, optimize=True)

        # Build carved-relief normal & gilt-lettering ORM (both 256x256 PoT!)
        lum = np.asarray(im.resize((256, 256), Image.Resampling.BILINEAR), dtype=np.float32) / 255.0
        gilt_mask = np.clip((lum[:, :, 0] - 0.45) * 2.8, 0.0, 1.0)
        wood_h = np.clip(0.45 + 0.18 * (lum[:, :, 1]) + 0.35 * gilt_mask, 0.0, 1.0)
        Image.fromarray(scharr_normal_u8(wood_h, 4.5), "RGB").save(
            tex_dir / f"{pname}_normal.png", format="PNG", optimize=True
        )
        orm_p = np.stack(
            [
                np.clip(0.84 + 0.16 * gilt_mask, 0.25, 1.0),
                np.clip(0.56 - 0.28 * gilt_mask, 0.20, 0.90),
                np.clip(0.84 * gilt_mask, 0.0, 1.0),
            ],
            axis=-1,
        )
        Image.fromarray(np.clip(orm_p * 255.0 + 0.5, 0, 255).astype(np.uint8), "RGB").save(
            tex_dir / f"{pname}_orm.png", format="PNG", optimize=True
        )
        stems.append(pname)

    return stems


# ---------------------------------------------------------------------------
# Phase 2: Blender 5.3.0 Yingzao Fashi Wave 1-4 Sculpting Worker
# ---------------------------------------------------------------------------

BLENDER_M107_WORKER = r'''
import math
import sys
from pathlib import Path

import bpy
import bmesh
from mathutils import Euler, Matrix, Vector

argv = sys.argv
args = argv[argv.index("--") + 1 :]
ASSET_KEY = args[0]
OUT_GLB = Path(args[1])
TEX_DIR = Path(args[2])
TARGET_W = float(args[3])
TARGET_H = float(args[4])
TARGET_D = float(args[5])
PREVIEW_PNG = Path(args[6]) if len(args) > 6 and args[6] else None

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene


def make_pbr_mat(
    name: str,
    tex_stem: str,
    *,
    uv_scale: float = 1.0,
    norm_strength: float = 0.88,
    emission=None,
    emission_strength: float = 0.0,
    double_sided: bool = False,
):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    mat.use_backface_culling = not double_sided
    nt = mat.node_tree
    nt.nodes.clear()

    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    tc = nt.nodes.new("ShaderNodeTexCoord")
    mp = nt.nodes.new("ShaderNodeMapping")
    mp.inputs["Scale"].default_value = (uv_scale, uv_scale, uv_scale)
    nt.links.new(tc.outputs["UV"], mp.inputs["Vector"])

    alb_img = bpy.data.images.load(str(TEX_DIR / f"{tex_stem}_albedo.jpg"))
    alb_img.pack()
    tex_a = nt.nodes.new("ShaderNodeTexImage")
    tex_a.image = alb_img
    nt.links.new(mp.outputs["Vector"], tex_a.inputs["Vector"])
    nt.links.new(tex_a.outputs["Color"], bsdf.inputs["Base Color"])

    orm_img = bpy.data.images.load(str(TEX_DIR / f"{tex_stem}_orm.png"))
    orm_img.colorspace_settings.name = "Non-Color"
    orm_img.pack()
    tex_orm = nt.nodes.new("ShaderNodeTexImage")
    tex_orm.image = orm_img
    nt.links.new(mp.outputs["Vector"], tex_orm.inputs["Vector"])
    sep = nt.nodes.new("ShaderNodeSeparateColor")
    nt.links.new(tex_orm.outputs["Color"], sep.inputs["Color"])
    nt.links.new(sep.outputs["Green"], bsdf.inputs["Roughness"])
    nt.links.new(sep.outputs["Blue"], bsdf.inputs["Metallic"])

    nrm_img = bpy.data.images.load(str(TEX_DIR / f"{tex_stem}_normal.png"))
    nrm_img.colorspace_settings.name = "Non-Color"
    nrm_img.pack()
    tex_n = nt.nodes.new("ShaderNodeTexImage")
    tex_n.image = nrm_img
    nt.links.new(mp.outputs["Vector"], tex_n.inputs["Vector"])
    nmap = nt.nodes.new("ShaderNodeNormalMap")
    nmap.inputs["Strength"].default_value = norm_strength
    nt.links.new(tex_n.outputs["Color"], nmap.inputs["Color"])
    nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])

    if emission is not None and emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = (*emission, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    return mat


# ---------------------------------------------------------------------------
# Yingzao Fashi Architectural BMesh Primitives
# ---------------------------------------------------------------------------

def bm_box(bm, size, loc, rot=(0.0, 0.0, 0.0), bevel=0.014, segs=1, mi=0):
    m = (
        Matrix.Translation(loc)
        @ Euler(rot, "XYZ").to_matrix().to_4x4()
        @ Matrix.Diagonal((size[0], size[1], size[2], 1.0))
    )
    ret = bmesh.ops.create_cube(bm, size=1.0, matrix=m)
    verts = set(ret["verts"])
    faces = [f for f in bm.faces if all(v in verts for v in f.verts)]
    for f in faces:
        f.material_index = mi
    if bevel > 0.0:
        edges = list({e for f in faces for e in f.edges})
        min_dim = min(size[0], size[1], size[2])
        b_w = min(bevel, min_dim * 0.24)
        if b_w > 1e-4:
            res_b = bmesh.ops.bevel(
                bm,
                geom=edges,
                offset=b_w,
                offset_type="OFFSET",
                segments=segs,
                profile=0.5,
                affect="EDGES",
                clamp_overlap=True,
            )
            for f in res_b.get("faces", []):
                f.material_index = mi


def bm_frustum(bm, wb, db, wt, dt, h, loc, rot=(0.0, 0.0, 0.0), mi=0):
    xform = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    hx0, hy0 = wb * 0.5, db * 0.5
    hx1, hy1 = wt * 0.5, dt * 0.5
    hz = h * 0.5
    pts = [
        (-hx0, -hy0, -hz), (hx0, -hy0, -hz), (hx0, hy0, -hz), (-hx0, hy0, -hz),
        (-hx1, -hy1, hz), (hx1, -hy1, hz), (hx1, hy1, hz), (-hx1, hy1, hz),
    ]
    vs = [bm.verts.new(xform @ Vector(p)) for p in pts]
    for idxs in (
        (0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)
    ):
        f = bm.faces.new([vs[i] for i in idxs])
        f.material_index = mi


def bm_cyl(bm, r1, r2, h, loc, rot=(0.0, 0.0, 0.0), segs=14, mi=0, smooth=True):
    m = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    ret = bmesh.ops.create_cone(
        bm, cap_ends=True, cap_tris=False, segments=segs, radius1=r1, radius2=r2, depth=h, matrix=m
    )
    verts = set(ret["verts"])
    for f in bm.faces:
        if all(v in verts for v in f.verts):
            f.material_index = mi
            if smooth and len(f.verts) == 4:
                f.smooth = True


def bm_sphere(bm, radius, scale_xyz, loc, segs=14, rings=10, mi=0, smooth=True):
    m = Matrix.Translation(loc) @ Matrix.Diagonal((scale_xyz[0], scale_xyz[1], scale_xyz[2], 1.0))
    ret = bmesh.ops.create_uvsphere(bm, u_segments=segs, v_segments=rings, radius=radius, matrix=m)
    verts = set(ret["verts"])
    for f in bm.faces:
        if all(v in verts for v in f.verts):
            f.material_index = mi
            f.smooth = smooth


def bm_lathe(bm, profile_rz, loc, segs=22, rot=(0.0, 0.0, 0.0), mi=0, smooth=True, cap_top=True, cap_bot=True):
    xform = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    rings = []
    for r, z in profile_rz:
        ring = []
        rr = max(r, 1e-4)
        for s in range(segs):
            a = (s / float(segs)) * math.tau
            ring.append(bm.verts.new(xform @ Vector((math.cos(a) * rr, math.sin(a) * rr, z))))
        rings.append(ring)
    for ir in range(len(rings) - 1):
        r0, r1 = rings[ir], rings[ir + 1]
        for s in range(segs):
            sn = (s + 1) % segs
            f = bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
            f.material_index = mi
            f.smooth = smooth
    if cap_bot and rings:
        cb = bm.verts.new(xform @ Vector((0.0, 0.0, profile_rz[0][1])))
        for s in range(segs):
            sn = (s + 1) % segs
            f = bm.faces.new((cb, rings[0][sn], rings[0][s]))
            f.material_index = mi
    if cap_top and rings:
        ct = bm.verts.new(xform @ Vector((0.0, 0.0, profile_rz[-1][1])))
        for s in range(segs):
            sn = (s + 1) % segs
            f = bm.faces.new((ct, rings[-1][s], rings[-1][sn]))
            f.material_index = mi


def bm_torus(bm, major_r, minor_r, loc, rot=(0.0, 0.0, 0.0), maj_segs=16, min_segs=8, mi=0):
    xform = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    rings = []
    for i in range(maj_segs):
        theta = (i / float(maj_segs)) * math.tau
        ct, st = math.cos(theta), math.sin(theta)
        ring = []
        for j in range(min_segs):
            phi = (j / float(min_segs)) * math.tau
            cp, sp = math.cos(phi), math.sin(phi)
            rr = major_r + minor_r * cp
            ring.append(bm.verts.new(xform @ Vector((rr * ct, rr * st, minor_r * sp))))
        rings.append(ring)
    for i in range(maj_segs):
        inext = (i + 1) % maj_segs
        for j in range(min_segs):
            jnext = (j + 1) % min_segs
            f = bm.faces.new((rings[i][j], rings[inext][j], rings[inext][jnext], rings[i][jnext]))
            f.material_index = mi
            f.smooth = True


def bm_rod(bm, p0, p1, r0, r1=None, segs=8, mi=0):
    v0, v1 = Vector(p0), Vector(p1)
    dv = v1 - v0
    if dv.length < 1e-4:
        return
    r1 = r0 if r1 is None else r1
    rot_e = Vector((0.0, 0.0, 1.0)).rotation_difference(dv.normalized()).to_euler("XYZ")
    bm_cyl(bm, r0, r1, dv.length, (v0 + v1) * 0.5, rot=rot_e, segs=segs, mi=mi)


def bm_chain_run(bm, p0, p1, link_r=0.055, wire_r=0.018, mi=4):
    """Interlocking orthogonal forged-iron torus chain links (zero ring gaps)."""
    v0, v1 = Vector(p0), Vector(p1)
    dv = v1 - v0
    dist = dv.length
    if dist < 1e-4:
        return
    d_dir = dv.normalized()
    step = link_r * 1.48
    n_links = max(2, int(dist / step))
    q_align = Vector((0.0, 0.0, 1.0)).rotation_difference(d_dir)
    for k in range(n_links):
        t = (k + 0.5) / float(n_links)
        pos = v0.lerp(v1, t)
        twist = Matrix.Rotation((math.pi * 0.5) if (k % 2 == 1) else 0.0, 3, "Z")
        rot_m = q_align.to_matrix() @ twist @ Matrix.Rotation(math.pi * 0.5, 3, "X")
        bm_torus(bm, link_r, wire_r, pos, rot=rot_m.to_euler("XYZ"), maj_segs=10, min_segs=6, mi=mi)


def bm_dougong_set(bm, loc, yaw=0.0, scale=1.0, mi_wood=1, mi_cap=2):
    xform = Matrix.Translation(loc) @ Matrix.Rotation(yaw, 4, "Z")

    def part(sz, offs, mi):
        w_loc = xform @ Vector((offs[0] * scale, offs[1] * scale, offs[2] * scale))
        bm_box(bm, (sz[0] * scale, sz[1] * scale, sz[2] * scale), w_loc, rot=(0.0, 0.0, yaw), bevel=0.0, mi=mi)

    part((0.20, 0.20, 0.11), (0.0, 0.0, 0.0), mi_wood)
    part((0.50, 0.12, 0.09), (0.0, 0.0, 0.10), mi_wood)
    part((0.12, 0.40, 0.09), (0.0, -0.07, 0.10), mi_cap)
    part((0.64, 0.13, 0.09), (0.0, -0.07, 0.19), mi_cap)
    part((0.12, 0.54, 0.09), (0.0, -0.13, 0.19), mi_wood)
    for ox in (-0.24, 0.0, 0.24):
        part((0.10, 0.10, 0.07), (ox, -0.07, 0.27), mi_wood)
    part((0.10, 0.16, 0.07), (0.0, -0.32, 0.26), mi_cap)


def bm_lattice_window(bm, loc, width, height, depth, yaw=0.0, cols=4, rows=3, mi_frame=1, mi_paper=5):
    xform = Matrix.Translation(loc) @ Matrix.Rotation(yaw, 4, "Z")

    def box_local(sz, offs, mi):
        bm_box(bm, sz, xform @ Vector(offs), rot=(0.0, 0.0, yaw), bevel=0.0, mi=mi)

    box_local((width - 0.06, depth * 0.42, height - 0.06), (0.0, 0.0, 0.0), mi_paper)
    t = max(0.045, min(width, height) * 0.055)
    box_local((width, depth, t), (0.0, 0.0, -height * 0.5 + t * 0.5), mi_frame)
    box_local((width, depth, t), (0.0, 0.0, height * 0.5 - t * 0.5), mi_frame)
    box_local((t, depth, height), (-width * 0.5 + t * 0.5, 0.0, 0.0), mi_frame)
    box_local((t, depth, height), (width * 0.5 - t * 0.5, 0.0, 0.0), mi_frame)
    for ic in range(1, cols):
        fx = -0.5 + ic / float(cols)
        box_local((t * 0.55, depth * 0.90, height - t), (fx * (width - t), 0.0, 0.0), mi_frame)
    for ir in range(1, rows):
        fz = -0.5 + ir / float(rows)
        box_local((width - t, depth * 0.90, t * 0.55), (0.0, 0.0, fz * (height - t)), mi_frame)


def bm_baogushi(bm, loc, yaw=0.0, scale=1.0, mi_stone=0):
    xform = Matrix.Translation(loc) @ Matrix.Rotation(yaw, 4, "Z")
    bm_box(bm, (0.28 * scale, 0.54 * scale, 0.15 * scale), xform @ Vector((0.0, 0.0, 0.075 * scale)), rot=(0.0, 0.0, yaw), bevel=0.015 * scale, mi=mi_stone)
    bm_box(bm, (0.22 * scale, 0.42 * scale, 0.20 * scale), xform @ Vector((0.0, 0.04 * scale, 0.23 * scale)), rot=(0.0, 0.0, yaw), bevel=0.012 * scale, mi=mi_stone)
    drum_rot = (Euler((0.0, 0.0, yaw), "XYZ").to_matrix() @ Matrix.Rotation(math.pi * 0.5, 3, "Y")).to_euler("XYZ")
    bm_cyl(bm, 0.22 * scale, 0.22 * scale, 0.18 * scale, xform @ Vector((0.0, 0.08 * scale, 0.45 * scale)), rot=drum_rot, segs=16, mi=mi_stone)
    bm_cyl(bm, 0.15 * scale, 0.15 * scale, 0.22 * scale, xform @ Vector((0.0, 0.08 * scale, 0.45 * scale)), rot=drum_rot, segs=14, mi=mi_stone)
    bm_sphere(bm, 0.085 * scale, (0.85, 1.15, 0.95), xform @ Vector((0.0, 0.08 * scale, 0.68 * scale)), segs=10, rings=8, mi=mi_stone)


def bm_palace_lantern(bm, loc, scale=1.0, mi_frame=3, mi_glow=5):
    cx, cy, cz = loc
    bm_cyl(bm, 0.015 * scale, 0.015 * scale, 0.26 * scale, (cx, cy, cz + 0.34 * scale), segs=6, mi=mi_frame)
    bm_lathe(bm, [(0.04 * scale, 0.24 * scale), (0.18 * scale, 0.16 * scale), (0.15 * scale, 0.14 * scale)], (cx, cy, cz), segs=8, mi=mi_frame)
    bm_lathe(bm, [(0.11 * scale, -0.15 * scale), (0.15 * scale, -0.04 * scale), (0.15 * scale, 0.06 * scale), (0.12 * scale, 0.14 * scale)], (cx, cy, cz), segs=8, mi=mi_glow)
    bm_lathe(bm, [(0.14 * scale, -0.15 * scale), (0.09 * scale, -0.21 * scale), (0.03 * scale, -0.34 * scale)], (cx, cy, cz), segs=8, mi=mi_frame)


def bm_bronze_ding(bm, loc, scale=1.0, mi_bronze=3, mi_ember=4):
    cx, cy, cz = loc
    # 3 tripod legs
    for k in range(3):
        a = k * (math.tau / 3.0) + 0.3
        bm_cyl(bm, 0.09 * scale, 0.12 * scale, 0.56 * scale, (cx + math.cos(a) * 0.34 * scale, cy + math.sin(a) * 0.34 * scale, cz + 0.28 * scale), segs=10, mi=mi_bronze)
    # Lathe-revolved tripod cauldron belly & flared rim
    prof = [
        (0.18 * scale, 0.42 * scale), (0.48 * scale, 0.54 * scale), (0.58 * scale, 0.78 * scale),
        (0.54 * scale, 1.02 * scale), (0.64 * scale, 1.12 * scale), (0.58 * scale, 1.14 * scale),
        (0.46 * scale, 0.96 * scale),
    ]
    bm_lathe(bm, prof, (cx, cy, cz), segs=22, mi=mi_bronze)
    # Twin upright ritual handles (`双耳`)
    for sx in (-0.54 * scale, 0.54 * scale):
        bm_torus(bm, 0.14 * scale, 0.038 * scale, (cx + sx, cy, cz + 1.18 * scale), rot=(math.pi * 0.5, 0.0, 0.0), maj_segs=14, min_segs=6, mi=mi_bronze)
    # Glowing incense coal bed
    bm_sphere(bm, 0.42 * scale, (1.0, 1.0, 0.35), (cx, cy, cz + 1.04 * scale), segs=12, rings=6, mi=mi_ember)


def bm_plaque_mounted(bm, cx, cy, cz, w, h, mi_frame, mi_gilt, mi_plaque, *, facing_south=True, double_face=False):
    thick = max(0.16, min(w, h) * 0.16)
    bm_box(bm, (w + 0.22, thick, h + 0.18), (cx, cy, cz), bevel=0.02, mi=mi_frame)
    for sx in (-w * 0.52, w * 0.52):
        for sz in (-h * 0.52, h * 0.52):
            bm_box(bm, (0.10, thick + 0.05, 0.10), (cx + sx, cy, cz + sz), bevel=0.01, mi=mi_gilt)
    uv_layer = bm.loops.layers.uv.verify()

    def add_quad(y_pos, flip):
        v0 = bm.verts.new((cx - w * 0.5, y_pos, cz - h * 0.5))
        v1 = bm.verts.new((cx + w * 0.5, y_pos, cz - h * 0.5))
        v2 = bm.verts.new((cx + w * 0.5, y_pos, cz + h * 0.5))
        v3 = bm.verts.new((cx - w * 0.5, y_pos, cz + h * 0.5))
        verts = (v1, v0, v3, v2) if flip else (v0, v1, v2, v3)
        f = bm.faces.new(verts)
        f.material_index = mi_plaque
        for loop, uv in zip(f.loops, ((0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0))):
            loop[uv_layer].uv = uv

    off = thick * 0.5 + 0.03
    if facing_south or double_face:
        add_quad(cy - off, False)
    if (not facing_south) or double_face:
        add_quad(cy + off, True)


def bm_curved_gable_roof(
    bm, *, cx, cy, z_eave, span_x, span_y, rise_z, curve_up=0.22, eave_concavity=0.22,
    nx=14, ny=8, thick=0.11, tile_ribs=15, mi_tile=1, mi_ridge=1, mi_finial=3, add_finials=True,
):
    hx, hy = span_x * 0.5, span_y * 0.5

    def eval_z(u_norm, v_norm):
        av, au = abs(v_norm), abs(u_norm)
        slope_h = rise_z * ((1.0 - av) ** (1.0 + eave_concavity * 2.1))
        return z_eave + slope_h + curve_up * (au ** 2.4) * (av ** 1.6) + 0.04 * (av ** 3.0)

    top_grid, bot_grid = [], []
    for iy in range(ny + 1):
        vn = -1.0 + 2.0 * (iy / float(ny))
        tr, br = [], []
        for ix in range(nx + 1):
            un = -1.0 + 2.0 * (ix / float(nx))
            pz = eval_z(un, vn)
            tr.append(bm.verts.new((cx + un * hx, cy + vn * hy, pz)))
            br.append(bm.verts.new((cx + un * hx, cy + vn * hy, pz - thick)))
        top_grid.append(tr)
        bot_grid.append(br)

    for iy in range(ny):
        for ix in range(nx):
            ft = bm.faces.new((top_grid[iy][ix], top_grid[iy][ix + 1], top_grid[iy + 1][ix + 1], top_grid[iy + 1][ix]))
            ft.material_index = mi_tile
            ft.smooth = True
            fb = bm.faces.new((bot_grid[iy][ix], bot_grid[iy + 1][ix], bot_grid[iy + 1][ix + 1], bot_grid[iy][ix + 1]))
            fb.material_index = mi_tile
    for ix in range(nx):
        for rt, rb, flip in ((top_grid[0], bot_grid[0], False), (top_grid[ny], bot_grid[ny], True)):
            vs = (rt[ix], rb[ix], rb[ix + 1], rt[ix + 1])
            f = bm.faces.new(tuple(reversed(vs)) if flip else vs)
            f.material_index = mi_tile
    for iy in range(ny):
        for ix, flip in ((0, True), (nx, False)):
            vs = (top_grid[iy][ix], bot_grid[iy][ix], bot_grid[iy + 1][ix], top_grid[iy + 1][ix])
            f = bm.faces.new(tuple(reversed(vs)) if flip else vs)
            f.material_index = mi_tile

    rib_r = max(0.025, span_x / max(tile_ribs * 11.0, 1.0))
    z_axis = Vector((0.0, 0.0, 1.0))
    for ir in range(tile_ribs):
        un = -0.94 + 1.88 * (ir / float(max(tile_ribs - 1, 1)))
        rx = cx + un * hx
        for side_s in (-1.0, 1.0):
            for k in range(3):
                v0, v1 = side_s * (k / 3.0), side_s * ((k + 1) / 3.0)
                p0 = Vector((rx, cy + v0 * hy, eval_z(un, v0) + rib_r * 0.7))
                p1 = Vector((rx, cy + v1 * hy, eval_z(un, v1) + rib_r * 0.7))
                dv = p1 - p0
                if dv.length > 1e-4:
                    rot_e = z_axis.rotation_difference(dv.normalized()).to_euler("XYZ")
                    bm_cyl(bm, rib_r, rib_r, dv.length + rib_r * 0.5, (p0 + p1) * 0.5, rot=rot_e, segs=6, mi=mi_tile)
            pe = Vector((rx, cy + side_s * (hy + rib_r * 0.4), eval_z(un, side_s) + rib_r * 0.5))
            bm_cyl(bm, rib_r * 1.35, rib_r * 1.35, rib_r * 1.1, pe, rot=(math.pi * 0.5, 0.0, 0.0), segs=8, mi=mi_ridge)

    r_thick = max(0.14, span_x * 0.026)
    for ir in range(8):
        u0 = -0.98 + 1.96 * (ir / 8.0)
        u1 = -0.98 + 1.96 * ((ir + 1) / 8.0)
        p0 = Vector((cx + u0 * hx, cy, eval_z(u0, 0.0) + r_thick * 0.65 + 0.05 * (u0 ** 4)))
        p1 = Vector((cx + u1 * hx, cy, eval_z(u1, 0.0) + r_thick * 0.65 + 0.05 * (u1 ** 4)))
        dv = p1 - p0
        bm_box(bm, (dv.length + 0.03, r_thick, r_thick), (p0 + p1) * 0.5, rot=(0.0, -math.atan2(dv.z, dv.x), 0.0), bevel=r_thick * 0.12, mi=mi_ridge)

    if add_finials:
        fs = max(0.16, span_x * 0.038)
        for sx in (-1.0, 1.0):
            fx = cx + sx * (hx * 0.94)
            fz = eval_z(sx * 0.94, 0.0) + r_thick
            bm_box(bm, (fs, fs * 0.8, fs * 1.15), (fx, cy, fz + fs * 0.4), bevel=fs * 0.1, mi=mi_finial)
            bm_box(bm, (fs * 0.78, fs * 0.68, fs * 1.15), (fx - sx * fs * 0.28, cy, fz + fs * 1.25), rot=(0.0, sx * 0.30, 0.0), bevel=fs * 0.08, mi=mi_finial)


def bm_curved_hip_roof(
    bm, *, cx, cy, z_eave, span_x, span_y, rise_z, ridge_ratio=0.52, curve_up=0.35,
    nx=16, ny=12, thick=0.14, ribs_x=15, ribs_y=9, mi_tile=2, mi_ridge=3, mi_finial=3, rot_z=0.0,
):
    """Concave Yingzao Fashi hip-and-gable roof (重檐歇山顶) with 4 upturned飞檐 & flush tile ribs."""
    hx, hy = span_x * 0.5, span_y * 0.5
    hrx = hx * ridge_ratio
    rot_m = Matrix.Translation((cx, cy, 0.0)) @ Matrix.Rotation(rot_z, 4, "Z")

    def eval_z(lx, ly):
        d_ridge_x = max(0.0, abs(lx) - hrx) / max(hx - hrx, 0.05)
        d_y = abs(ly) / max(hy, 0.05)
        d = min(1.0, max(d_ridge_x, d_y))
        slope_h = rise_z * ((1.0 - d) ** 1.48)
        corner_lift = curve_up * ((abs(lx) / max(hx, 0.05)) ** 2.6) * ((abs(ly) / max(hy, 0.05)) ** 2.6)
        return z_eave + slope_h + corner_lift + 0.05 * (d ** 3.0)

    def xpt(lx, ly, lz):
        return rot_m @ Vector((lx, ly, lz))

    top_grid, bot_grid = [], []
    for iy in range(ny + 1):
        ly = -hy + 2.0 * hy * (iy / float(ny))
        tr, br = [], []
        for ix in range(nx + 1):
            lx = -hx + 2.0 * hx * (ix / float(nx))
            pz = eval_z(lx, ly)
            tr.append(bm.verts.new(xpt(lx, ly, pz)))
            br.append(bm.verts.new(xpt(lx, ly, pz - thick)))
        top_grid.append(tr)
        bot_grid.append(br)

    for iy in range(ny):
        for ix in range(nx):
            ft = bm.faces.new((top_grid[iy][ix], top_grid[iy][ix + 1], top_grid[iy + 1][ix + 1], top_grid[iy + 1][ix]))
            ft.material_index = mi_tile
            ft.smooth = True
            fb = bm.faces.new((bot_grid[iy][ix], bot_grid[iy + 1][ix], bot_grid[iy + 1][ix + 1], bot_grid[iy][ix + 1]))
            fb.material_index = mi_tile
    for ix in range(nx):
        for rt, rb, flip in ((top_grid[0], bot_grid[0], False), (top_grid[ny], bot_grid[ny], True)):
            vs = (rt[ix], rb[ix], rb[ix + 1], rt[ix + 1])
            f = bm.faces.new(tuple(reversed(vs)) if flip else vs)
            f.material_index = mi_tile
    for iy in range(ny):
        for ix, flip in ((0, True), (nx, False)):
            vs = (top_grid[iy][ix], bot_grid[iy][ix], bot_grid[iy + 1][ix], top_grid[iy + 1][ix])
            f = bm.faces.new(tuple(reversed(vs)) if flip else vs)
            f.material_index = mi_tile

    # Main ridge beam (`正脊`) + Chiwen finials
    r_sz = max(0.18, span_x * 0.022)
    bm_box(bm, (hrx * 2.04, r_sz, r_sz * 1.15), xpt(0.0, 0.0, z_eave + rise_z + r_sz * 0.55), rot=(0.0, 0.0, rot_z), bevel=r_sz * 0.12, mi=mi_ridge)
    for sx in (-1.0, 1.0):
        fx = sx * hrx * 1.02
        fz = z_eave + rise_z + r_sz * 1.1
        bm_box(bm, (r_sz * 1.2, r_sz * 0.9, r_sz * 1.4), xpt(fx, 0.0, fz + r_sz * 0.4), rot=(0.0, 0.0, rot_z), bevel=r_sz * 0.1, mi=mi_finial)
        bm_sphere(bm, r_sz * 0.65, (1.1, 0.85, 1.3), xpt(fx - sx * r_sz * 0.35, 0.0, fz + r_sz * 1.2), segs=8, rings=6, mi=mi_finial)

    # 4 Sweeping diagonal hip ridges (`垂脊`) + upturned corner beasts
    for sx in (-1.0, 1.0):
        for sy in (-1.0, 1.0):
            for k in range(5):
                t0, t1 = k / 5.0, (k + 1) / 5.0
                x0, y0 = sx * (hrx + (hx - hrx) * t0), sy * (hy * t0)
                x1, y1 = sx * (hrx + (hx - hrx) * t1), sy * (hy * t1)
                p0 = xpt(x0, y0, eval_z(x0, y0) + r_sz * 0.38)
                p1 = xpt(x1, y1, eval_z(x1, y1) + r_sz * 0.38)
                bm_rod(bm, p0, p1, r_sz * 0.35, r_sz * 0.32, segs=6, mi=mi_ridge)
            bm_sphere(bm, r_sz * 0.55, (1.0, 1.0, 1.3), xpt(sx * hx * 0.97, sy * hy * 0.97, eval_z(sx * hx * 0.97, sy * hy * 0.97) + r_sz * 0.7), segs=8, rings=6, mi=mi_finial)

    # Flush quaternion-aligned cylindrical tile ribs on all 4 slopes
    rib_r = max(0.032, span_x / max(ribs_x * 13.0, 1.0))
    for side_s in (-1.0, 1.0):
        for ir in range(ribs_x):
            f = -0.88 + 1.76 * (ir / float(max(ribs_x - 1, 1)))
            rx = f * hx * 0.92
            y_start = min(hy * 0.85, max(0.10, abs(rx) - hrx) * (hy / max(hx - hrx, 0.1)))
            for k in range(3):
                t0, t1 = k / 3.0, (k + 1) / 3.0
                y0 = side_s * (y_start + t0 * (hy - y_start))
                y1 = side_s * (y_start + t1 * (hy - y_start))
                p0 = xpt(rx, y0, eval_z(rx, y0) + rib_r * 0.7)
                p1 = xpt(rx, y1, eval_z(rx, y1) + rib_r * 0.7)
                bm_rod(bm, p0, p1, rib_r, rib_r, segs=6, mi=mi_tile)
            bm_cyl(bm, rib_r * 1.35, rib_r * 1.35, rib_r * 1.2, xpt(rx, side_s * (hy + rib_r * 0.3), eval_z(rx, side_s * hy) + rib_r * 0.5), rot=(math.pi * 0.5, 0.0, rot_z), segs=6, mi=mi_ridge)
        for ir in range(ribs_y):
            f = -0.80 + 1.60 * (ir / float(max(ribs_y - 1, 1)))
            ry = f * hy * 0.88
            x_start = hrx + abs(ry) * ((hx - hrx) / max(hy, 0.1))
            for k in range(2):
                t0, t1 = k / 2.0, (k + 1) / 2.0
                x0 = side_s * (x_start + t0 * (hx - x_start))
                x1 = side_s * (x_start + t1 * (hx - x_start))
                p0 = xpt(x0, ry, eval_z(x0, ry) + rib_r * 0.7)
                p1 = xpt(x1, ry, eval_z(x1, ry) + rib_r * 0.7)
                bm_rod(bm, p0, p1, rib_r, rib_r, segs=6, mi=mi_tile)


def bm_octagonal_eave_roof(
    bm, *, z_eave, r_outer, r_inner, rise_z, curve_up=0.42, n_radial=5, n_chord=3,
    thick=0.14, mi_tile=1, mi_ridge=4, mi_wood=2, add_bells=True,
):
    """True concave octagonal Yingzao Fashi pagoda/pavilion roof (八角攒尖/重檐飞檐) with 8 upturned corner ridges & tile ribs."""
    sides = 8
    ang_off = math.pi / 8.0

    def eval_pt(side_i, u_chord, v_rad):
        # v_rad=0 at top r_inner, v_rad=1 at outer eave r_outer
        a0 = side_i * (math.tau / sides) + ang_off
        a1 = (side_i + 1) * (math.tau / sides) + ang_off
        p0_in = Vector((math.cos(a0) * r_inner, math.sin(a0) * r_inner))
        p1_in = Vector((math.cos(a1) * r_inner, math.sin(a1) * r_inner))
        p0_out = Vector((math.cos(a0) * r_outer, math.sin(a0) * r_outer))
        p1_out = Vector((math.cos(a1) * r_outer, math.sin(a1) * r_outer))
        p_in = p0_in.lerp(p1_in, u_chord)
        p_out = p0_out.lerp(p1_out, u_chord)
        xy = p_in.lerp(p_out, v_rad)
        edge_bias = abs(u_chord * 2.0 - 1.0)
        z = z_eave + rise_z * ((1.0 - v_rad) ** 1.48) + curve_up * (v_rad ** 2.4) * (edge_bias ** 2.0)
        return Vector((xy.x, xy.y, z))

    for s in range(sides):
        tgrid, bgrid = [], []
        for iv in range(n_radial + 1):
            fv = iv / float(n_radial)
            tr, br = [], []
            for iu in range(n_chord + 1):
                fu = iu / float(n_chord)
                pt = eval_pt(s, fu, fv)
                tr.append(bm.verts.new(pt))
                br.append(bm.verts.new(pt - Vector((0.0, 0.0, thick))))
            tgrid.append(tr)
            bgrid.append(br)
        for iv in range(n_radial):
            for iu in range(n_chord):
                ft = bm.faces.new((tgrid[iv][iu], tgrid[iv + 1][iu], tgrid[iv + 1][iu + 1], tgrid[iv][iu + 1]))
                ft.material_index = mi_tile
                ft.smooth = True
                fb = bm.faces.new((bgrid[iv][iu], bgrid[iv][iu + 1], bgrid[iv + 1][iu + 1], bgrid[iv + 1][iu]))
                fb.material_index = mi_wood
        # Outer fascia
        for iu in range(n_chord):
            f = bm.faces.new((tgrid[n_radial][iu], bgrid[n_radial][iu], bgrid[n_radial][iu + 1], tgrid[n_radial][iu + 1]))
            f.material_index = mi_wood
        # 3D radial tile ribs along face
        rib_r = max(0.030, r_outer * 0.011)
        for iu in range(1, n_chord + 2):
            fu = iu / float(n_chord + 2)
            for k in range(3):
                p0 = eval_pt(s, fu, k / 3.0) + Vector((0.0, 0.0, rib_r * 0.8))
                p1 = eval_pt(s, fu, (k + 1) / 3.0) + Vector((0.0, 0.0, rib_r * 0.8))
                bm_rod(bm, p0, p1, rib_r, rib_r, segs=6, mi=mi_tile)
        # Corner ridge beam (`角脊`) + hanging wind bell (`风铎`)
        for k in range(4):
            p0 = eval_pt(s, 0.0, k / 4.0) + Vector((0.0, 0.0, rib_r * 1.5))
            p1 = eval_pt(s, 0.0, (k + 1) / 4.0) + Vector((0.0, 0.0, rib_r * 1.5))
            bm_rod(bm, p0, p1, rib_r * 1.6, rib_r * 1.4, segs=6, mi=mi_ridge)
        tip = eval_pt(s, 0.0, 1.0)
        bm_sphere(bm, rib_r * 2.1, (1.0, 1.0, 1.25), tip + Vector((0.0, 0.0, rib_r * 2.2)), segs=8, rings=6, mi=mi_ridge)
        if add_bells:
            bm_cyl(bm, rib_r * 0.9, rib_r * 1.6, rib_r * 3.8, tip - Vector((0.0, 0.0, thick + rib_r * 2.2)), segs=8, mi=mi_ridge)


def finalize_and_export(bm, mats, name: str, uv_scale: float = 0.45, skip_uv_mi=None):
    skip_uv_mi = set(skip_uv_mi or ())
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bmesh.ops.triangulate(bm, faces=bm.faces)

    min_x = min(v.co.x for v in bm.verts)
    max_x = max(v.co.x for v in bm.verts)
    min_y = min(v.co.y for v in bm.verts)
    max_y = max(v.co.y for v in bm.verts)
    min_z = min(v.co.z for v in bm.verts)
    max_z = max(v.co.z for v in bm.verts)

    cur_w, cur_d, cur_h = max_x - min_x, max_y - min_y, max_z - min_z
    sx = TARGET_W / cur_w if abs(cur_w - TARGET_W) / max(TARGET_W, 1e-4) > 0.025 else 1.0
    sy = TARGET_D / cur_d if abs(cur_d - TARGET_D) / max(TARGET_D, 1e-4) > 0.025 else 1.0
    sz = TARGET_H / cur_h if abs(cur_h - TARGET_H) / max(TARGET_H, 1e-4) > 0.025 else 1.0
    cx = (min_x + max_x) * 0.5
    cy = (min_y + max_y) * 0.5
    for v in bm.verts:
        v.co.x = cx + (v.co.x - cx) * sx
        v.co.y = cy + (v.co.y - cy) * sy
        v.co.z = (v.co.z - min_z) * sz

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)

    uv_layer = bm.loops.layers.uv.verify()
    for f in bm.faces:
        if f.material_index in skip_uv_mi:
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

    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    mesh.update()
    for mt in mats:
        mesh.materials.append(mt)

    obj = bpy.data.objects.new(name, mesh)
    scene.collection.objects.link(obj)
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)

    OUT_GLB.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=str(OUT_GLB),
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_apply=True,
        export_normals=True,
        export_tangents=True,
        export_texcoords=True,
        export_materials="EXPORT",
        export_image_format="AUTO",
    )

    if PREVIEW_PNG is not None:
        PREVIEW_PNG.parent.mkdir(parents=True, exist_ok=True)
        world = bpy.data.worlds.new("AuditWorld")
        scene.world = world
        world.use_nodes = True
        bg = world.node_tree.nodes.get("Background")
        if bg is not None:
            bg.inputs[0].default_value = (0.48, 0.56, 0.64, 1.0)
            bg.inputs[1].default_value = 0.85

        sun_data = bpy.data.lights.new("KeySun", type="SUN")
        sun_data.energy = 3.2
        sun_obj = bpy.data.objects.new("KeySun", sun_data)
        sun_obj.rotation_euler = Euler((0.75, 0.15, -0.55), "XYZ")
        scene.collection.objects.link(sun_obj)

        cam_data = bpy.data.cameras.new("PreviewCam")
        cam_data.lens = 42.0
        cam_obj = bpy.data.objects.new("PreviewCam", cam_data)
        dist = max(TARGET_W, TARGET_H, TARGET_D) * 1.95
        # Place camera on South-East (-Y, +X) side to showcase front facades & Chinese plaques!
        cam_pos = Vector((dist * 0.62, -dist * 0.96, TARGET_H * 0.56))
        cam_tgt = Vector((0.0, 0.0, TARGET_H * 0.46))
        cam_obj.location = cam_pos
        cam_obj.rotation_euler = (cam_tgt - cam_pos).to_track_quat("-Z", "Y").to_euler()
        scene.collection.objects.link(cam_obj)
        scene.camera = cam_obj

        try:
            scene.render.engine = "BLENDER_EEVEE"
        except Exception:
            scene.render.engine = "BLENDER_WORKBENCH"
        scene.render.resolution_x = 640
        scene.render.resolution_y = 480
        scene.render.filepath = str(PREVIEW_PNG)
        try:
            bpy.ops.render.render(write_still=True)
        except Exception:
            scene.render.engine = "BLENDER_WORKBENCH"
            bpy.ops.render.render(write_still=True)


# ===========================================================================
# WAVE 1 (m69_wave1)
# ===========================================================================
bm = bmesh.new()

if ASSET_KEY == "m69_leifeng_pagoda":
    m_brick = make_pbr_mat("LeifengBrick", "leifeng_brick")
    m_tile = make_pbr_mat("LeifengTile", "song_slate_tile", double_sided=True)
    m_wood = make_pbr_mat("LeifengWood", "vermilion_lacquer")
    m_stone = make_pbr_mat("LeifengPlinth", "westlake_granite")
    m_gilt = make_pbr_mat("LeifengSpire", "patinated_gilt")
    m_paper = make_pbr_mat("LeifengLatticeGlow", "lattice_paper", emission=(1.0, 0.78, 0.42), emission_strength=0.45)
    m_plaque = make_pbr_mat("LeifengPlaque", "plaque_leifeng", double_sided=True)
    mats = [m_brick, m_tile, m_wood, m_stone, m_gilt, m_paper, m_plaque]

    # Stepped octagonal Xumizuo plinth (`须弥座`) + south stair
    bm_cyl(bm, 5.65, 5.40, 0.55, (0, 0, 0.275), segs=8, mi=3, smooth=False)
    bm_cyl(bm, 5.15, 5.00, 0.75, (0, 0, 0.925), segs=8, mi=3, smooth=False)
    bm_cyl(bm, 5.30, 5.18, 0.24, (0, 0, 1.42), segs=8, mi=3, smooth=False)
    bm_cyl(bm, 4.90, 4.78, 0.36, (0, 0, 1.72), segs=8, mi=3, smooth=False)
    for k in range(8):
        a = k * (math.tau / 8.0) + math.pi / 8.0
        bm_cyl(bm, 0.14, 0.12, 0.78, (math.cos(a) * 5.0, math.sin(a) * 5.0, 1.92), segs=8, mi=3)
        bm_sphere(bm, 0.15, (1.0, 1.0, 1.15), (math.cos(a) * 5.0, math.sin(a) * 5.0, 2.38), segs=8, rings=6, mi=4)
    for step in range(4):
        bm_box(bm, (2.4, 0.42, 0.32 + step * 0.28), (0.0, -5.20 + step * 0.36, (0.32 + step * 0.28) * 0.5), bevel=0.02, mi=3)

    # 5 tapering octagonal storeys with perimeter columns, railings, lattice windows, dougong, and concave flying eaves
    z = 1.90
    for tier in range(5):
        r = 4.05 - tier * 0.44
        h = 2.65 - tier * 0.16
        bm_cyl(bm, r, r * 0.97, h, (0, 0, z + h * 0.5), segs=8, mi=0, smooth=False)
        for k in range(8):
            ang = k * (math.tau / 8.0) + math.pi / 8.0
            cx, cy = math.cos(ang) * (r + 0.36), math.sin(ang) * (r + 0.36)
            bm_cyl(bm, 0.20, 0.18, 0.18, (cx, cy, z + 0.09), segs=8, mi=3)
            bm_cyl(bm, 0.14, 0.13, h * 0.92, (cx, cy, z + h * 0.48), segs=8, mi=2)
            bm_dougong_set(bm, (cx, cy, z + h - 0.16), yaw=ang - math.pi * 0.5, scale=0.68 - tier * 0.05, mi_wood=2, mi_cap=4)
            # Veranda railing beam between columns
            ang2 = (k + 1) * (math.tau / 8.0) + math.pi / 8.0
            p0 = Vector((cx, cy, z + 0.52))
            p1 = Vector((math.cos(ang2) * (r + 0.36), math.sin(ang2) * (r + 0.36), z + 0.52))
            bm_rod(bm, p0, p1, 0.06, 0.06, segs=6, mi=2)
            # Lattice windows on cardinal/alternating faces
            if (k + tier) % 2 == 0:
                mid_a = (ang + ang2) * 0.5
                wx, wy = math.cos(mid_a) * (r * 0.94), math.sin(mid_a) * (r * 0.94)
                bm_lattice_window(bm, (wx, wy, z + h * 0.52), 1.05 - tier * 0.08, 1.35 - tier * 0.08, 0.18, yaw=mid_a + math.pi * 0.5, cols=3, rows=2, mi_frame=2, mi_paper=5)
        bm_octagonal_eave_roof(
            bm, z_eave=z + h - 0.04, r_outer=r + 1.55, r_inner=r * 0.88, rise_z=0.78,
            curve_up=0.38 - tier * 0.03, n_radial=3, n_chord=2, thick=0.14, mi_tile=1, mi_ridge=4, mi_wood=2, add_bells=(tier % 2 == 0),
        )
        z += h + 0.55

    # Crowning octagonal roof + lathe-revolved gilded bronze lotus spire (`鎏金塔刹`)
    bm_octagonal_eave_roof(bm, z_eave=z - 0.05, r_outer=2.65, r_inner=0.22, rise_z=2.15, curve_up=0.40, n_radial=3, n_chord=2, thick=0.12, mi_tile=1, mi_ridge=4, mi_wood=2, add_bells=True)
    spire_prof = [
        (0.46, 0.0), (0.34, 0.25), (0.42, 0.45), (0.24, 0.70), (0.32, 0.90), (0.20, 1.15),
        (0.28, 1.35), (0.16, 1.65), (0.26, 1.95), (0.14, 2.25), (0.04, 2.65),
    ]
    bm_lathe(bm, spire_prof, (0, 0, z + 1.95), segs=16, mi=4)
    bm_plaque_mounted(bm, 0.0, -4.42, 3.85, 2.10, 0.90, mi_frame=2, mi_gilt=4, mi_plaque=6)
    finalize_and_export(bm, mats, "LeifengPagoda", uv_scale=0.36, skip_uv_mi={6})

elif ASSET_KEY == "m69_jiaozi_bureau_hall":
    m_plaster = make_pbr_mat("JiaoziPlaster", "shu_plaster")
    m_wood = make_pbr_mat("JiaoziTimber", "vermilion_lacquer")
    m_tile = make_pbr_mat("JiaoziRoof", "song_slate_tile", double_sided=True)
    m_stone = make_pbr_mat("JiaoziPlinth", "westlake_granite")
    m_gilt = make_pbr_mat("JiaoziGilt", "patinated_gilt")
    m_paper = make_pbr_mat("JiaoziLatticePaper", "lattice_paper", emission=(1.0, 0.80, 0.46), emission_strength=0.38)
    m_plaque = make_pbr_mat("JiaoziPlaque", "plaque_jiaozi", double_sided=True)
    mats = [m_plaster, m_wood, m_tile, m_stone, m_gilt, m_paper, m_plaque]

    # Stepped Xumizuo stone terrace + carved front steps & balustrade
    bm_box(bm, (13.9, 9.5, 0.50), (0, 0, 0.25), bevel=0.04, mi=3)
    bm_box(bm, (13.4, 9.0, 0.45), (0, 0, 0.72), bevel=0.03, mi=3)
    for st in range(4):
        bm_box(bm, (4.4, 0.45, 0.22 + st * 0.22), (0, -5.25 + st * 0.40, (0.22 + st * 0.22) * 0.5), bevel=0.02, mi=3)
    for sx in (-2.35, 2.35):
        bm_box(bm, (0.24, 1.80, 0.72), (sx, -4.75, 0.46), rot=(0.30, 0.0, 0.0), bevel=0.02, mi=3)
        bm_sphere(bm, 0.16, (1.0, 1.0, 1.2), (sx, -5.45, 0.64), segs=10, rings=8, mi=4)

    # Lower & upper whitewashed Sichuan plaster hall cores
    bm_box(bm, (11.2, 7.2, 3.80), (0, 0, 2.85), bevel=0.03, mi=0)
    bm_box(bm, (8.6, 5.4, 2.65), (0, 0, 6.42), bevel=0.03, mi=0)

    # Recessed paneled vermilion entrance doors + gilt knockers (`铺首衔环`)
    bm_box(bm, (2.55, 0.26, 2.82), (0, -3.62, 2.36), bevel=0.02, mi=1)
    bm_box(bm, (0.14, 0.30, 2.70), (0, -3.68, 2.32), bevel=0.01, mi=4)
    for sx in (-0.54, 0.54):
        bm_torus(bm, 0.11, 0.024, (sx, -3.79, 2.15), rot=(math.pi * 0.5, 0.0, 0.0), maj_segs=14, min_segs=6, mi=4)
    # Song carved lattice windows (`棱花格扇`) front & back, both tiers
    for wx in (-3.6, 3.6):
        for wy in (-3.62, 3.62):
            bm_lattice_window(bm, (wx, wy, 2.68), 2.15, 1.75, 0.20, cols=5, rows=4, mi_frame=1, mi_paper=5)
    for ux in (-2.6, 0.0, 2.6):
        for uy in (-2.72, 2.72):
            bm_lattice_window(bm, (ux, uy, 6.38), 1.65, 1.38, 0.18, cols=4, rows=3, mi_frame=1, mi_paper=5)

    # 12 Lower nanmu colonnade pillars on stone drum bases + dougong brackets + hanging lanterns
    for sx in (-5.8, -3.48, -1.16, 1.16, 3.48, 5.8):
        for sy in (-3.95, 3.95):
            bm_cyl(bm, 0.28, 0.24, 0.26, (sx, sy, 1.08), segs=12, mi=3)
            bm_cyl(bm, 0.19, 0.17, 3.72, (sx, sy, 3.05), segs=12, mi=1)
            bm_dougong_set(bm, (sx, sy, 4.72), yaw=0.0 if sy < 0 else math.pi, scale=0.82, mi_wood=1, mi_cap=4)
    bm_box(bm, (11.9, 0.22, 0.42), (0, -3.95, 4.65), bevel=0.02, mi=1)
    for lx in (-4.6, -2.3, 2.3, 4.6):
        bm_palace_lantern(bm, (lx, -4.12, 3.72), scale=1.15, mi_frame=4, mi_glow=5)
    # Upper gallery colonnade + dougong
    for sx in (-4.3, -2.15, 0.0, 2.15, 4.3):
        for sy in (-2.88, 2.88):
            bm_cyl(bm, 0.14, 0.13, 2.40, (sx, sy, 6.45), segs=10, mi=1)
            bm_dougong_set(bm, (sx, sy, 7.56), yaw=0.0 if sy < 0 else math.pi, scale=0.68, mi_wood=1, mi_cap=4)

    # Double-eave concave hip-and-gable roofs (`重檐歇山顶`)
    bm_curved_hip_roof(bm, cx=0.0, cy=0.0, z_eave=4.88, span_x=14.9, span_y=10.2, rise_z=1.35, ridge_ratio=0.58, curve_up=0.45, ribs_x=17, ribs_y=9, mi_tile=2, mi_ridge=4, mi_finial=4)
    bm_curved_hip_roof(bm, cx=0.0, cy=0.0, z_eave=7.78, span_x=11.4, span_y=7.6, rise_z=2.05, ridge_ratio=0.56, curve_up=0.52, ribs_x=15, ribs_y=8, mi_tile=2, mi_ridge=4, mi_finial=4)
    bm_plaque_mounted(bm, 0.0, -4.22, 4.32, 3.45, 1.20, mi_frame=1, mi_gilt=4, mi_plaque=6)
    finalize_and_export(bm, mats, "JiaoziBureauHall", uv_scale=0.36, skip_uv_mi={6})

elif ASSET_KEY == "m69_mogao_cliff_grotto":
    m_sand = make_pbr_mat("MogaoSandstone", "mogao_sandstone")
    m_wood = make_pbr_mat("MogaoTimber", "vermilion_lacquer")
    m_tile = make_pbr_mat("MogaoRoof", "song_slate_tile", double_sided=True)
    m_gilt = make_pbr_mat("MogaoGilt", "patinated_gilt")
    m_paper = make_pbr_mat("MogaoSanctuaryGlow", "lattice_paper", emission=(1.0, 0.76, 0.40), emission_strength=0.42)
    m_plaque = make_pbr_mat("MogaoPlaque", "plaque_mogao", double_sided=True)
    mats = [m_sand, m_wood, m_tile, m_gilt, m_paper, m_plaque]

    # Layered sculpted red-ochre Gansu cliff massing (`鸣沙崖壁`)
    bm_frustum(bm, 18.4, 5.4, 16.2, 4.4, 16.2, (0, 2.2, 8.1), mi=0)
    for sx in (-6.8, 6.8):
        bm_frustum(bm, 5.2, 4.4, 4.4, 3.6, 13.8, (sx, 0.7, 6.9), mi=0)
        # Sculpted flanking sandstone grotto niche + timber portal + miniature eave roof
        bm_box(bm, (2.6, 0.55, 0.42), (sx, -1.75, 0.21), bevel=0.03, mi=0)
        bm_box(bm, (2.25, 1.50, 3.55), (sx, -1.05, 2.10), bevel=0.03, mi=1)
        bm_lattice_window(bm, (sx, -1.82, 2.35), 1.45, 2.10, 0.18, cols=3, rows=4, mi_frame=1, mi_paper=4)
        for cx_p in (sx - 1.0, sx + 1.0):
            bm_cyl(bm, 0.14, 0.13, 3.55, (cx_p, -1.92, 2.08), segs=10, mi=1)
            bm_dougong_set(bm, (cx_p, -1.92, 3.72), yaw=0.0, scale=0.68, mi_wood=1, mi_cap=3)
        bm_curved_gable_roof(bm, cx=sx, cy=-1.35, z_eave=3.92, span_x=3.55, span_y=2.55, rise_z=0.88, curve_up=0.25, tile_ribs=9, mi_tile=2, mi_ridge=3, mi_finial=3)
    # Horizontal sandstone erosion ledges along cliff face
    for lz in (4.8, 9.2, 13.0):
        for sx in (-6.8, 6.8):
            bm_box(bm, (4.8, 0.65, 0.35), (sx, -1.35, lz), bevel=0.05, mi=0)

    # Iconic 4-tier tapering `莫高窟九层楼` timber cliff sanctuary
    bm_box(bm, (8.4, 4.4, 0.45), (0, -0.9, 0.225), bevel=0.03, mi=0)
    z = 0.45
    for t in range(4):
        w = 7.4 - t * 0.95
        d = 3.2 - t * 0.28
        h = 3.15 - t * 0.15
        bm_box(bm, (w, d, h), (0, -0.8, z + h * 0.5), bevel=0.02, mi=1)
        # Front gallery columns + dougong + balustrade + glowing lattice screens
        for c_i in range(4):
            fx = -w * 0.45 + c_i * (w * 0.90 / 3.0)
            fy = -0.8 - d * 0.54
            bm_cyl(bm, 0.17, 0.16, h, (fx, fy, z + h * 0.5), segs=10, mi=1)
            bm_dougong_set(bm, (fx, fy, z + h - 0.16), yaw=0.0, scale=0.72 - t * 0.06, mi_wood=1, mi_cap=3)
        bm_box(bm, (w * 0.95, 0.14, 0.62), (0, -0.8 - d * 0.54, z + 0.36), bevel=0.015, mi=1)
        win_z = (z + h * 0.42) if t == 0 else (z + h * 0.54)
        win_h = (h * 0.46) if t == 0 else (h * 0.56)
        for wx in (-w * 0.26, 0.0, w * 0.26):
            bm_lattice_window(bm, (wx, -0.8 - d * 0.51, win_z), w * 0.20, win_h, 0.16, cols=3, rows=3, mi_frame=1, mi_paper=4)
        bm_curved_gable_roof(
            bm, cx=0.0, cy=-1.05, z_eave=z + h + (0.12 if t == 0 else -0.04), span_x=w + 1.45, span_y=d + 1.35, rise_z=0.95,
            curve_up=0.34, tile_ribs=13 - t * 2, mi_tile=2, mi_ridge=3, mi_finial=3,
        )
        z += h + 0.30
    bm_lathe(bm, [(0.34, 0.0), (0.28, 0.35), (0.38, 0.68), (0.22, 1.05), (0.14, 1.45), (0.04, 1.85)], (0, -1.05, z + 0.55), segs=16, mi=3)
    # Mount `莫高禅窟` cleanly below the first-tier eave soffit (100% unobstructed!)
    bm_plaque_mounted(bm, 0.0, -2.62, 3.06, 2.85, 0.94, mi_frame=1, mi_gilt=3, mi_plaque=5)
    finalize_and_export(bm, mats, "MogaoCliffGrotto", uv_scale=0.30, skip_uv_mi={5})

elif ASSET_KEY == "m69_santan_lantern":
    m_stone = make_pbr_mat("SantanGranite", "westlake_granite")
    m_marble = make_pbr_mat("SantanLotusMarble", "yangzhou_marble")
    m_gilt = make_pbr_mat("SantanBronzeCollar", "patinated_gilt")
    m_glow = make_pbr_mat("SantanMoonGlow", "lattice_paper", emission=(1.0, 0.80, 0.44), emission_strength=1.55)
    m_oak = make_pbr_mat("SantanWaterPiling", "seasoned_oak")
    mats = [m_stone, m_marble, m_gilt, m_glow, m_oak]

    # Submerged timber-bound water footing + hexagonal carved granite base (`三潭印月`)
    for k in range(6):
        a = k * (math.tau / 6.0)
        bm_cyl(bm, 0.14, 0.13, 0.72, (math.cos(a) * 1.08, math.sin(a) * 1.08, 0.36), segs=10, mi=4)
    bm_cyl(bm, 1.24, 1.06, 0.52, (0, 0, 0.26), segs=6, mi=0, smooth=False)
    bm_cyl(bm, 1.04, 0.90, 0.44, (0, 0, 0.74), segs=6, mi=0, smooth=False)
    # Lathe-revolved upturned carved lotus-petal Xumizuo base (`仰莲座`)
    lotus_prof = [(0.86, 0.0), (0.72, 0.12), (0.58, 0.24), (0.64, 0.38), (0.82, 0.52), (0.66, 0.60)]
    bm_lathe(bm, lotus_prof, (0, 0, 0.96), segs=24, mi=1)
    for k in range(12):
        a = k * (math.tau / 12.0)
        bm_sphere(bm, 0.16, (0.7, 1.15, 1.35), (math.cos(a) * 0.66, math.sin(a) * 0.66, 1.36), segs=10, rings=8, mi=1)
    # Fluted hexagonal lantern pillar + gilt bronze collars
    bm_cyl(bm, 0.50, 0.42, 0.65, (0, 0, 1.82), segs=6, mi=0, smooth=False)
    bm_torus(bm, 0.48, 0.045, (0, 0, 1.56), maj_segs=20, min_segs=8, mi=2)
    bm_torus(bm, 0.45, 0.045, (0, 0, 2.08), maj_segs=20, min_segs=8, mi=2)

    # Sculpted spherical stone lantern chamber + 5 framed moon-window ports (`五圆孔印月`)
    bm_sphere(bm, 0.72, (1.0, 1.0, 0.92), (0, 0, 2.52), segs=26, rings=18, mi=0)
    for k in range(5):
        a = k * (math.tau / 5.0)
        px, py = math.cos(a) * 0.63, math.sin(a) * 0.63
        rot_e = Vector((0.0, 0.0, 1.0)).rotation_difference(Vector((math.cos(a), math.sin(a), 0.0))).to_euler("XYZ")
        bm_torus(bm, 0.23, 0.042, (px, py, 2.52), rot=rot_e, maj_segs=18, min_segs=8, mi=1)
        bm_torus(bm, 0.20, 0.020, (px * 1.03, py * 1.03, 2.52), rot=rot_e, maj_segs=16, min_segs=6, mi=2)
        bm_sphere(bm, 0.19, (1.0, 1.0, 1.0), (px * 0.96, py * 0.96, 2.52), segs=14, rings=10, mi=3)

    # Concave 6-ribbed stone lotus roof cap + lathe-revolved gourd finial (`宝葫芦刹`)
    roof_prof = [(1.14, 0.0), (0.98, 0.12), (0.72, 0.28), (0.48, 0.44), (0.34, 0.54)]
    bm_lathe(bm, roof_prof, (0, 0, 3.04), segs=24, mi=0)
    for k in range(6):
        a = k * (math.tau / 6.0)
        bm_rod(bm, (math.cos(a) * 0.34, math.sin(a) * 0.34, 3.58), (math.cos(a) * 1.14, math.sin(a) * 1.14, 3.08), 0.045, 0.055, segs=8, mi=1)
        bm_sphere(bm, 0.075, (1.0, 1.0, 1.25), (math.cos(a) * 1.14, math.sin(a) * 1.14, 3.16), segs=8, rings=6, mi=2)
    gourd_prof = [(0.30, 0.0), (0.32, 0.14), (0.18, 0.32), (0.24, 0.50), (0.16, 0.68), (0.04, 0.85)]
    bm_lathe(bm, gourd_prof, (0, 0, 3.56), segs=22, mi=2)
    finalize_and_export(bm, mats, "SantanMoonLantern", uv_scale=0.65)

elif ASSET_KEY == "m69_westlake_huafang":
    m_oak = make_pbr_mat("HuafangTimber", "seasoned_oak")
    m_wood = make_pbr_mat("HuafangHull", "vermilion_lacquer")
    m_tile = make_pbr_mat("HuafangRoof", "song_slate_tile", double_sided=True)
    m_gilt = make_pbr_mat("HuafangGilt", "patinated_gilt")
    m_silk = make_pbr_mat("HuafangSilk", "lattice_paper", emission=(1.0, 0.76, 0.38), emission_strength=0.34)
    m_lantern = make_pbr_mat("HuafangLantern", "beacon_ember", emission=(1.0, 0.72, 0.30), emission_strength=1.05)
    mats = [m_oak, m_wood, m_tile, m_gilt, m_silk, m_lantern]

    # Multi-station curved flat-bottomed West Lake painted pleasure barge (`西湖画舫`, 12.95 m along Y)
    hull_stations = [
        (-6.45, 0.52, 0.76, 1.10, 1.56),
        (-5.40, 0.92, 1.18, 0.45, 1.24),
        (-4.00, 1.32, 1.50, 0.08, 1.02),
        (-1.80, 1.46, 1.62, 0.00, 0.96),
        (1.80, 1.46, 1.62, 0.00, 0.96),
        (4.00, 1.32, 1.50, 0.08, 1.02),
        (5.40, 0.92, 1.18, 0.45, 1.24),
        (6.45, 0.52, 0.76, 1.10, 1.56),
    ]
    h_rings = []
    for y_s, wb, wt, zb, zt in hull_stations:
        pts = [(-wb, y_s, zb), (wb, y_s, zb), (wt, y_s, zt), (-wt, y_s, zt)]
        h_rings.append([bm.verts.new(p) for p in pts])
    for i in range(len(h_rings) - 1):
        r0, r1 = h_rings[i], h_rings[i + 1]
        for k in range(4):
            kn = (k + 1) % 4
            f = bm.faces.new((r0[k], r0[kn], r1[kn], r1[k]))
            f.material_index = 0 if k != 2 else 1
    bm.faces.new(tuple(reversed(h_rings[0]))).material_index = 1
    bm.faces.new(tuple(h_rings[-1])).material_index = 1
    # External carved oak rub-rails & bow/stern dragon ornaments
    for sx in (-1.56, 1.56):
        bm_box(bm, (0.12, 8.2, 0.14), (sx, 0.0, 0.88), bevel=0.015, mi=3)
    for sy in (-6.35, 6.35):
        bm_sphere(bm, 0.22, (0.9, 1.25, 1.1), (0.0, sy, 1.62), segs=12, rings=8, mi=3)

    # Openwork crimson balustrades, gilded handrails & 8 lacquered salon columns
    for sx in (-1.42, 1.42):
        bm_box(bm, (0.14, 8.6, 0.12), (sx, 0.0, 1.02), bevel=0.012, mi=1)
        bm_box(bm, (0.18, 8.7, 0.10), (sx, 0.0, 1.48), bevel=0.012, mi=3)
        for bi in range(13):
            by = -4.0 + bi * (8.0 / 12.0)
            bm_box(bm, (0.07, 0.07, 0.42), (sx, by, 1.25), bevel=0.008, mi=1)
        for sy in (-3.2, -1.1, 1.1, 3.2):
            bm_cyl(bm, 0.11, 0.10, 0.16, (sx, sy, 1.04), segs=10, mi=3)
            bm_cyl(bm, 0.09, 0.085, 2.02, (sx, sy, 2.05), segs=10, mi=1)
            bm_dougong_set(bm, (sx, sy, 2.95), yaw=-math.pi * 0.5 if sx < 0 else math.pi * 0.5, scale=0.52, mi_wood=1, mi_cap=3)

    # Tea-salon cabin with wainscot & multi-bay glowing silk-paper lattice windows
    bm_box(bm, (2.38, 5.4, 0.72), (0, -0.1, 1.32), bevel=0.02, mi=1)
    for sx in (-1.18, 1.18):
        for wy in (-1.85, -0.10, 1.65):
            bm_lattice_window(bm, (sx, wy, 2.26), 1.56, 1.18, 0.14, yaw=math.pi * 0.5, cols=4, rows=3, mi_frame=1, mi_paper=4)
    for wy in (-2.78, 2.58):
        bm_lattice_window(bm, (0.0, wy, 2.22), 1.85, 1.24, 0.16, cols=4, rows=3, mi_frame=1, mi_paper=4)

    # Concave Jiangnan curved pleasure-boat roof oriented along Y (rot_z = pi/2) + hanging lanterns
    bm_curved_hip_roof(bm, cx=0.0, cy=-0.1, z_eave=3.02, span_x=7.2, span_y=3.95, rise_z=1.18, ridge_ratio=0.62, curve_up=0.38, ribs_x=15, ribs_y=7, mi_tile=2, mi_ridge=3, mi_finial=3, rot_z=math.pi * 0.5)
    for sx in (-1.50, 1.50):
        for sy in (-2.6, 2.4):
            bm_palace_lantern(bm, (sx, sy, 2.68), scale=0.88, mi_frame=3, mi_glow=5)
    finalize_and_export(bm, mats, "WestLakeHuafang", uv_scale=0.52)

# ===========================================================================
# WAVE 2 (m70_wave2)
# ===========================================================================
elif ASSET_KEY == "m70_canal_lock_gate":
    m_stone = make_pbr_mat("LockAshlar", "yanyun_ashlar")
    m_oak = make_pbr_mat("LockHeavyOak", "seasoned_oak")
    m_wood = make_pbr_mat("LockVermilion", "vermilion_lacquer")
    m_tile = make_pbr_mat("LockTile", "song_slate_tile", double_sided=True)
    m_iron = make_pbr_mat("LockForgedIron", "forged_iron")
    m_gilt = make_pbr_mat("LockBronzeGilt", "patinated_gilt")
    m_plaque = make_pbr_mat("LockPlaque", "plaque_canallock", double_sided=True)
    mats = [m_stone, m_oak, m_wood, m_tile, m_iron, m_gilt, m_plaque]

    # Twin massive canal lock ashlar piers (preserving clear 7.2 m central channel!)
    for sx in (-5.1, 5.1):
        bm_box(bm, (3.1, 6.6, 0.65), (sx, 0, 0.325), bevel=0.04, mi=0)
        bm_box(bm, (2.8, 6.3, 3.75), (sx, 0, 2.52), bevel=0.04, mi=0)
        bm_box(bm, (3.0, 6.5, 0.28), (sx, 0, 4.46), bevel=0.03, mi=0)
        # Iron-strapped vertical oak fender pilings & stone mooring bollards
        inner_x = sx + (1.52 if sx < 0 else -1.52)
        for sy in (-2.4, -0.8, 0.8, 2.4):
            bm_cyl(bm, 0.19, 0.18, 4.45, (inner_x, sy, 2.22), segs=12, mi=1)
            for hz in (1.2, 2.8, 4.1):
                bm_torus(bm, 0.20, 0.025, (inner_x, sy, hz), maj_segs=12, min_segs=6, mi=4)
        for sy in (-2.6, 2.6):
            bm_cyl(bm, 0.22, 0.18, 0.65, (sx, sy, 4.86), segs=12, mi=0)
            bm_torus(bm, 0.20, 0.03, (sx, sy, 5.02), maj_segs=12, min_segs=6, mi=4)

    # Overhead heavy oak windlass gantry spanning the canal + vermilion colonnade + dougong
    for sy in (-1.40, 1.40):
        bm_box(bm, (13.0, 0.44, 0.50), (0, sy, 4.68), bevel=0.025, mi=1)
        for sx in (-4.4, -2.2, 2.2, 4.4):
            bm_cyl(bm, 0.21, 0.19, 2.45, (sx, sy, 5.95), segs=12, mi=2)
            bm_dougong_set(bm, (sx, sy, 7.05), yaw=0.0 if sy < 0 else math.pi, scale=0.76, mi_wood=2, mi_cap=5)

    # Heavy iron-riveted raised oak sluice gate boards (`闸板`) + 4 interlocking iron lifting chains!
    bm_box(bm, (7.4, 0.34, 2.25), (0, 0.0, 3.85), bevel=0.02, mi=1)
    for sz in (3.05, 3.85, 4.65):
        bm_box(bm, (7.52, 0.42, 0.14), (0, 0.0, sz), bevel=0.015, mi=4)
        for rx in (-3.0, -1.5, 0.0, 1.5, 3.0):
            bm_sphere(bm, 0.055, (1.0, 1.2, 1.0), (rx, -0.22, sz), segs=8, rings=6, mi=5)
    # Twin spoked windlass capstans (`绞车轮`) + interlocking forged-iron chains (`bm_chain_run`)
    for sx in (-2.35, 2.35):
        bm_cyl(bm, 0.28, 0.28, 2.85, (sx, 0.0, 5.60), segs=14, rot=(math.pi * 0.5, 0, 0), mi=1)
        for wy in (-0.95, 0.95):
            bm_torus(bm, 0.72, 0.065, (sx, wy, 5.60), rot=(math.pi * 0.5, 0, 0), maj_segs=20, min_segs=8, mi=4)
            for sp in range(6):
                bm_box(bm, (1.42, 0.08, 0.08), (sx, wy, 5.60), rot=(0.0, sp * math.pi / 6.0, 0.0), bevel=0.008, mi=1)
        bm_chain_run(bm, (sx, -0.22, 4.75), (sx, -0.22, 5.65), link_r=0.065, wire_r=0.022, mi=4)
        bm_chain_run(bm, (sx, 0.22, 4.75), (sx, 0.22, 5.65), link_r=0.065, wire_r=0.022, mi=4)

    bm_curved_hip_roof(bm, cx=0.0, cy=0.0, z_eave=7.18, span_x=13.5, span_y=4.8, rise_z=1.42, ridge_ratio=0.64, curve_up=0.38, ribs_x=17, ribs_y=6, mi_tile=3, mi_ridge=5, mi_finial=5)
    bm_plaque_mounted(bm, 0.0, -1.68, 6.38, 2.95, 1.06, mi_frame=2, mi_gilt=5, mi_plaque=6)
    finalize_and_export(bm, mats, "CanalLockGate", uv_scale=0.38, skip_uv_mi={6})

elif ASSET_KEY == "m70_frontier_beacon_tower":
    m_brick = make_pbr_mat("BeaconBrick", "beacon_brick")
    m_stone = make_pbr_mat("BeaconBase", "yanyun_ashlar")
    m_oak = make_pbr_mat("BeaconTimber", "seasoned_oak")
    m_iron = make_pbr_mat("BeaconIron", "forged_iron")
    m_ember = make_pbr_mat("BeaconEmber", "beacon_ember", emission=(1.0, 0.40, 0.10), emission_strength=1.9)
    m_tile = make_pbr_mat("BeaconCanopyTile", "song_slate_tile", double_sided=True)
    mats = [m_brick, m_stone, m_oak, m_iron, m_ember, m_tile]

    # Stepped ashlar foundation plinth + battered northern rammed-brick signal tower (`烽燧台`)
    bm_box(bm, (5.8, 5.8, 0.48), (0, 0, 0.24), bevel=0.04, mi=1)
    bm_box(bm, (5.45, 5.45, 0.42), (0, 0, 0.68), bevel=0.03, mi=1)
    bm_frustum(bm, 5.2, 5.2, 3.65, 3.65, 7.60, (0, 0, 4.68), mi=0)
    # 3 Timber bonding tie-beam bands (`夯土木筋`) + projecting beam ends + corner stone quoins
    for sz in (2.8, 5.2, 7.4):
        w_lvl = 5.2 - (sz - 0.88) * (1.55 / 7.60) + 0.16
        bm_box(bm, (w_lvl, w_lvl, 0.20), (0, 0, sz), bevel=0.02, mi=2)
        for bi in (-1.2, 0.0, 1.2):
            bm_cyl(bm, 0.09, 0.09, w_lvl + 0.36, (bi, 0, sz), rot=(math.pi * 0.5, 0, 0), segs=8, mi=2)
            bm_cyl(bm, 0.09, 0.09, w_lvl + 0.36, (0, bi, sz), rot=(0, math.pi * 0.5, 0), segs=8, mi=2)
    # Recessed garrison entry door + iron studs + arrow-slit embrasures on all 4 walls
    bm_box(bm, (1.52, 0.34, 2.48), (0, -2.42, 2.08), bevel=0.025, mi=1)
    bm_box(bm, (1.18, 0.24, 2.18), (0, -2.54, 1.96), bevel=0.015, mi=2)
    for rz in (1.35, 1.95, 2.55):
        bm_box(bm, (1.18, 0.28, 0.08), (0, -2.56, rz), bevel=0.01, mi=3)
    for az in (4.1, 6.3):
        off_w = (5.2 - (az - 0.88) * (1.55 / 7.60)) * 0.5
        for sx, sy, rot_z in ((0, -off_w, 0.0), (0, off_w, 0.0), (-off_w, 0, math.pi * 0.5), (off_w, 0, math.pi * 0.5)):
            bm_box(bm, (0.44, 0.24, 0.92), (sx, sy, az), rot=(0, 0, rot_z), bevel=0.02, mi=1)
            bm_box(bm, (0.16, 0.28, 0.68), (sx, sy, az), rot=(0, 0, rot_z), bevel=0.01, mi=3)

    # Corbeled summit watch deck + crenellated merlons (`垛口`) with stone coping
    bm_box(bm, (4.35, 4.35, 0.38), (0, 0, 8.62), bevel=0.03, mi=1)
    for sx in (-1.85, 0.0, 1.85):
        for sy in (-1.85, 1.85):
            bm_box(bm, (0.90, 0.44, 0.92), (sx, sy, 9.26), bevel=0.02, mi=0)
            bm_box(bm, (0.98, 0.50, 0.12), (sx, sy, 9.76), bevel=0.015, mi=1)
    for sy in (-0.68, 0.68):
        for sx in (-1.85, 1.85):
            bm_box(bm, (0.44, 0.82, 0.92), (sx, sy, 9.26), bevel=0.02, mi=0)
            bm_box(bm, (0.50, 0.90, 0.12), (sx, sy, 9.76), bevel=0.015, mi=1)

    # Lathe-revolved forged-iron wolf-smoke signal cauldron (`烽火鼎`) + ember bed + stacked signal logs
    bm_lathe(bm, [(0.42, 0.0), (0.58, 0.12), (0.82, 0.46), (0.94, 0.72), (0.86, 0.76), (0.72, 0.50)], (0, -0.45, 8.82), segs=22, mi=3)
    for k in range(3):
        a = k * (math.tau / 3.0)
        bm_cyl(bm, 0.09, 0.11, 0.42, (math.cos(a) * 0.55, -0.45 + math.sin(a) * 0.55, 9.02), segs=8, mi=3)
    bm_torus(bm, 0.92, 0.05, (0, -0.45, 9.54), maj_segs=20, min_segs=8, mi=3)
    bm_sphere(bm, 0.74, (1.0, 1.0, 0.52), (0, -0.45, 9.56), segs=16, rings=10, mi=4)
    for li in range(5):
        bm_cyl(bm, 0.075, 0.075, 0.95, (-1.10 + li * 0.14, 0.15, 8.92), rot=(0, math.pi * 0.5, 0.25), segs=8, mi=2)

    # Timber sentry canopy shelter on North summit with curved tiled gable roof
    for sx in (-1.35, 1.35):
        for sy in (0.65, 1.55):
            bm_cyl(bm, 0.10, 0.095, 1.88, (sx, sy, 9.74), segs=10, mi=2)
    bm_curved_gable_roof(bm, cx=0.0, cy=1.10, z_eave=10.56, span_x=3.55, span_y=2.05, rise_z=0.58, curve_up=0.16, tile_ribs=11, mi_tile=5, mi_ridge=3, mi_finial=3)
    finalize_and_export(bm, mats, "FrontierBeaconTower", uv_scale=0.38)

elif ASSET_KEY == "m70_peony_garden_pavilion":
    m_marble = make_pbr_mat("PeonyPlinth", "yangzhou_marble")
    m_wood = make_pbr_mat("PeonyCedar", "vermilion_lacquer")
    m_tile = make_pbr_mat("PeonyEmeraldRoof", "emerald_roof_tile", double_sided=True)
    m_gilt = make_pbr_mat("PeonyGilt", "patinated_gilt")
    m_paper = make_pbr_mat("PeonyLantern", "lattice_paper", emission=(1.0, 0.78, 0.42), emission_strength=0.90)
    m_stone = make_pbr_mat("PeonyGardenStone", "westlake_granite")
    m_plaque = make_pbr_mat("PeonyPlaque", "plaque_peony", double_sided=True)
    mats = [m_marble, m_wood, m_tile, m_gilt, m_paper, m_stone, m_plaque]

    # Octagonal carved white-marble Xumizuo terrace + North/South stepped stone staircases
    bm_cyl(bm, 3.85, 3.70, 0.36, (0, 0, 0.18), segs=8, mi=5, smooth=False)
    bm_cyl(bm, 3.60, 3.50, 0.40, (0, 0, 0.56), segs=8, mi=0, smooth=False)
    for sy in (-1.0, 1.0):
        for st in range(3):
            bm_box(bm, (2.25, 0.40, 0.22 + st * 0.22), (0, sy * (4.15 - st * 0.34), (0.22 + st * 0.22) * 0.5), bevel=0.02, mi=0)
        for sx in (-1.18, 1.18):
            bm_cyl(bm, 0.12, 0.11, 0.85, (sx, sy * 4.22, 0.42), segs=10, mi=0)
            bm_sphere(bm, 0.13, (1.0, 1.0, 1.25), (sx, sy * 4.22, 0.92), segs=10, rings=8, mi=3)

    # 8 Vermilion columns on carved marble drum bases + `美人靠` railings + dougong + 4 palace lanterns
    for k in range(8):
        ang = k * (math.tau / 8.0) + math.pi / 8.0
        cx, cy = math.cos(ang) * 2.86, math.sin(ang) * 2.86
        bm_cyl(bm, 0.24, 0.20, 0.26, (cx, cy, 0.89), segs=12, mi=0)
        bm_cyl(bm, 0.145, 0.135, 3.12, (cx, cy, 2.55), segs=12, mi=1)
        bm_dougong_set(bm, (cx, cy, 4.02), yaw=ang - math.pi * 0.5, scale=0.68, mi_wood=1, mi_cap=3)
        if k not in (1, 5):
            ang2 = (k + 1) * (math.tau / 8.0) + math.pi / 8.0
            p0, p1 = Vector((cx, cy, 0.0)), Vector((math.cos(ang2) * 2.86, math.sin(ang2) * 2.86, 0.0))
            mid = (p0 + p1) * 0.5
            yaw_e = math.atan2(p1.y - p0.y, p1.x - p0.x)
            bm_box(bm, ((p1 - p0).length, 0.32, 0.14), (mid.x, mid.y, 1.08), rot=(0, 0, yaw_e), bevel=0.015, mi=1)
            bm_box(bm, ((p1 - p0).length, 0.12, 0.10), (mid.x, mid.y, 1.56), rot=(0, 0, yaw_e), bevel=0.01, mi=3)
            for bi in range(5):
                bp = p0.lerp(p1, (bi + 1) / 6.0)
                bm_box(bm, (0.06, 0.08, 0.44), (bp.x, bp.y, 1.32), rot=(0, 0, yaw_e), bevel=0.005, mi=1)
        if k in (0, 2, 4, 6):
            bm_palace_lantern(bm, (math.cos(ang) * 3.18, math.sin(ang) * 3.18, 3.48), scale=1.05, mi_frame=3, mi_glow=4)

    # Octagonal ring beam + clerestory glowing lattice drum
    bm_cyl(bm, 3.05, 3.05, 0.32, (0, 0, 3.96), segs=8, mi=1, smooth=False)
    bm_cyl(bm, 2.38, 2.32, 0.96, (0, 0, 5.58), segs=8, mi=1, smooth=False)
    for k in range(8):
        mid_a = (k + 0.5) * (math.tau / 8.0) + math.pi / 8.0
        bm_lattice_window(bm, (math.cos(mid_a) * 2.26, math.sin(mid_a) * 2.26, 5.58), 1.15, 0.68, 0.14, yaw=mid_a + math.pi * 0.5, cols=4, rows=2, mi_frame=1, mi_paper=4)

    # Double-tier Luoyang emerald-glazed concave octagonal roofs (`重檐八角攒尖顶`) + gilt lotus finial
    bm_octagonal_eave_roof(bm, z_eave=4.12, r_outer=4.42, r_inner=2.40, rise_z=1.22, curve_up=0.42, n_radial=4, n_chord=3, thick=0.14, mi_tile=2, mi_ridge=3, mi_wood=1, add_bells=True)
    bm_octagonal_eave_roof(bm, z_eave=5.96, r_outer=3.38, r_inner=0.22, rise_z=1.68, curve_up=0.38, n_radial=5, n_chord=3, thick=0.12, mi_tile=2, mi_ridge=3, mi_wood=1, add_bells=True)
    bm_lathe(bm, [(0.34, 0.0), (0.38, 0.20), (0.20, 0.42), (0.14, 0.65), (0.04, 0.92)], (0, 0, 7.45), segs=18, mi=3)
    bm_plaque_mounted(bm, 0.0, -3.14, 3.65, 2.18, 0.84, mi_frame=1, mi_gilt=3, mi_plaque=6)
    finalize_and_export(bm, mats, "PeonyGardenPavilion", uv_scale=0.45, skip_uv_mi={6})

elif ASSET_KEY == "m70_yanyun_fortress_gate":
    m_stone = make_pbr_mat("YanyunAshlar", "yanyun_ashlar")
    m_wood = make_pbr_mat("YanyunTimber", "vermilion_lacquer")
    m_oak = make_pbr_mat("YanyunDoorOak", "seasoned_oak")
    m_tile = make_pbr_mat("YanyunRoofTile", "song_slate_tile", double_sided=True)
    m_gilt = make_pbr_mat("YanyunGilt", "patinated_gilt")
    m_iron = make_pbr_mat("YanyunIronStuds", "forged_iron")
    m_plaque = make_pbr_mat("YanyunPlaque", "plaque_yanyun", double_sided=True)
    mats = [m_stone, m_wood, m_oak, m_tile, m_gilt, m_iron, m_plaque]

    # Commanding battered ashlar fortress piers flanking clear 4.8m x 4.4m vaulted pass archway!
    bm_frustum(bm, 6.0, 7.6, 5.5, 6.9, 6.4, (-5.4, 0, 3.2), mi=0)
    bm_frustum(bm, 6.0, 7.6, 5.5, 6.9, 6.4, (5.4, 0, 3.2), mi=0)
    bm_box(bm, (5.2, 6.9, 2.0), (0, 0, 5.4), bevel=0.04, mi=0)
    # Carved radial stone arch voussoirs (`券洞拱石`) on both South & North portal faces
    for sy in (-3.45, 3.45):
        for k in range(11):
            ang = math.pi * (k / 10.0)
            vx, vz = math.cos(ang) * 2.40, 2.20 + math.sin(ang) * 2.20
            bm_box(bm, (0.58, 0.36, 0.56), (vx, sy, vz), rot=(0.0, ang - math.pi * 0.5, 0.0), bevel=0.02, mi=0)
    # Iron-studded heavy oak fortress gates swung open inside the vaulted passage
    for sx in (-2.26, 2.26):
        bm_box(bm, (0.24, 2.25, 4.10), (sx, -1.65, 2.05), bevel=0.02, mi=2)
        for rz in (0.9, 1.8, 2.7, 3.6):
            bm_box(bm, (0.28, 2.26, 0.12), (sx, -1.65, rz), bevel=0.01, mi=5)
            for ry in (-2.3, -1.65, -1.0):
                bm_sphere(bm, 0.055, (1.2, 1.0, 1.0), (sx - (0.14 if sx > 0 else -0.14), ry, rz), segs=6, rings=5, mi=4)
    # Crenellated Song rampart merlons (`垛口`) with stone coping
    for i in range(9):
        mx = -7.2 + i * 1.8
        for sy in (-3.25, 3.25):
            bm_box(bm, (1.06, 0.55, 1.12), (mx, sy, 6.96), bevel=0.025, mi=0)
            bm_box(bm, (1.14, 0.62, 0.12), (mx, sy, 7.56), bevel=0.015, mi=0)

    # Double-eave frontier watchtower (`居庸箭楼`) with arrow-slit shutters & perimeter dougong
    bm_box(bm, (11.6, 4.8, 3.0), (0, 0, 7.90), bevel=0.03, mi=0)
    bm_box(bm, (9.4, 3.8, 2.3), (0, 0, 10.65), bevel=0.03, mi=1)
    for sx in (-5.6, -3.36, -1.12, 1.12, 3.36, 5.6):
        for sy in (-2.65, 2.65):
            bm_cyl(bm, 0.18, 0.17, 3.05, (sx, sy, 7.95), segs=10, mi=1)
            bm_dougong_set(bm, (sx, sy, 9.34), yaw=0.0 if sy < 0 else math.pi, scale=0.76, mi_wood=1, mi_cap=4)
    for sx in (-3.6, -1.8, 0.0, 1.8, 3.6):
        for sy_s, sy_u in ((-2.44, -1.94), (2.44, 1.94)):
            bm_box(bm, (0.86, 0.24, 1.18), (sx, sy_s, 8.15), bevel=0.015, mi=2)
            bm_box(bm, (0.88, 0.28, 0.10), (sx, sy_s, 8.15), bevel=0.01, mi=5)
            bm_box(bm, (0.74, 0.22, 0.98), (sx, sy_u, 10.75), bevel=0.015, mi=2)
            bm_box(bm, (0.76, 0.26, 0.08), (sx, sy_u, 10.75), bevel=0.01, mi=5)
    for sx in (-4.4, -2.2, 0.0, 2.2, 4.4):
        for sy in (-2.08, 2.08):
            bm_dougong_set(bm, (sx, sy, 11.72), yaw=0.0 if sy < 0 else math.pi, scale=0.66, mi_wood=1, mi_cap=4)

    bm_curved_hip_roof(bm, cx=0.0, cy=0.0, z_eave=9.48, span_x=14.4, span_y=7.0, rise_z=1.22, ridge_ratio=0.62, curve_up=0.44, ribs_x=17, ribs_y=7, mi_tile=3, mi_ridge=4, mi_finial=4)
    bm_curved_hip_roof(bm, cx=0.0, cy=0.0, z_eave=11.92, span_x=11.8, span_y=5.8, rise_z=2.05, ridge_ratio=0.58, curve_up=0.50, ribs_x=15, ribs_y=6, mi_tile=3, mi_ridge=4, mi_finial=4)
    bm_plaque_mounted(bm, 0.0, -3.56, 5.45, 3.45, 1.20, mi_frame=1, mi_gilt=4, mi_plaque=6)
    finalize_and_export(bm, mats, "YanyunFortressGate", uv_scale=0.32, skip_uv_mi={6})

# ===========================================================================
# WAVE 3 (m71_wave3)
# ===========================================================================
elif ASSET_KEY == "m71_arab_dhow_ship":
    m_hull = make_pbr_mat("DhowTeakHull", "dhow_teak")
    m_trim = make_pbr_mat("DhowVermilionTrim", "vermilion_lacquer")
    m_sail = make_pbr_mat("DhowLateenSail", "dhow_canvas", double_sided=True)
    m_gilt = make_pbr_mat("DhowBrass", "patinated_gilt")
    m_hemp = make_pbr_mat("DhowRiggingHemp", "hemp_rigging")
    mats = [m_hull, m_trim, m_sail, m_gilt, m_hemp]

    # Multi-station curved clinker teak dhow hull (`大食蕃舶`, 13.2m along Y)
    dhow_stations = [
        (-6.15, 0.95, 1.38, 0.25, 1.72),
        (-4.60, 1.28, 1.56, 0.05, 1.48),
        (-2.00, 1.48, 1.62, 0.00, 1.36),
        (1.40, 1.44, 1.58, 0.00, 1.36),
        (3.80, 1.05, 1.30, 0.12, 1.46),
        (5.50, 0.42, 0.68, 0.45, 1.68),
        (6.85, 0.10, 0.16, 1.35, 2.02),
    ]
    drings = []
    for y_s, wb, wt, zb, zt in dhow_stations:
        drings.append([bm.verts.new(p) for p in ((-wb, y_s, zb), (wb, y_s, zb), (wt, y_s, zt), (-wt, y_s, zt))])
    for i in range(len(drings) - 1):
        r0, r1 = drings[i], drings[i + 1]
        for k in range(4):
            kn = (k + 1) % 4
            f = bm.faces.new((r0[k], r0[kn], r1[kn], r1[k]))
            f.material_index = 0
    bm.faces.new(tuple(reversed(drings[0]))).material_index = 0
    bm.faces.new(tuple(drings[-1])).material_index = 1

    # Carved gunwale bulwarks, stanchion ribs, elevated stern poop cabin & rudder
    for sx in (-1.56, 1.56):
        bm_box(bm, (0.16, 8.2, 0.42), (sx, -0.4, 1.56), bevel=0.015, mi=1)
        bm_box(bm, (0.18, 8.3, 0.09), (sx, -0.4, 1.80), bevel=0.01, mi=3)
        for ri in range(11):
            bm_box(bm, (0.10, 0.10, 0.48), (sx * 0.96, -4.0 + ri * 0.72, 1.52), bevel=0.008, mi=0)
    bm_box(bm, (2.70, 2.35, 1.08), (0.0, -4.95, 2.08), bevel=0.03, mi=1)
    bm_box(bm, (2.82, 2.48, 0.14), (0.0, -4.95, 2.66), bevel=0.02, mi=0)
    for sx in (-1.36, 1.36):
        for sy in (-5.6, -4.3):
            bm_torus(bm, 0.16, 0.032, (sx, sy, 2.15), rot=(0.0, math.pi * 0.5, 0.0), maj_segs=14, min_segs=6, mi=3)
    bm_palace_lantern(bm, (0.0, -6.22, 2.55), scale=1.0, mi_frame=3, mi_glow=3)
    # Cargo crates, spice barrels, stern rudder/tiller & coiled hemp anchor hawser on deck
    bm_box(bm, (0.14, 0.85, 1.45), (0.0, -6.32, 0.82), bevel=0.015, mi=0)  # Stern rudder blade
    bm_rod(bm, (0.0, -6.22, 1.54), (0.0, -4.65, 2.86), 0.055, 0.045, segs=8, mi=1)  # Tiller bar
    for sy in (-2.0, -0.5, 1.1):
        bm_box(bm, (1.45, 0.96, 0.64), (0.0, sy, 1.68), bevel=0.02, mi=4)
        bm_cyl(bm, 0.24, 0.24, 0.62, (-0.98, sy, 1.66), segs=14, mi=0)
        bm_torus(bm, 0.25, 0.022, (-0.98, sy, 1.82), maj_segs=14, min_segs=6, mi=3)
        bm_torus(bm, 0.25, 0.022, (-0.98, sy, 1.50), maj_segs=14, min_segs=6, mi=3)
        bm_cyl(bm, 0.22, 0.22, 0.56, (0.98, sy, 1.63), segs=12, mi=0)
        bm_torus(bm, 0.23, 0.020, (0.98, sy, 1.78), maj_segs=12, min_segs=6, mi=3)
    # Coiled anchor rope + forged brass mooring anchor at bow
    for rz in (1.44, 1.54, 1.64):
        bm_torus(bm, 0.34 - (rz - 1.44) * 0.4, 0.052, (0.76, 2.65, rz), maj_segs=16, min_segs=8, mi=4)
    bm_chain_run(bm, (0.0, 4.95, 1.60), (0.0, 3.85, 1.42), link_r=0.055, wire_r=0.018, mi=3)
    # Poop-deck stern sun-awning frame & brass railing posts
    for sx in (-1.28, 1.28):
        for sy in (-5.95, -4.05):
            bm_cyl(bm, 0.045, 0.042, 0.92, (sx, sy, 3.12), segs=8, mi=1)
            bm_sphere(bm, 0.065, (1.0, 1.0, 1.2), (sx, sy, 3.60), segs=8, rings=6, mi=3)
    bm_box(bm, (2.68, 2.04, 0.08), (0.0, -5.00, 3.58), bevel=0.01, mi=2)

    # Raked teak mainmast, exact-attached standing hemp shrouds, masthead sheave & lateen yard spar (`斜桁`)
    mast_xform = Matrix.Translation((0.0, 0.6, 5.58)) @ Euler((0.10, 0.0, 0.0), "XYZ").to_matrix().to_4x4()
    mast_head = mast_xform @ Vector((0.0, 0.0, 3.75))
    mast_cap = mast_xform @ Vector((0.0, 0.0, 4.25))
    bm_cyl(bm, 0.20, 0.12, 8.85, (0, 0.6, 5.58), segs=16, rot=(0.10, 0, 0), mi=0)
    bm_torus(bm, 0.22, 0.045, mast_head, rot=(0.10, 0, 0), maj_segs=16, min_segs=8, mi=3)
    bm_cyl(bm, 0.28, 0.24, 0.22, mast_cap, rot=(0.10, 0, 0), segs=12, mi=1)
    bm_cyl(bm, 0.105, 0.075, 10.6, (0.28, 0.4, 6.45), segs=14, rot=(0.92, 0, 0), mi=0)
    # Lashing rope collars along the diagonal lateen yard spar
    yard_xform = Matrix.Translation((0.28, 0.4, 6.45)) @ Euler((0.92, 0.0, 0.0), "XYZ").to_matrix().to_4x4()
    for yl in (-4.2, -2.8, -1.4, 0.0, 1.4, 2.8, 4.2):
        bm_torus(bm, 0.115, 0.024, yard_xform @ Vector((0.0, 0.0, yl)), rot=(0.92, 0, 0), maj_segs=12, min_segs=6, mi=4)
    for sx in (-1.48, 1.48):
        for sy in (-1.2, 0.4, 1.8):
            bm_rod(bm, (sx, sy, 1.72), mast_head, 0.022, 0.020, segs=6, mi=4)
    bm_rod(bm, (0.0, 6.45, 1.95), mast_cap, 0.028, 0.024, segs=6, mi=4)
    bm_rod(bm, (0.0, -4.8, 2.66), mast_head, 0.026, 0.022, segs=6, mi=4)

    # High-res wind-billowed lateen sail (`16 x 12` quad grid with stitched bolt-ropes)
    nu, nv = 16, 12
    sverts = []
    for iv in range(nv + 1):
        fv = iv / float(nv)
        row = []
        for iu in range(nu + 1):
            fu = iu / float(nu)
            y_luff = 4.2 - fv * 6.8
            z_luff = 2.6 + fv * 7.4
            y_leech = -3.8 + fv * 1.2
            z_leech = 2.4 + fv * 7.6
            py = y_luff * (1.0 - fu) + y_leech * fu
            pz = z_luff * (1.0 - fu) + z_leech * fu
            belly = 0.78 * math.sin(fu * math.pi) * math.sin((0.15 + 0.85 * fv) * math.pi)
            row.append(bm.verts.new((0.34 + belly, py, pz)))
        sverts.append(row)
    uv_layer = bm.loops.layers.uv.verify()
    for iv in range(nv):
        for iu in range(nu):
            f = bm.faces.new((sverts[iv][iu], sverts[iv][iu + 1], sverts[iv + 1][iu + 1], sverts[iv + 1][iu]))
            f.material_index = 2
            f.smooth = True
            for loop, uv in zip(f.loops, ((iu / nu, iv / nv), ((iu + 1) / nu, iv / nv), ((iu + 1) / nu, (iv + 1) / nv), (iu / nu, (iv + 1) / nv))):
                loop[uv_layer].uv = uv
    finalize_and_export(bm, mats, "ArabDhowShip", uv_scale=0.52, skip_uv_mi={2})

elif ASSET_KEY == "m71_fanfang_bazaar_hall":
    m_plaster = make_pbr_mat("FanfangPlaster", "shu_plaster")
    m_stone = make_pbr_mat("FanfangPlinth", "yanyun_ashlar")
    m_teak = make_pbr_mat("FanfangTeak", "dhow_teak")
    m_tile = make_pbr_mat("FanfangTurquoiseRoof", "turquoise_roof_tile", double_sided=True)
    m_gilt = make_pbr_mat("FanfangGilt", "patinated_gilt")
    m_paper = make_pbr_mat("FanfangLanternGlow", "lattice_paper", emission=(1.0, 0.80, 0.44), emission_strength=0.40)
    m_plaque = make_pbr_mat("FanfangPlaque", "plaque_fanfang", double_sided=True)
    mats = [m_plaster, m_stone, m_teak, m_tile, m_gilt, m_paper, m_plaque]

    # Stepped granite quay terrace + broad stairs + carved corner plinths
    bm_box(bm, (14.6, 9.2, 0.46), (0, 0, 0.23), bevel=0.04, mi=1)
    bm_box(bm, (14.2, 8.8, 0.40), (0, 0, 0.66), bevel=0.03, mi=1)
    for st in range(4):
        bm_box(bm, (4.8, 0.46, 0.20 + st * 0.20), (0, -5.35 + st * 0.42, (0.20 + st * 0.20) * 0.5), bevel=0.02, mi=1)

    bm_box(bm, (12.2, 7.0, 3.65), (0, 0, 2.68), bevel=0.03, mi=0)
    bm_box(bm, (9.4, 5.2, 2.45), (0, 0, 6.15), bevel=0.03, mi=0)

    # 5-bay Song-Persian arched colonnade (`马蹄拱廊`) with capitals, arches & dougong
    col_xs = (-6.0, -3.6, -1.2, 1.2, 3.6, 6.0)
    for sy in (-3.95, 3.95):
        for sx in col_xs:
            bm_cyl(bm, 0.28, 0.24, 0.24, (sx, sy, 0.98), segs=12, mi=1)
            bm_cyl(bm, 0.20, 0.18, 3.55, (sx, sy, 2.84), segs=12, mi=2)
            bm_box(bm, (0.52, 0.52, 0.26), (sx, sy, 4.55), bevel=0.02, mi=1)
            bm_dougong_set(bm, (sx, sy, 4.62), yaw=0.0 if sy < 0 else math.pi, scale=0.76, mi_wood=2, mi_cap=4)
        for bi in range(len(col_xs) - 1):
            mx = 0.5 * (col_xs[bi] + col_xs[bi + 1])
            for ak in range(9):
                a = math.pi * (ak / 8.0)
                bm_box(bm, (0.42, 0.28, 0.28), (mx + math.cos(a) * 1.12, sy, 3.82 + math.sin(a) * 0.72), rot=(0, a - math.pi * 0.5, 0), bevel=0.015, mi=0)

    # Arched bazaar portal + glowing lattice spice-shop windows + hanging lanterns
    bm_box(bm, (2.40, 0.24, 2.78), (0, -3.52, 2.25), bevel=0.02, mi=2)
    bm_box(bm, (0.14, 0.30, 2.62), (0, -3.58, 2.20), bevel=0.01, mi=4)
    for wx in (-3.8, 3.8):
        for wy in (-3.52, 3.52):
            bm_lattice_window(bm, (wx, wy, 2.55), 2.25, 1.82, 0.18, cols=5, rows=4, mi_frame=2, mi_paper=5)
    for ux in (-2.6, 0.0, 2.6):
        for uy in (-2.62, 2.62):
            bm_lattice_window(bm, (ux, uy, 6.08), 1.65, 1.32, 0.18, cols=4, rows=3, mi_frame=2, mi_paper=5)
    for lx in (-4.8, -2.4, 2.4, 4.8):
        bm_palace_lantern(bm, (lx, -4.15, 3.68), scale=1.08, mi_frame=4, mi_glow=5)

    # Double-eave Lingnan turquoise-glazed concave hip roofs
    bm_curved_hip_roof(bm, cx=0.0, cy=0.0, z_eave=4.68, span_x=15.6, span_y=10.2, rise_z=1.32, ridge_ratio=0.58, curve_up=0.45, ribs_x=17, ribs_y=9, mi_tile=3, mi_ridge=4, mi_finial=4)
    bm_curved_hip_roof(bm, cx=0.0, cy=0.0, z_eave=7.42, span_x=11.8, span_y=7.6, rise_z=2.00, ridge_ratio=0.56, curve_up=0.50, ribs_x=15, ribs_y=8, mi_tile=3, mi_ridge=4, mi_finial=4)
    bm_plaque_mounted(bm, 0.0, -4.18, 4.18, 3.45, 1.20, mi_frame=2, mi_gilt=4, mi_plaque=6)
    finalize_and_export(bm, mats, "FanfangBazaarHall", uv_scale=0.35, skip_uv_mi={6})

elif ASSET_KEY == "m71_guangzhou_guangta":
    m_plaster = make_pbr_mat("GuangtaPlaster", "shu_plaster")
    m_stone = make_pbr_mat("GuangtaBaseStone", "yanyun_ashlar")
    m_teak = make_pbr_mat("GuangtaTeakDoor", "dhow_teak")
    m_gilt = make_pbr_mat("GuangtaFinialGilt", "patinated_gilt")
    m_glow = make_pbr_mat("GuangtaBeaconGlow", "lattice_paper", emission=(1.0, 0.78, 0.40), emission_strength=1.50)
    mats = [m_plaster, m_stone, m_teak, m_gilt, m_glow]

    # Stepped stone octagonal plinth + south entry stair + horseshoe-arched teak portal
    bm_cyl(bm, 4.10, 3.92, 0.65, (0, 0, 0.325), segs=12, mi=1, smooth=False)
    bm_cyl(bm, 3.82, 3.62, 0.72, (0, 0, 1.01), segs=12, mi=1, smooth=False)
    for st in range(4):
        bm_box(bm, (2.6, 0.38, 0.28 + st * 0.26), (0, -4.05 + st * 0.32, (0.28 + st * 0.26) * 0.5), bevel=0.02, mi=1)
    # 32-segment lathe-revolved tapering cylindrical lime-plaster tower (`怀圣光塔`)
    tower_prof = [(3.40, 0.0), (3.32, 3.8), (3.18, 7.6), (3.00, 11.4), (2.78, 14.8)]
    bm_lathe(bm, tower_prof, (0, 0, 1.35), segs=32, mi=0)
    # Carved masonry stringcourse rings & spiralling recessed louvered window slits
    for rz, rad in ((4.8, 3.30), (9.4, 3.12), (13.8, 2.90)):
        bm_torus(bm, rad, 0.14, (0, 0, rz), maj_segs=32, min_segs=8, mi=1)
    for k in range(12):
        ang = k * (math.tau / 12.0)
        rz = 3.8 + (k % 4) * 2.85
        rad = 3.32 - (rz - 1.35) * (0.62 / 14.8)
        bm_box(bm, (0.56, 0.38, 1.24), (math.cos(ang) * rad, math.sin(ang) * rad, rz), rot=(0, 0, ang + math.pi * 0.5), bevel=0.02, mi=1)
        bm_lattice_window(bm, (math.cos(ang) * (rad + 0.04), math.sin(ang) * (rad + 0.04), rz), 0.38, 1.02, 0.16, yaw=ang + math.pi * 0.5, cols=2, rows=4, mi_frame=2, mi_paper=4)
    # South arched teakwood entry portal with stone voussoirs
    bm_box(bm, (2.72, 0.72, 3.45), (0, -3.28, 3.05), bevel=0.03, mi=1)
    bm_box(bm, (1.82, 0.42, 2.75), (0, -3.54, 2.82), bevel=0.02, mi=2)
    for k in range(9):
        a = math.pi * (k / 8.0)
        bm_box(bm, (0.34, 0.32, 0.32), (math.cos(a) * 1.02, -3.62, 3.85 + math.sin(a) * 0.85), rot=(0, a - math.pi * 0.5, 0), bevel=0.015, mi=1)

    # Corbeled observation gallery brackets + 16-crenellation parapet (`z = 16.0..17.9 m`)
    for k in range(16):
        ang = k * (math.tau / 16.0)
        bm_box(bm, (0.32, 0.72, 0.45), (math.cos(ang) * 2.94, math.sin(ang) * 2.94, 16.22), rot=(0, 0, ang + math.pi * 0.5), bevel=0.02, mi=1)
    bm_lathe(bm, [(2.76, 0.0), (3.32, 0.55), (3.32, 1.25), (3.18, 1.25)], (0, 0, 16.22), segs=32, mi=0)
    for k in range(16):
        ang = k * (math.tau / 16.0)
        bm_box(bm, (0.46, 0.32, 0.58), (math.cos(ang) * 3.16, math.sin(ang) * 3.16, 17.72), rot=(0, 0, ang + math.pi * 0.5), bevel=0.02, mi=0)
        bm_sphere(bm, 0.14, (1.0, 1.0, 1.3), (math.cos(ang) * 3.16, math.sin(ang) * 3.16, 18.08), segs=8, rings=6, mi=3)

    # Upper slender beacon lighthouse turret (`笔尖小塔`) + colonnaded lantern + gilt finial!
    bm_lathe(bm, [(1.48, 0.0), (1.26, 2.75), (1.36, 2.95)], (0, 0, 17.45), segs=24, mi=0)
    bm_cyl(bm, 1.05, 1.05, 0.92, (0, 0, 20.68), segs=20, mi=4)
    for k in range(8):
        a = k * (math.tau / 8.0)
        bm_cyl(bm, 0.09, 0.085, 0.96, (math.cos(a) * 1.18, math.sin(a) * 1.18, 20.68), segs=8, mi=3)
    bm_lathe(bm, [(1.30, 0.0), (0.85, 0.45), (0.36, 0.90), (0.28, 1.15), (0.34, 1.35), (0.05, 1.80)], (0, 0, 21.12), segs=24, mi=3)
    finalize_and_export(bm, mats, "GuangzhouGuangta", uv_scale=0.34)

elif ASSET_KEY == "m71_taishan_fengshan_altar":
    m_stone = make_pbr_mat("FengshanGranite", "westlake_granite")
    m_marble = make_pbr_mat("FengshanMarble", "yangzhou_marble")
    m_wood = make_pbr_mat("FengshanFrame", "vermilion_lacquer")
    m_gilt = make_pbr_mat("FengshanBronzeGilt", "patinated_gilt")
    m_ember = make_pbr_mat("FengshanIncenseEmber", "beacon_ember", emission=(1.0, 0.42, 0.12), emission_strength=1.55)
    m_plaque = make_pbr_mat("TaishanPlaque", "plaque_taishan", double_sided=True)
    mats = [m_stone, m_marble, m_wood, m_gilt, m_ember, m_plaque]

    # Two-tier square ceremonial stone altar terrace + 4 real stepped cardinal staircases
    bm_box(bm, (10.5, 10.5, 0.85), (0, 0, 0.425), bevel=0.05, mi=0)
    bm_box(bm, (7.9, 7.9, 0.80), (0, 0, 1.25), bevel=0.04, mi=1)
    for dir_x, dir_y in ((0, -1), (0, 1), (-1, 0), (1, 0)):
        for st in range(4):
            off = 6.10 - st * 0.34
            h_st = 0.22 + st * 0.20
            sz = (2.8, 0.36, h_st) if dir_x == 0 else (0.36, 2.8, h_st)
            bm_box(bm, sz, (dir_x * off, dir_y * off, h_st * 0.5), bevel=0.02, mi=0)
        # Flanking carved stair cheek walls
        for side in (-1.52, 1.52):
            cx_w = side if dir_x == 0 else dir_x * 5.65
            cy_w = dir_y * 5.65 if dir_x == 0 else side
            sz = (0.24, 1.50, 0.72) if dir_x == 0 else (1.50, 0.24, 0.72)
            bm_box(bm, sz, (cx_w, cy_w, 0.40), bevel=0.02, mi=1)

    # Carved white-marble balustrade panels & 16 lotus-capped `望柱` posts around upper terrace
    post_coords = [-3.72, -1.86, 1.86, 3.72]
    for px in post_coords:
        for py in (-3.72, 3.72):
            bm_box(bm, (0.34, 0.34, 1.18), (px, py, 2.22), bevel=0.02, mi=1)
            bm_sphere(bm, 0.19, (1.0, 1.0, 1.28), (px, py, 2.92), segs=12, rings=8, mi=3)
    for py in (-1.86, 1.86):
        for px in (-3.72, 3.72):
            bm_box(bm, (0.34, 0.34, 1.18), (px, py, 2.22), bevel=0.02, mi=1)
            bm_sphere(bm, 0.19, (1.0, 1.0, 1.28), (px, py, 2.92), segs=12, rings=8, mi=3)
    for seg_c in (-2.79, 2.79):
        for edge in (-3.72, 3.72):
            bm_box(bm, (1.65, 0.16, 0.76), (seg_c, edge, 2.06), bevel=0.02, mi=1)
            bm_box(bm, (0.16, 1.65, 0.76), (edge, seg_c, 2.06), bevel=0.02, mi=1)

    # Central monumental Imperial Fengshan Stone Stele (`大宋封禅石碑`) + coiled-dragon capstone (`螭首`)
    bm_box(bm, (3.45, 2.20, 0.52), (0, 0, 1.91), bevel=0.04, mi=0)
    bm_box(bm, (2.95, 1.75, 0.65), (0, 0, 2.48), bevel=0.03, mi=0)
    bm_frustum(bm, 2.38, 0.90, 2.18, 0.80, 4.65, (0, 0, 5.12), mi=1)
    # Sculpted coiled-dragon relief capstone (`螭首碑额`)
    bm_frustum(bm, 2.78, 1.24, 2.24, 0.98, 1.05, (0, 0, 7.96), mi=0)
    for sx in (-0.85, 0.85):
        bm_torus(bm, 0.42, 0.14, (sx, 0.0, 7.98), rot=(math.pi * 0.5, 0.0, 0.0), maj_segs=16, min_segs=8, mi=0)
    bm_lathe(bm, [(0.36, 0.0), (0.42, 0.22), (0.28, 0.48), (0.06, 0.70)], (0, 0, 8.44), segs=16, mi=3)
    bm_plaque_mounted(bm, 0.0, -0.48, 5.35, 2.08, 0.92, mi_frame=2, mi_gilt=3, mi_plaque=5)

    # Twin lathe-revolved ritual bronze tripod incense *ding* censers (`青铜封禅礼鼎`)
    for sx in (-2.55, 2.55):
        bm_bronze_ding(bm, (sx, -2.05, 1.65), scale=1.12, mi_bronze=3, mi_ember=4)
    finalize_and_export(bm, mats, "TaishanFengshanAltar", uv_scale=0.38, skip_uv_mi={5})

elif ASSET_KEY == "m71_taishan_nantianmen":
    m_stone = make_pbr_mat("TaishanAshlar", "westlake_granite")
    m_wood = make_pbr_mat("TaishanVermilion", "vermilion_lacquer")
    m_tile = make_pbr_mat("TaishanImperialTile", "imperial_amber_tile", double_sided=True)
    m_gilt = make_pbr_mat("TaishanGilt", "patinated_gilt")
    m_paper = make_pbr_mat("TaishanLatticeGlow", "lattice_paper", emission=(1.0, 0.78, 0.42), emission_strength=0.45)
    m_marble = make_pbr_mat("TaishanMarbleRail", "yangzhou_marble")
    m_plaque = make_pbr_mat("NantianmenPlaque", "plaque_nantianmen", double_sided=True)
    mats = [m_stone, m_wood, m_tile, m_gilt, m_paper, m_marble, m_plaque]

    # Twin battered Mount Tai granite piers flanking clear 4.4 m vaulted sky-gate arch (`南天门`)
    bm_frustum(bm, 5.5, 7.2, 5.0, 6.6, 6.2, (-4.95, 0, 3.1), mi=0)
    bm_frustum(bm, 5.5, 7.2, 5.0, 6.6, 6.2, (4.95, 0, 3.1), mi=0)
    bm_box(bm, (5.2, 6.6, 1.9), (0, 0, 5.25), bevel=0.04, mi=0)
    for sy in (-3.32, 3.32):
        for k in range(11):
            ang = math.pi * (k / 10.0)
            bm_box(bm, (0.54, 0.36, 0.52), (math.cos(ang) * 2.22, sy, 2.25 + math.sin(ang) * 2.15), rot=(0.0, ang - math.pi * 0.5, 0.0), bevel=0.02, mi=0)

    # Carved white-marble balustrade & lotus `望柱` posts along gatehouse deck (`z = 6.2..7.2 m`)
    for sy in (-3.12, 3.12):
        bm_box(bm, (14.4, 0.24, 0.76), (0, sy, 6.58), bevel=0.02, mi=5)
        for px in (-7.0, -4.6, -2.3, 0.0, 2.3, 4.6, 7.0):
            bm_box(bm, (0.32, 0.34, 1.05), (px, sy, 6.72), bevel=0.02, mi=5)
            bm_sphere(bm, 0.16, (1.0, 1.0, 1.28), (px, sy, 7.36), segs=10, rings=8, mi=3)

    # Imperial double-eave Daoist gatehouse (`摩空阁`) in vermilion cedar & imperial yellow-amber glazed tiles
    bm_box(bm, (10.8, 4.6, 2.85), (0, 0, 7.62), bevel=0.03, mi=1)
    bm_box(bm, (8.6, 3.6, 2.25), (0, 0, 10.35), bevel=0.03, mi=1)
    for sx in (-5.2, -3.12, -1.04, 1.04, 3.12, 5.2):
        for sy in (-2.55, 2.55):
            bm_cyl(bm, 0.24, 0.20, 0.22, (sx, sy, 6.32), segs=10, mi=5)
            bm_cyl(bm, 0.17, 0.16, 2.88, (sx, sy, 7.72), segs=10, mi=1)
            bm_dougong_set(bm, (sx, sy, 9.02), yaw=0.0 if sy < 0 else math.pi, scale=0.74, mi_wood=1, mi_cap=3)
    for sx in (-4.1, -2.05, 0.0, 2.05, 4.1):
        for sy in (-1.95, 1.95):
            bm_dougong_set(bm, (sx, sy, 11.42), yaw=0.0 if sy < 0 else math.pi, scale=0.64, mi_wood=1, mi_cap=3)
    for sx in (-2.8, 0.0, 2.8):
        for sy_l, sy_u in ((-2.34, -1.84), (2.34, 1.84)):
            bm_lattice_window(bm, (sx, sy_l, 7.75), 1.56, 1.62, 0.20, cols=4, rows=4, mi_frame=3, mi_paper=4)
            bm_lattice_window(bm, (sx, sy_u, 10.38), 1.32, 1.24, 0.18, cols=4, rows=3, mi_frame=3, mi_paper=4)
    for lx in (-4.1, 4.1):
        bm_palace_lantern(bm, (lx, -2.72, 8.28), scale=1.05, mi_frame=3, mi_glow=4)

    bm_curved_hip_roof(bm, cx=0.0, cy=0.0, z_eave=9.15, span_x=13.8, span_y=6.8, rise_z=1.22, ridge_ratio=0.60, curve_up=0.45, ribs_x=17, ribs_y=7, mi_tile=2, mi_ridge=3, mi_finial=3)
    bm_curved_hip_roof(bm, cx=0.0, cy=0.0, z_eave=11.55, span_x=11.2, span_y=5.6, rise_z=2.05, ridge_ratio=0.58, curve_up=0.50, ribs_x=15, ribs_y=6, mi_tile=2, mi_ridge=3, mi_finial=3)
    bm_plaque_mounted(bm, 0.0, -3.42, 5.32, 3.05, 1.18, mi_frame=1, mi_gilt=3, mi_plaque=6)
    finalize_and_export(bm, mats, "TaishanNantianmen", uv_scale=0.34, skip_uv_mi={6})

# ===========================================================================
# WAVE 4 (m91_wave4_frontiers)
# ===========================================================================
elif ASSET_KEY == "m91_jianmen_cliff_beacon_braziers":
    m_stone = make_pbr_mat("HunanBluestone", "yanyun_ashlar")
    m_oak = make_pbr_mat("ShuMountainOak", "seasoned_oak")
    m_iron = make_pbr_mat("ForgedRiverIron", "forged_iron")
    m_bronze = make_pbr_mat("PatinatedBronze", "patinated_gilt")
    m_ember = make_pbr_mat("BeaconEmbers", "beacon_ember", emission=(1.0, 0.38, 0.09), emission_strength=2.4)
    mats = [m_stone, m_oak, m_iron, m_bronze, m_ember]

    # Stepped chamfered cliff bastion plinth with corner quoins & stone post shoes
    bm_box(bm, (2.16, 2.16, 0.44), (0, 0, 0.22), bevel=0.03, mi=0)
    bm_box(bm, (1.82, 1.82, 0.44), (0, 0, 0.66), bevel=0.025, mi=0)
    bm_box(bm, (1.92, 1.92, 0.16), (0, 0, 0.96), bevel=0.02, mi=0)

    # 4 Bolted mountain-oak corner legs + iron anchor collars + rivets + diagonal X-bracing + ladder
    for sx in (-0.64, 0.64):
        for sy in (-0.64, 0.64):
            bm_box(bm, (0.28, 0.28, 0.14), (sx, sy, 1.08), bevel=0.015, mi=0)
            bm_box(bm, (0.18, 0.18, 1.94), (sx, sy, 2.02), bevel=0.015, mi=1)
            for sz in (1.35, 2.15, 2.72):
                bm_box(bm, (0.23, 0.23, 0.11), (sx, sy, sz), bevel=0.01, mi=2)
                bm_sphere(bm, 0.025, (1.0, 1.0, 1.0), (sx * 1.18, sy * 1.18, sz), segs=6, rings=5, mi=3)
    for hz in (1.58, 2.38, 2.94):
        for sy in (-0.64, 0.64):
            bm_box(bm, (1.46, 0.14, 0.14), (0, sy, hz), bevel=0.012, mi=1)
        for sx in (-0.64, 0.64):
            bm_box(bm, (0.14, 1.46, 0.14), (sx, 0, hz), bevel=0.012, mi=1)
    # Diagonal structural X-braces on East & West faces
    for sx in (-0.64, 0.64):
        bm_rod(bm, (sx, -0.60, 1.60), (sx, 0.60, 2.36), 0.045, 0.045, segs=8, mi=1)
        bm_rod(bm, (sx, 0.60, 1.60), (sx, -0.60, 2.36), 0.045, 0.045, segs=8, mi=1)
    # Access ladder rungs along North face (+Y)
    for lx in (-0.24, 0.24):
        bm_rod(bm, (lx, 0.72, 1.04), (lx, 0.66, 2.96), 0.030, 0.030, segs=8, mi=1)
    for ri in range(6):
        bm_rod(bm, (-0.24, 0.70, 1.24 + ri * 0.30), (0.24, 0.70, 1.24 + ri * 0.30), 0.022, 0.022, segs=6, mi=1)

    # Lathe-revolved bronze alarm bell with raised bosses & interlocking hanging chain inside bay!
    bm_chain_run(bm, (0.0, 0.0, 2.90), (0.0, 0.0, 2.46), link_r=0.042, wire_r=0.014, mi=2)
    bell_prof = [(0.34, 0.0), (0.31, 0.07), (0.25, 0.18), (0.22, 0.36), (0.18, 0.46), (0.06, 0.50)]
    bm_lathe(bm, bell_prof, (0, 0, 1.98), segs=24, mi=3)
    bm_torus(bm, 0.33, 0.030, (0, 0, 2.00), maj_segs=20, min_segs=8, mi=3)
    for row_z, rr in ((2.18, 0.25), (2.30, 0.23)):
        for k in range(10):
            a = k * (math.tau / 10.0)
            bm_sphere(bm, 0.022, (1.0, 1.0, 1.0), (math.cos(a) * rr, math.sin(a) * rr, row_z), segs=6, rings=5, mi=3)

    # Upper stone hearth slab + lathe-revolved iron wolf-smoke cauldron + 12-rib fire cage + embers
    bm_box(bm, (1.60, 1.60, 0.15), (0, 0, 3.04), bevel=0.02, mi=0)
    brazier_prof = [(0.42, 0.0), (0.58, 0.10), (0.66, 0.28), (0.68, 0.36), (0.60, 0.36), (0.48, 0.16)]
    bm_lathe(bm, brazier_prof, (0, 0, 3.11), segs=24, mi=2)
    bm_torus(bm, 0.65, 0.045, (0, 0, 3.46), maj_segs=24, min_segs=8, mi=2)
    bm_torus(bm, 0.67, 0.036, (0, 0, 3.74), maj_segs=24, min_segs=8, mi=2)
    for k in range(12):
        a = k * (math.tau / 12.0)
        bm_box(bm, (0.045, 0.045, 0.46), (math.cos(a) * 0.62, math.sin(a) * 0.62, 3.55), rot=(0, 0, a), bevel=0.005, mi=2)
    bm_sphere(bm, 0.56, (1.0, 1.0, 0.54), (0, 0, 3.44), segs=18, rings=10, mi=4)
    finalize_and_export(bm, mats, "JianmenCliffBeacon", uv_scale=0.65)

elif ASSET_KEY == "m91_yuelu_academy_stele_arch":
    m_stone = make_pbr_mat("HunanBluestone", "westlake_granite")
    m_tile = make_pbr_mat("CeladonRoofTile", "celadon_roof_tile", double_sided=True)
    m_oak = make_pbr_mat("ShuMountainOak", "seasoned_oak")
    m_bronze = make_pbr_mat("PatinatedBronze", "patinated_gilt")
    m_paper = make_pbr_mat("AcademyLanternGlow", "lattice_paper", emission=(1.0, 0.80, 0.44), emission_strength=0.85)
    m_plaque = make_pbr_mat("CinnabarPlaque", "plaque_yuelu", double_sided=True)
    mats = [m_stone, m_tile, m_oak, m_bronze, m_paper, m_plaque]

    # Twin stepped Xumizuo bluestone piers + 4 sculpted `抱鼓石` drum-buttresses + octagonal columns
    for sx in (-1.55, 1.55):
        bm_box(bm, (1.16, 1.16, 0.30), (sx, 0.0, 0.15), bevel=0.025, mi=0)
        bm_box(bm, (0.90, 0.90, 0.24), (sx, 0.0, 0.42), bevel=0.02, mi=0)
        bm_lathe(bm, [(0.38, 0.0), (0.35, 0.14), (0.30, 0.26), (0.26, 0.34)], (sx, 0.0, 0.54), segs=18, mi=0)
        bm_baogushi(bm, (sx, -0.44, 0.12), yaw=0.0, scale=0.92, mi_stone=0)
        bm_baogushi(bm, (sx, 0.44, 0.12), yaw=math.pi, scale=0.92, mi_stone=0)
        bm_cyl(bm, 0.23, 0.20, 3.08, (sx, 0.0, 2.38), segs=8, mi=0, smooth=False)
        bm_torus(bm, 0.24, 0.036, (sx, 0.0, 3.72), maj_segs=18, min_segs=8, mi=3)
        bm_torus(bm, 0.25, 0.030, (sx, 0.0, 1.02), maj_segs=18, min_segs=8, mi=3)

    # Carved stone architrave lintels (`额枋`), openwork carved timber lattice frieze & 5 dougong sets!
    bm_box(bm, (4.12, 0.38, 0.28), (0.0, 0.0, 3.42), bevel=0.02, mi=0)
    bm_box(bm, (4.38, 0.44, 0.28), (0.0, 0.0, 4.08), bevel=0.02, mi=0)
    for lx in (-1.22, -0.98, 0.98, 1.22):
        bm_box(bm, (0.07, 0.20, 0.42), (lx, 0.0, 3.75), bevel=0.008, mi=2)
    for lz in (3.62, 3.88):
        bm_box(bm, (3.20, 0.18, 0.07), (0.0, 0.0, lz), bevel=0.008, mi=2)
    for bx in (-1.55, -0.78, 0.0, 0.78, 1.55):
        bm_dougong_set(bm, (bx, 0.0, 4.22), yaw=0.0, scale=0.68, mi_wood=2, mi_cap=3)
        bm_dougong_set(bm, (bx, 0.0, 4.22), yaw=math.pi, scale=0.68, mi_wood=2, mi_cap=3)

    # Double-faced Emperor Zhenzong imperial plaque (`岳麓书院`) + side hanging scholar lanterns
    bm_plaque_mounted(bm, 0.0, 0.0, 3.75, 1.48, 0.56, mi_frame=2, mi_gilt=3, mi_plaque=5, double_face=True)
    for lx in (-2.05, 2.05):
        bm_palace_lantern(bm, (lx, 0.0, 2.98), scale=0.88, mi_frame=3, mi_glow=4)

    # Concave upturned celadon-glazed Song paifang roof with 3D tile ribs, wadang & bronze finials!
    bm_curved_gable_roof(
        bm, cx=0.0, cy=0.0, z_eave=4.44, span_x=4.60, span_y=1.44, rise_z=0.58,
        curve_up=0.22, tile_ribs=15, mi_tile=1, mi_ridge=3, mi_finial=3, add_finials=True,
    )
    bm_lathe(bm, [(0.11, 0.0), (0.14, 0.08), (0.08, 0.18), (0.03, 0.28)], (0.0, 0.0, 5.06), segs=14, mi=3)
    finalize_and_export(bm, mats, "YueluAcademySteleArch", uv_scale=0.55, skip_uv_mi={5})

else:
    raise ValueError(f"Unknown ASSET_KEY: {ASSET_KEY}")
'''


def bake_one_glb(
    blender_exe: str,
    worker_script: Path,
    filename: str,
    baseline: dict[str, Any],
    *,
    render_preview: bool = False,
) -> dict[str, Any]:
    out_glb = REPO_ROOT / baseline["rel_path"]
    target_w, target_h, target_d = baseline["bounds_m"]
    preview_png = str(PREVIEW_DIR / f"{Path(filename).stem}_preview.png") if render_preview else ""
    t0 = time.perf_counter()
    env = os.environ.copy()
    env["TMP"] = str(TEX_CACHE_DIR)
    env["TEMP"] = str(TEX_CACHE_DIR)
    cmd = [
        blender_exe,
        "--background",
        "--factory-startup",
        "--python-exit-code",
        "1",
        "--python",
        str(worker_script),
        "--",
        baseline["asset_key"],
        str(out_glb),
        str(TEX_CACHE_DIR),
        f"{target_w:.4f}",
        f"{target_h:.4f}",
        f"{target_d:.4f}",
        preview_png,
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace", env=env)
    if proc.returncode != 0 or not out_glb.exists():
        raise RuntimeError(f"Blender M107 bake failed for {filename}:\n{proc.stdout[-1500:]}\n{proc.stderr[-1500:]}")
    info = inspect_glb(out_glb)
    ok, errs, parity = validate_glb_upgrade(
        info,
        baseline,
        min_density_mult=3.0,
        min_tris=4000,
        min_materials=5,
        max_aabb_rel_err=0.05,
        max_ground_err_m=0.02,
    )
    info["elapsed_s"] = round(time.perf_counter() - t0, 2)
    info["before"] = baseline
    info["parity"] = parity
    info["valid"] = ok
    info["errors"] = errs
    if preview_png:
        info["preview_png"] = preview_png
    return info


def audit_all_wave1_4_glbs() -> list[dict[str, Any]]:
    """Inspect and validate all 16 upgraded Wave 1-4 landmark GLBs currently on disk."""
    results: list[dict[str, Any]] = []
    for filename, baseline in sorted(WAVE1_4_BEFORE_BASELINE.items()):
        glb_path = REPO_ROOT / baseline["rel_path"]
        info = inspect_glb(glb_path)
        ok, errs, parity = validate_glb_upgrade(
            info,
            baseline,
            min_density_mult=3.0,
            min_tris=4000,
            min_materials=5,
            max_aabb_rel_err=0.05,
            max_ground_err_m=0.02,
        )
        info["before"] = baseline
        info["parity"] = parity
        info["valid"] = ok
        info["errors"] = errs
        results.append(info)
    return results


def upgrade_all_wave1_4_glbs(*, render_previews: bool = False, only: set[str] | None = None) -> list[dict[str, Any]]:
    """Upgrade Wave 1-4 landmark GLBs in parallel via Blender 5.3.0 and validate every asset."""
    blender_exe = find_blender()
    if blender_exe is None:
        raise FileNotFoundError("Blender 5.3 executable not found on E:/H:/PATH")
    TEX_CACHE_DIR.mkdir(parents=True, exist_ok=True)
    generate_m107_pbr_kit(TEX_CACHE_DIR)

    items = [
        (fn, base)
        for fn, base in sorted(WAVE1_4_BEFORE_BASELINE.items())
        if (only is None or fn in only or base["asset_key"] in only)
    ]
    with tempfile.TemporaryDirectory(dir=str(TEX_CACHE_DIR)) as td:
        worker_script = Path(td) / "m107_wave1_4_worker.py"
        worker_script.write_text(BLENDER_M107_WORKER, encoding="utf-8")
        with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
            futs = [
                pool.submit(
                    bake_one_glb,
                    blender_exe,
                    worker_script,
                    fn,
                    base,
                    render_preview=render_previews,
                )
                for fn, base in items
            ]
            results = [f.result() for f in futs]

    results.sort(key=lambda r: r["file"])
    return results


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="M107 Wave 1-4 Yingzao Fashi Hero GLB Upgrader & Auditor")
    parser.add_argument("--audit", "--verify-only", dest="audit_only", action="store_true", help="Inspect and validate existing Wave 1-4 GLBs without re-baking")
    parser.add_argument("--preview", action="store_true", help="Also render 640x480 studio preview PNGs to E:\\tmp\\jianghu\\m107_previews")
    parser.add_argument("--only", type=str, default="", help="Optional comma-separated filenames or asset_keys to bake")
    parser.add_argument("--json-out", type=str, default="", help="Optional path to dump JSON results")
    args = parser.parse_args(argv)

    t0 = time.perf_counter()
    only_set = {s.strip() for s in args.only.split(",") if s.strip()} if args.only else None
    if args.audit_only:
        results = audit_all_wave1_4_glbs()
    else:
        results = upgrade_all_wave1_4_glbs(render_previews=args.preview, only=only_set)

    all_ok = True
    tot_before = sum(r["before"]["tris"] for r in results)
    tot_after = sum(r["tris"] for r in results)
    mode_lbl = "AUDIT" if args.audit_only else "UPGRADE"
    print(
        f"[m107_wave1_4_upgrade] {mode_lbl} {len(results)} Wave 1-4 Landmark GLBs "
        f"({tot_before:,} -> {tot_after:,} tris, {tot_after / max(1, tot_before):.2f}x, {time.perf_counter() - t0:.2f}s):"
    )
    for r in results:
        b = r["before"]
        p = r["parity"]
        status = "PASS" if r["valid"] else "FAIL"
        if not r["valid"]:
            all_ok = False
        print(
            f"  [{status}] {r['file']:42s} "
            f"tris: {b['tris']:4d} -> {r['tris']:5d} ({p['density_mult']:5.2f}x) | "
            f"mats: {b['materials']}->{r['materials']} (MR={r['mr_textured_materials']}) | "
            f"AABB drift={p['max_rel_err'] * 100:4.2f}% | y_min={r['y_min_m']:.4f}m | "
            f"{r['bytes'] // 1024:4d} KiB"
        )
        for err in r["errors"]:
            print(f"         ERR: {err}")

    if args.json_out:
        out_p = Path(args.json_out)
        out_p.parent.mkdir(parents=True, exist_ok=True)
        out_p.write_text(json.dumps(results, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    return 0 if all_ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
