class_name JianghuLocalCivilianSceneRegion
extends RefCounted
## Explicit bounded-region extraction. This neither replaces the whole-plane
## extractor nor authorizes attacks, escape, participant identity or persistence.

const Catalog := preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Hash := preload("res://core/state_hash.gd")
const SCHEMA_VERSION := 1
const POLICY_ID := "town_local_region_32x24_margin4_v1"
const MAX_WIDTH := 32
const MAX_HEIGHT := 24
const MAX_CELLS := 768
const PARTICIPANT_MARGIN := 4
const MAX_DATA_DEPTH := 16
const DIRECTIONS := [[0, -1], [1, 0], [0, 1], [-1, 0]]


static func extract(source_geometry: Variant, site_id: Variant, floor_id: Variant,
		player_source_cell: Variant, resident_source_cell: Variant) -> Dictionary:
	if not source_geometry is Dictionary or not _plain(source_geometry):
		return _failed("Town geometry must be a plain serializable dictionary")
	var source: Dictionary = source_geometry.duplicate(true)
	var context: Catalog.SourceContext = Catalog.compile_geometry(source)
	if context == null or not context.is_valid():
		return _failed("Town geometry failed the owning catalog validation")
	if typeof(site_id) != TYPE_STRING or typeof(floor_id) != TYPE_STRING \
			or String(site_id).is_empty() or String(floor_id).is_empty():
		return _failed("An explicit source site and floor are required")
	if not _cell(player_source_cell) or not _cell(resident_source_cell):
		return _failed("Both source cells require exactly two integers")
	if player_source_cell == resident_source_cell:
		return _failed("The two starts cannot occupy the same source cell")
	var plane: Dictionary = {}
	for row: Dictionary in source["planes"]:
		if row["site_id"] == site_id and row["floor_id"] == floor_id:
			plane = row
			break
	if plane.is_empty():
		return _failed("The selected source plane does not exist")
	if not context.address_valid(_address(site_id, floor_id, player_source_cell)) \
			or not context.address_valid(_address(site_id, floor_id, resident_source_cell)):
		return _failed("Both starts must be walkable on the selected source plane")
	var source_bounds: Array = plane["bounds"]
	var bounds := _select_bounds(source_bounds, player_source_cell, resident_source_cell)
	if bounds.is_empty():
		return _failed("The actual starts and source-available margin do not fit the bounded region")
	var origin: Array = [bounds[0], bounds[1]]
	var width: int = bounds[2]
	var height: int = bounds[3]
	var blocked: Dictionary = {}
	var blocked_cells: Array = []
	for cell: Array in plane["solid_cells"]:
		if not _inside(cell, bounds):
			continue
		var local: Array = [int(cell[0]) - int(origin[0]), int(cell[1]) - int(origin[1])]
		blocked[int(local[1]) * width + int(local[0])] = true
		blocked_cells.append(local)
	var terrain: Array[String] = []
	var height_rows: Array = []
	for y in range(height):
		var row := ""
		var heights: Array = []
		for x in range(width):
			row += "#" if blocked.has(y * width + x) else "."
			heights.append(0)
		terrain.append(row)
		height_rows.append(heights)
	var player_cell := _relative(player_source_cell, origin)
	var resident_cell := _relative(resident_source_cell, origin)
	if not _connected(terrain, width, height, player_cell, resident_cell):
		return _failed("The two starts have no cardinal route inside the selected region")
	var doors: Array = []
	for link: Dictionary in source["links"]:
		if link["kind"] != "door":
			continue
		var from_on_plane := _on_plane(link["from"], site_id, floor_id)
		var to_on_plane := _on_plane(link["to"], site_id, floor_id)
		if not from_on_plane and not to_on_plane:
			continue
		if from_on_plane and not _inside(link["from"]["cell"], bounds):
			continue
		if to_on_plane and not _inside(link["to"]["cell"], bounds):
			continue
		# The remote plane's address remains exact metadata, not a local RT cell.
		doors.append(link.duplicate(true))
	var geometry := {"schema_version": SCHEMA_VERSION, "selection_policy": POLICY_ID,
		"selection_kind": "whole_plane" if bounds == source_bounds else "participant_window",
		"source_geometry_id": source["source_id"], "source_geometry_hash": Hash.of(source),
		"site_id": site_id, "floor_id": floor_id, "source_bounds": source_bounds.duplicate(),
		"selected_bounds": bounds, "origin": origin, "width": width, "height": height,
		"terrain": terrain, "blocked_cells": blocked_cells, "height_policy": "flat_h0",
		"height_rows": height_rows,
		"starts": {"player": {"source_cell": player_source_cell.duplicate(), "cell": player_cell},
			"resident": {"source_cell": resident_source_cell.duplicate(), "cell": resident_cell}},
		"source_links": doors,
		"boundary_neighbors": _boundary_neighbors(context, site_id, floor_id, bounds)}
	return {"ok": true, "geometry": geometry, "diagnostic": ""}


static func _select_bounds(source: Array, player: Array, resident: Array) -> Array:
	var source_width: int = source[2]
	var source_height: int = source[3]
	if source_width <= MAX_WIDTH and source_height <= MAX_HEIGHT \
			and source_width * source_height <= MAX_CELLS:
		return source.duplicate()
	var width := mini(MAX_WIDTH, source_width)
	var height := mini(MAX_HEIGHT, source_height)
	var min_x := mini(int(player[0]), int(resident[0]))
	var max_x := maxi(int(player[0]), int(resident[0]))
	var min_y := mini(int(player[1]), int(resident[1]))
	var max_y := maxi(int(player[1]), int(resident[1]))
	var margin_left := maxi(int(source[0]), min_x - PARTICIPANT_MARGIN)
	var margin_right := mini(int(source[0]) + source_width - 1, max_x + PARTICIPANT_MARGIN)
	var margin_top := maxi(int(source[1]), min_y - PARTICIPANT_MARGIN)
	var margin_bottom := mini(int(source[1]) + source_height - 1, max_y + PARTICIPANT_MARGIN)
	if margin_right - margin_left + 1 > width or margin_bottom - margin_top + 1 > height:
		return []
	# Integer coordinates are bounded by the validated Town source (160x112).
	# Odd center ties choose the smaller coordinate, then clamp to source bounds.
	var x := clampi(floori(float(min_x + max_x - width + 1) * 0.5),
		int(source[0]), int(source[0]) + source_width - width)
	var y := clampi(floori(float(min_y + max_y - height + 1) * 0.5),
		int(source[1]), int(source[1]) + source_height - height)
	var result := [x, y, width, height]
	if not _inside([margin_left, margin_top], result) \
			or not _inside([margin_right, margin_bottom], result):
		return []
	return result


static func _boundary_neighbors(context: Catalog.SourceContext, site_id: String,
		floor_id: String, bounds: Array) -> Array:
	var result: Array = []
	for y in range(int(bounds[1]), int(bounds[1]) + int(bounds[3])):
		for x in range(int(bounds[0]), int(bounds[0]) + int(bounds[2])):
			var from := _address(site_id, floor_id, [x, y])
			if not context.address_valid(from):
				continue
			for direction: Array in DIRECTIONS:
				var next := [x + int(direction[0]), y + int(direction[1])]
				if _inside(next, bounds):
					continue
				var to := _address(site_id, floor_id, next)
				if context.address_valid(to):
					result.append({"cell": [x - int(bounds[0]), y - int(bounds[1])],
						"direction": direction.duplicate(), "from": from.duplicate(true), "to": to})
	return result


static func _connected(terrain: Array[String], width: int, height: int,
		start: Array, target: Array) -> bool:
	var queue: Array = [start.duplicate()]
	var seen := {int(start[1]) * width + int(start[0]): true}
	var cursor := 0
	while cursor < queue.size():
		var cell: Array = queue[cursor]
		cursor += 1
		if cell == target:
			return true
		for direction: Array in DIRECTIONS:
			var x := int(cell[0]) + int(direction[0])
			var y := int(cell[1]) + int(direction[1])
			if x < 0 or y < 0 or x >= width or y >= height:
				continue
			var index := y * width + x
			if seen.has(index) or terrain[y][x] == "#":
				continue
			seen[index] = true
			queue.append([x, y])
	return false


static func _relative(cell: Array, origin: Array) -> Array:
	return [int(cell[0]) - int(origin[0]), int(cell[1]) - int(origin[1])]


static func _inside(cell: Array, bounds: Array) -> bool:
	return int(cell[0]) >= int(bounds[0]) and int(cell[1]) >= int(bounds[1]) \
		and int(cell[0]) < int(bounds[0]) + int(bounds[2]) \
		and int(cell[1]) < int(bounds[1]) + int(bounds[3])


static func _on_plane(address: Dictionary, site_id: String, floor_id: String) -> bool:
	return address["site_id"] == site_id and address["floor_id"] == floor_id


static func _address(site_id: String, floor_id: String, cell: Array) -> Dictionary:
	return {"site_id": site_id, "floor_id": floor_id, "cell": cell.duplicate()}


static func _cell(value: Variant) -> bool:
	return value is Array and value.size() == 2 \
		and typeof(value[0]) == TYPE_INT and typeof(value[1]) == TYPE_INT


static func _plain(value: Variant, depth: int = 0) -> bool:
	if depth > MAX_DATA_DEPTH:
		return false
	match typeof(value):
		TYPE_NIL, TYPE_BOOL, TYPE_INT, TYPE_STRING:
			return true
		TYPE_ARRAY:
			for item: Variant in value:
				if not _plain(item, depth + 1):
					return false
			return true
		TYPE_DICTIONARY:
			for key: Variant in value:
				if typeof(key) != TYPE_STRING or not _plain(value[key], depth + 1):
					return false
			return true
	return false


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "geometry": {}, "diagnostic": diagnostic}
