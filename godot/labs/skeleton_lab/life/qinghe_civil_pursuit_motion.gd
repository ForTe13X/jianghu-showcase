class_name QingheCivilPursuitMotion
extends RefCounted
## Geometry-only decision shared by detached previews and the owning civil clock.
## No Life/Jobs/World, clocks, RNG, save, ACT or crime authority lives here.
const Catalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const DIRECTIONS := [[0, -1], [1, 0], [0, 1], [-1, 0]]
const PHASES := ["approaching", "arrived", "contact_ready", "exhausted"]


static func decide(rows: Array, officer_id: String, last_known: Dictionary,
		source: Catalog.SourceContext, player: Dictionary = {}, searching: bool = false) -> Dictionary:
	if source == null or not source.is_valid() or not _address_valid(last_known, source):
		return _failed("pursuit requires actual source memory")
	var officer: Dictionary = {}
	var seen := {}
	var occupied := {}
	for value: Variant in rows:
		if not value is Dictionary or typeof(value.get("id")) != TYPE_STRING \
				or String(value["id"]).is_empty() or seen.has(value["id"]):
			return _failed("pursuit body identity differs")
		var address := _address(value)
		if not _address_valid(address, source) or occupied.has(_key(address)):
			return _failed("pursuit bodies require distinct actual source cells")
		seen[value["id"]] = true
		occupied[_key(address)] = true
		if value["id"] == officer_id: officer = address
	if officer.is_empty() or not _same_plane(officer, last_known): return _failed("pursuit cannot cross a plane")
	if not player.is_empty() and (not _address_valid(player, source) or occupied.has(_key(player))):
		return _failed("current player overlaps a resident or lacks source ground")
	var out := {"ok": true, "officer_address": officer.duplicate(true), "edges": [],
		"last_known_player": last_known.duplicate(true), "last_sighting": {},
		"phase": "arrived" if searching else "approaching", "events": [], "diagnostic": ""}
	var visible := can_see(officer, player, rows, officer_id, source)
	if visible: _observe(out, officer, player)
	elif searching:
		out["phase"] = "exhausted"
		out["events"].append({"kind": "pursuit_search_exhausted"})
	for _index in range(2):
		if out["phase"] == "exhausted": break
		if visible and _distance(officer, player) == 1:
			out["phase"] = "contact_ready"
			break
		if not visible and _distance(officer, out["last_known_player"]) == 1:
			out["phase"] = "arrived"
			out["events"].append({"kind": "pursuit_last_known_arrived"})
			break
		var route := _neighbor_route(officer, out["last_known_player"], rows, player, officer_id, source)
		if route.is_empty():
			out["events"].append({"kind": "pursuit_route_blocked"})
			break
		var next: Dictionary = route[0]
		var edge := source.edge_descriptor(officer, next)
		officer = next.duplicate(true)
		out["edges"].append(edge)
		out["events"].append({"kind": "pursuit_edge", "officer_id": officer_id, "edge": edge.duplicate(true)})
		visible = can_see(officer, player, rows, officer_id, source)
		if visible: _observe(out, officer, player)
		if visible and _distance(officer, player) == 1:
			out["phase"] = "contact_ready"
			break
		if not visible and _distance(officer, out["last_known_player"]) == 1:
			out["phase"] = "arrived"
			out["events"].append({"kind": "pursuit_last_known_arrived"})
			break
	out["officer_address"] = officer.duplicate(true)
	return out


static func can_see(a: Dictionary, b: Dictionary, rows: Array, officer_id: String,
		source: Catalog.SourceContext) -> bool:
	if b.is_empty() or not _same_plane(a, b): return false
	var dx: int = int(b["cell"][0]) - int(a["cell"][0])
	var dy: int = int(b["cell"][1]) - int(a["cell"][1])
	var distance: int = absi(dx) + absi(dy)
	if distance < 1 or distance > 6 or ((dx == 0) == (dy == 0)): return false
	var previous := a
	for index in range(1, distance + 1):
		var next := {"site_id": a["site_id"], "floor_id": a["floor_id"],
			"cell": [int(a["cell"][0]) + signi(dx) * index, int(a["cell"][1]) + signi(dy) * index]}
		if not source.edge_valid(previous, next) or _occupied(next, rows, officer_id): return false
		previous = next
	return true


static func _observe(out: Dictionary, officer: Dictionary, player: Dictionary) -> void:
	out["last_known_player"] = player.duplicate(true)
	out["last_sighting"] = {"officer_address": officer.duplicate(true), "player_address": player.duplicate(true)}
	out["phase"] = "approaching"
	out["events"].append({"kind": "pursuit_sighting", "officer_address": officer.duplicate(true),
		"player_address": player.duplicate(true)})


static func _neighbor_route(start: Dictionary, target: Dictionary, rows: Array,
		player: Dictionary, officer_id: String, source: Catalog.SourceContext) -> Array:
	var best: Array = []
	for direction: Array in DIRECTIONS:
		var goal := {"site_id": target["site_id"], "floor_id": target["floor_id"],
			"cell": [int(target["cell"][0]) + direction[0], int(target["cell"][1]) + direction[1]]}
		if not source.address_valid(goal) or goal == player or _occupied(goal, rows, officer_id): continue
		if start == goal: return []
		var route := _route(start, goal, rows, player, officer_id, source)
		if not route.is_empty() and (best.is_empty() or route.size() < best.size()): best = route
	return best


static func _route(start: Dictionary, goal: Dictionary, rows: Array, player: Dictionary,
		officer_id: String, source: Catalog.SourceContext) -> Array:
	var queue: Array = [start]
	var addresses := {_key(start): start}
	var parents := {_key(start): ""}
	var cursor := 0
	while cursor < queue.size() and addresses.size() <= 32768:
		var current: Dictionary = queue[cursor]
		cursor += 1
		if current == goal:
			var result: Array = []
			var key := _key(current)
			while not String(parents[key]).is_empty():
				result.push_front(addresses[key].duplicate(true))
				key = parents[key]
			return result
		for direction: Array in DIRECTIONS:
			var next := {"site_id": current["site_id"], "floor_id": current["floor_id"],
				"cell": [int(current["cell"][0]) + direction[0], int(current["cell"][1]) + direction[1]]}
			var key := _key(next)
			if parents.has(key) or next == player or _occupied(next, rows, officer_id) \
					or not source.edge_valid(current, next): continue
			parents[key] = _key(current)
			addresses[key] = next
			queue.append(next)
	return []


static func _address(value: Dictionary) -> Dictionary:
	return {"site_id": value.get("site_id", ""), "floor_id": value.get("floor_id", ""),
		"cell": value.get("cell", []).duplicate() if value.get("cell") is Array else []}


static func _address_valid(value: Dictionary, source: Catalog.SourceContext) -> bool:
	return value.size() == 3 and value.has_all(["site_id", "floor_id", "cell"]) and source.address_valid(value)


static func _same_plane(a: Dictionary, b: Dictionary) -> bool:
	return a["site_id"] == b["site_id"] and a["floor_id"] == b["floor_id"]


static func _distance(a: Dictionary, b: Dictionary) -> int:
	if not _same_plane(a, b): return 2147483647
	return absi(int(a["cell"][0]) - int(b["cell"][0])) + absi(int(a["cell"][1]) - int(b["cell"][1]))


static func _occupied(address: Dictionary, rows: Array, except_id: String) -> bool:
	for row: Dictionary in rows:
		if row["id"] != except_id and _address(row) == address: return true
	return false


static func _key(address: Dictionary) -> String:
	return JSON.stringify([address["site_id"], address["floor_id"], address["cell"]])


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "diagnostic": reason}
