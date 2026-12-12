extends GutTest
## Opt-in H0/H1 stairs: one geometry oracle, directed cost and canonical occupancy.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/experiments/escort_height_v1"
const FLAT_CONTENT_DIR := "res://labs/combat_rt_lab/data/experiments/escort_walk_cost_v1"
const RULESET_ID := "rt.ruleset.escort_height_trial_v1"
const SCENARIO_ID := "rt.scenario.escort_height_measure_stairs_v1"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const RulesetDef = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const ObservationRules = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const ReplayVerifier = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")

var _content: Dictionary = {}


func before_all() -> void:
	var loaded: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if loaded is Dictionary:
		_content = loaded


func test_authored_height_bundle_round_trip_and_observation_without_actor_height() -> void:
	if _content.is_empty():
		return
	var ruleset: RtRulesetDef = _content["rulesets"][RULESET_ID]
	assert_eq(ruleset.schema_version, 10)
	assert_eq(ruleset.movement_policy, "terrain_stairs_v1")
	var reparsed_rule: RtRulesetDef = RulesetDef.from_dict(ruleset.to_dict())
	assert_not_null(reparsed_rule)
	if reparsed_rule != null:
		assert_eq(reparsed_rule.to_dict(), ruleset.to_dict())
	for scenario: RtScenarioDef in _content["scenarios"].values():
		assert_eq(scenario.schema_version, 13)
		assert_eq([scenario.width, scenario.height], [14, 10])
		assert_eq(scenario.elevation["stair_links"].size(), 8)
		var reparsed: RtScenarioDef = ScenarioDef.from_dict(scenario.to_dict(),
			_content["rulesets"], _content["decks"])
		assert_not_null(reparsed)
		if reparsed != null:
			assert_eq(reparsed.to_dict(), scenario.to_dict())
	var state := _begin(_variant())
	if state.is_empty():
		return
	var board: Dictionary = state["board"]
	assert_eq(board["elevation"]["policy"], "h0_h1_stairs_v1")
	for y in 10:
		for x in 14:
			var cell := [x, y]
			if not RtGridRules.is_walkable(board, cell):
				assert_eq(RtGridRules.height_at(board, cell), -1)
				assert_gt(int(board["elevation"]["blocker_top_rows"][y][x]),
					int(board["elevation"]["height_rows"][y][x]) * 128)
			else:
				assert_eq(RtGridRules.height_at(board, cell), 1 if x >= 10 and x <= 12 else 0)
				assert_eq(int(board["elevation"]["blocker_top_rows"][y][x]), 0)
	var before_hash := StateHash.of(state)
	var observation := ObservationRules.observe(state, "player")
	assert_eq(observation["schema_version"], 11)
	assert_eq(observation["board"]["elevation"], board["elevation"])
	assert_eq(observation["self_cards"]["skill_cooldown_windows"],
		state["actors"]["player"]["deck_state"]["skill_cooldown_windows"])
	(observation["self_cards"]["skill_cooldown_windows"] as Array).append("projection_copy_probe")
	assert_false((state["actors"]["player"]["deck_state"]["skill_cooldown_windows"] as Array).has(
		"projection_copy_probe"), "self cooldown projection cannot mutate canonical state")
	for actor: Dictionary in state["actors"].values():
		assert_false(actor.has("height"))
		assert_false(actor.has("height_level"))
		assert_eq(actor.get("action_step_contact", true), false)
		assert_eq(actor.get("action_aim_z", -1), 0)
		assert_eq(actor.get("action_aim_distance", -1), 0)
	for actor: Dictionary in observation["actors"]:
		assert_false(actor.has("deck_state"))
		assert_false(actor.has("hit_rng_seed"))
		assert_false(actor.has("effect_rng_cursor"))
	assert_eq(StateHash.of(state), before_hash)
	var flat: Variant = ContentLoader.load_directory(FLAT_CONTENT_DIR)
	assert_typeof(flat, TYPE_DICTIONARY)
	if flat is Dictionary:
		var flat_state: Variant = BattleFactory.begin(flat,
			"rt.scenario.escort_walk_cost_measure_normal_v1", "rt.battle.height_flat_compat", 2812)
		assert_typeof(flat_state, TYPE_DICTIONARY)
		if flat_state is Dictionary:
			assert_false(flat_state["board"].has("elevation"))
			assert_eq(ObservationRules.observe(flat_state, "player")["schema_version"], 10)
			assert_false(ObservationRules.observe(flat_state, "player")["self_cards"].has("skill_cooldown_windows"))
			assert_eq(RtGridRules.height_at(flat_state["board"], [2, 7]), 0)
			assert_false(flat_state["actors"]["player"].has("action_step_contact"))
			assert_false(flat_state["actors"]["player"].has("action_aim_z"))
			assert_false(flat_state["actors"]["player"].has("action_aim_distance"))


func test_directed_stairs_apply_extra_before_one_integer_ceiling() -> void:
	var state := _begin(_variant())
	if state.is_empty():
		return
	var board: Dictionary = state["board"]
	for y: int in [2, 3, 6, 7]:
		assert_true(RtGridRules.can_walk_edge(board, [9, y], [10, y]))
		assert_true(RtGridRules.can_walk_edge(board, [10, y], [9, y]))
		assert_eq(RtGridRules.walk_ticks(board, [9, y], [10, y]), 24)
		assert_eq(RtGridRules.walk_ticks(board, [10, y], [9, y]), 20)
		assert_eq(RtGridRules.walk_ticks(board, [9, y], [10, y], 15000), 16)
		assert_eq(RtGridRules.walk_ticks(board, [10, y], [9, y], 15000), 14)
	var single := _tiny_board()
	assert_eq(RtGridRules.walk_ticks(single, [0, 0], [1, 0]), 34)
	assert_eq(RtGridRules.walk_ticks(single, [0, 0], [1, 0], 15000), 23,
		"ceil((26 + 8) / 1.5) once; separate ceilings would incorrectly give 24")
	assert_false(RtGridRules.can_walk_edge(single, [1, 0], [0, 0]), "reverse is never inferred")
	assert_eq(RtGridRules.walk_ticks(single, [1, 0], [0, 0]), -1)
	single["elevation"]["stair_links"] = []
	assert_false(RtGridRules.can_walk_edge(single, [0, 0], [1, 0]))
	assert_eq(RtGridRules.best_path(single, [0, 0], [[1, 0]]), {})
	assert_false(RtGridRules.can_walk_edge(board, [8, 4], [9, 4]))
	assert_false(RtGridRules.can_walk_edge(board, [9, 6], [10, 7]))
	assert_false(RtGridRules.can_walk_edge(board, [0, 6], [-1, 6]))


func test_paths_use_both_double_width_stairs_without_an_outside_bypass() -> void:
	var state := _begin(_variant())
	if state.is_empty():
		return
	var board: Dictionary = state["board"]
	for y: int in [2, 3, 6, 7]:
		for direction: Array in [[[8, y], [11, y]], [[11, y], [8, y]]]:
			var path := RtGridRules.best_path(board, direction[0], [direction[1]])
			assert_eq(path.get("steps", -1), 3)
			assert_eq(path.get("total_cost", -1), _path_ticks(board, path.get("positions", [])))
	var blocked_top := [RtGridRules.occupancy_entry([9, 2], "a"),
		RtGridRules.occupancy_entry([9, 3], "b")]
	var bottom := RtGridRules.best_path(board, [8, 2], [[11, 2]], blocked_top)
	assert_false(bottom.is_empty())
	assert_true(_path_has_link_at(bottom.get("positions", []), [6, 7]))
	var blocked_bottom := [RtGridRules.occupancy_entry([9, 6], "c"),
		RtGridRules.occupancy_entry([9, 7], "d")]
	var top := RtGridRules.best_path(board, [8, 6], [[11, 6]], blocked_bottom)
	assert_false(top.is_empty())
	assert_true(_path_has_link_at(top.get("positions", []), [2, 3]))
	blocked_top.append_array(blocked_bottom)
	assert_eq(RtGridRules.best_path(board, [8, 6], [[11, 6]], blocked_top), {},
		"all four stair lanes blocked leaves no map-edge bypass")
	for path: Dictionary in [top, bottom]:
		var cells: Array = path.get("positions", [])
		for index in range(1, cells.size()):
			assert_true(RtGridRules.can_walk_edge(board, cells[index - 1], cells[index]))
		assert_eq(path.get("total_cost", -1), _path_ticks(board, cells))


func test_schema_gates_and_malformed_elevation_fail_before_factory_construction() -> void:
	if _content.is_empty():
		return
	var raw_rule: Dictionary = (_content["rulesets"][RULESET_ID] as RtRulesetDef).to_dict()
	var old_rule := raw_rule.duplicate(true)
	old_rule["schema_version"] = 9
	assert_null(RulesetDef.from_dict(old_rule))
	assert_push_error("movement_policy")
	var raw := _raw()
	raw["schema_version"] = 12
	raw.erase("elevation")
	_assert_rejected(raw, "terrain_stairs_v1 requires scenario schema_version 13")
	var flat_rule := raw_rule.duplicate(true)
	flat_rule["movement_policy"] = "terrain_average_v1"
	var parsed_flat: RtRulesetDef = RulesetDef.from_dict(flat_rule)
	assert_not_null(parsed_flat)
	if parsed_flat != null:
		assert_null(ScenarioDef.from_dict(_raw(), {RULESET_ID: parsed_flat}, _content["decks"]))
		assert_push_error("scenario schema_version 13 requires terrain_stairs_v1")
	raw = _raw()
	raw["elevation"]["height_rows"].pop_back()
	_assert_rejected(raw, "exactly height rows")
	raw = _raw()
	raw["elevation"]["height_rows"][1][10] = 2
	_assert_rejected(raw, "height_rows")
	raw = _raw()
	raw["elevation"]["blocker_top_rows"][1][10] = 1
	_assert_rejected(raw, "open cells must be zero")
	raw = _raw()
	raw["elevation"]["blocker_top_rows"][0][0] = 0
	_assert_rejected(raw, "blocked cells must exceed floor height")
	raw = _raw()
	raw["elevation"]["blocker_top_rows"][0][0] = 513
	_assert_rejected(raw, "blocker_top_rows")
	raw = _raw()
	raw["elevation"]["stair_links"].append(raw["elevation"]["stair_links"][0].duplicate(true))
	_assert_rejected(raw, "duplicate directed edge")
	for endpoints: Array in [[[8, 2], [9, 2]], [[9, 2], [10, 3]], [[9, 4], [10, 4]]]:
		raw = _raw()
		raw["elevation"]["stair_links"][0]["from"] = endpoints[0]
		raw["elevation"]["stair_links"][0]["to"] = endpoints[1]
		_assert_rejected(raw, "open cardinal endpoints at different heights")
	raw = _raw()
	raw["elevation"]["stair_links"][0]["extra_ticks"] = 1000001
	_assert_rejected(raw, "extra_ticks")
	raw = _raw()
	raw["elevation"]["stair_links"] = []
	_assert_rejected(raw, "无法连通的初始单位")
	raw = _raw()
	raw["units"][0].erase("move_rate_bp")
	_assert_rejected(raw, "move_rate_bp")
	raw = _raw()
	raw["units"][0]["move_rate_bp"] = 1
	raw["elevation"]["stair_links"][0]["extra_ticks"] = 1000000
	_assert_rejected(raw, "walk duration exceeds 1000000 ticks")


func test_actual_stair_move_locks_duration_and_commits_height_only_at_finish() -> void:
	var state := _begin(_variant())
	if state.is_empty():
		return
	var start := int(state["combat_tick"])
	state = _step(state, [_command(state, "player", "move", {"cell": [10, 6]})])
	if state.is_empty():
		return
	assert_eq(state["actors"]["player"]["move_finish_tick"], start + 24)
	state = _set_field(state, "player", "move_rate_bp", 15000)
	state = _until_tick(state, start + 24)
	if state.is_empty():
		return
	assert_true(state["actors"]["player"]["is_moving"])
	assert_eq(_cell(state, "player"), [9, 6])
	assert_eq(RtGridRules.height_at(state["board"], _cell(state, "player")), 0)
	assert_eq(state["actors"]["player"]["move_finish_tick"], start + 24)
	assert_eq(RtGridRules.occupant_at(state["occupancy"], [9, 6]), "player")
	assert_eq(RtGridRules.reservation_at(state["move_reservations"], [10, 6]), "player")
	state = _step(state, [])
	if state.is_empty():
		return
	assert_eq(_cell(state, "player"), [10, 6])
	assert_eq(RtGridRules.height_at(state["board"], _cell(state, "player")), 1)
	assert_false(state["actors"]["player"]["is_moving"])
	assert_eq(state["move_reservations"], [])
	start = int(state["combat_tick"])
	state = _step(state, [_command(state, "player", "move", {"cell": [9, 6]})])
	if state.is_empty():
		return
	assert_eq(state["actors"]["player"]["move_finish_tick"], start + 14,
		"next downhill segment uses the changed rate, including its directed extra")
	state = _until_tick(state, start + 14)
	state = _step(state, [])
	if not state.is_empty():
		assert_eq(_cell(state, "player"), [9, 6])
		assert_eq(RtGridRules.height_at(state["board"], _cell(state, "player")), 0)


func test_cliff_refuses_new_and_retained_intents_and_root_cancels_to_source() -> void:
	var raw := _raw()
	if raw.is_empty():
		return
	var kept: Array = []
	for link: Dictionary in raw["elevation"]["stair_links"]:
		if link["from"] != [9, 6] or link["to"] != [10, 6]:
			kept.append(link)
	raw["elevation"]["stair_links"] = kept
	var state := _begin(_variant(raw))
	if state.is_empty():
		return
	var refused := BattleStep.step(state, [_command(state, "player", "move", {"cell": [10, 6]})])
	assert_true(bool(refused.get("ok", false)))
	assert_true((refused.get("diagnostics", []) as Array).has("illegal cardinal destination for player"))
	if not bool(refused.get("ok", false)):
		return
	state = refused["state"]
	assert_false(state["actors"]["player"]["is_moving"])
	state = _set_field(state, "player", "has_move_intent", true)
	state = _set_field(state, "player", "intent_x", 10)
	state = _set_field(state, "player", "intent_y", 6)
	state = _step(state, [])
	if state.is_empty():
		return
	assert_false(state["actors"]["player"]["is_moving"])
	assert_false(state["actors"]["player"]["has_move_intent"])
	assert_eq(state["move_reservations"], [])
	state = _begin(_variant())
	state = _step(state, [_command(state, "player", "move", {"cell": [10, 6]})])
	state = _until_tick(state, 18)
	state = _set_field(state, "player", "root_until_tick", 40)
	state = _step(state, [])
	if not state.is_empty():
		assert_false(state["actors"]["player"]["is_moving"])
		assert_eq(_cell(state, "player"), [9, 6])
		assert_eq(RtGridRules.height_at(state["board"], _cell(state, "player")), 0)
		assert_eq(state["move_reservations"], [])


func test_actual_reinforcement_inherits_rate_and_takes_a_fourteen_tick_downhill_step() -> void:
	var raw := _raw()
	if raw.is_empty():
		return
	raw["units"][0]["cell"] = [7, 6]
	raw["units"][2]["cell"] = [12, 2]
	var reserve: Dictionary = raw["units"][1].duplicate(true)
	reserve["unit_id"] = "reserve"
	reserve["cell"] = [10, 6]
	reserve["move_rate_bp"] = 15000
	raw["reinforcements"] = [{"at_tick": 2, "units": [reserve]}]
	var content := _variant(raw, false)
	var state := _begin(content)
	state = _until_tick(state, 3)
	if state.is_empty():
		return
	assert_true(state["actors"].has("reserve"), "exercise actual scheduled spawn, not only initial factory")
	if not state["actors"].has("reserve"):
		return
	var actor: Dictionary = state["actors"]["reserve"]
	assert_eq(actor.get("move_rate_bp", -1), 15000)
	assert_eq(actor.get("action_step_contact", true), false)
	assert_eq(actor.get("action_aim_z", -1), 0)
	assert_eq(actor.get("action_aim_distance", -1), 0)
	assert_false(actor.has("height"))
	var start := int(state["combat_tick"])
	state = _step(state, [_command(state, "reserve", "move", {"cell": [9, 6]})])
	if state.is_empty():
		return
	assert_eq(state["actors"]["reserve"]["move_finish_tick"], start + 14)
	state = _until_tick(state, start + 14)
	state = _step(state, [])
	if not state.is_empty():
		assert_eq(_cell(state, "reserve"), [9, 6])
		assert_eq(RtGridRules.height_at(state["board"], _cell(state, "reserve")), 0)
	reserve.erase("move_rate_bp")
	_assert_rejected(raw, "move_rate_bp")
	reserve["move_rate_bp"] = 1
	raw["elevation"]["stair_links"][0]["extra_ticks"] = 1000000
	_assert_rejected(raw, "walk duration exceeds 1000000 ticks")


func test_mid_stair_checkpoint_and_replay_preserve_source_height_and_locked_finish() -> void:
	var content := _variant()
	var state := _begin(content)
	state = _step(state, [_command(state, "player", "move", {"cell": [10, 6]})])
	state = _until_tick(state, 9)
	if state.is_empty():
		return
	var captured := SnapshotCodec.capture_checkpoint(state)
	assert_true(bool(captured.get("ok", false)))
	if not bool(captured.get("ok", false)):
		return
	var encoded := SnapshotCodec.encode_checkpoint(captured["checkpoint"])
	var restored := SnapshotCodec.decode_checkpoint(encoded, content)
	assert_true(bool(restored.get("ok", false)), str(restored.get("diagnostic", "")))
	if not bool(restored.get("ok", false)):
		return
	assert_eq(restored["state"], state)
	assert_eq(state["actors"]["player"]["move_finish_tick"], 24)
	assert_eq(_cell(state, "player"), [9, 6])
	assert_eq(state["move_reservations"], ["10,6=player"])
	var begun := SnapshotCodec.begin(state)
	assert_true(bool(begun.get("ok", false)))
	if not bool(begun.get("ok", false)):
		return
	var transcript: Dictionary = begun["transcript"]
	var cold: Dictionary = restored["state"]
	for index in 42:
		var commands: Array = []
		if int(state["combat_tick"]) == 25:
			commands.append(_command(state, "player", "move", {"cell": [9, 6]}))
		var result := BattleStep.step(state, commands)
		var cold_result := BattleStep.step(cold, commands)
		assert_true(bool(result.get("ok", false)))
		assert_true(bool(cold_result.get("ok", false)))
		if not bool(result.get("ok", false)) or not bool(cold_result.get("ok", false)):
			return
		assert_eq(cold_result["state"], result["state"])
		var appended := SnapshotCodec.append_step(transcript, state, commands, result)
		assert_true(bool(appended.get("ok", false)))
		if not bool(appended.get("ok", false)):
			return
		transcript = appended["transcript"]
		state = result["state"]
		cold = cold_result["state"]
	assert_eq(_cell(state, "player"), [9, 6])
	assert_false(state["actors"]["player"]["is_moving"])
	var verified := ReplayVerifier.verify(encoded, content, transcript)
	assert_true(bool(verified.get("ok", false)), str(verified.get("diagnostic", "")))
	if bool(verified.get("ok", false)):
		assert_eq(verified["state"], state)
		assert_eq(verified["final_state_hash"], StateHash.of(state))


func _raw() -> Dictionary:
	return {} if _content.is_empty() else (_content["scenarios"][SCENARIO_ID] as RtScenarioDef).to_dict()


func _variant(raw: Dictionary = {}, reposition: bool = true) -> Dictionary:
	if _content.is_empty():
		return {}
	var scenario_raw := _raw() if raw.is_empty() else raw.duplicate(true)
	if reposition:
		scenario_raw["units"][0]["cell"] = [9, 6]
		scenario_raw["units"][1]["cell"] = [11, 2]
		scenario_raw["units"][2]["cell"] = [12, 2]
	var scenario: RtScenarioDef = ScenarioDef.from_dict(scenario_raw, _content["rulesets"], _content["decks"])
	assert_not_null(scenario)
	if scenario == null:
		return {}
	var content := _content.duplicate()
	content["scenarios"] = (_content["scenarios"] as Dictionary).duplicate()
	content["scenarios"][SCENARIO_ID] = scenario
	content["content_hash"] = StateHash.of({"source_content": _content["content_hash"],
		"test_scenario": scenario.to_dict()})
	return content


func _begin(content: Dictionary) -> Dictionary:
	if content.is_empty():
		return {}
	var value: Variant = BattleFactory.begin(content, SCENARIO_ID, "rt.battle.height_geometry_test", 2812)
	assert_typeof(value, TYPE_DICTIONARY)
	if not value is Dictionary:
		return {}
	var state: Dictionary = value
	var commands: Array = []
	for actor_id: String in state["draft_pending_actors"]:
		var candidates: Array = state["actors"][actor_id]["deck_state"]["candidates"]
		commands.append(_command(state, actor_id, "draft_commit",
			{"card_instance_ids": candidates.slice(0, mini(3, candidates.size()))}))
	return _step(state, commands)


func _step(state: Dictionary, commands: Array) -> Dictionary:
	if state.is_empty():
		return {}
	var result := BattleStep.step(state, commands)
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	return result["state"] if bool(result.get("ok", false)) else {}


func _until_tick(state: Dictionary, tick: int) -> Dictionary:
	for index in maxi(0, tick - int(state.get("combat_tick", 0))):
		state = _step(state, [])
		if state.is_empty():
			return {}
	assert_eq(int(state["combat_tick"]), tick)
	return state


func _set_field(state: Dictionary, actor_id: String, field: String, value: Variant) -> Dictionary:
	if state.is_empty():
		return {}
	var delta := WorldDelta.from_dict({"target_path": "actors.%s.%s" % [actor_id, field],
		"op": "set", "value": value, "source_system": "combat_rt_lab", "reason": "stair geometry test"})
	var changed: Variant = Reducer.apply(state, [delta])
	assert_typeof(changed, TYPE_DICTIONARY)
	return changed if changed is Dictionary else {}


func _assert_rejected(raw: Dictionary, diagnostic: String) -> void:
	assert_null(ScenarioDef.from_dict(raw, _content["rulesets"], _content["decks"]))
	assert_push_error(diagnostic)


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary) -> Dictionary:
	if state.is_empty():
		return {}
	var seq := int(state["actors"][actor_id]["last_command_seq"]) + 1
	return {"schema_version": 1, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "stairs_%s_%d" % [actor_id, seq], "actor_id": actor_id,
		"source": "manual", "kind": kind, "payload": payload}


func _cell(state: Dictionary, actor_id: String) -> Array:
	return [int(state["actors"][actor_id]["cell_x"]), int(state["actors"][actor_id]["cell_y"])]


func _path_ticks(board: Dictionary, cells: Array) -> int:
	var total := 0
	for index in range(1, cells.size()):
		total += RtGridRules.walk_ticks(board, cells[index - 1], cells[index])
	return total


func _path_has_link_at(cells: Array, rows: Array) -> bool:
	for index in range(1, cells.size()):
		if int(cells[index - 1][0]) == 9 and int(cells[index][0]) == 10 \
				and rows.has(int(cells[index][1])):
			return true
	return false


func _tiny_board() -> Dictionary:
	return {"width": 2, "height": 1, "terrain": [".."],
		"movement_timing": {"policy": "terrain_stairs_v1", "base_ticks": 20, "minimum_ticks": 4},
		"tile_metadata": {"traversal_costs": [], "cover_cells": [], "walk_costs_bp": [
			{"cell": [0, 0], "cost_bp": 8000}, {"cell": [1, 0], "cost_bp": 18000}]},
		"elevation": {"policy": "h0_h1_stairs_v1", "height_rows": [[0, 1]],
			"blocker_top_rows": [[0, 0]],
			"stair_links": [{"from": [0, 0], "to": [1, 0], "extra_ticks": 8}]}}
