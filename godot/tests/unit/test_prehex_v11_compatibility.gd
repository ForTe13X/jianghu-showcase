extends GutTest
## Authentic old-writer slot bytes with disclosed initialization preplacement.
## Migration/restore checks establish exact compatibility and source recovery;
## they do not claim a paid journey, terminal fight or human-controller playtest.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const MAIN_SCENE = preload("res://labs/skeleton_lab/main.tscn")
const Registry = preload("res://game/battle/world_encounter_source_registry.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const FRESH_PATH: String = "res://data/saves/fixtures/save_v11_pre_hex_new_game43.json"
const PENDING_PATH: String = "res://data/saves/fixtures/save_v11_pre_hex_d01_active4.json"
const FRESH_SHA: String = "747f24486e12c58b6e285c303dbb8e80f4aad32fed974fe9ab5383d32a4a5830"
const PENDING_SHA: String = "1f9eca058e83b1356526075ee8bbbb2e2546900fe05aad733f9abd6d7996842c"
const FRESH_STATE_HASH: String = "88dab0cb0277743cb94369970c5299ccdeb45330b66bfbd760da57ab7dc79967"
const PENDING_STATE_HASH: String = "d3368f45af19ae1c7eb8b5f33d74c04011ed4ccbc51c54b8b25e4026a66dcd30"
const CHECKPOINT_SHA: String = "b44fc8520d72d03eff0bb712124b92559db8d8bd291a17afe8caca8c55d108db"
const REVISION_HASH: String = "198475431777e96480e04d0f034c11fc0913574b5f0e0603ca63a5d2b4c6b10f"
const TMP_DIR: String = "user://test_prehex_v11_compatibility"


func before_each() -> void:
	_wipe_slots()


func after_each() -> void:
	await get_tree().process_frame
	_wipe_slots()


func test_actual_old_writer_fixtures_bind_source_files_state_and_checkpoint_pins() -> void:
	assert_eq(FileAccess.get_sha256(FRESH_PATH), FRESH_SHA)
	assert_eq(FileAccess.get_sha256(PENDING_PATH), PENDING_SHA)
	var provenance_v: Variant = JSON.parse_string(FileAccess.get_file_as_string(
		"res://data/saves/fixtures/save_v11_pre_hex.provenance.json"))
	assert_true(provenance_v is Dictionary)
	if not provenance_v is Dictionary:
		return
	var provenance: Dictionary = provenance_v
	assert_true(provenance["ok"])
	assert_eq(int(provenance["save_version"]), 11)
	assert_eq(provenance["source_hashes"]["res://core/save_manager.gd"],
		"c2f06e20379ffeed30388447be277ca34e32d29d67b44d537e20bc25ca7f5e82")
	assert_eq(provenance["source_hashes"]["res://labs/skeleton_lab/game_state.gd"],
		"566762cf72f092c8c53b34ffb7d21c38d403455290829bcc715b5998026f8f92")
	assert_eq(provenance["source_hashes"]["res://labs/skeleton_lab/main.gd"],
		"dc80b39bb821501f8243e2957aa71006199745309e4dde2970e93442bf826e20")
	var pending := _fixture(PENDING_PATH)
	assert_eq(StateHash.of(pending), PENDING_STATE_HASH)
	assert_eq(pending["active_battle"]["world_revision_hash"], REVISION_HASH)
	assert_eq(String(pending["active_battle"]["checkpoint_payload"]).sha256_text(), CHECKPOINT_SHA)
	assert_eq(pending["active_battle"]["source_admission_id"], "d01_mass_grave_source_v2")
	assert_eq(pending["active_battle"]["checkpoint_seq"], 0)


func test_v11_to_v12_migrates_both_authentic_images_without_changing_any_state_byte() -> void:
	for path: String in [FRESH_PATH, PENDING_PATH]:
		var source := _fixture(path)
		var before := source.duplicate(true)
		var expected_hash := FRESH_STATE_HASH if path == FRESH_PATH else PENDING_STATE_HASH
		var migrated_v: Variant = SaveManager.migrate(source, 11, 12, World.save_state_migrations())
		assert_not_null(migrated_v)
		if not migrated_v is Dictionary:
			return
		var migrated: Dictionary = migrated_v
		assert_eq(migrated, before)
		assert_eq(StateHash.of(migrated), expected_hash)
		assert_eq(World.rt_battle_world_revision_hash(migrated), World.rt_battle_world_revision_hash(before))
		assert_eq(migrated["world"]["tiles"].size(), 7)
		assert_false(migrated["world"].has("topology_id"))
		assert_false(migrated["world"].has("region_id"))
		assert_eq(migrated["world_rng_cursors"], before["world_rng_cursors"])
		assert_true(World.is_valid(migrated))
		migrated["player"]["current_qi"] = 1
		assert_eq(source, before, "identity migration remains deeply detached")
	assert_eq(FileAccess.get_sha256(FRESH_PATH), FRESH_SHA)
	assert_eq(FileAccess.get_sha256(PENDING_PATH), PENDING_SHA)


func test_authentic_v11_slots_cold_load_exactly_without_rewriting_disk_or_expanding_world() -> void:
	for path: String in [FRESH_PATH, PENDING_PATH]:
		_wipe_slots()
		_install_slot(path)
		var bytes_before := FileAccess.get_file_as_bytes(TMP_DIR.path_join("save.json"))
		var source := _fixture(path)
		var loaded_v: Variant = SaveManager.load_latest(TMP_DIR, World.save_state_migrations())
		assert_not_null(loaded_v)
		if not loaded_v is Dictionary:
			return
		var loaded: Dictionary = loaded_v
		assert_eq(StateHash.of(loaded), StateHash.of(source))
		assert_eq(loaded, source)
		assert_eq(FileAccess.get_file_as_bytes(TMP_DIR.path_join("save.json")), bytes_before,
			"load-side migration never writes or rotates the authentic old slot")
		assert_false(FileAccess.file_exists(TMP_DIR.path_join("save.1.json")))
		assert_eq(loaded["world"]["tiles"].size(), 7)
		if path == FRESH_PATH:
			var expansion_v: Variant = World.plan_qinghe_hex_expansion(loaded)
			assert_true(expansion_v is Dictionary, "fresh compatibility may expand in a separate transaction")
			if expansion_v is Dictionary:
				assert_eq(expansion_v["candidate_state"]["world"]["tiles"].size(), 19)
				assert_eq(expansion_v["pre_state_hash"], FRESH_STATE_HASH)
		else:
			assert_null(World.plan_qinghe_hex_expansion(loaded))


func test_actual_old_active4_recovers_materialized_source_and_exact_opening_checkpoint() -> void:
	var source := _fixture(PENDING_PATH)
	var migrated_v: Variant = SaveManager.migrate(source, 11, 12, World.save_state_migrations())
	assert_true(migrated_v is Dictionary)
	if not migrated_v is Dictionary:
		return
	var migrated: Dictionary = migrated_v
	var prepared: Dictionary = Registry.prepare_pending_content(migrated)
	assert_true(prepared.get("ok", false), prepared.get("diagnostic", ""))
	if not bool(prepared.get("ok", false)):
		return
	assert_true(Registry.can_offer_resume(migrated))
	var active: Dictionary = migrated["active_battle"]
	var decoded: Dictionary = Codec.decode_checkpoint(active["checkpoint_payload"], prepared["content"])
	assert_true(decoded.get("ok", false), decoded.get("diagnostic", ""))
	if not bool(decoded.get("ok", false)):
		return
	var battle: Dictionary = decoded["state"]
	assert_eq(battle["battle_id"], active["battle_id"])
	assert_eq(battle["combat_tick"], 0)
	assert_eq(battle["terminal_result"], "")
	assert_eq(battle["actors"].size(), 3)
	assert_eq(battle["actors"]["player"]["stats"]["hp"], migrated["player"]["stats"]["hp"])
	assert_eq(battle["actors"]["player"]["stats"]["qi"], migrated["player"]["current_qi"])
	assert_eq(StateHash.of(migrated), PENDING_STATE_HASH)
	assert_eq(active["world_revision_hash"], REVISION_HASH)
	assert_eq(String(active["checkpoint_payload"]).sha256_text(), CHECKPOINT_SHA)


func test_authentic_v11_pending_continue_holds_then_real_resume_keeps_seven_cell_world() -> void:
	_install_slot(PENDING_PATH)
	var source := _fixture(PENDING_PATH)
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TMP_DIR)
	main.set_run_seed(43)
	add_child_autofree(main)
	main.call("_on_continue_requested")
	assert_push_error("实时切磋尚有待结算战斗")
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	assert_eq(StateHash.of(main.game_state()), PENDING_STATE_HASH)
	assert_eq(main.game_state(), source)
	var mounted: Dictionary = main.call("_mount_saved_rt_sparring")
	assert_true(mounted.get("ok", false), mounted.get("diagnostic", ""))
	if not bool(mounted.get("ok", false)):
		return
	var session := main.mounted_rt_session()
	assert_not_null(session)
	if session == null:
		return
	session.set_process(false)
	session.set_physics_process(false)
	assert_eq(main.current_screen_id(), "rt_pending")
	assert_eq(session.state["combat_tick"], 0)
	assert_eq(session.state["battle_id"], source["active_battle"]["battle_id"])
	assert_eq(main.game_state()["world"], source["world"])
	assert_eq(main.game_state()["active_battle"]["world_revision_hash"], REVISION_HASH)
	assert_eq(main.game_state()["world_rng_cursors"], source["world_rng_cursors"])
	assert_false(main.game_state()["world"].has("topology_id"))
	assert_eq(main.game_state()["world"]["tiles"].size(), 7)


func _fixture(path: String) -> Dictionary:
	var envelope_v: Variant = SaveManager.read_envelope(path)
	assert_true(envelope_v is Dictionary, path)
	if not envelope_v is Dictionary:
		return {}
	var envelope: Dictionary = envelope_v
	assert_eq(envelope["save_version"], 11)
	return envelope["state"]


func _install_slot(path: String) -> void:
	assert_eq(DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(TMP_DIR)), OK)
	var file := FileAccess.open(TMP_DIR.path_join("save.json"), FileAccess.WRITE)
	assert_not_null(file)
	if file == null:
		return
	file.store_buffer(FileAccess.get_file_as_bytes(path))
	file.close()


func _wipe_slots() -> void:
	var path := ProjectSettings.globalize_path(TMP_DIR)
	if not path.replace("\\", "/").ends_with("/test_prehex_v11_compatibility"):
		return
	var directory := DirAccess.open(path)
	if directory == null:
		return
	for filename: String in directory.get_files():
		directory.remove(filename)
	DirAccess.remove_absolute(path)
