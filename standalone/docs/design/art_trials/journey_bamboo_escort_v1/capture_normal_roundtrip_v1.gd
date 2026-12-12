extends "res://docs/design/art_trials/journey_bamboo_escort_v1/capture_main_roundtrip_v1.gd"
## Production Journey selection, with no trial overlay installed.


func _observe_painted_journey(journey: SkeletonJourneyScreen, expected_direction: int) -> bool:
	var context := journey.journey_context()
	if bool(context.get("target_redacted", true)) \
			or SkeletonJourneyScreen.escort_art_direction(context) != expected_direction:
		_fail("normal Journey did not select the disclosed Bamboo/Escort art")
		return false
	if journey.get_node_or_null("JourneyPaintOverlayV1") != null:
		_fail("opt-in overlay leaked into normal Journey capture")
		return false
	var before_hash := StateHash.of(_main._state)
	var before_save := _main._peek_save() as Dictionary
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	await _hold(30)
	journey.get_viewport().gui_release_focus()
	var start_cell := journey.get("_caravan_cell") as Vector2i
	for _step in 15:
		await _tap_key(KEY_RIGHT)
	await _hold(24)
	var mid_cell := journey.get("_caravan_cell") as Vector2i
	for _step in 17:
		await _tap_key(KEY_RIGHT)
	await _hold(24)
	var end_cell := journey.get("_caravan_cell") as Vector2i
	if not (start_cell.x < mid_cell.x and mid_cell.x < end_cell.x) \
			or not (start_cell.y >= 5 and start_cell.y <= 7) \
			or not (mid_cell.y >= 5 and mid_cell.y <= 7) \
			or not (end_cell.y >= 5 and end_cell.y <= 7):
		_fail("normal Journey caravan left the painted road")
		return false
	if StateHash.of(_main._state) != before_hash \
			or _main._peek_save() != before_save \
			or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("normal Journey observation changed state, save or world RNG")
		return false
	print("Normal Bamboo/Escort Journey direction=", expected_direction,
		" caravan=", start_cell, " -> ", mid_cell, " -> ", end_cell,
		"; state/save/RNG unchanged")
	return true
