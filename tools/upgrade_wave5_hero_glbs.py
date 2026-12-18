#!/usr/bin/env python3
"""
M100 Track 3 — High-Fidelity Multi-Material Yingzao Fashi Hero GLB Upgrader (Wave 5A & Wave 5B).

Upgrades all 7 boxy procedural Wave 5A (M94) and Wave 5B (M96) landmark GLBs in place
(preserving exact filenames, orientation, grounded y_min = 0.0000 m, MikkTSpace tangents,
and AR7 bounding-box parity <= 5% anchored to 1.72 m human scale):

Wave 5A (`rust/assets/models/m94_wave5a_cities/`):
  1. m94_jingdezhen_dragon_kiln_chimney.glb   (1,496 -> 6,000-10,000+ tris)
  2. m94_yellow_crane_bronze_bell_tower.glb   (  932 -> 6,000-10,500+ tris)
  3. m94_lushan_white_deer_stone_gate.glb     (  436 -> 5,500- 9,500+ tris)

Wave 5B (`rust/assets/models/m96_wave5b_empire/`):
  4. m96_bianhe_double_sluice_winch.glb       (1,200 -> 6,000-10,500+ tris)
  5. m96_cangzhou_salt_granary_tower.glb      (1,188 -> 6,500-11,500+ tris)
  6. m96_luzhou_tea_horse_relay_arch.glb      (1,348 -> 6,000-10,500+ tris)
  7. m96_zigong_zhuotong_salt_derrick.glb     (1,232 -> 5,500-10,000+ tris)

All scratch caches and temporary Blender worker scripts are strictly stored under
`E:\\tmp\\jianghu\\m100_wave5_pbr_tex` (zero writes to C: or D:).
"""

from __future__ import annotations

import argparse
import concurrent.futures
import json
import math
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image

REPO_ROOT = Path(__file__).resolve().parents[1]
MODELS_ROOT = REPO_ROOT / "rust" / "assets" / "models"
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m100_wave5_pbr_tex")
PREVIEW_DIR = Path(r"E:\tmp\jianghu\m100_previews")

BLENDER_CANDIDATES = [
    Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe"),
    Path(r"H:\Dev\Blender\blender-5.3.0\blender.exe"),
    Path(r"E:\Tools\Blender\blender.exe"),
    Path(r"E:\blender\blender.exe"),
]

# Exact verified BEFORE baseline measured directly from the pre-M100 M94/M96 GLBs
# (origin/main M97 114c2345). Used as immutable reference for AR7 bounding-box parity
# and triangle density upgrade verification.
WAVE5_BEFORE_BASELINE: dict[str, dict[str, Any]] = {
    "m94_jingdezhen_dragon_kiln_chimney.glb": {
        "pack": "m94_wave5a_cities",
        "rel_path": "rust/assets/models/m94_wave5a_cities/m94_jingdezhen_dragon_kiln_chimney.glb",
        "asset_key": "jingdezhen_kiln",
        "bytes": 2473672,
        "tris": 1496,
        "verts": 2600,
        "materials": 6,
        "mr_textured_materials": 0,
        "bounds_m": [3.6000, 5.0500, 2.7000],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m94_lushan_white_deer_stone_gate.glb": {
        "pack": "m94_wave5a_cities",
        "rel_path": "rust/assets/models/m94_wave5a_cities/m94_lushan_white_deer_stone_gate.glb",
        "asset_key": "lushan_white_deer_gate",
        "bytes": 1628328,
        "tris": 436,
        "verts": 822,
        "materials": 4,
        "mr_textured_materials": 0,
        "bounds_m": [4.8600, 4.8600, 1.4644],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m94_yellow_crane_bronze_bell_tower.glb": {
        "pack": "m94_wave5a_cities",
        "rel_path": "rust/assets/models/m94_wave5a_cities/m94_yellow_crane_bronze_bell_tower.glb",
        "asset_key": "yellow_crane_bell",
        "bytes": 2080412,
        "tris": 932,
        "verts": 1608,
        "materials": 5,
        "mr_textured_materials": 0,
        "bounds_m": [3.4140, 5.0200, 3.4170],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m96_bianhe_double_sluice_winch.glb": {
        "pack": "m96_wave5b_empire",
        "rel_path": "rust/assets/models/m96_wave5b_empire/m96_bianhe_double_sluice_winch.glb",
        "asset_key": "bianhe_sluice",
        "bytes": 2286504,
        "tris": 1200,
        "verts": 2580,
        "materials": 6,
        "mr_textured_materials": 0,
        "bounds_m": [5.0000, 5.0600, 3.0000],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m96_cangzhou_salt_granary_tower.glb": {
        "pack": "m96_wave5b_empire",
        "rel_path": "rust/assets/models/m96_wave5b_empire/m96_cangzhou_salt_granary_tower.glb",
        "asset_key": "cangzhou_granary",
        "bytes": 2377132,
        "tris": 1188,
        "verts": 2616,
        "materials": 6,
        "mr_textured_materials": 0,
        "bounds_m": [4.9443, 5.2200, 4.8272],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m96_luzhou_tea_horse_relay_arch.glb": {
        "pack": "m96_wave5b_empire",
        "rel_path": "rust/assets/models/m96_wave5b_empire/m96_luzhou_tea_horse_relay_arch.glb",
        "asset_key": "luzhou_relay_arch",
        "bytes": 1997268,
        "tris": 1348,
        "verts": 2770,
        "materials": 5,
        "mr_textured_materials": 0,
        "bounds_m": [4.7800, 5.0000, 1.5120],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
    "m96_zigong_zhuotong_salt_derrick.glb": {
        "pack": "m96_wave5b_empire",
        "rel_path": "rust/assets/models/m96_wave5b_empire/m96_zigong_zhuotong_salt_derrick.glb",
        "asset_key": "zigong_derrick",
        "bytes": 1956432,
        "tris": 1232,
        "verts": 2204,
        "materials": 5,
        "mr_textured_materials": 0,
        "bounds_m": [4.0800, 5.2200, 2.2456],
        "y_min_m": 0.0,
        "has_tangents": True,
    },
}

_GLTF_COMPONENT_DTYPE: dict[int, tuple[np.dtype, int]] = {
    5120: (np.dtype("<i1"), 1),
    5121: (np.dtype("<u1"), 1),
    5122: (np.dtype("<i2"), 2),
    5123: (np.dtype("<u2"), 2),
    5125: (np.dtype("<u4"), 4),
    5126: (np.dtype("<f4"), 4),
}

_GLTF_TYPE_COMPONENTS: dict[str, int] = {
    "SCALAR": 1,
    "VEC2": 2,
    "VEC3": 3,
    "VEC4": 4,
    "MAT2": 4,
    "MAT3": 9,
    "MAT4": 16,
}


def find_blender() -> str | None:
    env_b = os.environ.get("BLENDER_EXE")
    if env_b and Path(env_b).exists():
        return env_b
    for cand in BLENDER_CANDIDATES:
        if cand.exists():
            return str(cand)
    return shutil.which("blender")


def read_glb_chunks(path: Path) -> tuple[dict[str, Any], bytes, int]:
    """Parse and validate a glTF 2.0 binary (.glb) container header and chunks."""
    raw = path.read_bytes()
    if len(raw) < 20:
        raise ValueError(f"{path.name}: file too small ({len(raw)} bytes) for glTF 2.0 header")
    magic, version, total_length = struct.unpack_from("<III", raw, 0)
    if magic != 0x46546C67:
        raise ValueError(f"{path.name}: invalid glTF magic 0x{magic:08x}")
    if version != 2:
        raise ValueError(f"{path.name}: unsupported glTF version {version}")
    if total_length != len(raw):
        raise ValueError(f"{path.name}: header length {total_length} != actual size {len(raw)}")

    c0_len, c0_type = struct.unpack_from("<II", raw, 12)
    if c0_type != 0x4E4F534A:
        raise ValueError(f"{path.name}: first chunk is not JSON (0x{c0_type:08x})")
    json_end = 20 + c0_len
    if json_end > len(raw):
        raise ValueError(f"{path.name}: JSON chunk overflows file")
    doc = json.loads(raw[20:json_end].decode("utf-8"))

    bin_blob = b""
    if json_end + 8 <= len(raw):
        c1_len, c1_type = struct.unpack_from("<II", raw, json_end)
        if c1_type != 0x004E4942:
            raise ValueError(f"{path.name}: second chunk is not BIN (0x{c1_type:08x})")
        bin_start = json_end + 8
        bin_end = bin_start + c1_len
        if bin_end > len(raw):
            raise ValueError(f"{path.name}: BIN chunk overflows file")
        bin_blob = raw[bin_start:bin_end]
    return doc, bin_blob, len(raw)


def _read_accessor(doc: dict[str, Any], bin_blob: bytes, accessor_idx: int) -> np.ndarray:
    acc = doc["accessors"][accessor_idx]
    bv = doc["bufferViews"][acc["bufferView"]]
    dtype, comp_bytes = _GLTF_COMPONENT_DTYPE[acc["componentType"]]
    num_comps = _GLTF_TYPE_COMPONENTS[acc["type"]]
    count = int(acc["count"])
    offset = int(bv.get("byteOffset", 0)) + int(acc.get("byteOffset", 0))
    elem_bytes = comp_bytes * num_comps
    stride = int(bv.get("byteStride", elem_bytes))

    if stride == elem_bytes:
        arr = np.frombuffer(bin_blob, dtype=dtype, count=count * num_comps, offset=offset)
        return arr.reshape((count, num_comps)) if num_comps > 1 else arr
    out = np.empty((count, num_comps), dtype=dtype)
    for i in range(count):
        base = offset + i * stride
        out[i] = np.frombuffer(bin_blob, dtype=dtype, count=num_comps, offset=base)
    return out if num_comps > 1 else out[:, 0]


def inspect_glb(path: Path) -> dict[str, Any]:
    """Deep-inspect a glTF 2.0 binary GLB, verifying raw vertex/normal/UV/tangent buffers."""
    doc, bin_blob, file_bytes = read_glb_chunks(path)
    meshes = doc.get("meshes", [])
    if not meshes:
        raise ValueError(f"{path.name}: contains no meshes")

    total_tris = 0
    total_verts = 0
    primitives_count = 0
    has_tangents = True
    has_normals = True
    has_uvs = True
    all_positions_finite = True
    all_normals_finite = True
    all_uvs_finite = True
    all_tangents_finite = True
    indices_in_bounds = True
    normal_len_err_max = 0.0
    normal_len_err_sum = 0.0
    normal_count = 0

    mins = np.array([1e9, 1e9, 1e9], dtype=np.float64)
    maxs = np.array([-1e9, -1e9, -1e9], dtype=np.float64)

    for mesh in meshes:
        for prim in mesh.get("primitives", []):
            primitives_count += 1
            attrs = prim.get("attributes", {})
            if "POSITION" not in attrs:
                raise ValueError(f"{path.name}: primitive missing POSITION attribute")
            pos = _read_accessor(doc, bin_blob, attrs["POSITION"]).astype(np.float64)
            vcount = int(pos.shape[0])
            total_verts += vcount
            if not np.all(np.isfinite(pos)):
                all_positions_finite = False
            else:
                mins = np.minimum(mins, pos.min(axis=0))
                maxs = np.maximum(maxs, pos.max(axis=0))

            if "indices" in prim:
                idx = _read_accessor(doc, bin_blob, prim["indices"])
                if len(idx) % 3 != 0:
                    raise ValueError(f"{path.name}: primitive index count {len(idx)} not divisible by 3")
                if len(idx) > 0 and (int(idx.min()) < 0 or int(idx.max()) >= vcount):
                    indices_in_bounds = False
                total_tris += int(len(idx) // 3)
            else:
                total_tris += vcount // 3

            if "NORMAL" in attrs:
                nrm = _read_accessor(doc, bin_blob, attrs["NORMAL"]).astype(np.float64)
                if not np.all(np.isfinite(nrm)):
                    all_normals_finite = False
                else:
                    lens = np.linalg.norm(nrm, axis=1)
                    errs = np.abs(lens - 1.0)
                    normal_len_err_max = max(normal_len_err_max, float(errs.max()))
                    normal_len_err_sum += float(errs.sum())
                    normal_count += int(len(errs))
            else:
                has_normals = False

            if "TEXCOORD_0" in attrs:
                uv = _read_accessor(doc, bin_blob, attrs["TEXCOORD_0"]).astype(np.float64)
                if not np.all(np.isfinite(uv)):
                    all_uvs_finite = False
            else:
                has_uvs = False

            if "TANGENT" in attrs:
                tan = _read_accessor(doc, bin_blob, attrs["TANGENT"]).astype(np.float64)
                if not np.all(np.isfinite(tan)):
                    all_tangents_finite = False
            else:
                has_tangents = False

    materials = doc.get("materials", [])
    mr_tex_mats = 0
    normal_tex_mats = 0
    base_tex_mats = 0
    distinct_mat_names = []
    for mat in materials:
        distinct_mat_names.append(str(mat.get("name", "unnamed")))
        pbr = mat.get("pbrMetallicRoughness", {})
        if "baseColorTexture" in pbr:
            base_tex_mats += 1
        if "metallicRoughnessTexture" in pbr:
            mr_tex_mats += 1
        if "normalTexture" in mat:
            normal_tex_mats += 1

    dims = [round(float(maxs[k] - mins[k]), 4) for k in range(3)]
    normal_len_err_mean = (normal_len_err_sum / normal_count) if normal_count > 0 else 1.0

    return {
        "file": path.name,
        "path": str(path),
        "bytes": file_bytes,
        "tris": total_tris,
        "verts": total_verts,
        "primitives": primitives_count,
        "materials": len(materials),
        "material_names": distinct_mat_names,
        "base_textured_materials": base_tex_mats,
        "normal_textured_materials": normal_tex_mats,
        "mr_textured_materials": mr_tex_mats,
        "images": len(doc.get("images", [])),
        "bounds_m": dims,
        "min_m": [round(float(x), 4) for x in mins],
        "max_m": [round(float(x), 4) for x in maxs],
        "y_min_m": round(float(mins[1]), 4),
        "has_normals": has_normals,
        "has_uvs": has_uvs,
        "has_tangents": has_tangents,
        "all_positions_finite": all_positions_finite,
        "all_normals_finite": all_normals_finite,
        "all_uvs_finite": all_uvs_finite,
        "all_tangents_finite": all_tangents_finite,
        "indices_in_bounds": indices_in_bounds,
        "normal_unit_err_mean": round(normal_len_err_mean, 6),
        "normal_unit_err_max": round(normal_len_err_max, 6),
    }


def validate_glb_upgrade(
    info: dict[str, Any],
    baseline: dict[str, Any],
    *,
    min_density_mult: float = 3.0,
    min_tris: int = 4000,
    min_materials: int = 4,
    max_aabb_rel_err: float = 0.05,
    max_ground_err_m: float = 0.02,
) -> tuple[bool, list[str], dict[str, float]]:
    """Verify an upgraded GLB against all M100 integrity, AR7 parity & density gates."""
    errors: list[str] = []
    if not info["all_positions_finite"]:
        errors.append("non-finite vertex positions")
    if not info["has_normals"] or not info["all_normals_finite"]:
        errors.append("missing or non-finite vertex normals")
    if info["normal_unit_err_max"] > 0.05 or info["normal_unit_err_mean"] > 0.01:
        errors.append(
            f"non-unit normals (mean_err={info['normal_unit_err_mean']}, max_err={info['normal_unit_err_max']})"
        )
    if not info["has_uvs"] or not info["all_uvs_finite"]:
        errors.append("missing or non-finite TEXCOORD_0 UVs")
    if not info["has_tangents"] or not info["all_tangents_finite"]:
        errors.append("missing or non-finite MikkTSpace TANGENT attributes")
    if not info["indices_in_bounds"]:
        errors.append("out-of-bounds triangle indices")
    if abs(info["y_min_m"]) > max_ground_err_m:
        errors.append(f"ungrounded base |y_min|={abs(info['y_min_m']):.4f}m > {max_ground_err_m}m")
    if info["materials"] < min_materials:
        errors.append(f"material slots {info['materials']} < {min_materials}")
    if info["mr_textured_materials"] < min_materials:
        errors.append(
            f"metallicRoughness-textured materials {info['mr_textured_materials']} < {min_materials}"
        )

    before_tris = max(1, int(baseline["tris"]))
    density_mult = info["tris"] / float(before_tris)
    if density_mult < min_density_mult:
        errors.append(f"triangle density multiplier {density_mult:.2f}x < {min_density_mult:.2f}x")
    if info["tris"] < min_tris:
        errors.append(f"triangle count {info['tris']} < hero floor {min_tris}")

    axis_errs: dict[str, float] = {}
    for axis_name, k in (("dx", 0), ("dy", 1), ("dz", 2)):
        b_dim = max(1e-4, float(baseline["bounds_m"][k]))
        a_dim = float(info["bounds_m"][k])
        rel = abs(a_dim - b_dim) / b_dim
        axis_errs[axis_name] = round(rel, 5)
        if rel > max_aabb_rel_err:
            errors.append(
                f"AR7 AABB {axis_name} drift {rel * 100:.2f}% > {max_aabb_rel_err * 100:.1f}% "
                f"(before={b_dim:.3f}m, after={a_dim:.3f}m)"
            )
    axis_errs["max_rel_err"] = max(axis_errs["dx"], axis_errs["dy"], axis_errs["dz"])
    axis_errs["density_mult"] = round(density_mult, 2)
    return (len(errors) == 0), errors, axis_errs


# ---------------------------------------------------------------------------
# Phase 1: Multi-Octave 2D-FFT Micro-PBR Texture Kit (Albedo + Scharr Normal + ORM)
# ---------------------------------------------------------------------------

def generate_m100_pbr_kit(tex_dir: Path = TEX_CACHE_DIR) -> list[str]:
    """Generate 15 PoT Northern Song PBR triples (512px Albedo + 256px Normal + 256px ORM)."""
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

    def clamp_song_saturation(rgb01: np.ndarray, max_sat: float = 0.60) -> np.ndarray:
        """Enforce museum Northern Song mineral saturation ceiling (S <= 0.65)."""
        cmax = np.max(rgb01, axis=-1, keepdims=True)
        cmin = np.min(rgb01, axis=-1, keepdims=True)
        sat = np.where(cmax > 1e-5, (cmax - cmin) / np.maximum(cmax, 1e-5), 0.0)
        scale = np.where(sat > max_sat, max_sat / np.maximum(sat, 1e-5), 1.0)
        gray = cmax
        return np.clip(gray - (gray - rgb01) * scale, 0.03, 0.94)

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
            tex_dir / f"{name}_albedo.jpg", format="JPEG", quality=92, subsampling=0, optimize=True
        )
        h_ds = (
            np.asarray(
                Image.fromarray(
                    np.clip(height01 * 255.0 + 0.5, 0, 255).astype(np.uint8), "L"
                ).resize((256, 256), Image.Resampling.BILINEAR),
                dtype=np.float32,
            )
            / 255.0
        )
        Image.fromarray(scharr_normal_u8(h_ds, norm_str), "RGB").save(
            tex_dir / f"{name}_normal.png", format="PNG", optimize=True
        )
        orm = np.stack(
            [
                np.clip(ao01, 0.18, 1.0),
                np.clip(rough01, 0.12, 0.98),
                np.clip(metal01, 0.0, 1.0),
            ],
            axis=-1,
        )
        orm_u8 = np.clip(orm * 255.0 + 0.5, 0, 255).astype(np.uint8)
        Image.fromarray(orm_u8, "RGB").resize((256, 256), Image.Resampling.BILINEAR).save(
            tex_dir / f"{name}_orm.png", format="PNG", optimize=True
        )

    stems: list[str] = []

    # 1. Kiln-Fired Sooty Refractory Brick (`景德窑耐火青红砖`)
    m_mac = fft_noise(2.0, 18.0, 2.0, 10001)
    m_grit = fft_noise(36.0, 220.0, 0.85, 10002)
    row = np.floor(yy * 14.0)
    col = (xx * 7.0 + (row % 2) * 0.5) % 1.0
    fy = (yy * 14.0) % 1.0
    mortar = ((col < 0.055) | (col > 0.945) | (fy < 0.085) | (fy > 0.915)).astype(np.float32)
    soot = np.clip((0.58 - m_mac) * 1.4, 0.0, 0.42)
    h_brick = np.clip(0.64 * (1.0 - mortar) + 0.20 * m_grit + 0.16 * m_mac, 0.0, 1.0)
    rgb_brick = np.stack(
        [
            (0.46 + 0.14 * (m_mac - 0.5) + 0.09 * (m_grit - 0.5) - 0.16 * soot) * (1.0 - 0.35 * mortar) + 0.24 * mortar,
            (0.30 + 0.10 * (m_mac - 0.5) + 0.07 * (m_grit - 0.5) - 0.12 * soot) * (1.0 - 0.35 * mortar) + 0.23 * mortar,
            (0.24 + 0.08 * (m_mac - 0.5) + 0.06 * (m_grit - 0.5) - 0.10 * soot) * (1.0 - 0.35 * mortar) + 0.21 * mortar,
        ],
        axis=-1,
    )
    save_triple(
        "kiln_brick",
        rgb_brick,
        h_brick,
        1.0 - 0.50 * mortar - 0.16 * soot,
        0.78 + 0.14 * mortar + 0.08 * (m_grit - 0.5) + 0.06 * soot,
        np.zeros_like(h_brick),
        8.2,
    )
    stems.append("kiln_brick")

    # 2. Jingdezhen Qingbai Shadow-Blue Porcelain (`影青瓷釉`, glazed craquelure)
    q_mac = fft_noise(2.0, 14.0, 2.2, 10011)
    q_crk = fft_noise(20.0, 95.0, 1.1, 10012)
    craq = np.clip(1.0 - np.abs(q_crk - 0.50) * 28.0, 0.0, 1.0) ** 2.0
    h_porc = np.clip(0.75 + 0.15 * q_mac - 0.28 * craq, 0.0, 1.0)
    rgb_porc = np.stack(
        [
            0.66 + 0.10 * (q_mac - 0.5) - 0.10 * craq,
            0.76 + 0.09 * (q_mac - 0.5) - 0.08 * craq,
            0.78 + 0.08 * (q_mac - 0.5) - 0.07 * craq,
        ],
        axis=-1,
    )
    save_triple(
        "qingbai_porcelain",
        rgb_porc,
        h_porc,
        1.0 - 0.22 * craq,
        0.17 + 0.12 * craq + 0.05 * (q_mac - 0.5),
        np.zeros_like(h_porc),
        3.2,
    )
    stems.append("qingbai_porcelain")

    # 3. Yangtze Imperial Ochre Glazed Roof Tile (`黄鹤琉璃瓦`, S <= 0.58)
    o_mac = fft_noise(3.0, 20.0, 2.0, 10021)
    o_grit = fft_noise(32.0, 200.0, 0.9, 10022)
    rib = 0.5 + 0.48 * np.sin(xx * 28.0 * np.pi)
    lap = (yy * 12.0) % 1.0
    drip = np.clip((0.42 - o_mac) * 1.4, 0.0, 0.36)
    h_ochre = np.clip(0.56 * rib + 0.28 * lap + 0.16 * o_grit, 0.0, 1.0)
    rgb_ochre = np.stack(
        [
            0.60 + 0.12 * (rib - 0.5) + 0.08 * (o_mac - 0.5) - 0.14 * drip,
            0.47 + 0.10 * (rib - 0.5) + 0.06 * (o_mac - 0.5) - 0.10 * drip,
            0.27 + 0.06 * (rib - 0.5) + 0.04 * (o_mac - 0.5) - 0.05 * drip,
        ],
        axis=-1,
    )
    save_triple(
        "ochre_roof_tile",
        rgb_ochre,
        h_ochre,
        0.65 + 0.35 * rib - 0.16 * drip,
        0.34 + 0.20 * drip + 0.10 * (1.0 - rib) + 0.06 * (o_grit - 0.5),
        np.full_like(h_ochre, 0.04),
        7.4,
    )
    stems.append("ochre_roof_tile")

    # 4. Aged Song Oxblood Timber Lacquer (`古韵朱漆`, S <= 0.58)
    l_fib = fft_noise(10.0, 170.0, 1.2, 10031, ax=0.35, ay=3.6)
    l_wear = fft_noise(2.0, 20.0, 2.0, 10032)
    wear_m = np.clip((l_wear - 0.62) * 1.8, 0.0, 0.45)
    h_lacq = np.clip(0.55 + 0.28 * (l_fib - 0.5) - 0.18 * wear_m, 0.0, 1.0)
    rgb_lacq = np.stack(
        [
            0.46 + 0.09 * (l_fib - 0.5) - 0.11 * wear_m,
            0.21 + 0.05 * (l_fib - 0.5) - 0.04 * wear_m,
            0.18 + 0.04 * (l_fib - 0.5) - 0.03 * wear_m,
        ],
        axis=-1,
    )
    save_triple(
        "oxblood_lacquer",
        rgb_lacq,
        h_lacq,
        1.0 - 0.20 * wear_m,
        0.40 + 0.24 * wear_m + 0.08 * (l_fib - 0.5),
        np.zeros_like(h_lacq),
        5.2,
    )
    stems.append("oxblood_lacquer")

    # 5. Patinated Imperial Chu Bronze (`楚风古青铜`, metallic + verdigris variation)
    b_pat = fft_noise(3.0, 28.0, 1.9, 10041)
    b_fine = fft_noise(40.0, 210.0, 0.85, 10042)
    verd = np.clip((b_pat - 0.52) * 1.7, 0.0, 0.72)
    h_bronze = np.clip(0.58 + 0.24 * (b_fine - 0.5) - 0.22 * verd, 0.0, 1.0)
    rgb_bronze = np.stack(
        [
            0.34 * (1.0 - verd) + 0.22 * verd + 0.06 * (b_fine - 0.5),
            0.31 * (1.0 - verd) + 0.42 * verd + 0.06 * (b_fine - 0.5),
            0.22 * (1.0 - verd) + 0.36 * verd + 0.05 * (b_fine - 0.5),
        ],
        axis=-1,
    )
    save_triple(
        "chu_bronze",
        rgb_bronze,
        h_bronze,
        1.0 - 0.30 * verd,
        0.30 + 0.36 * verd + 0.08 * (b_fine - 0.5),
        0.88 - 0.38 * verd,
        6.6,
    )
    stems.append("chu_bronze")

    # 6. Moss-Weathered Carved Lushan Granite (`庐山青灰花岗岩`)
    g_mac = fft_noise(2.0, 18.0, 2.0, 10051)
    g_grit = fft_noise(38.0, 225.0, 0.8, 10052)
    g_moss = fft_noise(4.0, 32.0, 1.9, 10053)
    row2 = np.floor(yy * 10.0)
    col2 = (xx * 5.0 + (row2 % 2) * 0.5) % 1.0
    fy2 = (yy * 10.0) % 1.0
    joint = ((col2 < 0.04) | (col2 > 0.96) | (fy2 < 0.065) | (fy2 > 0.935)).astype(np.float32)
    moss = np.clip((g_moss - 0.62) * 1.6 + joint * 0.35, 0.0, 0.45)
    h_gran = np.clip(0.56 * (1.0 - joint) + 0.26 * g_grit + 0.18 * g_mac, 0.0, 1.0)
    rgb_gran = np.stack(
        [
            (0.47 + 0.12 * (g_mac - 0.5) + 0.09 * (g_grit - 0.5)) * (1.0 - 0.28 * joint) * (1.0 - moss) + 0.24 * moss,
            (0.46 + 0.11 * (g_mac - 0.5) + 0.09 * (g_grit - 0.5)) * (1.0 - 0.28 * joint) * (1.0 - moss) + 0.31 * moss,
            (0.43 + 0.10 * (g_mac - 0.5) + 0.08 * (g_grit - 0.5)) * (1.0 - 0.28 * joint) * (1.0 - moss) + 0.21 * moss,
        ],
        axis=-1,
    )
    save_triple(
        "lushan_granite",
        rgb_gran,
        h_gran,
        1.0 - 0.46 * joint - 0.14 * moss,
        0.78 + 0.12 * joint + 0.08 * (g_grit - 0.5) + 0.06 * moss,
        np.zeros_like(h_gran),
        8.5,
    )
    stems.append("lushan_granite")

    # 7. Dark Slate Roof Tile (`青灰筒瓦`)
    s_mac = fft_noise(3.0, 22.0, 2.0, 10061)
    s_grit = fft_noise(35.0, 210.0, 0.85, 10062)
    s_rib = 0.5 + 0.46 * np.cos(xx * 30.0 * np.pi)
    s_lap = (yy * 11.0) % 1.0
    h_slate = np.clip(0.56 * s_rib + 0.28 * s_lap + 0.16 * s_grit, 0.0, 1.0)
    rgb_slate = np.stack(
        [
            0.25 + 0.09 * (s_rib - 0.5) + 0.07 * (s_mac - 0.5) + 0.05 * (s_grit - 0.5),
            0.28 + 0.10 * (s_rib - 0.5) + 0.07 * (s_mac - 0.5) + 0.05 * (s_grit - 0.5),
            0.31 + 0.10 * (s_rib - 0.5) + 0.07 * (s_mac - 0.5) + 0.05 * (s_grit - 0.5),
        ],
        axis=-1,
    )
    save_triple(
        "dark_slate_tile",
        rgb_slate,
        h_slate,
        0.64 + 0.36 * s_rib,
        0.56 + 0.18 * (1.0 - s_rib) + 0.10 * (s_grit - 0.5),
        np.full_like(h_slate, 0.03),
        7.8,
    )
    stems.append("dark_slate_tile")

    # 8. Seasoned Camphor & Oak Architectural Timber (`樟木硬木梁架`)
    t_fib = fft_noise(12.0, 195.0, 1.15, 10071, ax=3.8, ay=0.35)
    t_mac = fft_noise(2.0, 18.0, 2.0, 10072)
    plank_seam = (np.minimum((yy * 8.0) % 1.0, 1.0 - (yy * 8.0) % 1.0) < 0.04).astype(np.float32)
    h_timb = np.clip((0.55 + 0.35 * (t_fib - 0.5) + 0.10 * (t_mac - 0.5)) * (1.0 - 0.55 * plank_seam), 0.0, 1.0)
    rgb_timb = np.stack(
        [
            (0.36 + 0.12 * (t_fib - 0.5) + 0.07 * (t_mac - 0.5)) * (1.0 - 0.52 * plank_seam),
            (0.25 + 0.09 * (t_fib - 0.5) + 0.05 * (t_mac - 0.5)) * (1.0 - 0.52 * plank_seam),
            (0.16 + 0.06 * (t_fib - 0.5) + 0.04 * (t_mac - 0.5)) * (1.0 - 0.52 * plank_seam),
        ],
        axis=-1,
    )
    save_triple(
        "seasoned_timber",
        rgb_timb,
        h_timb,
        1.0 - 0.48 * plank_seam,
        0.66 + 0.18 * plank_seam + 0.10 * (t_fib - 0.5),
        np.zeros_like(h_timb),
        7.6,
    )
    stems.append("seasoned_timber")

    # 9. Hammered Forged Black Cast Iron (`熟铁铸件`)
    i_ham = fft_noise(8.0, 64.0, 1.4, 10081)
    i_fine = fft_noise(44.0, 220.0, 0.85, 10082)
    rust = np.clip((i_ham - 0.68) * 1.9, 0.0, 0.38)
    h_iron = np.clip(0.52 + 0.28 * (i_ham - 0.5) + 0.20 * (i_fine - 0.5), 0.0, 1.0)
    rgb_iron = np.stack(
        [
            0.22 * (1.0 - rust) + 0.34 * rust + 0.06 * (i_fine - 0.5),
            0.22 * (1.0 - rust) + 0.22 * rust + 0.06 * (i_fine - 0.5),
            0.24 * (1.0 - rust) + 0.16 * rust + 0.06 * (i_fine - 0.5),
        ],
        axis=-1,
    )
    save_triple(
        "cast_iron",
        rgb_iron,
        h_iron,
        0.82 + 0.18 * i_ham,
        0.38 + 0.34 * rust + 0.10 * (i_fine - 0.5),
        0.86 - 0.42 * rust,
        7.0,
    )
    stems.append("cast_iron")

    # 10. Dressed Canal Ashlar Stone (`漕闸条石`)
    c_mac = fft_noise(2.0, 18.0, 2.0, 10091)
    c_grit = fft_noise(36.0, 220.0, 0.82, 10092)
    row_c = np.floor(yy * 8.0)
    col_c = (xx * 4.0 + (row_c % 2) * 0.5) % 1.0
    fy_c = (yy * 8.0) % 1.0
    j_c = ((col_c < 0.038) | (col_c > 0.962) | (fy_c < 0.06) | (fy_c > 0.94)).astype(np.float32)
    damp = np.clip((0.46 - c_mac) * 1.5, 0.0, 0.35)
    h_ash = np.clip(0.58 * (1.0 - j_c) + 0.24 * c_grit + 0.18 * c_mac, 0.0, 1.0)
    rgb_ash = np.stack(
        [
            (0.45 + 0.12 * (c_mac - 0.5) + 0.08 * (c_grit - 0.5) - 0.10 * damp) * (1.0 - 0.30 * j_c),
            (0.45 + 0.12 * (c_mac - 0.5) + 0.08 * (c_grit - 0.5) - 0.08 * damp) * (1.0 - 0.30 * j_c),
            (0.42 + 0.11 * (c_mac - 0.5) + 0.07 * (c_grit - 0.5) - 0.07 * damp) * (1.0 - 0.30 * j_c),
        ],
        axis=-1,
    )
    save_triple(
        "canal_ashlar",
        rgb_ash,
        h_ash,
        1.0 - 0.48 * j_c - 0.12 * damp,
        0.78 + 0.12 * j_c - 0.14 * damp + 0.08 * (c_grit - 0.5),
        np.zeros_like(h_ash),
        8.2,
    )
    stems.append("canal_ashlar")

    # 11. Seasoned Sichuan Golden Bamboo (`四川斑竹天车`)
    bm_fib = fft_noise(16.0, 210.0, 1.0, 10101, ax=0.32, ay=4.2)
    bm_mac = fft_noise(3.0, 24.0, 2.0, 10102)
    node_band = np.exp(-((np.sin(yy * 6.0 * np.pi)) ** 2) * 32.0).astype(np.float32)
    h_bamb = np.clip(0.52 + 0.26 * node_band + 0.18 * (bm_fib - 0.5) + 0.08 * (bm_mac - 0.5), 0.0, 1.0)
    rgb_bamb = np.stack(
        [
            0.56 + 0.10 * (bm_fib - 0.5) + 0.08 * (bm_mac - 0.5) - 0.16 * node_band,
            0.50 + 0.09 * (bm_fib - 0.5) + 0.07 * (bm_mac - 0.5) - 0.15 * node_band,
            0.30 + 0.06 * (bm_fib - 0.5) + 0.05 * (bm_mac - 0.5) - 0.10 * node_band,
        ],
        axis=-1,
    )
    save_triple(
        "seasoned_bamboo",
        rgb_bamb,
        h_bamb,
        1.0 - 0.28 * node_band,
        0.48 + 0.22 * node_band + 0.08 * (bm_fib - 0.5),
        np.zeros_like(h_bamb),
        6.4,
    )
    stems.append("seasoned_bamboo")

    # 12. Woven Hemp Salt-Bale Sacking & Salt Crust (`麻布盐包`)
    hp_mac = fft_noise(3.0, 20.0, 2.0, 10111)
    hp_grit = fft_noise(45.0, 230.0, 0.75, 10112)
    weave = 0.5 + 0.35 * np.sin(xx * 64.0 * np.pi) * np.cos(yy * 64.0 * np.pi)
    h_hemp = np.clip(0.48 * weave + 0.32 * hp_grit + 0.20 * hp_mac, 0.0, 1.0)
    rgb_hemp = np.stack(
        [
            0.68 + 0.10 * (weave - 0.5) + 0.08 * (hp_mac - 0.5) + 0.05 * (hp_grit - 0.5),
            0.63 + 0.09 * (weave - 0.5) + 0.08 * (hp_mac - 0.5) + 0.05 * (hp_grit - 0.5),
            0.52 + 0.08 * (weave - 0.5) + 0.07 * (hp_mac - 0.5) + 0.04 * (hp_grit - 0.5),
        ],
        axis=-1,
    )
    save_triple(
        "hemp_salt",
        rgb_hemp,
        h_hemp,
        0.74 + 0.26 * weave,
        0.84 + 0.10 * (1.0 - weave) + 0.06 * (hp_grit - 0.5),
        np.zeros_like(h_hemp),
        6.2,
    )
    stems.append("hemp_salt")

    # 13. Chased Tarnished Imperial Brass (`鎏金古铜`)
    br_pat = fft_noise(3.0, 26.0, 1.9, 10121)
    br_fine = fft_noise(38.0, 215.0, 0.85, 10122)
    tarn = np.clip((br_pat - 0.56) * 1.6, 0.0, 0.52)
    h_brass = np.clip(0.58 + 0.24 * (br_fine - 0.5) - 0.16 * tarn, 0.0, 1.0)
    rgb_brass = np.stack(
        [
            0.68 * (1.0 - tarn) + 0.42 * tarn + 0.06 * (br_fine - 0.5),
            0.55 * (1.0 - tarn) + 0.36 * tarn + 0.05 * (br_fine - 0.5),
            0.29 * (1.0 - tarn) + 0.22 * tarn + 0.04 * (br_fine - 0.5),
        ],
        axis=-1,
    )
    save_triple(
        "tarnished_brass",
        rgb_brass,
        h_brass,
        1.0 - 0.24 * tarn,
        0.24 + 0.30 * tarn + 0.08 * (br_fine - 0.5),
        0.92 - 0.28 * tarn,
        5.5,
    )
    stems.append("tarnished_brass")

    # 14. Glowing Charcoal & Kiln Ember Bed (`窑膛炭火`)
    em_mac = fft_noise(6.0, 48.0, 1.5, 10131)
    em_fine = fft_noise(36.0, 200.0, 0.85, 10132)
    glow = np.clip((em_mac - 0.35) * 1.6, 0.0, 1.0)
    h_em = np.clip(0.45 + 0.35 * em_mac + 0.20 * em_fine, 0.0, 1.0)
    rgb_em = np.stack(
        [
            0.26 + 0.62 * glow,
            0.14 + 0.34 * glow,
            0.10 + 0.14 * glow,
        ],
        axis=-1,
    )
    save_triple(
        "kiln_ember",
        rgb_em,
        h_em,
        0.55 + 0.45 * glow,
        0.78 - 0.28 * glow,
        np.zeros_like(h_em),
        6.8,
    )
    stems.append("kiln_ember")

    # 15. Warm Oiled Mulberry Lattice Window Paper (`窗纱糊纸`)
    wp_fib = fft_noise(20.0, 180.0, 1.0, 10141)
    wp_mac = fft_noise(2.0, 14.0, 2.2, 10142)
    h_wp = np.clip(0.55 + 0.28 * (wp_fib - 0.5) + 0.14 * (wp_mac - 0.5), 0.0, 1.0)
    rgb_wp = np.stack(
        [
            0.84 + 0.08 * (wp_mac - 0.5) + 0.05 * (wp_fib - 0.5),
            0.73 + 0.08 * (wp_mac - 0.5) + 0.04 * (wp_fib - 0.5),
            0.52 + 0.07 * (wp_mac - 0.5) + 0.04 * (wp_fib - 0.5),
        ],
        axis=-1,
    )
    save_triple(
        "lattice_paper",
        rgb_wp,
        h_wp,
        0.88 + 0.12 * wp_mac,
        0.62 + 0.12 * (wp_fib - 0.5),
        np.zeros_like(h_wp),
        4.2,
    )
    stems.append("lattice_paper")

    return stems


# ---------------------------------------------------------------------------
# Phase 2: Blender 5.3.0 Yingzao Fashi Hero Architecture Sculpting Worker
# ---------------------------------------------------------------------------

BLENDER_M100_WORKER = r'''
import math
import os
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
    norm_strength: float = 0.90,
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

    # 1. Albedo (sRGB)
    alb_img = bpy.data.images.load(str(TEX_DIR / f"{tex_stem}_albedo.jpg"))
    alb_img.pack()
    tex_a = nt.nodes.new("ShaderNodeTexImage")
    tex_a.image = alb_img
    nt.links.new(mp.outputs["Vector"], tex_a.inputs["Vector"])
    nt.links.new(tex_a.outputs["Color"], bsdf.inputs["Base Color"])

    # 2. Packed ORM (R=AO, G=Roughness, B=Metallic) -> glTF metallicRoughnessTexture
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

    # 3. Scharr OpenGL Normal Map (Non-Color)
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
# Yingzao Fashi BMesh Architectural Primitives
# ---------------------------------------------------------------------------

def bm_box(bm, size, loc, rot=(0.0, 0.0, 0.0), bevel=0.012, segs=1, mi=0):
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


def bm_cyl(bm, r1, r2, h, loc, rot=(0.0, 0.0, 0.0), segs=16, mi=0, smooth=True):
    m = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    ret = bmesh.ops.create_cone(
        bm,
        cap_ends=True,
        cap_tris=False,
        segments=segs,
        radius1=r1,
        radius2=r2,
        depth=h,
        matrix=m,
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


def bm_lathe(bm, profile_rz, loc, segs=24, rot=(0.0, 0.0, 0.0), mi=0, smooth=True, cap_top=True, cap_bot=True):
    """Revolve a list of (radius, z) points around local Z axis to sculpt vases, bells, finials, drums."""
    xform = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    rings = []
    for r, z in profile_rz:
        ring = []
        rr = max(r, 1e-4)
        for s in range(segs):
            a = (s / float(segs)) * math.tau
            p = xform @ Vector((math.cos(a) * rr, math.sin(a) * rr, z))
            ring.append(bm.verts.new(p))
        rings.append(ring)
    for ir in range(len(rings) - 1):
        r0, r1 = rings[ir], rings[ir + 1]
        for s in range(segs):
            sn = (s + 1) % segs
            f = bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
            f.material_index = mi
            f.smooth = smooth
    if cap_bot and len(rings) > 0:
        c_bot = bm.verts.new(xform @ Vector((0.0, 0.0, profile_rz[0][1])))
        r0 = rings[0]
        for s in range(segs):
            sn = (s + 1) % segs
            f = bm.faces.new((c_bot, r0[sn], r0[s]))
            f.material_index = mi
    if cap_top and len(rings) > 0:
        c_top = bm.verts.new(xform @ Vector((0.0, 0.0, profile_rz[-1][1])))
        rt = rings[-1]
        for s in range(segs):
            sn = (s + 1) % segs
            f = bm.faces.new((c_top, rt[s], rt[sn]))
            f.material_index = mi


def bm_torus(bm, major_r, minor_r, loc, rot=(0.0, 0.0, 0.0), maj_segs=18, min_segs=10, mi=0):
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
            p = xform @ Vector((rr * ct, rr * st, minor_r * sp))
            ring.append(bm.verts.new(p))
        rings.append(ring)
    for i in range(maj_segs):
        inext = (i + 1) % maj_segs
        for j in range(min_segs):
            jnext = (j + 1) % min_segs
            f = bm.faces.new((rings[i][j], rings[inext][j], rings[inext][jnext], rings[i][jnext]))
            f.material_index = mi
            f.smooth = True


def bm_dougong_set(bm, loc, yaw=0.0, scale=1.0, mi_wood=1, mi_cap=2):
    """Articulated Northern Song Yingzao Fashi dougong bracket cluster (坐斗 + 华拱 + 泥道拱 + 散斗)."""
    xform = Matrix.Translation(loc) @ Matrix.Rotation(yaw, 4, "Z")

    def part(sz, offs, mi):
        w_loc = xform @ Vector((offs[0] * scale, offs[1] * scale, offs[2] * scale))
        bm_box(
            bm,
            (sz[0] * scale, sz[1] * scale, sz[2] * scale),
            w_loc,
            rot=(0.0, 0.0, yaw),
            bevel=0.0,
            mi=mi,
        )

    # Lu-dou (坐斗) bearing block
    part((0.18, 0.18, 0.10), (0.0, 0.0, 0.0), mi_wood)
    # Transverse Ni-dao-gong (泥道拱) & projecting Hua-gong (华拱)
    part((0.46, 0.11, 0.08), (0.0, 0.0, 0.09), mi_wood)
    part((0.11, 0.36, 0.08), (0.0, 0.06, 0.09), mi_cap)
    # Upper stepped tier arms + 3 San-dou upper blocks
    part((0.58, 0.12, 0.08), (0.0, 0.06, 0.18), mi_cap)
    part((0.11, 0.50, 0.08), (0.0, 0.12, 0.18), mi_wood)
    for ox in (-0.22, 0.0, 0.22):
        part((0.09, 0.09, 0.06), (ox, 0.06, 0.25), mi_wood)
    # Outward projecting Ang lever tip
    part((0.09, 0.14, 0.06), (0.0, 0.30, 0.24), mi_cap)


def bm_lattice_window(bm, loc, width, height, depth, yaw=0.0, cols=4, rows=3, mi_frame=1, mi_paper=4):
    """Northern Song carved wooden lattice window (直棂/格眼窗) with recessed oiled mulberry paper."""
    xform = Matrix.Translation(loc) @ Matrix.Rotation(yaw, 4, "Z")

    def box_local(sz, offs, mi):
        p = xform @ Vector(offs)
        bm_box(bm, sz, p, rot=(0.0, 0.0, yaw), bevel=0.0, mi=mi)

    # Recessed glowing paper screen
    box_local((width - 0.04, depth * 0.45, height - 0.04), (0.0, 0.0, 0.0), mi_paper)
    # Outer sill, lintel & jambs
    t = 0.045
    box_local((width, depth, t), (0.0, 0.0, -height * 0.5 + t * 0.5), mi_frame)
    box_local((width, depth, t), (0.0, 0.0, height * 0.5 - t * 0.5), mi_frame)
    box_local((t, depth, height), (-width * 0.5 + t * 0.5, 0.0, 0.0), mi_frame)
    box_local((t, depth, height), (width * 0.5 - t * 0.5, 0.0, 0.0), mi_frame)
    # Vertical mullions
    for ic in range(1, cols):
        fx = -0.5 + ic / float(cols)
        box_local((0.024, depth * 0.92, height - t), (fx * (width - t), 0.0, 0.0), mi_frame)
    # Horizontal transoms
    for ir in range(1, rows):
        fz = -0.5 + ir / float(rows)
        box_local((width - t, depth * 0.92, 0.024), (0.0, 0.0, fz * (height - t)), mi_frame)


def bm_baogushi(bm, loc, yaw=0.0, scale=1.0, mi_stone=0):
    """Carved Northern Song stone drum-buttress (抱鼓石) for paifang piers."""
    xform = Matrix.Translation(loc) @ Matrix.Rotation(yaw, 4, "Z")
    # Stepped base
    p0 = xform @ Vector((0.0, 0.0, 0.07 * scale))
    bm_box(bm, (0.28 * scale, 0.52 * scale, 0.14 * scale), p0, rot=(0.0, 0.0, yaw), bevel=0.015 * scale, mi=mi_stone)
    # Drum pedestal waist
    p1 = xform @ Vector((0.0, 0.04 * scale, 0.22 * scale))
    bm_box(bm, (0.22 * scale, 0.40 * scale, 0.18 * scale), p1, rot=(0.0, 0.0, yaw), bevel=0.012 * scale, mi=mi_stone)
    # Circular carved stone drum wheel
    p2 = xform @ Vector((0.0, 0.08 * scale, 0.44 * scale))
    drum_rot = (Euler((0.0, 0.0, yaw), "XYZ").to_matrix() @ Matrix.Rotation(math.pi * 0.5, 3, "Y")).to_euler("XYZ")
    bm_cyl(bm, 0.21 * scale, 0.21 * scale, 0.18 * scale, p2, rot=drum_rot, segs=18, mi=mi_stone)
    bm_cyl(bm, 0.15 * scale, 0.15 * scale, 0.21 * scale, p2, rot=drum_rot, segs=16, mi=mi_stone)
    # Miniature crouched finial orb perched atop drum
    p3 = xform @ Vector((0.0, 0.08 * scale, 0.67 * scale))
    bm_sphere(bm, 0.085 * scale, (0.85, 1.15, 0.95), p3, segs=10, rings=8, mi=mi_stone)


def bm_curved_gable_roof(
    bm,
    *,
    cx: float,
    cy: float,
    z_eave: float,
    span_x: float,
    span_y: float,
    rise_z: float,
    curve_up: float = 0.18,
    eave_concavity: float = 0.22,
    nx: int = 16,
    ny: int = 10,
    thick: float = 0.09,
    tile_ribs: int = 13,
    mi_tile: int = 1,
    mi_ridge: int = 1,
    mi_finial: int = 3,
    add_finials: bool = True,
):
    """Curved upturned Yingzao Fashi gable roof (悬山/硬山举折屋面) with 3D cylindrical tile ribs & chiwen finials."""
    hx = span_x * 0.5
    hy = span_y * 0.5

    def eval_z(u_norm: float, v_norm: float) -> float:
        # u_norm in [-1, 1] along ridge X; v_norm in [-1, 1] across slope Y
        av = abs(v_norm)
        au = abs(u_norm)
        # Concave Yingzao Fashi slope profile (juzhe): steeper near ridge, sweeping flat & upturned at eaves
        slope_h = rise_z * ((1.0 - av) ** (1.0 + eave_concavity * 2.2))
        # Flying corner eave kick-up (飞檐起翘) near both |u|->1 and |v|->1
        corner_lift = curve_up * (au ** 2.4) * (av ** 1.6)
        eave_lip = 0.04 * (av ** 3.0)
        return z_eave + slope_h + corner_lift + eave_lip

    top_grid = []
    bot_grid = []
    for iy in range(ny + 1):
        vn = -1.0 + 2.0 * (iy / float(ny))
        t_row = []
        b_row = []
        for ix in range(nx + 1):
            un = -1.0 + 2.0 * (ix / float(nx))
            px = cx + un * hx
            py = cy + vn * hy
            pz = eval_z(un, vn)
            t_row.append(bm.verts.new((px, py, pz)))
            b_row.append(bm.verts.new((px, py, pz - thick)))
        top_grid.append(t_row)
        bot_grid.append(b_row)

    for iy in range(ny):
        for ix in range(nx):
            ft = bm.faces.new((top_grid[iy][ix], top_grid[iy][ix + 1], top_grid[iy + 1][ix + 1], top_grid[iy + 1][ix]))
            ft.material_index = mi_tile
            ft.smooth = True
            fb = bm.faces.new((bot_grid[iy][ix], bot_grid[iy + 1][ix], bot_grid[iy + 1][ix + 1], bot_grid[iy][ix + 1]))
            fb.material_index = mi_tile
    # Close perimeter eave fascia
    for ix in range(nx):
        for row_t, row_b, flip in ((top_grid[0], bot_grid[0], False), (top_grid[ny], bot_grid[ny], True)):
            vs = (row_t[ix], row_b[ix], row_b[ix + 1], row_t[ix + 1])
            f = bm.faces.new(tuple(reversed(vs)) if flip else vs)
            f.material_index = mi_tile
    for iy in range(ny):
        for ix, flip in ((0, True), (nx, False)):
            vs = (top_grid[iy][ix], bot_grid[iy][ix], bot_grid[iy + 1][ix], top_grid[iy + 1][ix])
            f = bm.faces.new(tuple(reversed(vs)) if flip else vs)
            f.material_index = mi_tile

    # Articulated 3D cylindrical tile ribs (筒瓦) + eave wadang drip caps (瓦当) flush along roof curve
    rib_segs = 4
    z_axis = Vector((0.0, 0.0, 1.0))
    for ir in range(tile_ribs):
        un = -0.94 + 1.88 * (ir / float(max(tile_ribs - 1, 1)))
        rx = cx + un * hx
        for side_s in (-1.0, 1.0):
            for k in range(rib_segs):
                v0 = side_s * (k / float(rib_segs))
                v1 = side_s * ((k + 1) / float(rib_segs))
                p0 = Vector((rx, cy + v0 * hy, eval_z(un, v0) + 0.014))
                p1 = Vector((rx, cy + v1 * hy, eval_z(un, v1) + 0.014))
                mid = (p0 + p1) * 0.5
                dv = p1 - p0
                seg_l = dv.length
                if seg_l > 1e-4:
                    rot_e = z_axis.rotation_difference(dv.normalized()).to_euler("XYZ")
                    bm_cyl(bm, 0.022, 0.022, seg_l + 0.012, mid, rot=rot_e, segs=6, mi=mi_tile)
            # Wadang circular eave tile cap at bottom edge
            pe = Vector((rx, cy + side_s * (hy + 0.008), eval_z(un, side_s) + 0.010))
            bm_cyl(bm, 0.030, 0.030, 0.022, pe, rot=(math.pi * 0.5, 0.0, 0.0), segs=8, mi=mi_ridge)

    # Elevated main ridge beam (正脊) with subtle saddle curve
    ridge_pts = 8
    for ir in range(ridge_pts):
        u0 = -0.98 + 1.96 * (ir / float(ridge_pts))
        u1 = -0.98 + 1.96 * ((ir + 1) / float(ridge_pts))
        z0 = eval_z(u0, 0.0) + 0.08 + 0.04 * (u0 ** 4)
        z1 = eval_z(u1, 0.0) + 0.08 + 0.04 * (u1 ** 4)
        p0 = Vector((cx + u0 * hx, cy, z0))
        p1 = Vector((cx + u1 * hx, cy, z1))
        mid = (p0 + p1) * 0.5
        dv = p1 - p0
        ang_y = -math.atan2(dv.z, dv.x)
        bm_box(bm, (dv.length + 0.02, 0.14, 0.14), mid, rot=(0.0, ang_y, 0.0), bevel=0.015, mi=mi_ridge)

    # Sculpted upturned Chiwen dragon-tail finials (鸱吻) at ridge ends
    if add_finials:
        for sx in (-1.0, 1.0):
            fx = cx + sx * (hx * 0.94)
            fz = eval_z(sx * 0.94, 0.0) + 0.15
            bm_box(bm, (0.14, 0.12, 0.16), (fx, cy, fz + 0.04), bevel=0.015, mi=mi_finial)
            bm_box(bm, (0.11, 0.10, 0.16), (fx - sx * 0.04, cy, fz + 0.16), rot=(0.0, sx * 0.32, 0.0), bevel=0.012, mi=mi_finial)
            bm_sphere(bm, 0.055, (1.1, 0.85, 1.3), (fx - sx * 0.08, cy, fz + 0.25), segs=8, rings=6, mi=mi_finial)


def bm_curved_hip_roof(
    bm,
    *,
    cx: float,
    cy: float,
    z_eave: float,
    span_x: float,
    span_y: float,
    rise_z: float,
    ridge_x: float = 0.0,
    curve_up: float = 0.24,
    nx: int = 16,
    ny: int = 16,
    thick: float = 0.09,
    ribs_per_side: int = 9,
    mi_tile: int = 2,
    mi_ridge: int = 2,
    mi_finial: int = 3,
):
    """Sweeping 4-way concave upturned Yingzao Fashi pyramidal/hipped pavilion roof (攒尖/庑殿飞檐)."""
    hx = span_x * 0.5
    hy = span_y * 0.5
    hrx = min(ridge_x * 0.5, hx * 0.65)

    def eval_z(lx: float, ly: float) -> float:
        # Distance from central ridge segment [-hrx, +hrx] normalized to [0..1]
        dx = max(0.0, abs(lx) - hrx) / max(hx - hrx, 1e-4)
        dy = abs(ly) / max(hy, 1e-4)
        d = min(1.0, max(dx, dy))
        # Concave Song roof sweep
        slope_h = rise_z * ((1.0 - d) ** 1.48)
        # Diagonal upturned flying corners (飞檐起翘)
        ux = abs(lx) / max(hx, 1e-4)
        uy = abs(ly) / max(hy, 1e-4)
        corner_lift = curve_up * ((ux * uy) ** 1.45)
        return z_eave + slope_h + corner_lift

    top_grid = []
    bot_grid = []
    for iy in range(ny + 1):
        ly = -hy + span_y * (iy / float(ny))
        t_row, b_row = [], []
        for ix in range(nx + 1):
            lx = -hx + span_x * (ix / float(nx))
            pz = eval_z(lx, ly)
            t_row.append(bm.verts.new((cx + lx, cy + ly, pz)))
            b_row.append(bm.verts.new((cx + lx, cy + ly, pz - thick)))
        top_grid.append(t_row)
        bot_grid.append(b_row)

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

    # 4 Sweeping curved corner hip ridges (垂脊) + upturned beast finials (走兽)
    for sx in (-1.0, 1.0):
        for sy in (-1.0, 1.0):
            nseg = 6
            for k in range(nseg):
                t0, t1 = k / float(nseg), (k + 1) / float(nseg)
                x0 = sx * (hrx + t0 * (hx - hrx))
                y0 = sy * (t0 * hy)
                x1 = sx * (hrx + t1 * (hx - hrx))
                y1 = sy * (t1 * hy)
                p0 = Vector((cx + x0, cy + y0, eval_z(x0, y0) + 0.045))
                p1 = Vector((cx + x1, cy + y1, eval_z(x1, y1) + 0.045))
                mid = (p0 + p1) * 0.5
                dv = p1 - p0
                yaw = math.atan2(dv.y, dv.x)
                pitch = -math.atan2(dv.z, math.hypot(dv.x, dv.y))
                bm_box(bm, (dv.length + 0.03, 0.085, 0.085), mid, rot=(0.0, pitch, yaw), bevel=0.01, mi=mi_ridge)
            # Flying corner tip finial bead
            px, py = cx + sx * (hx * 0.98), cy + sy * (hy * 0.98)
            pz = eval_z(sx * hx * 0.98, sy * hy * 0.98) + 0.11
            bm_sphere(bm, 0.055, (1.0, 1.0, 1.35), (px, py, pz), segs=8, rings=6, mi=mi_finial)

    # Parallel cylindrical tile ribs lying 100% flush along all 4 curved hip slopes
    z_axis = Vector((0.0, 0.0, 1.0))
    for side_s in (-1.0, 1.0):
        for ir in range(ribs_per_side):
            f = -0.82 + 1.64 * (ir / float(max(ribs_per_side - 1, 1)))
            # Front/Back slopes along Y
            rx = f * hx * 0.88
            y_start = min(hy * 0.85, max(0.08, abs(rx) - hrx) * (hy / max(hx - hrx, 0.1)))
            for k in range(3):
                t0, t1 = k / 3.0, (k + 1) / 3.0
                y0 = side_s * (y_start + t0 * (hy - y_start))
                y1 = side_s * (y_start + t1 * (hy - y_start))
                p0 = Vector((cx + rx, cy + y0, eval_z(rx, y0) + 0.012))
                p1 = Vector((cx + rx, cy + y1, eval_z(rx, y1) + 0.012))
                mid = (p0 + p1) * 0.5
                dv = p1 - p0
                if dv.length > 0.04:
                    rot_e = z_axis.rotation_difference(dv.normalized()).to_euler("XYZ")
                    bm_cyl(bm, 0.020, 0.020, dv.length + 0.010, mid, rot=rot_e, segs=6, mi=mi_tile)
            # Left/Right slopes along X
            ry = f * hy * 0.88
            x_start = hrx + abs(ry) * ((hx - hrx) / max(hy, 0.1))
            for k in range(3):
                t0, t1 = k / 3.0, (k + 1) / 3.0
                x0 = side_s * (x_start + t0 * (hx - x_start))
                x1 = side_s * (x_start + t1 * (hx - x_start))
                p0 = Vector((cx + x0, cy + ry, eval_z(x0, ry) + 0.012))
                p1 = Vector((cx + x1, cy + ry, eval_z(x1, ry) + 0.012))
                mid = (p0 + p1) * 0.5
                dv = p1 - p0
                if dv.length > 0.04:
                    rot_e = z_axis.rotation_difference(dv.normalized()).to_euler("XYZ")
                    bm_cyl(bm, 0.020, 0.020, dv.length + 0.010, mid, rot=rot_e, segs=6, mi=mi_tile)


def finalize_and_export(bm, mats, name: str, uv_scale: float = 0.78):
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bmesh.ops.triangulate(bm, faces=bm.faces)

    # Exact grounding flush at Z = 0.0000 (becomes Y = 0.0000 in glTF Y-up)
    min_x = min(v.co.x for v in bm.verts)
    max_x = max(v.co.x for v in bm.verts)
    min_y = min(v.co.y for v in bm.verts)
    max_y = max(v.co.y for v in bm.verts)
    min_z = min(v.co.z for v in bm.verts)
    max_z = max(v.co.z for v in bm.verts)

    cur_w = max_x - min_x
    cur_d = max_y - min_y
    cur_h = max_z - min_z

    # Gentle safety clamp only if any axis exceeds 3.5% drift from AR7 baseline
    sx = TARGET_W / cur_w if abs(cur_w - TARGET_W) / max(TARGET_W, 1e-4) > 0.032 else 1.0
    sy = TARGET_D / cur_d if abs(cur_d - TARGET_D) / max(TARGET_D, 1e-4) > 0.032 else 1.0
    sz = TARGET_H / cur_h if abs(cur_h - TARGET_H) / max(TARGET_H, 1e-4) > 0.032 else 1.0
    cx = (min_x + max_x) * 0.5
    cy = (min_y + max_y) * 0.5
    for v in bm.verts:
        v.co.x = cx + (v.co.x - cx) * sx
        v.co.y = cy + (v.co.y - cy) * sy
        v.co.z = (v.co.z - min_z) * sz

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)

    # Tri-planar world-scale UV projection so PBR textures never stretch
    uv_layer = bm.loops.layers.uv.verify()
    for f in bm.faces:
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

    # Optional quick studio preview render on E:\tmp\jianghu for Law-1 1:1 visual audit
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
        sun_obj.rotation_euler = Euler((-0.75, 0.15, 0.55), "XYZ")
        scene.collection.objects.link(sun_obj)

        fill_data = bpy.data.lights.new("FillArea", type="AREA")
        fill_data.energy = 140.0
        fill_data.size = 6.0
        fill_obj = bpy.data.objects.new("FillArea", fill_data)
        fill_obj.location = (-5.5, 4.5, 4.5)
        fill_obj.rotation_euler = Euler((-1.05, 0.0, 2.35), "XYZ")
        scene.collection.objects.link(fill_obj)

        cam_data = bpy.data.cameras.new("PreviewCam")
        cam_data.lens = 45.0
        cam_obj = bpy.data.objects.new("PreviewCam", cam_data)
        dist = max(TARGET_W, TARGET_H, TARGET_D) * 1.92
        cam_pos = Vector((dist * 0.72, dist * 0.90, TARGET_H * 0.58))
        cam_tgt = Vector((0.0, 0.0, TARGET_H * 0.48))
        cam_obj.location = cam_pos
        cam_obj.rotation_euler = (cam_tgt - cam_pos).to_track_quat("-Z", "Y").to_euler()
        scene.collection.objects.link(cam_obj)
        scene.camera = cam_obj

        scene.render.engine = "BLENDER_WORKBENCH" if "BLENDER_EEVEE_NEXT" not in dir(bpy.types) else "BLENDER_EEVEE_NEXT"
        try:
            scene.render.engine = "BLENDER_EEVEE"
        except Exception:
            pass
        scene.render.resolution_x = 640
        scene.render.resolution_y = 480
        scene.render.filepath = str(PREVIEW_PNG)
        try:
            bpy.ops.render.render(write_still=True)
        except Exception:
            scene.render.engine = "BLENDER_WORKBENCH"
            bpy.ops.render.render(write_still=True)


# ===========================================================================
# 1. WAVE 5A — Jingdezhen Imperial Dragon Kiln & Qingbai Porcelain Rack
# ===========================================================================
if ASSET_KEY == "jingdezhen_kiln":
    m_brick = make_pbr_mat("KilnRefractoryBrick", "kiln_brick")
    m_porc = make_pbr_mat("QingbaiPorcelain", "qingbai_porcelain")
    m_timb = make_pbr_mat("CamphorTimber", "seasoned_timber")
    m_iron = make_pbr_mat("CastIronFirebox", "cast_iron")
    m_ember = make_pbr_mat("KilnEmberHearth", "kiln_ember", emission=(0.95, 0.38, 0.12), emission_strength=1.9)
    m_slate = make_pbr_mat("DarkSlateTile", "dark_slate_tile")
    m_stone = make_pbr_mat("KilnStonePlinth", "lushan_granite")
    m_brass = make_pbr_mat("KilnBrassFinial", "tarnished_brass")
    mats = [m_brick, m_porc, m_timb, m_iron, m_ember, m_slate, m_stone, m_brass]

    bm = bmesh.new()
    # Stepped carved granite foundation plinth (3.60 x 2.70 m exact AR7 footprint)
    bm_box(bm, (3.60, 2.70, 0.16), (0.0, 0.0, 0.08), bevel=0.022, mi=6)
    bm_box(bm, (3.44, 2.52, 0.14), (0.0, 0.0, 0.22), bevel=0.018, mi=6)
    # Front stone entry steps before firebox
    bm_box(bm, (1.16, 0.24, 0.10), (-0.58, 1.22, 0.05), bevel=0.012, mi=6)
    bm_box(bm, (1.06, 0.18, 0.18), (-0.58, 1.12, 0.14), bevel=0.012, mi=6)

    # Vaulted brick dragon-kiln chamber with external masonry ribs & buttresses
    bm_box(bm, (2.10, 2.16, 0.18), (-0.62, 0.0, 0.36), bevel=0.016, mi=0)
    bm_box(bm, (1.94, 1.88, 1.18), (-0.62, 0.0, 1.02), bevel=0.020, mi=0)
    bm_cyl(bm, 0.94, 0.94, 1.96, (-0.62, 0.0, 1.60), rot=(0.0, math.pi * 0.5, 0.0), segs=24, mi=0)
    # 5 protruding brick arch ribs hugging vaulted barrel
    for rx in (-1.48, -1.05, -0.62, -0.19, 0.24):
        bm_cyl(bm, 0.99, 0.99, 0.12, (rx, 0.0, 1.60), rot=(0.0, math.pi * 0.5, 0.0), segs=24, mi=0)
        for sy in (-0.98, 0.98):
            bm_box(bm, (0.16, 0.14, 1.22), (rx, sy, 1.00), bevel=0.012, mi=0)
    # Side clay stoking peepholes (`投柴孔`) with ceramic collars
    for rx in (-1.26, -0.84, -0.40, 0.02):
        bm_cyl(bm, 0.10, 0.08, 0.12, (rx, -0.98, 1.18), rot=(math.pi * 0.5, 0.0, 0.0), segs=12, mi=6)
        bm_cyl(bm, 0.06, 0.06, 0.14, (rx, -1.00, 1.18), rot=(math.pi * 0.5, 0.0, 0.0), segs=10, mi=4)

    # Articulated stone/brick voussoir arch + cast-iron riveted firebox gate + glowing coal hearth
    bm_box(bm, (0.94, 0.16, 1.04), (-0.62, 0.96, 0.94), bevel=0.018, mi=6)
    for k in range(9):
        ang = -1.25 + (k / 8.0) * 2.50
        vx = -0.62 + math.sin(ang) * 0.46
        vz = 1.14 + math.cos(ang) * 0.38
        bm_box(bm, (0.14, 0.18, 0.12), (vx, 0.98, vz), rot=(0.0, ang, 0.0), bevel=0.010, mi=0)
    # Cast-iron frame, double arched door leaves, hinges, rivets & handle rings
    bm_box(bm, (0.74, 0.10, 0.86), (-0.62, 1.01, 0.88), bevel=0.010, mi=3)
    bm_box(bm, (0.48, 0.08, 0.52), (-0.62, 1.04, 0.78), bevel=0.008, mi=4)
    # Iron grate bars across ember mouth
    for gx in (-0.78, -0.70, -0.62, -0.54, -0.46):
        bm_cyl(bm, 0.014, 0.014, 0.52, (gx, 1.07, 0.78), segs=8, mi=3)
    for rz in (0.62, 0.94, 1.18):
        for rx in (-0.90, -0.34):
            bm_sphere(bm, 0.024, (1.0, 0.6, 1.0), (rx, 1.06, rz), segs=8, rings=6, mi=3)
    bm_torus(bm, 0.055, 0.014, (-0.82, 1.09, 0.86), rot=(math.pi * 0.5, 0.0, 0.0), maj_segs=12, min_segs=8, mi=7)

    # Tapered octagonal brick chimney stack with belt courses, corbeled crown & slate cap (5.05 m exact!)
    bm_box(bm, (0.98, 0.98, 1.24), (-1.05, -0.32, 2.38), bevel=0.022, mi=0)
    bm_box(bm, (1.08, 1.08, 0.12), (-1.05, -0.32, 2.98), bevel=0.014, mi=6)
    bm_cyl(bm, 0.50, 0.34, 1.66, (-1.05, -0.32, 3.82), segs=8, mi=0, smooth=False)
    # 3 brick belt collars + corbeled eave courses
    for cz, cr in ((3.42, 0.49), (3.95, 0.44), (4.48, 0.40), (4.62, 0.48)):
        bm_cyl(bm, cr, cr * 1.04, 0.09, (-1.05, -0.32, cz), segs=8, mi=0, smooth=False)
    # Mini curved slate chimney hood + brass spark finial at 5.05 m
    bm_curved_hip_roof(
        bm,
        cx=-1.05,
        cy=-0.32,
        z_eave=4.66,
        span_x=0.96,
        span_y=0.96,
        rise_z=0.22,
        curve_up=0.08,
        nx=8,
        ny=8,
        ribs_per_side=5,
        mi_tile=5,
        mi_ridge=5,
        mi_finial=7,
    )
    bm_lathe(
        bm,
        [(0.07, 0.0), (0.09, 0.05), (0.04, 0.11), (0.06, 0.16), (0.012, 0.22)],
        (-1.05, -0.32, 4.83),
        segs=14,
        mi=7,
    )

    # Sheltered Song timber porcelain drying pavilion (`晾坯棚`) on right terrace
    for sx in (0.60, 1.54):
        for sy in (-0.86, 0.86):
            bm_lathe(bm, [(0.13, 0.0), (0.12, 0.07), (0.085, 0.13)], (sx, sy, 0.28), segs=12, mi=6)
            bm_cyl(bm, 0.068, 0.060, 2.12, (sx, sy, 1.44), segs=12, mi=2)
            bm_dougong_set(bm, (sx, sy, 2.38), yaw=0.0 if sy > 0 else math.pi, scale=0.52, mi_wood=2, mi_cap=2)
    # Perimeter timber beams & slatted drying shelves
    for sz in (0.76, 1.38, 1.98):
        bm_box(bm, (0.98, 1.76, 0.055), (1.07, 0.0, sz), bevel=0.008, mi=2)
        for slat_x in (0.70, 0.88, 1.07, 1.26, 1.44):
            bm_box(bm, (0.09, 1.78, 0.025), (slat_x, 0.0, sz + 0.036), bevel=0.004, mi=2)
    # Curved upturned dark-slate canopy roof over porcelain rack
    bm_curved_gable_roof(
        bm,
        cx=1.07,
        cy=0.0,
        z_eave=2.50,
        span_x=1.42,
        span_y=2.24,
        rise_z=0.44,
        curve_up=0.14,
        nx=12,
        ny=8,
        tile_ribs=9,
        mi_tile=5,
        mi_ridge=5,
        mi_finial=7,
        add_finials=True,
    )

    # 12 Lathe-Revolved Museum Song Qingbai Porcelain Vessels (Meiping, Yuhuchun, Lotus Bowls)
    meiping_prof = [(0.065, 0.0), (0.085, 0.09), (0.135, 0.24), (0.142, 0.32), (0.078, 0.39), (0.042, 0.43), (0.056, 0.46)]
    yuhuchun_prof = [(0.068, 0.0), (0.128, 0.11), (0.118, 0.21), (0.052, 0.31), (0.044, 0.39), (0.088, 0.46)]
    bowl_prof = [(0.055, 0.0), (0.085, 0.05), (0.132, 0.13), (0.144, 0.20), (0.128, 0.21), (0.095, 0.12)]
    profiles = [meiping_prof, yuhuchun_prof, bowl_prof]
    for iz, row_z in enumerate((0.80, 1.42, 2.02)):
        for iy, vy in enumerate((-0.60, -0.20, 0.20, 0.60)):
            prof = profiles[(iz + iy) % len(profiles)]
            vx = 1.07 + (0.10 if (iz + iy) % 2 == 0 else -0.10)
            bm_lathe(bm, prof, (vx, vy, row_z), segs=18, mi=1)

    finalize_and_export(bm, mats, "m94_jingdezhen_dragon_kiln_chimney")


# ===========================================================================
# 2. WAVE 5A — Wuchang Yellow Crane Bronze Bell Pavilion (`黄鹤楼鸣钟亭`)
# ===========================================================================
elif ASSET_KEY == "yellow_crane_bell":
    m_stone = make_pbr_mat("YangtzeSandstone", "lushan_granite")
    m_lacq = make_pbr_mat("OxbloodBelfryLacquer", "oxblood_lacquer")
    m_ochre = make_pbr_mat("YellowCraneOchreTile", "ochre_roof_tile")
    m_bronze = make_pbr_mat("ImperialChuBronze", "chu_bronze")
    m_timb = make_pbr_mat("CamphorJoinery", "seasoned_timber")
    m_brass = make_pbr_mat("GildedBellBrass", "tarnished_brass")
    m_paper = make_pbr_mat("ClerestoryPaper", "lattice_paper", emission=(0.95, 0.72, 0.35), emission_strength=0.42)
    mats = [m_stone, m_lacq, m_ochre, m_bronze, m_timb, m_brass, m_paper]

    bm = bmesh.new()
    # Two-tier Xumizuo stone plinth (3.40 x 3.40 m footprint) + 4 cardinal stone steps
    bm_box(bm, (3.40, 3.40, 0.18), (0.0, 0.0, 0.09), bevel=0.022, mi=0)
    bm_box(bm, (3.16, 3.16, 0.14), (0.0, 0.0, 0.25), bevel=0.018, mi=0)
    bm_box(bm, (2.88, 2.88, 0.24), (0.0, 0.0, 0.44), bevel=0.020, mi=0)
    bm_box(bm, (2.98, 2.98, 0.08), (0.0, 0.0, 0.58), bevel=0.014, mi=0)
    # Front/back carved steps
    for sy in (-1.0, 1.0):
        bm_box(bm, (1.02, 0.22, 0.18), (0.0, sy * 1.56, 0.09), bevel=0.012, mi=0)
        bm_box(bm, (0.98, 0.22, 0.36), (0.0, sy * 1.40, 0.18), bevel=0.012, mi=0)
        for sx in (-0.54, 0.54):
            bm_box(bm, (0.10, 0.44, 0.40), (sx, sy * 1.46, 0.20), bevel=0.010, mi=0)

    # Carved stone perimeter balustrade (`石勾栏`) with lotus-bud corner newel posts
    for bx in (-1.34, 1.34):
        for by in (-1.34, 1.34):
            bm_box(bm, (0.18, 0.18, 0.56), (bx, by, 0.88), bevel=0.014, mi=0)
            bm_lathe(bm, [(0.08, 0.0), (0.10, 0.07), (0.06, 0.13), (0.02, 0.18)], (bx, by, 1.15), segs=12, mi=0)
    # Balustrade top rails & stone balusters on sides (leaving central front/back stairs open)
    for sx in (-1.34, 1.34):
        bm_box(bm, (0.11, 2.52, 0.08), (sx, 0.0, 1.06), bevel=0.010, mi=0)
        bm_box(bm, (0.12, 2.52, 0.08), (sx, 0.0, 0.66), bevel=0.010, mi=0)
        for py in (-0.90, -0.45, 0.0, 0.45, 0.90):
            bm_box(bm, (0.08, 0.10, 0.34), (sx, py, 0.86), bevel=0.008, mi=0)
    for sy in (-1.34, 1.34):
        for sx in (-0.96, 0.96):
            bm_box(bm, (0.64, 0.11, 0.08), (sx, sy, 1.06), bevel=0.010, mi=0)
            bm_box(bm, (0.64, 0.12, 0.08), (sx, sy, 0.66), bevel=0.010, mi=0)
            bm_box(bm, (0.08, 0.08, 0.34), (sx, sy, 0.86), bevel=0.008, mi=0)

    # Four oxblood-lacquered belfry columns on carved granite lotus drum bases (`柱础`)
    for px in (-1.02, 1.02):
        for py in (-1.02, 1.02):
            bm_lathe(bm, [(0.23, 0.0), (0.22, 0.08), (0.18, 0.14), (0.15, 0.19)], (px, py, 0.61), segs=16, mi=0)
            bm_cyl(bm, 0.135, 0.135, 0.08, (px, py, 0.84), segs=16, mi=5)  # Brass base ferrule
            bm_cyl(bm, 0.126, 0.112, 2.38, (px, py, 2.04), segs=18, mi=1)
            # Corner diagonal 45-deg dougong set
            yaw = math.atan2(py, px) - math.pi * 0.5
            bm_dougong_set(bm, (px * 1.02, py * 1.02, 3.16), yaw=yaw, scale=0.68, mi_wood=1, mi_cap=4)

    # Perimeter carved Song architraves (`额枋`), decorative frieze & 8 intercolumnar dougong sets
    for sy in (-1.02, 1.02):
        bm_box(bm, (2.28, 0.18, 0.20), (0.0, sy, 3.06), bevel=0.012, mi=1)
        bm_box(bm, (2.34, 0.22, 0.12), (0.0, sy, 3.22), bevel=0.010, mi=4)
        for dx in (-0.42, 0.42):
            bm_dougong_set(bm, (dx, sy, 3.16), yaw=0.0 if sy > 0 else math.pi, scale=0.62, mi_wood=1, mi_cap=4)
    for sx in (-1.02, 1.02):
        bm_box(bm, (0.18, 2.28, 0.20), (sx, 0.0, 3.06), bevel=0.012, mi=1)
        bm_box(bm, (0.22, 2.34, 0.12), (sx, 0.0, 3.22), bevel=0.010, mi=4)
        for dy in (-0.42, 0.42):
            bm_dougong_set(bm, (sx, dy, 3.16), yaw=-math.pi * 0.5 if sx > 0 else math.pi * 0.5, scale=0.62, mi_wood=1, mi_cap=4)

    # Heavy mortised bell suspension double beam + iron hanging yoke
    bm_box(bm, (2.24, 0.24, 0.24), (0.0, 0.0, 3.18), bevel=0.015, mi=4)
    bm_box(bm, (0.34, 0.34, 0.12), (0.0, 0.0, 3.04), bevel=0.010, mi=5)
    bm_torus(bm, 0.11, 0.032, (0.0, 0.0, 2.94), rot=(math.pi * 0.5, 0.0, 0.0), maj_segs=14, min_segs=8, mi=3)

    # Lathe-revolved Imperial Chu Bronze Bell (`黄鹤古钟`) with 36 raised boss nipples (`钟乳`)
    bell_prof = [
        (0.62, 1.54),
        (0.65, 1.60),
        (0.58, 1.72),
        (0.54, 1.98),
        (0.50, 2.24),
        (0.45, 2.48),
        (0.39, 2.68),
        (0.28, 2.80),
        (0.14, 2.88),
        (0.08, 2.92),
    ]
    bm_lathe(bm, bell_prof, (0.0, 0.0, 0.0), segs=28, mi=3, cap_bot=False)
    # Inner bell cavity rim so underside looks solid & resonant
    bm_lathe(bm, [(0.54, 1.56), (0.50, 1.74), (0.44, 2.18), (0.32, 2.66)], (0.0, 0.0, 0.0), segs=24, mi=3, cap_bot=False)
    # Decorative bronze waist bands & 36 raised bronze boss nipples (`枚`)
    for bz, br in ((1.76, 0.585), (2.18, 0.515), (2.52, 0.445)):
        bm_torus(bm, br, 0.018, (0.0, 0.0, bz), maj_segs=24, min_segs=6, mi=5)
    for row_z, row_r in ((2.02, 0.54), (2.28, 0.49), (2.42, 0.46)):
        for k in range(12):
            a = (k / 12.0) * math.tau
            bm_sphere(bm, 0.028, (1.0, 1.0, 0.9), (math.cos(a) * row_r, math.sin(a) * row_r, row_z), segs=8, rings=6, mi=5)

    # Horizontal hardwood bell striker log (`撞木`) with iron bands & suspension ropes
    bm_cyl(bm, 0.085, 0.095, 1.56, (0.0, 0.92, 1.92), rot=(0.0, math.pi * 0.5, 0.0), segs=16, mi=4)
    for bx in (-0.64, -0.22, 0.22, 0.64):
        bm_torus(bm, 0.094, 0.014, (bx, 0.92, 1.92), rot=(0.0, math.pi * 0.5, 0.0), maj_segs=14, min_segs=6, mi=5)
    for bx in (-0.42, 0.42):
        bm_cyl(bm, 0.014, 0.014, 1.12, (bx, 0.92, 2.48), segs=8, mi=4)

    # Lower sweeping upturned Yellow Crane ochre-glazed eave roof (`下层飞檐`)
    bm_curved_hip_roof(
        bm,
        cx=0.0,
        cy=0.0,
        z_eave=3.34,
        span_x=3.38,
        span_y=3.38,
        rise_z=0.58,
        ridge_x=0.0,
        curve_up=0.22,
        nx=14,
        ny=14,
        ribs_per_side=9,
        mi_tile=2,
        mi_ridge=2,
        mi_finial=5,
    )

    # Middle recessed pavilion lantern clerestory with carved diamond/mullion lattice windows
    bm_box(bm, (1.68, 1.68, 0.46), (0.0, 0.0, 4.02), bevel=0.015, mi=1)
    for yaw, lx, ly in ((0.0, 0.0, 0.85), (math.pi, 0.0, -0.85), (-math.pi * 0.5, 0.85, 0.0), (math.pi * 0.5, -0.85, 0.0)):
        bm_lattice_window(bm, (lx, ly, 4.02), 1.24, 0.34, 0.07, yaw=yaw, cols=5, rows=2, mi_frame=1, mi_paper=6)

    # Upper sweeping upturned pyramidal ochre roof + lathe-revolved Chu bronze lotus spire (`宝顶`, 5.02 m!)
    bm_curved_hip_roof(
        bm,
        cx=0.0,
        cy=0.0,
        z_eave=4.22,
        span_x=2.24,
        span_y=2.24,
        rise_z=0.52,
        ridge_x=0.0,
        curve_up=0.18,
        nx=12,
        ny=12,
        ribs_per_side=7,
        mi_tile=2,
        mi_ridge=2,
        mi_finial=5,
    )
    bm_lathe(
        bm,
        [(0.18, 0.0), (0.14, 0.06), (0.11, 0.13), (0.13, 0.19), (0.05, 0.27), (0.07, 0.31), (0.012, 0.38)],
        (0.0, 0.0, 4.64),
        segs=18,
        mi=5,
    )

    finalize_and_export(bm, mats, "m94_yellow_crane_bronze_bell_tower")


# ===========================================================================
# 3. WAVE 5A — Lushan White Deer Academy Stone Gate (`庐山白鹿洞书院石牌坊`)
# ===========================================================================
elif ASSET_KEY == "lushan_white_deer_gate":
    m_gran = make_pbr_mat("LushanMossGranite", "lushan_granite")
    m_slate = make_pbr_mat("AcademySlateTile", "dark_slate_tile")
    m_lacq = make_pbr_mat("AcademyOxbloodPlaque", "oxblood_lacquer")
    m_bronze = make_pbr_mat("AcademyChuBronze", "chu_bronze")
    m_brass = make_pbr_mat("PlaqueGiltBrass", "tarnished_brass")
    m_ash = make_pbr_mat("SteleCarvedAshlar", "canal_ashlar")
    mats = [m_gran, m_slate, m_lacq, m_bronze, m_brass, m_ash]

    bm = bmesh.new()
    # Twin stepped Xumizuo Lushan granite pier plinths + carved stone drum buttresses (`抱鼓石`)
    for sx in (-1.42, 1.42):
        bm_box(bm, (1.22, 1.24, 0.18), (sx, 0.0, 0.09), bevel=0.020, mi=0)
        bm_box(bm, (1.02, 1.04, 0.16), (sx, 0.0, 0.26), bevel=0.016, mi=5)
        bm_box(bm, (0.86, 0.88, 0.16), (sx, 0.0, 0.42), bevel=0.014, mi=0)
        # Beveled octagonal scholar granite column with molded capital & collar rings
        bm_lathe(bm, [(0.31, 0.0), (0.29, 0.08), (0.25, 0.15)], (sx, 0.0, 0.50), segs=8, mi=5, smooth=False)
        bm_cyl(bm, 0.24, 0.22, 2.74, (sx, 0.0, 2.02), segs=8, mi=0, smooth=False)
        for cz in (1.28, 2.26, 3.04):
            bm_cyl(bm, 0.26, 0.26, 0.07, (sx, 0.0, cz), segs=8, mi=5, smooth=False)
        # Front & back sculpted Baogushi stone drums
        bm_baogushi(bm, (sx, 0.42, 0.48), yaw=0.0, scale=0.88, mi_stone=0)
        bm_baogushi(bm, (sx, -0.42, 0.48), yaw=math.pi, scale=0.88, mi_stone=0)

    # Twin carved stone lintels (`额枋`), scroll knee-braces (`雀替`) & openwork lattice transom
    bm_box(bm, (3.88, 0.36, 0.26), (0.0, 0.0, 3.12), bevel=0.018, mi=0)
    bm_box(bm, (4.06, 0.40, 0.24), (0.0, 0.0, 3.82), bevel=0.018, mi=5)
    # Carved stone scroll knee-braces flanking central opening
    for sx in (-1.04, 1.04):
        bm_box(bm, (0.42, 0.20, 0.26), (sx, 0.0, 2.90), rot=(0.0, sx * 0.22, 0.0), bevel=0.016, mi=5)
        bm_box(bm, (0.24, 0.18, 0.20), (sx * 1.12, 0.0, 2.74), bevel=0.014, mi=0)
    # Stone lattice transom struts flanking central Academy plaque (`白鹿洞书院`)
    for lx in (-1.12, -0.92, 0.92, 1.12):
        bm_box(bm, (0.07, 0.16, 0.46), (lx, 0.0, 3.47), bevel=0.008, mi=5)
    bm_box(bm, (1.68, 0.24, 0.48), (0.0, 0.0, 3.47), bevel=0.014, mi=2)
    # Gilded brass plaque frame moldings & 4 corner studs
    for sz in (3.26, 3.68):
        bm_box(bm, (1.72, 0.27, 0.055), (0.0, 0.0, sz), bevel=0.006, mi=4)
    for sx in (-0.82, 0.82):
        bm_box(bm, (0.055, 0.27, 0.46), (sx, 0.0, 3.47), bevel=0.006, mi=4)

    # Row of 7 carved stone dougong bracket clusters supporting the slate capstone roof
    for bx in (-1.72, -1.16, -0.58, 0.0, 0.58, 1.16, 1.72):
        bm_dougong_set(bm, (bx, 0.0, 3.94), yaw=0.0, scale=0.62, mi_wood=0, mi_cap=5)
        bm_dougong_set(bm, (bx, 0.0, 3.94), yaw=math.pi, scale=0.62, mi_wood=0, mi_cap=5)

    # Sweeping concave upturned dark-slate paifang gable roof with cylindrical tile ribs & bronze chiwen
    bm_curved_gable_roof(
        bm,
        cx=0.0,
        cy=0.0,
        z_eave=4.16,
        span_x=4.56,
        span_y=1.44,
        rise_z=0.52,
        curve_up=0.18,
        nx=18,
        ny=10,
        tile_ribs=17,
        mi_tile=1,
        mi_ridge=1,
        mi_finial=3,
        add_finials=True,
    )

    # Right courtyard: Carved Song Academy Stele (`御赐书院碑`) with stepped base & cloud-scroll cap
    bm_box(bm, (0.62, 0.54, 0.16), (2.14, 0.0, 0.08), bevel=0.016, mi=0)
    bm_box(bm, (0.52, 0.42, 0.14), (2.14, 0.0, 0.23), bevel=0.012, mi=5)
    bm_box(bm, (0.46, 0.16, 1.12), (2.14, 0.0, 0.86), bevel=0.014, mi=5)
    bm_cyl(bm, 0.24, 0.24, 0.18, (2.14, 0.0, 1.46), rot=(math.pi * 0.5, 0.0, 0.0), segs=16, mi=0)
    bm_box(bm, (0.34, 0.18, 0.16), (2.14, 0.0, 1.44), bevel=0.010, mi=4)

    # Left courtyard: Lathe-revolved Chu Bronze Tripod Ding Incense Censer (`青铜三足香炉`)
    bm_box(bm, (0.56, 0.56, 0.18), (-2.12, 0.0, 0.09), bevel=0.016, mi=0)
    bm_box(bm, (0.46, 0.46, 0.10), (-2.12, 0.0, 0.23), bevel=0.012, mi=5)
    for k in range(3):
        a = (k / 3.0) * math.tau + 0.3
        bm_cyl(bm, 0.042, 0.052, 0.26, (-2.12 + math.cos(a) * 0.16, math.sin(a) * 0.16, 0.40), segs=10, mi=3)
    bm_lathe(
        bm,
        [(0.18, 0.0), (0.27, 0.10), (0.29, 0.22), (0.24, 0.32), (0.28, 0.38), (0.22, 0.38), (0.20, 0.26)],
        (-2.12, 0.0, 0.44),
        segs=20,
        mi=3,
    )
    for sy in (-0.24, 0.24):
        bm_torus(bm, 0.07, 0.018, (-2.12, sy, 0.84), rot=(0.0, math.pi * 0.5, 0.0), maj_segs=12, min_segs=8, mi=4)

    finalize_and_export(bm, mats, "m94_lushan_white_deer_stone_gate")


# ===========================================================================
# 4. WAVE 5B — Bianhe Grand Canal Double Pound-Lock Sluice & Winch (`汴河大闸`)
# ===========================================================================
elif ASSET_KEY == "bianhe_sluice":
    m_stone = make_pbr_mat("CanalAshlarStone", "canal_ashlar")
    m_ox = make_pbr_mat("GatehouseOxblood", "oxblood_lacquer")
    m_oak = make_pbr_mat("HeavySluiceOak", "seasoned_timber")
    m_iron = make_pbr_mat("ForgedLockIron", "cast_iron")
    m_brass = make_pbr_mat("WinchTarnishedBrass", "tarnished_brass")
    m_tile = make_pbr_mat("CanalSlateTile", "dark_slate_tile")
    mats = [m_stone, m_ox, m_oak, m_iron, m_brass, m_tile]

    bm = bmesh.new()
    # Twin dressed-ashlar canal lock piers with pointed hydrodynamic cutwaters (`分水尖`)
    for sx in (-1.86, 1.86):
        bm_box(bm, (1.16, 2.76, 0.48), (sx, 0.0, 0.24), bevel=0.024, mi=0)
        bm_box(bm, (0.98, 2.48, 2.52), (sx, 0.0, 1.74), bevel=0.022, mi=0)
        # Pointed triangular cutwater prows upstream & downstream
        for sy in (-1.0, 1.0):
            bm_cyl(bm, 0.52, 0.48, 2.98, (sx, sy * 1.18, 1.49), rot=(0.0, 0.0, math.pi * 0.25), segs=4, mi=0, smooth=False)
        # Beveled coping cornice & stone mooring bollards + forged iron rings
        bm_box(bm, (1.14, 2.86, 0.20), (sx, 0.0, 3.10), bevel=0.018, mi=0)
        for sy in (-1.02, 1.02):
            bm_torus(bm, 0.09, 0.022, (sx - math.copysign(0.50, sx), sy, 2.25), rot=(0.0, math.pi * 0.5, 0.0), maj_segs=12, min_segs=6, mi=3)
        # 2 oxblood-lacquered gatehouse columns per pier on carved stone drum plinths + dougong
        for sy in (-0.78, 0.78):
            bm_lathe(bm, [(0.16, 0.0), (0.14, 0.08), (0.11, 0.14)], (sx, sy, 3.20), segs=12, mi=0)
            bm_cyl(bm, 0.098, 0.090, 1.04, (sx, sy, 3.84), segs=14, mi=1)
            bm_dougong_set(bm, (sx, sy, 4.30), yaw=0.0 if sy > 0 else math.pi, scale=0.54, mi_wood=1, mi_cap=2)

    # Beveled canal sill + mortised horizontal oak sluice balks + riveted forged-iron straps
    bm_box(bm, (2.78, 1.18, 0.26), (0.0, 0.0, 0.13), bevel=0.018, mi=0)
    for iz in range(9):
        pz = 0.40 + iz * 0.26
        bm_box(bm, (2.72, 0.22, 0.235), (0.0, 0.0, pz), bevel=0.012, mi=2)
    # Vertical oak gate stiles & diagonal bracing
    for gx in (-1.18, -0.45, 0.45, 1.18):
        bm_box(bm, (0.14, 0.28, 2.38), (gx, 0.0, 1.46), bevel=0.010, mi=2)
    for hz in (0.64, 1.46, 2.28):
        bm_box(bm, (2.76, 0.30, 0.10), (0.0, 0.0, hz), bevel=0.008, mi=3)
        for rx in (-1.18, -0.78, -0.38, 0.0, 0.38, 0.78, 1.18):
            for sy in (-0.155, 0.155):
                bm_sphere(bm, 0.022, (1.0, 0.6, 1.0), (rx, sy, hz), segs=8, rings=6, mi=4)

    # Planked oak catwalk bridge deck + timber balusters & handrails
    for py in (-0.86, -0.58, -0.29, 0.0, 0.29, 0.58, 0.86):
        bm_box(bm, (4.74, 0.25, 0.14), (0.0, py, 3.28), bevel=0.010, mi=2)
    for sy in (-0.98, 0.98):
        bm_box(bm, (4.74, 0.09, 0.09), (0.0, sy, 3.88), bevel=0.008, mi=1)
        for bx in (-2.10, -1.40, -0.70, 0.0, 0.70, 1.40, 2.10):
            bm_box(bm, (0.07, 0.07, 0.56), (bx, sy, 3.60), bevel=0.006, mi=2)

    # Overhead geared timber winch axle, coiled lifting chains & twin 8-spoke brass-rimmed capstan wheels
    bm_cyl(bm, 0.145, 0.145, 3.62, (0.0, 0.0, 3.86), rot=(0.0, math.pi * 0.5, 0.0), segs=18, mi=2)
    for wx in (-0.92, 0.92):
        # Wound chain coil drum collars
        for k in range(5):
            bm_torus(bm, 0.165, 0.022, (wx - 0.10 + k * 0.05, 0.0, 3.86), rot=(0.0, math.pi * 0.5, 0.0), maj_segs=14, min_segs=6, mi=3)
        # Articulated interlocked vertical chain links descending cleanly from drum to gate clevis
        for k in range(18):
            cz = 2.50 + k * 0.072
            rot_link = (math.pi * 0.5, 0.0, 0.0) if k % 2 == 0 else (math.pi * 0.5, 0.0, math.pi * 0.5)
            bm_torus(bm, 0.044, 0.013, (wx, 0.0, cz), rot=rot_link, maj_segs=10, min_segs=6, mi=3)
    # Twin 8-spoke capstan windlass wheels on outer ends of axle
    for side_x in (-1.42, 1.42):
        bm_torus(bm, 0.46, 0.042, (side_x, 0.0, 3.86), rot=(0.0, math.pi * 0.5, 0.0), maj_segs=20, min_segs=8, mi=4)
        bm_cyl(bm, 0.19, 0.19, 0.12, (side_x, 0.0, 3.86), rot=(0.0, math.pi * 0.5, 0.0), segs=14, mi=3)
        for k in range(4):
            ang = (k / 4.0) * math.pi
            bm_box(bm, (0.06, 0.94, 0.06), (side_x, 0.0, 3.86), rot=(ang, 0.0, 0.0), bevel=0.006, mi=4)

    # Sweeping upturned Yingzao Fashi slate-tiled gatehouse roof (exact 5.00 m width x 5.06 m height!)
    bm_curved_gable_roof(
        bm,
        cx=0.0,
        cy=0.0,
        z_eave=4.36,
        span_x=4.98,
        span_y=2.36,
        rise_z=0.50,
        curve_up=0.16,
        nx=18,
        ny=10,
        tile_ribs=19,
        mi_tile=5,
        mi_ridge=5,
        mi_finial=4,
        add_finials=True,
    )

    finalize_and_export(bm, mats, "m96_bianhe_double_sluice_winch")


# ===========================================================================
# 5. WAVE 5B — Cangzhou Imperial Salt Granary Tower (`沧州御河盐仓`)
# ===========================================================================
elif ASSET_KEY == "cangzhou_granary":
    m_stone = make_pbr_mat("GranaryAshlar", "canal_ashlar")
    m_hemp = make_pbr_mat("HempSaltPlaster", "hemp_salt")
    m_oak = make_pbr_mat("GranaryCedarOak", "seasoned_timber")
    m_brass = make_pbr_mat("ImperialSaltBrass", "tarnished_brass")
    m_ox = make_pbr_mat("GranaryOxblood", "oxblood_lacquer")
    m_tile = make_pbr_mat("GranarySlateTile", "dark_slate_tile")
    m_paper = make_pbr_mat("WatchAtticPaper", "lattice_paper", emission=(0.94, 0.72, 0.36), emission_strength=0.36)
    mats = [m_stone, m_hemp, m_oak, m_brass, m_ox, m_tile, m_paper]

    bm = bmesh.new()
    # Moisture-proof elevated 2-tier ashlar plinth + 3-step front stone staircase (`踏跺`)
    bm_box(bm, (4.54, 4.14, 0.34), (0.0, -0.06, 0.17), bevel=0.024, mi=0)
    bm_box(bm, (4.36, 3.96, 0.30), (0.0, -0.06, 0.48), bevel=0.020, mi=0)
    # 3 carved front steps + cheek walls (`垂带`)
    bm_box(bm, (1.84, 0.24, 0.18), (0.0, 2.34, 0.09), bevel=0.014, mi=0)
    bm_box(bm, (1.76, 0.24, 0.36), (0.0, 2.16, 0.18), bevel=0.014, mi=0)
    bm_box(bm, (1.68, 0.24, 0.54), (0.0, 1.98, 0.27), bevel=0.014, mi=0)
    for sx in (-0.96, 0.96):
        bm_box(bm, (0.14, 0.68, 0.58), (sx, 2.14, 0.29), bevel=0.012, mi=0)

    # Lower lime-plaster & slatted-timber salt warehouse core
    bm_box(bm, (3.58, 3.08, 2.12), (0.0, -0.10, 1.68), bevel=0.018, mi=1)
    # Recessed mortised double oak granary doors with iron/brass hinges & knockers
    bm_box(bm, (1.32, 0.14, 1.80), (0.0, 1.46, 1.52), bevel=0.012, mi=2)
    bm_box(bm, (0.04, 0.16, 1.76), (0.0, 1.48, 1.52), bevel=0.004, mi=4)
    for hz in (0.92, 1.52, 2.12):
        bm_box(bm, (1.28, 0.17, 0.06), (0.0, 1.48, hz), bevel=0.004, mi=3)
    for kx in (-0.16, 0.16):
        bm_torus(bm, 0.055, 0.014, (kx, 1.56, 1.44), rot=(math.pi * 0.5, 0.0, 0.0), maj_segs=12, min_segs=6, mi=3)
    # Imperial framed brass plaque (`沧州官盐仓`)
    bm_box(bm, (1.12, 0.11, 0.34), (0.0, 1.52, 2.54), bevel=0.008, mi=2)
    bm_box(bm, (0.96, 0.13, 0.24), (0.0, 1.54, 2.54), bevel=0.006, mi=3)

    # Ventilated wooden louver windows on East/West/North facades
    for sx, yaw in ((-1.80, math.pi * 0.5), (1.80, -math.pi * 0.5)):
        bm_lattice_window(bm, (sx, -0.10, 1.76), 1.42, 0.88, 0.09, yaw=yaw, cols=6, rows=3, mi_frame=2, mi_paper=6)
    bm_lattice_window(bm, (0.0, -1.65, 1.76), 1.64, 0.88, 0.09, yaw=math.pi, cols=6, rows=3, mi_frame=2, mi_paper=6)

    # 8 Round oxblood-lacquered perimeter columns on carved stone drum plinths + perimeter dougong
    for sx in (-1.92, -0.78, 0.78, 1.92):
        for sy in (-1.68, 1.68):
            bm_lathe(bm, [(0.16, 0.0), (0.14, 0.08), (0.11, 0.14)], (sx, sy, 0.62), segs=12, mi=0)
            bm_cyl(bm, 0.098, 0.088, 2.08, (sx, sy, 1.78), segs=14, mi=4)
            bm_dougong_set(bm, (sx, sy, 2.74), yaw=0.0 if sy > 0 else math.pi, scale=0.56, mi_wood=4, mi_cap=2)
    # Perimeter eaves architrave tie beams
    for sy in (-1.68, 1.68):
        bm_box(bm, (4.06, 0.16, 0.16), (0.0, sy, 2.66), bevel=0.010, mi=4)
    for sx in (-1.92, 1.92):
        bm_box(bm, (0.16, 3.56, 0.16), (sx, 0.0, 2.66), bevel=0.010, mi=4)

    # 6 Sculpted organic hemp salt bales with rope cinch bindings on wooden front porch pallets
    for px in (-1.36, 1.36):
        bm_box(bm, (0.86, 0.58, 0.06), (px, 1.66, 0.66), bevel=0.006, mi=2)
    for bx, by, bz in (
        (-1.36, 1.66, 0.86),
        (-1.36, 1.66, 1.20),
        (-1.32, 1.66, 1.52),
        (1.36, 1.66, 0.86),
        (1.36, 1.66, 1.20),
        (1.30, 1.66, 1.52),
    ):
        bm_sphere(bm, 0.34, (1.05, 0.68, 0.52), (bx, by, bz), segs=14, rings=10, mi=1)
        for rx in (-0.14, 0.14):
            bm_torus(bm, 0.19, 0.016, (bx + rx, by, bz), rot=(0.0, math.pi * 0.5, 0.0), maj_segs=12, min_segs=6, mi=2)

    # Lower sweeping upturned 4-way Yingzao Fashi slate skirt roof (`重檐下层`)
    bm_curved_hip_roof(
        bm,
        cx=0.0,
        cy=-0.06,
        z_eave=2.84,
        span_x=4.88,
        span_y=4.44,
        rise_z=0.56,
        ridge_x=0.60,
        curve_up=0.22,
        nx=16,
        ny=16,
        ribs_per_side=11,
        mi_tile=5,
        mi_ridge=5,
        mi_finial=3,
    )

    # Upper ventilated salt-watch attic (`气楼`) with dense lattice windows on all 4 facades + dougong
    bm_box(bm, (2.64, 2.24, 1.04), (0.0, -0.06, 3.60), bevel=0.015, mi=2)
    bm_lattice_window(bm, (0.0, 1.07, 3.64), 1.92, 0.58, 0.08, yaw=0.0, cols=7, rows=2, mi_frame=4, mi_paper=6)
    bm_lattice_window(bm, (0.0, -1.19, 3.64), 1.92, 0.58, 0.08, yaw=math.pi, cols=7, rows=2, mi_frame=4, mi_paper=6)
    bm_lattice_window(bm, (1.33, -0.06, 3.64), 1.56, 0.58, 0.08, yaw=-math.pi * 0.5, cols=6, rows=2, mi_frame=4, mi_paper=6)
    bm_lattice_window(bm, (-1.33, -0.06, 3.64), 1.56, 0.58, 0.08, yaw=math.pi * 0.5, cols=6, rows=2, mi_frame=4, mi_paper=6)
    for ux in (-1.05, 0.0, 1.05):
        for sy in (-1.12, 1.00):
            bm_dougong_set(bm, (ux, sy, 4.08), yaw=0.0 if sy > 0 else math.pi, scale=0.48, mi_wood=4, mi_cap=2)

    # Upper sweeping curved hip-gable roof + brass lotus finial (`5.22 m` exact!)
    bm_curved_hip_roof(
        bm,
        cx=0.0,
        cy=-0.06,
        z_eave=4.18,
        span_x=3.74,
        span_y=3.20,
        rise_z=0.70,
        ridge_x=1.40,
        curve_up=0.18,
        nx=14,
        ny=12,
        ribs_per_side=9,
        mi_tile=5,
        mi_ridge=5,
        mi_finial=3,
    )
    bm_box(bm, (1.56, 0.16, 0.16), (0.0, -0.06, 4.92), bevel=0.015, mi=5)
    bm_lathe(
        bm,
        [(0.12, 0.0), (0.09, 0.07), (0.07, 0.14), (0.09, 0.19), (0.016, 0.30)],
        (0.0, -0.06, 4.92),
        segs=16,
        mi=3,
    )

    finalize_and_export(bm, mats, "m96_cangzhou_salt_granary_tower")


# ===========================================================================
# 6. WAVE 5B — Luzhou Tea-Horse Imperial Relay Archway (`庐州茶马官驿坊`)
# ===========================================================================
elif ASSET_KEY == "luzhou_relay_arch":
    m_stone = make_pbr_mat("RelayAshlarBase", "canal_ashlar")
    m_ox = make_pbr_mat("RelayOxbloodPillar", "oxblood_lacquer")
    m_brass = make_pbr_mat("RelayGiltBrass", "tarnished_brass")
    m_oak = make_pbr_mat("RelayOakBeam", "seasoned_timber")
    m_tile = make_pbr_mat("RelaySlateTile", "dark_slate_tile")
    m_iron = make_pbr_mat("RelayHitchIron", "cast_iron")
    mats = [m_stone, m_ox, m_brass, m_oak, m_tile, m_iron]

    bm = bmesh.new()
    pillar_xs = (-2.08, -0.96, 0.96, 2.08)
    for px in pillar_xs:
        is_inner = abs(px) < 1.2
        bm_box(bm, (0.58, 0.78, 0.24), (px, 0.0, 0.12), bevel=0.018, mi=0)
        bm_box(bm, (0.48, 0.64, 0.18), (px, 0.0, 0.33), bevel=0.014, mi=0)
        bm_lathe(bm, [(0.21, 0.0), (0.20, 0.09), (0.16, 0.17), (0.14, 0.22)], (px, 0.0, 0.42), segs=16, mi=0)
        h = 3.54 if is_inner else 2.94
        bm_cyl(bm, 0.142, 0.126, h, (px, 0.0, 0.64 + h * 0.5), segs=18, mi=1)
        # Brass pillar ferrules
        bm_cyl(bm, 0.148, 0.148, 0.08, (px, 0.0, 0.70), segs=16, mi=2)
        bm_cyl(bm, 0.136, 0.136, 0.07, (px, 0.0, 0.64 + h - 0.14), segs=16, mi=2)
        # Front & back carved stone Baogushi drums
        bm_baogushi(bm, (px, 0.34, 0.36), yaw=0.0, scale=0.62, mi_stone=0)
        bm_baogushi(bm, (px, -0.34, 0.36), yaw=math.pi, scale=0.62, mi_stone=0)
        # Side brass horse-hitching rings mounted on forged iron brackets on outer pillars
        if not is_inner:
            for sy in (-1.0, 1.0):
                bm_box(bm, (0.08, 0.16, 0.10), (px, sy * 0.18, 1.38), bevel=0.006, mi=5)
                bm_torus(bm, 0.088, 0.018, (px, sy * 0.26, 1.32), rot=(0.0, math.pi * 0.5, 0.0), maj_segs=14, min_segs=8, mi=2)

    # Central architrave beams, scroll knee-braces (`雀替`), openwork lattice transom & gilded Imperial plaque
    bm_box(bm, (2.22, 0.24, 0.22), (0.0, 0.0, 3.20), bevel=0.014, mi=3)
    bm_box(bm, (2.42, 0.28, 0.24), (0.0, 0.0, 4.00), bevel=0.014, mi=1)
    for sx in (-0.74, 0.74):
        bm_box(bm, (0.34, 0.14, 0.24), (sx, 0.0, 2.98), rot=(0.0, sx * 0.28, 0.0), bevel=0.012, mi=3)
    # Openwork lattice flanking central Imperial Tea-Post plaque
    for lx in (-0.78, -0.66, 0.66, 0.78):
        bm_box(bm, (0.045, 0.12, 0.56), (lx, 0.0, 3.60), bevel=0.005, mi=3)
    for lz in (3.44, 3.76):
        bm_box(bm, (1.84, 0.10, 0.045), (0.0, 0.0, lz), bevel=0.005, mi=3)
    bm_box(bm, (1.28, 0.16, 0.50), (0.0, 0.0, 3.60), bevel=0.012, mi=3)
    bm_box(bm, (1.12, 0.19, 0.36), (0.0, 0.0, 3.60), bevel=0.008, mi=2)

    # Central row of 5 carved dougong sets (front & back) under main Imperial roof
    for bx in (-0.96, -0.48, 0.0, 0.48, 0.96):
        bm_dougong_set(bm, (bx, 0.0, 4.10), yaw=0.0, scale=0.58, mi_wood=1, mi_cap=3)
        bm_dougong_set(bm, (bx, 0.0, 4.10), yaw=math.pi, scale=0.58, mi_wood=1, mi_cap=3)

    # Flanking wing bays: architraves, lattice transoms, dougong & sweeping upturned slate wing roofs
    for sx in (-1.52, 1.52):
        bm_box(bm, (1.36, 0.22, 0.20), (sx, 0.0, 2.86), bevel=0.012, mi=3)
        bm_box(bm, (1.42, 0.24, 0.18), (sx, 0.0, 3.24), bevel=0.012, mi=1)
        for dx in (-0.36, 0.0, 0.36):
            bm_box(bm, (0.045, 0.10, 0.24), (sx + dx, 0.0, 3.05), bevel=0.004, mi=3)
            bm_dougong_set(bm, (sx + dx, 0.0, 3.30), yaw=0.0, scale=0.48, mi_wood=1, mi_cap=3)
            bm_dougong_set(bm, (sx + dx, 0.0, 3.30), yaw=math.pi, scale=0.48, mi_wood=1, mi_cap=3)
        bm_curved_gable_roof(
            bm,
            cx=sx,
            cy=0.0,
            z_eave=3.48,
            span_x=1.68,
            span_y=1.18,
            rise_z=0.38,
            curve_up=0.14,
            nx=10,
            ny=8,
            tile_ribs=9,
            mi_tile=4,
            mi_ridge=4,
            mi_finial=2,
            add_finials=True,
        )

    # Elevated sweeping upturned central imperial gable roof (`5.00 m` exact height!)
    bm_curved_gable_roof(
        bm,
        cx=0.0,
        cy=0.0,
        z_eave=4.30,
        span_x=2.84,
        span_y=1.48,
        rise_z=0.48,
        curve_up=0.18,
        nx=14,
        ny=10,
        tile_ribs=13,
        mi_tile=4,
        mi_ridge=4,
        mi_finial=2,
        add_finials=True,
    )

    finalize_and_export(bm, mats, "m96_luzhou_tea_horse_relay_arch")


# ===========================================================================
# 7. WAVE 5B — Zigong Zhuotong Bamboo Deep-Bore Salt Derrick (`自贡卓筒盐井`)
# ===========================================================================
elif ASSET_KEY == "zigong_derrick":
    m_stone = make_pbr_mat("WellheadStone", "canal_ashlar")
    m_iron = make_pbr_mat("BrinePanIron", "cast_iron")
    m_bamb = make_pbr_mat("SichuanBamboo", "seasoned_bamboo")
    m_oak = make_pbr_mat("BullWheelOak", "seasoned_timber")
    m_hemp = make_pbr_mat("SaltCrystalHemp", "hemp_salt")
    m_ember = make_pbr_mat("FurnaceEmber", "kiln_ember", emission=(0.95, 0.36, 0.10), emission_strength=1.6)
    m_brass = make_pbr_mat("HoistAxleBrass", "tarnished_brass")
    mats = [m_stone, m_iron, m_bamb, m_oak, m_hemp, m_ember, m_brass]

    bm = bmesh.new()
    # 1. Stepped octagonal dressed-stone brine wellhead (`卓筒井口`) + iron bore casing + bamboo brine pipe
    bm_cyl(bm, 0.84, 0.80, 0.16, (0.0, 0.0, 0.08), segs=8, mi=0, smooth=False)
    bm_lathe(bm, [(0.74, 0.0), (0.72, 0.24), (0.68, 0.28), (0.48, 0.28), (0.46, 0.06)], (0.0, 0.0, 0.16), segs=20, mi=0)
    bm_lathe(bm, [(0.45, 0.0), (0.45, 0.30), (0.38, 0.30), (0.38, 0.04)], (0.0, 0.0, 0.16), segs=18, mi=1)
    # Brine conduit bamboo pipe running cleanly from wellhead lip over the rim of the west cast-iron salt pan
    p_pipe0 = Vector((-0.56, 0.04, 0.44))
    p_pipe1 = Vector((-0.94, 0.14, 0.74))
    dv_p = p_pipe1 - p_pipe0
    q_p = Vector((0.0, 0.0, 1.0)).rotation_difference(dv_p.normalized())
    bm_cyl(bm, 0.048, 0.044, dv_p.length + 0.12, (p_pipe0 + p_pipe1) * 0.5, rot=q_p.to_euler("XYZ"), segs=10, mi=2)
    # Vertical wooden trestle fork supporting the brine pipe
    bm_cyl(bm, 0.032, 0.028, 0.56, (-0.78, 0.10, 0.28), segs=8, mi=3)

    # 2. Towering Northern Song lashed-bamboo A-frame drilling derrick (`卓筒天车`, 5.22 m!)
    def add_bamboo_pole(p0: Vector, p1: Vector, r_bot: float, r_top: float, node_step: float = 0.55):
        dv = p1 - p0
        length = dv.length
        mid = (p0 + p1) * 0.5
        q = Vector((0.0, 0.0, 1.0)).rotation_difference(dv.normalized())
        bm_cyl(bm, r_bot, r_top, length, mid, rot=q.to_euler("XYZ"), segs=12, mi=2)
        # Raised 3D bamboo culm nodes along the stalk
        n_nodes = max(1, int(length / node_step))
        for k in range(1, n_nodes):
            t = k / float(n_nodes)
            np_pos = p0.lerp(p1, t)
            nr = r_bot + (r_top - r_bot) * t
            bm_torus(bm, nr * 1.05, nr * 0.14, np_pos, rot=q.to_euler("XYZ"), maj_segs=10, min_segs=6, mi=2)

    leg_bases = [(-1.08, -1.04), (1.08, -1.04), (1.08, 1.04), (-1.08, 1.04)]
    leg_tops = [(-0.24, -0.24), (0.24, -0.24), (0.24, 0.24), (-0.24, 0.24)]
    for (bx, by), (tx, ty) in zip(leg_bases, leg_tops):
        # Stone footing shoe
        bm_box(bm, (0.28, 0.28, 0.14), (bx, by, 0.07), bevel=0.014, mi=0)
        p0 = Vector((bx, by, 0.10))
        p1 = Vector((tx, ty, 5.10))
        add_bamboo_pole(p0, p1, 0.105, 0.072, node_step=0.58)

    # 4 Ascending tiers of horizontal braces + diagonal X-braces + woven hemp lashing collars (`竹篾绑扎`)
    tiers = [0.22, 0.44, 0.66, 0.86]
    tier_pts = []
    for t in tiers:
        pts = [Vector((bx, by, 0.10)).lerp(Vector((tx, ty, 5.10)), t) for (bx, by), (tx, ty) in zip(leg_bases, leg_tops)]
        tier_pts.append(pts)
        for i in range(4):
            a = pts[i]
            b = pts[(i + 1) % 4]
            add_bamboo_pole(a, b, 0.052, 0.052, node_step=0.45)
            # Hemp lashing collar at each joint
            bm_torus(bm, 0.115 - t * 0.025, 0.024, a, maj_segs=10, min_segs=6, mi=4)
    # Diagonal bamboo cross-bracing between lower 3 tiers
    for ti in range(len(tier_pts) - 1):
        p_lo, p_hi = tier_pts[ti], tier_pts[ti + 1]
        for i in range(4):
            j = (i + 1) % 4
            add_bamboo_pole(p_lo[i], p_hi[j], 0.036, 0.036, node_step=0.70)

    # Crown timber yoke + grooved spoked crown pulley (`天滑轮`) + upturned weather cap (5.22 m!)
    bm_box(bm, (0.76, 0.72, 0.12), (0.0, 0.0, 4.62), bevel=0.012, mi=3)
    for sy in (-0.28, 0.28):
        bm_box(bm, (0.64, 0.10, 0.50), (0.0, sy, 4.92), bevel=0.010, mi=3)
    bm_torus(bm, 0.28, 0.048, (0.0, 0.0, 4.92), rot=(math.pi * 0.5, 0.0, 0.0), maj_segs=18, min_segs=8, mi=3)
    bm_cyl(bm, 0.09, 0.09, 0.14, (0.0, 0.0, 4.92), rot=(math.pi * 0.5, 0.0, 0.0), segs=12, mi=6)
    for k in range(3):
        bm_box(bm, (0.52, 0.05, 0.05), (0.0, 0.0, 4.92), rot=(0.0, k * math.pi / 3.0, 0.0), bevel=0.005, mi=3)
    bm_cyl(bm, 0.045, 0.045, 0.84, (0.0, 0.0, 4.92), rot=(math.pi * 0.5, 0.0, 0.0), segs=10, mi=1)
    # Pitched small oak weather cap above crown pulley
    bm_box(bm, (0.86, 0.44, 0.06), (0.0, -0.18, 5.18), rot=(0.24, 0.0, 0.0), bevel=0.006, mi=3)
    bm_box(bm, (0.86, 0.44, 0.06), (0.0, 0.18, 5.18), rot=(-0.24, 0.0, 0.0), bevel=0.006, mi=3)

    # Hoist cable down into well + diagonal cable to bull-wheel + detailed bamboo brine bailer (`汲卤筒`)
    bm_cyl(bm, 0.018, 0.018, 2.74, (0.0, 0.0, 3.50), segs=8, mi=1)
    p_top_c = Vector((0.26, 0.0, 4.90))
    p_whl_c = Vector((1.40, 0.10, 1.18))
    dv_c = p_whl_c - p_top_c
    q_c = Vector((0.0, 0.0, 1.0)).rotation_difference(dv_c.normalized())
    bm_cyl(bm, 0.016, 0.016, dv_c.length, (p_top_c + p_whl_c) * 0.5, rot=q_c.to_euler("XYZ"), segs=8, mi=1)
    # Bamboo bailer with node rings & forged iron valve collar
    add_bamboo_pole(Vector((0.0, 0.0, 0.78)), Vector((0.0, 0.0, 2.22)), 0.095, 0.088, node_step=0.34)
    bm_cyl(bm, 0.106, 0.106, 0.09, (0.0, 0.0, 0.84), segs=14, mi=1)
    bm_torus(bm, 0.095, 0.016, (0.0, 0.0, 2.22), rot=(math.pi * 0.5, 0.0, 0.0), maj_segs=12, min_segs=6, mi=6)

    # 3. East Side: Multi-Spoke Wooden Bull-Wheel Hoist (`大车盘`)
    bm_box(bm, (0.48, 0.48, 0.16), (1.42, 0.10, 0.08), bevel=0.014, mi=0)
    bm_cyl(bm, 0.115, 0.100, 1.62, (1.42, 0.10, 0.89), segs=14, mi=3)
    for wz in (0.94, 1.32):
        bm_torus(bm, 0.60, 0.048, (1.42, 0.10, wz), maj_segs=22, min_segs=8, mi=3)
        for k in range(4):
            bm_box(bm, (1.18, 0.06, 0.06), (1.42, 0.10, wz), rot=(0.0, 0.0, k * math.pi * 0.25), bevel=0.005, mi=2)
    for k in range(12):
        a = (k / 12.0) * math.tau
        bm_cyl(bm, 0.024, 0.024, 0.42, (1.42 + math.cos(a) * 0.58, 0.10 + math.sin(a) * 0.58, 1.13), segs=6, mi=2)
    # Wound rope coils around bull-wheel drum
    for rz in (1.02, 1.09, 1.16, 1.23):
        bm_torus(bm, 0.62, 0.022, (1.42, 0.10, rz), maj_segs=20, min_segs=6, mi=4)

    # 4. West Side: Stone Brine-Boiling Furnace (`盐锅灶`) + Flanged Cast-Iron Salt Cauldron + Crystalline Salt Mound
    bm_cyl(bm, 0.62, 0.56, 0.54, (-1.38, 0.18, 0.27), segs=16, mi=0)
    # Recessed firebox mouth with glowing embers
    bm_box(bm, (0.34, 0.22, 0.26), (-1.38, 0.70, 0.20), bevel=0.010, mi=1)
    bm_box(bm, (0.24, 0.18, 0.18), (-1.38, 0.72, 0.18), bevel=0.008, mi=5)
    # Lathe-revolved broad cast-iron salt pan (`铁盐锅`)
    pan_prof = [(0.42, 0.0), (0.58, 0.08), (0.66, 0.22), (0.70, 0.25), (0.64, 0.25), (0.52, 0.12), (0.38, 0.06)]
    bm_lathe(bm, pan_prof, (-1.38, 0.18, 0.50), segs=24, mi=1)
    # Sculpted crystalline salt mound + woven salt basket beside furnace
    bm_lathe(bm, [(0.48, 0.0), (0.42, 0.08), (0.26, 0.16), (0.08, 0.21)], (-1.38, 0.18, 0.64), segs=18, mi=4)
    bm_lathe(bm, [(0.18, 0.0), (0.23, 0.14), (0.25, 0.30), (0.21, 0.30), (0.17, 0.10)], (-1.68, -0.52, 0.0), segs=14, mi=2)
    bm_sphere(bm, 0.20, (1.0, 1.0, 0.55), (-1.68, -0.52, 0.30), segs=12, rings=8, mi=4)

    finalize_and_export(bm, mats, "m96_zigong_zhuotong_salt_derrick")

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
        raise RuntimeError(f"Blender M100 bake failed for {filename}:\n{proc.stdout}\n{proc.stderr}")
    info = inspect_glb(out_glb)
    ok, errs, parity = validate_glb_upgrade(info, baseline)
    info["elapsed_s"] = round(time.perf_counter() - t0, 2)
    info["before"] = baseline
    info["parity"] = parity
    info["valid"] = ok
    info["errors"] = errs
    if preview_png:
        info["preview_png"] = preview_png
    return info


def audit_all_wave5_glbs() -> list[dict[str, Any]]:
    """Inspect and validate all 7 Wave 5A/5B GLBs currently on disk against BEFORE baseline."""
    results: list[dict[str, Any]] = []
    for filename, baseline in sorted(WAVE5_BEFORE_BASELINE.items()):
        glb_path = REPO_ROOT / baseline["rel_path"]
        info = inspect_glb(glb_path)
        ok, errs, parity = validate_glb_upgrade(info, baseline)
        info["before"] = baseline
        info["parity"] = parity
        info["valid"] = ok
        info["errors"] = errs
        results.append(info)
    return results


def upgrade_all_wave5_glbs(*, render_previews: bool = False) -> list[dict[str, Any]]:
    """Upgrade all 7 Wave 5A/5B GLBs in parallel via Blender 5.3.0 and validate every asset."""
    blender_exe = find_blender()
    if blender_exe is None:
        raise FileNotFoundError("Blender 5.3 executable not found on E:/H:/PATH")
    TEX_CACHE_DIR.mkdir(parents=True, exist_ok=True)
    generate_m100_pbr_kit(TEX_CACHE_DIR)

    with tempfile.TemporaryDirectory(dir=str(TEX_CACHE_DIR)) as td:
        worker_script = Path(td) / "m100_wave5_worker.py"
        worker_script.write_text(BLENDER_M100_WORKER, encoding="utf-8")
        items = sorted(WAVE5_BEFORE_BASELINE.items())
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
    parser = argparse.ArgumentParser(description="M100 Wave 5A/5B Hero GLB Upgrader & Validator")
    parser.add_argument("--verify-only", action="store_true", help="Inspect and validate existing GLBs without re-baking")
    parser.add_argument("--preview", action="store_true", help="Also render 640x480 preview PNGs to E:\\tmp\\jianghu\\m100_previews")
    parser.add_argument("--json-out", type=str, default="", help="Optional path to dump JSON results")
    args = parser.parse_args(argv)

    t0 = time.perf_counter()
    if args.verify_only:
        results = audit_all_wave5_glbs()
    else:
        results = upgrade_all_wave5_glbs(render_previews=args.preview)

    all_ok = True
    print(f"[m100_wave5_upgrade] {'VERIFY' if args.verify_only else 'UPGRADE'} 7 Wave 5A/5B Hero GLBs ({time.perf_counter() - t0:.2f}s):")
    for r in results:
        b = r["before"]
        p = r["parity"]
        status = "PASS" if r["valid"] else "FAIL"
        if not r["valid"]:
            all_ok = False
        print(
            f"  [{status}] {r['file']:44s} "
            f"tris: {b['tris']:4d} -> {r['tris']:5d} ({p['density_mult']:5.2f}x) | "
            f"mats: {b['materials']}->{r['materials']} (MR={r['mr_textured_materials']}) | "
            f"AABB drift={p['max_rel_err']*100:.2f}% | y_min={r['y_min_m']:.4f}m | "
            f"{r['bytes']//1024:4d} KiB"
        )
        for err in r["errors"]:
            print(f"         ERR: {err}")

    if args.json_out:
        out_p = Path(args.json_out)
        out_p.parent.mkdir(parents=True, exist_ok=True)
        out_p.write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")

    return 0 if all_ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
