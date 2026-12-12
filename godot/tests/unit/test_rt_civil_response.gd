extends GutTest
## Detached kernel fixtures, not genuine Town admission or human input evidence.

const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Rules = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Skill = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Response = preload("res://labs/combat_rt_lab/runtime/rt_civil_response_rules.gd")
const Observe = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const Policy = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const BattleReducer = preload("res://labs/combat_rt_lab/runtime/rt_battle_reducer.gd")
const Actions = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const BASE_RULE := "rt.ruleset.local_civilian_v1"
const BASE_SCENE := "rt.scenario.local_civilian_v1"
const SKILL_ID := "rt.skill.response_fixture"
const DECK_ID := "rt.deck.response_fixture"
var _base: Dictionary = {}


func before_all() -> void:
	var value: Variant = Loader.load_directory("res://labs/combat_rt_lab/data/local_civilian_v1")
	assert_typeof(value, TYPE_DICTIONARY)
	if value is Dictionary: _base = value


func test_rules18_and_scenario19_are_explicit_without_rewriting_old_content() -> void:
	var raw := _rules_raw()
	assert_eq(Rules.from_dict(raw).to_dict(), raw)
	raw.erase("civil_response_policy")
	assert_null(Rules.from_dict(raw))
	assert_push_error("civil_response_policy")
	raw = _rules_raw()
	raw["civil_response_policy"] = "teleport_police"
	assert_null(Rules.from_dict(raw))
	assert_push_error("civil_response_policy")
	var old: Dictionary = _base["rulesets"][BASE_RULE].to_dict()
	assert_eq(Rules.from_dict(old).to_dict(), old)
	assert_false(old.has("civil_response_policy"))
	var bundle := _bundle()
	assert_false(bundle.is_empty())
	if bundle.is_empty(): return
	var scenario := _scenario_raw()
	scenario["schema_version"] = 18
	assert_null(Scenario.from_dict(scenario, bundle["rulesets"], bundle["decks"]))
	assert_push_error("civil_response_plan")


func test_source_plan_refuses_missing_or_duplicate_real_participant() -> void:
	var bundle := _bundle()
	if bundle.is_empty(): return
	var raw := _scenario_raw()
	raw["civil_response_plan"]["officer_actor_id"] = "reporter"
	assert_null(Scenario.from_dict(raw, bundle["rulesets"], bundle["decks"]))
	assert_push_error("four distinct")
	raw = _scenario_raw()
	raw["units"].pop_back()
	assert_null(Scenario.from_dict(raw, bundle["rulesets"], bundle["decks"]))
	assert_push_error("four-actor")


func test_response_dictionary_transition_refuses_stale_state_without_partial_retaliation() -> void:
	var state := _state(_bundle())
	if state.is_empty(): return
	var attack := Actions.start_basic_attack_deltas(state, "player", "resident", "atomic_response_fixture")
	assert_false(attack["deltas"].is_empty())
	if attack["deltas"].is_empty(): return
	var update := Response.offense_deltas(state, [attack["event"]], state["combat_tick"])
	assert_eq(update["transitions"].size(), 1)
	var applied := Step._apply_response(state, update)
	assert_false(applied.is_empty())
	assert_eq(applied["civil_response"]["offense_records"].size(), 1)
	assert_eq(applied["actors"]["resident"]["retaliation_started_tick"], state["combat_tick"])
	var stale := state.duplicate(true)
	stale["civil_response"]["report_progress_ticks"] = 1
	var stale_hash := StateHash.of(stale)
	assert_true(Step._apply_response(stale, update).is_empty())
	assert_push_error("dictionary slot 'civil_response' changed")
	assert_eq(StateHash.of(stale), stale_hash)
	assert_eq(stale["actors"]["resident"]["retaliation_started_tick"], -1)


func test_neutrals_are_public_but_auto_targeting_ignores_them() -> void:
	var state := _state(_bundle({"reporter": [2, 3], "officer": [1, 4]}))
	if state.is_empty(): return
	var observed := Observe.observe(state, "player")
	assert_eq(observed["schema_version"], 17)
	assert_eq(Policy.version_for_state(state), "rt_policy_v5_civil_response")
	assert_false(Response.hostile(state, "reporter"))
	assert_false(Response.hostile(state, "officer"))
	var choice := Policy._choose_action(observed, "player", "auto")
	assert_eq(choice.get("target_id", ""), "resident", "equally close neutral actors are not automatic targets")
	for actor: Dictionary in observed["actors"]:
		assert_false(actor.has("deck_rng_cursor"))
		assert_false(actor.has("policy_pending_kind"))
	assert_false(observed["civil_response"].has("offense_records"))


func test_manual_targeted_neutral_start_is_real_offense_and_retaliation() -> void:
	var state := _state(_bundle({"reporter": [2, 3]}))
	if state.is_empty(): return
	var result := Step.step(state, [_command(state, "player", "basic_attack", {"target_id": "reporter"})])
	assert_true(result.get("ok", false), str(result.get("diagnostics")))
	if not result.get("ok", false): return
	state = result["state"]
	assert_true(Response.hostile(state, "reporter"))
	assert_eq(state["civil_response"]["offensive_start_targets"], ["reporter"])
	assert_eq(state["civil_response"]["offense_records"][0]["trigger_kind"], "accepted_start")
	assert_eq(state["civil_response"]["offense_records"][0]["victim_actor_id"], "reporter")
	assert_eq(_events(result, "civil_offense_recorded").size(), 1)
	assert_true(state["civil_response"]["observed_offense"].is_empty(), "the victim cannot be its own third-party witness")


func test_cardinal_sight_requires_range_and_real_clear_cells() -> void:
	for options: Dictionary in [{"wall": true}, {"sight_range": 2}]:
		var state := _state(_bundle(options))
		if state.is_empty(): return
		var result := _offend(state)
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		assert_true(result["state"]["civil_response"]["observed_offense"].is_empty())
		assert_eq(result["state"]["civil_response"]["phase"], "waiting_offense")
	var clear := _offend(_state(_bundle()))
	assert_true(clear["state"]["civil_response"]["observed_offense"].get("kind") == "action_started")
	assert_eq(clear["state"]["civil_response"]["last_known_player_cell"], [2, 4])


func test_messenger_uses_delayed_twenty_tick_midpoint_steps() -> void:
	var result := _offend(_state(_bundle()))
	if not result.get("ok", false): return
	var state: Dictionary = result["state"]
	var memory: Dictionary = state["civil_response"]["observed_offense"].duplicate(true)
	var saw_move := false
	var saw_commit := false
	for _index in 60:
		result = Step.step(state, [])
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		state = result["state"]
		assert_eq(state["civil_response"]["observed_offense"], memory)
		for event: Dictionary in result["events"]:
			if event.get("kind") == "move_started" and event.get("actor_id") == "reporter":
				saw_move = true
				assert_gte(int(event["start_tick"]), 6)
				assert_eq(int(event["finish_tick"]) - int(event["start_tick"]), 20)
				assert_eq(int(event["commit_tick"]) - int(event["start_tick"]), 10)
			if event.get("kind") == "move_committed" and event.get("actor_id") == "reporter":
				saw_commit = true
				assert_eq(absi(event["to"][0] - event["from"][0]) + absi(event["to"][1] - event["from"][1]), 1)
	assert_true(saw_move)
	assert_true(saw_commit)
	assert_eq(state["actors"]["officer"]["cell_x"], 7, "unaware Lu has not spawned or moved to the encounter")


func test_thirty_uninterrupted_report_ticks_precede_physical_officer_approach() -> void:
	var result := _offend(_state(_bundle({"officer": [3, 1]})))
	if not result.get("ok", false): return
	var state: Dictionary = result["state"]
	var entered := -1
	var committed := -1
	for _index in 45:
		result = Step.step(state, [])
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		state = result["state"]
		for event: Dictionary in result["events"]:
			if event.get("kind") == "civil_response_phase_changed" and event.get("to") == "reporting": entered = event["tick"]
			if event.get("kind") == "civil_report_committed": committed = event["tick"]
		if committed >= 0: break
	assert_gte(entered, 0)
	assert_eq(committed - entered, 30)
	assert_eq(state["civil_response"]["phase"], "approaching")
	assert_eq(state["actors"]["officer"]["retaliation_started_tick"], -1)
	assert_eq(state["civil_response"]["report_progress_ticks"], 30)


func test_report_interruption_resets_counter_without_erasing_memory() -> void:
	var result := _offend(_state(_bundle({"officer": [3, 1]})))
	if not result.get("ok", false): return
	var state: Dictionary = result["state"]
	for _index in 8:
		result = Step.step(state, [])
		if not result.get("ok", false): fail_test(str(result.get("diagnostics"))); return
		state = result["state"]
	assert_gt(state["civil_response"]["report_progress_ticks"], 0)
	var memory: Dictionary = state["civil_response"]["observed_offense"].duplicate(true)
	state["actors"]["reporter"]["hard_cc_until_tick"] = state["combat_tick"] + 4
	result = Step.step(state, [])
	assert_true(result.get("ok", false), str(result.get("diagnostics")))
	if not result.get("ok", false): return
	assert_eq(result["state"]["civil_response"]["report_progress_ticks"], 0)
	assert_eq(result["state"]["civil_response"]["observed_offense"], memory)
	assert_eq(result["state"]["civil_response"]["report_tick"], -1)


func test_officer_walks_from_actual_origin_before_engagement_and_action() -> void:
	var result := _offend(_state(_bundle({"officer": [3, 1]})))
	if not result.get("ok", false): return
	var state: Dictionary = result["state"]
	var starts := 0
	var engaged := false
	var attacked := false
	for _index in 200:
		result = Step.step(state, [])
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		state = result["state"]
		for event: Dictionary in result["events"]:
			if event.get("kind") == "move_started" and event.get("actor_id") == "officer":
				starts += 1
				assert_eq(int(event["finish_tick"]) - int(event["start_tick"]), 20)
			if event.get("kind") == "civil_officer_engaged":
				engaged = true
				assert_eq(event.get("reason"), "physical_arrival")
				assert_false(state["actors"]["officer"]["is_moving"])
				assert_eq(absi(state["actors"]["officer"]["cell_x"] - 2) + absi(state["actors"]["officer"]["cell_y"] - 4), 1)
			if event.get("kind") == "action_started" and event.get("actor_id") == "officer":
				assert_true(engaged, "normal profession/ordinary actions follow actual engagement")
				attacked = true
		if attacked: break
	assert_gte(starts, 3)
	assert_true(engaged)
	assert_true(attacked)


func test_reporter_offense_resets_report_before_same_tick_checkpoint_export() -> void:
	var result := _offend(_state(_bundle({"reporter": [2, 3], "officer": [3, 3]})))
	if not result.get("ok", false): return
	var state: Dictionary = result["state"]
	for _index in 28:
		result = Step.step(state, [])
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		state = result["state"]
		if state["actors"]["player"]["action_phase"] == "idle" \
				and state["civil_response"]["report_progress_ticks"] > 0: break
	assert_eq(state["civil_response"]["phase"], "reporting")
	assert_gt(state["civil_response"]["report_progress_ticks"], 0)
	var memory: Dictionary = state["civil_response"]["observed_offense"].duplicate(true)
	result = Step.step(state, [_command(state, "player", "basic_attack", {"target_id": "reporter"})])
	assert_true(result.get("ok", false), str(result.get("diagnostics")))
	if not result.get("ok", false): return
	state = result["state"]
	assert_true(Response.hostile(state, "reporter"))
	var progress: Dictionary = Response.export_progress(state)["progress"]
	assert_eq(progress["phase"], "messenger")
	assert_eq(progress["report_progress_ticks"], 0)
	assert_eq(progress["observed_offense"], memory)
	assert_eq(progress["report_tick"], -1)
	assert_true(Codec.capture_checkpoint(state).get("ok", false))


func test_real_area_contact_records_each_distinct_victim_once() -> void:
	var state := _state(_bundle({"shape": "adjacent_all", "reporter": [2, 3], "officer": [1, 4]}))
	if state.is_empty(): return
	var head: String = state["actors"]["player"]["deck_state"]["prepared"][0]
	var commands: Array = [_command(state, "player", "play_prepared", {"card_instance_id": head, "target_id": "resident"})]
	var publications: Array = []
	for _index in 8:
		var result := Step.step(state, commands)
		commands = []
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		state = result["state"]
		publications.append_array(_events(result, "civil_offense_recorded"))
	assert_eq(publications.size(), 3)
	assert_eq(state["civil_response"]["offense_records"].size(), 3)
	for record: Dictionary in state["civil_response"]["offense_records"]:
		assert_eq(record["trigger_kind"], "accepted_start" if record["victim_actor_id"] == "resident" else "authorized_hit")
		assert_eq(record["trigger"].get("actor_id", record["trigger"].get("attacker_id")), "player")
	assert_true(Response.hostile(state, "reporter"))
	assert_true(Response.hostile(state, "officer"))


func test_reporter_incapacitation_then_actual_officer_attack_reopens_without_stale_reason() -> void:
	var state := _state(_bundle({"shape": "adjacent_all", "reporter": [2, 3], "officer": [1, 5]}))
	if state.is_empty(): return
	state["actors"]["reporter"]["stats"]["hp"] = 1
	var head: String = state["actors"]["player"]["deck_state"]["prepared"][0]
	var commands: Array = [_command(state, "player", "play_prepared", {"card_instance_id": head, "target_id": "resident"})]
	for _index in 16:
		var result := Step.step(state, commands)
		commands = []
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		state = result["state"]
		if state["civil_response"]["phase"] == "closed" and state["actors"]["player"]["action_phase"] == "idle": break
	assert_true(state["actors"]["reporter"]["is_downed"], "an actual area contact incapacitates the reporter")
	assert_eq(state["civil_response"]["phase"], "closed")
	assert_eq(state["civil_response"]["close_reason"], "reporter_incapacitated")
	assert_false(Response.hostile(state, "officer"))
	commands = [_command(state, "player", "move", {"cell": [1, 4]})]
	for _index in 25:
		var result := Step.step(state, commands)
		commands = []
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		state = result["state"]
		if not state["actors"]["player"]["is_moving"] and state["actors"]["player"]["cell_x"] == 1: break
	assert_eq([state["actors"]["player"]["cell_x"], state["actors"]["player"]["cell_y"]], [1, 4])
	var result := Step.step(state, [_command(state, "player", "basic_attack", {"target_id": "officer"})])
	assert_true(result.get("ok", false), str(result.get("diagnostics")))
	if not result.get("ok", false): return
	state = result["state"]
	assert_eq(state["civil_response"]["phase"], "engaged")
	assert_eq(state["civil_response"]["close_reason"], "")
	assert_true(Response.hostile(state, "officer"))
	assert_eq(Response.state_diagnostic(state), "")
	var forged := state.duplicate(true)
	forged["civil_response"]["close_reason"] = "reporter_incapacitated"
	assert_eq(Response.state_diagnostic(forged), "open response carries a close reason")
	state["actors"]["player"]["stats"]["hp"] = 1
	for _index in 120:
		result = Step.step(state, [])
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		state = result["state"]
		if not String(state["terminal_result"]).is_empty(): break
	assert_eq(state["terminal_result"], "defeat", "real retaliation reaches a terminal instead of a hand-set result")
	var exported := Response.export_progress(state)
	assert_true(exported.get("ok", false), str(exported.get("diagnostic")))
	assert_eq(exported["progress"]["close_reason"], "")
	assert_gte(exported["progress"]["officer_capture_tick"], 0)
	assert_true(Codec.capture_checkpoint(state).get("ok", false))


func test_actual_projectile_contact_can_be_first_observation_but_victim_cannot_report_itself() -> void:
	for victim: String in ["resident", "reporter"]:
		var bundle := _bundle({"shape": "line_projectile", "sight_range": 2 if victim == "resident" else 6,
			"resident": [6, 4] if victim == "resident" else [3, 5],
			"reporter": [2, 1] if victim == "resident" else [6, 4]})
		var state := _state(bundle)
		if state.is_empty(): return
		# Keep the real target in the ray so this case isolates contact-time sight.
		state["actors"][victim]["hard_cc_until_tick"] = 1000
		var captured := Codec.capture_checkpoint(state)
		assert_true(captured.get("ok", false), str(captured.get("diagnostic")))
		if not captured.get("ok", false): return
		var payload := Codec.encode_checkpoint(captured["checkpoint"])
		var transcript: Dictionary = Codec.begin(state)["transcript"]
		var head: String = state["actors"]["player"]["deck_state"]["prepared"][0]
		var commands: Array = [_command(state, "player", "play_prepared", {"card_instance_id": head, "target_id": victim})]
		var released := false
		var moved := false
		var contact: Dictionary = {}
		for _index in 40:
			if released and not moved and victim == "resident":
				commands = [_command(state, "player", "move", {"cell": [2, 3]})]
				moved = true
			var result := Step.step(state, commands)
			assert_true(result.get("ok", false), str(result.get("diagnostics")))
			if not result.get("ok", false): return
			var appended := Codec.append_step(transcript, state, commands, result)
			assert_true(appended.get("ok", false))
			if not appended.get("ok", false): return
			transcript = appended["transcript"]
			state = result["state"]
			commands = []
			if not released:
				assert_true(state["civil_response"]["observed_offense"].is_empty(), "the accepted start is outside sight or targets the reporter")
				released = not state["projectiles"].is_empty()
			for event: Dictionary in result["events"]:
				if event.get("kind") in ["hit", "blocked"] and event.get("attacker_id") == "player" and event.get("target_id") == victim:
					contact = event.duplicate(true)
			if not contact.is_empty(): break
		assert_true(released)
		assert_false(contact.is_empty(), "only a real authorized projectile contact supplies the observation")
		if contact.is_empty(): return
		if victim == "resident":
			assert_eq(state["civil_response"]["observed_offense"], contact)
			assert_eq(state["civil_response"]["phase"], "messenger")
			assert_eq(state["civil_response"]["last_known_player_cell"], [2, 3])
			assert_eq(state["civil_response"]["offense_records"][0]["trigger_kind"], "accepted_start", "the original first-offense proof is retained")
			var forged := state.duplicate(true)
			forged["civil_response"]["observed_offense"]["kind"] = "miss"
			assert_eq(Response.state_diagnostic(forged), "response witness memory differs")
		else:
			assert_true(state["civil_response"]["observed_offense"].is_empty())
			assert_eq(state["civil_response"]["phase"], "waiting_offense")
		assert_eq(Response.state_diagnostic(state), "")
		assert_true(Codec.capture_checkpoint(state).get("ok", false))
		var verified := Replay.verify(payload, bundle, transcript)
		assert_true(verified.get("ok", false), str(verified.get("diagnostic")))
		if verified.get("ok", false): assert_eq(verified["state"], state)


func test_pending_report_holds_victory_but_escape_exports_unfinished_job() -> void:
	var result := _offend(_state(_bundle()))
	if not result.get("ok", false): return
	var state: Dictionary = result["state"]
	state = BattleReducer.down_actor(state, "resident", state["combat_tick"])["state"]
	for _index in 15:
		result = Step.step(state, [])
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		state = result["state"]
		assert_eq(state["terminal_result"], "")
	# Terminal escape is an owner-return boundary, not permission to cancel tasks.
	state["terminal_result"] = "escape"
	var exported := Response.export_progress(state)
	assert_true(exported["ok"])
	assert_eq(exported["progress"]["phase"], "messenger")
	assert_eq(exported["progress"]["report_tick"], -1)
	assert_eq(exported["progress"]["actor_cells"]["reporter"], [state["actors"]["reporter"]["cell_x"], state["actors"]["reporter"]["cell_y"]])
	exported["progress"]["actor_cells"]["reporter"][0] = 999
	assert_ne(state["actors"]["reporter"]["cell_x"], 999)


func test_partial_report_checkpoint_replay_and_forgery_rejection() -> void:
	var bundle := _bundle({"officer": [3, 1]})
	var result := _offend(_state(bundle))
	if not result.get("ok", false): return
	var state: Dictionary = result["state"]
	for _index in 6:
		result = Step.step(state, [])
		if not result.get("ok", false): fail_test(str(result.get("diagnostics"))); return
		state = result["state"]
	var capture := Codec.capture_checkpoint(state)
	assert_true(capture.get("ok", false), str(capture.get("diagnostic")))
	if not capture.get("ok", false): return
	var payload := Codec.encode_checkpoint(capture["checkpoint"])
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	for _index in 70:
		result = Step.step(state, [])
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		var appended := Codec.append_step(transcript, state, [], result)
		assert_true(appended.get("ok", false))
		if not appended.get("ok", false): return
		transcript = appended["transcript"]
		state = result["state"]
	var verified := Replay.verify(payload, bundle, transcript)
	assert_true(verified.get("ok", false), str(verified.get("diagnostic")))
	if verified.get("ok", false): assert_eq(verified["final_state_hash"], StateHash.of(state))
	for key: String in ["plan", "phase", "timer"]:
		var forged: Dictionary = capture["checkpoint"].duplicate(true)
		match key:
			"plan": forged["state"]["civil_response"]["plan"]["report_ticks"] += 1
			"phase": forged["state"]["civil_response"]["phase"] = "engaged"
			"timer": forged["state"]["civil_response"]["report_progress_ticks"] = 999
		forged["state_hash"] = StateHash.of(forged["state"])
		assert_false(Codec.restore_checkpoint(forged, bundle).get("ok", true), key)


func test_capture_waits_for_released_projectile_and_late_officer_downing() -> void:
	var state := _state(_bundle({"shape": "line_projectile", "resident": [3, 5], "officer": [5, 4]}))
	if state.is_empty(): return
	state["actors"]["officer"]["stats"]["hp"] = 1
	state["actors"]["officer"]["hard_cc_until_tick"] = 1000
	var head: String = state["actors"]["player"]["deck_state"]["prepared"][0]
	var commands: Array = [_command(state, "player", "play_prepared", {"card_instance_id": head, "target_id": "officer"})]
	for _index in 8:
		var result := Step.step(state, commands)
		commands = []
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		state = result["state"]
		if not state["projectiles"].is_empty(): break
	assert_false(state["projectiles"].is_empty(), "fixture released a real reducer projectile")
	if state["projectiles"].is_empty(): return
	state = BattleReducer.down_actor(state, "player", state["combat_tick"])["state"]
	for _index in 35:
		var result := Step.step(state, [])
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		state = result["state"]
		assert_eq(state["civil_response"]["officer_capture_tick"], -1)
		if state["projectiles"].is_empty(): break
	assert_true(state["projectiles"].is_empty())
	assert_true(state["actors"]["officer"]["is_downed"])
	assert_eq(state["terminal_result"], "defeat")


func _rules_raw() -> Dictionary:
	var raw: Dictionary = _base["rulesets"][BASE_RULE].to_dict()
	raw.merge({"schema_version": 18, "civil_response_policy": "physical_report_v1", "npc_action_policy": "flat_roles_ready_v1",
		"support_policy": "none", "passive_reaction_policy": "single_v1", "hit_chance_policy": "none",
		"action_speed_policy": "none", "action_speed_reference": 0}, true)
	return raw


func _scenario_raw(options: Dictionary = {}) -> Dictionary:
	var raw: Dictionary = _base["scenarios"][BASE_SCENE].to_dict()
	var terrain: Array = [".........", ".........", ".........", ".........", "E........", ".........", ".........", "........."]
	if options.get("wall", false): terrain[2] = "..#......"
	raw.merge({"schema_version": 19, "width": 9, "height": 8, "terrain": terrain,
		"objective": "defeat_or_escape", "escape_actor_id": "player", "reinforcements": [],
		"civil_response_plan": {"schema_version": 1, "player_actor_id": "player", "primary_target_actor_id": "resident",
			"reporter_actor_id": "reporter", "officer_actor_id": "officer", "sight_range_cells": options.get("sight_range", 6),
			"report_ticks": 30, "engage_range_cells": 1}}, true)
	var template: Dictionary = raw["units"][1].duplicate(true)
	raw["units"].append(template.duplicate(true))
	raw["units"].append(template.duplicate(true))
	var names := ["player", "resident", "reporter", "officer"]
	for index in 4:
		var unit: Dictionary = raw["units"][index]
		unit.erase("passive_reactions")
		unit["unit_id"] = names[index]
		unit["deck_id"] = DECK_ID
		unit["qi_regen_per_legacy_turn"] = 0
		unit["cell"] = options.get(names[index], [[2, 4], [3, 4], [2, 1], [7, 6]][index]).duplicate()
		unit["stats"] = {"hp": 10000, "hp_max": 10000, "qi": 20, "qi_max": 20,
			"poise": 10000, "poise_max": 10000, "attack": 0, "defense": 0, "speed": 14, "evasion": 0}
	return raw


func _bundle(options: Dictionary = {}) -> Dictionary:
	if _base.is_empty(): return {}
	var rules := Rules.from_dict(_rules_raw())
	assert_not_null(rules)
	if rules == null: return {}
	var skill_raw: Dictionary = _base["skills"]["rt.skill.local_civilian_liuye_feidao"].to_dict()
	skill_raw.merge({"id": SKILL_ID, "display_name": "Synthetic response attack", "qi_cost": 0,
		"startup_ticks": 2, "active_ticks": 1, "recovery_ticks": 2, "damage": 2, "poise_damage": 0,
		"shape": options.get("shape", "single_adjacent"), "range_cells": 4 if options.get("shape") == "line_projectile" else 1}, true)
	if skill_raw["shape"] == "line_projectile": skill_raw["projectile_ticks_per_cell"] = 5
	else: skill_raw.erase("projectile_ticks_per_cell")
	var skill := Skill.from_dict(skill_raw, rules)
	assert_not_null(skill)
	if skill == null: return {}
	var rulesets := {BASE_RULE: rules}
	var skills := {SKILL_ID: skill}
	var deck := Deck.from_dict({"schema_version": 3, "id": DECK_ID, "ruleset_id": BASE_RULE,
		"cards": [{"instance_id": "response_1", "skill_id": SKILL_ID}, {"instance_id": "response_2", "skill_id": SKILL_ID}]}, rulesets, skills)
	assert_not_null(deck)
	if deck == null: return {}
	var decks := {DECK_ID: deck}
	var scenario := Scenario.from_dict(_scenario_raw(options), rulesets, decks)
	assert_not_null(scenario)
	if scenario == null: return {}
	return {"rulesets": rulesets, "skills": skills, "decks": decks, "scenarios": {BASE_SCENE: scenario},
		"content_hash": StateHash.of({"rules": rules.to_dict(), "skill": skill.to_dict(), "deck": deck.to_dict(), "scenario": scenario.to_dict()})}


func _state(bundle: Dictionary) -> Dictionary:
	if bundle.is_empty(): return {}
	var state: Dictionary = Factory.begin(bundle, BASE_SCENE, "rt.battle.response_fixture", 83)
	var commands: Array = []
	for id: String in state["draft_pending_actors"]:
		commands.append(_command(state, id, "draft_commit", {"card_instance_ids": state["actors"][id]["deck_state"]["candidates"].duplicate()}))
	var result := Step.step(state, commands)
	assert_true(result.get("ok", false), str(result.get("diagnostics")))
	return result["state"] if result.get("ok", false) else {}


func _offend(state: Dictionary) -> Dictionary:
	if state.is_empty(): return {"ok": false}
	return Step.step(state, [_command(state, "player", "basic_attack", {"target_id": "resident"})])


func _command(state: Dictionary, id: String, kind: String, payload: Dictionary) -> Dictionary:
	return {"schema_version": 2, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": int(state["actors"][id]["last_command_seq"]) + 1, "request_id": "response_%s_%d_%s" % [id, state["combat_tick"], kind],
		"actor_id": id, "source": "manual" if id == "player" else "npc", "kind": kind, "payload": payload}


func _events(result: Dictionary, kind: String) -> Array:
	return result.get("events", []).filter(func(event: Dictionary) -> bool: return event.get("kind") == kind)
