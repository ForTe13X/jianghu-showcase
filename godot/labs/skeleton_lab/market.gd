class_name SkeletonMarket
extends RefCounted
## SE2-M4 deterministic item market kernel.
##
## This component is deliberately small: it quotes and plans one-item trades against the
## current tile's authored `market_access`, then leaves the resulting `WorldDelta` batch to
## the composition root.  It owns no wallet/stock, consumes no RNG, and never mutates the
## input state.  The missing counterparty is an explicitly authorised macro source/sink in
## the transient settlement draft; it is not silently invented inside GameState.

const BASIS_POINTS: int = 10000
const MAX_INT: int = 9223372036854775807
const QUANTITY: int = 1

const SIDE_BUY: String = "buy"
const SIDE_SELL: String = "sell"
const SIDES: PackedStringArray = [SIDE_BUY, SIDE_SELL]
const SIDE_LIQUIDATE: String = "liquidate"

const LIQUIDATION_CRIME_ID: String = "crime.contraband"
const LIQUIDATION_DELTA_COUNT: int = 9
const CRIME_DELTA_COUNT: int = 7

const REASON_OK: String = "ok"
const REASON_BAD_STATE: String = "bad_state"
const REASON_BAD_SIDE: String = "bad_side"
const REASON_TERMINAL: String = "run_terminal"
const REASON_NO_MARKET: String = "no_market"
const REASON_UNTRADEABLE: String = "untradeable"
const REASON_NOT_IN_CATALOG: String = "not_in_buy_catalog"
const REASON_NO_ILLICIT_VENUE: String = "no_illicit_venue"
const REASON_CANNOT_ACT: String = "cannot_act"
const REASON_CRIME_UNAVAILABLE: String = "crime_unavailable"
const REASON_INSUFFICIENT_COIN: String = "insufficient_coin"
const REASON_NOT_OWNED: String = "not_owned"
const REASON_EQUIPPED: String = "equipped_reserve"
const REASON_OVERFLOW: String = "overflow"

const SOURCE_SYSTEM: String = "skeleton_market"
const ILLEGAL_TAG: String = "illegal"
const BLACK_MARKET_TAG: String = "black_market"


## Canonical unit quote for intrinsic value B and market access A.
##
## `bid=floor(B*A/10000)`, `ask=ceil(B*(20000-A)/10000)`.
## The quotient/remainder decomposition keeps all intermediates in int64.  Empty means
## closed/untradeable/overflow; it is a normal query result, not a partially usable quote.
static func quote(base_value: int, market_access: int) -> Dictionary:
	if base_value <= 0 or market_access <= 0 or market_access > BASIS_POINTS:
		return {}
	var bid: int = _floor_mul_bp(base_value, market_access)
	var extra: int = _ceil_mul_bp(base_value, BASIS_POINTS - market_access)
	if extra < 0 or base_value > MAX_INT - extra:
		return {}
	return {"bid": bid, "ask": base_value + extra}


## Read the current tile's authored market access from canonical GameState.
## Returns -1 for malformed state; 0 is a valid, explicitly closed market.
static func current_market_access(state: Dictionary) -> int:
	var tile: WorldTileState = _current_tile(state)
	if tile == null:
		return -1
	var access: int = tile.market_access
	return access if access >= 0 and access <= BASIS_POINTS else -1


## A positive access is not itself an illicit venue.  M6a is available only on a tile whose
## authored tags already contain `black_market`; access then prices that authorised venue.
## Returns -1 for malformed state, 0 for a well-formed non-venue/closed venue, or A in 1..10000.
static func liquidation_venue_access(state: Dictionary) -> int:
	var tile: WorldTileState = _current_tile(state)
	if tile == null:
		return -1
	return liquidation_venue_access_for_tile(tile)


## Shared venue predicate for the verifier.  Passing a loaded tile keeps loop_sim from
## copying the black-market/tag rule while avoiding any scene-tree or current-player coupling.
static func liquidation_venue_access_for_tile(tile: WorldTileState) -> int:
	if tile == null or not tile.tags.has(BLACK_MARKET_TAG):
		return 0
	var access: int = tile.market_access
	return access if access > 0 and access <= BASIS_POINTS else 0


## Authored item-catalog gates shared by projection and executor.  Commodities are
## intentionally outside this contract: they have no first-class value/display registry yet.
static func is_buy_catalog_item(item_def: LtItemDef) -> bool:
	return is_sell_catalog_item(item_def) \
		and item_def.item_type == LtItemDef.CONSUMABLE_TYPE \
		and not item_def.consume_effects.is_empty()


static func is_sell_catalog_item(item_def: LtItemDef) -> bool:
	return item_def != null and item_def.base_value > 0 and not item_def.tags.has(ILLEGAL_TAG)


## M6a deliberately does not widen ordinary SELL.  The separate endpoint admits only the
## existing authored `illegal` class; `contraband` remains a crime tag with zero item consumers.
static func is_liquidation_catalog_item(item_def: LtItemDef) -> bool:
	return item_def != null and item_def.base_value > 0 and item_def.tags.has(ILLEGAL_TAG)


## Read-only M6a projection for one held item.  The action is unit-sized, can-act-only and
## Blackwind-tag-gated, but otherwise reuses M4's canonical bid/equipped/overflow discipline.
static func liquidation_offer(state: Dictionary, item_def: LtItemDef,
		crime_instance_id: String = "", crime_defs: Dictionary = {}) -> Dictionary:
	var out: Dictionary = {
		"allowed": false,
		"reason": REASON_BAD_STATE,
		"side": SIDE_LIQUIDATE,
		"item_id": item_def.id if item_def != null else "",
		"quantity": QUANTITY,
		"unit_price": 0,
		"owned": 0,
		"equipped_count": 0,
		"sellable_count": 0,
		"crime_id": LIQUIDATION_CRIME_ID,
		"crime_instance_id": crime_instance_id,
		"wanted_delta": 0,
		"law_heat_delta": 0,
		"consequence_available": false,
	}
	if item_def == null or not SkeletonGameState.is_valid(state) or not LtInventory.is_valid(state.get("inventory")):
		return out
	if SkeletonGameState.is_run_terminal(state):
		out["reason"] = REASON_TERMINAL
		return out
	var access: int = liquidation_venue_access(state)
	if access <= 0:
		out["reason"] = REASON_NO_ILLICIT_VENUE if access == 0 else REASON_BAD_STATE
		return out
	if not is_liquidation_catalog_item(item_def):
		out["reason"] = REASON_UNTRADEABLE
		return out
	var prices: Dictionary = quote(item_def.base_value, access)
	if prices.is_empty():
		out["reason"] = REASON_OVERFLOW
		return out
	var inventory: Dictionary = state["inventory"]
	var owned: Dictionary = inventory["owned"]
	var count: int = int(owned.get(item_def.id, 0))
	var equipped_count: int = _equipped_count(inventory["equipped"], item_def.id)
	var price: int = int(prices["bid"])
	out["owned"] = count
	out["equipped_count"] = equipped_count
	out["sellable_count"] = maxi(count - equipped_count, 0)
	out["unit_price"] = price
	var crime_deltas_v: Variant = _liquidation_crime_deltas(
		state, crime_instance_id, crime_defs)
	if not (crime_deltas_v is Array) or (crime_deltas_v as Array).size() != CRIME_DELTA_COUNT:
		out["reason"] = REASON_CRIME_UNAVAILABLE
		return out
	var crime_deltas: Array = crime_deltas_v
	var wanted_before: int = int((state["wanted"] as Dictionary)["wanted_points"])
	var tile_id: String = String(state["player_tile"])
	var tile_before: Dictionary = ((state["world"] as Dictionary)["tiles"] as Dictionary)[tile_id]
	out["wanted_delta"] = int((crime_deltas[0] as WorldDelta).value) - wanted_before
	out["law_heat_delta"] = int((crime_deltas[1] as WorldDelta).value) \
		- int(tile_before.get("law_heat", 0))
	out["consequence_available"] = true
	# Compute the authoritative preview before player/action gates so a visible disabled row
	# never renders placeholder zeroes as if they were the real price or crime consequence.
	if not SkeletonGameState.can_act(state):
		out["reason"] = REASON_CANNOT_ACT
		return out
	if price <= 0:
		out["reason"] = REASON_UNTRADEABLE
		return out
	if count < QUANTITY:
		out["reason"] = REASON_NOT_OWNED
		return out
	if int(out["sellable_count"]) < QUANTITY:
		out["reason"] = REASON_EQUIPPED
		return out
	if int(state[SkeletonGameState.COIN_KEY]) > MAX_INT - price:
		out["reason"] = REASON_OVERFLOW
		return out
	out["allowed"] = true
	out["reason"] = REASON_OK
	return out


## UI/executor-shared eligibility and price projection.  It never pushes on ordinary
## disabled states: a closed market, insufficient coin, or equipped reserve is player-facing
## information.  `plan` is the fail-loud executor boundary.
static func offer(state: Dictionary, item_def: LtItemDef, side: String) -> Dictionary:
	var out: Dictionary = {
		"allowed": false,
		"reason": REASON_BAD_STATE,
		"side": side,
		"item_id": item_def.id if item_def != null else "",
		"quantity": QUANTITY,
		"unit_price": 0,
		"owned": 0,
		"equipped_count": 0,
		"sellable_count": 0,
	}
	if not SIDES.has(side):
		out["reason"] = REASON_BAD_SIDE
		return out
	if item_def == null or not SkeletonGameState.is_valid(state) or not LtInventory.is_valid(state.get("inventory")):
		return out
	if SkeletonGameState.is_run_terminal(state):
		out["reason"] = REASON_TERMINAL
		return out
	var access: int = current_market_access(state)
	if access <= 0:
		out["reason"] = REASON_NO_MARKET if access == 0 else REASON_BAD_STATE
		return out
	if not is_sell_catalog_item(item_def):
		out["reason"] = REASON_UNTRADEABLE
		return out
	var prices: Dictionary = quote(item_def.base_value, access)
	if prices.is_empty():
		out["reason"] = REASON_OVERFLOW
		return out
	var inventory: Dictionary = state["inventory"]
	var owned: Dictionary = inventory["owned"]
	var count: int = int(owned.get(item_def.id, 0))
	var equipped_count: int = _equipped_count(inventory["equipped"], item_def.id)
	out["owned"] = count
	out["equipped_count"] = equipped_count
	out["sellable_count"] = maxi(count - equipped_count, 0)
	var price: int = int(prices["ask"] if side == SIDE_BUY else prices["bid"])
	out["unit_price"] = price

	if side == SIDE_BUY:
		if not is_buy_catalog_item(item_def):
			out["reason"] = REASON_NOT_IN_CATALOG
			return out
		if count == MAX_INT:
			out["reason"] = REASON_OVERFLOW
			return out
		if int(state[SkeletonGameState.COIN_KEY]) < price:
			out["reason"] = REASON_INSUFFICIENT_COIN
			return out
	else:
		if price <= 0:
			out["reason"] = REASON_UNTRADEABLE
			return out
		if count < QUANTITY:
			out["reason"] = REASON_NOT_OWNED
			return out
		if int(out["sellable_count"]) < QUANTITY:
			out["reason"] = REASON_EQUIPPED
			return out
		if int(state[SkeletonGameState.COIN_KEY]) > MAX_INT - price:
			out["reason"] = REASON_OVERFLOW
			return out

	out["allowed"] = true
	out["reason"] = REASON_OK
	return out


## Plan one trade from an authored item id.  The screen supplies only side+item intent; the
## authoritative runtime catalog, price, current tile, coin and inventory are all re-read
## here.  Rejected/bypassed intents return null before any delta exists.  A successful result
## is transient `{deltas, settlement}`; only `Reducer.apply` may commit the deltas, after which
## Main may promote the settlement draft to a receipt.
static func plan(state: Dictionary, item_id: String, side: String) -> Variant:
	var item_defs: Dictionary = SkeletonGameState.load_item_defs()
	if not item_defs.has(item_id) or not (item_defs[item_id] is LtItemDef):
		push_error("SkeletonMarket.plan: item '%s' is absent from the authoritative catalog" % [item_id])
		return null
	var item_def: LtItemDef = item_defs[item_id]
	if item_def.id != item_id:
		push_error("SkeletonMarket.plan: authored catalog key/id mismatch for '%s'" % [item_id])
		return null
	var offered: Dictionary = offer(state, item_def, side)
	if not bool(offered.get("allowed", false)):
		push_error("SkeletonMarket.plan: trade rejected side='%s' item='%s' reason='%s'" % [
			side, String(offered.get("item_id", "")), String(offered.get("reason", REASON_BAD_STATE))])
		return null
	var price: int = int(offered["unit_price"])
	var coin_before: int = int(state[SkeletonGameState.COIN_KEY])
	var owned: Dictionary = (state["inventory"] as Dictionary)["owned"]
	var item_path: String = WorldDelta.join_segments(["inventory", "owned", item_def.id])
	var deltas: Array = []
	var settlement: Dictionary = {
		"side": side,
		"item_id": item_def.id,
		"quantity": QUANTITY,
		"unit_price": price,
		"coin_before": coin_before,
		"coin_after": coin_before - price if side == SIDE_BUY else coin_before + price,
		"external_coin_sink": price if side == SIDE_BUY else 0,
		"external_coin_source": 0 if side == SIDE_BUY else price,
		"external_item_sink": 0 if side == SIDE_BUY else QUANTITY,
		"external_item_source": QUANTITY if side == SIDE_BUY else 0,
	}
	if side == SIDE_BUY:
		deltas.append(_delta(SkeletonGameState.COIN_KEY, "add", -price, "market_buy"))
		if owned.has(item_def.id):
			deltas.append(_delta(item_path, "add", QUANTITY, "market_buy"))
		else:
			deltas.append(_delta(item_path, "set", QUANTITY, "market_buy"))
	else:
		deltas.append(_delta(SkeletonGameState.COIN_KEY, "add", price, "market_sell"))
		deltas.append(_delta(item_path, "add", -QUANTITY, "market_sell"))
	for delta in deltas:
		if delta == null:
			push_error("SkeletonMarket.plan: WorldDelta construction failed; abandoning whole trade")
			return null
	return {"deltas": deltas, "settlement": settlement}


## Plan one anonymous illegal-item liquidation plus its authored crime consequence.  Main owns
## the canonical max+1 instance id and passes no player-controlled value except side+item intent;
## this Node-free boundary reloads the item catalog, constructs the fixed event from canonical
## state, and returns exactly two asset deltas followed by CrimeLedger's seven deltas.  It never
## applies, persists, emits a receipt, or consumes RNG.
static func plan_liquidation(state: Dictionary, item_id: String, crime_instance_id: String,
		crime_defs: Dictionary) -> Variant:
	var item_defs: Dictionary = SkeletonGameState.load_item_defs()
	if not item_defs.has(item_id) or not (item_defs[item_id] is LtItemDef):
		push_error("SkeletonMarket.plan_liquidation: item '%s' is absent from the authoritative catalog" % [item_id])
		return null
	var item_def: LtItemDef = item_defs[item_id]
	if item_def.id != item_id:
		push_error("SkeletonMarket.plan_liquidation: authored catalog key/id mismatch for '%s'" % [item_id])
		return null
	var offered: Dictionary = liquidation_offer(
		state, item_def, crime_instance_id, crime_defs)
	if not bool(offered.get("allowed", false)):
		push_error("SkeletonMarket.plan_liquidation: rejected item='%s' reason='%s'" % [
			item_id, String(offered.get("reason", REASON_BAD_STATE))])
		return null
	var crime_deltas_v: Variant = _liquidation_crime_deltas(
		state, crime_instance_id, crime_defs)
	if not (crime_deltas_v is Array) or (crime_deltas_v as Array).size() != CRIME_DELTA_COUNT:
		push_error("SkeletonMarket.plan_liquidation: CrimeLedger must return exactly %d deltas" % [CRIME_DELTA_COUNT])
		return null
	var price: int = int(offered["unit_price"])
	var coin_before: int = int(state[SkeletonGameState.COIN_KEY])
	var item_path: String = WorldDelta.join_segments(["inventory", "owned", item_def.id])
	var deltas: Array = [
		_delta(SkeletonGameState.COIN_KEY, "add", price, "illegal_liquidation"),
		_delta(item_path, "add", -QUANTITY, "illegal_liquidation"),
	]
	deltas.append_array(crime_deltas_v as Array)
	if deltas.size() != LIQUIDATION_DELTA_COUNT:
		push_error("SkeletonMarket.plan_liquidation: expected %d total deltas" % [LIQUIDATION_DELTA_COUNT])
		return null
	for delta in deltas:
		if delta == null:
			push_error("SkeletonMarket.plan_liquidation: delta construction failed; abandoning whole settlement")
			return null
	return {
		"deltas": deltas,
		"settlement": {
			"side": SIDE_LIQUIDATE,
			"item_id": item_def.id,
			"quantity": QUANTITY,
			"unit_price": price,
			"coin_before": coin_before,
			"coin_after": coin_before + price,
			"external_coin_sink": 0,
			"external_coin_source": price,
			"external_item_sink": QUANTITY,
			"external_item_source": 0,
			"crime_id": LIQUIDATION_CRIME_ID,
			"crime_instance_id": crime_instance_id,
			"crime_wanted_delta": int(offered["wanted_delta"]),
			"crime_law_heat_delta": int(offered["law_heat_delta"]),
			"pre_state_hash": StateHash.of(state),
		},
	}


## Canonical event shape is public for exact contract tests; consumers still commit only the
## seven deltas returned by ClCrimeLedger.  The helper never applies or consumes RNG.
static func liquidation_event(state: Dictionary, crime_instance_id: String,
		crime_defs: Dictionary) -> Variant:
	if not crime_defs.has(LIQUIDATION_CRIME_ID) \
			or not (crime_defs[LIQUIDATION_CRIME_ID] is ClCrimeDef):
		return null
	var crime_def: ClCrimeDef = crime_defs[LIQUIDATION_CRIME_ID]
	if crime_def.id != LIQUIDATION_CRIME_ID:
		return null
	return ClCrimeEvent.from_dict({
		"instance_id": crime_instance_id,
		"crime_id": LIQUIDATION_CRIME_ID,
		"tile_id": String(state["player_tile"]),
		"day": int(state["current_day"]),
		"witnessed": false,
		"victim_faction": null,
		"wanted_delta": crime_def.wanted_delta,
	})

static func _liquidation_crime_deltas(state: Dictionary, crime_instance_id: String,
		crime_defs: Dictionary) -> Variant:
	var event_v: Variant = liquidation_event(state, crime_instance_id, crime_defs)
	if not (event_v is ClCrimeEvent):
		return null
	var event: ClCrimeEvent = event_v
	if event == null:
		return null
	return ClCrimeLedger.commit(state, event, crime_defs)


@warning_ignore("integer_division")
static func _floor_mul_bp(value: int, bp: int) -> int:
	var q: int = value / BASIS_POINTS
	var r: int = value % BASIS_POINTS
	return q * bp + (r * bp) / BASIS_POINTS


@warning_ignore("integer_division")
static func _ceil_mul_bp(value: int, bp: int) -> int:
	var q: int = value / BASIS_POINTS
	var r: int = value % BASIS_POINTS
	var remainder_product: int = r * bp
	var out: int = q * bp + remainder_product / BASIS_POINTS
	return out + 1 if remainder_product % BASIS_POINTS != 0 else out


static func _equipped_count(equipped: Dictionary, item_id: String) -> int:
	var count: int = 0
	for slot in LtInventory.EQUIP_SLOTS:
		if String(equipped.get(slot, "")) == item_id:
			count += 1
	return count


static func _current_tile(state: Dictionary) -> WorldTileState:
	if not SkeletonGameState.is_valid(state):
		return null
	var grid_v: Variant = SkeletonGameState.assemble_world_grid(state)
	if grid_v == null:
		return null
	return SkeletonGameState.find_tile(grid_v as WorldGrid, String(state["player_tile"]))


static func _delta(target_path: String, op: String, value: int, reason: String) -> WorldDelta:
	return WorldDelta.from_dict({
		"target_path": target_path,
		"op": op,
		"value": value,
		"source_system": SOURCE_SYSTEM,
		"reason": reason,
	})
