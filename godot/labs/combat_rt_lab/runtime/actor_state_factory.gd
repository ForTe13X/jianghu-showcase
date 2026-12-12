class_name RtActorStateFactory
extends RefCounted
## Builds fully initialized combatants for initial deployment and reinforcements.

const DeckRules = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const PassiveRules = preload("res://labs/combat_rt_lab/runtime/rt_passive_rules.gd")
const SupportRules = preload("res://labs/combat_rt_lab/runtime/rt_support_rules.gd")
const Traversal = preload("res://labs/combat_rt_lab/runtime/rt_traversal_rules.gd")
const Civilian = preload("res://labs/combat_rt_lab/runtime/civilian_retaliation_rules.gd")


static func build(unit: Dictionary, deck_defs: Dictionary, skills: Dictionary,
		battle_id: String, world_seed: int, ruleset: RtRulesetDef) -> Dictionary:
	var actor_id := String(unit["unit_id"])
	var actor: Dictionary = unit.duplicate(true)
	var initial_cell: Array = actor["cell"]
	actor.erase("cell")
	actor["cell_x"] = int(initial_cell[0])
	actor["cell_y"] = int(initial_cell[1])
	actor["is_moving"] = false
	actor["is_downed"] = false
	actor["downed_tick"] = -1
	actor["is_escaped"] = false
	actor["escape_progress"] = 0
	actor["move_from_x"] = 0
	actor["move_from_y"] = 0
	actor["move_to_x"] = 0
	actor["move_to_y"] = 0
	actor["move_start_tick"] = 0
	actor["move_finish_tick"] = 0
	if ruleset.movement_commit_policy == "midpoint_v1":
		actor["move_commit_tick"] = 0
		actor["move_committed"] = false
	actor["has_move_intent"] = false
	actor["intent_x"] = 0
	actor["intent_y"] = 0
	actor["move_wait_age"] = 0
	actor["last_command_seq"] = -1
	actor["action_phase"] = "idle"
	Civilian.initialize_actor(actor, ruleset)
	actor["action_id"] = ""
	actor["action_start_tick"] = -1
	actor["action_windup_ticks"] = 0
	actor["action_active_ticks"] = 0
	actor["action_recovery_ticks"] = 0
	actor["action_target_id"] = ""
	actor["action_shape"] = ""
	actor["action_range"] = 0
	if ruleset.movement_policy == "terrain_stairs_v1":
		actor["action_step_contact"] = false
		actor["action_aim_z"] = 0
		actor["action_aim_distance"] = 0
	actor["action_base_damage"] = 0
	actor["action_damage_channel"] = "physical"
	if ruleset.enabled_effect_kinds.has("elemental_damage"):
		actor["action_damage_element"] = "neutral"
	actor["action_facing_x"] = 0
	actor["action_facing_y"] = 0
	actor["action_projectile_ticks_per_cell"] = 1
	actor["action_emitted"] = false
	actor["action_poise_damage"] = 0
	actor["action_root_ticks"] = 0
	actor["action_control_kind"] = ""
	actor["action_control_ticks"] = 0
	actor["action_control_chance_bp"] = 10000
	actor["action_can_counter"] = false
	actor["action_counter_window_start"] = -1
	actor["action_counter_window_end"] = -1
	actor["facing_x"] = 1 if actor["side"] == "player" else -1
	actor["facing_y"] = 0
	actor["is_guarding"] = false
	actor["guard_start_tick"] = -1
	actor["guard_release_until_tick"] = 0
	actor["guard_facing_x"] = int(actor["facing_x"])
	actor["guard_facing_y"] = int(actor["facing_y"])
	actor["countered_action_ids"] = []
	actor["momentum"] = int(actor.get("initial_momentum", 0))
	actor["burst_active"] = false
	actor["burst_until_tick"] = 0
	actor["momentum_lock_until_tick"] = 0
	actor["hard_cc_until_tick"] = 0
	actor["hard_cc_protection_until_tick"] = 0
	actor["hard_cc_tick_history"] = []
	if actor.has("control_toughness_profile"):
		if not ruleset.enabled_effect_kinds.has("control_toughness"):
			return _failed("control toughness profile lacks ruleset opt-in")
		actor["control_toughness_meter"] = 0
	actor["root_until_tick"] = 0
	actor["root_protection_until_tick"] = 0
	actor["action_card_instance_id"] = ""
	if ruleset.lightness_policy == "authored_link_v1":
		Traversal.initialize_actor_state(actor)
	if not PassiveRules.initialize_actor_state(actor, ruleset):
		return _failed("actor passive reaction is invalid")
	if not PassiveRules.initialize_reactions_actor_state(actor, ruleset):
		return _failed("actor ordered reactions are invalid")
	SupportRules.initialize_actor_state(actor, ruleset)
	actor["policy_next_evaluate_tick"] = 0
	actor["policy_pending_kind"] = ""
	actor["policy_pending_target_id"] = ""
	actor["policy_pending_cell_x"] = -1
	actor["policy_pending_cell_y"] = -1
	actor["policy_pending_delivery_tick"] = -1
	actor["party_order_kind"] = ""
	actor["party_order_target_id"] = ""
	actor["party_order_cell_x"] = -1
	actor["party_order_cell_y"] = -1
	if not deck_defs.has(String(unit["deck_id"])):
		return _failed("actor deck is unavailable: %s" % String(unit["deck_id"]))
	var deck_state: Dictionary = DeckRules.initialize_actor(deck_defs[String(unit["deck_id"])],
		skills, battle_id, actor_id, world_seed, ruleset)
	if not deck_state.get("ok", false):
		return _failed(String(deck_state.get("diagnostic", "deck initialization failed")))
	actor["deck_state"] = deck_state["deck_state"]
	actor["deck_rng_seed"] = deck_state["rng_seed"]
	actor["deck_rng_cursor"] = deck_state["rng_cursor"]
	actor["effect_rng_seed"] = deck_state["effect_rng_seed"]
	actor["effect_rng_cursor"] = deck_state["effect_rng_cursor"]
	return {"ok": true, "actor": actor,
		"occupancy": RtGridRules.occupancy_entry(initial_cell, actor_id)}


static func _failed(reason: String) -> Dictionary:
	push_error("RtActorStateFactory: " + reason)
	return {"ok": false, "actor": {}, "occupancy": ""}
