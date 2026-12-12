"""Headless Blender 5.3 bakery for M33 Epic Fab-inspired Characters, Creatures & Substance Objects.

Bakes 21 Subdivision-smoothed high-fidelity GLB assets into `rust/assets/models/` without touching
earlier M30/M32 assets:
  - 5 Hero/Boss layered armor & garment bone-socket modules (hero_shanwen_cuirass, hero_pauldron_l,
    hero_pauldron_r, hero_waist_tassets, hero_jade_crown_coiffure)
  - 6 Fab-grade anatomical creatures (song_warhorse, mountain_tiger, red_crowned_crane,
    spirit_dragon_boss, upgraded sika_deer, upgraded mountain_wolf)
  - 10 interactive substance-bearing objects (stone_well, water_cistern, oil_press_vat,
    incense_censer, herb_drying_rack, silk_loom, tea_kettle_stove, horse_hitching_post,
    jade_display_pedestal, firewood_stack)

Coordinate convention (Blender Z-up -> glTF Y-up: glTF(X, Y, Z) = Blender(X, Z, -Y)):
  - Creatures face +X (head at +X, tail at -X, hooves/paws on Z=0).
  - Hero bone-socket modules face glTF +Z (Blender -Y), local origin = socket joint.
"""
from __future__ import annotations

import math
from pathlib import Path

import bpy

REPO_ROOT = Path(__file__).resolve().parents[1]
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models"


def clear_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)


def make_mat(
    name: str,
    rgba: tuple[float, float, float],
    roughness: float = 0.65,
    metallic: float = 0.0,
    emission: tuple[float, float, float] | None = None,
    emission_strength: float = 0.0,
    coat: float = 0.0,
) -> bpy.types.Material:
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    if bsdf is not None:
        bsdf.inputs["Base Color"].default_value = (rgba[0], rgba[1], rgba[2], 1.0)
        bsdf.inputs["Roughness"].default_value = roughness
        bsdf.inputs["Metallic"].default_value = metallic
        if coat > 0.0 and "Coat Weight" in bsdf.inputs:
            bsdf.inputs["Coat Weight"].default_value = coat
        if emission is not None and emission_strength > 0.0:
            bsdf.inputs["Emission Color"].default_value = (emission[0], emission[1], emission[2], 1.0)
            bsdf.inputs["Emission Strength"].default_value = emission_strength
    return mat


def _finish(
    obj: bpy.types.Object,
    mat: bpy.types.Material,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
    bevel: float = 0.0,
    subsurf: int = 0,
) -> bpy.types.Object:
    obj.rotation_euler = rot
    if bevel > 0.0:
        mod = obj.modifiers.new(name="Bevel", type="BEVEL")
        mod.width = bevel
        mod.segments = 2
    if subsurf > 0:
        sm = obj.modifiers.new(name="Subsurf", type="SUBSURF")
        sm.levels = subsurf
        sm.render_levels = subsurf
    if obj.data.materials:
        obj.data.materials[0] = mat
    else:
        obj.data.materials.append(mat)
    for poly in obj.data.polygons:
        poly.use_smooth = True
    return obj


def add_box(
    name: str,
    loc: tuple[float, float, float],
    scale: tuple[float, float, float],
    mat: bpy.types.Material,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
    bevel: float = 0.01,
    subsurf: int = 0,
) -> bpy.types.Object:
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = scale
    return _finish(obj, mat, rot, bevel=bevel, subsurf=subsurf)


def add_cyl(
    name: str,
    loc: tuple[float, float, float],
    radius: float,
    depth: float,
    mat: bpy.types.Material,
    verts: int = 16,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
    subsurf: int = 0,
) -> bpy.types.Object:
    bpy.ops.mesh.primitive_cylinder_add(vertices=verts, radius=radius, depth=depth, location=loc)
    obj = bpy.context.active_object
    obj.name = name
    return _finish(obj, mat, rot, subsurf=subsurf)


def add_cone(
    name: str,
    loc: tuple[float, float, float],
    r1: float,
    r2: float,
    depth: float,
    mat: bpy.types.Material,
    verts: int = 16,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
    subsurf: int = 0,
) -> bpy.types.Object:
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r1, radius2=r2, depth=depth, location=loc)
    obj = bpy.context.active_object
    obj.name = name
    return _finish(obj, mat, rot, subsurf=subsurf)


def add_sphere(
    name: str,
    loc: tuple[float, float, float],
    scale: tuple[float, float, float],
    mat: bpy.types.Material,
    segs: int = 16,
    rings: int = 12,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
    subsurf: int = 0,
) -> bpy.types.Object:
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segs, ring_count=rings, radius=1.0, location=loc)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = scale
    return _finish(obj, mat, rot, subsurf=subsurf)


def add_torus(
    name: str,
    loc: tuple[float, float, float],
    major_r: float,
    minor_r: float,
    mat: bpy.types.Material,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
    major_segs: int = 20,
    minor_segs: int = 10,
) -> bpy.types.Object:
    bpy.ops.mesh.primitive_torus_add(
        major_radius=major_r,
        minor_radius=minor_r,
        major_segments=major_segs,
        minor_segments=minor_segs,
        location=loc,
    )
    obj = bpy.context.active_object
    obj.name = name
    return _finish(obj, mat, rot)


def add_limb(
    name: str,
    p0: tuple[float, float, float],
    p1: tuple[float, float, float],
    r0: float,
    r1: float,
    mat: bpy.types.Material,
    verts: int = 14,
) -> bpy.types.Object:
    """Connect two 3D points with a tapered anatomical muscle/limb segment."""
    dx, dy, dz = p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]
    dist = max(math.sqrt(dx * dx + dy * dy + dz * dz), 1e-4)
    mid = ((p0[0] + p1[0]) * 0.5, (p0[1] + p1[1]) * 0.5, (p0[2] + p1[2]) * 0.5)
    # Direction quaternion aligning +Z onto (p1 - p0)
    from mathutils import Vector

    v = Vector((dx, dy, dz)).normalized()
    quat = Vector((0.0, 0.0, 1.0)).rotation_difference(v)
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r0, radius2=r1, depth=dist, location=mid)
    obj = bpy.context.active_object
    obj.name = name
    obj.rotation_mode = "QUATERNION"
    obj.rotation_quaternion = quat
    if obj.data.materials:
        obj.data.materials[0] = mat
    else:
        obj.data.materials.append(mat)
    for poly in obj.data.polygons:
        poly.use_smooth = True
    return obj


def export_glb(filename: str) -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    for obj in list(bpy.data.objects):
        if obj.type == "MESH":
            bpy.context.view_layer.objects.active = obj
            for mod in list(obj.modifiers):
                bpy.ops.object.modifier_apply(modifier=mod.name)
    out_path = OUT_DIR / filename
    bpy.ops.export_scene.gltf(
        filepath=str(out_path),
        export_format="GLB",
        export_yup=True,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_apply=True,
    )
    print(f"[blender-m33] exported {filename} ({out_path.stat().st_size} B)")


# =============================================================================
# 1. FAB-GRADE LAYERED HERO / BOSS ARMOR & GARMENT BONE-SOCKET MODULES
#    Local bone space: glTF +Z (Blender -Y) is forward, glTF +Y (Blender +Z) is up.
# =============================================================================


def bake_hero_armor_modules() -> None:
    # 1a. Shanwenjia Lamellar Cuirass + Crossed Jiaoling Collar + Leather Baldric + Heart Mirror
    clear_scene()
    steel = make_mat("ShanwenSteel", (0.28, 0.31, 0.36), roughness=0.32, metallic=0.88)
    gold = make_mat("GildedBrassTrim", (0.78, 0.60, 0.22), roughness=0.26, metallic=0.92)
    leather = make_mat("SaddleBaldric", (0.26, 0.14, 0.08), roughness=0.58)
    crimson = make_mat("SilkTrimCord", (0.56, 0.11, 0.09), roughness=0.62)
    jade = make_mat("ImperialJade", (0.24, 0.62, 0.46), roughness=0.22, coat=0.6)

    # Sculpted curved breastplate & dorsal plate (origin = `chest` bone center)
    add_sphere("CuirassCore", (0.0, 0.0, 0.09), (0.215, 0.142, 0.215), steel, segs=18, rings=14)
    # 4 tiered horizontal lamellar lames across front/back chest
    for row in range(4):
        rz = -0.02 + row * 0.056
        rx = 0.215 + (0.012 if row == 2 else 0.0)
        add_torus(f"LameRow_{row}", (0.0, 0.0, rz), rx, 0.016, steel, rot=(0.0, 0.0, 0.0))
    # Bronze-gold engraved `护心镜` (heart-protecting mirror disc) on chest front (Blender -Y)
    add_cyl("HeartMirrorRim", (0.0, -0.142, 0.115), 0.072, 0.016, gold, verts=20, rot=(math.pi * 0.5, 0.0, 0.0))
    add_cyl("HeartMirrorCore", (0.0, -0.148, 0.115), 0.054, 0.012, jade, verts=20, rot=(math.pi * 0.5, 0.0, 0.0))
    # High folded Song crossed collar (`交领立领`) + shoulder yoke straps
    add_torus("CollarBase", (0.0, 0.0, 0.235), 0.112, 0.024, crimson, rot=(0.14, 0.0, 0.0))
    add_torus("CollarGoldRim", (0.0, 0.0, 0.245), 0.115, 0.011, gold, rot=(0.14, 0.0, 0.0))
    # Diagonal stitched leather sword-baldric strap + gleaming brass buckle
    add_torus("LeatherBaldric", (0.0, 0.0, 0.10), 0.228, 0.020, leather, rot=(0.52, 0.62, 0.0))
    add_box("BaldricBuckle", (-0.075, -0.144, 0.145), (0.052, 0.018, 0.042), gold, rot=(0.0, 0.58, 0.0), bevel=0.005)
    # Twin crimson shoulder-fastener cords (`甲带流苏`)
    for sx in (-0.125, 0.125):
        add_box(f"YokeStrap_{sx}", (sx, -0.02, 0.235), (0.058, 0.21, 0.024), leather, bevel=0.005)
        add_sphere(f"ClaspBoss_{sx}", (sx, -0.115, 0.215), (0.022, 0.016, 0.022), gold, segs=10, rings=8)
    export_glb("hero_shanwen_cuirass.glb")

    # 1b & 1c. Tiered Dragon-Ridge Lamellar Pauldrons (L & R, socketed to `upper_arm_l/r`)
    for side, fname in ((1.0, "hero_pauldron_l.glb"), (-1.0, "hero_pauldron_r.glb")):
        clear_scene()
        steel = make_mat("PauldronSteel", (0.30, 0.34, 0.40), roughness=0.28, metallic=0.90)
        gold = make_mat("PauldronGold", (0.80, 0.62, 0.24), roughness=0.24, metallic=0.92)
        crimson = make_mat("PauldronSilk", (0.58, 0.12, 0.10), roughness=0.64)
        # 3 cascading overlapping lamellar dome shells wrapping the outer deltoid
        for tier in range(3):
            tz = 0.045 - tier * 0.052
            tx = side * (0.036 + tier * 0.014)
            s = 1.0 + tier * 0.09
            add_sphere(
                f"PauldronShell_{tier}",
                (tx, 0.0, tz),
                (0.088 * s, 0.102 * s, 0.058 * s),
                steel,
                segs=16,
                rings=12,
                rot=(0.0, side * (0.34 + tier * 0.10), 0.0),
            )
            add_torus(
                f"PauldronTrim_{tier}",
                (tx, 0.0, tz - 0.018),
                0.082 * s,
                0.009,
                gold,
                rot=(0.0, side * (0.34 + tier * 0.10), 0.0),
            )
        # Sculpted bronze beast-head finial (`吞肩兽`) crowning outer shoulder peak
        add_sphere("BeastCrown", (side * 0.068, -0.015, 0.062), (0.046, 0.052, 0.044), gold, segs=12, rings=10)
        add_cyl("TasselKnot", (side * 0.098, -0.018, -0.085), 0.014, 0.11, crimson, verts=10)
        export_glb(fname)

    # 1d. Cinched War-Belt, 4 Articulated Lamellar Thigh Tassets & Jade Yupei Pendant (`pelvis`)
    clear_scene()
    steel = make_mat("TassetSteel", (0.28, 0.31, 0.36), roughness=0.32, metallic=0.88)
    gold = make_mat("BeltGold", (0.80, 0.62, 0.24), roughness=0.25, metallic=0.92)
    leather = make_mat("WarBeltLeather", (0.24, 0.13, 0.08), roughness=0.55)
    crimson = make_mat("SashCrimson", (0.60, 0.11, 0.09), roughness=0.62)
    jade = make_mat("YupeiJade", (0.28, 0.72, 0.54), roughness=0.20, coat=0.7)

    # Wide multi-layered Song officer war-belt + gilt plaque plates (`玉带銙`)
    add_torus("LeatherBelt", (0.0, 0.0, 0.05), 0.198, 0.034, leather)
    add_torus("CrimsonSash", (0.0, 0.0, 0.02), 0.202, 0.022, crimson)
    add_box("BeltClasp", (0.0, -0.212, 0.05), (0.096, 0.026, 0.068), gold, bevel=0.006)
    add_box("BeltJadeInset", (0.0, -0.222, 0.05), (0.056, 0.014, 0.042), jade, bevel=0.004)
    for k in range(8):
        ang = (k + 0.5) * (math.tau / 8.0)
        add_box(
            f"BeltPlaque_{k}",
            (math.sin(ang) * 0.212, -math.cos(ang) * 0.186, 0.05),
            (0.042, 0.014, 0.044),
            gold,
            rot=(0.0, 0.0, ang),
            bevel=0.003,
        )
    # 4 hanging articulated lamellar tasset panels (`吊腿甲`) + front brocade apron tabard
    for sx, sy, rot_x, rot_y in (
        (0.172, -0.02, 0.0, -0.18),
        (-0.172, -0.02, 0.0, 0.18),
        (0.0, -0.178, -0.14, 0.0),
        (0.0, 0.168, 0.14, 0.0),
    ):
        for lame in range(3):
            lz = -0.06 - lame * 0.088
            w = 0.16 - lame * 0.008
            add_box(
                f"Tasset_{sx}_{sy}_{lame}",
                (sx * (1.0 + lame * 0.05), sy * (1.0 + lame * 0.05), lz),
                (w if abs(sx) < 0.05 else 0.026, 0.026 if abs(sx) < 0.05 else w, 0.082),
                steel if abs(sx) > 0.05 else crimson,
                rot=(rot_x, rot_y, 0.0),
                bevel=0.005,
            )
            add_box(
                f"TassetRim_{sx}_{sy}_{lame}",
                (sx * (1.03 + lame * 0.05), sy * (1.03 + lame * 0.05), lz - 0.036),
                (w if abs(sx) < 0.05 else 0.030, 0.030 if abs(sx) < 0.05 else w, 0.012),
                gold,
                rot=(rot_x, rot_y, 0.0),
                bevel=0.002,
            )
    # Sculpted hanging Jade `玉佩` disc + crimson silk tassel at left hip
    add_cyl("YupeiDisc", (0.205, -0.095, -0.075), 0.042, 0.014, jade, verts=16, rot=(0.0, math.pi * 0.45, 0.25))
    add_cone("YupeiTassel", (0.212, -0.098, -0.185), 0.022, 0.008, 0.13, crimson, verts=10)
    export_glb("hero_waist_tassets.glb")

    # 1e. Sculpted Hair Coiffure + Golden-Jade Song `束发玉冠` Crown & Flowing Ribbons (`head`)
    clear_scene()
    hair = make_mat("SongInkHair", (0.06, 0.06, 0.07), roughness=0.42, coat=0.35)
    gold = make_mat("CrownGold", (0.82, 0.65, 0.24), roughness=0.22, metallic=0.94)
    jade = make_mat("CrownJade", (0.26, 0.72, 0.56), roughness=0.18, coat=0.7)
    silk = make_mat("CrownRibbon", (0.70, 0.14, 0.12), roughness=0.58)

    # Sculpted hair cap + side temple locks framing the face + topknot chignon
    add_sphere("HairCap", (0.0, 0.012, 0.162), (0.118, 0.124, 0.112), hair, segs=18, rings=14)
    add_sphere("HairTopknot", (0.0, 0.018, 0.278), (0.058, 0.058, 0.064), hair, segs=14, rings=12)
    for sx in (-0.105, 0.105):
        add_cone(f"TempleLock_{sx}", (sx, -0.032, 0.095), 0.024, 0.008, 0.14, hair, verts=10, rot=(0.12, sx * 1.4, 0.0))
    # Carved filigree Song golden coronet (`束发金冠`) + horizontal jade hairpin (`玉簪`)
    add_cyl("CrownRing", (0.0, 0.018, 0.275), 0.064, 0.068, gold, verts=16)
    add_torus("CrownBaseRim", (0.0, 0.018, 0.242), 0.066, 0.012, gold)
    add_sphere("CrownFrontCrest", (0.0, -0.048, 0.296), (0.032, 0.016, 0.042), jade, segs=12, rings=10)
    add_cyl("JadeHairpin", (0.0, 0.018, 0.285), 0.009, 0.23, jade, verts=10, rot=(0.0, math.pi * 0.5, 0.0))
    for sx in (-0.122, 0.122):
        add_sphere(f"PinBead_{sx}", (sx, 0.018, 0.285), (0.018, 0.018, 0.018), gold, segs=10, rings=8)
    # Twin draped crimson crown ribbons trailing down back of neck (+Y in Blender = glTF -Z)
    for sx in (-0.045, 0.045):
        add_box(f"RibbonUpper_{sx}", (sx, 0.125, 0.175), (0.032, 0.008, 0.19), silk, rot=(-0.48, 0.0, sx * 2.0), bevel=0.002)
        add_box(f"RibbonLower_{sx}", (sx * 1.25, 0.195, 0.025), (0.038, 0.008, 0.18), silk, rot=(-0.22, 0.0, sx * 1.6), bevel=0.002)
    export_glb("hero_jade_crown_coiffure.glb")


# =============================================================================
# 2. FAB-GRADE SCULPTED ANATOMICAL CREATURES (facing +X, hooves/paws on Z=0)
# =============================================================================


def bake_song_warhorse() -> None:
    """MalberS-inspired muscular Northern Song Warhorse (`照夜玉狮子 · 大宋战马`) with saddle & tack."""
    clear_scene()
    coat = make_mat("BayHorseCoat", (0.28, 0.14, 0.075), roughness=0.42, coat=0.38)
    mane = make_mat("HorseManeHair", (0.05, 0.04, 0.035), roughness=0.68)
    hoof = make_mat("HorseHoof", (0.09, 0.08, 0.075), roughness=0.36)
    leather = make_mat("SaddleLeather", (0.22, 0.11, 0.06), roughness=0.48)
    brocade = make_mat("SongSaddleBrocade", (0.58, 0.11, 0.09), roughness=0.54)
    gold = make_mat("StirrupBrass", (0.80, 0.62, 0.24), roughness=0.24, metallic=0.92)
    eye = make_mat("HorseEye", (0.03, 0.02, 0.02), roughness=0.08, coat=1.0)

    # Muscular equine torso: deep barrel chest, tapered flank, powerful croup/hindquarters
    add_sphere("BarrelRibcage", (0.14, 0.0, 1.18), (0.58, 0.30, 0.34), coat, segs=22, rings=16)
    add_sphere("ChestPectoral", (0.56, 0.0, 1.16), (0.30, 0.28, 0.31), coat, segs=18, rings=14)
    add_sphere("HindCroup", (-0.52, 0.0, 1.24), (0.38, 0.30, 0.32), coat, segs=20, rings=14)
    add_sphere("Withers", (0.36, 0.0, 1.44), (0.24, 0.19, 0.18), coat, segs=16, rings=12)

    # Arched crest neck -> sculpted equine skull, nasal bridge, soft muzzle, jaw & alert ears
    add_limb("NeckLower", (0.48, 0.0, 1.32), (0.82, 0.0, 1.78), 0.22, 0.15, coat, verts=16)
    add_limb("NeckUpper", (0.78, 0.0, 1.72), (0.98, 0.0, 1.98), 0.155, 0.115, coat, verts=16)
    add_sphere("Cranium", (1.03, 0.0, 2.02), (0.16, 0.115, 0.13), coat, segs=16, rings=12)
    add_limb("MuzzleBridge", (1.05, 0.0, 2.00), (1.36, 0.0, 1.78), 0.11, 0.072, coat, verts=14)
    add_sphere("SoftMuzzle", (1.37, 0.0, 1.76), (0.082, 0.072, 0.075), mane, segs=14, rings=10)
    add_sphere("JawCheek", (1.02, 0.0, 1.91), (0.11, 0.105, 0.09), coat, segs=14, rings=10)
    for sy in (-0.075, 0.075):
        add_cone(f"Ear_{sy}", (0.97, sy, 2.18), 0.036, 0.008, 0.15, coat, verts=10, rot=(sy * 2.2, 0.25, 0.0))
        add_sphere(f"Eye_{sy}", (1.09, sy * 1.18, 2.02), (0.024, 0.018, 0.022), eye, segs=10, rings=8)

    # Flowing layered hair-card style mane locks along neck crest + cascading tail
    for k in range(8):
        u = k / 7.0
        mx = 0.44 + u * 0.56
        mz = 1.50 + u * 0.62
        add_box(f"ManeLock_{k}", (mx, 0.04, mz), (0.13, 0.045, 0.16), mane, rot=(0.24, -0.58, 0.0), bevel=0.012)
    add_limb("TailDock", (-0.84, 0.0, 1.32), (-1.04, 0.0, 1.04), 0.075, 0.055, mane, verts=12)
    add_limb("TailPlumeUpper", (-1.02, 0.0, 1.06), (-1.12, 0.0, 0.64), 0.088, 0.095, mane, verts=14)
    add_cone("TailTip", (-1.15, 0.0, 0.36), 0.095, 0.018, 0.56, mane, verts=14, rot=(0.0, -0.10, math.pi))

    # 4 Muscular articulated legs (shoulder/thigh -> knee/hock -> cannon -> fetlock -> hoof at Z=0)
    # Slight poised heroic gait stance!
    for sy in (-0.19, 0.19):
        fx = 0.56 if sy > 0 else 0.48
        # Front leg
        add_sphere(f"Shoulder_{sy}", (fx - 0.04, sy, 1.06), (0.16, 0.11, 0.22), coat, segs=12, rings=10)
        add_limb(f"Forearm_{sy}", (fx, sy, 1.02), (fx + 0.04, sy, 0.58), 0.098, 0.062, coat)
        add_sphere(f"Knee_{sy}", (fx + 0.04, sy, 0.57), (0.062, 0.056, 0.064), coat, segs=10, rings=8)
        add_limb(f"CannonF_{sy}", (fx + 0.04, sy, 0.56), (fx + 0.02, sy, 0.18), 0.052, 0.042, coat)
        add_limb(f"PasternF_{sy}", (fx + 0.02, sy, 0.18), (fx + 0.07, sy, 0.07), 0.044, 0.050, mane)
        add_cone(f"HoofF_{sy}", (fx + 0.08, sy, 0.04), 0.068, 0.052, 0.08, hoof, verts=12)
        # Hind leg
        hx = -0.58 if sy < 0 else -0.66
        add_sphere(f"Thigh_{sy}", (hx + 0.08, sy, 1.06), (0.20, 0.12, 0.25), coat, segs=12, rings=10)
        add_limb(f"Gaskin_{sy}", (hx + 0.06, sy, 0.98), (hx - 0.10, sy, 0.56), 0.115, 0.068, coat)
        add_sphere(f"Hock_{sy}", (hx - 0.10, sy, 0.56), (0.068, 0.056, 0.072), coat, segs=10, rings=8)
        add_limb(f"CannonH_{sy}", (hx - 0.10, sy, 0.55), (hx - 0.04, sy, 0.18), 0.054, 0.042, coat)
        add_limb(f"PasternH_{sy}", (hx - 0.04, sy, 0.18), (hx + 0.02, sy, 0.07), 0.044, 0.050, mane)
        add_cone(f"HoofH_{sy}", (hx + 0.03, sy, 0.04), 0.068, 0.052, 0.08, hoof, verts=12)

    # Northern Song Cavalry Saddlecloth, Leather War-Saddle, Brass Stirrups, Breastplate & Bridle
    add_box("SaddleCloth", (-0.04, 0.0, 1.24), (0.86, 0.66, 0.44), brocade, bevel=0.045)
    add_box("SaddleClothRim", (-0.04, 0.0, 1.04), (0.88, 0.68, 0.04), gold, bevel=0.01)
    add_box("SaddleSeat", (-0.04, 0.0, 1.50), (0.50, 0.44, 0.12), leather, bevel=0.03)
    add_box("Pommel", (0.22, 0.0, 1.60), (0.08, 0.36, 0.20), gold, rot=(0.0, 0.28, 0.0), bevel=0.018)
    add_box("Cantle", (-0.28, 0.0, 1.61), (0.08, 0.38, 0.22), gold, rot=(0.0, -0.32, 0.0), bevel=0.018)
    add_torus("GirthStrap", (0.02, 0.0, 1.18), 0.325, 0.024, leather, rot=(0.0, math.pi * 0.5, 0.0))
    for sy in (-0.34, 0.34):
        add_box(f"StirrupLeather_{sy}", (0.0, sy, 1.18), (0.035, 0.014, 0.52), leather, bevel=0.003)
        add_torus(f"StirrupIron_{sy}", (0.0, sy, 0.90), 0.068, 0.013, gold, rot=(math.pi * 0.5, 0.0, 0.0))
    # Leather bridle + crimson throat tassel + gilded browband
    add_torus("BridleNoseband", (1.26, 0.0, 1.84), 0.095, 0.014, leather, rot=(0.0, 1.0, 0.0))
    add_torus("BridleBrow", (1.04, 0.0, 2.04), 0.125, 0.014, gold, rot=(0.0, 0.4, 0.0))
    add_cone("ChestTassel", (0.76, 0.0, 1.10), 0.052, 0.014, 0.18, brocade, verts=12)
    export_glb("song_warhorse.glb")


def bake_mountain_tiger() -> None:
    """Fab-grade sculpted South-China/Siberian Mountain Tiger (`吊睛白额猛虎`)."""
    clear_scene()
    fur = make_mat("TigerOchreFur", (0.74, 0.42, 0.13), roughness=0.72)
    belly = make_mat("TigerCreamBelly", (0.86, 0.80, 0.68), roughness=0.78)
    stripe = make_mat("TigerBlackStripe", (0.06, 0.05, 0.05), roughness=0.76)
    nose = make_mat("TigerNose", (0.58, 0.24, 0.22), roughness=0.35)
    amber = make_mat("TigerAmberEye", (0.95, 0.68, 0.12), roughness=0.10, emission=(0.95, 0.60, 0.10), emission_strength=1.2)

    # Muscular prowling feline torso (broad shoulders, sleek waist, powerful haunches)
    add_sphere("ShoulderMass", (0.42, 0.0, 0.72), (0.34, 0.24, 0.26), fur, segs=18, rings=14)
    add_sphere("MidSpine", (-0.02, 0.0, 0.70), (0.42, 0.21, 0.22), fur, segs=18, rings=14)
    add_sphere("BellyCream", (0.04, 0.0, 0.56), (0.48, 0.18, 0.14), belly, segs=16, rings=12)
    add_sphere("Haunches", (-0.48, 0.0, 0.72), (0.32, 0.22, 0.24), fur, segs=18, rings=14)
    # 7 sculptural dark black tiger stripe bands across shoulders, back & flanks
    for idx, sx in enumerate((-0.56, -0.38, -0.20, -0.02, 0.16, 0.34, 0.52)):
        rx = 0.22 if abs(sx) < 0.35 else 0.245
        add_torus(f"Stripe_{idx}", (sx, 0.0, 0.71), rx, 0.024, stripe, rot=(0.0, math.pi * 0.5, 0.0))

    # Muscular thick feline neck + sculpted broad tiger skull, cheek ruff, jaws, ears & fangs
    add_limb("Neck", (0.56, 0.0, 0.76), (0.86, 0.0, 0.88), 0.20, 0.175, fur, verts=16)
    add_sphere("HeadCranium", (0.94, 0.0, 0.90), (0.19, 0.175, 0.165), fur, segs=18, rings=14)
    add_sphere("CheekRuff", (0.92, 0.0, 0.84), (0.14, 0.205, 0.135), belly, segs=16, rings=12)
    add_sphere("Snout", (1.12, 0.0, 0.85), (0.12, 0.105, 0.092), fur, segs=14, rings=10)
    add_sphere("Chin", (1.11, 0.0, 0.77), (0.095, 0.082, 0.055), belly, segs=12, rings=10)
    add_sphere("NosePad", (1.22, 0.0, 0.87), (0.032, 0.040, 0.028), nose, segs=10, rings=8)
    for sy in (-0.115, 0.115):
        add_sphere(f"Ear_{sy}", (0.88, sy, 1.05), (0.042, 0.052, 0.054), stripe, segs=10, rings=8)
        add_sphere(f"Eye_{sy}", (1.07, sy * 0.72, 0.93), (0.024, 0.024, 0.020), amber, segs=10, rings=8)

    # 4 powerful prowling paws
    for sy in (-0.17, 0.17):
        fx = 0.52 if sy > 0 else 0.40
        add_limb(f"ArmF_{sy}", (fx, sy, 0.68), (fx + 0.08, sy, 0.34), 0.105, 0.074, fur)
        add_limb(f"ForeF_{sy}", (fx + 0.08, sy, 0.35), (fx + 0.14, sy, 0.07), 0.072, 0.058, fur)
        add_sphere(f"PawF_{sy}", (fx + 0.17, sy, 0.055), (0.105, 0.078, 0.055), belly, segs=12, rings=8)
        hx = -0.52 if sy < 0 else -0.62
        add_limb(f"ThighH_{sy}", (hx + 0.06, sy, 0.68), (hx - 0.08, sy, 0.34), 0.118, 0.076, fur)
        add_limb(f"ShinH_{sy}", (hx - 0.08, sy, 0.35), (hx - 0.02, sy, 0.07), 0.074, 0.056, fur)
        add_sphere(f"PawH_{sy}", (hx + 0.01, sy, 0.055), (0.10, 0.075, 0.055), belly, segs=12, rings=8)

    # Sweeping S-curved tiger tail with black rings
    t_pts = [(-0.76, 0.0, 0.76), (-1.04, 0.04, 0.62), (-1.28, 0.08, 0.46), (-1.52, 0.06, 0.54), (-1.70, 0.02, 0.70)]
    for i in range(len(t_pts) - 1):
        add_limb(f"Tail_{i}", t_pts[i], t_pts[i + 1], 0.052 - i * 0.005, 0.046 - i * 0.005, fur if i % 2 == 0 else stripe)
    export_glb("mountain_tiger.glb")


def bake_red_crowned_crane() -> None:
    """Graceful Song Dynasty Red-Crowned Auspicious Crane (`丹顶仙鹤`)."""
    clear_scene()
    white = make_mat("CranePlumage", (0.92, 0.91, 0.88), roughness=0.62)
    black = make_mat("CraneFlightBlack", (0.06, 0.06, 0.07), roughness=0.58)
    crimson = make_mat("CraneCrownRed", (0.76, 0.11, 0.09), roughness=0.44)
    beak = make_mat("CraneBeak", (0.70, 0.64, 0.44), roughness=0.36)
    leg = make_mat("CraneLeg", (0.14, 0.15, 0.14), roughness=0.52)

    # Slender dark wading legs -> graceful ovoid feathered body -> layered wing plumes
    for sy, fx in ((-0.08, 0.04), (0.08, -0.04)):
        add_limb(f"LegLower_{sy}", (fx, sy, 0.01), (fx - 0.03, sy, 0.44), 0.014, 0.018, leg, verts=10)
        add_limb(f"LegUpper_{sy}", (fx - 0.03, sy, 0.44), (0.02, sy, 0.78), 0.020, 0.034, leg, verts=10)
        add_box(f"Foot_{sy}", (fx + 0.04, sy, 0.01), (0.13, 0.07, 0.015), leg, bevel=0.003)
    add_sphere("Body", (0.0, 0.0, 0.88), (0.36, 0.18, 0.20), white, segs=18, rings=14, rot=(0.0, -0.18, 0.0))
    add_sphere("TailPlume", (-0.34, 0.0, 0.82), (0.20, 0.14, 0.14), black, segs=14, rings=10, rot=(0.0, 0.25, 0.0))
    for sy in (-1.0, 1.0):
        add_sphere(f"WingCover_{sy}", (-0.04, sy * 0.17, 0.90), (0.34, 0.065, 0.16), white, segs=14, rings=10, rot=(0.0, -0.15, sy * 0.08))
        add_sphere(f"WingBlackTip_{sy}", (-0.26, sy * 0.16, 0.84), (0.18, 0.055, 0.11), black, segs=12, rings=8)
    # Graceful S-curved neck (black lower throat stripe + pure white upper neck), crimson crown & beak
    n_pts = [(0.26, 0.0, 0.96), (0.40, 0.0, 1.16), (0.38, 0.0, 1.40), (0.44, 0.0, 1.56)]
    for i in range(len(n_pts) - 1):
        add_limb(f"Neck_{i}", n_pts[i], n_pts[i + 1], 0.052 - i * 0.008, 0.044 - i * 0.006, black if i == 1 else white)
    add_sphere("Head", (0.48, 0.0, 1.59), (0.078, 0.054, 0.062), white, segs=14, rings=10)
    add_sphere("RedCrown", (0.48, 0.0, 1.645), (0.046, 0.036, 0.022), crimson, segs=10, rings=8)
    add_cone("Beak", (0.64, 0.0, 1.57), 0.026, 0.003, 0.24, beak, verts=10, rot=(0.0, math.pi * 0.54, 0.0))
    export_glb("red_crowned_crane.glb")


def bake_spirit_dragon_boss() -> None:
    """Naked-Singularity-inspired sculpted Northern Song Mythic Azure-Gold Spirit Dragon (`盘云应龙`)."""
    clear_scene()
    scales = make_mat("AzureDragonScale", (0.08, 0.42, 0.52), roughness=0.26, metallic=0.58, coat=0.7)
    belly = make_mat("GoldBellyPlate", (0.78, 0.60, 0.22), roughness=0.30, metallic=0.84)
    horn = make_mat("DragonAntlerGold", (0.86, 0.72, 0.34), roughness=0.24, metallic=0.88)
    wing = make_mat("DragonCloudWing", (0.14, 0.62, 0.74), roughness=0.32, emission=(0.18, 0.72, 0.88), emission_strength=1.4)
    eye = make_mat("DragonAmberGlow", (1.0, 0.78, 0.18), roughness=0.10, emission=(1.0, 0.74, 0.16), emission_strength=5.0)

    # Coiling ascending S-helix serpentine dragon body (24 anatomical segments from base up to towering head)
    pts = []
    for i in range(25):
        u = i / 24.0
        ang = u * math.tau * 1.15 - 0.55
        rad = 1.18 * (1.0 - 0.52 * u) + 0.18 * math.sin(u * math.pi * 3.0)
        px = math.cos(ang) * rad + u * 0.45
        py = math.sin(ang) * rad
        pz = 0.28 + u * 3.65
        pts.append((px, py, pz))
    for i in range(24):
        u = i / 24.0
        r = 0.11 + 0.22 * math.sin(u * math.pi * 0.88 + 0.18)
        add_limb(f"BodySeg_{i}", pts[i], pts[i + 1], r, r * 0.96, scales, verts=16)
        # Golden armored ventral rib scale + sculpted dorsal spine crest on every segment
        mx = (pts[i][0] + pts[i + 1][0]) * 0.5
        my = (pts[i][1] + pts[i + 1][1]) * 0.5
        mz = (pts[i][2] + pts[i + 1][2]) * 0.5
        add_sphere(f"Belly_{i}", (mx, my, mz - r * 0.52), (r * 0.85, r * 0.85, r * 0.45), belly, segs=10, rings=8)
        if i % 2 == 0 and i >= 2:
            add_cone(f"DorsalSpine_{i}", (mx, my, mz + r * 0.95), r * 0.34, 0.012, r * 1.15, horn, verts=6)

    # Sculpted roaring Imperial Dragon Head at apex (facing +X)
    hx, hy, hz = pts[-1]
    add_sphere("HeadSkull", (hx + 0.18, hy, hz + 0.08), (0.38, 0.26, 0.24), scales, segs=18, rings=14)
    add_box("UpperSnout", (hx + 0.56, hy, hz + 0.10), (0.48, 0.26, 0.16), scales, bevel=0.045)
    add_box("LowerJaw", (hx + 0.50, hy, hz - 0.12), (0.42, 0.22, 0.11), belly, rot=(0.0, 0.26, 0.0), bevel=0.032)
    for sy in (-0.17, 0.17):
        add_sphere(f"Eye_{sy}", (hx + 0.36, hy + sy, hz + 0.18), (0.055, 0.042, 0.042), eye, segs=10, rings=8)
        # Sweeping branching stag-like dragon antlers
        add_limb(f"AntlerMain_{sy}", (hx + 0.08, hy + sy * 0.85, hz + 0.24), (hx - 0.58, hy + sy * 2.2, hz + 0.88), 0.048, 0.014, horn, verts=10)
        add_limb(f"AntlerFork_{sy}", (hx - 0.22, hy + sy * 1.45, hz + 0.52), (hx - 0.36, hy + sy * 2.5, hz + 0.98), 0.032, 0.010, horn, verts=8)
        # Flowing golden dragon whiskers
        add_limb(f"Whisker_{sy}", (hx + 0.72, hy + sy * 0.72, hz + 0.04), (hx + 0.42, hy + sy * 3.4, hz - 0.28), 0.022, 0.006, horn, verts=8)

    # Twin ribbed translucent Yinglong (`应龙`) celestial wings spreading from upper torso
    wx, wy, wz = pts[18]
    for side in (-1.0, 1.0):
        for finger in range(4):
            a = 0.22 + finger * 0.34
            tip = (wx - 0.35 - finger * 0.24, wy + side * (1.55 - finger * 0.14), wz + 0.95 - finger * 0.34)
            add_limb(f"WingBone_{side}_{finger}", (wx, wy + side * 0.24, wz), tip, 0.042, 0.012, horn, verts=8)
            mid = ((wx + tip[0]) * 0.5, (wy + side * 0.24 + tip[1]) * 0.5, (wz + tip[2]) * 0.5)
            add_box(f"WingWeb_{side}_{finger}", mid, (0.48, 0.72, 0.024), wing, rot=(side * 0.45, a * 0.3, side * 0.25), bevel=0.006)
    export_glb("spirit_dragon_boss.glb")


def bake_upgraded_deer_and_wolf() -> None:
    # High-fidelity Sika Deer (`梅花神鹿`) with muscular body, cream spots & 4-tine branching antlers
    clear_scene()
    coat = make_mat("SikaRussetCoat", (0.56, 0.34, 0.17), roughness=0.72)
    spot = make_mat("SikaCreamSpot", (0.86, 0.80, 0.68), roughness=0.76)
    antler = make_mat("VelvetAntler", (0.68, 0.62, 0.50), roughness=0.64)
    hoof = make_mat("DeerHoof", (0.10, 0.09, 0.08), roughness=0.40)

    add_sphere("Torso", (0.0, 0.0, 0.94), (0.52, 0.21, 0.24), coat, segs=18, rings=14)
    add_sphere("Chest", (0.38, 0.0, 0.96), (0.24, 0.20, 0.23), coat, segs=16, rings=12)
    add_sphere("Rump", (-0.42, 0.0, 0.98), (0.26, 0.21, 0.22), coat, segs=16, rings=12)
    add_sphere("WhiteTail", (-0.64, 0.0, 0.96), (0.10, 0.09, 0.12), spot, segs=12, rings=8)
    for sx, sy, sz in ((-0.26, 0.19, 1.04), (-0.06, 0.20, 1.06), (0.14, 0.19, 1.04), (-0.26, -0.19, 1.04), (-0.06, -0.20, 1.06), (0.14, -0.19, 1.04)):
        add_sphere(f"Spot_{sx}_{sy}", (sx, sy, sz), (0.048, 0.025, 0.042), spot, segs=8, rings=6)
    add_limb("Neck", (0.44, 0.0, 1.04), (0.72, 0.0, 1.46), 0.135, 0.092, coat, verts=14)
    add_sphere("Head", (0.78, 0.0, 1.50), (0.135, 0.085, 0.092), coat, segs=14, rings=10)
    add_limb("Snout", (0.82, 0.0, 1.48), (1.02, 0.0, 1.40), 0.072, 0.042, coat, verts=12)
    add_sphere("Nose", (1.03, 0.0, 1.40), (0.032, 0.034, 0.028), hoof, segs=10, rings=8)
    for sy in (-1.0, 1.0):
        add_cone(f"Ear_{sy}", (0.72, sy * 0.095, 1.60), 0.034, 0.008, 0.14, coat, verts=10, rot=(sy * 0.55, -0.22, 0.0))
        # Sculptural 3-branch velvet antler rack
        add_limb(f"AntlerBeam_{sy}", (0.76, sy * 0.045, 1.58), (0.64, sy * 0.24, 1.98), 0.024, 0.011, antler, verts=10)
        add_limb(f"AntlerTineA_{sy}", (0.72, sy * 0.11, 1.72), (0.86, sy * 0.19, 1.92), 0.016, 0.007, antler, verts=8)
        add_limb(f"AntlerTineB_{sy}", (0.68, sy * 0.18, 1.84), (0.74, sy * 0.30, 2.08), 0.015, 0.006, antler, verts=8)
    for sy in (-0.14, 0.14):
        fx = 0.38 if sy > 0 else 0.32
        add_limb(f"LegF1_{sy}", (fx, sy, 0.88), (fx + 0.02, sy, 0.46), 0.068, 0.036, coat, verts=12)
        add_limb(f"LegF2_{sy}", (fx + 0.02, sy, 0.46), (fx + 0.01, sy, 0.06), 0.034, 0.026, coat, verts=10)
        add_cone(f"HoofF_{sy}", (fx + 0.02, sy, 0.03), 0.038, 0.028, 0.06, hoof, verts=10)
        hx = -0.44 if sy < 0 else -0.50
        add_limb(f"LegH1_{sy}", (hx + 0.04, sy, 0.88), (hx - 0.06, sy, 0.46), 0.078, 0.038, coat, verts=12)
        add_limb(f"LegH2_{sy}", (hx - 0.06, sy, 0.46), (hx - 0.02, sy, 0.06), 0.036, 0.026, coat, verts=10)
        add_cone(f"HoofH_{sy}", (hx - 0.01, sy, 0.03), 0.038, 0.028, 0.06, hoof, verts=10)
    export_glb("sika_deer.glb")

    # High-fidelity Mountain Timber Wolf (`苍狼`)
    clear_scene()
    pelt = make_mat("WolfAshPelt", (0.34, 0.33, 0.31), roughness=0.78)
    ruff = make_mat("WolfSilverRuff", (0.62, 0.60, 0.56), roughness=0.80)
    dark = make_mat("WolfBackDark", (0.16, 0.16, 0.17), roughness=0.76)
    eye = make_mat("WolfYellowEye", (0.94, 0.72, 0.18), roughness=0.12, emission=(0.9, 0.65, 0.15), emission_strength=1.0)

    add_sphere("ChestRuff", (0.32, 0.0, 0.62), (0.28, 0.19, 0.21), ruff, segs=16, rings=12)
    add_sphere("BackMantle", (0.04, 0.0, 0.66), (0.38, 0.17, 0.17), dark, segs=16, rings=12)
    add_sphere("Flank", (-0.32, 0.0, 0.60), (0.26, 0.16, 0.18), pelt, segs=16, rings=12)
    add_limb("Neck", (0.44, 0.0, 0.68), (0.68, 0.0, 0.82), 0.15, 0.12, ruff, verts=14)
    add_sphere("Skull", (0.76, 0.0, 0.84), (0.145, 0.118, 0.115), pelt, segs=14, rings=10)
    add_limb("Snout", (0.82, 0.0, 0.82), (1.04, 0.0, 0.78), 0.080, 0.044, pelt, verts=12)
    add_sphere("Nose", (1.05, 0.0, 0.79), (0.028, 0.032, 0.025), dark, segs=10, rings=8)
    for sy in (-0.082, 0.082):
        add_cone(f"Ear_{sy}", (0.72, sy, 0.98), 0.038, 0.008, 0.13, dark, verts=10, rot=(sy * 1.4, 0.16, 0.0))
        add_sphere(f"Eye_{sy}", (0.87, sy * 0.78, 0.87), (0.020, 0.018, 0.018), eye, segs=10, rings=8)
    for sy in (-0.13, 0.13):
        fx = 0.38 if sy > 0 else 0.30
        add_limb(f"LegF_{sy}", (fx, sy, 0.56), (fx + 0.04, sy, 0.06), 0.062, 0.038, pelt, verts=12)
        add_sphere(f"PawF_{sy}", (fx + 0.06, sy, 0.04), (0.068, 0.052, 0.04), ruff, segs=10, rings=8)
        hx = -0.36 if sy < 0 else -0.44
        add_limb(f"LegH1_{sy}", (hx + 0.04, sy, 0.56), (hx - 0.06, sy, 0.28), 0.072, 0.044, pelt, verts=12)
        add_limb(f"LegH2_{sy}", (hx - 0.06, sy, 0.28), (hx - 0.02, sy, 0.05), 0.042, 0.034, pelt, verts=10)
        add_sphere(f"PawH_{sy}", (hx, sy, 0.04), (0.066, 0.050, 0.04), ruff, segs=10, rings=8)
    add_limb("TailUpper", (-0.54, 0.0, 0.62), (-0.84, 0.0, 0.44), 0.058, 0.076, pelt, verts=12)
    add_cone("TailTip", (-1.02, 0.0, 0.32), 0.076, 0.016, 0.38, dark, verts=12, rot=(0.0, -1.05, 0.0))
    export_glb("mountain_wolf.glb")


# =============================================================================
# 3. 10 BRAND-NEW SCULPTED INTERACTIVE SUBSTANCE-BEARING OBJECTS
# =============================================================================


def bake_m33_substance_objects() -> None:
    # 1. StoneWell (`古井辘轳` — CarvedStone + PureWater)
    clear_scene()
    stone = make_mat("WellBluestone", (0.44, 0.45, 0.44), roughness=0.84)
    water = make_mat("WellWater", (0.08, 0.26, 0.32), roughness=0.08, coat=1.0)
    wood = make_mat("WellCedar", (0.32, 0.20, 0.12), roughness=0.66)
    tile = make_mat("WellGreyTile", (0.20, 0.22, 0.25), roughness=0.58)
    rope = make_mat("HempRope", (0.64, 0.54, 0.36), roughness=0.88)

    add_cyl("WellBasePlinth", (0, 0, 0.08), 0.98, 0.16, stone, verts=8)
    add_cyl("WellCurbOuter", (0, 0, 0.48), 0.78, 0.74, stone, verts=8)
    add_torus("WellLip", (0, 0, 0.86), 0.72, 0.095, stone, major_segs=16, minor_segs=10)
    add_cyl("WaterSurface", (0, 0, 0.66), 0.64, 0.04, water, verts=16)
    for sx in (-0.82, 0.82):
        add_cyl(f"Post_{sx}", (sx, 0, 1.38), 0.072, 2.38, wood, verts=10)
        add_box(f"Brace_{sx}", (sx * 0.78, 0, 2.15), (0.34, 0.07, 0.07), wood, rot=(0, -sx * 0.65, 0), bevel=0.008)
    add_cyl("WinchAxle", (0, 0, 1.72), 0.085, 1.76, wood, verts=12, rot=(0, math.pi * 0.5, 0))
    add_cyl("RopeCoil", (0, 0, 1.72), 0.125, 0.52, rope, verts=14, rot=(0, math.pi * 0.5, 0))
    add_cyl("RopeHang", (0, 0, 1.32), 0.018, 0.72, rope, verts=8)
    add_cone("Bucket", (0, 0, 1.02), 0.18, 0.14, 0.28, wood, verts=12, rot=(math.pi, 0, 0))
    # Small twin-slope tiled canopy roof
    add_box("RoofL", (0, -0.44, 2.66), (2.06, 1.05, 0.09), tile, rot=(0.48, 0, 0), bevel=0.012)
    add_box("RoofR", (0, 0.44, 2.66), (2.06, 1.05, 0.09), tile, rot=(-0.48, 0, 0), bevel=0.012)
    add_box("RoofRidge", (0, 0, 2.92), (2.14, 0.15, 0.15), stone, bevel=0.015)
    export_glb("stone_well.glb")

    # 2. WaterCistern (`太平青铜水缸` — CastBronze + PureWater)
    clear_scene()
    bronze = make_mat("VerdigrisCistern", (0.20, 0.34, 0.28), roughness=0.46, metallic=0.76)
    gilt = make_mat("CisternRimGold", (0.64, 0.50, 0.24), roughness=0.34, metallic=0.86)
    water = make_mat("CisternWater", (0.10, 0.32, 0.38), roughness=0.06, coat=1.0)
    stone = make_mat("CisternBase", (0.46, 0.46, 0.44), roughness=0.84)

    add_cyl("StoneFoot", (0, 0, 0.10), 0.62, 0.20, stone, verts=12)
    add_sphere("VatBelly", (0, 0, 0.66), (0.68, 0.68, 0.56), bronze, segs=22, rings=14)
    add_torus("CisternLip", (0, 0, 1.08), 0.58, 0.075, gilt, major_segs=22, minor_segs=10)
    add_torus("ReliefBand", (0, 0, 0.72), 0.685, 0.025, gilt, major_segs=22, minor_segs=8)
    add_cyl("WaterFill", (0, 0, 1.04), 0.56, 0.04, water, verts=20)
    for sx in (-0.68, 0.68):
        add_sphere(f"LionBoss_{sx}", (sx, 0, 0.78), (0.09, 0.11, 0.11), gilt, segs=12, rings=8)
        add_torus(f"HandleRing_{sx}", (sx * 1.08, 0, 0.68), 0.10, 0.018, gilt, rot=(0, math.pi * 0.5, 0))
    export_glb("water_cistern.glb")

    # 3. OilPressVat (`桐油榨坊大缸` — SeasonedTimber + LampOil)
    clear_scene()
    timber = make_mat("OiledOakVat", (0.28, 0.17, 0.09), roughness=0.52)
    iron = make_mat("HoopIron", (0.18, 0.19, 0.21), roughness=0.42, metallic=0.86)
    oil = make_mat("DarkLampOil", (0.07, 0.05, 0.02), roughness=0.05, coat=1.0)
    clay = make_mat("OilJugClay", (0.46, 0.26, 0.14), roughness=0.56)

    add_cyl("OilVatBody", (0, 0, 0.54), 0.58, 1.04, timber, verts=18)
    for hz in (0.18, 0.54, 0.90):
        add_torus(f"IronHoop_{hz}", (0, 0, hz), 0.59, 0.024, iron, major_segs=20, minor_segs=8)
    add_cyl("OilPool", (0, 0, 1.02), 0.53, 0.04, oil, verts=18)
    # Heavy Song timber wedge press beam + side oil amphora jug
    add_box("PressBeam", (0.08, 0, 1.18), (1.42, 0.20, 0.18), timber, rot=(0, 0.08, 0), bevel=0.018)
    add_sphere("SideOilJug", (0.76, 0.28, 0.28), (0.24, 0.24, 0.30), clay, segs=14, rings=10)
    add_cyl("SideJugNeck", (0.76, 0.28, 0.58), 0.09, 0.12, clay, verts=12)
    export_glb("oil_press_vat.glb")

    # 4. IncenseCenser (`博山青铜香炉` — CastBronze + HerbalResin)
    clear_scene()
    bronze = make_mat("BoshanBronze", (0.26, 0.30, 0.24), roughness=0.38, metallic=0.84)
    gold = make_mat("CenserGilt", (0.76, 0.58, 0.22), roughness=0.28, metallic=0.90)
    stone = make_mat("CenserPlinth", (0.46, 0.45, 0.43), roughness=0.84)
    ember = make_mat("IncenseEmber", (0.98, 0.42, 0.12), roughness=0.4, emission=(1.0, 0.45, 0.12), emission_strength=3.2)

    add_box("StonePedestal", (0, 0, 0.24), (0.86, 0.86, 0.48), stone, bevel=0.03)
    for k in range(3):
        a = k * (math.tau / 3.0)
        add_cyl(f"TripodLeg_{k}", (math.cos(a) * 0.26, math.sin(a) * 0.26, 0.70), 0.062, 0.46, bronze, verts=10)
    add_sphere("CenserBowl", (0, 0, 1.06), (0.42, 0.42, 0.28), bronze, segs=18, rings=12)
    add_torus("BowlRim", (0, 0, 1.24), 0.38, 0.042, gold)
    add_cyl("EmberBed", (0, 0, 1.24), 0.32, 0.04, ember, verts=14)
    # Sculpted Boshan sacred mountain pierced lid + lotus handles
    add_cone("MountainLid", (0, 0, 1.50), 0.34, 0.04, 0.48, bronze, verts=12)
    add_sphere("PhoenixFinial", (0, 0, 1.78), (0.065, 0.065, 0.095), gold, segs=10, rings=8)
    for sx in (-0.42, 0.42):
        add_torus(f"EarHandle_{sx}", (sx, 0, 1.22), 0.11, 0.025, gold, rot=(math.pi * 0.5, 0, 0))
    export_glb("incense_censer.glb")

    # 5. HerbDryingRack (`百草晾药架` — SeasonedTimber + HerbalResin)
    clear_scene()
    bamboo = make_mat("CedarFrame", (0.38, 0.25, 0.14), roughness=0.62)
    sage = make_mat("DriedSageHerb", (0.24, 0.40, 0.22), roughness=0.84)
    lingzhi = make_mat("PurpleLingzhi", (0.46, 0.18, 0.28), roughness=0.66)
    chrys = make_mat("GoldChrysanthemum", (0.78, 0.58, 0.18), roughness=0.78)
    wicker = make_mat("HerbTrayWicker", (0.62, 0.48, 0.28), roughness=0.86)

    for sx in (-0.78, 0.78):
        add_cyl(f"LegF_{sx}", (sx, -0.26, 0.92), 0.045, 1.88, bamboo, verts=10, rot=(-0.18, 0, 0))
        add_cyl(f"LegB_{sx}", (sx, 0.26, 0.92), 0.045, 1.88, bamboo, verts=10, rot=(0.18, 0, 0))
    for hz in (0.68, 1.22, 1.72):
        add_cyl(f"Bar_{hz}", (0, 0, hz), 0.032, 1.78, bamboo, verts=10, rot=(0, math.pi * 0.5, 0))
    # Hanging medicinal herb bundles + woven bamboo drying basket trays
    herb_mats = (sage, lingzhi, chrys)
    for row_i, hz in enumerate((1.54, 1.04)):
        for k in range(5):
            hx = -0.56 + k * 0.28
            hm = herb_mats[(k + row_i) % 3]
            add_cone(f"Bundle_{row_i}_{k}", (hx, 0, hz), 0.11, 0.035, 0.34, hm, verts=10)
    add_cyl("WickerTray", (0, 0, 0.68), 0.54, 0.08, wicker, verts=16)
    add_sphere("HerbMound", (0, 0, 0.74), (0.44, 0.44, 0.12), sage, segs=12, rings=8)
    export_glb("herb_drying_rack.glb")

    # 6. SilkLoom (`苏绣织布机` — SeasonedTimber + WovenSilk)
    clear_scene()
    wood = make_mat("RosewoodLoom", (0.30, 0.16, 0.10), roughness=0.48)
    silk = make_mat("SuzhouSilkBolt", (0.66, 0.14, 0.14), roughness=0.42, coat=0.4)
    gold = make_mat("SilkGoldThread", (0.84, 0.68, 0.26), roughness=0.30, metallic=0.78)
    warp = make_mat("IvoryWarp", (0.88, 0.84, 0.76), roughness=0.68)

    # Four sturdy corner posts + horizontal rails + overhead heddle arch
    for sx in (-0.68, 0.68):
        for sy in (-0.78, 0.78):
            h = 1.76 if sy < 0 else 1.24
            add_box(f"Post_{sx}_{sy}", (sx, sy, h * 0.5), (0.09, 0.09, h), wood, bevel=0.01)
        add_box(f"SideRail_{sx}", (sx, 0, 0.88), (0.08, 1.66, 0.09), wood, bevel=0.01)
        add_box(f"LowRail_{sx}", (sx, 0, 0.24), (0.07, 1.66, 0.07), wood, bevel=0.008)
    add_box("TopArch", (0, -0.78, 1.76), (1.52, 0.10, 0.10), wood, bevel=0.012)
    add_cyl("ClothBeam", (0, 0.74, 0.92), 0.10, 1.38, silk, verts=14, rot=(0, math.pi * 0.5, 0))
    add_cyl("WarpBeam", (0, -0.74, 0.96), 0.09, 1.38, warp, verts=14, rot=(0, math.pi * 0.5, 0))
    # Stretched crimson-gold brocade silk sheet + hanging drape + weaver's shuttle
    add_box("WovenSheet", (0, 0.0, 0.94), (1.18, 1.44, 0.022), silk, bevel=0.003)
    add_box("GoldBand", (0, 0.22, 0.955), (1.18, 0.24, 0.018), gold, bevel=0.002)
    add_box("HangingDrape", (0, 0.84, 0.54), (1.14, 0.028, 0.78), silk, bevel=0.004)
    add_box("HeddleFrame", (0, -0.18, 1.26), (1.28, 0.05, 0.62), wood, bevel=0.008)
    export_glb("silk_loom.glb")

    # 7. TeaKettleStove (`炭火煮茶炉` — GlazedCeramic + CoalCharcoal)
    clear_scene()
    clay = make_mat("StoveClay", (0.48, 0.36, 0.28), roughness=0.76)
    copper = make_mat("HammeredCopper", (0.74, 0.38, 0.18), roughness=0.28, metallic=0.90)
    ember = make_mat("GlowingCharcoal", (1.0, 0.36, 0.08), roughness=0.5, emission=(1.0, 0.34, 0.06), emission_strength=4.2)
    celadon = make_mat("SongCeladonCup", (0.44, 0.66, 0.58), roughness=0.22, coat=0.7)
    wood = make_mat("TeaStandWood", (0.28, 0.16, 0.10), roughness=0.52)

    add_box("TeaStand", (0, 0, 0.34), (0.94, 0.62, 0.68), wood, bevel=0.02)
    add_cyl("ClayStove", (-0.22, 0, 0.86), 0.20, 0.36, clay, verts=16)
    add_cyl("CharcoalGlow", (-0.22, 0, 1.02), 0.15, 0.06, ember, verts=12)
    add_sphere("CopperKettle", (-0.22, 0, 1.18), (0.19, 0.19, 0.15), copper, segs=16, rings=12)
    add_cyl("KettleLid", (-0.22, 0, 1.34), 0.09, 0.04, copper, verts=12)
    add_torus("KettleHandle", (-0.22, 0, 1.34), 0.18, 0.015, copper, rot=(math.pi * 0.5, 0, 0))
    add_cone("KettleSpout", (-0.01, 0, 1.22), 0.04, 0.016, 0.16, copper, verts=10, rot=(0, 1.05, 0))
    # Celadon tea tray & 3 cups beside the stove
    add_box("TeaTray", (0.24, 0, 0.70), (0.36, 0.42, 0.04), wood, bevel=0.008)
    for cx, cy in ((0.18, -0.09), (0.30, 0.08), (0.18, 0.10)):
        add_cyl(f"Cup_{cx}_{cy}", (cx, cy, 0.76), 0.044, 0.08, celadon, verts=12)
    export_glb("tea_kettle_stove.glb")

    # 8. HorseHitchingPost (`拴马青石桩` — CarvedStone + SeasonedTimber)
    clear_scene()
    stone = make_mat("CarvedGranite", (0.50, 0.50, 0.48), roughness=0.80)
    iron = make_mat("TieRingIron", (0.20, 0.21, 0.23), roughness=0.40, metallic=0.88)
    water = make_mat("TroughWater", (0.12, 0.34, 0.40), roughness=0.08, coat=1.0)

    add_box("PostPlinth", (-0.42, 0, 0.12), (0.48, 0.48, 0.24), stone, bevel=0.02)
    add_cyl("StonePillar", (-0.42, 0, 0.88), 0.14, 1.32, stone, verts=8)
    # Sculpted Song stone horse-head / lion finial topping the hitching post
    add_sphere("CarvedFinial", (-0.42, 0, 1.66), (0.16, 0.14, 0.20), stone, segs=12, rings=10)
    add_torus("IronTieRing", (-0.26, 0, 1.18), 0.085, 0.016, iron, rot=(0, math.pi * 0.5, 0))
    # Carved granite horse water trough right beside the post
    add_box("TroughBody", (0.36, 0, 0.26), (1.06, 0.56, 0.52), stone, bevel=0.03)
    add_box("TroughWater", (0.36, 0, 0.48), (0.88, 0.38, 0.06), water, bevel=0.005)
    export_glb("horse_hitching_post.glb")

    # 9. JadeDisplayPedestal (`昆仑灵玉展台` — CarvedStone + CrystallineJade)
    clear_scene()
    rosewood = make_mat("DisplayRosewood", (0.24, 0.12, 0.08), roughness=0.38)
    gold = make_mat("DisplayGilt", (0.80, 0.62, 0.24), roughness=0.25, metallic=0.92)
    jade = make_mat("KunlunSpiritJade", (0.18, 0.78, 0.58), roughness=0.14, coat=0.9, emission=(0.14, 0.72, 0.52), emission_strength=1.8)
    stone = make_mat("MarbleBase", (0.76, 0.75, 0.72), roughness=0.58)

    add_box("MarblePlinth", (0, 0, 0.18), (0.86, 0.86, 0.36), stone, bevel=0.03)
    add_box("WoodPedestal", (0, 0, 0.64), (0.62, 0.62, 0.58), rosewood, bevel=0.022)
    add_box("GoldCollar", (0, 0, 0.94), (0.66, 0.66, 0.06), gold, bevel=0.01)
    # Carved cradle holding a luminous monumental emerald Jade `璧` (Bi-disc)
    add_box("CradleL", (-0.22, 0, 1.12), (0.09, 0.16, 0.32), rosewood, rot=(0, 0.24, 0), bevel=0.01)
    add_box("CradleR", (0.22, 0, 1.12), (0.09, 0.16, 0.32), rosewood, rot=(0, -0.24, 0), bevel=0.01)
    add_torus("JadeBiDisc", (0, 0, 1.38), 0.30, 0.11, jade, rot=(math.pi * 0.5, 0, 0), major_segs=28, minor_segs=14)
    add_torus("GoldOuterHalo", (0, 0, 1.38), 0.43, 0.018, gold, rot=(math.pi * 0.5, 0, 0), major_segs=28, minor_segs=10)
    export_glb("jade_display_pedestal.glb")

    # 10. FirewoodStack (`劈柴薪炭垛` — SeasonedTimber + DriedThatch)
    clear_scene()
    bark = make_mat("LogBark", (0.26, 0.18, 0.12), roughness=0.88)
    cut_wood = make_mat("SplitPineWood", (0.64, 0.48, 0.28), roughness=0.76)
    thatch = make_mat("DryKindling", (0.68, 0.56, 0.32), roughness=0.92)
    frame = make_mat("LeanToTimber", (0.30, 0.19, 0.11), roughness=0.70)

    # Stacked split firewood logs in 4 neat rows + timber side stakes + kindling bundle
    for row in range(4):
        count = 6 - (row % 2)
        for k in range(count):
            lx = -0.58 + k * 0.23 + (0.115 if row % 2 == 1 else 0.0)
            lz = 0.12 + row * 0.19
            add_cyl(f"Log_{row}_{k}", (lx, 0, lz), 0.105, 0.86, bark, verts=10, rot=(math.pi * 0.5, 0, 0))
            add_cyl(f"LogEnd_{row}_{k}", (lx, 0, lz), 0.092, 0.88, cut_wood, verts=10, rot=(math.pi * 0.5, 0, 0))
    for sx in (-0.76, 0.76):
        add_cyl(f"Stake_{sx}", (sx, 0, 0.52), 0.052, 1.04, frame, verts=8)
    add_cyl("KindlingBundle", (0.0, 0.0, 0.94), 0.18, 0.96, thatch, verts=12, rot=(0, math.pi * 0.5, 0))
    export_glb("firewood_stack.glb")


def main() -> None:
    bake_hero_armor_modules()
    bake_song_warhorse()
    bake_mountain_tiger()
    bake_red_crowned_crane()
    bake_spirit_dragon_boss()
    bake_upgraded_deer_and_wolf()
    bake_m33_substance_objects()
    print("[blender-m33] All 21 Fab-grade character armor, creature & substance-object GLBs baked successfully.")


if __name__ == "__main__":
    main()
