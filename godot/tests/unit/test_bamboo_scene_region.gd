extends GutTest

const Source := preload("res://game/world/bamboo_field_source.gd")
const Region := preload("res://game/battle/bamboo_scene_region.gd")
const Hash := preload("res://core/state_hash.gd")
const ACTORS := ["player", "scout", "raider"]


func test_actual_spawn_preserves_source_identity_and_safe_distinct_centers() -> void:
	var context := Source.compile()
	assert_not_null(context)
	if context == null:
		return
	var projection := _projection(context)
	var result := Region.extract(context, projection)
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]:
		return
	var geometry: Dictionary = result["geometry"]
	assert_true(Region.validate(context, geometry))
	assert_eq(geometry["source_id"], context.source_id())
	assert_eq(geometry["source_hash"], context.source_hash())
	assert_eq(geometry["geometry_id"], context.geometry_id())
	assert_eq(geometry["projection_policy_id"], Region.POLICY_ID)
	assert_eq(geometry["source_grid_bounds"], [0, 0, 96, 64])
	assert_eq(geometry["cell_size_subpx"], 32000)
	assert_lte(geometry["width"] * geometry["height"], 4096)
	assert_eq(geometry["actor_anchors"].size(), 3)
	assert_false(geometry["actor_anchors"].has("herbalist"), "ambient source actor receives no combat anchor")
	assert_eq(geometry["height_policy"], "flat_h0")
	assert_eq(geometry["lightness_links"], [])
	assert_eq(geometry["source_grid_origin"], [26, 14])
	assert_eq(geometry["selected_bounds"], [26, 14, 39, 30])
	assert_eq(geometry["source_pixel_origin"], [832, 448])
	assert_eq(geometry["source_origin_subpx"], [832000, 448000])
	var cells: Array = []
	var expected := {"player": [30, 21], "scout": [35, 18], "raider": [60, 39]}
	for actor_id: String in ACTORS:
		var anchor: Dictionary = geometry["actor_anchors"][actor_id]
		assert_eq(anchor["source_cell"], expected[actor_id])
		assert_false(cells.has(anchor["cell"]))
		cells.append(anchor["cell"])
		assert_eq(anchor["actual_body_subpx"], _pose(projection, actor_id)["body_subpx"])
		assert_eq(anchor["facing"], _pose(projection, actor_id)["facing"])
		assert_true(anchor["source_segment_clear"])
		assert_true(context.segment_is_clear(anchor["actual_body_subpx"], anchor["snapped_body_subpx"], actor_id))
		assert_lte(anchor["snap_distance_squared_subpx"], 64000 * 64000)
		assert_eq(anchor["snapped_feet_subpx"], _feet(anchor["source_cell"]))


func test_every_crop_cell_has_independent_positive_overlap_and_walkability_oracles() -> void:
	var context := Source.compile()
	assert_not_null(context)
	if context == null:
		return
	var result := Region.extract(context, _projection(context))
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]:
		return
	var geometry: Dictionary = result["geometry"]
	var origin: Array = geometry["source_grid_origin"]
	var rectangles := context.collision_rectangles_subpx()
	var mask_mismatches: Array = []
	var illegal_open_cells: Array = []
	var unexpected_heights: Array = []
	var offsets := _offsets(context)
	for y in range(geometry["height"]):
		for x in range(geometry["width"]):
			var local: Array = [x, y]
			var global_cell: Array = [origin[0] + x, origin[1] + y]
			var overlap := false
			for rect: Array in rectangles:
				if _positive_overlap(global_cell, rect):
					overlap = true
					break
			if overlap != geometry["obstacle_blocked_cells"].has(local):
				mask_mismatches.append(local)
			var blocked: bool = geometry["blocked_cells"].has(local)
			if blocked != (geometry["terrain"][y][x] == "#") \
					or blocked != (overlap or geometry["source_boundary_blocked_cells"].has(local)):
				mask_mismatches.append(local)
			if geometry["height_rows"][y][x] != 0:
				unexpected_heights.append(local)
			if not blocked:
				for actor_id: String in ACTORS:
					if not context.body_is_walkable(_body(_feet(global_cell), offsets[actor_id]), actor_id):
						illegal_open_cells.append([actor_id, local])
	assert_eq(mask_mismatches, [], "positive-area source overlap and exact union determine every cell")
	assert_eq(illegal_open_cells, [], "every open cell center is legal for all source participant bodies")
	assert_eq(unexpected_heights, [], "no visual slope is promoted to invented combat height")
	# A source rectangle ending at an exact grid edge does not block its neighbor.
	assert_true(_positive_overlap([1, 1], [32000, 32000, 32000, 32000]))
	assert_false(_positive_overlap([2, 1], [32000, 32000, 32000, 32000]))
	assert_false(_positive_overlap([1, 2], [32000, 32000, 32000, 32000]))


func test_routes_are_cardinal_source_clear_and_crop_keeps_four_available_margins() -> void:
	var context := Source.compile()
	assert_not_null(context)
	if context == null:
		return
	var result := Region.extract(context, _projection(context))
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]:
		return
	var geometry: Dictionary = result["geometry"]
	var anchors: Dictionary = geometry["actor_anchors"]
	var all_cells: Array = []
	var errors: Array = []
	var offsets := _offsets(context)
	for actor_id: String in ACTORS:
		all_cells.append(anchors[actor_id]["source_cell"])
		var feet: Array = anchors[actor_id]["actual_feet_subpx"]
		all_cells.append([int(feet[0]) / 32000, int(feet[1]) / 32000])
	for target: String in ["scout", "raider"]:
		var path: Array = geometry["connecting_source_routes"][target]
		assert_eq(path[0], anchors["player"]["source_cell"])
		assert_eq(path[-1], anchors[target]["source_cell"])
		all_cells.append_array(path)
		for index in range(path.size()):
			var local := [path[index][0] - geometry["source_grid_origin"][0],
				path[index][1] - geometry["source_grid_origin"][1]]
			if geometry["terrain"][local[1]][local[0]] == "#":
				errors.append(local)
			if index == 0:
				continue
			var dx: int = path[index][0] - path[index - 1][0]
			var dy: int = path[index][1] - path[index - 1][1]
			if absi(dx) + absi(dy) != 1:
				errors.append(path[index])
			for actor_id: String in ACTORS:
				if not context.segment_is_clear(_body(_feet(path[index - 1]), offsets[actor_id]),
						_body(_feet(path[index]), offsets[actor_id]), actor_id):
					errors.append([actor_id, path[index]])
	assert_eq(errors, [], "both continuous source routes admit every participant without tunneling")
	var min_x := 95
	var min_y := 63
	var max_x := 0
	var max_y := 0
	for cell: Array in all_cells:
		min_x = mini(min_x, cell[0])
		min_y = mini(min_y, cell[1])
		max_x = maxi(max_x, cell[0])
		max_y = maxi(max_y, cell[1])
	var left := maxi(0, min_x - 4)
	var top := maxi(0, min_y - 4)
	var right := mini(95, max_x + 4)
	var bottom := mini(63, max_y + 4)
	assert_eq(geometry["selected_bounds"], [left, top, right - left + 1, bottom - top + 1])


func test_extraction_is_deterministic_detached_and_never_mutates_source_or_input() -> void:
	var context := Source.compile()
	assert_not_null(context)
	if context == null:
		return
	var projection := _projection(context)
	var initial := projection.duplicate(true)
	var source_before := context.snapshot()
	var first := Region.extract(context, projection)
	assert_true(first["ok"], first["diagnostic"])
	if not first["ok"]:
		return
	var baseline: Dictionary = first["geometry"].duplicate(true)
	assert_eq(projection, initial)
	assert_eq(Region.extract(context, projection)["geometry"], baseline)
	first["geometry"]["actor_anchors"]["scout"]["actual_body_subpx"][0] = 0
	first["geometry"]["projected_starts"]["raider"]["body_subpx"][0] = 0
	first["geometry"]["height_rows"][0][0] = 7
	first["geometry"]["connecting_source_routes"]["scout"][0][0] = 0
	first["geometry"]["terrain"][0] = "corrupted"
	projection["actors"]["raider"]["body_subpx"][0] = 0
	assert_eq(Region.extract(context, initial)["geometry"], baseline)
	assert_eq(context.snapshot(), source_before)
	assert_eq(initial["actors"]["raider"]["body_subpx"], [1912000, 1230000])
	var other: int = baseline["height_rows"][1][0]
	baseline["height_rows"][0][0] = 9
	assert_eq(baseline["height_rows"][1][0], other, "height rows do not alias each other")


func test_geometry_validation_rebuilds_physical_policy_and_rejects_tampering() -> void:
	var context := Source.compile()
	assert_not_null(context)
	if context == null:
		return
	var result := Region.extract(context, _projection(context))
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]:
		return
	var geometry: Dictionary = result["geometry"]
	for key: String in ["source_id", "source_hash", "geometry_id", "projection_policy_id"]:
		var bad := geometry.duplicate(true)
		bad[key] = "forged"
		assert_false(Region.validate(context, bad), key + " pin cannot be substituted")
	var bad := geometry.duplicate(true)
	bad["source_grid_origin"][0] += 1
	assert_false(Region.validate(context, bad))
	bad = geometry.duplicate(true)
	bad["actor_anchors"]["scout"]["cell"][0] += 1
	assert_false(Region.validate(context, bad))
	bad = geometry.duplicate(true)
	bad["actor_anchors"]["raider"]["source_segment_clear"] = false
	assert_false(Region.validate(context, bad))
	bad = geometry.duplicate(true)
	bad["height_rows"][0][0] = 1
	assert_false(Region.validate(context, bad))
	bad = geometry.duplicate(true)
	bad["lightness_links"].append({"invented": true})
	assert_false(Region.validate(context, bad))
	bad = geometry.duplicate(true)
	bad["width"] = float(bad["width"])
	assert_false(Region.validate(context, bad), "whole floats do not replace integer projection grammar")
	bad = geometry.duplicate(true)
	bad["source_hash"] = Hash.of(bad)
	assert_false(Region.validate(context, bad), "a self-hash does not prove canonical source geometry")
	bad = geometry.duplicate(true)
	bad["projected_starts"]["herbalist"] = {"body_subpx": [914000, 580000], "facing": "east"}
	assert_false(Region.validate(context, bad))
	bad = geometry.duplicate(true)
	bad["unexpected"] = true
	assert_false(Region.validate(context, bad))
	bad = geometry.duplicate(true)
	bad["terrain"][0] = bad["terrain"][0].replace("#", ".")
	# The top-left row may have no obstacle; remove an actual blocked cell instead.
	var blocked: Array = geometry["blocked_cells"][0]
	bad["terrain"][blocked[1]] = bad["terrain"][blocked[1]].substr(0, blocked[0]) + "." \
		+ bad["terrain"][blocked[1]].substr(blocked[0] + 1)
	assert_false(Region.validate(context, bad))


func test_terminal_inverse_uses_exact_source_center_body_and_closed_actor_mapping() -> void:
	var context := Source.compile()
	assert_not_null(context)
	if context == null:
		return
	var result := Region.extract(context, _projection(context))
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]:
		return
	var geometry: Dictionary = result["geometry"]
	for actor_id: String in ACTORS:
		var anchor: Dictionary = geometry["actor_anchors"][actor_id]
		var inverse := Region.terminal_body(context, geometry, anchor["cell"], actor_id)
		assert_true(inverse["ok"], inverse["diagnostic"])
		assert_eq(inverse["body_subpx"], anchor["snapped_body_subpx"])
		assert_true(context.body_is_walkable(inverse["body_subpx"], actor_id))
	assert_eq(Region.terminal_body(context, geometry, geometry["actor_anchors"]["scout"]["cell"], "netter"),
		Region.terminal_body(context, geometry, geometry["actor_anchors"]["scout"]["cell"], "scout"))
	assert_eq(Region.terminal_body(context, geometry, geometry["actor_anchors"]["raider"]["cell"], "thug"),
		Region.terminal_body(context, geometry, geometry["actor_anchors"]["raider"]["cell"], "raider"))
	for invalid: Variant in [[-1, 0], [geometry["width"], 0], [0, geometry["height"]], [0.0, 0], [], [0, 0, 0]]:
		assert_false(Region.terminal_body(context, geometry, invalid)["ok"])
	assert_false(Region.terminal_body(context, geometry, geometry["blocked_cells"][0])["ok"])
	assert_false(Region.terminal_body(context, geometry, geometry["actor_anchors"]["player"]["cell"], "herbalist")["ok"])
	var bad := geometry.duplicate(true)
	bad["actor_anchors"]["player"]["snapped_body_subpx"][0] += 1
	assert_false(Region.terminal_body(context, bad, geometry["actor_anchors"]["player"]["cell"])["ok"])


func test_east_entry_boundary_exclusions_are_not_invented_physical_walls() -> void:
	var context := Source.compile()
	assert_not_null(context)
	if context == null:
		return
	var projection := _projection(context)
	projection["player"]["body_subpx"] = context.entry_body_subpx("east")
	var result := Region.extract(context, projection)
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]:
		return
	var geometry: Dictionary = result["geometry"]
	assert_gt(geometry["source_boundary_blocked_cells"].size(), 0)
	assert_eq(geometry["boundary_policy"], "common_actor_legal_centers_not_rendered_walls")
	var origin: Array = geometry["source_grid_origin"]
	var only_boundary := 0
	for cell: Array in geometry["source_boundary_blocked_cells"]:
		assert_eq(cell[0] + origin[0], 95, "east actor-body clamp excludes the last source center")
		assert_true(geometry["blocked_cells"].has(cell))
		if not geometry["obstacle_blocked_cells"].has(cell):
			only_boundary += 1
	assert_gt(only_boundary, 0, "real source boundary is distinguishable from obstacle rendering")


func test_invalid_inputs_fail_closed_without_returning_partial_geometry() -> void:
	var context := Source.compile()
	assert_not_null(context)
	if context == null:
		return
	var projection := _projection(context)
	for input: Variant in [null, [], {}, {"player": {}, "actors": {}}, projection["player"]]:
		var result := Region.extract(context, input)
		assert_false(result["ok"])
		assert_eq(result["geometry"], {})
	assert_false(Region.extract(null, projection)["ok"])
	assert_false(Region.extract(Source.Context.new(), projection)["ok"])
	for actor_id: String in ["player", "herbalist", "scout", "raider"]:
		var bad := projection.duplicate(true)
		_pose(bad, actor_id)["body_subpx"] = [-1, -1]
		assert_false(Region.extract(context, bad)["ok"], "illegal actual source body " + actor_id)
		bad = projection.duplicate(true)
		_pose(bad, actor_id)["facing"] = "diagonal"
		assert_false(Region.extract(context, bad)["ok"])
	var bad := projection.duplicate(true)
	bad["actors"].erase("scout")
	assert_false(Region.extract(context, bad)["ok"])
	bad = projection.duplicate(true)
	bad["actors"]["scout"]["hp"] = 99
	assert_false(Region.extract(context, bad)["ok"], "view or character authority cannot enter source pose")
	bad = projection.duplicate(true)
	bad["player"]["body_subpx"][0] = 966000.0
	assert_false(Region.extract(context, bad)["ok"])
	assert_false(Region.validate(context, {"projected_starts": {}}))
	assert_false(Region.validate(null, {}))


func test_synthetic_far_apart_source_legal_poses_cannot_bypass_kernel_cell_cap() -> void:
	# Deliberately non-patrol test poses exercise the pure crop rejection. They
	# do not claim a world encounter can supply these hostile positions.
	var context := Source.compile()
	assert_not_null(context)
	if context == null:
		return
	var projection := _projection(context)
	projection["player"]["body_subpx"] = [36000, 1967000]
	projection["actors"]["raider"]["body_subpx"] = [3008000, 7000]
	assert_true(context.body_is_walkable(projection["player"]["body_subpx"]))
	assert_true(context.body_is_walkable(projection["actors"]["raider"]["body_subpx"], "raider"))
	var result := Region.extract(context, projection)
	assert_false(result["ok"])
	assert_eq(result["geometry"], {})
	assert_true(result["diagnostic"].contains("4096"), result["diagnostic"])


func _projection(context: Source.Context) -> Dictionary:
	var actors: Dictionary = {}
	for actor_id: String in ["herbalist", "scout", "raider"]:
		actors[actor_id] = {"body_subpx": context.actor_definitions()[actor_id]["patrol_body_subpx"][0].duplicate(),
			"facing": "east"}
	return {"player": {"body_subpx": context.entry_body_subpx("spawn"), "facing": "south"}, "actors": actors}


func _pose(projection: Dictionary, actor_id: String) -> Dictionary:
	return projection["player"] if actor_id == "player" else projection["actors"][actor_id]


func _offsets(context: Source.Context) -> Dictionary:
	var player := context.player_foot_offset_subpx()
	var actors := context.actor_definitions()
	return {"player": [player.x, player.y], "scout": actors["scout"]["foot_offset_subpx"],
		"raider": actors["raider"]["foot_offset_subpx"]}


func _feet(cell: Array) -> Array:
	return [cell[0] * 32000 + 16000, cell[1] * 32000 + 16000]


func _body(feet: Array, offset: Array) -> Array:
	return [feet[0] - offset[0], feet[1] - offset[1]]


func _positive_overlap(cell: Array, rect: Array) -> bool:
	var left: int = cell[0] * 32000
	var top: int = cell[1] * 32000
	return left < rect[0] + rect[2] and left + 32000 > rect[0] \
		and top < rect[1] + rect[3] and top + 32000 > rect[1]
