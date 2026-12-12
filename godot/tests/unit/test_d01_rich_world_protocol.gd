extends GutTest
## Staged domain tests only. Real source/catalog/roll definitions are used.
## Terminal arithmetic fixtures edit factory states deliberately; that is not
## host lineage evidence. The separate replay test uses actual reducer steps.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Registry = preload("res://game/battle/world_encounter_source_registry.gd")
const V1 = preload("res://game/battle/d01_world_encounter_source_admission.gd")
const V2 = preload("res://game/battle/d01_world_encounter_source_admission_v2.gd")
const V3 = preload("res://game/battle/d01_world_encounter_source_admission_v3.gd")
const Rewards = preload("res://game/battle/world_encounter_reward_policy.gd")
const Outcome = preload("res://game/battle/world_encounter_outcome.gd")
const Settlement = preload("res://game/battle/world_encounter_settlement_candidate.gd")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const BattleReducer = preload("res://labs/combat_rt_lab/runtime/rt_battle_reducer.gd")
const Projectile = preload("res://labs/combat_rt_lab/runtime/rt_projectile_record.gd")
const Session = preload("res://game/battle/d01_world_encounter_session.gd")
const Core = preload("res://core/reducer.gd")
const F = preload("res://tests/unit/rich_build/support_fixture.gd")


func _source(rich: bool = true) -> Dictionary:
	var source := World.new_game(43)
	if rich:
		var adopted := World.plan_upgrade_rich_build(source, Catalog.load())
		assert_true(adopted["ok"], str(adopted.get("diagnostic", "")))
		if not adopted["ok"]: return {}
		source = adopted["candidate_state"].duplicate(true)
	source["player_tile"] = "tile.qinghe.mass_grave"
	assert_true(World.is_valid(source))
	return source


func _begin(source: Dictionary, historical_source: String = "") -> Dictionary:
	var before := StateHash.of(source)
	var admitted: Dictionary = V1.plan_start(source) if historical_source == World.RT_ORDINARY_SOURCE_ADMISSION_ID else (
		V2.plan_start(source) if historical_source == V2.SOURCE_ADMISSION_ID else Registry.plan_start(source))
	assert_true(admitted["ok"], str(admitted.get("diagnostic", "")))
	if not admitted["ok"]: return {}
	var request: Dictionary = admitted["request"]
	var seq: int = source[World.NEXT_ATTEMPT_SEQ_KEY]
	var battle_id := "rt.battle.d01_mass_grave_%06d" % seq
	var rng := RngService.new(World.run_seed(source))
	rng.restore_cursors(World.decode_rng_cursors(source[World.RNG_CURSORS_KEY]))
	var seed := rng.stream("battle").next_int(0, 2147483647)
	# Historical V1's closed request predates source_admission_id. Keep that
	# producer byte/shape contract intact and pin the active identity explicitly.
	var source_id: String = World.RT_ORDINARY_SOURCE_ADMISSION_ID if historical_source == World.RT_ORDINARY_SOURCE_ADMISSION_ID \
		else String(request["source_admission_id"])
	var opening: Dictionary = V1.build_opening(source, request, battle_id, seed) \
		if source_id == World.RT_ORDINARY_SOURCE_ADMISSION_ID else Registry.build_opening(source, request, battle_id, seed)
	assert_true(opening["ok"], str(opening.get("diagnostic", "")))
	if not opening["ok"]: return {}
	var cursors := World.encode_rng_cursors(rng.snapshot_cursors())
	var frozen := source.duplicate(true)
	frozen[World.RNG_CURSORS_KEY] = cursors
	var active := {"schema_version": World.RT_ORDINARY_ACTIVE_BATTLE_SCHEMA_VERSION,
		"battle_id": battle_id, "attempt_seq": seq, "seed": seed,
		"source_admission_id": source_id,
		"world_revision_hash": World.rt_battle_world_revision_hash(frozen), "setup_hash": admitted["setup_hash"],
		"checkpoint_payload": opening["checkpoint_payload"], "checkpoint_seq": 0,
		"reward_snapshot": Rewards.describe(World.RT_ORDINARY_TRIGGER_ID)["reward_snapshot"],
		"frozen_cost_policy": World.rt_ordinary_frozen_cost_policy()}
	for key: String in ["context_kind", "trigger_id", "encounter_id", "participant_map",
			"player_actor_id", "mapping_version", "ruleset_id", "ruleset_version", "content_hash",
			"content_directory", "scenario_id", "setup_snapshot", "return_context"]:
		active[key] = request[key].duplicate(true) if request[key] is Dictionary else request[key]
	var world: Variant = Core.apply_with_dictionary_transitions(source, [WorldDelta.from_dict({
		"target_path": World.NEXT_ATTEMPT_SEQ_KEY, "op": "add", "value": 1, "source_system": "test.d01.rich"})], [
		{"target_path": "", "key": World.ACTIVE_BATTLE_KEY, "expected": {}, "value": active},
		{"target_path": "", "key": World.RNG_CURSORS_KEY, "expected": source[World.RNG_CURSORS_KEY], "value": cursors}])
	assert_true(world is Dictionary and World.is_valid(world))
	assert_eq(StateHash.of(source), before)
	return {"world": world, "opening": opening, "source": source} if world is Dictionary else {}


func _checkpoint(world: Dictionary, state: Dictionary) -> Dictionary:
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured["ok"], str(captured.get("diagnostic", "")))
	if not captured["ok"]: return {}
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	assert_false(payload.is_empty())
	var after: Variant = Core.apply(world, [
		WorldDelta.from_dict({"target_path": "active_battle.checkpoint_payload", "op": "set", "value": payload,
			"source_system": "test.d01.rich"}),
		WorldDelta.from_dict({"target_path": "active_battle.checkpoint_seq", "op": "add", "value": 1,
			"source_system": "test.d01.rich"})])
	assert_true(after is Dictionary and World.is_valid(after))
	return after if after is Dictionary else {}


func _terminal(world: Dictionary, result: String = "player_win") -> Dictionary:
	var prepared := Registry.describe_pending(world)
	assert_true(prepared["ok"], str(prepared.get("diagnostic", "")))
	if not prepared["ok"]: return {}
	var restored := Codec.decode_checkpoint(world[World.ACTIVE_BATTLE_KEY]["checkpoint_payload"], prepared["content"])
	assert_true(restored["ok"])
	if not restored["ok"]: return {}
	var state: Dictionary = restored["state"].duplicate(true)
	# Use the actual public draft step to establish prepared/deck/action ledgers.
	# Terminal time/resources below remain explicitly synthetic arithmetic data;
	# production must instead accept a host-replayed segment and checkpoint CAS.
	var commands: Array[Dictionary] = []
	for actor_id: String in state["draft_pending_actors"]:
		var offers: Array = state["actors"][actor_id]["deck_state"]["candidates"]
		commands.append(F.command(state, "draft_commit", {"card_instance_ids": offers.slice(0, 3)}, actor_id))
	var drafted := Step.step(state, commands)
	assert_true(drafted["ok"], str(drafted.get("diagnostics", [])))
	if not drafted["ok"]: return {}
	state = drafted["state"]
	assert_eq(state["phase"], "action")
	assert_eq(state["draft_pending_actors"], [])
	state["combat_tick"] = state["combat_tick_limit"] if result == "timeout" else 30
	if state.has("spatial_tick"):
		state["spatial_tick"] = int(state["combat_tick"]) - 1
	state["terminal_result"] = result
	state["projectiles"] = []
	state["actors"]["player"]["stats"]["hp"] = maxi(1, state["actors"]["player"]["stats"]["hp"] - 7)
	state["actors"]["player"]["stats"]["qi"] = maxi(0, state["actors"]["player"]["stats"]["qi"] - 11)
	var downed: Array[String] = []
	if result in ["defeat", "draw"]:
		downed.append("player")
	if result in ["player_win", "draw"]:
		downed.append_array(["robber_a", "robber_b"])
	for actor_id: String in downed:
		# Public reducer owns action/support cancellation, HP/downed facts and
		# movement reservations; never construct only half of a downed actor.
		var reduced := BattleReducer.down_actor(state, actor_id, 29)
		assert_true(reduced.get("state") is Dictionary)
		if not reduced.get("state") is Dictionary: return {}
		state = reduced["state"]
	return {"world": _checkpoint(world, state), "state": state, "content": prepared["content"]}


func test_registry_selects_actual_rich_pair_but_keeps_historical_explicit_sources() -> void:
	var rich := _source()
	var planned := Registry.plan_start(rich, World.RT_ORDINARY_TRIGGER_ID)
	assert_true(planned["ok"], str(planned.get("diagnostic", "")))
	if not planned["ok"]: return
	assert_eq(planned["request"]["source_admission_id"], V3.SOURCE_ADMISSION_ID)
	assert_eq(planned["request"]["mapping_version"], 3)
	assert_eq(planned["request"]["content_hash"], planned["request"]["setup_snapshot"]["materialized_content_hash"])
	assert_ne(planned["request"]["content_hash"], V3.BASE_CONTENT_HASH)
	assert_false(Registry.plan_start(rich, "enc.qinghe.not_grave_robbers")["ok"])
	var old := _source(false)
	assert_eq(Registry.plan_start(old)["request"]["source_admission_id"], V2.SOURCE_ADMISSION_ID)
	for source_id: String in [World.RT_ORDINARY_SOURCE_ADMISSION_ID, V2.SOURCE_ADMISSION_ID]:
		var fixture := _begin(old, source_id)
		if fixture.is_empty(): return
		var world: Dictionary = fixture["world"]
		assert_eq(Registry.describe_pending(world)["descriptor"]["source_admission_id"], source_id)
		assert_eq(World.save_state_migrations()[13].call(world), world, "real old pending remains an identity migration")
	assert_eq(SaveManager.CURRENT_SAVE_VERSION, 23)
	var fresh := World.new_hex_game(43)
	assert_true(Inventory.is_valid(fresh[World.INVENTORY_KEY]), "fresh production owns the V2/martial pair")
	assert_true(fresh.has(World.MARTIAL_BUILD_KEY))
	assert_true(LtInventory.is_valid(World.new_game(43)[World.INVENTORY_KEY]), "historical initializer remains V1")


func test_source3_active4_setup2_cold_rebuild_and_closed_pins() -> void:
	var fixture := _begin(_source())
	if fixture.is_empty(): return
	var world: Dictionary = fixture["world"]
	var cold: Dictionary = _integers(JSON.parse_string(JSON.stringify(world)))
	assert_eq(cold, world)
	var prepared := Registry.describe_pending(cold)
	assert_true(prepared["ok"], str(prepared.get("diagnostic", "")))
	if not prepared["ok"]: return
	var active: Dictionary = cold[World.ACTIVE_BATTLE_KEY]
	assert_eq(active["schema_version"], 4)
	assert_eq(active["setup_snapshot"]["schema_version"], 2)
	for key: String in Registry.DESCRIPTOR_PINS: assert_eq(prepared["descriptor"][key], active[key])
	assert_true(Codec.decode_checkpoint(active["checkpoint_payload"], prepared["content"])["ok"])
	for mutation: String in ["mapping", "setup_schema", "build_hash", "extra", "content"]:
		var forged := world.duplicate(true)
		var changed: Dictionary = forged[World.ACTIVE_BATTLE_KEY]
		match mutation:
			"mapping": changed["mapping_version"] = 2
			"setup_schema": changed["setup_snapshot"]["schema_version"] = 1
			"build_hash": changed["setup_snapshot"]["build_snapshot"]["inventory_hash"] = "f".repeat(64)
			"extra": changed["setup_snapshot"]["future_fact"] = true
			"content": changed["content_hash"] = V3.BASE_CONTENT_HASH
		changed["setup_hash"] = StateHash.of(changed["setup_snapshot"])
		assert_false(World.is_valid(forged), "closed source3 structural branch refuses " + mutation)
	assert_eq(world, cold)


func test_v3_checkpoint_submission_uses_actual_saved_base_and_exact_reducer_segment() -> void:
	var fixture := _begin(_source())
	if fixture.is_empty(): return
	var world: Dictionary = fixture["world"]
	var state: Dictionary = fixture["opening"]["state"]
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	var commands: Array[Dictionary] = []
	for actor_id: String in state["draft_pending_actors"]:
		var offers: Array = state["actors"][actor_id]["deck_state"]["candidates"]
		commands.append(F.command(state, "draft_commit", {"card_instance_ids": offers.slice(0, 3)}, actor_id))
	for input: Array in [commands, []]:
		var stepped := Step.step(state, input)
		assert_true(stepped["ok"], str(stepped.get("diagnostics", [])))
		if not stepped["ok"]: return
		var recorded := Codec.append_step(transcript, state, input, stepped)
		assert_true(recorded["ok"])
		if not recorded["ok"]: return
		transcript = recorded["transcript"]
		state = stepped["state"]
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured["ok"])
	if not captured["ok"]: return
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	var verified := Registry.verify_checkpoint_submission(world, payload, transcript)
	assert_true(verified["ok"], str(verified.get("diagnostic", "")))
	if verified["ok"]: assert_eq(verified["state"], state)
	var forged := transcript.duplicate(true)
	forged["steps"][0]["state_hash"] = "e".repeat(64)
	assert_false(Registry.verify_checkpoint_submission(world, payload, forged)["ok"])
	assert_false(Outcome.project(world)["ok"], "an opening checkpoint is never terminal settlement authority")


func test_rich_win_preserves_old_reward_report_cursor_and_public_ledger_grant() -> void:
	var pending := _begin(_source())
	if pending.is_empty(): return
	var terminal := _terminal(pending["world"])
	if terminal.is_empty() or terminal["world"].is_empty(): return
	var world: Dictionary = terminal["world"]
	var before := StateHash.of(world)
	var reward := Rewards.matches_snapshot(World.RT_ORDINARY_TRIGGER_ID, world[World.ACTIVE_BATTLE_KEY]["reward_snapshot"])
	assert_true(reward["ok"])
	if not reward["ok"]: return
	var rng := RngService.new(World.run_seed(world))
	rng.restore_cursors(World.decode_rng_cursors(world[World.RNG_CURSORS_KEY]))
	var expected: Dictionary = LtLootSystem.roll(reward["table"], rng)
	var planned := Settlement.plan(world)
	assert_true(planned["ok"], str(planned.get("diagnostic", "")))
	if not planned["ok"]: return
	var receipt: Dictionary = planned["receipt"]
	var payload: Dictionary = receipt["receipt_payload"]
	var candidate: Dictionary = planned["candidate_state"]
	assert_eq(receipt["schema_version"], 3)
	assert_eq(payload["schema_version"], 2)
	assert_eq(payload["loot_report"], expected, "weighted rows then guaranteed item order remains exact")
	assert_eq(candidate[World.RNG_CURSORS_KEY], World.encode_rng_cursors(rng.snapshot_cursors()))
	var catalog := Catalog.load()
	var rows: Array[Dictionary] = []
	for item_id: String in expected["items"]: rows.append({"definition_id": item_id, "quantity": 1, "fixed_option_id": ""})
	var grant := Ledger.plan_grant(world[World.INVENTORY_KEY], rows, payload["inventory_grant"]["origin"],
		catalog["item_defs"], catalog["affix_defs"])
	assert_true(grant["ok"])
	if not grant["ok"]: return
	assert_eq(candidate[World.INVENTORY_KEY], grant["inventory_after"])
	assert_eq(payload["inventory_grant"]["assigned_instance_ids"], grant["receipt"]["assigned_instance_ids"])
	assert_gte(payload["inventory_grant"]["assigned_instance_ids"].size(), 1, "the actual guaranteed old sword becomes a concrete instance")
	var proof: Dictionary = payload["inventory_grant"]
	assert_eq(proof["next_instance_seq_after"], proof["next_instance_seq_before"] + proof["assigned_instance_ids"].size())
	for index: int in proof["assigned_instance_ids"].size():
		var instance_id: String = proof["assigned_instance_ids"][index]
		assert_eq(instance_id, Inventory.instance_id(proof["next_instance_seq_before"] + index))
		assert_eq(proof["assigned_instances"][instance_id], candidate[World.INVENTORY_KEY]["instances"][instance_id])
		assert_eq(proof["assigned_instances"][instance_id]["origin"]["ordinal"], index)
		assert_eq(proof["assigned_instances"][instance_id]["origin"]["transaction_id"], "rt.reward:" + receipt["battle_id"])
	assert_eq(candidate["player"]["stats"]["hp"], terminal["state"]["actors"]["player"]["stats"]["hp"])
	assert_eq(candidate["player"]["current_qi"], terminal["state"]["actors"]["player"]["stats"]["qi"])
	assert_eq(candidate["battles_fought"], world["battles_fought"] + 1)
	assert_eq(candidate["next_seed"], world["next_seed"])
	assert_eq(candidate["current_day"], world["current_day"])
	assert_eq(candidate[World.ACTIVE_BATTLE_KEY], {})
	assert_eq(StateHash.of(world), before, "planning changes no live RNG or instance sequence")
	assert_eq(Settlement.plan(world)["candidate_state"], candidate, "same-base detached retries allocate the same IDs")


func test_nonwin_rich_settlement_preserves_inventory_and_loot_cursor_with_existing_loss_policy() -> void:
	for result: String in ["defeat", "draw", "timeout"]:
		var pending := _begin(_source())
		if pending.is_empty(): return
		var terminal := _terminal(pending["world"], result)
		if terminal.is_empty() or terminal["world"].is_empty(): return
		var world: Dictionary = terminal["world"]
		var planned := Settlement.plan(world)
		assert_true(planned["ok"], str(planned.get("diagnostic", "")))
		if not planned["ok"]: return
		var after: Dictionary = planned["candidate_state"]
		assert_eq(after[World.INVENTORY_KEY], world[World.INVENTORY_KEY])
		assert_eq(after[World.RNG_CURSORS_KEY], world[World.RNG_CURSORS_KEY])
		assert_eq(planned["receipt"]["receipt_payload"]["inventory_grant"]["assigned_instance_ids"], [])
		assert_eq(planned["receipt"]["receipt_payload"]["loot_report"]["items"], [])
		assert_eq(after["battles_fought"], world["battles_fought"] + 1)
		if result in ["defeat", "draw"]:
			assert_eq(after["player"]["stats"]["hp"], 0)
			assert_eq(after["player"]["hp_max"], world["player"]["hp_max"] - World.collapse_bruise(
				world["player"]["stats"]["hp"], world["player"]["hp_max"]))


func test_allocator_failure_discards_working_roll_and_keeps_whole_original_world() -> void:
	var source := _source()
	source[World.INVENTORY_KEY]["next_instance_seq"] = World.INT64_MAX
	assert_true(World.is_valid(source), "a saturated sequence is preserved, never truncated")
	var pending := _begin(source)
	if pending.is_empty(): return
	var terminal := _terminal(pending["world"])
	if terminal.is_empty() or terminal["world"].is_empty(): return
	var world: Dictionary = terminal["world"]
	var before := StateHash.of(world)
	var cursors: Dictionary = world[World.RNG_CURSORS_KEY].duplicate(true)
	var rejected := Settlement.plan(world)
	assert_false(rejected["ok"], "the real guaranteed equipment cannot allocate beyond INT64_MAX")
	assert_string_contains(rejected["diagnostic"], "grant refused")
	assert_eq(rejected["candidate_state"], {})
	assert_eq(StateHash.of(world), before, "no resource/counter/receipt/inventory half-transaction is adopted")
	assert_eq(world[World.RNG_CURSORS_KEY], cursors, "the local loot roll cursor is discarded with the failed grant")
	assert_eq(world[World.INVENTORY_KEY]["next_instance_seq"], World.INT64_MAX)
	assert_false(world[World.ACTIVE_BATTLE_KEY].is_empty())
	assert_eq(world[World.SETTLEMENT_RECEIPTS_KEY], source[World.SETTLEMENT_RECEIPTS_KEY])


func test_receipt3_grant_proof_is_closed_and_cannot_be_mislabeled_as_receipt2() -> void:
	var pending := _begin(_source())
	if pending.is_empty(): return
	var terminal := _terminal(pending["world"])
	if terminal.is_empty() or terminal["world"].is_empty(): return
	var planned := Settlement.plan(terminal["world"])
	assert_true(planned["ok"], str(planned.get("diagnostic", "")))
	if not planned["ok"]: return
	var candidate: Dictionary = planned["candidate_state"]
	var battle_id: String = planned["receipt"]["battle_id"]
	for mutation: String in ["receipt2", "id", "sequence", "origin", "report", "extra"]:
		var forged := candidate.duplicate(true)
		var receipt: Dictionary = forged[World.SETTLEMENT_RECEIPTS_KEY][battle_id]
		var proof: Dictionary = receipt["receipt_payload"]["inventory_grant"]
		match mutation:
			"receipt2": receipt["schema_version"] = 2
			"id": proof["assigned_instance_ids"][0] = Inventory.instance_id(999)
			"sequence": proof["next_instance_seq_after"] += 1
			"origin": proof["origin"]["transaction_id"] = "another.attempt"
			"report": proof["loot_report_hash"] = "e".repeat(64)
			"extra": proof["future_grant"] = true
		assert_false(World.is_valid(forged), "receipt proof refuses " + mutation)
	assert_true(World.is_valid(candidate))


func test_durable_receipt_lookup_precedes_source_rebuild_and_newer_pending_attempt() -> void:
	var pending := _begin(_source())
	if pending.is_empty(): return
	var terminal := _terminal(pending["world"])
	if terminal.is_empty() or terminal["world"].is_empty(): return
	var planned := Settlement.plan(terminal["world"])
	if not planned["ok"]:
		assert_true(planned["ok"], str(planned.get("diagnostic", "")))
		return
	var settled: Dictionary = planned["candidate_state"].duplicate(true)
	var receipt: Dictionary = planned["receipt"]
	var newer := _begin(settled)
	if newer.is_empty(): return
	var current: Dictionary = newer["world"]
	var before := StateHash.of(current)
	var found := Settlement.lookup_receipt(current, receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"])
	assert_true(found["ok"] and found["found"] and found["already_settled"])
	assert_eq(found["receipt"], receipt)
	assert_eq(StateHash.of(current), before)
	var unsupported := settled.duplicate(true)
	unsupported["player"]["loadout_id"] = "npc.qinghe.chen_yu.control"
	assert_true(World.is_valid(unsupported))
	assert_false(Registry.plan_start(unsupported)["ok"], "this preserved preset deliberately has no rich source mapping")
	assert_true(Settlement.lookup_receipt(unsupported, receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"])["found"],
		"the durable receipt remains available when starting the current source cannot succeed")
	assert_false(Settlement.lookup_receipt(settled, receipt["battle_id"], receipt["attempt_seq"], "f".repeat(64))["ok"])


func test_v13_writer_gate_rejects_future_receipt_even_with_legacy_inventory() -> void:
	var pending := _begin(_source())
	if pending.is_empty(): return
	var terminal := _terminal(pending["world"])
	if terminal.is_empty() or terminal["world"].is_empty(): return
	var planned := Settlement.plan(terminal["world"])
	if not planned["ok"]:
		assert_true(planned["ok"], str(planned.get("diagnostic", "")))
		return
	var legacy := _source(false)
	legacy[World.NEXT_ATTEMPT_SEQ_KEY] = planned["receipt"]["attempt_seq"] + 1
	legacy[World.SETTLEMENT_RECEIPTS_KEY][planned["receipt"]["battle_id"]] = planned["receipt"].duplicate(true)
	assert_true(World.is_valid(legacy), "current shape validation is separate from historical writer compatibility")
	assert_null(World.save_state_migrations()[13].call(legacy))
	assert_push_error("historical state cannot claim source3")


func test_terminal_must_drain_and_session_keeps_all_three_explicit_source_allowlists() -> void:
	var pending := _begin(_source())
	if pending.is_empty(): return
	var terminal := _terminal(pending["world"])
	if terminal.is_empty() or terminal["world"].is_empty(): return
	var state: Dictionary = terminal["state"].duplicate(true)
	# The actual source opts into terrain height. Its released-shot arithmetic
	# fixture must use the public height serializer before testing terminal drain.
	var owner: Dictionary = state["actors"]["robber_a"]
	var released := Projectile.encode_height({"projectile_id": "released", "owner_id": "robber_a",
		"owner_side": "enemy", "x": owner["cell_x"], "y": owner["cell_y"], "dx": 1, "dy": 0,
		"next_tick": int(state["combat_tick"]) + 1, "remaining": 1, "damage": 1, "ticks_per_cell": 1,
		"poise_damage": 0, "can_counter": false, "control_kind": "", "control_ticks": 0,
		"control_chance_bp": 10000, "damage_channel": "physical", "accuracy_mod_bp": 0,
		"damage_element": "neutral", "z0": 96, "dz": 0, "aim_distance": 1, "travelled": 0})
	assert_false(Projectile.decode(released, true).is_empty())
	state["projectiles"] = [released]
	var undrained := _checkpoint(terminal["world"], state)
	if undrained.is_empty(): return
	var projected := Outcome.project(undrained)
	assert_false(projected["ok"])
	assert_string_contains(projected["diagnostic"], "drain")
	assert_false(Settlement.plan(undrained)["ok"])
	assert_eq(Session.D01_RICH_DIRECTORY, V3.CONTENT_DIRECTORY)
	assert_eq(Session.D01_RICH_SCENARIOS, [V3.SCENARIO_ID])
	assert_eq(Session.D01_DIRECTORY, V1.CONTENT_DIRECTORY)
	assert_eq(Session.D01_LARGE_DIRECTORY, V2.CONTENT_DIRECTORY)


func _integers(value: Variant) -> Variant:
	if value is Dictionary:
		var result: Dictionary = {}
		for key: String in value: result[key] = _integers(value[key])
		return result
	if value is Array:
		var result: Array = []
		for item: Variant in value: result.append(_integers(item))
		return result
	return int(value) if typeof(value) == TYPE_FLOAT else value
