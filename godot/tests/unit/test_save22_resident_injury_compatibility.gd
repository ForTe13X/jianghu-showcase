extends GutTest
## Compatibility unit cases use an immutable historical save plus a fresh public
## SourceV5/Tx-created pending image. Arranged locality is not native acquisition.
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Jobs = preload("res://labs/skeleton_lab/life/qinghe_civil_response_jobs.gd")
const Fixture = preload("res://tests/unit/lu_qing_companion_fixture.gd")
const Tx = preload("res://game/battle/local_civilian_persistent_transaction.gd")
const Hash = preload("res://core/state_hash.gd")
const OLD := "res://data/saves/fixtures/save_v18_actual_response_escape.json"
const OLD_SHA := "275a385e1b1514d40f20692f160d1538056f253310dd8460cdf85b836475eb1a"
const TEST_DIR := "user://test_save22_resident_injury_compatibility"


func before_each() -> void:
	_clear_slots()


func after_each() -> void:
	_clear_slots()


func test_core22_identity_is_opaque_detached_and_covers_the_new_step() -> void:
	assert_eq(SaveManager.CURRENT_SAVE_VERSION, 23)
	var opaque: Dictionary = {"unrelated_consumer": {"pending": "opaque", "value": 7},
		"world_rng_cursors": {"crime": "-9223372036854775808"}}
	var before: String = Hash.of(opaque)
	var moved: Variant = SaveManager.migrate(opaque, 21, 22, SaveManager._migrations())
	assert_eq(moved, opaque, "core cannot interpret or insert any injury/resource field")
	assert_eq(Hash.of(moved), before)
	moved["unrelated_consumer"]["value"] = 9
	assert_eq(opaque["unrelated_consumer"]["value"], 7)
	for step: int in range(1, 22):
		assert_true(SaveManager._migrations().has(step))
		assert_true(World.save_state_migrations().has(step))


func test_actual_historical_receipt_job_life_and_rng_migrate_without_adoption_or_file_writes() -> void:
	assert_eq(FileAccess.get_sha256(OLD), OLD_SHA)
	var envelope: Variant = SaveManager.read_envelope(OLD)
	assert_true(envelope is Dictionary)
	if not envelope is Dictionary: return
	var original: Dictionary = envelope["state"]
	assert_true(World.is_valid(original))
	var hash_before: String = Hash.of(original)
	var moved: Variant = SaveManager.migrate(original, 18, 22, World.save_state_migrations())
	assert_true(moved is Dictionary)
	if not moved is Dictionary: return
	assert_eq(moved, original)
	assert_eq(moved["world_rng_cursors"], original["world_rng_cursors"])
	assert_eq(moved["settlement_receipts"], original["settlement_receipts"])
	assert_eq(moved["qinghe_town"], original["qinghe_town"])
	assert_false(moved.has("resident_resources"))
	assert_false(moved["qinghe_town"]["life"].has("recoveries"))
	assert_eq(Hash.of(original), hash_before)
	assert_eq(FileAccess.get_sha256(OLD), OLD_SHA)


func test_save21_public_active12_loads_as22_with_exact_checkpoint_source_rng_and_slot_bytes() -> void:
	var pending: Dictionary = _pending12()
	if pending.is_empty(): return
	assert_eq(pending["active_battle"]["schema_version"], 12)
	var before: String = Hash.of(pending)
	var active: Dictionary = pending["active_battle"].duplicate(true)
	assert_true(SaveManager.save(TEST_DIR, pending, 21))
	var disk_before: Dictionary = _slot_pins()
	var loaded: Variant = SaveManager.load_latest(TEST_DIR, World.save_state_migrations())
	assert_true(loaded is Dictionary)
	if not loaded is Dictionary: return
	assert_true(World.is_valid(loaded))
	assert_eq(loaded, pending)
	assert_eq(Hash.of(loaded), before)
	assert_eq(loaded["active_battle"], active, "loading must not rewrite active12 opening/checkpoint/source pins")
	assert_eq(loaded["world_rng_cursors"], pending["world_rng_cursors"])
	assert_eq(loaded["companions"], pending["companions"])
	assert_false(loaded.has("resident_resources"))
	assert_false(loaded["qinghe_town"]["life"].has("recoveries"))
	assert_eq(_slot_pins(), disk_before, "migration/read does not rotate or upgrade bytes on disk")
	assert_eq(SaveManager.latest_readable_version(TEST_DIR), 21)
	var prepared: Dictionary = Tx.prepare(loaded, Layout.life_geometry())
	assert_true(prepared.get("ok", false), str(prepared.get("diagnostic")))
	assert_eq(Hash.of(pending), before)
	assert_eq(_slot_pins(), disk_before)
	assert_false(World.plan_enable_resident_injury(loaded, Layout.life_geometry()).get("ok", false),
		"pending preservation cannot silently become adoption")


func test_old21_consumer_step_rejects_even_empty_child_and_every_new_writer_claim() -> void:
	var state: Dictionary = _town6()
	if state.is_empty(): return
	var migrations: Dictionary = World.save_state_migrations()
	assert_true(migrations.has(21))
	if not migrations.has(21): return
	var step: Callable = migrations[21]
	var hash_before: String = Hash.of(state)
	assert_eq(step.call(state), state)
	for kind: String in ["empty_resources", "town7", "life5", "active13", "receipt12"]:
		var future: Dictionary = state.duplicate(true)
		match kind:
			"empty_resources": future["resident_resources"] = {}
			"town7": future["qinghe_town"]["schema_version"] = 7
			"life5":
				future["qinghe_town"]["life"]["schema_version"] = 5
				future["qinghe_town"]["life"]["recoveries"] = {}
			"active13": future["active_battle"] = {"schema_version": 13}
			"receipt12": future["settlement_receipts"]["rt.battle.future_claim"] = {"schema_version": 12}
		assert_null(step.call(future), "Save21 must refuse early " + kind)
	assert_eq(Hash.of(state), hash_before)


func test_explicit_current22_adoption_roundtrips_valid_resource_world_without_healing_or_reseeding() -> void:
	var state: Dictionary = _town6()
	if state.is_empty(): return
	var before: String = Hash.of(state)
	var planned: Dictionary = World.plan_enable_resident_injury(state, Layout.life_geometry())
	assert_true(planned.get("ok", false), str(planned.get("diagnostic")))
	if not planned.get("ok", false): return
	var current: Dictionary = planned["candidate_state"]
	assert_true(World.is_valid(current))
	assert_true(World.validate_resident_injury_town(current, Layout.life_geometry()))
	assert_eq(current["qinghe_town"]["schema_version"], 7)
	assert_eq(current["qinghe_town"]["life"]["schema_version"], 5)
	assert_eq(current["qinghe_town"]["life"]["recoveries"], {})
	assert_eq(current["resident_resources"]["residents"].size(), 7)
	assert_false(current["resident_resources"]["residents"].has("npc.qinghe.lu_qing"))
	assert_eq(current["companions"], state["companions"])
	assert_eq(current["world_rng_cursors"], state["world_rng_cursors"])
	assert_eq(Hash.of(state), before)
	assert_true(SaveManager.save(TEST_DIR, current))
	var envelope: Variant = SaveManager.read_envelope(TEST_DIR.path_join("save.json"))
	assert_true(envelope is Dictionary)
	if not envelope is Dictionary: return
	assert_eq(envelope["save_version"], 23)
	var pins: Dictionary = _slot_pins()
	var loaded: Variant = SaveManager.load_latest(TEST_DIR, World.save_state_migrations())
	assert_eq(loaded, current)
	assert_true(World.is_valid(loaded))
	assert_eq(_slot_pins(), pins)


func _town6() -> Dictionary:
	var plan: Dictionary = World.plan_enable_lu_qing_companion(Fixture.town5(), Layout.life_geometry())
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	return plan.get("candidate_state", {})


func _pending12() -> Dictionary:
	var state: Dictionary = _town6()
	if state.is_empty(): return {}
	var pose: Dictionary = state["qinghe_town"]["player_local_pose"]
	var address: Dictionary = Jobs.pose_address(pose)
	var binding: Dictionary = {"schema_version": 2, "target_id": "npc.qinghe.lu_qing",
		"site_id": address["site_id"], "floor_id": address["floor_id"], "player_source_cell": address["cell"].duplicate()}
	var plan: Dictionary = Tx.begin(state, Layout.life_geometry(), binding, pose, "local")
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	return plan.get("candidate_state", {})


func _slot_pins() -> Dictionary:
	var pins: Dictionary = {}
	for name: String in ["save.json", "save.1.json", "save.2.json"]:
		var path: String = TEST_DIR.path_join(name)
		if FileAccess.file_exists(path): pins[name] = FileAccess.get_sha256(path)
	return pins


func _clear_slots() -> void:
	for name: String in ["save.json", "save.1.json", "save.2.json", "save.tmp.json"]:
		var path: String = TEST_DIR.path_join(name)
		if FileAccess.file_exists(path): DirAccess.remove_absolute(path)
	if DirAccess.dir_exists_absolute(TEST_DIR): DirAccess.remove_absolute(TEST_DIR)
