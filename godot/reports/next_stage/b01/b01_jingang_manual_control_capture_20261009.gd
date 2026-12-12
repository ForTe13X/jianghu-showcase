extends Control
## Captures every tick of the fixed-seed manual-command Leiyin control-build duel.

const CAPTURE_DIR := "res://reports/next_stage/b01/manual_jingang_control_viewport_20261009"
const FRAME_DIR := "user://b01_manual_jingang_control_line_20261009_retry4"
const REPORT_PATH := CAPTURE_DIR + "/capture_report.json"
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1"
const SCENARIO_ID := "rt.scenario.b01_jingang_leiyin_candidate_v1"
const BATTLE_ID := "rt.battle.b01_jingang_manual_control_71905"
const SEED := 71905
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const PLAYER_ID := "world_player"
const BOSS_ID := "world_boss_jingang"
const LEIYIN_ID := "rt.skill.world_candidate_leiyin_quan"
const SOURCE_PATHS: Array[String] = [
	"res://reports/next_stage/b01/b01_jingang_manual_control_capture_20261009.gd",
	"res://reports/next_stage/b01/b01_jingang_manual_control_capture_20261009.tscn",
	"res://tests/unit/test_rt_b01_jingang_leiyin_detached_duel.gd",
	"res://tests/unit/test_rt_b01_jingang_leiyin_contact.gd",
	"res://tests/unit/test_rt_b01_jingang_source_statline.gd",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/rulesets.json",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/skills.json",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/decks.json",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/scenarios.json",
	"res://labs/combat_rt_lab/presentation/battle_session.gd",
	"res://labs/combat_rt_lab/runtime/rt_content_loader.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_factory.gd",
	"res://labs/combat_rt_lab/runtime/snapshot_codec.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_step.gd",
	"res://labs/combat_rt_lab/runtime/action_rules.gd",
	"res://labs/combat_rt_lab/runtime/hit_rules.gd",
]

var _frame_index := 0
var _capture_failure := ""
var _keyframes: Array[Dictionary] = []
var _event_counts := {"action_started": 0, "hit": 0, "miss": 0,
	"control_toughness_attempt": 0, "skill_effect_resolved": 0,
	"qi_regenerated": 0, "control_toughness_decayed": 0}
var _player_commands := {"draft_commit": 0, "play_prepared": 0,
	"basic_attack": 0, "discard_prepared": 0}
var _damage_by_attacker := {PLAYER_ID: 0, BOSS_ID: 0}
var _control_attempts: Array[Dictionary] = []
var _first_action_captured := false
var _midpoint_captured := false


func _ready() -> void:
	call_deferred("_run_capture")


func _run_capture() -> void:
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(CAPTURE_DIR))
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(FRAME_DIR))
	var session := get_node_or_null("Playtest") as RtBattleSession
	if session == null or session.state.is_empty():
		_finish({"success": false, "errors": ["detached manual Leiyin session is missing"]})
		return
	session.set_process(false)
	session.set_physics_process(false)
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	if typeof(content) != TYPE_DICTIONARY:
		_finish({"success": false, "errors": ["pinned manual Leiyin content failed to load"]})
		return
	var fresh_state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, SEED)
	if typeof(fresh_state) != TYPE_DICTIONARY:
		_finish({"success": false, "errors": ["pinned manual Leiyin state failed to initialize"]})
		return
	session.state = fresh_state
	var recording := SnapshotCodec.begin(session.state)
	if not bool(recording.get("ok", false)):
		_finish({"success": false, "errors": ["pinned manual Leiyin transcript failed to initialize"]})
		return
	session.replay_transcript = recording["transcript"]
	session._refresh()
	await get_tree().process_frame
	await get_tree().process_frame
	if String(session.state.get("battle_id", "")) != BATTLE_ID \
			or String(session.state.get("scenario_id", "")) != SCENARIO_ID \
			or String(session.state.get("phase", "")) != "draft":
		_finish({"success": false, "errors": ["fixed-seed manual Leiyin candidate draft did not initialize"]})
		return
	var opening_state: Dictionary = session.state
	var player_copies := _copies_by_skill(opening_state["actors"][PLAYER_ID])
	var boss_copies := _copies_by_skill(opening_state["actors"][BOSS_ID])
	if int(player_copies.get(LEIYIN_ID, 0)) != 2 or player_copies.size() != 4 \
			or boss_copies.size() != 1 or int(boss_copies.values()[0]) != 2:
		_finish({"success": false, "errors": ["the detached source decks do not match the selected two-copy policy"]})
		return
	if String(opening_state["actors"][PLAYER_ID].get("control_mode", "")) != "manual" \
			or String(opening_state["actors"][BOSS_ID].get("control_mode", "")) != "npc":
		_finish({"success": false, "errors": ["manual player / NPC boss roles do not match the route"]})
		return
	if not await _capture_frame(session, "Manual-command draft • seed 71905", "draft", true):
		return
	var opening_commands := _manual_control_draft_commands(session.state, "opening")
	_count_player_commands(opening_commands)
	var drafted := session._run_recorded_step(opening_commands)
	if not bool(drafted.get("ok", false)):
		_finish({"success": false, "errors": drafted.get("diagnostics", [])})
		return
	session.state = drafted["state"]
	if String(session.state.get("phase", "")) != "action":
		_finish({"success": false, "errors": ["opening draft did not reach action phase"]})
		return
	if not await _capture_frame(session, "Manual commands • Leiyin priority", "action_start", false):
		return
	var tick_limit := int(session.state.get("combat_tick_limit", 0))
	var start_state_hash := StateHash.of(session.state)
	for _tick_index in tick_limit:
		if not String(session.state.get("terminal_result", "")).is_empty():
			break
		var commands: Array[Dictionary] = []
		if String(session.state.get("phase", "")) == "draft":
			commands = _manual_control_draft_commands(session.state, "periodic")
			if commands.is_empty():
				_finish({"success": false, "errors": ["periodic draft had no pending actor"]})
				return
		else:
			var player_command := _manual_control_player_command(session.state)
			if not player_command.is_empty():
				commands.append(player_command)
		_count_player_commands(commands)
		var stepped := session._run_recorded_step(commands)
		if not bool(stepped.get("ok", false)):
			_finish({"success": false, "errors": stepped.get("diagnostics", [])})
			return
		session.state = stepped["state"]
		var keyframe := ""
		var overlay := "MANUAL-COMMAND DUEL • RT TICK %d" % int(session.state["combat_tick"])
		for event_value in stepped.get("events", []):
			if typeof(event_value) != TYPE_DICTIONARY:
				continue
			var event: Dictionary = event_value
			var kind := String(event.get("kind", ""))
			if _event_counts.has(kind):
				_event_counts[kind] = int(_event_counts[kind]) + 1
			if kind == "hit":
				var attacker_id := String(event.get("attacker_id", ""))
				if _damage_by_attacker.has(attacker_id):
					_damage_by_attacker[attacker_id] = int(_damage_by_attacker[attacker_id]) \
						+ int(event.get("damage", 0))
			if kind == "control_toughness_attempt":
				var attempt := {"tick": int(event.get("tick", -1)),
					"meter_before": int(event.get("meter_before", -1)),
					"gain": int(event.get("gain", -1)),
					"meter_after": int(event.get("meter_after", -1)),
					"threshold": int(event.get("threshold", -1)),
					"accepted": bool(event.get("accepted_by_source_profile", false))}
				_control_attempts.append(attempt)
				if _control_attempts.size() <= 7:
					var attempt_names := ["", "first_control_attempt",
						"second_control_attempt", "third_control_attempt",
						"fourth_control_attempt", "fifth_control_attempt",
						"sixth_control_attempt", "seventh_control_attempt"]
					keyframe = String(attempt_names[_control_attempts.size()])
					overlay = "LEIYIN ATTEMPT %d • %d / %d" % [_control_attempts.size(),
						int(attempt["meter_after"]), int(attempt["threshold"])]
			elif kind == "qi_regenerated" and int(event.get("tick", -1)) == 30:
				keyframe = "source_turn_30_boundary"
				overlay = "SOURCE TURN 30 • QI REGEN"
			elif kind == "control_toughness_decayed" and int(event.get("tick", -1)) == 30:
				keyframe = "source_turn_30_boundary"
				overlay = "SOURCE TURN 30 • QI + TOUGHNESS DECAY"
			elif kind == "skill_effect_resolved" and String(event.get("effect_kind", "")) == "stun":
				if bool(event.get("applied", false)):
					overlay = "STUN APPLIED • TICK %d" % int(event.get("tick", -1))
		if not _first_action_captured and int(_event_counts["action_started"]) > 0:
			_first_action_captured = true
			if keyframe.is_empty():
				keyframe = "first_action"
		if not _midpoint_captured and int(session.state.get("combat_tick", 0)) >= 1400:
			_midpoint_captured = true
			keyframe = "midpoint"
		if not String(session.state.get("terminal_result", "")).is_empty():
			keyframe = "terminal"
			overlay = "%s • TICK %d" % [String(session.state["terminal_result"]).to_upper(),
				int(session.state["combat_tick"])]
		if not await _capture_frame(session, overlay, keyframe, false):
			return
	var terminal := String(session.state.get("terminal_result", ""))
	var final_hash := StateHash.of(session.state)
	var player_final: Dictionary = session.state["actors"][PLAYER_ID]
	var boss_final: Dictionary = session.state["actors"][BOSS_ID]
	var trace_summary := {"terminal": terminal, "tick": int(session.state.get("combat_tick", -1)),
		"player_hp": int(player_final["stats"]["hp"]),
		"boss_hp": int(boss_final["stats"]["hp"]),
		"control_attempts": _control_attempts.size(), "player_commands": _player_commands,
		"events": _event_counts, "final_state_hash": final_hash}
	if terminal.is_empty() or final_hash.is_empty():
		_finish({"success": false, "errors": ["the manual duel did not produce a terminal state hash"]})
		return
	if int(session.state["combat_tick"]) != 3317 or terminal != "defeat" \
			or int(player_final["stats"]["hp"]) != 0 or int(boss_final["stats"]["hp"]) != 167 \
			or _control_attempts.size() != 7 \
			or String(player_final.get("control_mode", "")) != "manual" \
			or String(boss_final.get("control_mode", "")) != "npc" \
			or final_hash != "cecdfdd0d373c7e15f422796e2d2298a04155f1a29de1ff728ce86a6e06c2376":
		_finish({"success": false, "errors": ["viewport manual trace diverged from the reducer playtest result"],
			"trace": trace_summary})
		return
	var frames_path := ProjectSettings.globalize_path(FRAME_DIR)
	_finish({
		"schema": "jianghu.b01.manual_leiyin_control_line_capture.v1",
		"success": true,
		"captured_date": "2026-10-09",
		"execution_mode": "Godot 4.6.2 live game ViewportTexture per RT tick",
		"candidate_only": true,
		"scenario_id": SCENARIO_ID,
		"battle_id": BATTLE_ID,
		"seed": SEED,
		"source_topology_gate": "blocked_pending_authoritative_portal_endpoints_and_inner_wall_geometry",
		"player_control": "manual",
		"boss_control": "npc",
		"deck_copies_per_unique_source_skill": 2,
		"source_turn_policy": {"ticks_per_legacy_turn": 30,
			"owner_selected_candidate_mapping": true,
			"player_qi_regen": int(opening_state["actors"][PLAYER_ID].get("qi_regen_per_legacy_turn", -1)),
			"boss_qi_regen": int(opening_state["actors"][BOSS_ID].get("qi_regen_per_legacy_turn", -1)),
			"boss_toughness_profile": opening_state["actors"][BOSS_ID].get("control_toughness_profile", {}),
			"verified_same_boundary_runtime_test": "test_source_turn_qi_and_control_toughness_decay_follow_30_tick_candidate"},
		"result": {"terminal": terminal, "tick": int(session.state["combat_tick"]),
			"player_hp": int(player_final["stats"]["hp"]),
			"boss_hp": int(boss_final["stats"]["hp"]),
			"boss_max_hp": int(boss_final["stats"]["hp_max"]),
			"event_counts": _event_counts,
			"player_commands": _player_commands,
			"damage_by_attacker": _damage_by_attacker,
			"control_attempts": _control_attempts,
			"start_state_hash": start_state_hash,
			"final_state_hash": final_hash},
		"viewport_recording": {"raw_frame_directory": frames_path,
			"frame_pattern": "frame_%05d.jpg", "frame_rate": 30,
			"frames_per_simulation_tick": 1, "frame_count": _frame_index,
			"duration_at_30fps_seconds": snappedf(float(_frame_index) / 30.0, 0.001)},
		"keyframes": _keyframes,
		"source_sha256": _source_hashes(),
		"limits": [
			"Commands are generated by a deterministic test route; this is not ordinary keyboard/controller input or a human-input playtest.",
			"Chen Yu is defeated at tick 3317 with Jin'gang at 167/280 HP; the result does not establish player-controlled balance.",
			"The seven chance-passing Leiyin attempts add 40 each but are separated by source-turn decay; none reaches the 100 threshold in this trace.",
			"The 30-tick Qi and toughness cadence, candidate deck, action timing, poise and open board are starting tunings, not source arena or global turn rules.",
			"B01 world entry and B02 remain closed pending authoritative portal endpoints and inner-wall geometry."
		]
	})


func _capture_frame(session: RtBattleSession, overlay: String, keyframe_name: String,
		is_draft: bool) -> bool:
	var caption := get_node_or_null("CaptureCaption") as Label
	var backing := get_node_or_null("CaptureCaptionBacking") as ColorRect
	if caption == null or backing == null:
		backing = ColorRect.new()
		backing.name = "CaptureCaptionBacking"
		backing.color = Color(0.035, 0.04, 0.035, 0.94)
		backing.mouse_filter = Control.MOUSE_FILTER_IGNORE
		add_child(backing)
		caption = Label.new()
		caption.name = "CaptureCaption"
		caption.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		caption.add_theme_color_override("font_color", Color(0.9, 0.96, 0.9))
		add_child(caption)
	if is_draft:
		backing.position = Vector2(14.0, 258.0)
		backing.size = Vector2(310.0, 52.0)
		caption.position = backing.position + Vector2(6.0, 4.0)
		caption.size = backing.size - Vector2(12.0, 8.0)
		caption.add_theme_font_size_override("font_size", 9)
	else:
		backing.position = Vector2(462.0, 116.0)
		backing.size = Vector2(170.0, 84.0)
		caption.position = backing.position + Vector2(6.0, 4.0)
		caption.size = backing.size - Vector2(12.0, 8.0)
		caption.add_theme_font_size_override("font_size", 8)
	var player: Dictionary = session.state["actors"][PLAYER_ID]
	var boss: Dictionary = session.state["actors"][BOSS_ID]
	caption.text = "%s\nChen Yu %d / %d\nJin'gang %d / %d" % [overlay,
		int(player["stats"]["hp"]), int(player["stats"]["hp_max"]),
		int(boss["stats"]["hp"]), int(boss["stats"]["hp_max"])]
	session._refresh()
	await RenderingServer.frame_post_draw
	var image := session.get_viewport().get_texture().get_image()
	var frame_path := "%s/frame_%05d.jpg" % [FRAME_DIR, _frame_index]
	var absolute_frame_path := ProjectSettings.globalize_path(frame_path)
	if image.save_jpg(absolute_frame_path, 0.82) != OK:
		_capture_failure = "could not save viewport frame %d" % _frame_index
		_finish({"success": false, "errors": [_capture_failure]})
		return false
	if not keyframe_name.is_empty():
		var png_path := "%s/%s.png" % [CAPTURE_DIR, keyframe_name]
		if image.save_png(ProjectSettings.globalize_path(png_path)) != OK:
			_capture_failure = "could not save keyframe %s" % keyframe_name
			_finish({"success": false, "errors": [_capture_failure]})
			return false
		_keyframes.append({"name": keyframe_name, "tick": int(session.state["combat_tick"]),
			"path": png_path.trim_prefix("res://"), "sha256": _sha256(png_path),
			"resolution": [image.get_width(), image.get_height()], "overlay": overlay})
	_frame_index += 1
	return true


func _manual_control_draft_commands(state: Dictionary, _request_prefix: String) -> Array[Dictionary]:
	var commands: Array[Dictionary] = []
	for actor_id_value in state.get("draft_pending_actors", []):
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var deck_state: Dictionary = actor["deck_state"]
		var candidates: Array = deck_state.get("candidates", [])
		var skill_by_instance: Dictionary = deck_state.get("skill_by_instance", {})
		var maximum := mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
		var selected: Array[String] = []
		var selected_skills: Dictionary = {}
		if actor_id == PLAYER_ID:
			for card_id_value in candidates:
				var card_id := String(card_id_value)
				if String(skill_by_instance.get(card_id, "")) == LEIYIN_ID \
						and selected.size() < maximum:
					selected.append(card_id)
		if selected.is_empty():
			for card_id_value in candidates:
				var card_id := String(card_id_value)
				var skill_id := String(skill_by_instance.get(card_id, ""))
				if not selected_skills.has(skill_id) and selected.size() < maximum:
					selected.append(card_id)
					selected_skills[skill_id] = true
		if selected.is_empty() and not candidates.is_empty():
			selected.append(String(candidates[0]))
		commands.append(_manual_command(state, actor_id, "draft_commit",
			{"card_instance_ids": selected}, "b01_manual_control_draft_%s_%d" % [
			actor_id, int(state.get("combat_tick", 0))]))
	return commands


func _count_player_commands(commands: Array[Dictionary]) -> void:
	for command: Dictionary in commands:
		if String(command.get("actor_id", "")) != PLAYER_ID:
			continue
		var command_kind := String(command.get("kind", ""))
		if _player_commands.has(command_kind):
			_player_commands[command_kind] = int(_player_commands[command_kind]) + 1


func _manual_control_player_command(state: Dictionary) -> Dictionary:
	var player: Dictionary = state["actors"][PLAYER_ID]
	var boss: Dictionary = state["actors"][BOSS_ID]
	if bool(player.get("is_downed", false)) or bool(player.get("is_moving", false)) \
			or String(player.get("action_phase", "")) != "idle" \
			or bool(boss.get("is_downed", false)):
		return {}
	var distance := absi(int(boss["cell_x"]) - int(player["cell_x"])) \
		+ absi(int(boss["cell_y"]) - int(player["cell_y"]))
	var deck_state: Dictionary = player["deck_state"]
	var prepared: Array = deck_state.get("prepared", [])
	if not prepared.is_empty():
		var card_id := String(prepared[0])
		var skill_id := String(deck_state["skill_by_instance"].get(card_id, ""))
		var skill: Dictionary = state.get("skills", {}).get(skill_id, {})
		var remaining_cooldown := int(ActionRules._skill_cooldown_remaining(player, skill_id)) \
			if int(skill.get("cooldown_action_windows", 0)) > 0 else 0
		if skill_id == LEIYIN_ID and distance == 1 \
				and int(player["stats"].get("qi", 0)) >= int(skill.get("qi_cost", 0)) \
				and remaining_cooldown == 0:
			return _manual_command(state, PLAYER_ID, "play_prepared",
				{"card_instance_id": card_id, "target_id": BOSS_ID},
				"b01_manual_leiyin_%d" % int(state.get("combat_tick", 0)))
	if distance == 1:
		return _manual_command(state, PLAYER_ID, "basic_attack", {"target_id": BOSS_ID},
			"b01_manual_basic_%d" % int(state.get("combat_tick", 0)))
	return {}


func _copies_by_skill(actor: Dictionary) -> Dictionary:
	var counts: Dictionary = {}
	var skill_by_instance: Dictionary = actor.get("deck_state", {}).get("skill_by_instance", {})
	for instance_id_value in skill_by_instance.keys():
		var skill_id := String(skill_by_instance[instance_id_value])
		counts[skill_id] = int(counts.get(skill_id, 0)) + 1
	return counts


func _manual_command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary,
		request_id: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]), "seq": int(actor["last_command_seq"]) + 1,
		"request_id": request_id, "actor_id": actor_id,
		"source": "manual" if actor_id == PLAYER_ID else "npc",
		"kind": kind, "payload": payload}


func _source_hashes() -> Dictionary:
	var hashes: Dictionary = {}
	for path: String in SOURCE_PATHS:
		hashes[path.trim_prefix("res://")] = _sha256(path)
	return hashes


func _sha256(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	if context.start(HashingContext.HASH_SHA256) != OK:
		file.close()
		return ""
	while not file.eof_reached():
		var block := file.get_buffer(65536)
		if block.is_empty():
			break
		if context.update(block) != OK:
			file.close()
			return ""
	file.close()
	return context.finish().hex_encode().to_lower()


func _finish(report: Dictionary) -> void:
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file != null:
		report_file.store_string(JSON.stringify(report, "\t") + "\n")
	print("B01_JINGANG_MANUAL_CONTROL_CAPTURE " + JSON.stringify(report))
	get_tree().quit(0 if bool(report.get("success", false)) else 1)
