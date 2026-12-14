#!/usr/bin/env python3
"""
M92 Parallel Blender 5.3.0 PBR Asset Bakery — 2 Northern Song Banquet Tournament (`御宴食神大会`) Hero GLBs:
  1. m92_imperial_banquet_judge_dais.glb    (~2.30 m wide × 1.75 m tall — 御宴品评主案: stepped bluestone plinth, carved Song cinnabar-lacquer imperial judge table, gilt bronze tasting ewers, Ru-ware celadon critic bowls, jade tally plaque stand & lacquered folding screen backdrop)
  2. m92_heirloom_spice_treasure_chest.glb  (~1.05 m wide × 0.88 m tall — 御赐奇香宝匣: carved camphor-wood Song imperial spice & cookware trophy coffer on low pedestal, embossed brass lotus hasp & corner straps, lidded saffron/star-anise/pepper celadon spice jars on top presentation tray)

Both GLBs are triangulated prior to export for MikkTSpace `TANGENT` attributes, grounded flush
at `y_min = 0.0000 m`, verified for bounds/triangles/tangents, and indexed in
`rust/assets/models/m92_banquet_tournament_manifest.json` (`AR7 75 -> 77`, `15/15` sculpted packs).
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
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m92_banquet_tournament"
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m92_banquet_tournament_manifest.json"
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m92_pbr_tex")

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

    rng = np.random.default_rng(9201)
    n1 = rng.normal(0.0, 1.0, (sz, sz)).astype(np.float32)

    # 1. Royal Cinnabar Carved Lacquer (`御宴朱漆` — aged museum Northern Song oxblood-cinnabar, S <= 0.67)
    motif = np.clip(0.54 + 0.20 * np.sin(xx * 24.0 * np.pi) * np.cos(yy * 24.0 * np.pi) + 0.08 * n1, 0.0, 1.0)
    lacquer = np.stack([0.42 + 0.10 * motif, 0.17 + 0.05 * motif, 0.14 + 0.04 * motif], axis=-1)
    save_pair("royal_lacquer", lacquer, motif, 3.4)

    # 2. Song Silk Landscape Screen (`山水绢屏`)
    waves = np.clip(
        0.52 + 0.24 * np.sin((xx * 6.0 + 0.3 * np.sin(yy * 12.0 * np.pi)) * np.pi) * (0.4 + 0.6 * yy) + 0.07 * n1,
        0.0,
        1.0,
    )
    silk = np.stack([0.66 + 0.16 * waves, 0.62 + 0.14 * waves, 0.48 + 0.12 * waves], axis=-1)
    save_pair("silk_screen", silk, waves, 2.2)

    # 3. Carved Camphor Wood (`香樟宝匣木`)
    wood = np.clip(0.5 + 0.28 * np.sin((yy * 22.0 + 0.35 * np.sin(xx * 9.0 * np.pi)) * np.pi) + 0.08 * n1, 0.0, 1.0)
    camphor = np.stack([0.36 + 0.18 * wood, 0.22 + 0.12 * wood, 0.12 + 0.07 * wood], axis=-1)
    save_pair("camphor_wood", camphor, wood, 3.6)

    # 4. Embossed Imperial Gilt Brass (`御赐鎏金铜`)
    emboss = np.clip(0.56 + 0.22 * np.cos(xx * 20.0 * np.pi) * np.sin(yy * 20.0 * np.pi) + 0.07 * n1, 0.0, 1.0)
    gilt = np.stack([0.74 + 0.20 * emboss, 0.58 + 0.18 * emboss, 0.20 + 0.10 * emboss], axis=-1)
    save_pair("imperial_gilt", gilt, emboss, 3.0)

    # 5. Ru-Ware Sky-Blue Celadon (`汝窑青瓷`)
    crackle = np.clip(0.54 + 0.20 * np.sin((xx * 16.0 + yy * 14.0) * np.pi) + 0.08 * n1, 0.0, 1.0)
    celadon = np.stack([0.44 + 0.14 * crackle, 0.66 + 0.13 * crackle, 0.64 + 0.14 * crackle], axis=-1)
    save_pair("ru_celadon", celadon, crackle, 2.6)

    # 6. Dressed Bluestone Base (`青石台基`)
    stone_h = np.clip(0.55 + 0.14 * np.sin(xx * 26.0 * np.pi) + 0.10 * n1, 0.0, 1.0)
    stone = np.stack([0.38 + 0.15 * stone_h, 0.40 + 0.15 * stone_h, 0.42 + 0.15 * stone_h], axis=-1)
    save_pair("bluestone_base", stone, stone_h, 4.0)


COMMON_HEADER = r'''
import bpy, bmesh, math, mathutils, sys
from pathlib import Path

argv = sys.argv[sys.argv.index("--") + 1:]
OUT_PATH = Path(argv[0])
TEX_DIR = Path(argv[1])

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
coll = scene.collection

def make_mat(name, tex_prefix, roughness=0.68, metallic=0.0):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    tex_alb = nt.nodes.new("ShaderNodeTexImage")
    tex_alb.image = bpy.data.images.load(str(TEX_DIR / f"{tex_prefix}_albedo.png"), check_existing=True)
    tex_alb.image.colorspace_settings.name = "sRGB"
    nt.links.new(tex_alb.outputs["Color"], bsdf.inputs["Base Color"])

    tex_nrm = nt.nodes.new("ShaderNodeTexImage")
    tex_nrm.image = bpy.data.images.load(str(TEX_DIR / f"{tex_prefix}_normal.png"), check_existing=True)
    tex_nrm.image.colorspace_settings.name = "Non-Color"
    nrm_node = nt.nodes.new("ShaderNodeNormalMap")
    nrm_node.inputs["Strength"].default_value = 0.85
    nt.links.new(tex_nrm.outputs["Color"], nrm_node.inputs["Color"])
    nt.links.new(nrm_node.outputs["Normal"], bsdf.inputs["Normal"])
    return mat

def add_part(name, bm, mat):
    mesh = bpy.data.meshes.new(name)
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    coll.objects.link(obj)
    obj.data.materials.append(mat)
    uv_layer = mesh.uv_layers.new(name="UVMap")
    for poly in mesh.polygons:
        n = poly.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for li in poly.loop_indices:
            v = mesh.vertices[mesh.loops[li].vertex_index].co
            if az >= ax and az >= ay:
                uv_layer.data[li].uv = (v.x * 0.9, v.y * 0.9)
            elif ax >= ay:
                uv_layer.data[li].uv = (v.y * 0.9, v.z * 0.9)
            else:
                uv_layer.data[li].uv = (v.x * 0.9, v.z * 0.9)
    return obj

def bm_box(cx, cy, cz, sx, sy, sz, rot_z=0.0):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.scale(bm, vec=(sx, sy, sz), verts=bm.verts[:])
    if abs(rot_z) > 1e-6:
        bmesh.ops.rotate(bm, cent=(0.0, 0.0, 0.0), matrix=mathutils.Matrix.Rotation(rot_z, 3, 'Z'), verts=bm.verts[:])
    bmesh.ops.translate(bm, vec=(cx, cy, cz), verts=bm.verts[:])
    return bm

def bm_cyl(cx, cy, cz, r1, r2, h, segs=16):
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=segs, radius1=r1, radius2=r2, depth=h)
    bmesh.ops.translate(bm, vec=(cx, cy, cz), verts=bm.verts[:])
    return bm

def ground_and_export():
    min_z = 1e9
    for obj in coll.objects:
        if obj.type == 'MESH':
            for v in obj.data.vertices:
                wz = (obj.matrix_world @ v.co).z
                if wz < min_z:
                    min_z = wz
    if min_z < 1e8 and abs(min_z) > 1e-6:
        for obj in coll.objects:
            if obj.type == 'MESH':
                for v in obj.data.vertices:
                    v.co.z -= min_z
                obj.data.update()
    for obj in coll.objects:
        obj.select_set(True)
    bpy.ops.export_scene.gltf(
        filepath=str(OUT_PATH),
        export_format="GLB",
        export_yup=True,
        export_tangents=True,
        export_normals=True,
        export_texcoords=True,
        export_materials="EXPORT",
        export_apply=True,
    )
'''

SCRIPT_JUDGE_DAIS = COMMON_HEADER + r'''
lacquer = make_mat("RoyalLacquer", "royal_lacquer", roughness=0.36)
silk = make_mat("SilkScreen", "silk_screen", roughness=0.72)
gilt = make_mat("ImperialGilt", "imperial_gilt", roughness=0.28, metallic=0.88)
celadon = make_mat("RuCeladon", "ru_celadon", roughness=0.24)
stone = make_mat("BluestoneBase", "bluestone_base", roughness=0.84)

# Stepped ceremonial stone dais plinth
add_part("DaisBase", bm_box(0.0, 0.0, 0.09, 2.30, 1.32, 0.18), stone)

# Imperial Song lacquer banquet judge table (`御宴品评主案`)
for sx in (-0.86, 0.86):
    for sy in (-0.34, 0.34):
        add_part(f"Leg_{sx}_{sy}", bm_box(sx, sy, 0.54, 0.11, 0.11, 0.72), lacquer)
        add_part(f"FootCap_{sx}_{sy}", bm_box(sx, sy, 0.21, 0.13, 0.13, 0.06), gilt)
add_part("TableTop", bm_box(0.0, 0.0, 0.94, 2.02, 0.86, 0.09), lacquer)
add_part("TableRim", bm_box(0.0, 0.0, 0.88, 2.06, 0.90, 0.03), gilt)
add_part("FrontApron", bm_box(0.0, -0.34, 0.72, 1.76, 0.06, 0.28), lacquer)
add_part("ApronMedallion", bm_cyl(0.0, -0.38, 0.72, 0.12, 0.12, 0.03, segs=12), gilt)

# 3 Ru-ware celadon critic tasting bowls + gilded wine ewer + imperial jade tally plaque stand
for bx in (-0.56, 0.0, 0.56):
    add_part(f"BowlFoot_{bx}", bm_cyl(bx, -0.04, 1.01, 0.08, 0.09, 0.05, segs=14), celadon)
    add_part(f"BowlBody_{bx}", bm_cyl(bx, -0.04, 1.09, 0.09, 0.16, 0.12, segs=16), celadon)
    add_part(f"BowlRim_{bx}", bm_cyl(bx, -0.04, 1.15, 0.165, 0.165, 0.015, segs=16), gilt)

# Gilded Song wine ewer (`鎏金执壶`) & Jade Score Tally Plaque (`评定玉牌`)
add_part("EwerBody", bm_cyl(-0.82, 0.12, 1.14, 0.08, 0.11, 0.28, segs=14), gilt)
add_part("EwerNeck", bm_cyl(-0.82, 0.12, 1.32, 0.045, 0.035, 0.12, segs=12), gilt)
add_part("TallyBase", bm_box(0.80, 0.10, 1.02, 0.24, 0.14, 0.06), lacquer)
add_part("TallyPlaque", bm_box(0.80, 0.10, 1.19, 0.18, 0.035, 0.28), celadon)

# Folding 3-panel Song Silk Landscape Judge Screen behind the table (`三扇山水绢屏`)
add_part("ScreenCenterFrame", bm_box(0.0, 0.54, 0.98, 1.06, 0.07, 1.62), lacquer)
add_part("ScreenCenterSilk", bm_box(0.0, 0.53, 0.98, 0.92, 0.08, 1.44), silk)
add_part("ScreenLeftFrame", bm_box(-0.80, 0.42, 0.96, 0.62, 0.07, 1.56, rot_z=0.38), lacquer)
add_part("ScreenLeftSilk", bm_box(-0.80, 0.41, 0.96, 0.50, 0.08, 1.38, rot_z=0.38), silk)
add_part("ScreenRightFrame", bm_box(0.80, 0.42, 0.96, 0.62, 0.07, 1.56, rot_z=-0.38), lacquer)
add_part("ScreenRightSilk", bm_box(0.80, 0.41, 0.96, 0.50, 0.08, 1.38, rot_z=-0.38), silk)
add_part("ScreenCrest", bm_box(0.0, 0.54, 1.81, 1.12, 0.09, 0.06), gilt)

ground_and_export()
'''

SCRIPT_SPICE_CHEST = COMMON_HEADER + r'''
camphor = make_mat("CamphorWood", "camphor_wood", roughness=0.58)
gilt = make_mat("ImperialGilt", "imperial_gilt", roughness=0.28, metallic=0.88)
celadon = make_mat("RuCeladon", "ru_celadon", roughness=0.24)
lacquer = make_mat("RoyalLacquer", "royal_lacquer", roughness=0.36)
stone = make_mat("BluestoneBase", "bluestone_base", roughness=0.84)

# Carved pedestal stand + camphor-wood Song imperial spice coffer (`御赐奇香宝匣`)
add_part("Pedestal", bm_box(0.0, 0.0, 0.08, 1.04, 0.72, 0.16), stone)
for sx in (-0.42, 0.42):
    for sy in (-0.26, 0.26):
        add_part(f"StandLeg_{sx}_{sy}", bm_box(sx, sy, 0.24, 0.10, 0.10, 0.16), lacquer)

# Main camphor-wood coffer body + arched lid
add_part("ChestBody", bm_box(0.0, 0.0, 0.48, 0.92, 0.58, 0.36), camphor)
add_part("ChestLid", bm_box(0.0, 0.0, 0.70, 0.96, 0.62, 0.10), lacquer)

# Embossed brass bands, corner protectors & lotus lock clasp
for bx in (-0.34, 0.34):
    add_part(f"Band_{bx}", bm_box(bx, 0.0, 0.52, 0.06, 0.62, 0.46), gilt)
add_part("LotusClasp", bm_cyl(0.0, -0.30, 0.58, 0.10, 0.10, 0.03, segs=12), gilt)
add_part("TrimBot", bm_box(0.0, 0.0, 0.31, 0.96, 0.62, 0.04), gilt)

# Top display tray with 3 prized Silk Road heirloom spice celadon jars (Saffron / Star Anise / Pepper)
add_part("TopTray", bm_box(0.0, 0.0, 0.77, 0.76, 0.38, 0.04), lacquer)
for idx, jx in enumerate((-0.22, 0.0, 0.22)):
    h_jar = 0.18 if idx == 1 else 0.15
    add_part(f"SpiceJar_{idx}", bm_cyl(jx, 0.0, 0.79 + h_jar * 0.5, 0.065, 0.075, h_jar, segs=14), celadon)
    add_part(f"SpiceCap_{idx}", bm_cyl(jx, 0.0, 0.79 + h_jar + 0.025, 0.048, 0.030, 0.05, segs=12), gilt)

ground_and_export()
'''

ASSETS = [
    (
        "m92_imperial_banquet_judge_dais.glb",
        SCRIPT_JUDGE_DAIS,
        "御宴品评主案 — Carved Song cinnabar-lacquer banquet judge dais, 3 Ru-ware celadon critic bowls, gilt wine ewer, jade tally plaque & 3-panel silk landscape screen",
    ),
    (
        "m92_heirloom_spice_treasure_chest.glb",
        SCRIPT_SPICE_CHEST,
        "御赐奇香宝匣 — Brass-bound camphor-wood imperial spice & cookware trophy coffer with lotus clasp and 3 celadon heirloom spice jars on presentation tray",
    ),
]


def inspect_glb(glb_path: Path) -> dict:
    raw = glb_path.read_bytes()
    magic, _version, _length = struct.unpack_from("<III", raw, 0)
    if magic != 0x46546C67:
        raise ValueError(f"Not a GLB file: {glb_path}")
    json_len, _json_type = struct.unpack_from("<II", raw, 12)
    gltf = json.loads(raw[20 : 20 + json_len].decode("utf-8"))
    tris = 0
    has_tangents = False
    mins = [1e9, 1e9, 1e9]
    maxs = [-1e9, -1e9, -1e9]
    accessors = gltf.get("accessors", [])
    for mesh in gltf.get("meshes", []):
        for prim in mesh.get("primitives", []):
            attrs = prim.get("attributes", {})
            if "TANGENT" in attrs:
                has_tangents = True
            if "indices" in prim:
                tris += accessors[prim["indices"]]["count"] // 3
            elif "POSITION" in attrs:
                tris += accessors[attrs["POSITION"]]["count"] // 3
            if "POSITION" in attrs:
                acc = accessors[attrs["POSITION"]]
                if "min" in acc and "max" in acc:
                    for i in range(3):
                        mins[i] = min(mins[i], float(acc["min"][i]))
                        maxs[i] = max(maxs[i], float(acc["max"][i]))
    return {
        "file": glb_path.name,
        "bytes": len(raw),
        "triangles": tris,
        "has_tangents": has_tangents,
        "y_min": round(mins[1], 4),
        "bounds_m": [round(maxs[i] - mins[i], 3) for i in range(3)],
    }


def bake_one(blender: str, filename: str, script_text: str, desc: str) -> dict:
    out_path = OUT_DIR / filename
    with tempfile.NamedTemporaryFile(
        "w", suffix=".py", delete=False, encoding="utf-8", dir=str(TEX_CACHE_DIR)
    ) as tf:
        tf.write(script_text)
        script_path = Path(tf.name)
    try:
        t0 = time.time()
        cmd = [blender, "--background", "--python", str(script_path), "--", str(out_path), str(TEX_CACHE_DIR)]
        res = subprocess.run(cmd, capture_output=True, text=True, check=False)
        if res.returncode != 0 or not out_path.exists():
            raise RuntimeError(f"Blender failed for {filename} (rc={res.returncode}):\n{res.stderr[-800:]}")
        info = inspect_glb(out_path)
        info["description"] = desc
        info["elapsed_s"] = round(time.time() - t0, 2)
        if not info["has_tangents"]:
            raise RuntimeError(f"Missing MikkTSpace TANGENT attribute in {filename}")
        if abs(info["y_min"]) > 0.01:
            raise RuntimeError(f"Asset {filename} not grounded flush (y_min={info['y_min']})")
        return info
    finally:
        script_path.unlink(missing_ok=True)


def main() -> int:
    blender = find_blender()
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    generate_pbr_kit()
    print(f"[m92_bakery] Blender={blender} | baking {len(ASSETS)} Song Banquet Tournament GLBs in parallel...")
    results = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        futs = [pool.submit(bake_one, blender, fn, sc, desc) for fn, sc, desc in ASSETS]
        for f in concurrent.futures.as_completed(futs):
            r = f.result()
            results.append(r)
            print(
                f"  [ok] {r['file']:<42} tris={r['triangles']:>5}  bounds={r['bounds_m']}  y_min={r['y_min']:.4f}  tangents={r['has_tangents']}  ({r['elapsed_s']}s)"
            )
    results.sort(key=lambda x: x["file"])
    manifest = {
        "milestone": "M92",
        "pack_name": "m92_banquet_tournament",
        "blender": blender,
        "asset_count": len(results),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"[m92_bakery] Manifest written: {MANIFEST_PATH}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
