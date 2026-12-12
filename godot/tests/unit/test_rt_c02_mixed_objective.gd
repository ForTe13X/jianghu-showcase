extends GutTest
## C02's authored exit offers party retreat while enemy elimination still wins.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c02_group_training_v2"
const OLD_CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.c02_initial_auto"
const EXIT := [7, 0]
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const ObjectiveRules = preload("res://labs/combat_rt_lab/runtime/objective_rules.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const ReplayVerifier = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const GridRules = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")

var _content: Dictionary = {}
var _old_content: Dictionary = {}


func before_all() -> void:
	var loaded: Variant = ContentLoader.load_directory(CONTENT_DIR)
	var old_loaded: Variant = ContentLoader.load_directory(OLD_CONTENT_DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	assert_typeof(old_loaded, TYPE_DICTIONARY)
	if typeof(loaded) == TYPE_DICTIONARY:
		_content = loaded
	if typeof(old_loaded) == TYPE_DICTIONARY:
		_old_content = old_loaded


func test_version_11_opens_the_authored_exit_without_changing_old_objectives() -> void:
	if _content.is_empty() or _old_content.is_empty():
		return
	var scenario: RtScenarioDef = _content["scenarios"][SCENARIO_ID]
	assert_eq(scenario.schema_version, 11)
	assert_eq(scenario.objective, "defeat_or_escape")
	assert_eq(scenario.terrain[0], ".......E")
	var round_trip: RtScenarioDef = ScenarioDef.from_dict(scenario.to_dict(),
		_content["rulesets"], _content["decks"])
	assert_not_null(round_trip)
	if round_trip == null:
		return
	assert_eq(round_trip.to_dict(), scenario.to_dict())
	var old_shape := scenario.to_dict()
	old_shape["schema_version"] = 10
	assert_null(ScenarioDef.from_dict(old_shape, _content["rulesets"], _content["decks"]),
		"version 10 cannot silently acquire the new objective meaning")
	assert_push_error("scenario.objective 不在允许集合内")
	old_shape["objective"] = "defeat"
	assert_not_null(ScenarioDef.from_dict(old_shape, _content["rulesets"],
		_content["decks"]), "version 10 defeat remains valid")
	old_shape["objective"] = "escape"
	assert_not_null(ScenarioDef.from_dict(old_shape, _content["rulesets"],
		_content["decks"]), "version 10 escape remains valid")
	var old_scenario: RtScenarioDef = _old_content["scenarios"][SCENARIO_ID]
	assert_eq(old_scenario.schema_version, 1)
	assert_not_null(ScenarioDef.from_dict(old_scenario.to_dict(),
		_old_content["rulesets"], _old_content["decks"]),
		"the published version 1 scenario remains loadable")
	var state: Dictionary = BattleFactory.begin(_content, SCENARIO_ID,
		"rt.battle.c02_mixed_schema", 1713)
	assert_eq(String(state["objective"]), "defeat_or_escape")
	assert_eq(state["escape_cells"], [EXIT])


func test_v10_defeat_still_acts_like_v11_defeat() -> void:
	if _content.is_empty():
		return
	var raw_v11: Dictionary = _content["scenarios"][SCENARIO_ID].to_dict()
	raw_v11["objective"] = "defeat"
	var raw_v10 := raw_v11.duplicate(true)
	raw_v10["schema_version"] = 10
	var scenario_v11: RtScenarioDef = ScenarioDef.from_dict(raw_v11,
		_content["rulesets"], _content["decks"])
	var scenario_v10: RtScenarioDef = ScenarioDef.from_dict(raw_v10,
		_content["rulesets"], _content["decks"])
	assert_not_null(scenario_v11)
	assert_not_null(scenario_v10)
	if scenario_v11 == null or scenario_v10 == null:
		return
	# Keep the test content pin identical to isolate schema/objective behavior.
	var bundle_v11 := _content.duplicate()
	bundle_v11["scenarios"] = _content["scenarios"].duplicate()
	bundle_v11["scenarios"][SCENARIO_ID] = scenario_v11
	var bundle_v10 := _content.duplicate()
	bundle_v10["scenarios"] = _content["scenarios"].duplicate()
	bundle_v10["scenarios"][SCENARIO_ID] = scenario_v10
	var battle_id := "rt.battle.c02_v10_defeat_compat"
	var newer: Dictionary = BattleFactory.begin(bundle_v11, SCENARIO_ID, battle_id, 1713)
	var older: Dictionary = BattleFactory.begin(bundle_v10, SCENARIO_ID, battle_id, 1713)
	assert_eq(older, newer, "schema 10 and 11 defeat initialize identical reducer state")
	older = _commit_draft(older)
	newer = _commit_draft(newer)
	if older.is_empty() or newer.is_empty():
		return
	assert_eq(older, newer)
	for index in 60:
		var old_step: Dictionary = BattleStep.step(older, [])
		var new_step: Dictionary = BattleStep.step(newer, [])
		assert_true(bool(old_step.get("ok", false)))
		assert_true(bool(new_step.get("ok", false)))
		if not bool(old_step.get("ok", false)) or not bool(new_step.get("ok", false)):
			return
		assert_eq(old_step["state"], new_step["state"])
		assert_eq(old_step["events"], new_step["events"])
		older = old_step["state"]
		newer = new_step["state"]


func test_living_companion_must_leave_before_hero_retreat_finishes() -> void:
	var state := _controlled_opening("party_hold")
	if state.is_empty():
		return
	_place(state, "hero", EXIT)
	_place(state, "companion", [6, 0])
	for index in ObjectiveRules.ESCAPE_TICKS - 1:
		state = _step(state)
		if state.is_empty():
			return
	assert_eq(int(state["actors"]["hero"]["escape_progress"]), 89)
	assert_false(bool(state["actors"]["hero"]["is_escaped"]))
	assert_eq(String(state["terminal_result"]), "")
	state = _step(state)
	if state.is_empty():
		return
	assert_true(bool(state["actors"]["hero"]["is_escaped"]))
	assert_eq(GridRules.occupant_at(state["occupancy"], EXIT), "")
	assert_eq(String(state["terminal_result"]), "",
		"a living companion still on the board prevents hero-only retreat")
	_place(state, "companion", EXIT)
	for index in ObjectiveRules.ESCAPE_TICKS:
		state = _step(state)
		if state.is_empty():
			return
	assert_true(bool(state["actors"]["companion"]["is_escaped"]))
	assert_eq(String(state["terminal_result"]), "escape")


func test_exit_hold_resets_on_damage_and_hard_control() -> void:
	var state := _controlled_opening("interruption")
	if state.is_empty():
		return
	_place(state, "hero", EXIT)
	state["actors"]["hero"]["escape_progress"] = 43
	var tick := int(state["combat_tick"])
	var damaged: Dictionary = ObjectiveRules.resolve_tick(state, tick,
		[{"kind": "hit", "target_id": "hero", "damage": 1}])
	assert_true(bool(damaged.get("ok", false)))
	if not bool(damaged.get("ok", false)):
		return
	assert_eq(int(damaged["state"]["actors"]["hero"]["escape_progress"]), 0)
	assert_true(_has_event(damaged["events"], "escape_progress_reset", "hero"))
	state = damaged["state"]
	state["actors"]["hero"]["escape_progress"] = 43
	state["actors"]["hero"]["hard_cc_until_tick"] = tick + 2
	var controlled: Dictionary = ObjectiveRules.resolve_tick(state, tick, [])
	assert_true(bool(controlled.get("ok", false)))
	if bool(controlled.get("ok", false)):
		assert_eq(int(controlled["state"]["actors"]["hero"]["escape_progress"]), 0)
		assert_true(_has_event(controlled["events"], "escape_progress_reset", "hero"))


func test_last_enemy_down_precedes_escape_and_hero_down_precedes_exit() -> void:
	var win := _controlled_opening("win_tie")
	if win.is_empty():
		return
	_place(win, "hero", EXIT)
	_place(win, "blade", [6, 0])
	win["actors"]["hero"]["escape_progress"] = 79
	win["actors"]["blade"]["stats"]["hp"] = 1
	_down(win, "archer")
	_down(win, "netter")
	_escape_companion(win)
	var start_win: Dictionary = BattleStep.step(win, [_command(win, "hero",
		"manual", "basic_attack", {"target_id": "blade"})])
	assert_true(bool(start_win.get("ok", false)), str(start_win.get("diagnostics", [])))
	if not bool(start_win.get("ok", false)):
		return
	win = start_win["state"]
	for index in 9:
		win = _step(win)
		if win.is_empty():
			return
	assert_eq(int(win["actors"]["hero"]["escape_progress"]), 89)
	var won := _step(win)
	if won.is_empty():
		return
	assert_eq(String(won["terminal_result"]), "player_win",
		"a real same-tick last-enemy hit wins before exit progress reaches 90")
	assert_eq(int(won["actors"]["hero"]["escape_progress"]), 89)
	assert_false(bool(won["actors"]["hero"]["is_escaped"]))
	var loss := _controlled_opening("defeat_tie")
	if loss.is_empty():
		return
	_place(loss, "hero", EXIT)
	_place(loss, "blade", [6, 0])
	loss["actors"]["hero"]["escape_progress"] = 79
	loss["actors"]["hero"]["stats"]["hp"] = 1
	_escape_companion(loss)
	var start_loss: Dictionary = BattleStep.step(loss, [_command(loss, "blade",
		"manual", "basic_attack", {"target_id": "hero"})])
	assert_true(bool(start_loss.get("ok", false)), str(start_loss.get("diagnostics", [])))
	if not bool(start_loss.get("ok", false)):
		return
	loss = start_loss["state"]
	for index in 9:
		loss = _step(loss)
		if loss.is_empty():
			return
	assert_eq(int(loss["actors"]["hero"]["escape_progress"]), 89)
	var defeated := _step(loss)
	if defeated.is_empty():
		return
	assert_eq(String(defeated["terminal_result"]), "defeat",
		"a real same-tick hero knockout beats exit progress")
	assert_eq(int(defeated["actors"]["hero"]["escape_progress"]), 89)


func test_escaped_hero_and_last_ally_casualty_complete_party_escape() -> void:
	var state := _controlled_opening("last_ally")
	if state.is_empty():
		return
	_place(state, "hero", EXIT)
	state["actors"]["hero"]["escape_progress"] = 90
	state["actors"]["hero"]["is_escaped"] = true
	state["occupancy"].erase(GridRules.occupancy_entry(EXIT, "hero"))
	_down(state, "companion")
	assert_eq(HitRules._terminal_result(state, int(state["combat_tick"])), "",
		"an escaped hero remains a living party member for the mixed outcome")
	state = _step(state)
	if not state.is_empty():
		assert_eq(String(state["terminal_result"]), "escape",
			"the legacy party rule ignores the last ally once downed")


func test_checkpoint_replay_resolves_the_same_exit_terminal() -> void:
	if _old_content.is_empty():
		return
	var state := _controlled_opening("replay")
	if state.is_empty():
		return
	_place(state, "hero", EXIT)
	state["actors"]["hero"]["escape_progress"] = 88
	state["actors"]["companion"]["is_escaped"] = true
	state["occupancy"].erase(GridRules.occupancy_entry(
		[int(state["actors"]["companion"]["cell_x"]),
		int(state["actors"]["companion"]["cell_y"])], "companion"))
	var captured := SnapshotCodec.capture_checkpoint(state)
	assert_true(bool(captured.get("ok", false)))
	if not bool(captured.get("ok", false)):
		return
	var checkpoint := SnapshotCodec.encode_checkpoint(captured["checkpoint"])
	assert_true(bool(SnapshotCodec.decode_checkpoint(checkpoint, _content).get("ok", false)))
	assert_false(bool(SnapshotCodec.decode_checkpoint(checkpoint,
		_old_content).get("ok", false)), "the new content pin rejects the old bundle")
	var begun := SnapshotCodec.begin(state)
	assert_true(bool(begun.get("ok", false)))
	if not bool(begun.get("ok", false)):
		return
	var transcript: Dictionary = begun["transcript"]
	for index in 2:
		var result: Dictionary = BattleStep.step(state, [])
		assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
		if not bool(result.get("ok", false)):
			return
		var appended := SnapshotCodec.append_step(transcript, state, [], result)
		assert_true(bool(appended.get("ok", false)))
		if not bool(appended.get("ok", false)):
			return
		transcript = appended["transcript"]
		state = result["state"]
	assert_eq(String(state["terminal_result"]), "escape")
	var verified := ReplayVerifier.verify(checkpoint, _content, transcript)
	assert_true(bool(verified.get("ok", false)), String(verified.get("diagnostic", "")))
	if bool(verified.get("ok", false)):
		assert_eq(String(verified["final_state_hash"]), StateHash.of(state))


func test_promoted_start_supports_companion_withdraw_then_hero_exit() -> void:
	var state := _opening("live_route")
	if state.is_empty():
		return
	var opening_commands: Array[Dictionary] = [
		_command(state, "hero", "manual", "set_mode", {"mode": "manual"}),
		_command(state, "companion", "manual", "set_order",
			{"order": "withdraw", "cell": EXIT}),
	]
	var opened: Dictionary = BattleStep.step(state, opening_commands)
	assert_true(bool(opened.get("ok", false)), str(opened.get("diagnostics", [])))
	if not bool(opened.get("ok", false)):
		return
	state = opened["state"]
	assert_eq(String(state["actors"]["companion"]["party_order_kind"]), "withdraw")
	assert_eq([int(state["actors"]["companion"]["party_order_cell_x"]),
		int(state["actors"]["companion"]["party_order_cell_y"])], EXIT)
	var hero_path := [[1, 2], [1, 1], [1, 0], [2, 0], [3, 0], [4, 0], [5, 0], [6, 0]]
	var companion_exit_tick := -1
	var hero_exit_tick := -1
	var last_diagnostic := ""
	var hero_route: Array = []
	var companion_route: Array = []
	var issued_hero_moves: Array = []
	for index in 1600:
		if not String(state["terminal_result"]).is_empty():
			break
		if String(state["phase"]) == "draft":
			state = _commit_draft(state)
			if state.is_empty():
				return
			continue
		var commands: Array[Dictionary] = []
		var hero: Dictionary = state["actors"]["hero"]
		if not bool(hero["is_downed"]) and not bool(hero["is_escaped"]) \
				and not bool(hero["is_moving"]):
			var cell := [int(hero["cell_x"]), int(hero["cell_y"])]
			var next_cell: Array = []
			if cell == EXIT:
				pass
			elif bool(state["actors"]["companion"]["is_escaped"]) and cell == [6, 0]:
				next_cell = EXIT
			else:
				var position := hero_path.find(cell)
				if position == -1:
					next_cell = hero_path[0]
				elif position + 1 < hero_path.size():
					next_cell = hero_path[position + 1]
			if not next_cell.is_empty():
				assert_eq(absi(int(cell[0]) - int(next_cell[0])) \
					+ absi(int(cell[1]) - int(next_cell[1])), 1,
					"scripted player moves stay cardinally adjacent")
				issued_hero_moves.append({"tick": int(state["combat_tick"]),
					"cell": next_cell.duplicate()})
				commands.append(_command(state, "hero", "manual", "move",
					{"cell": next_cell}))
		var step_tick := int(state["combat_tick"])
		var result: Dictionary = BattleStep.step(state, commands)
		assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
		if not bool(result.get("ok", false)):
			return
		state = result["state"]
		if not (result.get("diagnostics", []) as Array).is_empty():
			last_diagnostic = str(result["diagnostics"])
		for event_value in result.get("events", []):
			var event: Dictionary = event_value
			if String(event.get("kind", "")) != "move_started":
				continue
			if String(event.get("actor_id", "")) == "hero":
				hero_route.append({"tick": step_tick,
					"cell": event.get("to", [])})
			elif String(event.get("actor_id", "")) == "companion":
				companion_route.append({"tick": step_tick,
					"cell": event.get("to", [])})
		if bool(state["actors"]["companion"]["is_escaped"]) and companion_exit_tick < 0:
			companion_exit_tick = int(state["combat_tick"])
		if bool(state["actors"]["hero"]["is_escaped"]) and hero_exit_tick < 0:
			hero_exit_tick = int(state["combat_tick"])
	print("C02 live retreat: result=%s tick=%d hero=%s hp=%d companion=%s hp=%d companion_exit=%d hero_exit=%d issued_hero_moves=%s hero_route=%s companion_route=%s last_diagnostic=%s" % [
		String(state["terminal_result"]), int(state["combat_tick"]),
		str([state["actors"]["hero"]["cell_x"], state["actors"]["hero"]["cell_y"]]),
		int(state["actors"]["hero"]["stats"]["hp"]),
		str([state["actors"]["companion"]["cell_x"], state["actors"]["companion"]["cell_y"]]),
		int(state["actors"]["companion"]["stats"]["hp"]),
		companion_exit_tick, hero_exit_tick, str(issued_hero_moves),
		str(hero_route), str(companion_route),
		last_diagnostic])
	assert_gt(companion_exit_tick, 0,
		"the real promoted companion must reach and hold the authored E cell")
	assert_gt(int(state["actors"]["companion"]["stats"]["hp"]), 0,
		"the exit route works with a living companion")
	assert_gt(hero_exit_tick, companion_exit_tick,
		"the hero uses E only after the living companion vacates it")
	assert_eq(String(state["terminal_result"]), "escape")


func _controlled_opening(suffix: String) -> Dictionary:
	var state := _opening(suffix)
	if state.is_empty():
		return {}
	for actor_value in state["actors"].values():
		var actor: Dictionary = actor_value
		actor["control_mode"] = "manual"
		actor["policy_pending_kind"] = ""
		actor["policy_next_evaluate_tick"] = 2147483647
	return state


func _opening(suffix: String) -> Dictionary:
	if _content.is_empty():
		return {}
	var state_value: Variant = BattleFactory.begin(_content, SCENARIO_ID,
		"rt.battle.c02_mixed_%s" % suffix, 1713)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return {}
	var state: Dictionary = state_value
	return _commit_draft(state)


func _commit_draft(state: Dictionary) -> Dictionary:
	var commands: Array[Dictionary] = []
	for actor_id_value in state["draft_pending_actors"]:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var candidates: Array = actor["deck_state"]["candidates"]
		var count := mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
		commands.append(_command(state, actor_id, "session", "draft_commit",
			{"card_instance_ids": candidates.slice(0, count)}))
	var drafted: Dictionary = BattleStep.step(state, commands)
	assert_true(bool(drafted.get("ok", false)), str(drafted.get("diagnostics", [])))
	if not bool(drafted.get("ok", false)):
		return {}
	state = drafted["state"]
	assert_eq(String(state["phase"]), "action")
	return state


func _command(state: Dictionary, actor_id: String, source: String, kind: String,
		payload: Dictionary) -> Dictionary:
	return {"schema_version": 1, "battle_id": state["battle_id"],
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(state["actors"][actor_id]["last_command_seq"]) + 1,
		"request_id": "c02_mixed_%s_%s_%d" % [actor_id, kind, int(state["combat_tick"])],
		"actor_id": actor_id, "source": source, "kind": kind, "payload": payload}


func _place(state: Dictionary, actor_id: String, cell: Array) -> void:
	var actor: Dictionary = state["actors"][actor_id]
	state["occupancy"].erase(GridRules.occupancy_entry(
		[int(actor["cell_x"]), int(actor["cell_y"])], actor_id))
	actor["cell_x"] = int(cell[0])
	actor["cell_y"] = int(cell[1])
	state["occupancy"].append(GridRules.occupancy_entry(cell, actor_id))
	state["occupancy"].sort()


func _down(state: Dictionary, actor_id: String) -> void:
	var actor: Dictionary = state["actors"][actor_id]
	state["occupancy"].erase(GridRules.occupancy_entry(
		[int(actor["cell_x"]), int(actor["cell_y"])], actor_id))
	actor["is_downed"] = true
	actor["downed_tick"] = int(state["combat_tick"]) - 1
	actor["stats"]["hp"] = 0
	actor["action_phase"] = "downed"


func _escape_companion(state: Dictionary) -> void:
	var companion: Dictionary = state["actors"]["companion"]
	state["occupancy"].erase(GridRules.occupancy_entry(
		[int(companion["cell_x"]), int(companion["cell_y"])], "companion"))
	companion["is_escaped"] = true
	companion["escape_progress"] = ObjectiveRules.ESCAPE_TICKS


func _step(state: Dictionary) -> Dictionary:
	var result: Dictionary = BattleStep.step(state, [])
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	return result.get("state", {}) if bool(result.get("ok", false)) else {}


func _has_event(events: Array, kind: String, actor_id: String) -> bool:
	for event_value in events:
		var event: Dictionary = event_value
		if String(event.get("kind", "")) == kind \
				and String(event.get("actor_id", "")) == actor_id:
			return true
	return false
