extends GutTest
## Synthetic detached selections/ownership proof; not a native player journey.

const Rules = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const Catalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")


func _inventory() -> Dictionary:
	var slots: Dictionary = {}
	for slot: String in Rules.SLOTS:
		slots[slot] = ""
	return {"instances": {}, "equipped": slots, "learned_skills": []}


func test_baseline_entitlements_are_not_fabricated_learning_history() -> void:
	var build := Rules.new_empty()
	var inventory := _inventory()
	var catalog := Catalog.load_catalog()
	assert_true(catalog["ok"], catalog.get("diagnostic", ""))
	assert_true(Rules.is_valid(build))
	assert_true(Rules.validate_current(build, inventory, catalog)["ok"])
	assert_eq(build["unlocked_mindlaws"], [])
	assert_eq(build["unlocked_meridians"], [])
	assert_eq(inventory["learned_skills"], [])
	assert_eq(build["current"]["cards"].size(), 8)


func test_locked_self_support_cannot_be_added_until_real_learning_ledger_says_so() -> void:
	var build := Rules.new_empty()
	var inventory := _inventory()
	var chosen := Rules.selection(build, inventory["equipped"])
	var edit := {"kind": "add_card", "technique_id": "skill.support.huqishi", "target_option_id": "", "condition_option_ids": []}
	var before := StateHash.of([build, inventory, chosen, edit])
	assert_false(Rules.edit_selection(build, inventory, chosen, edit, Catalog.load_catalog())["ok"])
	assert_eq(StateHash.of([build, inventory, chosen, edit]), before)
	inventory["learned_skills"].append("skill.support.huqishi")
	var allowed := Rules.edit_selection(build, inventory, chosen, edit, Catalog.load_catalog())
	assert_true(allowed["ok"])
	assert_eq(allowed["selection"]["cards"][-1]["occurrence_id"], "card_0009")
	assert_eq(chosen["cards"].size(), 8, "preview does not mutate the local input or live ledger")


func test_self_support_cannot_smuggle_enemy_target_or_unmapped_conditions() -> void:
	var build := Rules.new_empty()
	var inventory := _inventory()
	inventory["learned_skills"].append("skill.support.huqishi")
	var chosen := Rules.selection(build, inventory["equipped"])
	for target: String in ["nearest_enemy", "script.damage_999"]:
		var edit := {"kind": "add_card", "technique_id": "skill.support.huqishi", "target_option_id": target, "condition_option_ids": []}
		assert_false(Rules.edit_selection(build, inventory, chosen, edit, Catalog.load_catalog())["ok"])
	var conditional := {"kind": "add_card", "technique_id": "skill.support.huqishi", "target_option_id": "", "condition_option_ids": ["hp_below_50"]}
	assert_false(Rules.edit_selection(build, inventory, chosen, conditional, Catalog.load_catalog())["ok"])


func test_duplicate_cards_and_forged_card_ids_refuse_without_allocating() -> void:
	var build := Rules.new_empty()
	var inventory := _inventory()
	var chosen := Rules.selection(build, inventory["equipped"])
	var before := StateHash.of(build)
	var edit := {"kind": "add_card", "technique_id": "skill.blade.pofeng_dao", "target_option_id": "nearest_enemy", "condition_option_ids": []}
	assert_false(Rules.edit_selection(build, inventory, chosen, edit, Catalog.load_catalog())["ok"])
	for id: String in ["card_0000", "card_+001", "card_0065", "card_0002"]:
		var bad := chosen.duplicate(true)
		bad["cards"][0]["occurrence_id"] = id
		assert_false(Rules.selection_shape_valid(bad), id)
	assert_eq(StateHash.of(build), before)


func test_profile_save_is_distinct_from_apply_and_rename_keeps_deck_identity() -> void:
	var build := Rules.new_empty()
	var inventory := _inventory()
	var chosen := Rules.selection(build, inventory["equipped"])
	var saved := Rules.plan_save(build, inventory, chosen, "铁衣试配", "", Catalog.load_catalog())
	assert_true(saved["ok"])
	var after: Dictionary = saved["build_after"]
	var id: String = saved["receipt"]["profile_id"]
	assert_eq(after["current"], build["current"], "Save does not apply its newly allocated deck")
	assert_eq(after["current_profile_id"], "")
	assert_eq(build["next_profile_seq"], 1)
	var profile: Dictionary = after["profiles"][id]
	var deck: String = profile["selection"]["deck_id"]
	var renamed := Rules.plan_save(after, inventory, profile["selection"], "慢火守门", id, Catalog.load_catalog())
	assert_true(renamed["ok"])
	assert_eq(renamed["build_after"]["profiles"][id]["selection"]["deck_id"], deck)
	assert_eq(renamed["build_after"]["next_profile_seq"], 2)
	var applied := Rules.plan_apply(after, inventory, profile["selection"], id, Catalog.load_catalog())
	assert_true(applied["ok"])
	assert_eq(applied["build_after"]["current_profile_id"], id)
	assert_eq(applied["build_after"]["current"]["deck_id"], deck)


func test_changed_template_clears_applied_label_without_changing_live_config() -> void:
	var inventory := _inventory()
	var build := Rules.new_empty()
	var saved := Rules.plan_save(build, inventory, Rules.selection(build, inventory["equipped"]), "方案一", "", Catalog.load_catalog())
	var id: String = saved["receipt"]["profile_id"]
	var chosen: Dictionary = saved["selection"]
	var applied := Rules.plan_apply(saved["build_after"], inventory, chosen, id, Catalog.load_catalog())
	var next_chosen := chosen.duplicate(true)
	next_chosen["cards"].reverse()
	var changed := Rules.plan_save(applied["build_after"], inventory, next_chosen, "方案一改", id, Catalog.load_catalog())
	assert_true(changed["ok"])
	assert_eq(changed["build_after"]["current"], applied["build_after"]["current"])
	assert_eq(changed["build_after"]["current_profile_id"], "")
	assert_eq(changed["build_after"]["profiles"][id]["selection"]["cards"], next_chosen["cards"])


func test_sold_instance_invalidates_template_use_but_preserves_persistent_template() -> void:
	var build := Rules.new_empty()
	var inventory := _inventory()
	var instance_id := "equip.player.i0000000000000000001"
	inventory["instances"][instance_id] = {"synthetic_ownership": true}
	var chosen := Rules.selection(build, inventory["equipped"])
	chosen["equipment_by_slot"]["head"] = instance_id
	var saved := Rules.plan_save(build, inventory, chosen, "留档搭配", "", Catalog.load_catalog())
	assert_true(saved["ok"])
	inventory["instances"].erase(instance_id)
	assert_true(Rules.is_valid(saved["build_after"]))
	assert_false(Rules.validate_selection(saved["build_after"], inventory, saved["selection"], Catalog.load_catalog())["ok"])
	var deleted := Rules.plan_delete(saved["build_after"], saved["receipt"]["profile_id"])
	assert_true(deleted["ok"])
	assert_true(deleted["build_after"]["profiles"].is_empty())


func test_acquired_graph_allows_one_branch_and_mindlaw_roles_remain_distinct() -> void:
	var build := Rules.new_empty()
	var inventory := _inventory()
	var chosen := Rules.selection(build, inventory["equipped"])
	chosen["meridian_node_ids"] = ["meridian.qinghe.guizang"]
	assert_false(Rules.validate_selection(build, inventory, chosen, Catalog.load_catalog())["ok"])
	var unlock := Rules.plan_unlock(build, "meridian_graph", "meridian.qinghe.xingqi", Catalog.load_catalog())
	assert_true(unlock["ok"])
	build = unlock["build_after"]
	assert_true(Rules.validate_selection(build, inventory, chosen, Catalog.load_catalog())["ok"])
	chosen["meridian_node_ids"].append("meridian.qinghe.tongxing")
	assert_false(Rules.validate_selection(build, inventory, chosen, Catalog.load_catalog())["ok"])
	chosen["meridian_node_ids"] = []
	chosen["sub_mindlaw_id"] = "mindlaw.tiebushan"
	assert_false(Rules.validate_selection(build, inventory, chosen, Catalog.load_catalog())["ok"])


func test_name_and_identity_guards_reject_future_unallocated_or_extra_state() -> void:
	var build := Rules.new_empty()
	var inventory := _inventory()
	var chosen := Rules.selection(build, inventory["equipped"])
	for name: String in ["", "\n", "坏\t名", "长".repeat(33)]:
		assert_false(Rules.plan_save(build, inventory, chosen, name, "", Catalog.load_catalog())["ok"])
	chosen["deck_id"] = "rt.deck.player.p0000000000000000001"
	assert_false(Rules.validate_selection(build, inventory, chosen, Catalog.load_catalog())["ok"])
	var bad := build.duplicate(true)
	bad["learned_skills"] = []
	assert_false(Rules.is_valid(bad), "martial child cannot duplicate the acquired-technique ledger")
	bad = build.duplicate(true)
	bad["next_profile_seq"] = 1.5
	assert_false(Rules.is_valid(bad))


func test_apply_cannot_borrow_a_different_or_deleted_profile_seed_identity() -> void:
	var inventory := _inventory()
	var build := Rules.new_empty()
	var a := Rules.plan_save(build, inventory, Rules.selection(build, inventory["equipped"]), "甲", "", Catalog.load_catalog())
	var b := Rules.plan_save(a["build_after"], inventory, a["selection"], "乙", "", Catalog.load_catalog())
	var borrowed: Dictionary = b["selection"]
	assert_false(Rules.plan_apply(b["build_after"], inventory, borrowed, a["receipt"]["profile_id"], Catalog.load_catalog())["ok"])
	assert_false(Rules.plan_apply(b["build_after"], inventory, borrowed, "", Catalog.load_catalog())["ok"])
	var deleted := Rules.plan_delete(b["build_after"], b["receipt"]["profile_id"])
	assert_false(Rules.validate_selection(deleted["build_after"], inventory, borrowed, Catalog.load_catalog())["ok"])
	assert_eq(build["current"]["deck_id"], Rules.BASELINE_DECK_ID)


func test_catalog_rejects_wrong_reaction_source_kind_trigger_and_extreme_modifiers() -> void:
	var loaded := Catalog.load_catalog()
	var raw := {"schema_version": 1, "id": "build.qinghe.martial_v1", "techniques": loaded["techniques"].values(),
		"mindlaws": loaded["mindlaws"].values(), "meridian_graph": loaded["meridian_graph"], "support_profiles": loaded["support_profiles"]}
	assert_true(Catalog.parse(raw)["ok"])
	for mutation: Dictionary in [{"source_kind": "set"}, {"source_id": "mindlaw.fake"}, {"trigger": "on_open_menu"},
			{"effect_kind": "heal"}, {"order": -1}, {"amount": 0}, {"extra": true}]:
		var bad := raw.duplicate(true)
		for key: String in mutation:
			bad["mindlaws"][0]["reactions_by_role"]["main"][0][key] = mutation[key]
		assert_false(Catalog.parse(bad)["ok"], str(mutation))
	assert_false(Catalog.mods_valid({"skill.support.huqishi": {"shield_amount": -9223372036854775807 - 1}}))
