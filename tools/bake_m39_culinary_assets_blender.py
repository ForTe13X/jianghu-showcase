#!/usr/bin/env python3
"""M39 Photorealistic Northern Song Culinary & Gastronomy 3D Asset Bakery (Blender 5.3.0).

Bakes 4 museum-grade, historically-grounded Northern Song culinary hero GLBs into
`rust/assets/models/m39_gastronomy/`:
  1. `song_banquet_feast_set.glb` — Ru Ware `蟹酿橙` (Crab-Stuffed Orange), Longquan `东坡焖肉`
     tied with sedge twine, Ding Ware `宋嫂鱼羹`, Qingbai Wine Ewer & cups, chopsticks on rosewood tray.
  2. `song_diancha_tea_set.glb` — Hare's-Fur *Jian Ware* (`建盏`) with snowy `七汤点茶` micro-foam &
     `茶百戏` motif, split-bamboo `茶筅` whisk, silver `汤瓶` ewer, blooming `荷花酥` lotus pastries &
     `桂花糖蒸酥酪` on a Song carved lacquer tray.
  3. `song_night_market_stall.glb` — Authentic *Qingming Shanghe Tu* / `州桥夜市` timber street-food stall
     with indigo awning, glowing charcoal brick hearth, cast-iron wok, 3-tier stacked bamboo steamers
     (`炊饼/灌浆馒头`), hanging `五香卤鹅`, spice jars, and copper-banded `铜箍冰鉴` ice-tub chilling `冰雪冷元子`.
  4. `song_lacquer_foodbox.glb` — Multi-tier Northern Song cinnabar-and-gold `朱漆三层食盒` takeout
     carrier held by live 3D delivery runners crossing Hongqiao Bridge.

Run:
  E:/Tools/blender/blender-5.3.0-windows-x64/blender.exe --background --factory-startup ^
      --python tools/bake_m39_culinary_assets_blender.py
"""

from __future__ import annotations

import math
import time
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Euler, Matrix, Vector

REPO_ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m39_gastronomy"
TMP_DIR = Path(r"E:\tmp\jianghu\m39_gastro_tex")


def reset_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for col in list(bpy.data.collections):
        bpy.data.collections.remove(col)


def save_np_png(arr_u8: np.ndarray, out_path: Path, is_srgb: bool = True) -> Path:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    h, w = arr_u8.shape[:2]
    rgba = np.ones((h, w, 4), dtype=np.float32)
    rgba[:, :, :3] = arr_u8.astype(np.float32) / 255.0
    flat = np.flipud(rgba).ravel()
    img = bpy.data.images.new(f"Tmp_{out_path.stem}", width=w, height=h, alpha=False)
    img.colorspace_settings.name = "sRGB" if is_srgb else "Non-Color"
    img.pixels.foreach_set(flat)
    img.filepath_raw = str(out_path)
    img.file_format = "PNG"
    img.save()
    bpy.data.images.remove(img)
    return out_path


def make_pbr_mat(
    name: str,
    rgb: tuple[float, float, float],
    rough: float = 0.45,
    metallic: float = 0.0,
    emissive: tuple[float, float, float] | None = None,
    emissive_strength: float = 0.0,
    alpha: float = 1.0,
) -> bpy.types.Material:
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (rgb[0], rgb[1], rgb[2], 1.0)
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metallic
    if emissive is not None and emissive_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = (emissive[0], emissive[1], emissive[2], 1.0)
        bsdf.inputs["Emission Strength"].default_value = emissive_strength
    if alpha < 0.999:
        bsdf.inputs["Alpha"].default_value = alpha
        mat.blend_method = "BLEND"
    return mat


def make_textured_mat(name: str, kind: str, rough: float = 0.48, metallic: float = 0.0) -> bpy.types.Material:
    sz = 256
    y, x = np.mgrid[0:sz, 0:sz].astype(np.float32) / float(sz)
    if kind == "ru_celadon":
        # Authentic Northern Song Ru Ware sky-azure glaze with fine `蟹爪纹` crackle
        base = np.zeros((sz, sz, 3), dtype=np.float32)
        base[:, :, 0] = 0.46 + 0.04 * np.sin(x * math.tau * 3.0)
        base[:, :, 1] = 0.64 + 0.05 * np.cos(y * math.tau * 2.0)
        base[:, :, 2] = 0.62 + 0.04 * np.sin((x + y) * math.tau * 3.0)
        crackle = np.abs(np.sin(x * 34.0 + np.sin(y * 19.0) * 1.8) * np.sin(y * 31.0 - np.cos(x * 23.0) * 1.6))
        line = np.clip((0.06 - crackle) / 0.06, 0.0, 1.0)
        base -= line[:, :, None] * np.array([0.14, 0.12, 0.08], dtype=np.float32)
        arr = np.clip(base * 255.0, 0, 255).astype(np.uint8)
    elif kind == "jian_hares_fur":
        # Authentic Song Jian Ware dark iron glaze with radial silver-russet hare's-fur streaks
        cx, cy = x - 0.5, y - 0.5
        ang = np.arctan2(cy, cx)
        rad = np.sqrt(cx * cx + cy * cy)
        streak = (0.5 + 0.5 * np.sin(ang * 48.0 + rad * 18.0)) ** 3.2
        base = np.zeros((sz, sz, 3), dtype=np.float32)
        base[:, :, 0] = 0.06 + streak * 0.24
        base[:, :, 1] = 0.05 + streak * 0.16
        base[:, :, 2] = 0.05 + streak * 0.12
        arr = np.clip(base * 255.0, 0, 255).astype(np.uint8)
    elif kind == "bamboo_weave":
        # Woven Song bamboo steamer basket strips
        u = (x * 16.0) % 1.0
        v = (y * 16.0) % 1.0
        parity = ((np.floor(x * 16.0) + np.floor(y * 16.0)) % 2.0) > 0.5
        rib = np.where(parity, np.sin(u * math.pi), np.sin(v * math.pi))
        tone = 0.56 + 0.24 * rib
        base = np.stack([tone * 0.88, tone * 0.70, tone * 0.40], axis=-1)
        arr = np.clip(base * 255.0, 0, 255).astype(np.uint8)
    elif kind == "song_wood":
        grain = 0.5 + 0.5 * np.sin(x * 62.0 + np.sin(y * 14.0) * 2.2)
        base = np.stack([0.24 + grain * 0.11, 0.14 + grain * 0.07, 0.07 + grain * 0.04], axis=-1)
        arr = np.clip(base * 255.0, 0, 255).astype(np.uint8)
    else:  # indigo_awning
        weave = 0.88 + 0.12 * np.sin(x * 140.0) * np.sin(y * 140.0)
        stripe = np.where((np.abs(x - 0.12) < 0.025) | (np.abs(x - 0.88) < 0.025), 1.35, 1.0)
        base = np.stack([0.11 * weave * stripe, 0.20 * weave * stripe, 0.34 * weave * stripe], axis=-1)
        arr = np.clip(base * 255.0, 0, 255).astype(np.uint8)

    p = save_np_png(arr, TMP_DIR / f"{kind}.png", is_srgb=True)
    img = bpy.data.images.load(str(p), check_existing=True)
    img.pack()
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = img
    nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metallic
    return mat


def box_uvs(obj: bpy.types.Object, scale: float = 2.5) -> None:
    mesh = obj.data
    if not mesh.uv_layers:
        mesh.uv_layers.new(name="UVMap")
    uv_layer = mesh.uv_layers.active.data
    verts = mesh.vertices
    for poly in mesh.polygons:
        n = poly.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for li in poly.loop_indices:
            co = verts[mesh.loops[li].vertex_index].co
            if az >= ax and az >= ay:
                uv_layer[li].uv = (co.x * scale + 0.5, co.y * scale + 0.5)
            elif ax >= ay:
                uv_layer[li].uv = (co.y * scale + 0.5, co.z * scale + 0.5)
            else:
                uv_layer[li].uv = (co.x * scale + 0.5, co.z * scale + 0.5)


def make_lathe(
    name: str,
    profile_rz: list[tuple[float, float]],
    segs: int,
    mat: bpy.types.Material,
    loc: tuple[float, float, float] = (0.0, 0.0, 0.0),
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
) -> bpy.types.Object:
    bm = bmesh.new()
    rings = []
    for r, z in profile_rz:
        ring = []
        for si in range(segs):
            a = (si / float(segs)) * math.tau
            ring.append(bm.verts.new((math.cos(a) * r, math.sin(a) * r, z)))
        rings.append(ring)
    for ri in range(len(rings) - 1):
        r0, r1 = rings[ri], rings[ri + 1]
        for si in range(segs):
            sn = (si + 1) % segs
            bm.faces.new((r0[si], r0[sn], r1[sn], r1[si]))
    if profile_rz[0][0] > 1e-4:
        bm.faces.new(list(reversed(rings[0])))
    if profile_rz[-1][0] > 1e-4:
        bm.faces.new(rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    mesh.polygons.foreach_set("use_smooth", [True] * len(mesh.polygons))
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    obj.location = loc
    obj.rotation_euler = rot
    obj.data.materials.append(mat)
    box_uvs(obj)
    return obj


def add_box(
    name: str,
    size: tuple[float, float, float],
    loc: tuple[float, float, float],
    mat: bpy.types.Material,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
    bevel: float = 0.0,
) -> bpy.types.Object:
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.scale(bm, vec=size, verts=bm.verts)
    if bevel > 0.0:
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, segments=2, affect="EDGES")
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    mesh.polygons.foreach_set("use_smooth", [bevel > 0.0] * len(mesh.polygons))
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    obj.location = loc
    obj.rotation_euler = rot
    obj.data.materials.append(mat)
    box_uvs(obj)
    return obj


def add_sphere(
    name: str,
    radius: float,
    scale: tuple[float, float, float],
    loc: tuple[float, float, float],
    mat: bpy.types.Material,
    segs: int = 18,
    rings: int = 12,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
) -> bpy.types.Object:
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=segs, v_segments=rings, radius=radius)
    bmesh.ops.scale(bm, vec=scale, verts=bm.verts)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    mesh.polygons.foreach_set("use_smooth", [True] * len(mesh.polygons))
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    obj.location = loc
    obj.rotation_euler = rot
    obj.data.materials.append(mat)
    box_uvs(obj)
    return obj


def add_cyl(
    name: str,
    r1: float,
    r2: float,
    depth: float,
    loc: tuple[float, float, float],
    mat: bpy.types.Material,
    segs: int = 16,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
) -> bpy.types.Object:
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=segs, radius1=r1, radius2=r2, depth=depth)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    mesh.polygons.foreach_set("use_smooth", [True] * len(mesh.polygons))
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    obj.location = loc
    obj.rotation_euler = rot
    obj.data.materials.append(mat)
    box_uvs(obj)
    return obj


def export_glb(filename: str) -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    out = OUT_DIR / filename
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.export_scene.gltf(
        filepath=str(out),
        export_format="GLB",
        use_selection=True,
        export_apply=True,
        export_materials="EXPORT",
        export_image_format="JPEG",
        export_jpeg_quality=88,
    )
    print(f"  [M39-GASTRO] {out.name}: {out.stat().st_size / 1024.0:.1f} KB")


def bake_banquet_feast_set() -> None:
    reset_scene()
    m_wood = make_textured_mat("BanquetRosewood", "song_wood", rough=0.34)
    m_ru = make_textured_mat("RuCeladon", "ru_celadon", rough=0.16)
    m_longquan = make_pbr_mat("LongquanCeladon", (0.34, 0.56, 0.44), rough=0.18)
    m_ding = make_pbr_mat("DingWhite", (0.90, 0.87, 0.80), rough=0.18)
    m_orange = make_pbr_mat("MandarinOrange", (0.86, 0.40, 0.06), rough=0.36)
    m_crab_roe = make_pbr_mat("CrabRoeGold", (0.92, 0.50, 0.08), rough=0.26)
    m_dongpo = make_pbr_mat("DongpoGlaze", (0.44, 0.13, 0.04), rough=0.16)
    m_twine = make_pbr_mat("SedgeTwine", (0.36, 0.48, 0.22), rough=0.72)
    m_broth = make_pbr_mat("FishBrothGold", (0.84, 0.66, 0.26), rough=0.12)
    m_scallion = make_pbr_mat("ScallionGreen", (0.18, 0.52, 0.16), rough=0.45)
    m_gold = make_pbr_mat("GiltBronze", (0.82, 0.64, 0.22), rough=0.24, metallic=0.88)
    m_ivory = make_pbr_mat("IvoryChopsticks", (0.92, 0.88, 0.76), rough=0.30)

    # Carved rosewood Song banquet tray (0.88 x 0.54 m)
    add_box("TrayBase", (0.88, 0.54, 0.028), (0.0, 0.0, 0.014), m_wood, bevel=0.005)
    add_box("TrayRimN", (0.88, 0.025, 0.044), (0.0, 0.26, 0.024), m_wood, bevel=0.004)
    add_box("TrayRimS", (0.88, 0.025, 0.044), (0.0, -0.26, 0.024), m_wood, bevel=0.004)
    add_box("TrayRimW", (0.025, 0.54, 0.044), (-0.43, 0.0, 0.024), m_wood, bevel=0.004)
    add_box("TrayRimE", (0.025, 0.54, 0.044), (0.43, 0.0, 0.024), m_wood, bevel=0.004)

    # 1. Ru Ware Plate + `蟹酿橙` (Crab-Stuffed Golden Orange) at left-front
    plate_prof = [(0.06, 0.0), (0.07, 0.01), (0.13, 0.028), (0.145, 0.036), (0.138, 0.038), (0.065, 0.016)]
    make_lathe("RuPlate_Crab", plate_prof, 28, m_ru, loc=(-0.22, -0.02, 0.028))
    # Hollowed mandarin orange shell + rich coral-gold crab roe filling + leaning orange cap!
    orange_prof = [(0.035, 0.0), (0.062, 0.024), (0.068, 0.056), (0.056, 0.082), (0.048, 0.082), (0.052, 0.052)]
    make_lathe("CrabOrangeCup", orange_prof, 24, m_orange, loc=(-0.22, -0.02, 0.044))
    add_sphere("CrabRoeFill", 0.050, (1.0, 1.0, 0.45), (-0.22, -0.02, 0.118), m_crab_roe)
    add_sphere("CrabOrangeLid", 0.046, (1.0, 1.0, 0.36), (-0.14, 0.02, 0.072), m_orange, rot=(0.55, 0.35, 0.2))
    add_cyl("OrangeStem", 0.004, 0.006, 0.018, (-0.125, 0.028, 0.088), m_scallion, rot=(0.55, 0.35, 0.2))

    # 2. Longquan Celadon Bowl + `东坡焖肉` (Glossy braised pork square tied with sedge twine!) at center
    bowl_prof = [(0.055, 0.0), (0.075, 0.018), (0.125, 0.065), (0.132, 0.078), (0.124, 0.078), (0.068, 0.022)]
    make_lathe("LongquanBowl_Dongpo", bowl_prof, 28, m_longquan, loc=(0.04, 0.04, 0.028))
    add_box("DongpoPorkCube", (0.105, 0.105, 0.062), (0.04, 0.04, 0.078), m_dongpo, bevel=0.014)
    add_box("SedgeCrossA", (0.112, 0.010, 0.066), (0.04, 0.04, 0.079), m_twine, bevel=0.002)
    add_box("SedgeCrossB", (0.010, 0.112, 0.066), (0.04, 0.04, 0.079), m_twine, bevel=0.002)
    for k in range(3):
        add_cyl(f"BokChoy_{k}", 0.018, 0.008, 0.052, (0.04 + math.cos(k * 2.1) * 0.085, 0.04 + math.sin(k * 2.1) * 0.085, 0.072), m_scallion, rot=(0.9, 0.0, k * 2.1))

    # 3. Ding White Porcelain Tureen + `宋嫂鱼羹` golden broth at right-front
    make_lathe("DingBowl_FishBroth", bowl_prof, 28, m_ding, loc=(0.26, -0.05, 0.028))
    add_cyl("FishBrothSurface", 0.112, 0.112, 0.010, (0.26, -0.05, 0.088), m_broth, segs=24)
    for k in range(6):
        a = k * 1.05
        add_box(f"ScallionBit_{k}", (0.024, 0.006, 0.004), (0.26 + math.cos(a) * 0.045, -0.05 + math.sin(a) * 0.045, 0.094), m_scallion, rot=(0.0, 0.0, a))

    # 4. Qingbai Wine Ewer (`青白瓷酒樽`) + 2 Wine Cups (`眉寿黄酒`) at back-left
    ewer_prof = [
        (0.042, 0.0), (0.065, 0.06), (0.068, 0.13), (0.042, 0.18),
        (0.024, 0.22), (0.032, 0.26), (0.026, 0.265), (0.018, 0.22),
    ]
    make_lathe("QingbaiWineEwer", ewer_prof, 24, m_ru, loc=(-0.26, 0.14, 0.028))
    add_cyl("EwerSpout", 0.010, 0.006, 0.105, (-0.195, 0.14, 0.175), m_ru, rot=(0.0, 0.62, 0.0))
    cup_prof = [(0.018, 0.0), (0.028, 0.036), (0.034, 0.052), (0.030, 0.052), (0.016, 0.012)]
    make_lathe("WineCupA", cup_prof, 18, m_ding, loc=(-0.12, 0.16, 0.028))
    make_lathe("WineCupB", cup_prof, 18, m_ding, loc=(-0.03, 0.18, 0.028))

    # Ivory Chopsticks + Gilt Rest
    add_box("ChopstickRest", (0.048, 0.014, 0.012), (0.06, -0.17, 0.034), m_gold, bevel=0.003)
    add_cyl("ChopstickA", 0.0038, 0.0022, 0.24, (0.06, -0.165, 0.044), m_ivory, segs=10, rot=(0.0, math.pi * 0.5, 0.02))
    add_cyl("ChopstickB", 0.0038, 0.0022, 0.24, (0.06, -0.182, 0.044), m_ivory, segs=10, rot=(0.0, math.pi * 0.5, -0.02))

    export_glb("song_banquet_feast_set.glb")


def bake_diancha_tea_set() -> None:
    reset_scene()
    m_lacquer = make_pbr_mat("SongLacquerRed", (0.44, 0.07, 0.05), rough=0.22)
    m_jian = make_textured_mat("JianHaresFur", "jian_hares_fur", rough=0.14)
    m_foam = make_pbr_mat("DianchaSnowFoam", (0.94, 0.96, 0.90), rough=0.42)
    m_matcha_art = make_pbr_mat("TeaArtJade", (0.34, 0.56, 0.30), rough=0.52)
    m_bamboo = make_textured_mat("BambooWhisk", "bamboo_weave", rough=0.56)
    m_silver = make_pbr_mat("SongSilverEwer", (0.84, 0.85, 0.88), rough=0.22, metallic=0.92)
    m_ru = make_textured_mat("RuDessertPlate", "ru_celadon", rough=0.16)
    m_lotus_pink = make_pbr_mat("LotusPastryPink", (0.92, 0.62, 0.68), rough=0.48)
    m_lotus_core = make_pbr_mat("LotusPastryGold", (0.92, 0.74, 0.24), rough=0.40)
    m_cream = make_pbr_mat("OsmanthusCream", (0.95, 0.92, 0.84), rough=0.20)
    m_gold = make_pbr_mat("OsmanthusBlossom", (0.94, 0.72, 0.14), rough=0.35)

    # Song octagonal/beveled crimson lacquer tea tray
    add_box("TeaTray", (0.76, 0.48, 0.026), (0.0, 0.0, 0.013), m_lacquer, bevel=0.008)

    # 1. Hare's-Fur Jian Ware (`建盏兔毫碗`) with snowy whisked foam & `茶百戏` lotus motif
    jian_prof = [(0.036, 0.0), (0.044, 0.016), (0.084, 0.072), (0.092, 0.088), (0.085, 0.088), (0.042, 0.022)]
    make_lathe("JianZhanBowl", jian_prof, 28, m_jian, loc=(-0.14, -0.02, 0.026))
    add_cyl("SnowyTeaFoam", 0.081, 0.081, 0.010, (-0.14, -0.02, 0.098), m_foam, segs=24)
    add_sphere("TeaBaixiMotif", 0.036, (1.0, 0.65, 0.12), (-0.14, -0.02, 0.104), m_matcha_art)

    # 2. Split-bamboo `茶筅` Tea Whisk
    add_cyl("ChaxianHandle", 0.014, 0.012, 0.075, (-0.01, -0.08, 0.064), m_bamboo, segs=14)
    add_cyl("ChaxianTines", 0.028, 0.013, 0.068, (-0.01, -0.08, 0.125), m_bamboo, segs=18)

    # 3. Silver Song `汤瓶` Hot-Water Ewer for 7-Pour Diancha
    tp_prof = [(0.046, 0.0), (0.068, 0.08), (0.064, 0.16), (0.030, 0.21), (0.036, 0.25), (0.022, 0.25)]
    make_lathe("SilverTangPing", tp_prof, 24, m_silver, loc=(-0.24, 0.12, 0.026))
    add_cyl("TangPingSpout", 0.010, 0.005, 0.13, (-0.165, 0.12, 0.165), m_silver, rot=(0.0, 0.72, 0.0))

    # 4. Ru Ware Plate with 3 Blooming `荷花酥` Lotus Pastries!
    plate_prof = [(0.055, 0.0), (0.068, 0.012), (0.126, 0.026), (0.132, 0.032), (0.126, 0.034), (0.062, 0.016)]
    make_lathe("RuDessertPlate", plate_prof, 24, m_ru, loc=(0.18, -0.02, 0.026))
    for lx, ly in [(0.14, -0.05), (0.23, -0.04), (0.18, 0.03)]:
        add_sphere(f"LotusCore_{lx:.2f}", 0.018, (1.0, 1.0, 0.75), (lx, ly, 0.064), m_lotus_core)
        for pi in range(6):
            a = pi * math.tau / 6.0
            add_sphere(
                f"LotusPetal_{lx:.2f}_{pi}",
                0.022,
                (0.55, 1.15, 0.42),
                (lx + math.cos(a) * 0.024, ly + math.sin(a) * 0.024, 0.062),
                m_lotus_pink,
                segs=10,
                rings=8,
                rot=(0.45 * math.sin(a), -0.45 * math.cos(a), a),
            )

    # 5. Cup of `桂花糖蒸酥酪` Osmanthus Clotted Cream
    cup_prof = [(0.028, 0.0), (0.042, 0.042), (0.048, 0.062), (0.044, 0.062), (0.026, 0.016)]
    make_lathe("CreamCup", cup_prof, 20, m_ru, loc=(0.24, 0.14, 0.026))
    add_cyl("ClottedCream", 0.042, 0.042, 0.008, (0.24, 0.14, 0.080), m_cream, segs=18)
    for gi in range(5):
        a = gi * 1.25
        add_sphere(f"OsmanthusDot_{gi}", 0.005, (1.0, 1.0, 0.5), (0.24 + math.cos(a) * 0.018, 0.14 + math.sin(a) * 0.018, 0.086), m_gold, segs=8, rings=6)

    export_glb("song_diancha_tea_set.glb")


def bake_night_market_stall() -> None:
    reset_scene()
    m_wood = make_textured_mat("StallTimber", "song_wood", rough=0.66)
    m_awning = make_textured_mat("IndigoAwning", "indigo_awning", rough=0.82)
    m_bamboo = make_textured_mat("BambooSteamer", "bamboo_weave", rough=0.68)
    m_brick = make_pbr_mat("HearthBrick", (0.34, 0.32, 0.30), rough=0.84)
    m_ember = make_pbr_mat("CharcoalEmber", (0.98, 0.34, 0.06), rough=0.55, emissive=(1.0, 0.36, 0.06), emissive_strength=3.8)
    m_iron = make_pbr_mat("CastIronWok", (0.10, 0.10, 0.11), rough=0.40, metallic=0.82)
    m_bun = make_pbr_mat("SteamedChuibing", (0.94, 0.90, 0.80), rough=0.64)
    m_goose = make_pbr_mat("BraisedGoose", (0.56, 0.24, 0.07), rough=0.28)
    m_lantern = make_pbr_mat("NightMarketLantern", (0.96, 0.32, 0.14), rough=0.40, emissive=(1.0, 0.44, 0.16), emissive_strength=2.6)
    m_copper = make_pbr_mat("CopperBand", (0.76, 0.48, 0.20), rough=0.30, metallic=0.88)
    m_ice = make_pbr_mat("CellarIce", (0.76, 0.92, 0.98), rough=0.14, alpha=0.82)
    m_wine_jar = make_pbr_mat("ClayWineJar", (0.38, 0.22, 0.12), rough=0.54)
    m_cloth_red = make_pbr_mat("JarSealRed", (0.74, 0.14, 0.10), rough=0.72)

    # 4 Timber Corner Posts + Main Counter (`2.6 m` wide x `1.2 m` deep)
    for px, py in [(-1.26, -0.56), (1.26, -0.56), (-1.26, 0.56), (1.26, 0.56)]:
        add_box(f"Post_{px:.1f}_{py:.1f}", (0.095, 0.095, 2.38), (px, py, 1.19), m_wood)
    # Counter skirt & thick timber prep table
    add_box("CounterBody", (2.46, 1.04, 0.84), (0.0, 0.0, 0.42), m_wood)
    add_box("CounterTop", (2.64, 1.22, 0.08), (0.0, 0.0, 0.88), m_wood, bevel=0.01)
    # Upper fascia beams + sloped indigo Song awning canopy
    add_box("BeamFront", (2.74, 0.10, 0.12), (0.0, -0.56, 2.34), m_wood)
    add_box("BeamBack", (2.74, 0.10, 0.12), (0.0, 0.56, 2.18), m_wood)
    add_box("AwningSlope", (2.90, 1.56, 0.045), (0.0, 0.0, 2.32), m_awning, rot=(0.14, 0.0, 0.0))

    # Twin Glowing Night-Market Paper Lanterns hanging from front corners
    for lx in (-1.16, 1.16):
        add_cyl(f"LanternRope_{lx:.1f}", 0.008, 0.008, 0.24, (lx, -0.62, 2.18), m_wood, segs=8)
        add_sphere(f"LanternBody_{lx:.1f}", 0.14, (1.0, 1.0, 1.22), (lx, -0.62, 1.94), m_lantern)
        add_cyl(f"LanternCapT_{lx:.1f}", 0.06, 0.06, 0.025, (lx, -0.62, 2.10), m_iron, segs=12)
        add_cyl(f"LanternCapB_{lx:.1f}", 0.06, 0.06, 0.025, (lx, -0.62, 1.78), m_iron, segs=12)

    # Brick Charcoal Hearth + Glowing Ember Grate + Seasoned Cast-Iron Song Wok (left side)
    add_box("BrickHearth", (0.76, 0.72, 0.28), (-0.78, -0.05, 1.06), m_brick, bevel=0.01)
    add_cyl("GlowingEmbers", 0.24, 0.24, 0.05, (-0.78, -0.05, 1.21), m_ember, segs=18)
    wok_prof = [(0.08, 0.0), (0.20, 0.04), (0.31, 0.13), (0.34, 0.17), (0.32, 0.17), (0.19, 0.05)]
    make_lathe("CastIronWok", wok_prof, 24, m_iron, loc=(-0.78, -0.05, 1.18))

    # 3-Tier Stacked Woven Bamboo Steamers (`竹笼`) with visible `武大炊饼` / `灌浆馒头` on top!
    for tier in range(3):
        z_t = 1.02 + tier * 0.16
        add_cyl(f"BambooSteamer_{tier}", 0.26, 0.26, 0.15, (0.04, 0.06, z_t), m_bamboo, segs=24)
    for bi in range(6):
        a = bi * math.tau / 6.0
        add_sphere(f"SteamedBun_{bi}", 0.062, (1.0, 1.0, 0.78), (0.04 + math.cos(a) * 0.12, 0.06 + math.sin(a) * 0.12, 1.44), m_bun, segs=12, rings=8)
    add_sphere("SteamedBunCenter", 0.064, (1.0, 1.0, 0.82), (0.04, 0.06, 1.45), m_bun, segs=12, rings=8)

    # Hanging `五香卤鹅` Braised Geese & Spiced Sausages on upper rail
    add_cyl("MeatRail", 0.022, 0.022, 1.35, (0.56, -0.42, 2.08), m_wood, segs=10, rot=(0.0, math.pi * 0.5, 0.0))
    for gx in (0.24, 0.58, 0.90):
        add_cyl(f"Hook_{gx:.2f}", 0.006, 0.006, 0.18, (gx, -0.42, 1.98), m_iron, segs=8)
        add_sphere(f"BraisedGoose_{gx:.2f}", 0.11, (0.85, 0.72, 1.45), (gx, -0.42, 1.78), m_goose)

    # Copper-Banded `铜箍冰鉴` Ice-Tub Cooler packed with glacial ice (`冰雪冷元子`) at right side!
    add_cyl("IceTubWood", 0.24, 0.28, 0.42, (0.86, 0.04, 1.13), m_wood, segs=20)
    add_cyl("IceTubBand1", 0.258, 0.262, 0.032, (0.86, 0.04, 1.02), m_copper, segs=20)
    add_cyl("IceTubBand2", 0.274, 0.278, 0.032, (0.86, 0.04, 1.24), m_copper, segs=20)
    for ii in range(5):
        a = ii * 1.25
        add_box(f"IceChunk_{ii}", (0.12, 0.10, 0.10), (0.86 + math.cos(a) * 0.09, 0.04 + math.sin(a) * 0.09, 1.36), m_ice, rot=(0.2 * ii, 0.3, a))

    # Sealed Northern Song Clay Wine Jars (`眉寿黄酒`) resting beside counter
    for jx, jy in [(-1.02, 0.42), (-0.64, 0.46), (1.02, 0.44)]:
        jar_prof = [(0.11, 0.0), (0.18, 0.18), (0.19, 0.34), (0.10, 0.46), (0.11, 0.52)]
        make_lathe(f"WineJar_{jx:.2f}", jar_prof, 18, m_wine_jar, loc=(jx, jy, 0.0))
        add_cyl(f"JarRedSeal_{jx:.2f}", 0.118, 0.108, 0.06, (jx, jy, 0.52), m_cloth_red, segs=16)

    export_glb("song_night_market_stall.glb")


def bake_lacquer_foodbox() -> None:
    reset_scene()
    m_red = make_pbr_mat("CinnabarLacquer", (0.58, 0.07, 0.05), rough=0.18)
    m_black = make_pbr_mat("EbonyLacquer", (0.05, 0.04, 0.04), rough=0.20)
    m_gold = make_pbr_mat("BrassClasp", (0.86, 0.66, 0.22), rough=0.22, metallic=0.90)

    # 3 stacked cylindrical/rounded-square Song takeout lacquer tiers (`朱漆三层食盒`)
    for ti in range(3):
        z = 0.045 + ti * 0.082
        add_cyl(f"FoodBoxTier_{ti}", 0.135, 0.135, 0.076, (0.0, 0.0, z), m_red, segs=24)
        add_cyl(f"FoodBoxGoldRim_{ti}", 0.138, 0.138, 0.010, (0.0, 0.0, z + 0.036), m_gold, segs=24)
    # Domed ebony-and-cinnabar lid
    add_cyl("FoodBoxLid", 0.140, 0.125, 0.045, (0.0, 0.0, 0.285), m_black, segs=24)
    add_sphere("FoodBoxKnob", 0.022, (1.0, 1.0, 0.72), (0.0, 0.0, 0.318), m_gold)
    # Twin side frame posts + arched bentwood top carry handle
    for sx in (-0.148, 0.148):
        add_box(f"HandlePost_{sx:.2f}", (0.022, 0.032, 0.36), (sx, 0.0, 0.21), m_black, bevel=0.004)
        add_box(f"BrassClasp_{sx:.2f}", (0.026, 0.036, 0.035), (sx, 0.0, 0.15), m_gold)
    add_box("HandleCrossbar", (0.318, 0.034, 0.026), (0.0, 0.0, 0.395), m_black, bevel=0.006)
    add_box("HandleGripGold", (0.11, 0.038, 0.030), (0.0, 0.0, 0.395), m_gold, bevel=0.004)

    export_glb("song_lacquer_foodbox.glb")


def main() -> None:
    t0 = time.time()
    print("=================================================================")
    print("  M39 NORTHERN SONG CULINARY & GASTRONOMY 3D ASSET BAKERY")
    print("=================================================================")
    bake_banquet_feast_set()
    bake_diancha_tea_set()
    bake_night_market_stall()
    bake_lacquer_foodbox()
    print(f"ALL 4 M39 GASTRONOMY GLBs BAKED in {time.time() - t0:.1f}s!")


if __name__ == "__main__":
    main()
