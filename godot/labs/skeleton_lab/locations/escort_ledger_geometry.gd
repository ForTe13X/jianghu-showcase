class_name EscortLedgerGeometry
extends RefCounted
## Authored physical source shared by exploration and realtime consumers.
## No SceneTree, actor stats, ownership, movement clock, RNG, save or reward writer.
## Heights are H0/H1 levels; the RT adapter owns its 128-unit interpretation.
## Query methods use this fixed source, never caller-modified rows. A caller's
## geometry/hash is only admissible after independent validate_geometry().

const CanonicalHash = preload("res://core/state_hash.gd")
const GridRules = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const GEOMETRY_ID := "geometry.qinghe.escort_ledger_v1"
const LOCATION_ID := "accounts_hall"
const TILE_ID := "tile.qinghe.abandoned_escort"
const WIDTH := 24
const HEIGHT := 18
const HEIGHT_UNITS_PER_LEVEL := 128
const BASE_WALK_TICKS := 20
const MINIMUM_WALK_TICKS := 4
const LINK_ID := "escort_ledger_cross_gap_east_v1"
const DIRECTIONS := [[0, -1], [1, 0], [0, 1], [-1, 0]]
const ENTRY_CELLS := [[11, 16], [12, 16]]
const EXIT_CELLS := [[11, 17], [12, 17]]
const PILLARS := [[6, 5], [11, 5], [6, 11], [11, 11]]
const STORAGE := [[2, 3], [3, 3], [2, 4], [3, 4]]
const LEDGER_DESKS := [[10, 2], [11, 2]]
const VOID_CELLS := [[17, 9]]
const STAIR_ROWS := [4, 5, 12, 13]
const TERRAIN := [
	"########################",
	"#................#######",
	"#.........##.....#.....#",
	"#.##.............#.....#",
	"#.##...................#",
	"#.....#....#...........#",
	"#................#.....#",
	"#................#.....#",
	"#................#.....#",
	"#................#.....#",
	"#................#.....#",
	"#.....#....#.....#.....#",
	"#......................#",
	"#......................#",
	"#................#.....#",
	"#................#.....#",
	"#................#######",
	"###########..###########",
]


static func load_geometry() -> Dictionary:
	var geometry := definition()
	return {"ok": true, "geometry": geometry, "geometry_id": GEOMETRY_ID,
		"geometry_hash": CanonicalHash.of(geometry), "diagnostic": ""}


static func definition() -> Dictionary:
	var height_rows: Array = []
	var blocker_top_rows: Array = []
	var surface_rows: Array = []
	var costs: Array = []
	for y in range(HEIGHT):
		var heights: Array = []
		var tops: Array = []
		var surfaces: Array = []
		for x in range(WIDTH):
			var cell := [x, y]
			var level := _floor_level(cell)
			heights.append(level)
			var solid := String(TERRAIN[y]).substr(x, 1) == "#" and not VOID_CELLS.has(cell)
			tops.append((level + 2) * HEIGHT_UNITS_PER_LEVEL if solid else 0)
			surfaces.append(surface_at(cell))
			if is_passable(cell) and walk_cost_bp(cell) != 10000:
				costs.append({"cell": cell, "cost_bp": walk_cost_bp(cell)})
		height_rows.append(heights)
		blocker_top_rows.append(tops)
		surface_rows.append(surfaces)
	return {"schema_version": 1, "geometry_id": GEOMETRY_ID, "location_id": LOCATION_ID,
		"tile_id": TILE_ID, "width": WIDTH, "height": HEIGHT,
		"terrain": TERRAIN.duplicate(true), "surface_rows": surface_rows,
		"movement_timing": {"policy": "terrain_stairs_v1", "base_ticks": BASE_WALK_TICKS,
			"minimum_ticks": MINIMUM_WALK_TICKS},
		"tile_metadata": {"traversal_costs": [], "cover_cells": [], "walk_costs_bp": costs},
		"elevation": {"height_rows": height_rows, "blocker_top_rows": blocker_top_rows,
			"stair_links": _stair_links(), "void_cells": VOID_CELLS.duplicate(true)},
		"lightness_links": [{"id": LINK_ID, "from": [16, 9], "to": [19, 9],
			"ability_tag": "zhuifeng", "arc_z": 192, "ceiling_z": 768}],
		"entry_cells": entry_cells(), "exit_cells": exit_cells(),
		"actor_anchors": {"saber": [13, 10], "crossbow": [20, 6]},
		"features": {"pillars": PILLARS.duplicate(true), "storage_cells": STORAGE.duplicate(true),
			"ledger_desks": LEDGER_DESKS.duplicate(true), "gallery_rect": [18, 2, 5, 14],
			"court_rect": [1, 13, 16, 4]}}


static func geometry_hash() -> String:
	return CanonicalHash.of(definition())


## One closed authored location, not a validator for arbitrary user geometry.
## A changed door, surface, height, link or feature needs a new reviewed source.
static func validate_geometry(geometry: Variant) -> bool:
	return geometry is Dictionary and geometry == definition()


static func entry_cells() -> Array:
	return ENTRY_CELLS.duplicate(true)


static func exit_cells() -> Array:
	return EXIT_CELLS.duplicate(true)


static func is_passable(cell: Variant) -> bool:
	return _cell_valid(cell) and String(TERRAIN[int(cell[1])]).substr(int(cell[0]), 1) != "#"


static func is_void(cell: Variant) -> bool:
	return _cell_valid(cell) and VOID_CELLS.has(cell)


static func standing_height(cell: Variant) -> int:
	return _floor_level(cell) if is_passable(cell) else -1


static func surface_at(cell: Variant) -> String:
	if not is_passable(cell): return ""
	var x: int = int(cell[0])
	var y: int = int(cell[1])
	if x >= 13 and x <= 16 and y in [12, 13]: return "mud"
	if (y >= 13 and x <= 16) or (x in [17, 18] and y in STAIR_ROWS): return "stone"
	return "wood"


## Raw authored basis points only. RT owns averaging/speed/ceil/tick arithmetic.
static func walk_cost_bp(cell: Variant) -> int:
	if not is_passable(cell): return -1
	return 18000 if surface_at(cell) == "mud" else 10000


## Concrete exploration consumer of the RT lab's public timing query. Source
## metadata is shared; no averaging, speed scaling or rounding is copied here.
static func walk_duration_ticks(from_cell: Variant, to_cell: Variant,
		move_rate_bp: int = 10000) -> int:
	if not cardinal_connection(from_cell, to_cell)["ok"]: return -1
	var board := definition()
	board["elevation"]["policy"] = "h0_h1_stairs_v1"
	return GridRules.walk_ticks(board, from_cell, to_cell, move_rate_bp)


## Ordinary cardinal topology only; no actor, occupancy, duration or permission.
## The world/RT owner must separately check its actual bodies and commitments.
static func cardinal_connection(from_cell: Variant, to_cell: Variant) -> Dictionary:
	if not is_passable(from_cell) or not is_passable(to_cell):
		return _failed("connection requires actual standing cells")
	var distance: int = (absi(int(from_cell[0]) - int(to_cell[0]))
		+ absi(int(from_cell[1]) - int(to_cell[1])))
	if distance != 1: return _failed("connection requires one cardinal edge")
	var from_height := standing_height(from_cell)
	var to_height := standing_height(to_cell)
	var extra := 0
	var kind := "floor"
	if from_height != to_height:
		extra = -1
		for link: Dictionary in _stair_links():
			if link["from"] == from_cell and link["to"] == to_cell:
				extra = int(link["extra_ticks"])
				break
		if extra < 0: return _failed("height boundary has no authored stair")
		kind = "stair"
	return {"ok": true, "from": from_cell.duplicate(), "to": to_cell.duplicate(),
		"kind": kind, "height_from": from_height, "height_to": to_height,
		"extra_ticks": extra, "diagnostic": ""}


static func cardinal_neighbors(cell: Variant) -> Array:
	var result: Array = []
	if not is_passable(cell): return result
	for direction: Array in DIRECTIONS:
		var other := [int(cell[0]) + int(direction[0]), int(cell[1]) + int(direction[1])]
		if cardinal_connection(cell, other)["ok"]: result.append(other)
	return result


static func lightness_link_by_id(link_id: String) -> Dictionary:
	if link_id != LINK_ID: return {}
	return {"id": LINK_ID, "from": [16, 9], "to": [19, 9],
		"ability_tag": "zhuifeng", "arc_z": 192, "ceiling_z": 768}


static func _floor_level(cell: Array) -> int:
	return 1 if int(cell[0]) >= 18 and int(cell[1]) >= 1 and int(cell[1]) <= 16 else 0


static func _cell_valid(cell: Variant) -> bool:
	return (cell is Array and cell.size() == 2
		and typeof(cell[0]) == TYPE_INT and typeof(cell[1]) == TYPE_INT
		and int(cell[0]) >= 0 and int(cell[0]) < WIDTH
		and int(cell[1]) >= 0 and int(cell[1]) < HEIGHT)


static func _stair_links() -> Array:
	var links: Array = []
	for y: int in STAIR_ROWS:
		links.append({"from": [17, y], "to": [18, y], "extra_ticks": 8})
		links.append({"from": [18, y], "to": [17, y], "extra_ticks": 4})
	return links


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "diagnostic": diagnostic}
