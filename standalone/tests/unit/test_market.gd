extends GutTest
## SE2-M4 deterministic quote/transaction contract.


func test_quote_boundaries_round_outward_and_unit_first() -> void:
	assert_eq(SkeletonMarket.quote(20, 9000), {"bid": 18, "ask": 22})
	assert_eq(SkeletonMarket.quote(5, 9000), {"bid": 4, "ask": 6})
	assert_eq(SkeletonMarket.quote(1, 9000), {"bid": 0, "ask": 2},
		"canonical unit quote must happen before quantity; three units cost 6, never bulk-rounded 4")
	assert_eq(SkeletonMarket.quote(20, 1), {"bid": 0, "ask": 40})
	assert_eq(SkeletonMarket.quote(20, 10000), {"bid": 20, "ask": 20})
	assert_eq(SkeletonMarket.quote(SkeletonMarket.MAX_INT, 10000),
		{"bid": SkeletonMarket.MAX_INT, "ask": SkeletonMarket.MAX_INT})
	assert_true(SkeletonMarket.quote(20, 0).is_empty(), "A=0 is a closed market")
	assert_true(SkeletonMarket.quote(0, 9000).is_empty(), "B=0 is untradeable")
	assert_true(SkeletonMarket.quote(SkeletonMarket.MAX_INT, 1).is_empty(),
		"ask overflow must reject instead of wrapping")


func test_all_real_items_and_markets_are_monotone_and_cross_market_arbitrage_free() -> void:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var accesses: Array[int] = [200, 300, 500, 1000, 9000, 10000]
	for item_id in defs:
		var item: LtItemDef = defs[item_id]
		var last_bid: int = -1
		var last_ask: int = SkeletonMarket.MAX_INT
		for access in accesses:
			var q: Dictionary = SkeletonMarket.quote(item.base_value, access)
			assert_false(q.is_empty(), "%s at A=%d must quote" % [item_id, access])
			assert_true(0 <= int(q["bid"]) and int(q["bid"]) <= item.base_value)
			assert_true(item.base_value <= int(q["ask"]) and int(q["ask"]) <= item.base_value * 2)
			assert_true(int(q["bid"]) >= last_bid, "bid must rise with access")
			assert_true(int(q["ask"]) <= last_ask, "ask must fall with access")
			last_bid = int(q["bid"])
			last_ask = int(q["ask"])
		for source_access in accesses:
			for destination_access in accesses:
				var source: Dictionary = SkeletonMarket.quote(item.base_value, source_access)
				var destination: Dictionary = SkeletonMarket.quote(item.base_value, destination_access)
				assert_true(int(destination["bid"]) <= int(source["ask"]),
					"buy at A=%d then sell at A=%d must not mint coin for %s" % [
						source_access, destination_access, item_id])


func test_buy_is_one_atomic_macro_sink_source_batch() -> void:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var item: LtItemDef = defs["item.consumable.jinchuang_yao"]
	var state: Dictionary = _with_nonempty_cursors(
		_coin_at(SkeletonGameState.new_game(), 100))
	var before_hash: String = StateHash.of(state)
	var before_cursors: Dictionary = state.get(SkeletonGameState.RNG_CURSORS_KEY, {}).duplicate(true)
	var plan: Variant = SkeletonMarket.plan(state, item.id, SkeletonMarket.SIDE_BUY)
	assert_not_null(plan)
	var plan_keys: Array = (plan as Dictionary).keys()
	plan_keys.sort()
	assert_eq(plan_keys, ["deltas", "settlement"],
		"planner DTO must not leak the internal eligibility projection")
	assert_eq((plan as Dictionary)["deltas"].size(), 2)
	for delta_v in (plan as Dictionary)["deltas"]:
		assert_eq((delta_v as WorldDelta).reason, "market_buy",
			"both asset legs share one auditable transaction reason")
	var next: Variant = Reducer.apply(state, (plan as Dictionary)["deltas"])
	assert_not_null(next)
	assert_eq(int((next as Dictionary)[SkeletonGameState.COIN_KEY]), 94)
	assert_eq(int(((next as Dictionary)["inventory"] as Dictionary)["owned"][item.id]), 1)
	assert_eq(StateHash.of(state), before_hash, "planner/reducer must not mutate the input snapshot")
	assert_eq((next as Dictionary).get(SkeletonGameState.RNG_CURSORS_KEY, {}), before_cursors,
		"market is zero RNG")
	_assert_external_conservation(state, next as Dictionary, (plan as Dictionary)["settlement"])


func test_sell_is_atomic_and_round_trip_strictly_loses_coin_at_real_access() -> void:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var item: LtItemDef = defs["item.consumable.jinchuang_yao"]
	var state: Dictionary = _coin_at(SkeletonGameState.new_game(), 100)
	var buy: Dictionary = SkeletonMarket.plan(state, item.id, SkeletonMarket.SIDE_BUY)
	var bought: Dictionary = Reducer.apply(state, buy["deltas"])
	var sell: Dictionary = SkeletonMarket.plan(bought, item.id, SkeletonMarket.SIDE_SELL)
	for delta_v in sell["deltas"]:
		assert_eq((delta_v as WorldDelta).reason, "market_sell")
	var sold: Dictionary = Reducer.apply(bought, sell["deltas"])
	assert_eq(int(bought[SkeletonGameState.COIN_KEY]), 94)
	assert_eq(int(sold[SkeletonGameState.COIN_KEY]), 98, "ask 6 then bid 4 = strict two-coin sink")
	assert_eq(int((sold["inventory"] as Dictionary)["owned"][item.id]), 0)
	_assert_external_conservation(bought, sold, sell["settlement"])


func test_sell_refuses_the_equipped_reserve_but_allows_real_surplus() -> void:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var sword: LtItemDef = defs["item.weapon.old_iron_sword"]
	var one: Dictionary = _own(SkeletonGameState.new_game(), sword.id, 1)
	var equipped: Dictionary = Reducer.apply(one, LtLootLedger.equip(one, sword, sword.equip_slot))
	var blocked: Dictionary = SkeletonMarket.offer(equipped, sword, SkeletonMarket.SIDE_SELL)
	assert_false(bool(blocked["allowed"]))
	assert_eq(String(blocked["reason"]), SkeletonMarket.REASON_EQUIPPED)
	assert_eq(int(blocked["owned"]), 1)
	assert_eq(int(blocked["equipped_count"]), 1)
	assert_eq(int(blocked["sellable_count"]), 0)
	var equipped_hash: String = StateHash.of(equipped)
	assert_null(SkeletonMarket.plan(equipped, sword.id, SkeletonMarket.SIDE_SELL))
	assert_push_error("reason='equipped_reserve'")
	assert_eq(StateHash.of(equipped), equipped_hash, "rejected plan leaves the state untouched")

	var two: Dictionary = _own(SkeletonGameState.new_game(), sword.id, 2)
	var one_equipped: Dictionary = Reducer.apply(two, LtLootLedger.equip(two, sword, sword.equip_slot))
	var allowed: Dictionary = SkeletonMarket.offer(one_equipped, sword, SkeletonMarket.SIDE_SELL)
	assert_true(bool(allowed["allowed"]), "one equipped plus one spare means exactly one can be sold")
	assert_eq(int(allowed["owned"]), 2)
	assert_eq(int(allowed["equipped_count"]), 1)
	assert_eq(int(allowed["sellable_count"]), 1)
	var sell_plan: Dictionary = SkeletonMarket.plan(
		one_equipped, sword.id, SkeletonMarket.SIDE_SELL)
	assert_eq((sell_plan["deltas"] as Array).size(), 2)
	for delta_v in sell_plan["deltas"]:
		assert_eq((delta_v as WorldDelta).reason, "market_sell")
	var sold: Dictionary = Reducer.apply(one_equipped, sell_plan["deltas"])
	assert_eq(int(((sold["inventory"] as Dictionary)["owned"] as Dictionary)[sword.id]), 1,
		"only the real surplus may leave the bag")
	assert_eq(String(((sold["inventory"] as Dictionary)["equipped"] as Dictionary)[sword.equip_slot]),
		sword.id, "selling the spare must preserve the equipped reference")


func test_hp_zero_is_not_a_market_terminal_but_satiety_zero_is() -> void:
	var medicine: LtItemDef = SkeletonGameState.load_item_defs()["item.consumable.jinchuang_yao"]
	var spent: Dictionary = _hp_at(_coin_at(SkeletonGameState.new_game(), 100), 0)
	assert_false(SkeletonGameState.can_act(spent), "HP zero still blocks physical actions")
	assert_false(SkeletonGameState.is_run_terminal(spent), "satiety, not HP, owns the terminal gate")
	assert_true(bool(SkeletonMarket.offer(spent, medicine, SkeletonMarket.SIDE_BUY)["allowed"]),
		"a non-terminal spent player may still trade for recovery")
	var terminal: Dictionary = _satiety_at(spent, 0)
	assert_eq(String(SkeletonMarket.offer(terminal, medicine, SkeletonMarket.SIDE_BUY)["reason"]),
		SkeletonMarket.REASON_TERMINAL)


func test_rejection_matrix_is_fail_loud_and_state_hash_stays_fixed() -> void:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var medicine: LtItemDef = defs["item.consumable.jinchuang_yao"]
	var illegal: LtItemDef = defs["item.consumable.duyao_fen"]
	var sword: LtItemDef = defs["item.weapon.old_iron_sword"]
	var base: Dictionary = _with_nonempty_cursors(SkeletonGameState.new_game())
	var cases: Array = [
		{"state": base, "item": medicine, "side": SkeletonMarket.SIDE_BUY,
			"reason": SkeletonMarket.REASON_INSUFFICIENT_COIN},
		{"state": _at_tile(base, "tile.qinghe.stone_buddha_cliff"), "item": medicine,
			"side": SkeletonMarket.SIDE_BUY, "reason": SkeletonMarket.REASON_NO_MARKET},
		{"state": _satiety_at(base, 0), "item": medicine, "side": SkeletonMarket.SIDE_BUY,
			"reason": SkeletonMarket.REASON_TERMINAL},
		{"state": _coin_at(base, 100), "item": illegal, "side": SkeletonMarket.SIDE_BUY,
			"reason": SkeletonMarket.REASON_UNTRADEABLE},
		{"state": _coin_at(base, 100), "item": sword, "side": SkeletonMarket.SIDE_BUY,
			"reason": SkeletonMarket.REASON_NOT_IN_CATALOG},
		{"state": base, "item": sword, "side": SkeletonMarket.SIDE_SELL,
			"reason": SkeletonMarket.REASON_NOT_OWNED},
	]
	for case in cases:
		var state: Dictionary = case["state"]
		var before: String = StateHash.of(state)
		var before_cursors: Dictionary = state[SkeletonGameState.RNG_CURSORS_KEY].duplicate(true)
		var offer: Dictionary = SkeletonMarket.offer(state, case["item"], String(case["side"]))
		assert_false(bool(offer["allowed"]))
		assert_eq(String(offer["reason"]), String(case["reason"]))
		assert_null(SkeletonMarket.plan(state, (case["item"] as LtItemDef).id, String(case["side"])))
		assert_push_error("trade rejected")
		assert_eq(StateHash.of(state), before)
		assert_eq(state[SkeletonGameState.RNG_CURSORS_KEY], before_cursors,
			"rejected plans must preserve a non-empty RNG snapshot")
	assert_null(SkeletonMarket.plan(_coin_at(base, 100), "item.consumable.forged", SkeletonMarket.SIDE_BUY))
	assert_push_error("absent from the authoritative catalog")


func test_coin_and_inventory_overflow_reject_before_delta_construction() -> void:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var medicine: LtItemDef = defs["item.consumable.jinchuang_yao"]
	var sword: LtItemDef = defs["item.weapon.old_iron_sword"]
	var full_wallet: Dictionary = _own(_coin_at(SkeletonGameState.new_game(), SkeletonMarket.MAX_INT), sword.id, 1)
	assert_eq(String(SkeletonMarket.offer(full_wallet, sword, SkeletonMarket.SIDE_SELL)["reason"]),
		SkeletonMarket.REASON_OVERFLOW)
	assert_null(SkeletonMarket.plan(full_wallet, sword.id, SkeletonMarket.SIDE_SELL),
		"executor must re-run and enforce wallet overflow eligibility")
	assert_push_error("reason='overflow'")
	var full_stack: Dictionary = _own(_coin_at(SkeletonGameState.new_game(), 100), medicine.id,
		SkeletonMarket.MAX_INT)
	assert_eq(String(SkeletonMarket.offer(full_stack, medicine, SkeletonMarket.SIDE_BUY)["reason"]),
		SkeletonMarket.REASON_OVERFLOW)
	assert_null(SkeletonMarket.plan(full_stack, medicine.id, SkeletonMarket.SIDE_BUY),
		"executor must re-run and enforce inventory overflow eligibility")
	assert_push_error("reason='overflow'")


func test_illicit_liquidation_real_catalog_venue_and_atomic_crime_batch() -> void:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var crime_defs: Dictionary = SkeletonGameState.load_crime_defs()
	var illegal_ids: Array = []
	for item_id in defs:
		if SkeletonMarket.is_liquidation_catalog_item(defs[item_id]):
			illegal_ids.append(String(item_id))
	illegal_ids.sort()
	assert_eq(illegal_ids, [
		"item.consumable.duyao_fen",
		"item.hidden_weapon.dumang_zhen",
		"item.manual.fugu_zhang_pu",
	], "M6a must consume the existing illegal class exactly; ordinary contraband has no item consumer")

	var item: LtItemDef = defs["item.consumable.duyao_fen"]
	var state: Dictionary = _with_nonempty_cursors(_own(
		_at_tile(SkeletonGameState.new_game(43), "tile.qinghe.blackwind_foothill"),
		item.id, 1))
	var before_hash: String = StateHash.of(state)
	var before_cursors: Dictionary = state[SkeletonGameState.RNG_CURSORS_KEY].duplicate(true)
	var offer: Dictionary = SkeletonMarket.liquidation_offer(
		state, item, "crime#000001", crime_defs)
	assert_true(bool(offer["allowed"]))
	assert_eq(String(offer["reason"]), SkeletonMarket.REASON_OK)
	assert_eq(int(offer["unit_price"]), 1, "B=35, Blackwind A=500 => floor bid 1")
	assert_eq(int(offer["wanted_delta"]), 20)
	assert_eq(int(offer["law_heat_delta"]), 500)
	assert_true(bool(offer["consequence_available"]))
	var event: ClCrimeEvent = SkeletonMarket.liquidation_event(
		state, "crime#000001", crime_defs)
	assert_not_null(event)
	assert_eq(event.to_dict(), {
		"instance_id": "crime#000001",
		"crime_id": SkeletonMarket.LIQUIDATION_CRIME_ID,
		"tile_id": "tile.qinghe.blackwind_foothill",
		"day": 0,
		"witnessed": false,
		"victim_faction": null,
		"wanted_delta": 20,
	}, "canonical event must pin every owner-approved field, including false/null")

	var plan: Dictionary = SkeletonMarket.plan_liquidation(
		state, item.id, "crime#000001", crime_defs)
	var plan_keys: Array = plan.keys()
	plan_keys.sort()
	assert_eq(plan_keys, ["deltas", "settlement"])
	var deltas: Array = plan["deltas"]
	assert_eq(deltas.size(), SkeletonMarket.LIQUIDATION_DELTA_COUNT)
	var paths: Array = []
	var values: Array = []
	var reasons: Array = []
	for delta_v in deltas:
		var delta: WorldDelta = delta_v
		paths.append(delta.target_path)
		values.append(delta.value)
		reasons.append(delta.reason)
	assert_eq(paths, [
		SkeletonGameState.COIN_KEY,
		WorldDelta.join_segments(["inventory", "owned", item.id]),
		"wanted.wanted_points",
		WorldDelta.join_segments(["world", "tiles", "tile.qinghe.blackwind_foothill", "law_heat"]),
		WorldDelta.join_segments(["wanted", "heat_by_faction", "faction.six_doors"]),
		"wanted.crimes", "wanted.wanted_tier", "wanted.bounty", "wanted.last_crime_day",
	])
	assert_eq(values, [1, -1, 20, 500, 20, "crime#000001", "clean", 50, 0])
	assert_eq(reasons.slice(0, 2), ["illegal_liquidation", "illegal_liquidation"])
	assert_eq(reasons.slice(2), ["wanted_points_raise", "law_heat_raise",
		"faction_heat_raise", "crime_logged", "tier_recalc", "bounty_recalc",
		"last_crime_day"])
	var settlement: Dictionary = plan["settlement"]
	assert_eq(String(settlement["pre_state_hash"]), before_hash)
	assert_eq(int(settlement["unit_price"]), 1)
	assert_eq(int(settlement["external_coin_source"]), 1)
	assert_eq(int(settlement["crime_wanted_delta"]), 20)
	assert_eq(int(settlement["crime_law_heat_delta"]), 500)
	assert_eq(StateHash.of(state), before_hash, "planning must not mutate canonical state")

	var committed: Dictionary = SkeletonMain._commit_liquidation_plan(state, plan, crime_defs)
	var next: Dictionary = committed["state"]
	var wanted: Dictionary = next["wanted"]
	assert_eq(int(next[SkeletonGameState.COIN_KEY]), 1, "own bounty is a liability, never payout")
	assert_eq(int(((next["inventory"] as Dictionary)["owned"] as Dictionary)[item.id]), 0)
	assert_eq(int(wanted["wanted_points"]), 20)
	assert_eq(String(wanted["wanted_tier"]), "clean")
	assert_eq(int(wanted["bounty"]), 50)
	assert_eq(wanted["heat_by_faction"], {"faction.six_doors": 20})
	assert_eq(wanted["crimes"], ["crime#000001"])
	assert_eq(int(wanted["last_crime_day"]), 0)
	assert_eq(int((((next["world"] as Dictionary)["tiles"] as Dictionary)
		["tile.qinghe.blackwind_foothill"] as Dictionary)["law_heat"]), 500)
	assert_eq(next[SkeletonGameState.RNG_CURSORS_KEY], before_cursors, "M6a is zero RNG")
	assert_true(SkeletonGameState.is_valid(next))
	assert_eq(int((committed["settlement"] as Dictionary)["bounty_after"]), 50)

	var after_hash: String = StateHash.of(next)
	assert_null(SkeletonMain._commit_liquidation_plan(next, plan, crime_defs),
		"an old nine-delta plan must not replay against a changed pre-state")
	assert_push_error("settlement 身份非法")
	assert_eq(StateHash.of(next), after_hash)


func test_illicit_liquidation_rejects_wrong_venue_action_state_and_equipped_last_copy() -> void:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var crime_defs: Dictionary = SkeletonGameState.load_crime_defs()
	var powder: LtItemDef = defs["item.consumable.duyao_fen"]
	var needle: LtItemDef = defs["item.hidden_weapon.dumang_zhen"]
	var base: Dictionary = _with_nonempty_cursors(_own(
		_at_tile(SkeletonGameState.new_game(), "tile.qinghe.blackwind_foothill"),
		powder.id, 1))
	var cases: Array = [
		{"state": _at_tile(base, "tile.qinghe.town"), "reason": SkeletonMarket.REASON_NO_ILLICIT_VENUE},
		{"state": _hp_at(base, 0), "reason": SkeletonMarket.REASON_CANNOT_ACT},
		{"state": _satiety_at(base, 0), "reason": SkeletonMarket.REASON_TERMINAL},
		{"state": _coin_at(base, SkeletonMarket.MAX_INT), "reason": SkeletonMarket.REASON_OVERFLOW},
	]
	for case in cases:
		var state: Dictionary = case["state"]
		var before_hash: String = StateHash.of(state)
		var before_cursors: Dictionary = state[SkeletonGameState.RNG_CURSORS_KEY].duplicate(true)
		var offer: Dictionary = SkeletonMarket.liquidation_offer(
			state, powder, "crime#000001", crime_defs)
		assert_false(bool(offer["allowed"]))
		assert_eq(String(offer["reason"]), String(case["reason"]))
		assert_null(SkeletonMarket.plan_liquidation(
			state, powder.id, "crime#000001", crime_defs))
		assert_push_error("plan_liquidation: rejected")
		assert_eq(StateHash.of(state), before_hash)
		assert_eq(state[SkeletonGameState.RNG_CURSORS_KEY], before_cursors)
		if String(case["reason"]) in [
			SkeletonMarket.REASON_CANNOT_ACT, SkeletonMarket.REASON_OVERFLOW,
		]:
			assert_true(bool(offer["consequence_available"]),
				"visible nonterminal disabled rows must carry a real consequence preview")

	var no_stock: Dictionary = _at_tile(
		SkeletonGameState.new_game(), "tile.qinghe.blackwind_foothill")
	assert_eq(String(SkeletonMarket.liquidation_offer(
		no_stock, powder, "crime#000001", crime_defs)["reason"]),
		SkeletonMarket.REASON_NOT_OWNED)
	var no_access: Dictionary = _set_path(base,
		WorldDelta.join_segments(["world", "tiles", "tile.qinghe.blackwind_foothill", "market_access"]), 0)
	assert_eq(String(SkeletonMarket.liquidation_offer(
		no_access, powder, "crime#000001", crime_defs)["reason"]),
		SkeletonMarket.REASON_NO_ILLICIT_VENUE,
		"black_market tag without positive access is not a venue")
	var medicine: LtItemDef = defs["item.consumable.jinchuang_yao"]
	assert_eq(String(SkeletonMarket.liquidation_offer(
		base, medicine, "crime#000001", crime_defs)["reason"]),
		SkeletonMarket.REASON_UNTRADEABLE, "normal item cannot enter M6a")
	var zero_bid: LtItemDef = LtItemDef.from_dict({
		"id": "item.consumable.test_illegal_zero_bid", "display_name": "Zero Bid",
		"item_type": "consumable", "rarity": "common", "consume_effects": {},
		"base_value": 1, "tags": [SkeletonMarket.ILLEGAL_TAG],
	})
	var zero_state: Dictionary = _own(base, zero_bid.id, 1)
	assert_eq(String(SkeletonMarket.liquidation_offer(
		zero_state, zero_bid, "crime#000001", crime_defs)["reason"]),
		SkeletonMarket.REASON_UNTRADEABLE, "floor bid 0 must not burn the item")
	assert_null(SkeletonMarket.plan_liquidation(
		base, "item.consumable.not_in_catalog", "crime#000001", crime_defs))
	assert_push_error("absent from the authoritative catalog")

	var one: Dictionary = _own(
		_at_tile(SkeletonGameState.new_game(), "tile.qinghe.blackwind_foothill"), needle.id, 1)
	var equipped: Dictionary = Reducer.apply(one, LtLootLedger.equip(one, needle, needle.equip_slot))
	var blocked: Dictionary = SkeletonMarket.liquidation_offer(
		equipped, needle, "crime#000001", crime_defs)
	assert_false(bool(blocked["allowed"]))
	assert_eq(String(blocked["reason"]), SkeletonMarket.REASON_EQUIPPED)
	var two: Dictionary = _own(
		_at_tile(SkeletonGameState.new_game(), "tile.qinghe.blackwind_foothill"), needle.id, 2)
	var spare: Dictionary = Reducer.apply(two, LtLootLedger.equip(two, needle, needle.equip_slot))
	assert_true(bool(SkeletonMarket.liquidation_offer(
		spare, needle, "crime#000001", crime_defs)["allowed"]))

	assert_eq(String(SkeletonMarket.offer(base, powder, SkeletonMarket.SIDE_SELL)["reason"]),
		SkeletonMarket.REASON_UNTRADEABLE, "ordinary M4 SELL must remain closed to illegal items")
	assert_null(SkeletonMarket.plan(base, powder.id, SkeletonMarket.SIDE_SELL))
	assert_push_error("trade rejected")


func test_illicit_liquidation_uses_actual_clamped_heat_and_bad_ledger_is_disabled() -> void:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var crime_defs: Dictionary = SkeletonGameState.load_crime_defs()
	var powder: LtItemDef = defs["item.consumable.duyao_fen"]
	var state: Dictionary = _own(
		_at_tile(SkeletonGameState.new_game(), "tile.qinghe.blackwind_foothill"), powder.id, 1)
	state = _set_path(state,
		WorldDelta.join_segments(["world", "tiles", "tile.qinghe.blackwind_foothill", "law_heat"]),
		9900)
	var clamped: Dictionary = SkeletonMarket.liquidation_offer(
		state, powder, "crime#000001", crime_defs)
	assert_true(bool(clamped["allowed"]))
	assert_eq(int(clamped["law_heat_delta"]), 100,
		"projection must disclose CrimeLedger's actual clamp, not authored +500")

	var missing: Dictionary = SkeletonMarket.liquidation_offer(
		state, powder, "crime#000001", {})
	assert_false(bool(missing["allowed"]))
	assert_eq(String(missing["reason"]), SkeletonMarket.REASON_CRIME_UNAVAILABLE)
	assert_false(bool(missing["consequence_available"]))
	var duplicate_state: Dictionary = _apply(state, WorldDelta.from_dict({
		"target_path": "wanted.crimes", "op": "append", "value": "crime#000001",
		"source_system": "test", "reason": "fixture_prior_crime",
	}))
	var duplicate: Dictionary = SkeletonMarket.liquidation_offer(
		duplicate_state, powder, "crime#000001", crime_defs)
	assert_push_error("已在 wanted.crimes 台账")
	assert_false(bool(duplicate["allowed"]))
	assert_eq(String(duplicate["reason"]), SkeletonMarket.REASON_CRIME_UNAVAILABLE)
	assert_eq(SkeletonMain._next_crime_instance_id(["crime#999999"]), "",
		"canonical instance namespace exhaustion must fail closed")
	var bounty_state: Dictionary = state.duplicate(true)
	(bounty_state["wanted"] as Dictionary)["bounty"] = 999999
	assert_true(SkeletonGameState.is_valid(bounty_state))
	assert_eq(int(SkeletonMarket.liquidation_offer(
		bounty_state, powder, "crime#000001", crime_defs)["unit_price"]), 1,
		"the current player's liability must never alter payout")
	var near_max: Dictionary = state.duplicate(true)
	(near_max["wanted"] as Dictionary)["wanted_points"] = SkeletonMarket.MAX_INT - 10
	assert_true(SkeletonGameState.is_valid(near_max))
	var overflow: Dictionary = SkeletonMarket.liquidation_offer(
		near_max, powder, "crime#000001", crime_defs)
	assert_push_error("wanted_points")
	assert_false(bool(overflow["allowed"]))
	assert_eq(String(overflow["reason"]), SkeletonMarket.REASON_CRIME_UNAVAILABLE)


func test_illicit_liquidation_rejects_semantically_wrong_value_at_every_leg() -> void:
	var powder: LtItemDef = SkeletonGameState.load_item_defs()["item.consumable.duyao_fen"]
	var crime_defs: Dictionary = SkeletonGameState.load_crime_defs()
	var state: Dictionary = _with_nonempty_cursors(_own(
		_at_tile(SkeletonGameState.new_game(), "tile.qinghe.blackwind_foothill"),
		powder.id, 1))
	var plan: Dictionary = SkeletonMarket.plan_liquidation(
		state, powder.id, "crime#000001", crime_defs)
	var before_hash: String = StateHash.of(state)
	var before_cursors: Dictionary = state[SkeletonGameState.RNG_CURSORS_KEY].duplicate(true)
	for i in SkeletonMarket.LIQUIDATION_DELTA_COUNT:
		var broken_deltas: Array = (plan["deltas"] as Array).duplicate()
		broken_deltas[i] = WorldDelta.from_dict({
			"target_path": "battles_fought", "op": "set",
			"value": int(state["battles_fought"]),
			"source_system": "test", "reason": "valid_but_wrong_leg_%d" % i,
		})
		var broken_plan := {"deltas": broken_deltas, "settlement": plan["settlement"]}
		assert_null(SkeletonMain._commit_liquidation_plan(
			state, broken_plan, crime_defs), "leg %d must be authenticated before apply" % i)
		assert_push_error("不是 canonical plan")
		assert_eq(StateHash.of(state), before_hash,
			"a valid reducer no-op must still be rejected before leg %d can escape" % i)
		assert_eq(state[SkeletonGameState.RNG_CURSORS_KEY], before_cursors)


func _assert_external_conservation(before: Dictionary, after: Dictionary, settlement: Dictionary) -> void:
	var coin_delta: int = int(after[SkeletonGameState.COIN_KEY]) - int(before[SkeletonGameState.COIN_KEY])
	assert_eq(coin_delta + int(settlement["external_coin_sink"]) - int(settlement["external_coin_source"]), 0)
	var item_id: String = String(settlement["item_id"])
	var before_owned: Dictionary = (before["inventory"] as Dictionary)["owned"]
	var after_owned: Dictionary = (after["inventory"] as Dictionary)["owned"]
	var item_delta: int = int(after_owned.get(item_id, 0)) - int(before_owned.get(item_id, 0))
	assert_eq(item_delta + int(settlement["external_item_sink"]) - int(settlement["external_item_source"]), 0)


func _coin_at(state: Dictionary, amount: int) -> Dictionary:
	return _apply(state, WorldDelta.from_dict({
		"target_path": SkeletonGameState.COIN_KEY, "op": "set", "value": amount,
		"source_system": "test", "reason": "fixture_coin",
	}))


func _satiety_at(state: Dictionary, amount: int) -> Dictionary:
	return _apply(state, WorldDelta.from_dict({
		"target_path": SkeletonGameState.SATIETY_KEY, "op": "set", "value": amount,
		"source_system": "test", "reason": "fixture_satiety",
	}))


func _hp_at(state: Dictionary, amount: int) -> Dictionary:
	return _apply(state, WorldDelta.from_dict({
		"target_path": "player.stats.hp", "op": "set", "value": amount,
		"source_system": "test", "reason": "fixture_hp",
	}))


func _at_tile(state: Dictionary, tile_id: String) -> Dictionary:
	return _apply(state, WorldDelta.from_dict({
		"target_path": "player_tile", "op": "set", "value": tile_id,
		"source_system": "test", "reason": "fixture_tile",
	}))


func _own(state: Dictionary, item_id: String, count: int) -> Dictionary:
	var path: String = WorldDelta.join_segments(["inventory", "owned", item_id])
	return _apply(state, WorldDelta.from_dict({
		"target_path": path, "op": "set", "value": count,
		"source_system": "test", "reason": "fixture_owned",
	}))


func _set_path(state: Dictionary, target_path: String, value: Variant) -> Dictionary:
	return _apply(state, WorldDelta.from_dict({
		"target_path": target_path, "op": "set", "value": value,
		"source_system": "test", "reason": "fixture_path",
	}))


func _with_nonempty_cursors(state: Dictionary) -> Dictionary:
	var out: Dictionary = state.duplicate(true)
	out[SkeletonGameState.RNG_CURSORS_KEY] = {"world": "123456789", "loot": "-42"}
	assert_true(SkeletonGameState.is_valid(out))
	return out


func _apply(state: Dictionary, delta: WorldDelta) -> Dictionary:
	var next: Variant = Reducer.apply(state, [delta])
	assert_not_null(next)
	return next as Dictionary
