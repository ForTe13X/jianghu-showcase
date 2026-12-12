extends GutTest
## Canonical expansion and save compatibility. Synthetic active4 below proves
## structural/pin preservation only; it is not a source-authorized live checkpoint.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Rewards = preload("res://game/battle/world_encounter_reward_policy.gd")
const LifeLayout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const LifeCatalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const RichInventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Martial = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const TMP_DIR: String = "user://test_qinghe_hex_world_saves"


func after_each() -> void:
	var absolute := ProjectSettings.globalize_path(TMP_DIR)
	var directory := DirAccess.open(absolute)
	if directory == null:
		return
	for filename: String in directory.get_files():
		directory.remove(filename)
	DirAccess.remove_absolute(absolute)


func test_explicit_hex_factory_keeps_legacy_initializer_and_migration_defaults_separate() -> void:
	var legacy := World.new_game(43)
	var old_hash := StateHash.of(legacy)
	var fresh := World.new_hex_game(43)
	assert_true(World.is_valid(fresh))
	assert_eq(fresh["world"]["tiles"].size(), 19)
	assert_eq(fresh["world"]["topology_id"], WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1)
	assert_eq(fresh["world"]["region_id"], WorldQingheHexRegion.REGION_ID)
	assert_eq(fresh["player_tile"], World.WORLD_START_TILE)
	assert_eq(fresh["world_rng_cursors"], {})
	assert_eq(fresh["world"]["tiles"]["tile.qinghe.blackwind_foothill"]["bandit_activity"], 6500)
	assert_eq(StateHash.of(legacy), old_hash)
	assert_eq(legacy["world"].size(), 1)
	assert_eq(legacy["world"]["tiles"].size(), 7)
	assert_eq(World.state_defaults()["world"], World.new_game()["world"])
	for key: String in legacy:
		if key not in ["world", World.QINGHE_TOWN_KEY, World.INVENTORY_KEY]:
			assert_eq(fresh[key], legacy[key], key)
	assert_eq(legacy[World.INVENTORY_KEY], LtInventory.new_empty())
	assert_false(legacy.has(World.MARTIAL_BUILD_KEY))
	assert_eq(fresh[World.INVENTORY_KEY], RichInventory.new_empty())
	assert_eq(fresh[World.MARTIAL_BUILD_KEY], Martial.new_empty())
	var expected_keys: Array = legacy.keys()
	expected_keys.append(World.MARTIAL_BUILD_KEY)
	expected_keys.sort()
	var actual_keys: Array = fresh.keys()
	actual_keys.sort()
	assert_eq(actual_keys, expected_keys, "fresh initialization adds only the paired martial root key")
	assert_eq(legacy[World.QINGHE_TOWN_KEY], {"schema_version": 1, "a_he_tea_last_day": -1})
	assert_eq(fresh[World.QINGHE_TOWN_KEY]["schema_version"], World.QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION)
	assert_eq(fresh[World.QINGHE_TOWN_KEY]["a_he_tea_last_day"], -1)
	assert_eq(fresh[World.QINGHE_TOWN_KEY]["life"]["minute_of_day"], 480)
	var fresh_life: Dictionary = fresh[World.QINGHE_TOWN_KEY]["life"]
	assert_eq(fresh_life["schema_version"], 2)
	assert_eq((fresh_life["residents"] as Array).size(), 8)
	var resident_ids: Array = []
	for resident: Dictionary in fresh_life["residents"]:
		resident_ids.append(resident["id"])
	assert_eq(resident_ids, LifeCatalog.EXPANDED_NPC_IDS)


func test_expansion_preserves_seven_tile_facts_and_all_unrelated_ledgers_without_rng() -> void:
	var state := World.new_game(91)
	state["current_day"] = 11
	state["player"]["stats"]["hp"] = 77
	state["player"]["current_qi"] = 31
	state["coin"] = 123
	state["scavenged"]["tile.qinghe.bamboo_road"] = 8
	state["world_rng_cursors"] = {"world": "9223372036854775807", "loot": "-1948403"}
	state["world"]["tiles"]["tile.qinghe.bamboo_road"]["resource_pools"]["snake_gall"] = 2
	state["world"]["tiles"]["tile.qinghe.town"]["visibility"] = "insight"
	state["next_attempt_seq"] = 2
	state["settlement_receipts"]["rt.battle.synthetic.000001"] = {
		"schema_version": 1, "battle_id": "rt.battle.synthetic.000001", "attempt_seq": 1,
		"outcome_hash": "a".repeat(64), "settlement_policy_version": World.RT_SPARRING_POLICY_ID,
		"receipt_payload": {"fixture": "historical receipt preserved verbatim"}}
	assert_true(World.is_valid(state))
	var before := state.duplicate(true)
	var plan_v: Variant = World.plan_qinghe_hex_expansion(state)
	assert_not_null(plan_v)
	if not plan_v is Dictionary:
		return
	var plan: Dictionary = plan_v
	var candidate: Dictionary = plan["candidate_state"]
	assert_eq(plan["pre_state_hash"], StateHash.of(before))
	assert_eq(plan["region_id"], WorldQingheHexRegion.REGION_ID)
	assert_eq(state, before)
	assert_true(World.is_valid(candidate))
	assert_eq(candidate["world"]["tiles"].size(), 19)
	for key: String in before:
		if key != "world":
			assert_eq(candidate[key], before[key], key)
	for tile_id: String in WorldQingheHexRegion.LEGACY_TILE_IDS:
		var expected: Dictionary = before["world"]["tiles"][tile_id].duplicate(true)
		expected["coords"] = WorldQingheHexRegion.source_coords(tile_id)
		assert_eq(candidate["world"]["tiles"][tile_id], expected, tile_id)
	assert_eq(candidate["world"]["tiles"]["tile.qinghe.blackwind_foothill"]["bandit_activity"], 10000,
		"upgrade must preserve the player's saved hazard, not substitute fresh content")
	candidate["player"]["stats"]["hp"] = 1
	assert_eq(state, before, "candidate and source are deeply detached")


func test_hex_factory_and_travel_discover_the_actual_six_neighbors() -> void:
	var state := World.new_hex_game(43)
	var grid: WorldGrid = World.assemble_world_grid(state)
	var town: WorldTileState = World.find_tile(grid, World.WORLD_START_TILE)
	assert_eq(grid.neighbors(town.coords[0], town.coords[1]).size(), 6)
	for neighbor: WorldTileState in grid.neighbors(town.coords[0], town.coords[1]):
		assert_eq(neighbor.visibility, "rough")
	var target := "tile.qinghe.upper_west_hills"
	var offer := World.travel_offer(state, target)
	assert_eq(offer["quote"]["path"], [World.WORLD_START_TILE, target])
	var moved := World.move_to(state, target, RngService.new(43), LifeLayout.life_geometry())
	assert_true(World.is_valid(moved["state"]))
	assert_eq(moved["state"]["player_tile"], target)
	assert_eq(moved["state"]["current_day"], 2)
	assert_eq(moved["state"]["world"]["tiles"][target]["visibility"], "known")
	var moved_grid: WorldGrid = World.assemble_world_grid(moved["state"])
	var arrived: WorldTileState = World.find_tile(moved_grid, target)
	for neighbor: WorldTileState in moved_grid.neighbors(arrived.coords[0], arrived.coords[1]):
		assert_gte(WorldGrid.visibility_rank(neighbor.visibility), WorldGrid.visibility_rank("rough"))


func test_expansion_refuses_repeated_unknown_or_partial_geography() -> void:
	assert_null(World.plan_qinghe_hex_expansion(World.new_hex_game(43)))
	var legacy := World.new_game(43)
	var malformed := legacy.duplicate(true)
	malformed["world"]["tiles"].erase("tile.qinghe.bamboo_road")
	assert_null(World.plan_qinghe_hex_expansion(malformed))
	malformed = legacy.duplicate(true)
	malformed["world"]["tiles"]["tile.qinghe.bamboo_road"]["coords"] = [13, 13]
	assert_null(World.plan_qinghe_hex_expansion(malformed))
	malformed = World.new_hex_game(43)
	malformed["world"]["topology_id"] = "hex_guess"
	assert_false(World.is_valid(malformed))
	malformed = World.new_hex_game(43)
	malformed["world"]["tiles"].erase("tile.qinghe.north_woodland")
	assert_false(World.is_valid(malformed))
	malformed = World.new_hex_game(43)
	malformed["world"].erase("region_id")
	assert_false(World.is_valid(malformed))


func test_v11_to_v12_is_exact_for_historical_state_and_pending_pin() -> void:
	for state: Dictionary in [World.new_game(43), _synthetic_pending_v11()]:
		assert_true(World.is_valid(state))
		var before := state.duplicate(true)
		var hash_before := StateHash.of(state)
		var revision_before := World.rt_battle_world_revision_hash(state)
		var migrated_v: Variant = SaveManager.migrate(state, 11, 12, World.save_state_migrations())
		assert_not_null(migrated_v)
		if not migrated_v is Dictionary:
			return
		var migrated: Dictionary = migrated_v
		assert_eq(migrated, before)
		assert_eq(StateHash.of(migrated), hash_before)
		assert_eq(World.rt_battle_world_revision_hash(migrated), revision_before)
		assert_true(World.is_valid(migrated))
		migrated["world"]["tiles"]["tile.qinghe.town"]["law_heat"] = 0
		assert_eq(state, before)
	var falsely_old := World.new_hex_game(43)
	assert_null(SaveManager.migrate(falsely_old, 11, 12, World.save_state_migrations()))
	assert_push_error("historical world cannot claim hex topology")
	assert_push_error("迁移")


func test_pending_battle_expansion_is_refused_without_altering_source_or_checkpoint() -> void:
	var pending := _synthetic_pending_v11()
	assert_true(World.is_valid(pending))
	var before := pending.duplicate(true)
	assert_null(World.plan_qinghe_hex_expansion(pending))
	assert_eq(pending, before)
	var tampered := pending.duplicate(true)
	tampered["world"]["topology_id"] = WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1
	assert_false(World.is_valid(tampered), "even adding a topology key changes a pinned world")


func test_historical_v11_cold_load_preserves_exact_world_and_pending_payload() -> void:
	var historical := _synthetic_pending_v11()
	assert_true(SaveManager.save(TMP_DIR, historical, 11))
	var loaded_v: Variant = SaveManager.load_latest(TMP_DIR, World.save_state_migrations())
	assert_not_null(loaded_v)
	if not loaded_v is Dictionary:
		return
	var loaded: Dictionary = loaded_v
	assert_eq(StateHash.of(loaded), StateHash.of(historical))
	assert_eq(loaded["active_battle"], historical["active_battle"])
	assert_eq(loaded["world"], historical["world"])
	assert_true(World.is_valid(loaded))
	assert_null(World.plan_qinghe_hex_expansion(loaded))


func test_nonpending_expansion_candidate_can_compare_save_and_cold_restore() -> void:
	var legacy := World.new_game(43)
	assert_true(SaveManager.save(TMP_DIR, legacy, 11))
	var plan_v: Variant = World.plan_qinghe_hex_expansion(legacy)
	assert_not_null(plan_v)
	if not plan_v is Dictionary:
		return
	var plan: Dictionary = plan_v
	assert_true(SaveManager.save_if_latest_matches(TMP_DIR, plan["pre_state_hash"],
		plan["candidate_state"], World.save_state_migrations()))
	var restored_v: Variant = SaveManager.load_latest(TMP_DIR, World.save_state_migrations())
	assert_not_null(restored_v)
	if not restored_v is Dictionary:
		return
	var restored: Dictionary = restored_v
	assert_true(World.is_valid(restored))
	assert_eq(StateHash.of(restored), StateHash.of(plan["candidate_state"]))
	assert_eq(restored["world"]["tiles"].size(), 19)
	assert_eq(World.assemble_world_grid(restored).topology_id(), WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1)
	assert_eq(restored["world_rng_cursors"], legacy["world_rng_cursors"])
	assert_null(World.plan_qinghe_hex_expansion(restored), "cold restore cannot allocate another expansion")


func _synthetic_pending_v11() -> Dictionary:
	var state := World.new_game(43)
	state["player_tile"] = "tile.qinghe.mass_grave"
	state["next_attempt_seq"] = 2
	var identity := World.rt_ordinary_source_identity(World.RT_ORDINARY_SOURCE_ADMISSION_ID)
	var setup := {"fixture": "structural pending record; not replay provenance"}
	state["active_battle"] = {"schema_version": 4,
		"battle_id": "rt.battle.d01_mass_grave_000001", "attempt_seq": 1, "seed": 43,
		"context_kind": World.RT_ORDINARY_CONTEXT_KIND,
		"trigger_id": World.RT_ORDINARY_TRIGGER_ID, "encounter_id": World.RT_ORDINARY_ENCOUNTER_ID,
		"source_admission_id": World.RT_ORDINARY_SOURCE_ADMISSION_ID,
		"participant_map": {"player": "player", "robber_a": "npc.qinghe.grave_robber_a", "robber_b": "npc.qinghe.grave_robber_b"},
		"player_actor_id": "player", "world_revision_hash": World.rt_battle_world_revision_hash(state),
		"setup_hash": StateHash.of(setup), "setup_snapshot": setup,
		"mapping_version": identity["mapping_version"], "ruleset_id": identity["ruleset_id"],
		"ruleset_version": identity["ruleset_version"], "content_hash": "b".repeat(64),
		"content_directory": identity["content_directory"], "scenario_id": identity["scenario_ids"][0],
		"checkpoint_payload": "rtcp1:synthetic-checkpoint-preservation", "checkpoint_seq": 0,
		"return_context": {"screen_id": "world", "tile_id": "tile.qinghe.mass_grave"},
		"frozen_cost_policy": World.rt_ordinary_frozen_cost_policy(),
		"reward_snapshot": Rewards.describe(World.RT_ORDINARY_TRIGGER_ID)["reward_snapshot"]}
	return state
