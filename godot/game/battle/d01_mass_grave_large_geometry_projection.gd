class_name D01MassGraveLargeGeometryProjection
extends RefCounted
## Explicit RT-only cemetery geometry. Source local cells remain legacy facts.

const SOURCE_ENCOUNTER_ID := "encounter.qinghe.grave_robbers"
const SOURCE_TOPOLOGY_ID := "topology.arena.standoff"
const GEOMETRY_ID := "rt.geometry.d01_mass_grave_terraces_v2"
const POLICY := "d01_three_routes_h0_h1_v2"
const OPENING_LOCAL := {
	"player": {"side": "player", "zone": "player_line", "cell": [1, 1]},
	"robber_a": {"side": "enemy", "zone": "enemy_line", "cell": [0, 1]},
	"robber_b": {"side": "enemy", "zone": "enemy_line", "cell": [2, 1]},
}
const OPENING_GLOBAL := {"player": [8, 10], "robber_a": [8, 2], "robber_b": [15, 4]}
const TERRAIN := [
	"##################",
	"###..#......#....#",
	"###..#.#..###....#",
	"#......#..#.#....#",
	"#....#...........#",
	"###.####..####.###",
	"#................#",
	"#.........#......#",
	"#....#....#....#.#",
	"#...#..........#.#",
	"#................#",
	"##################",
]
const TILE_METADATA := {
	"traversal_costs": [], "cover_cells": [],
	"walk_costs_bp": [
		{"cell": [8, 4], "cost_bp": 8000},
		{"cell": [9, 4], "cost_bp": 8000},
		{"cell": [8, 5], "cost_bp": 8000},
		{"cell": [9, 5], "cost_bp": 8000},
		{"cell": [14, 5], "cost_bp": 8000},
		{"cell": [3, 6], "cost_bp": 8000},
		{"cell": [8, 6], "cost_bp": 8000},
		{"cell": [9, 6], "cost_bp": 8000},
		{"cell": [14, 6], "cost_bp": 8000},
		{"cell": [3, 7], "cost_bp": 8000},
		{"cell": [8, 7], "cost_bp": 8000},
		{"cell": [9, 7], "cost_bp": 8000},
		{"cell": [12, 7], "cost_bp": 18000},
		{"cell": [13, 7], "cost_bp": 18000},
		{"cell": [14, 7], "cost_bp": 18000},
		{"cell": [3, 8], "cost_bp": 8000},
		{"cell": [8, 8], "cost_bp": 8000},
		{"cell": [9, 8], "cost_bp": 8000},
		{"cell": [12, 8], "cost_bp": 18000},
		{"cell": [13, 8], "cost_bp": 18000},
		{"cell": [14, 8], "cost_bp": 18000},
		{"cell": [8, 9], "cost_bp": 8000},
		{"cell": [9, 9], "cost_bp": 8000},
		{"cell": [12, 9], "cost_bp": 18000},
		{"cell": [13, 9], "cost_bp": 18000},
		{"cell": [14, 9], "cost_bp": 18000},
		{"cell": [8, 10], "cost_bp": 8000},
		{"cell": [9, 10], "cost_bp": 8000},
		{"cell": [12, 10], "cost_bp": 18000},
		{"cell": [13, 10], "cost_bp": 18000},
		{"cell": [14, 10], "cost_bp": 18000},
	],
}
const ELEVATION := {
	"height_rows": [
		[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
		[0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
		[0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
		[0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
		[0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
		[0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
		[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
		[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
		[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
		[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
		[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
		[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
	],
	"blocker_top_rows": [
		[256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256],
		[256, 384, 384, 0, 0, 384, 0, 0, 0, 0, 0, 0, 256, 0, 0, 0, 0, 256],
		[256, 384, 384, 0, 0, 384, 0, 128, 0, 0, 128, 128, 256, 0, 0, 0, 0, 256],
		[256, 0, 0, 0, 0, 0, 0, 128, 0, 0, 128, 0, 256, 0, 0, 0, 0, 256],
		[256, 0, 0, 0, 0, 384, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 256],
		[256, 384, 384, 0, 384, 384, 256, 256, 0, 0, 256, 256, 256, 256, 0, 256, 256, 256],
		[256, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 256],
		[256, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 256],
		[256, 0, 0, 0, 0, 128, 0, 0, 0, 0, 128, 0, 0, 0, 0, 128, 0, 256],
		[256, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 0, 256],
		[256, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 256],
		[256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256],
	],
	"stair_links": [
		{"from": [5, 3], "to": [6, 3], "extra_ticks": 4},
		{"from": [6, 3], "to": [5, 3], "extra_ticks": 8},
		{"from": [3, 5], "to": [3, 6], "extra_ticks": 4},
		{"from": [3, 6], "to": [3, 5], "extra_ticks": 8},
	],
	"void_cells": [],
}


static func project(source_setup: Variant) -> Dictionary:
	if not (source_setup is EncounterSetup):
		return _failed("D01 large geometry requires the live source encounter")
	var setup: EncounterSetup = source_setup
	if setup.id != SOURCE_ENCOUNTER_ID or setup.topology_id != SOURCE_TOPOLOGY_ID \
			or setup.objective != "defeat" or not setup.doctrine.is_empty():
		return _failed("D01 large geometry source identity or objective changed")
	var units: Array = setup.to_dict().get("units", [])
	if units.size() != 3:
		return _failed("D01 large geometry requires the actual 1v2 roster")
	var actor_cells := {}
	for value: Variant in units:
		if typeof(value) != TYPE_DICTIONARY:
			return _failed("D01 source unit is malformed")
		var unit: Dictionary = value
		var id := String(unit.get("id", ""))
		var expected: Dictionary = OPENING_LOCAL.get(id, {})
		if expected.is_empty() or actor_cells.has(id) \
				or String(unit.get("side", "")) != expected["side"] \
				or String(unit.get("zone", "")) != expected["zone"] \
				or unit.get("cell", []) != expected["cell"]:
			return _failed("D01 source actor identity or local start changed")
		actor_cells[id] = (OPENING_GLOBAL[id] as Array).duplicate()
	var board := {"width": 18, "height": 12, "terrain": TERRAIN.duplicate(),
		"tile_metadata": TILE_METADATA.duplicate(true), "elevation": ELEVATION.duplicate(true),
		"actor_cells": actor_cells}
	var result := {"ok": true, "policy": POLICY, "source_topology_id": SOURCE_TOPOLOGY_ID,
		"geometry_id": GEOMETRY_ID, "source_encounter_hash": StateHash.of(setup.to_dict()),
		"board": board}
	result["projection_hash"] = StateHash.of(result)
	return result


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "diagnostic": diagnostic}
