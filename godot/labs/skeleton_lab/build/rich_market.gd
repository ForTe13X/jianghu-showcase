class_name SkeletonRichMarket
extends RefCounted
## Explicit Qinghe macro-market source. No private NPC stock, RNG or save writer.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Market = preload("res://labs/skeleton_lab/market.gd")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const Shape = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const MAX_INT := 9223372036854775807


## Existing authored offers plus the ordinary market's source-owned consumables.
## Consumables retain their actual item identity; no additional content IDs are made.
static func buy_offer_ids(catalog: Dictionary) -> Array[String]:
	var ids: Array[String] = []
	if not bool(catalog.get("ok", false)):
		return ids
	for offer_id: String in catalog["offers"]:
		ids.append(offer_id)
	for item_id: String in catalog["item_defs"]:
		var item: Variant = catalog["item_defs"][item_id]
		if item is LtItemDef and item.id == item_id and Market.is_buy_catalog_item(item):
			ids.append(item_id)
	ids.sort()
	return ids


static func buy_offer(state: Dictionary, offer_id: String, catalog: Dictionary) -> Dictionary:
	var gate := _gate(state, catalog)
	if not gate["ok"]:
		return gate
	var offer: Dictionary
	if catalog["offers"].has(offer_id):
		offer = catalog["offers"][offer_id]
	else:
		var item: Variant = catalog["item_defs"].get(offer_id, null)
		if not item is LtItemDef or item.id != offer_id or not Market.is_buy_catalog_item(item):
			return _failed("offer is not in the authored Qinghe buy catalog")
		offer = {"definition_id": offer_id, "fixed_option_id": ""}
	var descriptor := Catalog.describe_item(catalog["item_defs"].get(offer["definition_id"]))
	if descriptor.is_empty() or descriptor["tags"].has("illegal"):
		return _failed("offer source is unavailable or requires an illicit venue")
	var value: int = descriptor["base_value"]
	if not String(offer["fixed_option_id"]).is_empty():
		var snapshot := Catalog.fixed_affix_snapshot(offer["fixed_option_id"], catalog["affix_defs"])
		if snapshot.is_empty() or not descriptor["fixed_affix_option_ids"].has(offer["fixed_option_id"]) \
				or value > MAX_INT - int(snapshot["value_delta"]):
			return _failed("offer fixed option source or value is invalid")
		value += int(snapshot["value_delta"])
	var prices := Market.quote(value, Market.current_market_access(state))
	if prices.is_empty():
		return _failed("offer cannot be priced at this market")
	var price: int = prices["ask"]
	return {"ok": true, "schema_version": 2, "offer_id": offer_id, "definition_id": offer["definition_id"],
		"fixed_option_id": offer["fixed_option_id"], "unit_price": price,
		"affordable": int(state[World.COIN_KEY]) >= price, "content_hash": catalog["content_hash"], "diagnostic": ""}


static func plan_buy_v2(state: Dictionary, offer_id: String, catalog: Dictionary) -> Dictionary:
	var quote := buy_offer(state, offer_id, catalog)
	if not quote["ok"]:
		return quote
	if not quote["affordable"]:
		return _failed("insufficient coin for this authored offer")
	var pre_hash := StateHash.of(state)
	var inventory_plan: Dictionary = Ledger.plan_grant(state[World.INVENTORY_KEY], [
		{"definition_id": quote["definition_id"], "quantity": 1, "fixed_option_id": quote["fixed_option_id"]}],
		{"kind": "market_buy", "source_id": offer_id, "transaction_id": "market." + StateHash.of([pre_hash, offer_id])},
		catalog["item_defs"], catalog["affix_defs"])
	if not bool(inventory_plan.get("ok", false)):
		return _failed(String(inventory_plan.get("diagnostic", "offer grant refused")))
	return _candidate(state, inventory_plan, -int(quote["unit_price"]), {
		"schema_version": 2, "side": "buy", "offer_id": offer_id, "definition_id": quote["definition_id"],
		"fixed_option_id": quote["fixed_option_id"], "unit_price": quote["unit_price"],
		"source_content_hash": catalog["content_hash"], "inventory_receipt": inventory_plan["receipt"]})


static func sell_offer(state: Dictionary, selection: Variant, catalog: Dictionary) -> Dictionary:
	var gate := _gate(state, catalog)
	if not gate["ok"]:
		return gate
	if not selection is Dictionary or not selection.has("kind"):
		return _failed("sale must identify a concrete instance or one stack unit")
	var definition_id := ""
	var value := 0
	if selection["kind"] == "instance":
		if not Shape.exact(selection, ["kind", "instance_id"]) or not selection["instance_id"] is String:
			return _failed("instance sale payload is invalid")
		var instance := Inventory.instance(state[World.INVENTORY_KEY], selection["instance_id"])
		if instance.is_empty():
			return _failed("sale instance is no longer owned")
		if state[World.INVENTORY_KEY]["equipped"].values().has(selection["instance_id"]):
			return _failed("equipped instance cannot be sold")
		definition_id = instance["definition_id"]
		var resolved_value: Variant = Inventory.instance_value(instance, catalog["item_defs"], catalog["affix_defs"])
		if resolved_value == null:
			return _failed("instance value/source is unavailable or would overflow")
		value = int(resolved_value)
	elif selection["kind"] == "stack":
		if not Shape.exact(selection, ["kind", "definition_id", "quantity"]) or typeof(selection["quantity"]) != TYPE_INT \
				or selection["quantity"] != 1 or not selection["definition_id"] is String \
				or not catalog["item_defs"].has(selection["definition_id"]):
			return _failed("stack sale must identify exactly one known unit")
		definition_id = selection["definition_id"]
		if Catalog.is_equipment(catalog["item_defs"][definition_id]) or Inventory.count(state[World.INVENTORY_KEY], definition_id) < 1:
			return _failed("stack sale cannot choose an equipment definition or unowned unit")
		value = Catalog.describe_item(catalog["item_defs"][definition_id])["base_value"]
	else:
		return _failed("unknown sale selection kind")
	var descriptor := Catalog.describe_item(catalog["item_defs"][definition_id])
	if descriptor["tags"].has("illegal"):
		return _failed("illegal item requires its separate crime-bearing venue")
	var prices := Market.quote(value, Market.current_market_access(state))
	if prices.is_empty() or int(prices["bid"]) <= 0 or int(state[World.COIN_KEY]) > MAX_INT - int(prices["bid"]):
		return _failed("sale cannot produce a bounded positive market value")
	return {"ok": true, "schema_version": 2, "selection": selection.duplicate(true),
		"definition_id": definition_id, "unit_price": prices["bid"], "content_hash": catalog["content_hash"], "diagnostic": ""}


static func plan_sell_v2(state: Dictionary, selection: Variant, catalog: Dictionary) -> Dictionary:
	var quote := sell_offer(state, selection, catalog)
	if not quote["ok"]:
		return quote
	var inventory_plan: Dictionary
	if selection["kind"] == "instance":
		inventory_plan = Ledger.plan_transfer_out(state[World.INVENTORY_KEY], selection["instance_id"], catalog["item_defs"], catalog["affix_defs"])
	else:
		inventory_plan = Ledger.plan_take_stack(state[World.INVENTORY_KEY], selection["definition_id"], 1, catalog["item_defs"], catalog["affix_defs"])
	if not bool(inventory_plan.get("ok", false)):
		return _failed(String(inventory_plan.get("diagnostic", "sale transfer refused")))
	return _candidate(state, inventory_plan, int(quote["unit_price"]), {
		"schema_version": 2, "side": "sell", "selection": selection.duplicate(true), "definition_id": quote["definition_id"],
		"unit_price": quote["unit_price"], "source_content_hash": catalog["content_hash"], "inventory_receipt": inventory_plan["receipt"]})


static func _gate(state: Dictionary, catalog: Dictionary) -> Dictionary:
	if not World.is_valid(state) or not bool(catalog.get("ok", false)) or not Inventory.is_valid(state[World.INVENTORY_KEY]) \
			or not state[World.ACTIVE_BATTLE_KEY].is_empty() or World.is_run_terminal(state) or not World.can_act(state):
		return _failed("rich market requires a valid able nonpending run")
	if state["player_tile"] != World.WORLD_START_TILE or Market.current_market_access(state) <= 0:
		return _failed("authored rich offers require the actual Qinghe market")
	var source := Inventory.validate_source(state[World.INVENTORY_KEY], catalog["item_defs"], catalog["affix_defs"])
	return {"ok": true} if source["ok"] else _failed(String(source["diagnostic"]))


static func _candidate(state: Dictionary, inventory_plan: Dictionary, coin_delta: int, receipt: Dictionary) -> Dictionary:
	var delta := WorldDelta.from_dict({"target_path": World.COIN_KEY, "op": "add", "value": coin_delta,
		"source_system": "skeleton_rich_market", "reason": "rich_market_" + String(receipt["side"])})
	if delta == null:
		return _failed("market coin delta is invalid")
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(state, [delta], [
		{"target_path": "", "key": World.INVENTORY_KEY, "expected": state[World.INVENTORY_KEY], "value": inventory_plan["inventory_after"]}])
	if not candidate is Dictionary or not World.is_valid(candidate):
		return _failed("complete market reducer candidate is invalid")
	receipt["coin_before"] = state[World.COIN_KEY]
	receipt["coin_after"] = candidate[World.COIN_KEY]
	return {"ok": true, "schema_version": 2, "pre_state_hash": StateHash.of(state), "candidate_state": candidate,
		"receipt": receipt, "diagnostic": ""}


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "schema_version": 2, "diagnostic": diagnostic}
