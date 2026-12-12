extends GutTest
## Detached typed synthetic fixtures, kernel/reducer and checkpoint/replay evidence.
## These tests do not substitute a world character or claim controller feel/balance.

const Rules = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Skill = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const DeckDef = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Action = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const Burst = preload("res://labs/combat_rt_lab/runtime/burst_rules.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const Hit = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const Core = preload("res://core/reducer.gd")
const F = preload("res://tests/unit/rich_build/support_fixture.gd")
const POLICY := "source_ratio_cumulative_positive_v2"
const RULESET := "rt.ruleset.positive_timing_test"
const SCENARIO := "rt.scenario.positive_timing_test"
const DECK := "rt.deck.positive_timing_test"
const GUARD := "rt.skill.positive_timing_guard"
const BLADE := "rt.skill.positive_timing_blade"
const SHOT := "rt.skill.positive_timing_shot"


func _raw_rules(version: int = 15, policy: String = POLICY, support: bool = true) -> Dictionary:
	var envelope: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(F.DIR + "/rulesets.json"))
	var raw: Dictionary = envelope["items"][0].duplicate(true)
	raw["id"] = RULESET
	raw["schema_version"] = version
	raw["action_speed_policy"] = policy
	raw["deck_size"] = 4 if support else 2
	raw["draft_offer_size"] = raw["deck_size"]
	raw["draft_select_count"] = mini(3, int(raw["deck_size"]))
	raw["prepared_limit"] = raw["draft_select_count"]
	if not support:
		raw["support_policy"] = "none"
		raw["passive_reaction_policy"] = "single_v1"
		raw["enabled_effect_kinds"] = []
	return raw


func _fixture(options: Dictionary = {}) -> Dictionary:
	var support := bool(options.get("support", true))
	var raw_rules := _raw_rules(int(options.get("schema", 15)), String(options.get("policy", POLICY)), support)
	var rules: RtRulesetDef = Rules.from_dict(raw_rules)
	assert_not_null(rules, "the detached timing ruleset must parse")
	if rules == null: return {}
	var rulesets := {RULESET: rules}
	var skill_envelope: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(F.DIR + "/skills.json"))
	var skills: Dictionary = {}
	if support:
		var guard: Dictionary = skill_envelope["items"][0].duplicate(true)
		guard["id"] = GUARD
		guard["startup_ticks"] = int(options.get("startup", 5))
		guard["support_profile"]["amount"] = 4
		skills[GUARD] = Skill.from_dict(guard, rules)
	var blade: Dictionary = skill_envelope["items"][1].duplicate(true)
	blade["id"] = BLADE
	blade["startup_ticks"] = 16
	blade["active_ticks"] = 1
	blade["recovery_ticks"] = 17
	blade["can_counter"] = true
	blade["counter_window"] = [10, 16]
	skills[BLADE] = Skill.from_dict(blade, rules)
	var shot: Dictionary = skill_envelope["items"][1].duplicate(true)
	shot["id"] = SHOT
	shot["shape"] = "line_projectile"
	shot["range_cells"] = 3
	shot["projectile_ticks_per_cell"] = 3
	shot["startup_ticks"] = 10
	shot["active_ticks"] = 2
	shot["recovery_ticks"] = 12
	skills[SHOT] = Skill.from_dict(shot, rules)
	for definition: Variant in skills.values():
		assert_not_null(definition, "every synthetic definition uses the actual skill parser")
		if definition == null: return {}
	var cards: Array[Dictionary] = []
	if support:
		cards.append({"instance_id": "guard_a", "skill_id": GUARD})
		cards.append({"instance_id": "guard_b", "skill_id": GUARD})
	cards.append({"instance_id": "blade_a", "skill_id": BLADE})
	cards.append({"instance_id": "shot_a", "skill_id": SHOT})
	var deck: RtDeckDef = DeckDef.from_dict({"schema_version": 3, "id": DECK,
		"ruleset_id": RULESET, "cards": cards}, rulesets, skills)
	assert_not_null(deck)
	if deck == null: return {}
	var decks := {DECK: deck}
	var scenario_envelope: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(F.DIR + "/scenarios.json"))
	var raw: Dictionary = scenario_envelope["items"][0].duplicate(true)
	raw["id"] = SCENARIO
	raw["ruleset_id"] = RULESET
	for unit: Dictionary in raw["units"]:
		unit["deck_id"] = DECK
		unit["stats"]["speed"] = int(options.get("speed", 17))
		if support:
			unit["passive_reactions"]["entries"] = []
		else:
			unit.erase("passive_reactions")
	var scenario: RtScenarioDef = Scenario.from_dict(raw, rulesets, decks)
	assert_not_null(scenario)
	if scenario == null: return {}
	var content := {"rulesets": rulesets, "skills": skills, "decks": decks, "scenarios": {SCENARIO: scenario}}
	var definitions: Dictionary = {}
	for kind: String in ["rulesets", "skills", "decks", "scenarios"]:
		definitions[kind] = {}
		for id: String in content[kind]:
			definitions[kind][id] = content[kind][id].to_dict()
	content["content_hash"] = StateHash.of(definitions)
	var begun: Variant = Factory.begin(content, SCENARIO, "rt.battle.positive_timing_test", 7319)
	assert_true(begun is Dictionary)
	if not begun is Dictionary: return {}
	var state: Dictionary = begun
	var commands: Array[Dictionary] = []
	var order: Array[String] = []
	var head := String(options.get("head", "guard_a" if support else "blade_a"))
	order.append(head)
	for card: Dictionary in cards:
		if card["instance_id"] != head: order.append(card["instance_id"])
	var selected: Array = order.slice(0, mini(3, order.size()))
	for actor_id: String in state["draft_pending_actors"]:
		var offered: Array = state["actors"][actor_id]["deck_state"]["candidates"]
		for id: String in order: assert_true(offered.has(id), "draft uses only actual offered occurrences")
		commands.append(F.command(state, "draft_commit", {"card_instance_ids": selected.duplicate()}, actor_id))
	var drafted := _step(state, commands)
	if not bool(drafted.get("ok", false)): return {}
	assert_eq(drafted["diagnostics"], [], "the bounded draft command must be accepted without diagnostics")
	assert_eq(drafted["state"]["phase"], "action")
	if drafted["state"]["phase"] != "action": return {}
	for actor_id: String in state["draft_pending_actors"]:
		var prepared: Array = drafted["state"]["actors"][actor_id]["deck_state"]["prepared"]
		assert_eq(prepared, selected, "the requested head and order must come from the accepted draft")
	return {"state": drafted["state"], "content": content}


func _step(state: Dictionary, commands: Array = []) -> Dictionary:
	var before := StateHash.of(state)
	var result := Step.step(state, commands)
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", result.get("diagnostic", ""))))
	assert_eq(StateHash.of(state), before, "the kernel input is immutable")
	return result


func _until(state: Dictionary, tick: int) -> Dictionary:
	while int(state["combat_tick"]) < tick:
		var result := _step(state)
		if not bool(result.get("ok", false)): return {}
		var next: Dictionary = result["state"]
		assert_gt(int(next["combat_tick"]), int(state["combat_tick"]), "bounded action fixture must advance")
		if int(next["combat_tick"]) <= int(state["combat_tick"]): return {}
		state = next
	return state


func _play(state: Dictionary, card: String, self_target: bool = false) -> Dictionary:
	var result := _step(state, [F.command(state, "play_prepared", {
		"card_instance_id": card, "target_id": "player" if self_target else "rival"})])
	return result["state"] if bool(result.get("ok", false)) else {}


func _phases(value: Dictionary) -> Array:
	return [value["windup_ticks"], value["active_ticks"], value["recovery_ticks"]]


func _actor_phases(actor: Dictionary) -> Array:
	return [actor["action_windup_ticks"], actor["action_active_ticks"], actor["action_recovery_ticks"]]


func _rng_snapshot(state: Dictionary) -> Dictionary:
	var result := {"rng_states": state["rng_states"].duplicate(true), "actors": {}}
	for actor_id: String in state["actors"]:
		result["actors"][actor_id] = {}
		for key: String in state["actors"][actor_id]:
			if key.ends_with("_rng_cursor"):
				result["actors"][actor_id][key] = state["actors"][actor_id][key]
	return result


func _burst(state: Dictionary) -> Dictionary:
	var ready := state.duplicate(true)
	ready["actors"]["player"]["momentum"] = 100
	var activated := Burst.activation_deltas(ready, "player")
	assert_true(activated["ok"])
	if not activated["ok"]: return {}
	var applied: Variant = Core.apply(ready, activated["deltas"])
	assert_true(applied is Dictionary)
	return applied if applied is Dictionary else {}


func test_schema15_admits_only_the_explicit_new_policy_and_positive_reference() -> void:
	var raw := _raw_rules()
	var parsed: RtRulesetDef = Rules.from_dict(raw)
	assert_not_null(parsed)
	if parsed == null: return
	assert_eq(parsed.schema_version, 15)
	assert_eq(parsed.action_speed_policy, POLICY)
	var serialized := parsed.to_dict()
	assert_eq(StateHash.of(serialized), StateHash.of(raw), "JSON whole-number floats normalize to canonical integer values")
	for key: String in ["schema_version", "version", "tick_rate_hz", "qi_cap", "deck_size", "draft_offer_size",
			"draft_select_count", "prepared_limit", "draft_period_ticks", "move_ticks_per_cell", "board_cell_limit",
			"action_speed_reference", "legacy_turn_ticks", "minimum_walk_ticks"]:
		assert_eq(typeof(serialized[key]), TYPE_INT, "typed ruleset serialization normalizes " + key)
	assert_eq(serialized["action_speed_reference"], 14)
	assert_eq(Rules.from_dict(serialized).to_dict(), serialized, "typed roundtrip preserves the complete serialized shape")
	for changes: Dictionary in [{"schema_version": 14}, {"action_speed_policy": "unknown_timing"}, {"action_speed_reference": 0}]:
		var rejected := raw.duplicate(true)
		rejected.merge(changes, true)
		assert_null(Rules.from_dict(rejected))
		assert_push_error("action_speed")
	var old := _raw_rules(14, "source_ratio_v1")
	var old_rules: RtRulesetDef = Rules.from_dict(old)
	assert_not_null(old_rules)
	if old_rules != null:
		var old_serialized := old_rules.to_dict()
		assert_eq(StateHash.of(old_serialized), StateHash.of(old), "old JSON values and serialized keys remain canonical-exact")
		assert_eq(Rules.from_dict(old_serialized).to_dict(), old_serialized, "old typed serialized shape remains exact")


func test_initial_and_reinforcement_units_require_positive_source_speed() -> void:
	var fixture := _fixture()
	if fixture.is_empty(): return
	var content: Dictionary = fixture["content"]
	var original: Dictionary = content["scenarios"][SCENARIO].to_dict()
	var raw := original.duplicate(true)
	raw["units"][0]["stats"]["speed"] = 0
	assert_null(Scenario.from_dict(raw, content["rulesets"], content["decks"]))
	assert_push_error("speed must be positive")
	raw = original.duplicate(true)
	var reinforcement: Dictionary = original["units"][1].duplicate(true)
	reinforcement["unit_id"] = "late_rival"
	reinforcement["cell"] = [4, 4]
	reinforcement["stats"]["speed"] = 0
	raw["reinforcements"] = [{"at_tick": 8, "units": [reinforcement]}]
	assert_null(Scenario.from_dict(raw, content["rulesets"], content["decks"]))
	assert_push_error("speed must be positive")
	reinforcement["stats"]["speed"] = 17
	assert_not_null(Scenario.from_dict(raw, content["rulesets"], content["decks"]))
	var minimal := _fixture({"support": false})
	if minimal.is_empty(): return
	var old_schema: Dictionary = minimal["content"]["scenarios"][SCENARIO].to_dict()
	old_schema["schema_version"] = 4
	for key: Variant in old_schema.keys():
		if not Scenario.KEYS_V4.has(key): old_schema.erase(key)
	for key: Variant in old_schema["tile_metadata"].keys():
		if not Scenario.TILE_METADATA_KEYS.has(key): old_schema["tile_metadata"].erase(key)
	for unit: Dictionary in old_schema["units"]:
		for key: Variant in unit.keys():
			if not Scenario.UNIT_ALLOWED_KEYS_V4.has(key): unit.erase(key)
		for key: Variant in unit["stats"].keys():
			if not Scenario.STAT_KEYS_V4.has(key): unit["stats"].erase(key)
	assert_false(old_schema.has("navigation_policy"), "the negative input must have the genuine schema4 top-level shape")
	assert_false(old_schema["units"][0]["stats"].has("speed"))
	assert_null(Scenario.from_dict(old_schema, minimal["content"]["rulesets"], minimal["content"]["decks"]))
	assert_push_error("scenario schema_version 5")
	assert_eq(content["scenarios"][SCENARIO].to_dict(), original)


func test_public_query_default_and_explicit_v1_keep_exact_success_and_refusals() -> void:
	var expected := {"ok": true, "windup_ticks": 12, "active_ticks": 1, "recovery_ticks": 18}
	assert_eq(Action.preview_action_phases(12, 1, 18, 14, 14), expected)
	assert_eq(Action.preview_action_phases(12, 1, 18, 14, 14, "source_ratio_v1"), expected)
	for input: Array in [[5, 1, 18], [16, 1, 17]]:
		var old := Action.preview_action_phases(input[0], input[1], input[2], 14, 17)
		assert_false(old["ok"], "v1 collapse refusal remains a compatibility promise")
		assert_eq(old, Action.preview_action_phases(input[0], input[1], input[2], 14, 17, "source_ratio_v1"))
	assert_false(Action.preview_action_phases(5, 1, 18, 14, 17, "unknown_timing")["ok"])


func test_positive_cumulative_examples_reference_identity_and_zero_recovery() -> void:
	for row: Array in [[5, 1, 18, 17, [5, 1, 14]], [16, 1, 17, 17, [14, 1, 13]],
			[14, 1, 23, 13, [16, 1, 24]], [10, 3, 15, 17, [9, 2, 13]], [10, 3, 15, 13, [11, 3, 17]]]:
		var result := Action.preview_action_phases(row[0], row[1], row[2], 14, row[3], POLICY)
		assert_true(result["ok"])
		if result["ok"]: assert_eq(_phases(result), row[4])
	for input: Array in [[1, 1, 0], [5, 1, 18], [16, 1, 17], [14, 1, 23]]:
		var same := Action.preview_action_phases(input[0], input[1], input[2], 14, 14, POLICY)
		assert_true(same["ok"])
		if same["ok"]: assert_eq(_phases(same), input)
	for recovery: int in [0, 1]:
		var floor_case := Action.preview_action_phases(1, 1, recovery, 1, 1000000, POLICY)
		assert_true(floor_case["ok"])
		if floor_case["ok"]: assert_eq(_phases(floor_case), [1, 1, recovery])


func test_new_query_refuses_invalid_inputs_and_oversized_cycles_without_clamping() -> void:
	for input: Array in [[0, 1, 0, 14, 14], [1, 0, 0, 14, 14], [1, 1, -1, 14, 14],
			[1, 1, 0, 0, 14], [1, 1, 0, 14, 0], [1000001, 1, 0, 14, 14],
			[1, 1, 0, 1000001, 14], [1, 1, 0, 14, 1000001],
			[1000000, 1000000, 1000000, 1000000, 1], [999999, 1, 1, 1, 1]]:
		var refused := Action.preview_action_phases(input[0], input[1], input[2], input[3], input[4], POLICY)
		assert_false(refused["ok"], "invalid/overflow input must refuse: " + str(input))
	var at_limit := Action.preview_action_phases(999998, 1, 1, 1, 1, POLICY)
	assert_true(at_limit["ok"])
	if at_limit["ok"]: assert_eq(_phases(at_limit), [999998, 1, 1])


func test_release_and_finish_deadlines_never_grow_with_source_speed() -> void:
	for input: Array in [[5, 1, 18], [16, 1, 17], [14, 1, 23], [10, 3, 15], [1, 1, 0]]:
		var prior_release := 1000001
		var prior_finish := 1000001
		for speed: int in [1, 2, 11, 13, 14, 15, 17, 31, 99, 1000000]:
			var result := Action.preview_action_phases(input[0], input[1], input[2], 14, speed, POLICY)
			assert_true(result["ok"])
			if not result["ok"]: return
			var phases := _phases(result)
			var release: int = phases[0]
			var finish: int = phases[0] + phases[1] + phases[2]
			assert_gte(phases[0], 1)
			assert_gte(phases[1], 1)
			assert_gte(phases[2], 1 if input[2] > 0 else 0)
			assert_lte(release, prior_release, "release plateau is allowed; slower release is not")
			assert_lte(finish, prior_finish, "individual phase lengths need not be monotonic")
			prior_release = release
			prior_finish = finish


func test_actual_support_melee_projectile_and_basic_store_the_shared_preview_phases() -> void:
	for kind: String in ["support", "melee", "projectile", "basic"]:
		var card := "guard_a" if kind == "support" else ("blade_a" if kind == "melee" else "shot_a")
		var fixture := _fixture({"head": card})
		if fixture.is_empty(): return
		var content: Dictionary = fixture["content"]
		var state: Dictionary = fixture["state"]
		var query: Dictionary
		var result: Dictionary
		if kind == "basic":
			query = Action.preview_action_phases(10, 3, 15, 14, 17, POLICY)
			result = _step(state, [F.command(state, "basic_attack", {"target_id": "rival"})])
		else:
			var skill_id := GUARD if kind == "support" else (BLADE if kind == "melee" else SHOT)
			var skill: RtSkillDef = content["skills"][skill_id]
			query = Action.preview_action_phases(skill.startup_ticks, skill.active_ticks, skill.recovery_ticks, 14, 17, POLICY)
			result = _step(state, [F.command(state, "play_prepared", {"card_instance_id": card,
				"target_id": "player" if kind == "support" else "rival"})])
		assert_true(query["ok"])
		if not bool(result.get("ok", false)) or not query["ok"]: return
		var actor: Dictionary = result["state"]["actors"]["player"]
		assert_eq(actor["action_phase"], "windup", kind)
		assert_eq(_actor_phases(actor), _phases(query), kind + " must scale once")
		assert_eq(actor["action_counter_window_start"], -1 if kind != "melee" else 9)
		assert_eq(actor["action_counter_window_end"], -1 if kind != "melee" else 14)
		assert_eq(F.events(result, "action_started").size(), 1)


func test_new_burst_cap_never_slows_short_support_but_old_v1_floor_stays_exact() -> void:
	for policy: String in [POLICY, "source_ratio_v1"]:
		var fixture := _fixture({"policy": policy, "schema": 15 if policy == POLICY else 14, "speed": 14})
		if fixture.is_empty(): return
		var burst_state := _burst(fixture["state"])
		if burst_state.is_empty(): return
		assert_eq(Burst.effective_startup(burst_state["actors"]["player"], 5, 0), 6,
			"the old Burst helper is intentionally unchanged")
		var started := _play(burst_state, "guard_a", true)
		if started.is_empty(): return
		assert_eq(_actor_phases(started["actors"]["player"]), [5, 1, 18] if policy == POLICY else [6, 1, 18])
		assert_eq(fixture["content"]["skills"][GUARD].startup_ticks, 5, "Burst never persists into authored profiles")
		assert_eq(fixture["state"]["actors"]["player"]["burst_active"], false)
	var longer := _fixture({"speed": 13, "startup": 14})
	if longer.is_empty(): return
	var fast := _play(_burst(longer["state"]), "guard_a", true)
	if fast.is_empty(): return
	var expected := Action.preview_action_phases(11, 1, 18, 14, 13, POLICY)
	assert_true(expected["ok"])
	assert_eq(_actor_phases(fast["actors"]["player"]), _phases(expected))
	assert_lt(fast["actors"]["player"]["action_windup_ticks"], 16)
	var authored: Dictionary = longer["content"]["skills"][GUARD].to_dict()
	var expires := fast.duplicate(true)
	expires["actors"]["player"]["burst_until_tick"] = int(expires["combat_tick"])
	var expired := _step(expires)
	assert_false(expired["state"]["actors"]["player"]["burst_active"])
	assert_eq(_actor_phases(expired["state"]["actors"]["player"]), _actor_phases(fast["actors"]["player"]),
		"Burst expiry does not retime an accepted commitment")
	assert_eq(longer["content"]["skills"][GUARD].to_dict(), authored)


func test_counter_window_pins_and_actual_hit_gate_are_half_open_with_and_without_burst() -> void:
	for with_burst: bool in [false, true]:
		var fixture := _fixture({"head": "blade_a"})
		if fixture.is_empty(): return
		var base: Dictionary = fixture["state"]
		if with_burst: base = _burst(base)
		var start := _play(base, "blade_a")
		if start.is_empty(): return
		var actor: Dictionary = start["actors"]["player"]
		var first := 6 if with_burst else 9
		var end := 10 if with_burst else 14
		assert_eq([actor["action_counter_window_start"], actor["action_counter_window_end"]], [first, end])
		assert_lte(end, actor["action_windup_ticks"])
		for tick: int in [first - 1, first, end - 1, end]:
			var state := _until(start, tick)
			if state.is_empty(): return
			state["projectiles"] = [F.projectile("timing_counter_%d" % tick, tick, 1, 0, "none", 0, 0, true)]
			var hit := Hit.resolve_tick(state, tick, false)
			assert_true(hit["ok"], str(hit.get("diagnostic", "")))
			if not hit["ok"]: return
			assert_eq(F.events(hit, "countered").size(), 1 if tick >= first and tick < end else 0,
				"counter interval [start,end): " + str(tick))


func test_full_fast_support_cost_release_once_card_return_and_rng_are_canonical() -> void:
	var fixture := _fixture()
	if fixture.is_empty(): return
	var base: Dictionary = fixture["state"]
	var expected_discard: Array = base["actors"]["player"]["deck_state"]["discard"].duplicate()
	expected_discard.append("guard_a")
	var rng := _rng_snapshot(base)
	var state := _play(base, "guard_a", true)
	if state.is_empty(): return
	var actor: Dictionary = state["actors"]["player"]
	assert_eq(_actor_phases(actor), [5, 1, 14])
	assert_eq(actor["stats"]["qi"], 54)
	assert_eq(actor["shield"], 0)
	assert_eq(actor["deck_state"]["in_flight"], ["guard_a"])
	assert_eq(Action.skill_cooldown_remaining(actor, GUARD), 2)
	state = _until(state, 5)
	if state.is_empty(): return
	assert_eq(state["actors"]["player"]["shield"], 0, "release is not early")
	var released := _step(state)
	state = released["state"]
	assert_eq(state["actors"]["player"]["shield"], 4)
	assert_eq(F.events(released, "support_effect_resolved").size(), 1)
	for kind: String in ["hit", "miss", "projectile_spawned", "skill_effect_resolved"]:
		assert_eq(F.events(released, kind), [])
	var duplicate_release := _step(state)
	assert_eq(F.events(duplicate_release, "support_effect_resolved"), [])
	state = _until(duplicate_release["state"], 21)
	if state.is_empty(): return
	actor = state["actors"]["player"]
	assert_eq(actor["action_phase"], "idle")
	assert_eq(actor["stats"]["qi"], 54)
	assert_eq(actor["deck_state"]["discard"], expected_discard, "retain unselected offers and append the spent card exactly once")
	assert_eq((actor["deck_state"]["discard"] as Array).count("guard_a"), 1)
	assert_eq(actor["deck_state"]["in_flight"], [])
	assert_eq(Action.skill_cooldown_remaining(actor, GUARD), 1)
	assert_eq(Deck.finish_action_deltas(state, "player", "duplicate_finish"), [])
	assert_true(Deck.instance_locations(actor["deck_state"])["ok"])
	assert_eq(_rng_snapshot(state), rng, "self support uses no deck, hit, or effect RNG")
	assert_eq(base["actors"]["player"]["stats"]["qi"], 60)


func test_pause_draft_freezes_new_commitment_and_overflow_refuses_before_cost_or_card() -> void:
	var fixture := _fixture()
	if fixture.is_empty(): return
	var started := _play(fixture["state"], "guard_a", true)
	if started.is_empty(): return
	started["phase"] = "draft"
	var paused := _step(started)
	assert_eq(paused["state"], started)
	assert_eq(F.events(paused, "support_effect_resolved"), [])
	var huge := _fixture({"startup": 1000000, "speed": 1})
	if huge.is_empty(): return
	var original: Dictionary = huge["state"]
	var before := StateHash.of(original)
	var refused := Deck.start_prepared_deltas(original, "player", "guard_a", "player", "overflow")
	assert_false(refused["ok"])
	assert_eq(refused["deltas"], [])
	assert_eq(StateHash.of(original), before)
	assert_eq(original["actors"]["player"]["stats"]["qi"], 60)
	assert_eq(original["actors"]["player"]["deck_state"]["prepared"][0], "guard_a")
	var forged: Dictionary = fixture["state"].duplicate(true)
	forged["ruleset"]["schema_version"] = 14
	var gated := Action.start_skill_deltas(forged, "player", "player", "old_gate", fixture["content"]["skills"][GUARD])
	assert_eq(gated["deltas"], [])
	assert_string_contains(gated["diagnostic"], "schema15")


func test_cold_checkpoint_and_exact_host_replay_preserve_all_three_committed_phases() -> void:
	var fixture := _fixture()
	if fixture.is_empty(): return
	var started := _play(fixture["state"], "guard_a", true)
	if started.is_empty(): return
	for row: Array in [[2, "windup"], [6, "active"], [10, "recovery"]]:
		var state := _until(started, row[0])
		if state.is_empty(): return
		assert_eq(state["actors"]["player"]["action_phase"], row[1])
		var captured := Codec.capture_checkpoint(state)
		assert_true(captured["ok"])
		if not captured["ok"]: return
		var encoded := Codec.encode_checkpoint(captured["checkpoint"])
		assert_false(encoded.is_empty())
		var cold := Codec.decode_checkpoint(encoded, fixture["content"])
		assert_true(cold["ok"], str(cold.get("diagnostic", "")))
		if not cold["ok"]: return
		assert_eq(cold["state"], state)
		assert_eq(_actor_phases(cold["state"]["actors"]["player"]), [5, 1, 14])
		var begun := Codec.begin(state)
		assert_true(begun["ok"])
		if not begun["ok"]: return
		var transcript: Dictionary = begun["transcript"]
		while int(state["combat_tick"]) < 22:
			var result := _step(state)
			var appended := Codec.append_step(transcript, state, [], result)
			assert_true(appended["ok"])
			if not appended["ok"]: return
			transcript = appended["transcript"]
			state = result["state"]
		var replayed := Replay.verify(encoded, fixture["content"], transcript)
		assert_true(replayed["ok"], str(replayed.get("diagnostic", "")))
		if replayed["ok"]: assert_eq(replayed["state"], state)
		var forged := transcript.duplicate(true)
		forged["steps"][0]["state_hash"] = StateHash.of({"retimed": true})
		assert_false(Replay.verify(encoded, fixture["content"], forged)["ok"])


func test_timing_only_schema15_restores_without_rich_flags_but_rejects_rehashed_definition_forgery() -> void:
	var fixture := _fixture({"support": false})
	if fixture.is_empty(): return
	var content: Dictionary = fixture["content"]
	var rules: RtRulesetDef = content["rulesets"][RULESET]
	assert_eq(rules.support_policy, "none")
	assert_eq(rules.passive_reaction_policy, "single_v1")
	assert_eq(rules.enabled_effect_kinds, [])
	var original: Dictionary = fixture["state"]
	for actor: Dictionary in original["actors"].values():
		for field: String in ["action_support_kind", "passive_reactions", "source_low_hp_attack_profile"]:
			assert_false(actor.has(field), "timing admission must work without a rich/source gate")
	var clean := Codec.capture_checkpoint(original)
	assert_true(clean["ok"])
	if not clean["ok"]: return
	assert_true(Codec.restore_checkpoint(clean["checkpoint"], content)["ok"])
	for kind: String in ["policy", "reference", "skill", "deck"]:
		var forged := original.duplicate(true)
		match kind:
			"policy": forged["ruleset"]["action_speed_policy"] = "source_ratio_v1"
			"reference": forged["ruleset"]["action_speed_reference"] = 15
			"skill": forged["skills"][BLADE]["damage"] += 1
			"deck": forged["decks"][DECK]["cards"].reverse()
		var captured := Codec.capture_checkpoint(forged)
		assert_true(captured["ok"], "self-hashed timing-only forgery is structurally possible: " + kind)
		if not captured["ok"]: return
		var refused := Codec.restore_checkpoint(captured["checkpoint"], content)
		assert_false(refused["ok"], "loaded content must reject timing-only forgery: " + kind)
	assert_eq(fixture["state"], original)


func test_embedded_new_policy_cannot_opt_old_loaded_content_into_positive_timing() -> void:
	var fixture := _fixture({"support": false, "schema": 14, "policy": "source_ratio_v1", "speed": 14})
	if fixture.is_empty(): return
	var forged: Dictionary = fixture["state"].duplicate(true)
	forged["ruleset"]["schema_version"] = 15
	forged["ruleset"]["action_speed_policy"] = POLICY
	var captured := Codec.capture_checkpoint(forged)
	assert_true(captured["ok"], "a structurally valid self-hash cannot grant a loaded source capability")
	if not captured["ok"]: return
	var refused := Codec.restore_checkpoint(captured["checkpoint"], fixture["content"])
	assert_false(refused["ok"])
	assert_string_contains(refused["diagnostic"], "loaded content opt-in")
