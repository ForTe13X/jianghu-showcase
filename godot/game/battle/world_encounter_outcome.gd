class_name WorldEncounterOutcome
extends RefCounted
## Read-only projection of a saved source-approved ordinary 1v2 checkpoint.
## Main still owns replay lineage and the compare-and-save transaction.
## Source3 uses the same no-HP-heal consequence projection after Registry has
## independently rebuilt its materialized rich content. A terminal self-hash
## alone never authorizes a durable checkpoint; Main first verifies its segment.

const OUTCOME_SCHEMA_VERSION: int = 1
const TERMINAL_RESULTS: Array[String] = ["player_win", "defeat", "draw", "timeout"]
const RESULT_MAP: Dictionary = {"player_win": "win", "defeat": "lose", "draw": "draw", "timeout": "timeout"}
const WorldState = preload("res://labs/skeleton_lab/game_state.gd")
const Registry = preload("res://game/battle/world_encounter_source_registry.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")


static func project(world_state: Dictionary) -> Dictionary:
	var prepared: Dictionary = Registry.describe_pending(world_state)
	if not bool(prepared.get("ok", false)):
		return _failed(String(prepared.get("diagnostic", "ordinary source is unavailable")))
	var active: Dictionary = world_state[WorldState.ACTIVE_BATTLE_KEY]
	var content: Dictionary = prepared["content"]
	var restored: Dictionary = Codec.decode_checkpoint(String(active["checkpoint_payload"]), content)
	if not bool(restored.get("ok", false)):
		return _failed("ordinary content-backed restore failed: %s" % restored.get("diagnostic", ""))
	var battle: Dictionary = restored["state"]
	if not _checkpoint_matches_active(battle, active, content):
		return _failed("ordinary checkpoint differs from active source identity, roster or caps")
	var result: String = String(battle.get("terminal_result", ""))
	if not TERMINAL_RESULTS.has(result):
		return _failed("ordinary checkpoint has no supported terminal result")
	if not (battle["projectiles"] as Array).is_empty():
		return _failed("ordinary released projectiles must drain before settlement")
	var actors: Dictionary = battle["actors"]
	var player: Dictionary = actors["player"]
	var enemies: Array[Dictionary] = [actors["robber_a"], actors["robber_b"]]
	if not _terminal_matches_actors(result, battle, player, enemies):
		return _failed("ordinary first terminal disagrees with final downing order")
	var source_units: Dictionary = {}
	for unit: Dictionary in active["setup_snapshot"]["scenario"]["units"]:
		source_units[String(unit["unit_id"])] = unit
	var units: Array[Dictionary] = []
	var enemy_resources: Array[Dictionary] = []
	var downed_ids: Array[String] = []
	var ids: Array = actors.keys()
	ids.sort()
	for id: String in ids:
		var actor: Dictionary = actors[id]
		var stats: Dictionary = actor["stats"]
		var opening_hp: int = int(source_units[id]["stats"]["hp"])
		var final_hp: int = int(stats["hp"])
		# Admission pins exactly the source subset without HP healing/revival.
		# Future healing admission must add a canonical cumulative-loss fact.
		if final_hp > opening_hp:
			return _failed("ordinary no-HP-heal source subset gained HP")
		units.append({"id": id, "character_id": String(active["participant_map"][id]),
			"side": String(actor["side"]), "hp": final_hp, "hp_lost": opening_hp - final_hp})
		if String(actor["side"]) == "enemy":
			enemy_resources.append({"id": id, "character_id": String(active["participant_map"][id]),
				"hp": final_hp, "hp_max": int(stats["hp_max"]), "qi": int(stats["qi"]),
				"qi_max": int(stats["qi_max"]), "downed_tick": int(actor["downed_tick"])})
			if bool(actor["is_downed"]):
				downed_ids.append(id)
	var consequence: Dictionary = {"schema_version": 1, "result": String(RESULT_MAP[result]),
		"units": units, "casualties": {"enemy": downed_ids.duplicate()}}
	var state_hash: String = StateHash.of(battle)
	if state_hash.is_empty():
		return _failed("ordinary terminal checkpoint is not canonical")
	var player_stats: Dictionary = player["stats"]
	var outcome: Dictionary = {"schema_version": OUTCOME_SCHEMA_VERSION,
		"battle_id": String(active["battle_id"]), "attempt_seq": int(active["attempt_seq"]),
		"seed": int(active["seed"]), "context_kind": WorldState.RT_ORDINARY_CONTEXT_KIND,
		"trigger_id": String(active["trigger_id"]), "encounter_id": String(active["encounter_id"]),
		"source_admission_id": String(active["source_admission_id"]),
		"world_revision_hash": String(active["world_revision_hash"]), "setup_hash": String(active["setup_hash"]),
		"content_hash": String(active["content_hash"]), "mapping_version": int(active["mapping_version"]),
		"ruleset_id": String(active["ruleset_id"]), "ruleset_version": int(active["ruleset_version"]),
		"scenario_id": String(active["scenario_id"]), "reward_snapshot": active["reward_snapshot"].duplicate(true),
		"checkpoint_state_hash": state_hash, "combat_tick": int(battle["combat_tick"]),
		"combat_tick_limit": int(battle["combat_tick_limit"]), "result": result,
		"world_result": String(RESULT_MAP[result]), "player_actor_id": "player",
		"player_hp": int(player_stats["hp"]), "player_hp_max": int(player_stats["hp_max"]),
		"player_qi": int(player_stats["qi"]), "player_qi_max": int(player_stats["qi_max"]),
		"player_downed_tick": int(player["downed_tick"]), "enemy_resources": enemy_resources,
		"downed_enemy_ids": downed_ids, "consequence": consequence}
	var outcome_hash: String = StateHash.of(outcome)
	if outcome_hash.is_empty():
		return _failed("ordinary terminal projection is not canonical")
	_freeze_tree(outcome)
	return {"ok": true, "outcome": outcome, "outcome_hash": outcome_hash,
		"consequence": outcome["consequence"], "diagnostic": ""}


static func _checkpoint_matches_active(battle: Dictionary, active: Dictionary,
		content: Dictionary) -> bool:
	for pair: Array in [["battle_id", "battle_id"], ["world_seed", "seed"], ["scenario_id", "scenario_id"],
			["content_hash", "content_hash"], ["ruleset_id", "ruleset_id"], ["ruleset_version", "ruleset_version"]]:
		if not battle.has(pair[0]) or StateHash.of(battle[pair[0]]) != StateHash.of(active[pair[1]]):
			return false
	if typeof(battle.get("combat_tick", null)) != TYPE_INT or int(battle["combat_tick"]) <= 0 \
			or String(battle.get("objective", "")) != "defeat" \
			or typeof(battle.get("projectiles", null)) != TYPE_ARRAY \
			or typeof(battle.get("actors", null)) != TYPE_DICTIONARY:
		return false
	var ruleset_v: Variant = content["rulesets"].get(String(active["ruleset_id"]), null)
	if not (ruleset_v is RtRulesetDef):
		return false
	var ruleset: RtRulesetDef = ruleset_v
	if typeof(battle.get("ruleset", null)) != TYPE_DICTIONARY \
			or StateHash.of(battle["ruleset"]) != StateHash.of(ruleset.to_dict()) \
			or typeof(battle.get("combat_tick_limit", null)) != TYPE_INT \
			or int(battle["combat_tick_limit"]) != ruleset.tick_rate_hz * 600:
		return false
	var scenario: Dictionary = active["setup_snapshot"]["scenario"]
	if String(scenario["objective"]) != "defeat" or (scenario["units"] as Array).size() != 3 \
			or not (scenario["reinforcements"] as Array).is_empty():
		return false
	var actors: Dictionary = battle["actors"]
	if actors.size() != 3:
		return false
	for unit: Dictionary in scenario["units"]:
		var id: String = String(unit["unit_id"])
		if not actors.has(id) or typeof(actors[id]) != TYPE_DICTIONARY:
			return false
		var actor: Dictionary = actors[id]
		if String(actor.get("unit_id", "")) != id or String(actor.get("side", "")) != String(unit["side"]) \
				or not _has_valid_resources(actor):
			return false
		for key: String in ["hp_max", "qi_max"]:
			if int(actor["stats"][key]) != int(unit["stats"][key]):
				return false
	var player: Dictionary = actors["player"]
	return int(player["stats"]["hp_max"]) == int(active["setup_snapshot"]["scenario"]["units"][0]["stats"]["hp_max"])


static func _has_valid_resources(actor: Dictionary) -> bool:
	if typeof(actor.get("stats", null)) != TYPE_DICTIONARY:
		return false
	var stats: Dictionary = actor["stats"]
	for key: String in ["hp", "hp_max", "qi", "qi_max"]:
		if typeof(stats.get(key, null)) != TYPE_INT:
			return false
	return int(stats["hp_max"]) >= 1 and int(stats["qi_max"]) >= 0 \
		and int(stats["hp"]) >= 0 and int(stats["hp"]) <= int(stats["hp_max"]) \
		and int(stats["qi"]) >= 0 and int(stats["qi"]) <= int(stats["qi_max"])


static func _terminal_matches_actors(result: String, battle: Dictionary,
		player: Dictionary, enemies: Array[Dictionary]) -> bool:
	var combat_tick: int = int(battle["combat_tick"])
	var all_actors: Array[Dictionary] = [player]
	all_actors.append_array(enemies)
	for actor: Dictionary in all_actors:
		if typeof(actor.get("is_downed", null)) != TYPE_BOOL \
				or typeof(actor.get("is_escaped", null)) != TYPE_BOOL \
				or typeof(actor.get("downed_tick", null)) != TYPE_INT:
			return false
		var downed: bool = bool(actor["is_downed"])
		var tick: int = int(actor["downed_tick"])
		if downed != (int(actor["stats"]["hp"]) == 0) or bool(actor["is_escaped"]) \
				or (downed and (tick < 0 or tick >= combat_tick)) or (not downed and tick != -1):
			return false
	for key: String in ["terminal_surrender_actor_id", "terminal_surrender_request_id",
			"terminal_surrender_command_seq", "terminal_surrender_tick"]:
		if battle.has(key):
			return false
	var all_enemies_downed: bool = true
	var last_enemy_tick: int = -1
	for enemy: Dictionary in enemies:
		all_enemies_downed = all_enemies_downed and bool(enemy["is_downed"])
		last_enemy_tick = maxi(last_enemy_tick, int(enemy["downed_tick"]))
	var player_downed: bool = bool(player["is_downed"])
	var player_tick: int = int(player["downed_tick"])
	match result:
		"player_win":
			return all_enemies_downed and (not player_downed or player_tick > last_enemy_tick)
		"defeat":
			return player_downed and (not all_enemies_downed or last_enemy_tick > player_tick)
		"draw":
			return all_enemies_downed and player_downed and player_tick == last_enemy_tick
		"timeout":
			var limit: int = int(battle["combat_tick_limit"])
			return combat_tick >= limit and (not player_downed or player_tick >= limit) \
				and (not all_enemies_downed or last_enemy_tick >= limit)
	return false


static func _freeze_tree(value: Variant) -> void:
	if typeof(value) == TYPE_DICTIONARY:
		for item: Variant in value.values():
			_freeze_tree(item)
		value.make_read_only()
	elif typeof(value) == TYPE_ARRAY:
		for item: Variant in value:
			_freeze_tree(item)
		value.make_read_only()


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "outcome": {}, "outcome_hash": "", "consequence": {}, "diagnostic": reason}
