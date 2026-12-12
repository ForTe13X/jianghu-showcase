extends GutTest
## AC-41: hidden cards, RNG cursors and queued future orders do not change a policy choice.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const ObservationRules = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")


func test_hidden_draw_order_and_future_enemy_order_leave_auto_choice_unchanged() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state_value: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.c02_observation_invariance", 48)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return
	var baseline: Dictionary = state_value
	_relocate_actor(baseline, "hero", [1, 3])
	_relocate_actor(baseline, "blade", [2, 3])
	var hero: Dictionary = baseline["actors"]["hero"]
	hero["control_mode"] = "auto"
	var deck: Dictionary = hero["deck_state"]
	var card_instance := ""
	for instance_value in deck["skill_by_instance"]:
		var instance_id := String(instance_value)
		if String(deck["skill_by_instance"][instance_value]) == "rt.skill.causeway_quick_cut":
			card_instance = instance_id
			break
	assert_false(card_instance.is_empty(), "the visible prepared card must come from the real factory deck")
	if card_instance.is_empty():
		return
	for container in ["prepared", "candidates", "draw", "discard", "exhaust", "in_flight"]:
		(deck[container] as Array).erase(card_instance)
	deck["prepared"] = [card_instance]
	baseline["phase"] = "action"
	baseline["draft_pending_actors"] = []

	var hidden_variant: Dictionary = baseline.duplicate(true)
	var hidden_hero: Dictionary = hidden_variant["actors"]["hero"]
	var hidden_deck: Dictionary = hidden_hero["deck_state"]
	(hidden_deck["draw"] as Array).reverse()
	hidden_hero["deck_rng_seed"] = "847362"
	hidden_hero["deck_rng_cursor"] = "19"
	hidden_hero["effect_rng_seed"] = "9231"
	hidden_hero["effect_rng_cursor"] = "7"
	# These pending enemy commands represent different future intent, but are
	# intentionally absent from the hero's current public observation.
	var quiet_enemy: Dictionary = baseline["actors"]["blade"]
	quiet_enemy["policy_pending_kind"] = "move"
	quiet_enemy["policy_pending_target_id"] = ""
	quiet_enemy["policy_pending_cell_x"] = 2
	quiet_enemy["policy_pending_cell_y"] = 2
	quiet_enemy["policy_pending_delivery_tick"] = 100
	var threatening_enemy: Dictionary = hidden_variant["actors"]["blade"]
	threatening_enemy["policy_pending_kind"] = "basic_attack"
	threatening_enemy["policy_pending_target_id"] = "hero"
	threatening_enemy["policy_pending_cell_x"] = -1
	threatening_enemy["policy_pending_cell_y"] = -1
	threatening_enemy["policy_pending_delivery_tick"] = 100

	var baseline_observation := ObservationRules.observe(baseline, "hero")
	var hidden_observation := ObservationRules.observe(hidden_variant, "hero")
	assert_eq(hidden_observation, baseline_observation,
		"the public observation is identical despite hidden draw, RNG and queued-intent changes")
	var baseline_result: Dictionary = BattleStep.step(baseline, [])
	var hidden_result: Dictionary = BattleStep.step(hidden_variant, [])
	assert_true(bool(baseline_result.get("ok", false)), str(baseline_result.get("diagnostics", [])))
	assert_true(bool(hidden_result.get("ok", false)), str(hidden_result.get("diagnostics", [])))
	if not bool(baseline_result.get("ok", false)) or not bool(hidden_result.get("ok", false)):
		return
	assert_eq(hidden_result.get("policy_trace", {}), baseline_result.get("policy_trace", {}),
		"the same observation yields the same immediate policy schedule and commands")
	var baseline_hero: Dictionary = baseline_result["state"]["actors"]["hero"]
	var hidden_hero_after: Dictionary = hidden_result["state"]["actors"]["hero"]
	assert_eq(String(baseline_hero["policy_pending_kind"]), "play_prepared")
	assert_eq(String(hidden_hero_after["policy_pending_kind"]), "play_prepared")
	assert_eq(String(baseline_hero["policy_pending_target_id"]), "blade")
	assert_eq(String(hidden_hero_after["policy_pending_target_id"]), "blade")
	assert_eq(int(baseline_hero["policy_pending_delivery_tick"]),
		int(hidden_hero_after["policy_pending_delivery_tick"]))
	assert_eq(String(baseline_hero["action_phase"]), "idle",
		"an unseen queued enemy attack does not grant the hero a free counter")
	assert_eq(String(hidden_hero_after["action_phase"]), "idle")
	assert_true((baseline_hero["deck_state"]["prepared"] as Array).has(card_instance))
	assert_true((hidden_hero_after["deck_state"]["prepared"] as Array).has(card_instance))


func _relocate_actor(state: Dictionary, actor_id: String, cell: Array) -> void:
	var actor: Dictionary = state["actors"][actor_id]
	state["occupancy"].erase("%d,%d=%s" % [int(actor["cell_x"]), int(actor["cell_y"]), actor_id])
	actor["cell_x"] = int(cell[0])
	actor["cell_y"] = int(cell[1])
	state["occupancy"].append("%d,%d=%s" % [int(cell[0]), int(cell[1]), actor_id])
	state["occupancy"].sort()
