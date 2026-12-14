#!/usr/bin/env python3
"""
M85 Parallel Blender 5.3.0 PBR Asset Bakery — 8 Song Dynasty Action-Grounded Bone-Socketed Hand Props:
  1. m85_bamboo_tea_whisk.glb         (~0.26 m tall — split-bamboo Chabaixi tea whisk + Jianzhan froth collar)
  2. m85_silk_lotus_hand_lantern.glb  (~0.42 m tall — rosewood carry pole + hanging glowing crimson/gold lotus lantern)
  3. m85_folding_silk_fan.glb         (~0.34 m wide — 11-rib carved bamboo & shan-shui ink-wash silk folding fan)
  4. m85_calligraphy_scroll_brush.glb (~0.38 m tall — jade-ferrule wolf-hair calligraphy brush & bound Song silk scroll)
  5. m85_song_iron_wok_cleaver.glb    (~0.36 m long — hand-forged blackened-spine Song culinary cleaver + walnut grip)
  6. m85_lacquer_wine_gourd.glb       (~0.32 m tall — double-bulb cinnabar-lacquer Song wine gourd + jade stopper)
  7. m85_oiled_paper_umbrella.glb     (~0.94 m tall — 16-rib oiled bamboo & plum-blossom West Lake Song parasol)
  8. m85_song_pipa_lute.glb           (~0.96 m tall — pear-shaped rosewood Northern Song 4-string pipa + silk tassel)

All 8 GLBs are triangulated prior to export for MikkTSpace `TANGENT` attributes, grounded flush
at `y_min = 0.0 m`, verified for bounds/triangles/tangents, and indexed in
`rust/assets/models/m85_song_hand_props_manifest.json` (`AR7 56 -> 64`).
"""

from __future__ import annotations

import concurrent.futures
import json
import math
import os
import shutil
import struct
import subprocess
import tempfile
import time
from pathlib import Path

import numpy as np
from PIL import Image

REPO_ROOT = Path(__file__).resolve().parents[1]
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m85_song_hand_props"
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m85_song_hand_props_manifest.json"
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m85_pbr_tex")

BLENDER_CANDIDATES = [
    Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe"),
    Path(r"H:\Dev\Blender\blender-5.3.0\blender.exe"),
    Path(r"E:\Tools\Blender\blender.exe"),
    Path(r"E:\Dev\Blender\blender.exe"),
]


def find_blender() -> str:
    env_b = os.environ.get("BLENDER_EXE")
    if env_b and Path(env_b).exists():
        return env_b
    for c in BLENDER_CANDIDATES:
        if c.exists():
            return str(c)
    found = shutil.which("blender")
    if found:
        return found
    raise FileNotFoundError("Blender 5.3 executable not found")


def generate_pbr_kit() -> None:
    TEX_CACHE_DIR.mkdir(parents=True, exist_ok=True)
    sz = 512

    def scharr_normal_u8(h: np.ndarray, strength: float) -> np.ndarray:
        p = np.pad(h, 1, mode="wrap")
        gx = (
            3 * (p[:-2, 2:] - p[:-2, :-2])
            + 10 * (p[1:-1, 2:] - p[1:-1, :-2])
            + 3 * (p[2:, 2:] - p[2:, :-2])
        ) / 32.0
        gy = (
            3 * (p[2:, :-2] - p[:-2, :-2])
            + 10 * (p[2:, 1:-1] - p[:-2, 1:-1])
            + 3 * (p[2:, 2:] - p[:-2, 2:])
        ) / 32.0
        nx, ny, nz = -gx * strength, gy * strength, np.ones_like(h, dtype=np.float32)
        inv = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz + 1e-8)
        rgb = np.stack([nx * inv * 0.5 + 0.5, ny * inv * 0.5 + 0.5, nz * inv * 0.5 + 0.5], axis=-1)
        return np.clip(rgb * 255.0 + 0.5, 0, 255).astype(np.uint8)

    def save_pair(name: str, rgb01: np.ndarray, height01: np.ndarray, norm_str: float) -> None:
        rgb_u8 = np.clip(rgb01 * 255.0 + 0.5, 0, 255).astype(np.uint8)
        Image.fromarray(rgb_u8, "RGB").save(TEX_CACHE_DIR / f"{name}_albedo.png", optimize=True)
        h_ds = (
            np.asarray(
                Image.fromarray(np.clip(height01 * 255.0 + 0.5, 0, 255).astype(np.uint8), "L").resize(
                    (256, 256), Image.Resampling.BILINEAR
                ),
                dtype=np.float32,
            )
            / 255.0
        )
        n_u8 = scharr_normal_u8(h_ds, norm_str)
        Image.fromarray(n_u8, "RGB").save(TEX_CACHE_DIR / f"{name}_normal.png", optimize=True)

    y, x = np.mgrid[0:sz, 0:sz].astype(np.float32) / sz
    rng = np.random.default_rng(8501)
    grain = rng.normal(0.0, 0.032, (sz, sz)).astype(np.float32)

    # 1. Golden Aged Bamboo (fibrous striations + culm node ring)
    fib = np.sin(x * 160.0 * math.pi + np.sin(y * 12.0 * math.pi) * 0.8) * 0.5 + 0.5
    node = np.exp(-((y - 0.52) / 0.018) ** 2) * 0.45
    h_bam = np.clip(0.55 + 0.25 * fib - node + grain, 0.0, 1.0)
    rgb_bam = np.stack(
        [
            np.clip(0.76 + 0.12 * fib - 0.16 * node, 0.0, 1.0),
            np.clip(0.62 + 0.11 * fib - 0.15 * node, 0.0, 1.0),
            np.clip(0.32 + 0.08 * fib - 0.09 * node, 0.0, 1.0),
        ],
        axis=-1,
    )
    save_pair("golden_bamboo", rgb_bam, h_bam, 2.4)

    # 2. Glowing Crimson-Gold Pleated Lantern Silk (woven cross-threads + pleats)
    pleat = np.sin(x * 36.0 * math.pi) * 0.5 + 0.5
    weave = (np.sin(x * 240.0 * math.pi) * np.sin(y * 240.0 * math.pi)) * 0.5 + 0.5
    h_lsilk = np.clip(0.50 + 0.34 * pleat + 0.08 * weave + grain * 0.5, 0.0, 1.0)
    rgb_lsilk = np.stack(
        [
            np.clip(0.88 + 0.08 * pleat, 0.0, 1.0),
            np.clip(0.30 + 0.32 * (1.0 - y) + 0.08 * pleat, 0.0, 1.0),
            np.clip(0.11 + 0.08 * (1.0 - y), 0.0, 1.0),
        ],
        axis=-1,
    )
    save_pair("lantern_silk", rgb_lsilk, h_lsilk, 2.2)

    # 3. Song Shan-Shui Ink-Wash Fan / Umbrella Oiled Silk Paper (warm xuan paper + ink mountain peaks)
    mtn1 = 0.52 + 0.14 * np.sin(x * 6.0 * math.pi + 0.4) + 0.07 * np.sin(x * 16.0 * math.pi)
    mtn2 = 0.36 + 0.10 * np.sin(x * 8.0 * math.pi + 2.1) + 0.04 * np.cos(x * 20.0 * math.pi)
    ink = np.clip((mtn1 - y) * 14.0, 0.0, 1.0) * 0.45 + np.clip((mtn2 - y) * 18.0, 0.0, 1.0) * 0.35
    plum = np.exp(-(((x - 0.72) ** 2 + (y - 0.68) ** 2) / 0.008)) * 0.75
    h_paper = np.clip(0.52 + 0.12 * weave + grain * 0.6, 0.0, 1.0)
    rgb_paper = np.stack(
        [
            np.clip(0.92 - 0.58 * ink + 0.06 * plum, 0.0, 1.0),
            np.clip(0.87 - 0.54 * ink - 0.36 * plum, 0.0, 1.0),
            np.clip(0.75 - 0.44 * ink - 0.32 * plum, 0.0, 1.0),
        ],
        axis=-1,
    )
    save_pair("xuan_shanshui", rgb_paper, h_paper, 1.4)

    # 4. Cinnabar Song Lacquer & Polished Rosewood (deep warm wood grain + lacquer sheen)
    wgrain = np.sin(y * 72.0 * math.pi + np.sin(x * 10.0 * math.pi) * 2.2) * 0.5 + 0.5
    h_lacq = np.clip(0.52 + 0.16 * wgrain + grain * 0.4, 0.0, 1.0)
    rgb_lacq = np.stack(
        [
            np.clip(0.64 + 0.14 * wgrain, 0.0, 1.0),
            np.clip(0.11 + 0.05 * wgrain, 0.0, 1.0),
            np.clip(0.08 + 0.03 * wgrain, 0.0, 1.0),
        ],
        axis=-1,
    )
    save_pair("cinnabar_lacquer", rgb_lacq, h_lacq, 1.8)

    rgb_rose = np.stack(
        [
            np.clip(0.28 + 0.12 * wgrain, 0.0, 1.0),
            np.clip(0.13 + 0.07 * wgrain, 0.0, 1.0),
            np.clip(0.07 + 0.04 * wgrain, 0.0, 1.0),
        ],
        axis=-1,
    )
    save_pair("rosewood_pipa", rgb_rose, h_lacq, 2.6)

    # 5. Hand-Forged Song Damascus Cleaver Steel (hammer dimples on spine, bright bevel edge)
    dimple = np.sin(x * 58.0 * math.pi) * np.cos(y * 58.0 * math.pi) * 0.5 + 0.5
    edge = np.clip((0.30 - y) / 0.18, 0.0, 1.0)
    h_steel = np.clip(0.50 + 0.24 * dimple * (1.0 - edge) + grain * 0.5, 0.0, 1.0)
    base_s = 0.22 + 0.58 * edge + 0.08 * dimple * (1.0 - edge)
    rgb_steel = np.stack([base_s * 0.96, base_s * 0.98, base_s * 1.02], axis=-1)
    save_pair("forged_steel", np.clip(rgb_steel, 0.0, 1.0), h_steel, 2.8)

    # 6. Imperial Celadon Jade & Gilded Bronze
    cloud = np.sin(x * 14.0 * math.pi + np.cos(y * 12.0 * math.pi)) * 0.5 + 0.5
    h_jade = np.clip(0.55 + 0.12 * cloud + grain * 0.3, 0.0, 1.0)
    rgb_jade = np.stack(
        [
            np.clip(0.46 + 0.12 * cloud, 0.0, 1.0),
            np.clip(0.72 + 0.12 * cloud, 0.0, 1.0),
            np.clip(0.60 + 0.10 * cloud, 0.0, 1.0),
        ],
        axis=-1,
    )
    save_pair("celadon_jade", rgb_jade, h_jade, 1.2)

    h_gold = np.clip(0.55 + 0.18 * weave + grain * 0.4, 0.0, 1.0)
    rgb_gold = np.stack(
        [
            np.full((sz, sz), 0.88, dtype=np.float32) - 0.08 * weave,
            np.full((sz, sz), 0.68, dtype=np.float32) - 0.07 * weave,
            np.full((sz, sz), 0.22, dtype=np.float32) + 0.04 * weave,
        ],
        axis=-1,
    )
    save_pair("gilded_bronze", rgb_gold, h_gold, 2.0)


WORKER_SCRIPT = r'''
import bpy
import bmesh
import math
import os
import sys
from mathutils import Vector, Euler

argv = sys.argv[sys.argv.index("--") + 1:]
asset_name = argv[0]
out_path = argv[1]
tex_dir = argv[2]


def reset_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def load_pbr_mat(name, stem, roughness=0.52, metallic=0.0, emission_color=None, emission_strength=0.0):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    if emission_color is not None and emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = (*emission_color, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    alb_path = os.path.join(tex_dir, f"{stem}_albedo.png")
    if os.path.exists(alb_path):
        img = bpy.data.images.load(alb_path)
        tex = nt.nodes.new("ShaderNodeTexImage")
        tex.image = img
        nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])

    nrm_path = os.path.join(tex_dir, f"{stem}_normal.png")
    if os.path.exists(nrm_path):
        nimg = bpy.data.images.load(nrm_path)
        nimg.colorspace_settings.name = "Non-Color"
        ntex = nt.nodes.new("ShaderNodeTexImage")
        ntex.image = nimg
        nmap = nt.nodes.new("ShaderNodeNormalMap")
        nmap.inputs["Strength"].default_value = 0.68
        nt.links.new(ntex.outputs["Color"], nmap.inputs["Color"])
        nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])
    return mat


def make_obj(name, bm, mat):
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    uv_layer = bm.loops.layers.uv.verify()
    for f in bm.faces:
        n = f.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for lp in f.loops:
            co = lp.vert.co
            if az >= ax and az >= ay:
                lp[uv_layer].uv = (co.x * 2.4 + 0.5, co.y * 2.4 + 0.5)
            elif ax >= ay:
                lp[uv_layer].uv = (co.y * 2.4 + 0.5, co.z * 2.4 + 0.5)
            else:
                lp[uv_layer].uv = (co.x * 2.4 + 0.5, co.z * 2.4 + 0.5)
    bmesh.ops.triangulate(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    obj.data.materials.append(mat)
    for p in mesh.polygons:
        p.use_smooth = True
    return obj


def add_lathe(bm, profile_rz, segs=20, offset=(0.0, 0.0, 0.0)):
    ox, oy, oz = offset
    rings = []
    for r, z in profile_rz:
        ring = []
        for s in range(segs):
            a = 2.0 * math.pi * s / segs
            ring.append(bm.verts.new((ox + r * math.cos(a), oy + r * math.sin(a), oz + z)))
        rings.append(ring)
    for ri in range(len(rings) - 1):
        r0, r1 = rings[ri], rings[ri + 1]
        for s in range(segs):
            ns = (s + 1) % segs
            try:
                bm.faces.new((r0[s], r0[ns], r1[ns], r1[s]))
            except ValueError:
                pass
    if profile_rz[0][0] > 1e-4:
        c0 = bm.verts.new((ox, oy, oz + profile_rz[0][1]))
        for s in range(segs):
            ns = (s + 1) % segs
            try:
                bm.faces.new((c0, rings[0][ns], rings[0][s]))
            except ValueError:
                pass
    if profile_rz[-1][0] > 1e-4:
        c1 = bm.verts.new((ox, oy, oz + profile_rz[-1][1]))
        for s in range(segs):
            ns = (s + 1) % segs
            try:
                bm.faces.new((c1, rings[-1][s], rings[-1][ns]))
            except ValueError:
                pass


def add_box(bm, center, size, rot_euler=(0.0, 0.0, 0.0)):
    cx, cy, cz = center
    sx, sy, sz = size
    mat = Euler(rot_euler, "XYZ").to_matrix().to_4x4()
    ret = bmesh.ops.create_cube(bm, size=1.0)
    for v in ret["verts"]:
        p = Vector((v.co.x * sx, v.co.y * sy, v.co.z * sz))
        v.co = (mat @ p) + Vector((cx, cy, cz))


def add_cyl(bm, center, r_bot, r_top, height, segs=16, rot_euler=(0.0, 0.0, 0.0)):
    cx, cy, cz = center
    mat = Euler(rot_euler, "XYZ").to_matrix().to_4x4()
    ret = bmesh.ops.create_cone(
        bm, cap_ends=True, cap_tris=False, segments=segs, radius1=r_bot, radius2=r_top, depth=height
    )
    for v in ret["verts"]:
        v.co = (mat @ v.co) + Vector((cx, cy, cz))


def build_bamboo_tea_whisk():
    m_bam = load_pbr_mat("Bamboo", "golden_bamboo", roughness=0.46)
    m_silk = load_pbr_mat("SilkCord", "cinnabar_lacquer", roughness=0.42)
    m_jade = load_pbr_mat("JadeCollar", "celadon_jade", roughness=0.24)

    bm_h = bmesh.new()
    # Handle & culm node + flared bamboo prong crown (total ~0.26m tall)
    add_lathe(bm_h, [
        (0.014, 0.000), (0.018, 0.012), (0.017, 0.055), (0.020, 0.068),
        (0.016, 0.078), (0.020, 0.115), (0.044, 0.180), (0.048, 0.228), (0.036, 0.258)
    ], segs=24)
    # Individual curled outer split-bamboo tines (`茶筅百本立`)
    for i in range(20):
        a = 2.0 * math.pi * i / 20.0
        ca, sa = math.cos(a), math.sin(a)
        add_cyl(
            bm_h,
            (ca * 0.038, sa * 0.038, 0.195),
            0.0032, 0.0022, 0.125, segs=6,
            rot_euler=(-sa * 0.24, ca * 0.24, 0.0),
        )
    make_obj("WhiskBody", bm_h, m_bam)

    bm_c = bmesh.new()
    add_lathe(bm_c, [(0.019, 0.106), (0.023, 0.116), (0.019, 0.126)], segs=20)
    make_obj("BindingCord", bm_c, m_silk)

    bm_j = bmesh.new()
    add_lathe(bm_j, [(0.015, 0.000), (0.019, 0.006), (0.016, 0.014)], segs=20)
    make_obj("JadePommel", bm_j, m_jade)


def build_silk_lotus_hand_lantern():
    m_rose = load_pbr_mat("Rosewood", "rosewood_pipa", roughness=0.42)
    m_gold = load_pbr_mat("Gold", "gilded_bronze", roughness=0.28, metallic=0.82)
    m_silk = load_pbr_mat("LotusLanternSilk", "lantern_silk", roughness=0.40, emission_color=(0.95, 0.62, 0.24), emission_strength=1.75)
    m_tass = load_pbr_mat("CrimsonTassel", "cinnabar_lacquer", roughness=0.50)

    # Slanted rosewood handle & hook arch (total ~0.42m tall)
    bm_w = bmesh.new()
    add_cyl(bm_w, (0.0, -0.075, 0.345), 0.010, 0.009, 0.28, segs=12, rot_euler=(1.15, 0.0, 0.0))
    add_cyl(bm_w, (0.0, 0.040, 0.398), 0.007, 0.007, 0.055, segs=10)
    make_obj("CarryPole", bm_w, m_rose)

    # Pleated glowing silk lantern drum + scalloped lotus petals
    bm_s = bmesh.new()
    add_lathe(bm_s, [
        (0.042, 0.125), (0.092, 0.170), (0.112, 0.235), (0.095, 0.305), (0.046, 0.345)
    ], segs=24)
    for i in range(8):
        a = 2.0 * math.pi * i / 8.0
        add_box(bm_s, (math.cos(a) * 0.094, math.sin(a) * 0.094, 0.168), (0.055, 0.014, 0.088), (0.28, 0.0, a + math.pi * 0.5))
    make_obj("LanternGlobe", bm_s, m_silk)

    # Gilded bronze crown, base rim & suspension ring
    bm_g = bmesh.new()
    add_lathe(bm_g, [(0.052, 0.340), (0.064, 0.354), (0.032, 0.368)], segs=20)
    add_lathe(bm_g, [(0.048, 0.114), (0.060, 0.125), (0.046, 0.132)], segs=20)
    add_cyl(bm_g, (0.0, 0.0, 0.382), 0.004, 0.004, 0.040, segs=8)
    make_obj("GildedCaps", bm_g, m_gold)

    # Flowing crimson silk bottom tassel grounded at z = 0.0
    bm_t = bmesh.new()
    add_lathe(bm_t, [(0.016, 0.000), (0.013, 0.055), (0.009, 0.096), (0.016, 0.114)], segs=16)
    make_obj("SilkTassel", bm_t, m_tass)


def build_folding_silk_fan():
    m_bam = load_pbr_mat("BambooRibs", "golden_bamboo", roughness=0.44)
    m_paper = load_pbr_mat("ShanShuiSilk", "xuan_shanshui", roughness=0.58)
    m_jade = load_pbr_mat("JadePin", "celadon_jade", roughness=0.22)

    # 11 fanned carved bamboo ribs pivoting from handle bottom z = 0.01 (total span ~0.34m)
    bm_r = bmesh.new()
    n_ribs = 11
    span_rad = math.radians(122.0)
    for i in range(n_ribs):
        u = i / (n_ribs - 1) - 0.5
        ang = u * span_rad
        rib_len = 0.255 if (i == 0 or i == n_ribs - 1) else 0.242
        thick = 0.0065 if (i == 0 or i == n_ribs - 1) else 0.0032
        cx = math.sin(ang) * (rib_len * 0.5)
        cz = 0.015 + math.cos(ang) * (rib_len * 0.5)
        add_box(bm_r, (cx, 0.0, cz), (0.012 if (i == 0 or i == n_ribs - 1) else 0.0065, thick, rib_len), (0.0, ang, 0.0))
    make_obj("FanRibs", bm_r, m_bam)

    # Pleated accordion xuan-paper / silk leaf arc
    bm_p = bmesh.new()
    r_in, r_out = 0.105, 0.248
    segs = 22
    for i in range(segs):
        a0 = ((i / segs) - 0.5) * span_rad
        a1 = (((i + 1) / segs) - 0.5) * span_rad
        y0 = 0.0055 if (i % 2 == 0) else -0.0055
        y1 = -y0
        v0 = bm_p.verts.new((math.sin(a0) * r_in, y0, 0.015 + math.cos(a0) * r_in))
        v1 = bm_p.verts.new((math.sin(a1) * r_in, y1, 0.015 + math.cos(a1) * r_in))
        v2 = bm_p.verts.new((math.sin(a1) * r_out, y1, 0.015 + math.cos(a1) * r_out))
        v3 = bm_p.verts.new((math.sin(a0) * r_out, y0, 0.015 + math.cos(a0) * r_out))
        bm_p.faces.new((v0, v1, v2, v3))
        # Subtle backing thickness so fan renders crisply from both faces
        v0b = bm_p.verts.new((v0.co.x, v0.co.y + 0.0025, v0.co.z))
        v1b = bm_p.verts.new((v1.co.x, v1.co.y + 0.0025, v1.co.z))
        v2b = bm_p.verts.new((v2.co.x, v2.co.y + 0.0025, v2.co.z))
        v3b = bm_p.verts.new((v3.co.x, v3.co.y + 0.0025, v3.co.z))
        bm_p.faces.new((v3b, v2b, v1b, v0b))
    make_obj("FanLeaf", bm_p, m_paper)

    bm_j = bmesh.new()
    add_cyl(bm_j, (0.0, 0.0, 0.015), 0.011, 0.011, 0.022, segs=16, rot_euler=(math.pi * 0.5, 0.0, 0.0))
    make_obj("JadePivot", bm_j, m_jade)


def build_calligraphy_scroll_brush():
    m_paper = load_pbr_mat("ScrollPaper", "xuan_shanshui", roughness=0.58)
    m_rose = load_pbr_mat("ScrollRoller", "rosewood_pipa", roughness=0.40)
    m_jade = load_pbr_mat("JadeBrush", "celadon_jade", roughness=0.22)
    m_cord = load_pbr_mat("CrimsonTie", "cinnabar_lacquer", roughness=0.48)

    # Rolled silk painting scroll + wooden end rollers (total ~0.38m tall)
    bm_p = bmesh.new()
    add_lathe(bm_p, [(0.024, 0.045), (0.026, 0.190), (0.024, 0.335)], segs=22)
    make_obj("SilkScroll", bm_p, m_paper)

    bm_r = bmesh.new()
    add_lathe(bm_r, [(0.012, 0.000), (0.016, 0.012), (0.013, 0.046)], segs=18)
    add_lathe(bm_r, [(0.013, 0.334), (0.016, 0.368), (0.012, 0.380)], segs=18)
    make_obj("ScrollRollers", bm_r, m_rose)

    # Paired jade-shaft calligraphy brush tucked cleanly beside scroll
    bm_j = bmesh.new()
    add_lathe(bm_j, [(0.007, 0.060), (0.009, 0.245), (0.011, 0.275)], segs=14, offset=(0.036, 0.0, 0.0))
    make_obj("JadeBrushShaft", bm_j, m_jade)

    bm_c = bmesh.new()
    # Crimson silk tie ribbon + tapered ink brush tip
    add_lathe(bm_c, [(0.027, 0.175), (0.029, 0.190), (0.027, 0.205)], segs=22)
    add_lathe(bm_c, [(0.010, 0.275), (0.008, 0.312), (0.001, 0.342)], segs=14, offset=(0.036, 0.0, 0.0))
    make_obj("RibbonAndTip", bm_c, m_cord)


def build_song_iron_wok_cleaver():
    m_steel = load_pbr_mat("ForgedSteel", "forged_steel", roughness=0.32, metallic=0.86)
    m_wood = load_pbr_mat("WalnutGrip", "rosewood_pipa", roughness=0.46)
    m_gold = load_pbr_mat("BrassBolster", "gilded_bronze", roughness=0.28, metallic=0.84)

    # Broad rectangular Song chef cleaver blade (`宋制桑刀`, ~0.36m tall/long)
    bm_b = bmesh.new()
    add_box(bm_b, (0.0, 0.012, 0.248), (0.007, 0.098, 0.215))
    # Tapered cutting bevel edge along -Y
    add_box(bm_b, (0.0, -0.044, 0.248), (0.003, 0.022, 0.212))
    # Forged hanging hole boss near tip
    add_cyl(bm_b, (0.0, 0.036, 0.332), 0.012, 0.012, 0.010, segs=12, rot_euler=(0.0, math.pi * 0.5, 0.0))
    make_obj("CleaverBlade", bm_b, m_steel)

    # Turned walnut cylindrical handle grounded at z = 0.0
    bm_w = bmesh.new()
    add_lathe(bm_w, [(0.015, 0.000), (0.018, 0.025), (0.017, 0.095), (0.015, 0.125)], segs=18)
    make_obj("CleaverHandle", bm_w, m_wood)

    bm_g = bmesh.new()
    add_lathe(bm_g, [(0.017, 0.122), (0.019, 0.136), (0.016, 0.146)], segs=18)
    make_obj("BrassBolster", bm_g, m_gold)


def build_lacquer_wine_gourd():
    m_lacq = load_pbr_mat("CinnabarGourd", "cinnabar_lacquer", roughness=0.24)
    m_gold = load_pbr_mat("GourdSash", "gilded_bronze", roughness=0.34, metallic=0.72)
    m_jade = load_pbr_mat("JadeStopper", "celadon_jade", roughness=0.20)

    # Classic double-bulb Northern Song wine gourd (`朱漆葫芦`, ~0.32m tall)
    bm_g = bmesh.new()
    add_lathe(bm_g, [
        (0.046, 0.000), (0.088, 0.034), (0.098, 0.082), (0.082, 0.134),
        (0.042, 0.168), (0.068, 0.210), (0.072, 0.246), (0.044, 0.278), (0.022, 0.296)
    ], segs=26)
    make_obj("WineGourdBody", bm_g, m_lacq)

    # Braided gold waist ring & hanging tassel knot
    bm_s = bmesh.new()
    add_lathe(bm_s, [(0.045, 0.160), (0.054, 0.169), (0.045, 0.178)], segs=22)
    add_box(bm_s, (0.056, 0.0, 0.132), (0.018, 0.018, 0.076), (0.0, -0.18, 0.0))
    make_obj("WaistCord", bm_s, m_gold)

    # Celadon jade stopper plug at z = 0.296..0.322
    bm_j = bmesh.new()
    add_lathe(bm_j, [(0.016, 0.294), (0.022, 0.308), (0.018, 0.322)], segs=18)
    make_obj("JadeStopper", bm_j, m_jade)


def build_oiled_paper_umbrella():
    m_bam = load_pbr_mat("UmbrellaBamboo", "golden_bamboo", roughness=0.44)
    m_can = load_pbr_mat("OiledPlumPaper", "xuan_shanshui", roughness=0.38)
    m_lacq = load_pbr_mat("RedRimCap", "cinnabar_lacquer", roughness=0.32)

    # Tall bamboo handle + 16 struts (~0.94m tall, canopy dia ~0.92m)
    bm_b = bmesh.new()
    add_lathe(bm_b, [(0.014, 0.000), (0.016, 0.040), (0.012, 0.880)], segs=14)
    for i in range(16):
        a = 2.0 * math.pi * i / 16.0
        ca, sa = math.cos(a), math.sin(a)
        add_cyl(
            bm_b,
            (ca * 0.23, sa * 0.23, 0.815),
            0.004, 0.003, 0.48, segs=6,
            rot_euler=(-sa * 1.32, ca * 1.32, 0.0),
        )
    make_obj("UmbrellaFrame", bm_b, m_bam)

    # Graceful 16-sided Song oiled-paper parasol dome
    bm_c = bmesh.new()
    add_lathe(bm_c, [
        (0.460, 0.742), (0.340, 0.822), (0.180, 0.888), (0.040, 0.924)
    ], segs=16)
    # Inner canopy lining so umbrella reads solidly from underneath
    add_lathe(bm_c, [
        (0.040, 0.916), (0.180, 0.880), (0.340, 0.814), (0.456, 0.736)
    ], segs=16)
    make_obj("UmbrellaCanopy", bm_c, m_can)

    bm_l = bmesh.new()
    add_lathe(bm_l, [(0.044, 0.918), (0.024, 0.940), (0.008, 0.945)], segs=16)
    add_lathe(bm_l, [(0.018, 0.000), (0.020, 0.032), (0.016, 0.042)], segs=14)
    make_obj("LacquerFinial", bm_l, m_lacq)


def build_song_pipa_lute():
    m_rose = load_pbr_mat("PipaRosewood", "rosewood_pipa", roughness=0.36)
    m_face = load_pbr_mat("PaulowniaSoundboard", "golden_bamboo", roughness=0.48)
    m_gold = load_pbr_mat("IvoryFretsAndPegs", "gilded_bronze", roughness=0.30, metallic=0.65)
    m_tass = load_pbr_mat("PipaTassel", "cinnabar_lacquer", roughness=0.45)

    # Pear-shaped Northern Song Pipa soundbox + bent scroll neck (~0.96m tall)
    bm_b = bmesh.new()
    # Pear profile stretched slightly in X (width) vs Y (depth)
    profile = [
        (0.045, 0.000), (0.118, 0.060), (0.156, 0.165), (0.152, 0.285),
        (0.118, 0.405), (0.068, 0.515), (0.034, 0.620), (0.026, 0.785)
    ]
    segs = 24
    rings = []
    for r, z in profile:
        ring = []
        for s in range(segs):
            a = 2.0 * math.pi * s / segs
            rx = r
            ry = r * (0.44 if math.sin(a) > 0.0 else 0.18)
            ring.append(bm_b.verts.new((rx * math.cos(a), ry * math.sin(a), z)))
        rings.append(ring)
    for ri in range(len(rings) - 1):
        r0, r1 = rings[ri], rings[ri + 1]
        for s in range(segs):
            ns = (s + 1) % segs
            bm_b.faces.new((r0[s], r0[ns], r1[ns], r1[s]))
    # Bent pegbox scroll (`曲项`)
    add_box(bm_b, (0.0, 0.028, 0.865), (0.048, 0.042, 0.165), (0.42, 0.0, 0.0))
    add_lathe(bm_b, [(0.024, 0.920), (0.032, 0.946), (0.014, 0.962)], segs=14, offset=(0.0, 0.064, 0.0))
    make_obj("PipaBack", bm_b, m_rose)

    # Paulownia warm soundboard face + crescent sound-inlay
    bm_f = bmesh.new()
    add_box(bm_f, (0.0, -0.024, 0.280), (0.245, 0.014, 0.460))
    make_obj("PipaSoundboard", bm_f, m_face)

    # 4 tuning pegs, frets, tailpiece bridge & 4 silk strings
    bm_g = bmesh.new()
    for si in (-1, 1):
        for zp in (0.83, 0.89):
            add_cyl(bm_g, (si * 0.056, 0.035, zp), 0.008, 0.011, 0.075, segs=10, rot_euler=(0.0, math.pi * 0.5, 0.0))
    for fi in range(8):
        add_box(bm_g, (0.0, -0.034, 0.42 + fi * 0.042), (0.054, 0.010, 0.008))
    add_box(bm_g, (0.0, -0.034, 0.125), (0.110, 0.016, 0.022))
    for st in (-0.016, -0.005, 0.005, 0.016):
        add_cyl(bm_g, (st, -0.038, 0.465), 0.0022, 0.0022, 0.680, segs=6)
    make_obj("PipaFretsPegs", bm_g, m_gold)

    bm_t = bmesh.new()
    add_lathe(bm_t, [(0.014, 0.770), (0.010, 0.840), (0.018, 0.910)], segs=12, offset=(0.0, 0.088, 0.0))
    make_obj("PipaTassel", bm_t, m_tass)


BUILDERS = {
    "m85_bamboo_tea_whisk": build_bamboo_tea_whisk,
    "m85_silk_lotus_hand_lantern": build_silk_lotus_hand_lantern,
    "m85_folding_silk_fan": build_folding_silk_fan,
    "m85_calligraphy_scroll_brush": build_calligraphy_scroll_brush,
    "m85_song_iron_wok_cleaver": build_song_iron_wok_cleaver,
    "m85_lacquer_wine_gourd": build_lacquer_wine_gourd,
    "m85_oiled_paper_umbrella": build_oiled_paper_umbrella,
    "m85_song_pipa_lute": build_song_pipa_lute,
}


def ground_and_export(out_glb):
    objs = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    min_z = min((o.matrix_world @ v.co).z for o in objs for v in o.data.vertices)
    for o in objs:
        o.location.z -= min_z
    bpy.context.view_layer.update()
    bpy.ops.export_scene.gltf(
        filepath=out_glb,
        export_format="GLB",
        export_yup=True,
        export_texcoords=True,
        export_normals=True,
        export_tangents=True,
        export_materials="EXPORT",
        export_image_format="AUTO",
    )


reset_scene()
BUILDERS[asset_name]()
ground_and_export(out_path)
print(f"BAKED {asset_name} -> {out_path}")
'''


def inspect_glb(glb_path: Path) -> dict:
    raw = glb_path.read_bytes()
    json_len = struct.unpack("<I", raw[12:16])[0]
    gltf = json.loads(raw[20 : 20 + json_len].decode("utf-8"))
    mins = [1e9, 1e9, 1e9]
    maxs = [-1e9, -1e9, -1e9]
    tris = 0
    has_tangents = False
    for mesh in gltf.get("meshes", []):
        for prim in mesh.get("primitives", []):
            attrs = prim.get("attributes", {})
            if "TANGENT" in attrs:
                has_tangents = True
            pos_acc = gltf["accessors"][attrs["POSITION"]]
            if "min" in pos_acc and "max" in pos_acc:
                for k in range(3):
                    mins[k] = min(mins[k], pos_acc["min"][k])
                    maxs[k] = max(maxs[k], pos_acc["max"][k])
            if "indices" in prim:
                tris += gltf["accessors"][prim["indices"]]["count"] // 3
    return {
        "file": glb_path.name,
        "bytes": glb_path.stat().st_size,
        "triangles": tris,
        "has_tangents": has_tangents,
        "y_min": round(mins[1], 4),
        "width_m": round(maxs[0] - mins[0], 3),
        "height_m": round(maxs[1] - mins[1], 3),
        "depth_m": round(maxs[2] - mins[2], 3),
    }


def bake_one(blender_exe: str, worker_path: str, name: str) -> dict:
    out_glb = OUT_DIR / f"{name}.glb"
    cmd = [
        blender_exe,
        "--background",
        "--factory-startup",
        "--python",
        worker_path,
        "--",
        name,
        str(out_glb),
        str(TEX_CACHE_DIR),
    ]
    res = subprocess.run(cmd, capture_output=True, text=True, check=False)
    if res.returncode != 0 or not out_glb.exists():
        raise RuntimeError(f"Blender bake failed for {name}:\n{res.stdout}\n{res.stderr}")
    return inspect_glb(out_glb)


def main() -> None:
    t0 = time.perf_counter()
    blender_exe = find_blender()
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    generate_pbr_kit()

    assets = [
        "m85_bamboo_tea_whisk",
        "m85_silk_lotus_hand_lantern",
        "m85_folding_silk_fan",
        "m85_calligraphy_scroll_brush",
        "m85_song_iron_wok_cleaver",
        "m85_lacquer_wine_gourd",
        "m85_oiled_paper_umbrella",
        "m85_song_pipa_lute",
    ]
    fd, wpath = tempfile.mkstemp(prefix="m85_worker_", suffix=".py", dir=str(TEX_CACHE_DIR))
    os.close(fd)
    Path(wpath).write_text(WORKER_SCRIPT, encoding="utf-8")
    try:
        with concurrent.futures.ThreadPoolExecutor(max_workers=4) as ex:
            results = list(ex.map(lambda n: bake_one(blender_exe, wpath, n), assets))
    finally:
        if os.path.exists(wpath):
            os.unlink(wpath)

    manifest = {
        "milestone": "M85",
        "pack": "m85_song_hand_props",
        "count": len(results),
        "elapsed_s": round(time.perf_counter() - t0, 2),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    for r in results:
        print(
            f"[M85] {r['file']:34s} | {r['triangles']:5d} tris | "
            f"{r['width_m']:.3f}x{r['height_m']:.3f}x{r['depth_m']:.3f}m | "
            f"y_min={r['y_min']:.4f} | tangents={r['has_tangents']}"
        )
    print(f"M85 BAKERY DONE ({len(results)} GLBs in {manifest['elapsed_s']}s)")


if __name__ == "__main__":
    main()
