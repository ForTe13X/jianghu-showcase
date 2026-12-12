extends Control
## Records a continuous in-game viewport walkthrough of two detached B01 traces.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1"
const REPORT_PATH := "res://reports/next_stage/b01/world_duel_source_qi_20261008/continuous_capture_report.json"
const CAPTURE_SECONDS := 180.0
const CAPTURE_EVERY_PHYSICS_FRAMES := 4
const CAPTURE_JPEG_QUALITY := 0.82
const DRAFT_REVIEW_SECONDS := 1.5
const SCENARIO_CONTROL := "rt.scenario.b01_world_duel_control_hold"
const BATTLE_CONTROL := "rt.battle.b01_core_compare_control"
const SCENARIO_BASELINE := "rt.scenario.b01_world_duel_baseline_hold_timing"
const BATTLE_BASELINE := "rt.battle.b01_world_duel_baseline_hold_timing"
const PLAYER_ID := "world_player"
const RIVAL_ID := "rival"
const LEIYIN_ID := "rt.skill.world_candidate_leiyin_quan"
const HENGSAO_ID := "rt.skill.world_candidate_hengsao_qianjun"
const LIUYE_ID := "rt.skill.world_candidate_liuye_feidao"
const POFENG_ID := "rt.skill.world_candidate_pofeng_dao"
const PUDAO_ID := "rt.skill.world_candidate_pudao_kan"
const HANTAN_ID := "rt.skill.world_candidate_hantan_zhang"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")

@export var capture_duration_override_seconds := 0.0
@export var capture_folder_suffix := ""

var _session: RtBattleSession
var _content: Variant
var _candidate_content_hash := ""
var _state: Dictionary = {}
var _frame_directory := ""
var _elapsed_seconds := 0.0
var _capture_duration_seconds := CAPTURE_SECONDS
var _physics_frame_count := 0
var _capture_count := 0
var _request_counter := 0
var _draft_visible_since_msec := -1
var _draft_count := 0
var _draft_actor_commit_count := 0
var _scenario_name := "control_speed_11"
var _baseline_movement_stage := 0
var _finished := false
var _errors: Array[String] = []
var _scenario_records: Array[Dictionary] = []
var _event_counts: Dictionary = {}
var _last_event_summary: Array[String] = []


func _ready() -> void:
	set_process(false)
	set_physics_process(false)
	call_deferred("_initialize_capture")


func _initialize_capture() -> void:
	if capture_duration_override_seconds > 0.0:
		_capture_duration_seconds = capture_duration_override_seconds
	_session = get_node_or_null("Playtest") as RtBattleSession
	if _session == null:
		_finish(false, "detached B01 presentation session is missing")
		return
	_session.set_process(false)
	_session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	_content = ContentLoader.load_directory(CONTENT_DIRECTORY)
	if _content == null:
		_finish(false, "B01 candidate content did not load")
		return
	_candidate_content_hash = String(_content.get("content_hash", ""))
	_frame_directory = OS.get_user_data_dir().path_join(
		"b01_continuous_walkthrough_frames" + capture_folder_suffix)
	var directory_error := DirAccess.make_dir_recursive_absolute(_frame_directory)
	if directory_error != OK and directory_error != ERR_ALREADY_EXISTS:
		_finish(false, "could not create the temporary viewport frame directory")
		return
	if not _begin_scenario(SCENARIO_CONTROL, BATTLE_CONTROL, 71000, 11):
		_finish(false, "the speed-11 control trace could not initialize")
		return
	set_physics_process(true)
	set_process(true)


func _physics_process(delta: float) -> void:
	if _finished:
		return
	_elapsed_seconds += delta
	_physics_frame_count += 1
	if _elapsed_seconds >= 36.0 and _scenario_name == "control_speed_11":
		if not _begin_scenario(SCENARIO_BASELINE, BATTLE_BASELINE, 71000, 14):
			_finish(false, "the baseline ranged and melee trace could not initialize")
			return
	if _elapsed_seconds >= _capture_duration_seconds:
		_finish(true, "capture duration reached")
		return
	if _state.is_empty():
		_finish(false, "the detached reducer state became empty")
		return
	if String(_state.get("terminal_result", "")) != "":
		if _elapsed_seconds >= 36.0 and _scenario_name == "baseline_speed_14":
			if not _begin_scenario(SCENARIO_BASELINE, BATTLE_BASELINE, 71000 + int(_elapsed_seconds), 14):
				_finish(false, "the baseline detached trace could not restart after its terminal result")
				return
		else:
			return
	if String(_state.get("phase", "")) == "draft":
		if _draft_visible_since_msec < 0:
			_draft_visible_since_msec = Time.get_ticks_msec()
			return
		if Time.get_ticks_msec() - _draft_visible_since_msec < int(DRAFT_REVIEW_SECONDS * 1000.0):
			return
		_draft_visible_since_msec = -1
		var draft_commands := _draft_commands()
		if draft_commands.is_empty():
			_finish(false, "an open draft had no actors to commit")
			return
		_apply_step(draft_commands)
		return
	_draft_visible_since_msec = -1
	var command := _next_gameplay_command()
	_apply_step([command] if not command.is_empty() else [])


func _process(_delta: float) -> void:
	if _finished or _physics_frame_count == 0:
		return
	if _physics_frame_count % CAPTURE_EVERY_PHYSICS_FRAMES != 0:
		return
	var image := get_viewport().get_texture().get_image()
	if image == null or image.is_empty():
		_errors.append("viewport returned an empty frame")
		return
	_capture_count += 1
	var frame_path := _frame_directory.path_join("frame_%06d.jpg" % _capture_count)
	var save_error := image.save_jpg(frame_path, CAPTURE_JPEG_QUALITY)
	if save_error != OK:
		_errors.append("failed to save viewport frame %d (error %d)" % [_capture_count, save_error])


func _begin_scenario(scenario_id: String, battle_id: String, world_seed: int, player_speed: int) -> bool:
	var begun: Variant = BattleFactory.begin(_content, scenario_id, battle_id, world_seed)
	if typeof(begun) != TYPE_DICTIONARY or begun.is_empty():
		return false
	_state = begun.duplicate(true)
	if _state.is_empty():
		return false
	_state["actors"][PLAYER_ID]["stats"]["speed"] = player_speed
	_session.state = _state
	_session._refresh()
	_scenario_name = "control_speed_11" if scenario_id == SCENARIO_CONTROL else "baseline_speed_14"
	_draft_visible_since_msec = -1
	_draft_count = 0
	_baseline_movement_stage = 0
	_scenario_records.append({
		"scenario_id": scenario_id,
		"battle_id": battle_id,
		"seed": world_seed,
		"player_source_speed": player_speed,
		"started_at_capture_seconds": roundf(_elapsed_seconds * 1000.0) / 1000.0,
		"initial_combat_tick": int(_state.get("combat_tick", -1)),
	})
	return true


func _draft_commands() -> Array[Dictionary]:
	var commands: Array[Dictionary] = []
	for actor_id: String in [PLAYER_ID, RIVAL_ID]:
		if not _state.get("draft_pending_actors", []).has(actor_id):
			continue
		var selected := _select_cards(actor_id)
		commands.append(_command(actor_id, "draft_commit", {
			"card_instance_ids": selected,
		}, "manual" if actor_id == PLAYER_ID else "npc", "walkthrough_draft"))
	_draft_count += 1
	_draft_actor_commit_count += commands.size()
	return commands


func _select_cards(actor_id: String) -> Array[String]:
	var actor: Dictionary = _state.get("actors", {}).get(actor_id, {})
	var deck: Dictionary = actor.get("deck_state", {})
	var candidates: Array = deck.get("candidates", [])
	var skill_by_instance: Dictionary = deck.get("skill_by_instance", {})
	var desired: Array[String] = []
	if actor_id == PLAYER_ID and _scenario_name == "control_speed_11" and _draft_count == 0:
		desired = [LEIYIN_ID]
	elif actor_id == PLAYER_ID and _scenario_name == "baseline_speed_14" and _draft_count == 0:
		desired = [LIUYE_ID, HENGSAO_ID, POFENG_ID]
	var selected: Array[String] = []
	for skill_id: String in desired:
		for card_value in candidates:
			var card_id := String(card_value)
			if String(skill_by_instance.get(card_id, "")) == skill_id and not selected.has(card_id):
				selected.append(card_id)
				break
	for card_value in candidates:
		var card_id := String(card_value)
		if selected.size() >= 3:
			break
		if not selected.has(card_id):
			selected.append(card_id)
	return selected


func _next_gameplay_command() -> Dictionary:
	if not _state.get("projectiles", []).is_empty():
		return {}
	for actor_id: String in [PLAYER_ID, RIVAL_ID]:
		var current_actor: Dictionary = _state.get("actors", {}).get(actor_id, {})
		if bool(current_actor.get("is_moving", false)) \
				or String(current_actor.get("action_phase", "")) != "idle":
			return {}
	if _scenario_name == "baseline_speed_14":
		var movement := _baseline_movement_command()
		if not movement.is_empty():
			return movement
	for actor_id: String in [PLAYER_ID, RIVAL_ID]:
		var actor: Dictionary = _state.get("actors", {}).get(actor_id, {})
		if actor.is_empty() or bool(actor.get("is_downed", false)) \
				or bool(actor.get("is_escaped", false)) or bool(actor.get("is_moving", false)) \
				or String(actor.get("action_phase", "")) != "idle":
			continue
		if int(_state.get("combat_tick", 0)) < int(actor.get("hard_cc_until_tick", 0)) \
				or int(_state.get("combat_tick", 0)) < int(actor.get("action_delay_until_tick", 0)):
			continue
		var prepared: Array = actor.get("deck_state", {}).get("prepared", [])
		if prepared.is_empty():
			continue
		var card_id := String(prepared[0])
		var deck: Dictionary = actor.get("deck_state", {})
		var skill_id := String(deck.get("skill_by_instance", {}).get(card_id, ""))
		var skill: Dictionary = _state.get("skills", {}).get(skill_id, {})
		if skill.is_empty():
			continue
		if _cooldown_remaining(actor, skill_id) > 0:
			return _command(actor_id, "discard_prepared", {"card_instance_id": card_id},
				"manual" if actor_id == PLAYER_ID else "npc", "walkthrough_cooldown_discard")
		var cost := int(skill.get("qi_cost", 0))
		if int(actor.get("stats", {}).get("qi", 0)) < cost:
			if _can_basic_attack(actor_id):
				return _command(actor_id, "basic_attack", {"target_id": _opponent(actor_id)},
					"manual" if actor_id == PLAYER_ID else "npc", "walkthrough_basic_attack")
			continue
		var distance := _distance(actor_id, _opponent(actor_id))
		if distance < 1 or distance > int(skill.get("range_cells", 1)):
			continue
		return _command(actor_id, "play_prepared", {
			"card_instance_id": card_id,
			"target_id": _opponent(actor_id),
		}, "manual" if actor_id == PLAYER_ID else "npc", "walkthrough_play_card")
	return {}


func _baseline_movement_command() -> Dictionary:
	var player: Dictionary = _state.get("actors", {}).get(PLAYER_ID, {})
	if player.is_empty() or bool(player.get("is_moving", false)) \
			or String(player.get("action_phase", "")) != "idle":
		return {}
	var cell := [int(player.get("cell_x", -1)), int(player.get("cell_y", -1))]
	if _baseline_movement_stage == 0 and cell == [1, 1]:
		_baseline_movement_stage = 1
		return _command(PLAYER_ID, "move", {"cell": [0, 1]}, "manual", "walkthrough_retreat")
	if _baseline_movement_stage == 1 and cell == [0, 1]:
		var prepared: Array = player.get("deck_state", {}).get("prepared", [])
		var head_skill := ""
		if not prepared.is_empty():
			var card_id := String(prepared[0])
			head_skill = String(player.get("deck_state", {}).get("skill_by_instance", {}).get(card_id, ""))
		if head_skill != LIUYE_ID and prepared.size() < 3:
			_baseline_movement_stage = 2
			return _command(PLAYER_ID, "move", {"cell": [1, 1]}, "manual", "walkthrough_reapproach")
	return {}


func _apply_step(commands: Array) -> void:
	var result: Dictionary = BattleStep.step(_state, commands)
	if not bool(result.get("ok", false)):
		_errors.append("reducer step failed at tick %d: %s" % [int(_state.get("combat_tick", -1)),
			str(result.get("diagnostics", []))])
		_finish(false, "a reducer step was rejected")
		return
	_state = result.get("state", {})
	if _state.is_empty():
		_errors.append("reducer returned an empty state")
		return
	_session.state = _state
	_session._refresh()
	var summary: Array[String] = []
	for event_value in result.get("events", []):
		if typeof(event_value) != TYPE_DICTIONARY:
			continue
		var event: Dictionary = event_value
		var kind := String(event.get("kind", ""))
		_event_counts[kind] = int(_event_counts.get(kind, 0)) + 1
		if kind in ["hit", "miss", "hard_cc_started", "skill_effect_resolved", "draft_opened", "action_started", "move_started"]:
			summary.append(kind + ":" + String(event.get("actor_id", "")))
	if not summary.is_empty():
		_last_event_summary = summary
	if not _errors.is_empty():
		_finish(false, "a reducer error occurred")


func _cooldown_remaining(actor: Dictionary, skill_id: String) -> int:
	for value in actor.get("deck_state", {}).get("skill_cooldown_windows", []):
		var entry := String(value).split("|")
		if entry.size() == 2 and entry[0] == skill_id:
			return int(entry[1])
	return 0


func _can_basic_attack(actor_id: String) -> bool:
	var actor: Dictionary = _state.get("actors", {}).get(actor_id, {})
	var target: Dictionary = _state.get("actors", {}).get(_opponent(actor_id), {})
	return not actor.is_empty() and not target.is_empty() \
		and abs(int(actor.get("cell_x", -9)) - int(target.get("cell_x", 9))) \
		+ abs(int(actor.get("cell_y", -9)) - int(target.get("cell_y", 9))) == 1


func _distance(actor_id: String, target_id: String) -> int:
	var actor: Dictionary = _state.get("actors", {}).get(actor_id, {})
	var target: Dictionary = _state.get("actors", {}).get(target_id, {})
	if actor.is_empty() or target.is_empty():
		return 1000000
	return abs(int(actor.get("cell_x", -9)) - int(target.get("cell_x", 9))) \
		+ abs(int(actor.get("cell_y", -9)) - int(target.get("cell_y", 9)))


func _opponent(actor_id: String) -> String:
	return RIVAL_ID if actor_id == PLAYER_ID else PLAYER_ID


func _command(actor_id: String, kind: String, payload: Dictionary, source: String,
		request_prefix: String) -> Dictionary:
	var actor: Dictionary = _state.get("actors", {}).get(actor_id, {})
	_request_counter += 1
	return {
		"schema_version": 1,
		"battle_id": String(_state.get("battle_id", "")),
		"delivery_tick": int(_state.get("combat_tick", 0)),
		"seq": int(actor.get("last_command_seq", -1)) + 1,
		"request_id": "%s_%d" % [request_prefix, _request_counter],
		"actor_id": actor_id,
		"source": source,
		"kind": kind,
		"payload": payload.duplicate(true),
	}


func _finish(ok: bool, reason: String) -> void:
	if _finished:
		return
	_finished = true
	set_process(false)
	set_physics_process(false)
	var report := {
		"ok": ok and _errors.is_empty(),
		"reason": reason,
		"capture_method": "Godot in-game ViewportTexture sampled from the running detached B01 presentation scene",
		"simulation_method": "RtBattleStep stepped at the 60 Hz physics callback; the presentation refreshed only from reducer results",
		"wall_capture_seconds": roundf(_elapsed_seconds * 1000.0) / 1000.0,
		"capture_sample_rate": "one Godot viewport frame every four physics frames (nominally 15 fps)",
		"capture_frame_count": _capture_count,
		"capture_frame_size": [get_viewport_rect().size.x, get_viewport_rect().size.y],
		"candidate_content_hash": _candidate_content_hash,
		"capture_frame_directory": _frame_directory,
		"last_combat_tick": int(_state.get("combat_tick", -1)),
		"terminal_result": String(_state.get("terminal_result", "")),
		"scenario_records": _scenario_records,
		"event_counts": _event_counts,
		"last_event_summary": _last_event_summary,
		"draft_round_count_in_current_trace": _draft_count,
		"draft_actor_commit_count": _draft_actor_commit_count,
		"errors": _errors,
		"limitations": [
			"The playback script selects cards and commits commands; this is not a human-input playtest.",
			"The speed-11 trace sets the already source-derived speed on the detached candidate actor; it does not mutate or save a world character.",
			"The two fixed-seed scenarios are separate detached traces shown in one continuous viewport recording.",
			"Candidate timing, poise, damage and control values remain tuning evidence, not balance results.",
		],
	}
	var file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if file == null:
		push_error("Could not save continuous B01 capture report: " + REPORT_PATH)
	else:
		file.store_string(JSON.stringify(report, "\t") + "\n")
		file.close()
	print("B01_CONTINUOUS_WALKTHROUGH_CAPTURE " + JSON.stringify(report))
	var marker := Node.new()
	marker.name = "ContinuousWalkthroughCaptureDone"
	add_child(marker)
