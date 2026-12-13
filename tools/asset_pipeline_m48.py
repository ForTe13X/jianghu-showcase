#!/usr/bin/env python3
"""M48 Optimized Parallel Asset Production Pipeline + Automated GLB Budget Validator (Blender 5.3.0).

Architecture:
  - **Outer Orchestrator Mode** (default when invoked via Python):
      1. Fans out all 6 Northern Song Ontology Craft-Station assets across parallel headless
         Blender 5.3.0 worker processes (`--worker <asset_key>`) using a shared hash-keyed disk
         texture cache on `E:/tmp/jianghu/m48_tex_cache` (zero redundant texture re-synthesis!).
      2. Runs an automated binary GLB JSON-chunk auditor verifying every asset's:
         - file byte size <= 600 KiB
         - total triangle count <= 12,000
         - presence of `NORMAL`, `TEXCOORD_0`, and `TANGENT` vertex attributes on all primitives
         - presence of embedded PBR images
      3. Writes a machine-readable `rust/assets/models/m48_ontology/manifest.json` report.
  - **Inner Blender Worker Mode** (`blender --background --factory-startup --python tools/asset_pipeline_m48.py -- --worker <key>`):
      Bakes one triangulated, beveled, packed-PBR GLB with cached textures.

Run:
  python tools/asset_pipeline_m48.py
"""

from __future__ import annotations

import concurrent.futures
import hashlib
import json
import math
import struct
import subprocess
import sys
import time
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
BLENDER_EXE = Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe")
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m48_ontology"
CACHE_DIR = Path(r"E:\tmp\jianghu\m48_tex_cache")
MANIFEST_PATH = OUT_DIR / "manifest.json"

MAX_BYTES_PER_GLB = 600 * 1024
MAX_TRIS_PER_GLB = 12_000

ASSET_KEYS = [
    "song_silk_brocade_loom",
    "song_dragon_kiln_rack",
    "song_jade_carving_lathe",
    "song_tea_roasting_pan",
    "song_apothecary_herb_cabinet",
    "song_lacquer_dye_vats",
]

ASSET_META = {
    "song_silk_brocade_loom": ("宋锦织机坊", "SilkBrocadeLoom"),
    "song_dragon_kiln_rack": ("龙泉青瓷晾坯架", "DragonKiln"),
    "song_jade_carving_lathe": ("琢玉旋车坊", "JadeCarvingLathe"),
    "song_tea_roasting_pan": ("西湖焙茶铁锅灶", "TeaRoastingPan"),
    "song_apothecary_herb_cabinet": ("回春百草药柜", "ApothecaryCabinet"),
    "song_lacquer_dye_vats": ("生漆茜草染缸坊", "LacquerDyeVats"),
}


# ---------------------------------------------------------------------------
# Binary GLB Budget & Integrity Validator (runs in outer Python orchestrator)
# ---------------------------------------------------------------------------
def audit_glb(glb_path: Path) -> dict:
    raw = glb_path.read_bytes()
    size_bytes = len(raw)
    if len(raw) < 20 or raw[:4] != b"glTF":
        raise RuntimeError(f"{glb_path.name}: invalid glTF magic header")
    version, _length = struct.unpack_from("<II", raw, 4)
    if version != 2:
        raise RuntimeError(f"{glb_path.name}: unsupported glTF version {version}")
    chunk_len, chunk_type = struct.unpack_from("<II", raw, 12)
    if chunk_type != 0x4E4F534A:  # 'JSON'
        raise RuntimeError(f"{glb_path.name}: first chunk is not JSON")
    doc = json.loads(raw[20 : 20 + chunk_len].decode("utf-8"))

    accessors = doc.get("accessors", [])
    total_tris = 0
    total_verts = 0
    prim_count = 0
    missing_tangents = 0
    for mesh in doc.get("meshes", []):
        for prim in mesh.get("primitives", []):
            prim_count += 1
            attrs = prim.get("attributes", {})
            if "POSITION" in attrs:
                total_verts += int(accessors[attrs["POSITION"]]["count"])
            if "indices" in prim:
                total_tris += int(accessors[prim["indices"]]["count"]) // 3
            for req in ("POSITION", "NORMAL", "TEXCOORD_0", "TANGENT"):
                if req not in attrs:
                    if req == "TANGENT":
                        missing_tangents += 1
                    else:
                        raise RuntimeError(f"{glb_path.name}: missing {req}")

    images = len(doc.get("images", []))
    materials = len(doc.get("materials", []))
    passed = (
        size_bytes <= MAX_BYTES_PER_GLB
        and total_tris <= MAX_TRIS_PER_GLB
        and missing_tangents == 0
        and images >= 1
    )
    if not passed:
        raise RuntimeError(
            f"{glb_path.name} failed budget gate: bytes={size_bytes}, tris={total_tris}, "
            f"missing_tangents={missing_tangents}, images={images}"
        )
    return {
        "file": glb_path.name,
        "station_zh": ASSET_META[glb_path.stem][0],
        "station_enum": ASSET_META[glb_path.stem][1],
        "size_bytes": size_bytes,
        "size_kib": round(size_bytes / 1024.0, 1),
        "vertices": total_verts,
        "triangles": total_tris,
        "primitives": prim_count,
        "materials": materials,
        "packed_images": images,
        "missing_tangents": missing_tangents,
        "sha256_16": hashlib.sha256(raw).hexdigest()[:16],
        "budget_pass": True,
    }


def run_orchestrator() -> None:
    t0 = time.perf_counter()
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    if not BLENDER_EXE.exists():
        raise FileNotFoundError(f"Blender 5.3.0 not found at {BLENDER_EXE}")

    def _run_one(key: str) -> tuple[str, float, str]:
        w0 = time.perf_counter()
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
            raise RuntimeError(f"worker {key} failed:\n{res.stdout}\n{res.stderr}")
        return key, time.perf_counter() - w0, res.stdout.strip()

    workers = min(6, len(ASSET_KEYS))
    timings = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as ex:
        futs = [ex.submit(_run_one, k) for k in ASSET_KEYS]
        for f in concurrent.futures.as_completed(futs):
            k, dt, _out = f.result()
            timings[k] = round(dt, 2)

    entries = []
    for k in ASSET_KEYS:
        info = audit_glb(OUT_DIR / f"{k}.glb")
        info["bake_s"] = timings[k]
        entries.append(info)
        print(
            f"[m48_pipeline] PASS {info['file']:<34} | {info['size_kib']:>5.1f} KiB | "
            f"{info['triangles']:>5} tris | {info['packed_images']} tex | {info['bake_s']:.2f}s"
        )

    wall_s = round(time.perf_counter() - t0, 2)
    sum_s = round(sum(timings.values()), 2)
    manifest = {
        "pipeline": "M48 Parallel Blender 5.3.0 Ontology Asset Pipeline",
        "workers": workers,
        "wall_seconds": wall_s,
        "cumulative_worker_seconds": sum_s,
        "parallel_speedup": round(sum_s / max(wall_s, 0.01), 2),
        "budget_limits": {"max_bytes": MAX_BYTES_PER_GLB, "max_triangles": MAX_TRIS_PER_GLB},
        "cache_dir": str(CACHE_DIR),
        "assets": entries,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, ensure_ascii=False, indent=2), encoding="utf-8")
    print(
        f"[m48_pipeline] ALL 6 ontology craft-station GLBs verified in {wall_s:.2f}s wall "
        f"({sum_s:.2f}s worker sum, {manifest['parallel_speedup']:.2f}x parallel) -> {MANIFEST_PATH}"
    )


# ---------------------------------------------------------------------------
# Blender Worker Implementation (only imports bpy/bmesh/numpy in worker mode)
# ---------------------------------------------------------------------------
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
        p = CACHE_DIR / f"m48_{kind}_v1.png"
        if p.exists() and p.stat().st_size > 256:
            return p
        sz = 256
        y, x = np.mgrid[0:sz, 0:sz].astype(np.float32) / float(sz)
        if kind == "song_pine":
            grain = 0.5 + 0.5 * np.sin(x * 54.0 + np.sin(y * 12.0) * 2.4)
            r = 0.34 + grain * 0.14
            g = 0.22 + grain * 0.09
            b = 0.12 + grain * 0.05
        elif kind == "celadon_glaze":
            crackle = (np.abs(np.sin(x * 38.0 + np.cos(y * 34.0) * 1.4)) < 0.04).astype(np.float32)
            r = 0.42 - crackle * 0.12
            g = 0.64 - crackle * 0.12
            b = 0.58 - crackle * 0.10
        elif kind == "silk_warp":
            stripe = 0.5 + 0.5 * np.sin(x * 160.0)
            gold = (np.abs((y * 6.0) % 1.0 - 0.5) < 0.09).astype(np.float32)
            r = (0.24 + stripe * 0.10) * (1.0 - gold) + 0.86 * gold
            g = (0.56 + stripe * 0.12) * (1.0 - gold) + 0.72 * gold
            b = (0.54 + stripe * 0.12) * (1.0 - gold) + 0.30 * gold
        elif kind == "brick_kiln":
            row = np.floor(y * 12.0)
            off = (row % 2.0) * 0.5
            mortar = (((x * 6.0 + off) % 1.0 < 0.06) | ((y * 12.0) % 1.0 < 0.09)).astype(np.float32)
            r = 0.32 * (1.0 - mortar) + 0.58 * mortar
            g = 0.33 * (1.0 - mortar) + 0.56 * mortar
            b = 0.35 * (1.0 - mortar) + 0.52 * mortar
        elif kind == "apothecary_drawer":
            gx = (x * 4.0) % 1.0
            gy = (y * 6.0) % 1.0
            seam = ((gx < 0.06) | (gx > 0.94) | (gy < 0.07) | (gy > 0.93)).astype(np.float32)
            label = ((np.abs(gx - 0.5) < 0.24) & (np.abs(gy - 0.66) < 0.12)).astype(np.float32)
            r = 0.30 * (1.0 - seam) * (1.0 - label) + 0.10 * seam + 0.84 * label
            g = 0.16 * (1.0 - seam) * (1.0 - label) + 0.06 * seam + 0.76 * label
            b = 0.09 * (1.0 - seam) * (1.0 - label) + 0.04 * seam + 0.58 * label
        elif kind == "indigo_dye":
            ripple = 0.04 * np.sin(np.sqrt((x - 0.5) ** 2 + (y - 0.5) ** 2) * 58.0)
            r = 0.10 + ripple
            g = 0.20 + ripple
            b = 0.44 + ripple * 1.4
        else:
            r = np.full((sz, sz), 0.55, dtype=np.float32)
            g = np.full((sz, sz), 0.52, dtype=np.float32)
            b = np.full((sz, sz), 0.48, dtype=np.float32)
        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
        rgba = np.ones((sz, sz, 4), dtype=np.float32)
        rgba[:, :, :3] = arr.astype(np.float32) / 255.0
        img = bpy.data.images.new(f"Cache_{kind}", width=sz, height=sz, alpha=False)
        img.colorspace_settings.name = "sRGB"
        img.pixels.foreach_set(np.flipud(rgba).ravel())
        tmp = CACHE_DIR / f"m48_{kind}_{asset_key}.tmp.png"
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

    def tex_mat(name: str, kind: str, rough: float = 0.50, metallic: float = 0.0) -> bpy.types.Material:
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

    def pbr_mat(name: str, rgb: tuple[float, float, float], rough: float = 0.48, metallic: float = 0.0) -> bpy.types.Material:
        mat = bpy.data.materials.new(name)
        mat.use_nodes = True
        bsdf = mat.node_tree.nodes.get("Principled BSDF")
        bsdf.inputs["Base Color"].default_value = (rgb[0], rgb[1], rgb[2], 1.0)
        bsdf.inputs["Roughness"].default_value = rough
        bsdf.inputs["Metallic"].default_value = metallic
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

    def cyl(bm, r1, r2, d, loc, segs=14, rot=(0, 0, 0), mi=0, smooth=True):
        t = bmesh.new()
        bmesh.ops.create_cone(t, cap_ends=True, cap_tris=False, segments=segs, radius1=r1, radius2=r2, depth=d)
        if any(abs(a) > 1e-5 for a in rot):
            bmesh.ops.rotate(t, cent=(0, 0, 0), matrix=Euler(rot, "XYZ").to_matrix(), verts=t.verts)
        bmesh.ops.translate(t, vec=loc, verts=t.verts)
        for f in t.faces:
            f.material_index = mi
            f.smooth = smooth
        merge(bm, t)

    bm = bmesh.new()
    if asset_key == "song_silk_brocade_loom":
        mats = [
            tex_mat("Pine", "song_pine", 0.56),
            tex_mat("SilkWarp", "silk_warp", 0.38),
            pbr_mat("BrassShuttle", (0.86, 0.70, 0.28), 0.26, 0.88),
            pbr_mat("CrimsonSilk", (0.66, 0.14, 0.14), 0.44),
        ]
        # Sturdy Northern Song drawloom frame (`花楼织机`)
        for sx in (-0.82, 0.82):
            for sy in (-0.64, 0.64):
                box(bm, (0.10, 0.10, 1.56), (sx, sy, 0.78), bevel=0.014, mi=0)
            box(bm, (0.09, 1.44, 0.10), (sx, 0.0, 0.28), bevel=0.012, mi=0)
            box(bm, (0.09, 1.44, 0.10), (sx, 0.0, 1.48), bevel=0.012, mi=0)
        # Draw-tower upper frame + warp roller + cloth beam + angled taut celadon-gold brocade web!
        for sx in (-0.68, 0.68):
            box(bm, (0.08, 0.08, 0.86), (sx, -0.18, 1.92), bevel=0.01, mi=0)
        box(bm, (1.52, 0.10, 0.10), (0.0, -0.18, 2.34), bevel=0.012, mi=0)
        cyl(bm, 0.11, 0.11, 1.56, (0.0, -0.58, 0.86), rot=(0, math.pi / 2, 0), mi=1)
        cyl(bm, 0.10, 0.10, 1.56, (0.0, 0.58, 0.80), rot=(0, math.pi / 2, 0), mi=3)
        box(bm, (1.36, 1.16, 0.025), (0.0, 0.0, 0.84), rot=(-0.06, 0, 0), mi=1)
        box(bm, (1.44, 0.06, 0.34), (0.0, 0.04, 1.06), bevel=0.008, mi=2)  # Reed batten + shuttle
        box(bm, (0.28, 0.06, 0.045), (0.34, 0.22, 0.88), bevel=0.01, mi=2)
    elif asset_key == "song_dragon_kiln_rack":
        mats = [
            tex_mat("RackPine", "song_pine", 0.58),
            tex_mat("CeladonGlaze", "celadon_glaze", 0.20),
            pbr_mat("RawClay", (0.58, 0.52, 0.44), 0.82),
            pbr_mat("BronzeRim", (0.78, 0.62, 0.26), 0.32, 0.82),
        ]
        # 3-tier kiln porcelain drying rack (`龙泉青瓷晾坯架`)
        for sx in (-0.96, 0.96):
            for sy in (-0.30, 0.30):
                box(bm, (0.08, 0.08, 1.88), (sx, sy, 0.94), bevel=0.01, mi=0)
        for sz in (0.34, 0.92, 1.50):
            box(bm, (2.06, 0.68, 0.06), (0.0, 0.0, sz), bevel=0.012, mi=0)
        # Rows of sculpted Longquan celadon *Meiping* vases, bowls & raw bisque jars
        for i in range(5):
            px = -0.74 + i * 0.37
            mi = 1 if i % 2 == 0 else 2
            cyl(bm, 0.075, 0.12, 0.24, (px, 0.0, 1.66), segs=14, mi=mi)
            cyl(bm, 0.12, 0.042, 0.14, (px, 0.0, 1.85), segs=14, mi=mi)
            cyl(bm, 0.11, 0.065, 0.12, (px, 0.02, 1.01), segs=14, mi=1)
            cyl(bm, 0.12, 0.10, 0.28, (px, -0.02, 0.52), segs=14, mi=mi)
        box(bm, (2.14, 0.78, 0.06), (0.0, 0.0, 1.90), bevel=0.01, mi=3)
    elif asset_key == "song_jade_carving_lathe":
        mats = [
            tex_mat("BenchPine", "song_pine", 0.54),
            pbr_mat("AbrasiveWheel", (0.34, 0.35, 0.38), 0.42, 0.78),
            pbr_mat("MuttonJade", (0.68, 0.90, 0.82), 0.20, 0.04),
            tex_mat("WaterBasin", "celadon_glaze", 0.22),
            pbr_mat("BrassCollar", (0.86, 0.70, 0.28), 0.26, 0.88),
        ]
        # Treadle-driven Song jade-carving bench (`琢玉旋车坊`)
        box(bm, (1.62, 0.84, 0.10), (0.0, 0.0, 0.84), bevel=0.02, mi=0)
        for sx in (-0.72, 0.72):
            for sy in (-0.34, 0.34):
                box(bm, (0.09, 0.09, 0.82), (sx, sy, 0.41), bevel=0.012, mi=0)
        # Foot treadles below + iron rotary shaft + spinning abrasive disc + jade *Bi* discs!
        for sx in (-0.24, 0.24):
            box(bm, (0.16, 0.62, 0.04), (sx, 0.14, 0.14), rot=(0.18, 0, 0), bevel=0.008, mi=0)
        box(bm, (0.12, 0.14, 0.42), (-0.42, 0.0, 1.08), bevel=0.014, mi=0)
        box(bm, (0.12, 0.14, 0.42), (0.18, 0.0, 1.08), bevel=0.014, mi=0)
        cyl(bm, 0.032, 0.032, 0.96, (-0.12, 0.0, 1.18), rot=(0, math.pi / 2, 0), mi=4)
        cyl(bm, 0.22, 0.22, 0.032, (0.28, 0.0, 1.18), segs=20, rot=(0, math.pi / 2, 0), mi=1)
        # Water trough + raw Hetian jade boulder + 2 finished carved jade *bi*-discs on display
        cyl(bm, 0.22, 0.18, 0.20, (0.56, 0.10, 0.98), segs=14, mi=3)
        box(bm, (0.24, 0.22, 0.22), (-0.54, 0.18, 1.00), rot=(0.2, 0.3, 0.4), bevel=0.05, mi=2)
        for k, px in enumerate((-0.26, -0.02)):
            cyl(bm, 0.12, 0.12, 0.026, (px, 0.28, 1.02), segs=18, rot=(math.pi / 2 - 0.2, 0, k * 0.2), mi=2)
    elif asset_key == "song_tea_roasting_pan":
        mats = [
            tex_mat("StoveBrick", "brick_kiln", 0.74),
            pbr_mat("CastIronPan", (0.16, 0.16, 0.18), 0.38, 0.82),
            pbr_mat("FreshTeaLeaves", (0.18, 0.44, 0.20), 0.66),
            tex_mat("BambooTray", "song_pine", 0.58),
            pbr_mat("CharcoalEmber", (0.94, 0.36, 0.10), 0.45),
        ]
        # Slanted Song brick tea-roasting hearth (`西湖焙茶铁锅灶`)
        box(bm, (1.54, 1.02, 0.82), (0.0, 0.0, 0.41), bevel=0.025, mi=0)
        box(bm, (0.38, 0.22, 0.32), (0.0, 0.48, 0.24), bevel=0.012, mi=4)  # Charcoal firebox glow
        # Tilted wide cast-iron wok filled with emerald West-Lake tea leaves
        cyl(bm, 0.44, 0.56, 0.20, (-0.18, 0.0, 0.88), segs=20, rot=(0.14, 0, 0), mi=1)
        cyl(bm, 0.42, 0.12, 0.12, (-0.18, 0.0, 0.96), segs=16, rot=(0.14, 0, 0), mi=2)
        # Side stepped woven bamboo tea-cooling trays + brick chimney flue
        cyl(bm, 0.36, 0.38, 0.06, (0.58, 0.08, 0.88), segs=18, mi=3)
        cyl(bm, 0.30, 0.10, 0.07, (0.58, 0.08, 0.93), segs=14, mi=2)
        box(bm, (0.32, 0.32, 1.38), (-0.54, -0.34, 1.48), bevel=0.02, mi=0)
    elif asset_key == "song_apothecary_herb_cabinet":
        mats = [
            tex_mat("DrawerFront", "apothecary_drawer", 0.44),
            tex_mat("CabinetWood", "song_pine", 0.48),
            pbr_mat("BrassPull", (0.88, 0.72, 0.28), 0.24, 0.90),
            tex_mat("PorcelainMortar", "celadon_glaze", 0.22),
            pbr_mat("DriedHerbs", (0.36, 0.46, 0.22), 0.72),
        ]
        # Iconic 24-drawer Northern Song Apothecary Medicine Cabinet (`回春百草药柜`)
        box(bm, (1.88, 0.62, 2.08), (0.0, -0.14, 1.04), bevel=0.024, mi=1)
        box(bm, (1.72, 0.08, 1.84), (0.0, 0.16, 1.08), bevel=0.01, mi=0)  # 4×6 labeled drawers
        # Brass ring pulls across the drawers
        for r in range(4):
            for c in range(4):
                px = -0.60 + c * 0.40
                pz = 0.46 + r * 0.40
                cyl(bm, 0.024, 0.024, 0.03, (px, 0.22, pz), segs=10, rot=(math.pi / 2, 0, 0), mi=2)
        # Front herbalist compounding counter + celadon mortar/pestle + hanging herb bundles
        box(bm, (1.96, 0.44, 0.84), (0.0, 0.40, 0.42), bevel=0.02, mi=1)
        cyl(bm, 0.11, 0.14, 0.16, (-0.36, 0.44, 0.92), segs=14, mi=3)
        cyl(bm, 0.024, 0.034, 0.26, (-0.32, 0.44, 1.04), rot=(0.3, 0.2, 0), mi=3)
        for sx in (0.18, 0.46, 0.70):
            cyl(bm, 0.07, 0.03, 0.24, (sx, 0.36, 1.96), segs=8, mi=4)
    elif asset_key == "song_lacquer_dye_vats":
        mats = [
            pbr_mat("StoneVat", (0.44, 0.43, 0.42), 0.74),
            tex_mat("IndigoLiquid", "indigo_dye", 0.18),
            pbr_mat("MadderCrimson", (0.64, 0.14, 0.15), 0.22),
            pbr_mat("SaffronGold", (0.82, 0.56, 0.14), 0.22),
            tex_mat("DryingPoles", "song_pine", 0.54),
            tex_mat("DyedSilk", "silk_warp", 0.40),
        ]
        # Triplet stone dye vats (`靛青 / 茜草 / 栀黄`) + overhead bamboo silk-drying rack!
        for vx, lmi in ((-0.74, 1), (0.0, 2), (0.74, 3)):
            cyl(bm, 0.34, 0.38, 0.74, (vx, 0.18, 0.37), segs=16, mi=0)
            cyl(bm, 0.31, 0.31, 0.04, (vx, 0.18, 0.69), segs=16, mi=lmi)
        # Tall timber silk-drying gantry behind vats with 3 draped dyed silk bolts
        for sx in (-1.08, 1.08):
            cyl(bm, 0.055, 0.048, 2.52, (sx, -0.36, 1.26), segs=10, mi=4)
        cyl(bm, 0.045, 0.045, 2.46, (0.0, -0.36, 2.38), rot=(0, math.pi / 2, 0), mi=4)
        for sx, smi in ((-0.68, 5), (0.0, 2), (0.68, 3)):
            box(bm, (0.48, 0.05, 1.54), (sx, -0.36, 1.62), bevel=0.01, mi=smi)
    else:
        raise ValueError(f"Unknown asset key: {asset_key}")

    bmesh.ops.triangulate(bm, faces=bm.faces)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    uv_layer = bm.loops.layers.uv.verify()
    for f in bm.faces:
        n = f.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for loop in f.loops:
            co = loop.vert.co
            if az >= ax and az >= ay:
                loop[uv_layer].uv = (co.x * 0.6 + 0.5, co.y * 0.6 + 0.5)
            elif ax >= ay:
                loop[uv_layer].uv = (co.y * 0.6 + 0.5, co.z * 0.6 + 0.5)
            else:
                loop[uv_layer].uv = (co.x * 0.6 + 0.5, co.z * 0.6 + 0.5)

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
    print(f"[m48_worker] baked {out_glb.name}")


if __name__ == "__main__":
    if "--worker" in sys.argv:
        idx = sys.argv.index("--worker")
        run_worker(sys.argv[idx + 1])
    else:
        run_orchestrator()
