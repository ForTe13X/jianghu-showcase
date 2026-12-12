extends GutTest
## Detached kernel fixtures, not World crime authorization or human input evidence.
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Rules = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Skill = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Part = preload("res://labs/combat_rt_lab/runtime/rt_civil_participation_rules.gd")
const Observe = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const Policy = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const BattleReducer = preload("res://labs/combat_rt_lab/runtime/rt_battle_reducer.gd")
const Hit = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const Objective = preload("res://labs/combat_rt_lab/runtime/objective_rules.gd")
const RULE := "rt.ruleset.local_civilian_v1"
const SCENE := "rt.scenario.local_civilian_v1"
const SKILL := "rt.skill.participation_fixture"
const DECK := "rt.deck.participation_fixture"
var _base: Dictionary = {}

func before_all() -> void:
	var value: Variant = Loader.load_directory("res://labs/combat_rt_lab/data/local_civilian_v1")
	assert_typeof(value, TYPE_DICTIONARY)
	if value is Dictionary: _base = value

func _rules(options: Dictionary = {}) -> Dictionary:
	var raw: Dictionary = _base["rulesets"][RULE].to_dict()
	raw.merge({"schema_version": int(options.get("rules_version", 19)), "civil_response_policy": "none", "civil_participation_policy": Part.POLICY,
		"npc_action_policy": "flat_roles_ready_v1", "support_policy": "none", "passive_reaction_policy": "single_v1",
		"hit_chance_policy": "none", "action_speed_policy": "none", "action_speed_reference": 0,
		"movement_commit_policy": "end_step"}, true)
	if options.get("precontact", false):
		raw["schema_version"] = 21
		raw["civil_precontact_policy"] = Part.PRECONTACT_POLICY
	return raw

func _scenario(options: Dictionary = {}) -> Dictionary:
	var raw: Dictionary = _base["scenarios"][SCENE].to_dict()
	var terrain: Array = [".........", ".........", "E........", ".........", ".........", "........."]
	if options.get("wall", false): terrain[2] = "E....#..."
	raw.merge({"schema_version": 20, "width": 9, "height": 6, "terrain": terrain,
		"objective": "defeat_or_escape", "escape_actor_id": "player", "reinforcements": [],
		"civil_response_plan": {}, "civil_participation_memory": {} if options.get("no_memory", false) else {
			"observer_actor_id": "officer", "target_actor_id": "player", "sight_range_cells": 6}}, true)
	var npc: Dictionary = raw["units"][1].duplicate(true)
	var player: Dictionary = raw["units"][0].duplicate(true)
	player["unit_id"] = "player"
	player["cell"] = options.get("player", [2, 2]).duplicate()
	var officer: Dictionary = npc.duplicate(true)
	officer["unit_id"] = "officer"
	officer["cell"] = options.get("officer", [6, 2]).duplicate()
	officer["civil_participation"] = "hostile"
	officer.erase("retaliation_trigger_actor_id")
	if options.get("neutral_only", false):
		officer["civil_participation"] = "neutral_until_attacked"
		officer["retaliation_trigger_actor_id"] = "player"
	var units: Array = [player, officer]
	for index in int(options.get("neutrals", 1)):
		var neutral: Dictionary = npc.duplicate(true)
		neutral["unit_id"] = "neutral_%d" % index
		neutral["civil_participation"] = "neutral_until_attacked"
		neutral["retaliation_trigger_actor_id"] = "player"
		neutral["cell"] = options.get("neutral_%d" % index, [[3, 2], [2, 3], [4, 4]][index]).duplicate()
		units.append(neutral)
	for unit: Dictionary in units:
		unit.erase("passive_reactions")
		unit["deck_id"] = DECK
		unit["qi_regen_per_legacy_turn"] = 0
		unit["stats"] = {"hp": 10000, "hp_max": 10000, "qi": 20, "qi_max": 20,
			"poise": 10000, "poise_max": 10000, "attack": 0, "defense": 0, "speed": 14, "evasion": 0}
	raw["units"] = units
	return raw

func _bundle(options: Dictionary = {}) -> Dictionary:
	if _base.is_empty(): return {}
	var rule := Rules.from_dict(_rules(options))
	assert_not_null(rule)
	if rule == null: return {}
	var raw: Dictionary = _base["skills"]["rt.skill.local_civilian_liuye_feidao"].to_dict()
	raw.merge({"id": SKILL, "display_name": "Synthetic participation attack", "qi_cost": 0,
		"startup_ticks": 2, "active_ticks": 1, "recovery_ticks": 2, "damage": options.get("damage", 2),
		"poise_damage": 0, "shape": options.get("shape", "single_adjacent"), "range_cells": 1}, true)
	raw.erase("projectile_ticks_per_cell")
	var skill := Skill.from_dict(raw, rule)
	assert_not_null(skill)
	if skill == null: return {}
	var rulesets := {RULE: rule}
	var skills := {SKILL: skill}
	var deck := Deck.from_dict({"schema_version": 3, "id": DECK, "ruleset_id": RULE,
		"cards": [{"instance_id": "part_1", "skill_id": SKILL}, {"instance_id": "part_2", "skill_id": SKILL}]}, rulesets, skills)
	assert_not_null(deck)
	if deck == null: return {}
	var decks := {DECK: deck}
	var scenario := Scenario.from_dict(_scenario(options), rulesets, decks)
	assert_not_null(scenario)
	if scenario == null: return {}
	return {"rulesets": rulesets, "skills": skills, "decks": decks, "scenarios": {SCENE: scenario},
		"content_hash": StateHash.of({"rule": rule.to_dict(), "skill": skill.to_dict(), "deck": deck.to_dict(), "scenario": scenario.to_dict()})}

func _command(state: Dictionary, actor: String, kind: String, payload: Dictionary) -> Dictionary:
	return {"schema_version": 2, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": int(state["actors"][actor]["last_command_seq"]) + 1, "request_id": "part_%s_%s_%d" % [actor, kind, state["combat_tick"]],
		"actor_id": actor, "source": "manual" if actor == "player" else "npc", "kind": kind, "payload": payload}

func _state(bundle: Dictionary) -> Dictionary:
	if bundle.is_empty(): return {}
	var state: Dictionary = Factory.begin(bundle, SCENE, "rt.battle.participation_fixture", 83)
	var commands: Array = []
	for id: String in state["draft_pending_actors"]:
		commands.append(_command(state, id, "draft_commit", {"card_instance_ids": state["actors"][id]["deck_state"]["candidates"].duplicate()}))
	var result := Step.step(state, commands)
	assert_true(result.get("ok", false), str(result.get("diagnostics")))
	return result["state"] if result.get("ok", false) else {}

func _events(result: Dictionary, kind: String) -> Array:
	return result.get("events", []).filter(func(event: Dictionary) -> bool: return event.get("kind") == kind)

func test_rules19_opt_in_and_old_rules_keep_exact_serialization() -> void:
	var raw := _rules()
	assert_eq(Rules.from_dict(raw).to_dict(), raw)
	raw.erase("civil_participation_policy")
	assert_null(Rules.from_dict(raw)); assert_push_error("civil_participation_policy")
	raw = _rules(); raw["civil_participation_policy"] = "all_invulnerable"
	assert_null(Rules.from_dict(raw)); assert_push_error("civil_participation_policy")
	raw = _rules(); raw["civil_response_policy"] = "physical_report_v1"
	assert_null(Rules.from_dict(raw)); assert_push_error("without physical report")
	var old: Dictionary = _base["rulesets"][RULE].to_dict()
	assert_eq(Rules.from_dict(old).to_dict(), old)
	assert_false(old.has("civil_participation_policy"))
	var prior: Dictionary = old.duplicate(true)
	prior.merge({"schema_version": 18, "civil_response_policy": "none", "npc_action_policy": "flat_roles_ready_v1"}, true)
	assert_eq(Rules.from_dict(prior).to_dict(), prior)

func test_scenario20_requires_memory_and_source_pinned_npc_profiles() -> void:
	var bundle := _bundle()
	if bundle.is_empty(): return
	for alteration: String in ["memory", "profile", "hostile_trigger", "neutral_trigger"]:
		var raw := _scenario()
		match alteration:
			"memory": raw.erase("civil_participation_memory")
			"profile": raw["units"][2].erase("civil_participation")
			"hostile_trigger": raw["units"][1]["retaliation_trigger_actor_id"] = "player"
			"neutral_trigger": raw["units"][2].erase("retaliation_trigger_actor_id")
		assert_null(Scenario.from_dict(raw, bundle["rulesets"], bundle["decks"]))
		assert_push_error("participation")
	var old: Dictionary = _base["scenarios"][SCENE].to_dict()
	assert_eq(Scenario.from_dict(old, _base["rulesets"], _base["decks"]).to_dict(), old)
	assert_false(old.has("civil_participation_memory"))

func test_officer_only_is_hostile_without_retaliation_or_fake_report() -> void:
	var state := _state(_bundle({"neutrals": 0}))
	if state.is_empty(): return
	assert_true(Part.hostile(state, "officer"))
	assert_false(state["actors"]["officer"].has("retaliation_started_tick"))
	assert_false(state.has("civil_response"))
	assert_eq(state["civil_participation"]["offense_records"], [])
	assert_eq(state["civil_participation"]["last_known_player_cell"], [])
	assert_eq(state["civil_participation"]["last_sighting_tick"], -1)

func test_neutral_body_is_public_but_auto_focus_and_npc_scheduling_ignore_it() -> void:
	var state := _state(_bundle())
	if state.is_empty(): return
	var observed := Observe.observe(state, "player")
	assert_eq(observed["schema_version"], 18)
	assert_eq(Policy.version_for_state(state), "rt_policy_v6_civil_participation")
	assert_false(Part.hostile(state, "neutral_0"))
	assert_true(Part.hostile(state, "officer"))
	assert_eq(Policy._choose_action(observed, "player", "auto").get("target_id"), "officer")
	var scheduled := Policy.prepare_evaluations_deltas(state, 0)
	assert_true(scheduled.any(func(delta: WorldDelta) -> bool: return delta.target_path.begins_with("actors.officer.")))
	assert_false(scheduled.any(func(delta: WorldDelta) -> bool: return delta.target_path.begins_with("actors.neutral_0.")))
	for actor: Dictionary in observed["actors"]:
		assert_false(actor.has("deck_rng_cursor"))
		assert_false(actor.has("policy_pending_kind"))
	assert_false(observed.has("civil_response"))

func test_manual_neutral_attack_records_once_and_enables_real_retaliation() -> void:
	var state := _state(_bundle())
	if state.is_empty(): return
	var result := Step.step(state, [_command(state, "player", "basic_attack", {"target_id": "neutral_0"})])
	assert_true(result["ok"])
	state = result["state"]
	assert_true(Part.hostile(state, "neutral_0"))
	assert_eq(state["civil_participation"]["offense_records"][0]["trigger_kind"], "accepted_start")
	assert_eq(_events(result, "civil_offense_recorded").size(), 1)
	for _tick in 14:
		result = Step.step(state, [])
		assert_true(result["ok"])
		state = result["state"]
		assert_eq(_events(result, "civil_offense_recorded").size(), 0)
	assert_eq(state["civil_participation"]["offense_records"].size(), 1)
	assert_gte(state["actors"]["neutral_0"]["policy_next_evaluate_tick"], 6)

func test_already_hostile_officer_can_be_new_victim_without_acquiring_a_trigger() -> void:
	var state := _state(_bundle({"officer": [2, 1]}))
	if state.is_empty(): return
	var result := Step.step(state, [_command(state, "player", "basic_attack", {"target_id": "officer"})])
	assert_true(result["ok"])
	assert_eq(result["state"]["civil_participation"]["offense_records"][0]["victim_actor_id"], "officer")
	assert_false(result["state"]["actors"]["officer"].has("retaliation_started_tick"))
	assert_true(Codec.capture_checkpoint(result["state"])["ok"])

func test_actual_area_contact_records_distinct_collateral_people_only_once() -> void:
	var state := _state(_bundle({"officer": [2, 1], "neutrals": 2, "shape": "adjacent_all"}))
	if state.is_empty(): return
	var head: String = state["actors"]["player"]["deck_state"]["prepared"][0]
	var result := Step.step(state, [_command(state, "player", "play_prepared", {"target_id": "officer", "card_instance_id": head})])
	assert_true(result["ok"])
	state = result["state"]
	assert_eq(state["civil_participation"]["offense_records"].size(), 1, "nearby unhit people are not crimes at startup")
	var collateral := 0
	for _tick in 6:
		result = Step.step(state, [])
		assert_true(result["ok"])
		state = result["state"]
		collateral += _events(result, "civil_offense_recorded").size()
	assert_eq(collateral, 2)
	assert_eq(state["civil_participation"]["offense_records"].size(), 3)
	assert_true(Part.hostile(state, "neutral_0")); assert_true(Part.hostile(state, "neutral_1"))
	for record: Dictionary in state["civil_participation"]["offense_records"]:
		if record["victim_actor_id"] != "officer": assert_eq(record["trigger_kind"], "authorized_hit")

func test_defeating_officer_does_not_require_hitting_waiting_bystanders() -> void:
	var state := _state(_bundle({"officer": [2, 1], "damage": 20000}))
	if state.is_empty(): return
	var head: String = state["actors"]["player"]["deck_state"]["prepared"][0]
	var result := Step.step(state, [_command(state, "player", "play_prepared", {"target_id": "officer", "card_instance_id": head})])
	assert_true(result["ok"])
	state = result["state"]
	for _tick in 4:
		result = Step.step(state, []); assert_true(result["ok"]); state = result["state"]
	assert_eq(state["terminal_result"], "player_win")
	assert_false(state["actors"]["neutral_0"]["is_downed"])
	assert_false(Part.hostile(state, "neutral_0"))

func test_escape_does_not_wait_for_neutral_residents_to_leave() -> void:
	var state := _state(_bundle({"player": [0, 2], "officer": [8, 4]}))
	if state.is_empty(): return
	for _tick in 90:
		var result := Step.step(state, [])
		assert_true(result["ok"])
		state = result["state"]
	assert_eq(state["terminal_result"], "escape")
	assert_false(state["actors"]["neutral_0"]["is_escaped"])

func test_memory_is_actual_six_cardinal_source_and_body_sight_only() -> void:
	for options: Dictionary in [{"neutrals": 0, "officer": [8, 2], "expect_seen": true}, {"neutrals": 0, "officer": [8, 2], "player": [1, 2]}, {"wall": true, "neutrals": 0}, {}, {"neutrals": 0, "officer": [8, 3]}, {"no_memory": true}]:
		var state := _state(_bundle(options))
		if state.is_empty(): return
		var result := Step.step(state, [])
		assert_true(result["ok"])
		var ledger: Dictionary = result["state"]["civil_participation"]
		if options.get("expect_seen", false):
			assert_eq(ledger["last_known_player_cell"], [2, 2]); assert_eq(ledger["last_sighting_tick"], 0)
		else:
			assert_eq(ledger["last_known_player_cell"], []); assert_eq(ledger["last_sighting_tick"], -1)

func test_losing_sight_keeps_last_observation_and_drafts_do_not_create_memory() -> void:
	var bundle := _bundle({"neutrals": 0, "officer": [8, 2]})
	var state := _state(bundle)
	if state.is_empty(): return
	var move := _command(state, "player", "move", {"cell": [2, 3]})
	for index in 23:
		var result := Step.step(state, [move] if index == 0 else [])
		assert_true(result["ok"])
		state = result["state"]
	assert_eq(state["actors"]["player"]["cell_y"], 3)
	assert_eq(state["civil_participation"]["last_known_player_cell"], [2, 2])
	assert_lt(state["civil_participation"]["last_sighting_tick"], state["combat_tick"] - 1)
	var opening: Dictionary = Factory.begin(bundle, SCENE, "rt.battle.participation_draft", 83)
	var paused := Step.step(opening, [])
	assert_true(paused["ok"])
	assert_eq(paused["state"]["combat_tick"], 0)
	assert_eq(paused["state"]["civil_participation"], opening["civil_participation"])

func test_restore_binds_participation_profile_and_observer_plan_to_content() -> void:
	var bundle := _bundle()
	var state := _state(bundle)
	if state.is_empty(): return
	for alteration: String in ["profile", "memory"]:
		var changed: Dictionary = state.duplicate(true)
		if alteration == "profile":
			changed["actors"]["neutral_0"]["civil_participation"] = "hostile"
			changed["actors"]["neutral_0"].erase("retaliation_trigger_actor_id")
			changed["actors"]["neutral_0"].erase("retaliation_started_tick")
		else: changed["civil_participation"]["memory_plan"]["sight_range_cells"] = 5
		var encoded := Codec.capture_checkpoint(changed)
		assert_true(encoded["ok"])
		assert_false(Codec.decode_checkpoint(Codec.encode_checkpoint(encoded["checkpoint"]), bundle)["ok"])

func test_checkpoint_replay_rederives_offenses_memory_and_policy_deterministically() -> void:
	var bundle := _bundle({"officer": [2, 1]})
	var state := _state(bundle)
	if state.is_empty(): return
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured["ok"])
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	for index in 15:
		var commands: Array = [_command(state, "player", "basic_attack", {"target_id": "neutral_0"})] if index == 0 else []
		var result := Step.step(state, commands)
		assert_true(result["ok"])
		assert_eq(Step.step(state, commands), result)
		var appended := Codec.append_step(transcript, state, commands, result)
		assert_true(appended["ok"])
		transcript = appended["transcript"]
		state = result["state"]
	var verified := Replay.verify(Codec.encode_checkpoint(captured["checkpoint"]), bundle, transcript)
	assert_true(verified["ok"], str(verified.get("diagnostic")))
	assert_eq(verified.get("state"), state)


func test_neutral_downing_cannot_supply_the_last_enemy_tick_for_a_false_draw() -> void:
	var state := _state(_bundle({"no_memory": true}))
	if state.is_empty(): return
	# Public reducer fixtures isolate terminal arithmetic, without inventing a
	# player offense against a waiting body or claiming this is a live trace.
	state = BattleReducer.down_actor(state, "officer", 0)["state"]
	state = BattleReducer.down_actor(state, "neutral_0", 1)["state"]
	state = BattleReducer.down_actor(state, "player", 1)["state"]
	var hit := Hit.resolve_tick(state, 1, false)
	assert_true(hit["ok"])
	assert_eq(hit["state"]["terminal_result"], "defeat")
	var objective := Objective.resolve_tick(state, 1, [])
	assert_true(objective["ok"])
	assert_eq(objective["state"]["terminal_result"], "defeat")

func test_player_control_mode_remains_changeable_and_content_restore_stays_valid() -> void:
	var bundle := _bundle()
	var state := _state(bundle)
	if state.is_empty(): return
	var result := Step.step(state, [_command(state, "player", "set_mode", {"mode": "assist"})])
	assert_true(result["ok"])
	assert_eq(result["state"]["actors"]["player"]["control_mode"], "assist")
	var encoded := Codec.capture_checkpoint(result["state"])
	assert_true(encoded["ok"])
	assert_true(Codec.decode_checkpoint(Codec.encode_checkpoint(encoded["checkpoint"]), bundle)["ok"])

func test_old_content_has_no_new_actor_or_ledger_fields_and_keeps_old_hostility() -> void:
	var state: Dictionary = Factory.begin(_base, SCENE, "rt.battle.old_participation_guard", 83)
	assert_false(Part.enabled(state["ruleset"]))
	assert_false(state.has("civil_participation"))
	assert_true(Part.hostile(state, "resident"))
	for actor: Dictionary in state["actors"].values(): assert_false(actor.has("civil_participation"))
	assert_eq(Policy.version_for_state(state), "rt_policy_v3_civilian_retaliation")


func test_rules21_precontact_is_explicit_and_old_serializers_reject_its_field() -> void:
	var current := _rules({"precontact": true})
	assert_eq(Rules.from_dict(current).to_dict(), current)
	for version: int in [19, 20]:
		var prior := _rules()
		prior["schema_version"] = version
		assert_eq(Rules.from_dict(prior).to_dict(), prior)
		assert_false(prior.has("civil_precontact_policy"))
		prior["civil_precontact_policy"] = "none"
		assert_null(Rules.from_dict(prior)); assert_push_error("civil_precontact_policy")
	for alteration: String in ["missing", "unknown", "no_participation"]:
		var invalid := current.duplicate(true)
		match alteration:
			"missing": invalid.erase("civil_precontact_policy")
			"unknown": invalid["civil_precontact_policy"] = "wait_forever"
			"no_participation": invalid["civil_participation_policy"] = "none"
		assert_null(Rules.from_dict(invalid)); assert_push_error("precontact")
	current["civil_precontact_policy"] = "none"
	assert_eq(Rules.from_dict(current).to_dict(), current)


func test_new_precontact_stays_actionable_for_120_ticks_and_actual_movement() -> void:
	var state := _state(_bundle({"precontact": true, "neutral_only": true, "no_memory": true}))
	if state.is_empty(): return
	assert_eq(Policy.version_for_state(state), "rt_policy_v8_civil_precontact")
	var observed := Observe.observe(state, "player")
	assert_eq(observed["schema_version"], 20)
	assert_eq(observed["civil_precontact_policy"], Part.PRECONTACT_POLICY)
	assert_false(observed.has("offense_records"))
	var rng: Dictionary = state["rng_states"].duplicate(true)
	for index: int in 120:
		var commands: Array = [_command(state, "player", "move", {"cell": [1, 2]})] if index == 0 else []
		var result := Step.step(state, commands)
		assert_true(result["ok"])
		state = result["state"]
		assert_eq(state["terminal_result"], "", "ordinary elapsed time does not win an untouched neutral scene")
	assert_eq(state["combat_tick"], 120)
	assert_eq([state["actors"]["player"]["cell_x"], state["actors"]["player"]["cell_y"]], [1, 2])
	assert_eq(state["civil_participation"]["offense_records"], [])
	assert_eq(state["rng_states"], rng)
	for actor: Dictionary in state["actors"].values(): assert_eq(actor["stats"]["hp"], actor["stats"]["hp_max"])
	for version: int in [19, 20]:
		var old_bundle := _bundle({"neutral_only": true, "no_memory": true, "rules_version": version})
		var old_state := _state(old_bundle)
		assert_eq(Observe.observe(old_state, "player")["schema_version"], 18)
		assert_eq(Policy.version_for_state(old_state), "rt_policy_v6_civil_participation")
		assert_eq(Step.step(old_state, [])["state"]["terminal_result"], "player_win", "historical no-contact trace remains unchanged")


func test_new_precontact_accepted_offense_then_actual_downing_wins_with_waiting_bystander() -> void:
	var state := _state(_bundle({"precontact": true, "neutral_only": true, "no_memory": true,
		"officer": [2, 1], "damage": 20000}))
	if state.is_empty(): return
	for _index: int in 12: state = Step.step(state, [])["state"]
	var head: String = state["actors"]["player"]["deck_state"]["prepared"][0]
	var result := Step.step(state, [_command(state, "player", "play_prepared", {"target_id": "officer", "card_instance_id": head})])
	assert_true(result["ok"])
	state = result["state"]
	assert_eq(_events(result, "civil_offense_recorded").size(), 1)
	assert_eq(state["actors"]["officer"]["retaliation_started_tick"], 12)
	assert_false(Part.awaiting_first_offense(state))
	for _index: int in 4:
		result = Step.step(state, [])
		assert_true(result["ok"])
		assert_eq(_events(result, "civil_offense_recorded").size(), 0)
		state = result["state"]
	assert_eq(state["terminal_result"], "player_win")
	assert_true(state["actors"]["officer"]["is_downed"])
	assert_false(Part.hostile(state, "neutral_0"))
	assert_false(state["actors"]["neutral_0"]["is_downed"])
	assert_eq(state["civil_participation"]["offense_records"].size(), 1)


func test_new_precontact_preserves_escape_timeout_defeat_and_initial_hostile_victory() -> void:
	var bundle := _bundle({"precontact": true, "neutral_only": true, "no_memory": true, "player": [0, 2]})
	var state := _state(bundle)
	if state.is_empty(): return
	for index: int in 90:
		var result := Step.step(state, [])
		assert_true(result["ok"])
		state = result["state"]
		assert_eq(state["terminal_result"], "" if index < 89 else "escape")
	assert_eq(state["civil_participation"]["offense_records"], [])
	# Reducer fixtures isolate defeat/timeout/initial-hostile terminal precedence;
	# these are not claims of native attacks or World law history.
	state = _state(bundle)
	state = BattleReducer.down_actor(state, "player", 0)["state"]
	assert_eq(Hit.resolve_tick(state, 0, false)["state"]["terminal_result"], "defeat")
	state = _state(_bundle({"precontact": true, "neutral_only": true, "no_memory": true}))
	state["combat_tick_limit"] = 1
	assert_eq(Step.step(state, [])["state"]["terminal_result"], "timeout")
	state = _state(_bundle({"precontact": true, "no_memory": true}))
	state = BattleReducer.down_actor(state, "officer", 0)["state"]
	assert_eq(Hit.resolve_tick(state, 0, false)["state"]["terminal_result"], "player_win")


func test_new_precontact_checkpoint_replay_binds_loaded_policy_and_preserves_idle_prefix() -> void:
	var bundle := _bundle({"precontact": true, "neutral_only": true, "no_memory": true})
	var state := _state(bundle)
	if state.is_empty(): return
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured["ok"])
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	for _index: int in 120:
		var result := Step.step(state, [])
		assert_true(result["ok"])
		assert_eq(Step.step(state, []), result)
		var recorded := Codec.append_step(transcript, state, [], result)
		assert_true(recorded["ok"])
		transcript = recorded["transcript"]
		state = result["state"]
	var verified := Replay.verify(Codec.encode_checkpoint(captured["checkpoint"]), bundle, transcript)
	assert_true(verified["ok"], str(verified.get("diagnostic")))
	assert_eq(verified.get("state"), state)
	var current := Codec.capture_checkpoint(state)
	assert_true(Codec.decode_checkpoint(Codec.encode_checkpoint(current["checkpoint"]), bundle)["ok"])
	for alteration: String in ["none", "missing"]:
		var forged := state.duplicate(true)
		if alteration == "missing": forged["ruleset"].erase("civil_precontact_policy")
		else: forged["ruleset"]["civil_precontact_policy"] = "none"
		var changed := Codec.capture_checkpoint(forged)
		assert_true(changed["ok"], "a self hash is not loaded-content authorization")
		assert_false(Codec.decode_checkpoint(Codec.encode_checkpoint(changed["checkpoint"]), bundle)["ok"])
	var old_bundle := _bundle({"neutral_only": true, "no_memory": true})
	var old_state := _state(old_bundle)
	old_state["ruleset"]["civil_precontact_policy"] = "none"
	var injected := Codec.capture_checkpoint(old_state)
	assert_true(injected["ok"])
	assert_false(Codec.decode_checkpoint(Codec.encode_checkpoint(injected["checkpoint"]), old_bundle)["ok"])
