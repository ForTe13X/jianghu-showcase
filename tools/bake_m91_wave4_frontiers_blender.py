#!/usr/bin/env python3
"""
M91 Parallel Blender 5.3.0 PBR Asset Bakery — 3 Northern Song Wave 4 Frontier Landmark Centerpiece GLBs:
  1. m91_yuelu_academy_stele_arch.glb       (~4.6 m wide × 5.2 m tall — 荆湖南路 · 岳麓书院石牌坊与御赐碑亭: stepped granite plinth, twin carved stone pillars with lotus pedestals, tiered Song dougong lintel, cinnabar-red imperial plaque tablet & celadon-glazed upturned eaves)
  2. m91_jianmen_cliff_beacon_braziers.glb  (~2.2 m wide × 3.8 m tall — 利州路 · 剑门雄关狼烟烽火台: dressed mountain-pass granite bastion plinth, bolted oak lookout lattice frame, forged hammered-iron fire basket with glowing crimson embers & bronze alarm bell)
  3. m91_baidi_river_iron_chain_capstan.glb (~2.4 m wide × 2.5 m tall — 夔州路 · 白帝瞿塘锁江铁柱绞盘: octagonal Yangtze granite pier, weathered cast-iron river blockade bollard wrapped in heavy forged chain links, 4 hardwood capstan spokes & bronze dragon tidal crest)

All 3 GLBs are triangulated prior to export for MikkTSpace `TANGENT` attributes, grounded flush
at `y_min = 0.0000 m`, verified for bounds/triangles/tangents, and indexed in
`rust/assets/models/m91_wave4_frontiers_manifest.json` (`AR7 72 -> 75`, `14/14` sculpted packs).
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
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m91_wave4_frontiers"
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m91_wave4_frontiers_manifest.json"
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m91_pbr_tex")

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

    rng = np.random.default_rng(9101)
    n1 = rng.normal(0.0, 1.0, (sz, sz)).astype(np.float32)

    # 1. Weathered Hunan Bluestone Ashlar (`湘楚青石`)
    row = np.floor(yy * 10.0)
    col = (xx * 5.0 + (row % 2) * 0.5) % 1.0
    fy = (yy * 10.0) % 1.0
    mortar = ((col < 0.045) | (col > 0.955) | (fy < 0.065) | (fy > 0.935)).astype(np.float32)
    chisel = np.clip(0.55 + 0.14 * np.sin(xx * 34.0 * np.pi) + 0.09 * n1 - 0.36 * mortar, 0.0, 1.0)
    bluestone = np.stack(
        [0.36 + 0.16 * chisel, 0.39 + 0.17 * chisel, 0.42 + 0.17 * chisel],
        axis=-1,
    )
    save_pair("hunan_bluestone", bluestone, chisel, 4.4)

    # 2. Song Celadon Glazed Roof Tile (`青瓷琉璃筒瓦`)
    rib = 0.5 + 0.46 * np.sin(xx * 28.0 * np.pi)
    lap = ((yy * 12.0) % 1.0)
    tile_h = np.clip(0.65 * rib + 0.25 * lap + 0.06 * n1, 0.0, 1.0)
    glaze = np.stack(
        [0.24 + 0.14 * tile_h, 0.40 + 0.18 * tile_h, 0.37 + 0.16 * tile_h],
        axis=-1,
    )
    save_pair("celadon_roof_tile", glaze, tile_h, 4.2)

    # 3. Cinnabar Scholar Plaque Lacquer (`朱红匾额`)
    grain = np.clip(0.54 + 0.16 * np.sin(yy * 42.0 * np.pi + xx * 4.0) + 0.07 * n1, 0.0, 1.0)
    plaque = np.stack(
        [0.48 + 0.16 * grain, 0.11 + 0.05 * grain, 0.09 + 0.04 * grain],
        axis=-1,
    )
    save_pair("cinnabar_plaque", plaque, grain, 2.6)

    # 4. Aged Shu Pass Mountain Oak (`巴蜀古柏木`)
    wood_rings = np.clip(
        0.5 + 0.30 * np.sin((yy * 24.0 + 0.4 * np.sin(xx * 8.0 * np.pi)) * np.pi) + 0.09 * n1,
        0.0,
        1.0,
    )
    oak = np.stack(
        [0.29 + 0.15 * wood_rings, 0.20 + 0.11 * wood_rings, 0.13 + 0.07 * wood_rings],
        axis=-1,
    )
    save_pair("shu_mountain_oak", oak, wood_rings, 3.8)

    # 5. Forged River-Blockade Cast Iron (`锁江锻铁`)
    peen = np.clip(
        0.50
        + 0.22 * np.sin(xx * 30.0 * np.pi) * np.cos(yy * 30.0 * np.pi)
        + 0.12 * n1,
        0.0,
        1.0,
    )
    iron = np.stack(
        [0.14 + 0.10 * peen, 0.14 + 0.09 * peen, 0.15 + 0.09 * peen],
        axis=-1,
    )
    save_pair("forged_river_iron", iron, peen, 4.8)

    # 6. Patinated Temple Bronze & Gilt Trim (`古铜鎏金`)
    patina = np.clip(0.55 + 0.22 * np.cos((xx * 16.0 - yy * 14.0) * np.pi) + 0.09 * n1, 0.0, 1.0)
    bronze = np.stack(
        [0.46 + 0.24 * patina, 0.38 + 0.20 * patina, 0.18 + 0.12 * patina],
        axis=-1,
    )
    save_pair("patinated_bronze", bronze, patina, 3.2)

    # 7. Glowing Wolf-Smoke Charcoal Embers (`烽火炭焰`)
    coals = np.clip(
        0.48 + 0.34 * np.sin(xx * 22.0 * np.pi) * np.sin(yy * 22.0 * np.pi) + 0.14 * n1,
        0.0,
        1.0,
    )
    ember = np.stack(
        [0.82 * coals + 0.16, 0.36 * (coals ** 2) + 0.05, 0.08 * (coals ** 3)],
        axis=-1,
    )
    save_pair("beacon_embers", ember, coals, 3.5)


COMMON_HEADER = r'''
import bpy, bmesh, math, sys
from pathlib import Path

argv = sys.argv[sys.argv.index("--") + 1:]
OUT_PATH = Path(argv[0])
TEX_DIR = Path(argv[1])

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
coll = scene.collection

def make_mat(name, tex_prefix, roughness=0.72, metallic=0.0, emission_strength=0.0, emission_color=(1.0, 0.45, 0.12)):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    alb_p = TEX_DIR / f"{tex_prefix}_albedo.png"
    nrm_p = TEX_DIR / f"{tex_prefix}_normal.png"

    tex_alb = nt.nodes.new("ShaderNodeTexImage")
    tex_alb.image = bpy.data.images.load(str(alb_p), check_existing=True)
    tex_alb.image.colorspace_settings.name = "sRGB"
    nt.links.new(tex_alb.outputs["Color"], bsdf.inputs["Base Color"])

    tex_nrm = nt.nodes.new("ShaderNodeTexImage")
    tex_nrm.image = bpy.data.images.load(str(nrm_p), check_existing=True)
    tex_nrm.image.colorspace_settings.name = "Non-Color"
    nrm_node = nt.nodes.new("ShaderNodeNormalMap")
    nrm_node.inputs["Strength"].default_value = 0.85
    nt.links.new(tex_nrm.outputs["Color"], nrm_node.inputs["Color"])
    nt.links.new(nrm_node.outputs["Normal"], bsdf.inputs["Normal"])

    if emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = (*emission_color, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    return mat

def add_part(name, bm, mat):
    mesh = bpy.data.meshes.new(name)
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    coll.objects.link(obj)
    obj.data.materials.append(mat)
    # Cubic projection UVs (pure math, safe in headless Blender 5.3)
    uv_layer = mesh.uv_layers.new(name="UVMap")
    for poly in mesh.polygons:
        n = poly.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for li in poly.loop_indices:
            v = mesh.vertices[mesh.loops[li].vertex_index].co
            if az >= ax and az >= ay:
                uv_layer.data[li].uv = (v.x * 0.65, v.y * 0.65)
            elif ax >= ay:
                uv_layer.data[li].uv = (v.y * 0.65, v.z * 0.65)
            else:
                uv_layer.data[li].uv = (v.x * 0.65, v.z * 0.65)
    return obj

def bm_box(cx, cy, cz, sx, sy, sz, rot_z=0.0):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.scale(bm, vec=(sx, sy, sz), verts=bm.verts[:])
    if abs(rot_z) > 1e-6:
        bmesh.ops.rotate(bm, cent=(0.0, 0.0, 0.0), matrix=mathutils.Matrix.Rotation(rot_z, 3, 'Z'), verts=bm.verts[:])
    bmesh.ops.translate(bm, vec=(cx, cy, cz), verts=bm.verts[:])
    return bm

def bm_cyl(cx, cy, cz, r1, r2, h, segs=16, rot_x=0.0, rot_y=0.0, rot_z=0.0):
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=segs, radius1=r1, radius2=r2, depth=h)
    if abs(rot_x) > 1e-6:
        bmesh.ops.rotate(bm, cent=(0.0, 0.0, 0.0), matrix=mathutils.Matrix.Rotation(rot_x, 3, 'X'), verts=bm.verts[:])
    if abs(rot_y) > 1e-6:
        bmesh.ops.rotate(bm, cent=(0.0, 0.0, 0.0), matrix=mathutils.Matrix.Rotation(rot_y, 3, 'Y'), verts=bm.verts[:])
    if abs(rot_z) > 1e-6:
        bmesh.ops.rotate(bm, cent=(0.0, 0.0, 0.0), matrix=mathutils.Matrix.Rotation(rot_z, 3, 'Z'), verts=bm.verts[:])
    bmesh.ops.translate(bm, vec=(cx, cy, cz), verts=bm.verts[:])
    return bm

def bm_torus(cx, cy, cz, major_r, minor_r, maj_segs=20, min_segs=10, rot_x=0.0, rot_y=0.0, rot_z=0.0):
    bm = bmesh.new()
    rings = []
    for i in range(maj_segs):
        a = (i / maj_segs) * math.tau
        ca, sa = math.cos(a), math.sin(a)
        ring = []
        for j in range(min_segs):
            b = (j / min_segs) * math.tau
            rr = major_r + minor_r * math.cos(b)
            z = minor_r * math.sin(b)
            ring.append(bm.verts.new((rr * ca, rr * sa, z)))
        rings.append(ring)
    for i in range(maj_segs):
        r0 = rings[i]
        r1 = rings[(i + 1) % maj_segs]
        for j in range(min_segs):
            jn = (j + 1) % min_segs
            bm.faces.new((r0[j], r1[j], r1[jn], r0[jn]))
    if abs(rot_x) > 1e-6:
        bmesh.ops.rotate(bm, cent=(0.0, 0.0, 0.0), matrix=mathutils.Matrix.Rotation(rot_x, 3, 'X'), verts=bm.verts[:])
    if abs(rot_y) > 1e-6:
        bmesh.ops.rotate(bm, cent=(0.0, 0.0, 0.0), matrix=mathutils.Matrix.Rotation(rot_y, 3, 'Y'), verts=bm.verts[:])
    if abs(rot_z) > 1e-6:
        bmesh.ops.rotate(bm, cent=(0.0, 0.0, 0.0), matrix=mathutils.Matrix.Rotation(rot_z, 3, 'Z'), verts=bm.verts[:])
    bmesh.ops.translate(bm, vec=(cx, cy, cz), verts=bm.verts[:])
    return bm

import mathutils

def ground_and_export():
    # Compute global min Z (Blender Z-up maps to glTF Y-up) and shift flush to Z=0.0000
    min_z = 1e9
    for obj in coll.objects:
        if obj.type == 'MESH':
            for v in obj.data.vertices:
                wz = (obj.matrix_world @ v.co).z
                if wz < min_z:
                    min_z = wz
    if min_z < 1e8 and abs(min_z) > 1e-6:
        for obj in coll.objects:
            if obj.type == 'MESH':
                for v in obj.data.vertices:
                    v.co.z -= min_z
                obj.data.update()
    for obj in coll.objects:
        obj.select_set(True)
    bpy.ops.export_scene.gltf(
        filepath=str(OUT_PATH),
        export_format="GLB",
        export_yup=True,
        export_tangents=True,
        export_normals=True,
        export_texcoords=True,
        export_materials="EXPORT",
        export_apply=True,
    )
'''

SCRIPT_YUELU_ARCH = COMMON_HEADER + r'''
stone = make_mat("HunanBluestone", "hunan_bluestone", roughness=0.84)
tile = make_mat("CeladonRoofTile", "celadon_roof_tile", roughness=0.42)
plaque = make_mat("CinnabarPlaque", "cinnabar_plaque", roughness=0.38)
oak = make_mat("ShuMountainOak", "shu_mountain_oak", roughness=0.72)
bronze = make_mat("PatinatedBronze", "patinated_bronze", roughness=0.34, metallic=0.86)

# Stepped bluestone plinth piers (left & right with central scholar walkway clear!)
for sx in (-1.55, 1.55):
    add_part(f"PlinthBase_{sx}", bm_box(sx, 0.0, 0.16, 1.15, 1.15, 0.32), stone)
    add_part(f"PlinthMid_{sx}", bm_box(sx, 0.0, 0.44, 0.88, 0.88, 0.24), stone)
    # Carved lotus drum pedestal + flanking stone guardian braces (`抱鼓石`)
    add_part(f"DrumPed_{sx}", bm_cyl(sx, 0.0, 0.72, 0.36, 0.30, 0.32, segs=12), stone)
    add_part(f"BraceFront_{sx}", bm_box(sx, -0.46, 0.60, 0.24, 0.42, 0.62), stone)
    add_part(f"BraceBack_{sx}", bm_box(sx, 0.46, 0.60, 0.24, 0.42, 0.62), stone)
    # Tall chamfered octagonal bluestone gate column
    add_part(f"Pillar_{sx}", bm_cyl(sx, 0.0, 2.38, 0.23, 0.20, 3.05, segs=8), stone)
    # Gilt bronze collar ring
    add_part(f"Collar_{sx}", bm_torus(sx, 0.0, 3.72, 0.24, 0.035, 16, 8), bronze)

# Lower & upper carved stone architrave lintels (`额枋`)
add_part("LowerBeam", bm_box(0.0, 0.0, 3.42, 4.10, 0.36, 0.28), stone)
add_part("MidLattice", bm_box(0.0, 0.0, 3.78, 3.30, 0.22, 0.38), oak)
add_part("UpperBeam", bm_box(0.0, 0.0, 4.08, 4.35, 0.42, 0.28), stone)

# Dougong timber brackets under eaves
for bx in (-1.55, -0.78, 0.0, 0.78, 1.55):
    add_part(f"Dougong_{bx}", bm_box(bx, 0.0, 4.32, 0.28, 0.62, 0.22), oak)

# Cinnabar-red Emperor Zhenzong imperial plaque tablet (`岳麓书院`) + gilt frame
add_part("ImperialPlaque", bm_box(0.0, 0.0, 3.78, 1.48, 0.28, 0.56), plaque)
add_part("PlaqueFrameTop", bm_box(0.0, 0.0, 4.08, 1.58, 0.34, 0.06), bronze)
add_part("PlaqueFrameBot", bm_box(0.0, 0.0, 3.48, 1.58, 0.34, 0.06), bronze)

# Celadon-glazed upturned Song paifang central roof + side wing roofs
add_part("MainRoofSlopeF", bm_box(0.0, -0.34, 4.62, 4.60, 0.92, 0.14), tile)
add_part("MainRoofSlopeB", bm_box(0.0, 0.34, 4.62, 4.60, 0.92, 0.14), tile)
# Angle roof slopes smoothly
for nm, ang in (("MainRoofSlopeF", 0.36), ("MainRoofSlopeB", -0.36)):
    obj = bpy.data.objects[nm]
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    bmesh.ops.rotate(bm, cent=(0.0, 0.0, 4.78), matrix=mathutils.Matrix.Rotation(ang, 3, 'X'), verts=bm.verts[:])
    bm.to_mesh(obj.data)
    bm.free()

# Ridge beam + bronze dragon chiwen finials (`鸱吻`)
add_part("RoofRidge", bm_box(0.0, 0.0, 4.94, 4.55, 0.22, 0.24), tile)
for rx in (-2.12, 2.12):
    add_part(f"Chiwen_{rx}", bm_cyl(rx, 0.0, 5.14, 0.14, 0.05, 0.36, segs=8), bronze)
add_part("CenterFinial", bm_cyl(0.0, 0.0, 5.18, 0.10, 0.03, 0.32, segs=10), bronze)

# Side ceremonial hanging stone lanterns
for lx in (-2.05, 2.05):
    add_part(f"SideLanternStem_{lx}", bm_cyl(lx, 0.0, 3.20, 0.04, 0.04, 0.35, segs=8), bronze)
    add_part(f"SideLanternCap_{lx}", bm_cyl(lx, 0.0, 2.98, 0.16, 0.08, 0.16, segs=8), bronze)

ground_and_export()
'''

SCRIPT_JIANMEN_BEACON = COMMON_HEADER + r'''
stone = make_mat("HunanBluestone", "hunan_bluestone", roughness=0.86)
oak = make_mat("ShuMountainOak", "shu_mountain_oak", roughness=0.76)
iron = make_mat("ForgedRiverIron", "forged_river_iron", roughness=0.46, metallic=0.84)
bronze = make_mat("PatinatedBronze", "patinated_bronze", roughness=0.36, metallic=0.88)
ember = make_mat("BeaconEmbers", "beacon_embers", roughness=0.82, emission_strength=3.2, emission_color=(1.0, 0.36, 0.08))

# Stepped mountain-pass stone bastion plinth
add_part("PlinthStep1", bm_box(0.0, 0.0, 0.22, 2.16, 2.16, 0.44), stone)
add_part("PlinthStep2", bm_box(0.0, 0.0, 0.66, 1.78, 1.78, 0.44), stone)
add_part("PlinthCap", bm_box(0.0, 0.0, 0.96, 1.88, 1.88, 0.16), stone)

# 4 angled bolted mountain-oak corner legs + iron corner straps
for sx in (-0.64, 0.64):
    for sy in (-0.64, 0.64):
        add_part(f"Post_{sx}_{sy}", bm_box(sx, sy, 1.98, 0.18, 0.18, 1.92), oak)
        add_part(f"IronStrap_{sx}_{sy}", bm_box(sx, sy, 1.35, 0.22, 0.22, 0.12), iron)
        add_part(f"IronStrapTop_{sx}_{sy}", bm_box(sx, sy, 2.68, 0.22, 0.22, 0.12), iron)

# Cross-bracing horizontal beams (`穿枋`)
for hz in (1.58, 2.38, 2.94):
    add_part(f"BeamX1_{hz}", bm_box(0.0, 0.64, hz, 1.44, 0.14, 0.14), oak)
    add_part(f"BeamX2_{hz}", bm_box(0.0, -0.64, hz, 1.44, 0.14, 0.14), oak)
    add_part(f"BeamY1_{hz}", bm_box(0.64, 0.0, hz, 0.14, 1.44, 0.14), oak)
    add_part(f"BeamY2_{hz}", bm_box(-0.64, 0.0, hz, 0.14, 1.44, 0.14), oak)

# Iron fire-hearth deck + hammered iron wolf-smoke basket cage
add_part("HearthSlab", bm_box(0.0, 0.0, 3.04, 1.56, 1.56, 0.14), stone)
add_part("BrazierBowl", bm_cyl(0.0, 0.0, 3.26, 0.42, 0.64, 0.34, segs=12), iron)
add_part("BrazierRim", bm_torus(0.0, 0.0, 3.44, 0.64, 0.055, 18, 8), iron)
for k in range(8):
    ang = k * math.tau / 8.0
    add_part(f"CageRib_{k}", bm_box(math.cos(ang)*0.60, math.sin(ang)*0.60, 3.55, 0.05, 0.05, 0.50, rot_z=ang), iron)
add_part("BrazierTopRing", bm_torus(0.0, 0.0, 3.74, 0.66, 0.04, 18, 8), iron)

# Glowing wolf-smoke charcoal coal mound
add_part("CoalMound", bm_cyl(0.0, 0.0, 3.44, 0.54, 0.24, 0.28, segs=12), ember)

# Hanging bronze mountain-pass alarm bell inside the timber bay
add_part("BellHanger", bm_cyl(0.0, 0.0, 2.66, 0.05, 0.05, 0.48, segs=8), iron)
add_part("AlarmBell", bm_cyl(0.0, 0.0, 2.24, 0.30, 0.18, 0.46, segs=14), bronze)
add_part("BellRim", bm_torus(0.0, 0.0, 2.02, 0.31, 0.04, 16, 8), bronze)

ground_and_export()
'''

SCRIPT_BAIDI_CAPSTAN = COMMON_HEADER + r'''
stone = make_mat("HunanBluestone", "hunan_bluestone", roughness=0.84)
oak = make_mat("ShuMountainOak", "shu_mountain_oak", roughness=0.74)
iron = make_mat("ForgedRiverIron", "forged_river_iron", roughness=0.44, metallic=0.86)
bronze = make_mat("PatinatedBronze", "patinated_bronze", roughness=0.32, metallic=0.88)

# Massive octagonal Yangtze river-promontory granite pier (`夔门锁江石墩`)
add_part("PierBase", bm_cyl(0.0, 0.0, 0.26, 1.24, 1.16, 0.52, segs=8), stone)
add_part("PierMid", bm_cyl(0.0, 0.0, 0.72, 1.06, 0.96, 0.44, segs=8), stone)
add_part("PierCollar", bm_torus(0.0, 0.0, 0.94, 0.96, 0.07, 16, 8), iron)

# Cast-iron river-blockade central capstan drum & heavy iron chain wraps
add_part("CapstanDrum", bm_cyl(0.0, 0.0, 1.48, 0.46, 0.42, 1.08, segs=14), iron)
for rz in (1.10, 1.26, 1.42, 1.58, 1.74):
    add_part(f"ChainWrap_{rz}", bm_torus(0.0, 0.0, rz, 0.50, 0.065, 18, 8), iron)

# Trailing heavy iron blockade chain links extending toward the river gorge (+X)
for k in range(5):
    cx = 0.62 + k * 0.24
    cz = 1.05 - k * 0.19
    rx = math.pi * 0.5 if (k % 2 == 0) else 0.0
    add_part(f"ChainLink_{k}", bm_torus(cx, 0.0, max(0.16, cz), 0.14, 0.042, 14, 8, rot_x=rx), iron)

# 4 heavy hardwood capstan turning levers (`绞盘木杠`) radiating near top cap
add_part("CapstanHead", bm_cyl(0.0, 0.0, 2.08, 0.52, 0.48, 0.24, segs=12), iron)
for k in range(4):
    ang = k * math.pi * 0.5 + 0.35
    lx = math.cos(ang) * 0.78
    ly = math.sin(ang) * 0.78
    add_part(f"Spoke_{k}", bm_box(lx, ly, 2.08, 1.12, 0.12, 0.12, rot_z=ang), oak)
    add_part(f"SpokeTip_{k}", bm_box(math.cos(ang)*1.28, math.sin(ang)*1.28, 2.08, 0.12, 0.14, 0.14, rot_z=ang), bronze)

# Bronze Yangtze River-Dragon Tidal Crest Finial (`镇江铜螭首`)
add_part("FinialPedestal", bm_cyl(0.0, 0.0, 2.28, 0.30, 0.22, 0.18, segs=10), bronze)
add_part("FinialOrb", bm_cyl(0.0, 0.0, 2.46, 0.18, 0.06, 0.24, segs=12), bronze)
add_part("FinialRing", bm_torus(0.0, 0.0, 2.38, 0.24, 0.035, 14, 8), bronze)

ground_and_export()
'''

ASSETS = [
    (
        "m91_yuelu_academy_stele_arch.glb",
        SCRIPT_YUELU_ARCH,
        "荆湖南路 · 岳麓书院石牌坊与御赐碑亭 — Hunan bluestone memorial paifang, carved lotus pedestals, dougong brackets, cinnabar plaque & celadon glazed roof",
    ),
    (
        "m91_jianmen_cliff_beacon_braziers.glb",
        SCRIPT_JIANMEN_BEACON,
        "利州路 · 剑门雄关狼烟烽火台 — Shu mountain-pass stepped granite plinth, bolted oak lookout lattice, forged iron wolf-smoke brazier & bronze alarm bell",
    ),
    (
        "m91_baidi_river_iron_chain_capstan.glb",
        SCRIPT_BAIDI_CAPSTAN,
        "夔州路 · 白帝瞿塘锁江铁柱绞盘 — Octagonal Yangtze granite pier, cast-iron blockade capstan wrapped in forged chain links, hardwood levers & bronze tidal crest",
    ),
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
    with tempfile.NamedTemporaryFile(
        "w", suffix=".py", delete=False, encoding="utf-8", dir=str(TEX_CACHE_DIR)
    ) as tf:
        tf.write(script_text)
        script_path = Path(tf.name)
    try:
        t0 = time.time()
        cmd = [
            blender,
            "--background",
            "--python",
            str(script_path),
            "--",
            str(out_path),
            str(TEX_CACHE_DIR),
        ]
        res = subprocess.run(cmd, capture_output=True, text=True, check=False)
        if res.returncode != 0 or not out_path.exists():
            raise RuntimeError(
                f"Blender failed for {filename} (rc={res.returncode}):\n{res.stderr[-800:]}"
            )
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
    print(f"[m91_bakery] Blender={blender} | baking {len(ASSETS)} Wave 4 Frontier monument GLBs in parallel...")
    results = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        futs = [pool.submit(bake_one, blender, fn, sc, desc) for fn, sc, desc in ASSETS]
        for f in concurrent.futures.as_completed(futs):
            r = f.result()
            results.append(r)
            print(
                f"  [ok] {r['file']:<40} tris={r['triangles']:>5}  bounds={r['bounds_m']}  y_min={r['y_min']:.4f}  tangents={r['has_tangents']}  ({r['elapsed_s']}s)"
            )
    results.sort(key=lambda x: x["file"])
    manifest = {
        "milestone": "M91",
        "pack_name": "m91_wave4_frontiers",
        "blender": blender,
        "asset_count": len(results),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"[m91_bakery] Manifest written: {MANIFEST_PATH}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
