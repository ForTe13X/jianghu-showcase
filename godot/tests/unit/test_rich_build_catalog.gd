extends GutTest
## New source admission only; historical ItemDef remains the semantic hash authority.

const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const RichItem = preload("res://labs/loot_lab/rich_item_def.gd")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const DATA := "res://labs/loot_lab/data/rich_build_v1/"


func _raw() -> Dictionary:
	return JSON.parse_string(FileAccess.get_file_as_string(Catalog.CONTENT_PATH))


func _legacy() -> Dictionary:
	var result: Dictionary = {}
	var directory: DirAccess = DirAccess.open(Catalog.LEGACY_ITEM_DIR)
	for filename: String in directory.get_files():
		if filename.ends_with(".json"):
			var item: LtItemDef = LtItemDef.from_json_string(FileAccess.get_file_as_string(Catalog.LEGACY_ITEM_DIR.path_join(filename)))
			result[item.id] = item
	return result


func test_real_roster_is_complete_without_rewriting_historical_items() -> void:
	var loaded: Dictionary = Catalog.load()
	assert_true(loaded["ok"], loaded["diagnostic"])
	assert_eq(loaded["item_defs"].size(), 53)
	assert_eq(loaded["offers"].size(), 25)
	assert_eq(loaded["set_defs"].size(), 2)
	assert_eq(loaded["affix_defs"].size(), 2)
	var legacy: Dictionary = _legacy()
	assert_eq(legacy.size(), 32)
	for item_id: String in legacy:
		assert_true(loaded["item_defs"][item_id] is LtItemDef)
		assert_eq(Catalog.item_hash(loaded["item_defs"][item_id]), StateHash.of(legacy[item_id].to_dict()))
	var basics := 0
	var set_gear := 0
	var books := 0
	var positions: Dictionary = {}
	for item_id: String in loaded["item_defs"]:
		var item: Variant = loaded["item_defs"][item_id]
		if not item is LtRichItemDef:
			continue
		var descriptor: Dictionary = Catalog.describe_item(item)
		assert_eq(Catalog.item_hash(RichItem.from_dict(item.to_dict())), Catalog.item_hash(item))
		if item_id.begins_with("item.rich.basic_"):
			basics += 1
			for slot: String in descriptor["compatible_slots"]:
				positions[slot] = true
		if not descriptor["set_id"].is_empty():
			set_gear += 1
		if descriptor["item_type"] == "manual":
			books += 1
	assert_eq(basics, 9)
	assert_eq(positions.size(), 11)
	assert_eq(set_gear, 8)
	assert_eq(books, 4)
	assert_eq(Catalog.learning(loaded["item_defs"]["item.manual.huqishi"]), {"kind": "skill", "id": "skill.support.huqishi"})
	assert_eq(Catalog.learning(loaded["item_defs"]["item.manual.xingqi_xiaotu"]), {"kind": "meridian_graph", "id": "meridian.qinghe.xingqi"})


func test_mutated_rich_sources_are_rejected_without_a_partial_catalog() -> void:
	var cases: Array = []
	var raw: Dictionary = _raw()
	raw["items"][0]["unknown"] = true
	cases.append(raw)
	raw = _raw()
	raw["items"][0]["compatible_slots"] = ["helmet"]
	cases.append(raw)
	raw = _raw()
	raw["items"][0]["id"] = "item.curio.zhenlei_fu"
	cases.append(raw)
	raw = _raw()
	raw["items"].append(raw["items"][0].duplicate(true))
	cases.append(raw)
	raw = _raw()
	raw["items"][0]["fixed_affix_option_ids"] = ["affix.qinghe.absent"]
	cases.append(raw)
	raw = _raw()
	raw["affixes"][0]["skill_mods"] = {"skill.support.huqishi": {"damage": 999}}
	cases.append(raw)
	raw = _raw()
	raw["offers"][0]["fixed_option_id"] = "affix.qinghe.thick_lining"
	cases.append(raw)
	raw = _raw()
	raw["sets"][0]["thresholds"][1]["passive_reactions"][0]["source_id"] = "set.qinghe.qingzhu"
	cases.append(raw)
	for malformed: Dictionary in cases:
		var original := JSON.stringify(malformed)
		var result: Dictionary = Catalog.load_from_dict(malformed, _legacy())
		assert_false(result["ok"])
		assert_eq(result["item_defs"], {})
		assert_eq(result["content_hash"], "")
		assert_eq(JSON.stringify(malformed), original)


func test_rich_item_shape_and_snapshot_reads_are_detached() -> void:
	var raw: Dictionary = _raw()["items"][0].duplicate(true)
	var item: LtRichItemDef = RichItem.from_dict(raw)
	assert_not_null(item)
	var copy: Dictionary = item.to_dict()
	copy["stat_mods"]["defense"] = 900
	assert_ne(item.stat_mods.get("defense", 0), 900)
	raw["base_value"] = true
	assert_null(RichItem.from_dict(raw))
	raw = item.to_dict()
	raw["learning"] = {"kind": "skill", "id": "skill.support.huqishi"}
	assert_null(RichItem.from_dict(raw), "equipment cannot masquerade as a manual")
	var loaded: Dictionary = Catalog.load()
	var first: Dictionary = Catalog.fixed_affix_snapshot("affix.qinghe.thick_lining", loaded["affix_defs"])
	first["stat_mods"]["defense"] = 900
	assert_eq(Catalog.fixed_affix_snapshot("affix.qinghe.thick_lining", loaded["affix_defs"])["stat_mods"]["defense"], 5)
	var thick: Dictionary = loaded["offers"]["market.qinghe.tieyi_feet_thick"]
	var quick: Dictionary = loaded["offers"]["market.qinghe.tieyi_feet_quick"]
	assert_eq(thick["definition_id"], quick["definition_id"])
	assert_ne(thick["fixed_option_id"], quick["fixed_option_id"])


func test_authored_schema_mirrors_the_closed_runtime_grammars() -> void:
	var item: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(DATA + "rich_item_def.schema.json"))
	var inv: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(DATA + "inventory_v2.schema.json"))
	var cat: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(DATA + "rich_build_catalog.schema.json"))
	assert_eq(item["keys"], RichItem.KEYS)
	assert_eq(item["equipment_slots"], Inventory.EQUIP_SLOTS)
	assert_eq(item["stat_mod_keys"], RichItem.STAT_KEYS)
	assert_eq(item["skill_mod_keys"], RichItem.SKILL_MOD_KEYS)
	assert_eq(inv["keys"], Inventory.KEYS)
	assert_eq(inv["slot_keys"], Inventory.EQUIP_SLOTS)
	assert_eq(inv["instance_keys"], Inventory.INSTANCE_KEYS)
	assert_eq(inv["affix_snapshot_keys"], Inventory.AFFIX_KEYS)
	assert_eq(inv["origin_keys"], Inventory.ORIGIN_KEYS)
	assert_eq(int(inv["max_instances"]), Inventory.MAX_INSTANCES)
	assert_eq(int(inv["max_stack_definitions"]), Inventory.MAX_STACK_DEFINITIONS)
	assert_eq(int(inv["max_affixes"]), Inventory.MAX_AFFIXES)
	assert_eq(cat["keys"], Catalog.CATALOG_KEYS)
	assert_eq(cat["affix_keys"], Catalog.AFFIX_KEYS)
	assert_eq(cat["set_keys"], Catalog.SET_KEYS)
	assert_eq(cat["threshold_keys"], Catalog.THRESHOLD_KEYS)
	assert_eq(cat["offer_keys"], Catalog.OFFER_KEYS)
	assert_eq(cat["reaction_keys"], Catalog.REACTION_KEYS)


func test_actual_guaranteed_item_quote_funds_huqi_and_two_basics() -> void:
	var loaded: Dictionary = Catalog.load()
	var town: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://labs/world_tile_lab/data/tiles/town.json"))
	var table: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://labs/loot_lab/data/loot/market_common.json"))
	assert_true(table["guaranteed"].has("item.curio.zhenlei_fu"))
	var access := int(town["market_access"])
	var sale: Dictionary = SkeletonMarket.quote(loaded["item_defs"]["item.curio.zhenlei_fu"].base_value, access)
	var cost := 0
	for item_id: String in ["item.manual.huqishi", "item.rich.basic_headwrap", "item.rich.basic_bracers"]:
		cost += int(SkeletonMarket.quote(loaded["item_defs"][item_id].base_value, access)["ask"])
	assert_eq(sale["bid"], 12)
	assert_eq(cost, 9)
	assert_lte(cost, sale["bid"], "actual quote arithmetic; not a claim of a completed player journey")
