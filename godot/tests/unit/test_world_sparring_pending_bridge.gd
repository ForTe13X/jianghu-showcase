extends GutTest
## The world bridge may only submit a factory opening and reducer-replayed state.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const Bridge = preload("res://game/battle/world_sparring_pending_bridge.gd")
const WorldState = preload("res://labs/skeleton_lab/game_state.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")


func test_factory_opening_pins_live_resources_and_rejects_changed_setup() -> void:
	var fixture := _fixture()
	if fixture.is_empty():
		return
	var built: Dictionary = Bridge.build_opening_checkpoint(
		fixture["plan"], fixture["intent"], fixture["world"])
	assert_true(bool(built.get("ok", false)), String(built.get("diagnostic", "")))
	if not bool(built.get("ok", false)):
		return
	var restored: Dictionary = SnapshotCodec.decode_checkpoint(
		String(built["checkpoint_payload"]), fixture["content"])
	assert_true(bool(restored.get("ok", false)), String(restored.get("diagnostic", "")))
	if not bool(restored.get("ok", false)):
		return
	var battle: Dictionary = restored["state"]
	assert_eq(int(battle["combat_tick"]), 0)
	assert_eq(String(battle["battle_id"]), String(fixture["plan"]["battle_id"]))
	assert_eq(int(battle["world_seed"]), int(fixture["plan"]["seed"]))
	assert_eq((battle["actors"] as Dictionary).size(), 2)
	assert_eq(int(battle["actors"]["world_player"]["stats"]["hp"]),
		int(fixture["world"]["player"]["stats"]["hp"]))
	assert_eq(int(battle["actors"]["world_player"]["stats"]["qi"]),
		int(fixture["world"]["player"]["current_qi"]))
	assert_eq(String(built["state_hash"]), StateHash.of(battle))

	var altered: Dictionary = (fixture["intent"] as Dictionary).duplicate(true)
	altered["setup_snapshot"]["scenario"]["units"][0]["stats"]["hp"] = 119
	var refused := Bridge.build_opening_checkpoint(fixture["plan"], altered, fixture["world"])
	assert_false(bool(refused.get("ok", true)),
		"a self-consistent dynamic setup cannot change the frozen world player's HP")
	var wrong_content: Dictionary = (fixture["intent"] as Dictionary).duplicate(true)
	wrong_content["content_hash"] = "0".repeat(64)
	assert_false(bool(Bridge.build_opening_checkpoint(
		fixture["plan"], wrong_content, fixture["world"]).get("ok", true)))


func test_submission_requires_the_reducer_result_from_the_committed_base() -> void:
	var fixture := _fixture()
	if fixture.is_empty():
		return
	var built: Dictionary = Bridge.build_opening_checkpoint(
		fixture["plan"], fixture["intent"], fixture["world"])
	assert_true(bool(built.get("ok", false)), String(built.get("diagnostic", "")))
	if not bool(built.get("ok", false)):
		return
	var opening: Dictionary = SnapshotCodec.decode_checkpoint(
		String(built["checkpoint_payload"]), fixture["content"])["state"]
	var recording := SnapshotCodec.begin(opening)
	assert_true(bool(recording.get("ok", false)))
	if not bool(recording.get("ok", false)):
		return
	var step := BattleStep.step(opening, [])
	assert_true(bool(step.get("ok", false)), str(step.get("diagnostics", [])))
	if not bool(step.get("ok", false)):
		return
	var appended := SnapshotCodec.append_step(recording["transcript"], opening, [], step)
	assert_true(bool(appended.get("ok", false)), String(appended.get("diagnostic", "")))
	if not bool(appended.get("ok", false)):
		return
	var next_state: Dictionary = step["state"]
	var captured := SnapshotCodec.capture_checkpoint(next_state)
	assert_true(bool(captured.get("ok", false)))
	if not bool(captured.get("ok", false)):
		return
	var next_payload := SnapshotCodec.encode_checkpoint(captured["checkpoint"])
	var active := {"content_directory": CONTENT_DIRECTORY,
		"content_hash": String(fixture["content"]["content_hash"]),
		"checkpoint_payload": String(built["checkpoint_payload"])}
	var accepted: Dictionary = Bridge.verify_checkpoint_submission(
		active, next_payload, appended["transcript"])
	assert_true(bool(accepted.get("ok", false)), String(accepted.get("diagnostic", "")))
	if bool(accepted.get("ok", false)):
		assert_eq(accepted["state"], next_state)
		assert_eq(String(accepted["state_hash"]), StateHash.of(next_state))

	var forged := next_state.duplicate(true)
	forged["actors"]["world_player"]["stats"]["hp"] = 119
	var forged_capture := SnapshotCodec.capture_checkpoint(forged)
	assert_true(bool(forged_capture.get("ok", false)))
	if bool(forged_capture.get("ok", false)):
		var forged_payload := SnapshotCodec.encode_checkpoint(forged_capture["checkpoint"])
		assert_true(bool(SnapshotCodec.decode_checkpoint(
			forged_payload, fixture["content"]).get("ok", false)),
			"the forged checkpoint is self-hashed and content-valid")
		assert_false(bool(Bridge.verify_checkpoint_submission(
			active, forged_payload, appended["transcript"]).get("ok", true)),
			"a valid checkpoint cannot claim a result absent from the reducer transcript")


func _fixture() -> Dictionary:
	var loaded: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if typeof(loaded) != TYPE_DICTIONARY:
		return {}
	var content: Dictionary = loaded
	var world: Dictionary = WorldState.new_game(4242)
	world["player"]["stats"]["inner"] = 10
	world["player"]["current_qi"] = 10
	assert_true(WorldState.is_valid(world))
	if not WorldState.is_valid(world):
		return {}
	var scenario: Dictionary = content["scenarios"][SCENARIO_ID].to_dict()
	var source_units: Array = scenario["units"]
	var player: Dictionary = (source_units[0] as Dictionary).duplicate(true)
	var rival: Dictionary = (source_units[2] as Dictionary).duplicate(true)
	player["unit_id"] = "world_player"
	rival["unit_id"] = "world_rival"
	player["stats"]["hp"] = int(world["player"]["stats"]["hp"])
	player["stats"]["hp_max"] = int(world["player"]["hp_max"])
	player["stats"]["qi"] = int(world["player"]["current_qi"])
	player["stats"]["qi_max"] = int(world["player"]["stats"]["inner"])
	scenario["units"] = [player, rival]
	var intent := {"content_directory": CONTENT_DIRECTORY,
		"content_hash": String(content["content_hash"]),
		"scenario_id": SCENARIO_ID,
		"ruleset_id": String(scenario["ruleset_id"]),
		"ruleset_version": 2,
		"mapping_version": 30,
		"player_actor_id": "world_player",
		"setup_snapshot": {"scenario": scenario,
			"player_loadout_id": String(world["player"]["loadout_id"]),
			"mapping_version": 30}}
	return {"world": world, "content": content, "intent": intent,
		"plan": {"battle_id": "rt.battle.qinghe_sparring_000001", "seed": 71031}}
