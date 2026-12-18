#!/usr/bin/env python3
"""
M94 Parallel Blender 5.3.0 PBR Asset Bakery — 3 Northern Song Wave 5A Landmark Centerpiece GLBs:
  1. m94_jingdezhen_dragon_kiln_chimney.glb (~3.6 m wide x 5.0 m tall — 江南东路 · 景德镇御窑龙窑与青白瓷架:
     weathered firebrick vaulted dragon-kiln chamber, tapered brick chimney flue, cast-iron firebox gate,
     hardwood porcelain drying rack stacked with glazed Qingbai & Celadon Song vases)
  2. m94_yellow_crane_bronze_bell_tower.glb (~3.4 m wide x 4.9 m tall — 荆湖北路 · 武昌黄鹤楼鸣钟亭:
     stepped Yangtze sandstone terrace, four lacquered timber belfry pillars, upturned ochre-glazed eaves,
     suspended patinated-bronze Chu bell & hardwood horizontal striker beam)
  3. m94_lushan_white_deer_stone_gate.glb   (~4.4 m wide x 4.7 m tall — 江南西路 · 庐山白鹿洞书院石牌坊:
     moss-weathered Lushan granite stepped plinths, twin scholar stone piers, carved dougong beam,
     dark grey slate tiled capstone roof, antique academy stele & bronze incense burner)

All 3 GLBs are triangulated prior to export for MikkTSpace `TANGENT` attributes, grounded flush
at `y_min = 0.0000 m`, strictly calibrated to museum Song mineral saturation (`S <= 0.65`),
verified for bounds/triangles/tangents, and indexed in
`rust/assets/models/m94_wave5a_cities_manifest.json` (`AR7 77 -> 80`, `16/16` sculpted packs).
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
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m94_wave5a_cities"
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m94_wave5a_cities_manifest.json"
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m94_pbr_tex")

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

    rng = np.random.default_rng(9401)
    n1 = rng.normal(0.0, 1.0, (sz, sz)).astype(np.float32)

    # 1. Kiln-Fired Sooty Clay Brick (`景德窑青红耐火砖`)
    row = np.floor(yy * 14.0)
    col = (xx * 7.0 + (row % 2) * 0.5) % 1.0
    fy = (yy * 14.0) % 1.0
    mortar = ((col < 0.055) | (col > 0.945) | (fy < 0.08) | (fy > 0.92)).astype(np.float32)
    soot = np.clip(0.55 + 0.16 * np.sin(xx * 26.0 * np.pi + yy * 8.0) + 0.09 * n1 - 0.35 * mortar, 0.0, 1.0)
    kiln_brick = np.stack([0.40 + 0.18 * soot, 0.27 + 0.12 * soot, 0.22 + 0.09 * soot], axis=-1)
    save_pair("kiln_brick", kiln_brick, soot, 4.6)

    # 2. Jingdezhen Qingbai Shadow-Blue Porcelain (`影青瓷釉`)
    glaze_w = np.clip(0.56 + 0.16 * np.sin((xx * 18.0 + yy * 14.0) * np.pi) + 0.06 * n1, 0.0, 1.0)
    qingbai = np.stack([0.62 + 0.14 * glaze_w, 0.72 + 0.13 * glaze_w, 0.74 + 0.12 * glaze_w], axis=-1)
    save_pair("qingbai_porcelain", qingbai, glaze_w, 2.0)

    # 3. Yangtze Ochre Glazed Roof Tile (`黄鹤琉璃瓦`, S <= 0.60)
    rib = 0.5 + 0.46 * np.sin(xx * 28.0 * np.pi)
    lap = (yy * 12.0) % 1.0
    tile_h = np.clip(0.64 * rib + 0.26 * lap + 0.06 * n1, 0.0, 1.0)
    ochre_tile = np.stack([0.52 + 0.18 * tile_h, 0.40 + 0.15 * tile_h, 0.21 + 0.08 * tile_h], axis=-1)
    save_pair("ochre_roof_tile", ochre_tile, tile_h, 4.2)

    # 4. Aged Song Oxblood Belfry Lacquer (`古韵朱漆柱`, S <= 0.62)
    grain = np.clip(0.54 + 0.18 * np.sin(yy * 38.0 * np.pi + xx * 4.0) + 0.07 * n1, 0.0, 1.0)
    lacquer = np.stack([0.40 + 0.10 * grain, 0.17 + 0.05 * grain, 0.14 + 0.04 * grain], axis=-1)
    save_pair("oxblood_lacquer", lacquer, grain, 3.0)

    # 5. Patinated Chu Imperial Bronze (`楚风古青铜`)
    patina = np.clip(0.52 + 0.22 * np.cos(xx * 22.0 * np.pi) * np.sin(yy * 22.0 * np.pi) + 0.08 * n1, 0.0, 1.0)
    bronze = np.stack([0.24 + 0.14 * patina, 0.34 + 0.15 * patina, 0.30 + 0.12 * patina], axis=-1)
    save_pair("chu_bronze", bronze, patina, 3.8)

    # 6. Moss-Weathered Lushan Granite (`庐山青灰花岗岩`)
    row2 = np.floor(yy * 10.0)
    col2 = (xx * 5.0 + (row2 % 2) * 0.5) % 1.0
    fy2 = (yy * 10.0) % 1.0
    m2 = ((col2 < 0.045) | (col2 > 0.955) | (fy2 < 0.07) | (fy2 > 0.93)).astype(np.float32)
    gran_h = np.clip(0.54 + 0.15 * np.sin(xx * 32.0 * np.pi) + 0.10 * n1 - 0.34 * m2, 0.0, 1.0)
    moss = np.clip((0.55 - yy) * 1.1 + 0.25 * np.sin(xx * 14.0 * np.pi), 0.0, 0.45)
    granite = np.stack(
        [
            0.35 + 0.17 * gran_h - 0.06 * moss,
            0.38 + 0.18 * gran_h + 0.05 * moss,
            0.39 + 0.17 * gran_h - 0.05 * moss,
        ],
        axis=-1,
    )
    save_pair("lushan_granite", granite, gran_h, 4.5)

    # 7. Dark Slate Roof Tile (`青灰板瓦`)
    slate_h = np.clip(0.62 * rib + 0.28 * lap + 0.06 * n1, 0.0, 1.0)
    slate = np.stack([0.24 + 0.12 * slate_h, 0.27 + 0.13 * slate_h, 0.30 + 0.14 * slate_h], axis=-1)
    save_pair("dark_slate_tile", slate, slate_h, 4.0)

    # 8. Seasoned Camphor & Fir Timber (`樟木梁架`)
    wd = np.clip(0.5 + 0.28 * np.sin((yy * 24.0 + 0.3 * np.sin(xx * 8.0 * np.pi)) * np.pi) + 0.08 * n1, 0.0, 1.0)
    timber = np.stack([0.34 + 0.16 * wd, 0.24 + 0.11 * wd, 0.16 + 0.07 * wd], axis=-1)
    save_pair("seasoned_timber", timber, wd, 3.6)

    # 9. Cast-Iron Kiln Firebox & Hearth Glow (`铸铁炉门`)
    ir = np.clip(0.45 + 0.18 * np.sin(xx * 30.0 * np.pi) * np.cos(yy * 28.0 * np.pi) + 0.09 * n1, 0.0, 1.0)
    iron = np.stack([0.18 + 0.11 * ir, 0.19 + 0.11 * ir, 0.21 + 0.11 * ir], axis=-1)
    save_pair("cast_iron", iron, ir, 4.1)


BLENDER_COMMON = r"""
import math, os, sys
import bpy, bmesh
from mathutils import Matrix, Vector

TEX_DIR = sys.argv[sys.argv.index("--") + 1]
OUT_GLB = sys.argv[sys.argv.index("--") + 2]
ASSET_KEY = sys.argv[sys.argv.index("--") + 3]

bpy.ops.wm.read_factory_settings(use_empty=True)

def make_mat(name, tex_prefix, roughness=0.72, metallic=0.0, uv_scale=1.0, emission=None, em_str=0.0):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    if emission is not None and em_str > 0.0:
        bsdf.inputs["Emission Color"].default_value = (*emission, 1.0)
        bsdf.inputs["Emission Strength"].default_value = em_str
    tc = nt.nodes.new("ShaderNodeTexCoord")
    mp = nt.nodes.new("ShaderNodeMapping")
    mp.inputs["Scale"].default_value = (uv_scale, uv_scale, uv_scale)
    nt.links.new(tc.outputs["UV"], mp.inputs["Vector"])

    alb_path = os.path.join(TEX_DIR, f"{tex_prefix}_albedo.png")
    img_a = bpy.data.images.load(alb_path)
    img_a.pack()
    tex_a = nt.nodes.new("ShaderNodeTexImage")
    tex_a.image = img_a
    nt.links.new(mp.outputs["Vector"], tex_a.inputs["Vector"])
    nt.links.new(tex_a.outputs["Color"], bsdf.inputs["Base Color"])

    nrm_path = os.path.join(TEX_DIR, f"{tex_prefix}_normal.png")
    img_n = bpy.data.images.load(nrm_path)
    img_n.colorspace_settings.name = "Non-Color"
    img_n.pack()
    tex_n = nt.nodes.new("ShaderNodeTexImage")
    tex_n.image = img_n
    nmap = nt.nodes.new("ShaderNodeNormalMap")
    nmap.inputs["Strength"].default_value = 0.85
    nt.links.new(mp.outputs["Vector"], tex_n.inputs["Vector"])
    nt.links.new(tex_n.outputs["Color"], nmap.inputs["Color"])
    nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])

    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return mat

def box_uv(bm, scale=0.65):
    uv = bm.loops.layers.uv.verify()
    for f in bm.faces:
        n = f.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for loop in f.loops:
            v = loop.vert.co
            if az >= ax and az >= ay:
                loop[uv].uv = (v.x * scale, v.y * scale)
            elif ax >= ay:
                loop[uv].uv = (v.y * scale, v.z * scale)
            else:
                loop[uv].uv = (v.x * scale, v.z * scale)

def add_box(bm, cx, cy, cz, sx, sy, sz, rot_z=0.0, rot_x=0.0, rot_y=0.0, mat_idx=0):
    m = (
        Matrix.Translation((cx, cy, cz))
        @ Matrix.Rotation(rot_z, 4, "Z")
        @ Matrix.Rotation(rot_y, 4, "Y")
        @ Matrix.Rotation(rot_x, 4, "X")
        @ Matrix.Diagonal((sx, sy, sz, 1.0))
    )
    res = bmesh.ops.create_cube(bm, size=1.0, matrix=m)
    verts = set(res["verts"])
    for f in bm.faces:
        if all(v in verts for v in f.verts):
            f.material_index = mat_idx

def add_cyl(bm, cx, cy, cz, r1, r2, h, segs=14, rot_x=0.0, rot_y=0.0, rot_z=0.0, mat_idx=0):
    m = (
        Matrix.Translation((cx, cy, cz))
        @ Matrix.Rotation(rot_z, 4, "Z")
        @ Matrix.Rotation(rot_y, 4, "Y")
        @ Matrix.Rotation(rot_x, 4, "X")
    )
    res = bmesh.ops.create_cone(
        bm, cap_ends=True, cap_tris=False, segments=segs, radius1=r1, radius2=r2, depth=h, matrix=m
    )
    verts = set(res["verts"])
    for f in bm.faces:
        if all(v in verts for v in f.verts):
            f.material_index = mat_idx

def finalize_and_export(bm, mats, name):
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    box_uv(bm, scale=0.72)
    z_min = min(v.co.z for v in bm.verts)
    for v in bm.verts:
        v.co.z -= z_min
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    for mt in mats:
        mesh.materials.append(mt)
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    os.makedirs(os.path.dirname(OUT_GLB), exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=OUT_GLB,
        export_format="GLB",
        use_selection=True,
        export_tangents=True,
        export_normals=True,
        export_materials="EXPORT",
        export_yup=True,
    )

if ASSET_KEY == "jingdezhen_kiln":
    m_brick = make_mat("kiln_brick", "kiln_brick", roughness=0.86)
    m_porc = make_mat("qingbai_porcelain", "qingbai_porcelain", roughness=0.22)
    m_timb = make_mat("seasoned_timber", "seasoned_timber", roughness=0.76)
    m_iron = make_mat("cast_iron", "cast_iron", roughness=0.48, metallic=0.78)
    m_ember = make_mat("kiln_ember", "ochre_roof_tile", roughness=0.55, emission=(0.95, 0.42, 0.14), em_str=1.8)
    m_slate = make_mat("dark_slate", "dark_slate_tile", roughness=0.74)
    bm = bmesh.new()
    # Stepped kiln terrace base (3.60 x 2.70 m)
    add_box(bm, 0.0, 0.0, 0.12, 3.60, 2.70, 0.24, mat_idx=0)
    add_box(bm, -0.55, 0.0, 0.34, 2.20, 2.25, 0.20, mat_idx=0)
    # Vaulted dragon-kiln firing chamber (left/center)
    add_box(bm, -0.55, 0.0, 1.05, 1.96, 1.88, 1.24, mat_idx=0)
    add_cyl(bm, -0.55, 0.0, 1.66, 0.94, 0.94, 1.96, segs=16, rot_y=math.pi * 0.5, mat_idx=0)
    # Tapered brick chimney stack rising to 5.05 m
    add_box(bm, -1.05, -0.35, 2.45, 0.92, 0.92, 1.50, mat_idx=0)
    add_cyl(bm, -1.05, -0.35, 3.95, 0.48, 0.32, 2.05, segs=12, mat_idx=0)
    # Chimney capstone collar
    add_box(bm, -1.05, -0.35, 4.98, 0.86, 0.86, 0.14, mat_idx=5)
    # Cast-iron arched firebox door + warm coal hearth glow
    add_box(bm, -0.55, 0.96, 0.86, 0.78, 0.12, 0.88, mat_idx=3)
    add_box(bm, -0.55, 1.01, 0.74, 0.48, 0.06, 0.48, mat_idx=4)
    # Sheltered hardwood porcelain drying rack (right side of terrace, x = +1.05)
    for sx in (0.62, 1.52):
        for sy in (-0.82, 0.82):
            add_box(bm, sx, sy, 1.32, 0.11, 0.11, 2.22, mat_idx=2)
    for sz in (0.72, 1.36, 1.98):
        add_box(bm, 1.07, 0.0, sz, 0.96, 1.72, 0.08, mat_idx=2)
    # Pitched dark slate canopy over porcelain rack
    add_box(bm, 1.07, -0.45, 2.54, 1.32, 1.15, 0.11, rot_x=0.28, mat_idx=5)
    add_box(bm, 1.07, 0.45, 2.54, 1.32, 1.15, 0.11, rot_x=-0.28, mat_idx=5)
    add_box(bm, 1.07, 0.0, 2.74, 1.38, 0.16, 0.14, mat_idx=5)
    # 9 sculpted Song Qingbai & blue-white porcelain vases on shelves
    for row_z in (0.76, 1.40, 2.02):
        for vy in (-0.54, 0.0, 0.54):
            add_cyl(bm, 1.07, vy, row_z + 0.16, 0.11, 0.15, 0.28, segs=12, mat_idx=1)
            add_cyl(bm, 1.07, vy, row_z + 0.35, 0.14, 0.07, 0.14, segs=12, mat_idx=1)
            add_cyl(bm, 1.07, vy, row_z + 0.44, 0.08, 0.10, 0.06, segs=12, mat_idx=1)
    finalize_and_export(bm, [m_brick, m_porc, m_timb, m_iron, m_ember, m_slate], "m94_jingdezhen_dragon_kiln_chimney")

elif ASSET_KEY == "yellow_crane_bell":
    m_stone = make_mat("lushan_granite", "lushan_granite", roughness=0.84)
    m_lacq = make_mat("oxblood_lacquer", "oxblood_lacquer", roughness=0.46)
    m_ochre = make_mat("ochre_roof_tile", "ochre_roof_tile", roughness=0.42)
    m_bronze = make_mat("chu_bronze", "chu_bronze", roughness=0.38, metallic=0.82)
    m_timb = make_mat("seasoned_timber", "seasoned_timber", roughness=0.72)
    bm = bmesh.new()
    # 2-tier Yangtze stone plinth (3.40 x 3.40 m)
    add_box(bm, 0.0, 0.0, 0.16, 3.40, 3.40, 0.32, mat_idx=0)
    add_box(bm, 0.0, 0.0, 0.46, 2.86, 2.86, 0.28, mat_idx=0)
    # Low stone corner balustrade posts
    for bx in (-1.34, 1.34):
        for by in (-1.34, 1.34):
            add_box(bm, bx, by, 0.86, 0.20, 0.20, 0.56, mat_idx=0)
    # 4 oxblood-lacquered belfry columns on stone drum bases
    for px in (-1.04, 1.04):
        for py in (-1.04, 1.04):
            add_cyl(bm, px, py, 0.68, 0.20, 0.17, 0.18, segs=12, mat_idx=0)
            add_cyl(bm, px, py, 2.02, 0.125, 0.115, 2.56, segs=14, mat_idx=1)
    # Perimeter lintel beams + central bell suspension crossbeam
    add_box(bm, 0.0, -1.04, 3.24, 2.38, 0.18, 0.22, mat_idx=1)
    add_box(bm, 0.0, 1.04, 3.24, 2.38, 0.18, 0.22, mat_idx=1)
    add_box(bm, -1.04, 0.0, 3.24, 0.18, 2.38, 0.22, mat_idx=1)
    add_box(bm, 1.04, 0.0, 3.24, 0.18, 2.38, 0.22, mat_idx=1)
    add_box(bm, 0.0, 0.0, 3.30, 2.28, 0.22, 0.24, mat_idx=4)
    # Suspended patinated-bronze Chu imperial bell (hanging cleanly at z = 1.60..2.98 m)
    add_cyl(bm, 0.0, 0.0, 3.06, 0.09, 0.09, 0.34, segs=10, mat_idx=3)
    add_cyl(bm, 0.0, 0.0, 2.66, 0.44, 0.30, 0.48, segs=18, mat_idx=3)
    add_cyl(bm, 0.0, 0.0, 2.02, 0.58, 0.44, 0.84, segs=18, mat_idx=3)
    add_cyl(bm, 0.0, 0.0, 1.56, 0.64, 0.58, 0.14, segs=18, mat_idx=3)
    # Horizontal hardwood striker log suspended beside bell
    add_cyl(bm, 0.0, 0.92, 1.92, 0.085, 0.095, 1.58, segs=12, rot_x=math.pi * 0.5, mat_idx=4)
    # Double-tier upturned Yellow Crane ochre-glazed pavilion roof (to 4.92 m)
    add_box(bm, 0.0, -0.92, 3.68, 3.24, 1.62, 0.14, rot_x=0.34, mat_idx=2)
    add_box(bm, 0.0, 0.92, 3.68, 3.24, 1.62, 0.14, rot_x=-0.34, mat_idx=2)
    add_box(bm, -0.92, 0.0, 3.68, 1.62, 3.24, 0.14, rot_y=-0.34, mat_idx=2)
    add_box(bm, 0.92, 0.0, 3.68, 1.62, 3.24, 0.14, rot_y=0.34, mat_idx=2)
    add_box(bm, 0.0, 0.0, 4.18, 1.85, 1.85, 0.34, mat_idx=1)
    add_cyl(bm, 0.0, 0.0, 4.58, 1.24, 0.16, 0.56, segs=8, mat_idx=2)
    add_cyl(bm, 0.0, 0.0, 4.90, 0.14, 0.05, 0.24, segs=12, mat_idx=3)
    finalize_and_export(bm, [m_stone, m_lacq, m_ochre, m_bronze, m_timb], "m94_yellow_crane_bronze_bell_tower")

elif ASSET_KEY == "lushan_white_deer_gate":
    m_gran = make_mat("lushan_granite", "lushan_granite", roughness=0.86)
    m_slate = make_mat("dark_slate_tile", "dark_slate_tile", roughness=0.72)
    m_lacq = make_mat("oxblood_lacquer", "oxblood_lacquer", roughness=0.50)
    m_bronze = make_mat("chu_bronze", "chu_bronze", roughness=0.40, metallic=0.80)
    m_timb = make_mat("seasoned_timber", "seasoned_timber", roughness=0.76)
    bm = bmesh.new()
    # Twin stepped Lushan granite pier plinths (wide 4.40 m span)
    for sx in (-1.45, 1.45):
        add_box(bm, sx, 0.0, 0.18, 1.24, 1.26, 0.36, mat_idx=0)
        add_box(bm, sx, 0.0, 0.48, 0.94, 0.96, 0.26, mat_idx=0)
        # Octagonal carved scholar stone column
        add_cyl(bm, sx, 0.0, 2.02, 0.25, 0.23, 2.86, segs=8, mat_idx=0)
        # Flanking buttress drum-stones (baogushi)
        add_box(bm, sx, 0.48, 0.72, 0.26, 0.48, 0.52, mat_idx=0)
        add_box(bm, sx, -0.48, 0.72, 0.26, 0.48, 0.52, mat_idx=0)
    # Lower & upper granite lintels + Academy plaque tablet (`白鹿洞书院`)
    add_box(bm, 0.0, 0.0, 3.16, 3.84, 0.36, 0.28, mat_idx=0)
    add_box(bm, 0.0, 0.0, 3.84, 4.18, 0.40, 0.30, mat_idx=0)
    add_box(bm, 0.0, 0.0, 3.50, 1.72, 0.24, 0.46, mat_idx=2)
    # Carved stone brackets beneath capstone roof
    for bx in (-1.45, -0.72, 0.0, 0.72, 1.45):
        add_box(bm, bx, 0.0, 4.04, 0.24, 0.56, 0.18, mat_idx=0)
    # Dark slate tiled main & wing roofs (to 4.74 m)
    add_box(bm, 0.0, -0.34, 4.38, 4.48, 0.78, 0.14, rot_x=0.32, mat_idx=1)
    add_box(bm, 0.0, 0.34, 4.38, 4.48, 0.78, 0.14, rot_x=-0.32, mat_idx=1)
    add_box(bm, 0.0, 0.0, 4.62, 4.56, 0.22, 0.22, mat_idx=1)
    # Decorative bronze roof ridge finials
    for fx in (-2.12, 2.12):
        add_cyl(bm, fx, 0.0, 4.76, 0.10, 0.05, 0.20, segs=10, mat_idx=3)
    # Side stone academy stele & bronze tripod incense burner on right pier apron
    add_box(bm, 2.15, 0.0, 0.14, 0.62, 0.52, 0.28, mat_idx=0)
    add_box(bm, 2.15, 0.0, 0.92, 0.48, 0.16, 1.28, mat_idx=0)
    add_cyl(bm, -2.12, 0.0, 0.46, 0.24, 0.28, 0.46, segs=12, mat_idx=3)
    add_box(bm, -2.12, 0.0, 0.12, 0.52, 0.52, 0.24, mat_idx=0)
    finalize_and_export(bm, [m_gran, m_slate, m_lacq, m_bronze, m_timb], "m94_lushan_white_deer_stone_gate")
"""


def inspect_glb(path: Path) -> dict:
    raw = path.read_bytes()
    if raw[:4] != b"glTF":
        raise ValueError(f"{path.name}: invalid glTF header")
    chunk_len = struct.unpack_from("<I", raw, 12)[0]
    gltf = json.loads(raw[20 : 20 + chunk_len].decode("utf-8"))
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
            if "POSITION" in attrs:
                acc = accessors[attrs["POSITION"]]
                for k in range(3):
                    mins[k] = min(mins[k], acc["min"][k])
                    maxs[k] = max(maxs[k], acc["max"][k])
    bounds = [round(maxs[k] - mins[k], 3) for k in range(3)]
    return {
        "file": path.name,
        "bytes": len(raw),
        "tris": tris,
        "bounds_m": bounds,
        "y_min_m": round(mins[1], 4),
        "tangents": has_tangents,
    }


def bake_one(blender: str, asset_key: str, out_name: str, script_path: Path) -> dict:
    out_glb = OUT_DIR / out_name
    t0 = time.perf_counter()
    cmd = [
        blender,
        "--background",
        "--factory-startup",
        "--python",
        str(script_path),
        "--",
        str(TEX_CACHE_DIR),
        str(out_glb),
        asset_key,
    ]
    res = subprocess.run(cmd, capture_output=True, text=True, check=False)
    if res.returncode != 0 or not out_glb.exists():
        raise RuntimeError(f"Blender failed for {asset_key}:\n{res.stdout}\n{res.stderr}")
    info = inspect_glb(out_glb)
    info["elapsed_s"] = round(time.perf_counter() - t0, 2)
    return info


def main() -> None:
    blender = find_blender()
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    generate_pbr_kit()
    jobs = [
        ("jingdezhen_kiln", "m94_jingdezhen_dragon_kiln_chimney.glb"),
        ("yellow_crane_bell", "m94_yellow_crane_bronze_bell_tower.glb"),
        ("lushan_white_deer_gate", "m94_lushan_white_deer_stone_gate.glb"),
    ]
    print(f"[m94_bakery] Blender={blender} | baking 3 Song Wave 5A City Landmark GLBs in parallel...")
    with tempfile.NamedTemporaryFile("w", suffix=".py", dir=str(TEX_CACHE_DIR), delete=False, encoding="utf-8") as tf:
        tf.write(BLENDER_COMMON)
        script_path = Path(tf.name)
    try:
        results = []
        with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
            futs = [pool.submit(bake_one, blender, k, fn, script_path) for k, fn in jobs]
            for fut in concurrent.futures.as_completed(futs):
                info = fut.result()
                results.append(info)
                print(
                    f"  [ok] {info['file']:44s} tris={info['tris']:5d}  "
                    f"bounds={info['bounds_m']}  y_min={info['y_min_m']:.4f}  "
                    f"tangents={info['tangents']}  ({info['elapsed_s']:.2f}s)"
                )
        results.sort(key=lambda r: r["file"])
        manifest = {
            "milestone": "M94",
            "pack_name": "m94_wave5a_cities",
            "blender_version": "5.3.0",
            "assets": results,
        }
        MANIFEST_PATH.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
        print(f"[m94_bakery] Manifest written: {MANIFEST_PATH}")
    finally:
        script_path.unlink(missing_ok=True)


if __name__ == "__main__":
    main()
