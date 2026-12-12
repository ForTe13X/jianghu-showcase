class_name TacticalMapSpec
extends RefCounted
## Versioned authored combat topology. Version 1 is the frozen zone graph.
## Version 2 adds an integer four-neighbour board, adjacent portals, opposing
## boundary deployments, and authored obstacle/use facts. Query helpers are
## deterministic reads only: no RNG, state mutation, physics, or scene tree.

const INT64_MAX: int = 9223372036854775807
const INT64_MIN: int = -9223372036854775807 - 1

const LEGACY_SCHEMA_VERSION: int = 1
const SCHEMA_VERSION: int = 2

const MAP_KEYS_V1: PackedStringArray = [
	"schema_version", "id", "display_name", "zones", "contact_edges",
	"exit_zone", "enemy_max_onfield", "reinforce_zones",
]
const MAP_KEYS: PackedStringArray = [
	"schema_version", "id", "display_name", "zones", "contact_edges",
	"exit_zone", "enemy_max_onfield", "reinforce_zones", "deployment_bands", "obstacles",
]
const ZONE_KEYS_V1: PackedStringArray = ["id", "owner", "width", "height", "tags"]
const ZONE_KEYS: PackedStringArray = ["id", "owner", "width", "height", "tags", "origin"]
const EDGE_KEYS_V1: PackedStringArray = ["a", "b"]
const EDGE_KEYS: PackedStringArray = ["a", "b", "portals"]
const PORTAL_KEYS: PackedStringArray = ["a_cell", "b_cell"]
const BAND_KEYS: PackedStringArray = ["side", "boundary", "positions", "min_opponent_distance"]
const OBSTACLE_KEYS: PackedStringArray = [
	"key", "zone", "cell", "traversal", "move_cost", "use_kind", "use_cells", "modifiers",
]
const MODIFIER_KEYS: PackedStringArray = ["defense_flat", "evasion_bp", "attack_flat"]
const OWNERS: PackedStringArray = ["player", "enemy", "neutral"]
const SIDES: PackedStringArray = ["player", "enemy"]
const BOUNDARIES: PackedStringArray = ["north", "south", "west", "east"]
const TRAVERSALS: PackedStringArray = ["blocked", "costly"]
const USE_KINDS: PackedStringArray = ["none", "cover", "chokepoint"]

var schema_version: int = LEGACY_SCHEMA_VERSION
var id: String = ""
var display_name: String = ""
var zones: Array = []
var contact_edges: Array = []
var exit_zone: String = ""
var enemy_max_onfield: int = 0
var reinforce_zones: Array = []
var deployment_bands: Array = []
var obstacles: Array = []


static func from_dict(raw: Dictionary) -> TacticalMapSpec:
	var sv := LEGACY_SCHEMA_VERSION
	if raw.has("schema_version"):
		var parsed: Variant = CoreNum.coerce_int(raw["schema_version"])
		if parsed == null or not [LEGACY_SCHEMA_VERSION, SCHEMA_VERSION].has(int(parsed)):
			push_error("TacticalMapSpec.from_dict: 'schema_version' 必须是 1 或 2，得到 %s" % raw["schema_version"])
			return null
		sv = int(parsed)
	var allowed := MAP_KEYS_V1 if sv == LEGACY_SCHEMA_VERSION else MAP_KEYS
	for key in raw:
		if not allowed.has(key):
			push_error("TacticalMapSpec.from_dict: 未知键 '%s'（schema v%d）" % [key, sv])
			return null
	var raw_id: Variant = raw.get("id", null)
	if typeof(raw_id) != TYPE_STRING or String(raw_id).is_empty():
		push_error("TacticalMapSpec.from_dict: 'id' 必填且为非空字符串，得到 %s" % raw_id)
		return null
	if not raw.has("zones"):
		push_error("TacticalMapSpec.from_dict: 'zones' 必填")
		return null
	var normalized_zones: Variant = _normalize_zones(raw["zones"], sv)
	if normalized_zones == null:
		return null
	var m := TacticalMapSpec.new()
	m.schema_version = sv
	m.id = String(raw_id)
	m.zones = normalized_zones
	if raw.has("display_name"):
		if typeof(raw["display_name"]) != TYPE_STRING:
			push_error("TacticalMapSpec.from_dict: 'display_name' 必须是字符串")
			return null
		m.display_name = String(raw["display_name"])
	var owner_by_id: Dictionary = {}
	for zone_v in m.zones:
		var zone_data: Dictionary = zone_v
		owner_by_id[zone_data["id"]] = zone_data["owner"]
	if not owner_by_id.values().has("player") or not owner_by_id.values().has("enemy"):
		push_error("TacticalMapSpec.from_dict: 至少需一个 owner=player 与一个 owner=enemy 的 zone")
		return null
	if not raw.has("enemy_max_onfield"):
		push_error("TacticalMapSpec.from_dict: 'enemy_max_onfield' 必填")
		return null
	var max_onfield: Variant = CoreNum.coerce_int(raw["enemy_max_onfield"])
	if max_onfield == null or int(max_onfield) < 1:
		push_error("TacticalMapSpec.from_dict: 'enemy_max_onfield' 必须是整数 >= 1，得到 %s" % raw["enemy_max_onfield"])
		return null
	m.enemy_max_onfield = int(max_onfield)
	if raw.has("contact_edges"):
		var normalized_edges: Variant = _normalize_edges(raw["contact_edges"], owner_by_id, m.zones, sv)
		if normalized_edges == null:
			return null
		m.contact_edges = normalized_edges
	if raw.has("exit_zone"):
		if typeof(raw["exit_zone"]) != TYPE_STRING:
			push_error("TacticalMapSpec.from_dict: 'exit_zone' 必须是字符串")
			return null
		m.exit_zone = String(raw["exit_zone"])
	if not m.exit_zone.is_empty():
		if not owner_by_id.has(m.exit_zone):
			push_error("TacticalMapSpec.from_dict: 'exit_zone'（%s）必须是已声明的 zone id" % m.exit_zone)
			return null
		if not _zone_in_any_edge(m.exit_zone, m.contact_edges):
			push_error("TacticalMapSpec.from_dict: 'exit_zone'（%s）必须至少落在一条接触边上（不可孤立）" % m.exit_zone)
			return null
	if raw.has("reinforce_zones"):
		var normalized_reinforce: Variant = _normalize_reinforce(raw["reinforce_zones"], owner_by_id)
		if normalized_reinforce == null:
			return null
		m.reinforce_zones = normalized_reinforce
	if sv == SCHEMA_VERSION:
		if not _validate_rectangles(m.zones):
			return null
		if not raw.has("obstacles") or not raw.has("deployment_bands"):
			push_error("TacticalMapSpec.from_dict: schema v2 必须显式声明 obstacles 与 deployment_bands")
			return null
		var normalized_obstacles: Variant = _normalize_obstacles(raw["obstacles"], m)
		if normalized_obstacles == null:
			return null
		m.obstacles = normalized_obstacles
		var normalized_bands: Variant = _normalize_bands(raw["deployment_bands"], m)
		if normalized_bands == null:
			return null
		m.deployment_bands = normalized_bands
		if not _validate_v2_reference_cells(m):
			return null
	return m


func to_dict() -> Dictionary:
	var out := {
		"schema_version": schema_version,
		"id": id,
		"display_name": display_name,
		"zones": _copy_array(zones),
		"contact_edges": _copy_array(contact_edges),
		"exit_zone": exit_zone,
		"enemy_max_onfield": enemy_max_onfield,
		"reinforce_zones": reinforce_zones.duplicate(),
	}
	if schema_version == SCHEMA_VERSION:
		out["deployment_bands"] = _copy_array(deployment_bands)
		out["obstacles"] = _copy_array(obstacles)
	return out


static func from_json_string(text: String) -> TacticalMapSpec:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("TacticalMapSpec.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


func duplicate_def() -> TacticalMapSpec:
	return TacticalMapSpec.from_dict(to_dict())


func equals(other: TacticalMapSpec) -> bool:
	return other != null and to_dict() == other.to_dict()


func zone(zone_id: String) -> Dictionary:
	for raw in zones:
		if String(raw["id"]) == zone_id:
			return (raw as Dictionary).duplicate(true)
	return {}


func is_position(position: Variant) -> bool:
	if typeof(position) != TYPE_DICTIONARY or not _exact(position, PackedStringArray(["zone", "cell"])):
		return false
	var cell: Variant = position.get("cell")
	if not _is_cell(cell):
		return false
	var zone_data := zone(String(position.get("zone", "")))
	return not zone_data.is_empty() and _cell_in_zone(cell, zone_data)


func canonical_position(zone_id: String, cell: Array) -> Dictionary:
	return {"zone": zone_id, "cell": _cell_copy(cell)}


func position_key(position: Dictionary) -> String:
	var cell: Array = position["cell"]
	return "%s\u001f%010d\u001f%010d" % [String(position["zone"]), int(cell[0]), int(cell[1])]


func global_cell(position: Dictionary) -> Array:
	var zone_data := zone(String(position["zone"]))
	if zone_data.is_empty() or schema_version != SCHEMA_VERSION:
		return []
	return [int(zone_data["origin"][0]) + int(position["cell"][0]), int(zone_data["origin"][1]) + int(position["cell"][1])]


func obstacle_at(position: Dictionary) -> Dictionary:
	for raw in obstacles:
		if String(raw["zone"]) == String(position["zone"]) and raw["cell"] == position["cell"]:
			return (raw as Dictionary).duplicate(true)
	return {}


func obstacle_use_at(position: Dictionary, use_kind: String = "") -> Dictionary:
	for raw in obstacles:
		var obstacle: Dictionary = raw
		if not use_kind.is_empty() and String(obstacle["use_kind"]) != use_kind:
			continue
		for use_cell_v in obstacle["use_cells"]:
			if String(obstacle["zone"]) == String(position["zone"]) and use_cell_v == position["cell"]:
				return obstacle.duplicate(true)
	return {}


func movement_cost(position: Dictionary, ignored_obstacle_key: String = "") -> int:
	var obstacle := obstacle_at(position)
	if obstacle.is_empty() or String(obstacle["key"]) == ignored_obstacle_key:
		return 1
	if String(obstacle["traversal"]) == "blocked":
		return -1
	return int(obstacle["move_cost"])


func positions_adjacent(a: Dictionary, b: Dictionary) -> bool:
	if not is_position(a) or not is_position(b):
		return false
	if String(a["zone"]) == String(b["zone"]):
		return _cells_adjacent(a["cell"], b["cell"])
	for edge_v in contact_edges:
		var edge: Dictionary = edge_v
		for portal_v in edge.get("portals", []):
			var portal: Dictionary = portal_v
			if String(a["zone"]) == String(edge["a"]) and String(b["zone"]) == String(edge["b"]) \
					and a["cell"] == portal["a_cell"] and b["cell"] == portal["b_cell"]:
				return true
			if String(a["zone"]) == String(edge["b"]) and String(b["zone"]) == String(edge["a"]) \
					and a["cell"] == portal["b_cell"] and b["cell"] == portal["a_cell"]:
				return true
	return false


func neighbors(position: Dictionary, occupied: Dictionary = {}, ignored_obstacle_key: String = "") -> Array:
	var out: Array = []
	if not is_position(position):
		return out
	var zone_data := zone(String(position["zone"]))
	var cell: Array = position["cell"]
	for delta in [[-1, 0], [0, -1], [0, 1], [1, 0]]:
		var next := canonical_position(String(position["zone"]), [int(cell[0]) + int(delta[0]), int(cell[1]) + int(delta[1])])
		if _cell_in_zone(next["cell"], zone_data):
			out.append(next)
	for edge_v in contact_edges:
		var edge: Dictionary = edge_v
		for portal_v in edge.get("portals", []):
			var portal: Dictionary = portal_v
			if String(position["zone"]) == String(edge["a"]) and cell == portal["a_cell"]:
				out.append(canonical_position(String(edge["b"]), portal["b_cell"]))
			elif String(position["zone"]) == String(edge["b"]) and cell == portal["b_cell"]:
				out.append(canonical_position(String(edge["a"]), portal["a_cell"]))
	var filtered: Array = []
	for next_v in out:
		var next: Dictionary = next_v
		if movement_cost(next, ignored_obstacle_key) < 0 or occupied.has(position_key(next)):
			continue
		filtered.append(next)
	filtered.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return position_key(a) < position_key(b))
	return filtered


## Deterministic Dijkstra ordered by cost, steps, then full position sequence.
func best_path(start: Dictionary, goals: Array, occupied: Dictionary = {}, ignored_obstacle_key: String = "") -> Dictionary:
	if not is_position(start) or movement_cost(start, ignored_obstacle_key) < 0:
		return {}
	var goal_keys: Dictionary = {}
	for goal_v in goals:
		if typeof(goal_v) == TYPE_DICTIONARY and is_position(goal_v):
			goal_keys[position_key(goal_v)] = true
	if goal_keys.is_empty():
		return {}
	var start_key := position_key(start)
	var candidates: Dictionary = {start_key: {"position": start.duplicate(true), "cost": 0, "steps": 0, "path": [start.duplicate(true)]}}
	var settled: Dictionary = {}
	while not candidates.is_empty():
		var chosen_key := ""
		var chosen: Dictionary = {}
		for key_v in candidates:
			var candidate: Dictionary = candidates[key_v]
			if chosen.is_empty() or _candidate_better(candidate, chosen):
				chosen_key = String(key_v)
				chosen = candidate
		candidates.erase(chosen_key)
		if settled.has(chosen_key):
			continue
		settled[chosen_key] = chosen
		if goal_keys.has(chosen_key):
			return {"positions": _copy_array(chosen["path"]), "total_cost": int(chosen["cost"]), "steps": int(chosen["steps"])}
		for next_v in neighbors(chosen["position"], occupied, ignored_obstacle_key):
			var next: Dictionary = next_v
			var key := position_key(next)
			if settled.has(key):
				continue
			var path: Array = _copy_array(chosen["path"])
			path.append(next.duplicate(true))
			var edge_cost := movement_cost(next, ignored_obstacle_key)
			if edge_cost < 0 or int(chosen["cost"]) > INT64_MAX - edge_cost:
				continue  # No representable path through this edge; never wrap ordering.
			var candidate := {"position": next, "cost": int(chosen["cost"]) + edge_cost,
				"steps": int(chosen["steps"]) + 1, "path": path}
			if not candidates.has(key) or _candidate_better(candidate, candidates[key]):
				candidates[key] = candidate
	return {}


func path_cost(positions: Array, ignored_obstacle_key: String = "") -> int:
	if positions.is_empty():
		return -1
	var total := 0
	for index in range(positions.size()):
		if typeof(positions[index]) != TYPE_DICTIONARY or not is_position(positions[index]):
			return -1
		if index == 0:
			continue
		if not positions_adjacent(positions[index - 1], positions[index]):
			return -1
		var cost := movement_cost(positions[index], ignored_obstacle_key)
		if cost < 0 or total > INT64_MAX - cost:
			return -1
		total += cost
	return total


static func _normalize_zones(value: Variant, sv: int) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("TacticalMapSpec.from_dict: 'zones' 必须是数组")
		return null
	if (value as Array).is_empty():
		push_error("TacticalMapSpec.from_dict: 'zones' 不能为空")
		return null
	var out: Array = []
	var seen: Dictionary = {}
	for raw_v in value:
		if typeof(raw_v) != TYPE_DICTIONARY:
			push_error("TacticalMapSpec.from_dict: 'zones' 元素必须是对象")
			return null
		var raw: Dictionary = raw_v
		var allowed := ZONE_KEYS_V1 if sv == LEGACY_SCHEMA_VERSION else ZONE_KEYS
		for key in raw:
			if not allowed.has(key):
				push_error("TacticalMapSpec.from_dict: zone 未知键 '%s'" % key)
				return null
		var zid: Variant = raw.get("id", null)
		var owner: Variant = raw.get("owner", null)
		if typeof(zid) != TYPE_STRING or String(zid).is_empty():
			push_error("TacticalMapSpec.from_dict: zone 'id' 必填且为非空字符串")
			return null
		if seen.has(zid):
			push_error("TacticalMapSpec.from_dict: zone id '%s' 重复" % zid)
			return null
		if typeof(owner) != TYPE_STRING or not OWNERS.has(String(owner)):
			push_error("TacticalMapSpec.from_dict: zone 'owner' 必填且 ∈ %s" % [OWNERS])
			return null
		var width: Variant = _req_pos_int(raw, "width")
		var height: Variant = _req_pos_int(raw, "height")
		if width == null or height == null:
			return null
		var tags: Variant = _string_array(raw.get("tags", []), "zone.tags")
		if tags == null:
			return null
		var normalized := {"id": String(zid), "owner": String(owner), "width": int(width), "height": int(height), "tags": tags}
		if sv == SCHEMA_VERSION:
			if not raw.has("origin") or not _is_cell(raw["origin"]):
				push_error("TacticalMapSpec.from_dict: schema v2 zone 'origin' 必须是 [int,int]")
				return null
			normalized["origin"] = _cell_copy(raw["origin"])
			if int(normalized["origin"][0]) > INT64_MAX - int(width) \
					or int(normalized["origin"][1]) > INT64_MAX - int(height):
				push_error("TacticalMapSpec.from_dict: v2 rectangle endpoint overflow")
				return null
		seen[zid] = true
		out.append(normalized)
	return out


static func _normalize_edges(value: Variant, zone_ids: Dictionary, normalized_zones: Array, sv: int) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("TacticalMapSpec.from_dict: 'contact_edges' 必须是数组")
		return null
	var out: Array = []
	var seen: Dictionary = {}
	for raw_v in value:
		if typeof(raw_v) != TYPE_DICTIONARY:
			push_error("TacticalMapSpec.from_dict: 'contact_edges' 元素必须是对象")
			return null
		var raw: Dictionary = raw_v
		var allowed := EDGE_KEYS_V1 if sv == LEGACY_SCHEMA_VERSION else EDGE_KEYS
		for key in raw:
			if not allowed.has(key):
				push_error("TacticalMapSpec.from_dict: edge 未知键 '%s'" % key)
				return null
		var a: Variant = raw.get("a", null)
		var b: Variant = raw.get("b", null)
		if typeof(a) != TYPE_STRING or String(a).is_empty() or typeof(b) != TYPE_STRING or String(b).is_empty():
			push_error("TacticalMapSpec.from_dict: edge 端点 'a'/'b' 必填且为非空字符串")
			return null
		if not zone_ids.has(a):
			push_error("TacticalMapSpec.from_dict: edge 端点 'a'（%s）必须是已声明的 zone id" % a)
			return null
		if not zone_ids.has(b):
			push_error("TacticalMapSpec.from_dict: edge 端点 'b'（%s）必须是已声明的 zone id" % b)
			return null
		if a == b:
			push_error("TacticalMapSpec.from_dict: edge 不能自环")
			return null
		var swap := String(a) > String(b)
		var lo := String(b) if swap else String(a)
		var hi := String(a) if swap else String(b)
		var edge_key := lo + "\u001f" + hi
		if seen.has(edge_key):
			push_error("TacticalMapSpec.from_dict: 接触边 {%s, %s} 重复" % [lo, hi])
			return null
		var edge := {"a": lo, "b": hi}
		if sv == SCHEMA_VERSION:
			var portals: Variant = _normalize_portals(raw.get("portals", null), String(a), String(b), normalized_zones)
			if portals == null:
				return null
			if swap:
				var swapped: Array = []
				for portal_v in portals:
					swapped.append({"a_cell": portal_v["b_cell"], "b_cell": portal_v["a_cell"]})
				portals = swapped
			(portals as Array).sort_custom(func(x: Dictionary, y: Dictionary) -> bool: return _portal_key(x) < _portal_key(y))
			edge["portals"] = portals
		seen[edge_key] = true
		out.append(edge)
	return out


static func _normalize_portals(value: Variant, a: String, b: String, normalized_zones: Array) -> Variant:
	if typeof(value) != TYPE_ARRAY or (value as Array).is_empty():
		push_error("TacticalMapSpec.from_dict: schema v2 edge portals 必须是非空数组")
		return null
	var za := _zone_from(normalized_zones, a)
	var zb := _zone_from(normalized_zones, b)
	var out: Array = []
	var seen: Dictionary = {}
	for raw_v in value:
		if typeof(raw_v) != TYPE_DICTIONARY or not _exact(raw_v, PORTAL_KEYS):
			push_error("TacticalMapSpec.from_dict: portal 键必须精确为 a_cell/b_cell")
			return null
		var raw: Dictionary = raw_v
		if not _is_cell(raw["a_cell"]) or not _is_cell(raw["b_cell"]) \
				or not _cell_in_zone(raw["a_cell"], za) or not _cell_in_zone(raw["b_cell"], zb):
			push_error("TacticalMapSpec.from_dict: portal cell 越界")
			return null
		var ga := [int(za["origin"][0]) + int(raw["a_cell"][0]), int(za["origin"][1]) + int(raw["a_cell"][1])]
		var gb := [int(zb["origin"][0]) + int(raw["b_cell"][0]), int(zb["origin"][1]) + int(raw["b_cell"][1])]
		if not _cells_adjacent(ga, gb):
			push_error("TacticalMapSpec.from_dict: portal global Manhattan 必须恰为 1")
			return null
		var portal := {"a_cell": _cell_copy(raw["a_cell"]), "b_cell": _cell_copy(raw["b_cell"])}
		var key := _portal_key(portal)
		if seen.has(key):
			push_error("TacticalMapSpec.from_dict: portal 重复")
			return null
		seen[key] = true
		out.append(portal)
	return out


static func _normalize_obstacles(value: Variant, map: TacticalMapSpec) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("TacticalMapSpec.from_dict: obstacles 必须是数组")
		return null
	var out: Array = []
	var keys: Dictionary = {}
	var obstacle_positions: Dictionary = {}
	var use_positions: Dictionary = {}
	for raw_v in value:
		if typeof(raw_v) != TYPE_DICTIONARY or not _exact(raw_v, OBSTACLE_KEYS):
			push_error("TacticalMapSpec.from_dict: obstacle 键集不精确")
			return null
		var raw: Dictionary = raw_v
		var key: Variant = raw["key"]
		if typeof(key) != TYPE_STRING or not _valid_token(String(key)) or keys.has(key):
			push_error("TacticalMapSpec.from_dict: obstacle key 必须是唯一 snake_case")
			return null
		var pos := {"zone": raw["zone"], "cell": raw["cell"]}
		if typeof(raw["zone"]) != TYPE_STRING or not _is_cell(raw["cell"]) or not map.is_position(pos):
			push_error("TacticalMapSpec.from_dict: obstacle position 非法")
			return null
		var pos_key := map.position_key(pos)
		if obstacle_positions.has(pos_key):
			push_error("TacticalMapSpec.from_dict: obstacle position 重复")
			return null
		obstacle_positions[pos_key] = true
		if typeof(raw["traversal"]) != TYPE_STRING or not TRAVERSALS.has(String(raw["traversal"])):
			push_error("TacticalMapSpec.from_dict: obstacle traversal 非法")
			return null
		var cost: Variant = CoreNum.coerce_int(raw["move_cost"])
		if cost == null or (String(raw["traversal"]) == "blocked" and int(cost) != 0) \
				or (String(raw["traversal"]) == "costly" and int(cost) < 2):
			push_error("TacticalMapSpec.from_dict: obstacle move_cost 与 traversal 不一致")
			return null
		if typeof(raw["use_kind"]) != TYPE_STRING or not USE_KINDS.has(String(raw["use_kind"])):
			push_error("TacticalMapSpec.from_dict: obstacle use_kind 非法")
			return null
		if typeof(raw["use_cells"]) != TYPE_ARRAY or typeof(raw["modifiers"]) != TYPE_DICTIONARY:
			push_error("TacticalMapSpec.from_dict: obstacle use_cells/modifiers 类型非法")
			return null
		var use_cells: Array = []
		for cell_v in raw["use_cells"]:
			var use_pos := {"zone": String(raw["zone"]), "cell": cell_v}
			if not _is_cell(cell_v) or not map.is_position(use_pos) or not map.positions_adjacent(pos, use_pos):
				push_error("TacticalMapSpec.from_dict: obstacle use_cell 必须同 zone 四邻接且在界内")
				return null
			var use_key := map.position_key(use_pos)
			if use_positions.has(use_key):
				push_error("TacticalMapSpec.from_dict: obstacle use_cell 不能重复声明")
				return null
			use_positions[use_key] = true
			use_cells.append(_cell_copy(cell_v))
		var modifiers: Variant = _normalize_modifiers(raw["modifiers"], String(raw["use_kind"]))
		if modifiers == null:
			return null
		if String(raw["use_kind"]) == "none" and (not use_cells.is_empty() or not (modifiers as Dictionary).is_empty()):
			push_error("TacticalMapSpec.from_dict: use_kind none 必须无 use_cells/modifiers")
			return null
		if String(raw["use_kind"]) != "none" and use_cells.is_empty():
			push_error("TacticalMapSpec.from_dict: 可利用 obstacle 必须有 use_cells")
			return null
		keys[key] = true
		out.append({"key": String(key), "zone": String(raw["zone"]), "cell": _cell_copy(raw["cell"]),
			"traversal": String(raw["traversal"]), "move_cost": int(cost), "use_kind": String(raw["use_kind"]),
			"use_cells": use_cells, "modifiers": modifiers})
	return out


static func _normalize_modifiers(value: Dictionary, use_kind: String) -> Variant:
	for key in value:
		if not MODIFIER_KEYS.has(key):
			push_error("TacticalMapSpec.from_dict: obstacle modifier 未知键 '%s'" % key)
			return null
	var out: Dictionary = {}
	var positive := false
	for key in MODIFIER_KEYS:
		if not value.has(key):
			continue
		var parsed: Variant = CoreNum.coerce_int(value[key])
		if parsed == null or int(parsed) < 0 or int(parsed) > 10000:
			push_error("TacticalMapSpec.from_dict: obstacle modifier 必须是 0..10000 整数")
			return null
		if int(parsed) > 0:
			positive = true
		out[key] = int(parsed)
	if use_kind == "cover" and int(out.get("attack_flat", 0)) != 0:
		push_error("TacticalMapSpec.from_dict: cover 不允许 attack_flat")
		return null
	if use_kind == "chokepoint" and (int(out.get("defense_flat", 0)) != 0 or int(out.get("evasion_bp", 0)) != 0):
		push_error("TacticalMapSpec.from_dict: chokepoint 只允许 attack_flat")
		return null
	if use_kind != "none" and not positive:
		push_error("TacticalMapSpec.from_dict: 可利用 obstacle 至少一个 modifier > 0")
		return null
	return out


static func _normalize_bands(value: Variant, map: TacticalMapSpec) -> Variant:
	if typeof(value) != TYPE_ARRAY or (value as Array).size() != 2:
		push_error("TacticalMapSpec.from_dict: deployment_bands 必须恰有 player/enemy 两项")
		return null
	var out: Array = []
	var by_side: Dictionary = {}
	for raw_v in value:
		if typeof(raw_v) != TYPE_DICTIONARY or not _exact(raw_v, BAND_KEYS):
			push_error("TacticalMapSpec.from_dict: deployment_band 键集不精确")
			return null
		var raw: Dictionary = raw_v
		if typeof(raw["side"]) != TYPE_STRING or not SIDES.has(String(raw["side"])) or by_side.has(raw["side"]):
			push_error("TacticalMapSpec.from_dict: deployment_band side 必须 player/enemy 各一")
			return null
		if typeof(raw["boundary"]) != TYPE_STRING or not BOUNDARIES.has(String(raw["boundary"])):
			push_error("TacticalMapSpec.from_dict: deployment_band boundary 非法")
			return null
		if typeof(raw["positions"]) != TYPE_ARRAY or (raw["positions"] as Array).is_empty():
			push_error("TacticalMapSpec.from_dict: deployment_band positions 不能为空")
			return null
		var distance: Variant = CoreNum.coerce_int(raw["min_opponent_distance"])
		if distance == null or int(distance) < 2:
			push_error("TacticalMapSpec.from_dict: min_opponent_distance 非法")
			return null
		var positions: Array = []
		var seen: Dictionary = {}
		for pos_v in raw["positions"]:
			if typeof(pos_v) != TYPE_DICTIONARY or not map.is_position(pos_v) or map.movement_cost(pos_v) < 0:
				push_error("TacticalMapSpec.from_dict: deployment position 非法或 blocked")
				return null
			var pos: Dictionary = pos_v
			var key := map.position_key(pos)
			if seen.has(key):
				push_error("TacticalMapSpec.from_dict: deployment position 重复")
				return null
			seen[key] = true
			positions.append({"zone": String(pos["zone"]), "cell": _cell_copy(pos["cell"])})
		var normalized := {"side": String(raw["side"]), "boundary": String(raw["boundary"]),
			"positions": positions, "min_opponent_distance": int(distance)}
		by_side[raw["side"]] = normalized
		out.append(normalized)
	var pb: String = by_side["player"]["boundary"]
	var eb: String = by_side["enemy"]["boundary"]
	if not ((pb == "north" and eb == "south") or (pb == "south" and eb == "north") \
			or (pb == "west" and eb == "east") or (pb == "east" and eb == "west")):
		push_error("TacticalMapSpec.from_dict: 双方 deployment boundary 必须严格对边")
		return null
	if not _validate_band_span(map, by_side):
		return null
	return out


static func _validate_band_span(map: TacticalMapSpec, by_side: Dictionary) -> bool:
	var horizontal := ["west", "east"].has(String(by_side["player"]["boundary"]))
	var axis_min := INT64_MAX
	var axis_max := INT64_MIN
	for zone_v in map.zones:
		var zone_data: Dictionary = zone_v
		for x in range(int(zone_data["width"])):
			for y in range(int(zone_data["height"])):
				var pos := {"zone": zone_data["id"], "cell": [x, y]}
				if map.movement_cost(pos) < 0:
					continue
				var global := map.global_cell(pos)
				var axis := int(global[0] if horizontal else global[1])
				axis_min = mini(axis_min, axis)
				axis_max = maxi(axis_max, axis)
	if axis_max < axis_min or (axis_min < 0 and axis_max > INT64_MAX + axis_min):
		push_error("TacticalMapSpec.from_dict: v2 deployment span overflow")
		return false
	var distance := axis_max - axis_min
	if distance == INT64_MAX:
		push_error("TacticalMapSpec.from_dict: v2 deployment span overflow")
		return false
	# ceil(2 * distance / 3), avoiding an overflowing intermediate product.
	var required := maxi(2, (distance / 3) * 2 + ((distance % 3) * 2 + 2) / 3)
	for side in SIDES:
		var band: Dictionary = by_side[side]
		if int(band["min_opponent_distance"]) != required:
			push_error("TacticalMapSpec.from_dict: min_opponent_distance 必须等于 span 派生值 %d" % required)
			return false
		var wants_min := ["north", "west"].has(String(band["boundary"]))
		for pos_v in band["positions"]:
			var global := map.global_cell(pos_v)
			var axis := int(global[0] if horizontal else global[1])
			if axis != (axis_min if wants_min else axis_max):
				push_error("TacticalMapSpec.from_dict: deployment position 必须在作者化 global boundary")
				return false
	for p_v in by_side["player"]["positions"]:
		for e_v in by_side["enemy"]["positions"]:
			var path := map.best_path(p_v, [e_v])
			if path.is_empty() or int(path["total_cost"]) < required:
				push_error("TacticalMapSpec.from_dict: 双方 deployment position 无路或分离不足")
				return false
	return true


static func _validate_rectangles(normalized_zones: Array) -> bool:
	for i in range(normalized_zones.size()):
		var a: Dictionary = normalized_zones[i]
		for j in range(i + 1, normalized_zones.size()):
			var b: Dictionary = normalized_zones[j]
			var overlap_x := int(a["origin"][0]) < int(b["origin"][0]) + int(b["width"]) \
					and int(b["origin"][0]) < int(a["origin"][0]) + int(a["width"])
			var overlap_y := int(a["origin"][1]) < int(b["origin"][1]) + int(b["height"]) \
					and int(b["origin"][1]) < int(a["origin"][1]) + int(a["height"])
			if overlap_x and overlap_y:
				push_error("TacticalMapSpec.from_dict: zone global rectangles 不得重叠")
				return false
	return true


static func _validate_v2_reference_cells(map: TacticalMapSpec) -> bool:
	var obstacle_positions: Dictionary = {}
	for obstacle_v in map.obstacles:
		var obstacle: Dictionary = obstacle_v
		obstacle_positions[map.position_key({"zone": obstacle["zone"], "cell": obstacle["cell"]})] = true
	for obstacle_v in map.obstacles:
		var obstacle: Dictionary = obstacle_v
		for use_cell_v in obstacle["use_cells"]:
			var use_position := {"zone": String(obstacle["zone"]), "cell": use_cell_v}
			if obstacle_positions.has(map.position_key(use_position)):
				push_error("TacticalMapSpec.from_dict: obstacle use_cell 不得与任一 obstacle cell 重合")
				return false
	for edge_v in map.contact_edges:
		for portal_v in edge_v["portals"]:
			for pos in [{"zone": edge_v["a"], "cell": portal_v["a_cell"]}, {"zone": edge_v["b"], "cell": portal_v["b_cell"]}]:
				# A costly cell is still a traversable portal endpoint. Its authored
				# entering cost applies through movement_cost/best_path as usual.
				if map.movement_cost(pos) < 0:
					push_error("TacticalMapSpec.from_dict: portal 不得与 blocked obstacle cell 重合")
					return false
	for band_v in map.deployment_bands:
		for pos_v in band_v["positions"]:
			if obstacle_positions.has(map.position_key(pos_v)):
				push_error("TacticalMapSpec.from_dict: deployment position 不得与 obstacle cell 重合")
				return false
	return true


static func _candidate_better(a: Dictionary, b: Dictionary) -> bool:
	if int(a["cost"]) != int(b["cost"]):
		return int(a["cost"]) < int(b["cost"])
	if int(a["steps"]) != int(b["steps"]):
		return int(a["steps"]) < int(b["steps"])
	return _path_key(a["path"]) < _path_key(b["path"])


static func _path_key(path: Array) -> String:
	var parts: PackedStringArray = []
	for pos_v in path:
		var pos: Dictionary = pos_v
		parts.append("%s\u001f%010d\u001f%010d" % [String(pos["zone"]), int(pos["cell"][0]), int(pos["cell"][1])])
	return "\u001e".join(parts)


static func _portal_key(portal: Dictionary) -> String:
	return "%010d:%010d:%010d:%010d" % [int(portal["a_cell"][0]), int(portal["a_cell"][1]), int(portal["b_cell"][0]), int(portal["b_cell"][1])]


static func _zone_from(normalized_zones: Array, zone_id: String) -> Dictionary:
	for zone_v in normalized_zones:
		if String(zone_v["id"]) == zone_id:
			return zone_v
	return {}


static func _zone_in_any_edge(zone_id: String, edges: Array) -> bool:
	for edge_v in edges:
		if String(edge_v["a"]) == zone_id or String(edge_v["b"]) == zone_id:
			return true
	return false


static func _normalize_reinforce(value: Variant, owner_by_id: Dictionary) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("TacticalMapSpec.from_dict: 'reinforce_zones' 必须是数组")
		return null
	var out: Array = []
	for item in value:
		if typeof(item) != TYPE_STRING:
			push_error("TacticalMapSpec.from_dict: 'reinforce_zones' 元素必须是字符串，得到 %s" % item)
			return null
		if not owner_by_id.has(item):
			push_error("TacticalMapSpec.from_dict: 'reinforce_zones' 项（%s）必须是已声明的 zone id" % item)
			return null
		if owner_by_id[item] != "enemy":
			push_error("TacticalMapSpec.from_dict: 'reinforce_zones' 项（%s）必须是 owner=enemy 的 zone" % item)
			return null
		if out.has(item):
			push_error("TacticalMapSpec.from_dict: 'reinforce_zones' 项（%s）重复" % item)
			return null
		out.append(item)
	return out


static func _req_pos_int(raw: Dictionary, key: String) -> Variant:
	if not raw.has(key):
		push_error("TacticalMapSpec.from_dict: zone '%s' 必填" % key)
		return null
	var parsed: Variant = CoreNum.coerce_int(raw[key])
	if parsed == null or int(parsed) < 1:
		push_error("TacticalMapSpec.from_dict: zone '%s' 必须是整数 >= 1" % key)
		return null
	return int(parsed)


static func _string_array(value: Variant, field: String) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("TacticalMapSpec.from_dict: '%s' 必须是数组" % field)
		return null
	var out: Array = []
	for item in value:
		if typeof(item) != TYPE_STRING:
			push_error("TacticalMapSpec.from_dict: '%s' 元素必须是字符串" % field)
			return null
		out.append(String(item))
	return out


static func _cell_in_zone(cell: Array, zone_data: Dictionary) -> bool:
	return not zone_data.is_empty() and int(cell[0]) >= 0 and int(cell[1]) >= 0 \
			and int(cell[0]) < int(zone_data["width"]) and int(cell[1]) < int(zone_data["height"])


static func _is_cell(value: Variant) -> bool:
	return typeof(value) == TYPE_ARRAY and (value as Array).size() == 2 \
			and CoreNum.coerce_int(value[0]) != null and CoreNum.coerce_int(value[1]) != null


static func _cell_copy(value: Variant) -> Array:
	return [int(CoreNum.coerce_int(value[0])), int(CoreNum.coerce_int(value[1]))]


static func _valid_token(value: String) -> bool:
	if value.is_empty() or value[0] < "a" or value[0] > "z":
		return false
	for index in range(1, value.length()):
		var c := value[index]
		if not ((c >= "a" and c <= "z") or (c >= "0" and c <= "9") or c == "_"):
			return false
	return true


static func _exact(value: Dictionary, keys: PackedStringArray) -> bool:
	if value.size() != keys.size():
		return false
	for key in keys:
		if not value.has(key):
			return false
	return true


static func _copy_array(value: Array) -> Array:
	var out: Array = []
	for item in value:
		out.append((item as Dictionary).duplicate(true) if typeof(item) == TYPE_DICTIONARY else item)
	return out


static func _axis_adjacent(a: int, b: int) -> bool:
	return (a < INT64_MAX and a + 1 == b) or (b < INT64_MAX and b + 1 == a)


static func _cells_adjacent(a: Array, b: Array) -> bool:
	return (int(a[0]) == int(b[0]) and _axis_adjacent(int(a[1]), int(b[1]))) \
		or (int(a[1]) == int(b[1]) and _axis_adjacent(int(a[0]), int(b[0])))
