extends GutTest
## AC-22: bounded, inspectable RT checkpoint payloads.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/rt18_causeway_candidate"
const SCENARIO_ID := "rt.scenario.rt12_escape_3v5"
const BATTLE_ID := "rt.battle.ac22_checkpoint_bounds"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const WorldState = preload("res://labs/skeleton_lab/game_state.gd")
const MAIN_SCENE = preload("res://labs/skeleton_lab/main.tscn")
const TEST_SAVE_ROOT := "user://test_rt_checkpoint_bounds"
var _test_save_dir := ""


func after_each() -> void:
	await get_tree().process_frame
	if not _test_save_dir.begins_with(TEST_SAVE_ROOT + "/"):
		return
	var absolute_dir := ProjectSettings.globalize_path(_test_save_dir)
	for filename in ["save.json", "save.1.json", "save.2.json", "save.tmp.json"]:
		var path := absolute_dir.path_join(filename)
		if FileAccess.file_exists(path):
			DirAccess.remove_absolute(path)
	if DirAccess.dir_exists_absolute(absolute_dir):
		DirAccess.remove_absolute(absolute_dir)
	_test_save_dir = ""


func test_evolved_eight_actor_checkpoint_round_trips_below_limit() -> void:
	var fixture := _fixture()
	if fixture.is_empty():
		return
	var state: Dictionary = fixture["state"]
	for step_index in 600:
		var commands: Array[Dictionary] = []
		if String(state["phase"]) == "draft":
			commands = _draft_commands(state, step_index)
		var stepped: Dictionary = BattleStep.step(state, commands)
		assert_true(bool(stepped.get("ok", false)), str(stepped.get("diagnostics", [])))
		if not bool(stepped.get("ok", false)):
			return
		state = stepped["state"]
		if not String(state["terminal_result"]).is_empty():
			break
	assert_eq((state["actors"] as Dictionary).size(), 8,
		"the largest measured authored encounter includes its reinforcements")
	var captured := SnapshotCodec.capture_checkpoint(state)
	assert_true(bool(captured.get("ok", false)), String(captured.get("diagnostic", "")))
	if not bool(captured.get("ok", false)):
		return
	var packed: PackedByteArray = var_to_bytes(captured["checkpoint"])
	var encoded := SnapshotCodec.encode_checkpoint(captured["checkpoint"])
	assert_gt(packed.size(), 50000, "exercise a sizeable live checkpoint, not a tiny stub")
	assert_lt(packed.size(), SnapshotCodec.CHECKPOINT_MAX_RAW_BYTES)
	assert_lt(encoded.length(), SnapshotCodec.CHECKPOINT_MAX_ENCODED_CHARS)
	var restored: Dictionary = SnapshotCodec.decode_checkpoint(encoded, fixture["content"])
	assert_true(bool(restored.get("ok", false)), String(restored.get("diagnostic", "")))
	if bool(restored.get("ok", false)):
		assert_eq(restored["state"], state)


func test_oversized_wire_is_rejected_before_base64_or_variant_parsing() -> void:
	var too_many_chars := "rtcp1:" + "A".repeat(
		SnapshotCodec.CHECKPOINT_MAX_ENCODED_CHARS - 6 + 1)
	var encoded_result: Dictionary = SnapshotCodec.inspect_checkpoint(too_many_chars)
	assert_false(bool(encoded_result.get("ok", true)))
	assert_true(String(encoded_result.get("diagnostic", "")).contains("encoded payload exceeds size limit"))
	var packed := PackedByteArray()
	packed.resize(SnapshotCodec.CHECKPOINT_MAX_RAW_BYTES + 1)
	var too_many_bytes := "rtcp1:" + Marshalls.raw_to_base64(packed)
	assert_eq(too_many_bytes.length(), SnapshotCodec.CHECKPOINT_MAX_ENCODED_CHARS,
		"one raw byte over the cap still fits the final Base64 quartet")
	var raw_result: Dictionary = SnapshotCodec.inspect_checkpoint(too_many_bytes)
	assert_false(bool(raw_result.get("ok", true)))
	assert_true(String(raw_result.get("diagnostic", "")).contains("decoded payload exceeds size limit"))


func test_encoder_refuses_a_checkpoint_larger_than_the_decoder_accepts() -> void:
	var fixture := _fixture()
	if fixture.is_empty():
		return
	var enlarged: Dictionary = (fixture["state"] as Dictionary).duplicate(true)
	enlarged["ac22_size_probe"] = "X".repeat(SnapshotCodec.CHECKPOINT_MAX_RAW_BYTES)
	var captured := SnapshotCodec.capture_checkpoint(enlarged)
	assert_true(bool(captured.get("ok", false)), String(captured.get("diagnostic", "")))
	if not bool(captured.get("ok", false)):
		return
	assert_gt(var_to_bytes(captured["checkpoint"]).size(),
		SnapshotCodec.CHECKPOINT_MAX_RAW_BYTES)
	assert_eq(SnapshotCodec.encode_checkpoint(captured["checkpoint"]), "",
		"the producer cannot emit a checkpoint the decoder would reject")


func test_object_bearing_variant_bytes_cannot_instantiate_an_object() -> void:
	var packed: PackedByteArray = var_to_bytes_with_objects(RefCounted.new())
	assert_gt(packed.size(), 4)
	var result: Dictionary = SnapshotCodec.inspect_checkpoint(
		"rtcp1:" + Marshalls.raw_to_base64(packed))
	assert_engine_error("!p_allow_objects")
	assert_false(bool(result.get("ok", true)))
	assert_true(String(result.get("diagnostic", "")).contains("payload keys are invalid"))


func test_hash_pins_content_schema_and_malformed_input_fail_explainably() -> void:
	var fixture := _fixture()
	if fixture.is_empty():
		return
	var captured := SnapshotCodec.capture_checkpoint(fixture["state"])
	assert_true(bool(captured.get("ok", false)))
	if not bool(captured.get("ok", false)):
		return
	var checkpoint: Dictionary = captured["checkpoint"]
	var pristine := checkpoint.duplicate(true)
	var valid_payload := SnapshotCodec.encode_checkpoint(checkpoint)
	assert_false(valid_payload.is_empty())
	var wrong_hash := checkpoint.duplicate(true)
	wrong_hash["state_hash"] = "0".repeat(64)
	assert_eq(SnapshotCodec.encode_checkpoint(wrong_hash), "")
	var hash_result: Dictionary = SnapshotCodec.inspect_checkpoint(_wire(wrong_hash))
	assert_false(bool(hash_result.get("ok", true)))
	assert_true(String(hash_result.get("diagnostic", "")).contains("state hash"))
	var wrong_pins := checkpoint.duplicate(true)
	wrong_pins["pins"]["content_hash"] = "0".repeat(64)
	assert_eq(SnapshotCodec.encode_checkpoint(wrong_pins), "")
	var pin_result: Dictionary = SnapshotCodec.inspect_checkpoint(_wire(wrong_pins))
	assert_false(bool(pin_result.get("ok", true)))
	assert_true(String(pin_result.get("diagnostic", "")).contains("pins"))
	var wrong_schema := checkpoint.duplicate(true)
	wrong_schema["schema_version"] = 99
	assert_eq(SnapshotCodec.encode_checkpoint(wrong_schema), "")
	var schema_result: Dictionary = SnapshotCodec.inspect_checkpoint(_wire(wrong_schema))
	assert_false(bool(schema_result.get("ok", true)))
	assert_true(String(schema_result.get("diagnostic", "")).contains("unsupported checkpoint schema"))
	var wrong_content: Dictionary = (fixture["content"] as Dictionary).duplicate()
	wrong_content["content_hash"] = "0".repeat(64)
	var content_result: Dictionary = SnapshotCodec.decode_checkpoint(valid_payload, wrong_content)
	assert_false(bool(content_result.get("ok", true)))
	assert_true(String(content_result.get("diagnostic", "")).contains("content hash"))
	var malformed: Dictionary = SnapshotCodec.inspect_checkpoint("rtcp1:AA==")
	assert_false(bool(malformed.get("ok", true)))
	assert_true(String(malformed.get("diagnostic", "")).contains("encoding is invalid"))
	assert_eq(checkpoint, pristine, "inspection must not mutate the candidate")


func test_cold_occupied_save_with_oversized_checkpoint_stays_unchanged() -> void:
	_test_save_dir = TEST_SAVE_ROOT.path_join("case_%d" % Time.get_ticks_usec())
	var state: Dictionary = WorldState.new_game(4242)
	state[WorldState.NEXT_ATTEMPT_SEQ_KEY] = 2
	var setup_snapshot := {"setup": "ac22_synthetic_occupied_slot"}
	var battle_id := "rt.battle.qinghe_sparring_000001"
	var oversized := "rtcp1:" + "A".repeat(
		SnapshotCodec.CHECKPOINT_MAX_ENCODED_CHARS - 6 + 1)
	var active := {"schema_version": WorldState.RT_ACTIVE_BATTLE_SCHEMA_VERSION,
		"battle_id": battle_id, "attempt_seq": 1, "seed": 7319,
		"context_kind": WorldState.RT_SPARRING_CONTEXT_KIND,
		"encounter_id": WorldState.RT_SPARRING_ENCOUNTER_ID,
		"participant_map": {"world_player": "player",
			"world_rival": "npc.qinghe.rival"},
		"player_actor_id": "world_player",
		"world_revision_hash": WorldState.rt_battle_world_revision_hash(state),
		"mapping_version": 30, "setup_hash": StateHash.of(setup_snapshot),
		"ruleset_id": "rt.b01.qinghe_sparring_candidate", "ruleset_version": 1,
		"content_hash": "a".repeat(64),
		"content_directory": "res://labs/combat_rt_lab/data/world_sparring_v1",
		"scenario_id": "rt.scenario.qinghe_sparring",
		"setup_snapshot": setup_snapshot, "checkpoint_payload": oversized,
		"checkpoint_seq": 0,
		"return_context": {"screen_id": "world", "tile_id": "tile.qinghe.rival_road"},
		"frozen_cost_policy": {"policy_id": WorldState.RT_SPARRING_POLICY_ID,
			"preserve_hp_loss": true, "preserve_qi_loss": true,
			"existing_injury_policy": "existing_disclosed_only",
			"new_loot": false, "assault": false, "world_death": false,
			"surrender_ends_attempt": true}}
	state[WorldState.ACTIVE_BATTLE_KEY] = active
	assert_true(WorldState.is_valid(state),
		"world save shape alone intentionally does not decode its RT checkpoint")
	if not WorldState.is_valid(state):
		return
	assert_true(SaveManager.save(_test_save_dir, state))
	var slot_path := ProjectSettings.globalize_path(_test_save_dir.path_join("save.json"))
	var before_bytes := FileAccess.get_file_as_bytes(slot_path)
	assert_gt(before_bytes.size(), 0)
	var main: SkeletonMain = MAIN_SCENE.instantiate() as SkeletonMain
	assert_not_null(main)
	if main == null:
		return
	main.set_save_dir(_test_save_dir)
	add_child_autofree(main)
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	main.call("_on_continue_requested")
	assert_push_error("尚有待结算战斗")
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	assert_eq(StateHash.of(main.game_state()), StateHash.of(state))
	var entry: Dictionary = main.call("_rt_sparring_pending_entry_context")
	assert_false(bool(entry.get("ok", true)))
	assert_true(String(entry.get("diagnostic", "")).contains(
		"encoded payload exceeds size limit"))
	var mount: Dictionary = main.call("_mount_saved_rt_sparring")
	assert_false(bool(mount.get("ok", true)))
	assert_true(String(mount.get("diagnostic", "")).contains(
		"encoded payload exceeds size limit"))
	var cold_new: SkeletonMain = MAIN_SCENE.instantiate() as SkeletonMain
	assert_not_null(cold_new)
	if cold_new != null:
		cold_new.set_save_dir(_test_save_dir)
		add_child_autofree(cold_new)
		cold_new.call("_on_new_game_requested")
		assert_push_error("存档中的实时切磋尚未结算")
		assert_eq(cold_new.current_screen_id(), SkeletonScreen.MENU)
		assert_true(cold_new.game_state().is_empty(),
			"cold New Game must not replace the occupied pending attempt")
	assert_eq(FileAccess.get_file_as_bytes(slot_path), before_bytes,
		"cold restore and New Game refusal never rotate the occupied save")
	assert_eq((main.game_state()[WorldState.ACTIVE_BATTLE_KEY] as Dictionary)[
		"checkpoint_payload"], oversized)
	assert_eq(main.game_state()[WorldState.SETTLEMENT_RECEIPTS_KEY], {})
	assert_eq(int(main.game_state()["battles_fought"]), 0)
	assert_eq(int(main.game_state()["next_seed"]), int(state["next_seed"]))


func _fixture() -> Dictionary:
	var content_value: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content_value, TYPE_DICTIONARY)
	if typeof(content_value) != TYPE_DICTIONARY:
		return {}
	var content: Dictionary = content_value
	var state_value: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 712233)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return {}
	return {"content": content, "state": state_value}


func _draft_commands(state: Dictionary, step_index: int) -> Array[Dictionary]:
	var commands: Array[Dictionary] = []
	for actor_id_value in state["draft_pending_actors"]:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var candidates: Array = actor["deck_state"]["candidates"]
		var count := mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
		commands.append({"schema_version": 1, "battle_id": state["battle_id"],
			"delivery_tick": int(state["combat_tick"]),
			"seq": int(actor["last_command_seq"]) + 1,
			"request_id": "ac22_%s_%d" % [actor_id, step_index],
			"actor_id": actor_id, "source": "session", "kind": "draft_commit",
			"payload": {"card_instance_ids": candidates.slice(0, count)}})
	return commands


func _wire(checkpoint: Dictionary) -> String:
	return "rtcp1:" + Marshalls.raw_to_base64(var_to_bytes(checkpoint))
