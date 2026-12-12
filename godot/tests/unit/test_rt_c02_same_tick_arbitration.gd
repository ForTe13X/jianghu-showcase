extends GutTest
## AC-40: a manual command supersedes an already queued auto action for that tick.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")


func test_manual_card_wins_against_queued_auto_card_once() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state_value: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.c02_same_tick_arbitration", 47)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = state_value
	_relocate_actor(state, "hero", [1, 3])
	_relocate_actor(state, "blade", [2, 3])
	var hero: Dictionary = state["actors"]["hero"]
	hero["control_mode"] = "auto"
	var deck: Dictionary = hero["deck_state"]
	var card_instance := ""
	for instance_value in deck["skill_by_instance"]:
		var instance_id := String(instance_value)
		if String(deck["skill_by_instance"][instance_value]) == "rt.skill.causeway_quick_cut":
			card_instance = instance_id
			break
	assert_false(card_instance.is_empty(), "select a real quick-cut instance from the factory deck")
	if card_instance.is_empty():
		return
	for container in ["prepared", "candidates", "draw", "discard", "exhaust", "in_flight"]:
		(deck[container] as Array).erase(card_instance)
	deck["prepared"] = [card_instance]
	state["phase"] = "action"
	state["draft_pending_actors"] = []

	var opening_tick: Dictionary = BattleStep.step(state, [])
	assert_true(bool(opening_tick.get("ok", false)), str(opening_tick.get("diagnostics", [])))
	if not bool(opening_tick.get("ok", false)):
		return
	state = opening_tick["state"]
	hero = state["actors"]["hero"]
	assert_eq(String(hero["policy_pending_kind"]), "play_prepared",
		"the auto policy has queued a card action from the current observation")
	var delivery_tick := int(hero["policy_pending_delivery_tick"])
	assert_gt(delivery_tick, int(state["combat_tick"]))
	assert_eq(String(hero["policy_pending_target_id"]), "blade")
	var queued_instance := String(hero["deck_state"]["prepared"][0])
	assert_eq(queued_instance, card_instance)

	while int(state["combat_tick"]) < delivery_tick:
		var wait_tick: Dictionary = BattleStep.step(state, [])
		assert_true(bool(wait_tick.get("ok", false)), str(wait_tick.get("diagnostics", [])))
		if not bool(wait_tick.get("ok", false)):
			return
		state = wait_tick["state"]
	hero = state["actors"]["hero"]
	var qi_before := int(hero["stats"]["qi"])
	var skill_id := String(hero["deck_state"]["skill_by_instance"][card_instance])
	var skill: RtSkillDef = content["skills"][skill_id]
	var manual_command := _command(state, "play_prepared",
		{"card_instance_id": card_instance, "target_id": "blade"})
	var result: Dictionary = BattleStep.step(state, [manual_command])
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	if not bool(result.get("ok", false)):
		return
	var commands_used: Array = result.get("policy_trace", {}).get("policy_commands", [])
	for policy_command_value in commands_used:
		assert_ne(String(policy_command_value.get("actor_id", "")), "hero",
			"the scheduled auto card is suppressed when manual input arrives for the same actor")
	var started_for_hero := 0
	for event_value in result.get("events", []):
		var event: Dictionary = event_value
		if String(event.get("kind", "")) == "action_started" \
				and String(event.get("actor_id", "")) == "hero":
			started_for_hero += 1
	assert_eq(started_for_hero, 1, "the arbiter starts exactly one foreground action for the hero")
	var updated_hero: Dictionary = result["state"]["actors"]["hero"]
	assert_eq(String(updated_hero["action_card_instance_id"]), card_instance)
	assert_eq(String(updated_hero["action_phase"]), "windup")
	assert_eq(int(updated_hero["stats"]["qi"]), qi_before - skill.qi_cost)
	assert_true((updated_hero["deck_state"]["in_flight"] as Array).has(card_instance))
	assert_false((updated_hero["deck_state"]["prepared"] as Array).has(card_instance))
	var copies_in_zones := 0
	for container in ["prepared", "candidates", "draw", "discard", "exhaust", "in_flight"]:
		copies_in_zones += (updated_hero["deck_state"][container] as Array).count(card_instance)
	assert_eq(copies_in_zones, 1, "the card instance moves once, never duplicates across zones")
	assert_true(String(updated_hero["policy_pending_kind"]).is_empty(),
		"the stale auto proposal clears after the manual command wins the tick")


func _command(state: Dictionary, kind: String, payload: Dictionary) -> Dictionary:
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(state["actors"]["hero"]["last_command_seq"]) + 1,
		"request_id": "c02_manual_takeover_%d" % int(state["combat_tick"]),
		"actor_id": "hero", "source": "manual", "kind": kind, "payload": payload}


func _relocate_actor(state: Dictionary, actor_id: String, cell: Array) -> void:
	var actor: Dictionary = state["actors"][actor_id]
	state["occupancy"].erase("%d,%d=%s" % [int(actor["cell_x"]), int(actor["cell_y"]), actor_id])
	actor["cell_x"] = int(cell[0])
	actor["cell_y"] = int(cell[1])
	state["occupancy"].append("%d,%d=%s" % [int(cell[0]), int(cell[1]), actor_id])
	state["occupancy"].sort()
