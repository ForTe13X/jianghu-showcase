#!/usr/bin/env python3
"""
M81 Parallel Blender 5.3.0 Open-World Boss Lair Cover Props & War-Banner GLB Bakery
for 行者江湖 (Jianghu).

Bakes 3 museum-grade sculpted PBR GLBs (`rust/assets/models/m81_boss_lairs/`):
  1. m81_song_dragon_pillar.glb — Carved Song dragon-relief dueling stone pillar (H ~ 3.85 m, y_min = 0.0 m)
  2. m81_iron_war_brazier.glb   — Tripod Song cast-iron war cauldron brazier w/ glowing coals (H ~ 1.62 m, y_min = 0.0 m)
  3. m81_lair_war_banner.glb    — Forged Song martial war-standard flagpole & silk banner (H ~ 4.20 m, y_min = 0.0 m)

All meshes are triangulated before glTF export for guaranteed MikkTSpace TANGENT attributes.
"""

from __future__ import annotations

import concurrent.futures
import json
import math
import struct
import subprocess
import sys
import time
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
MODELS_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m81_boss_lairs"
BLENDER_EXE = Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe")
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m81_boss_lairs_tex_cache")
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m81_boss_lairs_manifest.json"

MAX_BYTES_PER_GLB = 1_900 * 1024
MAX_TRIS_PER_GLB = 28_000

ASSET_SPECS: list[tuple[str, Path]] = [
    ("m81_song_dragon_pillar", MODELS_DIR / "m81_song_dragon_pillar.glb"),
    ("m81_iron_war_brazier", MODELS_DIR / "m81_iron_war_brazier.glb"),
    ("m81_lair_war_banner", MODELS_DIR / "m81_lair_war_banner.glb"),
]


def generate_pbr_kit() -> None:
    import numpy as np
    from PIL import Image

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

    # 1. Weathered Carved Song Limestone with Dragon Relief & Moss Patina
    chisel = 0.5 + 0.5 * np.sin((xx * 18.0 + 0.35 * np.sin(yy * 14.0 * math.tau)) * math.tau)
    grain = 0.5 + 0.5 * np.sin(xx * 42.0 * math.tau) * np.cos(yy * 38.0 * math.tau)
    moss = np.clip((1.0 - yy * 1.4) * (0.5 + 0.5 * np.sin(xx * 9.0 * math.tau)), 0.0, 1.0) ** 2
    h_st = np.clip(0.35 + 0.38 * chisel + 0.18 * grain, 0.0, 1.0)
    r_s = 0.54 + 0.14 * chisel + 0.06 * grain - 0.22 * moss
    g_s = 0.52 + 0.13 * chisel + 0.06 * grain - 0.06 * moss
    b_s = 0.47 + 0.11 * chisel + 0.05 * grain - 0.24 * moss
    save_pair("song_carved_limestone", np.stack([r_s, g_s, b_s], axis=-1), h_st, 5.2)

    # 2. Hammered Black Cast-Iron War Cauldron with Warm Soot Patina
    pit = 0.5 + 0.5 * np.sin((xx * 26.0 + yy * 22.0) * math.tau) * np.cos((xx * 19.0 - yy * 29.0) * math.tau)
    band = (np.sin(yy * 10.0 * math.tau) > 0.55).astype(np.float32)
    h_ir = np.clip(0.30 + 0.36 * pit + 0.28 * band, 0.0, 1.0)
    r_i = 0.18 + 0.10 * pit + 0.16 * band
    g_i = 0.17 + 0.09 * pit + 0.12 * band
    b_i = 0.16 + 0.08 * pit + 0.06 * band
    save_pair("cast_iron_cauldron", np.stack([r_i, g_i, b_i], axis=-1), h_ir, 5.4)

    # 3. Imperial Crimson-Gold Brocade Martial Sect War Banner (`战旗`)
    weave = 0.5 + 0.5 * np.sin(xx * 48.0 * math.tau) * np.sin(yy * 48.0 * math.tau)
    border = ((xx < 0.12) | (xx > 0.88) | (yy < 0.10) | (yy > 0.90)).astype(np.float32)
    medallion = np.exp(-(((xx - 0.5) / 0.22) ** 2 + ((yy - 0.55) / 0.22) ** 2))
    gold_ink = np.clip(border * 0.85 + (medallion > 0.48).astype(np.float32) * 0.90, 0.0, 1.0)
    h_bn = np.clip(0.35 + 0.25 * weave + 0.35 * gold_ink, 0.0, 1.0)
    r_b = 0.64 * (1.0 - gold_ink) + 0.90 * gold_ink + 0.04 * weave
    g_b = 0.11 * (1.0 - gold_ink) + 0.68 * gold_ink + 0.03 * weave
    b_b = 0.10 * (1.0 - gold_ink) + 0.18 * gold_ink + 0.02 * weave
    save_pair("martial_war_banner", np.stack([r_b, g_b, b_b], axis=-1), h_bn, 3.4)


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


def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def make_pbr_mat(
    name: str,
    tex_stem: str | None = None,
    base_color=(0.7, 0.7, 0.7, 1.0),
    metallic=0.1,
    roughness=0.55,
    emission=(0.0, 0.0, 0.0, 1.0),
    emission_strength=0.0,
    uv_scale=(1.0, 1.0),
):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    bsdf.inputs["Base Color"].default_value = base_color
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    if emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = emission
        bsdf.inputs["Emission Strength"].default_value = emission_strength

    if tex_stem:
        alb_path = tex_dir / f"{tex_stem}_albedo.png"
        nrm_path = tex_dir / f"{tex_stem}_normal.png"
        tc = nt.nodes.new("ShaderNodeTexCoord")
        mp = nt.nodes.new("ShaderNodeMapping")
        mp.inputs["Scale"].default_value = (uv_scale[0], uv_scale[1], 1.0)
        nt.links.new(tc.outputs["UV"], mp.inputs["Vector"])

        if alb_path.exists():
            t_alb = nt.nodes.new("ShaderNodeTexImage")
            t_alb.image = bpy.data.images.load(str(alb_path))
            t_alb.image.pack()
            nt.links.new(mp.outputs["Vector"], t_alb.inputs["Vector"])
            nt.links.new(t_alb.outputs["Color"], bsdf.inputs["Base Color"])
        if nrm_path.exists():
            t_nrm = nt.nodes.new("ShaderNodeTexImage")
            t_nrm.image = bpy.data.images.load(str(nrm_path))
            t_nrm.image.colorspace_settings.name = "Non-Color"
            t_nrm.image.pack()
            nmap = nt.nodes.new("ShaderNodeNormalMap")
            nmap.inputs["Strength"].default_value = 0.90
            nt.links.new(mp.outputs["Vector"], t_nrm.inputs["Vector"])
            nt.links.new(t_nrm.outputs["Color"], nmap.inputs["Color"])
            nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])
    return mat


def finalize_mesh(bm, name: str, mats: list, planar_uv=False):
    bmesh.ops.triangulate(bm, faces=bm.faces)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    uv_layer = bm.loops.layers.uv.verify()
    for f in bm.faces:
        for lp in f.loops:
            v = lp.vert.co
            if planar_uv:
                u = v.x * 0.65 + 0.5
                w = (v.z - 1.2) * 0.35
            else:
                u = math.atan2(v.y, v.x) / math.tau + 0.5
                w = v.z * 0.35
            lp[uv_layer].uv = (u, w)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    for m in mats:
        mesh.materials.append(m)
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    for p in mesh.polygons:
        p.use_smooth = True
    return obj


def add_loft_tube(bm, rings: list[list[Vector]], mat_idx: int, close_u=True, cap_ends=False):
    v_rings = [[bm.verts.new(p) for p in r] for r in rings]
    n_u = len(v_rings[0])
    for r_i in range(len(v_rings) - 1):
        a = v_rings[r_i]
        b = v_rings[r_i + 1]
        lim = n_u if close_u else n_u - 1
        for u in range(lim):
            u2 = (u + 1) % n_u
            try:
                f = bm.faces.new((a[u], a[u2], b[u2], b[u]))
                f.material_index = mat_idx
            except ValueError:
                pass
    if cap_ends and len(v_rings) >= 2:
        try:
            f0 = bm.faces.new(list(reversed(v_rings[0])))
            f0.material_index = mat_idx
        except ValueError:
            pass
        try:
            f1 = bm.faces.new(v_rings[-1])
            f1.material_index = mat_idx
        except ValueError:
            pass


def build_song_dragon_pillar():
    """
    M81 Carved Song Dragon-Relief Stone Dueling Pillar (`雕龙石柱`):
    Octagonal lotus plinth, fluted limestone column shaft with helical carved stone dragon coil,
    cloud-scroll capital & bronze finial cap. Height ~ 3.85 m, y_min = 0.0 m.
    """
    mat_stone = make_pbr_mat(
        "M81_PillarStone",
        tex_stem="song_carved_limestone",
        base_color=(0.62, 0.59, 0.54, 1.0),
        metallic=0.04,
        roughness=0.78,
        uv_scale=(2.0, 2.0),
    )
    mat_bronze = make_pbr_mat(
        "M81_PillarBronze",
        base_color=(0.76, 0.56, 0.22, 1.0),
        metallic=0.88,
        roughness=0.32,
    )

    bm = bmesh.new()

    # 1. Stepped Octagonal Lotus Plinth + Main Fluted Column + Cloud Capital (Z = 0.0..3.62 m)
    profile = [
        (0.00, 0.62), (0.24, 0.60), (0.32, 0.48), (0.48, 0.45), (0.58, 0.34),
        (1.20, 0.33), (2.10, 0.32), (2.95, 0.31), (3.12, 0.44), (3.30, 0.52),
        (3.48, 0.46), (3.62, 0.30),
    ]
    rings = []
    for (zz, rr) in profile:
        rings.append([
            Vector((rr * math.cos(j * math.tau / 16), rr * math.sin(j * math.tau / 16), zz))
            for j in range(16)
        ])
    add_loft_tube(bm, rings, mat_idx=0, close_u=True, cap_ends=True)

    # 2. Helical carved stone dragon coiling 2.2 turns around the shaft (Z = 0.68..3.02 m)
    coil_rings = []
    steps = 36
    for k in range(steps + 1):
        t = k / float(steps)
        th = t * math.tau * 2.15
        zz = 0.68 + t * 2.34
        r_c = 0.36
        rad = 0.078 * (0.45 + 0.55 * math.sin(t * math.pi)) + (0.04 if t > 0.88 else 0.0)
        ctr = Vector((r_c * math.cos(th), r_c * math.sin(th), zz))
        dir_r = Vector((math.cos(th), math.sin(th), 0.0))
        dir_u = Vector((0.0, 0.0, 1.0))
        coil_rings.append([
            ctr + (dir_r * math.cos(j * math.tau / 8) + dir_u * math.sin(j * math.tau / 8)) * rad
            for j in range(8)
        ])
    add_loft_tube(bm, coil_rings, mat_idx=0, close_u=True, cap_ends=True)

    # 3. Bronze Lotus Flame Finial Cap (Z = 3.58..3.85 m)
    fin_rings = []
    for (zz, rr) in ((3.58, 0.28), (3.68, 0.22), (3.78, 0.10), (3.85, 0.015)):
        fin_rings.append([
            Vector((rr * math.cos(j * math.tau / 12), rr * math.sin(j * math.tau / 12), zz))
            for j in range(12)
        ])
    add_loft_tube(bm, fin_rings, mat_idx=1, close_u=True, cap_ends=True)

    finalize_mesh(bm, "M81_SongDragonPillar", [mat_stone, mat_bronze])


def build_iron_war_brazier():
    """
    M81 Tripod Song Cast-Iron Boss-Lair War Brazier (`玄铁战鼎`):
    Three curved iron claw legs, riveted cauldron bowl, twin upright bronze ears,
    and glowing hot ember coal bed. Height ~ 1.62 m, y_min = 0.0 m.
    """
    mat_iron = make_pbr_mat(
        "M81_BrazierIron",
        tex_stem="cast_iron_cauldron",
        base_color=(0.20, 0.19, 0.18, 1.0),
        metallic=0.86,
        roughness=0.42,
        uv_scale=(2.0, 1.5),
    )
    mat_ember = make_pbr_mat(
        "M81_BrazierEmber",
        base_color=(1.0, 0.38, 0.08, 1.0),
        metallic=0.05,
        roughness=0.65,
        emission=(1.0, 0.42, 0.06, 1.0),
        emission_strength=3.4,
    )
    mat_bronze = make_pbr_mat(
        "M81_BrazierBronzeTrim",
        base_color=(0.82, 0.62, 0.24, 1.0),
        metallic=0.90,
        roughness=0.28,
    )

    bm = bmesh.new()

    # 1. Tripod Stone Foot Pad + 3 Curved Iron Legs (`鼎足`, Z = 0.0..0.78 m)
    for k in range(3):
        th = k * math.tau / 3.0
        dir_r = Vector((math.cos(th), math.sin(th), 0.0))
        dir_t = Vector((-math.sin(th), math.cos(th), 0.0))
        leg_rings = []
        for (zz, rr, rad) in ((0.00, 0.48, 0.085), (0.24, 0.44, 0.074), (0.54, 0.36, 0.072), (0.78, 0.34, 0.082)):
            ctr = dir_r * rr + Vector((0.0, 0.0, zz))
            leg_rings.append([
                ctr + (dir_r * math.cos(j * math.tau / 8) + dir_t * math.sin(j * math.tau / 8)) * rad
                for j in range(8)
            ])
        add_loft_tube(bm, leg_rings, mat_idx=0, close_u=True, cap_ends=True)

    # 2. Heavy Cast-Iron Cauldron Bowl (`鼎腹`, Z = 0.56..1.34 m, outer dia 1.16 m)
    bowl_prof = [
        (0.56, 0.24), (0.68, 0.46), (0.90, 0.58), (1.14, 0.56), (1.28, 0.62), (1.34, 0.54),
    ]
    bowl_rings = []
    for (zz, rr) in bowl_prof:
        bowl_rings.append([
            Vector((rr * math.cos(j * math.tau / 20), rr * math.sin(j * math.tau / 20), zz))
            for j in range(20)
        ])
    add_loft_tube(bm, bowl_rings, mat_idx=0, close_u=True, cap_ends=True)

    # 3. Twin Upright Bronze Cauldron Ears (`鼎耳`, reaching Z = 1.62 m)
    for side in (-1.0, 1.0):
        ear_rings = []
        for s_i in range(9):
            t = s_i / 8.0
            ang = t * math.pi
            px = side * (0.56 + 0.11 * math.sin(ang))
            py = 0.14 * math.cos(ang)
            pz = 1.24 + 0.38 * math.sin(ang)
            ctr = Vector((px, py, pz))
            ear_rings.append([
                ctr + Vector((0.042 * math.cos(j * math.tau / 6), 0.042 * math.sin(j * math.tau / 6), 0.0))
                for j in range(6)
            ])
        add_loft_tube(bm, ear_rings, mat_idx=2, close_u=True, cap_ends=True)

    # 4. Glowing Hot Charcoal Mound (`炭火`, Z = 1.24..1.44 m)
    coal_rings = []
    for (zz, rr) in ((1.26, 0.48), (1.36, 0.36), (1.44, 0.14), (1.47, 0.02)):
        coal_rings.append([
            Vector((rr * math.cos(j * math.tau / 12), rr * math.sin(j * math.tau / 12), zz))
            for j in range(12)
        ])
    add_loft_tube(bm, coal_rings, mat_idx=1, close_u=True, cap_ends=True)

    finalize_mesh(bm, "M81_IronWarBrazier", [mat_iron, mat_ember, mat_bronze])


def build_lair_war_banner():
    """
    M81 Song Martial Sect Boss-Lair War Banner (`武林秘境战旗`):
    Carved stone pole base, dark lacquer wood mast, gilded bronze spearhead finial,
    carved horizontal crossbar, and wind-billowing crimson-gold embroidered silk banner.
    Height ~ 4.20 m, y_min = 0.0 m.
    """
    mat_pole = make_pbr_mat(
        "M81_BannerPole",
        base_color=(0.24, 0.13, 0.08, 1.0),
        metallic=0.10,
        roughness=0.52,
    )
    mat_gold = make_pbr_mat(
        "M81_BannerGold",
        base_color=(0.94, 0.74, 0.24, 1.0),
        metallic=0.92,
        roughness=0.22,
    )
    mat_silk = make_pbr_mat(
        "M81_BannerSilk",
        tex_stem="martial_war_banner",
        base_color=(0.76, 0.14, 0.12, 1.0),
        metallic=0.06,
        roughness=0.62,
        emission=(0.42, 0.08, 0.04, 1.0),
        emission_strength=0.28,
    )

    bm = bmesh.new()

    # 1. Stone Socket Base + Tall Lacquered Pole (Z = 0.0..3.82 m)
    pole_prof = [(0.0, 0.26), (0.32, 0.22), (0.42, 0.065), (3.82, 0.045)]
    pole_rings = [
        [Vector((rr * math.cos(j * math.tau / 10), rr * math.sin(j * math.tau / 10), zz)) for j in range(10)]
        for (zz, rr) in pole_prof
    ]
    add_loft_tube(bm, pole_rings, mat_idx=0, close_u=True, cap_ends=True)

    # 2. Forged Gilded Bronze Spear Finial (Z = 3.82..4.20 m)
    fin_prof = [(3.80, 0.065), (3.92, 0.095), (4.06, 0.055), (4.20, 0.008)]
    fin_rings = [
        [Vector((rr * math.cos(j * math.tau / 8), rr * math.sin(j * math.tau / 8), zz)) for j in range(8)]
        for (zz, rr) in fin_prof
    ]
    add_loft_tube(bm, fin_rings, mat_idx=1, close_u=True, cap_ends=True)

    # 3. Horizontal Crossbar at Z = 3.55 m (X = -0.62..+0.62 m)
    bar_rings = []
    for xx in (-0.64, -0.56, 0.56, 0.64):
        rad = 0.048 if abs(xx) > 0.58 else 0.036
        bar_rings.append([
            Vector((xx, rad * math.cos(j * math.tau / 8), 3.55 + rad * math.sin(j * math.tau / 8)))
            for j in range(8)
        ])
    add_loft_tube(bm, bar_rings, mat_idx=1, close_u=True, cap_ends=True)

    # 4. Wind-Billowing Double-Sided Silk Martial War Banner hanging Z = 3.52..1.32 m!
    nx, nz = 8, 12
    front_grid = []
    back_grid = []
    for iz in range(nz + 1):
        vz = iz / float(nz)
        zz = 3.52 - vz * 2.20
        row_f = []
        row_b = []
        for ix in range(nx + 1):
            ux = ix / float(nx)
            xx = -0.54 + ux * 1.08
            # Graceful wind wave increasing toward lower silk hem
            wave_y = 0.14 * (vz ** 1.2) * math.sin(vz * 4.2 + ux * 2.4) + 0.05 * vz
            # Subtle swallowtail V-notch at bottom hem
            z_notch = zz + (0.24 * (1.0 - abs(ux - 0.5) * 2.0) if iz == nz else 0.0)
            row_f.append(bm.verts.new(Vector((xx, wave_y + 0.012, z_notch))))
            row_b.append(bm.verts.new(Vector((xx, wave_y - 0.012, z_notch))))
        front_grid.append(row_f)
        back_grid.append(row_b)

    for iz in range(nz):
        for ix in range(nx):
            f1 = bm.faces.new((front_grid[iz][ix], front_grid[iz][ix + 1], front_grid[iz + 1][ix + 1], front_grid[iz + 1][ix]))
            f1.material_index = 2
            f2 = bm.faces.new((back_grid[iz][ix + 1], back_grid[iz][ix], back_grid[iz + 1][ix], back_grid[iz + 1][ix + 1]))
            f2.material_index = 2

    finalize_mesh(bm, "M81_LairWarBanner", [mat_pole, mat_gold, mat_silk], planar_uv=True)


clear_scene()
if asset_name == "m81_song_dragon_pillar":
    build_song_dragon_pillar()
elif asset_name == "m81_iron_war_brazier":
    build_iron_war_brazier()
elif asset_name == "m81_lair_war_banner":
    build_lair_war_banner()
else:
    raise RuntimeError(f"Unknown M81 asset: {asset_name}")

out_path.parent.mkdir(parents=True, exist_ok=True)
bpy.ops.export_scene.gltf(
    filepath=str(out_path),
    export_format="GLB",
    export_texcoords=True,
    export_normals=True,
    export_tangents=True,
    export_materials="EXPORT",
    export_image_format="AUTO",
)
print(f"[m81_bakery] exported {asset_name} -> {out_path}")
'''


def inspect_glb(path: Path) -> dict:
    raw = path.read_bytes()
    magic, _, _ = struct.unpack_from("<4sII", raw, 0)
    if magic != b"glTF":
        raise RuntimeError(f"Invalid GLB magic in {path}")
    json_len, _ = struct.unpack_from("<II", raw, 12)
    gltf = json.loads(raw[20 : 20 + json_len].decode("utf-8"))
    tris = 0
    has_tangents = True
    mins = [1e9, 1e9, 1e9]
    maxs = [-1e9, -1e9, -1e9]
    accessors = gltf.get("accessors", [])
    for mesh in gltf.get("meshes", []):
        for prim in mesh.get("primitives", []):
            attrs = prim.get("attributes", {})
            if "TANGENT" not in attrs:
                has_tangents = False
            pos_idx = attrs.get("POSITION")
            if pos_idx is not None:
                acc = accessors[pos_idx]
                if "min" in acc and "max" in acc:
                    for k in range(3):
                        mins[k] = min(mins[k], float(acc["min"][k]))
                        maxs[k] = max(maxs[k], float(acc["max"][k]))
            ind_idx = prim.get("indices")
            if ind_idx is not None:
                tris += int(accessors[ind_idx]["count"]) // 3
    ext = [round(maxs[k] - mins[k], 3) for k in range(3)]
    return {
        "bytes": len(raw),
        "tris": tris,
        "has_tangents": has_tangents,
        "extent_xyz_m": ext,
        "y_min": round(mins[1], 3),
        "y_max": round(maxs[1], 3),
        "span_max_m": round(max(ext), 3),
    }


def bake_one(spec: tuple[str, Path], worker_py: Path) -> tuple[str, dict]:
    name, out_path = spec
    t0 = time.perf_counter()
    cmd = [
        str(BLENDER_EXE),
        "--background",
        "--factory-startup",
        "--python-exit-code",
        "1",
        "--python",
        str(worker_py),
        "--",
        name,
        str(out_path),
        str(TEX_CACHE_DIR),
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if proc.returncode != 0:
        raise RuntimeError(f"Blender failed for {name}:\n{proc.stdout}\n{proc.stderr}")
    info = inspect_glb(out_path)
    info["wall_s"] = round(time.perf_counter() - t0, 2)
    if not info["has_tangents"]:
        raise RuntimeError(f"{name} missing TANGENT attribute")
    if info["bytes"] > MAX_BYTES_PER_GLB or info["tris"] > MAX_TRIS_PER_GLB:
        raise RuntimeError(f"{name} exceeded budget: {info}")
    return name, info


def main() -> int:
    if not BLENDER_EXE.exists():
        print(f"ERROR: Blender not found at {BLENDER_EXE}", file=sys.stderr)
        return 1
    t_start = time.perf_counter()
    MODELS_DIR.mkdir(parents=True, exist_ok=True)
    generate_pbr_kit()
    worker_py = TEX_CACHE_DIR / "m81_worker.py"
    worker_py.write_text(WORKER_SCRIPT, encoding="utf-8")

    results: dict[str, dict] = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        futs = [pool.submit(bake_one, sp, worker_py) for sp in ASSET_SPECS]
        for fut in concurrent.futures.as_completed(futs):
            name, info = fut.result()
            results[name] = info
            print(
                f"  [OK] {name}: {info['bytes']/1024:.1f} KiB | {info['tris']} tris | "
                f"ext={info['extent_xyz_m']}m | y_min={info['y_min']}m | tangents={info['has_tangents']} | {info['wall_s']}s"
            )

    manifest = {
        "milestone": "M81",
        "wall_s": round(time.perf_counter() - t_start, 2),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    print(f"[m81_bakery] ALL 3 GLBs baked in {manifest['wall_s']}s -> {MANIFEST_PATH}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
