class_name RtGridRules
extends RefCounted
## Pure geometry checks and stable ordering for the RT lab's cardinal grid.

const MAX_WALK_TICKS := 1000000
const MAX_WALK_BASIS_POINTS := 1000000


static func cell_key(cell: Array) -> String:
	return "%d,%d" % [int(cell[0]), int(cell[1])]


static func occupancy_entry(cell: Array, actor_id: String) -> String:
	return "%s=%s" % [cell_key(cell), actor_id]


static func occupant_at(occupancy: Array, cell: Array) -> String:
	var prefix := cell_key(cell) + "="
	for entry in occupancy:
		var text := String(entry)
		if text.begins_with(prefix):
			return text.substr(prefix.length())
	return ""


static func reservation_at(reservations: Array, cell: Array) -> String:
	return occupant_at(reservations, cell)


static func is_walkable(board: Dictionary, cell: Array) -> bool:
	if cell.size() != 2:
		return false
	var x: int = int(cell[0])
	var y: int = int(cell[1])
	var width: int = int(board.get("width", 0))
	var height: int = int(board.get("height", 0))
	var terrain: Array = board.get("terrain", [])
	if x < 0 or y < 0 or x >= width or y >= height or terrain.size() != height:
		return false
	return String(terrain[y]).substr(x, 1) != "#"


## Explicit M3 void: blocked to ordinary feet, with no derived solid ray volume.
static func is_void(board: Dictionary, cell: Array) -> bool:
	return (board.get("elevation", {}).get("void_cells", []) as Array).has(cell)


## Canonical standing height. Flat boards preserve H0 without gaining new state.
static func height_at(board: Dictionary, cell: Array) -> int:
	if not is_walkable(board, cell):
		return -1
	if not board.has("elevation"):
		return 0
	var elevation_value: Variant = board["elevation"]
	if typeof(elevation_value) != TYPE_DICTIONARY \
			or String(elevation_value.get("policy", "")) != "h0_h1_stairs_v1":
		return -1
	var rows: Variant = elevation_value.get("height_rows", null)
	if typeof(rows) != TYPE_ARRAY or rows.size() != int(board["height"]):
		return -1
	var row: Variant = rows[int(cell[1])]
	if typeof(row) != TYPE_ARRAY or row.size() != int(board["width"]):
		return -1
	var value: Variant = row[int(cell[0])]
	if typeof(value) != TYPE_INT or int(value) < 0 or int(value) > 1:
		return -1
	return int(value)


## Ordinary cardinal permission is independent from occupancy and timing. A
## height boundary needs an authored directed stair; its reverse is not implied.
static func can_walk_edge(board: Dictionary, from_cell: Array, to_cell: Array) -> bool:
	if not is_walkable(board, from_cell) or not is_walkable(board, to_cell) \
			or not is_cardinal_neighbor(from_cell, to_cell):
		return false
	if not board.has("elevation"):
		return true
	var from_height := height_at(board, from_cell)
	var to_height := height_at(board, to_cell)
	if from_height < 0 or to_height < 0:
		return false
	return from_height == to_height or _stair_extra_ticks(board, from_cell, to_cell) >= 0


static func _stair_extra_ticks(board: Dictionary, from_cell: Array, to_cell: Array) -> int:
	if height_at(board, from_cell) == height_at(board, to_cell):
		return 0
	var elevation_value: Variant = board.get("elevation", null)
	if typeof(elevation_value) != TYPE_DICTIONARY:
		return -1
	var links: Variant = elevation_value.get("stair_links", null)
	if typeof(links) != TYPE_ARRAY:
		return -1
	for link_value in links:
		if typeof(link_value) != TYPE_DICTIONARY:
			return -1
		var link: Dictionary = link_value
		if link.get("from", []) == from_cell and link.get("to", []) == to_cell:
			var extra: Variant = link.get("extra_ticks", null)
			return int(extra) if typeof(extra) == TYPE_INT and int(extra) >= 0 \
				and int(extra) <= MAX_WALK_TICKS else -1
	return -1


static func movement_cost(board: Dictionary, cell: Array) -> int:
	if not is_walkable(board, cell):
		return -1
	var metadata: Dictionary = board.get("tile_metadata", {})
	var traversal_costs: Variant = metadata.get("traversal_costs", [])
	if typeof(traversal_costs) != TYPE_ARRAY:
		return 1
	for entry_value in traversal_costs:
		if typeof(entry_value) != TYPE_DICTIONARY:
			continue
		var entry: Dictionary = entry_value
		if typeof(entry.get("cell", null)) == TYPE_ARRAY and entry["cell"] == cell \
				and typeof(entry.get("cost", null)) == TYPE_INT and int(entry["cost"]) > 0:
			return int(entry["cost"])
	return 1


## Opt-in terrain timing. The source and destination surface are averaged, then
## the actor's movement rate is applied with one integer ceiling. Fixed boards
## keep their existing timing outside this helper.
static func walk_ticks(board: Dictionary, from_cell: Array, to_cell: Array,
		move_rate_bp: int = 10000) -> int:
	if not can_walk_edge(board, from_cell, to_cell) \
			or move_rate_bp < 1 or move_rate_bp > MAX_WALK_BASIS_POINTS:
		return -1
	var timing_value: Variant = board.get("movement_timing", null)
	if typeof(timing_value) != TYPE_DICTIONARY:
		return -1
	var timing: Dictionary = timing_value
	var policy := String(timing.get("policy", ""))
	if policy not in ["terrain_average_v1", "terrain_stairs_v1"] \
			or typeof(timing.get("base_ticks", null)) != TYPE_INT \
			or typeof(timing.get("minimum_ticks", null)) != TYPE_INT:
		return -1
	var base_ticks := int(timing["base_ticks"])
	var minimum_ticks := int(timing["minimum_ticks"])
	if base_ticks < 1 or base_ticks > MAX_WALK_TICKS \
			or minimum_ticks < 1 or minimum_ticks > MAX_WALK_TICKS:
		return -1
	var from_bp := _walk_cost_bp(board, from_cell)
	var to_bp := _walk_cost_bp(board, to_cell)
	if from_bp < 1 or to_bp < 1:
		return -1
	var extra_ticks := 0
	if policy == "terrain_stairs_v1":
		if not board.has("elevation"):
			return -1
		extra_ticks = _stair_extra_ticks(board, from_cell, to_cell)
		if extra_ticks < 0:
			return -1
	# Validated bounds keep this numerator <= 2.02e16 inside signed 64-bit arithmetic.
	var numerator: int = (base_ticks * (from_bp + to_bp) + 20000 * extra_ticks) * 10000
	var denominator: int = 20000 * move_rate_bp
	@warning_ignore("integer_division")
	var duration: int = (numerator + denominator - 1) / denominator
	duration = maxi(minimum_ticks, duration)
	return duration if duration <= MAX_WALK_TICKS else -1


static func _walk_cost_bp(board: Dictionary, cell: Array) -> int:
	var metadata: Dictionary = board.get("tile_metadata", {})
	var costs: Variant = metadata.get("walk_costs_bp", [])
	if typeof(costs) != TYPE_ARRAY:
		return -1
	for entry_value in costs:
		if typeof(entry_value) != TYPE_DICTIONARY:
			return -1
		var entry: Dictionary = entry_value
		if typeof(entry.get("cell", null)) != TYPE_ARRAY:
			return -1
		if entry["cell"] == cell:
			if typeof(entry.get("cost_bp", null)) != TYPE_INT:
				return -1
			var cost_bp := int(entry["cost_bp"])
			return cost_bp if cost_bp >= 1 and cost_bp <= MAX_WALK_BASIS_POINTS else -1
	return 10000


static func cover_at(board: Dictionary, cell: Array) -> Dictionary:
	var metadata: Dictionary = board.get("tile_metadata", {})
	var cover_cells: Variant = metadata.get("cover_cells", [])
	if typeof(cover_cells) != TYPE_ARRAY:
		return {}
	for entry_value in cover_cells:
		if typeof(entry_value) != TYPE_DICTIONARY:
			continue
		var entry: Dictionary = entry_value
		if typeof(entry.get("cell", null)) == TYPE_ARRAY and entry["cell"] == cell:
			return entry.duplicate(true)
	return {}


## Deterministic shortest path ordered by total destination-cell effort (legacy)
## or actual walking ticks (opt-in terrain timing), then steps, then the full x/y
## cell sequence. Reservations and occupancy block every cell except the start.
static func best_path(board: Dictionary, start: Array, goals: Array,
		occupied_cells: Array = [], reserved_cells: Array = [], move_rate_bp: int = 10000) -> Dictionary:
	if not is_walkable(board, start):
		return {}
	var goal_keys: Dictionary = {}
	for goal_value in goals:
		if typeof(goal_value) == TYPE_ARRAY and goal_value.size() == 2 \
				and is_walkable(board, goal_value):
			goal_keys[cell_key(goal_value)] = true
	if goal_keys.is_empty():
		return {}
	var start_key := cell_key(start)
	var candidates: Dictionary = {start_key: {"cell": start.duplicate(), "cost": 0,
		"steps": 0, "path": [start.duplicate()]}}
	var settled: Dictionary = {}
	var directions: Array[Vector2i] = [Vector2i.LEFT, Vector2i.UP,
		Vector2i.DOWN, Vector2i.RIGHT]
	while not candidates.is_empty():
		var chosen_key := ""
		var chosen: Dictionary = {}
		for key_value in candidates:
			var candidate: Dictionary = candidates[key_value]
			if chosen.is_empty() or _candidate_better(candidate, chosen):
				chosen_key = String(key_value)
				chosen = candidate
		candidates.erase(chosen_key)
		if settled.has(chosen_key):
			continue
		settled[chosen_key] = chosen
		if goal_keys.has(chosen_key):
			return {"positions": _copy_cells(chosen["path"]),
				"total_cost": int(chosen["cost"]), "steps": int(chosen["steps"])}
		var current: Array = chosen["cell"]
		for direction in directions:
			var next: Array[int] = [int(current[0]) + direction.x, int(current[1]) + direction.y]
			if not can_walk_edge(board, current, next) or _cell_taken(occupied_cells, next) \
					or _cell_taken(reserved_cells, next):
				continue
			var next_key := cell_key(next)
			if settled.has(next_key):
				continue
			var edge_cost := walk_ticks(board, current, next, move_rate_bp) \
				if board.has("movement_timing") else movement_cost(board, next)
			if edge_cost < 0 or int(chosen["cost"]) > 9223372036854775807 - edge_cost:
				continue
			var path := _copy_cells(chosen["path"])
			path.append(next.duplicate())
			var candidate := {"cell": next, "cost": int(chosen["cost"]) + edge_cost,
				"steps": int(chosen["steps"]) + 1, "path": path}
			if not candidates.has(next_key) or _candidate_better(candidate, candidates[next_key]):
				candidates[next_key] = candidate
	return {}


static func _candidate_better(left: Dictionary, right: Dictionary) -> bool:
	if int(left["cost"]) != int(right["cost"]):
		return int(left["cost"]) < int(right["cost"])
	if int(left["steps"]) != int(right["steps"]):
		return int(left["steps"]) < int(right["steps"])
	return _path_key(left["path"]) < _path_key(right["path"])


static func _path_key(path: Array) -> String:
	var parts: PackedStringArray = []
	for cell_value in path:
		var cell: Array = cell_value
		parts.append("%010d\u001f%010d" % [int(cell[0]), int(cell[1])])
	return "\u001e".join(parts)


static func _copy_cells(cells: Array) -> Array:
	var out: Array = []
	for cell_value in cells:
		out.append((cell_value as Array).duplicate())
	return out


static func _cell_taken(entries: Array, cell: Array) -> bool:
	var prefix := cell_key(cell) + "="
	for entry_value in entries:
		if String(entry_value).begins_with(prefix):
			return true
	return false


static func is_cardinal_neighbor(from_cell: Array, to_cell: Array) -> bool:
	if from_cell.size() != 2 or to_cell.size() != 2:
		return false
	var dx: int = absi(int(from_cell[0]) - int(to_cell[0]))
	var dy: int = absi(int(from_cell[1]) - int(to_cell[1]))
	return dx + dy == 1


static func sort_contenders(actor_ids: Array, actors: Dictionary) -> void:
	actor_ids.sort_custom(func(left: String, right: String) -> bool:
		var left_age: int = int(actors[left].get("move_wait_age", 0))
		var right_age: int = int(actors[right].get("move_wait_age", 0))
		if left_age != right_age:
			return left_age > right_age
		return left < right)
