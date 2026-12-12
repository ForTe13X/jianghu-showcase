extends Node
## Development-only real Main/Encounter capture of a candidate layered camera.
## Only the initial tile and transient starting position are staged. Route motion
## uses the Encounter screen's normal input/movement/collision path. This fixed
## camera is a local art/route study, not evidence of continuous world travel.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const SAVE_DIR := "user://bamboo_west_layered_tour_saves"
const ART_DIR := "res://docs/design/art_trials/bamboo_v34/"
const MAX_SECONDS := 50.0
const FOOT_OFFSET := Vector2(12, 33)
const INPUT_ACTIONS := ["ui_left", "ui_right", "ui_up", "ui_down"]
const DEFAULT_ROUTE := [
	[90, 340], [91, 300], [91, 240], [91, 180], [90, 120], [89, 100],
	[90, 120], [91, 180], [91, 240], [91, 288], [190, 288], [280, 288],
	[340, 288], [440, 288], [530, 288], [484, 288],
]

var _main: SkeletonMain
var _elapsed := 0.0
var _phase := 0
var _phase_started := 0.0
var _origin := Vector2(390, 320)
var _before_hash := ""
var _objects: Array = []
var _route: Array = []
var _route_index := 1
var _route_hold_until := 0.0
var _last_foot := Vector2.ZERO
var _stalled := 0.0
var _accepted_distance := 0.0
var _input_requested := false
var _overlay: Node2D
var _sort_layer: Node2D
var _player_proxy: Sprite2D
var _actor_proxies: Dictionary = {}
var _forage_requested := false
var _before_forage_position := Vector2.ZERO
var _candidate_blocker_count := 0
var _probes: Array = []
var _probe_index := 0
var _probe_trigger_index := -1
var _probe_return_foot := Vector2.ZERO
var _blocked_push_frames := 0
var _verified_probes := 0


func _ready() -> void:
	push_warning("Archived Bamboo layered art-tour runner: its legacy renderer internals were replaced by native PackedScenes.")
	set_process(false)


func _process(delta: float) -> void:
	_elapsed += delta
	if _elapsed > MAX_SECONDS:
		_fail("time limit exceeded in phase %d" % _phase)
		return
	if _phase == 0 and _elapsed >= 0.4:
		_main._on_new_game_requested()
		_phase = 1
	elif _phase == 1 and _elapsed >= 0.8:
		_main._state["player_tile"] = "tile.qinghe.bamboo_road"
		if not SkeletonGameState.is_valid(_main._state):
			_fail("staged Bamboo tile invalid")
			return
		_main._persist()
		_main._goto_world()
		_phase = 2
	elif _phase == 2 and _elapsed >= 1.3:
		_enter_candidate()
	elif _phase >= 3:
		var screen: Variant = _main._current as SkeletonEncounterTileScreen
		if screen == null:
			_fail("Encounter screen missing")
			return
		if _phase == 7:
			if StateHash.of(_main._state) == _before_hash:
				if _elapsed - _phase_started > 1.5:
					_fail("live forage did not change state within dispatch deadline")
				return
			if not _attach_candidate(screen):
				return
			if screen.player_position().distance_to(_before_forage_position) > 0.1:
				_fail("Main forage return moved the transient player")
				return
			_phase = 8
			_phase_started = _elapsed
			print("BAMBOO LAYERED TOUR forage receipt ", screen._receipt_text,
				"; state changed ", StateHash.of(_main._state) != _before_hash)
		_sync_candidate(screen)
		if _phase < 7 and StateHash.of(_main._state) != _before_hash:
			_fail("canonical state changed during presentation movement")
			return
		if _phase == 3 and _elapsed - _phase_started >= 1.5:
			_phase = 4
		elif _phase == 4:
			_advance_route(screen, delta)
		elif _phase == 5:
			_advance_probe(screen, delta)
		elif _phase == 6 and _elapsed - _phase_started >= 1.0:
			_request_forage_if_available(screen)
		elif _phase == 8 and _elapsed - _phase_started >= 2.0:
			_finish(screen)


func _enter_candidate() -> void:
	if not (_main._current is SkeletonWorldScreen):
		_fail("expected World before entering the real Encounter")
		return
	var entry := _main._current.get("_encounter_entry_button") as Button
	if entry == null or not entry.visible or entry.disabled:
		_fail("live Bamboo entry unavailable")
		return
	var manifest: Variant = _read_json(ART_DIR + "objects.json")
	if not (manifest is Dictionary) or not (manifest as Dictionary).has_all(["camera_origin", "objects"]):
		_fail("objects.json missing camera_origin or objects")
		return
	_origin = _vec((manifest as Dictionary)["camera_origin"])
	_objects = (manifest as Dictionary)["objects"] as Array
	_probes = (manifest as Dictionary).get("blocker_probes", []) as Array
	_route = DEFAULT_ROUTE.duplicate(true)
	var route_audit: Variant = _read_json(ART_DIR + "runtime_route_audit.json")
	if route_audit is Dictionary and (route_audit as Dictionary).has("evidence_route_screen"):
		_route = ((route_audit as Dictionary)["evidence_route_screen"] as Array).duplicate(true)
	if _route.size() < 2 or _objects.is_empty():
		_fail("route or candidate object list is empty")
		return
	# The audited corridor ends at x530. Continue back beside the existing
	# forage anchor so the resource action is attempted only after real motion.
	if _vec(_route.back()).distance_to(Vector2(484, 288)) > 4.0:
		_route.append([484, 288])
	if not _probes.is_empty():
		# Take the latest nearest west-loop waypoint, then return to it before
		# continuing east. Never cut diagonally back across the district grove.
		var approach := _vec((_probes[0] as Dictionary)["approach"])
		var nearest := INF
		for index in range(1, _route.size()):
			var point := _vec(_route[index])
			var distance := point.distance_squared_to(approach)
			if point.x < 150.0 and distance <= nearest:
				nearest = distance
				_probe_trigger_index = index
	entry.pressed.emit()
	var screen: Variant = _main._current as SkeletonEncounterTileScreen
	if screen == null or not _attach_candidate(screen):
		return
	var start := _origin + _vec(_route[0]) - FOOT_OFFSET
	if not screen._position_is_walkable(start):
		_fail("initial foot is blocked: " + str(_vec(_route[0])))
		return
	screen._player_position = start
	screen._sync_player()
	_sync_candidate(screen)
	_last_foot = _vec(_route[0])
	_before_hash = StateHash.of(_main._state)
	_phase_started = _elapsed
	_phase = 3
	print("BAMBOO LAYERED TOUR staged foot ", _last_foot, "; fixed camera ", _origin,
		"; canonical plus candidate blockers ", screen._blockers.size(),
		"; candidate blockers ", _candidate_blocker_count, "; route points ", _route)


func _attach_candidate(screen: Variant) -> bool:
	var ground := _texture(ART_DIR + "ground.png")
	if ground == null or ground.get_size() != Vector2(640, 360):
		_fail("ground.png missing or not native 640x360")
		return false
	_overlay = Node2D.new()
	_overlay.name = "DevelopmentBambooCandidate"
	_overlay.position = _origin
	screen._world_root.add_child(_overlay)
	# Insert above existing terrain/district/props/shade, below live markers/UI.
	screen._world_root.move_child(_overlay, screen._actor_layer.get_index())
	var base := Sprite2D.new()
	base.texture = ground
	base.centered = false
	base.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_overlay.add_child(base)
	_sort_layer = Node2D.new()
	_sort_layer.y_sort_enabled = true
	_overlay.add_child(_sort_layer)
	_candidate_blocker_count = 0
	for object_v in _objects:
		var object := object_v as Dictionary
		if not object.has_all(["name", "path", "top_left", "foot", "footprint"]):
			_fail("candidate object has incomplete geometry")
			return false
		var path := String(object["path"])
		if not path.begins_with("res://"):
			path = ART_DIR + path
		var texture := _texture(path)
		if texture == null:
			_fail("candidate texture missing: " + path)
			return false
		var prop := Sprite2D.new()
		prop.name = String(object["name"])
		prop.texture = texture
		prop.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		prop.centered = false
		prop.position = _vec(object["foot"])
		prop.offset = _vec(object["top_left"]) - prop.position
		_sort_layer.add_child(prop)
		var values := object["footprint"] as Array
		if values.size() != 4:
			_fail("candidate footprint must contain x,y,width,height")
			return false
		var rect := Rect2(_origin + Vector2(float(values[0]), float(values[1])),
			Vector2(float(values[2]), float(values[3])))
		if rect.size.x > 0.0 and rect.size.y > 0.0:
			screen._blockers.append(rect)
			_candidate_blocker_count += 1
			print("BAMBOO LAYERED TOUR blocker query ", object["name"], " world ", rect,
				"; center rejected ", not screen._position_is_walkable(rect.get_center() - FOOT_OFFSET),
				"; geometric observation only")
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
		var scale := minf(actor.size.x / texture_size.x, actor.size.y / texture_size.y)
		var proxy := _make_proxy(actor.texture, Vector2.ONE * scale)
		proxy.set_meta("source_name", String(actor_name))
		_actor_proxies[actor_name] = proxy
	screen._actor_layer.visible = false
	return true


func _make_proxy(texture: Texture2D, sprite_scale: Vector2) -> Sprite2D:
	var proxy := Sprite2D.new()
	proxy.texture = texture
	proxy.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	proxy.centered = false
	proxy.scale = sprite_scale
	_sort_layer.add_child(proxy)
	return proxy


func _sync_candidate(screen: Variant) -> void:
	screen._world_root.position = -_origin
	_player_proxy.position = screen.player_position() + FOOT_OFFSET - _origin
	_player_proxy.offset = -FOOT_OFFSET / _player_proxy.scale
	_player_proxy.texture = screen._player.texture
	for actor_name in _actor_proxies:
		var actor := screen._actors_by_name[actor_name] as TextureRect
		var proxy := _actor_proxies[actor_name] as Sprite2D
		var foot_offset := Vector2(actor.size.x * 0.5, actor.size.y - 3.0)
		proxy.position = actor.position + foot_offset - _origin
		var image_size := actor.texture.get_size() * proxy.scale
		proxy.offset = ((actor.size - image_size) * 0.5 - foot_offset) / proxy.scale
		proxy.texture = actor.texture
		proxy.modulate = actor.modulate


func _advance_route(screen: Variant, delta: float) -> void:
	var foot: Vector2 = screen.player_position() + FOOT_OFFSET - _origin
	_observe_motion(screen, foot, delta)
	if _phase != 4:
		return
	if _elapsed < _route_hold_until:
		_release_movement()
		return
	if _route_index >= _route.size():
		_release_movement()
		_phase = 6
		_phase_started = _elapsed
		print("BAMBOO LAYERED TOUR route complete; accepted distance ", _accepted_distance,
			"; state unchanged ", StateHash.of(_main._state) == _before_hash)
		return
	var target := _vec(_route[_route_index])
	if foot.distance_to(target) <= 4.0:
		print("BAMBOO LAYERED TOUR reached waypoint ", _route_index, " requested ", target,
			" observed ", foot, "; elapsed ", _elapsed)
		if _route_index == _probe_trigger_index:
			_probe_return_foot = foot
			_phase = 5
			print("BAMBOO LAYERED TOUR west-loop collision detour; return foot ", foot)
		_route_index += 1
		_route_hold_until = _elapsed + 0.18
		_release_movement()
		return
	_set_movement((target - foot).normalized())


func _observe_motion(screen: Variant, foot: Vector2, delta: float,
		expected_blocked: bool = false) -> void:
	var distance := foot.distance_to(_last_foot)
	_accepted_distance += distance
	if expected_blocked and _input_requested and distance < 0.01:
		_blocked_push_frames += 1
	_stalled = _stalled + delta if _input_requested and distance < 0.01 and not expected_blocked else 0.0
	_last_foot = foot
	if _stalled >= 0.8:
		var nearby: Array = []
		for blocker in screen._blockers:
			if blocker.grow(10).has_point(foot + _origin):
				nearby.append(blocker)
		_fail("route stalled at foot %s toward waypoint %d; nearby blockers %s" % [
			foot, _route_index, nearby])


func _advance_probe(screen: Variant, delta: float) -> void:
	# Optional visible collision probes are explicit artifact inputs. Approaches
	# are traversed through the same movement API and must be reachable.
	var foot: Vector2 = screen.player_position() + FOOT_OFFSET - _origin
	if _probe_index >= _probes.size():
		_observe_motion(screen, foot, delta)
		if _phase < 0:
			return
		if foot.distance_to(_probe_return_foot) > 4.0:
			_set_movement((_probe_return_foot - foot).normalized())
			return
		_release_movement()
		_phase = 4
		_route_hold_until = _elapsed + 0.3
		print("BAMBOO LAYERED TOUR collision detour returned to west loop ", foot)
		return
	var probe := _probes[_probe_index] as Dictionary
	_observe_motion(screen, foot, delta, probe.has("started"))
	if _phase < 0:
		return
	var approach := _vec(probe["approach"])
	if not probe.has("started"):
		if foot.distance_to(approach) > 4.0:
			_set_movement((approach - foot).normalized())
			return
		probe["started"] = _elapsed
		probe["start_foot"] = [foot.x, foot.y]
		_blocked_push_frames = 0
		_probes[_probe_index] = probe
	var direction: Vector2 = (_vec(probe["toward"]) - foot).normalized()
	if _elapsed - float(probe["started"]) < float(probe.get("seconds", 0.6)):
		_set_movement(direction)
		return
	_release_movement()
	var next: Vector2 = screen.player_position() + direction * 4.0
	print("BAMBOO LAYERED TOUR visible blocker probe ", probe.get("name", _probe_index),
		"; start foot ", probe["start_foot"], "; final foot ", foot,
		"; next 4px rejected ", not screen._position_is_walkable(next),
		"; blocked push frames ", _blocked_push_frames)
	if screen._position_is_walkable(next) or _blocked_push_frames < 3:
		_fail("collision push was not visibly blocked")
		return
	_verified_probes += 1
	_probe_index += 1


func _request_forage_if_available(screen: Variant) -> void:
	_release_movement()
	var forage: Button = screen._action_button("forage") as Button
	var saved: Variant = SaveManager.load_latest(SAVE_DIR, SkeletonGameState.save_state_migrations())
	print("BAMBOO LAYERED TOUR before action; foot ", screen.player_position() + FOOT_OFFSET - _origin,
		"; state unchanged ", StateHash.of(_main._state) == _before_hash,
		"; valid ", SkeletonGameState.is_valid(_main._state), "; save matches ", saved == _main._state)
	if saved != _main._state or not SkeletonGameState.is_valid(_main._state):
		_fail("state/save verification failed before interaction")
		return
	if forage == null or forage.disabled:
		print("BAMBOO LAYERED TOUR forage NOT REQUESTED: existing live action unavailable")
		_phase = 8
		_phase_started = _elapsed
		return
	_foraging_dispatch(screen, forage)


func _foraging_dispatch(screen: Variant, forage: Button) -> void:
	_before_forage_position = screen.player_position()
	_forage_requested = true
	_phase = 7
	_phase_started = _elapsed
	if screen._nearest_action() == forage:
		print("BAMBOO LAYERED TOUR sending E for live forage")
		var key := InputEventKey.new()
		key.keycode = KEY_E
		key.pressed = true
		Input.parse_input_event(key)
	else:
		print("BAMBOO LAYERED TOUR pressing enabled live forage button; another marker is nearest")
		forage.pressed.emit()


func _finish(screen: Variant) -> void:
	_release_movement()
	var saved: Variant = SaveManager.load_latest(SAVE_DIR, SkeletonGameState.save_state_migrations())
	var unchanged := StateHash.of(_main._state) == _before_hash
	var valid := SkeletonGameState.is_valid(_main._state)
	print("BAMBOO LAYERED TOUR final; valid ", valid, "; save matches ", saved == _main._state,
		"; unchanged ", unchanged, "; forage requested ", _forage_requested,
		"; receipt ", screen._receipt_text, "; accepted distance ", _accepted_distance,
		"; local camera only, no world-travel or neighboring-seam acceptance")
	if not valid or saved != _main._state or (_forage_requested and unchanged) \
			or _verified_probes != _probes.size():
		_fail("final canonical state/save or forage mutation verification failed")
		return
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
	if not FileAccess.file_exists(path):
		return null
	return JSON.parse_string(FileAccess.get_file_as_string(path))


func _texture(path: String) -> Texture2D:
	if not FileAccess.file_exists(path):
		return null
	var source := Image.load_from_file(ProjectSettings.globalize_path(path))
	return ImageTexture.create_from_image(source) if source != null and not source.is_empty() else null


func _vec(value: Variant) -> Vector2:
	var values := value as Array
	return Vector2(float(values[0]), float(values[1]))


func _fail(reason: String) -> void:
	_release_movement()
	_phase = -1
	push_error("BAMBOO LAYERED TOUR " + reason)
	get_tree().quit(1)


func _exit_tree() -> void:
	_release_movement()
