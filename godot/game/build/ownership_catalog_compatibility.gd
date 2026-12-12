class_name OwnershipCatalogCompatibility
extends RefCounted
## Actual ownership source selection only. No inventory projection, mutation,
## acquisition, martial mapping or historical catalog replacement occurs here.

const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const CatalogV1 = preload("res://labs/loot_lab/rich_build_catalog.gd")
const CatalogV2 = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")


static func load_for_inventory(inventory: Dictionary) -> Dictionary:
	if not Inventory.is_valid(inventory):
		return {"ok": false, "item_defs": {}, "affix_defs": {}, "set_defs": {},
			"offers": {}, "content_hash": "", "diagnostic": "ownership catalog requires a valid actual inventory2"}
	# Presence includes a consumed manual's zero tombstone. Removing that fact
	# or pretending the actual V2 definitions have a V1 hash is never permitted.
	if inventory["stack_counts"].has(CatalogV2.MANUAL_ID) \
			or inventory["learned_skills"].has(CatalogV2.SKILL_ID):
		return CatalogV2.load_v2()
	return CatalogV1.load()
