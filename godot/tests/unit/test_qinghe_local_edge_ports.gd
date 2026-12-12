extends GutTest
## Authored source/collision evidence only; native input/travel is tested by
## owning screen/Main suites and capture, not inferred from these pure helpers.

const Source := preload("res://labs/world_tile_lab/qinghe_hex_region.gd")
const Catalog := preload("res://labs/skeleton_lab/encounter_tile_catalog.gd")
const B := "tile.qinghe.bamboo_road"
const F := "tile.qinghe.eastern_fields"
const B_PORT := "edge.qinghe.bamboo_road.east_fields"
const F_PORT := "edge.qinghe.eastern_fields.west_bamboo"


func test_only_explicit_pair_has_eight_field_reciprocal_source_ports() -> void:
	for tile_id: String in Source.tile_ids():
		var definition := Source.local_map_definition(tile_id)
		var ports: Array = definition.get("edge_ports", [])
		assert_eq(ports.size(), 1 if tile_id in [B, F] else 0, tile_id)
		for port: Dictionary in ports:
			assert_eq(port.size(), 8)
			assert_true(port.has_all(["id", "edge", "destination_tile_id", "destination_port_id",
				"edge_position", "entry_position", "entry_facing", "approach_points"]))
			var from := Source.source_coords(tile_id)
			var to := Source.source_coords(port["destination_tile_id"])
			assert_true(WorldGrid.HEX_NEIGHBOR_OFFSETS.has([to[0] - from[0], to[1] - from[1]]))
			var destination := Catalog.reciprocal_edge_port(Catalog.template_for(tile_id), port["id"])
			assert_eq(destination["id"], port["destination_port_id"])
			assert_eq(destination["destination_tile_id"], tile_id)
			assert_eq(destination["destination_port_id"], port["id"])
	var b := Source.local_map_definition(B)
	b["edge_ports"][0]["entry_position"][0] = -100
	b["edge_ports"][0]["approach_points"][0][0] = -100
	assert_eq(Source.local_map_definition(B)["edge_ports"][0]["entry_position"], [2964, 687])
	assert_eq(Source.local_map_definition(B)["edge_ports"][0]["approach_points"][0], [2964, 687])
	assert_eq(Catalog.edge_port_for(Catalog.template_for(F), F_PORT)["entry_position"], [84, 783])


func test_edge_stubs_convert_origin_to_feet_and_join_existing_road() -> void:
	for tile_id: String in [B, F]:
		var template := Catalog.template_for(tile_id)
		assert_true(Catalog.is_valid_template(template), tile_id)
		var port: Dictionary = template["edge_ports"][0]
		var tagged := 0
		for route: Dictionary in template["route_paths"]:
			if not route.has("edge_port_id"):
				continue
			tagged += 1
			assert_eq(route["edge_port_id"], port["id"])
			assert_eq(route["half_width"], 42.0)
			assert_eq(route.size(), 3)
			for index in 2:
				assert_eq(_point(route["points"][index]),
					_point(port["approach_points"][index]) + Vector2(12, 33))
		assert_eq(tagged, 1)
		assert_true(Catalog.edge_position_is_walkable(template, _point(port["entry_position"])))
		assert_true(Catalog.edge_position_is_walkable(template, _point(port["edge_position"])))


func test_full_lane_and_every_segment_are_walkable_under_shared_collision() -> void:
	for tile_id: String in [B, F]:
		var template := Catalog.template_for(tile_id)
		var port: Dictionary = template["edge_ports"][0]
		var entry := _point(port["entry_position"])
		var edge := _point(port["edge_position"])
		var steps := ceili(entry.distance_to(edge) / 4.0)
		for step in steps + 1:
			for offset: float in [-32.0, -16.0, 0.0, 16.0, 32.0]:
				var pose := entry.lerp(edge, float(step) / steps) + Vector2(0, offset)
				assert_true(Catalog.edge_position_is_walkable(template, pose), str([tile_id, pose]))


func test_gate_requires_actual_boundary_lane_and_finite_outward_input() -> void:
	for tile_id: String in [B, F]:
		var template := Catalog.template_for(tile_id)
		var port: Dictionary = template["edge_ports"][0]
		var edge := _point(port["edge_position"])
		var normal := Vector2.RIGHT if port["edge"] == "east" else Vector2.LEFT
		assert_eq(Catalog.edge_port_at_position(template, edge, normal), port)
		assert_eq(Catalog.edge_port_at_position(template, edge + Vector2(0, 32), normal + Vector2.DOWN), port)
		for bad_axis: Vector2 in [Vector2.ZERO, -normal, Vector2.UP, Vector2(INF, 0), Vector2(NAN, 0)]:
			assert_eq(Catalog.edge_port_at_position(template, edge, bad_axis), {})
		for bad_position: Vector2 in [edge - normal, edge + Vector2(0, 32.01),
				edge + Vector2(0, -32.01), Vector2(INF, edge.y), Vector2(NAN, edge.y)]:
			assert_eq(Catalog.edge_port_at_position(template, bad_position, normal), {})
		assert_eq(Catalog.edge_port_for(template, "not_a_source_port"), {})
		var copy := Catalog.edge_port_for(template, port["id"])
		copy["edge_position"][0] = -200
		assert_eq(Catalog.edge_port_for(template, port["id"]), port)


func test_missing_extra_cross_tile_and_forged_port_fields_are_rejected() -> void:
	var template := Catalog.template_for(B)
	var bad := template.duplicate(true)
	bad.erase("edge_ports")
	assert_false(Catalog.is_valid_template(bad))
	for key: String in ["id", "edge", "destination_tile_id", "destination_port_id", "entry_facing"]:
		bad = template.duplicate(true)
		bad["edge_ports"][0][key] = "forged"
		assert_false(Catalog.is_valid_template(bad), key)
	for key: String in ["edge_position", "entry_position", "approach_points"]:
		bad = template.duplicate(true)
		bad["edge_ports"][0][key] = []
		assert_false(Catalog.is_valid_template(bad), key)
	bad = template.duplicate(true)
	bad["edge_ports"][0]["cost"] = 0
	assert_false(Catalog.is_valid_template(bad), "port never owns travel policy")
	bad = template.duplicate(true)
	bad["edge_ports"].append(bad["edge_ports"][0].duplicate(true))
	assert_false(Catalog.is_valid_template(bad))
	bad = Catalog.template_for("tile.qinghe.south_fields")
	bad["edge_ports"] = template["edge_ports"].duplicate(true)
	assert_false(Catalog.is_valid_template(bad), "another profile cannot inherit a port")
	assert_eq(Catalog.edge_port_at_position(bad, Vector2(3040, 687), Vector2.RIGHT), {})


func test_stub_identity_geometry_and_new_collision_cannot_silently_block_lane() -> void:
	var template := Catalog.template_for(B)
	for replacement: Variant in ["wrong_port", null, 1]:
		var bad := template.duplicate(true)
		bad["route_paths"][-1]["edge_port_id"] = replacement
		assert_false(Catalog.is_valid_template(bad))
	var bad := template.duplicate(true)
	bad["route_paths"][-1]["points"][1][1] += 1
	assert_false(Catalog.is_valid_template(bad), "renderer follows exact source feet")
	bad = template.duplicate(true)
	bad["route_paths"][-1]["half_width"] = 16
	assert_false(Catalog.is_valid_template(bad))
	bad = template.duplicate(true)
	bad["route_paths"].pop_back()
	assert_false(Catalog.is_valid_template(bad))
	bad = template.duplicate(true)
	# A physical0.1px obstacle between old4px samples must fail exact lane
	# intersection. It is a valid native-region prop, not malformed metadata.
	bad["region_props"].append({"texture": "res://labs/skeleton_lab/assets/compound_landscape_v1/grass_tufts32.png",
		"position": [3000, 688], "size": [32, 32], "feet_anchor": [16, 16],
		"blockers": [[1.5, 1.5, 0.1, 0.1]]})
	bad["continuous_landscape"] = SkeletonContinuousFieldLayout.build(bad)
	assert_false(Catalog.is_valid_template(bad), "a thin real obstacle blocks the full source lane")


func test_legacy_and_other_compounds_keep_no_implicit_edge_ability() -> void:
	var legacy := (Catalog.TEMPLATES[B] as Dictionary).duplicate(true)
	assert_true(Catalog.is_valid_template(legacy))
	assert_eq(Catalog.edge_port_for(legacy, B_PORT), {})
	assert_false(Catalog.edge_position_is_walkable(legacy, Vector2(8, 783)))
	assert_eq(Catalog.edge_port_at_position(legacy, Vector2(8, 783), Vector2.LEFT), {})
	assert_eq(Catalog.reciprocal_edge_port(legacy, B_PORT), {})
	for tile_id: String in Source.tile_ids():
		if tile_id in [B, F]:
			continue
		var template := Catalog.template_for(tile_id)
		assert_true(Catalog.is_valid_template(template), tile_id)
		assert_eq(Catalog.edge_port_for(template, B_PORT), {})
		assert_false(Catalog.edge_position_is_walkable(template, Vector2(3040, 687)))
		assert_eq(Catalog.edge_port_at_position(template, Vector2(3040, 687), Vector2.RIGHT), {})
	legacy["edge_ports"] = []
	assert_true(Catalog.is_valid_template(legacy), "empty optional legacy data adds no ability")


func _point(value: Array) -> Vector2:
	return Vector2(float(value[0]), float(value[1]))
