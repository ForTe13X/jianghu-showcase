extends "res://docs/design/art_trials/bamboo_v89_farm_fork/capture_main_union_action_v8.gd"
## Natural Main arrival, exact V8 houseward Bezier walk out/back, then field E.

const SHOT_DIR := "res://docs/design/art_trials/bamboo_v89_farm_fork/"


func _approach_action() -> bool:
	if not await super._approach_action():
		return false
	if action_id != "field_forage":
		_fail("Houseward V8 capture requires field_forage")
		return false
	var path := _native.get_node_or_null("BambooPass/FarmRoadUnionV8/HousewardWalkableCenterline") as Path2D
	if path == null or path.curve == null or path.curve.point_count != 6:
		_fail("Exact V8 houseward Bezier path missing")
		return false
	if not await _walk_curve(path.curve, true, "v8_houseward_out"):
		return false
	print("V89 F1 HOUSEWARD OUT foot=", _foot(), " path_end=", path.curve.get_point_position(5))
	if not await _save_frame("house_front"):
		return false
	if not await _walk_curve(path.curve, false, "v8_houseward_return"):
		return false
	print("V89 F1 HOUSEWARD RETURN foot=", _foot(), " path_start=", path.curve.get_point_position(0))
	return await _save_frame("fork_return")


func _save_frame(stage: String) -> bool:
	_release()
	await RenderingServer.frame_post_draw
	var path := SHOT_DIR + "house_route_%s_v8.png" % stage
	if get_viewport().get_texture().get_image().save_png(path) != OK:
		_fail("native screenshot could not be saved: " + path)
		return false
	return true
