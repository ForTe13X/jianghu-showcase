#!/usr/bin/env python3
"""Wave-23 (`M131`) Track `W23-2` — Native Houdini 22.0.508 Indie 3D Boss VFX Mesh & Copernicus Ground Map Baker.

Uses 100% NATIVE SideFX Houdini 22.0.508 Indie SOPs + Copernicus 2.0 + `rop_gltf`
(ZERO SideFX Labs dependencies, ZERO `C:` writes, portable `tools/art/tool_paths.py`,
`build_houdini_safe_env(ocl_device="CPU", max_threads=8)`) to sculpt, export, and audit
all 10 Contract A 3D boss VFX GLBs (`<= 8.0 MiB` total budget) + `boss_vfx_3d_manifest.json`
+ 2 linear `512x512` RGBA8 ground telegraph maps (`strict 4px=0` border):

  3D GLBs (`rust/assets/vfx/boss_3d/`):
    1. `sculpted_song_jian.glb`       — Northern Song Jian (fuller, cloud-scroll bronze crossguard, cord grip, tassel)
    2. `calligraphic_slash_ribbon.glb`— Sweeping twisted 3D calligraphic ink-brush crescent ribbon + counter-whisp
    3. `molten_fissure_ridge.glb`     — Cleaved volcanic basalt rock slabs flanking a jagged magma-seam canyon cleft
    4. `spear_vortex_helix.glb`       — 3-strand logarithmic helical spear-vortex drill ribbons + fluted axial lance core
    5. `frost_crystal_lance.glb`      — Multi-faceted asymmetric hexagonal frost-crystal lance cluster & hoarfrost collar
    6. `whip_dragon_coil.glb`         — Sinuous coiled whip-lash helix with dorsal dragon-fin crest & ember ribbon
    7. `guqin_sonic_crescent.glb`     — 3-tier nested harmonic Chladni acoustic crescent blades & resonance ribs
    8. `vajra_bronze_bell_lattice.glb`— Open-lattice 8-rib Song bronze temple-bell dome, lotus crown & sound-rim
    9. `twin_dagger_ink_cross.glb`    — 3D cambered intersecting Cross-X twin-dagger ink arcs & flash needle shards
   10. `palm_dragon_spiral.glb`       — Twin ascending dragon-qi vortex helixes with dorsal crest scales & flared crown

  Copernicus 2.0 Ground Telegraph Maps (`rust/assets/vfx/boss_styles/`, 512x512 linear RGBA8, 4px=0 border):
    1. `calligraphy_ink_telegraph.png`— Song sumi-e dry-brush (`飞白`) sweeping calligraphic arc & splatter cues
    2. `cracked_earth_fissure.png`    — Branched tectonic fault cracks, fractured stone relief & narrow tension-core seam

Usage:
    python -B tools/art/bake_boss_vfx_3d_houdini22.py --write --ocl-device CPU --max-threads 8 [--preview-out <png>]
    python -B tools/art/bake_boss_vfx_3d_houdini22.py --audit [--preview-out <png>]
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass
import hashlib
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

from tools.art.tool_paths import (  # noqa: E402
    build_houdini_safe_env,
    find_houdini_executable,
    houdini_batch_session,
    resolve_temp_dir,
)

DEFAULT_MESH_DIR = REPO_ROOT / "rust" / "assets" / "vfx" / "boss_3d"
DEFAULT_TEX_DIR = REPO_ROOT / "rust" / "assets" / "vfx" / "boss_styles"
MANIFEST_NAME = "boss_vfx_3d_manifest.json"
MAX_TOTAL_GLB_MIB = 8.0
TEX_SIZE = 512
BORDER_PX = 4


@dataclass(frozen=True)
class BossMeshSpec:
    asset_id: str
    title: str
    styles: tuple[str, ...]
    material_name: str
    base_rgb: tuple[float, float, float]
    metallic: float
    roughness: float
    double_sided: bool
    axis_note: str
    min_tris: int
    max_tris: int


MESH_SPECS: tuple[BossMeshSpec, ...] = (
    BossMeshSpec(
        asset_id="sculpted_song_jian",
        title="Sculpted Song Jian (Fuller + Cloud Guard + Tassel)",
        styles=("Jiansheng", "DuguJiujian"),
        material_name="mat_song_forged_steel_bronze",
        base_rgb=(0.88, 0.90, 0.92),
        metallic=0.84,
        roughness=0.26,
        double_sided=False,
        axis_note="+Y blade (guard at Y=0, tip Y=+1.08m, pommel/tassel Y=-0.34m)",
        min_tris=400,
        max_tris=4500,
    ),
    BossMeshSpec(
        asset_id="calligraphic_slash_ribbon",
        title="Twisted 3D Calligraphic Slash Ribbon",
        styles=("DuguJiujian", "Jiansheng"),
        material_name="mat_vfx_calligraphic_ink_qi",
        base_rgb=(0.94, 0.94, 0.92),
        metallic=0.0,
        roughness=0.42,
        double_sided=True,
        axis_note="XZ sweeping 210-deg crescent centered forward +Z (r~1.45m)",
        min_tris=350,
        max_tris=4000,
    ),
    BossMeshSpec(
        asset_id="molten_fissure_ridge",
        title="Cleaved Basalt Molten Fissure Ridge",
        styles=("BawangKuangdao", "LeitingChui"),
        material_name="mat_vfx_basalt_fissure_stone",
        base_rgb=(0.92, 0.90, 0.88),
        metallic=0.0,
        roughness=0.78,
        double_sided=False,
        axis_note="+Z fault line Z=0..3.2m resting at Y=0 (ridge height ~0.85m)",
        min_tris=450,
        max_tris=5000,
    ),
    BossMeshSpec(
        asset_id="spear_vortex_helix",
        title="3-Strand Helical Spear Vortex Drill",
        styles=("BainiaoQiang",),
        material_name="mat_vfx_spear_wind_qi",
        base_rgb=(0.92, 0.95, 0.96),
        metallic=0.0,
        roughness=0.35,
        double_sided=True,
        axis_note="+Z tapered drill cone Z=0..2.8m (base r=0.58m -> tip r=0.04m)",
        min_tris=500,
        max_tris=4500,
    ),
    BossMeshSpec(
        asset_id="frost_crystal_lance",
        title="Faceted Hexagonal Frost Crystal Lance",
        styles=("HanshuangTieshan",),
        material_name="mat_vfx_glacial_frost_crystal",
        base_rgb=(0.88, 0.96, 1.00),
        metallic=0.0,
        roughness=0.18,
        double_sided=False,
        axis_note="+Y erupting crystal cluster Y=0..1.85m (base r~0.42m)",
        min_tris=220,
        max_tris=3500,
    ),
    BossMeshSpec(
        asset_id="whip_dragon_coil",
        title="Sinuous Coiled Whip-Lash Dragon Helix",
        styles=("ChilianRuanbian",),
        material_name="mat_vfx_cinnabar_whip_qi",
        base_rgb=(0.96, 0.88, 0.84),
        metallic=0.0,
        roughness=0.38,
        double_sided=True,
        axis_note="+Z forward coiling S-helix Z=0..2.9m (Y=0.1..1.25m)",
        min_tris=450,
        max_tris=4500,
    ),
    BossMeshSpec(
        asset_id="guqin_sonic_crescent",
        title="3-Tier Harmonic Guqin Sonic Crescent",
        styles=("TianmoBayinQin",),
        material_name="mat_vfx_ink_gold_acoustic_qi",
        base_rgb=(0.94, 0.92, 0.86),
        metallic=0.0,
        roughness=0.36,
        double_sided=True,
        axis_note="+Z traveling arched harmonic wave (span X=-1.25..1.25m)",
        min_tris=400,
        max_tris=4000,
    ),
    BossMeshSpec(
        asset_id="vajra_bronze_bell_lattice",
        title="Song Vajra Bronze Temple-Bell Open Lattice",
        styles=("XiangmoTiegon",),
        material_name="mat_vajra_temple_bronze_metal",
        base_rgb=(0.92, 0.82, 0.56),
        metallic=0.86,
        roughness=0.30,
        double_sided=False,
        axis_note="+Y upright open-lattice bell dome Y=0..2.25m (base r=1.35m)",
        min_tris=600,
        max_tris=5500,
    ),
    BossMeshSpec(
        asset_id="twin_dagger_ink_cross",
        title="3D Cambered Cross-X Twin Dagger Slash",
        styles=("YingmeiShuangbi",),
        material_name="mat_vfx_shadow_plum_ink_qi",
        base_rgb=(0.92, 0.96, 0.96),
        metallic=0.0,
        roughness=0.38,
        double_sided=True,
        axis_note="Cross-X angled +/-42 deg facing +Z (X=-1.1..1.1m, Y=-0.95..0.95m)",
        min_tris=320,
        max_tris=4000,
    ),
    BossMeshSpec(
        asset_id="palm_dragon_spiral",
        title="Twin Ascending Dragon-Qi Vortex Spiral",
        styles=("XianglongPalm", "LuoriBow"),
        material_name="mat_vfx_imperial_gold_dragon_qi",
        base_rgb=(0.96, 0.90, 0.78),
        metallic=0.0,
        roughness=0.34,
        double_sided=True,
        axis_note="+Y rising double-helix dragon vortex Y=0..2.6m (r~0.95m)",
        min_tris=500,
        max_tris=4500,
    ),
)

MESH_SPECS_BY_ID: dict[str, BossMeshSpec] = {s.asset_id: s for s in MESH_SPECS}

TEX_SPECS: tuple[tuple[str, str], ...] = (
    ("calligraphy_ink_telegraph", "Song Dry-Brush Calligraphic Telegraph"),
    ("cracked_earth_fissure", "Tectonic Cracked-Earth Fissure Map"),
)


# ---------------------------------------------------------------------------
# Numeric, GLB Binary & Image Helpers
# ---------------------------------------------------------------------------


def _sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    h.update(path.read_bytes())
    return h.hexdigest()


def _to_u8(arr: np.ndarray) -> np.ndarray:
    return np.clip(np.rint(np.clip(arr, 0.0, 1.0) * 255.0), 0, 255).astype(np.uint8)


def _smoothstep(edge0: float | np.ndarray, edge1: float | np.ndarray, x: np.ndarray) -> np.ndarray:
    t = np.clip((x - edge0) / np.maximum(edge1 - edge0, 1e-6), 0.0, 1.0)
    return (t * t * (3.0 - 2.0 * t)).astype(np.float32)


def _norm01(arr: np.ndarray, lo_pct: float = 0.5, hi_pct: float = 99.5) -> np.ndarray:
    lo = float(np.percentile(arr, lo_pct))
    hi = float(np.percentile(arr, hi_pct))
    return np.clip((arr - lo) / max(hi - lo, 1e-5), 0.0, 1.0).astype(np.float32)


def _load_f32(path: Path) -> np.ndarray:
    with Image.open(path) as im:
        return np.asarray(im.convert("RGBA"), dtype=np.float32) / 255.0


def _resize_f32(arr: np.ndarray, w: int, h: int) -> np.ndarray:
    if arr.shape[0] == h and arr.shape[1] == w:
        return arr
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


def _circular_zero_guard(sz: int, r_start: float = 0.84, r_end: float = 0.96, margin_px: int = BORDER_PX) -> np.ndarray:
    yy, xx = np.mgrid[0:sz, 0:sz].astype(np.float32)
    u = (xx + 0.5) / float(sz)
    v = (yy + 0.5) / float(sz)
    r = np.hypot(u * 2.0 - 1.0, v * 2.0 - 1.0)
    edge = np.minimum(np.minimum(u, 1.0 - u), np.minimum(v, 1.0 - v))
    m_edge = _smoothstep(margin_px / float(sz), (margin_px + 10) / float(sz), edge)
    m_rad = 1.0 - _smoothstep(r_start, r_end, r)
    g = (m_edge * m_rad).astype(np.float32)
    g[:margin_px, :] = 0.0
    g[-margin_px:, :] = 0.0
    g[:, :margin_px] = 0.0
    g[:, -margin_px:] = 0.0
    return g


def _parse_glb(path: Path) -> tuple[dict[str, Any], bytes]:
    data = path.read_bytes()
    if len(data) < 20 or data[:4] != b"glTF":
        raise ValueError(f"Not a valid GLB file: {path}")
    json_len, json_type = struct.unpack_from("<II", data, 12)
    if json_type != 0x4E4F534A:
        raise ValueError(f"Invalid GLB JSON chunk in {path}")
    gltf = json.loads(data[20 : 20 + json_len].decode("utf-8"))
    bin_off = 20 + json_len
    bin_data = b""
    if bin_off + 8 <= len(data):
        bin_len, bin_type = struct.unpack_from("<II", data, bin_off)
        if bin_type == 0x004E4942:
            bin_data = data[bin_off + 8 : bin_off + 8 + bin_len]
    return gltf, bin_data


def _write_glb(path: Path, gltf: dict[str, Any], bin_data: bytes) -> None:
    json_bytes = json.dumps(gltf, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    while len(json_bytes) % 4 != 0:
        json_bytes += b" "
    bin_padded = bin_data
    while len(bin_padded) % 4 != 0:
        bin_padded += b"\x00"
    total_len = 12 + 8 + len(json_bytes) + 8 + len(bin_padded)
    header = struct.pack("<4sII", b"glTF", 2, total_len)
    j_hdr = struct.pack("<II", len(json_bytes), 0x4E4F534A)
    b_hdr = struct.pack("<II", len(bin_padded), 0x004E4942)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(header + j_hdr + json_bytes + b_hdr + bin_padded)


def _read_accessor(gltf: dict[str, Any], bin_data: bytes, acc_idx: int) -> np.ndarray:
    acc = gltf["accessors"][acc_idx]
    bv = gltf["bufferViews"][acc["bufferView"]]
    comp_map = {5120: np.int8, 5121: np.uint8, 5122: np.int16, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
    type_n = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}
    dtype = comp_map[acc["componentType"]]
    ncomp = type_n[acc["type"]]
    count = int(acc["count"])
    off = int(bv.get("byteOffset", 0)) + int(acc.get("byteOffset", 0))
    stride = bv.get("byteStride")
    elem_bytes = np.dtype(dtype).itemsize * ncomp
    if stride is None or stride == elem_bytes:
        arr = np.frombuffer(bin_data, dtype=dtype, count=count * ncomp, offset=off)
        out = arr.reshape((count, ncomp)) if ncomp > 1 else arr
    else:
        rows = [
            np.frombuffer(bin_data, dtype=dtype, count=ncomp, offset=off + i * stride)
            for i in range(count)
        ]
        out = np.stack(rows, axis=0)
    if acc.get("normalized") and dtype == np.uint8:
        out = out.astype(np.float32) / 255.0
    elif acc.get("normalized") and dtype == np.uint16:
        out = out.astype(np.float32) / 65535.0
    return out


def _sanitize_glb_material(path: Path, spec: BossMeshSpec) -> dict[str, Any]:
    """Keep Houdini-cooked binary mesh buffers untouched while ensuring clean glTF 2.0 PBR flags."""
    gltf, bin_data = _parse_glb(path)
    mats = gltf.get("materials") or []
    clean_mat: dict[str, Any] = {
        "name": spec.material_name,
        "pbrMetallicRoughness": {
            "baseColorFactor": [spec.base_rgb[0], spec.base_rgb[1], spec.base_rgb[2], 1.0],
            "metallicFactor": float(spec.metallic),
            "roughnessFactor": float(spec.roughness),
        },
        "alphaMode": "OPAQUE",
        "doubleSided": bool(spec.double_sided),
    }
    if mats:
        mats[0] = clean_mat
    else:
        gltf["materials"] = [clean_mat]
        for mesh in gltf.get("meshes", []):
            for prim in mesh.get("primitives", []):
                prim["material"] = 0
    gltf.pop("extensionsUsed", None)
    gltf.pop("extensionsRequired", None)
    _write_glb(path, gltf, bin_data)
    return _inspect_glb_metrics(path)


def _inspect_glb_metrics(path: Path) -> dict[str, Any]:
    gltf, bin_data = _parse_glb(path)
    meshes = gltf.get("meshes", [])
    if not meshes:
        raise ValueError(f"GLB has 0 meshes: {path}")
    total_verts = 0
    total_tris = 0
    all_pos: list[np.ndarray] = []
    has_normal = True
    has_uv = True
    has_color = True
    for mesh in meshes:
        for prim in mesh.get("primitives", []):
            attrs = prim.get("attributes", {})
            if "POSITION" not in attrs:
                raise ValueError(f"Missing POSITION attribute in {path}")
            pos = _read_accessor(gltf, bin_data, attrs["POSITION"]).astype(np.float32)
            if not np.all(np.isfinite(pos)):
                raise ValueError(f"Non-finite POSITION values in {path}")
            all_pos.append(pos)
            total_verts += int(pos.shape[0])
            if "NORMAL" in attrs:
                nrm = _read_accessor(gltf, bin_data, attrs["NORMAL"]).astype(np.float32)
                if not np.all(np.isfinite(nrm)):
                    raise ValueError(f"Non-finite NORMAL values in {path}")
            else:
                has_normal = False
            if "TEXCOORD_0" in attrs:
                uv = _read_accessor(gltf, bin_data, attrs["TEXCOORD_0"]).astype(np.float32)
                if not np.all(np.isfinite(uv)):
                    raise ValueError(f"Non-finite TEXCOORD_0 values in {path}")
            else:
                has_uv = False
            if "COLOR_0" not in attrs:
                has_color = False
            if "indices" in prim:
                idx = _read_accessor(gltf, bin_data, prim["indices"])
                total_tris += int(idx.size // 3)
            else:
                total_tris += int(pos.shape[0] // 3)
    cat = np.concatenate(all_pos, axis=0)
    bmin = [round(float(v), 4) for v in cat.min(axis=0)]
    bmax = [round(float(v), 4) for v in cat.max(axis=0)]
    mats = gltf.get("materials", [])
    mat0 = mats[0] if mats else {}
    pbr = mat0.get("pbrMetallicRoughness", {})
    return {
        "disk_bytes": path.stat().st_size,
        "sha256": _sha256_file(path),
        "vertices": total_verts,
        "triangles": total_tris,
        "bbox_min": bmin,
        "bbox_max": bmax,
        "has_normal": has_normal,
        "has_uv": has_uv,
        "has_color": has_color,
        "material_name": mat0.get("name", ""),
        "metallic_factor": round(float(pbr.get("metallicFactor", 0.0)), 4),
        "roughness_factor": round(float(pbr.get("roughnessFactor", 0.5)), 4),
        "double_sided": bool(mat0.get("doubleSided", False)),
    }


# ---------------------------------------------------------------------------
# Native Houdini 22 SOP Helpers (Zero Labs, Pure Native SOPs + VEX + rop_gltf)
# ---------------------------------------------------------------------------


def _fresh_geo(hou: Any, name: str) -> Any:
    obj = hou.node("/obj")
    old = obj.node(name)
    if old is not None:
        old.destroy()
    geo = obj.createNode("geo", name)
    for ch in list(geo.children()):
        ch.destroy()
    return geo


def _make_wrangle(geo: Any, name: str, snippet: str, src: Any | None = None, run_over: int = 0) -> Any:
    """run_over: 0=detail, 1=primitives, 2=points."""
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


def _make_material_node(hou: Any, spec: BossMeshSpec) -> Any:
    mat_ctx = hou.node("/mat")
    old = mat_ctx.node(spec.material_name)
    if old is not None:
        old.destroy()
    sh = mat_ctx.createNode("principledshader::2.0", spec.material_name)
    sh.parmTuple("basecolor").set(spec.base_rgb)
    sh.parm("metallic").set(spec.metallic)
    sh.parm("rough").set(spec.roughness)
    sh.parm("basecolor_usePointColor").set(1)
    return sh


def _finalize_and_export_glb(
    hou: Any,
    geo: Any,
    src_node: Any,
    spec: BossMeshSpec,
    out_path: Path,
    *,
    cusp_angle: float = 55.0,
) -> tuple[dict[str, Any], list[str]]:
    """Triangulate, compute crisp normals, assign material, export via native Houdini `rop_gltf`."""
    div = geo.createNode("divide", "triangulate")
    div.setInput(0, src_node)
    div.parm("convex").set(1)

    nrm = geo.createNode("normal", "calc_normals")
    nrm.setInput(0, div)
    nrm.parm("type").set(0)  # vertices (honors cusp angle for faceted crystals & blade ridges)
    nrm.parm("cuspangle").set(cusp_angle)

    sh = _make_material_node(hou, spec)
    mat_sop = geo.createNode("material", "assign_mat")
    mat_sop.setInput(0, nrm)
    mat_sop.parm("shop_materialpath1").set(sh.path())

    rop = geo.createNode("rop_gltf", "export_glb")
    rop.setInput(0, mat_sop)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    rop.parm("outputfile").set(out_path.as_posix())
    rop.parm("exportmaterials").set(1)
    rop.parm("execute").pressButton()
    if errs := rop.errors():
        raise RuntimeError(f"rop_gltf failed for {spec.asset_id}: {' '.join(errs)}")
    node_types = sorted({n.type().name() for n in geo.children()})
    metrics = _sanitize_glb_material(out_path, spec)
    return metrics, node_types


def _ribbon_sweep_vex(
    backbone_expr: str,
    width_expr: str,
    thick_expr: str,
    twist_expr: str,
    color_expr: str,
    *,
    u_steps: int = 44,
    v_steps: int = 6,
    closed_profile: bool = False,
) -> str:
    """Native Houdini VEX detail generator emitting a clean swept 3D ribbon/blade surface with UVs & Cd."""
    if closed_profile:
        # Diamond / lenticular 3D airfoil cross-section around perimeter (clean solid tube/blade)
        return f"""
int nu = {u_steps};
int nv = {v_steps};
int pts[];
resize(pts, (nu + 1) * nv);
vector prev_t = set(0, 0, 1);
for (int i = 0; i <= nu; ++i) {{
    float u = float(i) / float(nu);
    float u_p = min(1.0, u + 0.002);
    float u_m = max(0.0, u - 0.002);
    vector P0, Pp, Pm;
    {{
        float t = u;
        {backbone_expr}
        P0 = pos;
    }}
    {{
        float t = u_p;
        {backbone_expr}
        Pp = pos;
    }}
    {{
        float t = u_m;
        {backbone_expr}
        Pm = pos;
    }}
    vector tang = normalize(Pp - Pm);
    if (length(tang) < 1e-5) tang = prev_t;
    prev_t = tang;
    vector up_ref = abs(tang.y) < 0.92 ? set(0, 1, 0) : set(1, 0, 0);
    vector side = normalize(cross(up_ref, tang));
    vector normal = normalize(cross(tang, side));
    float tw = {twist_expr};
    float cs = cos(tw), sn = sin(tw);
    vector s2 = side * cs + normal * sn;
    vector n2 = -side * sn + normal * cs;
    float w = {width_expr};
    float th = {thick_expr};
    for (int j = 0; j < nv; ++j) {{
        float ang = (float(j) / float(nv)) * 6.2831853;
        float cx = cos(ang);
        float cy = sin(ang);
        // Sculpted fuller-diamond profile: sharp edges at cx=+-1, crisp central ridge at cy=+-1
        float sx = cx * w;
        float sy = sign(cy) * pow(abs(cy), 0.72) * th;
        vector wp = P0 + s2 * sx + n2 * sy;
        int pt = addpoint(0, wp);
        float vcoord = float(j) / float(nv);
        setpointattrib(0, "uv", pt, set(u, vcoord, 0.0), "set");
        float edge_hl = abs(cx);
        vector col;
        {color_expr}
        setpointattrib(0, "Cd", pt, col, "set");
        pts[i * nv + j] = pt;
    }}
}}
for (int i = 0; i < nu; ++i) {{
    for (int j = 0; j < nv; ++j) {{
        int jn = (j + 1) % nv;
        int p00 = pts[i * nv + j];
        int p10 = pts[(i + 1) * nv + j];
        int p11 = pts[(i + 1) * nv + jn];
        int p01 = pts[i * nv + jn];
        int pr = addprim(0, "poly");
        addvertex(0, pr, p00);
        addvertex(0, pr, p10);
        addvertex(0, pr, p11);
        addvertex(0, pr, p01);
    }}
}}
"""
    # Open cambered 3D sweeping blade-ribbon with ridged spine camber
    return f"""
int nu = {u_steps};
int nv = {v_steps};
int pts[];
resize(pts, (nu + 1) * (nv + 1));
vector prev_t = set(0, 0, 1);
for (int i = 0; i <= nu; ++i) {{
    float u = float(i) / float(nu);
    float u_p = min(1.0, u + 0.002);
    float u_m = max(0.0, u - 0.002);
    vector P0, Pp, Pm;
    {{
        float t = u;
        {backbone_expr}
        P0 = pos;
    }}
    {{
        float t = u_p;
        {backbone_expr}
        Pp = pos;
    }}
    {{
        float t = u_m;
        {backbone_expr}
        Pm = pos;
    }}
    vector tang = normalize(Pp - Pm);
    if (length(tang) < 1e-5) tang = prev_t;
    prev_t = tang;
    vector up_ref = abs(tang.y) < 0.92 ? set(0, 1, 0) : set(1, 0, 0);
    vector side = normalize(cross(up_ref, tang));
    vector normal = normalize(cross(tang, side));
    float tw = {twist_expr};
    float cs = cos(tw), sn = sin(tw);
    vector s2 = side * cs + normal * sn;
    vector n2 = -side * sn + normal * cs;
    float w = {width_expr};
    float th = {thick_expr};
    for (int j = 0; j <= nv; ++j) {{
        float vf = float(j) / float(nv);
        float sv = (vf - 0.5) * 2.0; // -1 leading edge .. +1 trailing edge
        float camber = (1.0 - sv * sv) * th;
        vector wp = P0 + s2 * (sv * w) + n2 * camber;
        int pt = addpoint(0, wp);
        setpointattrib(0, "uv", pt, set(u, vf, 0.0), "set");
        float edge_hl = clamp(1.0 - vf * 1.4, 0.0, 1.0);
        vector col;
        {color_expr}
        setpointattrib(0, "Cd", pt, col, "set");
        pts[i * (nv + 1) + j] = pt;
    }}
}}
for (int i = 0; i < nu; ++i) {{
    for (int j = 0; j < nv; ++j) {{
        int p00 = pts[i * (nv + 1) + j];
        int p10 = pts[(i + 1) * (nv + 1) + j];
        int p11 = pts[(i + 1) * (nv + 1) + (j + 1)];
        int p01 = pts[i * (nv + 1) + (j + 1)];
        int pr = addprim(0, "poly");
        addvertex(0, pr, p00);
        addvertex(0, pr, p10);
        addvertex(0, pr, p11);
        addvertex(0, pr, p01);
    }}
}}
"""


# ---------------------------------------------------------------------------
# 10 Bespoke Native Houdini 22 3D Boss VFX Mesh Sculptors
# ---------------------------------------------------------------------------


def build_01_sculpted_song_jian(hou: Any, out_path: Path) -> tuple[dict[str, Any], list[str]]:
    """Northern Song forged Jian: fuller diamond blade, winged bronze cloud-scroll guard,
    cord-wrapped hilt, lobed pommel, and twin flowing silk tassels."""
    spec = MESH_SPECS_BY_ID["sculpted_song_jian"]
    geo = _fresh_geo(hou, "geo_song_jian")

    # 1. Forged Double-Edged Song Jian Blade with Central Spine Ridge & Twin Fullers (Y = 0.02..1.08 m)
    blade_vex = r"""
int nu = 36;
int nv = 12;
int pts[];
resize(pts, (nu + 1) * nv);
for (int i = 0; i <= nu; ++i) {
    float u = float(i) / float(nu);
    float y = 0.02 + u * 1.06;
    // Authentic Song Jian taper: broad forte (0.036m), subtle leaf waist, crisp tapered spear point
    float w = 0.036 * (1.0 - 0.24 * u) * (1.0 + 0.06 * sin(u * 3.14159));
    float tip_env = u > 0.84 ? pow(clamp((1.0 - u) / 0.16, 0.0, 1.0), 0.62) : 1.0;
    w *= tip_env;
    float th = 0.0115 * (1.0 - 0.42 * u) * tip_env;
    for (int j = 0; j < nv; ++j) {
        float ang = (float(j) / float(nv)) * 6.2831853;
        float cx = cos(ang);
        float cz = sin(ang);
        // Sculpted central spine ridge + subtle recessed twin fuller flutes along lower 72% of blade
        float absx = abs(cx);
        float fuller = (u < 0.74 && absx > 0.20 && absx < 0.56)
            ? 0.28 * sin(((absx - 0.20) / 0.36) * 3.14159) * (1.0 - u / 0.74)
            : 0.0;
        float sx = cx * w;
        float sz = sign(cz) * max(0.0004, (pow(abs(cz), 0.78) - fuller)) * th;
        int pt = addpoint(0, set(sx, y, sz));
        setpointattrib(0, "uv", pt, set(float(j) / float(nv), 0.28 + 0.72 * u, 0.0), "set");
        // Cold forged Song steel: razor bright silver edges, deeper slate-blue iron inside fuller
        float edge_bright = smooth(0.62, 0.98, absx);
        vector steel = lerp(set(0.58, 0.64, 0.70), set(0.95, 0.97, 1.00), edge_bright);
        steel *= (1.0 - fuller * 0.42);
        setpointattrib(0, "Cd", pt, steel, "set");
        pts[i * nv + j] = pt;
    }
}
for (int i = 0; i < nu; ++i) {
    for (int j = 0; j < nv; ++j) {
        int jn = (j + 1) % nv;
        int pr = addprim(0, "poly");
        addvertex(0, pr, pts[i * nv + j]);
        addvertex(0, pr, pts[(i + 1) * nv + j]);
        addvertex(0, pr, pts[(i + 1) * nv + jn]);
        addvertex(0, pr, pts[i * nv + jn]);
    }
}
int tip_pt = addpoint(0, set(0, 1.095, 0));
setpointattrib(0, "uv", tip_pt, set(0.5, 1.0, 0.0), "set");
setpointattrib(0, "Cd", tip_pt, set(0.98, 0.99, 1.0), "set");
for (int j = 0; j < nv; ++j) {
    int jn = (j + 1) % nv;
    int pr = addprim(0, "poly");
    addvertex(0, pr, pts[nu * nv + j]);
    addvertex(0, pr, tip_pt);
    addvertex(0, pr, pts[nu * nv + jn]);
}
"""
    blade = _make_wrangle(geo, "blade_fuller", blade_vex)

    # 2. Sculpted Song Cloud-Scroll Winged Bronze Crossguard (`云纹铜护手`, Y = -0.02..+0.045 m)
    guard_vex = r"""
int nu = 28;
int nv = 10;
int pts[];
resize(pts, (nu + 1) * nv);
for (int i = 0; i <= nu; ++i) {
    float u = float(i) / float(nu);
    float s = (u - 0.5) * 2.0; // -1..+1 wingtip to wingtip
    float ax = abs(s);
    // Classic Song V-winged guard sweeping upward toward blade with bolder scroll curl tips
    float x = s * 0.118;
    float y = 0.008 + 0.038 * pow(ax, 1.50) - 0.014 * pow(max(0.0, ax - 0.72) / 0.28, 2.0);
    float ry = (0.026 - 0.010 * ax) * (1.0 + 0.25 * (1.0 - smooth(0.0, 0.30, ax)));
    float rz = (0.024 - 0.009 * ax) * (1.0 + 0.20 * sin(ax * 6.28318));
    for (int j = 0; j < nv; ++j) {
        float ang = (float(j) / float(nv)) * 6.2831853;
        float cy = cos(ang) * ry;
        float cz = sin(ang) * rz;
        int pt = addpoint(0, set(x, y + cy, cz));
        setpointattrib(0, "uv", pt, set(u, 0.22 + 0.05 * (float(j) / float(nv)), 0.0), "set");
        float rim = 0.65 + 0.35 * abs(sin(ang));
        vector bronze = set(0.82 * rim, 0.64 * rim, 0.32 * rim);
        setpointattrib(0, "Cd", pt, bronze, "set");
        pts[i * nv + j] = pt;
    }
}
for (int i = 0; i < nu; ++i) {
    for (int j = 0; j < nv; ++j) {
        int jn = (j + 1) % nv;
        int pr = addprim(0, "poly");
        addvertex(0, pr, pts[i * nv + j]);
        addvertex(0, pr, pts[(i + 1) * nv + j]);
        addvertex(0, pr, pts[(i + 1) * nv + jn]);
        addvertex(0, pr, pts[i * nv + jn]);
    }
}
"""
    guard = _make_wrangle(geo, "cloud_bronze_guard", guard_vex)

    # 3. Fluted Cord-Wrapped Hilt + Lobed Song Bronze Pommel (`剑柄 + 剑首`, Y = -0.22..0.0 m)
    hilt_vex = r"""
int nu = 22;
int nv = 10;
int pts[];
resize(pts, (nu + 1) * nv);
for (int i = 0; i <= nu; ++i) {
    float u = float(i) / float(nu);
    float y = -0.225 + u * 0.225;
    int is_pommel = u < 0.24 ? 1 : 0;
    float rx, rz;
    vector col;
    if (is_pommel) {
        float pu = u / 0.24;
        float bulb = sin(pu * 3.14159);
        rx = 0.014 + 0.016 * bulb;
        rz = 0.012 + 0.013 * bulb;
        col = set(0.84, 0.66, 0.34);
    } else {
        float hu = (u - 0.24) / 0.76;
        float cord = 1.0 + 0.09 * sin(hu * 7.0 * 6.28318);
        rx = (0.0165 - 0.002 * sin(hu * 3.14159)) * cord;
        rz = (0.0120 - 0.0015 * sin(hu * 3.14159)) * cord;
        float wrap_v = 0.85 + 0.15 * sin(hu * 7.0 * 6.28318);
        col = set(0.22 * wrap_v, 0.19 * wrap_v, 0.17 * wrap_v);
    }
    for (int j = 0; j < nv; ++j) {
        float ang = (float(j) / float(nv)) * 6.2831853;
        float lobe = is_pommel ? (1.0 + 0.08 * cos(ang * 4.0)) : 1.0;
        int pt = addpoint(0, set(cos(ang) * rx * lobe, y, sin(ang) * rz * lobe));
        setpointattrib(0, "uv", pt, set(float(j) / float(nv), 0.05 + 0.17 * u, 0.0), "set");
        setpointattrib(0, "Cd", pt, col, "set");
        pts[i * nv + j] = pt;
    }
}
for (int i = 0; i < nu; ++i) {
    for (int j = 0; j < nv; ++j) {
        int jn = (j + 1) % nv;
        int pr = addprim(0, "poly");
        addvertex(0, pr, pts[i * nv + j]);
        addvertex(0, pr, pts[(i + 1) * nv + j]);
        addvertex(0, pr, pts[(i + 1) * nv + jn]);
        addvertex(0, pr, pts[i * nv + jn]);
    }
}
"""
    hilt = _make_wrangle(geo, "cord_hilt_pommel", hilt_vex)

    # 4. Flowing Twin Song Silk Tassel Ribbons (`剑穗`, Y = -0.22..-0.40 m)
    tassel_a = _make_wrangle(
        geo,
        "silk_tassel_a",
        _ribbon_sweep_vex(
            backbone_expr="vector pos = set(0.024 * sin(t * 4.4) + 0.012 * t, -0.225 - t * 0.175, 0.024 * t * t + 0.014 * cos(t * 5.0));",
            width_expr="0.010 + 0.014 * sin(u * 3.14159)",
            thick_expr="0.004",
            twist_expr="u * 1.2",
            color_expr="col = lerp(set(0.80, 0.26, 0.18), set(0.92, 0.74, 0.38), u);",
            u_steps=16,
            v_steps=3,
            closed_profile=False,
        ),
    )
    tassel_b = _make_wrangle(
        geo,
        "silk_tassel_b",
        _ribbon_sweep_vex(
            backbone_expr="vector pos = set(-0.022 * sin(t * 3.9) - 0.014 * t, -0.225 - t * 0.155, -0.020 * t * t + 0.012 * sin(t * 5.5));",
            width_expr="0.008 + 0.012 * sin(u * 3.14159)",
            thick_expr="0.003",
            twist_expr="-u * 1.1",
            color_expr="col = lerp(set(0.74, 0.22, 0.16), set(0.86, 0.68, 0.34), u);",
            u_steps=14,
            v_steps=3,
            closed_profile=False,
        ),
    )

    merge = geo.createNode("merge", "merge_jian")
    for idx, n in enumerate((blade, guard, hilt, tassel_a, tassel_b)):
        merge.setInput(idx, n)
    return _finalize_and_export_glb(hou, geo, merge, spec, out_path, cusp_angle=38.0)


def build_02_calligraphic_slash_ribbon(hou: Any, out_path: Path) -> tuple[dict[str, Any], list[str]]:
    """Sweeping twisted 3D calligraphic ink-brush crescent ribbon + fine silver counter-whisp."""
    spec = MESH_SPECS_BY_ID["calligraphic_slash_ribbon"]
    geo = _fresh_geo(hou, "geo_calligraphic_slash")

    main_vex = _ribbon_sweep_vex(
        backbone_expr="""
        float a = (-1.85 + t * 3.65); // 209-deg arc centered forward +Z
        float r = 1.38 + 0.22 * sin(t * 3.14159) - 0.18 * pow(t, 2.2);
        float y = 0.24 * sin(t * 3.14159 - 0.45) + 0.08 * sin(t * 9.4247);
        vector pos = set(sin(a) * r, y, cos(a) * r);
        """,
        width_expr="(0.018 + 0.42 * pow(sin(u * 3.14159), 0.72)) * (1.0 - 0.22 * sin(u * 18.0) * pow(u, 2.0))",
        thick_expr="0.085 * sin(u * 3.14159)",
        twist_expr="-0.28 + u * 0.92 + 0.22 * sin(u * 6.28318)",
        color_expr="""
        // High-contrast Song pine-soot ink body with razor luminous silver-gold cutting edge!
        vector ink = set(0.07, 0.09, 0.13);
        vector slate = set(0.24, 0.30, 0.36);
        vector edge = set(0.96, 0.92, 0.76);
        float tip_boost = pow(sin(u * 3.14159), 0.42);
        float sharp_edge = pow(clamp(1.0 - vf * 3.2, 0.0, 1.0), 1.35);
        col = lerp(lerp(ink, slate, edge_hl * 0.55), edge, sharp_edge * tip_boost);
        """,
        u_steps=56,
        v_steps=8,
        closed_profile=False,
    )
    main_arc = _make_wrangle(geo, "main_brush_arc", main_vex)

    whisp_vex = _ribbon_sweep_vex(
        backbone_expr="""
        float a = (-1.55 + t * 3.45);
        float r = 1.62 + 0.16 * cos(t * 4.5);
        float y = -0.14 + 0.36 * sin(t * 3.14159 + 0.3);
        vector pos = set(sin(a) * r, y, cos(a) * r);
        """,
        width_expr="0.008 + 0.095 * sin(u * 3.14159)",
        thick_expr="0.028 * sin(u * 3.14159)",
        twist_expr="0.45 - u * 0.95",
        color_expr="col = lerp(set(0.24, 0.30, 0.36), set(0.96, 0.86, 0.56), edge_hl);",
        u_steps=40,
        v_steps=4,
        closed_profile=False,
    )
    whisp_arc = _make_wrangle(geo, "counter_qi_whisp", whisp_vex)

    merge = geo.createNode("merge", "merge_slash")
    merge.setInput(0, main_arc)
    merge.setInput(1, whisp_arc)
    return _finalize_and_export_glb(hou, geo, merge, spec, out_path, cusp_angle=60.0)


def build_03_molten_fissure_ridge(hou: Any, out_path: Path) -> tuple[dict[str, Any], list[str]]:
    """Cleaved volcanic basalt slabs flanking a jagged magma-seam canyon cleft (+Z 0..3.2m)."""
    spec = MESH_SPECS_BY_ID["molten_fissure_ridge"]
    geo = _fresh_geo(hou, "geo_molten_fissure")

    # 1. Left & right fractured basalt shard slabs leaning outward along a jagged lightning fault line
    shards_vex = r"""
int num_pairs = 11;
for (int k = 0; k < num_pairs; ++k) {
    float frac = float(k) / float(num_pairs - 1);
    float zc = 0.22 + frac * 2.85;
    float zig = 0.16 * sin(frac * 11.4 + 0.6) + 0.07 * cos(frac * 23.0);
    float env = sin(frac * 3.14159) * 0.72 + 0.28;
    for (int side = -1; side <= 1; side += 2) {
        float h1 = frac * 17.3 + float(side) * 5.7;
        float r1 = frac(sin(h1 * 43.13) * 191.7);
        float r2 = frac(sin((h1 + 2.1) * 71.3) * 283.1);
        float base_x = zig + float(side) * (0.16 + 0.10 * r1);
        float height = (0.42 + 0.78 * env) * (0.72 + 0.52 * r2);
        float half_w = 0.21 + 0.14 * r1;
        float half_d = 0.22 + 0.15 * r2;
        float tilt = float(side) * (0.36 + 0.38 * r1);
        // Sculpted 6-sided angular volcanic rock shard (base ring -> mid bevel -> cleaved crown -> apex)
        int ns = 6;
        int rings[];
        resize(rings, 3 * ns);
        float yr[] = array(0.0, height * 0.52, height * 0.88);
        float sr[] = array(1.05, 0.82, 0.38);
        for (int ri = 0; ri < 3; ++ri) {
            for (int j = 0; j < ns; ++j) {
                float ang = (float(j) / float(ns)) * 6.2831853 + r2 * 0.9;
                float jag = 0.82 + 0.34 * frac(sin((h1 + float(j) * 3.1 + float(ri) * 7.0) * 31.7) * 97.3);
                float lx = cos(ang) * half_w * sr[ri] * jag;
                float lz = sin(ang) * half_d * sr[ri] * jag;
                float ly = yr[ri];
                // Tilt outward away from central magma canyon
                float rx = lx + ly * sin(tilt);
                float ry = ly * cos(tilt) - lx * sin(tilt) * 0.35;
                ry = max(0.0, ry);
                vector wp = set(base_x + rx, ry, zc + lz);
                int pt = addpoint(0, wp);
                setpointattrib(0, "uv", pt, set(frac, float(ri) / 3.0, 0.0), "set");
                // Deep charcoal basalt with warm ember underside near canyon cleft
                float near_seam = clamp(1.0 - abs(wp.x - zig) / 0.34, 0.0, 1.0) * (1.0 - float(ri) * 0.38);
                vector basalt = set(0.16, 0.16, 0.18) * (0.85 + 0.30 * float(ri) / 2.0);
                vector ember = set(0.96, 0.50, 0.14);
                setpointattrib(0, "Cd", pt, lerp(basalt, ember, pow(near_seam, 1.6) * 0.78), "set");
                rings[ri * ns + j] = pt;
            }
        }
        int apex = addpoint(0, set(base_x + height * sin(tilt) * 1.05, height * cos(tilt), zc + (r1 - 0.5) * 0.08));
        setpointattrib(0, "uv", apex, set(frac, 1.0, 0.0), "set");
        setpointattrib(0, "Cd", apex, set(0.24, 0.23, 0.25), "set");
        for (int ri = 0; ri < 2; ++ri) {
            for (int j = 0; j < ns; ++j) {
                int jn = (j + 1) % ns;
                int pr = addprim(0, "poly");
                addvertex(0, pr, rings[ri * ns + j]);
                addvertex(0, pr, rings[(ri + 1) * ns + j]);
                addvertex(0, pr, rings[(ri + 1) * ns + jn]);
                addvertex(0, pr, rings[ri * ns + jn]);
            }
        }
        for (int j = 0; j < ns; ++j) {
            int jn = (j + 1) % ns;
            int pr = addprim(0, "poly");
            addvertex(0, pr, rings[2 * ns + j]);
            addvertex(0, pr, apex);
            addvertex(0, pr, rings[2 * ns + jn]);
        }
    }
}
"""
    shards = _make_wrangle(geo, "cleaved_basalt_shards", shards_vex)

    # 2. Central glowing magma-seam core ribbon tucked cleanly inside the cleft
    seam_vex = _ribbon_sweep_vex(
        backbone_expr="""
        float z = 0.08 + t * 3.04;
        float zig = 0.16 * sin(t * 11.4 + 0.6) + 0.07 * cos(t * 23.0);
        float y = 0.04 + 0.06 * sin(t * 3.14159);
        vector pos = set(zig, y, z);
        """,
        width_expr="0.04 + 0.14 * sin(u * 3.14159)",
        thick_expr="0.055 * sin(u * 3.14159)",
        twist_expr="0.0",
        color_expr="""
        float center = 1.0 - abs(vf - 0.5) * 2.0;
        col = lerp(set(0.32, 0.12, 0.06), set(0.98, 0.68, 0.22), pow(center, 0.65));
        """,
        u_steps=34,
        v_steps=4,
        closed_profile=False,
    )
    seam = _make_wrangle(geo, "magma_canyon_seam", seam_vex)

    merge = geo.createNode("merge", "merge_fissure")
    merge.setInput(0, shards)
    merge.setInput(1, seam)
    return _finalize_and_export_glb(hou, geo, merge, spec, out_path, cusp_angle=34.0)


def build_04_spear_vortex_helix(hou: Any, out_path: Path) -> tuple[dict[str, Any], list[str]]:
    """3 intertwined logarithmic helical wind-qi ribbons wrapping around a sharp fluted lance core."""
    spec = MESH_SPECS_BY_ID["spear_vortex_helix"]
    geo = _fresh_geo(hou, "geo_spear_vortex")

    inputs = []
    for k in range(3):
        phase = k * (2.0 * math.pi / 3.0)
        strand_vex = _ribbon_sweep_vex(
            backbone_expr=f"""
            float z = t * 2.78;
            float r = (0.58 * pow(1.0 - t, 0.78) + 0.035);
            float ang = {phase:.5f} + t * 14.2;
            vector pos = set(cos(ang) * r, sin(ang) * r, z);
            """,
            width_expr="(0.13 * (1.0 - 0.72 * u) + 0.015) * sin(clamp(u * 6.0, 0.0, 1.0) * 1.5708)",
            thick_expr="0.032 * (1.0 - 0.65 * u)",
            twist_expr="u * 3.8 + 0.5",
            color_expr="""
            vector wake = set(0.10, 0.22, 0.28);
            vector mid = set(0.38, 0.62, 0.68);
            vector tip = set(0.96, 0.98, 1.00);
            float sharp = pow(clamp(1.0 - vf * 2.4, 0.0, 1.0), 1.1);
            col = lerp(lerp(wake, mid, u * 0.65), tip, clamp(sharp * 0.82 + u * 0.32, 0.0, 1.0));
            """,
            u_steps=48,
            v_steps=4,
            closed_profile=False,
        )
        inputs.append(_make_wrangle(geo, f"helix_strand_{k}", strand_vex))

    # Central sharp fluted axial shock-lance core (closed diamond-fluted profile)
    core_vex = _ribbon_sweep_vex(
        backbone_expr="vector pos = set(0, 0, t * 2.86);",
        width_expr="0.11 * pow(1.0 - u, 0.85) + 0.004",
        thick_expr="0.11 * pow(1.0 - u, 0.85) + 0.004",
        twist_expr="u * 5.2",
        color_expr="col = lerp(set(0.45, 0.64, 0.68), set(0.96, 0.98, 1.0), u);",
        u_steps=26,
        v_steps=8,
        closed_profile=True,
    )
    inputs.append(_make_wrangle(geo, "axial_lance_core", core_vex))

    merge = geo.createNode("merge", "merge_vortex")
    for idx, n in enumerate(inputs):
        merge.setInput(idx, n)
    return _finalize_and_export_glb(hou, geo, merge, spec, out_path, cusp_angle=52.0)


def build_05_frost_crystal_lance(hou: Any, out_path: Path) -> tuple[dict[str, Any], list[str]]:
    """Multi-faceted asymmetric hexagonal frost-crystal lance + 5 angled crystal spurs & hoarfrost collar."""
    spec = MESH_SPECS_BY_ID["frost_crystal_lance"]
    geo = _fresh_geo(hou, "geo_frost_lance")

    crystal_vex = r"""
void emit_crystal(vector origin; vector dir; float length_m; float rad_m; float seed_val; int sides) {
    vector axis = normalize(dir);
    vector up_ref = abs(axis.y) < 0.92 ? set(0, 1, 0) : set(1, 0, 0);
    vector sx = normalize(cross(up_ref, axis));
    vector sz = normalize(cross(axis, sx));
    float frac_y[] = array(0.0, 0.22, 0.74, 0.91);
    float frac_r[] = array(0.72, 1.05, 0.88, 0.42);
    int rings[];
    resize(rings, 4 * sides);
    for (int ri = 0; ri < 4; ++ri) {
        for (int j = 0; j < sides; ++j) {
            float ang = (float(j) / float(sides)) * 6.2831853 + seed_val;
            float asym = 0.86 + 0.26 * frac(sin((seed_val * 13.7 + float(j) * 5.3) * 19.1) * 71.3);
            float r = rad_m * frac_r[ri] * asym;
            float h = length_m * frac_y[ri] + (ri == 3 ? (frac(sin((seed_val + float(j)) * 41.0) * 53.0) - 0.5) * 0.08 * length_m : 0.0);
            vector wp = origin + axis * h + (sx * cos(ang) + sz * sin(ang)) * r;
            int pt = addpoint(0, wp);
            setpointattrib(0, "uv", pt, set(float(j) / float(sides), frac_y[ri], 0.0), "set");
            vector deep_ice = set(0.20, 0.54, 0.68);
            vector frost_tip = set(0.90, 0.97, 1.00);
            setpointattrib(0, "Cd", pt, lerp(deep_ice, frost_tip, pow(frac_y[ri], 0.72)), "set");
            rings[ri * sides + j] = pt;
        }
    }
    int tip = addpoint(0, origin + axis * length_m);
    setpointattrib(0, "uv", tip, set(0.5, 1.0, 0.0), "set");
    setpointattrib(0, "Cd", tip, set(0.96, 0.99, 1.00), "set");
    for (int ri = 0; ri < 3; ++ri) {
        for (int j = 0; j < sides; ++j) {
            int jn = (j + 1) % sides;
            int pr = addprim(0, "poly");
            addvertex(0, pr, rings[ri * sides + j]);
            addvertex(0, pr, rings[(ri + 1) * sides + j]);
            addvertex(0, pr, rings[(ri + 1) * sides + jn]);
            addvertex(0, pr, rings[ri * sides + jn]);
        }
    }
    for (int j = 0; j < sides; ++j) {
        int jn = (j + 1) % sides;
        int pr = addprim(0, "poly");
        addvertex(0, pr, rings[3 * sides + j]);
        addvertex(0, pr, tip);
        addvertex(0, pr, rings[3 * sides + jn]);
    }
}

// Primary towering hexagonal crystal lance
emit_crystal(set(0, 0, 0), set(0.03, 1.0, -0.02), 1.85, 0.21, 0.25, 6);
// 5 asymmetric angled frost spurs erupting from base
float spur_ang[] = array(0.18, 1.42, 2.68, 3.94, 5.18);
float spur_tilt[] = array(0.34, 0.44, 0.29, 0.48, 0.36);
float spur_len[] = array(1.12, 0.88, 1.24, 0.78, 0.98);
float spur_rad[] = array(0.125, 0.105, 0.135, 0.095, 0.115);
for (int i = 0; i < 5; ++i) {
    float a = spur_ang[i];
    float st = sin(spur_tilt[i]);
    vector d = set(cos(a) * st, cos(spur_tilt[i]), sin(a) * st);
    vector o = set(cos(a) * 0.14, 0.0, sin(a) * 0.14);
    emit_crystal(o, d, spur_len[i], spur_rad[i], 1.1 + float(i) * 0.7, 6);
}
// 6 low crystalline hoarfrost collar shards anchoring base at Y=0
for (int i = 0; i < 6; ++i) {
    float a = (float(i) / 6.0) * 6.2831853 + 0.45;
    vector d = set(cos(a) * 0.68, 0.73, sin(a) * 0.68);
    vector o = set(cos(a) * 0.20, 0.0, sin(a) * 0.20);
    emit_crystal(o, d, 0.44 + 0.12 * (i % 2), 0.085, 4.2 + float(i), 5);
}
"""
    crystals = _make_wrangle(geo, "frost_crystal_cluster", crystal_vex)
    return _finalize_and_export_glb(hou, geo, crystals, spec, out_path, cusp_angle=30.0)


def build_06_whip_dragon_coil(hou: Any, out_path: Path) -> tuple[dict[str, Any], list[str]]:
    """Sinuous forward-coiling whip-lash helix with dorsal dragon-fin crest & ember silk ribbon."""
    spec = MESH_SPECS_BY_ID["whip_dragon_coil"]
    geo = _fresh_geo(hou, "geo_whip_coil")

    main_vex = _ribbon_sweep_vex(
        backbone_expr="""
        float z = t * 2.92;
        float coil_r = (0.16 + 0.74 * sin(t * 3.14159)) * (1.0 - 0.28 * t);
        float ang = t * 10.4;
        float x = cos(ang) * coil_r + 0.22 * sin(t * 4.8);
        float y = 0.58 + sin(ang) * coil_r * 0.80 + 0.42 * t * (1.0 - 0.40 * t);
        vector pos = set(x, max(0.08, y), z);
        """,
        width_expr="(0.045 + 0.32 * pow(1.0 - u * 0.55, 0.62) * sin(clamp(u * 4.5, 0.0, 1.0) * 1.5708)) * (1.0 + 0.34 * max(0.0, sin(u * 30.0)))",
        thick_expr="0.092 * (1.0 - 0.52 * u)",
        twist_expr="u * 5.2",
        color_expr="""
        // Fierce Song oxblood-cinnabar body & glowing golden-vermilion lash edge (0% magenta!)
        vector oxblood = set(0.36, 0.07, 0.05);
        vector cinnabar = set(0.84, 0.22, 0.10);
        vector ember = set(0.99, 0.66, 0.20);
        float sharp = pow(clamp(1.0 - vf * 2.6, 0.0, 1.0), 1.15);
        col = lerp(lerp(oxblood, cinnabar, edge_hl), ember, sharp);
        """,
        u_steps=64,
        v_steps=6,
        closed_profile=False,
    )
    whip_main = _make_wrangle(geo, "whip_main_coil", main_vex)

    silk_vex = _ribbon_sweep_vex(
        backbone_expr="""
        float z = 0.15 + t * 2.68;
        float coil_r = (0.18 + 0.56 * sin(t * 3.14159)) * (1.0 - 0.30 * t);
        float ang = 3.14159 + t * 11.2;
        vector pos = set(cos(ang) * coil_r, max(0.10, 0.56 + sin(ang) * coil_r * 0.72 + 0.30 * t), z);
        """,
        width_expr="0.012 + 0.068 * (1.0 - 0.65 * u) * sin(u * 3.14159)",
        thick_expr="0.024",
        twist_expr="-u * 4.2",
        color_expr="col = lerp(set(0.32, 0.10, 0.08), set(0.95, 0.72, 0.28), edge_hl);",
        u_steps=48,
        v_steps=4,
        closed_profile=False,
    )
    whip_silk = _make_wrangle(geo, "whip_counter_silk", silk_vex)

    merge = geo.createNode("merge", "merge_whip")
    merge.setInput(0, whip_main)
    merge.setInput(1, whip_silk)
    return _finalize_and_export_glb(hou, geo, merge, spec, out_path, cusp_angle=55.0)


def build_07_guqin_sonic_crescent(hou: Any, out_path: Path) -> tuple[dict[str, Any], list[str]]:
    """3 nested harmonic Chladni acoustic crescent blades traveling along +Z with ink-gold contrast."""
    spec = MESH_SPECS_BY_ID["guqin_sonic_crescent"]
    geo = _fresh_geo(hou, "geo_guqin_crescent")

    tiers = [
        ("sonic_primary", 0.0, 1.38, 0.94, 0.34, 0.085),
        ("sonic_overtone_hi", 0.24, 1.12, 0.72, 0.17, 0.046),
        ("sonic_overtone_lo", -0.24, 1.12, 0.72, 0.17, 0.046),
    ]
    nodes = []
    for name, y_off, span, depth, width, thick in tiers:
        vex = _ribbon_sweep_vex(
            backbone_expr=f"""
            float s = (t - 0.5) * 2.0; // -1..+1
            float x = s * {span:.4f};
            float z = {depth:.4f} * (1.0 - s * s) - 0.26 + 0.045 * cos(s * 12.566);
            float y = {y_off:.4f} + 0.04 * sin(s * 9.4247);
            vector pos = set(x, y, z);
            """,
            width_expr=f"(0.016 + {width:.4f} * pow(sin(u * 3.14159), 0.62)) * (1.0 + 0.18 * cos(u * 25.13))",
            thick_expr=f"{thick:.4f} * sin(u * 3.14159)",
            twist_expr="0.34 * (u - 0.5)",
            color_expr="""
            vector soot = set(0.08, 0.10, 0.14);
            vector gold = set(0.96, 0.80, 0.38);
            float sharp = pow(clamp(1.0 - vf * 2.8, 0.0, 1.0), 1.15);
            col = lerp(soot, gold, sharp * (0.45 + 0.55 * sin(u * 3.14159)));
            """,
            u_steps=44,
            v_steps=6,
            closed_profile=False,
        )
        nodes.append(_make_wrangle(geo, name, vex))

    # 5 delicate vertical acoustic string-node bridges linking the 3 harmonic crescents
    ribs_vex = r"""
for (int i = 0; i < 5; ++i) {
    float s = -0.68 + float(i) * 0.34;
    float x = s * 1.05;
    float z = 0.52 * (1.0 - s * s) - 0.18;
    int pts[];
    resize(pts, 2 * 6);
    for (int ri = 0; ri < 2; ++ri) {
        float y = ri == 0 ? -0.19 : 0.19;
        for (int j = 0; j < 6; ++j) {
            float a = (float(j) / 6.0) * 6.2831853;
            int pt = addpoint(0, set(x + cos(a) * 0.018, y, z + sin(a) * 0.018));
            setpointattrib(0, "uv", pt, set(float(j) / 6.0, float(ri), 0.0), "set");
            setpointattrib(0, "Cd", pt, set(0.92, 0.78, 0.40), "set");
            pts[ri * 6 + j] = pt;
        }
    }
    for (int j = 0; j < 6; ++j) {
        int jn = (j + 1) % 6;
        int pr = addprim(0, "poly");
        addvertex(0, pr, pts[j]);
        addvertex(0, pr, pts[6 + j]);
        addvertex(0, pr, pts[6 + jn]);
        addvertex(0, pr, pts[jn]);
    }
}
"""
    nodes.append(_make_wrangle(geo, "harmonic_string_ribs", ribs_vex))

    merge = geo.createNode("merge", "merge_guqin")
    for idx, n in enumerate(nodes):
        merge.setInput(idx, n)
    return _finalize_and_export_glb(hou, geo, merge, spec, out_path, cusp_angle=52.0)


def build_08_vajra_bronze_bell_lattice(hou: Any, out_path: Path) -> tuple[dict[str, Any], list[str]]:
    """Open-lattice 8-rib Song bronze temple-bell dome with embossed bands, scalloped sound-rim & lotus finial."""
    spec = MESH_SPECS_BY_ID["vajra_bronze_bell_lattice"]
    geo = _fresh_geo(hou, "geo_vajra_bell")

    bell_vex = r"""
float bell_radius(float u) {
    // Classic Northern Song temple bell ogive: flared base (1.35m), graceful waist (1.06m), shoulder dome -> crown (0.28m)
    float flare = 0.24 * pow(max(0.0, 1.0 - u * 3.8), 2.0);
    float body = 1.12 * pow(max(0.02, 1.0 - pow(u, 2.35)), 0.56);
    return max(0.24, body + flare);
}

// 1. 8 sculpted meridian bronze ribs curving from flared rim (Y=0) to crown collar (Y=1.96m)
int nribs = 8;
int nu = 22;
int ns = 6;
for (int r = 0; r < nribs; ++r) {
    float az = (float(r) / float(nribs)) * 6.2831853;
    vector rad_dir = set(cos(az), 0, sin(az));
    vector tan_dir = set(-sin(az), 0, cos(az));
    int pts[];
    resize(pts, (nu + 1) * ns);
    for (int i = 0; i <= nu; ++i) {
        float u = float(i) / float(nu);
        float y = u * 1.96;
        float rad = bell_radius(u);
        vector c = rad_dir * rad + set(0, y, 0);
        float rw = 0.052 * (1.0 - 0.28 * u);
        float rt = 0.044 * (1.0 - 0.25 * u);
        for (int j = 0; j < ns; ++j) {
            float a = (float(j) / float(ns)) * 6.2831853;
            vector wp = c + tan_dir * (cos(a) * rw) + rad_dir * (sin(a) * rt);
            int pt = addpoint(0, wp);
            setpointattrib(0, "uv", pt, set(float(r) / float(nribs), u, 0.0), "set");
            float hl = 0.72 + 0.28 * max(0.0, sin(a));
            setpointattrib(0, "Cd", pt, set(0.84 * hl, 0.66 * hl, 0.30 * hl), "set");
            pts[i * ns + j] = pt;
        }
    }
    for (int i = 0; i < nu; ++i) {
        for (int j = 0; j < ns; ++j) {
            int jn = (j + 1) % ns;
            int pr = addprim(0, "poly");
            addvertex(0, pr, pts[i * ns + j]);
            addvertex(0, pr, pts[(i + 1) * ns + j]);
            addvertex(0, pr, pts[(i + 1) * ns + jn]);
            addvertex(0, pr, pts[i * ns + jn]);
        }
    }
}

// 2. 3 horizontal embossed temple-bell frieze rings (scalloped base rim, mid belly band, upper lotus shoulder)
float ring_u[] = array(0.03, 0.44, 0.84);
float ring_h[] = array(0.095, 0.068, 0.062);
float ring_t[] = array(0.062, 0.048, 0.048);
int rseg = 40;
int rprof = 6;
for (int ri = 0; ri < 3; ++ri) {
    float u = ring_u[ri];
    float y0 = u * 1.96;
    float r0 = bell_radius(u);
    int pts[];
    resize(pts, rseg * rprof);
    for (int i = 0; i < rseg; ++i) {
        float az = (float(i) / float(rseg)) * 6.2831853;
        float scallop = ri == 0 ? 0.055 * cos(az * 8.0) : 0.014 * cos(az * 16.0);
        float boss = ri == 1 ? 0.022 * max(0.0, cos(az * 16.0)) : 0.0;
        vector rad_dir = set(cos(az), 0, sin(az));
        vector c = rad_dir * (r0 + boss) + set(0, y0 + scallop, 0);
        for (int j = 0; j < rprof; ++j) {
            float a = (float(j) / float(rprof)) * 6.2831853;
            vector wp = c + rad_dir * (cos(a) * ring_t[ri]) + set(0, sin(a) * ring_h[ri], 0);
            int pt = addpoint(0, wp);
            setpointattrib(0, "uv", pt, set(float(i) / float(rseg), u, 0.0), "set");
            float hl = 0.78 + 0.22 * max(0.0, cos(a));
            setpointattrib(0, "Cd", pt, set(0.92 * hl, 0.74 * hl, 0.34 * hl), "set");
            pts[i * rprof + j] = pt;
        }
    }
    for (int i = 0; i < rseg; ++i) {
        int inxt = (i + 1) % rseg;
        for (int j = 0; j < rprof; ++j) {
            int jn = (j + 1) % rprof;
            int pr = addprim(0, "poly");
            addvertex(0, pr, pts[i * rprof + j]);
            addvertex(0, pr, pts[inxt * rprof + j]);
            addvertex(0, pr, pts[inxt * rprof + jn]);
            addvertex(0, pr, pts[i * rprof + jn]);
        }
    }
}

// 3. Sculpted Lotus-Crown Finial (`蒲牢钟钮`, Y = 1.94..2.26 m)
int fseg = 16;
int fpts[];
resize(fpts, 4 * fseg);
float fy[] = array(1.94, 2.04, 2.15, 2.24);
float fr[] = array(0.30, 0.22, 0.13, 0.04);
for (int ri = 0; ri < 4; ++ri) {
    for (int i = 0; i < fseg; ++i) {
        float az = (float(i) / float(fseg)) * 6.2831853;
        float petal = 1.0 + 0.16 * abs(cos(az * 4.0));
        int pt = addpoint(0, set(cos(az) * fr[ri] * petal, fy[ri], sin(az) * fr[ri] * petal));
        setpointattrib(0, "uv", pt, set(float(i) / float(fseg), 0.92 + 0.02 * float(ri), 0.0), "set");
        setpointattrib(0, "Cd", pt, set(0.95, 0.80, 0.42), "set");
        fpts[ri * fseg + i] = pt;
    }
}
for (int ri = 0; ri < 3; ++ri) {
    for (int i = 0; i < fseg; ++i) {
        int inxt = (i + 1) % fseg;
        int pr = addprim(0, "poly");
        addvertex(0, pr, fpts[ri * fseg + i]);
        addvertex(0, pr, fpts[(ri + 1) * fseg + i]);
        addvertex(0, pr, fpts[(ri + 1) * fseg + inxt]);
        addvertex(0, pr, fpts[ri * fseg + inxt]);
    }
}
"""
    bell = _make_wrangle(geo, "vajra_bell_lattice", bell_vex)
    return _finalize_and_export_glb(hou, geo, bell, spec, out_path, cusp_angle=44.0)


def build_09_twin_dagger_ink_cross(hou: Any, out_path: Path) -> tuple[dict[str, Any], list[str]]:
    """3D cambered intersecting Cross-X twin-dagger ink arcs + radiating needle shards."""
    spec = MESH_SPECS_BY_ID["twin_dagger_ink_cross"]
    geo = _fresh_geo(hou, "geo_twin_dagger_cross")

    slash_a = _make_wrangle(
        geo,
        "cross_slash_pos42",
        _ribbon_sweep_vex(
            backbone_expr="""
            float s = (t - 0.5) * 2.0;
            float x = s * 1.08;
            float y = s * 0.92 + 0.16 * (1.0 - s * s);
            float z = 0.46 * (1.0 - s * s) - 0.12;
            vector pos = set(x, y, z);
            """,
            width_expr="0.022 + 0.36 * pow(sin(u * 3.14159), 0.68)",
            thick_expr="0.072 * sin(u * 3.14159)",
            twist_expr="0.46 - u * 0.82",
            color_expr="""
            vector obsidian = set(0.07, 0.09, 0.14);
            vector jade = set(0.76, 0.96, 0.94);
            float sharp = pow(clamp(1.0 - vf * 3.0, 0.0, 1.0), 1.2);
            col = lerp(obsidian, jade, sharp);
            """,
            u_steps=42,
            v_steps=6,
            closed_profile=False,
        ),
    )

    slash_b = _make_wrangle(
        geo,
        "cross_slash_neg42",
        _ribbon_sweep_vex(
            backbone_expr="""
            float s = (t - 0.5) * 2.0;
            float x = s * 1.08;
            float y = -s * 0.92 - 0.14 * (1.0 - s * s);
            float z = 0.34 * (1.0 - s * s) - 0.04;
            vector pos = set(x, y, z);
            """,
            width_expr="0.022 + 0.36 * pow(sin(u * 3.14159), 0.68)",
            thick_expr="0.072 * sin(u * 3.14159)",
            twist_expr="-0.46 + u * 0.82",
            color_expr="""
            vector obsidian = set(0.08, 0.10, 0.15);
            vector silver = set(0.86, 0.98, 0.94);
            float sharp = pow(clamp(1.0 - vf * 3.0, 0.0, 1.0), 1.2);
            col = lerp(obsidian, silver, sharp);
            """,
            u_steps=42,
            v_steps=6,
            closed_profile=False,
        ),
    )

    # 4 razor ink-needle flash shards exploding outward from X-intersection
    shards_vex = r"""
float dirs_x[] = array(0.92, -0.92, 0.38, -0.38);
float dirs_y[] = array(0.18, -0.18, 0.92, -0.92);
for (int i = 0; i < 4; ++i) {
    vector d = normalize(set(dirs_x[i], dirs_y[i], 0.35));
    vector s = normalize(cross(set(0, 0, 1), d));
    vector n = normalize(cross(d, s));
    vector p0 = d * 0.08 + set(0, 0, 0.36);
    vector pm = d * 0.44 + set(0, 0, 0.36);
    vector p1 = d * 0.96 + set(0, 0, 0.36);
    int i0 = addpoint(0, p0);
    int i1 = addpoint(0, pm + s * 0.065);
    int i2 = addpoint(0, pm - s * 0.065);
    int i3 = addpoint(0, pm + n * 0.035);
    int i4 = addpoint(0, p1);
    for (int k = 0; k < 5; ++k) {
        int id = i0 + k;
        setpointattrib(0, "uv", id, set(0.5, float(k) / 4.0, 0.0), "set");
        setpointattrib(0, "Cd", id, k == 4 ? set(0.95, 0.99, 1.0) : set(0.28, 0.52, 0.58), "set");
    }
    int f0 = addprim(0, "poly"); addvertex(0, f0, i0); addvertex(0, f0, i1); addvertex(0, f0, i3);
    int f1 = addprim(0, "poly"); addvertex(0, f1, i0); addvertex(0, f1, i3); addvertex(0, f1, i2);
    int f2 = addprim(0, "poly"); addvertex(0, f2, i1); addvertex(0, f2, i4); addvertex(0, f2, i3);
    int f3 = addprim(0, "poly"); addvertex(0, f3, i3); addvertex(0, f3, i4); addvertex(0, f3, i2);
}
"""
    shards = _make_wrangle(geo, "ink_needle_shards", shards_vex)

    merge = geo.createNode("merge", "merge_cross")
    merge.setInput(0, slash_a)
    merge.setInput(1, slash_b)
    merge.setInput(2, shards)
    return _finalize_and_export_glb(hou, geo, merge, spec, out_path, cusp_angle=52.0)


def build_10_palm_dragon_spiral(hou: Any, out_path: Path) -> tuple[dict[str, Any], list[str]]:
    """Twin ascending golden dragon-qi helical vortex ribbons with dorsal ridge crests & cloud wisps."""
    spec = MESH_SPECS_BY_ID["palm_dragon_spiral"]
    geo = _fresh_geo(hou, "geo_palm_dragon")

    inputs = []
    for k in range(2):
        ph = k * math.pi
        body_vex = _ribbon_sweep_vex(
            backbone_expr=f"""
            float y = t * 2.58;
            float r = 0.94 - 0.34 * sin(t * 3.14159) + 0.16 * pow(t, 2.2);
            float ang = {ph:.5f} + t * 10.6;
            vector pos = set(cos(ang) * r, y, sin(ang) * r);
            """,
            width_expr="(0.04 + 0.25 * sin(clamp(u * 3.2, 0.0, 1.0) * 1.5708) * (1.0 - 0.22 * u)) * (1.0 + 0.26 * max(0.0, sin(u * 36.0)))",
            thick_expr="0.068 * (0.4 + 0.6 * sin(u * 3.14159))",
            twist_expr="0.35 + u * 2.2",
            color_expr="""
            vector bronze_ink = set(0.18, 0.12, 0.06);
            vector amber = set(0.78, 0.50, 0.16);
            vector imperial_gold = set(0.99, 0.84, 0.34);
            float sharp = pow(clamp(1.0 - vf * 2.6, 0.0, 1.0), 1.15);
            col = lerp(lerp(bronze_ink, amber, edge_hl * 0.75), imperial_gold, clamp(sharp * 0.85 + u * 0.25, 0.0, 1.0));
            """,
            u_steps=56,
            v_steps=6,
            closed_profile=False,
        )
        inputs.append(_make_wrangle(geo, f"dragon_helix_{k}", body_vex))

    # Sweeping upper dragon-crest cloud aura halo (flared open crescent ribbons, NOT a flat ring!)
    crest_vex = _ribbon_sweep_vex(
        backbone_expr="""
        float ang = t * 5.6;
        float r = 0.72 + 0.42 * t;
        float y = 1.95 + 0.58 * sin(t * 3.14159);
        vector pos = set(cos(ang) * r, y, sin(ang) * r);
        """,
        width_expr="0.02 + 0.14 * sin(u * 3.14159)",
        thick_expr="0.035",
        twist_expr="-0.4 + u * 1.4",
        color_expr="col = lerp(set(0.54, 0.38, 0.18), set(0.98, 0.86, 0.46), edge_hl);",
        u_steps=38,
        v_steps=4,
        closed_profile=False,
    )
    inputs.append(_make_wrangle(geo, "dragon_crest_wisp", crest_vex))

    merge = geo.createNode("merge", "merge_dragon_spiral")
    for idx, n in enumerate(inputs):
        merge.setInput(idx, n)
    return _finalize_and_export_glb(hou, geo, merge, spec, out_path, cusp_angle=56.0)


MESH_BUILDERS = {
    "sculpted_song_jian": build_01_sculpted_song_jian,
    "calligraphic_slash_ribbon": build_02_calligraphic_slash_ribbon,
    "molten_fissure_ridge": build_03_molten_fissure_ridge,
    "spear_vortex_helix": build_04_spear_vortex_helix,
    "frost_crystal_lance": build_05_frost_crystal_lance,
    "whip_dragon_coil": build_06_whip_dragon_coil,
    "guqin_sonic_crescent": build_07_guqin_sonic_crescent,
    "vajra_bronze_bell_lattice": build_08_vajra_bronze_bell_lattice,
    "twin_dagger_ink_cross": build_09_twin_dagger_ink_cross,
    "palm_dragon_spiral": build_10_palm_dragon_spiral,
}


# ---------------------------------------------------------------------------
# 2 Native Houdini 22 Copernicus 2.0 Ground Telegraph Maps (512x512 RGBA8, 4px=0)
# ---------------------------------------------------------------------------


def _render_cop(copnet: Any, src_node: Any, out_idx: int, out_path: Path, sz: int = TEX_SIZE) -> np.ndarray:
    rop = copnet.createNode("rop_image")
    try:
        rop.setInput(0, src_node, out_idx)
        rop.parm("setres").set(1)
        rop.parm("res1").set(sz)
        rop.parm("res2").set(sz)
        rop.parm("setborder").set(1)
        rop.parm("border").set("constant")
        rop.parm("colorconversion").set("raw")
        out_path.parent.mkdir(parents=True, exist_ok=True)
        rop.parm("copoutput").set(out_path.as_posix())
        rop.parm("execute").pressButton()
        if errs := rop.errors():
            raise RuntimeError(f"Copernicus render failed for {out_path.name}: {' '.join(errs)}")
    finally:
        rop.destroy()
    return _resize_f32(_load_f32(out_path), sz, sz)


def _sop_raster_layer(obj: Any, copnet: Any, geo_name: str, snippet: str, tag: str) -> Any:
    geo = obj.createNode("geo", geo_name)
    for ch in list(geo.children()):
        ch.destroy()
    wr = geo.createNode("attribwrangle", f"wr_{tag}")
    wr.parm("class").set(0)
    wr.parm("snippet").set(snippet)
    wr.cook(force=True)
    si = copnet.createNode("sopimport", f"imp_{tag}")
    si.parm("usesoppath").set(1)
    si.parm("soppath").set(wr.path())
    rc = copnet.createNode("rasterizecurves", f"rc_{tag}")
    rc.setInput(1, si, 0)
    rc.parm("units").set("image")
    rc.parm("width").set(1.0)
    return rc


def bake_cop_calligraphy_ink_telegraph(hou: Any, tmp_dir: Path) -> tuple[np.ndarray, list[str]]:
    """Song sumi-e dry-brush (`飞白`) sweeping calligraphic arc + ink splatter ground telegraph."""
    obj = hou.node("/obj")
    copnet = obj.createNode("copnet", "cop_calligraphy_ink")
    created_geos: list[Any] = []
    try:
        # 1. Primary sweeping dry-brush calligraphic crescent strokes (`飞白` 9 bristle sub-splines)
        brush_vex = r"""
for (int b = 0; b < 9; ++b) {
    float bf = (float(b) / 8.0) - 0.5;
    float r_base = 0.64 + bf * 0.16;
    float a0 = -2.35 + abs(bf) * 0.28 + frac(sin(float(b) * 19.3) * 91.1) * 0.18;
    float a1 = 1.95 - abs(bf) * 0.34 - frac(sin(float(b) * 31.7) * 53.7) * 0.15;
    int pr = addprim(0, "polyline");
    int segs = 68;
    for (int i = 0; i <= segs; ++i) {
        float u = float(i) / float(segs);
        float ang = lerp(a0, a1, u);
        float wob = 0.018 * sin(u * 14.0 + float(b) * 1.9) + 0.008 * cos(u * 29.0);
        float r = r_base + wob - 0.08 * pow(u, 1.8);
        int pt = addpoint(0, set(cos(ang) * r, sin(ang) * r, 0.0));
        // Taper brush entry & exit + broken dry-brush (`飞白`) bristle modulation
        float env = sin(u * 3.14159);
        float feibai = (abs(bf) > 0.22) ? (0.45 + 0.55 * max(0.0, sin(u * 22.0 + float(b) * 4.1))) : 1.0;
        float w = (0.006 + 0.024 * pow(env, 0.65) * (1.0 - abs(bf) * 0.95)) * feibai;
        setpointattrib(0, "width", pt, w, "set");
        addvertex(0, pr, pt);
    }
}
// Secondary inner counter-arc calligraphy flick
for (int b = 0; b < 4; ++b) {
    float bf = (float(b) / 3.0) - 0.5;
    int pr = addprim(0, "polyline");
    for (int i = 0; i <= 42; ++i) {
        float u = float(i) / 42.0;
        float ang = lerp(-1.2, 2.55, u);
        float r = 0.42 + bf * 0.07 + 0.03 * sin(u * 9.0);
        int pt = addpoint(0, set(cos(ang) * r, sin(ang) * r, 0.0));
        float w = 0.004 + 0.013 * sin(u * 3.14159);
        setpointattrib(0, "width", pt, w, "set");
        addvertex(0, pr, pt);
    }
}
"""
        rc_brush = _sop_raster_layer(obj, copnet, "geo_cop_ink_brush", brush_vex, "ink_brush")
        created_geos.append(obj.node("geo_cop_ink_brush"))

        # 2. Delicate radial ink splatter flicks & directional wind-tension hairs
        splatter_vex = r"""
for (int k = 0; k < 28; ++k) {
    float fk = float(k);
    float ang = -2.4 + (fk / 27.0) * 4.7 + (frac(sin(fk * 27.1) * 113.7) - 0.5) * 0.25;
    float r0 = 0.52 + 0.26 * frac(sin(fk * 53.3) * 197.1);
    float slen = 0.035 + 0.085 * frac(sin(fk * 17.9) * 89.3);
    int pr = addprim(0, "polyline");
    for (int i = 0; i <= 6; ++i) {
        float u = float(i) / 6.0;
        float r = r0 + u * slen;
        float a = ang + u * 0.14;
        int pt = addpoint(0, set(cos(a) * r, sin(a) * r, 0.0));
        float w = 0.002 + 0.010 * sin(u * 3.14159);
        setpointattrib(0, "width", pt, w, "set");
        addvertex(0, pr, pt);
    }
}
"""
        rc_splat = _sop_raster_layer(obj, copnet, "geo_cop_ink_splat", splatter_vex, "ink_splat")
        created_geos.append(obj.node("geo_cop_ink_splat"))

        # 3. Native Copernicus fractal rice-paper dry-brush grain
        fn = copnet.createNode("fractalnoise", "cop_ink_grain")
        if fn.parm("freq") is not None:
            fn.parm("freq").set(22.0)

        brush_img = _render_cop(copnet, rc_brush, 0, tmp_dir / "ink_brush.png")[:, :, 0]
        splat_img = _render_cop(copnet, rc_splat, 0, tmp_dir / "ink_splat.png")[:, :, 0]
        grain_img = _norm01(_render_cop(copnet, fn, 0, tmp_dir / "ink_grain.png")[:, :, 0])

        guard = _circular_zero_guard(TEX_SIZE, 0.86, 0.96, BORDER_PX)
        # Dry-brush bristle break-up modulated by Copernicus fractal fiber noise
        dry_mask = _smoothstep(0.18, 0.78, grain_img)
        primary = np.clip(brush_img * (0.68 + 0.42 * dry_mask), 0.0, 1.0) * guard
        # G: crisp gilded dry-brush highlight ridge along brush stroke edges
        edge_grad = np.hypot(np.gradient(primary, axis=1), np.gradient(primary, axis=0))
        gilded_edge = np.clip(_norm01(edge_grad, 2.0, 99.0) * 0.85 + primary * dry_mask * 0.45, 0.0, 1.0) * guard
        splatter = np.clip(splat_img * (0.75 + 0.30 * grain_img), 0.0, 1.0) * guard
        alpha = np.clip(np.maximum(primary * 0.96, splatter * 0.84) + gilded_edge * 0.22, 0.0, 1.0) * guard

        rgba = np.stack([primary, gilded_edge, splatter, alpha], axis=-1)
        rgba[:BORDER_PX, :, :] = 0.0
        rgba[-BORDER_PX:, :, :] = 0.0
        rgba[:, :BORDER_PX, :] = 0.0
        rgba[:, -BORDER_PX:, :] = 0.0
        nodes = sorted({n.type().name() for n in copnet.children()})
        return _to_u8(rgba), nodes
    finally:
        copnet.destroy()
        for g in created_geos:
            if g is not None:
                g.destroy()


def bake_cop_cracked_earth_fissure(hou: Any, tmp_dir: Path) -> tuple[np.ndarray, list[str]]:
    """Tectonic branched radial fault cracks + Copernicus Worley fractured stone plates & narrow seam core."""
    obj = hou.node("/obj")
    copnet = obj.createNode("copnet", "cop_cracked_earth")
    created_geos: list[Any] = []
    try:
        # 1. Organic shattered Voronoi crater polygon + staggered non-spoke tectonic fault cracks
        cracks_vex = r"""
// Central irregular fractured polygon crater rim (destroys spoke-wheel symmetry!)
int nvert = 8;
vector poly_v[];
resize(poly_v, nvert);
int crater_pr = addprim(0, "polyline");
for (int i = 0; i < nvert; ++i) {
    float fi = float(i);
    float a = (fi / float(nvert)) * 6.2831853 + (frac(sin(fi * 19.7) * 73.1) - 0.5) * 0.38;
    float r = 0.09 + 0.09 * frac(sin(fi * 37.3) * 119.7);
    poly_v[i] = set(cos(a) * r + 0.025, sin(a) * r - 0.018, 0.0);
    int pt = addpoint(0, poly_v[i]);
    setpointattrib(0, "width", pt, 0.020 + 0.008 * frac(sin(fi * 29.1) * 51.3), "set");
    addvertex(0, crater_pr, pt);
}
addvertex(0, crater_pr, 0);

// Primary fault cracks erupting organically from staggered crater vertices (zero spoke center!)
for (int k = 0; k < nvert; ++k) {
    float fk = float(k);
    vector origin = poly_v[k];
    float base_a = atan2(origin.y, origin.x) + (frac(sin(fk * 17.3) * 83.1) - 0.5) * 0.42;
    float max_len = 0.58 + 0.22 * frac(sin(fk * 41.7) * 127.3);
    int pr = addprim(0, "polyline");
    vector cur = origin;
    float cur_a = base_a;
    vector branch_pt = origin;
    float branch_a = base_a;
    int segs = 12;
    for (int i = 0; i <= segs; ++i) {
        float u = float(i) / float(segs);
        if (i > 0) {
            float turn = (frac(sin((fk * 19.0 + float(i) * 7.3) * 31.7) * 151.3) - 0.5) * 0.58;
            cur_a += turn * (0.65 - 0.35 * u);
            float step = max_len / float(segs);
            cur += set(cos(cur_a) * step, sin(cur_a) * step, 0.0);
            if (length(cur) > 0.87) cur = normalize(cur) * 0.87;
        }
        int pt = addpoint(0, cur);
        float w = (0.024 * pow(1.0 - u, 0.72) + 0.004);
        setpointattrib(0, "width", pt, w, "set");
        addvertex(0, pr, pt);
        if (i == 5) {
            branch_pt = cur;
            branch_a = cur_a + ((k % 2 == 0) ? 0.68 : -0.68);
        }
    }
    // Forked secondary fissure branch
    int br = addprim(0, "polyline");
    vector bcur = branch_pt;
    float ba = branch_a;
    for (int i = 0; i <= 7; ++i) {
        float u = float(i) / 7.0;
        if (i > 0) {
            ba += (frac(sin((fk * 29.0 + float(i) * 11.1) * 23.3) * 73.1) - 0.5) * 0.48;
            bcur += set(cos(ba) * 0.052, sin(ba) * 0.052, 0.0);
            if (length(bcur) > 0.86) bcur = normalize(bcur) * 0.86;
        }
        int pt = addpoint(0, bcur);
        setpointattrib(0, "width", pt, 0.013 * (1.0 - 0.75 * u) + 0.003, "set");
        addvertex(0, br, pt);
    }
}
"""
        rc_cracks = _sop_raster_layer(obj, copnet, "geo_cop_earth_cracks", cracks_vex, "earth_cracks")
        created_geos.append(obj.node("geo_cop_earth_cracks"))

        # 2. Concentric broken impact ring fractures (non-uniform segmented shards, NOT a flat neon ring!)
        ring_vex = r"""
for (int ring = 0; ring < 2; ++ring) {
    float r0 = ring == 0 ? 0.28 : 0.54;
    int arcs = ring == 0 ? 5 : 7;
    for (int k = 0; k < arcs; ++k) {
        float a0 = (float(k) / float(arcs)) * 6.2831853 + float(ring) * 0.45;
        float span = (6.2831853 / float(arcs)) * 0.58;
        int pr = addprim(0, "polyline");
        for (int i = 0; i <= 8; ++i) {
            float u = float(i) / 8.0;
            float a = a0 + u * span;
            float jag = (frac(sin((float(k) * 13.0 + float(i) * 5.7 + float(ring) * 31.0) * 41.3) * 97.1) - 0.5) * 0.055;
            float r = r0 + jag;
            int pt = addpoint(0, set(cos(a) * r, sin(a) * r, 0.0));
            setpointattrib(0, "width", pt, 0.009 * sin(u * 3.14159) + 0.002, "set");
            addvertex(0, pr, pt);
        }
    }
}
"""
        rc_rings = _sop_raster_layer(obj, copnet, "geo_cop_earth_rings", ring_vex, "earth_rings")
        created_geos.append(obj.node("geo_cop_earth_rings"))

        # 3. Native Copernicus Worley stone-plate cellular relief + fine fractal rock grit
        wn = copnet.createNode("worleynoise", "cop_stone_plates")
        if wn.parm("freq") is not None:
            wn.parm("freq").set(9.0)
        fn = copnet.createNode("fractalnoise", "cop_stone_grit")
        if fn.parm("freq") is not None:
            fn.parm("freq").set(26.0)

        cracks_img = _render_cop(copnet, rc_cracks, 0, tmp_dir / "earth_cracks.png")[:, :, 0]
        rings_img = _render_cop(copnet, rc_rings, 0, tmp_dir / "earth_rings.png")[:, :, 0]
        worley_img = _norm01(_render_cop(copnet, wn, 0, tmp_dir / "earth_worley.png")[:, :, 0])
        grit_img = _norm01(_render_cop(copnet, fn, 0, tmp_dir / "earth_grit.png")[:, :, 0])

        guard = _circular_zero_guard(TEX_SIZE, 0.80, 0.95, BORDER_PX)
        yy, xx = np.mgrid[0:TEX_SIZE, 0:TEX_SIZE].astype(np.float32)
        rad = np.hypot((xx + 0.5) / TEX_SIZE * 2.0 - 1.0, (yy + 0.5) / TEX_SIZE * 2.0 - 1.0)
        center_falloff = 1.0 - _smoothstep(0.18, 0.78, rad)

        # R: sharp tectonic crack cleft mask
        fissure_r = np.clip(np.maximum(cracks_img, rings_img * 0.82), 0.0, 1.0) * guard
        # G: fractured stone plate bevel & debris relief
        plate_g = np.clip((0.55 * worley_img + 0.45 * grit_img) * (1.0 - 0.5 * fissure_r) * (0.25 + 0.75 * center_falloff), 0.0, 1.0) * guard
        # B: narrow inner tension-core glow strictly inside primary central fault cracks
        core_b = np.clip(_smoothstep(0.32, 0.88, cracks_img) * (0.35 + 0.65 * center_falloff), 0.0, 1.0) * guard
        alpha = np.clip(np.maximum(fissure_r * 0.98, plate_g * 0.52), 0.0, 1.0) * guard

        rgba = np.stack([fissure_r, plate_g, core_b, alpha], axis=-1)
        rgba[:BORDER_PX, :, :] = 0.0
        rgba[-BORDER_PX:, :, :] = 0.0
        rgba[:, :BORDER_PX, :] = 0.0
        rgba[:, -BORDER_PX:, :] = 0.0
        nodes = sorted({n.type().name() for n in copnet.children()})
        return _to_u8(rgba), nodes
    finally:
        copnet.destroy()
        for g in created_geos:
            if g is not None:
                g.destroy()


# ---------------------------------------------------------------------------
# Offline Self-Audit + Direct-from-GLB Software Studio Contact Sheet Renderer
# ---------------------------------------------------------------------------


def _channel_stats(img_u8: np.ndarray) -> dict[str, dict[str, float]]:
    out: dict[str, dict[str, float]] = {}
    for idx, ch in enumerate(("r", "g", "b", "a")):
        arr = img_u8[:, :, idx].astype(np.float32) / 255.0
        hist, _ = np.histogram(img_u8[:, :, idx], bins=32, range=(0, 256))
        p = hist[hist > 0].astype(np.float64) / float(img_u8.shape[0] * img_u8.shape[1])
        ent = float(-np.sum(p * np.log2(p)))
        out[ch] = {
            "mean": round(float(arr.mean()), 4),
            "std": round(float(arr.std()), 4),
            "max": round(float(arr.max()), 4),
            "entropy_bits": round(ent, 3),
        }
    return out


def audit_boss_vfx_3d(mesh_dir: Path, tex_dir: Path) -> list[str]:
    errors: list[str] = []
    man_path = mesh_dir / MANIFEST_NAME
    if not man_path.is_file():
        return [f"Missing manifest: {man_path}"]
    man = json.loads(man_path.read_text(encoding="utf-8"))

    # 1. Verify all 10 GLB meshes
    mesh_entries = {m["id"]: m for m in man.get("meshes", [])}
    total_glb_bytes = 0
    for spec in MESH_SPECS:
        glb_path = mesh_dir / f"{spec.asset_id}.glb"
        if not glb_path.is_file():
            errors.append(f"Missing GLB: {glb_path.name}")
            continue
        if spec.asset_id not in mesh_entries:
            errors.append(f"Manifest missing mesh entry: {spec.asset_id}")
            continue
        entry = mesh_entries[spec.asset_id]
        live = _inspect_glb_metrics(glb_path)
        total_glb_bytes += live["disk_bytes"]
        if live["sha256"] != entry.get("sha256"):
            errors.append(f"{spec.asset_id}: SHA-256 mismatch")
        if not (spec.min_tris <= live["triangles"] <= spec.max_tris):
            errors.append(f"{spec.asset_id}: triangles={live['triangles']} outside [{spec.min_tris}, {spec.max_tris}]")
        if not live["has_normal"] or not live["has_uv"] or not live["has_color"]:
            errors.append(
                f"{spec.asset_id}: missing vertex attr (N={live['has_normal']}, UV={live['has_uv']}, Cd={live['has_color']})"
            )
        # Strict dielectric metallic hygiene: non-metal VFX materials must have metallicFactor <= 0.05
        is_metal_name = any(tok in live["material_name"].lower() for tok in ("metal", "steel", "bronze", "gold"))
        if not is_metal_name and live["metallic_factor"] > 0.05:
            errors.append(f"{spec.asset_id}: dielectric material '{live['material_name']}' has metallic={live['metallic_factor']} > 0.05")

    total_mib = total_glb_bytes / (1024.0 * 1024.0)
    if total_mib > MAX_TOTAL_GLB_MIB:
        errors.append(f"Total GLB size {total_mib:.3f} MiB exceeds {MAX_TOTAL_GLB_MIB:.1f} MiB budget")

    # 2. Verify both 512x512 Copernicus RGBA8 ground maps (strict 4px=0 border, entropy, SHA-256)
    tex_entries = {t["id"]: t for t in man.get("ground_maps", [])}
    for tid, _title in TEX_SPECS:
        tpath = tex_dir / f"{tid}.png"
        if not tpath.is_file():
            errors.append(f"Missing ground map: {tpath.name}")
            continue
        if tid not in tex_entries:
            errors.append(f"Manifest missing ground_map entry: {tid}")
            continue
        entry = tex_entries[tid]
        if _sha256_file(tpath) != entry.get("sha256"):
            errors.append(f"{tid}: PNG SHA-256 mismatch")
        with Image.open(tpath) as im:
            if im.size != (TEX_SIZE, TEX_SIZE) or im.mode != "RGBA":
                errors.append(f"{tid}: expected 512x512 RGBA, got {im.size} {im.mode}")
                continue
            arr = np.asarray(im, dtype=np.uint8)
        for ch_i, ch_name in enumerate(("R", "G", "B", "A")):
            bmax = max(
                int(arr[:BORDER_PX, :, ch_i].max()),
                int(arr[-BORDER_PX:, :, ch_i].max()),
                int(arr[:, :BORDER_PX, ch_i].max()),
                int(arr[:, -BORDER_PX:, ch_i].max()),
            )
            if bmax != 0:
                errors.append(f"{tid}: channel {ch_name} 4px border max={bmax} (must be 0)")
            if float(arr[:, :, ch_i].std()) < 4.0:
                errors.append(f"{tid}: channel {ch_name} std too low ({arr[:, :, ch_i].std():.2f})")
    return errors


def _render_glb_thumbnail(path: Path, size: int = 384, azim_deg: float = 34.0, elev_deg: float = 22.0) -> Image.Image:
    """Fast deterministic software studio renderer directly from exported GLB buffers (WYSIWYG!)."""
    gltf, bin_data = _parse_glb(path)
    pos_list, nrm_list, col_list, tri_list = [], [], [], []
    v_off = 0
    for mesh in gltf.get("meshes", []):
        for prim in mesh.get("primitives", []):
            attrs = prim["attributes"]
            pos = _read_accessor(gltf, bin_data, attrs["POSITION"]).astype(np.float32)
            nrm = _read_accessor(gltf, bin_data, attrs["NORMAL"]).astype(np.float32)
            if "COLOR_0" in attrs:
                col = _read_accessor(gltf, bin_data, attrs["COLOR_0"]).astype(np.float32)[:, :3]
            else:
                col = np.full((pos.shape[0], 3), 0.85, dtype=np.float32)
            if "indices" in prim:
                idx = _read_accessor(gltf, bin_data, prim["indices"]).astype(np.int32).reshape(-1, 3) + v_off
            else:
                idx = np.arange(v_off, v_off + pos.shape[0], dtype=np.int32).reshape(-1, 3)
            pos_list.append(pos)
            nrm_list.append(nrm)
            col_list.append(col)
            tri_list.append(idx)
            v_off += pos.shape[0]
    P = np.concatenate(pos_list, axis=0)
    N = np.concatenate(nrm_list, axis=0)
    C = np.concatenate(col_list, axis=0)
    T = np.concatenate(tri_list, axis=0)

    # Fit bounding sphere boldly into thumbnail (~70% framing fill for crisp 1:1 visual inspection)
    center = 0.5 * (P.min(axis=0) + P.max(axis=0))
    span = np.max(P.max(axis=0) - P.min(axis=0))
    scale = 2.28 / max(float(span), 1e-4)
    P_norm = (P - center) * scale

    az = math.radians(azim_deg)
    el = math.radians(elev_deg)
    # World-to-camera rotation
    cy, sy = math.cos(az), math.sin(az)
    cx, sx = math.cos(el), math.sin(el)
    ry = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]], dtype=np.float32)
    rx = np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]], dtype=np.float32)
    R = rx @ ry
    Pc = P_norm @ R.T
    Nc = N @ R.T
    nlen = np.linalg.norm(Nc, axis=1, keepdims=True)
    Nc = Nc / np.maximum(nlen, 1e-6)

    # Perspective projection
    cam_z = 3.1
    zz = cam_z - Pc[:, 2]
    fov = 1.28
    px = (Pc[:, 0] * fov / np.maximum(zz, 0.2) * 0.5 + 0.5) * (size - 1)
    py = (0.5 - Pc[:, 1] * fov / np.maximum(zz, 0.2) * 0.5) * (size - 1)

    # Studio 3-point Song rim-lit shading
    L_key = np.array([0.48, 0.72, 0.50], dtype=np.float32)
    L_key /= np.linalg.norm(L_key)
    L_rim = np.array([-0.62, 0.38, -0.68], dtype=np.float32)
    L_rim /= np.linalg.norm(L_rim)

    # Subtle radial charcoal studio backdrop
    yy, xx = np.mgrid[0:size, 0:size].astype(np.float32)
    rr = np.hypot((xx / size) - 0.5, (yy / size) - 0.5)
    bg_val = np.clip(0.145 - 0.08 * rr, 0.05, 0.16)
    img = np.stack([bg_val * 0.92, bg_val * 0.96, bg_val * 1.08], axis=-1)
    zbuf = np.full((size, size), 1e9, dtype=np.float32)

    # Per-triangle vectorized z-buffered rasterization
    v0 = T[:, 0]
    v1 = T[:, 1]
    v2 = T[:, 2]
    tri_n = np.cross(Pc[v1] - Pc[v0], Pc[v2] - Pc[v0])
    tri_nl = np.linalg.norm(tri_n, axis=1, keepdims=True)
    tri_n = tri_n / np.maximum(tri_nl, 1e-6)
    # Use double-sided normal facing camera for crisp visibility of ribbons & solids
    tri_n = np.where(tri_n[:, 2:3] < 0, -tri_n, tri_n)
    tri_col = (C[v0] + C[v1] + C[v2]) / 3.0
    ndotl = np.clip(np.sum(tri_n * L_key[None, :], axis=1), 0.0, 1.0)
    rim = np.clip(np.sum(tri_n * L_rim[None, :], axis=1), 0.0, 1.0)
    spec = np.power(np.clip(np.sum(tri_n * np.array([0.24, 0.42, 0.87], dtype=np.float32)[None, :], axis=1), 0.0, 1.0), 14.0)
    lit = tri_col * (0.24 + 0.78 * ndotl[:, None]) + np.array([0.92, 0.90, 0.84], dtype=np.float32)[None, :] * (0.34 * spec[:, None]) + np.array([0.46, 0.62, 0.76], dtype=np.float32)[None, :] * (0.22 * rim[:, None])
    lit = np.clip(lit, 0.0, 1.0)

    # Sort back-to-front + z-buffer rasterize
    tri_z = (zz[v0] + zz[v1] + zz[v2]) / 3.0
    order = np.argsort(-tri_z)
    for ti in order:
        i0, i1, i2 = int(v0[ti]), int(v1[ti]), int(v2[ti])
        x0, y0, z0 = float(px[i0]), float(py[i0]), float(zz[i0])
        x1, y1, z1 = float(px[i1]), float(py[i1]), float(zz[i1])
        x2, y2, z2 = float(px[i2]), float(py[i2]), float(zz[i2])
        min_x = max(0, int(math.floor(min(x0, x1, x2))))
        max_x = min(size - 1, int(math.ceil(max(x0, x1, x2))))
        min_y = max(0, int(math.floor(min(y0, y1, y2))))
        max_y = min(size - 1, int(math.ceil(max(y0, y1, y2))))
        if max_x < min_x or max_y < min_y:
            continue
        area = (x1 - x0) * (y2 - y0) - (y1 - y0) * (x2 - x0)
        if abs(area) < 1e-4:
            continue
        gx = np.arange(min_x, max_x + 1, dtype=np.float32)[None, :] + 0.5
        gy = np.arange(min_y, max_y + 1, dtype=np.float32)[:, None] + 0.5
        w0 = ((x1 - x0) * (gy - y0) - (y1 - y0) * (gx - x0)) / area
        w1 = ((x2 - x1) * (gy - y1) - (y2 - y1) * (gx - x1)) / area
        w2 = 1.0 - w0 - w1
        mask = (w0 >= -1e-4) & (w1 >= -1e-4) & (w2 >= -1e-4)
        if not np.any(mask):
            continue
        z_interp = w1 * z0 + w2 * z1 + w0 * z2
        sub_z = zbuf[min_y : max_y + 1, min_x : max_x + 1]
        upd = mask & (z_interp < sub_z)
        if np.any(upd):
            sub_z[upd] = z_interp[upd]
            img[min_y : max_y + 1, min_x : max_x + 1][upd] = lit[ti]

    return Image.fromarray(_to_u8(np.power(img, 1.0 / 2.2)), mode="RGB")


def render_contact_sheet(mesh_dir: Path, tex_dir: Path, preview_out: Path, manifest: dict[str, Any]) -> None:
    """Renders a 4x3 (12-panel) studio visual proof sheet covering all 10 sculpted GLBs + 2 Copernicus maps."""
    tile = 384
    pad = 16
    hdr_h = 56
    lbl_h = 38
    cols, rows = 4, 3
    W = cols * tile + (cols + 1) * pad
    H = hdr_h + rows * (tile + lbl_h) + (rows + 1) * pad
    sheet = Image.new("RGB", (W, H), (16, 18, 22))
    draw = ImageDraw.Draw(sheet)

    draw.text(
        (pad, 14),
        f"Wave-23 (W23-2) Native Houdini {manifest['houdini_version']} ({manifest['license_category']}) "
        f"- 10 Sculpted 3D Boss VFX GLBs ({manifest['total_glb_mib']:.2f} MiB <= {MAX_TOTAL_GLB_MIB:.1f} MiB) + 2 Copernicus 512x512 Maps",
        fill=(238, 224, 186),
    )

    meshes_by_id = {m["id"]: m for m in manifest["meshes"]}
    # Panels 0..9: All 10 GLBs rendered directly from binary GLB buffers!
    view_angles = {
        "sculpted_song_jian": (28.0, 14.0),
        "calligraphic_slash_ribbon": (24.0, 38.0),
        "molten_fissure_ridge": (42.0, 26.0),
        "spear_vortex_helix": (48.0, 18.0),
        "frost_crystal_lance": (30.0, 16.0),
        "whip_dragon_coil": (46.0, 22.0),
        "guqin_sonic_crescent": (24.0, 44.0),
        "vajra_bronze_bell_lattice": (22.0, 18.0),
        "twin_dagger_ink_cross": (18.0, 12.0),
        "palm_dragon_spiral": (32.0, 16.0),
    }
    for idx, spec in enumerate(MESH_SPECS):
        r, c = divmod(idx, cols)
        x0 = pad + c * (tile + pad)
        y0 = hdr_h + pad + r * (tile + lbl_h + pad)
        az, el = view_angles[spec.asset_id]
        thumb = _render_glb_thumbnail(mesh_dir / f"{spec.asset_id}.glb", size=tile, azim_deg=az, elev_deg=el)
        sheet.paste(thumb, (x0, y0))
        draw.rectangle([x0, y0, x0 + tile - 1, y0 + tile - 1], outline=(76, 84, 96), width=1)
        m = meshes_by_id[spec.asset_id]
        draw.text((x0 + 4, y0 + tile + 4), f"{idx + 1}. {spec.asset_id}.glb", fill=(235, 232, 220))
        draw.text(
            (x0 + 4, y0 + tile + 20),
            f"{m['triangles']} tris | {m['vertices']}v | {m['disk_bytes'] / 1024:.1f} KiB | met={m['metallic_factor']:.2f}",
            fill=(152, 186, 188),
        )

    # Panels 10..11: Both Copernicus 512x512 RGBA8 ground maps (composite on dark slate + alpha outline)
    tex_by_id = {t["id"]: t for t in manifest["ground_maps"]}
    for t_i, (tid, ttitle) in enumerate(TEX_SPECS):
        idx = 10 + t_i
        r, c = divmod(idx, cols)
        x0 = pad + c * (tile + pad)
        y0 = hdr_h + pad + r * (tile + lbl_h + pad)
        raw = _load_f32(tex_dir / f"{tid}.png")
        if tid == "calligraphy_ink_telegraph":
            # Visualize sumi-e ink + warm gilt dry-brush highlight on stone parchment so strokes pop honestly
            vis_rgb = np.stack(
                [
                    np.clip(0.82 - 0.68 * raw[:, :, 0] + 0.28 * raw[:, :, 1], 0.0, 1.0),
                    np.clip(0.80 - 0.68 * raw[:, :, 0] + 0.22 * raw[:, :, 1], 0.0, 1.0),
                    np.clip(0.75 - 0.64 * raw[:, :, 0] - 0.12 * raw[:, :, 2], 0.0, 1.0),
                ],
                axis=-1,
            )
            bg = np.array([0.14, 0.15, 0.17], dtype=np.float32)[None, None, :]
            comp = bg * (1.0 - raw[:, :, 3:4]) + vis_rgb * raw[:, :, 3:4]
        else:
            # Visualize dark stone plates + warm ember core along narrow cracks
            vis_rgb = np.stack(
                [
                    np.clip(0.28 * raw[:, :, 1] + 0.96 * raw[:, :, 2] + 0.12 * raw[:, :, 0], 0.0, 1.0),
                    np.clip(0.27 * raw[:, :, 1] + 0.56 * raw[:, :, 2] + 0.08 * raw[:, :, 0], 0.0, 1.0),
                    np.clip(0.28 * raw[:, :, 1] + 0.16 * raw[:, :, 2] + 0.08 * raw[:, :, 0], 0.0, 1.0),
                ],
                axis=-1,
            )
            bg = np.array([0.11, 0.12, 0.14], dtype=np.float32)[None, None, :]
            comp = bg * (1.0 - raw[:, :, 3:4]) + vis_rgb * raw[:, :, 3:4]
        im_t = Image.fromarray(_to_u8(comp), mode="RGB").resize((tile, tile), Image.Resampling.LANCZOS)
        sheet.paste(im_t, (x0, y0))
        draw.rectangle([x0, y0, x0 + tile - 1, y0 + tile - 1], outline=(112, 102, 76), width=1)
        tm = tex_by_id[tid]
        draw.text((x0 + 4, y0 + tile + 4), f"{idx + 1}. {tid}.png (Copernicus 2.0)", fill=(242, 220, 168))
        draw.text(
            (x0 + 4, y0 + tile + 20),
            f"512x512 RGBA8 | {tm['disk_bytes'] / 1024:.1f} KiB | 4px border=0 | {ttitle[:22]}",
            fill=(178, 186, 168),
        )

    preview_out.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(preview_out, format="PNG", optimize=True)


# ---------------------------------------------------------------------------
# Main Orchestrator (Hython Re-Entry + Full Bake)
# ---------------------------------------------------------------------------


def _run_inside_hython(mesh_dir: Path, tex_dir: Path, preview_out: Path | None) -> int:
    hou = houdini_batch_session()
    t0 = time.perf_counter()
    mesh_dir.mkdir(parents=True, exist_ok=True)
    tex_dir.mkdir(parents=True, exist_ok=True)

    mesh_entries: list[dict[str, Any]] = []
    for spec in MESH_SPECS:
        t1 = time.perf_counter()
        out_glb = mesh_dir / f"{spec.asset_id}.glb"
        print(f"  [sculpting] {spec.asset_id}.glb ...", flush=True)
        metrics, nodes = MESH_BUILDERS[spec.asset_id](hou, out_glb)
        print(
            f"  [exported]  {spec.asset_id + '.glb':32s} {metrics['triangles']:4d} tris | "
            f"{metrics['vertices']:4d} verts | {metrics['disk_bytes'] / 1024.0:6.1f} KiB | "
            f"{time.perf_counter() - t1:.2f}s",
            flush=True,
        )
        mesh_entries.append(
            {
                "id": spec.asset_id,
                "file": f"{spec.asset_id}.glb",
                "title": spec.title,
                "styles": list(spec.styles),
                "axis_note": spec.axis_note,
                "houdini_nodes": nodes,
                **metrics,
            }
        )

    ground_entries: list[dict[str, Any]] = []
    scratch = resolve_temp_dir("jianghu")
    scratch.mkdir(parents=True, exist_ok=True)
    cop_bakers = {
        "calligraphy_ink_telegraph": bake_cop_calligraphy_ink_telegraph,
        "cracked_earth_fissure": bake_cop_cracked_earth_fissure,
    }
    with tempfile.TemporaryDirectory(prefix="w23_boss_cop_", dir=scratch) as temp:
        tmp_dir = Path(temp)
        for tid, title in TEX_SPECS:
            t1 = time.perf_counter()
            print(f"  [cop-bake]  {tid}.png ...", flush=True)
            img_u8, nodes = cop_bakers[tid](hou, tmp_dir)
            out_png = tex_dir / f"{tid}.png"
            Image.fromarray(img_u8, mode="RGBA").save(out_png, format="PNG", optimize=True)
            disk_bytes = out_png.stat().st_size
            sha = _sha256_file(out_png)
            print(
                f"  [baked]     {tid + '.png':32s} 512x512 RGBA8 | {disk_bytes / 1024.0:6.1f} KiB | "
                f"{time.perf_counter() - t1:.2f}s",
                flush=True,
            )
            ground_entries.append(
                {
                    "id": tid,
                    "file": f"../boss_styles/{tid}.png",
                    "title": title,
                    "width": TEX_SIZE,
                    "height": TEX_SIZE,
                    "border_zero_px": BORDER_PX,
                    "disk_bytes": disk_bytes,
                    "sha256": sha,
                    "houdini_nodes": nodes,
                    "channel_stats": _channel_stats(img_u8),
                }
            )

    total_glb_bytes = sum(m["disk_bytes"] for m in mesh_entries)
    manifest = {
        "schema_version": 1,
        "contract": "W23-2 Contract A",
        "houdini_version": hou.applicationVersionString(),
        "license_category": str(hou.licenseCategory()).split(".")[-1],
        "total_glb_bytes": total_glb_bytes,
        "total_glb_mib": round(total_glb_bytes / (1024.0 * 1024.0), 4),
        "max_glb_mib_budget": MAX_TOTAL_GLB_MIB,
        "meshes": mesh_entries,
        "ground_maps": ground_entries,
    }
    (mesh_dir / MANIFEST_NAME).write_text(
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )

    if errs := audit_boss_vfx_3d(mesh_dir, tex_dir):
        raise RuntimeError("Self-audit failed:\n" + "\n".join(f"  - {e}" for e in errs))
    if preview_out is not None:
        render_contact_sheet(mesh_dir, tex_dir, preview_out, manifest)
        print(f"  [preview]   wrote studio contact sheet -> {preview_out}", flush=True)
    print(
        f"[bake_boss_vfx_3d_houdini22 DONE] {len(mesh_entries)}/10 GLBs ({manifest['total_glb_mib']:.3f} MiB <= {MAX_TOTAL_GLB_MIB:.1f} MiB) + "
        f"{len(ground_entries)}/2 Copernicus 512x512 RGBA8 PNGs | "
        f"Houdini {manifest['houdini_version']} ({manifest['license_category']}) | "
        f"elapsed={time.perf_counter() - t0:.2f}s",
        flush=True,
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mesh-dir", type=Path, default=DEFAULT_MESH_DIR)
    parser.add_argument("--tex-dir", type=Path, default=DEFAULT_TEX_DIR)
    parser.add_argument("--write", action="store_true", help="Run live Houdini 22.0.508 Indie 3D GLB + Copernicus bake")
    parser.add_argument("--audit", action="store_true", help="Offline audit of manifest, 10 GLBs, and 2 ground PNGs")
    parser.add_argument("--preview-out", type=Path, default=None, help="Path for 4x3 studio contact sheet PNG")
    parser.add_argument("--ocl-device", choices=("CPU", "GPU"), default="CPU")
    parser.add_argument("--max-threads", type=int, default=8)
    args = parser.parse_args(argv)

    if args.audit and not args.write:
        errs = audit_boss_vfx_3d(args.mesh_dir.resolve(), args.tex_dir.resolve())
        if errs:
            print("[boss_vfx_3d_audit FAIL]\n" + "\n".join(f"  - {e}" for e in errs), file=sys.stderr)
            return 1
        man = json.loads((args.mesh_dir / MANIFEST_NAME).read_text(encoding="utf-8"))
        print(
            f"[boss_vfx_3d_audit PASS] {len(man['meshes'])}/10 GLBs ({man['total_glb_mib']:.3f} <= {MAX_TOTAL_GLB_MIB:.1f} MiB) + "
            f"{len(man['ground_maps'])}/2 Copernicus 512x512 PNGs | Houdini {man['houdini_version']} ({man['license_category']})"
        )
        if args.preview_out is not None:
            render_contact_sheet(args.mesh_dir.resolve(), args.tex_dir.resolve(), args.preview_out.resolve(), man)
        return 0

    if not args.write:
        parser.print_help()
        return 0

    if "hou" in sys.modules or Path(sys.executable).stem.lower() == "hython":
        return _run_inside_hython(
            args.mesh_dir.resolve(),
            args.tex_dir.resolve(),
            args.preview_out.resolve() if args.preview_out else None,
        )

    hython = find_houdini_executable("hython")
    if hython is None:
        print("ERROR: Houdini hython executable not found (set JIANGHU_HYTHON or install Houdini 22).", file=sys.stderr)
        return 2
    env = build_houdini_safe_env(ocl_device=args.ocl_device, max_threads=args.max_threads)
    cmd = [
        str(hython),
        str(Path(__file__).resolve()),
        "--write",
        "--mesh-dir",
        str(args.mesh_dir.resolve()),
        "--tex-dir",
        str(args.tex_dir.resolve()),
        "--ocl-device",
        args.ocl_device,
        "--max-threads",
        str(args.max_threads),
    ]
    if args.preview_out is not None:
        cmd.extend(["--preview-out", str(args.preview_out.resolve())])
    return subprocess.run(cmd, env=env, check=False).returncode


if __name__ == "__main__":
    raise SystemExit(main())
