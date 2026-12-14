#!/usr/bin/env python3
"""
M87 Parallel Blender 5.3.0 PBR Asset Bakery — 2 Northern Song Interior GI Light Fixtures:
  1. m87_bronze_incense_censer.glb (~1.18 m tall — Boshan gilded tripod bronze censer on octagonal rosewood plinth)
  2. m87_palace_floor_brazier.glb  (~0.92 m tall — Song palace tripod bronze charcoal brazier with glowing embers)

Both GLBs are triangulated prior to export for MikkTSpace `TANGENT` attributes, grounded flush
at `y_min = 0.0 m`, verified for bounds/triangles/tangents, and indexed in
`rust/assets/models/m87_gi_fixtures_manifest.json` (`AR7 64 -> 66`).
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
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m87_gi_fixtures"
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m87_gi_fixtures_manifest.json"
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m87_pbr_tex")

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

    rng = np.random.default_rng(8701)

    # 1. Patinated Northern Song Cast Bronze (aged verdigris recesses + chased relief bands)
    n1 = rng.normal(0.0, 1.0, (sz, sz)).astype(np.float32)
    relief = (
        0.5
        + 0.25 * np.sin(yy * 2.0 * np.pi * 16.0)
        + 0.16 * np.cos((xx * 24.0 + yy * 8.0) * 2.0 * np.pi)
        + 0.09 * n1
    )
    relief = np.clip(relief, 0.0, 1.0)
    verdigris = np.clip((0.46 - relief) * 2.2, 0.0, 1.0)
    bronze_rgb = np.stack(
        [
            0.29 - 0.12 * verdigris + 0.08 * relief,
            0.24 + 0.07 * verdigris + 0.06 * relief,
            0.16 + 0.08 * verdigris + 0.03 * relief,
        ],
        axis=-1,
    )
    save_pair("song_bronze", bronze_rgb, relief, 4.2)

    # 2. Gilded Song Brass Trim (warm antique hammered gold)
    hammer = 0.5 + 0.28 * np.sin(xx * 34.0 * np.pi) * np.cos(yy * 34.0 * np.pi) + 0.08 * n1
    hammer = np.clip(hammer, 0.0, 1.0)
    gilt_rgb = np.stack(
        [
            0.74 + 0.12 * hammer,
            0.56 + 0.10 * hammer,
            0.22 + 0.05 * hammer,
        ],
        axis=-1,
    )
    save_pair("song_gilt", gilt_rgb, hammer, 2.8)

    # 3. Carved Dark Rosewood Lacquer Plinth (fine longitudinal wood grain)
    grain = 0.5 + 0.30 * np.sin((xx * 22.0 + 0.25 * np.sin(yy * 6.0 * np.pi)) * np.pi) + 0.08 * n1
    grain = np.clip(grain, 0.0, 1.0)
    wood_rgb = np.stack(
        [
            0.16 + 0.09 * grain,
            0.08 + 0.05 * grain,
            0.05 + 0.03 * grain,
        ],
        axis=-1,
    )
    save_pair("song_rosewood", wood_rgb, grain, 3.0)

    # 4. Glowing Silver-Oak Charcoal & Incense Ash Bed
    cracks = 0.5 + 0.35 * np.sin(xx * 28.0 * np.pi) * np.sin(yy * 28.0 * np.pi) + 0.15 * n1
    cracks = np.clip(cracks, 0.0, 1.0)
    ember_rgb = np.stack(
        [
            0.18 + 0.78 * cracks,
            0.07 + 0.34 * (cracks**2),
            0.03 + 0.08 * (cracks**3),
        ],
        axis=-1,
    )
    save_pair("song_ember", ember_rgb, cracks, 4.8)


WORKER_SCRIPT = r'''
import math
import os
import sys
import bpy
import bmesh
from mathutils import Matrix, Vector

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
    # Cap bottom & top if open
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

def add_torus_ring(name, major_r, minor_r, seg_maj, seg_min, mat, loc=(0, 0, 0), rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_torus_add(
        major_radius=major_r,
        minor_radius=minor_r,
        major_segments=seg_maj,
        minor_segments=seg_min,
        location=loc,
        rotation=rot,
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

def build_m87_bronze_incense_censer():
    m_wood = make_pbr_mat("SongRosewood", "song_rosewood", roughness=0.46, metallic=0.0)
    m_bronze = make_pbr_mat("SongBronze", "song_bronze", roughness=0.42, metallic=0.82)
    m_gilt = make_pbr_mat("SongGilt", "song_gilt", roughness=0.28, metallic=0.92)
    m_ember = make_pbr_mat("SongEmber", "song_ember", roughness=0.82, metallic=0.0, emission_rgb=(1.0, 0.30, 0.06), emission_strength=1.45)

    # Octagonal carved Song rosewood tiered plinth (z = 0.00..0.38 m)
    plinth_prof = [
        (0.28, 0.00), (0.29, 0.05), (0.24, 0.08), (0.20, 0.14),
        (0.18, 0.28), (0.23, 0.33), (0.25, 0.37), (0.22, 0.38),
    ]
    add_lathe_part("CenserPlinth", plinth_prof, 8, m_wood)
    add_torus_ring("PlinthGiltTrim", 0.245, 0.012, 24, 8, m_gilt, loc=(0, 0, 0.36))

    # Tripod dragon-claw bronze legs rising from plinth to censer belly (z = 0.37..0.60 m)
    for k in range(3):
        ang = k * (2.0 * math.pi / 3.0) + 0.3
        rx, ry = math.cos(ang), math.sin(ang)
        add_cyl(f"Leg_{k}", 0.032, 0.024, 0.24, 12, m_bronze, loc=(rx * 0.145, ry * 0.145, 0.48), rot=(-ry * 0.16, rx * 0.16, 0))
        add_ico(f"FootClaw_{k}", 0.036, 1, m_gilt, loc=(rx * 0.165, ry * 0.165, 0.39), scale=(1.1, 1.1, 0.72))

    # Chased Song bronze lotus belly bowl (z = 0.54..0.82 m)
    bowl_prof = [
        (0.12, 0.54), (0.21, 0.60), (0.245, 0.69), (0.232, 0.76),
        (0.195, 0.80), (0.225, 0.825), (0.180, 0.825), (0.175, 0.75),
    ]
    add_lathe_part("CenserBowl", bowl_prof, 24, m_bronze)
    add_torus_ring("BowlGiltBellyBand", 0.248, 0.011, 24, 8, m_gilt, loc=(0, 0, 0.69))
    add_torus_ring("BowlGiltLip", 0.216, 0.010, 24, 8, m_gilt, loc=(0, 0, 0.822))

    # Twin upright Song phoenix/cloud ear handles on the censer rim
    for side in (-1.0, 1.0):
        add_torus_ring(
            f"EarHandle_{int(side)}",
            0.055,
            0.012,
            16,
            8,
            m_gilt,
            loc=(side * 0.245, 0.0, 0.78),
            rot=(math.pi * 0.5, 0.0, 0.0),
        )

    # Glowing recessed sandalwood ash & incense ember core inside the bowl
    add_cyl("SandalwoodEmberBed", 0.172, 0.150, 0.045, 18, m_ember, loc=(0, 0, 0.785))

    # Pierced Boshan Sacred-Mountain Dome Lid (`博山盖`, z = 0.83..1.18 m) with layered bronze peaks
    for tier, (z0, rad, h, n_peaks) in enumerate([(0.83, 0.155, 0.14, 6), (0.93, 0.105, 0.15, 5)]):
        for p in range(n_peaks):
            ang = p * (2.0 * math.pi / n_peaks) + tier * 0.45
            add_cyl(
                f"BoshanPeak_{tier}_{p}",
                0.058 - tier * 0.012,
                0.009,
                h,
                8,
                m_bronze if (p % 2 == 0) else m_gilt,
                loc=(math.cos(ang) * rad * 0.58, math.sin(ang) * rad * 0.58, z0 + h * 0.5),
                rot=(-math.sin(ang) * 0.18, math.cos(ang) * 0.18, 0),
            )
    # Central towering Boshan summit spire + gilded cloud pearl (`1.18 m` crown!)
    add_cyl("BoshanCentralSpire", 0.068, 0.012, 0.26, 14, m_bronze, loc=(0, 0, 1.00))
    add_ico("BoshanFinialPearl", 0.032, 2, m_gilt, loc=(0, 0, 1.148), scale=(0.95, 0.95, 1.05))

def build_m87_palace_floor_brazier():
    m_bronze = make_pbr_mat("PalaceBronze", "song_bronze", roughness=0.44, metallic=0.84)
    m_gilt = make_pbr_mat("PalaceGilt", "song_gilt", roughness=0.30, metallic=0.92)
    m_ember = make_pbr_mat("CharcoalEmber", "song_ember", roughness=0.82, metallic=0.0, emission_rgb=(1.0, 0.26, 0.04), emission_strength=1.55)

    # Heavy bronze tripod base ring & 3 curved beast-claw palace legs (z = 0.00..0.44 m)
    add_torus_ring("LowerStretcherRing", 0.28, 0.018, 24, 10, m_bronze, loc=(0, 0, 0.16))
    for k in range(3):
        ang = k * (2.0 * math.pi / 3.0)
        rx, ry = math.cos(ang), math.sin(ang)
        add_cyl(f"TripodLeg_{k}", 0.044, 0.034, 0.46, 12, m_bronze, loc=(rx * 0.285, ry * 0.285, 0.24), rot=(-ry * 0.18, rx * 0.18, 0))
        add_ico(f"BeastFoot_{k}", 0.052, 1, m_gilt, loc=(rx * 0.325, ry * 0.325, 0.038), scale=(1.15, 1.15, 0.72))

    # Deep riveted Northern Song charcoal cauldron basin (z = 0.38..0.88 m, wide open ember bed!)
    basin_prof = [
        (0.18, 0.38), (0.31, 0.46), (0.38, 0.60), (0.40, 0.74),
        (0.45, 0.82), (0.46, 0.86), (0.39, 0.86), (0.35, 0.70), (0.28, 0.56),
    ]
    add_lathe_part("BrazierBasin", basin_prof, 24, m_bronze)
    add_torus_ring("BasinGiltRim", 0.445, 0.016, 24, 10, m_gilt, loc=(0, 0, 0.855))
    add_torus_ring("BasinBellyRing", 0.395, 0.013, 24, 8, m_gilt, loc=(0, 0, 0.68))

    # Riveted bronze bosses around basin waist + twin heavy lion-ring side handles
    for k in range(12):
        ang = k * (2.0 * math.pi / 12.0)
        add_ico(f"Rivet_{k}", 0.016, 1, m_gilt, loc=(math.cos(ang) * 0.404, math.sin(ang) * 0.404, 0.74))
    for side in (-1.0, 1.0):
        add_torus_ring(
            f"RingHandle_{int(side)}",
            0.072,
            0.015,
            18,
            8,
            m_gilt,
            loc=(side * 0.44, 0.0, 0.68),
            rot=(math.pi * 0.5, 0.0, 0.0),
        )

    # Layered glowing silver-oak charcoal mound & individual glowing logs (`z = 0.72..0.92 m`)
    add_cyl("CharcoalAshMound", 0.365, 0.31, 0.09, 20, m_ember, loc=(0, 0, 0.78))
    billets = [
        ((0.00, 0.00, 0.855), (0.32, 0.18, 0.40), 0.28),
        ((0.12, -0.08, 0.845), (0.25, -0.42, 1.15), 0.25),
        ((-0.11, 0.09, 0.848), (-0.36, 0.28, 2.25), 0.26),
        ((0.05, 0.13, 0.835), (0.48, 0.22, -0.65), 0.22),
        ((-0.13, -0.10, 0.832), (-0.28, -0.35, 0.85), 0.22),
    ]
    for i, (loc, rot, length) in enumerate(billets):
        add_cyl(f"CharcoalBillet_{i}", 0.042, 0.036, length, 8, m_ember, loc=loc, rot=rot)

BUILDERS = {
    "m87_bronze_incense_censer": build_m87_bronze_incense_censer,
    "m87_palace_floor_brazier": build_m87_palace_floor_brazier,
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
        "m87_bronze_incense_censer",
        "m87_palace_floor_brazier",
    ]
    fd, wpath = tempfile.mkstemp(prefix="m87_worker_", suffix=".py", dir=str(TEX_CACHE_DIR))
    os.close(fd)
    Path(wpath).write_text(WORKER_SCRIPT, encoding="utf-8")
    try:
        with concurrent.futures.ThreadPoolExecutor(max_workers=2) as ex:
            results = list(ex.map(lambda n: bake_one(blender_exe, wpath, n), assets))
    finally:
        if os.path.exists(wpath):
            os.unlink(wpath)

    manifest = {
        "milestone": "M87",
        "pack": "m87_gi_fixtures",
        "count": len(results),
        "elapsed_s": round(time.perf_counter() - t0, 2),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    for r in results:
        print(
            f"[M87] {r['file']:32s} | {r['triangles']:5d} tris | "
            f"{r['width_m']:.3f}x{r['height_m']:.3f}x{r['depth_m']:.3f}m | "
            f"y_min={r['y_min']:.4f} | tangents={r['has_tangents']}"
        )
    print(f"M87 BAKERY DONE ({len(results)} GLBs in {manifest['elapsed_s']}s)")


if __name__ == "__main__":
    main()
