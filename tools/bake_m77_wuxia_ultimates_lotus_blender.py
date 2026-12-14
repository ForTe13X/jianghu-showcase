#!/usr/bin/env python3
"""
M77 Parallel Blender 5.3.0 Wuxia Ultimates & Song Floating Lotus GLB Bakery
for 行者江湖 (Jianghu).

Bakes 3 museum-grade sculpted PBR GLBs (`rust/assets/models/m77_wuxia_lotus/`):
  1. m77_tianxia_earth_dragon.glb   — Fierce emerald-gold Earth-Breaching Spirit Dragon (`丐帮·天下无狗`, L ~ 3.35 m)
  2. m77_beidou_mythic_guardian.glb — Towering Astral Star-Qilin / White-Tiger Guardian + Big Dipper Halo (`武当·北斗神兽天象阵`, span ~ 5.10 m)
  3. m77_floating_lotus_bloom.glb   — Multi-petal 24-petal Northern Song Lotus Blossom & Notched Veined Lily Pads (`并蒂红莲`, dia ~ 0.92 m)

Coordinate convention:
  - `m77_tianxia_earth_dragon`: faces +Y in Blender -> -Z forward in Bevy (matches `tf.look_at(p_next, Vec3::Y)`!)
  - `m77_beidou_mythic_guardian`: faces +X in Blender -> +X in Bevy (matches `MythicAscend` heroic 3/4 yaw!)
  - `m77_floating_lotus_bloom`: `y_min = 0.0` in Bevy Y-up (floats flush on pond water surface!)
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
MODELS_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m77_wuxia_lotus"
BLENDER_EXE = Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe")
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m77_wuxia_lotus_tex_cache")
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m77_wuxia_lotus_manifest.json"

MAX_BYTES_PER_GLB = 1_900 * 1024
MAX_TRIS_PER_GLB = 28_000

ASSET_SPECS: list[tuple[str, Path]] = [
    ("m77_tianxia_earth_dragon", MODELS_DIR / "m77_tianxia_earth_dragon.glb"),
    ("m77_beidou_mythic_guardian", MODELS_DIR / "m77_beidou_mythic_guardian.glb"),
    ("m77_floating_lotus_bloom", MODELS_DIR / "m77_floating_lotus_bloom.glb"),
]


def generate_pbr_kit() -> None:
    """Pre-bakes 512px PBR albedo + 256px Scharr normal maps for earth dragon, astral guardian, and lotus."""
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

    # 1. Tianxia Wugou Earth-Breaching Emerald-Gold Spirit Dragon Scales (deep viridian + molten gold cracks)
    cols, rows = 14.0, 24.0
    sy = yy * rows
    sx = xx * cols + 0.5 * (np.floor(sy) % 2.0)
    fx = sx - np.floor(sx) - 0.5
    fy = sy - np.floor(sy)
    rad = np.sqrt((fx * 1.12) ** 2 + ((fy - 0.16) * 0.92) ** 2)
    dome = np.clip(1.0 - rad * 1.42, 0.0, 1.0) ** 0.72
    molten_seam = np.exp(-((rad - 0.59) / 0.075) ** 2)
    h_earth = np.clip(0.20 + 0.68 * dome + 0.14 * molten_seam, 0.0, 1.0)
    r_e = 0.06 + 0.16 * dome + 0.86 * molten_seam
    g_e = 0.36 + 0.44 * dome + 0.56 * molten_seam
    b_e = 0.22 + 0.24 * dome + 0.06 * molten_seam
    save_pair("tianxia_dragon_scales", np.stack([r_e, g_e, b_e], axis=-1), h_earth, 5.4)

    # 2. Beidou Astral Star-Nebula Fur/Armor (celestial sapphire-indigo + silver-cyan starlight streaks)
    streak = 0.5 + 0.5 * np.sin((xx * 18.0 + 0.35 * np.sin(yy * 10.0 * math.tau)) * math.tau)
    nebula = 0.5 + 0.5 * np.cos((xx * 5.0 - yy * 7.0) * math.tau) * np.sin((xx * 3.0 + yy * 4.0) * math.tau)
    h_star = np.clip(0.35 + 0.40 * streak + 0.20 * nebula, 0.0, 1.0)
    r_s = 0.10 + 0.16 * nebula + 0.24 * (streak ** 3)
    g_s = 0.30 + 0.32 * nebula + 0.40 * (streak ** 2)
    b_s = 0.72 + 0.24 * nebula + 0.18 * streak
    save_pair("beidou_astral_fur", np.stack([r_s, g_s, b_s], axis=-1), h_star, 3.6)

    # 3. Song Multi-Petal Lotus Blossom (delicate creamy ivory base fading to vibrant rose-crimson tip!)
    vein = 0.5 + 0.5 * np.sin(xx * 26.0 * math.tau)
    grad = np.clip(yy, 0.0, 1.0)
    h_petal = np.clip(0.42 + 0.32 * vein + 0.18 * np.sin(grad * math.pi), 0.0, 1.0)
    r_p = 0.96 - 0.04 * grad + 0.03 * vein
    g_p = 0.92 * (1.0 - 0.62 * (grad ** 1.35)) + 0.04 * vein
    b_p = 0.84 * (1.0 - 0.42 * (grad ** 1.25)) + 0.05 * vein
    save_pair("lotus_petal", np.stack([r_p, g_p, b_p], axis=-1), h_petal, 2.6)

    # 4. Veined Emerald Floating Lily Pad (radial leaf veins from center + subtle dark olive rim)
    dx = xx - 0.5
    dy = yy - 0.5
    r_pad = np.sqrt(dx * dx + dy * dy) * 2.0
    ang = np.arctan2(dy, dx)
    radial_veins = np.exp(-((np.sin(ang * 11.0)) ** 2) * 18.0) * np.clip(1.0 - r_pad * 0.75, 0.0, 1.0)
    sub_veins = 0.5 + 0.5 * np.sin(r_pad * 24.0 + np.sin(ang * 22.0) * 0.8)
    h_pad = np.clip(0.35 + 0.42 * radial_veins + 0.14 * sub_veins, 0.0, 1.0)
    r_l = 0.14 + 0.12 * radial_veins + 0.05 * (1.0 - np.clip(r_pad, 0.0, 1.0))
    g_l = 0.34 + 0.20 * radial_veins + 0.08 * sub_veins - 0.06 * np.clip(r_pad - 0.75, 0.0, 1.0)
    b_l = 0.14 + 0.06 * radial_veins
    save_pair("lotus_leaf", np.stack([r_l, g_l, b_l], axis=-1), h_pad, 3.8)


WORKER_SCRIPT = r'''
import math
import sys
from pathlib import Path

import bpy
import bmesh
from mathutils import Vector

argv = sys.argv
idx = argv.index("--") + 1
asset_name = argv[idx]
out_path = Path(argv[idx + 1])
tex_dir = Path(argv[idx + 2])


def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def make_pbr_mat(
    name: str,
    tex_key: str | None = None,
    base_color=(0.8, 0.8, 0.8, 1.0),
    metallic: float = 0.0,
    roughness: float = 0.45,
    emissive=(0.0, 0.0, 0.0),
    emissive_strength: float = 0.0,
    double_sided: bool = False,
):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    mat.use_backface_culling = not double_sided
    nt = mat.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = base_color
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    if emissive_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = (emissive[0], emissive[1], emissive[2], 1.0)
        bsdf.inputs["Emission Strength"].default_value = emissive_strength
    if tex_key:
        alb_p = tex_dir / f"{tex_key}_albedo.png"
        nrm_p = tex_dir / f"{tex_key}_normal.png"
        if alb_p.exists():
            img = bpy.data.images.load(str(alb_p))
            img.pack()
            tex = nt.nodes.new("ShaderNodeTexImage")
            tex.image = img
            nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
        if nrm_p.exists():
            img_n = bpy.data.images.load(str(nrm_p))
            img_n.colorspace_settings.name = "Non-Color"
            img_n.pack()
            tex_n = nt.nodes.new("ShaderNodeTexImage")
            tex_n.image = img_n
            nmap = nt.nodes.new("ShaderNodeNormalMap")
            nmap.inputs["Strength"].default_value = 0.9
            nt.links.new(tex_n.outputs["Color"], nmap.inputs["Color"])
            nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])
    return mat


def add_tube(
    bm: bmesh.types.BMesh,
    pts: list[Vector],
    radii: list[tuple[float, float]],
    sides: int = 12,
    mat_idx: int = 0,
    cap_start: bool = True,
    cap_end: bool = True,
    u_scale: float = 1.0,
    v_scale: float = 1.0,
):
    uv_layer = bm.loops.layers.uv.verify()
    rings = []
    n_pts = len(pts)
    for i, p in enumerate(pts):
        if i == 0:
            tang = (pts[1] - pts[0]).normalized()
        elif i == n_pts - 1:
            tang = (pts[-1] - pts[-2]).normalized()
        else:
            tang = (pts[i + 1] - pts[i - 1]).normalized()
        up_ref = Vector((0.0, 0.0, 1.0)) if abs(tang.z) < 0.92 else Vector((1.0, 0.0, 0.0))
        right = tang.cross(up_ref).normalized()
        up = right.cross(tang).normalized()
        rx, rz = radii[i]
        ring = []
        for s in range(sides):
            ang = (s / sides) * math.tau
            off = right * (math.cos(ang) * rx) + up * (math.sin(ang) * rz)
            ring.append(bm.verts.new(p + off))
        rings.append(ring)

    for i in range(n_pts - 1):
        v0 = (i / max(n_pts - 1, 1)) * v_scale
        v1 = ((i + 1) / max(n_pts - 1, 1)) * v_scale
        for s in range(sides):
            sn = (s + 1) % sides
            u0 = (s / sides) * u_scale
            u1 = ((s + 1) / sides) * u_scale
            f = bm.faces.new((rings[i][s], rings[i][sn], rings[i + 1][sn], rings[i + 1][s]))
            f.material_index = mat_idx
            f.smooth = True
            for lp, uv in zip(f.loops, [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]):
                lp[uv_layer].uv = uv

    if cap_start:
        c0 = bm.verts.new(pts[0])
        for s in range(sides):
            sn = (s + 1) % sides
            f = bm.faces.new((c0, rings[0][sn], rings[0][s]))
            f.material_index = mat_idx
            f.smooth = True
            for lp in f.loops:
                lp[uv_layer].uv = (0.5, 0.0)
    if cap_end:
        c1 = bm.verts.new(pts[-1])
        for s in range(sides):
            sn = (s + 1) % sides
            f = bm.faces.new((c1, rings[-1][s], rings[-1][sn]))
            f.material_index = mat_idx
            f.smooth = True
            for lp in f.loops:
                lp[uv_layer].uv = (0.5, 1.0)


def add_icosphere(bm: bmesh.types.BMesh, center: Vector, radius: float, mat_idx: int, subdiv: int = 2):
    uv_layer = bm.loops.layers.uv.verify()
    res = bmesh.ops.create_icosphere(bm, subdivisions=subdiv, radius=radius)
    for v in res["verts"]:
        v.co += center
    vset = set(res["verts"])
    for f in bm.faces:
        if all(v in vset for v in f.verts):
            f.material_index = mat_idx
            f.smooth = True
            for lp in f.loops:
                d = (lp.vert.co - center).normalized()
                lp[uv_layer].uv = (0.5 + math.atan2(d.y, d.x) / math.tau, 0.5 + d.z * 0.5)


def finalize_mesh(bm: bmesh.types.BMesh, name: str, mats: list):
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    for m in mats:
        obj.data.materials.append(m)
    return obj


# ==============================================================================
# 1. `丐帮 · 天下无狗` Fierce Earth-Breaching Emerald-Gold Spirit Dragon
#    Faces +Y in Blender (-> -Z forward in Bevy `look_at`), L ~ 3.35 m!
# ==============================================================================
def build_tianxia_earth_dragon():
    mat_scales = make_pbr_mat(
        "TianxiaEmeraldScales",
        tex_key="tianxia_dragon_scales",
        metallic=0.32,
        roughness=0.25,
        emissive=(0.14, 0.92, 0.48),
        emissive_strength=0.95,
    )
    mat_gold = make_pbr_mat(
        "TianxiaMoltenGold",
        base_color=(1.0, 0.80, 0.22, 1.0),
        metallic=0.86,
        roughness=0.20,
        emissive=(1.0, 0.68, 0.14),
        emissive_strength=1.55,
        double_sided=True,
    )
    mat_core = make_pbr_mat(
        "TianxiaJadeFlame",
        base_color=(0.45, 1.0, 0.72, 1.0),
        metallic=0.05,
        roughness=0.14,
        emissive=(0.35, 1.0, 0.62),
        emissive_strength=2.8,
        double_sided=True,
    )

    bm = bmesh.new()
    n_spine = 34
    spine_pts = []
    spine_rad = []
    for i in range(n_spine):
        t = i / (n_spine - 1)  # 0 = whip tail, 1 = muscular neck crest
        y = -1.75 + t * 2.75
        x = 0.28 * math.sin(t * math.pi * 2.25) * (0.45 + 0.55 * math.sin(t * math.pi))
        z = 0.22 * math.sin(t * math.pi * 1.9 + 0.35) * (0.35 + 0.65 * t)
        spine_pts.append(Vector((x, y, z)))
        r = 0.040 + 0.165 * (math.sin(t * math.pi * 0.86 + 0.14) ** 0.72)
        spine_rad.append((r * 0.96, r * 1.12))

    add_tube(bm, spine_pts, spine_rad, sides=14, mat_idx=0, u_scale=2.2, v_scale=7.5)

    # Molten-gold armored ventral belly plates
    belly_pts = [p + Vector((0.0, 0.0, -r[1] * 0.55)) for p, r in zip(spine_pts[4:-1], spine_rad[4:-1])]
    belly_rad = [(r[0] * 0.78, r[1] * 0.50) for r in spine_rad[4:-1]]
    add_tube(bm, belly_pts, belly_rad, sides=10, mat_idx=1)

    # 22 razor dorsal ridge blades erupting along spine
    for i in range(3, n_spine - 1):
        t = i / (n_spine - 1)
        p = spine_pts[i]
        _, rz = spine_rad[i]
        h = (0.14 + 0.20 * math.sin(t * math.pi)) * (1.12 if i % 2 == 1 else 0.82)
        add_tube(
            bm,
            [
                p + Vector((0.0, 0.04, rz * 0.72)),
                p + Vector((0.0, -0.04, rz * 0.90 + h * 0.55)),
                p + Vector((0.0, -0.14, rz * 0.85 + h)),
            ],
            [(0.032, 0.042), (0.020, 0.028), (0.005, 0.006)],
            sides=6,
            mat_idx=1,
            cap_start=False,
        )

    # Roaring fierce Earth-Breaching Dragon Head (y: +1.00 -> +1.58)
    nt = spine_pts[-1]
    head_pts = [
        nt + Vector((0.0, -0.02, 0.02)),
        nt + Vector((0.0, 0.14, 0.08)),
        nt + Vector((0.0, 0.32, 0.07)),
        nt + Vector((0.0, 0.48, 0.03)),
        nt + Vector((0.0, 0.58, 0.06)),
    ]
    add_tube(bm, head_pts, [(0.15, 0.16), (0.19, 0.18), (0.15, 0.13), (0.11, 0.09), (0.07, 0.06)], sides=12, mat_idx=0)
    # Wide roaring lower jaw
    add_tube(
        bm,
        [nt + Vector((0.0, 0.10, -0.07)), nt + Vector((0.0, 0.30, -0.18)), nt + Vector((0.0, 0.48, -0.17))],
        [(0.12, 0.055), (0.095, 0.042), (0.058, 0.028)],
        sides=10,
        mat_idx=1,
    )
    # Incandescent qi pearl inside roaring maw!
    add_icosphere(bm, nt + Vector((0.0, 0.34, -0.05)), 0.075, mat_idx=2, subdiv=2)

    for side in (-1.0, 1.0):
        # Twin ferocious antlers
        hm = [
            nt + Vector((side * 0.10, 0.12, 0.17)),
            nt + Vector((side * 0.22, -0.06, 0.36)),
            nt + Vector((side * 0.34, -0.32, 0.52)),
            nt + Vector((side * 0.42, -0.56, 0.62)),
        ]
        add_tube(bm, hm, [(0.042, 0.042), (0.030, 0.030), (0.020, 0.020), (0.006, 0.006)], sides=8, mat_idx=1)
        add_tube(
            bm,
            [hm[1], hm[1] + Vector((side * 0.10, 0.04, 0.22)), hm[1] + Vector((side * 0.14, -0.06, 0.34))],
            [(0.024, 0.024), (0.014, 0.014), (0.004, 0.004)],
            sides=6,
            mat_idx=1,
        )
        # Blazing amber-jade eyes
        add_icosphere(bm, nt + Vector((side * 0.145, 0.24, 0.115)), 0.042, mat_idx=2, subdiv=1)
        # Sweeping ferocious golden barbels/whiskers
        w_pts = [
            nt + Vector((side * (0.10 + 0.46 * (k / 8.0)), 0.50 - 0.72 * (k / 8.0), -0.02 + 0.14 * math.sin((k / 8.0) * math.pi)))
            for k in range(9)
        ]
        add_tube(bm, w_pts, [(0.020 * (1.0 - 0.78 * k / 8.0), 0.020 * (1.0 - 0.78 * k / 8.0)) for k in range(9)], sides=6, mat_idx=1)
        # Flaming jade collar mane
        for mi in range(3):
            m0 = nt + Vector((side * 0.13, 0.04 - mi * 0.05, 0.10 - mi * 0.08))
            m1 = m0 + Vector((side * 0.20, -0.22, 0.12 - mi * 0.05))
            m2 = m1 + Vector((side * 0.14, -0.24, 0.06))
            add_tube(bm, [m0, m1, m2], [(0.034, 0.028), (0.020, 0.018), (0.005, 0.005)], sides=6, mat_idx=2)

    # 4 Earth-Shredding Muscular Dragon Limbs + 4 Curved Golden Talons each
    for li, si in enumerate((24, 13)):
        anc = spine_pts[si]
        for side in (-1.0, 1.0):
            fwd = 0.20 if li == 0 else -0.08
            p0 = anc + Vector((side * 0.12, 0.0, -0.05))
            p1 = anc + Vector((side * 0.36, fwd - 0.08, -0.18))
            p2 = anc + Vector((side * 0.46, fwd + 0.16, -0.30))
            p3 = anc + Vector((side * 0.52, fwd + 0.30, -0.32))
            add_tube(bm, [p0, p1, p2, p3], [(0.072, 0.072), (0.056, 0.056), (0.044, 0.044), (0.036, 0.036)], sides=8, mat_idx=0)
            for cl in (-1.2, -0.4, 0.4, 1.2):
                c1 = p3 + Vector((side * 0.06 + cl * 0.036, 0.10, -0.04))
                c2 = c1 + Vector((cl * 0.024, 0.06, -0.07))
                add_tube(bm, [p3, c1, c2], [(0.016, 0.016), (0.010, 0.010), (0.003, 0.003)], sides=5, mat_idx=1)

    # Fiery 7-plume tail fan
    tt = spine_pts[0]
    for pi in range(-3, 4):
        sp = pi * 0.075
        add_tube(
            bm,
            [tt, tt + Vector((sp * 0.7, -0.22, 0.08)), tt + Vector((sp * 1.5, -0.46, 0.16))],
            [(0.032, 0.020), (0.024, 0.014), (0.005, 0.005)],
            sides=6,
            mat_idx=2 if abs(pi) <= 1 else 1,
        )

    finalize_mesh(bm, "M77_TianxiaEarthDragon", [mat_scales, mat_gold, mat_core])


# ==============================================================================
# 2. `武当星宿 · 北斗神兽天象阵` Towering Astral Star-Qilin / White-Tiger Guardian
#    Faces +X in Blender (-> +X in Bevy matching `MythicAscend`), span ~ 5.10 m!
# ==============================================================================
def build_beidou_mythic_guardian():
    mat_astral = make_pbr_mat(
        "BeidouAstralSapphire",
        tex_key="beidou_astral_fur",
        metallic=0.25,
        roughness=0.24,
        emissive=(0.18, 0.56, 1.0),
        emissive_strength=1.15,
        double_sided=True,
    )
    mat_gold = make_pbr_mat(
        "BeidouStarGold",
        base_color=(1.0, 0.86, 0.32, 1.0),
        metallic=0.88,
        roughness=0.18,
        emissive=(1.0, 0.78, 0.24),
        emissive_strength=1.85,
        double_sided=True,
    )
    mat_star = make_pbr_mat(
        "BeidouSevenStars",
        base_color=(0.82, 0.96, 1.0, 1.0),
        metallic=0.10,
        roughness=0.10,
        emissive=(0.75, 0.95, 1.0),
        emissive_strength=3.6,
    )

    bm = bmesh.new()

    # Heroic rearing celestial Qilin / White-Tiger spine (x: -1.75 -> +1.55, rising z: -0.35 -> +1.65)
    spine_pts = [
        Vector((-1.55, 0.0, -0.32)),  # haunches
        Vector((-0.85, 0.0, -0.08)),  # loin
        Vector((-0.10, 0.0, 0.14)),   # ribcage
        Vector((0.62, 0.0, 0.42)),    # broad chest
        Vector((1.05, 0.0, 0.92)),    # powerful arched neck
        Vector((1.38, 0.0, 1.44)),    # cranium
        Vector((1.88, 0.0, 1.48)),    # upper snout
        Vector((2.16, 0.0, 1.42)),    # nose crest
    ]
    spine_rad = [
        (0.46, 0.42),
        (0.42, 0.44),
        (0.54, 0.58),
        (0.60, 0.64),
        (0.36, 0.42),
        (0.38, 0.40),
        (0.24, 0.22),
        (0.14, 0.14),
    ]
    add_tube(bm, spine_pts, spine_rad, sides=14, mat_idx=0, u_scale=2.0, v_scale=4.0)

    # Roaring lower jaw + Imperial `王` forehead crest
    add_tube(
        bm,
        [Vector((1.42, 0.0, 1.18)), Vector((1.82, 0.0, 1.06)), Vector((2.08, 0.0, 1.10))],
        [(0.22, 0.10), (0.18, 0.08), (0.11, 0.05)],
        sides=10,
        mat_idx=1,
    )
    add_tube(
        bm,
        [Vector((1.54, 0.0, 1.76)), Vector((1.62, 0.0, 2.24))],
        [(0.10, 0.10), (0.015, 0.015)],
        sides=8,
        mat_idx=1,
    )

    # Flowing dorsal astral mane flames along neck & back
    for mi in range(7):
        mt = mi / 6.0
        b0 = Vector((1.22 - mt * 1.45, 0.0, 1.64 - mt * 1.25))
        b1 = b0 + Vector((-0.34, 0.0, 0.36 - mt * 0.12))
        b2 = b1 + Vector((-0.38, 0.0, 0.18))
        add_tube(bm, [b0, b1, b2], [(0.085, 0.11), (0.055, 0.075), (0.012, 0.015)], sides=6, mat_idx=1 if mi % 2 == 0 else 2)

    # Sweeping Celestial Cloud-Tail curling heroically up behind haunches
    tail_pts = [
        Vector((-1.55, 0.0, -0.25)),
        Vector((-2.15, 0.0, 0.15)),
        Vector((-2.48, 0.0, 0.85)),
        Vector((-2.25, 0.0, 1.55)),
        Vector((-2.52, 0.0, 2.02)),
    ]
    add_tube(bm, tail_pts, [(0.16, 0.16), (0.14, 0.14), (0.12, 0.12), (0.09, 0.09), (0.03, 0.03)], sides=8, mat_idx=1)

    for side in (-1.0, 1.0):
        # Twin sweeping golden Qilin antlers
        a_pts = [
            Vector((1.35, side * 0.22, 1.74)),
            Vector((1.05, side * 0.42, 2.24)),
            Vector((0.68, side * 0.56, 2.66)),
        ]
        add_tube(bm, a_pts, [(0.075, 0.075), (0.048, 0.048), (0.012, 0.012)], sides=8, mat_idx=1)
        # Blazing starlight eye
        add_icosphere(bm, Vector((1.72, side * 0.26, 1.58)), 0.078, mat_idx=2, subdiv=1)

        # Muscular rearing forelimbs + golden star-claws
        f_pts = [
            Vector((0.72, side * 0.42, 0.15)),
            Vector((1.22, side * 0.56, -0.35)),
            Vector((1.65, side * 0.60, -0.78)),
            Vector((1.95, side * 0.58, -0.82)),
        ]
        add_tube(bm, f_pts, [(0.22, 0.22), (0.17, 0.17), (0.14, 0.14), (0.16, 0.12)], sides=10, mat_idx=0)
        for cl in (-0.8, 0.0, 0.8):
            add_tube(
                bm,
                [f_pts[-1], f_pts[-1] + Vector((0.26, side * 0.04 + cl * 0.08, -0.14))],
                [(0.042, 0.042), (0.008, 0.008)],
                sides=5,
                mat_idx=1,
            )

        # Powerful hind legs
        h_pts = [
            Vector((-1.25, side * 0.38, -0.28)),
            Vector((-1.62, side * 0.46, -0.86)),
            Vector((-1.32, side * 0.48, -1.35)),
        ]
        add_tube(bm, h_pts, [(0.24, 0.24), (0.17, 0.17), (0.13, 0.13)], sides=10, mat_idx=0)

        # Towering Sweeping Feathered Celestial Spirit Wings (`2.5 m` span per wing!)
        for wi in range(6):
            wt = wi / 5.0
            root = Vector((0.42 - wt * 0.72, side * (0.48 + wt * 0.12), 0.65 + wt * 0.14))
            mid = root + Vector((-0.55 - wt * 0.22, side * (0.95 + wt * 0.35), 0.78 - wt * 0.15))
            tip = mid + Vector((-0.78 - wt * 0.18, side * (0.92 + wt * 0.25), 0.62 - wt * 0.24))
            add_tube(
                bm,
                [root, mid, tip],
                [(0.11, 0.042), (0.085, 0.032), (0.015, 0.008)],
                sides=6,
                mat_idx=1 if wi % 2 == 0 else 0,
            )

    # Floating Crown Halo of the Seven Stars of the Big Dipper (`北斗七星`) above the Guardian!
    dipper_stars = [
        Vector((-1.45, -0.45, 2.95)),  # 天枢 Dubhe
        Vector((-0.90, -0.15, 2.75)),  # 天璇 Merak
        Vector((-0.30, 0.15, 2.70)),   # 天玑 Phecda
        Vector((0.28, 0.10, 2.95)),    # 天权 Megrez
        Vector((0.88, -0.08, 3.10)),   # 玉衡 Alioth
        Vector((1.48, -0.32, 3.22)),   # 开阳 Mizar
        Vector((2.05, -0.10, 3.05)),   # 摇光 Alkaid
    ]
    for st in dipper_stars:
        add_icosphere(bm, st, 0.115, mat_idx=2, subdiv=2)
    # Golden starlight constellation links connecting the 7 Big Dipper stars
    for i in range(len(dipper_stars) - 1):
        add_tube(bm, [dipper_stars[i], dipper_stars[i + 1]], [(0.026, 0.026), (0.026, 0.026)], sides=6, mat_idx=1)

    finalize_mesh(bm, "M77_BeidouMythicGuardian", [mat_astral, mat_gold, mat_star])


# ==============================================================================
# 3. Northern Song Multi-Petal Floating Lotus Blossom & Notched Lily Pads (`并蒂红莲`)
#    `z_min = 0.0` in Blender (-> `y_min = 0.0` in Bevy!), dia ~ 0.92 m, H ~ 0.30 m!
# ==============================================================================
def build_floating_lotus_bloom():
    mat_pad = make_pbr_mat(
        "LotusVeinedPad",
        tex_key="lotus_leaf",
        metallic=0.02,
        roughness=0.38,
        double_sided=True,
    )
    mat_petal = make_pbr_mat(
        "LotusBlushPetal",
        tex_key="lotus_petal",
        metallic=0.02,
        roughness=0.36,
        emissive=(0.18, 0.06, 0.08),
        emissive_strength=0.14,
        double_sided=True,
    )
    mat_pod = make_pbr_mat(
        "LotusGoldenHeart",
        base_color=(0.94, 0.78, 0.18, 1.0),
        metallic=0.06,
        roughness=0.44,
        emissive=(0.35, 0.25, 0.04),
        emissive_strength=0.22,
    )
    mat_stem = make_pbr_mat(
        "LotusEmeraldStem",
        base_color=(0.18, 0.38, 0.16, 1.0),
        metallic=0.0,
        roughness=0.52,
    )

    bm = bmesh.new()
    uv_layer = bm.loops.layers.uv.verify()

    def add_notched_lily_pad(cx: float, cy: float, cz: float, radius: float, notch_ang: float):
        """Creates a classic V-notched Song lotus leaf with organic cupped rim & radial UVs."""
        n_ring = 20
        span = math.tau - 0.38  # Classic V-notch cleft
        c_vert = bm.verts.new(Vector((cx, cy, cz + 0.008)))
        mid_verts = []
        out_verts = []
        for i in range(n_ring + 1):
            t = i / n_ring
            a = notch_ang + 0.19 + t * span
            wob = 1.0 + 0.045 * math.sin(t * math.pi * 6.0)
            rm = radius * 0.56 * wob
            ro = radius * wob
            # Gently cupped upturned water-lily margin!
            zm = cz + 0.005 + 0.008 * math.sin(t * math.pi * 4.0)
            zo = cz + 0.026 + 0.012 * math.sin(t * math.pi * 5.0)
            mid_verts.append((bm.verts.new(Vector((cx + math.cos(a) * rm, cy + math.sin(a) * rm, zm))), a))
            out_verts.append((bm.verts.new(Vector((cx + math.cos(a) * ro, cy + math.sin(a) * ro, zo))), a))
        for i in range(n_ring):
            vm0, a0 = mid_verts[i]
            vm1, a1 = mid_verts[i + 1]
            vo0, _ = out_verts[i]
            vo1, _ = out_verts[i + 1]
            f1 = bm.faces.new((c_vert, vm0, vm1))
            f1.material_index = 0
            f1.smooth = True
            for lp, uv in zip(
                f1.loops,
                [
                    (0.5, 0.5),
                    (0.5 + 0.28 * math.cos(a0), 0.5 + 0.28 * math.sin(a0)),
                    (0.5 + 0.28 * math.cos(a1), 0.5 + 0.28 * math.sin(a1)),
                ],
            ):
                lp[uv_layer].uv = uv
            f2 = bm.faces.new((vm0, vo0, vo1, vm1))
            f2.material_index = 0
            f2.smooth = True
            for lp, uv in zip(
                f2.loops,
                [
                    (0.5 + 0.28 * math.cos(a0), 0.5 + 0.28 * math.sin(a0)),
                    (0.5 + 0.49 * math.cos(a0), 0.5 + 0.49 * math.sin(a0)),
                    (0.5 + 0.49 * math.cos(a1), 0.5 + 0.49 * math.sin(a1)),
                    (0.5 + 0.28 * math.cos(a1), 0.5 + 0.28 * math.sin(a1)),
                ],
            ):
                lp[uv_layer].uv = uv

    def add_curved_petal(origin: Vector, yaw: float, tilt: float, length: float, width: float):
        """Creates a sculpted spoon-cupped pointed lotus petal with tip-gradient UVs."""
        ca, sa = math.cos(yaw), math.sin(yaw)
        fwd = Vector((ca, sa, 0.0))
        right = Vector((-sa, ca, 0.0))
        up = Vector((0.0, 0.0, 1.0))

        # 4 cross-sections from base to pointed apex
        profiles = [
            (0.00, 0.30, 0.00),
            (0.35, 0.96, 0.025),
            (0.72, 0.88, 0.032),
            (1.00, 0.06, 0.00),
        ]
        rows = []
        for s, wf, cup in profiles:
            # Curved outward-then-upward petal arc
            r_dist = length * s * math.cos(tilt * (1.0 - 0.30 * s))
            z_dist = length * s * math.sin(tilt * (1.0 - 0.18 * s)) + 0.022 * math.sin(s * math.pi)
            c = origin + fwd * r_dist + up * z_dist
            hw = width * 0.5 * wf
            vl = bm.verts.new(c - right * hw + up * cup)
            vm = bm.verts.new(c)
            vr = bm.verts.new(c + right * hw + up * cup)
            rows.append((vl, vm, vr, s))

        for i in range(len(rows) - 1):
            l0, m0, r0, s0 = rows[i]
            l1, m1, r1, s1 = rows[i + 1]
            for quad, uvs in (
                ((l0, m0, m1, l1), [(0.0, s0), (0.5, s0), (0.5, s1), (0.0, s1)]),
                ((m0, r0, r1, m1), [(0.5, s0), (1.0, s0), (1.0, s1), (0.5, s1)]),
            ):
                f = bm.faces.new(quad)
                f.material_index = 1
                f.smooth = True
                for lp, uv in zip(f.loops, uvs):
                    lp[uv_layer].uv = uv

    # 3 organic overlapping notched lily pads forming a lush natural floating cluster (`dia ~ 0.92 m`)
    add_notched_lily_pad(0.00, 0.00, 0.002, 0.31, 0.55)
    add_notched_lily_pad(-0.24, 0.21, 0.005, 0.25, 2.45)
    add_notched_lily_pad(0.26, -0.17, 0.004, 0.22, 4.30)

    # Main 24-petal blooming Song Lotus (`并蒂红莲` — 3 concentric whorls of 8 sculpted petals!)
    bloom_base = Vector((0.02, 0.02, 0.055))
    add_tube(bm, [Vector((0.02, 0.02, 0.002)), bloom_base], [(0.018, 0.018), (0.022, 0.022)], sides=6, mat_idx=3)
    # Outer whorl (8 open reclining blush petals)
    for k in range(8):
        add_curved_petal(bloom_base, k * (math.tau / 8.0), 0.34, 0.215, 0.115)
    # Middle whorl (8 cupped upright rose petals)
    for k in range(8):
        add_curved_petal(bloom_base + Vector((0.0, 0.0, 0.014)), (k + 0.5) * (math.tau / 8.0), 0.68, 0.185, 0.098)
    # Inner whorl (8 cradling creamy-pink crown petals)
    for k in range(8):
        add_curved_petal(bloom_base + Vector((0.0, 0.0, 0.026)), k * (math.tau / 8.0) + 0.22, 1.06, 0.145, 0.078)

    # Golden seed-pod receptacle (`莲蓬`) + ring of golden stamens in the flower's heart!
    pod_base = bloom_base + Vector((0.0, 0.0, 0.022))
    add_tube(
        bm,
        [pod_base, pod_base + Vector((0.0, 0.0, 0.052)), pod_base + Vector((0.0, 0.0, 0.068))],
        [(0.022, 0.022), (0.048, 0.048), (0.044, 0.044)],
        sides=10,
        mat_idx=2,
    )
    for sk in range(10):
        sa = sk * (math.tau / 10.0)
        s0 = pod_base + Vector((math.cos(sa) * 0.048, math.sin(sa) * 0.048, 0.028))
        s1 = pod_base + Vector((math.cos(sa) * 0.072, math.sin(sa) * 0.072, 0.088))
        add_tube(bm, [s0, s1], [(0.005, 0.005), (0.008, 0.008)], sides=4, mat_idx=2)

    # Secondary tender unopened pink lotus bud rising gracefully beside the main flower!
    bud_origin = Vector((-0.19, 0.16, 0.145))
    add_tube(
        bm,
        [Vector((-0.22, 0.19, 0.005)), Vector((-0.21, 0.18, 0.08)), bud_origin],
        [(0.012, 0.012), (0.011, 0.011), (0.014, 0.014)],
        sides=6,
        mat_idx=3,
    )
    for bk in range(6):
        add_curved_petal(bud_origin, bk * (math.tau / 6.0), 1.24, 0.115, 0.064)

    finalize_mesh(bm, "M77_FloatingLotusBloom", [mat_pad, mat_petal, mat_pod, mat_stem])


clear_scene()
if asset_name == "m77_tianxia_earth_dragon":
    build_tianxia_earth_dragon()
elif asset_name == "m77_beidou_mythic_guardian":
    build_beidou_mythic_guardian()
elif asset_name == "m77_floating_lotus_bloom":
    build_floating_lotus_bloom()
else:
    raise RuntimeError(f"Unknown M77 asset: {asset_name}")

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
print(f"[m77_bakery] exported {asset_name} -> {out_path}")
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
    worker_py = TEX_CACHE_DIR / "m77_worker.py"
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
        "milestone": "M77",
        "wall_s": round(time.perf_counter() - t_start, 2),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    print(f"[m77_bakery] ALL 3 GLBs baked in {manifest['wall_s']}s -> {MANIFEST_PATH}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
