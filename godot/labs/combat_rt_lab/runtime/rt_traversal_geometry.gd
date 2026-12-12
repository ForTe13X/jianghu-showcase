class_name RtTraversalGeometry
extends RefCounted
## Integer spatial authority for the opt-in authored lightness link.
## No deck, action, hit, clock, SceneTree, or random dependencies.

const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const SUBUNITS := 128
const BODY_HALF := 48
const BODY_BOTTOM := 8
const BODY_TOP := 112
const MAX_AIR_TICKS := 600


static func pose_at(board: Dictionary, actor: Dictionary, tick: int) -> Dictionary:
	var phase := String(actor.get("lightness_phase", "idle"))
	if phase == "idle":
		var cell := [int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1))]
		var height := Grid.height_at(board, cell)
		if height < 0:
			return {"ok": false}
		return {"ok": true, "airborne": false, "x_fp": int(cell[0]) * SUBUNITS,
			"y_fp": int(cell[1]) * SUBUNITS, "z": height * SUBUNITS, "phase": "idle"}
	var from_cell := [int(actor.get("lightness_from_x", -1)), int(actor.get("lightness_from_y", -1))]
	var to_cell := [int(actor.get("lightness_to_x", -1)), int(actor.get("lightness_to_y", -1))]
	var from_height := Grid.height_at(board, from_cell)
	var to_height := Grid.height_at(board, to_cell)
	var takeoff := int(actor.get("lightness_takeoff_tick", -1))
	var landing := int(actor.get("lightness_landing_tick", -1))
	var duration := landing - takeoff
	if from_height < 0 or to_height < 0 or takeoff < 0 or duration < 1 or duration > MAX_AIR_TICKS:
		return {"ok": false}
	var k := clampi(tick - takeoff, 0, duration)
	var inverse := duration - k
	var x := _divide(SUBUNITS * (int(from_cell[0]) * inverse + int(to_cell[0]) * k), duration)
	var y := _divide(SUBUNITS * (int(from_cell[1]) * inverse + int(to_cell[1]) * k), duration)
	var from_z := int(actor.get("lightness_from_z", from_height * SUBUNITS))
	var to_z := int(actor.get("lightness_to_z", to_height * SUBUNITS))
	var z := _divide((from_z * inverse + to_z * k) * duration
		+ 4 * int(actor.get("lightness_arc_z", 0)) * k * inverse, duration * duration)
	var sampled_phase := "startup" if tick < takeoff else ("air" if tick < landing else "recovery")
	return {"ok": true, "airborne": sampled_phase == "air", "x_fp": x, "y_fp": y,
		"z": z, "phase": sampled_phase}


static func validate_link(board: Dictionary, link: Dictionary, air_ticks: int) -> Dictionary:
	if air_ticks < 1 or air_ticks > MAX_AIR_TICKS:
		return _invalid("lightness air duration must be 1..600 ticks")
	var from_cell: Array = link.get("from", [])
	var to_cell: Array = link.get("to", [])
	if not Grid.is_walkable(board, from_cell) or not Grid.is_walkable(board, to_cell):
		return _invalid("lightness endpoints must be standing cells")
	var actor := {"lightness_phase": "air", "lightness_from_x": int(from_cell[0]),
		"lightness_from_y": int(from_cell[1]), "lightness_to_x": int(to_cell[0]),
		"lightness_to_y": int(to_cell[1]), "lightness_takeoff_tick": 0,
		"lightness_landing_tick": air_ticks, "lightness_arc_z": int(link.get("arc_z", -1))}
	var ceiling := int(link.get("ceiling_z", -1))
	var previous := pose_at(board, actor, 0)
	for k in range(air_ticks + 1):
		var current := pose_at(board, actor, k)
		if not bool(current.get("ok", false)) or int(current["z"]) + BODY_TOP >= ceiling:
			return _invalid("lightness body touches its authored ceiling")
		if _solid_contact(board, previous, current):
			return _invalid("lightness swept body intersects solid terrain")
		previous = current
	return {"ok": true, "diagnostic": ""}


static func _solid_contact(board: Dictionary, from_pose: Dictionary, to_pose: Dictionary) -> bool:
	var elevation: Dictionary = board.get("elevation", {})
	var heights: Array = elevation.get("height_rows", [])
	var tops: Array = elevation.get("blocker_top_rows", [])
	if heights.size() != int(board.get("height", -1)) or tops.size() != heights.size():
		return true
	var a := [int(from_pose["x_fp"]), int(from_pose["y_fp"]), int(from_pose["z"])]
	var b := [int(to_pose["x_fp"]), int(to_pose["y_fp"]), int(to_pose["z"])]
	for y in int(board["height"]):
		for x in int(board["width"]):
			var top := maxi(int(heights[y][x]) * SUBUNITS, int(tops[y][x]))
			if top <= 0:
				continue
			var lower := [x * SUBUNITS - 64 - BODY_HALF, y * SUBUNITS - 64 - BODY_HALF, -1000000]
			var upper := [x * SUBUNITS + 64 + BODY_HALF, y * SUBUNITS + 64 + BODY_HALF, top - BODY_BOTTOM]
			if segment_box_contact(a, b, lower, upper):
				return true
	return false


## Closed swept point versus box; clearance callers expand the solid by body extent.
static func segment_box_contact(a: Array, b: Array, lower: Array, upper: Array) -> bool:
	var enter := [0, 1]
	var leave := [1, 1]
	for axis in 3:
		var start := int(a[axis])
		var delta := int(b[axis]) - start
		if delta == 0:
			if start < int(lower[axis]) or start > int(upper[axis]):
				return false
			continue
		var first := [int(lower[axis]) - start, delta]
		var last := [int(upper[axis]) - start, delta]
		if delta < 0:
			first = [start - int(upper[axis]), -delta]
			last = [start - int(lower[axis]), -delta]
		if _compare(first, enter) > 0:
			enter = first
		if _compare(last, leave) < 0:
			leave = last
		if _compare(enter, leave) > 0:
			return false
	return true


static func _compare(left: Array, right: Array) -> int:
	var difference := int(left[0]) * int(right[1]) - int(right[0]) * int(left[1])
	return -1 if difference < 0 else (1 if difference > 0 else 0)


static func _divide(numerator: int, denominator: int) -> int:
	@warning_ignore("integer_division")
	return numerator / denominator


static func _invalid(reason: String) -> Dictionary:
	return {"ok": false, "diagnostic": reason}
