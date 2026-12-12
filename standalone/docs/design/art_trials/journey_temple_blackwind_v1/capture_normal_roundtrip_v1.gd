extends "res://docs/design/art_trials/journey_temple_blackwind_v1/capture_main_roundtrip_v1.gd"
## The same Main-host route, observing the normal PackedScene child directly.

const NORMAL_SCRIPT_PATH := "res://labs/skeleton_lab/screens/journey/temple_blackwind_paint.gd"
const NORMAL_SHOT_ROOT := "res://docs/design/art_trials/journey_temple_blackwind_v1/normal_"


func _observe_painted_journey(journey: SkeletonJourneyScreen, expected_direction: int) -> bool:
	var context := journey.journey_context()
	if bool(context.get("target_redacted", true)) \
			or SkeletonJourneyScreen.blackwind_art_direction(context) != expected_direction:
		_fail("normal Main route was not disclosed for expected art direction")
		return false
	var paint := journey.get_node("TempleBlackwindPaint") as Control
	if paint == null or not paint.visible \
			or String(paint.get_script().resource_path) != NORMAL_SCRIPT_PATH:
		_fail("normal Journey did not mount its production paint PackedScene")
		return false
	var before_hash := StateHash.of(_main._state)
	var before_save := _main._peek_save() as Dictionary
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	await _hold(20)
	var label := "forward" if expected_direction == 1 else "reverse"
	await _shot(label + "_start")
	journey.get_viewport().gui_release_focus()
	var start_cell := journey.get("_caravan_cell") as Vector2i
	for _step in 15:
		await _tap_key(KEY_RIGHT)
	await _hold(12)
	await _shot(label + "_mid")
	var mid_cell := journey.get("_caravan_cell") as Vector2i
	for _step in 17:
		await _tap_key(KEY_RIGHT)
	await _hold(12)
	await _shot(label + "_end")
	var end_cell := journey.get("_caravan_cell") as Vector2i
	if not (start_cell.x < mid_cell.x and mid_cell.x < end_cell.x):
		_fail("normal Journey caravan did not cross the painted road")
		return false
	if StateHash.of(_main._state) != before_hash \
			or _main._peek_save() != before_save \
			or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("normal Journey observation changed canonical state, save or world RNG")
		return false
	print("Temple/Blackwind normal: ", label, " caravan=", start_cell, " -> ",
		mid_cell, " -> ", end_cell, "; state/save/RNG unchanged")
	return true


func _shot(name: String) -> void:
	await RenderingServer.frame_post_draw
	var path := ProjectSettings.globalize_path(NORMAL_SHOT_ROOT + name + "_v1.png")
	var result := get_viewport().get_texture().get_image().save_png(path)
	if result != OK:
		_fail("normal native screenshot failed: " + path)
