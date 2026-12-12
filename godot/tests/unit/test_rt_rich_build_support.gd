extends GutTest
## Synthetic reducer/replay evidence. This does not claim native controller feel.

const F = preload("res://tests/unit/rich_build/support_fixture.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const Action = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const Support = preload("res://labs/combat_rt_lab/runtime/rt_support_rules.gd")
const Hit = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const Observe = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const Policy = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const Rules = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Skill = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const Core = preload("res://core/reducer.gd")


func _setup() -> Dictionary:
	var setup := F.setup()
	assert_false(setup.is_empty(), "the isolated authored fixture must load/draft")
	return setup


func _step(state: Dictionary, commands: Array = []) -> Dictionary:
	var before := StateHash.of(state)
	var result := Step.step(state, commands)
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	assert_eq(StateHash.of(state), before, "kernel input remains immutable")
	return result


func _until(state: Dictionary, tick: int) -> Dictionary:
	while int(state["combat_tick"]) < tick:
		var result := _step(state)
		if not bool(result.get("ok", false)): return {}
		state = result["state"]
	return state


func test_support_start_spends_one_cost_and_one_head_without_attack_or_rng() -> void:
	var setup := _setup()
	if setup.is_empty(): return
	var state: Dictionary = setup["state"]
	var rng := [state["actors"]["player"]["deck_rng_cursor"], state["actors"]["player"]["effect_rng_cursor"]]
	var result := _step(state, [F.command(state, "play_prepared", {"card_instance_id": "guard_a", "target_id": "player"})])
	if not bool(result.get("ok", false)): return
	state = result["state"]
	var actor: Dictionary = state["actors"]["player"]
	assert_eq(actor["stats"]["qi"], 54)
	assert_eq(actor["shield"], 0, "startup never grants the shield")
	assert_eq(actor["action_phase"], "windup")
	assert_eq(actor["action_shape"], "self")
	assert_eq(actor["action_support_amount"], 8)
	assert_eq(actor["action_skill_id"], F.SKILL)
	assert_eq(actor["deck_state"]["prepared"], ["guard_b", "blade_a"])
	assert_eq(actor["deck_state"]["in_flight"], ["guard_a"])
	assert_eq(Action.skill_cooldown_remaining(actor, F.SKILL), 2)
	assert_eq([actor["deck_rng_cursor"], actor["effect_rng_cursor"]], rng)
	assert_eq(state["projectiles"], [])
	for kind: String in ["hit", "miss", "projectile_spawned", "skill_effect_resolved", "support_effect_resolved"]:
		assert_eq(F.events(result, kind), [])
	assert_true(Deck.instance_locations(actor["deck_state"])["ok"])
	assert_eq(Support.state_diagnostic(state), "")
	var started: Array = F.events(result, "action_started")
	assert_eq(started.size(), 1)
	if not started.is_empty(): assert_eq(started[0]["action_kind"], "support")


func test_wrong_target_stale_head_and_insufficient_qi_reject_without_mutation() -> void:
	var setup := _setup()
	if setup.is_empty(): return
	var state: Dictionary = setup["state"]
	for args: Array in [["rival", "guard_a"], ["player", "guard_b"]]:
		var before := StateHash.of(state)
		var rejected := Deck.start_prepared_deltas(state, "player", args[1], args[0], "reject")
		assert_false(rejected["ok"])
		assert_eq(StateHash.of(state), before)
	state["actors"]["player"]["stats"]["qi"] = 5
	var before := StateHash.of(state)
	assert_false(Deck.start_prepared_deltas(state, "player", "guard_a", "player", "poor")["ok"])
	assert_eq(StateHash.of(state), before)
	state["actors"]["player"]["stats"]["qi"] = 60
	assert_false(F.start(state, "", "guard_a").is_empty(), "omitted kernel self target remains supported")


func test_release_precedes_same_tick_hit_max_refresh_and_finishes_once() -> void:
	var setup := _setup()
	if setup.is_empty(): return
	var state := F.start(setup["state"])
	assert_false(state.is_empty())
	if state.is_empty(): return
	state = _until(state, 12)
	assert_eq(state["actors"]["player"]["shield"], 0)
	state["projectiles"] = [F.projectile("same_tick", 12, 10)]
	var released := _step(state)
	if not bool(released.get("ok", false)): return
	state = released["state"]
	assert_eq(state["actors"]["player"]["stats"]["hp"], 298,
		"P1 shield8 absorbs the P3-P5 ten-point contact in the same tick")
	assert_eq(F.events(released, "support_effect_resolved").size(), 1)
	assert_eq(F.events(released, "hit")[0]["shield_absorbed"], 8)
	assert_true(state["actors"]["player"]["action_emitted"])
	state = _until(state, 32)
	var actor: Dictionary = state["actors"]["player"]
	assert_eq(actor["action_phase"], "idle")
	assert_eq(actor["action_support_kind"], "")
	assert_eq(actor["action_skill_id"], "")
	assert_eq(actor["deck_state"]["discard"], ["guard_a"])
	assert_eq(actor["deck_state"]["in_flight"], [])
	assert_eq(Action.skill_cooldown_remaining(actor, F.SKILL), 1)
	assert_eq(Deck.finish_action_deltas(state, "player", "duplicate"), [])
	assert_true(Deck.instance_locations(actor["deck_state"])["ok"])
	var fresh := F.start(setup["state"])
	fresh["actors"]["player"]["shield"] = 30
	fresh = _until(fresh, 12)
	var max_release := _step(fresh)
	assert_eq(max_release["state"]["actors"]["player"]["shield"], 30, "refresh never reduces banked shield")


func test_hard_control_before_release_cancels_without_refund_and_after_keeps_shield() -> void:
	var setup := _setup()
	if setup.is_empty(): return
	for control_tick: int in [11, 13]:
		var state := F.start(setup["state"])
		state = _until(state, control_tick)
		state["projectiles"] = [F.projectile("stun_%d" % control_tick, control_tick, 1, 0, "stun", 6)]
		var result := _step(state)
		if not bool(result.get("ok", false)): return
		state = result["state"]
		var actor: Dictionary = state["actors"]["player"]
		assert_eq(actor["action_phase"], "hard_cc")
		assert_eq(actor["action_support_kind"], "")
		assert_eq(actor["stats"]["qi"], 54, "committed support has no interruption refund")
		assert_eq(actor["shield"], 0 if control_tick == 11 else 7)
		assert_eq(actor["deck_state"]["discard"], ["guard_a"])
		assert_eq(actor["deck_state"]["in_flight"], [])
		assert_eq(F.events(result, "support_effect_resolved"), [])
		state = _until(state, control_tick + 8)
		assert_eq(state["actors"]["player"]["deck_state"]["discard"], ["guard_a"])
		assert_eq(Support.state_diagnostic(state), "")


func test_pre_release_downing_and_surrender_cannot_leave_a_live_support_card() -> void:
	var setup := _setup()
	if setup.is_empty(): return
	var downed := F.start(setup["state"])
	downed = _until(downed, 11)
	downed["projectiles"] = [F.projectile("lethal", 11, 400)]
	var result := _step(downed)
	assert_true(result["state"]["actors"]["player"]["is_downed"])
	assert_eq(result["state"]["actors"]["player"]["shield"], 0)
	assert_eq(result["state"]["actors"]["player"]["deck_state"]["discard"], ["guard_a"])
	assert_eq(result["state"]["actors"]["player"]["action_support_kind"], "")
	var surrender := F.start(setup["state"])
	var surrendered := _step(surrender, [F.command(surrender, "surrender", {})])
	assert_eq(surrendered["state"]["terminal_result"], "surrender")
	assert_eq(surrendered["state"]["actors"]["player"]["shield"], 0)
	assert_eq(surrendered["state"]["actors"]["player"]["deck_state"]["in_flight"], [])
	assert_eq(surrendered["state"]["actors"]["player"]["deck_state"]["discard"], ["guard_a"])


func test_cycle_during_support_preserves_commitment_and_pause_draft_has_no_release() -> void:
	var setup := _setup()
	if setup.is_empty(): return
	var state := F.start(setup["state"])
	var before := state.duplicate(true)
	var cycle := Deck.cycle_prepared_deltas(state, "player", "guard_b")
	assert_true(cycle["ok"])
	var rotated: Dictionary = Core.apply(state, cycle["deltas"])
	before["actors"]["player"]["deck_state"]["prepared"] = ["blade_a", "guard_b"]
	assert_eq(rotated, before, "Y rotates only waiting cards, never the in-flight support")
	state["phase"] = "draft"
	var tick: int = int(state["combat_tick"])
	var paused := _step(state)
	assert_eq(paused["state"], state)
	assert_eq(paused["state"]["combat_tick"], tick)
	assert_eq(F.events(paused, "support_effect_resolved"), [])


func test_action_phase_preview_shares_runtime_rounding_and_refuses_collapsed_active() -> void:
	assert_eq(Action.preview_action_phases(12, 1, 18, 14, 14),
		{"ok": true, "windup_ticks": 12, "active_ticks": 1, "recovery_ticks": 18})
	assert_false(Action.preview_action_phases(12, 1, 18, 14, 1000000)["ok"])
	assert_false(Action.preview_action_phases(0, 1, 18, 14, 14)["ok"])
	assert_false(Action.preview_action_phases(12, 1, 18, 0, 14)["ok"])
	assert_false(Action.preview_action_phases(12, 1, -1, 14, 14)["ok"])


func test_observation15_and_auto_select_self_without_hiding_future_rng() -> void:
	var setup := _setup()
	if setup.is_empty(): return
	var state: Dictionary = setup["state"]
	var observation := Observe.observe(state, "player")
	assert_eq(observation["schema_version"], 15)
	assert_true(observation.has("self_passive_charges_by_reaction"))
	assert_true(observation["self_cards"].has("skill_cooldown_windows"))
	for actor: Dictionary in observation["actors"]:
		assert_false(actor.has("deck_state"))
		assert_false(actor.has("hit_rng_cursor"))
		assert_false(actor.has("effect_rng_cursor"))
	assert_eq(Policy.version_for_state(state), "rt_policy_v2_self_shield")
	state["actors"]["player"]["control_mode"] = "auto"
	var planned: Dictionary = Core.apply(state, Policy.prepare_evaluations_deltas(state, state["combat_tick"]))
	assert_eq(planned["actors"]["player"]["policy_pending_kind"], "play_prepared")
	assert_eq(planned["actors"]["player"]["policy_pending_target_id"], "player")
	planned["combat_tick"] += 6
	var due := Policy.commands_due(planned, planned["combat_tick"])
	assert_eq(due.size(), 1)
	if not due.is_empty(): assert_eq(due[0]["payload"]["target_id"], "player")
	state["actors"]["player"]["shield"] = 8
	var preserved: Dictionary = Core.apply(state, Policy.prepare_evaluations_deltas(state, state["combat_tick"]))
	assert_ne(preserved["actors"]["player"]["policy_pending_kind"], "play_prepared", "auto does not waste an already-covered max refresh")


func test_windup_release_recovery_checkpoint_restore_and_exact_host_replay() -> void:
	var setup := _setup()
	if setup.is_empty(): return
	for at_tick: int in [4, 13, 20]:
		var state := _until(F.start(setup["state"]), at_tick)
		var checkpoint := Codec.capture_checkpoint(state)
		assert_true(checkpoint["ok"])
		if not checkpoint["ok"]: return
		var encoded := Codec.encode_checkpoint(checkpoint["checkpoint"])
		assert_false(encoded.is_empty())
		var restored := Codec.decode_checkpoint(encoded, setup["content"])
		assert_true(restored["ok"], str(restored.get("diagnostic", "")))
		if not restored["ok"]: return
		assert_eq(restored["state"], state)
		var transcript: Dictionary = Codec.begin(state)["transcript"]
		for _index: int in range(35 - at_tick):
			var result := _step(state)
			var appended := Codec.append_step(transcript, state, [], result)
			assert_true(appended["ok"])
			transcript = appended["transcript"]
			state = result["state"]
		var replayed := Replay.verify(encoded, setup["content"], transcript)
		assert_true(replayed["ok"], str(replayed.get("diagnostic", "")))
		if replayed["ok"]: assert_eq(replayed["state"], state)
		var forged := transcript.duplicate(true)
		forged["steps"][0]["state_hash"] = StateHash.of({"forged_budget": 3})
		assert_false(Replay.verify(encoded, setup["content"], forged)["ok"])
