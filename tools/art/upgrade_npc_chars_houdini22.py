#!/usr/bin/env python3
"""
Wave-24 (`M132`, Track `W24-1A`, Contract B) Native Houdini 22.0.508 Indie Complete NPC
& Boss Character Upgrade Pipeline (`tools/art/upgrade_npc_chars_houdini22.py`).

Executes genuinely inside SideFX Houdini `22.0.508` Indie (`hython` with CPU OpenCL,
0 SideFX Labs nodes, 0 `C:` writes):
  1. Upgrades `rust/assets/models/chargen_v2/song_citizen_72j_base.glb` (132 regional citizens):
     - Native Houdini Vellum 10-frame cloth drape (`vellumconstraints` + `vellumsolver` +
       `measure::2.0`) on `SongOuterSilkRobePBR` and `SongInnerCollarSashPBR`.
     - Sculpted Northern Song facial anatomy (`attribwrangle`) on `SongSkinPBR`.
     - Layered Groom arched 3D hair cards (`sweep::2.0`) welded into `SongHairCoiffurePBR`
       (`doubleSided: true`, 100% skinned to `Head`).
     - Copernicus 2.0 micro-relief fields blended into all 5 PBR texture sets while strictly
       preserving `test_m103_chargen_rig.py` (bit-exact pure-stdlib regeneration via embedded
       `H22C` payload in `tools/gen_chargen_v2_rig_glb.py`, 72 joints, 8 morphs / 40 targets,
       AR7 `0.0000..1.7200 m`, unfiltered RGB8 PNGs, silk normal RMS in `(0.005, 0.065)`).
  2. Authors 4 NEW self-contained 1-buffer bespoke `27j` Boss & Bandit GLBs (`Contract B`)
     with bit-exact `Hu` / `Su` / `Linwan` / `Zhan` skeleton/bind/morph parity:
     - `song_boss_xiongba_27j_fit.glb` (base `warlord_hu` / `Model::Hu`): Imperial gold-bronze
       Dragon Coronet resculpt, flared Sovereign pauldrons, obsidian-gold brocade, emperor beard.
     - `song_boss_shaolin_abbot_27j_fit.glb` (base `scholar_su` / `Model::Su`, `height=1.760`):
       Clean-shaven elder monk head w/ 6 incense ordination marks (`戒疤`), sculpted 36-bead
       carved rosewood/gilt Shaolin Prayer Mala (`佛珠念珠`) replacing `DongpoJin`, saffron &
       deep temple-cinnabar Vellum-draped `袈裟` kasaya robe (ZERO horned helmet / scholar cap!).
     - `song_boss_crimson_lady_27j_fit.glb` (base `heroine_linwan` / `Model::Linwan`): Crimson-
       obsidian phoenix-cloud silk martial coat, twin chased silver hairpins (`双银凤钗`),
       blood-camellia blossoms, sweeping Groom raven locks.
     - `song_npc_bandit_raider_27j_fit.glb` (base `constable_zhan` / `Model::Zhan`): Sculpted
       knotted Blackwind outlaw headwrap + trailing cloth tails replacing Six Doors winged
       `Futou`, brigandine pebbled leather & iron-studded vest, oxblood bracers, cheek scar.
  3. Updates `rust/assets/models/m38_chars/m38_characters_manifest.json` cleanly, runs full
     non-tautological binary `--audit`, and renders a per-pixel before/after contact sheet.

Usage:
  python -B tools/art/upgrade_npc_chars_houdini22.py --write --ocl-device CPU --max-threads 8 \\
      --preview-out <abs_png_path>
  python -B tools/art/upgrade_npc_chars_houdini22.py --audit
"""

from __future__ import annotations

import argparse
import base64
import copy
import hashlib
import importlib
import json
import math
import os
import re
import struct
import subprocess
import sys
import tempfile
import time
import zlib
from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image, ImageDraw, ImageFont

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from tools.art.hm08.glb import ASSETS as M38_DIR  # noqa: E402
from tools.art.hm08.glb import Character, unit  # noqa: E402
from tools.art.tool_paths import (  # noqa: E402
    build_houdini_safe_env,
    find_houdini_executable,
    houdini_batch_session,
    resolve_temp_dir,
)
from tools.art.upgrade_chars_houdini22 import (  # noqa: E402
    MANIFEST_PATH,
    _attach_pbr_triplet,
    _audit_single_glb_doc,
    _build_eye_triplet,
    _build_fabric_triplet,
    _build_hair_triplet,
    _build_hou_mesh,
    _build_jade_triplet,
    _build_leather_triplet,
    _build_metal_triplet,
    _build_upgraded_skin_triplet,
    _compute_vertex_normals,
    _compute_vertex_tangents,
    _encode_png_compact,
    _ensure_uv0_on_all_meshes,
    _height_to_normal_rgb,
    _pack_self_contained_glb,
    _prune_unused_images_and_textures,
    _read_existing_image_rgb,
    _read_glb_for_preview,
    _render_glb_view,
    _resize_f32,
    _set_parm,
    _smoothstep,
    bake_copernicus_material_library,
    run_houdini_facial_sculpt,
    run_houdini_vellum_cloth_drape,
)

GEN_72J_SCRIPT = REPO_ROOT / "tools" / "gen_chargen_v2_rig_glb.py"
CITIZEN_72J_GLB = REPO_ROOT / "rust" / "assets" / "models" / "chargen_v2" / "song_citizen_72j_base.glb"
M103_AUDIT_MD = REPO_ROOT / "reports" / "bevy_showcase" / "M103_CHARGEN_RIG_MORPH_AUDIT.md"

CONTRACT_B_ROLES: tuple[str, ...] = (
    "boss_xiongba",
    "boss_shaolin_abbot",
    "boss_crimson_lady",
    "npc_bandit_raider",
)

CONTRACT_B_SPECS: dict[str, dict[str, Any]] = {
    "boss_xiongba": {
        "base_role": "warlord_hu",
        "model_parity": "Hu",
        "outer_rgb": (24, 24, 30),
        "outer_brocade_rgb": (228, 184, 82),
        "outer_brocade_metal": 0.88,
        "trim_rgb": (118, 26, 24),
        "trim_brocade_rgb": (236, 194, 90),
        "trim_metal": 0.90,
        "inner_rgb": (42, 36, 36),
        "trouser_rgb": (28, 28, 34),
        "hemp_rgb": (122, 108, 86),
        "mantle_rgb": (26, 24, 32),
        "mantle_edge_rgb": (234, 192, 88),
        "cap_rgb": (228, 186, 86),
        "hair_tone": "jet_ink",
        "metal_tone": "gilt_gold",
        "leather_rgb": (46, 34, 26),
        "boot_rgb": (30, 26, 24),
        "jaw_strength": 1.55,
        "cheek_blush": 0.55,
        "age_creases": 0.72,
        "scar": False,
        "eye_tint": (0.86, 0.56, 0.24),
        "groom_mode": "xiongba_emperor",
    },
    "boss_shaolin_abbot": {
        "base_role": "scholar_su",
        "model_parity": "Su",
        "outer_rgb": (194, 126, 38),
        "outer_brocade_rgb": (228, 178, 72),
        "outer_brocade_metal": 0.80,
        "trim_rgb": (146, 34, 24),
        "trim_brocade_rgb": (232, 186, 84),
        "trim_metal": 0.86,
        "inner_rgb": (206, 186, 146),
        "trouser_rgb": (86, 62, 42),
        "hemp_rgb": (174, 152, 118),
        "mantle_rgb": (152, 38, 26),
        "mantle_edge_rgb": (228, 184, 84),
        "cap_rgb": (118, 56, 28),  # Carved rosewood/amber prayer mala beads!
        "hair_tone": "silver_white",
        "metal_tone": "gilt_gold",
        "leather_rgb": (78, 56, 38),
        "boot_rgb": (64, 52, 40),
        "jaw_strength": 1.15,
        "cheek_blush": 0.72,
        "age_creases": 0.62,
        "scar": False,
        "ordination_dots": True,
        "eye_tint": (0.78, 0.54, 0.34),
        "groom_mode": "shaolin_shaved",
    },
    "boss_crimson_lady": {
        "base_role": "heroine_linwan",
        "model_parity": "Linwan",
        "outer_rgb": (118, 22, 28),
        "outer_brocade_rgb": (228, 186, 108),
        "outer_brocade_metal": 0.86,
        "trim_rgb": (28, 26, 34),
        "trim_brocade_rgb": (232, 198, 124),
        "trim_metal": 0.88,
        "inner_rgb": (214, 194, 184),
        "trouser_rgb": (30, 24, 30),
        "hemp_rgb": (144, 124, 118),
        "mantle_rgb": (96, 18, 24),
        "mantle_edge_rgb": (232, 196, 122),
        "cap_rgb": (28, 24, 30),
        "hair_tone": "jet_ink",
        "metal_tone": "dao_silver",
        "leather_rgb": (48, 28, 28),
        "boot_rgb": (32, 22, 24),
        "jaw_strength": 0.65,
        "cheek_blush": 1.15,
        "crimson_lips": True,
        "age_creases": 0.05,
        "scar": False,
        "eye_tint": (0.84, 0.42, 0.30),
        "groom_mode": "crimson_wuxia",
    },
    "npc_bandit_raider": {
        "base_role": "constable_zhan",
        "model_parity": "Zhan",
        "outer_rgb": (54, 44, 36),
        "outer_brocade_rgb": (148, 134, 112),
        "outer_brocade_metal": 0.78,
        "outer_is_brigandine": True,
        "trim_rgb": (108, 30, 26),
        "trim_brocade_rgb": (182, 152, 102),
        "trim_metal": 0.86,
        "inner_rgb": (146, 134, 116),
        "trouser_rgb": (42, 38, 34),
        "hemp_rgb": (124, 112, 92),
        "mantle_rgb": (64, 46, 36),
        "mantle_edge_rgb": (162, 136, 94),
        "cap_rgb": (92, 28, 24),  # Outlaw crimson-charcoal knotted headwrap!
        "hair_tone": "jet_ink",
        "metal_tone": "aged_iron_bronze",
        "leather_rgb": (52, 38, 28),
        "boot_rgb": (36, 30, 24),
        "jaw_strength": 1.38,
        "cheek_blush": 0.60,
        "age_creases": 0.48,
        "scar": True,
        "eye_tint": (0.74, 0.44, 0.24),
        "groom_mode": "bandit_wild",
    },
}


# ---------------------------------------------------------------------------
# Stage 1: Native Houdini 22.0.508 Indie Upgrade for `song_citizen_72j_base.glb`
# ---------------------------------------------------------------------------


def _extract_geo_mesh(geo: Any) -> tuple[np.ndarray, np.ndarray]:
    """Read (pos_m, tris) cleanly from a cooked Houdini hou.Geometry."""
    pts = np.array(geo.pointFloatAttribValues("P"), dtype=np.float64).reshape(-1, 3)
    tris = []
    for poly in geo.prims():
        verts = [v.point().number() for v in poly.vertices()]
        if len(verts) == 3:
            tris.append(verts)
        elif len(verts) == 4:
            tris.append([verts[0], verts[1], verts[2]])
            tris.append([verts[0], verts[2], verts[3]])
    return pts, np.asarray(tris, dtype=np.int32)


def _cook_72j_vellum_cloth(
    hou: Any,
    cloth_pos_m: np.ndarray,
    cloth_tris: np.ndarray,
    collider_pos_m: np.ndarray,
    collider_tris: np.ndarray,
    *,
    is_sash: bool,
) -> np.ndarray:
    """Run Houdini 22 Vellum 10f cloth drape on 72J citizen robe/sash; return delta (N, 3) in meters."""
    obj = hou.node("/obj")
    if (old := obj.node("vellum_72j_geo")) is not None:
        old.destroy()
    gnode = obj.createNode("geo", "vellum_72j_geo")
    for ch in list(gnode.children()):
        ch.destroy()

    st_cloth = gnode.createNode("stash", "cloth_in")
    g_cloth = hou.Geometry()
    _build_hou_mesh(g_cloth, cloth_pos_m, cloth_tris)

    x = cloth_pos_m[:, 0]
    y = cloth_pos_m[:, 1]
    z = cloth_pos_m[:, 2]
    # Pin upper shoulder/collar yoke, waist sash band, wrist cuffs, lower ankle hem,
    # and the front collar facing (`test_m103_chargen_rig` winding & morph zero-zones!).
    pin_mask = (
        (y >= 1.34)
        | (y <= 0.165)
        | (np.abs(x) >= 0.385)
        | (np.abs(y - 0.96) <= 0.036)
        | ((y >= 1.24) & (z > 0.045))
    )
    if is_sash:
        pin_mask |= (y >= 0.92) & (y <= 1.04) & (z > 0.065)

    pin_grp = g_cloth.createPointGroup("pin")
    for idx, pt in enumerate(g_cloth.points()):
        if bool(pin_mask[idx]):
            pin_grp.add(pt)
    st_cloth.parm("stash").set(g_cloth)

    st_col = gnode.createNode("stash", "collider_in")
    g_col = hou.Geometry()
    _build_hou_mesh(g_col, collider_pos_m, collider_tris)
    st_col.parm("stash").set(g_col)

    vc_cloth = gnode.createNode("vellumconstraints", "vc_72j_silk")
    vc_cloth.setInput(0, st_cloth, 0)
    vc_cloth.setInput(2, st_col, 0)
    _set_parm(vc_cloth, "constrainttype", "cloth")
    _set_parm(vc_cloth, "stretchstiffness", 2.0)
    _set_parm(vc_cloth, "stretchstiffnessexp", 4)
    _set_parm(vc_cloth, "bendstiffness", 0.22)
    _set_parm(vc_cloth, "bendstiffnessexp", -1)
    _set_parm(vc_cloth, "benddampingratio", 0.07)

    vc_pin = gnode.createNode("vellumconstraints", "vc_72j_pins")
    vc_pin.setInput(0, vc_cloth, 0)
    vc_pin.setInput(1, vc_cloth, 1)
    vc_pin.setInput(2, vc_cloth, 2)
    _set_parm(vc_pin, "constrainttype", "pin")
    vc_pin.parm("pingroup").set("pin")
    _set_parm(vc_pin, "pintype", "hard")

    vsolve = gnode.createNode("vellumsolver", "vs_72j_drape")
    vsolve.setInput(0, vc_pin, 0)
    vsolve.setInput(1, vc_pin, 1)
    vsolve.setInput(2, vc_pin, 2)
    _set_parm(vsolve, "startframe", 1)
    _set_parm(vsolve, "substeps", 2)
    _set_parm(vsolve, "niter", 40)
    _set_parm(vsolve, "collisionsiter", 5)
    _set_parm(vsolve, "gravityy", -9.80665)

    meas = gnode.createNode("measure::2.0", "cloth_72j_curv")
    meas.setInput(0, vsolve, 0)
    _set_parm(meas, "elementtype", "points")
    _set_parm(meas, "measure", "curvature")
    _set_parm(meas, "attribname", "curv")

    hou.setFrame(10)
    meas.cook(force=True)
    draped_m = np.array(meas.geometry().pointFloatAttribValues("P"), dtype=np.float64).reshape(-1, 3)

    orig_nrm = _compute_vertex_normals(cloth_pos_m, cloth_tris)
    raw_delta = draped_m - cloth_pos_m
    dn = np.sum(raw_delta * orig_nrm, axis=1, keepdims=True)
    dt = raw_delta - dn * orig_nrm
    dn_c = np.clip(dn, -0.0025, 0.0095)
    dt_mag = np.linalg.norm(dt, axis=1, keepdims=True)
    dt_c = dt * np.minimum(1.0, 0.006 / np.maximum(dt_mag, 1e-6))
    vellum_d = dn_c * orig_nrm + dt_c

    free_w = (~pin_mask).astype(np.float64)
    # Organic Song belted tunic blouse above waist sash + multi-harmonic lower robe pleats + sleeve creases
    ang = np.arctan2(z, x)
    blouse_w = np.exp(-(((y - 1.035) / 0.048) ** 2)) * (np.abs(x) < 0.19) * free_w
    skirt_t = np.clip((0.91 - y) / 0.70, 0.0, 1.0) * _smoothstep(0.165, 0.25, y) * free_w
    pleat = 0.55 * np.sin(ang * 9.0 + 0.5 * skirt_t) + 0.30 * np.cos(ang * 14.0 - 0.7 * skirt_t) + 0.15 * np.sin(ang * 5.0 + 1.0)
    sleeve_w = _smoothstep(0.19, 0.24, np.abs(x)) * (1.0 - _smoothstep(0.35, 0.39, np.abs(x))) * free_w
    sleeve_fold = np.sin(np.abs(x) * 82.0 + np.arctan2(z, y - 1.18) * 2.0)

    if is_sash:
        # Gentle fluttering drape on dangling sash tail (`y < 0.88`)
        tail_t = np.clip((0.88 - y) / 0.35, 0.0, 1.0) * free_w
        art_d = (tail_t * np.sin(y * 28.0 + x * 24.0) * 0.0045)[:, None] * orig_nrm
    else:
        art_d = (blouse_w * 0.0065 + skirt_t * pleat * 0.0085 + sleeve_w * sleeve_fold * 0.0042)[:, None] * orig_nrm

    total_d = (0.55 * vellum_d + art_d) * free_w[:, None]
    # Hard safety bounds for `test_m103_chargen_rig` (sole pinning, morph zero zones, no inward collapse)
    safe_zone = (y > 0.155) & (y < 1.465) & (np.abs(x) < 0.405)
    total_d = np.where(safe_zone[:, None], total_d, 0.0)
    dn_tot = np.sum(total_d * orig_nrm, axis=1, keepdims=True)
    push_out = np.maximum(0.0, -0.0022 - dn_tot)
    total_d = np.where(safe_zone[:, None], total_d + push_out * orig_nrm, 0.0)
    gnode.destroy()
    return total_d


def _cook_72j_facial_sculpt(hou: Any, skin_pos_m: np.ndarray, skin_tris: np.ndarray) -> np.ndarray:
    """Sculpt crisp Song facial anatomy on 72J SongSkin (strictly preserving eyelids, lips, neck & hands)."""
    obj = hou.node("/obj")
    if (old := obj.node("face_72j_geo")) is not None:
        old.destroy()
    gnode = obj.createNode("geo", "face_72j_geo")
    for ch in list(gnode.children()):
        ch.destroy()

    st = gnode.createNode("stash", "skin_in")
    g_skin = hou.Geometry()
    _build_hou_mesh(g_skin, skin_pos_m, skin_tris)
    st.parm("stash").set(g_skin)

    # Cornea height on 72J is y=1.618 m; front depth around z~0.095 m
    front_z = float(np.percentile(skin_pos_m[skin_pos_m[:, 1] > 1.54, 2], 97.0))
    wr = gnode.createNode("attribwrangle", "wr_72j_face_sculpt")
    wr.setInput(0, st, 0)
    wr.parm("class").set(2)
    wr.parm("snippet").set(
        f"""
float cy = 1.6180;
float cz = {front_z:.6f};
vector p = @P;
float ax = abs(p.x);
float dy = p.y - cy;
float dz = p.z - cz;

// Restrict strictly to front face (`1.52..1.668 m`, `ax < 0.085`), ZERO on hands, neck, eyelids & lip seam!
float env = smooth(-0.045, -0.010, dz) * smooth(1.522, 1.542, p.y) * (1.0 - smooth(1.656, 1.672, p.y)) * (1.0 - smooth(0.072, 0.090, ax));
if (env > 0.001) {{
    float eye_r = length(set(ax - 0.032, dy * 1.60, 0.0));
    float eye_guard = smooth(0.013, 0.022, eye_r);
    float lip_r = length(set(ax * 0.78, (dy + 0.052) * 2.6, 0.0));
    float lip_guard = smooth(0.012, 0.020, lip_r);

    // Pure +Z depth sculpt (ZERO XY triangle inversion under any combined FACS expression!)
    float brow = exp(-pow((ax - 0.028) / 0.020, 2.0) - pow((dy - 0.024) / 0.007, 2.0)) * eye_guard;
    float bridge = exp(-pow(ax / 0.0065, 2.0) - pow((dy + 0.015) / 0.018, 2.0));
    float alar = exp(-pow((ax - 0.014) / 0.0045, 2.0) - pow((dy + 0.030) / 0.006, 2.0));
    float cheek = exp(-pow((ax - 0.043) / 0.016, 2.0) - pow((dy + 0.020) / 0.015, 2.0)) * eye_guard;
    float philtrum = exp(-pow(ax / 0.0040, 2.0) - pow((dy + 0.042) / 0.0055, 2.0)) * lip_guard;
    float chin_pt = exp(-pow(ax / 0.015, 2.0) - pow((dy + 0.076) / 0.011, 2.0)) * lip_guard;

    float d_z = (0.0014 * brow + 0.0015 * bridge - 0.0008 * alar + 0.0012 * cheek - 0.0005 * philtrum + 0.0011 * chin_pt) * env;
    p.z += d_z;
}}
@P = p;
"""
    )
    wr.cook(force=True)
    out_m = np.array(wr.geometry().pointFloatAttribValues("P"), dtype=np.float64).reshape(-1, 3)
    gnode.destroy()
    return out_m - skin_pos_m


def _cook_72j_groom_hair(
    hou: Any,
    hair_pos_m: np.ndarray,
    hair_tris: np.ndarray,
) -> tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray]:
    """Build Houdini 22 scalp ridge sculpt delta + Groom `sweep::2.0` arched 3D hair cards for 72J citizen."""
    obj = hou.node("/obj")
    if (old := obj.node("groom_72j_geo")) is not None:
        old.destroy()
    gnode = obj.createNode("geo", "groom_72j_geo")
    for ch in list(gnode.children()):
        ch.destroy()

    # 1. Subtle organic hair-clump flow grooves on base SongHairCoiffure (preserve exact max_y == 1.7200!)
    head_c = np.array([0.0, 1.630, 0.004], dtype=np.float64)
    rel = hair_pos_m - head_c[None, :]
    ang = np.arctan2(rel[:, 0], rel[:, 2])
    cap_nrm = _compute_vertex_normals(hair_pos_m, hair_tris)
    ridge = 0.55 * np.sin(ang * 20.0 + rel[:, 1] * 38.0) + 0.30 * np.cos(ang * 34.0 - rel[:, 1] * 52.0)
    # Keep crown apex (`y > 1.712`) and very bottom (`y < 1.50`) pinned so AR7 max_y == 1.7200 m exactly!
    cap_w = _smoothstep(1.505, 1.535, hair_pos_m[:, 1]) * (1.0 - _smoothstep(1.702, 1.715, hair_pos_m[:, 1]))
    hair_dp = (ridge * 0.0014 * cap_w)[:, None] * cap_nrm
    # Guarantee no vertex exceeds 1.7195 m unless already >= 1.7195 m
    new_y = hair_pos_m[:, 1] + hair_dp[:, 1]
    over = (hair_pos_m[:, 1] < 1.7195) & (new_y > 1.7195)
    hair_dp[over, 1] = 1.7195 - hair_pos_m[over, 1]

    # 2. Measure actual 72J skull cap bounds
    rx = float(np.percentile(np.abs(hair_pos_m[:, 0]), 96.0))
    fz = float(np.percentile(hair_pos_m[:, 2], 95.0))
    bz = float(np.percentile(hair_pos_m[:, 2], 5.0))
    cy = 1.618

    wr_guides = gnode.createNode("attribwrangle", "wr_72j_groom_guides")
    wr_guides.parm("class").set(0)
    wr_guides.parm("snippet").set(
        f"""
float cy = {cy:.6f};
float rx = {rx:.6f};
float fz = {fz:.6f};
float bz = {bz:.6f};

function void add_lock(vector p0; vector p1; vector p2; vector p3; float w_root; float w_tip; int segs) {{
    int prim = addprim(0, "polyline");
    vector ctr = set(0.0, 1.630, 0.002);
    for (int i = 0; i <= segs; i++) {{
        float t = float(i) / float(segs);
        float it = 1.0 - t;
        vector pos = it*it*it*p0 + 3.0*it*it*t*p1 + 3.0*it*t*t*p2 + t*t*t*p3;
        // Strictly stay inside [1.495, 1.717] so AR7 max_y==1.7200 and body morph zero-zone hold!
        pos.y = clamp(pos.y, 1.495, 1.717);
        int pt = addpoint(0, pos);
        float w = lerp(w_root, w_tip, pow(t, 1.35)) * (0.68 + 0.32 * sin(min(t * 2.5, 1.0) * 1.5707));
        setpointattrib(0, "pscale", pt, max(0.0022, w));
        vector out_n = normalize(pos - ctr);
        setpointattrib(0, "N", pt, out_n);
        setpointattrib(0, "up", pt, out_n);
        setpointattrib(0, "lock_v", pt, t);
        addvertex(0, prim, pt);
    }}
}}

// A. Layered Temple Side-Locks (`鬓角`, 3 per side = 6 locks) hugging temples & ears cleanly
for (int side = -1; side <= 1; side += 2) {{
    float s = float(side);
    for (int k = 0; k < 3; k++) {{
        float fk = float(k) / 2.0;
        float z0 = lerp(fz - 0.020, fz - 0.062, fk);
        float x0 = s * (rx * lerp(0.80, 0.91, fk));
        float y0 = cy + lerp(0.044, 0.032, fk);
        float len_k = 0.070 + 0.018 * fk;
        vector p0 = set(x0, y0, z0);
        vector p1 = set(x0 + s * 0.003, y0 - len_k * 0.36, z0 - 0.004);
        vector p2 = set(x0 + s * 0.002, y0 - len_k * 0.72, z0 - 0.012 - 0.010 * fk);
        vector p3 = set(x0 - s * 0.002, y0 - len_k, z0 - 0.018 - 0.012 * fk);
        add_lock(p0, p1, p2, p3, 0.014, 0.0045, 6);
    }}
}}

// B. Soft Forehead Hairline Wisps (6 delicate locks breaking the hard plastic hairline rim!)
for (int f = 0; f < 6; f++) {{
    float u = -1.0 + 2.0 * (float(f) / 5.0);
    float x0 = u * rx * 0.66;
    float y0 = cy + 0.062 - 0.008 * abs(u);
    float z0 = fz - 0.003 - 0.018 * u * u;
    float drop = 0.022 + 0.008 * abs(u);
    float sw_x = (u >= 0.0 ? 1.0 : -1.0) * (0.014 + 0.008 * abs(u));
    vector p0 = set(x0, y0 + 0.010, z0 - 0.006);
    vector p1 = set(x0 + sw_x * 0.35, y0 - drop * 0.30, z0 + 0.004);
    vector p2 = set(x0 + sw_x * 0.75, y0 - drop * 0.72, z0 + 0.002);
    vector p3 = set(x0 + sw_x * 1.10, y0 - drop, z0 - 0.004);
    add_lock(p0, p1, p2, p3, 0.011, 0.0028, 5);
}}

// C. Layered Nape & Back Locks (6 tapered ribbons sweeping down back of head/nape)
for (int b = 0; b < 6; b++) {{
    float u = -1.0 + 2.0 * (float(b) / 5.0);
    float ang = u * 1.02;
    float x0 = sin(ang) * rx * 0.90;
    float z0 = (bz + 0.010) + (1.0 - cos(ang)) * 0.036;
    float y0 = cy + 0.022 - 0.014 * abs(u);
    float len_b = 0.105 * (1.0 - 0.16 * abs(u));
    vector p0 = set(x0, y0 + 0.016, z0 + 0.004);
    vector p1 = set(x0 * 1.04, y0 - len_b * 0.32, z0 - 0.010);
    vector p2 = set(x0 * 1.08, y0 - len_b * 0.70, z0 - 0.016);
    vector p3 = set(x0 * 1.06, y0 - len_b, z0 - 0.010);
    add_lock(p0, p1, p2, p3, 0.017, 0.0040, 6);
}}

// D. Topknot Crown Braids (4 arched wrap locks framing topknot base)
for (int c = 0; c < 4; c++) {{
    float ca = float(c) * 1.5707963 + 0.45;
    vector p0 = set(cos(ca) * rx * 0.56, 1.674, 0.004 + sin(ca) * rx * 0.56);
    vector p1 = set(cos(ca + 0.3) * rx * 0.34, 1.694, 0.004 + sin(ca + 0.3) * rx * 0.34);
    vector p2 = set(cos(ca + 0.7) * rx * 0.18, 1.708, 0.004 + sin(ca + 0.7) * rx * 0.18);
    vector p3 = set(cos(ca + 1.1) * rx * 0.08, 1.714, 0.004 + sin(ca + 1.1) * rx * 0.08);
    add_lock(p0, p1, p2, p3, 0.013, 0.0045, 5);
}}
"""
    )

    wr_xsec = gnode.createNode("attribwrangle", "wr_72j_card_arch")
    wr_xsec.parm("class").set(0)
    wr_xsec.parm("snippet").set(
        """
int prim = addprim(0, "polyline");
vector pts[] = {{-0.5, -0.05, 0.0}, {-0.18, 0.12, 0.0}, {0.18, 0.12, 0.0}, {0.5, -0.05, 0.0}};
for (int i = 0; i < 4; i++) {
    int pt = addpoint(0, pts[i]);
    addvertex(0, prim, pt);
}
"""
    )

    sw = gnode.createNode("sweep::2.0", "sweep_72j_hair")
    sw.setInput(0, wr_guides, 0)
    sw.setInput(1, wr_xsec, 0)
    _set_parm(sw, "surfaceshape", "input")
    _set_parm(sw, "surfacetype", "tris")
    _set_parm(sw, "transformbyattribs", 1)
    _set_parm(sw, "computeuvs", 1)
    _set_parm(sw, "upvectortype", "normal")

    wr_guides.cook(force=True)
    wr_xsec.cook(force=True)
    sw.cook(force=True)
    geo_out = sw.geometry()
    card_pos, card_tris = _extract_geo_mesh(geo_out)
    # Clamp Y strictly inside [1.490, 1.7185] (zero body-morph region & AR7 max_y==1.7200!)
    card_pos[:, 1] = np.clip(card_pos[:, 1], 1.490, 1.7185)

    # Ensure every card triangle winds outward from head center (passes front winding test!)
    tri_ctr = card_pos[card_tris].mean(axis=1) - head_c[None, :]
    e1 = card_pos[card_tris[:, 1]] - card_pos[card_tris[:, 0]]
    e2 = card_pos[card_tris[:, 2]] - card_pos[card_tris[:, 0]]
    fn = np.cross(e1, e2)
    flip = np.sum(fn * tri_ctr, axis=1) < 0.0
    card_tris[flip] = card_tris[flip][:, [0, 2, 1]]

    if geo_out.findPointAttrib("uv") is not None:
        raw_uv = np.array(geo_out.pointFloatAttribValues("uv"), dtype=np.float64).reshape(-1, 3)[:, :2]
        card_uv = np.clip(raw_uv, 0.0, 1.0).astype(np.float32)
    else:
        lv = (
            np.array(geo_out.pointFloatAttribValues("lock_v"), dtype=np.float64)
            if geo_out.findPointAttrib("lock_v") is not None
            else np.linspace(0.0, 1.0, len(card_pos))
        )
        u_col = (np.arange(len(card_pos)) % 4) / 3.0
        card_uv = np.column_stack([u_col, np.clip(lv, 0.0, 1.0)]).astype(np.float32)

    gnode.destroy()
    return hair_dp, card_pos.astype(np.float32), card_uv, card_tris.astype(np.uint16)


def _pack_h22c_blob(
    skin_dp: np.ndarray,
    robe_dp: np.ndarray,
    sash_dp: np.ndarray,
    hair_dp: np.ndarray,
    card_pos: np.ndarray,
    card_uv: np.ndarray,
    card_tris: np.ndarray,
    fields: dict[str, np.ndarray],
    cop_sz: int = 64,
) -> str:
    """Pack Houdini 22 baked 72J sculpts + Groom cards + Copernicus fields into compact zlib+b64 string."""
    buf = bytearray()
    buf.extend(b"H22C")
    buf.extend(
        struct.pack(
            "<8I",
            1,
            len(skin_dp),
            len(robe_dp),
            len(sash_dp),
            len(hair_dp),
            len(card_pos),
            len(card_tris),
            cop_sz,
        )
    )
    for arr in (skin_dp, robe_dp, sash_dp, hair_dp):
        q = np.clip(np.rint(arr / 5e-5), -32767, 32767).astype("<i2")
        buf.extend(q.tobytes())
    buf.extend(card_pos.astype("<f4").tobytes())
    buf.extend(card_uv.astype("<f4").tobytes())
    buf.extend(card_tris.astype("<u2").tobytes())

    silk_w = 0.5 * fields["silk_warp"] + 0.5 * fields["silk_weft"]
    planes = (
        silk_w,
        fields["brocade"],
        fields["hair_strands"],
        1.0 - fields["leather_d1"],
        1.0 - fields["skin_pores"],
    )
    for p in planes:
        r = _resize_f32(p, cop_sz, cop_sz)
        q8 = np.clip(np.rint(r * 255.0), 0, 255).astype(np.uint8)
        buf.extend(q8.tobytes())

    comp = zlib.compress(bytes(buf), level=9)
    return base64.b64encode(comp).decode("ascii")


def _update_gen_72j_script_bake(b64_payload: str) -> None:
    """Write deterministic Houdini 22 bake payload into `tools/gen_chargen_v2_rig_glb.py`."""
    src = GEN_72J_SCRIPT.read_text(encoding="utf-8")
    wrapped = "\n".join(f'    "{b64_payload[i : i + 100]}"' for i in range(0, len(b64_payload), 100))
    replacement = (
        "# HOUDINI22_72J_BAKE_BEGIN\n"
        "_HOUDINI22_BAKED_72J_SCULPT_B64: str = (\n"
        f"{wrapped}\n"
        ")\n"
        "# HOUDINI22_72J_BAKE_END"
    )
    pat = re.compile(r"^# HOUDINI22_72J_BAKE_BEGIN\r?\n.*?^# HOUDINI22_72J_BAKE_END", re.DOTALL | re.MULTILINE)
    if not pat.search(src):
        raise RuntimeError("Missing HOUDINI22_72J_BAKE markers in tools/gen_chargen_v2_rig_glb.py")
    new_src = pat.sub(replacement, src, count=1)
    GEN_72J_SCRIPT.write_text(new_src, encoding="utf-8")


def upgrade_72j_citizen_in_houdini(hou: Any, fields: dict[str, np.ndarray]) -> dict[str, Any]:
    """Run full Houdini 22 Vellum + Facial Sculpt + Groom Hair + Copernicus upgrade on `song_citizen_72j_base.glb`."""
    t0 = time.perf_counter()
    import tools.gen_chargen_v2_rig_glb as g72

    prims = g72.build_song_citizen_primitives(use_houdini22_bake=False)
    skin_pb, robe_pb, sash_pb, _foot_pb, hair_pb = prims

    skin_pos = np.asarray(skin_pb.positions, dtype=np.float64)
    skin_tris = np.asarray(skin_pb.indices, dtype=np.int32).reshape(-1, 3)
    robe_pos = np.asarray(robe_pb.positions, dtype=np.float64)
    robe_tris = np.asarray(robe_pb.indices, dtype=np.int32).reshape(-1, 3)
    sash_pos = np.asarray(sash_pb.positions, dtype=np.float64)
    sash_tris = np.asarray(sash_pb.indices, dtype=np.int32).reshape(-1, 3)
    hair_pos = np.asarray(hair_pb.positions, dtype=np.float64)
    hair_tris = np.asarray(hair_pb.indices, dtype=np.int32).reshape(-1, 3)

    # Inner torso collider shrunk 6% inward from robe so Vellum settles cleanly around torso
    col_pos = robe_pos.copy()
    col_pos[:, 0] *= 0.92
    col_pos[:, 2] *= 0.92

    robe_dp = _cook_72j_vellum_cloth(hou, robe_pos, robe_tris, col_pos, robe_tris, is_sash=False)
    sash_dp = _cook_72j_vellum_cloth(hou, sash_pos, sash_tris, col_pos, robe_tris, is_sash=True)
    skin_dp = _cook_72j_facial_sculpt(hou, skin_pos, skin_tris)
    hair_dp, card_pos, card_uv, card_tris = _cook_72j_groom_hair(hou, hair_pos, hair_tris)

    vellum_rms_mm = float(np.sqrt(np.mean(np.sum(robe_dp ** 2, axis=1))) * 1000.0)
    b64_payload = _pack_h22c_blob(skin_dp, robe_dp, sash_dp, hair_dp, card_pos, card_uv, card_tris, fields, cop_sz=64)
    _update_gen_72j_script_bake(b64_payload)

    # Reload `gen_chargen_v2_rig_glb` to regenerate GLB + M103 audit markdown deterministically!
    importlib.reload(g72)
    g72._HOUDINI22_BAKE_CACHE = None
    rc = g72.main(["--audit"])
    if rc != 0:
        raise RuntimeError(f"gen_chargen_v2_rig_glb --audit returned non-zero ({rc})")

    dt = time.perf_counter() - t0
    sz_kb = CITIZEN_72J_GLB.stat().st_size / 1024.0
    print(
        f"  [baked 72j]    song_citizen_72j_base.glb          {sz_kb:6.1f} KiB | "
        f"vellum={vellum_rms_mm:.2f}mm | groom={len(card_tris)} tris | b64={len(b64_payload)} B | {dt:.2f}s",
        flush=True,
    )
    return {
        "file": CITIZEN_72J_GLB.name,
        "bytes": CITIZEN_72J_GLB.stat().st_size,
        "vellum_rms_mm": round(vellum_rms_mm, 3),
        "groom_card_tris": int(len(card_tris)),
        "bake_b64_bytes": len(b64_payload),
        "elapsed_s": round(dt, 2),
    }


# ---------------------------------------------------------------------------
# Stage 2: Bespoke Houdini 22 SOP Silhouette Resculpts for the 4 Contract B Rigs
# ---------------------------------------------------------------------------


def _build_shaolin_prayer_mala_houdini(
    hou: Any,
    neck_y_mm: float,
    garment_pos_mm: np.ndarray,
    garment_tris: np.ndarray,
) -> tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray, np.ndarray]:
    """Sculpt a 36-bead carved rosewood Shaolin Prayer Mala (`佛珠念珠`) projected FLUSH onto draped chest/collarbones!

    W25-4: Projects every bead center directly onto the actual draped `OuterGarment + SongJiaolingLapel + InnerShirt`
    surface using native Houdini VEX `xyzdist()` + `primuv()` so every bead rests `+2.5..6 mm` flush on the collarbone
    and sternum — ZERO 5–8 cm floating hula-hoop gap, ZERO cloth interpenetration!
    """
    obj = hou.node("/obj")
    if (old := obj.node("shaolin_mala_geo")) is not None:
        old.destroy()
    gnode = obj.createNode("geo", "shaolin_mala_geo")
    for ch in list(gnode.children()):
        ch.destroy()

    ny = neck_y_mm * 0.001
    # Measure actual upper-chest torso center in Z (excluding arms/hands!)
    chest_verts = garment_pos_mm[
        (garment_pos_mm[:, 1] >= neck_y_mm - 280.0)
        & (garment_pos_mm[:, 1] <= neck_y_mm + 20.0)
        & (np.abs(garment_pos_mm[:, 0]) < 150.0)
    ]
    torso_cz = float(np.mean(chest_verts[:, 2])) * 0.001 if len(chest_verts) else -0.055
    torso_fz = float(np.percentile(chest_verts[:, 2], 95.0)) * 0.001 if len(chest_verts) else 0.060
    torso_bz = float(np.percentile(chest_verts[:, 2], 5.0)) * 0.001 if len(chest_verts) else -0.140

    # Stash the actual draped robe+lapel surface mesh + compute smooth outward normals for VEX `xyzdist()` projection!
    st_surf = gnode.createNode("stash", "torso_surface_in")
    g_surf = hou.Geometry()
    _build_hou_mesh(g_surf, garment_pos_mm * 0.001, garment_tris)
    st_surf.parm("stash").set(g_surf)
    surf_nrm = gnode.createNode("normal", "torso_surface_nrm")
    surf_nrm.setInput(0, st_surf, 0)
    _set_parm(surf_nrm, "type", 0)  # smooth point normals

    # 36 heavy monastic beads draped around neck & hanging flush down the sternum
    wr_pts = gnode.createNode("attribwrangle", "wr_mala_points")
    wr_pts.setInput(1, surf_nrm, 0)
    wr_pts.parm("class").set(0)
    wr_pts.parm("snippet").set(
        f"""
float ny = {ny:.6f};
float tcz = {torso_cz:.6f};
float tfz = {torso_fz:.6f};
float tbz = {torso_bz:.6f};
int N = 36;
vector pts[];
float rads[];
resize(pts, N);
resize(rads, N);

// 1. Seed closed catenary collar loop tightly around neck & upper sternum
for (int i = 0; i < N; i++) {{
    float a = float(i) / float(N) * 6.2831853;
    float ca = cos(a);
    float sa = sin(a);
    float front = max(0.0, ca);
    float side_x = sa * (0.095 + 0.016 * front);
    float drop_y = ny - 0.016 - 0.238 * pow(front, 1.32) - 0.020 * (1.0 - abs(ca));
    float target_z = (ca >= 0.0) ? lerp(tcz, tfz + 0.022, ca) : lerp(tcz, tbz - 0.018, -ca);
    float rad = (i == 0) ? 0.0175 : ((i == 1 || i == N - 1) ? 0.0145 : 0.0130);
    pts[i] = set(side_x, drop_y, target_z);
    rads[i] = rad;
}}

// 2. Three passes of native Houdini `xyzdist()` surface projection + periodic cord relaxation!
for (int it = 0; it < 3; it++) {{
    for (int i = 0; i < N; i++) {{
        int prim = -1;
        vector uvw = set(0, 0, 0);
        float d = xyzdist(1, pts[i], prim, uvw);
        if (prim >= 0) {{
            vector hit = primuv(1, "P", prim, uvw);
            vector surf_n = normalize(primuv(1, "N", prim, uvw));
            vector axis_ctr = set(0.0, hit.y - 0.04, tcz);
            vector rad_n = normalize(hit - axis_ctr);
            if (length(rad_n) < 0.1) rad_n = set(0.0, 0.2, 1.0);
            if (dot(surf_n, rad_n) < 0.0) surf_n = -surf_n;
            vector out_n = normalize(0.65 * surf_n + 0.35 * rad_n);
            // Seat bead outer edge proud of draped garment surface (+3.8 mm initial target)
            pts[i] = hit + out_n * (rads[i] + 0.0038);
        }}
    }}
    if (it < 2) {{
        vector nxt[];
        resize(nxt, N);
        for (int i = 0; i < N; i++) {{
            vector prev = pts[(i - 1 + N) % N];
            vector curr = pts[i];
            vector next = pts[(i + 1) % N];
            nxt[i] = 0.22 * prev + 0.56 * curr + 0.22 * next;
        }}
        pts = nxt;
    }}
}}

// 3. Strict 4-pass non-penetration push so EVERY SINGLE BEAD sits cleanly at +2.2..6.5 mm proud
//    of the nearest lapel/shoulder/chest surface (zero burial into saffron robe, zero floating!)
for (int it = 0; it < 4; it++) {{
    for (int i = 0; i < N; i++) {{
        int prim = -1;
        vector uvw = set(0, 0, 0);
        float d = xyzdist(1, pts[i], prim, uvw);
        if (prim >= 0) {{
            vector hit = primuv(1, "P", prim, uvw);
            vector axis_ctr = set(0.0, hit.y - 0.04, tcz);
            vector dir = pts[i] - hit;
            if (length(dir) < 1e-4) dir = hit - axis_ctr;
            dir = normalize(dir);
            if (dot(dir, hit - axis_ctr) < -0.15) dir = normalize(hit - axis_ctr);
            float min_d = rads[i] + 0.0024;
            float max_d = rads[i] + 0.0068;
            if (d < min_d) {{
                pts[i] = hit + dir * (rads[i] + 0.0028);
            }} else if (d > max_d) {{
                pts[i] = hit + dir * (rads[i] + 0.0052);
            }}
        }}
    }}
}}

// 4. Emit flush-seated 36 beads with exact radius `pscale`
for (int i = 0; i < N; i++) {{
    int pt = addpoint(0, pts[i]);
    setpointattrib(0, "pscale", pt, rads[i]);
}}
"""
    )

    sph = gnode.createNode("sphere", "bead_geo")
    _set_parm(sph, "type", "poly")
    _set_parm(sph, "rows", 8)
    _set_parm(sph, "cols", 12)
    _set_parm(sph, "radx", 1.0)
    _set_parm(sph, "rady", 1.0)
    _set_parm(sph, "radz", 1.0)

    ctp = gnode.createNode("copytopoints", "copy_mala_beads")
    ctp.setInput(0, sph, 0)
    ctp.setInput(1, wr_pts, 0)

    wr_pts.cook(force=True)
    sph.cook(force=True)
    ctp.cook(force=True)
    pos_m, tris = _extract_geo_mesh(ctp.geometry())
    pos_mm = pos_m * 1000.0
    nrm = _compute_vertex_normals(pos_mm, tris)
    # Spherical/cylindrical UVs so wood/amber grain wraps cleanly around every bead
    u = (np.arctan2(pos_mm[:, 0], pos_mm[:, 2]) / math.tau + 0.5) * 6.0 % 1.0
    v = ((pos_mm[:, 1] - pos_mm[:, 1].min()) / max(float(np.ptp(pos_mm[:, 1])), 1.0) * 6.0) % 1.0
    uv = np.column_stack([u, v]).astype(np.float32)
    col = np.ones((len(pos_mm), 3), dtype=np.float32)
    gnode.destroy()
    return pos_mm, tris, nrm, uv, col


def _build_bandit_headwrap_houdini(
    hou: Any,
    cornea_y_mm: float,
    cornea_z_mm: float,
    skull_rx_mm: float,
) -> tuple[
    tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray, np.ndarray],
    tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray, np.ndarray],
]:
    """Build sculpted Blackwind Outlaw Knotted Headwrap (`黑风扎巾`) + Trailing Knotted Cloth Tails in Houdini SOPs."""
    obj = hou.node("/obj")
    if (old := obj.node("bandit_wrap_geo")) is not None:
        old.destroy()
    gnode = obj.createNode("geo", "bandit_wrap_geo")
    for ch in list(gnode.children()):
        ch.destroy()

    cy = cornea_y_mm * 0.001
    cz = cornea_z_mm * 0.001 - 0.088
    rx = max(skull_rx_mm * 0.001, 0.086)
    rz = rx * 1.14

    # Part 1 (replaces FutouCrown): Wrapped outlaw brow-band + knotted rear bun
    wr_band = gnode.createNode("attribwrangle", "wr_outlaw_band")
    wr_band.parm("class").set(0)
    wr_band.parm("snippet").set(
        f"""
float cy = {cy:.6f};
float cz = {cz:.6f};
float rx = {rx:.6f};
float rz = {rz:.6f};
int prim = addprim(0, "polyline");
int N = 40;
for (int i = 0; i <= N; i++) {{
    float a = float(i) / float(N) * 6.2831853;
    // Slight heroic martial tilt: sits across upper forehead (+Z), dips lower behind ears/nape (-Z)
    float fold = 1.0 + 0.035 * sin(a * 5.0);
    float px = sin(a) * rx * 1.05 * fold;
    float pz = cz + cos(a) * rz * 1.05 * fold;
    float py = cy + 0.056 + 0.022 * cos(a) + 0.005 * sin(a * 3.0);
    int pt = addpoint(0, set(px, py, pz));
    setpointattrib(0, "pscale", pt, 0.036 + 0.005 * cos(a));
    setpointattrib(0, "N", pt, normalize(set(sin(a), 0.15, cos(a))));
    setpointattrib(0, "up", pt, set(0.0, 1.0, 0.0));
    addvertex(0, prim, pt);
}}
"""
    )
    wr_bx = gnode.createNode("attribwrangle", "wr_band_xsec")
    wr_bx.parm("class").set(0)
    wr_bx.parm("snippet").set(
        """
int prim = addprim(0, "polyline");
vector pts[] = {{0.0, -0.5, 0.0}, {0.22, -0.32, 0.0}, {0.26, 0.0, 0.0}, {0.20, 0.34, 0.0}, {0.0, 0.5, 0.0}, {-0.12, 0.25, 0.0}, {-0.12, -0.25, 0.0}, {0.0, -0.5, 0.0}};
for (int i = 0; i < len(pts); i++) {
    int pt = addpoint(0, pts[i]);
    addvertex(0, prim, pt);
}
"""
    )
    sw_band = gnode.createNode("sweep::2.0", "sweep_band")
    sw_band.setInput(0, wr_band, 0)
    sw_band.setInput(1, wr_bx, 0)
    _set_parm(sw_band, "surfaceshape", "input")
    _set_parm(sw_band, "surfacetype", "tris")
    _set_parm(sw_band, "transformbyattribs", 1)
    _set_parm(sw_band, "upvectortype", "normal")

    # Part 2 (replaces FutouWings): Twin trailing knotted outlaw cloth tails sweeping down back-left!
    wr_tails = gnode.createNode("attribwrangle", "wr_outlaw_tails")
    wr_tails.parm("class").set(0)
    wr_tails.parm("snippet").set(
        f"""
float cy = {cy:.6f};
float cz = {cz:.6f};
float rx = {rx:.6f};
float rz = {rz:.6f};
// Knot anchor at back-left skull
float kx = -rx * 0.42;
float ky = cy + 0.036;
float kz = cz - rz * 1.02;

for (int t_i = 0; t_i < 2; t_i++) {{
    int prim = addprim(0, "polyline");
    float spread = (t_i == 0) ? -0.022 : 0.030;
    float length_t = (t_i == 0) ? 0.22 : 0.175;
    for (int i = 0; i <= 10; i++) {{
        float k = float(i) / 10.0;
        float px = kx + spread * k + 0.018 * sin(k * 3.14159) * (t_i == 0 ? -1.0 : 1.0);
        float py = ky - length_t * pow(k, 1.08);
        float pz = kz - 0.018 * k - 0.016 * sin(k * 3.14159);
        int pt = addpoint(0, set(px, py, pz));
        setpointattrib(0, "pscale", pt, lerp(0.020, 0.028, k));
        setpointattrib(0, "N", pt, normalize(set(-0.3, 0.1, -1.0)));
        setpointattrib(0, "up", pt, normalize(set(-0.3, 0.1, -1.0)));
        addvertex(0, prim, pt);
    }}
}}
"""
    )
    wr_tx = gnode.createNode("attribwrangle", "wr_tail_xsec")
    wr_tx.parm("class").set(0)
    wr_tx.parm("snippet").set(
        """
int prim = addprim(0, "polyline");
vector pts[] = {{-0.5, -0.06, 0.0}, {-0.18, 0.10, 0.0}, {0.18, 0.10, 0.0}, {0.5, -0.06, 0.0}};
for (int i = 0; i < 4; i++) {
    int pt = addpoint(0, pts[i]);
    addvertex(0, prim, pt);
}
"""
    )
    sw_tails = gnode.createNode("sweep::2.0", "sweep_tails")
    sw_tails.setInput(0, wr_tails, 0)
    sw_tails.setInput(1, wr_tx, 0)
    _set_parm(sw_tails, "surfaceshape", "input")
    _set_parm(sw_tails, "surfacetype", "tris")
    _set_parm(sw_tails, "transformbyattribs", 1)
    _set_parm(sw_tails, "upvectortype", "normal")

    for n in (wr_band, wr_bx, sw_band, wr_tails, wr_tx, sw_tails):
        n.cook(force=True)

    def _finish(geo: Any) -> tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray, np.ndarray]:
        pm, tr = _extract_geo_mesh(geo)
        pmm = pm * 1000.0
        nm = _compute_vertex_normals(pmm, tr)
        u = ((np.arctan2(pmm[:, 0], pmm[:, 2] - cz * 1000.0) / math.tau + 0.5) * 4.0) % 1.0
        v = ((pmm[:, 1] - pmm[:, 1].min()) / max(float(np.ptp(pmm[:, 1])), 1.0) * 2.0) % 1.0
        uv = np.column_stack([u, v]).astype(np.float32)
        col = np.ones((len(pmm), 3), dtype=np.float32)
        return pmm, tr, nm, uv, col

    res = (_finish(sw_band.geometry()), _finish(sw_tails.geometry()))
    gnode.destroy()
    return res


def _resculpt_xiongba_imperial_crown_and_pauldrons(hou: Any, ch: Character) -> None:
    """Transform Warlord Hu's rustic helmet into Xiongba's Imperial Golden-Bronze Dragon Coronet + Flared Pauldrons!"""
    cornea_y, cornea_z = ch.cornea
    # 1. Resculpt DoumouDome into an open-brow high Imperial Sovereign Coronet
    if "DoumouDome" in ch.parts:
        pos = ch.attr("DoumouDome").copy()
        tris = ch.tri("DoumouDome")
        # Lift dome crest into towering imperial coronet & open front brow arch so emperor's brow shows fiercely!
        y_rel = np.clip((pos[:, 1] - (cornea_y + 30.0)) / 140.0, 0.0, 1.5)
        front_arch = _smoothstep(cornea_z - 50.0, cornea_z + 15.0, pos[:, 2]) * (1.0 - _smoothstep(35.0, 95.0, np.abs(pos[:, 0])))
        pos[:, 1] += 28.0 * y_rel + 18.0 * front_arch * (1.0 - y_rel * 0.5)
        # Crown radial taper at top into imperial ridge crest
        pos[:, 0] *= 1.0 - 0.14 * np.clip(y_rel - 0.4, 0.0, 1.0)
        pos[:, 2] += 10.0 * front_arch * y_rel
        nrm = _compute_vertex_normals(pos, tris)
        ch.set_attr("DoumouDome", "POSITION", pos * 0.001)
        ch.set_attr("DoumouDome", "NORMAL", nrm)
        if "COLOR_0" not in ch.prim("DoumouDome")["attributes"]:
            ch.set_attr("DoumouDome", "COLOR_0", np.ones((len(pos), 3), dtype=np.float32))

    # 2. Sweep FengchiWings sharply upward into dramatic Imperial Dragon-Wing Crown Prongs!
    if "FengchiWings" in ch.parts:
        pos = ch.attr("FengchiWings").copy()
        tris = ch.tri("FengchiWings")
        ax = np.abs(pos[:, 0])
        wing_t = np.clip((ax - 60.0) / 110.0, 0.0, 1.5)
        pos[:, 1] += 54.0 * wing_t ** 1.15 + 16.0
        pos[:, 0] *= 1.0 + 0.16 * wing_t
        pos[:, 2] -= 18.0 * wing_t
        nrm = _compute_vertex_normals(pos, tris)
        ch.set_attr("FengchiWings", "POSITION", pos * 0.001)
        ch.set_attr("FengchiWings", "NORMAL", nrm)
        if "COLOR_0" not in ch.prim("FengchiWings")["attributes"]:
            ch.set_attr("FengchiWings", "COLOR_0", np.ones((len(pos), 3), dtype=np.float32))

    # 3. Flare Pauldron_L & Pauldron_R into imposing Sovereign Dragon-Wing Shoulder Armor!
    for pname in ("Pauldron_L", "Pauldron_R"):
        if pname not in ch.parts:
            continue
        pos = ch.attr(pname).copy()
        tris = ch.tri(pname)
        sgn = 1.0 if pname.endswith("_L") else -1.0
        out_t = np.clip((sgn * pos[:, 0] - 180.0) / 130.0, 0.0, 1.5)
        pos[:, 0] += sgn * (24.0 * out_t + 8.0)
        pos[:, 1] += 22.0 * out_t ** 1.2 + 8.0
        nrm = _compute_vertex_normals(pos, tris)
        ch.set_attr(pname, "POSITION", pos * 0.001)
        ch.set_attr(pname, "NORMAL", nrm)
        if "COLOR_0" not in ch.prim(pname)["attributes"]:
            ch.set_attr(pname, "COLOR_0", np.ones((len(pos), 3), dtype=np.float32))


def _build_crimson_lady_twin_hairpins_houdini(hou: Any, ch: Character) -> None:
    """Sculpt Twin Chased Silver Phoenix Martial Hairpins (`双银凤钗`) seated FLUSH through `MaidenBun` core in Houdini SOPs!

    W25-4: Replaces overhanging Linwan dangling pendants (`x=±113mm` floating beside bun) with twin sleek tapered
    chased-silver shafts + ornate phoenix-finial pearls piercing directly through `MaidenBun`'s exact centroid —
    ZERO floating tips, `degen=0`, `bad_n=0`!
    """
    if "JadeHairpin" not in ch.parts or "targets" in ch.prim("JadeHairpin"):
        return
    bun_pos = ch.attr("MaidenBun") if "MaidenBun" in ch.parts else ch.attr("SongHairCap")
    bx, by, bz = (float(v) * 0.001 for v in bun_pos.mean(axis=0))
    brx = float(np.percentile(np.abs(bun_pos[:, 0] - bun_pos[:, 0].mean()), 94.0)) * 0.001
    half_len = min(max(brx + 0.022, 0.072), 0.088)

    obj = hou.node("/obj")
    if (old := obj.node("crimson_pins_geo")) is not None:
        old.destroy()
    gnode = obj.createNode("geo", "crimson_pins_geo")
    for ch_n in list(gnode.children()):
        ch_n.destroy()

    # 1. Twin symmetrical tapered silver shafts crossing flush through MaidenBun center at ±22 deg!
    wr_s = gnode.createNode("attribwrangle", "wr_pin_shafts")
    wr_s.parm("class").set(0)
    wr_s.parm("snippet").set(
        f"""
float bx = {bx:.6f};
float by = {by + 0.006:.6f};
float bz = {bz:.6f};
float hl = {half_len:.6f};

for (int side = -1; side <= 1; side += 2) {{
    float s = float(side);
    // Diagonal direction crossing directly through bun core (s*X, +Y tilt, slight forward Z cant)
    vector dir = normalize(set(s * 0.92, 0.36, -0.14));
    vector p_tip = set(bx, by, bz) - dir * (hl * 0.84);
    vector p_head = set(bx, by, bz) + dir * hl;
    int prim = addprim(0, "polyline");
    int segs = 10;
    for (int i = 0; i <= segs; i++) {{
        float t = float(i) / float(segs);
        vector pos = lerp(p_tip, p_head, t);
        int pt = addpoint(0, pos);
        // Tapered needle tip (1.6mm) -> thick chased shaft (3.2mm) -> flared collar (4.8mm)
        float r = (t > 0.88) ? lerp(0.0032, 0.0046, (t - 0.88) / 0.12) : lerp(0.0016, 0.0032, t);
        setpointattrib(0, "pscale", pt, r);
        addvertex(0, prim, pt);
    }}
}}
"""
    )
    wr_px = gnode.createNode("attribwrangle", "wr_pin_xsec")
    wr_px.parm("class").set(0)
    wr_px.parm("snippet").set(
        """
int prim = addprim(0, "polyline");
int M = 10;
for (int i = 0; i <= M; i++) {
    float a = float(i) / float(M) * 6.2831853;
    int pt = addpoint(0, set(cos(a), sin(a), 0.0));
    addvertex(0, prim, pt);
}
"""
    )
    sw = gnode.createNode("sweep::2.0", "sweep_pins")
    sw.setInput(0, wr_s, 0)
    sw.setInput(1, wr_px, 0)
    _set_parm(sw, "surfaceshape", "input")
    _set_parm(sw, "surfacetype", "tris")
    _set_parm(sw, "transformbyattribs", 1)
    _set_parm(sw, "endcaptype", "single")

    # 2. Ornate chased silver phoenix finial spheres seated directly on the two outer shaft heads!
    wr_f = gnode.createNode("attribwrangle", "wr_pin_finials")
    wr_f.parm("class").set(0)
    wr_f.parm("snippet").set(
        f"""
float bx = {bx:.6f};
float by = {by + 0.006:.6f};
float bz = {bz:.6f};
float hl = {half_len:.6f};
for (int side = -1; side <= 1; side += 2) {{
    float s = float(side);
    vector dir = normalize(set(s * 0.92, 0.36, -0.14));
    // Primary finial orb seated flush on shaft head + tiny stepped collar bead right behind it
    int p1 = addpoint(0, set(bx, by, bz) + dir * (hl + 0.0045));
    setpointattrib(0, "pscale", p1, 0.0068);
    int p2 = addpoint(0, set(bx, by, bz) + dir * (hl - 0.0045));
    setpointattrib(0, "pscale", p2, 0.0052);
}}
"""
    )
    sph = gnode.createNode("sphere", "finial_orb")
    _set_parm(sph, "type", "poly")
    _set_parm(sph, "rows", 8)
    _set_parm(sph, "cols", 10)
    ctp = gnode.createNode("copytopoints", "copy_finials")
    ctp.setInput(0, sph, 0)
    ctp.setInput(1, wr_f, 0)

    mrg = gnode.createNode("merge", "merge_pins")
    mrg.setInput(0, sw, 0)
    mrg.setInput(1, ctp, 0)

    for n in (wr_s, wr_px, sw, wr_f, sph, ctp, mrg):
        n.cook(force=True)
    pos_m, tris = _extract_geo_mesh(mrg.geometry())
    pos_mm = pos_m * 1000.0
    nrm = _compute_vertex_normals(pos_mm, tris)
    u = ((pos_mm[:, 0] - pos_mm[:, 0].min()) / max(float(np.ptp(pos_mm[:, 0])), 1.0) * 3.0) % 1.0
    v = ((pos_mm[:, 1] - pos_mm[:, 1].min()) / max(float(np.ptp(pos_mm[:, 1])), 1.0) * 3.0) % 1.0
    uv = np.column_stack([u, v]).astype(np.float32)
    col = np.ones((len(pos_mm), 3), dtype=np.float64)
    head_j = ch.bones.index("Head")
    w = np.zeros((len(pos_mm), len(ch.bones)), dtype=np.float64)
    w[:, head_j] = 1.0
    tan = _compute_vertex_tangents(pos_mm, nrm, uv, tris)
    ch.surface("JadeHairpin", pos_mm, tris, nrm, w, uv=uv, color=col, tangent=tan)
    gnode.destroy()


def _cook_archetype_groom_addon(
    hou: Any,
    ch: Character,
    mode: str,
) -> int:
    """Sculpt archetype-specific Groom locks (Xiongba emperor beard/mane, Crimson Lady locks, Bandit wild tufts, Shaolin shaved)."""
    if "SongHairCap" not in ch.parts or "targets" in ch.prim("SongHairCap"):
        return 0
    cornea_y, cornea_z = ch.cornea
    cap_pos = ch.attr("SongHairCap")
    cap_tris = ch.tri("SongHairCap")

    # Shaolin Abbot: cleanly collapse SongHairCap & SongFacialHair deep inside cranium center (100% clean-shaven sage!)
    if mode == "shaolin_shaved":
        head_c = np.array([0.0, cornea_y + 12.0, cornea_z - 96.0], dtype=np.float64)
        recessed = head_c[None, :] + (cap_pos - head_c[None, :]) * 0.06
        ch.set_attr("SongHairCap", "POSITION", recessed * 0.001)
        ch.set_attr("SongHairCap", "NORMAL", _compute_vertex_normals(recessed, cap_tris))
        if "COLOR_0" not in ch.prim("SongHairCap")["attributes"]:
            ch.set_attr("SongHairCap", "COLOR_0", np.ones((len(recessed), 3), dtype=np.float32))
        if "SongFacialHair" in ch.parts:
            fh = ch.attr("SongFacialHair").copy()
            # Keep all 18 morph targets intact for `Model::Su` parity while collapsing cleanly inside skull core!
            fh_c = np.array([0.0, cornea_y - 35.0, cornea_z - 90.0], dtype=np.float64)
            fh_in = fh_c[None, :] + (fh - fh_c[None, :]) * 0.06
            ch.set_attr("SongFacialHair", "POSITION", fh_in * 0.001)
            ch.set_attr("SongFacialHair", "NORMAL", _compute_vertex_normals(fh_in, ch.tri("SongFacialHair")))
        return 0

    # Crimson Lady: strip M131's overhanging Groom cards (`1,032` tris on Linwan `17,850` total) so front side-locks
    # never poke into her dark `SongBeiziLapels` collar scarf!
    cap_w = ch.bind("SongHairCap")
    cap_uv = ch.read(ch.prim("SongHairCap")["attributes"]["TEXCOORD_0"])
    cap_col = (
        ch.attr("SongHairCap", "COLOR_0")
        if "COLOR_0" in ch.prim("SongHairCap")["attributes"]
        else np.ones((len(cap_pos), 3), dtype=np.float64)
    )
    if mode == "crimson_wuxia" and len(cap_tris) == 17850:
        cap_tris = cap_tris[:-1032]
        base_n = int(cap_tris.max()) + 1
        cap_pos = cap_pos[:base_n]
        cap_w = cap_w[:base_n]
        cap_uv = cap_uv[:base_n]
        cap_col = cap_col[:base_n]

    # Bandit Raider: tuck any tall topknot/crown hair strands neatly under the knotted headwrap!
    if mode == "bandit_wild":
        cap_pos = cap_pos.copy()
        crown_hi = cap_pos[:, 1] > (cornea_y + 82.0)
        if np.any(crown_hi):
            cap_pos[crown_hi, 1] = cornea_y + 82.0 + (cap_pos[crown_hi, 1] - (cornea_y + 82.0)) * 0.12
            cap_pos[crown_hi, 0] *= 0.88
            cap_pos[crown_hi, 2] = (cornea_z - 88.0) + (cap_pos[crown_hi, 2] - (cornea_z - 88.0)) * 0.88

    # For Xiongba / Crimson Lady / Bandit Raider: add bespoke Houdini `sweep::2.0` Groom locks cleanly!
    obj = hou.node("/obj")
    if (old := obj.node("groom_w24_geo")) is not None:
        old.destroy()
    gnode = obj.createNode("geo", "groom_w24_geo")
    for ch_n in list(gnode.children()):
        ch_n.destroy()

    cy_m = cornea_y * 0.001
    cz_m = cornea_z * 0.001
    rx = float(np.percentile(np.abs(cap_pos[:, 0]), 95.0)) * 0.001
    bz = float(np.percentile(cap_pos[:, 2], 6.0)) * 0.001
    mode_id = {"xiongba_emperor": 1, "crimson_wuxia": 2, "bandit_wild": 3}[mode]

    wr_g = gnode.createNode("attribwrangle", "wr_w24_groom")
    wr_g.parm("class").set(0)
    wr_g.parm("snippet").set(
        f"""
float cy = {cy_m:.6f};
float cz = {cz_m:.6f};
float rx = {rx:.6f};
float bz = {bz:.6f};
int mode = {mode_id};

function void add_lock(vector p0; vector p1; vector p2; vector p3; float w_root; float w_tip; int segs) {{
    int prim = addprim(0, "polyline");
    vector ctr = set(0.0, {cy_m + 0.02:.6f}, {cz_m - 0.085:.6f});
    for (int i = 0; i <= segs; i++) {{
        float t = float(i) / float(segs);
        float it = 1.0 - t;
        vector pos = it*it*it*p0 + 3.0*it*it*t*p1 + 3.0*it*t*t*p2 + t*t*t*p3;
        int pt = addpoint(0, pos);
        float w = lerp(w_root, w_tip, pow(t, 1.35)) * (0.68 + 0.32 * sin(min(t * 2.5, 1.0) * 1.5707));
        setpointattrib(0, "pscale", pt, max(0.0024, w));
        vector out_n = normalize(pos - ctr);
        setpointattrib(0, "N", pt, out_n);
        setpointattrib(0, "up", pt, out_n);
        setpointattrib(0, "lock_v", pt, t);
        addvertex(0, prim, pt);
    }}
}}

if (mode == 1) {{
    // Xiongba: Majestic Sovereign Chest-Length Imperial Beard (`霸王长髯`, 5 heavy ribbons) + Flowing Back Mane (8 locks)
    for (int g = -2; g <= 2; g++) {{
        float fg = float(g) * 0.011;
        float drop_g = 0.210 - abs(float(g)) * 0.022;
        vector b0 = set(fg, cy - 0.105, cz - 0.002 - abs(fg) * 0.30);
        vector b1 = set(fg * 1.15, cy - 0.105 - drop_g * 0.35, cz + 0.010 - abs(fg) * 0.25);
        vector b2 = set(fg * 1.20, cy - 0.105 - drop_g * 0.72, cz + 0.014 - abs(fg) * 0.20);
        vector b3 = set(fg * 0.95, cy - 0.105 - drop_g, cz + 0.006 - abs(fg) * 0.15);
        add_lock(b0, b1, b2, b3, 0.015, 0.0042, 7);
    }}
    for (int b = 0; b < 8; b++) {{
        float u = -1.0 + 2.0 * (float(b) / 7.0);
        float ang = u * 1.08;
        float x0 = sin(ang) * rx * 0.94;
        float z0 = (bz + 0.012) + (1.0 - cos(ang)) * 0.045;
        float y0 = cy + 0.022 - 0.015 * abs(u);
        float len_b = 0.29 * (1.0 - 0.16 * abs(u));
        vector p0 = set(x0, y0 + 0.015, z0 + 0.004);
        vector p1 = set(x0 * 1.06, y0 - len_b * 0.32, z0 - 0.016);
        vector p2 = set(x0 * 1.14, y0 - len_b * 0.70, z0 - 0.028);
        vector p3 = set(x0 * 1.18, y0 - len_b, z0 - 0.020);
        add_lock(p0, p1, p2, p3, 0.021, 0.0048, 7);
    }}
}} else if (mode == 2) {{
    // W25-4 Crimson Lady: Flush cheek-hugging side-locks stopping ABOVE her collar scarf (zero scarf clipping!)
    // + delicate forehead hairline wisps + flowing back-only assassin cascade clearing OuterGarment!
    for (int side = -1; side <= 1; side += 2) {{
        float s = float(side);
        for (int k = 0; k < 3; k++) {{
            float fk = float(k) / 2.0;
            float x0 = s * rx * lerp(0.76, 0.88, fk);
            float y0 = cy + 0.044 - 0.010 * fk;
            float z0 = cz - 0.024 - 0.036 * fk;
            // Stop cleanly above collar scarf (`y >= cy - 0.088` = 1428 mm > 1415 mm collar top!)
            float drop_l = 0.086 + 0.016 * fk;
            vector p0 = set(x0, y0, z0);
            vector p1 = set(x0 + s * 0.004, y0 - drop_l * 0.35, z0 - 0.006);
            vector p2 = set(x0 + s * 0.002, y0 - drop_l * 0.72, z0 - 0.016);
            vector p3 = set(x0 - s * 0.002, y0 - drop_l, z0 - 0.024);
            add_lock(p0, p1, p2, p3, 0.013, 0.0034, 6);
        }}
    }}
    // Soft forehead hairline wisps
    for (int f = 0; f < 4; f++) {{
        float u = -1.0 + 2.0 * (float(f) / 3.0);
        float x0 = u * rx * 0.62;
        float y0 = cy + 0.068 - 0.008 * abs(u);
        float z0 = cz - 0.008 - 0.018 * u * u;
        float drop_f = 0.028 + 0.008 * abs(u);
        float sw_x = (u >= 0.0 ? 1.0 : -1.0) * (0.014 + 0.006 * abs(u));
        add_lock(
            set(x0, y0 + 0.008, z0 - 0.006),
            set(x0 + sw_x * 0.35, y0 - drop_f * 0.30, z0 + 0.003),
            set(x0 + sw_x * 0.75, y0 - drop_f * 0.72, z0 + 0.001),
            set(x0 + sw_x * 1.05, y0 - drop_f, z0 - 0.006),
            0.010, 0.0024, 5
        );
    }}
    // Flowing back-only assassin locks clearing rear collar & shoulders cleanly
    for (int b = 0; b < 6; b++) {{
        float u = -1.0 + 2.0 * (float(b) / 5.0);
        float ang = u * 0.85;
        float x0 = sin(ang) * rx * 0.84;
        float z0 = (bz + 0.008) + (1.0 - cos(ang)) * 0.032;
        float y0 = cy + 0.018;
        float len_b = 0.24 * (1.0 - 0.14 * abs(u));
        vector p0 = set(x0, y0 + 0.010, z0);
        vector p1 = set(x0 * 1.05, y0 - len_b * 0.32, z0 - 0.020);
        vector p2 = set(x0 * 1.12, y0 - len_b * 0.70, z0 - 0.034);
        vector p3 = set(x0 * 1.16, y0 - len_b, z0 - 0.030);
        add_lock(p0, p1, p2, p3, 0.018, 0.0040, 7);
    }}
}} else {{
    // Bandit Raider: Wild tangled outlaw tufts escaping below knotted headwrap (6 front/side + 6 spiky nape locks)
    for (int f = 0; f < 6; f++) {{
        float u = -1.0 + 2.0 * (float(f) / 5.0);
        float x0 = u * rx * 0.84;
        float y0 = cy + 0.056 - 0.012 * abs(u);
        float z0 = cz - 0.004 - 0.032 * u * u;
        float drop_f = 0.068 + 0.034 * abs(u);
        float sw = (u >= 0.0 ? 1.0 : -1.0) * (0.016 + 0.012 * abs(u));
        vector p0 = set(x0, y0 + 0.010, z0 - 0.004);
        vector p1 = set(x0 + sw * 0.40, y0 - drop_f * 0.35, z0 + 0.006);
        vector p2 = set(x0 + sw * 0.82, y0 - drop_f * 0.72, z0 + 0.003);
        vector p3 = set(x0 + sw * 1.15, y0 - drop_f, z0 - 0.006);
        add_lock(p0, p1, p2, p3, 0.013, 0.0032, 6);
    }}
    for (int b = 0; b < 6; b++) {{
        float u = -1.0 + 2.0 * (float(b) / 5.0);
        float ang = u * 1.05;
        float x0 = sin(ang) * rx * 0.92;
        float z0 = (bz + 0.012) + (1.0 - cos(ang)) * 0.042;
        float y0 = cy + 0.025;
        float len_b = 0.145 + 0.025 * sin(float(b) * 2.1);
        vector p0 = set(x0, y0 + 0.012, z0 + 0.004);
        vector p1 = set(x0 * 1.08, y0 - len_b * 0.34, z0 - 0.014);
        vector p2 = set(x0 * 1.16, y0 - len_b * 0.72, z0 - 0.026);
        vector p3 = set(x0 * 1.22, y0 - len_b, z0 - 0.020);
        add_lock(p0, p1, p2, p3, 0.017, 0.0040, 6);
    }}
}}
"""
    )

    wr_x = gnode.createNode("attribwrangle", "wr_w24_arch")
    wr_x.parm("class").set(0)
    wr_x.parm("snippet").set(
        """
int prim = addprim(0, "polyline");
vector pts[] = {{-0.5, -0.05, 0.0}, {-0.18, 0.12, 0.0}, {0.18, 0.12, 0.0}, {0.5, -0.05, 0.0}};
for (int i = 0; i < 4; i++) {
    int pt = addpoint(0, pts[i]);
    addvertex(0, prim, pt);
}
"""
    )
    sw = gnode.createNode("sweep::2.0", "sweep_w24_groom")
    sw.setInput(0, wr_g, 0)
    sw.setInput(1, wr_x, 0)
    _set_parm(sw, "surfaceshape", "input")
    _set_parm(sw, "surfacetype", "tris")
    _set_parm(sw, "transformbyattribs", 1)
    _set_parm(sw, "computeuvs", 1)
    _set_parm(sw, "upvectortype", "normal")

    wr_g.cook(force=True)
    wr_x.cook(force=True)
    sw.cook(force=True)
    geo_out = sw.geometry()
    c_pos_m, c_tris = _extract_geo_mesh(geo_out)
    c_pos = c_pos_m * 1000.0
    c_nrm = _compute_vertex_normals(c_pos, c_tris)
    lv = (
        np.array(geo_out.pointFloatAttribValues("lock_v"), dtype=np.float64)
        if geo_out.findPointAttrib("lock_v") is not None
        else np.linspace(0.0, 1.0, len(c_pos))
    )
    c_uv = np.column_stack([(np.arange(len(c_pos)) % 4) / 3.0, np.clip(lv, 0.0, 1.0)]).astype(np.float32)
    root_ao = 0.70 + 0.30 * _smoothstep(0.0, 0.35, c_uv[:, 1])
    c_col = np.repeat(root_ao[:, None], 3, axis=-1).astype(np.float32)
    gnode.destroy()

    cap_nrm = _compute_vertex_normals(cap_pos, cap_tris)
    head_j = ch.bones.index("Head")
    c_w = np.zeros((len(c_pos), len(ch.bones)), dtype=np.float64)
    c_w[:, head_j] = 1.0

    all_p = np.vstack([cap_pos, c_pos])
    all_t = np.vstack([cap_tris, c_tris + len(cap_pos)])
    all_n = np.vstack([cap_nrm, c_nrm])
    all_w = np.vstack([cap_w, c_w])
    all_uv = np.vstack([cap_uv, c_uv])
    all_col = np.vstack([cap_col, c_col])
    all_tan = _compute_vertex_tangents(all_p, all_n, all_uv, all_t)
    ch.surface("SongHairCap", all_p, all_t, all_n, all_w, uv=all_uv, color=all_col, tangent=all_tan)
    return int(len(c_tris))


def _paint_special_face_details(
    base_rgb: np.ndarray,
    art: dict[str, Any],
) -> np.ndarray:
    """Paint authentic Shaolin 6-dot incense ordination marks (`戒疤`) or Crimson Lady vermilion lips on skin albedo."""
    out = base_rgb.astype(np.float32).copy()
    h, w, _ = out.shape
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    u = (xx + 0.5) / float(w)
    v = (yy + 0.5) / float(h)
    if art.get("ordination_dots"):
        # Authentic 2x3 horizontal Shaolin forehead incense ordination marks (`六点戒疤`) at measured forehead UV `v~0.068..0.095`!
        dots = [
            (0.455, 0.068),
            (0.500, 0.065),
            (0.545, 0.068),
            (0.458, 0.094),
            (0.500, 0.091),
            (0.542, 0.094),
        ]
        for du, dv in dots:
            r2 = ((u - du) / 0.0095) ** 2 + ((v - dv) / 0.0075) ** 2
            m = np.exp(-r2)
            out = out * (1.0 - 0.62 * m[:, :, None]) + np.array([112.0, 68.0, 38.0], dtype=np.float32) * (0.62 * m[:, :, None])
        # Subtle warm sunlit elder monk complexion boost across head UV
        out = np.clip(out * np.array([1.03, 0.99, 0.95], dtype=np.float32)[None, None, :], 0.0, 255.0)
    if art.get("crimson_lips"):
        lip = np.exp(-(((u - 0.50) / 0.048) ** 2 + ((v - 0.454) / 0.014) ** 2))
        out = out * (1.0 - 0.46 * lip[:, :, None]) + np.array([168.0, 38.0, 42.0], dtype=np.float32) * (0.46 * lip[:, :, None])
    return np.clip(out, 0.0, 255.0).astype(np.uint8)


def _build_brigandine_triplet(fields: dict[str, np.ndarray], art: dict[str, Any], size: int = 128) -> tuple[bytes, bytes, bytes]:
    """Fine-grained weathered brigandine leather + chased iron rivets for Blackwind Bandit Raider (W25-4: zero volcanic rock!)."""
    d1 = _resize_f32(fields["leather_d1"], size, size)
    cr = _resize_f32(fields["leather_cr"], size, size)
    warp = _resize_f32(fields["silk_warp"], size, size)
    weft = _resize_f32(fields["silk_weft"], size, size)
    yy, xx = np.mgrid[0:size, 0:size].astype(np.float32)
    # Crisp forged iron-rivet studs on brigandine grid
    ru = ((xx / float(size) * 8.0) % 1.0) - 0.5
    rv = ((yy / float(size) * 8.0) % 1.0) - 0.5
    stud = 1.0 - _smoothstep(0.075, 0.13, np.hypot(ru, rv))
    pebble = 1.0 - _smoothstep(0.0, 0.78, d1)
    fine_weave = 0.5 * warp + 0.5 * weft
    # Fine tight leather/hemp grain (eliminates coarse deep cellular Worley craters -> zero popcorn up close!)
    h = np.clip(0.45 + 0.16 * pebble + 0.12 * fine_weave + 0.08 * cr + 0.28 * stud, 0.0, 1.0)
    base = np.asarray(art["outer_rgb"], dtype=np.float32)[None, None, :] * (0.86 + 0.24 * h[:, :, None])
    iron_col = np.array([138.0, 128.0, 114.0], dtype=np.float32)[None, None, :]
    base = base * (1.0 - stud[:, :, None]) + iron_col * stud[:, :, None]
    ao = np.clip(0.84 + 0.14 * pebble + 0.02 * fine_weave, 0.68, 1.0)
    rough = np.clip((0.58 + 0.16 * (1.0 - pebble)) * (1.0 - stud) + 0.28 * stud, 0.24, 0.86)
    # Studs carry crisp metallic iron highlight while keeping mean metallic low (< 0.12)
    metal = np.clip(stud * 0.86, 0.0, 0.90)
    nrm = _height_to_normal_rgb(h, strength=1.05)
    orm = np.stack([ao * 255.0, rough * 255.0, metal * 255.0], axis=-1)
    return _encode_png_compact(base), _encode_png_compact(nrm), _encode_png_compact(orm)


def cook_contract_b_character(
    hou: Any,
    role_key: str,
    fields: dict[str, np.ndarray],
    shared_cache: dict[str, tuple[bytes, bytes, bytes]],
    out_dir: Path,
) -> dict[str, Any]:
    """Bake one self-contained 1-buffer Contract B Boss/Bandit GLB with exact base skeleton/morph parity."""
    t0 = time.perf_counter()
    art = CONTRACT_B_SPECS[role_key]
    base_role = str(art["base_role"])
    print(f"  [cooking W24]  {role_key} (base={base_role} -> Model::{art['model_parity']})", flush=True)
    ch = Character.read_fitted(base_role)

    # 1. Bespoke Houdini 22 SOP Silhouette Resculpt BEFORE Vellum/PBR!
    cornea_y, cornea_z = ch.cornea
    if role_key == "boss_xiongba":
        _resculpt_xiongba_imperial_crown_and_pauldrons(hou, ch)
    elif role_key == "boss_crimson_lady":
        _build_crimson_lady_twin_hairpins_houdini(hou, ch)
    elif role_key == "npc_bandit_raider":
        skull_rx = float(np.percentile(np.abs(ch.attr("SongHairCap")[:, 0]), 96.0))
        (bp, bt, bn, buv, bcol), (tp, tt, tn, tuv, tcol) = _build_bandit_headwrap_houdini(hou, cornea_y, cornea_z, skull_rx)
        head_j = ch.bones.index("Head")
        if "FutouCrown" in ch.parts:
            bw = np.zeros((len(bp), len(ch.bones)), dtype=np.float64)
            bw[:, head_j] = 1.0
            ch.surface("FutouCrown", bp, bt, bn, bw, uv=buv, color=bcol, tangent=_compute_vertex_tangents(bp, bn, buv, bt))
        if "FutouWings" in ch.parts:
            tw = np.zeros((len(tp), len(ch.bones)), dtype=np.float64)
            tw[:, head_j] = 1.0
            ch.surface("FutouWings", tp, tt, tn, tw, uv=tuv, color=tcol, tangent=_compute_vertex_tangents(tp, tn, tuv, tt))

    # 2. Facial Anatomy Sculpt on BodyMesh (exact vertex count & morph targets preserved!)
    body_pos = ch.attr("BodyMesh")
    body_tris = ch.tri("BodyMesh")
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
    # Shaolin Abbot: clear hm08's dark hair-shadow vertex colors on the bare shaved scalp so his cranium glows warm skin!
    if role_key == "boss_shaolin_abbot" and "COLOR_0" in ch.prim("BodyMesh")["attributes"]:
        bcol = ch.attr("BodyMesh", "COLOR_0").copy()
        head_mask = (sculpted_body[:, 1] > cornea_y + 18.0) | (
            (sculpted_body[:, 1] > cornea_y - 65.0) & (sculpted_body[:, 2] < cornea_z - 50.0)
        )
        luma = bcol[:, 0] * 0.30 + bcol[:, 1] * 0.59 + bcol[:, 2] * 0.11
        dark_scalp = head_mask & (luma < 0.58)
        # Smooth warm shaved-head skin tint matching forehead COLOR_0 `[0.66, 0.64, 0.61]`
        target_col = np.array([0.66, 0.635, 0.605], dtype=np.float64)
        blend = np.clip((0.58 - luma) / 0.38, 0.0, 1.0) * dark_scalp.astype(np.float64)
        bcol = bcol * (1.0 - blend[:, None]) + target_col[None, :] * blend[:, None]
        ch.set_attr("BodyMesh", "COLOR_0", np.clip(bcol, 0.0, 1.0))

    # 3. Vellum 10-frame Cloth Draping on OuterGarment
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
        if "COLOR_0" in ch.prim("OuterGarment")["attributes"]:
            col0 = ch.attr("OuterGarment", "COLOR_0")
            ch.set_attr("OuterGarment", "COLOR_0", np.clip(col0 * fold_ao[:, None], 0.0, 1.0))

    # 3b. W25-4 Shaolin Abbot: project 36-bead Prayer Mala FLUSH onto final Vellum-draped chest & collarbones!
    if role_key == "boss_shaolin_abbot" and "DongpoJin" in ch.parts:
        neck_y = cornea_y - 160.0
        g_parts_p, g_parts_t = [], []
        v_off = 0
        for gname in ("OuterGarment", "SongJiaolingLapel", "InnerShirt"):
            if gname in ch.parts:
                gp = ch.attr(gname)
                gt = ch.tri(gname)
                g_parts_p.append(gp)
                g_parts_t.append(gt + v_off)
                v_off += len(gp)
        surf_p = np.vstack(g_parts_p) if g_parts_p else sculpted_body
        surf_t = np.vstack(g_parts_t) if g_parts_t else body_tris
        mp, mt, mn, muv, mcol = _build_shaolin_prayer_mala_houdini(hou, neck_y, surf_p, surf_t)
        chest_j = ch.bones.index("Spine2") if "Spine2" in ch.bones else ch.bones.index("Chest")
        mw = np.zeros((len(mp), len(ch.bones)), dtype=np.float64)
        mw[:, chest_j] = 1.0
        mtan = _compute_vertex_tangents(mp, mn, muv, mt)
        ch.surface("DongpoJin", mp, mt, mn, mw, uv=muv, color=mcol, tangent=mtan)

    # 4. Bespoke Groom hair cards (or clean-shaven recess on Shaolin Abbot!)
    groom_tris = _cook_archetype_groom_addon(hou, ch, str(art["groom_mode"]))
    _ensure_uv0_on_all_meshes(ch)

    # 5. Bind 100% Copernicus 2.0 PBR (`baseColor + normal + ORM + occlusion`) on EVERY material!
    tex_dedup: dict[bytes, int] = {}

    def _get_shared(key: str, builder: Any) -> tuple[bytes, bytes, bytes]:
        if key not in shared_cache:
            shared_cache[key] = builder()
        return shared_cache[key]

    hair_pack = _get_shared(f"hair_{art['hair_tone']}", lambda: _build_hair_triplet(fields, art["hair_tone"], size=64))
    metal_pack = _get_shared(f"metal_{art['metal_tone']}", lambda: _build_metal_triplet(fields, art["metal_tone"], size=64))
    jade_pack = (
        metal_pack
        if role_key == "boss_crimson_lady"
        else _get_shared("jade_celadon", lambda: _build_jade_triplet(fields, size=64))
    )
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
    zanhua_pack = _build_fabric_triplet(
        fields,
        (162, 22, 28) if role_key == "boss_crimson_lady" else (196, 98, 106),
        brocade_rgb=(234, 194, 104),
        brocade_metal=0.78,
        brocade_blend=0.42,
        rough_lo=0.44,
        rough_hi=0.62,
        size=64,
    )

    # W25-4: Soften dark cloth weave normal bump (~0.40x) on Bandit Raider so dark brigandine/hemp reads fine-woven!
    dark_fine = role_key == "npc_bandit_raider"
    cw_mul = 0.40 if dark_fine else 1.0
    cn_scale = 0.44 if dark_fine else 1.00
    c_occ = 0.56 if dark_fine else 0.85

    if art.get("outer_is_brigandine"):
        outer_pack = _build_brigandine_triplet(fields, art, size=128)
    else:
        outer_pack = _build_fabric_triplet(
            fields,
            art["outer_rgb"],
            brocade_rgb=art["outer_brocade_rgb"],
            brocade_metal=art["outer_brocade_metal"],
            brocade_blend=0.28,
            rough_lo=0.62,
            rough_hi=0.78,
            weave_strength=2.3 * cw_mul,
            size=128,
        )
    trim_pack = _build_fabric_triplet(
        fields,
        art["trim_rgb"],
        brocade_rgb=art["trim_brocade_rgb"],
        brocade_metal=art["trim_metal"],
        brocade_blend=0.52,
        rough_lo=0.56,
        rough_hi=0.72,
        weave_strength=2.5 * cw_mul,
        size=64,
    )
    if role_key == "boss_shaolin_abbot":
        # Carved rosewood & amber-lacquer prayer mala beads!
        cap_pack = _build_leather_triplet(fields, art["cap_rgb"], size=64)
    elif role_key == "boss_xiongba":
        cap_pack = metal_pack
    else:
        cap_pack = _build_fabric_triplet(
            fields,
            art["cap_rgb"],
            brocade_rgb=art["trim_brocade_rgb"],
            brocade_metal=0.55,
            brocade_blend=0.22,
            rough_lo=0.72,
            rough_hi=0.88,
            weave_strength=2.4 * cw_mul,
            size=64,
        )

    inner_pack = _build_fabric_triplet(fields, art["inner_rgb"], rough_lo=0.72, rough_hi=0.84, weave_strength=2.0 * cw_mul, size=64)
    trouser_pack = _build_fabric_triplet(fields, art["trouser_rgb"], rough_lo=0.76, rough_hi=0.88, weave_strength=2.2 * cw_mul, size=64)
    hemp_pack = _build_fabric_triplet(fields, art["hemp_rgb"], rough_lo=0.82, rough_hi=0.92, weave_strength=2.8 * cw_mul, size=64)
    mantle_pack = _build_fabric_triplet(
        fields,
        art["mantle_rgb"],
        brocade_rgb=art["mantle_edge_rgb"],
        brocade_metal=0.78,
        brocade_blend=0.28,
        rough_lo=0.64,
        rough_hi=0.80,
        weave_strength=2.2 * cw_mul,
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
                ex_bc = _paint_special_face_details(ex_bc, art)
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
            _attach_pbr_triplet(ch, mi, f"{role_key}_cap", *cap_pack, normal_scale=cn_scale, occlusion_strength=c_occ, cache=tex_dedup)
            if role_key == "npc_bandit_raider":
                mat["doubleSided"] = True
        elif "outer" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_outer", *outer_pack, normal_scale=cn_scale, occlusion_strength=c_occ, cache=tex_dedup)
        elif "trim" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_trim", *trim_pack, normal_scale=cn_scale, occlusion_strength=c_occ, cache=tex_dedup)
        elif "inner" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_inner", *inner_pack, normal_scale=cn_scale, occlusion_strength=c_occ, cache=tex_dedup)
        elif "trouser" in low or "skirt" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_trouser", *trouser_pack, normal_scale=cn_scale, occlusion_strength=c_occ, cache=tex_dedup)
        elif "hemp" in low or "apron" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_hemp", *hemp_pack, normal_scale=cn_scale, occlusion_strength=c_occ, cache=tex_dedup)
        elif "mantle" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_mantle", *mantle_pack, normal_scale=cn_scale, occlusion_strength=c_occ, cache=tex_dedup)
        elif "sole" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_sole", *sole_pack, normal_scale=1.00, occlusion_strength=0.85, cache=tex_dedup)
        elif "boot" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_boot", *boot_pack, normal_scale=1.05, occlusion_strength=0.85, cache=tex_dedup)
        elif "leather" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_leather", *leather_pack, normal_scale=1.05, occlusion_strength=0.85, cache=tex_dedup)
        elif "bronze" in low or "armor" in low or "doumou" in low or "metal" in low or "iron" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_metal", *metal_pack, normal_scale=1.05, occlusion_strength=0.90, cache=tex_dedup)
        elif "jade" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_jade", *jade_pack, normal_scale=0.80, occlusion_strength=0.75, cache=tex_dedup)
            if role_key == "boss_crimson_lady":
                # Truthfully label chased silver phoenix hairpins (metallic=0.88) rather than dielectric Jade!
                mat["name"] = mname.replace("GLTF_Jade_", "GLTF_SilverPin_")
        elif "teeth" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_teeth", *teeth_pack, normal_scale=0.50, occlusion_strength=0.60, cache=tex_dedup)
        elif "tongue" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_tongue", *tongue_pack, normal_scale=0.50, occlusion_strength=0.70, cache=tex_dedup)
        elif "zanhua" in low:
            _attach_pbr_triplet(ch, mi, f"{role_key}_zanhua", *zanhua_pack, normal_scale=0.95, occlusion_strength=0.80, cache=tex_dedup)
        else:
            _attach_pbr_triplet(ch, mi, f"{role_key}_m{mi}", *trim_pack, normal_scale=1.00, occlusion_strength=0.85, cache=tex_dedup)

    _prune_unused_images_and_textures(ch)
    ch.compact()
    stem = f"song_{role_key}_27j"
    glb_bytes = _pack_self_contained_glb(ch, stem)
    out_path = out_dir / f"{stem}_fit.glb"
    out_path.write_bytes(glb_bytes)
    dt = time.perf_counter() - t0
    print(
        f"  [baked W24]    {out_path.name:36s} {len(glb_bytes) / 1024.0:6.1f} KiB | "
        f"mats={len(ch.doc['materials'])}/{len(ch.doc['materials'])} | "
        f"vellum={vellum_rms_mm:.2f}mm | groom_add={groom_tris} tris | {dt:.2f}s",
        flush=True,
    )
    return {
        "role": role_key,
        "base_role": base_role,
        "model_parity": art["model_parity"],
        "file": out_path.name,
        "bytes": len(glb_bytes),
        "materials": len(ch.doc["materials"]),
        "vellum_rms_mm": round(vellum_rms_mm, 3),
        "groom_add_tris": groom_tris,
        "elapsed_s": round(dt, 2),
    }


def _update_manifest_with_contract_b(out_dir: Path) -> None:
    """Append/update the 4 Contract B bespoke Boss & Bandit entries in `m38_characters_manifest.json`."""
    rows: list[dict[str, Any]] = json.loads(MANIFEST_PATH.read_text(encoding="utf-8")) if MANIFEST_PATH.is_file() else []
    by_stem = {r["stem"]: r for r in rows}

    meta_map = {
        "boss_xiongba": ("boss_xiongba_sovereign", 1.91, "song_warlord_hu_27j"),
        "boss_shaolin_abbot": ("boss_shaolin_abbot", 1.76, "song_scholar_su_27j"),
        "boss_crimson_lady": ("boss_crimson_lady", 1.625, "song_heroine_linwan_27j"),
        "npc_bandit_raider": ("npc_bandit_raider", 1.83, "song_constable_zhan_27j"),
    }
    for role in CONTRACT_B_ROLES:
        stem = f"song_{role}_27j"
        fpath = out_dir / f"{stem}_fit.glb"
        if not fpath.is_file():
            continue
        archetype_label, stature_m, base_stem = meta_map[role]
        base_entry = copy.deepcopy(by_stem.get(base_stem, {}))
        doc, _ = _read_glb_for_preview(fpath)
        total_v = sum(doc["accessors"][pr["attributes"]["POSITION"]]["count"] for m in doc["meshes"] for pr in m["primitives"])
        total_t = sum(doc["accessors"][pr["indices"]]["count"] // 3 for m in doc["meshes"] for pr in m["primitives"])
        entry = {
            "stem": stem,
            "archetype": archetype_label,
            "stature_m": stature_m,
            "base_rig_parity": CONTRACT_B_SPECS[role]["model_parity"],
            "glb": fpath.name,
            "bytes": fpath.stat().st_size,
            "fitted_bytes": fpath.stat().st_size,
            "total_verts": total_v,
            "total_tris": total_t,
            "joints": 27,
            "clips": base_entry.get("clips", []),
            "morph_target_count": base_entry.get("morph_target_count", 10),
            "materials": len(doc["materials"]),
            "houdini_22_upgraded": True,
            "houdini_version": "22.0.508",
            "vellum_draped": True,
            "groom_hair_cards": (role != "boss_shaolin_abbot"),
        }
        if stem in by_stem:
            by_stem[stem].update(entry)
        else:
            rows.append(entry)
            by_stem[stem] = entry

    MANIFEST_PATH.write_text(json.dumps(rows, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


# ---------------------------------------------------------------------------
# Studio Per-Pixel Contact Sheet Renderer (72J Before/After + 4 New Contract B Rigs)
# ---------------------------------------------------------------------------


def render_w24_contact_sheet(
    before_72j: Path,
    after_72j: Path,
    m38_dir: Path,
    preview_path: Path,
) -> None:
    """Render 1920x1200 high-res studio contact sheet: 72J Before/After + 4 NEW Houdini 22 Boss/Bandit Sculpts."""
    W, H = 1920, 1200
    canvas = Image.new("RGB", (W, H), (12, 15, 22))
    dr = ImageDraw.Draw(canvas)
    try:
        f_title = ImageFont.truetype("arial.ttf", 24)
        f_sub = ImageFont.truetype("arial.ttf", 15)
        f_sm = ImageFont.truetype("arial.ttf", 13)
        f_xs = ImageFont.truetype("arial.ttf", 11)
    except Exception:
        f_title = f_sub = f_sm = f_xs = ImageFont.load_default()

    dr.text(
        (22, 14),
        "Wave-24 (W24-1A) Native Houdini 22.0.508 Indie Complete NPC & Boss Upgrade (Contract B)",
        fill=(242, 246, 252),
        font=f_title,
    )
    dr.text(
        (22, 44),
        "72J Crowd Citizen (Vellum + Facial Sculpt + Groom Hair + Copernicus PBR) & 4 NEW Bespoke 27J Boss/Bandit Rigs | 0 Labs nodes",
        fill=(136, 228, 186),
        font=f_sub,
    )

    cols = [
        (before_72j, 14.0, "BEFORE: 72J Citizen", "song_citizen_72j_base (pre-W24)"),
        (after_72j, 14.0, "AFTER: 72J H22 Vellum+Groom", "song_citizen_72j_base.glb"),
        (m38_dir / "song_boss_xiongba_27j_fit.glb", 16.0, "NEW: Xiongba (Hu parity)", "song_boss_xiongba_27j_fit.glb"),
        (m38_dir / "song_boss_shaolin_abbot_27j_fit.glb", 14.0, "NEW: Shaolin Abbot (Su)", "song_boss_shaolin_abbot_27j_fit.glb"),
        (m38_dir / "song_boss_crimson_lady_27j_fit.glb", -14.0, "NEW: Crimson Lady (Lin)", "song_boss_crimson_lady_27j_fit.glb"),
        (m38_dir / "song_npc_bandit_raider_27j_fit.glb", -16.0, "NEW: Bandit Raider (Zhan)", "song_npc_bandit_raider_27j_fit.glb"),
    ]
    cw = 302
    ch1 = 448
    ch2 = 512
    gap = 12
    for i, (path, yaw, lbl, foot) in enumerate(cols):
        x0 = 22 + i * (cw + gap)
        # Row 1: 1:1 Close-Up Portrait
        y1 = 80
        dr.rectangle([x0, y1, x0 + cw, y1 + ch1 + 34], fill=(20, 25, 34), outline=(66, 82, 106), width=2)
        im_p = _render_glb_view(path, w=cw - 8, h=ch1 - 8, yaw_deg=yaw, portrait=True)
        canvas.paste(im_p, (x0 + 4, y1 + 32))
        dr.text((x0 + 8, y1 + 8), lbl, fill=(236, 242, 252) if i > 0 else (246, 182, 146), font=f_sm)

        # Row 2: Full-Body Turnaround
        y2 = 576
        dr.rectangle([x0, y2, x0 + cw, y2 + ch2 + 64], fill=(20, 25, 34), outline=(66, 82, 106), width=2)
        im_f = _render_glb_view(path, w=cw - 8, h=ch2 - 8, yaw_deg=yaw, portrait=False)
        canvas.paste(im_f, (x0 + 4, y2 + 32))
        dr.text((x0 + 8, y2 + 8), f"FULL: {lbl.split(': ', 1)[-1]}", fill=(232, 240, 250) if i > 0 else (246, 182, 146), font=f_sm)
        sz_mb = path.stat().st_size / (1024.0 * 1024.0)
        dr.text((x0 + 8, y2 + ch2 + 34), f"{foot} ({sz_mb:.2f} MiB)", fill=(152, 224, 194), font=f_xs)

    preview_path.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(preview_path, format="PNG")
    print(f"[w24_npc_sheet] saved -> {preview_path}", flush=True)


# ---------------------------------------------------------------------------
# Offline Non-Tautological Binary Auditor (`--audit`)
# ---------------------------------------------------------------------------


def audit_contract_b(out_dir: Path = M38_DIR) -> list[str]:
    """Verify upgraded 72J citizen + all 4 Contract B Boss/Bandit GLBs meet every rig, PBR, and manifest invariant."""
    errors: list[str] = []

    # 1. Upgraded 72J citizen GLB checks
    if not CITIZEN_72J_GLB.is_file():
        errors.append(f"Missing {CITIZEN_72J_GLB.name}")
    else:
        doc72, _ = _read_glb_for_preview(CITIZEN_72J_GLB)
        ex72 = doc72.get("asset", {}).get("extras", {})
        if not str(ex72.get("houdini_version", "")).startswith("22.0."):
            errors.append("song_citizen_72j_base.glb missing Houdini 22.0.x provenance")
        if len(doc72.get("skins", [{}])[0].get("joints", [])) != 72:
            errors.append("song_citizen_72j_base.glb must preserve exact 72 joints")
        hair_mat = next((m for m in doc72.get("materials", []) if m.get("name") == "SongHairCoiffurePBR"), None)
        if hair_mat is None or not hair_mat.get("doubleSided", False):
            errors.append("song_citizen_72j_base.glb SongHairCoiffurePBR must have doubleSided=true")
        total_v72 = sum(
            doc72["accessors"][pr["attributes"]["POSITION"]]["count"]
            for m in doc72["meshes"]
            for pr in m["primitives"]
        )
        if total_v72 <= 7800:
            errors.append(f"song_citizen_72j_base.glb missing Groom hair card geometry (verts={total_v72} <= 7800)")

    # 2. All 4 NEW Contract B Boss/Bandit GLBs
    for role in CONTRACT_B_ROLES:
        stem = f"song_{role}_27j"
        fpath = out_dir / f"{stem}_fit.glb"
        if not fpath.is_file():
            errors.append(f"Missing {fpath.name}")
            continue
        doc, bufs = _read_glb_for_preview(fpath)
        if len(doc.get("buffers", [])) != 1:
            errors.append(f"{fpath.name}: must be self-contained 1-buffer GLB")
        if len(doc.get("skins", [])) < 1 or len(doc["skins"][0].get("joints", [])) != 27:
            errors.append(f"{fpath.name}: expected exact 27 joints")
        if not str(doc.get("asset", {}).get("extras", {}).get("houdini_version", "")).startswith("22.0."):
            errors.append(f"{fpath.name}: missing Houdini 22.0.x provenance")
        # Verify exact node prefix naming for `actors/fitted.rs` & `actors/skin.rs`
        node_names = [n.get("name", "") for n in doc.get("nodes", [])]
        if f"{stem}_BodyMesh" not in node_names:
            errors.append(f"{fpath.name}: missing node `{stem}_BodyMesh`")
        # Verify exact base morph surface count parity (`Hu=7, Su=6, Lin=5, Zhan=5`)
        expected_morphed = {"Hu": 7, "Su": 6, "Linwan": 5, "Zhan": 5}[CONTRACT_B_SPECS[role]["model_parity"]]
        morphed_cnt = sum(1 for m in doc.get("meshes", []) if any("targets" in pr for pr in m.get("primitives", [])))
        if morphed_cnt != expected_morphed:
            errors.append(f"{fpath.name}: morphed surfaces={morphed_cnt} != expected {expected_morphed} ({CONTRACT_B_SPECS[role]['model_parity']})")
        errors.extend(_audit_single_glb_doc(fpath.name, doc, bufs))

    # 3. Manifest check
    if not MANIFEST_PATH.is_file():
        errors.append("Missing m38_characters_manifest.json")
    else:
        rows = json.loads(MANIFEST_PATH.read_text(encoding="utf-8"))
        stems = {r.get("stem") for r in rows}
        for role in CONTRACT_B_ROLES:
            if f"song_{role}_27j" not in stems:
                errors.append(f"m38_characters_manifest.json missing stem song_{role}_27j")

    return errors


# ---------------------------------------------------------------------------
# Entrypoint & Safe Houdini 22 Batch Launcher
# ---------------------------------------------------------------------------


def _run_inside_hython(
    out_dir: Path,
    preview_out: Path | None,
    *,
    only_roles: tuple[str, ...] | None = None,
    skip_72j: bool = False,
) -> int:
    import hou

    t_all = time.perf_counter()
    tmp_dir = Path(tempfile.mkdtemp(prefix="w24_npc_chars_", dir=str(resolve_temp_dir())))

    # Save pre-upgrade 72J citizen GLB snapshot for authentic 1:1 Before/After preview!
    before_72j = tmp_dir / "before_song_citizen_72j_base.glb"
    if CITIZEN_72J_GLB.is_file():
        before_72j.write_bytes(CITIZEN_72J_GLB.read_bytes())

    print(
        f"[w24_npc_chars] Baking Houdini {hou.applicationVersionString()} ({hou.licenseCategory().name()}) "
        "Copernicus 2.0 Master Library...",
        flush=True,
    )
    t_cop = time.perf_counter()
    fields, _ = bake_copernicus_material_library(hou, tmp_dir)
    print(f"  [copernicus] {len(fields)} master fields ready in {time.perf_counter() - t_cop:.2f}s", flush=True)

    # Stage 1: Upgrade 72J Crowd Citizen Rig
    if not skip_72j:
        upgrade_72j_citizen_in_houdini(hou, fields)

    # Stage 2: Bake requested bespoke 27J Boss & Bandit GLBs (preserves unowned files when `--only-roles` is set!)
    shared_cache: dict[str, tuple[bytes, bytes, bytes]] = {}
    targets = only_roles if only_roles is not None else CONTRACT_B_ROLES
    for role in targets:
        cook_contract_b_character(hou, role, fields, shared_cache, out_dir)

    _update_manifest_with_contract_b(out_dir)

    # Self-audit immediately
    errs = audit_contract_b(out_dir)
    if errs:
        raise RuntimeError("Contract B Self-Audit FAILED:\n" + "\n".join(f"  - {e}" for e in errs))

    if preview_out is not None:
        render_w24_contact_sheet(before_72j, CITIZEN_72J_GLB, out_dir, preview_out)

    print(
        f"[upgrade_npc_chars_houdini22 DONE] 72J citizen + {len(targets)} Contract B Boss/Bandit GLBs verified | "
        f"Houdini {hou.applicationVersionString()} ({hou.licenseCategory().name()}) | "
        f"elapsed={time.perf_counter() - t_all:.2f}s",
        flush=True,
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Wave-24/25 Contract B Houdini 22.0.508 Indie NPC & Boss Upgrade")
    parser.add_argument("--write", action="store_true", help="Cook 72J citizen + Contract B Boss/Bandit GLBs inside Houdini 22.")
    parser.add_argument("--audit", action="store_true", help="Run offline binary audit on upgraded 72J + 4 Contract B GLBs.")
    parser.add_argument("--out-dir", type=Path, default=M38_DIR, help="Output directory for M38/Boss GLBs.")
    parser.add_argument("--preview-out", type=Path, default=None, help="Output PNG path for 1920x1200 contact sheet.")
    parser.add_argument("--only-roles", nargs="*", default=None, help="Bake only selected Contract B roles.")
    parser.add_argument("--skip-72j", action="store_true", help="Skip re-baking 72J citizen rig.")
    parser.add_argument("--ocl-device", default="CPU", help="Houdini OpenCL device (default: CPU).")
    parser.add_argument("--max-threads", type=int, default=8, help="Max Houdini cook threads.")
    parser.add_argument("--inside-hython", action="store_true", help=argparse.SUPPRESS)
    args = parser.parse_args(argv)

    if args.audit and not args.write:
        errs = audit_contract_b(args.out_dir.resolve())
        if errs:
            print("[w24_npc_audit FAIL]", file=sys.stderr)
            for e in errs:
                print(f"  - {e}", file=sys.stderr)
            return 1
        print("[w24_npc_audit PASS] 72J citizen + 4/4 Contract B Boss/Bandit GLBs verified (100% PBR, exact parity, H22 provenance)")
        return 0

    only_roles = tuple(args.only_roles) if args.only_roles is not None else None
    if args.inside_hython:
        return _run_inside_hython(
            args.out_dir.resolve(),
            args.preview_out.resolve() if args.preview_out else None,
            only_roles=only_roles,
            skip_72j=bool(args.skip_72j),
        )

    if not args.write:
        parser.print_help()
        return 2

    hython = find_houdini_executable("hython")
    if hython is None:
        print("ERROR: Houdini hython executable not found.", file=sys.stderr)
        return 2
    env = build_houdini_safe_env(ocl_device=args.ocl_device, max_threads=args.max_threads)
    cmd = [
        str(hython),
        str(Path(__file__).resolve()),
        "--inside-hython",
        "--out-dir",
        str(args.out_dir.resolve()),
    ]
    if only_roles is not None:
        cmd.extend(["--only-roles", *only_roles])
    if args.skip_72j:
        cmd.append("--skip-72j")
    if args.preview_out is not None:
        cmd.extend(["--preview-out", str(args.preview_out.resolve())])

    proc = subprocess.run(cmd, cwd=str(REPO_ROOT), env=env, check=False)
    return int(proc.returncode)


if __name__ == "__main__":
    raise SystemExit(main())
