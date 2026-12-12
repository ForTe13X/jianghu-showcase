class_name WorldSparringOutcome
extends RefCounted

## Detached projection of a saved Qinghe sparring checkpoint. This deliberately
## grants no world-entry or settlement authority; the owning world reducer must
## perform any later commit against the frozen revision and receipt ledger.

const OUTCOME_SCHEMA_VERSION := 1
## In a two-actor defeat scenario, HitRules emits the first three outcomes;
## RtBattleStep may emit timeout or a player-command surrender. ObjectiveRules
## emits escape only for an escape objective.
const TERMINAL_RESULTS := ["player_win", "defeat", "draw", "timeout", "surrender"]
const WorldState = preload("res://labs/skeleton_lab/game_state.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")


static func project(world_state: Dictionary) -> Dictionary:
	if not WorldState.is_valid(world_state):
		return _failed("world state or pending attempt is invalid")
	var active: Dictionary = world_state[WorldState.ACTIVE_BATTLE_KEY]
	if active.is_empty():
		return _failed("no Qinghe sparring attempt is pending")
	if String(active["world_revision_hash"]) != WorldState.rt_battle_world_revision_hash(world_state):
		return _failed("pending attempt's frozen world revision changed")
	if not _content_directory_allowed(String(active["content_directory"])):
		return _failed("pending attempt content is not a mountable world bundle")
	var content_value: Variant = ContentLoader.load_directory(String(active["content_directory"]))
	if typeof(content_value) != TYPE_DICTIONARY:
		return _failed("pinned RT content could not be loaded")
	var content: Dictionary = content_value
	if String(content.get("content_hash", "")) != String(active["content_hash"]):
		return _failed("pending attempt content hash differs from loaded RT content")
	var scenario_pin := _scenario_actor_pins(active, content)
	if not bool(scenario_pin.get("ok", false)):
		return scenario_pin
	var restored := SnapshotCodec.decode_checkpoint(String(active["checkpoint_payload"]), content)
	if not bool(restored.get("ok", false)):
		return _failed("content-backed RT checkpoint restore failed: %s" % String(
			restored.get("diagnostic", "unknown restore failure")))
	var battle: Dictionary = restored["state"]
	if not _checkpoint_matches_active(battle, active, scenario_pin, content):
		return _failed("RT checkpoint differs from pending battle or participant pins")
	var result_value: Variant = battle.get("terminal_result", null)
	if typeof(result_value) != TYPE_STRING or not TERMINAL_RESULTS.has(result_value):
		return _failed("RT checkpoint has no supported terminal result")
	var projectiles_value: Variant = battle.get("projectiles", null)
	if typeof(projectiles_value) != TYPE_ARRAY or not (projectiles_value as Array).is_empty():
		return _failed("released RT projectiles must drain before outcome projection")
	var actors: Dictionary = battle["actors"]
	var player: Dictionary = actors[String(active["player_actor_id"])]
	var rival: Dictionary = actors[String(scenario_pin["rival_actor_id"])]
	if not _has_valid_resources(player) or not _has_valid_resources(rival):
		return _failed("terminal actor resources are malformed")
	if not _terminal_matches_actors(String(result_value), battle, player, rival):
		return _failed("RT terminal result disagrees with the two actor terminal facts")
	var state_hash := StateHash.of(battle)
	if state_hash.is_empty():
		return _failed("terminal RT checkpoint state is not canonical")
	var outcome := {
		"schema_version": OUTCOME_SCHEMA_VERSION,
		"candidate_only": true,
		"world_settlement_allowed": false,
		"battle_id": String(active["battle_id"]),
		"attempt_seq": int(active["attempt_seq"]),
		"seed": int(active["seed"]),
		"encounter_id": String(active["encounter_id"]),
		"world_revision_hash": String(active["world_revision_hash"]),
		"setup_hash": String(active["setup_hash"]),
		"content_hash": String(active["content_hash"]),
		"ruleset_id": String(active["ruleset_id"]),
		"ruleset_version": int(active["ruleset_version"]),
		"scenario_id": String(active["scenario_id"]),
		"checkpoint_state_hash": state_hash,
		"combat_tick": int(battle["combat_tick"]),
		"result": String(result_value),
		"world_player_id": String((active["participant_map"] as Dictionary)["world_player"]),
		"world_rival_id": String((active["participant_map"] as Dictionary)["world_rival"]),
		"player_actor_id": String(active["player_actor_id"]),
		"rival_actor_id": String(scenario_pin["rival_actor_id"]),
		"player_hp": int((player["stats"] as Dictionary)["hp"]),
		"player_hp_max": int((player["stats"] as Dictionary)["hp_max"]),
		"player_qi": int((player["stats"] as Dictionary)["qi"]),
		"player_qi_max": int((player["stats"] as Dictionary)["qi_max"]),
		"rival_hp": int((rival["stats"] as Dictionary)["hp"]),
		"rival_hp_max": int((rival["stats"] as Dictionary)["hp_max"]),
		"rival_qi": int((rival["stats"] as Dictionary)["qi"]),
		"rival_qi_max": int((rival["stats"] as Dictionary)["qi_max"]),
	}
	var outcome_hash := StateHash.of(outcome)
	if outcome_hash.is_empty():
		return _failed("projected terminal outcome is not canonical")
	outcome.make_read_only()
	return {"ok": true, "outcome": outcome, "outcome_hash": outcome_hash,
		"diagnostic": ""}


static func _scenario_actor_pins(active: Dictionary, content: Dictionary) -> Dictionary:
	var snapshot: Dictionary = active["setup_snapshot"]
	if StateHash.of(snapshot) != String(active["setup_hash"]):
		return _failed("pending setup snapshot does not match its hash")
	var scenario_data: Variant = snapshot.get("scenario", null)
	if typeof(scenario_data) != TYPE_DICTIONARY:
		return _failed("pending setup has no pinned RT scenario")
	var scenario: RtScenarioDef = ScenarioDef.from_dict(scenario_data,
		content.get("rulesets", {}), content.get("decks", {}))
	if scenario == null or scenario.id != String(active["scenario_id"]) \
			or scenario.ruleset_id != String(active["ruleset_id"]) \
			or scenario.objective != "defeat":
		return _failed("pending setup scenario differs from the loaded RT bundle pins")
	if not content["scenarios"].has(scenario.id) or scenario.units.size() != 2 \
			or not scenario.reinforcements.is_empty():
		return _failed("pending Qinghe spar must pin exactly two initial actors and no waves")
	var player_actor_id := String(active["player_actor_id"])
	var rival_actor_id := ""
	var player_found := false
	for unit: Dictionary in scenario.units:
		if String(unit["unit_id"]) == player_actor_id and String(unit["side"]) == "player":
			player_found = true
		elif String(unit["side"]) == "enemy":
			rival_actor_id = String(unit["unit_id"])
		else:
			return _failed("pending setup actor identity or side is invalid")
	if not player_found or rival_actor_id.is_empty() or rival_actor_id == player_actor_id:
		return _failed("pending setup lacks the exact player and rival actor pair")
	return {"ok": true, "rival_actor_id": rival_actor_id}


static func _checkpoint_matches_active(battle: Dictionary, active: Dictionary,
		scenario_pin: Dictionary, content: Dictionary) -> bool:
	for pair: Array in [["battle_id", "battle_id"], ["world_seed", "seed"],
			["scenario_id", "scenario_id"], ["content_hash", "content_hash"],
			["ruleset_id", "ruleset_id"], ["ruleset_version", "ruleset_version"]]:
		if not battle.has(pair[0]) or not active.has(pair[1]) \
				or StateHash.of(battle[pair[0]]) != StateHash.of(active[pair[1]]):
			return false
	if typeof(battle.get("combat_tick", null)) != TYPE_INT or int(battle["combat_tick"]) < 0:
		return false
	if typeof(battle.get("objective", null)) != TYPE_STRING \
			or String(battle["objective"]) != "defeat":
		return false
	var ruleset_value: Variant = (content["rulesets"] as Dictionary).get(
		String(active["ruleset_id"]), null)
	if not (ruleset_value is RtRulesetDef):
		return false
	var ruleset: RtRulesetDef = ruleset_value
	if typeof(battle.get("ruleset", null)) != TYPE_DICTIONARY \
			or StateHash.of(battle["ruleset"]) != StateHash.of(ruleset.to_dict()) \
			or typeof(battle.get("combat_tick_limit", null)) != TYPE_INT \
			or int(battle["combat_tick_limit"]) != ruleset.tick_rate_hz * 600:
		return false
	var actors_value: Variant = battle.get("actors", null)
	if typeof(actors_value) != TYPE_DICTIONARY or (actors_value as Dictionary).size() != 2:
		return false
	var actors: Dictionary = actors_value
	var player_actor_id := String(active["player_actor_id"])
	var rival_actor_id := String(scenario_pin["rival_actor_id"])
	if not actors.has(player_actor_id) or not actors.has(rival_actor_id):
		return false
	var player: Variant = actors[player_actor_id]
	var rival: Variant = actors[rival_actor_id]
	return typeof(player) == TYPE_DICTIONARY and typeof(rival) == TYPE_DICTIONARY \
		and String((player as Dictionary).get("side", "")) == "player" \
		and String((rival as Dictionary).get("side", "")) == "enemy"


static func _has_valid_resources(actor: Dictionary) -> bool:
	var stats_value: Variant = actor.get("stats", null)
	if typeof(stats_value) != TYPE_DICTIONARY:
		return false
	var stats: Dictionary = stats_value
	for key: String in ["hp", "hp_max", "qi", "qi_max"]:
		if typeof(stats.get(key, null)) != TYPE_INT:
			return false
	return int(stats["hp_max"]) >= 1 and int(stats["qi_max"]) >= 0 \
		and int(stats["hp"]) >= 0 and int(stats["hp"]) <= int(stats["hp_max"]) \
		and int(stats["qi"]) >= 0 and int(stats["qi"]) <= int(stats["qi_max"])


static func _terminal_matches_actors(result: String, battle: Dictionary,
		player: Dictionary, rival: Dictionary) -> bool:
	var combat_tick := int(battle["combat_tick"])
	for actor: Dictionary in [player, rival]:
		if typeof(actor.get("is_downed", null)) != TYPE_BOOL \
				or typeof(actor.get("is_escaped", null)) != TYPE_BOOL \
				or typeof(actor.get("downed_tick", null)) != TYPE_INT:
			return false
		var hp := int((actor["stats"] as Dictionary)["hp"])
		var downed_tick := int(actor["downed_tick"])
		if bool(actor["is_downed"]) != (hp == 0) \
				or bool(actor["is_escaped"]) \
				or (bool(actor["is_downed"]) and (downed_tick < 0 or downed_tick >= combat_tick)) \
				or (not bool(actor["is_downed"]) and downed_tick != -1):
			return false
	var player_downed := bool(player["is_downed"])
	var rival_downed := bool(rival["is_downed"])
	var player_downed_tick := int(player["downed_tick"])
	var rival_downed_tick := int(rival["downed_tick"])
	if result != "surrender":
		for key: String in ["terminal_surrender_actor_id", "terminal_surrender_request_id",
				"terminal_surrender_command_seq", "terminal_surrender_tick"]:
			if battle.has(key):
				return false
	match result:
		"surrender":
			for key: String in ["terminal_surrender_actor_id", "terminal_surrender_request_id"]:
				if typeof(battle.get(key, null)) != TYPE_STRING \
						or String(battle[key]).is_empty():
					return false
			for key: String in ["terminal_surrender_command_seq", "terminal_surrender_tick"]:
				if typeof(battle.get(key, null)) != TYPE_INT:
					return false
			var surrender_tick := int(battle["terminal_surrender_tick"])
			return String(battle["terminal_surrender_actor_id"]) == String(player.get("unit_id", "")) \
				and int(battle["terminal_surrender_command_seq"]) == int(player.get("last_command_seq", -1)) \
				and int(battle["terminal_surrender_command_seq"]) >= 0 \
				and surrender_tick >= 0 and surrender_tick < combat_tick \
				and (not player_downed or player_downed_tick >= surrender_tick) \
				and (not rival_downed or rival_downed_tick >= surrender_tick)
		"player_win":
			# The first terminal result persists while released projectiles drain.
			# A late rival projectile may also down the winning player.
			return rival_downed and (not player_downed \
				or player_downed_tick > rival_downed_tick)
		"defeat":
			return player_downed and (not rival_downed \
				or rival_downed_tick > player_downed_tick)
		"draw":
			return player_downed and rival_downed \
				and player_downed_tick == rival_downed_tick
		"timeout":
			var limit := int(battle["combat_tick_limit"])
			return combat_tick >= limit \
				and (not player_downed or player_downed_tick >= limit) \
				and (not rival_downed or rival_downed_tick >= limit)
	return false


static func _content_directory_allowed(path: String) -> bool:
	if not path.begins_with(ContentLoader.DATA_ROOT) or path.contains("..") \
			or path.contains("\\") or path.ends_with("/"):
		return false
	var suffix := path.trim_prefix(ContentLoader.DATA_ROOT)
	if suffix.is_empty():
		return false
	for segment: String in suffix.to_lower().split("/", false):
		if segment.is_empty() or segment == "." or segment == "fixtures" \
				or segment == "experiments":
			return false
	return true


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "outcome": {}, "outcome_hash": "", "diagnostic": reason}
