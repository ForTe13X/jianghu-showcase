extends RefCounted
## Candidate V7 west loop and PixelLab district plane. Normal Bamboo scene is untouched.

const V6 := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v6/bamboo_bezier_macro_layers_v6.gd")
const RIBBON_SCENE := preload("res://labs/skeleton_lab/screens/encounter/components/bezier_road_ribbon_2d.tscn")
const ROAD_TEXTURE := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/source/bamboo_bezier_road_texture_64.png")
const DISTRICT_GROUND := preload("res://docs/design/art_trials/bamboo_v62_district_plane/pixellab_district_ground_688x384.png")
const ROUTE_JSON := "res://docs/design/QINGHE_BAMBOO_MACRO_ROUTE_V7.json"


static func install(map: Node2D) -> Dictionary:
	var receipt: Dictionary = V6.install(map)
	var block := map.get_node_or_null("MacroVegetation/BambooNorthwestForestBlockV2") as Node2D
	if block == null:
		push_error("V7 northwest block missing")
		return receipt
	for name in ["SouthwestDenseBamboo", "EastForestEdgeBamboo"]:
		var mass := block.get_node_or_null(name) as Node2D
		if mass == null:
			push_error("V7 bamboo mass missing: " + name)
			return receipt
		var world_pos := Vector2(390, 750) if name == "SouthwestDenseBamboo" else Vector2(550, 740)
		mass.position = world_pos - block.position
	var points := _load_route()
	if points.size() < 2:
		push_error("V7 west loop route missing")
		return receipt
	var ribbon := RIBBON_SCENE.instantiate() as MeshInstance2D
	ribbon.name = "Bezier_west_loop_inner"
	ribbon.set("curve", _curve_from_waypoints(points))
	ribbon.set("texture", ROAD_TEXTURE)
	ribbon.set("ribbon_width", 48.0)
	ribbon.set("texture_repeat_length", 64.0)
	ribbon.z_index = -7
	map.add_child(ribbon)
	receipt["v7_west_loop"] = {
		"route_points": points.size(),
		"district_west_entrance": Vector2(680, 608),
		"relocated_bamboo_masses": 2,
	}
	return receipt


static func install_candidate_ground(map: Node2D) -> bool:
	var master := map.get_node_or_null("BambooDistrictLandmark") as Sprite2D
	if master == null:
		push_error("V7 district master missing")
		return false
	master.visible = false
	var ground := Sprite2D.new()
	ground.name = "PixelLabDistrictGroundV62Candidate"
	ground.texture = DISTRICT_GROUND
	ground.centered = false
	ground.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	ground.position = Vector2(680, 384)
	ground.z_index = -2
	map.add_child(ground)
	return true


static func _load_route() -> Array:
	var file := FileAccess.open(ROUTE_JSON, FileAccess.READ)
	if file == null:
		return []
	var data: Variant = JSON.parse_string(file.get_as_text())
	if not data is Dictionary:
		return []
	return data.get("west_loop_inner_centerline", [])


static func _curve_from_waypoints(raw_points: Array) -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 3.0
	for index in range(raw_points.size()):
		var point := Vector2(float(raw_points[index][0]), float(raw_points[index][1]))
		var previous := Vector2(float(raw_points[maxi(index - 1, 0)][0]), float(raw_points[maxi(index - 1, 0)][1]))
		var following := Vector2(float(raw_points[mini(index + 1, raw_points.size() - 1)][0]), float(raw_points[mini(index + 1, raw_points.size() - 1)][1]))
		var tangent := (following - previous) / 6.0
		curve.add_point(point, -tangent if index > 0 else Vector2.ZERO,
				tangent if index < raw_points.size() - 1 else Vector2.ZERO)
	return curve
