class_name BambooRoadModelView
extends "res://labs/skeleton_lab/presentation/outdoor_scene_model_view.gd"
## Only the authored Bamboo Road source is admitted, never the bamboo biome.
## The normal keeper shares this scene's depth buffer without acquiring the
## Eastern-only building inspector or inventing a different world identity.

const MODEL_PATH := "res://labs/skeleton_lab/assets/bamboo_road_model_v1/bamboo_road.glb"
const Layout := preload("res://labs/skeleton_lab/presentation/bamboo_road_layout.gd")
const SOURCE_TILE := "tile.qinghe.bamboo_road"
const FIELD_GROUPS := ["SourceAnchors", "Ground", "Trails", "BambooForest", "Pavilion", "HerbSlope", "RoadsideShrine", "KeeperHut"]


## This small visual cache dies with this source-owned view; materials stay opaque.
var _pavilion_shadow_modes: Dictionary = {}


func _configure_scene_lighting(environment: Environment, sun: DirectionalLight3D) -> void:
	environment.ambient_light_energy = 0.20
	sun.light_energy = 0.40


func _pavilion_meshes() -> Array[MeshInstance3D]:
	var result: Array[MeshInstance3D] = []
	var owner: Variant = _occluder_nodes.get("pavilion_roof")
	if not owner is Node3D: return result
	if owner is MeshInstance3D: result.append(owner as MeshInstance3D)
	for node: Node in (owner as Node3D).find_children("*", "MeshInstance3D", true, false):
		result.append(node as MeshInstance3D)
	return result


func _set_group_alpha(group: Node3D, alpha: float) -> void:
	if group != _occluder_nodes.get("pavilion_roof"):
		super._set_group_alpha(group, alpha)
		return
	for mesh: MeshInstance3D in _pavilion_meshes():
		var id := mesh.get_instance_id()
		if not _pavilion_shadow_modes.has(id): _pavilion_shadow_modes[id] = mesh.cast_shadow
		mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_SHADOWS_ONLY if alpha < 1.0 \
			else _pavilion_shadow_modes[id]


func presentation_snapshot() -> Dictionary:
	var result := super.presentation_snapshot()
	result["pavilion_cutaway"] = {}; result["lighting"] = {}
	if not _enabled: return result
	var facts := {"covered": _faded_owners.has("pavilion_roof"), "mesh_count": 0,
		"shadows_only_mesh_count": 0, "restored_mesh_count": 0, "visible_mesh_count": 0,
		"surface_count": 0, "opaque_surface_count": 0, "surface_override_count": 0}
	for mesh: MeshInstance3D in _pavilion_meshes():
		facts["mesh_count"] += 1
		if mesh.is_visible_in_tree(): facts["visible_mesh_count"] += 1
		if mesh.cast_shadow == GeometryInstance3D.SHADOW_CASTING_SETTING_SHADOWS_ONLY:
			facts["shadows_only_mesh_count"] += 1
		if mesh.cast_shadow == _pavilion_shadow_modes.get(mesh.get_instance_id()): facts["restored_mesh_count"] += 1
		for surface in mesh.mesh.get_surface_count():
			facts["surface_count"] += 1
			var material := mesh.get_active_material(surface) as BaseMaterial3D
			if material != null and material.transparency == BaseMaterial3D.TRANSPARENCY_DISABLED \
					and is_equal_approx(material.albedo_color.a, 1.0): facts["opaque_surface_count"] += 1
			if mesh.get_surface_override_material(surface) != null: facts["surface_override_count"] += 1
	result["pavilion_cutaway"] = facts
	for node: Node in _stage.get_children():
		if node is WorldEnvironment:
			result["lighting"]["ambient_energy"] = (node as WorldEnvironment).environment.ambient_light_energy
		elif node is DirectionalLight3D:
			result["lighting"]["sun_energy"] = (node as DirectionalLight3D).light_energy
	return result


func _profile_definition() -> Dictionary:
	return {"source_tile_id": SOURCE_TILE, "model_path": MODEL_PATH,
		"groups": FIELD_GROUPS, "occluder_aliases": {},
		"renderer_kind": "bamboo_road_shared_3d", "node_prefix": "BambooRoad"}


func _valid_source_frame(candidate: Dictionary) -> bool:
	if not Layout.is_valid_definition(candidate["layout"]): return false
	var binding_v: Variant = candidate.get("keeper_binding")
	if not binding_v is Dictionary: return false
	var binding := binding_v as Dictionary
	return typeof(binding.get("schema_version")) == TYPE_INT and binding["schema_version"] == 1 \
		and binding.get("enabled") is bool and binding["enabled"] \
		and binding.get("source_tile_id") == SOURCE_TILE and binding.get("local_area_id") == "exterior" \
		and typeof(binding.get("prop_index")) == TYPE_INT and binding["prop_index"] == 0 \
		and binding.get("source_draw_rect") == Keeper.SOURCE_DRAW_RECT \
		and binding.get("source_collision_rect") == Keeper.SOURCE_BASE_RECT \
		and binding.get("source_depth_anchor") == Keeper.SOURCE_DEPTH \
		and binding.get("source_door_hotspot") == Keeper.SOURCE_DOOR \
		and binding.get("source_return_player_origin") == Keeper.SOURCE_RETURN \
		and binding.get("source_anchors") == Keeper.SOURCE_ANCHORS
