extends Node2D
## Exact serialized V89 scene: probe all six route shoulders for *new* bodies.

const MAP := preload("res://docs/design/art_trials/bamboo_v88_scene/bamboo_pass_v89_ecology_v2.tscn")
const V4 := "res://docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V4.json"
const V7 := "res://docs/design/QINGHE_BAMBOO_MACRO_ROUTE_V7.json"
const OUTPUT := "res://docs/design/art_trials/bamboo_v88_scene/new_blocker_audit_v89_v2.json"
const OFFSETS := [-36, -24, -12, 0, 12, 24, 36]
const SAMPLE_STRIDE := 8


func _ready() -> void:
	var map := MAP.instantiate() as Node2D
	add_child(map)
	var ecology := map.get_node_or_null("BambooV89EcologyV2")
	if ecology == null:
		push_error("V89 ecology scene not mounted")
		get_tree().quit(1)
		return
	await get_tree().physics_frame
	await get_tree().physics_frame
	var routes := _routes()
	if routes.size() != 6:
		push_error("Expected six existing Bamboo curves")
		get_tree().quit(1)
		return
	var foot := RectangleShape2D.new()
	foot.size = Vector2(12, 6)
	var space := map.get_world_2d().direct_space_state
	var total := 0
	var new_hits: Array[Dictionary] = []
	var existing_hits := 0
	var route_counts := {}
	for route_name in routes:
		var baked := _curve(routes[route_name]).get_baked_points()
		var count := 0
		for index in range(0, baked.size(), SAMPLE_STRIDE):
			var center := baked[index]
			var tangent := baked[mini(index + 3, baked.size() - 1)] - baked[maxi(index - 3, 0)]
			if tangent.length_squared() < 0.0001:
				continue
			var normal := tangent.orthogonal().normalized()
			for offset in OFFSETS:
				var point := center + normal * float(offset)
				if point.x < 7 or point.x > 2041 or point.y < 7 or point.y > 1145:
					continue
				var query := PhysicsShapeQueryParameters2D.new()
				query.shape = foot
				query.transform = Transform2D(0.0, point)
				query.collision_mask = 1
				query.collide_with_bodies = true
				query.collide_with_areas = false
				var hits := space.intersect_shape(query, 24)
				for hit in hits:
					var collider := hit["collider"] as Node
					if collider != null and ecology.is_ancestor_of(collider):
						new_hits.append({"route": route_name, "offset": offset,
							"foot": [point.x, point.y], "collider": str(collider.get_path())})
					else:
						existing_hits += 1
				total += 1
				count += 1
		route_counts[route_name] = count
	var c1_query := PhysicsShapeQueryParameters2D.new()
	c1_query.shape = foot
	c1_query.transform = Transform2D(0.0, Vector2(760, 730))
	c1_query.collision_mask = 1
	c1_query.collide_with_bodies = true
	var c1_hits := space.intersect_shape(c1_query, 24)
	var c1_new := 0
	for hit in c1_hits:
		var collider := hit["collider"] as Node
		if collider != null and ecology.is_ancestor_of(collider):
			c1_new += 1
	var result := {"scene": MAP.resource_path, "routes": route_counts,
		"offsets_px": OFFSETS, "sample_stride_baked_points": SAMPLE_STRIDE,
		"foot_shape_px": [12, 6], "queries": total,
		"new_ecology_hits": new_hits, "existing_hits": existing_hits,
		"c1_new_ecology_hits": c1_new}
	var output := FileAccess.open(OUTPUT, FileAccess.WRITE)
	if output == null:
		push_error("Cannot write V89 blocker audit")
		get_tree().quit(1)
		return
	output.store_string(JSON.stringify(result, "  "))
	output.close()
	print("V89 V2 exact-scene new-blocker audit queries=", total,
		" new_hits=", new_hits.size(), " existing_hits=", existing_hits,
		" C1_new=", c1_new, " route_counts=", route_counts)
	get_tree().quit(0 if new_hits.is_empty() and c1_new == 0 else 1)


func _routes() -> Dictionary:
	var v4_data: Variant = JSON.parse_string(FileAccess.get_file_as_string(V4))
	var v7_data: Variant = JSON.parse_string(FileAccess.get_file_as_string(V7))
	if not (v4_data is Dictionary) or not (v7_data is Dictionary):
		return {}
	var routes: Dictionary = v4_data.get("proposed_route_centerlines", {}).duplicate()
	routes["west_loop_inner"] = v7_data.get("west_loop_inner_centerline", [])
	return routes


func _curve(raw_points: Array) -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 3.0
	for index in raw_points.size():
		var point := Vector2(float(raw_points[index][0]), float(raw_points[index][1]))
		var previous := Vector2(float(raw_points[maxi(index - 1, 0)][0]),
			float(raw_points[maxi(index - 1, 0)][1]))
		var following := Vector2(float(raw_points[mini(index + 1, raw_points.size() - 1)][0]),
			float(raw_points[mini(index + 1, raw_points.size() - 1)][1]))
		var tangent := (following - previous) / 6.0
		curve.add_point(point, -tangent if index > 0 else Vector2.ZERO,
			tangent if index < raw_points.size() - 1 else Vector2.ZERO)
	return curve
