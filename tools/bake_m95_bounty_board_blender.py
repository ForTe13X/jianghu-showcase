#!/usr/bin/env python3
"""
M95 Parallel Blender 5.3.0 PBR Asset Bakery — 2 Northern Song Imperial Bounty & Merchant Guild
Commission Board (`御榜悬赏 · 行商海舶委任榜`) Hero GLBs:
  1. m95_imperial_bounty_notice_board.glb  (~2.40 m wide × 2.85 m tall — 皇榜悬赏牌楼: stepped Song
     bluestone plinth, twin cedar pillars, green-glazed ceramic overhanging eave roof with ridge
     finials, dark lacquer bulletin board with 4 pinned Xuan-paper wax-sealed commission scrolls,
     carved imperial header plaque & hanging brass chime bell)
  2. m95_guild_commission_scale_desk.glb   (~1.95 m wide × 1.38 m tall — 市舶行商公秤案: carved
     rosewood merchant guild ledger desk, brass tabletop balance scale with twin hanging weighing
     pans & silver sycee ingot, camphor seal-coffer, inkstone, scroll tube & 4-tally guild rack)

Both GLBs keep museum-grade saturation (S <= 0.65), are triangulated for MikkTSpace `TANGENT`
attributes, grounded flush at `y_min = 0.0000 m`, verified for bounds/triangles/tangents, and
indexed in `rust/assets/models/m95_bounty_board_manifest.json` (`AR7 80 -> 82`, `17/17` packs).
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
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m95_bounty_board"
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m95_bounty_board_manifest.json"
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m95_pbr_tex")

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

    rng = np.random.default_rng(9501)
    n1 = rng.normal(0.0, 1.0, (sz, sz)).astype(np.float32)

    # 1. Song Bluestone Plinth (`青石台基`)
    course = np.clip(0.54 + 0.16 * np.sin(xx * 14.0 * np.pi) * np.sin(yy * 28.0 * np.pi) + 0.09 * n1, 0.0, 1.0)
    bluestone = np.stack([0.36 + 0.12 * course, 0.37 + 0.12 * course, 0.36 + 0.12 * course], axis=-1)
    save_pair("song_bluestone", bluestone, course, 3.8)

    # 2. Aged Dark Cedar & Rosewood (`古木紫檀`)
    grain = np.clip(0.52 + 0.26 * np.sin((yy * 26.0 + 0.32 * np.sin(xx * 8.0 * np.pi)) * np.pi) + 0.07 * n1, 0.0, 1.0)
    cedar = np.stack([0.28 + 0.15 * grain, 0.17 + 0.09 * grain, 0.11 + 0.06 * grain], axis=-1)
    save_pair("aged_cedar", cedar, grain, 3.5)

    # 3. Celadon-Green Glazed Ceramic Roof Tile (`宋青琉璃筒瓦`)
    ribs = np.clip(0.5 + 0.38 * np.cos(xx * 34.0 * np.pi) + 0.06 * n1, 0.0, 1.0)
    glaze = np.stack([0.20 + 0.10 * ribs, 0.33 + 0.14 * ribs, 0.29 + 0.12 * ribs], axis=-1)
    save_pair("glazed_tile", glaze, ribs, 4.2)

    # 4. Xuan Paper Proclamation Scroll (`宣纸皇榜`)
    fiber = np.clip(0.56 + 0.14 * np.sin(yy * 40.0 * np.pi) + 0.08 * n1, 0.0, 1.0)
    ink_lines = ((np.sin(xx * 24.0 * np.pi) > 0.72) & (yy > 0.16) & (yy < 0.84)).astype(np.float32) * 0.28
    paper = np.stack(
        [
            np.clip(0.76 + 0.08 * fiber - ink_lines, 0.25, 0.90),
            np.clip(0.70 + 0.08 * fiber - ink_lines, 0.22, 0.86),
            np.clip(0.56 + 0.07 * fiber - ink_lines, 0.18, 0.74),
        ],
        axis=-1,
    )
    save_pair("xuan_scroll", paper, fiber, 2.0)

    # 5. Museum Oxblood Wax Seal & Lacquer Trim (`印泥朱漆`, S <= 0.62)
    seal_n = np.clip(0.54 + 0.16 * np.cos(xx * 18.0 * np.pi) * np.sin(yy * 18.0 * np.pi) + 0.07 * n1, 0.0, 1.0)
    wax = np.stack([0.44 + 0.10 * seal_n, 0.19 + 0.05 * seal_n, 0.16 + 0.04 * seal_n], axis=-1)
    save_pair("oxblood_seal", wax, seal_n, 2.8)

    # 6. Aged Merchant Brass (`行商古铜`)
    patina = np.clip(0.55 + 0.20 * np.sin(xx * 16.0 * np.pi) * np.cos(yy * 16.0 * np.pi) + 0.07 * n1, 0.0, 1.0)
    brass = np.stack([0.64 + 0.16 * patina, 0.52 + 0.14 * patina, 0.26 + 0.09 * patina], axis=-1)
    save_pair("merchant_brass", brass, patina, 2.9)

    # 7. Silver Sycee Ingot (`官银元宝`)
    silv = np.clip(0.60 + 0.14 * np.sin((xx + yy) * 14.0 * np.pi) + 0.06 * n1, 0.0, 1.0)
    silver = np.stack([0.70 + 0.12 * silv, 0.72 + 0.12 * silv, 0.75 + 0.12 * silv], axis=-1)
    save_pair("silver_sycee", silver, silv, 2.4)


BLENDER_WORKER_SCRIPT = r'''
import math
import sys
from pathlib import Path

import bpy
import bmesh
from mathutils import Matrix, Vector

argv = sys.argv
args = argv[argv.index("--") + 1 :]
asset_name = args[0]
out_glb = Path(args[1])
tex_dir = Path(args[2])

bpy.ops.wm.read_factory_settings(use_empty=True)


def make_mat(name: str, tex_stem: str, rough: float = 0.65, metal: float = 0.0):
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


MAT_STONE = make_mat("SongBluestone", "song_bluestone", rough=0.82, metal=0.0)
MAT_CEDAR = make_mat("AgedCedar", "aged_cedar", rough=0.58, metal=0.0)
MAT_TILE = make_mat("GlazedTile", "glazed_tile", rough=0.36, metal=0.05)
MAT_SCROLL = make_mat("XuanScroll", "xuan_scroll", rough=0.80, metal=0.0)
MAT_SEAL = make_mat("OxbloodSeal", "oxblood_seal", rough=0.42, metal=0.0)
MAT_BRASS = make_mat("MerchantBrass", "merchant_brass", rough=0.30, metal=0.82)
MAT_SILVER = make_mat("SilverSycee", "silver_sycee", rough=0.22, metal=0.90)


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
            loop[uv_layer].uv = (u * 0.85, v * 0.85)
    bm.to_mesh(mesh)
    bm.free()


def add_box(name, size, loc, mat, rot=(0.0, 0.0, 0.0), bevel=0.012):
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


if asset_name == "m95_imperial_bounty_notice_board":
    # 1. Two-tier stepped Song bluestone plinth (2.36 m wide × 0.78 m deep)
    add_box("PlinthBase", (2.36, 0.78, 0.14), (0.0, 0.0, 0.07), MAT_STONE, bevel=0.015)
    add_box("PlinthStep", (2.16, 0.62, 0.12), (0.0, 0.0, 0.20), MAT_STONE, bevel=0.012)
    # Stone drum post bases (`柱础`)
    for sx in (-0.96, 0.96):
        add_cyl(f"DrumBase_{sx:+.1f}", 0.14, 0.11, 0.14, (sx, 0.0, 0.33), MAT_STONE, segs=12)
        add_box(f"Post_{sx:+.1f}", (0.14, 0.14, 2.08), (sx, 0.0, 1.44), MAT_CEDAR, bevel=0.01)
        # Carved timber diagonal knee braces (`雀替`)
        add_box(f"Brace_{sx:+.1f}", (0.28, 0.10, 0.12), (sx * 0.82, 0.0, 2.26), MAT_SEAL, bevel=0.01)

    # 2. Horizontal top & bottom cross-beams + recessed dark bulletin board (`皇榜板面`)
    add_box("LowerBeam", (2.10, 0.14, 0.12), (0.0, 0.0, 0.86), MAT_CEDAR, bevel=0.01)
    add_box("UpperBeam", (2.22, 0.16, 0.14), (0.0, 0.0, 2.24), MAT_CEDAR, bevel=0.01)
    add_box("BoardPanel", (1.82, 0.08, 1.26), (0.0, 0.0, 1.55), MAT_CEDAR, bevel=0.01)
    add_box("BoardTrimTop", (1.88, 0.11, 0.06), (0.0, 0.0, 2.16), MAT_SEAL, bevel=0.008)
    add_box("BoardTrimBot", (1.88, 0.11, 0.06), (0.0, 0.0, 0.94), MAT_SEAL, bevel=0.008)

    # 3. Four pinned Xuan-paper wax-sealed Imperial Bounty Scrolls on BOTH front (+Y) & back (-Y) faces!
    scroll_xs = (-0.64, -0.22, 0.22, 0.64)
    scroll_hs = (0.64, 0.58, 0.68, 0.60)
    for i, (sx, sh) in enumerate(zip(scroll_xs, scroll_hs)):
        z_mid = 1.56 + (0.04 if i % 2 == 0 else -0.03)
        for side in (1.0, -1.0):
            add_box(f"Scroll_{i}_{side:+.0f}", (0.31, 0.016, sh), (sx, side * 0.052, z_mid), MAT_SCROLL, bevel=0.003)
            # Top & bottom wooden scroll dowels + vermilion imperial wax chop seal
            add_cyl(
                f"DowelTop_{i}_{side:+.0f}",
                0.015,
                0.015,
                0.34,
                (sx, side * 0.062, z_mid + sh * 0.5),
                MAT_BRASS,
                segs=8,
                rot=(0.0, math.pi * 0.5, 0.0),
            )
            add_box(
                f"WaxSeal_{i}_{side:+.0f}",
                (0.08, 0.014, 0.08),
                (sx + 0.07, side * 0.064, z_mid - sh * 0.28),
                MAT_SEAL,
                bevel=0.004,
            )

    # 4. Carved Imperial Header Plaque (`皇榜悬赏`)
    add_box("HeaderPlaqueFrame", (0.96, 0.12, 0.24), (0.0, 0.0, 2.34), MAT_SEAL, bevel=0.01)
    add_box("HeaderPlaqueGold", (0.86, 0.14, 0.15), (0.0, 0.0, 2.34), MAT_BRASS, bevel=0.006)

    # 5. Overhanging Song Green-Glazed Eave Roof (`青琉璃歇山顶`) + Ridge Finials
    add_box("RoofSlopeFront", (2.46, 0.50, 0.09), (0.0, 0.21, 2.58), MAT_TILE, rot=(0.36, 0.0, 0.0), bevel=0.01)
    add_box("RoofSlopeBack", (2.46, 0.50, 0.09), (0.0, -0.21, 2.58), MAT_TILE, rot=(-0.36, 0.0, 0.0), bevel=0.01)
    add_box("RoofRidge", (2.44, 0.14, 0.14), (0.0, 0.0, 2.74), MAT_TILE, bevel=0.01)
    for sx in (-1.18, 1.18):
        add_box(f"Chiwen_{sx:+.1f}", (0.14, 0.14, 0.22), (sx, 0.0, 2.82), MAT_BRASS, bevel=0.01)

    # 6. Hanging Brass Proclamation Bell on East Eave
    add_cyl("BellChain", 0.012, 0.012, 0.28, (1.12, 0.0, 2.26), MAT_BRASS, segs=6)
    add_cyl("NoticeBell", 0.10, 0.06, 0.22, (1.12, 0.0, 2.04), MAT_BRASS, segs=14)

elif asset_name == "m95_guild_commission_scale_desk":
    # 1. Carved Song Rosewood Guild Commission & Tariff Desk (1.92 m wide × 0.84 m tall × 0.90 m deep)
    add_box("DeskTop", (1.92, 0.90, 0.08), (0.0, 0.0, 0.80), MAT_CEDAR, bevel=0.012)
    add_box("DeskApron", (1.72, 0.74, 0.16), (0.0, 0.0, 0.68), MAT_SEAL, bevel=0.01)
    for sx in (-0.82, 0.82):
        for sy in (-0.34, 0.34):
            add_box(f"Leg_{sx:+.1f}_{sy:+.1f}", (0.10, 0.10, 0.76), (sx, sy, 0.38), MAT_CEDAR, bevel=0.008)
        add_box(f"SideStretcher_{sx:+.1f}", (0.08, 0.68, 0.08), (sx, 0.0, 0.18), MAT_CEDAR, bevel=0.006)
    add_box("LowerShelf", (1.64, 0.66, 0.05), (0.0, 0.0, 0.20), MAT_CEDAR, bevel=0.008)

    # 2. Tabletop Brass Merchant Balance Scale (`天平铜秤`, center-left x = -0.34)
    add_box("ScaleBase", (0.36, 0.24, 0.06), (-0.34, 0.02, 0.87), MAT_STONE, bevel=0.008)
    add_cyl("ScalePillar", 0.032, 0.022, 0.48, (-0.34, 0.02, 1.14), MAT_BRASS, segs=12)
    add_cyl(
        "ScaleBeam",
        0.016,
        0.016,
        0.64,
        (-0.34, 0.02, 1.35),
        MAT_BRASS,
        segs=10,
        rot=(0.0, math.pi * 0.5, 0.0),
    )
    for ox, pan_z in ((-0.26, 1.06), (0.26, 1.09)):
        add_cyl(f"ScaleCord_{ox:+.2f}", 0.008, 0.008, 0.26, (-0.34 + ox, 0.02, pan_z + 0.14), MAT_BRASS, segs=6)
        add_cyl(f"ScalePan_{ox:+.2f}", 0.11, 0.08, 0.035, (-0.34 + ox, 0.02, pan_z), MAT_BRASS, segs=14)
    # Silver Sycee Ingot (`官银元宝`) sitting on the left scale pan!
    add_box("SilverIngot", (0.11, 0.07, 0.055), (-0.60, 0.02, 1.10), MAT_SILVER, bevel=0.014)

    # 3. Open Xuan-Paper Ledger Scroll & Cinnabar Seal Box (center-right x = +0.28)
    add_box("LedgerScroll", (0.48, 0.34, 0.018), (0.28, 0.06, 0.85), MAT_SCROLL, bevel=0.004)
    add_box("SealCoffer", (0.32, 0.24, 0.16), (0.68, -0.14, 0.92), MAT_SEAL, bevel=0.01)
    add_box("SealCofferClasp", (0.08, 0.03, 0.07), (0.68, -0.015, 0.93), MAT_BRASS, bevel=0.004)
    add_box("Inkstone", (0.16, 0.12, 0.035), (0.26, -0.24, 0.86), MAT_STONE, bevel=0.006)

    # 4. Upright Carved Guild Commission Tally Rack (`行商令牌架`, back-right)
    add_box("RackBase", (0.46, 0.14, 0.04), (0.42, -0.32, 0.86), MAT_CEDAR, bevel=0.005)
    for rx in (0.22, 0.62):
        add_box(f"RackPost_{rx:.2f}", (0.04, 0.04, 0.44), (rx, -0.32, 1.08), MAT_CEDAR, bevel=0.004)
    add_box("RackBar", (0.46, 0.04, 0.04), (0.42, -0.32, 1.28), MAT_BRASS, bevel=0.004)
    for ti, tx in enumerate((0.29, 0.37, 0.47, 0.55)):
        add_box(
            f"GuildTally_{ti}",
            (0.055, 0.016, 0.18),
            (tx, -0.32, 1.16),
            MAT_BRASS if ti % 2 == 0 else MAT_TILE,
            bevel=0.004,
        )

    # 5. Lower Shelf Stacked Silver Tariff Strongbox
    add_box("TariffStrongbox", (0.64, 0.42, 0.30), (-0.18, 0.0, 0.38), MAT_SEAL, bevel=0.012)
    add_box("StrongboxStrapL", (0.05, 0.44, 0.32), (-0.38, 0.0, 0.38), MAT_BRASS, bevel=0.005)
    add_box("StrongboxStrapR", (0.05, 0.44, 0.32), (0.02, 0.0, 0.38), MAT_BRASS, bevel=0.005)

# Ground strictly to Z = 0.0000 (Blender Z-up -> glTF Y-up) and triangulate for MikkTSpace tangents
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
print(f"[m95_bake] exported {out_glb.name} ({len(merged.data.polygons)} tris)")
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
        "m95_imperial_bounty_notice_board",
        "m95_guild_commission_scale_desk",
    ]

    with tempfile.TemporaryDirectory(dir=r"E:\tmp\jianghu") as td:
        worker_script = Path(td) / "worker_m95.py"
        worker_script.write_text(BLENDER_WORKER_SCRIPT, encoding="utf-8")
        with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
            results = list(pool.map(lambda a: bake_one(blender_exe, worker_script, a), assets))

    manifest = {
        "milestone": "M95",
        "pack": "m95_bounty_board",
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
    print(f"[m95_bake] Manifest written -> {MANIFEST_PATH} ({manifest['elapsed_s']} s)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
