extends GutTest
## Real catalogs and public inventory plans. The ordinary terminal fixture below
## deliberately constructs terminal arithmetic; it is NOT replay/input evidence.

const Compat = preload("res://game/build/ownership_catalog_compatibility.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const CatalogV2 = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const Study = preload("res://labs/loot_lab/inventory_study_v2.gd")
const Martial = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const MartialCatalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const Legacy = preload("res://game/build/rich_legacy_battle_adapter.gd")
const Encounter = preload("res://labs/skeleton_lab/world_encounter.gd")
const V3 = preload("res://game/battle/d01_world_encounter_source_admission_v3.gd")
const Registry = preload("res://game/battle/world_encounter_source_registry.gd")
const Settlement = preload("res://game/battle/d01_rich_settlement_candidate.gd")
const Civil = preload("res://game/battle/local_civilian_source_v1.gd")
const Profession = preload("res://game/battle/local_civilian_source_v2.gd")
const CivilTx = preload("res://game/battle/local_civilian_battle_transaction.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const LifeCatalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Rewards = preload("res://game/battle/world_encounter_reward_policy.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const BattleReducer = preload("res://labs/combat_rt_lab/runtime/rt_battle_reducer.gd")
const Core = preload("res://core/reducer.gd")
const F = preload("res://tests/unit/rich_build/support_fixture.gd")
const OLD_SAVE := "res://data/saves/fixtures/save_v16_local_civilian_active6.json"
const OLD_SHA := "70a4702314238f35049e8c531ab122df1aac943fc5f09366e7b112dab9db509f"


func _facts(state: Dictionary, studied: bool) -> Dictionary:
	var catalog := CatalogV2.load_v2()
	var grant := Ledger.plan_grant(state[World.INVENTORY_KEY], [{"definition_id": CatalogV2.MANUAL_ID, "quantity": 1, "fixed_option_id": ""}],
		{"kind": "test_fixture", "source_id": "test.ownership_compatibility", "transaction_id": "test.manual.fixture"}, catalog["item_defs"], catalog["affix_defs"])
	assert_true(grant.get("ok", false), str(grant.get("diagnostic")))
	if not grant.get("ok", false): return {}
	var inventory: Dictionary = grant["inventory_after"]
	if studied:
		var learned := Study.plan_study_once(inventory, CatalogV2.MANUAL_ID, catalog)
		assert_true(learned.get("ok", false), str(learned.get("diagnostic")))
		if not learned.get("ok", false): return {}
		inventory = learned["inventory_after"]
	var after: Dictionary = Core.apply_with_dictionary_transitions(state, [], [
		{"target_path": "", "key": World.INVENTORY_KEY, "expected": state[World.INVENTORY_KEY], "value": inventory}])
	assert_true(World.is_valid(after))
	return after


func _grave(state: Dictionary) -> Dictionary:
	return Core.apply(state, [WorldDelta.from_dict({"target_path": "player_tile", "op": "set", "value": "tile.qinghe.mass_grave", "source_system": "test.ownership_compatibility"})])


func _binding(world: Dictionary) -> Dictionary:
	var rows := Life.projection(world[World.QINGHE_TOWN_KEY]["life"])
	var context := LifeCatalog.compile_geometry(Layout.life_geometry())
	for resident: Dictionary in rows:
		if resident["id"] != "npc.qinghe.lin_wan": continue
		for direction: Array in [[-1, 0], [1, 0], [0, -1], [0, 1]]:
			var cell := [resident["cell"][0] + direction[0], resident["cell"][1] + direction[1]]
			if not context.address_valid({"site_id": resident["site_id"], "floor_id": resident["floor_id"], "cell": cell}): continue
			var occupied := false
			for other: Dictionary in rows:
				if other["site_id"] == resident["site_id"] and other["floor_id"] == resident["floor_id"] and other["cell"] == cell: occupied = true
			if not occupied: return {"schema_version": 2, "target_id": resident["id"], "site_id": resident["site_id"], "floor_id": resident["floor_id"], "player_source_cell": cell}
	return {}


func _begin(source: Dictionary) -> Dictionary:
	var admitted := Registry.plan_start(source)
	assert_true(admitted["ok"], str(admitted.get("diagnostic")))
	if not admitted["ok"]: return {}
	var request: Dictionary = admitted["request"]
	var seq: int = source[World.NEXT_ATTEMPT_SEQ_KEY]
	var battle_id := "rt.battle.d01_mass_grave_%06d" % seq
	var rng := RngService.new(World.run_seed(source))
	rng.restore_cursors(World.decode_rng_cursors(source[World.RNG_CURSORS_KEY]))
	var seed: int = rng.stream("battle").next_int(0, 2147483647)
	var opening := Registry.build_opening(source, request, battle_id, seed)
	assert_true(opening["ok"], str(opening.get("diagnostic")))
	if not opening["ok"]: return {}
	var cursors := World.encode_rng_cursors(rng.snapshot_cursors())
	var frozen := source.duplicate(true)
	frozen[World.RNG_CURSORS_KEY] = cursors
	var active := {"schema_version": World.RT_ORDINARY_ACTIVE_BATTLE_SCHEMA_VERSION, "battle_id": battle_id,
		"attempt_seq": seq, "seed": seed, "source_admission_id": request["source_admission_id"],
		"world_revision_hash": World.rt_battle_world_revision_hash(frozen), "setup_hash": admitted["setup_hash"],
		"checkpoint_payload": opening["checkpoint_payload"], "checkpoint_seq": 0,
		"reward_snapshot": Rewards.describe(World.RT_ORDINARY_TRIGGER_ID)["reward_snapshot"], "frozen_cost_policy": World.rt_ordinary_frozen_cost_policy()}
	for key: String in ["context_kind", "trigger_id", "encounter_id", "participant_map", "player_actor_id", "mapping_version",
			"ruleset_id", "ruleset_version", "content_hash", "content_directory", "scenario_id", "setup_snapshot", "return_context"]:
		active[key] = request[key].duplicate(true) if request[key] is Dictionary else request[key]
	var pending: Dictionary = Core.apply_with_dictionary_transitions(source, [WorldDelta.from_dict({"target_path": World.NEXT_ATTEMPT_SEQ_KEY,
		"op": "add", "value": 1, "source_system": "test.ownership_compatibility"})], [
		{"target_path": "", "key": World.ACTIVE_BATTLE_KEY, "expected": {}, "value": active},
		{"target_path": "", "key": World.RNG_CURSORS_KEY, "expected": source[World.RNG_CURSORS_KEY], "value": cursors}])
	assert_true(World.is_valid(pending))
	return pending


func _checkpoint(world: Dictionary, state: Dictionary) -> Dictionary:
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured["ok"], str(captured.get("diagnostic", "")))
	if not captured["ok"]: return {}
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	assert_false(payload.is_empty())
	var after: Variant = Core.apply(world, [
		WorldDelta.from_dict({"target_path": "active_battle.checkpoint_payload", "op": "set", "value": payload,
			"source_system": "test.d01.rich"}),
		WorldDelta.from_dict({"target_path": "active_battle.checkpoint_seq", "op": "add", "value": 1,
			"source_system": "test.d01.rich"})])
	assert_true(after is Dictionary and World.is_valid(after))
	return after if after is Dictionary else {}


func _terminal(world: Dictionary, result: String = "player_win") -> Dictionary:
	var prepared := Registry.describe_pending(world)
	assert_true(prepared["ok"], str(prepared.get("diagnostic", "")))
	if not prepared["ok"]: return {}
	var restored := Codec.decode_checkpoint(world[World.ACTIVE_BATTLE_KEY]["checkpoint_payload"], prepared["content"])
	assert_true(restored["ok"])
	if not restored["ok"]: return {}
	var state: Dictionary = restored["state"].duplicate(true)
	# Use the actual public draft step to establish prepared/deck/action ledgers.
	# Terminal time/resources below remain explicitly synthetic arithmetic data;
	# production must instead accept a host-replayed segment and checkpoint CAS.
	var commands: Array[Dictionary] = []
	for actor_id: String in state["draft_pending_actors"]:
		var offers: Array = state["actors"][actor_id]["deck_state"]["candidates"]
		commands.append(F.command(state, "draft_commit", {"card_instance_ids": offers.slice(0, 3)}, actor_id))
	var drafted := Step.step(state, commands)
	assert_true(drafted["ok"], str(drafted.get("diagnostics", [])))
	if not drafted["ok"]: return {}
	state = drafted["state"]
	assert_eq(state["phase"], "action")
	assert_eq(state["draft_pending_actors"], [])
	state["combat_tick"] = state["combat_tick_limit"] if result == "timeout" else 30
	if state.has("spatial_tick"):
		state["spatial_tick"] = int(state["combat_tick"]) - 1
	state["terminal_result"] = result
	state["projectiles"] = []
	state["actors"]["player"]["stats"]["hp"] = maxi(1, state["actors"]["player"]["stats"]["hp"] - 7)
	state["actors"]["player"]["stats"]["qi"] = maxi(0, state["actors"]["player"]["stats"]["qi"] - 11)
	var downed: Array[String] = []
	if result in ["defeat", "draw"]:
		downed.append("player")
	if result in ["player_win", "draw"]:
		downed.append_array(["robber_a", "robber_b"])
	for actor_id: String in downed:
		# Public reducer owns action/support cancellation, HP/downed facts and
		# movement reservations; never construct only half of a downed actor.
		var reduced := BattleReducer.down_actor(state, actor_id, 29)
		assert_true(reduced.get("state") is Dictionary)
		if not reduced.get("state") is Dictionary: return {}
		state = reduced["state"]
	return {"world": _checkpoint(world, state), "state": state, "content": prepared["content"]}


func test_no_new_fact_returns_exact_actual_v1_catalog_without_touching_inventory() -> void:
	var world := World.new_hex_game(91)
	var before := world.duplicate(true)
	var old := Catalog.load()
	var actual := Compat.load_for_inventory(world[World.INVENTORY_KEY])
	assert_true(actual["ok"])
	assert_eq(actual["content_hash"], old["content_hash"])
	assert_eq(actual["item_defs"].keys(), old["item_defs"].keys())
	for id: String in old["item_defs"]: assert_eq(actual["item_defs"][id].to_dict(), old["item_defs"][id].to_dict())
	assert_eq(world, before)
	assert_false(Compat.load_for_inventory({})["ok"])


func test_manual_positive_zero_tombstone_and_knowledge_select_complete_real_v2() -> void:
	for studied: bool in [false, true]:
		var world := _facts(World.new_hex_game(91), studied)
		var before := world.duplicate(true)
		var actual := Compat.load_for_inventory(world[World.INVENTORY_KEY])
		assert_eq(actual["content_hash"], CatalogV2.load_v2()["content_hash"])
		assert_ne(actual["content_hash"], Catalog.load()["content_hash"])
		assert_true(Inventory.validate_source(world[World.INVENTORY_KEY], actual["item_defs"], actual["affix_defs"])["ok"])
		assert_false(Inventory.validate_source(world[World.INVENTORY_KEY], Catalog.load()["item_defs"], Catalog.load()["affix_defs"])["ok"])
		assert_eq(world[World.INVENTORY_KEY]["stack_counts"][CatalogV2.MANUAL_ID], 0 if studied else 1)
		assert_eq(world, before)
	# Pure inventory grammar branch: knowledge alone is also explicit, never a grant.
	var knowledge := Inventory.new_empty()
	knowledge["learned_skills"] = [CatalogV2.SKILL_ID]
	assert_eq(Compat.load_for_inventory(knowledge)["content_hash"], CatalogV2.load_v2()["content_hash"])


func test_unselected_new_ownership_keeps_d01_civilian_profession_and_legacy_entry_usable() -> void:
	var original := World.new_hex_game(91)
	var old_setup := Legacy.assemble(original, Encounter.load_template("encounter.qinghe.duel_rival"))
	assert_true(old_setup["ok"], str(old_setup.get("diagnostic")))
	var binding := _binding(original)
	assert_false(binding.is_empty())
	if binding.is_empty(): return
	for studied: bool in [false, true]:
		var world := _facts(original, studied)
		var before := world.duplicate(true)
		var projected := V3.project_build(_grave(world))
		assert_true(projected["ok"], str(projected.get("diagnostic")))
		if projected["ok"]: assert_eq(projected["source_pins"]["gear_catalog_hash"], CatalogV2.load_v2()["content_hash"])
		var civilian := Civil.project_source(world, Layout.life_geometry(), binding)
		assert_true(civilian["ok"], str(civilian.get("diagnostic")))
		if civilian["ok"]:
			assert_eq(civilian["setup_snapshot"]["build_snapshot"]["gear_catalog_hash"], CatalogV2.load_v2()["content_hash"])
			assert_true(Civil.content_for_setup(world, Layout.life_geometry(), binding, civilian["setup_snapshot"])["ok"])
		var profession := Profession.project_source(world, Layout.life_geometry(), binding)
		assert_true(profession["ok"], str(profession.get("diagnostic")))
		var legacy := Legacy.assemble(world, Encounter.load_template("encounter.qinghe.duel_rival"))
		assert_true(legacy["ok"], str(legacy.get("diagnostic")))
		if legacy["ok"] and old_setup["ok"]: assert_eq(legacy["setup"].to_dict(), old_setup["setup"].to_dict())
		assert_eq(world, before)


func test_new_ownership_survives_independently_rebuilt_d01_terminal_settlement() -> void:
	for studied: bool in [false, true]:
		var source := _grave(_facts(World.new_hex_game(91), studied))
		var pending := _begin(source)
		if pending.is_empty(): return
		var terminal := _terminal(pending)
		if terminal.is_empty(): return
		var before: Dictionary = terminal["world"].duplicate(true)
		var settled := Settlement.plan(terminal["world"])
		assert_true(settled["ok"], str(settled.get("diagnostic")))
		if not settled["ok"]: return
		var after: Dictionary = settled["candidate_state"]
		assert_true(World.is_valid(after))
		assert_eq(after[World.INVENTORY_KEY]["stack_counts"][CatalogV2.MANUAL_ID], source[World.INVENTORY_KEY]["stack_counts"][CatalogV2.MANUAL_ID])
		assert_eq(after[World.INVENTORY_KEY]["learned_skills"], source[World.INVENTORY_KEY]["learned_skills"])
		assert_eq(terminal["world"], before)


func test_genuine_old_pending_keeps_catalog_hash_setup_and_checkpoint_exact() -> void:
	assert_eq(FileAccess.get_sha256(OLD_SAVE), OLD_SHA)
	var world: Dictionary = SaveManager.read_envelope(OLD_SAVE)["state"]
	var before := world.duplicate(true)
	var active: Dictionary = world[World.ACTIVE_BATTLE_KEY]
	var old_hash: String = active["setup_snapshot"]["build_snapshot"]["gear_catalog_hash"]
	assert_eq(Compat.load_for_inventory(world[World.INVENTORY_KEY])["content_hash"], old_hash)
	assert_eq(old_hash, Catalog.load()["content_hash"])
	var prepared := CivilTx.prepare(world, Layout.life_geometry())
	assert_true(prepared["ok"], str(prepared.get("diagnostic")))
	assert_eq(world, before)
	assert_eq(world[World.ACTIVE_BATTLE_KEY]["checkpoint_payload"], active["checkpoint_payload"])
	assert_eq(FileAccess.get_sha256(OLD_SAVE), OLD_SHA)


func test_selected_new_lightness_is_not_silently_dropped_by_unmapped_old_consumers() -> void:
	var source := _facts(World.new_hex_game(91), true)
	var catalog := CatalogV2.load_v2()
	var martial := MartialCatalog.load_v2()
	var chosen := Martial.selection(source[World.MARTIAL_BUILD_KEY], source[World.INVENTORY_KEY]["equipped"])
	var edit := Martial.edit_selection(source[World.MARTIAL_BUILD_KEY], source[World.INVENTORY_KEY], chosen,
		{"kind": "add_card", "technique_id": CatalogV2.SKILL_ID, "target_option_id": martial["techniques"][CatalogV2.SKILL_ID]["default_target_option_id"], "condition_option_ids": []}, martial)
	assert_true(edit["ok"], str(edit.get("diagnostic")))
	if not edit["ok"]: return
	var applied := World.plan_apply_rich_build(source, edit["selection"], "", catalog, martial)
	assert_true(applied["ok"], str(applied.get("diagnostic")))
	if not applied["ok"]: return
	var world: Dictionary = applied["candidate_state"]
	var d01 := V3.project_build(_grave(world))
	assert_false(d01["ok"])
	assert_true(String(d01.get("diagnostic", "")).contains("mapping"))
	var civilian := Civil.project_source(world, Layout.life_geometry(), _binding(world))
	assert_false(civilian["ok"])
	assert_true(String(civilian.get("diagnostic", "")).contains("mapping"))
	var legacy := Legacy.assemble(world, Encounter.load_template("encounter.qinghe.duel_rival"))
	assert_false(legacy["ok"])
	assert_false(String(legacy.get("diagnostic", "")).is_empty())
