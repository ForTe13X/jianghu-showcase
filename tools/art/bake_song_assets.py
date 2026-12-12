"""Headless Blender 5.3.0 parametric Song Dynasty prop mesh baker.

Generates clean Y-up, floor-grounded, smooth-shaded PBR GLB assets matching Jianghu's
playable oblique camera distance (~15-45 m), optionally post-processed via gltfpack
(no meshopt compression flag unless runtime decoder is enabled; optimizes vertex cache
and deduplicates accessors cleanly for Bevy 0.20 glTF loading).

Usage:
    E:\\Tools\\blender\\blender-5.3.0-windows-x64\\blender.exe --background --python tools/art/bake_song_assets.py -- --out rust/assets/models
"""

import argparse
import math
import os
import subprocess
import sys

import bpy
import bmesh
import numpy as np
from mathutils import Euler, Matrix, Vector

_TEX_CACHE = {}


def _hash_noise(gx, gy, seed):
    h = np.sin(gx * 127.1 + gy * 311.7 + seed * 74.7) * 43758.5453123
    return h - np.floor(h)


def _tile_noise(size, period_x, period_y, seed):
    ys, xs = np.mgrid[0:size, 0:size].astype(np.float32)
    u = (xs / size) * period_x
    v = (ys / size) * period_y
    ix = np.floor(u)
    iy = np.floor(v)
    fx = u - ix
    fy = v - iy
    sx = fx * fx * (3.0 - 2.0 * fx)
    sy = fy * fy * (3.0 - 2.0 * fy)
    ix0 = ix % period_x
    iy0 = iy % period_y
    ix1 = (ix + 1.0) % period_x
    iy1 = (iy + 1.0) % period_y
    n00 = _hash_noise(ix0, iy0, seed)
    n10 = _hash_noise(ix1, iy0, seed)
    n01 = _hash_noise(ix0, iy1, seed)
    n11 = _hash_noise(ix1, iy1, seed)
    return (n00 * (1.0 - sx) + n10 * sx) * (1.0 - sy) + (n01 * (1.0 - sx) + n11 * sx) * sy


def _infer_surface_kind(name):
    lo = name.lower()
    if "deer" in lo:
        return "deer_coat"
    if "wolf" in lo:
        return "wolf_fur"
    if "boar" in lo:
        return "boar_hide"
    if "skin" in lo or "face" in lo:
        return "skin"
    if any(k in lo for k in ("bamboo", "weave", "canopy", "hood", "cabin")):
        return "bamboo"
    if any(k in lo for k in ("sack", "burlap", "tarp", "cloth", "linen", "rope", "strap", "hide", "tassel", "scarf")):
        return "weave"
    if any(k in lo for k in ("taihu", "granite", "stone", "abutment", "plinth", "rock")):
        return "stone"
    if any(k in lo for k in ("roof", "slate", "tile")):
        return "slate"
    if any(k in lo for k in ("bronze", "iron", "brass", "pull", "gold", "finial", "steel")):
        return "metal"
    if any(k in lo for k in ("jar", "vat", "ceramic", "clay", "pot", "jade")):
        return "ceramic"
    return "wood"


def _synth_height_and_tint(kind, size=256):
    if kind in _TEX_CACHE:
        return _TEX_CACHE[kind]
    ys, xs = np.mgrid[0:size, 0:size].astype(np.float32) / size
    f1 = _tile_noise(size, 4, 4, 1.3)
    f2 = _tile_noise(size, 8, 8, 3.7)
    f3 = _tile_noise(size, 16, 16, 7.1)
    f4 = _tile_noise(size, 32, 32, 13.9)
    fbm = f1 * 0.44 + f2 * 0.28 + f3 * 0.18 + f4 * 0.10
    tint = np.ones((size, size, 3), dtype=np.float32)
    bump = 1.6
    rough_var = 0.14

    if kind == "wood":
        warp = _tile_noise(size, 4, 4, 2.1) * 0.26 + _tile_noise(size, 8, 16, 5.4) * 0.08
        rings = 0.5 + 0.5 * np.sin((ys * 18.0 + warp * 10.0) * math.tau)
        fibres = _tile_noise(size, 6, 48, 9.2)
        plank = np.where((ys * 4.0) % 1.0 < 0.035, 0.22, 1.0)
        h = (rings * 0.45 + fibres * 0.40 + fbm * 0.15) * plank
        mul = 0.72 + h * 0.50
        tint[:, :, 0] = mul
        tint[:, :, 1] = mul * (0.94 + h * 0.08)
        tint[:, :, 2] = mul * (0.86 + h * 0.14)
        bump = 2.0
    elif kind == "stone":
        pits = np.clip((f3 * 0.55 + f4 * 0.45 - 0.34) * 2.2, 0.0, 1.0)
        vein = 1.0 - np.exp(-np.abs(np.sin((xs * 3.0 + ys * 2.0 + f1 * 1.4) * math.pi)) * 14.0)
        h = fbm * 0.52 + pits * 0.34 + vein * 0.14
        moss = np.clip((f1 * 0.7 + f2 * 0.3 - 0.60) * 2.8, 0.0, 0.42)
        mul = 0.64 + h * 0.64
        tint[:, :, 0] = mul * (1.0 - moss * 0.36)
        tint[:, :, 1] = mul * (1.0 + moss * 0.08)
        tint[:, :, 2] = mul * (0.97 - moss * 0.38)
        bump = 3.2
        rough_var = 0.18
    elif kind == "bamboo":
        gx = (xs * 14.0) % 1.0
        gy = (ys * 14.0) % 1.0
        cell = (np.floor(xs * 14.0) + np.floor(ys * 14.0)) % 2.0
        wx = np.sin(gx * math.pi)
        wy = np.sin(gy * math.pi)
        h = np.where(cell < 0.5, wx * (0.55 + 0.45 * wy), wy * (0.55 + 0.45 * wx)) * (0.82 + 0.32 * f2)
        mul = 0.60 + h * 0.68
        tint[:, :, 0] = mul
        tint[:, :, 1] = mul * 0.97
        tint[:, :, 2] = mul * 0.88
        bump = 3.0
    elif kind == "weave":
        tx = 0.5 + 0.5 * np.sin(xs * 36.0 * math.tau)
        ty = 0.5 + 0.5 * np.sin(ys * 36.0 * math.tau)
        h = (tx * 0.5 + ty * 0.5) * 0.55 + fbm * 0.45
        mul = 0.74 + h * 0.44
        tint[:, :, :] = mul[:, :, None]
        bump = 1.9
    elif kind == "slate":
        rib = 0.5 + 0.5 * np.sin(xs * 12.0 * math.tau)
        course = np.where((ys * 8.0) % 1.0 < 0.06, 0.38, 1.0)
        h = (rib * 0.58 + fbm * 0.42) * course
        mul = 0.68 + h * 0.56
        tint[:, :, :] = mul[:, :, None]
        bump = 2.8
    elif kind == "metal":
        h = f2 * 0.35 + f3 * 0.40 + f4 * 0.25
        patina = np.clip((f1 - 0.58) * 2.5, 0.0, 0.35)
        mul = 0.76 + h * 0.42
        tint[:, :, 0] = mul * (1.0 - patina * 0.35)
        tint[:, :, 1] = mul * (1.0 + patina * 0.22)
        tint[:, :, 2] = mul * (0.96 + patina * 0.16)
        bump = 1.5
        rough_var = 0.20
    elif kind == "ceramic":
        lathe = 0.5 + 0.5 * np.sin(ys * 28.0 * math.tau)
        drip = np.clip(ys * 0.65 + f2 * 0.45, 0.0, 1.0)
        h = lathe * 0.28 + fbm * 0.36 + drip * 0.36
        mul = 0.74 + h * 0.44
        tint[:, :, :] = mul[:, :, None]
        bump = 0.9
        rough_var = 0.16
    elif kind == "deer_coat":
        fur = _tile_noise(size, 42, 10, 4.4)
        h = fur * 0.55 + fbm * 0.45
        mul = 0.78 + h * 0.36
        # Delicate organic dappled white sika deer spots
        rng = np.random.default_rng(42)
        spots = np.zeros((size, size), dtype=np.float32)
        for _ in range(38):
            cx, cy = rng.uniform(0.0, 1.0), rng.uniform(0.0, 1.0)
            rad = rng.uniform(0.022, 0.040)
            dx = np.minimum(np.abs(xs - cx), 1.0 - np.abs(xs - cx))
            dy = np.minimum(np.abs(ys - cy), 1.0 - np.abs(ys - cy))
            d = np.sqrt(dx * dx + dy * dy)
            spots = np.maximum(spots, np.clip(1.0 - d / rad, 0.0, 1.0) ** 1.5)
        tint[:, :, 0] = mul * (1.0 - spots) + 2.35 * spots
        tint[:, :, 1] = mul * (1.0 - spots) + 2.45 * spots
        tint[:, :, 2] = mul * (1.0 - spots) + 2.65 * spots
        bump = 1.2
    elif kind == "wolf_fur":
        fur = _tile_noise(size, 48, 12, 6.2)
        h = fur * 0.62 + fbm * 0.38
        mul = 0.58 + h * 0.82
        tint[:, :, 0] = mul * 0.96
        tint[:, :, 1] = mul * 0.99
        tint[:, :, 2] = mul * 1.05
        bump = 1.8
    elif kind == "boar_hide":
        fur = _tile_noise(size, 38, 14, 8.8)
        h = fur * 0.55 + f3 * 0.30 + f1 * 0.15
        mul = 0.56 + h * 0.72
        tint[:, :, 0] = mul * 1.04
        tint[:, :, 1] = mul * 0.96
        tint[:, :, 2] = mul * 0.88
        bump = 2.4
    else:  # skin
        h = fbm
        mul = 0.92 + h * 0.14
        tint[:, :, :] = mul[:, :, None]
        bump = 0.35
        rough_var = 0.06

    gx = np.roll(h, -1, axis=1) - np.roll(h, 1, axis=1)
    gy = np.roll(h, -1, axis=0) - np.roll(h, 1, axis=0)
    nx = -gx * bump
    ny = -gy * bump
    nz = np.ones_like(h)
    inv_len = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz + 1e-8)
    nrm = np.stack([nx * inv_len * 0.5 + 0.5, ny * inv_len * 0.5 + 0.5, nz * inv_len * 0.5 + 0.5], axis=-1)
    res = (h.astype(np.float32), tint.astype(np.float32), nrm.astype(np.float32), rough_var)
    _TEX_CACHE[kind] = res
    return res


def _lin_to_srgb(arr):
    a = np.clip(arr, 0.0, 1.0)
    return np.where(a <= 0.0031308, a * 12.92, 1.055 * np.power(a, 1.0 / 2.4) - 0.055)


def _pack_image(img_name, rgb_01, colorspace="sRGB"):
    h, w, _ = rgb_01.shape
    img = bpy.data.images.new(img_name, width=w, height=h, alpha=False, float_buffer=False)
    img.colorspace_settings.name = colorspace
    rgba = np.ones((h, w, 4), dtype=np.float32)
    rgba[:, :, :3] = np.clip(rgb_01, 0.0, 1.0)
    img.pixels.foreach_set(rgba.ravel())
    img.pack()
    return img


def reset_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def make_mat(name, base_rgba, roughness=0.65, metallic=0.0, emission_rgba=None, emission_strength=0.0, kind=None):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    bsdf.inputs["Metallic"].default_value = metallic
    if emission_rgba is not None and emission_strength > 0.0:
        bsdf.inputs["Base Color"].default_value = base_rgba
        bsdf.inputs["Roughness"].default_value = roughness
        bsdf.inputs["Emission Color"].default_value = emission_rgba
        bsdf.inputs["Emission Strength"].default_value = emission_strength
        return mat

    surf = kind or _infer_surface_kind(name)
    h, tint, nrm, rough_var = _synth_height_and_tint(surf, 192)
    base_rgb = np.array(base_rgba[:3], dtype=np.float32).reshape(1, 1, 3)
    albedo_srgb = _lin_to_srgb(np.clip(base_rgb * tint, 0.0, 1.0))

    tex_col = nt.nodes.new("ShaderNodeTexImage")
    tex_col.image = _pack_image(f"{name}_albedo", albedo_srgb, "sRGB")
    nt.links.new(tex_col.outputs["Color"], bsdf.inputs["Base Color"])

    # Packed glTF metallicRoughness image (G = roughness, B = metallic)
    r_map = np.clip(roughness + (0.5 - h) * rough_var * 2.0, 0.08, 0.98)
    m_map = np.full_like(r_map, metallic)
    orm_rgb = np.stack([np.ones_like(r_map), r_map, m_map], axis=-1)
    tex_orm = nt.nodes.new("ShaderNodeTexImage")
    tex_orm.image = _pack_image(f"{name}_orm", orm_rgb, "Non-Color")
    sep = nt.nodes.new("ShaderNodeSeparateColor")
    nt.links.new(tex_orm.outputs["Color"], sep.inputs["Color"])
    nt.links.new(sep.outputs["Green"], bsdf.inputs["Roughness"])

    tex_nrm = nt.nodes.new("ShaderNodeTexImage")
    tex_nrm.image = _pack_image(f"{name}_nrm", nrm, "Non-Color")
    nrm_node = nt.nodes.new("ShaderNodeNormalMap")
    nrm_node.inputs["Strength"].default_value = 0.85
    nt.links.new(tex_nrm.outputs["Color"], nrm_node.inputs["Color"])
    nt.links.new(nrm_node.outputs["Normal"], bsdf.inputs["Normal"])
    return mat


def _apply_box_uv_and_ao(bm, uv_scale=1.15, ground_ao=True):
    uv_layer = bm.loops.layers.uv.verify()
    col_layer = bm.loops.layers.color.verify()
    zs = [v.co.z for v in bm.verts]
    z_min = min(zs) if zs else 0.0
    z_span = max((max(zs) - z_min) if zs else 1.0, 0.25)

    # Approximate geometric cavity AO per vertex from dihedral angles & height contact
    v_ao = {}
    for v in bm.verts:
        acc = 0.0
        cnt = 0
        for e in v.link_edges:
            if len(e.link_faces) == 2:
                f0, f1 = e.link_faces[0], e.link_faces[1]
                dot = max(-1.0, min(1.0, f0.normal.dot(f1.normal)))
                # Darken recessed/creased joins subtly
                acc += 0.55 + 0.45 * dot
                cnt += 1
        curv = (acc / cnt) if cnt > 0 else 1.0
        h_frac = max(0.0, min(1.0, (v.co.z - z_min) / z_span))
        g_factor = (0.68 + 0.34 * (h_frac ** 0.58)) if ground_ao else 1.0
        sky_factor = 0.84 + 0.18 * max(-0.5, min(1.0, v.normal.z))
        v_ao[v] = max(0.46, min(1.04, curv * g_factor * sky_factor))

    for f in bm.faces:
        n = f.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for loop in f.loops:
            co = loop.vert.co
            if az >= ax and az >= ay:
                loop[uv_layer].uv = (co.x * uv_scale, co.y * uv_scale)
            elif ax >= ay:
                loop[uv_layer].uv = (co.y * uv_scale, co.z * uv_scale)
            else:
                loop[uv_layer].uv = (co.x * uv_scale, co.z * uv_scale)
            ao = v_ao[loop.vert]
            loop[col_layer] = (ao, ao, ao, 1.0)


def new_mesh_obj(name, bm, mat, smooth=True, uv_scale=1.15, ground_ao=True):
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.normal_update()
    _apply_box_uv_and_ao(bm, uv_scale=uv_scale, ground_ao=ground_ao)
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    if smooth:
        mesh.polygons.foreach_set("use_smooth", [True] * len(mesh.polygons))
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    obj.data.materials.append(mat)
    return obj


def add_lathe(bm, profile_rz, segments=20, cap_bottom=True, cap_top=True, center=(0.0, 0.0, 0.0)):
    cx, cy, cz = center
    rings = []
    for r, z in profile_rz:
        ring = []
        rr = max(r, 0.001)
        for s in range(segments):
            a = (s / segments) * math.tau
            v = bm.verts.new((cx + math.cos(a) * rr, cy + math.sin(a) * rr, cz + z))
            ring.append(v)
        rings.append(ring)
    for i in range(len(rings) - 1):
        r0, r1 = rings[i], rings[i + 1]
        for s in range(segments):
            sn = (s + 1) % segments
            bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
    if cap_bottom and rings:
        bm.faces.new(list(reversed(rings[0])))
    if cap_top and rings:
        bm.faces.new(rings[-1])


def add_box(bm, size, center=(0.0, 0.0, 0.0), rot_xyz=(0.0, 0.0, 0.0), bevel=0.0):
    mat = Matrix.Translation(center) @ Euler(rot_xyz, "XYZ").to_matrix().to_4x4() @ Matrix.Diagonal((*size, 1.0))
    ret = bmesh.ops.create_cube(bm, size=1.0, matrix=mat)
    if bevel > 0.0:
        verts = ret["verts"]
        edges = list({e for v in verts for e in v.link_edges})
        bmesh.ops.bevel(bm, geom=edges, offset=bevel, segments=2, affect="EDGES", clamp_overlap=True)


def add_cyl(bm, r_bot, r_top, height, segments=14, center=(0.0, 0.0, 0.0), rot_xyz=(0.0, 0.0, 0.0)):
    mat = Matrix.Translation(center) @ Euler(rot_xyz, "XYZ").to_matrix().to_4x4()
    bmesh.ops.create_cone(
        bm,
        cap_ends=True,
        cap_tris=False,
        segments=segments,
        radius1=r_bot,
        radius2=r_top,
        depth=height,
        matrix=mat,
    )


def export_glb(out_dir, name, gltfpack_exe):
    raw_path = os.path.join(out_dir, f"{name}.raw.glb")
    final_path = os.path.join(out_dir, f"{name}.glb")
    # Blender exports Z-up -> glTF +Y-up by default (export_yup=True).
    bpy.ops.export_scene.gltf(
        filepath=raw_path,
        export_format="GLB",
        export_yup=True,
        export_apply=True,
        export_texcoords=True,
        export_normals=True,
        export_tangents=True,
        export_vertex_color="ACTIVE",
        export_materials="EXPORT",
        export_image_format="JPEG",
        export_image_quality=86,
    )
    if gltfpack_exe and os.path.isfile(gltfpack_exe):
        res = subprocess.run(
            [gltfpack_exe, "-i", raw_path, "-o", final_path, "-noq"],
            capture_output=True,
            text=True,
        )
        if res.returncode == 0 and os.path.isfile(final_path):
            os.remove(raw_path)
            return final_path
    if os.path.isfile(final_path):
        os.remove(final_path)
    os.replace(raw_path, final_path)
    return final_path


def build_wine_jar(scale=1.0, glaze=(0.56, 0.28, 0.14, 1.0)):
    mat_clay = make_mat("ClayGlaze", glaze, roughness=0.34, metallic=0.04)
    mat_seal = make_mat("RedSealCloth", (0.76, 0.14, 0.11, 1.0), roughness=0.78)
    mat_cord = make_mat("HempCord", (0.72, 0.58, 0.34, 1.0), roughness=0.88)
    bm = bmesh.new()
    prof = [
        (0.14, 0.00),
        (0.17, 0.06),
        (0.24, 0.18),
        (0.29, 0.33),
        (0.27, 0.45),
        (0.19, 0.53),
        (0.14, 0.57),
        (0.165, 0.61),
        (0.135, 0.63),
    ]
    add_lathe(bm, [(r * scale, z * scale) for r, z in prof], segments=20)
    new_mesh_obj("Body", bm, mat_clay, smooth=True)

    bm_s = bmesh.new()
    seal_prof = [
        (0.175, 0.53),
        (0.168, 0.58),
        (0.172, 0.63),
        (0.125, 0.655),
        (0.02, 0.66),
    ]
    add_lathe(bm_s, [(r * scale, z * scale) for r, z in seal_prof], segments=18)
    new_mesh_obj("Seal", bm_s, mat_seal, smooth=True)

    bm_c = bmesh.new()
    cord_prof = [(0.162, 0.552), (0.184, 0.566), (0.162, 0.580)]
    add_lathe(bm_c, [(r * scale, z * scale) for r, z in cord_prof], segments=18)
    new_mesh_obj("Cord", bm_c, mat_cord, smooth=True)


def build_tea_table():
    mat_top = make_mat("LacquerTop", (0.44, 0.19, 0.10, 1.0), roughness=0.38, metallic=0.02)
    mat_frame = make_mat("DarkRosewood", (0.25, 0.11, 0.06, 1.0), roughness=0.50)
    mat_brass = make_mat("BrassCorner", (0.78, 0.62, 0.28, 1.0), roughness=0.32, metallic=0.82)
    bm_t = bmesh.new()
    add_box(bm_t, (1.32, 1.32, 0.085), (0.0, 0.0, 0.775), bevel=0.018)
    new_mesh_obj("Top", bm_t, mat_top, smooth=False)

    bm_f = bmesh.new()
    # Waist recess & decorative apron skirt
    add_box(bm_f, (1.14, 1.14, 0.095), (0.0, 0.0, 0.69), bevel=0.01)
    for sx in (-0.51, 0.51):
        for sy in (-0.51, 0.51):
            add_box(bm_f, (0.095, 0.095, 0.72), (sx, sy, 0.36), bevel=0.012)
            # Subtle horse-hoof foot flare (*mati zu* 马蹄足)
            add_box(bm_f, (0.125, 0.125, 0.07), (sx, sy, 0.035), bevel=0.01)
    for s in (-0.51, 0.51):
        add_box(bm_f, (1.02, 0.048, 0.048), (0.0, s, 0.20))
        add_box(bm_f, (0.048, 1.02, 0.048), (s, 0.0, 0.20))
    new_mesh_obj("Frame", bm_f, mat_frame, smooth=False)

    bm_b = bmesh.new()
    for sx in (-0.64, 0.64):
        for sy in (-0.64, 0.64):
            add_box(bm_b, (0.09, 0.09, 0.092), (sx, sy, 0.775))
    new_mesh_obj("Brass", bm_b, mat_brass, smooth=False)


def build_song_lantern():
    mat_silk = make_mat(
        "CrimsonSilk",
        (0.95, 0.20, 0.12, 1.0),
        roughness=0.58,
        emission_rgba=(1.0, 0.28, 0.08, 1.0),
        emission_strength=4.6,
    )
    mat_gold = make_mat("BronzeGold", (0.76, 0.58, 0.24, 1.0), roughness=0.34, metallic=0.80)
    mat_tassel = make_mat("TasselRed", (0.72, 0.10, 0.09, 1.0), roughness=0.82)

    bm = bmesh.new()
    segs = 18
    rings = []
    for i in range(9):
        t = i / 8.0
        ang = t * math.pi
        z = -0.32 + t * 0.64
        base_r = 0.13 + math.sin(ang) * 0.21
        ring = []
        for s in range(segs):
            a = (s / segs) * math.tau
            flute = 1.0 + 0.065 * math.cos(a * 9.0) * math.sin(ang)
            r = base_r * flute
            ring.append(bm.verts.new((math.cos(a) * r, math.sin(a) * r, z)))
        rings.append(ring)
    for i in range(len(rings) - 1):
        for s in range(segs):
            sn = (s + 1) % segs
            bm.faces.new((rings[i][s], rings[i][sn], rings[i + 1][sn], rings[i + 1][s]))
    new_mesh_obj("SilkGlobe", bm, mat_silk, smooth=True)

    bm_g = bmesh.new()
    add_lathe(bm_g, [(0.15, 0.30), (0.19, 0.34), (0.11, 0.39), (0.04, 0.43)], segments=14)
    add_lathe(bm_g, [(0.11, -0.37), (0.18, -0.33), (0.14, -0.29)], segments=14)
    new_mesh_obj("Caps", bm_g, mat_gold, smooth=True)

    bm_t = bmesh.new()
    add_cyl(bm_t, 0.065, 0.025, 0.30, segments=10, center=(0.0, 0.0, -0.52))
    new_mesh_obj("Tassel", bm_t, mat_tassel, smooth=True)


def build_bronze_ding():
    mat_bronze = make_mat("PatinaBronze", (0.20, 0.22, 0.19, 1.0), roughness=0.40, metallic=0.78)
    mat_rim = make_mat("BronzeRim", (0.48, 0.42, 0.26, 1.0), roughness=0.35, metallic=0.82)
    mat_ember = make_mat(
        "LiveCoals",
        (1.0, 0.56, 0.16, 1.0),
        roughness=0.45,
        emission_rgba=(1.0, 0.44, 0.08, 1.0),
        emission_strength=6.5,
    )
    bm = bmesh.new()
    prof = [
        (0.05, 0.34),
        (0.26, 0.36),
        (0.41, 0.46),
        (0.46, 0.62),
        (0.43, 0.76),
        (0.50, 0.82),
        (0.42, 0.84),
        (0.37, 0.74),
    ]
    add_lathe(bm, prof, segments=22)
    for k in range(3):
        a = (k / 3.0) * math.tau
        add_cyl(
            bm,
            0.058,
            0.088,
            0.46,
            segments=10,
            center=(math.cos(a) * 0.29, math.sin(a) * 0.29, 0.23),
            rot_xyz=(math.sin(a) * 0.18, -math.cos(a) * 0.18, 0.0),
        )
    # Twin upright arched ceremonial loop ears
    for s in (-1.0, 1.0):
        add_box(bm, (0.07, 0.22, 0.22), (s * 0.44, 0.0, 0.90), bevel=0.02)
    new_mesh_obj("Cauldron", bm, mat_bronze, smooth=True)

    bm_r = bmesh.new()
    add_lathe(bm_r, [(0.455, 0.58), (0.485, 0.62), (0.455, 0.66)], segments=22)
    new_mesh_obj("Band", bm_r, mat_rim, smooth=True)

    bm_e = bmesh.new()
    add_lathe(bm_e, [(0.36, 0.75), (0.28, 0.87), (0.14, 0.96), (0.02, 1.00)], segments=14)
    new_mesh_obj("Coals", bm_e, mat_ember, smooth=True)


def build_sampan_boat():
    """Authentic Northern Song curved canal boat (*wupeng chuan* 乌篷船), length ~5.6 m along X."""
    mat_hull = make_mat("AgedBoatWood", (0.31, 0.20, 0.12, 1.0), roughness=0.68)
    mat_deck = make_mat("DeckPlanks", (0.46, 0.32, 0.20, 1.0), roughness=0.74)
    mat_canopy = make_mat("WovenBambooHood", (0.16, 0.17, 0.18, 1.0), roughness=0.80)
    mat_rib = make_mat("BambooRib", (0.58, 0.44, 0.24, 1.0), roughness=0.72)
    mat_lantern = make_mat(
        "BowLantern",
        (0.98, 0.36, 0.14, 1.0),
        roughness=0.5,
        emission_rgba=(1.0, 0.48, 0.16, 1.0),
        emission_strength=4.8,
    )

    bm = bmesh.new()
    xs = [-2.8, -2.2, -1.4, -0.5, 0.5, 1.4, 2.2, 2.8]
    widths = [0.22, 0.62, 0.88, 0.98, 0.98, 0.86, 0.58, 0.18]
    keel_z = [0.42, 0.10, 0.00, -0.04, -0.04, 0.00, 0.12, 0.46]
    gun_z = [0.68, 0.48, 0.42, 0.40, 0.40, 0.42, 0.50, 0.72]
    sections = []
    for x, w, kz, gz in zip(xs, widths, keel_z, gun_z):
        bw = w * 0.62
        sec = [
            bm.verts.new((x, -w, gz)),
            bm.verts.new((x, -bw, kz)),
            bm.verts.new((x, bw, kz)),
            bm.verts.new((x, w, gz)),
        ]
        sections.append(sec)
    for i in range(len(sections) - 1):
        s0, s1 = sections[i], sections[i + 1]
        for k in range(3):
            bm.faces.new((s0[k], s1[k], s1[k + 1], s0[k + 1]))
    bm.faces.new(sections[0])
    bm.faces.new(list(reversed(sections[-1])))
    bmesh.ops.solidify(bm, geom=bm.faces[:], thickness=0.07)
    new_mesh_obj("Hull", bm, mat_hull, smooth=True)

    bm_d = bmesh.new()
    add_box(bm_d, (3.4, 1.18, 0.06), (0.0, 0.0, 0.14))
    for tx in (-1.55, 1.55):
        add_box(bm_d, (0.34, 1.38, 0.06), (tx, 0.0, 0.38))
    add_cyl(bm_d, 0.03, 0.03, 1.15, segments=8, center=(2.48, 0.0, 0.86), rot_xyz=(0.0, 0.30, 0.0))
    new_mesh_obj("Deck", bm_d, mat_deck, smooth=False)

    # Multi-bay arched woven black-tarred bamboo canopy (*wupeng*)
    bm_c = bmesh.new()
    c_xs = [-1.25, -0.62, 0.0, 0.62, 1.25]
    c_rings = []
    for bi, x in enumerate(c_xs):
        arch = []
        arch_h = 0.88 + (0.05 if bi in (1, 2, 3) else 0.0)
        for s in range(11):
            t = s / 10.0
            a = t * math.pi
            y = -math.cos(a) * 0.90
            z = 0.40 + math.sin(a) * arch_h
            arch.append(bm_c.verts.new((x, y, z)))
        c_rings.append(arch)
    for i in range(len(c_rings) - 1):
        for s in range(10):
            bm_c.faces.new((c_rings[i][s], c_rings[i + 1][s], c_rings[i + 1][s + 1], c_rings[i][s + 1]))
    bmesh.ops.solidify(bm_c, geom=bm_c.faces[:], thickness=0.045)
    new_mesh_obj("Canopy", bm_c, mat_canopy, smooth=True)

    bm_r = bmesh.new()
    for x in (-1.22, -0.40, 0.40, 1.22):
        for s in range(10):
            a0 = (s / 10.0) * math.pi
            a1 = ((s + 1) / 10.0) * math.pi
            p0 = Vector((x, -math.cos(a0) * 0.93, 0.40 + math.sin(a0) * 0.93))
            p1 = Vector((x, -math.cos(a1) * 0.93, 0.40 + math.sin(a1) * 0.93))
            mid = (p0 + p1) * 0.5
            ang = math.atan2(p1.z - p0.z, p1.y - p0.y)
            add_box(bm_r, (0.06, (p1 - p0).length + 0.02, 0.045), mid, rot_xyz=(ang, 0.0, 0.0))
    new_mesh_obj("Ribs", bm_r, mat_rib, smooth=False)

    bm_l = bmesh.new()
    add_lathe(bm_l, [(0.08, 1.06), (0.14, 1.18), (0.08, 1.30)], segments=12, center=(2.66, 0.0, 0.0))
    new_mesh_obj("Lantern", bm_l, mat_lantern, smooth=True)


def build_taihu_rock():
    mat_rock = make_mat("TaihuLimestone", (0.17, 0.19, 0.18, 1.0), roughness=0.84)
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=3, radius=0.85)
    for v in bm.verts:
        p = v.co
        # Elegant top-heavy Song scholar-stone silhouette (*shou, zhou, lou, tou*)
        waist = 0.62 + 0.50 * ((p.z + 0.85) / 1.7)
        n1 = math.sin(p.x * 4.4 + p.z * 2.9) * math.cos(p.y * 4.1 - p.z * 2.3)
        n2 = math.sin(p.x * 8.8 - p.y * 7.4 + p.z * 5.6) * 0.42
        disp = 1.0 + n1 * 0.34 + n2 * 0.20
        v.co = Vector((p.x * waist * disp * 1.15, p.y * waist * disp * 0.72, (p.z + 0.82) * 1.18 * (0.92 + n1 * 0.12)))
    new_mesh_obj("Rock", bm, mat_rock, smooth=False)


def build_stone_lantern():
    mat_stone = make_mat("WeatheredGranite", (0.26, 0.25, 0.22, 1.0), roughness=0.84)
    mat_glow = make_mat(
        "WickPaper",
        (1.0, 0.84, 0.46, 1.0),
        roughness=0.5,
        emission_rgba=(1.0, 0.68, 0.26, 1.0),
        emission_strength=5.2,
    )
    bm = bmesh.new()
    prof = [
        (0.42, 0.00),
        (0.40, 0.14),
        (0.29, 0.22),
        (0.18, 0.30),
        (0.14, 0.64),
        (0.16, 0.96),
        (0.32, 1.04),
        (0.35, 1.14),
    ]
    add_lathe(bm, prof, segments=6)
    for k in range(6):
        a = (k / 6.0) * math.tau
        add_cyl(bm, 0.032, 0.032, 0.36, segments=6, center=(math.cos(a) * 0.24, math.sin(a) * 0.24, 1.32))
    cap = [
        (0.54, 1.54),
        (0.44, 1.50),
        (0.32, 1.62),
        (0.19, 1.76),
        (0.10, 1.84),
        (0.12, 1.91),
        (0.02, 2.04),
    ]
    add_lathe(bm, cap, segments=6)
    new_mesh_obj("Stone", bm, mat_stone, smooth=False)

    bm_g = bmesh.new()
    add_cyl(bm_g, 0.18, 0.18, 0.32, segments=6, center=(0.0, 0.0, 1.32))
    new_mesh_obj("Firebox", bm_g, mat_glow, smooth=False)


def build_war_drum():
    mat_lac = make_mat("ImperialCrimson", (0.60, 0.12, 0.10, 1.0), roughness=0.40)
    mat_hide = make_mat("DrumHide", (0.88, 0.79, 0.59, 1.0), roughness=0.72)
    mat_wood = make_mat("StandTimber", (0.24, 0.13, 0.08, 1.0), roughness=0.65)
    bm = bmesh.new()
    prof = [(0.44, -0.34), (0.54, -0.18), (0.58, 0.0), (0.54, 0.18), (0.44, 0.34)]
    add_lathe(bm, prof, segments=22, cap_bottom=False, cap_top=False)
    bmesh.ops.rotate(bm, verts=bm.verts, cent=(0.0, 0.0, 0.0), matrix=Euler((1.36, 0.0, 0.0)).to_matrix())
    bmesh.ops.translate(bm, verts=bm.verts, vec=(0.0, 0.0, 0.88))
    new_mesh_obj("Shell", bm, mat_lac, smooth=True)

    bm_h = bmesh.new()
    add_cyl(bm_h, 0.445, 0.445, 0.69, segments=22, center=(0.0, 0.0, 0.88), rot_xyz=(1.36, 0.0, 0.0))
    new_mesh_obj("Head", bm_h, mat_hide, smooth=True)

    bm_w = bmesh.new()
    for s in (-0.32, 0.32):
        add_box(bm_w, (0.09, 0.92, 0.09), (s, 0.0, 0.36), rot_xyz=(0.68, 0.0, 0.0), bevel=0.01)
        add_box(bm_w, (0.09, 0.92, 0.09), (s, 0.0, 0.36), rot_xyz=(-0.68, 0.0, 0.0), bevel=0.01)
    add_box(bm_w, (0.78, 0.10, 0.10), (0.0, 0.0, 0.34))
    new_mesh_obj("Stand", bm_w, mat_wood, smooth=False)


def build_apothecary_cabinet():
    """Traditional Chinese *baizigui* (百子柜) multi-drawer herb cabinet facing +Z in glTF (-Y in Blender)."""
    mat_body = make_mat("ChestnutCabinet", (0.14, 0.065, 0.032, 1.0), roughness=0.50)
    mat_face = make_mat("DrawerWood", (0.34, 0.19, 0.095, 1.0), roughness=0.54)
    mat_pull = make_mat("BrassPull", (0.86, 0.66, 0.22, 1.0), roughness=0.26, metallic=0.88)
    bm = bmesh.new()
    add_box(bm, (2.20, 0.66, 2.02), (0.0, 0.0, 1.01), bevel=0.015)
    add_box(bm, (2.36, 0.78, 0.11), (0.0, 0.0, 2.05), bevel=0.02)
    new_mesh_obj("Cabinet", bm, mat_body, smooth=False)

    bm_d = bmesh.new()
    bm_p = bmesh.new()
    for row in range(6):
        for col in range(6):
            x = -0.84 + col * 0.336
            z = 0.32 + row * 0.285
            add_box(bm_d, (0.285, 0.045, 0.235), (x, -0.34, z))
            add_box(bm_p, (0.07, 0.04, 0.04), (x, -0.375, z))
    new_mesh_obj("Drawers", bm_d, mat_face, smooth=False)
    new_mesh_obj("Pulls", bm_p, mat_pull, smooth=False)


def build_gourd_douli():
    """Gracefully curved woven conical wuxia bamboo hat (*douli* 斗笠)."""
    mat_weave = make_mat("BambooWeave", (0.76, 0.61, 0.33, 1.0), roughness=0.78)
    mat_band = make_mat("CrownTie", (0.78, 0.18, 0.14, 1.0), roughness=0.62)
    bm = bmesh.new()
    prof = [
        (0.58, 0.00),
        (0.45, 0.055),
        (0.32, 0.13),
        (0.20, 0.215),
        (0.11, 0.285),
        (0.025, 0.33),
    ]
    add_lathe(bm, prof, segments=24, cap_bottom=False)
    bmesh.ops.solidify(bm, geom=bm.faces[:], thickness=0.018)
    new_mesh_obj("Hat", bm, mat_weave, smooth=True)

    bm_b = bmesh.new()
    add_lathe(bm_b, [(0.19, 0.205), (0.215, 0.22), (0.18, 0.235)], segments=20)
    new_mesh_obj("Band", bm_b, mat_band, smooth=True)


def build_stone_arch_paifang():
    """Weathered Song four-pillar carved shrine/district gateway (*paifang* 牌坊)."""
    mat_stone = make_mat("GraniteArch", (0.38, 0.37, 0.33, 1.0), roughness=0.84)
    mat_tile = make_mat("ArchTile", (0.14, 0.17, 0.22, 1.0), roughness=0.66)
    mat_plaque = make_mat("ArchCrimson", (0.44, 0.085, 0.065, 1.0), roughness=0.46)
    bm = bmesh.new()
    for x, h in ((-3.0, 3.8), (-1.55, 4.7), (1.55, 4.7), (3.0, 3.8)):
        add_box(bm, (0.46, 0.62, 0.42), (x, 0.0, 0.21), bevel=0.02)
        add_box(bm, (0.28, 0.28, h), (x, 0.0, h * 0.5), bevel=0.015)
    add_box(bm, (3.4, 0.26, 0.34), (0.0, 0.0, 3.85), bevel=0.02)
    add_box(bm, (3.5, 0.24, 0.26), (0.0, 0.0, 4.45), bevel=0.02)
    for sx in (-2.28, 2.28):
        add_box(bm, (1.65, 0.22, 0.26), (sx, 0.0, 3.35), bevel=0.015)
    new_mesh_obj("Stone", bm, mat_stone, smooth=False)

    bm_t = bmesh.new()
    add_box(bm_t, (4.1, 0.92, 0.22), (0.0, 0.0, 4.78), bevel=0.03)
    add_box(bm_t, (3.4, 0.58, 0.24), (0.0, 0.0, 4.98), bevel=0.03)
    for sx in (-2.38, 2.38):
        add_box(bm_t, (2.15, 0.78, 0.20), (sx, 0.0, 3.82), bevel=0.03)
    new_mesh_obj("Roof", bm_t, mat_tile, smooth=False)

    bm_p = bmesh.new()
    add_box(bm_p, (1.55, 0.30, 0.48), (0.0, 0.0, 4.16), bevel=0.015)
    new_mesh_obj("Plaque", bm_p, mat_plaque, smooth=False)


def _hongqiao_z(y: float) -> float:
    """Smooth parabolic camber for Northern Song rainbow arch bridge (flush at y = +/-4.45 m)."""
    u = max(-1.0, min(1.0, y / 4.45))
    return 0.06 + 1.56 * (1.0 - u * u)


def build_hongqiao_bridge():
    """Iconic *Qingming Scroll* arched timber rainbow bridge (虹桥), spanning Y in [-4.5, 4.5] m."""
    mat_arch = make_mat("HongqiaoArchTimber", (0.16, 0.075, 0.036, 1.0), roughness=0.62)
    mat_deck = make_mat("HongqiaoDeckPlank", (0.28, 0.19, 0.11, 1.0), roughness=0.76)
    mat_rail = make_mat("HongqiaoVermilion", (0.46, 0.085, 0.055, 1.0), roughness=0.46)
    mat_stone = make_mat("AbutmentGranite", (0.32, 0.31, 0.28, 1.0), roughness=0.84)
    mat_finial = make_mat("LotusFinial", (0.76, 0.64, 0.36, 1.0), roughness=0.38, metallic=0.22)
    mat_roof = make_mat("LampRoofSlate", (0.13, 0.16, 0.20, 1.0), roughness=0.64)
    mat_glow = make_mat(
        "BridgeLampGlow",
        (1.0, 0.78, 0.34, 1.0),
        roughness=0.42,
        emission_rgba=(1.0, 0.60, 0.16, 1.0),
        emission_strength=6.8,
    )

    bm_stone = bmesh.new()
    for sy in (-4.38, 4.38):
        add_box(bm_stone, (5.75, 0.78, 0.42), (0.0, sy, -0.08), bevel=0.025)
    new_mesh_obj("Abutments", bm_stone, mat_stone, smooth=False)

    # Interlocking polygonal cantilever arch ribs + cross-tie binder beams
    bm_arch = bmesh.new()
    rib_ys = [-4.35, -3.20, -1.95, -0.65, 0.65, 1.95, 3.20, 4.35]
    for rx in (-2.42, -1.22, 0.0, 1.22, 2.42):
        for i in range(len(rib_ys) - 1):
            y0, y1 = rib_ys[i], rib_ys[i + 1]
            z0, z1 = _hongqiao_z(y0) - 0.19, _hongqiao_z(y1) - 0.19
            mid = (rx, (y0 + y1) * 0.5, (z0 + z1) * 0.5)
            seg_len = math.hypot(y1 - y0, z1 - z0) + 0.14
            ang = math.atan2(z1 - z0, y1 - y0)
            w = 0.24 if abs(rx) > 2.0 else 0.18
            add_box(bm_arch, (w, seg_len, 0.22), mid, rot_xyz=(ang, 0.0, 0.0))
        # Secondary woven lower arch chords framing the iconic side lattice silhouette
        if abs(rx) > 2.0:
            for i in range(1, len(rib_ys) - 2):
                y0, y1 = rib_ys[i] - 0.28, rib_ys[i + 1] + 0.28
                z0, z1 = _hongqiao_z(y0) - 0.34, _hongqiao_z(y1) - 0.34
                mid = (rx * 1.03, (y0 + y1) * 0.5, (z0 + z1) * 0.5)
                seg_len = math.hypot(y1 - y0, z1 - z0)
                ang = math.atan2(z1 - z0, y1 - y0)
                add_box(bm_arch, (0.14, seg_len, 0.14), mid, rot_xyz=(ang, 0.0, 0.0))
    for ty in rib_ys[1:-1]:
        tz = _hongqiao_z(ty) - 0.28
        add_box(bm_arch, (5.42, 0.20, 0.18), (0.0, ty, tz), bevel=0.015)
    new_mesh_obj("ArchTruss", bm_arch, mat_arch, smooth=False)

    # Smooth cambered anti-slip plank deck (ramp approach with zero stairs)
    bm_deck = bmesh.new()
    steps = 22
    for i in range(steps):
        y0 = -4.40 + (8.80 * i) / steps
        y1 = -4.40 + (8.80 * (i + 1)) / steps
        z0, z1 = _hongqiao_z(y0), _hongqiao_z(y1)
        ym = (y0 + y1) * 0.5
        zm = (z0 + z1) * 0.5
        seg = math.hypot(y1 - y0, z1 - z0) + 0.03
        ang = math.atan2(z1 - z0, y1 - y0)
        add_box(bm_deck, (5.16, seg, 0.11), (0.0, ym, zm), rot_xyz=(ang, 0.0, 0.0), bevel=0.01)
    # Raised twin grip ribs marking wheel/pedestrian edges
    for i in range(steps):
        if i % 2 == 0:
            ym = -4.40 + (8.80 * (i + 0.5)) / steps
            zm = _hongqiao_z(ym) + 0.06
            add_box(bm_deck, (4.76, 0.07, 0.025), (0.0, ym, zm))
    new_mesh_obj("Deck", bm_deck, mat_deck, smooth=False)

    # Sweeping vermilion side balustrades, newel posts, decorative mid-rails, lotus finials & 4 lamps
    bm_rail = bmesh.new()
    bm_fin = bmesh.new()
    bm_roof = bmesh.new()
    bm_glow = bmesh.new()
    post_count = 11
    post_ys = [-4.20 + (8.40 * i) / (post_count - 1) for i in range(post_count)]
    for sx in (-2.56, 2.56):
        for i, py in enumerate(post_ys):
            pz = _hongqiao_z(py)
            is_end = i in (0, post_count - 1)
            ph = 2.42 if is_end else 0.96
            add_box(bm_rail, (0.16, 0.16, ph), (sx, py, pz + ph * 0.5), bevel=0.015)
            if is_end:
                add_box(bm_glow, (0.30, 0.30, 0.42), (sx, py, pz + ph + 0.18), bevel=0.02)
                add_box(bm_roof, (0.56, 0.56, 0.10), (sx, py, pz + ph + 0.43), bevel=0.02)
                add_box(bm_roof, (0.34, 0.34, 0.11), (sx, py, pz + ph + 0.52), bevel=0.02)
                add_lathe(bm_fin, [(0.08, 0.0), (0.04, 0.12), (0.01, 0.18)], segments=10, center=(sx, py, pz + ph + 0.57))
            else:
                add_lathe(bm_fin, [(0.105, 0.0), (0.115, 0.08), (0.055, 0.17), (0.015, 0.22)], segments=10, center=(sx, py, pz + ph))
        for i in range(post_count - 1):
            y0, y1 = post_ys[i], post_ys[i + 1]
            z0, z1 = _hongqiao_z(y0), _hongqiao_z(y1)
            ym = (y0 + y1) * 0.5
            zm = (z0 + z1) * 0.5
            seg = math.hypot(y1 - y0, z1 - z0) + 0.04
            ang = math.atan2(z1 - z0, y1 - y0)
            add_box(bm_rail, (0.14, seg, 0.10), (sx, ym, zm + 0.86), rot_xyz=(ang, 0.0, 0.0), bevel=0.01)
            add_box(bm_rail, (0.09, seg, 0.07), (sx, ym, zm + 0.48), rot_xyz=(ang, 0.0, 0.0))
            add_box(bm_rail, (0.12, seg, 0.11), (sx, ym, zm + 0.14), rot_xyz=(ang, 0.0, 0.0))
            # Diagonal lattice X strut inside each balustrade bay
            add_box(bm_rail, (0.06, seg * 0.62, 0.05), (sx, ym, zm + 0.67), rot_xyz=(ang + 0.42, 0.0, 0.0))
            add_box(bm_rail, (0.06, seg * 0.62, 0.05), (sx, ym, zm + 0.67), rot_xyz=(ang - 0.42, 0.0, 0.0))
    new_mesh_obj("Balustrade", bm_rail, mat_rail, smooth=False)
    new_mesh_obj("Finials", bm_fin, mat_finial, smooth=True)
    new_mesh_obj("LampRoofs", bm_roof, mat_roof, smooth=False)
    new_mesh_obj("LampGlows", bm_glow, mat_glow, smooth=False)


def build_grain_barge():
    """Northern Song cargo grain barge (*caochuan* 漕船), length 6.6 m along +X, clears Hongqiao arch."""
    mat_hull = make_mat("BargeHull", (0.19, 0.11, 0.06, 1.0), roughness=0.68)
    mat_deck = make_mat("BargeDeck", (0.34, 0.23, 0.13, 1.0), roughness=0.76)
    mat_cabin = make_mat("BargeCabin", (0.13, 0.14, 0.15, 1.0), roughness=0.80)
    mat_sack = make_mat("BurlapSack", (0.56, 0.44, 0.24, 1.0), roughness=0.88)
    mat_crate = make_mat("CargoCrate", (0.38, 0.24, 0.11, 1.0), roughness=0.72)
    mat_jar = make_mat("CargoJar", (0.44, 0.20, 0.09, 1.0), roughness=0.38)
    mat_glow = make_mat(
        "ProwLanternGlow",
        (1.0, 0.72, 0.26, 1.0),
        roughness=0.45,
        emission_rgba=(1.0, 0.56, 0.14, 1.0),
        emission_strength=6.4,
    )

    bm = bmesh.new()
    xs = [-3.3, -2.6, -1.7, -0.4, 0.9, 2.0, 2.7, 3.3]
    ws = [0.42, 0.84, 1.08, 1.14, 1.12, 0.96, 0.66, 0.24]
    kzs = [0.36, 0.06, -0.05, -0.07, -0.07, -0.04, 0.10, 0.42]
    gzs = [0.68, 0.50, 0.44, 0.42, 0.42, 0.45, 0.54, 0.76]
    secs = []
    for x, w, kz, gz in zip(xs, ws, kzs, gzs):
        bw = w * 0.72
        secs.append([
            bm.verts.new((x, -w, gz)),
            bm.verts.new((x, -bw, kz)),
            bm.verts.new((x, bw, kz)),
            bm.verts.new((x, w, gz)),
        ])
    for i in range(len(secs) - 1):
        s0, s1 = secs[i], secs[i + 1]
        for k in range(3):
            bm.faces.new((s0[k], s1[k], s1[k + 1], s0[k + 1]))
    bmesh.ops.solidify(bm, geom=bm.faces[:], thickness=0.06)
    # Rear steering sweep oar
    add_box(bm, (2.2, 0.08, 0.07), (-3.75, 0.34, 0.48), rot_xyz=(0.0, 0.24, -0.18))
    add_cyl(bm, 0.032, 0.032, 1.02, segments=8, center=(2.95, 0.0, 0.76))
    new_mesh_obj("Hull", bm, mat_hull, smooth=False)

    bm_d = bmesh.new()
    add_box(bm_d, (5.2, 1.88, 0.08), (0.0, 0.0, 0.26))
    new_mesh_obj("Deck", bm_d, mat_deck, smooth=False)

    # Low rear helmsman woven-bamboo shelter (peak z = 1.24 m)
    bm_c = bmesh.new()
    add_box(bm_c, (1.42, 1.56, 0.56), (-1.78, 0.0, 0.62), bevel=0.06)
    add_box(bm_c, (1.56, 1.72, 0.28), (-1.78, 0.0, 1.00), bevel=0.12)
    new_mesh_obj("Cabin", bm_c, mat_cabin, smooth=True)

    bm_s = bmesh.new()
    for sx, sy, sz in [(0.15, -0.36, 0.48), (0.15, 0.32, 0.48), (0.95, -0.30, 0.48), (0.95, 0.34, 0.48), (0.52, 0.0, 0.76)]:
        add_box(bm_s, (0.74, 0.52, 0.32), (sx, sy, sz), bevel=0.10)
    new_mesh_obj("Sacks", bm_s, mat_sack, smooth=True)

    bm_k = bmesh.new()
    add_box(bm_k, (0.64, 0.58, 0.52), (-0.64, -0.34, 0.54), bevel=0.02)
    add_box(bm_k, (0.58, 0.56, 0.46), (-0.62, 0.34, 0.51), bevel=0.02)
    new_mesh_obj("Crates", bm_k, mat_crate, smooth=False)

    bm_j = bmesh.new()
    for jx, jy in [(1.68, -0.26), (1.74, 0.26)]:
        add_lathe(bm_j, [(0.12, 0.30), (0.24, 0.48), (0.21, 0.68), (0.11, 0.78)], segments=12, center=(jx, jy, 0.0))
    new_mesh_obj("Jars", bm_j, mat_jar, smooth=True)

    bm_g = bmesh.new()
    add_lathe(bm_g, [(0.08, 1.02), (0.16, 1.18), (0.08, 1.34)], segments=12, center=(3.06, 0.0, 0.0))
    new_mesh_obj("ProwLantern", bm_g, mat_glow, smooth=True)


def build_promenade_lamp():
    """Ornate Northern Song stone-plinth quay/promenade lantern post (h ~2.7 m)."""
    mat_stone = make_mat("PlinthGranite", (0.29, 0.28, 0.25, 1.0), roughness=0.84)
    mat_wood = make_mat("LampShaftLacquer", (0.24, 0.11, 0.06, 1.0), roughness=0.54)
    mat_roof = make_mat("LampCapSlate", (0.14, 0.17, 0.22, 1.0), roughness=0.64)
    mat_glow = make_mat(
        "PromenadeGlow",
        (1.0, 0.80, 0.36, 1.0),
        roughness=0.40,
        emission_rgba=(1.0, 0.64, 0.18, 1.0),
        emission_strength=6.8,
    )
    bm_s = bmesh.new()
    add_lathe(bm_s, [(0.30, 0.0), (0.28, 0.16), (0.20, 0.28), (0.15, 0.46)], segments=8)
    new_mesh_obj("Plinth", bm_s, mat_stone, smooth=False)

    bm_w = bmesh.new()
    add_box(bm_w, (0.13, 0.13, 1.72), (0.0, 0.0, 1.30), bevel=0.015)
    add_box(bm_w, (0.34, 0.34, 0.09), (0.0, 0.0, 2.15), bevel=0.015)
    for cx in (-0.13, 0.13):
        for cy in (-0.13, 0.13):
            add_box(bm_w, (0.032, 0.032, 0.38), (cx, cy, 2.38))
    new_mesh_obj("Shaft", bm_w, mat_wood, smooth=False)

    bm_g = bmesh.new()
    add_box(bm_g, (0.24, 0.24, 0.34), (0.0, 0.0, 2.37), bevel=0.015)
    new_mesh_obj("Firebox", bm_g, mat_glow, smooth=False)

    bm_r = bmesh.new()
    add_box(bm_r, (0.56, 0.56, 0.08), (0.0, 0.0, 2.59), bevel=0.02)
    add_box(bm_r, (0.36, 0.36, 0.09), (0.0, 0.0, 2.67), bevel=0.02)
    add_box(bm_r, (0.14, 0.14, 0.09), (0.0, 0.0, 2.75), bevel=0.02)
    new_mesh_obj("Cap", bm_r, mat_roof, smooth=False)


def build_oxcart():
    """Two-wheeled spoked Song dynasty merchant cargo cart oriented along +X."""
    mat_wood = make_mat("CartTimber", (0.26, 0.15, 0.08, 1.0), roughness=0.72)
    mat_iron = make_mat("WheelRimIron", (0.16, 0.16, 0.18, 1.0), roughness=0.52, metallic=0.68)
    mat_tarp = make_mat("WovenTarp", (0.58, 0.45, 0.26, 1.0), roughness=0.86)
    mat_band = make_mat("RopeBand", (0.34, 0.14, 0.08, 1.0), roughness=0.76)

    bm_w = bmesh.new()
    bm_i = bmesh.new()
    r_wh = 0.54
    for sy in (-0.72, 0.72):
        add_cyl(bm_w, 0.11, 0.11, 0.16, segments=10, center=(0.0, sy, r_wh), rot_xyz=(math.pi * 0.5, 0.0, 0.0))
        for k in range(12):
            a0 = (k / 12.0) * math.tau
            a1 = ((k + 1) / 12.0) * math.tau
            am = (a0 + a1) * 0.5
            seg = 2.0 * r_wh * math.sin(math.pi / 12.0) + 0.015
            add_box(bm_i, (seg, 0.08, 0.065), (math.cos(am) * r_wh, sy, r_wh + math.sin(am) * r_wh), rot_xyz=(0.0, -am + math.pi * 0.5, 0.0))
        for k in range(4):
            a = (k / 4.0) * math.pi
            add_box(bm_w, (r_wh * 1.92, 0.045, 0.05), (0.0, sy, r_wh), rot_xyz=(0.0, a, 0.0))
    add_box(bm_w, (0.11, 1.56, 0.11), (0.0, 0.0, r_wh))
    add_box(bm_w, (1.76, 1.18, 0.10), (-0.08, 0.0, r_wh + 0.10))
    for sy in (-0.54, 0.54):
        add_box(bm_w, (1.74, 0.07, 0.34), (-0.08, sy, r_wh + 0.30))
        add_box(bm_w, (1.28, 0.075, 0.075), (1.36, sy * 0.78, r_wh - 0.06), rot_xyz=(0.0, 0.24, 0.0))
    add_box(bm_w, (0.08, 0.92, 0.07), (1.88, 0.0, r_wh - 0.18))
    new_mesh_obj("Frame", bm_w, mat_wood, smooth=False)
    new_mesh_obj("WheelRims", bm_i, mat_iron, smooth=False)

    bm_t = bmesh.new()
    add_box(bm_t, (1.58, 1.06, 0.58), (-0.10, 0.0, r_wh + 0.56), bevel=0.18)
    new_mesh_obj("CargoTarp", bm_t, mat_tarp, smooth=True)

    bm_b = bmesh.new()
    for bx in (-0.52, 0.0, 0.44):
        add_box(bm_b, (0.07, 1.11, 0.56), (bx, 0.0, r_wh + 0.55), bevel=0.02)
    new_mesh_obj("Straps", bm_b, mat_band, smooth=False)


def _add_loft_tube(bm, slices, segments=14, cap_start=True, cap_end=True, fold_amp=0.0, fold_freq=7):
    """Loft elliptical slices: list of (cx, cy, cz, rx, ry) with optional drapery flute folds."""
    rings = []
    for idx, (cx, cy, cz, rx, ry) in enumerate(slices):
        ring = []
        t = idx / max(len(slices) - 1, 1)
        for s in range(segments):
            a = (s / segments) * math.tau
            fold = 1.0 + fold_amp * (1.0 - t) * (math.sin(a * fold_freq) * 0.65 + math.cos(a * (fold_freq + 3) + 0.7) * 0.35)
            ring.append(bm.verts.new((cx + math.cos(a) * rx * fold, cy + math.sin(a) * ry * fold, cz)))
        rings.append(ring)
    for i in range(len(rings) - 1):
        r0, r1 = rings[i], rings[i + 1]
        for s in range(segments):
            sn = (s + 1) % segments
            bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
    if cap_start and rings:
        bm.faces.new(list(reversed(rings[0])))
    if cap_end and rings:
        bm.faces.new(rings[-1])


def _add_spine_loft(bm, slices, segments=14):
    """Loft quadruped body along +X axis: list of (x, z_center, half_width_y, half_height_z)."""
    rings = []
    for x, zc, ry, rz in slices:
        ring = []
        for s in range(segments):
            a = (s / segments) * math.tau
            ring.append(bm.verts.new((x, math.cos(a) * ry, zc + math.sin(a) * rz)))
        rings.append(ring)
    for i in range(len(rings) - 1):
        r0, r1 = rings[i], rings[i + 1]
        for s in range(segments):
            sn = (s + 1) % segments
            bm.faces.new((r0[s], r1[s], r1[sn], r0[sn]))
    bm.faces.new(rings[0])
    bm.faces.new(list(reversed(rings[-1])))


def build_song_robe_male():
    """Single-mesh sculpted Northern Song *daopao* pleated long robe with draped sleeves & sash.

    Loaded by Bevy via Primitive0 for hardware-shared instancing across 1,600+ citizens tinted with
    18 Song mineral dyes and Poly Haven linen-fabric PBR normal/ARM maps.
    """
    mat_linen = bpy.data.materials.new(name="NeutralRobeBase")
    mat_linen.use_nodes = True
    bm = bmesh.new()
    # Grounded boot peeks + flowing pleated lower skirt -> cinched waist sash -> rounded shoulders -> collar
    _add_loft_tube(
        bm,
        [
            (0.02, 0.0, 0.02, 0.25, 0.29),
            (0.01, 0.0, 0.22, 0.27, 0.31),
            (0.00, 0.0, 0.50, 0.23, 0.27),
            (0.00, 0.0, 0.78, 0.175, 0.215),
            (0.00, 0.0, 0.87, 0.195, 0.238),  # sculpted folded waist sash band
            (0.00, 0.0, 0.94, 0.172, 0.212),
            (0.01, 0.0, 1.14, 0.20, 0.255),
            (0.00, 0.0, 1.29, 0.185, 0.268),  # sloped draped shoulders
            (0.00, 0.0, 1.37, 0.115, 0.140),  # standing Song crossed lapel collar
        ],
        segments=18,
        fold_amp=0.11,
        fold_freq=7,
    )
    # Wide draped Song bell sleeves flanking both sides
    for sy in (-1.0, 1.0):
        _add_loft_tube(
            bm,
            [
                (0.04, sy * 0.29, 0.74, 0.125, 0.095),
                (0.03, sy * 0.28, 0.96, 0.112, 0.092),
                (0.01, sy * 0.25, 1.18, 0.098, 0.092),
                (0.00, sy * 0.20, 1.28, 0.088, 0.082),
            ],
            segments=10,
            fold_amp=0.07,
            fold_freq=4,
        )
    new_mesh_obj("SongRobe", bm, mat_linen, smooth=True, uv_scale=2.2, ground_ao=True)


def build_song_head():
    """Single-mesh proportioned stylized-realistic head, jaw, nose bridge, ears & neck facing +X."""
    mat_skin = bpy.data.materials.new(name="NeutralSkinBase")
    mat_skin.use_nodes = True
    bm = bmesh.new()
    _add_loft_tube(
        bm,
        [
            (0.00, 0.0, 0.00, 0.068, 0.068),
            (0.00, 0.0, 0.09, 0.064, 0.064),
            (0.03, 0.0, 0.14, 0.112, 0.098),  # chin & jaw taper
            (0.025, 0.0, 0.21, 0.148, 0.132), # cheeks
            (0.015, 0.0, 0.29, 0.158, 0.142), # brow & cranium
            (0.00, 0.0, 0.36, 0.144, 0.132),
            (-0.01, 0.0, 0.41, 0.088, 0.082),
        ],
        segments=16,
    )
    # Sculpted nose bridge facing +X and subtle ears
    add_box(bm, (0.055, 0.032, 0.078), (0.165, 0.0, 0.242), rot_xyz=(0.0, -0.26, 0.0), bevel=0.012)
    for sy in (-0.138, 0.138):
        add_box(bm, (0.042, 0.028, 0.068), (0.005, sy, 0.248), bevel=0.01)
    new_mesh_obj("SongHead", bm, mat_skin, smooth=True, uv_scale=3.0, ground_ao=False)


def build_song_hero_coat():
    """Bespoke layered *Xingzhe* wandering swordsman martial coat facing +X (origin at hips z=0)."""
    mat_coat = make_mat("HeroIvoryLinen", (0.78, 0.75, 0.68, 1.0), roughness=0.80, kind="weave")
    mat_trim = make_mat("HeroIndigoTrim", (0.07, 0.14, 0.22, 1.0), roughness=0.68, kind="weave")
    mat_sash = make_mat("HeroCrimsonScarf", (0.48, 0.075, 0.055, 1.0), roughness=0.64, kind="weave")
    mat_leather = make_mat("HeroLeatherBelt", (0.15, 0.09, 0.05, 1.0), roughness=0.46, kind="metal")
    mat_jade = make_mat("HeroCeladonJade", (0.16, 0.56, 0.44, 1.0), roughness=0.22, kind="ceramic")

    bm_c = bmesh.new()
    _add_loft_tube(
        bm_c,
        [
            (-0.02, 0.0, 0.00, 0.29, 0.34),
            (-0.01, 0.0, 0.26, 0.25, 0.30),
            (0.00, 0.0, 0.54, 0.185, 0.235),
            (0.01, 0.0, 0.78, 0.215, 0.285),
            (0.00, 0.0, 0.96, 0.195, 0.298),
            (0.00, 0.0, 1.05, 0.125, 0.155),
        ],
        segments=20,
        fold_amp=0.12,
        fold_freq=8,
    )
    for sy in (-1.0, 1.0):
        _add_loft_tube(
            bm_c,
            [
                (0.07, sy * 0.31, 0.48, 0.105, 0.088),
                (0.04, sy * 0.30, 0.70, 0.118, 0.098),
                (0.01, sy * 0.26, 0.90, 0.105, 0.095),
            ],
            segments=12,
            fold_amp=0.06,
            fold_freq=5,
        )
    new_mesh_obj("HeroCoat", bm_c, mat_coat, smooth=True, uv_scale=2.5)

    bm_t = bmesh.new()
    for sy in (-1.0, 1.0):
        add_box(bm_t, (0.08, 0.09, 0.44), (0.175, sy * 0.07, 0.82), rot_xyz=(sy * 0.38, -0.10, 0.0), bevel=0.018)
        # Wrapped dark forearm bracers
        add_cyl(bm_t, 0.076, 0.092, 0.24, segments=12, center=(0.08, sy * 0.31, 0.50), rot_xyz=(0.0, 0.14, 0.0))
        # Armored layered shoulder pauldrons
        add_box(bm_t, (0.24, 0.16, 0.11), (0.00, sy * 0.28, 0.95), rot_xyz=(sy * 0.44, 0.0, 0.0), bevel=0.025)
    new_mesh_obj("HeroTrim", bm_t, mat_trim, smooth=True, uv_scale=3.0)

    bm_s = bmesh.new()
    _add_loft_tube(
        bm_s,
        [
            (0.00, 0.0, 0.96, 0.168, 0.215),
            (0.00, 0.0, 1.05, 0.156, 0.198),
        ],
        segments=16,
        fold_amp=0.08,
        fold_freq=6,
    )
    add_box(bm_s, (0.12, 0.15, 0.48), (-0.20, 0.06, 0.78), rot_xyz=(0.12, 0.42, 0.0), bevel=0.025)
    new_mesh_obj("HeroScarf", bm_s, mat_sash, smooth=True, uv_scale=3.0)

    bm_l = bmesh.new()
    _add_loft_tube(bm_l, [(0.0, 0.0, 0.49, 0.205, 0.258), (0.0, 0.0, 0.59, 0.202, 0.254)], segments=18)
    new_mesh_obj("HeroBelt", bm_l, mat_leather, smooth=True, uv_scale=3.5)

    bm_j = bmesh.new()
    add_cyl(bm_j, 0.068, 0.068, 0.022, segments=16, center=(0.12, -0.245, 0.41), rot_xyz=(1.42, 0.0, 0.35))
    new_mesh_obj("HeroJade", bm_j, mat_jade, smooth=True, uv_scale=4.0)


def build_sika_deer():
    """Graceful sculpted Northern Song spotted sika deer (*梅花鹿*) facing +X, hooves at z=0."""
    mat_coat = make_mat("SikaDeerCoat", (0.44, 0.23, 0.095, 1.0), roughness=0.82, kind="deer_coat")
    mat_belly = make_mat("DeerCreamCloth", (0.76, 0.70, 0.58, 1.0), roughness=0.88, kind="weave")
    mat_hoof = make_mat("DeerHoofIron", (0.07, 0.06, 0.055, 1.0), roughness=0.44, kind="stone")
    mat_antler = make_mat("StagAntlerWood", (0.62, 0.54, 0.40, 1.0), roughness=0.66, kind="wood")

    bm = bmesh.new()
    _add_spine_loft(
        bm,
        [
            (-0.62, 0.88, 0.08, 0.09),
            (-0.48, 0.90, 0.21, 0.22),
            (-0.18, 0.87, 0.20, 0.22),
            (0.18, 0.89, 0.22, 0.25),
            (0.45, 0.95, 0.17, 0.21),
            (0.60, 1.16, 0.105, 0.125), # sleek angled neck
            (0.72, 1.35, 0.095, 0.105), # cranium
            (0.89, 1.31, 0.058, 0.062), # tapered muzzle
            (0.98, 1.29, 0.036, 0.038),
        ],
        segments=14,
    )
    # 4 slender tapered legs
    for lx, ly in ((-0.44, -0.13), (-0.44, 0.13), (0.34, -0.13), (0.34, 0.13)):
        add_cyl(bm, 0.034, 0.072, 0.44, segments=10, center=(lx, ly, 0.62))
        add_cyl(bm, 0.025, 0.035, 0.40, segments=10, center=(lx + (0.03 if lx < 0 else -0.02), ly, 0.24))
    # Cupped alert ears
    for sy in (-1.0, 1.0):
        add_box(bm, (0.06, 0.13, 0.04), (0.67, sy * 0.135, 1.44), rot_xyz=(sy * 0.48, -0.20, -sy * 0.35), bevel=0.014)
    new_mesh_obj("DeerBody", bm, mat_coat, smooth=True, uv_scale=1.6)

    bm_b = bmesh.new()
    _add_spine_loft(bm_b, [(-0.66, 0.86, 0.055, 0.075), (-0.75, 0.82, 0.025, 0.045)], segments=8)
    new_mesh_obj("DeerTail", bm_b, mat_belly, smooth=True)

    bm_h = bmesh.new()
    for lx, ly in ((-0.41, -0.13), (-0.41, 0.13), (0.32, -0.13), (0.32, 0.13)):
        add_cyl(bm_h, 0.034, 0.027, 0.08, segments=8, center=(lx, ly, 0.04))
    add_box(bm_h, (0.04, 0.045, 0.035), (0.99, 0.0, 1.295), bevel=0.01)
    new_mesh_obj("DeerHooves", bm_h, mat_hoof, smooth=False)

    bm_a = bmesh.new()
    for sy in (-1.0, 1.0):
        add_cyl(bm_a, 0.022, 0.012, 0.40, segments=8, center=(0.68, sy * 0.12, 1.59), rot_xyz=(sy * 0.40, -0.34, 0.0))
        add_cyl(bm_a, 0.014, 0.008, 0.22, segments=7, center=(0.74, sy * 0.18, 1.66), rot_xyz=(sy * 0.56, 0.52, 0.0))
        add_cyl(bm_a, 0.012, 0.006, 0.18, segments=7, center=(0.62, sy * 0.21, 1.75), rot_xyz=(sy * 0.28, -0.58, 0.0))
    new_mesh_obj("DeerAntlers", bm_a, mat_antler, smooth=True)


def build_mountain_wolf():
    """Sleek sculpted predatory *苍狼* mountain wolf facing +X, paws at z=0."""
    mat_fur = make_mat("MountainWolfFur", (0.24, 0.25, 0.28, 1.0), roughness=0.86, kind="wolf_fur")
    mat_ruff = make_mat("WolfRuffFur", (0.50, 0.49, 0.46, 1.0), roughness=0.88, kind="wolf_fur")
    mat_eye = make_mat("WolfAmberEye", (1.0, 0.72, 0.16, 1.0), roughness=0.15, emission_rgba=(1.0, 0.65, 0.12, 1.0), emission_strength=4.5)

    bm = bmesh.new()
    _add_spine_loft(
        bm,
        [
            (-0.62, 0.58, 0.09, 0.10),
            (-0.42, 0.61, 0.18, 0.19),
            (-0.08, 0.59, 0.16, 0.18), # tucked athletic flank
            (0.28, 0.63, 0.22, 0.24),  # muscular shoulder chest
            (0.54, 0.72, 0.15, 0.16),
            (0.72, 0.76, 0.13, 0.13),  # broad head
            (0.96, 0.72, 0.065, 0.068),# snout
            (1.06, 0.71, 0.038, 0.038),
        ],
        segments=14,
    )
    # Bushy swept tail
    _add_spine_loft(bm, [(-0.58, 0.57, 0.07, 0.07), (-0.84, 0.47, 0.095, 0.095), (-1.12, 0.35, 0.035, 0.035)], segments=10)
    for lx, ly in ((-0.39, -0.12), (-0.39, 0.12), (0.31, -0.13), (0.31, 0.13)):
        add_cyl(bm, 0.044, 0.076, 0.32, segments=10, center=(lx, ly, 0.42))
        add_cyl(bm, 0.038, 0.046, 0.28, segments=10, center=(lx + 0.02, ly, 0.14))
    for sy in (-0.085, 0.085):
        add_cyl(bm, 0.048, 0.008, 0.17, segments=8, center=(0.68, sy, 0.92), rot_xyz=(sy * 1.4, 0.18, 0.0))
    new_mesh_obj("WolfBody", bm, mat_fur, smooth=True, uv_scale=2.0)

    bm_r = bmesh.new()
    _add_spine_loft(bm_r, [(0.24, 0.62, 0.225, 0.235), (0.44, 0.69, 0.21, 0.215), (0.58, 0.73, 0.14, 0.14)], segments=12)
    new_mesh_obj("WolfRuff", bm_r, mat_ruff, smooth=True, uv_scale=2.2)

    bm_e = bmesh.new()
    for sy in (-0.068, 0.068):
        add_box(bm_e, (0.036, 0.036, 0.032), (0.83, sy, 0.79), bevel=0.012)
    new_mesh_obj("WolfEyes", bm_e, mat_eye, smooth=True)


def build_wild_boar():
    """Heavy-shouldered sculpted *山猪* wild boar with dorsal bristles & curved ivory tusks facing +X."""
    mat_hide = make_mat("WildBoarHide", (0.16, 0.11, 0.078, 1.0), roughness=0.88, kind="boar_hide")
    mat_tusk = make_mat("BoarIvoryTusk", (0.80, 0.74, 0.60, 1.0), roughness=0.32, kind="ceramic")

    bm = bmesh.new()
    _add_spine_loft(
        bm,
        [
            (-0.56, 0.46, 0.10, 0.11),
            (-0.38, 0.50, 0.24, 0.24),
            (0.00, 0.56, 0.28, 0.30),
            (0.32, 0.59, 0.29, 0.32),  # massive front shoulders
            (0.56, 0.54, 0.19, 0.21),
            (0.78, 0.46, 0.11, 0.11),  # wedge boar head
            (0.88, 0.44, 0.088, 0.088),
        ],
        segments=14,
    )
    add_box(bm, (0.76, 0.085, 0.14), (0.10, 0.0, 0.87), rot_xyz=(0.0, -0.14, 0.0), bevel=0.025)
    for lx, ly in ((-0.34, -0.16), (-0.34, 0.16), (0.29, -0.17), (0.29, 0.17)):
        add_cyl(bm, 0.046, 0.078, 0.38, segments=10, center=(lx, ly, 0.19))
    for sy in (-0.15, 0.15):
        add_box(bm, (0.06, 0.11, 0.04), (0.50, sy, 0.74), rot_xyz=(sy * 2.1, 0.0, 0.0), bevel=0.012)
    new_mesh_obj("BoarBody", bm, mat_hide, smooth=True, uv_scale=2.0)

    bm_t = bmesh.new()
    for sy in (-1.0, 1.0):
        add_cyl(bm_t, 0.030, 0.007, 0.26, segments=8, center=(0.79, sy * 0.135, 0.51), rot_xyz=(-sy * 0.42, 0.52, 0.0))
    new_mesh_obj("BoarTusks", bm_t, mat_tusk, smooth=True)


ASSETS = {
    "wine_jar": lambda: build_wine_jar(1.02, (0.42, 0.19, 0.085, 1.0)),
    "wine_vat": lambda: build_wine_jar(1.52, (0.31, 0.15, 0.072, 1.0)),
    "tea_table": build_tea_table,
    "song_lantern": build_song_lantern,
    "bronze_ding": build_bronze_ding,
    "sampan_boat": build_sampan_boat,
    "taihu_rock": build_taihu_rock,
    "stone_lantern": build_stone_lantern,
    "war_drum": build_war_drum,
    "apothecary_cabinet": build_apothecary_cabinet,
    "gourd_douli": build_gourd_douli,
    "stone_paifang": build_stone_arch_paifang,
    "hongqiao_bridge": build_hongqiao_bridge,
    "grain_barge": build_grain_barge,
    "promenade_lamp": build_promenade_lamp,
    "oxcart": build_oxcart,
    "song_robe_male": build_song_robe_male,
    "song_head": build_song_head,
    "song_hero_coat": build_song_hero_coat,
    "sika_deer": build_sika_deer,
    "mountain_wolf": build_mountain_wolf,
    "wild_boar": build_wild_boar,
}


def main():
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--gltfpack", default=r"E:\Tools\gltfpack\gltfpack.exe")
    args = ap.parse_args(argv)
    os.makedirs(args.out, exist_ok=True)
    total_bytes = 0
    for name, fn in ASSETS.items():
        reset_scene()
        fn()
        path = export_glb(args.out, name, args.gltfpack)
        sz = os.path.getsize(path)
        total_bytes += sz
        print(f"[bake_song_assets] {name}.glb -> {sz / 1024:.1f} KiB")
    print(f"[bake_song_assets] Baked {len(ASSETS)} GLB models ({total_bytes / 1024:.1f} KiB total) -> {args.out}")


if __name__ == "__main__":
    main()
