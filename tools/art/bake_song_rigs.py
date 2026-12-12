"""Headless Blender 5.3.0 exporter for the sculpted Northern Song humanoid skeletal rig
(`rust/assets/models/rig_humanoid_song.glb`):
- 15-bone Armature (facing `-Y` in Blender => `+Z` in glTF/Bevy Y-up; right side `-X`, left `+X`,
  flowing split cloak draped at `+Y` => `-Z` behind the actor).
- Smooth-weighted lofted Song *xia* robe anatomy across 6 named materials (`SongRobe`, `SongCloak`,
  `SongSash`, `SongTrim`, `SongBoots`, `SongSkin`) so Bevy can tint any modular sect uniform cleanly
  per material slot at runtime without duplicating meshes.
- 5 baked NLA clips (`idle`, `run`, `slash`, `cast_ultimate`, `dash`).

NOTE: Do NOT pass the exported skinned GLB through `gltfpack`, which strips or quantizes joints.
All temp and user config paths must stay on `E:\\tmp\\jianghu`.
"""

import json
import math
import os
import struct
import sys

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

OUT_PATH = (
    sys.argv[sys.argv.index("--") + 1]
    if "--" in sys.argv
    else r"E:\Documents\Dev\Jianghu\rust\assets\models\rig_humanoid_song.glb"
)


def reset_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def make_material(name, rgba, roughness=0.72, metallic=0.0):
    mat = bpy.data.materials.new(name)
    bsdf = mat.node_tree.nodes.get("Principled BSDF") if mat.node_tree else None
    if bsdf:
        bsdf.inputs["Base Color"].default_value = rgba
        bsdf.inputs["Roughness"].default_value = roughness
        bsdf.inputs["Metallic"].default_value = metallic
    else:
        mat.diffuse_color = rgba
        mat.roughness = roughness
        mat.metallic = metallic
    return mat


def build_armature():
    arm_data = bpy.data.armatures.new("SongHumanoidRig")
    arm_obj = bpy.data.objects.new("rig_humanoid_song", arm_data)
    bpy.context.collection.objects.link(arm_obj)
    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.object.mode_set(mode="EDIT")
    eb = arm_data.edit_bones

    # Character faces `-Y` (forward). Character RIGHT is `-X`, LEFT is `+X`, back is `+Y`.
    specs = [
        ("root", None, (0.0, 0.0, 0.0), (0.0, 0.0, 0.16)),
        ("pelvis", "root", (0.0, 0.0, 0.80), (0.0, 0.0, 0.96)),
        ("spine", "pelvis", (0.0, 0.0, 0.96), (0.0, 0.0, 1.18)),
        ("chest", "spine", (0.0, 0.0, 1.18), (0.0, 0.0, 1.41)),
        ("head", "chest", (0.0, 0.0, 1.41), (0.0, 0.0, 1.72)),
        ("upper_arm_r", "chest", (-0.23, 0.01, 1.35), (-0.43, -0.02, 1.12)),
        ("forearm_r", "upper_arm_r", (-0.43, -0.02, 1.12), (-0.50, -0.18, 0.88)),
        ("upper_arm_l", "chest", (0.23, 0.01, 1.35), (0.43, -0.02, 1.12)),
        ("forearm_l", "upper_arm_l", (0.43, -0.02, 1.12), (0.48, -0.14, 0.88)),
        ("thigh_r", "pelvis", (-0.125, 0.0, 0.80), (-0.135, -0.01, 0.43)),
        ("shin_r", "thigh_r", (-0.135, -0.01, 0.43), (-0.135, 0.01, 0.06)),
        ("thigh_l", "pelvis", (0.125, 0.0, 0.80), (0.135, -0.01, 0.43)),
        ("shin_l", "thigh_l", (0.135, -0.01, 0.43), (0.135, 0.01, 0.06)),
        ("cloak_top", "chest", (0.0, 0.165, 1.35), (0.0, 0.25, 0.86)),
        ("cloak_hem", "cloak_top", (0.0, 0.25, 0.86), (0.0, 0.36, 0.30)),
    ]
    created = {}
    for name, parent, head, tail in specs:
        b = eb.new(name)
        b.head = Vector(head)
        b.tail = Vector(tail)
        if parent:
            b.parent = created[parent]
        created[name] = b
    bpy.ops.object.mode_set(mode="OBJECT")
    return arm_obj


def add_loft(name, rings, segs, mat, weight_fn, cap_ends=True):
    """Creates a smooth-shaded lofted elliptical tube with per-vertex bone blend weights.
    Each ring is `(cx, cy, z, rx, ry, pleat_amp)`.
    """
    mesh = bpy.data.meshes.new(name)
    bm = bmesh.new()
    vert_rings = []
    for cx, cy, z, rx, ry, pleat in rings:
        ring_vs = []
        for s in range(segs):
            a = (s / segs) * math.tau
            rip = 1.0 + pleat * math.cos(a * 6.0)
            x = cx + math.cos(a) * rx * rip
            y = cy + math.sin(a) * ry * rip
            ring_vs.append(bm.verts.new((x, y, z)))
        vert_rings.append(ring_vs)
    for r in range(len(vert_rings) - 1):
        r0 = vert_rings[r]
        r1 = vert_rings[r + 1]
        for s in range(segs):
            sn = (s + 1) % segs
            bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
    if cap_ends and len(vert_rings) >= 2:
        bm.faces.new(list(reversed(vert_rings[0])))
        bm.faces.new(vert_rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.smooth = True
    bm.to_mesh(mesh)
    bm.free()

    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    obj.data.materials.append(mat)
    groups = {}
    for v in mesh.vertices:
        weights = weight_fn(v.co)
        total = sum(weights.values())
        if total <= 1e-6:
            continue
        for bname, w in weights.items():
            nw = w / total
            if nw < 0.005:
                continue
            vg = groups.get(bname)
            if vg is None:
                vg = obj.vertex_groups.new(name=bname)
                groups[bname] = vg
            vg.add([v.index], nw, "REPLACE")
    return obj


def add_ribbon_panel(name, rows, cols, mat, point_fn, weight_fn):
    """Creates a thick sculpted double-sided cloth sheet (draped cloak or waist sash ribbon)."""
    mesh = bpy.data.meshes.new(name)
    bm = bmesh.new()
    front = []
    back = []
    for r in range(rows):
        v_t = r / max(rows - 1, 1)
        rf = []
        rb = []
        for c in range(cols):
            u_t = (c / max(cols - 1, 1)) * 2.0 - 1.0
            pos, thick = point_fn(u_t, v_t)
            rf.append(bm.verts.new(pos - Vector((0.0, thick * 0.5, 0.0))))
            rb.append(bm.verts.new(pos + Vector((0.0, thick * 0.5, 0.0))))
        front.append(rf)
        back.append(rb)
    for r in range(rows - 1):
        for c in range(cols - 1):
            bm.faces.new((front[r][c], front[r][c + 1], front[r + 1][c + 1], front[r + 1][c]))
            bm.faces.new((back[r][c], back[r + 1][c], back[r + 1][c + 1], back[r][c + 1]))
    # Stitch outer edges so the drape catches clean silhouettes without hairline seams
    for c in range(cols - 1):
        bm.faces.new((front[0][c], back[0][c], back[0][c + 1], front[0][c + 1]))
        bm.faces.new((front[-1][c], front[-1][c + 1], back[-1][c + 1], back[-1][c]))
    for r in range(rows - 1):
        bm.faces.new((front[r][0], front[r + 1][0], back[r + 1][0], back[r][0]))
        bm.faces.new((front[r][-1], back[r][-1], back[r + 1][-1], front[r + 1][-1]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.smooth = True
    bm.to_mesh(mesh)
    bm.free()

    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    obj.data.materials.append(mat)
    groups = {}
    for v in mesh.vertices:
        weights = weight_fn(v.co)
        total = sum(weights.values())
        if total <= 1e-6:
            continue
        for bname, w in weights.items():
            nw = w / total
            if nw < 0.005:
                continue
            vg = groups.get(bname)
            if vg is None:
                vg = obj.vertex_groups.new(name=bname)
                groups[bname] = vg
            vg.add([v.index], nw, "REPLACE")
    return obj


def add_limb_loft(name, p0, p1, p2, radii, segs, mat, b_upper, b_lower, sleeve_drop=0.0):
    """Smoothly lofts a 2-bone limb chain from shoulder/hip -> elbow/knee -> wrist/ankle."""
    mesh = bpy.data.meshes.new(name)
    bm = bmesh.new()
    v0, v1, v2 = Vector(p0), Vector(p1), Vector(p2)
    samples = [0.0, 0.25, 0.50, 0.72, 0.88, 1.0]
    vert_rings = []
    ring_t = []
    for t, (rx, ry) in zip(samples, radii):
        if t <= 0.5:
            u = t * 2.0
            center = v0.lerp(v1, u)
            tang = (v1 - v0).normalized()
        else:
            u = (t - 0.5) * 2.0
            center = v1.lerp(v2, u)
            tang = (v2 - v1).normalized()
        ref = Vector((0.0, 1.0, 0.0)) if abs(tang.y) < 0.9 else Vector((1.0, 0.0, 0.0))
        bx = tang.cross(ref).normalized()
        by = tang.cross(bx).normalized()
        ring = []
        drop = sleeve_drop * (max(0.0, t - 0.32) / 0.68) ** 1.4
        for s in range(segs):
            a = (s / segs) * math.tau
            p = center + bx * (math.cos(a) * rx) + by * (math.sin(a) * ry)
            if drop > 0.0 and p.z < center.z:
                p.z -= drop * ((center.z - p.z) / max(rx, ry, 0.05))
            ring.append(bm.verts.new(p))
        vert_rings.append(ring)
        ring_t.append(t)
    for r in range(len(vert_rings) - 1):
        r0, r1 = vert_rings[r], vert_rings[r + 1]
        for s in range(segs):
            sn = (s + 1) % segs
            bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
    bm.faces.new(list(reversed(vert_rings[0])))
    bm.faces.new(vert_rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.smooth = True
    bm.to_mesh(mesh)
    bm.free()

    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    obj.data.materials.append(mat)
    vg_u = obj.vertex_groups.new(name=b_upper)
    vg_l = obj.vertex_groups.new(name=b_lower)
    idx = 0
    for t in ring_t:
        wl = max(0.0, min(1.0, (t - 0.34) / 0.34))
        wu = 1.0 - wl
        for _ in range(segs):
            if wu > 0.005:
                vg_u.add([idx], wu, "REPLACE")
            if wl > 0.005:
                vg_l.add([idx], wl, "REPLACE")
            idx += 1
    return obj


def smoothstep(e0, e1, x):
    t = max(0.0, min(1.0, (x - e0) / max(e1 - e0, 1e-6)))
    return t * t * (3.0 - 2.0 * t)


def build_skinned_hero_mesh(arm_obj):
    # Named slots matched cleanly by Bevy's runtime uniform palette tint system.
    mat_robe = make_material("SongRobe", (0.78, 0.75, 0.69, 1.0), roughness=0.76, metallic=0.0)
    mat_cloak = make_material("SongCloak", (0.19, 0.27, 0.38, 1.0), roughness=0.80, metallic=0.0)
    mat_sash = make_material("SongSash", (0.64, 0.16, 0.14, 1.0), roughness=0.58, metallic=0.06)
    mat_trim = make_material("SongTrim", (0.86, 0.70, 0.34, 1.0), roughness=0.34, metallic=0.78)
    mat_boots = make_material("SongBoots", (0.14, 0.13, 0.12, 1.0), roughness=0.64, metallic=0.04)
    mat_skin = make_material("SongSkin", (0.85, 0.69, 0.56, 1.0), roughness=0.68, metallic=0.0)

    def robe_weights(co):
        z = co.z
        w_chest = smoothstep(1.08, 1.28, z)
        w_spine = smoothstep(0.84, 1.02, z) * (1.0 - w_chest * 0.85)
        w_pelvis = smoothstep(0.46, 0.80, z) * (1.0 - smoothstep(0.92, 1.12, z))
        w_skirt = 1.0 - smoothstep(0.42, 0.76, z)
        r_bias = smoothstep(0.06, -0.09, co.x)
        return {
            "chest": w_chest,
            "spine": w_spine,
            "pelvis": w_pelvis + w_skirt * 0.36,
            "thigh_r": w_skirt * 0.64 * r_bias,
            "thigh_l": w_skirt * 0.64 * (1.0 - r_bias),
        }

    # Main contoured Northern Song long *daopao* / *yuanlingshan* coat + flared pleated skirt
    robe_rings = [
        (0.0, 0.02, 0.22, 0.34, 0.25, 0.045),
        (0.0, 0.015, 0.40, 0.30, 0.22, 0.038),
        (0.0, 0.01, 0.60, 0.255, 0.19, 0.026),
        (0.0, 0.005, 0.76, 0.225, 0.168, 0.014),
        (0.0, 0.0, 0.89, 0.205, 0.152, 0.006),
        (0.0, 0.0, 1.04, 0.232, 0.164, 0.006),
        (0.0, 0.0, 1.22, 0.268, 0.178, 0.008),
        (0.0, 0.005, 1.36, 0.252, 0.162, 0.004),
        (0.0, 0.0, 1.42, 0.125, 0.115, 0.0),
    ]
    objs = [add_loft("robe_body", robe_rings, 18, mat_robe, robe_weights)]

    # Crisp embroidered collar trim & hem gold border + shoulder yoke rim
    collar_rings = [
        (0.0, -0.015, 1.32, 0.175, 0.145, 0.0),
        (0.0, -0.01, 1.39, 0.148, 0.132, 0.0),
        (0.0, 0.0, 1.435, 0.122, 0.114, 0.0),
    ]
    objs.append(add_loft("collar_trim", collar_rings, 16, mat_trim, lambda _co: {"chest": 1.0}))
    hem_rings = [
        (0.0, 0.02, 0.205, 0.352, 0.260, 0.045),
        (0.0, 0.02, 0.260, 0.336, 0.247, 0.042),
    ]
    objs.append(add_loft("hem_trim", hem_rings, 18, mat_trim, robe_weights, cap_ends=False))

    # Girdled silk waist sash + gilded front jade-clasp belt buckle
    sash_rings = [
        (0.0, -0.002, 0.83, 0.234, 0.176, 0.006),
        (0.0, -0.004, 0.89, 0.238, 0.180, 0.0),
        (0.0, -0.002, 0.95, 0.232, 0.174, 0.006),
    ]
    objs.append(
        add_loft(
            "waist_sash",
            sash_rings,
            18,
            mat_sash,
            lambda co: {
                "pelvis": 1.0 - smoothstep(0.86, 0.94, co.z) * 0.5,
                "spine": smoothstep(0.86, 0.94, co.z) * 0.5,
            },
        )
    )
    objs.append(
        add_loft(
            "belt_clasp",
            [
                (0.0, -0.178, 0.855, 0.068, 0.028, 0.0),
                (0.0, -0.184, 0.890, 0.076, 0.032, 0.0),
                (0.0, -0.178, 0.925, 0.068, 0.028, 0.0),
            ],
            10,
            mat_trim,
            lambda _co: {"pelvis": 0.7, "spine": 0.3},
        )
    )

    # Front hanging twin crimson silk sash ribbon panels (`玉带垂绦`)
    for side, sname in [(-0.045, "sash_tail_r"), (0.045, "sash_tail_l")]:
        b_leg = "thigh_r" if side < 0 else "thigh_l"
        objs.append(
            add_ribbon_panel(
                sname,
                6,
                3,
                mat_sash,
                lambda u, v, sx=side: (
                    Vector((sx + u * (0.042 + v * 0.022), -0.182 - v * 0.075, 0.85 - v * 0.52)),
                    0.020,
                ),
                lambda co, bl=b_leg: {
                    "pelvis": smoothstep(0.45, 0.82, co.z) * 0.75 + 0.25,
                    bl: (1.0 - smoothstep(0.45, 0.82, co.z)) * 0.75,
                },
            )
        )

    # Flared Northern Song martial sleeves + leather vambrace wrist cuffs + bare hands
    arm_radii = [
        (0.102, 0.098),
        (0.112, 0.106),
        (0.122, 0.112),
        (0.110, 0.104),
        (0.078, 0.076),
        (0.062, 0.060),
    ]
    objs.append(
        add_limb_loft(
            "sleeve_r",
            (-0.22, 0.01, 1.33),
            (-0.43, -0.02, 1.12),
            (-0.49, -0.16, 0.90),
            arm_radii,
            12,
            mat_robe,
            "upper_arm_r",
            "forearm_r",
            sleeve_drop=0.11,
        )
    )
    objs.append(
        add_limb_loft(
            "sleeve_l",
            (0.22, 0.01, 1.33),
            (0.43, -0.02, 1.12),
            (0.47, -0.13, 0.90),
            arm_radii,
            12,
            mat_robe,
            "upper_arm_l",
            "forearm_l",
            sleeve_drop=0.11,
        )
    )
    for sx, b_low, sfx in [(-1.0, "forearm_r", "r"), (1.0, "forearm_l", "l")]:
        hx = sx * (0.50 if sx < 0 else 0.48)
        hy = -0.18 if sx < 0 else -0.15
        objs.append(
            add_loft(
                f"cuff_{sfx}",
                [
                    (hx, hy + 0.02, 0.96, 0.074, 0.072, 0.0),
                    (hx, hy, 0.885, 0.068, 0.066, 0.0),
                ],
                10,
                mat_trim,
                lambda _co, bl=b_low: {bl: 1.0},
            )
        )
        objs.append(
            add_loft(
                f"hand_{sfx}",
                [
                    (hx, hy - 0.01, 0.885, 0.056, 0.050, 0.0),
                    (hx, hy - 0.02, 0.825, 0.048, 0.042, 0.0),
                ],
                10,
                mat_skin,
                lambda _co, bl=b_low: {bl: 1.0},
            )
        )

    # Dark riding boots visible smoothly beneath the pleated coat hem during running strides
    leg_radii = [
        (0.098, 0.098),
        (0.090, 0.090),
        (0.082, 0.084),
        (0.078, 0.082),
        (0.072, 0.086),
        (0.068, 0.108),
    ]
    objs.append(
        add_limb_loft(
            "boot_r",
            (-0.125, 0.0, 0.68),
            (-0.135, -0.01, 0.36),
            (-0.135, -0.02, 0.03),
            leg_radii,
            10,
            mat_boots,
            "thigh_r",
            "shin_r",
        )
    )
    objs.append(
        add_limb_loft(
            "boot_l",
            (0.125, 0.0, 0.68),
            (0.135, -0.01, 0.36),
            (0.135, -0.02, 0.03),
            leg_radii,
            10,
            mat_boots,
            "thigh_l",
            "shin_l",
        )
    )

    # Sweeping contoured hero shoulder mantle & articulated billowing back cloak (`披风`)
    objs.append(
        add_ribbon_panel(
            "back_cloak",
            8,
            7,
            mat_cloak,
            lambda u, v: (
                Vector(
                    (
                        u * (0.245 + v * 0.175),
                        0.158 + v * 0.205 + (u * u) * (0.045 - v * 0.095) + math.cos(u * math.pi * 2.0) * 0.018 * v,
                        1.355 - v * 1.06,
                    )
                ),
                0.028 - v * 0.008,
            ),
            lambda co: {
                "chest": smoothstep(1.20, 1.35, co.z),
                "cloak_top": smoothstep(0.68, 1.02, co.z) * (1.0 - smoothstep(1.22, 1.36, co.z)),
                "cloak_hem": 1.0 - smoothstep(0.64, 0.98, co.z),
            },
        )
    )

    # Subtle neck & sculpted oval head base (paired cleanly with Bevy's douli bamboo hat / Song crest crown)
    head_rings = [
        (0.0, 0.0, 1.39, 0.072, 0.070, 0.0),
        (0.0, -0.005, 1.46, 0.092, 0.104, 0.0),
        (0.0, -0.012, 1.545, 0.124, 0.136, 0.0),
        (0.0, -0.008, 1.625, 0.122, 0.132, 0.0),
        (0.0, 0.0, 1.685, 0.088, 0.096, 0.0),
    ]
    objs.append(add_loft("head_sculpt", head_rings, 14, mat_skin, lambda _co: {"head": 1.0}))

    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.object.join()
    mesh_obj = bpy.context.active_object
    mesh_obj.name = "song_humanoid_mesh"
    mesh_obj.parent = arm_obj
    mod = mesh_obj.modifiers.new("Armature", "ARMATURE")
    mod.object = arm_obj
    return mesh_obj


def bake_action(arm_obj, name, frames, pose_fn):
    action = bpy.data.actions.new(name=name)
    arm_obj.animation_data_create()
    arm_obj.animation_data.action = action
    for f in range(frames + 1):
        u = f / max(frames, 1)
        for pb in arm_obj.pose.bones:
            pb.rotation_mode = "XYZ"
            pb.rotation_euler = Euler((0.0, 0.0, 0.0), "XYZ")
            pb.location = Vector((0.0, 0.0, 0.0))
        pose_fn(arm_obj.pose.bones, u)
        for pb in arm_obj.pose.bones:
            pb.keyframe_insert(data_path="rotation_euler", frame=f)
            if pb.name == "pelvis":
                pb.keyframe_insert(data_path="location", frame=f)
    track = arm_obj.animation_data.nla_tracks.new()
    track.name = name
    track.strips.new(name, 0, action)
    arm_obj.animation_data.action = None


def inspect_glb_manifest(path):
    with open(path, "rb") as f:
        magic, version, _length = struct.unpack("<4sII", f.read(12))
        assert magic == b"glTF" and version == 2
        chunk_len, chunk_type = struct.unpack("<I4s", f.read(8))
        assert chunk_type == b"JSON"
        doc = json.loads(f.read(chunk_len).decode("utf-8"))
    anims = [a.get("name", "?") for a in doc.get("animations", [])]
    mats = [m.get("name", "?") for m in doc.get("materials", [])]
    joints = len(doc.get("skins", [{}])[0].get("joints", []))
    print(f"[bake_song_rigs] joints={joints} materials={mats} animations={anims}")


def main():
    reset_scene()
    bpy.context.scene.render.fps = 30
    arm = build_armature()
    build_skinned_hero_mesh(arm)

    def pose_idle(pb, u):
        s = math.sin(u * math.tau)
        c = math.cos(u * math.tau)
        pb["pelvis"].location.y = s * 0.022
        pb["spine"].rotation_euler.x = -0.04 + s * 0.03
        pb["chest"].rotation_euler.z = 0.09 + c * 0.04
        pb["upper_arm_r"].rotation_euler = Euler((-0.18 + s * 0.06, 0.0, -0.14), "XYZ")
        pb["forearm_r"].rotation_euler.x = -0.28 + s * 0.05
        pb["upper_arm_l"].rotation_euler = Euler((-0.10 - s * 0.05, 0.0, 0.16), "XYZ")
        pb["cloak_top"].rotation_euler.x = 0.16 + s * 0.07
        pb["cloak_hem"].rotation_euler.x = 0.20 - c * 0.10

    def pose_run(pb, u):
        s = math.sin(u * math.tau)
        c = math.cos(u * math.tau)
        pb["pelvis"].location.y = abs(s) * 0.075
        pb["pelvis"].rotation_euler.z = -s * 0.14
        pb["spine"].rotation_euler.x = -0.26
        pb["chest"].rotation_euler.z = s * 0.22
        pb["thigh_r"].rotation_euler.x = s * 0.68
        pb["shin_r"].rotation_euler.x = max(0.0, -c) * 0.58
        pb["thigh_l"].rotation_euler.x = -s * 0.68
        pb["shin_l"].rotation_euler.x = max(0.0, c) * 0.58
        pb["upper_arm_r"].rotation_euler = Euler((0.28 + s * 0.35, 0.0, -0.22), "XYZ")
        pb["forearm_r"].rotation_euler.x = -0.36
        pb["upper_arm_l"].rotation_euler = Euler((-0.18 - s * 0.62, 0.0, 0.18), "XYZ")
        pb["forearm_l"].rotation_euler.x = -0.45
        pb["cloak_top"].rotation_euler.x = 0.62 + s * 0.16
        pb["cloak_hem"].rotation_euler.x = 0.44 - c * 0.22

    def pose_slash(pb, u):
        ease = smoothstep(0.0, 1.0, u)
        twist = -1.12 + ease * 2.42
        pb["spine"].rotation_euler = Euler((-0.24, 0.0, twist * 0.48), "XYZ")
        pb["chest"].rotation_euler = Euler((-0.14, 0.0, twist * 0.62), "XYZ")
        pb["upper_arm_r"].rotation_euler = Euler((-0.88 + ease * 0.28, 0.0, twist * 0.92), "XYZ")
        pb["forearm_r"].rotation_euler.x = -0.42
        pb["upper_arm_l"].rotation_euler = Euler((-0.25, 0.0, -twist * 0.55), "XYZ")
        pb["thigh_r"].rotation_euler.x = -0.34
        pb["thigh_l"].rotation_euler.x = 0.30
        pb["cloak_top"].rotation_euler = Euler((0.58, 0.0, -twist * 0.42), "XYZ")
        pb["cloak_hem"].rotation_euler = Euler((0.46, 0.0, -twist * 0.56), "XYZ")

    def pose_ultimate(pb, u):
        lift = math.sin(u * math.pi)
        swirl = math.sin(u * math.tau)
        pb["pelvis"].location.y = lift * 0.28
        pb["spine"].rotation_euler.x = 0.16 * lift
        pb["chest"].rotation_euler.x = 0.14 * lift
        pb["upper_arm_r"].rotation_euler = Euler((-1.58 * lift, 0.0, -0.42 * lift), "XYZ")
        pb["forearm_r"].rotation_euler.x = -0.35 * lift
        pb["upper_arm_l"].rotation_euler = Euler((-1.32 * lift, 0.0, 0.46 * lift), "XYZ")
        pb["forearm_l"].rotation_euler.x = -0.42 * lift
        pb["thigh_r"].rotation_euler.x = -0.24 * lift
        pb["shin_r"].rotation_euler.x = 0.48 * lift
        pb["thigh_l"].rotation_euler.x = 0.18 * lift
        pb["cloak_top"].rotation_euler = Euler((0.88 * lift, 0.0, swirl * 0.22), "XYZ")
        pb["cloak_hem"].rotation_euler = Euler((0.68 * lift, 0.0, -swirl * 0.28), "XYZ")

    def pose_dash(pb, u):
        pulse = math.sin(u * math.pi)
        pb["spine"].rotation_euler.x = -0.48
        pb["chest"].rotation_euler.x = -0.18
        pb["upper_arm_r"].rotation_euler = Euler((0.72, 0.0, -0.32), "XYZ")
        pb["upper_arm_l"].rotation_euler = Euler((0.64, 0.0, 0.30), "XYZ")
        pb["thigh_r"].rotation_euler.x = -0.58
        pb["thigh_l"].rotation_euler.x = 0.62
        pb["cloak_top"].rotation_euler.x = 1.05 + pulse * 0.16
        pb["cloak_hem"].rotation_euler.x = 0.56 - pulse * 0.14

    bake_action(arm, "idle", 24, pose_idle)
    bake_action(arm, "run", 16, pose_run)
    bake_action(arm, "slash", 14, pose_slash)
    bake_action(arm, "cast_ultimate", 24, pose_ultimate)
    bake_action(arm, "dash", 12, pose_dash)

    os.makedirs(os.path.dirname(OUT_PATH), exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=OUT_PATH,
        export_format="GLB",
        export_animations=True,
        export_skins=True,
        export_nla_strips=True,
        export_yup=True,
    )
    print(f"[bake_song_rigs] Exported {OUT_PATH} ({os.path.getsize(OUT_PATH)} bytes)")
    inspect_glb_manifest(OUT_PATH)


if __name__ == "__main__":
    main()
