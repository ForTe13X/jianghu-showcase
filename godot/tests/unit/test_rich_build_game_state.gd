extends GutTest
## Actual public reducers/catalogs and genuine old-writer fixtures. Grants below
## are explicitly synthetic domain inputs, not ordinary acquisition evidence.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const Martial = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const MartialCatalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const Resolver = preload("res://game/build/build_resolver.gd")
const Registry = preload("res://game/battle/world_encounter_source_registry.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const FIXTURES := {
	"save_v13_rich_build_pre_adoption_settled.json": "0f46284f3f81d4312ca385af391ea3f9c6c85016bae7984bb92e144d96fca19d",
	"save_v13_rich_build_pre_adoption_pending_active4.json": "4ee02a06a134ad9bf5bb61a1671e5918dde84fa1da00a2fe8967423aa45ac228",
	"save_v13_rich_build_pre_adoption_pending_child1.json": "11e4f161783ca310b591d4d546f11779e6751a52885c8f72a2572cb822ec5bf4"}


func _rich() -> Dictionary:
	var plan := World.plan_upgrade_rich_build(World.new_game(43), Catalog.load())
	assert_true(plan["ok"], plan.get("diagnostic", ""))
	return plan.get("candidate_state", {})


func _grant(state: Dictionary, ids: Array) -> Dictionary:
	var rows: Array = []
	for id: String in ids:
		rows.append({"definition_id": id, "quantity": 1, "fixed_option_id": ""})
	var catalog := Catalog.load()
	var plan: Dictionary = Ledger.plan_grant(state[World.INVENTORY_KEY], rows,
		{"kind": "test_fixture", "source_id": "test.rich_build", "transaction_id": "synthetic_grant"},
		catalog["item_defs"], catalog["affix_defs"])
	assert_true(plan["ok"], plan.get("diagnostic", ""))
	if not plan["ok"]:
		return {}
	return Reducer.apply_with_dictionary_transitions(state, [], [{"target_path": "", "key": World.INVENTORY_KEY,
		"expected": state[World.INVENTORY_KEY], "value": plan["inventory_after"]}])


func _study(state: Dictionary, id: String) -> Dictionary:
	var plan := World.plan_study_rich_manual(state, id, Catalog.load(), MartialCatalog.load_catalog())
	assert_true(plan["ok"], plan.get("diagnostic", ""))
	return plan.get("candidate_state", {})


func test_v13_writer_fixtures_migrate_identity_and_old_pending_restores_exactly() -> void:
	for filename: String in FIXTURES:
		var path := "res://data/saves/fixtures/" + filename
		assert_eq(FileAccess.get_sha256(path), FIXTURES[filename])
		var envelope: Dictionary = SaveManager.read_envelope(path)
		assert_eq(envelope["save_version"], 13, "actual writer version, not a synthesized stamp")
		var original: Dictionary = envelope["state"]
		var original_hash := StateHash.of(original)
		var migrated: Dictionary = SaveManager.migrate(original, 13, 14, World.save_state_migrations())
		assert_eq(StateHash.of(migrated), original_hash)
		assert_true(World.is_valid(migrated))
		assert_true(LtInventory.is_valid(migrated[World.INVENTORY_KEY]))
		assert_false(migrated.has(World.MARTIAL_BUILD_KEY))
		if not original[World.ACTIVE_BATTLE_KEY].is_empty():
			var before := Registry.describe_pending(original)
			var after := Registry.describe_pending(migrated)
			assert_true(before["ok"], before.get("diagnostic", ""))
			assert_true(after["ok"], after.get("diagnostic", ""))
			if before["ok"] and after["ok"]:
				assert_eq(after["descriptor"], before["descriptor"])
				var restored := Codec.decode_checkpoint(migrated[World.ACTIVE_BATTLE_KEY]["checkpoint_payload"], after["content"])
				assert_true(restored["ok"], restored.get("diagnostic", ""))
			assert_false(World.plan_upgrade_rich_build(migrated, Catalog.load())["ok"])
		assert_eq(StateHash.of(original), original_hash)


func test_nonpending_adoption_preserves_real_counts_equipped_copies_and_all_other_world_facts() -> void:
	var envelope: Dictionary = SaveManager.read_envelope("res://data/saves/fixtures/save_v13_rich_build_pre_adoption_settled.json")
	var old: Dictionary = envelope["state"]
	var before := StateHash.of(old)
	var plan := World.plan_upgrade_rich_build(old, Catalog.load())
	assert_true(plan["ok"], plan.get("diagnostic", ""))
	if not plan["ok"]:
		return
	var after: Dictionary = plan["candidate_state"]
	assert_true(World.is_valid(after))
	assert_eq(after["schema_version"], 4)
	assert_eq(Inventory.counts_projection(after[World.INVENTORY_KEY]), old[World.INVENTORY_KEY]["owned"])
	assert_eq(Inventory.count(after[World.INVENTORY_KEY], "item.weapon.old_iron_sword"), 2)
	var worn: String = after[World.INVENTORY_KEY]["equipped"]["main_hand"]
	assert_eq(after[World.INVENTORY_KEY]["instances"][worn]["definition_id"], "item.weapon.old_iron_sword")
	var without_new := after.duplicate(true)
	without_new.erase(World.MARTIAL_BUILD_KEY)
	without_new[World.INVENTORY_KEY] = old[World.INVENTORY_KEY].duplicate(true)
	assert_eq(StateHash.of(without_new), before, "adoption only changes its two owning children")
	assert_eq(StateHash.of(old), before)
	var repeated := World.plan_upgrade_rich_build(after, Catalog.load())
	assert_true(repeated["ok"])
	assert_true(repeated["already_upgraded"])
	assert_eq(StateHash.of(repeated["candidate_state"]), StateHash.of(after))


func test_union_and_old_envelope_reject_partial_or_future_rich_children() -> void:
	var legacy := World.new_game(43)
	assert_false(legacy.has(World.MARTIAL_BUILD_KEY))
	assert_eq(legacy[World.INVENTORY_KEY], LtInventory.new_empty(), "historical factory stays exactly V1")
	var fresh := World.new_hex_game(43)
	assert_eq(fresh[World.INVENTORY_KEY], Inventory.new_empty(), "fresh production initializes the complete V2 owner")
	assert_eq(fresh[World.MARTIAL_BUILD_KEY], Martial.new_empty(), "fresh production initializes its paired martial child")
	var bad := legacy.duplicate(true)
	bad[World.MARTIAL_BUILD_KEY] = Martial.new_empty()
	assert_false(World.is_valid(bad))
	var rich := _rich()
	bad = rich.duplicate(true)
	bad.erase(World.MARTIAL_BUILD_KEY)
	assert_false(World.is_valid(bad))
	var step: Callable = World.save_state_migrations()[13]
	assert_null(step.call(rich))
	assert_push_error("historical state cannot claim rich-build children")
	assert_true(World.is_valid(rich))


func test_nonbaseline_legacy_preset_is_preserved_and_adoption_refuses_lossy_mapping() -> void:
	var legacy := World.new_game(43)
	legacy["player"]["loadout_id"] = "npc.qinghe.chen_yu.control"
	var hash_before := StateHash.of(legacy)
	var plan := World.plan_upgrade_rich_build(legacy, Catalog.load())
	assert_false(plan["ok"])
	assert_string_contains(plan["diagnostic"], "lossless")
	assert_eq(StateHash.of(legacy), hash_before)


func test_study_requires_owned_source_and_separates_technique_mindlaw_meridian_rights() -> void:
	var state := _rich()
	var hash_before := StateHash.of(state)
	assert_false(World.plan_study_rich_manual(state, "item.manual.huqishi", Catalog.load(), MartialCatalog.load_catalog())["ok"])
	assert_eq(StateHash.of(state), hash_before)
	state = _grant(state, ["item.manual.huqishi", "item.manual.shouxi_jue", "item.manual.xingqi_xiaotu"])
	for id: String in ["item.manual.huqishi", "item.manual.shouxi_jue", "item.manual.xingqi_xiaotu"]:
		state = _study(state, id)
		assert_eq(Inventory.count(state[World.INVENTORY_KEY], id), 1, "study is explicitly nonconsuming")
	assert_eq(state[World.INVENTORY_KEY]["learned_skills"], ["skill.support.huqishi"])
	assert_eq(state[World.MARTIAL_BUILD_KEY]["unlocked_mindlaws"], ["mindlaw.qinghe.shouxi"])
	assert_eq(state[World.MARTIAL_BUILD_KEY]["unlocked_meridians"], ["meridian.qinghe.xingqi"])
	var repeated := World.plan_study_rich_manual(state, "item.manual.huqishi", Catalog.load(), MartialCatalog.load_catalog())
	assert_true(repeated["ok"])
	assert_eq(StateHash.of(repeated["candidate_state"]), StateHash.of(state))


func test_save_apply_and_delete_are_whole_child_candidates_without_mutating_inputs() -> void:
	var state := _rich()
	var chosen := Martial.selection(state[World.MARTIAL_BUILD_KEY], state[World.INVENTORY_KEY]["equipped"])
	chosen["cards"].reverse()
	var before := StateHash.of(state)
	var saved := World.plan_save_rich_profile(state, chosen, "逆序研习", "", Catalog.load(), MartialCatalog.load_catalog())
	assert_true(saved["ok"], saved.get("diagnostic", ""))
	if not saved["ok"]:
		return
	var candidate: Dictionary = saved["candidate_state"]
	assert_eq(candidate[World.INVENTORY_KEY], state[World.INVENTORY_KEY])
	assert_eq(candidate[World.MARTIAL_BUILD_KEY]["current"], state[World.MARTIAL_BUILD_KEY]["current"])
	assert_eq(StateHash.of(state), before)
	var id: String = saved["receipt"]["profile_id"]
	var profile: Dictionary = candidate[World.MARTIAL_BUILD_KEY]["profiles"][id]
	var applied := World.plan_apply_rich_build(candidate, profile["selection"], id, Catalog.load(), MartialCatalog.load_catalog())
	assert_true(applied["ok"], applied.get("diagnostic", ""))
	if not applied["ok"]:
		return
	assert_eq(applied["candidate_state"][World.MARTIAL_BUILD_KEY]["current_profile_id"], id)
	assert_eq(applied["candidate_state"]["world_rng_cursors"], state["world_rng_cursors"])
	var deleted := World.plan_delete_rich_profile(applied["candidate_state"], id, Catalog.load())
	assert_true(deleted["ok"])
	assert_eq(deleted["candidate_state"][World.MARTIAL_BUILD_KEY]["current"], applied["candidate_state"][World.MARTIAL_BUILD_KEY]["current"])
	assert_eq(deleted["candidate_state"][World.MARTIAL_BUILD_KEY]["current_profile_id"], "")


func test_real_source_resolver_combines_tieyi_primary_sub_meridian_with_independent_budgets() -> void:
	var state := _grant(_rich(), ["item.rich.tieyi_head", "item.rich.tieyi_wrist", "item.rich.tieyi_belt", "item.rich.tieyi_feet", "item.manual.huqishi", "item.manual.shouxi_jue", "item.manual.xingqi_xiaotu"])
	for id: String in ["item.manual.huqishi", "item.manual.shouxi_jue", "item.manual.xingqi_xiaotu"]:
		state = _study(state, id)
	var chosen := Martial.selection(state[World.MARTIAL_BUILD_KEY], state[World.INVENTORY_KEY]["equipped"])
	for instance_id: String in state[World.INVENTORY_KEY]["instances"]:
		var definition: String = state[World.INVENTORY_KEY]["instances"][instance_id]["definition_id"]
		chosen["equipment_by_slot"][definition.trim_prefix("item.rich.tieyi_")] = instance_id
	chosen["sub_mindlaw_id"] = "mindlaw.qinghe.shouxi"
	chosen["meridian_node_ids"] = ["meridian.qinghe.guizang"]
	var added := Martial.edit_selection(state[World.MARTIAL_BUILD_KEY], state[World.INVENTORY_KEY], chosen,
		{"kind": "add_card", "technique_id": "skill.support.huqishi", "target_option_id": "", "condition_option_ids": []}, MartialCatalog.load_catalog())
	assert_true(added["ok"], added.get("diagnostic", ""))
	if not added["ok"]:
		return
	chosen = added["selection"]
	var before := StateHash.of(state)
	var resolved := Resolver.resolve(state["player"], state[World.INVENTORY_KEY], state[World.MARTIAL_BUILD_KEY], chosen, Catalog.load(), MartialCatalog.load_catalog())
	assert_true(resolved["ok"], resolved.get("diagnostic", ""))
	if not resolved["ok"]:
		return
	var projection: Dictionary = resolved["projection"]
	assert_eq(projection["support_profiles"]["skill.support.huqishi"]["shield_amount"], 14)
	assert_eq(projection["support_profiles"]["skill.support.huqishi"]["startup_ticks"], 14)
	assert_eq(projection["support_profiles"]["skill.support.huqishi"]["recovery_ticks"], 23)
	assert_eq(projection["passive_reactions"]["entries"].size(), 2)
	assert_eq(projection["passive_reactions"]["entries"][0]["reaction_id"], "mindlaw.tiebushan.primary_guard")
	assert_eq(projection["passive_reactions"]["entries"][0]["charges_per_battle"], 3)
	assert_eq(projection["passive_reactions"]["entries"][1]["reaction_id"], "set.qinghe.tieyi.four_guard")
	assert_eq(projection["passive_reactions"]["entries"][1]["charges_per_battle"], 1)
	assert_false(Resolver.legacy_compatibility(state[World.MARTIAL_BUILD_KEY], chosen, resolved)["ok"])
	assert_eq(StateHash.of(state), before, "preview must not bake stats/effects into world or consume charges")


func test_base_int64_max_plus_positive_equipment_clamps_without_wrapping_to_zero() -> void:
	var state := _grant(_rich(), ["item.rich.basic_gloves"])
	state["player"]["stats"]["attack"] = 9223372036854775807
	assert_true(World.is_valid(state))
	var chosen := Martial.selection(state[World.MARTIAL_BUILD_KEY], state[World.INVENTORY_KEY]["equipped"])
	chosen["equipment_by_slot"]["gloves"] = state[World.INVENTORY_KEY]["instances"].keys()[0]
	var resolved := Resolver.resolve(state["player"], state[World.INVENTORY_KEY], state[World.MARTIAL_BUILD_KEY], chosen, Catalog.load(), MartialCatalog.load_catalog())
	assert_true(resolved["ok"], resolved.get("diagnostic", ""))
	if resolved["ok"]:
		assert_eq(resolved["projection"]["stats"]["attack"], 10000)
	assert_eq(state["player"]["stats"]["attack"], 9223372036854775807)


func test_explicit_source_timing_context_is_closed_copied_and_hash_distinct() -> void:
	var state := _rich()
	var chosen := Martial.selection(state[World.MARTIAL_BUILD_KEY], state[World.INVENTORY_KEY]["equipped"])
	var before := StateHash.of(state)
	var gear_catalog := Catalog.load()
	var martial_catalog := MartialCatalog.load_catalog()
	var baseline := Resolver.resolve(state["player"], state[World.INVENTORY_KEY], state[World.MARTIAL_BUILD_KEY], chosen, gear_catalog, martial_catalog)
	assert_true(baseline["ok"])
	if not baseline["ok"]: return
	assert_false(baseline["projection"].has("timing_context"))
	var context := {"policy": "source_ratio_v1", "reference_speed": 14}
	var explicit := Resolver.resolve(state["player"], state[World.INVENTORY_KEY], state[World.MARTIAL_BUILD_KEY], chosen, gear_catalog, martial_catalog, context)
	assert_true(explicit["ok"])
	if not explicit["ok"]: return
	assert_eq(explicit["projection"]["action_timing"], baseline["projection"]["action_timing"])
	assert_ne(explicit["projection_hash"], baseline["projection_hash"], "explicit source semantics are hashed even when rounding agrees")
	context["reference_speed"] = 13
	assert_eq(explicit["projection"]["timing_context"]["reference_speed"], 14, "projection does not borrow owner context storage")
	assert_eq(StateHash.of(explicit["projection"]), explicit["projection_hash"])
	assert_eq(StateHash.of(state), before)


func test_invalid_owner_timing_context_refuses_preview_save_and_apply_without_allocating() -> void:
	var state := _rich()
	var chosen := Martial.selection(state[World.MARTIAL_BUILD_KEY], state[World.INVENTORY_KEY]["equipped"])
	var before := StateHash.of(state)
	var gear_catalog := Catalog.load()
	var martial_catalog := MartialCatalog.load_catalog()
	for context: Dictionary in [{"policy": "none", "reference_speed": 14},
			{"policy": "source_ratio_v1", "reference_speed": 0},
			{"policy": "source_ratio_v1", "reference_speed": true},
			{"policy": "source_ratio_v1", "reference_speed": 1000001},
			{"policy": "source_ratio_v1", "reference_speed": 14, "startup_override": 1},
			{"policy": "source_ratio_v1"}]:
		assert_false(Resolver.resolve(state["player"], state[World.INVENTORY_KEY], state[World.MARTIAL_BUILD_KEY], chosen, gear_catalog, martial_catalog, context)["ok"])
		assert_false(World.plan_save_rich_profile(state, chosen, "拒绝", "", gear_catalog, martial_catalog, context)["ok"])
		assert_false(World.plan_apply_rich_build(state, chosen, "", gear_catalog, martial_catalog, context)["ok"])
		assert_eq(StateHash.of(state), before, "invalid owner context cannot allocate profile IDs, alter selection or spend RNG")
