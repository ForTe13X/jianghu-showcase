extends Node
## Exercise the accepted AC-37 and AC-38 traces and render their states in Godot.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const OUTPUT_DIR := "res://reports/next_stage/c01/ac37_38_playback_current_20261008"
const REPORT_PATH := OUTPUT_DIR + "/capture_report.json"
const FOCUSED_GUT_REPORT_PATH := "res://reports/next_stage/c01/c01_acceptance_gut_20261008.json"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const GridRules = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const DeltaReducer = preload("res://core/reducer.gd")
const SkillDefinition = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")

var _captures: Array[Dictionary] = []


func _ready() -> void:
	call_deferred("_capture_acceptance_playback")


func _capture_acceptance_playback() -> void:
	await get_tree().process_frame
	var lab := get_node("../BattleLab") as Control
	if lab == null or not lab.has_method("_refresh"):
		_fail("AC-37/38 playback could not find the C01 battle view")
		return
	lab.paused = true
	lab._tick_clock.clear_debt()
	var output_directory := ProjectSettings.globalize_path(OUTPUT_DIR)
	if DirAccess.make_dir_recursive_absolute(output_directory) != OK:
		_fail("AC-37/38 playback could not create its evidence directory")
		return

	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	if content == null:
		_fail("C01 content failed to load")
		return
	var focused_gut_report: Variant = JSON.parse_string(
		FileAccess.get_file_as_string(FOCUSED_GUT_REPORT_PATH))
	if typeof(focused_gut_report) != TYPE_DICTIONARY \
			or not bool(focused_gut_report.get("success", false)) \
			or int(focused_gut_report.get("assertions_failed", -1)) != 0 \
			or int(focused_gut_report.get("pending", -1)) != 0:
		_fail("Current focused C01 acceptance report is missing or not passing")
		return
	var cell_case := await _capture_cell_reservation(lab, content)
	if not bool(cell_case.get("ok", false)):
		_fail(String(cell_case.get("diagnostic", "AC-37 playback failed")))
		return
	var control_case := await _capture_control_pressure(lab, content)
	if not bool(control_case.get("ok", false)):
		_fail(String(control_case.get("diagnostic", "AC-38 playback failed")))
		return

	var report := {
		"schema_version": 1,
		"evidence_type": "godot_viewport_scripted_ac37_ac38_playback",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"git_head": _git_head(),
		"scene": "res://reports/next_stage/c01/ac37_38_playback_current_20261008/ac37_38_playback_capture.tscn",
		"scenario_id": SCENARIO_ID,
		"ruleset_id": "rt.ruleset.c01_group_decisions",
		"capture_method": "Godot game ViewportTexture saved by this running scene; no desktop capture",
		"viewport_resolution": [get_viewport().size.x, get_viewport().size.y],
		"input_class": "deterministic RtBattleStep and kernel traces; not ordinary human input",
		"focused_gut_evidence": {
			"path": FOCUSED_GUT_REPORT_PATH,
			"base_git_revision": String(focused_gut_report.get("base_git_revision", "")),
			"engine_version": String(focused_gut_report.get("engine_version", "unknown")),
			"tests": int(focused_gut_report.get("tests", 0)),
			"assertions_passed": int(focused_gut_report.get("assertions_passed", 0)),
			"assertions_failed": int(focused_gut_report.get("assertions_failed", -1)),
			"pending": int(focused_gut_report.get("pending", -1)),
			"source_sha256": focused_gut_report.get("source_sha256", {}).duplicate(true)
		},
		"cases": {"AC-37": cell_case, "AC-38": control_case},
		"captures": _captures.duplicate(true),
		"source_sha256": _source_hashes(),
		"limits": [
			"The traces reproduce the corresponding focused rule tests in the isolated C01 lab.",
			"The viewport frames show scripted canonical states; they do not establish ordinary-input usability, independent human observation, or balance.",
			"This evidence does not clear B01 source geometry, world entry, settlement, or B02."
		]
	}
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		_fail("AC-37/38 playback could not write its report")
		return
	report_file.store_string(JSON.stringify(report, "\t"))
	report_file.close()
	print("C01_AC37_38_PLAYBACK " + JSON.stringify(report))
	get_tree().quit(0)


func _capture_cell_reservation(lab: Control, content: Dictionary) -> Dictionary:
	var state: Variant = _begin_battle(content, "rt.battle.c01_ac37_exit_visual", 193)
	if typeof(state) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "AC-37 battle could not start"}
	state = _commit_opening_drafts(state)
	if typeof(state) != TYPE_DICTIONARY or state.is_empty():
		return {"ok": false, "diagnostic": "AC-37 opening draft failed"}
	state["objective"] = "escape"
	state["escape_cells"] = [[2, 4]]
	_quiet_enemies(state)
	_place_actor(state, "hero", [1, 4])
	_place_actor(state, "companion", [3, 4])
	var contested := BattleStep.step(state, [
		_move_command(state, "hero", [2, 4], "claim_exit"),
		_move_command(state, "companion", [2, 4], "claim_exit")])
	if not bool(contested.get("ok", false)):
		return {"ok": false, "diagnostic": String(contested.get("diagnostic", "contested claim failed"))}
	state = contested["state"]
	var contested_summary := _movement_summary(state)
	if not bool(state["actors"]["companion"]["is_moving"]) \
			or bool(state["actors"]["hero"]["is_moving"]):
		return {"ok": false, "diagnostic": "AC-37 same-tick winner differs from the stable actor-ID rule"}
	await _capture_frame(lab, state, "AC-37 · same tick claim · companion holds the exit reservation",
		"ac37_01_contested_claim.png")

	var occupied_capture := false
	var occupied_diagnostic := false
	var escaped_capture := false
	var occupied_summary: Dictionary = {}
	var retry_summary: Dictionary = {}
	var exit_motion_frames: Array[String] = []
	for _index in 120:
		if bool(state["actors"]["companion"]["is_escaped"]):
			escaped_capture = true
			break
		var result: Dictionary = BattleStep.step(state, [])
		if not bool(result.get("ok", false)):
			return {"ok": false, "diagnostic": String(result.get("diagnostic", "exit step failed"))}
		state = result["state"]
		occupied_diagnostic = occupied_diagnostic or result.get("diagnostics", []).has(
			"destination occupied for hero")
		if not occupied_capture and GridRules.occupant_at(state["occupancy"], [2, 4]) == "companion":
			occupied_capture = true
			occupied_summary = _movement_summary(state)
			await _capture_frame(lab, state,
				"AC-37 · exit occupied · hero receives occupied-cell feedback",
				"ac37_02_exit_occupied.png")
		elif not occupied_capture and int(state["combat_tick"]) % 3 == 0:
			var motion: Dictionary = await _capture_frame(lab, state,
				"AC-37 · exit approach · companion advances while hero waits",
				"ac37_exit_motion_%03d.png" % int(state["combat_tick"]))
			if not bool(motion.get("ok", false)):
				return {"ok": false, "diagnostic": String(motion.get("diagnostic", "exit motion capture failed"))}
			exit_motion_frames.append(String(motion["capture"]["file"]))
	if not escaped_capture:
		return {"ok": false, "diagnostic": "companion did not complete the escape in the bounded playback"}
	var after_escape := _movement_summary(state)
	await _capture_frame(lab, state,
		"AC-37 · escape completes · exit occupancy and reservations clear",
		"ac37_03_exit_cleared.png")
	var retry := BattleStep.step(state, [
		_move_command(state, "hero", [2, 4], "retry_exit")])
	if not bool(retry.get("ok", false)):
		return {"ok": false, "diagnostic": String(retry.get("diagnostic", "cleared exit retry failed"))}
	state = retry["state"]
	retry_summary = _movement_summary(state)
	await _capture_frame(lab, state,
		"AC-37 · second actor can reserve the cleared exit",
		"ac37_04_exit_retry.png")

	var corridor_state: Variant = _begin_battle(content, "rt.battle.c01_ac37_corridor_visual", 197)
	if typeof(corridor_state) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "AC-37 corridor battle could not start"}
	corridor_state = _commit_opening_drafts(corridor_state)
	if typeof(corridor_state) != TYPE_DICTIONARY or corridor_state.is_empty():
		return {"ok": false, "diagnostic": "AC-37 corridor opening draft failed"}
	corridor_state["objective"] = "escape"
	corridor_state["escape_cells"] = [[7, 3]]
	var terrain: Array[String] = []
	for y in int(corridor_state["board"]["height"]):
		terrain.append("........" if y == 3 else "########")
	corridor_state["board"]["terrain"] = terrain
	_quiet_enemies(corridor_state)
	_place_actor(corridor_state, "hero", [2, 3])
	_place_actor(corridor_state, "companion", [1, 3])
	var tick := int(corridor_state["combat_tick"])
	var begin_commands: Array[Dictionary] = [
		_move_command(corridor_state, "hero", [3, 3], "lead_corridor"),
		{"schema_version": 1, "battle_id": corridor_state["battle_id"],
			"delivery_tick": tick,
			"seq": int(corridor_state["actors"]["companion"]["last_command_seq"]) + 1,
			"request_id": "ac37_follow_corridor", "actor_id": "companion", "source": "manual",
			"kind": "set_order", "payload": {"order": "follow", "target_id": "hero"}}
	]
	var corridor_begin := BattleStep.step(corridor_state, begin_commands)
	if not bool(corridor_begin.get("ok", false)):
		return {"ok": false, "diagnostic": String(corridor_begin.get("diagnostic", "corridor begin failed"))}
	corridor_state = corridor_begin["state"]
	var companion_moves := 0
	var corridor_capture: Dictionary = {}
	var corridor_motion_frames: Array[String] = []
	for _index in 100:
		if int(corridor_state["actors"]["hero"]["cell_x"]) >= 6:
			break
		var commands: Array[Dictionary] = []
		var hero: Dictionary = corridor_state["actors"]["hero"]
		if not bool(hero["is_moving"]) and int(hero["cell_x"]) < 6:
			commands.append(_move_command(corridor_state,
				"hero", [int(hero["cell_x"]) + 1, 3], "continue_corridor"))
		var result: Dictionary = BattleStep.step(corridor_state, commands)
		if not bool(result.get("ok", false)):
			return {"ok": false, "diagnostic": String(result.get("diagnostic", "corridor step failed"))}
		corridor_state = result["state"]
		for event: Dictionary in result.get("events", []):
			if String(event.get("kind", "")) == "move_started" \
					and String(event.get("actor_id", "")) == "companion":
				companion_moves += 1
		if companion_moves > 0 and corridor_capture.is_empty():
			corridor_capture = _movement_summary(corridor_state)
			var first_follow: Dictionary = await _capture_frame(lab, corridor_state,
				"AC-37 · one-cell corridor · companion advances after the lead vacates cells",
				"ac37_05_corridor_follow.png")
			if not bool(first_follow.get("ok", false)):
				return {"ok": false, "diagnostic": String(first_follow.get("diagnostic", "corridor capture failed"))}
			corridor_motion_frames.append(String(first_follow["capture"]["file"]))
		elif companion_moves > 0 and int(corridor_state["combat_tick"]) % 2 == 0:
			var motion: Dictionary = await _capture_frame(lab, corridor_state,
				"AC-37 · corridor movement · companion follows through the vacated cell",
				"ac37_corridor_motion_%03d.png" % int(corridor_state["combat_tick"]))
			if not bool(motion.get("ok", false)):
				return {"ok": false, "diagnostic": String(motion.get("diagnostic", "corridor motion capture failed"))}
			corridor_motion_frames.append(String(motion["capture"]["file"]))
	if companion_moves == 0:
		return {"ok": false, "diagnostic": "assist follow did not advance through the corridor"}
	var corridor_final_capture: Dictionary = await _capture_frame(lab, corridor_state,
		"AC-37 · corridor complete · hero and companion remain in separate cells",
		"ac37_06_corridor_complete.png")
	if not bool(corridor_final_capture.get("ok", false)):
		return {"ok": false, "diagnostic": String(corridor_final_capture.get("diagnostic", "corridor final capture failed"))}
	var corridor_final := _movement_summary(corridor_state)
	return {"ok": true, "same_tick_claim": contested_summary,
		"occupied_exit": {"summary": occupied_summary,
			"waiting_actor_diagnostic_seen": occupied_diagnostic,
			"winner_occupied_frame_captured": occupied_capture,
			"approach_motion_frames": exit_motion_frames},
		"after_escape": after_escape, "retry_after_escape": retry_summary,
		"corridor_follow": {"companion_move_events": companion_moves,
			"first_follow_frame": corridor_capture,
			"motion_frames": corridor_motion_frames, "final_state": corridor_final}}


func _capture_control_pressure(lab: Control, content: Dictionary) -> Dictionary:
	var state: Variant = _begin_battle(content, "rt.battle.c01_ac38_control_visual", 42)
	if typeof(state) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "AC-38 battle could not start"}
	state = _commit_opening_drafts(state)
	if typeof(state) != TYPE_DICTIONARY or state.is_empty():
		return {"ok": false, "diagnostic": "AC-38 opening draft failed"}
	_place_actor(state, "hero", [4, 4])
	_place_actor(state, "blade", [4, 3])
	_place_actor(state, "archer", [3, 4])
	_place_actor(state, "netter", [5, 4])
	state["actors"]["hero"]["stats"]["poise"] = 1
	state["phase"] = "action"
	var ruleset := content["rulesets"].values()[0] as RtRulesetDef
	var blade_stun: RtSkillDef = _skill(ruleset, "rt.skill.test_pressure_stun_blade", "stun", 8, 1, 0)
	var archer_stun: RtSkillDef = _skill(ruleset, "rt.skill.test_pressure_stun_archer", "stun", 12, 1, 0)
	var net_root: RtSkillDef = _skill(ruleset, "rt.skill.test_pressure_root_netter", "root", 60, 1, 0)
	var blade_followup: RtSkillDef = _skill(ruleset, "rt.skill.test_pressure_root_poise", "root", 60, 2, 1)
	for skill: RtSkillDef in [blade_stun, archer_stun, net_root, blade_followup]:
		if skill == null:
			return {"ok": false, "diagnostic": "AC-38 synthetic playback profile failed to parse"}
	state = _start_skill(state, "blade", "hero", "stun_blade", blade_stun)
	state = _start_skill(state, "archer", "hero", "stun_archer", archer_stun)
	state = _start_skill(state, "netter", "hero", "root_netter", net_root)
	var active: Dictionary = ActionRules.advance_phases(state, 1)
	state = DeltaReducer.apply(state, active["deltas"]) as Dictionary
	var first_hits: Dictionary = HitRules.resolve_tick(state, 1)
	if not bool(first_hits.get("ok", false)):
		return {"ok": false, "diagnostic": String(first_hits.get("diagnostic", "first pressure hits failed"))}
	state = first_hits["state"]
	var accepted_hard_control: Dictionary = {}
	var accepted_root: Dictionary = {}
	for event: Dictionary in first_hits.get("events", []):
		if String(event.get("kind", "")) == "hard_cc_started" \
				and String(event.get("actor_id", "")) == "hero":
			accepted_hard_control = event
		if String(event.get("kind", "")) == "root_started" \
				and String(event.get("actor_id", "")) == "hero":
			accepted_root = event
	await _capture_frame(lab, state,
		"AC-38 · probe tick 1 · longest stun wins while root keeps its own timer",
		"ac38_01_control_applied.png")
	var hard_cc_until := int(state["actors"]["hero"]["hard_cc_until_tick"])
	var root_until := int(state["actors"]["hero"]["root_until_tick"])
	var recovered: Dictionary = ActionRules.advance_phases(state, 13)
	state = DeltaReducer.apply(state, recovered["deltas"]) as Dictionary
	var followup_start := ActionRules.start_skill_deltas(state, "blade", "hero",
		"root_plus_poise_break", blade_followup)
	if followup_start["deltas"].is_empty():
		return {"ok": false, "diagnostic": String(followup_start.get("diagnostic", "follow-up did not start"))}
	state = DeltaReducer.apply(state, followup_start["deltas"]) as Dictionary
	active = ActionRules.advance_phases(state, 14)
	state = DeltaReducer.apply(state, active["deltas"]) as Dictionary
	var hp_before := int(state["actors"]["hero"]["stats"]["hp"])
	var followup_hits: Dictionary = HitRules.resolve_tick(state, 14)
	if not bool(followup_hits.get("ok", false)):
		return {"ok": false, "diagnostic": String(followup_hits.get("diagnostic", "follow-up hits failed"))}
	state = followup_hits["state"]
	var rejected: Array[Dictionary] = []
	for event: Dictionary in followup_hits.get("events", []):
		if String(event.get("kind", "")) == "control_rejected" \
				and String(event.get("actor_id", "")) == "hero":
			rejected.append(event.duplicate(true))
	var hero: Dictionary = state["actors"]["hero"]
	var hp_after := int(hero["stats"]["hp"])
	var poise_after := int(hero["stats"]["poise"])
	await _capture_frame(lab, state,
		"AC-38 · probe tick 14 · controls rejected · hit damage and poise break still land",
		"ac38_02_protected_damage.png")
	return {"ok": hp_after < hp_before and poise_after == 0,
		"initial_pressure": {"accepted_hard_control": accepted_hard_control,
			"accepted_root": accepted_root, "hard_cc_until_tick": hard_cc_until,
			"root_until_tick": root_until},
		"followup": {"hp_before": hp_before, "hp_after": hp_after,
			"poise_after": poise_after, "control_rejections": rejected,
			"hard_cc_until_tick": int(hero["hard_cc_until_tick"]),
			"root_until_tick": int(hero["root_until_tick"]),
			"ordinary_damage_landed": hp_after < hp_before,
			"poise_break_landed": poise_after == 0}}


func _capture_frame(lab: Control, state: Dictionary, caption: String, filename: String) -> Dictionary:
	lab.paused = true
	lab._tick_clock.clear_debt()
	lab.state = state
	lab._hero_id = "hero"
	lab._target_id = "netter" if state["actors"].has("netter") else "blade"
	lab._last_diagnostic = ""
	lab._refresh()
	var label := lab.get_node("%StatusLabel") as Label
	label.text = caption
	await get_tree().process_frame
	await get_tree().process_frame
	var relative_path := OUTPUT_DIR.path_join(filename)
	var absolute_path := ProjectSettings.globalize_path(relative_path)
	var image: Image = get_viewport().get_texture().get_image()
	var save_error := image.save_png(absolute_path)
	if save_error != OK:
		return {"ok": false, "diagnostic": "viewport save failed: %s" % error_string(save_error)}
	var capture := {"file": relative_path.trim_prefix("res://"),
		"caption": caption, "combat_tick": int(state.get("combat_tick", -1)),
		"width": image.get_width(), "height": image.get_height(),
		"sha256": _sha256_file(absolute_path)}
	_captures.append(capture)
	return {"ok": true, "capture": capture}


func _begin_battle(content: Dictionary, battle_id: String, world_seed: int) -> Variant:
	return BattleFactory.begin(content, SCENARIO_ID, battle_id, world_seed)


func _commit_opening_drafts(state: Dictionary) -> Variant:
	var commands: Array[Dictionary] = []
	for actor_id_value in state.get("draft_pending_actors", []):
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var candidates: Array = actor["deck_state"]["candidates"]
		var count := mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
		commands.append(_command(state, actor_id, "draft_commit", {
			"card_instance_ids": candidates.slice(0, count)}))
	var result: Dictionary = BattleStep.step(state, commands)
	return result.get("state", {}) if bool(result.get("ok", false)) else {}


func _move_command(state: Dictionary, actor_id: String, cell: Array, suffix: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(actor.get("last_command_seq", -1)) + 1,
		"request_id": "ac37_%s_%s" % [actor_id, suffix], "actor_id": actor_id,
		"source": "manual", "kind": "move", "payload": {"cell": cell}}


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary) -> Dictionary:
	var actor: Dictionary = state.get("actors", {}).get(actor_id, {})
	return {"schema_version": 1, "battle_id": String(state.get("battle_id", "")),
		"delivery_tick": int(state.get("combat_tick", 0)),
		"seq": int(actor.get("last_command_seq", -1)) + 1,
		"request_id": "ac37_38_%s_%s" % [actor_id, kind], "actor_id": actor_id,
		"source": "manual", "kind": kind, "payload": payload.duplicate(true)}


func _quiet_enemies(state: Dictionary) -> void:
	for actor_id_value in state["actors"].keys():
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		if String(actor["side"]) == "player":
			continue
		state["occupancy"].erase(GridRules.occupancy_entry(
			[int(actor["cell_x"]), int(actor["cell_y"])], actor_id))
		actor["is_downed"] = true
		actor["downed_tick"] = 0
		actor["stats"]["hp"] = 0
		actor["action_phase"] = "downed"


func _place_actor(state: Dictionary, actor_id: String, cell: Array) -> void:
	var actor: Dictionary = state["actors"][actor_id]
	state["occupancy"].erase(GridRules.occupancy_entry(
		[int(actor["cell_x"]), int(actor["cell_y"])], actor_id))
	actor["cell_x"] = int(cell[0])
	actor["cell_y"] = int(cell[1])
	state["occupancy"].append(GridRules.occupancy_entry(cell, actor_id))
	state["occupancy"].sort()


func _movement_summary(state: Dictionary) -> Dictionary:
	return {"combat_tick": int(state.get("combat_tick", -1)),
		"occupancy": state.get("occupancy", []).duplicate(),
		"move_reservations": state.get("move_reservations", []).duplicate(),
		"hero": _actor_movement_summary(state["actors"]["hero"]),
		"companion": _actor_movement_summary(state["actors"]["companion"]),
		"exit_occupant": GridRules.occupant_at(state.get("occupancy", []), [2, 4])}


func _actor_movement_summary(actor: Dictionary) -> Dictionary:
	return {"cell": [int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1))],
		"is_moving": bool(actor.get("is_moving", false)),
		"is_escaped": bool(actor.get("is_escaped", false)),
		"has_move_intent": bool(actor.get("has_move_intent", false)),
		"move_intent_cell": actor.get("move_intent_cell", []).duplicate()}


func _start_skill(state: Dictionary, actor_id: String, target_id: String,
		request_id: String, skill: RtSkillDef) -> Dictionary:
	var started: Dictionary = ActionRules.start_skill_deltas(state, actor_id, target_id, request_id, skill)
	if started["deltas"].is_empty():
		return {}
	return DeltaReducer.apply(state, started["deltas"]) as Dictionary


func _skill(ruleset: RtRulesetDef, skill_id: String, effect_kind: String,
		duration: int, damage: int, poise_damage: int) -> RtSkillDef:
	var effects: Array = []
	if not effect_kind.is_empty():
		effects.append({"kind": effect_kind, "duration_ticks": duration})
	var raw := {"schema_version": 2, "id": skill_id, "display_name": "Control pressure probe",
		"action_kind": "attack", "qi_cost": 0, "startup_ticks": 1, "active_ticks": 1,
		"recovery_ticks": 0, "counter_window": [], "can_counter": false,
		"damage": damage, "poise_damage": poise_damage, "shape": "single_adjacent",
		"range_cells": 1, "rarity": "standard", "effects": effects}
	return SkillDefinition.from_dict(raw, ruleset)


func _source_hashes() -> Dictionary:
	var paths := [
		"res://reports/next_stage/c01/ac37_38_playback_current_20261008/c01_ac37_38_playback_capture.gd",
		"res://reports/next_stage/c01/ac37_38_playback_current_20261008/ac37_38_playback_capture.tscn",
		"res://tests/unit/test_rt_c01_cell_reservations.gd",
		"res://tests/unit/test_rt_c01_control_pressure.gd",
		"res://labs/combat_rt_lab/runtime/rt_battle_step.gd",
		"res://labs/combat_rt_lab/runtime/rt_grid_rules.gd",
		"res://labs/combat_rt_lab/runtime/action_rules.gd",
		"res://labs/combat_rt_lab/runtime/hit_rules.gd",
		"res://labs/combat_rt_lab/runtime/rt_skill_def.gd",
		"res://labs/combat_rt_lab/presentation/battle_session.gd",
		"res://labs/combat_rt_lab/presentation/board_view.gd",
		"res://core/reducer.gd"
	]
	var hashes := {}
	for path: String in paths:
		hashes[path.trim_prefix("res://")] = _sha256_file(ProjectSettings.globalize_path(path))
	return hashes


func _git_head() -> String:
	var output: Array = []
	var project_path := ProjectSettings.globalize_path("res://")
	var exit_code := OS.execute("git", ["-C", project_path, "rev-parse", "HEAD"], output, true)
	return String(output.front()).strip_edges() if exit_code == 0 and not output.is_empty() else "unavailable"


func _sha256_file(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	context.start(HashingContext.HASH_SHA256)
	while not file.eof_reached():
		context.update(file.get_buffer(65536))
	file.close()
	return context.finish().hex_encode()


func _fail(message: String) -> void:
	push_error(message)
	get_tree().quit(1)
