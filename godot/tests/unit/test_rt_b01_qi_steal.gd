extends GutTest
## B01 maps status.beiming to deterministic, actor-wide Qi transfer after actual HP loss.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const PROFILE := {"source_status_id": "status.beiming", "qi_steal_bp": 5000}
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const RulesetDef = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const StateHashScript = preload("res://core/state_hash.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")


func test_hit_effect_profile_requires_explicit_ruleset_opt_in() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var scenario_raw: Dictionary = content["scenarios"][SCENARIO_ID].to_dict()
	for unit: Dictionary in scenario_raw["units"]:
		if String(unit["unit_id"]) == "hero":
			unit["hit_effects"] = PROFILE.duplicate(true)
	var source_ruleset: RtRulesetDef = content["rulesets"].values()[0]
	var disabled_raw := source_ruleset.to_dict()
	(disabled_raw["enabled_effect_kinds"] as Array).erase("qi_steal")
	var disabled_ruleset := RulesetDef.from_dict(disabled_raw)
	assert_not_null(disabled_ruleset)
	var rulesets: Dictionary = content["rulesets"].duplicate()
	rulesets[disabled_ruleset.id] = disabled_ruleset
	var rejected := ScenarioDef.from_dict(scenario_raw, rulesets, content["decks"])
	assert_push_error("requires ruleset opt-in for qi_steal")
	assert_null(rejected, "scenario data cannot enable Qi steal without ruleset opt-in")


func test_simultaneous_transfers_use_sorted_projected_hp_and_qi() -> void:
	var forward := _battle_with_profile()
	var reverse := _battle_with_profile()
	assert_true(bool(forward.get("ok", false)), String(forward.get("diagnostic", "")))
	assert_true(bool(reverse.get("ok", false)), String(reverse.get("diagnostic", "")))
	if not bool(forward.get("ok", false)) or not bool(reverse.get("ok", false)):
		return
	var projectiles := [
		_projectile("steal_c", 4, 3, 1, 0),
		_projectile("steal_a", 4, 3, 1, 0),
		_projectile("steal_b", 4, 3, 1, 0),
	]
	var reversed_projectiles: Array = projectiles.duplicate()
	reversed_projectiles.reverse()
	var effect_cursor_before := String(forward["state"]["actors"]["hero"]["effect_rng_cursor"])
	var first := _hit_batch(forward["state"], projectiles)
	var second := _hit_batch(reverse["state"], reversed_projectiles)
	assert_true(bool(first.get("ok", false)), str(first.get("diagnostics", [])))
	assert_true(bool(second.get("ok", false)), str(second.get("diagnostics", [])))
	if not bool(first.get("ok", false)) or not bool(second.get("ok", false)):
		return
	var state: Dictionary = first["state"]
	assert_eq(int(state["actors"]["blade"]["stats"]["hp"]), 57)
	assert_eq(int(state["actors"]["blade"]["stats"]["qi"]), 1,
		"each sorted hit sees the target Qi left by earlier hits")
	assert_eq(int(state["actors"]["hero"]["stats"]["qi"]), 4)
	assert_eq(String(state["actors"]["hero"]["effect_rng_cursor"]), effect_cursor_before,
		"fixed-rate Qi transfer does not consume an effect RNG draw")
	var transfers := _transfer_events(first["events"])
	assert_eq(transfers.size(), 3)
	assert_eq(transfers.map(func(event: Dictionary) -> int: return int(event["qi_transfer"])), [2, 1, 1])
	var transfer_ids: Array = transfers.map(func(event: Dictionary) -> String:
		return String(event["hit_key"]).split("|")[1])
	assert_eq(transfer_ids, ["steal_a", "steal_b", "steal_c"])
	assert_eq(StateHashScript.of(first["state"]), StateHashScript.of(second["state"]),
		"projectile insertion order cannot change the committed hit batch")


func test_actor_wide_profile_applies_to_melee_hits() -> void:
	var setup := _battle_with_profile()
	assert_true(bool(setup.get("ok", false)), String(setup.get("diagnostic", "")))
	if not bool(setup.get("ok", false)):
		return
	var state: Dictionary = setup["state"]
	state["occupancy"].erase("1,3=hero")
	state["occupancy"].append("4,3=hero")
	var hero: Dictionary = state["actors"]["hero"]
	hero["cell_x"] = 4
	hero["cell_y"] = 3
	hero["action_phase"] = "active"
	hero["action_shape"] = "single_adjacent"
	hero["action_target_id"] = "blade"
	hero["action_id"] = "beiming_melee"
	hero["action_range"] = 1
	hero["action_base_damage"] = 5
	hero["action_facing_x"] = 1
	hero["action_facing_y"] = 0
	state["phase"] = "action"
	var result := HitRules.resolve_tick(state, 1)
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	if not bool(result.get("ok", false)):
		return
	assert_eq(int(result["state"]["actors"]["blade"]["stats"]["qi"]), 3)
	assert_eq(int(result["state"]["actors"]["hero"]["stats"]["qi"]), 2)
	var transfers := _transfer_events(result["events"])
	assert_eq(transfers.size(), 1)
	assert_eq(String(transfers[0]["source"]), "melee")
	assert_eq(int(transfers[0]["hp_loss"]), 6)
	assert_eq(int(transfers[0]["qi_transfer"]), 2)


func test_simultaneous_overkill_steals_only_for_projected_hp_loss() -> void:
	var setup := _battle_with_profile()
	assert_true(bool(setup.get("ok", false)), String(setup.get("diagnostic", "")))
	if not bool(setup.get("ok", false)):
		return
	var state: Dictionary = setup["state"]
	state["actors"]["blade"]["stats"]["hp"] = 4
	var result := _hit_batch(state, [
		_projectile("overkill_a", 4, 3, 1, 0),
		_projectile("overkill_b", 4, 3, 1, 0),
	])
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	if not bool(result.get("ok", false)):
		return
	var result_state: Dictionary = result["state"]
	assert_eq(int(result_state["actors"]["blade"]["stats"]["hp"]), 0)
	assert_true(bool(result_state["actors"]["blade"]["is_downed"]))
	assert_eq(int(result_state["actors"]["blade"]["stats"]["qi"]), 3)
	assert_eq(int(result_state["actors"]["hero"]["stats"]["qi"]), 2)
	var transfers := _transfer_events(result["events"])
	assert_eq(transfers.map(func(event: Dictionary) -> int: return int(event["hp_loss"])), [4, 0])
	assert_eq(transfers.map(func(event: Dictionary) -> int: return int(event["qi_transfer"])), [2, 0])


func test_attacker_capacity_caps_gain_but_not_defender_loss() -> void:
	var setup := _battle_with_profile()
	assert_true(bool(setup.get("ok", false)), String(setup.get("diagnostic", "")))
	if not bool(setup.get("ok", false)):
		return
	var state: Dictionary = setup["state"]
	state["actors"]["hero"]["stats"]["qi"] = 10
	var result := _hit_batch(state, [_projectile("cap_case", 4, 3, 1, 0)])
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	if not bool(result.get("ok", false)):
		return
	var result_state: Dictionary = result["state"]
	assert_eq(int(result_state["actors"]["blade"]["stats"]["qi"]), 3,
		"the defender loses the full two-point source transfer")
	assert_eq(int(result_state["actors"]["hero"]["stats"]["qi"]), 10,
		"the attacker gain stops at its Qi maximum")
	var transfers := _transfer_events(result["events"])
	assert_eq(transfers.size(), 1)
	assert_eq(int(transfers[0]["qi_transfer"]), 2)
	assert_eq(int(transfers[0]["qi_gained"]), 0)


func test_transfer_uses_hp_lost_after_shield_and_zero_target_qi() -> void:
	var shielded := _battle_with_profile()
	assert_true(bool(shielded.get("ok", false)), String(shielded.get("diagnostic", "")))
	if not bool(shielded.get("ok", false)):
		return
	var shielded_state: Dictionary = shielded["state"]
	shielded_state["actors"]["blade"]["shield"] = 20
	var shielded_result := _hit_batch(shielded_state, [_projectile("shielded", 4, 3, 1, 0)])
	assert_true(bool(shielded_result.get("ok", false)), str(shielded_result.get("diagnostics", [])))
	if bool(shielded_result.get("ok", false)):
		var shielded_after: Dictionary = shielded_result["state"]
		assert_eq(int(shielded_after["actors"]["blade"]["stats"]["hp"]), 75)
		assert_eq(int(shielded_after["actors"]["blade"]["stats"]["qi"]), 5)
		assert_eq(int(_transfer_events(shielded_result["events"])[0]["hp_loss"]), 0)
		assert_eq(int(_transfer_events(shielded_result["events"])[0]["qi_transfer"]), 0)

	var empty_qi := _battle_with_profile()
	assert_true(bool(empty_qi.get("ok", false)), String(empty_qi.get("diagnostic", "")))
	if not bool(empty_qi.get("ok", false)):
		return
	var empty_qi_state: Dictionary = empty_qi["state"]
	empty_qi_state["actors"]["blade"]["stats"]["qi"] = 0
	var empty_result := _hit_batch(empty_qi_state, [_projectile("empty_qi", 4, 3, 1, 0)])
	assert_true(bool(empty_result.get("ok", false)), str(empty_result.get("diagnostics", [])))
	if bool(empty_result.get("ok", false)):
		var empty_after: Dictionary = empty_result["state"]
		assert_eq(int(empty_after["actors"]["blade"]["stats"]["qi"]), 0)
		assert_eq(int(empty_after["actors"]["hero"]["stats"]["qi"]), 0)
		assert_eq(int(_transfer_events(empty_result["events"])[0]["qi_transfer"]), 0)


func test_profile_is_canonical_and_survives_checkpoint_restore() -> void:
	var setup := _battle_with_profile()
	assert_true(bool(setup.get("ok", false)), String(setup.get("diagnostic", "")))
	if not bool(setup.get("ok", false)):
		return
	var state: Dictionary = setup["state"]
	assert_eq(state["actors"]["hero"]["hit_effects"], PROFILE)
	var captured := SnapshotCodec.capture_checkpoint(state)
	assert_true(bool(captured.get("ok", false)), String(captured.get("diagnostic", "")))
	if not bool(captured.get("ok", false)):
		return
	var restored := SnapshotCodec.restore_checkpoint(captured["checkpoint"], setup["content"])
	assert_true(bool(restored.get("ok", false)), String(restored.get("diagnostic", "")))
	if bool(restored.get("ok", false)):
		assert_eq(restored["state"]["actors"]["hero"]["hit_effects"], PROFILE)
		assert_eq(StateHashScript.of(restored["state"]), StateHashScript.of(state))


func _battle_with_profile() -> Dictionary:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	if content == null:
		return {"ok": false, "diagnostic": "could not load group-decision RT content"}
	var original_hash := String(content["content_hash"])
	var ruleset_id := String(content["rulesets"].keys()[0])
	var ruleset_raw: Dictionary = content["rulesets"][ruleset_id].to_dict()
	(ruleset_raw["enabled_effect_kinds"] as Array).append("qi_steal")
	var ruleset := RulesetDef.from_dict(ruleset_raw)
	if ruleset == null:
		return {"ok": false, "diagnostic": "could not enable Qi steal in test ruleset"}
	content["rulesets"][ruleset.id] = ruleset
	var scenario_raw: Dictionary = content["scenarios"][SCENARIO_ID].to_dict()
	for unit: Dictionary in scenario_raw["units"]:
		if String(unit["unit_id"]) == "hero":
			unit["hit_effects"] = PROFILE.duplicate(true)
	var scenario := ScenarioDef.from_dict(scenario_raw, content["rulesets"], content["decks"])
	if scenario == null:
		return {"ok": false, "diagnostic": "could not parse source-backed Qi steal profile"}
	content["scenarios"][SCENARIO_ID] = scenario
	content["content_hash"] = StateHashScript.of({"source_content_hash": original_hash,
		"ruleset": ruleset.to_dict(), "scenario": scenario.to_dict()})
	var state_value: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.b01_qi_steal_test", 11)
	if typeof(state_value) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "could not build RT state with Qi steal profile"}
	var state: Dictionary = state_value
	state["actors"]["hero"]["stats"]["qi"] = 0
	return {"ok": true, "state": state, "content": content}


func _hit_batch(state: Dictionary, projectiles: Array) -> Dictionary:
	state["phase"] = "action"
	state["projectiles"] = projectiles
	return HitRules.resolve_tick(state, 1, false)


func _projectile(projectile_id: String, x: int, y: int, dx: int, dy: int) -> String:
	return "|".join([projectile_id, "hero", "player", str(x), str(y), str(dx), str(dy),
		"1", "1", "5", "1", "0", "0", "none", "0", "10000"])


func _transfer_events(events: Array) -> Array[Dictionary]:
	var result: Array[Dictionary] = []
	for event: Dictionary in events:
		if event.has("qi_transfer"):
			result.append(event)
	return result
