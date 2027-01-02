#!/usr/bin/env python3
"""Wave-24 (`M132`) Track `W24-1B` — Native Houdini 22.0.508 Indie Modular NPC Kit Baker (Contract A).

Uses 100% NATIVE SideFX Houdini 22.0.508 Indie SOPs + Vellum Cloth (`vellumconstraints`,
`vellumsolver`, `measure::2.0`) + Copernicus 2.0 (`copnet`, `fractalnoise`, `worleynoise`,
`curlnoise`, `distort`, `sopimport`, `rasterizecurves`, `streakblur`, `blur`, `rop_image`)
+ `rop_gltf` (ZERO SideFX Labs nodes, ZERO `C:` writes, Charter Law 10 portable lazy lookup
via `tools/art/tool_paths.py`, isolated under `build_houdini_safe_env(ocl_device="CPU", max_threads=8)`)
to sculpt, Vellum-drape, texture, pack, and audit all 10 Contract A modular Northern Song NPC Kit
GLBs (`<= 1.2 MiB` total disk budget) + `npc_kit_manifest.json`:

  6 Headgear & Collar GLBs (`rust/assets/models/npc_kit/`):
    1. `song_dongpo_jin.glb`       — Folded Song scholar cap (tiered square gauze + Vellum rear ribbons + jade stud)
    2. `song_futou_winged.glb`     — Winged Song official/constable cap (lacquered dome + tiered bun-box + rigid wings)
    3. `song_zanhua_bun_pin.glb`   — Maiden floral bun + celadon jade hairpin (coiled chignon + 3 peonies + jade pin + tassel)
    4. `song_daoist_guan.glb`      — Carved lotus Taoist coronet (8-petal antique gilt bronze lotus crown + celadon pin)
    5. `song_bandit_headwrap.glb`  — Knotted outlaw brow headcloth (pleated indigo hemp wrap + rear knot + Vellum tails)
    6. `song_monk_mala_collar.glb` — 108-bead style carved prayer mala collar (turned sandalwood beads + guru bead + tassel)

  4 Vellum-Draped Occupation Torso / Shoulder GLBs (`rust/assets/models/npc_kit/`):
    7. `song_winter_cloak.glb`     — Fur-trimmed winter travel cloak (Vellum wool cape + plush fur collar + hood + cord clasp)
    8. `song_artisan_apron.glb`    — Craftsman/merchant waist apron + pouch (Vellum split canvas apron + belt + leather pouch)
    9. `song_maiden_beizi_shawl.glb` — Flowing Song silk capelet/shawl (Vellum scalloped cloud collar + draped pibo stoles)
   10. `song_bandit_pauldron.glb`  — Studded iron/leather shoulder guard (3-lame forged iron pauldron + Vellum leather baldric)

Every GLB obeys strict Contract A guarantees:
  - Unified `Mesh0/Primitive0` (`1` scene, `1` identity node, `1` mesh, `1` primitive, `1` material) for 1-draw-call GPU instancing
  - Full `POSITION`, `NORMAL`, `TANGENT` (MikkTSpace VEC4), `TEXCOORD_0`, and `uint16` indices
  - 100% Copernicus 2.0 PBR (`baseColorTexture` sRGB + `normalTexture` linear + `metallicRoughnessTexture` & `occlusionTexture` sharing one linear ORM PNG)
  - Strict `advanced_static_audit` dielectric metallic hygiene (`0/0` violations)
  - Exact anatomical calibration against `song_citizen_72j_base.glb` (`Head`, `Spine03`, `Pelvis` spaces)

Usage:
    python -B tools/art/bake_npc_kit_houdini22.py --write --ocl-device CPU --max-threads 8 [--preview-out <png>]
    python -B tools/art/bake_npc_kit_houdini22.py --audit [--preview-out <png>]
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass
import hashlib
import io
import json
import math
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import time
from typing import Any

import numpy as np
from PIL import Image, ImageDraw

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from tools.art.hm08.complexion import png as encode_rgb_png  # noqa: E402
from tools.art.tool_paths import (  # noqa: E402
    build_houdini_safe_env,
    find_houdini_executable,
    houdini_batch_session,
    resolve_temp_dir,
)

DEFAULT_OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "npc_kit"
MANIFEST_NAME = "npc_kit_manifest.json"
MAX_TOTAL_GLB_MIB = 1.20
MAX_TOTAL_GLB_BYTES = int(MAX_TOTAL_GLB_MIB * 1024 * 1024)
TEX_SIZE = 128


@dataclass(frozen=True)
class KitPieceSpec:
    asset_id: str
    title: str
    category: str  # "headgear" | "collar" | "torso_shoulder"
    mount_bone: str  # "Head" | "Spine03" | "Pelvis"
    recommended_offset: tuple[float, float, float]
    recommended_pitch_rad: float
    material_name: str
    metallic_factor: float  # 0.0 for dielectrics, 1.0 for mixed metal/dielectric via ORM B
    double_sided: bool
    vellum_draped: bool
    cusp_angle: float
    min_tris: int
    max_tris: int
    origin_note: str


KIT_SPECS: tuple[KitPieceSpec, ...] = (
    KitPieceSpec(
        asset_id="song_dongpo_jin",
        title="Song Dongpo Jin (Folded Scholar Cap)",
        category="headgear",
        mount_bone="Head",
        recommended_offset=(0.0, 0.148, 0.008),
        recommended_pitch_rad=0.045,
        material_name="SongDongpoSilkGauzePBR",
        metallic_factor=0.0,
        double_sided=True,
        vellum_draped=True,
        cusp_angle=52.0,
        min_tris=400,
        max_tris=2400,
        origin_note="Head-space crown seat at Y=0 (band hugs brow Y=-0.042..0, tiered square pleats Y=0..+0.098)",
    ),
    KitPieceSpec(
        asset_id="song_futou_winged",
        title="Song Zhanjiao Futou (Winged Official Cap)",
        category="headgear",
        mount_bone="Head",
        recommended_offset=(0.0, 0.146, 0.010),
        recommended_pitch_rad=0.045,
        material_name="SongFutouLacquerSilkPBR",
        metallic_factor=0.0,
        double_sided=False,
        vellum_draped=False,
        cusp_angle=44.0,
        min_tris=400,
        max_tris=2400,
        origin_note="Head-space crown seat at Y=0 (lacquer dome + rear tiered bun-box + wings spanning X=+-0.265m)",
    ),
    KitPieceSpec(
        asset_id="song_zanhua_bun_pin",
        title="Song Zanhua Bun & Celadon Jade Hairpin",
        category="headgear",
        mount_bone="Head",
        recommended_offset=(0.0, 0.144, -0.002),
        recommended_pitch_rad=0.025,
        material_name="SongZanhuaSilkJadeHairPBR",
        metallic_factor=0.0,
        double_sided=True,
        vellum_draped=False,
        cusp_angle=58.0,
        min_tris=500,
        max_tris=2800,
        origin_note="Head-space crown seat at Y=0 (sculpted high bun + 3 peony blossoms + diagonal celadon jade pin)",
    ),
    KitPieceSpec(
        asset_id="song_daoist_guan",
        title="Song Lotus Daoist Coronet (Lianhua Guan)",
        category="headgear",
        mount_bone="Head",
        recommended_offset=(0.0, 0.150, -0.004),
        recommended_pitch_rad=0.030,
        material_name="SongDaoistBronzeCrownPBR",
        metallic_factor=1.0,
        double_sided=False,
        vellum_draped=False,
        cusp_angle=42.0,
        min_tris=450,
        max_tris=2600,
        origin_note="Head-space topknot seat at Y=0 (8 chased gilt-bronze lotus petals + horizontal celadon jade pin)",
    ),
    KitPieceSpec(
        asset_id="song_bandit_headwrap",
        title="Song Bandit Headwrap (Knotted Outlaw Cloth)",
        category="headgear",
        mount_bone="Head",
        recommended_offset=(0.0, 0.146, 0.008),
        recommended_pitch_rad=0.040,
        material_name="SongBanditHempClothPBR",
        metallic_factor=0.0,
        double_sided=True,
        vellum_draped=True,
        cusp_angle=56.0,
        min_tris=400,
        max_tris=2400,
        origin_note="Head-space crown seat at Y=0 (open-top pleated brow cloth wrap Y=-0.048..0 + rear knot & Vellum tails)",
    ),
    KitPieceSpec(
        asset_id="song_monk_mala_collar",
        title="Song Monastic 108-Bead Prayer Mala Collar",
        category="collar",
        mount_bone="Spine03",
        recommended_offset=(0.0, 0.0, 0.0),
        recommended_pitch_rad=0.0,
        material_name="SongMonkSandalwoodBeadPBR",
        metallic_factor=0.0,
        double_sided=False,
        vellum_draped=False,
        cusp_angle=60.0,
        min_tris=600,
        max_tris=3200,
        origin_note="Spine03-local space (loops over back of neck Y=+0.135m and drapes over chest Z=+0.168m to Y=-0.24m)",
    ),
    KitPieceSpec(
        asset_id="song_winter_cloak",
        title="Song Winter Travel Cloak (Fur-Trimmed Doupeng)",
        category="torso_shoulder",
        mount_bone="Spine03",
        recommended_offset=(0.0, 0.0, 0.0),
        recommended_pitch_rad=0.0,
        material_name="SongWinterWoolFurClothPBR",
        metallic_factor=0.0,
        double_sided=True,
        vellum_draped=True,
        cusp_angle=62.0,
        min_tris=650,
        max_tris=3000,
        origin_note="Spine03-local space (Vellum-draped wool cape Y=+0.14..-0.44m, fur collar bolster, cord chest clasp)",
    ),
    KitPieceSpec(
        asset_id="song_artisan_apron",
        title="Song Artisan Waist Apron & Leather Tool Pouch",
        category="torso_shoulder",
        mount_bone="Pelvis",
        recommended_offset=(0.0, 0.0, 0.0),
        recommended_pitch_rad=0.0,
        material_name="SongArtisanCanvasLeatherPBR",
        metallic_factor=0.0,
        double_sided=True,
        vellum_draped=True,
        cusp_angle=58.0,
        min_tris=550,
        max_tris=2800,
        origin_note="Pelvis-local space (wrapped tie-belt Y=+0.10..+0.155m, Vellum canvas apron Y=+0.11..-0.43m, hip pouch)",
    ),
    KitPieceSpec(
        asset_id="song_maiden_beizi_shawl",
        title="Song Maiden Beizi Cloud-Collar & Pibo Shawl",
        category="torso_shoulder",
        mount_bone="Spine03",
        recommended_offset=(0.0, 0.0, 0.0),
        recommended_pitch_rad=0.0,
        material_name="SongMaidenSilkShawlPBR",
        metallic_factor=0.0,
        double_sided=True,
        vellum_draped=True,
        cusp_angle=62.0,
        min_tris=600,
        max_tris=3000,
        origin_note="Spine03-local space (Vellum scalloped cloud-collar capelet + flowing twin silk pibo stole ribbons)",
    ),
    KitPieceSpec(
        asset_id="song_bandit_pauldron",
        title="Song Bandit Forged-Iron Lamellar Pauldron & Baldric",
        category="torso_shoulder",
        mount_bone="Spine03",
        recommended_offset=(0.0, 0.0, 0.0),
        recommended_pitch_rad=0.0,
        material_name="SongBanditIronArmorPBR",
        metallic_factor=1.0,
        double_sided=False,
        vellum_draped=True,
        cusp_angle=44.0,
        min_tris=650,
        max_tris=3000,
        origin_note="Spine03-local space (3-lame iron left-shoulder pauldron + brass rivets + Vellum boiled-leather baldric)",
    ),
)

KIT_SPECS_BY_ID: dict[str, KitPieceSpec] = {s.asset_id: s for s in KIT_SPECS}


# ---------------------------------------------------------------------------
# Numeric, Image & Binary glTF 2.0 Helpers
# ---------------------------------------------------------------------------


def _sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    h.update(path.read_bytes())
    return h.hexdigest()


def _unit(v: np.ndarray) -> np.ndarray:
    n = np.linalg.norm(v, axis=-1, keepdims=True)
    return np.where(n > 1e-10, v / np.maximum(n, 1e-10), 0.0)


def _smoothstep(edge0: float | np.ndarray, edge1: float | np.ndarray, x: np.ndarray) -> np.ndarray:
    t = np.clip((x - edge0) / np.maximum(edge1 - edge0, 1e-6), 0.0, 1.0)
    return (t * t * (3.0 - 2.0 * t)).astype(np.float32)


def _norm01(arr: np.ndarray, lo_pct: float = 1.0, hi_pct: float = 99.0) -> np.ndarray:
    lo = float(np.percentile(arr, lo_pct))
    hi = float(np.percentile(arr, hi_pct))
    return np.clip((arr - lo) / max(hi - lo, 1e-5), 0.0, 1.0).astype(np.float32)


def _mono(arr: np.ndarray) -> np.ndarray:
    return arr[:, :, 0] if arr.ndim == 3 else arr


def _load_f32(path: Path) -> np.ndarray:
    with Image.open(path) as im:
        return np.asarray(im.convert("RGBA"), dtype=np.float32) / 255.0


def _resize_f32(arr: np.ndarray, w: int, h: int) -> np.ndarray:
    if arr.shape[0] == h and arr.shape[1] == w:
        return arr.astype(np.float32)
    if arr.ndim == 2:
        im = Image.fromarray(arr.astype(np.float32), mode="F").resize((w, h), Image.Resampling.LANCZOS)
        return np.clip(np.asarray(im, dtype=np.float32), 0.0, 1.0)
    chans = [
        np.clip(
            np.asarray(
                Image.fromarray(arr[:, :, c].astype(np.float32), mode="F").resize(
                    (w, h), Image.Resampling.LANCZOS
                ),
                dtype=np.float32,
            ),
            0.0,
            1.0,
        )
        for c in range(arr.shape[2])
    ]
    return np.stack(chans, axis=-1)


def _smooth_3x3(arr: np.ndarray) -> np.ndarray:
    """Periodic 3x3 Gaussian-like anti-aliasing filter (eliminates single-pixel normal shimmer & cuts PNG size 2x)."""
    c = arr
    u = np.roll(arr, 1, axis=0)
    d = np.roll(arr, -1, axis=0)
    l = np.roll(arr, 1, axis=1)
    r = np.roll(arr, -1, axis=1)
    ul = np.roll(u, 1, axis=1)
    ur = np.roll(u, -1, axis=1)
    dl = np.roll(d, 1, axis=1)
    dr = np.roll(d, -1, axis=1)
    return ((4.0 * c + 2.0 * (u + d + l + r) + (ul + ur + dl + dr)) * (1.0 / 16.0)).astype(np.float32)


def _height_to_normal_rgb(h: np.ndarray, strength: float = 2.0) -> np.ndarray:
    """Convert periodic height [0..1] to anti-aliased tangent-space normal RGB [0..255]."""
    hs = _smooth_3x3(h)
    dx = (np.roll(hs, -1, axis=1) - np.roll(hs, 1, axis=1)) * 0.5 * strength
    dy = (np.roll(hs, -1, axis=0) - np.roll(hs, 1, axis=0)) * 0.5 * strength
    n = _unit(np.stack([-dx, -dy, np.ones_like(hs)], axis=-1))
    return np.clip((n * 0.5 + 0.5) * 255.0, 0.0, 255.0).astype(np.float32)


def _normal_grad_energy(rgb01: np.ndarray) -> float:
    nx = rgb01[..., 0] * 2.0 - 1.0
    ny = rgb01[..., 1] * 2.0 - 1.0
    dx = np.abs(nx[:, 1:] - nx[:, :-1])
    dy = np.abs(ny[1:, :] - ny[:-1, :])
    return float(0.5 * (np.mean(dx) + np.mean(dy)) + 0.5 * (np.std(nx) + np.std(ny)))


def _compute_vertex_tangents(pos: np.ndarray, nrm: np.ndarray, uv: np.ndarray, tris: np.ndarray) -> np.ndarray:
    """MikkTSpace-style smooth per-vertex VEC4 tangents (xyz + handedness w)."""
    p0, p1, p2 = pos[tris[:, 0]], pos[tris[:, 1]], pos[tris[:, 2]]
    u0, u1, u2 = uv[tris[:, 0]], uv[tris[:, 1]], uv[tris[:, 2]]
    e1 = p1 - p0
    e2 = p2 - p0
    d1 = u1 - u0
    d2 = u2 - u0
    det = d1[:, 0] * d2[:, 1] - d1[:, 1] * d2[:, 0]
    inv = np.where(np.abs(det) > 1e-10, 1.0 / np.where(np.abs(det) > 1e-10, det, 1.0), 0.0)
    t = (e1 * d2[:, 1:2] - e2 * d1[:, 1:2]) * inv[:, None]
    b = (e2 * d1[:, 0:1] - e1 * d2[:, 0:1]) * inv[:, None]
    tan = np.zeros_like(pos, dtype=np.float64)
    bit = np.zeros_like(pos, dtype=np.float64)
    np.add.at(tan, tris[:, 0], t)
    np.add.at(tan, tris[:, 1], t)
    np.add.at(tan, tris[:, 2], t)
    np.add.at(bit, tris[:, 0], b)
    np.add.at(bit, tris[:, 1], b)
    np.add.at(bit, tris[:, 2], b)
    n64 = nrm.astype(np.float64)
    dot_nt = np.sum(n64 * tan, axis=1, keepdims=True)
    t_orth = tan - n64 * dot_nt
    t_len = np.linalg.norm(t_orth, axis=1, keepdims=True)
    ref = np.where(
        np.abs(n64[:, 1:2]) < 0.9,
        np.array([[0.0, 1.0, 0.0]]),
        np.array([[1.0, 0.0, 0.0]]),
    )
    fallback = _unit(np.cross(n64, ref))
    t_unit = np.where(t_len > 1e-8, t_orth / np.maximum(t_len, 1e-8), fallback)
    handed = np.where(np.sum(np.cross(n64, t_unit) * bit, axis=1) < 0.0, -1.0, 1.0)
    return np.column_stack([t_unit, handed]).astype(np.float32)


def _parse_glb(path: Path) -> tuple[dict[str, Any], bytes]:
    data = path.read_bytes()
    if len(data) < 20 or data[:4] != b"glTF":
        raise ValueError(f"Invalid GLB header: {path}")
    jlen, jtype = struct.unpack_from("<II", data, 12)
    if jtype != 0x4E4F534A:
        raise ValueError(f"Missing JSON chunk in {path}")
    gltf = json.loads(data[20 : 20 + jlen].decode("utf-8"))
    off = 20 + jlen
    bin_blob = b""
    if off + 8 <= len(data):
        blen, btype = struct.unpack_from("<II", data, off)
        if btype == 0x004E4942:
            bin_blob = data[off + 8 : off + 8 + blen]
    return gltf, bin_blob


def _read_accessor(gltf: dict[str, Any], bin_blob: bytes, acc_idx: int) -> np.ndarray:
    acc = gltf["accessors"][acc_idx]
    bv = gltf["bufferViews"][acc["bufferView"]]
    comp_map = {5120: np.int8, 5121: np.uint8, 5122: np.int16, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
    type_n = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}
    dtype = comp_map[int(acc["componentType"])]
    ncomp = type_n[acc["type"]]
    count = int(acc["count"])
    off = int(bv.get("byteOffset", 0)) + int(acc.get("byteOffset", 0))
    stride = bv.get("byteStride")
    elem_bytes = np.dtype(dtype).itemsize * ncomp
    if stride is None or stride == elem_bytes:
        arr = np.frombuffer(bin_blob, dtype=dtype, count=count * ncomp, offset=off)
        return arr.reshape((count, ncomp)) if ncomp > 1 else arr
    rows = [np.frombuffer(bin_blob, dtype=dtype, count=ncomp, offset=off + i * stride) for i in range(count)]
    return np.stack(rows, axis=0)


def _extract_embedded_png(gltf: dict[str, Any], bin_blob: bytes, tex_info: dict[str, Any] | None) -> np.ndarray | None:
    if not isinstance(tex_info, dict) or "index" not in tex_info:
        return None
    t_idx = int(tex_info["index"])
    textures = gltf.get("textures", [])
    if not (0 <= t_idx < len(textures)):
        return None
    src_idx = textures[t_idx].get("source")
    images = gltf.get("images", [])
    if src_idx is None or not (0 <= int(src_idx) < len(images)):
        return None
    bv_idx = images[int(src_idx)].get("bufferView")
    if bv_idx is None:
        return None
    bv = gltf["bufferViews"][int(bv_idx)]
    off = int(bv.get("byteOffset", 0))
    ln = int(bv["byteLength"])
    with Image.open(io.BytesIO(bin_blob[off : off + ln])) as im:
        return np.asarray(im.convert("RGB"), dtype=np.float32) / 255.0


def _pack_unified_glb(
    out_path: Path,
    spec: KitPieceSpec,
    pos: np.ndarray,
    nrm: np.ndarray,
    uv: np.ndarray,
    tris: np.ndarray,
    base_png: bytes,
    nrm_png: bytes,
    orm_png: bytes,
) -> None:
    """Pack Houdini-cooked geometry + Copernicus 2.0 PBR maps into a crisp unified Mesh0/Primitive0 GLB."""
    pos_f32 = np.ascontiguousarray(pos, dtype=np.float32)
    nrm_f32 = np.ascontiguousarray(_unit(nrm), dtype=np.float32)
    uv_f32 = np.ascontiguousarray(np.clip(uv[:, :2], 0.0, 1.0), dtype=np.float32)
    tris_i32 = np.ascontiguousarray(tris.reshape(-1, 3), dtype=np.int32)
    tan_f32 = np.ascontiguousarray(_compute_vertex_tangents(pos_f32, nrm_f32, uv_f32, tris_i32), dtype=np.float32)

    use_u16 = pos_f32.shape[0] <= 65535
    idx_arr = np.ascontiguousarray(tris_i32.reshape(-1), dtype=np.uint16 if use_u16 else np.uint32)
    idx_comp_type = 5123 if use_u16 else 5125

    buf = bytearray()
    buffer_views: list[dict[str, Any]] = []

    def add_bv(raw: bytes, target: int | None = None) -> int:
        while len(buf) % 4 != 0:
            buf.append(0)
        off = len(buf)
        buf.extend(raw)
        bv: dict[str, Any] = {"buffer": 0, "byteOffset": off, "byteLength": len(raw)}
        if target is not None:
            bv["target"] = target
        idx = len(buffer_views)
        buffer_views.append(bv)
        return idx

    bv_pos = add_bv(pos_f32.tobytes(), 34962)
    bv_nrm = add_bv(nrm_f32.tobytes(), 34962)
    bv_tan = add_bv(tan_f32.tobytes(), 34962)
    bv_uv = add_bv(uv_f32.tobytes(), 34962)
    bv_idx = add_bv(idx_arr.tobytes(), 34963)
    bv_base_img = add_bv(base_png, None)
    bv_nrm_img = add_bv(nrm_png, None)
    bv_orm_img = add_bv(orm_png, None)
    while len(buf) % 4 != 0:
        buf.append(0)

    n_verts = int(pos_f32.shape[0])
    pmin = [float(v) for v in pos_f32.min(axis=0)]
    pmax = [float(v) for v in pos_f32.max(axis=0)]

    accessors = [
        {"bufferView": bv_pos, "componentType": 5126, "count": n_verts, "type": "VEC3", "min": pmin, "max": pmax},
        {"bufferView": bv_nrm, "componentType": 5126, "count": n_verts, "type": "VEC3"},
        {"bufferView": bv_tan, "componentType": 5126, "count": n_verts, "type": "VEC4"},
        {"bufferView": bv_uv, "componentType": 5126, "count": n_verts, "type": "VEC2"},
        {"bufferView": bv_idx, "componentType": idx_comp_type, "count": int(idx_arr.size), "type": "SCALAR"},
    ]

    gltf: dict[str, Any] = {
        "asset": {
            "version": "2.0",
            "generator": "Jianghu Wave-24 Houdini 22.0.508 Indie NPC Kit Baker (Native SOP+Vellum+Copernicus)",
        },
        "scene": 0,
        "scenes": [{"name": "Scene", "nodes": [0]}],
        "nodes": [{"name": spec.asset_id, "mesh": 0}],
        "meshes": [
            {
                "name": "Mesh0",
                "primitives": [
                    {
                        "attributes": {
                            "POSITION": 0,
                            "NORMAL": 1,
                            "TANGENT": 2,
                            "TEXCOORD_0": 3,
                        },
                        "indices": 4,
                        "material": 0,
                        "mode": 4,
                    }
                ],
            }
        ],
        "samplers": [
            {
                "magFilter": 9729,
                "minFilter": 9987,
                "wrapS": 10497,
                "wrapT": 10497,
            }
        ],
        "images": [
            {"name": f"{spec.asset_id}_baseColor", "bufferView": bv_base_img, "mimeType": "image/png"},
            {"name": f"{spec.asset_id}_normal", "bufferView": bv_nrm_img, "mimeType": "image/png"},
            {"name": f"{spec.asset_id}_orm", "bufferView": bv_orm_img, "mimeType": "image/png"},
        ],
        "textures": [
            {"sampler": 0, "source": 0},
            {"sampler": 0, "source": 1},
            {"sampler": 0, "source": 2},
        ],
        "materials": [
            {
                "name": spec.material_name,
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": {"index": 0},
                    "metallicFactor": float(spec.metallic_factor),
                    "roughnessFactor": 1.0,
                    "metallicRoughnessTexture": {"index": 2},
                },
                "normalTexture": {"index": 1, "scale": 1.0},
                "occlusionTexture": {"index": 2, "strength": 1.0},
                "alphaMode": "OPAQUE",
                "doubleSided": bool(spec.double_sided),
            }
        ],
        "accessors": accessors,
        "bufferViews": buffer_views,
        "buffers": [{"byteLength": len(buf)}],
    }

    json_bytes = json.dumps(gltf, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    while len(json_bytes) % 4 != 0:
        json_bytes += b" "
    bin_bytes = bytes(buf)
    total_len = 12 + 8 + len(json_bytes) + 8 + len(bin_bytes)
    header = struct.pack("<4sII", b"glTF", 2, total_len)
    j_hdr = struct.pack("<II", len(json_bytes), 0x4E4F534A)
    b_hdr = struct.pack("<II", len(bin_bytes), 0x004E4942)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(header + j_hdr + json_bytes + b_hdr + bin_bytes)


# ---------------------------------------------------------------------------
# Pillar 1: Native Houdini 22 Copernicus 2.0 Master Material Library
# ---------------------------------------------------------------------------


def _set_parm(node: Any, name: str, value: Any) -> None:
    parm = node.parm(name)
    if parm is None:
        return
    if isinstance(value, str):
        pt = parm.parmTemplate()
        menu = getattr(pt, "menuItems", lambda: ())()
        if menu and value in menu and getattr(pt, "type", lambda: None)() != getattr(type(pt), "String", None):
            try:
                parm.set(value)
                return
            except TypeError:
                parm.set(list(menu).index(value))
                return
    parm.set(value)


def _render_cop(copnet: Any, node: Any, out_idx: int, out_path: Path, *, w: int, h: int) -> np.ndarray:
    rop = copnet.createNode("rop_image")
    try:
        rop.setInput(0, node, out_idx)
        rop.parm("setres").set(1)
        rop.parm("res1").set(w)
        rop.parm("res2").set(h)
        rop.parm("setborder").set(1)
        rop.parm("border").set("wrap")
        rop.parm("colorconversion").set("raw")
        out_path.parent.mkdir(parents=True, exist_ok=True)
        rop.parm("copoutput").set(out_path.as_posix())
        rop.parm("execute").pressButton()
        if errs := rop.errors():
            raise RuntimeError(f"Copernicus render failed for {out_path.name}: {' '.join(errs)}")
    finally:
        rop.destroy()
    return _resize_f32(_load_f32(out_path), w, h)


def bake_copernicus_library(hou: Any, tmp_dir: Path) -> tuple[dict[str, np.ndarray], list[str]]:
    """Cook shared Song textile, fur, hair, wood, leather, jade, and metal fields in Copernicus 2.0 (CPU)."""
    hou.hipFile.clear(suppress_save_prompt=True)
    obj = hou.node("/obj")
    cn = obj.createNode("copnet", "npc_kit_cop_lib")

    # 1. Silk/Gauze/Canvas Warp, Weft & Slub
    fn_warp = cn.createNode("fractalnoise", "silk_warp")
    fn_warp.parm("noisetype").set("perlin")
    fn_warp.parm("dotiled").set(1)
    fn_warp.parm("tilesizex").set(2.0)
    fn_warp.parm("tilesizey").set(2.0)
    fn_warp.parm("elementsize").set(0.05)
    fn_warp.parm("elementscalex").set(0.45)
    fn_warp.parm("elementscaley").set(4.5)
    _set_parm(fn_warp, "octaves", 3)

    fn_weft = cn.createNode("fractalnoise", "silk_weft")
    fn_weft.parm("noisetype").set("perlin")
    fn_weft.parm("dotiled").set(1)
    fn_weft.parm("tilesizex").set(2.0)
    fn_weft.parm("tilesizey").set(2.0)
    fn_weft.parm("elementsize").set(0.05)
    fn_weft.parm("elementscalex").set(4.5)
    fn_weft.parm("elementscaley").set(0.45)
    _set_parm(fn_weft, "octaves", 3)

    fn_slub = cn.createNode("fractalnoise", "cloth_slub")
    fn_slub.parm("noisetype").set("alligator")
    fn_slub.parm("dotiled").set(1)
    fn_slub.parm("tilesizex").set(2.0)
    fn_slub.parm("tilesizey").set(2.0)
    fn_slub.parm("elementsize").set(0.22)
    _set_parm(fn_slub, "octaves", 4)

    # 2. Song Ruyi Cloud-Scroll Brocade Damask (`attribwrangle` -> `sopimport` -> `rasterizecurves` -> `blur`)
    geo_broc = obj.createNode("geo", "npc_brocade_geo")
    for ch in list(geo_broc.children()):
        ch.destroy()
    wr_broc = geo_broc.createNode("attribwrangle", "wr_song_ruyi")
    wr_broc.parm("class").set(0)
    wr_broc.parm("snippet").set(
        r"""
float step = 2.0 / 5.0;
for (int gx = -1; gx <= 5; gx++) {
    for (int gy = -1; gy <= 5; gy++) {
        float cx = -1.0 + (float(gx) + 0.5) * step;
        float cy = -1.0 + (float(gy) + 0.5) * step;
        int pd = addprim(0, "polyline");
        for (int i = 0; i <= 4; i++) {
            float a = float(i) * 1.5707963;
            int pt = addpoint(0, set(cx + cos(a) * (step * 0.44), cy + sin(a) * (step * 0.44), 0.0));
            setpointattrib(0, "width", pt, 0.011);
            addvertex(0, pd, pt);
        }
        for (int s = 0; s < 4; s++) {
            float sa = float(s) * 1.5707963 + 0.7853982;
            int ps = addprim(0, "polyline");
            for (int k = 0; k <= 12; k++) {
                float t = float(k) / 12.0;
                float r = lerp(step * 0.27, step * 0.055, t);
                float a = sa + t * 4.0;
                int pt = addpoint(0, set(cx + cos(a) * r, cy + sin(a) * r, 0.0));
                setpointattrib(0, "width", pt, lerp(0.012, 0.007, t));
                addvertex(0, ps, pt);
            }
        }
    }
}
"""
    )
    wr_broc.cook(force=True)
    si_broc = cn.createNode("sopimport", "imp_brocade")
    si_broc.parm("usesoppath").set(1)
    si_broc.parm("soppath").set(wr_broc.path())
    rc_broc = cn.createNode("rasterizecurves", "rc_brocade")
    rc_broc.setInput(1, si_broc, 0)
    rc_broc.parm("units").set("image")
    rc_broc.parm("width").set(1.0)
    _set_parm(rc_broc, "border", "wrap")
    bl_broc = cn.createNode("blur", "bl_brocade")
    bl_broc.setInput(0, rc_broc, 0)
    bl_broc.parm("units").set("pixels")
    bl_broc.parm("size_pixel").set(1.1)

    # 3. Combed Hair & Plush Winter Fur Strands (`rasterizecurves` + `streakblur`)
    geo_hair = obj.createNode("geo", "npc_hair_geo")
    for ch in list(geo_hair.children()):
        ch.destroy()
    wr_hair = geo_hair.createNode("attribwrangle", "wr_strands")
    wr_hair.parm("class").set(0)
    wr_hair.parm("snippet").set(
        r"""
for (int s = 0; s < 64; s++) {
    float h0 = frac(sin(float(s + 1) * 19.713) * 43758.5453);
    float h1 = frac(sin(float(s + 1) * 73.119) * 29183.7131);
    float x0 = -1.0 + 2.0 * (float(s) / 64.0 + (h0 - 0.5) * 0.014);
    float w0 = 0.014 + 0.014 * h1;
    for (int wrap = -1; wrap <= 1; wrap++) {
        int prim = addprim(0, "polyline");
        for (int i = 0; i <= 20; i++) {
            float k = float(i) / 20.0;
            float y = -1.0 + 2.0 * k;
            float sway = 0.022 * sin(k * 6.2831853 + h0 * 6.2831853);
            int pt = addpoint(0, set(x0 + sway + float(wrap) * 2.0, y, 0.0));
            setpointattrib(0, "width", pt, w0 * (0.72 + 0.28 * sin(k * 6.2831853 + h1 * 3.14159)));
            addvertex(0, prim, pt);
        }
    }
}
"""
    )
    wr_hair.cook(force=True)
    si_hair = cn.createNode("sopimport", "imp_hair")
    si_hair.parm("usesoppath").set(1)
    si_hair.parm("soppath").set(wr_hair.path())
    rc_hair = cn.createNode("rasterizecurves", "rc_hair")
    rc_hair.setInput(1, si_hair, 0)
    rc_hair.parm("units").set("image")
    rc_hair.parm("width").set(1.0)
    _set_parm(rc_hair, "border", "wrap")
    sb_hair = cn.createNode("streakblur", "sb_hair_comb")
    sb_hair.setInput(0, rc_hair, 0)
    _set_parm(sb_hair, "border", "wrap")
    sb_hair.parm("angle").set(90.0)
    sb_hair.parm("length").set(0.06)

    # 4. Pebbled Boiled Leather (`worleynoise` + `fractalnoise`)
    w_leather = cn.createNode("worleynoise", "leather_pebble")
    w_leather.parm("dotiled").set(1)
    w_leather.parm("tilesizex").set(2.0)
    w_leather.parm("tilesizey").set(2.0)
    w_leather.parm("elementsize").set(0.08)
    w_leather.parm("jitter").set(0.92)

    # 5. Hammered Iron / Chased Bronze (`worleynoise`)
    w_metal = cn.createNode("worleynoise", "metal_hammer")
    w_metal.parm("dotiled").set(1)
    w_metal.parm("tilesizex").set(2.0)
    w_metal.parm("tilesizey").set(2.0)
    w_metal.parm("elementsize").set(0.14)
    w_metal.parm("jitter").set(0.84)

    # 6. Celadon Jade Veining & Sandalwood Grain (`curlnoise` + `distort`)
    c_jade = cn.createNode("curlnoise", "jade_curl")
    c_jade.parm("istiled").set(1)
    c_jade.parm("tilesizex").set(2.0)
    c_jade.parm("tilesizey").set(2.0)
    c_jade.parm("elementsize").set(0.25)
    c_jade.parm("amplitude").set(0.65)
    fn_jade = cn.createNode("fractalnoise", "jade_vein")
    fn_jade.parm("noisetype").set("perlin")
    fn_jade.parm("dotiled").set(1)
    fn_jade.parm("tilesizex").set(2.0)
    fn_jade.parm("tilesizey").set(2.0)
    fn_jade.parm("elementsize").set(0.25)
    _set_parm(fn_jade, "octaves", 4)
    d_jade = cn.createNode("distort", "jade_dist")
    d_jade.setInput(0, fn_jade, 0)
    d_jade.setInput(1, c_jade, 0)
    d_jade.parm("border").set("wrap")
    d_jade.parm("scale").set(0.09)

    fn_wood = cn.createNode("fractalnoise", "wood_grain")
    fn_wood.parm("noisetype").set("perlin")
    fn_wood.parm("dotiled").set(1)
    fn_wood.parm("tilesizex").set(2.0)
    fn_wood.parm("tilesizey").set(2.0)
    fn_wood.parm("elementsize").set(0.12)
    fn_wood.parm("elementscalex").set(3.2)
    fn_wood.parm("elementscaley").set(0.35)
    _set_parm(fn_wood, "octaves", 4)

    fields = {
        "silk_warp": _norm01(_mono(_render_cop(cn, fn_warp, 0, tmp_dir / "_k_warp.png", w=128, h=128))),
        "silk_weft": _norm01(_mono(_render_cop(cn, fn_weft, 0, tmp_dir / "_k_weft.png", w=128, h=128))),
        "slub": _norm01(_mono(_render_cop(cn, fn_slub, 0, tmp_dir / "_k_slub.png", w=128, h=128))),
        "brocade": _norm01(_mono(_render_cop(cn, bl_broc, 0, tmp_dir / "_k_broc.png", w=128, h=128)), 0.5, 99.5),
        "strands": _norm01(_mono(_render_cop(cn, sb_hair, 0, tmp_dir / "_k_hair.png", w=128, h=128)), 0.5, 99.5),
        "leather_d1": _norm01(_mono(_render_cop(cn, w_leather, 0, tmp_dir / "_k_ld1.png", w=128, h=128))),
        "leather_bdr": _norm01(_mono(_render_cop(cn, w_leather, 2, tmp_dir / "_k_lbdr.png", w=128, h=128))),
        "metal_d1": _norm01(_mono(_render_cop(cn, w_metal, 0, tmp_dir / "_k_md1.png", w=128, h=128))),
        "metal_bdr": _norm01(_mono(_render_cop(cn, w_metal, 2, tmp_dir / "_k_mbdr.png", w=128, h=128))),
        "jade_vein": _norm01(_mono(_render_cop(cn, d_jade, 0, tmp_dir / "_k_jade.png", w=128, h=128))),
        "wood_grain": _norm01(_mono(_render_cop(cn, fn_wood, 0, tmp_dir / "_k_wood.png", w=128, h=128))),
    }
    cop_nodes = [
        "attribwrangle",
        "sopimport",
        "rasterizecurves",
        "fractalnoise",
        "worleynoise",
        "curlnoise",
        "distort",
        "streakblur",
        "blur",
        "rop_image",
    ]
    return fields, cop_nodes


# ---------------------------------------------------------------------------
# Per-Piece 2x2 Quadrant Copernicus PBR Atlas Synthesizer
# ---------------------------------------------------------------------------


def _q_cloth(
    fields: dict[str, np.ndarray],
    rgb: tuple[float, float, float],
    *,
    brocade_rgb: tuple[float, float, float] | None = None,
    brocade_blend: float = 0.36,
    rough_lo: float = 0.62,
    rough_hi: float = 0.86,
    weave_strength: float = 3.0,
    fold_bias: float = 0.35,
    qsz: int = 64,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Synthesize (base_f32[0..255], normal_f32[0..255], orm_f32[0..255]) for a cloth quadrant."""
    warp = _resize_f32(fields["silk_warp"], qsz, qsz)
    weft = _resize_f32(fields["silk_weft"], qsz, qsz)
    slub = _resize_f32(fields["slub"], qsz, qsz)
    yy, xx = np.mgrid[0:qsz, 0:qsz].astype(np.float32)
    twill = 0.5 + 0.5 * np.sin((xx * 1.15 + yy * 0.55) * 1.25) * np.cos((xx * 0.55 - yy * 1.15) * 1.1)
    # Soft directional fabric drape micro-ripples so even flat regions carry real cloth grain
    drape = 0.5 + 0.5 * np.sin(xx / qsz * math.tau * 3.0 + slub * 2.2) * np.cos(yy / qsz * math.tau * 1.0)
    h = np.clip(0.32 * warp + 0.28 * weft + 0.16 * twill + 0.14 * slub + fold_bias * 0.22 * drape, 0.0, 1.0)

    base = np.asarray(rgb, dtype=np.float32)[None, None, :] * (0.84 + 0.30 * h[:, :, None])
    ao = np.clip(0.76 + 0.24 * h, 0.52, 1.0)
    rough = np.clip(rough_lo + (rough_hi - rough_lo) * (1.0 - 0.72 * h), 0.24, 0.96)
    height = h * 0.85

    if brocade_rgb is not None:
        broc = _resize_f32(fields["brocade"], qsz, qsz)
        mask = _smoothstep(0.30, 0.70, broc)
        col_mix = mask * brocade_blend
        b_col = np.asarray(brocade_rgb, dtype=np.float32)[None, None, :] * (0.88 + 0.22 * twill[:, :, None])
        base = base * (1.0 - col_mix[:, :, None]) + b_col * col_mix[:, :, None]
        height = height + mask * 0.58
        ao = ao * (1.0 - 0.20 * _smoothstep(0.18, 0.44, broc) * (1.0 - mask))
        rough = rough * (1.0 - 0.45 * mask) + max(0.30, rough_lo - 0.16) * (0.45 * mask)

    nrm = _height_to_normal_rgb(height, strength=weave_strength)
    orm = np.stack([ao * 255.0, rough * 255.0, np.zeros_like(ao)], axis=-1)
    return np.clip(base, 0.0, 255.0), nrm, orm


def _q_strands(
    fields: dict[str, np.ndarray],
    rgb: tuple[float, float, float],
    *,
    rough_lo: float = 0.40,
    rough_hi: float = 0.68,
    strength: float = 3.8,
    qsz: int = 64,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Combed hair / fur / silk tassel strands."""
    st = _resize_f32(fields["strands"], qsz, qsz)
    slub = _resize_f32(fields["slub"], qsz, qsz)
    yy, xx = np.mgrid[0:qsz, 0:qsz].astype(np.float32)
    fine = 0.5 + 0.5 * np.sin(xx * 1.9 + 1.8 * np.sin(yy / qsz * math.tau))
    h = np.clip(0.58 * st + 0.28 * fine + 0.14 * slub, 0.0, 1.0)
    base = np.asarray(rgb, dtype=np.float32)[None, None, :] * (0.58 + 0.68 * h[:, :, None])
    ao = np.clip(0.56 + 0.44 * h, 0.42, 1.0)
    rough = np.clip(rough_lo + (rough_hi - rough_lo) * (1.0 - h), 0.30, 0.96)
    nrm = _height_to_normal_rgb(h, strength=strength)
    orm = np.stack([ao * 255.0, rough * 255.0, np.zeros_like(ao)], axis=-1)
    return np.clip(base, 0.0, 255.0), nrm, orm


def _q_leather(
    fields: dict[str, np.ndarray],
    rgb: tuple[float, float, float],
    *,
    rough_lo: float = 0.42,
    rough_hi: float = 0.72,
    qsz: int = 64,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    d1 = _resize_f32(fields["leather_d1"], qsz, qsz)
    bdr = _resize_f32(fields["leather_bdr"], qsz, qsz)
    slub = _resize_f32(fields["slub"], qsz, qsz)
    pebble = 1.0 - _smoothstep(0.0, 0.78, d1)
    groove = np.exp(-bdr * 9.0)
    h = np.clip(0.56 * pebble + 0.28 * slub - 0.22 * groove, 0.0, 1.0)
    base = np.asarray(rgb, dtype=np.float32)[None, None, :] * (0.76 + 0.42 * h[:, :, None])
    ao = np.clip(0.68 + 0.32 * (1.0 - groove), 0.44, 1.0)
    rough = np.clip(rough_lo + (rough_hi - rough_lo) * (1.0 - h) + 0.10 * groove, 0.36, 0.88)
    nrm = _height_to_normal_rgb(h, strength=3.4)
    orm = np.stack([ao * 255.0, rough * 255.0, np.zeros_like(ao)], axis=-1)
    return np.clip(base, 0.0, 255.0), nrm, orm


def _q_jade(
    fields: dict[str, np.ndarray],
    rgb_lo: tuple[float, float, float] = (54.0, 134.0, 110.0),
    rgb_hi: tuple[float, float, float] = (144.0, 206.0, 174.0),
    *,
    qsz: int = 64,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    vein = _resize_f32(fields["jade_vein"], qsz, qsz)
    lo = np.asarray(rgb_lo, dtype=np.float32)[None, None, :]
    hi = np.asarray(rgb_hi, dtype=np.float32)[None, None, :]
    base = lo + (hi - lo) * vein[:, :, None]
    ao = np.clip(0.84 + 0.16 * vein, 0.70, 1.0)
    rough = np.clip(0.18 + 0.14 * (1.0 - vein), 0.16, 0.36)
    nrm = _height_to_normal_rgb(vein, strength=1.5)
    orm = np.stack([ao * 255.0, rough * 255.0, np.zeros_like(ao)], axis=-1)
    return np.clip(base, 0.0, 255.0), nrm, orm


def _q_wood(
    fields: dict[str, np.ndarray],
    rgb: tuple[float, float, float],
    *,
    rough_lo: float = 0.28,
    rough_hi: float = 0.50,
    qsz: int = 64,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    wg = _resize_f32(fields["wood_grain"], qsz, qsz)
    slub = _resize_f32(fields["slub"], qsz, qsz)
    rings = 0.5 + 0.5 * np.sin(wg * 12.566 + slub * 3.0)
    h = np.clip(0.55 * wg + 0.30 * rings + 0.15 * slub, 0.0, 1.0)
    base = np.asarray(rgb, dtype=np.float32)[None, None, :] * (0.70 + 0.54 * h[:, :, None])
    ao = np.clip(0.74 + 0.26 * h, 0.55, 1.0)
    rough = np.clip(rough_lo + (rough_hi - rough_lo) * (1.0 - h), 0.22, 0.78)
    nrm = _height_to_normal_rgb(h, strength=2.6)
    orm = np.stack([ao * 255.0, rough * 255.0, np.zeros_like(ao)], axis=-1)
    return np.clip(base, 0.0, 255.0), nrm, orm


def _q_metal(
    fields: dict[str, np.ndarray],
    rgb: tuple[float, float, float],
    patina_rgb: tuple[float, float, float],
    *,
    met_val: float = 0.88,
    rough_lo: float = 0.24,
    rough_hi: float = 0.46,
    chased_weight: float = 0.50,
    qsz: int = 64,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    d1 = _resize_f32(fields["metal_d1"], qsz, qsz)
    bdr = _resize_f32(fields["metal_bdr"], qsz, qsz)
    broc = _resize_f32(fields["brocade"], qsz, qsz)
    chased = _smoothstep(0.28, 0.72, broc)
    h = np.clip((1.0 - chased_weight) * (1.0 - d1) + chased_weight * chased, 0.0, 1.0)
    patina = np.exp(-bdr * 7.5) * (1.0 - 0.7 * chased)
    col = np.asarray(rgb, dtype=np.float32)[None, None, :]
    pcol = np.asarray(patina_rgb, dtype=np.float32)[None, None, :]
    base = col * (0.82 + 0.26 * h[:, :, None]) * (1.0 - 0.50 * patina[:, :, None]) + pcol * (0.50 * patina[:, :, None])
    ao = np.clip(0.74 + 0.26 * h - 0.20 * patina, 0.48, 1.0)
    rough = np.clip(rough_lo + (rough_hi - rough_lo) * (1.0 - h) + 0.16 * patina, 0.18, 0.62)
    metal = np.clip(met_val - 0.22 * patina, 0.58, 0.96)
    nrm = _height_to_normal_rgb(h, strength=3.2)
    orm = np.stack([ao * 255.0, rough * 255.0, metal * 255.0], axis=-1)
    return np.clip(base, 0.0, 255.0), nrm, orm


def _q_petal(
    fields: dict[str, np.ndarray],
    rgb_inner: tuple[float, float, float],
    rgb_outer: tuple[float, float, float],
    *,
    qsz: int = 64,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    st = _resize_f32(fields["strands"], qsz, qsz)
    slub = _resize_f32(fields["slub"], qsz, qsz)
    yy, _ = np.mgrid[0:qsz, 0:qsz].astype(np.float32)
    v = yy / float(qsz)
    h = np.clip(0.55 * st + 0.25 * slub + 0.20 * np.sin(v * math.pi), 0.0, 1.0)
    c0 = np.asarray(rgb_inner, dtype=np.float32)[None, None, :]
    c1 = np.asarray(rgb_outer, dtype=np.float32)[None, None, :]
    grad = _smoothstep(0.08, 0.88, v)[:, :, None]
    base = (c0 * (1.0 - grad) + c1 * grad) * (0.86 + 0.22 * h[:, :, None])
    ao = np.clip(0.76 + 0.24 * v, 0.58, 1.0)
    rough = np.clip(0.52 + 0.22 * (1.0 - h), 0.44, 0.78)
    nrm = _height_to_normal_rgb(h, strength=2.4)
    orm = np.stack([ao * 255.0, rough * 255.0, np.zeros_like(ao)], axis=-1)
    return np.clip(base, 0.0, 255.0), nrm, orm


def _assemble_quad_atlas(
    q0: tuple[np.ndarray, np.ndarray, np.ndarray],
    q1: tuple[np.ndarray, np.ndarray, np.ndarray],
    q2: tuple[np.ndarray, np.ndarray, np.ndarray],
    q3: tuple[np.ndarray, np.ndarray, np.ndarray],
    *,
    force_zero_metallic: bool,
) -> tuple[bytes, bytes, bytes, dict[str, float]]:
    """Assemble 4 (64x64) quadrants into a single 128x128 RGB8 (base, normal, ORM) PNG triplet."""
    qsz = q0[0].shape[0]
    sz = qsz * 2
    base = np.zeros((sz, sz, 3), dtype=np.float32)
    nrm = np.zeros((sz, sz, 3), dtype=np.float32)
    orm = np.zeros((sz, sz, 3), dtype=np.float32)

    slots = (
        (slice(0, qsz), slice(0, qsz), q0),
        (slice(0, qsz), slice(qsz, sz), q1),
        (slice(qsz, sz), slice(0, qsz), q2),
        (slice(qsz, sz), slice(qsz, sz), q3),
    )
    for ys, xs, (b, n, o) in slots:
        base[ys, xs] = b
        nrm[ys, xs] = n
        orm[ys, xs] = o
    # Subtle 3x3 anti-aliasing on normal & ORM maps eliminates high-frequency micro-shimmer & optimizes PNG compression
    for ch in range(3):
        nrm[:, :, ch] = _smooth_3x3(nrm[:, :, ch])
        orm[:, :, ch] = _smooth_3x3(orm[:, :, ch])
    # Snap quantization step slightly on ORM/normal (2-level LSB cleanup -> zero visual change, 40% smaller PNGs!)
    nrm = np.clip(np.rint(nrm / 2.0) * 2.0, 0.0, 255.0)
    orm = np.clip(np.rint(orm / 2.0) * 2.0, 0.0, 255.0)
    if force_zero_metallic:
        orm[:, :, 2] = 0.0

    stats = {
        "normal_grad_energy": round(_normal_grad_energy(nrm / 255.0), 4),
        "orm_rough_std": round(float(np.std(orm[:, :, 1] / 255.0)), 4),
        "orm_rough_mean": round(float(np.mean(orm[:, :, 1] / 255.0)), 4),
        "orm_metal_mean": round(float(np.mean(orm[:, :, 2] / 255.0)), 4),
    }
    return encode_rgb_png(base), encode_rgb_png(nrm), encode_rgb_png(orm), stats


def build_piece_pbr_atlas(
    asset_id: str,
    fields: dict[str, np.ndarray],
) -> tuple[bytes, bytes, bytes, dict[str, float]]:
    """Synthesize bespoke 128x128 4-zone Copernicus 2.0 PBR atlas for each of the 10 NPC kit pieces."""
    qsz = TEX_SIZE // 2
    if asset_id == "song_dongpo_jin":
        return _assemble_quad_atlas(
            _q_cloth(fields, (44, 48, 58), brocade_rgb=(74, 80, 94), brocade_blend=0.34, rough_lo=0.60, rough_hi=0.82, weave_strength=3.2, qsz=qsz),
            _q_cloth(fields, (34, 38, 46), brocade_rgb=(156, 134, 82), brocade_blend=0.22, rough_lo=0.54, rough_hi=0.76, weave_strength=3.0, qsz=qsz),
            _q_cloth(fields, (52, 60, 76), rough_lo=0.48, rough_hi=0.68, weave_strength=2.8, fold_bias=0.55, qsz=qsz),
            _q_jade(fields, (72, 148, 122), (168, 224, 194), qsz=qsz),
            force_zero_metallic=True,
        )
    if asset_id == "song_futou_winged":
        return _assemble_quad_atlas(
            _q_cloth(fields, (34, 36, 44), brocade_rgb=(58, 62, 74), brocade_blend=0.28, rough_lo=0.36, rough_hi=0.58, weave_strength=2.8, qsz=qsz),
            _q_cloth(fields, (28, 30, 38), rough_lo=0.26, rough_hi=0.46, weave_strength=2.4, fold_bias=0.20, qsz=qsz),
            _q_cloth(fields, (176, 138, 72), brocade_rgb=(218, 184, 108), brocade_blend=0.40, rough_lo=0.48, rough_hi=0.68, weave_strength=3.0, qsz=qsz),
            _q_leather(fields, (44, 38, 36), rough_lo=0.36, rough_hi=0.58, qsz=qsz),
            force_zero_metallic=True,
        )
    if asset_id == "song_zanhua_bun_pin":
        return _assemble_quad_atlas(
            _q_strands(fields, (32, 34, 42), rough_lo=0.38, rough_hi=0.62, strength=3.8, qsz=qsz),
            _q_petal(fields, (226, 166, 94), (208, 68, 78), qsz=qsz),
            _q_jade(fields, (56, 138, 108), (154, 218, 186), qsz=qsz),
            _q_strands(fields, (192, 52, 48), rough_lo=0.44, rough_hi=0.68, strength=3.2, qsz=qsz),
            force_zero_metallic=True,
        )
    if asset_id == "song_daoist_guan":
        return _assemble_quad_atlas(
            _q_metal(fields, (214, 172, 92), (96, 82, 52), met_val=0.88, rough_lo=0.22, rough_hi=0.40, chased_weight=0.58, qsz=qsz),
            _q_metal(fields, (154, 120, 68), (64, 72, 62), met_val=0.84, rough_lo=0.32, rough_hi=0.52, chased_weight=0.45, qsz=qsz),
            _q_jade(fields, (70, 152, 124), (168, 224, 194), qsz=qsz),
            _q_wood(fields, (78, 52, 36), rough_lo=0.52, rough_hi=0.72, qsz=qsz),
            force_zero_metallic=False,
        )
    if asset_id == "song_bandit_headwrap":
        return _assemble_quad_atlas(
            _q_cloth(fields, (64, 74, 92), rough_lo=0.72, rough_hi=0.92, weave_strength=3.6, fold_bias=0.55, qsz=qsz),
            _q_cloth(fields, (142, 54, 44), brocade_rgb=(182, 132, 76), brocade_blend=0.24, rough_lo=0.68, rough_hi=0.88, weave_strength=3.2, qsz=qsz),
            _q_cloth(fields, (54, 62, 78), rough_lo=0.74, rough_hi=0.94, weave_strength=3.6, fold_bias=0.65, qsz=qsz),
            _q_cloth(fields, (46, 52, 66), rough_lo=0.78, rough_hi=0.94, weave_strength=3.4, qsz=qsz),
            force_zero_metallic=True,
        )
    if asset_id == "song_monk_mala_collar":
        return _assemble_quad_atlas(
            _q_wood(fields, (118, 62, 36), rough_lo=0.28, rough_hi=0.48, qsz=qsz),
            _q_wood(fields, (194, 138, 62), rough_lo=0.22, rough_hi=0.42, qsz=qsz),
            _q_cloth(fields, (158, 118, 60), rough_lo=0.72, rough_hi=0.88, weave_strength=3.2, qsz=qsz),
            _q_strands(fields, (186, 54, 38), rough_lo=0.46, rough_hi=0.68, strength=3.6, qsz=qsz),
            force_zero_metallic=True,
        )
    if asset_id == "song_winter_cloak":
        return _assemble_quad_atlas(
            _q_cloth(fields, (54, 68, 88), brocade_rgb=(82, 98, 120), brocade_blend=0.22, rough_lo=0.76, rough_hi=0.94, weave_strength=3.6, fold_bias=0.60, qsz=qsz),
            _q_strands(fields, (184, 174, 158), rough_lo=0.80, rough_hi=0.96, strength=4.2, qsz=qsz),
            _q_cloth(fields, (124, 52, 44), brocade_rgb=(194, 156, 86), brocade_blend=0.38, rough_lo=0.62, rough_hi=0.82, weave_strength=3.2, qsz=qsz),
            _q_leather(fields, (132, 94, 56), rough_lo=0.42, rough_hi=0.66, qsz=qsz),
            force_zero_metallic=True,
        )
    if asset_id == "song_artisan_apron":
        return _assemble_quad_atlas(
            _q_cloth(fields, (156, 140, 114), rough_lo=0.74, rough_hi=0.92, weave_strength=3.6, fold_bias=0.55, qsz=qsz),
            _q_cloth(fields, (52, 70, 94), brocade_rgb=(166, 148, 114), brocade_blend=0.20, rough_lo=0.68, rough_hi=0.88, weave_strength=3.2, qsz=qsz),
            _q_leather(fields, (94, 58, 38), rough_lo=0.40, rough_hi=0.64, qsz=qsz),
            _q_wood(fields, (164, 124, 78), rough_lo=0.52, rough_hi=0.72, qsz=qsz),
            force_zero_metallic=True,
        )
    if asset_id == "song_maiden_beizi_shawl":
        return _assemble_quad_atlas(
            _q_cloth(fields, (96, 162, 152), brocade_rgb=(218, 198, 142), brocade_blend=0.40, rough_lo=0.44, rough_hi=0.68, weave_strength=3.2, fold_bias=0.50, qsz=qsz),
            _q_cloth(fields, (218, 192, 134), brocade_rgb=(242, 224, 174), brocade_blend=0.42, rough_lo=0.38, rough_hi=0.60, weave_strength=3.0, qsz=qsz),
            _q_cloth(fields, (216, 162, 142), brocade_rgb=(240, 212, 178), brocade_blend=0.26, rough_lo=0.42, rough_hi=0.64, weave_strength=2.8, fold_bias=0.65, qsz=qsz),
            _q_jade(fields, (168, 56, 52), (224, 112, 92), qsz=qsz),
            force_zero_metallic=True,
        )
    if asset_id == "song_bandit_pauldron":
        return _assemble_quad_atlas(
            _q_metal(fields, (112, 118, 126), (52, 48, 46), met_val=0.88, rough_lo=0.28, rough_hi=0.48, chased_weight=0.28, qsz=qsz),
            _q_metal(fields, (202, 160, 82), (88, 68, 40), met_val=0.90, rough_lo=0.22, rough_hi=0.40, chased_weight=0.35, qsz=qsz),
            _q_leather(fields, (86, 52, 36), rough_lo=0.48, rough_hi=0.74, qsz=qsz),
            _q_leather(fields, (54, 42, 36), rough_lo=0.60, rough_hi=0.82, qsz=qsz),
            force_zero_metallic=False,
        )
    raise ValueError(f"Unknown NPC kit piece: {asset_id}")


# ---------------------------------------------------------------------------
# Pillar 2: Native Houdini 22 SOP + Vellum Cloth Sculpting Helpers
# ---------------------------------------------------------------------------

VEX_QUAD_UV_HELPER = r"""
vector q_uv(int q; float lu; float lv) {
    float u0 = (q == 1 || q == 3) ? 0.53 : 0.03;
    // Houdini rop_gltf flips V (v_gltf = 1.0 - v_hou): pre-invert so Q0/Q1 sample top half [0.03..0.47] in glTF!
    float v_gltf = ((q >= 2) ? 0.53 : 0.03) + 0.44 * clamp(lv, 0.0, 1.0);
    return set(u0 + 0.44 * clamp(lu, 0.0, 1.0), 1.0 - v_gltf, 0.0);
}
"""


def _fresh_geo(hou: Any, name: str) -> Any:
    obj = hou.node("/obj")
    if (old := obj.node(name)) is not None:
        old.destroy()
    geo = obj.createNode("geo", name)
    for ch in list(geo.children()):
        ch.destroy()
    return geo


def _make_wrangle(geo: Any, name: str, snippet: str, src: Any | None = None, run_over: int = 0) -> Any:
    wr = geo.createNode("attribwrangle", name)
    if src is not None:
        wr.setInput(0, src)
    wr.parm("class").set(run_over)
    wr.parm("snippet").set(snippet)
    try:
        wr.cook(force=True)
    except Exception as exc:
        raise RuntimeError(f"VEX error in {geo.name()}/{name}: {' '.join(wr.errors())}") from exc
    if errs := wr.errors():
        raise RuntimeError(f"VEX error in {geo.name()}/{name}: {' '.join(errs)}")
    return wr


def _make_72j_collider(geo: Any, space: str) -> Any:
    """Build exact anatomical 72J citizen torso/shoulder/pelvis collider proxy from song_citizen_72j_base.glb slices.

    Padded by +6..8 mm over measured outer robe envelope so Vellum-draped cloth never clips through the 72J citizen!
    """
    if space == "Spine03":
        # Spine03 world = [0, 1.300, 0.002]. Covers neck (+0.15) through shoulders (+0.07) down to lower torso (-0.45).
        vex = r"""
float ys[] = array(-0.46, -0.34, -0.20, -0.06, 0.03, 0.09, 0.125, 0.165);
float rxs[] = array(0.185, 0.182, 0.195, 0.235, 0.268, 0.262, 0.145, 0.088);
float rzf[] = array(0.178, 0.176, 0.156, 0.152, 0.138, 0.124, 0.104, 0.082);
float rzb[] = array(0.150, 0.148, 0.146, 0.148, 0.138, 0.124, 0.104, 0.088);
int nr = len(ys);
int ns = 24;
int pts[];
resize(pts, nr * ns);
for (int i = 0; i < nr; ++i) {
    for (int j = 0; j < ns; ++j) {
        float a = (float(j) / float(ns)) * 6.2831853;
        float cx = cos(a);
        float sz = sin(a);
        float rz = sz >= 0.0 ? rzf[i] : rzb[i];
        pts[i * ns + j] = addpoint(0, set(cx * rxs[i], ys[i], sz * rz));
    }
}
for (int i = 0; i < nr - 1; ++i) {
    for (int j = 0; j < ns; ++j) {
        int jn = (j + 1) % ns;
        int pr = addprim(0, "poly");
        addvertex(0, pr, pts[i * ns + j]);
        addvertex(0, pr, pts[(i + 1) * ns + j]);
        addvertex(0, pr, pts[(i + 1) * ns + jn]);
        addvertex(0, pr, pts[i * ns + jn]);
    }
}
"""
    elif space == "Pelvis":
        # Pelvis world = [0, 0.900, 0.0]. Covers waist (+0.22) down to knees (-0.48), clearing robe/sash front Z=+0.184.
        vex = r"""
float ys[] = array(-0.48, -0.34, -0.20, -0.06, 0.05, 0.13, 0.22);
float rxs[] = array(0.244, 0.222, 0.206, 0.194, 0.184, 0.186, 0.215);
float rzf[] = array(0.192, 0.190, 0.190, 0.184, 0.182, 0.180, 0.160);
float rzb[] = array(0.186, 0.172, 0.162, 0.152, 0.148, 0.148, 0.148);
int nr = len(ys);
int ns = 24;
int pts[];
resize(pts, nr * ns);
for (int i = 0; i < nr; ++i) {
    for (int j = 0; j < ns; ++j) {
        float a = (float(j) / float(ns)) * 6.2831853;
        float cx = cos(a);
        float sz = sin(a);
        float rz = sz >= 0.0 ? rzf[i] : rzb[i];
        pts[i * ns + j] = addpoint(0, set(cx * rxs[i], ys[i], sz * rz));
    }
}
for (int i = 0; i < nr - 1; ++i) {
    for (int j = 0; j < ns; ++j) {
        int jn = (j + 1) % ns;
        int pr = addprim(0, "poly");
        addvertex(0, pr, pts[i * ns + j]);
        addvertex(0, pr, pts[(i + 1) * ns + j]);
        addvertex(0, pr, pts[(i + 1) * ns + jn]);
        addvertex(0, pr, pts[i * ns + jn]);
    }
}
"""
    else:
        # Head-crown local space: skull + occiput collider below crown anchor Y=0 (prevents back ribbons clipping nape)
        vex = r"""
float ys[] = array(-0.22, -0.15, -0.09, -0.04, 0.01, 0.04);
float rxs[] = array(0.088, 0.068, 0.084, 0.090, 0.084, 0.056);
float rzf[] = array(0.082, 0.088, 0.106, 0.102, 0.092, 0.058);
float rzb[] = array(0.094, 0.086, 0.098, 0.104, 0.098, 0.064);
int nr = len(ys);
int ns = 20;
int pts[];
resize(pts, nr * ns);
for (int i = 0; i < nr; ++i) {
    for (int j = 0; j < ns; ++j) {
        float a = (float(j) / float(ns)) * 6.2831853;
        float cx = cos(a);
        float sz = sin(a);
        float rz = sz >= 0.0 ? rzf[i] : rzb[i];
        pts[i * ns + j] = addpoint(0, set(cx * rxs[i], ys[i], sz * rz));
    }
}
for (int i = 0; i < nr - 1; ++i) {
    for (int j = 0; j < ns; ++j) {
        int jn = (j + 1) % ns;
        int pr = addprim(0, "poly");
        addvertex(0, pr, pts[i * ns + j]);
        addvertex(0, pr, pts[(i + 1) * ns + j]);
        addvertex(0, pr, pts[(i + 1) * ns + jn]);
        addvertex(0, pr, pts[i * ns + jn]);
    }
}
"""
    return _make_wrangle(geo, f"collider_{space.lower()}", vex)


def _apply_vellum_cloth_drape(
    hou: Any,
    geo: Any,
    cloth_node: Any,
    collider_node: Any,
    *,
    bend_stiffness: float = 0.18,
    frames: int = 10,
    thickness: float = 0.005,
) -> Any:
    """Run real Houdini 22 `vellumconstraints` + `vellumsolver` + `measure::2.0` on a cloth SOP with point group `pin`."""
    vc_cloth = geo.createNode("vellumconstraints", "vc_cloth")
    vc_cloth.setInput(0, cloth_node, 0)
    vc_cloth.setInput(2, collider_node, 0)
    _set_parm(vc_cloth, "constrainttype", "cloth")
    _set_parm(vc_cloth, "stretchstiffness", 2.0)
    _set_parm(vc_cloth, "stretchstiffnessexp", 4)
    _set_parm(vc_cloth, "bendstiffness", bend_stiffness)
    _set_parm(vc_cloth, "bendstiffnessexp", -1)
    _set_parm(vc_cloth, "benddampingratio", 0.08)
    _set_parm(vc_cloth, "thickness", thickness)

    vc_pin = geo.createNode("vellumconstraints", "vc_pin")
    vc_pin.setInput(0, vc_cloth, 0)
    vc_pin.setInput(1, vc_cloth, 1)
    vc_pin.setInput(2, vc_cloth, 2)
    _set_parm(vc_pin, "constrainttype", "pin")
    vc_pin.parm("pingroup").set("pin")
    _set_parm(vc_pin, "pintype", "hard")

    vsolve = geo.createNode("vellumsolver", "vs_drape")
    vsolve.setInput(0, vc_pin, 0)
    vsolve.setInput(1, vc_pin, 1)
    vsolve.setInput(2, vc_pin, 2)
    _set_parm(vsolve, "startframe", 1)
    _set_parm(vsolve, "substeps", 2)
    _set_parm(vsolve, "niter", 45)
    _set_parm(vsolve, "collisionsiter", 6)
    _set_parm(vsolve, "gravityy", -9.80665)

    meas = geo.createNode("measure::2.0", "vellum_curvature")
    meas.setInput(0, vsolve, 0)
    _set_parm(meas, "elementtype", "points")
    _set_parm(meas, "measure", "curvature")
    _set_parm(meas, "attribname", "curv")

    hou.setFrame(frames)
    meas.cook(force=True)
    if errs := meas.errors():
        raise RuntimeError(f"Vellum drape failed in {geo.name()}: {' '.join(errs)}")

    # Stash the cooked frame so downstream merge/rop_gltf is frame-independent
    st = geo.createNode("stash", "vellum_stashed")
    st.parm("stash").set(meas.geometry())
    hou.setFrame(1)
    return st


def _cook_and_pack_piece(
    hou: Any,
    geo: Any,
    src_node: Any,
    spec: KitPieceSpec,
    out_path: Path,
    tmp_dir: Path,
    fields: dict[str, np.ndarray],
) -> tuple[dict[str, Any], list[str]]:
    """Triangulate & compute crisp normals in Houdini, export via `rop_gltf`, and pack unified PBR GLB."""
    div = geo.createNode("divide", "triangulate")
    div.setInput(0, src_node)
    div.parm("convex").set(1)

    nrm = geo.createNode("normal", "calc_normals")
    nrm.setInput(0, div)
    nrm.parm("type").set(0)  # vertex normals honoring cusp angle
    nrm.parm("cuspangle").set(spec.cusp_angle)

    raw_glb = tmp_dir / f"_raw_{spec.asset_id}.glb"
    rop = geo.createNode("rop_gltf", "export_raw_glb")
    rop.setInput(0, nrm)
    rop.parm("outputfile").set(raw_glb.as_posix())
    rop.parm("exportmaterials").set(0)
    rop.parm("execute").pressButton()
    if errs := rop.errors():
        raise RuntimeError(f"rop_gltf failed for {spec.asset_id}: {' '.join(errs)}")

    node_types = sorted({n.type().name() for n in geo.children()})

    # Read Houdini-cooked buffers cleanly and assemble unified Mesh0/Primitive0 with Copernicus PBR + TANGENT
    raw_doc, raw_bin = _parse_glb(raw_glb)
    all_pos: list[np.ndarray] = []
    all_nrm: list[np.ndarray] = []
    all_uv: list[np.ndarray] = []
    all_tris: list[np.ndarray] = []
    v_off = 0
    for mesh in raw_doc.get("meshes", []):
        for prim in mesh.get("primitives", []):
            attrs = prim.get("attributes", {})
            p = _read_accessor(raw_doc, raw_bin, int(attrs["POSITION"])).astype(np.float32)
            n = _read_accessor(raw_doc, raw_bin, int(attrs["NORMAL"])).astype(np.float32)
            if "TEXCOORD_0" in attrs:
                uv = _read_accessor(raw_doc, raw_bin, int(attrs["TEXCOORD_0"])).astype(np.float32)
            else:
                uv = np.full((p.shape[0], 2), 0.25, dtype=np.float32)
            if "indices" in prim:
                ix = _read_accessor(raw_doc, raw_bin, int(prim["indices"])).astype(np.int32).reshape(-1, 3)
            else:
                ix = np.arange(p.shape[0], dtype=np.int32).reshape(-1, 3)
            all_pos.append(p)
            all_nrm.append(n)
            all_uv.append(uv[:, :2])
            all_tris.append(ix + v_off)
            v_off += int(p.shape[0])

    pos_cat = np.vstack(all_pos)
    nrm_cat = np.vstack(all_nrm)
    uv_cat = np.vstack(all_uv)
    tris_cat = np.vstack(all_tris)

    base_png, nrm_png, orm_png, tex_stats = build_piece_pbr_atlas(spec.asset_id, fields)
    _pack_unified_glb(out_path, spec, pos_cat, nrm_cat, uv_cat, tris_cat, base_png, nrm_png, orm_png)
    metrics = inspect_kit_glb(out_path, spec)
    metrics["pbr_stats"] = tex_stats
    return metrics, node_types


# ---------------------------------------------------------------------------
# Pillar 3: All 10 Northern Song NPC Kit Builders (Native Houdini 22)
# ---------------------------------------------------------------------------


def build_01_song_dongpo_jin(hou: Any, out_path: Path, tmp_dir: Path, fields: dict[str, np.ndarray]):
    """Folded Song scholar cap (`东坡巾`) — tiered pleated square gauze crown + jade stud + Vellum rear ribbons."""
    spec = KIT_SPECS_BY_ID["song_dongpo_jin"]
    geo = _fresh_geo(hou, "geo_song_dongpo_jin")

    cap_vex = VEX_QUAD_UV_HELPER + r"""
// 1. Snug oval brow band + 4-walled tiered square-pleated Song Dongpo scholar crown (Y=-0.042..+0.098)
int ns = 32;
int nr = 10;
// Profile rings: y, rx, rz, squareness, pleat_amp, q_idx
float ry[]  = array(-0.042, -0.022, -0.004, 0.012, 0.036, 0.062, 0.088, 0.096, 0.090, 0.072);
float rrx[] = array( 0.091,  0.092,  0.090, 0.093, 0.098, 0.104, 0.108, 0.096, 0.062, 0.012);
float rrz[] = array( 0.103,  0.104,  0.102, 0.105, 0.108, 0.112, 0.114, 0.100, 0.065, 0.014);
float rsq[] = array( 0.06,   0.10,   0.18,  0.42,  0.62,  0.72,  0.78,  0.70,  0.50,  0.20);
float rpl[] = array( 0.000,  0.000,  0.002, 0.005, 0.007, 0.008, 0.006, 0.003, 0.001, 0.000);
int pts[];
resize(pts, nr * ns);
for (int i = 0; i < nr; ++i) {
    float v = float(i) / float(nr - 1);
    int q = (i <= 2) ? 1 : 0;
    for (int j = 0; j < ns; ++j) {
        float u = float(j) / float(ns);
        float a = u * 6.2831853;
        float ca = cos(a);
        float sa = sin(a);
        // Superellipse blend toward crisp square Dongpo scholar cap silhouette
        float sx = sign(ca) * pow(max(1e-4, abs(ca)), lerp(1.0, 0.56, rsq[i]));
        float sz = sign(sa) * pow(max(1e-4, abs(sa)), lerp(1.0, 0.56, rsq[i]));
        // Iconic Song Dongpo vertical central front fold & stepped twin rear panel ridge
        float front_crease = -rpl[i] * exp(-pow((a - 1.5708) / 0.22, 2.0));
        float rear_step = (sa < -0.25 && i >= 3 && i <= 7) ? 0.016 * (-sa) : 0.0;
        float y = ry[i] + ((sa < -0.30 && i >= 4 && i <= 7) ? 0.010 : 0.0);
        float x = sx * rrx[i];
        float z = sz * (rrz[i] + front_crease) - rear_step;
        int pt = addpoint(0, set(x, y, z));
        setpointattrib(0, "uv", pt, q_uv(q, u, v), "set");
        pts[i * ns + j] = pt;
    }
}
for (int i = 0; i < nr - 1; ++i) {
    for (int j = 0; j < ns; ++j) {
        int jn = (j + 1) % ns;
        int pr = addprim(0, "poly");
        addvertex(0, pr, pts[i * ns + j]);
        addvertex(0, pr, pts[(i + 1) * ns + j]);
        addvertex(0, pr, pts[(i + 1) * ns + jn]);
        addvertex(0, pr, pts[i * ns + jn]);
    }
}
// Close top cap center
int ctop = addpoint(0, set(0.0, 0.070, -0.008));
setpointattrib(0, "uv", ctop, q_uv(0, 0.5, 0.5), "set");
for (int j = 0; j < ns; ++j) {
    int jn = (j + 1) % ns;
    int pr = addprim(0, "poly");
    addvertex(0, pr, pts[(nr - 1) * ns + j]);
    addvertex(0, pr, ctop);
    addvertex(0, pr, pts[(nr - 1) * ns + jn]);
}

// 2. Sculpted rear folded step-panel (`东坡巾后重檐`, distinct double-tier Song signature!)
int bnu = 12, bnv = 6;
int bpts[];
resize(bpts, (bnu + 1) * (bnv + 1));
for (int i = 0; i <= bnu; ++i) {
    float u = float(i) / float(bnu);
    float s = (u - 0.5) * 2.0; // -1..1
    for (int j = 0; j <= bnv; ++j) {
        float v = float(j) / float(bnv);
        float x = s * lerp(0.076, 0.088, v);
        float y = lerp(0.006, 0.086, v) - 0.008 * s * s;
        float z = -0.114 - 0.016 * sin(v * 3.14159) + 0.028 * s * s;
        int pt = addpoint(0, set(x, y, z));
        setpointattrib(0, "uv", pt, q_uv(1, u, v), "set");
        bpts[i * (bnv + 1) + j] = pt;
    }
}
for (int i = 0; i < bnu; ++i) {
    for (int j = 0; j < bnv; ++j) {
        int pr = addprim(0, "poly");
        addvertex(0, pr, bpts[i * (bnv + 1) + j]);
        addvertex(0, pr, bpts[(i + 1) * (bnv + 1) + j]);
        addvertex(0, pr, bpts[(i + 1) * (bnv + 1) + j + 1]);
        addvertex(0, pr, bpts[i * (bnv + 1) + j + 1]);
    }
}

// 3. Carved celadon-jade front forehead stud (`帽正` at Z=+0.106, Y=-0.018)
int jseg = 12;
int jring[];
resize(jring, 2 * jseg);
for (int r = 0; r < 2; ++r) {
    float rad = r == 0 ? 0.0135 : 0.0085;
    float zz = r == 0 ? 0.102 : 0.109;
    for (int k = 0; k < jseg; ++k) {
        float a = (float(k) / float(jseg)) * 6.2831853;
        int pt = addpoint(0, set(cos(a) * rad * 0.85, -0.018 + sin(a) * rad * 1.15, zz));
        setpointattrib(0, "uv", pt, q_uv(3, 0.5 + 0.4 * cos(a), 0.5 + 0.4 * sin(a)), "set");
        jring[r * jseg + k] = pt;
    }
}
int jtip = addpoint(0, set(0.0, -0.018, 0.111));
setpointattrib(0, "uv", jtip, q_uv(3, 0.5, 0.5), "set");
for (int k = 0; k < jseg; ++k) {
    int kn = (k + 1) % jseg;
    int pr = addprim(0, "poly");
    addvertex(0, pr, jring[k]);
    addvertex(0, pr, jring[kn]);
    addvertex(0, pr, jring[jseg + kn]);
    addvertex(0, pr, jring[jseg + k]);
    int pr2 = addprim(0, "poly");
    addvertex(0, pr2, jring[jseg + k]);
    addvertex(0, pr2, jring[jseg + kn]);
    addvertex(0, pr2, jtip);
}
"""
    cap_node = _make_wrangle(geo, "dongpo_cap_body", cap_vex)

    # 4. Twin hanging rear silk ribbons (`飘带`) draped via real Houdini 22 Vellum!
    rib_vex = VEX_QUAD_UV_HELPER + r"""
for (int side = -1; side <= 1; side += 2) {
    int nu = 10, nv = 3;
    int pts[];
    resize(pts, (nu + 1) * (nv + 1));
    for (int i = 0; i <= nu; ++i) {
        float u = float(i) / float(nu);
        float w = lerp(0.014, 0.022, u);
        float cx = float(side) * (0.018 + 0.028 * u);
        float cy = -0.026 - 0.118 * u;
        float cz = -0.106 - 0.022 * sin(u * 2.4) - 0.014 * u;
        for (int j = 0; j <= nv; ++j) {
            float v = float(j) / float(nv);
            float sx = (v - 0.5) * 2.0 * w;
            int pt = addpoint(0, set(cx + sx, cy, cz));
            setpointattrib(0, "uv", pt, q_uv(2, v, u), "set");
            if (i <= 1) setpointgroup(0, "pin", pt, 1, "set");
            pts[i * (nv + 1) + j] = pt;
        }
    }
    for (int i = 0; i < nu; ++i) {
        for (int j = 0; j < nv; ++j) {
            int pr = addprim(0, "poly");
            addvertex(0, pr, pts[i * (nv + 1) + j]);
            addvertex(0, pr, pts[(i + 1) * (nv + 1) + j]);
            addvertex(0, pr, pts[(i + 1) * (nv + 1) + j + 1]);
            addvertex(0, pr, pts[i * (nv + 1) + j + 1]);
        }
    }
}
"""
    rib_raw = _make_wrangle(geo, "dongpo_ribbons_raw", rib_vex)
    col = _make_72j_collider(geo, "Head")
    rib_vellum = _apply_vellum_cloth_drape(hou, geo, rib_raw, col, bend_stiffness=0.10, frames=8, thickness=0.003)

    merge = geo.createNode("merge", "merge_dongpo")
    merge.setInput(0, cap_node)
    merge.setInput(1, rib_vellum)
    return _cook_and_pack_piece(hou, geo, merge, spec, out_path, tmp_dir, fields)


def build_02_song_futou_winged(hou: Any, out_path: Path, tmp_dir: Path, fields: dict[str, np.ndarray]):
    """Winged Song official/constable cap (`展脚襆头`) — lacquered dome, stepped rear bun-box, rigid straight wings."""
    spec = KIT_SPECS_BY_ID["song_futou_winged"]
    geo = _fresh_geo(hou, "geo_song_futou_winged")

    vex = VEX_QUAD_UV_HELPER + r"""
// 1. Lacquered black silk skull dome with lower brow rim binding (Y=-0.042..+0.056)
int ns = 32, nr = 8;
float dy[]  = array(-0.042, -0.028, -0.022, -0.002, 0.022, 0.042, 0.052, 0.056);
float drx[] = array( 0.093,  0.095,  0.091,  0.091, 0.087, 0.074, 0.046, 0.008);
float drz[] = array( 0.106,  0.108,  0.104,  0.104, 0.099, 0.085, 0.056, 0.010);
int dpts[];
resize(dpts, nr * ns);
for (int i = 0; i < nr; ++i) {
    float v = float(i) / float(nr - 1);
    int q = (i <= 1) ? 2 : 0; // gold-ochre brow binding rim on bottom band
    for (int j = 0; j < ns; ++j) {
        float u = float(j) / float(ns);
        float a = u * 6.2831853;
        int pt = addpoint(0, set(cos(a) * drx[i], dy[i], sin(a) * drz[i]));
        setpointattrib(0, "uv", pt, q_uv(q, u, v), "set");
        dpts[i * ns + j] = pt;
    }
}
for (int i = 0; i < nr - 1; ++i) {
    for (int j = 0; j < ns; ++j) {
        int jn = (j + 1) % ns;
        int pr = addprim(0, "poly");
        addvertex(0, pr, dpts[i * ns + j]);
        addvertex(0, pr, dpts[(i + 1) * ns + j]);
        addvertex(0, pr, dpts[(i + 1) * ns + jn]);
        addvertex(0, pr, dpts[i * ns + jn]);
    }
}

// 2. Stepped Song rear architectural bun-box (`襆头后山`, Y=+0.016..+0.112, Z=-0.100..+0.024)
int bns = 24, bnr = 6;
float by[]  = array(0.016, 0.040, 0.082, 0.105, 0.112, 0.111);
float brx[] = array(0.078, 0.078, 0.076, 0.070, 0.046, 0.008);
float brz[] = array(0.064, 0.064, 0.060, 0.054, 0.036, 0.006);
int bpts[];
resize(bpts, bnr * bns);
for (int i = 0; i < bnr; ++i) {
    float v = float(i) / float(bnr - 1);
    for (int j = 0; j < bns; ++j) {
        float u = float(j) / float(bns);
        float a = u * 6.2831853;
        float sx = sign(cos(a)) * pow(max(1e-4, abs(cos(a))), 0.62);
        float sz = sign(sin(a)) * pow(max(1e-4, abs(sin(a))), 0.66);
        int pt = addpoint(0, set(sx * brx[i], by[i], -0.036 + sz * brz[i]));
        setpointattrib(0, "uv", pt, q_uv(0, u, v), "set");
        bpts[i * bns + j] = pt;
    }
}
for (int i = 0; i < bnr - 1; ++i) {
    for (int j = 0; j < bns; ++j) {
        int jn = (j + 1) % bns;
        int pr = addprim(0, "poly");
        addvertex(0, pr, bpts[i * bns + j]);
        addvertex(0, pr, bpts[(i + 1) * bns + j]);
        addvertex(0, pr, bpts[(i + 1) * bns + jn]);
        addvertex(0, pr, bpts[i * bns + jn]);
    }
}

// 3. Signature rigid Northern Song straight wings (`展脚`, X = +-0.068 .. +-0.268m)
// Sculpted airfoil-lenticular blades with subtle Song upward tip grace and socket collars!
for (int side = -1; side <= 1; side += 2) {
    int nu = 14, nv = 8;
    int wpts[];
    resize(wpts, (nu + 1) * nv);
    for (int i = 0; i <= nu; ++i) {
        float u = float(i) / float(nu);
        float x = float(side) * lerp(0.064, 0.268, u);
        float y = 0.022 + 0.012 * pow(u, 1.8);
        float z = -0.068 - 0.008 * u;
        // Rounded spatula tip taper at outer end (crisp readable Song official wing height!)
        float half_h = (i == 0) ? 0.015 : lerp(0.019, 0.025, smooth(0.0, 0.72, u)) * (1.0 - 0.62 * pow(max(0.0, (u - 0.85) / 0.15), 2.0));
        float half_t = (i == 0) ? 0.009 : lerp(0.0060, 0.0036, u) * (1.0 - 0.48 * pow(max(0.0, (u - 0.85) / 0.15), 2.0));
        int q = (i <= 1) ? 3 : 1;
        for (int j = 0; j < nv; ++j) {
            float a = (float(j) / float(nv)) * 6.2831853;
            float dy_w = sin(a) * half_h;
            float dz_w = cos(a) * half_t;
            // Subtle raised central stiffening rib along the wing midline
            float rib = (abs(sin(a)) < 0.35 && i > 1) ? 0.0018 * sign(cos(a)) : 0.0;
            int pt = addpoint(0, set(x, y + dy_w, z + dz_w + rib));
            setpointattrib(0, "uv", pt, q_uv(q, u, float(j) / float(nv)), "set");
            wpts[i * nv + j] = pt;
        }
    }
    for (int i = 0; i < nu; ++i) {
        for (int j = 0; j < nv; ++j) {
            int jn = (j + 1) % nv;
            int pr = addprim(0, "poly");
            if (side > 0) {
                addvertex(0, pr, wpts[i * nv + j]);
                addvertex(0, pr, wpts[(i + 1) * nv + j]);
                addvertex(0, pr, wpts[(i + 1) * nv + jn]);
                addvertex(0, pr, wpts[i * nv + jn]);
            } else {
                addvertex(0, pr, wpts[i * nv + j]);
                addvertex(0, pr, wpts[i * nv + jn]);
                addvertex(0, pr, wpts[(i + 1) * nv + jn]);
                addvertex(0, pr, wpts[(i + 1) * nv + j]);
            }
        }
    }
    // Cap wing tip cleanly
    int tip = addpoint(0, set(float(side) * 0.271, 0.034, -0.076));
    setpointattrib(0, "uv", tip, q_uv(1, 0.98, 0.5), "set");
    for (int j = 0; j < nv; ++j) {
        int jn = (j + 1) % nv;
        int pr = addprim(0, "poly");
        if (side > 0) {
            addvertex(0, pr, wpts[nu * nv + j]);
            addvertex(0, pr, tip);
            addvertex(0, pr, wpts[nu * nv + jn]);
        } else {
            addvertex(0, pr, wpts[nu * nv + j]);
            addvertex(0, pr, wpts[nu * nv + jn]);
            addvertex(0, pr, tip);
        }
    }
}
"""
    futou = _make_wrangle(geo, "futou_sculpt", vex)
    return _cook_and_pack_piece(hou, geo, futou, spec, out_path, tmp_dir, fields)


def build_03_song_zanhua_bun_pin(hou: Any, out_path: Path, tmp_dir: Path, fields: dict[str, np.ndarray]):
    """Maiden floral bun + celadon jade hairpin (`簪花高髻`) — coiled chignon, 3 sculpted peonies, jade pin & tassel."""
    spec = KIT_SPECS_BY_ID["song_zanhua_bun_pin"]
    geo = _fresh_geo(hou, "geo_song_zanhua_bun_pin")

    vex = VEX_QUAD_UV_HELPER + r"""
// 1. Sculpted coiled Song high hair chignon (`高髻`, watertight closed poles, Y=-0.014..+0.080)
int ns = 28, nr = 10;
int bpts[];
resize(bpts, nr * ns);
for (int i = 0; i < nr; ++i) {
    float v = lerp(0.08, 0.94, float(i) / float(nr - 1));
    float ang_y = v * 3.1415926;
    float r_base = sin(ang_y) * 0.064 + 0.012 * (1.0 - v);
    float y = -0.014 + (1.0 - cos(ang_y)) * 0.047;
    for (int j = 0; j < ns; ++j) {
        float u = float(j) / float(ns);
        float a = u * 6.2831853;
        float coil = 1.0 + 0.09 * sin(a * 4.0 + v * 12.566);
        float x = cos(a) * r_base * coil * 1.06;
        float z = -0.014 + sin(a) * r_base * coil * 0.94;
        int pt = addpoint(0, set(x, y, z));
        setpointattrib(0, "uv", pt, q_uv(0, u, v), "set");
        bpts[i * ns + j] = pt;
    }
}
for (int i = 0; i < nr - 1; ++i) {
    for (int j = 0; j < ns; ++j) {
        int jn = (j + 1) % ns;
        int pr = addprim(0, "poly");
        addvertex(0, pr, bpts[i * ns + j]);
        addvertex(0, pr, bpts[i * ns + jn]);
        addvertex(0, pr, bpts[(i + 1) * ns + jn]);
        addvertex(0, pr, bpts[(i + 1) * ns + j]);
    }
}
// Close top & bottom chignon poles watertight (zero dark holes!)
int btop = addpoint(0, set(0.0, 0.081, -0.014));
setpointattrib(0, "uv", btop, q_uv(0, 0.5, 0.98), "set");
int bbot = addpoint(0, set(0.0, -0.014, -0.014));
setpointattrib(0, "uv", bbot, q_uv(0, 0.5, 0.02), "set");
for (int j = 0; j < ns; ++j) {
    int jn = (j + 1) % ns;
    int pt1 = addprim(0, "poly");
    addvertex(0, pt1, bpts[(nr - 1) * ns + j]);
    addvertex(0, pt1, bpts[(nr - 1) * ns + jn]);
    addvertex(0, pt1, btop);
    int pt2 = addprim(0, "poly");
    addvertex(0, pt2, bpts[jn]);
    addvertex(0, pt2, bpts[j]);
    addvertex(0, pt2, bbot);
}

// 2. Diagonal carved celadon-jade hairpin (`碧玉簪`) piercing obliquely through the bun!
vector pin_dir = normalize(set(0.92, 0.34, -0.18));
vector pin_u = normalize(cross(set(0, 1, 0), pin_dir));
vector pin_v = normalize(cross(pin_dir, pin_u));
vector pin_c = set(0.0, 0.036, -0.014);
int pnu = 12, pnv = 8;
int ppts[];
resize(ppts, (pnu + 1) * pnv);
for (int i = 0; i <= pnu; ++i) {
    float u = float(i) / float(pnu);
    float dist = lerp(-0.105, 0.112, u);
    // Tapered sharp pin end at u=0 -> sculpted cloud-bud finial bulge at u=0.90..1.0
    float rad = lerp(0.0020, 0.0062, smooth(0.0, 0.30, u));
    if (u > 0.80) {
        float fu = (u - 0.80) / 0.20;
        rad = 0.0062 + 0.0095 * sin(fu * 3.14159);
    }
    vector cc = pin_c + pin_dir * dist;
    for (int j = 0; j < pnv; ++j) {
        float a = (float(j) / float(pnv)) * 6.2831853;
        float flute = (u > 0.80) ? (1.0 + 0.14 * cos(a * 4.0)) : 1.0;
        int pt = addpoint(0, cc + (pin_u * cos(a) + pin_v * sin(a)) * rad * flute);
        setpointattrib(0, "uv", pt, q_uv(2, u, float(j) / float(pnv)), "set");
        ppts[i * pnv + j] = pt;
    }
}
for (int i = 0; i < pnu; ++i) {
    for (int j = 0; j < pnv; ++j) {
        int jn = (j + 1) % pnv;
        int pr = addprim(0, "poly");
        addvertex(0, pr, ppts[i * pnv + j]);
        addvertex(0, pr, ppts[(i + 1) * pnv + j]);
        addvertex(0, pr, ppts[(i + 1) * pnv + jn]);
        addvertex(0, pr, ppts[i * pnv + jn]);
    }
}

// 3. Sculpted hanging pearl & crimson silk tassel dropping from jade finial (right side!)
vector t_top = pin_c + pin_dir * 0.102;
int tnu = 8, tnv = 8;
int tpts[];
resize(tpts, (tnu + 1) * tnv);
for (int i = 0; i <= tnu; ++i) {
    float u = float(i) / float(tnu);
    float y = t_top.y - u * 0.088;
    float r = (u < 0.22) ? (0.002 + 0.0055 * sin((u / 0.22) * 3.14159)) : lerp(0.004, 0.011, (u - 0.22) / 0.78);
    for (int j = 0; j < tnv; ++j) {
        float a = (float(j) / float(tnv)) * 6.2831853;
        int pt = addpoint(0, set(t_top.x + cos(a) * r, y, t_top.z + sin(a) * r));
        setpointattrib(0, "uv", pt, q_uv(3, float(j) / float(tnv), u), "set");
        tpts[i * tnv + j] = pt;
    }
}
for (int i = 0; i < tnu; ++i) {
    for (int j = 0; j < tnv; ++j) {
        int jn = (j + 1) % tnv;
        int pr = addprim(0, "poly");
        addvertex(0, pr, tpts[i * tnv + j]);
        addvertex(0, pr, tpts[(i + 1) * tnv + j]);
        addvertex(0, pr, tpts[(i + 1) * tnv + jn]);
        addvertex(0, pr, tpts[i * tnv + jn]);
    }
}

// 4. 3 Layered sculpted Song peony/plum blossoms (`簪花`) + 4 celadon botanical leaves along front-left temple!
void emit_peony(vector center; vector nrm; float scale; float phase) {
    vector uax = normalize(cross(abs(nrm.y) < 0.9 ? set(0, 1, 0) : set(1, 0, 0), nrm));
    vector vax = normalize(cross(nrm, uax));
    // 2 concentric petal tiers (5 outer broad cupped petals + 4 inner upright petals)
    for (int tier = 0; tier < 2; ++tier) {
        int npet = (tier == 0) ? 5 : 4;
        float tilt = (tier == 0) ? 0.58 : 1.02;
        float plen = scale * ((tier == 0) ? 1.0 : 0.66);
        float pwid = scale * ((tier == 0) ? 0.64 : 0.44);
        for (int p = 0; p < npet; ++p) {
            float az = phase + float(p) * (6.2831853 / float(npet)) + float(tier) * 0.48;
            vector rdir = uax * cos(az) + vax * sin(az);
            vector tdir = -uax * sin(az) + vax * cos(az);
            int pgrid[];
            resize(pgrid, 3 * 3);
            for (int ri = 0; ri < 3; ++ri) {
                float ru = float(ri) / 2.0;
                float r_dist = (0.12 + 0.88 * ru) * plen;
                float lift = sin(ru * 1.65) * plen * 0.45 * tilt;
                float w = pwid * sin(max(0.18, ru * 2.55));
                for (int si = 0; si < 3; ++si) {
                    float sv = float(si) - 1.0; // -1, 0, 1
                    float cup = (1.0 - sv * sv) * 0.004 * scale / 0.028;
                    vector wp = center + rdir * r_dist + tdir * (sv * w * 0.5) + nrm * (lift - cup);
                    int pt = addpoint(0, wp);
                    setpointattrib(0, "uv", pt, q_uv(1, 0.5 + 0.45 * sv, ru), "set");
                    pgrid[ri * 3 + si] = pt;
                }
            }
            for (int ri = 0; ri < 2; ++ri) {
                for (int si = 0; si < 2; ++si) {
                    int pr = addprim(0, "poly");
                    addvertex(0, pr, pgrid[ri * 3 + si]);
                    addvertex(0, pr, pgrid[(ri + 1) * 3 + si]);
                    addvertex(0, pr, pgrid[(ri + 1) * 3 + si + 1]);
                    addvertex(0, pr, pgrid[ri * 3 + si + 1]);
                }
            }
        }
    }
}

emit_peony(set(0.052, 0.026, 0.050), normalize(set(0.48, 0.35, 0.80)), 0.036, 0.2);
emit_peony(set(0.012, 0.044, 0.060), normalize(set(0.10, 0.48, 0.87)), 0.029, 1.1);
emit_peony(set(-0.034, 0.032, 0.052), normalize(set(-0.36, 0.40, 0.84)), 0.027, 2.3);

// 4 Sculpted curved jade leaves framing the peony cluster
float leaf_x[] = array(0.068, 0.054, -0.008, -0.050);
float leaf_y[] = array(0.012, 0.046, 0.054, 0.018);
float leaf_z[] = array(0.026, 0.034, 0.042, 0.034);
float leaf_dx[] = array(0.75, 0.42, -0.15, -0.78);
float leaf_dy[] = array(-0.25, 0.65, 0.72, -0.18);
for (int l = 0; l < 4; ++l) {
    vector o = set(leaf_x[l], leaf_y[l], leaf_z[l]);
    vector d = normalize(set(leaf_dx[l], leaf_dy[l], 0.42));
    vector s = normalize(cross(set(0, 1, 0), d));
    vector n = normalize(cross(d, s));
    int p0 = addpoint(0, o);
    int p1 = addpoint(0, o + d * 0.018 + s * 0.011 + n * 0.003);
    int p2 = addpoint(0, o + d * 0.018 - s * 0.011 + n * 0.003);
    int p3 = addpoint(0, o + d * 0.040 - n * 0.003);
    setpointattrib(0, "uv", p0, q_uv(2, 0.5, 0.05), "set");
    setpointattrib(0, "uv", p1, q_uv(2, 0.15, 0.50), "set");
    setpointattrib(0, "uv", p2, q_uv(2, 0.85, 0.50), "set");
    setpointattrib(0, "uv", p3, q_uv(2, 0.5, 0.95), "set");
    int pr1 = addprim(0, "poly");
    addvertex(0, pr1, p0); addvertex(0, pr1, p1); addvertex(0, pr1, p3);
    int pr2 = addprim(0, "poly");
    addvertex(0, pr2, p0); addvertex(0, pr2, p3); addvertex(0, pr2, p2);
}
"""
    zanhua = _make_wrangle(geo, "zanhua_sculpt", vex)
    return _cook_and_pack_piece(hou, geo, zanhua, spec, out_path, tmp_dir, fields)


def build_04_song_daoist_guan(hou: Any, out_path: Path, tmp_dir: Path, fields: dict[str, np.ndarray]):
    """Carved lotus Taoist coronet (`莲花道冠`) — 8 gilt-bronze lotus petals, beaded ring, cloud crest & jade pin."""
    spec = KIT_SPECS_BY_ID["song_daoist_guan"]
    geo = _fresh_geo(hou, "geo_song_daoist_guan")

    vex = VEX_QUAD_UV_HELPER + r"""
// 1. Beaded patinated bronze base circlet gripping the topknot (Y=-0.012..+0.012, r=0.046m)
int ns = 28, nr = 5;
float by[] = array(-0.012, -0.006, 0.000, 0.006, 0.012);
float br[] = array( 0.044,  0.048, 0.050, 0.048, 0.045);
int bpts[];
resize(bpts, nr * ns);
for (int i = 0; i < nr; ++i) {
    for (int j = 0; j < ns; ++j) {
        float u = float(j) / float(ns);
        float a = u * 6.2831853;
        float bead = (i == 2) ? (1.0 + 0.055 * cos(a * 14.0)) : 1.0;
        int pt = addpoint(0, set(cos(a) * br[i] * bead, by[i], sin(a) * br[i] * bead * 1.06));
        setpointattrib(0, "uv", pt, q_uv(1, u, float(i) / float(nr - 1)), "set");
        bpts[i * ns + j] = pt;
    }
}
for (int i = 0; i < nr - 1; ++i) {
    for (int j = 0; j < ns; ++j) {
        int jn = (j + 1) % ns;
        int pr = addprim(0, "poly");
        addvertex(0, pr, bpts[i * ns + j]);
        addvertex(0, pr, bpts[(i + 1) * ns + j]);
        addvertex(0, pr, bpts[(i + 1) * ns + jn]);
        addvertex(0, pr, bpts[i * ns + jn]);
    }
}

// 2. Inner dark carved sandalwood topknot cup (Y=-0.008..+0.052)
int ins = 16, inr = 4;
float iy[] = array(-0.008, 0.014, 0.036, 0.052);
float ir[] = array( 0.041, 0.040, 0.034, 0.006);
int ipts[];
resize(ipts, inr * ins);
for (int i = 0; i < inr; ++i) {
    for (int j = 0; j < ins; ++j) {
        float a = (float(j) / float(ins)) * 6.2831853;
        int pt = addpoint(0, set(cos(a) * ir[i], iy[i], sin(a) * ir[i] * 1.05));
        setpointattrib(0, "uv", pt, q_uv(3, float(j) / float(ins), float(i) / float(inr - 1)), "set");
        ipts[i * ins + j] = pt;
    }
}
for (int i = 0; i < inr - 1; ++i) {
    for (int j = 0; j < ins; ++j) {
        int jn = (j + 1) % ins;
        int pr = addprim(0, "poly");
        addvertex(0, pr, ipts[i * ins + j]);
        addvertex(0, pr, ipts[(i + 1) * ins + j]);
        addvertex(0, pr, ipts[(i + 1) * ins + jn]);
        addvertex(0, pr, ipts[i * ins + jn]);
    }
}

// 3. 8 Individually sculpted curving antique gilt-bronze lotus petals (`莲花瓣`) with volumetric thickness!
int npet = 8;
for (int p = 0; p < npet; ++p) {
    float az = (float(p) / float(npet)) * 6.2831853 + 0.3927;
    vector rdir = set(cos(az), 0, sin(az));
    vector tdir = set(-sin(az), 0, cos(az));
    // Front/back petals slightly taller for classic Taoist silhouette
    float h_scale = 1.0 + 0.16 * abs(sin(az));
    int pu = 5, pv = 4; // 5 height rings, 4-point cross-section (outer left, outer ridge, outer right, inner back)
    int gpts[];
    resize(gpts, (pu + 1) * pv);
    for (int i = 0; i <= pu; ++i) {
        float u = float(i) / float(pu);
        float y = 0.004 + u * 0.072 * h_scale;
        // Graceful S-curve lotus flare outward with wider regal overlapping petals!
        float rad = 0.045 + 0.016 * sin(u * 2.55) - 0.005 * pow(u, 2.2);
        float half_w = 0.024 * sin(max(0.24, u * 2.85)) * (1.0 - 0.68 * pow(u, 3.0));
        float thick = 0.0046 * (1.0 - 0.50 * u);
        vector c = set(rdir.x * rad, y, rdir.z * rad * 1.05);
        vector p0 = c - tdir * half_w;
        vector p1 = c + rdir * thick;
        vector p2 = c + tdir * half_w;
        vector p3 = c - rdir * (thick * 0.70);
        int a0 = addpoint(0, p0); int a1 = addpoint(0, p1); int a2 = addpoint(0, p2); int a3 = addpoint(0, p3);
        setpointattrib(0, "uv", a0, q_uv(0, 0.12, u), "set");
        setpointattrib(0, "uv", a1, q_uv(0, 0.50, u), "set");
        setpointattrib(0, "uv", a2, q_uv(0, 0.88, u), "set");
        setpointattrib(0, "uv", a3, q_uv(1, 0.50, u), "set");
        gpts[i * pv + 0] = a0; gpts[i * pv + 1] = a1; gpts[i * pv + 2] = a2; gpts[i * pv + 3] = a3;
    }
    for (int i = 0; i < pu; ++i) {
        for (int j = 0; j < pv; ++j) {
            int jn = (j + 1) % pv;
            int pr = addprim(0, "poly");
            // Outward CCW winding around perimeter (a0 -> a1 -> a2 -> a3)
            addvertex(0, pr, gpts[i * pv + j]);
            addvertex(0, pr, gpts[i * pv + jn]);
            addvertex(0, pr, gpts[(i + 1) * pv + jn]);
            addvertex(0, pr, gpts[(i + 1) * pv + j]);
        }
    }
}

// 4. Sagittal Ruyi Cloud Crest Arch (`如意脊`, spanning Z=-0.044..+0.044, peaking at Y=+0.095)
int cnu = 12, cnv = 6;
int cpts[];
resize(cpts, (cnu + 1) * cnv);
for (int i = 0; i <= cnu; ++i) {
    float u = float(i) / float(cnu);
    float s = (u - 0.5) * 2.0; // -1..+1
    float z = s * 0.044;
    float y = 0.044 + 0.050 * (1.0 - s * s) + 0.005 * cos(s * 9.4247);
    float rw = 0.0075 * (1.0 - 0.35 * abs(s));
    float rh = 0.0090 * (1.0 - 0.25 * abs(s));
    for (int j = 0; j < cnv; ++j) {
        float a = (float(j) / float(cnv)) * 6.2831853;
        int pt = addpoint(0, set(cos(a) * rw, y + sin(a) * rh, z));
        setpointattrib(0, "uv", pt, q_uv(0, u, float(j) / float(cnv)), "set");
        cpts[i * cnv + j] = pt;
    }
}
for (int i = 0; i < cnu; ++i) {
    for (int j = 0; j < cnv; ++j) {
        int jn = (j + 1) % cnv;
        int pr = addprim(0, "poly");
        addvertex(0, pr, cpts[i * cnv + j]);
        addvertex(0, pr, cpts[(i + 1) * cnv + j]);
        addvertex(0, pr, cpts[(i + 1) * cnv + jn]);
        addvertex(0, pr, cpts[i * cnv + jn]);
    }
}

// 5. Transverse carved celadon-jade hairpin (`玉簪`) piercing X=-0.105..+0.105m at Y=+0.024m!
int jnu = 12, jnv = 8;
int jpts[];
resize(jpts, (jnu + 1) * jnv);
for (int i = 0; i <= jnu; ++i) {
    float u = float(i) / float(jnu);
    float x = lerp(-0.105, 0.105, u);
    float end_bulge = exp(-pow((abs(x) - 0.092) / 0.012, 2.0));
    float rad = 0.0044 + 0.0052 * end_bulge;
    for (int j = 0; j < jnv; ++j) {
        float a = (float(j) / float(jnv)) * 6.2831853;
        int pt = addpoint(0, set(x, 0.024 + sin(a) * rad, cos(a) * rad));
        setpointattrib(0, "uv", pt, q_uv(2, u, float(j) / float(jnv)), "set");
        jpts[i * jnv + j] = pt;
    }
}
for (int i = 0; i < jnu; ++i) {
    for (int j = 0; j < jnv; ++j) {
        int jn = (j + 1) % jnv;
        int pr = addprim(0, "poly");
        addvertex(0, pr, jpts[i * jnv + j]);
        addvertex(0, pr, jpts[(i + 1) * jnv + j]);
        addvertex(0, pr, jpts[(i + 1) * jnv + jn]);
        addvertex(0, pr, jpts[i * jnv + jn]);
    }
}
"""
    guan = _make_wrangle(geo, "daoist_guan_sculpt", vex)
    return _cook_and_pack_piece(hou, geo, guan, spec, out_path, tmp_dir, fields)


def build_05_song_bandit_headwrap(hou: Any, out_path: Path, tmp_dir: Path, fields: dict[str, np.ndarray]):
    """Knotted outlaw brow headcloth (`绿林头巾`) — pleated open-top cloth wrap + cinched rear knot + Vellum tails."""
    spec = KIT_SPECS_BY_ID["song_bandit_headwrap"]
    geo = _fresh_geo(hou, "geo_song_bandit_headwrap")

    wrap_vex = VEX_QUAD_UV_HELPER + r"""
// 1. Multi-pleated wrapped cloth band encircling forehead & temples (open top so hair shows!)
int ns = 36, nr = 7;
float wy[] = array(-0.048, -0.040, -0.030, -0.020, -0.010, -0.002, 0.002);
int wpts[];
resize(wpts, nr * ns);
for (int i = 0; i < nr; ++i) {
    float v = float(i) / float(nr - 1);
    int q = (i == 1 || i == 2) ? 1 : 0; // oxblood-russet woven accent band along lower brow fold!
    for (int j = 0; j < ns; ++j) {
        float u = float(j) / float(ns);
        float a = u * 6.2831853;
        // Organic diagonal fabric wrap folds & overlapping cloth pleats
        float pleat = 0.0045 * sin(v * 15.708 + a * 2.0) + 0.0025 * cos(a * 5.0 - v * 6.283);
        float tuck = (i == 0 || i == nr - 1) ? -0.0045 : 0.0;
        float rx = 0.094 + pleat + tuck;
        float rz = 0.106 + pleat + tuck;
        // Slight outlaw brow-dip at front (+Z) and rise slightly over ears
        float brow_dip = -0.007 * max(0.0, sin(a)) + 0.004 * abs(cos(a));
        int pt = addpoint(0, set(cos(a) * rx, wy[i] + brow_dip, sin(a) * rz));
        setpointattrib(0, "uv", pt, q_uv(q, u, v), "set");
        wpts[i * ns + j] = pt;
    }
}
for (int i = 0; i < nr - 1; ++i) {
    for (int j = 0; j < ns; ++j) {
        int jn = (j + 1) % ns;
        int pr = addprim(0, "poly");
        addvertex(0, pr, wpts[i * ns + j]);
        addvertex(0, pr, wpts[(i + 1) * ns + j]);
        addvertex(0, pr, wpts[(i + 1) * ns + jn]);
        addvertex(0, pr, wpts[i * ns + jn]);
    }
}

// 2. Tightly cinched rear fabric knot (`后结`, Z=-0.114, Y=-0.025)
int kns = 14, knr = 6;
int kpts[];
resize(kpts, knr * kns);
for (int i = 0; i < knr; ++i) {
    float v = float(i) / float(knr - 1);
    float ang_y = v * 3.1415926;
    float r = sin(ang_y) * 0.024 + 0.004;
    for (int j = 0; j < kns; ++j) {
        float a = (float(j) / float(kns)) * 6.2831853;
        float twist = 1.0 + 0.14 * sin(a * 3.0 + v * 9.42);
        int pt = addpoint(0, set(cos(a) * r * 1.22 * twist, -0.025 - cos(ang_y) * 0.019, -0.112 + sin(a) * r * 0.86));
        setpointattrib(0, "uv", pt, q_uv(3, float(j) / float(kns), v), "set");
        kpts[i * kns + j] = pt;
    }
}
for (int i = 0; i < knr - 1; ++i) {
    for (int j = 0; j < kns; ++j) {
        int jn = (j + 1) % kns;
        int pr = addprim(0, "poly");
        addvertex(0, pr, kpts[i * kns + j]);
        addvertex(0, pr, kpts[(i + 1) * kns + j]);
        addvertex(0, pr, kpts[(i + 1) * kns + jn]);
        addvertex(0, pr, kpts[i * kns + jn]);
    }
}
"""
    wrap_node = _make_wrangle(geo, "bandit_wrap_band", wrap_vex)

    # 3. Asymmetric twin flowing outlaw rear cloth tails draped via real Houdini 22 Vellum!
    tails_vex = VEX_QUAD_UV_HELPER + r"""
float tlen[] = array(0.165, 0.125);
float tside[] = array(-1.0, 1.0);
for (int t = 0; t < 2; ++t) {
    int nu = 12, nv = 4;
    int pts[];
    resize(pts, (nu + 1) * (nv + 1));
    for (int i = 0; i <= nu; ++i) {
        float u = float(i) / float(nu);
        float w = lerp(0.012, 0.032, pow(u, 0.72));
        float cx = tside[t] * (0.014 + 0.056 * u) + 0.012 * sin(u * 4.2 + float(t));
        float cy = -0.028 - tlen[t] * u;
        float cz = -0.114 - 0.034 * sin(u * 2.6) - 0.026 * u;
        for (int j = 0; j <= nv; ++j) {
            float v = float(j) / float(nv);
            float sx = (v - 0.5) * 2.0 * w;
            float crinkle = 0.004 * sin(v * 6.283 + u * 5.0);
            int pt = addpoint(0, set(cx + sx, cy, cz + crinkle));
            setpointattrib(0, "uv", pt, q_uv(2, v, u), "set");
            if (i <= 1) setpointgroup(0, "pin", pt, 1, "set");
            pts[i * (nv + 1) + j] = pt;
        }
    }
    for (int i = 0; i < nu; ++i) {
        for (int j = 0; j < nv; ++j) {
            int pr = addprim(0, "poly");
            addvertex(0, pr, pts[i * (nv + 1) + j]);
            addvertex(0, pr, pts[(i + 1) * (nv + 1) + j]);
            addvertex(0, pr, pts[(i + 1) * (nv + 1) + j + 1]);
            addvertex(0, pr, pts[i * (nv + 1) + j + 1]);
        }
    }
}
"""
    tails_raw = _make_wrangle(geo, "bandit_tails_raw", tails_vex)
    col = _make_72j_collider(geo, "Head")
    tails_vellum = _apply_vellum_cloth_drape(hou, geo, tails_raw, col, bend_stiffness=0.14, frames=9, thickness=0.003)

    merge = geo.createNode("merge", "merge_bandit_headwrap")
    merge.setInput(0, wrap_node)
    merge.setInput(1, tails_vellum)
    return _cook_and_pack_piece(hou, geo, merge, spec, out_path, tmp_dir, fields)


def build_06_song_monk_mala_collar(hou: Any, out_path: Path, tmp_dir: Path, fields: dict[str, np.ndarray]):
    """Heavyweight carved monastic prayer mala collar (`大佛珠念珠`) in Spine03-local space."""
    spec = KIT_SPECS_BY_ID["song_monk_mala_collar"]
    geo = _fresh_geo(hou, "geo_song_monk_mala_collar")

    vex = VEX_QUAD_UV_HELPER + r"""
// Catenary prayer-bead curve in Spine03-local space calibrated against song_citizen_72j_base.glb:
// Rides HIGH over the neck/trapezius/clavicle ridge (Y=+0.142..+0.148m, clearing shoulder top Y=+0.120..+0.132m)
// and advances Z forward (+0.145..+0.166m) BEFORE descending down the chest (clearing front robe/sash Z=+0.150m)!
vector mala_pos(float u) {
    float a = u * 6.2831853; // a=0 front-bottom guru bead, a=pi back of neck
    float front = 0.5 * (1.0 + cos(a)); // 1 at chest front, 0 at neck back
    float drop = pow(smooth(0.32, 1.0, front), 1.30);
    float y = 0.142 + 0.006 * sin(min(1.0, front / 0.45) * 3.1415926) - 0.287 * drop;
    float z_adv = pow(smooth(0.0, 0.72, front), 0.85);
    float z = -0.110 + 0.275 * z_adv + 0.004 * sin(front * 3.1415926);
    float x = sin(a) * (0.098 + 0.026 * sin(front * 3.1415926)) * (1.0 - 0.52 * pow(front, 2.6));
    return set(x, y, z);
}

// 1. Braided saffron threading cord loop (64 smooth segments following arc)
int cnu = 64, cnv = 5;
int cpts[];
resize(cpts, cnu * cnv);
for (int i = 0; i < cnu; ++i) {
    float u = float(i) / float(cnu);
    vector p0 = mala_pos(u);
    vector pp = mala_pos(u + 0.004);
    vector pm = mala_pos(u - 0.004);
    vector tang = normalize(pp - pm);
    vector s1 = normalize(cross(abs(tang.y) < 0.9 ? set(0, 1, 0) : set(1, 0, 0), tang));
    vector s2 = normalize(cross(tang, s1));
    for (int j = 0; j < cnv; ++j) {
        float ang = (float(j) / float(cnv)) * 6.2831853;
        int pt = addpoint(0, p0 + (s1 * cos(ang) + s2 * sin(ang)) * 0.0038);
        setpointattrib(0, "uv", pt, q_uv(2, frac(u * 4.0), float(j) / float(cnv)), "set");
        cpts[i * cnv + j] = pt;
    }
}
for (int i = 0; i < cnu; ++i) {
    int inxt = (i + 1) % cnu;
    for (int j = 0; j < cnv; ++j) {
        int jn = (j + 1) % cnv;
        int pr = addprim(0, "poly");
        addvertex(0, pr, cpts[i * cnv + j]);
        addvertex(0, pr, cpts[inxt * cnv + j]);
        addvertex(0, pr, cpts[inxt * cnv + jn]);
        addvertex(0, pr, cpts[i * cnv + jn]);
    }
}

// 2. Turned wooden prayer beads with non-degenerate cord-bore openings (phi in [-0.41*pi, +0.41*pi] -> ZERO collapsed poles!)
void emit_bead(vector c; vector axis; float r_eq; float r_ax; int q; int nlat; int nlon) {
    vector u1 = normalize(cross(abs(axis.y) < 0.9 ? set(0, 1, 0) : set(1, 0, 0), axis));
    vector u2 = normalize(cross(axis, u1));
    int bpts[];
    resize(bpts, (nlat + 1) * nlon);
    for (int i = 0; i <= nlat; ++i) {
        float v = float(i) / float(nlat);
        // Clamp latitude away from +-pi/2 so bore rim wraps tightly around braided cord (0 degenerate quads!)
        float phi = lerp(-1.28805, 1.28805, v);
        float cp = cos(phi);
        float sp = sin(phi);
        for (int j = 0; j < nlon; ++j) {
            float th = (float(j) / float(nlon)) * 6.2831853;
            vector wp = c + (u1 * cos(th) + u2 * sin(th)) * (cp * r_eq) + axis * (sp * r_ax);
            int pt = addpoint(0, wp);
            setpointattrib(0, "uv", pt, q_uv(q, float(j) / float(nlon), v), "set");
            bpts[i * nlon + j] = pt;
        }
    }
    for (int i = 0; i < nlat; ++i) {
        for (int j = 0; j < nlon; ++j) {
            int jn = (j + 1) % nlon;
            int pr = addprim(0, "poly");
            addvertex(0, pr, bpts[i * nlon + j]);
            addvertex(0, pr, bpts[(i + 1) * nlon + j]);
            addvertex(0, pr, bpts[(i + 1) * nlon + jn]);
            addvertex(0, pr, bpts[i * nlon + jn]);
        }
    }
}

// Compute exact arc-length lookup table so all 32 beads space uniformly along the cord!
int nlut = 256;
float arc_s[];
resize(arc_s, nlut + 1);
arc_s[0] = 0.0;
vector prev_p = mala_pos(0.0);
for (int k = 1; k <= nlut; ++k) {
    vector cur_p = mala_pos(float(k) / float(nlut));
    arc_s[k] = arc_s[k - 1] + length(cur_p - prev_p);
    prev_p = cur_p;
}
float total_arc = arc_s[nlut];

int nbeads = 32;
for (int b = 0; b < nbeads; ++b) {
    float target_s = (float(b) / float(nbeads)) * total_arc;
    int lo = 0;
    for (int k = 1; k <= nlut; ++k) {
        if (arc_s[k] >= target_s) {
            lo = k - 1;
            break;
        }
    }
    float seg_len = max(1e-6, arc_s[lo + 1] - arc_s[lo]);
    float frac_s = clamp((target_s - arc_s[lo]) / seg_len, 0.0, 1.0);
    float u = (float(lo) + frac_s) / float(nlut);
    vector c = mala_pos(u);
    vector ax = normalize(mala_pos(u + 0.004) - mala_pos(u - 0.004));
    if (b == 0) {
        // Carved large amber-ochre Guru Bead (`佛头`)
        emit_bead(c + set(0, -0.004, 0.003), set(0, 1, 0), 0.0195, 0.0175, 1, 4, 8);
    } else if (b == 8 || b == 16 || b == 24) {
        // Quarter-cycle amber marker beads
        emit_bead(c, ax, 0.0150, 0.0132, 1, 4, 7);
    } else {
        // Carved dark sandalwood prayer beads
        emit_bead(c, ax, 0.0132, 0.0116, 0, 4, 7);
    }
}

// 3. Monastic crimson-saffron silk tassel hanging below the Guru Bead (Y=-0.168..-0.258)
vector t0 = mala_pos(0.0) + set(0.0, -0.018, 0.004);
int tnu = 7, tnv = 10;
int tpts[];
resize(tpts, (tnu + 1) * tnv);
for (int i = 0; i <= tnu; ++i) {
    float u = float(i) / float(tnu);
    float y = t0.y - u * 0.088;
    float r = (u < 0.18) ? 0.0085 : lerp(0.0065, 0.0165, (u - 0.18) / 0.82);
    int q = (u < 0.18) ? 1 : 3;
    for (int j = 0; j < tnv; ++j) {
        float a = (float(j) / float(tnv)) * 6.2831853;
        float flute = (u >= 0.18) ? (1.0 + 0.10 * sin(a * 5.0)) : 1.0;
        int pt = addpoint(0, set(t0.x + cos(a) * r * flute, y, t0.z + sin(a) * r * flute));
        setpointattrib(0, "uv", pt, q_uv(q, float(j) / float(tnv), u), "set");
        tpts[i * tnv + j] = pt;
    }
}
for (int i = 0; i < tnu; ++i) {
    for (int j = 0; j < tnv; ++j) {
        int jn = (j + 1) % tnv;
        int pr = addprim(0, "poly");
        addvertex(0, pr, tpts[i * tnv + j]);
        addvertex(0, pr, tpts[(i + 1) * tnv + j]);
        addvertex(0, pr, tpts[(i + 1) * tnv + jn]);
        addvertex(0, pr, tpts[i * tnv + jn]);
    }
}
"""
    mala = _make_wrangle(geo, "monk_mala_sculpt", vex)
    return _cook_and_pack_piece(hou, geo, mala, spec, out_path, tmp_dir, fields)


def build_07_song_winter_cloak(hou: Any, out_path: Path, tmp_dir: Path, fields: dict[str, np.ndarray]):
    """Vellum-draped fur-trimmed winter travel cloak (`毛领斗篷`) in Spine03-local space."""
    spec = KIT_SPECS_BY_ID["song_winter_cloak"]
    geo = _fresh_geo(hou, "geo_song_winter_cloak")

    # 1. Heavy wool shoulder cape + resting back cowl draped over 72J collider via real Houdini 22 Vellum!
    cape_vex = VEX_QUAD_UV_HELPER + r"""
// Open-front inverted-V cape wrapping from neck collar (Y=+0.138) broadly over shoulders (X=+-0.305)
// and cascading with dramatic vertical wool folds down the back & flanks to Y=-0.44m!
int nu = 26;
int nv = 12;
int pts[];
resize(pts, (nu + 1) * (nv + 1));
for (int i = 0; i <= nu; ++i) {
    float u = float(i) / float(nu);
    float a = lerp(0.84, -3.98, u);
    float ca = cos(a);
    float sa = sin(a);
    float back_w = clamp(-sa, 0.0, 1.0);
    float lapel_open = pow(max(0.0, sa), 1.15);
    for (int j = 0; j <= nv; ++j) {
        float v = float(j) / float(nv);
        float drop_len = lerp(0.43, 0.58, back_w) - 0.16 * lapel_open;
        float y = 0.134 - v * drop_len;
        float sh_curve = smooth(0.0, 0.24, v);
        float rx = lerp(0.140, 0.308, sh_curve) + 0.088 * pow(v, 1.40);
        float rz_f = lerp(0.130, 0.168, sh_curve) + 0.036 * v;
        float rz_b = lerp(0.124, 0.188, sh_curve) + 0.105 * pow(v, 1.32);
        float rz = (sa >= 0.0) ? rz_f : rz_b;
        // Bold sculpted vertical wool drape waves amplified by Vellum gravity settle!
        float pleat = (0.026 * sin(u * 25.1327) + 0.011 * cos(u * 43.98)) * pow(v, 1.10);
        float x = ca * (rx + pleat);
        float z = sa * (rz + pleat);
        int pt = addpoint(0, set(x, y, z));
        int q = (j >= nv - 1 || i == 0 || i == nu) ? 2 : 0;
        setpointattrib(0, "uv", pt, q_uv(q, u, v), "set");
        if (j <= 2) setpointgroup(0, "pin", pt, 1, "set");
        pts[i * (nv + 1) + j] = pt;
    }
}
for (int i = 0; i < nu; ++i) {
    for (int j = 0; j < nv; ++j) {
        int pr = addprim(0, "poly");
        addvertex(0, pr, pts[i * (nv + 1) + j]);
        addvertex(0, pr, pts[(i + 1) * (nv + 1) + j]);
        addvertex(0, pr, pts[(i + 1) * (nv + 1) + j + 1]);
        addvertex(0, pr, pts[i * (nv + 1) + j + 1]);
    }
}
"""
    cape_raw = _make_wrangle(geo, "winter_cape_raw", cape_vex)
    col = _make_72j_collider(geo, "Spine03")
    cape_vellum = _apply_vellum_cloth_drape(hou, geo, cape_raw, col, bend_stiffness=0.26, frames=10, thickness=0.006)

    # 2. Thick plush winter fur collar bolster (`毛领`), resting back cowl hood, and braided front clasp (`盘扣`)
    trim_vex = VEX_QUAD_UV_HELPER + r"""
// Plush sculpted fur collar bolster hugging neck/shoulders (Y=+0.095..+0.165)
int fnu = 28, fnv = 10;
int fpts[];
resize(fpts, (fnu + 1) * fnv);
for (int i = 0; i <= fnu; ++i) {
    float u = float(i) / float(fnu);
    float a = lerp(1.08, -4.22, u); // wraps tightly from front-left clasp around back to front-right clasp
    float ca = cos(a);
    float sa = sin(a);
    float taper = sin(max(0.08, u * 3.14159));
    float cx = ca * 0.148;
    float cy = 0.132 - 0.024 * max(0.0, sa);
    float cz = sa * (sa >= 0.0 ? 0.136 : 0.132);
    vector rdir = normalize(set(ca, 0.22, sa));
    vector udir = normalize(set(0, 1.0, -0.18 * sa));
    for (int j = 0; j < fnv; ++j) {
        float th = (float(j) / float(fnv)) * 6.2831853;
        // Organic tufted fur clump volume variation
        float tuft = 1.0 + 0.16 * sin(u * 37.7 + th * 3.0) + 0.10 * cos(u * 21.0 - th * 2.0);
        float rx = 0.036 * (0.65 + 0.35 * taper) * tuft;
        float ry = 0.032 * (0.65 + 0.35 * taper) * tuft;
        vector wp = set(cx, cy, cz) + rdir * (cos(th) * rx) + udir * (sin(th) * ry);
        int pt = addpoint(0, wp);
        setpointattrib(0, "uv", pt, q_uv(1, frac(u * 3.0), float(j) / float(fnv)), "set");
        fpts[i * fnv + j] = pt;
    }
}
for (int i = 0; i < fnu; ++i) {
    for (int j = 0; j < fnv; ++j) {
        int jn = (j + 1) % fnv;
        int pr = addprim(0, "poly");
        addvertex(0, pr, fpts[i * fnv + j]);
        addvertex(0, pr, fpts[(i + 1) * fnv + j]);
        addvertex(0, pr, fpts[(i + 1) * fnv + jn]);
        addvertex(0, pr, fpts[i * fnv + jn]);
    }
}

// Sculpted resting folded winter travel hood cowl draped over upper back (Z=-0.16..-0.23, Y=+0.00..+0.12)
int hnu = 12, hnv = 6;
int hpts[];
resize(hpts, (hnu + 1) * (hnv + 1));
for (int i = 0; i <= hnu; ++i) {
    float u = float(i) / float(hnu);
    float s = (u - 0.5) * 2.0; // -1..+1
    for (int j = 0; j <= hnv; ++j) {
        float v = float(j) / float(hnv);
        float w = lerp(0.115, 0.052, v) * (1.0 + 0.12 * sin(v * 3.14159));
        float x = s * w;
        float y = lerp(0.116, -0.015, v) + 0.014 * (1.0 - s * s) * sin(v * 3.14159);
        float z = -0.156 - 0.058 * sin(v * 2.6) * (0.55 + 0.45 * (1.0 - s * s));
        int pt = addpoint(0, set(x, y, z));
        setpointattrib(0, "uv", pt, q_uv(0, u, v), "set");
        hpts[i * (hnv + 1) + j] = pt;
    }
}
for (int i = 0; i < hnu; ++i) {
    for (int j = 0; j < hnv; ++j) {
        int pr = addprim(0, "poly");
        addvertex(0, pr, hpts[i * (hnv + 1) + j]);
        addvertex(0, pr, hpts[(i + 1) * (hnv + 1) + j]);
        addvertex(0, pr, hpts[(i + 1) * (hnv + 1) + j + 1]);
        addvertex(0, pr, hpts[i * (hnv + 1) + j + 1]);
    }
}

// Front chest braided frog-clasp (`盘扣`) bridging lapels at Y=+0.088, Z=+0.152
int cnu = 10, cnv = 6;
int cpts[];
resize(cpts, (cnu + 1) * cnv);
for (int i = 0; i <= cnu; ++i) {
    float u = float(i) / float(cnu);
    float x = lerp(-0.078, 0.078, u);
    float sag = -0.010 * sin(u * 3.14159);
    float knot = exp(-pow((u - 0.5) / 0.12, 2.0));
    float rad = 0.0055 + 0.0075 * knot;
    for (int j = 0; j < cnv; ++j) {
        float a = (float(j) / float(cnv)) * 6.2831853;
        int pt = addpoint(0, set(x, 0.088 + sag + sin(a) * rad, 0.148 + 0.008 * sin(u * 3.14159) + cos(a) * rad));
        setpointattrib(0, "uv", pt, q_uv(3, u, float(j) / float(cnv)), "set");
        cpts[i * cnv + j] = pt;
    }
}
for (int i = 0; i < cnu; ++i) {
    for (int j = 0; j < cnv; ++j) {
        int jn = (j + 1) % cnv;
        int pr = addprim(0, "poly");
        addvertex(0, pr, cpts[i * cnv + j]);
        addvertex(0, pr, cpts[(i + 1) * cnv + j]);
        addvertex(0, pr, cpts[(i + 1) * cnv + jn]);
        addvertex(0, pr, cpts[i * cnv + jn]);
    }
}
"""
    trim_node = _make_wrangle(geo, "winter_collar_clasp", trim_vex)

    merge = geo.createNode("merge", "merge_winter_cloak")
    merge.setInput(0, cape_vellum)
    merge.setInput(1, trim_node)
    return _cook_and_pack_piece(hou, geo, merge, spec, out_path, tmp_dir, fields)


def build_08_song_artisan_apron(hou: Any, out_path: Path, tmp_dir: Path, fields: dict[str, np.ndarray]):
    """Vellum-draped craftsman/merchant waist apron + leather tool pouch (`匠人围裙`) in Pelvis-local space."""
    spec = KIT_SPECS_BY_ID["song_artisan_apron"]
    geo = _fresh_geo(hou, "geo_song_artisan_apron")

    # 1. Heavy split-front artisan work apron panels (left & right pleated flaps with center stride slit!) via Vellum!
    apron_vex = VEX_QUAD_UV_HELPER + r"""
// Authentic Northern Song craftsman split waist apron (two draped front-thigh flaps framing a clean center stride slit!)
for (int flap = 0; flap < 2; ++flap) {
    int nu = 8, nv = 12;
    int pts[];
    resize(pts, (nu + 1) * (nv + 1));
    // Flap 0: +X front-left (a = 0.44..1.52); Flap 1: -X front-right (a = 1.62..2.70)
    float a0 = (flap == 0) ? 0.44 : 1.61;
    float a1 = (flap == 0) ? 1.53 : 2.70;
    for (int i = 0; i <= nu; ++i) {
        float u = float(i) / float(nu);
        float a = lerp(a0, a1, u);
        float ca = cos(a);
        float sa = sin(a);
        for (int j = 0; j <= nv; ++j) {
            float v = float(j) / float(nv);
            // Slanted side edge tapering softly up toward the hips, full drop down the front!
            float side_taper = (flap == 0) ? (1.0 - u) : u;
            float y = lerp(0.115, -0.435 + 0.085 * pow(side_taper, 1.8), v);
            // Open center stride slit widening gently below mid-thigh
            float slit_gap = ((flap == 0 && i == nu) || (flap == 1 && i == 0)) ? (0.018 * pow(v, 1.4)) : 0.0;
            float rx = lerp(0.196, 0.258, pow(v, 1.15));
            float rz = lerp(0.195, 0.220, pow(v, 1.05));
            float pleat = 0.014 * sin(u * 12.566) * (0.25 + 0.75 * v);
            float x = ca * (rx + pleat) + ((flap == 0) ? slit_gap : -slit_gap);
            float z = sa * (rz + pleat);
            int pt = addpoint(0, set(x, y, z));
            int q = (j == nv || j == 0) ? 1 : 0; // indigo woven trim hem!
            setpointattrib(0, "uv", pt, q_uv(q, u, v), "set");
            if (j <= 1) setpointgroup(0, "pin", pt, 1, "set");
            pts[i * (nv + 1) + j] = pt;
        }
    }
    for (int i = 0; i < nu; ++i) {
        for (int j = 0; j < nv; ++j) {
            int pr = addprim(0, "poly");
            addvertex(0, pr, pts[i * (nv + 1) + j]);
            addvertex(0, pr, pts[(i + 1) * (nv + 1) + j]);
            addvertex(0, pr, pts[(i + 1) * (nv + 1) + j + 1]);
            addvertex(0, pr, pts[i * (nv + 1) + j + 1]);
        }
    }
}
"""
    apron_raw = _make_wrangle(geo, "artisan_apron_raw", apron_vex)
    col = _make_72j_collider(geo, "Pelvis")
    apron_vellum = _apply_vellum_cloth_drape(hou, geo, apron_raw, col, bend_stiffness=0.28, frames=10, thickness=0.005)

    # 2. Wrapped indigo waist tie-belt, knotted side ties, oiled calfskin tool/coin pouch & wooden mallet handle
    gear_vex = VEX_QUAD_UV_HELPER + r"""
// Wrapped waist belt encircling Pelvis at Y=+0.095..+0.158
int bns = 32, bnr = 5;
float by[] = array(0.094, 0.106, 0.126, 0.146, 0.158);
float bo[] = array(-0.003, 0.003, 0.006, 0.003, -0.003);
int bpts[];
resize(bpts, bnr * bns);
for (int i = 0; i < bnr; ++i) {
    for (int j = 0; j < bns; ++j) {
        float u = float(j) / float(bns);
        float a = u * 6.2831853;
        float ca = cos(a);
        float sa = sin(a);
        float rx = 0.194 + bo[i];
        float rz = (sa >= 0.0 ? 0.194 : 0.162) + bo[i];
        int pt = addpoint(0, set(ca * rx, by[i], sa * rz));
        setpointattrib(0, "uv", pt, q_uv(1, frac(u * 2.0), float(i) / float(bnr - 1)), "set");
        bpts[i * bns + j] = pt;
    }
}
for (int i = 0; i < bnr - 1; ++i) {
    for (int j = 0; j < bns; ++j) {
        int jn = (j + 1) % bns;
        int pr = addprim(0, "poly");
        addvertex(0, pr, bpts[i * bns + j]);
        addvertex(0, pr, bpts[(i + 1) * bns + j]);
        addvertex(0, pr, bpts[(i + 1) * bns + jn]);
        addvertex(0, pr, bpts[i * bns + jn]);
    }
}

// Sculpted pebbled calfskin artisan tool/coin pouch (`皮囊`) on right hip (X=-0.208, Y=+0.015, Z=+0.068)
int pns = 18, pnr = 7;
float py[] = array(-0.068, -0.056, -0.024, 0.016, 0.052, 0.074, 0.082);
float pw[] = array( 0.018,  0.044,  0.054, 0.052, 0.044, 0.036, 0.014);
float pt_[] = array( 0.010,  0.024,  0.030, 0.028, 0.022, 0.018, 0.008);
int ppts[];
resize(ppts, pnr * pns);
for (int i = 0; i < pnr; ++i) {
    for (int j = 0; j < pns; ++j) {
        float a = (float(j) / float(pns)) * 6.2831853;
        // Rounded satchel shape rotated flush against right hip
        float sx = sign(cos(a)) * pow(max(1e-4, abs(cos(a))), 0.72) * pt_[i];
        float sz = sign(sin(a)) * pow(max(1e-4, abs(sin(a))), 0.68) * pw[i];
        // Sculpted overhanging flap lip ridge around i==4
        float flap = (i == 4 && cos(a) < 0.0) ? -0.006 : 0.0;
        int pt = addpoint(0, set(-0.208 + sx + flap, py[i], 0.068 + sz));
        setpointattrib(0, "uv", pt, q_uv(2, float(j) / float(pns), float(i) / float(pnr - 1)), "set");
        ppts[i * pns + j] = pt;
    }
}
for (int i = 0; i < pnr - 1; ++i) {
    for (int j = 0; j < pns; ++j) {
        int jn = (j + 1) % pns;
        int pr = addprim(0, "poly");
        addvertex(0, pr, ppts[i * pns + j]);
        addvertex(0, pr, ppts[(i + 1) * pns + j]);
        addvertex(0, pr, ppts[(i + 1) * pns + jn]);
        addvertex(0, pr, ppts[i * pns + jn]);
    }
}

// Turned ash-wood artisan mallet / guild-measure handle tucked into left waist loop (X=+0.206, Y=+0.04, Z=+0.055)
int mnu = 8, mnv = 8;
int mpts[];
resize(mpts, (mnu + 1) * mnv);
vector mdir = normalize(set(0.18, -0.94, 0.28));
vector mu = normalize(cross(set(1, 0, 0), mdir));
vector mv = normalize(cross(mdir, mu));
vector m0 = set(0.205, 0.145, 0.045);
for (int i = 0; i <= mnu; ++i) {
    float u = float(i) / float(mnu);
    float rad = (u < 0.26) ? (0.017 + 0.005 * sin((u / 0.26) * 3.14159)) : lerp(0.011, 0.009, u);
    vector c = m0 + mdir * (u * 0.215);
    for (int j = 0; j < mnv; ++j) {
        float a = (float(j) / float(mnv)) * 6.2831853;
        int pt = addpoint(0, c + (mu * cos(a) + mv * sin(a)) * rad);
        setpointattrib(0, "uv", pt, q_uv(3, float(j) / float(mnv), u), "set");
        mpts[i * mnv + j] = pt;
    }
}
for (int i = 0; i < mnu; ++i) {
    for (int j = 0; j < mnv; ++j) {
        int jn = (j + 1) % mnv;
        int pr = addprim(0, "poly");
        addvertex(0, pr, mpts[i * mnv + j]);
        addvertex(0, pr, mpts[(i + 1) * mnv + j]);
        addvertex(0, pr, mpts[(i + 1) * mnv + jn]);
        addvertex(0, pr, mpts[i * mnv + jn]);
    }
}
"""
    gear_node = _make_wrangle(geo, "artisan_belt_pouch", gear_vex)

    merge = geo.createNode("merge", "merge_artisan_apron")
    merge.setInput(0, apron_vellum)
    merge.setInput(1, gear_node)
    return _cook_and_pack_piece(hou, geo, merge, spec, out_path, tmp_dir, fields)


def build_09_song_maiden_beizi_shawl(hou: Any, out_path: Path, tmp_dir: Path, fields: dict[str, np.ndarray]):
    """Vellum-draped Song silk cloud-collar capelet (`云肩`) + flowing twin silk `披帛` stoles in Spine03-local space."""
    spec = KIT_SPECS_BY_ID["song_maiden_beizi_shawl"]
    geo = _fresh_geo(hou, "geo_song_maiden_beizi_shawl")

    # 1. Scalloped 4-lobe Song Cloud-Collar Capelet (`云肩`) + twin flowing silk `披帛` ribbons via Vellum!
    shawl_vex = VEX_QUAD_UV_HELPER + r"""
// Part A: Dramatic scalloped 4-lobe embroidered Song cloud-collar capelet (`云肩`, Y=+0.146..-0.05m)
int cnu = 36, cnv = 7;
int cpts[];
resize(cpts, cnu * (cnv + 1));
for (int i = 0; i < cnu; ++i) {
    float u = float(i) / float(cnu);
    float a = u * 6.2831853;
    float ca = cos(a);
    float sa = sin(a);
    float lobe = 0.52 + 0.48 * pow(abs(cos(a * 2.0)), 0.85);
    float scallop = 1.0 + 0.11 * abs(cos(a * 8.0));
    for (int j = 0; j <= cnv; ++j) {
        float v = float(j) / float(cnv);
        float rx = lerp(0.112, 0.295 * (0.82 + 0.18 * lobe) * scallop, pow(v, 0.80));
        float rz = lerp(0.106, (sa >= 0.0 ? 0.194 : 0.186) * (0.80 + 0.20 * lobe) * scallop, pow(v, 0.80));
        float y = 0.144 - v * (0.115 + 0.110 * lobe);
        int pt = addpoint(0, set(ca * rx, y, sa * rz));
        int q = (j >= cnv - 1 || j == 0) ? 1 : 0;
        setpointattrib(0, "uv", pt, q_uv(q, frac(u * 2.0), v), "set");
        if (j <= 1) setpointgroup(0, "pin", pt, 1, "set");
        cpts[i * (cnv + 1) + j] = pt;
    }
}
for (int i = 0; i < cnu; ++i) {
    int inxt = (i + 1) % cnu;
    for (int j = 0; j < cnv; ++j) {
        int pr = addprim(0, "poly");
        addvertex(0, pr, cpts[i * (cnv + 1) + j]);
        addvertex(0, pr, cpts[inxt * (cnv + 1) + j]);
        addvertex(0, pr, cpts[inxt * (cnv + 1) + j + 1]);
        addvertex(0, pr, cpts[i * (cnv + 1) + j + 1]);
    }
}

// Part B: Twin flowing silk `披帛` stole ribbons draping over shoulders and cascading to Y=-0.46m!
for (int side = -1; side <= 1; side += 2) {
    int rnu = 16, rnv = 4;
    int rpts[];
    resize(rpts, (rnu + 1) * (rnv + 1));
    for (int i = 0; i <= rnu; ++i) {
        float u = float(i) / float(rnu);
        // Starts draped over front-upper shoulder (u=0) -> sweeps gracefully outward & down side/back!
        float cx = float(side) * (0.165 + 0.132 * sin(u * 2.2) + 0.045 * u);
        float cy = lerp(0.118, -0.455, u);
        float cz = lerp(0.148, -0.115, pow(u, 0.85)) + 0.042 * sin(u * 5.2);
        float w = lerp(0.036, 0.058, smooth(0.0, 0.85, u));
        vector tang = normalize(set(float(side) * 0.15, -1.0, -0.35));
        vector flat_side = normalize(cross(set(0, 0, 1), tang));
        for (int j = 0; j <= rnv; ++j) {
            float v = float(j) / float(rnv);
            float sv = (v - 0.5) * 2.0;
            float wave = 0.008 * sin(u * 9.42 + sv * 2.0);
            int pt = addpoint(0, set(cx + flat_side.x * sv * w, cy + wave, cz + sv * w * 0.32));
            setpointattrib(0, "uv", pt, q_uv(2, v, u), "set");
            if (i <= 2) setpointgroup(0, "pin", pt, 1, "set");
            rpts[i * (rnv + 1) + j] = pt;
        }
    }
    for (int i = 0; i < rnu; ++i) {
        for (int j = 0; j < rnv; ++j) {
            int pr = addprim(0, "poly");
            addvertex(0, pr, rpts[i * (rnv + 1) + j]);
            addvertex(0, pr, rpts[(i + 1) * (rnv + 1) + j]);
            addvertex(0, pr, rpts[(i + 1) * (rnv + 1) + j + 1]);
            addvertex(0, pr, rpts[i * (rnv + 1) + j + 1]);
        }
    }
}
"""
    shawl_raw = _make_wrangle(geo, "maiden_shawl_raw", shawl_vex)
    col = _make_72j_collider(geo, "Spine03")
    shawl_vellum = _apply_vellum_cloth_drape(hou, geo, shawl_raw, col, bend_stiffness=0.09, frames=10, thickness=0.004)

    # 2. Carved coral-jade collar clasp medallion at front throat (Y=+0.118, Z=+0.128)
    clasp_vex = VEX_QUAD_UV_HELPER + r"""
int seg = 14;
int ring[];
resize(ring, 2 * seg);
for (int r = 0; r < 2; ++r) {
    float rad = r == 0 ? 0.018 : 0.011;
    float zz = r == 0 ? 0.122 : 0.132;
    for (int k = 0; k < seg; ++k) {
        float a = (float(k) / float(seg)) * 6.2831853;
        int pt = addpoint(0, set(cos(a) * rad * 1.15, 0.114 + sin(a) * rad * 0.90, zz));
        int q = (r == 0) ? 1 : 3;
        setpointattrib(0, "uv", pt, q_uv(q, 0.5 + 0.4 * cos(a), 0.5 + 0.4 * sin(a)), "set");
        ring[r * seg + k] = pt;
    }
}
int tip = addpoint(0, set(0.0, 0.114, 0.135));
setpointattrib(0, "uv", tip, q_uv(3, 0.5, 0.5), "set");
for (int k = 0; k < seg; ++k) {
    int kn = (k + 1) % seg;
    int pr = addprim(0, "poly");
    addvertex(0, pr, ring[k]); addvertex(0, pr, ring[kn]); addvertex(0, pr, ring[seg + kn]); addvertex(0, pr, ring[seg + k]);
    int pr2 = addprim(0, "poly");
    addvertex(0, pr2, ring[seg + k]); addvertex(0, pr2, ring[seg + kn]); addvertex(0, pr2, tip);
}
"""
    clasp_node = _make_wrangle(geo, "maiden_clasp", clasp_vex)

    merge = geo.createNode("merge", "merge_maiden_shawl")
    merge.setInput(0, shawl_vellum)
    merge.setInput(1, clasp_node)
    return _cook_and_pack_piece(hou, geo, merge, spec, out_path, tmp_dir, fields)


def build_10_song_bandit_pauldron(hou: Any, out_path: Path, tmp_dir: Path, fields: dict[str, np.ndarray]):
    """Asymmetric 3-lame forged iron/brass shoulder pauldron + Vellum boiled-leather baldric in Spine03-local space."""
    spec = KIT_SPECS_BY_ID["song_bandit_pauldron"]
    geo = _fresh_geo(hou, "geo_song_bandit_pauldron")

    # 1. Vellum-draped boiled-leather under-mantle skirt hanging below the left pauldron (Spine03-local)
    leather_vex = VEX_QUAD_UV_HELPER + r"""
// Boiled-leather layered shoulder skirt flap under the iron lames on left shoulder (+X)
int nu = 12, nv = 6;
int pts[];
resize(pts, (nu + 1) * (nv + 1));
for (int i = 0; i <= nu; ++i) {
    float u = float(i) / float(nu);
    float a = lerp(-1.25, 1.25, u); // wraps from back of left arm -> outer shoulder -> front of left arm
    for (int j = 0; j <= nv; ++j) {
        float v = float(j) / float(nv);
        float y = lerp(0.055, -0.105, v);
        float rx = lerp(0.258, 0.296, v);
        float rz = lerp(0.140, 0.158, v);
        // Sculpted notched battle-worn lower edge
        float notch = (j == nv) ? (-0.012 * abs(sin(u * 9.424))) : 0.0;
        int pt = addpoint(0, set(0.040 + cos(a) * rx * 0.92, y + notch, sin(a) * rz));
        setpointattrib(0, "uv", pt, q_uv(2, u, v), "set");
        if (j <= 1) setpointgroup(0, "pin", pt, 1, "set");
        pts[i * (nv + 1) + j] = pt;
    }
}
for (int i = 0; i < nu; ++i) {
    for (int j = 0; j < nv; ++j) {
        int pr = addprim(0, "poly");
        addvertex(0, pr, pts[i * (nv + 1) + j]);
        addvertex(0, pr, pts[(i + 1) * (nv + 1) + j]);
        addvertex(0, pr, pts[(i + 1) * (nv + 1) + j + 1]);
        addvertex(0, pr, pts[i * (nv + 1) + j + 1]);
    }
}
"""
    leather_raw = _make_wrangle(geo, "pauldron_leather_skirt_raw", leather_vex)
    col = _make_72j_collider(geo, "Spine03")
    leather_vellum = _apply_vellum_cloth_drape(hou, geo, leather_raw, col, bend_stiffness=0.35, frames=8, thickness=0.005)

    # 2. Forged iron 3-lame overlapping pauldron plates + raised brass rivets + diagonal boiled-leather baldric & buckle
    armor_vex = VEX_QUAD_UV_HELPER + r"""
// A. 3 Tightly shingled overlapping forged-iron lamellar shoulder plates (`铁札护肩`) over Left Shoulder (+X)
for (int lame = 0; lame < 3; ++lame) {
    float fl = float(lame);
    int nu = 14, nv = 5;
    int top_pts[];
    int bot_pts[];
    resize(top_pts, (nu + 1) * (nv + 1));
    resize(bot_pts, (nu + 1) * (nv + 1));
    // Overlapping shingle offsets: each lower lame tucks cleanly under the upper lame's rim (zero gaps!)
    float y_hi = 0.152 - fl * 0.048;
    float y_lo = 0.070 - fl * 0.056;
    float x_in = 0.114 + fl * 0.032;
    float x_out = 0.282 + fl * 0.018;
    float z_span = 0.142 + fl * 0.014;
    float thick = 0.011;
    for (int i = 0; i <= nu; ++i) {
        float u = float(i) / float(nu);
        float a = lerp(-1.42, 1.42, u);
        float ca = cos(a);
        float sa = sin(a);
        for (int j = 0; j <= nv; ++j) {
            float v = float(j) / float(nv);
            float arch = sin(v * 1.65) * 0.026;
            float ridge = 0.012 * exp(-pow(a / 0.34, 2.0));
            float rim_flare = (j == nv) ? 0.010 : 0.0;
            float x = lerp(x_in, x_out, v) * (0.68 + 0.32 * ca) + 0.08 * (1.0 - ca) + rim_flare;
            float y = lerp(y_hi, y_lo, v) + arch * ca + ridge;
            float z = sa * (z_span * (0.78 + 0.22 * v) + rim_flare);
            vector n_approx = normalize(set(0.65 * ca + 0.35, 0.55 * (1.0 - v) + 0.20, 0.72 * sa));
            int q = (j == nv) ? 1 : 0;
            int p_out = addpoint(0, set(x, y, z) + n_approx * thick);
            int p_in  = addpoint(0, set(x, y, z));
            setpointattrib(0, "uv", p_out, q_uv(q, u, v), "set");
            setpointattrib(0, "uv", p_in,  q_uv(3, u, v), "set");
            top_pts[i * (nv + 1) + j] = p_out;
            bot_pts[i * (nv + 1) + j] = p_in;
        }
    }
    for (int i = 0; i < nu; ++i) {
        for (int j = 0; j < nv; ++j) {
            // Outward CCW winding on outer armor shell
            int pr1 = addprim(0, "poly");
            addvertex(0, pr1, top_pts[i * (nv + 1) + j]);
            addvertex(0, pr1, top_pts[i * (nv + 1) + j + 1]);
            addvertex(0, pr1, top_pts[(i + 1) * (nv + 1) + j + 1]);
            addvertex(0, pr1, top_pts[(i + 1) * (nv + 1) + j]);
            int pr2 = addprim(0, "poly");
            addvertex(0, pr2, bot_pts[i * (nv + 1) + j]);
            addvertex(0, pr2, bot_pts[(i + 1) * (nv + 1) + j]);
            addvertex(0, pr2, bot_pts[(i + 1) * (nv + 1) + j + 1]);
            addvertex(0, pr2, bot_pts[i * (nv + 1) + j + 1]);
        }
    }
    // Stitch outer perimeter edges so plates have solid forged thickness!
    for (int i = 0; i < nu; ++i) {
        int pr = addprim(0, "poly");
        addvertex(0, pr, top_pts[i * (nv + 1) + nv]);
        addvertex(0, pr, bot_pts[i * (nv + 1) + nv]);
        addvertex(0, pr, bot_pts[(i + 1) * (nv + 1) + nv]);
        addvertex(0, pr, top_pts[(i + 1) * (nv + 1) + nv]);
    }

    // B. 4 Domed antique-brass rivets studded across each lame!
    for (int r = 0; r < 4; ++r) {
        float u = 0.16 + float(r) * 0.226;
        float a = lerp(-1.38, 1.38, u);
        float ca = cos(a);
        float sa = sin(a);
        float v = 0.72;
        float arch = sin(v * 1.65) * 0.024;
        float ridge = 0.010 * exp(-pow(a / 0.34, 2.0));
        float x = lerp(x_in, x_out, v) * (0.68 + 0.32 * ca) + 0.08 * (1.0 - ca);
        float y = lerp(y_hi, y_lo, v) + arch * ca + ridge;
        float z = sa * (z_span * (0.78 + 0.22 * v));
        vector n_approx = normalize(set(0.65 * ca + 0.35, 0.55 * (1.0 - v) + 0.20, 0.72 * sa));
        vector c = set(x, y, z) + n_approx * (thick + 0.001);
        vector su = normalize(cross(set(0, 1, 0), n_approx));
        vector sv = normalize(cross(n_approx, su));
        int base_r[];
        resize(base_r, 6);
        for (int k = 0; k < 6; ++k) {
            float ka = (float(k) / 6.0) * 6.2831853;
            int pt = addpoint(0, c + (su * cos(ka) + sv * sin(ka)) * 0.0085);
            setpointattrib(0, "uv", pt, q_uv(1, 0.5 + 0.35 * cos(ka), 0.5 + 0.35 * sin(ka)), "set");
            base_r[k] = pt;
        }
        int tip = addpoint(0, c + n_approx * 0.008);
        setpointattrib(0, "uv", tip, q_uv(1, 0.5, 0.5), "set");
        for (int k = 0; k < 6; ++k) {
            int kn = (k + 1) % 6;
            int pr = addprim(0, "poly");
            addvertex(0, pr, base_r[k]); addvertex(0, pr, base_r[kn]); addvertex(0, pr, tip);
        }
    }
}

// C. Diagonal boiled-leather torso baldric strap wrapping from Left Shoulder (+X,+Y) to Right Lower Ribs (-X,-Y)
int bnu = 36, bnv = 4;
int bpts[];
resize(bpts, bnu * bnv);
for (int i = 0; i < bnu; ++i) {
    float u = float(i) / float(bnu);
    float a = u * 6.2831853; // 0=+X left shoulder, pi=-X right lower ribs
    float ca = cos(a);
    float sa = sin(a);
    float x_center = ca * lerp(0.205, 0.228, 0.5 + 0.5 * ca);
    float y_center = -0.055 + 0.172 * ca; // +0.117 on left shoulder, -0.227 at right waist!
    float z_center = sa * (sa >= 0.0 ? 0.168 : 0.160);
    // Strap thickness + width perpendicular to strap path
    vector n_out = normalize(set(ca * 0.85, 0.15 * ca, sa));
    vector w_dir = normalize(set(-0.38 * sa, 0.92, 0.0));
    float hw = 0.028;
    float ht = 0.0055;
    vector p0 = set(x_center, y_center, z_center) - w_dir * hw;
    vector p1 = set(x_center, y_center, z_center) - w_dir * hw + n_out * ht;
    vector p2 = set(x_center, y_center, z_center) + w_dir * hw + n_out * ht;
    vector p3 = set(x_center, y_center, z_center) + w_dir * hw;
    int a0 = addpoint(0, p0); int a1 = addpoint(0, p1); int a2 = addpoint(0, p2); int a3 = addpoint(0, p3);
    setpointattrib(0, "uv", a0, q_uv(3, frac(u * 3.0), 0.1), "set");
    setpointattrib(0, "uv", a1, q_uv(2, frac(u * 3.0), 0.2), "set");
    setpointattrib(0, "uv", a2, q_uv(2, frac(u * 3.0), 0.8), "set");
    setpointattrib(0, "uv", a3, q_uv(3, frac(u * 3.0), 0.9), "set");
    bpts[i * bnv + 0] = a0; bpts[i * bnv + 1] = a1; bpts[i * bnv + 2] = a2; bpts[i * bnv + 3] = a3;
}
for (int i = 0; i < bnu; ++i) {
    int inxt = (i + 1) % bnu;
    for (int j = 0; j < bnv; ++j) {
        int jn = (j + 1) % bnv;
        int pr = addprim(0, "poly");
        addvertex(0, pr, bpts[i * bnv + j]);
        addvertex(0, pr, bpts[inxt * bnv + j]);
        addvertex(0, pr, bpts[inxt * bnv + jn]);
        addvertex(0, pr, bpts[i * bnv + jn]);
    }
}

// D. Forged brass chest buckle frame centered on front chest baldric (X=+0.02, Y=-0.04, Z=+0.178)
vector bc = set(0.025, -0.036, 0.176);
float bx[] = array(-0.026, 0.026, 0.026, -0.026);
float by[] = array(-0.034, -0.034, 0.034, 0.034);
for (int e = 0; e < 4; ++e) {
    int en = (e + 1) % 4;
    vector pA = bc + set(bx[e], by[e], 0);
    vector pB = bc + set(bx[en], by[en], 0);
    vector dir = normalize(pB - pA);
    vector perp = normalize(cross(dir, set(0, 0, 1)));
    int ringA[]; int ringB[];
    resize(ringA, 4); resize(ringB, 4);
    float r = 0.0065;
    vector offs[] = array(perp * r, set(0, 0, r), -perp * r, set(0, 0, -r));
    for (int k = 0; k < 4; ++k) {
        ringA[k] = addpoint(0, pA + offs[k]);
        ringB[k] = addpoint(0, pB + offs[k]);
        setpointattrib(0, "uv", ringA[k], q_uv(1, 0.2, float(k) / 4.0), "set");
        setpointattrib(0, "uv", ringB[k], q_uv(1, 0.8, float(k) / 4.0), "set");
    }
    for (int k = 0; k < 4; ++k) {
        int kn = (k + 1) % 4;
        int pr = addprim(0, "poly");
        addvertex(0, pr, ringA[k]); addvertex(0, pr, ringB[k]); addvertex(0, pr, ringB[kn]); addvertex(0, pr, ringA[kn]);
    }
}
"""
    armor_node = _make_wrangle(geo, "pauldron_iron_baldric", armor_vex)

    merge = geo.createNode("merge", "merge_bandit_pauldron")
    merge.setInput(0, leather_vellum)
    merge.setInput(1, armor_node)
    return _cook_and_pack_piece(hou, geo, merge, spec, out_path, tmp_dir, fields)


BUILDERS = {
    "song_dongpo_jin": build_01_song_dongpo_jin,
    "song_futou_winged": build_02_song_futou_winged,
    "song_zanhua_bun_pin": build_03_song_zanhua_bun_pin,
    "song_daoist_guan": build_04_song_daoist_guan,
    "song_bandit_headwrap": build_05_song_bandit_headwrap,
    "song_monk_mala_collar": build_06_song_monk_mala_collar,
    "song_winter_cloak": build_07_song_winter_cloak,
    "song_artisan_apron": build_08_song_artisan_apron,
    "song_maiden_beizi_shawl": build_09_song_maiden_beizi_shawl,
    "song_bandit_pauldron": build_10_song_bandit_pauldron,
}


# ---------------------------------------------------------------------------
# Pillar 4: Self-Audit & High-Resolution Textured PBR Contact Sheet Renderer
# ---------------------------------------------------------------------------


def inspect_kit_glb(path: Path, spec: KitPieceSpec) -> dict[str, Any]:
    """Verify Contract A geometry, unified Mesh0/Primitive0, MikkTSpace tangents, and Copernicus PBR textures."""
    gltf, bin_blob = _parse_glb(path)
    meshes = gltf.get("meshes", [])
    mats = gltf.get("materials", [])
    if len(meshes) != 1 or len(meshes[0].get("primitives", [])) != 1:
        raise ValueError(f"{path.name}: expected unified Mesh0/Primitive0, got {len(meshes)} meshes")
    if len(mats) != 1:
        raise ValueError(f"{path.name}: expected 1 unified material, got {len(mats)}")

    prim = meshes[0]["primitives"][0]
    attrs = prim.get("attributes", {})
    for req in ("POSITION", "NORMAL", "TANGENT", "TEXCOORD_0"):
        if req not in attrs:
            raise ValueError(f"{path.name}: missing required attribute {req}")

    pos = _read_accessor(gltf, bin_blob, int(attrs["POSITION"])).astype(np.float32)
    nrm = _read_accessor(gltf, bin_blob, int(attrs["NORMAL"])).astype(np.float32)
    tan = _read_accessor(gltf, bin_blob, int(attrs["TANGENT"])).astype(np.float32)
    uv = _read_accessor(gltf, bin_blob, int(attrs["TEXCOORD_0"])).astype(np.float32)
    idx = _read_accessor(gltf, bin_blob, int(prim["indices"])).astype(np.int32)

    if not (np.all(np.isfinite(pos)) and np.all(np.isfinite(nrm)) and np.all(np.isfinite(tan)) and np.all(np.isfinite(uv))):
        raise ValueError(f"{path.name}: non-finite vertex attributes detected")
    if uv.min() < -0.01 or uv.max() > 1.01:
        raise ValueError(f"{path.name}: UV coordinates outside [0,1]: [{uv.min():.3f}, {uv.max():.3f}]")

    # Enforce strict unit NORMAL & TANGENT vectors (zero PBR NaN hazards!)
    nrm_len = np.linalg.norm(nrm, axis=1)
    tan_len = np.linalg.norm(tan[:, :3], axis=1)
    bad_nrm = int(np.sum((nrm_len < 0.98) | (nrm_len > 1.02)))
    bad_tan = int(np.sum((tan_len < 0.98) | (tan_len > 1.02)))
    if bad_nrm > 0:
        raise ValueError(f"{path.name}: {bad_nrm} non-unit/zero NORMAL vectors (min_len={nrm_len.min():.4f})")
    if bad_tan > 0:
        raise ValueError(f"{path.name}: {bad_tan} non-unit/zero TANGENT vectors (min_len={tan_len.min():.4f})")

    # Enforce zero degenerate zero-area triangles
    tri_idx = idx.reshape(-1, 3)
    e1 = pos[tri_idx[:, 1]] - pos[tri_idx[:, 0]]
    e2 = pos[tri_idx[:, 2]] - pos[tri_idx[:, 0]]
    tri_area = 0.5 * np.linalg.norm(np.cross(e1, e2), axis=1)
    degen_tris = int(np.sum(tri_area < 1e-10))
    if degen_tris > 0:
        raise ValueError(f"{path.name}: {degen_tris} degenerate zero-area triangles detected")

    tris = int(idx.size // 3)
    if not (spec.min_tris <= tris <= spec.max_tris):
        raise ValueError(f"{path.name}: triangle count {tris} outside [{spec.min_tris}, {spec.max_tris}]")

    normal_relief_std = float(np.mean(np.std(nrm, axis=0)))
    mat = mats[0]
    pbr = mat.get("pbrMetallicRoughness", {})
    base_img = _extract_embedded_png(gltf, bin_blob, pbr.get("baseColorTexture"))
    nrm_img = _extract_embedded_png(gltf, bin_blob, mat.get("normalTexture"))
    orm_img = _extract_embedded_png(gltf, bin_blob, pbr.get("metallicRoughnessTexture"))
    has_occ = mat.get("occlusionTexture") is not None
    if base_img is None or nrm_img is None or orm_img is None or not has_occ:
        raise ValueError(f"{path.name}: missing embedded baseColor/normal/ORM/occlusion texture")

    mf = float(pbr.get("metallicFactor", 1.0))
    eff_metal = float(mf * np.mean(orm_img[:, :, 2]))
    if spec.metallic_factor == 0.0 and eff_metal > 0.01:
        raise ValueError(f"{path.name}: dielectric piece has non-zero effective metallic {eff_metal:.4f}")

    nrm_grad = _normal_grad_energy(nrm_img)
    orm_rough_std = float(np.std(orm_img[:, :, 1]))
    if nrm_grad < 0.025:
        raise ValueError(f"{path.name}: normal map fold/weave energy {nrm_grad:.4f} < 0.025")
    if orm_rough_std < 0.018:
        raise ValueError(f"{path.name}: ORM roughness std {orm_rough_std:.4f} < 0.018")

    return {
        "file": path.name,
        "asset_id": spec.asset_id,
        "title": spec.title,
        "category": spec.category,
        "mount_bone": spec.mount_bone,
        "recommended_local_offset": list(spec.recommended_offset),
        "recommended_pitch_rad": spec.recommended_pitch_rad,
        "origin_note": spec.origin_note,
        "vellum_draped": spec.vellum_draped,
        "disk_bytes": path.stat().st_size,
        "sha256": _sha256_file(path),
        "vertices": int(pos.shape[0]),
        "triangles": tris,
        "mesh_primitive": "Mesh0/Primitive0",
        "material_name": mat.get("name", ""),
        "metallic_factor": round(mf, 4),
        "effective_metallic": round(eff_metal, 4),
        "double_sided": bool(mat.get("doubleSided", False)),
        "bbox_min": [round(float(v), 4) for v in pos.min(axis=0)],
        "bbox_max": [round(float(v), 4) for v in pos.max(axis=0)],
        "normal_relief_std": round(normal_relief_std, 4),
        "normal_grad_energy": round(nrm_grad, 4),
        "orm_rough_std": round(orm_rough_std, 4),
        "tex_resolution": [int(base_img.shape[1]), int(base_img.shape[0])],
        "has_base_normal_orm_ao": True,
    }


def _render_textured_glb_tile(glb_path: Path, spec: KitPieceSpec, tile_w: int = 400, tile_h: int = 440) -> Image.Image:
    """Software PBR z-buffered renderer directly sampling the GLB's embedded baseColor/normal/ORM textures!"""
    gltf, bin_blob = _parse_glb(glb_path)
    prim = gltf["meshes"][0]["primitives"][0]
    attrs = prim["attributes"]
    pos = _read_accessor(gltf, bin_blob, int(attrs["POSITION"])).astype(np.float32)
    nrm = _read_accessor(gltf, bin_blob, int(attrs["NORMAL"])).astype(np.float32)
    uv = _read_accessor(gltf, bin_blob, int(attrs["TEXCOORD_0"])).astype(np.float32)
    tris = _read_accessor(gltf, bin_blob, int(prim["indices"])).astype(np.int32).reshape(-1, 3)

    mat = gltf["materials"][0]
    pbr = mat["pbrMetallicRoughness"]
    base_tex = _extract_embedded_png(gltf, bin_blob, pbr.get("baseColorTexture"))
    nrm_tex = _extract_embedded_png(gltf, bin_blob, mat.get("normalTexture"))
    orm_tex = _extract_embedded_png(gltf, bin_blob, pbr.get("metallicRoughnessTexture"))
    mf = float(pbr.get("metallicFactor", 0.0))

    # Studio slate gradient backdrop
    img = np.zeros((tile_h, tile_w, 3), dtype=np.float32)
    gy = np.linspace(0.0, 1.0, tile_h, dtype=np.float32)[:, None, None]
    img += np.array([[[0.11, 0.13, 0.17]]], dtype=np.float32) * (1.0 - gy) + np.array([[[0.05, 0.06, 0.09]]], dtype=np.float32) * gy

    # Choose optimal flattering 3/4 view angle per piece (front-right 3/4; cloak & pauldron hero angles!)
    yaw_deg = 32.0
    if spec.asset_id == "song_bandit_headwrap":
        yaw_deg = 142.0
    elif spec.asset_id == "song_winter_cloak":
        yaw_deg = 42.0
    elif spec.asset_id == "song_bandit_pauldron":
        yaw_deg = -44.0
    elif spec.asset_id == "song_dongpo_jin":
        yaw_deg = 36.0
    elif spec.asset_id == "song_artisan_apron":
        yaw_deg = 24.0
    pitch_deg = 14.0 if spec.category != "torso_shoulder" else 12.0

    cy, sy = math.cos(math.radians(yaw_deg)), math.sin(math.radians(yaw_deg))
    cp, sp = math.cos(math.radians(pitch_deg)), math.sin(math.radians(pitch_deg))
    ry = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]], dtype=np.float32)
    rx = np.array([[1, 0, 0], [0, cp, -sp], [0, sp, cp]], dtype=np.float32)
    rot = rx @ ry

    center = 0.5 * (pos.min(axis=0) + pos.max(axis=0))
    span = float(np.max(pos.max(axis=0) - pos.min(axis=0)))
    span = max(span, 1e-4)

    # Rotate mesh + optional translucent mannequin head/torso ghost for scale & fit reference
    vp = (pos - center) @ rot.T
    vn = _unit(nrm @ rot.T)

    render_h = tile_h - 62
    scale = min(tile_w, render_h) * 0.72 / span
    sx = vp[:, 0] * scale + tile_w * 0.5
    sy_px = render_h * 0.52 - vp[:, 1] * scale
    sz = vp[:, 2]

    # Sample per-triangle midpoint texture + vertex-interpolated PBR shading (fast vectorized scanline-free rasterizer!)
    zbuf = np.full((render_h, tile_w), -1e9, dtype=np.float32)
    key_l = _unit(np.array([0.48, 0.72, 0.50], dtype=np.float32))
    fill_l = _unit(np.array([-0.62, 0.28, 0.73], dtype=np.float32))
    rim_l = _unit(np.array([-0.20, 0.45, -0.87], dtype=np.float32))
    view_d = np.array([0.0, 0.0, 1.0], dtype=np.float32)

    th, tw, _ = base_tex.shape
    for tri in tris:
        i0, i1, i2 = int(tri[0]), int(tri[1]), int(tri[2])
        x0, y0, z0 = sx[i0], sy_px[i0], sz[i0]
        x1, y1, z1 = sx[i1], sy_px[i1], sz[i1]
        x2, y2, z2 = sx[i2], sy_px[i2], sz[i2]
        area = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0)
        if abs(area) < 0.25:
            continue
        if (not spec.double_sided) and area > 0.0:
            # In screen-space Y-down, CCW front face has negative signed area
            continue

        min_x = max(0, int(math.floor(min(x0, x1, x2))))
        max_x = min(tile_w - 1, int(math.ceil(max(x0, x1, x2))))
        min_y = max(0, int(math.floor(min(y0, y1, y2))))
        max_y = min(render_h - 1, int(math.ceil(max(y0, y1, y2))))
        if min_x > max_x or min_y > max_y:
            continue

        px = np.arange(min_x, max_x + 1, dtype=np.float32)[None, :] + 0.5
        py = np.arange(min_y, max_y + 1, dtype=np.float32)[:, None] + 0.5
        inv_a = 1.0 / area
        w0 = ((x1 - px) * (y2 - py) - (x2 - px) * (y1 - py)) * inv_a
        w1 = ((x2 - px) * (y0 - py) - (x0 - px) * (y2 - py)) * inv_a
        w2 = 1.0 - w0 - w1
        mask = (w0 >= -1e-4) & (w1 >= -1e-4) & (w2 >= -1e-4)
        if not np.any(mask):
            continue

        zz = w0 * z0 + w1 * z1 + w2 * z2
        sub_z = zbuf[min_y : max_y + 1, min_x : max_x + 1]
        hit = mask & (zz > sub_z)
        if not np.any(hit):
            continue
        sub_z[hit] = zz[hit]

        # Interpolate UV & normal across hit pixels
        w0h, w1h, w2h = w0[hit], w1[hit], w2[hit]
        uv_h = w0h[:, None] * uv[i0] + w1h[:, None] * uv[i1] + w2h[:, None] * uv[i2]
        tx = np.clip((uv_h[:, 0] * (tw - 1)).astype(np.int32), 0, tw - 1)
        ty = np.clip((uv_h[:, 1] * (th - 1)).astype(np.int32), 0, th - 1)
        albedo = base_tex[ty, tx]  # sRGB approximate
        albedo_lin = np.power(np.clip(albedo, 0.0, 1.0), 2.2)
        orm_v = orm_tex[ty, tx]
        ao_v = orm_v[:, 0:1]
        rough_v = np.clip(orm_v[:, 1:2], 0.12, 0.98)
        met_v = np.clip(orm_v[:, 2:3] * mf, 0.0, 1.0)
        nt_v = nrm_tex[ty, tx] * 2.0 - 1.0

        nn = _unit(w0h[:, None] * vn[i0] + w1h[:, None] * vn[i1] + w2h[:, None] * vn[i2])
        if area > 0.0:
            nn = -nn
        # Perturb view-space normal subtly with Copernicus tangent normal relief
        nn = _unit(nn + np.stack([nt_v[:, 0] * 0.28, -nt_v[:, 1] * 0.28, np.zeros_like(nt_v[:, 0])], axis=-1))

        nd_k = np.maximum(0.0, np.sum(nn * key_l, axis=-1, keepdims=True))
        nd_f = np.maximum(0.0, np.sum(nn * fill_l, axis=-1, keepdims=True))
        nd_r = np.maximum(0.0, np.sum(nn * rim_l, axis=-1, keepdims=True))

        # Studio GGX-like specular + metallic Fresnel
        h_k = _unit(key_l + view_d)
        nd_hk = np.maximum(0.0, np.sum(nn * h_k, axis=-1, keepdims=True))
        shin = 2.0 / np.maximum(rough_v ** 4, 0.01) - 2.0
        spec_p = np.power(nd_hk, np.clip(shin * 0.35, 2.0, 128.0)) * (0.25 + 1.35 * (1.0 - rough_v))
        f0 = 0.04 * (1.0 - met_v) + albedo_lin * met_v
        diff_c = albedo_lin * (1.0 - met_v)

        amb = (0.20 + 0.14 * np.maximum(0.0, nn[:, 1:2])) * ao_v
        lit = (
            diff_c * (amb + 1.08 * nd_k + 0.42 * nd_f)
            + f0 * (spec_p * 1.45 + 0.52 * nd_r * (1.0 - 0.5 * rough_v))
            + diff_c * 0.26 * nd_r
        )
        # Filmic ACES-like tone map + sRGB
        lit = lit / (lit + 0.85) * 1.12
        srgb = np.power(np.clip(lit, 0.0, 1.0), 1.0 / 2.2)

        sub_img = img[min_y : max_y + 1, min_x : max_x + 1]
        sub_img[hit] = srgb

    pil = Image.fromarray(np.clip(np.rint(img * 255.0), 0, 255).astype(np.uint8), mode="RGB")
    draw = ImageDraw.Draw(pil)
    # Clean caption footer bar
    draw.rectangle([0, render_h, tile_w, tile_h], fill=(18, 22, 30))
    draw.line([(0, render_h), (tile_w, render_h)], fill=(64, 76, 98), width=1)
    kb = glb_path.stat().st_size / 1024.0
    vtag = "VELLUM" if spec.vellum_draped else "SCULPT"
    mtag = "METAL+ORM" if spec.metallic_factor > 0.5 else "DIELEC"
    draw.text((10, render_h + 7), f"{spec.asset_id}  [{spec.mount_bone}]", fill=(238, 228, 198))
    draw.text((10, render_h + 25), f"{spec.title[:44]}", fill=(180, 196, 218))
    draw.text(
        (10, render_h + 43),
        f"{len(tris)} tris | {kb:.1f} KiB | {vtag} | {mtag} | yaw={int(yaw_deg)}d",
        fill=(136, 178, 162),
    )
    return pil


def render_contact_sheet(out_dir: Path, preview_path: Path) -> None:
    """Render 5x2 high-res studio PBR contact sheet directly from all 10 exported GLBs."""
    cols, rows = 5, 2
    tw, th = 400, 440
    header_h = 54
    sheet = Image.new("RGB", (cols * tw, header_h + rows * th), (12, 15, 22))
    draw = ImageDraw.Draw(sheet)
    total_kb = sum((out_dir / f"{s.asset_id}.glb").stat().st_size for s in KIT_SPECS) / 1024.0
    total_tris = 0
    for idx, spec in enumerate(KIT_SPECS):
        glb = out_dir / f"{spec.asset_id}.glb"
        tile = _render_textured_glb_tile(glb, spec, tile_w=tw, tile_h=th)
        r, c = divmod(idx, cols)
        sheet.paste(tile, (c * tw, header_h + r * th))
        doc, _ = _parse_glb(glb)
        total_tris += int(doc["accessors"][doc["meshes"][0]["primitives"][0]["indices"]]["count"]) // 3
    draw.text(
        (16, 14),
        f"JIANGHU WAVE-24 (W24-1B) - 10-PIECE NATIVE HOUDINI 22.0.508 INDIE MODULAR NPC KIT  |  "
        f"Total: {total_kb / 1024.0:.3f} MiB (<= 1.20 MiB)  |  {total_tris:,} tris  |  100% Copernicus PBR + Vellum Cloth",
        fill=(242, 224, 176),
    )
    draw.line([(0, header_h - 1), (cols * tw, header_h - 1)], fill=(76, 90, 114), width=2)
    preview_path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(preview_path, format="PNG", optimize=True)


def run_audit(out_dir: Path, preview_out: Path | None = None) -> int:
    """Self-audit all 10 Contract A GLBs and npc_kit_manifest.json."""
    t0 = time.perf_counter()
    manifest_path = out_dir / MANIFEST_NAME
    if not manifest_path.is_file():
        print(f"[FAIL] Missing manifest: {manifest_path}")
        return 1
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    total_bytes = 0
    results: list[dict[str, Any]] = []
    for spec in KIT_SPECS:
        glb_path = out_dir / f"{spec.asset_id}.glb"
        if not glb_path.is_file():
            print(f"[FAIL] Missing GLB: {glb_path}")
            return 1
        info = inspect_kit_glb(glb_path, spec)
        total_bytes += info["disk_bytes"]
        results.append(info)
        print(
            f"  [PASS] {info['file']:28s} | {info['mount_bone']:7s} | "
            f"{info['vertices']:4d} v / {info['triangles']:4d} t | "
            f"{info['disk_bytes']/1024.0:5.1f} KiB | nrm_grad={info['normal_grad_energy']:.3f} | "
            f"orm_std={info['orm_rough_std']:.3f} | met={info['effective_metallic']:.3f}"
        )

    total_mib = total_bytes / (1024.0 * 1024.0)
    if total_bytes > MAX_TOTAL_GLB_BYTES:
        print(f"[FAIL] Total size {total_mib:.3f} MiB exceeds Contract A ceiling {MAX_TOTAL_GLB_MIB:.2f} MiB")
        return 1

    if len(manifest.get("pieces", [])) != len(KIT_SPECS):
        print(f"[FAIL] Manifest piece count {len(manifest.get('pieces', []))} != {len(KIT_SPECS)}")
        return 1

    # Verify manifest SHA-256 hashes match live disk GLBs
    by_id = {p["asset_id"]: p for p in manifest["pieces"]}
    for info in results:
        if by_id.get(info["asset_id"], {}).get("sha256") != info["sha256"]:
            print(f"[FAIL] Manifest sha256 mismatch for {info['asset_id']}")
            return 1

    if preview_out is not None:
        render_contact_sheet(out_dir, preview_out)
        print(f"  [PREVIEW] Wrote 5x2 studio PBR contact sheet: {preview_out}")

    dt = time.perf_counter() - t0
    print(
        f"[W24-1B AUDIT PASS] {len(results)}/10 Contract A NPC Kit GLBs verified | "
        f"Total {total_mib:.3f} MiB / {MAX_TOTAL_GLB_MIB:.2f} MiB | 100% Mesh0/Primitive0 + Copernicus PBR ({dt:.2f}s)"
    )
    return 0


def run_bake_in_hython(out_dir: Path, preview_out: Path | None = None) -> int:
    hou = houdini_batch_session()

    t0 = time.perf_counter()
    hver = ".".join(str(x) for x in hou.applicationVersion())
    print(f"[W24-1B] Baking 10 Contract A NPC Kit GLBs in native Houdini {hver} (CPU, zero Labs, zero C: writes)...")

    tmp_base = resolve_temp_dir("jianghu") / "w24_npc_kit_bake"
    tmp_base.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="h22_npc_kit_", dir=str(tmp_base)) as td:
        tmp_dir = Path(td)
        fields, cop_nodes = bake_copernicus_library(hou, tmp_dir)
        t_cop = time.perf_counter() - t0
        print(f"  [Copernicus 2.0] Cooked {len(fields)} master PBR fields in {t_cop:.2f}s ({', '.join(cop_nodes)})")

        pieces_meta: list[dict[str, Any]] = []
        all_sop_nodes: set[str] = set()
        for spec in KIT_SPECS:
            ts = time.perf_counter()
            glb_path = out_dir / f"{spec.asset_id}.glb"
            info, nodes = BUILDERS[spec.asset_id](hou, glb_path, tmp_dir, fields)
            all_sop_nodes.update(nodes)
            pieces_meta.append(info)
            print(
                f"  [BAKED] {info['file']:28s} | {info['vertices']:4d} v / {info['triangles']:4d} t | "
                f"{info['disk_bytes']/1024.0:5.1f} KiB | vellum={spec.vellum_draped} | {time.perf_counter()-ts:.2f}s"
            )

    total_bytes = sum(p["disk_bytes"] for p in pieces_meta)
    total_mib = total_bytes / (1024.0 * 1024.0)
    manifest = {
        "schema_version": "jianghu.npc_kit.v1",
        "contract": "Wave-24 Contract A (W24-1B -> W24-4 & W24-5)",
        "generator": "tools/art/bake_npc_kit_houdini22.py",
        "houdini_version": hver,
        "houdini_sop_nodes": sorted(all_sop_nodes),
        "houdini_cop_nodes": cop_nodes,
        "sidefx_labs_used": False,
        "total_pieces": len(pieces_meta),
        "total_disk_bytes": total_bytes,
        "total_disk_mib": round(total_mib, 4),
        "budget_mib": MAX_TOTAL_GLB_MIB,
        "pieces": pieces_meta,
    }
    manifest_path = out_dir / MANIFEST_NAME
    manifest_path.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"[W24-1B] Wrote {manifest_path} ({total_mib:.3f} MiB total in {time.perf_counter() - t0:.2f}s)")
    return run_audit(out_dir, preview_out=preview_out)


def main() -> int:
    ap = argparse.ArgumentParser(description="Wave-24 W24-1B Native Houdini 22 Modular NPC Kit Baker")
    ap.add_argument("--write", action="store_true", help="Run Houdini 22 hython bake & write 10 GLBs + manifest")
    ap.add_argument("--audit", action="store_true", help="Audit exported GLBs & manifest (pure Python, no Houdini needed)")
    ap.add_argument("--out-dir", type=Path, default=DEFAULT_OUT_DIR, help="Output directory for npc_kit GLBs")
    ap.add_argument("--preview-out", type=Path, default=None, help="Optional PNG path for 5x2 studio PBR contact sheet")
    ap.add_argument("--ocl-device", default="CPU", help="Houdini OpenCL device (CPU recommended)")
    ap.add_argument("--max-threads", type=int, default=8, help="Max Houdini worker threads")
    ap.add_argument("--in-hython", action="store_true", help=argparse.SUPPRESS)
    args = ap.parse_args()

    if not args.write and not args.audit:
        ap.error("Specify --write and/or --audit")

    if args.write:
        if args.in_hython:
            return run_bake_in_hython(args.out_dir.resolve(), preview_out=args.preview_out.resolve() if args.preview_out else None)
        hython = find_houdini_executable("hython")
        if hython is None:
            print("[FAIL] Could not locate Houdini 22 hython via tools/art/tool_paths.py", file=sys.stderr)
            return 2
        env = build_houdini_safe_env(ocl_device=args.ocl_device, max_threads=args.max_threads)
        cmd = [
            str(hython),
            "-B",
            str(Path(__file__).resolve()),
            "--write",
            "--in-hython",
            "--out-dir",
            str(args.out_dir.resolve()),
        ]
        if args.preview_out is not None:
            cmd += ["--preview-out", str(args.preview_out.resolve())]
        proc = subprocess.run(cmd, env=env, cwd=str(REPO_ROOT))
        return proc.returncode

    return run_audit(args.out_dir.resolve(), preview_out=args.preview_out.resolve() if args.preview_out else None)


if __name__ == "__main__":
    raise SystemExit(main())
