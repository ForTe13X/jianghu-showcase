"""Render a pinned camera plan from explicit static, baked-UV Blender meshes.

MIT, like the other tools in this directory. Importing this module needs no bpy.
Run in a fresh background Blender process; the caller owns its process lifetime.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
from pathlib import Path
import re
import struct
import sys
import time
import traceback

if __package__ in (None, ""):
    sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from tools.asset_prep import camera_plan

BOUNDS_TOLERANCE = 1e-4
ALLOWED_NODES = {"ShaderNodeOutputMaterial", "ShaderNodeBsdfPrincipled",
                 "ShaderNodeTexImage", "ShaderNodeNormalMap", "ShaderNodeUVMap",
                 "ShaderNodeTexCoord", "NodeReroute"}


def _unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate JSON key: " + key)
        result[key] = value
    return result


def _reject_constant(value):
    raise ValueError("nonfinite JSON number: " + value)


def _regular(path):
    path = Path(path)
    if not path.is_absolute() or path.is_symlink():
        raise ValueError("input requires an absolute regular file")
    for item in (path, *path.parents):
        if item.is_symlink() or getattr(item.lstat(), "st_file_attributes", 0) & 0x400:
            raise ValueError("symlink or reparse input is unsupported")
    return path.resolve(strict=True)


def checked_pin(value):
    if not isinstance(value, dict) or set(value) != {"path", "bytes", "sha256"}:
        raise ValueError("invalid file pin")
    if not isinstance(value["path"], str) or type(value["bytes"]) is not int or value["bytes"] <= 0 or not isinstance(value["sha256"], str) \
            or re.fullmatch("[0-9a-f]{64}", value["sha256"]) is None:
        raise ValueError("invalid file pin values")
    path = _regular(value["path"])
    if camera_plan.pin_file(path) != value:
        raise ValueError("pinned input changed: " + str(path))
    return path


def read_plan(path):
    """Require the exact planner schema and matrices, not caller-chosen crops."""
    path = _regular(path)
    document = json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=_unique,
                          parse_constant=_reject_constant)
    if not isinstance(document, dict) or not isinstance(document.get("source_bounds"), list):
        raise ValueError("invalid camera plan")
    expected = camera_plan.build_plan(document["source_bounds"])
    if set(document) != set(expected) | {"asset_id", "source", "producer"}:
        raise ValueError("camera plan schema differs")
    if not isinstance(document["asset_id"], str) or re.fullmatch("[a-z][a-z0-9_]{0,63}", document["asset_id"]) is None:
        raise ValueError("invalid asset identity")
    canonical = lambda value: json.dumps(value, sort_keys=True, allow_nan=False, separators=(",", ":"))
    if canonical({key: document[key] for key in expected}) != canonical(expected):
        raise ValueError("camera plan differs from the canonical shared-scale rig")
    source = checked_pin(document["source"])
    if source.suffix.lower() != ".blend":
        raise ValueError("source must be a .blend file")
    if checked_pin(document["producer"]) != Path(camera_plan.__file__).resolve():
        raise ValueError("plan producer is not the current camera planner")
    return document, camera_plan.pin_file(path)


def validate_names(scene, meshes):
    if not isinstance(scene, str) or not scene.strip() or any(ord(c) < 32 for c in scene):
        raise ValueError("explicit scene name required")
    if not isinstance(meshes, (list, tuple)) or not meshes or any(not isinstance(name, str) or not name.strip() or any(ord(c) < 32 for c in name) for name in meshes):
        raise ValueError("explicit mesh names required")
    if len(meshes) != len(set(meshes)):
        raise ValueError("duplicate mesh selection")


def fresh_output(path):
    path = Path(path)
    if not path.is_absolute() or ".." in path.parts or path.exists() or path.is_symlink():
        raise ValueError("output must be a fresh absolute directory without parent traversal")
    parent = path.parent.resolve(strict=True)
    for item in (path.parent, *path.parent.parents):
        if item.is_symlink() or getattr(item.lstat(), "st_file_attributes", 0) & 0x400:
            raise ValueError("output parent symlinks or reparse points are unsupported")
    return parent / path.name


def compare_bounds(actual, declared):
    camera_plan.validate_bounds(actual)
    camera_plan.validate_bounds(declared)
    error = max(abs(a - b) for a, b in zip(actual, declared))
    if error > BOUNDS_TOLERANCE:
        raise ValueError("evaluated mesh bounds differ from the plan: max error " + str(error))
    return error


def png_header(path):
    with Path(path).open("rb") as stream:
        header = stream.read(33)
    if len(header) != 33 or header[:8] != b"\x89PNG\r\n\x1a\n" or header[8:16] != b"\x00\x00\x00\rIHDR":
        raise ValueError("render did not produce a PNG IHDR")
    width, height, depth, color = struct.unpack(">IIBB", header[16:26])
    if (width, height, depth, color) != (1024, 1024, 8, 6):
        raise ValueError("render is not 1024-square 8-bit RGBA")
    return {"width": width, "height": height, "bit_depth": depth, "color_type": color,
            "validation": "HEADER_ONLY_NOT_COMPLETE_PIXEL_DECODE"}


def _static(owner):
    if owner.library is not None or getattr(owner, "animation_data", None) is not None:
        raise ValueError("linked or animated data is outside the static baked-UV scope: " + owner.name)


def _material(material, uv_names):
    """Inspect only the active output's upstream graph; unused nodes are inert."""
    if material is None or not material.use_nodes:
        raise ValueError("selected meshes need explicit baked-UV node materials")
    _static(material)
    tree = material.node_tree
    _static(tree)
    output = tree.get_output_node("EEVEE")
    if output is None or output.target not in {"ALL", "EEVEE"} or not output.inputs["Surface"].is_linked:
        raise ValueError("material requires an active linked EEVEE surface output")
    if any(output.inputs[name].is_linked for name in ("Volume", "Displacement")):
        raise ValueError("volume and displacement materials are unsupported")
    pending = [output]
    seen = set()
    images = {}
    while pending:
        node = pending.pop()
        if node.as_pointer() in seen:
            continue
        seen.add(node.as_pointer())
        if node.bl_idname not in ALLOWED_NODES or node.mute:
            raise ValueError("unsupported active shader node: " + node.bl_idname)
        if node.type == "TEX_COORD":
            if node.object is not None or any(link.from_node == node and link.from_socket.name != "UV"
                                              for link in tree.links if link.to_node.as_pointer() in seen):
                raise ValueError("only UV texture coordinates are supported")
        if node.type == "UVMAP" and node.uv_map and node.uv_map not in uv_names:
            raise ValueError("material refers to a missing UV layer")
        if node.type == "NORMAL_MAP" and (node.space != "TANGENT" or node.uv_map and node.uv_map not in uv_names):
            raise ValueError("normal maps must use an existing tangent UV layer")
        if node.type == "TEX_IMAGE":
            image = node.image
            if image is None or image.library is not None or image.source not in {"FILE", "GENERATED"} or image.packed_file is None:
                raise ValueError("only packed static images are supported")
            _static(image)
            if min(image.size) <= 0 or image.is_multiview:
                raise ValueError("invalid packed image or multiview dependency")
            images[image.name] = {"bytes": len(image.packed_file.data),
                                  "sha256": hashlib.sha256(image.packed_file.data).hexdigest(),
                                  "size": list(image.size), "source_type": image.source,
                                  "colorspace": image.colorspace_settings.name}
        for socket in node.inputs:
            for link in socket.links:
                if link.from_node.type == "TEX_COORD" and link.from_socket.name != "UV":
                    raise ValueError("generated/object/position texture coordinates are unsupported")
                pending.append(link.from_node)
    if not images:
        raise ValueError("material has no active packed texture")
    return {"name": material.name, "packed_images": images}


def render_views(plan_path, scene_name, mesh_names, out):
    """Actual Blender path. This function never saves or overwrites a .blend."""
    document, plan_pin = read_plan(plan_path)
    validate_names(scene_name, mesh_names)
    out = fresh_output(out)
    import bpy
    from mathutils import Matrix, Vector
    if not bpy.app.background or bpy.data.filepath:
        raise ValueError("run in a fresh background factory process, not an open user file")
    frozen = [plan_pin, document["source"], document["producer"], camera_plan.pin_file(__file__)]
    runtime = camera_plan.pin_file(bpy.app.binary_path)
    out.mkdir()
    receipt = {"schema_version": 1, "status": "FAIL_RETAINED", "plan": plan_pin,
               "source": document["source"], "planner": document["producer"],
               "producer": frozen[-1], "runtime": runtime, "blender_version": bpy.app.version_string,
               "blender_build_hash": bpy.app.build_hash.decode("ascii", "replace"),
               "scene": scene_name, "meshes": list(mesh_names), "renders": [],
               "source_to_normalized": document["source_to_normalized"],
               "bounds_tolerance": BOUNDS_TOLERANCE, "quality_acceptance": "NOT_REVIEWED",
               "game_admission": "NOT_PERFORMED", "license_clearance": "NOT_DETERMINED",
               "process_closure": "CALLER_OWNS_PROCESS_NOT_MEASURED"}
    try:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        with bpy.data.libraries.load(str(checked_pin(document["source"])), link=False) as (available, requested):
            receipt["source_library_scenes"] = list(available.scenes)
            if scene_name not in available.scenes:
                raise ValueError("explicit source scene not found")
            # Factory reset retains its scene. Rename only that owned empty
            # context so even a source named "Scene" keeps its exact identity.
            reserved = set(available.scenes) | set(bpy.data.scenes.keys())
            for starter in bpy.data.scenes:
                suffix = 0
                name = "JH_FourViews_EmptyStarter"
                while name in reserved:
                    suffix += 1
                    name = "JH_FourViews_EmptyStarter_" + str(suffix)
                starter.name = name
                reserved.add(name)
            requested.scenes = [scene_name]
        source = requested.scenes[0]
        if source.name != scene_name:
            raise ValueError("loaded scene name differs from explicit request")
        receipt["source_scene_inventory"] = [{"name": obj.name, "type": obj.type, "hide_render": obj.hide_render}
                                              for obj in sorted(source.objects, key=lambda obj: obj.name)]
        _static(source)
        if bpy.context.window is None or len(source.view_layers) != 1:
            raise ValueError("one source view layer and a background window context are required")
        bpy.context.window.scene = source
        source.view_layers[0].update()
        graph = bpy.context.evaluated_depsgraph_get()
        selected = []
        packed_materials = {}
        measured = []
        for name in mesh_names:
            original = source.objects.get(name)
            if original is None or original.type != "MESH" or original.hide_render:
                raise ValueError("explicit visible mesh not found: " + name)
            _static(original)
            _static(original.data)
            if original.data.shape_keys is not None:
                _static(original.data.shape_keys)
            if original.constraints or original.modifiers or original.instance_type != "NONE":
                raise ValueError("constraints, modifiers and instances are outside static scope")
            parent = original.parent
            while parent is not None:
                _static(parent)
                if parent.constraints:
                    raise ValueError("constrained mesh parent is unsupported")
                parent = parent.parent
            evaluated = original.evaluated_get(graph)
            mesh = bpy.data.meshes.new_from_object(evaluated, preserve_all_data_layers=True, depsgraph=graph)
            if not mesh.vertices or not mesh.uv_layers or not mesh.polygons:
                raise ValueError("mesh requires geometry and UV data")
            uv_names = set(mesh.uv_layers.keys())
            for slot in original.material_slots:
                material = slot.material
                facts = _material(material, uv_names)
                packed_materials[material.name] = facts
            mesh.materials.clear()
            for slot in original.material_slots:
                mesh.materials.append(slot.material)
            if not mesh.materials or any(face.material_index >= len(mesh.materials) for face in mesh.polygons):
                raise ValueError("mesh material slots are invalid")
            world = evaluated.matrix_world.copy()
            points = [world @ vertex.co for vertex in mesh.vertices]
            bounds = [min(p[i] for p in points) for i in range(3)] + [max(p[i] for p in points) for i in range(3)]
            camera_plan.validate_bounds(bounds)
            mesh.calc_loop_triangles()
            measured.append({"name": name, "bounds": bounds, "vertices": len(mesh.vertices),
                             "triangles": len(mesh.loop_triangles), "matrix_world": [list(row) for row in world]})
            selected.append((mesh, world))
        bounds = [min(row["bounds"][i] for row in measured) for i in range(3)] \
            + [max(row["bounds"][i] for row in measured) for i in range(3, 6)]
        receipt.update(measured_meshes=measured, measured_bounds=bounds,
                       maximum_bounds_error=compare_bounds(bounds, document["source_bounds"]),
                       bounds_source="EVALUATED_SELECTED_MESH_WORLD_VERTICES", materials=list(packed_materials.values()))
        scene = bpy.data.scenes.new("JH_CalibratedFourViews_RenderOnly")
        scene.render.engine = "BLENDER_EEVEE"
        scene.render.resolution_x, scene.render.resolution_y = document["resolution"]
        scene.render.resolution_percentage = 100
        scene.render.pixel_aspect_x = scene.render.pixel_aspect_y = 1
        scene.render.film_transparent = True
        scene.render.image_settings.file_format = "PNG"
        scene.render.image_settings.color_mode = "RGBA"
        scene.render.image_settings.color_depth = "8"
        scene.view_settings.view_transform = "AgX"
        scene.view_settings.look = "None"
        scene.view_settings.exposure = 0
        scene.view_settings.gamma = 1
        world = bpy.data.worlds.new("JH_FourViews_NeutralWorld")
        world.use_nodes = True
        world.node_tree.nodes["Background"].inputs["Color"].default_value = (0.45, 0.45, 0.45, 1)
        world.node_tree.nodes["Background"].inputs["Strength"].default_value = 0.5
        scene.world = world
        normalization = Matrix(document["source_to_normalized"])
        for index, (mesh, matrix) in enumerate(selected):
            obj = bpy.data.objects.new("RenderOnly_" + str(index), mesh)
            obj.matrix_world = normalization @ matrix
            scene.collection.objects.link(obj)
        lights = []
        for name, position, energy, size in (("Key", (-3, -4, 6), 650, 4), ("Fill", (4, -1, 3), 250, 3)):
            data = bpy.data.lights.new(name, "AREA")
            data.energy, data.shape, data.size = energy, "DISK", size
            light = bpy.data.objects.new(name, data)
            light.location = position
            light.rotation_euler = (-Vector(position)).to_track_quat("-Z", "Y").to_euler()
            scene.collection.objects.link(light)
            lights.append({"name": name, "position": list(position), "energy": energy, "size": size})
        data = bpy.data.cameras.new("CalibratedCamera")
        data.type, data.sensor_fit, data.sensor_width = "PERSP", "HORIZONTAL", 36
        data.lens = 18 / math.tan(document["camera_angle_x"] / 2)
        data.clip_start, data.clip_end = 0.01, 100
        camera = bpy.data.objects.new("CalibratedCamera", data)
        scene.collection.objects.link(camera)
        scene.camera = camera
        receipt["render_settings"] = {"engine": scene.render.engine, "resolution": [scene.render.resolution_x, scene.render.resolution_y],
                                       "resolution_percentage": scene.render.resolution_percentage,
                                       "pixel_aspect": [scene.render.pixel_aspect_x, scene.render.pixel_aspect_y],
                                       "image_format": scene.render.image_settings.file_format,
                                       "color_mode": scene.render.image_settings.color_mode,
                                       "color_depth": scene.render.image_settings.color_depth,
                                       "film_transparent": scene.render.film_transparent, "view_transform": scene.view_settings.view_transform,
                                       "look": scene.view_settings.look, "exposure": scene.view_settings.exposure,
                                       "gamma": scene.view_settings.gamma, "world_strength": 0.5, "lights": lights}
        bpy.context.window.scene = scene
        for frame in document["frames"]:
            for item in frozen:
                checked_pin(item)
            target = out / frame["file_path"]
            if target.exists():
                raise ValueError("render target already exists")
            camera.matrix_world = Matrix(frame["transform_matrix"])
            scene.view_layers[0].update()
            actual_matrix = [list(row) for row in camera.matrix_world]
            if max(abs(a - b) for row_a, row_b in zip(actual_matrix, frame["transform_matrix"]) for a, b in zip(row_a, row_b)) > 1e-6 \
                    or abs(data.angle_x - document["camera_angle_x"]) > 1e-6:
                raise ValueError("actual Blender camera differs from plan")
            scene.render.filepath = str(target)
            started = time.monotonic()
            if bpy.ops.render.render(write_still=True, scene=scene.name) != {"FINISHED"}:
                raise RuntimeError("render operator did not finish")
            receipt["renders"].append({"view": frame["view"], "image": camera_plan.pin_file(target),
                                       "camera_matrix": actual_matrix, "camera_angle_x": data.angle_x,
                                       "png_header": png_header(target),
                                       "wall_seconds": round(time.monotonic() - started, 3)})
        receipt["status"] = "RENDERED_FOUR_VIEWS_NOT_REVIEWED"
    except Exception as error:
        receipt.update(failure=repr(error), traceback=traceback.format_exc())
    finally:
        try:
            for item in frozen:
                checked_pin(item)
            if camera_plan.pin_file(bpy.app.binary_path) != runtime:
                raise ValueError("Blender runtime changed")
            receipt["all_input_pins_unchanged"] = True
        except Exception as error:
            receipt.update(status="FAIL_RETAINED", all_input_pins_unchanged=False, input_failure=repr(error))
        receipt["retained_outputs"] = [camera_plan.pin_file(path) for path in sorted(out.iterdir()) if path.is_file()]
        with (out / "receipt.json").open("x", encoding="utf-8", newline="\n") as stream:
            json.dump(receipt, stream, ensure_ascii=False, indent=2, allow_nan=False)
            stream.write("\n")
    return receipt


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--plan", required=True, type=Path)
    parser.add_argument("--scene", required=True)
    parser.add_argument("--meshes", required=True, nargs="+")
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args(argv)
    try:
        receipt = render_views(args.plan, args.scene, args.meshes, args.out)
        print(receipt["status"], flush=True)
        return 0 if receipt["status"] == "RENDERED_FOUR_VIEWS_NOT_REVIEWED" else 1
    except (OSError, ValueError, ImportError) as error:
        parser.exit(2, "four-view preparation rejected before render: " + str(error) + "\n")


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else sys.argv[1:]))
