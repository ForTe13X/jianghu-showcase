extends GutTest
## Opt-in terrain timing, canonical movement boundaries and frozen legacy compatibility.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/experiments/escort_accounts_hall_v1"
const TERRAIN_CONTENT_DIR := "res://labs/combat_rt_lab/data/experiments/escort_walk_cost_v1"
const MEASURE_NORMAL := "rt.scenario.escort_walk_cost_measure_normal_v1"
const MEASURE_FAST := "rt.scenario.escort_walk_cost_measure_fast_v1"
const LEGACY_SCENARIO := "rt.scenario.escort_accounts_hall_trial_v1"
const LEGACY_RULESET := "rt.ruleset.escort_accounts_hall_trial_v1"
const TEST_SCENARIO := "rt.scenario.walk_timing_test"
const TEST_RULESET := "rt.ruleset.walk_timing_test"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const RulesetDef = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const SkillDef = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const DeckDef = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const ObservationRules = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const ReplayVerifier = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")

# Frozen before M1 edits from 5dc76aa's native indoor launcher transcript, seed 2812.
# All three actors still have draft candidates, no prepared cards, and command seq -1.
const LEGACY_CONTENT_HASH := "38d6b97f0ecbae29a53a4314eeabc6ad39e68e31709d7805d5f490e232f1bb6d"
const LEGACY_OPENING_HASH := "ff5f63e8461da49d29f8ccd9a0a330d6137a615e22384af65c5aacc016a3ab81"
const LEGACY_RULESET_HASH := "22712a6e85b5ab4a4d727ab468d6ce975cbde2b11a1d94caf76afad2ef4b3915"
const LEGACY_SCENARIO_HASH := "f86e6f8aa46150e0e110c8dcc16fd45ea9c246af7fbb97baf29f4853d4d93340"

var _legacy: Dictionary = {}


func before_all() -> void:
	var loaded: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if loaded is Dictionary:
		_legacy = loaded


func test_legacy_definitions_factory_hash_and_path_units_are_unchanged() -> void:
	if _legacy.is_empty():
		return
	assert_eq(_legacy["content_hash"], LEGACY_CONTENT_HASH)
	var ruleset: RtRulesetDef = _legacy["rulesets"][LEGACY_RULESET]
	var scenario: RtScenarioDef = _legacy["scenarios"][LEGACY_SCENARIO]
	assert_eq(StateHash.of(ruleset.to_dict()), LEGACY_RULESET_HASH)
	assert_eq(StateHash.of(scenario.to_dict()), LEGACY_SCENARIO_HASH)
	assert_false(ruleset.to_dict().has("movement_policy"))
	assert_false(ruleset.to_dict().has("minimum_walk_ticks"))
	assert_false(scenario.tile_metadata.has("walk_costs_bp"))
	var value: Variant = BattleFactory.begin(_legacy, LEGACY_SCENARIO,
		"rt.battle.escort_accounts_hall_2812", 2812)
	assert_typeof(value, TYPE_DICTIONARY)
	if not value is Dictionary:
		return
	var state: Dictionary = value
	assert_eq(StateHash.of(state), LEGACY_OPENING_HASH,
		"new schemas must not add fields or change RNG initialization in an old opening")
	assert_false(state["board"].has("movement_timing"))
	for actor: Dictionary in state["actors"].values():
		assert_false(actor.has("move_rate_bp"))
	var observation := ObservationRules.observe(state, "player")
	assert_eq(observation["schema_version"], 9)
	assert_false(observation["board"].has("movement_timing"))
	for actor: Dictionary in observation["actors"]:
		assert_false(actor.has("move_rate_bp"))
	var path := RtGridRules.best_path(state["board"], [2, 7], [[4, 7]])
	assert_eq(path.get("positions", []), [[2, 7], [3, 7], [4, 7]])
	assert_eq(path.get("total_cost", -1), 2, "legacy path costs remain destination-cell units")
	assert_eq(RtGridRules.walk_ticks(state["board"], [2, 7], [3, 7]), -1,
		"a missing timing opt-in cannot silently create terrain movement")
	var npc_commands: Array = []
	var npc_index := 1
	for actor_id: String in ["chain_guard", "looter"]:
		var command := _command(state, actor_id, "draft_commit",
			{"card_instance_ids": state["actors"][actor_id]["deck_state"]["candidates"].duplicate()})
		command["source"] = "npc"
		command["request_id"] = "rt09_auto_draft_%d" % npc_index
		npc_index += 1
		npc_commands.append(command)
	state = _step(state, npc_commands)
	if state.is_empty():
		return
	assert_eq(StateHash.of(state), "7e00ad48f02e90a1d099a9f18bf62b29c633eb55442767f32dbc2e79aa943790",
		"the recorded legacy NPC draft commits preserve their original state hash")
	var player_commit := _command(state, "player", "draft_commit",
		{"card_instance_ids": ["escort_hero_hantan_02", "escort_hero_hengsao_01", "escort_hero_pofeng_01"]})
	player_commit["request_id"] = "rt08_draft_commit_3"
	state = _step(state, [player_commit])
	if not state.is_empty():
		assert_eq(StateHash.of(state), "a86e2754ef637dc9f20f9a932680249bbdd59dfb4a9823ad4f2a16f4b0d3a648",
			"the recorded legacy player commit also preserves its original state hash")


func test_integer_average_rounds_once_and_applies_actor_rate_and_minimum() -> void:
	for pair: Array in [[8000, 16], [10000, 20], [18000, 36]]:
		var board := _board([
			{"cell": [0, 0], "cost_bp": pair[0]}, {"cell": [1, 0], "cost_bp": pair[0]}])
		assert_eq(RtGridRules.walk_ticks(board, [0, 0], [1, 0]), pair[1])
	var mixed := _board([
		{"cell": [0, 0], "cost_bp": 8000}, {"cell": [1, 0], "cost_bp": 18000}])
	assert_eq(RtGridRules.walk_ticks(mixed, [0, 0], [1, 0]), 26)
	assert_eq(RtGridRules.walk_ticks(mixed, [1, 0], [0, 0]), 26,
		"entering and leaving mud share the endpoint average")
	assert_eq(RtGridRules.walk_ticks(mixed, [0, 0], [1, 0], 15000), 18,
		"ceil 17.333 once, without rounding endpoint contributions first")
	assert_eq(RtGridRules.walk_ticks(_board([]), [0, 0], [1, 0]), 20,
		"unlisted passable cells use neutral 10000 bp")
	assert_eq(RtGridRules.walk_ticks(mixed, [0, 0], [1, 0], 1000000), 4,
		"large movement rate cannot erase the minimum commitment")


func test_authored_variants_keep_geometry_and_change_only_the_measured_player_rate() -> void:
	var loaded: Variant = ContentLoader.load_directory(TERRAIN_CONTENT_DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if not loaded is Dictionary or _legacy.is_empty():
		return
	var content: Dictionary = loaded
	assert_eq(content["scenarios"].size(), 3)
	assert_ne(content["content_hash"], LEGACY_CONTENT_HASH)
	var legacy_scenario: RtScenarioDef = _legacy["scenarios"][LEGACY_SCENARIO]
	for scenario: RtScenarioDef in content["scenarios"].values():
		assert_eq([scenario.width, scenario.height, scenario.terrain],
			[legacy_scenario.width, legacy_scenario.height, legacy_scenario.terrain])
		assert_eq(scenario.schema_version, 12)
		var ruleset: RtRulesetDef = content["rulesets"][scenario.ruleset_id]
		assert_eq(ruleset.to_dict().get("movement_policy", ""), "terrain_average_v1")
		assert_eq([ruleset.move_ticks_per_cell, ruleset.to_dict().get("minimum_walk_ticks", -1)], [20, 4])
	var normal: Dictionary = (content["scenarios"][MEASURE_NORMAL] as RtScenarioDef).to_dict()
	var fast: Dictionary = (content["scenarios"][MEASURE_FAST] as RtScenarioDef).to_dict()
	assert_eq(normal["units"][0]["cell"], [4, 7])
	assert_eq(normal["units"][0]["move_rate_bp"], 10000)
	assert_eq(fast["units"][0]["move_rate_bp"], 15000)
	for unit: Dictionary in normal["units"]:
		assert_eq(unit["control_mode"], "manual", "timing comparisons have stationary opponents")
	fast["id"] = normal["id"]
	fast["units"][0]["move_rate_bp"] = normal["units"][0]["move_rate_bp"]
	assert_eq(fast, normal, "movement rate is the only normal/fast setup difference")


func test_authored_stone_wood_mud_steps_complete_on_their_actual_tick_boundaries() -> void:
	var loaded: Variant = ContentLoader.load_directory(TERRAIN_CONTENT_DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if not loaded is Dictionary:
		return
	var content: Dictionary = loaded
	for entry: Array in [[MEASURE_NORMAL, [2, 7], [3, 7], 16],
			[MEASURE_NORMAL, [4, 7], [5, 7], 20], [MEASURE_NORMAL, [0, 7], [1, 7], 36],
			[MEASURE_NORMAL, [1, 7], [2, 7], 26], [MEASURE_FAST, [1, 7], [2, 7], 18]]:
		var raw: Dictionary = (content["scenarios"][entry[0]] as RtScenarioDef).to_dict()
		raw["units"][0]["cell"] = entry[1]
		var begun: Variant = BattleFactory.begin_with_scenario(content, raw,
			"rt.battle.walk_timing_authored", 71912)
		var state := _commit_opening(begun)
		if state.is_empty():
			return
		var start := int(state["combat_tick"])
		state = _step(state, [_command(state, "player", "move", {"cell": entry[2]})])
		if state.is_empty():
			return
		var finish := start + int(entry[3])
		assert_eq(state["actors"]["player"]["move_finish_tick"], finish)
		state = _until_tick(state, finish)
		if state.is_empty():
			return
		assert_true(state["actors"]["player"]["is_moving"])
		assert_eq(_cell(state, "player"), entry[1], "source remains authoritative before finish processing")
		state = _step(state, [])
		if state.is_empty():
			return
		assert_false(state["actors"]["player"]["is_moving"])
		assert_eq(_cell(state, "player"), entry[2], "completion occurs on the exact expected boundary")


func test_walk_helper_rejects_illegal_edges_and_unsafe_durations() -> void:
	var board := _board([], ["..", ".#"])
	for pair: Array in [[[0, 0], [1, 1]], [[0, 0], [2, 0]], [[0, 0], [0, 0]],
			[[0, 1], [1, 1]], [[-1, 0], [0, 0]], [[], [0, 0]]]:
		assert_eq(RtGridRules.walk_ticks(board, pair[0], pair[1]), -1)
	assert_eq(RtGridRules.walk_ticks(board, [0, 0], [1, 0], 0), -1)
	assert_eq(RtGridRules.walk_ticks(board, [0, 0], [1, 0], -1), -1)
	var unsafe := _board([
		{"cell": [0, 0], "cost_bp": 1000000}, {"cell": [1, 0], "cost_bp": 1000000}])
	unsafe["movement_timing"]["base_ticks"] = 1000000
	assert_eq(RtGridRules.walk_ticks(unsafe, [0, 0], [1, 0], 1), -1,
		"duration beyond one million ticks fails before arithmetic can become gameplay")
	var malformed := _board([{"cell": [1, 0], "cost_bp": 0}])
	assert_eq(RtGridRules.walk_ticks(malformed, [0, 0], [1, 0]), -1)
	malformed = _board([])
	malformed["movement_timing"]["policy"] = "unknown"
	assert_eq(RtGridRules.walk_ticks(malformed, [0, 0], [1, 0]), -1)


func test_path_chooses_more_steps_when_their_actual_tick_sum_is_lower() -> void:
	var costs: Array = []
	for x in 5:
		costs.append({"cell": [x, 0], "cost_bp": 8000})
	for x in range(1, 4):
		costs.append({"cell": [x, 1], "cost_bp": 18000})
	var board := _board(costs, [".....", ".....", "....."])
	var expected := [[0, 1], [0, 0], [1, 0], [2, 0], [3, 0], [4, 0], [4, 1]]
	for rate: int in [10000, 15000]:
		var path := RtGridRules.best_path(board, [0, 1], [[4, 1]], [], [], rate)
		assert_eq(path.get("positions", []), expected)
		assert_eq(path.get("steps", -1), 6, "four muddy steps cost more than six stone steps")
		var ticks := _path_ticks(board, path.get("positions", []), rate)
		assert_eq(path.get("total_cost", -1), ticks,
			"preview cost uses the same segment function as accepted movement")
		assert_eq(ticks, 100 if rate == 10000 else 68)
		assert_lt(ticks, _path_ticks(board, [[0, 1], [1, 1], [2, 1], [3, 1], [4, 1]], rate))
	var reserved := [RtGridRules.occupancy_entry([2, 0], "reserved_actor")]
	var avoided := RtGridRules.best_path(board, [0, 1], [[4, 1]], [], reserved)
	assert_false((avoided.get("positions", []) as Array).has([2, 0]))
	assert_eq(avoided.get("total_cost", -1), _path_ticks(board, avoided.get("positions", [])))
	assert_eq(RtGridRules.best_path(board, [0, 1], [[4, 1]],
		[RtGridRules.occupancy_entry([4, 1], "occupant")]), {})


func test_versioned_definitions_factory_and_public_observation_round_trip() -> void:
	var fixture := _fixture()
	if fixture.is_empty():
		return
	var content: Dictionary = fixture["content"]
	var ruleset: RtRulesetDef = content["rulesets"][TEST_RULESET]
	var scenario: RtScenarioDef = content["scenarios"][TEST_SCENARIO]
	assert_eq(ruleset.schema_version, 9)
	assert_eq(ruleset.to_dict().get("movement_policy", ""), "terrain_average_v1")
	assert_eq(ruleset.to_dict().get("minimum_walk_ticks", -1), 4)
	var reparsed_rule: RtRulesetDef = RulesetDef.from_dict(ruleset.to_dict())
	assert_not_null(reparsed_rule)
	if reparsed_rule != null:
		assert_eq(reparsed_rule.to_dict(), ruleset.to_dict())
	assert_eq(scenario.schema_version, 12)
	var reparsed_scenario: RtScenarioDef = ScenarioDef.from_dict(scenario.to_dict(),
		content["rulesets"], content["decks"])
	assert_not_null(reparsed_scenario)
	if reparsed_scenario != null:
		assert_eq(reparsed_scenario.to_dict(), scenario.to_dict())
	var state := _begin_manual(content)
	if state.is_empty():
		return
	assert_eq(state["board"].get("movement_timing", {}),
		{"policy": "terrain_average_v1", "base_ticks": 20, "minimum_ticks": 4})
	assert_eq(state["board"]["tile_metadata"]["walk_costs_bp"],
		scenario.tile_metadata["walk_costs_bp"])
	var before_hash := StateHash.of(state)
	var observed := ObservationRules.observe(state, "player")
	assert_eq(observed["schema_version"], 10)
	assert_eq(observed["board"]["movement_timing"], state["board"]["movement_timing"])
	for actor: Dictionary in observed["actors"]:
		assert_eq(actor.get("move_rate_bp", -1), 10000)
		assert_false(actor.has("deck_rng_cursor"))
		assert_false(actor.has("hit_rng_seed"))
		assert_false(actor.has("effect_rng_cursor"))
		assert_false(actor.has("deck_state"), "other actors' hidden deck state remains private")
	assert_eq(StateHash.of(state), before_hash, "projection cannot mutate timing or RNG")


func test_ruleset_and_scenario_gates_reject_implicit_or_unsafe_timing() -> void:
	var fixture := _fixture()
	if fixture.is_empty():
		return
	var content: Dictionary = fixture["content"]
	var rule: Dictionary = fixture["rules_raw"]
	var raw: Dictionary = rule.duplicate(true)
	raw["movement_policy"] = "teleport"
	_assert_rule_rejected(raw, "movement_policy")
	raw = rule.duplicate(true)
	raw.erase("minimum_walk_ticks")
	_assert_rule_rejected(raw, "minimum_walk_ticks")
	raw = rule.duplicate(true)
	raw["minimum_walk_ticks"] = 0
	_assert_rule_rejected(raw, "minimum_walk_ticks")
	raw = rule.duplicate(true)
	raw["movement_policy"] = "fixed"
	_assert_rule_rejected(raw, "minimum_walk_ticks")
	raw = rule.duplicate(true)
	raw["schema_version"] = 8
	_assert_rule_rejected(raw, "未知键")
	var scenario: Dictionary = fixture["scenario_raw"]
	raw = scenario.duplicate(true)
	raw["schema_version"] = 10
	raw["tile_metadata"].erase("walk_costs_bp")
	for unit: Dictionary in raw["units"]:
		unit.erase("move_rate_bp")
	_assert_scenario_rejected(raw, content, "terrain_average_v1 requires scenario schema_version 12")
	raw = scenario.duplicate(true)
	raw["units"][0].erase("move_rate_bp")
	_assert_scenario_rejected(raw, content, "move_rate_bp")
	raw = scenario.duplicate(true)
	raw["units"][0]["move_rate_bp"] = 0
	_assert_scenario_rejected(raw, content, "move_rate_bp")
	raw = scenario.duplicate(true)
	raw["units"][0]["move_rate_bp"] = 1
	raw["tile_metadata"]["walk_costs_bp"][0]["cost_bp"] = 1000000
	_assert_scenario_rejected(raw, content, "walk duration exceeds 1000000 ticks")
	var old_raw: Dictionary = (_legacy["scenarios"][LEGACY_SCENARIO] as RtScenarioDef).to_dict()
	old_raw["units"][0]["move_rate_bp"] = 10000
	_assert_scenario_rejected(old_raw, _legacy, "move_rate_bp")


func test_walk_metadata_and_reinforcement_rate_are_validated_before_start() -> void:
	var fixture := _fixture()
	if fixture.is_empty():
		return
	var content: Dictionary = fixture["content"]
	var scenario: Dictionary = fixture["scenario_raw"]
	var raw := scenario.duplicate(true)
	raw["tile_metadata"].erase("walk_costs_bp")
	_assert_scenario_rejected(raw, content, "walk_costs_bp")
	raw = scenario.duplicate(true)
	raw["tile_metadata"]["walk_costs_bp"].append(
		(raw["tile_metadata"]["walk_costs_bp"][0] as Dictionary).duplicate(true))
	_assert_scenario_rejected(raw, content, "duplicate")
	raw = scenario.duplicate(true)
	raw["tile_metadata"]["walk_costs_bp"][0]["cell"] = [3, 3]
	_assert_scenario_rejected(raw, content, "open cell")
	for invalid_cost: Variant in [0, 1000001, 1.5]:
		raw = scenario.duplicate(true)
		raw["tile_metadata"]["walk_costs_bp"][0]["cost_bp"] = invalid_cost
		_assert_scenario_rejected(raw, content, "cost_bp")
	var reserve: Dictionary = (scenario["units"][1] as Dictionary).duplicate(true)
	reserve["unit_id"] = "reserve"
	reserve["cell"] = [12, 8]
	raw = scenario.duplicate(true)
	raw["reinforcements"] = [{"at_tick": 100, "units": [reserve]}]
	var valid: RtScenarioDef = ScenarioDef.from_dict(raw, content["rulesets"], content["decks"])
	assert_not_null(valid, "a reinforcement with an explicit bounded rate is legal")
	reserve.erase("move_rate_bp")
	_assert_scenario_rejected(raw, content, "move_rate_bp")
	var fixed_rule_raw: Dictionary = (fixture["rules_raw"] as Dictionary).duplicate(true)
	fixed_rule_raw["movement_policy"] = "fixed"
	fixed_rule_raw["minimum_walk_ticks"] = 0
	var fixed_rule: RtRulesetDef = RulesetDef.from_dict(fixed_rule_raw)
	assert_not_null(fixed_rule)
	if fixed_rule == null:
		return
	var fixed_content := content.duplicate()
	fixed_content["rulesets"] = {TEST_RULESET: fixed_rule}
	raw = scenario.duplicate(true)
	for unit: Dictionary in raw["units"]:
		unit.erase("move_rate_bp")
	_assert_scenario_rejected(raw, fixed_content, "fixed movement requires empty walk_costs_bp")
	raw["tile_metadata"]["walk_costs_bp"] = []
	assert_not_null(ScenarioDef.from_dict(raw, fixed_content["rulesets"], fixed_content["decks"]))
	raw["units"][0]["move_rate_bp"] = 10000
	_assert_scenario_rejected(raw, fixed_content, "move_rate_bp")


func test_accepted_segment_keeps_finish_tick_and_rate_changes_only_the_next_move() -> void:
	var fixture := _fixture()
	if fixture.is_empty():
		return
	var state := _begin_manual(fixture["content"])
	if state.is_empty():
		return
	var start_tick := int(state["combat_tick"])
	state = _step(state, [_command(state, "player", "move", {"cell": [3, 7]})])
	if state.is_empty():
		return
	var finish := start_tick + 26
	assert_eq(state["actors"]["player"]["move_finish_tick"], finish)
	state = _set_actor_field(state, "player", "move_rate_bp", 15000)
	if state.is_empty():
		return
	state = _until_tick(state, finish)
	if state.is_empty():
		return
	assert_true(state["actors"]["player"]["is_moving"])
	assert_eq(state["actors"]["player"]["move_finish_tick"], finish,
		"an already accepted segment never recomputes its finish using a new rate")
	assert_eq(_cell(state, "player"), [2, 7], "M1 preserves end-of-segment occupancy")
	assert_eq(RtGridRules.occupant_at(state["occupancy"], [2, 7]), "player")
	assert_eq(RtGridRules.reservation_at(state["move_reservations"], [3, 7]), "player")
	state = _step(state, [])
	if state.is_empty():
		return
	assert_eq(_cell(state, "player"), [3, 7])
	assert_false(state["actors"]["player"]["is_moving"])
	assert_eq(RtGridRules.occupant_at(state["occupancy"], [2, 7]), "")
	assert_eq(RtGridRules.occupant_at(state["occupancy"], [3, 7]), "player")
	assert_eq(state["move_reservations"], [])
	var next_start := int(state["combat_tick"])
	state = _step(state, [_command(state, "player", "move", {"cell": [4, 7]})])
	if not state.is_empty():
		assert_eq(state["actors"]["player"]["move_finish_tick"], next_start + 18,
			"only the next muddy-to-stone segment uses the updated rate")


func test_longer_move_preserves_reservation_arbitration_and_root_cancels_without_midpoint_commit() -> void:
	var fixture := _fixture({"looter": [3, 6]})
	if fixture.is_empty():
		return
	var state := _begin_manual(fixture["content"])
	if state.is_empty():
		return
	state = _step(state, [_command(state, "player", "move", {"cell": [3, 7]}),
		_command(state, "looter", "move", {"cell": [3, 7]})])
	if state.is_empty():
		return
	assert_false(state["actors"]["player"]["is_moving"])
	assert_true(state["actors"]["looter"]["is_moving"])
	assert_eq(state["move_reservations"], ["3,7=looter"],
		"equal wait ages retain the original stable actor-ID arbitration")
	assert_eq(RtGridRules.occupant_at(state["occupancy"], [3, 7]), "")
	assert_eq(_cell(state, "player"), [2, 7])
	fixture = _fixture()
	if fixture.is_empty():
		return
	state = _begin_manual(fixture["content"])
	if state.is_empty():
		return
	state = _step(state, [_command(state, "player", "move", {"cell": [3, 7]})])
	state = _until_tick(state, 20)
	if state.is_empty():
		return
	assert_true(state["actors"]["player"]["is_moving"])
	state = _set_actor_field(state, "player", "root_until_tick", 40)
	state = _step(state, [])
	if state.is_empty():
		return
	assert_false(state["actors"]["player"]["is_moving"])
	assert_eq(_cell(state, "player"), [2, 7], "root after visual midpoint still cancels to source")
	assert_eq(state["move_reservations"], [])
	assert_eq(RtGridRules.occupant_at(state["occupancy"], [2, 7]), "player")
	assert_eq(RtGridRules.occupant_at(state["occupancy"], [3, 7]), "")


func test_mid_move_checkpoint_and_replay_preserve_timing_rate_and_final_state() -> void:
	var fixture := _fixture()
	if fixture.is_empty():
		return
	var content: Dictionary = fixture["content"]
	var state := _begin_manual(content)
	if state.is_empty():
		return
	state = _step(state, [_command(state, "player", "move", {"cell": [3, 7]})])
	state = _until_tick(state, 8)
	if state.is_empty():
		return
	var captured := SnapshotCodec.capture_checkpoint(state)
	assert_true(bool(captured.get("ok", false)))
	if not bool(captured.get("ok", false)):
		return
	var encoded := SnapshotCodec.encode_checkpoint(captured["checkpoint"])
	assert_false(encoded.is_empty())
	var restored := SnapshotCodec.decode_checkpoint(encoded, content)
	assert_true(bool(restored.get("ok", false)), String(restored.get("diagnostic", "")))
	if not bool(restored.get("ok", false)):
		return
	assert_eq(restored["state"], state)
	assert_eq(restored["state"]["actors"]["player"]["move_finish_tick"], 26)
	assert_eq(restored["state"]["actors"]["player"]["move_rate_bp"], 10000)
	assert_eq(restored["state"]["move_reservations"], ["3,7=player"])
	assert_false(bool(SnapshotCodec.decode_checkpoint(encoded, _legacy).get("ok", true)),
		"a terrain checkpoint cannot fall back to a fixed-movement bundle")
	var begun := SnapshotCodec.begin(state)
	assert_true(bool(begun.get("ok", false)))
	if not bool(begun.get("ok", false)):
		return
	var transcript: Dictionary = begun["transcript"]
	var continued: Dictionary = restored["state"]
	for index in 54:
		var commands: Array = []
		if int(state["combat_tick"]) == 27:
			commands.append(_command(state, "player", "move", {"cell": [4, 7]}))
		var result := BattleStep.step(state, commands)
		var cold_result := BattleStep.step(continued, commands)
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
		continued = cold_result["state"]
	assert_eq(_cell(state, "player"), [4, 7])
	assert_false(state["actors"]["player"]["is_moving"])
	var verified := ReplayVerifier.verify(encoded, content, transcript)
	assert_true(bool(verified.get("ok", false)), String(verified.get("diagnostic", "")))
	if bool(verified.get("ok", false)):
		assert_eq(verified["state"], state)
		assert_eq(verified["final_state_hash"], StateHash.of(state))


func _board(costs: Array, rows: Array = [".."]) -> Dictionary:
	return {"width": String(rows[0]).length(), "height": rows.size(), "terrain": rows,
		"movement_timing": {"policy": "terrain_average_v1", "base_ticks": 20, "minimum_ticks": 4},
		"tile_metadata": {"traversal_costs": [], "cover_cells": [], "walk_costs_bp": costs}}


func _path_ticks(board: Dictionary, cells: Array, rate: int = 10000) -> int:
	var total := 0
	for index in range(1, cells.size()):
		total += RtGridRules.walk_ticks(board, cells[index - 1], cells[index], rate)
	return total


func _fixture(starts: Dictionary = {}) -> Dictionary:
	if _legacy.is_empty():
		return {}
	# Rebuild through public definition parsers, keeping the existing bundle untouched.
	var rules_raw: Dictionary = (_legacy["rulesets"][LEGACY_RULESET] as RtRulesetDef).to_dict()
	rules_raw["schema_version"] = 9
	rules_raw["id"] = TEST_RULESET
	rules_raw["move_ticks_per_cell"] = 20
	rules_raw["movement_policy"] = "terrain_average_v1"
	rules_raw["minimum_walk_ticks"] = 4
	var ruleset: RtRulesetDef = RulesetDef.from_dict(rules_raw)
	assert_not_null(ruleset)
	if ruleset == null:
		return {}
	var rulesets := {TEST_RULESET: ruleset}
	var skills := {}
	var decks := {}
	var raw_skills: Array = []
	var raw_decks: Array = []
	for old_skill: RtSkillDef in _legacy["skills"].values():
		var raw_skill := old_skill.to_dict()
		var skill: RtSkillDef = SkillDef.from_dict(raw_skill, ruleset)
		assert_not_null(skill)
		if skill == null:
			return {}
		skills[skill.id] = skill
		raw_skills.append(raw_skill)
	for old_deck: RtDeckDef in _legacy["decks"].values():
		var raw_deck := old_deck.to_dict()
		raw_deck["ruleset_id"] = TEST_RULESET
		var deck: RtDeckDef = DeckDef.from_dict(raw_deck, rulesets, skills)
		assert_not_null(deck)
		if deck == null:
			return {}
		decks[deck.id] = deck
		raw_decks.append(raw_deck)
	var scenario_raw: Dictionary = (_legacy["scenarios"][LEGACY_SCENARIO] as RtScenarioDef).to_dict()
	scenario_raw["schema_version"] = 12
	scenario_raw["id"] = TEST_SCENARIO
	scenario_raw["ruleset_id"] = TEST_RULESET
	scenario_raw["tile_metadata"]["walk_costs_bp"] = [
		{"cell": [2, 7], "cost_bp": 8000}, {"cell": [3, 7], "cost_bp": 18000},
		{"cell": [4, 7], "cost_bp": 8000}]
	for unit: Dictionary in scenario_raw["units"]:
		unit["control_mode"] = "manual"
		unit["move_rate_bp"] = 10000
		if starts.has(unit["unit_id"]):
			unit["cell"] = starts[unit["unit_id"]]
	var scenario: RtScenarioDef = ScenarioDef.from_dict(scenario_raw, rulesets, decks)
	assert_not_null(scenario)
	if scenario == null:
		return {}
	var hash_input := {"rulesets": [rules_raw], "skills": raw_skills,
		"decks": raw_decks, "scenarios": [scenario_raw]}
	return {"content": {"schema_version": 1, "rulesets": rulesets, "skills": skills,
		"decks": decks, "scenarios": {TEST_SCENARIO: scenario},
		"content_hash": StateHash.of(hash_input)},
		"rules_raw": rules_raw, "scenario_raw": scenario_raw}


func _begin_manual(content: Dictionary) -> Dictionary:
	var value: Variant = BattleFactory.begin(content, TEST_SCENARIO, "rt.battle.walk_timing_test", 71912)
	return _commit_opening(value)


func _commit_opening(value: Variant) -> Dictionary:
	assert_typeof(value, TYPE_DICTIONARY)
	if not value is Dictionary:
		return {}
	var state: Dictionary = value
	var commands: Array = []
	for actor_id: String in state["draft_pending_actors"]:
		var candidates: Array = state["actors"][actor_id]["deck_state"]["candidates"]
		commands.append(_command(state, actor_id, "draft_commit",
			{"card_instance_ids": candidates.slice(0, mini(3, candidates.size()))}))
	state = _step(state, commands)
	if not state.is_empty():
		assert_eq(state["phase"], "action")
	return state


func _step(state: Dictionary, commands: Array) -> Dictionary:
	if state.is_empty():
		return {}
	var result := BattleStep.step(state, commands)
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	return result["state"] if bool(result.get("ok", false)) else {}


func _until_tick(state: Dictionary, tick: int) -> Dictionary:
	var remaining := maxi(0, tick - int(state.get("combat_tick", 0)))
	for index in remaining:
		if state.is_empty():
			return {}
		state = _step(state, [])
	if not state.is_empty():
		assert_eq(int(state["combat_tick"]), tick, "movement trace advances one simulation tick per step")
	return state


func _set_actor_field(state: Dictionary, actor_id: String, field: String, value: int) -> Dictionary:
	var delta := WorldDelta.from_dict({"target_path": "actors.%s.%s" % [actor_id, field],
		"op": "set", "value": value, "source_system": "combat_rt_lab", "reason": "timing test"})
	var changed: Variant = Reducer.apply(state, [delta])
	assert_typeof(changed, TYPE_DICTIONARY)
	return changed if changed is Dictionary else {}


func _assert_rule_rejected(raw: Dictionary, diagnostic: String) -> void:
	assert_null(RulesetDef.from_dict(raw))
	assert_push_error(diagnostic)


func _assert_scenario_rejected(raw: Dictionary, content: Dictionary, diagnostic: String) -> void:
	assert_null(ScenarioDef.from_dict(raw, content["rulesets"], content["decks"]))
	assert_push_error(diagnostic)


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary) -> Dictionary:
	var seq := int(state["actors"][actor_id]["last_command_seq"]) + 1
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]), "seq": seq,
		"request_id": "walk_%s_%d" % [actor_id, seq], "actor_id": actor_id,
		"source": "manual", "kind": kind, "payload": payload}


func _cell(state: Dictionary, actor_id: String) -> Array:
	return [int(state["actors"][actor_id]["cell_x"]), int(state["actors"][actor_id]["cell_y"])]
