class_name MassGraveCompanionGeometry
extends RefCounted
## New authored shared location. The old D01 RT-only projection remains strict.
## Reuses its declared physical rows, never an inferred background image.

const Rows = preload("res://game/battle/d01_mass_grave_large_geometry_projection.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const GEOMETRY_ID := "geometry.qinghe.mass_grave_companion_v1"
const LOCATION_ID := "mass_grave_three_routes"
const TILE_ID := "tile.qinghe.mass_grave"
const WIDTH := 18
const HEIGHT := 12
const HEIGHT_UNITS_PER_LEVEL := 128
const BASE_WALK_TICKS := 20
const MINIMUM_WALK_TICKS := 4
const DIRECTIONS := [[0, -1], [1, 0], [0, 1], [-1, 0]]
const ENTRY_CELLS := [[8, 10], [9, 10]]
const EXIT_CELLS := [[8, 10], [9, 10]]
const LINK_ID := "mass_grave_west_wall_zhuifeng_v1"

static func load_geometry() -> Dictionary:
	return {"ok": true, "geometry": definition(), "geometry_id": GEOMETRY_ID,
		"geometry_hash": geometry_hash(), "diagnostic": ""}

static func definition() -> Dictionary:
	var terrain: Array = Rows.TERRAIN.duplicate(true)
	terrain[10] = "#.......EE.......#" # Authored physical southern escape seam.
	var surfaces: Array = []
	for y in HEIGHT:
		var row: Array = []
		for x in WIDTH: row.append(surface_at([x, y]))
		surfaces.append(row)
	return {"schema_version": 1, "geometry_id": GEOMETRY_ID, "location_id": LOCATION_ID,
		"tile_id": TILE_ID, "width": WIDTH, "height": HEIGHT,
		"terrain": terrain, "surface_rows": surfaces,
		"movement_timing": {"policy": "terrain_stairs_v1", "base_ticks": BASE_WALK_TICKS,
			"minimum_ticks": MINIMUM_WALK_TICKS},
		"tile_metadata": Rows.TILE_METADATA.duplicate(true), "elevation": Rows.ELEVATION.duplicate(true),
		"lightness_links": [lightness_link_by_id(LINK_ID)], "entry_cells": entry_cells(),
		"exit_cells": exit_cells(), "actor_anchors": {"player": [8, 10], "lu_qing": [9, 10],
			"saber": [8, 6], "netter": [8, 2], "crossbow": [15, 4]},
		"features": {"west_terrace": [1, 1, 5, 5], "southern_leave_seam": EXIT_CELLS.duplicate(true)}}

static func geometry_hash() -> String:
	return StateHash.of(definition())

static func validate_geometry(value: Variant) -> bool:
	return value is Dictionary and value == definition()

static func entry_cells() -> Array:
	return ENTRY_CELLS.duplicate(true)

static func exit_cells() -> Array:
	return EXIT_CELLS.duplicate(true)

static func is_passable(cell: Variant) -> bool:
	return _cell(cell) and Rows.TERRAIN[cell[1]].substr(cell[0], 1) != "#"

static func is_void(_cell_value: Variant) -> bool:
	return false

static func standing_height(cell: Variant) -> int:
	return int(Rows.ELEVATION["height_rows"][cell[1]][cell[0]]) if is_passable(cell) else -1

static func surface_at(cell: Variant) -> String:
	if not is_passable(cell): return ""
	var cost := walk_cost_bp(cell)
	return "mud" if cost == 18000 else "stone" if cost == 8000 else "earth"

static func walk_cost_bp(cell: Variant) -> int:
	if not is_passable(cell): return -1
	for row: Dictionary in Rows.TILE_METADATA["walk_costs_bp"]:
		if row["cell"] == cell: return row["cost_bp"]
	return 10000

static func cardinal_connection(from_cell: Variant, to_cell: Variant) -> Dictionary:
	if not is_passable(from_cell) or not is_passable(to_cell): return _failed("standing cells required")
	if absi(from_cell[0] - to_cell[0]) + absi(from_cell[1] - to_cell[1]) != 1: return _failed("cardinal edge required")
	var extra := 0
	var kind := "floor"
	if standing_height(from_cell) != standing_height(to_cell):
		extra = -1
		for row: Dictionary in Rows.ELEVATION["stair_links"]:
			if row["from"] == from_cell and row["to"] == to_cell: extra = row["extra_ticks"]
		if extra < 0: return _failed("no authored stair")
		kind = "stair"
	return {"ok": true, "from": from_cell.duplicate(), "to": to_cell.duplicate(), "kind": kind,
		"height_from": standing_height(from_cell), "height_to": standing_height(to_cell),
		"extra_ticks": extra, "diagnostic": ""}

static func cardinal_neighbors(cell: Variant) -> Array:
	var found: Array = []
	if not is_passable(cell): return found
	for direction: Array in DIRECTIONS:
		var other := [cell[0] + direction[0], cell[1] + direction[1]]
		if cardinal_connection(cell, other)["ok"]: found.append(other)
	return found

static func walk_duration_ticks(from_cell: Variant, to_cell: Variant, move_rate_bp := 10000) -> int:
	if not cardinal_connection(from_cell, to_cell)["ok"]: return -1
	var board := definition()
	board["elevation"]["policy"] = "h0_h1_stairs_v1"
	return Grid.walk_ticks(board, from_cell, to_cell, move_rate_bp)

static func lightness_link_by_id(id: String) -> Dictionary:
	return {"id": LINK_ID, "from": [3, 7], "to": [3, 4], "ability_tag": "zhuifeng",
		"arc_z": 192, "ceiling_z": 768} if id == LINK_ID else {}

static func _cell(value: Variant) -> bool:
	return value is Array and value.size() == 2 and typeof(value[0]) == TYPE_INT \
		and typeof(value[1]) == TYPE_INT and value[0] >= 0 and value[0] < WIDTH and value[1] >= 0 and value[1] < HEIGHT

static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "diagnostic": reason}
