#!/usr/bin/env python3
"""
M89 Parallel Blender 5.3.0 PBR Asset Bakery — 2 Northern Song Wuxia Companion Signature Relic GLBs:
  1. m89_guqin_zither_prop.glb       (~1.24 m wide × 0.88 m tall — Song Zhongni-style lacquered Guqin zither on carved blackwood trestle with 13 mother-of-pearl hui studs, 7 silk strings, jade tuning pegs & silk tassel)
  2. m89_iron_chain_hook_weapon.glb  (~0.92 m wide × 1.62 m tall — Six-Doors Constabulary forged black-iron dragon-capture chain & flanged halberd-hook stand on carved stone plinth)

Both GLBs are triangulated prior to export for MikkTSpace `TANGENT` attributes, grounded flush
at `y_min = 0.0000 m`, verified for bounds/triangles/tangents, and indexed in
`rust/assets/models/m89_companion_relics_manifest.json` (`AR7 68 -> 70`).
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
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m89_companion_relics"
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m89_companion_relics_manifest.json"
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m89_pbr_tex")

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

    rng = np.random.default_rng(8901)
    n1 = rng.normal(0.0, 1.0, (sz, sz)).astype(np.float32)

    # 1. Aged Song Chestnut-Black Crackle Lacquer (`蛇腹断纹古漆`) for Guqin soundboard
    crackle = np.clip(
        0.52
        + 0.24 * np.sin(xx * 34.0 * np.pi + 0.6 * np.sin(yy * 14.0 * np.pi))
        + 0.14 * np.cos(yy * 18.0 * np.pi)
        + 0.08 * n1,
        0.0,
        1.0,
    )
    lacquer = np.stack(
        [0.16 + 0.14 * crackle, 0.07 + 0.07 * crackle, 0.04 + 0.04 * crackle],
        axis=-1,
    )
    save_pair("song_lacquer", lacquer, crackle, 3.6)

    # 2. Carved Zitan Blackwood Timber (`紫檀琴案`)
    grain = np.clip(
        0.5 + 0.28 * np.sin(yy * 42.0 * np.pi + 1.8 * np.sin(xx * 6.0 * np.pi)) + 0.10 * n1,
        0.0,
        1.0,
    )
    zitan = np.stack(
        [0.24 + 0.12 * grain, 0.14 + 0.08 * grain, 0.09 + 0.05 * grain],
        axis=-1,
    )
    save_pair("zitan_wood", zitan, grain, 3.8)

    # 3. Forged Damascus Black Iron (`玄铁锁链`)
    forge = np.clip(
        0.5 + 0.22 * np.sin((xx * 24.0 + yy * 18.0) * np.pi) + 0.18 * n1,
        0.0,
        1.0,
    )
    iron = np.stack(
        [0.20 + 0.13 * forge, 0.22 + 0.14 * forge, 0.25 + 0.15 * forge],
        axis=-1,
    )
    save_pair("forged_iron", iron, forge, 4.8)

    # 4. Gilded Six-Doors Constable Brass & Crimson Tassel Silk
    chased = np.clip(
        0.5 + 0.24 * np.sin(yy * 30.0 * np.pi) + 0.14 * np.cos(xx * 22.0 * np.pi) + 0.06 * n1,
        0.0,
        1.0,
    )
    brass = np.stack(
        [0.72 + 0.16 * chased, 0.56 + 0.14 * chased, 0.22 + 0.08 * chased],
        axis=-1,
    )
    save_pair("constable_brass", brass, chased, 3.2)

    # 5. Carved Ashlar Stone Plinth (`青石座`)
    stone = np.clip(
        0.5 + 0.22 * np.sin(xx * 14.0 * np.pi) * np.cos(yy * 16.0 * np.pi) + 0.16 * n1,
        0.0,
        1.0,
    )
    ashlar = np.stack(
        [0.36 + 0.14 * stone, 0.38 + 0.14 * stone, 0.40 + 0.13 * stone],
        axis=-1,
    )
    save_pair("stone_plinth", ashlar, stone, 4.2)


COMMON_HEADER = r'''
import math
import sys
from pathlib import Path
import bpy
import bmesh
from mathutils import Matrix, Vector

argv = sys.argv
out_path = Path(argv[argv.index("--") + 1])
tex_dir = Path(argv[argv.index("--") + 2])

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene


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


GUQIN_SCRIPT = COMMON_HEADER + r'''
mat_lacquer = make_pbr_mat("GuqinLacquer", (0.20, 0.09, 0.05, 1.0), roughness=0.22, metallic=0.05, tex_key="song_lacquer")
mat_zitan = make_pbr_mat("ZitanTable", (0.28, 0.16, 0.10, 1.0), roughness=0.46, metallic=0.02, tex_key="zitan_wood")
mat_brass = make_pbr_mat("BrassFittings", (0.82, 0.65, 0.24, 1.0), roughness=0.28, metallic=0.88, tex_key="constable_brass")
mat_jade = make_pbr_mat(
    "JadeHui",
    (0.42, 0.88, 0.78, 1.0),
    roughness=0.18,
    metallic=0.10,
    emission=(0.24, 0.85, 0.72, 1.0),
    em_str=0.45,
)
mat_silk = make_pbr_mat("SilkStrings", (0.94, 0.88, 0.72, 1.0), roughness=0.35, metallic=0.15)
mat_crimson = make_pbr_mat("SilkTassel", (0.76, 0.16, 0.14, 1.0), roughness=0.62, metallic=0.02)

objs = []

# 1. Carved Song Blackwood Guqin Recital Trestle Table (`紫檀琴案`, 1.24 m × 0.42 m × 0.74 m)
table_h = 0.74
objs.append(add_box("TableTop", (1.24, 0.42, 0.055), (0.0, 0.0, table_h), mat_zitan))
objs.append(add_box("TableApronF", (1.14, 0.028, 0.075), (0.0, -0.175, table_h - 0.062), mat_zitan))
objs.append(add_box("TableApronB", (1.14, 0.028, 0.075), (0.0, 0.175, table_h - 0.062), mat_zitan))
# End-scroll flanges (`翘头案`)
for sx in (-1.0, 1.0):
    objs.append(add_box(f"ScrollHead_{sx}", (0.06, 0.44, 0.085), (sx * 0.61, 0.0, table_h + 0.025), mat_zitan))
    objs.append(add_box(f"EndStretcher_{sx}", (0.055, 0.36, 0.045), (sx * 0.48, 0.0, 0.16), mat_zitan))
    objs.append(add_box(f"EndFoot_{sx}", (0.08, 0.40, 0.045), (sx * 0.48, 0.0, 0.022), mat_zitan))
    for sy in (-0.155, 0.155):
        objs.append(add_cyl(f"Leg_{sx}_{sy}", 0.026, table_h - 0.04, (sx * 0.48, sy, table_h * 0.5), mat_zitan, segs=16))
        objs.append(add_cyl(f"LegCollar_{sx}_{sy}", 0.032, 0.035, (sx * 0.48, sy, 0.07), mat_brass, segs=16))
# Lower resonance shelf & incense box
objs.append(add_box("LowerShelf", (0.94, 0.28, 0.026), (0.0, 0.0, 0.20), mat_zitan))
objs.append(add_cyl("IncenseBox", 0.065, 0.055, (-0.28, 0.0, 0.24), mat_brass, segs=18))

# 2. Song Zhongni-style 7-String Guqin (`焦尾七弦琴`, 1.18 m long, arched paulownia soundboard!)
qin_z = table_h + 0.062
# Sculpted arched Guqin body (head broader 0.21m -> waist pinched -> tail 0.14m)
segs_x = [
    (-0.56, 0.14, 0.042),
    (-0.36, 0.15, 0.046),
    (-0.18, 0.135, 0.048),  # Zhongni waist notch
    (0.05, 0.185, 0.052),
    (0.32, 0.205, 0.054),
    (0.46, 0.175, 0.050),  # Shoulder notch
    (0.58, 0.195, 0.046),
]
for i in range(len(segs_x) - 1):
    x0, w0, h0 = segs_x[i]
    x1, w1, h1 = segs_x[i + 1]
    xm = 0.5 * (x0 + x1)
    dx = x1 - x0 + 0.014
    wm = 0.5 * (w0 + w1)
    hm = 0.5 * (h0 + h1)
    objs.append(add_box(f"QinBody_{i}", (dx, wm, hm), (xm, 0.0, qin_z), mat_lacquer))
    # Arched cambered top deck
    objs.append(add_cyl(f"QinArch_{i}", wm * 0.46, dx, (xm, 0.0, qin_z + hm * 0.34), mat_lacquer, segs=16, rot=(0.0, math.pi * 0.5, 0.0)))

# Yue-shan bridge (`岳山`), Long-yin tail bridge (`龙龈`), and 7 Jade Tuning Pegs (`琴轸`)
objs.append(add_box("YueShan", (0.032, 0.19, 0.036), (0.50, 0.0, qin_z + 0.038), mat_zitan))
objs.append(add_box("LongYin", (0.026, 0.14, 0.028), (-0.52, 0.0, qin_z + 0.032), mat_zitan))
for s_idx in range(7):
    sy = -0.066 + s_idx * 0.022
    # Silk string stretched taut from YueShan to LongYin
    objs.append(add_cyl(f"String_{s_idx}", 0.0024, 1.02, (-0.01, sy, qin_z + 0.055), mat_silk, segs=8, rot=(0.0, math.pi * 0.5, 0.0)))
    # Jade tuning peg underneath head
    objs.append(add_cyl(f"Peg_{s_idx}", 0.008, 0.048, (0.52, sy, qin_z - 0.022), mat_jade, segs=10))
    # Crimson silk tassel drops
    if s_idx in (1, 3, 5):
        objs.append(add_cone(f"Tassel_{s_idx}", 0.016, 0.006, 0.14, (0.56, sy * 1.15, qin_z - 0.10), mat_crimson, segs=10))

# 13 Luminous Mother-of-Pearl / Jade `徽` Harmonic Position Inlays along outer edge
hui_xs = [-0.42, -0.35, -0.27, -0.19, -0.11, -0.02, 0.06, 0.14, 0.22, 0.30, 0.37, 0.42, 0.46]
for hi, hx in enumerate(hui_xs):
    r_dot = 0.0075 if hi == 6 else 0.0055
    objs.append(add_cyl(f"Hui_{hi}", r_dot, 0.006, (hx, -0.078, qin_z + 0.052), mat_jade, segs=10))

# Bronze scholar's corner lotus medallions on the table
for sx in (-0.54, 0.54):
    objs.append(add_torus(f"BronzeRing_{sx}", 0.035, 0.008, (sx, -0.18, table_h - 0.065), mat_brass, maj_seg=18, min_seg=8, rot=(math.pi * 0.5, 0.0, 0.0)))

finalize_and_export(objs, out_path)
'''


CHAIN_HOOK_SCRIPT = COMMON_HEADER + r'''
mat_stone = make_pbr_mat("StonePlinth", (0.40, 0.42, 0.44, 1.0), roughness=0.78, metallic=0.04, tex_key="stone_plinth")
mat_iron = make_pbr_mat("ForgedIron", (0.24, 0.26, 0.30, 1.0), roughness=0.38, metallic=0.86, tex_key="forged_iron")
mat_brass = make_pbr_mat("ConstableBrass", (0.84, 0.66, 0.24, 1.0), roughness=0.28, metallic=0.90, tex_key="constable_brass")
mat_zitan = make_pbr_mat("RackTimber", (0.26, 0.15, 0.10, 1.0), roughness=0.48, metallic=0.04, tex_key="zitan_wood")
mat_crimson = make_pbr_mat("ConstablePlume", (0.78, 0.14, 0.12, 1.0), roughness=0.58, metallic=0.02)

objs = []

# 1. Carved Octagonal Six-Doors Stone Pedestal (`六扇门青石兵器座`)
objs.append(add_cyl("StoneBaseLower", 0.44, 0.14, (0.0, 0.0, 0.07), mat_stone, segs=8))
objs.append(add_cyl("StoneBaseUpper", 0.36, 0.12, (0.0, 0.0, 0.20), mat_stone, segs=8))
objs.append(add_torus("BaseBrassTrim", 0.36, 0.018, (0.0, 0.0, 0.26), mat_brass, maj_seg=24, min_seg=10))

# 2. Twin Vertical Blackwood & Iron Rack Uprights (`玄铁兵器架`) + Crossbeams
for sx in (-0.30, 0.30):
    objs.append(add_cyl(f"RackPost_{sx}", 0.036, 1.24, (sx, 0.0, 0.86), mat_zitan, segs=16))
    objs.append(add_cyl(f"PostShoe_{sx}", 0.046, 0.09, (sx, 0.0, 0.30), mat_brass, segs=16))
    objs.append(add_cone(f"PostFinial_{sx}", 0.048, 0.012, 0.14, (sx, 0.0, 1.54), mat_brass, segs=16))
objs.append(add_box("UpperCrossbeam", (0.88, 0.055, 0.068), (0.0, 0.0, 1.38), mat_zitan))
objs.append(add_box("LowerCrossbeam", (0.70, 0.048, 0.054), (0.0, 0.0, 0.56), mat_zitan))
# Imperial Six-Doors plaque (`六扇门铁牌`) at top center
objs.append(add_box("ImperialPlaque", (0.24, 0.036, 0.18), (0.0, 0.0, 1.46), mat_brass))
objs.append(add_box("PlaqueCore", (0.18, 0.042, 0.12), (0.0, 0.0, 1.46), mat_iron))

# 3. Hero Weapon: Forged Black-Iron Dragon-Capture Flanged Hook-Halberd (`玄铁擒龙钩戟`, angled hero silhouette!)
objs.append(add_cyl("HalberdShaft", 0.022, 1.42, (0.0, 0.05, 0.94), mat_iron, segs=16, rot=(0.0, 0.14, 0.0)))
objs.append(add_cyl("HalberdGripBand", 0.028, 0.26, (-0.04, 0.05, 0.66), mat_crimson, segs=16, rot=(0.0, 0.14, 0.0)))
objs.append(add_cone("HalberdSpearTip", 0.042, 0.004, 0.26, (0.11, 0.05, 1.68), mat_iron, segs=12, rot=(0.0, 0.14, 0.0)))
# Curved crescent dragon-hook blades flanking the spearhead
objs.append(add_torus("HookBladeR", 0.11, 0.018, (0.20, 0.05, 1.48), mat_iron, maj_seg=20, min_seg=8, rot=(math.pi * 0.5, 0.25, 0.0)))
objs.append(add_box("HookBladeL", (0.14, 0.018, 0.085), (-0.02, 0.05, 1.46), mat_iron, rot=(0.0, -0.45, 0.0)))
objs.append(add_cone("CrimsonTassel", 0.048, 0.015, 0.18, (0.07, 0.05, 1.32), mat_crimson, segs=14))

# 4. Heavy Forged Interlocking Dragon-Bind Iron Chain (`玄铁擒龙锁链`, 14 sculpted torus links draped from rack!)
for k in range(14):
    u = k / 13.0
    cx = -0.26 + u * 0.52
    sag = math.sin(u * math.pi) * 0.34
    cz = 1.24 - sag
    cy = -0.08 - math.sin(u * math.pi) * 0.06
    rot = (math.pi * 0.5, 0.0, 0.0) if (k % 2 == 0) else (0.0, 0.0, math.pi * 0.2)
    objs.append(add_torus(f"ChainLink_{k}", 0.034, 0.010, (cx, cy, cz), mat_iron, maj_seg=14, min_seg=8, rot=rot))

# Weighted iron dragon-shackle cuff & grapple anchor resting on lower pedestal
for side in (-1.0, 1.0):
    objs.append(add_torus(f"Shackle_{side}", 0.068, 0.018, (side * 0.22, -0.14, 0.34), mat_iron, maj_seg=18, min_seg=8))
    objs.append(add_cyl(f"ShacklePin_{side}", 0.014, 0.12, (side * 0.22, -0.14, 0.34), mat_brass, segs=12, rot=(0.0, math.pi * 0.5, 0.0)))

finalize_and_export(objs, out_path)
'''


ASSETS = [
    ("m89_guqin_zither_prop.glb", GUQIN_SCRIPT, "Song Zhongni-style Lacquered Guqin on Blackwood Recital Table"),
    ("m89_iron_chain_hook_weapon.glb", CHAIN_HOOK_SCRIPT, "Six-Doors Constabulary Forged Iron Dragon-Bind Chain & Hook Stand"),
]


def inspect_glb(glb_path: Path) -> dict:
    raw = glb_path.read_bytes()
    magic, version, _length = struct.unpack_from("<III", raw, 0)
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
    print(f"[m89_bakery] Blender={blender} | baking {len(ASSETS)} companion relic GLBs in parallel...")
    results = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        futs = [pool.submit(bake_one, blender, fn, sc, desc) for fn, sc, desc in ASSETS]
        for f in concurrent.futures.as_completed(futs):
            r = f.result()
            results.append(r)
            print(
                f"  [ok] {r['file']:<34} tris={r['triangles']:>5}  bounds={r['bounds_m']}  y_min={r['y_min']:.4f}  tangents={r['has_tangents']}  ({r['elapsed_s']}s)"
            )
    results.sort(key=lambda x: x["file"])
    manifest = {
        "milestone": "M89",
        "pack_name": "m89_companion_relics",
        "blender": blender,
        "asset_count": len(results),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"[m89_bakery] Manifest written: {MANIFEST_PATH}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
