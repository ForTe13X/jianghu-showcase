#!/usr/bin/env python3
"""
M79 Parallel Blender 5.3.0 Wuxia Ultimates Wave 2 GLB Bakery
for 行者江湖 (Jianghu).

Bakes 3 museum-grade sculpted PBR GLBs (`rust/assets/models/m79_wuxia_wave2/`):
  1. m79_golden_buddha_bell.glb   — Carved Song cast-bronze Shaolin temple bell (`达摩金钟掌`, H ~ 4.60 m, dia ~ 3.45 m)
  2. m79_frost_crystal_lotus.glb  — 3-tier 24-petal faceted Emei glacial frost lotus (`冰魄广寒莲`, dia ~ 4.15 m, H ~ 2.65 m)
  3. m79_jade_flying_sword.glb    — Forged Song Longquan jade-gold flying Jian (`万剑归宗`, L ~ 2.15 m, tip at +Y Blender -> -Z Bevy)

All meshes carry tangent-space normal maps, clean UVs, real metric scales, and zero disk writes to C:/D:.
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
MODELS_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m79_wuxia_wave2"
BLENDER_EXE = Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe")
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m79_wuxia_wave2_tex_cache")
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m79_wuxia_wave2_manifest.json"

MAX_BYTES_PER_GLB = 1_900 * 1024
MAX_TRIS_PER_GLB = 28_000

ASSET_SPECS: list[tuple[str, Path]] = [
    ("m79_golden_buddha_bell", MODELS_DIR / "m79_golden_buddha_bell.glb"),
    ("m79_frost_crystal_lotus", MODELS_DIR / "m79_frost_crystal_lotus.glb"),
    ("m79_jade_flying_sword", MODELS_DIR / "m79_jade_flying_sword.glb"),
]


def generate_pbr_kit() -> None:
    """Pre-bakes 512px PBR albedo + 256px Scharr normal maps for bronze bell, frost crystal, and jade sword."""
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

    # 1. Engraved Song Temple-Bell Gilded Bronze (sutra bands + hammered bronze patina + gold relief highlights)
    band = (np.sin(yy * 14.0 * math.tau) > 0.45).astype(np.float32)
    glyph = 0.5 + 0.5 * np.sin(xx * 32.0 * math.tau) * np.cos(yy * 28.0 * math.tau)
    hammer = 0.5 + 0.5 * np.sin((xx * 21.0 + yy * 13.0) * math.tau) * np.cos((xx * 17.0 - yy * 19.0) * math.tau)
    relief = np.clip(band * (0.45 + 0.55 * glyph), 0.0, 1.0)
    h_bell = np.clip(0.32 + 0.42 * relief + 0.14 * hammer, 0.0, 1.0)
    r_b = 0.72 + 0.24 * relief + 0.04 * hammer
    g_b = 0.52 + 0.24 * relief + 0.04 * hammer
    b_b = 0.14 + 0.10 * relief + 0.03 * hammer
    save_pair("shaolin_bell_bronze", np.stack([r_b, g_b, b_b], axis=-1), h_bell, 5.0)

    # 2. Emei Glacial Frost-Crystal Petals (faceted ice veins + crystalline refraction striations)
    vein = 0.5 + 0.5 * np.sin((xx * 18.0 + 0.12 * np.sin(yy * 12.0 * math.tau)) * math.tau)
    facet = np.abs(np.sin((xx * 9.0 + yy * 7.0) * math.pi))
    tip_glow = np.clip(yy ** 1.2, 0.0, 1.0)
    h_ice = np.clip(0.28 + 0.36 * facet + 0.26 * vein + 0.10 * tip_glow, 0.0, 1.0)
    r_i = 0.52 + 0.36 * tip_glow + 0.10 * vein
    g_i = 0.84 + 0.14 * tip_glow + 0.02 * facet
    b_i = 0.96 + 0.04 * facet
    save_pair("emei_frost_crystal", np.stack([r_i, g_i, b_i], axis=-1), h_ice, 4.4)

    # 3. Longquan Celadon-Jade Folded Steel Jian Blade (folded Damascus water ripples + jade Qi sheen)
    wave = 0.5 + 0.5 * np.sin((yy * 24.0 + 0.55 * np.sin(xx * 6.0 * math.tau)) * math.tau)
    ridge = np.exp(-((xx - 0.5) / 0.08) ** 2)
    h_sw = np.clip(0.35 + 0.25 * wave + 0.35 * ridge, 0.0, 1.0)
    r_w = 0.24 + 0.22 * wave + 0.42 * ridge
    g_w = 0.76 + 0.14 * wave + 0.10 * ridge
    b_w = 0.68 + 0.14 * wave + 0.14 * ridge
    save_pair("longquan_jade_blade", np.stack([r_w, g_w, b_w], axis=-1), h_sw, 3.8)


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
    metallic=0.1,
    roughness=0.45,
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


def assign_cyl_uv(bm, scale_u=1.0, scale_v=1.0):
    uv_layer = bm.loops.layers.uv.verify()
    for f in bm.faces:
        for lp in f.loops:
            v = lp.vert.co
            u = (math.atan2(v.y, v.x) / math.tau + 0.5) * scale_u
            w = v.z * scale_v
            lp[uv_layer].uv = (u, w)


def finalize_mesh(bm, name: str, mats: list):
    bmesh.ops.triangulate(bm, faces=bm.faces)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    assign_cyl_uv(bm, 1.0, 0.5)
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
    v_rings = []
    for ring in rings:
        v_rings.append([bm.verts.new(p) for p in ring])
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


def add_torus_ring(bm, center: Vector, major_r: float, minor_r: float, seg_u: int, seg_v: int, mat_idx: int, axis="Z"):
    rings = []
    for i in range(seg_u):
        th = i * math.tau / seg_u
        c_th, s_th = math.cos(th), math.sin(th)
        ring = []
        for j in range(seg_v):
            ph = j * math.tau / seg_v
            rr = major_r + minor_r * math.cos(ph)
            zz = minor_r * math.sin(ph)
            if axis == "Z":
                p = center + Vector((rr * c_th, rr * s_th, zz))
            elif axis == "Y":
                p = center + Vector((rr * c_th, zz, rr * s_th))
            else:
                p = center + Vector((zz, rr * c_th, rr * s_th))
            ring.append(p)
        rings.append(ring)
    rings.append(rings[0])
    # Connect without duplicating verts on seam
    v_rings = [[bm.verts.new(p) for p in r] for r in rings[:-1]]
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


def build_golden_buddha_bell():
    """
    M79 `少林寺 · 达摩金钟掌`: Carved hollow Song cast-bronze temple bell (`梵钟`)
    with 8-lobe lotus-scalloped rim, carved sutra bands, 8 vertical pagoda ribs,
    32 shoulder bosses (`乳钉`), twin dragon `蒲牢` hanging finial, and glowing golden
    Buddha halo crown. Height = 4.60 m, base dia = 3.45 m, y_min = 0.0 m.
    """
    mat_bronze = make_pbr_mat(
        "M79_BellBronze",
        tex_stem="shaolin_bell_bronze",
        base_color=(0.76, 0.52, 0.16, 1.0),
        metallic=0.90,
        roughness=0.28,
        emission=(0.88, 0.58, 0.12, 1.0),
        emission_strength=0.32,
        uv_scale=(2.0, 1.5),
    )
    mat_gold_glow = make_pbr_mat(
        "M79_BellGoldGlow",
        base_color=(0.98, 0.78, 0.28, 1.0),
        metallic=0.94,
        roughness=0.20,
        emission=(1.0, 0.76, 0.22, 1.0),
        emission_strength=1.25,
    )
    mat_lotus_seal = make_pbr_mat(
        "M79_BellLotusSeal",
        base_color=(0.86, 0.62, 0.18, 0.86),
        metallic=0.82,
        roughness=0.24,
        emission=(0.96, 0.66, 0.14, 1.0),
        emission_strength=0.75,
        alpha=0.86,
    )

    bm = bmesh.new()

    # 1. Hollow open-lattice Song Temple Bell shell:
    #    8 sculpted lotus-arched vertical ribs + 5 heavy engraved horizontal sutra hoop bands
    #    so the hero stays crisply visible inside the gilded bronze sanctuary bell!
    n_seg = 40
    # Horizontal profile rings (z, radius, half_thickness_z, radial_thickness, mat_idx)
    hoop_specs = [
        (0.18, 1.72, 0.11, 0.11, 0),   # Scalloped lotus lip rim
        (1.05, 1.54, 0.09, 0.09, 0),   # Lower sutra striking band
        (2.05, 1.38, 0.085, 0.085, 1), # Waist glowing golden mantra band
        (3.05, 1.16, 0.085, 0.085, 0), # Shoulder boss band
        (3.78, 0.82, 0.09, 0.09, 1),   # Crown dome collar
    ]
    for h_i, (hz, hr, hz_t, hr_t, mi) in enumerate(hoop_specs):
        rings = []
        for s_i in range(n_seg):
            th = s_i * math.tau / n_seg
            scallop = 0.075 * math.cos(th * 8.0) if h_i == 0 else 0.025 * math.cos(th * 8.0)
            r_loc = hr + scallop
            z_loc = hz + (0.065 * abs(math.sin(th * 4.0)) if h_i == 0 else 0.0)
            c, s = math.cos(th), math.sin(th)
            # 4-sided beveled octagonal band cross-section
            prof = [
                (r_loc - hr_t, z_loc - hz_t * 0.7),
                (r_loc + hr_t, z_loc - hz_t),
                (r_loc + hr_t * 1.15, z_loc),
                (r_loc + hr_t, z_loc + hz_t),
                (r_loc - hr_t, z_loc + hz_t * 0.7),
                (r_loc - hr_t * 1.05, z_loc),
            ]
            rings.append([Vector((pr * c, pr * s, pz)) for (pr, pz) in prof])
        v_rings = [[bm.verts.new(p) for p in r] for r in rings]
        n_p = len(v_rings[0])
        for i in range(n_seg):
            a = v_rings[i]
            b = v_rings[(i + 1) % n_seg]
            for j in range(n_p):
                j2 = (j + 1) % n_p
                try:
                    f = bm.faces.new((a[j], a[j2], b[j2], b[j]))
                    f.material_index = mi
                except ValueError:
                    pass

    # 2. 8 curved vertical bell-wall bronze ribs following authentic Song bell curvature
    rib_profile = [
        (0.06, 1.72),
        (0.55, 1.63),
        (1.05, 1.54),
        (1.60, 1.46),
        (2.10, 1.38),
        (2.65, 1.26),
        (3.15, 1.13),
        (3.60, 0.92),
        (3.96, 0.62),
        (4.14, 0.24),
    ]
    for r_i in range(8):
        th = r_i * math.tau / 8.0
        dir_r = Vector((math.cos(th), math.sin(th), 0.0))
        dir_t = Vector((-math.sin(th), math.cos(th), 0.0))
        rings = []
        for idx, (rz, rr) in enumerate(rib_profile):
            w_t = 0.095 * (1.0 - 0.35 * (idx / (len(rib_profile) - 1)))
            d_r = 0.085
            ctr = dir_r * rr + Vector((0.0, 0.0, rz))
            rings.append([
                ctr + dir_t * w_t - dir_r * d_r * 0.6,
                ctr + dir_t * w_t + dir_r * d_r,
                ctr - dir_t * w_t + dir_r * d_r,
                ctr - dir_t * w_t - dir_r * d_r * 0.6,
            ])
        add_loft_tube(bm, rings, mat_idx=0, close_u=True, cap_ends=True)

    # 3. Semi-translucent embossed golden lotus dome cap (`钟顶莲花覆钵`)
    cap_rings = []
    for k in range(6):
        t = k / 5.0
        ang = t * (math.pi * 0.46)
        rr = 0.84 * math.cos(ang) + 0.03
        zz = 3.74 + 0.46 * math.sin(ang)
        ring = [Vector((rr * math.cos(j * math.tau / 24), rr * math.sin(j * math.tau / 24), zz)) for j in range(24)]
        cap_rings.append(ring)
    add_loft_tube(bm, cap_rings, mat_idx=2, close_u=True, cap_ends=True)

    # 4. Sculpted twin-arch `蒲牢` Dragon Finial Loop (`钟钮`) atop crown (Z = 4.18..4.62 m)
    for side in (-1.0, 1.0):
        arch_rings = []
        for s_i in range(11):
            t = s_i / 10.0
            ang = t * math.pi
            px = side * (0.28 * math.cos(ang))
            py = side * (0.06 * math.sin(ang * 2.0))
            pz = 4.16 + 0.44 * math.sin(ang)
            rad = 0.068 * (1.0 - 0.25 * abs(t - 0.5) * 2.0)
            tangent = Vector((-side * 0.28 * math.sin(ang), 0.0, 0.44 * math.cos(ang))).normalized()
            side_v = Vector((0.0, 1.0, 0.0))
            norm_v = tangent.cross(side_v).normalized()
            ctr = Vector((px, py, pz))
            ring = [
                ctr + (side_v * math.cos(j * math.tau / 8) + norm_v * math.sin(j * math.tau / 8)) * rad
                for j in range(8)
            ]
            arch_rings.append(ring)
        add_loft_tube(bm, arch_rings, mat_idx=1, close_u=True, cap_ends=True)

    # 5. 16 lotus-boss studs (`撞座 & 乳钉`) around lower/upper bands
    for band_z, band_r, cnt, br in ((1.05, 1.62, 8, 0.115), (3.05, 1.24, 16, 0.065)):
        for k in range(cnt):
            th = (k + 0.5) * math.tau / cnt
            c, s = math.cos(th), math.sin(th)
            pos = Vector((band_r * c, band_r * s, band_z))
            mat_loc = Matrix.Translation(pos) @ Matrix.Rotation(th, 4, "Z") @ Matrix.Scale(br, 4)
            ret = bmesh.ops.create_icosphere(bm, subdivisions=1, radius=1.0, matrix=mat_loc)
            for v in ret["verts"]:
                for f in v.link_faces:
                    f.material_index = 1

    # 6. Floating sacred Buddha Halo Ring (`佛光金轮`) encircling the upper shoulder
    add_torus_ring(bm, Vector((0.0, 0.0, 3.45)), 1.52, 0.042, 32, 8, mat_idx=1, axis="Z")
    # 8 radial lotus-ray spokes linking crown halo
    for k in range(8):
        th = (k + 0.5) * math.tau / 8.0
        c, s = math.cos(th), math.sin(th)
        p0 = Vector((1.02 * c, 1.02 * s, 3.45))
        p1 = Vector((1.50 * c, 1.50 * s, 3.45))
        dir_t = Vector((-s, c, 0.0))
        r0 = [p0 + dir_t * 0.03 + Vector((0, 0, 0.03)), p0 - dir_t * 0.03 + Vector((0, 0, 0.03)),
              p0 - dir_t * 0.03 - Vector((0, 0, 0.03)), p0 + dir_t * 0.03 - Vector((0, 0, 0.03))]
        r1 = [p1 + dir_t * 0.02 + Vector((0, 0, 0.02)), p1 - dir_t * 0.02 + Vector((0, 0, 0.02)),
              p1 - dir_t * 0.02 - Vector((0, 0, 0.02)), p1 + dir_t * 0.02 - Vector((0, 0, 0.02))]
        add_loft_tube(bm, [r0, r1], mat_idx=1, close_u=True, cap_ends=True)

    # 7. Ground-level lotus-seal ring (`莲印基座`) flush at Z = 0.04 m
    add_torus_ring(bm, Vector((0.0, 0.0, 0.04)), 1.72, 0.04, 32, 6, mat_idx=1, axis="Z")

    finalize_mesh(bm, "M79_GoldenBuddhaBell", [mat_bronze, mat_gold_glow, mat_lotus_seal])


def build_frost_crystal_lotus():
    """
    M79 `峨眉派 · 冰魄广寒莲`: Sculpted 3-tier 24-petal crystalline glacial frost lotus
    blooming from an engraved hexagonal snow-crystal dais + 6 radial glacial spire spurs.
    Diameter ~ 4.15 m, Height ~ 2.65 m, y_min = 0.0 m.
    """
    mat_outer_ice = make_pbr_mat(
        "M79_FrostOuterIce",
        tex_stem="emei_frost_crystal",
        base_color=(0.24, 0.74, 0.96, 0.88),
        metallic=0.22,
        roughness=0.14,
        emission=(0.14, 0.56, 0.94, 1.0),
        emission_strength=0.85,
        alpha=0.88,
        uv_scale=(1.5, 1.5),
    )
    mat_inner_ice = make_pbr_mat(
        "M79_FrostCoreCrystal",
        tex_stem="emei_frost_crystal",
        base_color=(0.68, 0.92, 1.0, 0.95),
        metallic=0.28,
        roughness=0.10,
        emission=(0.36, 0.82, 1.0, 1.0),
        emission_strength=1.65,
        alpha=0.95,
    )
    mat_glacial_gold = make_pbr_mat(
        "M79_FrostSilverRim",
        base_color=(0.76, 0.90, 1.0, 1.0),
        metallic=0.88,
        roughness=0.16,
        emission=(0.42, 0.84, 1.0, 1.0),
        emission_strength=1.35,
    )

    bm = bmesh.new()

    def add_crystal_petal(azim: float, base_r: float, base_z: float, length: float, width: float, tilt_out: float, curl: float, mat_idx: int):
        c, s = math.cos(azim), math.sin(azim)
        dir_r = Vector((c, s, 0.0))
        dir_t = Vector((-s, c, 0.0))
        origin = dir_r * base_r + Vector((0.0, 0.0, base_z))
        rings = []
        steps = 6
        for k in range(steps + 1):
            t = k / float(steps)
            ang = tilt_out + curl * (t * t)
            along = length * t
            r_off = along * math.sin(ang)
            z_off = along * math.cos(ang)
            w_loc = width * math.sin(math.pow(t, 0.72) * math.pi)
            if k == 0:
                w_loc = width * 0.24
            elif k == steps:
                w_loc = 0.015
            thick = (0.065 if k < steps else 0.012) * (1.0 - 0.65 * t)
            cup = 0.14 * width * math.sin(t * math.pi)
            ctr = origin + dir_r * r_off + Vector((0.0, 0.0, z_off))
            out_n = Vector((c * math.cos(ang), s * math.cos(ang), -math.sin(ang)))
            # Diamond-faceted 4-edge ice-crystal cross-section (sharp spine ridge!)
            rings.append([
                ctr + dir_t * w_loc - out_n * cup,
                ctr + out_n * thick,
                ctr - dir_t * w_loc - out_n * cup,
                ctr - out_n * (thick * 0.85),
            ])
        add_loft_tube(bm, rings, mat_idx=mat_idx, close_u=True, cap_ends=True)

    # 1. Engraved hexagonal frost-crystal dais rim (flush at Z = 0.0..0.16 m)
    add_torus_ring(bm, Vector((0.0, 0.0, 0.06)), 1.62, 0.055, 24, 6, mat_idx=2, axis="Z")
    add_torus_ring(bm, Vector((0.0, 0.0, 0.10)), 0.92, 0.045, 18, 6, mat_idx=2, axis="Z")

    # 2. Tier 1: 10 wide sweeping outer frost lotus petals (blooming to radius ~ 2.08 m)
    for k in range(10):
        az = k * math.tau / 10.0
        add_crystal_petal(az, base_r=0.58, base_z=0.12, length=1.78, width=0.44, tilt_out=0.82, curl=0.32, mat_idx=0)

    # 3. Tier 2: 8 mid cupped translucent petals (offset half-step)
    for k in range(8):
        az = (k + 0.5) * math.tau / 8.0
        add_crystal_petal(az, base_r=0.38, base_z=0.22, length=1.68, width=0.38, tilt_out=0.50, curl=0.22, mat_idx=1)

    # 4. Tier 3: 6 tall inner upright crystalline heart petals (reaching Z ~ 2.45 m)
    for k in range(6):
        az = k * math.tau / 6.0 + 0.26
        add_crystal_petal(az, base_r=0.18, base_z=0.30, length=1.72, width=0.28, tilt_out=0.20, curl=0.14, mat_idx=1)

    # 5. 6 sharp radial glacial crystal spire spurs piercing outward from the base
    for k in range(6):
        az = (k + 0.5) * math.tau / 6.0
        c, s = math.cos(az), math.sin(az)
        dir_r = Vector((c, s, 0.0))
        dir_t = Vector((-s, c, 0.0))
        p0 = dir_r * 1.15 + Vector((0.0, 0.0, 0.04))
        p1 = dir_r * 2.05 + Vector((0.0, 0.0, 1.38))
        axis = (p1 - p0).normalized()
        up_n = dir_t.cross(axis).normalized()
        rings = []
        for s_i, (frac, rad) in enumerate(((0.0, 0.14), (0.35, 0.12), (0.78, 0.065), (1.0, 0.008))):
            ctr = p0.lerp(p1, frac)
            rings.append([
                ctr + (dir_t * math.cos(j * math.tau / 6) + up_n * math.sin(j * math.tau / 6)) * rad
                for j in range(6)
            ])
        add_loft_tube(bm, rings, mat_idx=2, close_u=True, cap_ends=True)

    # 6. Glowing faceted hexagonal ice core crystal floating inside heart (Z = 0.60..2.65 m)
    core_rings = []
    for (zz, rad) in ((0.48, 0.04), (0.95, 0.28), (1.75, 0.22), (2.42, 0.08), (2.65, 0.01)):
        core_rings.append([
            Vector((rad * math.cos(j * math.tau / 6), rad * math.sin(j * math.tau / 6), zz))
            for j in range(6)
        ])
    add_loft_tube(bm, core_rings, mat_idx=1, close_u=True, cap_ends=True)

    finalize_mesh(bm, "M79_FrostCrystalLotus", [mat_outer_ice, mat_inner_ice, mat_glacial_gold])


def build_jade_flying_sword():
    """
    M79 `万剑归宗 · 龙泉青霜剑`: Sculpted Song celadon-jade & gilded-bronze flying Jian.
    Length = 2.15 m, oriented tip-forward along +Y in Blender (-> -Z in Bevy!)
    so `Transform::look_at` or dive-direction quaternions align the blade tip cleanly!
    """
    mat_blade = make_pbr_mat(
        "M79_JadeSwordBlade",
        tex_stem="longquan_jade_blade",
        base_color=(0.36, 0.90, 0.78, 1.0),
        metallic=0.78,
        roughness=0.14,
        emission=(0.18, 0.96, 0.76, 1.0),
        emission_strength=2.8,
        uv_scale=(1.0, 3.0),
    )
    mat_gold = make_pbr_mat(
        "M79_JadeSwordGold",
        base_color=(0.98, 0.78, 0.28, 1.0),
        metallic=0.94,
        roughness=0.18,
        emission=(0.96, 0.72, 0.18, 1.0),
        emission_strength=1.5,
    )
    mat_tassel = make_pbr_mat(
        "M79_JadeSwordTassel",
        base_color=(0.88, 0.16, 0.18, 1.0),
        metallic=0.08,
        roughness=0.58,
        emission=(0.75, 0.14, 0.12, 1.0),
        emission_strength=0.9,
    )

    bm = bmesh.new()

    # 1. Double-edged diamond-section Song Jian Blade: Y = -0.35 .. +1.28 m (length 1.63 m)
    blade_stations = [
        (-0.35, 0.058, 0.022),
        (0.05,  0.054, 0.020),
        (0.55,  0.048, 0.018),
        (0.95,  0.039, 0.015),
        (1.16,  0.022, 0.010),
        (1.28,  0.002, 0.002),
    ]
    blade_rings = []
    for (yy, wx, wz) in blade_stations:
        blade_rings.append([
            Vector(( wx, yy,  0.0)),
            Vector(( 0.0, yy,  wz)),
            Vector((-wx, yy,  0.0)),
            Vector(( 0.0, yy, -wz)),
        ])
    add_loft_tube(bm, blade_rings, mat_idx=0, close_u=True, cap_ends=True)

    # 2. Carved Song Ruyi Cloud-Scroll Crossguard (`如意剑格`) at Y = -0.35..-0.42 m
    guard_stations = [
        (-0.32, 0.068, 0.032),
        (-0.36, 0.185, 0.040),
        (-0.40, 0.155, 0.036),
        (-0.44, 0.052, 0.026),
    ]
    guard_rings = []
    for (yy, wx, wz) in guard_stations:
        guard_rings.append([
            Vector(( wx, yy,  0.0)),
            Vector(( wx * 0.62, yy,  wz)),
            Vector((-wx * 0.62, yy,  wz)),
            Vector((-wx, yy,  0.0)),
            Vector((-wx * 0.62, yy, -wz)),
            Vector(( wx * 0.62, yy, -wz)),
        ])
    add_loft_tube(bm, guard_rings, mat_idx=1, close_u=True, cap_ends=True)

    # 3. Cord-wrapped octagonal hilt (`剑柄`, Y = -0.44..-0.74 m) + Lotus Pommel (`剑首`, Y = -0.74..-0.87 m)
    hilt_stations = [
        (-0.44, 0.032, 0.026),
        (-0.58, 0.028, 0.023),
        (-0.74, 0.030, 0.024),
        (-0.79, 0.056, 0.044),
        (-0.84, 0.042, 0.034),
        (-0.87, 0.012, 0.012),
    ]
    hilt_rings = []
    for (yy, wx, wz) in hilt_stations:
        hilt_rings.append([
            Vector((wx * math.cos(j * math.tau / 8), yy, wz * math.sin(j * math.tau / 8)))
            for j in range(8)
        ])
    add_loft_tube(bm, hilt_rings, mat_idx=1, close_u=True, cap_ends=True)

    # 4. Swept crimson silk sword-tassel ribbon trailing behind pommel (Y = -0.86..-1.18 m -> total span 2.46? keep ~2.15 m!)
    tassel_rings = []
    for k in range(6):
        t = k / 5.0
        yy = -0.84 - 0.03 * t  # Compact gilded knot + short trailing flame tassel
        if k > 0:
            yy = -0.84 - 0.24 * t
        sway_x = 0.045 * math.sin(t * math.pi * 1.4)
        rad = 0.018 * (1.0 - 0.55 * t) + 0.008 * math.sin(t * math.pi)
        tassel_rings.append([
            Vector((sway_x + rad * math.cos(j * math.tau / 6), yy, rad * math.sin(j * math.tau / 6)))
            for j in range(6)
        ])
    add_loft_tube(bm, tassel_rings, mat_idx=2, close_u=True, cap_ends=True)

    finalize_mesh(bm, "M79_JadeFlyingSword", [mat_blade, mat_gold, mat_tassel])


clear_scene()
if asset_name == "m79_golden_buddha_bell":
    build_golden_buddha_bell()
elif asset_name == "m79_frost_crystal_lotus":
    build_frost_crystal_lotus()
elif asset_name == "m79_jade_flying_sword":
    build_jade_flying_sword()
else:
    raise RuntimeError(f"Unknown M79 asset: {asset_name}")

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
print(f"[m79_bakery] exported {asset_name} -> {out_path}")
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
    worker_py = TEX_CACHE_DIR / "m79_worker.py"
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
        "milestone": "M79",
        "wall_s": round(time.perf_counter() - t_start, 2),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    print(f"[m79_bakery] ALL 3 GLBs baked in {manifest['wall_s']}s -> {MANIFEST_PATH}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
