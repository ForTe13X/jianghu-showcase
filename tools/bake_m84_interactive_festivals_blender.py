#!/usr/bin/env python3
"""
M84 Parallel Blender 5.3.0 PBR Asset Bakery — Interactive Song Festival Gameplay (`画舫登船 · 放灯祈福 · 点茶斗艺`):
  1. m84_imperial_wishing_lantern.glb   (~0.92 m dia ornate multi-tiered gilded palace wishing lotus lantern + prayer ribbons)
  2. m84_diancha_whisk_table.glb        (~1.65 m wide x 0.95 m tall carved rosewood Chabaixi judging table + Jianzhan bowls + copper kettle)
  3. m84_lantern_pier_boarding_arch.glb (~3.85 m wide x 3.60 m tall vermilion-lacquer lantern-boat boarding pier arch + palace lanterns)

All 3 GLBs are triangulated prior to export for MikkTSpace `TANGENT` attributes, grounded flush
at `y_min = 0.0 m`, verified for bounds/triangles/tangents, and indexed in
`rust/assets/models/m84_interactive_festivals_manifest.json` (`AR7 53 -> 56`).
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
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m84_interactive_festivals"
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m84_interactive_festivals_manifest.json"
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m84_pbr_tex")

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

    yy, xx = np.mgrid[0:sz, 0:sz].astype(np.float32) / float(sz)

    # 1. Carved Song Rosewood Tea-Table Grain (deep chestnut-mahogany with subtle satin pores)
    grain = 0.5 + 0.5 * np.sin((xx * 9.0 + 0.22 * np.sin(yy * 16.0 * math.tau)) * math.tau)
    ring = 0.5 + 0.5 * np.cos(yy * 14.0 * math.tau)
    h_rw = np.clip(0.32 + 0.42 * grain + 0.18 * ring, 0.0, 1.0)
    r_rw = 0.34 + 0.14 * grain
    g_rw = 0.15 + 0.07 * grain
    b_rw = 0.09 + 0.04 * grain
    save_pair("song_rosewood_tea", np.stack([r_rw, g_rw, b_rw], axis=-1), h_rw, 4.4)

    # 2. Gilded Imperial Palace Silk Lantern Brocade (luminous golden-peach silk ribs)
    rib = 0.5 + 0.5 * np.sin(xx * 28.0 * math.tau)
    grad = np.clip(yy, 0.0, 1.0)
    h_gl = np.clip(0.30 + 0.45 * rib + 0.20 * np.sin(grad * math.pi), 0.0, 1.0)
    r_gl = np.full_like(grad, 0.99, dtype=np.float32)
    g_gl = 0.78 - 0.24 * grad + 0.05 * rib
    b_gl = 0.34 + 0.12 * rib
    save_pair("imperial_wish_silk", np.stack([r_gl, g_gl, b_gl], axis=-1), h_gl, 3.2)

    # 3. Vermilion Song Pier Lacquer Timber (cinnabar pillars + gold border fret)
    fret = ((yy < 0.10) | (yy > 0.90)).astype(np.float32)
    wood = 0.5 + 0.5 * np.sin(xx * 18.0 * math.tau)
    h_vl = np.clip(0.35 + 0.35 * fret + 0.22 * wood, 0.0, 1.0)
    r_vl = 0.58 + 0.32 * fret + 0.04 * wood
    g_vl = 0.12 + 0.58 * fret + 0.03 * wood
    b_vl = 0.09 + 0.18 * fret
    save_pair("pier_vermilion_lacquer", np.stack([r_vl, g_vl, b_vl], axis=-1), h_vl, 4.2)


WORKER_SCRIPT = r'''
import math
import sys
from pathlib import Path
import bpy
import bmesh
from mathutils import Matrix

argv = sys.argv[sys.argv.index("--") + 1 :]
asset_name = argv[0]
out_path = Path(argv[1])
tex_dir = Path(argv[2])

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene


def make_pbr_mat(name, base_rgba, rough=0.52, metal=0.0, tex_prefix=None, emit_rgba=None, emit_strength=0.0):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Base Color"].default_value = base_rgba
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metal
    if emit_rgba is not None and emit_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = emit_rgba
        bsdf.inputs["Emission Strength"].default_value = emit_strength
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    if tex_prefix:
        alb_p = tex_dir / f"{tex_prefix}_albedo.png"
        nrm_p = tex_dir / f"{tex_prefix}_normal.png"
        if alb_p.exists():
            t_alb = nt.nodes.new("ShaderNodeTexImage")
            t_alb.image = bpy.data.images.load(str(alb_p))
            t_alb.image.pack()
            nt.links.new(t_alb.outputs["Color"], bsdf.inputs["Base Color"])
        if nrm_p.exists():
            t_nrm = nt.nodes.new("ShaderNodeTexImage")
            t_nrm.image = bpy.data.images.load(str(nrm_p))
            t_nrm.image.colorspace_settings.name = "Non-Color"
            t_nrm.image.pack()
            nrm = nt.nodes.new("ShaderNodeNormalMap")
            nrm.inputs["Strength"].default_value = 0.85
            nt.links.new(t_nrm.outputs["Color"], nrm.inputs["Color"])
            nt.links.new(nrm.outputs["Normal"], bsdf.inputs["Normal"])
    return mat


def add_uv_box_project(bm, scale=0.65):
    uv_layer = bm.loops.layers.uv.verify()
    for f in bm.faces:
        n = f.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for loop in f.loops:
            v = loop.vert.co
            if az >= ax and az >= ay:
                u, w = v.x * scale, v.y * scale
            elif ax >= ay:
                u, w = v.y * scale, v.z * scale
            else:
                u, w = v.x * scale, v.z * scale
            loop[uv_layer].uv = (u, w)


def finalize_bm(name, bm, mat):
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    add_uv_box_project(bm, scale=0.62)
    bmesh.ops.triangulate(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    for poly in mesh.polygons:
        poly.use_smooth = True
    obj = bpy.data.objects.new(name, mesh)
    scene.collection.objects.link(obj)
    obj.data.materials.append(mat)
    return obj


def add_box(bm, center, size, rot_euler=(0.0, 0.0, 0.0)):
    sx, sy, sz = size
    m = Matrix.Translation(center) @ Matrix.Rotation(rot_euler[2], 4, "Z") @ Matrix.Rotation(rot_euler[1], 4, "Y") @ Matrix.Rotation(rot_euler[0], 4, "X")
    m = m @ Matrix.Diagonal((sx, sy, sz, 1.0))
    bmesh.ops.create_cube(bm, size=1.0, matrix=m)


def add_cyl(bm, center, radius, height, segs=14, rot_euler=(0.0, 0.0, 0.0)):
    m = Matrix.Translation(center) @ Matrix.Rotation(rot_euler[2], 4, "Z") @ Matrix.Rotation(rot_euler[1], 4, "Y") @ Matrix.Rotation(rot_euler[0], 4, "X")
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=True, segments=segs, radius1=radius, radius2=radius, depth=height, matrix=m)


def add_tapered_cyl(bm, center, r1, r2, height, segs=14, rot_euler=(0.0, 0.0, 0.0)):
    m = Matrix.Translation(center) @ Matrix.Rotation(rot_euler[2], 4, "Z") @ Matrix.Rotation(rot_euler[1], 4, "Y") @ Matrix.Rotation(rot_euler[0], 4, "X")
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=True, segments=segs, radius1=r1, radius2=r2, depth=height, matrix=m)


def build_imperial_wishing_lantern():
    # ~0.92 m dia ornate multi-tiered gilded Song palace wishing lotus lantern (`皇家祈福莲灯`)
    mat_wood = make_pbr_mat("LotusFloatWood", (0.38, 0.18, 0.10, 1.0), rough=0.58, metal=0.05, tex_prefix="song_rosewood_tea")
    mat_petal = make_pbr_mat("WishLotusSilk", (1.0, 0.78, 0.36, 1.0), rough=0.35, metal=0.05, tex_prefix="imperial_wish_silk", emit_rgba=(1.0, 0.72, 0.24, 1.0), emit_strength=1.9)
    mat_gilt = make_pbr_mat("WishGiltCrown", (0.95, 0.78, 0.30, 1.0), rough=0.22, metal=0.92)
    mat_core = make_pbr_mat("WishJadeCore", (1.0, 0.92, 0.62, 1.0), rough=0.14, metal=0.0, emit_rgba=(1.0, 0.86, 0.42, 1.0), emit_strength=4.6)

    bm_w = bmesh.new()
    # Octagonal buoyant sandalwood lotus saucer (`dia = 0.90 m`)
    add_tapered_cyl(bm_w, (0.0, 0.0, 0.045), 0.38, 0.45, 0.09, segs=16)
    finalize_bm("wish_float_base", bm_w, mat_wood)

    # Outer whorl (10 wide gilded rose-amber petals) + inner whorl (8 upright glowing petals)
    bm_p = bmesh.new()
    for i in range(10):
        ang = (i / 10.0) * math.tau
        cx = math.cos(ang) * 0.29
        cy = math.sin(ang) * 0.29
        add_box(bm_p, (cx, cy, 0.16), (0.20, 0.045, 0.26), rot_euler=(0.62, 0.0, ang + math.pi * 0.5))
    for i in range(8):
        ang = ((i + 0.5) / 8.0) * math.tau
        cx = math.cos(ang) * 0.17
        cy = math.sin(ang) * 0.17
        add_box(bm_p, (cx, cy, 0.25), (0.14, 0.038, 0.28), rot_euler=(0.30, 0.0, ang + math.pi * 0.5))
    finalize_bm("wish_petals", bm_p, mat_petal)

    # Ornate gilt palace crown ring & prayer ribbon finial
    bm_g = bmesh.new()
    add_cyl(bm_g, (0.0, 0.0, 0.42), 0.12, 0.04, segs=12)
    add_tapered_cyl(bm_g, (0.0, 0.0, 0.50), 0.07, 0.015, 0.14, segs=10)
    finalize_bm("wish_gilt_crown", bm_g, mat_gilt)

    # Luminous amber-gold candle crystal dome inside lotus heart
    bm_c = bmesh.new()
    add_tapered_cyl(bm_c, (0.0, 0.0, 0.26), 0.11, 0.08, 0.24, segs=12)
    finalize_bm("wish_flame_core", bm_c, mat_core)


def build_diancha_whisk_table():
    # ~1.65 m wide x 0.95 m tall carved rosewood Song `茶百戏` master judging table
    mat_rose = make_pbr_mat("ChabaixiRosewood", (0.34, 0.15, 0.09, 1.0), rough=0.40, metal=0.04, tex_prefix="song_rosewood_tea")
    mat_bowl = make_pbr_mat("JianzhanGlaze", (0.08, 0.09, 0.11, 1.0), rough=0.16, metal=0.22)
    mat_foam = make_pbr_mat("DianchaTeaFoam", (0.95, 0.96, 0.92, 1.0), rough=0.38, metal=0.0, emit_rgba=(0.94, 0.96, 0.90, 1.0), emit_strength=0.35)
    mat_copper = make_pbr_mat("TangpingCopper", (0.86, 0.56, 0.24, 1.0), rough=0.26, metal=0.90)
    mat_bamboo = make_pbr_mat("ChaxianBamboo", (0.76, 0.64, 0.34, 1.0), rough=0.52, metal=0.0)

    bm_r = bmesh.new()
    # Tabletop (`1.64 m x 0.86 m` at `z = 0.78 m`), carved apron, 4 curved legs & stretcher rails
    add_box(bm_r, (0.0, 0.0, 0.78), (1.64, 0.86, 0.075))
    add_box(bm_r, (0.0, 0.0, 0.70), (1.50, 0.74, 0.09))
    for lx in (-0.72, 0.72):
        for ly in (-0.34, 0.34):
            add_box(bm_r, (lx, ly, 0.38), (0.085, 0.085, 0.76))
        add_box(bm_r, (lx, 0.0, 0.18), (0.06, 0.68, 0.06))
    add_box(bm_r, (0.0, 0.0, 0.18), (1.42, 0.07, 0.06))
    finalize_bm("table_rosewood", bm_r, mat_rose)

    # 3 Black Jianzhan hare's-fur tea bowls (`建盏`) arranged for the 3 masters
    bm_b = bmesh.new()
    for bx in (-0.42, 0.0, 0.42):
        add_tapered_cyl(bm_b, (bx, 0.08, 0.86), 0.06, 0.125, 0.095, segs=16)
    finalize_bm("jianzhan_bowls", bm_b, mat_bowl)

    # White whipped `汤花咬盏` Diancha tea foam domes crowning each bowl
    bm_f = bmesh.new()
    for bx in (-0.42, 0.0, 0.42):
        add_cyl(bm_f, (bx, 0.08, 0.905), 0.105, 0.018, segs=14)
    finalize_bm("diancha_foam", bm_f, mat_foam)

    # Copper *Tangping* long-spouted Song boiling ewer (`汤瓶`) + gilded plaque
    bm_c = bmesh.new()
    add_tapered_cyl(bm_c, (-0.64, -0.18, 0.88), 0.095, 0.055, 0.15, segs=14)
    add_cyl(bm_c, (-0.64, -0.18, 0.94), 0.04, 0.04, segs=12)
    add_cyl(bm_c, (-0.54, -0.18, 0.90), 0.016, 0.14, segs=8, rot_euler=(0.0, 1.05, 0.0))
    # Gilded `斗茶雅集` tabletop trophy tablet
    add_box(bm_c, (0.64, -0.20, 0.90), (0.18, 0.04, 0.16))
    finalize_bm("copper_tangping_trophy", bm_c, mat_copper)

    # 3 Bamboo *Chaxian* whisks (`茶筅`) beside the Jianzhan bowls
    bm_ch = bmesh.new()
    for bx in (-0.28, 0.14, 0.56):
        add_tapered_cyl(bm_ch, (bx, -0.14, 0.87), 0.028, 0.018, 0.11, segs=10, rot_euler=(0.25, 0.0, 0.0))
    finalize_bm("bamboo_whisks", bm_ch, mat_bamboo)


def build_lantern_pier_boarding_arch():
    # ~3.85 m wide x 3.60 m tall vermilion-lacquer riverside lantern-boat boarding pier arch (`画舫登船牌坊`)
    mat_vermilion = make_pbr_mat("PierVermilion", (0.58, 0.13, 0.10, 1.0), rough=0.46, metal=0.06, tex_prefix="pier_vermilion_lacquer")
    mat_roof = make_pbr_mat("PierSlateRoof", (0.20, 0.23, 0.28, 1.0), rough=0.52, metal=0.10)
    mat_stone = make_pbr_mat("PierStonePlinth", (0.48, 0.47, 0.44, 1.0), rough=0.84, metal=0.02)
    mat_lantern = make_pbr_mat("PierPalaceLantern", (1.0, 0.84, 0.46, 1.0), rough=0.28, metal=0.0, tex_prefix="imperial_wish_silk", emit_rgba=(1.0, 0.76, 0.30, 1.0), emit_strength=3.0)
    mat_gilt = make_pbr_mat("PierGiltPlaque", (0.94, 0.76, 0.28, 1.0), rough=0.24, metal=0.92)

    bm_s = bmesh.new()
    # Twin carved stone drum plinths & mooring bollards (`z = 0.0 .. 0.48`)
    for sx in (-1.52, 1.52):
        add_box(bm_s, (sx, 0.0, 0.22), (0.62, 0.62, 0.44))
        add_cyl(bm_s, (sx * 1.18, 0.46, 0.36), 0.14, 0.72, segs=12)
    finalize_bm("pier_stone_plinths", bm_s, mat_stone)

    bm_v = bmesh.new()
    # Twin tall vermilion lacquer columns (`z = 0.42 .. 3.12`) + double lintel crossbeams & dougong brackets
    for sx in (-1.52, 1.52):
        add_cyl(bm_v, (sx, 0.0, 1.76), 0.15, 2.70, segs=14)
        add_box(bm_v, (sx, 0.0, 2.86), (0.34, 0.68, 0.16))
    add_box(bm_v, (0.0, 0.0, 2.66), (3.50, 0.22, 0.22))
    add_box(bm_v, (0.0, 0.0, 3.04), (3.65, 0.24, 0.20))
    finalize_bm("pier_vermilion_frame", bm_v, mat_vermilion)

    # Curved dark-slate Song pavilion roof (`3.85 m` wide x `z = 3.15 .. 3.60`)
    bm_r = bmesh.new()
    add_box(bm_r, (0.0, 0.34, 3.30), (3.85, 0.82, 0.12), rot_euler=(-0.38, 0.0, 0.0))
    add_box(bm_r, (0.0, -0.34, 3.30), (3.85, 0.82, 0.12), rot_euler=(0.38, 0.0, 0.0))
    add_box(bm_r, (0.0, 0.0, 3.52), (3.85, 0.20, 0.14))
    finalize_bm("pier_roof", bm_r, mat_roof)

    # Glowing twin hanging palace lanterns (`z = 2.08 .. 2.52`)
    bm_l = bmesh.new()
    for sx in (-1.12, 1.12):
        add_tapered_cyl(bm_l, (sx, 0.0, 2.28), 0.16, 0.20, 0.38, segs=12)
    finalize_bm("pier_palace_lanterns", bm_l, mat_lantern)

    # Gilt central `画舫渡口` archway plaque
    bm_g = bmesh.new()
    add_box(bm_g, (0.0, 0.14, 2.85), (1.26, 0.06, 0.34))
    finalize_bm("pier_gilt_plaque", bm_g, mat_gilt)


BUILDERS = {
    "m84_imperial_wishing_lantern": build_imperial_wishing_lantern,
    "m84_diancha_whisk_table": build_diancha_whisk_table,
    "m84_lantern_pier_boarding_arch": build_lantern_pier_boarding_arch,
}

BUILDERS[asset_name]()

all_objs = [o for o in scene.collection.objects if o.type == "MESH"]
min_z = min((o.matrix_world @ v.co).z for o in all_objs for v in o.data.vertices)
for o in all_objs:
    o.location.z -= min_z
bpy.context.view_layer.update()

out_path.parent.mkdir(parents=True, exist_ok=True)
bpy.ops.export_scene.gltf(
    filepath=str(out_path),
    export_format="GLB",
    export_texcoords=True,
    export_normals=True,
    export_tangents=True,
    export_materials="EXPORT",
    export_yup=True,
    export_apply=True,
)
'''


def verify_glb(path: Path) -> dict:
    raw = path.read_bytes()
    magic, version, _ = struct.unpack("<III", raw[:12])
    assert magic == 0x46546C67 and version == 2, f"Invalid GLB header: {path}"
    chunk_len, chunk_type = struct.unpack("<II", raw[12:20])
    assert chunk_type == 0x4E4F534A
    gltf = json.loads(raw[20 : 20 + chunk_len].decode("utf-8"))
    accessors = gltf.get("accessors", [])
    tris = 0
    tangents_ok = True
    mins = [1e9, 1e9, 1e9]
    maxs = [-1e9, -1e9, -1e9]
    for mesh in gltf.get("meshes", []):
        for prim in mesh.get("primitives", []):
            attrs = prim.get("attributes", {})
            if "TANGENT" not in attrs:
                tangents_ok = False
            pos_acc = accessors[attrs["POSITION"]]
            for i in range(3):
                mins[i] = min(mins[i], pos_acc["min"][i])
                maxs[i] = max(maxs[i], pos_acc["max"][i])
            if "indices" in prim:
                tris += accessors[prim["indices"]]["count"] // 3
            else:
                tris += pos_acc["count"] // 3
    ext = [round(maxs[i] - mins[i], 3) for i in range(3)]
    return {
        "file": str(path.relative_to(REPO_ROOT)).replace("\\", "/"),
        "bytes": len(raw),
        "triangles": tris,
        "extents_m": ext,
        "y_min_m": round(mins[1], 4),
        "tangents": tangents_ok,
    }


def bake_one(blender_exe: str, worker_py: Path, name: str) -> tuple[str, dict, float]:
    t0 = time.perf_counter()
    out_glb = OUT_DIR / f"{name}.glb"
    proc = subprocess.run(
        [blender_exe, "--background", "--factory-startup", "--python", str(worker_py), "--", name, str(out_glb), str(TEX_CACHE_DIR)],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    if proc.returncode != 0 or not out_glb.exists():
        raise RuntimeError(f"Blender failed on {name}:\n{proc.stdout[-800:]}\n{proc.stderr[-800:]}")
    meta = verify_glb(out_glb)
    return name, meta, round(time.perf_counter() - t0, 2)


def main() -> int:
    t_start = time.perf_counter()
    blender_exe = find_blender()
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    generate_pbr_kit()

    assets = [
        "m84_imperial_wishing_lantern",
        "m84_diancha_whisk_table",
        "m84_lantern_pier_boarding_arch",
    ]
    tmp_dir = Path(r"E:\tmp\jianghu")
    tmp_dir.mkdir(parents=True, exist_ok=True)
    fd, wpath = tempfile.mkstemp(prefix="m84_worker_", suffix=".py", dir=str(tmp_dir))
    os.close(fd)
    worker_py = Path(wpath)
    worker_py.write_text(WORKER_SCRIPT, encoding="utf-8")
    try:
        results = {}
        with concurrent.futures.ThreadPoolExecutor(max_workers=3) as ex:
            futs = [ex.submit(bake_one, blender_exe, worker_py, a) for a in assets]
            for fut in concurrent.futures.as_completed(futs):
                name, meta, dt = fut.result()
                results[name] = meta
                print(
                    f"  [OK] {name}: {meta['bytes']/1024:.1f} KiB | {meta['triangles']} tris | "
                    f"ext={meta['extents_m']}m | y_min={meta['y_min_m']}m | tangents={meta['tangents']} | {dt}s"
                )
                assert meta["tangents"], f"Missing MikkTSpace tangents on {name}"
                assert abs(meta["y_min_m"]) <= 0.02, f"Not flush grounded: {name} y_min={meta['y_min_m']}"
        manifest = {
            "pack": "m84_interactive_festivals",
            "title": "M84 Interactive Lantern-Boat Boarding, Chabaixi Diancha Table & Imperial Wishing Lanterns",
            "blender_exe": blender_exe,
            "total_bake_s": round(time.perf_counter() - t_start, 2),
            "assets": {k: results[k] for k in assets},
        }
        MANIFEST_PATH.write_text(json.dumps(manifest, indent=2, ensure_ascii=False), encoding="utf-8")
        print(f"[m84_bakery] ALL 3 GLBs baked in {manifest['total_bake_s']}s -> {MANIFEST_PATH}")
    finally:
        worker_py.unlink(missing_ok=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
