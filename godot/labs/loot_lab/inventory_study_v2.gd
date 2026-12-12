class_name LtInventoryStudyV2
extends RefCounted
## Explicit one-use study candidate; the owning World reducer/CAS commits it.
## Existing generic manual learning remains reusable and unchanged.

const CatalogV2 = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")


static func plan_study_once(before: Dictionary, manual_id: String, catalog: Dictionary) -> Dictionary:
	var profile := CatalogV2.study_profile(catalog, manual_id)
	if profile.is_empty() or not before.get("learned_skills") is Array \
			or not catalog.get("item_defs") is Dictionary or not catalog.get("affix_defs") is Dictionary:
		return _failed("one-use study requires its explicit catalog and actual inventory")
	if before["learned_skills"].has(profile["id"]):
		return _failed("one-use study is already learned; no manual is consumed")
	var learned := Ledger.plan_learn_skill(before, manual_id, catalog["item_defs"], catalog["affix_defs"])
	if not learned.get("ok", false): return learned
	var taken := Ledger.plan_take_stack(learned["inventory_after"], manual_id, 1,
		catalog["item_defs"], catalog["affix_defs"])
	if not taken.get("ok", false): return taken
	return {"ok": true, "schema_version": 1, "changed": true,
		"pre_inventory_hash": StateHash.of(before), "inventory_after": taken["inventory_after"].duplicate(true),
		"receipt": {"kind": "study_once", "manual_id": manual_id, "skill_id": profile["id"], "quantity": 1},
		"diagnostic": ""}


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "schema_version": 1, "diagnostic": reason}
