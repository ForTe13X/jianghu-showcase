extends RefCounted
## Development-only layered terrain and route attachment for a Bamboo map instance.

const RIBBON_SCENE := preload("res://labs/skeleton_lab/screens/encounter/components/bezier_road_ribbon_2d.tscn")
const GROUND_TEXTURE := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/source/bamboo_moss_ground_tile_64.png")
const ROAD_TEXTURE := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/source/bamboo_bezier_road_texture_64.png")
const DISTRICT_EDGE_SHADER := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/source/bamboo_district_organic_edge_blend.gdshader")
const BIOME_BLOCK_SCENES: Array[PackedScene] = [
	preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/biome_blocks/bamboo_northwest_forest_block.tscn"),
	preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/biome_blocks/bamboo_southwest_wetland_block.tscn"),
	preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/biome_blocks/bamboo_northeast_field_block.tscn"),
	preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/biome_blocks/bamboo_eastern_ridge_block.tscn"),
]
const COMPOSITION_JSON := "res://docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V2.json"
const ROUTE_ORDER := ["north_to_district", "district_hub", "district_to_south", "west_exploration_loop", "east_exploration_loop"]


static func install(map: Node2D) -> Dictionary:
	var terrain := map.get_node_or_null("Terrain")
	var old_road := map.get_node_or_null("CurvedRoadDetail")
	if terrain != null:
		terrain.visible = false
	if old_road != null:
		old_road.visible = false
	var district := map.get_node_or_null("BambooDistrictLandmark") as Sprite2D
	if district != null and district.get_meta("macro_edge_blend", false) == false:
		var edge_material := ShaderMaterial.new()
		edge_material.shader = DISTRICT_EDGE_SHADER
		district.material = edge_material
		district.set_meta("macro_edge_blend", true)
	if map.get_node_or_null("PixelLabGroundMesh") == null:
		_add_ground_mesh(map)
	if map.get_node_or_null("MacroVegetation") == null:
		_add_vegetation_layers(map)
	var installed: Array[String] = []
	for route_name in ROUTE_ORDER:
		var node_name := "Bezier_%s" % route_name
		if map.get_node_or_null(node_name) != null:
			installed.append(node_name)
			continue
		var points: Array = _route_points(route_name)
		if points.size() < 2:
			push_error("Macro route has too few points: " + route_name)
			continue
		var ribbon := RIBBON_SCENE.instantiate() as MeshInstance2D
		ribbon.name = node_name
		ribbon.set("curve", _curve_from_waypoints(points))
		ribbon.set("texture", ROAD_TEXTURE)
		ribbon.set("ribbon_width", 64.0)
		ribbon.set("texture_repeat_length", 64.0)
		ribbon.z_index = -7
		map.add_child(ribbon)
		installed.append(node_name)
	return {
		"ground_mesh": map.get_node_or_null("PixelLabGroundMesh") != null,
		"route_meshes": installed,
		"vegetation": {
			"instanced_biome_blocks": BIOME_BLOCK_SCENES.size(),
			"forest_floor_patches": 2,
			"reusable_bamboo_masses": 4,
			"deterministic_grass_tufts": 800,
			"trunk_colliders_added": 4,
		},
	}


static func _add_vegetation_layers(map: Node2D) -> void:
	var vegetation := Node2D.new()
	vegetation.name = "MacroVegetation"
	map.add_child(vegetation)
	for block_scene: PackedScene in BIOME_BLOCK_SCENES:
		vegetation.add_child(block_scene.instantiate())


static func _route_points(route_name: String) -> Array:
	var file := FileAccess.open(COMPOSITION_JSON, FileAccess.READ)
	if file == null:
		push_error("Could not read macro composition route data")
		return []
	var data: Variant = JSON.parse_string(file.get_as_text())
	if not data is Dictionary:
		push_error("Macro composition route data is malformed")
		return []
	var routes: Dictionary = data.get("proposed_route_centerlines", {})
	return routes.get(route_name, [])


static func _add_ground_mesh(map: Node2D) -> void:
	var ground := Polygon2D.new()
	ground.name = "PixelLabGroundMesh"
	ground.polygon = PackedVector2Array([
		Vector2(0.0, 0.0), Vector2(2048.0, 0.0),
		Vector2(2048.0, 1152.0), Vector2(0.0, 1152.0),
	])
	ground.uv = PackedVector2Array([
		Vector2(0.0, 0.0), Vector2(2048.0, 0.0),
		Vector2(2048.0, 1152.0), Vector2(0.0, 1152.0),
	])
	ground.texture = GROUND_TEXTURE
	ground.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	ground.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	ground.z_index = -10
	map.add_child(ground)


static func _curve_from_waypoints(raw_points: Array) -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 3.0
	for index in range(raw_points.size()):
		var point := Vector2(float(raw_points[index][0]), float(raw_points[index][1]))
		var previous := Vector2(float(raw_points[maxi(index - 1, 0)][0]), float(raw_points[maxi(index - 1, 0)][1]))
		var following := Vector2(float(raw_points[mini(index + 1, raw_points.size() - 1)][0]), float(raw_points[mini(index + 1, raw_points.size() - 1)][1]))
		var tangent := (following - previous) / 6.0
		var handle_in := -tangent if index > 0 else Vector2.ZERO
		var handle_out := tangent if index < raw_points.size() - 1 else Vector2.ZERO
		curve.add_point(point, handle_in, handle_out)
	return curve
