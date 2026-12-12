#!/usr/bin/env python3
r"""
M28/M30 Headless Blender 5.3 Song Dynasty Fortress & Interior GLB Asset Bakery.

Usage:
    E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe --background --python tools/bake_song_assets_blender.py

Generates 8 sculptural, UV-mapped, beveled, multi-material PBR `.glb` props in `rust/assets/models/`:
  1. `imperial_throne.glb`     — carved dragon-arm warlord throne & stepped lacquer canopy
  2. `scroll_bookshelf.glb`    — 4-tier Song *Jingji* wooden scroll bookcase packed with scrolls
  3. `stone_stupa_brazier.glb` — octagonal granite fortress beacon pedestal & wrought-iron fire cage
  4. `siege_ballista.glb`      — Northern Song *Chuangzinu* triple-bow rampart siege ballista
  5. `alchemy_furnace.glb`     — Daoist tripod cast-bronze *Bagua* pill cauldron with lotus lid
  6. `carved_banquet_table.glb`— lacquered Song feast table laden with celadon bowls & wine ewer
  7. `guqin_stand.glb`         — slender scholar table with 7-string *Guqin* zither & incense burner
  8. `hanging_bell_stand.glb`  — mortised red-lacquer timber belfry suspending a cast-bronze bell
"""

from __future__ import annotations

import math
import os
from pathlib import Path

import bpy
from mathutils import Euler, Vector

REPO_ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models"


def clear_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)


def make_mat(
    name: str,
    color: tuple[float, float, float],
    roughness: float = 0.6,
    metallic: float = 0.0,
    emission: tuple[float, float, float] | None = None,
    emission_strength: float = 0.0,
):
    mat = bpy.data.materials.new(name=name)
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (color[0], color[1], color[2], 1.0)
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    if emission is not None and emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = (emission[0], emission[1], emission[2], 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    return mat


def add_box(
    name: str,
    loc: tuple[float, float, float],
    size: tuple[float, float, float],
    mat,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
    bevel: float = 0.015,
):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = size
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    if bevel > 0.0:
        mod = obj.modifiers.new("Bevel", "BEVEL")
        mod.width = min(bevel, min(size) * 0.22)
        mod.segments = 2
        bpy.ops.object.modifier_apply(modifier=mod.name)
    obj.data.materials.append(mat)
    return obj


def add_cyl(
    name: str,
    loc: tuple[float, float, float],
    radius: float,
    depth: float,
    mat,
    verts: int = 16,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
):
    bpy.ops.mesh.primitive_cylinder_add(vertices=verts, radius=radius, depth=depth, location=loc, rotation=rot)
    obj = bpy.context.active_object
    obj.name = name
    for poly in obj.data.polygons:
        poly.use_smooth = True
    obj.data.materials.append(mat)
    return obj


def add_cone(
    name: str,
    loc: tuple[float, float, float],
    r1: float,
    r2: float,
    depth: float,
    mat,
    verts: int = 16,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
):
    bpy.ops.mesh.primitive_cone_add(
        vertices=verts, radius1=r1, radius2=r2, depth=depth, location=loc, rotation=rot
    )
    obj = bpy.context.active_object
    obj.name = name
    for poly in obj.data.polygons:
        poly.use_smooth = True
    obj.data.materials.append(mat)
    return obj


def add_sphere(
    name: str,
    loc: tuple[float, float, float],
    scale: tuple[float, float, float],
    mat,
    segs: int = 16,
    rings: int = 10,
):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segs, ring_count=rings, radius=1.0, location=loc)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    for poly in obj.data.polygons:
        poly.use_smooth = True
    obj.data.materials.append(mat)
    return obj


def export_glb(filename: str) -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    # Generate clean cube-projected UVs on every mesh so Bevy PBR & tangents are rock solid
    for obj in list(bpy.data.objects):
        if obj.type != "MESH":
            continue
        bpy.ops.object.select_all(action="DESELECT")
        obj.select_set(True)
        bpy.context.view_layer.objects.active = obj
        if not obj.data.uv_layers:
            bpy.ops.object.mode_set(mode="EDIT")
            bpy.ops.mesh.select_all(action="SELECT")
            bpy.ops.uv.smart_project(angle_limit=1.15, island_margin=0.02)
            bpy.ops.mesh.quads_convert_to_tris(quad_method="BEAUTY", ngon_method="BEAUTY")
            bpy.ops.object.mode_set(mode="OBJECT")
        else:
            bpy.ops.object.mode_set(mode="EDIT")
            bpy.ops.mesh.select_all(action="SELECT")
            bpy.ops.mesh.quads_convert_to_tris(quad_method="BEAUTY", ngon_method="BEAUTY")
            bpy.ops.object.mode_set(mode="OBJECT")
    bpy.ops.object.select_all(action="SELECT")
    out_path = OUT_DIR / filename
    bpy.ops.export_scene.gltf(
        filepath=str(out_path),
        export_format="GLB",
        export_yup=True,
        export_normals=True,
        export_tangents=True,
        export_materials="EXPORT",
        use_selection=True,
    )
    print(f"[blender] exported {out_path.name} ({out_path.stat().st_size} B)")


def bake_imperial_throne() -> None:
    clear_scene()
    lacquer = make_mat("CinnabarLacquer", (0.34, 0.08, 0.06), roughness=0.34)
    ebony = make_mat("EbonyWood", (0.12, 0.08, 0.06), roughness=0.44)
    gold = make_mat("GildedBronze", (0.76, 0.58, 0.22), roughness=0.28, metallic=0.88)
    brocade = make_mat("ImperialBrocade", (0.64, 0.44, 0.14), roughness=0.72)
    stone = make_mat("MarbleDais", (0.62, 0.60, 0.56), roughness=0.58)

    # Two-tier marble & lacquer dais (Blender Z-up -> exported Y-up)
    add_box("DaisLower", (0, 0, 0.12), (2.20, 1.70, 0.24), stone, bevel=0.03)
    add_box("DaisUpper", (0, -0.08, 0.32), (1.72, 1.32, 0.16), ebony, bevel=0.02)
    # Seat chest & brocade cushion
    add_box("SeatBase", (0, -0.10, 0.58), (1.36, 0.94, 0.36), lacquer, bevel=0.025)
    add_box("Cushion", (0, -0.06, 0.80), (1.16, 0.78, 0.10), brocade, bevel=0.04)
    # Stepped Song carved dragon armrests
    for sx in (-0.64, 0.64):
        add_box(f"ArmBase_{sx}", (sx, -0.12, 0.96), (0.14, 0.88, 0.36), lacquer, bevel=0.02)
        add_cyl(f"ArmScroll_{sx}", (sx, 0.32, 1.14), 0.09, 0.18, gold, rot=(0.0, math.pi * 0.5, 0.0))
        add_box(f"ArmTrim_{sx}", (sx, -0.10, 1.15), (0.16, 0.78, 0.05), gold, bevel=0.01)
    # 3-panel tall imperial dragon backrest screen
    add_box("BackCenter", (0, -0.52, 1.48), (0.86, 0.12, 1.38), lacquer, bevel=0.025)
    add_box("BackCenterPanel", (0, -0.45, 1.50), (0.68, 0.04, 1.08), gold, bevel=0.01)
    for sx, rot_z in ((-0.62, 0.24), (0.62, -0.24)):
        add_box(f"BackWing_{sx}", (sx, -0.44, 1.34), (0.48, 0.10, 1.12), lacquer, rot=(0, 0, rot_z), bevel=0.02)
        add_box(f"BackWingGold_{sx}", (sx, -0.39, 1.36), (0.34, 0.04, 0.86), ebony, rot=(0, 0, rot_z), bevel=0.01)
    # Crown dragon finial arch
    add_box("CrownBeam", (0, -0.52, 2.22), (1.14, 0.18, 0.14), gold, bevel=0.03)
    add_sphere("CrownPearl", (0, -0.52, 2.38), (0.11, 0.11, 0.14), gold)
    export_glb("imperial_throne.glb")


def bake_scroll_bookshelf() -> None:
    clear_scene()
    walnut = make_mat("SongWalnut", (0.24, 0.15, 0.09), roughness=0.52)
    parchment = make_mat("ScrollPaper", (0.76, 0.71, 0.58), roughness=0.80)
    indigo = make_mat("CodexBlue", (0.16, 0.26, 0.38), roughness=0.72)
    crimson = make_mat("CodexRed", (0.48, 0.14, 0.12), roughness=0.70)
    celadon = make_mat("CeladonVase", (0.44, 0.58, 0.52), roughness=0.26)
    brass = make_mat("BrassCorner", (0.68, 0.54, 0.24), roughness=0.34, metallic=0.82)

    # Outer frame & 4 mortised uprights
    for sx in (-0.74, 0.74):
        for sy in (-0.22, 0.22):
            add_box(f"Post_{sx}_{sy}", (sx, sy, 1.05), (0.075, 0.075, 2.10), walnut, bevel=0.01)
    add_box("BackPanel", (0, -0.23, 1.05), (1.46, 0.035, 1.98), walnut, bevel=0.005)
    add_box("CrownCornice", (0, 0.0, 2.12), (1.66, 0.56, 0.09), walnut, bevel=0.015)
    for sz in (0.16, 0.64, 1.12, 1.60):
        add_box(f"Shelf_{sz}", (0, 0.0, sz), (1.46, 0.46, 0.045), walnut, bevel=0.008)
    # Brass feet brackets
    for sx in (-0.74, 0.74):
        add_box(f"Foot_{sx}", (sx, 0.0, 0.06), (0.10, 0.50, 0.12), brass, bevel=0.01)

    # Packed parchment scrolls on shelves 1 & 2
    for row_z in (0.24, 0.72):
        for i in range(7):
            px = -0.54 + i * 0.18
            add_cyl(f"Scroll_{row_z}_{i}", (px, 0.02, row_z + 0.03), 0.036, 0.34, parchment, verts=12, rot=(math.pi * 0.5, 0, 0.06 * ((i % 3) - 1)))
            add_cyl(f"ScrollRod_{row_z}_{i}", (px, 0.02, row_z + 0.03), 0.016, 0.39, walnut, verts=10, rot=(math.pi * 0.5, 0, 0.06 * ((i % 3) - 1)))
    # Bound blue & crimson Song woodblock codex stacks on shelf 3
    for i in range(9):
        px = -0.58 + i * 0.145
        mat = indigo if i % 3 != 1 else crimson
        add_box(f"Book_{i}", (px, 0.0, 1.30), (0.09, 0.30, 0.32), mat, rot=(0, 0, 0.04 * ((i % 2) * 2 - 1)), bevel=0.008)
    # Top shelf: celadon scholar vase + scroll stack
    add_cone("VaseLower", (-0.36, 0.0, 1.72), 0.07, 0.11, 0.20, celadon, verts=16)
    add_cone("VaseNeck", (-0.36, 0.0, 1.88), 0.09, 0.055, 0.14, celadon, verts=16)
    for k in range(3):
        add_box(f"FlatTome_{k}", (0.28, 0.0, 1.66 + k * 0.055), (0.44, 0.28, 0.045), indigo if k % 2 == 0 else parchment, bevel=0.006)
    export_glb("scroll_bookshelf.glb")


def bake_stone_stupa_brazier() -> None:
    clear_scene()
    granite = make_mat("FortressGranite", (0.40, 0.39, 0.37), roughness=0.86)
    iron = make_mat("WroughtIron", (0.16, 0.16, 0.17), roughness=0.46, metallic=0.84)
    ember = make_mat("GlowingEmber", (0.88, 0.32, 0.08), roughness=0.55, emission=(1.0, 0.42, 0.10), emission_strength=4.2)

    add_cyl("OctPlinth", (0, 0, 0.14), 0.56, 0.28, granite, verts=8)
    add_cone("Shaft", (0, 0, 0.54), 0.34, 0.26, 0.56, granite, verts=8)
    add_cone("LotusBowl", (0, 0, 0.94), 0.28, 0.50, 0.26, granite, verts=8)
    add_cyl("IronRing", (0, 0, 1.12), 0.46, 0.08, iron, verts=16)
    add_cyl("IronRingTop", (0, 0, 1.44), 0.52, 0.06, iron, verts=16)
    for i in range(8):
        ang = i * (math.tau / 8.0)
        rx, ry = math.cos(ang) * 0.45, math.sin(ang) * 0.45
        add_cyl(f"CageBar_{i}", (rx, ry, 1.28), 0.025, 0.36, iron, verts=8)
    add_sphere("EmberCore", (0, 0, 1.22), (0.34, 0.34, 0.16), ember, segs=12, rings=8)
    export_glb("stone_stupa_brazier.glb")


def bake_siege_ballista() -> None:
    clear_scene()
    oak = make_mat("SiegeOak", (0.30, 0.22, 0.14), roughness=0.72)
    iron = make_mat("SiegeIron", (0.20, 0.21, 0.23), roughness=0.38, metallic=0.86)
    rope = make_mat("HempRope", (0.58, 0.50, 0.36), roughness=0.88)
    horn = make_mat("CompositeBow", (0.16, 0.12, 0.09), roughness=0.45)

    # Heavy timber carriage & axle + twin spoked iron-rimmed wheels
    add_box("ChassisL", (-0.42, 0.0, 0.48), (0.14, 1.75, 0.16), oak, bevel=0.015)
    add_box("ChassisR", (0.42, 0.0, 0.48), (0.14, 1.75, 0.16), oak, bevel=0.015)
    add_box("CrossFront", (0.0, 0.72, 0.48), (1.02, 0.18, 0.18), oak, bevel=0.015)
    add_box("CrossRear", (0.0, -0.72, 0.48), (1.02, 0.18, 0.18), oak, bevel=0.015)
    add_cyl("Axle", (0.0, 0.22, 0.38), 0.06, 1.32, iron, verts=12, rot=(0, math.pi * 0.5, 0))
    for sx in (-0.58, 0.58):
        add_cyl(f"WheelRim_{sx}", (sx, 0.22, 0.38), 0.38, 0.09, oak, verts=16, rot=(0, math.pi * 0.5, 0))
        add_cyl(f"WheelHub_{sx}", (sx, 0.22, 0.38), 0.12, 0.13, iron, verts=12, rot=(0, math.pi * 0.5, 0))
    # Pedestal & elevated Song *Chuangzinu* grooved bolt stock
    add_box("Pedestal", (0.0, 0.15, 0.78), (0.36, 0.42, 0.54), oak, bevel=0.02)
    add_box("MainStock", (0.0, 0.15, 1.16), (0.24, 2.20, 0.18), oak, rot=(-0.12, 0, 0), bevel=0.015)
    # Twin composite recurve prod arms (classic Song double-bow siege crossbow!)
    for py, span in ((0.96, 1.12), (0.58, 0.94)):
        add_box(f"BowL_{py}", (-span * 0.52, py - 0.10, 1.24), (span, 0.09, 0.11), horn, rot=(-0.12, 0, -0.26), bevel=0.015)
        add_box(f"BowR_{py}", (span * 0.52, py - 0.10, 1.24), (span, 0.09, 0.11), horn, rot=(-0.12, 0, 0.26), bevel=0.015)
    # Drawn hemp bowstring & iron siege spear-bolt
    add_cyl("StringL", (-0.52, 0.32, 1.18), 0.014, 1.28, rope, verts=8, rot=(math.pi * 0.5, -0.10, -0.78))
    add_cyl("StringR", (0.52, 0.32, 1.18), 0.014, 1.28, rope, verts=8, rot=(math.pi * 0.5, -0.10, 0.78))
    add_cyl("BoltShaft", (0.0, 0.42, 1.28), 0.026, 1.85, oak, verts=10, rot=(math.pi * 0.5 - 0.12, 0, 0))
    add_cone("BoltHead", (0.0, 1.38, 1.39), 0.068, 0.005, 0.26, iron, verts=4, rot=(-math.pi * 0.5 - 0.12, 0, 0))
    # Rear crank winch drum
    add_cyl("WinchDrum", (0.0, -0.82, 1.05), 0.09, 0.56, iron, verts=12, rot=(0, math.pi * 0.5, 0))
    export_glb("siege_ballista.glb")


def bake_alchemy_furnace() -> None:
    clear_scene()
    bronze = make_mat("AgedBronze", (0.34, 0.29, 0.20), roughness=0.42, metallic=0.80)
    verdigris = make_mat("VerdigrisBand", (0.24, 0.42, 0.36), roughness=0.58, metallic=0.40)
    gold = make_mat("DaoistGold", (0.78, 0.62, 0.26), roughness=0.30, metallic=0.88)
    fire = make_mat("ElixirGlow", (0.28, 0.88, 0.72), roughness=0.35, emission=(0.25, 0.92, 0.74), emission_strength=3.6)

    # Stone hearth ring + 3 splayed tripod bronze legs
    add_cyl("HearthBase", (0, 0, 0.08), 0.58, 0.16, make_mat("StoneRing", (0.36, 0.35, 0.33), roughness=0.84), verts=12)
    for i in range(3):
        ang = i * (math.tau / 3.0) + 0.3
        add_cyl(f"Leg_{i}", (math.cos(ang) * 0.36, math.sin(ang) * 0.36, 0.36), 0.075, 0.54, bronze, verts=12)
    # Globular bronze cauldron belly + verdigris Bagua relief collar + lotus domed lid
    add_sphere("CauldronBelly", (0, 0, 0.78), (0.48, 0.48, 0.38), bronze, segs=20, rings=12)
    add_cyl("BaguaCollar", (0, 0, 0.92), 0.49, 0.12, verdigris, verts=8)
    add_cyl("NeckLip", (0, 0, 1.12), 0.34, 0.16, bronze, verts=16)
    add_sphere("VentedLid", (0, 0, 1.24), (0.36, 0.36, 0.22), bronze, segs=18, rings=10)
    add_cone("LotusFinial", (0, 0, 1.52), 0.09, 0.02, 0.22, gold, verts=12)
    # Twin upright dragon-ear handles
    for sx in (-0.46, 0.46):
        add_box(f"EarHandle_{sx}", (sx, 0.0, 1.16), (0.07, 0.16, 0.32), gold, bevel=0.015)
    # Inner jade-qi vent glow ring beneath lid
    add_cyl("ElixirVent", (0, 0, 1.19), 0.32, 0.05, fire, verts=16)
    export_glb("alchemy_furnace.glb")


def bake_carved_banquet_table() -> None:
    clear_scene()
    lacquer = make_mat("FeastLacquer", (0.28, 0.12, 0.08), roughness=0.38)
    celadon = make_mat("SongCeladon", (0.48, 0.62, 0.56), roughness=0.22)
    porcelain = make_mat("DingWhite", (0.82, 0.80, 0.74), roughness=0.24)
    roast = make_mat("GlazedRoast", (0.56, 0.26, 0.12), roughness=0.45)
    brass = make_mat("WineEwerBronze", (0.70, 0.55, 0.24), roughness=0.28, metallic=0.86)

    # Carved Song rectangular feast table (1.65 m x 0.95 m x 0.78 m)
    add_box("TableTop", (0, 0, 0.75), (1.66, 0.96, 0.07), lacquer, bevel=0.018)
    add_box("Apron", (0, 0, 0.66), (1.50, 0.82, 0.11), lacquer, bevel=0.012)
    for sx in (-0.70, 0.70):
        for sy in (-0.36, 0.36):
            add_box(f"Leg_{sx}_{sy}", (sx, sy, 0.36), (0.09, 0.09, 0.72), lacquer, bevel=0.015)
    # Feast settings: central platter with roast dish, tall Song wine ewer, 4 celadon bowls
    add_cyl("Platter", (0.0, 0.0, 0.80), 0.24, 0.03, porcelain, verts=18)
    add_sphere("RoastDish", (0.0, 0.0, 0.85), (0.17, 0.12, 0.07), roast, segs=14, rings=8)
    add_cone("WineEwer", (0.36, -0.14, 0.90), 0.065, 0.04, 0.24, brass, verts=14)
    for bx, by in ((-0.46, -0.22), (-0.46, 0.22), (0.46, 0.22), (-0.08, 0.30)):
        add_cone(f"Bowl_{bx}_{by}", (bx, by, 0.82), 0.055, 0.09, 0.07, celadon, verts=14)
    export_glb("carved_banquet_table.glb")


def bake_guqin_stand() -> None:
    clear_scene()
    rosewood = make_mat("HuanghualiWood", (0.30, 0.16, 0.09), roughness=0.40)
    qin_body = make_mat("BlackLacquerQin", (0.10, 0.08, 0.07), roughness=0.22)
    jade = make_mat("JadeStud", (0.62, 0.82, 0.72), roughness=0.20)
    bronze = make_mat("CenserBronze", (0.46, 0.38, 0.22), roughness=0.36, metallic=0.80)

    # Slender Song scholar *Qin* desk
    add_box("DeskTop", (0, 0, 0.76), (1.38, 0.48, 0.055), rosewood, bevel=0.012)
    for sx in (-0.58, 0.58):
        add_box(f"EndPanel_{sx}", (sx, 0, 0.38), (0.06, 0.40, 0.74), rosewood, bevel=0.01)
    add_box("Stretcher", (0, 0, 0.20), (1.16, 0.06, 0.05), rosewood, bevel=0.008)
    # Sculpted tapered *Guqin* 7-string zither resting on desk
    add_box("QinHead", (-0.18, 0.0, 0.82), (0.70, 0.20, 0.05), qin_body, bevel=0.018)
    add_box("QinTail", (0.34, 0.0, 0.815), (0.44, 0.14, 0.042), qin_body, bevel=0.014)
    for k in range(5):
        add_sphere(f"Hui_{k}", (-0.36 + k * 0.17, 0.075, 0.848), (0.012, 0.012, 0.006), jade, segs=8, rings=6)
    # Companion lotus incense burner on corner
    add_cyl("Censer", (-0.56, -0.10, 0.84), 0.065, 0.10, bronze, verts=14)
    export_glb("guqin_stand.glb")


def bake_hanging_bell_stand() -> None:
    clear_scene()
    crimson = make_mat("TempleLacquer", (0.42, 0.11, 0.08), roughness=0.42)
    stone = make_mat("DrumStone", (0.44, 0.43, 0.40), roughness=0.82)
    bronze = make_mat("BellBronze", (0.34, 0.32, 0.22), roughness=0.38, metallic=0.82)
    gold = make_mat("BellTrim", (0.68, 0.54, 0.24), roughness=0.32, metallic=0.86)
    timber = make_mat("StrikerLog", (0.36, 0.25, 0.15), roughness=0.72)

    # Carved stone drum plinths + tall mortised lacquer frame + upturned crossbeam
    for sx in (-0.82, 0.82):
        add_box(f"Plinth_{sx}", (sx, 0, 0.14), (0.34, 0.72, 0.28), stone, bevel=0.025)
        add_cyl(f"Pillar_{sx}", (sx, 0, 1.38), 0.09, 2.24, crimson, verts=14)
    add_box("CrossBeam", (0, 0, 2.42), (2.16, 0.22, 0.18), crimson, bevel=0.025)
    add_box("SubBeam", (0, 0, 2.18), (1.76, 0.14, 0.11), gold, bevel=0.015)
    # Suspended flared Song bronze temple/fortress warning bell
    add_cyl("BellLoop", (0, 0, 2.02), 0.10, 0.24, gold, verts=12)
    add_cone("BellBody", (0, 0, 1.38), 0.48, 0.28, 1.06, bronze, verts=20)
    add_cyl("BellLip", (0, 0, 0.86), 0.50, 0.10, gold, verts=20)
    # Suspended horizontal wooden bell-striker ram beside the bell
    add_cyl("StrikerRam", (0.0, 0.62, 1.10), 0.075, 0.84, timber, verts=12, rot=(math.pi * 0.5, 0, 0))
    export_glb("hanging_bell_stand.glb")


def bake_stone_guardian_lion() -> None:
    """Monumental carved Song stone guardian lion (`镇宅石狮`) on stepped lotus pedestal."""
    clear_scene()
    stone = make_mat("CarvedGranite", (0.58, 0.56, 0.52), roughness=0.76)
    moss_stone = make_mat("MossyPlinth", (0.40, 0.44, 0.36), roughness=0.86)
    dark_stone = make_mat("RecessedStone", (0.34, 0.33, 0.30), roughness=0.84)

    # Stepped carved lotus plinth (0.0 -> 0.86 m)
    add_box("BasePlinth", (0, 0, 0.14), (1.18, 1.56, 0.28), moss_stone, bevel=0.03)
    add_box("WaistPlinth", (0, 0, 0.44), (0.94, 1.30, 0.34), dark_stone, bevel=0.025)
    add_box("TopPlinth", (0, 0, 0.72), (1.06, 1.42, 0.24), stone, bevel=0.03)
    # Corner lotus relief blocks
    for sx in (-0.48, 0.48):
        for sy in (-0.64, 0.64):
            add_box(f"LotusCorner_{sx}_{sy}", (sx, sy, 0.74), (0.14, 0.14, 0.18), stone, bevel=0.02)

    # Seated lion hindquarters, broad arched chest & muscular haunches
    add_sphere("Haunch", (0, -0.26, 1.18), (0.36, 0.42, 0.34), stone, segs=16, rings=12)
    add_sphere("Chest", (0, 0.14, 1.46), (0.40, 0.38, 0.38), stone, segs=16, rings=12)
    # Forelegs & carved stone paws (right paw resting atop embroidered silk orb `绣球`)
    for sx in (-0.24, 0.24):
        add_cyl(f"Foreleg_{sx}", (sx, 0.34, 1.14), 0.115, 0.56, stone, verts=12, rot=(0.14, 0, 0))
        add_sphere(f"Paw_{sx}", (sx, 0.42, 0.90), (0.13, 0.17, 0.08), stone, segs=12, rings=8)
    add_sphere("EmbroideredBall", (0.24, 0.52, 1.00), (0.15, 0.15, 0.15), dark_stone, segs=14, rings=10)
    # Curled sweeping flame tail climbing the back
    for i in range(4):
        tz = 1.04 + i * 0.17
        ty = -0.58 - math.sin(i * 0.7) * 0.08
        add_sphere(f"Tail_{i}", (0, ty, tz), (0.11, 0.12, 0.13), stone, segs=10, rings=8)
    # Proud sculpted lion head, snout, brow ridges & coiled curly mane medallions
    add_sphere("Head", (0, 0.24, 1.92), (0.32, 0.34, 0.30), stone, segs=16, rings=12)
    add_box("Snout", (0, 0.52, 1.86), (0.28, 0.20, 0.18), stone, bevel=0.04)
    for sx in (-0.16, 0.16):
        add_sphere(f"Eye_{sx}", (sx, 0.50, 2.00), (0.065, 0.05, 0.055), dark_stone, segs=10, rings=8)
        add_sphere(f"Ear_{sx}", (sx * 1.65, 0.20, 2.12), (0.08, 0.07, 0.09), stone, segs=10, rings=8)
    # Spiral mane curls framing the collar & crown
    for k in range(10):
        ang = -math.pi * 0.85 + k * (math.pi * 1.7 / 9.0)
        mx = math.sin(ang) * 0.34
        my = 0.18 + math.cos(ang) * 0.24
        mz = 1.78 + (0.12 if abs(ang) < 1.1 else -0.04)
        add_sphere(f"Mane_{k}", (mx, my, mz), (0.105, 0.105, 0.105), stone, segs=10, rings=8)
    export_glb("stone_guardian_lion.glb")


def bake_market_parasol() -> None:
    """Multi-ribbed Northern Song oiled-paper shade parasol (`油纸华盖`) for market plazas."""
    clear_scene()
    timber = make_mat("ParasolPole", (0.28, 0.16, 0.09), roughness=0.58)
    canopy = make_mat("VermilionOilPaper", (0.42, 0.06, 0.04), roughness=0.50)
    trim = make_mat("OchreTrim", (0.62, 0.40, 0.10), roughness=0.44)
    stone = make_mat("StandStone", (0.45, 0.44, 0.41), roughness=0.80)
    brass = make_mat("FinialBrass", (0.76, 0.60, 0.24), roughness=0.28, metallic=0.88)

    add_cyl("StoneStand", (0, 0, 0.14), 0.28, 0.28, stone, verts=12)
    add_cyl("Pole", (0, 0, 1.48), 0.048, 2.76, timber, verts=12)
    # Conical oiled-paper dome + banded inner ochre ring + scalloped rim
    add_cone("CanopyUpper", (0, 0, 2.72), 1.48, 0.08, 0.56, canopy, verts=16)
    add_cone("CanopyBand", (0, 0, 2.47), 1.52, 1.38, 0.12, trim, verts=16)
    add_cyl("UnderRing", (0, 0, 2.38), 0.14, 0.08, brass, verts=12)
    # 8 wooden underside ribs radiating from hub to rim
    for k in range(8):
        ang = k * (math.tau / 8.0)
        rx = math.cos(ang) * 0.72
        ry = math.sin(ang) * 0.72
        add_box(f"Rib_{k}", (rx, ry, 2.45), (1.36, 0.032, 0.032), timber, rot=(0.0, 0.14, ang), bevel=0.005)
    add_sphere("Finial", (0, 0, 3.04), (0.09, 0.09, 0.12), brass, segs=12, rings=8)
    export_glb("market_parasol.glb")


def bake_storyteller_stage() -> None:
    """Raised Song lacquer performance dais & tea-house storyteller stage (`说书戏台`)."""
    clear_scene()
    stone = make_mat("StagePlinth", (0.44, 0.43, 0.40), roughness=0.82)
    wood = make_mat("StageDeck", (0.34, 0.21, 0.13), roughness=0.54)
    crimson = make_mat("StageLacquer", (0.48, 0.12, 0.09), roughness=0.38)
    gold = make_mat("StageGilt", (0.76, 0.60, 0.24), roughness=0.30, metallic=0.85)
    silk = make_mat("StageCurtain", (0.58, 0.13, 0.11), roughness=0.70)
    roof_mat = make_mat("StageTile", (0.20, 0.22, 0.25), roughness=0.58)
    glow = make_mat("LanternWarm", (0.98, 0.74, 0.34), roughness=0.4, emission=(1.0, 0.68, 0.25), emission_strength=3.5)

    # Raised stone-rimmed timber stage (4.2 m x 3.2 m x 0.68 m) + front access steps
    add_box("Base", (0, 0, 0.30), (4.20, 3.20, 0.60), stone, bevel=0.03)
    add_box("Deck", (0, 0, 0.64), (4.06, 3.06, 0.10), wood, bevel=0.015)
    for st in range(3):
        add_box(f"Step_{st}", (0, 1.72 + st * 0.26, 0.48 - st * 0.16), (1.36, 0.28, 0.16), stone, bevel=0.015)
    # 4 crimson corner columns + back gold-trimmed silk backdrop screen
    for sx in (-1.86, 1.86):
        for sy in (-1.36, 1.36):
            add_cyl(f"Col_{sx}_{sy}", (sx, sy, 2.18), 0.10, 3.08, crimson, verts=14)
    add_box("BackScreen", (0, -1.32, 2.02), (3.56, 0.12, 2.48), crimson, bevel=0.02)
    add_box("SilkPanel", (0, -1.24, 2.08), (3.10, 0.05, 1.98), silk, bevel=0.01)
    add_box("GoldPlaque", (0, 1.38, 3.42), (1.55, 0.10, 0.44), gold, bevel=0.02)
    # Carved side balustrades + storyteller desk & gavel
    for sx in (-1.86, 1.86):
        add_box(f"Rail_{sx}", (sx, 0.0, 1.12), (0.09, 2.66, 0.10), crimson, bevel=0.012)
    add_box("StoryDesk", (0, 0.26, 1.06), (1.12, 0.56, 0.80), crimson, bevel=0.018)
    add_box("DeskCloth", (0, 0.55, 1.04), (0.98, 0.04, 0.68), gold, bevel=0.01)
    # Curved hip roof & twin glowing front lanterns
    add_cone("StageRoof", (0, 0, 4.18), 3.35, 0.65, 1.18, roof_mat, verts=4, rot=(0, 0, math.pi * 0.25))
    add_box("RidgeBeam", (0, 0, 4.78), (1.65, 0.18, 0.18), gold, bevel=0.02)
    for sx in (-1.45, 1.45):
        add_sphere(f"Lantern_{sx}", (sx, 1.36, 3.12), (0.16, 0.16, 0.22), glow, segs=12, rings=8)
    export_glb("storyteller_stage.glb")


def bake_fruit_orchard_tree() -> None:
    """Gnarled Song peach/citrus orchard tree visibly laden with ripe pickable fruits."""
    clear_scene()
    bark = make_mat("OrchardBark", (0.28, 0.19, 0.13), roughness=0.88)
    foliage = make_mat("OrchardLeaf", (0.24, 0.44, 0.21), roughness=0.72)
    blossom = make_mat("PeachBlossomHint", (0.86, 0.58, 0.66), roughness=0.66)
    fruit = make_mat("RipePeach", (0.92, 0.42, 0.24), roughness=0.38)

    # Gnarled curving trunk + 4 spreading orchard boughs
    add_cyl("TrunkLow", (0, 0, 0.72), 0.17, 1.48, bark, verts=10, rot=(0.06, -0.05, 0))
    add_cyl("TrunkMid", (0.06, 0.05, 1.56), 0.13, 0.86, bark, verts=10, rot=(-0.10, 0.12, 0))
    boughs = [
        (0.55, 0.22, 2.02, 0.35, 0.58),
        (-0.58, 0.30, 1.98, -0.30, -0.55),
        (0.18, -0.58, 2.08, -0.52, 0.20),
        (-0.22, 0.62, 2.12, 0.50, -0.22),
    ]
    for i, (bx, by, bz, rx, ry) in enumerate(boughs):
        add_cyl(f"Bough_{i}", (bx * 0.55, by * 0.55, bz - 0.18), 0.08, 1.10, bark, verts=8, rot=(rx, ry, 0))
        add_sphere(f"Crown_{i}", (bx, by, bz + 0.42), (0.88, 0.84, 0.62), foliage, segs=12, rings=8)
    add_sphere("CrownTop", (0.02, 0.0, 2.86), (1.02, 0.96, 0.68), foliage, segs=12, rings=8)
    # Accent spring blossom tufts + 16 plump hanging ripe peaches/oranges visible from eye level!
    for k in range(6):
        ang = k * (math.tau / 6.0) + 0.25
        add_sphere(f"Blossom_{k}", (math.cos(ang) * 0.92, math.sin(ang) * 0.92, 2.55), (0.34, 0.34, 0.26), blossom, segs=8, rings=6)
    for k in range(16):
        ang = k * (math.tau / 16.0)
        rad = 0.68 + (k % 3) * 0.28
        fz = 1.78 + (k % 4) * 0.24
        add_sphere(f"Fruit_{k}", (math.cos(ang) * rad, math.sin(ang) * rad, fz), (0.115, 0.115, 0.125), fruit, segs=10, rings=8)
    export_glb("fruit_orchard_tree.glb")


def bake_amphora_barrel_cluster() -> None:
    """Lived-in Song market prop cluster: hooped barrels, ceramic amphorae, slatted crate & fruit basket."""
    clear_scene()
    oak = make_mat("OakStave", (0.34, 0.22, 0.13), roughness=0.72)
    iron = make_mat("BarrelHoop", (0.20, 0.21, 0.23), roughness=0.45, metallic=0.82)
    glaze = make_mat("AmphoraGlaze", (0.44, 0.26, 0.16), roughness=0.28)
    celadon = make_mat("CeladonJar", (0.42, 0.56, 0.50), roughness=0.26)
    wicker = make_mat("WovenBasket", (0.62, 0.48, 0.26), roughness=0.84)
    fruit = make_mat("BasketFruit", (0.88, 0.42, 0.20), roughness=0.42)

    # Tall hooped wine barrel
    add_cyl("BarrelA", (-0.42, -0.18, 0.44), 0.28, 0.88, oak, verts=14)
    for hz in (0.18, 0.44, 0.70):
        add_cyl(f"HoopA_{hz}", (-0.42, -0.18, hz), 0.292, 0.045, iron, verts=14)
    # Slatted timber cargo crate
    add_box("Crate", (0.36, -0.24, 0.30), (0.62, 0.56, 0.60), oak, rot=(0, 0, 0.22), bevel=0.015)
    # Pair of glazed ceramic Song amphorae
    add_sphere("AmphoraBody", (0.04, 0.34, 0.34), (0.22, 0.22, 0.30), glaze, segs=14, rings=10)
    add_cyl("AmphoraNeck", (0.04, 0.34, 0.66), 0.095, 0.16, glaze, verts=12)
    add_sphere("CeladonJarBody", (-0.44, 0.38, 0.24), (0.17, 0.17, 0.22), celadon, segs=12, rings=8)
    # Woven market basket overflowing with fresh fruit
    add_cone("FruitBasket", (0.48, 0.34, 0.18), 0.18, 0.26, 0.34, wicker, verts=14)
    for k in range(5):
        ang = k * (math.tau / 5.0)
        add_sphere(f"BFruit_{k}", (0.48 + math.cos(ang) * 0.11, 0.34 + math.sin(ang) * 0.11, 0.36), (0.08, 0.08, 0.08), fruit, segs=8, rings=6)
    export_glb("amphora_barrel_cluster.glb")


def bake_catenary_lantern_cluster() -> None:
    """Ribbed glowing Northern Song festival lantern with brass caps & crimson tassel."""
    clear_scene()
    paper = make_mat("LanternPaper", (0.98, 0.76, 0.40), roughness=0.45, emission=(1.0, 0.66, 0.24), emission_strength=3.6)
    lacquer = make_mat("LanternCap", (0.44, 0.10, 0.08), roughness=0.38)
    brass = make_mat("LanternBrass", (0.78, 0.62, 0.26), roughness=0.28, metallic=0.88)
    tassel = make_mat("CrimsonTassel", (0.68, 0.12, 0.10), roughness=0.72)

    add_cyl("TopRing", (0, 0, 0.28), 0.04, 0.10, brass, verts=10)
    add_cyl("TopCap", (0, 0, 0.18), 0.11, 0.05, lacquer, verts=14)
    add_sphere("Globe", (0, 0, 0.0), (0.18, 0.18, 0.21), paper, segs=14, rings=10)
    add_cyl("BotCap", (0, 0, -0.18), 0.10, 0.05, lacquer, verts=14)
    add_cone("Tassel", (0, 0, -0.34), 0.055, 0.015, 0.24, tassel, verts=10)
    export_glb("catenary_lantern_cluster.glb")


def bake_weapons() -> None:
    """Bakes 6 distinct Song martial weapon archetypes (+Z = blade/shaft axis -> +Y in Bevy)."""
    # 1. Jian Straight Sword (`青霜长剑`)
    clear_scene()
    steel = make_mat("ForgedSteel", (0.82, 0.87, 0.94), roughness=0.18, metallic=0.94)
    bronze = make_mat("SwordBronze", (0.76, 0.60, 0.26), roughness=0.28, metallic=0.88)
    wrap = make_mat("GripWrap", (0.16, 0.22, 0.30), roughness=0.78)
    tassel = make_mat("SwordTassel", (0.76, 0.14, 0.12), roughness=0.70)
    add_cyl("Grip", (0, 0, -0.04), 0.022, 0.24, wrap, verts=10)
    add_sphere("Pommel", (0, 0, -0.18), (0.038, 0.038, 0.034), bronze, segs=10, rings=8)
    add_cone("Tassel", (0, 0, -0.28), 0.028, 0.010, 0.16, tassel, verts=8)
    add_box("Guard", (0, 0, 0.09), (0.20, 0.045, 0.045), bronze, bevel=0.012)
    add_box("BladeMain", (0, 0, 0.64), (0.064, 0.018, 1.06), steel, bevel=0.006)
    add_cone("BladeTip", (0, 0, 1.26), 0.036, 0.003, 0.20, steel, verts=4, rot=(0, 0, math.pi * 0.25))
    export_glb("weapon_jian.glb")

    # 2. Dadao Heavy Sabre (`斩马大刀`)
    clear_scene()
    steel = make_mat("SabreSteel", (0.74, 0.78, 0.82), roughness=0.26, metallic=0.90)
    brass = make_mat("SabreBrass", (0.74, 0.56, 0.22), roughness=0.30, metallic=0.88)
    wrap = make_mat("RedGrip", (0.50, 0.13, 0.10), roughness=0.76)
    add_cyl("Grip", (0, 0, -0.05), 0.028, 0.32, wrap, verts=10)
    add_cyl("PommelRing", (0, 0, -0.24), 0.062, 0.022, brass, verts=14, rot=(0, math.pi * 0.5, 0))
    add_cyl("DiscGuard", (0, 0, 0.12), 0.088, 0.028, brass, verts=14)
    add_box("SabreLower", (0.015, 0, 0.58), (0.115, 0.024, 0.90), steel, bevel=0.007)
    add_box("SabreCleaver", (0.055, 0, 1.12), (0.165, 0.022, 0.38), steel, rot=(0, -0.14, 0), bevel=0.008)
    export_glb("weapon_dadao.glb")

    # 3. Qiang Long Spear (`银龙长枪`)
    clear_scene()
    ash = make_mat("WaxedAshShaft", (0.44, 0.29, 0.16), roughness=0.56)
    steel = make_mat("SpearSteel", (0.86, 0.90, 0.96), roughness=0.18, metallic=0.95)
    brass = make_mat("SpearCollar", (0.78, 0.62, 0.25), roughness=0.28, metallic=0.88)
    tuft = make_mat("CrimsonHorsehair", (0.76, 0.12, 0.10), roughness=0.74)
    add_cyl("Shaft", (0, 0, 0.44), 0.024, 2.04, ash, verts=12)
    add_cone("ButtCap", (0, 0, -0.62), 0.026, 0.008, 0.12, brass, verts=10, rot=(math.pi, 0, 0))
    add_cyl("NeckCollar", (0, 0, 1.48), 0.038, 0.12, brass, verts=12)
    add_cone("RedTuft", (0, 0, 1.38), 0.092, 0.032, 0.22, tuft, verts=12)
    add_cone("SpearHead", (0, 0, 1.72), 0.058, 0.004, 0.42, steel, verts=4, rot=(0, 0, math.pi * 0.25))
    export_glb("weapon_qiang.glb")

    # 4. Tiegon Martial Staff (`打狗盘龙棍`)
    clear_scene()
    jade_wood = make_mat("JadeBambooStaff", (0.22, 0.46, 0.30), roughness=0.38)
    gold = make_mat("DragonBand", (0.78, 0.62, 0.24), roughness=0.26, metallic=0.90)
    add_cyl("StaffCore", (0, 0, 0.48), 0.030, 2.00, jade_wood, verts=14)
    for bz in (-0.48, -0.18, 0.18, 0.56, 0.96, 1.44):
        add_cyl(f"Band_{bz}", (0, 0, bz), 0.037, 0.068, gold, verts=14)
    export_glb("weapon_tiegon.glb")

    # 5. Tieshan Folding Steel Fan (`逍遥铁扇`)
    clear_scene()
    steel = make_mat("FanSteelRib", (0.76, 0.80, 0.88), roughness=0.22, metallic=0.92)
    silk = make_mat("InkLandscapeFan", (0.86, 0.84, 0.76), roughness=0.58)
    gold = make_mat("FanRivet", (0.80, 0.64, 0.26), roughness=0.26, metallic=0.88)
    add_cyl("PivotRivet", (0, 0, 0.02), 0.028, 0.04, gold, verts=12, rot=(math.pi * 0.5, 0, 0))
    for k in range(9):
        ang = -0.92 + k * (1.84 / 8.0)
        rx = math.sin(ang) * 0.26
        rz = 0.02 + math.cos(ang) * 0.26
        add_box(f"Rib_{k}", (rx, 0, rz), (0.018, 0.012, 0.50), steel, rot=(0, ang, 0), bevel=0.002)
        if k < 8:
            ang2 = -0.92 + (k + 0.5) * (1.84 / 8.0)
            add_box(f"Leaf_{k}", (math.sin(ang2) * 0.33, 0, 0.02 + math.cos(ang2) * 0.33), (0.095, 0.008, 0.30), silk, rot=(0, ang2, 0), bevel=0.001)
    export_glb("weapon_tieshan.glb")

    # 6. Shuangbi Twin Assassin Dagger (`幽影双匕`)
    clear_scene()
    steel = make_mat("DaggerSteel", (0.58, 0.64, 0.72), roughness=0.20, metallic=0.94)
    jade = make_mat("JadeRing", (0.34, 0.74, 0.58), roughness=0.24)
    wrap = make_mat("ShadowGrip", (0.14, 0.14, 0.18), roughness=0.78)
    add_cyl("Grip", (0, 0, -0.02), 0.020, 0.18, wrap, verts=10)
    add_sphere("Pommel", (0, 0, -0.13), (0.036, 0.036, 0.028), jade, segs=10, rings=8)
    add_box("Guard", (0, 0, 0.08), (0.12, 0.036, 0.034), jade, bevel=0.008)
    add_box("DaggerBlade", (0.012, 0, 0.29), (0.056, 0.015, 0.38), steel, rot=(0, -0.08, 0), bevel=0.005)
    add_cone("DaggerTip", (0.032, 0, 0.53), 0.032, 0.003, 0.15, steel, verts=4, rot=(0, -0.12, math.pi * 0.25))
    export_glb("weapon_shuangbi.glb")


def main() -> None:
    bake_imperial_throne()
    bake_scroll_bookshelf()
    bake_stone_stupa_brazier()
    bake_siege_ballista()
    bake_alchemy_furnace()
    bake_carved_banquet_table()
    bake_guqin_stand()
    bake_hanging_bell_stand()
    bake_stone_guardian_lion()
    bake_market_parasol()
    bake_storyteller_stage()
    bake_fruit_orchard_tree()
    bake_amphora_barrel_cluster()
    bake_catenary_lantern_cluster()
    bake_weapons()
    print("[blender] All 20 Song Dynasty fortress, Fab-grade plaza & weapon GLB assets baked successfully.")


if __name__ == "__main__":
    main()
