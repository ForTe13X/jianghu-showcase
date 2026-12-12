class_name RtBattleFactory
extends RefCounted
## Constructs a detached, lab-local movement state from validated RT-01 definitions.

const SCHEMA_VERSION := 1
const SourceAttack = preload("res://labs/combat_rt_lab/runtime/rt_source_attack_rules.gd")
const Schema = preload("res://labs/combat_rt_lab/runtime/rt_schema.gd")
const DeckRules = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const PassiveRules = preload("res://labs/combat_rt_lab/runtime/rt_passive_rules.gd")
const SupportRules = preload("res://labs/combat_rt_lab/runtime/rt_support_rules.gd")
const Traversal = preload("res://labs/combat_rt_lab/runtime/rt_traversal_rules.gd")
const CivilResponse = preload("res://labs/combat_rt_lab/runtime/rt_civil_response_rules.gd")
const Participation = preload("res://labs/combat_rt_lab/runtime/rt_civil_participation_rules.gd")
const Civilian = preload("res://labs/combat_rt_lab/runtime/civilian_retaliation_rules.gd")


static func begin(content: Dictionary, scenario_id: String, battle_id: String, world_seed: int = 0) -> Variant:
	var parsed_battle_id: Variant = Schema.namespaced_id(battle_id, "rt.battle.", "battle_id")
	if parsed_battle_id == null:
		return null
	if not content.has("scenarios") or not content.has("rulesets") or not content.has("decks") or not content.has("skills"):
		push_error("RtBattleFactory: validated content bundle is incomplete")
		return null
	if not content["scenarios"].has(scenario_id):
		push_error("RtBattleFactory: unknown scenario '%s'" % scenario_id)
		return null
	var scenario: RtScenarioDef = content["scenarios"][scenario_id]
	if not content["rulesets"].has(scenario.ruleset_id):
		push_error("RtBattleFactory: scenario ruleset is unavailable")
		return null
	var ruleset: RtRulesetDef = content["rulesets"][scenario.ruleset_id]
	var deck_defs: Dictionary = content["decks"]
	var skills: Dictionary = content["skills"]
	var source_damage_diagnostic := SourceAttack.content_damage_diagnostic(scenario, deck_defs, skills)
	if not source_damage_diagnostic.is_empty():
		push_error("RtBattleFactory: " + source_damage_diagnostic)
		return null
	var actors: Dictionary = {}
	var occupancy: Array[String] = []
	var opening_draft_actors: Array[String] = []
	for unit in scenario.units:
		var actor_id: String = String(unit["unit_id"])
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
				push_error("RtBattleFactory: control toughness profile lacks ruleset opt-in")
				return null
			actor["control_toughness_meter"] = 0
		actor["root_until_tick"] = 0
		actor["root_protection_until_tick"] = 0
		actor["action_card_instance_id"] = ""
		if ruleset.lightness_policy == "authored_link_v1":
			Traversal.initialize_actor_state(actor)
		if ruleset.hit_chance_policy == "legacy_skill_evasion_v1":
			actor["action_accuracy_mod_bp"] = 0
		if ruleset.enabled_effect_kinds.has("action_delay"):
			actor["action_delay_until_tick"] = 0
		if not PassiveRules.initialize_actor_state(actor, ruleset):
			push_error("RtBattleFactory: actor passive reaction is invalid")
			return null
		if not PassiveRules.initialize_reactions_actor_state(actor, ruleset):
			push_error("RtBattleFactory: actor ordered reactions are invalid")
			return null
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
			push_error("RtBattleFactory: actor deck is unavailable")
			return null
		var deck_state: Dictionary = DeckRules.initialize_actor(deck_defs[String(unit["deck_id"])],
			skills, parsed_battle_id, actor_id, world_seed, ruleset)
		if not deck_state.get("ok", false):
			push_error("RtBattleFactory: %s" % deck_state.get("diagnostic", "deck init failed"))
			return null
		actor["deck_state"] = deck_state["deck_state"]
		actor["deck_rng_seed"] = deck_state["rng_seed"]
		actor["deck_rng_cursor"] = deck_state["rng_cursor"]
		actor["effect_rng_seed"] = deck_state["effect_rng_seed"]
		actor["effect_rng_cursor"] = deck_state["effect_rng_cursor"]
		if deck_state.has("hit_rng_seed"):
			actor["hit_rng_seed"] = deck_state["hit_rng_seed"]
			actor["hit_rng_cursor"] = deck_state["hit_rng_cursor"]
		actors[actor_id] = actor
		opening_draft_actors.append(actor_id)
		occupancy.append(RtGridRules.occupancy_entry(initial_cell, actor_id))
	opening_draft_actors.sort()
	var actor_ids: Array = actors.keys()
	actor_ids.sort()
	var sorted_actors: Dictionary = {}
	var serialized_skills: Dictionary = {}
	for skill_id in skills:
		serialized_skills[String(skill_id)] = skills[skill_id].to_dict()
	var serialized_decks: Dictionary = {}
	for deck_id in deck_defs:
		serialized_decks[String(deck_id)] = deck_defs[deck_id].to_dict()
	var escape_cells: Array = []
	var reinforcement_waves: Dictionary = {}
	var reinforcement_queue: Array[String] = []
	for wave_index in scenario.reinforcements.size():
		var wave_id := "reinforcement_%03d" % wave_index
		reinforcement_queue.append(wave_id)
		reinforcement_waves[wave_id] = scenario.reinforcements[wave_index].duplicate(true)
	for y in scenario.height:
		for x in scenario.width:
			if scenario.terrain[y].unicode_at(x) == 69:
				escape_cells.append([x, y])
	for actor_id in actor_ids:
		sorted_actors[actor_id] = actors[actor_id]
	var board := {"width": scenario.width, "height": scenario.height,
		"terrain": scenario.terrain.duplicate()}
	if scenario.schema_version >= 3:
		board["tile_metadata"] = scenario.tile_metadata.duplicate(true)
	if scenario.schema_version >= 10:
		board["navigation_policy"] = scenario.navigation_policy
	if ruleset.movement_policy != "fixed":
		board["movement_timing"] = {"policy": ruleset.movement_policy,
			"base_ticks": ruleset.move_ticks_per_cell, "minimum_ticks": ruleset.minimum_walk_ticks}
	if ruleset.movement_policy == "terrain_stairs_v1":
		board["elevation"] = scenario.elevation.duplicate(true)
		board["elevation"]["policy"] = "h0_h1_stairs_v1"
	if ruleset.lightness_policy == "authored_link_v1":
		board["lightness"] = {"policy": "authored_link_v1", "links": scenario.lightness_links.duplicate(true)}
	if ruleset.schema_version >= 12:
		board["movement_commit_policy"] = ruleset.movement_commit_policy
	var state := {
		"schema_version": SCHEMA_VERSION,
		"ruleset_id": ruleset.id,
		"ruleset_version": ruleset.version,
		"move_ticks_per_cell": ruleset.move_ticks_per_cell,
		"content_hash": String(content.get("content_hash", "")),
		"battle_id": parsed_battle_id,
		"scenario_id": scenario.id,
		"objective": scenario.objective,
		"escape_cells": escape_cells,
		"reinforcement_queue": reinforcement_queue,
		"reinforcement_waves": reinforcement_waves,
		"combat_tick": 0,
		"combat_tick_limit": ruleset.tick_rate_hz * 600,
		"phase": "draft",
		"draft_pending_actors": opening_draft_actors,
		"next_draft_tick": ruleset.draft_period_ticks,
		"ruleset": ruleset.to_dict(),
		"skills": serialized_skills,
		"decks": serialized_decks,
		"world_seed": world_seed,
		"board": board,
		"actors": sorted_actors,
		"occupancy": occupancy,
		"move_reservations": [],
		"hit_ledger": [],
		"projectiles": [],
		"projectile_ticks_per_cell": 1,
		"terminal_result": "",
		"rng_states": {},
	}
	if ruleset.civil_response_policy == CivilResponse.POLICY:
		state["civil_response"] = CivilResponse.initial_state(scenario.civil_response_plan)
	if ruleset.civil_participation_policy == Participation.POLICY:
		state["civil_participation"] = Participation.initial_state(scenario.civil_participation_memory)
	if not scenario.escape_actor_id.is_empty():
		state["escape_actor_id"] = scenario.escape_actor_id
	if ruleset.lightness_policy == "authored_link_v1":
		state["spatial_tick"] = 0
		state["pending_terminal_result"] = ""
	elif ruleset.movement_commit_policy == "midpoint_v1":
		state["spatial_tick"] = 0
	return state


static func begin_with_scenario(content: Dictionary, scenario_data: Dictionary,
		battle_id: String, world_seed: int = 0) -> Variant:
	for key: String in ["scenarios", "rulesets", "decks", "skills"]:
		if typeof(content.get(key, null)) != TYPE_DICTIONARY:
			push_error("RtBattleFactory: validated content bundle is incomplete or malformed")
			return null
	var scenarios: Dictionary = content["scenarios"]
	var rulesets: Dictionary = content["rulesets"]
	var decks: Dictionary = content["decks"]
	var raw_scenario_id: Variant = scenario_data.get("id", null)
	if typeof(raw_scenario_id) != TYPE_STRING or not scenarios.has(raw_scenario_id):
		push_error("RtBattleFactory: dynamic scenario must replace an existing scenario id")
		return null
	var scenario_id := String(raw_scenario_id)
	var parsed_scenario: RtScenarioDef = RtScenarioDef.from_dict(scenario_data,
		rulesets, decks)
	if parsed_scenario == null or parsed_scenario.id != scenario_id:
		push_error("RtBattleFactory: dynamic scenario failed schema validation")
		return null
	var candidate_content := content.duplicate()
	var candidate_scenarios: Dictionary = scenarios.duplicate()
	candidate_scenarios[scenario_id] = parsed_scenario
	candidate_content["scenarios"] = candidate_scenarios
	return begin(candidate_content, scenario_id, battle_id, world_seed)
