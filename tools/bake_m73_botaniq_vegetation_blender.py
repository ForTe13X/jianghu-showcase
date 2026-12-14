#!/usr/bin/env python3
"""
M73 Parallel Blender 5.3.0 Botaniq-Grade Northern Song Vegetation & Flora GLB Bakery
for 行者江湖 (Jianghu).

Bakes 6 museum-grade multi-stratum alpha-cutout PBR botanical hero GLBs (`rust/assets/models/m73_botaniq/`):
  1. m73_botaniq_weeping_willow.glb     — Jiangnan gnarled weeping willow (`江南垂柳`, H ~ 7.6 m)
  2. m73_botaniq_taishan_pine.glb       — Windswept S-curved Taishan greeting pine (`泰山迎客松`, H ~ 7.0 m)
  3. m73_botaniq_lingnan_banyan.glb     — Subtropical aerial-root Lingnan banyan (`岭南古榕`, H ~ 8.2 m)
  4. m73_botaniq_bamboo_grove.glb       — 11-culm segmented jade bamboo grove (`翠篁修竹丛`, H ~ 6.3 m)
  5. m73_botaniq_peony_shrub.glb        — Multi-petal Luoyang imperial peony shrub (`洛阳牡丹丛`, H ~ 1.25 m)
  6. m73_botaniq_lotus_reed_cluster.glb — Riparian cattail reeds & blooming lotus (`碧水荷花芦苇`, H ~ 1.85 m)

Features genuine high-resolution 512px RGBA alpha-cutout (`MASK`) painted botanical frond/leaf sprays,
256px Scharr OpenGL normal maps, curved organic multi-bough trunks & root flares, double-sided foliage
cards, --python-exit-code 1, and strict mtime/TANGENT/y_min=0.0/alphaMode=MASK human-metric auditing.
"""

from __future__ import annotations

import concurrent.futures
import json
import math
import random
import struct
import subprocess
import sys
import time
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
MODELS_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m73_botaniq"
BLENDER_EXE = Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe")
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m73_botaniq_tex_cache")
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m73_botaniq_manifest.json"

MAX_BYTES_PER_GLB = 1_950 * 1024
MAX_TRIS_PER_GLB = 28_000

ASSET_SPECS: list[tuple[str, Path]] = [
    ("m73_botaniq_weeping_willow", MODELS_DIR / "m73_botaniq_weeping_willow.glb"),
    ("m73_botaniq_taishan_pine", MODELS_DIR / "m73_botaniq_taishan_pine.glb"),
    ("m73_botaniq_lingnan_banyan", MODELS_DIR / "m73_botaniq_lingnan_banyan.glb"),
    ("m73_botaniq_bamboo_grove", MODELS_DIR / "m73_botaniq_bamboo_grove.glb"),
    ("m73_botaniq_peony_shrub", MODELS_DIR / "m73_botaniq_peony_shrub.glb"),
    ("m73_botaniq_lotus_reed_cluster", MODELS_DIR / "m73_botaniq_lotus_reed_cluster.glb"),
]


def generate_botaniq_pbr_kit() -> None:
    """Pre-bakes 512x512 weathered bark PBR + crisp RGBA alpha-cutout botanical leaf-spray atlases."""
    import numpy as np
    from PIL import Image, ImageDraw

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

    def save_opaque_pair(name: str, rgb01: np.ndarray, height01: np.ndarray, norm_str: float) -> None:
        rgb_u8 = np.clip(rgb01 * 255.0 + 0.5, 0, 255).astype(np.uint8)
        h_ds = (
            np.asarray(
                Image.fromarray(np.clip(height01 * 255.0 + 0.5, 0, 255).astype(np.uint8), "L").resize(
                    (256, 256), Image.Resampling.BILINEAR
                ),
                dtype=np.float32,
            )
            / 255.0
        )
        norm_u8 = scharr_normal_u8(h_ds, norm_str * 0.72)
        Image.fromarray(rgb_u8, "RGB").save(
            TEX_CACHE_DIR / f"{name}_diff.jpg", format="JPEG", quality=92, subsampling=0, optimize=True
        )
        Image.fromarray(norm_u8, "RGB").save(TEX_CACHE_DIR / f"{name}_norm.png", format="PNG", optimize=True)

    def save_alpha_card(name: str, im_rgba: Image.Image, norm_str: float = 2.8) -> None:
        im_rgba.save(TEX_CACHE_DIR / f"{name}_rgba.png", format="PNG", optimize=True)
        arr = np.asarray(im_rgba.resize((256, 256), Image.Resampling.BILINEAR), dtype=np.float32) / 255.0
        luma = (0.299 * arr[..., 0] + 0.587 * arr[..., 1] + 0.114 * arr[..., 2]) * arr[..., 3]
        norm_u8 = scharr_normal_u8(luma, norm_str)
        Image.fromarray(norm_u8, "RGB").save(TEX_CACHE_DIR / f"{name}_norm.png", format="PNG", optimize=True)

    y = np.linspace(0.0, 1.0, sz, endpoint=False, dtype=np.float32)[:, None]
    x = np.linspace(0.0, 1.0, sz, endpoint=False, dtype=np.float32)[None, :]

    # 1. Furrowed Willow & Banyan Bark (`古木皲裂树皮`)
    ridge = fft_noise(4.0, 64.0, 1.0, 7301, ax=2.6, ay=0.30)
    fine = fft_noise(20.0, 128.0, 0.75, 7302)
    moss = np.clip((fft_noise(2.0, 18.0, 1.2, 7303) - 0.58) * 2.5, 0.0, 1.0)
    rgb1 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb1[..., 0] = 0.31 + 0.12 * ridge - 0.05 * fine - 0.08 * moss
    rgb1[..., 1] = 0.27 + 0.10 * ridge - 0.04 * fine + 0.05 * moss
    rgb1[..., 2] = 0.21 + 0.08 * ridge - 0.04 * fine - 0.05 * moss
    save_opaque_pair("gnarled_bark", np.clip(rgb1, 0.06, 0.85), np.clip(0.68 * ridge + 0.32 * fine, 0, 1), 4.6)

    # 2. Flaking Red-Brown Taishan Pine Bark (`泰山赤鳞松皮`)
    plate = fft_noise(6.0, 48.0, 1.05, 7304, ax=1.5, ay=0.7)
    rgb2 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb2[..., 0] = 0.42 + 0.14 * plate - 0.06 * fine
    rgb2[..., 1] = 0.26 + 0.09 * plate - 0.05 * fine
    rgb2[..., 2] = 0.18 + 0.06 * plate - 0.04 * fine
    save_opaque_pair("taishan_pine_bark", np.clip(rgb2, 0.06, 0.85), np.clip(0.70 * plate + 0.30 * fine, 0, 1), 4.8)

    # 3. Jade-Green Segmented Bamboo Culm (`翠竹节干`)
    node_ring = np.exp(-((np.abs(((y * 4.0) % 1.0) - 0.5) - 0.46) / 0.024) ** 2)
    fib = fft_noise(4.0, 80.0, 0.9, 7305, ax=3.2, ay=0.18)
    rgb3 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb3[..., 0] = 0.25 + 0.09 * fib + 0.16 * node_ring
    rgb3[..., 1] = 0.48 + 0.12 * fib + 0.06 * node_ring
    rgb3[..., 2] = 0.20 + 0.05 * fib + 0.04 * node_ring
    save_opaque_pair("jade_bamboo_culm", np.clip(rgb3, 0.06, 0.88), np.clip(0.45 * fib + 0.55 * node_ring, 0, 1), 3.4)

    # 4. Sculpted Botanical Flower Petals (Imperial Crimson, Gold, Plum & Lotus Pink)
    vein = 0.5 + 0.5 * np.sin(x * 2.0 * math.pi * 22.0 + y * 2.0)
    m4 = fft_noise(3.0, 32.0, 1.1, 7306)
    for key, base_r, base_g, base_b in (
        ("peony_crimson", 0.72, 0.16, 0.24),
        ("peony_gold", 0.86, 0.70, 0.26),
        ("peony_plum", 0.58, 0.18, 0.42),
        ("lotus_pink", 0.88, 0.54, 0.64),
    ):
        grad = 0.72 + 0.36 * y
        rgbf = np.zeros((sz, sz, 3), dtype=np.float32)
        rgbf[..., 0] = np.clip((base_r + 0.09 * vein + 0.07 * m4) * grad, 0.08, 0.94)
        rgbf[..., 1] = np.clip((base_g + 0.08 * vein + 0.06 * m4) * grad, 0.06, 0.92)
        rgbf[..., 2] = np.clip((base_b + 0.07 * vein + 0.05 * m4) * grad, 0.06, 0.92)
        save_opaque_pair(key, rgbf, np.clip(0.55 * vein + 0.45 * m4, 0, 1), 2.2)

    # 5. Veined Emerald Lotus Lily Pad (`接天莲叶`)
    cx_p = x - 0.5
    cy_p = y - 0.5
    rad_p = np.sqrt(cx_p * cx_p + cy_p * cy_p)
    ang_p = np.arctan2(cy_p, cx_p)
    rad_vein = np.power(0.5 + 0.5 * np.cos(ang_p * 18.0), 4.0) * np.clip(1.0 - rad_p * 1.6, 0.15, 1.0)
    rgbl = np.zeros((sz, sz, 3), dtype=np.float32)
    rgbl[..., 0] = 0.14 + 0.10 * rad_vein + 0.05 * m4
    rgbl[..., 1] = 0.40 + 0.14 * rad_vein + 0.07 * m4
    rgbl[..., 2] = 0.18 + 0.06 * rad_vein + 0.04 * m4
    save_opaque_pair("lotus_pad", np.clip(rgbl, 0.05, 0.85), np.clip(0.65 * rad_vein + 0.35 * m4, 0, 1), 3.2)

    # 6. Velvety Cattail Spike (`香蒲绒棒`)
    rgbc = np.zeros((sz, sz, 3), dtype=np.float32)
    rgbc[..., 0] = 0.32 + 0.09 * fine
    rgbc[..., 1] = 0.19 + 0.06 * fine
    rgbc[..., 2] = 0.11 + 0.04 * fine
    save_opaque_pair("cattail_velvet", np.clip(rgbc, 0.06, 0.72), fine, 3.8)

    # === CRISP 512x512 RGBA ALPHA-CUTOUT BOTANIQ LEAF-SPRAY CARDS ===
    def draw_lance_leaf(draw: ImageDraw.ImageDraw, x0: float, y0: float, angle: float, length: float, width: float, col: tuple[int, int, int, int]) -> None:
        ca, sa = math.cos(angle), math.sin(angle)
        nx, ny = -sa, ca
        pts = [
            (x0, y0),
            (x0 + ca * length * 0.28 + nx * width * 0.52, y0 + sa * length * 0.28 + ny * width * 0.52),
            (x0 + ca * length * 0.62 + nx * width * 0.42, y0 + sa * length * 0.62 + ny * width * 0.42),
            (x0 + ca * length, y0 + sa * length),
            (x0 + ca * length * 0.62 - nx * width * 0.42, y0 + sa * length * 0.62 - ny * width * 0.42),
            (x0 + ca * length * 0.28 - nx * width * 0.52, y0 + sa * length * 0.28 - ny * width * 0.52),
        ]
        draw.polygon(pts, fill=col)
        # Central midrib vein highlight
        vein_col = (min(255, col[0] + 24), min(255, col[1] + 28), min(255, col[2] + 14), 255)
        draw.line([(x0, y0), (x0 + ca * length * 0.82, y0 + sa * length * 0.82)], fill=vein_col, width=2)

    # Card A: Weeping Willow Cascading Strands (`垂柳丝帘`)
    rng = random.Random(7310)
    im_w = Image.new("RGBA", (sz, sz), (0, 0, 0, 0))
    dw = ImageDraw.Draw(im_w)
    for si in range(9):
        sx = 46 + si * 52 + rng.uniform(-10, 10)
        sway = rng.uniform(-16, 16)
        stem_pts = [(sx + math.sin(k * 0.45) * 8 + (k / 10.0) * sway, 8 + k * 48) for k in range(11)]
        dw.line(stem_pts, fill=(98, 126, 56, 255), width=4)
        for k in range(1, 10):
            px, py = stem_pts[k]
            for side in (-1, 1):
                ang = math.pi * 0.5 + side * rng.uniform(0.32, 0.72)
                g_v = rng.randint(128, 178)
                r_v = int(g_v * rng.uniform(0.54, 0.68))
                b_v = int(g_v * rng.uniform(0.30, 0.42))
                draw_lance_leaf(dw, px, py, ang, rng.uniform(46, 76), rng.uniform(11, 17), (r_v, g_v, b_v, 255))
    save_alpha_card("willow_frond_card", im_w, norm_str=3.0)

    # Card B: Taishan Pine Needle Rosette Pad (`泰山苍松针叶簇`)
    rng = random.Random(7311)
    im_p = Image.new("RGBA", (sz, sz), (0, 0, 0, 0))
    dp = ImageDraw.Draw(im_p)
    clusters = [(256, 256), (148, 220), (364, 218), (168, 338), (344, 342), (256, 138), (256, 372)]
    for cx_c, cy_c in clusters:
        dp.line([(256, 480), (cx_c, cy_c)], fill=(96, 66, 44, 255), width=6)
        for ni in range(38):
            ang = (ni / 38.0) * math.tau + rng.uniform(-0.08, 0.08)
            ln = rng.uniform(52, 92)
            g_v = rng.randint(84, 136)
            r_v = int(g_v * rng.uniform(0.38, 0.54))
            b_v = int(g_v * rng.uniform(0.36, 0.48))
            draw_lance_leaf(dp, cx_c, cy_c, ang, ln, rng.uniform(8, 13), (r_v, g_v, b_v, 255))
    save_alpha_card("pine_needle_card", im_p, norm_str=3.4)

    # Card C: Subtropical Glossy Banyan Broadleaf Spray (`岭南榕叶冠簇`)
    rng = random.Random(7312)
    im_b = Image.new("RGBA", (sz, sz), (0, 0, 0, 0))
    db = ImageDraw.Draw(im_b)
    for bi in range(5):
        ang_b = -math.pi * 0.85 + (bi / 4.0) * math.pi * 0.70
        x1 = 256 + math.cos(ang_b) * 195
        y1 = 445 + math.sin(ang_b) * 195
        db.line([(256, 485), (x1, y1)], fill=(84, 62, 42, 255), width=6)
        for t_s in (0.30, 0.52, 0.74, 0.94):
            lx = 256 + (x1 - 256) * t_s
            ly = 485 + (y1 - 485) * t_s
            for side in (-1, 1):
                la = ang_b + side * rng.uniform(0.45, 0.95)
                g_v = rng.randint(102, 156)
                r_v = int(g_v * rng.uniform(0.36, 0.55))
                b_v = int(g_v * rng.uniform(0.30, 0.42))
                draw_lance_leaf(db, lx, ly, la, rng.uniform(76, 118), rng.uniform(40, 58), (r_v, g_v, b_v, 255))
    save_alpha_card("banyan_leaf_card", im_b, norm_str=3.0)

    # Card D: Feathery Song Bamboo Leaf Spray (`墨竹翠叶`)
    rng = random.Random(7313)
    im_z = Image.new("RGBA", (sz, sz), (0, 0, 0, 0))
    dz = ImageDraw.Draw(im_z)
    for bi in range(6):
        bx = 160 + bi * 38 + rng.uniform(-12, 12)
        by = 440 - bi * 36
        dz.line([(256, 496), (bx, by)], fill=(86, 124, 52, 255), width=4)
        for li in range(7):
            ang = -math.pi * 0.92 + (li / 6.0) * math.pi * 0.84 + rng.uniform(-0.12, 0.12)
            g_v = rng.randint(122, 174)
            r_v = int(g_v * rng.uniform(0.42, 0.56))
            b_v = int(g_v * rng.uniform(0.28, 0.38))
            draw_lance_leaf(dz, bx, by, ang, rng.uniform(96, 148), rng.uniform(16, 24), (r_v, g_v, b_v, 255))
    save_alpha_card("bamboo_leaf_card", im_z, norm_str=2.8)

    # Card E: Compound Serrated Peony Foliage (`牡丹羽状翠叶`)
    rng = random.Random(7314)
    im_y = Image.new("RGBA", (sz, sz), (0, 0, 0, 0))
    dy = ImageDraw.Draw(im_y)
    for bi in range(5):
        ang_b = -math.pi * 0.88 + (bi / 4.0) * math.pi * 0.76
        ex = 256 + math.cos(ang_b) * 185
        ey = 450 + math.sin(ang_b) * 185
        dy.line([(256, 488), (ex, ey)], fill=(72, 102, 54, 255), width=5)
        for t_s in (0.35, 0.62, 0.90):
            lx = 256 + (ex - 256) * t_s
            ly = 488 + (ey - 488) * t_s
            for side in (-1, 0, 1):
                if side == 0 and t_s < 0.85:
                    continue
                la = ang_b + side * 0.58 + rng.uniform(-0.12, 0.12)
                g_v = rng.randint(96, 142)
                r_v = int(g_v * rng.uniform(0.40, 0.54))
                b_v = int(g_v * rng.uniform(0.32, 0.44))
                draw_lance_leaf(dy, lx, ly, la, rng.uniform(76, 114), rng.uniform(34, 48), (r_v, g_v, b_v, 255))
    save_alpha_card("peony_leaf_card", im_y, norm_str=3.0)

    # Card F: Riparian Sedge & Reed Grass Fan (`水岸蒲苇青丛`)
    rng = random.Random(7315)
    im_r = Image.new("RGBA", (sz, sz), (0, 0, 0, 0))
    dr = ImageDraw.Draw(im_r)
    for bi in range(28):
        bx = 130 + (bi / 27.0) * 252 + rng.uniform(-10, 10)
        lean = ((bi / 27.0) - 0.5) * 1.15 + rng.uniform(-0.18, 0.18)
        ang = -math.pi * 0.5 + lean * 0.58
        g_v = rng.randint(108, 162)
        r_v = int(g_v * rng.uniform(0.50, 0.68))
        b_v = int(g_v * rng.uniform(0.26, 0.38))
        draw_lance_leaf(dr, bx, 502, ang, rng.uniform(260, 445), rng.uniform(14, 24), (r_v, g_v, b_v, 255))
    save_alpha_card("reed_blade_card", im_r, norm_str=3.0)


def audit_glb(glb_path: Path) -> dict:
    raw = glb_path.read_bytes()
    size_bytes = len(raw)
    if size_bytes > MAX_BYTES_PER_GLB:
        raise RuntimeError(f"GLB exceeds budget ({size_bytes} > {MAX_BYTES_PER_GLB}): {glb_path}")
    magic, version, length = struct.unpack_from("<4sII", raw, 0)
    if magic != b"glTF" or version != 2 or length != size_bytes:
        raise RuntimeError(f"Invalid GLB header in {glb_path}")
    c0_len, c0_type = struct.unpack_from("<I4s", raw, 12)
    if c0_type != b"JSON":
        raise RuntimeError(f"Missing JSON chunk in {glb_path}")
    gltf = json.loads(raw[20 : 20 + c0_len].decode("utf-8"))
    accessors = gltf.get("accessors", [])
    total_tris = 0
    has_tangent = False
    y_min, y_max = 1e9, -1e9
    for mesh in gltf.get("meshes", []):
        for prim in mesh.get("primitives", []):
            attrs = prim.get("attributes", {})
            if "TANGENT" in attrs:
                has_tangent = True
            if "indices" in prim:
                total_tris += accessors[prim["indices"]]["count"] // 3
            if "POSITION" in attrs:
                acc = accessors[attrs["POSITION"]]
                if "min" in acc and "max" in acc:
                    y_min = min(y_min, float(acc["min"][1]))
                    y_max = max(y_max, float(acc["max"][1]))
    mask_mats = sum(1 for m in gltf.get("materials", []) if m.get("alphaMode") == "MASK")
    if not has_tangent:
        raise RuntimeError(f"Missing TANGENT attribute in {glb_path}")
    if total_tris == 0 or total_tris > MAX_TRIS_PER_GLB:
        raise RuntimeError(f"Invalid triangle count {total_tris} in {glb_path}")
    if abs(y_min) > 0.04:
        raise RuntimeError(f"Mesh not grounded at y=0 (y_min={y_min:.4f}) in {glb_path}")
    if mask_mats < 1:
        raise RuntimeError(f"Expected >=1 alphaMode=MASK foliage material in {glb_path}, got {mask_mats}")
    return {
        "file": glb_path.name,
        "size_kib": round(size_bytes / 1024.0, 1),
        "triangles": total_tris,
        "packed_images": len(gltf.get("images", [])),
        "mask_materials": mask_mats,
        "bounds_y": [round(y_min, 3), round(y_max, 3)],
        "has_tangents": has_tangent,
    }


def run_worker(asset_key: str, out_glb: Path) -> None:
    import bmesh
    import bpy
    from mathutils import Matrix, Vector

    bpy.ops.wm.read_factory_settings(use_empty=True)

    def make_opaque_mat(name: str, tex_key: str, rough: float = 0.84, norm_str: float = 0.85, double_sided: bool = False):
        mat = bpy.data.materials.new(name=name)
        mat.use_nodes = True
        if double_sided:
            mat.use_backface_culling = False
        nt = mat.node_tree
        nt.nodes.clear()
        out = nt.nodes.new("ShaderNodeOutputMaterial")
        bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
        bsdf.inputs["Roughness"].default_value = rough
        bsdf.inputs["Metallic"].default_value = 0.0
        nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

        tex_d = nt.nodes.new("ShaderNodeTexImage")
        img_d = bpy.data.images.load(str(TEX_CACHE_DIR / f"{tex_key}_diff.jpg"), check_existing=True)
        img_d.pack()
        tex_d.image = img_d
        nt.links.new(tex_d.outputs["Color"], bsdf.inputs["Base Color"])

        norm_p = TEX_CACHE_DIR / f"{tex_key}_norm.png"
        if norm_str > 0.0 and norm_p.is_file():
            tex_n = nt.nodes.new("ShaderNodeTexImage")
            img_n = bpy.data.images.load(str(norm_p), check_existing=True)
            img_n.colorspace_settings.name = "Non-Color"
            img_n.pack()
            tex_n.image = img_n
            nmap = nt.nodes.new("ShaderNodeNormalMap")
            nmap.inputs["Strength"].default_value = norm_str
            nt.links.new(tex_n.outputs["Color"], nmap.inputs["Color"])
            nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])
        return mat

    def make_alpha_foliage_mat(name: str, card_key: str, rough: float = 0.72, norm_str: float = 0.75):
        """Creates a true glTF 2.0 `alphaMode: MASK` double-sided botanical leaf-card material."""
        mat = bpy.data.materials.new(name=name)
        mat.use_nodes = True
        mat.use_backface_culling = False
        nt = mat.node_tree
        nt.nodes.clear()
        out = nt.nodes.new("ShaderNodeOutputMaterial")
        bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
        bsdf.inputs["Roughness"].default_value = rough
        bsdf.inputs["Metallic"].default_value = 0.0
        nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

        tex_d = nt.nodes.new("ShaderNodeTexImage")
        img_d = bpy.data.images.load(str(TEX_CACHE_DIR / f"{card_key}_rgba.png"), check_existing=True)
        img_d.pack()
        tex_d.image = img_d
        nt.links.new(tex_d.outputs["Color"], bsdf.inputs["Base Color"])

        # Blender 4.2+/5.x glTF exporter emits `alphaMode: "MASK"` + `alphaCutoff: 0.36` cleanly via GREATER_THAN node!
        clip = nt.nodes.new("ShaderNodeMath")
        clip.operation = "GREATER_THAN"
        clip.inputs[1].default_value = 0.36
        nt.links.new(tex_d.outputs["Alpha"], clip.inputs[0])
        nt.links.new(clip.outputs["Value"], bsdf.inputs["Alpha"])

        norm_p = TEX_CACHE_DIR / f"{card_key}_norm.png"
        if norm_str > 0.0 and norm_p.is_file():
            tex_n = nt.nodes.new("ShaderNodeTexImage")
            img_n = bpy.data.images.load(str(norm_p), check_existing=True)
            img_n.colorspace_settings.name = "Non-Color"
            img_n.pack()
            tex_n.image = img_n
            nmap = nt.nodes.new("ShaderNodeNormalMap")
            nmap.inputs["Strength"].default_value = norm_str
            nt.links.new(tex_n.outputs["Color"], nmap.inputs["Color"])
            nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])
        return mat

    def bm_branch_tube(bm, pts: list[tuple[float, float, float]], radii: list[float], segs: int = 7, mi: int = 0):
        """Sweeps a smooth organic tapered limb along a 3D polyline."""
        rings = []
        for idx, (pt, rad) in enumerate(zip(pts, radii)):
            p = Vector(pt)
            if idx == 0:
                tang = (Vector(pts[1]) - p).normalized()
            elif idx == len(pts) - 1:
                tang = (p - Vector(pts[idx - 1])).normalized()
            else:
                tang = (Vector(pts[idx + 1]) - Vector(pts[idx - 1])).normalized()
            if tang.length < 1e-5:
                tang = Vector((0.0, 0.0, 1.0))
            ref = Vector((1.0, 0.0, 0.0)) if abs(tang.z) > 0.92 else Vector((0.0, 0.0, 1.0))
            u = tang.cross(ref).normalized()
            v = tang.cross(u).normalized()
            ring = []
            for s in range(segs):
                a = (s / segs) * math.tau
                off = (u * math.cos(a) + v * math.sin(a)) * rad
                ring.append(bm.verts.new(p + off))
            rings.append(ring)
        for ri in range(len(rings) - 1):
            r0, r1 = rings[ri], rings[ri + 1]
            for s in range(segs):
                sn = (s + 1) % segs
                f = bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
                f.material_index = mi
        # Cap tip cleanly
        if len(rings[-1]) >= 3:
            f = bm.faces.new(tuple(rings[-1]))
            f.material_index = mi

    def bm_curved_card(bm, center, width, height, bend, yaw, pitch, roll, mi, flip_v=False):
        """Adds an arched 2x2 quad botanical frond card with explicit [0,1] UVs (no flat billboards!)."""
        m = (
            Matrix.Translation(center)
            @ Matrix.Rotation(yaw, 4, "Z")
            @ Matrix.Rotation(pitch, 4, "Y")
            @ Matrix.Rotation(roll, 4, "X")
        )
        uv_layer = bm.loops.layers.uv.verify()
        grid = []
        for iv in range(3):
            vf = iv / 2.0
            z_l = (vf - 0.5) * height
            arch = math.sin(vf * math.pi) * bend
            row = []
            for iu in range(3):
                uf = iu / 2.0
                x_l = (uf - 0.5) * width
                cup = -((uf - 0.5) ** 2) * width * 0.22
                p = m @ Vector((x_l, arch + cup, z_l))
                row.append((bm.verts.new(p), uf, (1.0 - vf) if flip_v else vf))
            grid.append(row)
        for iv in range(2):
            for iu in range(2):
                a = grid[iv][iu]
                b = grid[iv][iu + 1]
                c = grid[iv + 1][iu + 1]
                d = grid[iv + 1][iu]
                face = bm.faces.new((a[0], b[0], c[0], d[0]))
                face.material_index = mi
                for loop, uv in zip(face.loops, [(a[1], a[2]), (b[1], b[2]), (c[1], c[2]), (d[1], d[2])]):
                    loop[uv_layer].uv = uv

    def bm_flower_cup(bm, center, radius, mi_petal, mi_core, petals=7, yaw_off=0.0):
        """Sculpts a 2-tier cupped multi-petal Song peony or lotus blossom."""
        cx, cy, cz = center
        # Golden stamen core
        m_c = Matrix.Translation((cx, cy, cz + radius * 0.22)) @ Matrix.Diagonal((radius * 0.34, radius * 0.34, radius * 0.24, 1.0))
        res = bmesh.ops.create_uvsphere(bm, u_segments=7, v_segments=5, radius=1.0, matrix=m_c)
        vs = set(res["verts"])
        for f in bm.faces:
            if all(v in vs for v in f.verts):
                f.material_index = mi_core
        # Two concentric whorls of ruffled cupped petals
        for tier, (r_sc, lift, tilt, n_p) in enumerate(((1.0, 0.16, 0.62, petals), (0.68, 0.32, 0.36, max(5, petals - 1)))):
            for i in range(n_p):
                ang = yaw_off + (i / n_p) * math.tau + tier * 0.38
                px = cx + math.cos(ang) * radius * 0.45 * r_sc
                py = cy + math.sin(ang) * radius * 0.45 * r_sc
                pz = cz + radius * lift
                m_p = (
                    Matrix.Translation((px, py, pz))
                    @ Matrix.Rotation(ang, 4, "Z")
                    @ Matrix.Rotation(tilt, 4, "Y")
                    @ Matrix.Diagonal((radius * 0.56 * r_sc, radius * 0.44 * r_sc, radius * 0.16 * r_sc, 1.0))
                )
                rp = bmesh.ops.create_uvsphere(bm, u_segments=6, v_segments=4, radius=1.0, matrix=m_p)
                pvs = set(rp["verts"])
                for f in bm.faces:
                    if all(v in pvs for v in f.verts):
                        f.material_index = mi_petal

    def finalize_and_export(bm, mats, obj_name: str, uv_scale: float = 0.85, skip_uv_mi: set[int] | None = None):
        skip_uv_mi = skip_uv_mi or set()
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
        min_z = min((v.co.z for v in bm.verts), default=0.0)
        if abs(min_z) > 1e-6:
            for v in bm.verts:
                v.co.z -= min_z
        bmesh.ops.triangulate(bm, faces=bm.faces)
        mesh = bpy.data.meshes.new(obj_name)
        bm.to_mesh(mesh)
        bm.free()
        for m in mats:
            mesh.materials.append(m)
        obj = bpy.data.objects.new(obj_name, mesh)
        bpy.context.collection.objects.link(obj)
        bpy.context.view_layer.objects.active = obj
        obj.select_set(True)
        out_glb.parent.mkdir(parents=True, exist_ok=True)
        bpy.ops.export_scene.gltf(
            filepath=str(out_glb),
            export_format="GLB",
            use_selection=True,
            export_texcoords=True,
            export_normals=True,
            export_tangents=True,
            export_materials="EXPORT",
            export_yup=True,
        )

    bm = bmesh.new()

    if asset_key == "m73_botaniq_weeping_willow":
        # 1. Jiangnan Gnarled Weeping Willow (`江南垂柳`, H ~ 7.6 m)
        m_bark = make_opaque_mat("WillowBark", "gnarled_bark", rough=0.88)
        m_leaf = make_alpha_foliage_mat("WillowFrond", "willow_frond_card", rough=0.72)
        mats = [m_bark, m_leaf]
        rng = random.Random(7321)

        # Leaning organic trunk + 4 buttress roots
        bm_branch_tube(
            bm,
            [(0.0, 0.0, 0.0), (0.14, 0.06, 1.15), (0.36, 0.14, 2.35), (0.48, 0.08, 3.45)],
            [0.44, 0.34, 0.28, 0.22],
            segs=9,
            mi=0,
        )
        for ri in range(4):
            a = ri * math.pi * 0.5 + 0.35
            bm_branch_tube(
                bm,
                [(math.cos(a) * 0.22, math.sin(a) * 0.22, 0.55), (math.cos(a) * 0.62, math.sin(a) * 0.62, 0.18), (math.cos(a) * 0.92, math.sin(a) * 0.92, 0.0)],
                [0.16, 0.11, 0.05],
                segs=6,
                mi=0,
            )
        # 7 sweeping arched weeping boughs + cascading curtain of 54 layered frond cards!
        for bi in range(7):
            a = (bi / 7.0) * math.tau + 0.25
            reach = rng.uniform(2.6, 3.5)
            h_apex = rng.uniform(5.6, 6.7)
            p0 = (0.42, 0.08, 3.25)
            p1 = (0.42 + math.cos(a) * reach * 0.45, 0.08 + math.sin(a) * reach * 0.45, h_apex * 0.84)
            p2 = (0.42 + math.cos(a) * reach * 0.82, 0.08 + math.sin(a) * reach * 0.82, h_apex)
            p3 = (0.42 + math.cos(a) * reach, 0.08 + math.sin(a) * reach, h_apex - 0.55)
            bm_branch_tube(bm, [p0, p1, p2, p3], [0.16, 0.11, 0.07, 0.035], segs=6, mi=0)
            for ci in range(7):
                t_c = 0.28 + (ci / 6.0) * 0.72
                cx = 0.42 + math.cos(a + rng.uniform(-0.32, 0.32)) * reach * t_c
                cy = 0.08 + math.sin(a + rng.uniform(-0.32, 0.32)) * reach * t_c
                cz = h_apex - 0.65 - (1.0 - t_c) * 0.45 + rng.uniform(-0.35, 0.35)
                card_h = rng.uniform(2.4, 3.6)
                bm_curved_card(
                    bm,
                    (cx, cy, max(1.65, cz - card_h * 0.24)),
                    rng.uniform(1.45, 2.15),
                    card_h,
                    bend=0.28,
                    yaw=a + rng.uniform(-0.8, 0.8),
                    pitch=rng.uniform(-0.18, 0.18),
                    roll=rng.uniform(-0.16, 0.16),
                    mi=1,
                    flip_v=True,
                )
        # Crown dome cap cards
        for ti in range(6):
            a = (ti / 6.0) * math.tau
            bm_curved_card(
                bm,
                (0.42 + math.cos(a) * 1.1, 0.08 + math.sin(a) * 1.1, 6.25),
                2.1,
                2.2,
                bend=0.35,
                yaw=a,
                pitch=0.65,
                roll=0.15,
                mi=1,
                flip_v=True,
            )
        finalize_and_export(bm, mats, "BotaniqWeepingWillow", uv_scale=0.95, skip_uv_mi={1})

    elif asset_key == "m73_botaniq_taishan_pine":
        # 2. Windswept S-Curved Taishan Greeting Pine (`泰山迎客松`, H ~ 7.0 m)
        m_bark = make_opaque_mat("TaishanPineBark", "taishan_pine_bark", rough=0.90)
        m_needle = make_alpha_foliage_mat("TaishanPineNeedle", "pine_needle_card", rough=0.76)
        mats = [m_bark, m_needle]
        rng = random.Random(7322)

        # Classic gnarled S-curve alpine pine trunk + gripping stone roots
        trunk_pts = [
            (0.0, 0.0, 0.0),
            (-0.28, 0.10, 1.35),
            (-0.10, -0.14, 2.85),
            (0.45, -0.06, 4.35),
            (0.28, 0.14, 5.75),
            (0.52, 0.06, 6.55),
        ]
        bm_branch_tube(bm, trunk_pts, [0.40, 0.31, 0.25, 0.20, 0.15, 0.08], segs=9, mi=0)
        for ri in range(4):
            a = ri * math.pi * 0.5 + 0.5
            bm_branch_tube(
                bm,
                [(math.cos(a) * 0.24, math.sin(a) * 0.24, 0.45), (math.cos(a) * 0.72, math.sin(a) * 0.72, 0.14), (math.cos(a) * 1.05, math.sin(a) * 1.05, 0.0)],
                [0.14, 0.09, 0.04],
                segs=6,
                mi=0,
            )
        # Signature sweeping horizontal greeting boughs + tiered flat horizontal pine cloud-pads (`松针云盘`)
        bough_specs = [
            ((0.08, -0.10, 3.15), (1.85, -0.35, 3.35), (3.45, -0.45, 3.45), 3.1),  # Long greeting arm!
            ((0.35, -0.06, 4.15), (-1.45, 0.65, 4.45), (-2.55, 0.95, 4.55), 2.5),
            ((0.38, 0.04, 4.95), (1.45, 1.25, 5.25), (2.45, 1.75, 5.35), 2.4),
            ((0.32, 0.10, 5.45), (-0.85, -1.35, 5.75), (-1.65, -2.05, 5.85), 2.2),
            ((0.46, 0.06, 6.25), (0.85, 0.15, 6.65), (1.25, 0.20, 6.72), 2.3),
            ((0.38, 0.08, 6.05), (-0.95, 0.25, 6.45), (-1.45, 0.35, 6.52), 2.1),
        ]
        for p0, p1, p2, pad_w in bough_specs:
            bm_branch_tube(bm, [p0, p1, p2], [0.14, 0.09, 0.04], segs=6, mi=0)
            for k in range(7):
                frac = 0.42 + (k / 6.0) * 0.65
                cx = p0[0] + (p2[0] - p0[0]) * frac + rng.uniform(-0.48, 0.48)
                cy = p0[1] + (p2[1] - p0[1]) * frac + rng.uniform(-0.48, 0.48)
                cz = p1[2] + (p2[2] - p1[2]) * frac + rng.uniform(-0.18, 0.28)
                # Horizontal cloud-pad needle layer (`pitch ~ pi/2`) + gentle tilted cross-layer for 3D volume
                bm_curved_card(
                    bm,
                    (cx, cy, cz),
                    pad_w * rng.uniform(0.62, 0.90),
                    pad_w * rng.uniform(0.55, 0.82),
                    bend=0.22,
                    yaw=rng.uniform(0.0, math.tau),
                    pitch=math.pi * 0.5 + rng.uniform(-0.28, 0.28),
                    roll=rng.uniform(-0.22, 0.22),
                    mi=1,
                )
        finalize_and_export(bm, mats, "BotaniqTaishanPine", uv_scale=0.95, skip_uv_mi={1})

    elif asset_key == "m73_botaniq_lingnan_banyan":
        # 3. Subtropical Aerial-Root Lingnan Banyan (`岭南古榕`, H ~ 8.2 m)
        m_bark = make_opaque_mat("BanyanBark", "gnarled_bark", rough=0.86)
        m_leaf = make_alpha_foliage_mat("BanyanLeaf", "banyan_leaf_card", rough=0.62)
        mats = [m_bark, m_leaf]
        rng = random.Random(7323)

        # Massive fluted multi-stem trunk
        bm_branch_tube(
            bm,
            [(0.0, 0.0, 0.0), (0.08, -0.05, 1.35), (0.12, 0.04, 2.75), (0.04, 0.02, 3.85)],
            [0.64, 0.48, 0.42, 0.34],
            segs=10,
            mi=0,
        )
        # 8 wide spreading umbrella boughs + 12 hanging aerial prop roots reaching cleanly to z=0.0!
        for bi in range(8):
            a = (bi / 8.0) * math.tau + 0.15
            reach = rng.uniform(3.2, 4.1)
            h_top = rng.uniform(5.8, 7.1)
            p0 = (0.05, 0.0, 3.35)
            p1 = (math.cos(a) * reach * 0.48, math.sin(a) * reach * 0.48, h_top * 0.78)
            p2 = (math.cos(a) * reach, math.sin(a) * reach, h_top)
            bm_branch_tube(bm, [p0, p1, p2], [0.22, 0.14, 0.06], segs=7, mi=0)
            # Signature hanging Lingnan banyan aerial prop-roots (`气生根`)
            if bi % 2 == 0 or bi == 1:
                for rf in (0.46, 0.72):
                    rx = math.cos(a) * reach * rf
                    ry = math.sin(a) * reach * rf
                    rz = p1[2] * 0.92
                    bm_branch_tube(
                        bm,
                        [(rx, ry, rz), (rx + rng.uniform(-0.12, 0.12), ry + rng.uniform(-0.12, 0.12), rz * 0.5), (rx * 0.96, ry * 0.96, 0.0)],
                        [0.055, 0.045, 0.065],
                        segs=5,
                        mi=0,
                    )
            # Rich domed subtropical foliage layers
            for ci in range(7):
                frac = 0.25 + (ci / 6.0) * 0.85
                cx = math.cos(a + rng.uniform(-0.35, 0.35)) * reach * frac
                cy = math.sin(a + rng.uniform(-0.35, 0.35)) * reach * frac
                cz = h_top - 0.55 + math.cos((frac - 0.5) * 2.0) * 0.85 + rng.uniform(-0.30, 0.35)
                bm_curved_card(
                    bm,
                    (cx, cy, cz),
                    rng.uniform(2.0, 2.75),
                    rng.uniform(1.8, 2.5),
                    bend=0.36,
                    yaw=a + rng.uniform(-1.1, 1.1),
                    pitch=rng.uniform(0.35, 1.15),
                    roll=rng.uniform(-0.35, 0.35),
                    mi=1,
                )
        for ti in range(6):
            a = (ti / 6.0) * math.tau
            bm_curved_card(
                bm,
                (math.cos(a) * 1.15, math.sin(a) * 1.15, 7.15),
                2.55,
                2.35,
                bend=0.38,
                yaw=a,
                pitch=1.22,
                roll=0.18,
                mi=1,
            )
        finalize_and_export(bm, mats, "BotaniqLingnanBanyan", uv_scale=0.90, skip_uv_mi={1})

    elif asset_key == "m73_botaniq_bamboo_grove":
        # 4. 11-Culm Segmented Jade Bamboo Grove (`翠篁修竹丛`, H ~ 6.3 m)
        m_culm = make_opaque_mat("JadeBambooCulm", "jade_bamboo_culm", rough=0.46)
        m_leaf = make_alpha_foliage_mat("BambooLeafSpray", "bamboo_leaf_card", rough=0.64)
        mats = [m_culm, m_leaf]
        rng = random.Random(7324)

        culm_coords = [
            (0.0, 0.0, 6.1),
            (0.45, 0.25, 5.8),
            (-0.48, 0.32, 5.5),
            (0.28, -0.52, 5.9),
            (-0.35, -0.45, 5.2),
            (0.85, -0.15, 4.9),
            (-0.82, -0.08, 4.7),
            (0.12, 0.78, 5.3),
            (-0.62, 0.74, 4.5),
            (0.68, 0.68, 4.8),
            (-0.15, -0.88, 4.4),
        ]
        for bx, by, h_c in culm_coords:
            lean_x = bx * 0.42 + rng.uniform(-0.22, 0.22)
            lean_y = by * 0.42 + rng.uniform(-0.22, 0.22)
            pts = [
                (bx, by, 0.0),
                (bx + lean_x * 0.20, by + lean_y * 0.20, h_c * 0.35),
                (bx + lean_x * 0.56, by + lean_y * 0.56, h_c * 0.70),
                (bx + lean_x, by + lean_y, h_c),
            ]
            bm_branch_tube(bm, pts, [0.052, 0.044, 0.032, 0.016], segs=6, mi=0)
            # Feathery bamboo leaf sprays along upper half of every culm
            for li in range(5):
                frac = 0.48 + (li / 4.0) * 0.52
                lx = bx + lean_x * (frac * frac)
                ly = by + lean_y * (frac * frac)
                lz = h_c * frac
                a = rng.uniform(0.0, math.tau)
                bm_curved_card(
                    bm,
                    (lx + math.cos(a) * 0.42, ly + math.sin(a) * 0.42, lz),
                    rng.uniform(1.15, 1.65),
                    rng.uniform(0.95, 1.38),
                    bend=0.22,
                    yaw=a,
                    pitch=rng.uniform(0.35, 0.95),
                    roll=rng.uniform(-0.3, 0.3),
                    mi=1,
                )
        finalize_and_export(bm, mats, "BotaniqBambooGrove", uv_scale=1.1, skip_uv_mi={1})

    elif asset_key == "m73_botaniq_peony_shrub":
        # 5. Multi-Petal Luoyang Imperial Peony Flowering Shrub (`洛阳牡丹花丛`, H ~ 1.25 m)
        m_stem = make_opaque_mat("PeonyStem", "gnarled_bark", rough=0.86)
        m_leaf = make_alpha_foliage_mat("PeonyFoliage", "peony_leaf_card", rough=0.68)
        m_crimson = make_opaque_mat("PeonyCrimson", "peony_crimson", rough=0.58, double_sided=True)
        m_gold = make_opaque_mat("PeonyGold", "peony_gold", rough=0.56, double_sided=True)
        m_plum = make_opaque_mat("PeonyPlum", "peony_plum", rough=0.58, double_sided=True)
        mats = [m_stem, m_leaf, m_crimson, m_gold, m_plum]
        rng = random.Random(7325)

        # Woody multi-branching shrub crown
        for si in range(9):
            a = (si / 9.0) * math.tau + rng.uniform(-0.18, 0.18)
            r_out = rng.uniform(0.45, 0.85)
            h_s = rng.uniform(0.62, 0.98)
            bm_branch_tube(
                bm,
                [(0.0, 0.0, 0.0), (math.cos(a) * r_out * 0.45, math.sin(a) * r_out * 0.45, h_s * 0.55), (math.cos(a) * r_out, math.sin(a) * r_out, h_s)],
                [0.032, 0.022, 0.012],
                segs=5,
                mi=0,
            )
        # 26 lush overlapping serrated peony foliage cards forming a natural leafy mound!
        for li in range(26):
            a = (li / 26.0) * math.tau * 2.0 + rng.uniform(-0.25, 0.25)
            r_l = rng.uniform(0.18, 0.78)
            h_l = rng.uniform(0.32, 0.88)
            bm_curved_card(
                bm,
                (math.cos(a) * r_l, math.sin(a) * r_l, h_l),
                rng.uniform(0.62, 0.92),
                rng.uniform(0.56, 0.84),
                bend=0.16,
                yaw=a,
                pitch=rng.uniform(0.45, 1.05),
                roll=rng.uniform(-0.25, 0.25),
                mi=1,
            )
        # 11 sculpted multi-petal blooming Luoyang peonies (`姚黄` gold, `魏紫` plum, `洛阳红` crimson)!
        bloom_spots = [
            (0.0, 0.0, 1.06, 2),
            (0.44, 0.22, 0.94, 3),
            (-0.46, 0.26, 0.92, 4),
            (0.24, -0.48, 0.90, 2),
            (-0.34, -0.42, 0.88, 3),
            (0.68, -0.14, 0.76, 4),
            (-0.66, -0.10, 0.78, 2),
            (0.12, 0.66, 0.80, 2),
            (-0.18, 0.62, 0.82, 3),
            (0.52, 0.48, 0.74, 2),
            (-0.54, 0.48, 0.72, 4),
        ]
        for bx, by, bz, mi_pet in bloom_spots:
            bm_flower_cup(bm, (bx, by, bz), rng.uniform(0.14, 0.19), mi_pet, mi_core=3, petals=7, yaw_off=rng.uniform(0, 6.28))
        finalize_and_export(bm, mats, "BotaniqPeonyShrub", uv_scale=1.6, skip_uv_mi={1})

    elif asset_key == "m73_botaniq_lotus_reed_cluster":
        # 6. Riparian Cattail Reeds & Blooming Song Lotus Cluster (`碧水荷花芦苇丛`, H ~ 1.85 m)
        m_stem = make_opaque_mat("ReedStalk", "jade_bamboo_culm", rough=0.68)
        m_reed = make_alpha_foliage_mat("ReedBladeFan", "reed_blade_card", rough=0.74)
        m_cattail = make_opaque_mat("CattailSpike", "cattail_velvet", rough=0.92)
        m_pad = make_opaque_mat("LotusPad", "lotus_pad", rough=0.52, double_sided=True)
        m_lotus = make_opaque_mat("LotusPink", "lotus_pink", rough=0.54, double_sided=True)
        m_gold = make_opaque_mat("LotusPod", "peony_gold", rough=0.64)
        mats = [m_stem, m_reed, m_cattail, m_pad, m_lotus, m_gold]
        rng = random.Random(7326)

        # Dense radial fan of 14 alpha-cutout sedge/reed grass cards
        for ri in range(14):
            a = (ri / 14.0) * math.tau + rng.uniform(-0.15, 0.15)
            rad = rng.uniform(0.15, 0.92)
            card_h = rng.uniform(1.15, 1.72)
            bm_curved_card(
                bm,
                (math.cos(a) * rad, math.sin(a) * rad, card_h * 0.48),
                rng.uniform(0.85, 1.25),
                card_h,
                bend=0.18,
                yaw=a,
                pitch=rng.uniform(-0.16, 0.16),
                roll=rng.uniform(-0.14, 0.14),
                mi=1,
            )
        # 10 slender tall stalks topped with velvety dark-brown cattail spikes (`香蒲棒`)
        for ci in range(10):
            a = (ci / 10.0) * math.tau + rng.uniform(-0.2, 0.2)
            r0 = rng.uniform(0.18, 0.78)
            h_s = rng.uniform(1.32, 1.84)
            sx, sy = math.cos(a) * r0, math.sin(a) * r0
            tx, ty = sx + math.cos(a) * 0.18, sy + math.sin(a) * 0.18
            bm_branch_tube(bm, [(sx, sy, 0.0), ((sx + tx) * 0.5, (sy + ty) * 0.5, h_s * 0.55), (tx, ty, h_s)], [0.016, 0.013, 0.008], segs=5, mi=0)
            bm_branch_tube(bm, [(tx, ty, h_s - 0.34), (tx, ty, h_s - 0.08)], [0.036, 0.034], segs=7, mi=2)
        # 9 broad sculpted emerald lotus lily pads (`接天莲叶`) + 5 blooming pink Song lotus flowers (`红莲`)!
        for pi in range(9):
            a = (pi / 9.0) * math.tau + 0.35
            r_p = rng.uniform(0.55, 1.55)
            px, py = math.cos(a) * r_p, math.sin(a) * r_p
            pz = rng.uniform(0.08, 0.38)
            pad_r = rng.uniform(0.24, 0.38)
            bm_branch_tube(bm, [(px * 0.85, py * 0.85, 0.0), (px, py, pz)], [0.014, 0.011], segs=5, mi=0)
            m_pad_tf = Matrix.Translation((px, py, pz)) @ Matrix.Rotation(rng.uniform(-0.15, 0.15), 4, "X") @ Matrix.Diagonal((pad_r, pad_r, 0.045, 1.0))
            res = bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=11, radius1=0.62, radius2=1.0, depth=1.0, matrix=m_pad_tf)
            pvs = set(res["verts"])
            for f in bm.faces:
                if all(v in pvs for v in f.verts):
                    f.material_index = 3
        for fi in range(5):
            a = (fi / 5.0) * math.tau + 0.72
            r_f = rng.uniform(0.45, 1.28)
            fx, fy = math.cos(a) * r_f, math.sin(a) * r_f
            fz = rng.uniform(0.42, 0.74)
            bm_branch_tube(bm, [(fx * 0.88, fy * 0.88, 0.0), (fx, fy, fz)], [0.015, 0.011], segs=5, mi=0)
            bm_flower_cup(bm, (fx, fy, fz), rng.uniform(0.14, 0.19), mi_petal=4, mi_core=5, petals=8, yaw_off=rng.uniform(0, 6.28))
        finalize_and_export(bm, mats, "BotaniqLotusReedCluster", uv_scale=1.2, skip_uv_mi={1})
    else:
        raise SystemExit(f"Unknown M73 Botaniq asset_key: {asset_key}")


def run_orchestrator() -> int:
    if not BLENDER_EXE.is_file():
        print(f"[m73] ERROR: Blender 5.3.0 not found at {BLENDER_EXE}", file=sys.stderr)
        return 1
    t0 = time.perf_counter()
    wall_epoch = time.time()
    generate_botaniq_pbr_kit()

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
            raise RuntimeError(
                f"M73 Botaniq worker `{key}` failed (rc={res.returncode}):\n{res.stdout[-1200:]}\n{res.stderr[-1200:]}"
            )
        if not out_glb.is_file() or out_glb.stat().st_mtime < wall_epoch - 1.0:
            raise RuntimeError(f"M73 Botaniq worker `{key}` did not write fresh output at {out_glb}")
        return key, out_glb, round(time.perf_counter() - wt, 2)

    results = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
        for key, out_glb, sec in pool.map(invoke_worker, ASSET_SPECS):
            info = audit_glb(out_glb)
            info["key"] = key
            info["bake_s"] = sec
            results.append(info)
            print(
                f"[m73] PASS {info['file']:<42} | {info['size_kib']:>6.1f} KiB | "
                f"{info['triangles']:>5} tris | {info['packed_images']:>2} tex | mask={info['mask_materials']} | y={info['bounds_y']} | {sec:.2f}s"
            )

    wall_s = round(time.perf_counter() - t0, 2)
    sum_s = round(sum(r["bake_s"] for r in results), 2)
    manifest = {
        "milestone": "M73",
        "pipeline": "Parallel Blender 5.3.0 Botaniq-Grade Northern Song Vegetation & Flora GLB Bakery",
        "asset_count": len(results),
        "wall_seconds": wall_s,
        "cumulative_worker_seconds": sum_s,
        "parallel_speedup": round(sum_s / max(wall_s, 0.01), 2),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(
        f"[m73] ALL {len(results)} Botaniq hero vegetation GLBs baked & audited in {wall_s:.2f}s wall "
        f"({manifest['parallel_speedup']:.2f}x) -> {MANIFEST_PATH}"
    )
    return 0


if __name__ == "__main__":
    if "--worker" in sys.argv:
        idx = sys.argv.index("--worker")
        run_worker(sys.argv[idx + 1], Path(sys.argv[idx + 2]))
    else:
        raise SystemExit(run_orchestrator())
