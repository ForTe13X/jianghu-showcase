extends GutTest
## M4 role choices use actual content, public geometry, delayed commands and
## reducer costs. Fixture-only mutations isolate empty queues and corners.

const DIR := "res://labs/combat_rt_lab/data/experiments/escort_roles_v1"
const SCENARIO := "rt.scenario.escort_roles_trial_v1"
const ARCHER := "gallery_archer"
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Observe = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const Policy = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const Role = preload("res://labs/combat_rt_lab/runtime/rt_npc_role_policy.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const Spatial = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")

var _content: Dictionary = {}


func before_all() -> void:
	var loaded: Variant = Loader.load_directory(DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if loaded is Dictionary:
		_content = loaded


func test_v15_profiles_roundtrip_and_v14_remains_absent() -> void:
	if _content.is_empty(): return
	for scenario: RtScenarioDef in _content["scenarios"].values():
		assert_eq(scenario.schema_version, 15)
		var parsed: RtScenarioDef = _parse(scenario.to_dict())
		assert_not_null(parsed)
		if parsed != null: assert_eq(parsed.to_dict(), scenario.to_dict())
		assert_false(scenario.units[0].has("npc_role_profile"))
		assert_eq(scenario.units[1]["npc_role_profile"]["policy"], "gatekeeper_v1")
		assert_eq(scenario.units[2]["npc_role_profile"]["policy"], "ranged_post_v1")
	var old: Variant = Loader.load_directory("res://labs/combat_rt_lab/data/experiments/escort_traversal_v1")
	assert_typeof(old, TYPE_DICTIONARY)
	if not old is Dictionary: return
	var old_state: Variant = Factory.begin(old, "rt.scenario.escort_traversal_trial_v1", "rt.battle.old_role_shape", 2813)
	assert_typeof(old_state, TYPE_DICTIONARY)
	if not old_state is Dictionary: return
	for actor: Dictionary in old_state["actors"].values():
		assert_false(actor.has("npc_role_profile"))
	var old_observation := Observe.observe(old_state, ARCHER)
	assert_eq(old_observation["schema_version"], 12)
	assert_false(old_observation.has("self_npc_role_profile"))
	var optional := _raw()
	for unit: Dictionary in optional["units"]: unit.erase("npc_role_profile")
	var parsed_optional: RtScenarioDef = _parse(optional)
	assert_not_null(parsed_optional)
	if parsed_optional != null:
		for unit: Dictionary in parsed_optional.units: assert_false(unit.has("npc_role_profile"))


func test_profile_schema_gate_and_closed_exact_tuning_fail_closed() -> void:
	if _content.is_empty(): return
	var raw := _raw()
	raw["schema_version"] = 14
	assert_null(_parse(raw))
	assert_push_error("未知键")
	raw = _raw()
	raw["units"][2]["control_mode"] = "auto"
	assert_null(_parse(raw))
	assert_push_error("requires initial npc control")
	for field: String in ["extra", "policy", "min_range", "preferred_range"]:
		raw = _raw()
		var profile: Dictionary = raw["units"][2]["npc_role_profile"]
		if field == "extra": profile["extra"] = 1
		elif field == "policy": profile["policy"] = "omniscient"
		elif field == "min_range": profile["min_range"] = 1
		else: profile["preferred_range"] = 1
		assert_null(_parse(raw))
		assert_push_error("未知键" if field == "extra" else ("允许集合" if field == "policy" else "incompatible role range"))
	raw = _raw()
	raw["units"][1]["npc_role_profile"]["preferred_range"] = 2
	assert_null(_parse(raw))
	assert_push_error("incompatible role range")


func test_regions_reject_blocked_duplicates_disconnection_height_and_missing_home_spawn() -> void:
	if _content.is_empty(): return
	for kind: String in ["blocked", "duplicate", "disconnected", "height", "home", "spawn", "empty"]:
		var raw := _raw()
		var profile: Dictionary = raw["units"][1]["npc_role_profile"]
		match kind:
			"blocked": profile["allowed_cells"].append([9, 5])
			"duplicate": profile["allowed_cells"].append([8, 6])
			"disconnected": profile["allowed_cells"].append([1, 1])
			"height": profile["allowed_cells"].append([10, 6])
			"home": profile["home_cell"] = [1, 1]
			"spawn": raw["units"][1]["cell"] = [1, 1]
			"empty": profile["allowed_cells"] = []
		assert_null(_parse(raw), kind)
		var expected := "unique passable" if kind in ["blocked", "duplicate"] else (
			"cardinal-connected" if kind == "disconnected" else (
			"one standing height" if kind == "height" else (
			"nonempty bounded region" if kind == "empty" else "contain home and spawn")))
		assert_push_error(expected)


func test_profile_is_own_observation_only_and_copied_without_hidden_decks_or_rng() -> void:
	var state := _state()
	if state.is_empty(): return
	var before := StateHash.of(state)
	var archer := Observe.observe(state, ARCHER)
	assert_eq(archer["schema_version"], 13)
	assert_eq(archer["self_npc_role_profile"], state["actors"][ARCHER]["npc_role_profile"])
	for actor: Dictionary in archer["actors"]:
		assert_false(actor.has("npc_role_profile"))
		assert_false(actor.has("deck_state"))
		assert_false(actor.has("deck_rng_cursor"))
		assert_false(actor.has("policy_pending_kind"))
	assert_false(Observe.observe(state, "player").has("self_npc_role_profile"))
	archer["self_npc_role_profile"]["allowed_cells"].clear()
	assert_false(state["actors"][ARCHER]["npc_role_profile"]["allowed_cells"].is_empty())
	assert_eq(StateHash.of(state), before)


func test_gatekeeper_approaches_real_contact_inside_region_and_returns_home() -> void:
	var state := _state()
	if state.is_empty(): return
	var choice := _choice(state, "looter")
	assert_eq(choice.get("kind", ""), "move")
	assert_true(state["actors"]["looter"]["npc_role_profile"]["allowed_cells"].has([choice.get("x"), choice.get("y")]))
	state = _state({"player": [6, 4], "looter": [7, 7]})
	choice = _choice(state, "looter")
	assert_eq(choice, {"kind": "move", "x": 7, "y": 6})
	state = _state({"player": [6, 4]})
	assert_eq(_choice(state, "looter"), {}, "the guard holds its gate when no post cell offers contact")
	state = _state({"player": [8, 5]})
	assert_eq(_choice(state, "looter").get("kind", ""), "play_prepared", "the role remains an active attacker")


func test_ranged_post_uses_real_ready_head_and_ordinary_six_tick_cost() -> void:
	var state := _state({"player": [8, 5]})
	if state.is_empty(): return
	var initial_qi := int(state["actors"][ARCHER]["stats"]["qi"])
	var initial_head := String(state["actors"][ARCHER]["deck_state"]["prepared"][0])
	var choice := _choice(state, ARCHER)
	assert_eq(choice.get("kind", ""), "play_prepared")
	assert_eq(choice.get("card_instance_id", ""), initial_head)
	for _index in 6:
		state = _advance(state)
		assert_eq(state["actors"][ARCHER]["stats"]["qi"], initial_qi, "no cost before delivery")
	state = _advance(state)
	assert_eq(state["actors"][ARCHER]["stats"]["qi"], initial_qi - 1)
	assert_eq(state["actors"][ARCHER]["action_phase"], "windup")
	assert_eq(state["actors"][ARCHER]["deck_state"]["in_flight"], [initial_head])
	assert_false(state["actors"][ARCHER]["deck_state"]["prepared"].has(initial_head))
	assert_eq(state["actors"][ARCHER]["cell_x"], 12)
	assert_eq(state["actors"][ARCHER]["cell_y"], 5)


func test_empty_ranged_queue_keeps_post_and_does_not_collapse_to_melee_pursuit() -> void:
	var state := _state({ARCHER: [10, 7]})
	if state.is_empty(): return
	state["actors"][ARCHER]["deck_state"]["prepared"].clear()
	var before := StateHash.of(state)
	assert_eq(_choice(state, ARCHER), {}, "no regional cell improves this empty-queue post")
	var observation := Observe.observe(state, ARCHER)
	var generic := Policy._choose_action(observation, ARCHER, "auto")
	assert_eq(generic.get("kind", ""), "move", "profile dispatch is NPC only")
	assert_eq([generic.get("x"), generic.get("y")], [9, 7], "ordinary auto pursuit may take the stair")
	assert_eq(StateHash.of(state), before, "policy queries grant neither shots nor Qi/cards")


func test_adjacent_ranged_post_repositions_and_cornered_post_can_defend() -> void:
	var state := _state({"player": [11, 5]})
	if state.is_empty(): return
	var choice := _choice(state, ARCHER)
	assert_eq(choice.get("kind", ""), "move")
	assert_true(state["actors"][ARCHER]["npc_role_profile"]["allowed_cells"].has([choice.get("x"), choice.get("y")]))
	assert_gte(absi(int(choice.get("x", -1)) - 11) + absi(int(choice.get("y", -1)) - 5), 2)
	state["actors"][ARCHER]["npc_role_profile"]["allowed_cells"] = [[12, 5]]
	assert_eq(_choice(state, ARCHER).get("kind", ""), "basic_attack", "corner fixture has no legal improving retreat")
	var observation := Observe.observe(state, ARCHER)
	var own := Policy.state_actor_from_observation(observation, ARCHER)
	var target := Policy.state_actor_from_observation(observation, "player")
	assert_eq(Role.choose_action(observation, own, target, _head_card(observation), true), {}, "action delay forbids the fallback attack")


func test_public_geometry_choices_ignore_hidden_draw_future_intent_and_rng() -> void:
	var state := _state()
	if state.is_empty(): return
	var first := Observe.observe(state, ARCHER)
	var first_choice := _choice(state, ARCHER)
	state["actors"]["player"]["deck_state"]["draw"].reverse()
	state["actors"]["player"]["deck_rng_cursor"] = str(int(state["actors"]["player"]["deck_rng_cursor"]) + 23)
	state["actors"]["player"]["effect_rng_cursor"] = str(int(state["actors"]["player"]["effect_rng_cursor"]) + 11)
	state["actors"]["player"]["has_move_intent"] = true
	state["actors"]["player"]["intent_x"] = 11
	state["actors"]["player"]["intent_y"] = 5
	assert_eq(Observe.observe(state, ARCHER), first)
	assert_eq(_choice(state, ARCHER), first_choice)


func test_checkpoint_pins_role_metadata_and_rejects_self_hashed_forgery() -> void:
	var state := _state()
	if state.is_empty(): return
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured.get("ok", false))
	if not captured.get("ok", false): return
	var checkpoint: Dictionary = captured["checkpoint"]
	assert_true(Codec.restore_checkpoint(checkpoint, _content).get("ok", false))
	for kind: String in ["erase", "region", "home", "policy", "type", "inject", "mode", "side", "order"]:
		var forged: Dictionary = checkpoint.duplicate(true)
		var actor: Dictionary = forged["state"]["actors"][ARCHER]
		match kind:
			"erase": actor.erase("npc_role_profile")
			"region": actor["npc_role_profile"]["allowed_cells"].append([9, 7])
			"home": actor["npc_role_profile"]["home_cell"] = [11, 5]
			"policy": actor["npc_role_profile"]["policy"] = "gatekeeper_v1"
			"type": actor["npc_role_profile"] = true
			"inject": forged["state"]["actors"]["player"]["npc_role_profile"] = actor["npc_role_profile"].duplicate(true)
			"mode": actor["control_mode"] = "auto"
			"side": actor["side"] = "player"
			"order":
				actor["party_order_kind"] = "hold_cell"
				actor["party_order_cell_x"] = 12
				actor["party_order_cell_y"] = 5
		forged["state_hash"] = StateHash.of(forged["state"])
		var restored := Codec.restore_checkpoint(forged, _content)
		assert_false(restored.get("ok", true), kind)
		assert_true(String(restored.get("diagnostic", "")).contains("NPC role"), kind)


func test_live_npcs_stay_in_regions_release_shots_and_recompute_exact_replay() -> void:
	var state := _state({"player": [8, 5]})
	if state.is_empty(): return
	var capture := Codec.capture_checkpoint(state)
	assert_true(capture.get("ok", false))
	if not capture.get("ok", false): return
	var base := Codec.encode_checkpoint(capture["checkpoint"])
	var recording := Codec.begin(state)
	assert_true(recording.get("ok", false))
	if not recording.get("ok", false): return
	var transcript: Dictionary = recording["transcript"]
	var shots := 0
	var attacks := 0
	var saw_empty_queue := false
	for _index in 180:
		var result := Step.step(state, [])
		assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
		if not result.get("ok", false): return
		var appended := Codec.append_step(transcript, state, [], result)
		assert_true(appended.get("ok", false))
		if not appended.get("ok", false): return
		transcript = appended["transcript"]
		state = result["state"]
		for actor_id: String in ["looter", ARCHER]:
			var actor: Dictionary = state["actors"][actor_id]
			var region: Array = actor["npc_role_profile"]["allowed_cells"]
			assert_true(region.has([actor["cell_x"], actor["cell_y"]]))
			if actor["is_moving"]: assert_true(region.has([actor["move_to_x"], actor["move_to_y"]]))
		saw_empty_queue = saw_empty_queue or state["actors"][ARCHER]["deck_state"]["prepared"].is_empty()
		for event: Dictionary in result["events"]:
			if event.get("kind", "") == "projectile_spawned" and event.get("actor_id", "") == ARCHER: shots += 1
			if event.get("kind", "") == "action_started" and event.get("actor_id", "") == "looter": attacks += 1
	assert_gte(shots, 1, "ranged role is a live attacker, not a manually frozen fixture")
	assert_gte(attacks, 1)
	assert_true(saw_empty_queue)
	var verified := Replay.verify(base, _content, transcript)
	assert_true(verified.get("ok", false), str(verified.get("diagnostic", "")))
	if verified.get("ok", false): assert_eq(verified["final_state_hash"], StateHash.of(state))


func test_six_tick_assist_melee_can_go_stale_after_real_retreat_without_cost_or_replay_failure() -> void:
	# The gallery post starts a real regional retreat at tick6, retaining source
	# occupancy until its authored terrain-timed tick24 arrival. Assist evaluates
	# adjacent contact at tick21 and delivers at27, after that arrival has made the target two cells
	# away. The existing reducer refusal is valid; it must not be hidden by a
	# fabricated hit, cost, predicted landing or policy compatibility change.
	var state := _state({"player": [10, 4], ARCHER: [10, 5]})
	if state.is_empty(): return
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured.get("ok", false))
	if not captured.get("ok", false): return
	var base := Codec.encode_checkpoint(captured["checkpoint"])
	var recording := Codec.begin(state)
	assert_true(recording.get("ok", false))
	if not recording.get("ok", false): return
	var transcript: Dictionary = recording["transcript"]
	var saw_legal_pending := false
	var saw_stale_refusal := false
	for _index in 85:
		var tick := int(state["combat_tick"])
		var commands: Array = []
		if tick == 20:
			commands.append(_command(state, "player", "set_mode", {"mode": "assist"}))
		var before_player: Dictionary = state["actors"]["player"].duplicate(true)
		if tick == 27:
			assert_false(Spatial.actor_melee_contact(state, "player", ARCHER, 1))
			assert_eq([state["actors"][ARCHER]["cell_x"], state["actors"][ARCHER]["cell_y"]], [10, 6])
			assert_eq(before_player["policy_pending_kind"], "basic_attack")
			assert_eq(before_player["policy_pending_delivery_tick"], 27)
		var result := Step.step(state, commands)
		assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
		if not result.get("ok", false): return
		var appended := Codec.append_step(transcript, state, commands, result)
		assert_true(appended.get("ok", false))
		if not appended.get("ok", false): return
		transcript = appended["transcript"]
		state = result["state"]
		if tick == 21:
			assert_true(Spatial.actor_melee_contact(state, "player", ARCHER, 1))
			assert_true(state["actors"][ARCHER]["is_moving"])
			assert_eq(state["actors"][ARCHER]["move_finish_tick"], 24)
			assert_eq(state["actors"]["player"]["policy_pending_kind"], "basic_attack")
			assert_eq(state["actors"]["player"]["policy_pending_delivery_tick"], 27)
			saw_legal_pending = true
		if tick == 27:
			assert_eq(result["diagnostics"], ["melee target lacks legal spatial contact"])
			var after_player: Dictionary = state["actors"]["player"]
			assert_eq(after_player["action_phase"], "idle")
			assert_eq(after_player["action_id"], before_player["action_id"])
			assert_eq(after_player["stats"]["qi"], before_player["stats"]["qi"])
			assert_eq(after_player["deck_state"], before_player["deck_state"], "rejected basic changes no cards/cooldowns")
			for field: String in ["deck_rng_cursor", "effect_rng_cursor", "hit_rng_cursor"]:
				assert_eq(after_player[field], before_player[field], "refused contact consumes no actor RNG")
			for event: Dictionary in result["events"]:
				assert_false(event.get("kind", "") == "action_started" and event.get("actor_id", "") == "player")
			saw_stale_refusal = true
	assert_true(saw_legal_pending)
	assert_true(saw_stale_refusal)
	assert_eq(state["combat_tick"], 85, "the battle continues after a recoverable stale intent")
	var verified := Replay.verify(base, _content, transcript)
	assert_true(verified.get("ok", false), str(verified.get("diagnostic", "")))
	if verified.get("ok", false): assert_eq(verified["final_state_hash"], StateHash.of(state))


func _raw() -> Dictionary:
	return _content["scenarios"][SCENARIO].to_dict() if not _content.is_empty() else {}


func _parse(raw: Dictionary) -> RtScenarioDef:
	return Scenario.from_dict(raw, _content["rulesets"], _content["decks"])


func _state(placements: Dictionary = {}) -> Dictionary:
	if _content.is_empty(): return {}
	var raw := _raw()
	for unit: Dictionary in raw["units"]:
		if placements.has(unit["unit_id"]): unit["cell"] = placements[unit["unit_id"]]
	var value: Variant = Factory.begin_with_scenario(_content, raw, "rt.battle.npc_roles_test", 2813)
	assert_typeof(value, TYPE_DICTIONARY)
	if not value is Dictionary: return {}
	var state: Dictionary = value
	var commands: Array = []
	for actor_id: String in state["draft_pending_actors"]:
		commands.append(_command(state, actor_id, "draft_commit", {
			"card_instance_ids": state["actors"][actor_id]["deck_state"]["candidates"].slice(0, 3)}))
	var result := Step.step(state, commands)
	assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
	return result["state"] if result.get("ok", false) else {}


func _advance(state: Dictionary) -> Dictionary:
	var result := Step.step(state, [])
	assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
	return result["state"] if result.get("ok", false) else {}


func _choice(state: Dictionary, actor_id: String) -> Dictionary:
	return Policy._choose_action(Observe.observe(state, actor_id), actor_id, "npc") if not state.is_empty() else {}


func _head_card(observation: Dictionary) -> Dictionary:
	var cards: Dictionary = observation["self_cards"]
	var prepared: Array = cards["prepared"]
	if prepared.is_empty(): return {}
	var instance := String(prepared[0])
	return {"instance_id": instance, "skill_definition": cards["skill_definitions"][cards["skill_by_instance"][instance]]}


func _command(state: Dictionary, actor: String, kind: String, payload: Dictionary) -> Dictionary:
	var seq := int(state["actors"][actor]["last_command_seq"]) + 1
	return {"schema_version": 2, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "npc_roles_%s_%d" % [actor, seq], "actor_id": actor,
		"source": "manual", "kind": kind, "payload": payload}
