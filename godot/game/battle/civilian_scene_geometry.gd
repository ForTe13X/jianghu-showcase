class_name JianghuCivilianSceneGeometry
extends RefCounted
## Detached extraction only. The parent supplies the public Town geometry DTO.
## This does not authorize a participant, attack, escape, crime or saved attempt.

const Catalog := preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Hash := preload("res://core/state_hash.gd")
const SCHEMA_VERSION := 1
## Extraction policy ceiling. Admission must also check its actual ruleset limit.
const MAX_BOARD_CELLS := 4096
const MAX_DATA_DEPTH := 16


static func extract(source_geometry: Variant, site_id: Variant, floor_id: Variant,
		player_source_cell: Variant, resident_source_cell: Variant) -> Dictionary:
	if not source_geometry is Dictionary or not _plain(source_geometry):
		return _failed("Town geometry must be a plain serializable dictionary")
	# Validate the complete ten-plane source before selecting any part of it.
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
	var selected: Dictionary = {}
	for plane: Dictionary in source["planes"]:
		if plane["site_id"] == site_id and plane["floor_id"] == floor_id:
			selected = plane
			break
	if selected.is_empty():
		return _failed("The selected source plane does not exist")
	var bounds: Array = selected["bounds"]
	var width: int = bounds[2]
	var height: int = bounds[3]
	if width < 1 or height < 1 or width > MAX_BOARD_CELLS or height > MAX_BOARD_CELLS:
		return _failed("The complete plane has unsupported board bounds")
	if width * height > MAX_BOARD_CELLS:
		return _failed("The complete plane exceeds the supported board cell limit")
	if not context.address_valid(_address(site_id, floor_id, player_source_cell)) \
			or not context.address_valid(_address(site_id, floor_id, resident_source_cell)):
		return _failed("Both starts must be walkable on the selected source plane")
	var origin: Array = [bounds[0], bounds[1]]
	var blocked: Dictionary = {}
	var blocked_cells: Array = []
	for cell: Array in selected["solid_cells"]:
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
	var player_cell: Array = [int(player_source_cell[0]) - int(origin[0]),
		int(player_source_cell[1]) - int(origin[1])]
	var resident_cell: Array = [int(resident_source_cell[0]) - int(origin[0]),
		int(resident_source_cell[1]) - int(origin[1])]
	if not _same_component(terrain, width, height, player_cell, resident_cell):
		return _failed("The two starts have no cardinal route within the selected plane")
	var source_links: Array = []
	for link: Dictionary in source["links"]:
		if _on_plane(link["from"], site_id, floor_id) or _on_plane(link["to"], site_id, floor_id):
			# Preserve both directed endpoints/order. No RT stair or escape is inferred.
			source_links.append({"id": link["id"], "kind": link["kind"],
				"from": _address(link["from"]["site_id"], link["from"]["floor_id"], link["from"]["cell"]),
				"to": _address(link["to"]["site_id"], link["to"]["floor_id"], link["to"]["cell"])})
	var geometry := {"schema_version": SCHEMA_VERSION,
		"source_geometry_id": source["source_id"], "source_geometry_hash": Hash.of(source),
		"site_id": site_id, "floor_id": floor_id, "source_bounds": bounds.duplicate(),
		"origin": origin, "width": width, "height": height,
		"terrain": terrain, "blocked_cells": blocked_cells, "height_rows": height_rows,
		"starts": {"player": {"source_cell": player_source_cell.duplicate(), "cell": player_cell},
			"resident": {"source_cell": resident_source_cell.duplicate(), "cell": resident_cell}},
		"source_links": source_links}
	return {"ok": true, "geometry": geometry, "diagnostic": ""}


static func _same_component(terrain: Array[String], width: int, height: int,
		start: Array, target: Array) -> bool:
	var queue: Array = [start.duplicate()]
	var seen := {int(start[1]) * width + int(start[0]): true}
	var cursor := 0
	while cursor < queue.size():
		var cell: Array = queue[cursor]
		cursor += 1
		if cell == target:
			return true
		for direction: Array in [[-1, 0], [1, 0], [0, -1], [0, 1]]:
			var x: int = int(cell[0]) + int(direction[0])
			var y: int = int(cell[1]) + int(direction[1])
			if x < 0 or y < 0 or x >= width or y >= height:
				continue
			var index := y * width + x
			if seen.has(index) or terrain[y][x] == "#":
				continue
			seen[index] = true
			queue.append([x, y])
	return false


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
