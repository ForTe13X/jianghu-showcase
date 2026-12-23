#!/usr/bin/env python3
"""
Wave-5 A4 — Reproducible Blender 5.2.2 LTS PBR Texturing Pipeline for Flat-Color Song GLBs.

Upgrades all 13 previously untextured flat-color active GLBs to full glTF 2.0 PBR
(PoT 256x256 embedded Albedo sRGB + OpenGL +Y Normal + packed ORM [AO/Roughness/Metallic]
+ MikkTSpace TANGENT attributes, zero external URIs, exact pivots/scales/material names preserved):

  - `chargen_v2/song_citizen_72j_base.glb` (delegated to pure-stdlib `tools/gen_chargen_v2_rig_glb.py`
    to preserve bit-exact deterministic SHA-256 & 72-joint / 8-morph schema parity)
  - 6 Weapons: `weapon_{dadao,jian,qiang,shuangbi,tiegon,tieshan}.glb`
  - 5 Hero Armor / Coiffure: `hero_{shanwen_cuirass,pauldron_l,pauldron_r,waist_tassets,jade_crown_coiffure}.glb`
  - 1 Gastronomy Prop: `m39_gastronomy/song_lacquer_foodbox.glb`

Usage:
  python tools/art/texture_flat_glbs.py                    # Upgrade all 13 GLBs + run binary audit
  python tools/art/texture_flat_glbs.py --audit            # Read-only binary audit of all 13 GLBs
  python tools/art/texture_flat_glbs.py --contact-sheet <out.png> --before-dir E:\\tmp\\wave5_before_glbs

All temporary scratch PNGs stay strictly under `E:\\tmp\\jianghu_flat_pbr_tex` (never C:).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import shutil
import struct
import subprocess
import sys
import zlib
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[2]
MODELS_ROOT = REPO_ROOT / "rust" / "assets" / "models"
SCRATCH_DIR = Path(r"E:\tmp\jianghu_flat_pbr_tex")
TEX_SIZE = 256

STATIC_FLAT_GLBS: tuple[str, ...] = (
    "weapon_dadao.glb",
    "weapon_jian.glb",
    "weapon_qiang.glb",
    "weapon_shuangbi.glb",
    "weapon_tiegon.glb",
    "weapon_tieshan.glb",
    "hero_shanwen_cuirass.glb",
    "hero_pauldron_l.glb",
    "hero_pauldron_r.glb",
    "hero_waist_tassets.glb",
    "hero_jade_crown_coiffure.glb",
    "m39_gastronomy/song_lacquer_foodbox.glb",
)

ALL_TARGET_GLBS: tuple[str, ...] = (
    "chargen_v2/song_citizen_72j_base.glb",
    *STATIC_FLAT_GLBS,
)

# Canonical material specs: mat_name -> (archetype, linear_rgb, metallic, roughness, normal_strength)
# Stored explicitly so re-running is 100% idempotent with zero color drift.
MATERIAL_SPECS: dict[str, tuple[str, tuple[float, float, float], float, float, float]] = {
    # Weapons
    "SabreBrass": ("chased_gold", (0.74, 0.56, 0.22), 0.88, 0.28, 0.55),
    "RedGrip": ("silk_cord", (0.50, 0.13, 0.10), 0.00, 0.76, 1.15),
    "SabreSteel": ("forged_steel", (0.74, 0.78, 0.82), 0.90, 0.24, 0.45),
    "ForgedSteel": ("forged_steel", (0.82, 0.87, 0.94), 0.94, 0.18, 0.40),
    "GripWrap": ("silk_cord", (0.16, 0.22, 0.30), 0.00, 0.78, 1.15),
    "SwordBronze": ("chased_gold", (0.76, 0.60, 0.26), 0.88, 0.26, 0.55),
    "SwordTassel": ("silk_brocade", (0.76, 0.14, 0.12), 0.00, 0.70, 0.90),
    "SpearCollar": ("chased_gold", (0.78, 0.62, 0.25), 0.88, 0.26, 0.55),
    "CrimsonHorsehair": ("ink_hair", (0.76, 0.12, 0.10), 0.00, 0.74, 0.95),
    "WaxedAshShaft": ("ash_wood", (0.44, 0.29, 0.16), 0.00, 0.54, 0.65),
    "SpearSteel": ("forged_steel", (0.86, 0.90, 0.96), 0.95, 0.18, 0.38),
    "DaggerSteel": ("forged_steel", (0.58, 0.64, 0.72), 0.94, 0.20, 0.45),
    "ShadowGrip": ("silk_cord", (0.14, 0.14, 0.18), 0.00, 0.78, 1.15),
    "JadeRing": ("imperial_jade", (0.34, 0.74, 0.58), 0.00, 0.22, 0.25),
    "DragonBand": ("chased_gold", (0.78, 0.62, 0.24), 0.90, 0.24, 0.58),
    "JadeBambooStaff": ("jade_bamboo", (0.22, 0.46, 0.30), 0.00, 0.36, 0.65),
    "InkLandscapeFan": ("ink_fan", (0.86, 0.84, 0.76), 0.00, 0.60, 0.25),
    "FanRivet": ("chased_gold", (0.80, 0.64, 0.26), 0.88, 0.24, 0.50),
    "FanSteelRib": ("forged_steel", (0.76, 0.80, 0.88), 0.92, 0.20, 0.40),
    # Hero Armor & Jade Crown Coiffure
    "GildedBrassTrim": ("chased_gold", (0.78, 0.60, 0.22), 0.92, 0.24, 0.55),
    "SilkTrimCord": ("silk_brocade", (0.56, 0.11, 0.09), 0.00, 0.62, 0.90),
    "ShanwenSteel": ("shanwen_armor", (0.28, 0.31, 0.36), 0.88, 0.30, 1.05),
    "ImperialJade": ("imperial_jade", (0.24, 0.62, 0.46), 0.00, 0.20, 0.25),
    "SaddleBaldric": ("saddle_leather", (0.26, 0.14, 0.08), 0.00, 0.56, 0.95),
    "PauldronGold": ("chased_gold", (0.80, 0.62, 0.24), 0.92, 0.24, 0.55),
    "PauldronSteel": ("shanwen_armor", (0.30, 0.34, 0.40), 0.90, 0.28, 1.05),
    "PauldronSilk": ("silk_brocade", (0.58, 0.12, 0.10), 0.00, 0.64, 0.90),
    "BeltGold": ("chased_gold", (0.80, 0.62, 0.24), 0.92, 0.24, 0.55),
    "YupeiJade": ("imperial_jade", (0.28, 0.72, 0.54), 0.00, 0.18, 0.25),
    "SashCrimson": ("silk_brocade", (0.60, 0.11, 0.09), 0.00, 0.62, 0.90),
    "WarBeltLeather": ("saddle_leather", (0.24, 0.13, 0.08), 0.00, 0.54, 0.95),
    "TassetSteel": ("shanwen_armor", (0.28, 0.31, 0.36), 0.88, 0.30, 1.05),
    "filigree_gold": ("chased_gold", (0.86, 0.68, 0.24), 0.88, 0.24, 0.58),
    "song_ink_hair": ("ink_hair", (0.055, 0.055, 0.065), 0.00, 0.46, 0.85),
    "imperial_celadon_jade": ("imperial_jade", (0.28, 0.64, 0.52), 0.00, 0.18, 0.25),
    # Song Lacquer Foodbox
    "BrassClasp": ("chased_gold", (0.86, 0.66, 0.22), 0.90, 0.22, 0.50),
    "EbonyLacquer": ("ebony_lacquer", (0.05, 0.04, 0.04), 0.00, 0.18, 0.22),
    "CinnabarLacquer": ("cinnabar_lacquer", (0.58, 0.07, 0.05), 0.00, 0.18, 0.48),
}


def resolve_blender_exe() -> Path:
    """Resolve Blender 5.x portably via BLENDER_EXE, PATH, or standard install locations."""
    env_val = os.environ.get("BLENDER_EXE", "").strip()
    if env_val and Path(env_val).is_file():
        return Path(env_val)
    found = shutil.which("blender")
    if found:
        return Path(found)
    for cand in (
        Path(r"D:\Program Files\Blender\blender.exe"),
        Path(r"C:\Program Files\Blender Foundation\Blender 5.2\blender.exe"),
        Path(r"C:\Program Files\Blender Foundation\Blender 5.0\blender.exe"),
    ):
        if cand.is_file():
            return cand
    raise FileNotFoundError(
        "Blender executable not found. Set BLENDER_EXE or install Blender on D:\\Program Files\\Blender."
    )


def _lin_to_srgb(c: float) -> float:
    c = max(0.0, min(1.0, c))
    if c <= 0.0031308:
        return c * 12.92
    return 1.055 * (c ** (1.0 / 2.4)) - 0.055


def _encode_png_rgb(width: int, height: int, rgb_bytes: bytes) -> bytes:
    """Deterministic 8-bit RGB PNG encoder using stdlib zlib."""
    stride = width * 3
    raw = b"".join(b"\x00" + rgb_bytes[y * stride : (y + 1) * stride] for y in range(height))

    def chunk(tag: bytes, payload: bytes) -> bytes:
        crc = zlib.crc32(tag + payload) & 0xFFFFFFFF
        return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    idat = zlib.compress(raw, level=6)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", idat) + chunk(b"IEND", b"")


def _png_dimensions(png_bytes: bytes) -> tuple[int, int]:
    if len(png_bytes) < 24 or png_bytes[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("Not a valid PNG buffer")
    w, h = struct.unpack_from(">II", png_bytes, 16)
    return int(w), int(h)


def _is_pot(n: int) -> bool:
    return n > 0 and (n & (n - 1)) == 0


def audit_target_glbs(models_root: Path = MODELS_ROOT) -> tuple[bool, list[str], list[dict[str, Any]]]:
    """Read-only binary audit of all 13 target GLBs (0 flat materials, PoT PNGs, TANGENTs, 0 external URIs)."""
    errors: list[str] = []
    summaries: list[dict[str, Any]] = []

    for rel in ALL_TARGET_GLBS:
        path = models_root / rel
        if not path.is_file():
            errors.append(f"{rel}: file missing")
            continue
        raw = path.read_bytes()
        magic, version, total_len = struct.unpack_from("<III", raw, 0)
        if magic != 0x46546C67 or version != 2 or total_len != len(raw):
            errors.append(f"{rel}: invalid GLB header")
            continue
        jlen, jtype = struct.unpack_from("<II", raw, 12)
        if jtype != 0x4E4F534A:
            errors.append(f"{rel}: invalid JSON chunk")
            continue
        doc = json.loads(raw[20 : 20 + jlen].decode("utf-8"))
        c1_off = 20 + jlen
        c1_len, c1_type = struct.unpack_from("<II", raw, c1_off)
        blob = raw[c1_off + 8 : c1_off + 8 + c1_len] if c1_type == 0x004E4942 else b""

        mats = doc.get("materials", [])
        imgs = doc.get("images", [])
        bvs = doc.get("bufferViews", [])
        flat_mats = []
        missing_orm = []
        missing_norm = []
        for m in mats:
            pbr = m.get("pbrMetallicRoughness", {})
            if "baseColorTexture" not in pbr:
                flat_mats.append(m.get("name", "<unnamed>"))
            if "metallicRoughnessTexture" not in pbr:
                missing_orm.append(m.get("name", "<unnamed>"))
            if "normalTexture" not in m:
                missing_norm.append(m.get("name", "<unnamed>"))

        ext_uris = [im.get("uri") for im in imgs if im.get("uri")]
        non_pot = []
        img_dims = set()
        for im in imgs:
            if "bufferView" in im:
                bv = bvs[im["bufferView"]]
                off = bv.get("byteOffset", 0)
                img_data = blob[off : off + bv["byteLength"]]
                if img_data[:8] == b"\x89PNG\r\n\x1a\n":
                    w, h = _png_dimensions(img_data)
                    img_dims.add((w, h))
                    if not (_is_pot(w) and _is_pot(h)):
                        non_pot.append((im.get("name", "?"), w, h))

        missing_tangents = 0
        total_prims = 0
        for mesh in doc.get("meshes", []):
            for prim in mesh.get("primitives", []):
                total_prims += 1
                if "TANGENT" not in prim.get("attributes", {}):
                    missing_tangents += 1

        if flat_mats:
            errors.append(f"{rel}: flat materials without baseColorTexture: {flat_mats}")
        if missing_orm:
            errors.append(f"{rel}: materials without metallicRoughnessTexture: {missing_orm}")
        if missing_norm:
            errors.append(f"{rel}: materials without normalTexture: {missing_norm}")
        if ext_uris:
            errors.append(f"{rel}: external image URIs forbidden: {ext_uris}")
        if non_pot:
            errors.append(f"{rel}: non-PoT embedded PNGs: {non_pot}")
        if missing_tangents > 0:
            errors.append(f"{rel}: {missing_tangents}/{total_prims} primitives missing TANGENT")

        summaries.append(
            {
                "rel": rel,
                "kib": round(len(raw) / 1024.0, 1),
                "mats": len(mats),
                "imgs": len(imgs),
                "dims": sorted(img_dims),
                "prims": total_prims,
                "missing_tangents": missing_tangents,
            }
        )

    return len(errors) == 0, errors, summaries


# ---------------------------------------------------------------------------
# Vectorized NumPy Song PBR Texture Generator (runs inside Blender 5.2.2 Python)
# ---------------------------------------------------------------------------


def _generate_material_maps_numpy(
    mat_name: str,
    archetype: str,
    linear_rgb: tuple[float, float, float],
    metallic: float,
    roughness: float,
    normal_strength: float,
    size: int = TEX_SIZE,
) -> tuple[bytes, bytes, bytes]:
    import numpy as np

    seed = int.from_bytes(hashlib.sha256(mat_name.encode("utf-8")).digest()[:4], "little")
    y_idx, x_idx = np.mgrid[0:size, 0:size]
    u = (x_idx.astype(np.float32) + 0.5) / float(size)
    v = (y_idx.astype(np.float32) + 0.5) / float(size)
    tau = np.float32(2.0 * math.pi)

    def vnoise_tile(period: int, s_off: int) -> np.ndarray:
        fx = u * period
        fy = v * period
        ix = np.floor(fx).astype(np.int64)
        iy = np.floor(fy).astype(np.int64)
        tx = (fx - ix).astype(np.float32)
        ty = (fy - iy).astype(np.float32)
        sx = tx * tx * (3.0 - 2.0 * tx)
        sy = ty * ty * (3.0 - 2.0 * ty)

        def h2(px: np.ndarray, py: np.ndarray) -> np.ndarray:
            qx = (px % period).astype(np.uint64)
            qy = (py % period).astype(np.uint64)
            s = np.uint64((seed + s_off) & 0xFFFFFFFF)
            h = (qx * np.uint64(374761393) + qy * np.uint64(668265263) + s * np.uint64(1442695041)) & np.uint64(0xFFFFFFFF)
            h = ((h ^ (h >> np.uint64(13))) * np.uint64(1274126177)) & np.uint64(0xFFFFFFFF)
            h = (h ^ (h >> np.uint64(16))) & np.uint64(0xFFFFFFFF)
            return (h & np.uint64(0xFFFFFF)).astype(np.float32) / np.float32(16777216.0)

        c00 = h2(ix, iy)
        c10 = h2(ix + 1, iy)
        c01 = h2(ix, iy + 1)
        c11 = h2(ix + 1, iy + 1)
        return (c00 + (c10 - c00) * sx) * (1.0 - sy) + (c01 + (c11 - c01) * sx) * sy

    def fbm(base_p: int, s_off: int) -> np.ndarray:
        return (
            vnoise_tile(base_p, s_off) * 0.54
            + vnoise_tile(base_p * 2, s_off + 19) * 0.30
            + vnoise_tile(base_p * 4, s_off + 53) * 0.16
        )

    nc = fbm(8, 11)
    nf = vnoise_tile(32, 71)
    nm = vnoise_tile(64, 137)

    # Convert original glTF linear baseColorFactor -> sRGB anchor so baked Albedo matches original look
    sr, sg, sb = (_lin_to_srgb(linear_rgb[0]), _lin_to_srgb(linear_rgb[1]), _lin_to_srgb(linear_rgb[2]))
    base = np.stack(
        [np.full((size, size), sr, dtype=np.float32),
         np.full((size, size), sg, dtype=np.float32),
         np.full((size, size), sb, dtype=np.float32)],
        axis=-1,
    )

    ao = np.full((size, size), 0.92, dtype=np.float32)
    rgh = np.full((size, size), roughness, dtype=np.float32)
    met = np.full((size, size), metallic, dtype=np.float32)
    height = np.full((size, size), 0.5, dtype=np.float32)
    col = base.copy()

    if archetype == "shanwen_armor":
        # Authentic Song `山文甲` interlocking mountain-pattern lamellar steel plates (refined scale)
        row_shift = np.floor(v * 16.0) % 2.0
        gx_s = (u * 16.0 + 0.5 * row_shift) % 1.0
        gy = (v * 16.0) % 1.0
        dx = np.abs(gx_s - 0.5)
        dy = np.abs(gy - 0.5)
        ridge_v = np.exp(-((dx / 0.11) ** 2)) * np.clip(1.0 - gy * 1.15, 0.0, 1.0)
        ridge_diag = np.exp(-(((np.abs(dx - dy * 0.88)) / 0.11) ** 2))
        bevel = np.clip(np.maximum(ridge_v, ridge_diag), 0.0, 1.0)
        grout = np.clip(np.maximum(np.exp(-((dx - 0.47) / 0.042) ** 2), np.exp(-((dy - 0.47) / 0.042) ** 2)), 0.0, 1.0)
        plate = np.clip(0.54 + 0.22 * bevel - 0.24 * grout + (nf - 0.5) * 0.05, 0.0, 1.0)
        height = plate
        shade = 0.84 + 0.22 * bevel - 0.18 * grout + (nc - 0.5) * 0.08
        col = np.clip(base * shade[..., None] + (bevel * 0.032)[..., None], 0.0, 1.0)
        ao = np.clip(0.76 + 0.24 * plate, 0.62, 1.0)
        rgh = np.clip(roughness - 0.07 * bevel + 0.12 * grout + (nf - 0.5) * 0.05, 0.16, 0.72)
        met = np.clip(metallic * (1.0 - 0.26 * grout), 0.45, 0.96)

    elif archetype == "forged_steel":
        # Sleek pattern-welded Damascus Song steel: fine folded waves + smooth whetstone brushing
        wave = 0.5 + 0.5 * np.sin((u * 14.0 + nc * 2.6 + np.sin(v * 4.0 * tau) * 0.35) * tau)
        brush = 0.5 + 0.5 * np.sin((v * 72.0 + (nf - 0.5) * 1.2) * tau)
        height = np.clip(0.50 + (wave - 0.5) * 0.14 + (brush - 0.5) * 0.08 + (nm - 0.5) * 0.06, 0.0, 1.0)
        shade = 0.90 + wave * 0.12 + (brush - 0.5) * 0.05 + (nc - 0.5) * 0.06
        col = np.clip(base * shade[..., None], 0.0, 1.0)
        ao = np.clip(0.88 + 0.12 * wave, 0.78, 1.0)
        rgh = np.clip(roughness + (0.5 - wave) * 0.05 + (0.5 - brush) * 0.03 + (nf - 0.5) * 0.04, 0.12, 0.55)
        met = np.clip(metallic - (1.0 - wave) * 0.03, 0.80, 0.98)

    elif archetype == "chased_gold":
        # Refined antique Song gilded bronze/brass with fine brushed lustre & subtle chased filigree
        du = (u * 10.0) % 1.0 - 0.5
        dv = (v * 10.0) % 1.0 - 0.5
        rad = np.sqrt(du * du + dv * dv)
        ang = np.arctan2(dv, du)
        scroll = np.exp(-((rad - 0.28 - 0.05 * np.sin(ang * 4.0)) / 0.08) ** 2)
        brush = 0.5 + 0.5 * np.sin((u * 64.0 + (nf - 0.5) * 1.2) * tau)
        height = np.clip(0.48 + scroll * 0.18 + (brush - 0.5) * 0.08 + (nc - 0.5) * 0.08, 0.0, 1.0)
        patina = np.clip(1.0 - scroll * 0.65 - nc * 0.45, 0.0, 1.0)
        shade = 0.90 + scroll * 0.12 + (brush - 0.5) * 0.05 + (nc - 0.5) * 0.07
        col = np.clip(base * shade[..., None], 0.0, 1.0)
        col = col * (1.0 - 0.14 * patina[..., None]) + np.array([0.24, 0.20, 0.10], dtype=np.float32) * (0.14 * patina[..., None])
        ao = np.clip(0.82 + 0.18 * height, 0.68, 1.0)
        rgh = np.clip(roughness - 0.05 * scroll + 0.10 * patina + (nf - 0.5) * 0.04, 0.16, 0.58)
        met = np.clip(metallic * (1.0 - 0.12 * patina), 0.72, 0.98)

    elif archetype == "imperial_jade":
        # Luminous Song nephrite/celadon jade with soft mineral clouds & fine Ru-ware crackle
        cloud = fbm(4, 307)
        vein = np.exp(-((np.abs(np.sin((u * 3.0 + v * 2.0 + nc * 1.8) * tau)) / 0.045) ** 2))
        height = np.clip(0.55 - vein * 0.22 + (cloud - 0.5) * 0.16 + (nf - 0.5) * 0.06, 0.0, 1.0)
        shade = 0.82 + cloud * 0.26 + vein * 0.14
        col = np.clip(base * shade[..., None], 0.0, 1.0)
        col = np.clip(col + np.array([0.06, 0.09, 0.07], dtype=np.float32) * vein[..., None], 0.0, 1.0)
        ao = np.clip(0.88 + 0.12 * cloud - 0.08 * vein, 0.72, 1.0)
        rgh = np.clip(roughness + 0.08 * vein + (0.5 - cloud) * 0.06, 0.12, 0.45)
        met = np.zeros((size, size), dtype=np.float32)

    elif archetype == "silk_cord":
        # Tightly wound diagonal weapon hilt cord wrap (`缠柄丝绳`)
        diag_a = 0.5 + 0.5 * np.sin((u * 14.0 + v * 28.0) * tau)
        diag_b = 0.5 + 0.5 * np.sin((u * 14.0 - v * 28.0) * tau)
        braid = np.maximum(diag_a, diag_b)
        fiber = 0.5 + 0.5 * np.sin((u * 64.0 + v * 32.0) * tau)
        height = np.clip(0.28 + braid * 0.48 + fiber * 0.16 + (nf - 0.5) * 0.08, 0.0, 1.0)
        shade = 0.72 + braid * 0.34 + fiber * 0.08 + (nc - 0.5) * 0.10
        col = np.clip(base * shade[..., None], 0.0, 1.0)
        ao = np.clip(0.62 + 0.38 * braid, 0.48, 1.0)
        rgh = np.clip(roughness + (0.5 - braid) * 0.14 + (0.5 - fiber) * 0.06, 0.48, 0.94)
        met = np.zeros((size, size), dtype=np.float32)

    elif archetype == "silk_brocade":
        # Woven Song silk twill with subtle gold-thread damask motif
        twill = 0.5 + 0.5 * np.sin((u * 40.0 + v * 40.0) * tau)
        weft = 0.5 + 0.5 * np.sin(v * 64.0 * tau)
        du = (u * 4.0) % 1.0 - 0.5
        dv = (v * 4.0) % 1.0 - 0.5
        rad = np.sqrt(du * du + dv * dv)
        damask = np.exp(-((rad - 0.24) / 0.07) ** 2)
        height = np.clip(0.40 + twill * 0.26 + weft * 0.14 + damask * 0.20, 0.0, 1.0)
        shade = 0.80 + twill * 0.16 + damask * 0.16 + (nc - 0.5) * 0.10
        col = np.clip(base * shade[..., None] + np.array([0.08, 0.06, 0.02], dtype=np.float32) * damask[..., None], 0.0, 1.0)
        ao = np.clip(0.74 + 0.20 * twill + 0.06 * damask, 0.58, 1.0)
        rgh = np.clip(roughness - 0.12 * damask + (0.5 - twill) * 0.08, 0.34, 0.90)
        met = np.clip(damask * 0.18, 0.0, 0.25)

    elif archetype == "ink_fan":
        # Smooth handmade mulberry Xuan-paper (`宣纸`) + misty Northern Song shan-shui ink wash
        paper_tex = nc * 0.55 + nf * 0.30 + nm * 0.15
        # Soft horizontal paper deckle fiber (no checkerboard waffle!)
        fib = 0.5 + 0.5 * np.sin((v * 42.0 + nc * 2.4) * tau)
        # Layered ink mountain peaks oriented cleanly for Blender/glTF top-down V
        vy = 1.0 - v
        ridge_far = 0.68 + 0.12 * np.sin(u * tau * 1.5 + 0.4) + 0.05 * np.sin(u * tau * 3.5) + (nc - 0.5) * 0.06
        ridge_mid = 0.48 + 0.11 * np.sin(u * tau * 2.0 + 2.2) + 0.04 * np.cos(u * tau * 4.5) + (nf - 0.5) * 0.04
        mtn_far = np.clip((ridge_far - vy) * 14.0, 0.0, 1.0) * np.clip((vy - 0.36) * 5.0, 0.0, 1.0)
        mtn_mid = np.clip((ridge_mid - vy) * 18.0, 0.0, 1.0) * np.clip((vy - 0.16) * 6.0, 0.0, 1.0)
        # Subtle mist band & vermilion Song scholar seal
        seal = ((np.abs(u - 0.78) < 0.036) & (np.abs(vy - 0.78) < 0.042)).astype(np.float32)
        paper_col = base * (0.93 + 0.10 * paper_tex + 0.02 * fib)[..., None]
        ink_far = np.array([0.44, 0.49, 0.50], dtype=np.float32)
        ink_mid = np.array([0.16, 0.19, 0.21], dtype=np.float32)
        col = paper_col * (1.0 - 0.52 * mtn_far[..., None]) + ink_far * (0.52 * mtn_far[..., None])
        col = col * (1.0 - 0.76 * mtn_mid[..., None]) + ink_mid * (0.76 * mtn_mid[..., None])
        col = col * (1.0 - 0.80 * seal[..., None]) + np.array([0.74, 0.15, 0.11], dtype=np.float32) * (0.80 * seal[..., None])
        col = np.clip(col, 0.0, 1.0)
        height = np.clip(0.50 + (paper_tex - 0.5) * 0.16 + (fib - 0.5) * 0.06, 0.0, 1.0)
        ao = np.clip(0.90 + 0.10 * paper_tex, 0.80, 1.0)
        rgh = np.clip(roughness + (0.5 - paper_tex) * 0.08 + mtn_mid * 0.08, 0.46, 0.88)
        met = np.zeros((size, size), dtype=np.float32)

    elif archetype in ("ash_wood", "jade_bamboo"):
        # Longitudinal wood grain or bamboo culm fibers + periodic node rings
        grain = 0.5 + 0.5 * np.sin((u * 26.0 + nc * 2.6) * tau)
        fine_f = 0.5 + 0.5 * np.sin((u * 84.0 + nf * 1.4) * tau)
        height = np.clip(0.45 + (grain - 0.5) * 0.28 + (fine_f - 0.5) * 0.14, 0.0, 1.0)
        shade = 0.82 + grain * 0.22 + (fine_f - 0.5) * 0.08 + (nc - 0.5) * 0.12
        if archetype == "jade_bamboo":
            node_d = np.abs(((v * 4.0) % 1.0) - 0.5)
            node_ring = np.exp(-((node_d / 0.035) ** 2))
            height = np.clip(height + node_ring * 0.30, 0.0, 1.0)
            shade = shade * (1.0 - 0.26 * node_ring)
        col = np.clip(base * shade[..., None], 0.0, 1.0)
        ao = np.clip(0.76 + 0.24 * height, 0.58, 1.0)
        rgh = np.clip(roughness + (0.5 - grain) * 0.12 + (nf - 0.5) * 0.06, 0.24, 0.84)
        met = np.zeros((size, size), dtype=np.float32)

    elif archetype == "saddle_leather":
        pebble = vnoise_tile(24, 409)
        pore = vnoise_tile(48, 433)
        stitch_line = np.exp(-(((np.abs(v - 0.14)) / 0.022) ** 2)) + np.exp(-(((np.abs(v - 0.86)) / 0.022) ** 2))
        stitch = np.clip(stitch_line, 0.0, 1.0) * (0.5 + 0.5 * np.sin(u * 36.0 * tau))
        height = np.clip(0.36 + pebble * 0.34 + pore * 0.14 + stitch * 0.24, 0.0, 1.0)
        shade = 0.78 + pebble * 0.24 + (nc - 0.5) * 0.16 + stitch * 0.14
        col = np.clip(base * shade[..., None], 0.0, 1.0)
        ao = np.clip(0.70 + 0.26 * pebble + 0.04 * nc, 0.52, 1.0)
        rgh = np.clip(roughness + (0.5 - pebble) * 0.14 - stitch * 0.08, 0.34, 0.86)
        met = np.zeros((size, size), dtype=np.float32)

    elif archetype == "ink_hair":
        sa = 0.5 + 0.5 * np.sin((u * 76.0 + (nc - 0.5) * 2.2) * tau)
        sb = 0.5 + 0.5 * np.sin((u * 132.0 + (nf - 0.5) * 1.4) * tau)
        band = np.exp(-(((v - 0.52) / 0.20) ** 2))
        height = np.clip(0.35 + sa * 0.40 + sb * 0.18 + (nc - 0.5) * 0.10, 0.0, 1.0)
        shade = 0.78 + sa * 0.24 + sb * 0.08 + band * 0.14
        col = np.clip(base * shade[..., None], 0.0, 1.0)
        ao = np.clip(0.66 + 0.28 * sa + 0.06 * sb, 0.48, 1.0)
        rgh = np.clip(roughness - 0.12 * band + (0.5 - sa) * 0.10, 0.26, 0.88)
        met = np.zeros((size, size), dtype=np.float32)

    elif archetype == "cinnabar_lacquer":
        # Sleek carved Song cinnabar lacquer (`剔红祥云纹`) with fine low-relief fret/scroll work
        du = (u * 10.0) % 1.0 - 0.5
        dv = (v * 10.0) % 1.0 - 0.5
        rad = np.sqrt(du * du + dv * dv)
        ang = np.arctan2(dv, du)
        cloud = np.exp(-((rad - 0.27 - 0.05 * np.cos(ang * 3.0)) / 0.075) ** 2)
        fret = ((np.abs(du) > 0.38) | (np.abs(dv) > 0.38)).astype(np.float32) * 0.45
        carve = np.clip(np.maximum(cloud, fret), 0.0, 1.0)
        height = np.clip(0.46 + carve * 0.22 + (nc - 0.5) * 0.06, 0.0, 1.0)
        shade = 0.86 + carve * 0.18 + (nc - 0.5) * 0.06
        col = np.clip(base * shade[..., None], 0.0, 1.0)
        ao = np.clip(0.80 + 0.20 * carve, 0.68, 1.0)
        rgh = np.clip(roughness + (1.0 - carve) * 0.08 + (nf - 0.5) * 0.03, 0.14, 0.36)
        met = np.zeros((size, size), dtype=np.float32)

    else:
        # Mirror-rubbed Song ebony wood-under-lacquer (`黑漆木胎`) — smooth satin sheen, fine micro-grain
        grain = 0.5 + 0.5 * np.sin((u * 48.0 + nc * 2.2) * tau)
        height = np.clip(0.50 + (grain - 0.5) * 0.08 + (nf - 0.5) * 0.05, 0.0, 1.0)
        shade = 0.90 + grain * 0.14 + (nc - 0.5) * 0.08
        col = np.clip(base * shade[..., None], 0.0, 1.0)
        ao = np.clip(0.88 + 0.12 * height, 0.78, 1.0)
        rgh = np.clip(roughness + (0.5 - grain) * 0.05, 0.14, 0.34)
        met = np.zeros((size, size), dtype=np.float32)

    # Sobel tangent-space normal map (OpenGL +Y up)
    tl = np.roll(np.roll(height, 1, axis=0), 1, axis=1)
    t = np.roll(height, 1, axis=0)
    tr = np.roll(np.roll(height, 1, axis=0), -1, axis=1)
    l_ = np.roll(height, 1, axis=1)
    r_ = np.roll(height, -1, axis=1)
    bl = np.roll(np.roll(height, -1, axis=0), 1, axis=1)
    b = np.roll(height, -1, axis=0)
    br = np.roll(np.roll(height, -1, axis=0), -1, axis=1)
    dx = (tr + 2.0 * r_ + br) - (tl + 2.0 * l_ + bl)
    dy = (bl + 2.0 * b + br) - (tl + 2.0 * t + tr)
    gx = np.clip(-dx * normal_strength, -2.5, 2.5)
    gy = np.clip(dy * normal_strength, -2.5, 2.5)
    inv_len = 1.0 / np.sqrt(gx * gx + gy * gy + 1.0)
    nrm = np.stack([(gx * inv_len) * 0.5 + 0.5, (gy * inv_len) * 0.5 + 0.5, inv_len * 0.5 + 0.5], axis=-1)

    orm = np.stack([ao, rgh, met], axis=-1)

    alb_u8 = np.clip(np.round(col * 255.0), 0, 255).astype(np.uint8).tobytes()
    nrm_u8 = np.clip(np.round(nrm * 255.0), 0, 255).astype(np.uint8).tobytes()
    orm_u8 = np.clip(np.round(orm * 255.0), 0, 255).astype(np.uint8).tobytes()
    return (
        _encode_png_rgb(size, size, alb_u8),
        _encode_png_rgb(size, size, nrm_u8),
        _encode_png_rgb(size, size, orm_u8),
    )


# ---------------------------------------------------------------------------
# Blender 5.2.2 LTS Worker: Texture 12 Static GLBs & Optional Contact Sheet
# ---------------------------------------------------------------------------


def _ensure_gltf_ao_group() -> Any:
    import bpy

    ng = bpy.data.node_groups.get("glTF Material Output")
    if ng is None:
        ng = bpy.data.node_groups.new("glTF Material Output", "ShaderNodeTree")
        ng.interface.new_socket(name="Occlusion", in_out="INPUT", socket_type="NodeSocketFloat")
    return ng


def _infer_spec_from_blender_mat(mat: Any) -> tuple[str, tuple[float, float, float], float, float, float]:
    if mat.name in MATERIAL_SPECS:
        return MATERIAL_SPECS[mat.name]
    # Strip Blender `.001` suffix if any
    base_name = mat.name.split(".")[0]
    if base_name in MATERIAL_SPECS:
        return MATERIAL_SPECS[base_name]
    rgb = (0.55, 0.55, 0.55)
    met = 0.0
    rgh = 0.55
    if mat.use_nodes and mat.node_tree:
        for node in mat.node_tree.nodes:
            if node.type == "BSDF_PRINCIPLED":
                bc = node.inputs["Base Color"].default_value
                rgb = (float(bc[0]), float(bc[1]), float(bc[2]))
                met = float(node.inputs["Metallic"].default_value)
                rgh = float(node.inputs["Roughness"].default_value)
                break
    arch = "forged_steel" if met > 0.5 else "silk_brocade"
    return (arch, rgb, met, rgh, 1.6)


def _wire_pbr_material_in_blender(mat: Any, tex_dir: Path) -> None:
    import bpy

    arch, lin_rgb, met, rgh, nrm_str = _infer_spec_from_blender_mat(mat)
    alb_png, nrm_png, orm_png = _generate_material_maps_numpy(
        mat.name, arch, lin_rgb, met, rgh, nrm_str, TEX_SIZE
    )
    safe = "".join(c if c.isalnum() or c in "_-" else "_" for c in mat.name)
    alb_p = tex_dir / f"{safe}_albedo.png"
    nrm_p = tex_dir / f"{safe}_normal.png"
    orm_p = tex_dir / f"{safe}_orm.png"
    alb_p.write_bytes(alb_png)
    nrm_p.write_bytes(nrm_png)
    orm_p.write_bytes(orm_png)

    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()

    out = nt.nodes.new("ShaderNodeOutputMaterial")
    out.location = (420, 0)
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.location = (120, 0)
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    # Albedo (sRGB)
    img_alb = bpy.data.images.load(str(alb_p), check_existing=False)
    img_alb.colorspace_settings.name = "sRGB"
    img_alb.pack()
    n_alb = nt.nodes.new("ShaderNodeTexImage")
    n_alb.image = img_alb
    n_alb.location = (-360, 240)
    nt.links.new(n_alb.outputs["Color"], bsdf.inputs["Base Color"])

    # Packed ORM (Non-Color: R=AO -> glTF Material Output, G=Roughness, B=Metallic)
    img_orm = bpy.data.images.load(str(orm_p), check_existing=False)
    img_orm.colorspace_settings.name = "Non-Color"
    img_orm.pack()
    n_orm = nt.nodes.new("ShaderNodeTexImage")
    n_orm.image = img_orm
    n_orm.location = (-480, -20)
    n_sep = nt.nodes.new("ShaderNodeSeparateColor")
    n_sep.location = (-180, -20)
    nt.links.new(n_orm.outputs["Color"], n_sep.inputs["Color"])
    nt.links.new(n_sep.outputs["Green"], bsdf.inputs["Roughness"])
    nt.links.new(n_sep.outputs["Blue"], bsdf.inputs["Metallic"])

    gltf_out = nt.nodes.new("ShaderNodeGroup")
    gltf_out.node_tree = _ensure_gltf_ao_group()
    gltf_out.location = (120, -320)
    nt.links.new(n_sep.outputs["Red"], gltf_out.inputs["Occlusion"])

    # Tangent-space OpenGL +Y Normal
    img_nrm = bpy.data.images.load(str(nrm_p), check_existing=False)
    img_nrm.colorspace_settings.name = "Non-Color"
    img_nrm.pack()
    n_nrm = nt.nodes.new("ShaderNodeTexImage")
    n_nrm.image = img_nrm
    n_nrm.location = (-480, -300)
    n_nmap = nt.nodes.new("ShaderNodeNormalMap")
    n_nmap.location = (-160, -300)
    n_nmap.inputs["Strength"].default_value = 0.60
    nt.links.new(n_nrm.outputs["Color"], n_nmap.inputs["Color"])
    nt.links.new(n_nmap.outputs["Normal"], bsdf.inputs["Normal"])


def _blender_texture_all_static_glbs(models_root: Path) -> None:
    import bpy

    SCRATCH_DIR.mkdir(parents=True, exist_ok=True)
    for rel in STATIC_FLAT_GLBS:
        glb_path = models_root / rel
        if not glb_path.is_file():
            raise FileNotFoundError(f"Missing target GLB: {glb_path}")

        bpy.ops.wm.read_factory_settings(use_empty=True)
        bpy.ops.import_scene.gltf(filepath=str(glb_path))

        # Preserve doubleSided and exact material names while upgrading every material to PBR textures
        mat_dir = SCRATCH_DIR / Path(rel).stem
        mat_dir.mkdir(parents=True, exist_ok=True)
        upgraded = 0
        for mat in list(bpy.data.materials):
            if mat.users == 0:
                continue
            _wire_pbr_material_in_blender(mat, mat_dir)
            upgraded += 1

        # Ensure every mesh has UV coordinates before tangent export
        for obj in bpy.data.objects:
            if obj.type == "MESH" and obj.data is not None and not obj.data.uv_layers:
                obj.data.uv_layers.new(name="UVMap")

        bpy.ops.export_scene.gltf(
            filepath=str(glb_path),
            export_format="GLB",
            export_tangents=True,
            export_texcoords=True,
            export_normals=True,
            export_materials="EXPORT",
            export_image_format="AUTO",
            export_keep_originals=False,
        )
        print(f"[texture_flat_glbs] upgraded {rel}: {upgraded} PBR materials ({glb_path.stat().st_size / 1024:.1f} KiB)")


def _blender_render_tile(glb_path: Path, out_png: Path, focus_mode: str = "full") -> None:
    import bpy
    from mathutils import Vector

    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 24
    scene.cycles.use_denoising = True
    scene.render.resolution_x = 420
    scene.render.resolution_y = 420
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.view_settings.view_transform = "AgX"

    # Warm Song studio backdrop
    world = bpy.data.worlds.new("StudioWorld")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    if bg:
        bg.inputs["Color"].default_value = (0.09, 0.10, 0.12, 1.0)
        bg.inputs["Strength"].default_value = 0.65

    bpy.ops.import_scene.gltf(filepath=str(glb_path))

    # Compute world-space AABB across all mesh objects
    pts = []
    for obj in bpy.data.objects:
        if obj.type == "MESH":
            for corner in obj.bound_box:
                pts.append(obj.matrix_world @ Vector(corner))
    if not pts:
        raise RuntimeError(f"No mesh geometry in {glb_path}")
    lo = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    hi = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    center = (lo + hi) * 0.5
    extent = hi - lo
    if focus_mode == "torso":
        # Close-up framing on 72j citizen upper torso / silk robe / collar / skin (Blender Z-up!)
        center = Vector((center.x, center.y, lo.z + extent.z * 0.62))
        radius = max(extent.x, extent.y, extent.z * 0.44) * 0.56
    else:
        radius = max(extent.length * 0.52, 0.14)

    # 3-point studio lighting showing specular normal relief & metallic sheen cleanly
    def add_light(name: str, ltype: str, loc: tuple[float, float, float], energy: float, color: tuple[float, float, float], size: float) -> None:
        ld = bpy.data.lights.new(name, type=ltype)
        ld.energy = energy
        ld.color = color
        if ltype == "AREA":
            ld.size = size
        lo_obj = bpy.data.objects.new(name, ld)
        scene.collection.objects.link(lo_obj)
        lo_obj.location = Vector(loc)
        direction = center - lo_obj.location
        lo_obj.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()

    d = radius * 2.55
    add_light("Key", "AREA", (center.x + d * 0.9, center.y - d * 1.1, center.z + d * 0.85), 115.0 * (d * d * 0.35), (1.0, 0.94, 0.85), radius * 1.3)
    add_light("Fill", "AREA", (center.x - d * 1.0, center.y - d * 0.8, center.z + d * 0.35), 42.0 * (d * d * 0.35), (0.76, 0.86, 1.0), radius * 1.8)
    add_light("Rim", "AREA", (center.x - d * 0.3, center.y + d * 1.25, center.z + d * 0.75), 85.0 * (d * d * 0.35), (1.0, 0.88, 0.72), radius * 1.2)

    # Camera angled slightly from front-3/4 (Blender glTF importer maps glTF +Z forward to Blender -Y!)
    cam_data = bpy.data.cameras.new("Cam")
    cam_data.lens = 58.0
    cam_obj = bpy.data.objects.new("Cam", cam_data)
    scene.collection.objects.link(cam_obj)
    scene.camera = cam_obj
    cam_pos = Vector((center.x + d * 0.42, center.y - d * 1.12, center.z + d * 0.24))
    cam_obj.location = cam_pos
    cam_obj.rotation_euler = (center - cam_pos).to_track_quat("-Z", "Y").to_euler()

    scene.render.filepath = str(out_png)
    bpy.ops.render.render(write_still=True)


def _blender_render_contact_sheet(before_dir: Path, after_dir: Path, out_png: Path) -> None:
    tiles_dir = SCRATCH_DIR / "contact_tiles"
    tiles_dir.mkdir(parents=True, exist_ok=True)
    showcase = [
        ("chargen_v2/song_citizen_72j_base.glb", "72J Citizen Rig", "torso"),
        ("hero_shanwen_cuirass.glb", "Shanwen Cuirass", "full"),
        ("weapon_tieshan.glb", "Ink Iron Fan", "full"),
        ("m39_gastronomy/song_lacquer_foodbox.glb", "Lacquer Foodbox", "full"),
    ]
    for idx, (rel, _label, focus) in enumerate(showcase):
        _blender_render_tile(before_dir / rel, tiles_dir / f"before_{idx}.png", focus)
        _blender_render_tile(after_dir / rel, tiles_dir / f"after_{idx}.png", focus)
    print(f"[texture_flat_glbs] rendered 8 studio tiles to {tiles_dir}")


def _stitch_contact_sheet(tiles_dir: Path, out_png: Path) -> None:
    from PIL import Image, ImageDraw

    labels = ["72J Citizen Rig", "Shanwen Cuirass", "Ink Iron Fan", "Lacquer Foodbox"]
    tw, th = 420, 420
    pad = 14
    hdr = 38
    row_lbl = 30
    w = pad + 4 * (tw + pad)
    h = hdr + 2 * (row_lbl + th + pad) + pad
    canvas = Image.new("RGB", (w, h), (18, 20, 24))
    draw = ImageDraw.Draw(canvas)
    draw.text((pad, 10), "Wave-5 A4 Flat-Color GLB PBR Texturing - BEFORE (Top) vs AFTER (Bottom)", fill=(236, 224, 196))

    for row_i, (prefix, tag, col_rgb) in enumerate([("before", "BEFORE (Flat Color)", (220, 140, 120)), ("after", "AFTER (256px PoT PBR + Tangents)", (140, 228, 172))]):
        y0 = hdr + row_i * (row_lbl + th + pad)
        for col_i, lbl in enumerate(labels):
            x0 = pad + col_i * (tw + pad)
            draw.text((x0 + 4, y0 + 6), f"{tag}: {lbl}", fill=col_rgb)
            tile = Image.open(tiles_dir / f"{prefix}_{col_i}.png").convert("RGB")
            canvas.paste(tile, (x0, y0 + row_lbl))

    out_png.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(out_png)
    print(f"[texture_flat_glbs] saved contact sheet: {out_png} ({out_png.stat().st_size / 1024:.1f} KiB)")


def main(argv: list[str] | None = None) -> int:
    # When invoked inside Blender, strip args before `--`
    raw_argv = sys.argv[1:] if argv is None else argv
    if "--" in raw_argv:
        raw_argv = raw_argv[raw_argv.index("--") + 1 :]

    parser = argparse.ArgumentParser(description="Upgrade 13 flat-color Song GLBs to embedded PoT PBR textures.")
    parser.add_argument("--audit", action="store_true", help="Read-only binary audit of all 13 GLBs.")
    parser.add_argument("--in-blender", action="store_true", help="Internal flag when executing inside Blender.")
    parser.add_argument("--models-root", type=Path, default=MODELS_ROOT)
    parser.add_argument("--contact-sheet", type=Path, default=None, help="Render before/after studio contact sheet PNG.")
    parser.add_argument("--before-dir", type=Path, default=Path(r"E:\tmp\wave5_before_glbs"))
    args = parser.parse_args(raw_argv)

    if args.in_blender:
        if args.contact_sheet is not None:
            _blender_render_contact_sheet(args.before_dir, args.models_root, args.contact_sheet)
            return 0
        _blender_texture_all_static_glbs(args.models_root)
        return 0

    if args.audit:
        ok, errs, sums = audit_target_glbs(args.models_root)
        for s in sums:
            print(
                f"  {'OK' if s['missing_tangents'] == 0 else 'FAIL'} {s['rel']:45s} "
                f"{s['kib']:6.1f} KiB mats={s['mats']} imgs={s['imgs']} dims={s['dims']} prims={s['prims']}"
            )
        if not ok:
            for e in errs:
                print(f"  [ERROR] {e}", file=sys.stderr)
            return 1
        print(f"AUDIT PASS: {len(sums)}/{len(ALL_TARGET_GLBS)} GLBs fully PBR textured, 100% PoT, 100% TANGENT.")
        return 0

    env = os.environ.copy()
    env["TEMP"] = r"E:\tmp"
    env["TMP"] = r"E:\tmp"

    if args.contact_sheet is not None:
        blender = resolve_blender_exe()
        cmd = [
            str(blender),
            "--background",
            "--factory-startup",
            "--python",
            str(Path(__file__).resolve()),
            "--",
            "--in-blender",
            "--models-root",
            str(args.models_root),
            "--before-dir",
            str(args.before_dir),
            "--contact-sheet",
            str(args.contact_sheet),
        ]
        res = subprocess.run(cmd, env=env)
        if res.returncode != 0:
            return res.returncode
        _stitch_contact_sheet(SCRATCH_DIR / "contact_tiles", args.contact_sheet)
        return 0

    # 1. Regenerate 72-joint Song citizen rig via deterministic stdlib generator
    gen_72j = REPO_ROOT / "tools" / "gen_chargen_v2_rig_glb.py"
    res72 = subprocess.run([sys.executable, str(gen_72j)], cwd=str(REPO_ROOT), env=env)
    if res72.returncode != 0:
        return res72.returncode

    # 2. Texture all 12 static GLBs via Blender 5.2.2 LTS
    blender = resolve_blender_exe()
    cmd = [
        str(blender),
        "--background",
        "--factory-startup",
        "--python",
        str(Path(__file__).resolve()),
        "--",
        "--in-blender",
        "--models-root",
        str(args.models_root),
    ]
    res = subprocess.run(cmd, env=env)
    if res.returncode != 0:
        return res.returncode

    # 3. Run strict binary audit
    ok, errs, sums = audit_target_glbs(args.models_root)
    for s in sums:
        print(
            f"  [AUDIT] {s['rel']:45s} {s['kib']:6.1f} KiB mats={s['mats']} imgs={s['imgs']} dims={s['dims']}"
        )
    if not ok:
        for e in errs:
            print(f"  [ERROR] {e}", file=sys.stderr)
        return 1
    print(f"SUCCESS: Upgraded & audited {len(sums)}/{len(ALL_TARGET_GLBS)} GLBs cleanly.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
