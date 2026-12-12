class_name LtRichBuildCatalogV2
extends RefCounted
## Explicit catalog extension only. Loading content neither grants nor studies it.
## Historical rich_build_catalog.load and all v1 item bytes/hashes stay unchanged.

const BaseCatalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const RichItem = preload("res://labs/loot_lab/rich_item_def.gd")
const CONTENT_PATH := "res://labs/loot_lab/data/rich_build_v2/catalog.json"
const MANUAL_ID := "item.manual.zhuifeng_zong"
const SKILL_ID := "skill.lightness.zhuifeng_zong"


static func load_v2() -> Dictionary:
	var raw: Variant = JSON.parse_string(FileAccess.get_file_as_string(CONTENT_PATH))
	return parse_v2(raw, BaseCatalog.load())


static func load() -> Dictionary:
	return load_v2()


## Caller-provided base is a declared source dependency, not ownership evidence.
static func parse_v2(raw: Variant, base: Dictionary) -> Dictionary:
	if not RichItem.exact_keys(raw, ["schema_version", "id", "manuals"]) \
			or RichItem.integer(raw["schema_version"], 2, 2) == null or raw["id"] != "build.qinghe.rich_v2" \
			or not raw["manuals"] is Array or raw["manuals"].size() != 1 \
			or not base.get("ok", false):
		return _failed("rich v2 catalog shape/version or base is invalid")
	for field: String in ["item_defs", "affix_defs", "set_defs", "offers"]:
		if not base.get(field) is Dictionary: return _failed("rich v2 base definition map is absent")
	var items: Dictionary = {}
	for item_id: Variant in base["item_defs"]:
		var value: Variant = base["item_defs"][item_id]
		var copied: Variant = LtItemDef.from_dict(value.to_dict()) if value is LtItemDef \
			else RichItem.from_dict(value.to_dict()) if value is LtRichItemDef else null
		if typeof(item_id) != TYPE_STRING or copied == null or copied.id != item_id:
			return _failed("rich v2 base item is invalid")
		items[item_id] = copied
	var manual_raw: Variant = raw["manuals"][0]
	if not manual_raw is Dictionary: return _failed("rich v2 manual is not an item definition")
	var manual: LtItemDef = LtItemDef.from_dict(manual_raw)
	if manual == null or not _manual_valid(manual) or items.has(manual.id):
		return _failed("rich v2 manual identity/study recipe redefines or differs from its source")
	items[manual.id] = manual
	var serialized: Dictionary = {}
	for item_id: String in items: serialized[item_id] = items[item_id].to_dict()
	var affixes: Dictionary = base["affix_defs"].duplicate(true)
	var sets: Dictionary = base["set_defs"].duplicate(true)
	var offers: Dictionary = base["offers"].duplicate(true)
	var content_hash := StateHash.of({"schema_version": 1, "items": serialized,
		"affixes": affixes, "sets": sets, "offers": offers})
	if content_hash.is_empty(): return _failed("rich v2 definitions are not canonical")
	return {"ok": true, "item_defs": items, "affix_defs": affixes, "set_defs": sets,
		"offers": offers, "content_hash": content_hash, "diagnostic": ""}


static func study_profile(catalog: Dictionary, manual_id: String = MANUAL_ID) -> Dictionary:
	if not catalog.get("ok", false) or not catalog.get("item_defs") is Dictionary \
			or manual_id != MANUAL_ID or not _manual_valid(catalog["item_defs"].get(manual_id, null)):
		return {}
	return BaseCatalog.learning(catalog["item_defs"][manual_id])


static func _manual_valid(item: Variant) -> bool:
	return (item is LtItemDef and item.schema_version == 1 and item.id == MANUAL_ID
		and item.item_type == "manual" and item.learn_skill_id == SKILL_ID
		and item.equip_slot.is_empty() and item.stat_mods.is_empty() and item.consume_effects.is_empty()
		and item.grant_status_ids.is_empty() and item.grant_skill_ids.is_empty())


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "item_defs": {}, "affix_defs": {}, "set_defs": {},
		"offers": {}, "content_hash": "", "diagnostic": reason}
