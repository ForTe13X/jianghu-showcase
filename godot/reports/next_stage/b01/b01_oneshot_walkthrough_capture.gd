extends Control
## Records a detached one-shot B01 candidate through the Godot viewport.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1"
const REPORT_PATH := "res://reports/next_stage/b01/b01_oneshot_capture_report_20261008.json"
const CAPTURE_SECONDS := 150.0
const CAPTURE_EVERY_PHYSICS_FRAMES := 4
const CAPTURE_JPEG_QUALITY := 0.84
const DRAFT_REVIEW_SECONDS := 1.25
const SCENARIO_UNARMORED := "rt.scenario.b01_oneshot_target_unarmored"
const SCENARIO_JINGANG_STATUS := "rt.scenario.b01_oneshot_target_jingang_status"
const PLAYER_ID := "world_player"
const RIVAL_ID := "rival"
const BENLEI_SKILL_ID := "rt.skill.world_candidate_benlei_dao"
const HANTAN_SKILL_ID := "rt.skill.world_candidate_hantan_zhang"
const BENLEI_CONDITIONAL_CARD_ID := "world_benlei_dao_01"
const BENLEI_UNCONDITIONAL_CARD_ID := "world_benlei_dao_02"
const HANTAN_CARD_ID := "world_hantan_zhang_01"
const HANTAN_SECOND_CARD_ID := "world_hantan_zhang_02"
const JINGANG_STATUS_ID := "status.qinghe.jingang_bufang"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")

@export var capture_duration_override_seconds := 0.0

var _session: RtBattleSession
var _content: Variant
var _state: Dictionary = {}
var _frame_directory := ""
var _elapsed_seconds := 0.0
var _stage_started_at := 0.0
var _stage_seconds := 0.0
var _capture_duration_seconds := CAPTURE_SECONDS
var _physics_frame_count := 0
var _capture_count := 0
var _request_counter := 0
var _draft_visible_since_msec := -1
var _draft_count := 0
var _stage_index := -1
var _active_scenario_id := ""
var _finished := false
var _errors: Array[String] = []
var _scenario_records: Array[Dictionary] = []
var _event_counts: Dictionary = {}
var _critical_records: Array[Dictionary] = []
var _elemental_hit_records: Array[Dictionary] = []
var _command_records: Array[Dictionary] = []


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
		_finish(false, "detached one-shot candidate content did not load")
		return
	_frame_directory = OS.get_user_data_dir().path_join("b01_oneshot_walkthrough_frames_20261008")
	var directory_error := DirAccess.make_dir_recursive_absolute(_frame_directory)
	if directory_error != OK and directory_error != ERR_ALREADY_EXISTS:
		_finish(false, "could not create the temporary viewport frame directory")
		return
	var title := _session.get_node_or_null("Margin/Layout/Header/Title") as Label
	if title != null:
		title.text = "B01 · ONE-SHOT CANDIDATE"
	if not _begin_next_scenario():
		_finish(false, "the first detached one-shot scenario could not initialize")
		return
	set_physics_process(true)
	set_process(true)


func _physics_process(delta: float) -> void:
	if _finished:
		return
	_elapsed_seconds += delta
	_stage_seconds = _elapsed_seconds - _stage_started_at
	_physics_frame_count += 1
	if _elapsed_seconds >= _capture_duration_seconds:
		_finish(true, "capture duration reached")
		return
	if _state.is_empty():
		_finish(false, "the detached reducer state became empty")
		return
	var terminal := String(_state.get("terminal_result", "")) != ""
	var stage_limit := 22.0 if _active_scenario_id == SCENARIO_UNARMORED else 27.0
	if _stage_seconds >= stage_limit or (terminal and _stage_seconds >= 7.0):
		if not _begin_next_scenario():
			_finish(false, "a detached one-shot scenario could not restart")
		return
	if terminal:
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
	if DisplayServer.get_name() == "headless":
		return
	if _physics_frame_count % CAPTURE_EVERY_PHYSICS_FRAMES != 0:
		return
	var viewport_texture := get_viewport().get_texture()
	if viewport_texture == null:
		return
	var image := viewport_texture.get_image()
	if image == null or image.is_empty():
		_errors.append("viewport returned an empty frame")
		return
	_capture_count += 1
	var frame_path := _frame_directory.path_join("frame_%06d.jpg" % _capture_count)
	var save_error := image.save_jpg(frame_path, CAPTURE_JPEG_QUALITY)
	if save_error != OK:
		_errors.append("failed to save viewport frame %d (error %d)" % [_capture_count, save_error])


func _begin_next_scenario() -> bool:
	_stage_index += 1
	var armored := _stage_index % 2 == 1
	var scenario_id := SCENARIO_JINGANG_STATUS if armored else SCENARIO_UNARMORED
	var battle_id := "rt.battle.b01_oneshot_%02d" % _stage_index
	var battle_seed := 71081 + _stage_index
	var begun: Variant = BattleFactory.begin(_content, scenario_id, battle_id, battle_seed)
	if typeof(begun) != TYPE_DICTIONARY or begun.is_empty():
		return false
	_state = begun.duplicate(true)
	if _state.is_empty():
		return false
	_session.state = _state
	_session._refresh()
	_active_scenario_id = scenario_id
	_stage_started_at = _elapsed_seconds
	_stage_seconds = 0.0
	_draft_visible_since_msec = -1
	_draft_count = 0
	var title_context := get_node_or_null("CandidateContext") as Label
	if title_context != null:
		var condition_text := "target status absent" if not armored else "target carries Jingang bodyguard status"
		title_context.text = "DETACHED CANDIDATE  ·  %s  ·  HUIYAN GUARANTEED CRIT ×2.5" % condition_text
	_scenario_records.append({
		"scenario_id": scenario_id,
		"battle_id": battle_id,
		"seed": battle_seed,
		"source_status_id_on_target": JINGANG_STATUS_ID if armored else "",
		"player_source_speed": int(_state["actors"][PLAYER_ID]["stats"]["speed"]),
		"rival_source_speed": int(_state["actors"][RIVAL_ID]["stats"]["speed"]),
		"started_at_capture_seconds": roundf(_elapsed_seconds * 1000.0) / 1000.0,
		"initial_combat_tick": int(_state.get("combat_tick", -1)),
	})
	return true


func _draft_commands() -> Array[Dictionary]:
	var commands: Array[Dictionary] = []
	for actor_id: String in [PLAYER_ID, RIVAL_ID]:
		if not (_state.get("draft_pending_actors", []) as Array).has(actor_id):
			continue
		var selected := _select_cards(actor_id)
		commands.append(_command(actor_id, "draft_commit", {
			"card_instance_ids": selected,
		}, "manual" if actor_id == PLAYER_ID else "npc", "oneshot_draft"))
	_draft_count += 1
	return commands


func _select_cards(actor_id: String) -> Array[String]:
	var actor: Dictionary = _state.get("actors", {}).get(actor_id, {})
	var deck: Dictionary = actor.get("deck_state", {})
	var candidates: Array = deck.get("candidates", [])
	var desired: Array[String] = []
	if actor_id == PLAYER_ID and _active_scenario_id == SCENARIO_JINGANG_STATUS and _draft_count == 0:
		desired = [BENLEI_CONDITIONAL_CARD_ID, HANTAN_CARD_ID, BENLEI_UNCONDITIONAL_CARD_ID]
	elif actor_id == PLAYER_ID and _active_scenario_id == SCENARIO_UNARMORED and _draft_count == 0:
		desired = [HANTAN_CARD_ID, HANTAN_SECOND_CARD_ID, BENLEI_UNCONDITIONAL_CARD_ID]
	var selected: Array[String] = []
	for card_id: String in desired:
		if candidates.has(card_id) and not selected.has(card_id):
			selected.append(card_id)
	for card_value: Variant in candidates:
		var card_id := String(card_value)
		if selected.size() >= 3:
			break
		if not selected.has(card_id):
			selected.append(card_id)
	return selected


func _next_gameplay_command() -> Dictionary:
	if not (_state.get("projectiles", []) as Array).is_empty():
		return {}
	for actor_id: String in [PLAYER_ID, RIVAL_ID]:
		var actor_state: Dictionary = _state.get("actors", {}).get(actor_id, {})
		if bool(actor_state.get("is_moving", false)) or String(actor_state.get("action_phase", "")) != "idle":
			return {}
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
			if _can_basic_attack(actor_id):
				return _command(actor_id, "basic_attack", {"target_id": _opponent(actor_id)},
					"manual" if actor_id == PLAYER_ID else "npc", "oneshot_basic")
			continue
		var card_id := String(prepared[0])
		var deck: Dictionary = actor.get("deck_state", {})
		var skill_id := String(deck.get("skill_by_instance", {}).get(card_id, ""))
		var skill: Dictionary = _state.get("skills", {}).get(skill_id, {})
		if skill.is_empty():
			continue
		if actor_id == PLAYER_ID and card_id == BENLEI_CONDITIONAL_CARD_ID \
				and not _target_has_jingang_status():
			return _command(actor_id, "discard_prepared", {"card_instance_id": card_id},
				"manual", "oneshot_condition_skip")
		if _cooldown_remaining(actor, skill_id) > 0:
			return _command(actor_id, "discard_prepared", {"card_instance_id": card_id},
				"manual" if actor_id == PLAYER_ID else "npc", "oneshot_cooldown_discard")
		if int(actor.get("stats", {}).get("qi", 0)) < int(skill.get("qi_cost", 0)):
			return _command(actor_id, "discard_prepared", {"card_instance_id": card_id},
				"manual" if actor_id == PLAYER_ID else "npc", "oneshot_qi_discard")
		if _distance(actor_id, _opponent(actor_id)) < 1 \
				or _distance(actor_id, _opponent(actor_id)) > int(skill.get("range_cells", 1)):
			continue
		return _command(actor_id, "play_prepared", {
			"card_instance_id": card_id,
			"target_id": _opponent(actor_id),
		}, "manual" if actor_id == PLAYER_ID else "npc", "oneshot_play")
	return {}


func _apply_step(commands: Array) -> void:
	for command_value: Variant in commands:
		var command: Dictionary = command_value
		if String(command.get("kind", "")) in ["play_prepared", "discard_prepared", "basic_attack"]:
			_command_records.append({
				"capture_seconds": roundf(_elapsed_seconds * 1000.0) / 1000.0,
				"battle_id": String(_state.get("battle_id", "")),
				"combat_tick": int(command.get("delivery_tick", -1)),
				"actor_id": String(command.get("actor_id", "")),
				"kind": String(command.get("kind", "")),
				"card_instance_id": String(command.get("payload", {}).get("card_instance_id", "")),
				"target_id": String(command.get("payload", {}).get("target_id", "")),
			})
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
	for event_value: Variant in result.get("events", []):
		if typeof(event_value) != TYPE_DICTIONARY:
			continue
		var event: Dictionary = event_value
		var kind := String(event.get("kind", ""))
		_event_counts[kind] = int(_event_counts.get(kind, 0)) + 1
		if kind in ["hit", "blocked"] and String(event.get("damage_element", "neutral")) != "neutral":
			_elemental_hit_records.append({
				"capture_seconds": roundf(_elapsed_seconds * 1000.0) / 1000.0,
				"battle_id": String(_state.get("battle_id", "")),
				"combat_tick": int(event.get("tick", _state.get("combat_tick", -1))),
				"attacker_id": String(event.get("attacker_id", "")),
				"target_id": String(event.get("target_id", "")),
				"damage": int(event.get("damage", 0)),
				"damage_element": String(event.get("damage_element", "")),
				"element_resist_bp": int(event.get("element_resist_bp", 0)),
				"element_factor_bp": int(event.get("element_factor_bp", 0)),
				"flat_damage_reduction": int(event.get("flat_damage_reduction", 0)),
				"critical": bool(event.get("critical", false)),
				"critical_multiplier_bp": int(event.get("critical_multiplier_bp", 0)),
				"source": event.get("source", {}),
			})
		if kind == "hit" and bool(event.get("critical", false)):
			_critical_records.append({
				"capture_seconds": roundf(_elapsed_seconds * 1000.0) / 1000.0,
				"combat_tick": int(event.get("combat_tick", _state.get("combat_tick", -1))),
				"actor_id": String(event.get("attacker_id", event.get("actor_id", ""))),
				"target_id": String(event.get("target_id", "")),
				"damage": int(event.get("damage", 0)),
				"critical_multiplier_bp": int(event.get("critical_multiplier_bp", 0)),
				"critical_passive_id": String(event.get("critical_passive_id", "")),
			})
	if not _errors.is_empty():
		_finish(false, "a reducer error occurred")


func _cooldown_remaining(actor: Dictionary, skill_id: String) -> int:
	for value: Variant in actor.get("deck_state", {}).get("skill_cooldown_windows", []):
		var entry := String(value).split("|")
		if entry.size() == 2 and entry[0] == skill_id:
			return int(entry[1])
	return 0


func _can_basic_attack(actor_id: String) -> bool:
	return _distance(actor_id, _opponent(actor_id)) == 1


func _target_has_jingang_status() -> bool:
	var target: Dictionary = _state.get("actors", {}).get(RIVAL_ID, {})
	return (target.get("source_status_ids", []) as Array).has(JINGANG_STATUS_ID)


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
		"ok": ok and _errors.is_empty() and _capture_count > 0,
		"reason": reason,
		"candidate_only": true,
		"canonical_world_mutation": false,
		"capture_method": "Godot in-game ViewportTexture sampled from a detached B01 presentation scene",
		"simulation_method": "RtBattleStep stepped at the 60 Hz physics callback; presentation refresh follows reducer results",
		"wall_capture_seconds": roundf(_elapsed_seconds * 1000.0) / 1000.0,
		"capture_sample_rate": "one Godot viewport frame every four physics frames (nominally 15 fps)",
		"capture_frame_count": _capture_count,
		"capture_frame_size": [get_viewport_rect().size.x, get_viewport_rect().size.y],
		"capture_frame_directory": _frame_directory,
		"last_combat_tick": int(_state.get("combat_tick", -1)),
		"scenario_records": _scenario_records,
		"event_counts": _event_counts,
		"critical_records": _critical_records,
		"elemental_hit_records": _elemental_hit_records,
		"command_records": _command_records,
		"errors": _errors,
		"limitations": [
			"The playback script selects cards and commits commands; this is scripted detached evidence, not an ordinary-input or balance playtest.",
			"The rival is a synthetic target carrying the exact source status in one scenario; it is not a full source boss build.",
			"Benlei thunder, Jin'gang signed thunder resistance and static flat reduction are opt-in candidate mappings; dynamic control toughness and the complete boss setup remain unmapped.",
			"No source cell portals, inner walls, world entry, canonical save, settlement or reward path is exercised.",
			"Candidate card timing and 40/35 poise remain unvalidated tuning values.",
		],
	}
	var file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if file == null:
		push_error("Could not save B01 one-shot capture report: " + REPORT_PATH)
	else:
		file.store_string(JSON.stringify(report, "\t") + "\n")
		file.close()
	print("B01_ONESHOT_WALKTHROUGH_CAPTURE " + JSON.stringify(report))
	var marker := Node.new()
	marker.name = "B01OneShotCaptureDone"
	add_child(marker)
