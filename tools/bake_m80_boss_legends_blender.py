#!/usr/bin/env python3
"""
M80 Parallel Blender 5.3.0 Wuxia Legend Bosses & Sekiro/Wukong ACT VFX GLB Bakery
for 行者江湖 (Jianghu).

Bakes 3 museum-grade sculpted PBR GLBs (`rust/assets/models/m80_boss_legends/`):
  1. m80_xiongba_sanfen_sphere.glb  — Fengyun Xiongba `三分归元气` Tri-Element Sovereign Singularity (dia ~ 3.40 m)
  2. m80_perilous_kanji_seal.glb    — Sekiro/Wuxia Crimson-Gold `危` Perilous Attack Crest Seal (span ~ 1.55 m)
  3. m80_boss_legend_crown_aura.glb — Sovereign Wuxia Grandmaster Floating Back-Halo Wheel (dia ~ 2.35 m)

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
MODELS_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m80_boss_legends"
BLENDER_EXE = Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe")
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m80_boss_legends_tex_cache")
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m80_boss_legends_manifest.json"

MAX_BYTES_PER_GLB = 1_900 * 1024
MAX_TRIS_PER_GLB = 28_000

ASSET_SPECS: list[tuple[str, Path]] = [
    ("m80_xiongba_sanfen_sphere", MODELS_DIR / "m80_xiongba_sanfen_sphere.glb"),
    ("m80_perilous_kanji_seal", MODELS_DIR / "m80_perilous_kanji_seal.glb"),
    ("m80_boss_legend_crown_aura", MODELS_DIR / "m80_boss_legend_crown_aura.glb"),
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

    # 1. Tri-Element Sovereign Qi Bronze/Jade Swirl (Xiongba `三分归元气`)
    swirl = 0.5 + 0.5 * np.sin((xx * 10.0 + yy * 6.0 + 0.4 * np.sin(yy * 8.0 * math.tau)) * math.tau)
    vein = np.exp(-((np.sin((xx * 6.0 - yy * 9.0) * math.pi)) ** 2) * 14.0)
    h_san = np.clip(0.32 + 0.44 * swirl + 0.24 * vein, 0.0, 1.0)
    r_s = 0.24 + 0.68 * vein + 0.14 * swirl
    g_s = 0.54 + 0.34 * swirl + 0.18 * vein
    b_s = 0.66 + 0.26 * (1.0 - vein)
    save_pair("sanfen_qi_swirl", np.stack([r_s, g_s, b_s], axis=-1), h_san, 4.6)

    # 2. Forged Crimson-Gold Perilous Lacquer & Embossed Iron (`危`)
    grain = 0.5 + 0.5 * np.sin((xx * 24.0 + yy * 14.0) * math.tau) * np.cos((xx * 12.0 - yy * 20.0) * math.tau)
    h_per = np.clip(0.38 + 0.42 * grain, 0.0, 1.0)
    r_p = 0.88 + 0.10 * grain
    g_p = 0.12 + 0.10 * grain
    b_p = 0.09 + 0.05 * grain
    save_pair("perilous_crimson_lacquer", np.stack([r_p, g_p, b_p], axis=-1), h_per, 3.8)

    # 3. Sovereign Antique Gold Filigree Wheel (`天罡战环`)
    fili = 0.5 + 0.5 * np.sin(xx * 28.0 * math.tau) * np.sin(yy * 20.0 * math.tau)
    h_hl = np.clip(0.30 + 0.52 * fili, 0.0, 1.0)
    r_h = 0.82 + 0.16 * fili
    g_h = 0.60 + 0.22 * fili
    b_h = 0.18 + 0.10 * fili
    save_pair("boss_halo_gold", np.stack([r_h, g_h, b_h], axis=-1), h_hl, 4.8)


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
    metallic=0.2,
    roughness=0.35,
    emission=(0.0, 0.0, 0.0, 1.0),
    emission_strength=0.0,
    alpha=1.0,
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
    bsdf.inputs["Alpha"].default_value = alpha
    if emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = emission
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    if alpha < 0.999:
        mat.blend_method = "BLEND"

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
            w = v.z * 0.5 + 0.5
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


def add_tilted_ring(bm, major_r: float, minor_r: float, seg_u: int, seg_v: int, rot_mat: Matrix, mat_idx: int, wave_amp=0.0):
    v_rings = []
    for i in range(seg_u):
        th = i * math.tau / seg_u
        c_th, s_th = math.cos(th), math.sin(th)
        r_loc = major_r + wave_amp * math.sin(th * 6.0)
        ring = []
        for j in range(seg_v):
            ph = j * math.tau / seg_v
            rr = r_loc + minor_r * math.cos(ph)
            zz = minor_r * math.sin(ph)
            p = rot_mat @ Vector((rr * c_th, rr * s_th, zz))
            ring.append(bm.verts.new(p))
        v_rings.append(ring)
    for i in range(seg_u):
        a = v_rings[i]
        b = v_rings[(i + 1) % seg_u]
        for j in range(seg_v):
            j2 = (j + 1) % seg_v
            try:
                f = bm.faces.new((a[j], a[j2], b[j2], b[j]))
                f.material_index = mat_idx
            except ValueError:
                pass


def build_xiongba_sanfen_sphere():
    """
    M80 Fengyun Xiongba `三分归元气` Tri-Element Sovereign Singularity Sphere:
    3 sculpted interlocked orbital Qi-rings (Frost Sapphire `天霜`, Jade Cloud `排云`, Storm Gold `风神`)
    revolving around a faceted golden-jade meridian core + 6 floating Bagua seal spikes!
    Diameter ~ 3.40 m.
    """
    mat_core = make_pbr_mat(
        "M80_SanfenCore",
        tex_stem="sanfen_qi_swirl",
        base_color=(0.94, 0.78, 0.30, 0.92),
        metallic=0.72,
        roughness=0.16,
        emission=(0.96, 0.72, 0.22, 1.0),
        emission_strength=1.55,
        alpha=0.92,
    )
    mat_frost = make_pbr_mat(
        "M80_SanfenFrostRing",
        base_color=(0.30, 0.76, 1.0, 1.0),
        metallic=0.45,
        roughness=0.14,
        emission=(0.24, 0.74, 1.0, 1.0),
        emission_strength=1.85,
    )
    mat_cloud = make_pbr_mat(
        "M80_SanfenCloudRing",
        base_color=(0.24, 0.92, 0.78, 1.0),
        metallic=0.52,
        roughness=0.16,
        emission=(0.18, 0.88, 0.72, 1.0),
        emission_strength=1.75,
    )
    mat_wind = make_pbr_mat(
        "M80_SanfenWindGold",
        tex_stem="boss_halo_gold",
        base_color=(0.98, 0.74, 0.20, 1.0),
        metallic=0.90,
        roughness=0.20,
        emission=(1.0, 0.72, 0.16, 1.0),
        emission_strength=1.65,
    )

    bm = bmesh.new()

    # 1. Central Faceted Singularity Core (dia ~ 1.15 m)
    ret = bmesh.ops.create_icosphere(bm, subdivisions=2, radius=0.58)
    for v in ret["verts"]:
        for f in v.link_faces:
            f.material_index = 0

    # 2. Three interlocked Tri-Element Rings (`天霜拳` / `排云掌` / `风神腿`) at 60-deg harmonic angles!
    add_tilted_ring(bm, 1.56, 0.095, 44, 8, Matrix.Rotation(math.radians(28.0), 4, "X"), mat_idx=1, wave_amp=0.08)
    add_tilted_ring(bm, 1.56, 0.095, 44, 8, Matrix.Rotation(math.radians(60.0), 4, "Z") @ Matrix.Rotation(math.radians(-52.0), 4, "X"), mat_idx=2, wave_amp=0.08)
    add_tilted_ring(bm, 1.56, 0.095, 44, 8, Matrix.Rotation(math.radians(120.0), 4, "Z") @ Matrix.Rotation(math.radians(56.0), 4, "Y"), mat_idx=3, wave_amp=0.08)

    # 3. Inner engraved equatorial gyroscope band + 8 golden seal nodes
    add_tilted_ring(bm, 1.06, 0.055, 36, 6, Matrix.Identity(4), mat_idx=3, wave_amp=0.0)
    for k in range(8):
        th = k * math.tau / 8.0
        pos = Vector((1.06 * math.cos(th), 1.06 * math.sin(th), 0.0))
        r_node = bmesh.ops.create_icosphere(bm, subdivisions=1, radius=0.11, matrix=Matrix.Translation(pos))
        for v in r_node["verts"]:
            for f in v.link_faces:
                f.material_index = 3

    finalize_mesh(bm, "M80_XiongbaSanfenSphere", [mat_core, mat_frost, mat_cloud, mat_wind])


def build_perilous_kanji_seal():
    """
    M80 Sekiro/Wuxia Crimson-Gold `危` Perilous Attack Crest Seal (vertical facing Y, span ~ 1.55 m):
    Sculpted ring halo with 8 radial flame-spear tips + bold 3D calligraphic `危` sigil bars inside.
    """
    mat_crimson = make_pbr_mat(
        "M80_PerilousCrimson",
        tex_stem="perilous_crimson_lacquer",
        base_color=(0.96, 0.12, 0.10, 1.0),
        metallic=0.35,
        roughness=0.24,
        emission=(1.0, 0.14, 0.10, 1.0),
        emission_strength=2.6,
    )
    mat_gold = make_pbr_mat(
        "M80_PerilousGoldTrim",
        tex_stem="boss_halo_gold",
        base_color=(0.98, 0.78, 0.24, 1.0),
        metallic=0.92,
        roughness=0.18,
        emission=(1.0, 0.76, 0.20, 1.0),
        emission_strength=1.9,
    )

    bm = bmesh.new()

    # Vertical warning ring in XZ plane (stands upright in Bevy XY plane!)
    rot_vertical = Matrix.Rotation(math.radians(90.0), 4, "X")
    add_tilted_ring(bm, 0.64, 0.052, 32, 6, rot_vertical, mat_idx=0, wave_amp=0.0)
    add_tilted_ring(bm, 0.54, 0.025, 28, 6, rot_vertical, mat_idx=1, wave_amp=0.0)

    # 8 radial warning dagger-tips around the ring
    for k in range(8):
        th = k * math.tau / 8.0
        dir_r = Vector((math.cos(th), 0.0, math.sin(th)))
        dir_t = Vector((-math.sin(th), 0.0, math.cos(th)))
        p0 = dir_r * 0.62
        p1 = dir_r * (0.82 if k % 2 == 0 else 0.74)
        r0 = [p0 + dir_t * 0.055 + Vector((0, 0.032, 0)), p0 - dir_t * 0.055 + Vector((0, 0.032, 0)),
              p0 - dir_t * 0.055 - Vector((0, 0.032, 0)), p0 + dir_t * 0.055 - Vector((0, 0.032, 0))]
        r1 = [p1 + Vector((0, 0.008, 0)), p1 - Vector((0, 0.008, 0)),
              p1 - Vector((0, 0.008, 0)), p1 + Vector((0, 0.008, 0))]
        add_loft_tube(bm, [r0, r1], mat_idx=1, close_u=True, cap_ends=True)

    # Bold sculpted calligraphic `危` glyph strokes inside the ring (X = horiz, Z = vertical in Blender!)
    def add_stroke(p0: tuple[float, float], p1: tuple[float, float], w=0.048, mat_idx=0):
        a = Vector((p0[0], 0.0, p0[1]))
        b = Vector((p1[0], 0.0, p1[1]))
        d = (b - a).normalized()
        n = Vector((-d.z, 0.0, d.x))
        depth = Vector((0.0, 0.042, 0.0))
        r0 = [a + n * w + depth, a - n * w + depth, a - n * w - depth, a + n * w - depth]
        r1 = [b + n * (w * 0.85) + depth, b - n * (w * 0.85) + depth,
              b - n * (w * 0.85) - depth, b + n * (w * 0.85) - depth]
        add_loft_tube(bm, [r0, r1], mat_idx=mat_idx, close_u=True, cap_ends=True)

    # Stylized readable `危` strokes (top hook, cliff roof, sweeping left cliff, lower radical `厄`)
    add_stroke((-0.02, 0.42), (-0.18, 0.24), 0.042, 0)
    add_stroke((-0.02, 0.38), (0.20, 0.36), 0.042, 0)
    add_stroke((0.20, 0.36), (0.04, 0.20), 0.040, 0)
    add_stroke((-0.26, 0.16), (0.28, 0.16), 0.048, 0)
    add_stroke((-0.24, 0.16), (-0.32, -0.36), 0.046, 0)
    add_stroke((-0.08, -0.02), (0.22, -0.02), 0.040, 1)
    add_stroke((0.22, -0.02), (0.18, -0.22), 0.038, 1)
    add_stroke((-0.08, -0.02), (-0.08, -0.34), 0.042, 0)
    add_stroke((-0.08, -0.34), (0.28, -0.34), 0.044, 0)

    finalize_mesh(bm, "M80_PerilousKanjiSeal", [mat_crimson, mat_gold])


def build_boss_legend_crown_aura():
    """
    M80 Sovereign Wuxia Grandmaster Floating Back-Halo Wheel (`宗师天罡战环`, dia ~ 2.35 m):
    Vertical gilded bronze-and-jade battle halo positioned behind legendary bosses' shoulders
    with 12 carved lotus-flame blades & 4 jade cardinal jewels (Black Myth: Wukong / classical Song deity aura).
    """
    mat_gold = make_pbr_mat(
        "M80_HaloAntiqueGold",
        tex_stem="boss_halo_gold",
        base_color=(0.88, 0.66, 0.20, 1.0),
        metallic=0.92,
        roughness=0.22,
        emission=(0.94, 0.68, 0.16, 1.0),
        emission_strength=0.85,
    )
    mat_jade = make_pbr_mat(
        "M80_HaloCelestialJade",
        tex_stem="sanfen_qi_swirl",
        base_color=(0.26, 0.84, 0.74, 1.0),
        metallic=0.35,
        roughness=0.16,
        emission=(0.22, 0.82, 0.70, 1.0),
        emission_strength=1.25,
    )

    bm = bmesh.new()
    rot_vertical = Matrix.Rotation(math.radians(90.0), 4, "X")
    # Outer & inner filigree bronze rings (vertical in Bevy XY plane!)
    add_tilted_ring(bm, 0.94, 0.046, 40, 8, rot_vertical, mat_idx=0, wave_amp=0.0)
    add_tilted_ring(bm, 0.76, 0.026, 36, 6, rot_vertical, mat_idx=1, wave_amp=0.0)

    # 12 sculpted radial lotus-flame blades crowning the outer rim (total dia ~ 2.36 m)
    for k in range(12):
        th = k * math.tau / 12.0
        dir_r = Vector((math.cos(th), 0.0, math.sin(th)))
        dir_t = Vector((-math.sin(th), 0.0, math.cos(th)))
        rings = []
        for s_i, (r_off, w, d) in enumerate(((0.92, 0.075, 0.034), (1.06, 0.092, 0.028), (1.18, 0.012, 0.008))):
            ctr = dir_r * r_off + dir_t * (0.045 * (s_i / 2.0))
            rings.append([
                ctr + dir_t * w + Vector((0, d, 0)),
                ctr - dir_t * w + Vector((0, d, 0)),
                ctr - dir_t * w - Vector((0, d, 0)),
                ctr + dir_t * w - Vector((0, d, 0)),
            ])
        add_loft_tube(bm, rings, mat_idx=0 if k % 2 == 0 else 1, close_u=True, cap_ends=True)

    # 4 cardinal carved jade bosses along the rim
    for k in range(4):
        th = k * math.tau / 4.0
        pos = Vector((0.86 * math.cos(th), 0.0, 0.86 * math.sin(th)))
        ret = bmesh.ops.create_icosphere(bm, subdivisions=1, radius=0.088, matrix=Matrix.Translation(pos))
        for v in ret["verts"]:
            for f in v.link_faces:
                f.material_index = 1

    finalize_mesh(bm, "M80_BossLegendCrownAura", [mat_gold, mat_jade])


clear_scene()
if asset_name == "m80_xiongba_sanfen_sphere":
    build_xiongba_sanfen_sphere()
elif asset_name == "m80_perilous_kanji_seal":
    build_perilous_kanji_seal()
elif asset_name == "m80_boss_legend_crown_aura":
    build_boss_legend_crown_aura()
else:
    raise RuntimeError(f"Unknown M80 asset: {asset_name}")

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
print(f"[m80_bakery] exported {asset_name} -> {out_path}")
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
    worker_py = TEX_CACHE_DIR / "m80_worker.py"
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
        "milestone": "M80",
        "wall_s": round(time.perf_counter() - t_start, 2),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    print(f"[m80_bakery] ALL 3 GLBs baked in {manifest['wall_s']}s -> {MANIFEST_PATH}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
