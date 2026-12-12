class_name SkeletonLocalActorMotion
extends RefCounted
## Local presentation only. Feed collision-accepted displacement, never the
## requested input or elapsed clock. No scene, world, save or random dependency.

const CELL_SIZE := Vector2(48.0, 48.0)
const FEET_PIVOT := Vector2(24.0, 45.0)
const WALK_POSE_DISTANCE := 16.0
const RUN_POSE_DISTANCE := 8.0
const RUN_FRAME_COUNT := 6

var _facing_row := 0
var _moving := false
var _running := false
var _stride_distance := 0.0
var _run_art_available := false


func set_run_art_available(available: bool) -> void:
	# The caller admits the concrete six-frame atlas; this object owns poses,
	# never resource loading or source/provenance acceptance.
	_run_art_available = available
	_stride_distance = fposmod(_stride_distance, _cycle_distance())


func uses_run_art() -> bool:
	return _moving and _running and _run_art_available


func accept_displacement(displacement: Vector2, running := false) -> void:
	if not displacement.is_finite() or displacement.is_zero_approx():
		stop()
		return
	if absf(displacement.x) > absf(displacement.y):
		_facing_row = 2 if displacement.x > 0.0 else 1
	else:
		_facing_row = 0 if displacement.y > 0.0 else 3
	_moving = true
	_running = running
	_stride_distance = fposmod(_stride_distance + displacement.length(), _cycle_distance())


func stop() -> void:
	# Idle retains the last accepted cardinal direction. A wall cannot accumulate
	# stride and then jump ahead when movement becomes possible again.
	_moving = false
	_running = false
	_stride_distance = 0.0


## Adopt an admitted source direction while idle; animation remains local.
func face_cardinal(direction: String) -> bool:
	var rows := {"south": 0, "west": 1, "east": 2, "north": 3}
	if not rows.has(direction): return false
	_facing_row = rows[direction]
	return true


func frame_region() -> Rect2:
	var column := 0
	if uses_run_art():
		column = int(_stride_distance / RUN_POSE_DISTANCE)
	elif _moving:
		column = 1 + int(_stride_distance / WALK_POSE_DISTANCE)
	return Rect2(Vector2(column, _facing_row) * CELL_SIZE, CELL_SIZE)


func _cycle_distance() -> float:
	return RUN_POSE_DISTANCE * RUN_FRAME_COUNT if uses_run_art() else WALK_POSE_DISTANCE * 2.0


func snapshot() -> Dictionary:
	var column := int(frame_region().position.x / CELL_SIZE.x)
	var frame_kind := "idle"
	if _moving:
		frame_kind = ("run_%d" if uses_run_art() else "walk_%d") % column
	return {
		"facing_row": _facing_row,
		"moving": _moving,
		"locomotion": "idle" if not _moving else ("run" if _running else "walk"),
		"frame": column,
		"frame_kind": frame_kind,
		"stride_distance": _stride_distance,
		"run_art_available": _run_art_available,
	}
