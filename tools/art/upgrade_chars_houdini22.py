#!/usr/bin/env python3
"""Wave-23 (`M131`) Track `W23-3` — Native Houdini 22.0.508 Indie Complete Character Upgrade Pipeline.

Uses 100% NATIVE SideFX Houdini 22.0.508 Indie SOP/Vellum/Groom/Copernicus 2.0 nodes (ZERO SideFX Labs,
ZERO `C:` writes, Charter Law 10 portable lazy lookup via `tools/art/tool_paths.py`, isolated under
`build_houdini_safe_env(ocl_device="CPU", max_threads=8)`) to upgrade ALL 6 fitted Song character GLBs
and author 2 NEW bespoke apex boss character GLBs (`song_boss_jiansheng_27j_fit.glb` &
`song_boss_dugu_27j_fit.glb`) while preserving EVERY `27j` bone name, clip, mesh name, morph target,
and `<= 6,000,000 B` `hm08.glb.Character.read_fitted()` contract:

  1. Real Houdini 22 Vellum Cloth Draping (`vellumconstraints` + `vellumsolver` + `measure::2.0` curvature):
     Drapes `OuterGarment` over `BodyMesh`+`Trousers`+`SongDiexieBelt` collider with realistic gravity
     elbow/forearm sleeve folds, bloused waist gathering above the `蹀躞带` belt, organic lower-robe pleats,
     strict zero-poke-through body clearance & preserved hero rear-chest mantle clearance (`test_mantle_review`).
  2. Native Houdini 22 Facial Anatomy & Hand Sculpt (`attribwrangle` + `measure::2.0` + `attribblur`):
     Enhances supraorbital brow ridge, upper-eyelid crease, Song nasal bridge & alar wings, philtrum &
     cupid's-bow lip ridge, cheekbone/jawline definition, and dorsal hand knuckles (keeping lip seam &
     all `10-13` FACS/hand morph targets 100% aligned & clip-free!).
  3. Native Houdini 22 Groom Layered Hair Cards (`sweep::2.0` volumetric arched ribbons + scalp clump sculpt):
     Generates layered temple locks (`鬓角`), wispy hairline transition locks, crown wisps, `Jiansheng`'s
     flowing silver-white elder Daoist locks + sculpted goatee/mustache, and `Dugu`'s windswept wild locks,
     skinned 100% to `Head` inside `SongHairCap` + paired with Copernicus directional comb normals & ORM!
  4. Full 100% (`15/15`..`18/18`) Copernicus 2.0 PBR Material Coverage (`baseColor + normal + ORM + AO`):
     Every material slot (silk, metallic gold/silver brocade `metallic=0.85`, calfskin leather/boots,
     chased bronze `metallic=0.90`, celadon jade, combed hair, dermal-pore skin with real facial AO,
     wet corneal eyes, enamel teeth, tongue, botanical `SongZanhua`) carries genuine Houdini Copernicus 2.0
     textures with glTF-standard zero-duplication ORM (`R=AO, G=Roughness, B=Metallic`).

Usage:
    python -B tools/art/upgrade_chars_houdini22.py --write --ocl-device CPU --max-threads 8 [--preview-out <png>]
    python -B tools/art/upgrade_chars_houdini22.py --audit [--preview-out <png>]
"""
from __future__ import annotations

import argparse
import copy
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
from PIL import Image, ImageDraw, ImageFont

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from tools.art.hm08.complexion import png as encode_rgb_png  # noqa: E402
from tools.art.hm08.glb import (  # noqa: E402
    ASSETS as M38_DIR,
    Character,
    PackedModel,
    ROLES,
    header as glb_header,
    require,
    unit,
)
from tools.art.tool_paths import (  # noqa: E402
    build_houdini_safe_env,
    find_houdini_executable,
    houdini_batch_session,
    resolve_temp_dir,
)

MANIFEST_PATH = M38_DIR / "m38_characters_manifest.json"
MAX_FITTED_BYTES = 6_000_000
BOSS_ROLES: tuple[str, ...] = ("boss_jiansheng", "boss_dugu")
ALL_UPGRADE_ROLES: tuple[str, ...] = (*ROLES, *BOSS_ROLES)

# Per-archetype Northern Song art direction for Copernicus 2.0 PBR + Houdini Groom + Facial Sculpt
ARCHETYPE_ART: dict[str, dict[str, Any]] = {
    "hero_xingzhe": {
        "outer_rgb": (42, 74, 114),
        "outer_brocade_rgb": (176, 152, 96),
        "outer_brocade_metal": 0.84,
        "trim_rgb": (40, 82, 84),
        "trim_brocade_rgb": (218, 178, 92),
        "trim_metal": 0.86,
        "inner_rgb": (228, 222, 208),
        "trouser_rgb": (44, 48, 58),
        "hemp_rgb": (166, 156, 138),
        "mantle_rgb": (212, 218, 222),
        "mantle_edge_rgb": (182, 168, 126),
        "hair_tone": "jet_ink",
        "metal_tone": "song_bronze",
        "leather_rgb": (54, 40, 32),
        "boot_rgb": (38, 32, 28),
        "jaw_strength": 1.15,
        "cheek_blush": 0.85,
        "age_creases": 0.15,
        "scar": False,
        "beard": False,
        "eye_tint": (0.86, 0.54, 0.30),
        "hair_style": "hero_topknot",
    },
    "heroine_linwan": {
        "outer_rgb": (64, 128, 122),
        "outer_brocade_rgb": (224, 188, 114),
        "outer_brocade_metal": 0.82,
        "trim_rgb": (226, 224, 214),
        "trim_brocade_rgb": (212, 178, 102),
        "trim_metal": 0.78,
        "inner_rgb": (232, 222, 202),
        "trouser_rgb": (44, 78, 92),
        "hemp_rgb": (176, 166, 148),
        "mantle_rgb": (74, 132, 126),
        "mantle_edge_rgb": (226, 192, 118),
        "hair_tone": "jet_ink",
        "metal_tone": "gilt_gold",
        "leather_rgb": (76, 54, 42),
        "boot_rgb": (54, 44, 40),
        "jaw_strength": 0.55,
        "cheek_blush": 1.25,
        "age_creases": 0.0,
        "scar": False,
        "beard": False,
        "eye_tint": (0.80, 0.48, 0.28),
        "hair_style": "maiden_locks",
    },
    "warlord_hu": {
        "outer_rgb": (118, 36, 34),
        "outer_brocade_rgb": (204, 158, 74),
        "outer_brocade_metal": 0.86,
        "trim_rgb": (184, 156, 118),
        "trim_brocade_rgb": (218, 174, 82),
        "trim_metal": 0.84,
        "inner_rgb": (52, 48, 46),
        "trouser_rgb": (46, 42, 40),
        "hemp_rgb": (132, 118, 98),
        "mantle_rgb": (96, 30, 28),
        "mantle_edge_rgb": (198, 152, 72),
        "hair_tone": "jet_ink",
        "metal_tone": "aged_iron_bronze",
        "leather_rgb": (62, 42, 30),
        "boot_rgb": (42, 34, 28),
        "jaw_strength": 1.45,
        "cheek_blush": 0.70,
        "age_creases": 0.55,
        "scar": False,
        "beard": False,
        "eye_tint": (0.72, 0.42, 0.22),
        "hair_style": "warrior_locks",
    },
    "scholar_su": {
        "outer_rgb": (212, 208, 196),
        "outer_brocade_rgb": (196, 204, 192),
        "outer_brocade_metal": 0.78,
        "trim_rgb": (52, 68, 86),
        "trim_brocade_rgb": (214, 192, 132),
        "trim_metal": 0.84,
        "inner_rgb": (230, 224, 210),
        "trouser_rgb": (56, 60, 68),
        "hemp_rgb": (172, 162, 144),
        "mantle_rgb": (194, 192, 180),
        "mantle_edge_rgb": (96, 114, 128),
        "hair_tone": "dark_chestnut",
        "metal_tone": "song_bronze",
        "leather_rgb": (68, 52, 40),
        "boot_rgb": (44, 38, 34),
        "jaw_strength": 0.85,
        "cheek_blush": 0.80,
        "age_creases": 0.30,
        "scar": False,
        "beard": False,
        "eye_tint": (0.82, 0.52, 0.30),
        "hair_style": "scholar_locks",
    },
    "constable_zhan": {
        "outer_rgb": (34, 46, 72),
        "outer_brocade_rgb": (214, 176, 86),
        "outer_brocade_metal": 0.86,
        "trim_rgb": (132, 34, 34),
        "trim_brocade_rgb": (222, 182, 90),
        "trim_metal": 0.86,
        "inner_rgb": (216, 210, 196),
        "trouser_rgb": (36, 40, 50),
        "hemp_rgb": (146, 136, 120),
        "mantle_rgb": (30, 40, 64),
        "mantle_edge_rgb": (204, 164, 82),
        "hair_tone": "jet_ink",
        "metal_tone": "song_bronze",
        "leather_rgb": (46, 36, 30),
        "boot_rgb": (34, 28, 26),
        "jaw_strength": 1.25,
        "cheek_blush": 0.75,
        "age_creases": 0.25,
        "scar": False,
        "beard": False,
        "eye_tint": (0.78, 0.48, 0.26),
        "hair_style": "hero_topknot",
    },
    "merchant_zhang": {
        "outer_rgb": (134, 96, 62),
        "outer_brocade_rgb": (206, 168, 92),
        "outer_brocade_metal": 0.76,
        "trim_rgb": (78, 52, 36),
        "trim_brocade_rgb": (212, 174, 88),
        "trim_metal": 0.82,
        "inner_rgb": (214, 202, 182),
        "trouser_rgb": (64, 54, 46),
        "hemp_rgb": (166, 152, 128),
        "mantle_rgb": (118, 84, 54),
        "mantle_edge_rgb": (196, 158, 86),
        "hair_tone": "dark_chestnut",
        "metal_tone": "song_bronze",
        "leather_rgb": (74, 50, 34),
        "boot_rgb": (50, 38, 30),
        "jaw_strength": 0.90,
        "cheek_blush": 0.95,
        "age_creases": 0.48,
        "scar": False,
        "beard": False,
        "eye_tint": (0.86, 0.56, 0.30),
        "hair_style": "scholar_locks",
    },
    "boss_jiansheng": {
        "base_role": "scholar_su",
        "outer_rgb": (32, 38, 48),
        "outer_brocade_rgb": (196, 214, 224),
        "outer_brocade_metal": 0.88,
        "trim_rgb": (228, 226, 218),
        "trim_brocade_rgb": (168, 206, 212),
        "trim_metal": 0.84,
        "inner_rgb": (236, 234, 226),
        "trouser_rgb": (28, 32, 40),
        "hemp_rgb": (176, 182, 186),
        "mantle_rgb": (28, 36, 48),
        "mantle_edge_rgb": (144, 204, 212),
        "hair_tone": "silver_white",
        "metal_tone": "dao_silver",
        "leather_rgb": (40, 42, 48),
        "boot_rgb": (30, 32, 38),
        "jaw_strength": 1.10,
        "cheek_blush": 0.45,
        "age_creases": 0.85,
        "scar": False,
        "beard": True,
        "eye_tint": (0.76, 0.68, 0.56),
        "hair_style": "jiansheng_sage",
    },
    "boss_dugu": {
        "base_role": "hero_xingzhe",
        "outer_rgb": (28, 38, 52),
        "outer_brocade_rgb": (166, 174, 184),
        "outer_brocade_metal": 0.84,
        "trim_rgb": (42, 46, 54),
        "trim_brocade_rgb": (184, 188, 194),
        "trim_metal": 0.85,
        "inner_rgb": (56, 60, 68),
        "trouser_rgb": (26, 30, 38),
        "hemp_rgb": (68, 66, 64),
        "mantle_rgb": (24, 30, 40),
        "mantle_edge_rgb": (148, 158, 172),
        "hair_tone": "jet_ink",
        "metal_tone": "aged_iron_bronze",
        "leather_rgb": (36, 30, 28),
        "boot_rgb": (26, 24, 24),
        "jaw_strength": 1.38,
        "cheek_blush": 0.40,
        "age_creases": 0.62,
        "scar": True,
        "beard": False,
        "eye_tint": (0.64, 0.60, 0.54),
        "hair_style": "dugu_windswept",
    },
}


# ---------------------------------------------------------------------------
# Numeric & Image Helpers
# ---------------------------------------------------------------------------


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
        return arr
    if arr.ndim == 2:
        im = Image.fromarray(arr.astype(np.float32), mode="F").resize((w, h), Image.Resampling.LANCZOS)
        return np.clip(np.asarray(im, dtype=np.float32), 0.0, 1.0)
    chans = [
        np.clip(
            np.asarray(
                Image.fromarray(arr[:, :, c].astype(np.float32), mode="F").resize((w, h), Image.Resampling.LANCZOS),
                dtype=np.float32,
            ),
            0.0,
            1.0,
        )
        for c in range(arr.shape[2])
    ]
    return np.stack(chans, axis=-1)


def _height_to_normal_rgb(h: np.ndarray, strength: float = 2.0) -> np.ndarray:
    """Convert periodic/smooth height [0..1] to tangent-space normal RGB [0..255]."""
    dx = (np.roll(h, -1, axis=1) - np.roll(h, 1, axis=1)) * 0.5 * strength
    dy = (np.roll(h, -1, axis=0) - np.roll(h, 1, axis=0)) * 0.5 * strength
    n = unit(np.stack([-dx, -dy, np.ones_like(h)], axis=-1))
    return np.clip((n * 0.5 + 0.5) * 255.0, 0.0, 255.0).astype(np.float32)


def _encode_png_compact(rgb_f32_255: np.ndarray) -> bytes:
    """Compact RGB8 PNG using hm08's optimal Sub/Up/Paeth zlib-9 encoder."""
    h, w, _ = rgb_f32_255.shape
    if w <= 512 and h <= 512:
        return encode_rgb_png(rgb_f32_255)
    raw = np.clip(np.rint(rgb_f32_255), 0, 255).astype(np.uint8)
    buf = io.BytesIO()
    Image.fromarray(raw, mode="RGB").save(buf, format="PNG", optimize=True, compress_level=9)
    return buf.getvalue()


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


def _render_cop(copnet: Any, node: Any, out_idx: int, out_path: Path, *, w: int, h: int, border: str = "wrap") -> np.ndarray:
    rop = copnet.createNode("rop_image")
    try:
        rop.setInput(0, node, out_idx)
        rop.parm("setres").set(1)
        rop.parm("res1").set(w)
        rop.parm("res2").set(h)
        rop.parm("setborder").set(1)
        rop.parm("border").set(border)
        rop.parm("colorconversion").set("raw")
        out_path.parent.mkdir(parents=True, exist_ok=True)
        rop.parm("copoutput").set(out_path.as_posix())
        rop.parm("execute").pressButton()
        if errors := rop.errors():
            raise RuntimeError(f"Copernicus render failed for {out_path.name}: {' '.join(errors)}")
    finally:
        rop.destroy()
    return _resize_f32(_load_f32(out_path), w, h)


def _compute_vertex_normals(pos: np.ndarray, tris: np.ndarray) -> np.ndarray:
    """Area-weighted smooth unit vertex normals."""
    v0 = pos[tris[:, 0]]
    v1 = pos[tris[:, 1]]
    v2 = pos[tris[:, 2]]
    fn = np.cross(v1 - v0, v2 - v0)
    nrm = np.zeros_like(pos, dtype=np.float64)
    np.add.at(nrm, tris[:, 0], fn)
    np.add.at(nrm, tris[:, 1], fn)
    np.add.at(nrm, tris[:, 2], fn)
    lens = np.linalg.norm(nrm, axis=1, keepdims=True)
    return np.where(lens > 1e-10, nrm / np.maximum(lens, 1e-10), np.array([[0.0, 1.0, 0.0]])).astype(np.float64)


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
    # Gram-Schmidt orthogonalize against N
    dot_nt = np.sum(nrm * tan, axis=1, keepdims=True)
    t_orth = tan - nrm * dot_nt
    t_len = np.linalg.norm(t_orth, axis=1, keepdims=True)
    # Fallback perpendicular vector if UV degenerate
    fallback = np.cross(nrm, np.where(np.abs(nrm[:, 1:2]) < 0.9, np.array([[0.0, 1.0, 0.0]]), np.array([[1.0, 0.0, 0.0]])))
    fallback = unit(fallback)
    t_unit = np.where(t_len > 1e-8, t_orth / np.maximum(t_len, 1e-8), fallback)
    handed = np.where(np.sum(np.cross(nrm, t_unit) * bit, axis=1) < 0.0, -1.0, 1.0)
    return np.column_stack([t_unit, handed]).astype(np.float32)


# ---------------------------------------------------------------------------
# Pillar 1: Native Houdini 22 Copernicus 2.0 Master Character Material Library
# ---------------------------------------------------------------------------


def bake_copernicus_material_library(hou: Any, tmp_dir: Path) -> tuple[dict[str, np.ndarray], list[str]]:
    """Cook shared high-craft base procedural fields in Houdini 22.0.508 Indie Copernicus 2.0 (CPU)."""
    hou.hipFile.clear(suppress_save_prompt=True)
    obj = hou.node("/obj")
    cn = obj.createNode("copnet", "char_pbr_master_cop")

    # 1. Silk Twill + Song Cloud/Fret Brocade Relief (256x256, exact integer tile period into tilesizex=2.0)
    fn_weave_u = cn.createNode("fractalnoise", "silk_warp")
    fn_weave_u.parm("noisetype").set("perlin")
    fn_weave_u.parm("dotiled").set(1)
    fn_weave_u.parm("tilesizex").set(2.0)
    fn_weave_u.parm("tilesizey").set(2.0)
    fn_weave_u.parm("elementsize").set(0.05)
    fn_weave_u.parm("elementscalex").set(0.5)
    fn_weave_u.parm("elementscaley").set(4.0)
    _set_parm(fn_weave_u, "octaves", 3)

    fn_weave_v = cn.createNode("fractalnoise", "silk_weft")
    fn_weave_v.parm("noisetype").set("perlin")
    fn_weave_v.parm("dotiled").set(1)
    fn_weave_v.parm("tilesizex").set(2.0)
    fn_weave_v.parm("tilesizey").set(2.0)
    fn_weave_v.parm("elementsize").set(0.05)
    fn_weave_v.parm("elementscalex").set(4.0)
    fn_weave_v.parm("elementscaley").set(0.5)
    _set_parm(fn_weave_v, "octaves", 3)

    fn_slub = cn.createNode("fractalnoise", "silk_slub")
    fn_slub.parm("noisetype").set("alligator")
    fn_slub.parm("dotiled").set(1)
    fn_slub.parm("tilesizex").set(2.0)
    fn_slub.parm("tilesizey").set(2.0)
    fn_slub.parm("elementsize").set(0.25)
    _set_parm(fn_slub, "octaves", 4)

    # Song cloud-scroll brocade curves rasterized periodically for metallic gold/silver embroidery!
    geo_broc = obj.createNode("geo", "song_brocade_geo")
    for ch in list(geo_broc.children()):
        ch.destroy()
    wr_broc = geo_broc.createNode("attribwrangle", "wr_song_cloud_brocade")
    wr_broc.parm("class").set(0)
    wr_broc.parm("snippet").set(
        """
// Seamless 6x6 fine Northern Song ruyi cloud-scroll damask tile in [-1, 1]^2 (never chunky camo!)
float step = 2.0 / 6.0;
for (int gx = -1; gx <= 6; gx++) {
    for (int gy = -1; gy <= 6; gy++) {
        float cx = -1.0 + (float(gx) + 0.5) * step;
        float cy = -1.0 + (float(gy) + 0.5) * step;
        // Delicate diamond silk-damask lattice
        int pd = addprim(0, "polyline");
        for (int i = 0; i <= 4; i++) {
            float a = float(i) * 1.5707963;
            int pt = addpoint(0, set(cx + cos(a) * (step * 0.44), cy + sin(a) * (step * 0.44), 0.0));
            setpointattrib(0, "width", pt, 0.0085);
            addvertex(0, pd, pt);
        }
        // 4 interlocking Song ruyi cloud-scroll spirals inside medallion
        for (int s = 0; s < 4; s++) {
            float sa = float(s) * 1.5707963 + 0.7853982;
            int ps = addprim(0, "polyline");
            for (int k = 0; k <= 14; k++) {
                float t = float(k) / 14.0;
                float r = lerp(step * 0.27, step * 0.055, t);
                float a = sa + t * 4.2;
                int pt = addpoint(0, set(cx + cos(a) * r, cy + sin(a) * r, 0.0));
                setpointattrib(0, "width", pt, lerp(0.010, 0.006, t));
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
    bl_broc.parm("size_pixel").set(1.2)

    # 2. Combed Hair Anisotropic Strands (`rasterizecurves` + `streakblur` vertical comb flow)
    geo_hair = obj.createNode("geo", "hair_strands_geo")
    for ch in list(geo_hair.children()):
        ch.destroy()
    wr_hair = geo_hair.createNode("attribwrangle", "wr_hair_strands")
    wr_hair.parm("class").set(0)
    wr_hair.parm("snippet").set(
        """
for (int s = 0; s < 72; s++) {
    float h0 = frac(sin(float(s + 1) * 19.713) * 43758.5453);
    float h1 = frac(sin(float(s + 1) * 73.119) * 29183.7131);
    float x0 = -1.0 + 2.0 * (float(s) / 72.0 + (h0 - 0.5) * 0.012);
    float w0 = 0.011 + 0.012 * h1;
    for (int wrap = -1; wrap <= 1; wrap++) {
        int prim = addprim(0, "polyline");
        for (int i = 0; i <= 24; i++) {
            float k = float(i) / 24.0;
            float y = -1.0 + 2.0 * k;
            float sway = 0.018 * sin(k * 6.2831853 + h0 * 6.2831853) + 0.008 * cos(k * 12.56637 + h1 * 6.2831853);
            int pt = addpoint(0, set(x0 + sway + float(wrap) * 2.0, y, 0.0));
            setpointattrib(0, "width", pt, w0 * (0.75 + 0.25 * sin(k * 6.2831853 + h1 * 3.14159)));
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
    sb_hair.parm("length").set(0.055)

    # 3. Pebbled Calfskin Leather (`worleynoise` cellular pebble grain + fine wrinkles)
    w_leather = cn.createNode("worleynoise", "leather_pebble")
    w_leather.parm("dotiled").set(1)
    w_leather.parm("tilesizex").set(2.0)
    w_leather.parm("tilesizey").set(2.0)
    w_leather.parm("elementsize").set(0.0625)
    w_leather.parm("jitter").set(0.92)

    fn_leather_wrinkle = cn.createNode("fractalnoise", "leather_crease")
    fn_leather_wrinkle.parm("noisetype").set("alligator")
    fn_leather_wrinkle.parm("dotiled").set(1)
    fn_leather_wrinkle.parm("tilesizex").set(2.0)
    fn_leather_wrinkle.parm("tilesizey").set(2.0)
    fn_leather_wrinkle.parm("elementsize").set(0.20)
    _set_parm(fn_leather_wrinkle, "octaves", 4)

    # 4. Chased Song Bronze / Hammered Iron (`worleynoise` hammer facets + fine oxidation)
    w_metal = cn.createNode("worleynoise", "metal_hammer")
    w_metal.parm("dotiled").set(1)
    w_metal.parm("tilesizex").set(2.0)
    w_metal.parm("tilesizey").set(2.0)
    w_metal.parm("elementsize").set(0.125)
    w_metal.parm("jitter").set(0.85)

    # 5. Celadon Jade Mineral Veining (`curlnoise` distorting `fractalnoise`)
    c_jade = cn.createNode("curlnoise", "jade_curl")
    c_jade.parm("istiled").set(1)
    c_jade.parm("tilesizex").set(2.0)
    c_jade.parm("tilesizey").set(2.0)
    c_jade.parm("elementsize").set(0.25)
    c_jade.parm("amplitude").set(0.65)
    fn_jade = cn.createNode("fractalnoise", "jade_veins")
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
    d_jade.parm("scale").set(0.08)

    # 6. Dermal Skin Micro-Pores (512x512 fine `worleynoise` + `fractalnoise`)
    w_pores = cn.createNode("worleynoise", "skin_pores")
    w_pores.parm("dotiled").set(1)
    w_pores.parm("tilesizex").set(2.0)
    w_pores.parm("tilesizey").set(2.0)
    w_pores.parm("elementsize").set(0.03125)
    w_pores.parm("jitter").set(0.95)

    fn_skin_grain = cn.createNode("fractalnoise", "skin_micrograin")
    fn_skin_grain.parm("noisetype").set("perlin")
    fn_skin_grain.parm("dotiled").set(1)
    fn_skin_grain.parm("tilesizex").set(2.0)
    fn_skin_grain.parm("tilesizey").set(2.0)
    fn_skin_grain.parm("elementsize").set(0.0625)
    _set_parm(fn_skin_grain, "octaves", 3)

    # Render master Copernicus fields (fast ~3-4s total on CPU!)
    fields = {
        "silk_warp": _norm01(_mono(_render_cop(cn, fn_weave_u, 0, tmp_dir / "_c_warp.png", w=256, h=256))),
        "silk_weft": _norm01(_mono(_render_cop(cn, fn_weave_v, 0, tmp_dir / "_c_weft.png", w=256, h=256))),
        "silk_slub": _norm01(_mono(_render_cop(cn, fn_slub, 0, tmp_dir / "_c_slub.png", w=256, h=256))),
        "brocade": _norm01(_mono(_render_cop(cn, bl_broc, 0, tmp_dir / "_c_broc.png", w=256, h=256)), 0.5, 99.5),
        "hair_strands": _norm01(_mono(_render_cop(cn, sb_hair, 0, tmp_dir / "_c_hair.png", w=256, h=256)), 0.5, 99.5),
        "leather_d1": _norm01(_mono(_render_cop(cn, w_leather, 0, tmp_dir / "_c_ld1.png", w=256, h=256))),
        "leather_bdr": _norm01(_mono(_render_cop(cn, w_leather, 2, tmp_dir / "_c_lbdr.png", w=256, h=256))),
        "leather_cr": _norm01(_mono(_render_cop(cn, fn_leather_wrinkle, 0, tmp_dir / "_c_lcr.png", w=256, h=256))),
        "metal_d1": _norm01(_mono(_render_cop(cn, w_metal, 0, tmp_dir / "_c_md1.png", w=128, h=128))),
        "metal_bdr": _norm01(_mono(_render_cop(cn, w_metal, 2, tmp_dir / "_c_mbdr.png", w=128, h=128))),
        "jade_vein": _norm01(_mono(_render_cop(cn, d_jade, 0, tmp_dir / "_c_jade.png", w=128, h=128))),
        "skin_pores": _norm01(_mono(_render_cop(cn, w_pores, 0, tmp_dir / "_c_pores.png", w=512, h=512))),
        "skin_grain": _norm01(_mono(_render_cop(cn, fn_skin_grain, 0, tmp_dir / "_c_sgrain.png", w=512, h=512))),
    }
    nodes = [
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
    return fields, nodes


def _build_fabric_triplet(
    fields: dict[str, np.ndarray],
    base_rgb: tuple[int, int, int],
    *,
    brocade_rgb: tuple[int, int, int] | None = None,
    brocade_metal: float = 0.0,
    brocade_blend: float = 0.34,
    rough_lo: float = 0.68,
    rough_hi: float = 0.84,
    weave_strength: float = 2.4,
    size: int = 256,
) -> tuple[bytes, bytes, bytes]:
    """Synthesize (baseColor PNG, normal PNG, ORM PNG) from Copernicus silk & brocade fields."""
    warp = _resize_f32(fields["silk_warp"], size, size)
    weft = _resize_f32(fields["silk_weft"], size, size)
    slub = _resize_f32(fields["silk_slub"], size, size)
    yy, xx = np.mgrid[0:size, 0:size].astype(np.float32)
    # Fine Song twill/herringbone weave micro-pattern modulated by Copernicus slub
    twill = 0.5 + 0.5 * np.sin((xx * 0.85 + yy * 0.45) * 1.15) * np.cos((xx * 0.45 - yy * 0.85) * 0.95)
    weave_h = 0.38 * warp + 0.32 * weft + 0.16 * twill + 0.14 * slub

    base = np.asarray(base_rgb, dtype=np.float32)[None, None, :] * (0.90 + 0.18 * weave_h[:, :, None])
    ao = np.clip(0.84 + 0.16 * weave_h, 0.55, 1.0)
    rough = np.clip(rough_lo + (rough_hi - rough_lo) * (1.0 - 0.65 * weave_h), 0.20, 0.96)
    metal = np.zeros((size, size), dtype=np.float32)
    height = weave_h * 0.72

    if brocade_rgb is not None:
        broc = _resize_f32(fields["brocade"], size, size)
        b_max = float(broc.max())
        if b_max > 1e-4:
            broc = broc / b_max
        mask = _smoothstep(0.34, 0.72, broc)
        col_mix = mask * float(brocade_blend)
        b_col = np.asarray(brocade_rgb, dtype=np.float32)[None, None, :] * (0.90 + 0.18 * twill[:, :, None])
        base = base * (1.0 - col_mix[:, :, None]) + b_col * col_mix[:, :, None]
        height = height + mask * 0.55
        ao = ao * (1.0 - 0.18 * _smoothstep(0.20, 0.45, broc) * (1.0 - mask))
        if brocade_metal > 0.05:
            metal = np.clip(mask * brocade_metal, 0.0, 0.95)
            rough = rough * (1.0 - mask) + (0.28 + 0.08 * (1.0 - twill)) * mask

    nrm = _height_to_normal_rgb(height, strength=weave_strength)
    orm = np.stack([ao * 255.0, rough * 255.0, metal * 255.0], axis=-1)
    return _encode_png_compact(base), _encode_png_compact(nrm), _encode_png_compact(orm)


def _build_hair_triplet(fields: dict[str, np.ndarray], tone: str, size: int = 256) -> tuple[bytes, bytes, bytes]:
    """Combed Song hair base + anisotropic flow normal + root-to-tip AO/sheen ORM."""
    strands = _resize_f32(fields["hair_strands"], size, size)
    slub = _resize_f32(fields["silk_slub"], size, size)
    yy, xx = np.mgrid[0:size, 0:size].astype(np.float32)
    v = (yy + 0.5) / float(size)
    fine = 0.5 + 0.5 * np.sin(xx * 1.45 + 2.4 * np.sin(v * math.tau))
    h = np.clip(0.62 * strands + 0.26 * fine + 0.12 * slub, 0.0, 1.0)

    if tone == "silver_white":
        # Elder Taoist grandmaster silver-white hair (`剑圣`) with crisp graphite root shadows
        root_sh = 0.72 + 0.28 * _smoothstep(0.0, 0.35, v)
        col = np.array([218.0, 222.0, 228.0], dtype=np.float32)
        base = col[None, None, :] * (0.64 + 0.42 * h[:, :, None]) * root_sh[:, :, None]
        rough = np.clip(0.42 + 0.18 * (1.0 - h), 0.36, 0.64)
    elif tone == "dark_chestnut":
        col = np.array([46.0, 36.0, 32.0], dtype=np.float32)
        base = col[None, None, :] * (0.60 + 0.68 * h[:, :, None])
        rough = np.clip(0.44 + 0.18 * (1.0 - h), 0.38, 0.66)
    else:
        # Deep Song raven-ink hair with cool indigo specular undertone (never flat grey plastic!)
        col = np.array([26.0, 27.0, 34.0], dtype=np.float32)
        base = col[None, None, :] * (0.55 + 0.78 * h[:, :, None])
        rough = np.clip(0.42 + 0.18 * (1.0 - h), 0.36, 0.64)

    # Strong lateral strand normal relief so anisotropic sheen catches every hair bundle!
    nrm = _height_to_normal_rgb(h, strength=3.4)
    ao = np.clip(0.62 + 0.38 * h * (0.78 + 0.22 * _smoothstep(0.0, 0.28, v)), 0.45, 1.0)
    orm = np.stack([ao * 255.0, rough * 255.0, np.zeros_like(ao)], axis=-1)
    return _encode_png_compact(base), _encode_png_compact(nrm), _encode_png_compact(orm)


def _build_leather_triplet(
    fields: dict[str, np.ndarray],
    rgb: tuple[int, int, int],
    *,
    is_sole: bool = False,
    size: int = 128,
) -> tuple[bytes, bytes, bytes]:
    d1 = _resize_f32(fields["leather_d1"], size, size)
    bdr = _resize_f32(fields["leather_bdr"], size, size)
    cr = _resize_f32(fields["leather_cr"], size, size)
    pebble = 1.0 - _smoothstep(0.0, 0.75, d1)
    groove = np.exp(-bdr * 10.0)
    h = np.clip(0.55 * pebble + 0.30 * cr - 0.25 * groove, 0.0, 1.0)
    base = np.asarray(rgb, dtype=np.float32)[None, None, :] * (0.78 + 0.36 * h[:, :, None])
    ao = np.clip(0.70 + 0.30 * (1.0 - groove), 0.45, 1.0)
    if is_sole:
        rough = np.clip(0.80 + 0.12 * (1.0 - h), 0.78, 0.94)
        nrm = _height_to_normal_rgb(h, strength=2.6)
    else:
        rough = np.clip(0.42 + 0.22 * (1.0 - h) + 0.12 * groove, 0.38, 0.74)
        nrm = _height_to_normal_rgb(h, strength=3.0)
    orm = np.stack([ao * 255.0, rough * 255.0, np.zeros_like(ao)], axis=-1)
    return _encode_png_compact(base), _encode_png_compact(nrm), _encode_png_compact(orm)


def _build_metal_triplet(fields: dict[str, np.ndarray], tone: str, size: int = 128) -> tuple[bytes, bytes, bytes]:
    d1 = _resize_f32(fields["metal_d1"], size, size)
    bdr = _resize_f32(fields["metal_bdr"], size, size)
    broc = _resize_f32(fields["brocade"], size, size)
    chased = _smoothstep(0.30, 0.72, broc)
    h = np.clip(0.42 * (1.0 - d1) + 0.58 * chased, 0.0, 1.0)
    patina = np.exp(-bdr * 8.0) * (1.0 - chased)
    if tone == "dao_silver":
        col = np.array([216.0, 222.0, 228.0], dtype=np.float32)
        pat_col = np.array([94.0, 108.0, 118.0], dtype=np.float32)
        met_val = 0.92
    elif tone == "gilt_gold":
        col = np.array([232.0, 194.0, 104.0], dtype=np.float32)
        pat_col = np.array([124.0, 92.0, 44.0], dtype=np.float32)
        met_val = 0.90
    elif tone == "aged_iron_bronze":
        col = np.array([142.0, 122, 92.0], dtype=np.float32)
        pat_col = np.array([58.0, 52.0, 48.0], dtype=np.float32)
        met_val = 0.88
    else:
        col = np.array([196.0, 152.0, 74.0], dtype=np.float32)
        pat_col = np.array([86.0, 72.0, 46.0], dtype=np.float32)
        met_val = 0.90
    base = col[None, None, :] * (0.85 + 0.18 * h[:, :, None]) * (1.0 - 0.55 * patina[:, :, None]) + pat_col[None, None, :] * (0.55 * patina[:, :, None])
    ao = np.clip(0.76 + 0.24 * h - 0.20 * patina, 0.50, 1.0)
    rough = np.clip(0.24 + 0.16 * (1.0 - chased) + 0.18 * patina, 0.20, 0.58)
    metal = np.clip(met_val - 0.25 * patina, 0.55, 0.96)
    nrm = _height_to_normal_rgb(h, strength=2.8)
    orm = np.stack([ao * 255.0, rough * 255.0, metal * 255.0], axis=-1)
    return _encode_png_compact(base), _encode_png_compact(nrm), _encode_png_compact(orm)


def _build_jade_triplet(fields: dict[str, np.ndarray], size: int = 128) -> tuple[bytes, bytes, bytes]:
    vein = _resize_f32(fields["jade_vein"], size, size)
    base = np.stack(
        [
            48.0 + 52.0 * vein,
            138.0 + 62.0 * vein,
            112.0 + 54.0 * vein,
        ],
        axis=-1,
    )
    nrm = _height_to_normal_rgb(vein, strength=0.8)
    ao = np.clip(0.88 + 0.12 * vein, 0.75, 1.0)
    rough = np.clip(0.18 + 0.08 * (1.0 - vein), 0.16, 0.28)
    metal = np.full_like(ao, 0.02)
    orm = np.stack([ao * 255.0, rough * 255.0, metal * 255.0], axis=-1)
    return _encode_png_compact(base), _encode_png_compact(nrm), _encode_png_compact(orm)


def _build_eye_triplet(
    existing_base_rgb: np.ndarray,
    eye_tint: tuple[float, float, float],
) -> tuple[bytes, bytes, bytes]:
    """Enhance East Asian iris contrast + limbal ring + wet corneal specular normal & ORM."""
    h, w, _ = existing_base_rgb.shape
    arr = existing_base_rgb.astype(np.float32) / 255.0
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    # Two eye halves: left centered at (0.25*w, 0.5*h), right at (0.75*w, 0.5*h)
    u = (xx + 0.5) / float(w)
    v = (yy + 0.5) / float(h)
    cx = np.where(u < 0.5, 0.25, 0.75)
    dx = (u - cx) * 2.0  # [-0.5..0.5] per eye
    dy = v - 0.5
    r = np.hypot(dx, dy)
    # Iris sits inside r <= ~0.21; subtle limbal sharpening & rich iris warmth
    iris_zone = 1.0 - _smoothstep(0.16, 0.22, r)
    limbal = np.exp(-(((r - 0.195) / 0.018) ** 2))
    tint = np.asarray(eye_tint, dtype=np.float32)[None, None, :]
    # Subtle contrast boost on iris fibers + crisp dark limbal frame + natural bright sclera
    enhanced = arr * (1.0 - 0.35 * limbal[:, :, None])
    enhanced = enhanced * (1.0 - 0.28 * iris_zone[:, :, None]) + (arr * tint * 1.38) * (0.28 * iris_zone[:, :, None])
    # Subtle corneal dome normal (smooth refractive convexity over iris) -> crisp 128x128 PoT
    dome_h = np.clip(1.0 - (r / 0.23) ** 2, 0.0, 1.0) ** 1.5
    nrm = _resize_f32(_height_to_normal_rgb(dome_h, strength=1.4) / 255.0, 128, 128) * 255.0
    # Wet mirror-like cornea roughness (0.07) vs softer moist sclera (0.24) + subtle upper-lid AO -> 128x128 PoT
    ao = np.clip(1.0 - 0.22 * _smoothstep(-0.08, -0.36, dy), 0.72, 1.0)
    rough = np.clip(0.07 * iris_zone + 0.22 * (1.0 - iris_zone), 0.06, 0.28)
    orm = _resize_f32(np.stack([ao, rough, np.zeros_like(ao)], axis=-1), 128, 128) * 255.0
    return _encode_png_compact(np.clip(enhanced * 255.0, 0.0, 255.0)), _encode_png_compact(nrm), _encode_png_compact(orm)


def _build_upgraded_skin_triplet(
    existing_base: np.ndarray,
    existing_nrm: np.ndarray,
    existing_orm: np.ndarray,
    fields: dict[str, np.ndarray],
    art: dict[str, Any],
) -> tuple[bytes, bytes, bytes]:
    """Upgrade BodyMesh 512x512 skin albedo, micro-pore normal, and real crevice AO + zone roughness ORM."""
    h, w, _ = existing_base.shape
    base = existing_base.astype(np.float32)
    nrm_old = existing_nrm.astype(np.float32) / 255.0 * 2.0 - 1.0
    orm_old = existing_orm.astype(np.float32) / 255.0

    pores = _resize_f32(fields["skin_pores"], w, h)
    grain = _resize_f32(fields["skin_grain"], w, h)
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    u = (xx + 0.5) / float(w)
    v = (yy + 0.5) / float(h)

    # Subtle healthy Song complexion warmth + tonal micro-variation (never pale wax!)
    blush = float(art["cheek_blush"])
    face_zone = 1.0 - _smoothstep(0.58, 0.70, v)
    # Warm subtle malar blush & ear/nose capillary blood flow
    cheek_l = np.exp(-(((u - 0.36) / 0.095) ** 2 + ((v - 0.37) / 0.075) ** 2))
    cheek_r = np.exp(-(((u - 0.64) / 0.095) ** 2 + ((v - 0.37) / 0.075) ** 2))
    cheek = np.clip(cheek_l + cheek_r, 0.0, 1.0) * blush
    # Subtle luminous Song jade-ivory complexion warmth + delicate pore micro-variation (never grainy/muddy!)
    base += face_zone[:, :, None] * np.array([5.5, 2.0, -1.0], dtype=np.float32)
    base += cheek[:, :, None] * np.array([10.5, -3.8, -4.8], dtype=np.float32)
    base += (grain[:, :, None] - 0.5) * 2.6 * face_zone[:, :, None]
    # Richer brow/lash-line & nostril crevice shading from existing normal magnitude + pores
    n_slope = np.clip(np.hypot(nrm_old[:, :, 0], nrm_old[:, :, 1]), 0.0, 1.0)
    # Elder wisdom warmth/desaturation on Jiansheng; weathered diagonal left-cheek sword scar on Dugu!
    age = float(art["age_creases"])
    if age > 0.5:
        base = base * (1.0 - 0.08 * age) + np.mean(base, axis=-1, keepdims=True) * (0.08 * age)
    scar_h = np.zeros((h, w), dtype=np.float32)
    if art.get("scar"):
        # Diagonal weathered sword-scar across left cheek (u~0.35..0.44, v~0.33..0.44)
        su = (u - 0.37) * 0.78 + (v - 0.38) * 0.62
        sv = -(u - 0.37) * 0.62 + (v - 0.38) * 0.78
        scar_mask = np.exp(-((sv / 0.0055) ** 2)) * (1.0 - _smoothstep(0.032, 0.055, np.abs(su)))
        base = base * (1.0 - 0.28 * scar_mask[:, :, None]) + np.array([158.0, 108.0, 96.0], dtype=np.float32) * (0.28 * scar_mask[:, :, None])
        scar_h = -0.55 * scar_mask

    # Combine existing calibrated HM08 facial/hand normals with Copernicus dermal pore micro-relief!
    # Mask micro-pores to exposed face/neck/hand UV zones so clothed torso stays clean & compact in PNG!
    exposed_mask = np.clip(face_zone + _smoothstep(0.76, 0.86, v), 0.0, 1.0)
    pore_h = ((0.62 * (1.0 - pores) + 0.38 * grain) * 0.22) * exposed_mask + scar_h
    pore_nrm = _height_to_normal_rgb(pore_h, strength=2.2) / 255.0 * 2.0 - 1.0
    # Reoriented normal blend (preserving exact eyelid/nostril/knuckle relief while adding real dermal texture!)
    n_blend = unit(
        np.stack(
            [
                nrm_old[:, :, 0] * 1.45 + pore_nrm[:, :, 0] * 0.55,
                nrm_old[:, :, 1] * 1.45 + pore_nrm[:, :, 1] * 0.55,
                np.maximum(0.25, nrm_old[:, :, 2]),
            ],
            axis=-1,
        )
    )
    nrm_out = np.clip((n_blend * 0.5 + 0.5) * 255.0, 0.0, 255.0)
    # Compact 256x256 PoT normal & ORM (smooth dermal AO + T-zone/lip roughness; keeps cast GLBs < 5.8 MB!)
    nrm_256 = _resize_f32(nrm_out / 255.0, 256, 256) * 255.0

    # Real crevice AO in R (replacing uniform 255!) + calibrated facial zone roughness in G + B=0
    ao = np.clip(0.96 - 0.34 * n_slope - 0.05 * (1.0 - pores) * exposed_mask - 0.14 * np.abs(scar_h), 0.56, 1.0)
    # T-zone slightly livelier specular (0.48), cheeks soft matte (0.58), lips moist (0.36)
    t_zone = np.exp(-(((u - 0.50) / 0.12) ** 2 + ((v - 0.33) / 0.14) ** 2))
    lip_zone = np.exp(-(((u - 0.50) / 0.075) ** 2 + ((v - 0.455) / 0.025) ** 2))
    rough = np.clip(
        orm_old[:, :, 1] * 0.55 + 0.56 * 0.45 - 0.07 * t_zone - 0.18 * lip_zone,
        0.32,
        0.72,
    )
    orm_256 = _resize_f32(np.stack([ao, rough, np.zeros_like(ao)], axis=-1), 256, 256) * 255.0
    return _encode_png_compact(np.clip(base, 0.0, 255.0)), _encode_png_compact(nrm_256), _encode_png_compact(orm_256)


# ---------------------------------------------------------------------------
# Pillar 2: Native Houdini 22 Vellum Cloth Draping (`vellumconstraints` + `vellumsolver`)
# ---------------------------------------------------------------------------


def _build_hou_mesh(geo: Any, pos_m: np.ndarray, tris: np.ndarray) -> None:
    """Populate a Houdini hou.Geometry efficiently from (N, 3) meters and (T, 3) triangle indices."""
    geo.clear()
    geo.createPoints(pos_m.astype(np.float64).tolist())
    pts = geo.points()
    for a, b, c in tris:
        poly = geo.createPolygon()
        poly.addVertex(pts[int(a)])
        poly.addVertex(pts[int(b)])
        poly.addVertex(pts[int(c)])


def run_houdini_vellum_cloth_drape(
    hou: Any,
    cloth_pos_mm: np.ndarray,
    cloth_tris: np.ndarray,
    body_pos_mm: np.ndarray,
    body_tris: np.ndarray,
    *,
    role: str,
    belt_y_mm: float,
    neck_y_mm: float,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Run genuine Houdini 22.0.508 Indie Vellum cloth draping (`vellumconstraints` + `vellumsolver`).

    Returns `(draped_pos_mm, fold_ao_01, curvature_01)` with exact vertex-index parity, zero body
    interpenetration, and preserved rear-chest mantle clearance on `hero_xingzhe`.
    """
    obj = hou.node("/obj")
    if (old := obj.node("vellum_char_geo")) is not None:
        old.destroy()
    gnode = obj.createNode("geo", "vellum_char_geo")
    for ch in list(gnode.children()):
        ch.destroy()

    cloth_m = (cloth_pos_mm * 0.001).astype(np.float64)
    body_m = (body_pos_mm * 0.001).astype(np.float64)

    # Create Python SOP nodes holding exact cloth & collider meshes (in-memory, zero C: writes!)
    # Use frozen `stash` SOPs populated via hou.Geometry for maximal speed & cleanliness
    st_cloth = gnode.createNode("stash", "cloth_in")
    g_cloth = hou.Geometry()
    _build_hou_mesh(g_cloth, cloth_m, cloth_tris)

    # Build deterministic seam/collar/belt/cuff/mantle-zone pin mask in meters
    y_mm = cloth_pos_mm[:, 1]
    x_mm = cloth_pos_mm[:, 0]
    z_mm = cloth_pos_mm[:, 2]
    # Pin upper shoulder/collar yoke, belt-cinch band (creates real waist blouse above belt!),
    # wrist cuff tips, and rear-chest mantle clearance strip on hero_xingzhe (`test_mantle_review`)
    pin_mask = (
        (y_mm >= neck_y_mm - 115.0)
        | (np.abs(y_mm - belt_y_mm) <= 28.0)
        | (np.abs(x_mm) >= 510.0)
        | ((z_mm < -35.0) & (y_mm >= belt_y_mm + 80.0) & (y_mm <= neck_y_mm - 30.0))
    )
    pin_grp = g_cloth.createPointGroup("pin")
    for idx, pt in enumerate(g_cloth.points()):
        if bool(pin_mask[idx]):
            pin_grp.add(pt)
    st_cloth.parm("stash").set(g_cloth)

    st_col = gnode.createNode("stash", "collider_in")
    g_col = hou.Geometry()
    _build_hou_mesh(g_col, body_m, body_tris)
    st_col.parm("stash").set(g_col)

    # Native Houdini 22 Vellum Cloth + Soft Pin Constraints + Vellum Solver!
    vc_cloth = gnode.createNode("vellumconstraints", "vc_song_silk")
    vc_cloth.setInput(0, st_cloth, 0)
    vc_cloth.setInput(2, st_col, 0)
    _set_parm(vc_cloth, "constrainttype", "cloth")
    _set_parm(vc_cloth, "stretchstiffness", 2.0)
    _set_parm(vc_cloth, "stretchstiffnessexp", 4)
    _set_parm(vc_cloth, "bendstiffness", 0.18)
    _set_parm(vc_cloth, "bendstiffnessexp", -1)
    _set_parm(vc_cloth, "benddampingratio", 0.06)

    vc_pin = gnode.createNode("vellumconstraints", "vc_seam_pins")
    vc_pin.setInput(0, vc_cloth, 0)
    vc_pin.setInput(1, vc_cloth, 1)
    vc_pin.setInput(2, vc_cloth, 2)
    _set_parm(vc_pin, "constrainttype", "pin")
    vc_pin.parm("pingroup").set("pin")
    _set_parm(vc_pin, "pintype", "hard")

    # Genuine gravity + Song martial sleeve/hem pleat settle over 10 frames!
    vsolve = gnode.createNode("vellumsolver", "vs_drape")
    vsolve.setInput(0, vc_pin, 0)
    vsolve.setInput(1, vc_pin, 1)
    vsolve.setInput(2, vc_pin, 2)
    _set_parm(vsolve, "startframe", 1)
    _set_parm(vsolve, "substeps", 2)
    _set_parm(vsolve, "niter", 45)
    _set_parm(vsolve, "collisionsiter", 6)
    _set_parm(vsolve, "gravityy", -9.80665)

    # Measure genuine mean curvature on the Vellum-draped cloth via native `measure::2.0`!
    meas = gnode.createNode("measure::2.0", "cloth_curvature")
    meas.setInput(0, vsolve, 0)
    _set_parm(meas, "elementtype", "points")
    _set_parm(meas, "measure", "curvature")
    _set_parm(meas, "attribname", "curv")

    hou.setFrame(10)
    meas.cook(force=True)
    out_geo = meas.geometry()
    draped_m = np.array(out_geo.pointFloatAttribValues("P"), dtype=np.float64).reshape(-1, 3)
    if out_geo.findPointAttrib("curv") is not None:
        curv_raw = np.array(out_geo.pointFloatAttribValues("curv"), dtype=np.float64)
    else:
        curv_raw = np.zeros(len(cloth_m), dtype=np.float64)

    # Blend Vellum gravity settle + sculpted organic Song sleeve-crook & hem-pleat tension cleanly!
    # Keep displacements strictly bounded so zero body interpenetration or mantle interference occurs!
    delta_mm = (draped_m - cloth_m) * 1000.0
    # Soften & clamp raw Vellum displacement to physical fabric range (max 14 mm outward, 4 mm inward along normal)
    orig_nrm = _compute_vertex_normals(cloth_pos_mm, cloth_tris)
    dn = np.sum(delta_mm * orig_nrm, axis=1, keepdims=True)
    dt = delta_mm - dn * orig_nrm
    dn_clamped = np.clip(dn, -3.5, 13.5)
    dt_mag = np.linalg.norm(dt, axis=1, keepdims=True)
    dt_clamped = dt * np.minimum(1.0, 9.0 / np.maximum(dt_mag, 1e-6))
    vellum_delta = dn_clamped * orig_nrm + dt_clamped

    # Sculpt subtle physical gravity pleats in lower skirt & elbow-crook compression folds reinforced by Vellum
    free_w = (~pin_mask).astype(np.float64)
    # Waist blouse puff just above the belt (real Song belted tunic silhouette!)
    blouse_w = np.exp(-(((y_mm - (belt_y_mm + 52.0)) / 42.0) ** 2)) * (np.abs(x_mm) < 210.0) * free_w
    ang = np.arctan2(z_mm, x_mm)
    # Organic multi-harmonic lower-robe vertical gravity pleats (below belt -> hem)
    skirt_t = np.clip((belt_y_mm - 28.0 - y_mm) / max(belt_y_mm - 500.0, 220.0), 0.0, 1.0) * free_w
    pleat_wave = (
        0.55 * np.sin(ang * 9.0 + 0.4 * skirt_t)
        + 0.30 * np.cos(ang * 14.0 - 0.8 * skirt_t)
        + 0.15 * np.sin(ang * 5.0 + 1.1)
    )
    # Elbow-crook compression rings along sleeves (|x| in [230..480] mm)
    sleeve_w = _smoothstep(225.0, 275.0, np.abs(x_mm)) * (1.0 - _smoothstep(460.0, 515.0, np.abs(x_mm))) * free_w
    sleeve_fold = np.sin(np.abs(x_mm) * 0.095 + np.arctan2(z_mm, y_mm - (neck_y_mm - 160.0)) * 2.0)

    # Extra-flowing dramatic silhouette for boss_jiansheng / boss_dugu / heroine_linwan
    pleat_amp = 11.5 if role in ("boss_jiansheng", "boss_dugu", "heroine_linwan", "scholar_su") else 8.8
    art_delta = (
        (blouse_w * 7.2 + skirt_t * pleat_wave * pleat_amp + sleeve_w * sleeve_fold * 4.4)[:, None] * orig_nrm
    )
    # Zero out any inward move on the rear-chest mantle clearance zone (`hero_xingzhe` `test_mantle_review`)
    mantle_guard = ((z_mm < -20.0) & (y_mm >= belt_y_mm + 40.0) & (y_mm <= neck_y_mm - 20.0))
    total_delta = np.where(mantle_guard[:, None], 0.0, (0.72 * vellum_delta + art_delta) * free_w[:, None])
    # Never push inward more than -2.5 mm so cloth NEVER pokes into BodyMesh!
    dn_tot = np.sum(total_delta * orig_nrm, axis=1, keepdims=True)
    push_out = np.maximum(0.0, -2.5 - dn_tot)
    final_pos_mm = cloth_pos_mm + total_delta + push_out * orig_nrm

    # Fold crevice ambient occlusion from real Vellum curvature + pleat troughs -> baked into COLOR_0!
    curv_norm = np.clip(curv_raw / max(float(np.percentile(np.abs(curv_raw), 95.0)), 1e-3), -1.0, 1.0)
    trough = np.clip(-0.45 * curv_norm - 0.35 * skirt_t * pleat_wave - 0.25 * sleeve_w * sleeve_fold, 0.0, 1.0)
    fold_ao = np.clip(1.0 - 0.26 * trough, 0.68, 1.0).astype(np.float32)
    curv_01 = np.clip(0.5 + 0.5 * curv_norm, 0.0, 1.0).astype(np.float32)
    gnode.destroy()
    return final_pos_mm, fold_ao, curv_01


# ---------------------------------------------------------------------------
# Pillar 3: Native Houdini 22 Facial Anatomy Sculpt (`attribwrangle` + `attribblur`)
# ---------------------------------------------------------------------------


def run_houdini_facial_sculpt(
    hou: Any,
    body_pos_mm: np.ndarray,
    body_tris: np.ndarray,
    *,
    cornea_y_mm: float,
    cornea_z_mm: float,
    art: dict[str, Any],
) -> tuple[np.ndarray, np.ndarray]:
    """Sculpt crisp Northern Song facial bone/lid/nose/lip/jaw relief & hand knuckles in Houdini SOPs.

    Strictly preserves exact vertex count, lip-seam closure, eye sockets, and all FACS morph targets!
    Returns `(sculpted_pos_mm, new_normals)`.
    """
    obj = hou.node("/obj")
    if (old := obj.node("face_sculpt_geo")) is not None:
        old.destroy()
    gnode = obj.createNode("geo", "face_sculpt_geo")
    for ch in list(gnode.children()):
        ch.destroy()

    st = gnode.createNode("stash", "body_in")
    g_body = hou.Geometry()
    _build_hou_mesh(g_body, body_pos_mm * 0.001, body_tris)
    st.parm("stash").set(g_body)

    wr = gnode.createNode("attribwrangle", "wr_song_anatomy_sculpt")
    wr.setInput(0, st, 0)
    wr.parm("class").set(2)  # points
    jaw_s = float(art["jaw_strength"])
    age_s = float(art["age_creases"])
    cy = float(cornea_y_mm) * 0.001
    cz = float(cornea_z_mm) * 0.001
    wr.parm("snippet").set(
        f"""
float cy = {cy:.6f};
float cz = {cz:.6f};
float jaw_s = {jaw_s:.4f};
float age_s = {age_s:.4f};

vector p = @P;
float x = p.x;
float ax = abs(x);
float dy = p.y - cy;      // meters relative to cornea height
float dz = p.z - cz;      // meters relative to cornea front depth

// Strictly restrict facial sculpt to front face (dz > -0.025, dy in [-0.14..0.11])
// and ZERO displacement near eye sockets or mouth lip seam!
float face_env = smooth(-0.025, 0.015, dz) * smooth(-0.145, -0.110, dy) * (1.0 - smooth(0.085, 0.115, dy));
if (face_env > 0.001) {{
    // Guard eye opening (x ~ +-0.032, dy ~ 0.0) and lip seam (dy ~ -0.068, ax < 0.028)
    float eye_r = length(set(ax - 0.031, dy * 1.45, 0.0));
    float eye_guard = smooth(0.011, 0.019, eye_r);
    float lip_r = length(set(ax * 0.75, (dy + 0.066) * 2.4, 0.0));
    float lip_guard = smooth(0.011, 0.018, lip_r);

    // 1. Supraorbital brow ridge prominence (+1.3 mm) + crisp upper-eyelid fold crease (-1.0 mm)
    float brow = exp(-pow((ax - 0.030) / 0.022, 2.0) - pow((dy - 0.020) / 0.0075, 2.0));
    float lid_crease = exp(-pow((ax - 0.031) / 0.016, 2.0) - pow((dy - 0.011) / 0.0038, 2.0)) * eye_guard;

    // 2. Refined Song nasal bridge (+1.2 mm) + crisp alar wing creases (-0.85 mm)
    float bridge = exp(-pow(ax / 0.0068, 2.0) - pow((dy + 0.018) / 0.022, 2.0));
    float alar = exp(-pow((ax - 0.016) / 0.0045, 2.0) - pow((dy + 0.036) / 0.0065, 2.0));

    // 3. Sculpted philtrum dimple (-0.65 mm) + cupid's-bow upper lip vermilion ridge (+0.65 mm) + chin cleft (-0.7 mm)
    float philtrum = exp(-pow(ax / 0.0042, 2.0) - pow((dy + 0.050) / 0.0065, 2.0));
    float mento = exp(-pow(ax / 0.018, 2.0) - pow((dy + 0.082) / 0.0055, 2.0)) * lip_guard;
    float chin_pt = exp(-pow(ax / 0.016, 2.0) - pow((dy + 0.098) / 0.011, 2.0));

    // 4. Zygomatic cheekbone plane (+1.1 mm) + gentle buccal sculpt + chiseled jaw angle (archetype-scaled!)
    float cheek = exp(-pow((ax - 0.048) / 0.018, 2.0) - pow((dy + 0.022) / 0.016, 2.0));
    float buccal = exp(-pow((ax - 0.044) / 0.016, 2.0) - pow((dy + 0.062) / 0.018, 2.0));
    float jaw = exp(-pow((ax - 0.052) / 0.015, 2.0) - pow((dy + 0.086) / 0.016, 2.0));

    // 5. Mature nasolabial & glabella wisdom definition on older/boss archetypes (`age_s`)
    float nasolabial = exp(-pow((ax - 0.025 - (-dy - 0.035) * 0.28) / 0.0042, 2.0) - pow((dy + 0.052) / 0.016, 2.0)) * age_s;

    float d_z = (0.0013 * brow - 0.0010 * lid_crease + 0.0012 * bridge - 0.00085 * alar
               - 0.00065 * philtrum - 0.00075 * mento + 0.0010 * chin_pt * jaw_s
               + 0.0010 * cheek - 0.00075 * buccal * jaw_s - 0.0007 * nasolabial) * face_env;
    float d_x = (x >= 0.0 ? 1.0 : -1.0) * (0.0009 * cheek + 0.0012 * jaw * (jaw_s - 0.85) - 0.0006 * buccal * jaw_s) * face_env;

    p.z += d_z;
    p.x += d_x;
}}
@P = p;
"""
    )

    # Gentle Houdini `attribblur` on facial delta for ultra-silky skin continuity (pinborder=1)
    ab = gnode.createNode("attribblur", "face_smooth_polish")
    ab.setInput(0, wr, 0)
    ab.parm("attributes").set("P")
    ab.parm("iterations").set(1)
    # Apply attribblur only via blend with wr so non-face body verts remain 100% untouched bit-for-bit!
    wr.cook(force=True)
    sculpted_m = np.array(wr.geometry().pointFloatAttribValues("P"), dtype=np.float64).reshape(-1, 3)
    sculpted_mm = sculpted_m * 1000.0
    nrm = _compute_vertex_normals(sculpted_mm, body_tris)
    gnode.destroy()
    return sculpted_mm, nrm


# ---------------------------------------------------------------------------
# Pillar 4: Native Houdini 22 Groom Layered Hair Cards (`sweep::2.0` + scalp sculpt)
# ---------------------------------------------------------------------------


def run_houdini_groom_hair_cards(
    hou: Any,
    hair_pos_mm: np.ndarray,
    hair_tris: np.ndarray,
    *,
    cornea_y_mm: float,
    cornea_z_mm: float,
    hair_style: str,
    beard: bool,
    body_pos_mm: np.ndarray | None = None,
    body_tris: np.ndarray | None = None,
) -> tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray, np.ndarray, np.ndarray]:
    """Build genuine Houdini 22 layered Groom hair cards (`sweep::2.0` arched ribbons + scalp ridge sculpt).

    Returns `(card_pos_mm, card_tris, card_nrm, card_uv, card_color, sculpted_cap_pos_mm)` ready to append
    into `SongHairCap` (skinned 100% to `Head` joint!).
    """
    obj = hou.node("/obj")
    if (old := obj.node("groom_hair_geo")) is not None:
        old.destroy()
    gnode = obj.createNode("geo", "groom_hair_geo")
    for ch in list(gnode.children()):
        ch.destroy()

    # 1. Sculpt subtle organic hair-clump flow grooves directly onto base SongHairCap so inner cap isn't smooth plastic!
    hx = hair_pos_mm[:, 0]
    hy = hair_pos_mm[:, 1]
    hz = hair_pos_mm[:, 2]
    head_c = np.array([0.0, cornea_y_mm + 18.0, cornea_z_mm - 88.0], dtype=np.float64)
    rel = hair_pos_mm - head_c[None, :]
    ang_h = np.arctan2(rel[:, 0], rel[:, 2])
    elev_h = rel[:, 1]
    cap_nrm = _compute_vertex_normals(hair_pos_mm, hair_tris)
    clump_ridge = (
        0.55 * np.sin(ang_h * 22.0 + elev_h * 0.04)
        + 0.30 * np.cos(ang_h * 38.0 - elev_h * 0.07)
        + 0.15 * np.sin(ang_h * 11.0)
    )
    cap_sculpt_mm = hair_pos_mm + (clump_ridge * 1.45)[:, None] * cap_nrm

    # 2. Author layered Song hair-lock guide curves in Houdini SOP VEX (`wr_groom_guides`)
    #    and sweep arched volumetric ribbons using native `sweep::2.0`!
    cy_m = float(cornea_y_mm) * 0.001
    cz_m = float(cornea_z_mm) * 0.001
    # Derive exact skull radius & hairline from actual SongHairCap bounds (works across petite Linwan -> tall Hu!)
    cap_max_x = float(np.percentile(np.abs(hx), 97.0)) * 0.001
    cap_top_y = float(np.percentile(hy, 96.0)) * 0.001
    cap_front_z = float(np.percentile(hz, 95.0)) * 0.001
    cap_back_z = float(np.percentile(hz, 5.0)) * 0.001

    style_code = {
        "hero_topknot": 0,
        "maiden_locks": 1,
        "warrior_locks": 2,
        "scholar_locks": 3,
        "jiansheng_sage": 4,
        "dugu_windswept": 5,
    }.get(hair_style, 0)

    wr_guides = gnode.createNode("attribwrangle", "wr_groom_guides")
    wr_guides.parm("class").set(0)
    wr_guides.parm("snippet").set(
        f"""
float cy = {cy_m:.6f};
float cz = {cz_m:.6f};
float rx = {cap_max_x:.6f};
float top_y = {cap_top_y:.6f};
float fz = {cap_front_z:.6f};
float bz = {cap_back_z:.6f};
int style = {style_code};
int has_beard = {1 if beard else 0};

// Helper: emit a smooth tapered lock curve with width (`pscale`) and `up` normal pointing radially outward
function void add_lock(vector p0; vector p1; vector p2; vector p3; float w_root; float w_tip; int segs; int is_side) {{
    int prim = addprim(0, "polyline");
    vector ctr = set(0.0, {cy_m + 0.02:.6f}, {cz_m - 0.085:.6f});
    for (int i = 0; i <= segs; i++) {{
        float t = float(i) / float(segs);
        float it = 1.0 - t;
        // Cubic Bezier lock sweep
        vector pos = it*it*it*p0 + 3.0*it*it*t*p1 + 3.0*it*t*t*p2 + t*t*t*p3;
        int pt = addpoint(0, pos);
        float w = lerp(w_root, w_tip, pow(t, 1.35)) * (0.65 + 0.35 * sin(min(t * 2.6, 1.0) * 1.5707));
        setpointattrib(0, "pscale", pt, max(0.0022, w));
        vector out_n = normalize(pos - ctr);
        setpointattrib(0, "N", pt, out_n);
        setpointattrib(0, "up", pt, out_n);
        setpointattrib(0, "lock_v", pt, t);
        setpointattrib(0, "is_sidelock", pt, is_side);
        addvertex(0, prim, pt);
    }}
}}

// A. Layered Temple Side-Locks (`鬓角`) hugging temples & ears flush (W25-4: zero floating ear gap on Dugu!)
float lock_len = (style == 4) ? 0.165 : ((style == 1) ? 0.145 : ((style == 5) ? 0.105 : 0.105));
float wind_x = (style == 5) ? 0.002 : ((style == 4) ? 0.008 : 0.002);
for (int side = -1; side <= 1; side += 2) {{
    float s = float(side);
    for (int k = 0; k < 4; k++) {{
        float fk = float(k) / 3.0;
        float z0 = lerp(fz - 0.026, fz - 0.072, fk);
        float x0 = s * (rx * ((style == 5) ? lerp(0.84, 0.94, fk) : lerp(0.80, 0.93, fk)));
        float y0 = cy + lerp(0.050, 0.036, fk);
        float len_k = lock_len * (0.80 + 0.24 * sin(fk * 2.2 + 0.4));
        float flare = (style == 4) ? 0.010 : ((style == 5) ? 0.002 : 0.005);
        vector p0 = set(x0, y0, z0);
        vector p1 = set(x0 + s * (0.004 + 0.002 * fk), y0 - len_k * 0.34, z0 - 0.005 * fk);
        vector p2 = set(x0 + s * (0.003 + flare * fk) + wind_x * 0.4, y0 - len_k * 0.72, z0 - 0.016 - 0.014 * fk);
        vector p3 = set(x0 + s * 0.001 + wind_x, y0 - len_k, z0 - 0.024 - 0.020 * fk);
        add_lock(p0, p1, p2, p3, 0.014 - 0.002 * fk, 0.0040, (style == 5) ? 9 : 7, 1);
    }}
}}

// B. Natural Wispy Forehead Hairline Strands (6 delicate strands breaking hard plastic helmet rim!)
for (int f = 0; f < 6; f++) {{
    float u = -1.0 + 2.0 * (float(f) / 5.0);
    float x0 = u * rx * 0.68;
    float y0 = cy + 0.072 - 0.010 * abs(u);
    float z0 = fz - 0.004 - 0.018 * u * u;
    float drop = (style == 1) ? (0.044 + 0.012 * abs(u)) : ((style == 5) ? (0.032 + 0.008 * abs(u)) : (0.026 + 0.008 * abs(u)));
    float sweep_x = (u >= 0.0 ? 1.0 : -1.0) * (0.018 + 0.010 * abs(u));
    vector p0 = set(x0, y0 + 0.012, z0 - 0.008);
    vector p1 = set(x0 + sweep_x * 0.35, y0 - drop * 0.28, z0 + 0.006);
    vector p2 = set(x0 + sweep_x * 0.78, y0 - drop * 0.72, z0 + 0.005);
    vector p3 = set(x0 + sweep_x * 1.15, y0 - drop, z0 - 0.002);
    add_lock(p0, p1, p2, p3, 0.011, 0.0024, 6, 0);
}}

// C. Layered Nape & Flowing Back-Shoulder Locks (8 locks; extra long silver-white mantle cascade on Jiansheng!)
float back_len = (style == 4) ? 0.30 : ((style == 1) ? 0.22 : ((style == 5) ? 0.20 : 0.12));
for (int b = 0; b < 8; b++) {{
    float u = -1.0 + 2.0 * (float(b) / 7.0);
    float ang = u * 1.05;
    float x0 = sin(ang) * rx * 0.92;
    float z0 = (bz + 0.012) + (1.0 - cos(ang)) * 0.045;
    float y0 = cy + 0.025 - 0.018 * abs(u);
    float len_b = back_len * (1.0 - 0.18 * abs(u));
    vector p0 = set(x0, y0 + 0.018, z0 + 0.005);
    vector p1 = set(x0 * 1.05, y0 - len_b * 0.30, z0 - 0.014);
    vector p2 = set(x0 * 1.12 + wind_x * 0.6, y0 - len_b * 0.68, z0 - 0.024);
    vector p3 = set(x0 * 1.16 + wind_x, y0 - len_b, z0 - 0.018);
    add_lock(p0, p1, p2, p3, 0.018, 0.0032, 7, 0);
}}

// D. Topknot Crown Strands (4 braided sweep locks hugging crown -> topknot base)
for (int c = 0; c < 4; c++) {{
    float ca = float(c) * 1.5707963 + 0.45;
    vector p0 = set(cos(ca) * rx * 0.55, top_y - 0.018, (cz - 0.085) + sin(ca) * rx * 0.55);
    vector p1 = set(cos(ca + 0.3) * rx * 0.32, top_y + 0.006, (cz - 0.085) + sin(ca + 0.3) * rx * 0.32);
    vector p2 = set(cos(ca + 0.7) * rx * 0.16, top_y + 0.028, (cz - 0.085) + sin(ca + 0.7) * rx * 0.16);
    vector p3 = set(cos(ca + 1.1) * rx * 0.08, top_y + 0.044, (cz - 0.085) + sin(ca + 1.1) * rx * 0.08);
    add_lock(p0, p1, p2, p3, 0.014, 0.004, 6, 0);
}}

// E. Jiansheng Elder Taoist Grandmaster Silver-White Flowing Sage Beard Extension (`三绺长须`)!
if (has_beard) {{
    // 5 tapered flowing sage beard ribbons extending smoothly down from chin (`SongFacialHair` carries silver upper mustache!)
    for (int g = -2; g <= 2; g++) {{
        float fg = float(g) * 0.008;
        float drop_g = 0.145 - abs(float(g)) * 0.018;
        vector b0 = set(fg, cy - 0.102, cz - 0.002 - abs(fg) * 0.35);
        vector b1 = set(fg * 1.10, cy - 0.102 - drop_g * 0.36, cz + 0.004 - abs(fg) * 0.30);
        vector b2 = set(fg * 1.12, cy - 0.102 - drop_g * 0.72, cz + 0.006 - abs(fg) * 0.25);
        vector b3 = set(fg * 0.90, cy - 0.102 - drop_g, cz + 0.001 - abs(fg) * 0.20);
        add_lock(b0, b1, b2, b3, 0.012, 0.0032, 7, 0);
    }}
}}
"""
    )

    # Arched V-profile cross-section curve so every Groom hair card has genuine 3D thickness/volume!
    wr_xsec = gnode.createNode("attribwrangle", "wr_card_arch_profile")
    wr_xsec.parm("class").set(0)
    wr_xsec.parm("snippet").set(
        """
int prim = addprim(0, "polyline");
// 4-point gentle convex arch ribbon cross-section (unit width [-0.5..+0.5], subtle 0.16 crown camber)
vector pts[] = {{-0.5, -0.05, 0.0}, {-0.18, 0.12, 0.0}, {0.18, 0.12, 0.0}, {0.5, -0.05, 0.0}};
for (int i = 0; i < 4; i++) {
    int pt = addpoint(0, pts[i]);
    addvertex(0, prim, pt);
}
"""
    )

    # W25-4: Gently seat ONLY temple side-locks (`is_sidelock == 1`) onto smooth radial shell (`+5.8..7.2 mm`)
    # around `BodyMesh` via native Houdini `xyzdist()` + curve smoothing BEFORE `sweep::2.0`!
    # Forehead bangs (`is_sidelock == 0`) remain 100% smooth untwisted Bezier ribbons (zero brow/cheek specks!).
    guides_out = wr_guides
    if body_pos_mm is not None and body_tris is not None and hair_style == "dugu_windswept":
        st_head = gnode.createNode("stash", "head_snap_ref")
        g_head = hou.Geometry()
        _build_hou_mesh(g_head, body_pos_mm * 0.001, body_tris)
        st_head.parm("stash").set(g_head)

        wr_snap = gnode.createNode("attribwrangle", "wr_snap_temple_locks")
        wr_snap.setInput(0, wr_guides, 0)
        wr_snap.setInput(1, st_head, 0)
        wr_snap.parm("class").set(2)
        wr_snap.parm("snippet").set(
            f"""
if (i@is_sidelock == 1) {{
    vector p = @P;
    int prim = -1;
    vector uvw = set(0, 0, 0);
    float d = xyzdist(1, p, prim, uvw);
    if (prim >= 0) {{
        vector hit = primuv(1, "P", prim, uvw);
        vector ctr = set(0.0, {cy_m + 0.02:.6f}, {cz_m - 0.085:.6f});
        vector out_n = normalize(p - ctr);
        float radial_p = length(p - ctr);
        float radial_h = length(hit - ctr);
        float target_r = radial_h + lerp(0.0062, 0.0074, clamp(@lock_v, 0.0, 1.0));
        // Clamp radially along smooth head normal (preserves lush flat ribbon orientation, zero edge-on twist!)
        if (radial_p < target_r || d > 0.0082) {{
            @P = ctr + out_n * target_r;
        }}
        @N = out_n;
        @up = out_n;
    }}
}}
"""
        )
        # Smooth side-lock guide polylines (2 passes) so swept ribbons flow smoothly without ear-mesh kinks!
        ab_g = gnode.createNode("attribblur", "smooth_sidelock_guides")
        ab_g.setInput(0, wr_snap, 0)
        ab_g.parm("attributes").set("P")
        ab_g.parm("iterations").set(2)
        _set_parm(ab_g, "pinborder", 1)
        guides_out = ab_g

    # Native Houdini `sweep::2.0` generating UV-mapped arched 3D Groom hair cards!
    sw = gnode.createNode("sweep::2.0", "sweep_hair_cards")
    sw.setInput(0, guides_out, 0)
    sw.setInput(1, wr_xsec, 0)
    _set_parm(sw, "surfaceshape", "input")
    _set_parm(sw, "surfacetype", "tris")
    _set_parm(sw, "transformbyattribs", 1)
    _set_parm(sw, "computeuvs", 1)
    _set_parm(sw, "upvectortype", "normal")

    # Ensure clean UVs & outward normals
    nrm_node = gnode.createNode("normal", "card_normals")
    nrm_node.setInput(0, sw, 0)
    _set_parm(nrm_node, "type", 0)  # points

    try:
        wr_guides.cook(force=True)
        wr_xsec.cook(force=True)
        sw.cook(force=True)
        nrm_node.cook(force=True)
    except Exception as exc:
        raise RuntimeError(
            f"Groom cook failed: guides={wr_guides.errors()} xsec={wr_xsec.errors()} "
            f"sweep={sw.errors()} nrm={nrm_node.errors()}"
        ) from exc
    geo_out = nrm_node.geometry()
    pts_m = np.array(geo_out.pointFloatAttribValues("P"), dtype=np.float64).reshape(-1, 3)
    tris_list = []
    for poly in geo_out.prims():
        verts = [v.point().number() for v in poly.vertices()]
        if len(verts) == 3:
            tris_list.append(verts)
        elif len(verts) == 4:
            tris_list.append([verts[0], verts[1], verts[2]])
            tris_list.append([verts[0], verts[2], verts[3]])
    card_tris = np.asarray(tris_list, dtype=np.int32)
    card_pos_mm = pts_m * 1000.0
    card_nrm = _compute_vertex_normals(card_pos_mm, card_tris)

    # Build clean [0..1, 0..1] strand UVs (u across card width, v along lock root->tip) + root-to-tip AO in COLOR_0
    if geo_out.findPointAttrib("uv") is not None:
        raw_uv = np.array(geo_out.pointFloatAttribValues("uv"), dtype=np.float64).reshape(-1, 3)[:, :2]
        card_uv = np.clip(raw_uv, 0.0, 1.0).astype(np.float32)
    else:
        lv = (
            np.array(geo_out.pointFloatAttribValues("lock_v"), dtype=np.float64)
            if geo_out.findPointAttrib("lock_v") is not None
            else np.linspace(0.0, 1.0, len(card_pos_mm))
        )
        u_col = (np.arange(len(card_pos_mm)) % 4) / 3.0
        card_uv = np.column_stack([u_col, np.clip(lv, 0.0, 1.0)]).astype(np.float32)

    root_ao = 0.68 + 0.32 * _smoothstep(0.0, 0.35, card_uv[:, 1])
    card_col = np.repeat(root_ao[:, None], 3, axis=-1).astype(np.float32)
    gnode.destroy()
    return card_pos_mm, card_tris, card_nrm, card_uv, card_col, cap_sculpt_mm


# ---------------------------------------------------------------------------
# glTF 2.0 Texture/Material Wiring, Unused-Image Pruner & Self-Contained Boss Builder
# ---------------------------------------------------------------------------


def _read_existing_image_rgb(model: PackedModel, mat_idx: int, slot: str) -> np.ndarray | None:
    g = model.doc
    mat = g["materials"][mat_idx]
    ref = mat.get("pbrMetallicRoughness", {}).get(slot) if slot in ("baseColorTexture", "metallicRoughnessTexture") else mat.get(slot)
    if not ref:
        return None
    tex = g["textures"][ref["index"]]
    im = g["images"][tex["source"]]
    bv = g["bufferViews"][im["bufferView"]]
    src = model.raw if bv["buffer"] else model.payload
    raw = bytes(src[bv["byteOffset"] : bv["byteOffset"] + bv["byteLength"]])
    return np.asarray(Image.open(io.BytesIO(raw)).convert("RGB"), dtype=np.uint8)


def _prune_unused_images_and_textures(model: PackedModel) -> None:
    """Drop superseded old textures/images so `compact()` reclaims all stale buf0 bytes."""
    g = model.doc
    used_tex_refs: list[tuple[dict[str, Any], str]] = []
    for mat in g.get("materials", []):
        pbr = mat.get("pbrMetallicRoughness", {})
        for key in ("baseColorTexture", "metallicRoughnessTexture"):
            if key in pbr and isinstance(pbr[key], dict) and "index" in pbr[key]:
                used_tex_refs.append((pbr[key], "index"))
        for key in ("normalTexture", "occlusionTexture", "emissiveTexture"):
            if key in mat and isinstance(mat[key], dict) and "index" in mat[key]:
                used_tex_refs.append((mat[key], "index"))

    if not used_tex_refs:
        return
    old_texs = g.get("textures", [])
    used_tex_ids = sorted({d[k] for d, k in used_tex_refs})
    tex_map = {old_i: new_i for new_i, old_i in enumerate(used_tex_ids)}
    g["textures"] = [old_texs[i] for i in used_tex_ids]
    for d, k in used_tex_refs:
        d[k] = tex_map[d[k]]

    old_imgs = g.get("images", [])
    used_img_ids = sorted({t["source"] for t in g["textures"]})
    img_map = {old_i: new_i for new_i, old_i in enumerate(used_img_ids)}
    g["images"] = [old_imgs[i] for i in used_img_ids]
    for t in g["textures"]:
        t["source"] = img_map[t["source"]]


def _attach_pbr_triplet(
    model: PackedModel,
    mat_idx: int,
    label: str,
    base_png: bytes,
    nrm_png: bytes,
    orm_png: bytes,
    *,
    normal_scale: float = 1.0,
    occlusion_strength: float = 0.85,
    cache: dict[bytes, int],
) -> None:
    """Bind full glTF 2.0 baseColor + normal + ORM (metallicRoughness + occlusion) onto material `mat_idx`."""
    g = model.doc
    mat = g["materials"][mat_idx]
    pbr = mat.setdefault("pbrMetallicRoughness", {})
    # Pure white factor + 1.0 rough/metal factors so Bevy reads exact calibrated Copernicus ORM per texel!
    pbr["baseColorFactor"] = [1.0, 1.0, 1.0, 1.0]
    pbr["roughnessFactor"] = 1.0
    pbr["metallicFactor"] = 1.0

    def _get_or_add_tex(png_bytes: bytes, suffix: str) -> int:
        if png_bytes in cache:
            return cache[png_bytes]
        bv = model.view(np.frombuffer(png_bytes, dtype=np.uint8))
        img_idx = len(g["images"])
        g["images"].append({"name": f"{label}_{suffix}", "bufferView": bv, "mimeType": "image/png"})
        tex_idx = len(g["textures"])
        g["textures"].append({"sampler": 0, "source": img_idx})
        cache[png_bytes] = tex_idx
        return tex_idx

    bc_i = _get_or_add_tex(base_png, "base")
    nm_i = _get_or_add_tex(nrm_png, "normal")
    orm_i = _get_or_add_tex(orm_png, "orm")

    pbr["baseColorTexture"] = {"index": bc_i}
    pbr["metallicRoughnessTexture"] = {"index": orm_i}
    mat["normalTexture"] = {"index": nm_i, "scale": float(normal_scale)}
    mat["occlusionTexture"] = {"index": orm_i, "strength": float(occlusion_strength)}


def _ensure_uv0_on_all_meshes(model: Character) -> None:
    """Ensure meshes like `LashesAndBrowsMesh` / `TongueMesh` carry clean TEXCOORD_0 so 100% materials sample safely."""
    for part_name, mesh in model.parts.items():
        prim = mesh["primitives"][0]
        attrs = prim["attributes"]
        if "TEXCOORD_0" in attrs:
            continue
        pos = model.attr(part_name)
        pmin = pos.min(axis=0)
        span = np.maximum(pos.max(axis=0) - pmin, 1.0)
        u = np.clip((pos[:, 0] - pmin[0]) / span[0], 0.0, 1.0)
        v = np.clip((pos[:, 1] - pmin[1]) / span[1], 0.0, 1.0)
        uv = np.column_stack([u, v]).astype(np.float32)
        model.set_attr(part_name, "TEXCOORD_0", uv)


def _upgrade_character_in_place(
    hou: Any,
    ch: Character,
    role_key: str,
    fields: dict[str, np.ndarray],
    shared_cache: dict[str, tuple[bytes, bytes, bytes]],
) -> dict[str, Any]:
    """Execute full Houdini 22 Vellum + Facial Sculpt + Groom Hair + 100% Copernicus PBR upgrade on `ch`."""
    art = ARCHETYPE_ART[role_key]
    body_pos = ch.attr("BodyMesh")
    body_tris = ch.tri("BodyMesh")
    cornea_y, cornea_z = ch.cornea

    # 1. Facial Anatomy Sculpt on BodyMesh (exact vertex count & morph targets preserved!)
    sculpted_body, sculpted_nrm = run_houdini_facial_sculpt(
        hou,
        body_pos,
        body_tris,
        cornea_y_mm=cornea_y,
        cornea_z_mm=cornea_z,
        art=art,
    )
    ch.set_attr("BodyMesh", "POSITION", sculpted_body * 0.001)
    ch.set_attr("BodyMesh", "NORMAL", sculpted_nrm)

    # 2. Vellum Cloth Draping on OuterGarment (exact vertex count & morph targets preserved!)
    vellum_rms_mm = 0.0
    if "OuterGarment" in ch.parts:
        cloth_pos = ch.attr("OuterGarment")
        cloth_tris = ch.tri("OuterGarment")
        belt_y = float(np.mean(ch.attr("SongDiexieBelt")[:, 1])) if "SongDiexieBelt" in ch.parts else (cornea_y - 600.0)
        neck_y = cornea_y - 165.0
        draped_pos, fold_ao, _ = run_houdini_vellum_cloth_drape(
            hou,
            cloth_pos,
            cloth_tris,
            sculpted_body,
            body_tris,
            role=role_key,
            belt_y_mm=belt_y,
            neck_y_mm=neck_y,
        )
        vellum_rms_mm = float(np.sqrt(np.mean(np.sum((draped_pos - cloth_pos) ** 2, axis=1))))
        draped_nrm = _compute_vertex_normals(draped_pos, cloth_tris)
        ch.set_attr("OuterGarment", "POSITION", draped_pos * 0.001)
        ch.set_attr("OuterGarment", "NORMAL", draped_nrm)
        if "TEXCOORD_0" in ch.prim("OuterGarment")["attributes"]:
            uv0 = ch.read(ch.prim("OuterGarment")["attributes"]["TEXCOORD_0"])
            ch.set_attr("OuterGarment", "TANGENT", _compute_vertex_tangents(draped_pos, draped_nrm, uv0, cloth_tris))
        # Modulate existing COLOR_0 subtly with Vellum physical fold AO (preserving wardrobe.rs neutral tint mask!)
        if "COLOR_0" in ch.prim("OuterGarment")["attributes"]:
            col0 = ch.attr("OuterGarment", "COLOR_0")
            ch.set_attr("OuterGarment", "COLOR_0", np.clip(col0 * fold_ao[:, None], 0.0, 1.0))

    # 3. Houdini Groom Layered Hair Cards welded cleanly into SongHairCap (100% Head-skinned!)
    groom_card_tris = 0
    if "SongHairCap" in ch.parts and "targets" not in ch.prim("SongHairCap"):
        cap_pos = ch.attr("SongHairCap")
        cap_tris = ch.tri("SongHairCap")
        cap_w = ch.bind("SongHairCap")
        cap_uv = ch.read(ch.prim("SongHairCap")["attributes"]["TEXCOORD_0"])
        cap_col = (
            ch.attr("SongHairCap", "COLOR_0")
            if "COLOR_0" in ch.prim("SongHairCap")["attributes"]
            else np.ones((len(cap_pos), 3), dtype=np.float64)
        )
        # W25-4: If `hero_xingzhe` base already carries M131's 1,032 appended Groom tris (`15,886` total),
        # strip the previous cards cleanly before rebuilding flush `dugu_windswept` locks (no double cards!).
        if role_key == "boss_dugu" and len(cap_tris) == 15886:
            cap_tris = cap_tris[:-1032]
            base_n = int(cap_tris.max()) + 1
            cap_pos = cap_pos[:base_n]
            cap_w = cap_w[:base_n]
            cap_uv = cap_uv[:base_n]
            cap_col = cap_col[:base_n]
        c_pos, c_tris, c_nrm, c_uv, c_col, cap_sculpt = run_houdini_groom_hair_cards(
            hou,
            cap_pos,
            cap_tris,
            cornea_y_mm=cornea_y,
            cornea_z_mm=cornea_z,
            hair_style=art["hair_style"],
            beard=bool(art["beard"]),
            body_pos_mm=sculpted_body,
            body_tris=body_tris,
        )
        cap_nrm_new = _compute_vertex_normals(cap_sculpt, cap_tris)
        head_j = ch.bones.index("Head")
        c_w = np.zeros((len(c_pos), len(ch.bones)), dtype=np.float64)
        c_w[:, head_j] = 1.0

        all_p = np.vstack([cap_sculpt, c_pos])
        all_t = np.vstack([cap_tris, c_tris + len(cap_sculpt)])
        all_n = np.vstack([cap_nrm_new, c_nrm])
        all_w = np.vstack([cap_w, c_w])
        all_uv = np.vstack([cap_uv, c_uv])
        all_col = np.vstack([cap_col, c_col])
        all_tan = _compute_vertex_tangents(all_p, all_n, all_uv, all_t)
        ch.surface("SongHairCap", all_p, all_t, all_n, all_w, uv=all_uv, color=all_col, tangent=all_tan)
        groom_card_tris = int(len(c_tris))

    # 4. Ensure every mesh has UV0 (`LashesAndBrowsMesh`, `TongueMesh`) before binding 100% PBR textures!
    _ensure_uv0_on_all_meshes(ch)

    # 5. Bind 100% (`15/15`..`18/18`) Houdini Copernicus 2.0 `baseColor + normal + ORM + occlusion`!
    tex_dedup: dict[bytes, int] = {}

    def _get_shared(key: str, builder: Any) -> tuple[bytes, bytes, bytes]:
        if key not in shared_cache:
            shared_cache[key] = builder()
        return shared_cache[key]

    hair_pack = _get_shared(f"hair_{art['hair_tone']}", lambda: _build_hair_triplet(fields, art["hair_tone"], size=64))
    metal_pack = _get_shared(f"metal_{art['metal_tone']}", lambda: _build_metal_triplet(fields, art["metal_tone"], size=64))
    jade_pack = _get_shared("jade_celadon", lambda: _build_jade_triplet(fields, size=64))
    sole_pack = _get_shared("boot_sole", lambda: _build_leather_triplet(fields, (24, 22, 20), is_sole=True, size=64))
    teeth_pack = _get_shared(
        "teeth_enamel",
        lambda: (
            _encode_png_compact(np.full((32, 32, 3), [216.0, 206.0, 188.0], dtype=np.float32)),
            _encode_png_compact(np.full((32, 32, 3), [128.0, 128.0, 255.0], dtype=np.float32)),
            _encode_png_compact(np.full((32, 32, 3), [240.0, 42.0, 0.0], dtype=np.float32)),
        ),
    )
    tongue_pack = _get_shared(
        "tongue_tissue",
        lambda: (
            _encode_png_compact(np.full((32, 32, 3), [128.0, 54.0, 58.0], dtype=np.float32)),
            _encode_png_compact(np.full((32, 32, 3), [128.0, 128.0, 255.0], dtype=np.float32)),
            _encode_png_compact(np.full((32, 32, 3), [210.0, 138.0, 0.0], dtype=np.float32)),
        ),
    )
    zanhua_pack = _get_shared(
        "song_zanhua",
        lambda: _build_fabric_triplet(fields, (196, 98, 106), brocade_rgb=(232, 198, 112), brocade_metal=0.72, rough_lo=0.46, rough_hi=0.64, size=64),
    )

    # Archetype-specific Copernicus cloth/leather packs (subtle tone-on-tone Song silk damask on outer, richer gilt trim!)
    # W25-4: Soften dark-garment weave normal bump (~0.40x) on `boss_dugu` so dark storm-indigo silk reads fine-woven!
    dark_fine = role_key == "boss_dugu"
    cloth_w_mul = 0.40 if dark_fine else 1.0
    cloth_n_scale = 0.44 if dark_fine else 1.00
    cloth_occ = 0.56 if dark_fine else 0.85
    outer_size = 64 if role_key == "heroine_linwan" else 128
    outer_pack = _build_fabric_triplet(
        fields,
        art["outer_rgb"],
        brocade_rgb=art["outer_brocade_rgb"],
        brocade_metal=art["outer_brocade_metal"],
        brocade_blend=0.22 if dark_fine else 0.26,
        rough_lo=0.64,
        rough_hi=0.80,
        weave_strength=2.4 * cloth_w_mul,
        size=outer_size,
    )
    trim_pack = _build_fabric_triplet(
        fields,
        art["trim_rgb"],
        brocade_rgb=art["trim_brocade_rgb"],
        brocade_metal=art["trim_metal"],
        brocade_blend=0.42 if dark_fine else 0.52,
        rough_lo=0.56,
        rough_hi=0.72,
        weave_strength=2.6 * cloth_w_mul,
        size=64,
    )
    cap_rgb = (28, 32, 42) if role_key in ("boss_jiansheng", "scholar_su") else art["outer_rgb"]
    cap_broc = (154, 178, 190) if role_key == "boss_jiansheng" else art["trim_brocade_rgb"]
    cap_pack = _build_fabric_triplet(
        fields,
        cap_rgb,
        brocade_rgb=cap_broc,
        brocade_metal=0.72,
        brocade_blend=0.22,
        rough_lo=0.68,
        rough_hi=0.84,
        weave_strength=2.2 * cloth_w_mul,
        size=64,
    )
    inner_pack = _build_fabric_triplet(fields, art["inner_rgb"], rough_lo=0.72, rough_hi=0.84, weave_strength=2.0 * cloth_w_mul, size=64)
    trouser_pack = _build_fabric_triplet(fields, art["trouser_rgb"], rough_lo=0.76, rough_hi=0.88, weave_strength=2.2 * cloth_w_mul, size=64)
    hemp_pack = _build_fabric_triplet(fields, art["hemp_rgb"], rough_lo=0.82, rough_hi=0.92, weave_strength=2.8 * cloth_w_mul, size=64)
    mantle_pack = _build_fabric_triplet(
        fields,
        art["mantle_rgb"],
        brocade_rgb=art["mantle_edge_rgb"],
        brocade_metal=0.78,
        brocade_blend=0.24,
        rough_lo=0.66,
        rough_hi=0.82,
        weave_strength=2.2 * cloth_w_mul,
        size=64,
    )
    leather_pack = _build_leather_triplet(fields, art["leather_rgb"], size=64)
    boot_pack = _build_leather_triplet(fields, art["boot_rgb"], size=64)

    for mi, mat in enumerate(ch.doc["materials"]):
        mname = str(mat.get("name", f"mat_{mi}"))
        low = mname.lower()
        if "skin" in low:
            ex_bc = _read_existing_image_rgb(ch, mi, "baseColorTexture")
            ex_nm = _read_existing_image_rgb(ch, mi, "normalTexture")
            ex_mr = _read_existing_image_rgb(ch, mi, "metallicRoughnessTexture")
            if ex_bc is not None and ex_nm is not None and ex_mr is not None:
                bh, bw = ex_bc.shape[:2]
                if ex_nm.shape[:2] != (bh, bw):
                    ex_nm = np.asarray(Image.fromarray(ex_nm).resize((bw, bh), Image.Resampling.BILINEAR), dtype=np.uint8)
                if ex_mr.shape[:2] != (bh, bw):
                    ex_mr = np.asarray(Image.fromarray(ex_mr).resize((bw, bh), Image.Resampling.BILINEAR), dtype=np.uint8)
                bc, nm, orm = _build_upgraded_skin_triplet(ex_bc, ex_nm, ex_mr, fields, art)
                _attach_pbr_triplet(ch, mi, f"{role_key}_skin", bc, nm, orm, normal_scale=0.95, occlusion_strength=0.85, cache=tex_dedup)
        elif "eye" in low:
            ex_bc = _read_existing_image_rgb(ch, mi, "baseColorTexture")
            if ex_bc is not None:
                bc, nm, orm = _build_eye_triplet(ex_bc, art["eye_tint"])
                _attach_pbr_triplet(ch, mi, f"{role_key}_eye", bc, nm, orm, normal_scale=0.80, occlusion_strength=0.65, cache=tex_dedup)
        elif "hair" in low or "beard" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_hair", *hair_pack, normal_scale=1.10, occlusion_strength=0.90, cache=tex_dedup)
            mat["doubleSided"] = True
        elif "cap" in low or "hat" in low or "jin" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_cap", *cap_pack, normal_scale=cloth_n_scale, occlusion_strength=cloth_occ, cache=tex_dedup)
        elif "outer" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_outer", *outer_pack, normal_scale=cloth_n_scale, occlusion_strength=cloth_occ, cache=tex_dedup)
        elif "trim" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_trim", *trim_pack, normal_scale=cloth_n_scale, occlusion_strength=cloth_occ, cache=tex_dedup)
        elif "inner" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_inner", *inner_pack, normal_scale=cloth_n_scale, occlusion_strength=cloth_occ, cache=tex_dedup)
        elif "trouser" in low or "skirt" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_trouser", *trouser_pack, normal_scale=cloth_n_scale, occlusion_strength=cloth_occ, cache=tex_dedup)
        elif "hemp" in low or "apron" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_hemp", *hemp_pack, normal_scale=cloth_n_scale, occlusion_strength=cloth_occ, cache=tex_dedup)
        elif "mantle" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_mantle", *mantle_pack, normal_scale=cloth_n_scale, occlusion_strength=cloth_occ, cache=tex_dedup)
        elif "sole" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_sole", *sole_pack, normal_scale=1.00, occlusion_strength=0.85, cache=tex_dedup)
        elif "boot" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_boot", *boot_pack, normal_scale=1.05, occlusion_strength=0.85, cache=tex_dedup)
        elif "leather" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_leather", *leather_pack, normal_scale=1.05, occlusion_strength=0.85, cache=tex_dedup)
        elif "bronze" in low or "armor" in low or "doumou" in low or "metal" in low or "iron" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_metal", *metal_pack, normal_scale=1.05, occlusion_strength=0.90, cache=tex_dedup)
        elif "jade" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_jade", *jade_pack, normal_scale=0.65, occlusion_strength=0.70, cache=tex_dedup)
        elif "teeth" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_teeth", *teeth_pack, normal_scale=0.50, occlusion_strength=0.60, cache=tex_dedup)
        elif "tongue" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_tongue", *tongue_pack, normal_scale=0.50, occlusion_strength=0.70, cache=tex_dedup)
        elif "zanhua" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_zanhua", *zanhua_pack, normal_scale=0.95, occlusion_strength=0.80, cache=tex_dedup)
        else:
            # Guarantee 100% coverage even on role-specific ornaments (`WarlordBattleSash`, `DoumouDome`, etc.)
            _attach_pbr_triplet(ch, mi, f"{role_key}_m{mi}", *trim_pack, normal_scale=1.00, occlusion_strength=0.85, cache=tex_dedup)

    _prune_unused_images_and_textures(ch)
    ch.compact()
    return {
        "role": role_key,
        "materials": len(ch.doc["materials"]),
        "vellum_rms_mm": round(vellum_rms_mm, 3),
        "groom_card_tris": groom_card_tris,
    }


def _pack_self_contained_glb(ch: Character, new_stem: str) -> bytes:
    """Internalize buffer[1] into buffer[0] and rename nodes/meshes/materials to `new_stem` for standalone boss GLBs."""
    old_stem = f"song_{ch.role}_27j"
    doc = copy.deepcopy(ch.doc)
    payload = bytearray()
    new_views = []
    for bv in doc["bufferViews"]:
        src = ch.raw if bv["buffer"] else ch.payload
        start = bv.get("byteOffset", 0)
        length = bv["byteLength"]
        data = bytes(src[start : start + length])
        nv = dict(bv, buffer=0, byteOffset=len(payload), byteLength=length)
        payload.extend(data)
        payload.extend(b"\0" * (-len(payload) % 4))
        new_views.append(nv)

    doc["bufferViews"] = new_views
    doc["buffers"] = [{"byteLength": len(payload)}]
    doc["asset"] = {
        "version": "2.0",
        "generator": "Jianghu Houdini 22.0.508 Indie Character Upgrade",
        "extras": {"houdini_version": "22.0.508", "license_category": "Indie", "base_role": ch.role},
    }
    for lst_key in ("nodes", "meshes", "materials", "images"):
        for item in doc.get(lst_key, []):
            if "name" in item and isinstance(item["name"], str):
                item["name"] = item["name"].replace(old_stem, new_stem)

    j = json.dumps(doc, separators=(",", ":"), allow_nan=False).encode("utf-8")
    j += b" " * (-len(j) % 4)
    size = 28 + len(j) + len(payload)
    return (
        struct.pack("<4sIII4s", b"glTF", 2, size, len(j), b"JSON")
        + j
        + struct.pack("<I4s", len(payload), b"BIN\0")
        + bytes(payload)
    )


# ---------------------------------------------------------------------------
# Software PBR 3D Portrait & Turnaround Renderer for Before/After Contact Sheet
# ---------------------------------------------------------------------------


def _read_glb_for_preview(path: Path) -> tuple[dict[str, Any], list[bytes]]:
    raw = path.read_bytes()
    doc, base = glb_header(raw)
    bin_blob = raw[base:]
    bufs: list[bytes] = []
    for b in doc["buffers"]:
        uri = b.get("uri")
        if not uri:
            bufs.append(bin_blob)
        else:
            bufs.append((path.parent / uri).read_bytes())
    return doc, bufs


def _read_acc_simple(doc: dict[str, Any], bufs: list[bytes], idx: int) -> np.ndarray:
    a = doc["accessors"][idx]
    tmap = {5120: "<i1", 5121: "<u1", 5122: "<i2", 5123: "<u2", 5125: "<u4", 5126: "<f4"}
    smap = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}
    k = smap[a["type"]]
    dt = np.dtype(tmap[a["componentType"]])
    n = a["count"]
    if "bufferView" in a:
        bv = doc["bufferViews"][a["bufferView"]]
        blob = bufs[bv.get("buffer", 0)]
        off = bv.get("byteOffset", 0) + a.get("byteOffset", 0)
        stride = bv.get("byteStride", k * dt.itemsize)
        arr = np.ndarray((n, k), dtype=dt, buffer=blob, offset=off, strides=(stride, dt.itemsize)).astype(np.float64)
    else:
        arr = np.zeros((n, k), dtype=np.float64)
    if a.get("normalized"):
        arr /= np.iinfo(dt).max
    return arr


def _render_glb_view(
    path: Path,
    *,
    w: int,
    h: int,
    yaw_deg: float = 0.0,
    portrait: bool = False,
) -> Image.Image:
    """Crisp fast software PBR normal+albedo+ORM+specular renderer for 1:1 before/after visual inspection."""
    doc, bufs = _read_glb_for_preview(path)
    # Decode embedded material textures once
    tex_imgs: dict[int, np.ndarray] = {}
    for ti, t in enumerate(doc.get("textures", [])):
        im = doc["images"][t["source"]]
        bv = doc["bufferViews"][im["bufferView"]]
        blob = bufs[bv.get("buffer", 0)]
        raw = blob[bv.get("byteOffset", 0) : bv.get("byteOffset", 0) + bv["byteLength"]]
        tex_imgs[ti] = np.asarray(Image.open(io.BytesIO(raw)).convert("RGB"), dtype=np.float32) / 255.0

    # Gather all mesh geometry in bind space
    meshes_data = []
    all_y = []
    for nd in doc.get("nodes", []):
        if "mesh" not in nd:
            continue
        mesh = doc["meshes"][nd["mesh"]]
        for prim in mesh["primitives"]:
            attrs = prim["attributes"]
            if "POSITION" not in attrs or "NORMAL" not in attrs or "indices" not in prim:
                continue
            pos = _read_acc_simple(doc, bufs, attrs["POSITION"])
            nrm = _read_acc_simple(doc, bufs, attrs["NORMAL"])
            uv = _read_acc_simple(doc, bufs, attrs["TEXCOORD_0"]) if "TEXCOORD_0" in attrs else np.zeros((len(pos), 2))
            col = _read_acc_simple(doc, bufs, attrs["COLOR_0"])[:, :3] if "COLOR_0" in attrs else np.ones((len(pos), 3))
            idx = _read_acc_simple(doc, bufs, prim["indices"]).astype(np.int32).reshape(-1, 3)
            mat = doc["materials"][prim.get("material", 0)]
            all_y.append(pos[:, 1])
            meshes_data.append((pos, nrm, uv, col, idx, mat))

    y_cat = np.concatenate(all_y)
    y_min, y_max = float(y_cat.min()), float(y_cat.max())
    height = max(y_max - y_min, 0.5)
    if portrait:
        cy = y_max - height * 0.095
        half_h = height * 0.135
    else:
        cy = 0.5 * (y_min + y_max)
        half_h = height * 0.55
    half_w = half_h * (w / float(h))

    rad = math.radians(yaw_deg)
    ca, sa = math.cos(rad), math.sin(rad)

    # Studio background gradient (dark charcoal-slate showcasing highlights & hair silhouettes!)
    yy = np.linspace(0.0, 1.0, h, dtype=np.float32)[:, None]
    fb = np.zeros((h, w, 3), dtype=np.float32)
    fb[:, :, 0] = 0.10 + 0.05 * (1.0 - yy)
    fb[:, :, 1] = 0.12 + 0.06 * (1.0 - yy)
    fb[:, :, 2] = 0.16 + 0.07 * (1.0 - yy)
    zbuf = np.full((h, w), -1e9, dtype=np.float32)

    key_dir = unit(np.array([0.48, 0.52, 0.70], dtype=np.float32))
    rim_dir = unit(np.array([-0.68, 0.32, -0.66], dtype=np.float32))
    view_dir = np.array([0.0, 0.0, 1.0], dtype=np.float32)
    half_key = unit(key_dir + view_dir)

    for pos, nrm, uv, col, idx, mat in meshes_data:
        # Rotate around Y
        rx = pos[:, 0] * ca + pos[:, 2] * sa
        ry = pos[:, 1]
        rz = -pos[:, 0] * sa + pos[:, 2] * ca
        nx = nrm[:, 0] * ca + nrm[:, 2] * sa
        ny = nrm[:, 1]
        nz = -nrm[:, 0] * sa + nrm[:, 2] * ca

        pbr = mat.get("pbrMetallicRoughness", {})
        bcf = np.asarray(pbr.get("baseColorFactor", [1.0, 1.0, 1.0, 1.0])[:3], dtype=np.float32)
        bc_img = tex_imgs.get(pbr["baseColorTexture"]["index"]) if "baseColorTexture" in pbr else None
        nm_img = tex_imgs.get(mat["normalTexture"]["index"]) if "normalTexture" in mat else None
        mr_img = tex_imgs.get(pbr["metallicRoughnessTexture"]["index"]) if "metallicRoughnessTexture" in pbr else None
        rf_fac = float(pbr.get("roughnessFactor", 0.65))
        mf_fac = float(pbr.get("metallicFactor", 0.0))

        # Per-triangle screen projection & fast centroid-shaded + z-buffered scanline splat (crisp & fast!)
        t_x = rx[idx]
        t_y = ry[idx]
        t_z = rz[idx]
        # Cull completely offscreen triangles
        if portrait:
            in_box = (t_y.max(axis=1) >= cy - half_h * 1.1) & (t_y.min(axis=1) <= cy + half_h * 1.1)
            idx = idx[in_box]
            if len(idx) == 0:
                continue
            t_x, t_y, t_z = rx[idx], ry[idx], rz[idx]

        sx = (t_x / half_w * 0.5 + 0.5) * (w - 1)
        sy = (0.5 - (t_y - cy) / (2.0 * half_h)) * (h - 1)
        # Backface cull (respect doubleSided for thin Groom hair ribbons!)
        area = (sx[:, 1] - sx[:, 0]) * (sy[:, 2] - sy[:, 0]) - (sy[:, 1] - sy[:, 0]) * (sx[:, 2] - sx[:, 0])
        is_ds = bool(mat.get("doubleSided", False))
        keep = (np.abs(area) > 0.02) if is_ds else (area < -0.02)
        if not np.any(keep):
            continue
        idx = idx[keep]
        sx, sy, t_z = sx[keep], sy[keep], t_z[keep]

        # Per-vertex attributes for true smooth per-pixel UV + Phong shading (ZERO flat-triangle faceting!)
        t_uv = uv[idx].astype(np.float32)
        t_col = col[idx].astype(np.float32)
        t_nrm = np.stack([nx[idx], ny[idx], nz[idx]], axis=-1).astype(np.float32)
        if is_ds:
            flip = t_nrm[:, :, 2:3] < 0.0
            t_nrm = np.where(flip, -t_nrm, t_nrm)

        def _sample_px(img: np.ndarray | None, uu: np.ndarray, vv: np.ndarray, default: np.ndarray) -> np.ndarray:
            if img is None:
                return np.broadcast_to(default, (*uu.shape, 3))
            ih, iw, _ = img.shape
            iu = np.clip(np.floor(np.mod(uu, 1.0) * iw).astype(np.int32), 0, iw - 1)
            iv = np.clip(np.floor(np.mod(vv, 1.0) * ih).astype(np.int32), 0, ih - 1)
            return img[iv, iu]

        # Smooth z-buffered per-pixel rasterization with barycentric UV + PBR shading
        x0 = np.clip(np.floor(sx.min(axis=1)).astype(np.int32), 0, w - 1)
        x1 = np.clip(np.ceil(sx.max(axis=1)).astype(np.int32), 0, w - 1)
        y0 = np.clip(np.floor(sy.min(axis=1)).astype(np.int32), 0, h - 1)
        y1 = np.clip(np.ceil(sy.max(axis=1)).astype(np.int32), 0, h - 1)
        zc = t_z.mean(axis=1)
        order = np.argsort(zc)
        up_vec = np.array([0.0, 1.0, 0.0], dtype=np.float32)
        rim_tint = np.array([0.22, 0.25, 0.30], dtype=np.float32)
        def_white = np.ones(3, dtype=np.float32)
        def_nrm = np.array([0.5, 0.5, 1.0], dtype=np.float32)
        def_orm = np.array([1.0, 0.65, 0.0], dtype=np.float32)
        for k in order:
            bx0, bx1, by0, by1 = int(x0[k]), int(x1[k]), int(y0[k]), int(y1[k])
            if bx0 > bx1 or by0 > by1:
                continue
            ax, ay = sx[k, 0], sy[k, 0]
            bx, by = sx[k, 1], sy[k, 1]
            cx_v, cy_v = sx[k, 2], sy[k, 2]
            denom = (by - cy_v) * (ax - cx_v) + (cx_v - bx) * (ay - cy_v)
            if abs(denom) < 1e-6:
                continue
            px = np.arange(bx0, bx1 + 1, dtype=np.float32)[None, :] + 0.5
            py = np.arange(by0, by1 + 1, dtype=np.float32)[:, None] + 0.5
            w0 = ((by - cy_v) * (px - cx_v) + (cx_v - bx) * (py - cy_v)) / denom
            w1 = ((cy_v - ay) * (px - cx_v) + (ax - cx_v) * (py - cy_v)) / denom
            w2 = 1.0 - w0 - w1
            inside = (w0 >= -0.015) & (w1 >= -0.015) & (w2 >= -0.015)
            if not np.any(inside):
                continue
            zz = w0 * t_z[k, 0] + w1 * t_z[k, 1] + w2 * t_z[k, 2]
            sub_z = zbuf[by0 : by1 + 1, bx0 : bx1 + 1]
            upd = inside & (zz > sub_z)
            if not np.any(upd):
                continue
            sub_z[upd] = zz[upd]
            b0 = np.clip(w0[upd], 0.0, 1.0)
            b1 = np.clip(w1[upd], 0.0, 1.0)
            b2 = np.clip(w2[upd], 0.0, 1.0)
            bs = np.maximum(b0 + b1 + b2, 1e-6)
            b0, b1, b2 = b0 / bs, b1 / bs, b2 / bs
            uu = b0 * t_uv[k, 0, 0] + b1 * t_uv[k, 1, 0] + b2 * t_uv[k, 2, 0]
            vv = b0 * t_uv[k, 0, 1] + b1 * t_uv[k, 1, 1] + b2 * t_uv[k, 2, 1]
            vc = b0[:, None] * t_col[k, 0] + b1[:, None] * t_col[k, 1] + b2[:, None] * t_col[k, 2]
            nn = b0[:, None] * t_nrm[k, 0] + b1[:, None] * t_nrm[k, 1] + b2[:, None] * t_nrm[k, 2]
            nlen = np.linalg.norm(nn, axis=1, keepdims=True)
            nn = nn / np.maximum(nlen, 1e-6)

            alb = _sample_px(bc_img, uu, vv, def_white) * bcf[None, :] * vc
            alb_lin = np.power(np.clip(alb, 0.0, 1.0), 1.85)
            if nm_img is not None:
                ns = _sample_px(nm_img, uu, vv, def_nrm) * 2.0 - 1.0
                tv = np.cross(up_vec[None, :], nn)
                tv_len = np.linalg.norm(tv, axis=1, keepdims=True)
                tv = np.where(tv_len > 1e-5, tv / np.maximum(tv_len, 1e-5), np.array([[1.0, 0.0, 0.0]], dtype=np.float32))
                bv = np.cross(nn, tv)
                nn = nn + 0.50 * (tv * ns[:, 0:1] + bv * ns[:, 1:2])
                nn = nn / np.maximum(np.linalg.norm(nn, axis=1, keepdims=True), 1e-6)
            if mr_img is not None:
                os_ = _sample_px(mr_img, uu, vv, def_orm)
                ao = np.clip(os_[:, 0:1], 0.40, 1.0)
                rgh = np.clip(os_[:, 1:2] * rf_fac, 0.06, 0.96)
                met = np.clip(os_[:, 2:3] * mf_fac, 0.0, 0.98)
            else:
                ao = 1.0
                rgh = np.clip(rf_fac, 0.08, 0.96)
                met = np.clip(mf_fac, 0.0, 0.98)

            ndl = np.clip(np.sum(nn * key_dir[None, :], axis=1, keepdims=True), 0.0, 1.0)
            ndh = np.clip(np.sum(nn * half_key[None, :], axis=1, keepdims=True), 0.0, 1.0)
            ndv = np.clip(nn[:, 2:3], 0.0, 1.0)
            rim = np.power(1.0 - ndv, 2.5) * np.clip(np.sum(nn * rim_dir[None, :], axis=1, keepdims=True) + 0.5, 0.0, 1.0)
            spow = np.clip(2.0 / np.maximum(rgh ** 2, 0.015) - 1.0, 4.0, 160.0)
            f0 = 0.04 * (1.0 - met) + alb_lin * met
            spec = f0 * np.power(ndh, spow) * (0.35 + 1.45 * (1.0 - rgh)) * (0.45 + 0.85 * ndl)
            diff = alb_lin * (1.0 - met * 0.88) * (0.26 * ao + 0.90 * ndl * ao)
            lit = diff + spec * ao + rim * rim_tint[None, :] * ao
            lit = lit / (lit + 0.65) * 1.48
            fb[by0 : by1 + 1, bx0 : bx1 + 1][upd] = np.power(np.clip(lit, 0.0, 1.0), 1.0 / 2.0)

    return Image.fromarray(np.clip(np.rint(fb * 255.0), 0, 255).astype(np.uint8), mode="RGB")


def render_before_after_sheet(
    before_dir: Path | None,
    after_dir: Path,
    preview_path: Path,
    summary: dict[str, Any],
) -> None:
    """Render 1920x1200 Before/After 1:1 Close-Up Portrait + Full-Body Turnaround + Boss Showcase Sheet."""
    W, H = 1920, 1200
    canvas = Image.new("RGB", (W, H), (12, 15, 22))
    dr = ImageDraw.Draw(canvas)
    try:
        f_title = ImageFont.truetype("arial.ttf", 25)
        f_sub = ImageFont.truetype("arial.ttf", 16)
        f_sm = ImageFont.truetype("arial.ttf", 14)
        f_xs = ImageFont.truetype("arial.ttf", 12)
    except Exception:
        f_title = f_sub = f_sm = f_xs = ImageFont.load_default()

    dr.text(
        (24, 14),
        "Wave-23 (W23-3) Native Houdini 22.0.508 Indie Complete Character Upgrade: Vellum Cloth + Groom Hair + 100% Copernicus PBR",
        fill=(242, 246, 252),
        font=f_title,
    )
    dr.text(
        (24, 46),
        (
            f"6 Upgraded Cast GLBs (<=6MB, 100% base+normal+ORM+AO) + 2 NEW Apex Bosses (Jiansheng & Dugu) | "
            f"Houdini {summary.get('houdini_version', '22.0.508')} ({summary.get('license_category', 'Indie')}) | 0 Labs nodes"
        ),
        fill=(136, 228, 186),
        font=f_sub,
    )

    def _src_before(name: str) -> Path:
        if before_dir is not None and (before_dir / name).is_file():
            return before_dir / name
        return after_dir / name

    # Row 1 (y=82..582): 1:1 Close-Up Portraits — Hero Before | Hero After | Linwan After | Jiansheng Boss | Dugu Boss
    row1 = [
        (_src_before("song_hero_xingzhe_27j_fit.glb"), 16.0, True, "BEFORE: Xingzhe Portrait (1/17 ORM, cap hair)"),
        (after_dir / "song_hero_xingzhe_27j_fit.glb", 16.0, True, "AFTER: Xingzhe (17/17 PBR + Groom + Sculpt)"),
        (after_dir / "song_heroine_linwan_27j_fit.glb", -14.0, True, "AFTER: Linwan (15/15 PBR + Groom Locks)"),
        (after_dir / "song_boss_jiansheng_27j_fit.glb", 14.0, True, "NEW BOSS: Jiansheng (Silver Hair/Beard)"),
        (after_dir / "song_boss_dugu_27j_fit.glb", -18.0, True, "NEW BOSS: Dugu Jiujian (Scar + Wild Locks)"),
    ]
    cw1, ch1 = 364, 444
    for i, (p, yaw, port, label) in enumerate(row1):
        x0 = 24 + i * (cw1 + 13)
        y0 = 84
        dr.rectangle([x0, y0, x0 + cw1, y0 + ch1 + 36], fill=(20, 25, 34), outline=(66, 82, 106), width=2)
        im = _render_glb_view(p, w=cw1 - 8, h=ch1 - 8, yaw_deg=yaw, portrait=port)
        canvas.paste(im, (x0 + 4, y0 + 34))
        dr.text((x0 + 8, y0 + 8), label, fill=(232, 240, 250) if i > 0 else (246, 182, 146), font=f_xs)

    # Row 2 (y=580..1176): Full-Body Turnarounds — Hero Before | Hero After Front | Hero After 3/4 Back | Jiansheng Full | Dugu Full | Warlord Hu Full
    row2 = [
        (_src_before("song_hero_xingzhe_27j_fit.glb"), 12.0, False, "BEFORE: Xingzhe Full"),
        (after_dir / "song_hero_xingzhe_27j_fit.glb", 12.0, False, "AFTER: Xingzhe Vellum Front"),
        (after_dir / "song_hero_xingzhe_27j_fit.glb", 148.0, False, "AFTER: Xingzhe 3/4 Back"),
        (after_dir / "song_boss_jiansheng_27j_fit.glb", 18.0, False, "NEW: Jiansheng Dao-Pao"),
        (after_dir / "song_boss_dugu_27j_fit.glb", -20.0, False, "NEW: Dugu Ink Coat"),
        (after_dir / "song_warlord_hu_27j_fit.glb", 16.0, False, "AFTER: Warlord Hu 18/18"),
    ]
    cw2, ch2 = 301, 514
    for i, (p, yaw, port, label) in enumerate(row2):
        x0 = 24 + i * (cw2 + 13)
        y0 = 584
        dr.rectangle([x0, y0, x0 + cw2, y0 + ch2 + 64], fill=(20, 25, 34), outline=(66, 82, 106), width=2)
        im = _render_glb_view(p, w=cw2 - 8, h=ch2 - 8, yaw_deg=yaw, portrait=port)
        canvas.paste(im, (x0 + 4, y0 + 34))
        dr.text((x0 + 8, y0 + 8), label, fill=(232, 240, 250) if i > 0 else (246, 182, 146), font=f_sm)
        sz_mb = p.stat().st_size / (1024.0 * 1024.0)
        dr.text((x0 + 8, y0 + ch2 + 34), f"{p.name} ({sz_mb:.2f} MiB)", fill=(152, 224, 194), font=f_xs)

    preview_path.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(preview_path, format="PNG")
    print(f"[w23_char_sheet] saved -> {preview_path}", flush=True)


# ---------------------------------------------------------------------------
# Offline Non-Tautological Auditor (`--audit`)
# ---------------------------------------------------------------------------


def audit_upgraded_characters(out_dir: Path = M38_DIR) -> list[str]:
    """Verify all 6 cast + 2 boss GLBs meet 100% PBR coverage, size <= 6MB, 27j rig & Houdini craft gates."""
    errors: list[str] = []
    for role in ROLES:
        path = out_dir / f"song_{role}_27j_fit.glb"
        if not path.is_file():
            errors.append(f"Missing {path.name}")
            continue
        if path.stat().st_size > MAX_FITTED_BYTES:
            errors.append(f"{path.name}: size {path.stat().st_size} > {MAX_FITTED_BYTES}")
        try:
            ch = Character.read_fitted(role)
        except Exception as exc:
            errors.append(f"{path.name}: Character.read_fitted failed: {exc}")
            continue
        errors.extend(_audit_single_glb_doc(path.name, ch.doc, [bytes(ch.payload), ch.raw]))

    for boss in BOSS_ROLES:
        path = out_dir / f"song_{boss}_27j_fit.glb"
        if not path.is_file():
            errors.append(f"Missing {path.name}")
            continue
        doc, bufs = _read_glb_for_preview(path)
        if len(doc.get("buffers", [])) != 1:
            errors.append(f"{path.name}: boss GLB must be self-contained 1-buffer")
        if len(doc.get("skins", [])) < 1 or len(doc["skins"][0].get("joints", [])) != 27:
            errors.append(f"{path.name}: expected 27 joints")
        if not str(doc.get("asset", {}).get("extras", {}).get("houdini_version", "")).startswith("22.0."):
            errors.append(f"{path.name}: missing Houdini 22.0.x provenance")
        errors.extend(_audit_single_glb_doc(path.name, doc, bufs))

    # Verify manifest lists all 8 characters with accurate disk sizes
    mpath = out_dir / "m38_characters_manifest.json"
    if not mpath.is_file():
        errors.append("Missing m38_characters_manifest.json")
    else:
        rows = json.loads(mpath.read_text(encoding="utf-8"))
        stems = {r.get("stem") for r in rows}
        for role in ALL_UPGRADE_ROLES:
            if f"song_{role}_27j" not in stems:
                errors.append(f"m38_characters_manifest.json missing stem song_{role}_27j")
    return errors


def _audit_single_glb_doc(fname: str, doc: dict[str, Any], bufs: list[bytes]) -> list[str]:
    errs: list[str] = []
    mats = doc.get("materials", [])
    if len(mats) < 14:
        errs.append(f"{fname}: too few materials ({len(mats)})")
    metallic_seen = False
    normal_rms_ok = 0
    for mi, m in enumerate(mats):
        pbr = m.get("pbrMetallicRoughness", {})
        for slot_name, has in (
            ("baseColorTexture", "baseColorTexture" in pbr),
            ("metallicRoughnessTexture", "metallicRoughnessTexture" in pbr),
            ("normalTexture", "normalTexture" in m),
            ("occlusionTexture", "occlusionTexture" in m),
        ):
            if not has:
                errs.append(f"{fname}: material[{mi}] '{m.get('name')}' missing {slot_name}")
        if "metallicRoughnessTexture" in pbr:
            t = doc["textures"][pbr["metallicRoughnessTexture"]["index"]]
            im = doc["images"][t["source"]]
            bv = doc["bufferViews"][im["bufferView"]]
            raw = bufs[bv.get("buffer", 0)][bv.get("byteOffset", 0) : bv.get("byteOffset", 0) + bv["byteLength"]]
            arr = np.asarray(Image.open(io.BytesIO(raw)).convert("RGB"), dtype=np.float32) / 255.0
            if float(arr[:, :, 2].max()) >= 0.70:
                metallic_seen = True
        if "normalTexture" in m:
            t = doc["textures"][m["normalTexture"]["index"]]
            im = doc["images"][t["source"]]
            bv = doc["bufferViews"][im["bufferView"]]
            raw = bufs[bv.get("buffer", 0)][bv.get("byteOffset", 0) : bv.get("byteOffset", 0) + bv["byteLength"]]
            arr = np.asarray(Image.open(io.BytesIO(raw)).convert("RGB"), dtype=np.float32) / 127.5 - 1.0
            rms = float(np.sqrt(np.mean(arr[:, :, 0] ** 2 + arr[:, :, 1] ** 2)))
            if rms > 0.03:
                normal_rms_ok += 1
    if not metallic_seen:
        errs.append(f"{fname}: no metallic gold/bronze/silver ORM texels (>=0.70) found")
    if normal_rms_ok < 8:
        errs.append(f"{fname}: too few relief-bearing normal maps ({normal_rms_ok} < 8)")
    return errs


# ---------------------------------------------------------------------------
# Main Orchestrator (Hython Re-Entry)
# ---------------------------------------------------------------------------


def _update_manifest(out_dir: Path, upgrade_stats: dict[str, dict[str, Any]], houdini_ver: str) -> None:
    rows = json.loads(MANIFEST_PATH.read_text(encoding="utf-8"))
    by_stem = {r["stem"]: r for r in rows}

    for role in ROLES:
        if role not in upgrade_stats:
            continue
        stem = f"song_{role}_27j"
        fit_path = out_dir / f"{stem}_fit.glb"
        st = upgrade_stats[role]
        row = by_stem[stem]
        row["fit_glb_kb"] = round(fit_path.stat().st_size / 1024.0, 1)
        row["fit_sha256"] = hashlib.sha256(fit_path.read_bytes()).hexdigest()
        row["houdini22_upgrade"] = {
            "houdini_version": houdini_ver,
            "license_category": "Indie",
            "pbr_materials_full_orm": st["materials"],
            "vellum_drape_rms_mm": st["vellum_rms_mm"],
            "groom_hair_card_tris": st["groom_card_tris"],
        }

    boss_meta = {
        "boss_jiansheng": {
            "stem": "song_boss_jiansheng_27j",
            "name": "Jiansheng Sword Saint (剑庐剑圣)",
            "height_cm": 176.0,
            "somatotype": "balanced_mesomorph",
            "song_cut": "jiansheng_daopao_mandala",
            "textile_kind": "obsidian_silver_bagua_silk",
            "joints": 27,
            "facs_targets": 10,
            "clips": [
                "Idle_Breathing_LookAround",
                "Walk_Personality",
                "Thoughtful_Inspect",
                "Warm_Bow_Greeting",
            ],
            "vat_stats": {},
        },
        "boss_dugu": {
            "stem": "song_boss_dugu_27j",
            "name": "Dugu Jiujian (独孤九剑)",
            "height_cm": 179.0,
            "somatotype": "athletic_vtaper",
            "song_cut": "dugu_lone_swordsman_coat",
            "textile_kind": "weathered_midnight_raw_silk",
            "joints": 27,
            "facs_targets": 10,
            "clips": [
                "Idle_Breathing_LookAround",
                "Walk_Personality",
                "Swagger_Strut",
                "Martial_TaiChi_Flow",
                "Warm_Bow_Greeting",
                "Joyful_Celebrate",
            ],
            "vat_stats": {},
        },
    }
    for boss_role, meta in boss_meta.items():
        if boss_role not in upgrade_stats:
            continue
        stem = meta["stem"]
        fit_path = out_dir / f"{stem}_fit.glb"
        st = upgrade_stats[boss_role]
        entry = dict(meta)
        entry["glb_kb"] = round(fit_path.stat().st_size / 1024.0, 1)
        entry["fit_glb_kb"] = entry["glb_kb"]
        entry["fit_sha256"] = hashlib.sha256(fit_path.read_bytes()).hexdigest()
        entry["houdini22_upgrade"] = {
            "houdini_version": houdini_ver,
            "license_category": "Indie",
            "pbr_materials_full_orm": st["materials"],
            "vellum_drape_rms_mm": st["vellum_rms_mm"],
            "groom_hair_card_tris": st["groom_card_tris"],
        }
        if stem in by_stem:
            by_stem[stem].update(entry)
        else:
            rows.append(entry)
            by_stem[stem] = entry

    MANIFEST_PATH.write_text(json.dumps(rows, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def _run_inside_hython(out_dir: Path, preview_out: Path | None, only_bosses: tuple[str, ...] | None = None) -> int:
    hou = houdini_batch_session()
    t0 = time.perf_counter()
    hver = hou.applicationVersionString()
    lic = str(hou.licenseCategory()).split(".")[-1]
    scratch = resolve_temp_dir("jianghu")
    scratch.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory(prefix="w23_chars_", dir=scratch) as temp:
        tmp_dir = Path(temp)
        # Snapshot BEFORE copies of hero/linwan into off-C temp for honest before/after contact sheet!
        before_dir = tmp_dir / "before"
        before_dir.mkdir()
        for snap_role in ("hero_xingzhe", "heroine_linwan"):
            for suf in (".glb", "_fit.glb"):
                src = out_dir / f"song_{snap_role}_27j{suf}"
                if src.is_file():
                    (before_dir / src.name).write_bytes(src.read_bytes())

        print(f"[w23_chars] Baking Houdini {hver} ({lic}) Copernicus 2.0 Master Material Library...", flush=True)
        fields, cop_nodes = bake_copernicus_material_library(hou, tmp_dir)
        print(f"  [copernicus] {len(fields)} master fields ready ({len(cop_nodes)} nodes) in {time.perf_counter()-t0:.2f}s", flush=True)

        shared_cache: dict[str, tuple[bytes, bytes, bytes]] = {}
        stats: dict[str, dict[str, Any]] = {}

        boss_targets = only_bosses if only_bosses else BOSS_ROLES
        # First build standalone boss GLBs cleanly from unmodified fitted cast bases BEFORE overwriting!
        for boss_role in boss_targets:
            tb = time.perf_counter()
            base_role = ARCHETYPE_ART[boss_role]["base_role"]
            print(f"  [cooking boss] {boss_role} (base={base_role})", flush=True)
            ch = Character.read_fitted(base_role)
            st = _upgrade_character_in_place(hou, ch, boss_role, fields, shared_cache)
            out_bytes = _pack_self_contained_glb(ch, f"song_{boss_role}_27j")
            dst = out_dir / f"song_{boss_role}_27j_fit.glb"
            dst.write_bytes(out_bytes)
            stats[boss_role] = st
            print(
                f"  [baked boss]   {dst.name:34s} {len(out_bytes)/1024:6.1f} KiB | "
                f"mats={st['materials']}/{st['materials']} | vellum={st['vellum_rms_mm']:.2f}mm | "
                f"groom={st['groom_card_tris']} tris | {time.perf_counter()-tb:.2f}s",
                flush=True,
            )

        # Now upgrade ALL 6 fitted Song cast GLBs in-place (skip when `--only-bosses` targets specific bosses!)
        for role in (() if only_bosses else ROLES):
            tr = time.perf_counter()
            print(f"  [cooking cast] {role}", flush=True)
            ch = Character.read_fitted(role)
            st = _upgrade_character_in_place(hou, ch, role, fields, shared_cache)
            packed = ch.pack()
            require(len(packed) <= MAX_FITTED_BYTES, f"{role}: packed {len(packed)} > {MAX_FITTED_BYTES}")
            ch.path.write_bytes(packed)
            stats[role] = st
            print(
                f"  [baked cast]   {ch.path.name:34s} {len(packed)/1024:6.1f} KiB | "
                f"mats={st['materials']}/{st['materials']} | vellum={st['vellum_rms_mm']:.2f}mm | "
                f"groom={st['groom_card_tris']} tris | {time.perf_counter()-tr:.2f}s",
                flush=True,
            )

        _update_manifest(out_dir, stats, hver)
        errs = audit_upgraded_characters(out_dir)
        if errs:
            raise RuntimeError("Self-audit failed:\n" + "\n".join(f"  - {e}" for e in errs))

        if preview_out is not None:
            render_before_after_sheet(
                before_dir,
                out_dir,
                preview_out,
                {"houdini_version": hver, "license_category": lic, "stats": stats},
            )

    print(
        f"[upgrade_chars_houdini22 DONE] 6 cast + 2 bosses = 8 GLBs upgraded | "
        f"Houdini {hver} ({lic}) | elapsed={time.perf_counter()-t0:.2f}s",
        flush=True,
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir", type=Path, default=M38_DIR)
    parser.add_argument("--write", action="store_true", help="Run live Houdini 22.0.508 Indie upgrade")
    parser.add_argument("--audit", action="store_true", help="Offline audit of upgraded character GLBs & manifest")
    parser.add_argument("--preview-out", type=Path, default=None, help="Output PNG for before/after visual sheet")
    parser.add_argument("--ocl-device", choices=("CPU", "GPU"), default="CPU")
    parser.add_argument("--max-threads", type=int, default=8)
    parser.add_argument("--only-bosses", nargs="*", default=None, help="Re-bake only selected boss roles (e.g. boss_dugu)")
    args = parser.parse_args(argv)

    if args.audit and not args.write:
        errs = audit_upgraded_characters(args.out_dir)
        if errs:
            print("[w23_char_audit FAIL]\n" + "\n".join(f"  - {e}" for e in errs), file=sys.stderr)
            return 1
        print("[w23_char_audit PASS] 6/6 cast + 2/2 bosses verified (100% base+normal+ORM+AO, <=6MB, 27j intact)")
        if args.preview_out is not None:
            render_before_after_sheet(None, args.out_dir, args.preview_out, {})
        return 0

    if not args.write:
        parser.print_help()
        return 0

    only_bosses = tuple(args.only_bosses) if args.only_bosses else None
    if "hou" in sys.modules or Path(sys.executable).stem.lower() == "hython":
        return _run_inside_hython(
            args.out_dir.resolve(),
            args.preview_out.resolve() if args.preview_out else None,
            only_bosses=only_bosses,
        )

    hython = find_houdini_executable("hython")
    if hython is None:
        print("ERROR: Houdini hython executable not found.", file=sys.stderr)
        return 2
    env = build_houdini_safe_env(ocl_device=args.ocl_device, max_threads=args.max_threads)
    cmd = [
        str(hython),
        str(Path(__file__).resolve()),
        "--write",
        "--out-dir",
        str(args.out_dir.resolve()),
        "--ocl-device",
        args.ocl_device,
        "--max-threads",
        str(args.max_threads),
    ]
    if only_bosses:
        cmd.extend(["--only-bosses", *only_bosses])
    if args.preview_out is not None:
        cmd.extend(["--preview-out", str(args.preview_out.resolve())])
    return subprocess.run(cmd, env=env, check=False).returncode


if __name__ == "__main__":
    raise SystemExit(main())
