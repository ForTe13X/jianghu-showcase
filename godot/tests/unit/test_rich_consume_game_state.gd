extends GutTest
## Actual catalog and public inventory plans. Synthetic grants below establish
## domain inputs only; these tests do not claim ordinary acquisition or disk CAS.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const Registry = preload("res://game/battle/world_encounter_source_registry.gd")
const Rewards = preload("res://game/battle/world_encounter_reward_policy.gd")
const MEDICINE := "item.consumable.jinchuang_yao"
const FOOD := "item.consumable.qinghe_shaobing"
const POISON := "item.consumable.duyao_fen"


func _world() -> Dictionary:
	var catalog := Catalog.load()
	var adopted := World.plan_upgrade_rich_build(World.new_game(43), catalog)
	assert_true(adopted["ok"], adopted.get("diagnostic", ""))
	if not adopted["ok"]: return {}
	var world: Dictionary = adopted["candidate_state"].duplicate(true)
	var granted := Ledger.plan_grant(world[World.INVENTORY_KEY], [
		{"definition_id": MEDICINE, "quantity": 2, "fixed_option_id": ""},
		{"definition_id": FOOD, "quantity": 2, "fixed_option_id": ""},
		{"definition_id": POISON, "quantity": 1, "fixed_option_id": ""},
		{"definition_id": "item.manual.huqishi", "quantity": 1, "fixed_option_id": ""}],
		{"kind": "test_fixture", "source_id": "test.rich.consume", "transaction_id": "synthetic.grant"},
		catalog["item_defs"], catalog["affix_defs"])
	assert_true(granted["ok"], granted.get("diagnostic", ""))
	if not granted["ok"]: return {}
	var after: Variant = Reducer.apply_with_dictionary_transitions(world, [], [
		{"target_path": "", "key": World.INVENTORY_KEY, "expected": world[World.INVENTORY_KEY], "value": granted["inventory_after"]}])
	assert_true(after is Dictionary and World.is_valid(after))
	return after if after is Dictionary else {}


func _assert_refused(world: Dictionary, item_id: String, catalog: Dictionary) -> void:
	var before := StateHash.of(world)
	var result := World.plan_consume_rich_item(world, item_id, catalog)
	assert_false(result["ok"], result.get("diagnostic", ""))
	assert_false(result.has("candidate_state"), "refusal exposes no half transaction")
	assert_eq(StateHash.of(world), before)


func test_medicine_composes_exact_stack_debit_and_clamped_hp_without_other_mutations() -> void:
	var world := _world()
	if world.is_empty(): return
	world["player"]["stats"]["hp"] = World.player_hp_max(world) - 3
	var before := StateHash.of(world)
	var catalog := Catalog.load()
	var plan := World.plan_consume_rich_item(world, MEDICINE, catalog)
	assert_true(plan["ok"], plan.get("diagnostic", ""))
	if not plan["ok"]: return
	var expected := world.duplicate(true)
	expected["player"]["stats"]["hp"] = World.player_hp_max(world)
	expected[World.INVENTORY_KEY]["stack_counts"][MEDICINE] -= 1
	assert_eq(plan["candidate_state"], expected, "the complete reducer candidate changes only the owned unit and HP")
	assert_eq(plan["pre_state_hash"], before)
	assert_eq(plan["receipt"], {"kind": "take_stack", "definition_id": MEDICINE, "quantity": 1})
	assert_eq(StateHash.of(world), before, "planning does not adopt the candidate")
	assert_eq(World.plan_consume_rich_item(world, MEDICINE, catalog), plan, "retry against the same source has no allocation or RNG")
	plan["candidate_state"][World.INVENTORY_KEY]["stack_counts"][MEDICINE] = 0
	assert_eq(StateHash.of(world), before, "the detached candidate cannot alias live ownership")


func test_food_restores_both_actual_dimensions_in_one_candidate() -> void:
	var world := _world()
	if world.is_empty(): return
	world["player"]["stats"]["hp"] = World.player_hp_max(world) - 2
	world[World.SATIETY_KEY] = 90
	var plan := World.plan_consume_rich_item(world, FOOD, Catalog.load())
	assert_true(plan["ok"], plan.get("diagnostic", ""))
	if not plan["ok"]: return
	var expected := world.duplicate(true)
	expected["player"]["stats"]["hp"] = World.player_hp_max(world)
	expected[World.SATIETY_KEY] = 100
	expected[World.INVENTORY_KEY]["stack_counts"][FOOD] -= 1
	assert_eq(plan["candidate_state"], expected)


func test_food_can_restore_one_dimension_while_the_other_is_full() -> void:
	for dimension: String in ["hp", "satiety"]:
		var world := _world()
		if world.is_empty(): return
		if dimension == "hp": world["player"]["stats"]["hp"] -= 9
		else: world[World.SATIETY_KEY] = 80
		var plan := World.plan_consume_rich_item(world, FOOD, Catalog.load())
		assert_true(plan["ok"], plan.get("diagnostic", ""))
		if not plan["ok"]: continue
		assert_eq(Inventory.count(plan["candidate_state"][World.INVENTORY_KEY], FOOD), Inventory.count(world[World.INVENTORY_KEY], FOOD) - 1)
		assert_eq(plan["candidate_state"]["player"]["stats"]["hp"], World.player_hp(world) + (4 if dimension == "hp" else 0))
		assert_eq(plan["candidate_state"][World.SATIETY_KEY], 100)


func test_low_hp_recovery_retains_existing_consume_semantics() -> void:
	var world := _world()
	if world.is_empty(): return
	world["player"]["stats"]["hp"] = 0
	assert_true(World.is_valid(world))
	assert_false(World.can_act(world))
	var plan := World.plan_consume_rich_item(world, MEDICINE, Catalog.load())
	assert_true(plan["ok"], plan.get("diagnostic", ""))
	if plan["ok"]:
		assert_eq(World.player_hp(plan["candidate_state"]), 10)
		assert_eq(Inventory.count(plan["candidate_state"][World.INVENTORY_KEY], MEDICINE), 1)


func test_full_resources_unowned_unknown_manual_equipment_and_effectless_items_refuse() -> void:
	var world := _world()
	if world.is_empty(): return
	var catalog := Catalog.load()
	for item_id: String in [MEDICINE, FOOD, POISON, "item.manual.huqishi", "item.weapon.jinggang_jian", "item.unknown"]:
		_assert_refused(world, item_id, catalog)
	world["player"]["stats"]["hp"] -= 10
	world[World.INVENTORY_KEY]["stack_counts"][MEDICINE] = 0
	_assert_refused(world, MEDICINE, catalog)


func test_malformed_world_catalog_and_effect_vocabulary_refuse_without_mutation() -> void:
	var world := _world()
	if world.is_empty(): return
	world["player"]["stats"]["hp"] -= 10
	for catalog: Dictionary in [{}, {"ok": false}, {"ok": true}, {"ok": true, "item_defs": [], "affix_defs": {}},
			{"ok": true, "item_defs": {}, "affix_defs": {}}]:
		_assert_refused(world, MEDICINE, catalog)
	for effects: Dictionary in [{"qi": 10}, {"hp": 1.5}, {"hp": 0}, {"hp": 41}, {"hp": 10, "future": 1}]:
		var catalog := Catalog.load()
		catalog["item_defs"][MEDICINE].consume_effects = effects.duplicate(true)
		_assert_refused(world, MEDICINE, catalog)
	var malformed_catalog := Catalog.load()
	malformed_catalog["ok"] = 1
	_assert_refused(world, MEDICINE, malformed_catalog)
	var malformed := world.duplicate(true)
	malformed[World.INVENTORY_KEY]["stack_counts"][MEDICINE] = -1
	_assert_refused(malformed, MEDICINE, Catalog.load())
	_assert_refused(World.new_game(43), MEDICINE, Catalog.load())


func test_terminal_and_actual_source3_pending_refuse_without_changes() -> void:
	var world := _world()
	if world.is_empty(): return
	world["player"]["stats"]["hp"] -= 10
	var terminal := world.duplicate(true)
	terminal[World.SATIETY_KEY] = 0
	assert_true(World.is_run_terminal(terminal))
	_assert_refused(terminal, FOOD, Catalog.load())
	world["player_tile"] = "tile.qinghe.mass_grave"
	var admitted := Registry.plan_start(world)
	assert_true(admitted["ok"], admitted.get("diagnostic", ""))
	if not admitted["ok"]: return
	var request: Dictionary = admitted["request"]
	var seq: int = world[World.NEXT_ATTEMPT_SEQ_KEY]
	var battle_id := "rt.battle.d01_mass_grave_%06d" % seq
	var rng := RngService.new(World.run_seed(world))
	rng.restore_cursors(World.decode_rng_cursors(world[World.RNG_CURSORS_KEY]))
	var seed := rng.stream("battle").next_int(0, 2147483647)
	var opening := Registry.build_opening(world, request, battle_id, seed)
	assert_true(opening["ok"], opening.get("diagnostic", ""))
	if not opening["ok"]: return
	var cursors := World.encode_rng_cursors(rng.snapshot_cursors())
	var frozen := world.duplicate(true)
	frozen[World.RNG_CURSORS_KEY] = cursors
	var active := {"schema_version": World.RT_ORDINARY_ACTIVE_BATTLE_SCHEMA_VERSION,
		"battle_id": battle_id, "attempt_seq": seq, "seed": seed,
		"world_revision_hash": World.rt_battle_world_revision_hash(frozen), "setup_hash": admitted["setup_hash"],
		"checkpoint_payload": opening["checkpoint_payload"], "checkpoint_seq": 0,
		"reward_snapshot": Rewards.describe(World.RT_ORDINARY_TRIGGER_ID)["reward_snapshot"],
		"frozen_cost_policy": World.rt_ordinary_frozen_cost_policy()}
	for key: String in ["context_kind", "trigger_id", "encounter_id", "source_admission_id", "participant_map",
			"player_actor_id", "mapping_version", "ruleset_id", "ruleset_version", "content_hash",
			"content_directory", "scenario_id", "setup_snapshot", "return_context"]:
		active[key] = request[key].duplicate(true) if request[key] is Dictionary else request[key]
	var pending: Variant = Reducer.apply_with_dictionary_transitions(world, [WorldDelta.from_dict({
		"target_path": World.NEXT_ATTEMPT_SEQ_KEY, "op": "add", "value": 1, "source_system": "test.rich.consume"})], [
		{"target_path": "", "key": World.ACTIVE_BATTLE_KEY, "expected": {}, "value": active},
		{"target_path": "", "key": World.RNG_CURSORS_KEY, "expected": world[World.RNG_CURSORS_KEY], "value": cursors}])
	assert_true(pending is Dictionary and World.is_valid(pending))
	if pending is Dictionary:
		_assert_refused(pending, MEDICINE, Catalog.load())
