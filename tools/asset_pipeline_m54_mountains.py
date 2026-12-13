#!/usr/bin/env python3
"""M54 Parallel Blender 5.3.0 Sacred Mountain Asset Pipeline (Mt. Huashan & Mt. Emei).

Bakes 6 bespoke triangulated, beveled, packed-PBR sacred-mountain architectural & botanical GLBs
into `rust/assets/models/m54_mountains/` with automated GLB budget validation (`manifest.json`):
  1. `huashan_cliff_pine.glb`       — `华山迎客苍松` (contorted cliffside Pinus armandii with layered needle pads)
  2. `mountain_iron_chain_post.glb` — `千尺幢铁索柱` (carved granite bollard + forged iron ring + sagging climb chain)
  3. `cliff_rest_pavilion.glb`      — `回心亭·崖畔歇脚亭` (cantilevered Song mountain rest pavilion + glowing brazier)
  4. `huashan_sword_stele.glb`      — `华山剑碑` (weathered Mesozoic biotite-granite sword stele + bronze sword rack)
  5. `emei_golden_summit_hall.glb`  — `峨眉金顶华藏殿` (2-tier gilded-bronze-eaved Golden Summit sanctuary + lotus finial)
  6. `mountain_incense_pagoda.glb`  — `洗象池石经幢` (3-tier mossy Sichuan stone pilgrimage stupa + lantern window)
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
BLENDER_EXE = Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe")
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m54_mountains"
CACHE_DIR = Path(r"E:\tmp\jianghu\m54_tex_cache")
MANIFEST_PATH = OUT_DIR / "manifest.json"

MAX_BYTES_PER_GLB = 700 * 1024
MAX_TRIS_PER_GLB = 16_000

ASSET_KEYS = [
    "huashan_cliff_pine",
    "mountain_iron_chain_post",
    "cliff_rest_pavilion",
    "huashan_sword_stele",
    "emei_golden_summit_hall",
    "mountain_incense_pagoda",
]


def audit_glb(glb_path: Path) -> dict:
    raw = glb_path.read_bytes()
    size_bytes = len(raw)
    if len(raw) < 20 or raw[:4] != b"glTF":
        raise RuntimeError(f"{glb_path.name}: invalid glTF magic header")
    chunk_len, chunk_type = struct.unpack_from("<II", raw, 12)
    if chunk_type != 0x4E4F534A:
        raise RuntimeError(f"{glb_path.name}: first chunk is not JSON")
    doc = json.loads(raw[20 : 20 + chunk_len].decode("utf-8"))

    accessors = doc.get("accessors", [])
    total_tris = 0
    total_verts = 0
    missing_tangents = 0
    for mesh in doc.get("meshes", []):
        for prim in mesh.get("primitives", []):
            attrs = prim.get("attributes", {})
            if "TANGENT" not in attrs:
                missing_tangents += 1
            if "POSITION" in attrs:
                total_verts += accessors[attrs["POSITION"]]["count"]
            if "indices" in prim:
                total_tris += accessors[prim["indices"]]["count"] // 3
            elif "POSITION" in attrs:
                total_tris += accessors[attrs["POSITION"]]["count"] // 3

    packed_images = len(doc.get("images", []))
    if size_bytes > MAX_BYTES_PER_GLB:
        raise RuntimeError(f"{glb_path.name}: {size_bytes} B > {MAX_BYTES_PER_GLB} B budget")
    if total_tris > MAX_TRIS_PER_GLB:
        raise RuntimeError(f"{glb_path.name}: {total_tris} tris > {MAX_TRIS_PER_GLB} budget")
    if missing_tangents > 0:
        raise RuntimeError(f"{glb_path.name}: missing TANGENT on {missing_tangents} prims")
    if packed_images < 1:
        raise RuntimeError(f"{glb_path.name}: expected >= 1 packed PBR image")

    return {
        "file": glb_path.name,
        "size_kib": round(size_bytes / 1024.0, 1),
        "triangles": total_tris,
        "vertices": total_verts,
        "packed_images": packed_images,
    }


def run_orchestrator() -> None:
    if not BLENDER_EXE.is_file():
        raise SystemExit(f"Blender 5.3.0 not found at {BLENDER_EXE}")
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    t0 = time.perf_counter()

    def invoke_worker(key: str) -> tuple[str, float]:
        wt = time.perf_counter()
        cmd = [
            str(BLENDER_EXE),
            "--background",
            "--factory-startup",
            "--python",
            str(Path(__file__).resolve()),
            "--",
            "--worker",
            key,
        ]
        res = subprocess.run(cmd, capture_output=True, text=True, check=False)
        if res.returncode != 0:
            raise RuntimeError(f"Worker {key} failed:\n{res.stdout}\n{res.stderr}")
        return key, round(time.perf_counter() - wt, 2)

    timings: dict[str, float] = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=len(ASSET_KEYS)) as pool:
        for k, sec in pool.map(invoke_worker, ASSET_KEYS):
            timings[k] = sec

    entries = []
    for k in ASSET_KEYS:
        info = audit_glb(OUT_DIR / f"{k}.glb")
        info["bake_s"] = timings[k]
        entries.append(info)
        print(
            f"[m54_mountains] PASS {info['file']:<30} | {info['size_kib']:>5.1f} KiB | "
            f"{info['triangles']:>5} tris | {info['packed_images']} tex | {info['bake_s']:.2f}s"
        )

    wall_s = round(time.perf_counter() - t0, 2)
    sum_s = round(sum(timings.values()), 2)
    manifest = {
        "pipeline": "M54 Parallel Blender 5.3.0 Sacred Mountain Asset Pipeline",
        "wall_seconds": wall_s,
        "cumulative_worker_seconds": sum_s,
        "parallel_speedup": round(sum_s / max(wall_s, 0.01), 2),
        "assets": entries,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, ensure_ascii=False, indent=2), encoding="utf-8")
    print(
        f"[m54_mountains] ALL 6 sacred mountain GLBs verified in {wall_s:.2f}s wall "
        f"({manifest['parallel_speedup']:.2f}x parallel) -> {MANIFEST_PATH}"
    )


def run_worker(asset_key: str) -> None:
    import bmesh
    import bpy
    import numpy as np
    from mathutils import Euler

    bpy.ops.wm.read_factory_settings(use_empty=True)
    for col in list(bpy.data.collections):
        bpy.data.collections.remove(col)

    def cached_png(kind: str) -> Path:
        CACHE_DIR.mkdir(parents=True, exist_ok=True)
        p = CACHE_DIR / f"m54_{kind}_v2.png"
        if p.exists() and p.stat().st_size > 256:
            return p
        sz = 256
        y, x = np.mgrid[0:sz, 0:sz].astype(np.float32) / float(sz)
        if kind == "huashan_granite":
            # Tactile stratified Mesozoic biotite-granite with quartz flecks & weathered dark mineral seams
            speck = 0.5 + 0.5 * np.sin(x * 115.0 + y * 73.0) * np.cos(x * 57.0 - y * 92.0)
            strata = 0.5 + 0.5 * np.sin(y * 34.0 + np.sin(x * 18.0) * 1.6)
            vein = np.exp(-((np.sin(x * 18.0 + y * 5.0) * 0.5 + 0.5) * 12.0))
            r = 0.44 + speck * 0.14 + strata * 0.08 - vein * 0.18
            g = 0.42 + speck * 0.13 + strata * 0.07 - vein * 0.17
            b = 0.39 + speck * 0.12 + strata * 0.06 - vein * 0.14
        elif kind == "pine_bark":
            plate = 0.5 + 0.5 * np.sin(x * 52.0 + np.sin(y * 22.0) * 2.1)
            cracks = (np.abs(np.sin(y * 36.0 + np.cos(x * 20.0))) < 0.14).astype(np.float32)
            r = 0.32 + plate * 0.12 - cracks * 0.15
            g = 0.20 + plate * 0.08 - cracks * 0.11
            b = 0.13 + plate * 0.05 - cracks * 0.07
        elif kind == "pine_needles":
            tuft = 0.5 + 0.5 * np.sin(x * 140.0 + y * 35.0) * np.sin(y * 135.0 - x * 48.0)
            shade = 0.5 + 0.5 * np.cos(x * 28.0 + y * 24.0)
            frost = np.clip((tuft - 0.72) * 3.5, 0.0, 1.0)
            r = 0.07 + tuft * 0.08 + shade * 0.03 + frost * 0.04
            g = 0.21 + tuft * 0.14 + shade * 0.06 + frost * 0.06
            b = 0.11 + tuft * 0.07 + shade * 0.03 + frost * 0.03
        elif kind == "gilded_roof_tile":
            flute = 0.5 + 0.5 * np.sin(x * 96.0)
            row = ((y * 16.0) % 1.0 > 0.84).astype(np.float32)
            patina = 0.5 + 0.5 * np.sin(x * 19.0 + y * 23.0)
            r = 0.88 + flute * 0.10 - row * 0.26 - patina * 0.06
            g = 0.68 + flute * 0.10 - row * 0.22 - patina * 0.04
            b = 0.20 + flute * 0.05 - row * 0.08 + patina * 0.04
        elif kind == "slate_roof_tile":
            flute = 0.5 + 0.5 * np.sin(x * 84.0)
            row = ((y * 15.0) % 1.0 > 0.86).astype(np.float32)
            r = 0.18 + flute * 0.09 - row * 0.07
            g = 0.21 + flute * 0.09 - row * 0.07
            b = 0.26 + flute * 0.10 - row * 0.06
        elif kind == "crimson_timber":
            grain = 0.5 + 0.5 * np.sin(y * 92.0 + np.sin(x * 18.0) * 1.4)
            panel = ((np.abs(np.sin(x * math.pi * 6.0)) < 0.08) | (np.abs(np.sin(y * math.pi * 6.0)) < 0.08)).astype(np.float32)
            r = 0.54 + grain * 0.09 - panel * 0.18
            g = 0.12 + grain * 0.04 - panel * 0.05
            b = 0.10 + grain * 0.03 - panel * 0.04
        elif kind == "stele_calligraphy":
            # Dark weathered Huashan ink-slate with vertical carved gold-leaf sword calligraphy columns!
            grain = 0.5 + 0.5 * np.sin(x * 78.0 + y * 64.0)
            col_band = (np.abs(np.sin(x * math.pi * 5.0)) > 0.68).astype(np.float32)
            stroke = (np.sin(y * 54.0 + np.sin(x * 28.0) * 2.2) > 0.25).astype(np.float32)
            margin = ((x > 0.12) & (x < 0.88) & (y > 0.10) & (y < 0.90)).astype(np.float32)
            gold_ink = col_band * stroke * margin
            border = ((np.abs(x - 0.08) < 0.025) | (np.abs(x - 0.92) < 0.025) | (np.abs(y - 0.06) < 0.025) | (np.abs(y - 0.94) < 0.025)).astype(np.float32)
            gmask = np.clip(gold_ink + border, 0.0, 1.0)
            r = (0.17 + grain * 0.06) * (1.0 - gmask) + 0.88 * gmask
            g = (0.18 + grain * 0.06) * (1.0 - gmask) + 0.72 * gmask
            b = (0.20 + grain * 0.06) * (1.0 - gmask) + 0.30 * gmask
        elif kind == "mossy_sandstone":
            grain = 0.5 + 0.5 * np.sin(x * 58.0 + y * 39.0)
            moss = np.clip(0.5 + 0.5 * np.sin(x * 14.0) * np.cos(y * 12.0) - 0.15, 0.0, 1.0)
            r = 0.44 * (1.0 - moss * 0.5) + 0.16 * (moss * 0.5) + grain * 0.07
            g = 0.42 * (1.0 - moss * 0.5) + 0.34 * (moss * 0.5) + grain * 0.07
            b = 0.36 * (1.0 - moss * 0.5) + 0.17 * (moss * 0.5) + grain * 0.05
        elif kind == "forged_iron":
            hammer = 0.5 + 0.5 * np.sin(x * 72.0 + y * 51.0)
            r = 0.18 + hammer * 0.07
            g = 0.19 + hammer * 0.07
            b = 0.21 + hammer * 0.08
        else:
            r = np.full((sz, sz), 0.55, dtype=np.float32)
            g = np.full((sz, sz), 0.50, dtype=np.float32)
            b = np.full((sz, sz), 0.44, dtype=np.float32)

        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
        rgba = np.ones((sz, sz, 4), dtype=np.float32)
        rgba[:, :, :3] = arr.astype(np.float32) / 255.0
        img = bpy.data.images.new(f"Cache_{kind}", width=sz, height=sz, alpha=False)
        img.colorspace_settings.name = "sRGB"
        img.pixels.foreach_set(np.flipud(rgba).ravel())
        tmp = CACHE_DIR / f"m54_{kind}_{asset_key}.tmp.png"
        img.filepath_raw = str(tmp)
        img.file_format = "PNG"
        img.save()
        bpy.data.images.remove(img)
        try:
            tmp.replace(p)
        except OSError:
            if tmp.exists():
                tmp.unlink(missing_ok=True)
        return p

    def tex_mat(name: str, kind: str, rough: float = 0.55, metallic: float = 0.0) -> bpy.types.Material:
        png = cached_png(kind)
        img = bpy.data.images.load(str(png))
        img.pack()
        mat = bpy.data.materials.new(name)
        mat.use_nodes = True
        nt = mat.node_tree
        bsdf = nt.nodes.get("Principled BSDF")
        bsdf.inputs["Roughness"].default_value = rough
        bsdf.inputs["Metallic"].default_value = metallic
        tn = nt.nodes.new("ShaderNodeTexImage")
        tn.image = img
        nt.links.new(tn.outputs["Color"], bsdf.inputs["Base Color"])
        return mat

    def pbr_mat(name: str, rgb: tuple[float, float, float], rough: float = 0.48, metallic: float = 0.0, emit: float = 0.0) -> bpy.types.Material:
        mat = bpy.data.materials.new(name)
        mat.use_nodes = True
        bsdf = mat.node_tree.nodes.get("Principled BSDF")
        bsdf.inputs["Base Color"].default_value = (rgb[0], rgb[1], rgb[2], 1.0)
        bsdf.inputs["Roughness"].default_value = rough
        bsdf.inputs["Metallic"].default_value = metallic
        if emit > 0.0:
            bsdf.inputs["Emission Color"].default_value = (rgb[0], rgb[1], rgb[2], 1.0)
            bsdf.inputs["Emission Strength"].default_value = emit
        return mat

    def merge(dst: bmesh.types.BMesh, src: bmesh.types.BMesh) -> None:
        vmap = {v.index: dst.verts.new(v.co) for v in src.verts}
        for f in src.faces:
            try:
                nf = dst.faces.new([vmap[v.index] for v in f.verts])
                nf.material_index = f.material_index
                nf.smooth = f.smooth
            except ValueError:
                pass
        src.free()

    def box(bm, sz, loc, rot=(0, 0, 0), bevel=0.0, mi=0):
        t = bmesh.new()
        bmesh.ops.create_cube(t, size=1.0)
        bmesh.ops.scale(t, vec=sz, verts=t.verts)
        if bevel > 0:
            bmesh.ops.bevel(t, geom=list(t.edges), offset=bevel, segments=2, affect="EDGES", clamp_overlap=True)
        if any(abs(a) > 1e-5 for a in rot):
            bmesh.ops.rotate(t, cent=(0, 0, 0), matrix=Euler(rot, "XYZ").to_matrix(), verts=t.verts)
        bmesh.ops.translate(t, vec=loc, verts=t.verts)
        for f in t.faces:
            f.material_index = mi
        merge(bm, t)

    def cyl(bm, r1, r2, d, loc, segs=12, rot=(0, 0, 0), mi=0, smooth=True):
        t = bmesh.new()
        bmesh.ops.create_cone(t, cap_ends=True, cap_tris=False, segments=segs, radius1=r1, radius2=r2, depth=d)
        if any(abs(a) > 1e-5 for a in rot):
            bmesh.ops.rotate(t, cent=(0, 0, 0), matrix=Euler(rot, "XYZ").to_matrix(), verts=t.verts)
        bmesh.ops.translate(t, vec=loc, verts=t.verts)
        for f in t.faces:
            f.material_index = mi
            f.smooth = smooth
        merge(bm, t)

    def sphere(bm, rad, loc, scale=(1, 1, 1), mi=0, jitter=0.0, seed=1):
        t = bmesh.new()
        bmesh.ops.create_icosphere(t, subdivisions=2, radius=rad)
        if jitter > 0.0:
            for v in t.verts:
                h = math.sin(v.co.x * 13.7 + seed * 3.1) * math.cos(v.co.y * 11.3 - v.co.z * 9.7)
                v.co *= 1.0 + h * jitter
        bmesh.ops.scale(t, vec=scale, verts=t.verts)
        bmesh.ops.translate(t, vec=loc, verts=t.verts)
        for f in t.faces:
            f.material_index = mi
            f.smooth = jitter < 0.22
        merge(bm, t)

    bm = bmesh.new()
    if asset_key == "huashan_cliff_pine":
        mats = [
            tex_mat("PineBark", "pine_bark", 0.82),
            tex_mat("PineNeedles", "pine_needles", 0.76),
            tex_mat("MossyCliffRoot", "mossy_sandstone", 0.88),
        ]
        # Craggy dark mossy-granite fissure anchor rock (NO pale smooth snowball!)
        sphere(bm, 0.78, (0.0, 0.0, 0.12), scale=(1.38, 1.12, 0.72), mi=2, jitter=0.28, seed=7)
        sphere(bm, 0.46, (-0.42, 0.28, -0.10), scale=(1.10, 0.95, 0.70), mi=2, jitter=0.25, seed=11)
        # Dramatic wind-contorted trunk + gnarled root claws + welcoming boughs (`华山迎客苍松`)
        segs = [
            (-0.18, 0.08, 0.24, 0.26, 0.18, 0.78, (0.18, 0.72, 0.20)),
            (0.0, 0.0, 0.42, 0.31, 0.25, 1.02, (0.0, 0.44, 0.0)),
            (0.46, 0.08, 1.18, 0.24, 0.19, 1.18, (0.08, 0.70, 0.0)),
            (1.18, 0.14, 1.88, 0.19, 0.14, 1.20, (-0.06, 0.48, 0.0)),
            (1.76, 0.10, 2.75, 0.14, 0.09, 1.18, (0.04, -0.18, 0.0)),
            (1.45, -0.45, 1.94, 0.12, 0.06, 1.68, (0.28, 1.24, -0.25)),
            (-0.35, 0.42, 1.78, 0.13, 0.07, 1.28, (-0.30, -0.78, 0.15)),
            (1.88, 0.55, 2.55, 0.09, 0.05, 1.05, (-0.24, 0.62, 0.35)),
        ]
        for x, y, z, r1, r2, d, rot in segs:
            cyl(bm, r1, r2, d, (x, y, z), segs=10, rot=rot, mi=0)
        # Sculpted ruffled multi-tuft Song ink-painting pine needle boughs (organic craggy clusters, zero flat discs!)
        clusters = [
            (1.72, 0.12, 3.48, (1.35, 1.08, 0.44), 1),
            (1.22, -0.12, 3.30, (0.92, 0.78, 0.38), 2),
            (2.22, 0.32, 3.36, (0.95, 0.80, 0.36), 3),
            (2.45, -0.78, 2.40, (1.42, 0.98, 0.42), 4),
            (2.98, -1.02, 2.34, (0.86, 0.72, 0.34), 5),
            (0.95, 0.55, 2.66, (1.22, 0.94, 0.42), 6),
            (-0.78, 0.68, 2.32, (1.12, 0.88, 0.40), 7),
            (-1.18, 0.85, 2.24, (0.78, 0.66, 0.32), 8),
            (1.94, 0.72, 3.02, (1.06, 0.86, 0.38), 9),
        ]
        for px, py, pz, sc, sd in clusters:
            sphere(bm, 0.82, (px, py, pz), scale=sc, mi=1, jitter=0.22, seed=sd)

    elif asset_key == "mountain_iron_chain_post":
        mats = [
            tex_mat("Granite", "huashan_granite", 0.78),
            tex_mat("ForgedIron", "forged_iron", 0.42, 0.86),
            pbr_mat("WeatheredBronze", (0.52, 0.44, 0.28), 0.38, 0.75),
        ]
        # Carved granite post + lotus cap
        box(bm, (0.34, 0.34, 0.18), (0.0, 0.0, 0.09), bevel=0.02, mi=0)
        box(bm, (0.22, 0.22, 1.12), (0.0, 0.0, 0.68), bevel=0.02, mi=0)
        sphere(bm, 0.15, (0.0, 0.0, 1.32), scale=(1.0, 1.0, 1.15), mi=0)
        # Forged iron collar & heavy catenary chain spanning 2.8m along +Y
        cyl(bm, 0.145, 0.145, 0.10, (0.0, 0.0, 1.08), segs=12, mi=1)
        cyl(bm, 0.06, 0.06, 0.14, (0.0, 0.15, 1.08), segs=10, rot=(math.pi / 2, 0, 0), mi=2)
        for i in range(14):
            t = (i + 0.5) / 14.0
            cy = t * 2.8
            sag = -0.34 * 4.0 * t * (1.0 - t)
            cz = 1.06 + sag
            ang = math.pi * 0.5 if (i % 2 == 0) else 0.0
            box(bm, (0.055, 0.22, 0.085), (0.0, cy, cz), rot=(0.0, ang, 0.0), bevel=0.012, mi=1)

    elif asset_key == "cliff_rest_pavilion":
        mats = [
            tex_mat("Granite", "huashan_granite", 0.76),
            tex_mat("SlateRoof", "slate_roof_tile", 0.54),
            pbr_mat("CrimsonLacquer", (0.56, 0.14, 0.11), 0.38),
            pbr_mat("WarmGold", (0.86, 0.68, 0.28), 0.28, 0.85),
            pbr_mat("EmberGlow", (1.00, 0.52, 0.16), 0.32, 0.0, emit=3.8),
        ]
        # Octagonal stone plinth + 4 crimson pillars + crossbeams + warm ginger-tea brazier!
        cyl(bm, 2.35, 2.25, 0.36, (0.0, 0.0, 0.18), segs=8, mi=0, smooth=False)
        for sx in (-1.35, 1.35):
            for sy in (-1.35, 1.35):
                cyl(bm, 0.12, 0.11, 2.75, (sx, sy, 1.72), segs=12, mi=2)
                cyl(bm, 0.20, 0.16, 0.18, (sx, sy, 0.44), segs=10, mi=0)
        # Carved wooden seats along 3 sides + central charcoal brazier warming pilgrims
        box(bm, (2.30, 0.44, 0.12), (0.0, -1.42, 0.76), bevel=0.02, mi=2)
        box(bm, (0.44, 2.30, 0.12), (-1.42, 0.0, 0.76), bevel=0.02, mi=2)
        cyl(bm, 0.42, 0.34, 0.52, (0.0, 0.0, 0.62), segs=12, mi=3)
        sphere(bm, 0.26, (0.0, 0.0, 0.88), scale=(1.0, 1.0, 0.42), mi=4)
        # Pitched octagonal Yingzao Fashi slate roof + upturned eaves + gilded finial
        box(bm, (3.10, 3.10, 0.16), (0.0, 0.0, 3.08), bevel=0.02, mi=2)
        cyl(bm, 2.95, 1.35, 0.92, (0.0, 0.0, 3.60), segs=8, mi=1, smooth=False)
        cyl(bm, 1.55, 0.16, 0.82, (0.0, 0.0, 4.44), segs=8, mi=1, smooth=False)
        sphere(bm, 0.22, (0.0, 0.0, 4.98), scale=(0.85, 0.85, 1.35), mi=3)

    elif asset_key == "huashan_sword_stele":
        mats = [
            tex_mat("Granite", "huashan_granite", 0.74),
            tex_mat("CalligraphySlate", "stele_calligraphy", 0.46),
            pbr_mat("BronzeRack", (0.72, 0.56, 0.24), 0.28, 0.86),
            pbr_mat("SteelBlade", (0.86, 0.90, 0.94), 0.18, 0.94),
        ]
        # Stepped granite tortoise-style stele base + monumental tablet + twin-dragon stele crown (`螭首`)
        box(bm, (2.35, 1.22, 0.34), (0.0, 0.0, 0.17), bevel=0.04, mi=0)
        box(bm, (1.82, 0.88, 0.30), (0.0, 0.0, 0.49), bevel=0.03, mi=0)
        box(bm, (1.38, 0.38, 3.42), (0.0, 0.0, 2.32), bevel=0.03, mi=0)
        # Carved dark ink-slate gilded calligraphy tablet (`天下第一险 · 华山剑碑`) visible on BOTH sides!
        box(bm, (1.02, 0.42, 2.52), (0.0, 0.0, 2.30), bevel=0.015, mi=1)
        # Gilded bronze dragon-crest stele cap (`螭首碑额`)
        box(bm, (1.64, 0.56, 0.44), (0.0, 0.0, 4.18), bevel=0.04, mi=0)
        sphere(bm, 0.36, (0.0, 0.0, 4.54), scale=(1.75, 0.72, 0.85), mi=2, jitter=0.14, seed=4)
        # Ceremonial bronze sword rack on BOTH front (`-Y` = Bevy `+Z`) & rear holding 3 gleaming Jian blades!
        for sx in (-0.68, 0.68):
            box(bm, (0.10, 0.38, 0.98), (sx, -0.84, 0.49), bevel=0.015, mi=2)
        box(bm, (1.48, 0.10, 0.10), (0.0, -0.84, 0.86), bevel=0.012, mi=2)
        for i in range(3):
            z_b = 0.52 + i * 0.22
            box(bm, (1.58, 0.05, 0.03), (0.0, -0.84, z_b), bevel=0.005, mi=3)
            box(bm, (0.18, 0.09, 0.09), (-0.70, -0.84, z_b), bevel=0.01, mi=2)

    elif asset_key == "emei_golden_summit_hall":
        mats = [
            tex_mat("GildedRoof", "gilded_roof_tile", 0.24, 0.88),
            tex_mat("CarvedMarble", "huashan_granite", 0.52),
            tex_mat("ImperialCrimson", "crimson_timber", 0.40),
            pbr_mat("GildedGold", (0.96, 0.78, 0.28), 0.20, 0.92),
            pbr_mat("WarmLantern", (1.00, 0.82, 0.40), 0.28, 0.0, emit=3.4),
        ]
        # 1. Monumental carved `须弥座` terrace (8.0m x 6.2m) + white marble balustrade posts & front steps!
        box(bm, (8.00, 6.20, 0.66), (0.0, 0.0, 0.33), bevel=0.04, mi=1)
        box(bm, (7.10, 5.30, 0.42), (0.0, 0.0, 0.87), bevel=0.03, mi=1)
        # Grand front & rear carved stone staircase aprons (`御路石阶`)
        for side_y in (1.0, -1.0):
            for st in range(4):
                box(bm, (2.40, 0.42, 0.22), (0.0, side_y * (3.12 + st * 0.36), 0.88 - st * 0.22), bevel=0.02, mi=1)
        # Carved marble balustrade posts & rails wrapping terrace perimeter
        for sx in (-3.40, -1.70, 1.70, 3.40):
            for sy in (-2.52, 2.52):
                box(bm, (0.18, 0.18, 0.78), (sx, sy, 1.44), bevel=0.02, mi=1)
                sphere(bm, 0.12, (sx, sy, 1.88), mi=3)
        for sy in (-2.52, 2.52):
            for sx in (-2.55, 2.55):
                box(bm, (1.68, 0.10, 0.12), (sx, sy, 1.56), bevel=0.015, mi=1)
                box(bm, (1.68, 0.08, 0.22), (sx, sy, 1.24), bevel=0.01, mi=1)
        # 2. Main sanctuary bays (`华藏金顶大殿`) with carved lattice doors, windows & gilt plaques on ALL 4 sides!
        box(bm, (5.40, 3.70, 3.24), (0.0, 0.0, 2.70), bevel=0.03, mi=2)
        for side_y in (1.0, -1.0):
            # Grand central glowing Song lattice portal + flanking lattice windows + gilt horizontal plaque (`金顶华藏`)!
            box(bm, (1.96, 0.22, 2.42), (0.0, side_y * 1.86, 2.28), bevel=0.02, mi=4)
            for mx in (-0.64, 0.0, 0.64):
                box(bm, (0.07, 0.26, 2.42), (mx, side_y * 1.87, 2.28), mi=3)
            for mz in (1.65, 2.28, 2.92):
                box(bm, (1.96, 0.26, 0.07), (0.0, side_y * 1.87, mz), mi=3)
            for wx in (-1.92, 1.92):
                box(bm, (1.05, 0.20, 1.38), (wx, side_y * 1.86, 2.52), bevel=0.015, mi=4)
                box(bm, (1.08, 0.24, 0.07), (wx, side_y * 1.87, 2.52), mi=3)
                box(bm, (0.07, 0.24, 1.38), (wx, side_y * 1.87, 2.52), mi=3)
            # Gilded imperial lintel plaque (`金顶华藏殿`) above central doorway!
            box(bm, (1.76, 0.18, 0.52), (0.0, side_y * 2.18, 3.84), bevel=0.02, mi=3)
            box(bm, (1.52, 0.21, 0.34), (0.0, side_y * 2.19, 3.84), mi=2)
        for side_x in (1.0, -1.0):
            for wy in (-0.90, 0.90):
                box(bm, (0.20, 1.05, 1.38), (side_x * 2.71, wy, 2.52), bevel=0.015, mi=4)
                box(bm, (0.24, 1.08, 0.07), (side_x * 2.72, wy, 2.52), mi=3)
        # Crimson lacquer colonnade with gilded base rings & ornate `斗拱` bracket frieze!
        for sx in (-2.96, -1.48, 1.48, 2.96):
            for sy in (-2.18, 2.18):
                cyl(bm, 0.17, 0.15, 3.28, (sx, sy, 2.72), segs=12, mi=2)
                cyl(bm, 0.24, 0.20, 0.18, (sx, sy, 1.16), segs=12, mi=1)
                box(bm, (0.42, 0.42, 0.28), (sx, sy, 4.24), bevel=0.02, mi=3)
        # 3. Double-eave gilded bronze Yingzao Fashi roof (`重檐歇山金顶`) + corner flying ridges (`飞檐吻兽`)!
        box(bm, (7.48, 5.48, 0.24), (0.0, 0.0, 4.38), bevel=0.03, mi=3)
        cyl(bm, 4.88, 2.88, 1.38, (0.0, 0.0, 5.14), segs=4, rot=(0, 0, math.pi / 4), mi=0, smooth=False)
        for sx in (-3.62, 3.62):
            for sy in (-2.62, 2.62):
                box(bm, (0.36, 0.36, 0.22), (sx, sy, 4.62), rot=(0, 0, 0.78), bevel=0.02, mi=3)
        # Clerestory lantern gallery (`平坐重檐明间`) with warm glowing lattice windows!
        box(bm, (4.42, 3.18, 1.24), (0.0, 0.0, 5.88), bevel=0.03, mi=2)
        for side_y in (1.0, -1.0):
            box(bm, (3.20, 0.16, 0.68), (0.0, side_y * 1.62, 5.88), mi=4)
            box(bm, (3.24, 0.20, 0.08), (0.0, side_y * 1.63, 5.88), mi=3)
        box(bm, (5.86, 4.28, 0.22), (0.0, 0.0, 6.56), bevel=0.03, mi=3)
        cyl(bm, 3.88, 0.56, 1.72, (0.0, 0.0, 7.46), segs=4, rot=(0, 0, math.pi / 4), mi=0, smooth=False)
        # Main gilded roof ridge (`正脊`) + twin dragon-tail `鸱吻` + sacred golden lotus stupa finial (`宝顶`)!
        box(bm, (2.20, 0.28, 0.30), (0.0, 0.0, 8.32), bevel=0.03, mi=3)
        for sx in (-1.05, 1.05):
            box(bm, (0.28, 0.24, 0.56), (sx, 0.0, 8.58), bevel=0.02, mi=3)
        cyl(bm, 0.42, 0.12, 0.56, (0.0, 0.0, 8.66), segs=12, mi=3)
        sphere(bm, 0.30, (0.0, 0.0, 9.08), scale=(0.90, 0.90, 1.38), mi=3)

    elif asset_key == "mountain_incense_pagoda":
        mats = [
            tex_mat("MossStone", "mossy_sandstone", 0.78),
            pbr_mat("LanternGlow", (1.00, 0.76, 0.34), 0.30, 0.0, emit=3.2),
            pbr_mat("AgedBronze", (0.58, 0.48, 0.28), 0.36, 0.78),
        ]
        # 3-tier carved Sichuan stone stupa & mountain pilgrimage lantern (`洗象池石经幢`)
        cyl(bm, 0.72, 0.62, 0.32, (0.0, 0.0, 0.16), segs=6, mi=0, smooth=False)
        cyl(bm, 0.34, 0.30, 1.10, (0.0, 0.0, 0.86), segs=6, mi=0, smooth=False)
        # Glowing lantern chamber
        cyl(bm, 0.42, 0.42, 0.56, (0.0, 0.0, 1.68), segs=6, mi=1, smooth=False)
        # 3 stacked hexagonal stone eaves
        for tier, (z_e, r_e) in enumerate([(2.08, 0.88), (2.68, 0.70), (3.18, 0.52)]):
            cyl(bm, r_e, r_e * 0.42, 0.34, (0.0, 0.0, z_e), segs=6, mi=0, smooth=False)
            if tier < 2:
                cyl(bm, r_e * 0.34, r_e * 0.32, 0.30, (0.0, 0.0, z_e + 0.30), segs=6, mi=0, smooth=False)
        sphere(bm, 0.18, (0.0, 0.0, 3.56), scale=(0.85, 0.85, 1.4), mi=2)
    else:
        raise ValueError(f"Unknown asset_key: {asset_key}")

    bmesh.ops.triangulate(bm, faces=bm.faces)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    uv_layer = bm.loops.layers.uv.verify()
    for f in bm.faces:
        n = f.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for loop in f.loops:
            co = loop.vert.co
            if az >= ax and az >= ay:
                loop[uv_layer].uv = (co.x * 0.5 + 0.5, co.y * 0.5 + 0.5)
            elif ax >= ay:
                loop[uv_layer].uv = (co.y * 0.5 + 0.5, co.z * 0.5 + 0.5)
            else:
                loop[uv_layer].uv = (co.x * 0.5 + 0.5, co.z * 0.5 + 0.5)

    mesh = bpy.data.meshes.new(asset_key)
    bm.to_mesh(mesh)
    bm.free()
    for m in mats:
        mesh.materials.append(m)

    obj = bpy.data.objects.new(asset_key, mesh)
    bpy.context.scene.collection.objects.link(obj)
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    out_glb = OUT_DIR / f"{asset_key}.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(out_glb),
        export_format="GLB",
        use_selection=False,
        export_apply=True,
        export_yup=True,
        export_texcoords=True,
        export_normals=True,
        export_tangents=True,
        export_materials="EXPORT",
        export_image_format="AUTO",
    )
    print(f"[m54_worker] baked {out_glb.name}")


if __name__ == "__main__":
    if "--worker" in sys.argv:
        idx = sys.argv.index("--worker")
        run_worker(sys.argv[idx + 1])
    else:
        run_orchestrator()
