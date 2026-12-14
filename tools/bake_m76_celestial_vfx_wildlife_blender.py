#!/usr/bin/env python3
"""
M76 Parallel Blender 5.3.0 Celestial Wuxia VFX & Song Wildlife GLB Bakery
for 行者江湖 (Jianghu).

Bakes 3 museum-grade sculpted PBR GLBs (`rust/assets/models/m76_celestial_wildlife/`):
  1. m76_celestial_jade_dragon.glb — Sculpted Northern Song Jade-Gold Celestial Dragon (`青龙·飞龙在天`, L ~ 2.40 m)
  2. m76_jiangnan_white_crane.glb  — Soaring Red-Crowned Song White Crane (`江南丹顶鹤`, wingspan ~ 1.88 m)
  3. m76_pond_koi_carp.glb         — Glossy Kohaku Ornamental Pond Koi Carp (`锦鲤`, L ~ 0.58 m)

All 3 models are sculpted facing +Y in Blender (-> -Z forward in Bevy glTF Y-up) so
`Transform::look_at(next_pos, Vec3::Y)` aligns head/beak/snout strictly with velocity.
Uses 512px procedural painted PBR textures + 256px Scharr OpenGL normals, parallel
Blender 5.3.0 workers (`--python-exit-code 1`), and strict GLB TANGENT + metric checks.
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
MODELS_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m76_celestial_wildlife"
BLENDER_EXE = Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe")
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m76_celestial_wildlife_tex_cache")
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m76_celestial_wildlife_manifest.json"

MAX_BYTES_PER_GLB = 1_850 * 1024
MAX_TRIS_PER_GLB = 26_000

ASSET_SPECS: list[tuple[str, Path]] = [
    ("m76_celestial_jade_dragon", MODELS_DIR / "m76_celestial_jade_dragon.glb"),
    ("m76_jiangnan_white_crane", MODELS_DIR / "m76_jiangnan_white_crane.glb"),
    ("m76_pond_koi_carp", MODELS_DIR / "m76_pond_koi_carp.glb"),
]


def generate_pbr_kit() -> None:
    """Pre-bakes 512px PBR albedo + 256px Scharr normal maps for dragon scales, crane feathers, and koi scales."""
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

    # 1. Imperial Emerald-Jade Dragon Scales (overlapping scalloped Song tile pattern + gold edge veins)
    cols, rows = 14.0, 22.0
    sy = yy * rows
    row_i = np.floor(sy)
    sx = xx * cols + 0.5 * (row_i % 2.0)
    fx = sx - np.floor(sx) - 0.5
    fy = sy - np.floor(sy)
    rad = np.sqrt((fx * 1.12) ** 2 + ((fy - 0.15) * 0.92) ** 2)
    scale_dome = np.clip(1.0 - rad * 1.45, 0.0, 1.0) ** 0.72
    edge_rim = np.exp(-((rad - 0.58) / 0.085) ** 2)
    fine_rib = 0.06 * np.sin((fx * 14.0 + fy * 6.0) * math.pi)
    h_dragon = np.clip(0.22 + 0.68 * scale_dome + 0.12 * edge_rim + fine_rib, 0.0, 1.0)
    r_d = 0.08 + 0.12 * scale_dome + 0.58 * edge_rim
    g_d = 0.44 + 0.36 * scale_dome + 0.34 * edge_rim
    b_d = 0.36 + 0.24 * scale_dome + 0.10 * edge_rim
    save_pair("dragon_jade_scales", np.stack([r_d, g_d, b_d], axis=-1), h_dragon, 5.2)

    # 2. Burnished Imperial Song Gold Filigree (for horns, dorsal fins, whiskers, claws)
    flute = 0.5 + 0.5 * np.sin(xx * 24.0 * math.tau + 0.4 * np.sin(yy * 12.0 * math.tau))
    h_gold = np.clip(0.35 + 0.45 * flute + 0.12 * np.sin(yy * 32.0 * math.tau), 0.0, 1.0)
    r_g = 0.88 + 0.10 * flute
    g_g = 0.66 + 0.16 * flute
    b_g = 0.16 + 0.10 * flute
    save_pair("dragon_gold", np.stack([r_g, g_g, b_g], axis=-1), h_gold, 3.2)

    # 3. Jiangnan Red-Crowned Crane Layered Ivory Plumage (with fine feather barb striations)
    barb = 0.5 + 0.5 * np.sin((xx * 68.0 + np.abs(yy - 0.5) * 14.0) * math.tau)
    vane = 0.5 + 0.5 * np.sin(yy * 16.0 * math.tau)
    h_feather = np.clip(0.45 + 0.30 * barb + 0.18 * vane, 0.0, 1.0)
    r_f = 0.90 + 0.06 * barb - 0.04 * (1.0 - vane)
    g_f = 0.88 + 0.06 * barb - 0.04 * (1.0 - vane)
    b_f = 0.83 + 0.05 * barb - 0.03 * (1.0 - vane)
    save_pair("crane_plumage", np.stack([r_f, g_f, b_f], axis=-1), h_feather, 2.8)

    # 4. Glossy Kohaku Calico Pond Koi Carp (vermilion-scarlet Hi patches over pearl-ivory scales)
    k_cols, k_rows = 22.0, 32.0
    ksy = yy * k_rows
    ksx = xx * k_cols + 0.5 * (np.floor(ksy) % 2.0)
    kfx = ksx - np.floor(ksx) - 0.5
    kfy = ksy - np.floor(ksy)
    k_dome = np.clip(1.0 - np.sqrt((kfx * 1.2) ** 2 + (kfy - 0.2) ** 2) * 1.4, 0.0, 1.0)
    # Organic multi-lobe vermilion dorsal markings ("Hi") + tiny ink accent ("Sumi")
    patch1 = np.exp(-(((xx - 0.48) / 0.22) ** 2 + ((yy - 0.72) / 0.16) ** 2))
    patch2 = np.exp(-(((xx - 0.52) / 0.20) ** 2 + ((yy - 0.36) / 0.15) ** 2))
    patch3 = np.exp(-(((xx - 0.49) / 0.14) ** 2 + ((yy - 0.14) / 0.09) ** 2))
    hi_mask = np.clip((patch1 + patch2 + patch3 - 0.38) * 5.0, 0.0, 1.0)
    sumi_spot = np.clip((np.exp(-(((xx - 0.42) / 0.07) ** 2 + ((yy - 0.54) / 0.05) ** 2)) - 0.55) * 6.0, 0.0, 1.0)
    r_k = (0.94 * (1.0 - hi_mask) + 0.92 * hi_mask) * (1.0 - 0.82 * sumi_spot) * (0.88 + 0.12 * k_dome)
    g_k = (0.91 * (1.0 - hi_mask) + 0.23 * hi_mask) * (1.0 - 0.85 * sumi_spot) * (0.88 + 0.12 * k_dome)
    b_k = (0.84 * (1.0 - hi_mask) + 0.07 * hi_mask) * (1.0 - 0.84 * sumi_spot) * (0.88 + 0.12 * k_dome)
    h_koi = np.clip(0.30 + 0.62 * k_dome, 0.0, 1.0)
    save_pair("koi_kohaku", np.stack([r_k, g_k, b_k], axis=-1), h_koi, 3.6)


WORKER_SCRIPT = r'''
import math
import sys
from pathlib import Path

import bpy
import bmesh
from mathutils import Euler, Matrix, Vector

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
            uvs = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]
            for lp, uv in zip(f.loops, uvs):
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


def add_fin_blade(
    bm: bmesh.types.BMesh,
    base_pts: list[Vector],
    tip_pts: list[Vector],
    mat_idx: int = 0,
):
    """Builds a double-sided sculpted tapered fin/plume blade ribbon."""
    uv_layer = bm.loops.layers.uv.verify()
    n = len(base_pts)
    b_verts = [bm.verts.new(p) for p in base_pts]
    t_verts = [bm.verts.new(p) for p in tip_pts]
    for i in range(n - 1):
        u0 = i / max(n - 1, 1)
        u1 = (i + 1) / max(n - 1, 1)
        f = bm.faces.new((b_verts[i], b_verts[i + 1], t_verts[i + 1], t_verts[i]))
        f.material_index = mat_idx
        f.smooth = True
        for lp, uv in zip(f.loops, [(u0, 0.0), (u1, 0.0), (u1, 1.0), (u0, 1.0)]):
            lp[uv_layer].uv = uv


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
# 1. Sculpted Northern Song Celestial Jade-Gold Dragon (`青龙 · 飞龙在天`)
#    Head faces +Y (Bevy -Z forward), length ~2.40 m, sinuous S-curve, antlers,
#    flowing barbels/whiskers, dorsal ridge flames, 4 clawed limbs, plumed tail!
# ==============================================================================
def build_celestial_jade_dragon():
    mat_jade = make_pbr_mat(
        "DragonJadeScales",
        tex_key="dragon_jade_scales",
        metallic=0.28,
        roughness=0.26,
        emissive=(0.14, 0.85, 0.62),
        emissive_strength=0.65,
    )
    mat_gold = make_pbr_mat(
        "DragonImperialGold",
        tex_key="dragon_gold",
        metallic=0.84,
        roughness=0.22,
        emissive=(0.98, 0.72, 0.16),
        emissive_strength=0.85,
        double_sided=True,
    )
    mat_aura = make_pbr_mat(
        "DragonJadeAura",
        base_color=(0.35, 1.0, 0.84, 1.0),
        metallic=0.10,
        roughness=0.15,
        emissive=(0.35, 1.0, 0.86),
        emissive_strength=2.4,
        double_sided=True,
    )
    mat_fang = make_pbr_mat(
        "DragonIvoryFang",
        base_color=(0.96, 0.93, 0.84, 1.0),
        metallic=0.05,
        roughness=0.25,
    )

    bm = bmesh.new()

    # Serpentine spine from tail (-1.18) to neck base (+0.86)
    n_spine = 32
    spine_pts = []
    spine_radii = []
    for i in range(n_spine):
        t = i / (n_spine - 1)  # 0 = tail, 1 = neck
        y = -1.18 + t * 2.04
        x = 0.22 * math.sin(t * math.pi * 2.15 - 0.35) * (0.42 + 0.58 * math.sin(t * math.pi))
        z = 0.15 * math.sin(t * math.pi * 2.4 + 0.6) * (0.45 + 0.55 * t)
        spine_pts.append(Vector((x, y, z)))
        # Muscular chest taper -> narrow waist -> tapered whip tail
        base_r = 0.032 + 0.128 * (math.sin(t * math.pi * 0.88 + 0.14) ** 0.75)
        if t > 0.72:
            base_r *= 0.92 + 0.16 * math.sin((t - 0.72) / 0.28 * math.pi)
        spine_radii.append((base_r * 0.94, base_r * 1.08))

    add_tube(bm, spine_pts, spine_radii, sides=14, mat_idx=0, u_scale=2.0, v_scale=6.5)

    # Golden ventral belly scutes hugging the underside of the torso
    belly_pts = [p + Vector((0.0, 0.0, -r[1] * 0.56)) for p, r in zip(spine_pts[3:-1], spine_radii[3:-1])]
    belly_rad = [(r[0] * 0.76, r[1] * 0.48) for r in spine_radii[3:-1]]
    add_tube(bm, belly_pts, belly_rad, sides=10, mat_idx=1, u_scale=1.0, v_scale=8.0)

    # 20 swept-back dorsal golden flame spines along the dragon's ridge
    for i in range(3, n_spine - 1):
        t = i / (n_spine - 1)
        p = spine_pts[i]
        rx, rz = spine_radii[i]
        fin_h = (0.09 + 0.14 * math.sin(t * math.pi)) * (0.78 if i % 2 == 0 else 1.05)
        fin_pts = [
            p + Vector((0.0, 0.03, rz * 0.72)),
            p + Vector((0.0, -0.02, rz * 0.88 + fin_h * 0.55)),
            p + Vector((0.0, -0.09 - 0.05 * t, rz * 0.82 + fin_h)),
        ]
        add_tube(
            bm,
            fin_pts,
            [(0.024, 0.030), (0.016, 0.020), (0.004, 0.005)],
            sides=6,
            mat_idx=1,
            cap_start=False,
        )

    # Sculpted Fierce Song Dragon Head (y: +0.84 -> +1.28)
    neck_tip = spine_pts[-1]
    head_pts = [
        neck_tip + Vector((0.0, -0.02, 0.01)),
        neck_tip + Vector((0.0, 0.10, 0.05)),
        neck_tip + Vector((0.0, 0.24, 0.04)),
        neck_tip + Vector((0.0, 0.37, 0.01)),
        neck_tip + Vector((0.0, 0.44, 0.03)),
    ]
    head_rad = [
        (0.115, 0.122),
        (0.145, 0.138),
        (0.115, 0.102),
        (0.088, 0.072),
        (0.056, 0.046),
    ]
    add_tube(bm, head_pts, head_rad, sides=12, mat_idx=0, u_scale=1.5, v_scale=1.5)

    # Roaring lower jaw + golden chin beard
    jaw_pts = [
        neck_tip + Vector((0.0, 0.08, -0.06)),
        neck_tip + Vector((0.0, 0.23, -0.11)),
        neck_tip + Vector((0.0, 0.36, -0.10)),
    ]
    add_tube(bm, jaw_pts, [(0.095, 0.045), (0.078, 0.036), (0.045, 0.024)], sides=10, mat_idx=1)

    # Twin ivory fangs + glowing celestial jade eyes + antler horns + flowing golden whiskers
    for side in (-1.0, 1.0):
        # Upper fang
        add_tube(
            bm,
            [
                neck_tip + Vector((side * 0.055, 0.34, -0.02)),
                neck_tip + Vector((side * 0.058, 0.35, -0.09)),
            ],
            [(0.014, 0.014), (0.003, 0.003)],
            sides=6,
            mat_idx=3,
        )
        # Glowing celestial eye orb + golden brow ridge
        eye_c = neck_tip + Vector((side * 0.115, 0.19, 0.085))
        add_tube(
            bm,
            [eye_c - Vector((0.0, 0.022, 0.0)), eye_c, eye_c + Vector((0.0, 0.022, 0.0))],
            [(0.014, 0.014), (0.032, 0.028), (0.014, 0.014)],
            sides=8,
            mat_idx=2,
        )
        # Sweeping branching Song deer-antler horn
        horn_main = [
            neck_tip + Vector((side * 0.08, 0.10, 0.13)),
            neck_tip + Vector((side * 0.16, -0.04, 0.27)),
            neck_tip + Vector((side * 0.24, -0.22, 0.39)),
            neck_tip + Vector((side * 0.29, -0.40, 0.46)),
        ]
        add_tube(bm, horn_main, [(0.032, 0.032), (0.024, 0.024), (0.015, 0.015), (0.005, 0.005)], sides=8, mat_idx=1)
        # Antler fork tine
        tine = [
            horn_main[1],
            horn_main[1] + Vector((side * 0.07, 0.02, 0.16)),
            horn_main[1] + Vector((side * 0.11, -0.04, 0.25)),
        ]
        add_tube(bm, tine, [(0.018, 0.018), (0.011, 0.011), (0.004, 0.004)], sides=6, mat_idx=1)

        # Flowing sweeping golden whisker/barbel (signature Chinese dragon silhouette!)
        whisk = []
        for wi in range(10):
            wt = wi / 9.0
            wx = side * (0.08 + 0.34 * wt + 0.08 * math.sin(wt * math.pi * 1.5))
            wy = 0.38 - 0.56 * wt + 0.09 * math.sin(wt * math.pi)
            wz = 0.00 - 0.08 * math.sin(wt * math.pi * 1.3) + 0.12 * wt * wt
            whisk.append(neck_tip + Vector((wx, wy, wz)))
        w_rad = [(0.016 * (1.0 - 0.78 * (i / 9.0)), 0.016 * (1.0 - 0.78 * (i / 9.0))) for i in range(10)]
        add_tube(bm, whisk, w_rad, sides=6, mat_idx=1)

        # Swept-back glowing jade-gold mane flames around neck collar
        for mi in range(3):
            ang = 0.25 + mi * 0.42
            m0 = neck_tip + Vector((side * (0.10 + mi * 0.01), 0.04 - mi * 0.03, 0.08 - mi * 0.06))
            m1 = m0 + Vector((side * 0.14, -0.14, 0.08 * math.cos(ang)))
            m2 = m1 + Vector((side * 0.10, -0.18, 0.04))
            add_tube(bm, [m0, m1, m2], [(0.026, 0.022), (0.016, 0.014), (0.004, 0.004)], sides=6, mat_idx=2)

    # 4 Muscular Articulated Dragon Limbs with 4 Golden Talons each
    for limb_idx, spine_i in enumerate((23, 12)):
        anchor = spine_pts[spine_i]
        for side in (-1.0, 1.0):
            fwd = 0.12 if limb_idx == 0 else -0.06
            p0 = anchor + Vector((side * 0.09, 0.0, -0.04))
            p1 = anchor + Vector((side * 0.26, fwd - 0.06, -0.14))
            p2 = anchor + Vector((side * 0.32, fwd + 0.10, -0.24))
            p3 = anchor + Vector((side * 0.36, fwd + 0.20, -0.26))
            add_tube(bm, [p0, p1, p2, p3], [(0.056, 0.056), (0.044, 0.044), (0.034, 0.034), (0.028, 0.028)], sides=8, mat_idx=0)
            # 4 splayed golden talons
            for cl in (-1.2, -0.4, 0.4, 1.2):
                c0 = p3
                c1 = p3 + Vector((side * 0.05 + cl * 0.028, 0.075, -0.035))
                c2 = c1 + Vector((cl * 0.018, 0.045, -0.055))
                add_tube(bm, [c0, c1, c2], [(0.013, 0.013), (0.008, 0.008), (0.002, 0.002)], sides=5, mat_idx=1)

    # Radiant flame-tufted dragon tail plumes (7 curling golden-jade tail feathers!)
    tail_tip = spine_pts[0]
    for pi in range(-3, 4):
        spread = pi * 0.055
        lift = 0.08 * (1.0 - abs(pi) / 4.0)
        b_pts = [
            tail_tip,
            tail_tip + Vector((spread * 0.7, -0.16, lift * 0.6)),
            tail_tip + Vector((spread * 1.4, -0.34, lift * 1.1)),
        ]
        add_tube(
            bm,
            b_pts,
            [(0.026, 0.016), (0.020, 0.012), (0.004, 0.004)],
            sides=6,
            mat_idx=2 if abs(pi) <= 1 else 1,
        )

    finalize_mesh(bm, "M76_CelestialJadeDragon", [mat_jade, mat_gold, mat_aura, mat_fang])


# ==============================================================================
# 2. Soaring Northern Song Red-Crowned White Crane (`江南丹顶鹤`)
#    Beak faces +Y (Bevy -Z forward), wingspan ~1.88 m, length ~1.12 m!
# ==============================================================================
def build_jiangnan_white_crane():
    mat_ivory = make_pbr_mat(
        "CraneIvoryPlumage",
        tex_key="crane_plumage",
        metallic=0.02,
        roughness=0.58,
        double_sided=True,
    )
    mat_ebony = make_pbr_mat(
        "CraneEbonyFeathers",
        base_color=(0.06, 0.065, 0.075, 1.0),
        metallic=0.05,
        roughness=0.46,
        double_sided=True,
    )
    mat_crown = make_pbr_mat(
        "CraneCrimsonCrown",
        base_color=(0.82, 0.10, 0.09, 1.0),
        metallic=0.02,
        roughness=0.42,
    )
    mat_beak = make_pbr_mat(
        "CraneGoldenBeak",
        base_color=(0.76, 0.66, 0.34, 1.0),
        metallic=0.08,
        roughness=0.38,
    )

    bm = bmesh.new()

    # Streamlined aerodynamic avian torso + gracefully extended S-neck + head
    body_pts = [
        Vector((0.0, -0.44, -0.02)),  # tail base
        Vector((0.0, -0.26, 0.00)),
        Vector((0.0, -0.06, 0.01)),   # chest center
        Vector((0.0, 0.14, 0.02)),    # breast
        Vector((0.0, 0.28, 0.04)),    # neck base
        Vector((0.0, 0.42, 0.05)),    # mid neck
        Vector((0.0, 0.54, 0.065)),   # upper neck
        Vector((0.0, 0.61, 0.075)),   # head
    ]
    body_rad = [
        (0.036, 0.026),
        (0.086, 0.074),
        (0.125, 0.105),
        (0.108, 0.092),
        (0.044, 0.044),
        (0.028, 0.028),
        (0.026, 0.026),
        (0.036, 0.034),
    ]
    add_tube(bm, body_pts, body_rad, sides=12, mat_idx=0, u_scale=1.2, v_scale=2.2)

    # Signature black throat stripe along mid-neck
    add_tube(
        bm,
        [Vector((0.0, 0.31, 0.034)), Vector((0.0, 0.44, 0.046)), Vector((0.0, 0.54, 0.058))],
        [(0.024, 0.022), (0.022, 0.020), (0.020, 0.018)],
        sides=8,
        mat_idx=1,
    )

    # Signature Crimson Crown Patch (`丹顶`) on top of head!
    add_tube(
        bm,
        [Vector((0.0, 0.585, 0.100)), Vector((0.0, 0.615, 0.105)), Vector((0.0, 0.640, 0.098))],
        [(0.014, 0.010), (0.024, 0.014), (0.012, 0.008)],
        sides=8,
        mat_idx=2,
    )

    # Sharp golden-olive dagger bill facing +Y (Bevy -Z!)
    add_tube(
        bm,
        [Vector((0.0, 0.63, 0.074)), Vector((0.0, 0.72, 0.071)), Vector((0.0, 0.80, 0.068))],
        [(0.018, 0.016), (0.010, 0.010), (0.002, 0.002)],
        sides=8,
        mat_idx=3,
    )

    # Iconic Ebony Tail Plume Bustle + Trailing Slender Black Legs
    for ti in (-2, -1, 0, 1, 2):
        add_tube(
            bm,
            [
                Vector((ti * 0.020, -0.36, -0.01)),
                Vector((ti * 0.034, -0.52, -0.015 + abs(ti) * 0.005)),
                Vector((ti * 0.042, -0.62, -0.022)),
            ],
            [(0.026, 0.010), (0.022, 0.008), (0.008, 0.004)],
            sides=6,
            mat_idx=1,
        )
    for side in (-1.0, 1.0):
        add_tube(
            bm,
            [
                Vector((side * 0.042, -0.30, -0.06)),
                Vector((side * 0.038, -0.55, -0.075)),
                Vector((side * 0.034, -0.78, -0.085)),
            ],
            [(0.011, 0.011), (0.008, 0.008), (0.007, 0.007)],
            sides=6,
            mat_idx=1,
        )

    # Sweeping Outstretched Cambered Wings (1.88 m full wingspan!)
    # Inner & mid wing = pure ivory plumage; outer primaries & trailing secondaries = dramatic ebony!
    n_span = 11
    for side in (-1.0, 1.0):
        lead_pts = []
        mid_pts = []
        trail_pts = []
        for s in range(n_span):
            u = s / (n_span - 1)  # 0 = shoulder, 1 = wingtip
            wx = side * (0.09 + u * 0.85)
            # Graceful soaring sweep + gentle dihedral uplift
            wy_lead = 0.14 - 0.16 * (u ** 1.6) + 0.06 * math.sin(u * math.pi)
            chord = 0.34 * (1.0 - 0.56 * (u ** 1.35))
            wz = 0.03 + 0.14 * math.sin(u * math.pi * 0.85) + 0.05 * u * u
            lead_pts.append(Vector((wx, wy_lead, wz)))
            mid_pts.append(Vector((wx, wy_lead - chord * 0.42, wz + 0.028 * (1.0 - 0.6 * u))))
            trail_pts.append(Vector((wx, wy_lead - chord, wz - 0.012)))

        # Sculpted upper & lower wing airfoil surfaces (ivory inner 70%, ebony outer 30%)
        uv_layer = bm.loops.layers.uv.verify()
        lv = [bm.verts.new(p) for p in lead_pts]
        mv = [bm.verts.new(p) for p in mid_pts]
        tv = [bm.verts.new(p) for p in trail_pts]
        for s in range(n_span - 1):
            u0 = s / (n_span - 1)
            u1 = (s + 1) / (n_span - 1)
            m_lead = 1 if u0 >= 0.68 else 0
            m_trail = 1 if u0 >= 0.48 else 0
            f1 = bm.faces.new((lv[s], lv[s + 1], mv[s + 1], mv[s]))
            f1.material_index = m_lead
            f1.smooth = True
            for lp, uv in zip(f1.loops, [(u0, 0.0), (u1, 0.0), (u1, 0.5), (u0, 0.5)]):
                lp[uv_layer].uv = uv
            f2 = bm.faces.new((mv[s], mv[s + 1], tv[s + 1], tv[s]))
            f2.material_index = m_trail
            f2.smooth = True
            for lp, uv in zip(f2.loops, [(u0, 0.5), (u1, 0.5), (u1, 1.0), (u0, 1.0)]):
                lp[uv_layer].uv = uv

        # 6 fanned individual ebony primary wingtip pinions for dramatic sky silhouette!
        tip_root = lead_pts[-2]
        for fi in range(6):
            ft = fi / 5.0
            ang_sweep = -0.10 - ft * 0.52
            tip_len = 0.24 - ft * 0.04
            tip_end = tip_root + Vector((
                side * tip_len * math.cos(ang_sweep),
                tip_len * math.sin(ang_sweep),
                0.045 - ft * 0.025,
            ))
            add_tube(
                bm,
                [tip_root + Vector((0.0, -ft * 0.04, 0.0)), tip_end],
                [(0.016, 0.005), (0.006, 0.002)],
                sides=4,
                mat_idx=1,
            )

    finalize_mesh(bm, "M76_JiangnanWhiteCrane", [mat_ivory, mat_ebony, mat_crown, mat_beak])


# ==============================================================================
# 3. Glossy Kohaku Ornamental Pond Koi Carp (`锦鲤`)
#    Nose faces +Y (Bevy -Z forward), length ~0.58 m, glossy wet lacquer scales!
# ==============================================================================
def build_pond_koi_carp():
    mat_body = make_pbr_mat(
        "KoiKohakuScales",
        tex_key="koi_kohaku",
        metallic=0.06,
        roughness=0.16,
    )
    mat_fin = make_pbr_mat(
        "KoiTranslucentFin",
        base_color=(0.98, 0.90, 0.78, 1.0),
        metallic=0.02,
        roughness=0.22,
        emissive=(0.35, 0.22, 0.12),
        emissive_strength=0.18,
        double_sided=True,
    )
    mat_eye = make_pbr_mat(
        "KoiObsidianEye",
        base_color=(0.04, 0.04, 0.05, 1.0),
        metallic=0.20,
        roughness=0.08,
    )

    bm = bmesh.new()

    # Hydrodynamic fusiform carp body with gentle S-swim flex (y: -0.26 -> +0.26)
    n_seg = 18
    body_pts = []
    body_rad = []
    for i in range(n_seg):
        t = i / (n_seg - 1)  # 0 = caudal peduncle, 1 = snout
        y = -0.25 + t * 0.51
        x = 0.022 * math.sin((1.0 - t) * math.pi * 1.45)
        z = 0.008 * math.sin(t * math.pi)
        body_pts.append(Vector((x, y, z)))
        # Plump carp shoulder at t ~ 0.68, smooth snout & narrow tail stem
        profile = math.sin(t * math.pi) ** 0.72 * (0.65 + 0.55 * t)
        rx = max(0.011, 0.068 * profile)
        rz = max(0.015, 0.078 * profile)
        body_rad.append((rx, rz))

    add_tube(bm, body_pts, body_rad, sides=14, mat_idx=0, u_scale=1.0, v_scale=1.0)

    # Flowing dorsal fin ridge along top spine
    d_base = [body_pts[i] + Vector((0.0, 0.0, body_rad[i][1] * 0.85)) for i in range(5, 13)]
    d_tip = [
        body_pts[i] + Vector((-0.008, -0.025, body_rad[i][1] * 0.85 + 0.058 * math.sin(((i - 5) / 7.0) * math.pi)))
        for i in range(5, 13)
    ]
    add_fin_blade(bm, d_base, d_tip, mat_idx=1)

    # Flowing forked veil caudal tail fin (upper & lower lobes)
    tail_root = body_pts[0]
    for lobe in (-1.0, 1.0):
        t_base = [
            tail_root + Vector((0.0, 0.01, lobe * 0.008)),
            tail_root + Vector((-0.012, -0.05, lobe * 0.024)),
            tail_root + Vector((-0.024, -0.11, lobe * 0.048)),
            tail_root + Vector((-0.032, -0.145, lobe * 0.068)),
        ]
        t_tip = [
            tail_root + Vector((0.0, 0.0, 0.0)),
            tail_root + Vector((-0.015, -0.06, lobe * 0.006)),
            tail_root + Vector((-0.026, -0.10, lobe * 0.014)),
            tail_root + Vector((-0.028, -0.115, lobe * 0.018)),
        ]
        add_fin_blade(bm, t_base, t_tip, mat_idx=1)

    # Wide flared translucent pectoral fins + pelvic fins + eyes + golden barbels
    chest = body_pts[12]
    pelvis = body_pts[8]
    snout = body_pts[-2]
    for side in (-1.0, 1.0):
        # Swept pectoral fin
        p_base = [
            chest + Vector((side * 0.052, 0.03, -0.028)),
            chest + Vector((side * 0.056, 0.00, -0.032)),
            chest + Vector((side * 0.048, -0.035, -0.030)),
        ]
        p_tip = [
            chest + Vector((side * 0.128, 0.005, -0.048)),
            chest + Vector((side * 0.142, -0.045, -0.054)),
            chest + Vector((side * 0.105, -0.088, -0.048)),
        ]
        add_fin_blade(bm, p_base, p_tip, mat_idx=1)

        # Pelvic fin
        v_base = [
            pelvis + Vector((side * 0.032, 0.015, -0.048)),
            pelvis + Vector((side * 0.028, -0.025, -0.045)),
        ]
        v_tip = [
            pelvis + Vector((side * 0.068, -0.015, -0.072)),
            pelvis + Vector((side * 0.056, -0.058, -0.068)),
        ]
        add_fin_blade(bm, v_base, v_tip, mat_idx=1)

        # Glossy obsidian eye
        ec = snout + Vector((side * 0.034, -0.028, 0.018))
        add_tube(
            bm,
            [ec - Vector((0.0, 0.008, 0.0)), ec, ec + Vector((0.0, 0.008, 0.0))],
            [(0.006, 0.006), (0.012, 0.012), (0.006, 0.006)],
            sides=6,
            mat_idx=2,
        )

        # Signature carp barbel
        add_tube(
            bm,
            [
                snout + Vector((side * 0.018, 0.012, -0.012)),
                snout + Vector((side * 0.042, 0.002, -0.024)),
            ],
            [(0.004, 0.004), (0.0015, 0.0015)],
            sides=4,
            mat_idx=1,
        )

    finalize_mesh(bm, "M76_PondKoiCarp", [mat_body, mat_fin, mat_eye])


clear_scene()
if asset_name == "m76_celestial_jade_dragon":
    build_celestial_jade_dragon()
elif asset_name == "m76_jiangnan_white_crane":
    build_jiangnan_white_crane()
elif asset_name == "m76_pond_koi_carp":
    build_pond_koi_carp()
else:
    raise RuntimeError(f"Unknown M76 asset: {asset_name}")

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
print(f"[m76_bakery] exported {asset_name} -> {out_path}")
'''


def inspect_glb(path: Path) -> dict:
    raw = path.read_bytes()
    magic, version, total_len = struct.unpack_from("<4sII", raw, 0)
    if magic != b"glTF":
        raise RuntimeError(f"Invalid GLB magic in {path}")
    json_len, json_type = struct.unpack_from("<II", raw, 12)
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
    worker_py = TEX_CACHE_DIR / "m76_worker.py"
    worker_py.write_text(WORKER_SCRIPT, encoding="utf-8")

    results: dict[str, dict] = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        futs = [pool.submit(bake_one, sp, worker_py) for sp in ASSET_SPECS]
        for fut in concurrent.futures.as_completed(futs):
            name, info = fut.result()
            results[name] = info
            print(
                f"  [OK] {name}: {info['bytes']/1024:.1f} KiB | {info['tris']} tris | "
                f"ext={info['extent_xyz_m']}m | tangents={info['has_tangents']} | {info['wall_s']}s"
            )

    manifest = {
        "milestone": "M76",
        "wall_s": round(time.perf_counter() - t_start, 2),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    print(f"[m76_bakery] ALL 3 GLBs baked in {manifest['wall_s']}s -> {MANIFEST_PATH}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
