extends Node
## Scripted in-game evidence for the detached B01 source-turn candidates.

const OUTPUT_DIR := "res://reports/next_stage/b01/source_turn_effects_walkthrough_20261008"
const OUTPUT_REPORT := OUTPUT_DIR + "/capture_report.json"
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1"
const SCENARIO_ID := "rt.scenario.b01_jingang_source_statline_detached"
const TOUGHNESS_BATTLE_ID := "rt.battle.b01_toughness_attempts_test"
const TURN_BATTLE_ID := "rt.battle.b01_source_turn_boundary_test"
const PLAYER_ID := "world_player"
const BOSS_ID := "world_boss_jingang"
const WORLD_SEED := 71902
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const CoreReducer = preload("res://core/reducer.gd")
const RtSkillDefScript = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")

var _session: RtBattleSession
var _content: Dictionary
var _skill: RtSkillDef
var _capture_records: Array[Dictionary] = []
var _control_records: Array[Dictionary] = []
var _turn_records: Array[Dictionary] = []
var _errors: Array[String] = []


func _ready() -> void:
	call_deferred("_run_capture")


func _run_capture() -> void:
	var started_msec := Time.get_ticks_msec()
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(OUTPUT_DIR))
	_session = get_parent().get_node_or_null("Playtest") as RtBattleSession
	if _session == null:
		_finish(started_msec, "detached RT battle presentation was not found")
		return
	_session.set_process(false)
	_session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	var loaded: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	if typeof(loaded) != TYPE_DICTIONARY:
		_finish(started_msec, "detached B01 fixture did not load")
		return
	_content = loaded
	_skill = _build_leiyin_effect_probe()
	if _skill == null:
		_finish(started_msec, "source Leiyin effect probe did not parse")
		return

	var state := _new_action_state(TOUGHNESS_BATTLE_ID)
	if state.is_empty():
		_finish(started_msec, "detached Jin'gang candidate did not initialize")
		return
	_set_live_state(state)
	_set_evidence("Detached B01 source-turn candidate",
		"Open 3x3 fixture; scripted detached test; source geometry remains blocked.",
		"B01 CANDIDATE  •  30 TICKS/TURN  •  SEED 71902")
	await _capture("source_turn_opening.png", "opening candidate state", state)
	for attempt_index in range(3):
		var attempt := _resolve_source_stun_attempt(state, attempt_index)
		if not bool(attempt.get("ok", false)):
			_finish(started_msec, String(attempt.get("diagnostic", "source stun attempt failed")))
			return
		state = attempt["state"]
		var attempt_event: Dictionary = attempt["attempt_event"]
		var resolved_event: Dictionary = attempt["resolved_event"]
		_control_records.append({
			"attempt": attempt_index + 1,
			"tick": int(attempt_event.get("tick", -1)),
			"chance_bp": int(resolved_event.get("chance_bp", 0)),
			"chance_passed": bool(resolved_event.get("chance_passed", false)),
			"meter_before": int(attempt_event.get("meter_before", -1)),
			"gain": int(attempt_event.get("gain", 0)),
			"meter_after": int(attempt_event.get("meter_after", -1)),
			"threshold": int(attempt_event.get("threshold", -1)),
			"accepted": bool(attempt_event.get("accepted_by_source_profile", false)),
			"effect_applied": bool(resolved_event.get("applied", false)),
		})
		var meter := int(state["actors"][BOSS_ID].get("control_toughness_meter", -1))
		var title := "Leiyin effect attempt %d / 3" % (attempt_index + 1)
		var line := "Source chance 9500/10000 • meter %d / 100 • %s" % [meter,
			"control accepted; meter resets" if bool(attempt_event.get("accepted_by_source_profile", false))
			else "control resisted below threshold"]
		var hud_line := "B01 LEIYIN %d  •  METER %d/100  •  %s" % [attempt_index + 1, meter,
			"ACCEPTED / RESET" if bool(attempt_event.get("accepted_by_source_profile", false))
			else "RESISTED"]
		_set_live_state(state)
		_set_evidence(title, line, hud_line)
		await _capture("control_attempt_%d.png" % (attempt_index + 1), title, state)
		state = _finish_source_stun_attempt(state)
		if state.is_empty():
			_finish(started_msec, "source stun recovery step failed")
			return

	state = _new_action_state(TURN_BATTLE_ID)
	if state.is_empty():
		_finish(started_msec, "source-turn boundary candidate did not initialize")
		return
	state["combat_tick"] = 30
	state["next_draft_tick"] = 600
	state["actors"][PLAYER_ID]["stats"]["qi"] = 10
	state["actors"][BOSS_ID]["stats"]["qi"] = 10
	state["actors"][BOSS_ID]["control_toughness_meter"] = 35
	var first_turn := _step(state)
	if not bool(first_turn.get("ok", false)):
		_finish(started_msec, String(first_turn.get("diagnostic", "tick 30 source-turn step failed")))
		return
	state = first_turn["state"]
	var first_turn_record := _turn_summary(state, first_turn.get("events", []), 30)
	_turn_records.append(first_turn_record)
	_set_live_state(state)
	_set_evidence("Source-turn boundary at tick 30",
		"Chen Yu Qi 10 to 16; Jin'gang Qi 10 to 14; toughness 35 to 20.",
		"B01 T30  •  QI +6/+4  •  METER 35->20 (-15)")
	await _capture("source_turn_tick_30.png", "tick 30 Qi regeneration and toughness decay", state)

	while int(state["combat_tick"]) < 60:
		var between_turns := _step(state)
		if not bool(between_turns.get("ok", false)):
			_finish(started_msec, "between-turn action tick failed")
			return
		state = between_turns["state"]
	var second_turn := _step(state)
	if not bool(second_turn.get("ok", false)):
		_finish(started_msec, "tick 60 source-turn step failed")
		return
	state = second_turn["state"]
	_turn_records.append(_turn_summary(state, second_turn.get("events", []), 60))
	_set_live_state(state)
	_set_evidence("Source-turn boundary at tick 60",
		"Chen Yu Qi 16 to 22; Jin'gang Qi 14 to 18; toughness 20 to 5.",
		"B01 T60  •  QI +6/+4  •  METER 20->5 (-15)")
	await _capture("source_turn_tick_60.png", "tick 60 repeats the selected cadence", state)

	var draft_state := _new_action_state("rt.battle.b01_source_turn_draft_boundary_test")
	if draft_state.is_empty():
		_finish(started_msec, "boundary draft candidate did not initialize")
		return
	draft_state["combat_tick"] = 30
	draft_state["next_draft_tick"] = 30
	draft_state["actors"][PLAYER_ID]["stats"]["qi"] = 10
	draft_state["actors"][BOSS_ID]["stats"]["qi"] = 10
	draft_state["actors"][BOSS_ID]["control_toughness_meter"] = 35
	for actor_id_value in draft_state["actors"]:
		var actor_id := String(actor_id_value)
		var deck_state: Dictionary = draft_state["actors"][actor_id]["deck_state"]
		deck_state["draw"].append_array(deck_state["candidates"])
		deck_state["candidates"] = []
	var boundary_draft := _step(draft_state)
	if not bool(boundary_draft.get("ok", false)) \
			or String(boundary_draft["state"].get("phase", "")) != "draft":
		_finish(started_msec, "source-turn effects did not precede the boundary draft")
		return
	draft_state = boundary_draft["state"]
	var draft_summary := _turn_summary(draft_state, boundary_draft.get("events", []), 30)
	_turn_records.append({"tick": 30, "before_draft": draft_summary,
		"phase_after_step": String(draft_state["phase"])})
	_set_live_state(draft_state)
	_set_evidence("Tick 30 source effects resolve before the draft",
		"The source-turn update applies first, then the reducer opens the next candidate draft.",
		"B01 T30  •  QI +6/+4 / METER -15  •  BEFORE DRAFT")
	await _capture("source_turn_before_draft.png", "turn effects precede draft opening", draft_state)
	_finish(started_msec, "")


func _new_action_state(battle_id: String) -> Dictionary:
	var begun: Variant = BattleFactory.begin(_content, SCENARIO_ID, battle_id, WORLD_SEED)
	if typeof(begun) != TYPE_DICTIONARY:
		return {}
	var state: Dictionary = begun
	state["phase"] = "action"
	state["draft_pending_actors"] = []
	state["next_draft_tick"] = 600
	for actor_id_value in state.get("actors", {}):
		var actor_id := String(actor_id_value)
		state["actors"][actor_id]["control_mode"] = "manual"
	return state


func _build_leiyin_effect_probe() -> RtSkillDef:
	var ruleset: RtRulesetDef = _content.get("rulesets", {}).get("rt.ruleset.b01_oneshot_detached_v1")
	if ruleset == null:
		return null
	return RtSkillDefScript.from_dict({
		"schema_version": 3, "id": "rt.skill.b01_source_turn_leiyin_effect_probe",
		"display_name": "Leiyin source-effect probe", "action_kind": "attack",
		"qi_cost": 0, "cooldown_action_windows": 0, "startup_ticks": 1,
		"active_ticks": 1, "recovery_ticks": 0, "counter_window": [], "can_counter": false,
		"damage": 0, "poise_damage": 0, "shape": "single_adjacent", "range_cells": 1,
		"rarity": "standard", "accuracy_mod_bp": 10000,
		"effects": [{"kind": "stun", "duration_ticks": 60, "chance_bp": 9500}],
	}, ruleset)


func _resolve_source_stun_attempt(state: Dictionary, attempt_index: int) -> Dictionary:
	var start_tick := int(state["combat_tick"])
	var started := ActionRules.start_skill_deltas(state, PLAYER_ID, BOSS_ID,
		"source_stun_%d" % attempt_index, _skill)
	if started.get("deltas", []).is_empty():
		return {"ok": false, "diagnostic": String(started.get("diagnostic", "Leiyin probe did not start"))}
	state = CoreReducer.apply(state, started["deltas"])
	var active := ActionRules.advance_phases(state, start_tick + 1)
	state = CoreReducer.apply(state, active.get("deltas", []))
	var hit := HitRules.resolve_tick(state, start_tick + 1)
	if not bool(hit.get("ok", false)):
		return {"ok": false, "diagnostic": String(hit.get("diagnostic", "Leiyin probe hit failed"))}
	state = hit["state"]
	var attempt_event := _find_event(hit.get("events", []), "control_toughness_attempt", BOSS_ID)
	var resolved_event := _find_event(hit.get("events", []), "skill_effect_resolved", BOSS_ID)
	if attempt_event.is_empty() or resolved_event.is_empty() \
			or not bool(resolved_event.get("chance_passed", false)):
		return {"ok": false, "diagnostic": "fixed-seed source stun chance did not reach the toughness gate"}
	return {"ok": true, "state": state,
		"attempt_event": attempt_event, "resolved_event": resolved_event}


func _finish_source_stun_attempt(state: Dictionary) -> Dictionary:
	var recovery := ActionRules.advance_phases(state, int(state["combat_tick"]) + 2)
	state = CoreReducer.apply(state, recovery.get("deltas", []))
	if state.is_empty():
		return {}
	state["combat_tick"] = int(state["combat_tick"]) + 2
	_set_live_state(state)
	return state


func _step(state: Dictionary) -> Dictionary:
	var result: Dictionary = BattleStep.step(state, [])
	if not bool(result.get("ok", false)):
		return {"ok": false, "diagnostic": str(result.get("diagnostics", []))}
	return result


func _turn_summary(state: Dictionary, events: Array, tick: int) -> Dictionary:
	var player: Dictionary = state["actors"][PLAYER_ID]
	var boss: Dictionary = state["actors"][BOSS_ID]
	return {
		"tick": tick,
		"chen_yu_qi": int(player["stats"]["qi"]),
		"chen_yu_regen": _event_amount(events, "qi_regenerated", PLAYER_ID),
		"jingang_qi": int(boss["stats"]["qi"]),
		"jingang_regen": _event_amount(events, "qi_regenerated", BOSS_ID),
		"jingang_meter": int(boss.get("control_toughness_meter", -1)),
		"meter_decay": _event_amount(events, "control_toughness_decayed", BOSS_ID),
		"phase": String(state["phase"]),
	}


func _event_amount(events: Array, kind: String, actor_id: String) -> int:
	for event_value: Variant in events:
		if typeof(event_value) != TYPE_DICTIONARY:
			continue
		var event: Dictionary = event_value
		if String(event.get("kind", "")) == kind \
				and String(event.get("actor_id", "")) == actor_id:
			return int(event.get("amount", event.get("decay", 0)))
	return 0


func _find_event(events: Array, kind: String, actor_id: String) -> Dictionary:
	for event_value: Variant in events:
		if typeof(event_value) == TYPE_DICTIONARY:
			var event: Dictionary = event_value
			if String(event.get("kind", "")) == kind \
					and String(event.get("actor_id", event.get("target_id", ""))) == actor_id:
				return event
	return {}


func _set_live_state(state: Dictionary) -> void:
	if _session == null:
		return
	_session.state = state
	_session._refresh()


func _set_evidence(title: String, detail: String, hud_text: String = "") -> void:
	if _session == null:
		return
	_session.status_label.text = hud_text if not hud_text.is_empty() else "B01 DETACHED CANDIDATE  •  " + title
	_session.objective_label.text = detail
	_session.compact_info.text = ""


func _capture(filename: String, stage: String, state: Dictionary) -> void:
	await get_tree().process_frame
	await RenderingServer.frame_post_draw
	var image := get_viewport().get_texture().get_image()
	if image == null or image.get_width() != 1280 or image.get_height() != 720:
		_errors.append("Godot viewport capture was not 1280x720 at %s" % stage)
		return
	var relative_path := OUTPUT_DIR + "/" + filename
	var absolute_path := ProjectSettings.globalize_path(relative_path)
	var save_error := image.save_png(absolute_path)
	if save_error != OK:
		_errors.append("Godot viewport capture failed at %s: %s" % [stage, error_string(save_error)])
		return
	_capture_records.append({
		"file": relative_path.trim_prefix("res://"),
		"stage": stage,
		"tick": int(state.get("combat_tick", -1)),
		"phase": String(state.get("phase", "")),
		"resolution": [image.get_width(), image.get_height()],
		"sha256": _sha256(absolute_path),
	})
	print("B01 source-turn in-game viewport captured: %s (%s; tick=%d)" % [
		relative_path, stage, int(state.get("combat_tick", -1))])


func _finish(started_msec: int, error: String) -> void:
	if not error.is_empty():
		_errors.append(error)
	var output_path := ProjectSettings.globalize_path(OUTPUT_REPORT)
	var report := {
		"schema": "jianghu.b01.source_turn_effects_capture.v1",
		"engine": Engine.get_version_info(),
		"candidate_only": true,
		"capture_method": "Godot game-side ViewportTexture",
		"simulation": "RtBattleFactory.begin, ActionRules.start_skill_deltas, HitRules.resolve_tick, RtBattleStep.step",
		"scenario_id": SCENARIO_ID,
		"world_seed": WORLD_SEED,
		"legacy_turn_ticks": 30,
		"control_source_skill": {
			"source_skill_id": "skill.fist.leiyin_quan",
			"chance_bp": 9500,
			"duration_ticks": 60,
			"probe_note": "Effect-only probe uses 0 Qi cost, zero damage, and no cooldown; it demonstrates the mapped source chance and control-toughness gate, not the complete Leiyin card profile.",
		},
		"control_attempts": _control_records,
		"source_turns": _turn_records,
		"captures": _capture_records,
		"limitations": [
			"Scripted detached candidate trace; not human input, balance, or a full source build playtest.",
			"The open 3x3 fixture is not source arena geometry. Portal endpoints and inner walls remain blocked.",
			"No world battle entry, canonical save/resume, settlement, or reward path ran.",
			"B01 world entry and B02 remain closed.",
		],
		"elapsed_seconds": (Time.get_ticks_msec() - started_msec) / 1000.0,
		"errors": _errors,
	}
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(OUTPUT_DIR))
	var file := FileAccess.open(output_path, FileAccess.WRITE)
	if file != null:
		file.store_string(JSON.stringify(report, "\t") + "\n")
	print(JSON.stringify(report, "\t"))
	get_tree().quit(1 if not _errors.is_empty() else 0)


func _sha256(path: String) -> String:
	var context := HashingContext.new()
	if context.start(HashingContext.HASH_SHA256) != OK:
		return ""
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	while not file.eof_reached():
		var block := file.get_buffer(1024 * 1024)
		if block.is_empty():
			break
		context.update(block)
	return context.finish().hex_encode()
