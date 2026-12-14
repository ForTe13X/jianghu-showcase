#!/usr/bin/env python3
"""
M88 Parallel Blender 5.3.0 PBR Asset Bakery — 2 Northern Song Subterranean Tomb Optical Puzzle Hero GLBs:
  1. m88_song_bronze_mirror_stand.glb (~1.58 m tall — carved lotus plinth + dragon gimbal yoke + specular bronze-silver mirror)
  2. m88_jade_sun_seal_pedestal.glb   (~1.42 m tall — octagonal basalt astronomical sundial altar + luminous jade bi-disc prism)

Both GLBs are triangulated prior to export for MikkTSpace `TANGENT` attributes, grounded flush
at `y_min = 0.0000 m`, verified for bounds/triangles/tangents, and indexed in
`rust/assets/models/m88_tomb_puzzle_manifest.json` (`AR7 66 -> 68`).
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
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m88_tomb_puzzle"
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m88_tomb_puzzle_manifest.json"
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m88_pbr_tex")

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

    rng = np.random.default_rng(8801)
    n1 = rng.normal(0.0, 1.0, (sz, sz)).astype(np.float32)

    # 1. Carved Tomb Basalt Stone (deep cool obsidian-slate with mineral veins)
    vein = np.clip(
        0.5 + 0.24 * np.sin((xx * 10.0 + yy * 6.0) * np.pi) + 0.14 * np.cos(yy * 22.0 * np.pi) + 0.10 * n1,
        0.0,
        1.0,
    )
    basalt = np.stack(
        [0.14 + 0.11 * vein, 0.16 + 0.12 * vein, 0.19 + 0.13 * vein],
        axis=-1,
    )
    save_pair("tomb_basalt", basalt, vein, 4.4)

    # 2. Patinated Song Cast Bronze with Bagua Chased Bands
    chased = np.clip(
        0.5 + 0.26 * np.sin(yy * 28.0 * np.pi) + 0.16 * np.cos(xx * 24.0 * np.pi) + 0.08 * n1,
        0.0,
        1.0,
    )
    verdigris = np.clip((0.46 - chased) * 2.1, 0.0, 1.0)
    bronze = np.stack(
        [
            0.31 - 0.13 * verdigris + 0.09 * chased,
            0.26 + 0.10 * verdigris + 0.07 * chased,
            0.18 + 0.11 * verdigris + 0.03 * chased,
        ],
        axis=-1,
    )
    save_pair("tomb_bronze", bronze, chased, 4.0)

    # 3. Specular Polished Silver-Bronze Mirror Face (subtle concentric lathe polish)
    rad = np.sqrt((xx - 0.5) ** 2 + (yy - 0.5) ** 2)
    polish = np.clip(0.55 + 0.18 * np.sin(rad * 120.0) + 0.04 * n1, 0.0, 1.0)
    mirror = np.stack([0.82 + 0.12 * polish, 0.85 + 0.10 * polish, 0.86 + 0.09 * polish], axis=-1)
    save_pair("tomb_mirror", mirror, polish, 1.2)

    # 4. Luminous Imperial Nephrite Jade (`玄玉璧`)
    jade_h = np.clip(
        0.5 + 0.26 * np.sin((xx * 8.0 - yy * 12.0) * np.pi) + 0.15 * np.cos(rad * 30.0) + 0.07 * n1,
        0.0,
        1.0,
    )
    jade = np.stack(
        [0.14 + 0.14 * jade_h, 0.58 + 0.24 * jade_h, 0.48 + 0.22 * jade_h],
        axis=-1,
    )
    save_pair("tomb_jade", jade, jade_h, 2.8)


WORKER_SCRIPT = r'''
import math
import os
import sys
import bpy
import bmesh
from mathutils import Vector

argv = sys.argv[sys.argv.index("--") + 1:]
asset_name, out_path, tex_dir = argv[0], argv[1], argv[2]

def reset_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)

def make_pbr_mat(name, tex_stem, roughness=0.55, metallic=0.0, emission_rgb=None, emission_strength=0.0):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    if emission_rgb is not None and emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = (*emission_rgb, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    alb_path = os.path.join(tex_dir, f"{tex_stem}_albedo.png")
    if os.path.exists(alb_path):
        img = bpy.data.images.load(alb_path, check_existing=True)
        img.pack()
        tex = nt.nodes.new("ShaderNodeTexImage")
        tex.image = img
        nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])

    nor_path = os.path.join(tex_dir, f"{tex_stem}_normal.png")
    if os.path.exists(nor_path):
        nimg = bpy.data.images.load(nor_path, check_existing=True)
        nimg.colorspace_settings.name = "Non-Color"
        nimg.pack()
        ntex = nt.nodes.new("ShaderNodeTexImage")
        ntex.image = nimg
        nmap = nt.nodes.new("ShaderNodeNormalMap")
        nmap.inputs["Strength"].default_value = 0.85
        nt.links.new(ntex.outputs["Color"], nmap.inputs["Color"])
        nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])
    return mat

def add_lathe_part(name, profile_rz, segments, mat, loc=(0, 0, 0)):
    mesh = bpy.data.meshes.new(name)
    bm = bmesh.new()
    rings = []
    for r, z in profile_rz:
        ring = []
        for s in range(segments):
            ang = (2.0 * math.pi * s) / segments
            v = bm.verts.new((r * math.cos(ang), r * math.sin(ang), z))
            ring.append(v)
        rings.append(ring)
    for k in range(len(rings) - 1):
        r0, r1 = rings[k], rings[k + 1]
        for s in range(segments):
            sn = (s + 1) % segments
            bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
    if profile_rz[0][0] > 0.002:
        bm.faces.new(list(reversed(rings[0])))
    if profile_rz[-1][0] > 0.002:
        bm.faces.new(rings[-1])
    bm.normal_update()
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    obj.location = loc
    obj.data.materials.append(mat)
    bpy.context.collection.objects.link(obj)
    return obj

def add_cyl(name, r1, r2, h, segs, mat, loc=(0, 0, 0), rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_cone_add(vertices=segs, radius1=r1, radius2=r2, depth=h, location=loc, rotation=rot)
    obj = bpy.context.active_object
    obj.name = name
    obj.data.materials.append(mat)
    return obj

def add_torus(name, maj, minr, seg_maj, seg_min, mat, loc=(0, 0, 0), rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_torus_add(
        major_radius=maj, minor_radius=minr,
        major_segments=seg_maj, minor_segments=seg_min,
        location=loc, rotation=rot,
    )
    obj = bpy.context.active_object
    obj.name = name
    obj.data.materials.append(mat)
    return obj

def add_ico(name, radius, subdiv, mat, loc=(0, 0, 0), scale=(1, 1, 1)):
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=subdiv, radius=radius, location=loc)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = scale
    obj.data.materials.append(mat)
    return obj

def build_m88_song_bronze_mirror_stand():
    m_stone = make_pbr_mat("TombBasalt", "tomb_basalt", roughness=0.72, metallic=0.05)
    m_bronze = make_pbr_mat("TombBronze", "tomb_bronze", roughness=0.38, metallic=0.86)
    m_mirror = make_pbr_mat("MirrorDisc", "tomb_mirror", roughness=0.08, metallic=0.96, emission_rgb=(0.45, 0.88, 0.92), emission_strength=0.42)
    m_jade = make_pbr_mat("MirrorJadeGem", "tomb_jade", roughness=0.22, metallic=0.08, emission_rgb=(0.24, 0.92, 0.78), emission_strength=1.35)

    # Octagonal carved lotus stone plinth (`z = 0.00..0.52 m`)
    plinth = [
        (0.42, 0.00), (0.44, 0.08), (0.37, 0.14), (0.30, 0.24),
        (0.27, 0.38), (0.34, 0.46), (0.36, 0.52),
    ]
    add_lathe_part("MirrorPlinth", plinth, 8, m_stone)
    add_torus("PlinthBronzeCollar", 0.345, 0.018, 24, 8, m_bronze, loc=(0, 0, 0.51))

    # Central rotating bronze hub & twin curved dragon-yoke stanchions (`z = 0.52..1.18 m`)
    add_cyl("GimbalHub", 0.13, 0.10, 0.22, 16, m_bronze, loc=(0, 0, 0.62))
    for side in (-1.0, 1.0):
        add_cyl(f"YokeArm_{int(side)}", 0.042, 0.036, 0.54, 12, m_bronze, loc=(0.0, side * 0.34, 0.94), rot=(side * 0.18, 0.0, 0.0))
        add_cyl(f"YokeCross_{int(side)}", 0.038, 0.034, 0.34, 12, m_bronze, loc=(0.0, side * 0.18, 0.69), rot=(side * 1.25, 0.0, 0.0))
        add_ico(f"YokeFinial_{int(side)}", 0.050, 1, m_jade, loc=(0.0, side * 0.39, 1.21))

    # Circular Bagua chased bronze mirror housing facing +X (rotated in Bevy by `yaw_octant * 45°`!)
    # Centered at z = 1.16 m, radius = 0.34 m -> top reaches ~1.58 m!
    add_torus("MirrorOuterRing", 0.34, 0.036, 28, 10, m_bronze, loc=(0, 0, 1.16), rot=(0.0, math.pi * 0.5, 0.0))
    add_torus("MirrorInnerBezel", 0.295, 0.016, 24, 8, m_jade, loc=(0.025, 0, 1.16), rot=(0.0, math.pi * 0.5, 0.0))
    # Specular silver-bronze mirror disc facing +X
    add_cyl("MirrorFaceDisc", 0.295, 0.295, 0.042, 28, m_mirror, loc=(0.018, 0, 1.16), rot=(0.0, math.pi * 0.5, 0.0))
    # Heavy bronze relief backplate with Bagua boss behind disc (-X)
    add_cyl("MirrorBackPlate", 0.31, 0.22, 0.065, 24, m_bronze, loc=(-0.032, 0, 1.16), rot=(0.0, -math.pi * 0.5, 0.0))
    # Top sighting pointer crest indicating +X reflection axis clearly!
    add_cyl("SightPointer", 0.042, 0.010, 0.22, 10, m_jade, loc=(0.09, 0, 1.50), rot=(0.0, 1.12, 0.0))
    add_ico("CrownOrb", 0.048, 2, m_bronze, loc=(0.0, 0, 1.535))

def build_m88_jade_sun_seal_pedestal():
    m_stone = make_pbr_mat("AltarBasalt", "tomb_basalt", roughness=0.70, metallic=0.06)
    m_bronze = make_pbr_mat("AltarBronze", "tomb_bronze", roughness=0.34, metallic=0.88)
    m_jade = make_pbr_mat("AltarJadeBi", "tomb_jade", roughness=0.18, metallic=0.10, emission_rgb=(0.24, 0.96, 0.80), emission_strength=1.55)

    # Stepped octagonal Song astronomical altar plinth (`z = 0.00..0.78 m`)
    altar_prof = [
        (0.56, 0.00), (0.58, 0.10), (0.48, 0.16), (0.44, 0.34),
        (0.36, 0.42), (0.34, 0.62), (0.45, 0.72), (0.47, 0.78),
    ]
    add_lathe_part("AltarBase", altar_prof, 8, m_stone)
    add_torus("AltarGiltRim", 0.46, 0.022, 24, 10, m_bronze, loc=(0, 0, 0.77))
    add_torus("AltarBaseRing", 0.53, 0.020, 24, 8, m_bronze, loc=(0, 0, 0.11))

    # 4 corner bronze astrolabe claws gripping the central jade sun-seal (`z = 0.78..1.28 m`)
    for k in range(4):
        ang = k * (math.pi * 0.5) + math.pi * 0.25
        rx, ry = math.cos(ang), math.sin(ang)
        add_cyl(f"ClawPillar_{k}", 0.036, 0.024, 0.46, 10, m_bronze, loc=(rx * 0.34, ry * 0.34, 0.98), rot=(-ry * 0.22, rx * 0.22, 0))
        add_ico(f"ClawTip_{k}", 0.040, 1, m_jade, loc=(rx * 0.29, ry * 0.29, 1.21))

    # Upright luminous carved Jade Bi-Disc (`玄玉璧`) + concentric bronze armillary ring (`z = 1.06 m`, top `1.42 m`!)
    add_torus("JadeBiDisc", 0.24, 0.072, 32, 12, m_jade, loc=(0, 0, 1.08), rot=(math.pi * 0.5, 0.0, 0.0))
    add_torus("ArmillaryMeridian", 0.33, 0.022, 32, 10, m_bronze, loc=(0, 0, 1.08), rot=(math.pi * 0.5, 0.0, 0.45))
    add_torus("ArmillaryEquator", 0.33, 0.018, 32, 8, m_bronze, loc=(0, 0, 1.08), rot=(0.24, 0.18, 0.0))
    add_ico("JadeCorePrism", 0.095, 2, m_jade, loc=(0, 0, 1.08), scale=(0.85, 0.85, 1.35))

BUILDERS = {
    "m88_song_bronze_mirror_stand": build_m88_song_bronze_mirror_stand,
    "m88_jade_sun_seal_pedestal": build_m88_jade_sun_seal_pedestal,
}

def ground_and_export(out_glb):
    objs = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.mesh.quads_convert_to_tris()
        bpy.ops.uv.smart_project(angle_limit=1.15, island_margin=0.02)
        bpy.ops.object.mode_set(mode="OBJECT")
        o.select_set(False)
    bpy.context.view_layer.update()
    min_z = min((o.matrix_world @ Vector(c)).z for o in objs for c in o.bound_box)
    for o in objs:
        o.location.z -= min_z
    bpy.context.view_layer.update()
    for o in objs:
        o.select_set(True)
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
        o.select_set(False)
    bpy.context.view_layer.update()
    bpy.ops.export_scene.gltf(
        filepath=out_glb,
        export_format="GLB",
        export_yup=True,
        export_texcoords=True,
        export_normals=True,
        export_tangents=True,
        export_materials="EXPORT",
        export_image_format="AUTO",
    )

reset_scene()
BUILDERS[asset_name]()
ground_and_export(out_path)
print(f"BAKED {asset_name} -> {out_path}")
'''


def inspect_glb(glb_path: Path) -> dict:
    raw = glb_path.read_bytes()
    json_len = struct.unpack("<I", raw[12:16])[0]
    gltf = json.loads(raw[20 : 20 + json_len].decode("utf-8"))
    mins = [1e9, 1e9, 1e9]
    maxs = [-1e9, -1e9, -1e9]
    tris = 0
    has_tangents = False
    for mesh in gltf.get("meshes", []):
        for prim in mesh.get("primitives", []):
            attrs = prim.get("attributes", {})
            if "TANGENT" in attrs:
                has_tangents = True
            pos_acc = gltf["accessors"][attrs["POSITION"]]
            if "min" in pos_acc and "max" in pos_acc:
                for k in range(3):
                    mins[k] = min(mins[k], pos_acc["min"][k])
                    maxs[k] = max(maxs[k], pos_acc["max"][k])
            if "indices" in prim:
                tris += gltf["accessors"][prim["indices"]]["count"] // 3
    return {
        "file": glb_path.name,
        "bytes": glb_path.stat().st_size,
        "triangles": tris,
        "has_tangents": has_tangents,
        "y_min": round(mins[1], 4),
        "width_m": round(maxs[0] - mins[0], 3),
        "height_m": round(maxs[1] - mins[1], 3),
        "depth_m": round(maxs[2] - mins[2], 3),
    }


def bake_one(blender_exe: str, worker_path: str, name: str) -> dict:
    out_glb = OUT_DIR / f"{name}.glb"
    cmd = [
        blender_exe,
        "--background",
        "--factory-startup",
        "--python",
        worker_path,
        "--",
        name,
        str(out_glb),
        str(TEX_CACHE_DIR),
    ]
    res = subprocess.run(cmd, capture_output=True, text=True, check=False)
    if res.returncode != 0 or not out_glb.exists():
        raise RuntimeError(f"Blender bake failed for {name}:\n{res.stdout}\n{res.stderr}")
    return inspect_glb(out_glb)


def main() -> None:
    t0 = time.perf_counter()
    blender_exe = find_blender()
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    generate_pbr_kit()

    assets = [
        "m88_song_bronze_mirror_stand",
        "m88_jade_sun_seal_pedestal",
    ]
    fd, wpath = tempfile.mkstemp(prefix="m88_worker_", suffix=".py", dir=str(TEX_CACHE_DIR))
    os.close(fd)
    Path(wpath).write_text(WORKER_SCRIPT, encoding="utf-8")
    try:
        with concurrent.futures.ThreadPoolExecutor(max_workers=2) as ex:
            results = list(ex.map(lambda n: bake_one(blender_exe, wpath, n), assets))
    finally:
        if os.path.exists(wpath):
            os.unlink(wpath)

    manifest = {
        "milestone": "M88",
        "pack": "m88_tomb_puzzle",
        "count": len(results),
        "elapsed_s": round(time.perf_counter() - t0, 2),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    for r in results:
        print(
            f"[M88] {r['file']:32s} | {r['triangles']:5d} tris | "
            f"{r['width_m']:.3f}x{r['height_m']:.3f}x{r['depth_m']:.3f}m | "
            f"y_min={r['y_min']:.4f} | tangents={r['has_tangents']}"
        )
    print(f"M88 BAKERY DONE ({len(results)} GLBs in {manifest['elapsed_s']}s)")


if __name__ == "__main__":
    main()
