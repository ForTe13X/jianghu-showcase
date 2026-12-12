class_name RtObservationRules
extends RefCounted
## Actor-scoped public battle projection. Hidden decks and every RNG cursor are omitted.

const CivilResponse = preload("res://labs/combat_rt_lab/runtime/rt_civil_response_rules.gd")
const Participation = preload("res://labs/combat_rt_lab/runtime/rt_civil_participation_rules.gd")
const SCHEMA_VERSION := 2
const TILE_METADATA_SCHEMA_VERSION := 3
const ACTION_DELAY_SCHEMA_VERSION := 4
const SOURCE_CONDITIONS_SCHEMA_VERSION := 5
const ELEMENTAL_DAMAGE_SCHEMA_VERSION := 6
const FLAT_DAMAGE_REDUCTION_SCHEMA_VERSION := 7
const LEGACY_TURN_EFFECTS_SCHEMA_VERSION := 8
const NAVIGATION_POLICY_SCHEMA_VERSION := 9
const MOVEMENT_TIMING_SCHEMA_VERSION := 10
const ELEVATION_SCHEMA_VERSION := 11
const LIGHTNESS_SCHEMA_VERSION := 12
const NPC_ROLE_SCHEMA_VERSION := 13
const MIDPOINT_SCHEMA_VERSION := 14
const RICH_BUILD_SCHEMA_VERSION := 15
const FLAT_NPC_ROLE_SCHEMA_VERSION := 16
const SPATIAL_COMMIT_SCHEMA_VERSION := 19
const SupportRules = preload("res://labs/combat_rt_lab/runtime/rt_support_rules.gd")
const PassiveRules = preload("res://labs/combat_rt_lab/runtime/rt_passive_rules.gd")
const WalkCommit = preload("res://labs/combat_rt_lab/runtime/rt_walk_commit_rules.gd")
const MIDPOINT_PUBLIC_FIELDS := ["move_from_x", "move_from_y", "move_to_x", "move_to_y",
	"move_start_tick", "move_finish_tick", "move_commit_tick", "move_committed"]
const Spatial = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")
const LIGHTNESS_PUBLIC_FIELDS := ["lightness_phase", "lightness_link_id", "lightness_from_x", "lightness_from_y",
	"lightness_to_x", "lightness_to_y", "lightness_from_z", "lightness_to_z", "lightness_start_tick", "lightness_takeoff_tick", "lightness_landing_tick",
	"lightness_recovery_end_tick", "lightness_arc_z", "lightness_pending_downed", "facing_x", "facing_y",
	"action_aim_x_fp", "action_aim_y_fp", "action_aim_distance_fp", "action_aim_z", "action_step_contact"]

const PUBLIC_ACTOR_FIELDS := ["side", "cell_x", "cell_y", "is_moving", "is_downed",
	"move_rate_bp",
	"action_phase", "action_shape", "action_target_id", "action_range", "action_facing_x",
	"action_facing_y", "action_start_tick", "action_windup_ticks", "action_active_ticks",
	"action_damage_element", "is_guarding", "guard_facing_x", "guard_facing_y", "hard_cc_until_tick", "root_until_tick",
	"action_delay_until_tick",
	"party_order_kind", "party_order_target_id", "party_order_cell_x", "party_order_cell_y"]


static func observe(state: Dictionary, observer_id: String) -> Dictionary:
	if not state.get("actors", {}).has(observer_id):
		return {}
	var actor_ids: Array = state["actors"].keys()
	actor_ids.sort()
	var visible_actors: Array[Dictionary] = []
	var has_elemental_fields := false
	var has_flat_damage_reduction_fields := false
	var has_legacy_turn_effect_fields := false
	var lightness_enabled := Spatial.lightness_enabled(state["board"])
	var midpoint_enabled := WalkCommit.is_enabled(state["board"])
	var support_enabled := SupportRules.is_enabled(state.get("ruleset", {}))
	var ordered_reactions := PassiveRules.ordered_enabled(state.get("ruleset", {}))
	for actor_id_value in actor_ids:
		var actor_id := String(actor_id_value)
		var source: Dictionary = state["actors"][actor_id]
		var visible: Dictionary = {"actor_id": actor_id}
		if CivilResponse.enabled(state.get("ruleset")) or Participation.enabled(state.get("ruleset")):
			visible["civil_hostile"] = Participation.hostile(state, actor_id)
		if support_enabled:
			for field: String in ["shield", "action_support_kind", "action_support_amount", "action_skill_id",
					"action_emitted", "guard_release_until_tick"]:
				visible[field] = source[field]
		elif ordered_reactions:
			visible["shield"] = source["shield"]
		for field in PUBLIC_ACTOR_FIELDS:
			if source.has(field):
				visible[field] = source[field]
		if midpoint_enabled:
			for field: String in MIDPOINT_PUBLIC_FIELDS:
				visible[field] = source[field]
		if lightness_enabled:
			for field: String in LIGHTNESS_PUBLIC_FIELDS:
				if source.has(field):
					visible[field] = source[field]
			visible["lightness_tags"] = source.get("lightness_tags", []).duplicate()
			visible["spatial_pose"] = Spatial.actor_pose(state, actor_id)
		if source.has("target_roles"):
			visible["target_roles"] = source["target_roles"].duplicate()
		if source.has("source_status_ids"):
			visible["source_status_ids"] = source["source_status_ids"].duplicate()
		if source.has("element_resists_bp"):
			visible["element_resists_bp"] = source["element_resists_bp"].duplicate(true)
			has_elemental_fields = true
		if source.has("action_damage_element"):
			has_elemental_fields = true
		if source.has("flat_damage_reduction"):
			visible["flat_damage_reduction"] = int(source["flat_damage_reduction"])
			has_flat_damage_reduction_fields = true
		if source.has("qi_regen_per_legacy_turn"):
			visible["qi_regen_per_legacy_turn"] = int(source["qi_regen_per_legacy_turn"])
			has_legacy_turn_effect_fields = true
		if source.has("control_toughness_profile"):
			visible["control_toughness_profile"] = source["control_toughness_profile"].duplicate(true)
			visible["control_toughness_meter"] = int(source.get("control_toughness_meter", 0))
			has_legacy_turn_effect_fields = true
		var stats: Dictionary = source["stats"]
		visible["vitals"] = {"hp": int(stats["hp"]), "hp_max": int(stats["hp_max"]),
			"qi": int(stats["qi"]), "qi_max": int(stats["qi_max"]),
			"poise": int(stats["poise"]), "poise_max": int(stats["poise_max"])}
		if stats.has("evasion"):
			visible["vitals"]["evasion"] = int(stats["evasion"])
		visible_actors.append(visible)
	var self_actor: Dictionary = state["actors"][observer_id]
	var own_deck: Dictionary = self_actor["deck_state"]
	var owned_skill_defs: Dictionary = {}
	var owned_instances: Array = own_deck["prepared"].duplicate()
	owned_instances.append_array(own_deck["candidates"])
	for instance_value in owned_instances:
		var skill_id := String(own_deck["skill_by_instance"].get(String(instance_value), ""))
		if state["skills"].has(skill_id):
			owned_skill_defs[skill_id] = state["skills"][skill_id].duplicate(true)
	var board := {"width": int(state["board"]["width"]),
		"height": int(state["board"]["height"]), "terrain": state["board"]["terrain"].duplicate()}
	var observation_version := SCHEMA_VERSION
	if has_elemental_fields:
		observation_version = ELEMENTAL_DAMAGE_SCHEMA_VERSION
	if has_flat_damage_reduction_fields:
		observation_version = FLAT_DAMAGE_REDUCTION_SCHEMA_VERSION
	if state["board"].has("tile_metadata"):
		board["tile_metadata"] = state["board"]["tile_metadata"].duplicate(true)
		observation_version = TILE_METADATA_SCHEMA_VERSION
	if state["board"].has("navigation_policy"):
		board["navigation_policy"] = String(state["board"]["navigation_policy"])
	if state["board"].has("movement_timing"):
		board["movement_timing"] = state["board"]["movement_timing"].duplicate(true)
	if state["board"].has("elevation"):
		board["elevation"] = state["board"]["elevation"].duplicate(true)
	if lightness_enabled:
		board["lightness"] = state["board"]["lightness"].duplicate(true)
	if state["board"].has("movement_commit_policy"):
		board["movement_commit_policy"] = String(state["board"]["movement_commit_policy"])
	for visible_actor in visible_actors:
		if visible_actor.has("action_delay_until_tick") \
				or visible_actor.get("vitals", {}).has("evasion"):
			observation_version = ACTION_DELAY_SCHEMA_VERSION
			break
	var observation := {"schema_version": observation_version, "battle_id": String(state["battle_id"]),
		"tick": int(state["combat_tick"]), "objective": String(state["objective"]),
		"board": board,
		"observer_id": observer_id, "actors": visible_actors,
		"occupied_cells": state["occupancy"].duplicate(),
		"reserved_cells": state["move_reservations"].duplicate(),
		"self_cards": {"prepared": own_deck["prepared"].duplicate(),
			"candidates": own_deck["candidates"].duplicate(),
			"skill_by_instance": own_deck["skill_by_instance"].duplicate(true),
			"skill_definitions": owned_skill_defs}}
	if own_deck.has("target_policy_by_instance"):
		observation["self_cards"]["target_policy_by_instance"] = \
			own_deck["target_policy_by_instance"].duplicate(true)
	if own_deck.has("target_conditions_by_instance"):
		observation["self_cards"]["target_conditions_by_instance"] = \
			own_deck["target_conditions_by_instance"].duplicate(true)
		observation_version = SOURCE_CONDITIONS_SCHEMA_VERSION
	if board.has("elevation") and own_deck.has("skill_cooldown_windows"):
		observation["self_cards"]["skill_cooldown_windows"] = \
			own_deck["skill_cooldown_windows"].duplicate()
	for visible_actor in visible_actors:
		if visible_actor.has("source_status_ids"):
			observation_version = SOURCE_CONDITIONS_SCHEMA_VERSION
			break
	if has_elemental_fields:
		observation_version = ELEMENTAL_DAMAGE_SCHEMA_VERSION
	if has_flat_damage_reduction_fields:
		observation_version = FLAT_DAMAGE_REDUCTION_SCHEMA_VERSION
	if has_legacy_turn_effect_fields:
		observation_version = LEGACY_TURN_EFFECTS_SCHEMA_VERSION
	if board.has("navigation_policy"):
		observation_version = NAVIGATION_POLICY_SCHEMA_VERSION
	if board.has("movement_timing"):
		observation_version = MOVEMENT_TIMING_SCHEMA_VERSION
	if board.has("elevation"):
		observation_version = ELEVATION_SCHEMA_VERSION
	if lightness_enabled:
		observation_version = LIGHTNESS_SCHEMA_VERSION
		observation["spatial_tick"] = int(state["spatial_tick"])
	if self_actor.has("npc_role_profile"):
		observation["self_npc_role_profile"] = self_actor["npc_role_profile"].duplicate(true)
		observation_version = NPC_ROLE_SCHEMA_VERSION
	if midpoint_enabled:
		observation_version = MIDPOINT_SCHEMA_VERSION
		observation["spatial_tick"] = int(state["spatial_tick"])
	if support_enabled or ordered_reactions:
		observation_version = RICH_BUILD_SCHEMA_VERSION
		observation["support_policy"] = String(state["ruleset"].get("support_policy", "none"))
		observation["passive_reaction_policy"] = String(state["ruleset"].get("passive_reaction_policy", "single_v1"))
		if own_deck.has("skill_cooldown_windows"):
			observation["self_cards"]["skill_cooldown_windows"] = own_deck["skill_cooldown_windows"].duplicate()
		if ordered_reactions:
			observation["self_passive_reactions"] = self_actor["passive_reactions"].duplicate(true)
			observation["self_passive_charges_by_reaction"] = self_actor["passive_charges_by_reaction"].duplicate(true)
	if int(state.get("ruleset", {}).get("schema_version", 0)) >= 17 \
			and state["ruleset"].get("npc_action_policy", "none") == "flat_roles_ready_v1":
		observation_version = FLAT_NPC_ROLE_SCHEMA_VERSION
		observation["npc_action_policy"] = "flat_roles_ready_v1"
		if own_deck.has("skill_cooldown_windows"):
			observation["self_cards"]["skill_cooldown_windows"] = own_deck["skill_cooldown_windows"].duplicate()
	if int(state.get("ruleset", {}).get("schema_version", 0)) >= 20 \
			and state["ruleset"].get("npc_action_policy", "none") == "spatial_commit_v1":
		observation_version = SPATIAL_COMMIT_SCHEMA_VERSION
		observation["npc_action_policy"] = "spatial_commit_v1"
	if CivilResponse.enabled(state.get("ruleset")):
		observation_version = 17
		observation["civil_response"] = {}
		for key: String in ["phase", "report_progress_ticks", "report_tick", "officer_engage_tick", "officer_capture_tick"]:
			observation["civil_response"][key] = state["civil_response"][key]
	if Participation.enabled(state.get("ruleset")):
		observation_version = 18
		observation["civil_participation_policy"] = Participation.POLICY
	if Participation.precontact_enabled(state.get("ruleset")):
		observation_version = 20
		observation["civil_precontact_policy"] = Participation.PRECONTACT_POLICY
	observation["schema_version"] = observation_version
	if has_legacy_turn_effect_fields:
		observation["legacy_turn_ticks"] = int(state.get("ruleset", {}).get("legacy_turn_ticks", 0))
	return observation
