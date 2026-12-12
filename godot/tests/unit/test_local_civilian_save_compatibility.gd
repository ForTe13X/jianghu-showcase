extends GutTest
const World = preload("res://labs/skeleton_lab/game_state.gd")
const FIXTURE := "res://data/saves/fixtures/save_v15_local_resident_prestate.json"


func test_genuine_v15_state_migrates_without_roster_or_pending_rewrite() -> void:
	var envelope: Variant = SaveManager.read_envelope(FIXTURE)
	assert_not_null(envelope)
	if envelope == null: return
	assert_eq(envelope["save_version"], 15)
	var old: Dictionary = envelope["state"]
	assert_true(World.is_valid(old))
	var before := StateHash.of(old)
	var migrated: Variant = SaveManager.migrate(old, 15, 16, World.save_state_migrations())
	assert_not_null(migrated)
	assert_eq(StateHash.of(migrated), before)
	assert_eq(migrated["qinghe_town"]["schema_version"], 2)
	assert_eq(migrated["qinghe_town"]["life"]["residents"].size(), 4)
	assert_eq(StateHash.of(old), before)


func test_v15_envelope_cannot_claim_new_expanded_writer() -> void:
	var current := World.new_hex_game(2417)
	assert_true(World.is_valid(current))
	assert_null(SaveManager.migrate(current, 15, 16, World.save_state_migrations()))
	assert_push_error("迁移器返回非对象")


func test_core_identity_step_preserves_unknown_consumer_and_deep_copies() -> void:
	var old := {"consumer": {"pending": "opaque", "counter": 9}}
	var moved: Variant = SaveManager.migrate(old, 15, 16, SaveManager._migrations())
	assert_eq(moved, old)
	moved["consumer"]["counter"] = 11
	assert_eq(old["consumer"]["counter"], 9)
