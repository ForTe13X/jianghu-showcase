class_name BambooSceneRegion
extends RefCounted
## Deterministic combat projection of the actual continuous Bamboo exterior.
## This policy intentionally blocks whole 32px cells touched by source solids.
## It does not grant encounter authority, actor stats, movement costs or exits.

const Source := preload("res://game/world/bamboo_field_source.gd")
const SCHEMA_VERSION := 1
const POLICY_ID := "bamboo_continuous_32px_positive_overlap_snap64_margin4_v1"
const CELL_SUBPX := 32000
const CELL_PIXELS := 32
const MAX_CELLS := 4096
const PARTICIPANT_MARGIN := 4
const MAX_SNAP_SUBPX := 64000
const ACTOR_IDS := ["player", "scout", "raider"]
const FACINGS := ["north", "east", "south", "west"]
const DIRECTIONS := [[0, -1], [1, 0], [0, 1], [-1, 0]]
const MAX_DATA_DEPTH := 16
const MAX_DATA_VALUES := 100000


static func extract(context: Source.Context, projection: Variant) -> Dictionary:
	if not _context_valid(context):
		return _failed("A compiled canonical Bamboo source is required")
	if not projection is Dictionary or not _plain(projection) \
			or not _keys(projection, ["player", "actors"]) \
			or not projection["actors"] is Dictionary \
			or not _keys(projection["actors"], ["herbalist", "scout", "raider"]):
		return _failed("The validated Visit.project player/actors projection is required")
	var starts: Dictionary = {}
	for actor_id: String in ["player", "herbalist", "scout", "raider"]:
		var row: Variant = projection["player"] if actor_id == "player" else projection["actors"][actor_id]
		if not _pose(row) or not context.body_is_walkable(row["body_subpx"], actor_id):
			return _failed("Invalid source pose: " + actor_id)
		if actor_id != "herbalist":
			starts[actor_id] = row.duplicate(true)
	return _build(context, starts)


static func validate(context: Source.Context, geometry: Variant) -> bool:
	if not _context_valid(context) or not geometry is Dictionary or not _plain(geometry):
		return false
	var starts: Variant = geometry.get("projected_starts")
	if not starts is Dictionary or not _keys(starts, ACTOR_IDS):
		return false
	for actor_id: String in ACTOR_IDS:
		if not _pose(starts[actor_id]) \
				or not context.body_is_walkable(starts[actor_id]["body_subpx"], actor_id):
			return false
	# Rebuild physical masks, snapping, routes and crop from pinned actual starts.
	# A caller-supplied self-hash or internally consistent invented board is insufficient.
	var rebuilt := _build(context, starts)
	return rebuilt["ok"] and _same(geometry, rebuilt["geometry"])


static func terminal_body(context: Source.Context, geometry: Variant, cell: Variant,
		actor_id: String = "player") -> Dictionary:
	var source_actor := {"netter": "scout", "thug": "raider"}.get(actor_id, actor_id) as String
	if source_actor not in ACTOR_IDS or not _point(cell) or not validate(context, geometry):
		return _terminal_failed("Invalid source geometry, actor or terminal cell")
	if cell[0] < 0 or cell[1] < 0 or cell[0] >= geometry["width"] or cell[1] >= geometry["height"]:
		return _terminal_failed("Terminal cell is outside the source crop")
	if geometry["terrain"][cell[1]][cell[0]] == "#":
		return _terminal_failed("Terminal cell is blocked by the projection policy")
	var origin: Array = geometry["source_grid_origin"]
	var source_cell: Array = [origin[0] + cell[0], origin[1] + cell[1]]
	var feet := _feet(source_cell)
	var body := _body(feet, _offsets(context)[source_actor])
	if not context.body_is_walkable(body, source_actor):
		return _terminal_failed("Inverse terminal body is not source-walkable")
	return {"ok": true, "body_subpx": body, "diagnostic": ""}


static func _build(context: Source.Context, starts: Dictionary) -> Dictionary:
	var world := context.world_size_subpx()
	var width := world.x / CELL_SUBPX
	var height := world.y / CELL_SUBPX
	var offsets := _offsets(context)
	var masks := _masks(context, width, height, offsets)
	var blocked: PackedByteArray = masks["blocked"]
	var anchors: Dictionary = {}
	var occupied: Dictionary = {}
	for actor_id: String in ACTOR_IDS:
		var actual_body: Array = starts[actor_id]["body_subpx"]
		var offset: Array = offsets[actor_id]
		var actual_feet: Array = [actual_body[0] + offset[0], actual_body[1] + offset[1]]
		var snap := _snap(context, actor_id, actual_body, actual_feet, offset,
			width, height, blocked, occupied)
		if snap.is_empty():
			return _failed("No distinct source-clear cell center within 64px for " + actor_id)
		var source_cell: Array = snap["source_cell"]
		occupied[source_cell[1] * width + source_cell[0]] = true
		anchors[actor_id] = {"actual_body_subpx": actual_body.duplicate(),
			"actual_feet_subpx": actual_feet, "snapped_body_subpx": snap["body_subpx"],
			"snapped_feet_subpx": _feet(source_cell), "source_cell": source_cell,
			"snap_distance_squared_subpx": snap["distance_squared"],
			"source_segment_clear": true, "facing": starts[actor_id]["facing"]}
	var routes := _routes(width, height, blocked, anchors)
	if routes.is_empty():
		return _failed("The actual snapped participants have no shared cardinal source route")
	# Full-cell conservative raster implies clear cardinal center segments. Also
	# retain exact owning-source proof of every admitted connecting route segment.
	for target: String in ["scout", "raider"]:
		var path: Array = routes[target]
		for index in range(1, path.size()):
			for actor_id: String in ACTOR_IDS:
				if not context.segment_is_clear(_body(_feet(path[index - 1]), offsets[actor_id]),
						_body(_feet(path[index]), offsets[actor_id]), actor_id):
					return _failed("A projected cardinal route failed exact continuous source proof")
	var bounds := _bounds(width, height, anchors, routes)
	if bounds[2] * bounds[3] > MAX_CELLS:
		return _failed("Actual starts, connecting routes and four-cell source margins exceed 4096 cells")
	var terrain: Array[String] = []
	var height_rows: Array = []
	var blocked_cells: Array = []
	var obstacle_cells: Array = []
	var boundary_cells: Array = []
	for y in range(bounds[3]):
		var row := ""
		var heights: Array = []
		for x in range(bounds[2]):
			var source_index: int = (y + bounds[1]) * width + x + bounds[0]
			row += "#" if blocked[source_index] else "."
			heights.append(0)
			if blocked[source_index]:
				blocked_cells.append([x, y])
			if masks["obstacles"][source_index]:
				obstacle_cells.append([x, y])
			if masks["boundaries"][source_index]:
				boundary_cells.append([x, y])
		terrain.append(row)
		height_rows.append(heights)
	for actor_id: String in ACTOR_IDS:
		var source_cell: Array = anchors[actor_id]["source_cell"]
		anchors[actor_id]["cell"] = [source_cell[0] - bounds[0], source_cell[1] - bounds[1]]
	var geometry := {"schema_version": SCHEMA_VERSION, "projection_policy_id": POLICY_ID,
		"source_id": context.source_id(), "source_hash": context.source_hash(),
		"geometry_id": context.geometry_id(), "source_world_size_subpx": [world.x, world.y],
		"source_grid_bounds": [0, 0, width, height], "source_grid_origin": [bounds[0], bounds[1]],
		"source_pixel_origin": [bounds[0] * CELL_PIXELS, bounds[1] * CELL_PIXELS],
		"source_origin_subpx": [bounds[0] * CELL_SUBPX, bounds[1] * CELL_SUBPX],
		"cell_size_subpx": CELL_SUBPX, "selected_bounds": bounds,
		"width": bounds[2], "height": bounds[3], "terrain": terrain,
		"blocked_cells": blocked_cells, "obstacle_blocked_cells": obstacle_cells,
		"source_boundary_blocked_cells": boundary_cells,
		"obstacle_policy": "positive_area_overlap_half_open_source_rectangles",
		"boundary_policy": "common_actor_legal_centers_not_rendered_walls",
		"height_policy": "flat_h0", "height_rows": height_rows, "lightness_links": [],
		"projected_starts": starts.duplicate(true), "actor_anchors": anchors,
		"connecting_source_routes": routes, "source_available_margin_cells": PARTICIPANT_MARGIN}
	return {"ok": true, "geometry": geometry, "diagnostic": ""}


static func _masks(context: Source.Context, width: int, height: int, offsets: Dictionary) -> Dictionary:
	var obstacles := PackedByteArray()
	var boundaries := PackedByteArray()
	var blocked := PackedByteArray()
	obstacles.resize(width * height)
	boundaries.resize(width * height)
	blocked.resize(width * height)
	for rect: Array in context.collision_rectangles_subpx():
		# Integer inclusive raster endpoints implement positive-area overlap: a
		# rectangle ending exactly on a cell edge never blocks the next cell.
		var left := maxi(0, int(rect[0]) / CELL_SUBPX)
		var top := maxi(0, int(rect[1]) / CELL_SUBPX)
		var right := mini(width - 1, (int(rect[0]) + int(rect[2]) - 1) / CELL_SUBPX)
		var bottom := mini(height - 1, (int(rect[1]) + int(rect[3]) - 1) / CELL_SUBPX)
		for y in range(top, bottom + 1):
			for x in range(left, right + 1):
				obstacles[y * width + x] = 1
				blocked[y * width + x] = 1
	# Boundary exclusions are actual body/feet bounds, not source obstacles.
	# Determine them independently even where a real obstacle also exists.
	var snapshot := context.snapshot()
	var body_bounds: Array = context.player_body_bounds_subpx()
	var margin: Array = snapshot["edge_margin_subpx"]
	var world := context.world_size_subpx()
	for y in range(height):
		for x in range(width):
			var feet := _feet([x, y])
			var excluded := false
			for actor_id: String in ACTOR_IDS:
				var body := _body(feet, offsets[actor_id])
				if actor_id == "player":
					excluded = body[0] < body_bounds[0] or body[1] < body_bounds[1] \
						or body[0] > body_bounds[2] or body[1] > body_bounds[3] \
						or feet[0] < margin[0] or feet[1] < margin[1] \
						or feet[0] >= world.x - margin[0] or feet[1] >= world.y - margin[1]
				else:
					excluded = body[0] < 0 or body[1] < 0 or body[0] >= world.x or body[1] >= world.y \
						or feet[0] < 0 or feet[1] < 0 or feet[0] >= world.x or feet[1] >= world.y
				if excluded:
					boundaries[y * width + x] = 1
					blocked[y * width + x] = 1
					break
	return {"obstacles": obstacles, "boundaries": boundaries, "blocked": blocked}


static func _snap(context: Source.Context, actor_id: String, actual_body: Array,
		actual_feet: Array, offset: Array, width: int, height: int,
		blocked: PackedByteArray, occupied: Dictionary) -> Dictionary:
	var center_x: int = actual_feet[0] / CELL_SUBPX
	var center_y: int = actual_feet[1] / CELL_SUBPX
	var candidates: Array = []
	for y in range(maxi(0, center_y - 3), mini(height, center_y + 4)):
		for x in range(maxi(0, center_x - 3), mini(width, center_x + 4)):
			if blocked[y * width + x] or occupied.has(y * width + x):
				continue
			var feet := _feet([x, y])
			var dx: int = feet[0] - actual_feet[0]
			var dy: int = feet[1] - actual_feet[1]
			var distance_squared := dx * dx + dy * dy
			if distance_squared <= MAX_SNAP_SUBPX * MAX_SNAP_SUBPX:
				candidates.append({"source_cell": [x, y], "distance_squared": distance_squared})
	candidates.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		if a["distance_squared"] != b["distance_squared"]:
			return a["distance_squared"] < b["distance_squared"]
		if a["source_cell"][1] != b["source_cell"][1]:
			return a["source_cell"][1] < b["source_cell"][1]
		return a["source_cell"][0] < b["source_cell"][0])
	for candidate: Dictionary in candidates:
		var body := _body(_feet(candidate["source_cell"]), offset)
		if context.segment_is_clear(actual_body, body, actor_id):
			candidate["body_subpx"] = body
			return candidate
	return {}


static func _routes(width: int, height: int, blocked: PackedByteArray, anchors: Dictionary) -> Dictionary:
	var start: Array = anchors["player"]["source_cell"]
	var first: int = start[1] * width + start[0]
	var parents := PackedInt32Array()
	parents.resize(width * height)
	parents.fill(-1)
	parents[first] = first
	var queue: Array[int] = [first]
	var cursor := 0
	while cursor < queue.size():
		var index: int = queue[cursor]
		cursor += 1
		var x := index % width
		var y := index / width
		for direction: Array in DIRECTIONS:
			var nx: int = x + direction[0]
			var ny: int = y + direction[1]
			if nx < 0 or ny < 0 or nx >= width or ny >= height:
				continue
			var next := ny * width + nx
			if blocked[next] or parents[next] != -1:
				continue
			parents[next] = index
			queue.append(next)
	var result: Dictionary = {}
	for target: String in ["scout", "raider"]:
		var cell: Array = anchors[target]["source_cell"]
		var index: int = cell[1] * width + cell[0]
		if parents[index] == -1:
			return {}
		var path: Array = []
		while index != first:
			path.append([index % width, index / width])
			index = parents[index]
		path.append(start.duplicate())
		path.reverse()
		result[target] = path
	return result


static func _bounds(width: int, height: int, anchors: Dictionary, routes: Dictionary) -> Array:
	var left := width - 1
	var top := height - 1
	var right := 0
	var bottom := 0
	var cells: Array = []
	for actor_id: String in ACTOR_IDS:
		cells.append(anchors[actor_id]["source_cell"])
		var feet: Array = anchors[actor_id]["actual_feet_subpx"]
		cells.append([int(feet[0]) / CELL_SUBPX, int(feet[1]) / CELL_SUBPX])
	for target: String in ["scout", "raider"]:
		cells.append_array(routes[target])
	for cell: Array in cells:
		left = mini(left, cell[0])
		top = mini(top, cell[1])
		right = maxi(right, cell[0])
		bottom = maxi(bottom, cell[1])
	left = maxi(0, left - PARTICIPANT_MARGIN)
	top = maxi(0, top - PARTICIPANT_MARGIN)
	right = mini(width - 1, right + PARTICIPANT_MARGIN)
	bottom = mini(height - 1, bottom + PARTICIPANT_MARGIN)
	return [left, top, right - left + 1, bottom - top + 1]


static func _context_valid(context: Source.Context) -> bool:
	return context != null and context.is_valid() and context.source_id() == Source.SOURCE_ID \
		and context.world_size_subpx() == Vector2i(3072000, 2048000) \
		and not context.source_hash().is_empty() and not context.geometry_id().is_empty()


static func _offsets(context: Source.Context) -> Dictionary:
	var player := context.player_foot_offset_subpx()
	var actors := context.actor_definitions()
	return {"player": [player.x, player.y], "scout": actors["scout"]["foot_offset_subpx"],
		"raider": actors["raider"]["foot_offset_subpx"]}


static func _feet(cell: Array) -> Array:
	return [int(cell[0]) * CELL_SUBPX + CELL_SUBPX / 2,
		int(cell[1]) * CELL_SUBPX + CELL_SUBPX / 2]


static func _body(feet: Array, offset: Array) -> Array:
	return [int(feet[0]) - int(offset[0]), int(feet[1]) - int(offset[1])]


static func _pose(value: Variant) -> bool:
	return value is Dictionary and _keys(value, ["body_subpx", "facing"]) \
		and _point(value["body_subpx"]) and typeof(value["facing"]) == TYPE_STRING \
		and value["facing"] in FACINGS


static func _point(value: Variant) -> bool:
	return value is Array and value.size() == 2 \
		and typeof(value[0]) == TYPE_INT and typeof(value[1]) == TYPE_INT


static func _keys(value: Dictionary, expected: Array) -> bool:
	if value.size() != expected.size():
		return false
	for key: String in expected:
		if not value.has(key):
			return false
	return true


static func _plain(value: Variant, depth: int = 0, budget: Array = []) -> bool:
	if depth == 0:
		budget = [MAX_DATA_VALUES]
	budget[0] -= 1
	if depth > MAX_DATA_DEPTH or budget[0] < 0:
		return false
	match typeof(value):
		TYPE_BOOL, TYPE_INT, TYPE_STRING:
			return true
		TYPE_ARRAY:
			for child: Variant in value:
				if not _plain(child, depth + 1, budget):
					return false
			return true
		TYPE_DICTIONARY:
			for key: Variant in value:
				if typeof(key) != TYPE_STRING or not _plain(value[key], depth + 1, budget):
					return false
			return true
	return false


static func _same(actual: Variant, expected: Variant) -> bool:
	if typeof(actual) != typeof(expected):
		return false
	if actual is Array:
		if actual.size() != expected.size():
			return false
		for index in actual.size():
			if not _same(actual[index], expected[index]):
				return false
		return true
	if actual is Dictionary:
		if actual.size() != expected.size():
			return false
		for key: String in expected:
			if not actual.has(key) or not _same(actual[key], expected[key]):
				return false
		return true
	return actual == expected


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "geometry": {}, "diagnostic": diagnostic}


static func _terminal_failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "body_subpx": [], "diagnostic": diagnostic}
