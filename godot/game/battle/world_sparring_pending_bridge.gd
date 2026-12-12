class_name WorldSparringPendingBridge
extends RefCounted
## Content-backed RT construction and replay checks for Main's durable sparring seam.
## These checks return detached data; Main remains the only world/save writer.

const WorldState = preload("res://labs/skeleton_lab/game_state.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const ReplaySegmentVerifier = preload(
	"res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")


static func build_opening_checkpoint(plan: Dictionary, intent: Dictionary,
		world_state: Dictionary) -> Dictionary:
	var loaded := _load_pinned_content(String(intent.get("content_directory", "")),
		String(intent.get("content_hash", "")))
	if not bool(loaded.get("ok", false)):
		return loaded
	var content: Dictionary = loaded["content"]
	var snapshot_value: Variant = intent.get("setup_snapshot", null)
	if typeof(snapshot_value) != TYPE_DICTIONARY:
		return _failed("pending setup snapshot is not an object")
	var snapshot: Dictionary = snapshot_value
	if typeof(snapshot.get("mapping_version", null)) != TYPE_INT \
			or int(snapshot["mapping_version"]) != int(intent.get("mapping_version", -1)) \
			or typeof(snapshot.get("player_loadout_id", null)) != TYPE_STRING \
			or String(snapshot["player_loadout_id"]) \
				!= String(world_state.get("player", {}).get("loadout_id", "")):
		return _failed("pending setup does not match the live player build or mapping version")
	var scenario_value: Variant = snapshot.get("scenario", null)
	if typeof(scenario_value) != TYPE_DICTIONARY:
		return _failed("pending setup has no RT scenario")
	var scenario_data: Dictionary = scenario_value
	var scenario: RtScenarioDef = ScenarioDef.from_dict(scenario_data,
		content.get("rulesets", {}), content.get("decks", {}))
	if scenario == null or scenario.id != String(intent.get("scenario_id", "")) \
			or scenario.ruleset_id != String(intent.get("ruleset_id", "")) \
			or scenario.objective != "defeat" or scenario.units.size() != 2 \
			or not scenario.reinforcements.is_empty() \
			or not (content["scenarios"] as Dictionary).has(scenario.id):
		return _failed("pending setup scenario is not the pinned two-actor duel")
	var ruleset_value: Variant = (content["rulesets"] as Dictionary).get(scenario.ruleset_id, null)
	if not (ruleset_value is RtRulesetDef) \
			or int((ruleset_value as RtRulesetDef).version) \
				!= int(intent.get("ruleset_version", -1)):
		return _failed("pending setup ruleset version differs from pinned content")
	var player_unit: Dictionary = {}
	var rival_unit: Dictionary = {}
	for unit: Dictionary in scenario.units:
		if String(unit["unit_id"]) == String(intent.get("player_actor_id", "")) \
				and String(unit["side"]) == "player":
			player_unit = unit
		elif String(unit["unit_id"]) == "world_rival" and String(unit["side"]) == "enemy":
			rival_unit = unit
		else:
			return _failed("pending setup actor identity differs from the Qinghe duel")
	if player_unit.is_empty() or rival_unit.is_empty() \
			or not _player_resources_match_world(player_unit, world_state):
		return _failed("pending setup player resources differ from the frozen world")
	var begun_value: Variant = BattleFactory.begin_with_scenario(content, scenario_data,
		String(plan.get("battle_id", "")), int(plan.get("seed", -1)))
	if typeof(begun_value) != TYPE_DICTIONARY:
		return _failed("RT factory rejected the pinned opening scenario")
	var begun: Dictionary = begun_value
	var captured: Dictionary = SnapshotCodec.capture_checkpoint(begun)
	if not bool(captured.get("ok", false)):
		return _failed("RT factory opening checkpoint is invalid")
	var payload := SnapshotCodec.encode_checkpoint(captured["checkpoint"])
	if payload.is_empty():
		return _failed("RT factory opening checkpoint could not be encoded")
	return {"ok": true, "checkpoint_payload": payload,
		"state_hash": StateHash.of(begun), "diagnostic": ""}


static func verify_checkpoint_submission(active: Dictionary, serialized: String,
		segment: Variant) -> Dictionary:
	var loaded := _load_pinned_content(String(active.get("content_directory", "")),
		String(active.get("content_hash", "")))
	if not bool(loaded.get("ok", false)):
		return loaded
	var content: Dictionary = loaded["content"]
	var verified: Dictionary = ReplaySegmentVerifier.verify(
		String(active.get("checkpoint_payload", "")), content, segment)
	if not bool(verified.get("ok", false)):
		return _failed("submitted segment differs from the saved checkpoint: %s" % String(
			verified.get("diagnostic", "replay failed")))
	var restored: Dictionary = SnapshotCodec.decode_checkpoint(serialized, content)
	if not bool(restored.get("ok", false)):
		return _failed("submitted checkpoint cannot be content-restored: %s" % String(
			restored.get("diagnostic", "restore failed")))
	if String(verified.get("final_state_hash", "")) != StateHash.of(restored["state"]) \
			or verified["state"] != restored["state"]:
		return _failed("submitted checkpoint is not the reducer-replayed final state")
	return {"ok": true, "state": verified["state"],
		"state_hash": verified["final_state_hash"], "diagnostic": ""}


static func _load_pinned_content(directory: String, expected_hash: String) -> Dictionary:
	var normalized := directory.to_lower()
	if not directory.begins_with("res://labs/combat_rt_lab/data/") \
			or directory.contains("..") or normalized.contains("/fixtures/") \
			or normalized.contains("/experiments/"):
		return _failed("pending RT content path is not mountable")
	var value: Variant = ContentLoader.load_directory(directory)
	if typeof(value) != TYPE_DICTIONARY:
		return _failed("pending RT content could not be loaded")
	var content: Dictionary = value
	if String(content.get("content_hash", "")) != expected_hash:
		return _failed("pending RT content hash differs from the committed pin")
	return {"ok": true, "content": content, "diagnostic": ""}


static func _player_resources_match_world(unit: Dictionary, world_state: Dictionary) -> bool:
	var world_player_value: Variant = world_state.get("player", null)
	if typeof(world_player_value) != TYPE_DICTIONARY:
		return false
	var world_player: Dictionary = world_player_value
	var world_stats_value: Variant = world_player.get("stats", null)
	var rt_stats_value: Variant = unit.get("stats", null)
	if typeof(world_stats_value) != TYPE_DICTIONARY \
			or typeof(rt_stats_value) != TYPE_DICTIONARY:
		return false
	var world_stats: Dictionary = world_stats_value
	var rt_stats: Dictionary = rt_stats_value
	for pin: Array in [["hp", world_stats.get("hp", null)],
			["hp_max", world_player.get(WorldState.PLAYER_HP_MAX_KEY, null)],
			["qi", world_player.get(WorldState.PLAYER_CURRENT_QI_KEY, null)],
			["qi_max", world_stats.get("inner", null)]]:
		if typeof(pin[1]) != TYPE_INT or typeof(rt_stats.get(pin[0], null)) != TYPE_INT \
				or int(rt_stats[pin[0]]) != int(pin[1]):
			return false
	return true


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "diagnostic": reason}
