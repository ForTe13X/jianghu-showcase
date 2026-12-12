extends GutTest
## Actual new-profile reaction execution, ordering, independent budgets and restoration.

const F = preload("res://tests/unit/rich_build/support_fixture.gd")
const Hit = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const Passive = preload("res://labs/combat_rt_lab/runtime/rt_passive_rules.gd")
const Rules = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const PRIMARY := "mindlaw.tiebushan.primary_guard"
const SET_GUARD := "set.qinghe.tieyi.four_guard"


func _setup(accuracy: bool = false, hp_below: bool = false) -> Dictionary:
	var setup := F.setup(true, accuracy, hp_below)
	assert_false(setup.is_empty())
	return setup


func test_real_primary_and_set_sources_fire_in_stable_order_with_independent_budgets() -> void:
	var setup := _setup()
	if setup.is_empty(): return
	var state: Dictionary = setup["state"]
	var before := StateHash.of(state)
	state["projectiles"] = [F.projectile("c", 1), F.projectile("a", 1), F.projectile("b", 1)]
	var result := Hit.resolve_tick(state, 1, false)
	assert_true(result["ok"], str(result.get("diagnostics", [])))
	if not result["ok"]: return
	var actor: Dictionary = result["state"]["actors"]["player"]
	assert_eq(actor["stats"]["hp"], 272, "42 shield on first contact, 40 on each next contact")
	assert_eq(actor["passive_charges_by_reaction"], {PRIMARY: 0, SET_GUARD: 0})
	assert_eq(actor["shield"], 0)
	var events := F.events(result, "passive_effect_resolved")
	assert_eq(events.size(), 4)
	if events.size() != 4: return
	assert_eq(events.map(func(e: Dictionary) -> String: return e["reaction_id"]), [PRIMARY, SET_GUARD, PRIMARY, PRIMARY])
	assert_eq(events.map(func(e: Dictionary) -> int: return int(e["charges_remaining"])), [2, 0, 1, 0])
	for event: Dictionary in events:
		assert_false(event.has("hit_key"), "reaction evidence never enters counter hit indexing")
	var hits := F.events(result, "hit")
	assert_eq(hits.map(func(e: Dictionary) -> int: return int(e["damage"])), [8, 10, 10])
	assert_eq(state["actors"]["player"]["passive_charges_by_reaction"], {PRIMARY: 3, SET_GUARD: 1}, "input charge ledger stays detached")
	assert_ne(StateHash.of(result["state"]), before)
	state = result["state"]
	state["projectiles"] = [F.projectile("d", 2)]
	var exhausted := Hit.resolve_tick(state, 2, false)
	assert_true(exhausted["ok"])
	assert_eq(exhausted["state"]["actors"]["player"]["stats"]["hp"], 222)
	assert_eq(F.events(exhausted, "passive_effect_resolved"), [])


func test_precise_guard_banks_both_source_grants_before_zero_damage() -> void:
	var setup := _setup()
	if setup.is_empty(): return
	var state: Dictionary = setup["state"]
	var actor: Dictionary = state["actors"]["player"]
	actor["is_guarding"] = true
	actor["guard_start_tick"] = 0
	actor["guard_facing_x"] = 0
	actor["guard_facing_y"] = -1
	state["projectiles"] = [F.projectile("precise", 1)]
	var result := Hit.resolve_tick(state, 1, false)
	assert_true(result["ok"])
	assert_eq(result["state"]["actors"]["player"]["shield"], 42)
	assert_eq(result["state"]["actors"]["player"]["stats"]["hp"], 300)
	assert_eq(result["state"]["actors"]["player"]["passive_charges_by_reaction"], {PRIMARY: 2, SET_GUARD: 0})
	assert_true(F.events(result, "blocked")[0]["precise_guard"])


func test_distinct_secondary_tiebushan_has_only_its_own_one_hit_budget() -> void:
	var setup := F.setup(true, false, false, true)
	assert_false(setup.is_empty())
	if setup.is_empty(): return
	var state: Dictionary = setup["state"]
	state["projectiles"] = [F.projectile("a_secondary", 1), F.projectile("b_secondary", 1)]
	var result := Hit.resolve_tick(state, 1, false)
	assert_true(result["ok"])
	if not result["ok"]: return
	assert_eq(result["state"]["actors"]["player"]["stats"]["hp"], 240)
	assert_eq(result["state"]["actors"]["player"]["passive_charges_by_reaction"], {"mindlaw.tiebushan.secondary_guard": 0})
	assert_eq(F.events(result, "passive_effect_resolved").size(), 1)
	assert_eq(F.events(result, "passive_effect_resolved")[0]["reaction_id"], "mindlaw.tiebushan.secondary_guard")


func test_deterministic_miss_spends_no_reaction_budget() -> void:
	var setup := _setup(true)
	if setup.is_empty(): return
	var state: Dictionary = setup["state"]
	# Keep the real deterministic hit RNG, use the legal 500bp floor over a batch.
	for tick: int in range(1, 80):
		var candidate := state.duplicate(true)
		candidate["projectiles"] = [F.projectile("miss_%d" % tick, tick, 50, 0, "none", 0, -10000)]
		var result := Hit.resolve_tick(candidate, tick, false)
		assert_true(result["ok"])
		if not result["ok"]: return
		if not F.events(result, "miss").is_empty():
			assert_eq(result["state"]["actors"]["player"]["passive_charges_by_reaction"], candidate["actors"]["player"]["passive_charges_by_reaction"])
			assert_eq(result["state"]["actors"]["player"]["shield"], candidate["actors"]["player"]["shield"])
			assert_eq(F.events(result, "passive_effect_resolved"), [])
			return
		state = result["state"]
	fail_test("the pinned deterministic 5 percent hit sequence must provide a miss witness")


func test_new_hp_below_is_strict_repeated_nonlethal_like_the_old_protocol() -> void:
	var setup := _setup(false, true)
	if setup.is_empty(): return
	var state: Dictionary = setup["state"]
	state["actors"]["player"]["stats"]["hp"] = 151
	state["projectiles"] = [F.projectile("equal", 1, 1)]
	var equal := Hit.resolve_tick(state, 1, false)
	assert_true(equal["ok"])
	assert_eq(equal["state"]["actors"]["player"]["stats"]["hp"], 150)
	assert_eq(F.events(equal, "passive_effect_resolved"), [], "exact 50 percent does not qualify")
	state = equal["state"]
	state["projectiles"] = [F.projectile("below", 2, 1)]
	var below := Hit.resolve_tick(state, 2, false)
	assert_true(below["ok"])
	assert_eq(below["state"]["actors"]["player"]["shield"], 8)
	assert_eq(F.events(below, "passive_effect_resolved").size(), 1)
	state = below["state"]
	state["projectiles"] = [F.projectile("still_below", 3, 1)]
	var repeated := Hit.resolve_tick(state, 3, false)
	assert_true(repeated["ok"])
	assert_eq(repeated["state"]["actors"]["player"]["shield"], 15, "below threshold can grant again even after zero HP loss")
	assert_eq(repeated["state"]["actors"]["player"]["passive_charges_by_reaction"]["mindlaw.test.hp_guard"], 1)
	state = below["state"].duplicate(true)
	state["projectiles"] = [F.projectile("lethal", 3, 400)]
	var lethal := Hit.resolve_tick(state, 3, false)
	assert_true(lethal["ok"])
	assert_eq(F.events(lethal, "passive_effect_resolved"), [], "lethal contacts do not fire below-HP grants")


func test_wrapper_rejects_duplicate_ids_unknown_sources_mixed_protocol_and_large_budget() -> void:
	var setup := _setup()
	if setup.is_empty(): return
	var rules: RtRulesetDef = setup["content"]["rulesets"][F.RULESET]
	var wrapper: Dictionary = setup["state"]["actors"]["player"]["passive_reactions"].duplicate(true)
	var reversed := wrapper.duplicate(true)
	reversed["entries"].reverse()
	assert_eq(Passive.parse_reactions(reversed, rules, "test"), wrapper, "parse normalizes stable order")
	var duplicate := wrapper.duplicate(true)
	duplicate["entries"].append(duplicate["entries"][0].duplicate(true))
	assert_null(Passive.parse_reactions(duplicate, rules, "test"))
	assert_push_error("duplicate reaction identity")
	var invalid := wrapper.duplicate(true)
	invalid["entries"][0]["source_kind"] = "profession"
	assert_null(Passive.parse_reactions(invalid, rules, "test"))
	assert_push_error("source_kind")
	var budget := wrapper.duplicate(true)
	budget["entries"][0]["amount"] = 1000000
	budget["entries"][0]["charges_per_battle"] = 1000000
	assert_null(Passive.parse_reactions(budget, rules, "test"))
	assert_push_error("potential shield budget")
	var mixed: Dictionary = setup["content"]["scenarios"][F.SCENARIO].to_dict()
	mixed["units"][0]["passive_reaction"] = {"source_id": "mindlaw.tiebushan", "trigger": "on_hit_taken", "effect_kind": "shield", "amount": 40, "charges_per_battle": 3}
	assert_null(Scenario.from_dict(mixed, setup["content"]["rulesets"], setup["content"]["decks"]))
	assert_push_error("exclude single passive")


func test_same_source_can_own_distinct_reactions_and_order_ties_use_stable_id() -> void:
	var setup := _setup()
	if setup.is_empty(): return
	var rules: RtRulesetDef = setup["content"]["rulesets"][F.RULESET]
	var first: Dictionary = setup["state"]["actors"]["player"]["passive_reactions"]["entries"][0].duplicate(true)
	var second := first.duplicate(true)
	second["reaction_id"] = "mindlaw.tiebushan.a_guard"
	second["amount"] = 2
	second["charges_per_battle"] = 1
	var parsed: Variant = Passive.parse_reactions({"schema_version": 1, "entries": [first, second]}, rules, "test")
	assert_not_null(parsed)
	if parsed == null: return
	assert_eq(parsed["entries"][0]["reaction_id"], "mindlaw.tiebushan.a_guard")
	var actor: Dictionary = setup["state"]["actors"]["player"].duplicate(true)
	actor["passive_reactions"] = parsed
	var remaining := {PRIMARY: 3, "mindlaw.tiebushan.a_guard": 1}
	var resolved := Passive.resolve_reactions(actor, "on_hit_taken", 0, remaining, 300, rules, 1)
	assert_true(resolved["ok"])
	assert_eq(resolved["shield"], 42)
	assert_eq(resolved["remaining_by_id"], {PRIMARY: 2, "mindlaw.tiebushan.a_guard": 0})
	assert_eq(remaining, {PRIMARY: 3, "mindlaw.tiebushan.a_guard": 1})
	assert_eq(resolved["events"].map(func(e: Dictionary) -> String: return e["reaction_id"]), ["mindlaw.tiebushan.a_guard", PRIMARY])


func test_partial_budgets_checkpoint_and_host_replay_refuse_legal_looking_refill() -> void:
	var setup := _setup()
	if setup.is_empty(): return
	var state: Dictionary = setup["state"]
	state["projectiles"] = [F.projectile("first", int(state["combat_tick"]))]
	var base := Codec.capture_checkpoint(state)
	assert_true(base["ok"])
	var encoded := Codec.encode_checkpoint(base["checkpoint"])
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	var hit := Step.step(state, [])
	assert_true(hit["ok"])
	if not hit["ok"]: return
	transcript = Codec.append_step(transcript, state, [], hit)["transcript"]
	var partial := Codec.capture_checkpoint(hit["state"])
	assert_true(partial["ok"])
	var restored := Codec.decode_checkpoint(Codec.encode_checkpoint(partial["checkpoint"]), setup["content"])
	assert_true(restored["ok"], str(restored.get("diagnostic", "")))
	assert_eq(restored["state"], hit["state"])
	assert_true(Replay.verify(encoded, setup["content"], transcript)["ok"])
	var refill: Dictionary = hit["state"].duplicate(true)
	refill["actors"]["player"]["passive_charges_by_reaction"][PRIMARY] = 3
	assert_true(Codec.capture_checkpoint(refill)["ok"], "bounds cannot prove an apparently legal history")
	var forged := transcript.duplicate(true)
	forged["steps"][0]["state_hash"] = StateHash.of(refill)
	forged["final_state_hash"] = StateHash.of(refill)
	assert_false(Replay.verify(encoded, setup["content"], forged)["ok"], "host replay proves exact spent history")
	for malformed: Variant in [-1, 4, true, 1.5, "2"]:
		var bad: Dictionary = hit["state"].duplicate(true)
		bad["actors"]["player"]["passive_charges_by_reaction"][PRIMARY] = malformed
		assert_false(Codec.capture_checkpoint(bad)["ok"])
