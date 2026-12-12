extends Control
## Rendered evidence for a synthetic C01-backed terminal-projectile fixture.
## The battle state changes only through the live session physics callback.

const OUTPUT_DIR := "res://reports/next_stage/b05_terminal_projectile_20261009"
const FRAME_DIR := "user://b05_terminal_projectile_20261009"
const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const BATTLE_ID := "rt.battle.b05_terminal_projectile_capture"
const SEED := 71905
const START_TICK := 6
const PLAYER_ID := "hero"
const RIVAL_ID := "blade"
const RELEASED_PROJECTILE := "late_blade_bolt|blade|enemy|2|3|-1|0|7|1|1000|1|0|0"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")

var _session: RtBattleSession
var _caption: Label
var _expected_tick := -1
var _step_complete := false
var _frames := 0
var _keyframes: Array[Dictionary] = []
var _samples: Array[Dictionary] = []
var _physics_observed_ticks: Array[int] = []
var _errors: Array[String] = []
var _initial_hash := ""
var _content_hash := ""
var _scenario_hash := ""
var _frame_size: Array[int] = [0, 0]


func _ready() -> void:
	process_priority = 100
	set_physics_process(false)
	_session = get_node_or_null("Playtest") as RtBattleSession
	if _session != null:
		_session.set_physics_process(false)
		_session.set_process(false)
	call_deferred("_run_capture")


func _physics_process(_delta: float) -> void:
	if _session == null or _expected_tick < 0 or _session.state.is_empty():
		return
	var tick := int(_session.state.get("combat_tick", -1))
	if tick < _expected_tick:
		return
	_session.set_physics_process(false)
	set_physics_process(false)
	_physics_observed_ticks.append(tick)
	_expected_tick = -1
	_step_complete = true


func _run_capture() -> void:
	if _session == null or _session.state.is_empty():
		_fail("C01 battle session did not initialize")
		return
	if get_window() != null:
		get_window().size = Vector2i(1280, 720)
	Engine.max_fps = 60
	var output_path := ProjectSettings.globalize_path(OUTPUT_DIR)
	var frames_path := ProjectSettings.globalize_path(FRAME_DIR)
	var output_error := DirAccess.make_dir_recursive_absolute(output_path)
	var frames_error := DirAccess.make_dir_recursive_absolute(frames_path)
	if output_error not in [OK, ERR_ALREADY_EXISTS] \
			or frames_error not in [OK, ERR_ALREADY_EXISTS]:
		_fail("capture output directories could not be created")
		return
	await get_tree().process_frame
	await get_tree().process_frame
	var content_value: Variant = ContentLoader.load_directory(CONTENT_DIR)
	if typeof(content_value) != TYPE_DICTIONARY:
		_fail("C01 content bundle could not be loaded")
		return
	var content: Dictionary = content_value
	_content_hash = String(content.get("content_hash", ""))
	var scenario_def: RtScenarioDef = content.get("scenarios", {}).get(SCENARIO_ID) as RtScenarioDef
	if scenario_def == null:
		_fail("C01 source scenario is missing")
		return
	var scenario: Dictionary = scenario_def.to_dict().duplicate(true)
	var units: Array = scenario["units"]
	var player: Dictionary = (units[0] as Dictionary).duplicate(true)
	var rival: Dictionary = (units[2] as Dictionary).duplicate(true)
	if String(player.get("unit_id", "")) != PLAYER_ID \
			or String(rival.get("unit_id", "")) != RIVAL_ID:
		_fail("C01 hero/blade source actor identity drifted")
		return
	scenario["units"] = [player, rival]
	scenario["reinforcements"] = []
	_scenario_hash = StateHash.of(scenario)
	var built_value: Variant = BattleFactory.begin_with_scenario(content, scenario, BATTLE_ID, SEED)
	if typeof(built_value) != TYPE_DICTIONARY:
		_fail("synthetic two-actor C01 state failed construction")
		return
	var state: Dictionary = built_value
	state["combat_tick"] = START_TICK
	state["phase"] = "action"
	state["draft_pending_actors"] = []
	state["terminal_result"] = "player_win"
	state["projectiles"] = [RELEASED_PROJECTILE]
	var actors: Dictionary = state["actors"]
	var hero: Dictionary = actors[PLAYER_ID]
	var foe: Dictionary = actors[RIVAL_ID]
	(hero["stats"] as Dictionary)["hp"] = 77
	(hero["stats"] as Dictionary)["qi"] = 4
	(foe["stats"] as Dictionary)["hp"] = 0
	foe["is_downed"] = true
	foe["downed_tick"] = 5
	_session.replay_transcript = {}
	_session.state = state
	_session.board_view.present_scenario(scenario)
	for actor_id_value: Variant in _session._actor_views.keys():
		var actor_id := String(actor_id_value)
		if actor_id != PLAYER_ID and actor_id != RIVAL_ID:
			(_session._actor_views[actor_id] as Control).visible = false
	_session._refresh()
	_initial_hash = StateHash.of(state)
	_setup_caption()
	if not await _capture_hold("terminal_pending", 40,
			"First result: PLAYER WIN  |  released projectile still flying"):
		_finish(false)
		return
	if not await _advance_by_physics(START_TICK + 1):
		_finish(false)
		return
	if int(_session.state["combat_tick"]) != 7 \
			or String(_session.state["terminal_result"]) != "player_win" \
			or (_session.state["projectiles"] as Array).size() != 1:
		_errors.append("first live physics step did not preserve the in-flight terminal projectile")
		_finish(false)
		return
	if not await _capture_hold("drain_wait", 40,
			"Drain tick 6  |  projectile advances on the live session clock"):
		_finish(false)
		return
	if not await _advance_by_physics(START_TICK + 2):
		_finish(false)
		return
	var final_hero: Dictionary = _session.state["actors"][PLAYER_ID]
	if int(_session.state["combat_tick"]) != 8 \
			or String(_session.state["terminal_result"]) != "player_win" \
			or not (_session.state["projectiles"] as Array).is_empty() \
			or not bool(final_hero["is_downed"]) \
			or int(final_hero["downed_tick"]) != 7 \
			or int(final_hero["stats"]["hp"]) != 0:
		_errors.append("impact did not drain/down hero while retaining the first terminal result")
		_finish(false)
		return
	if not await _capture_hold("impact_drained", 55,
			"Tick 7 impact  |  hero 0 HP  |  first result remains PLAYER WIN"):
		_finish(false)
		return
	_finish(true)


func _advance_by_physics(expected_tick: int) -> bool:
	_step_complete = false
	_expected_tick = expected_tick
	set_physics_process(true)
	_session.set_physics_process(true)
	for _frame in 120:
		await get_tree().physics_frame
		if _step_complete:
			return true
	_session.set_physics_process(false)
	set_physics_process(false)
	_errors.append("session physics did not reach RT tick %d" % expected_tick)
	return false


func _capture_hold(keyframe_name: String, frame_count: int, caption: String) -> bool:
	_caption.text = "DETACHED SYNTHETIC C01 FIXTURE  •  NO WORLD ENTRY\n%s\nRT tick %d  |  projectiles %d  |  hero HP %d  |  first result %s" % [
		caption, int(_session.state["combat_tick"]),
		(_session.state["projectiles"] as Array).size(),
		int(_session.state["actors"][PLAYER_ID]["stats"]["hp"]),
		String(_session.state["terminal_result"]).to_upper()]
	_session._refresh()
	_samples.append(_sample(keyframe_name))
	for local_frame in frame_count:
		await RenderingServer.frame_post_draw
		var image := get_viewport().get_texture().get_image()
		if image == null or image.is_empty():
			_errors.append("Godot viewport image unavailable at frame %d" % _frames)
			return false
		_frame_size = [image.get_width(), image.get_height()]
		var frame_path := ProjectSettings.globalize_path(FRAME_DIR + "/frame_%05d.jpg" % _frames)
		if image.save_jpg(frame_path, 0.90) != OK:
			_errors.append("could not write viewport frame %d" % _frames)
			return false
		if local_frame == 0:
			var keyframe_path := OUTPUT_DIR + "/%s.png" % keyframe_name
			if image.save_png(ProjectSettings.globalize_path(keyframe_path)) != OK:
				_errors.append("could not write keyframe %s" % keyframe_name)
				return false
			_keyframes.append({"name": keyframe_name, "path": keyframe_path.trim_prefix("res://"),
				"sha256": _sha256(keyframe_path), "sample": _sample(keyframe_name)})
		_frames += 1
	return true


func _sample(label: String) -> Dictionary:
	var state: Dictionary = _session.state
	var hero: Dictionary = state["actors"][PLAYER_ID]
	return {"label": label, "tick": int(state["combat_tick"]),
		"terminal_result": String(state["terminal_result"]),
		"projectile_count": (state["projectiles"] as Array).size(),
		"projectile_view_fact_count": _session.board_view.canvas.projectile_facts.size(),
		"hero_hp": int(hero["stats"]["hp"]), "hero_downed": bool(hero["is_downed"]),
		"hero_downed_tick": int(hero["downed_tick"]), "state_hash": StateHash.of(state)}


func _setup_caption() -> void:
	var backing := ColorRect.new()
	backing.name = "SyntheticFixtureCaptionBacking"
	backing.color = Color(0.04, 0.055, 0.062, 0.95)
	backing.position = Vector2(10, 8)
	backing.size = Vector2(620, 54)
	backing.mouse_filter = Control.MOUSE_FILTER_IGNORE
	backing.z_index = 90
	add_child(backing)
	_caption = Label.new()
	_caption.name = "SyntheticFixtureCaption"
	_caption.position = Vector2(18, 12)
	_caption.size = Vector2(598, 47)
	_caption.add_theme_color_override("font_color", Color("#f3e5bc"))
	_caption.add_theme_font_size_override("font_size", 9)
	_caption.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_caption.z_index = 91
	add_child(_caption)


func _sha256(path: String) -> String:
	var file := FileAccess.open(ProjectSettings.globalize_path(path), FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	if context.start(HashingContext.HASH_SHA256) != OK:
		file.close()
		return ""
	while not file.eof_reached():
		var chunk := file.get_buffer(65536)
		if chunk.is_empty():
			break
		if context.update(chunk) != OK:
			file.close()
			return ""
	file.close()
	return context.finish().hex_encode()


func _fail(message: String) -> void:
	_errors.append(message)
	_finish(false)


func _finish(success: bool) -> void:
	var report := {"schema": "jianghu.b05.synthetic_terminal_projectile_capture.v1",
		"success": success and _errors.is_empty(), "capture_method": "Godot live game ViewportTexture",
		"step_path": "RtBattleSession._physics_process -> _advance_tick -> RtBattleStep.step",
		"candidate_only": true, "world_entry_allowed": false,
		"fixture_kind": "synthetic two-actor variant of the C01 content scenario",
		"source_scenario_id": SCENARIO_ID, "scenario_hash": _scenario_hash,
		"content_directory": CONTENT_DIR, "content_hash": _content_hash,
		"battle_id": BATTLE_ID, "seed": SEED, "start_state_hash": _initial_hash,
		"released_projectile": RELEASED_PROJECTILE,
		"frame_directory": ProjectSettings.globalize_path(FRAME_DIR),
		"frame_pattern": "frame_%05d.jpg", "capture_frame_rate_cap": 60,
		"frame_count": _frames,
		"frame_size": _frame_size, "samples": _samples, "keyframes": _keyframes,
		"physics_observed_ticks": _physics_observed_ticks,
		"errors": _errors, "source_hashes": {
			"reports/next_stage/b05_terminal_projectile_20261009/capture.gd": _sha256(OUTPUT_DIR + "/capture.gd"),
			"reports/next_stage/b05_terminal_projectile_20261009/capture.tscn": _sha256(OUTPUT_DIR + "/capture.tscn"),
			"labs/combat_rt_lab/presentation/battle_session.gd": _sha256("res://labs/combat_rt_lab/presentation/battle_session.gd"),
			"labs/combat_rt_lab/runtime/rt_battle_step.gd": _sha256("res://labs/combat_rt_lab/runtime/rt_battle_step.gd"),
		},
		"limits": ["Synthetic C01-backed two-actor state; not a source-authored Qinghe encounter.",
			"The already released projectile is inserted in the test setup, not launched through player input.",
			"No world route, save, settlement, reward, human input, or balance claim is exercised."]}
	var report_path := ProjectSettings.globalize_path(OUTPUT_DIR + "/capture_report.json")
	var file := FileAccess.open(report_path, FileAccess.WRITE)
	if file != null:
		file.store_string(JSON.stringify(report, "\t"))
		file.close()
	print("B05_TERMINAL_PROJECTILE_CAPTURE ", JSON.stringify(report))
	get_tree().quit(0 if bool(report["success"]) else 1)
