extends GutTest
## Source-backed detached bridge tests. Fixture ownership is not acquisition or
## ordinary-input evidence; this suite performs no save or battle RNG allocation.

const Adapter = preload("res://game/build/rich_legacy_battle_adapter.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const WorldEncounter = preload("res://labs/skeleton_lab/world_encounter.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const MartialCatalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const Martial = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const BuildAssembler = preload("res://labs/loot_lab/build_assembler.gd")


func _pair() -> Dictionary:
	var legacy := World.new_game(43)
	var items := World.load_item_defs()
	var grants: Variant = LtLootLedger.grant(legacy, {"from_table": "test.legacy.bridge",
		"items": ["item.weapon.old_iron_sword", "item.accessory.beiming_pei"]})
	assert_true(grants is Array)
	if not grants is Array: return {}
	legacy = Reducer.apply(legacy, grants)
	for pair: Array in [["item.weapon.old_iron_sword", "main_hand"], ["item.accessory.beiming_pei", "accessory"]]:
		var deltas: Variant = LtLootLedger.equip(legacy, items[pair[0]], pair[1])
		assert_true(deltas is Array)
		if not deltas is Array: return {}
		legacy = Reducer.apply(legacy, deltas)
	var adopted := World.plan_upgrade_rich_build(legacy, Catalog.load())
	assert_true(adopted["ok"], adopted.get("diagnostic", ""))
	return {"legacy": legacy, "rich": adopted["candidate_state"].duplicate(true)} if adopted["ok"] else {}


func _template() -> EncounterSetup:
	return WorldEncounter.load_template("encounter.qinghe.duel_rival")


func test_actual_owned_rich_equipment_matches_old_full_setup_without_double_application() -> void:
	var pair := _pair()
	if pair.is_empty(): return
	var state: Dictionary = pair["rich"]
	var template := _template()
	var before := StateHash.of(state)
	var template_before := StateHash.of(template.to_dict())
	var expected := WorldEncounter.assemble(pair["legacy"]["player"], template,
		pair["legacy"][World.INVENTORY_KEY], World.load_item_defs())
	var actual := Adapter.assemble(state, template)
	assert_true(actual["ok"], actual.get("diagnostic", ""))
	if not actual["ok"] or expected == null: return
	assert_eq(actual["setup"].to_dict(), expected.to_dict(), "same source stats, granted status, enemies, arena and loadout")
	assert_eq(StateHash.of(state), before)
	assert_eq(StateHash.of(template.to_dict()), template_before)
	assert_eq(Adapter.assemble(state, template)["setup"].to_dict(), expected.to_dict(), "repeated projection never accumulates")
	var changed: Dictionary = actual["setup"].to_dict()
	changed["units"][0]["character"]["stats"]["attack"] = 999
	assert_eq(StateHash.of(state), before)
	assert_eq(state[World.RNG_CURSORS_KEY], pair["legacy"][World.RNG_CURSORS_KEY])
	assert_eq(state["next_seed"], pair["legacy"]["next_seed"])


func test_current_base_override_is_exact_and_never_supplies_effective_stats_or_preset() -> void:
	var pair := _pair()
	if pair.is_empty(): return
	var state: Dictionary = pair["rich"]
	var current := {"stats": state["player"]["stats"].duplicate(true), "loadout_id": state["player"]["loadout_id"]}
	assert_true(Adapter.assemble(state, _template(), current)["ok"])
	for mutation: String in ["stats", "preset", "extra", "float"]:
		var override := current.duplicate(true)
		match mutation:
			"stats": override["stats"]["attack"] += 8
			"preset": override["loadout_id"] = "npc.qinghe.chen_yu.control"
			"extra": override["projection"] = {}
			"float": override["stats"]["attack"] = float(override["stats"]["attack"])
		var result := Adapter.assemble(state, _template(), override)
		assert_false(result["ok"], mutation)
		assert_null(result["setup"])
		assert_ne(result["diagnostic"], "")


func test_pursuit_override_matches_each_actual_named_template_and_preserves_current_stats() -> void:
	var pair := _pair()
	if pair.is_empty(): return
	var state: Dictionary = pair["rich"]
	var override := {"stats": state["player"]["stats"], "loadout_id": Adapter.PURSUIT_PLAYER_LOADOUT}
	for trigger_id: String in ["enc.qinghe.six_doors_pursuit", "enc.qinghe.six_doors_pursuit_dragnet"]:
		var template := WorldEncounter.load_template(WorldEncounter.resolve_trigger(trigger_id))
		var expected := WorldEncounter.assemble({"stats": pair["legacy"]["player"]["stats"],
			"loadout_id": Adapter.PURSUIT_PLAYER_LOADOUT}, template,
			pair["legacy"][World.INVENTORY_KEY], World.load_item_defs())
		var result := Adapter.assemble(state, template, override)
		assert_true(result["ok"], result.get("diagnostic", ""))
		if result["ok"] and expected != null:
			assert_eq(result["setup"].to_dict(), expected.to_dict())
		var forged: Dictionary = template.to_dict()
		forged["display_name"] += " changed"
		assert_false(Adapter.assemble(state, EncounterSetup.from_dict(forged), override)["ok"], "same pursuit ID cannot authorize a changed carrier")
	assert_false(Adapter.assemble(state, _template(), override)["ok"], "a duel cannot request the pursuit kit")


func test_actual_custom_card_policy_refuses_without_allocating_or_falling_back() -> void:
	var pair := _pair()
	if pair.is_empty(): return
	var state: Dictionary = pair["rich"]
	var selected := Martial.selection(state[World.MARTIAL_BUILD_KEY], state[World.INVENTORY_KEY]["equipped"])
	selected["cards"][0]["target_option_id"] = "lowest_hp_enemy"
	var applied := World.plan_apply_rich_build(state, selected, "", Catalog.load(), MartialCatalog.load_catalog())
	assert_true(applied["ok"], applied.get("diagnostic", ""))
	if not applied["ok"]: return
	state = applied["candidate_state"]
	var before := StateHash.of(state)
	var result := Adapter.assemble(state, _template())
	assert_false(result["ok"])
	assert_string_contains(result["diagnostic"], "no lossless legacy")
	assert_null(result["setup"])
	assert_eq(StateHash.of(state), before, "selection, ownership, RNG and battle allocation remain intact")


func test_forged_definition_pin_and_preserved_unmapped_player_never_get_baseline_setup() -> void:
	var pair := _pair()
	if pair.is_empty(): return
	var state: Dictionary = pair["rich"]
	var forged := state.duplicate(true)
	var instance_id: String = forged[World.INVENTORY_KEY]["instances"].keys()[0]
	forged[World.INVENTORY_KEY]["instances"][instance_id]["definition_hash"] = "f".repeat(64)
	assert_true(World.is_valid(forged), "structural shape does not authorize the source")
	assert_false(Adapter.assemble(forged, _template())["ok"])
	forged = state.duplicate(true)
	forged["player"]["loadout_id"] = "npc.qinghe.chen_yu.control"
	assert_true(World.is_valid(forged))
	var result := Adapter.assemble(forged, _template())
	assert_false(result["ok"])
	assert_string_contains(result["diagnostic"], "preserved player preset")
	assert_false(Adapter.assemble(pair["legacy"], _template())["ok"], "the existing V1 consumer retains its own path")


func test_public_projection_copies_exact_core_stats_and_reuses_status_merge() -> void:
	var character := _template().to_dict()["units"][0]["character"] as Dictionary
	character["statuses"] = [{"status_id": "status.beiming", "stacks": 2, "duration": 3, "source": "original"}]
	var stats: Dictionary = character["stats"].duplicate(true)
	stats["stamina"] = 9223372036854775807
	var before := character.duplicate(true)
	var grants: Array = ["status.beiming", "status.beiming", "status.beishui"]
	var actual: Variant = BuildAssembler.augment_projection(character, stats, grants)
	assert_true(actual is Dictionary)
	if not actual is Dictionary: return
	assert_eq(actual["stats"], stats, "no extra clamp or equipment arithmetic")
	assert_eq(actual["statuses"], [
		{"status_id": "status.beiming", "stacks": 4, "duration": -1, "source": "original"},
		{"status_id": "status.beishui", "stacks": 1, "duration": -1, "source": ""}])
	for status: Dictionary in actual["statuses"]:
		assert_eq(StatusEffect.from_dict(status).to_dict(), status)
	assert_eq(character, before)
	actual["stats"]["hp"] = 1
	actual["statuses"][0]["source"] = "changed"
	assert_eq(character, before)
	assert_eq(stats["stamina"], 9223372036854775807)


func test_public_projection_refuses_wrong_stats_status_grammar_and_stack_overflow() -> void:
	var character := _template().to_dict()["units"][0]["character"] as Dictionary
	for mutation: String in ["missing", "extra", "float", "negative"]:
		var stats: Dictionary = character["stats"].duplicate(true)
		match mutation:
			"missing": stats.erase("attack")
			"extra": stats["price"] = 1
			"float": stats["attack"] = 24.0
			"negative": stats["attack"] = -1
		assert_null(BuildAssembler.augment_projection(character, stats, []), mutation)
		assert_push_error("LtBuildAssembler.augment_projection")
	assert_null(BuildAssembler.augment_projection(character, character["stats"], [""]))
	assert_push_error("granted status identity")
	var overflow := character.duplicate(true)
	overflow["statuses"] = [{"status_id": "status.beiming", "stacks": 9223372036854775807, "duration": -1, "source": ""}]
	assert_null(BuildAssembler.augment_projection(overflow, character["stats"], ["status.beiming"]))
	assert_push_error("stacks would overflow")
	var invalid := character.duplicate(true)
	invalid["statuses"] = [{"status_id": "status.beiming", "stacks": 1, "duration": 0, "source": ""}]
	assert_null(BuildAssembler.augment_projection(invalid, character["stats"], []))
	assert_push_error("canonical unique core status")
