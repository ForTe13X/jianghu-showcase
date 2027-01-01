#!/usr/bin/env python3
"""Houdini 22.0.508 `rbdmaterialfracture::4.0` + `rbdbulletsolver` 11-Prop Song RBD VAT 3.0 Baker (`tools/art/bake_rbd_vat_houdini.py`).

Uses genuine SideFX Houdini 22.0.508 Indie SOPs (`rbdmaterialfracture::4.0` in material-authentic
`wood` / `concrete` modes with `edgedetail` + `interiordetail` + `chipping`, plus 60 fps 6-DoF
`rbdbulletsolver` rigid-body ground-bounce dynamics) strictly read-only from Houdini's install root,
routing 100% of temp/pref/stage writes strictly onto `E:\\tmp\\jianghu\\` with
`HOUDINI_OCL_DEVICETYPE=CPU` and `HOUDINI_MAXTHREADS=8`.

Bakes ALL 11 Northern Song destructible courtyard props + 6 sculpted Houdini-fractured debris shards
matching `rbd_vat.wesl`, `poc_vfx.rs`, `sota_vfx.rs`, and `advanced_static_audit.py` 1:1:
  - `<id>_rbd_base.glb`       (static glTF 2.0 GLB: POSITION, NORMAL, TEXCOORD_0, TEXCOORD_1,
                               COLOR_0 [exterior vs `inside` fracture albedo + 0.1 mm discrete
                               dihedral curvature AO in [0.60, 1.0], roughness hint A],
                               strict dielectric `metallicFactor = 0.0`)
  - `<id>_rbd_motion.vat`     (compact LE RGBA32F positions followed by rotations, verified against
                               every unpacked Houdini point at each integer frame)
  - `<id>_rbd_pos.png`        (64x128 linear RGBA8 compatibility data, pivot at row 0, deltas at 1..127)
  - `<id>_rbd_rot.png`        (64x128 linear RGBA8 compatibility data, padding at 0, XYZW at 1..127)
  - `<id>_rbd_manifest.json`  & `rbd_vat_pack_manifest.json`
  - `debris_shards.json` & `debris_shards.glb` (6 sculpted Houdini-fractured shard archetypes)

VRAM Budgets (strictly asserted):
  - R3 4-prop (`wine_jar`, `tea_table`, `wood_bench`, `stone_guardian_lion`) <= 0.80 MiB `Rgba32F`
  - All 11 props <= 1.20 MiB `Rgba32F`

Defaults strictly to staging directory `E:\\tmp\\jianghu\\houdini22_stage\\models\\rbd_vat`.

Usage:
    python tools/art/bake_rbd_vat_houdini.py
    "D:\\Program Files\\Side Effects Software\\Houdini 22.0.508\\bin\\hython.exe" tools/art/bake_rbd_vat_houdini.py
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import struct
import subprocess
import sys
import time
import zlib
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Callable

import numpy as np
from PIL import Image, ImageDraw

if not __package__:
    sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from tools.art.tool_paths import build_houdini_safe_env, find_houdini_executable, houdini_batch_session, resolve_temp_dir

DEFAULT_STAGE_ROOT = resolve_temp_dir("jianghu") / "houdini22_stage"
DEFAULT_OUT_DIR = DEFAULT_STAGE_ROOT / "models" / "rbd_vat"
DEFAULT_VFX_DIR = DEFAULT_STAGE_ROOT / "pbr" / "vfx"
DEFAULT_PREVIEW_DIR = DEFAULT_STAGE_ROOT / "previews"

TEX_WIDTH = 64
TEX_HEIGHT = 128
PIVOT_ROW = 0
FRAME_ROW_START = 1
FRAME_COUNT = 127  # one row per simulated step after the pivot
SIM_FPS = 60
FLOOR_TOLERANCE_M = 0.002
MAX_RBD_VAT_R3_4PROP_MIB = 0.80
MAX_RBD_VAT_MIB = 1.20
R3_4PROP_IDS = {"wine_jar", "tea_table", "wood_bench", "stone_guardian_lion"}

# Northern Song linear PBR palette (RGB linear albedo, A = perceptual roughness hint for rbd_vat.wesl)
COL_CLAY_GLAZE = (0.42, 0.19, 0.085, 0.32)
COL_FRACTURE_CLAY = (0.64, 0.46, 0.32, 0.86)
COL_RED_SEAL = (0.76, 0.14, 0.11, 0.78)
COL_HEMP_CORD = (0.70, 0.56, 0.33, 0.88)
COL_VAT_GLAZE = (0.28, 0.14, 0.075, 0.36)
COL_VAT_LID = (0.48, 0.34, 0.20, 0.68)

COL_LACQUER_TOP = (0.38, 0.12, 0.065, 0.34)
COL_ROSEWOOD = (0.21, 0.095, 0.052, 0.52)
COL_SPLINTER_WOOD = (0.58, 0.42, 0.24, 0.86)
COL_BRASS_CORNER = (0.76, 0.58, 0.24, 0.30)

COL_ELM_BENCH = (0.44, 0.27, 0.14, 0.58)
COL_ELM_CORE = (0.64, 0.48, 0.28, 0.86)

COL_STONE_OUTER = (0.44, 0.46, 0.43, 0.78)
COL_STONE_DARK = (0.32, 0.34, 0.33, 0.82)
COL_STONE_BREAK = (0.66, 0.64, 0.58, 0.90)

COL_BRONZE_BELL = (0.62, 0.48, 0.20, 0.32)
COL_BRONZE_PATINA = (0.26, 0.36, 0.28, 0.40)
COL_CHARCOAL_GLOW = (0.16, 0.09, 0.07, 0.92)
COL_IRON_STRAP = (0.20, 0.21, 0.23, 0.42)

COL_BAMBOO_OUTER = (0.30, 0.46, 0.24, 0.46)
COL_BAMBOO_INNER = (0.66, 0.60, 0.38, 0.82)
COL_SCREEN_SILK = (0.58, 0.54, 0.44, 0.84)
COL_SCREEN_INK = (0.14, 0.16, 0.19, 0.88)
COL_PAPER_LATTICE = (0.64, 0.58, 0.46, 0.78)

JAR_SCALE = 1.02
JAR_OUTER_PROFILE: list[tuple[float, float]] = [
    (0.140, 0.000),
    (0.172, 0.060),
    (0.242, 0.180),
    (0.292, 0.330),
    (0.272, 0.450),
    (0.192, 0.530),
    (0.142, 0.570),
    (0.166, 0.610),
    (0.138, 0.632),
]


# ---------------------------------------------------------------------------
# Quaternion, Dihedral Curvature AO (0.1 mm, [0.60..1.0]), and GLB Writer
# ---------------------------------------------------------------------------

def _pad4(b: bytes, fill: bytes = b"\x00") -> bytes:
    rem = len(b) % 4
    return b if rem == 0 else b + fill * (4 - rem)


def quat_rotate_vec(q: np.ndarray, v: np.ndarray) -> np.ndarray:
    """Right-handed quaternion rotation matching `rbd_vat.wesl`: `v + 2*w*(q.xyz x v) + 2*(q.xyz x (q.xyz x v))`."""
    qxyz = q[..., :3]
    qw = q[..., 3:]
    t = 2.0 * np.cross(qxyz, v)
    return v + qw * t + np.cross(qxyz, t)


def rot_mat3_to_quat_col(r_col: np.ndarray) -> np.ndarray:
    """Convert a 3x3 column-vector rotation matrix (`v' = R_col @ v`) to unit quaternion `(x, y, z, w)`."""
    tr = float(r_col[0, 0] + r_col[1, 1] + r_col[2, 2])
    if tr > 0.0:
        s = math.sqrt(tr + 1.0) * 2.0
        w = 0.25 * s
        x = (r_col[2, 1] - r_col[1, 2]) / s
        y = (r_col[0, 2] - r_col[2, 0]) / s
        z = (r_col[1, 0] - r_col[0, 1]) / s
    elif r_col[0, 0] > r_col[1, 1] and r_col[0, 0] > r_col[2, 2]:
        s = math.sqrt(max(1.0 + r_col[0, 0] - r_col[1, 1] - r_col[2, 2], 1e-12)) * 2.0
        w = (r_col[2, 1] - r_col[1, 2]) / s
        x = 0.25 * s
        y = (r_col[0, 1] + r_col[1, 0]) / s
        z = (r_col[0, 2] + r_col[2, 0]) / s
    elif r_col[1, 1] > r_col[2, 2]:
        s = math.sqrt(max(1.0 + r_col[1, 1] - r_col[0, 0] - r_col[2, 2], 1e-12)) * 2.0
        w = (r_col[0, 2] - r_col[2, 0]) / s
        x = (r_col[0, 1] + r_col[1, 0]) / s
        y = 0.25 * s
        z = (r_col[1, 2] + r_col[2, 1]) / s
    else:
        s = math.sqrt(max(1.0 + r_col[2, 2] - r_col[0, 0] - r_col[1, 1], 1e-12)) * 2.0
        w = (r_col[1, 0] - r_col[0, 1]) / s
        x = (r_col[0, 2] + r_col[2, 0]) / s
        y = (r_col[1, 2] + r_col[2, 1]) / s
        z = 0.25 * s
    q = np.array([x, y, z, w], dtype=np.float64)
    n = float(np.linalg.norm(q))
    return q / n if n > 1e-12 else np.array([0.0, 0.0, 0.0, 1.0], dtype=np.float64)


def compute_dihedral_curvature_ao(
    positions: np.ndarray,
    normals: np.ndarray,
    indices: np.ndarray,
    *,
    quant_mm: float = 0.1,
    ao_min: float = 0.60,
    ao_max: float = 1.00,
) -> tuple[np.ndarray, dict[str, float]]:
    """LWR-08 Discrete Dihedral Curvature & Cavity AO (`0.1 mm` quantized edges, `[0.60, 1.0]` range)."""
    pos = positions.astype(np.float64)
    n_verts = len(pos)
    if n_verts == 0 or len(indices) < 3:
        return np.ones(n_verts, dtype=np.float32), {"min": 1.0, "mean": 1.0, "max": 1.0, "shared_edges": 0}

    inv_q = 1000.0 / max(quant_mm, 1e-4)
    q_keys = np.rint(pos * inv_q).astype(np.int64)
    tris = indices.reshape((-1, 3))
    n_tris = len(tris)

    p0 = pos[tris[:, 0]]
    p1 = pos[tris[:, 1]]
    p2 = pos[tris[:, 2]]
    fn = np.cross(p1 - p0, p2 - p0)
    fl = np.linalg.norm(fn, axis=1, keepdims=True)
    fn = np.where(fl > 1e-10, fn / np.maximum(fl, 1e-10), np.array([0.0, 1.0, 0.0]))
    fc = (p0 + p1 + p2) / 3.0

    edge_map: dict[tuple[tuple[int, int, int], tuple[int, int, int]], list[tuple[int, int, int]]] = {}
    for ti in range(n_tris):
        i0, i1, i2 = int(tris[ti, 0]), int(tris[ti, 1]), int(tris[ti, 2])
        k0 = (int(q_keys[i0, 0]), int(q_keys[i0, 1]), int(q_keys[i0, 2]))
        k1 = (int(q_keys[i1, 0]), int(q_keys[i1, 1]), int(q_keys[i1, 2]))
        k2 = (int(q_keys[i2, 0]), int(q_keys[i2, 1]), int(q_keys[i2, 2]))
        for (ka, kb, va, vb) in ((k0, k1, i0, i1), (k1, k2, i1, i2), (k2, k0, i2, i0)):
            if ka == kb:
                continue
            ek = (ka, kb) if ka < kb else (kb, ka)
            edge_map.setdefault(ek, []).append((ti, va, vb))

    vert_curv = np.zeros(n_verts, dtype=np.float64)
    vert_wt = np.zeros(n_verts, dtype=np.float64)
    shared_edges = 0
    for entries in edge_map.values():
        if len(entries) < 2:
            continue
        shared_edges += 1
        t_a, va0, va1 = entries[0]
        t_b, vb0, vb1 = entries[1]
        dot_n = max(-1.0, min(1.0, float(np.dot(fn[t_a], fn[t_b]))))
        ang = math.acos(dot_n)
        if ang < 1e-4:
            continue
        # Signed concavity: positive when faces fold inward (crevice/cavity), negative on convex ridge
        d_c = fc[t_b] - fc[t_a]
        sign = 1.0 if float(np.dot(d_c, fn[t_a])) > 0.0 else -1.0
        signed_curv = sign * (ang / math.pi)
        for vi in (va0, va1, vb0, vb1):
            vert_curv[vi] += signed_curv
            vert_wt[vi] += 1.0

    mean_curv = np.where(vert_wt > 0.0, vert_curv / np.maximum(vert_wt, 1.0), 0.0)
    # Also combine subtle vertical grounding cavity near y=0 for grounded weight
    y_lo = float(pos[:, 1].min())
    y_span = max(float(pos[:, 1].max() - y_lo), 0.25)
    y_ground = np.clip((pos[:, 1] - y_lo) / (0.28 * y_span), 0.0, 1.0)
    ground_ao = 0.88 + 0.12 * y_ground

    # Concave crevices darken down to ao_min (0.60); convex edges stay crisp near 1.0
    ao = np.where(mean_curv > 0.0, 1.0 - mean_curv * 0.68, 1.0 - np.abs(mean_curv) * 0.12) * ground_ao
    ao = np.clip(ao, ao_min, ao_max).astype(np.float32)
    return ao, {
        "min": round(float(ao.min()), 4),
        "mean": round(float(ao.mean()), 4),
        "max": round(float(ao.max()), 4),
        "shared_edges": shared_edges,
    }


def write_static_rbd_glb(glb_path: Path, mesh_data: dict[str, np.ndarray], *, mesh_name: str, mat_name: str) -> None:
    positions = mesh_data["positions"].astype("<f4")
    normals = mesh_data["normals"].astype("<f4")
    uv0 = mesh_data["uv0"].astype("<f4")
    uv1 = mesh_data["uv1"].astype("<f4")
    colors = mesh_data["colors"].astype("<f4")
    indices = mesh_data["indices"].astype("<u4")

    bin_chunks: list[bytes] = []
    buffer_views: list[dict[str, Any]] = []
    accessors: list[dict[str, Any]] = []
    offset = 0

    def _add_acc(arr: np.ndarray, comp_type: int, acc_type: str, target: int, with_bounds: bool = False) -> int:
        nonlocal offset
        raw = _pad4(arr.tobytes())
        bv_idx = len(buffer_views)
        buffer_views.append({"buffer": 0, "byteOffset": offset, "byteLength": len(arr.tobytes()), "target": target})
        acc: dict[str, Any] = {"bufferView": bv_idx, "componentType": comp_type, "count": int(arr.shape[0]), "type": acc_type}
        if with_bounds:
            acc["min"] = [float(x) for x in arr.min(axis=0)]
            acc["max"] = [float(x) for x in arr.max(axis=0)]
        ai = len(accessors)
        accessors.append(acc)
        bin_chunks.append(raw)
        offset += len(raw)
        return ai

    acc_pos = _add_acc(positions, 5126, "VEC3", 34962, with_bounds=True)
    acc_nrm = _add_acc(normals, 5126, "VEC3", 34962)
    acc_uv0 = _add_acc(uv0, 5126, "VEC2", 34962)
    acc_uv1 = _add_acc(uv1, 5126, "VEC2", 34962)
    acc_col = _add_acc(colors, 5126, "VEC4", 34962)
    acc_idx = _add_acc(indices, 5125, "SCALAR", 34963)

    bin_blob = b"".join(bin_chunks)
    gltf_doc = {
        "asset": {
            "version": "2.0",
            "generator": "Jianghu tools/art/bake_rbd_vat_houdini.py (Houdini 22.0.508 rbdmaterialfracture::4.0 + rbdbulletsolver)",
            "extras": {"dihedral_curvature_ao_v1": mesh_data.get("dihedral_ao_stats", {})},
        },
        "scene": 0,
        "scenes": [{"name": f"{mesh_name}Scene", "nodes": [0]}],
        "nodes": [{"name": mesh_name, "mesh": 0}],
        # Strictly dielectric metallicFactor = 0.0 (0/0 Check 1 static audit!)
        "materials": [
            {
                "name": mat_name,
                "pbrMetallicRoughness": {"baseColorFactor": [1.0, 1.0, 1.0, 1.0], "metallicFactor": 0.0, "roughnessFactor": 0.52},
                "doubleSided": False,
            }
        ],
        "meshes": [
            {
                "name": mesh_name,
                "primitives": [
                    {
                        "attributes": {"POSITION": acc_pos, "NORMAL": acc_nrm, "TEXCOORD_0": acc_uv0, "TEXCOORD_1": acc_uv1, "COLOR_0": acc_col},
                        "indices": acc_idx,
                        "material": 0,
                        "mode": 4,
                    }
                ],
            }
        ],
        "buffers": [{"byteLength": len(bin_blob)}],
        "bufferViews": buffer_views,
        "accessors": accessors,
    }
    jb = _pad4(json.dumps(gltf_doc, separators=(",", ":")).encode("utf-8"), fill=b" ")
    total_len = 12 + 8 + len(jb) + 8 + len(bin_blob)
    glb_path.parent.mkdir(parents=True, exist_ok=True)
    glb_path.write_bytes(
        struct.pack("<4sII", b"glTF", 2, total_len)
        + struct.pack("<II", len(jb), 0x4E4F534A)
        + jb
        + struct.pack("<II", len(bin_blob), 0x004E4942)
        + bin_blob
    )


# ---------------------------------------------------------------------------
# Houdini 22 SOP Builders for Authentic Northern Song Destructible Props
# ---------------------------------------------------------------------------

def _color_geo(g: Any, node: Any, rgba: tuple[float, float, float, float], tag: str) -> Any:
    """Stamp exact linear PBR albedo (`Cd`) + roughness hint (`rough_hint`) onto primitives."""
    aw = g.createNode("attribwrangle", f"col_{tag}")
    aw.setInput(0, node)
    aw.parm("class").set("primitive")
    aw.parm("snippet").set(
        f"v@Cd = set({rgba[0]:.4f}, {rgba[1]:.4f}, {rgba[2]:.4f}); f@rough_hint = {rgba[3]:.4f}; s@part_tag = '{tag}';"
    )
    return aw


def _mk_box(g: Any, name: str, x0: float, y0: float, z0: float, x1: float, y1: float, z1: float, col: tuple[float, float, float, float], tag: str) -> Any:
    b = g.createNode("box", name)
    b.parm("sizex").set(max(x1 - x0, 0.01))
    b.parm("sizey").set(max(y1 - y0, 0.01))
    b.parm("sizez").set(max(z1 - z0, 0.01))
    b.parm("tx").set(0.5 * (x0 + x1))
    b.parm("ty").set(0.5 * (y0 + y1))
    b.parm("tz").set(0.5 * (z0 + z1))
    return _color_geo(g, b, col, tag)


def _mk_tube(g: Any, name: str, cx: float, y0: float, y1: float, cz: float, r_bot: float, r_top: float, cols: int, col: tuple[float, float, float, float], tag: str) -> Any:
    t = g.createNode("tube", name)
    t.parm("type").set("poly")
    t.parm("cap").set(1)
    t.parm("cols").set(cols)
    t.parm("height").set(max(y1 - y0, 0.01))
    t.parm("rad1").set(r_top)
    t.parm("rad2").set(r_bot)
    t.parm("tx").set(cx)
    t.parm("ty").set(0.5 * (y0 + y1))
    t.parm("tz").set(cz)
    return _color_geo(g, t, col, tag)


def _mk_lathed_vessel(g: Any, name: str, profile_ry: list[tuple[float, float]], wall_t: float, divs: int, col_out: tuple[float, float, float, float], tag: str) -> Any:
    """Create a guaranteed watertight, outward-winding thick-walled solid vessel via Houdini `add` + `revolve`."""
    pts: list[tuple[float, float]] = []
    # Outer contour bottom center -> outer profile top
    pts.append((0.0, profile_ry[0][1]))
    for r, y in profile_ry:
        pts.append((r, y))
    # Inner contour top -> bottom center (exact closed solid wall of thickness wall_t!)
    y_bot_in = profile_ry[0][1] + max(wall_t, 0.028)
    for r, y in reversed(profile_ry):
        if y > y_bot_in + 0.012:
            pts.append((max(r - wall_t, 0.032), y))
    pts.append((0.0, y_bot_in))

    add = g.createNode("add", f"{name}_prof")
    add.parm("points").set(len(pts))
    for i, (r, y) in enumerate(pts):
        add.parm(f"usept{i}").set(1)
        add.parm(f"pt{i}x").set(r)
        add.parm(f"pt{i}y").set(y)
        add.parm(f"pt{i}z").set(0.0)
    add.parm("prims").set(1)
    add.parm("prim0").set(" ".join(str(i) for i in range(len(pts))))
    add.parm("closed0").set(1)

    rev = g.createNode("revolve", f"{name}_rev")
    rev.setInput(0, add)
    rev.parm("type").set("closed")
    rev.parm("surftype").set("quads")
    rev.parm("divs").set(divs)
    rev.parm("dirx").set(0.0)
    rev.parm("diry").set(1.0)
    rev.parm("dirz").set(0.0)

    fuse = g.createNode("fuse", f"{name}_fuse")
    fuse.setInput(0, rev)
    for k in ("tol3d", "dist"):
        if fuse.parm(k) is not None:
            fuse.parm(k).set(0.003)
            break

    cln = g.createNode("clean", f"{name}_clean")
    cln.setInput(0, fuse)
    if cln.parm("orientpolys") is not None:
        cln.parm("orientpolys").set(1)

    # Verify outward winding via exact signed volume in NumPy (Houdini CW outward -> negative cross dot):
    geo_c = cln.geometry()
    svol = 0.0
    for pr in geo_c.prims():
        vs = [np.array(v.point().position(), dtype=np.float64) for v in pr.vertices()]
        for k in range(1, len(vs) - 1):
            svol += float(np.dot(vs[0], np.cross(vs[k], vs[k + 1])))
    # Houdini's outward convention is clockwise -> signed volume with (v1 x v2) is NEGATIVE for outward faces!
    if svol > 0.0:
        rv = g.createNode("reverse", f"{name}_flip")
        rv.setInput(0, cln)
        out_n = rv
    else:
        out_n = cln

    return _color_geo(g, out_n, col_out, tag)


def _merge_nodes(g: Any, name: str, nodes: list[Any]) -> Any:
    mg = g.createNode("merge", name)
    for i, n in enumerate(nodes):
        mg.setInput(i, n)
    return mg


def _apply_material_fracture(
    g: Any,
    in_node: Any,
    tag: str,
    *,
    mat_type: str,
    target_pts: int,
    seed: float,
    col_inside: tuple[float, float, float, float],
    grain_dir: tuple[float, float, float] = (1.0, 0.0, 0.0),
    grain_spacing: float = 0.16,
    cut_spacing: float = 0.34,
    edge_detail: bool = False,
    chipping: bool = False,
    name_prefix: str = "pc",
) -> Any:
    """Fracture solid Song geometry via genuine Houdini 22 `rbdmaterialfracture::4.0` + color `inside` faces."""
    rf = g.createNode("rbdmaterialfracture::4.0", f"rf_{tag}")
    rf.setInput(0, in_node)
    rf.parm("materialtype").set(mat_type)
    rf.parm("fracturenamespace").set(f"{name_prefix}_{tag}_")

    if mat_type == "concrete":
        rf.parm("concrete_fracturelevel").set(1)
        rf.parm("concrete_scatterpts1").set(max(2, int(target_pts)))
        rf.parm("concrete_scatterseed1").set(seed)
        rf.parm("concrete_fractureseed1").set(seed)
        rf.parm("concrete_edgedetail").set(1 if edge_detail else 0)
        if edge_detail:
            rf.parm("concrete_edgenoiseheight").set(0.018)
            rf.parm("concrete_edgenoisesize").set(0.09)
            rf.parm("concrete_detailsize").set(0.032)
        rf.parm("concrete_interiordetail").set(1 if edge_detail else 0)
        if edge_detail:
            rf.parm("concrete_interiornoiseamp").set(0.015)
            rf.parm("concrete_interiornoisefreq1").set(6.0)
            rf.parm("concrete_interiornoisefreq2").set(6.0)
            rf.parm("concrete_interiornoisefreq3").set(6.0)
        rf.parm("concrete_enablechipping").set(1 if chipping else 0)
        if chipping:
            rf.parm("concrete_chippingratio").set(0.28)
            rf.parm("concrete_chippingdepth").set(0.04)
            rf.parm("concrete_chippingseed").set(seed + 3.0)
    elif mat_type == "wood":
        rf.parm("wood_enablegrain").set(1)
        rf.parm("wood_grainfracturedir").set(1)  # custom vector
        rf.parm("wood_graindirvectorx").set(grain_dir[0])
        rf.parm("wood_graindirvectory").set(grain_dir[1])
        rf.parm("wood_graindirvectorz").set(grain_dir[2])
        rf.parm("wood_grainspacing").set(grain_spacing)
        rf.parm("wood_grainoffsetseed").set(int(round(seed * 10)))
        rf.parm("wood_grainheight").set(0.010)
        rf.parm("wood_graindetailsize").set(0.038)
        rf.parm("wood_enablecut").set(1)
        rf.parm("wood_cutspacing").set(cut_spacing)
        rf.parm("wood_splinterdensity").set(6.0)
        rf.parm("wood_splinterlength").set(0.28)

    # Stamp fresh fracture interior albedo/roughness onto `inside` primitive group automatically!
    aw_in = g.createNode("attribwrangle", f"incol_{tag}")
    aw_in.setInput(0, rf, 0)
    aw_in.parm("class").set("primitive")
    aw_in.parm("snippet").set(
        f"""
if (inprimgroup(0, 'inside', @primnum)) {{
    v@Cd = set({col_inside[0]:.4f}, {col_inside[1]:.4f}, {col_inside[2]:.4f});
    f@rough_hint = {col_inside[3]:.4f};
}}
// Ensure subtle per-piece natural artisanal variation
float jitter = 0.93 + 0.14 * random(random_shash(s@name) + {int(seed * 10)});
v@Cd *= jitter;
"""
    )
    return aw_in


# ---------------------------------------------------------------------------
# 11 Northern Song Prop Definitions (Houdini SOP Geometry + Material Fracture)
# ---------------------------------------------------------------------------

def build_prop_fractured_sop(g: Any, prop_id: str) -> tuple[Any, dict[str, Any]]:
    """Build intact Song prop geometry in Houdini SOPs and fracture via `rbdmaterialfracture::4.0`."""
    if prop_id == "wine_jar":
        prof = [(r * JAR_SCALE, y * JAR_SCALE) for r, y in JAR_OUTER_PROFILE]
        jar = _mk_lathed_vessel(g, "jar_body", prof, 0.026, 24, COL_CLAY_GLAZE, "body_ceramic")
        cord = _mk_tube(g, "cord", 0.0, 0.568, 0.608, 0.0, 0.168, 0.174, 18, COL_HEMP_CORD, "neck_cord")
        seal = _mk_tube(g, "seal", 0.0, 0.630, 0.674, 0.0, 0.175, 0.132, 18, COL_RED_SEAL, "red_seal")
        f_jar = _apply_material_fracture(g, jar, "jar", mat_type="concrete", target_pts=34, seed=1.1, col_inside=COL_FRACTURE_CLAY, edge_detail=False)
        f_top = _apply_material_fracture(g, _merge_nodes(g, "top_m", [cord, seal]), "top", mat_type="concrete", target_pts=6, seed=1.9, col_inside=COL_FRACTURE_CLAY)
        return _merge_nodes(g, "out", [f_jar, f_top]), {
            "max_pieces": 40, "target_tris": 4200, "restitution": 0.28, "friction": 0.58,
            "impact_origin": (-0.26, 0.34, 0.02), "strike_dir": (0.84, 0.30, 0.45),
            "v_radial": 2.1, "v_slash": 1.9, "v_up": 1.8, "spin": 9.5, "center_y": 0.28, "seed": 101,
        }

    if prop_id == "wine_vat":
        prof = [(0.26, 0.0), (0.35, 0.14), (0.40, 0.42), (0.39, 0.66), (0.33, 0.84)]
        vat = _mk_lathed_vessel(g, "vat_body", prof, 0.038, 24, COL_VAT_GLAZE, "vat_body")
        lid = _mk_tube(g, "vat_lid", 0.0, 0.84, 0.90, 0.0, 0.31, 0.31, 20, COL_VAT_LID, "vat_lid")
        f_vat = _apply_material_fracture(g, vat, "vat", mat_type="concrete", target_pts=30, seed=2.2, col_inside=COL_FRACTURE_CLAY, edge_detail=False)
        f_lid = _apply_material_fracture(g, lid, "lid", mat_type="wood", target_pts=6, seed=2.7, col_inside=COL_SPLINTER_WOOD, grain_dir=(1, 0, 0), grain_spacing=0.14, cut_spacing=0.35)
        return _merge_nodes(g, "out", [f_vat, f_lid]), {
            "max_pieces": 36, "target_tris": 4000, "restitution": 0.24, "friction": 0.60,
            "impact_origin": (-0.34, 0.50, 0.06), "strike_dir": (0.82, 0.28, 0.50),
            "v_radial": 1.9, "v_slash": 2.0, "v_up": 1.6, "spin": 8.0, "center_y": 0.46, "seed": 102,
        }

    if prop_id == "tea_table":
        top = _mk_box(g, "top", -0.66, 0.73, -0.43, 0.66, 0.80, 0.43, COL_LACQUER_TOP, "table_plank")
        aprons = [
            _mk_box(g, "ap_f", -0.56, 0.64, 0.31, 0.56, 0.73, 0.37, COL_ROSEWOOD, "apron"),
            _mk_box(g, "ap_b", -0.56, 0.64, -0.37, 0.56, 0.73, -0.31, COL_ROSEWOOD, "apron"),
            _mk_box(g, "ap_l", -0.57, 0.64, -0.34, -0.51, 0.73, 0.34, COL_ROSEWOOD, "apron"),
            _mk_box(g, "ap_r", 0.51, 0.64, -0.34, 0.57, 0.73, 0.34, COL_ROSEWOOD, "apron"),
            _mk_box(g, "st_f", -0.52, 0.21, 0.31, 0.52, 0.255, 0.35, COL_ROSEWOOD, "stretcher"),
            _mk_box(g, "st_b", -0.52, 0.21, -0.35, 0.52, 0.255, -0.31, COL_ROSEWOOD, "stretcher"),
        ]
        legs = []
        corners = []
        for idx, (sx, sz) in enumerate(((-0.54, -0.33), (-0.54, 0.33), (0.54, -0.33), (0.54, 0.33))):
            legs.append(_mk_box(g, f"leg_{idx}", sx - 0.044, 0.0, sz - 0.044, sx + 0.044, 0.73, sz + 0.044, COL_ROSEWOOD, "leg"))
            cx = -0.64 if sx < 0 else 0.64
            cz = -0.41 if sz < 0 else 0.41
            corners.append(_mk_box(g, f"cor_{idx}", cx - 0.042, 0.725, cz - 0.042, cx + 0.042, 0.805, cz + 0.042, COL_BRASS_CORNER, "brass_corner"))
        f_top = _apply_material_fracture(g, top, "top", mat_type="wood", target_pts=14, seed=3.1, col_inside=COL_SPLINTER_WOOD, grain_dir=(1, 0, 0), grain_spacing=0.22, cut_spacing=0.38)
        f_frame = _apply_material_fracture(g, _merge_nodes(g, "frm", aprons + legs), "frm", mat_type="concrete", target_pts=18, seed=3.5, col_inside=COL_SPLINTER_WOOD)
        f_cor = _apply_material_fracture(g, _merge_nodes(g, "corm", corners), "cor", mat_type="concrete", target_pts=4, seed=3.8, col_inside=COL_BRASS_CORNER)
        return _merge_nodes(g, "out", [f_top, f_frame, f_cor]), {
            "max_pieces": 36, "target_tris": 3800, "restitution": 0.24, "friction": 0.62,
            "impact_origin": (-0.52, 0.66, -0.18), "strike_dir": (0.86, 0.32, 0.39),
            "v_radial": 1.8, "v_slash": 2.0, "v_up": 1.5, "spin": 8.0, "center_y": 0.45, "seed": 103,
        }

    if prop_id == "wood_bench":
        seat = _mk_box(g, "seat", -0.59, 0.41, -0.21, 0.59, 0.48, 0.21, COL_ELM_BENCH, "seat_plank")
        rails = [
            _mk_box(g, "r1", -0.46, 0.34, -0.16, 0.46, 0.41, -0.12, COL_ELM_BENCH, "rail"),
            _mk_box(g, "r2", -0.46, 0.34, 0.12, 0.46, 0.41, 0.16, COL_ELM_BENCH, "rail"),
            _mk_box(g, "st", -0.44, 0.14, -0.028, 0.44, 0.19, 0.028, COL_ELM_BENCH, "stretcher"),
        ]
        legs = [
            _mk_box(g, f"l_{i}", sx - 0.038, 0.0, sz - 0.038, sx + 0.038, 0.41, sz + 0.038, COL_ELM_BENCH, "leg")
            for i, (sx, sz) in enumerate(((-0.44, -0.14), (-0.44, 0.14), (0.44, -0.14), (0.44, 0.14)))
        ]
        f_seat = _apply_material_fracture(g, seat, "seat", mat_type="wood", target_pts=12, seed=4.1, col_inside=COL_ELM_CORE, grain_dir=(1, 0, 0), grain_spacing=0.16, cut_spacing=0.32)
        f_base = _apply_material_fracture(g, _merge_nodes(g, "bm", rails + legs), "base", mat_type="concrete", target_pts=16, seed=4.6, col_inside=COL_ELM_CORE)
        return _merge_nodes(g, "out", [f_seat, f_base]), {
            "max_pieces": 28, "target_tris": 3400, "restitution": 0.26, "friction": 0.60,
            "impact_origin": (-0.38, 0.36, -0.10), "strike_dir": (0.82, 0.34, 0.46),
            "v_radial": 1.85, "v_slash": 2.05, "v_up": 1.6, "spin": 8.5, "center_y": 0.28, "seed": 104,
        }

    if prop_id == "banquet_table":
        top = _mk_box(g, "top", -1.05, 0.75, -0.475, 1.05, 0.82, 0.475, COL_LACQUER_TOP, "table_top")
        frame = [
            _mk_box(g, "af", -0.94, 0.64, 0.38, 0.94, 0.75, 0.44, COL_ROSEWOOD, "apron"),
            _mk_box(g, "ab", -0.94, 0.64, -0.44, 0.94, 0.75, -0.38, COL_ROSEWOOD, "apron"),
            _mk_box(g, "al", -0.97, 0.64, -0.41, -0.91, 0.75, 0.41, COL_ROSEWOOD, "apron"),
            _mk_box(g, "ar", 0.91, 0.64, -0.41, 0.97, 0.75, 0.41, COL_ROSEWOOD, "apron"),
            _mk_box(g, "sl", -0.97, 0.16, -0.38, -0.91, 0.22, 0.38, COL_ROSEWOOD, "stretcher"),
            _mk_box(g, "sr", 0.91, 0.16, -0.38, 0.97, 0.22, 0.38, COL_ROSEWOOD, "stretcher"),
        ]
        for i, (sx, sz) in enumerate(((-0.95, -0.41), (-0.95, 0.41), (0.95, -0.41), (0.95, 0.41))):
            frame.append(_mk_box(g, f"lg_{i}", sx - 0.048, 0.0, sz - 0.048, sx + 0.048, 0.64, sz + 0.048, COL_ROSEWOOD, "leg"))
            frame.append(_mk_box(g, f"br_{i}", sx - 0.054, 0.72, sz - 0.054, sx + 0.054, 0.83, sz + 0.054, COL_BRASS_CORNER, "brass_corner"))
        f_top = _apply_material_fracture(g, top, "top", mat_type="wood", target_pts=18, seed=5.1, col_inside=COL_SPLINTER_WOOD, grain_dir=(1, 0, 0), grain_spacing=0.22, cut_spacing=0.40)
        f_frm = _apply_material_fracture(g, _merge_nodes(g, "fm", frame), "frm", mat_type="concrete", target_pts=20, seed=5.6, col_inside=COL_SPLINTER_WOOD)
        return _merge_nodes(g, "out", [f_top, f_frm]), {
            "max_pieces": 40, "target_tris": 4200, "restitution": 0.26, "friction": 0.56,
            "impact_origin": (-0.55, 0.68, -0.18), "strike_dir": (0.86, 0.26, 0.44),
            "v_radial": 1.85, "v_slash": 2.05, "v_up": 1.55, "spin": 7.8, "center_y": 0.52, "seed": 105,
        }

    if prop_id == "ink_screen":
        parts = []
        leaves = [(-0.84, -0.28, 0.08), (-0.28, 0.28, 0.00), (0.28, 0.84, 0.08)]
        for li, (x0, x1, zc) in enumerate(leaves):
            parts.append(_mk_box(g, f"ink_{li}", x0 + 0.04, 0.22, zc - 0.018, x1 - 0.04, 0.82, zc + 0.018, COL_SCREEN_INK, "silk_panel"))
            parts.append(_mk_box(g, f"slk_{li}", x0 + 0.04, 0.82, zc - 0.018, x1 - 0.04, 1.62, zc + 0.018, COL_SCREEN_SILK, "silk_panel"))
            parts.append(_mk_box(g, f"tr_{li}", x0, 1.62, zc - 0.032, x1, 1.78, zc + 0.032, COL_ROSEWOOD, "frame"))
            parts.append(_mk_box(g, f"br_{li}", x0, 0.10, zc - 0.032, x1, 0.22, zc + 0.032, COL_ROSEWOOD, "frame"))
        for i, (sx, zc) in enumerate(((-0.82, 0.08), (-0.28, 0.04), (0.28, 0.04), (0.82, 0.08))):
            parts.append(_mk_box(g, f"st_{i}", sx - 0.030, 0.22, zc - 0.030, sx + 0.030, 1.62, zc + 0.030, COL_ROSEWOOD, "stile"))
        for i, (sx, zc) in enumerate(((-0.76, 0.08), (-0.20, 0.00), (0.20, 0.00), (0.76, 0.08))):
            parts.append(_mk_box(g, f"ft_{i}", sx - 0.050, 0.0, zc - 0.12, sx + 0.050, 0.12, zc + 0.12, COL_LACQUER_TOP, "foot"))
        f_sc = _apply_material_fracture(g, _merge_nodes(g, "sm", parts), "scr", mat_type="wood", target_pts=30, seed=6.2, col_inside=COL_SPLINTER_WOOD, grain_dir=(0, 1, 0), grain_spacing=0.15, cut_spacing=0.28)
        return f_sc, {
            "max_pieces": 32, "target_tris": 3800, "restitution": 0.22, "friction": 0.58,
            "impact_origin": (-0.12, 1.02, -0.04), "strike_dir": (0.36, 0.20, 0.91),
            "v_radial": 1.75, "v_slash": 2.15, "v_up": 1.35, "spin": 7.5, "center_y": 0.90, "seed": 106,
        }

    if prop_id == "door_leaf":
        parts = [
            _mk_box(g, "lat", -0.41, 1.14, -0.020, 0.41, 2.02, 0.020, COL_PAPER_LATTICE, "lattice"),
            _mk_box(g, "wst", -0.41, 0.10, -0.030, 0.41, 1.04, 0.030, COL_LACQUER_TOP, "panel"),
            _mk_box(g, "sl", -0.49, 0.0, -0.045, -0.41, 2.12, 0.045, COL_ROSEWOOD, "stile"),
            _mk_box(g, "sr", 0.41, 0.0, -0.045, 0.49, 2.12, 0.045, COL_ROSEWOOD, "stile"),
            _mk_box(g, "rb", -0.41, 0.0, -0.045, 0.41, 0.10, 0.045, COL_ROSEWOOD, "rail"),
            _mk_box(g, "rm", -0.41, 1.04, -0.045, 0.41, 1.14, 0.045, COL_ROSEWOOD, "rail"),
            _mk_box(g, "rt", -0.41, 2.02, -0.045, 0.41, 2.12, 0.045, COL_ROSEWOOD, "rail"),
            _mk_box(g, "kn1", 0.20, 1.02, 0.040, 0.34, 1.16, 0.070, COL_BRASS_CORNER, "brass_corner"),
            _mk_box(g, "kn2", 0.20, 1.02, -0.070, 0.34, 1.16, -0.040, COL_BRASS_CORNER, "brass_corner"),
        ]
        for i, hy in enumerate((0.34, 0.92, 1.48, 1.88)):
            parts.append(_mk_box(g, f"hg_{i}", -0.49, hy - 0.032, -0.052, -0.26, hy + 0.032, 0.052, COL_IRON_STRAP, "strap"))
        f_dr = _apply_material_fracture(g, _merge_nodes(g, "dm", parts), "door", mat_type="wood", target_pts=28, seed=7.2, col_inside=COL_SPLINTER_WOOD, grain_dir=(0, 1, 0), grain_spacing=0.11, cut_spacing=0.25)
        return f_dr, {
            "max_pieces": 30, "target_tris": 3800, "restitution": 0.24, "friction": 0.56,
            "impact_origin": (0.08, 1.08, -0.06), "strike_dir": (0.24, 0.18, 0.95),
            "v_radial": 1.8, "v_slash": 2.35, "v_up": 1.3, "spin": 8.0, "center_y": 1.06, "seed": 107,
        }

    if prop_id == "bamboo_clump":
        culms_spec = [
            (0.00, 0.00, 2.35, 0.044), (0.22, 0.14, 2.12, 0.040), (-0.24, 0.16, 2.04, 0.038),
            (0.18, -0.22, 1.92, 0.038), (-0.20, -0.20, 2.20, 0.040), (0.34, -0.04, 1.74, 0.034), (-0.32, 0.02, 1.80, 0.036),
        ]
        culm_nodes = [
            _mk_tube(g, f"culm_{i}", cx, 0.10, h, cz, rb, rb * 0.65, 10, COL_BAMBOO_OUTER, "bamboo_culm")
            for i, (cx, cz, h, rb) in enumerate(culms_spec)
        ]
        curb = _mk_tube(g, "curb", 0.0, 0.0, 0.16, 0.0, 0.44, 0.42, 6, COL_STONE_DARK, "base_stone")
        f_culm = _apply_material_fracture(g, _merge_nodes(g, "cm", culm_nodes), "culm", mat_type="concrete", target_pts=28, seed=8.1, col_inside=COL_BAMBOO_INNER, edge_detail=False)
        f_curb = _apply_material_fracture(g, curb, "curb", mat_type="concrete", target_pts=6, seed=8.8, col_inside=COL_STONE_BREAK)
        return _merge_nodes(g, "out", [f_culm, f_curb]), {
            "max_pieces": 34, "target_tris": 3800, "restitution": 0.34, "friction": 0.48,
            "impact_origin": (-0.28, 0.92, 0.06), "strike_dir": (0.86, 0.24, 0.45),
            "v_radial": 1.95, "v_slash": 2.15, "v_up": 1.5, "spin": 9.5, "center_y": 1.05, "seed": 108,
        }

    if prop_id == "bronze_brazier":
        legs = []
        for k in range(3):
            ang = k * (math.tau / 3.0) + math.pi / 6.0
            lx, lz = 0.22 * math.cos(ang), 0.22 * math.sin(ang)
            legs.append(_mk_tube(g, f"bleg_{k}", lx, 0.0, 0.46, lz, 0.055, 0.045, 10, COL_BRONZE_PATINA, "bronze_leg"))
        bowl_prof = [(0.16, 0.42), (0.27, 0.56), (0.31, 0.88)]
        bowl = _mk_lathed_vessel(g, "bowl", bowl_prof, 0.034, 20, COL_BRONZE_PATINA, "bronze_bowl")
        handles = [
            _mk_box(g, "hl", -0.32, 0.80, -0.055, -0.24, 0.96, 0.055, COL_BRASS_CORNER, "handle"),
            _mk_box(g, "hr", 0.24, 0.80, -0.055, 0.32, 0.96, 0.055, COL_BRASS_CORNER, "handle"),
        ]
        coal = _mk_tube(g, "coal", 0.0, 0.64, 0.82, 0.0, 0.23, 0.18, 12, COL_CHARCOAL_GLOW, "charcoal")
        f_br = _apply_material_fracture(g, _merge_nodes(g, "brm", legs + [bowl] + handles), "brz", mat_type="concrete", target_pts=21, seed=9.1, col_inside=COL_BRONZE_BELL, edge_detail=False)
        f_cl = _apply_material_fracture(g, coal, "coal", mat_type="concrete", target_pts=7, seed=9.6, col_inside=COL_RED_SEAL)
        return _merge_nodes(g, "out", [f_br, f_cl]), {
            "max_pieces": 28, "target_tris": 3800, "restitution": 0.38, "friction": 0.48,
            "impact_origin": (-0.26, 0.68, 0.04), "strike_dir": (0.84, 0.30, 0.45),
            "v_radial": 1.8, "v_slash": 1.9, "v_up": 1.75, "spin": 8.5, "center_y": 0.56, "seed": 109,
        }

    if prop_id == "stone_guardian_lion":
        parts = [
            # 2-tier carved Song ashlar + lotus pedestal
            _mk_box(g, "ped_lo", -0.37, 0.0, -0.46, 0.37, 0.24, 0.46, COL_STONE_DARK, "base_stone"),
            _mk_box(g, "ped_hi", -0.31, 0.24, -0.39, 0.31, 0.38, 0.39, COL_STONE_OUTER, "plinth_stone"),
            # Seated muscular haunches, chest, forepaws + curled tail
            _mk_box(g, "haunch", -0.24, 0.38, -0.32, 0.24, 0.86, 0.18, COL_STONE_OUTER, "lion_stone"),
            _mk_box(g, "paw_l", -0.24, 0.38, 0.08, -0.05, 0.74, 0.34, COL_STONE_OUTER, "lion_stone"),
            _mk_box(g, "paw_r", 0.05, 0.38, 0.08, 0.24, 0.74, 0.34, COL_STONE_OUTER, "lion_stone"),
            _mk_box(g, "tail", -0.09, 0.40, -0.40, 0.09, 0.76, -0.26, COL_STONE_DARK, "lion_stone"),
            # Roaring sculpted lion head + mane crown + gilded bronze chest bell
            _mk_box(g, "head", -0.21, 0.84, -0.18, 0.21, 1.16, 0.28, COL_STONE_OUTER, "head_stone"),
            _mk_box(g, "ear_l", -0.18, 1.09, -0.06, -0.04, 1.19, 0.10, COL_STONE_DARK, "head_stone"),
            _mk_box(g, "ear_r", 0.04, 1.09, -0.06, 0.18, 1.19, 0.10, COL_STONE_DARK, "head_stone"),
            _mk_tube(g, "bell", 0.0, 0.68, 0.79, 0.25, 0.055, 0.045, 10, COL_BRONZE_BELL, "bronze_bell"),
        ]
        # True Houdini concrete masonry fracture + corner chipping + interior quarry roughness!
        f_lion = _apply_material_fracture(g, _merge_nodes(g, "lm", parts), "lion", mat_type="concrete", target_pts=34, seed=10.3, col_inside=COL_STONE_BREAK, edge_detail=True, chipping=True)
        return f_lion, {
            # Solid stone settles under its own weight. Heavy damping left
            # a piece falling when the clip ended.
            "settling_drag": (0.5, 0.5),
            "max_pieces": 44, "target_tris": 4600, "restitution": 0.16, "friction": 0.74,
            "impact_origin": (-0.30, 0.72, 0.08), "strike_dir": (0.84, 0.24, 0.48),
            "v_radial": 1.35, "v_slash": 1.55, "v_up": 1.15, "spin": 5.8, "center_y": 0.56, "seed": 110,
        }

    if prop_id == "bronze_bell_stand":
        stone_feet = [
            _mk_box(g, f"sf_{i}", sx - 0.085, 0.0, sz - 0.11, sx + 0.085, 0.18, sz + 0.11, COL_STONE_DARK, "base_stone")
            for i, (sx, sz) in enumerate(((-0.44, -0.18), (-0.44, 0.18), (0.44, -0.18), (0.44, 0.18)))
        ]
        timber = [
            _mk_box(g, "xbar", -0.42, 0.14, -0.045, 0.42, 0.24, 0.045, COL_ROSEWOOD, "stretcher"),
            _mk_box(g, "pil_l", -0.495, 0.18, -0.055, -0.385, 1.50, 0.055, COL_LACQUER_TOP, "pillar"),
            _mk_box(g, "pil_r", 0.385, 0.18, -0.055, 0.495, 1.50, 0.055, COL_LACQUER_TOP, "pillar"),
            _mk_box(g, "ridge", -0.56, 1.48, -0.075, 0.56, 1.68, 0.075, COL_LACQUER_TOP, "ridge"),
        ]
        bell_prof = [(0.24, 0.58), (0.21, 0.96), (0.16, 1.34), (0.09, 1.42)]
        bell = _mk_lathed_vessel(g, "bell", bell_prof, 0.028, 20, COL_BRONZE_BELL, "bronze_bell")
        f_st = _apply_material_fracture(g, _merge_nodes(g, "stf", stone_feet), "st", mat_type="concrete", target_pts=4, seed=11.1, col_inside=COL_STONE_BREAK)
        f_wd = _apply_material_fracture(g, _merge_nodes(g, "wdf", timber), "wd", mat_type="wood", target_pts=16, seed=11.5, col_inside=COL_SPLINTER_WOOD, grain_dir=(0, 1, 0), grain_spacing=0.10, cut_spacing=0.28)
        f_bl = _apply_material_fracture(g, bell, "bl", mat_type="concrete", target_pts=14, seed=11.9, col_inside=COL_BRASS_CORNER, edge_detail=False)
        return _merge_nodes(g, "out", [f_st, f_wd, f_bl]), {
            "max_pieces": 32, "target_tris": 4200, "restitution": 0.34, "friction": 0.54,
            "impact_origin": (-0.24, 0.92, 0.06), "strike_dir": (0.82, 0.22, 0.52),
            "v_radial": 1.65, "v_slash": 1.85, "v_up": 1.35, "spin": 7.0, "center_y": 0.88, "seed": 111,
        }

    raise ValueError(f"Unknown prop_id: {prop_id}")


# ---------------------------------------------------------------------------
# Piece-Count Capping, Bullet 60fps Sim & Verified VAT 3.0 Extraction
# ---------------------------------------------------------------------------

def _cap_pieces_and_clean_geo(g: Any, frac_node: Any, max_pieces: int, target_tris: int) -> tuple[Any, list[str]]:
    """Ensure every fractured prop has unique piece `name`s, strictly `<= max_pieces`, and crisp game-ready tri budget."""
    # First triangulate + compute clean vertex normals + ensure unique `name` per connected/named piece
    div = g.createNode("divide", "triangulate")
    div.setInput(0, frac_node)

    # Guarantee every prim has a non-empty `name`
    fixn = g.createNode("attribwrangle", "fix_names")
    fixn.setInput(0, div)
    fixn.parm("class").set("primitive")
    fixn.parm("snippet").set("if (s@name == '') s@name = 'piece_0';")

    geo0 = fixn.geometry()
    names_raw = list(geo0.primStringAttribValues("name"))
    unique_names = sorted(set(names_raw))

    # If rbdmaterialfracture generated > max_pieces (e.g., chipping slivers), greedily merge smallest slivers into nearest centroid!
    if len(unique_names) > max_pieces:
        # Compute centroid & prim count per piece
        pts_pos = np.array(geo0.pointFloatAttribValues("P"), dtype=np.float64).reshape((-1, 3))
        piece_prims: dict[str, list[int]] = {nm: [] for nm in unique_names}
        for pi, nm in enumerate(names_raw):
            piece_prims[nm].append(pi)
        piece_cent: dict[str, np.ndarray] = {}
        piece_size: dict[str, float] = {}
        for nm, plist in piece_prims.items():
            # Sample first vertex of each prim for fast centroid
            v_idx = [geo0.prim(pi).vertex(0).point().number() for pi in plist]
            arr = pts_pos[v_idx]
            piece_cent[nm] = arr.mean(axis=0)
            piece_size[nm] = float(np.linalg.norm(arr.max(axis=0) - arr.min(axis=0))) * math.sqrt(len(plist))

        # Keep largest `max_pieces` pieces; map each excess sliver to its nearest kept piece!
        ordered = sorted(unique_names, key=lambda nm: piece_size[nm], reverse=True)
        kept = ordered[:max_pieces]
        kept_cents = np.array([piece_cent[nm] for nm in kept], dtype=np.float64)
        remap: dict[str, str] = {}
        for nm in ordered[max_pieces:]:
            dists = np.linalg.norm(kept_cents - piece_cent[nm][None, :], axis=1)
            remap[nm] = kept[int(np.argmin(dists))]

        # Apply deterministic remap inside a Python SOP (or fast wrangle lookup)
        py_remap = g.createNode("python", "cap_pieces_py")
        py_remap.setInput(0, fixn)
        py_remap.parm("python").set(
            f"""
node = hou.pwd()
geo = node.geometry()
remap = {remap!r}
vals = [remap.get(v, v) for v in geo.primStringAttribValues("name")]
geo.setPrimStringAttribValues("name", vals)
"""
        )
        cur = py_remap
        final_names = sorted(kept)
    else:
        cur = fixn
        final_names = unique_names

    # Optional gentle polyreduce only if mesh exceeds target_tris * 1.4 (preserves piece seams!)
    geo_c = cur.geometry()
    if len(geo_c.prims()) > int(target_tris * 1.4):
        pr = g.createNode("polyreduce::2.0", "decimate")
        pr.setInput(0, cur)
        pct = max(18.0, min(95.0, (float(target_tris) / float(len(geo_c.prims()))) * 100.0))
        pr.parm("percentage").set(pct)
        if pr.parm("preservegroups") is not None:
            pr.parm("preservegroups").set(1)
        cur = pr

    # Compute crisp faceted-preserving normals (`cuspangle = 42 deg`) so broken edges look razor sharp!
    nrm = g.createNode("normal", "calc_nrm")
    nrm.setInput(0, cur)
    nrm.parm("type").set("typevertex")
    nrm.parm("cuspangle").set(42.0)

    # Re-read exact final piece names after optional decimation
    final_geo = nrm.geometry()
    final_names = sorted(set(final_geo.primStringAttribValues("name")))
    assert 1 <= len(final_names) <= TEX_WIDTH, f"piece count {len(final_names)} out of [1..{TEX_WIDTH}]"
    return nrm, final_names


def _split_faces(
    corners: np.ndarray, normals: np.ndarray | None, faces: np.ndarray,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Expand (primitive, a, b, c) fans in source order, with glTF winding."""
    positions = corners[faces[:, 1:]]
    edges = positions[:, 1:] - positions[:, :1]
    cross = np.cross(edges[:, 0], edges[:, 1])
    lengths = np.linalg.norm(cross, axis=1)
    keep = lengths >= 1e-10
    if not np.any(keep):
        raise ValueError("Fracture has no non-degenerate faces")
    faces = faces[keep]
    positions = positions[keep]
    unit = cross[keep] / lengths[keep, None]
    if normals is None:
        # Houdini winds polygons clockwise.
        vectors = np.repeat(-unit[:, None], 3, axis=1)
        flip = np.ones(len(faces), dtype=bool)
    else:
        vectors = normals[faces[:, 1:]]
        average = vectors.sum(axis=1)
        flip = (unit * average).sum(axis=1) < 0
        cancel = np.linalg.norm(average, axis=1) < 1e-6
        vectors[cancel] = unit[cancel, None]
    for data in (positions, vectors):
        data[flip, 1:] = data[flip, 2:0:-1]
    vectors = vectors.reshape(-1, 3)
    magnitude = np.linalg.norm(vectors, axis=1)
    good = magnitude > 1e-8
    vectors[good] /= magnitude[good, None]
    vectors[~good] = (0., 1., 0.)
    return positions.reshape(-1, 3), vectors, np.repeat(faces[:, 0], 3)


def _extract_rest_mesh(rest_node: Any, piece_names: list[str]) -> dict[str, np.ndarray]:
    """Keep the authored corner splits and the game's piece and UV addressing."""
    geo = rest_node.geometry()
    normal = geo.findVertexAttrib("N")
    corners = []
    vectors = []
    faces = []
    # A detail's linear vertex numbers need not follow polygon order. Pair
    # each normal with its position here, before triangulation or filtering.
    for i, prim in enumerate(geo.prims()):
        start = len(corners)
        for vertex in prim.vertices():
            corners.append(vertex.point().number())
            if normal is not None:
                vectors.append(vertex.attribValue(normal))
        faces.extend((i, start, k, k + 1) for k in range(start + 1, len(corners) - 1))

    p = np.asarray(geo.pointFloatAttribValues("P"), dtype=np.float64).reshape(-1, 3)
    pos, nrm, owner = _split_faces(
        p[np.asarray(corners, dtype=np.intp)],
        np.asarray(vectors, dtype=np.float64) if normal is not None else None,
        np.asarray(faces, dtype=np.intp).reshape(-1, 4),
    )

    bbox = geo.boundingBox()
    low = np.array(bbox.minvec(), dtype=np.float64)
    span = np.maximum(np.array(bbox.sizevec(), dtype=np.float64), 1e-4)
    uv0_arr = ((pos[:, :2] - low[:2]) / span[:2]).astype(np.float32)
    lookup = {name: i for i, name in enumerate(piece_names)}
    ids = np.array([lookup[name] for name in geo.primStringAttribValues("name")])
    uv1_arr = np.empty((len(pos), 2), dtype=np.float32)
    uv1_arr[:, 0] = (ids[owner] + 0.5) / TEX_WIDTH
    uv1_arr[:, 1] = (PIVOT_ROW + 0.5) / TEX_WIDTH

    palette = np.full((len(ids), 4), 0.5, dtype=np.float32)
    if geo.findPrimAttrib("Cd") is not None:
        colors = np.asarray(geo.primFloatAttribValues("Cd")).reshape(len(ids), -1)
        palette[:, :3] = colors[:, :3].clip(0.02, 1.)
    palette[:, 3] = 0.60
    if geo.findPrimAttrib("rough_hint") is not None:
        palette[:, 3] = np.asarray(geo.primFloatAttribValues("rough_hint")).clip(0.08, 0.98)

    pos_arr = pos.astype(np.float32)
    nrm_arr = nrm.astype(np.float32)
    col_arr = palette[owner]
    idx_arr = np.arange(len(pos), dtype=np.uint32)

    ao, ao_stats = compute_dihedral_curvature_ao(pos_arr, nrm_arr, idx_arr, quant_mm=0.1, ao_min=0.60, ao_max=1.00)
    col_arr[:, 0:3] = np.clip(col_arr[:, 0:3] * ao[:, None], 0.0, 1.0)
    return {
        "positions": pos_arr,
        "normals": nrm_arr,
        "uv0": uv0_arr,
        "uv1": uv1_arr,
        "colors": col_arr,
        "indices": idx_arr,
        "dihedral_ao_stats": ao_stats,
    }


@dataclass(frozen=True)
class VerifiedMotion:
    payload: bytes
    unpack_points: int
    max_error_m: float


def _verify_motion(
    pivots: np.ndarray,
    deltas: np.ndarray,
    quats: np.ndarray,
    point_pieces: np.ndarray,
    unpacked: list[np.ndarray],
) -> VerifiedMotion:
    """Check the final GPU inputs in local metres, including float32 rounding and the rest frame."""
    n = len(pivots)
    if not 0 < n <= TEX_WIDTH or len(unpacked) != FRAME_COUNT or set(point_pieces) != set(range(n)):
        raise ValueError("incomplete RBD frame or piece coverage")
    rows = np.ones((1 + 2 * FRAME_COUNT, n, 4), dtype="<f4")
    rows[0, :, :3] = pivots
    rows[1 : FRAME_COUNT + 1, :, :3] = deltas
    rows[FRAME_COUNT + 1 :] = quats
    if not np.isfinite(rows).all() or np.any(rows[1, :, :3]) or np.any(rows[FRAME_COUNT + 1] != [0, 0, 0, 1]):
        raise ValueError("invalid RBD rest pose or non-finite motion")
    payload = rows.tobytes()
    gpu = np.frombuffer(payload, dtype="<f4").reshape(rows.shape)
    pivot = gpu[0, point_pieces, :3]
    rel = unpacked[0] - pivot
    worst = 0.0
    for f, points in enumerate(unpacked):
        delta = gpu[f + 1, point_pieces, :3]
        q = gpu[f + 1 + FRAME_COUNT]
        norm = np.linalg.norm(q, axis=1, keepdims=True)
        if not np.allclose(norm, 1.0, rtol=0, atol=1e-5):
            raise ValueError(f"non-unit RBD rotation at frame {f}")
        position = quat_rotate_vec((q / norm)[point_pieces], rel) + pivot + delta
        error = float(np.linalg.norm(position - points, axis=1).max())
        if not np.isfinite(error) or error >= 1e-3:
            raise ValueError(f"RBD frame {f} differs from unpacked Bullet by {1000 * error:.5f} mm")
        # A correct rigid transform can still faithfully reproduce a bad ground contact.
        low = min(float(points[:, 1].min()), float(position[:, 1].min()))
        if low < -FLOOR_TOLERANCE_M:
            raise ValueError(f"RBD frame {f} penetrates the floor by {-1000 * low:.5f} mm")
        worst = max(worst, error)
    return VerifiedMotion(payload, len(point_pieces), worst)


def _simulate_bullet(
    g: Any,
    rest_node: Any,
    piece_names: list[str],
    cfg: dict[str, Any],
) -> tuple[np.ndarray, np.ndarray, np.ndarray, VerifiedMotion]:
    """Run genuine 60 fps 6-DoF Houdini `rbdbulletsolver` and verify quaternion decode < 1 mm vs Houdini `unpack`!"""
    hou = houdini_batch_session()

    hou.setFps(SIM_FPS)

    # Pack each named piece around its exact geometric centroid (`pivot = 1`)
    asm = g.createNode("assemble", "pack_rbd")
    asm.setInput(0, rest_node)
    asm.parm("newname").set(0)
    asm.parm("pack_geo").set(1)
    asm.parm("pivot").set(1)

    # Stamp directional martial-arts sword/palm impact velocity & angular velocity on packed prims!
    ix, iy, iz = cfg["impact_origin"]
    sd = np.array(cfg["strike_dir"], dtype=np.float64)
    sd /= np.linalg.norm(sd)
    aw_v = g.createNode("attribwrangle", "impact_impulse")
    aw_v.setInput(0, asm)
    aw_v.parm("snippet").set(
        f"""
vector hit = set({ix:.4f}, {iy:.4f}, {iz:.4f});
vector sdir = set({sd[0]:.4f}, {sd[1]:.4f}, {sd[2]:.4f});
vector rel = @P - set(0.0, {float(cfg['center_y']):.4f}, 0.0);
vector rad = normalize(set(rel.x, 0.0, rel.z) + set(0.001, 0.0, 0.001));
float dist = length(@P - hit);
float prox = exp(-dist * 1.45);
float r1 = random(@ptnum * 13 + {int(cfg['seed'])});
float r2 = random(@ptnum * 29 + {int(cfg['seed'])});
float r3 = random(@ptnum * 47 + {int(cfg['seed'])});
float base_damp = (@P.y < 0.14) ? 0.42 : 1.0;
v@v = base_damp * (
    rad * ({float(cfg['v_radial']):.3f} * (0.55 + 0.85 * r1))
    + sdir * ({float(cfg['v_slash']):.3f} * (0.45 + 0.95 * prox))
    + set(0.0, {float(cfg['v_up']):.3f} * (0.40 + 0.85 * r2), 0.0)
);
v@w = base_damp * (set(r1 - 0.5, r2 - 0.5, r3 - 0.5) * {float(cfg['spin']) * 2.0:.3f});
f@bounce = {float(cfg['restitution']):.3f};
f@friction = {float(cfg['friction']):.3f};
"""
    )

    # Default convex shrinking can erase the ends of thin splinters.
    # Keep the fracture geometry and give each packed body an outer skin.
    skin = 0.002
    contact = g.createNode("attribwrangle", "contact_skin")
    contact.setInput(0, aw_v)
    contact.parm("snippet").set(f"i@bullet_adjust_geometry=0; f@bullet_collision_margin={skin:.6f};")
    bs = g.createNode("rbdbulletsolver", "bullet")
    bs.setInput(0, contact)
    bs.parm("margin").set(skin)
    bs.parm("ground_margin").set(skin)
    bs.parm("substeps").set(24)
    bs.parm("numiteration").set(40)
    # Keep the initial burst through frame 24. Both editable scenes
    # and exports solve the rest in Bullet, with no retiming or snapping.
    bs.parm("adddrag").set(1)
    bs.parm("drag_ignoremass").set(1)
    bs.parm("adddragspin").set(1)
    air, spin = cfg.get("settling_drag", (1.35, 2.2))
    for key, final in (("drag_airresist", air), ("dragspin_spinresist", spin)):
        parm = bs.parm(key)
        parm.setExpression(f"0.5 + {final - 0.5:g} * smooth($FF, 24, 67)", hou.exprLanguage.Hscript)
        if abs(parm.evalAtFrame(24) - 0.5) > 1e-5 or abs(parm.evalAtFrame(67) - final) > 1e-5:
            raise ValueError(f"Unusable settling curve for {key}")
    # Sleep after sustained low motion. The two-second solver default
    # would keep every contact active longer than the whole clip.
    bs.parm("sleepingtime").set(0.22)
    bs.parm("bullet_linear_sleep_threshold").set(0.18)
    bs.parm("bullet_angular_sleep_threshold").set(0.45)
    bs.parm("useground").set(1)
    bs.parm("ground_posy").set(0.0)
    bs.parm("ground_bounce").set(float(cfg["restitution"]))
    bs.parm("ground_friction").set(float(cfg["friction"]))
    bs.parm("ground_dynamicfriction").set(float(cfg["friction"]) * 0.85)
    bs.parm("addgravity").set(1)
    bs.parm("gravityy").set(-9.81)

    # Independently unpack the solver geometry for every frame.
    unp = g.createNode("unpack", "verify_unpack")
    unp.setInput(0, bs)
    if unp.parm("transfer_attributes") is not None:
        unp.parm("transfer_attributes").set("name")

    n = len(piece_names)
    name_to_idx = {nm: i for i, nm in enumerate(piece_names)}

    pivots = np.zeros((n, 3), dtype=np.float64)
    deltas = np.zeros((FRAME_COUNT, n, 3), dtype=np.float64)
    quats = np.zeros((FRAME_COUNT, n, 4), dtype=np.float64)
    quats[:, :, 3] = 1.0

    def _packed_name(prim: Any, has_prim_name: bool) -> str:
        return prim.attribValue("name") if has_prim_name else prim.points()[0].attribValue("name")

    # Frame 1 = rest frame (`f = 0` in VAT texture!)
    hou.setFrame(1)
    bg1 = bs.geometry()
    has_pn1 = bg1.findPrimAttrib("name") is not None
    for prim in bg1.prims():
        nm = _packed_name(prim, has_pn1)
        if nm not in name_to_idx:
            continue
        idx = name_to_idx[nm]
        p = prim.points()[0].position()
        pivots[idx] = [float(p[0]), float(p[1]), float(p[2])]

    point_names = unp.geometry().pointStringAttribValues("name")
    point_pieces = np.asarray([name_to_idx[name] for name in point_names])
    unpacked = []

    for f in range(FRAME_COUNT):
        hou.setFrame(1 + f)
        bg = bs.geometry()
        has_pn = bg.findPrimAttrib("name") is not None
        seen = set()
        for prim in bg.prims():
            nm = _packed_name(prim, has_pn)
            if nm not in name_to_idx or nm in seen:
                raise ValueError(f"unknown or duplicate packed piece {nm} at frame {f}")
            seen.add(nm)
            idx = name_to_idx[nm]
            pos = prim.points()[0].position()
            cur_p = np.array([float(pos[0]), float(pos[1]), float(pos[2])], dtype=np.float64)
            deltas[f, idx] = cur_p - pivots[idx]

            # Houdini packed prim `transform` intrinsic is a 3x3 ROW-vector rotation matrix (`v' = v @ M_row`)!
            # Column-vector rotation matrix for `rbd_vat.wesl` `quat_rotate(q, v)` is therefore `R_col = M_row.T`!
            m_row = np.array(prim.intrinsicValue("transform"), dtype=np.float64).reshape((3, 3))
            q = rot_mat3_to_quat_col(m_row.T)
            if f > 0 and float(np.dot(q, quats[f - 1, idx])) < 0.0:
                q = -q
            quats[f, idx] = q

        geo = unp.geometry()
        if len(seen) != n or geo.pointStringAttribValues("name") != point_names:
            raise ValueError(f"missing pieces or unstable unpacked point ordering at frame {f}")
        positions = np.frombuffer(geo.pointFloatAttribValuesAsString("P"), dtype=np.float32)
        unpacked.append(positions.reshape(len(point_names), 3))

    motion = _verify_motion(pivots, deltas, quats, point_pieces, unpacked)
    return pivots, deltas, quats, motion


# ---------------------------------------------------------------------------
# Encode VAT Textures, Manifests, 6 Sculpted Shards & 11-Prop Preview Sheet
# ---------------------------------------------------------------------------

def _vertical_numerator(q: np.ndarray) -> np.ndarray:
    """Row Y of a quaternion rotation before division by dot(q, q)."""
    x, y, z, w = q.T
    return np.column_stack((2 * (x * y + z * w), w * w + y * y - x * x - z * z, 2 * (y * z - x * w)))


def _check_render_floor(positions: np.ndarray, ids: np.ndarray, rows: np.ndarray) -> None:
    """Bound every rendered triangle between samples, including the shortest-arc nlerp."""
    # Translation is linear. Multiply height above the limit by the positive
    # squared length of the interpolated quaternion to obtain a cubic. Its
    # four Bernstein controls bound the entire interval. Only ambiguous
    # intervals need subdivision. The minimum over a triangle is at a vertex.
    if not np.isfinite(positions).all() or not np.isfinite(rows).all():
        raise ValueError("Non-finite RBD input")
    frames = (len(rows) - 1) // 2
    for piece in range(rows.shape[1]):
        motion = rows[:, piece].astype(float)
        q = motion[1 + frames:]
        norm = (q * q).sum(axis=1)
        if not np.allclose(norm, 1, rtol=0, atol=3e-5):
            raise ValueError(f"Invalid rotation for RBD piece {piece}")
        local = positions[ids == piece].astype(float) - motion[0, :3]
        center = motion[0, 1] + motion[1:1 + frames, 1] + FLOOR_TOLERANCE_M
        dot = (q[:-1] * q[1:]).sum(axis=1)
        aligned = np.where((dot < 0)[:, None], -q[1:], q[1:])
        # Polarization gives the mixed quadratic term, including its factor of two.
        up = _vertical_numerator(q)
        mixed = _vertical_numerator(q[:-1] + aligned) - up[:-1] - up[1:]
        endpoint = up @ local.T + (norm * center)[:, None]
        if endpoint.min() < 0:
            raise ValueError(f"RBD piece {piece} penetrates the floor at a render sample")
        u, v = center[:-1], center[1:]
        cross = 2 * np.abs(dot)
        b = ((up[:-1] + mixed) @ local.T + (norm[:-1] * v + cross * u)[:, None]) / 3
        c = ((up[1:] + mixed) @ local.T + (norm[1:] * u + cross * v)[:, None]) / 3
        mask = (b < 0) | (c < 0)
        if not mask.any():
            continue
        a, b, c, d = endpoint[:-1][mask], b[mask], c[mask], endpoint[1:][mask]
        for _ in range(20):
            # Split at one half with de Casteljau's algorithm.
            ab, bc, cd = (a + b) / 2, (b + c) / 2, (c + d) / 2
            left, right = (ab + bc) / 2, (bc + cd) / 2
            mid = (left + right) / 2
            if mid.min() < 0:
                raise ValueError(f"RBD piece {piece} penetrates the floor between render samples")
            lmask, rmask = (ab < 0) | (left < 0), (right < 0) | (cd < 0)
            if not lmask.any() and not rmask.any():
                break
            a, b, c, d = (
                np.concatenate((x[lmask], y[rmask]))
                for x, y in ((a, mid), (ab, right), (left, cd), (mid, d))
            )
        else:
            raise ValueError(f"Unresolved RBD floor clearance on piece {piece}")


def encode_prop_vat(
    out_dir: Path,
    prop_id: str,
    mesh_data: dict[str, np.ndarray],
    pivots: np.ndarray,
    deltas: np.ndarray,
    quats: np.ndarray,
    baker_mode: str,
    motion: VerifiedMotion,
) -> dict[str, Any]:
    out_dir.mkdir(parents=True, exist_ok=True)
    n = len(pivots)
    assert n <= TEX_WIDTH

    pivot_min = pivots.min(axis=0) - 0.005
    pivot_max = pivots.max(axis=0) + 0.005
    pivot_span = np.maximum(pivot_max - pivot_min, 1e-4)

    # Align pos_min/pos_max so delta=(0,0,0) maps to an exact 8-bit integer texel!
    raw_min = deltas.min(axis=(0, 1)) - 0.012
    raw_max = deltas.max(axis=(0, 1)) + 0.012
    pos_min = np.minimum(raw_min, -0.02)
    pos_max = np.maximum(raw_max, 0.02)
    for ax in range(3):
        span = pos_max[ax] - pos_min[ax]
        zero_q = max(1, min(254, int(round((-pos_min[ax] / span) * 255.0))))
        step = max(-pos_min[ax] / float(zero_q), pos_max[ax] / float(255 - zero_q))
        pos_min[ax] = -step * float(zero_q)
        pos_max[ax] = step * float(255 - zero_q)
    pos_span = np.maximum(pos_max - pos_min, 1e-4)

    pos_img = np.zeros((TEX_HEIGHT, TEX_WIDTH, 4), dtype=np.uint8)
    rot_img = np.zeros((TEX_HEIGHT, TEX_WIDTH, 4), dtype=np.uint8)
    rot_img[:, :, 0:3] = 128
    rot_img[:, :, 3] = 255

    piv_norm = np.clip((pivots - pivot_min) / pivot_span, 0.0, 1.0)
    pos_img[PIVOT_ROW, :n, :3] = np.clip(np.rint(piv_norm * 255.0), 0, 255).astype(np.uint8)
    pos_img[PIVOT_ROW, :n, 3] = 255

    for f in range(FRAME_COUNT):
        row = FRAME_ROW_START + f
        d_norm = np.clip((deltas[f] - pos_min) / pos_span, 0.0, 1.0)
        pos_img[row, :n, :3] = np.clip(np.rint(d_norm * 255.0), 0, 255).astype(np.uint8)
        pos_img[row, :n, 3] = 255
        q_norm = np.clip(quats[f] * 0.5 + 0.5, 0.0, 1.0)
        rot_img[row, :n, :] = np.clip(np.rint(q_norm * 255.0), 0, 255).astype(np.uint8)

    glb_name = f"{prop_id}_rbd_base.glb"
    pos_name = f"{prop_id}_rbd_pos.png"
    rot_name = f"{prop_id}_rbd_rot.png"
    man_name = f"{prop_id}_rbd_manifest.json"

    glb_path = out_dir / glb_name
    pos_path = out_dir / pos_name
    rot_path = out_dir / rot_name
    manifest_path = out_dir / man_name
    motion_path = out_dir / f"{prop_id}_rbd_motion.vat"

    rgba32f_vram_bytes = n * (FRAME_COUNT + 1) * 16 + n * FRAME_COUNT * 16
    if len(motion.payload) != rgba32f_vram_bytes:
        raise ValueError(f"{prop_id} has a mismatched motion payload")
    piece_ids = np.floor(mesh_data["uv1"][:, 0] * TEX_WIDTH).astype(np.int32)
    if set(piece_ids) != set(range(n)):
        raise ValueError(f"{prop_id} rigid-piece indices do not match Bullet")
    rows = np.frombuffer(motion.payload, dtype="<f4").reshape(1 + 2 * FRAME_COUNT, n, 4)
    _check_render_floor(mesh_data["positions"].astype("<f4", copy=False), piece_ids, rows)

    write_static_rbd_glb(glb_path, mesh_data, mesh_name=f"{prop_id}_rbd_mesh", mat_name=f"{prop_id}_rbd_mat")
    Image.fromarray(pos_img, mode="RGBA").save(pos_path, format="PNG")
    Image.fromarray(rot_img, mode="RGBA").save(rot_path, format="PNG")

    rest_min = mesh_data["positions"].min(axis=0).tolist()
    rest_max = mesh_data["positions"].max(axis=0).tolist()
    sim_min = (pivots[None, :, :] + deltas).min(axis=(0, 1)).tolist()
    sim_max = (pivots[None, :, :] + deltas).max(axis=(0, 1)).tolist()

    rgba8_vram_bytes = TEX_WIDTH * TEX_HEIGHT * 4 * 2
    # A sphere about each moving pivot also bounds rotations between samples.
    radii = np.zeros(n)
    np.maximum.at(radii, piece_ids, np.linalg.norm(mesh_data["positions"] - pivots[piece_ids], axis=1))
    motion_path.write_bytes(motion.payload)

    manifest = {
        "schema_version": 1,
        "asset_id": f"{prop_id}_rbd",
        "prop_id": prop_id,
        "baker_mode": baker_mode,
        "bullet_unpack_verify_err_mm": round(motion.max_error_m * 1000.0, 6),
        "bullet_unpack_point_samples": motion.unpack_points * FRAME_COUNT,
        "motion": {
            "format": "JH_RBD_RGBA32F_LE_V1",
            "rel_path": f"models/rbd_vat/{motion_path.name}",
            "crc32": zlib.crc32(motion.payload),
            "glb_crc32": zlib.crc32(glb_path.read_bytes()),
            "piece_radii_m": [math.ceil(float(r) * 1e5) / 1e5 for r in radii],
        },
        "glb_rel_path": f"models/rbd_vat/{glb_name}",
        "pos_tex_rel_path": f"models/rbd_vat/{pos_name}",
        "rot_tex_rel_path": f"models/rbd_vat/{rot_name}",
        "texture_format": "RGBA8_PNG_LINEAR",
        "is_srgb": False,
        "sampler_filter": "nearest_for_textureLoad",
        "piece_count": n,
        "tex_width": TEX_WIDTH,
        "tex_height": TEX_HEIGHT,
        "pivot_row": PIVOT_ROW,
        "frame_row_start": FRAME_ROW_START,
        "frame_count": FRAME_COUNT,
        "fps": SIM_FPS,
        "duration_sec": round((FRAME_COUNT - 1) / float(SIM_FPS), 4),
        "pivot_min": [round(float(x), 6) for x in pivot_min],
        "pivot_max": [round(float(x), 6) for x in pivot_max],
        "pos_min": [round(float(x), 6) for x in pos_min],
        "pos_max": [round(float(x), 6) for x in pos_max],
        "bounds_rest_min": [round(float(x), 5) for x in rest_min],
        "bounds_rest_max": [round(float(x), 5) for x in rest_max],
        "bounds_sim_min": [round(float(x), 5) for x in sim_min],
        "bounds_sim_max": [round(float(x), 5) for x in sim_max],
        "vertex_count": int(mesh_data["positions"].shape[0]),
        "triangle_count": int(mesh_data["indices"].shape[0] // 3),
        "vram_rgba8_bytes": rgba8_vram_bytes,
        "vram_rgba32f_bytes": rgba32f_vram_bytes,
        "uv_channel": "TEXCOORD_1",
        "uv_layout": {
            "u": "(piece_idx + 0.5) / 64.0  -> piece_idx = i32(floor(uv_b.x * 64.0))",
            "v": "0.5 / 64.0  (mesh tag only, sample motion by integer row)",
        },
        "color_attribute": {
            "attribute": "COLOR_0",
            "rgb": "linear PBR albedo (exterior vs Houdini inside fracture group + 0.1 mm dihedral AO)",
            "a": "surface perceptual roughness hint",
        },
        "decode_formula": {
            "piece_idx": f"clamp(i32(floor(vertex.uv_b.x * f32(tex_width))), 0, {n - 1})",
            "pivot": "mix(pivot_min, pivot_max, textureLoad(pos_tex, vec2<i32>(piece_idx, 0), 0).rgb)",
            "frame_pair": (
                f"f = clamp(sim_t * {SIM_FPS}.0, 0.0, {FRAME_COUNT - 1}.0); "
                f"f0 = i32(floor(f)); f1 = min(f0 + 1, {FRAME_COUNT - 1}); t = fract(f)"
            ),
            "delta_pos": "mix(mix(pos_min, pos_max, p0.rgb), mix(pos_min, pos_max, p1.rgb), t) where pK = textureLoad(pos_tex, vec2<i32>(piece_idx, 1 + fK), 0)",
            "quat_nlerp": "q0 = normalize(r0 * 2.0 - 1.0); q1 = normalize(r1 * 2.0 - 1.0); q = normalize(mix(q0, select(q1, -q1, dot(q0, q1) < 0.0), t))",
            "world_local_pos": "quat_rotate(q, vertex.position - pivot) + pivot + delta_pos",
            "world_local_normal": "quat_rotate(q, vertex.normal)",
        },
        "dihedral_curvature_ao": {"quant_mm": 0.1, "range": [0.60, 1.0], **mesh_data["dihedral_ao_stats"]},
        "piece_pivots_xyz": [[round(float(c), 5) for c in piv] for piv in pivots],
        "files_bytes": {
            "glb": glb_path.stat().st_size,
            "pos_png": pos_path.stat().st_size,
            "rot_png": rot_path.stat().st_size,
            "motion": motion_path.stat().st_size,
        },
        "sha256": {
            "glb": hashlib.sha256(glb_path.read_bytes()).hexdigest(),
            "pos_png": hashlib.sha256(pos_path.read_bytes()).hexdigest(),
            "rot_png": hashlib.sha256(rot_path.read_bytes()).hexdigest(),
            "motion": hashlib.sha256(motion.payload).hexdigest(),
        },
    }
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    return manifest


def bake_6_houdini_debris_shards(out_dir: Path) -> dict[str, Any]:
    """Bake 6 crisp Houdini `rbdmaterialfracture::4.0` hero debris shard archetypes -> `debris_shards.{json,glb}`."""
    hou = houdini_batch_session()

    specs = [
        ("ceramic", "concrete", (0.20, 0.022, 0.18), COL_CLAY_GLAZE, COL_FRACTURE_CLAY, 0.36, 0.00, 11),
        ("lacquer_plank", "wood", (0.34, 0.024, 0.08), COL_LACQUER_TOP, COL_SPLINTER_WOOD, 0.44, 0.00, 12),
        ("wood_dowel", "wood", (0.075, 0.24, 0.075), COL_ELM_BENCH, COL_ELM_CORE, 0.62, 0.00, 13),
        ("limestone", "concrete", (0.18, 0.16, 0.17), COL_STONE_OUTER, COL_STONE_BREAK, 0.82, 0.00, 14),
        ("bronze", "concrete", (0.18, 0.016, 0.16), COL_BRASS_CORNER, COL_BRONZE_BELL, 0.30, 0.82, 15),
        ("bamboo", "wood", (0.28, 0.016, 0.065), COL_BAMBOO_OUTER, COL_BAMBOO_INNER, 0.52, 0.00, 16),
    ]

    shard_entries: list[dict[str, Any]] = []
    bin_chunks: list[bytes] = []
    buffer_views: list[dict[str, Any]] = []
    accessors: list[dict[str, Any]] = []
    gltf_meshes: list[dict[str, Any]] = []
    gltf_nodes: list[dict[str, Any]] = []
    offset = 0

    def _add_acc(arr: np.ndarray, comp_type: int, acc_type: str, target: int, with_bounds: bool = False) -> int:
        nonlocal offset
        raw = _pad4(arr.tobytes())
        bv_idx = len(buffer_views)
        buffer_views.append({"buffer": 0, "byteOffset": offset, "byteLength": len(arr.tobytes()), "target": target})
        acc: dict[str, Any] = {"bufferView": bv_idx, "componentType": comp_type, "count": int(arr.shape[0]), "type": acc_type}
        if with_bounds:
            acc["min"] = [float(x) for x in arr.min(axis=0)]
            acc["max"] = [float(x) for x in arr.max(axis=0)]
        ai = len(accessors)
        accessors.append(acc)
        bin_chunks.append(raw)
        offset += len(raw)
        return ai

    for idx, (name, mt, sz, col_out, col_in, rough, metal, seed) in enumerate(specs):
        hou.hipFile.clear(suppress_save_prompt=True)
        g = hou.node("/obj").createNode("geo", f"sh_{name}")
        box = _mk_box(g, "src", -sz[0] * 0.5, -sz[1] * 0.5, -sz[2] * 0.5, sz[0] * 0.5, sz[1] * 0.5, sz[2] * 0.5, col_out, name)
        fr = _apply_material_fracture(
            g, box, name, mat_type=mt, target_pts=5, seed=float(seed),
            col_inside=col_in, grain_dir=(1, 0, 0), grain_spacing=0.08, cut_spacing=0.14, edge_detail=(mt == "concrete"),
        )
        # Pick the largest single fractured shard and center at origin!
        div = g.createNode("divide", "tri")
        div.setInput(0, fr)
        geo = div.geometry()
        pnames = list(geo.primStringAttribValues("name"))
        counts: dict[str, int] = {}
        for pn in pnames:
            counts[pn] = counts.get(pn, 0) + 1
        best_piece = max(counts.items(), key=lambda kv: kv[1])[0]

        bl = g.createNode("blast", "keep_one")
        bl.setInput(0, div)
        bl.parm("group").set(f"@name={best_piece}")
        bl.parm("negate").set(1)

        cur_prims = max(len(bl.geometry().prims()), 1)
        if cur_prims > 72:
            pr = g.createNode("polyreduce::2.0", "red")
            pr.setInput(0, bl)
            pr.parm("target").set("poly_percent")
            pr.parm("percentage").set(max(12.0, min(95.0, (64.0 / float(cur_prims)) * 100.0)))
            nrm_in = pr
        else:
            nrm_in = bl

        nrm = g.createNode("normal", "nrm")
        nrm.setInput(0, nrm_in)
        nrm.parm("type").set("typevertex")
        nrm.parm("cuspangle").set(45.0)

        md = _extract_rest_mesh(nrm, [best_piece])
        pos = md["positions"]
        pos = pos - pos.mean(axis=0, keepdims=True)
        # Scale gently to exact game shard radius (~0.09..0.15 m)
        cur_rad = max(float(np.linalg.norm(pos, axis=1).max()), 1e-4)
        target_rad = 0.14 if name in ("lacquer_plank", "bamboo") else 0.10
        pos = (pos * (target_rad / cur_rad)).astype(np.float32)

        nrm_arr = md["normals"]
        col_arr = md["colors"]
        ind_arr = md["indices"]
        rad = float(np.linalg.norm(pos, axis=1).max())

        shard_entries.append(
            {
                "id": idx,
                "name": name,
                "vertex_count": int(pos.shape[0]),
                "triangle_count": int(ind_arr.shape[0] // 3),
                "bounding_radius_m": round(rad, 4),
                "default_albedo_rgba": [round(c, 4) for c in col_out],
                "roughness": rough,
                "metallic": metal,
                "positions": np.round(pos, 5).tolist(),
                "normals": np.round(nrm_arr, 4).tolist(),
                "colors": np.round(col_arr, 4).tolist(),
                "indices": ind_arr.astype(int).tolist(),
            }
        )
        ap = _add_acc(pos.astype("<f4"), 5126, "VEC3", 34962, with_bounds=True)
        an = _add_acc(nrm_arr.astype("<f4"), 5126, "VEC3", 34962)
        ac = _add_acc(col_arr.astype("<f4"), 5126, "VEC4", 34962)
        ai = _add_acc(ind_arr.astype("<u4"), 5125, "SCALAR", 34963)
        gltf_meshes.append({"name": f"shard_{name}", "primitives": [{"attributes": {"POSITION": ap, "NORMAL": an, "COLOR_0": ac}, "indices": ai, "material": 0, "mode": 4}]})
        gltf_nodes.append({"name": f"shard_{name}", "mesh": idx})

    json_path = out_dir / "debris_shards.json"
    glb_path = out_dir / "debris_shards.glb"
    bin_blob = b"".join(bin_chunks)
    gltf_doc = {
        "asset": {"version": "2.0", "generator": "Jianghu tools/art/bake_rbd_vat_houdini.py (Houdini 22 6 Sculpted Debris Shards)"},
        "scene": 0,
        "scenes": [{"name": "DebrisShardPack", "nodes": list(range(len(gltf_nodes)))}],
        "nodes": gltf_nodes,
        "materials": [{"name": "SongDebrisShardMat", "pbrMetallicRoughness": {"baseColorFactor": [1.0, 1.0, 1.0, 1.0], "metallicFactor": 0.0, "roughnessFactor": 0.62}}],
        "meshes": gltf_meshes,
        "buffers": [{"byteLength": len(bin_blob)}],
        "bufferViews": buffer_views,
        "accessors": accessors,
    }
    jb = _pad4(json.dumps(gltf_doc, separators=(",", ":")).encode("utf-8"), fill=b" ")
    total_len = 12 + 8 + len(jb) + 8 + len(bin_blob)
    glb_path.write_bytes(
        struct.pack("<4sII", b"glTF", 2, total_len) + struct.pack("<II", len(jb), 0x4E4F534A) + jb + struct.pack("<II", len(bin_blob), 0x004E4942) + bin_blob
    )
    json_path.write_text(json.dumps({"schema_version": 1, "glb_rel_path": "models/rbd_vat/debris_shards.glb", "archetype_count": len(shard_entries), "shards": shard_entries}, separators=(",", ":")) + "\n", encoding="utf-8")
    return {
        "json_rel_path": "models/rbd_vat/debris_shards.json",
        "glb_rel_path": "models/rbd_vat/debris_shards.glb",
        "json_bytes": json_path.stat().st_size,
        "glb_bytes": glb_path.stat().st_size,
        "archetypes": [s["name"] for s in shard_entries],
        "tri_counts": {s["name"]: s["triangle_count"] for s in shard_entries},
    }


def render_rbd_11prop_preview(
    built_props: list[tuple[str, dict[str, np.ndarray], np.ndarray, np.ndarray, np.ndarray]],
    out_png: Path,
) -> None:
    """Render an 11-prop intact (t=0) + Houdini Bullet mid-shatter (t=0.40s) verification sheet."""
    cols_n = 4
    rows_n = math.ceil(len(built_props) / cols_n)
    cw, ch = 410, 276
    canvas = Image.new("RGB", (cols_n * cw, rows_n * ch), (22, 26, 32))
    draw = ImageDraw.Draw(canvas)
    ldir = np.array([0.45, 0.72, 0.52], dtype=np.float64)
    ldir /= np.linalg.norm(ldir)

    yaw = math.radians(28.0)
    pitch = math.radians(-18.0)
    ry = np.array([[math.cos(yaw), 0, math.sin(yaw)], [0, 1, 0], [-math.sin(yaw), 0, math.cos(yaw)]])
    rx = np.array([[1, 0, 0], [0, math.cos(pitch), -math.sin(pitch)], [0, math.sin(pitch), math.cos(pitch)]])
    rot_cam = rx @ ry

    for idx, (pid, md, pivots, deltas, quats) in enumerate(built_props):
        ox = (idx % cols_n) * cw
        oy = (idx // cols_n) * ch
        draw.rectangle([ox + 3, oy + 3, ox + cw - 4, oy + ch - 4], fill=(32, 37, 45), outline=(72, 82, 96))

        pos_rest = md["positions"].astype(np.float64)
        nrm_rest = md["normals"].astype(np.float64)
        col_rest = md["colors"].astype(np.float64)
        uv1 = md["uv1"].astype(np.float64)
        idxs = md["indices"]
        n_pcs = len(pivots)
        p_ids = np.clip(np.floor(uv1[:, 0] * TEX_WIDTH).astype(np.int32), 0, n_pcs - 1)

        for frame_k, x_ctr in ((0, ox + cw * 0.25), (24, ox + cw * 0.75)):
            pivot = pivots[p_ids]
            q = quats[frame_k, p_ids]
            q = q / np.linalg.norm(q, axis=1, keepdims=True)
            p_w = quat_rotate_vec(q, pos_rest - pivot) + pivot + deltas[frame_k, p_ids]
            p_cam = p_w @ rot_cam.T
            n_cam = quat_rotate_vec(q, nrm_rest) @ rot_cam.T
            # The rest mesh can't predict where Bullet throws the fragments. Fit each
            # projected pose separately so a shard never crosses into the next prop.
            lo, hi = p_cam[:, :2].min(axis=0), p_cam[:, :2].max(axis=0)
            p_cam[:, :2] -= (lo + hi) * 0.5
            width, height = np.maximum(hi - lo, 1e-5)
            sc = min((cw * 0.5 - 32) / width, (ch - 84) / height)
            y_ctr = oy + ch * 0.5
            tris_draw = []
            for ti in range(0, len(idxs), 3):
                i0, i1, i2 = int(idxs[ti]), int(idxs[ti + 1]), int(idxs[ti + 2])
                a, b, c = p_cam[i0], p_cam[i1], p_cam[i2]
                fn = np.cross(b - a, c - a)
                if fn[2] < -1e-9:
                    continue
                na = n_cam[i0] + n_cam[i1] + n_cam[i2]
                na /= max(float(np.linalg.norm(na)), 1e-8)
                ndotl = max(0.0, float(np.dot(na, ldir)))
                vc = (col_rest[i0, :3] + col_rest[i1, :3] + col_rest[i2, :3]) / 3.0
                lit = vc * (0.28 + 0.94 * ndotl)
                rgb = tuple(int(max(0, min(255, round((max(0.0, min(1.0, ch_v)) ** (1.0 / 2.2)) * 255.0)))) for ch_v in lit)
                pts2d = [
                    (x_ctr + a[0] * sc, y_ctr - a[1] * sc),
                    (x_ctr + b[0] * sc, y_ctr - b[1] * sc),
                    (x_ctr + c[0] * sc, y_ctr - c[1] * sc),
                ]
                tris_draw.append(((a[2] + b[2] + c[2]) / 3.0, pts2d, rgb))
            tris_draw.sort(key=lambda it: it[0])
            for _, pts2d, rgb in tris_draw:
                draw.polygon(pts2d, fill=rgb)
            text = f"{frame_k / SIM_FPS:.2f} s    {width:.2f} m wide"
            draw.text((x_ctr - draw.textlength(text) / 2, oy + ch - 25), text, fill=(201, 210, 218))

        draw.text((ox + 16, oy + 13), pid.replace("_", " ").title(), fill=(235, 240, 249))
        count = f"{n_pcs} pieces"
        draw.text((ox + cw - 16 - draw.textlength(count), oy + 13), count, fill=(155, 235, 198))

    if len(built_props) < cols_n * rows_n:
        ox, oy = (cols_n - 1) * cw, (rows_n - 1) * ch
        count = sum(len(pivots) for _, _, pivots, _, _ in built_props)
        notes = [
            "JIANGHU     /     HOUDINI 22     /     RBD",
            f"{len(built_props)} props     {count} pieces     {FRAME_COUNT} frames at {SIM_FPS} Hz",
            "The left pose shows the intact prop.",
            "The right pose shows the fracture after 24 ticks.",
            "Each view fits its own projected width.",
            "Geometry preview from the float export.",
        ]
        for j, text in enumerate(notes):
            draw.text((ox + 28, oy + 48 + 33 * j), text, fill=(155, 235, 198) if j < 2 else (210, 215, 224))

    out_png.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(out_png, format="PNG")


PROP_LIST = (
    ("wine_jar", "WineJar"),
    ("wine_vat", "WineVat"),
    ("tea_table", "TeaTable"),
    ("wood_bench", "WoodBench"),
    ("banquet_table", "BanquetTable"),
    ("ink_screen", "InkScreen"),
    ("door_leaf", "DoorLeaf"),
    ("bamboo_clump", "BambooClump"),
    ("bronze_brazier", "BronzeBrazier"),
    ("stone_guardian_lion", "StoneGuardianLion"),
    ("bronze_bell_stand", "BronzeBellStand"),
)


@dataclass(frozen=True)
class CookedProp:
    """One live SOP network and its verified game inputs, valid until the next scene reset."""

    graph: Any
    mesh: dict[str, np.ndarray]
    pivots: np.ndarray
    deltas: np.ndarray
    quats: np.ndarray
    motion: VerifiedMotion
    pieces: tuple[str, ...]
    fracture: Any
    solver: Any
    unpacked: Any


def cook_prop(prop_id: str) -> CookedProp:
    """Create the fracture, simplified rest mesh and Bullet solve in a private hython scene."""
    hou = houdini_batch_session()
    if prop_id not in dict(PROP_LIST):
        raise ValueError(f"Unknown RBD prop {prop_id!r}")
    hou.hipFile.clear(suppress_save_prompt=True)
    g = hou.node("/obj").createNode("geo", f"rbd_{prop_id}")
    frac_node, cfg = build_prop_fractured_sop(g, prop_id)
    rest_node, piece_names = _cap_pieces_and_clean_geo(g, frac_node, int(cfg["max_pieces"]), int(cfg["target_tris"]))
    mesh_data = _extract_rest_mesh(rest_node, piece_names)
    pivots, deltas, quats, motion = _simulate_bullet(g, rest_node, piece_names, cfg)
    return CookedProp(
        g, mesh_data, pivots, deltas, quats, motion,
        tuple(piece_names), frac_node, g.node("bullet"), g.node("verify_unpack"),
    )


def baker_mode_name(hou: Any) -> str:
    return f"houdini_{hou.applicationVersionString()}_rbdmaterialfracture4_bullet"


def encode_cooked_prop(hou: Any, out_dir: Path, name: str, prop: CookedProp) -> dict[str, Any]:
    """Write the same five game files for an individual edit and a full pack."""
    return encode_prop_vat(out_dir, name, prop.mesh, prop.pivots, prop.deltas, prop.quats,
                           baker_mode_name(hou), prop.motion)


def run_inside_hython(
    out_dir: Path, vfx_dir: Path, preview_dir: Path, *,
    on_prop: Callable[[str, CookedProp], None] | None = None,
) -> dict[str, Any]:
    hou = houdini_batch_session()

    t0 = time.perf_counter()
    out_dir.mkdir(parents=True, exist_ok=True)
    preview_dir.mkdir(parents=True, exist_ok=True)

    prop_manifests: list[dict[str, Any]] = []
    built_for_preview: list[tuple[str, dict[str, np.ndarray], np.ndarray, np.ndarray, np.ndarray]] = []
    prop_kind_map: dict[str, str] = {}

    total_rgba8_bytes = 0
    total_rgba32f_bytes = 0
    r3_4prop_rgba32f_bytes = 0
    total_disk_bytes = 0

    for prop_id, prop_kind in PROP_LIST:
        tp = time.perf_counter()
        prop = cook_prop(prop_id)
        m = encode_cooked_prop(hou, out_dir, prop_id, prop)
        total_rgba8_bytes += int(m["vram_rgba8_bytes"])
        total_rgba32f_bytes += int(m["vram_rgba32f_bytes"])
        if prop_id in R3_4PROP_IDS:
            r3_4prop_rgba32f_bytes += int(m["vram_rgba32f_bytes"])
        total_disk_bytes += sum(int(v) for v in m["files_bytes"].values())
        prop_kind_map[prop_kind] = prop_id
        gpu = np.frombuffer(prop.motion.payload, dtype="<f4").reshape(2 * FRAME_COUNT + 1, len(prop.pivots), 4)
        built_for_preview.append((prop_id, prop.mesh, gpu[0, :, :3], gpu[1 : FRAME_COUNT + 1, :, :3], gpu[FRAME_COUNT + 1 :]))

        prop_manifests.append(
            {
                "prop_id": prop_id,
                "prop_kind": prop_kind,
                "manifest_rel_path": f"models/rbd_vat/{prop_id}_rbd_manifest.json",
                "glb_rel_path": m["glb_rel_path"],
                "pos_tex_rel_path": m["pos_tex_rel_path"],
                "rot_tex_rel_path": m["rot_tex_rel_path"],
                "motion_rel_path": m["motion"]["rel_path"],
                "piece_count": m["piece_count"],
                "frame_count": m["frame_count"],
                "tex_width": m["tex_width"],
                "tex_height": m["tex_height"],
                "vertex_count": m["vertex_count"],
                "triangle_count": m["triangle_count"],
                "pivot_min": m["pivot_min"],
                "pivot_max": m["pivot_max"],
                "pos_min": m["pos_min"],
                "pos_max": m["pos_max"],
                "vram_rgba8_bytes": m["vram_rgba8_bytes"],
                "vram_rgba32f_bytes": m["vram_rgba32f_bytes"],
                "bullet_unpack_verify_err_mm": m["bullet_unpack_verify_err_mm"],
                "bullet_unpack_point_samples": m["bullet_unpack_point_samples"],
                "dihedral_curvature_ao": m["dihedral_curvature_ao"],
            }
        )
        print(
            f"  - {prop_id:20s}: {m['piece_count']:2d} pcs | {m['vertex_count']:4d}v/{m['triangle_count']:4d}t | "
            f"Rgba32F={m['vram_rgba32f_bytes']/1024:5.1f} KiB | err={m['bullet_unpack_verify_err_mm']:.4f} mm | {time.perf_counter()-tp:.1f}s",
            flush=True,
        )

        # The next cook clears the Houdini graph. Export the artist's
        # scene while the exact nodes that produced the VAT are still live.
        if on_prop is not None:
            on_prop(prop_id, prop)

    shards_info = bake_6_houdini_debris_shards(out_dir)
    preview_png = preview_dir / "houdini_rbd_11prop_preview.png"
    render_rbd_11prop_preview(built_for_preview, preview_png)

    vfx_png_vram_bytes = 0
    if vfx_dir.is_dir():
        for p in sorted(vfx_dir.glob("*.png")):
            with Image.open(p) as im:
                w, h = im.size
                vfx_png_vram_bytes += w * h * 4

    rbd_rgba8_mib = round(total_rgba8_bytes / (1024.0 * 1024.0), 4)
    rbd_rgba32f_mib = round(total_rgba32f_bytes / (1024.0 * 1024.0), 4)
    r3_4prop_mib = round(r3_4prop_rgba32f_bytes / (1024.0 * 1024.0), 4)
    combined_vfx_and_vat_mib = round((vfx_png_vram_bytes + total_rgba32f_bytes) / (1024.0 * 1024.0), 4)

    assert r3_4prop_mib <= MAX_RBD_VAT_R3_4PROP_MIB, f"R3 4-prop VAT {r3_4prop_mib} MiB > {MAX_RBD_VAT_R3_4PROP_MIB} MiB!"
    assert rbd_rgba32f_mib <= MAX_RBD_VAT_MIB, f"11-prop RBD VAT {rbd_rgba32f_mib} MiB > {MAX_RBD_VAT_MIB} MiB!"

    pack = {
        "schema_version": 1,
        "baker_mode": baker_mode_name(hou),
        "houdini_version": hou.applicationVersionString(),
        "license_category": str(hou.licenseCategory()),
        "is_apprentice": bool(hou.isApprentice()),
        "prop_count": len(prop_manifests),
        "u4_core_propkind_count": 10,
        "prop_kind_to_prop_id": prop_kind_map,
        "r3_4prop_rbd_vat_mib": r3_4prop_mib,
        "rbd_vat_rgba8_bytes": total_rgba8_bytes,
        "rbd_vat_rgba32f_bytes": total_rgba32f_bytes,
        "rbd_vat_rgba8_mib": rbd_rgba8_mib,
        "rbd_vat_total_mib": rbd_rgba32f_mib,
        "rbd_vat_budget_mib": MAX_RBD_VAT_MIB,
        "vfx_maps_base_mib": round(vfx_png_vram_bytes / (1024.0 * 1024.0), 4),
        "combined_vfx_and_vat_vram_mib": combined_vfx_and_vat_mib,
        "vfx_and_vat_with_64k_pbd_budget_mib": 24.0,
        "total_pack_disk_bytes": total_disk_bytes,
        "dihedral_curvature_ao_policy": {"quant_mm": 0.1, "range": [0.60, 1.0], "idempotent": True},
        "elapsed_sec": round(time.perf_counter() - t0, 2),
        "preview_png": str(preview_png),
        "props": prop_manifests,
        "debris_shards": shards_info,
    }
    (out_dir / "rbd_vat_pack_manifest.json").write_text(json.dumps(pack, indent=2) + "\n", encoding="utf-8")
    return pack


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Bake 11 Northern Song RBD VAT 3.0 props + 6 shards via Houdini 22 Fracture+Bullet.")
    ap.add_argument("--out-dir", type=Path, default=DEFAULT_OUT_DIR)
    ap.add_argument("--vfx-dir", type=Path, default=DEFAULT_VFX_DIR)
    ap.add_argument("--preview-dir", type=Path, default=DEFAULT_PREVIEW_DIR)
    ap.add_argument("--hython", type=Path, default=None)
    args = ap.parse_args(argv)

    if "hou" not in sys.modules:
        try:
            import hou  # noqa: F401
        except ImportError:
            hython_exe = args.hython or find_houdini_executable("hython")
            if hython_exe is None or not hython_exe.is_file():
                raise FileNotFoundError("Houdini hython executable not found (set HOUDINI_BIN_DIR or HFS)")
            env = build_houdini_safe_env(ocl_device="CPU", max_threads=8)
            return subprocess.run(
                [
                    str(hython_exe), str(Path(__file__).resolve()),
                    "--out-dir", str(args.out_dir), "--vfx-dir", str(args.vfx_dir), "--preview-dir", str(args.preview_dir),
                ],
                env=env, check=False,
            ).returncode

    pack = run_inside_hython(args.out_dir, args.vfx_dir, args.preview_dir)
    print(
        f"[bake_rbd_vat_houdini] Houdini {pack['houdini_version']} ({pack['license_category']}, apprentice={pack['is_apprentice']}) "
        f"baked {pack['prop_count']}-prop RBD VAT 3.0 pack + 6 Houdini debris shards in {pack['elapsed_sec']}s -> {args.out_dir}\n"
        f"  VRAM: 11-prop Rgba32F={pack['rbd_vat_total_mib']} MiB (<= 1.20 MiB PASS!) | "
        f"R3 4-prop={pack['r3_4prop_rbd_vat_mib']} MiB (<= 0.80 MiB PASS!) | RGBA8={pack['rbd_vat_rgba8_mib']} MiB\n"
        f"  [PREVIEW] {pack['preview_png']}\n"
        f"  6 Debris Shards: tris={pack['debris_shards']['tri_counts']}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
