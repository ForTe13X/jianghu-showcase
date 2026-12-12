extends Node
## Development-only wider candidate using real Main, normal input, and the
## Encounter follow-camera. The candidate replaces only transient art/blockers;
## catalog actions, Main transactions, saves and gameplay RNG remain canonical.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const SAVE_DIR := "user://bamboo_district_candidate_tour_saves"
const ART_DIR := "res://docs/design/art_trials/bamboo_v35/"
const ROUTE_AUDIT := "res://docs/design/art_trials/bamboo_v34/runtime_route_audit.json"
const GROUND_ORIGIN := Vector2(358, 288)
const GROUND_SIZE := Vector2(1042, 512)
const OWNERSHIP_CORE := Rect2(390, 320, 978, 448)
const FOOT_OFFSET := Vector2(12, 33)
const START_FOOT := Vector2(480, 668)
const PROBE_APPROACH := Vector2(1146, 538)
const PROBE_TOWARD := Vector2(1146, 509)
const PAVILION_FRONT_LEFT := Rect2(1132, 503, 28, 12)
const MAX_SECONDS := 90.0
const INPUT_ACTIONS := ["ui_left", "ui_right", "ui_up", "ui_down"]
const WEST_AND_STONE_ROUTE := [
	Vector2(480, 608), Vector2(630, 608), Vector2(840, 608),
	Vector2(930, 608), Vector2(978, 608), Vector2(978, 691),
	Vector2(978, 728), Vector2(994, 744),
]
enum Phase {
	MENU, NEW_GAME, ENTER, START_HOLD, TO_PAVILION, PROBE_APPROACH,
	PROBE_PUSH, PROBE_RETURN, BEFORE_EXPLORE, WAIT_EXPLORE, EXPLORE_HOLD,
	TO_FORAGE, BEFORE_FORAGE, WAIT_FORAGE, FINAL_HOLD, FAILED,
}

var _main: SkeletonMain
var _elapsed := 0.0
var _phase := Phase.MENU
var _phase_started := 0.0
var _before_hash := ""
var _objects: Array = []
var _spine_samples: Array = []
var _pavilion_route: Array[Vector2] = []
var _return_route: Array[Vector2] = []
var _route_index := 0
var _route_hold_until := 0.0
var _last_foot := Vector2.ZERO
var _accepted_distance := 0.0
var _stalled := 0.0
var _input_requested := false
var _blocked_push_frames := 0
var _probe_verified := false
var _probe_return_foot := Vector2.ZERO
var _probe_start_foot := Vector2.ZERO
var _overlay: Node2D
var _sort_layer: Node2D
var _player_proxy: Sprite2D
var _actor_proxies: Dictionary = {}
var _action_old_screen_id := 0
var _action_position := Vector2.ZERO
var _expected_explore_receipt := ""
var _explore_verified := false
var _forage_verified := false


func _ready() -> void:
	push_warning("Archived Bamboo district art-tour runner: its legacy renderer internals were replaced by native PackedScenes.")
	set_process(false)


func _process(delta: float) -> void:
	_elapsed += delta
	if _phase == Phase.FAILED:
		return
	if _elapsed > MAX_SECONDS:
		_fail("90-second deadline exceeded in phase %s" % Phase.keys()[_phase])
		return
	if _phase == Phase.MENU and _elapsed >= 0.4:
		_main._on_new_game_requested()
		_phase = Phase.NEW_GAME
		return
	if _phase == Phase.NEW_GAME and _elapsed >= 0.8:
		_main._state["player_tile"] = "tile.qinghe.bamboo_road"
		if not SkeletonGameState.is_valid(_main._state):
			_fail("staged Bamboo tile invalid")
			return
		_main._persist()
		_main._goto_world()
		_phase = Phase.ENTER
		return
	if _phase == Phase.ENTER and _elapsed >= 1.3:
		_enter_candidate()
		return
	if _phase < Phase.START_HOLD:
		return
	var screen: Variant = _main._current as SkeletonEncounterTileScreen
	if screen == null:
		_fail("real Encounter screen missing")
		return
	if _phase in [Phase.WAIT_EXPLORE, Phase.WAIT_FORAGE]:
		_check_action_return(screen)
		return
	_sync_candidate(screen)
	if _phase != Phase.FINAL_HOLD and StateHash.of(_main._state) != _before_hash:
		_fail("canonical state changed during presentation movement or narrative")
		return
	match _phase:
		Phase.START_HOLD:
			if _elapsed - _phase_started >= 1.3:
				_phase = Phase.TO_PAVILION
		Phase.TO_PAVILION:
			_advance_route(screen, delta, _pavilion_route, Phase.PROBE_APPROACH)
		Phase.PROBE_APPROACH:
			_approach_probe(screen, delta)
		Phase.PROBE_PUSH:
			_push_probe(screen, delta)
		Phase.PROBE_RETURN:
			_return_from_probe(screen, delta)
		Phase.BEFORE_EXPLORE:
			if _elapsed - _phase_started >= 1.0:
				_dispatch_action(screen, "explore")
		Phase.EXPLORE_HOLD:
			if _elapsed - _phase_started >= 1.7:
				_route_index = 0
				_phase = Phase.TO_FORAGE
		Phase.TO_FORAGE:
			_advance_route(screen, delta, _return_route, Phase.BEFORE_FORAGE)
		Phase.BEFORE_FORAGE:
			if _elapsed - _phase_started >= 1.0:
				_dispatch_action(screen, "forage")
		Phase.FINAL_HOLD:
			if _elapsed - _phase_started >= 2.0:
				_finish(screen)


func _enter_candidate() -> void:
	if not (_main._current is SkeletonWorldScreen):
		_fail("expected World before real Encounter entry")
		return
	var entry := _main._current.get("_encounter_entry_button") as Button
	if entry == null or not entry.visible or entry.disabled:
		_fail("live Bamboo entry unavailable")
		return
	var manifest: Variant = _read_json(ART_DIR + "objects.json")
	if not (manifest is Dictionary) or not (manifest as Dictionary).has_all([
			"ground_origin", "ground_size", "ownership_core", "objects"]):
		_fail("V35 manifest missing geometry or objects")
		return
	var data := manifest as Dictionary
	if _vec(data["ground_origin"]) != GROUND_ORIGIN or _vec(data["ground_size"]) != GROUND_SIZE \
			or _rect(data["ownership_core"]) != OWNERSHIP_CORE:
		_fail("V35 ground/ownership geometry differs from the requested study")
		return
	_objects = data["objects"] as Array
	if _objects.is_empty():
		_fail("candidate object list is empty")
		return
	if not _load_routes():
		return
	entry.pressed.emit()
	var screen: Variant = _main._current as SkeletonEncounterTileScreen
	if screen == null:
		_fail("World entry did not create Encounter")
		return
	if not _attach_candidate(screen):
		return
	var start := START_FOOT - FOOT_OFFSET
	if not screen._position_is_walkable(start):
		_fail("requested starting foot is blocked: " + str(START_FOOT))
		return
	screen._player_position = start
	screen._sync_player()
	_sync_candidate(screen)
	_last_foot = START_FOOT
	_before_hash = StateHash.of(_main._state)
	_phase = Phase.START_HOLD
	_phase_started = _elapsed
	print("BAMBOO DISTRICT TOUR initial transient foot ", START_FOOT,
		"; normal camera ", screen.camera_offset(), "; first route ", _pavilion_route,
		"; audited north-spine return ", _return_route)


func _load_routes() -> bool:
	var audit_v: Variant = _read_json(ROUTE_AUDIT)
	if not (audit_v is Dictionary):
		_fail("audited runtime spine file missing")
		return false
	for route_v in (audit_v as Dictionary).get("routes", []) as Array:
		var route := route_v as Dictionary
		if String(route.get("name", "")) == "spine":
			_spine_samples = route.get("world_samples", []) as Array
	if _spine_samples.size() < 2:
		_fail("audited world spine samples missing")
		return false
	var south_out := _spine_segment(744.0, 824.0)
	var south_back := _spine_segment(824.0, 744.0)
	var north_out := _spine_segment(540.0, 264.0)
	var north_back := _spine_segment(264.0, 540.0)
	if south_out.is_empty() or south_back.is_empty() or north_out.is_empty() or north_back.is_empty():
		_fail("audited spine does not cover requested y264..824 excursions")
		return false
	_pavilion_route.assign(WEST_AND_STONE_ROUTE)
	_pavilion_route.append_array(south_out)
	_pavilion_route.append_array(south_back.slice(1))
	_pavilion_route.append_array([Vector2(1056, 744), Vector2(1146, 744), Vector2(1146, 543)])
	_return_route.assign([Vector2(1146, 543), Vector2(1203, 540), Vector2(1203, 498),
		Vector2(1203, 540), Vector2(1146, 543), Vector2(1050, 540)])
	_return_route.append_array(north_out)
	_return_route.append_array(north_back.slice(1))
	_return_route.append_array([Vector2(1020, 568), Vector2(978, 584),
		Vector2(978, 608), Vector2(874, 632)])
	return true


func _spine_segment(from_y: float, to_y: float) -> Array[Vector2]:
	var start := _sample_at_y(_spine_samples, minf(from_y, to_y))
	var finish := _sample_at_y(_spine_samples, maxf(from_y, to_y))
	var raw: Array[Vector2] = []
	if not start.is_finite() or not finish.is_finite():
		return raw
	raw.append(start)
	for sample_v in _spine_samples:
		var point := _vec(sample_v)
		if point.y > start.y and point.y < finish.y:
			raw.append(point)
	raw.append(finish)
	if from_y > to_y:
		raw.reverse()
	# Preserve the audited polyline and interpolate 20px arc-length intervals;
	# every retained point-to-point distance is at most 20px, below the 24px gate.
	var result: Array[Vector2] = [raw[0]]
	var cursor := raw[0]
	var remaining := 20.0
	for index in range(1, raw.size()):
		var target := raw[index]
		var distance := cursor.distance_to(target)
		while distance >= remaining and distance > 0.00001:
			cursor = cursor.move_toward(target, remaining)
			result.append(cursor)
			distance = cursor.distance_to(target)
			remaining = 20.0
		remaining -= distance
		cursor = target
	if result.back().distance_to(raw.back()) > 0.01:
		result.append(raw.back())
	return result


func _sample_at_y(samples: Array, target_y: float) -> Vector2:
	for index in range(1, samples.size()):
		var before := _vec(samples[index - 1])
		var after := _vec(samples[index])
		if before.y <= target_y and after.y >= target_y and after.y > before.y:
			return before.lerp(after, (target_y - before.y) / (after.y - before.y))
	return Vector2.INF


func _attach_candidate(screen: Variant) -> bool:
	if screen.has_meta("v35_candidate_attached"):
		return true
	var ground := _texture(ART_DIR + "ground.png")
	if ground == null or ground.get_size() != GROUND_SIZE:
		_fail("ground.png is missing or is not native 1042x512")
		return false
	if not _replace_local_blockers(screen):
		return false
	screen._backdrop.visible = false
	var hidden_props := _hide_owned_items(screen._prop_layer)
	var hidden_nature := _hide_owned_items(screen._nature_layer)
	_overlay = Node2D.new()
	_overlay.name = "DevelopmentBambooDistrictCandidate"
	screen._world_root.add_child(_overlay)
	# Ground after Shade, candidate bodies sorted below action markers and UI.
	screen._world_root.move_child(_overlay, screen._actor_layer.get_index())
	var base := Sprite2D.new()
	base.texture = ground
	base.position = GROUND_ORIGIN
	base.centered = false
	base.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_overlay.add_child(base)
	_sort_layer = Node2D.new()
	_sort_layer.y_sort_enabled = true
	_overlay.add_child(_sort_layer)
	var retained_halo_proxies := 0
	# Keep complete inherited objects over the matched ground ring. Their
	# original collision was rebuilt above before hiding the old render nodes.
	for layer in [screen._prop_layer, screen._nature_layer]:
		for child in layer.get_children():
			if not (child is TextureRect):
				continue
			var inherited := child as TextureRect
			if not inherited.visible or not Rect2(GROUND_ORIGIN, GROUND_SIZE).intersects(inherited.get_rect()):
				continue
			var source_size := inherited.texture.get_size()
			var factor := minf(inherited.size.x / source_size.x, inherited.size.y / source_size.y)
			var inherited_proxy := _make_proxy(inherited.texture, Vector2.ONE * factor)
			var contact := inherited.position + inherited.size * Vector2(0.5, 0.93)
			inherited_proxy.position = contact
			inherited_proxy.offset = (inherited.position + (inherited.size - source_size * factor) * 0.5 - contact) / factor
			inherited_proxy.modulate = inherited.modulate
			inherited_proxy.flip_h = inherited.flip_h
			inherited_proxy.flip_v = inherited.flip_v
			inherited.visible = false
			retained_halo_proxies += 1
	var added := 0
	var has_probe_base := false
	for object_v in _objects:
		var object := object_v as Dictionary
		if not object.has_all(["name", "path", "world_top_left", "world_foot", "world_footprints"]):
			_fail("candidate object geometry is incomplete")
			return false
		var path := String(object["path"])
		if not path.begins_with("res://"):
			path = ART_DIR + path
		var texture := _texture(path)
		if texture == null:
			_fail("candidate object source missing: " + path)
			return false
		var prop := _make_proxy(texture, Vector2.ONE)
		prop.name = String(object["name"])
		prop.position = _vec(object["world_foot"])
		prop.offset = _vec(object["world_top_left"]) - prop.position
		for footprint_v in object["world_footprints"] as Array:
			var footprint := _rect(footprint_v)
			if footprint.size.x <= 0.0 or footprint.size.y <= 0.0:
				_fail("candidate footprint must have positive width and height")
				return false
			screen._blockers.append(footprint)
			added += 1
			has_probe_base = has_probe_base or footprint == PAVILION_FRONT_LEFT
			print("BAMBOO DISTRICT TOUR candidate blocker query ", object["name"], " ", footprint,
				"; center rejected ", not screen._position_is_walkable(footprint.get_center() - FOOT_OFFSET),
				"; geometric query only")
	if not has_probe_base:
		_fail("manifest lacks the requested pavilion front-left collision base")
		return false
	_player_proxy = _make_proxy(screen._player.texture, Vector2(0.75, 0.75))
	var shadow := Polygon2D.new()
	shadow.polygon = screen._player_shadow.polygon
	shadow.color = screen._player_shadow.color
	shadow.position = Vector2(0, 2)
	shadow.show_behind_parent = true
	_player_proxy.add_child(shadow)
	screen._player.visible = false
	screen._player_shadow.visible = false
	_actor_proxies.clear()
	for actor_name in screen._actors_by_name:
		var actor := screen._actors_by_name[actor_name] as TextureRect
		var texture_size := actor.texture.get_size()
		var sprite_scale := minf(actor.size.x / texture_size.x, actor.size.y / texture_size.y)
		_actor_proxies[actor_name] = _make_proxy(actor.texture, Vector2.ONE * sprite_scale)
	screen._actor_layer.visible = false
	screen.set_meta("v35_candidate_attached", true)
	print("BAMBOO DISTRICT TOUR overlay attached; hidden props ", hidden_props,
		"; hidden nature ", hidden_nature, "; objects ", _objects.size(),
		"; retained whole halo object proxies ", retained_halo_proxies,
		"; candidate blockers added ", added, "; all blockers ", screen._blockers.size(),
		"; full district backdrop hidden; normal follow-camera retained")
	return true


func _replace_local_blockers(screen: Variant) -> bool:
	var template_blockers := screen._template["blockers"] as Array
	if template_blockers.size() != 5 or screen._blockers.size() < 5:
		_fail("expected exactly five original district blockers")
		return false
	for index in 5:
		var original := _rect(template_blockers[index])
		original.position += screen._district_origin
		if screen._blockers[index] != original:
			_fail("original blocker order changed before candidate attachment")
			return false
	# Rebuild from actual retained visible props. A hidden sprite can extend
	# beyond the core; retaining its old outside base would create an invisible
	# collider. Retired district artwork owns no remaining template blockers.
	var original_count: int = screen._blockers.size()
	screen._blockers.clear()
	var hidden := 0
	var kept := 0
	for child in screen._prop_layer.get_children():
		if not (child is TextureRect):
			_fail("legacy prop cannot be identified as a textured source")
			return false
		var prop := child as TextureRect
		if OWNERSHIP_CORE.intersects(prop.get_rect()):
			prop.visible = false
			hidden += 1
			continue
		if not prop.visible:
			continue
		var kind := ""
		var path := prop.texture.resource_path
		for kind_v in SkeletonEncounterTileScreen.BIOME_PROP_PATHS:
			if String(SkeletonEncounterTileScreen.BIOME_PROP_PATHS[kind_v]) == path:
				kind = String(kind_v)
				break
		if kind.is_empty():
			_fail("visible legacy prop has no exact known source kind: " + path)
			return false
		screen._add_prop_blocker(kind, prop.position, prop.size)
		kept += 1
	print("BAMBOO DISTRICT TOUR transient ownership replacement; original blockers ", original_count,
		"; district removed 5; hidden legacy props ", hidden, "; retained visible props ", kept,
		"; rebuilt visible-prop blockers ", screen._blockers.size())
	return true


func _hide_owned_items(layer: Control) -> int:
	var hidden := 0
	for child in layer.get_children():
		if child is Control and OWNERSHIP_CORE.intersects((child as Control).get_rect()):
			(child as Control).visible = false
			hidden += 1
	return hidden


func _make_proxy(texture: Texture2D, sprite_scale: Vector2) -> Sprite2D:
	var proxy := Sprite2D.new()
	proxy.texture = texture
	proxy.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	proxy.centered = false
	proxy.scale = sprite_scale
	_sort_layer.add_child(proxy)
	return proxy


func _sync_candidate(screen: Variant) -> void:
	# Positions stay in full world coordinates. Do not override _world_root:
	# normal _sync_player/_update_camera own its following behavior.
	_player_proxy.position = screen.player_position() + FOOT_OFFSET
	_player_proxy.offset = -FOOT_OFFSET / _player_proxy.scale
	_player_proxy.texture = screen._player.texture
	for actor_name in _actor_proxies:
		var actor := screen._actors_by_name[actor_name] as TextureRect
		var proxy := _actor_proxies[actor_name] as Sprite2D
		var foot_offset := Vector2(actor.size.x * 0.5, actor.size.y - 3.0)
		proxy.position = actor.position + foot_offset
		var image_size := actor.texture.get_size() * proxy.scale
		proxy.offset = ((actor.size - image_size) * 0.5 - foot_offset) / proxy.scale
		proxy.texture = actor.texture
		proxy.modulate = actor.modulate


func _advance_route(screen: Variant, delta: float,
		route: Array, next_phase: Phase) -> void:
	var foot: Vector2 = screen.player_position() + FOOT_OFFSET
	_observe_motion(screen, foot, delta)
	if _phase == Phase.FAILED:
		return
	if _elapsed < _route_hold_until:
		_release_movement()
		return
	if _route_index >= route.size():
		_release_movement()
		_phase = next_phase
		_phase_started = _elapsed
		if next_phase == Phase.PROBE_APPROACH:
			_probe_return_foot = foot
		print("BAMBOO DISTRICT TOUR route section complete; foot ", foot,
			"; accepted distance ", _accepted_distance, "; camera ", screen.camera_offset())
		return
	var target := route[_route_index] as Vector2
	if foot.distance_to(target) <= 3.0:
		print("BAMBOO DISTRICT TOUR waypoint ", Phase.keys()[_phase], "/", _route_index,
			" requested ", target, " reached ", foot, "; camera ", screen.camera_offset(),
			"; elapsed ", _elapsed)
		_route_index += 1
		_route_hold_until = _elapsed + (0.5 if target == Vector2(1203, 498) else 0.2)
		_release_movement()
		return
	_set_movement((target - foot).normalized())


func _approach_probe(screen: Variant, delta: float) -> void:
	var foot: Vector2 = screen.player_position() + FOOT_OFFSET
	_observe_motion(screen, foot, delta)
	if _phase == Phase.FAILED:
		return
	if foot.distance_to(PROBE_APPROACH) > 2.0:
		_set_movement((PROBE_APPROACH - foot).normalized())
		return
	_release_movement()
	_probe_start_foot = foot
	_blocked_push_frames = 0
	_phase = Phase.PROBE_PUSH
	_phase_started = _elapsed


func _push_probe(screen: Variant, delta: float) -> void:
	var foot: Vector2 = screen.player_position() + FOOT_OFFSET
	_observe_motion(screen, foot, delta, true)
	var direction: Vector2 = (PROBE_TOWARD - foot).normalized()
	if _elapsed - _phase_started < 0.85:
		_set_movement(direction)
		return
	_release_movement()
	var next_rejected: bool = not bool(screen._position_is_walkable(screen.player_position() + direction * 4.0))
	print("BAMBOO DISTRICT TOUR pavilion front-left push; start ", _probe_start_foot,
		"; final ", foot, "; blocked frames ", _blocked_push_frames,
		"; next4px rejected ", next_rejected, "; camera ", screen.camera_offset())
	if not next_rejected or _blocked_push_frames < 3:
		_fail("pavilion push did not establish at least three blocked frames")
		return
	_probe_verified = true
	_phase = Phase.PROBE_RETURN


func _return_from_probe(screen: Variant, delta: float) -> void:
	var foot: Vector2 = screen.player_position() + FOOT_OFFSET
	_observe_motion(screen, foot, delta)
	if _phase == Phase.FAILED:
		return
	if foot.distance_to(_probe_return_foot) > 3.0:
		_set_movement((_probe_return_foot - foot).normalized())
		return
	_release_movement()
	_phase = Phase.BEFORE_EXPLORE
	_phase_started = _elapsed
	print("BAMBOO DISTRICT TOUR returned from pavilion push ", foot)


func _observe_motion(screen: Variant, foot: Vector2,
		delta: float, expected_blocked: bool = false) -> void:
	var distance := foot.distance_to(_last_foot)
	_accepted_distance += distance
	if expected_blocked and _input_requested and distance < 0.01:
		_blocked_push_frames += 1
	_stalled = _stalled + delta if _input_requested and distance < 0.01 and not expected_blocked else 0.0
	_last_foot = foot
	if _stalled >= 0.8:
		var nearby: Array[Rect2] = []
		for blocker in screen._blockers:
			if blocker.grow(10).has_point(foot):
				nearby.append(blocker)
		_fail("movement stalled at %s phase %s waypoint %d; nearby blockers %s" % [
			foot, Phase.keys()[_phase], _route_index, nearby])


func _dispatch_action(screen: Variant, action_id: String) -> void:
	_release_movement()
	if not _verify_state("before " + action_id, true):
		return
	var action: Button = screen._action_button(action_id) as Button
	if action == null or action.disabled or screen._nearest_action() != action:
		var nearest: Button = screen._nearest_action() as Button
		_fail("live nearest action is not %s at foot %s; nearest %s" % [action_id,
			screen.player_position() + FOOT_OFFSET,
			String(nearest.get_meta("action_id", "none")) if nearest != null else "none"])
		return
	_action_old_screen_id = screen.get_instance_id()
	_action_position = screen.player_position()
	if action_id == "explore":
		_expected_explore_receipt = String(action.get_meta("detail", ""))
		_phase = Phase.WAIT_EXPLORE
	else:
		_phase = Phase.WAIT_FORAGE
	_phase_started = _elapsed
	print("BAMBOO DISTRICT TOUR E dispatch ", action_id,
		"; world foot ", _action_position + FOOT_OFFSET, "; camera ", screen.camera_offset())
	var key := InputEventKey.new()
	key.keycode = KEY_E
	key.pressed = true
	Input.parse_input_event(key)


func _check_action_return(screen: Variant) -> void:
	if screen.get_instance_id() == _action_old_screen_id:
		if _elapsed - _phase_started > 2.0:
			_fail("Main did not replace Encounter after E within the action deadline")
		return
	var narrative := _phase == Phase.WAIT_EXPLORE
	if not _attach_candidate(screen):
		return
	if screen.player_position().distance_to(_action_position) > 0.1:
		_fail("Main action return did not preserve the transient player position")
		return
	_sync_candidate(screen)
	_last_foot = screen.player_position() + FOOT_OFFSET
	if not _verify_state("after explore" if narrative else "after forage", narrative):
		return
	if narrative:
		if _expected_explore_receipt.is_empty() or screen._receipt_text != _expected_explore_receipt:
			_fail("live pavilion narrative receipt mismatch")
			return
		_explore_verified = true
		_phase = Phase.EXPLORE_HOLD
	else:
		if StateHash.of(_main._state) == _before_hash or not screen._receipt_text.begins_with("搜得："):
			_fail("forage did not deliver a changed canonical state and loot receipt")
			return
		_forage_verified = true
		_phase = Phase.FINAL_HOLD
	_phase_started = _elapsed
	print("BAMBOO DISTRICT TOUR action receipt ", "explore" if narrative else "forage",
		"; ", screen._receipt_text, "; position preserved true; camera ", screen.camera_offset())


func _verify_state(label: String, require_unchanged: bool) -> bool:
	var saved: Variant = SaveManager.load_latest(SAVE_DIR, SkeletonGameState.save_state_migrations())
	var valid := SkeletonGameState.is_valid(_main._state)
	var unchanged := StateHash.of(_main._state) == _before_hash
	var save_matches: bool = saved == _main._state
	print("BAMBOO DISTRICT TOUR ", label, "; valid ", valid, "; unchanged ", unchanged,
		"; save matches ", save_matches)
	if not valid or not save_matches or (require_unchanged and not unchanged):
		_fail("canonical state/save verification failed: " + label)
		return false
	return true


func _finish(screen: Variant) -> void:
	_release_movement()
	if not _verify_state("final", false):
		return
	if not _probe_verified or not _explore_verified or not _forage_verified:
		_fail("required probe or canonical action evidence missing")
		return
	print("BAMBOO DISTRICT TOUR complete; accepted distance ", _accepted_distance,
		"; probe blocked frames ", _blocked_push_frames, "; explore verified ", _explore_verified,
		"; forage verified ", _forage_verified, "; final foot ", screen.player_position() + FOOT_OFFSET,
		"; camera ", screen.camera_offset(),
		"; staged development candidate, not production admission or complete external-join acceptance")
	get_tree().quit()


func _set_movement(direction: Vector2) -> void:
	_release_movement()
	if direction.x < -0.01:
		Input.action_press("ui_left", -direction.x)
	elif direction.x > 0.01:
		Input.action_press("ui_right", direction.x)
	if direction.y < -0.01:
		Input.action_press("ui_up", -direction.y)
	elif direction.y > 0.01:
		Input.action_press("ui_down", direction.y)
	_input_requested = true


func _release_movement() -> void:
	for action in INPUT_ACTIONS:
		Input.action_release(action)
	_input_requested = false


func _read_json(path: String) -> Variant:
	return JSON.parse_string(FileAccess.get_file_as_string(path)) if FileAccess.file_exists(path) else null


func _texture(path: String) -> Texture2D:
	if not FileAccess.file_exists(path):
		return null
	var source := Image.load_from_file(ProjectSettings.globalize_path(path))
	return ImageTexture.create_from_image(source) if source != null and not source.is_empty() else null


func _vec(value: Variant) -> Vector2:
	var values := value as Array
	return Vector2(float(values[0]), float(values[1]))


func _rect(value: Variant) -> Rect2:
	var values := value as Array
	return Rect2(float(values[0]), float(values[1]), float(values[2]), float(values[3]))


func _fail(reason: String) -> void:
	_release_movement()
	_phase = Phase.FAILED
	push_error("BAMBOO DISTRICT TOUR " + reason)
	get_tree().quit(1)


func _exit_tree() -> void:
	_release_movement()
