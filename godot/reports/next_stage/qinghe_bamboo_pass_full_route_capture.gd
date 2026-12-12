extends Node
## Evidence-only in-game route walk for the current Bamboo Pass runtime preview.
## It drives local presentation movement, reads the live viewport, and writes no world state.

const FPS := 30.0
const MAX_CAPTURE_FRAMES := 3600
const WALK_STEP_PIXELS := 2.0
const OUTPUT_REPORT := "res://reports/next_stage/qinghe_bamboo_pass_full_route_live_20261007.json"
const OUTPUT_FRAMES := "res://reports/next_stage/qinghe_bamboo_pass_full_route_frames_20261007"
const CAPTURED_SOURCE_SCENE := "res://reports/next_stage/qinghe_bamboo_pass_runtime_preview.tscn"

var _screen: Node
var _output_dir := ""
var _recording := false
var _capture_elapsed := 0.0
var _capture_count := 0
var _capture_started_msec := 0
var _errors: Array[String] = []
var _route_results: Array[Dictionary] = []
var _route_screenshot_count := 0


func _ready() -> void:
	set_process(false)
	call_deferred("_run")


func _process(delta: float) -> void:
	if not _recording:
		return
	_capture_elapsed += delta
	var interval := 1.0 / FPS
	while _capture_elapsed >= interval and _capture_count < MAX_CAPTURE_FRAMES:
		_capture_elapsed -= interval
		_capture_frame()


func _run() -> void:
	_screen = get_tree().current_scene.get_node_or_null("EncounterTileScreen")
	if _screen == null:
		_finish_with_error("runtime preview has no EncounterTileScreen")
		return
	_output_dir = ProjectSettings.globalize_path(OUTPUT_FRAMES)
	var mkdir_error := DirAccess.make_dir_recursive_absolute(_output_dir)
	if mkdir_error != OK and mkdir_error != ERR_ALREADY_EXISTS:
		_finish_with_error("could not create capture directory: %s" % error_string(mkdir_error))
		return
	await get_tree().process_frame
	await get_tree().process_frame
	_capture_started_msec = Time.get_ticks_msec()
	_recording = true
	set_process(true)
	_save_route_screenshot("00_spawn")

	var profile: Dictionary = SkeletonEncounterTileScreen.BIOME_PROFILES["bamboo_pass"]
	var route_paths: Array = profile["route_paths"]
	var routes: Array[Dictionary] = [
		{"name": "north_exit", "points": [Vector2(992, 560), Vector2(992, 444),
			Vector2(992, 320), Vector2(992, 192), Vector2(992, 64)]},
		{"name": "north_spine_return", "points": [Vector2(992, 192), Vector2(992, 320)]},
		{"name": "northwest_loop", "points": (route_paths[1] as Dictionary)["points"]},
		{"name": "eastern_loop", "points": (route_paths[2] as Dictionary)["points"]},
		{"name": "south_spine", "points": [Vector2(944, 620), Vector2(944, 740), Vector2(992, 784)]},
		{"name": "wetland_loop", "points": (route_paths[3] as Dictionary)["points"]},
		{"name": "eastern_return_loop", "points": (route_paths[4] as Dictionary)["points"]},
		{"name": "south_exit", "points": [Vector2(992, 960), Vector2(992, 1080)]},
		{"name": "full_spine_return", "points": [Vector2(992, 960), Vector2(992, 784),
			Vector2(944, 740), Vector2(944, 620), Vector2(944, 560), Vector2(920, 560),
			Vector2(920, 444), Vector2(950, 384), Vector2(992, 320), Vector2(992, 192),
			Vector2(992, 64)]},
	]
	var route_index := 0
	for route in routes:
		var before_route: Vector2 = _screen.call("player_position")
		var points: Array = route["points"]
		var reached := 0
		var max_markers := 0
		for point_index in points.size():
			var target: Vector2 = points[point_index]
			if not await _walk_to(target):
				_errors.append("%s stopped before waypoint %d at %s" % [route["name"], point_index, str(target)])
				break
			reached += 1
			max_markers = maxi(max_markers, _visible_marker_count())
		if reached == points.size():
			await get_tree().process_frame
			var screenshot_name := "%02d_%s" % [route_index + 1, String(route["name"])]
			var screenshot_path: String = await _save_route_screenshot(screenshot_name)
			_route_results.append({
				"route": String(route["name"]),
				"waypoints_reached": reached,
				"waypoints_expected": points.size(),
				"start_position": [before_route.x, before_route.y],
				"end_position": _position_array(),
				"max_visible_action_markers": max_markers,
				"screenshot": screenshot_path,
			})
		else:
			_route_results.append({
				"route": String(route["name"]),
				"waypoints_reached": reached,
				"waypoints_expected": points.size(),
				"max_visible_action_markers": max_markers,
			})
		route_index += 1
		if not _errors.is_empty():
			break

	_recording = false
	set_process(false)
	var elapsed_msec := Time.get_ticks_msec() - _capture_started_msec
	var viewport_size: Vector2i = get_viewport().get_texture().get_size()
	var report := {
		"ok": _errors.is_empty() and _route_results.size() == routes.size()
			and _capture_count > 0 and _route_screenshot_count == routes.size() + 1,
		"evidence_type": "godot_live_bamboo_pass_full_route_walkthrough",
		"date": "2026-10-07",
		"source_scene": CAPTURED_SOURCE_SCENE,
		"capture_method": "running Godot viewport texture sampled to JPEG frames; no desktop capture",
		"input_route": "scripted local try_move steps along every authored Bamboo Pass loop and both exits",
		"frame_size": [viewport_size.x, viewport_size.y],
		"sample_frame_rate": FPS,
		"captured_frames": _capture_count,
		"capture_elapsed_seconds": snappedf(float(elapsed_msec) / 1000.0, 0.01),
		"capture_directory": OUTPUT_FRAMES,
		"route_screenshot_count": _route_screenshot_count,
		"routes": _route_results,
		"errors": _errors,
		"limitations": [
			"The in-game route is scripted; this is not an independent human navigation test.",
			"Marker density counts visible action buttons at route waypoints; it is not a sightline or all-camera-position review.",
			"The preview's authored point blockers remain the movement authority; no collision layer or world-state mutation is tested here.",
		],
	}
	var report_path := ProjectSettings.globalize_path(OUTPUT_REPORT)
	var report_file := FileAccess.open(report_path, FileAccess.WRITE)
	if report_file == null:
		_errors.append("could not write %s" % OUTPUT_REPORT)
	else:
		report_file.store_string(JSON.stringify(report, "\t") + "\n")
		report_file.close()
	print("BAMBOO_PASS_LIVE_ROUTE_CAPTURE ", JSON.stringify(report))
	queue_free()


func _walk_to(target: Vector2) -> bool:
	var blocked_frames := 0
	for _frame in range(3600):
		var current: Vector2 = _screen.call("player_position")
		var offset := target - current
		if offset.length() <= 3.0:
			return true
		await get_tree().process_frame
		var step := offset.normalized() * minf(WALK_STEP_PIXELS, offset.length())
		if not bool(_screen.call("try_move", step)):
			blocked_frames += 1
			if blocked_frames >= 12:
				return false
		else:
			blocked_frames = 0
	return false


func _visible_marker_count() -> int:
	var count := 0
	for button_v in _screen.get("_action_buttons") as Array:
		if (button_v as Button).visible:
			count += 1
	return count


func _position_array() -> Array[float]:
	var position: Vector2 = _screen.call("player_position")
	return [position.x, position.y]


func _capture_frame() -> void:
	var image := get_viewport().get_texture().get_image()
	if image == null or image.is_empty():
		_errors.append("Godot returned an empty viewport frame")
		_recording = false
		return
	var frame_path := _output_dir.path_join("frame_%06d.jpg" % (_capture_count + 1))
	if image.save_jpg(frame_path, 0.9) != OK:
		_errors.append("failed to save %s" % frame_path)
		_recording = false
		return
	_capture_count += 1


func _save_route_screenshot(name: String) -> String:
	await get_tree().process_frame
	var image := get_viewport().get_texture().get_image()
	var path := _output_dir.path_join("%s.png" % name)
	if image == null or image.is_empty() or image.save_png(path) != OK:
		_errors.append("failed to save waypoint screenshot %s" % name)
		return ""
	_route_screenshot_count += 1
	return ProjectSettings.localize_path(path)


func _finish_with_error(message: String) -> void:
	push_error("BambooPassWalkthroughCapture: " + message)
	_errors.append(message)
	_recording = false
	set_process(false)
	queue_free()
