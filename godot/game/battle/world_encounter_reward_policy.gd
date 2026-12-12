class_name WorldEncounterRewardPolicy
extends RefCounted
## Source-backed reward recipe. Describing a recipe neither rolls nor grants.
## Optional catalogs support callers that already own loaded definitions; only
## matches_snapshot reloads the real source and authorizes a pending recipe.

const WorldState = preload("res://labs/skeleton_lab/game_state.gd")


static func describe(trigger_id: String, table_defs: Dictionary = {},
		item_defs: Dictionary = {}) -> Dictionary:
	var table_id: String = WorldState.battle_spoils_table_id(trigger_id)
	if table_id.is_empty():
		return {"ok": true, "reward_snapshot": {"schema_version": 1, "table_id": "",
			"table_hash": "", "item_definition_hashes": {}}, "table": null,
			"item_defs": {}, "diagnostic": ""}
	var tables: Dictionary = WorldState.load_loot_tables() if table_defs.is_empty() else table_defs
	var items: Dictionary = WorldState.load_item_defs() if item_defs.is_empty() else item_defs
	var table_v: Variant = tables.get(table_id, null)
	if not (table_v is LtLootTableDef):
		return _failed("ordinary reward table is missing: %s" % table_id)
	var table: LtLootTableDef = table_v
	if table.id != table_id:
		return _failed("ordinary reward table identity differs from its mapping")
	var table_hash: String = StateHash.of(table.to_dict())
	if table_hash.is_empty():
		return _failed("ordinary reward table is not canonical")
	var referenced: Array[String] = []
	for entry: Dictionary in table.entries:
		var iid: String = String(entry["item_id"])
		if not referenced.has(iid):
			referenced.append(iid)
	for iid: String in table.guaranteed:
		if not referenced.has(iid):
			referenced.append(iid)
	referenced.sort()
	var hashes: Dictionary = {}
	var resolved: Dictionary = {}
	for iid: String in referenced:
		var item_v: Variant = items.get(iid, null)
		if not (item_v is LtItemDef) or String(item_v.id) != iid:
			return _failed("ordinary reward item definition is missing or mismatched: %s" % iid)
		var item: LtItemDef = item_v
		var item_hash: String = StateHash.of(item.to_dict())
		if item_hash.is_empty():
			return _failed("ordinary reward item is not canonical: %s" % iid)
		hashes[iid] = item_hash
		resolved[iid] = item
	var snapshot: Dictionary = {"schema_version": 1, "table_id": table_id,
		"table_hash": table_hash, "item_definition_hashes": hashes}
	if not WorldState.is_valid_rt_reward_snapshot(snapshot):
		return _failed("ordinary reward snapshot shape is invalid")
	return {"ok": true, "reward_snapshot": snapshot, "table": table,
		"item_defs": resolved, "diagnostic": ""}


## No caller-supplied catalog can authorize a saved reward source. This reloads
## the actual definitions and compares the whole semantic recipe before RNG.
static func matches_snapshot(trigger_id: String, snapshot: Dictionary) -> Dictionary:
	if not WorldState.is_valid_rt_reward_snapshot(snapshot):
		return _failed("saved ordinary reward snapshot is malformed")
	var described: Dictionary = describe(trigger_id)
	if not bool(described.get("ok", false)):
		return described
	if described["reward_snapshot"] != snapshot \
			or StateHash.of(described["reward_snapshot"]) != StateHash.of(snapshot):
		return _failed("ordinary reward source changed since admission")
	return described


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "reward_snapshot": {}, "table": null,
		"item_defs": {}, "diagnostic": reason}
