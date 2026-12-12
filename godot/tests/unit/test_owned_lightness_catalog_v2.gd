extends GutTest
## Real typed catalog/Ledger/selection consumers. Grants below are labelled
## test fixtures, not evidence of world pickup, one-time acquisition or live ACT.

const MartialCatalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const MartialRules = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const BaseCatalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const CatalogV2 = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const Study = preload("res://labs/loot_lab/inventory_study_v2.gd")
const RtLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const RtSkill = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const MANUAL_ID := "item.manual.zhuifeng_zong"
const SKILL_ID := "skill.lightness.zhuifeng_zong"


func test_explicit_martial_v2_keeps_default_v1_results_and_all_retained_definitions_exact() -> void:
	var old := MartialCatalog.load_catalog()
	assert_true(old["ok"], old.get("diagnostic", ""))
	var before := old.duplicate(true)
	var source_bytes := FileAccess.get_sha256(MartialCatalog.PATH)
	var current := MartialCatalog.load_v2()
	assert_true(current["ok"], current.get("diagnostic", ""))
	assert_false(old.has("lightness_profiles"))
	assert_false(old["techniques"].has(SKILL_ID))
	assert_eq(current["techniques"].size(), old["techniques"].size() + 1)
	for id: String in old["techniques"]:
		assert_eq(current["techniques"][id], old["techniques"][id])
	for key: String in ["mindlaws", "meridian_graph", "support_profiles"]:
		assert_eq(current[key], old[key])
	assert_ne(current["content_hash"], old["content_hash"])
	assert_eq(MartialCatalog.load_catalog(), before, "default parser/result/hash do not opt into v2")
	assert_eq(FileAccess.get_sha256(MartialCatalog.PATH), source_bytes)
	assert_false(MartialCatalog.parse(_martial_raw(current))["ok"], "v1 parser rejects the new interpretation")


func test_lightness_profile_is_explicit_read_only_and_parses_as_real_rt_traversal() -> void:
	var current := MartialCatalog.load_v2()
	assert_true(current["ok"])
	var technique: Dictionary = current["techniques"][SKILL_ID]
	assert_eq([technique["action_kind"], technique["rarity"], technique["baseline"]], ["move", "standard", false])
	assert_eq([technique["default_target_option_id"], technique["target_option_ids"], technique["condition_option_ids"]],
		["", [""], []])
	var profile := MartialCatalog.lightness_profile(current, SKILL_ID)
	assert_eq(profile, {"rt_skill_id": "rt.skill.escort_zhuifeng_v1", "qi_cost": 8,
		"startup_ticks": 12, "active_ticks": 18, "recovery_ticks": 12,
		"ability_tag": "zhuifeng", "max_span": 3, "max_rise": 1, "max_drop": 1})
	var content: Variant = RtLoader.load_directory("res://labs/combat_rt_lab/data/experiments/escort_traversal_v1")
	assert_typeof(content, TYPE_DICTIONARY)
	if not content is Dictionary: return
	# The retained trial supplies the typed noncombat move shape only. No actor,
	# capability, deck or world state is initialized by this parser test.
	var raw: Dictionary = content["skills"]["rt.skill.escort_zhuifeng_trial_v1"].to_dict()
	raw["id"] = profile["rt_skill_id"]
	for key: String in ["qi_cost", "startup_ticks", "active_ticks", "recovery_ticks"]:
		raw[key] = profile[key]
	raw["range_cells"] = profile["max_span"]
	raw["lightness_profile"] = {}
	for key: String in ["ability_tag", "max_span", "max_rise", "max_drop"]:
		raw["lightness_profile"][key] = profile[key]
	var parsed: RtSkillDef = RtSkill.from_dict(raw, content["rulesets"].values()[0])
	assert_not_null(parsed)
	if parsed != null:
		assert_eq(parsed.action_kind, "move")
		assert_eq(parsed.shape, "lightness_link")
		assert_eq(parsed.lightness_profile, raw["lightness_profile"])
	profile["qi_cost"] = 0
	assert_eq(MartialCatalog.lightness_profile(current, SKILL_ID)["qi_cost"], 8)
	assert_eq(MartialCatalog.lightness_profile(MartialCatalog.load_catalog(), SKILL_ID), {})


func test_move_choices_and_profile_grammar_fail_closed_without_changing_inputs() -> void:
	var current := MartialCatalog.load_v2()
	var raw := _martial_raw(current)
	assert_true(MartialCatalog.parse_v2(raw)["ok"])
	for mutation: Dictionary in [{"baseline": true}, {"target_option_ids": ["nearest_enemy"]},
		{"condition_option_ids": ["unmapped"]}, {"action_kind": "attack"}, {"id": "skill.lightness.foreign"}]:
		var changed := raw.duplicate(true)
		for key: String in mutation: changed["techniques"][-1][key] = mutation[key]
		var before := changed.duplicate(true)
		assert_false(MartialCatalog.parse_v2(changed)["ok"])
		assert_eq(changed, before)
	for mutation: Dictionary in [{"max_span": 9}, {"max_rise": 2}, {"active_ticks": 0},
		{"qi_cost": -1}, {"ability_tag": "free_flight"}, {"extra": true}]:
		var changed := raw.duplicate(true)
		for key: String in mutation: changed["lightness_profiles"][SKILL_ID][key] = mutation[key]
		assert_false(MartialCatalog.parse_v2(changed)["ok"])
	assert_eq(_martial_raw(current), raw)


func test_rich_v2_adds_only_typed_manual_and_keeps_v1_semantic_hashes_and_results() -> void:
	var old := BaseCatalog.load()
	assert_true(old["ok"])
	var old_hash: String = old["content_hash"]
	var source_bytes := FileAccess.get_sha256(BaseCatalog.CONTENT_PATH)
	var current := CatalogV2.load_v2()
	assert_true(current["ok"], current.get("diagnostic", ""))
	assert_eq(current.keys(), old.keys(), "an explicit new loader does not alter old result grammar")
	assert_false(old["item_defs"].has(MANUAL_ID))
	assert_eq(current["item_defs"].size(), old["item_defs"].size() + 1)
	for id: String in old["item_defs"]:
		assert_eq(BaseCatalog.item_hash(current["item_defs"][id]), BaseCatalog.item_hash(old["item_defs"][id]))
	for key: String in ["affix_defs", "set_defs", "offers"]:
		assert_eq(current[key], old[key])
	assert_true(current["item_defs"][MANUAL_ID] is LtItemDef)
	assert_eq(CatalogV2.study_profile(current), {"kind": "skill", "id": SKILL_ID})
	assert_eq(CatalogV2.study_profile(old), {})
	var descriptor := BaseCatalog.describe_item(current["item_defs"][MANUAL_ID])
	assert_eq(descriptor["item_type"], "manual")
	assert_eq(descriptor["compatible_slots"], [])
	assert_eq(descriptor["grant_skill_ids"], [], "merely owning the book does not grant a combat move")
	assert_ne(current["content_hash"], old_hash)
	assert_eq(BaseCatalog.load()["content_hash"], old_hash)
	assert_eq(FileAccess.get_sha256(BaseCatalog.CONTENT_PATH), source_bytes)
	var original_def: Dictionary = old["item_defs"].values()[0].to_dict()
	var original_id: String = old["item_defs"].keys()[0]
	current["item_defs"][original_id].display_name = "changed only in this detached result"
	assert_eq(old["item_defs"][original_id].to_dict(), original_def)


func test_real_owning_ledger_study_consumes_one_book_then_admits_learned_move_selection() -> void:
	var catalog := CatalogV2.load_v2()
	var martial := MartialCatalog.load_v2()
	assert_true(catalog["ok"])
	assert_true(martial["ok"])
	var empty := Inventory.new_empty()
	var build := MartialRules.new_empty()
	var chosen := MartialRules.selection(build, empty["equipped"])
	var edit := {"kind": "add_card", "technique_id": SKILL_ID,
		"target_option_id": "", "condition_option_ids": []}
	assert_false(Study.plan_study_once(empty, MANUAL_ID, catalog)["ok"])
	assert_false(MartialRules.edit_selection(build, empty, chosen, edit, martial)["ok"])
	var granted := Ledger.plan_grant(empty, [{"definition_id": MANUAL_ID, "quantity": 2, "fixed_option_id": ""}],
		{"kind": "test_fixture", "source_id": "test.owned_lightness_v2", "transaction_id": "test:manual:1"},
		catalog["item_defs"], catalog["affix_defs"])
	assert_true(granted["ok"], granted.get("diagnostic", ""))
	if not granted["ok"]: return
	var owned: Dictionary = granted["inventory_after"]
	var before := owned.duplicate(true)
	assert_false(MartialRules.edit_selection(build, owned, chosen, edit, martial)["ok"],
		"book ownership is not learned-skill entitlement")
	var studied := Study.plan_study_once(owned, MANUAL_ID, catalog)
	assert_true(studied["ok"], studied.get("diagnostic", ""))
	if not studied["ok"]: return
	var learned: Dictionary = studied["inventory_after"]
	assert_eq(studied["pre_inventory_hash"], StateHash.of(before))
	assert_eq(Inventory.count(learned, MANUAL_ID), 1)
	assert_eq(learned["learned_skills"], [SKILL_ID])
	assert_true(Inventory.validate_source(learned, catalog["item_defs"], catalog["affix_defs"])["ok"])
	assert_eq(owned, before)
	assert_eq(empty, Inventory.new_empty())
	var ready := MartialRules.edit_selection(build, learned, chosen, edit, martial)
	assert_true(ready["ok"], ready.get("diagnostic", ""))
	if not ready["ok"]: return
	assert_true(MartialRules.validate_selection(build, learned, ready["selection"], martial)["ok"])
	assert_false(MartialRules.validate_selection(build, learned, ready["selection"], MartialCatalog.load_catalog())["ok"],
		"old source cannot silently acquire the new interpretation")
	var repeated := Study.plan_study_once(learned, MANUAL_ID, catalog)
	assert_false(repeated["ok"])
	assert_eq(Inventory.count(learned, MANUAL_ID), 1, "already-learned refusal consumes nothing")
	assert_eq(learned["learned_skills"], [SKILL_ID])
	studied["inventory_after"]["learned_skills"].clear()
	assert_eq(owned, before, "candidate/result mutation cannot alter its input")


func test_old_manual_learning_is_unchanged_and_v2_study_refuses_other_recipes() -> void:
	var catalog := CatalogV2.load_v2()
	var empty := Inventory.new_empty()
	var id := "item.manual.huqishi"
	var granted := Ledger.plan_grant(empty, [{"definition_id": id, "quantity": 1, "fixed_option_id": ""}],
		{"kind": "test_fixture", "source_id": "test.old_manual", "transaction_id": "test:old:1"},
		catalog["item_defs"], catalog["affix_defs"])
	assert_true(granted["ok"])
	if not granted["ok"]: return
	var owned: Dictionary = granted["inventory_after"]
	assert_false(Study.plan_study_once(owned, id, catalog)["ok"])
	var old := Ledger.plan_learn_skill(owned, id, catalog["item_defs"], catalog["affix_defs"])
	assert_true(old["ok"])
	if not old["ok"]: return
	assert_eq(Inventory.count(old["inventory_after"], id), 1, "historical reusable manuals remain reusable")
	assert_eq(old["inventory_after"]["learned_skills"], ["skill.support.huqishi"])
	var raw: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(CatalogV2.CONTENT_PATH))
	raw["manuals"][0]["learn_skill_id"] = "skill.fist.foreign"
	var before := raw.duplicate(true)
	var invalid := CatalogV2.parse_v2(raw, BaseCatalog.load())
	assert_false(invalid["ok"])
	assert_eq(invalid["item_defs"], {}, "a rejected recipe publishes no partial catalog")
	assert_eq(raw, before)


func _martial_raw(catalog: Dictionary) -> Dictionary:
	return {"schema_version": 2, "id": "build.qinghe.martial_v2",
		"techniques": catalog["techniques"].values().duplicate(true),
		"mindlaws": catalog["mindlaws"].values().duplicate(true),
		"meridian_graph": catalog["meridian_graph"].duplicate(true),
		"support_profiles": catalog["support_profiles"].duplicate(true),
		"lightness_profiles": catalog["lightness_profiles"].duplicate(true)}
