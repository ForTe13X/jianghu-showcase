extends GutTest
## Arranged rich-world location is a unit fixture. Battles below use actual
## source content and accepted reducer steps, never edited HP or terminal flags.
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Geometry = preload("res://labs/skeleton_lab/locations/escort_ledger_geometry.gd")
const Source = preload("res://game/battle/escort_ledger_source_admission.gd")
const Tx = preload("res://game/battle/escort_ledger_transaction.gd")
const Protocol = preload("res://game/battle/escort_ledger_battle_protocol.gd")
const Gear = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const Martial = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const MartialRules = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Hash = preload("res://core/state_hash.gd")
const DIR := "user://test_escort_ledger_source_transaction"
var _base: Dictionary = {}
var _pending: Dictionary = {}
var _prepared: Dictionary = {}
var _played: Dictionary = {}


func before_all() -> void:
	var adopted := World.plan_upgrade_rich_build(World.new_game(91), Gear.load_v2())
	assert_true(adopted.get("ok", false), str(adopted.get("diagnostic")))
	if not adopted.get("ok", false): return
	var placed: Dictionary = Reducer.apply(adopted["candidate_state"], [WorldDelta.from_dict({
		"target_path": "player_tile", "op": "set", "value": Geometry.TILE_ID,
		"source_system": "test", "reason": "arranged_ledger_source_tile"})])
	var entered := World.plan_enter_escort_ledger(placed, Geometry.definition())
	assert_true(entered.get("ok", false), str(entered.get("diagnostic")))
	if not entered.get("ok", false): return
	_base = _walk(entered["candidate_state"], [12, 10])
	var begun := Tx.begin(_base, "saber")
	assert_true(begun.get("ok", false), str(begun.get("diagnostic")))
	if not begun.get("ok", false): return
	_pending = begun["candidate_state"]
	_prepared = Tx.prepare(_pending)
	assert_true(_prepared.get("ok", false), str(_prepared.get("diagnostic")))


func after_each() -> void:
	var directory := DirAccess.open(DIR)
	if directory != null:
		for name: String in directory.get_files(): directory.remove(name)
		DirAccess.remove_absolute(DIR)


func _walk(world: Dictionary, goal: Array) -> Dictionary:
	var start: Array = World.escort_ledger_visit(world)["cell"]
	var frontier: Array = [start]
	var paths := {str(start): [start]}
	var bodies := World.escort_ledger_room_actors(world)
	while not frontier.is_empty():
		var at: Array = frontier.pop_front()
		if at == goal: break
		for cell: Array in Geometry.cardinal_neighbors(at):
			if paths.has(str(cell)): continue
			var occupied := false
			for id: String in ["saber", "crossbow"]:
				if int(bodies[id]["hp"]) > 0 and bodies[id]["cell"] == cell: occupied = true
			if occupied: continue
			paths[str(cell)] = (paths[str(at)] as Array).duplicate(true) + [cell]
			frontier.append(cell)
	assert_true(paths.has(str(goal)), "actual free cardinal route exists")
	if not paths.has(str(goal)): return {}
	var next := world
	var route: Array = paths[str(goal)]
	for index: int in range(1, route.size()):
		var from: Array = route[index - 1]
		var to: Array = route[index]
		var plan := World.plan_step_escort_ledger(next, [to[0] - from[0], to[1] - from[1]], from, Geometry.definition())
		assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
		if not plan.get("ok", false): return {}
		next = plan["candidate_state"]
	return next


func _command(state: Dictionary, id: String, kind: String, payload: Dictionary) -> Dictionary:
	var seq := int(state["actors"][id]["last_command_seq"]) + 1
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "ledger_test_%s_%d" % [id, seq], "actor_id": id,
		"source": "manual" if id == "player" else "npc", "kind": kind, "payload": payload}


func _checkpoint(world: Dictionary, state: Dictionary, transcript: Dictionary) -> Dictionary:
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured.get("ok", false), str(captured.get("diagnostic")))
	if not captured.get("ok", false): return {}
	var planned := Tx.checkpoint(world, Codec.encode_checkpoint(captured["checkpoint"]), transcript)
	assert_true(planned.get("ok", false), str(planned.get("diagnostic")))
	return planned.get("candidate_state", {})


## One real autonomous reducer run, checkpointed in bounded replay segments.
## The player uses the real auto mode and offered cards; no outcome is forced.
func _actual_terminal() -> Dictionary:
	if not _played.is_empty(): return _played
	var world := _pending.duplicate(true)
	var state: Dictionary = _prepared["state"].duplicate(true)
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	var segment_steps := 0
	var checkpoints := 0
	for index: int in range(10000):
		if Tx.terminal_drain_diagnostic(state).is_empty():
			if segment_steps > 0: world = _checkpoint(world, state, transcript)
			_played = {"world": world, "state": state, "steps": index, "checkpoints": checkpoints}
			return _played
		var commands: Array[Dictionary] = []
		if state["phase"] == "draft":
			for id: String in state["draft_pending_actors"]:
				var offered: Array = state["actors"][id]["deck_state"]["candidates"]
				commands.append(_command(state, id, "draft_commit", {"card_instance_ids": offered.slice(0, mini(3, offered.size()))}))
		elif state["actors"]["player"]["control_mode"] != "auto":
			commands.append(_command(state, "player", "set_mode", {"mode": "auto"}))
		var result := Step.step(state, commands)
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return {}
		var recorded := Codec.append_step(transcript, state, commands, result)
		assert_true(recorded.get("ok", false), str(recorded.get("diagnostic")))
		if not recorded.get("ok", false): return {}
		transcript = recorded["transcript"]
		state = result["state"]
		segment_steps += 1
		if segment_steps >= 120:
			world = _checkpoint(world, state, transcript)
			if world.is_empty(): return {}
			transcript = Codec.begin(state)["transcript"]
			segment_steps = 0
			checkpoints += 1
	fail_test("actual source auto run did not reach a drained terminal within 10000 accepted steps")
	return {}


func test_source_preserves_actual_owned_player_geometry_and_never_grants_unowned_lightness() -> void:
	assert_false(_base.is_empty())
	if _base.is_empty(): return
	var before := Hash.of(_base)
	var plan := Source.plan_start(_base, "saber")
	assert_true(plan["ok"], plan["diagnostic"])
	var setup: Dictionary = plan["request"]["setup_snapshot"]
	assert_eq(setup["geometry"], Geometry.definition())
	assert_eq(setup["visit_before"], World.escort_ledger_visit(_base))
	assert_eq(setup["build_snapshot"]["inventory_hash"], Hash.of(_base[World.INVENTORY_KEY]))
	assert_eq(setup["source_participant_map"], Protocol.PARTICIPANT_MAP)
	var opening: Dictionary = _prepared["state"]
	assert_eq([opening["actors"]["player"]["cell_x"], opening["actors"]["player"]["cell_y"]], [12, 10])
	assert_eq(opening["actors"]["player"]["stats"]["hp"], World.player_hp(_base))
	assert_eq(opening["actors"]["player"]["stats"]["qi"], _base["player"][World.PLAYER_CURRENT_QI_KEY])
	assert_eq(opening["actors"]["player"]["lightness_tags"], [])
	for card: Dictionary in setup["player_deck"]["cards"]: assert_ne(card["skill_id"], "rt.skill.escort_zhuifeng_v1")
	assert_eq(opening["actors"]["saber"]["stats"]["hp_max"], 65)
	assert_eq(opening["actors"]["crossbow"]["stats"]["hp_max"], 55)
	assert_eq(Hash.of(_base), before)


func test_source_rederives_frozen_setup_and_current_pose_and_refuses_changed_intent() -> void:
	var admitted := Source.plan_start(_base, "saber")
	assert_true(admitted["ok"])
	var request: Dictionary = admitted["request"].duplicate(true)
	var changed: Dictionary = request["setup_snapshot"].duplicate(true)
	changed["scenario"]["units"][1]["stats"]["hp"] += 1
	assert_false(Source.content_for_setup(_base, changed)["ok"])
	request["setup_snapshot"] = changed
	assert_false(Source.build_opening(_base, request, Protocol.BATTLE_PREFIX + "000001", 91)["ok"])
	var moved := World.plan_step_escort_ledger(_base, [0, -1], [12, 10], Geometry.definition())
	assert_true(moved["ok"])
	assert_false(Source.plan_start(moved["candidate_state"], "saber")["ok"])
	assert_false(Source.content_for_setup(moved["candidate_state"], admitted["request"]["setup_snapshot"])["ok"])
	assert_false(Source.plan_start(_base, "crossbow")["ok"], "a distant high gallery target cannot start this source")
	assert_false(Tx.begin(_pending, "saber")["ok"], "existing pending battle cannot allocate again")


func test_owned_study_and_explicit_selection_admit_lightness_without_definition_grant() -> void:
	var catalog := Gear.load_v2()
	var martial := Martial.load_v2()
	var granted := Ledger.plan_grant(_base[World.INVENTORY_KEY], [{"definition_id": "item.manual.zhuifeng_zong", "quantity": 1, "fixed_option_id": ""}],
		{"kind": "test_fixture", "source_id": "test.ledger_owned", "transaction_id": "test:ledger:owned"}, catalog["item_defs"], catalog["affix_defs"])
	assert_true(granted["ok"])
	# This labelled unit inventory grant is not the physical acquisition proof.
	var owned: Dictionary = Reducer.apply_with_dictionary_transitions(_base, [], [{"target_path": "", "key": World.INVENTORY_KEY,
		"expected": _base[World.INVENTORY_KEY], "value": granted["inventory_after"]}])
	var study := World.plan_study_rich_manual(owned, "item.manual.zhuifeng_zong", catalog, martial)
	assert_true(study["ok"], str(study.get("diagnostic")))
	if not study["ok"]: return
	owned = study["candidate_state"]
	assert_eq(Inventory.count(owned[World.INVENTORY_KEY], "item.manual.zhuifeng_zong"), 0)
	var chosen := MartialRules.selection(owned[World.MARTIAL_BUILD_KEY], owned[World.INVENTORY_KEY]["equipped"])
	var edited := MartialRules.edit_selection(owned[World.MARTIAL_BUILD_KEY], owned[World.INVENTORY_KEY], chosen,
		{"kind": "add_card", "technique_id": "skill.lightness.zhuifeng_zong", "target_option_id": "", "condition_option_ids": []}, martial)
	assert_true(edited["ok"])
	var applied := World.plan_apply_rich_build(owned, edited["selection"], "", catalog, martial)
	assert_true(applied["ok"], str(applied.get("diagnostic")))
	if not applied["ok"]: return
	var ready := Tx.begin(applied["candidate_state"], "saber")
	assert_true(ready["ok"], str(ready.get("diagnostic")))
	if not ready["ok"]: return
	var restored := Tx.prepare(ready["candidate_state"])
	assert_true(restored["ok"])
	assert_eq(restored["state"]["actors"]["player"]["lightness_tags"], ["zhuifeng"])
	assert_true(restored["state"]["actors"]["player"]["deck_state"]["skill_by_instance"].values().has("rt.skill.escort_zhuifeng_v1"))


func test_seed_allocation_replay_checkpoint_cold_save20_and_failed_proof_preserve_inputs() -> void:
	var rng := RngService.new(World.run_seed(_base))
	rng.restore_cursors(World.decode_rng_cursors(_base[World.RNG_CURSORS_KEY]))
	var expected := rng.stream("battle").next_int(0, 2147483647)
	assert_eq(_pending[World.ACTIVE_BATTLE_KEY]["seed"], expected)
	assert_eq(_pending[World.RNG_CURSORS_KEY], World.encode_rng_cursors(rng.snapshot_cursors()))
	assert_eq(_pending[World.RNG_CURSORS_KEY].get("loot", ""), _base[World.RNG_CURSORS_KEY].get("loot", ""))
	var before := Hash.of(_pending)
	var opening: Dictionary = _prepared["state"]
	var transcript: Dictionary = Codec.begin(opening)["transcript"]
	var commands: Array[Dictionary] = []
	for id: String in opening["draft_pending_actors"]:
		commands.append(_command(opening, id, "draft_commit", {"card_instance_ids": []}))
	var stepped := Step.step(opening, commands)
	assert_true(stepped["ok"])
	var recorded := Codec.append_step(transcript, opening, commands, stepped)
	assert_true(recorded["ok"])
	var captured := Codec.capture_checkpoint(stepped["state"])
	assert_true(captured["ok"])
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	var committed := Tx.checkpoint(_pending, payload, recorded["transcript"])
	assert_true(committed["ok"], str(committed.get("diagnostic")))
	if not committed["ok"]: return
	var bad: Dictionary = recorded["transcript"].duplicate(true)
	bad["steps"][0]["state_hash"] = "0".repeat(64)
	assert_false(Tx.checkpoint(_pending, payload, bad)["ok"])
	assert_eq(Hash.of(_pending), before)
	assert_true(SaveManager.save(DIR, committed["candidate_state"]))
	var envelope: Dictionary = SaveManager.read_envelope(DIR.path_join("save.json"))
	assert_eq(envelope["save_version"], 23)
	var cold: Dictionary = SaveManager.load_latest(DIR, World.save_state_migrations())
	assert_eq(cold, committed["candidate_state"])
	assert_eq(Tx.prepare(cold)["state"], stepped["state"])
	assert_true(Tx.checkpoint(cold, payload, recorded["transcript"])["already_committed"])
	assert_false(Tx.project_terminal(cold)["ok"])


func test_actual_full_reducer_battle_settles_exact_endpoints_costs_and_receipt9_once() -> void:
	var played := _actual_terminal()
	assert_false(played.is_empty())
	if played.is_empty(): return
	var world: Dictionary = played["world"]
	var state: Dictionary = played["state"]
	assert_gt(played["steps"], 0)
	assert_gt(played["checkpoints"], 0)
	assert_eq(Tx.terminal_drain_diagnostic(state), "")
	var projected := Tx.project_terminal(world)
	assert_true(projected["ok"], str(projected.get("diagnostic")))
	if not projected["ok"]: return
	var before := Hash.of(world)
	var settled := Tx.settle(world)
	assert_true(settled["ok"], str(settled.get("diagnostic")))
	if not settled["ok"]: return
	var after: Dictionary = settled["candidate_state"]
	assert_eq(settled["receipt"]["schema_version"], 9)
	assert_eq(after[World.ACTIVE_BATTLE_KEY], {})
	assert_eq(after["battles_fought"], world["battles_fought"] + 1)
	assert_eq(after["next_seed"], world["next_seed"])
	assert_eq(after["current_day"], world["current_day"])
	assert_eq(after["wanted"], world["wanted"], "ordinary room combat invents no civilian assault")
	assert_eq(after["player"][World.PLAYER_CURRENT_QI_KEY], state["actors"]["player"]["stats"]["qi"])
	assert_eq(World.player_hp(after), state["actors"]["player"]["stats"]["hp"])
	var returned := World.escort_ledger_room_actors(after)
	for id: String in Protocol.ACTOR_IDS:
		assert_eq(returned[id]["cell"], [state["actors"][id]["cell_x"], state["actors"][id]["cell_y"]])
		assert_eq(returned[id]["hp"], state["actors"][id]["stats"]["hp"])
	assert_eq(Tx.settle(world)["candidate_state"], after, "same-base retry has the same roll and instance IDs")
	var active: Dictionary = world[World.ACTIVE_BATTLE_KEY]
	assert_true(Tx.lookup_receipt(after, active["battle_id"], active["attempt_seq"], projected["outcome_hash"])["already_settled"])
	assert_false(Tx.lookup_receipt(after, active["battle_id"], active["attempt_seq"], "0".repeat(64))["ok"])
	if projected["outcome"]["world_result"] != "win":
		assert_eq(after[World.INVENTORY_KEY], world[World.INVENTORY_KEY])
		assert_eq(after[World.RNG_CURSORS_KEY], world[World.RNG_CURSORS_KEY])
	assert_eq(Hash.of(world), before)


func test_completed_battle_retains_real_room_then_public_leave_reentry_allocates_fresh_attempt_once() -> void:
	var played := _actual_terminal()
	if played.is_empty(): return
	var settled := Tx.settle(played["world"])
	assert_true(settled["ok"])
	if not settled["ok"]: return
	var world: Dictionary = settled["candidate_state"]
	# A natural loss uses the existing owning recovery, with its real permanent
	# cost. No HP fixture edit or promise of an effortless repeat is introduced.
	if not World.can_act(world): world = World.rally(world)
	assert_true(World.can_act(world))
	if not World.can_act(world): return
	assert_false(Source.plan_start(world, "saber")["ok"], "same visit cannot recharge guards")
	world = _walk(world, [11, 17])
	if world.is_empty(): return
	var left := World.plan_leave_escort_ledger(world, [11, 17], Geometry.definition())
	assert_true(left["ok"])
	var entered := World.plan_enter_escort_ledger(left["candidate_state"], Geometry.definition())
	assert_true(entered["ok"])
	world = _walk(entered["candidate_state"], [12, 10])
	if world.is_empty(): return
	var sequence: int = world[World.NEXT_ATTEMPT_SEQ_KEY]
	var rng := RngService.new(World.run_seed(world))
	rng.restore_cursors(World.decode_rng_cursors(world[World.RNG_CURSORS_KEY]))
	var expected_seed := rng.stream("battle").next_int(0, 2147483647)
	var fresh := Tx.begin(world, "saber")
	assert_true(fresh["ok"], str(fresh.get("diagnostic")))
	if not fresh["ok"]: return
	assert_eq(fresh["candidate_state"][World.ACTIVE_BATTLE_KEY]["attempt_seq"], sequence)
	assert_eq(fresh["candidate_state"][World.ACTIVE_BATTLE_KEY]["seed"], expected_seed)
	assert_ne(fresh["candidate_state"][World.ACTIVE_BATTLE_KEY]["battle_id"], played["state"]["battle_id"])
	assert_false(Tx.begin(fresh["candidate_state"], "saber")["ok"])
	assert_eq(world[World.SETTLEMENT_RECEIPTS_KEY], fresh["candidate_state"][World.SETTLEMENT_RECEIPTS_KEY])
