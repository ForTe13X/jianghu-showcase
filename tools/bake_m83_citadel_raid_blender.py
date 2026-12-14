#!/usr/bin/env python3
"""
M83 Parallel Blender 5.3.0 PBR Asset Bakery — Stormveil-Grade Multi-Storey Citadel Raid & Tomb Boss (`镇岳天堡 · 铁浮屠玄陵`):
  1. m83_timber_war_balcony.glb      (~4.60 m wide x 3.40 m tall cantilevered Song dougong fighting gallery + parapet)
  2. m83_imperial_set_vault_chest.glb (~1.45 m wide x 1.08 m tall banded iron-and-gilt Northern Song imperial war coffer)
  3. m83_iron_pagoda_boss_statue.glb (~3.45 m tall towering Song `铁浮屠` lamellar-armored dreadnought boss + twin-crescent halberd)

All 3 GLBs are triangulated prior to export for MikkTSpace `TANGENT` attributes, grounded flush
at `y_min = 0.0 m`, verified for bounds/triangles/tangents, and indexed in
`rust/assets/models/m83_citadel_raid_manifest.json` (`AR7 50 -> 53`).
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
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m83_citadel_raid"
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m83_citadel_raid_manifest.json"
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m83_pbr_tex")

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

    # 1. Weathered Northern Song Fortress Timber (charred frontier cedar planks + nail studs)
    plank = 0.5 + 0.5 * np.sin(yy * 18.0 * math.tau)
    grain = 0.5 + 0.5 * np.sin((xx * 7.0 + 0.28 * np.sin(yy * 12.0 * math.tau)) * math.tau)
    h_ft = np.clip(0.32 + 0.34 * plank + 0.24 * grain, 0.0, 1.0)
    r_ft = 0.30 + 0.14 * grain + 0.05 * plank
    g_ft = 0.20 + 0.10 * grain + 0.04 * plank
    b_ft = 0.13 + 0.06 * grain
    save_pair("fortress_cedar_timber", np.stack([r_ft, g_ft, b_ft], axis=-1), h_ft, 5.0)

    # 2. Blackened `铁浮屠` Mountain-Scale Lamellar Armor Plate (burnished gunmetal + gold rivets)
    scale_x = 0.5 + 0.5 * np.cos(xx * 26.0 * math.tau)
    scale_y = 0.5 + 0.5 * np.sin((yy * 22.0 + 0.5 * (np.floor(xx * 26.0) % 2)) * math.tau)
    lam = np.clip(scale_x * 0.55 + scale_y * 0.45, 0.0, 1.0)
    h_lm = np.clip(0.25 + 0.65 * lam, 0.0, 1.0)
    r_lm = 0.18 + 0.14 * lam
    g_lm = 0.19 + 0.15 * lam
    b_lm = 0.22 + 0.17 * lam
    save_pair("iron_pagoda_lamellar", np.stack([r_lm, g_lm, b_lm], axis=-1), h_lm, 5.4)

    # 3. Imperial Crimson-Gold Lacquer Vault Coffer & Engraved Dragon-Bronze Filigree
    border = ((xx < 0.12) | (xx > 0.88) | (yy < 0.12) | (yy > 0.88)).astype(np.float32)
    scroll = 0.5 + 0.5 * np.sin(xx * 16.0 * math.tau) * np.cos(yy * 16.0 * math.tau)
    h_vc = np.clip(0.30 + 0.45 * border + 0.20 * scroll, 0.0, 1.0)
    r_vc = 0.46 + 0.38 * border + 0.06 * scroll
    g_vc = 0.11 + 0.54 * border + 0.04 * scroll
    b_vc = 0.08 + 0.18 * border
    save_pair("imperial_vault_lacquer", np.stack([r_vc, g_vc, b_vc], axis=-1), h_vc, 4.2)


WORKER_SCRIPT = r'''
import math
import sys
from pathlib import Path
import bpy
import bmesh
from mathutils import Matrix, Vector

argv = sys.argv[sys.argv.index("--") + 1 :]
asset_name = argv[0]
out_path = Path(argv[1])
tex_dir = Path(argv[2])

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene


def make_pbr_mat(name, base_rgba, rough=0.55, metal=0.0, tex_prefix=None, emit_rgba=None, emit_strength=0.0):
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


def add_uv_box_project(bm, scale=0.6):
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
    add_uv_box_project(bm, scale=0.55)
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


def add_cyl(bm, center, radius, height, segs=12, rot_euler=(0.0, 0.0, 0.0)):
    m = Matrix.Translation(center) @ Matrix.Rotation(rot_euler[2], 4, "Z") @ Matrix.Rotation(rot_euler[1], 4, "Y") @ Matrix.Rotation(rot_euler[0], 4, "X")
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=True, segments=segs, radius1=radius, radius2=radius, depth=height, matrix=m)


def add_tapered_cyl(bm, center, r1, r2, height, segs=12, rot_euler=(0.0, 0.0, 0.0)):
    m = Matrix.Translation(center) @ Matrix.Rotation(rot_euler[2], 4, "Z") @ Matrix.Rotation(rot_euler[1], 4, "Y") @ Matrix.Rotation(rot_euler[0], 4, "X")
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=True, segments=segs, radius1=r1, radius2=r2, depth=height, matrix=m)


def build_timber_war_balcony():
    # ~4.60 m wide x 3.40 m tall cantilevered Northern Song fortress war-balcony (`敌楼木栈`)
    # Grounded cleanly at z = 0.0 with heavy timber floor deck, diagonal corbel braces, shield parapet & eaves!
    mat_timber = make_pbr_mat("FortressTimber", (0.34, 0.22, 0.14, 1.0), rough=0.72, metal=0.0, tex_prefix="fortress_cedar_timber")
    mat_iron = make_pbr_mat("WarIron", (0.20, 0.21, 0.23, 1.0), rough=0.40, metal=0.86, tex_prefix="iron_pagoda_lamellar")
    mat_roof = make_pbr_mat("SlateRoof", (0.22, 0.24, 0.28, 1.0), rough=0.58, metal=0.08)
    mat_banner = make_pbr_mat("CrimsonShield", (0.58, 0.14, 0.10, 1.0), rough=0.56, metal=0.05, tex_prefix="imperial_vault_lacquer")

    bm_t = bmesh.new()
    # Heavy deck platform (`4.50 m x 2.10 m`) sitting on cross-bearers (`z = 0.0 .. 1.05` support struts + deck at `z = 1.05`)
    add_box(bm_t, (0.0, 0.0, 1.08), (4.50, 2.10, 0.20))
    # 4 heavy vertical corner & flank oak posts from `z = 0.0` up to roof beams (`z = 2.95`)
    for px in (-2.05, -0.70, 0.70, 2.05):
        add_box(bm_t, (px, -0.90, 1.48), (0.20, 0.20, 2.96))
    for px in (-2.05, 2.05):
        add_box(bm_t, (px, 0.90, 1.48), (0.20, 0.20, 2.96))
        # Diagonal Song corbel support struts bracing under the forward deck
        add_box(bm_t, (px, 0.15, 0.56), (0.16, 1.45, 0.16), rot_euler=(0.64, 0.0, 0.0))
    # Horizontal floor joists & balustrade rails
    add_box(bm_t, (0.0, 0.90, 1.92), (4.35, 0.14, 0.14))
    add_box(bm_t, (0.0, 0.90, 1.48), (4.35, 0.12, 0.12))
    # Front defensive timber battlement shield merlons (with archer embrasure gaps!)
    for mx in (-1.65, -0.55, 0.55, 1.65):
        add_box(bm_t, (mx, 0.98, 1.62), (0.76, 0.12, 0.96))
    # Cross roof ridge purlins
    add_box(bm_t, (0.0, 0.0, 2.96), (4.55, 0.22, 0.22))
    add_box(bm_t, (0.0, 0.90, 2.86), (4.45, 0.18, 0.18))
    finalize_bm("balcony_timber", bm_t, mat_timber)

    # Sloped dark-slate Song overhanging eave canopy (`z = 2.85 .. 3.40`)
    bm_r = bmesh.new()
    add_box(bm_r, (0.0, 0.45, 3.10), (4.60, 1.45, 0.14), rot_euler=(-0.34, 0.0, 0.0))
    add_box(bm_r, (0.0, -0.45, 3.18), (4.60, 1.15, 0.14), rot_euler=(0.28, 0.0, 0.0))
    add_box(bm_r, (0.0, 0.0, 3.34), (4.60, 0.22, 0.12))
    finalize_bm("balcony_roof", bm_r, mat_roof)

    # Crimson lacquered Song war-shields hung along parapet
    bm_b = bmesh.new()
    for sx in (-1.65, -0.55, 0.55, 1.65):
        add_box(bm_b, (sx, 1.07, 1.56), (0.52, 0.06, 0.72))
    finalize_bm("balcony_shields", bm_b, mat_banner)

    # Forged iron tie-brackets & hanging iron hooks
    bm_i = bmesh.new()
    for px in (-2.05, 2.05):
        add_box(bm_i, (px, 0.90, 1.08), (0.26, 0.26, 0.24))
        add_box(bm_i, (px, 0.90, 2.82), (0.26, 0.26, 0.20))
    finalize_bm("balcony_iron", bm_i, mat_iron)


def build_imperial_set_vault_chest():
    # ~1.45 m wide x 1.08 m tall Northern Song imperial iron-and-gilt set-synergy war coffer
    mat_lacquer = make_pbr_mat("VaultLacquer", (0.50, 0.12, 0.09, 1.0), rough=0.36, metal=0.05, tex_prefix="imperial_vault_lacquer")
    mat_gilt = make_pbr_mat("ImperialGilt", (0.94, 0.76, 0.28, 1.0), rough=0.24, metal=0.92)
    mat_iron = make_pbr_mat("DarkIronBands", (0.18, 0.20, 0.24, 1.0), rough=0.38, metal=0.88, tex_prefix="iron_pagoda_lamellar")
    mat_jade = make_pbr_mat("VaultJadeSeal", (0.24, 0.88, 0.72, 1.0), rough=0.18, metal=0.15, emit_rgba=(0.24, 0.95, 0.78, 1.0), emit_strength=1.9)

    bm_l = bmesh.new()
    # Base plinth + stepped lacquer chest body (`1.38 m x 0.82 m`)
    add_box(bm_l, (0.0, 0.0, 0.08), (1.42, 0.86, 0.16))
    add_box(bm_l, (0.0, 0.0, 0.44), (1.32, 0.78, 0.58))
    # Arched vaulted coffer lid (`z = 0.73 .. 1.06`)
    add_box(bm_l, (0.0, 0.0, 0.84), (1.36, 0.82, 0.22))
    add_box(bm_l, (0.0, 0.0, 0.98), (1.28, 0.60, 0.14))
    finalize_bm("chest_lacquer", bm_l, mat_lacquer)

    # Heavy blackened-iron reinforcement straps & corner guards
    bm_i = bmesh.new()
    for sx in (-0.64, -0.26, 0.26, 0.64):
        add_box(bm_i, (sx, 0.0, 0.54), (0.08, 0.84, 0.74))
        add_box(bm_i, (sx, 0.0, 0.95), (0.08, 0.68, 0.22))
    finalize_bm("chest_iron_bands", bm_i, mat_iron)

    # Imperial gilt dragon-head lock plate, rim trim, lid crown bar & side handles
    bm_g = bmesh.new()
    add_box(bm_g, (0.0, 0.41, 0.64), (0.34, 0.06, 0.30))
    add_box(bm_g, (0.0, 0.0, 1.06), (1.30, 0.10, 0.04))
    for sx in (-0.70, 0.70):
        add_cyl(bm_g, (sx, 0.0, 0.46), 0.11, 0.06, segs=12, rot_euler=(0.0, math.pi * 0.5, 0.0))
    finalize_bm("chest_gilt", bm_g, mat_gilt)

    # Glowing jade imperial dragon-seal medallion in lock center
    bm_j = bmesh.new()
    add_cyl(bm_j, (0.0, 0.44, 0.64), 0.085, 0.04, segs=12, rot_euler=(math.pi * 0.5, 0.0, 0.0))
    finalize_bm("chest_jade_seal", bm_j, mat_jade)


def build_iron_pagoda_boss_statue():
    # ~3.45 m towering Song `铁浮屠 · 幽冥战尊` armored dreadnought boss + twin-crescent halberd
    mat_armor = make_pbr_mat("IronPagodaArmor", (0.20, 0.22, 0.26, 1.0), rough=0.34, metal=0.90, tex_prefix="iron_pagoda_lamellar")
    mat_gilt = make_pbr_mat("BossGiltTrim", (0.92, 0.72, 0.26, 1.0), rough=0.25, metal=0.94)
    mat_cape = make_pbr_mat("BossCrimsonCape", (0.56, 0.10, 0.09, 1.0), rough=0.66, metal=0.04, tex_prefix="imperial_vault_lacquer")
    mat_glow = make_pbr_mat("BossEmberVisor", (1.0, 0.32, 0.12, 1.0), rough=0.15, metal=0.10, emit_rgba=(1.0, 0.38, 0.12, 1.0), emit_strength=4.2)

    bm_a = bmesh.new()
    # Heavy lamellar armored boots & greaves (`z = 0.0 .. 1.05`)
    for sx in (-0.32, 0.32):
        add_box(bm_a, (sx, 0.06, 0.14), (0.30, 0.44, 0.28))
        add_tapered_cyl(bm_a, (sx, 0.0, 0.64), 0.16, 0.20, 0.78, segs=12)
    # Layered Song `铁浮屠` lamellar tasset skirt (`z = 0.96 .. 1.56`)
    add_tapered_cyl(bm_a, (0.0, 0.0, 1.26), 0.62, 0.46, 0.62, segs=12)
    # Broad armored torso & mountain-scale cuirass (`z = 1.55 .. 2.38`)
    add_tapered_cyl(bm_a, (0.0, 0.0, 1.96), 0.44, 0.56, 0.84, segs=12)
    # Towering spiked beast-head pauldrons & armored gauntlets
    for sx in (-0.68, 0.68):
        add_box(bm_a, (sx, 0.0, 2.24), (0.46, 0.48, 0.36), rot_euler=(0.0, sx * 0.28, 0.0))
        add_tapered_cyl(bm_a, (sx * 1.10, 0.12, 1.72), 0.13, 0.17, 0.76, segs=10, rot_euler=(0.25, 0.0, 0.0))
    # Armored war helmet (`凤翅铁兜鍪`, `z = 2.42 .. 3.02`)
    add_tapered_cyl(bm_a, (0.0, 0.0, 2.70), 0.26, 0.22, 0.54, segs=12)
    add_tapered_cyl(bm_a, (0.0, 0.0, 3.04), 0.20, 0.04, 0.28, segs=10)
    # Twin-crescent iron halberd (`方天画戟`) held cleanly in right gauntlet (`x = +0.92`)
    add_cyl(bm_a, (0.94, 0.26, 1.72), 0.042, 3.44, segs=10)
    add_tapered_cyl(bm_a, (0.94, 0.26, 3.30), 0.08, 0.01, 0.30, segs=8)
    finalize_bm("boss_armor_halberd", bm_a, mat_armor)

    # Gilt dragon breastplate mirror (`护心镜`), horned helmet wings & crescent halberd blades
    bm_g = bmesh.new()
    add_cyl(bm_g, (0.0, 0.52, 2.04), 0.22, 0.06, segs=14, rot_euler=(math.pi * 0.5, 0.0, 0.0))
    add_box(bm_g, (0.0, 0.0, 1.56), (0.94, 0.94, 0.12))
    for sx in (-0.34, 0.34):
        add_box(bm_g, (sx, 0.02, 2.98), (0.38, 0.08, 0.14), rot_euler=(0.0, -sx * 1.15, 0.0))
    # Twin crescent halberd side blades (`z = 2.86 .. 3.18`)
    add_box(bm_g, (0.94, 0.44, 3.00), (0.05, 0.34, 0.36), rot_euler=(0.30, 0.0, 0.0))
    add_box(bm_g, (0.94, 0.08, 3.00), (0.05, 0.34, 0.36), rot_euler=(-0.30, 0.0, 0.0))
    finalize_bm("boss_gilt_trim", bm_g, mat_gilt)

    # Sweeping crimson silk war-cape behind armored shoulders
    bm_c = bmesh.new()
    add_box(bm_c, (0.0, -0.48, 1.48), (1.06, 0.12, 1.98), rot_euler=(-0.18, 0.0, 0.0))
    finalize_bm("boss_cape", bm_c, mat_cape)

    # Glowing ember-crimson visor slit & heart-mirror core
    bm_v = bmesh.new()
    add_box(bm_v, (0.0, 0.25, 2.68), (0.28, 0.05, 0.06))
    add_cyl(bm_v, (0.0, 0.56, 2.04), 0.09, 0.04, segs=12, rot_euler=(math.pi * 0.5, 0.0, 0.0))
    finalize_bm("boss_ember_glow", bm_v, mat_glow)


BUILDERS = {
    "m83_timber_war_balcony": build_timber_war_balcony,
    "m83_imperial_set_vault_chest": build_imperial_set_vault_chest,
    "m83_iron_pagoda_boss_statue": build_iron_pagoda_boss_statue,
}

BUILDERS[asset_name]()

# Ground entire assembly flush to z_min == 0.0 (Blender Z-up -> Bevy Y-up!)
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
        "m83_timber_war_balcony",
        "m83_imperial_set_vault_chest",
        "m83_iron_pagoda_boss_statue",
    ]
    tmp_dir = Path(r"E:\tmp\jianghu")
    tmp_dir.mkdir(parents=True, exist_ok=True)
    fd, wpath = tempfile.mkstemp(prefix="m83_worker_", suffix=".py", dir=str(tmp_dir))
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
            "pack": "m83_citadel_raid",
            "title": "M83 Stormveil Multi-Storey Citadel Raid & Iron Pagoda Tomb Boss",
            "blender_exe": blender_exe,
            "total_bake_s": round(time.perf_counter() - t_start, 2),
            "assets": {k: results[k] for k in assets},
        }
        MANIFEST_PATH.write_text(json.dumps(manifest, indent=2, ensure_ascii=False), encoding="utf-8")
        print(f"[m83_bakery] ALL 3 GLBs baked in {manifest['total_bake_s']}s -> {MANIFEST_PATH}")
    finally:
        worker_py.unlink(missing_ok=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
