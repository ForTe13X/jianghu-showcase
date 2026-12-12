extends Node
## Record each same-seed AC-36 branch through rendered frames from the running game.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const BATTLE_ID := "rt.battle.c01_pressure_same_seed"
const WORLD_SEED := 811
const STEP_LIMIT := 240
const CAPTURE_EVERY_STEPS := 2
const FRAME_DIR := "user://ac36_same_seed_pair_20261007/frames"
const REPORT_PATH := "res://reports/next_stage/c01/ac36_same_seed_pair_20261007/video_capture_report.json"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")


func _ready() -> void:
	call_deferred("_record_pair")


func _record_pair() -> void:
	await get_tree().process_frame
	var lab := get_node("../BattleLab") as Control
	if lab == null or not lab.has_method("_refresh"):
		push_error("AC-36 walkthrough could not find the live C01 battle scene")
		get_tree().quit(1)
		return
	lab.paused = true
	lab._tick_clock.clear_debt()
	var focus_initial := _make_ordered_initial_state("focus_target")
	var withdraw_initial := _make_ordered_initial_state("withdraw")
	if not bool(focus_initial.get("ok", false)) or not bool(withdraw_initial.get("ok", false)):
		push_error("AC-36 walkthrough initialization failed")
		get_tree().quit(1)
		return
	if String(focus_initial["initial_state_sha256"]) != String(withdraw_initial["initial_state_sha256"]):
		push_error("AC-36 walkthrough branches do not share the same initial state")
		get_tree().quit(1)
		return
	var frame_root := ProjectSettings.globalize_path(FRAME_DIR)
	if DirAccess.make_dir_recursive_absolute(frame_root) != OK:
		push_error("AC-36 walkthrough could not create its frame directory")
		get_tree().quit(1)
		return
	var focus := await _record_branch(lab, focus_initial, "FOCUS NETTER")
	var withdraw := await _record_branch(lab, withdraw_initial, "WITHDRAW TO 0,5")
	if not bool(focus.get("ok", false)) or not bool(withdraw.get("ok", false)):
		push_error("AC-36 walkthrough frame capture failed")
		get_tree().quit(1)
		return
	var report := {
		"schema_version": 1,
		"evidence_type": "godot_continuous_viewport_capture_scripted_same_seed_pair",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"git_head": _git_head(),
		"source_state": "working_tree files pinned by source_sha256",
		"scene": "res://reports/next_stage/c01/ac36_same_seed_pair_20261007/ac36_pair_walkthrough_capture.tscn",
		"scenario_id": SCENARIO_ID,
		"battle_id": BATTLE_ID,
		"world_seed": WORLD_SEED,
		"initial_state_sha256": focus_initial["initial_state_sha256"],
		"same_initial_state": focus_initial["initial_state_sha256"] == withdraw_initial["initial_state_sha256"],
		"frame_interval_ticks": CAPTURE_EVERY_STEPS,
		"nominal_capture_fps": 30,
		"user_frame_directory": frame_root.replace("\\", "/"),
		"focus_target": focus,
		"withdraw": withdraw,
		"input_class": "deterministic RtBattleStep commands; each captured frame comes from the running Godot game viewport; not ordinary human input",
		"limits": [
			"The paired policies are one scripted fixed-seed C01 comparison, not independent human input or balance evidence.",
			"The reducer advances 240 steps per branch; viewport sampling waits for the game to render each sampled state.",
			"This is isolated C01 lab evidence and does not authorize B01 world entry or settlement."
		],
		"source_sha256": _source_hashes()
	}
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		push_error("AC-36 walkthrough could not write its capture report")
		get_tree().quit(1)
		return
	report_file.store_string(JSON.stringify(report, "\t"))
	report_file.close()
	print("AC36_PAIR_WALKTHROUGH " + JSON.stringify(report))
	get_tree().quit(0)


func _make_ordered_initial_state(order_kind: String) -> Dictionary:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	if content == null:
		return {"ok": false, "diagnostic": "C01 content failed to load"}
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, WORLD_SEED)
	if typeof(state) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "battle factory did not return state"}
	state = _commit_opening_drafts(state)
	if typeof(state) != TYPE_DICTIONARY or state.is_empty():
		return {"ok": false, "diagnostic": "opening draft failed"}
	var initial_hash := _sha256_text(JSON.stringify(state))
	var payload := {"order": order_kind}
	if order_kind == "focus_target":
		payload["target_id"] = "netter"
	else:
		payload["cell"] = [0, 5]
	var ordered: Dictionary = BattleStep.step(state, [
		_command(state, "companion", "set_order", payload)])
	if not bool(ordered.get("ok", false)):
		return {"ok": false, "diagnostic": String(ordered.get("diagnostic", "order rejected"))}
	return {"ok": true, "initial_state_sha256": initial_hash,
		"state": ordered["state"], "policy": order_kind}


func _record_branch(lab: Control, initial: Dictionary, caption: String) -> Dictionary:
	var state: Dictionary = initial["state"]
	var route: Array = []
	var incoming_damage := {"hero": 0, "companion": 0}
	var damage_to_netter := 0
	var frames: Array[Dictionary] = []
	var completed_steps := 0
	var branch_dir := ProjectSettings.globalize_path(FRAME_DIR.path_join(String(initial["policy"])))
	if DirAccess.make_dir_recursive_absolute(branch_dir) != OK:
		return {"ok": false, "diagnostic": "could not create %s frame directory" % caption}
	for step_index in STEP_LIMIT:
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
		lab.paused = true
		lab.state = state
		lab._hero_id = "hero"
		lab._target_id = "netter"
		lab._last_diagnostic = ""
		lab._refresh()
		if step_index % CAPTURE_EVERY_STEPS == 0 or step_index == STEP_LIMIT - 1:
			var label := lab.get_node("%StatusLabel") as Label
			var actor_summary := _actor_summary(state)
			var hero_hp: int = int(actor_summary.get("hero", {}).get("hp", -1))
			var companion_hp: int = int(actor_summary.get("companion", {}).get("hp", -1))
			var netter_hp: int = int(actor_summary.get("netter", {}).get("hp", -1))
			label.text = "AC-36 SEED 811  |  %s  |  H%d C%d N%d  |  T%d" % [
				caption, hero_hp, companion_hp, netter_hp, int(state.get("combat_tick", -1))]
			await get_tree().process_frame
			var index := frames.size()
			var filename := "%04d.png" % index
			var absolute_path := branch_dir.path_join(filename)
			var frame_image: Image = get_viewport().get_texture().get_image()
			var save_error := frame_image.save_png(absolute_path)
			if save_error != OK:
				return {"ok": false, "diagnostic": "viewport save failed: %s" % error_string(save_error)}
			frames.append({"file": filename, "tick": int(state.get("combat_tick", -1)),
				"sha256": _sha256_file(absolute_path)})
		else:
			await get_tree().process_frame
	return {
		"ok": not frames.is_empty(),
		"policy": String(initial["policy"]),
		"caption": caption,
		"completed_steps": completed_steps,
		"combat_tick": int(state.get("combat_tick", -1)),
		"terminal_result": String(state.get("terminal_result", "")),
		"companion_route": route,
		"companion_damage_to_netter": damage_to_netter,
		"incoming_damage": incoming_damage,
		"actors": _actor_summary(state),
		"frame_count": frames.size(),
		"frame_directory": branch_dir.replace("\\", "/"),
		"first_frame": frames.front() if not frames.is_empty() else {},
		"last_frame": frames.back() if not frames.is_empty() else {}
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
	var result: Dictionary = BattleStep.step(state, commands)
	return result.get("state", {}) if bool(result.get("ok", false)) else {}


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary) -> Dictionary:
	var actor: Dictionary = state.get("actors", {}).get(actor_id, {})
	return {"schema_version": 1, "battle_id": String(state.get("battle_id", "")),
		"delivery_tick": int(state.get("combat_tick", 0)),
		"seq": int(actor.get("last_command_seq", -1)) + 1,
		"request_id": "ac36_video_%s_%s" % [actor_id, kind], "actor_id": actor_id,
		"source": "manual", "kind": kind, "payload": payload.duplicate(true)}


func _actor_summary(state: Dictionary) -> Dictionary:
	var summary := {}
	for actor_id in ["hero", "companion", "blade", "archer", "netter"]:
		var actor: Dictionary = state.get("actors", {}).get(actor_id, {})
		if actor.is_empty():
			continue
		var stats: Dictionary = actor.get("stats", {})
		summary[actor_id] = {"cell": [int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1))],
			"hp": int(stats.get("hp", -1)), "hp_max": int(stats.get("hp_max", -1)),
			"downed": bool(actor.get("is_downed", false)), "escaped": bool(actor.get("is_escaped", false))}
	return summary


func _source_hashes() -> Dictionary:
	var paths := [
		"res://reports/next_stage/c01/ac36_same_seed_pair_20261007/ac36_pair_walkthrough_capture.gd",
		"res://reports/next_stage/c01/ac36_same_seed_pair_20261007/ac36_pair_walkthrough_capture.tscn",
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


func _git_head() -> String:
	var output: Array[String] = []
	var project_root := ProjectSettings.globalize_path("res://")
	var exit_code := OS.execute("git", PackedStringArray([
		"-C", project_root, "rev-parse", "HEAD"]), output, true)
	if exit_code != 0 or output.is_empty():
		return "unavailable"
	return output[0].strip_edges()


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
