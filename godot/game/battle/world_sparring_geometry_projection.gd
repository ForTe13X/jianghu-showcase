class_name WorldSparringGeometryProjection
extends RefCounted
## Read-only bridge from the preserved legacy zone arena to the separately
## authored B01 cell arena. This is a detached setup pin, not world entry.

const SOURCE_ENCOUNTER_ID := "encounter.qinghe.duel_rival"
const SOURCE_TOPOLOGY_ID := "topology.arena.narrow_alley"
const AUTHORED_TOPOLOGY_ID := "topology.arena.narrow_alley_rt_v2"
const POLICY := "b01_authored_three_portals_costly_stand_v1"
const EXPECTED_PORTALS := [
	{"a": "alley_entrance", "b": "player_stand", "a_cell": [0, 0], "b_cell": [0, 0]},
	{"a": "alley_entrance", "b": "player_stand", "a_cell": [0, 1], "b_cell": [0, 1]},
	{"a": "alley_entrance", "b": "player_stand", "a_cell": [0, 2], "b_cell": [0, 2]},
	{"a": "exit_far", "b": "player_stand", "a_cell": [0, 0], "b_cell": [0, 1]},
]


static func project(source_setup: Variant, source_arena: Variant,
		authored_arena: Variant) -> Dictionary:
	if not (source_setup is EncounterSetup) or not (source_arena is TacticalMapSpec) \
			or not (authored_arena is TacticalMapSpec):
		return _failed("B01 geometry requires the assembled encounter and both validated arenas")
	var setup: EncounterSetup = source_setup
	var legacy: TacticalMapSpec = source_arena
	var authored: TacticalMapSpec = authored_arena
	if setup.id != SOURCE_ENCOUNTER_ID or setup.topology_id != SOURCE_TOPOLOGY_ID \
			or legacy.id != SOURCE_TOPOLOGY_ID or legacy.schema_version != 1 \
			or authored.id != AUTHORED_TOPOLOGY_ID or authored.schema_version != 2:
		return _failed("B01 source encounter or arena version differs from the approved pair")
	if not _same_zone_graph(legacy, authored) or not _approved_cells(authored):
		return _failed("B01 authored geometry no longer matches its reviewed zone and cell policy")
	var units: Array = setup.to_dict().get("units", [])
	if units.size() != 2:
		return _failed("B01 geometry requires the exact source duel roster")
	var actor_cells: Dictionary = {}
	for unit_value: Variant in units:
		if typeof(unit_value) != TYPE_DICTIONARY:
			return _failed("B01 source unit is malformed")
		var unit: Dictionary = unit_value
		var unit_id := String(unit.get("id", ""))
		var expected_side := "player" if unit_id == "player" else "enemy" if unit_id == "rival" else ""
		if expected_side.is_empty() or String(unit.get("side", "")) != expected_side:
			return _failed("B01 source roster identity or side changed")
		var position := {"zone": String(unit.get("zone", "")), "cell": unit.get("cell", [])}
		if not authored.is_position(position) or authored.movement_cost(position) < 0:
			return _failed("B01 source start has no walkable authored cell")
		actor_cells[unit_id] = authored.global_cell(position)
	if actor_cells.get("player", []) != [0, 1] or actor_cells.get("rival", []) != [2, 1]:
		return _failed("B01 approved opening positions changed")
	var terrain := ["###", "###", "###"]
	for zone_value: Variant in authored.zones:
		var zone: Dictionary = zone_value
		for y in range(int(zone["height"])):
			for x in range(int(zone["width"])):
				var cell := authored.global_cell({"zone": zone["id"], "cell": [x, y]})
				var gx := int(cell[0])
				var gy := int(cell[1])
				var row: String = terrain[gy]
				var symbol := "E" if String(zone["id"]) == authored.exit_zone else "."
				terrain[gy] = row.substr(0, gx) + symbol + row.substr(gx + 1)
	var traversal_costs: Array = []
	for obstacle_value: Variant in authored.obstacles:
		var obstacle: Dictionary = obstacle_value
		var cell := authored.global_cell({"zone": obstacle["zone"], "cell": obstacle["cell"]})
		traversal_costs.append({"cell": cell, "cost": int(obstacle["move_cost"])})
	traversal_costs.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return int(a["cell"][1]) < int(b["cell"][1]) \
			or (int(a["cell"][1]) == int(b["cell"][1]) \
				and int(a["cell"][0]) < int(b["cell"][0])))
	var board := {"width": 3, "height": 3, "terrain": terrain,
		"tile_metadata": {"traversal_costs": traversal_costs, "cover_cells": []},
		"actor_cells": actor_cells}
	var result := {"ok": true, "policy": POLICY,
		"source_encounter_hash": StateHash.of(setup.to_dict()),
		"source_arena_hash": StateHash.of(legacy.to_dict()),
		"authored_arena_hash": StateHash.of(authored.to_dict()),
		"source_topology_id": SOURCE_TOPOLOGY_ID,
		"authored_topology_id": AUTHORED_TOPOLOGY_ID,
		"board": board}
	if String(result["source_encounter_hash"]).is_empty() \
			or String(result["source_arena_hash"]).is_empty() \
			or String(result["authored_arena_hash"]).is_empty():
		return _failed("B01 geometry hashes are not canonical")
	result["projection_hash"] = StateHash.of(result)
	return result


static func _same_zone_graph(legacy: TacticalMapSpec, authored: TacticalMapSpec) -> bool:
	if legacy.exit_zone != authored.exit_zone or legacy.enemy_max_onfield != authored.enemy_max_onfield \
			or legacy.reinforce_zones != authored.reinforce_zones \
			or legacy.zones.size() != authored.zones.size() \
			or legacy.contact_edges.size() != authored.contact_edges.size():
		return false
	for legacy_zone_value: Variant in legacy.zones:
		var legacy_zone: Dictionary = legacy_zone_value
		var authored_zone := authored.zone(String(legacy_zone["id"]))
		if authored_zone.is_empty():
			return false
		for key: String in ["id", "owner", "width", "height", "tags"]:
			if authored_zone.get(key) != legacy_zone.get(key):
				return false
	for legacy_edge_value: Variant in legacy.contact_edges:
		var legacy_edge: Dictionary = legacy_edge_value
		var found := false
		for authored_edge_value: Variant in authored.contact_edges:
			var edge: Dictionary = authored_edge_value
			if edge["a"] == legacy_edge["a"] and edge["b"] == legacy_edge["b"]:
				found = true
		if not found:
			return false
	return true


static func _approved_cells(arena: TacticalMapSpec) -> bool:
	if arena.zone("exit_far").get("origin", []) != [0, 1] \
			or arena.zone("player_stand").get("origin", []) != [1, 0] \
			or arena.zone("alley_entrance").get("origin", []) != [2, 0]:
		return false
	var portals: Array = []
	for edge_value: Variant in arena.contact_edges:
		var edge: Dictionary = edge_value
		for portal_value: Variant in edge["portals"]:
			var portal: Dictionary = portal_value
			portals.append({"a": edge["a"], "b": edge["b"],
				"a_cell": portal["a_cell"], "b_cell": portal["b_cell"]})
	if portals.size() != EXPECTED_PORTALS.size():
		return false
	for expected: Dictionary in EXPECTED_PORTALS:
		if not portals.has(expected):
			return false
	if arena.obstacles.size() != 2:
		return false
	for expected_obstacle: Dictionary in [
		{"key": "north_stand_cost", "zone": "player_stand", "cell": [0, 0]},
		{"key": "south_stand_cost", "zone": "player_stand", "cell": [0, 2]},
	]:
		var obstacle := arena.obstacle_at({"zone": expected_obstacle["zone"],
			"cell": expected_obstacle["cell"]})
		if obstacle.is_empty() or obstacle["key"] != expected_obstacle["key"] \
				or obstacle["traversal"] != "costly" or obstacle["move_cost"] != 2 \
				or obstacle["use_kind"] != "none" or not obstacle["use_cells"].is_empty() \
				or not obstacle["modifiers"].is_empty():
			return false
	if arena.deployment_bands.size() != 2:
		return false
	var expected_bands := {
		"player": {"boundary": "west", "positions": [
			{"zone": "exit_far", "cell": [0, 0]}], "min_opponent_distance": 2},
		"enemy": {"boundary": "east", "positions": [
			{"zone": "alley_entrance", "cell": [0, 0]},
			{"zone": "alley_entrance", "cell": [0, 1]},
			{"zone": "alley_entrance", "cell": [0, 2]}], "min_opponent_distance": 2},
	}
	for band_value: Variant in arena.deployment_bands:
		var band: Dictionary = band_value
		var expected: Dictionary = expected_bands.get(String(band["side"]), {})
		if expected.is_empty() or band["boundary"] != expected["boundary"] \
				or band["positions"] != expected["positions"] \
				or band["min_opponent_distance"] != expected["min_opponent_distance"]:
			return false
	return true


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "reason": reason}
