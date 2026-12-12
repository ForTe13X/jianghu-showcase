extends "res://labs/standalone_qinghe/bamboo_district_candidate_tour.gd"
## Input and assertions only: the normal Encounter screen owns all presentation.

const INSIDE_ROUTE := [Vector2(1146, 540), Vector2(1166, 540), Vector2(1166, 508)]
var _inside_index := 0


func _attach_candidate(screen: Variant) -> bool:
	var report: Dictionary = screen.layered_region_report() as Dictionary
	if int(report.get("objects", 0)) != 14 or int(report.get("retained_props", 0)) < 18:
		_fail("normal Encounter did not install the full native presentation: " + str(report))
		return false
	if not screen._position_is_walkable(Vector2(1166, 508) - FOOT_OFFSET) \
			or screen._position_is_walkable(Vector2(1146, 509) - FOOT_OFFSET):
		_fail("normal pavilion opening/post collision mismatch")
		return false
	print("BAMBOO NORMAL TOUR imported runtime layer ", report,
		"; no private terrain, actor or collision overlay")
	return true


func _sync_candidate(_screen: Variant) -> void:
	pass # The normal screen synchronizes every move, patrol and awareness update.


func _return_from_probe(screen: Variant, delta: float) -> void:
	var foot: Vector2 = screen.player_position() + FOOT_OFFSET
	_observe_motion(screen, foot, delta)
	if _phase == Phase.FAILED:
		return
	var target: Vector2 = INSIDE_ROUTE[_inside_index]
	if foot.distance_to(target) > 2.0:
		_set_movement((target - foot).normalized())
		return
	_release_movement()
	_inside_index += 1
	if _inside_index < INSIDE_ROUTE.size():
		return
	var inside_old_base := false
	for base_v in screen._template["blockers"] as Array:
		var base := _rect(base_v)
		base.position += screen._district_origin
		inside_old_base = inside_old_base or base.has_point(foot)
	if not inside_old_base:
		_fail("narrative return probe must start inside the retired building rectangle")
		return
	_phase = Phase.BEFORE_EXPLORE
	_phase_started = _elapsed
	print("BAMBOO NORMAL TOUR open pavilion narrative probe foot ", foot,
		"; inside retired district base true; current foot walkable true")


func _finish(screen: Variant) -> void:
	_release_movement()
	if not _verify_state("final", false):
		return
	if not _probe_verified or not _explore_verified or not _forage_verified:
		_fail("normal tour is missing required collision/narrative/forage evidence")
		return
	print("BAMBOO NORMAL TOUR complete; accepted distance ", _accepted_distance,
		"; probe blocked frames ", _blocked_push_frames,
		"; inside-pavilion narrative return and forage verified; final foot ",
		screen.player_position() + FOOT_OFFSET, "; camera ", screen.camera_offset(),
		"; runtime layer ", screen.layered_region_report())
	get_tree().quit()
