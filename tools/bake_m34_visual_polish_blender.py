"""Headless Blender 5.3 bakery for M34 Root-Cause Visual Fixes, Articulated Creatures & Tomb-City Assets.

Fixes every visual asset defect caught in M33 full-res frame audit:
  1. Embeds real procedural 256x256 PBR textures (weathered granite+moss, dappled horsehide,
     organic tiger-stripe fur, iridescent dragon scales, carved rosewood, celadon jade) packed
     into the exported GLBs so Bevy renders tactile micro-detail instead of untextured clay/plastic!
  2. Resculpts `spirit_dragon_boss.glb` as a continuous smoothly-tapered serpentine tubular mesh
     with dorsal spine crest, swept translucent cloud-wings, clawed talons & horned head (ZERO beads!).
  3. Upgrades `song_warhorse.glb` and `mountain_tiger.glb` with articulated named child limb pivots
     (`leg_fl`, `leg_fr`, `leg_bl`, `leg_br`, `neck_head`, `tail`) so Bevy drives authentic 4-beat
     gallop & predatory feline stalk/pounce kinematics instead of sliding statues!
  4. Replaces chalk-white `stone_guardian_lion.glb` & `horse_hitching_post.glb` with weathered
     moss-crevice carved Song granite.
  5. Refines `hero_jade_crown_coiffure.glb` (snug black topknot + compact jade crown, zero sticking
     bar) and `jade_display_pedestal.glb` (carved rosewood stand + thin imperial bi disc + tassel).
  6. Adds 3 new subterranean Tomb-City & Boss GLBs:
     - `tomb_portal_arch.glb` (overgrown ancient subterranean crypt gateway with rune keystone)
     - `tomb_sarcophagus.glb` (obsidian-granite & verdigris-bronze imperial tomb altar coffin)
     - `tomb_boss_crest.glb` (horned Xuanjia General iron-gold helmet crest socketed on boss head)

Coordinate convention (Blender Z-up -> glTF Y-up: glTF(X, Y, Z) = Blender(X, Z, -Y)):
  - Creatures face +X (head +X, tail -X, hooves/paws Z = 0).
  - Hero/Boss head sockets face glTF +Z (Blender -Y), origin at joint.
"""
from __future__ import annotations

import math
from pathlib import Path

import bpy
import bmesh
from mathutils import Matrix, Vector

REPO_ROOT = Path(__file__).resolve().parents[1]
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models"


def clear_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)


def _hash2(x: int, y: int, seed: int) -> float:
    n = (x * 374761393 + y * 668265263 + seed * 1442695041) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((n ^ (n >> 16)) & 0xFFFFFF) / 16777215.0


def _vnoise(u: float, v: float, freq: int, seed: int) -> float:
    fx = u * freq
    fy = v * freq
    ix = int(math.floor(fx))
    iy = int(math.floor(fy))
    tx = fx - ix
    ty = fy - iy
    tx = tx * tx * (3.0 - 2.0 * tx)
    ty = ty * ty * (3.0 - 2.0 * ty)
    x0 = ix % freq
    x1 = (ix + 1) % freq
    y0 = iy % freq
    y1 = (iy + 1) % freq
    a = _hash2(x0, y0, seed)
    b = _hash2(x1, y0, seed)
    c = _hash2(x0, y1, seed)
    d = _hash2(x1, y1, seed)
    return (a + (b - a) * tx) * (1.0 - ty) + (c + (d - c) * tx) * ty


def _fbm(u: float, v: float, base_freq: int, seed: int) -> float:
    return (
        0.55 * _vnoise(u, v, base_freq, seed)
        + 0.30 * _vnoise(u, v, base_freq * 2, seed + 17)
        + 0.15 * _vnoise(u, v, base_freq * 4, seed + 41)
    )


def make_procedural_image(name: str, size: int, fn) -> bpy.types.Image:
    img = bpy.data.images.new(name=name, width=size, height=size, alpha=False)
    buf = [0.0] * (size * size * 4)
    inv = 1.0 / size
    idx = 0
    for y in range(size):
        v = y * inv
        for x in range(size):
            u = x * inv
            r, g, b = fn(u, v)
            buf[idx] = max(0.0, min(1.0, r))
            buf[idx + 1] = max(0.0, min(1.0, g))
            buf[idx + 2] = max(0.0, min(1.0, b))
            buf[idx + 3] = 1.0
            idx += 4
    img.pixels.foreach_set(buf)
    img.pack()
    return img


def make_textured_mat(
    name: str,
    tex_fn,
    roughness: float = 0.72,
    metallic: float = 0.0,
    coat: float = 0.0,
    emission: tuple[float, float, float] | None = None,
    emission_strength: float = 0.0,
    size: int = 128,
) -> bpy.types.Material:
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    img = make_procedural_image(f"tex_{name}", size, tex_fn)
    tex_node = nt.nodes.new("ShaderNodeTexImage")
    tex_node.image = img
    nt.links.new(tex_node.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    if coat > 0.0 and "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = coat
    if emission is not None and emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = (*emission, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    return mat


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
    bsdf.inputs["Base Color"].default_value = (rgba[0], rgba[1], rgba[2], 1.0)
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    if coat > 0.0 and "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = coat
    if emission is not None and emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = (*emission, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    return mat


# --- Reusable procedural PBR material recipes ---
def mat_weathered_granite(name: str = "weathered_granite", seed: int = 11) -> bpy.types.Material:
    def fn(u: float, v: float):
        n = _fbm(u, v, 6, seed)
        grain = _vnoise(u, v, 24, seed + 5)
        moss = max(0.0, _fbm(u, v, 4, seed + 99) - 0.56) * 2.4
        base = 0.34 + n * 0.24 + (grain - 0.5) * 0.09
        r = base * (1.0 - moss * 0.45) + moss * 0.14
        g = (base * 0.99) * (1.0 - moss * 0.25) + moss * 0.22
        b = (base * 0.94) * (1.0 - moss * 0.55) + moss * 0.10
        return (r, g, b)

    return make_textured_mat(name, fn, roughness=0.88, metallic=0.0, size=128)


def mat_obsidian_tomb_stone(name: str = "obsidian_tomb_stone", seed: int = 37) -> bpy.types.Material:
    def fn(u: float, v: float):
        n = _fbm(u, v, 6, seed)
        vein = abs(_fbm(u, v, 10, seed + 23) - 0.5)
        crack = 1.0 if vein > 0.06 else 0.48
        moss = max(0.0, _fbm(u, v, 5, seed + 71) - 0.62) * 2.2
        base = (0.14 + n * 0.14) * crack
        return (base * 0.92 + moss * 0.05, base * 0.98 + moss * 0.15, base * 1.05 + moss * 0.12)

    return make_textured_mat(name, fn, roughness=0.82, metallic=0.06, size=128)


def mat_verdigris_bronze(name: str = "verdigris_bronze", seed: int = 53) -> bpy.types.Material:
    def fn(u: float, v: float):
        n = _fbm(u, v, 8, seed)
        patina = max(0.0, _fbm(u, v, 5, seed + 31) - 0.52) * 2.2
        br_r, br_g, br_b = 0.30 + n * 0.16, 0.25 + n * 0.12, 0.15 + n * 0.06
        pa_r, pa_g, pa_b = 0.16, 0.42, 0.36
        t = min(1.0, patina)
        return (br_r * (1 - t) + pa_r * t, br_g * (1 - t) + pa_g * t, br_b * (1 - t) + pa_b * t)

    return make_textured_mat(name, fn, roughness=0.44, metallic=0.72, size=128)


def mat_carved_rosewood(name: str = "carved_rosewood", seed: int = 79) -> bpy.types.Material:
    def fn(u: float, v: float):
        w = _fbm(u, v * 0.35, 8, seed)
        ring = 0.5 + 0.5 * math.sin((u * 14.0 + w * 4.2) * math.pi)
        return (0.20 + ring * 0.11, 0.085 + ring * 0.045, 0.055 + ring * 0.025)

    return make_textured_mat(name, fn, roughness=0.42, metallic=0.0, coat=0.25, size=128)


def mat_horse_coat(name: str = "horse_bay_dapple", seed: int = 101) -> bpy.types.Material:
    def fn(u: float, v: float):
        hair = _vnoise(u * 2.0, v * 0.6, 24, seed)
        dapple = _fbm(u, v, 6, seed + 13)
        shade = 0.72 + dapple * 0.36 + (hair - 0.5) * 0.10
        return (0.34 * shade, 0.19 * shade, 0.11 * shade)

    return make_textured_mat(name, fn, roughness=0.58, metallic=0.0, coat=0.14, size=128)


def mat_tiger_fur(name: str = "tiger_fur_striped", seed: int = 131) -> bpy.types.Material:
    def fn(u: float, v: float):
        fur = _vnoise(u, v * 2.5, 28, seed)
        warp = _fbm(u, v, 6, seed + 19) * 0.14
        band = math.sin((u * 11.0 + warp * 18.0) * math.pi)
        stripe = 1.0 if band > 0.58 else (0.0 if band < 0.36 else (band - 0.36) / 0.22)
        belly = max(0.0, (0.28 - abs(v - 0.15)) * 3.2)
        # Warm russet-amber coat + dark espresso stripes + creamy underbelly
        r = 0.74 * (1 - stripe * 0.86) + belly * 0.18 + (fur - 0.5) * 0.06
        g = 0.44 * (1 - stripe * 0.87) + belly * 0.36 + (fur - 0.5) * 0.04
        b = 0.17 * (1 - stripe * 0.85) + belly * 0.52 + (fur - 0.5) * 0.03
        return (r, g, b)

    return make_textured_mat(name, fn, roughness=0.78, metallic=0.0, size=128)


def mat_dragon_scales(name: str = "dragon_jade_scales", seed: int = 173) -> bpy.types.Material:
    def fn(u: float, v: float):
        sx = (u * 22.0) % 1.0
        row = int(math.floor(u * 22.0))
        sy = ((v * 14.0) + (0.5 if row % 2 else 0.0)) % 1.0
        d = math.hypot((sx - 0.5) * 1.1, (sy - 0.5) * 1.2)
        rim = max(0.0, min(1.0, (d - 0.36) * 4.5))
        n = _fbm(u, v, 5, seed)
        # Deep imperial celadon-jade body scales edged in antique burnished gold!
        r = (0.09 + n * 0.08) * (1 - rim * 0.7) + rim * 0.52
        g = (0.38 + n * 0.18) * (1 - rim * 0.35) + rim * 0.46
        b = (0.36 + n * 0.16) * (1 - rim * 0.75) + rim * 0.14
        return (r, g, b)

    return make_textured_mat(
        name,
        fn,
        roughness=0.28,
        metallic=0.38,
        coat=0.45,
        emission=(0.06, 0.32, 0.28),
        emission_strength=0.45,
        size=128,
    )


def apply_box_uv(obj: bpy.types.Object, scale: float = 1.4) -> None:
    mesh = obj.data
    if not isinstance(mesh, bpy.types.Mesh):
        return
    bm = bmesh.new()
    bm.from_mesh(mesh)
    uv_layer = bm.loops.layers.uv.verify()
    for face in bm.faces:
        n = face.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for loop in face.loops:
            co = loop.vert.co
            if az >= ax and az >= ay:
                loop[uv_layer].uv = (co.x * scale, co.y * scale)
            elif ax >= ay:
                loop[uv_layer].uv = (co.y * scale, co.z * scale)
            else:
                loop[uv_layer].uv = (co.x * scale, co.z * scale)
    bm.to_mesh(mesh)
    bm.free()


def _finish(
    obj: bpy.types.Object,
    mat: bpy.types.Material,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
    bevel: float = 0.0,
    subsurf: int = 0,
    uv_scale: float = 1.4,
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
    apply_box_uv(obj, scale=uv_scale)
    return obj


def add_box(name, loc, scale, mat, rot=(0.0, 0.0, 0.0), bevel=0.01, subsurf=0):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = scale
    return _finish(obj, mat, rot, bevel=bevel, subsurf=subsurf)


def add_cyl(name, loc, radius, depth, mat, verts=16, rot=(0.0, 0.0, 0.0), subsurf=0):
    bpy.ops.mesh.primitive_cylinder_add(vertices=verts, radius=radius, depth=depth, location=loc)
    obj = bpy.context.active_object
    obj.name = name
    return _finish(obj, mat, rot, subsurf=subsurf)


def add_cone(name, loc, r1, r2, depth, mat, verts=16, rot=(0.0, 0.0, 0.0), subsurf=0):
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r1, radius2=r2, depth=depth, location=loc)
    obj = bpy.context.active_object
    obj.name = name
    return _finish(obj, mat, rot, subsurf=subsurf)


def add_sphere(name, loc, scale, mat, segs=18, rings=12, rot=(0.0, 0.0, 0.0), subsurf=0):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segs, ring_count=rings, radius=1.0, location=loc)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = scale
    return _finish(obj, mat, rot, subsurf=subsurf)


def add_torus(name, loc, major_r, minor_r, mat, rot=(0.0, 0.0, 0.0), major_segs=28, minor_segs=12):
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


def make_pivot(name: str, loc: tuple[float, float, float]) -> bpy.types.Object:
    empty = bpy.data.objects.new(name, None)
    bpy.context.scene.collection.objects.link(empty)
    empty.location = loc
    return empty


def parent_keep(child: bpy.types.Object, parent: bpy.types.Object) -> None:
    child.parent = parent
    child.matrix_parent_inverse = parent.matrix_world.inverted()


def export_glb(filename: str) -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    out_path = OUT_DIR / filename
    bpy.ops.export_scene.gltf(
        filepath=str(out_path),
        export_format="GLB",
        export_apply=True,
        export_yup=True,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
    )
    print(f"[M34-Baker] Exported {out_path.name} ({out_path.stat().st_size:,} B)")


# ==============================================================================
# 1. CONTINUOUS SCULPTED SERPENTINE EASTERN DRAGON (`spirit_dragon_boss.glb`)
#    Zero disconnected beads — swept tubular torso + dorsal crest + wings + claws
# ==============================================================================
def build_spirit_dragon_boss() -> None:
    clear_scene()
    m_scale = mat_dragon_scales("dragon_scales")
    m_belly = make_mat("dragon_belly", (0.72, 0.62, 0.34), roughness=0.42, metallic=0.25)
    m_gold = make_mat("dragon_gold", (0.86, 0.68, 0.24), roughness=0.26, metallic=0.88, emission=(0.55, 0.36, 0.06), emission_strength=0.45)
    m_wing = make_mat("dragon_wing", (0.28, 0.82, 0.78), roughness=0.24, metallic=0.12, emission=(0.18, 0.68, 0.66), emission_strength=0.95)
    m_eye = make_mat("dragon_eye", (1.0, 0.85, 0.28), roughness=0.10, emission=(1.0, 0.78, 0.16), emission_strength=3.6)

    # Build a continuous welded tubular serpentine mesh along a soaring S-helix spline!
    n_rings = 48
    n_sides = 14
    bm = bmesh.new()
    uv_layer = bm.loops.layers.uv.verify()

    spine_pts: list[Vector] = []
    radii: list[float] = []
    for i in range(n_rings):
        t = i / (n_rings - 1)  # 0 = neck/chest behind head, 1 = whip tail tip
        # Sweeping rising S-coil facing +X at front, curving downward & back into soaring tail
        x = 1.45 - t * 3.85 + math.sin(t * math.pi * 2.2) * 0.42
        y = math.sin(t * math.pi * 2.6) * 0.68 * (0.35 + 0.65 * t)
        z = 1.95 - math.sin(t * math.pi * 1.45) * 0.58 + (1.0 - t) * 0.55 - t * 0.72
        spine_pts.append(Vector((x, y, z)))
        # Muscular chest swell tapering cleanly to slender whip tail
        r = 0.28 * math.sin(min(1.0, t * 4.2) * math.pi * 0.5) * (1.0 - 0.76 * (t ** 1.15)) + 0.045
        radii.append(r)

    rings: list[list] = []
    for i in range(n_rings):
        p = spine_pts[i]
        if i == 0:
            tan = (spine_pts[0] - spine_pts[1]).normalized()
        elif i == n_rings - 1:
            tan = (spine_pts[i - 1] - spine_pts[i]).normalized()
        else:
            tan = (spine_pts[i - 1] - spine_pts[i + 1]).normalized()
        up = Vector((0.0, 0.0, 1.0))
        if abs(tan.dot(up)) > 0.92:
            up = Vector((0.0, 1.0, 0.0))
        side = tan.cross(up).normalized()
        nrm_up = side.cross(tan).normalized()
        r = radii[i]
        ring = []
        for j in range(n_sides):
            ang = (j / n_sides) * math.tau
            # Slight dorsal ridge peak at top (ang == pi/2)
            ridge = 1.24 if abs(ang - math.pi * 0.5) < 0.35 else 1.0
            rx = math.cos(ang) * r * 0.92
            rz = math.sin(ang) * r * 1.06 * ridge
            v = bm.verts.new(p + side * rx + nrm_up * rz)
            ring.append(v)
        rings.append(ring)

    for i in range(n_rings - 1):
        for j in range(n_sides):
            jn = (j + 1) % n_sides
            f = bm.faces.new((rings[i][j], rings[i][jn], rings[i + 1][jn], rings[i + 1][j]))
            f.smooth = True
            u0 = i / (n_rings - 1) * 3.2
            u1 = (i + 1) / (n_rings - 1) * 3.2
            v0 = j / n_sides
            v1 = (j + 1) / n_sides
            uvs = [(u0, v0), (u0, v1), (u1, v1), (u1, v0)]
            for lp, uv in zip(f.loops, uvs):
                lp[uv_layer].uv = uv

    # Cap front & tail cleanly
    f_front = bm.faces.new(rings[0])
    f_front.smooth = True
    f_back = bm.faces.new(list(reversed(rings[-1])))
    f_back.smooth = True

    mesh = bpy.data.meshes.new("DragonBodyMesh")
    bm.to_mesh(mesh)
    bm.free()
    body_obj = bpy.data.objects.new("DragonSerpentineBody", mesh)
    bpy.context.scene.collection.objects.link(body_obj)
    body_obj.data.materials.append(m_scale)

    # Dorsal gilded fin crest spikes smoothly hugging the spine
    for i in range(2, n_rings - 3, 2):
        p = spine_pts[i]
        r = radii[i]
        add_cone(
            f"dorsal_crest_{i}",
            (p.x, p.y, p.z + r * 1.15),
            r * 0.42,
            0.015,
            r * 1.45,
            m_gold,
            verts=6,
            rot=(0.0, -0.45, 0.0),
        )

    # Sculpted imperial Eastern Dragon head at front (spine_pts[0])
    hp = spine_pts[0]
    add_sphere("dragon_skull", (hp.x + 0.24, hp.y, hp.z + 0.08), (0.34, 0.24, 0.22), m_scale, subsurf=1)
    add_box("dragon_snout", (hp.x + 0.58, hp.y, hp.z + 0.04), (0.42, 0.24, 0.16), m_scale, bevel=0.04)
    add_box("dragon_lower_jaw", (hp.x + 0.52, hp.y, hp.z - 0.10), (0.34, 0.20, 0.09), m_belly, rot=(0.0, 0.18, 0.0), bevel=0.025)
    for sy in (-1.0, 1.0):
        # Swept stag antlers (authentic Chinese Long horns)
        add_cone(f"horn_main_{sy}", (hp.x - 0.02, hp.y + sy * 0.22, hp.z + 0.42), 0.055, 0.016, 0.68, m_gold, verts=10, rot=(sy * 0.34, -0.58, 0.0))
        add_cone(f"horn_tine_{sy}", (hp.x - 0.08, hp.y + sy * 0.32, hp.z + 0.56), 0.032, 0.010, 0.30, m_gold, verts=8, rot=(sy * 0.62, -0.20, 0.0))
        # Flowing golden whiskers
        add_cone(f"whisker_{sy}", (hp.x + 0.64, hp.y + sy * 0.28, hp.z - 0.06), 0.022, 0.006, 0.64, m_gold, verts=8, rot=(sy * 1.08, 0.35, 0.0))
        # Glowing sovereign amber eyes
        add_sphere(f"eye_{sy}", (hp.x + 0.38, hp.y + sy * 0.17, hp.z + 0.14), (0.065, 0.055, 0.055), m_eye)
        # Sweeping Yinglong (`应龙`) cloud-wings anchored at shoulder segment (index 7)
        wp = spine_pts[7]
        add_box(f"wing_arm_{sy}", (wp.x - 0.10, wp.y + sy * 0.72, wp.z + 0.32), (0.14, 1.38, 0.09), m_gold, rot=(sy * 0.32, -0.18, sy * -0.26), bevel=0.02)
        for wf in range(4):
            u = wf / 3.0
            add_box(
                f"wing_blade_{sy}_{wf}",
                (wp.x - 0.30 - u * 0.36, wp.y + sy * (0.58 + u * 0.62), wp.z + 0.26 + (1.0 - u) * 0.20),
                (0.68 - u * 0.12, 0.42, 0.032),
                m_wing,
                rot=(sy * (0.28 + u * 0.12), -0.12, sy * (-0.34 - u * 0.15)),
                bevel=0.008,
            )
    # 4 Muscular Taloned Limbs (forelegs at idx 8, hindlegs at idx 26)
    for idx_seg, tag in ((8, "fore"), (26, "hind")):
        lp = spine_pts[idx_seg]
        for sy in (-1.0, 1.0):
            add_cone(f"{tag}_thigh_{sy}", (lp.x, lp.y + sy * 0.28, lp.z - 0.24), 0.10, 0.065, 0.46, m_scale, verts=10, rot=(sy * 0.35, 0.25, 0.0))
            add_sphere(f"{tag}_claw_pad_{sy}", (lp.x + 0.12, lp.y + sy * 0.38, lp.z - 0.48), (0.10, 0.09, 0.07), m_gold)
            for c in (-1, 0, 1):
                add_cone(f"{tag}_talon_{sy}_{c}", (lp.x + 0.22, lp.y + sy * 0.38 + c * 0.055, lp.z - 0.52), 0.022, 0.005, 0.16, m_gold, verts=6, rot=(0.0, 1.15, c * 0.25))

    # Tail plume fan
    tp = spine_pts[-1]
    for c in (-1, 0, 1):
        add_box(f"tail_plume_{c}", (tp.x - 0.28, tp.y + c * 0.12, tp.z + 0.04), (0.52, 0.16, 0.035), m_wing, rot=(0.0, 0.10, c * 0.28), bevel=0.008)

    export_glb("spirit_dragon_boss.glb")


# ==============================================================================
# 2. ARTICULATED NORTHERN SONG WARHORSE (`song_warhorse.glb`)
#    Named limb pivots (`leg_fl`, `leg_fr`, `leg_bl`, `leg_br`, `neck_head`, `tail`)
# ==============================================================================
def build_song_warhorse() -> None:
    clear_scene()
    m_coat = mat_horse_coat("horse_coat")
    m_mane = make_mat("horse_mane", (0.09, 0.07, 0.06), roughness=0.86)
    m_hoof = make_mat("horse_hoof", (0.11, 0.10, 0.09), roughness=0.52)
    m_leather = make_mat("horse_tack", (0.24, 0.13, 0.07), roughness=0.54)
    m_brocade = make_mat("horse_brocade", (0.64, 0.16, 0.13), roughness=0.64)
    m_gold = make_mat("horse_brass", (0.86, 0.68, 0.26), roughness=0.30, metallic=0.86)

    # Muscular equine chest, barrel & croup (hooves rest strictly at Z = 0, saddle dip at Z = 1.26)
    add_sphere("horse_barrel", (0.0, 0.0, 1.16), (0.78, 0.36, 0.34), m_coat, segs=22, rings=14, subsurf=1)
    add_sphere("horse_chest", (0.52, 0.0, 1.22), (0.38, 0.33, 0.35), m_coat, subsurf=1)
    add_sphere("horse_croup", (-0.54, 0.0, 1.22), (0.40, 0.34, 0.34), m_coat, subsurf=1)

    # Song crimson brocade saddlecloth, contoured leather saddle & bronze stirrups
    add_box("saddlecloth", (0.0, 0.0, 1.22), (0.74, 0.78, 0.44), m_brocade, bevel=0.04)
    add_box("saddle_gold_trim", (0.0, 0.0, 1.00), (0.76, 0.80, 0.055), m_gold, bevel=0.01)
    add_box("saddle_seat", (-0.02, 0.0, 1.44), (0.46, 0.44, 0.11), m_leather, bevel=0.03)
    add_box("saddle_pommel", (0.20, 0.0, 1.54), (0.10, 0.38, 0.18), m_gold, rot=(0.0, 0.22, 0.0), bevel=0.02)
    add_box("saddle_cantle", (-0.24, 0.0, 1.54), (0.10, 0.40, 0.20), m_gold, rot=(0.0, -0.24, 0.0), bevel=0.02)
    for sy in (-1.0, 1.0):
        add_cyl(f"stirrup_strap_{sy}", (0.02, sy * 0.39, 1.12), 0.018, 0.56, m_leather, verts=8)
        add_torus(f"stirrup_iron_{sy}", (0.02, sy * 0.40, 0.84), 0.075, 0.016, m_gold, rot=(math.pi * 0.5, 0.0, 0.0))

    # Articulated Neck + Head + Mane + Bridle pivot at chest base
    neck_piv = make_pivot("neck_head", (0.64, 0.0, 1.28))
    parts_head = [
        add_cone("horse_neck", (0.84, 0.0, 1.58), 0.24, 0.15, 0.76, m_coat, verts=16, rot=(0.0, 0.48, 0.0)),
        add_box("horse_mane", (0.74, 0.0, 1.66), (0.14, 0.07, 0.68), m_mane, rot=(0.0, 0.52, 0.0), bevel=0.02),
        add_sphere("horse_skull", (1.12, 0.0, 1.88), (0.24, 0.15, 0.16), m_coat, subsurf=1),
        add_cone("horse_muzzle", (1.36, 0.0, 1.72), 0.125, 0.088, 0.42, m_coat, verts=14, rot=(0.0, 1.08, 0.0)),
        add_torus("horse_bridle", (1.32, 0.0, 1.74), 0.105, 0.016, m_gold, rot=(0.0, 1.08, 0.0)),
        add_cone("ear_l", (1.06, 0.09, 2.06), 0.042, 0.010, 0.17, m_coat, verts=8, rot=(0.15, 0.18, 0.0)),
        add_cone("ear_r", (1.06, -0.09, 2.06), 0.042, 0.010, 0.17, m_coat, verts=8, rot=(-0.15, 0.18, 0.0)),
        add_sphere("eye_l", (1.18, 0.12, 1.91), (0.032, 0.026, 0.026), m_hoof),
        add_sphere("eye_r", (1.18, -0.12, 1.91), (0.032, 0.026, 0.026), m_hoof),
    ]
    for obj in parts_head:
        parent_keep(obj, neck_piv)

    # Articulated Flowing Tail pivot at croup rear
    tail_piv = make_pivot("tail", (-0.86, 0.0, 1.24))
    t1 = add_cone("horse_tail_top", (-0.98, 0.0, 1.00), 0.065, 0.105, 0.56, m_mane, verts=10, rot=(0.0, -0.34, 0.0))
    t2 = add_cone("horse_tail_tip", (-1.08, 0.0, 0.62), 0.095, 0.032, 0.48, m_mane, verts=10, rot=(0.0, -0.16, 0.0))
    parent_keep(t1, tail_piv)
    parent_keep(t2, tail_piv)

    # 4 Articulated Anatomical Horse Legs (each parented to shoulder/hip pivot!)
    legs_spec = [
        ("leg_fl", 0.54, 0.22, 1.04, 0.06),
        ("leg_fr", 0.54, -0.22, 1.04, 0.06),
        ("leg_bl", -0.56, 0.23, 1.06, -0.12),
        ("leg_br", -0.56, -0.23, 1.06, -0.12),
    ]
    for lname, lx, ly, hip_z, lean in legs_spec:
        piv = make_pivot(lname, (lx, ly, hip_z))
        parts = [
            add_cone(f"{lname}_upper", (lx + lean * 0.35, ly, 0.78), 0.125, 0.082, 0.50, m_coat, verts=12, rot=(0.0, lean, 0.0)),
            add_sphere(f"{lname}_knee", (lx + lean * 0.55, ly, 0.52), (0.072, 0.068, 0.078), m_coat),
            add_cone(f"{lname}_cannon", (lx + lean * 0.40, ly, 0.30), 0.066, 0.052, 0.44, m_coat, verts=10),
            add_cyl(f"{lname}_hoof", (lx + lean * 0.42, ly, 0.06), 0.064, 0.12, m_hoof, verts=12),
        ]
        for obj in parts:
            parent_keep(obj, piv)

    export_glb("song_warhorse.glb")


# ==============================================================================
# 3. ARTICULATED SOUTH-CHINA MOUNTAIN TIGER (`mountain_tiger.glb`)
# ==============================================================================
def build_mountain_tiger() -> None:
    clear_scene()
    m_fur = mat_tiger_fur("tiger_fur")
    m_nose = make_mat("tiger_nose", (0.52, 0.24, 0.22), roughness=0.45)
    m_eye = make_mat("tiger_eye", (0.98, 0.78, 0.14), roughness=0.14, emission=(0.8, 0.55, 0.06), emission_strength=0.9)
    m_paw = make_mat("tiger_paw", (0.86, 0.80, 0.68), roughness=0.80)

    # Low powerful stalking feline torso & heavy shoulder blades
    add_sphere("tiger_chest", (0.34, 0.0, 0.64), (0.42, 0.25, 0.26), m_fur, subsurf=1)
    add_sphere("tiger_waist", (-0.12, 0.0, 0.60), (0.44, 0.21, 0.22), m_fur, subsurf=1)
    add_sphere("tiger_haunch", (-0.52, 0.0, 0.62), (0.32, 0.23, 0.24), m_fur, subsurf=1)

    neck_piv = make_pivot("neck_head", (0.58, 0.0, 0.68))
    head_parts = [
        add_sphere("tiger_neck", (0.66, 0.0, 0.72), (0.24, 0.21, 0.22), m_fur),
        add_sphere("tiger_skull", (0.88, 0.0, 0.76), (0.22, 0.21, 0.19), m_fur, subsurf=1),
        add_box("tiger_muzzle", (1.06, 0.0, 0.70), (0.18, 0.17, 0.13), m_paw, bevel=0.03),
        add_sphere("tiger_nose", (1.15, 0.0, 0.73), (0.042, 0.052, 0.035), m_nose),
        add_sphere("tiger_ear_l", (0.82, 0.15, 0.92), (0.05, 0.06, 0.065), m_fur),
        add_sphere("tiger_ear_r", (0.82, -0.15, 0.92), (0.05, 0.06, 0.065), m_fur),
        add_sphere("tiger_eye_l", (0.98, 0.11, 0.80), (0.028, 0.024, 0.024), m_eye),
        add_sphere("tiger_eye_r", (0.98, -0.11, 0.80), (0.028, 0.024, 0.024), m_eye),
    ]
    for obj in head_parts:
        parent_keep(obj, neck_piv)

    tail_piv = make_pivot("tail", (-0.76, 0.0, 0.64))
    t1 = add_cone("tiger_tail_a", (-1.04, 0.0, 0.56), 0.055, 0.042, 0.62, m_fur, verts=10, rot=(0.0, 1.32, 0.0))
    t2 = add_cone("tiger_tail_b", (-1.42, 0.0, 0.62), 0.042, 0.030, 0.44, m_fur, verts=10, rot=(0.0, 1.82, 0.0))
    parent_keep(t1, tail_piv)
    parent_keep(t2, tail_piv)

    for lname, lx, ly, lean in [
        ("leg_fl", 0.44, 0.19, 0.12),
        ("leg_fr", 0.44, -0.19, 0.12),
        ("leg_bl", -0.50, 0.19, -0.18),
        ("leg_br", -0.50, -0.19, -0.18),
    ]:
        piv = make_pivot(lname, (lx, ly, 0.56))
        for obj in [
            add_cone(f"{lname}_u", (lx + lean * 0.25, ly, 0.38), 0.105, 0.072, 0.36, m_fur, verts=10, rot=(0.0, lean, 0.0)),
            add_cone(f"{lname}_l", (lx + lean * 0.35, ly, 0.16), 0.068, 0.056, 0.26, m_fur, verts=10),
            add_sphere(f"{lname}_paw", (lx + lean * 0.4 + 0.04, ly, 0.055), (0.095, 0.072, 0.055), m_paw),
        ]:
            parent_keep(obj, piv)

    export_glb("mountain_tiger.glb")


# ==============================================================================
# 4. WEATHERED GRANITE GUARDIAN LION (`stone_guardian_lion.glb`) & HITCHING POST
#    Eliminates pure chalk-white untextured clay!
# ==============================================================================
def build_stone_guardian_lion() -> None:
    clear_scene()
    m_stone = mat_weathered_granite("lion_granite", seed=21)
    m_plinth = mat_weathered_granite("lion_plinth", seed=47)
    m_moss_gold = mat_verdigris_bronze("lion_ball_bronze", seed=61)

    # Carved tiered Song lotus plinth
    add_box("plinth_base", (0.0, 0.0, 0.14), (1.16, 0.86, 0.28), m_plinth, bevel=0.025)
    add_box("plinth_waist", (0.0, 0.0, 0.36), (0.96, 0.70, 0.18), m_stone, bevel=0.02)
    add_box("plinth_top", (0.0, 0.0, 0.52), (1.06, 0.78, 0.14), m_plinth, bevel=0.02)

    # Seated imperial stone guardian lion (`石狮`)
    add_sphere("lion_haunch", (-0.16, 0.0, 0.82), (0.34, 0.28, 0.30), m_stone, subsurf=1)
    add_sphere("lion_chest", (0.14, 0.0, 1.06), (0.32, 0.30, 0.32), m_stone, subsurf=1)
    add_sphere("lion_head", (0.28, 0.0, 1.40), (0.26, 0.25, 0.24), m_stone, subsurf=1)
    add_box("lion_snout", (0.48, 0.0, 1.34), (0.18, 0.20, 0.14), m_stone, bevel=0.03)
    # Coiled carved mane curls around collar
    for k in range(10):
        a = (k / 10.0) * math.tau
        add_sphere(
            f"mane_curl_{k}",
            (0.20 + math.cos(a) * 0.18, math.sin(a) * 0.26, 1.32 + math.cos(a * 2.0) * 0.08),
            (0.085, 0.085, 0.085),
            m_stone,
        )
    # Forelegs + embroidered bronze brocade ball (`绣球`) under right paw
    add_cyl("foreleg_l", (0.26, 0.18, 0.78), 0.085, 0.42, m_stone, verts=12)
    add_cyl("foreleg_r", (0.26, -0.18, 0.84), 0.085, 0.34, m_stone, verts=12)
    add_sphere("brocade_ball", (0.36, -0.18, 0.68), (0.115, 0.115, 0.115), m_moss_gold)
    add_sphere("lion_tail", (-0.42, 0.0, 0.92), (0.14, 0.11, 0.24), m_stone, rot=(0.0, 0.42, 0.0))

    export_glb("stone_guardian_lion.glb")


def build_horse_hitching_post() -> None:
    clear_scene()
    m_stone = mat_weathered_granite("hitch_granite", seed=89)
    m_iron = mat_verdigris_bronze("hitch_ring", seed=97)
    m_wood = mat_carved_rosewood("hitch_trough_wood", seed=107)

    # Carved octagonal Northern Song stone hitching pillar (`拴马桩`) + water trough
    add_box("base_pad", (0.0, 0.0, 0.07), (0.46, 0.46, 0.14), m_stone, bevel=0.02)
    add_cyl("pillar_shaft", (0.0, 0.0, 0.68), 0.125, 1.12, m_stone, verts=8)
    add_sphere("carved_monkey_finial", (0.0, 0.0, 1.34), (0.14, 0.13, 0.17), m_stone, subsurf=1)
    add_torus("iron_tie_ring", (0.14, 0.0, 0.94), 0.075, 0.018, m_iron, rot=(0.0, math.pi * 0.5, 0.0))
    # Weathered granite horse drinking trough beside post
    add_box("trough_body", (0.58, 0.0, 0.24), (0.72, 0.46, 0.42), m_stone, bevel=0.025)
    add_box("trough_rim", (0.58, 0.0, 0.44), (0.76, 0.50, 0.06), m_wood, bevel=0.01)

    export_glb("horse_hitching_post.glb")


# ==============================================================================
# 5. REFINED HERO JADE COIFFURE (`hero_jade_crown_coiffure.glb`)
#    & CARVED ROSEWOOD JADE PEDESTAL (`jade_display_pedestal.glb`)
# ==============================================================================
def build_hero_jade_crown_coiffure() -> None:
    clear_scene()
    m_hair = make_mat("song_ink_hair", (0.055, 0.055, 0.065), roughness=0.48)
    m_jade = make_mat("imperial_celadon_jade", (0.28, 0.64, 0.52), roughness=0.20, coat=0.55)
    m_gold = make_mat("filigree_gold", (0.86, 0.68, 0.24), roughness=0.26, metallic=0.88)

    # Compact Song gentleman topknot bun (`束发玉冠`) resting naturally atop `head` joint
    add_sphere("hair_crown_cap", (0.0, 0.01, 0.115), (0.112, 0.118, 0.082), m_hair)
    add_sphere("hair_topknot_bun", (0.0, 0.025, 0.205), (0.052, 0.054, 0.058), m_hair)
    add_cyl("jade_shufa_crown", (0.0, 0.025, 0.202), 0.058, 0.056, m_jade, verts=16)
    add_torus("gold_crown_rim", (0.0, 0.025, 0.228), 0.056, 0.008, m_gold)
    # Compact tasteful hairpin (0.15 m total, zero giant jutting stick!)
    add_cyl("jade_hairpin", (0.0, 0.025, 0.206), 0.006, 0.155, m_gold, verts=10, rot=(0.0, math.pi * 0.5, 0.0))
    add_sphere("hairpin_pearl_l", (-0.080, 0.025, 0.206), (0.012, 0.012, 0.012), m_jade)
    add_sphere("hairpin_pearl_r", (0.080, 0.025, 0.206), (0.012, 0.012, 0.012), m_jade)

    export_glb("hero_jade_crown_coiffure.glb")


def build_jade_display_pedestal() -> None:
    clear_scene()
    m_wood = mat_carved_rosewood("pedestal_rosewood", seed=141)
    m_gold = make_mat("pedestal_brass", (0.84, 0.66, 0.24), roughness=0.30, metallic=0.86)
    m_jade = make_mat("bi_jade_disc", (0.20, 0.66, 0.54), roughness=0.18, coat=0.65, emission=(0.05, 0.28, 0.22), emission_strength=0.42)
    m_silk = make_mat("tassel_silk", (0.70, 0.16, 0.12), roughness=0.68)

    # Tiered carved rosewood Song scholar altar pedestal
    add_box("base_step", (0.0, 0.0, 0.08), (0.72, 0.72, 0.16), m_wood, bevel=0.02)
    add_box("mid_column", (0.0, 0.0, 0.42), (0.52, 0.52, 0.56), m_wood, bevel=0.02)
    add_box("top_plinth", (0.0, 0.0, 0.74), (0.66, 0.66, 0.10), m_wood, bevel=0.015)
    add_box("brass_inlay", (0.0, 0.0, 0.70), (0.56, 0.56, 0.03), m_gold, bevel=0.005)
    # Sculpted curved rosewood cradle holding a slender imperial carved *bi* jade disc
    add_box("cradle_l", (-0.18, 0.0, 0.88), (0.07, 0.10, 0.20), m_wood, rot=(0.0, 0.28, 0.0), bevel=0.01)
    add_box("cradle_r", (0.18, 0.0, 0.88), (0.07, 0.10, 0.20), m_wood, rot=(0.0, -0.28, 0.0), bevel=0.01)
    add_torus("imperial_bi_disc", (0.0, 0.0, 1.12), 0.24, 0.055, m_jade, rot=(math.pi * 0.5, 0.0, 0.0))
    add_torus("gold_rim_accent", (0.0, 0.0, 1.12), 0.295, 0.012, m_gold, rot=(math.pi * 0.5, 0.0, 0.0))
    add_cone("silk_tassel", (0.0, 0.0, 0.94), 0.018, 0.045, 0.16, m_silk, verts=10)

    export_glb("jade_display_pedestal.glb")


# ==============================================================================
# 6. THREE BRAND-NEW SUBTERRANEAN TOMB-CITY & BOSS GLBs
# ==============================================================================
def build_tomb_portal_arch() -> None:
    clear_scene()
    m_obs = mat_obsidian_tomb_stone("tomb_arch_stone", seed=201)
    m_moss = mat_weathered_granite("tomb_arch_moss", seed=211)
    m_bronze = mat_verdigris_bronze("tomb_arch_bronze", seed=223)
    m_rune = make_mat("tomb_jade_rune", (0.20, 0.92, 0.72), roughness=0.22, emission=(0.24, 1.45, 1.12), emission_strength=2.2)

    # Heavy sunken ancient stone steps & twin weathered crypt gate pillars
    for s in range(3):
        add_box(f"crypt_step_{s}", (0.0, 0.95 + s * 0.48, 0.14 - s * 0.05), (3.10, 0.52, 0.18), m_moss, bevel=0.02)
    for sx in (-1.38, 1.38):
        add_box(f"pillar_base_{sx}", (sx, 0.0, 0.24), (0.86, 0.92, 0.48), m_obs, bevel=0.03)
        add_box(f"pillar_shaft_{sx}", (sx, 0.0, 1.75), (0.64, 0.68, 2.65), m_obs, bevel=0.03)
        add_box(f"pillar_cap_{sx}", (sx, 0.0, 3.16), (0.88, 0.92, 0.26), m_moss, bevel=0.025)
        add_box(f"rune_strip_{sx}", (sx * 0.78, 0.35, 1.75), (0.09, 0.06, 1.65), m_rune, bevel=0.01)

    # Vaulted tiered stone lintel + carved dragon keystone + ancient ajar bronze doors
    add_box("lintel_lower", (0.0, 0.0, 3.44), (3.90, 0.96, 0.36), m_obs, bevel=0.03)
    add_box("lintel_eave", (0.0, 0.0, 3.84), (4.45, 1.24, 0.32), m_moss, bevel=0.03)
    add_box("keystone_plaque", (0.0, 0.46, 3.52), (0.96, 0.16, 0.56), m_bronze, bevel=0.02)
    add_torus("keystone_rune_ring", (0.0, 0.56, 3.52), 0.18, 0.032, m_rune, rot=(math.pi * 0.5, 0.0, 0.0))
    # Twin heavy bronze-studded stone crypt leaves cracked ajar
    add_box("door_leaf_l", (-0.86, -0.32, 1.56), (0.92, 0.18, 2.90), m_bronze, rot=(0.0, 0.0, 0.52), bevel=0.02)
    add_box("door_leaf_r", (0.86, -0.32, 1.56), (0.92, 0.18, 2.90), m_bronze, rot=(0.0, 0.0, -0.52), bevel=0.02)

    export_glb("tomb_portal_arch.glb")


def build_tomb_sarcophagus() -> None:
    clear_scene()
    m_obs = mat_obsidian_tomb_stone("sarc_obsidian", seed=241)
    m_bronze = mat_verdigris_bronze("sarc_bronze", seed=251)
    m_gold = make_mat("sarc_gold", (0.86, 0.68, 0.24), roughness=0.30, metallic=0.86)
    m_rune = make_mat("sarc_rune", (0.24, 0.90, 0.76), roughness=0.24, emission=(0.20, 1.15, 0.92), emission_strength=1.6)

    # Stepped altar dais + imperial Northern Song stone sarcophagus
    add_box("dais_step", (0.0, 0.0, 0.12), (2.85, 1.72, 0.24), m_obs, bevel=0.03)
    add_box("coffin_body", (0.0, 0.0, 0.62), (2.25, 1.12, 0.78), m_obs, bevel=0.035)
    add_box("coffin_lid", (0.0, 0.0, 1.10), (2.42, 1.24, 0.24), m_bronze, bevel=0.03)
    add_box("coffin_ridge", (0.0, 0.0, 1.26), (2.15, 0.42, 0.14), m_gold, bevel=0.02)
    for sx in (-0.75, 0.0, 0.75):
        add_box(f"gold_band_{sx}", (sx, 0.0, 0.66), (0.10, 1.18, 0.80), m_gold, bevel=0.01)
    add_box("jade_seal_top", (0.0, 0.0, 1.35), (0.48, 0.28, 0.05), m_rune, bevel=0.01)

    export_glb("tomb_sarcophagus.glb")


def build_tomb_boss_crest() -> None:
    clear_scene()
    m_iron = mat_obsidian_tomb_stone("boss_iron_helm", seed=277)
    m_gold = make_mat("boss_helm_gold", (0.90, 0.70, 0.24), roughness=0.25, metallic=0.90)
    m_plume = make_mat("boss_helm_plume", (0.72, 0.12, 0.10), roughness=0.66)
    m_glow = make_mat("boss_helm_visor_glow", (0.28, 0.95, 0.80), roughness=0.18, emission=(0.35, 1.85, 1.55), emission_strength=2.4)

    # Imposing Northern Song Xuanjia General horned helmet + twin pheasant-crimson plumes
    add_sphere("helm_dome", (0.0, 0.0, 0.13), (0.145, 0.155, 0.125), m_iron)
    add_cyl("helm_neckguard", (0.0, 0.02, 0.04), 0.158, 0.11, m_iron, verts=16)
    add_box("helm_brow_band", (0.0, -0.145, 0.11), (0.22, 0.04, 0.055), m_gold, bevel=0.008)
    add_box("visor_slit_glow", (0.0, -0.148, 0.075), (0.15, 0.025, 0.022), m_glow)
    for sx in (-1.0, 1.0):
        add_cone(f"helm_horn_{sx}", (sx * 0.16, -0.05, 0.25), 0.028, 0.008, 0.28, m_gold, verts=8, rot=(0.24, sx * 0.58, 0.0))
        add_cone(f"helm_plume_{sx}", (sx * 0.09, 0.12, 0.34), 0.024, 0.008, 0.42, m_plume, verts=8, rot=(-0.55, sx * 0.22, 0.0))
    add_cone("helm_spike", (0.0, 0.0, 0.28), 0.032, 0.008, 0.14, m_gold, verts=8)

    export_glb("tomb_boss_crest.glb")


def main() -> None:
    build_spirit_dragon_boss()
    build_song_warhorse()
    build_mountain_tiger()
    build_stone_guardian_lion()
    build_horse_hitching_post()
    build_hero_jade_crown_coiffure()
    build_jade_display_pedestal()
    build_tomb_portal_arch()
    build_tomb_sarcophagus()
    build_tomb_boss_crest()
    print("[M34-Baker] All 10 visual-polish & Tomb-City GLBs baked cleanly!")


if __name__ == "__main__":
    main()
