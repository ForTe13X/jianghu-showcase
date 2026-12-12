extends Node
## Capture the two AC-36 policies from identical C01 initial state in the game viewport.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const BATTLE_ID := "rt.battle.c01_pressure_same_seed"
const WORLD_SEED := 811
const STEP_LIMIT := 240
const OUT_DIR := "res://reports/next_stage/c01/ac36_same_seed_pair_20261007"
const REPORT_PATH := OUT_DIR + "/capture_report.json"
const TEST_PATH := "res://tests/unit/test_rt_c01_party_order_pressure.gd"
const SCENE_PATH := "res://labs/combat_rt_lab/demo/rt_c01_group_decisions.tscn"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")


func _ready() -> void:
	call_deferred("_capture_pair")


func _capture_pair() -> void:
	await get_tree().process_frame
	var lab := get_node("../BattleLab") as Control
	if lab == null or not lab.has_method("_refresh"):
		push_error("AC-36 pair capture could not find the live C01 battle scene")
		get_tree().quit(1)
		return
	# Freeze the scene's preview battle before preparing the fixed-seed policy pair.
	lab.paused = true
	lab._tick_clock.clear_debt()
	var focus := _simulate_order("focus_target")
	var withdraw := _simulate_order("withdraw")
	if not bool(focus.get("ok", false)) or not bool(withdraw.get("ok", false)):
		push_error("AC-36 pair simulation failed: focus=%s withdraw=%s" % [
			String(focus.get("diagnostic", "unknown")),
			String(withdraw.get("diagnostic", "unknown"))])
		get_tree().quit(1)
		return
	if String(focus["initial_state_sha256"]) != String(withdraw["initial_state_sha256"]):
		push_error("AC-36 pair did not begin from the same post-draft state")
		get_tree().quit(1)
		return

	var output_directory := ProjectSettings.globalize_path(OUT_DIR)
	if DirAccess.make_dir_recursive_absolute(output_directory) != OK:
		push_error("AC-36 pair capture could not create its evidence directory")
		get_tree().quit(1)
		return
	var focus_capture := await _render_branch(lab, focus, "FOCUS NETTER")
	var withdraw_capture := await _render_branch(lab, withdraw, "WITHDRAW TO 0,5")
	var report := {
		"schema_version": 1,
		"evidence_type": "godot_viewport_scripted_same_seed_policy_pair",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"git_head": "3eb87ad",
		"scene": SCENE_PATH,
		"scenario_id": SCENARIO_ID,
		"battle_id": BATTLE_ID,
		"world_seed": WORLD_SEED,
		"step_limit": STEP_LIMIT,
		"input_class": "deterministic RtBattleStep commands; viewport images sampled inside the running Godot game; not ordinary human input",
		"same_initial_state": String(focus["initial_state_sha256"]) == String(withdraw["initial_state_sha256"]),
		"initial_state_sha256": focus["initial_state_sha256"],
		"focus_target": focus_capture,
		"withdraw": withdraw_capture,
		"source_sha256": _source_hashes(),
		"limits": [
			"One fixed-seed C01 ruleset comparison; not independent human input or combat-balance evidence.",
			"The paired simulation ends at terminal state or after 240 reducer steps.",
			"This is isolated C01 lab evidence; it does not authorize B01 world entry or settlement."
		]
	}
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		push_error("AC-36 pair capture could not write its report")
		get_tree().quit(1)
		return
	report_file.store_string(JSON.stringify(report, "\t"))
	report_file.close()
	print("AC36_PAIR_CAPTURE " + JSON.stringify(report))
	get_tree().quit(0)


func _simulate_order(order_kind: String) -> Dictionary:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	if content == null:
		return {"ok": false, "diagnostic": "C01 content failed to load"}
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, WORLD_SEED)
	if typeof(state) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "C01 battle factory did not return state"}
	state = _commit_opening_drafts(state)
	if typeof(state) != TYPE_DICTIONARY or state.is_empty():
		return {"ok": false, "diagnostic": "opening draft did not commit"}
	var initial_state_sha256 := _sha256_text(JSON.stringify(state))
	var payload := {"order": order_kind}
	if order_kind == "focus_target":
		payload["target_id"] = "netter"
	else:
		payload["cell"] = [0, 5]
	var ordered: Dictionary = BattleStep.step(state, [
		_command(state, "companion", "set_order", payload)])
	if not bool(ordered.get("ok", false)):
		return {"ok": false, "diagnostic": String(ordered.get("diagnostic", "order rejected"))}
	state = ordered["state"]
	var route: Array = []
	var incoming_damage := {"hero": 0, "companion": 0}
	var damage_to_netter := 0
	var completed_steps := 0
	for _step_index in STEP_LIMIT:
		if not String(state.get("terminal_result", "")).is_empty():
			break
		var result: Dictionary = BattleStep.step(state, [])
		if not bool(result.get("ok", false)):
			return {"ok": false, "diagnostic": String(result.get("diagnostic", "step failed"))}
		state = result["state"]
		completed_steps += 1
		for event: Dictionary in result.get("events", []):
			var kind := String(event.get("kind", ""))
			var actor_id := String(event.get("actor_id", ""))
			if kind == "move_started" and actor_id == "companion":
				route.append(event.get("to", []).duplicate())
			if kind in ["hit", "blocked"]:
				var attacker_id := String(event.get("attacker_id", ""))
				var target_id := String(event.get("target_id", ""))
				var damage := int(event.get("damage", 0))
				if attacker_id == "companion" and target_id == "netter":
					damage_to_netter += damage
				if attacker_id in ["blade", "archer", "netter"] and incoming_damage.has(target_id):
					incoming_damage[target_id] += damage
	return {
		"ok": true,
		"policy": order_kind,
		"initial_state_sha256": initial_state_sha256,
		"completed_steps": completed_steps,
		"combat_tick": int(state.get("combat_tick", -1)),
		"terminal_result": String(state.get("terminal_result", "")),
		"companion_route": route,
		"companion_damage_to_netter": damage_to_netter,
		"incoming_damage": incoming_damage,
		"actors": _actor_summary(state),
		"state": state
	}


func _commit_opening_drafts(state: Dictionary) -> Variant:
	var commands: Array[Dictionary] = []
	for actor_id_value in state.get("draft_pending_actors", []):
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var candidates: Array = actor["deck_state"]["candidates"]
		var count := mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
		commands.append(_command(state, actor_id, "draft_commit", {
			"card_instance_ids": candidates.slice(0, count)}))
	var committed: Dictionary = BattleStep.step(state, commands)
	if not bool(committed.get("ok", false)):
		return {}
	return committed.get("state", {})


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary) -> Dictionary:
	var actor: Dictionary = state.get("actors", {}).get(actor_id, {})
	return {
		"schema_version": 1,
		"battle_id": String(state.get("battle_id", "")),
		"delivery_tick": int(state.get("combat_tick", 0)),
		"seq": int(actor.get("last_command_seq", -1)) + 1,
		"request_id": "ac36_%s_%s" % [actor_id, kind],
		"actor_id": actor_id,
		"source": "manual",
		"kind": kind,
		"payload": payload.duplicate(true)
	}


func _render_branch(lab: Control, branch: Dictionary, caption: String) -> Dictionary:
	lab.paused = true
	lab._tick_clock.clear_debt()
	lab.state = branch["state"]
	lab._hero_id = "hero"
	lab._target_id = "netter"
	lab._last_diagnostic = ""
	lab._refresh()
	var label := lab.get_node("%StatusLabel") as Label
	label.text = "AC-36 SAME SEED 811  |  %s  |  TICK %d" % [
		caption, int(branch["combat_tick"])]
	await get_tree().process_frame
	await get_tree().process_frame
	var file_name := "%s_seed811_tick%d.png" % [String(branch["policy"]), int(branch["combat_tick"])]
	var relative_path := OUT_DIR.path_join(file_name)
	var absolute_path := ProjectSettings.globalize_path(relative_path)
	var image: Image = get_viewport().get_texture().get_image()
	var save_error := image.save_png(absolute_path)
	return {
		"policy": String(branch["policy"]),
		"caption": caption,
		"completed_steps": int(branch["completed_steps"]),
		"combat_tick": int(branch["combat_tick"]),
		"terminal_result": String(branch["terminal_result"]),
		"companion_route": branch["companion_route"],
		"companion_damage_to_netter": int(branch["companion_damage_to_netter"]),
		"incoming_damage": branch["incoming_damage"],
		"actors": branch["actors"],
		"capture": {
			"file": relative_path.trim_prefix("res://"),
			"width": image.get_width(),
			"height": image.get_height(),
			"save_error": error_string(save_error),
			"sha256": _sha256_file(absolute_path)
		}
	}


func _actor_summary(state: Dictionary) -> Dictionary:
	var summary := {}
	for actor_id in ["hero", "companion", "blade", "archer", "netter"]:
		var actor: Dictionary = state.get("actors", {}).get(actor_id, {})
		if actor.is_empty():
			continue
		var stats: Dictionary = actor.get("stats", {})
		summary[actor_id] = {
			"cell": [int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1))],
			"hp": int(stats.get("hp", -1)),
			"hp_max": int(stats.get("hp_max", -1)),
			"downed": bool(actor.get("is_downed", false)),
			"escaped": bool(actor.get("is_escaped", false))
		}
	return summary


func _source_hashes() -> Dictionary:
	var paths := [
		"res://reports/next_stage/c01/ac36_same_seed_pair_20261007/ac36_pair_capture.gd",
		"res://reports/next_stage/c01/ac36_same_seed_pair_20261007/ac36_pair_capture.tscn",
		"res://tests/unit/test_rt_c01_party_order_pressure.gd",
		"res://labs/combat_rt_lab/data/rt_c01_group_decisions/rulesets.json",
		"res://labs/combat_rt_lab/data/rt_c01_group_decisions/scenarios.json",
		"res://labs/combat_rt_lab/runtime/rt_battle_step.gd",
		"res://labs/combat_rt_lab/presentation/battle_session.gd",
		"res://labs/combat_rt_lab/presentation/board_view.gd"
	]
	var hashes := {}
	for path in paths:
		hashes[path.trim_prefix("res://")] = _sha256_file(ProjectSettings.globalize_path(path))
	return hashes


func _sha256_text(value: String) -> String:
	var context := HashingContext.new()
	context.start(HashingContext.HASH_SHA256)
	context.update(value.to_utf8_buffer())
	return context.finish().hex_encode()


func _sha256_file(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	context.start(HashingContext.HASH_SHA256)
	while not file.eof_reached():
		context.update(file.get_buffer(65536))
	return context.finish().hex_encode()
