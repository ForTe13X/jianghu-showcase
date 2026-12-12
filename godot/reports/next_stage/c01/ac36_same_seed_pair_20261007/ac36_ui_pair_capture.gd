extends Node
## Exercises the rendered C01 party-order controls, then captures both fixed-seed outcomes.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const BATTLE_ID := "rt.battle.c01_pressure_same_seed"
const WORLD_SEED := 811
const STEP_LIMIT := 240
const OUT_DIR := "res://reports/next_stage/c01/ac36_same_seed_pair_20261007"
const REPORT_PATH := OUT_DIR + "/ui_input_capture_report.json"
const EXPECTED_INITIAL_SHA256 := "1b5f714bf1f497346f3f162e94bac67a6f631a0432d7bcad82c682d1a9447c20"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")


func _ready() -> void:
	call_deferred("_capture_ui_pair")


func _capture_ui_pair() -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	var lab := get_node("../BattleLab") as RtBattleSession
	if lab == null or not lab.has_method("_refresh"):
		_fail("AC-36 UI capture could not find the live C01 battle session")
		return
	# Keep the canonical battle fixture detached from world state while the actual
	# session, order widgets, and connected order_requested handler remain live.
	lab.set_physics_process(false)
	lab.paused = false
	lab._tick_clock.clear_debt()
	lab._compact = true
	lab._compact_panel = "orders"
	var initial_state := _build_initial_state()
	if initial_state.is_empty():
		return
	var initial_hash := _sha256_text(JSON.stringify(initial_state))
	if initial_hash != EXPECTED_INITIAL_SHA256:
		_fail("fixed-seed post-draft state changed: %s" % initial_hash)
		return

	var base_revision := _current_git_head()
	var output_directory := ProjectSettings.globalize_path(OUT_DIR)
	if DirAccess.make_dir_recursive_absolute(output_directory) != OK:
		_fail("could not create the AC-36 UI evidence directory")
		return
	var focus := await _simulate_ui_branch(lab, initial_state, "focus_target")
	if not bool(focus.get("ok", false)):
		_fail("Focus UI branch failed: %s" % String(focus.get("diagnostic", "unknown")))
		return
	var withdraw := await _simulate_ui_branch(lab, initial_state, "withdraw")
	if not bool(withdraw.get("ok", false)):
		_fail("Withdraw UI branch failed: %s" % String(withdraw.get("diagnostic", "unknown")))
		return
	if String(focus.get("initial_state_sha256", "")) != String(withdraw.get("initial_state_sha256", "")):
		_fail("UI policy branches did not share the same post-draft state")
		return

	var report := {
		"schema_version": 1,
		"evidence_type": "godot_in_game_button_signal_through_party_order_ui_same_seed_pair",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"base_git_revision": base_revision,
		"scene": "res://reports/next_stage/c01/ac36_same_seed_pair_20261007/ac36_ui_pair_capture.tscn",
		"scenario_id": SCENARIO_ID,
		"battle_id": BATTLE_ID,
		"world_seed": WORLD_SEED,
		"step_limit_after_order": STEP_LIMIT,
		"input_class": "Automated pressed-signal activation on the rendered IssueButton; the actual RtPartyOrders _on_issue, order_requested signal, and BattleSession handler process each order. OptionButton selections and SpinBox coordinates are configured on their visible controls by the in-game capture runner.",
		"ordinary_human_input": false,
		"same_initial_state": true,
		"initial_state_sha256": initial_hash,
		"branches": {"focus_target": focus, "withdraw": withdraw},
		"source_sha256": _source_hashes(),
		"limits": [
			"The rendered IssueButton pressed signal is activated by the in-game runner; pointer hit testing and independent human input are not exercised.",
			"The following 240 reducer steps are deterministic, commandless playback; this is not an independent human playtest or balance finding.",
			"This isolated C01 capture does not change production content, world state, rewards, or B01's source-geometry hold."
		]
	}
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		_fail("could not write the AC-36 UI capture report")
		return
	report_file.store_string(JSON.stringify(report, "\t"))
	report_file.close()
	print("AC36_UI_PAIR_CAPTURE " + JSON.stringify(report))
	get_tree().quit(0)


func _build_initial_state() -> Dictionary:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	if content == null:
		_fail("C01 content failed to load")
		return {}
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, WORLD_SEED)
	if typeof(state) != TYPE_DICTIONARY:
		_fail("C01 factory did not return a battle state")
		return {}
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
		_fail("opening draft did not commit: %s" % str(committed.get("diagnostics", [])))
		return {}
	var committed_state: Variant = committed.get("state", {})
	if typeof(committed_state) != TYPE_DICTIONARY or String(committed_state.get("phase", "")) != "action":
		_fail("opening draft did not reach action phase")
		return {}
	return committed_state


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary) -> Dictionary:
	var actor: Dictionary = state.get("actors", {}).get(actor_id, {})
	return {
		"schema_version": 1,
		"battle_id": String(state.get("battle_id", "")),
		"delivery_tick": int(state.get("combat_tick", 0)),
		"seq": int(actor.get("last_command_seq", -1)) + 1,
		"request_id": "ac36_ui_%s_%s" % [actor_id, kind],
		"actor_id": actor_id,
		"source": "manual",
		"kind": kind,
		"payload": payload.duplicate(true)
	}


func _simulate_ui_branch(lab: RtBattleSession, initial_state: Dictionary, order_kind: String) -> Dictionary:
	lab.state = initial_state.duplicate(true)
	lab._request_counter = 0
	lab._hero_id = "hero"
	lab._target_id = "netter"
	lab._last_diagnostic = ""
	lab.paused = false
	lab._compact = true
	lab._compact_panel = "orders"
	lab._tick_clock.clear_debt()
	lab._refresh()
	await get_tree().process_frame
	await get_tree().process_frame
	var orders := lab.party_orders as RtPartyOrders
	if orders == null or not orders.is_visible_in_tree() or not orders.issue_button.is_visible_in_tree():
		return {"ok": false, "diagnostic": "party-order controls are not visible in the C01 session"}
	var initial_hash := _sha256_text(JSON.stringify(lab.state))
	var order_index := _find_metadata_index(orders.order_picker, order_kind)
	if order_index < 0:
		return {"ok": false, "diagnostic": "party-order option is missing: %s" % order_kind}
	orders.order_picker.select(order_index)
	orders.order_picker.item_selected.emit(order_index)
	if order_kind == "focus_target":
		var target_index := _find_metadata_index(orders.target_picker, "netter")
		if target_index < 0:
			return {"ok": false, "diagnostic": "netter is missing from the visible focus target picker"}
		orders.target_picker.select(target_index)
		orders.cell_x.value = int(lab.state["actors"]["companion"]["cell_x"])
		orders.cell_y.value = int(lab.state["actors"]["companion"]["cell_y"])
	else:
		orders.cell_x.value = 0
		orders.cell_y.value = 5
	if String(orders.order_picker.get_item_metadata(orders.order_picker.selected)) != order_kind:
		return {"ok": false, "diagnostic": "the visible order picker did not retain the selected order"}
	var selected_payload := {"order": order_kind}
	if order_kind == "focus_target":
		selected_payload["target_id"] = String(orders.target_picker.get_item_metadata(orders.target_picker.selected))
	else:
		selected_payload["cell"] = [int(orders.cell_x.value), int(orders.cell_y.value)]
	var before_order_counter := lab._request_counter
	var activation := await _activate_visible_control(orders.issue_button)
	if not bool(activation.get("ok", false)):
		return {"ok": false, "diagnostic": String(activation.get("diagnostic", "IssueButton activation failed"))}
	var companion: Dictionary = lab.state.get("actors", {}).get("companion", {})
	if String(companion.get("party_order_kind", "")) != order_kind \
			or lab._request_counter != before_order_counter + 1:
		return {"ok": false, "diagnostic": "IssueButton input did not reach the connected BattleSession handler"}
	if order_kind == "focus_target" and String(companion.get("party_order_target_id", "")) != "netter":
		return {"ok": false, "diagnostic": "Focus order target did not commit as netter"}
	if order_kind == "withdraw" and Vector2i(int(companion.get("party_order_cell_x", -1)),
			int(companion.get("party_order_cell_y", -1))) != Vector2i(0, 5):
		return {"ok": false, "diagnostic": "Withdraw destination did not commit as (0,5)"}

	lab.status_label.text = "AC-36 UI ORDER · %s · SEED 811 · TICK %d" % [
		"FOCUS NETTER" if order_kind == "focus_target" else "WITHDRAW TO (0,5)",
		int(lab.state["combat_tick"])]
	await get_tree().process_frame
	var order_capture := await _capture_image("%s_ui_seed811_after_order.png" % order_kind)
	lab._compact_panel = "board"
	lab._refresh()
	var route: Array = []
	var incoming_damage := {"hero": 0, "companion": 0}
	var damage_to_netter := 0
	var completed_steps := 0
	for _step_index in STEP_LIMIT:
		if not String(lab.state.get("terminal_result", "")).is_empty():
			break
		var result: Dictionary = BattleStep.step(lab.state, [])
		if not bool(result.get("ok", false)):
			return {"ok": false, "diagnostic": String(result.get("diagnostic", "reducer step failed"))}
		lab.state = result["state"]
		completed_steps += 1
		for event: Dictionary in result.get("events", []):
			var kind := String(event.get("kind", ""))
			var actor_id := String(event.get("actor_id", ""))
			if kind == "move_started" and actor_id == "companion":
				route.append(event.get("to", []).duplicate(true))
			if kind in ["hit", "blocked"]:
				var attacker_id := String(event.get("attacker_id", ""))
				var target_id := String(event.get("target_id", ""))
				var damage := int(event.get("damage", 0))
				if attacker_id == "companion" and target_id == "netter":
					damage_to_netter += damage
				if attacker_id in ["blade", "archer", "netter"] and incoming_damage.has(target_id):
					incoming_damage[target_id] += damage
	lab._refresh()
	lab.status_label.text = "AC-36 UI ORDER · %s · TICK %d" % [
		"FOCUS NETTER" if order_kind == "focus_target" else "WITHDRAW TO (0,5)",
		int(lab.state["combat_tick"])]
	var final_capture := await _capture_image("%s_ui_seed811_tick%d.png" % [
		order_kind, int(lab.state["combat_tick"])])
	return {
		"ok": true,
		"policy": order_kind,
		"ui_order": selected_payload,
		"input_method": "programmatic pressed-signal activation on visible IssueButton",
		"visible_button_center": activation.get("viewport_position", []),
		"session_order_handler_calls": lab._request_counter,
		"initial_state_sha256": initial_hash,
		"completed_steps": completed_steps,
		"combat_tick": int(lab.state["combat_tick"]),
		"terminal_result": String(lab.state.get("terminal_result", "")),
		"companion_route": route,
		"companion_damage_to_netter": damage_to_netter,
		"incoming_damage": incoming_damage,
		"actors": _actor_summary(lab.state),
		"captures": {"after_order": order_capture, "final": final_capture}
	}


func _activate_visible_control(control: Control) -> Dictionary:
	if not control.is_visible_in_tree() or not control.is_inside_tree():
		return {"ok": false, "diagnostic": "IssueButton is not visible in the game tree"}
	var button := control as Button
	if button == null or button.disabled:
		return {"ok": false, "diagnostic": "IssueButton is missing or disabled"}
	var center := control.get_global_rect().get_center()
	if not control.get_global_rect().has_point(center):
		return {"ok": false, "diagnostic": "IssueButton has no visible click center"}
	button.pressed.emit()
	await get_tree().process_frame
	return {"ok": true, "viewport_position": [center.x, center.y]}


func _find_metadata_index(option: OptionButton, wanted: String) -> int:
	for index in option.item_count:
		if String(option.get_item_metadata(index)) == wanted:
			return index
	return -1


func _capture_image(file_name: String) -> Dictionary:
	await get_tree().process_frame
	await get_tree().process_frame
	var relative_path := OUT_DIR.path_join(file_name)
	var absolute_path := ProjectSettings.globalize_path(relative_path)
	var image: Image = get_viewport().get_texture().get_image()
	var save_error := image.save_png(absolute_path)
	return {
		"file": relative_path.trim_prefix("res://"),
		"width": image.get_width(),
		"height": image.get_height(),
		"save_error": error_string(save_error),
		"sha256": _sha256_file(absolute_path)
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
		"res://reports/next_stage/c01/ac36_same_seed_pair_20261007/ac36_ui_pair_capture.gd",
		"res://reports/next_stage/c01/ac36_same_seed_pair_20261007/ac36_ui_pair_capture.tscn",
		"res://labs/combat_rt_lab/presentation/party_orders.gd",
		"res://labs/combat_rt_lab/presentation/party_orders.tscn",
		"res://labs/combat_rt_lab/presentation/battle_session.gd",
		"res://labs/combat_rt_lab/runtime/party_order_rules.gd",
		"res://labs/combat_rt_lab/runtime/rt_battle_step.gd",
		"res://labs/combat_rt_lab/runtime/rt_battle_factory.gd",
		"res://labs/combat_rt_lab/data/rt_c01_group_decisions/rulesets.json",
		"res://labs/combat_rt_lab/data/rt_c01_group_decisions/skills.json",
		"res://labs/combat_rt_lab/data/rt_c01_group_decisions/decks.json",
		"res://labs/combat_rt_lab/data/rt_c01_group_decisions/scenarios.json",
		"res://tests/unit/test_rt_c01_party_order_pressure.gd"
	]
	var hashes := {}
	for resource_path in paths:
		var absolute_path := ProjectSettings.globalize_path(resource_path)
		hashes[resource_path.trim_prefix("res://")] = _sha256_file(absolute_path)
	return hashes


func _current_git_head() -> String:
	var output: Array = []
	var project_path := ProjectSettings.globalize_path("res://")
	var exit_code := OS.execute("git", ["-C", project_path, "rev-parse", "HEAD"], output, true)
	return String(output.front()).strip_edges() if exit_code == 0 and not output.is_empty() else "unavailable"


func _sha256_text(value: String) -> String:
	var context := HashingContext.new()
	context.start(HashingContext.HASH_SHA256)
	context.update(value.to_utf8_buffer())
	return context.finish().hex_encode()


func _sha256_file(path: String) -> String:
	if not FileAccess.file_exists(path):
		return "missing"
	var context := HashingContext.new()
	context.start(HashingContext.HASH_SHA256)
	var file := FileAccess.open(path, FileAccess.READ)
	while not file.eof_reached():
		context.update(file.get_buffer(65536))
	file.close()
	return context.finish().hex_encode()


func _fail(message: String) -> void:
	push_error(message)
	get_tree().quit(1)
