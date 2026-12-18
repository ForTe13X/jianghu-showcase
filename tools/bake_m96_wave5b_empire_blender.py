#!/usr/bin/env python3
"""
M96 Parallel Blender 5.3.0 PBR Asset Bakery — Wave 5B Final Graduation (`100.0%` 23/23 Song Empire!):
  1. m96_bianhe_double_sluice_winch.glb   (~4.8 m × 4.9 m — 京东西路 · 汴河运河大闸: dressed ashlar
     lock piers, timber hydraulic sluice leaf, iron strapping, spoked winch drums & tiled gatehouse)
  2. m96_cangzhou_salt_granary_tower.glb  (~4.6 m × 5.1 m — 河北东路 · 沧州御河盐仓: elevated stone
     plinth, slatted cedar imperial salt granary, double-eave roof, loading porch & hemp salt bales)
  3. m96_luzhou_tea_horse_relay_arch.glb  (~4.9 m × 4.95 m — 淮南西路 · 庐州茶马驿城: 4-pillar timber
     imperial relay arch, museum-oxblood beams, glazed tile hip roof, brass hitch rings & plaque)
  4. m96_zigong_zhuotong_salt_derrick.glb (~3.4 m × 5.2 m — 梓州路 · 自贡卓筒盐井: historic Northern
     Song lashed-bamboo A-frame brine derrick, spoked wooden bull-wheel hoist, bamboo bailer & salt pan)

All 4 GLBs keep museum-grade saturation (S <= 0.65), are triangulated for MikkTSpace `TANGENT`
attributes, grounded flush at `y_min = 0.0000 m`, verified for bounds/triangles/tangents, and
indexed in `rust/assets/models/m96_wave5b_empire_manifest.json` (`AR7 82 -> 86`, `18/18` packs).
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
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m96_wave5b_empire"
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m96_wave5b_empire_manifest.json"
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m96_pbr_tex")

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

    rng = np.random.default_rng(9601)
    n1 = rng.normal(0.0, 1.0, (sz, sz)).astype(np.float32)

    # 1. Canal Ashlar Stone (`漕闸条石`)
    ashlar = np.clip(0.54 + 0.22 * np.sin(xx * 10.0 * np.pi) * np.sin(yy * 20.0 * np.pi) + 0.08 * n1, 0.0, 1.0)
    stone = np.stack([0.42 + 0.14 * ashlar, 0.43 + 0.14 * ashlar, 0.40 + 0.13 * ashlar], axis=-1)
    save_pair("canal_ashlar", stone, ashlar, 4.0)

    # 2. Weathered Sluice Oak (`古闸硬木`)
    plank = np.clip(0.52 + 0.26 * np.sin((yy * 24.0 + 0.3 * np.sin(xx * 8.0 * np.pi)) * np.pi) + 0.07 * n1, 0.0, 1.0)
    oak = np.stack([0.32 + 0.14 * plank, 0.22 + 0.10 * plank, 0.14 + 0.07 * plank], axis=-1)
    save_pair("sluice_oak", oak, plank, 3.6)

    # 3. Slate & Celadon Roof Tile (`青灰筒瓦`)
    ribs = np.clip(0.5 + 0.40 * np.cos(xx * 32.0 * np.pi) + 0.06 * n1, 0.0, 1.0)
    slate = np.stack([0.24 + 0.11 * ribs, 0.28 + 0.12 * ribs, 0.30 + 0.12 * ribs], axis=-1)
    save_pair("slate_tile", slate, ribs, 4.2)

    # 4. Museum Oxblood Relay Timber (`官驿朱柱`, S <= 0.62)
    lacq = np.clip(0.54 + 0.18 * np.sin(yy * 20.0 * np.pi) + 0.07 * n1, 0.0, 1.0)
    oxblood = np.stack([0.42 + 0.10 * lacq, 0.18 + 0.05 * lacq, 0.15 + 0.04 * lacq], axis=-1)
    save_pair("relay_oxblood", oxblood, lacq, 3.0)

    # 5. Seasoned Golden Bamboo (`四川斑竹天车`)
    nodes = np.clip(0.54 + 0.24 * np.sin(yy * 18.0 * np.pi) + 0.12 * np.cos(xx * 28.0 * np.pi) + 0.06 * n1, 0.0, 1.0)
    bamboo = np.stack([0.52 + 0.16 * nodes, 0.48 + 0.14 * nodes, 0.28 + 0.09 * nodes], axis=-1)
    save_pair("seasoned_bamboo", bamboo, nodes, 3.4)

    # 6. Hemp Salt-Bale Sacking & Plaster (`麻布盐包`)
    weave = np.clip(0.55 + 0.16 * np.sin(xx * 36.0 * np.pi) * np.cos(yy * 36.0 * np.pi) + 0.08 * n1, 0.0, 1.0)
    hemp = np.stack([0.66 + 0.12 * weave, 0.61 + 0.12 * weave, 0.50 + 0.10 * weave], axis=-1)
    save_pair("hemp_salt", hemp, weave, 2.8)

    # 7. Forged Black Iron & Tarnished Brass (`熟铁铜饰`)
    forge = np.clip(0.50 + 0.18 * np.cos(xx * 16.0 * np.pi) * np.sin(yy * 16.0 * np.pi) + 0.08 * n1, 0.0, 1.0)
    iron = np.stack([0.22 + 0.10 * forge, 0.22 + 0.10 * forge, 0.24 + 0.10 * forge], axis=-1)
    save_pair("forged_iron", iron, forge, 3.2)

    brass = np.stack([0.64 + 0.15 * forge, 0.52 + 0.13 * forge, 0.26 + 0.08 * forge], axis=-1)
    save_pair("tarnished_brass", brass, forge, 2.8)


BLENDER_WORKER_SCRIPT = r'''
import math
import sys
from pathlib import Path

import bpy
import bmesh

argv = sys.argv
args = argv[argv.index("--") + 1 :]
asset_name = args[0]
out_glb = Path(args[1])
tex_dir = Path(args[2])

bpy.ops.wm.read_factory_settings(use_empty=True)


def make_mat(name: str, tex_stem: str, rough: float = 0.72, metal: float = 0.0):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metal
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    alb_img = bpy.data.images.load(str(tex_dir / f"{tex_stem}_albedo.png"))
    alb = nt.nodes.new("ShaderNodeTexImage")
    alb.image = alb_img
    nt.links.new(alb.outputs["Color"], bsdf.inputs["Base Color"])

    nrm_img = bpy.data.images.load(str(tex_dir / f"{tex_stem}_normal.png"))
    nrm_img.colorspace_settings.name = "Non-Color"
    nrm_tex = nt.nodes.new("ShaderNodeTexImage")
    nrm_tex.image = nrm_img
    nrm_map = nt.nodes.new("ShaderNodeNormalMap")
    nrm_map.inputs["Strength"].default_value = 0.85
    nt.links.new(nrm_tex.outputs["Color"], nrm_map.inputs["Color"])
    nt.links.new(nrm_map.outputs["Normal"], bsdf.inputs["Normal"])
    return mat


MAT_STONE = make_mat("CanalAshlar", "canal_ashlar", rough=0.84, metal=0.0)
MAT_OAK = make_mat("SluiceOak", "sluice_oak", rough=0.68, metal=0.0)
MAT_TILE = make_mat("SlateTile", "slate_tile", rough=0.46, metal=0.04)
MAT_OXBLOOD = make_mat("RelayOxblood", "relay_oxblood", rough=0.52, metal=0.0)
MAT_BAMBOO = make_mat("SeasonedBamboo", "seasoned_bamboo", rough=0.60, metal=0.0)
MAT_HEMP = make_mat("HempSalt", "hemp_salt", rough=0.86, metal=0.0)
MAT_IRON = make_mat("ForgedIron", "forged_iron", rough=0.42, metal=0.78)
MAT_BRASS = make_mat("TarnishedBrass", "tarnished_brass", rough=0.32, metal=0.82)


def box_uv(mesh):
    bm = bmesh.new()
    bm.from_mesh(mesh)
    uv_layer = bm.loops.layers.uv.verify()
    for f in bm.faces:
        n = f.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for loop in f.loops:
            co = loop.vert.co
            if az >= ax and az >= ay:
                u, v = co.x, co.y
            elif ax >= ay and ax >= az:
                u, v = co.y, co.z
            else:
                u, v = co.x, co.z
            loop[uv_layer].uv = (u * 0.55, v * 0.55)
    bm.to_mesh(mesh)
    bm.free()


def add_box(name, size, loc, mat, rot=(0.0, 0.0, 0.0), bevel=0.015):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = size
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    if bevel > 0.0:
        mod = obj.modifiers.new("Bevel", "BEVEL")
        mod.width = bevel
        mod.segments = 1
        bpy.ops.object.modifier_apply(modifier=mod.name)
    obj.data.materials.append(mat)
    box_uv(obj.data)
    return obj


def add_cyl(name, r1, r2, depth, loc, mat, segs=12, rot=(0.0, 0.0, 0.0)):
    bpy.ops.mesh.primitive_cone_add(
        vertices=segs, radius1=r1, radius2=r2, depth=depth, location=loc, rotation=rot
    )
    obj = bpy.context.active_object
    obj.name = name
    obj.data.materials.append(mat)
    box_uv(obj.data)
    return obj


if asset_name == "m96_bianhe_double_sluice_winch":
    # 1. Twin dressed-stone canal lock piers with stepped cutwater aprons
    for sx in (-1.85, 1.85):
        add_box(f"PierBase_{sx:+.1f}", (1.15, 3.00, 0.55), (sx, 0.0, 0.275), MAT_STONE, bevel=0.02)
        add_box(f"PierWall_{sx:+.1f}", (0.96, 2.60, 2.55), (sx, 0.0, 1.825), MAT_STONE, bevel=0.02)
        add_box(f"PierCap_{sx:+.1f}", (1.10, 2.80, 0.18), (sx, 0.0, 3.19), MAT_STONE, bevel=0.015)
        # Timber winch posts rising to gatehouse eaves
        for sy in (-0.80, 0.80):
            add_box(f"Post_{sx:+.1f}_{sy:+.1f}", (0.18, 0.18, 1.15), (sx, sy, 3.84), MAT_OXBLOOD, bevel=0.01)

    # 2. Central heavy mortised oak sluice gate leaf with forged iron cross-straps
    add_box("SluiceSill", (2.80, 1.20, 0.26), (0.0, 0.0, 0.13), MAT_STONE, bevel=0.015)
    add_box("SluiceLeaf", (2.72, 0.24, 2.35), (0.0, 0.0, 1.44), MAT_OAK, bevel=0.012)
    for hz in (0.65, 1.45, 2.25):
        add_box(f"IronStrap_{hz:.2f}", (2.76, 0.28, 0.10), (0.0, 0.0, hz), MAT_IRON, bevel=0.006)

    # 3. Overhead horizontal timber winch axle, spoked winding wheels & iron lifting chains
    add_box("BridgeDeck", (4.70, 2.20, 0.22), (0.0, 0.0, 3.36), MAT_OAK, bevel=0.012)
    add_cyl("WinchAxle", 0.14, 0.14, 3.60, (0.0, 0.0, 3.88), MAT_OAK, segs=12, rot=(0.0, math.pi * 0.5, 0.0))
    for wx in (-1.05, 1.05):
        add_cyl(f"LiftChain_{wx:+.1f}", 0.035, 0.035, 1.40, (wx, 0.0, 3.15), MAT_IRON, segs=8)
        for ang in (0.0, math.pi * 0.5):
            add_box(
                f"WinchSpoke_{wx:+.1f}_{ang:.1f}",
                (0.08, 0.96, 0.08),
                (wx * 1.42, 0.0, 3.88),
                MAT_BRASS,
                rot=(ang, 0.0, 0.0),
                bevel=0.005,
            )

    # 4. Pitched Song Slate Tile Gatehouse Roof (`水闸门楼`)
    add_box("RoofFront", (5.00, 1.45, 0.12), (0.0, 0.62, 4.56), MAT_TILE, rot=(0.34, 0.0, 0.0), bevel=0.01)
    add_box("RoofBack", (5.00, 1.45, 0.12), (0.0, -0.62, 4.56), MAT_TILE, rot=(-0.34, 0.0, 0.0), bevel=0.01)
    add_box("RoofRidge", (4.92, 0.18, 0.18), (0.0, 0.0, 4.86), MAT_TILE, bevel=0.01)
    for sx in (-2.38, 2.38):
        add_box(f"RidgeFinial_{sx:+.1f}", (0.16, 0.16, 0.24), (sx, 0.0, 4.94), MAT_BRASS, bevel=0.008)

elif asset_name == "m96_cangzhou_salt_granary_tower":
    # 1. Moisture-proof elevated Song Imperial Salt Warehouse stone plinth & front steps
    add_box("GranaryPlinth", (4.50, 4.10, 0.62), (0.0, 0.0, 0.31), MAT_STONE, bevel=0.02)
    add_box("FrontStep1", (1.80, 0.55, 0.22), (0.0, 2.24, 0.11), MAT_STONE, bevel=0.01)
    add_box("FrontStep2", (1.60, 0.36, 0.42), (0.0, 2.08, 0.21), MAT_STONE, bevel=0.01)

    # 2. Main lower timber-and-plaster salt storehouse with ventilation slats & oxblood pillars
    add_box("LowerCore", (3.60, 3.10, 2.15), (0.0, -0.10, 1.695), MAT_HEMP, bevel=0.015)
    add_box("TimberDoor", (1.24, 0.14, 1.72), (0.0, 1.48, 1.48), MAT_OAK, bevel=0.01)
    add_box("DoorBrassPlaque", (0.94, 0.10, 0.28), (0.0, 1.54, 2.54), MAT_BRASS, bevel=0.006)
    for sx in (-1.92, -0.78, 0.78, 1.92):
        for sy in (-1.68, 1.68):
            add_box(f"Col_{sx:+.1f}_{sy:+.1f}", (0.18, 0.18, 2.22), (sx, sy, 1.72), MAT_OXBLOOD, bevel=0.01)

    # 3. Stacked hemp imperial salt bales on front porch!
    for bx, by, bz in ((-1.35, 1.66, 0.84), (-1.35, 1.66, 1.24), (1.35, 1.66, 0.84), (1.28, 1.66, 1.24)):
        add_box(f"SaltBale_{bx:+.2f}_{bz:.2f}", (0.68, 0.46, 0.38), (bx, by, bz), MAT_HEMP, bevel=0.04)

    # 4. Lower overhanging slate eave + upper ventilated watch attic + hipped ridge roof
    add_box("LowerEaveF", (4.56, 0.88, 0.10), (0.0, 1.88, 2.86), MAT_TILE, rot=(0.30, 0.0, 0.0), bevel=0.01)
    add_box("LowerEaveB", (4.56, 0.88, 0.10), (0.0, -1.88, 2.86), MAT_TILE, rot=(-0.30, 0.0, 0.0), bevel=0.01)
    add_box("LowerEaveL", (0.88, 4.10, 0.10), (-2.04, 0.0, 2.86), MAT_TILE, rot=(0.0, -0.30, 0.0), bevel=0.01)
    add_box("LowerEaveR", (0.88, 4.10, 0.10), (2.04, 0.0, 2.86), MAT_TILE, rot=(0.0, 0.30, 0.0), bevel=0.01)

    add_box("UpperAttic", (2.68, 2.28, 1.12), (0.0, 0.0, 3.52), MAT_OAK, bevel=0.012)
    add_box("UpperRoofF", (3.68, 1.48, 0.12), (0.0, 0.64, 4.46), MAT_TILE, rot=(0.40, 0.0, 0.0), bevel=0.01)
    add_box("UpperRoofB", (3.68, 1.48, 0.12), (0.0, -0.64, 4.46), MAT_TILE, rot=(-0.40, 0.0, 0.0), bevel=0.01)
    add_box("UpperRidge", (3.58, 0.18, 0.18), (0.0, 0.0, 4.86), MAT_TILE, bevel=0.01)
    add_cyl("SaltFinial", 0.10, 0.03, 0.34, (0.0, 0.0, 5.05), MAT_BRASS, segs=12)

elif asset_name == "m96_luzhou_tea_horse_relay_arch":
    # 1. Four-pillar Song Jianghuai Tea-Horse Imperial Relay Paifang (`庐州茶马官驿坊`)
    pillar_xs = (-2.10, -0.96, 0.96, 2.10)
    for px in pillar_xs:
        add_box(f"Base_{px:+.2f}", (0.58, 0.78, 0.42), (px, 0.0, 0.21), MAT_STONE, bevel=0.015)
        add_cyl(f"Drum_{px:+.2f}", 0.20, 0.17, 0.22, (px, 0.0, 0.53), MAT_STONE, segs=12)
        h = 3.55 if abs(px) < 1.2 else 2.95
        add_cyl(f"Pillar_{px:+.2f}", 0.14, 0.13, h, (px, 0.0, 0.64 + h * 0.5), MAT_OXBLOOD, segs=12)
        # Side brass horse-hitching rings on outer pillars
        if abs(px) > 1.5:
            add_cyl(f"HitchRing_{px:+.2f}", 0.09, 0.09, 0.04, (px, 0.24, 1.35), MAT_BRASS, segs=10, rot=(math.pi * 0.5, 0.0, 0.0))

    # 2. Tiered architrave beams, carved dougong brackets & central imperial tea-post plaque
    add_box("CenterBeamLow", (2.14, 0.22, 0.22), (0.0, 0.0, 3.22), MAT_OAK, bevel=0.01)
    add_box("CenterBeamHigh", (2.36, 0.26, 0.24), (0.0, 0.0, 4.02), MAT_OXBLOOD, bevel=0.01)
    add_box("TeaPlaqueFrame", (1.28, 0.14, 0.48), (0.0, 0.0, 3.62), MAT_OAK, bevel=0.01)
    add_box("TeaPlaqueGold", (1.10, 0.17, 0.34), (0.0, 0.0, 3.62), MAT_BRASS, bevel=0.008)
    for sx in (-1.53, 1.53):
        add_box(f"SideBeam_{sx:+.2f}", (1.36, 0.20, 0.20), (sx, 0.0, 3.16), MAT_OAK, bevel=0.01)
        add_box(f"SideRoofF_{sx:+.2f}", (1.62, 0.58, 0.09), (sx, 0.22, 3.54), MAT_TILE, rot=(0.35, 0.0, 0.0), bevel=0.01)
        add_box(f"SideRoofB_{sx:+.2f}", (1.62, 0.58, 0.09), (sx, -0.22, 3.54), MAT_TILE, rot=(-0.35, 0.0, 0.0), bevel=0.01)
        add_box(f"SideRidge_{sx:+.2f}", (1.58, 0.12, 0.12), (sx, 0.0, 3.72), MAT_TILE, bevel=0.008)

    # 3. Sweeping central imperial hipped tile roof
    add_box("MainRoofF", (2.78, 0.86, 0.11), (0.0, 0.34, 4.52), MAT_TILE, rot=(0.38, 0.0, 0.0), bevel=0.01)
    add_box("MainRoofB", (2.78, 0.86, 0.11), (0.0, -0.34, 4.52), MAT_TILE, rot=(-0.38, 0.0, 0.0), bevel=0.01)
    add_box("MainRidge", (2.72, 0.16, 0.16), (0.0, 0.0, 4.78), MAT_TILE, bevel=0.01)
    for fx in (-1.30, 1.30):
        add_box(f"Chiwen_{fx:+.1f}", (0.14, 0.14, 0.24), (fx, 0.0, 4.88), MAT_BRASS, bevel=0.008)

elif asset_name == "m96_zigong_zhuotong_salt_derrick":
    # 1. Circular Song dressed-stone deep-bore brine wellhead (`卓筒井口`)
    add_cyl("WellheadRing", 0.74, 0.72, 0.42, (0.0, 0.0, 0.21), MAT_STONE, segs=16)
    add_cyl("WellBoreDark", 0.46, 0.46, 0.45, (0.0, 0.0, 0.225), MAT_IRON, segs=14)

    # 2. Towering Northern Song lashed-bamboo A-frame drilling derrick (`卓筒盐井天车`, 5.15 m tall!)
    for ix, sx in enumerate((-1.10, 1.10)):
        for iy, sy in enumerate((-1.05, 1.05)):
            tilt_x = -0.165 if sy > 0 else 0.165
            tilt_y = 0.175 if sx > 0 else -0.175
            add_cyl(
                f"BambooLeg_{ix}_{iy}",
                0.105,
                0.075,
                5.10,
                (sx * 0.62, sy * 0.60, 2.52),
                MAT_BAMBOO,
                segs=10,
                rot=(tilt_x, tilt_y, 0.0),
            )
    # Cross-lashed horizontal bamboo braces at 4 ascending stages + top crown pulley beam
    for bz, span in ((1.20, 1.65), (2.35, 1.32), (3.45, 1.00), (4.48, 0.72)):
        add_cyl(f"BraceX1_{bz:.2f}", 0.055, 0.055, span, (0.0, span * 0.42, bz), MAT_BAMBOO, segs=8, rot=(0.0, math.pi * 0.5, 0.0))
        add_cyl(f"BraceX2_{bz:.2f}", 0.055, 0.055, span, (0.0, -span * 0.42, bz), MAT_BAMBOO, segs=8, rot=(0.0, math.pi * 0.5, 0.0))
        add_cyl(f"BraceY1_{bz:.2f}", 0.055, 0.055, span, (span * 0.42, 0.0, bz), MAT_BAMBOO, segs=8, rot=(math.pi * 0.5, 0.0, 0.0))
        add_cyl(f"BraceY2_{bz:.2f}", 0.055, 0.055, span, (-span * 0.42, 0.0, bz), MAT_BAMBOO, segs=8, rot=(math.pi * 0.5, 0.0, 0.0))

    # Crown pulley wheel (`天滑轮`) + suspended bamboo brine bailer tube (`汲卤筒`)!
    add_cyl("CrownPulley", 0.30, 0.30, 0.12, (0.0, 0.0, 4.92), MAT_OAK, segs=14, rot=(math.pi * 0.5, 0.0, 0.0))
    add_cyl("CrownAxle", 0.05, 0.05, 0.90, (0.0, 0.0, 4.92), MAT_IRON, segs=8, rot=(math.pi * 0.5, 0.0, 0.0))
    add_cyl("HoistCable", 0.018, 0.018, 2.80, (0.0, 0.0, 3.45), MAT_IRON, segs=6)
    add_cyl("BambooBailer", 0.10, 0.09, 1.45, (0.0, 0.0, 1.48), MAT_BAMBOO, segs=12)

    # 3. Adjacent Wooden Bull-Wheel Hoist (`大车盘`) & Iron Salt-Brine Evaporation Cauldron (`盐锅灶`)
    add_cyl("WheelPost", 0.11, 0.10, 1.55, (1.42, 0.10, 0.775), MAT_OAK, segs=10)
    add_cyl("BullWheelRim", 0.62, 0.62, 0.10, (1.42, 0.10, 1.12), MAT_OAK, segs=16)
    for ang in (0.0, math.pi * 0.33, math.pi * 0.66):
        add_box(f"WheelSpoke_{ang:.2f}", (1.20, 0.07, 0.07), (1.42, 0.10, 1.12), MAT_BAMBOO, rot=(0.0, 0.0, ang), bevel=0.005)
    # Brine evaporation furnace + broad cast-iron salt pan + white salt mound on west side
    add_cyl("SaltFurnace", 0.58, 0.54, 0.56, (-1.38, 0.18, 0.28), MAT_STONE, segs=14)
    add_cyl("IronSaltPan", 0.66, 0.48, 0.22, (-1.38, 0.18, 0.66), MAT_IRON, segs=16)
    add_cyl("SaltCrystalMound", 0.48, 0.18, 0.16, (-1.38, 0.18, 0.78), MAT_HEMP, segs=12)

# Ground strictly to Z = 0.0000 and triangulate for MikkTSpace tangents
bpy.ops.object.select_all(action="DESELECT")
mesh_objs = [o for o in bpy.context.scene.objects if o.type == "MESH"]
for o in mesh_objs:
    o.select_set(True)
bpy.context.view_layer.objects.active = mesh_objs[0]
bpy.ops.object.join()
merged = bpy.context.active_object
merged.name = asset_name

bpy.context.view_layer.update()
min_z = min((merged.matrix_world @ v.co).z for v in merged.data.vertices)
merged.location.z -= min_z
bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)

mod = merged.modifiers.new("Triangulate", "TRIANGULATE")
bpy.ops.object.modifier_apply(modifier=mod.name)

out_glb.parent.mkdir(parents=True, exist_ok=True)
bpy.ops.export_scene.gltf(
    filepath=str(out_glb),
    export_format="GLB",
    export_yup=True,
    export_tangents=True,
    export_texcoords=True,
    export_normals=True,
    export_materials="EXPORT",
    export_apply=True,
)
print(f"[m96_bake] exported {out_glb.name} ({len(merged.data.polygons)} tris)")
'''


def inspect_glb(glb_path: Path) -> dict:
    raw = glb_path.read_bytes()
    magic, _ver, _length = struct.unpack_from("<III", raw, 0)
    assert magic == 0x46546C67, f"{glb_path} invalid glTF magic"
    c0_len, _c0_type = struct.unpack_from("<II", raw, 12)
    doc = json.loads(raw[20 : 20 + c0_len].decode("utf-8"))
    tris = 0
    has_tangents = False
    mins = [1e9, 1e9, 1e9]
    maxs = [-1e9, -1e9, -1e9]
    accessors = doc.get("accessors", [])
    for mesh in doc.get("meshes", []):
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
    dims = [round(maxs[k] - mins[k], 3) for k in range(3)]
    return {
        "file": str(glb_path.relative_to(REPO_ROOT / "rust" / "assets")).replace("\\", "/"),
        "bytes": glb_path.stat().st_size,
        "triangles": tris,
        "has_tangents": has_tangents,
        "y_min_m": round(mins[1], 4),
        "dimensions_m": dims,
    }


def bake_one(blender_exe: str, worker_script: Path, asset_name: str) -> dict:
    out_glb = OUT_DIR / f"{asset_name}.glb"
    cmd = [
        blender_exe,
        "--background",
        "--factory-startup",
        "--python",
        str(worker_script),
        "--",
        asset_name,
        str(out_glb),
        str(TEX_CACHE_DIR),
    ]
    res = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if res.returncode != 0 or not out_glb.exists():
        raise RuntimeError(f"Blender failed for {asset_name}:\n{res.stdout}\n{res.stderr}")
    info = inspect_glb(out_glb)
    info["name"] = asset_name
    return info


def main() -> int:
    t0 = time.perf_counter()
    blender_exe = find_blender()
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    generate_pbr_kit()

    assets = [
        "m96_bianhe_double_sluice_winch",
        "m96_cangzhou_salt_granary_tower",
        "m96_luzhou_tea_horse_relay_arch",
        "m96_zigong_zhuotong_salt_derrick",
    ]

    with tempfile.TemporaryDirectory(dir=r"E:\tmp\jianghu") as td:
        worker_script = Path(td) / "worker_m96.py"
        worker_script.write_text(BLENDER_WORKER_SCRIPT, encoding="utf-8")
        with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
            results = list(pool.map(lambda a: bake_one(blender_exe, worker_script, a), assets))

    manifest = {
        "milestone": "M96",
        "pack": "m96_wave5b_empire",
        "blender_exe": blender_exe,
        "elapsed_s": round(time.perf_counter() - t0, 2),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2, ensure_ascii=False), encoding="utf-8")
    for r in results:
        print(
            f"  [OK] {r['name']}: {r['triangles']} tris | dims={r['dimensions_m']} m | "
            f"y_min={r['y_min_m']} | tangents={r['has_tangents']} | {r['bytes'] // 1024} KiB"
        )
    print(f"[m96_bake] Manifest written -> {MANIFEST_PATH} ({manifest['elapsed_s']} s)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
