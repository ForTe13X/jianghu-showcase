#!/usr/bin/env python3
"""
M82 Parallel Blender 5.3.0 Living Song Festival Spectacles GLB Bakery
for 行者江湖 (Jianghu).

Bakes 3 museum-grade sculpted PBR GLBs (`rust/assets/models/m82_song_festivals/`):
  1. m82_song_river_lotus_lantern.glb  — Buoyant carved wooden Song lotus river lantern w/ warm flame core (dia ~ 0.68 m, y_min = 0.0 m)
  2. m82_festival_lantern_boat.glb     — Painted Song festival pleasure skiff `画舫灯船` w/ 6 palace lanterns (L ~ 5.40 m, y_min = 0.0 m)
  3. m82_diancha_tea_contest_stall.glb — Song `茶百戏` Tea-Contest pavilion counter w/ Jianzhan tea bowls & banner (H ~ 3.20 m, y_min = 0.0 m)

Brings AR7 real-world metric scale parity to the milestone 50 / 50 verified specs!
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
MODELS_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m82_song_festivals"
BLENDER_EXE = Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe")
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m82_song_festivals_tex_cache")
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m82_song_festivals_manifest.json"

MAX_BYTES_PER_GLB = 1_900 * 1024
MAX_TRIS_PER_GLB = 28_000

ASSET_SPECS: list[tuple[str, Path]] = [
    ("m82_song_river_lotus_lantern", MODELS_DIR / "m82_song_river_lotus_lantern.glb"),
    ("m82_festival_lantern_boat", MODELS_DIR / "m82_festival_lantern_boat.glb"),
    ("m82_diancha_tea_contest_stall", MODELS_DIR / "m82_diancha_tea_contest_stall.glb"),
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

    # 1. Translucent Song Rice-Paper Rose-Amber Lotus Lantern Petal
    rib = 0.5 + 0.5 * np.sin(xx * 24.0 * math.tau)
    grad = np.clip(yy, 0.0, 1.0)
    h_lp = np.clip(0.35 + 0.35 * rib + 0.20 * np.sin(grad * math.pi), 0.0, 1.0)
    r_l = np.full_like(grad, 0.98, dtype=np.float32)
    g_l = 0.84 - 0.34 * grad + 0.04 * rib
    b_l = 0.58 - 0.16 * grad + 0.04 * rib
    save_pair("song_lotus_lantern_paper", np.stack([r_l, g_l, b_l], axis=-1), h_lp, 3.0)

    # 2. Painted Northern Song Lacquered Boat Timber (warm vermilion-chestnut planks + gold border)
    plank = 0.5 + 0.5 * np.sin(yy * 20.0 * math.tau)
    grain = 0.5 + 0.5 * np.sin((xx * 6.0 + 0.25 * np.sin(yy * 14.0 * math.tau)) * math.tau)
    h_wd = np.clip(0.35 + 0.30 * plank + 0.25 * grain, 0.0, 1.0)
    r_w = 0.44 + 0.16 * grain + 0.06 * plank
    g_w = 0.18 + 0.08 * grain + 0.04 * plank
    b_w = 0.10 + 0.05 * grain
    save_pair("song_lacquer_boat_wood", np.stack([r_w, g_w, b_w], axis=-1), h_wd, 4.6)

    # 3. Woven Song Bamboo & Indigo-Gold Tea-Contest Canopy (`茶百戏`)
    weave = 0.5 + 0.5 * np.sin(xx * 42.0 * math.tau) * np.cos(yy * 42.0 * math.tau)
    stripe = (np.sin(xx * 8.0 * math.tau) > 0.65).astype(np.float32)
    h_tc = np.clip(0.35 + 0.35 * weave + 0.22 * stripe, 0.0, 1.0)
    r_t = 0.20 + 0.46 * stripe + 0.06 * weave
    g_t = 0.34 + 0.36 * stripe + 0.06 * weave
    b_t = 0.46 - 0.12 * stripe + 0.06 * weave
    save_pair("diancha_tea_canopy", np.stack([r_t, g_t, b_t], axis=-1), h_tc, 3.6)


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
    base_color=(0.8, 0.8, 0.8, 1.0),
    metallic=0.08,
    roughness=0.52,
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
            nmap.inputs["Strength"].default_value = 0.85
            nt.links.new(mp.outputs["Vector"], t_nrm.inputs["Vector"])
            nt.links.new(t_nrm.outputs["Color"], nmap.inputs["Color"])
            nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])
    return mat


def finalize_mesh(bm, name: str, mats: list):
    bmesh.ops.triangulate(bm, faces=bm.faces)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    uv_layer = bm.loops.layers.uv.verify()
    for f in bm.faces:
        for lp in f.loops:
            v = lp.vert.co
            u = math.atan2(v.y, v.x) / math.tau + 0.5
            w = v.z * 0.45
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


def add_box(bm, center: Vector, half_ext: Vector, mat_idx: int):
    mat = Matrix.Translation(center) @ Matrix.Diagonal((half_ext.x * 2, half_ext.y * 2, half_ext.z * 2, 1.0))
    ret = bmesh.ops.create_cube(bm, size=1.0, matrix=mat)
    for v in ret["verts"]:
        for f in v.link_faces:
            f.material_index = mat_idx


def build_song_river_lotus_lantern():
    """
    M82 Carved Northern Song Floating River Lotus Lantern (`西湖放河灯`):
    Buoyant hexagonal cedar float base + 12 outer/inner sculpted glowing rice-paper lotus petals
    + warm golden candle flame core. Diameter ~ 0.68 m, Height ~ 0.36 m, y_min = 0.0 m.
    """
    mat_wood = make_pbr_mat("M82_LanternBaseWood", tex_stem="song_lacquer_boat_wood", roughness=0.62)
    mat_petal = make_pbr_mat(
        "M82_LanternPetalPaper",
        tex_stem="song_lotus_lantern_paper",
        base_color=(1.0, 0.72, 0.56, 1.0),
        roughness=0.42,
        emission=(1.0, 0.56, 0.22, 1.0),
        emission_strength=1.45,
    )
    mat_flame = make_pbr_mat(
        "M82_LanternCandleCore",
        base_color=(1.0, 0.92, 0.56, 1.0),
        roughness=0.20,
        emission=(1.0, 0.78, 0.28, 1.0),
        emission_strength=4.2,
    )

    bm = bmesh.new()

    # 1. Buoyant Hexagonal Cedar Float Dish (Z = 0.0..0.055 m, dia 0.62 m)
    base_rings = []
    for (zz, rr) in ((0.00, 0.28), (0.04, 0.31), (0.055, 0.25)):
        base_rings.append([
            Vector((rr * math.cos(j * math.tau / 12), rr * math.sin(j * math.tau / 12), zz))
            for j in range(12)
        ])
    add_loft_tube(bm, base_rings, mat_idx=0, close_u=True, cap_ends=True)

    # 2. 12 Curved Sculpted Rice-Paper Lotus Petals (2 tiers: 6 outer wide + 6 inner cupped)
    def add_petal(az: float, br: float, length: float, width: float, tilt: float):
        c, s = math.cos(az), math.sin(az)
        dr = Vector((c, s, 0.0))
        dt = Vector((-s, c, 0.0))
        orig = dr * br + Vector((0.0, 0.0, 0.045))
        rings = []
        for k in range(5):
            t = k / 4.0
            ang = tilt + 0.22 * (t * t)
            r_o = length * t * math.sin(ang)
            z_o = length * t * math.cos(ang)
            w_l = width * math.sin(math.pow(t, 0.7) * math.pi) if k > 0 else width * 0.28
            if k == 4:
                w_l = 0.01
            ctr = orig + dr * r_o + Vector((0.0, 0.0, z_o))
            out_n = Vector((c * math.cos(ang), s * math.cos(ang), -math.sin(ang)))
            rings.append([
                ctr + dt * w_l - out_n * 0.014,
                ctr + out_n * 0.012,
                ctr - dt * w_l - out_n * 0.014,
                ctr - out_n * 0.012,
            ])
        add_loft_tube(bm, rings, mat_idx=1, close_u=True, cap_ends=True)

    for k in range(6):
        add_petal(k * math.tau / 6.0, 0.14, 0.28, 0.11, 0.82)
        add_petal((k + 0.5) * math.tau / 6.0, 0.10, 0.26, 0.095, 0.44)

    # 3. Warm Glowing Candle Core (Z = 0.05..0.28 m)
    core_rings = [
        [Vector((rr * math.cos(j * math.tau / 8), rr * math.sin(j * math.tau / 8), zz)) for j in range(8)]
        for (zz, rr) in ((0.05, 0.055), (0.14, 0.068), (0.24, 0.036), (0.29, 0.008))
    ]
    add_loft_tube(bm, core_rings, mat_idx=2, close_u=True, cap_ends=True)

    finalize_mesh(bm, "M82_SongRiverLotusLantern", [mat_wood, mat_petal, mat_flame])


def build_festival_lantern_boat():
    """
    M82 Painted Northern Song Festival Lantern Pleasure Skiff (`西湖画舫灯船`):
    Curved lacquered timber hull (L = 5.40 m along +Y Blender -> -Z Bevy!), upturned gilded prow,
    arched dark-tile bamboo awning canopy, 4 vermilion pillars, and 6 glowing palace lanterns!
    y_min = 0.0 m.
    """
    mat_hull = make_pbr_mat("M82_BoatLacquerHull", tex_stem="song_lacquer_boat_wood", roughness=0.46, uv_scale=(2.0, 2.0))
    mat_canopy = make_pbr_mat("M82_BoatCanopy", tex_stem="diancha_tea_canopy", roughness=0.64)
    mat_gold = make_pbr_mat("M82_BoatGoldTrim", base_color=(0.94, 0.74, 0.24, 1.0), metallic=0.88, roughness=0.24)
    mat_lantern = make_pbr_mat(
        "M82_BoatPalaceLantern",
        tex_stem="song_lotus_lantern_paper",
        base_color=(1.0, 0.56, 0.18, 1.0),
        roughness=0.32,
        emission=(1.0, 0.52, 0.14, 1.0),
        emission_strength=2.8,
    )

    bm = bmesh.new()

    # 1. Sculpted Upturned Song Skiff Hull (Y = -2.70..+2.70 m, length 5.40 m, beam 1.76 m)
    stations = [
        (-2.70, 0.12, 0.72, 0.42),
        (-2.15, 0.56, 0.56, 0.12),
        (-1.30, 0.84, 0.52, 0.00),
        ( 0.00, 0.88, 0.50, 0.00),
        ( 1.30, 0.84, 0.52, 0.00),
        ( 2.15, 0.54, 0.60, 0.14),
        ( 2.70, 0.10, 0.84, 0.48),
    ]
    hull_rings = []
    for (yy, wx, z_top, z_bot) in stations:
        hull_rings.append([
            Vector((-wx, yy, z_top)),
            Vector((-wx * 0.72, yy, z_bot)),
            Vector(( wx * 0.72, yy, z_bot)),
            Vector(( wx, yy, z_top)),
            Vector(( wx * 0.84, yy, z_top - 0.10)),
            Vector((-wx * 0.84, yy, z_top - 0.10)),
        ])
    add_loft_tube(bm, hull_rings, mat_idx=0, close_u=True, cap_ends=True)

    # Deck planking floor
    add_box(bm, Vector((0.0, 0.0, 0.36)), Vector((0.68, 1.75, 0.04)), mat_idx=0)

    # 2. 4 Vermilion Pavilion Pillars + Arched Song Bamboo Awning Roof (Y = -1.35..+1.35 m, Z = 1.68..2.12 m)
    for sx in (-0.66, 0.66):
        for sy in (-1.12, 1.12):
            p_rings = [
                [Vector((sx + 0.045 * math.cos(j * math.tau / 8), sy + 0.045 * math.sin(j * math.tau / 8), zz)) for j in range(8)]
                for zz in (0.38, 1.72)
            ]
            add_loft_tube(bm, p_rings, mat_idx=0, close_u=True, cap_ends=True)

    roof_rings = []
    for yy in (-1.45, -0.75, 0.0, 0.75, 1.45):
        arc = []
        for k in range(9):
            u = k / 8.0
            ang = (u - 0.5) * math.pi * 0.88
            px = 0.96 * math.sin(ang)
            pz = 1.66 + 0.46 * math.cos(ang)
            arc.append(Vector((px, yy, pz)))
        for k in reversed(range(9)):
            u = k / 8.0
            ang = (u - 0.5) * math.pi * 0.88
            px = 0.92 * math.sin(ang)
            pz = 1.59 + 0.44 * math.cos(ang)
            arc.append(Vector((px, yy, pz)))
        roof_rings.append(arc)
    add_loft_tube(bm, roof_rings, mat_idx=1, close_u=True, cap_ends=True)

    # 3. 6 Glowing Crimson-Gold Palace Lanterns hanging along eaves + prow & stern posts!
    lantern_locs = [
        Vector((-0.86, -1.05, 1.42)),
        Vector(( 0.86, -1.05, 1.42)),
        Vector((-0.86,  1.05, 1.42)),
        Vector(( 0.86,  1.05, 1.42)),
        Vector(( 0.00,  2.42, 1.28)),
        Vector(( 0.00, -2.42, 1.18)),
    ]
    for lp in lantern_locs:
        l_rings = [
            [lp + Vector((rr * math.cos(j * math.tau / 10), rr * math.sin(j * math.tau / 10), dz)) for j in range(10)]
            for (dz, rr) in ((-0.18, 0.05), (-0.09, 0.14), (0.09, 0.14), (0.18, 0.05))
        ]
        add_loft_tube(bm, l_rings, mat_idx=3, close_u=True, cap_ends=True)
        # Gilded bronze lantern caps
        add_box(bm, lp + Vector((0.0, 0.0, 0.19)), Vector((0.07, 0.07, 0.025)), mat_idx=2)
        add_box(bm, lp + Vector((0.0, 0.0, -0.19)), Vector((0.06, 0.06, 0.025)), mat_idx=2)

    finalize_mesh(bm, "M82_FestivalLanternBoat", [mat_hull, mat_canopy, mat_gold, mat_lantern])


def build_diancha_tea_contest_stall():
    """
    M82 Northern Song `茶百戏 · 斗茶盛会` Ceremonial Tea-Contest Stall:
    Carved redwood tea counter (`茶案`), 4 lacquered pavilion posts, sloping indigo-gold awning canopy,
    3 black-glazed *Jianzhan* (`建盏`) tenmoku bowls filled with frothy white *Diancha* tea foam,
    gilded bronze boiling ewer, and twin hanging festival lanterns! Height ~ 3.20 m, y_min = 0.0 m.
    """
    mat_wood = make_pbr_mat("M82_TeaStallWood", tex_stem="song_lacquer_boat_wood", roughness=0.48)
    mat_canopy = make_pbr_mat("M82_TeaStallCanopy", tex_stem="diancha_tea_canopy", roughness=0.66)
    mat_jianzhan = make_pbr_mat("M82_JianzhanBowl", base_color=(0.08, 0.07, 0.09, 1.0), metallic=0.25, roughness=0.14)
    mat_foam = make_pbr_mat("M82_DianchaFoam", base_color=(0.94, 0.96, 0.90, 1.0), roughness=0.38)
    mat_gold = make_pbr_mat("M82_TeaBronzeEwer", base_color=(0.92, 0.72, 0.24, 1.0), metallic=0.90, roughness=0.22)
    mat_lantern = make_pbr_mat(
        "M82_TeaLanternGlow",
        tex_stem="song_lotus_lantern_paper",
        base_color=(1.0, 0.62, 0.22, 1.0),
        emission=(1.0, 0.56, 0.16, 1.0),
        emission_strength=2.5,
    )

    bm = bmesh.new()

    # 1. Carved Redwood Tea-Contest Counter (`斗茶长案`, W = 2.60 m, D = 0.92 m, H = 0.92 m)
    add_box(bm, Vector((0.0, 0.0, 0.44)), Vector((1.24, 0.42, 0.44)), mat_idx=0)
    add_box(bm, Vector((0.0, 0.0, 0.91)), Vector((1.34, 0.50, 0.045)), mat_idx=0)

    # 2. 4 Tall Pavilion Corner Posts (Z = 0.0..2.75 m) + Pitched Indigo-Gold Song Awning Roof (to Z = 3.20 m)
    for sx in (-1.28, 1.28):
        for sy in (-0.52, 0.52):
            add_box(bm, Vector((sx, sy, 1.38)), Vector((0.065, 0.065, 1.38)), mat_idx=0)
    # Sloped gable roof planks (front + back eaves)
    roof_pts_front = [
        Vector((-1.55, -0.82, 2.58)), Vector((1.55, -0.82, 2.58)),
        Vector((1.55,  0.00, 3.20)), Vector((-1.55,  0.00, 3.20)),
    ]
    roof_pts_back = [
        Vector((-1.55,  0.00, 3.20)), Vector((1.55,  0.00, 3.20)),
        Vector((1.55,  0.82, 2.58)), Vector((-1.55,  0.82, 2.58)),
    ]
    for quad in (roof_pts_front, roof_pts_back):
        r0 = quad
        r1 = [p - Vector((0.0, 0.0, 0.08)) for p in quad]
        add_loft_tube(bm, [r0, r1], mat_idx=1, close_u=True, cap_ends=True)

    # 3. 3 Black-Glazed *Jianzhan* (`建盏`) Tenmoku Tea Bowls w/ White *Diancha* Foam on Countertop!
    for bx in (-0.72, 0.0, 0.72):
        b_rings = [
            [Vector((bx + rr * math.cos(j * math.tau / 12), 0.08 + rr * math.sin(j * math.tau / 12), zz)) for j in range(12)]
            for (zz, rr) in ((0.955, 0.055), (1.01, 0.105), (1.08, 0.135))
        ]
        add_loft_tube(bm, b_rings, mat_idx=2, close_u=True, cap_ends=True)
        # Creamy whipped white tea foam dome (`汤花咬盏`)
        f_rings = [
            [Vector((bx + rr * math.cos(j * math.tau / 10), 0.08 + rr * math.sin(j * math.tau / 10), zz)) for j in range(10)]
            for (zz, rr) in ((1.06, 0.118), (1.09, 0.082), (1.105, 0.02))
        ]
        add_loft_tube(bm, f_rings, mat_idx=3, close_u=True, cap_ends=True)

    # 4. Gilded Bronze Song Hot-Water Ewer (`汤瓶`) on counter right
    e_rings = [
        [Vector((1.05 + rr * math.cos(j * math.tau / 12), -0.10 + rr * math.sin(j * math.tau / 12), zz)) for j in range(12)]
        for (zz, rr) in ((0.955, 0.08), (1.10, 0.125), (1.24, 0.065), (1.36, 0.052), (1.40, 0.072))
    ]
    add_loft_tube(bm, e_rings, mat_idx=4, close_u=True, cap_ends=True)

    # 5. Twin Hanging Festival Lanterns under Front Eaves
    for lx in (-1.38, 1.38):
        lp = Vector((lx, -0.74, 2.24))
        l_rings = [
            [lp + Vector((rr * math.cos(j * math.tau / 10), rr * math.sin(j * math.tau / 10), dz)) for j in range(10)]
            for (dz, rr) in ((-0.20, 0.06), (-0.10, 0.16), (0.10, 0.16), (0.20, 0.06))
        ]
        add_loft_tube(bm, l_rings, mat_idx=5, close_u=True, cap_ends=True)

    finalize_mesh(bm, "M82_DianchaTeaContestStall", [mat_wood, mat_canopy, mat_jianzhan, mat_foam, mat_gold, mat_lantern])


clear_scene()
if asset_name == "m82_song_river_lotus_lantern":
    build_song_river_lotus_lantern()
elif asset_name == "m82_festival_lantern_boat":
    build_festival_lantern_boat()
elif asset_name == "m82_diancha_tea_contest_stall":
    build_diancha_tea_contest_stall()
else:
    raise RuntimeError(f"Unknown M82 asset: {asset_name}")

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
print(f"[m82_bakery] exported {asset_name} -> {out_path}")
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
    worker_py = TEX_CACHE_DIR / "m82_worker.py"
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
        "milestone": "M82",
        "wall_s": round(time.perf_counter() - t_start, 2),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    print(f"[m82_bakery] ALL 3 GLBs baked in {manifest['wall_s']}s -> {MANIFEST_PATH}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
