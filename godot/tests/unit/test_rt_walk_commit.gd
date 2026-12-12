extends GutTest
## Midpoint follow-up: exact cell transfer, reservation, restore and legacy seam.

const DIR := "res://labs/combat_rt_lab/data/experiments/escort_accounts_hall_v1"
const OLD_RULE := "rt.ruleset.escort_accounts_hall_trial_v1"
const OLD_SCENE := "rt.scenario.escort_accounts_hall_trial_v1"
const RULE := "rt.ruleset.walk_commit_test"
const SCENE := "rt.scenario.walk_commit_test"
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Rules = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Scenarios = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Skills = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const Decks = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const ActorFactory = preload("res://labs/combat_rt_lab/runtime/actor_state_factory.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Move = preload("res://labs/combat_rt_lab/runtime/rt_battle_reducer.gd")
const Walk = preload("res://labs/combat_rt_lab/runtime/rt_walk_commit_rules.gd")
const Observe = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")

var _legacy: Dictionary = {}
var _events: Array = []


func before_all() -> void:
	var loaded: Variant = Loader.load_directory(DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if loaded is Dictionary: _legacy = loaded


func before_each() -> void:
	_events = []


func test_schema12_explicit_policy_and_unchanged_old_definition_and_opening_hashes() -> void:
	if _legacy.is_empty(): return
	assert_eq(_legacy["content_hash"], "38d6b97f0ecbae29a53a4314eeabc6ad39e68e31709d7805d5f490e232f1bb6d")
	var old: RtRulesetDef = _legacy["rulesets"][OLD_RULE]
	assert_eq(old.movement_commit_policy, "end_step")
	assert_false(old.to_dict().has("movement_commit_policy"))
	var opening: Variant = Factory.begin(_legacy, OLD_SCENE, "rt.battle.escort_accounts_hall_2812", 2812)
	assert_typeof(opening, TYPE_DICTIONARY)
	if opening is Dictionary:
		assert_eq(StateHash.of(opening), "ff5f63e8461da49d29f8ccd9a0a330d6137a615e22384af65c5aacc016a3ab81")
		assert_false(opening["board"].has("movement_commit_policy"))
		assert_false(opening.has("spatial_tick"))
		for actor: Dictionary in opening["actors"].values():
			assert_false(actor.has("move_commit_tick"))
			assert_false(actor.has("move_committed"))
	var bad: Dictionary = old.to_dict()
	bad["movement_commit_policy"] = "midpoint_v1"
	assert_null(Rules.from_dict(bad))
	assert_push_error("未知键")
	var fixture := _fixture()
	if fixture.is_empty(): return
	var raw: Dictionary = fixture["content"]["rulesets"][RULE].to_dict()
	assert_eq(raw["schema_version"], 12)
	assert_eq(raw["movement_commit_policy"], "midpoint_v1")
	bad = raw.duplicate(true)
	bad.erase("movement_commit_policy")
	assert_null(Rules.from_dict(bad))
	assert_push_error("缺少必填键")
	for value: Variant in ["midpoint", 1, true]:
		bad = raw.duplicate(true)
		bad["movement_commit_policy"] = value
		assert_null(Rules.from_dict(bad))
		assert_push_error("movement_commit_policy")
	var m4: Variant = Loader.load_directory("res://labs/combat_rt_lab/data/experiments/escort_roles_v1")
	assert_typeof(m4, TYPE_DICTIONARY)
	if m4 is Dictionary:
		assert_eq(m4["content_hash"], "ec6933c8c94a9761888d760d1eea2df50ea831ebf21b16a37c2f54a592c26a52")
		var m4_opening: Variant = Factory.begin(m4, "rt.scenario.escort_roles_trial_v1", "rt.battle.escort_roles_comparison_v1", 2813)
		assert_typeof(m4_opening, TYPE_DICTIONARY)
		if m4_opening is Dictionary:
			assert_false(m4_opening["board"].has("movement_commit_policy"))
			for actor: Dictionary in m4_opening["actors"].values():
				assert_false(actor.has("move_commit_tick"))
				assert_false(actor.has("move_committed"))
			var captured := Codec.capture_checkpoint(m4_opening)
			assert_true(captured.get("ok", false))
			if captured.get("ok", false):
				var forged: Dictionary = m4_opening.duplicate(true)
				forged["ruleset"]["schema_version"] = 12
				forged["ruleset"]["movement_commit_policy"] = "midpoint_v1"
				forged["board"]["movement_commit_policy"] = "midpoint_v1"
				for actor: Dictionary in forged["actors"].values():
					actor["move_commit_tick"] = 0
					actor["move_committed"] = false
				assert_eq(Walk.state_diagnostic(forged), "", "internally valid forgery still lacks loaded-content authority")
				_assert_forged_rejected(captured["checkpoint"], forged, m4)
				forged = m4_opening.duplicate(true)
				forged["actors"]["player"]["move_commit_tick"] = 0
				assert_false(Walk.state_diagnostic(forged).is_empty())
				_assert_forged_rejected(captured["checkpoint"], forged, m4)


func test_even_odd_and_single_tick_steps_commit_before_finishing() -> void:
	for duration: int in [24, 25, 1]:
		var fixture := _fixture("midpoint_v1", duration)
		if fixture.is_empty(): return
		var state: Dictionary = fixture["state"]
		state = _step(state, [_command(state, "player", "move", {"cell": [3, 7]})])
		if state.is_empty(): return
		var commit: int = Walk.commit_tick(0, duration)
		assert_eq(state["actors"]["player"]["move_commit_tick"], commit)
		assert_eq(state["actors"]["player"]["move_finish_tick"], duration)
		state = _until(state, commit)
		_assert_position(state, [2, 7], ["3,7=player"], false, true)
		assert_eq(state["spatial_tick"], commit - 1)
		state = _step(state, [])
		assert_eq(state["spatial_tick"], commit)
		_assert_position(state, [3, 7], [], duration > 1, duration > 1)
		assert_eq(_event_count("move_committed"), 1)
		if duration > 1:
			state = _step(state, [])
			_assert_position(state, [3, 7], [], true, true)
			state = _until(state, duration)
			assert_true(state["actors"]["player"]["is_moving"])
			state = _step(state, [])
		assert_false(state["actors"]["player"]["is_moving"])
		assert_eq(state["actors"]["player"]["move_commit_tick"], 0)
		assert_false(state["actors"]["player"]["move_committed"])
		assert_eq(_event_count("move_completed"), 1)
		_events = []


func test_end_step_opt_in_retains_old_source_until_finish_and_no_new_actor_fields() -> void:
	var fixture := _fixture("end_step", 25)
	if fixture.is_empty(): return
	var state: Dictionary = fixture["state"]
	assert_eq(state["board"]["movement_commit_policy"], "end_step")
	state = _step(state, [_command(state, "player", "move", {"cell": [3, 7]})])
	state = _until(state, 20)
	assert_eq(_cell(state, "player"), [2, 7])
	assert_eq(state["move_reservations"], ["3,7=player"])
	assert_false(state["actors"]["player"].has("move_commit_tick"))
	assert_false(state["actors"]["player"].has("move_committed"))
	state = _until(state, 26)
	assert_eq(_cell(state, "player"), [3, 7])
	assert_eq(_event_count("move_committed"), 0)


func test_contested_cell_arbitration_is_order_independent_and_swaps_stay_blocked() -> void:
	var fixture := _fixture("midpoint_v1", 25, {"looter": [3, 6]})
	if fixture.is_empty(): return
	var initial: Dictionary = fixture["state"]
	var commands := [_command(initial, "player", "move", {"cell": [3, 7]}),
		_command(initial, "looter", "move", {"cell": [3, 7]})]
	var a := _step(initial, commands)
	commands.reverse()
	var reordered := initial.duplicate(true)
	var actor_order: Dictionary = {}
	var ids: Array = reordered["actors"].keys()
	ids.reverse()
	for id: String in ids: actor_order[id] = reordered["actors"][id]
	reordered["actors"] = actor_order
	var b := _step(reordered, commands)
	assert_eq(StateHash.of(a), StateHash.of(b))
	assert_eq(a["move_reservations"], ["3,7=looter"])
	a = _until(a, 14)
	assert_eq(_cell(a, "looter"), [3, 7])
	assert_eq(_cell(a, "player"), [2, 7])
	fixture = _fixture("midpoint_v1", 25, {"looter": [3, 7]})
	initial = fixture["state"]
	a = _step(initial, [_command(initial, "player", "move", {"cell": [3, 7]}),
		_command(initial, "looter", "move", {"cell": [2, 7]})])
	assert_false(a["actors"]["player"]["is_moving"])
	assert_false(a["actors"]["looter"]["is_moving"])
	assert_eq(a["move_reservations"], [])


func test_source_release_allows_follower_but_no_extra_step_before_finish() -> void:
	var fixture := _fixture("midpoint_v1", 25, {"looter": [2, 6]})
	if fixture.is_empty(): return
	var state: Dictionary = fixture["state"]
	state = _step(state, [_command(state, "player", "move", {"cell": [3, 7]})])
	state = _until(state, 13)
	state = _step(state, [_command(state, "looter", "move", {"cell": [2, 7]})])
	assert_true(state["actors"]["looter"]["is_moving"])
	assert_eq(state["move_reservations"], ["2,7=looter"])
	assert_eq(_cell(state, "player"), [3, 7])
	state = _step(state, [_command(state, "player", "move", {"cell": [4, 7]})])
	assert_eq(state["actors"]["player"]["move_finish_tick"], 25)
	assert_eq(state["actors"]["player"]["move_to_x"], 3)
	assert_eq(state["move_reservations"], ["2,7=looter"])
	assert_eq(Walk.state_diagnostic(state), "")


func test_cancel_before_and_after_midpoint_never_reclaims_released_source() -> void:
	for boundary: int in [12, 13, 14]:
		var fixture := _fixture()
		if fixture.is_empty(): return
		var state: Dictionary = fixture["state"]
		state = _step(state, [_command(state, "player", "move", {"cell": [3, 7]})])
		state = _until(state, boundary + 1)
		var cancelled := Move.cancel_movement(state, "player", "fixture_interrupt")
		assert_typeof(cancelled["state"], TYPE_DICTIONARY)
		state = cancelled["state"]
		_assert_position(state, [2, 7] if boundary < 13 else [3, 7], [], false, false)
		assert_eq(state["actors"]["player"]["move_commit_tick"], 0)
		assert_eq(Walk.state_diagnostic(state), "")


func test_observation14_exposes_only_public_locked_boundaries_and_is_read_only() -> void:
	var fixture := _fixture()
	if fixture.is_empty(): return
	var state: Dictionary = fixture["state"]
	state = _step(state, [_command(state, "player", "move", {"cell": [3, 7]})])
	var hash_before := StateHash.of(state)
	var observation := Observe.observe(state, "looter")
	assert_eq(observation["schema_version"], 14)
	assert_eq(observation["spatial_tick"], 0)
	assert_false(observation.has("rng_states"))
	for actor: Dictionary in observation["actors"]:
		assert_false(actor.has("deck_state"))
		assert_false(actor.has("hit_rng_cursor"))
		assert_true(actor.has("move_committed"))
		assert_true(actor.has("move_commit_tick"))
		if actor["actor_id"] == "player":
			assert_eq(actor["move_commit_tick"], 13)
			assert_eq(actor["move_finish_tick"], 25)
	assert_eq(StateHash.of(state), hash_before)
	var old: Variant = Factory.begin(_legacy, OLD_SCENE, "rt.battle.old_observe", 2812)
	assert_ne(Observe.observe(old, "player")["schema_version"], 14)


func test_checkpoint_on_each_side_replays_and_rejects_forged_ledgers_and_content() -> void:
	for sampled: int in [12, 13, 14]:
		var fixture := _fixture()
		if fixture.is_empty(): return
		var content: Dictionary = fixture["content"]
		var state: Dictionary = fixture["state"]
		state = _step(state, [_command(state, "player", "move", {"cell": [3, 7]})])
		state = _until(state, sampled + 1)
		var captured := Codec.capture_checkpoint(state)
		assert_true(captured.get("ok", false), str(captured.get("diagnostic", "")))
		if not captured.get("ok", false): return
		var encoded := Codec.encode_checkpoint(captured["checkpoint"])
		var restored := Codec.decode_checkpoint(encoded, content)
		assert_true(restored.get("ok", false), str(restored.get("diagnostic", "")))
		if not restored.get("ok", false): return
		assert_eq(restored["state"], state)
		var begun := Codec.begin(state)
		var transcript: Dictionary = begun["transcript"]
		var continued: Dictionary = restored["state"]
		for _i in 16:
			var result := Step.step(continued, [])
			assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
			if not result.get("ok", false): return
			var appended := Codec.append_step(transcript, continued, [], result)
			assert_true(appended.get("ok", false))
			transcript = appended["transcript"]
			continued = result["state"]
		var verified := Replay.verify(encoded, content, transcript)
		assert_true(verified.get("ok", false), str(verified.get("diagnostic", "")))
		if verified.get("ok", false): assert_eq(verified["state"], continued)
		var mutations: Array = [
			["move_commit_tick", 12], ["move_commit_tick", 13.0], ["move_committed", not state["actors"]["player"]["move_committed"]],
			["cell_x", 4], ["move_to_y", 8], ["move_finish_tick", 10],
			["root_until_tick", 30], ["hard_cc_until_tick", 30],
			["root_until_tick", 30.0], ["hard_cc_until_tick", "30"],
			["root_until_tick", -1], ["hard_cc_until_tick", -1]]
		for mutation: Array in mutations:
			var forged := state.duplicate(true)
			forged["actors"]["player"][mutation[0]] = mutation[1]
			_assert_forged_rejected(captured["checkpoint"], forged, content)
		for kind: String in ["duplicate", "missing", "bad_clock", "board_policy", "timing", "rule"]:
			var forged := state.duplicate(true)
			match kind:
				"duplicate": forged["occupancy"].append(forged["occupancy"][0])
				"missing": forged["actors"]["player"].erase("move_commit_tick")
				"bad_clock": forged["spatial_tick"] = int(forged["combat_tick"]) + 1
				"board_policy": forged["board"]["movement_commit_policy"] = "end_step"
				"timing": forged["board"]["movement_timing"] = {"policy": "fixed", "base_ticks": 1}
				"rule": forged["ruleset"]["move_ticks_per_cell"] = 1
			_assert_forged_rejected(captured["checkpoint"], forged, content)


func test_actor_factory_initializes_reinforcements_without_polluting_old_actor_shape() -> void:
	var fixture := _fixture()
	if fixture.is_empty(): return
	var content: Dictionary = fixture["content"]
	var rule: RtRulesetDef = content["rulesets"][RULE]
	var unit: Dictionary = content["scenarios"][SCENE].units[0]
	var built := ActorFactory.build(unit, content["decks"], content["skills"], "rt.battle.reinforcement_midpoint", 1, rule)
	assert_true(built.get("ok", false))
	if built.get("ok", false):
		assert_eq(built["actor"]["move_commit_tick"], 0)
		assert_false(built["actor"]["move_committed"])
	var old_rule: RtRulesetDef = _legacy["rulesets"][OLD_RULE]
	var old_unit: Dictionary = _legacy["scenarios"][OLD_SCENE].units[0]
	built = ActorFactory.build(old_unit, _legacy["decks"], _legacy["skills"], "rt.battle.reinforcement_old", 1, old_rule)
	assert_true(built.get("ok", false))
	if built.get("ok", false): assert_false(built["actor"].has("move_commit_tick"))


func _fixture(policy: String = "midpoint_v1", duration: int = 25, starts: Dictionary = {}) -> Dictionary:
	if _legacy.is_empty(): return {}
	var raw: Dictionary = _legacy["rulesets"][OLD_RULE].to_dict()
	raw["schema_version"] = 12
	raw["id"] = RULE
	raw["movement_policy"] = "fixed"
	raw["minimum_walk_ticks"] = 0
	raw["lightness_policy"] = "none"
	raw["movement_commit_policy"] = policy
	raw["move_ticks_per_cell"] = duration
	var rule: RtRulesetDef = Rules.from_dict(raw)
	assert_not_null(rule)
	if rule == null: return {}
	var rules := {RULE: rule}
	var skills: Dictionary = {}
	var decks: Dictionary = {}
	var skill_raw: Array = []
	var deck_raw: Array = []
	for old_skill: RtSkillDef in _legacy["skills"].values():
		var value := old_skill.to_dict()
		var skill: RtSkillDef = Skills.from_dict(value, rule)
		assert_not_null(skill)
		if skill == null: return {}
		skills[skill.id] = skill
		skill_raw.append(value)
	for old_deck: RtDeckDef in _legacy["decks"].values():
		var value := old_deck.to_dict()
		value["ruleset_id"] = RULE
		var deck: RtDeckDef = Decks.from_dict(value, rules, skills)
		assert_not_null(deck)
		if deck == null: return {}
		decks[deck.id] = deck
		deck_raw.append(value)
	var scenario_raw: Dictionary = _legacy["scenarios"][OLD_SCENE].to_dict()
	scenario_raw["id"] = SCENE
	scenario_raw["ruleset_id"] = RULE
	for unit: Dictionary in scenario_raw["units"]:
		unit["control_mode"] = "manual"
		if starts.has(unit["unit_id"]): unit["cell"] = starts[unit["unit_id"]]
	var scenario: RtScenarioDef = Scenarios.from_dict(scenario_raw, rules, decks)
	assert_not_null(scenario)
	if scenario == null: return {}
	var content := {"schema_version": 1, "rulesets": rules, "skills": skills, "decks": decks,
		"scenarios": {SCENE: scenario}, "content_hash": StateHash.of({"rulesets": [raw], "skills": skill_raw,
			"decks": deck_raw, "scenarios": [scenario_raw]})}
	var value: Variant = Factory.begin(content, SCENE, "rt.battle.walk_commit_test", 71914)
	assert_typeof(value, TYPE_DICTIONARY)
	if not value is Dictionary: return {}
	var state: Dictionary = value
	var commands: Array = []
	for id: String in state["draft_pending_actors"]:
		var cards: Array = state["actors"][id]["deck_state"]["candidates"]
		commands.append(_command(state, id, "draft_commit", {"card_instance_ids": cards.slice(0, mini(3, cards.size()))}))
	state = _step(state, commands)
	return {"content": content, "state": state}


func _step(state: Dictionary, commands: Array) -> Dictionary:
	if state.is_empty(): return {}
	var result := Step.step(state, commands)
	assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
	if not result.get("ok", false): return {}
	_events.append_array(result["events"])
	return result["state"]


func _until(state: Dictionary, next_tick: int) -> Dictionary:
	while not state.is_empty() and int(state["combat_tick"]) < next_tick:
		state = _step(state, [])
	return state


func _command(state: Dictionary, actor: String, kind: String, payload: Dictionary) -> Dictionary:
	var seq: int = int(state["actors"][actor]["last_command_seq"]) + 1
	return {"schema_version": 1, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "midpoint_%s_%d" % [actor, seq], "actor_id": actor,
		"source": "manual", "kind": kind, "payload": payload}


func _cell(state: Dictionary, actor: String) -> Array:
	return [state["actors"][actor]["cell_x"], state["actors"][actor]["cell_y"]]


func _assert_position(state: Dictionary, cell: Array, reservations: Array, committed: bool, moving: bool) -> void:
	assert_false(state.is_empty())
	if state.is_empty(): return
	assert_eq(_cell(state, "player"), cell)
	assert_eq(RtGridRules.occupant_at(state["occupancy"], cell), "player")
	assert_eq(state["move_reservations"], reservations)
	assert_eq(state["actors"]["player"]["move_committed"], committed)
	assert_eq(state["actors"]["player"]["is_moving"], moving)
	assert_eq(Walk.state_diagnostic(state), "")


func _event_count(kind: String) -> int:
	var count := 0
	for event: Dictionary in _events:
		if event.get("kind", "") == kind: count += 1
	return count


func _assert_forged_rejected(checkpoint: Dictionary, state: Dictionary, content: Dictionary) -> void:
	var forged := checkpoint.duplicate(true)
	forged["state"] = state
	forged["state_hash"] = StateHash.of(state)
	var encoded := Codec.encode_checkpoint(forged)
	assert_false(encoded.is_empty(), "self-hashed malformed semantic fixture remains structurally encodable")
	var decoded := Codec.decode_checkpoint(encoded, content)
	assert_false(decoded.get("ok", true), "self-hashed malformed walk must be refused: %s" % str(state["actors"]["player"]))
