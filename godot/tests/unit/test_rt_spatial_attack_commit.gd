extends GutTest
## Detached schema/public-observation/reducer regression for the real 2x2
## chase/kite cause. Placement and empty-head fixtures are explicit unit inputs;
## the separate ledger Source/Tx suite owns the unchanged 10000-step full run.

const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Rules = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Observe = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const Policy = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const Spatial = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")
const DIR := "res://labs/combat_rt_lab/data/rt_escort_ledger_source_v1"
const RULE_ID := "rt.ruleset.escort_ledger_source_v1"
const SCENARIO_ID := "rt.scenario.escort_ledger_source_v1"
var _base: Dictionary = {}


func before_all() -> void:
	var loaded: Variant = Loader.load_directory(DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if loaded is Dictionary: _base = loaded


func _raw_rules() -> Dictionary:
	return _base["rulesets"][RULE_ID].to_dict().duplicate(true)


func _bundle(opted: bool = true, player: Array = [18, 5], crossbow: Array = [19, 5]) -> Dictionary:
	if _base.is_empty(): return {}
	var content := _base.duplicate()
	var rules := _raw_rules()
	if not opted:
		rules["schema_version"] = 15
		for key: String in ["civilian_retaliation_policy", "npc_action_policy", "civil_response_policy", "civil_participation_policy"]: rules.erase(key)
	var parsed_rules := Rules.from_dict(rules)
	assert_not_null(parsed_rules)
	if parsed_rules == null: return {}
	content["rulesets"] = {RULE_ID: parsed_rules}
	var raw: Dictionary = content["scenarios"][SCENARIO_ID].to_dict()
	for unit: Dictionary in raw["units"]:
		if unit["unit_id"] == "player": unit["cell"] = player.duplicate()
		elif unit["unit_id"] == "crossbow": unit["cell"] = crossbow.duplicate()
	var parsed := Scenario.from_dict(raw, content["rulesets"], content["decks"])
	assert_not_null(parsed)
	if parsed == null: return {}
	content["scenarios"] = {SCENARIO_ID: parsed}
	var definitions := {}
	for kind: String in ["rulesets", "skills", "decks", "scenarios"]:
		definitions[kind] = {}
		for id: String in content[kind]: definitions[kind][id] = content[kind][id].to_dict()
	content["content_hash"] = StateHash.of(definitions)
	return content


func _state(content: Dictionary) -> Dictionary:
	if content.is_empty(): return {}
	var value: Variant = Factory.begin(content, SCENARIO_ID, "rt.battle.spatial_commit_test", 91)
	assert_typeof(value, TYPE_DICTIONARY)
	if not value is Dictionary: return {}
	var state: Dictionary = value
	var commands: Array[Dictionary] = []
	for id: String in state["draft_pending_actors"]:
		var offers: Array = state["actors"][id]["deck_state"]["candidates"]
		commands.append(_command(state, id, "draft_commit", {"card_instance_ids": offers.slice(0, mini(3, offers.size()))}))
	var result := Step.step(state, commands)
	assert_true(result.get("ok", false), str(result.get("diagnostics")))
	return result.get("state", {})


func _command(state: Dictionary, id: String, kind: String, payload: Dictionary) -> Dictionary:
	var seq: int = int(state["actors"][id]["last_command_seq"]) + 1
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"], "seq": seq,
		"request_id": "spatial_commit_%s_%d" % [id, seq], "actor_id": id, "source": "manual", "kind": kind, "payload": payload}


func _choice(state: Dictionary) -> Dictionary:
	return Policy._choose_action(Observe.observe(state, "crossbow"), "crossbow", "npc")


func test_schema20_is_explicit_closed_and_requires_actual_spatial_midpoint_source() -> void:
	if _base.is_empty(): return
	var raw := _raw_rules()
	assert_eq(Rules.from_dict(raw).to_dict(), raw)
	for key: String in ["npc_action_policy", "civilian_retaliation_policy", "civil_response_policy", "civil_participation_policy"]:
		var missing := raw.duplicate(true)
		missing.erase(key)
		assert_null(Rules.from_dict(missing))
		assert_push_error(key)
	var wrong := raw.duplicate(true)
	wrong["schema_version"] = 19
	assert_null(Rules.from_dict(wrong))
	assert_push_error("npc_action_policy")
	for field: String in ["lightness_policy", "movement_commit_policy"]:
		wrong = raw.duplicate(true)
		wrong[field] = "none" if field == "lightness_policy" else "end_step"
		assert_null(Rules.from_dict(wrong))
		assert_push_error("requires authored spatial")


func test_legal_close_shot_commits_before_spacing_only_under_new_policy() -> void:
	var state := _state(_bundle())
	if state.is_empty(): return
	var before := StateHash.of(state)
	assert_true(Spatial.actor_clear_shot(state, "crossbow", "player", 4))
	assert_eq(state["actors"]["crossbow"]["npc_role_profile"]["min_range"], 2)
	var choice := _choice(state)
	assert_eq(choice.get("kind"), "play_prepared")
	assert_eq(choice.get("card_instance_id"), state["actors"]["crossbow"]["deck_state"]["prepared"][0])
	assert_eq(StateHash.of(state), before)
	var old := _state(_bundle(false))
	assert_eq(_choice(old).get("kind"), "move", "historical post still retreats from close contact")
	assert_eq(Policy.version_for_state(old), "rt_policy_v2_self_shield")
	assert_false(Observe.observe(old, "crossbow").has("npc_action_policy"))


func test_empty_head_uses_real_contact_defense_without_free_window() -> void:
	var state := _state(_bundle())
	if state.is_empty(): return
	var observed := Observe.observe(state, "crossbow")
	var before := observed.duplicate(true)
	# Explicit observation-only queue fixture; no canonical card is discarded.
	observed["self_cards"]["prepared"] = []
	var choice := Policy._choose_action(observed, "crossbow", "npc")
	assert_eq(choice, {"kind": "basic_attack", "target_id": "player"})
	assert_eq(state["actors"]["crossbow"]["deck_state"]["prepared"], before["self_cards"]["prepared"])
	assert_eq(state["actors"]["crossbow"]["stats"]["qi"], 25)
	assert_eq(state["actors"]["crossbow"]["action_phase"], "idle")


func test_actual_diagonal_committed_walk_can_close_then_both_real_actions_start() -> void:
	var content := _bundle(true, [18, 4], [19, 5])
	var state := _state(content)
	if state.is_empty(): return
	var opening := Codec.capture_checkpoint(state)
	assert_true(opening.get("ok", false))
	if not opening.get("ok", false): return
	var payload := Codec.encode_checkpoint(opening["checkpoint"])
	var trace: Dictionary = Codec.begin(state)["transcript"]
	var started_npc := false
	var started_player := false
	var paid_npc_qi := false
	var sent_basic := false
	# Policies observe the pre-command snapshot. This stationary diagonal
	# proposal is legitimately already queued when the manual move commits.
	var opening_choice := _choice(state)
	var movement_request_tick: int = state["combat_tick"]
	assert_eq(opening_choice.get("kind"), "move")
	for index in 80:
		var commands: Array[Dictionary] = []
		if index == 0:
			commands.append(_command(state, "player", "move", {"cell": [18, 5]}))
		elif not sent_basic and not state["actors"]["player"]["is_moving"] \
				and state["actors"]["player"]["action_phase"] == "idle" \
				and Spatial.actor_melee_contact(state, "player", "crossbow", 1):
			commands.append(_command(state, "player", "basic_attack", {"target_id": "crossbow"}))
			sent_basic = true
		var stepped := Step.step(state, commands)
		assert_true(stepped.get("ok", false), str(stepped.get("diagnostics")))
		if not stepped.get("ok", false): return
		var recorded := Codec.append_step(trace, state, commands, stepped)
		assert_true(recorded.get("ok", false))
		if not recorded.get("ok", false): return
		trace = recorded["transcript"]
		state = stepped["state"]
		if index == 0:
			assert_true(state["actors"]["player"]["is_moving"])
			assert_eq(_choice(state), {}, "actual committed movement now holds a new spatial decision")
			var pending: Dictionary = state["actors"]["crossbow"]
			assert_eq(pending["policy_pending_kind"], opening_choice["kind"], "do not retroactively cancel the prior decision")
			assert_eq(pending["policy_pending_cell_x"], opening_choice["x"])
			assert_eq(pending["policy_pending_cell_y"], opening_choice["y"])
			assert_eq(pending["policy_pending_delivery_tick"], movement_request_tick + Policy.REACTION_TICKS)
		for event: Dictionary in stepped["events"]:
			if event.get("kind") == "action_started":
				if event.get("actor_id") == "crossbow":
					started_npc = true
					paid_npc_qi = paid_npc_qi or state["actors"]["crossbow"]["stats"]["qi"] < 25
				elif event.get("actor_id") == "player": started_player = true
	assert_true(started_npc, "ranged opponent commits a real action instead of endless corner trades")
	assert_true(started_player, "ordinary manual movement can close and authorize the usual attack")
	assert_true(paid_npc_qi, "accepted card commits the unchanged real Qi cost")
	var verified := Replay.verify(payload, content, trace)
	assert_true(verified.get("ok", false), str(verified.get("diagnostic")))
	if verified.get("ok", false): assert_eq(verified["final_state_hash"], StateHash.of(state))


func test_new_observation_policy_and_checkpoint_pins_are_bound_without_hidden_inputs() -> void:
	var content := _bundle()
	var state := _state(content)
	if state.is_empty(): return
	var observed := Observe.observe(state, "crossbow")
	assert_eq(observed["schema_version"], 19)
	assert_eq(observed["npc_action_policy"], "spatial_commit_v1")
	assert_eq(Policy.version_for_state(state), "rt_policy_v7_spatial_commit")
	for actor: Dictionary in observed["actors"]:
		for key: String in ["deck_state", "deck_rng_cursor", "policy_pending_kind", "intent_x", "intent_y"]: assert_false(actor.has(key))
	var capture := Codec.capture_checkpoint(state)
	assert_true(capture.get("ok", false))
	if not capture.get("ok", false): return
	assert_eq(capture["checkpoint"]["pins"]["policy_version"], "rt_policy_v7_spatial_commit")
	assert_true(Codec.restore_checkpoint(capture["checkpoint"], content).get("ok", false))
	var stale: Dictionary = capture["checkpoint"].duplicate(true)
	stale["pins"]["policy_version"] = "rt_policy_v2_self_shield"
	assert_false(Codec.restore_checkpoint(stale, content).get("ok", false))


func test_existing_role_content_keeps_old_serialization_checkpoint_and_replay_choices() -> void:
	var old: Variant = Loader.load_directory("res://labs/combat_rt_lab/data/experiments/escort_roles_v1")
	assert_typeof(old, TYPE_DICTIONARY)
	if not old is Dictionary: return
	var state: Dictionary = Factory.begin(old, "rt.scenario.escort_roles_trial_v1", "rt.battle.old_spatial_roles", 91)
	var raw: Dictionary = state["ruleset"].duplicate(true)
	assert_false(raw.has("npc_action_policy"))
	assert_eq(Rules.from_dict(raw).to_dict(), raw)
	assert_eq(Policy.version_for_state(state), "rt_policy_v1")
	assert_false(Observe.observe(state, "gallery_archer").has("npc_action_policy"))
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured.get("ok", false))
	if not captured.get("ok", false): return
	assert_eq(captured["checkpoint"]["pins"]["policy_version"], "rt_policy_v1")
	assert_true(Codec.restore_checkpoint(captured["checkpoint"], old).get("ok", false))
