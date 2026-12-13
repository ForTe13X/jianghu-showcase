#!/usr/bin/env python3
"""M56 Parallel Blender 5.3.0 Northern Song Maritime Silk Road Asset Pipeline (Quanzhou Port).

Bakes 4 bespoke triangulated, beveled, packed-PBR Song maritime architectural & nautical GLBs
into `rust/assets/models/m56_maritime/` with automated GLB budget validation (`manifest.json`):
  1. `song_fuchuan_junk.glb`      — `大宋福船` (ocean-going 3-mast Northern Song merchant junk with batten sails)
  2. `quanzhou_stone_pagoda.glb`  — `刺桐石塔` (5-storey Kaiyuan-inspired granite octagonal harbor pagoda + beacon)
  3. `shibosi_customs_hall.glb`   — `泉州市舶司` (Fujian swallowtail-eave Maritime Trade Superintendency hall)
  4. `harbor_crane_and_cargo.glb` — `港埠吊机货垛` (Song timber counterweight dock crane + celadon crates & spice barrels)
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
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m56_maritime"
CACHE_DIR = Path(r"E:\tmp\jianghu\m56_tex_cache")
MANIFEST_PATH = OUT_DIR / "manifest.json"

MAX_BYTES_PER_GLB = 760 * 1024
MAX_TRIS_PER_GLB = 18_000

ASSET_KEYS = [
    "song_fuchuan_junk",
    "quanzhou_stone_pagoda",
    "shibosi_customs_hall",
    "harbor_crane_and_cargo",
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
            f"[m56_maritime] PASS {info['file']:<30} | {info['size_kib']:>5.1f} KiB | "
            f"{info['triangles']:>5} tris | {info['packed_images']} tex | {info['bake_s']:.2f}s"
        )

    wall_s = round(time.perf_counter() - t0, 2)
    sum_s = round(sum(timings.values()), 2)
    manifest = {
        "pipeline": "M56 Parallel Blender 5.3.0 Northern Song Maritime Port Asset Pipeline",
        "wall_seconds": wall_s,
        "cumulative_worker_seconds": sum_s,
        "parallel_speedup": round(sum_s / max(wall_s, 0.01), 2),
        "assets": entries,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, ensure_ascii=False, indent=2), encoding="utf-8")
    print(
        f"[m56_maritime] ALL 4 Song maritime GLBs verified in {wall_s:.2f}s wall "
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
        p = CACHE_DIR / f"m56_{kind}_v1.png"
        if p.exists() and p.stat().st_size > 256:
            return p
        sz = 256
        y, x = np.mgrid[0:sz, 0:sz].astype(np.float32) / float(sz)
        if kind == "camphor_hull":
            # Dark salt-weathered Fujian camphor-wood ship planks with iron caulking seams
            plank = ((y * 12.0) % 1.0 > 0.90).astype(np.float32)
            grain = 0.5 + 0.5 * np.sin(x * 78.0 + np.sin(y * 24.0) * 1.6)
            r = 0.25 + grain * 0.08 - plank * 0.12
            g = 0.15 + grain * 0.05 - plank * 0.08
            b = 0.10 + grain * 0.03 - plank * 0.05
        elif kind == "batten_sail":
            # Woven ochre-tan tung-oil-treated linen junk sail with horizontal bamboo battens
            weave = 0.5 + 0.5 * np.sin(x * 120.0) * np.cos(y * 120.0)
            batten = (np.abs(((y * 8.0) % 1.0) - 0.5) > 0.43).astype(np.float32)
            patch = 0.5 + 0.5 * np.sin(x * 10.0 + y * 7.0)
            r = (0.76 + weave * 0.06 - patch * 0.08) * (1.0 - batten * 0.55) + 0.18 * batten
            g = (0.58 + weave * 0.05 - patch * 0.07) * (1.0 - batten * 0.55) + 0.12 * batten
            b = (0.34 + weave * 0.04 - patch * 0.05) * (1.0 - batten * 0.55) + 0.07 * batten
        elif kind == "fujian_granite":
            # Warm salt-mist weathered Quanzhou pink-gray granite ashlar blocks
            mortar = (((x * 6.0) % 1.0 > 0.93) | ((y * 10.0) % 1.0 > 0.91)).astype(np.float32)
            speck = 0.5 + 0.5 * np.sin(x * 96.0 + y * 74.0) * np.cos(x * 62.0 - y * 88.0)
            r = 0.54 + speck * 0.12 - mortar * 0.20
            g = 0.50 + speck * 0.11 - mortar * 0.19
            b = 0.45 + speck * 0.10 - mortar * 0.16
        elif kind == "fujian_terracotta_roof":
            # Minnan warm russet-crimson curved ceramic barrel tiles (`闽南燕尾红瓦`)
            flute = 0.5 + 0.5 * np.sin(x * 92.0)
            row = ((y * 16.0) % 1.0 > 0.85).astype(np.float32)
            r = 0.62 + flute * 0.12 - row * 0.22
            g = 0.24 + flute * 0.07 - row * 0.11
            b = 0.16 + flute * 0.05 - row * 0.08
        elif kind == "red_brick_wall":
            # Traditional Minnan `出砖入石` warm terracotta brick & cream plaster facade
            row_i = np.floor(y * 14.0)
            bx = (x * 7.0 + (row_i % 2.0) * 0.5) % 1.0
            by = (y * 14.0) % 1.0
            mortar = ((bx > 0.91) | (by > 0.88)).astype(np.float32)
            var = 0.5 + 0.5 * np.sin(row_i * 3.7 + np.floor(x * 7.0) * 5.1)
            r = (0.58 + var * 0.12) * (1.0 - mortar) + 0.78 * mortar
            g = (0.22 + var * 0.06) * (1.0 - mortar) + 0.74 * mortar
            b = (0.16 + var * 0.04) * (1.0 - mortar) + 0.66 * mortar
        elif kind == "celadon_cargo":
            # Bundled Longquan celadon crates & hemp rope strapping
            rope = ((np.abs(x - 0.30) < 0.04) | (np.abs(x - 0.70) < 0.04) | (np.abs(y - 0.50) < 0.04)).astype(np.float32)
            grain = 0.5 + 0.5 * np.sin(x * 84.0 + y * 36.0)
            r = (0.48 + grain * 0.08) * (1.0 - rope) + 0.66 * rope
            g = (0.36 + grain * 0.07) * (1.0 - rope) + 0.56 * rope
            b = (0.22 + grain * 0.05) * (1.0 - rope) + 0.36 * rope
        else:
            r = np.full((sz, sz), 0.52, dtype=np.float32)
            g = np.full((sz, sz), 0.48, dtype=np.float32)
            b = np.full((sz, sz), 0.42, dtype=np.float32)

        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
        rgba = np.ones((sz, sz, 4), dtype=np.float32)
        rgba[:, :, :3] = arr.astype(np.float32) / 255.0
        img = bpy.data.images.new(f"Cache_{kind}", width=sz, height=sz, alpha=False)
        img.colorspace_settings.name = "sRGB"
        img.pixels.foreach_set(np.flipud(rgba).ravel())
        tmp = CACHE_DIR / f"m56_{kind}_{asset_key}.tmp.png"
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

    def tex_mat(name: str, kind: str, rough: float = 0.58, metallic: float = 0.0) -> bpy.types.Material:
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

    def pbr_mat(name: str, rgb: tuple[float, float, float], rough: float = 0.46, metallic: float = 0.0, emit: float = 0.0) -> bpy.types.Material:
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

    def sphere(bm, rad, loc, scale=(1, 1, 1), mi=0):
        t = bmesh.new()
        bmesh.ops.create_icosphere(t, subdivisions=2, radius=rad)
        bmesh.ops.scale(t, vec=scale, verts=t.verts)
        bmesh.ops.translate(t, vec=loc, verts=t.verts)
        for f in t.faces:
            f.material_index = mi
            f.smooth = True
        merge(bm, t)

    bm = bmesh.new()
    if asset_key == "song_fuchuan_junk":
        mats = [
            tex_mat("CamphorHull", "camphor_hull", 0.68),
            tex_mat("BattenSail", "batten_sail", 0.78),
            pbr_mat("CrimsonTrim", (0.64, 0.14, 0.11), 0.42),
            pbr_mat("GildedDragon", (0.90, 0.72, 0.28), 0.26, 0.86),
            pbr_mat("SternLantern", (1.00, 0.76, 0.34), 0.30, 0.0, emit=3.6),
        ]
        # Sweeping Northern Song ocean-going `福船` V-bottom hull (`14.8 m` long x `4.2 m` beam)
        box(bm, (4.10, 10.60, 1.85), (0.0, 0.0, 0.92), bevel=0.22, mi=0)
        # Upturned raked bow (`高昂船首`) & towering stern castle (`高耸艉楼`)
        box(bm, (3.20, 3.60, 1.95), (0.0, 6.20, 1.45), rot=(0.24, 0, 0), bevel=0.18, mi=0)
        box(bm, (2.10, 2.20, 1.55), (0.0, 8.15, 2.15), rot=(0.34, 0, 0), bevel=0.14, mi=2)
        # Crimson bulwark gunwales & painted guardian bow eyes
        for sx in (-1.95, 1.95):
            box(bm, (0.22, 10.80, 0.72), (sx, 0.0, 2.18), bevel=0.03, mi=2)
            sphere(bm, 0.24, (sx * 0.78, 7.10, 1.85), scale=(0.45, 1.0, 1.0), mi=3)
        # Multi-storey Song captain's aft cabin (`船尾官舱`) with curved awning & stern lantern
        box(bm, (3.60, 4.10, 2.35), (0.0, -4.40, 2.85), bevel=0.06, mi=0)
        box(bm, (3.85, 4.45, 0.28), (0.0, -4.40, 4.12), bevel=0.04, mi=2)
        box(bm, (3.40, 3.80, 0.52), (0.0, -4.40, 4.48), bevel=0.06, mi=2)
        for sx in (-1.45, 1.45):
            box(bm, (0.36, 0.36, 0.56), (sx, -6.58, 3.72), bevel=0.03, mi=4)
        # 3 towering Song masts (Main, Fore, Mizzen) with billowing ribbed batten sails (`硬帆`)!
        masts = [
            (0.0, 0.60, 11.4, 0.22, 0.13, 5.20, 6.60, 6.45, 0.14),   # Mainmast
            (0.0, 5.10, 8.4, 0.17, 0.10, 3.60, 4.80, 5.15, 0.18),    # Foremast
            (0.0, -3.40, 7.6, 0.15, 0.09, 3.10, 4.10, 5.55, 0.12),   # Mizzenmast
        ]
        for mx, my, mh, r1, r2, sw, sh, sz, billow in masts:
            cyl(bm, r1, r2, mh, (mx, my, 1.8 + mh * 0.5), segs=10, mi=0)
            # Slightly angled billowing batten sail panels (2-segment gentle wind curve)
            box(bm, (sw, 0.14, sh * 0.52), (mx + 0.35, my + 0.26, sz - sh * 0.24), rot=(billow, 0.0, 0.24), bevel=0.02, mi=1)
            box(bm, (sw * 0.92, 0.14, sh * 0.50), (mx + 0.35, my + 0.42, sz + sh * 0.24), rot=(-billow * 0.85, 0.0, 0.24), bevel=0.02, mi=1)
            # Crimson silk pennant streaming from masthead
            box(bm, (0.08, 1.95, 0.38), (mx, my - 0.95, 1.8 + mh - 0.22), rot=(0, 0, 0.12), mi=2)

    elif asset_key == "quanzhou_stone_pagoda":
        mats = [
            tex_mat("FujianGranite", "fujian_granite", 0.72),
            pbr_mat("GildedCrown", (0.92, 0.74, 0.28), 0.24, 0.90),
            pbr_mat("HarborBeacon", (1.00, 0.80, 0.38), 0.28, 0.0, emit=3.8),
            pbr_mat("DarkBronze", (0.28, 0.24, 0.20), 0.42, 0.78),
        ]
        # 5-storey Quanzhou Kaiyuan-style octagonal granite harbor pagoda (`泉州东西塔`, `16.8 m` tall!)
        cyl(bm, 3.85, 3.65, 0.95, (0.0, 0.0, 0.48), segs=8, mi=0, smooth=False)
        cyl(bm, 3.25, 3.10, 0.55, (0.0, 0.0, 1.22), segs=8, mi=0, smooth=False)
        cur_z = 1.50
        for tier in range(5):
            shrink = 1.0 - tier * 0.125
            body_r = 2.25 * shrink
            eave_r = 3.20 * shrink
            body_h = 2.25 - tier * 0.16
            # Octagonal carved stone storey with 4 glowing lantern niches on cardinal faces
            cyl(bm, body_r, body_r * 0.96, body_h, (0.0, 0.0, cur_z + body_h * 0.5), segs=8, mi=0, smooth=False)
            for ang in (0.0, math.pi * 0.5, math.pi, math.pi * 1.5):
                nx = math.cos(ang) * (body_r * 0.94)
                ny = math.sin(ang) * (body_r * 0.94)
                box(bm, (0.58 * shrink, 0.24, 1.15 * shrink), (nx, ny, cur_z + body_h * 0.48), rot=(0, 0, ang + math.pi * 0.5), mi=2)
            # Sweeping upturned octagonal granite eave + bronze corner bells
            ez = cur_z + body_h + 0.32
            cyl(bm, eave_r, body_r * 0.88, 0.74, (0.0, 0.0, ez), segs=8, mi=0, smooth=False)
            for ci in range(8):
                ca = (ci / 8.0) * math.tau + math.pi / 8.0
                cx = math.cos(ca) * (eave_r * 0.94)
                cy = math.sin(ca) * (eave_r * 0.94)
                cyl(bm, 0.08, 0.04, 0.24, (cx, cy, ez - 0.36), segs=6, mi=3)
            cur_z = ez + 0.34
        # Towering gilded bronze `塔刹` maritime beacon spire!
        cyl(bm, 0.82, 0.12, 2.35, (0.0, 0.0, cur_z + 1.18), segs=12, mi=1)
        sphere(bm, 0.36, (0.0, 0.0, cur_z + 2.52), scale=(1.0, 1.0, 1.35), mi=2)

    elif asset_key == "shibosi_customs_hall":
        mats = [
            tex_mat("MinnanRoof", "fujian_terracotta_roof", 0.42),
            tex_mat("MinnanBrick", "red_brick_wall", 0.64),
            tex_mat("GranitePlinth", "fujian_granite", 0.70),
            pbr_mat("GildedPlaque", (0.94, 0.76, 0.28), 0.22, 0.90),
            pbr_mat("WarmLattice", (1.00, 0.82, 0.44), 0.30, 0.0, emit=3.2),
        ]
        # Raised granite wharf plinth (`市舶司官厅`) with front steps
        box(bm, (9.40, 6.80, 0.78), (0.0, 0.0, 0.39), bevel=0.04, mi=2)
        for st in range(3):
            box(bm, (3.20, 0.46, 0.24), (0.0, 3.55 + st * 0.42, 0.66 - st * 0.24), bevel=0.02, mi=2)
        # Red-brick & timber colonnade customs hall with glowing Song lattice portals on both sides
        box(bm, (7.40, 4.60, 3.45), (0.0, 0.0, 2.50), bevel=0.03, mi=1)
        for sy in (1.0, -1.0):
            box(bm, (2.40, 0.22, 2.55), (0.0, sy * 2.32, 2.15), mi=4)
            for wx in (-2.40, 2.40):
                box(bm, (1.28, 0.22, 1.48), (wx, sy * 2.32, 2.45), mi=4)
            box(bm, (2.25, 0.20, 0.56), (0.0, sy * 2.66, 3.92), bevel=0.02, mi=3)
        for sx in (-4.10, -2.05, 2.05, 4.10):
            for sy in (-2.75, 2.75):
                cyl(bm, 0.18, 0.16, 3.48, (sx, sy, 2.52), segs=12, mi=1)
                box(bm, (0.44, 0.44, 0.26), (sx, sy, 4.18), mi=3)
        # Signature Minnan terracotta swallowtail double roof (`闽南燕尾脊重檐`)!
        box(bm, (9.60, 6.60, 0.24), (0.0, 0.0, 4.32), bevel=0.03, mi=3)
        cyl(bm, 6.10, 3.60, 1.42, (0.0, 0.0, 5.12), segs=4, rot=(0, 0, math.pi / 4), mi=0, smooth=False)
        box(bm, (5.40, 3.60, 1.15), (0.0, 0.0, 5.88), bevel=0.03, mi=1)
        box(bm, (6.80, 4.80, 0.22), (0.0, 0.0, 6.50), bevel=0.03, mi=3)
        cyl(bm, 4.55, 0.72, 1.65, (0.0, 0.0, 7.40), segs=4, rot=(0, 0, math.pi / 4), mi=0, smooth=False)
        # Dramatic curved Fujian swallowtail ridge horns (`燕尾翘脊`)!
        box(bm, (3.40, 0.30, 0.32), (0.0, 0.0, 8.24), bevel=0.03, mi=3)
        for sx in (-1.95, 1.95):
            box(bm, (0.92, 0.26, 0.34), (sx, 0.0, 8.56), rot=(0.0, -0.58 * (1 if sx > 0 else -1), 0.0), bevel=0.02, mi=3)

    elif asset_key == "harbor_crane_and_cargo":
        mats = [
            tex_mat("TimberCrane", "camphor_hull", 0.72),
            tex_mat("CeladonCargo", "celadon_cargo", 0.64),
            pbr_mat("CeladonGlaze", (0.42, 0.64, 0.56), 0.18, 0.05),
            pbr_mat("IronHook", (0.20, 0.22, 0.24), 0.38, 0.88),
        ]
        # Braced Song dockside counterweight timber jib crane (`宋代港埠吊机`)
        box(bm, (1.85, 1.85, 0.34), (0.0, 0.0, 0.17), bevel=0.03, mi=0)
        cyl(bm, 0.22, 0.18, 4.20, (0.0, 0.0, 2.25), segs=10, mi=0)
        for ang in (0.0, math.pi * 0.5, math.pi, math.pi * 1.5):
            bx = math.cos(ang) * 0.55
            by = math.sin(ang) * 0.55
            box(bm, (0.14, 0.14, 1.55), (bx, by, 0.92), rot=(math.sin(ang) * 0.52, -math.cos(ang) * 0.52, 0.0), mi=0)
        # Angled cargo jib boom + hanging hemp sling + Longquan celadon porcelain crate!
        box(bm, (0.20, 4.40, 0.22), (0.0, 1.25, 4.45), rot=(0.36, 0, 0), bevel=0.02, mi=0)
        cyl(bm, 0.04, 0.04, 2.35, (0.0, 3.10, 3.92), segs=6, mi=3)
        box(bm, (0.92, 0.92, 0.88), (0.0, 3.10, 2.40), bevel=0.03, mi=1)
        # Dockside stacked spice crates & celadon amphora jars
        box(bm, (1.05, 0.95, 0.82), (-1.45, 0.75, 0.41), bevel=0.03, mi=1)
        box(bm, (0.95, 0.90, 0.76), (-1.40, -0.45, 0.38), bevel=0.03, mi=1)
        box(bm, (0.86, 0.82, 0.72), (-1.42, 0.20, 1.15), rot=(0, 0, 0.28), bevel=0.03, mi=1)
        for jx, jy in [(1.35, 0.65), (1.72, -0.10), (1.28, -0.58)]:
            cyl(bm, 0.22, 0.30, 0.44, (jx, jy, 0.22), segs=12, mi=2)
            cyl(bm, 0.30, 0.16, 0.42, (jx, jy, 0.64), segs=12, mi=2)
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
                loop[uv_layer].uv = (co.x * 0.4 + 0.5, co.y * 0.4 + 0.5)
            elif ax >= ay:
                loop[uv_layer].uv = (co.y * 0.4 + 0.5, co.z * 0.4 + 0.5)
            else:
                loop[uv_layer].uv = (co.x * 0.4 + 0.5, co.z * 0.4 + 0.5)

    mesh = bpy.data.meshes.new(asset_key)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(asset_key, mesh)
    bpy.context.scene.collection.objects.link(obj)
    for m in mats:
        obj.data.materials.append(m)

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    out_glb = OUT_DIR / f"{asset_key}.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(out_glb),
        export_format="GLB",
        export_tangents=True,
        export_normals=True,
        export_materials="EXPORT",
        export_image_format="AUTO",
        export_yup=True,
    )


if __name__ == "__main__":
    if "--worker" in sys.argv:
        idx = sys.argv.index("--worker")
        run_worker(sys.argv[idx + 1])
    else:
        run_orchestrator()
