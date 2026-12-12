class_name RtPolicyRules
extends RefCounted
## Bounded public-information policies. Decisions are frozen for six ticks before revalidation.

const ObservationRules = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const GridRules = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const RtSkillDefScript = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const TargetConditionRules = preload("res://labs/combat_rt_lab/runtime/rt_target_condition_rules.gd")
const Spatial = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")
const ActionReadiness = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const NpcRolePolicy = preload("res://labs/combat_rt_lab/runtime/rt_npc_role_policy.gd")
const CivilResponse = preload("res://labs/combat_rt_lab/runtime/rt_civil_response_rules.gd")
const Participation = preload("res://labs/combat_rt_lab/runtime/rt_civil_participation_rules.gd")
const Civilian = preload("res://labs/combat_rt_lab/runtime/civilian_retaliation_rules.gd")
const REACTION_TICKS := 6
const VERSION := "rt_policy_v1"
const RICH_BUILD_VERSION := "rt_policy_v2_self_shield"


static func version_for_state(state: Dictionary) -> String:
	var rules: Dictionary = state.get("ruleset", {})
	if Participation.precontact_enabled(rules):
		return "rt_policy_v8_civil_precontact"
	if int(rules.get("schema_version", 0)) >= 20 and rules.get("npc_action_policy", "none") == "spatial_commit_v1":
		return "rt_policy_v7_spatial_commit"
	if Participation.enabled(rules):
		return "rt_policy_v6_civil_participation"
	if CivilResponse.enabled(rules):
		return "rt_policy_v5_civil_response"
	if int(rules.get("schema_version", 0)) >= 17 and rules.get("npc_action_policy", "none") == "flat_roles_ready_v1":
		return "rt_policy_v4_flat_roles_ready"
	if Civilian.enabled(rules):
		return "rt_policy_v3_civilian_retaliation"
	return RICH_BUILD_VERSION if int(rules.get("schema_version", 0)) >= 14 and (
		rules.get("support_policy", "none") == "self_shield_v1" \
		or rules.get("passive_reaction_policy", "single_v1") == "ordered_sources_v1") else VERSION


static func prepare_evaluations_deltas(state: Dictionary, tick: int) -> Array[WorldDelta]:
	var deltas: Array[WorldDelta] = []
	var actor_ids: Array = state["actors"].keys()
	actor_ids.sort()
	for actor_id_value in actor_ids:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var mode := String(actor.get("control_mode", "manual"))
		var response_choice := CivilResponse.policy_choice(state, actor_id)
		if (Civilian.waiting(actor) and not response_choice["handled"]) or not ["assist", "auto", "npc"].has(mode) or bool(actor["is_downed"]) \
				or bool(actor.get("is_escaped", false)) \
				or tick < int(actor.get("policy_next_evaluate_tick", 0)) \
				or not String(actor.get("policy_pending_kind", "")).is_empty():
			continue
		var qinghe_card_rival := mode == "npc" and actor_id == "rival" \
			and ["rt.ruleset.qinghe_spar_v3", "rt.ruleset.qinghe_spar_v4"].has(
				String(state.get("ruleset_id", "")))
		var choice: Dictionary = response_choice["choice"] if response_choice["handled"] else _choose_action(
			ObservationRules.observe(state, actor_id), actor_id, mode, qinghe_card_rival)
		deltas.append(_delta("actors.%s.policy_next_evaluate_tick" % actor_id, "set", tick + REACTION_TICKS))
		if choice.is_empty():
			continue
		deltas.append(_delta("actors.%s.policy_pending_kind" % actor_id, "set", String(choice["kind"])))
		deltas.append(_delta("actors.%s.policy_pending_target_id" % actor_id, "set",
			String(choice.get("target_id", ""))))
		deltas.append(_delta("actors.%s.policy_pending_cell_x" % actor_id, "set", int(choice.get("x", -1))))
		deltas.append(_delta("actors.%s.policy_pending_cell_y" % actor_id, "set", int(choice.get("y", -1))))
		deltas.append(_delta("actors.%s.policy_pending_delivery_tick" % actor_id, "set", tick + REACTION_TICKS))
		if choice.has("card_instance_id") or actor.has("policy_pending_card_instance_id"):
			deltas.append(_delta("actors.%s.policy_pending_card_instance_id" % actor_id, "set",
				String(choice.get("card_instance_id", ""))))
	return deltas


static func commands_due(state: Dictionary, tick: int, manual_actor_ids: Dictionary = {}) -> Array[Dictionary]:
	var commands: Array[Dictionary] = []
	var actor_ids: Array = state["actors"].keys()
	actor_ids.sort()
	for actor_id_value in actor_ids:
		var actor_id := String(actor_id_value)
		if manual_actor_ids.has(actor_id):
			continue
		var actor: Dictionary = state["actors"][actor_id]
		if Civilian.waiting(actor) and not CivilResponse.policy_choice(state, actor_id)["handled"]:
			continue
		var kind := String(actor.get("policy_pending_kind", ""))
		var delivery_tick := int(actor.get("policy_pending_delivery_tick", -1))
		if kind.is_empty() or delivery_tick > tick or delivery_tick < 0:
			continue
		var mode := String(actor.get("control_mode", "manual"))
		if not ["assist", "auto", "npc"].has(mode):
			continue
		var intent_target_id := String(actor.get("policy_pending_target_id", ""))
		if not intent_target_id.is_empty() and (not state["actors"].has(intent_target_id) \
				or bool(state["actors"][intent_target_id]["is_downed"]) \
				or bool(state["actors"][intent_target_id].get("is_escaped", false))):
			continue
		var order := String(actor.get("party_order_kind", ""))
		var order_target_id := String(actor.get("party_order_target_id", ""))
		if order in ["follow", "focus_target", "protect_unit"] and (
				not state["actors"].has(order_target_id) \
				or bool(state["actors"][order_target_id]["is_downed"]) \
				or bool(state["actors"][order_target_id].get("is_escaped", false))):
			continue
		var payload: Dictionary = {}
		if kind == "move":
			payload["cell"] = [int(actor["policy_pending_cell_x"]), int(actor["policy_pending_cell_y"])]
		elif ["basic_attack", "play_prepared"].has(kind):
			payload["target_id"] = String(actor["policy_pending_target_id"])
			if kind == "play_prepared":
				var prepared: Array = actor["deck_state"]["prepared"]
				if prepared.is_empty():
					continue
				var pending_card_id := String(actor.get("policy_pending_card_instance_id", ""))
				if not pending_card_id.is_empty() and String(prepared[0]) != pending_card_id:
					continue
				payload["card_instance_id"] = pending_card_id if not pending_card_id.is_empty() \
					else String(prepared[0])
		else:
			continue
		commands.append({"schema_version": 1, "battle_id": String(state["battle_id"]),
			"delivery_tick": tick, "seq": int(actor["last_command_seq"]) + 1,
			"request_id": "rt09_%s_%d" % [actor_id, delivery_tick], "actor_id": actor_id,
			"source": mode, "kind": kind, "payload": payload})
	return commands


static func clear_delivered_deltas(state: Dictionary, tick: int) -> Array[WorldDelta]:
	var deltas: Array[WorldDelta] = []
	for actor_id_value in state["actors"].keys():
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		if not String(actor.get("policy_pending_kind", "")).is_empty() \
				and int(actor.get("policy_pending_delivery_tick", -1)) <= tick:
			deltas.append(_delta("actors.%s.policy_pending_kind" % actor_id, "set", ""))
			deltas.append(_delta("actors.%s.policy_pending_target_id" % actor_id, "set", ""))
			deltas.append(_delta("actors.%s.policy_pending_cell_x" % actor_id, "set", -1))
			deltas.append(_delta("actors.%s.policy_pending_cell_y" % actor_id, "set", -1))
			deltas.append(_delta("actors.%s.policy_pending_delivery_tick" % actor_id, "set", -1))
			if actor.has("policy_pending_card_instance_id"):
				deltas.append(_delta("actors.%s.policy_pending_card_instance_id" % actor_id, "set", ""))
	return deltas


static func _choose_action(observation: Dictionary, actor_id: String, mode: String,
		qinghe_card_rival: bool = false) -> Dictionary:
	if observation.is_empty():
		return {}
	var own: Dictionary = state_actor_from_observation(observation, actor_id)
	if own.is_empty():
		return {}
	if String(own["action_phase"]) != "idle" or bool(own.get("is_moving", false)) \
			or String(own.get("lightness_phase", "idle")) != "idle" \
			or bool(own.get("lightness_pending_downed", false)) \
			or int(observation["tick"]) < int(own.get("hard_cc_until_tick", 0)):
		return {}
	var order := String(own.get("party_order_kind", ""))
	if mode in ["auto", "npc"]:
		var support_choice := _prepared_self_support(observation, own)
		if not support_choice.is_empty():
			return support_choice
	if order in ["follow", "hold_cell", "withdraw"]:
		var goal := Vector2i.ZERO
		if order == "follow":
			var follower_target := _actor_by_id(observation, String(own.get("party_order_target_id", "")))
			if Spatial.lightness_enabled(observation["board"]) and bool(
					follower_target.get("spatial_pose", {}).get("airborne", false)):
				return {}
			if not follower_target.is_empty() and not bool(follower_target["is_downed"]) \
					and not bool(follower_target.get("is_escaped", false)):
				goal = Vector2i(int(follower_target["cell_x"]), int(follower_target["cell_y"]))
				var follow_distance: int = absi(goal.x - int(own["cell_x"])) + absi(goal.y - int(own["cell_y"]))
				if follow_distance > 1 or (Spatial.is_enabled(observation["board"]) and not
						Spatial.melee_contact(observation["board"], [int(own["cell_x"]), int(own["cell_y"])],
						[int(follower_target["cell_x"]), int(follower_target["cell_y"])], 1)):
					var follow_step := _move_toward_cell(observation, actor_id, goal, true)
					if follow_step.size() == 2:
						return {"kind": "move", "x": int(follow_step[0]), "y": int(follow_step[1]),
							"target_id": String(follower_target["actor_id"])}
		elif order in ["hold_cell", "withdraw"]:
			goal = Vector2i(int(own.get("party_order_cell_x", -1)), int(own.get("party_order_cell_y", -1)))
			var order_distance: int = absi(goal.x - int(own["cell_x"])) + absi(goal.y - int(own["cell_y"]))
			if order_distance > 0:
				var order_step := _move_toward_cell(observation, actor_id, goal, false)
				if order_step.size() == 2:
					return {"kind": "move", "x": int(order_step[0]), "y": int(order_step[1])}
			if order == "hold_cell" or order == "withdraw":
				return {}
	var target: Dictionary = {}
	if order == "focus_target":
		var focused := _actor_by_id(observation, String(own.get("party_order_target_id", "")))
		if not focused.is_empty() and bool(focused.get("civil_hostile", true)) and String(focused["side"]) != String(own["side"]) \
				and not bool(focused["is_downed"]) and not bool(focused.get("is_escaped", false)):
			target = focused
	elif order == "protect_unit":
		var protected := _actor_by_id(observation, String(own.get("party_order_target_id", "")))
		if not protected.is_empty() and not bool(protected["is_downed"]) \
				and not bool(protected.get("is_escaped", false)):
			target = _nearest_enemy_to_actor(observation, protected)
	var has_explicit_target := not target.is_empty()
	var target_policy_card: Dictionary = {}
	if mode in ["auto", "npc"] or qinghe_card_rival:
		target_policy_card = _prepared_target_policy_card(observation)
	var skip_target_policy_card := false
	if not target_policy_card.is_empty() and not has_explicit_target:
		var selected_target := _select_target_by_policy(observation, own,
			String(target_policy_card["target_policy"]))
		if selected_target.is_empty():
			skip_target_policy_card = true
			target = _nearest_enemy(observation, actor_id)
		else:
			target = selected_target
	elif target.is_empty():
		target = _nearest_enemy(observation, actor_id)
	if target.is_empty():
		return {}
	var dx: int = int(target["cell_x"]) - int(own["cell_x"])
	var dy: int = int(target["cell_y"]) - int(own["cell_y"])
	var distance := absi(dx) + absi(dy)
	if observation.get("npc_action_policy", "none") == "flat_roles_ready_v1" \
			and not Spatial.is_enabled(observation["board"]):
		return _choose_flat_ready_action(observation, own, target, mode, target_policy_card, skip_target_policy_card)
	if Spatial.is_enabled(observation["board"]):
		return _choose_height_action(observation, own, target, mode, qinghe_card_rival,
			target_policy_card, skip_target_policy_card)
	var action_window_delayed := int(observation["tick"]) < int(own.get("action_delay_until_tick", 0))
	if action_window_delayed and distance <= 1:
		return {}
	if not action_window_delayed and not target_policy_card.is_empty() and not skip_target_policy_card \
			and _policy_card_can_target(observation, own, target, target_policy_card):
		return {"kind": "play_prepared", "target_id": String(target["actor_id"]),
			"card_instance_id": String(target_policy_card["instance_id"])}
	if distance <= 1 and not action_window_delayed:
		if (mode == "auto" or qinghe_card_rival) and target_policy_card.is_empty():
			var card := _prepared_card_in_range(observation, distance)
			if not card.is_empty():
				return {"kind": "play_prepared", "target_id": String(target["actor_id"])}
		return {"kind": "basic_attack", "target_id": String(target["actor_id"])}
	# Wait for a committed diagonal step before selecting a path to a moving target.
	# This avoids repeated stale-cell pursuit without changing older scenario policies.
	if String(observation["board"].get("navigation_policy", "")) == "best_path_v1" \
			and absi(dx) == 1 and absi(dy) == 1 \
			and bool(target.get("is_moving", false)):
		return {}
	var destination := _approach_cell(observation, actor_id, dx, dy)
	if destination.size() == 2:
		return {"kind": "move", "x": int(destination[0]), "y": int(destination[1]),
			"target_id": String(target["actor_id"])}
	return {}


## Opted-in H0 decisions retain the canonical queue. A cooling/unaffordable head
## falls back to ordinary contact or regional movement; it grants no free window.
static func _choose_flat_ready_action(observation: Dictionary, own: Dictionary, target: Dictionary,
		mode: String, selector_card: Dictionary, skip_selector: bool) -> Dictionary:
	var card: Dictionary = selector_card if not skip_selector else {}
	if card.is_empty() and selector_card.is_empty() and mode in ["auto", "npc"]:
		var cards: Dictionary = observation["self_cards"]
		var prepared: Array = cards.get("prepared", [])
		if not prepared.is_empty():
			var instance := String(prepared[0])
			var skill_id := String(cards.get("skill_by_instance", {}).get(instance, ""))
			card = {"instance_id": instance, "skill_definition": cards.get("skill_definitions", {}).get(skill_id, {}),
				"conditions": cards.get("target_conditions_by_instance", {}).get(instance, [])}
	if not card.is_empty() and (not _height_card_ready(observation, own, card["skill_definition"]) \
			or not TargetConditionRules.matches(card.get("conditions", []), target)):
		card = {}
	var delayed := int(observation["tick"]) < int(own.get("action_delay_until_tick", 0))
	if mode == "npc" and observation.has("self_npc_role_profile"):
		return NpcRolePolicy.choose_action(observation, own, target, card, delayed)
	if not delayed and not card.is_empty() and NpcRolePolicy.flat_can_target(
			observation, own, target, card["skill_definition"]):
		return {"kind": "play_prepared", "target_id": String(target["actor_id"]),
			"card_instance_id": String(card["instance_id"])}
	var basic := {"shape": "single_adjacent", "range_cells": 1}
	if NpcRolePolicy.flat_can_target(observation, own, target, basic):
		return {} if delayed else {"kind": "basic_attack", "target_id": String(target["actor_id"])}
	var dx: int = int(target["cell_x"]) - int(own["cell_x"])
	var dy: int = int(target["cell_y"]) - int(own["cell_y"])
	var step := _approach_cell(observation, String(own["actor_id"]), dx, dy)
	return {"kind": "move", "x": int(step[0]), "y": int(step[1]), "target_id": String(target["actor_id"])} \
		if step.size() == 2 else {}


static func _prepared_self_support(observation: Dictionary, own: Dictionary) -> Dictionary:
	if observation.get("support_policy", "none") != "self_shield_v1" \
			or bool(own.get("is_guarding", false)) \
			or int(observation["tick"]) < int(own.get("guard_release_until_tick", 0)) \
			or int(observation["tick"]) < int(own.get("action_delay_until_tick", 0)):
		return {}
	var cards: Dictionary = observation.get("self_cards", {})
	var prepared: Array = cards.get("prepared", [])
	if prepared.is_empty():
		return {}
	var instance_id := String(prepared[0])
	var skill_id := String(cards.get("skill_by_instance", {}).get(instance_id, ""))
	var skill: Dictionary = cards.get("skill_definitions", {}).get(skill_id, {})
	if skill.get("action_kind", "") != "support" or skill.get("shape", "") != "self" \
			or skill.get("support_profile", {}).get("kind", "") != "self_shield" \
			or int(own.get("shield", 0)) >= int(skill["support_profile"]["amount"]) \
			or int(own.get("vitals", {}).get("qi", 0)) < int(skill.get("qi_cost", 0)):
		return {}
	if int(skill.get("cooldown_action_windows", 0)) > 0:
		var ledger: Variant = cards.get("skill_cooldown_windows", null)
		if typeof(ledger) != TYPE_ARRAY or ActionReadiness.skill_cooldown_remaining(
				{"deck_state": {"skill_cooldown_windows": ledger}}, skill_id) != 0:
			return {}
	return {"kind": "play_prepared", "target_id": String(own["actor_id"]), "card_instance_id": instance_id}


static func _prepared_target_policy_card(observation: Dictionary) -> Dictionary:
	var cards: Dictionary = observation.get("self_cards", {})
	var prepared: Array = cards.get("prepared", [])
	var policies: Dictionary = cards.get("target_policy_by_instance", {})
	var conditions_by_instance: Dictionary = cards.get("target_conditions_by_instance", {})
	if prepared.is_empty():
		return {}
	var instance_id := String(prepared[0])
	var target_policy := String(policies.get(instance_id, ""))
	if target_policy.is_empty():
		return {}
	var skill_id := String(cards.get("skill_by_instance", {}).get(instance_id, ""))
	var skill: Dictionary = cards.get("skill_definitions", {}).get(skill_id, {})
	if skill.is_empty():
		return {}
	return {"instance_id": instance_id, "target_policy": target_policy,
		"skill_definition": skill, "conditions": conditions_by_instance.get(instance_id, [])}


static func _select_target_by_policy(observation: Dictionary, source: Dictionary,
		target_policy: String) -> Dictionary:
	var best: Dictionary = {}
	var best_hp := 2147483647
	var best_distance := 2147483647
	for candidate in observation.get("actors", []):
		if not bool(candidate.get("civil_hostile", true)) or String(candidate["side"]) == String(source["side"]) or bool(candidate["is_downed"]) \
				or bool(candidate.get("lightness_pending_downed", false)) \
				or bool(candidate.get("is_escaped", false)):
			continue
		if target_policy == "priority_controller" \
				and not candidate.get("target_roles", []).has("controller"):
			continue
		var distance: int = absi(int(candidate["cell_x"]) - int(source["cell_x"])) \
			+ absi(int(candidate["cell_y"]) - int(source["cell_y"]))
		var hp := int(candidate.get("vitals", {}).get("hp", 2147483647))
		var is_better := false
		if target_policy == "lowest_hp_enemy":
			is_better = hp < best_hp or (hp == best_hp and distance < best_distance) \
				or (hp == best_hp and distance == best_distance \
					and String(candidate["actor_id"]) < String(best.get("actor_id", "~")))
		else:
			is_better = distance < best_distance or (distance == best_distance \
				and String(candidate["actor_id"]) < String(best.get("actor_id", "~")))
		if is_better:
			best = candidate
			best_hp = hp
			best_distance = distance
	return best


static func _policy_card_can_target(_observation: Dictionary, own: Dictionary,
		target: Dictionary, card: Dictionary) -> bool:
	var skill: Dictionary = card.get("skill_definition", {})
	if skill.is_empty() or String(skill.get("action_kind", "")) != "attack":
		return false
	var shape := String(skill.get("shape", ""))
	var range_cells := int(skill.get("range_cells", 0))
	if not ["single_adjacent", "adjacent_all", "line_projectile"].has(shape) \
			or range_cells < 1 or (shape == "adjacent_all" and range_cells != 1) \
			or int(own.get("vitals", {}).get("qi", 0)) < int(skill.get("qi_cost", 0)) \
			or not TargetConditionRules.matches(card.get("conditions", []), target):
		return false
	var dx: int = int(target["cell_x"]) - int(own["cell_x"])
	var dy: int = int(target["cell_y"]) - int(own["cell_y"])
	var distance: int = absi(dx) + absi(dy)
	if Spatial.is_enabled(_observation["board"]):
		return _height_card_ready(_observation, own, skill) \
			and _height_profile_can_target(_observation, own, target, skill)
	return distance > 0 and distance <= range_cells and ((dx == 0) != (dy == 0))


static func _nearest_enemy(observation: Dictionary, actor_id: String) -> Dictionary:
	var source: Dictionary = state_actor_from_observation(observation, actor_id)
	if source.is_empty():
		return {}
	return _nearest_enemy_to_actor(observation, source)


static func _nearest_enemy_to_actor(observation: Dictionary, source: Dictionary) -> Dictionary:
	var best: Dictionary = {}
	var best_distance := 2147483647
	for candidate in observation["actors"]:
		if not bool(candidate.get("civil_hostile", true)) or String(candidate["side"]) == String(source["side"]) or bool(candidate["is_downed"]) \
				or bool(candidate.get("lightness_pending_downed", false)) \
				or bool(candidate.get("is_escaped", false)):
			continue
		var distance: int = absi(int(candidate["cell_x"]) - int(source["cell_x"])) \
			+ absi(int(candidate["cell_y"]) - int(source["cell_y"]))
		if distance < best_distance or (distance == best_distance and String(candidate["actor_id"]) < String(best.get("actor_id", "~"))):
			best_distance = distance
			best = candidate
	return best


static func _actor_by_id(observation: Dictionary, actor_id: String) -> Dictionary:
	return state_actor_from_observation(observation, actor_id)


static func state_actor_from_observation(observation: Dictionary, actor_id: String) -> Dictionary:
	for actor in observation["actors"]:
		if String(actor["actor_id"]) == actor_id:
			return actor
	return {}


static func _approach_cell(observation: Dictionary, actor_id: String, dx: int, dy: int) -> Array:
	var actor: Dictionary = state_actor_from_observation(observation, actor_id)
	var target := Vector2i(int(actor["cell_x"]) + dx, int(actor["cell_y"]) + dy)
	return _move_toward_cell(observation, actor_id, target, true)


static func _move_toward_cell(observation: Dictionary, actor_id: String, target: Vector2i,
		stop_adjacent: bool) -> Array:
	var actor: Dictionary = state_actor_from_observation(observation, actor_id)
	var origin := Vector2i(int(actor["cell_x"]), int(actor["cell_y"]))
	var dx: int = target.x - origin.x
	var dy: int = target.y - origin.y
	if (not stop_adjacent and absi(dx) + absi(dy) == 0) \
			or (stop_adjacent and absi(dx) + absi(dy) <= 1 and (not Spatial.is_enabled(observation["board"])
			or Spatial.melee_contact(observation["board"], [origin.x, origin.y], [target.x, target.y], 1))):
		return []
	var board: Dictionary = observation["board"]
	var tile_metadata: Dictionary = board.get("tile_metadata", {})
	var traversal_costs: Array = tile_metadata.get("traversal_costs", [])
	if String(board.get("navigation_policy", "")) == "best_path_v1" \
			or not traversal_costs.is_empty() or board.has("movement_timing"):
		var goals: Array = []
		if stop_adjacent:
			for delta in [[-1, 0], [0, -1], [0, 1], [1, 0]]:
				var goal := [target.x + int(delta[0]), target.y + int(delta[1])]
				if GridRules.is_walkable(board, goal) \
						and _cell_unoccupied(observation["occupied_cells"], goal) \
						and _cell_unreserved(observation["reserved_cells"], goal) \
						and (not Spatial.is_enabled(board) or Spatial.melee_contact(board,
							goal, [target.x, target.y], 1)):
					goals.append(goal)
		else:
			goals.append([target.x, target.y])
		var path := GridRules.best_path(board, [origin.x, origin.y], goals,
			observation.get("occupied_cells", []), observation.get("reserved_cells", []),
			int(actor.get("move_rate_bp", 10000)))
		var positions: Array = path.get("positions", [])
		return positions[1].duplicate() if positions.size() > 1 else []
	var directions: Array[Vector2i] = []
	if dx != 0:
		directions.append(Vector2i(signi(dx), 0))
	if dy != 0:
		directions.append(Vector2i(0, signi(dy)))
	if dx == 0:
		directions.append(Vector2i.LEFT)
		directions.append(Vector2i.RIGHT)
	if dy == 0:
		directions.append(Vector2i.UP)
		directions.append(Vector2i.DOWN)
	for direction in directions:
		var candidate := origin + direction
		var cell: Array[int] = [candidate.x, candidate.y]
		if GridRules.is_walkable(observation["board"], cell) \
				and _cell_unoccupied(observation["occupied_cells"], cell) \
				and _cell_unreserved(observation["reserved_cells"], cell):
			return cell
	return []


static func _prepared_card_in_range(observation: Dictionary, distance: int) -> Dictionary:
	var cards: Dictionary = observation["self_cards"]
	var prepared: Array = cards["prepared"]
	if prepared.is_empty():
		return {}
	var instance_id := String(prepared[0])
	var skill_id := String(cards["skill_by_instance"].get(instance_id, ""))
	var raw_skill: Dictionary = cards["skill_definitions"].get(skill_id, {})
	if raw_skill.is_empty() or String(raw_skill.get("action_kind", "")) != "attack" \
			or not RtSkillDefScript.effects_are_supported(raw_skill.get("effects", [])):
		return {}
	var shape := String(raw_skill.get("shape", ""))
	var range_cells := int(raw_skill.get("range_cells", 0))
	var adjacent_all := shape == "adjacent_all" and range_cells == 1
	if (shape not in ["single_adjacent", "line_projectile"] and not adjacent_all) \
			or range_cells < distance:
		return {}
	var own := state_actor_from_observation(observation, String(observation["observer_id"]))
	if own.is_empty() or int(own["vitals"]["qi"]) < int(raw_skill.get("qi_cost", 0)):
		return {}
	return {"instance_id": instance_id}


static func _choose_height_action(observation: Dictionary, own: Dictionary, target: Dictionary,
		mode: String, qinghe_card_rival: bool, selector_card: Dictionary, skip_selector: bool) -> Dictionary:
	var card: Dictionary = selector_card if not skip_selector else {}
	if not card.is_empty() and not _height_card_ready(observation, own, card.get("skill_definition", {})):
		card = {}
	if card.is_empty() and selector_card.is_empty() and (mode in ["auto", "npc"] or qinghe_card_rival):
		var cards: Dictionary = observation["self_cards"]
		var prepared: Array = cards.get("prepared", [])
		if not prepared.is_empty():
			var instance := String(prepared[0])
			var skill_id := String(cards.get("skill_by_instance", {}).get(instance, ""))
			var skill: Dictionary = cards.get("skill_definitions", {}).get(skill_id, {})
			if _height_card_ready(observation, own, skill):
				card = {"instance_id": instance, "skill_definition": skill,
					"conditions": cards.get("target_conditions_by_instance", {}).get(instance, [])}
	var delayed := int(observation["tick"]) < int(own.get("action_delay_until_tick", 0))
	if mode == "npc" and observation.has("self_npc_role_profile"):
		var role_card: Dictionary = card if TargetConditionRules.matches(card.get("conditions", []), target) else {}
		return NpcRolePolicy.choose_action(observation, own, target, role_card, delayed)
	if not delayed and not card.is_empty() and _policy_card_can_target(observation, own, target, card):
		return {"kind": "play_prepared", "target_id": String(target["actor_id"]),
			"card_instance_id": String(card["instance_id"])}
	var basic := {"shape": "single_adjacent", "range_cells": 1, "step_contact": false}
	if _height_profile_can_target(observation, own, target, basic):
		return {} if delayed else {"kind": "basic_attack", "target_id": String(target["actor_id"])}
	# The observed body is moving on a committed arc. Do not pursue its stale
	# ground anchor or assume where an unobserved future input will place it.
	if Spatial.lightness_enabled(observation["board"]) \
			and bool(target.get("spatial_pose", {}).get("airborne", false)):
		return {}
	var approach_profile: Dictionary = basic
	if not card.is_empty() and int(own["vitals"]["qi"]) >= int(card["skill_definition"].get("qi_cost", 0)) \
			and TargetConditionRules.matches(card.get("conditions", []), target):
		approach_profile = card["skill_definition"]
	var board: Dictionary = observation["board"]
	var origin := [int(own["cell_x"]), int(own["cell_y"])]
	var goals: Array = []
	for y in int(board["height"]):
		for x in int(board["width"]):
			var goal := [x, y]
			if not GridRules.is_walkable(board, goal) \
					or (goal != origin and not _cell_unoccupied(observation["occupied_cells"], goal)) \
					or not _cell_unreserved(observation["reserved_cells"], goal):
				continue
			var proposed := own.duplicate()
			proposed["cell_x"] = x
			proposed["cell_y"] = y
			if _height_profile_can_target(observation, proposed, target, approach_profile):
				goals.append(goal)
	var path := GridRules.best_path(board, origin, goals, observation["occupied_cells"],
		observation["reserved_cells"], int(own.get("move_rate_bp", 10000)))
	var positions: Array = path.get("positions", [])
	if positions.size() > 1:
		return {"kind": "move", "x": int(positions[1][0]), "y": int(positions[1][1]),
			"target_id": String(target["actor_id"])}
	return {}


static func _height_card_ready(observation: Dictionary, own: Dictionary, skill: Dictionary) -> bool:
	if String(skill.get("action_kind", "")) != "attack" \
			or not RtSkillDefScript.effects_are_supported(skill.get("effects", [])) \
			or int(own["vitals"]["qi"]) < int(skill.get("qi_cost", 0)):
		return false
	if int(skill.get("cooldown_action_windows", 0)) <= 0:
		return true
	var ledger: Variant = observation.get("self_cards", {}).get("skill_cooldown_windows", null)
	if typeof(ledger) != TYPE_ARRAY:
		return false
	return ActionReadiness.skill_cooldown_remaining({"deck_state": {
		"skill_cooldown_windows": ledger}}, String(skill.get("id", ""))) == 0


static func _height_profile_can_target(observation: Dictionary, own: Dictionary,
		target: Dictionary, profile: Dictionary) -> bool:
	if Spatial.lightness_enabled(observation["board"]):
		var public_state := _spatial_state(observation, own)
		var from_id := String(own["actor_id"])
		var to_id := String(target["actor_id"])
		if String(profile.get("shape", "")) in ["single_adjacent", "adjacent_all"]:
			var facing: Array = []
			if String(profile.get("shape", "")) != "adjacent_all" and bool(
					target.get("spatial_pose", {}).get("airborne", false)):
				facing = [int(own.get("facing_x", 0)), int(own.get("facing_y", 0))]
			return Spatial.actor_melee_contact(public_state, from_id, to_id,
				int(profile.get("range_cells", 0)), bool(profile.get("step_contact", false)), facing)
		return String(profile.get("shape", "")) == "line_projectile" and Spatial.actor_clear_shot(
			public_state, from_id, to_id, int(profile.get("range_cells", 0)))
	var from_cell := [int(own["cell_x"]), int(own["cell_y"])]
	var to_cell := [int(target["cell_x"]), int(target["cell_y"])]
	var shape := String(profile.get("shape", ""))
	var range_cells := int(profile.get("range_cells", 0))
	if shape in ["single_adjacent", "adjacent_all"]:
		return Spatial.melee_contact(observation["board"], from_cell, to_cell, range_cells,
			bool(profile.get("step_contact", false)))
	if shape != "line_projectile":
		return false
	var aim := Spatial.aim_profile(observation["board"], from_cell, to_cell)
	if not bool(aim.get("ok", false)) or int(aim["aim_distance"]) > range_cells:
		return false
	var public_actors: Dictionary = {}
	for actor: Dictionary in observation["actors"]:
		public_actors[String(actor["actor_id"])] = actor
	return Spatial.clear_shot(observation["board"], from_cell, to_cell, String(own["side"]),
		observation["occupied_cells"], public_actors)


static func _spatial_state(observation: Dictionary, source_override: Dictionary = {}) -> Dictionary:
	var actors: Dictionary = {}
	for actor: Dictionary in observation["actors"]:
		actors[String(actor["actor_id"])] = actor
	if not source_override.is_empty():
		actors[String(source_override["actor_id"])] = source_override
	return {"board": observation["board"], "actors": actors,
		"spatial_tick": int(observation.get("spatial_tick", observation["tick"]))}


static func _cell_unoccupied(occupied_cells: Array, cell: Array) -> bool:
	var prefix := "%d,%d=" % [int(cell[0]), int(cell[1])]
	for entry_value in occupied_cells:
		if String(entry_value).begins_with(prefix):
			return false
	return true


static func _cell_unreserved(reserved_cells: Array, cell: Array) -> bool:
	var prefix := "%d,%d=" % [int(cell[0]), int(cell[1])]
	for entry_value in reserved_cells:
		if String(entry_value).begins_with(prefix):
			return false
	return true


static func _delta(path: String, operation: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": operation, "value": value,
		"source_system": "combat_rt_lab", "reason": "RT-09 bounded policy"})
