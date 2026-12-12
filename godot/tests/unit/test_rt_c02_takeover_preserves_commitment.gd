extends GutTest
## AC-39: switching control source preserves a committed action and card.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")


func test_takeover_preserves_arrow_cost_card_rng_and_recovery() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state_value: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.c02_takeover_commitment", 46)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = state_value
	_relocate_actor(state, "hero", [1, 0])
	_relocate_actor(state, "archer", [6, 0])
	var hero: Dictionary = state["actors"]["hero"]
	var companion: Dictionary = state["actors"]["companion"]
	assert_eq(String(companion["control_mode"]), "assist",
		"the factory gives the companion its own assist policy")
	var deck: Dictionary = hero["deck_state"]
	var arrow_instance := ""
	for instance_value in deck["skill_by_instance"]:
		var instance_id := String(instance_value)
		if String(deck["skill_by_instance"][instance_value]) == "rt.skill.causeway_heart_arrow":
			arrow_instance = instance_id
			break
	assert_false(arrow_instance.is_empty(), "use a real heart-arrow instance from the hero deck")
	if arrow_instance.is_empty():
		return
	# Keep the actual factory-created card and skill mapping, but make this action
	# available deterministically without making the test depend on draft RNG.
	for container in ["prepared", "candidates", "draw", "discard", "exhaust", "in_flight"]:
		(deck[container] as Array).erase(arrow_instance)
	deck["prepared"] = [arrow_instance]
	state["phase"] = "action"
	state["draft_pending_actors"] = []

	var start_result := BattleStep.step(state, [_command(state, "hero", "manual",
		"play_prepared", {"card_instance_id": arrow_instance, "target_id": "archer"},
		"takeover_arrow_start")])
	assert_true(bool(start_result.get("ok", false)), str(start_result.get("diagnostics", [])))
	if not bool(start_result.get("ok", false)):
		return
	state = start_result["state"]
	hero = state["actors"]["hero"]
	assert_eq(String(hero["action_phase"]), "windup")
	assert_eq(int(hero["stats"]["qi"]), 5, "the five-Qi cost is committed once at action start")
	assert_eq(String(hero["action_card_instance_id"]), arrow_instance)
	assert_true((hero["deck_state"]["in_flight"] as Array).has(arrow_instance))
	assert_false((hero["deck_state"]["prepared"] as Array).has(arrow_instance))

	state = _switch_mode_against_noop(state, "assist", arrow_instance)
	state = _switch_mode_against_noop(state, "auto", arrow_instance)

	var reached_recovery_with_projectile := false
	for _tick in 40:
		hero = state["actors"]["hero"]
		if String(hero["action_phase"]) == "recovery" and not state["projectiles"].is_empty():
			reached_recovery_with_projectile = true
			break
		var tick_result := BattleStep.step(state, [])
		assert_true(bool(tick_result.get("ok", false)), str(tick_result.get("diagnostics", [])))
		if not bool(tick_result.get("ok", false)):
			return
		state = tick_result["state"]
	assert_true(reached_recovery_with_projectile,
		"the released arrow should overlap recovery while it remains in flight")
	if not reached_recovery_with_projectile:
		return
	assert_true((state["actors"]["hero"]["deck_state"]["in_flight"] as Array).has(arrow_instance))
	state = _switch_mode_against_noop(state, "manual", arrow_instance)
	assert_eq(String(state["actors"]["hero"]["control_mode"]), "manual")


func _switch_mode_against_noop(state: Dictionary, mode: String, card_instance_id: String) -> Dictionary:
	var hero: Dictionary = state["actors"]["hero"]
	var reference_result := BattleStep.step(state, [])
	var switch_result := BattleStep.step(state, [_command(state, "hero", "session", "set_mode",
		{"mode": mode}, "takeover_%s_%d" % [mode, int(state["combat_tick"])])])
	assert_true(bool(reference_result.get("ok", false)), str(reference_result.get("diagnostics", [])))
	assert_true(bool(switch_result.get("ok", false)), str(switch_result.get("diagnostics", [])))
	if not bool(reference_result.get("ok", false)) or not bool(switch_result.get("ok", false)):
		return state
	var reference_state: Dictionary = reference_result["state"]
	var switched_state: Dictionary = switch_result["state"]
	var reference_hero: Dictionary = reference_state["actors"]["hero"]
	var switched_hero: Dictionary = switched_state["actors"]["hero"]
	var reference_companion: Dictionary = reference_state["actors"]["companion"]
	var switched_companion: Dictionary = switched_state["actors"]["companion"]
	assert_eq(String(switched_hero["control_mode"]), mode)
	assert_eq(switched_companion["control_mode"], reference_companion["control_mode"],
		"changing the player's policy does not transfer the companion's control owner")
	for field in ["action_phase", "action_id", "action_target_id", "action_card_instance_id",
			"action_emitted", "deck_state", "deck_rng_seed", "deck_rng_cursor",
			"effect_rng_seed", "effect_rng_cursor"]:
		assert_eq(switched_companion.get(field), reference_companion.get(field),
			"player takeover leaves companion field %s on the same battle trace" % field)
	assert_eq(switched_companion["stats"]["qi"], reference_companion["stats"]["qi"],
		"player takeover does not move Qi between the hero and companion")
	for field in ["action_phase", "action_id", "action_target_id", "action_card_instance_id",
			"action_shape", "action_start_tick", "action_windup_ticks", "action_active_ticks",
			"action_recovery_ticks", "action_emitted"]:
		assert_eq(switched_hero.get(field), reference_hero.get(field),
			"mode change preserves action field %s" % field)
	assert_eq(switched_hero["stats"]["qi"], reference_hero["stats"]["qi"])
	assert_eq(switched_hero["deck_state"], reference_hero["deck_state"],
		"mode change preserves the card's canonical deck location")
	assert_true((switched_hero["deck_state"]["in_flight"] as Array).has(card_instance_id))
	assert_eq(String(switched_hero["deck_rng_seed"]), String(reference_hero["deck_rng_seed"]))
	assert_eq(String(switched_hero["deck_rng_cursor"]), String(reference_hero["deck_rng_cursor"]))
	assert_eq(String(switched_hero["effect_rng_seed"]), String(reference_hero["effect_rng_seed"]))
	assert_eq(String(switched_hero["effect_rng_cursor"]), String(reference_hero["effect_rng_cursor"]))
	assert_eq(switched_state["projectiles"], reference_state["projectiles"],
		"mode change does not cancel or alter a released projectile")
	return switched_state


func _command(state: Dictionary, actor_id: String, source: String, kind: String,
		payload: Dictionary, request_id: String) -> Dictionary:
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(state["actors"][actor_id]["last_command_seq"]) + 1,
		"request_id": request_id, "actor_id": actor_id, "source": source,
		"kind": kind, "payload": payload}


func _relocate_actor(state: Dictionary, actor_id: String, cell: Array) -> void:
	var actor: Dictionary = state["actors"][actor_id]
	state["occupancy"].erase("%d,%d=%s" % [int(actor["cell_x"]), int(actor["cell_y"]), actor_id])
	actor["cell_x"] = int(cell[0])
	actor["cell_y"] = int(cell[1])
	state["occupancy"].append("%d,%d=%s" % [int(cell[0]), int(cell[1]), actor_id])
	state["occupancy"].sort()
