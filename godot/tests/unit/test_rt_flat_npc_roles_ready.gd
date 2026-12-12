extends GutTest
## Detached synthetic content: actual policy, reducer costs, walls and replay.
## No Town admission, ordinary-input or human/controller evidence is implied.

const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Rules = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Skill = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Observe = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const Policy = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const BASE_DIR := "res://labs/combat_rt_lab/data/local_civilian_v1"
const RULE_ID := "rt.ruleset.local_civilian_v1"
const SCENARIO_ID := "rt.scenario.local_civilian_v1"
const SKILL_ID := "rt.skill.flat_roles_fixture"
const DECK_ID := "rt.deck.flat_roles_fixture"
var _base: Dictionary = {}


func before_all() -> void:
	var loaded: Variant = Loader.load_directory(BASE_DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if loaded is Dictionary: _base = loaded


func test_schema17_requires_closed_policy_and_old_serialization_is_unchanged() -> void:
	var raw := _rules_raw()
	var parsed := Rules.from_dict(raw)
	assert_not_null(parsed)
	if parsed == null: return
	assert_eq(parsed.to_dict(), raw)
	raw.erase("npc_action_policy")
	assert_null(Rules.from_dict(raw))
	assert_push_error("npc_action_policy")
	raw = _rules_raw()
	raw["npc_action_policy"] = "omniscient"
	assert_null(Rules.from_dict(raw))
	assert_push_error("npc_action_policy")
	var old: RtRulesetDef = _base["rulesets"][RULE_ID]
	var old_bytes := var_to_bytes(old.to_dict())
	assert_eq(old.schema_version, 16)
	assert_false(old.to_dict().has("npc_action_policy"))
	assert_eq(var_to_bytes(Rules.from_dict(old.to_dict()).to_dict()), old_bytes)
	raw = old.to_dict()
	raw["npc_action_policy"] = "none"
	assert_null(Rules.from_dict(raw))
	assert_push_error("npc_action_policy")


func test_h0_roles_require_opt_in_and_unique_open_connected_region() -> void:
	var bundle := _bundle()
	assert_false(bundle.is_empty())
	if bundle.is_empty(): return
	assert_false(bundle["scenarios"][SCENARIO_ID].to_dict().has("elevation"))
	var none_rules := Rules.from_dict(_rules_raw("none"))
	assert_null(Scenario.from_dict(_scenario_raw(), {RULE_ID: none_rules}, bundle["decks"]))
	assert_push_error("requires authored elevation")
	for kind: String in ["duplicate", "blocked", "disconnected", "home", "spawn"]:
		var raw := _scenario_raw()
		var profile: Dictionary = raw["units"][1]["npc_role_profile"]
		match kind:
			# Stay below the region-size cap so each case reaches its own guard.
			"duplicate": profile["allowed_cells"] = [[3, 2], [3, 2]]
			"blocked":
				raw["terrain"][0] = "#......"
				profile["allowed_cells"] = [[3, 2], [0, 0]]
			"disconnected": profile["allowed_cells"] = [[3, 2], [6, 4]]
			"home": profile["home_cell"] = [0, 0]; profile["allowed_cells"] = [[3, 2]]
			"spawn": profile["allowed_cells"] = [[0, 0]]; profile["home_cell"] = [0, 0]
		assert_null(Scenario.from_dict(raw, bundle["rulesets"], bundle["decks"]), kind)
		assert_push_error("cardinal-connected" if kind == "disconnected" else (
			"unique passable" if kind in ["blocked", "duplicate"] else "contain home and spawn"))


func test_old_local_v1_policy_observation_and_checkpoint_remain_compatible() -> void:
	var old: Dictionary = Factory.begin(_base, SCENARIO_ID, "rt.battle.flat_legacy", 83)
	assert_false(old.is_empty())
	if old.is_empty(): return
	assert_eq(Policy.version_for_state(old), "rt_policy_v3_civilian_retaliation")
	assert_false(old["ruleset"].has("npc_action_policy"))
	assert_false(Observe.observe(old, "resident").has("npc_action_policy"))
	assert_false(old["actors"]["resident"].has("npc_role_profile"))
	var captured := Codec.capture_checkpoint(old)
	assert_true(captured.get("ok", false))
	if captured.get("ok", false): assert_true(Codec.restore_checkpoint(captured["checkpoint"], _base).get("ok", false))
	assert_eq(Policy.version_for_state({"ruleset": _rules_raw("none")}), "rt_policy_v1")


func test_observation16_copies_own_readiness_and_hides_enemy_rng_and_intent() -> void:
	var state := _state(_bundle())
	if state.is_empty(): return
	var observed := Observe.observe(state, "resident")
	assert_eq(observed["schema_version"], 16)
	assert_eq(observed["npc_action_policy"], "flat_roles_ready_v1")
	assert_eq(observed["self_cards"]["skill_cooldown_windows"], [])
	for actor: Dictionary in observed["actors"]:
		for field: String in ["npc_role_profile", "deck_state", "deck_rng_cursor", "effect_rng_cursor", "policy_pending_kind"]:
			assert_false(actor.has(field))
	state["actors"]["player"]["deck_state"]["draw"].reverse()
	state["actors"]["player"]["effect_rng_cursor"] = str(int(state["actors"]["player"]["effect_rng_cursor"]) + 9)
	state["actors"]["player"]["has_move_intent"] = true
	state["actors"]["player"]["intent_x"] = 6
	assert_eq(Observe.observe(state, "resident"), observed)
	observed["self_npc_role_profile"]["allowed_cells"].clear()
	assert_false(state["actors"]["resident"]["npc_role_profile"]["allowed_cells"].is_empty())


func test_live_ranged_policy_waits_six_ticks_then_releases_and_pays_qi() -> void:
	var state := _state(_bundle())
	if state.is_empty(): return
	assert_eq(_choice(state).get("kind", ""), "play_prepared")
	var initial_tick: int = state["combat_tick"]
	var started := false
	var spawned := false
	for _index in 35:
		var result := Step.step(state, [])
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		state = result["state"]
		for event: Dictionary in result["events"]:
			if event.get("kind", "") == "action_started" and event.get("actor_id", "") == "resident":
				started = true
				assert_gte(int(event["start_tick"]) - initial_tick, 6)
				assert_eq(state["actors"]["resident"]["stats"]["qi"], 18)
			if event.get("kind", "") == "projectile_spawned" and event.get("actor_id", "") == "resident": spawned = true
	assert_true(started)
	assert_true(spawned, "a real nonzero-cost card is released")


func test_policy_avoids_blocked_lane_and_actual_released_projectile_hits_wall() -> void:
	var state := _state(_bundle({"terrain": [".......", ".......", "..#....", ".......", "......."], "region": [[3, 2]]}))
	if state.is_empty(): return
	assert_eq(_choice(state), {})
	var hp: int = state["actors"]["player"]["stats"]["hp"]
	var head: String = state["actors"]["resident"]["deck_state"]["prepared"][0]
	var commands: Array = [_command(state, "resident", "play_prepared", {"card_instance_id": head, "target_id": "player"}, "npc")]
	var blocked := false
	var spawned := false
	for _index in 35:
		var result := Step.step(state, commands)
		commands = []
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		state = result["state"]
		for event: Dictionary in result["events"]:
			spawned = spawned or event.get("kind", "") == "projectile_spawned"
			blocked = blocked or (event.get("kind", "") == "projectile_expired" and event.get("reason", "") == "blocked_or_out_of_bounds")
	assert_true(spawned)
	assert_true(blocked)
	assert_eq(state["actors"]["player"]["stats"]["hp"], hp)
	assert_eq(state["actors"]["resident"]["stats"]["qi"], 18, "the blocked shot still pays its cost")


func test_empty_queue_ranged_retreat_obeys_real_wall_and_region() -> void:
	var state := _state(_bundle({"player": [2, 2], "terrain": [".......", ".......", "....#..", ".......", "......."],
		"region": [[3, 2], [3, 1], [3, 0]]}))
	if state.is_empty(): return
	# Empty queue fixture isolates legal positioning; every instance is conserved.
	var actor: Dictionary = state["actors"]["resident"]
	actor["deck_state"]["discard"].append_array(actor["deck_state"]["prepared"])
	actor["deck_state"]["prepared"] = []
	var before := StateHash.of(state)
	assert_eq(_choice(state), {"kind": "move", "x": 3, "y": 1, "target_id": "player"})
	assert_eq(StateHash.of(state), before)
	for _index in 65:
		var result := Step.step(state, [])
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		state = result["state"]
		actor = state["actors"]["resident"]
		assert_true(actor["npc_role_profile"]["allowed_cells"].has([actor["cell_x"], actor["cell_y"]]))
		if actor["is_moving"]:
			assert_true(Grid.is_walkable(state["board"], [actor["move_to_x"], actor["move_to_y"]]))
			assert_true(actor["npc_role_profile"]["allowed_cells"].has([actor["move_to_x"], actor["move_to_y"]]))
	assert_gte(absi(int(actor["cell_x"]) - 2) + absi(int(actor["cell_y"]) - 2), 2)
	assert_eq(actor["stats"]["qi"], 20)


func test_real_basic_window_clears_cooling_head_before_next_paid_card() -> void:
	var state := _state(_bundle({"player": [2, 2], "role": "gatekeeper_v1", "shape": "single_adjacent"}))
	if state.is_empty(): return
	var starts: Array[String] = []
	for _index in 110:
		var result := Step.step(state, [])
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		for diagnostic: String in result["diagnostics"]: assert_false(diagnostic.contains("cooling down"), diagnostic)
		state = result["state"]
		for event: Dictionary in result["events"]:
			if event.get("kind", "") == "action_started" and event.get("actor_id", "") == "resident":
				starts.append("basic" if String(state["actors"]["resident"]["action_card_instance_id"]).is_empty() else "card")
		if starts.size() >= 3: break
	assert_eq(starts, ["card", "basic", "card"])
	assert_eq(state["actors"]["resident"]["stats"]["qi"], 16)


func test_unaffordable_head_falls_back_without_spending_or_mutating_choice() -> void:
	var state := _state(_bundle({"player": [2, 2], "role": "gatekeeper_v1"}))
	if state.is_empty(): return
	state["actors"]["resident"]["stats"]["qi"] = 1
	var before := StateHash.of(state)
	assert_eq(_choice(state), {"kind": "basic_attack", "target_id": "player"})
	assert_eq(StateHash.of(state), before)


func test_loaded_checkpoint_pins_new_policy_and_role_without_new_envelope() -> void:
	var bundle := _bundle()
	var state := _state(bundle)
	if state.is_empty(): return
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured.get("ok", false))
	if not captured.get("ok", false): return
	assert_true(Codec.restore_checkpoint(captured["checkpoint"], bundle).get("ok", false))
	for field: String in ["policy", "region", "erase"]:
		var forged: Dictionary = captured["checkpoint"].duplicate(true)
		match field:
			"policy": forged["state"]["ruleset"]["npc_action_policy"] = "none"
			"region": forged["state"]["actors"]["resident"]["npc_role_profile"]["allowed_cells"].pop_back()
			"erase": forged["state"]["actors"]["resident"].erase("npc_role_profile")
		forged["state_hash"] = StateHash.of(forged["state"])
		assert_false(Codec.restore_checkpoint(forged, bundle).get("ok", true), field)


func test_live_role_trace_recomputes_exact_final_hash() -> void:
	var bundle := _bundle({"player": [2, 2], "role": "gatekeeper_v1", "shape": "single_adjacent"})
	var state := _state(bundle)
	if state.is_empty(): return
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured.get("ok", false))
	if not captured.get("ok", false): return
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	assert_eq(transcript["pins"]["policy_version"], "rt_policy_v4_flat_roles_ready")
	for _index in 100:
		var result := Step.step(state, [])
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return
		var appended := Codec.append_step(transcript, state, [], result)
		assert_true(appended.get("ok", false))
		if not appended.get("ok", false): return
		transcript = appended["transcript"]
		state = result["state"]
	var verified := Replay.verify(payload, bundle, transcript)
	assert_true(verified.get("ok", false), str(verified.get("diagnostic", "")))
	if verified.get("ok", false): assert_eq(verified["final_state_hash"], StateHash.of(state))


func _rules_raw(policy := "flat_roles_ready_v1") -> Dictionary:
	var raw: Dictionary = _base["rulesets"][RULE_ID].to_dict()
	raw.merge({"schema_version": 17, "npc_action_policy": policy, "civilian_retaliation_policy": "none",
		"support_policy": "none", "passive_reaction_policy": "single_v1", "hit_chance_policy": "none",
		"action_speed_policy": "none", "action_speed_reference": 0}, true)
	return raw


func _scenario_raw(options: Dictionary = {}) -> Dictionary:
	var raw: Dictionary = _base["scenarios"][SCENARIO_ID].to_dict()
	var rows: Array = options.get("terrain", [".......", ".......", ".......", ".......", "......."])
	raw.merge({"width": 7, "height": 5, "terrain": rows.duplicate(), "reinforcements": []}, true)
	for index in 2:
		var unit: Dictionary = raw["units"][index]
		unit.erase("retaliation_trigger_actor_id")
		unit.erase("passive_reactions")
		unit["deck_id"] = DECK_ID
		unit["qi_regen_per_legacy_turn"] = 0
		unit["cell"] = options.get("player", [0, 2]).duplicate() if index == 0 else [3, 2]
		unit["stats"] = {"hp": 200, "hp_max": 200, "qi": 20, "qi_max": 20,
			"poise": 100, "poise_max": 100, "attack": 0, "defense": 0, "speed": 14, "evasion": 0}
	var region: Array = []
	for y in 5:
		for x in 7:
			if String(rows[y]).substr(x, 1) != "#": region.append([x, y])
	var role: String = options.get("role", "ranged_post_v1")
	raw["units"][1]["npc_role_profile"] = {"policy": role, "allowed_cells": options.get("region", region).duplicate(true),
		"home_cell": [3, 2], "min_range": 1 if role == "gatekeeper_v1" else 2,
		"preferred_range": 1 if role == "gatekeeper_v1" else 3}
	return raw


func _bundle(options: Dictionary = {}) -> Dictionary:
	if _base.is_empty(): return {}
	var rules := Rules.from_dict(_rules_raw())
	var skill_raw: Dictionary = _base["skills"]["rt.skill.local_civilian_liuye_feidao"].to_dict()
	skill_raw.merge({"id": SKILL_ID, "display_name": "Synthetic role attack", "qi_cost": 2,
		"cooldown_action_windows": 2, "startup_ticks": 2, "active_ticks": 1, "recovery_ticks": 2,
		"damage": 2, "poise_damage": 1, "range_cells": 4, "projectile_ticks_per_cell": 5}, true)
	if options.get("shape", "") == "single_adjacent":
		skill_raw["shape"] = "single_adjacent"
		skill_raw["range_cells"] = 1
		skill_raw.erase("projectile_ticks_per_cell")
	var skill := Skill.from_dict(skill_raw, rules)
	assert_not_null(skill)
	if skill == null: return {}
	var rulesets := {RULE_ID: rules}
	var skills := {SKILL_ID: skill}
	# Untagged cards prove the opt-in executes NPC heads without selector tags.
	var deck := Deck.from_dict({"schema_version": 3, "id": DECK_ID, "ruleset_id": RULE_ID,
		"cards": [{"instance_id": "role_1", "skill_id": SKILL_ID}, {"instance_id": "role_2", "skill_id": SKILL_ID}]}, rulesets, skills)
	assert_not_null(deck)
	if deck == null: return {}
	var decks := {DECK_ID: deck}
	var scenario := Scenario.from_dict(_scenario_raw(options), rulesets, decks)
	assert_not_null(scenario)
	if scenario == null: return {}
	return {"rulesets": rulesets, "skills": skills, "decks": decks, "scenarios": {SCENARIO_ID: scenario},
		"content_hash": StateHash.of({"rules": rules.to_dict(), "skill": skill.to_dict(), "deck": deck.to_dict(), "scenario": scenario.to_dict()})}


func _state(bundle: Dictionary) -> Dictionary:
	if bundle.is_empty(): return {}
	var state: Dictionary = Factory.begin(bundle, SCENARIO_ID, "rt.battle.flat_role_fixture", 83)
	var commands: Array = []
	for actor_id: String in state["draft_pending_actors"]:
		commands.append(_command(state, actor_id, "draft_commit", {
			"card_instance_ids": state["actors"][actor_id]["deck_state"]["candidates"].duplicate()}))
	var result := Step.step(state, commands)
	assert_true(result.get("ok", false), str(result.get("diagnostics")))
	return result["state"] if result.get("ok", false) else {}


func _choice(state: Dictionary) -> Dictionary:
	return Policy._choose_action(Observe.observe(state, "resident"), "resident", "npc")


func _command(state: Dictionary, actor: String, kind: String, payload: Dictionary, source := "manual") -> Dictionary:
	var seq: int = int(state["actors"][actor]["last_command_seq"]) + 1
	return {"schema_version": 2, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "flat_%s_%d" % [actor, seq], "actor_id": actor,
		"source": source, "kind": kind, "payload": payload}
