class_name RtSpatialHitQuery
extends RefCounted
## Pure H0/H1 contact geometry. Closed boundaries, integer rational heights.
## Gameplay shots remain cardinal; each swept step supercovers both half-cells.

const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const TraversalGeometry = preload("res://labs/combat_rt_lab/runtime/rt_traversal_geometry.gd")
const HEIGHT_UNIT := 128
const MUZZLE_Z := 96
const BODY_LOW := 8
const BODY_HIGH := 112
const FIXED_UNIT := 128
const M3_BODY_HALF := TraversalGeometry.BODY_HALF


static func lightness_enabled(board: Dictionary) -> bool:
	var lightness: Variant = board.get("lightness", null)
	return typeof(lightness) == TYPE_DICTIONARY \
		and String(lightness.get("policy", "")) == "authored_link_v1"


static func actor_pose(state: Dictionary, actor_id: String) -> Dictionary:
	if not lightness_enabled(state.get("board", {})) or not state.get("actors", {}).has(actor_id):
		return {"ok": false}
	return TraversalGeometry.pose_at(state["board"], state["actors"][actor_id], int(state.get("spatial_tick", 0)))


static func actor_melee_contact(state: Dictionary, from_id: String, to_id: String,
		range_cells: int, step_contact: bool = false, facing: Array = []) -> bool:
	var source := actor_pose(state, from_id)
	var target := actor_pose(state, to_id)
	if not bool(source.get("ok", false)) or not bool(target.get("ok", false)) \
			or bool(source["airborne"]) or _disabled(state["actors"][from_id]) or _disabled(state["actors"][to_id]):
		return false
	var attacker: Dictionary = state["actors"][from_id]
	var defender: Dictionary = state["actors"][to_id]
	if not bool(target["airborne"]):
		return melee_contact(state["board"], [int(attacker["cell_x"]), int(attacker["cell_y"])],
			[int(defender["cell_x"]), int(defender["cell_y"])], range_cells, step_contact, facing)
	if range_cells < 1:
		return false
	var directions: Array = [facing] if not facing.is_empty() else [[0, -1], [1, 0], [0, 1], [-1, 0]]
	var low := maxi(int(source["z"]) + BODY_LOW, int(target["z"]) + BODY_LOW)
	var high := mini(int(source["z"]) + BODY_HIGH, int(target["z"]) + BODY_HIGH)
	if low > high:
		return false
	for direction: Array in directions:
		if direction.size() != 2 or absi(int(direction[0])) + absi(int(direction[1])) != 1:
			continue
		var start := [int(source["x_fp"]), int(source["y_fp"]), high]
		var finish := [start[0] + int(direction[0]) * range_cells * FIXED_UNIT,
			start[1] + int(direction[1]) * range_cells * FIXED_UNIT, high]
		var contact := _segment_box(start, finish,
			[int(target["x_fp"]) - M3_BODY_HALF, int(target["y_fp"]) - M3_BODY_HALF, int(target["z"]) + BODY_LOW],
			[int(target["x_fp"]) + M3_BODY_HALF, int(target["y_fp"]) + M3_BODY_HALF, int(target["z"]) + BODY_HIGH])
		if contact.is_empty():
			continue
		var obstruction := _fixed_obstruction(state["board"], start, finish)
		if obstruction.is_empty() or _fraction_less(contact, obstruction):
			return true
	return false


static func actor_aim_profile(state: Dictionary, from_id: String, to_id: String,
		range_cells: int) -> Dictionary:
	var source := actor_pose(state, from_id)
	var target := actor_pose(state, to_id)
	if not bool(source.get("ok", false)) or not bool(target.get("ok", false)) \
			or bool(source["airborne"]) or _disabled(state["actors"][from_id]) or _disabled(state["actors"][to_id]):
		return {"ok": false}
	var attacker: Dictionary = state["actors"][from_id]
	var dx := int(target["x_fp"]) - int(source["x_fp"])
	var dy := int(target["y_fp"]) - int(source["y_fp"])
	var face_x := int(attacker.get("facing_x", 0))
	var face_y := int(attacker.get("facing_y", 0))
	if not bool(target["airborne"]):
		if ((dx == 0) == (dy == 0)):
			return {"ok": false}
		face_x = signi(dx)
		face_y = signi(dy)
	if absi(face_x) + absi(face_y) != 1:
		return {"ok": false}
	var forward := dx * face_x + dy * face_y
	var lateral := dx * face_y - dy * face_x
	if forward < FIXED_UNIT or forward > range_cells * FIXED_UNIT or absi(lateral) > M3_BODY_HALF:
		return {"ok": false}
	return {"ok": true, "z0": int(source["z"]) + MUZZLE_Z,
		"aim_z": int(target["z"]) + MUZZLE_Z, "dz": int(target["z"]) - int(source["z"]),
		"aim_x_fp": int(target["x_fp"]), "aim_y_fp": int(target["y_fp"]),
		"aim_distance_fp": forward, "aim_distance": _ceil_fixed(forward), "dx": face_x, "dy": face_y}


static func actor_clear_shot(state: Dictionary, from_id: String, to_id: String,
		range_cells: int) -> bool:
	var aim := actor_aim_profile(state, from_id, to_id, range_cells)
	if not bool(aim.get("ok", false)):
		return false
	var source := actor_pose(state, from_id)
	var start := [int(source["x_fp"]), int(source["y_fp"]), int(aim["z0"])]
	var finish := [start[0] + int(aim["dx"]) * int(aim["aim_distance_fp"]),
		start[1] + int(aim["dy"]) * int(aim["aim_distance_fp"]), int(aim["aim_z"])]
	var contact := _fixed_contact(state, start, finish, from_id, false)
	return not contact.is_empty() and not bool(contact.get("blocked", false)) \
		and String(contact.get("target_id", "")) == to_id


## A new-policy shot advances visually and logically on every simulation tick.
## Cell-boundary fields remain sufficient to restore the subcell position.
static func projectile_motion(shot: Dictionary, tick: int) -> Dictionary:
	var period := int(shot.get("ticks_per_cell", 0))
	var distance := int(shot.get("aim_distance_fp", 0))
	if period < 1 or distance < FIXED_UNIT:
		return {"ok": false}
	var begin := int(shot["next_tick"]) - period
	var age_before := clampi(tick - 1 - begin, 0, period)
	var age_now := clampi(tick - begin, 0, period)
	return {"ok": true, "from_fp": _projectile_point(shot, age_before, period, distance),
		"to_fp": _projectile_point(shot, age_now, period, distance)}


static func projectile_contact(state: Dictionary, shot: Dictionary, swept_air: bool = true) -> Dictionary:
	var motion := projectile_motion(shot, int(state.get("spatial_tick", 0)))
	if not bool(motion.get("ok", false)):
		return {"ok": false}
	var contact := _fixed_contact(state, motion["from_fp"], motion["to_fp"], String(shot["owner_id"]), swept_air)
	var result := {"ok": true, "blocked": false, "target_id": "", "reason": "", "num": 1, "den": 1}
	result.merge(contact, true)
	result["point_fp"] = _point_on_segment(motion["from_fp"], motion["to_fp"], int(result["num"]), int(result["den"]))
	return result


static func _fixed_contact(state: Dictionary, start: Array, finish: Array,
		owner_id: String, swept_air: bool) -> Dictionary:
	var best := _fixed_obstruction(state["board"], start, finish)
	var actors: Dictionary = state["actors"]
	var ids: Array = actors.keys()
	ids.sort()
	var owner_side := String(actors.get(owner_id, {}).get("side", ""))
	for id_value: Variant in ids:
		var id := String(id_value)
		var actor: Dictionary = actors[id]
		if id == owner_id or String(actor.get("side", "")) == owner_side or _disabled(actor):
			continue
		var pose := actor_pose(state, id)
		if not bool(pose.get("ok", false)):
			continue
		var prior := pose
		var tick := int(state.get("spatial_tick", 0))
		if swept_air and (bool(pose["airborne"]) or (String(actor.get("lightness_phase", "")) == "recovery" \
				and tick == int(actor.get("lightness_landing_tick", -1)))):
			prior = TraversalGeometry.pose_at(state["board"], actor, maxi(0, tick - 1))
			if not bool(prior.get("ok", false)):
				continue
		var relative_start := [int(start[0]) - int(prior["x_fp"]), int(start[1]) - int(prior["y_fp"]), int(start[2]) - int(prior["z"])]
		var relative_finish := [int(finish[0]) - int(pose["x_fp"]), int(finish[1]) - int(pose["y_fp"]), int(finish[2]) - int(pose["z"])]
		var body := _segment_box(relative_start, relative_finish,
			[-M3_BODY_HALF, -M3_BODY_HALF, BODY_LOW], [M3_BODY_HALF, M3_BODY_HALF, BODY_HIGH])
		if body.is_empty():
			continue
		body.merge({"blocked": false, "target_id": id, "reason": "body"})
		best = _motion_earlier(best, body)
	return best


static func _fixed_obstruction(board: Dictionary, start: Array, finish: Array) -> Dictionary:
	var best: Dictionary = {}
	var min_x := _floor_div(mini(int(start[0]), int(finish[0])) - 64, FIXED_UNIT)
	var max_x := _floor_div(maxi(int(start[0]), int(finish[0])) + 64, FIXED_UNIT)
	var min_y := _floor_div(mini(int(start[1]), int(finish[1])) - 64, FIXED_UNIT)
	var max_y := _floor_div(maxi(int(start[1]), int(finish[1])) + 64, FIXED_UNIT)
	for y: int in range(min_y, max_y + 1):
		for x: int in range(min_x, max_x + 1):
			var cell := [x, y]
			var outside := not _in_bounds(board, cell)
			var solid := not outside and String(board["terrain"][y]).substr(x, 1) == "#"
			var top := 1000000 if outside else (int(board["elevation"]["blocker_top_rows"][y][x]) if solid \
				else int(board["elevation"]["height_rows"][y][x]) * HEIGHT_UNIT)
			var box := _segment_box(start, finish, [x * FIXED_UNIT - 64, y * FIXED_UNIT - 64, -1000000],
				[x * FIXED_UNIT + 64, y * FIXED_UNIT + 64, top])
			if not box.is_empty():
				box.merge({"blocked": true, "reason": "out_of_bounds" if outside else ("wall" if solid else "platform"), "cell": cell})
				best = _motion_earlier(best, box)
	return best


static func _segment_box(start: Array, finish: Array, low: Array, high: Array) -> Dictionary:
	var entry := {"num": 0, "den": 1}
	var leave := {"num": 1, "den": 1}
	for axis: int in range(3):
		var delta := int(finish[axis]) - int(start[axis])
		if delta == 0:
			if int(start[axis]) < int(low[axis]) or int(start[axis]) > int(high[axis]):
				return {}
			continue
		var near := int(low[axis]) - int(start[axis]) if delta > 0 else int(start[axis]) - int(high[axis])
		var far := int(high[axis]) - int(start[axis]) if delta > 0 else int(start[axis]) - int(low[axis])
		var divisor := absi(delta)
		var near_fraction := {"num": near, "den": divisor}
		var far_fraction := {"num": far, "den": divisor}
		if _fraction_less(entry, near_fraction): entry = near_fraction
		if _fraction_less(far_fraction, leave): leave = far_fraction
		if _fraction_less(leave, entry): return {}
	return entry


static func _motion_earlier(before: Dictionary, candidate: Dictionary) -> Dictionary:
	if before.is_empty() or _fraction_less(candidate, before):
		return candidate
	if not _fraction_less(before, candidate):
		if bool(candidate.get("blocked", false)) and not bool(before.get("blocked", false)):
			return candidate
		if not bool(candidate.get("blocked", false)) and not bool(before.get("blocked", false)) \
				and String(candidate.get("target_id", "")) < String(before.get("target_id", "")):
			return candidate
	return before


static func _fraction_less(left: Dictionary, right: Dictionary) -> bool:
	return int(left["num"]) * int(right["den"]) < int(right["num"]) * int(left["den"])


static func _projectile_point(shot: Dictionary, age: int, period: int, distance: int) -> Array:
	var offset := _floor_div(FIXED_UNIT * age, period)
	var total_age := int(shot["travelled"]) * period + age
	var z_numerator := int(shot["z0"]) * distance * period + int(shot["dz"]) * FIXED_UNIT * total_age
	return [int(shot["x"]) * FIXED_UNIT + int(shot["dx"]) * offset,
		int(shot["y"]) * FIXED_UNIT + int(shot["dy"]) * offset, _floor_div(z_numerator, distance * period)]


static func _point_on_segment(start: Array, finish: Array, numerator: int, denominator: int) -> Array:
	var result: Array = []
	for axis: int in range(3):
		result.append(int(start[axis]) + _floor_div((int(finish[axis]) - int(start[axis])) * numerator, denominator))
	return result


static func _floor_div(numerator: int, denominator: int) -> int:
	@warning_ignore("integer_division")
	var value: int = numerator / denominator
	return value - 1 if numerator < 0 and numerator % denominator != 0 else value


static func _ceil_fixed(value: int) -> int:
	return _floor_div(value + FIXED_UNIT - 1, FIXED_UNIT)


static func _disabled(actor: Dictionary) -> bool:
	return bool(actor.get("is_downed", false)) or bool(actor.get("is_escaped", false)) \
		or bool(actor.get("lightness_pending_downed", false))


static func is_enabled(board: Dictionary) -> bool:
	var elevation: Variant = board.get("elevation", null)
	return typeof(elevation) == TYPE_DICTIONARY \
		and String(elevation.get("policy", "")) == "h0_h1_stairs_v1"


static func height_z(board: Dictionary, cell: Array) -> int:
	var height: int = Grid.height_at(board, cell)
	return height * HEIGHT_UNIT if height >= 0 else -1


static func melee_contact(board: Dictionary, from_cell: Array, to_cell: Array,
		range_cells: int, step_contact: bool = false, facing: Array = []) -> bool:
	if not is_enabled(board) or not Grid.is_walkable(board, from_cell) \
			or not Grid.is_walkable(board, to_cell):
		return false
	var dx := int(to_cell[0]) - int(from_cell[0])
	var dy := int(to_cell[1]) - int(from_cell[1])
	var distance := absi(dx) + absi(dy)
	if distance < 1 or distance > range_cells or ((dx == 0) == (dy == 0)):
		return false
	if not facing.is_empty() and (facing.size() != 2 \
			or dx * int(facing[0]) + dy * int(facing[1]) <= 0):
		return false
	var from_height: int = Grid.height_at(board, from_cell)
	var to_height: int = Grid.height_at(board, to_cell)
	if from_height != to_height:
		return step_contact and distance == 1 and absi(from_height - to_height) == 1 \
			and Grid.can_walk_edge(board, from_cell, to_cell)
	for step in range(1, distance + 1):
		var cell := [int(from_cell[0]) + signi(dx) * step, int(from_cell[1]) + signi(dy) * step]
		if Grid.height_at(board, cell) != from_height:
			return false
	return true


static func aim_profile(board: Dictionary, from_cell: Array, to_cell: Array) -> Dictionary:
	var from_z := height_z(board, from_cell)
	var to_z := height_z(board, to_cell)
	if not is_enabled(board) or from_z < 0 or to_z < 0:
		return {"ok": false}
	var dx := int(to_cell[0]) - int(from_cell[0])
	var dy := int(to_cell[1]) - int(from_cell[1])
	var distance := absi(dx) + absi(dy)
	if distance < 1 or distance > 4096 or ((dx == 0) == (dy == 0)):
		return {"ok": false}
	return {"ok": true, "z0": from_z + MUZZLE_Z, "dz": to_z - from_z,
		"aim_distance": distance, "dx": signi(dx), "dy": signi(dy)}


static func projectile_step(board: Dictionary, shot: Dictionary, occupancy: Array,
		actors: Dictionary) -> Dictionary:
	if not is_enabled(board):
		return {"ok": false}
	var cell := [int(shot["x"]), int(shot["y"])]
	var next_cell := [cell[0] + int(shot["dx"]), cell[1] + int(shot["dy"])]
	var denominator := int(shot["aim_distance"])
	if denominator < 1 or absi(int(shot["dx"])) + absi(int(shot["dy"])) != 1:
		return {"ok": false}
	var z_num := int(shot["z0"]) * denominator + int(shot["dz"]) * int(shot["travelled"])
	var best: Dictionary = {}
	for half: int in [0, 1]:
		var touched: Array = cell if half == 0 else next_cell
		if not _in_bounds(board, touched):
			best = _earlier(best, {"num": half, "den": 2, "blocked": true,
				"reason": "out_of_bounds", "cell": touched})
			continue
		var x := int(touched[0])
		var y := int(touched[1])
		var elevation: Dictionary = board["elevation"]
		var solid := String(board["terrain"][y]).substr(x, 1) == "#"
		var top := int(elevation["blocker_top_rows"][y][x]) if solid \
			else int(elevation["height_rows"][y][x]) * HEIGHT_UNIT
		var obstruction := _vertical_entry(z_num, int(shot["dz"]), denominator,
			-1000000, top, half, half + 1)
		if not obstruction.is_empty():
			obstruction.merge({"blocked": true, "reason": "wall" if solid else "platform",
				"cell": touched})
			best = _earlier(best, obstruction)
		var occupant: String = Grid.occupant_at(occupancy, touched)
		if occupant.is_empty() or occupant == String(shot.get("owner_id", "")) \
				or not actors.has(occupant):
			continue
		var target: Dictionary = actors[occupant]
		if String(target.get("side", "")) == String(shot["owner_side"]) \
				or bool(target.get("is_downed", false)) or bool(target.get("is_escaped", false)):
			continue
		var foot := int(elevation["height_rows"][y][x]) * HEIGHT_UNIT
		var body := _vertical_entry(z_num, int(shot["dz"]), denominator,
			foot + BODY_LOW, foot + BODY_HIGH, half, half + 1)
		if not body.is_empty():
			body.merge({"blocked": false, "target_id": occupant, "reason": "body", "cell": touched})
			best = _earlier(best, body)
	var result := {"ok": true, "blocked": false, "target_id": "", "reason": "",
		"next_cell": next_cell}
	result.merge(best, true)
	return result


static func clear_shot(board: Dictionary, from_cell: Array, to_cell: Array,
		owner_side: String, occupancy: Array, actors: Dictionary) -> bool:
	var aim := aim_profile(board, from_cell, to_cell)
	if not bool(aim.get("ok", false)):
		return false
	var shot := aim.duplicate()
	shot.merge({"x": int(from_cell[0]), "y": int(from_cell[1]), "owner_side": owner_side,
		"owner_id": Grid.occupant_at(occupancy, from_cell), "travelled": 0})
	for _step in int(aim["aim_distance"]):
		var contact := projectile_step(board, shot, occupancy, actors)
		if not bool(contact.get("ok", false)) or bool(contact.get("blocked", false)):
			return false
		if not String(contact.get("target_id", "")).is_empty():
			return contact["cell"] == to_cell
		shot["x"] = contact["next_cell"][0]
		shot["y"] = contact["next_cell"][1]
		shot["travelled"] = int(shot["travelled"]) + 1
	return true


static func _in_bounds(board: Dictionary, cell: Array) -> bool:
	return int(cell[0]) >= 0 and int(cell[1]) >= 0 \
		and int(cell[0]) < int(board.get("width", 0)) and int(cell[1]) < int(board.get("height", 0))


# A step spans t=0..1. Half-cell intervals are CLOSED, including the seam.
# Solve entry without rounding z or t, so wall/body boundary ties always agree.
static func _vertical_entry(z_num: int, dz: int, denominator: int, low: int, high: int,
		half_start: int, half_end: int) -> Dictionary:
	var start_z_num := z_num * 2 + dz * half_start
	if start_z_num >= low * denominator * 2 and start_z_num <= high * denominator * 2:
		return {"num": half_start, "den": 2}
	if dz == 0:
		return {}
	var numerator := (low if dz > 0 else high) * denominator - z_num
	var divisor := dz
	if divisor < 0:
		numerator = -numerator
		divisor = -divisor
	if numerator * 2 < half_start * divisor or numerator * 2 > half_end * divisor:
		return {}
	return {"num": numerator, "den": divisor}


static func _earlier(before: Dictionary, candidate: Dictionary) -> Dictionary:
	if before.is_empty():
		return candidate
	var left := int(candidate["num"]) * int(before["den"])
	var right := int(before["num"]) * int(candidate["den"])
	if left < right or (left == right and bool(candidate.get("blocked", false)) \
			and not bool(before.get("blocked", false))):
		return candidate
	return before
