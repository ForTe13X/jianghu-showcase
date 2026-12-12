class_name RtNpcRolePolicy
extends RefCounted
## Stateless opt-in NPC position choices. Every result remains an ordinary
## six-tick delayed command authorized by the reducer. No future aim is read.

const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const Spatial = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")


static func choose_action(observation: Dictionary, own: Dictionary, target: Dictionary,
		card: Dictionary, delayed: bool) -> Dictionary:
	var profile: Dictionary = observation.get("self_npc_role_profile", {})
	if profile.is_empty() or target.is_empty():
		return {}
	var origin := [int(own["cell_x"]), int(own["cell_y"])]
	var allowed: Array = profile["allowed_cells"]
	# A moved/corrupt out-of-region body receives no fabricated teleport or
	# exception to the movement rules. Checkpoint restore pins the profile.
	if not allowed.has(origin):
		return {}
	if String(profile["policy"]) == "gatekeeper_v1":
		return _gatekeeper(observation, own, target, card, delayed, profile)
	if String(profile["policy"]) == "ranged_post_v1":
		return _ranged_post(observation, own, target, card, delayed, profile)
	return {}


static func _gatekeeper(observation: Dictionary, own: Dictionary, target: Dictionary,
		card: Dictionary, delayed: bool, profile: Dictionary) -> Dictionary:
	if not delayed and not card.is_empty() and _can_target(observation, own, target, card["skill_definition"]):
		return _play(target, card)
	var basic := {"shape": "single_adjacent", "range_cells": 1, "step_contact": false}
	if _can_target(observation, own, target, basic):
		return {} if delayed else _basic(target)
	# An airborne body is queried at its actual pose above; it is never pursued
	# from a stale ground anchor or an assumed future landing.
	if bool(target.get("spatial_pose", {}).get("airborne", false)):
		return {}
	var goals: Array = []
	for cell: Array in profile["allowed_cells"]:
		if _available(observation, own, cell) and _can_target(observation,
				_at_cell(own, cell), target, basic):
			goals.append(cell)
	var path := _region_path(observation, own, profile, goals)
	var choice := _move_from_path(path, target)
	if not choice.is_empty():
		return choice
	# No legal contact route in this post: return to the authored gate, rather
	# than chase another floor or drift into the central melee.
	return _move_from_path(_region_path(observation, own, profile, [profile["home_cell"]]), {})


static func _ranged_post(observation: Dictionary, own: Dictionary, target: Dictionary,
		card: Dictionary, delayed: bool, profile: Dictionary) -> Dictionary:
	# New source opt-in: commit an actually legal attack before changing the
	# spacing again. Minimum remains a positioning preference, not immunity
	# to taking a close shot/basic action with its ordinary real costs.
	if observation.get("npc_action_policy", "none") == "spatial_commit_v1":
		if not delayed and not card.is_empty() and _can_target(observation, own, target, card["skill_definition"]):
			return _play(target, card)
		var contact := {"shape": "single_adjacent", "range_cells": 1, "step_contact": false}
		if not delayed and _can_target(observation, own, target, contact):
			return _basic(target)
		# Neither current attack is legal. Observe the already committed
		# ordinary move finish instead of trading corners with its old cell.
		# This reads no destination as future aim and advances no action window.
		if bool(target.get("is_moving", false)):
			return {}
	var distance := _distance(own, target)
	var minimum := int(profile["min_range"])
	if not delayed and distance >= minimum and not card.is_empty() \
			and _can_target(observation, own, target, card["skill_definition"]):
		return _play(target, card)
	if bool(target.get("spatial_pose", {}).get("airborne", false)):
		# Use current legal aim, including facing, without predicting trajectory.
		if not delayed and not card.is_empty() and _can_target(observation, own, target,
				card["skill_definition"]):
			return _play(target, card)
		return {}
	# The empty/cooling queue still retains the same post. This geometric lane
	# profile grants no card, attack or free shot; it only ranks legal positions.
	var aim_profile := {"shape": "line_projectile", "range_cells": int(profile["preferred_range"])}
	if not card.is_empty() and String(card["skill_definition"].get("shape", "")) == "line_projectile":
		aim_profile = card["skill_definition"]
	var groups: Array[Dictionary] = []
	for cell: Array in profile["allowed_cells"]:
		if not _available(observation, own, cell):
			continue
		var proposed := _at_cell(own, cell)
		var score := _position_score(observation, proposed, target, aim_profile, profile)
		var group_found := false
		for group: Dictionary in groups:
			if group["score"] == score:
				group["goals"].append(cell)
				group_found = true
				break
		if not group_found:
			groups.append({"score": score, "goals": [cell]})
	groups.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return _score_less(a["score"], b["score"]))
	var current_score := _position_score(observation, own, target, aim_profile, profile)
	for group: Dictionary in groups:
		if not _score_less(group["score"], current_score):
			break
		var path := _region_path(observation, own, profile, group["goals"])
		var choice := _move_from_path(path, target)
		if not choice.is_empty():
			return choice
	# Cornered/no improved legal retreat: normal adjacent self-defense remains
	# available and advances ordinary windows. No extra dodge or free movement.
	var basic := {"shape": "single_adjacent", "range_cells": 1, "step_contact": false}
	return _basic(target) if not delayed and _can_target(observation, own, target, basic) else {}


static func _position_score(observation: Dictionary, own: Dictionary, target: Dictionary,
		attack_profile: Dictionary, role: Dictionary) -> Array:
	var distance := _distance(own, target)
	return [maxi(0, int(role["min_range"]) - distance),
		0 if _can_target(observation, own, target, attack_profile) else 1,
		absi(distance - int(role["preferred_range"]))]


static func _score_less(left: Array, right: Array) -> bool:
	for index in left.size():
		if int(left[index]) != int(right[index]):
			return int(left[index]) < int(right[index])
	return false


static func _region_path(observation: Dictionary, own: Dictionary, profile: Dictionary,
		goals: Array) -> Dictionary:
	if goals.is_empty():
		return {}
	# Mask only the read-only navigation copy: every intermediate path cell must
	# belong to the post. Original geometry remains the attack/height authority.
	var board: Dictionary = observation["board"].duplicate(true)
	var allowed: Array = profile["allowed_cells"]
	var rows: Array = []
	for y in int(board["height"]):
		var row := ""
		for x in int(board["width"]):
			row += String(board["terrain"][y]).substr(x, 1) if allowed.has([x, y]) else "#"
		rows.append(row)
	board["terrain"] = rows
	return Grid.best_path(board, [int(own["cell_x"]), int(own["cell_y"])], goals,
		observation["occupied_cells"], observation["reserved_cells"], int(own.get("move_rate_bp", 10000)))


static func _available(observation: Dictionary, own: Dictionary, cell: Array) -> bool:
	var occupant := Grid.occupant_at(observation["occupied_cells"], cell)
	var reservation := Grid.reservation_at(observation["reserved_cells"], cell)
	return (occupant.is_empty() or occupant == String(own["actor_id"])) and reservation.is_empty()


static func _can_target(observation: Dictionary, own: Dictionary, target: Dictionary,
		profile: Dictionary) -> bool:
	if observation.get("npc_action_policy", "none") == "flat_roles_ready_v1" \
			and not Spatial.is_enabled(observation["board"]):
		return flat_can_target(observation, own, target, profile)
	var actors: Dictionary = {}
	for actor: Dictionary in observation["actors"]:
		actors[String(actor["actor_id"])] = actor
	actors[String(own["actor_id"])] = own
	var state := {"board": observation["board"], "actors": actors,
		"spatial_tick": int(observation.get("spatial_tick", observation["tick"]))}
	var from_id := String(own["actor_id"])
	var to_id := String(target["actor_id"])
	if String(profile.get("shape", "")) in ["single_adjacent", "adjacent_all"]:
		var facing: Array = []
		if String(profile.get("shape", "")) != "adjacent_all" and bool(
				target.get("spatial_pose", {}).get("airborne", false)):
			facing = [int(own.get("facing_x", 0)), int(own.get("facing_y", 0))]
		return Spatial.actor_melee_contact(state, from_id, to_id, int(profile.get("range_cells", 0)),
			bool(profile.get("step_contact", false)), facing)
	return String(profile.get("shape", "")) == "line_projectile" and Spatial.actor_clear_shot(
		state, from_id, to_id, int(profile.get("range_cells", 0)))


## Public H0 geometry query for the opted-in policy. It uses current terrain and
## public occupancy, never future movement, hidden cards or a fabricated height.
static func flat_can_target(observation: Dictionary, own: Dictionary, target: Dictionary,
		profile: Dictionary) -> bool:
	var dx: int = int(target["cell_x"]) - int(own["cell_x"])
	var dy: int = int(target["cell_y"]) - int(own["cell_y"])
	var distance := absi(dx) + absi(dy)
	var shape := String(profile.get("shape", ""))
	if distance < 1 or distance > int(profile.get("range_cells", 0)) or ((dx == 0) == (dy == 0)):
		return false
	if shape in ["single_adjacent", "adjacent_all"]:
		return distance == 1
	if shape != "line_projectile":
		return false
	var step_x := signi(dx)
	var step_y := signi(dy)
	for offset in range(1, distance + 1):
		var cell := [int(own["cell_x"]) + step_x * offset, int(own["cell_y"]) + step_y * offset]
		if not Grid.is_walkable(observation["board"], cell):
			return false
		var occupant := Grid.occupant_at(observation["occupied_cells"], cell)
		if not occupant.is_empty() and occupant != String(target["actor_id"]) and occupant != String(own["actor_id"]):
			for actor: Dictionary in observation["actors"]:
				if actor["actor_id"] == occupant and actor["side"] != own["side"]:
					return false
	return true


static func _at_cell(actor: Dictionary, cell: Array) -> Dictionary:
	var result := actor.duplicate(true)
	result["cell_x"] = int(cell[0])
	result["cell_y"] = int(cell[1])
	return result


static func _distance(left: Dictionary, right: Dictionary) -> int:
	return absi(int(left["cell_x"]) - int(right["cell_x"])) \
		+ absi(int(left["cell_y"]) - int(right["cell_y"]))


static func _move_from_path(path: Dictionary, target: Dictionary) -> Dictionary:
	var positions: Array = path.get("positions", [])
	if positions.size() < 2:
		return {}
	var result := {"kind": "move", "x": int(positions[1][0]), "y": int(positions[1][1])}
	if not target.is_empty():
		result["target_id"] = String(target["actor_id"])
	return result


static func _play(target: Dictionary, card: Dictionary) -> Dictionary:
	return {"kind": "play_prepared", "target_id": String(target["actor_id"]),
		"card_instance_id": String(card["instance_id"])}


static func _basic(target: Dictionary) -> Dictionary:
	return {"kind": "basic_attack", "target_id": String(target["actor_id"])}
