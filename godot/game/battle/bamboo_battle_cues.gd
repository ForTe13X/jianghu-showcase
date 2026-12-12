extends RefCounted
## Read-only flat Bamboo ink. Accepted state is the source; cues never authorize
## a hit, counter, movement, cost or future target. No render clock or RNG.

const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const ProjectileRecord = preload("res://labs/combat_rt_lab/runtime/rt_projectile_record.gd")
const CARDINALS := [Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT]


static func melee_cells(state: Dictionary, actor_id: String) -> Array[Vector2i]:
	var cells: Array[Vector2i] = []
	var actor := _live_actor(state, actor_id)
	if not _committed(actor, ["windup", "active"]): return cells
	var board: Dictionary = state.get("board", {})
	var source := _cell(actor)
	if not Grid.is_walkable(board, [source.x, source.y]): return cells
	if actor.get("action_shape", "") == "adjacent_all":
		# Flat kernel AoE is exactly Manhattan distance1, not action_range rings.
		for direction: Vector2i in CARDINALS:
			var cell := source + direction
			if Grid.is_walkable(board, [cell.x, cell.y]): cells.append(cell)
	elif actor.get("action_shape", "") == "single_adjacent":
		var target: Dictionary = state.get("actors", {}).get(actor.get("action_target_id", ""), {})
		if target.is_empty() or target.get("side", "") == actor.get("side", "") \
				or target.get("is_downed", false) or target.get("is_escaped", false): return cells
		var cell := _cell(target)
		var delta := cell - source
		var facing := _facing(actor)
		var distance := absi(delta.x) + absi(delta.y)
		if _cardinal(facing) and distance > 0 and distance <= int(actor.get("action_range", 0)) \
				and delta.x * facing.x + delta.y * facing.y > 0 and (delta.x == 0 or delta.y == 0) \
				and Grid.is_walkable(board, [cell.x, cell.y]):
			# No intermediate-wall LOS is invented for the existing flat melee rule.
			cells.append(cell)
	return cells


static func windup_segments(state: Dictionary, actor_id: String) -> Array[Dictionary]:
	var segments: Array[Dictionary] = []
	var actor := _live_actor(state, actor_id)
	if not _committed(actor, ["windup"]) or actor.get("action_shape", "") != "line_projectile": return segments
	var facing := _facing(actor)
	var board: Dictionary = state.get("board", {})
	var cell := _cell(actor)
	if not _cardinal(facing) or not Grid.is_walkable(board, [cell.x, cell.y]): return segments
	for _step: int in range(int(actor.get("action_range", 0))):
		var next := cell + facing
		var blocked := not Grid.is_walkable(board, [next.x, next.y])
		var occupant := Grid.occupant_at(state.get("occupancy", []), [next.x, next.y])
		var target: Dictionary = state.get("actors", {}).get(occupant, {})
		# Kernel consumes a shot on opposing occupancy even if later hit filtering
		# rejects a downed target. Allies do not stop this flat projectile.
		var contact: bool = not target.is_empty() and target.get("side", "") != actor.get("side", "")
		segments.append({"from": Vector2(cell), "to": Vector2(cell).lerp(Vector2(next), 0.5) if blocked else Vector2(next),
			"blocked": blocked, "target_id": occupant if contact and not blocked else ""})
		if blocked or contact: break
		cell = next
	return segments


static func projectiles(state: Dictionary) -> Array[Dictionary]:
	var result: Array[Dictionary] = []
	if typeof(state.get("combat_tick")) != TYPE_INT or int(state["combat_tick"]) < 0: return result
	var board: Dictionary = state.get("board", {})
	var ledger: Variant = state.get("projectiles", [])
	if not ledger is Array: return result
	for encoded: Variant in ledger:
		if not encoded is String: continue
		var decoded := ProjectileRecord.decode(encoded, false)
		if decoded.is_empty(): continue
		var fields: PackedStringArray = decoded["fields"]
		var valid := true
		for index: int in [3, 4, 5, 6, 7, 8, 10]:
			if not fields[index].is_valid_int() or str(int(fields[index])) != fields[index]: valid = false; break
		if not valid or fields[0].is_empty() or fields[1].is_empty() or fields[2] not in ["player", "enemy"]: continue
		var cell := Vector2i(int(fields[3]), int(fields[4]))
		var direction := Vector2i(int(fields[5]), int(fields[6]))
		var period := int(fields[10])
		if not _cardinal(direction) or period < 1 or int(fields[7]) < 0 or int(fields[8]) < 1 \
				or not Grid.is_walkable(board, [cell.x, cell.y]): continue
		var progress := clampf(1.0 - float(int(fields[7]) - int(state["combat_tick"])) / period, 0.0, 1.0)
		var next := cell + direction
		var blocked := not Grid.is_walkable(board, [next.x, next.y])
		if blocked: progress = minf(progress, 0.5)
		result.append({"projectile_id": fields[0], "owner_id": fields[1], "side": fields[2],
			"cell": Vector2(cell) + Vector2(direction) * progress, "direction": direction, "progress": progress, "blocked": blocked})
	# Actual ledger, including terminal drain: interruption/downing of the owner
	# cannot erase a released shot. A drained terminal naturally has an empty list.
	return result


static func phase(state: Dictionary, actor_id: String) -> Dictionary:
	var result := {"visible": false, "phase": "", "text": "", "progress": 0.0,
		"has_progress": false, "counter_window": false}
	var actor := _live_actor(state, actor_id)
	var current := String(actor.get("action_phase", "idle"))
	if actor.is_empty() or current not in ["windup", "active", "recovery", "hard_cc"]: return result
	if current == "hard_cc":
		if int(state.get("combat_tick", -1)) >= int(actor.get("hard_cc_until_tick", 0)): return result
		result.merge({"visible": true, "phase": current, "text": "受制"}, true)
		return result
	if not _committed(actor, [current]) or typeof(state.get("combat_tick")) != TYPE_INT: return result
	var tick := int(state["combat_tick"])
	var start := int(actor.get("action_start_tick", -1))
	if tick < 0 or start < 0 or tick < start: return result
	var windup := int(actor.get("action_windup_ticks", 0))
	var active := int(actor.get("action_active_ticks", 0))
	var recovery := int(actor.get("action_recovery_ticks", 0))
	var begin := start if current == "windup" else start + windup if current == "active" else start + windup + active
	var duration := windup if current == "windup" else active if current == "active" else recovery
	if duration < 1: return result
	var counter := current == "windup" and bool(actor.get("action_can_counter", false)) \
		and int(actor.get("action_counter_window_start", -1)) >= 0 \
		and int(actor.get("action_counter_window_end", -1)) > int(actor.get("action_counter_window_start", -1)) \
		and tick >= start + int(actor.get("action_counter_window_start", -1)) \
		and tick < start + int(actor.get("action_counter_window_end", -1))
	result.merge({"visible": true, "phase": current, "text": "破招窗" if counter else "起手" if current == "windup" else "出招" if current == "active" else "收势",
		"progress": clampf(float(tick - begin) / duration, 0.0, 1.0), "has_progress": true, "counter_window": counter}, true)
	return result


static func _live_actor(state: Dictionary, actor_id: String) -> Dictionary:
	if typeof(state.get("combat_tick")) != TYPE_INT or int(state["combat_tick"]) < 0: return {}
	if state.get("phase", "") != "action" or not String(state.get("terminal_result", "")).is_empty(): return {}
	var actor: Dictionary = state.get("actors", {}).get(actor_id, {})
	if actor.get("is_downed", false) or actor.get("is_escaped", false): return {}
	return actor


static func _committed(actor: Dictionary, phases: Array) -> bool:
	return not actor.is_empty() and actor.get("action_phase", "idle") in phases and not String(actor.get("action_id", "")).is_empty()


static func _cell(actor: Dictionary) -> Vector2i:
	return Vector2i(int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1)))


static func _facing(actor: Dictionary) -> Vector2i:
	return Vector2i(int(actor.get("action_facing_x", 0)), int(actor.get("action_facing_y", 0)))


static func _cardinal(direction: Vector2i) -> bool:
	return absi(direction.x) + absi(direction.y) == 1
