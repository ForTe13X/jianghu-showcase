#!/usr/bin/env python3
"""
M90 Parallel Blender 5.3.0 PBR Asset Bakery — 2 Northern Song Culinary Mastery (`神级庖厨`) Hero GLBs:
  1. m90_song_celadon_banquet_tureen.glb (~0.92 m wide × 0.90 m tall — Imperial Ru-Ware Sky-Blue Celadon lotus banquet tureen & gilded brass warming pedestal with crab-stuffed orange centerpiece, Jian hare's-fur tea cup & carved lacquered dining stand)
  2. m90_bronze_wok_ladle_stand.glb      (~1.20 m wide × 1.12 m tall — Northern Song masonry wok hearth with glowing charcoal embers, hammered cast-iron round wok, hanging bronze ladle/spatula rack, celadon spice jars & cedar prep deck)

Both GLBs are triangulated prior to export for MikkTSpace `TANGENT` attributes, grounded flush
at `y_min = 0.0000 m`, verified for bounds/triangles/tangents, and indexed in
`rust/assets/models/m90_culinary_mastery_manifest.json` (`AR7 70 -> 72`).
"""

from __future__ import annotations

import concurrent.futures
import json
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
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m90_culinary_mastery"
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m90_culinary_mastery_manifest.json"
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m90_pbr_tex")

BLENDER_CANDIDATES = [
    Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe"),
    Path(r"H:\Dev\Blender\blender-5.3.0\blender.exe"),
    Path(r"E:\Tools\Blender\blender.exe"),
    Path(r"E:\blender\blender.exe"),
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
    yy, xx = np.mgrid[0:sz, 0:sz].astype(np.float32) / sz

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
                Image.fromarray(
                    np.clip(height01 * 255.0 + 0.5, 0, 255).astype(np.uint8), "L"
                ).resize((256, 256), Image.Resampling.BILINEAR),
                dtype=np.float32,
            )
            / 255.0
        )
        Image.fromarray(scharr_normal_u8(h_ds, norm_str), "RGB").save(
            TEX_CACHE_DIR / f"{name}_normal.png", optimize=True
        )

    rng = np.random.default_rng(9001)
    n1 = rng.normal(0.0, 1.0, (sz, sz)).astype(np.float32)

    # 1. Imperial Ru-Ware Sky-Blue Celadon Ice-Crackle Glaze (`汝窑天青开片`)
    crackle = np.clip(
        0.54
        + 0.22 * np.sin((xx * 18.0 + yy * 14.0) * np.pi) * np.cos((xx * 11.0 - yy * 19.0) * np.pi)
        + 0.08 * n1,
        0.0,
        1.0,
    )
    celadon = np.stack(
        [0.44 + 0.14 * crackle, 0.66 + 0.14 * crackle, 0.64 + 0.15 * crackle],
        axis=-1,
    )
    save_pair("ru_celadon", celadon, crackle, 2.8)

    # 2. Cinnabar-Red Carved Song Lacquer (`宋雕漆`)
    carve = np.clip(
        0.5 + 0.25 * np.sin(xx * 26.0 * np.pi) * np.sin(yy * 26.0 * np.pi) + 0.08 * n1,
        0.0,
        1.0,
    )
    lacquer = np.stack(
        [0.54 + 0.18 * carve, 0.13 + 0.06 * carve, 0.10 + 0.04 * carve],
        axis=-1,
    )
    save_pair("cinnabar_lacquer", lacquer, carve, 3.6)

    # 3. Song Blue-Gray Kiln Brick Masonry (`青砖灶体`)
    row = (yy * 12.0).astype(np.int32)
    bx = (xx * 6.0 + (row % 2) * 0.5) % 1.0
    by = (yy * 12.0) % 1.0
    mortar = ((bx < 0.055) | (by < 0.085)).astype(np.float32)
    h_brick = np.clip((1.0 - mortar * 0.55) * (0.58 + 0.16 * n1), 0.0, 1.0)
    brick = np.stack(
        [
            0.34 * (1.0 - mortar * 0.25) + 0.10 * h_brick,
            0.36 * (1.0 - mortar * 0.25) + 0.10 * h_brick,
            0.38 * (1.0 - mortar * 0.25) + 0.10 * h_brick,
        ],
        axis=-1,
    )
    save_pair("hearth_brick", brick, h_brick, 4.6)

    # 4. Hammered Seasoned Cast-Iron Wok (`熟铁大锅`)
    hammer = np.clip(
        0.5 + 0.20 * np.sin(xx * 32.0 * np.pi) * np.cos(yy * 32.0 * np.pi) + 0.14 * n1,
        0.0,
        1.0,
    )
    cast_iron = np.stack(
        [0.14 + 0.09 * hammer, 0.15 + 0.09 * hammer, 0.17 + 0.10 * hammer],
        axis=-1,
    )
    save_pair("seasoned_wok", cast_iron, hammer, 4.2)

    # 5. Warm Song Cedar Prep Timber & Chased Gilded Bronze
    wood = np.clip(0.5 + 0.28 * np.sin(yy * 36.0 * np.pi + 1.4 * np.sin(xx * 8.0 * np.pi)) + 0.09 * n1, 0.0, 1.0)
    cedar = np.stack([0.46 + 0.16 * wood, 0.30 + 0.12 * wood, 0.17 + 0.08 * wood], axis=-1)
    save_pair("cedar_prep", cedar, wood, 3.6)

    bronze = np.stack([0.76 + 0.14 * hammer, 0.58 + 0.12 * hammer, 0.22 + 0.08 * hammer], axis=-1)
    save_pair("kitchen_bronze", bronze, hammer, 3.4)


COMMON_HEADER = r'''
import math
import sys
from pathlib import Path
import bpy
import bmesh

argv = sys.argv
out_path = Path(argv[argv.index("--") + 1])
tex_dir = Path(argv[argv.index("--") + 2])

bpy.ops.wm.read_factory_settings(use_empty=True)


def make_pbr_mat(name, base_rgba, roughness=0.5, metallic=0.0, tex_key=None, emission=None, em_str=0.0):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Base Color"].default_value = base_rgba
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    if emission is not None and em_str > 0.0:
        bsdf.inputs["Emission Color"].default_value = emission
        bsdf.inputs["Emission Strength"].default_value = em_str
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    if tex_key is not None:
        alb = tex_dir / f"{tex_key}_albedo.png"
        nrm = tex_dir / f"{tex_key}_normal.png"
        if alb.exists():
            img_a = bpy.data.images.load(str(alb))
            img_a.pack()
            tex_a = nt.nodes.new("ShaderNodeTexImage")
            tex_a.image = img_a
            nt.links.new(tex_a.outputs["Color"], bsdf.inputs["Base Color"])
        if nrm.exists():
            img_n = bpy.data.images.load(str(nrm))
            img_n.colorspace_settings.name = "Non-Color"
            img_n.pack()
            tex_n = nt.nodes.new("ShaderNodeTexImage")
            tex_n.image = img_n
            nmap = nt.nodes.new("ShaderNodeNormalMap")
            nmap.inputs["Strength"].default_value = 0.85
            nt.links.new(tex_n.outputs["Color"], nmap.inputs["Color"])
            nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])
    return mat


def finalize_and_export(objs, path):
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.object.join()
    merged = bpy.context.active_object
    merged.name = path.stem

    bm = bmesh.new()
    bm.from_mesh(merged.data)
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    uv_layer = bm.loops.layers.uv.verify()
    for f in bm.faces:
        n = f.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for loop in f.loops:
            co = loop.vert.co
            if az >= ax and az >= ay:
                u, v = co.x * 1.4, co.y * 1.4
            elif ax >= ay:
                u, v = co.y * 1.4, co.z * 1.4
            else:
                u, v = co.x * 1.4, co.z * 1.4
            loop[uv_layer].uv = (u, v)
    min_z = min(v.co.z for v in bm.verts)
    for v in bm.verts:
        v.co.z -= min_z
    bm.to_mesh(merged.data)
    bm.free()
    merged.data.update()

    path.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=str(path),
        export_format="GLB",
        export_tangents=True,
        export_normals=True,
        export_texcoords=True,
        export_materials="EXPORT",
        use_selection=True,
    )


def add_box(name, size, loc, mat, rot=(0.0, 0.0, 0.0)):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    o.scale = size
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    o.data.materials.append(mat)
    return o


def add_cyl(name, r, h, loc, mat, segs=20, rot=(0.0, 0.0, 0.0)):
    bpy.ops.mesh.primitive_cylinder_add(vertices=segs, radius=r, depth=h, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    o.data.materials.append(mat)
    return o


def add_cone(name, r1, r2, h, loc, mat, segs=20, rot=(0.0, 0.0, 0.0)):
    bpy.ops.mesh.primitive_cone_add(vertices=segs, radius1=r1, radius2=r2, depth=h, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    o.data.materials.append(mat)
    return o


def add_sphere(name, r, loc, mat, segs=18, rings=12, scale=(1.0, 1.0, 1.0)):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segs, ring_count=rings, radius=r, location=loc)
    o = bpy.context.active_object
    o.name = name
    o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    o.data.materials.append(mat)
    return o


def add_torus(name, maj_r, min_r, loc, mat, maj_seg=24, min_seg=10, rot=(0.0, 0.0, 0.0)):
    bpy.ops.mesh.primitive_torus_add(
        major_radius=maj_r,
        minor_radius=min_r,
        major_segments=maj_seg,
        minor_segments=min_seg,
        location=loc,
        rotation=rot,
    )
    o = bpy.context.active_object
    o.name = name
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    o.data.materials.append(mat)
    return o
'''


TUREEN_SCRIPT = COMMON_HEADER + r'''
mat_celadon = make_pbr_mat("RuCeladon", (0.56, 0.78, 0.76, 1.0), roughness=0.16, metallic=0.05, tex_key="ru_celadon")
mat_lacquer = make_pbr_mat("SongLacquer", (0.62, 0.16, 0.12, 1.0), roughness=0.28, metallic=0.04, tex_key="cinnabar_lacquer")
mat_bronze = make_pbr_mat("WarmingBrass", (0.84, 0.66, 0.24, 1.0), roughness=0.26, metallic=0.88, tex_key="kitchen_bronze")
mat_orange = make_pbr_mat("CrabOrange", (0.94, 0.48, 0.10, 1.0), roughness=0.38, metallic=0.02)
mat_jian = make_pbr_mat("JianWareTea", (0.14, 0.11, 0.10, 1.0), roughness=0.24, metallic=0.15)
mat_foam = make_pbr_mat("TeaFoam", (0.92, 0.94, 0.88, 1.0), roughness=0.45, metallic=0.02)

objs = []

# 1. Carved Cinnabar-Lacquer Round Banquet Pedestal Stand (`雕漆圆膳桌`, 0.90 m dia × 0.64 m tall)
top_z = 0.64
objs.append(add_cyl("BanquetTop", 0.45, 0.048, (0.0, 0.0, top_z), mat_lacquer, segs=28))
objs.append(add_torus("BanquetGoldRim", 0.45, 0.014, (0.0, 0.0, top_z + 0.01), mat_bronze, maj_seg=28, min_seg=10))
objs.append(add_cyl("LowerRing", 0.34, 0.032, (0.0, 0.0, 0.16), mat_lacquer, segs=24))
for i in range(4):
    ang = i * math.pi * 0.5 + math.pi * 0.25
    lx, ly = math.cos(ang) * 0.34, math.sin(ang) * 0.34
    objs.append(add_cyl(f"Leg_{i}", 0.030, top_z - 0.03, (lx, ly, top_z * 0.5), mat_lacquer, segs=14))
    objs.append(add_cyl(f"LegFoot_{i}", 0.038, 0.045, (lx, ly, 0.022), mat_bronze, segs=14))

# 2. Central Ru-Ware Sky-Blue Celadon Lotus Banquet Tureen (`汝窑天青莲瓣御膳盅`)
objs.append(add_cone("BrassWarmerFoot", 0.18, 0.14, 0.07, (0.0, 0.0, top_z + 0.058), mat_bronze, segs=22))
objs.append(add_sphere("CeladonBowl", 0.175, (0.0, 0.0, top_z + 0.17), mat_celadon, segs=24, rings=14, scale=(1.0, 1.0, 0.72)))
objs.append(add_torus("TureenLip", 0.168, 0.014, (0.0, 0.0, top_z + 0.235), mat_bronze, maj_seg=24, min_seg=10))
# Lotus-petal domed lid with golden crane-bud finial (`莲蕾金钮盖`)
objs.append(add_cone("CeladonLid", 0.165, 0.045, 0.095, (0.0, 0.0, top_z + 0.285), mat_celadon, segs=22))
objs.append(add_sphere("LidFinial", 0.032, (0.0, 0.0, top_z + 0.352), mat_bronze, segs=14, rings=10, scale=(0.85, 0.85, 1.25)))

# 3. Signature Northern Song Dishes Arranged Around Tureen:
#    - Crab-Stuffed Orange (`蟹酿橙`) on celadon plate
for idx, ang in enumerate((0.4, 2.5, 4.6)):
    dx, dy = math.cos(ang) * 0.29, math.sin(ang) * 0.29
    objs.append(add_cyl(f"SidePlate_{idx}", 0.092, 0.018, (dx, dy, top_z + 0.032), mat_celadon, segs=18))
    if idx == 0:
        objs.append(add_sphere("CrabOrange", 0.054, (dx, dy, top_z + 0.082), mat_orange, segs=16, rings=10, scale=(1.0, 1.0, 0.88)))
    elif idx == 1:
        # Jian-Ware Hare's-Fur Tea Bowl (`建窑兔毫盏`) with snow-white whipped tea foam (`七汤点茶`)
        objs.append(add_cone("JianBowl", 0.042, 0.072, 0.068, (dx, dy, top_z + 0.074), mat_jian, segs=18))
        objs.append(add_cyl("TeaFoam", 0.064, 0.014, (dx, dy, top_z + 0.104), mat_foam, segs=16))
    else:
        # Glazed Dongpo Braised Pork (`东坡焖肉`) cube in celadon dish
        objs.append(add_box("DongpoPork", (0.078, 0.078, 0.052), (dx, dy, top_z + 0.066), mat_lacquer))

# Gilded Song wine ewer (`天青注子`) & ivory chopsticks
objs.append(add_cyl("WineEwerBody", 0.052, 0.145, (0.18, -0.22, top_z + 0.095), mat_celadon, segs=18))
objs.append(add_cone("WineEwerNeck", 0.034, 0.022, 0.075, (0.18, -0.22, top_z + 0.20), mat_celadon, segs=16))
objs.append(add_cyl("EwerSpout", 0.010, 0.09, (0.24, -0.22, top_z + 0.14), mat_bronze, segs=10, rot=(0.0, 0.72, 0.0)))
for ci in (-0.012, 0.012):
    objs.append(add_cyl(f"Chopstick_{ci}", 0.004, 0.22, (-0.18, -0.26 + ci, top_z + 0.030), mat_foam, segs=8, rot=(0.0, math.pi * 0.5, 0.2)))

finalize_and_export(objs, out_path)
'''


WOK_HEARTH_SCRIPT = COMMON_HEADER + r'''
mat_brick = make_pbr_mat("HearthBrick", (0.42, 0.44, 0.46, 1.0), roughness=0.84, metallic=0.04, tex_key="hearth_brick")
mat_wok = make_pbr_mat("SeasonedWok", (0.18, 0.19, 0.21, 1.0), roughness=0.34, metallic=0.82, tex_key="seasoned_wok")
mat_cedar = make_pbr_mat("CedarPrep", (0.54, 0.36, 0.22, 1.0), roughness=0.52, metallic=0.02, tex_key="cedar_prep")
mat_bronze = make_pbr_mat("LadleBronze", (0.84, 0.66, 0.24, 1.0), roughness=0.28, metallic=0.90, tex_key="kitchen_bronze")
mat_celadon = make_pbr_mat("SpiceCeladon", (0.54, 0.76, 0.74, 1.0), roughness=0.20, metallic=0.04, tex_key="ru_celadon")
mat_ember = make_pbr_mat(
    "HearthEmber",
    (1.0, 0.42, 0.08, 1.0),
    roughness=0.55,
    metallic=0.0,
    emission=(1.0, 0.44, 0.10, 1.0),
    em_str=3.8,
)

objs = []

# 1. Northern Song Masonry Brick Master Wok Hearth (`大宋青砖大锅灶`, 1.18 m × 0.76 m × 0.78 m)
hearth_h = 0.76
objs.append(add_box("HearthBase", (1.18, 0.76, hearth_h), (0.0, 0.0, hearth_h * 0.5), mat_brick))
# Firebox arch recess & glowing hardwood charcoal embers (`炉膛红炭`)
objs.append(add_box("FireboxDark", (0.34, 0.08, 0.28), (-0.22, -0.36, 0.24), mat_wok))
objs.append(add_sphere("EmberGlow1", 0.12, (-0.22, -0.35, 0.18), mat_ember, segs=14, rings=10, scale=(1.1, 0.6, 0.65)))
objs.append(add_sphere("EmberGlow2", 0.09, (-0.14, -0.36, 0.17), mat_ember, segs=12, rings=8, scale=(1.0, 0.6, 0.6)))
# Raised brick chimney flue collar at rear-left
objs.append(add_box("ChimneyFlue", (0.26, 0.24, 0.36), (-0.42, 0.22, hearth_h + 0.18), mat_brick))

# 2. Seasoned Hammered Cast-Iron Round Master Wok (`熟铁双耳大锅`) seated in firebox ring
objs.append(add_torus("WokSeatingRing", 0.26, 0.028, (-0.20, -0.02, hearth_h + 0.018), mat_bronze, maj_seg=24, min_seg=10))
objs.append(add_sphere("WokBowl", 0.28, (-0.20, -0.02, hearth_h + 0.06), mat_wok, segs=24, rings=14, scale=(1.0, 1.0, 0.56)))
objs.append(add_torus("WokRim", 0.275, 0.016, (-0.20, -0.02, hearth_h + 0.14), mat_wok, maj_seg=24, min_seg=10))
# Twin bronze wok-ear handles
for sx in (-1.0, 1.0):
    objs.append(add_torus(f"WokHandle_{sx}", 0.045, 0.010, (-0.20 + sx * 0.295, -0.02, hearth_h + 0.145), mat_bronze, maj_seg=14, min_seg=8, rot=(math.pi * 0.5, 0.0, 0.0)))

# 3. Cedar Chopping & Seasoning Counter (`香柏备料台`) + Celadon Spice Jars on right half
objs.append(add_box("PrepBoard", (0.46, 0.62, 0.048), (0.34, 0.0, hearth_h + 0.024), mat_cedar))
for ji, jy in enumerate((-0.18, 0.0, 0.18)):
    objs.append(add_cyl(f"SpiceJar_{ji}", 0.052, 0.115, (0.46, jy, hearth_h + 0.105), mat_celadon, segs=16))
    objs.append(add_cyl(f"SpiceLid_{ji}", 0.036, 0.024, (0.46, jy, hearth_h + 0.172), mat_cedar, segs=14))

# 4. Rear Cedar & Bronze Utensil Rack (`铜勺铁铲挂架`) rising cleanly to 1.12 m
for rx in (0.14, 0.52):
    objs.append(add_cyl(f"RackPost_{rx}", 0.022, 0.36, (rx, 0.30, hearth_h + 0.18), mat_cedar, segs=12))
objs.append(add_box("RackBar", (0.44, 0.028, 0.032), (0.33, 0.30, hearth_h + 0.34), mat_bronze))
# Hanging Bronze Ladle & Wok Spatula
objs.append(add_cyl("LadleShaft", 0.009, 0.26, (0.24, 0.28, hearth_h + 0.21), mat_bronze, segs=10))
objs.append(add_sphere("LadleCup", 0.044, (0.24, 0.28, hearth_h + 0.095), mat_bronze, segs=14, rings=10, scale=(1.0, 0.85, 0.65)))
objs.append(add_cyl("SpatulaShaft", 0.009, 0.26, (0.40, 0.28, hearth_h + 0.21), mat_bronze, segs=10))
objs.append(add_box("SpatulaBlade", (0.068, 0.012, 0.075), (0.40, 0.28, hearth_h + 0.095), mat_bronze))

finalize_and_export(objs, out_path)
'''


ASSETS = [
    ("m90_song_celadon_banquet_tureen.glb", TUREEN_SCRIPT, "Imperial Ru-Ware Sky-Blue Celadon Lotus Banquet Tureen & Lacquered Tasting Table"),
    ("m90_bronze_wok_ladle_stand.glb", WOK_HEARTH_SCRIPT, "Northern Song Masonry Cast-Iron Master Wok Hearth & Bronze Ladle Rack"),
]


def inspect_glb(glb_path: Path) -> dict:
    raw = glb_path.read_bytes()
    magic, _version, _length = struct.unpack_from("<III", raw, 0)
    if magic != 0x46546C67:
        raise ValueError(f"Not a GLB file: {glb_path}")
    json_len, _json_type = struct.unpack_from("<II", raw, 12)
    gltf = json.loads(raw[20 : 20 + json_len].decode("utf-8"))
    tris = 0
    has_tangents = False
    mins = [1e9, 1e9, 1e9]
    maxs = [-1e9, -1e9, -1e9]
    accessors = gltf.get("accessors", [])
    for mesh in gltf.get("meshes", []):
        for prim in mesh.get("primitives", []):
            attrs = prim.get("attributes", {})
            if "TANGENT" in attrs:
                has_tangents = True
            if "indices" in prim:
                tris += accessors[prim["indices"]]["count"] // 3
            elif "POSITION" in attrs:
                tris += accessors[attrs["POSITION"]]["count"] // 3
            if "POSITION" in attrs:
                acc = accessors[attrs["POSITION"]]
                if "min" in acc and "max" in acc:
                    for i in range(3):
                        mins[i] = min(mins[i], float(acc["min"][i]))
                        maxs[i] = max(maxs[i], float(acc["max"][i]))
    return {
        "file": glb_path.name,
        "bytes": len(raw),
        "triangles": tris,
        "has_tangents": has_tangents,
        "y_min": round(mins[1], 4),
        "bounds_m": [round(maxs[i] - mins[i], 3) for i in range(3)],
    }


def bake_one(blender: str, filename: str, script_text: str, desc: str) -> dict:
    out_path = OUT_DIR / filename
    with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False, encoding="utf-8", dir=str(TEX_CACHE_DIR)) as tf:
        tf.write(script_text)
        script_path = Path(tf.name)
    try:
        t0 = time.time()
        cmd = [blender, "--background", "--python", str(script_path), "--", str(out_path), str(TEX_CACHE_DIR)]
        res = subprocess.run(cmd, capture_output=True, text=True, check=False)
        if res.returncode != 0 or not out_path.exists():
            raise RuntimeError(f"Blender failed for {filename} (rc={res.returncode}):\n{res.stderr[-800:]}")
        info = inspect_glb(out_path)
        info["description"] = desc
        info["elapsed_s"] = round(time.time() - t0, 2)
        if not info["has_tangents"]:
            raise RuntimeError(f"Missing MikkTSpace TANGENT attribute in {filename}")
        if abs(info["y_min"]) > 0.01:
            raise RuntimeError(f"Asset {filename} not grounded flush (y_min={info['y_min']})")
        return info
    finally:
        script_path.unlink(missing_ok=True)


def main() -> int:
    blender = find_blender()
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    generate_pbr_kit()
    print(f"[m90_bakery] Blender={blender} | baking {len(ASSETS)} Song culinary mastery GLBs in parallel...")
    results = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        futs = [pool.submit(bake_one, blender, fn, sc, desc) for fn, sc, desc in ASSETS]
        for f in concurrent.futures.as_completed(futs):
            r = f.result()
            results.append(r)
            print(
                f"  [ok] {r['file']:<38} tris={r['triangles']:>5}  bounds={r['bounds_m']}  y_min={r['y_min']:.4f}  tangents={r['has_tangents']}  ({r['elapsed_s']}s)"
            )
    results.sort(key=lambda x: x["file"])
    manifest = {
        "milestone": "M90",
        "pack_name": "m90_culinary_mastery",
        "blender": blender,
        "asset_count": len(results),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"[m90_bakery] Manifest written: {MANIFEST_PATH}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
