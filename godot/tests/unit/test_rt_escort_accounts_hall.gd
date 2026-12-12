extends GutTest
## Detached indoor geometry, reused source candidates and canonical movement/shot evidence.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/experiments/escort_accounts_hall_v1"
const HERO_SOURCE_DIR := "res://labs/combat_rt_lab/data/experiments/d01_mass_grave_1v2_v1"
const PUDAO_SOURCE_DIR := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1"
const ENCOUNTER_PATH := "res://labs/combat_lab/data/encounters/escort_chain_grab.json"
const SCENARIO_ID := "rt.scenario.escort_accounts_hall_trial_v1"
const RULESET_ID := "rt.ruleset.escort_accounts_hall_trial_v1"
const KNIFE_ID := "rt.skill.world_candidate_liuye_feidao"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const ReplayVerifier = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const ROWS := ["##############", "#....##..#...#", "#............#", "#..#.........#",
	"#........#...#", "#.....#..#...#", ".............#", ".............#",
	"#........#...#", "##############"]
const STARTS := {"player": [2, 7], "looter": [5, 6], "chain_guard": [7, 2]}

var _content: Dictionary = {}


func before_all() -> void:
	var loaded: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if loaded is Dictionary:
		_content = loaded


func test_closed_bundle_reuses_source_candidates_and_explicitly_omits_qinna() -> void:
	if _content.is_empty():
		return
	var scenario: RtScenarioDef = _content["scenarios"][SCENARIO_ID]
	var ruleset: RtRulesetDef = _content["rulesets"][RULESET_ID]
	assert_eq([scenario.width, scenario.height], [14, 10])
	assert_eq(scenario.terrain, ROWS)
	assert_eq(ruleset.board_cell_limit, 140)
	assert_eq(scenario.objective, "defeat", "crossing an open doorway does not settle combat")
	assert_eq(scenario.navigation_policy, "best_path_v1")
	assert_eq(scenario.reinforcements, [])
	assert_eq(scenario.tile_metadata, {"traversal_costs": [], "cover_cells": []},
		"wood, stone and mud art do not invent slowdown or cover bonuses")
	assert_eq([ruleset.deck_size, ruleset.draft_offer_size, ruleset.draft_select_count,
		ruleset.prepared_limit, ruleset.draft_period_ticks], [8, 5, 3, 3, 600])
	var encounter: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(ENCOUNTER_PATH))
	for unit: Dictionary in scenario.units:
		var source_id := "chain" if unit["unit_id"] == "chain_guard" else String(unit["unit_id"])
		var source: Dictionary = {}
		for entry: Dictionary in encounter["units"]:
			if entry["id"] == source_id:
				source = entry
		assert_false(source.is_empty())
		if source.is_empty():
			return
		var old_stats: Dictionary = source["character"]["stats"]
		var stats: Dictionary = unit["stats"]
		assert_eq(unit["cell"], STARTS[unit["unit_id"]])
		assert_eq([stats["hp"], stats["hp_max"]], [int(old_stats["hp"]), int(old_stats["hp"])])
		assert_eq([stats["qi"], stats["qi_max"]], [int(old_stats["inner"]), int(old_stats["inner"])])
		assert_eq(stats["attack"], floori(float(old_stats["attack"]) / 5.0))
		assert_eq(stats["defense"], floori(float(old_stats["defense"]) / 5.0))
		assert_eq(stats["speed"], int(old_stats["speed"]))
		assert_eq(stats["evasion"], int(old_stats["evasion"]))
		assert_eq(unit["qi_regen_per_legacy_turn"], int(source["qi_regen"]))
		var expected_poise := 40 if unit["unit_id"] == "player" else 35
		assert_eq([stats["poise"], stats["poise_max"]], [expected_poise, expected_poise],
			"poise is detached starting tuning; the source has no poise stat")
		var deck: RtDeckDef = _content["decks"][unit["deck_id"]]
		assert_eq(deck.cards.size(), 8 if unit["unit_id"] == "player" else 2)
		if unit["unit_id"] != "player":
			for card: Dictionary in deck.cards:
				assert_eq(card["skill_id"], "rt.skill.world_candidate_pudao_kan",
					"chain's unsupported cripple/qinna is omitted, not replaced by invented pull")
	var hero_source: Dictionary = ContentLoader.load_directory(HERO_SOURCE_DIR)
	var blade_source: Dictionary = ContentLoader.load_directory(PUDAO_SOURCE_DIR)
	for skill_id: String in _content["skills"]:
		var source_content := blade_source if skill_id.ends_with("pudao_kan") else hero_source
		assert_eq((_content["skills"][skill_id] as RtSkillDef).to_dict(),
			(source_content["skills"][skill_id] as RtSkillDef).to_dict(),
			"this layout slice reuses reviewed detached skill profiles")
	assert_false(_content["skills"].has("rt.skill.world_candidate_qinna"))
	assert_ne(_content["content_hash"], hero_source["content_hash"])


func test_two_wide_door_pairs_form_a_loop_with_no_outside_partition_bypass() -> void:
	if _content.is_empty():
		return
	var scenario: RtScenarioDef = _content["scenarios"][SCENARIO_ID]
	var board := {"width": 14, "height": 10, "terrain": scenario.terrain}
	for y in [2, 3, 6, 7]:
		var direct := RtGridRules.best_path(board, [8, y], [[10, y]])
		assert_eq(direct.get("positions", []), [[8, y], [9, y], [10, y]],
			"both cells of each two-cell doorway are open")
	for y in [0, 1, 4, 5, 8, 9]:
		assert_false(RtGridRules.is_walkable(board, [9, y]))
	var upper_closed := ["9,2=closed", "9,3=closed"]
	var lower_closed := ["9,6=closed", "9,7=closed"]
	var lower_route := RtGridRules.best_path(board, [8, 2], [[10, 2]], upper_closed)
	var upper_route := RtGridRules.best_path(board, [8, 7], [[10, 7]], lower_closed)
	assert_false(lower_route.is_empty(), "closing the upper pair leaves the lower entry")
	assert_false(upper_route.is_empty(), "closing the lower pair leaves the upper entry")
	if not lower_route.is_empty():
		assert_true((lower_route["positions"] as Array).has([9, 6]) \
			or (lower_route["positions"] as Array).has([9, 7]))
	if not upper_route.is_empty():
		assert_true((upper_route["positions"] as Array).has([9, 2]) \
			or (upper_route["positions"] as Array).has([9, 3]))
	var both_closed := upper_closed + lower_closed
	assert_eq(RtGridRules.best_path(board, [2, 7], [[11, 5]], both_closed), {},
		"the main entrance cannot bypass the closed partition through the outer boundary")
	for cell: Array in [[-1, 6], [14, 6], [9, -1], [9, 10], [3, 3], [6, 5], [5, 1], [6, 1]]:
		assert_false(RtGridRules.is_walkable(board, cell))


func test_kernel_walks_lower_entry_side_room_and_upper_return_without_overlap() -> void:
	if _content.is_empty():
		return
	var state := _begin_manual({})
	if state.is_empty():
		return
	var route := [[3, 7], [4, 7], [5, 7], [6, 7], [7, 7], [8, 7], [9, 7],
		[10, 7], [10, 6], [10, 5], [10, 4], [10, 3], [10, 2], [9, 2], [8, 2]]
	for target: Array in route:
		state = _move_to(state, target)
		if state.is_empty():
			return
	assert_eq(_cell(state, "player"), [8, 2])
	assert_lt(int(state["combat_tick"]), 600, "the loop stays inside one normal draft interval")


func test_kernel_rejects_partition_pillar_and_cargo_movement() -> void:
	if _content.is_empty():
		return
	for pair: Array in [[[8, 4], [9, 4]], [[2, 3], [3, 3]], [[4, 1], [5, 1]]]:
		var state := _begin_manual({"player": pair[0]})
		if state.is_empty():
			return
		var result := BattleStep.step(state, [_command(state, "player", "move", {"cell": pair[1]})])
		assert_true(bool(result.get("ok", false)))
		if not bool(result.get("ok", false)):
			return
		assert_eq(_cell(result["state"], "player"), pair[0])
		assert_false(result["state"]["actors"]["player"]["is_moving"])
		assert_true((result["diagnostics"] as Array).has("illegal cardinal destination for player"))


func test_released_knives_stop_at_partition_pillar_and_cargo_but_cross_open_door() -> void:
	if _content.is_empty():
		return
	for pair: Array in [[[8, 4], [10, 4]], [[2, 3], [4, 3]], [[4, 1], [7, 1]]]:
		var blocked := _shoot_case(pair[0], pair[1])
		assert_true(blocked.get("expired", false))
		assert_false(blocked.get("contact", true))
		assert_eq(blocked.get("reason", ""), "blocked_or_out_of_bounds")
		assert_eq(blocked.get("target_hp", -1), 55, "wall blocking precedes any accuracy/damage roll")
	var open := _shoot_case([8, 2], [10, 2])
	assert_true(open.get("contact", false), "the same skill crosses an authored open doorway")
	assert_false(open.get("expired", true))


func test_mid_movement_checkpoint_restores_and_command_segment_replays_identically() -> void:
	if _content.is_empty():
		return
	var state := _begin_manual({})
	if state.is_empty():
		return
	var start := BattleStep.step(state, [_command(state, "player", "move", {"cell": [3, 7]})])
	assert_true(bool(start.get("ok", false)))
	if not bool(start.get("ok", false)):
		return
	state = start["state"]
	assert_true(state["actors"]["player"]["is_moving"])
	var captured := SnapshotCodec.capture_checkpoint(state)
	assert_true(bool(captured.get("ok", false)))
	if not bool(captured.get("ok", false)):
		return
	var encoded := SnapshotCodec.encode_checkpoint(captured["checkpoint"])
	var restored := SnapshotCodec.decode_checkpoint(encoded, _content)
	assert_true(bool(restored.get("ok", false)), String(restored.get("diagnostic", "")))
	if not bool(restored.get("ok", false)):
		return
	assert_eq(restored["state"], state)
	var begun := SnapshotCodec.begin(state)
	assert_true(bool(begun.get("ok", false)))
	if not bool(begun.get("ok", false)):
		return
	var transcript: Dictionary = begun["transcript"]
	for index in 24:
		var commands: Array = []
		if index == 12:
			commands.append(_command(state, "player", "move", {"cell": [4, 7]}))
		var result := BattleStep.step(state, commands)
		assert_true(bool(result.get("ok", false)))
		if not bool(result.get("ok", false)):
			return
		var appended := SnapshotCodec.append_step(transcript, state, commands, result)
		assert_true(bool(appended.get("ok", false)))
		if not bool(appended.get("ok", false)):
			return
		transcript = appended["transcript"]
		state = result["state"]
	assert_eq(_cell(state, "player"), [4, 7])
	var verified := ReplayVerifier.verify(encoded, _content, transcript)
	assert_true(bool(verified.get("ok", false)), String(verified.get("diagnostic", "")))
	if bool(verified.get("ok", false)):
		assert_eq(verified["state"], state)
		assert_eq(verified["final_state_hash"], StateHash.of(state))


func _begin_manual(starts: Dictionary, require_knife: bool = false) -> Dictionary:
	# A factory-authored test variant freezes foes; it is not a live NPC mode mutation.
	var scenario: Dictionary = (_content["scenarios"][SCENARIO_ID] as RtScenarioDef).to_dict()
	for unit: Dictionary in scenario["units"]:
		unit["control_mode"] = "manual"
		if starts.has(unit["unit_id"]):
			unit["cell"] = starts[unit["unit_id"]]
	var state: Dictionary = {}
	for seed_value in range(71900, 71916):
		var value: Variant = BattleFactory.begin_with_scenario(_content, scenario,
			"rt.battle.escort_accounts_hall_test", seed_value)
		assert_typeof(value, TYPE_DICTIONARY)
		if not (value is Dictionary):
			return {}
		state = value
		if not require_knife or not _offered_knife(state).is_empty():
			break
	if require_knife:
		assert_false(_offered_knife(state).is_empty(), "a bounded deterministic seed supplies the test shot")
		if _offered_knife(state).is_empty():
			return {}
	var commands: Array = []
	for actor_id: String in state["actors"]:
		var offered: Array = state["actors"][actor_id]["deck_state"]["candidates"]
		var chosen := offered.slice(0, mini(3, offered.size()))
		if actor_id == "player" and require_knife:
			var knife := _offered_knife(state)
			chosen.erase(knife)
			chosen.push_front(knife)
			chosen = chosen.slice(0, 3)
		commands.append(_command(state, actor_id, "draft_commit", {"card_instance_ids": chosen}))
	var result := BattleStep.step(state, commands)
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	if not bool(result.get("ok", false)):
		return {}
	assert_eq(result["state"]["phase"], "action")
	return result["state"]


func _move_to(state: Dictionary, target: Array) -> Dictionary:
	var commands := [_command(state, "player", "move", {"cell": target})]
	for index in 12:
		var result := BattleStep.step(state, commands if index == 0 else [])
		assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
		if not bool(result.get("ok", false)):
			return {}
		state = result["state"]
		var occupied_keys := {}
		for actor_id: String in state["actors"]:
			var key := RtGridRules.cell_key(_cell(state, actor_id))
			assert_false(occupied_keys.has(key), "kernel movement never stacks actors")
			occupied_keys[key] = true
		if _cell(state, "player") == target and not state["actors"]["player"]["is_moving"]:
			return state
	assert_eq(_cell(state, "player"), target, "manual cardinal move must finish within its 8-tick commitment")
	return {}


func _shoot_case(origin: Array, target: Array) -> Dictionary:
	var state := _begin_manual({"player": origin, "looter": target}, true)
	if state.is_empty():
		return {}
	var head := String(state["actors"]["player"]["deck_state"]["prepared"][0])
	var commands := [_command(state, "player", "play_prepared",
		{"card_instance_id": head, "target_id": "looter"})]
	var out := {"expired": false, "contact": false, "reason": "", "target_hp": -1}
	for index in 32:
		var result := BattleStep.step(state, commands if index == 0 else [])
		assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
		if not bool(result.get("ok", false)):
			return {}
		state = result["state"]
		for event: Dictionary in result["events"]:
			if event.get("kind", "") == "projectile_expired":
				out["expired"] = true
				out["reason"] = String(event["reason"])
			elif event.get("kind", "") == "projectile_contact":
				out["contact"] = true
		if out["expired"] or out["contact"]:
			break
	out["target_hp"] = int(state["actors"]["looter"]["stats"]["hp"])
	return out


func _offered_knife(state: Dictionary) -> String:
	var deck: Dictionary = state["actors"]["player"]["deck_state"]
	for instance_id: String in deck["candidates"]:
		if deck["skill_by_instance"][instance_id] == KNIFE_ID:
			return instance_id
	return ""


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary) -> Dictionary:
	var seq := int(state["actors"][actor_id]["last_command_seq"]) + 1
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]), "seq": seq,
		"request_id": "indoor_%s_%d" % [actor_id, seq], "actor_id": actor_id,
		"source": "manual", "kind": kind, "payload": payload}


func _cell(state: Dictionary, actor_id: String) -> Array:
	return [int(state["actors"][actor_id]["cell_x"]), int(state["actors"][actor_id]["cell_y"])]
