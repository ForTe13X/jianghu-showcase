#!/usr/bin/env python3
"""M44 Continuous High-Fidelity Northern Song Hero 3D Asset Refinement Bakery (Blender 5.3.0).

Bakes 6 beveled, packed-PBR-textured hero GLB assets into `rust/assets/models/m44_refinement/`:
  1. `song_imperial_wok_hearth.glb`    — Blue-gray Song brick & bronze-hooded dual-wok imperial
     culinary hearth (`御膳双灶铁釜`) with glowing embers, stewing cauldron, copper ladle,
     3-tier bamboo steamer, tiled chimney flue, brass spice caddy & hanging iron skimmers.
  2. `song_viceroy_treasure_vault.glb` — Iron-and-gilt-bronze bound cinnabar lacquer Viceroy
     culinary treasure vault cabinet (`总督秘库珍器柜`) displaying a gilded dragon wok, celadon
     imperial wine amphora, jade ladle & stacked spice caskets.
  3. `song_street_archway_lantern.glb` — Carved granite plinth, fluted cinnabar standard,
     curved-eave *Yingzao Fashi* slate canopy & twin warm hexagonal oiled-silk palace lanterns
     with crimson silk tassels (`北宋翘檐宫灯柱`).
  4. `song_market_produce_cart.glb`    — Authentic *Qingming Shanghe Tu* 12-spoked iron-rimmed
     timber handcart brimming with bamboo baskets of golden Jiangnan oranges, cabbages, lotus
     roots, silver river carp & glazed soy/vinegar jugs (`清明市集菜果手推车`).
  5. `song_stone_lion_pedestal.glb`    — Sculpted Northern Song weathered granite guardian lion
     seated atop a tiered lotus-petal plinth (`石狮抱鼓石座`), with curled mane, paw on brocade
     ball (`绣球`) & mineral moss patina.
  6. `song_gilded_incense_brazier.glb` — Pierced patinated-bronze tripod *Boshan* incense
     brazier (`鎏金博山铜鼎香炉`) on an octagonal carved stone pedestal with glowing incense
     embers, twin ear-rings & mountain-peak pierced dome lid.

Run:
  E:/Tools/blender/blender-5.3.0-windows-x64/blender.exe --background --factory-startup ^
      --python tools/bake_m44_assets_blender.py
"""

from __future__ import annotations

import math
import time
from pathlib import Path

import bmesh
import bpy
import numpy as np

REPO_ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m44_refinement"
TMP_DIR = Path(r"E:\tmp\jianghu\m44_tex")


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
    rough: float = 0.48,
    metallic: float = 0.0,
    emissive: tuple[float, float, float] | None = None,
    emissive_strength: float = 0.0,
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
    return mat


def make_textured_mat(
    name: str,
    kind: str,
    rough: float = 0.52,
    metallic: float = 0.0,
    emissive_strength: float = 0.0,
) -> bpy.types.Material:
    sz = 256
    y, x = np.mgrid[0:sz, 0:sz].astype(np.float32) / float(sz)
    if kind == "song_brick":
        # Authentic Northern Song kiln-fired blue-gray brick (`青砖`) with lime mortar courses
        row = np.floor(y * 12.0)
        off = (row % 2.0) * 0.5
        bx = (x * 6.0 + off) % 1.0
        by = (y * 12.0) % 1.0
        mortar = ((bx < 0.055) | (by < 0.095)).astype(np.float32)
        var = 0.05 * np.sin(np.floor(x * 6.0 + off) * 7.3 + row * 13.1)
        grit = 0.025 * np.sin(x * 95.0) * np.cos(y * 87.0)
        r = (0.31 + var + grit) * (1.0 - mortar) + 0.58 * mortar
        g = (0.32 + var + grit) * (1.0 - mortar) + 0.56 * mortar
        b = (0.34 + var + grit) * (1.0 - mortar) + 0.52 * mortar
        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
    elif kind == "weathered_granite":
        # Carved Song gray granite with feldspar speckle & warm lichen/moss flecks
        speck = (
            0.06 * np.sin(x * 82.0 + np.sin(y * 41.0) * 2.1)
            + 0.04 * np.cos(y * 114.0 - np.cos(x * 57.0) * 1.9)
            + 0.03 * np.sin((x + y) * 160.0)
        )
        moss = np.clip(
            (np.sin(x * 11.0 + 0.4) * np.cos(y * 9.5 - 0.7) - 0.45) * 2.4, 0.0, 1.0
        ) * 0.42
        r = 0.47 + speck - moss * 0.14
        g = 0.46 + speck + moss * 0.06
        b = 0.44 + speck - moss * 0.16
        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
    elif kind == "patina_bronze":
        # Archaic verdigris-patinated Northern Song sacrificial bronze (`古青铜`)
        mottle = 0.5 + 0.5 * np.sin(x * 23.0 + np.cos(y * 19.0) * 2.4) * np.cos(y * 27.0)
        verd = np.clip((mottle - 0.52) * 2.2, 0.0, 1.0)
        r = 0.28 * (1.0 - verd) + 0.22 * verd
        g = 0.23 * (1.0 - verd) + 0.46 * verd
        b = 0.14 * (1.0 - verd) + 0.36 * verd
        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
    elif kind == "hammered_iron":
        dimple = 0.045 * np.sin(x * 78.0) * np.sin(y * 78.0) + 0.025 * np.cos((x - y) * 112.0)
        v = np.clip(0.16 + dimple, 0.06, 0.32)
        arr = np.clip(np.stack([v, v * 0.98, v * 1.02], axis=-1) * 255.0, 0, 255).astype(np.uint8)
    elif kind == "song_timber":
        grain = 0.5 + 0.5 * np.sin(x * 58.0 + np.sin(y * 11.0) * 2.4)
        plank = ((x * 5.0) % 1.0 < 0.035).astype(np.float32) * 0.14
        r = 0.29 + grain * 0.12 - plank
        g = 0.18 + grain * 0.08 - plank
        b = 0.10 + grain * 0.05 - plank
        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
    elif kind == "cinnabar_lacquer":
        sheen = 0.03 * np.sin(x * 32.0 + y * 16.0)
        r = 0.52 + sheen
        g = 0.10 + sheen * 0.3
        b = 0.08 + sheen * 0.2
        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
    elif kind == "bamboo_weave":
        u = (x * 16.0) % 1.0
        v = (y * 16.0) % 1.0
        parity = ((np.floor(x * 16.0) + np.floor(y * 16.0)) % 2.0) > 0.5
        rib = np.where(parity, np.sin(u * math.pi), np.sin(v * math.pi))
        tone = 0.58 + 0.24 * rib
        arr = np.clip(
            np.stack([tone * 0.88, tone * 0.70, tone * 0.38], axis=-1) * 255.0, 0, 255
        ).astype(np.uint8)
    elif kind == "lantern_silk":
        # Warm golden-amber oiled palace lantern silk with delicate red lattice border
        frame = ((np.abs(x - 0.5) > 0.43) | (np.abs(y - 0.5) > 0.42)).astype(np.float32)
        glow = 0.86 + 0.14 * np.cos((x - 0.5) * math.pi) * np.cos((y - 0.5) * math.pi)
        r = glow * 1.0 * (1.0 - frame) + 0.62 * frame
        g = glow * 0.78 * (1.0 - frame) + 0.14 * frame
        b = glow * 0.38 * (1.0 - frame) + 0.10 * frame
        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
    else:  # slate_roof
        tile = 0.5 + 0.5 * np.sin(x * math.tau * 10.0)
        row = ((y * 14.0) % 1.0 < 0.12).astype(np.float32) * 0.08
        v = 0.22 + tile * 0.08 - row
        arr = np.clip(np.stack([v * 0.94, v * 0.98, v * 1.08], axis=-1) * 255.0, 0, 255).astype(
            np.uint8
        )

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
    if emissive_strength > 0.0:
        nt.links.new(tex.outputs["Color"], bsdf.inputs["Emission Color"])
        bsdf.inputs["Emission Strength"].default_value = emissive_strength
    return mat


def box_uvs(obj: bpy.types.Object, scale: float = 2.0) -> None:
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
    uv_scale: float = 2.2,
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
    box_uvs(obj, scale=uv_scale)
    return obj


def add_box(
    name: str,
    size: tuple[float, float, float],
    loc: tuple[float, float, float],
    mat: bpy.types.Material,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
    bevel: float = 0.0,
    uv_scale: float = 1.8,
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
    box_uvs(obj, scale=uv_scale)
    return obj


def add_sphere(
    name: str,
    radius: float,
    scale: tuple[float, float, float],
    loc: tuple[float, float, float],
    mat: bpy.types.Material,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
    segs: int = 18,
    rings: int = 12,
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
    segs: int = 18,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
) -> bpy.types.Object:
    bm = bmesh.new()
    bmesh.ops.create_cone(
        bm, cap_ends=True, cap_tris=False, segments=segs, radius1=r1, radius2=r2, depth=depth
    )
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
        export_texcoords=True,
        export_normals=True,
    )
    size_kb = out.stat().st_size / 1024.0
    print(f"  [M44 GLB] {filename:<34} -> {size_kb:6.1f} KiB ({len(bpy.data.objects)} parts)")


# ==============================================================================
# 1. `song_imperial_wok_hearth.glb` (`御膳双灶铁釜`)
# ==============================================================================
def bake_imperial_wok_hearth() -> None:
    reset_scene()
    m_brick = make_textured_mat("SongBrick", "song_brick", rough=0.84)
    m_stone = make_textured_mat("HearthStone", "weathered_granite", rough=0.76)
    m_iron = make_textured_mat("HammeredIron", "hammered_iron", rough=0.36, metallic=0.88)
    m_brass = make_pbr_mat("ImperialBrass", (0.86, 0.66, 0.24), rough=0.26, metallic=0.92)
    m_bamboo = make_textured_mat("BambooSteamer", "bamboo_weave", rough=0.74)
    m_ember = make_pbr_mat(
        "GlowingCharcoal", (0.95, 0.24, 0.05), rough=0.65, emissive=(1.0, 0.34, 0.06), emissive_strength=3.6
    )
    m_broth = make_pbr_mat("GoldenBroth", (0.82, 0.56, 0.16), rough=0.14)
    m_timber = make_textured_mat("HearthTimber", "song_timber", rough=0.68)
    m_slate = make_textured_mat("FlueSlate", "slate_roof", rough=0.66)
    m_celadon = make_pbr_mat("SpiceJarCeladon", (0.44, 0.64, 0.58), rough=0.22)

    # Stepped granite plinth & main blue-gray Song brick dual-hearth masonry body (`1.95 × 0.92 × 0.84 m`)
    add_box("Plinth", (2.06, 1.04, 0.10), (0.0, 0.0, 0.05), m_stone, bevel=0.015)
    add_box("BrickBody", (1.92, 0.90, 0.74), (0.0, 0.0, 0.47), m_brick, bevel=0.018)
    add_box("StoneCounterSlab", (1.98, 0.96, 0.07), (0.0, 0.0, 0.865), m_stone, bevel=0.015)

    # Twin recessed firebox arches with glowing charcoal embers & iron grates along front (+Y)
    for fx in (-0.48, 0.48):
        add_box(f"FireboxFrame_{fx:.2f}", (0.44, 0.10, 0.36), (fx, 0.43, 0.34), m_iron, bevel=0.01)
        add_box(f"EmberBed_{fx:.2f}", (0.34, 0.12, 0.18), (fx, 0.41, 0.26), m_ember, bevel=0.02)
        for bi in range(-2, 3):
            add_cyl(f"Grate_{fx:.2f}_{bi}", 0.012, 0.012, 0.30, (fx + bi * 0.065, 0.47, 0.33), m_iron, segs=8)

    # Left wok: large hammered cast-iron cauldron filled with gleaming golden Song soup + copper ladle
    wok_prof = [(0.16, 0.0), (0.28, 0.05), (0.36, 0.14), (0.38, 0.21), (0.35, 0.21), (0.26, 0.08), (0.14, 0.03)]
    make_lathe("LeftImperialWok", wok_prof, 28, m_iron, loc=(-0.48, 0.0, 0.88))
    add_cyl("GoldenStewSurface", 0.33, 0.33, 0.02, (-0.48, 0.0, 1.03), m_broth, segs=24)
    # Twin brass ring handles on wok
    for sx in (-0.86, -0.10):
        add_cyl(f"WokEar_{sx:.2f}", 0.045, 0.045, 0.025, (sx, 0.0, 1.07), m_brass, segs=12, rot=(0.0, math.pi * 0.5, 0.0))
    # Copper ladle resting diagonally across left wok
    add_cyl("LadleShaft", 0.012, 0.014, 0.52, (-0.30, 0.04, 1.18), m_brass, segs=10, rot=(0.0, -0.82, 0.22))
    add_sphere("LadleCup", 0.065, (1.0, 1.0, 0.55), (-0.50, 0.0, 1.04), m_brass, segs=14, rings=10)

    # Right wok: cast-iron base topped by 3-tier woven bamboo Song dumpling steamers (`多层竹笼`)
    make_lathe("RightWok", wok_prof, 28, m_iron, loc=(0.48, 0.0, 0.88))
    for ti in range(3):
        add_cyl(f"SteamerTier_{ti}", 0.27, 0.27, 0.12, (0.48, 0.0, 1.06 + ti * 0.122), m_bamboo, segs=24)
        add_cyl(f"SteamerBand_{ti}", 0.276, 0.276, 0.016, (0.48, 0.0, 1.06 + ti * 0.122), m_timber, segs=24)
    make_lathe(
        "SteamerDomedLid",
        [(0.275, 0.0), (0.25, 0.05), (0.14, 0.11), (0.02, 0.13)],
        24,
        m_bamboo,
        loc=(0.48, 0.0, 1.36),
    )

    # Rear Song brick chimney backsplash + cantilevered slate smoke hood + spice shelf & utensils
    add_box("ChimneyBack", (1.88, 0.28, 1.48), (0.0, -0.34, 1.62), m_brick, bevel=0.018)
    add_box("ChimneyFlue", (0.58, 0.36, 0.65), (0.0, -0.32, 2.55), m_brick, bevel=0.015)
    add_box("SmokeHood", (1.96, 0.72, 0.18), (0.0, -0.10, 2.15), m_slate, rot=(0.24, 0.0, 0.0), bevel=0.015)
    add_box("HoodBrassTrim", (1.98, 0.05, 0.06), (0.0, 0.24, 2.08), m_brass, bevel=0.008)
    # Spice shelf with 4 glazed celadon & brass seasoning jars
    add_box("SpiceShelf", (1.60, 0.22, 0.04), (0.0, -0.15, 1.44), m_timber, bevel=0.006)
    for idx, jx in enumerate([-0.64, -0.24, 0.22, 0.62]):
        jprof = [(0.045, 0.0), (0.072, 0.07), (0.068, 0.15), (0.042, 0.19), (0.048, 0.21)]
        make_lathe(f"SpiceJar_{idx}", jprof, 16, m_celadon if idx % 2 == 0 else m_brass, loc=(jx, -0.15, 1.46))

    export_glb("song_imperial_wok_hearth.glb")


# ==============================================================================
# 2. `song_viceroy_treasure_vault.glb` (`总督秘库珍器柜`)
# ==============================================================================
def bake_viceroy_treasure_vault() -> None:
    reset_scene()
    m_lacquer = make_textured_mat("VaultCinnabar", "cinnabar_lacquer", rough=0.22)
    m_ebony = make_pbr_mat("VaultEbony", (0.08, 0.06, 0.05), rough=0.28)
    m_gold = make_pbr_mat("ChasedGoldBronze", (0.90, 0.70, 0.26), rough=0.22, metallic=0.92)
    m_iron = make_textured_mat("VaultIronBands", "hammered_iron", rough=0.38, metallic=0.86)
    m_celadon = make_pbr_mat("ImperialCeladon", (0.42, 0.68, 0.62), rough=0.16)
    m_jade = make_pbr_mat("KhotanJade", (0.28, 0.72, 0.56), rough=0.18)

    # Carved pedestal feet + lower iron-bound strongbox cabinet (`1.56 × 0.66 × 1.88 m`)
    for lx in (-0.68, 0.68):
        for ly in (-0.25, 0.25):
            add_box(f"Foot_{lx:.2f}_{ly:.2f}", (0.14, 0.14, 0.14), (lx, ly, 0.07), m_ebony, bevel=0.015)
            add_box(f"FootBrass_{lx:.2f}_{ly:.2f}", (0.155, 0.155, 0.04), (lx, ly, 0.03), m_gold, bevel=0.006)
    add_box("LowerVaultBody", (1.52, 0.64, 0.92), (0.0, 0.0, 0.60), m_lacquer, bevel=0.016)
    # Recessed twin vault door panels + chased brass iron strapping & octagonal imperial lockplate
    for dx in (-0.36, 0.36):
        add_box(f"VaultDoor_{dx:.2f}", (0.66, 0.05, 0.76), (dx, 0.32, 0.60), m_lacquer, bevel=0.01)
        add_box(f"DoorTrim_{dx:.2f}", (0.68, 0.03, 0.04), (dx, 0.34, 0.96), m_iron)
        add_box(f"DoorTrimB_{dx:.2f}", (0.68, 0.03, 0.04), (dx, 0.34, 0.24), m_iron)
    add_cyl("OctagonLockPlate", 0.15, 0.15, 0.03, (0.0, 0.345, 0.62), m_gold, segs=8, rot=(math.pi * 0.5, 0.0, 0.0))
    for rx in (-0.07, 0.07):
        add_cyl(f"LockRing_{rx:.2f}", 0.042, 0.042, 0.018, (rx, 0.365, 0.58), m_gold, segs=16, rot=(math.pi * 0.5, 0.0, 0.0))
    # Corner gilded bronze protector brackets
    for cx in (-0.76, 0.76):
        for cz in (0.18, 1.02):
            add_box(f"Corner_{cx:.2f}_{cz:.2f}", (0.09, 0.68, 0.09), (cx, 0.0, cz), m_gold, bevel=0.008)

    # Upper open Song `博古架` treasure display gallery with curved pediment cornice
    add_box("GalleryShelfBase", (1.58, 0.68, 0.06), (0.0, 0.0, 1.09), m_ebony, bevel=0.012)
    add_box("GalleryBackPanel", (1.48, 0.06, 0.80), (0.0, -0.28, 1.52), m_ebony, bevel=0.01)
    for px in (-0.72, 0.72):
        add_box(f"GalleryPillar_{px:.2f}", (0.08, 0.60, 0.82), (px, 0.0, 1.52), m_lacquer, bevel=0.01)
    add_box("GalleryCornice", (1.68, 0.76, 0.10), (0.0, 0.0, 1.96), m_ebony, bevel=0.02)
    add_box("CorniceGoldBand", (1.62, 0.72, 0.035), (0.0, 0.0, 1.90), m_gold, bevel=0.006)

    # Hero treasures inside the vault display: Gilded Dragon Wok, Imperial Celadon Amphora, Jade Ladle & Spice Caskets
    make_lathe(
        "LegendaryGoldWok",
        [(0.12, 0.0), (0.24, 0.07), (0.29, 0.16), (0.26, 0.16), (0.12, 0.04)],
        24,
        m_gold,
        loc=(-0.38, 0.02, 1.18),
        rot=(0.45, 0.0, 0.0),
    )
    make_lathe(
        "ImperialAmphora",
        [(0.07, 0.0), (0.14, 0.18), (0.16, 0.34), (0.06, 0.48), (0.085, 0.56)],
        24,
        m_celadon,
        loc=(0.06, 0.0, 1.12),
    )
    add_box("SpiceCasketBot", (0.34, 0.24, 0.14), (0.44, 0.02, 1.19), m_lacquer, bevel=0.012)
    add_box("SpiceCasketGold", (0.35, 0.25, 0.025), (0.44, 0.02, 1.24), m_gold)
    add_box("SpiceCasketTop", (0.26, 0.18, 0.11), (0.44, 0.02, 1.32), m_ebony, bevel=0.01)
    add_cyl("JadeLadle", 0.014, 0.014, 0.36, (0.06, 0.16, 1.22), m_jade, segs=10, rot=(0.0, 1.15, 0.2))

    export_glb("song_viceroy_treasure_vault.glb")


# ==============================================================================
# 3. `song_street_archway_lantern.glb` (`北宋翘檐宫灯柱`)
# ==============================================================================
def bake_street_archway_lantern() -> None:
    reset_scene()
    m_granite = make_textured_mat("LanternGranite", "weathered_granite", rough=0.80)
    m_lacquer = make_textured_mat("LanternColumn", "cinnabar_lacquer", rough=0.30)
    m_timber = make_textured_mat("LanternTimber", "song_timber", rough=0.66)
    m_slate = make_textured_mat("LanternSlate", "slate_roof", rough=0.62)
    m_gold = make_pbr_mat("LanternBrass", (0.88, 0.70, 0.26), rough=0.25, metallic=0.90)
    m_silk = make_textured_mat("OiledPalaceSilk", "lantern_silk", rough=0.38, emissive_strength=2.6)
    m_tassel = make_pbr_mat("CrimsonSilkTassel", (0.72, 0.10, 0.09), rough=0.72)

    # Carved chamfered granite drum-stone plinth (`0.0 -> 0.56 m`)
    add_box("GraniteBase", (0.66, 0.66, 0.18), (0.0, 0.0, 0.09), m_granite, bevel=0.02)
    add_cyl("GraniteDrum", 0.26, 0.21, 0.36, (0.0, 0.0, 0.36), m_granite, segs=8)
    add_cyl("BrassCollar", 0.145, 0.135, 0.06, (0.0, 0.0, 0.56), m_gold, segs=16)

    # Tall cinnabar fluted timber lamp standard (`0.56 -> 3.42 m`)
    add_cyl("LampColumn", 0.115, 0.095, 2.86, (0.0, 0.0, 1.99), m_lacquer, segs=16)
    # Crossbeam & cantilevered carved brackets (`斗拱雀替`)
    add_box("CrossBeam", (1.64, 0.12, 0.14), (0.0, 0.0, 3.12), m_timber, bevel=0.014)
    for sx in (-0.36, 0.36):
        add_box(f"Brace_{sx:.2f}", (0.48, 0.08, 0.08), (sx, 0.0, 2.88), m_timber, rot=(0.0, 0.62 if sx < 0 else -0.62, 0.0), bevel=0.01)

    # Miniature upturned Song hipped slate canopy roof crowning the post (`3.30 -> 3.88 m`)
    add_box("CanopyEave", (1.42, 0.88, 0.08), (0.0, 0.0, 3.36), m_timber, bevel=0.012)
    make_lathe(
        "CanopyRoof",
        [(0.78, 0.0), (0.58, 0.12), (0.30, 0.28), (0.06, 0.42)],
        4,
        m_slate,
        loc=(0.0, 0.0, 3.40),
        rot=(0.0, 0.0, math.pi * 0.25),
    )
    add_sphere("GoldFinial", 0.075, (1.0, 1.0, 1.35), (0.0, 0.0, 3.88), m_gold)

    # Twin suspended hexagonal warm-glowing oiled-silk Song palace lanterns (`六角宫灯`)
    for sx in (-0.66, 0.66):
        add_cyl(f"Chain_{sx:.2f}", 0.012, 0.012, 0.26, (sx, 0.0, 2.94), m_gold, segs=8)
        add_cyl(f"LanternCap_{sx:.2f}", 0.19, 0.11, 0.09, (sx, 0.0, 2.78), m_lacquer, segs=6)
        add_cyl(f"LanternGlow_{sx:.2f}", 0.155, 0.175, 0.38, (sx, 0.0, 2.55), m_silk, segs=6)
        add_cyl(f"LanternFoot_{sx:.2f}", 0.12, 0.17, 0.07, (sx, 0.0, 2.33), m_lacquer, segs=6)
        add_cyl(f"Tassel_{sx:.2f}", 0.032, 0.014, 0.22, (sx, 0.0, 2.18), m_tassel, segs=10)

    export_glb("song_street_archway_lantern.glb")


# ==============================================================================
# 4. `song_market_produce_cart.glb` (`清明市集菜果手推车`)
# ==============================================================================
def bake_market_produce_cart() -> None:
    reset_scene()
    m_timber = make_textured_mat("CartTimber", "song_timber", rough=0.72)
    m_iron = make_textured_mat("CartIron", "hammered_iron", rough=0.40, metallic=0.84)
    m_bamboo = make_textured_mat("ProduceBasket", "bamboo_weave", rough=0.76)
    m_orange = make_pbr_mat("JiangnanOrange", (0.94, 0.44, 0.06), rough=0.42)
    m_cabbage = make_pbr_mat("SongCabbage", (0.28, 0.56, 0.20), rough=0.58)
    m_lotus = make_pbr_mat("LotusRoot", (0.86, 0.77, 0.62), rough=0.52)
    m_carp = make_pbr_mat("RiverCarpSilver", (0.58, 0.66, 0.70), rough=0.24, metallic=0.35)
    m_jug = make_pbr_mat("SoyGlazeJug", (0.32, 0.16, 0.09), rough=0.22)
    m_cloth = make_pbr_mat("RedSealCloth", (0.64, 0.12, 0.10), rough=0.82)

    # Twin 12-spoked turned timber wheels with iron tires (`radius = 0.44 m`)
    for wy in (-0.54, 0.54):
        add_cyl(f"Hub_{wy:.2f}", 0.08, 0.08, 0.12, (0.0, wy, 0.44), m_timber, segs=14, rot=(math.pi * 0.5, 0.0, 0.0))
        # Outer rim & iron tire approximated cleanly via 16 beveled rim segments
        for si in range(16):
            a = (si / 16.0) * math.tau
            rx = math.cos(a) * 0.41
            rz = 0.44 + math.sin(a) * 0.41
            add_box(f"Rim_{wy:.2f}_{si}", (0.06, 0.055, 0.175), (rx, wy, rz), m_timber, rot=(0.0, -a, 0.0))
            add_box(f"Tire_{wy:.2f}_{si}", (0.018, 0.06, 0.18), (math.cos(a) * 0.442, wy, 0.44 + math.sin(a) * 0.442), m_iron, rot=(0.0, -a, 0.0))
        for sp in range(12):
            a = (sp / 12.0) * math.tau
            add_cyl(
                f"Spoke_{wy:.2f}_{sp}",
                0.016,
                0.016,
                0.38,
                (math.cos(a) * 0.21, wy, 0.44 + math.sin(a) * 0.21),
                m_timber,
                segs=8,
                rot=(0.0, math.pi * 0.5 - a, 0.0),
            )
    add_cyl("Axle", 0.042, 0.042, 1.20, (0.0, 0.0, 0.44), m_timber, segs=12, rot=(math.pi * 0.5, 0.0, 0.0))

    # Slatted mortise-and-tenon Song handcart bed, side rails, front support legs & twin rear push handles
    add_box("CartBed", (1.62, 0.94, 0.07), (0.02, 0.0, 0.54), m_timber, bevel=0.01)
    for sy in (-0.45, 0.45):
        add_box(f"SideRail_{sy:.2f}", (1.64, 0.05, 0.28), (0.02, sy, 0.70), m_timber, bevel=0.008)
        add_cyl(f"Handle_{sy:.2f}", 0.028, 0.024, 0.72, (1.16, sy * 0.85, 0.64), m_timber, segs=10, rot=(0.0, 1.38, 0.0))
        add_box(f"KickLeg_{sy:.2f}", (0.055, 0.055, 0.52), (-0.64, sy * 0.82, 0.26), m_timber, bevel=0.006)
    add_box("FrontBoard", (0.05, 0.94, 0.30), (-0.78, 0.0, 0.71), m_timber, bevel=0.008)

    # Basket 1: Woven bamboo basket brimming with golden Jiangnan oranges (`江南金桔/洞庭柑`)
    add_cyl("BasketOranges", 0.20, 0.25, 0.26, (-0.46, -0.20, 0.70), m_bamboo, segs=18)
    for ox, oy, oz in [
        (-0.54, -0.24, 0.85), (-0.42, -0.27, 0.86), (-0.36, -0.15, 0.85),
        (-0.48, -0.11, 0.86), (-0.46, -0.20, 0.93), (-0.52, -0.16, 0.91),
    ]:
        add_sphere(f"Orange_{ox:.2f}_{oy:.2f}", 0.062, (1.0, 1.0, 0.92), (ox, oy, oz), m_orange, segs=12, rings=8)

    # Basket 2: Crisp Northern Song emerald cabbages (`菘菜`)
    add_cyl("BasketCabbage", 0.20, 0.25, 0.26, (-0.46, 0.22, 0.70), m_bamboo, segs=18)
    for cx, cy, cz in [(-0.52, 0.20, 0.88), (-0.39, 0.26, 0.89), (-0.45, 0.16, 0.94)]:
        add_sphere(f"Cabbage_{cx:.2f}_{cy:.2f}", 0.095, (1.0, 1.15, 1.25), (cx, cy, cz), m_cabbage, segs=12, rings=8)

    # Basket 3: Lotus roots (`莲藕`) + silver river carp (`汴河青鲤`) on middle bamboo tray
    add_cyl("BasketFish", 0.24, 0.28, 0.18, (0.08, -0.16, 0.66), m_bamboo, segs=18)
    for fi, fy in enumerate([-0.22, -0.11]):
        add_sphere(f"Carp_{fi}", 0.14, (1.45, 0.42, 0.36), (0.08, fy, 0.78), m_carp, rot=(0.0, 0.0, 0.22 - fi * 0.35), segs=12, rings=8)
    for li, lx in enumerate([0.02, 0.12, 0.20]):
        add_cyl(f"Lotus_{li}", 0.036, 0.032, 0.26, (lx, 0.22, 0.68), m_lotus, segs=10, rot=(0.0, math.pi * 0.5, 0.4 + li * 0.3))

    # Rear glazed soy/vinegar & rice-wine earthenware jugs with red cloth seals
    for jx, jy in [(0.52, -0.22), (0.54, 0.16)]:
        make_lathe(
            f"CartJug_{jy:.2f}",
            [(0.09, 0.0), (0.15, 0.14), (0.155, 0.28), (0.08, 0.39), (0.095, 0.44)],
            18,
            m_jug,
            loc=(jx, jy, 0.57),
        )
        add_cyl(f"JugSeal_{jy:.2f}", 0.10, 0.092, 0.05, (jx, jy, 1.01), m_cloth, segs=14)

    export_glb("song_market_produce_cart.glb")


# ==============================================================================
# 5. `song_stone_lion_pedestal.glb` (`石狮抱鼓石座`)
# ==============================================================================
def bake_stone_lion_pedestal() -> None:
    reset_scene()
    m_granite = make_textured_mat("CarvedLionGranite", "weathered_granite", rough=0.78)
    m_dark_stone = make_pbr_mat("CarvedStoneTrim", (0.36, 0.36, 0.35), rough=0.84)

    # Stepped lotus-petal Northern Song stone pedestal (`0.0 -> 0.88 m`)
    add_box("PlinthBase", (0.98, 1.18, 0.18), (0.0, 0.0, 0.09), m_dark_stone, bevel=0.022)
    add_box("PlinthWaist", (0.80, 0.98, 0.46), (0.0, 0.0, 0.41), m_granite, bevel=0.022)
    add_box("PlinthCap", (0.92, 1.12, 0.16), (0.0, 0.0, 0.72), m_granite, bevel=0.024)
    # Recessed lotus relief frames on plinth sides
    for sx in (-0.405, 0.405):
        add_box(f"ReliefSide_{sx:.2f}", (0.03, 0.70, 0.28), (sx, 0.0, 0.41), m_dark_stone, bevel=0.008)

    # Seated anatomical Northern Song Guardian Stone Lion facing +Y (`0.80 -> 1.98 m`)
    add_sphere("Haunches", 0.28, (1.05, 1.20, 0.92), (0.0, -0.18, 1.04), m_granite, segs=18, rings=12)
    add_sphere("BroadChest", 0.30, (1.08, 0.98, 1.16), (0.0, 0.12, 1.32), m_granite, rot=(0.24, 0.0, 0.0), segs=18, rings=12)
    # Muscular front forelegs & sculpted paws (left paw resting on embroidered stone brocade ball `绣球`)
    for sx in (-0.18, 0.18):
        add_cyl(f"Foreleg_{sx:.2f}", 0.088, 0.105, 0.48, (sx, 0.24, 1.06), m_granite, segs=14, rot=(0.14, 0.0, 0.0))
        add_sphere(f"Paw_{sx:.2f}", 0.10, (1.0, 1.25, 0.65), (sx, 0.30, 0.85), m_granite, segs=14, rings=8)
    add_sphere("BrocadeBall", 0.135, (1.0, 1.0, 1.0), (0.18, 0.42, 0.92), m_dark_stone, segs=16, rings=12)

    # Sculpted leonine head, snout, brow ridge & 14 carved Song spiral mane curls (`螺髻鬃毛`)
    add_sphere("LionHead", 0.24, (1.05, 1.10, 1.02), (0.0, 0.22, 1.68), m_granite, segs=18, rings=12)
    add_sphere("Snout", 0.13, (1.15, 0.95, 0.82), (0.0, 0.40, 1.62), m_granite, segs=14, rings=10)
    for ex in (-0.10, 0.10):
        add_sphere(f"EyeBulb_{ex:.2f}", 0.045, (1.0, 0.8, 0.85), (ex, 0.41, 1.72), m_dark_stone, segs=10, rings=8)
        add_sphere(f"Ear_{ex:.2f}", 0.06, (0.9, 0.7, 1.1), (ex * 1.9, 0.16, 1.84), m_granite, segs=10, rings=8)
    for mi in range(14):
        a = (mi / 14.0) * math.tau
        mx = math.cos(a) * 0.245
        mz = 1.66 + math.sin(a) * 0.22
        my = 0.08 + math.cos(a * 2.0) * 0.04
        add_sphere(f"ManeCurl_{mi}", 0.072, (1.0, 0.88, 1.0), (mx, my, mz), m_granite, segs=10, rings=8)
    # Curled stone tail sweeping up the rear haunch
    for ti in range(4):
        t = ti / 3.0
        add_sphere(f"Tail_{ti}", 0.075 - t * 0.01, (1.0, 1.0, 1.0), (0.08 * t, -0.44 + t * 0.04, 0.98 + t * 0.28), m_granite, segs=10, rings=8)

    export_glb("song_stone_lion_pedestal.glb")


# ==============================================================================
# 6. `song_gilded_incense_brazier.glb` (`鎏金博山铜鼎香炉`)
# ==============================================================================
def bake_gilded_incense_brazier() -> None:
    reset_scene()
    m_granite = make_textured_mat("BrazierStone", "weathered_granite", rough=0.78)
    m_bronze = make_textured_mat("PatinatedBronze", "patina_bronze", rough=0.38, metallic=0.84)
    m_gold = make_pbr_mat("GildedCloudTrim", (0.92, 0.74, 0.28), rough=0.22, metallic=0.94)
    m_ember = make_pbr_mat(
        "IncenseEmbers", (0.98, 0.36, 0.08), rough=0.55, emissive=(1.0, 0.42, 0.10), emissive_strength=3.2
    )

    # Octagonal carved stone dais plinth (`0.0 -> 0.42 m`)
    add_cyl("OctagonBase", 0.52, 0.48, 0.16, (0.0, 0.0, 0.08), m_granite, segs=8)
    add_cyl("OctagonStem", 0.36, 0.34, 0.18, (0.0, 0.0, 0.25), m_granite, segs=8)
    add_cyl("OctagonTop", 0.46, 0.44, 0.08, (0.0, 0.0, 0.38), m_granite, segs=8)

    # Three arched bronze cabriole tripod legs (`鼎足`)
    for li in range(3):
        a = (li / 3.0) * math.tau + 0.3
        lx = math.cos(a) * 0.25
        ly = math.sin(a) * 0.25
        add_cyl(f"TripodLeg_{li}", 0.055, 0.078, 0.44, (lx, ly, 0.62), m_bronze, segs=12, rot=(math.sin(a) * 0.16, -math.cos(a) * 0.16, 0.0))
        add_sphere(f"TripodFoot_{li}", 0.068, (1.1, 1.1, 0.72), (lx * 1.12, ly * 1.12, 0.45), m_gold, segs=12, rings=8)

    # Turned patinated-bronze sacrificial cauldron (`鼎腹`) + gilded cloud-collar rim + twin upright ear-handles
    bowl_prof = [
        (0.16, 0.0), (0.32, 0.08), (0.39, 0.22), (0.38, 0.36), (0.33, 0.42), (0.37, 0.46), (0.33, 0.47)
    ]
    make_lathe("BronzeCauldron", bowl_prof, 28, m_bronze, loc=(0.0, 0.0, 0.72))
    add_cyl("GiltWaistBand", 0.398, 0.398, 0.045, (0.0, 0.0, 0.98), m_gold, segs=28)
    add_cyl("IncenseEmberBed", 0.31, 0.31, 0.03, (0.0, 0.0, 1.14), m_ember, segs=20)
    for sx in (-0.38, 0.38):
        add_box(f"EarHandle_{sx:.2f}", (0.055, 0.09, 0.26), (sx, 0.0, 1.24), m_gold, bevel=0.012)

    # Pierced Song *Boshan* mountain-peak dome lid (`博山仙峰镂空盖`) with golden lotus finial
    lid_prof = [
        (0.32, 0.0), (0.30, 0.08), (0.24, 0.20), (0.16, 0.32), (0.08, 0.42), (0.02, 0.48)
    ]
    make_lathe("BoshanDome", lid_prof, 16, m_bronze, loc=(0.0, 0.0, 1.18))
    for pi in range(6):
        a = (pi / 6.0) * math.tau
        add_cyl(
            f"MountainPeak_{pi}",
            0.055,
            0.012,
            0.18,
            (math.cos(a) * 0.16, math.sin(a) * 0.16, 1.38),
            m_gold if pi % 2 == 0 else m_bronze,
            segs=8,
        )
    add_sphere("BoshanFinial", 0.052, (1.0, 1.0, 1.35), (0.0, 0.0, 1.69), m_gold, segs=12, rings=8)

    export_glb("song_gilded_incense_brazier.glb")


def main() -> None:
    t0 = time.time()
    print("=================================================================")
    print("  M44 CONTINUOUS HIGH-FIDELITY NORTHERN SONG 3D ASSET BAKERY")
    print("=================================================================")
    bake_imperial_wok_hearth()
    bake_viceroy_treasure_vault()
    bake_street_archway_lantern()
    bake_market_produce_cart()
    bake_stone_lion_pedestal()
    bake_gilded_incense_brazier()
    print(f"ALL 6 M44 HERO PBR GLBs BAKED in {time.time() - t0:.1f}s!")


if __name__ == "__main__":
    main()
