class_name D01MassGraveGeometryProjection
extends RefCounted
## Read-only D01 binding between the frozen schema-1 encounter and its separate
## authored RT-only arena. Interior source starts do not enter v2 legacy assembly.

const SOURCE_ENCOUNTER_ID := "encounter.qinghe.grave_robbers"
const SOURCE_TOPOLOGY_ID := "topology.arena.standoff"
const AUTHORED_TOPOLOGY_ID := "topology.arena.standoff_rt_v2"
const POLICY := "d01_center_throat_two_blocked_markers_v1"
const OPENING_LOCAL := {
	"player": {"side": "player", "zone": "player_line", "cell": [1, 1]},
	"robber_a": {"side": "enemy", "zone": "enemy_line", "cell": [0, 1]},
	"robber_b": {"side": "enemy", "zone": "enemy_line", "cell": [2, 1]},
}
const OPENING_GLOBAL := {"player": [1, 1], "robber_a": [0, 4], "robber_b": [2, 4]}
const TERRAIN := ["...", "...", "#.#", "...", "...", "..."]


static func project(source_setup: Variant, source_arena: Variant,
		authored_arena: Variant) -> Dictionary:
	if not (source_setup is EncounterSetup) or not (source_arena is TacticalMapSpec) \
			or not (authored_arena is TacticalMapSpec):
		return _failed("D01 geometry requires the live encounter and both validated arenas")
	var setup: EncounterSetup = source_setup
	var legacy: TacticalMapSpec = source_arena
	var authored: TacticalMapSpec = authored_arena
	if setup.id != SOURCE_ENCOUNTER_ID or setup.topology_id != SOURCE_TOPOLOGY_ID \
			or legacy.id != SOURCE_TOPOLOGY_ID \
			or legacy.schema_version != TacticalMapSpec.LEGACY_SCHEMA_VERSION \
			or authored.id != AUTHORED_TOPOLOGY_ID \
			or authored.schema_version != TacticalMapSpec.SCHEMA_VERSION:
		return _failed("D01 source encounter or arena identity differs from the approved pair")
	if not _same_zone_graph(legacy, authored) or not _approved_cells(authored):
		return _failed("D01 source graph or authored center-throat cells changed")
	var units: Array = setup.to_dict().get("units", [])
	if units.size() != 3:
		return _failed("D01 geometry requires the exact source 1v2 roster")
	var actor_cells := {}
	for unit_value: Variant in units:
		if typeof(unit_value) != TYPE_DICTIONARY:
			return _failed("D01 source unit is malformed")
		var unit: Dictionary = unit_value
		var unit_id := String(unit.get("id", ""))
		var expected: Dictionary = OPENING_LOCAL.get(unit_id, {})
		if expected.is_empty() or String(unit.get("side", "")) != expected["side"] \
				or String(unit.get("zone", "")) != expected["zone"] \
				or unit.get("cell", []) != expected["cell"] or actor_cells.has(unit_id):
			return _failed("D01 source actor identity or local opening changed")
		var position := {"zone": expected["zone"], "cell": expected["cell"]}
		if not authored.is_position(position) or authored.movement_cost(position) < 0:
			return _failed("D01 source start has no walkable authored cell")
		actor_cells[unit_id] = authored.global_cell(position)
	if actor_cells != OPENING_GLOBAL:
		return _failed("D01 authored opening cells differ from the source projection")
	var board := {"width": 3, "height": 6, "terrain": TERRAIN.duplicate(),
		"tile_metadata": {"traversal_costs": [], "cover_cells": []},
		"actor_cells": actor_cells}
	var result := {"ok": true, "policy": POLICY,
		"source_topology_id": SOURCE_TOPOLOGY_ID,
		"authored_topology_id": AUTHORED_TOPOLOGY_ID,
		"source_encounter_hash": StateHash.of(setup.to_dict()),
		"source_arena_hash": StateHash.of(legacy.to_dict()),
		"authored_arena_hash": StateHash.of(authored.to_dict()),
		"board": board}
	for key: String in ["source_encounter_hash", "source_arena_hash", "authored_arena_hash"]:
		if String(result[key]).is_empty():
			return _failed("D01 geometry source hashes are unavailable")
	result["projection_hash"] = StateHash.of(result)
	return result


static func _same_zone_graph(legacy: TacticalMapSpec, authored: TacticalMapSpec) -> bool:
	if legacy.exit_zone != authored.exit_zone \
			or legacy.enemy_max_onfield != authored.enemy_max_onfield \
			or legacy.reinforce_zones != authored.reinforce_zones \
			or legacy.zones.size() != authored.zones.size() \
			or legacy.contact_edges.size() != authored.contact_edges.size():
		return false
	if legacy.exit_zone != "" or legacy.enemy_max_onfield != 3 \
			or not legacy.reinforce_zones.is_empty() or legacy.contact_edges != [
			{"a": "enemy_line", "b": "player_line"}]:
		return false
	var expected_source_zones := {
		"player_line": {"id": "player_line", "owner": "player", "width": 3,
			"height": 3, "tags": []},
		"enemy_line": {"id": "enemy_line", "owner": "enemy", "width": 3,
			"height": 3, "tags": []},
	}
	for zone_value: Variant in legacy.zones:
		var zone: Dictionary = zone_value
		if zone != expected_source_zones.get(String(zone.get("id", "")), {}):
			return false
		var mapped := authored.zone(String(zone["id"]))
		if mapped.is_empty():
			return false
		for key: String in ["id", "owner", "width", "height", "tags"]:
			if zone[key] != mapped.get(key):
				return false
	for edge_value: Variant in legacy.contact_edges:
		var source_edge: Dictionary = edge_value
		var matched := false
		for authored_edge_value: Variant in authored.contact_edges:
			var authored_edge: Dictionary = authored_edge_value
			if source_edge["a"] == authored_edge["a"] \
					and source_edge["b"] == authored_edge["b"]:
				matched = true
		if not matched:
			return false
	return true


static func _approved_cells(arena: TacticalMapSpec) -> bool:
	if arena.zone("player_line").get("origin", []) != [0, 0] \
			or arena.zone("enemy_line").get("origin", []) != [0, 3]:
		return false
	if arena.contact_edges[0] != {"a": "enemy_line", "b": "player_line",
			"portals": [{"a_cell": [1, 0], "b_cell": [1, 2]}]}:
		return false
	var expected_obstacles := [
		{"key": "west_grave_marker", "zone": "player_line", "cell": [0, 2],
			"traversal": "blocked", "move_cost": 0, "use_kind": "none",
			"use_cells": [], "modifiers": {}},
		{"key": "east_grave_marker", "zone": "player_line", "cell": [2, 2],
			"traversal": "blocked", "move_cost": 0, "use_kind": "none",
			"use_cells": [], "modifiers": {}},
	]
	if arena.obstacles.size() != expected_obstacles.size():
		return false
	for expected: Dictionary in expected_obstacles:
		if not arena.obstacles.has(expected):
			return false
	var expected_bands := [
		{"side": "player", "boundary": "north", "positions": [
			{"zone": "player_line", "cell": [1, 0]}], "min_opponent_distance": 4},
		{"side": "enemy", "boundary": "south", "positions": [
			{"zone": "enemy_line", "cell": [0, 2]},
			{"zone": "enemy_line", "cell": [2, 2]}], "min_opponent_distance": 4},
	]
	if arena.deployment_bands.size() != expected_bands.size():
		return false
	for expected: Dictionary in expected_bands:
		if not arena.deployment_bands.has(expected):
			return false
	return true


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "reason": reason}
