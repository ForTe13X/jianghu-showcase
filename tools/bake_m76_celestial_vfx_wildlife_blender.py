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

import argparse
import concurrent.futures
import json
import math
import os
import shutil
import struct
import subprocess
import sys
import time
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
MODELS_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m76_celestial_wildlife"
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m76_celestial_wildlife_tex_cache")
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m76_celestial_wildlife_manifest.json"


def resolve_blender_exe() -> Path:
    candidates: list[Path] = []
    env_exe = os.environ.get("BLENDER_EXE")
    if env_exe:
        candidates.append(Path(env_exe))
    candidates.extend([
        Path(r"D:\Program Files\Blender\blender.exe"),
        Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe"),
    ])
    which = shutil.which("blender")
    if which:
        candidates.append(Path(which))
    for p in candidates:
        if p.is_file():
            return p
    return candidates[0]


BLENDER_EXE = resolve_blender_exe()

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

    # 3. Jiangnan Red-Crowned Crane Silky Layered Ivory Plumage (soft overlapping barbs, never scaly!)
    f_cols, f_rows = 20.0, 30.0
    fsy = yy * f_rows
    frow = np.floor(fsy)
    fsx = xx * f_cols + 0.5 * (frow % 2.0)
    ffx = fsx - np.floor(fsx) - 0.5
    ffy = fsy - np.floor(fsy)
    frad = np.sqrt((ffx * 1.15) ** 2 + ((ffy - 0.25) * 0.85) ** 2)
    scallop = np.clip(1.0 - frad * 1.25, 0.0, 1.0) ** 0.65
    rachis = np.exp(-((ffx) / 0.07) ** 2) * np.clip(1.0 - ffy * 0.5, 0.0, 1.0)
    barb = 0.5 + 0.5 * np.sin((xx * 96.0 + np.abs(yy - 0.5) * 24.0) * math.tau)
    soft_grad = 0.5 + 0.5 * np.sin(yy * 4.0 * math.tau)
    h_feather = np.clip(0.42 + 0.16 * scallop + 0.24 * barb + 0.08 * rachis + 0.10 * soft_grad, 0.0, 1.0)
    # Calibrated warm-ivory Song plumage safely below daylight highlight-clip range
    r_f = 0.84 + 0.06 * scallop + 0.025 * barb + 0.02 * soft_grad
    g_f = 0.82 + 0.06 * scallop + 0.025 * barb + 0.02 * soft_grad
    b_f = 0.77 + 0.05 * scallop + 0.020 * barb + 0.015 * soft_grad
    save_pair("crane_plumage", np.stack([r_f, g_f, b_f], axis=-1), h_feather, 1.45)

    # 3b. Jiangnan Crane Iridescent Slate-Ebony Flight Feathers (primaries, secondaries & tail fan)
    eb_barb = 0.5 + 0.5 * np.sin((xx * 72.0 + np.abs(yy - 0.5) * 28.0) * math.tau)
    eb_shaft = np.exp(-(((xx - 0.5) * 12.0) ** 2))
    h_ebony = np.clip(0.38 + 0.34 * eb_barb + 0.20 * eb_shaft + 0.08 * scallop, 0.0, 1.0)
    r_e = 0.065 + 0.040 * eb_barb + 0.035 * eb_shaft
    g_e = 0.072 + 0.044 * eb_barb + 0.038 * eb_shaft
    b_e = 0.088 + 0.052 * eb_barb + 0.044 * eb_shaft
    save_pair("crane_ebony_feather", np.stack([r_e, g_e, b_e], axis=-1), h_ebony, 2.0)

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
# 2. Articulated Soaring Northern Song Red-Crowned White Crane (`江南丹顶鹤`)
#    Beak faces +Y (Bevy -Z forward), wingspan ~1.96 m, length ~1.48 m!
#    Hierarchical articulated nodes for smooth wingbeat & glide animation:
#      M76_JiangnanWhiteCrane (root)
#        ├── CraneBody (sculpted keel torso, S-curved neck, crimson crown, beak, tertials, trailing legs)
#        ├── CraneTailFan (pivoted sculpted fan tail)
#        ├── CraneWingInner_L (shoulder pivot, thick cambered airfoil + scalloped secondaries)
#        │     └── CraneWingOuter_L (wrist pivot, tapered outer wing + 7 curved ebony primary pinions)
#        └── CraneWingInner_R (shoulder pivot, thick cambered airfoil + scalloped secondaries)
#              └── CraneWingOuter_R (wrist pivot, tapered outer wing + 7 curved ebony primary pinions)
# ==============================================================================
def add_feather_blade(
    bm: bmesh.types.BMesh,
    root: Vector,
    tip: Vector,
    width_root: float,
    width_mid: float,
    thickness: float,
    camber_z: float,
    side_axis: Vector,
    up_axis: Vector,
    mat_idx: int = 0,
    segs: int = 6,
):
    """Builds a sculpted solid tapered, cambered individual feather blade (zero flat paper quads!)."""
    uv_layer = bm.loops.layers.uv.verify()
    chord_vec = tip - root
    rings = []
    for i in range(segs + 1):
        t = i / float(segs)
        # Graceful parabolic feather arch + gentle upward wingtip curl near the tip
        arch = math.sin(t * math.pi) * camber_z + (t ** 2.6) * (camber_z * 0.45)
        c = root + chord_vec * t + up_axis * arch
        # Tapered organic feather vane width profile (widest at t ~ 0.35, pointed tip)
        if t < 0.35:
            w = width_root + (width_mid - width_root) * (t / 0.35)
        else:
            u = (t - 0.35) / 0.65
            w = max(0.0025, width_mid * (1.0 - (u ** 1.45)))
        th = max(0.0018, thickness * (1.0 - 0.72 * t))
        # Diamond-cambered 4-point airfoil cross-section around feather rachis
        pts = [
            c + side_axis * (w * 0.5),
            c + up_axis * (th * 0.65),
            c - side_axis * (w * 0.5),
            c - up_axis * (th * 0.35),
        ]
        rings.append([bm.verts.new(p) for p in pts])

    for i in range(segs):
        v0 = i / float(segs)
        v1 = (i + 1) / float(segs)
        for s in range(4):
            sn = (s + 1) % 4
            u0 = s / 4.0
            u1 = (s + 1) / 4.0
            f = bm.faces.new((rings[i][s], rings[i][sn], rings[i + 1][sn], rings[i + 1][s]))
            f.material_index = mat_idx
            f.smooth = True
            for lp, uv in zip(f.loops, [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]):
                lp[uv_layer].uv = uv
    # Cap root & tip cleanly
    for cap_ring, flip in ((rings[0], True), (rings[-1], False)):
        verts = list(reversed(cap_ring)) if flip else cap_ring
        f = bm.faces.new(verts)
        f.material_index = mat_idx
        f.smooth = True
        for lp in f.loops:
            lp[uv_layer].uv = (0.5, 0.0 if flip else 1.0)


def add_cambered_wing_section(
    bm: bmesh.types.BMesh,
    side: float,
    span_start: float,
    span_len: float,
    n_span: int,
    lead_fn,
    chord_fn,
    z_fn,
    thick_fn,
    ebony_curve_fn,
):
    """Builds a solid closed cambered avian airfoil wing volume (upper + lower surface + rounded edges)."""
    uv_layer = bm.loops.layers.uv.verify()
    airfoil = [
        (0.00,  0.00),
        (0.18,  0.52),
        (0.46,  0.62),
        (0.76,  0.34),
        (1.00, -0.06),
        (0.74, -0.14),
        (0.42, -0.22),
        (0.16, -0.26),
    ]
    n_af = len(airfoil)
    rings = []
    for s in range(n_span):
        u = s / float(n_span - 1)
        wx = side * (span_start + u * span_len)
        wy_lead = lead_fn(u)
        chord = chord_fn(u)
        wz = z_fn(u)
        th = thick_fn(u)
        ring = []
        for cf, tf in airfoil:
            scallop = 0.0025 * math.sin(u * math.pi * 10.0) * (1.0 - abs(cf - 0.45)) if tf > 0 else 0.0
            py = wy_lead - cf * chord
            pz = wz + tf * th + scallop
            ring.append(bm.verts.new(Vector((wx, py, pz))))
        rings.append(ring)

    for s in range(n_span - 1):
        u0 = s / float(n_span - 1)
        u1 = (s + 1) / float(n_span - 1)
        u_mid = 0.5 * (u0 + u1)
        for k in range(n_af):
            kn = (k + 1) % n_af
            cf_mid = 0.5 * (airfoil[k][0] + airfoil[kn][0])
            mat_i = 1 if ebony_curve_fn(u_mid, cf_mid) else 0
            if side > 0:
                quad = (rings[s][k], rings[s + 1][k], rings[s + 1][kn], rings[s][kn])
            else:
                quad = (rings[s][k], rings[s][kn], rings[s + 1][kn], rings[s + 1][k])
            f = bm.faces.new(quad)
            f.material_index = mat_i
            f.smooth = True
            v0 = k / float(n_af)
            v1 = (k + 1) / float(n_af)
            for lp, uv in zip(f.loops, [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]):
                lp[uv_layer].uv = uv

    for idx_r, flip_base in ((0, True), (-1, False)):
        c_pos = sum((v.co for v in rings[idx_r]), Vector()) / float(n_af)
        cv = bm.verts.new(c_pos)
        flip = flip_base if side > 0 else (not flip_base)
        mat_cap = 1 if (idx_r == -1 and ebony_curve_fn(1.0, 0.5)) else 0
        for k in range(n_af):
            kn = (k + 1) % n_af
            tri = (cv, rings[idx_r][kn], rings[idx_r][k]) if flip else (cv, rings[idx_r][k], rings[idx_r][kn])
            f = bm.faces.new(tri)
            f.material_index = mat_cap
            f.smooth = True
            for lp in f.loops:
                lp[uv_layer].uv = (0.5, 0.5)


def finalize_child_mesh(bm: bmesh.types.BMesh, name: str, mats: list, parent_obj, location=(0.0, 0.0, 0.0)):
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    obj.parent = parent_obj
    obj.location = Vector(location)
    for m in mats:
        obj.data.materials.append(m)
    return obj


def build_jiangnan_white_crane():
    mat_ivory = make_pbr_mat(
        "CraneIvoryPlumage",
        tex_key="crane_plumage",
        metallic=0.01,
        roughness=0.66,
        double_sided=True,
    )
    mat_ebony = make_pbr_mat(
        "CraneEbonyFeathers",
        tex_key="crane_ebony_feather",
        base_color=(0.08, 0.088, 0.105, 1.0),
        metallic=0.06,
        roughness=0.44,
        double_sided=True,
    )
    mat_crown = make_pbr_mat(
        "CraneCrimsonCrown",
        base_color=(0.78, 0.10, 0.08, 1.0),
        metallic=0.02,
        roughness=0.46,
    )
    mat_beak = make_pbr_mat(
        "CraneGoldenBeak",
        base_color=(0.74, 0.62, 0.30, 1.0),
        metallic=0.06,
        roughness=0.40,
    )
    mats = [mat_ivory, mat_ebony, mat_crown, mat_beak]

    root = bpy.data.objects.new("M76_JiangnanWhiteCrane", None)
    bpy.context.scene.collection.objects.link(root)

    # --- 1. Sculpted Avian Body, Graceful Extended S-Neck, Crimson Crown, Beak & Trailing Legs ---
    bm_body = bmesh.new()
    body_pts = [
        Vector((0.0, -0.44, -0.015)),  # rump/tail socket
        Vector((0.0, -0.29,  0.002)),  # lower back
        Vector((0.0, -0.10,  0.014)),  # broad muscular breast/keel
        Vector((0.0,  0.10,  0.018)),  # forward sternum
        Vector((0.0,  0.24,  0.032)),  # lower neck base
        Vector((0.0,  0.37,  0.048)),  # graceful S-neck rise
        Vector((0.0,  0.50,  0.062)),  # mid neck
        Vector((0.0,  0.61,  0.072)),  # upper neck curve
        Vector((0.0,  0.68,  0.078)),  # cranium / head
        Vector((0.0,  0.72,  0.076)),  # forehead taper
    ]
    body_rad = [
        (0.048, 0.036),
        (0.104, 0.090),
        (0.145, 0.122),
        (0.126, 0.108),
        (0.056, 0.054),
        (0.038, 0.038),
        (0.032, 0.032),
        (0.030, 0.031),
        (0.042, 0.038),
        (0.026, 0.024),
    ]
    add_tube(bm_body, body_pts, body_rad, sides=16, mat_idx=0, u_scale=1.4, v_scale=2.6)

    # Authentic Red-Crowned Crane black neck-throat band wrapping mid-to-upper neck
    add_tube(
        bm_body,
        [
            Vector((0.0, 0.34, 0.036)),
            Vector((0.0, 0.46, 0.049)),
            Vector((0.0, 0.57, 0.061)),
            Vector((0.0, 0.64, 0.066)),
        ],
        [(0.036, 0.032), (0.033, 0.030), (0.031, 0.028), (0.028, 0.025)],
        sides=12,
        mat_idx=1,
    )

    # Signature Crimson Crown Patch (`丹顶`) perched clearly atop cranium
    add_tube(
        bm_body,
        [Vector((0.0, 0.645, 0.106)), Vector((0.0, 0.682, 0.114)), Vector((0.0, 0.715, 0.106))],
        [(0.020, 0.013), (0.031, 0.017), (0.016, 0.010)],
        sides=10,
        mat_idx=2,
    )

    # Glossy obsidian eyes
    for side in (-1.0, 1.0):
        ec = Vector((side * 0.034, 0.692, 0.084))
        add_tube(
            bm_body,
            [ec - Vector((0.0, 0.008, 0.0)), ec, ec + Vector((0.0, 0.008, 0.0))],
            [(0.006, 0.006), (0.010, 0.010), (0.006, 0.006)],
            sides=8,
            mat_idx=1,
        )

    # Long slender golden-olive dagger beak facing +Y (Bevy -Z!)
    add_tube(
        bm_body,
        [
            Vector((0.0, 0.710, 0.075)),
            Vector((0.0, 0.805, 0.072)),
            Vector((0.0, 0.905, 0.068)),
        ],
        [(0.021, 0.018), (0.012, 0.011), (0.0025, 0.0025)],
        sides=10,
        mat_idx=3,
    )

    # Layered dorsal ebony tertial bustle plumes sweeping gracefully over the lower back
    for ti in range(-3, 4):
        frac = ti / 3.0
        root_p = Vector((frac * 0.068, -0.22 - abs(frac) * 0.03, 0.052 - abs(frac) * 0.014))
        tip_p = Vector((frac * 0.115, -0.50 - (1.0 - abs(frac)) * 0.05, 0.012 - abs(frac) * 0.018))
        add_feather_blade(
            bm_body,
            root_p,
            tip_p,
            width_root=0.046,
            width_mid=0.054,
            thickness=0.012,
            camber_z=0.026,
            side_axis=Vector((1.0, 0.0, 0.0)),
            up_axis=Vector((0.0, 0.0, 1.0)),
            mat_idx=1,
            segs=5,
        )

    # Trailing slender dark-ebony crane legs & folded three-toed feet
    for side in (-1.0, 1.0):
        add_tube(
            bm_body,
            [
                Vector((side * 0.048, -0.28, -0.068)),
                Vector((side * 0.044, -0.54, -0.076)),
                Vector((side * 0.038, -0.82, -0.082)),
            ],
            [(0.013, 0.013), (0.009, 0.009), (0.0075, 0.0075)],
            sides=8,
            mat_idx=1,
        )
        # Subtle trailing folded toes
        for toe_dx in (-0.012, 0.0, 0.012):
            add_tube(
                bm_body,
                [
                    Vector((side * 0.038, -0.81, -0.082)),
                    Vector((side * 0.038 + toe_dx, -0.89, -0.086)),
                ],
                [(0.005, 0.004), (0.002, 0.002)],
                sides=5,
                mat_idx=1,
            )

    finalize_child_mesh(bm_body, "CraneBody", mats, root, (0.0, 0.0, 0.0))

    # --- 2. Articulated Sculpted Fan Tail (`CraneTailFan`) ---
    bm_tail = bmesh.new()
    for ti in range(-4, 5):
        frac = ti / 4.0
        ang = frac * 0.42
        length = 0.30 - abs(frac) * 0.045
        tip_p = Vector((math.sin(ang) * length, -math.cos(ang) * length, -0.018 + abs(frac) * 0.008))
        side_ax = Vector((math.cos(ang), math.sin(ang), 0.0))
        add_feather_blade(
            bm_tail,
            Vector((frac * 0.025, 0.0, 0.0)),
            tip_p,
            width_root=0.036,
            width_mid=0.048,
            thickness=0.009,
            camber_z=0.014,
            side_axis=side_ax,
            up_axis=Vector((0.0, 0.0, 1.0)),
            mat_idx=1 if abs(ti) >= 2 else 0,
            segs=5,
        )
    finalize_child_mesh(bm_tail, "CraneTailFan", mats, root, (0.0, -0.34, -0.010))

    # --- 3. Articulated Cambered Inner & Outer Wings (`CraneWingInner_L/R` -> `CraneWingOuter_L/R`) ---
    shoulder_x = 0.095
    shoulder_y = 0.055
    shoulder_z = 0.030
    inner_span = 0.45
    wrist_y_off = 0.045
    wrist_z_off = 0.068
    outer_span = 0.44

    for side, tag in ((-1.0, "L"), (1.0, "R")):
        # Inner wing (shoulder -> wrist/carpal joint): thick cambered ivory airfoil + overlapping scalloped secondaries
        bm_in = bmesh.new()
        add_cambered_wing_section(
            bm_in,
            side=side,
            span_start=-0.035,         # overlap gently inside torso shoulder so flapping never reveals a gap!
            span_len=inner_span + 0.055,
            n_span=12,
            lead_fn=lambda u: 0.11 + 0.055 * math.sin(u * math.pi * 0.72),
            chord_fn=lambda u: 0.39 - 0.070 * u,
            z_fn=lambda u: wrist_z_off * (max(0.0, u) ** 0.92),
            thick_fn=lambda u: 0.054 * (1.0 - 0.30 * u),
            ebony_curve_fn=lambda u, cf: cf >= (0.98 - 0.44 * max(0.0, (u - 0.25) / 0.75)),
        )
        # 11 closely overlapping curved scalloped secondary flight feathers along inner wing trailing edge
        for si in range(11):
            su = (si + 0.5) / 11.0
            sx = side * (0.015 + su * (inner_span - 0.02))
            sy_lead = 0.11 + 0.055 * math.sin(su * math.pi * 0.72)
            chord = 0.39 - 0.070 * su
            sz = wrist_z_off * (su ** 0.92)
            f_root = Vector((sx, sy_lead - chord * 0.62, sz - 0.002))
            f_tip = Vector((sx + side * 0.014, sy_lead - chord - 0.058 - 0.014 * math.sin(su * math.pi), sz - 0.014))
            add_feather_blade(
                bm_in,
                f_root,
                f_tip,
                width_root=0.074,
                width_mid=0.078,
                thickness=0.010,
                camber_z=0.012,
                side_axis=Vector((1.0, 0.0, 0.0)),
                up_axis=Vector((0.0, 0.0, 1.0)),
                mat_idx=1 if su >= 0.34 else 0,
                segs=5,
            )
        inner_obj = finalize_child_mesh(
            bm_in,
            f"CraneWingInner_{tag}",
            mats,
            root,
            (side * shoulder_x, shoulder_y, shoulder_z),
        )

        # Outer wing (wrist -> feathered wingtip): overlaps wrist joint by 0.03 m so flexing has zero crack!
        bm_out = bmesh.new()
        add_cambered_wing_section(
            bm_out,
            side=side,
            span_start=-0.030,
            span_len=outer_span + 0.030,
            n_span=10,
            lead_fn=lambda u: 0.115 - 0.170 * (u ** 1.35),
            chord_fn=lambda u: 0.320 * (1.0 - 0.64 * (u ** 1.2)),
            z_fn=lambda u: 0.030 * math.sin(u * math.pi * 0.75) + 0.045 * (u ** 1.9),
            thick_fn=lambda u: 0.038 * (1.0 - 0.68 * u),
            ebony_curve_fn=lambda u, cf: (u >= 0.42) or (cf >= (0.56 - 0.65 * u)),
        )
        # 7 individually sculpted fanned & up-curled ebony primary pinion feathers (`初级飞羽`)
        for fi in range(7):
            ft = fi / 6.0
            base_u = 0.90 - ft * 0.40
            bx = side * (base_u * outer_span)
            by = (0.115 - 0.170 * (base_u ** 1.35)) - (0.320 * (1.0 - 0.64 * (base_u ** 1.2))) * (0.28 + 0.46 * ft)
            bz = 0.030 * math.sin(base_u * math.pi * 0.75) + 0.045 * (base_u ** 1.9)
            sweep_ang = -0.05 - ft * 0.88
            plen = 0.33 - ft * 0.055
            tip_vec = Vector((
                side * plen * math.cos(sweep_ang),
                plen * math.sin(sweep_ang),
                0.078 * (1.0 - ft * 0.70),
            ))
            f_dir = tip_vec.normalized()
            up_ax = Vector((0.0, 0.0, 1.0))
            side_ax = f_dir.cross(up_ax).normalized()
            add_feather_blade(
                bm_out,
                Vector((bx, by, bz)),
                Vector((bx, by, bz)) + tip_vec,
                width_root=0.048,
                width_mid=0.054,
                thickness=0.0085,
                camber_z=0.022 * (1.0 - 0.35 * ft),
                side_axis=side_ax,
                up_axis=up_ax,
                mat_idx=1,
                segs=6,
            )

        finalize_child_mesh(
            bm_out,
            f"CraneWingOuter_{tag}",
            mats,
            inner_obj,
            (side * inner_span, wrist_y_off, wrist_z_off),
        )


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
    parser = argparse.ArgumentParser(description="Bake M76 Celestial VFX & Song Wildlife GLBs via Blender")
    parser.add_argument(
        "--only",
        choices=[name for name, _ in ASSET_SPECS],
        default=None,
        help="Bake only a single asset without touching sibling GLBs or the manifest.",
    )
    args = parser.parse_args()

    blender_exe = resolve_blender_exe()
    if not blender_exe.exists():
        print(f"ERROR: Blender not found at {blender_exe}", file=sys.stderr)
        return 1
    global BLENDER_EXE
    BLENDER_EXE = blender_exe

    t_start = time.perf_counter()
    MODELS_DIR.mkdir(parents=True, exist_ok=True)
    generate_pbr_kit()
    worker_py = TEX_CACHE_DIR / "m76_worker.py"
    worker_py.write_text(WORKER_SCRIPT, encoding="utf-8")

    selected = [sp for sp in ASSET_SPECS if args.only is None or sp[0] == args.only]
    results: dict[str, dict] = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=min(3, len(selected))) as pool:
        futs = [pool.submit(bake_one, sp, worker_py) for sp in selected]
        for fut in concurrent.futures.as_completed(futs):
            name, info = fut.result()
            results[name] = info
            print(
                f"  [OK] {name}: {info['bytes']/1024:.1f} KiB | {info['tris']} tris | "
                f"ext={info['extent_xyz_m']}m | tangents={info['has_tangents']} | {info['wall_s']}s"
            )

    if args.only is None:
        manifest = {
            "milestone": "M76",
            "wall_s": round(time.perf_counter() - t_start, 2),
            "assets": results,
        }
        MANIFEST_PATH.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
        print(f"[m76_bakery] ALL 3 GLBs baked in {manifest['wall_s']}s -> {MANIFEST_PATH}")
    else:
        print(f"[m76_bakery] Baked {args.only} in {round(time.perf_counter() - t_start, 2)}s")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
