#!/usr/bin/env python3
"""M59 Parallel Blender 5.3.0 Northern Song Songshan Shaolin Monastery Asset Pipeline.

Bakes 4 bespoke triangulated, beveled, UV-mapped, tangent-verified packed-PBR Song Buddhist
architectural & martial-training GLBs into `rust/assets/models/m59_shaolin/` with `manifest.json`:
  1. `shaolin_daxiong_hall.glb`     — `嵩山少林 · 大雄宝殿` (5-bay double-eave Song monastery hall + sumeru dais)
  2. `shaolin_pagoda_forest.glb`    — `少林塔林 · 砖石墓塔群` (3 varied Song hexagonal/octagonal multi-eave brick stupas)
  3. `shaolin_dharma_cave_arch.glb` — `五乳峰 · 达摩面壁石窟` (stratified Songshan cliff grotto + lotus stone seat)
  4. `shaolin_training_stakes.glb`  — `少林梅花桩与铜钟木人阵` (9 plum-blossom balance stakes + bronze bell + dummy)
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
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m59_shaolin"
CACHE_DIR = Path(r"E:\tmp\jianghu\m59_tex_cache")
MANIFEST_PATH = OUT_DIR / "manifest.json"

MAX_BYTES_PER_GLB = 780 * 1024
MAX_TRIS_PER_GLB = 20_000

ASSET_KEYS = [
    "shaolin_daxiong_hall",
    "shaolin_pagoda_forest",
    "shaolin_dharma_cave_arch",
    "shaolin_training_stakes",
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
            f"[m59_shaolin] PASS {info['file']:<30} | {info['size_kib']:>5.1f} KiB | "
            f"{info['triangles']:>5} tris | {info['packed_images']} tex | {info['bake_s']:.2f}s"
        )

    wall_s = round(time.perf_counter() - t0, 2)
    sum_s = round(sum(timings.values()), 2)
    manifest = {
        "pipeline": "M59 Parallel Blender 5.3.0 Northern Song Songshan Shaolin Asset Pipeline",
        "wall_seconds": wall_s,
        "cumulative_worker_seconds": sum_s,
        "parallel_speedup": round(sum_s / max(wall_s, 0.01), 2),
        "assets": entries,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, ensure_ascii=False, indent=2), encoding="utf-8")
    print(
        f"[m59_shaolin] ALL 4 Songshan Shaolin GLBs verified in {wall_s:.2f}s wall "
        f"({manifest['parallel_speedup']:.2f}x parallel) -> {MANIFEST_PATH}"
    )


def run_worker(asset_key: str) -> None:
    import bmesh
    import bpy
    import numpy as np

    bpy.ops.wm.read_factory_settings(use_empty=True)
    for col in list(bpy.data.collections):
        bpy.data.collections.remove(col)

    def cached_png(kind: str) -> Path:
        CACHE_DIR.mkdir(parents=True, exist_ok=True)
        p = CACHE_DIR / f"m59_{kind}_{asset_key}_v2.png"
        if p.exists() and p.stat().st_size > 256:
            return p
        sz = 256
        y, x = np.mgrid[0:sz, 0:sz].astype(np.float32) / float(sz)
        if kind == "shaolin_glazed_tile":
            # Deep Songshan temple emerald-slate & ochre-amber curved barrel tiles (`少林琉璃青瓦`)
            flute = 0.5 + 0.5 * np.sin(x * 96.0)
            row = ((y * 16.0) % 1.0 > 0.85).astype(np.float32)
            moss = np.maximum(0.0, np.sin(x * 15.0 + y * 21.0) - 0.55) * 0.16
            r = 0.20 + flute * 0.09 - row * 0.08 + moss * 0.4
            g = 0.25 + flute * 0.11 - row * 0.09 + moss * 0.8
            b = 0.24 + flute * 0.10 - row * 0.08
        elif kind == "temple_vermilion_wall":
            # Weathered Northern Song monastery cinnabar-ochre plaster & dark wood grain
            grain = 0.5 + 0.5 * np.sin(x * 58.0 + np.sin(y * 18.0) * 1.4)
            stain = 0.5 + 0.5 * np.cos(y * 9.0 + x * 11.0)
            r = 0.56 + grain * 0.07 - stain * 0.06
            g = 0.19 + grain * 0.04 - stain * 0.03
            b = 0.13 + grain * 0.03 - stain * 0.02
        elif kind == "songshan_brick":
            # Aged Tang-Song Shaolin Pagoda Forest gray-ochre fired temple bricks
            row_i = np.floor(y * 18.0)
            bx = (x * 8.0 + (row_i % 2.0) * 0.5) % 1.0
            by = (y * 18.0) % 1.0
            mortar = ((bx > 0.91) | (by > 0.87)).astype(np.float32)
            var = 0.5 + 0.5 * np.sin(row_i * 4.3 + np.floor(x * 8.0) * 6.7)
            r = (0.48 + var * 0.11) * (1.0 - mortar) + 0.62 * mortar
            g = (0.42 + var * 0.09) * (1.0 - mortar) + 0.58 * mortar
            b = (0.36 + var * 0.08) * (1.0 - mortar) + 0.52 * mortar
        elif kind == "songshan_quartzite":
            # Organic stratified Songshan quartz-sandstone cliff rock with natural mineral grain (no harsh stripes!)
            strata = 0.5 + 0.5 * np.sin(y * 18.0 + np.sin(x * 9.0 + y * 5.0) * 1.9)
            crack = (np.abs(np.sin(x * 26.0 + np.cos(y * 14.0) * 1.6)) > 0.97).astype(np.float32)
            speck = 0.5 + 0.5 * np.sin(x * 84.0 + y * 37.0) * np.cos(y * 78.0 - x * 29.0)
            lichen = np.maximum(0.0, np.sin(x * 11.0 - y * 13.0) - 0.62) * 0.14
            r = 0.44 + strata * 0.07 + speck * 0.07 - crack * 0.14 - lichen * 0.12
            g = 0.40 + strata * 0.06 + speck * 0.06 - crack * 0.13 + lichen * 0.18
            b = 0.35 + strata * 0.05 + speck * 0.05 - crack * 0.11 - lichen * 0.08
        elif kind == "ironwood_stake":
            # Sweat-polished ironwood martial balance stakes & wooden dummy timber
            grain = 0.5 + 0.5 * np.sin(y * 92.0 + np.sin(x * 20.0) * 1.8)
            ring = (np.abs(((y * 5.0) % 1.0) - 0.5) > 0.46).astype(np.float32)
            r = 0.36 + grain * 0.10 - ring * 0.10
            g = 0.23 + grain * 0.07 - ring * 0.07
            b = 0.14 + grain * 0.04 - ring * 0.04
        else:
            r = np.full((sz, sz), 0.50, dtype=np.float32)
            g = np.full((sz, sz), 0.46, dtype=np.float32)
            b = np.full((sz, sz), 0.40, dtype=np.float32)

        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
        rgba = np.ones((sz, sz, 4), dtype=np.float32)
        rgba[:, :, :3] = arr.astype(np.float32) / 255.0
        img = bpy.data.images.new(f"Cache_{kind}", width=sz, height=sz, alpha=False)
        img.colorspace_settings.name = "sRGB"
        img.pixels.foreach_set(np.flipud(rgba).ravel())
        img.filepath_raw = str(p)
        img.file_format = "PNG"
        img.save()
        bpy.data.images.remove(img)
        return p

    def tex_mat(name: str, kind: str, rough: float = 0.62, metallic: float = 0.0) -> bpy.types.Material:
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

    def pbr_mat(
        name: str,
        rgb: tuple[float, float, float],
        rough: float = 0.46,
        metallic: float = 0.0,
        emit: float = 0.0,
    ) -> bpy.types.Material:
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

    def make_obj(name: str, bm: bmesh.types.BMesh, mat: bpy.types.Material) -> bpy.types.Object:
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        bmesh.ops.triangulate(bm, faces=bm.faces)
        uv_layer = bm.loops.layers.uv.verify()
        for f in bm.faces:
            n = f.normal
            ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
            for lp in f.loops:
                co = lp.vert.co
                if az >= ax and az >= ay:
                    u, v = co.x * 0.42, co.y * 0.42
                elif ax >= ay:
                    u, v = co.y * 0.42, co.z * 0.42
                else:
                    u, v = co.x * 0.42, co.z * 0.42
                lp[uv_layer].uv = (u, v)
        mesh = bpy.data.meshes.new(name)
        bm.to_mesh(mesh)
        bm.free()
        mesh.materials.append(mat)
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.scene.collection.objects.link(obj)
        return obj

    def add_box(bm: bmesh.types.BMesh, cx: float, cy: float, cz: float, sx: float, sy: float, sz: float) -> None:
        ret = bmesh.ops.create_cube(bm, size=1.0)
        for v in ret["verts"]:
            v.co.x = v.co.x * sx + cx
            v.co.y = v.co.y * sy + cy
            v.co.z = v.co.z * sz + cz

    def add_cyl(
        bm: bmesh.types.BMesh,
        cx: float,
        cy: float,
        cz: float,
        r1: float,
        r2: float,
        h: float,
        segs: int = 10,
    ) -> None:
        ret = bmesh.ops.create_cone(
            bm,
            cap_ends=True,
            cap_tris=False,
            segments=segs,
            radius1=r1,
            radius2=r2,
            depth=h,
        )
        for v in ret["verts"]:
            v.co.x += cx
            v.co.y += cy
            v.co.z += cz

    def add_hipped_roof(
        bm: bmesh.types.BMesh,
        cx: float,
        cy: float,
        z0: float,
        w0: float,
        d0: float,
        ridge_w: float,
        h: float,
    ) -> None:
        # Curved Chinese Song hip-and-gable roof with subtle upward corner lift (`起翘飞檐`)
        hw0, hd0 = w0 * 0.5, d0 * 0.5
        hrw = ridge_w * 0.5
        eave_lift = 0.28
        v0 = bm.verts.new((cx - hw0, cy - hd0, z0 + eave_lift))
        v1 = bm.verts.new((cx + hw0, cy - hd0, z0 + eave_lift))
        v2 = bm.verts.new((cx + hw0, cy + hd0, z0 + eave_lift))
        v3 = bm.verts.new((cx - hw0, cy + hd0, z0 + eave_lift))
        # Mid-eave dip for sweeping Song roof curve
        m0 = bm.verts.new((cx, cy - hd0 * 1.02, z0))
        m1 = bm.verts.new((cx + hw0 * 1.02, cy, z0))
        m2 = bm.verts.new((cx, cy + hd0 * 1.02, z0))
        m3 = bm.verts.new((cx - hw0 * 1.02, cy, z0))
        r0 = bm.verts.new((cx - hrw, cy, z0 + h))
        r1 = bm.verts.new((cx + hrw, cy, z0 + h))
        faces = [
            (v0, m0, r0),
            (m0, v1, r1, r0),
            (v1, m1, r1),
            (m1, v2, r1),
            (v2, m2, r1),
            (m2, v3, r0, r1),
            (v3, m3, r0),
            (m3, v0, r0),
            (v0, v3, v2, v1),
        ]
        for fl in faces:
            try:
                bm.faces.new(fl)
            except ValueError:
                pass

    if asset_key == "shaolin_daxiong_hall":
        mat_stone = tex_mat("SongStone", "songshan_quartzite", rough=0.82)
        mat_wall = tex_mat("ShaolinVermilion", "temple_vermilion_wall", rough=0.58)
        mat_roof = tex_mat("ShaolinRoof", "shaolin_glazed_tile", rough=0.46)
        mat_gold = pbr_mat("ShaolinGold", (0.90, 0.72, 0.24), rough=0.28, metallic=0.82)
        mat_glow = pbr_mat("SanctuaryPaper", (0.94, 0.66, 0.30), rough=0.45, metallic=0.0, emit=0.52)

        # 1. Carved 2-tier Sumeru stone terrace (`须弥座`) + triple stone staircase facing +Y (front)
        bm_stone = bmesh.new()
        add_box(bm_stone, 0.0, 0.0, 0.35, 13.6, 9.8, 0.70)
        add_box(bm_stone, 0.0, 0.0, 0.90, 12.6, 8.8, 0.44)
        for st in range(5):
            add_box(bm_stone, 0.0, 4.75 + st * 0.38, 0.95 - st * 0.18, 4.4, 0.44, 0.20)
        # Carved marble terrace balusters along front & sides
        for bx in [-5.8, -3.8, 3.8, 5.8]:
            add_cyl(bm_stone, bx, 4.35, 1.48, 0.14, 0.12, 0.76, 8)
            add_cyl(bm_stone, bx, -4.35, 1.48, 0.14, 0.12, 0.76, 8)
        add_box(bm_stone, -4.8, 4.35, 1.62, 2.2, 0.16, 0.16)
        add_box(bm_stone, 4.8, 4.35, 1.62, 2.2, 0.16, 0.16)
        make_obj("DaxiongDais", bm_stone, mat_stone)

        # 2. Vermilion timber walls, 12 colonnade pillars & upper clerestory drum
        bm_wall = bmesh.new()
        add_box(bm_wall, 0.0, -0.35, 3.05, 10.6, 6.4, 3.85)
        add_box(bm_wall, 0.0, -0.35, 6.05, 8.2, 4.6, 1.95)
        for px in [-5.4, -3.2, -1.1, 1.1, 3.2, 5.4]:
            add_cyl(bm_wall, px, 3.55, 3.05, 0.24, 0.21, 3.92, 10)
            add_cyl(bm_wall, px, -3.95, 3.05, 0.24, 0.21, 3.92, 10)
        # Bracket-set lintel beams (`斗拱额枋`) & carved timber lattice door mullions (`菱花隔扇`)
        add_box(bm_wall, 0.0, 3.55, 4.88, 11.4, 0.42, 0.46)
        add_box(bm_wall, 0.0, -3.95, 4.88, 11.4, 0.42, 0.46)
        for gx in [-2.6, 0.0, 2.6]:
            for dx in [-0.42, 0.0, 0.42]:
                add_box(bm_wall, gx + dx, 2.97, 2.65, 0.09, 0.09, 2.68)
            for dz in [1.72, 2.24, 2.76, 3.28, 3.74]:
                add_box(bm_wall, gx, 2.97, dz, 1.68, 0.09, 0.09)
        for gx in [-2.2, 0.0, 2.2]:
            add_box(bm_wall, gx, 2.04, 5.95, 0.09, 0.08, 1.12)
            add_box(bm_wall, gx, 2.04, 5.95, 1.38, 0.08, 0.09)
        make_obj("DaxiongStructure", bm_wall, mat_wall)

        # 3. Warm candle-lit lattice sanctuary doors & clerestory windows
        bm_glow = bmesh.new()
        for gx in [-2.6, 0.0, 2.6]:
            add_box(bm_glow, gx, 2.90, 2.65, 1.65, 0.12, 2.65)
        for gx in [-2.2, 0.0, 2.2]:
            add_box(bm_glow, gx, 1.98, 5.95, 1.35, 0.10, 1.10)
        make_obj("DaxiongLatticeGlow", bm_glow, mat_glow)

        # 4. Double-eave curved glazed Song roofs (`重檐歇山顶`)
        bm_roof = bmesh.new()
        add_hipped_roof(bm_roof, 0.0, -0.20, 4.92, 14.2, 10.2, 8.6, 1.55)
        add_hipped_roof(bm_roof, 0.0, -0.35, 6.85, 11.4, 7.6, 5.4, 2.55)
        make_obj("DaxiongRoofs", bm_roof, mat_roof)

        # 5. Gilded bronze ridge finials (`鸱吻`), rooftop dharma wheel & horizontal plaque (`大雄宝殿`)
        bm_gold = bmesh.new()
        add_box(bm_gold, 0.0, 3.78, 4.86, 2.85, 0.16, 0.84)
        add_box(bm_gold, 0.0, -0.35, 9.48, 5.6, 0.24, 0.24)
        for rx in [-2.75, 2.75]:
            add_cyl(bm_gold, rx, -0.35, 9.85, 0.22, 0.10, 0.72, 8)
        add_cyl(bm_gold, 0.0, -0.35, 9.95, 0.36, 0.12, 0.92, 12)
        make_obj("DaxiongGoldTrim", bm_gold, mat_gold)

    elif asset_key == "shaolin_pagoda_forest":
        mat_brick = tex_mat("PagodaBrick", "songshan_brick", rough=0.78)
        mat_stone = tex_mat("PagodaPlinth", "songshan_quartzite", rough=0.84)
        mat_gold = pbr_mat("StupaFinial", (0.86, 0.68, 0.24), rough=0.34, metallic=0.76)

        bm_stone = bmesh.new()
        bm_brick = bmesh.new()
        bm_gold = bmesh.new()
        # Three staggered Northern Song hexagonal/octagonal dense-eave brick stupas (`密檐式砖塔`)
        stupas = [
            (0.0, 0.0, 9.4, 1.45, 7, 8),   # Tall central master pagoda (7 tiers, octagonal)
            (-3.4, 1.3, 6.8, 1.15, 5, 6),  # West elder hexagonal stupa (5 tiers)
            (3.2, -1.1, 5.6, 1.02, 5, 6),  # East senior stupa (5 tiers)
        ]
        for sx, sy, total_h, base_r, tiers, segs in stupas:
            # Stepped stone sumeru plinth
            add_cyl(bm_stone, sx, sy, 0.32, base_r * 1.18, base_r * 1.12, 0.64, segs)
            add_cyl(bm_stone, sx, sy, 0.80, base_r * 0.96, base_r * 1.04, 0.34, segs)
            # First tall masonry shaft with relic arch relief
            shaft_h = total_h * 0.28
            z_cur = 0.96 + shaft_h * 0.5
            add_cyl(bm_brick, sx, sy, z_cur, base_r * 0.88, base_r * 0.84, shaft_h, segs)
            z_top = 0.96 + shaft_h
            # Multi-tiered dense corbelled brick eaves (`密檐`) tapering gracefully
            rem_h = total_h - z_top - 1.1
            tier_h = rem_h / float(tiers)
            for ti in range(tiers):
                frac = ti / float(tiers)
                r_core = base_r * (0.80 - frac * 0.40)
                r_eave = r_core * 1.34
                add_cyl(bm_brick, sx, sy, z_top + tier_h * 0.28, r_eave, r_core * 0.96, tier_h * 0.42, segs)
                add_cyl(bm_brick, sx, sy, z_top + tier_h * 0.72, r_core, r_core * 0.94, tier_h * 0.52, segs)
                z_top += tier_h
            # Lotus roof cap & bronze spire (`塔刹`)
            add_cyl(bm_stone, sx, sy, z_top + 0.22, base_r * 0.46, base_r * 0.14, 0.44, segs)
            add_cyl(bm_gold, sx, sy, z_top + 0.78, 0.16, 0.04, 0.86, 10)
        make_obj("PagodaPlinths", bm_stone, mat_stone)
        make_obj("PagodaBodies", bm_brick, mat_brick)
        make_obj("PagodaFinials", bm_gold, mat_gold)

    elif asset_key == "shaolin_dharma_cave_arch":
        mat_rock = tex_mat("SongshanCliff", "songshan_quartzite", rough=0.86)
        mat_brick = tex_mat("CaveBrick", "songshan_brick", rough=0.76)
        mat_gold = pbr_mat("DharmaHaloGold", (0.90, 0.70, 0.24), rough=0.34, metallic=0.78, emit=0.35)
        mat_incense = pbr_mat("CaveLampGlow", (0.96, 0.68, 0.28), rough=0.38, metallic=0.1, emit=0.72)

        # 1. Sculpted overhanging Songshan quartzite cliff monolith framing the recessed grotto
        bm_rock = bmesh.new()
        add_box(bm_rock, -3.1, 0.0, 3.6, 2.8, 3.8, 7.2)  # Left cliff buttress
        add_box(bm_rock, 3.1, 0.0, 3.6, 2.8, 3.8, 7.2)   # Right cliff buttress
        add_box(bm_rock, 0.0, -1.6, 3.8, 6.2, 1.4, 7.6)  # Deep grotto back rock face (`面壁石`)
        add_box(bm_rock, 0.0, 0.2, 6.4, 9.2, 4.4, 2.6)   # Overhanging cliff brow
        add_box(bm_rock, 0.0, -0.3, 8.2, 6.8, 3.2, 1.6)  # Summit crag crown
        # Stratified boulder ledges along flanks
        add_cyl(bm_rock, -4.4, 0.8, 1.4, 1.8, 1.1, 2.8, 7)
        add_cyl(bm_rock, 4.4, 0.9, 1.6, 1.9, 1.2, 3.2, 7)
        make_obj("DharmaCliffRock", bm_rock, mat_rock)

        # 2. Carved Song masonry cave arch portal + stone lotus meditation seat (`面壁禅台`)
        bm_arch = bmesh.new()
        add_box(bm_arch, -1.65, 1.72, 2.1, 0.65, 0.75, 4.2)
        add_box(bm_arch, 1.65, 1.72, 2.1, 0.65, 0.75, 4.2)
        add_box(bm_arch, 0.0, 1.75, 4.35, 4.2, 0.85, 0.65)
        # Stepped grotto threshold & carved meditation lotus seat inside cave
        add_box(bm_arch, 0.0, 0.85, 0.18, 3.6, 2.8, 0.36)
        add_cyl(bm_arch, 0.0, -0.25, 0.62, 1.05, 0.92, 0.56, 10)
        # Offering incense stone table
        add_box(bm_arch, 0.0, 1.55, 0.72, 1.65, 0.62, 0.24)
        add_box(bm_arch, -0.58, 1.55, 0.36, 0.24, 0.44, 0.52)
        add_box(bm_arch, 0.58, 1.55, 0.36, 0.24, 0.44, 0.52)
        make_obj("DharmaCaveArch", bm_arch, mat_brick)

        # 3. Carved gilded Bodhidharma cliff relief halo (`达摩祖师金轮`) & ever-burning cave lamp
        bm_gold = bmesh.new()
        add_cyl(bm_gold, 0.0, -0.82, 2.45, 0.95, 0.95, 0.14, 16)
        add_box(bm_gold, 0.0, 2.12, 4.38, 1.85, 0.12, 0.58)
        make_obj("DharmaGoldRelief", bm_gold, mat_gold)

        bm_lamp = bmesh.new()
        add_cyl(bm_lamp, 0.0, 1.55, 1.08, 0.18, 0.22, 0.44, 10)
        make_obj("DharmaCaveLamp", bm_lamp, mat_incense)

    elif asset_key == "shaolin_training_stakes":
        mat_wood = tex_mat("IronwoodStake", "ironwood_stake", rough=0.52)
        mat_stone = tex_mat("StakeFooting", "songshan_quartzite", rough=0.84)
        mat_vermilion = tex_mat("BellFrame", "temple_vermilion_wall", rough=0.54)
        mat_bronze = pbr_mat("MonasteryBronze", (0.52, 0.44, 0.24), rough=0.34, metallic=0.84)

        # 1. Nine staggered *Meihuazhuang* plum-blossom martial balance stakes (`梅花桩`) + wooden dummy (`木人桩`)
        bm_wood = bmesh.new()
        bm_stone = bmesh.new()
        stake_coords = [
            (-2.4, -1.4, 0.75), (-1.2, -1.6, 1.05), (0.0, -1.3, 1.35),
            (-2.2, 0.0, 1.15),  (-0.9, 0.1, 1.55),  (0.3, 0.0, 1.25),
            (-2.1, 1.4, 0.90),  (-0.8, 1.5, 1.30),  (0.4, 1.3, 0.85),
        ]
        for sx, sy, sh in stake_coords:
            add_cyl(bm_stone, sx, sy, 0.12, 0.28, 0.24, 0.24, 8)
            add_cyl(bm_wood, sx, sy, 0.24 + sh * 0.5, 0.14, 0.13, sh, 10)
        # Carved Shaolin Wooden Martial Dummy (`木人桩`) at `(2.4, -0.8)`
        add_cyl(bm_stone, 2.4, -0.8, 0.14, 0.46, 0.40, 0.28, 8)
        add_cyl(bm_wood, 2.4, -0.8, 1.05, 0.18, 0.16, 1.72, 10)
        for ay, az in [(-0.22, 1.38), (0.22, 1.38), (0.0, 1.05)]:
            add_box(bm_wood, 2.4 + ay, -0.38, az, 0.10, 0.72, 0.10)
        make_obj("ShaolinStakesWood", bm_wood, mat_wood)
        make_obj("ShaolinStakesStone", bm_stone, mat_stone)

        # 2. Suspended Resonance Bronze Temple Bell (`少林晨钟`) on vermilion timber A-frame at `(2.4, 1.4)`
        bm_frame = bmesh.new()
        add_box(bm_frame, 1.65, 1.4, 1.35, 0.18, 0.18, 2.70)
        add_box(bm_frame, 3.15, 1.4, 1.35, 0.18, 0.18, 2.70)
        add_box(bm_frame, 2.40, 1.4, 2.68, 2.15, 0.26, 0.24)
        add_box(bm_frame, 2.40, 1.4, 2.94, 2.45, 0.95, 0.28)
        make_obj("ShaolinBellFrame", bm_frame, mat_vermilion)

        bm_bronze = bmesh.new()
        add_cyl(bm_bronze, 2.40, 1.4, 1.68, 0.56, 0.36, 1.15, 14)
        add_cyl(bm_bronze, 2.40, 1.4, 2.38, 0.14, 0.10, 0.36, 8)
        make_obj("ShaolinBronzeBell", bm_bronze, mat_bronze)

    else:
        raise ValueError(f"Unknown asset_key: {asset_key}")

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    out_path = OUT_DIR / f"{asset_key}.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(out_path),
        export_format="GLB",
        export_texcoords=True,
        export_normals=True,
        export_tangents=True,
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
