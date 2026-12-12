extends GutTest
## Actual public source/reducer/replay/settlement path from full source HP.
## Only initial player locality is arranged. This is not native/human input.
const Injury = preload("res://tests/unit/support/resident_injury_test_world.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Catalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Source = preload("res://game/battle/local_civilian_source_v6.gd")
const Tx = preload("res://game/battle/local_civilian_injury_transaction.gd")
const Protocol = preload("res://game/battle/local_civilian_battle_protocol_v6.gd")
const Hash = preload("res://core/state_hash.gd")
const A_HE := "npc.qinghe.a_he"
const LIN := "npc.qinghe.lin_wan"
const TEST_DIR := "user://test_resident_injury_world_transaction"
const ModeStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const ModeCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const ModePursuitCase = preload("res://tests/unit/support/civil_pursuit_test_world.gd")
const ModeLuFixture = preload("res://tests/unit/lu_qing_companion_fixture.gd")


func after_each() -> void:
	for name: String in ["save.json", "save.1.json", "save.2.json", "save.tmp.json"]:
		var path: String = TEST_DIR.path_join(name)
		if FileAccess.file_exists(path): DirAccess.remove_absolute(path)
	if DirAccess.dir_exists_absolute(TEST_DIR): DirAccess.remove_absolute(TEST_DIR)


func test_real_full_source_opening_and_checkpoint_cannot_grant_or_heal_persistent_resources() -> void:
	var ctx: Dictionary = Injury.begun(A_HE)
	assert_true(ctx.get("ok", false), str(ctx.get("diagnostic")))
	if not ctx.get("ok", false): return
	var initial: Dictionary = ctx["initial_world"]
	for row: Dictionary in initial["resident_resources"]["residents"].values():
		assert_eq(row["hp"], row["hp_max"], "every actual resident enters with its real full source HP")
		assert_eq(row["last_battle_id"], "")
	assert_eq(ctx["world"]["active_battle"]["schema_version"], 13)
	assert_eq(ctx["world"]["resident_resources"], initial["resident_resources"])
	var before: String = Hash.of(ctx["world"])
	var prepared: Dictionary = Tx.prepare(ctx["world"], Layout.life_geometry())
	assert_true(prepared.get("ok", false), str(prepared.get("diagnostic")))
	assert_eq(prepared["state"], ctx["state"])
	assert_eq(Hash.of(ctx["world"]), before)
	assert_true(Injury.save_checkpoint(ctx).get("ok", false))
	assert_eq(ctx["world"]["resident_resources"], initial["resident_resources"])
	assert_eq(ctx["world"]["qinghe_town"]["life"]["recoveries"], {})
	var rng := _rng(ctx["world"])
	assert_false(World.plan_advance_civil_time(ctx["world"], 60, Layout.life_geometry(), rng).get("ok", false),
		"an active battle cannot earn a recovery clock")


func test_actual_step_knockdown_replay_and_receipt12_persist_exact_terminal_endpoints_once() -> void:
	var actual: Dictionary = Injury.terminal(A_HE)
	assert_true(actual.get("ok", false), str(actual.get("diagnostic")))
	if not actual.get("ok", false): return
	var checkpoint: Dictionary = actual["checkpoint_world"]
	var terminal: Dictionary = actual["terminal_state"]
	var after: Dictionary = actual["settled_world"]
	var receipt: Dictionary = actual["receipt"]
	assert_true(World.is_valid(checkpoint))
	assert_true(World.is_valid(after))
	assert_eq(Tx.terminal_drain_diagnostic(terminal), "")
	assert_eq(checkpoint["resident_resources"], actual["initial_world"]["resident_resources"], "checkpoint alone cannot commit injury or bed healing")
	assert_eq(after["resident_resources"]["residents"][A_HE]["hp"], terminal["actors"]["resident"]["stats"]["hp"])
	assert_eq(after["resident_resources"]["residents"][A_HE]["qi"], terminal["actors"]["resident"]["stats"]["qi"])
	assert_eq(actual["endpoint_hp"], 0, "real full-HP actor was actually knocked down")
	assert_eq(receipt["schema_version"], 12)
	assert_eq(Protocol.receipt_diagnostic(receipt, receipt["battle_id"], after[World.NEXT_ATTEMPT_SEQ_KEY]), "")
	assert_eq(after["qinghe_town"]["life"]["recoveries"][A_HE]["phase"], "unconscious")
	assert_eq(after["qinghe_town"]["life"]["recoveries"][A_HE]["progress_minutes"], 0)
	assert_eq(after["battles_fought"], actual["initial_world"]["battles_fought"] + 1)
	assert_eq(after["inventory"], actual["initial_world"]["inventory"])
	assert_eq(after["world_rng_cursors"], checkpoint["world_rng_cursors"])
	var dto: Dictionary = receipt["receipt_payload"]["response_settlement"]
	assert_eq(_address(Injury.resident(after, A_HE)), dto["actor_poses"]["resident"], "source terminal endpoint is physical truth, not old home anchor")
	var before: String = Hash.of(after)
	for _retry: int in range(2):
		var lookup: Dictionary = Tx.lookup_receipt(after, receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"])
		assert_true(lookup.get("ok", false) and lookup.get("found", false))
		assert_eq(lookup["receipt"], receipt)
	assert_eq(Hash.of(after), before)
	assert_false(Tx.lookup_receipt(after, receipt["battle_id"], receipt["attempt_seq"], "0".repeat(64)).get("ok", false))


func test_save22_cold_pending_and_settled_reentry_preserve_real_hp_and_reserved_unconscious_body() -> void:
	var actual: Dictionary = Injury.terminal(A_HE)
	assert_true(actual.get("ok", false), str(actual.get("diagnostic")))
	if not actual.get("ok", false): return
	var checkpoint: Dictionary = actual["checkpoint_world"]
	assert_true(SaveManager.save(TEST_DIR, checkpoint))
	var cold_pending: Variant = SaveManager.load_latest(TEST_DIR, World.save_state_migrations())
	assert_eq(cold_pending, checkpoint)
	var prepared: Dictionary = Tx.prepare(cold_pending, Layout.life_geometry())
	assert_true(prepared.get("ok", false), str(prepared.get("diagnostic")))
	if not prepared.get("ok", false): return
	assert_eq(prepared["state"], actual["terminal_state"])
	var repeated: Dictionary = Tx.settle(cold_pending, Layout.life_geometry())
	assert_true(repeated.get("ok", false), str(repeated.get("diagnostic")))
	if not repeated.get("ok", false): return
	assert_eq(repeated["candidate_state"], actual["settled_world"])
	var after: Dictionary = actual["settled_world"]
	assert_true(SaveManager.save(TEST_DIR, after))
	var cold: Variant = SaveManager.load_latest(TEST_DIR, World.save_state_migrations())
	assert_eq(cold, after)
	assert_eq(cold["resident_resources"]["residents"][A_HE]["hp"], 0)
	assert_false(Source.project_source(cold, Layout.life_geometry(), Injury.binding(cold, A_HE)).get("ok", false))
	var other: Dictionary = Source.project_source(cold, Layout.life_geometry(), Injury.binding(cold, LIN))
	assert_true(other.get("ok", false), str(other.get("diagnostic")))
	if not other.get("ok", false): return
	assert_false(other["setup_snapshot"]["participant_map"].values().has(A_HE))
	assert_true(other["setup_snapshot"]["reserved_bodies"].has(A_HE))
	var body: Dictionary = other["setup_snapshot"]["reserved_bodies"][A_HE]
	assert_eq(body["source_cell"], Injury.resident(cold, A_HE)["cell"])
	assert_eq(body["presence"], "unconscious")
	assert_eq(String(other["setup_snapshot"]["geometry_projection"]["terrain"][body["cell"][1]]).substr(body["cell"][0], 1), "#")


func test_real_canonical_minutes_hold59_wake60_then_home_rest_and_later_source_use_exact_one_hp() -> void:
	var actual: Dictionary = Injury.terminal(A_HE)
	assert_true(actual.get("ok", false), str(actual.get("diagnostic")))
	if not actual.get("ok", false): return
	var after: Dictionary = actual["settled_world"]
	var endpoint: Dictionary = _address(Injury.resident(after, A_HE))
	var advanced: Dictionary = Injury.advance(after, 59)
	assert_true(advanced.get("ok", false), str(advanced.get("diagnostic")))
	if not advanced.get("ok", false): return
	var held: Dictionary = advanced["world"]
	assert_eq(held["resident_resources"]["residents"][A_HE]["hp"], 0)
	assert_eq(held["qinghe_town"]["life"]["recoveries"][A_HE]["progress_minutes"], 59)
	assert_eq(_address(Injury.resident(held, A_HE)), endpoint)
	assert_eq(Injury.resident(held, A_HE)["movement_edges"], [])
	assert_true(SaveManager.save(TEST_DIR, held))
	var cold: Variant = SaveManager.load_latest(TEST_DIR, World.save_state_migrations())
	assert_eq(cold, held, "a cold read itself consumes zero recovery minutes")
	var woke: Dictionary = Injury.advance(cold, 1)
	assert_true(woke.get("ok", false), str(woke.get("diagnostic")))
	if not woke.get("ok", false): return
	var awake: Dictionary = woke["world"]
	assert_eq(awake["resident_resources"]["residents"][A_HE]["hp"], 1)
	assert_eq(_address(Injury.resident(awake, A_HE)), endpoint)
	assert_eq(Injury.resident(awake, A_HE)["movement_edges"], [], "wake minute cannot also move the body")
	assert_eq(awake["qinghe_town"]["life"]["recoveries"][A_HE]["phase"], "returning")
	var reentry: Dictionary = Source.project_source(awake, Layout.life_geometry(), Injury.binding(awake, A_HE))
	assert_true(reentry.get("ok", false), str(reentry.get("diagnostic")))
	if reentry.get("ok", false):
		for unit: Dictionary in reentry["setup_snapshot"]["scenario"]["units"]:
			if unit["unit_id"] == "resident": assert_eq(unit["stats"]["hp"], 1, "new materialization does not reset source64/72HP")
	var resting: Dictionary = Injury.at_recovery(A_HE, "resting", 27)
	assert_true(resting.get("ok", false), str(resting.get("diagnostic")))
	if not resting.get("ok", false): return
	var home: Dictionary = _address(Catalog.anchor(String(Catalog.profile(A_HE)["home_anchor"])))
	assert_eq(_address(Injury.resident(resting["world"], A_HE)), home)
	assert_eq(resting["world"]["resident_resources"]["residents"][A_HE]["hp"], 1)
	assert_eq(resting["world"]["qinghe_town"]["life"]["recoveries"][A_HE]["progress_minutes"], 27)
	var healed: Dictionary = Injury.advance(resting["world"], 33)
	assert_true(healed.get("ok", false), str(healed.get("diagnostic")))
	if healed.get("ok", false):
		assert_eq(healed["world"]["resident_resources"]["residents"][A_HE]["hp"], 11)
		assert_eq(healed["world"]["qinghe_town"]["life"]["recoveries"][A_HE]["progress_minutes"], 0)


func test_rehashed_resource_and_recovery_receipt_edits_are_rejected_against_actual_terminal_summary() -> void:
	var actual: Dictionary = Injury.terminal(A_HE)
	assert_true(actual.get("ok", false), str(actual.get("diagnostic")))
	if not actual.get("ok", false): return
	var receipt: Dictionary = actual["receipt"]
	var seq: int = actual["settled_world"][World.NEXT_ATTEMPT_SEQ_KEY]
	for kind: String in ["resource", "episode", "unrelated"]:
		var forged: Dictionary = receipt.duplicate(true)
		var payload: Dictionary = forged["receipt_payload"]
		match kind:
			"resource": payload["resident_resources_after"]["residents"][A_HE]["hp"] = 1
			"episode": payload["recoveries_after"][A_HE]["battle_id"] = "rt.battle.unrelated"
			"unrelated": payload["resident_resources_after"]["residents"][LIN]["hp"] -= 1
		forged["outcome_hash"] = Hash.of(payload)
		assert_ne(Protocol.receipt_diagnostic(forged, forged["battle_id"], seq), "", kind)
	assert_eq(actual["receipt"], receipt, "negative checks cannot mutate the real receipt")


func _address(row: Dictionary) -> Dictionary:
	return {"site_id": row["site_id"], "floor_id": row["floor_id"], "cell": row["cell"].duplicate()}


func test_world_resource_owner_binds_complete_actual_terminal_export_to_the_same_active() -> void:
	var actual: Dictionary = Injury.terminal(A_HE)
	assert_true(actual.get("ok", false), str(actual.get("diagnostic")))
	if not actual.get("ok", false): return
	var world: Dictionary = actual["checkpoint_world"]
	var payload: Dictionary = actual["receipt"]["receipt_payload"]
	var exported: Dictionary = payload["response_settlement"]
	var rebased: Dictionary = World.plan_civilian_local_terminal(world, Layout.life_geometry(), exported)
	assert_true(rebased.get("ok", false), str(rebased.get("diagnostic")))
	if not rebased.get("ok", false): return
	var town_after: Dictionary = rebased["town_after"]
	for role: String in payload["residents"]:
		var row: Dictionary = payload["residents"][role]
		if row["character_id"] != "npc.qinghe.lu_qing": continue
		var lu_dto := {"schema_version": 1, "battle_id": actual["receipt"]["battle_id"],
			"setup_hash": world["active_battle"]["setup_hash"], "checkpoint_state_hash": Hash.of(actual["terminal_state"]),
			"lu_actor_id": role, "hp": row["hp"], "hp_max": row["hp_max"], "qi": row["qi"], "qi_max": row["qi_max"], "downed_tick": row["downed_tick"]}
		var lu: Dictionary = World.plan_lu_qing_local_terminal_resources(world, Layout.life_geometry(), lu_dto, town_after)
		assert_true(lu.get("ok", false), str(lu.get("diagnostic")))
		if not lu.get("ok", false): return
		assert_eq(lu["companions_after"], payload["companions_after"])
		town_after = lu["town_after"]
	var dto := {"schema_version": 1, "battle_id": actual["receipt"]["battle_id"],
		"setup_hash": world["active_battle"]["setup_hash"], "checkpoint_state_hash": Hash.of(actual["terminal_state"]),
		"residents": payload["residents"].duplicate(true)}
	var before := Hash.of(world)
	var valid: Dictionary = World.plan_civilian_injury_terminal_resources(world, Layout.life_geometry(), dto, town_after, exported)
	assert_true(valid.get("ok", false), str(valid.get("diagnostic")))
	for kind: String in ["battle", "setup", "map", "player"]:
		var forged: Dictionary = exported.duplicate(true)
		match kind:
			"battle": forged["battle_id"] = "rt.battle.local_civilian_v6_unrelated"
			"setup": forged["setup_hash"] = "0".repeat(64)
			"map":
				var removed := false
				for role: String in forged["actor_map"].keys():
					if role.begins_with("resident_"):
						forged["actor_map"].erase(role)
						forged["actor_poses"].erase(role)
						removed = true
						break
				assert_true(removed, "actual extra body makes this an exercised incomplete-map refusal")
			"player": forged["player_pose"]["facing_row"] = (forged["player_pose"]["facing_row"] + 1) % 4
		assert_false(World.plan_civilian_injury_terminal_resources(world, Layout.life_geometry(), dto,
			town_after, forged).get("ok", false), kind)
	assert_eq(Hash.of(world), before)


func test_resource_aware_world_midnight_batch_matches_two_segments_without_extra_seed_or_healing() -> void:
	var actual: Dictionary = Injury.terminal(A_HE)
	assert_true(actual.get("ok", false), str(actual.get("diagnostic")))
	if not actual.get("ok", false): return
	var world: Dictionary = actual["settled_world"]
	var before := Hash.of(world)
	var minutes_to_midnight: int = 1440 - world["qinghe_town"]["life"]["minute_of_day"]
	var batch: Dictionary = Injury.advance(world, minutes_to_midnight + 1)
	var first: Dictionary = Injury.advance(world, minutes_to_midnight - 1)
	assert_true(batch.get("ok", false), str(batch.get("diagnostic")))
	assert_true(first.get("ok", false), str(first.get("diagnostic")))
	if not batch.get("ok", false) or not first.get("ok", false): return
	var second: Dictionary = Injury.advance(first["world"], 2)
	assert_true(second.get("ok", false), str(second.get("diagnostic")))
	if not second.get("ok", false): return
	assert_eq(batch["world"], second["world"])
	assert_eq(batch["events"], first["events"] + second["events"])
	assert_eq(batch["world"]["current_day"], world["current_day"] + 1)
	assert_eq(batch["world"]["qinghe_town"]["life"]["minute_of_day"], 1)
	assert_eq(batch["world"]["next_seed"], world["next_seed"])
	assert_eq(batch["world"][World.SETTLEMENT_RECEIPTS_KEY], world[World.SETTLEMENT_RECEIPTS_KEY])
	assert_eq(Hash.of(world), before)


func _rng(state: Dictionary) -> RngService:
	var rng := RngService.new(World.run_seed(state))
	rng.restore_cursors(World.decode_rng_cursors(state[World.RNG_CURSORS_KEY]))
	return rng


# Actual SourceV6 response/pursuit captures; public source/Step/Recorder/Tx only.


func _mode_adopt(state: Dictionary) -> Dictionary:
	var lu: Dictionary = World.plan_enable_lu_qing_companion(state, Layout.life_geometry())
	assert_true(lu.get("ok", false), str(lu.get("diagnostic", "")))
	if not lu.get("ok", false): return {}
	var injury: Dictionary = World.plan_enable_resident_injury(lu["candidate_state"], Layout.life_geometry())
	assert_true(injury.get("ok", false), str(injury.get("diagnostic", "")))
	return injury.get("candidate_state", {})


func _mode_response_world() -> Dictionary:
	var state: Dictionary = World.new_hex_game(91)
	var rng := RngService.new(World.run_seed(state))
	rng.restore_cursors(World.decode_rng_cursors(state[World.RNG_CURSORS_KEY]))
	var advanced: Dictionary = World.plan_advance_civil_time(state, 24, Layout.life_geometry(), rng)
	assert_true(advanced.get("ok", false), str(advanced.get("diagnostic", "")))
	if not advanced.get("ok", false): return {}
	# Same public24-minute bridge scene used by the existing response source tests.
	var pose: Dictionary = ModeLuFixture.pose({"site_id": "street", "floor_id": "exterior", "cell": [32, 72]})
	pose["facing_row"] = 2
	var response: Dictionary = World.plan_enable_civil_response(advanced["candidate_state"], Layout.life_geometry(), pose)
	assert_true(response.get("ok", false), str(response.get("diagnostic", "")))
	if not response.get("ok", false): return {}
	var pursuit: Dictionary = World.plan_enable_civil_pursuit(response["candidate_state"], Layout.life_geometry())
	assert_true(pursuit.get("ok", false), str(pursuit.get("diagnostic", "")))
	return _mode_adopt(pursuit["candidate_state"]) if pursuit.get("ok", false) else {}


func _mode_context(mode: String) -> Dictionary:
	var world: Dictionary
	var admission: Dictionary
	if mode == "response":
		world = _mode_response_world()
		admission = {"schema_version": 2, "target_id": "npc.qinghe.a_he", "site_id": "street", "floor_id": "exterior", "player_source_cell": [32, 72]}
	else:
		var ready: Dictionary = ModePursuitCase.ready()
		assert_true(ready.get("ok", false), str(ready.get("diagnostic", "")))
		if not ready.get("ok", false): return {}
		world = _mode_adopt(ready["world"])
		admission = World.civil_pursuit_contact(world, Layout.life_geometry())
		assert_true(admission.get("ok", false) and admission.get("eligible", false), str(admission.get("diagnostic", "")))
	if world.is_empty(): return {}
	var begun: Dictionary = Tx.begin(world, Layout.life_geometry(), admission, world["qinghe_town"]["player_local_pose"], mode)
	assert_true(begun.get("ok", false), str(begun.get("diagnostic", "")))
	if not begun.get("ok", false): return {}
	var pending: Dictionary = begun["candidate_state"]
	assert_eq(pending[World.ACTIVE_BATTLE_KEY]["schema_version"], 13)
	assert_eq(pending[World.ACTIVE_BATTLE_KEY]["setup_snapshot"]["civilian_mode"], mode)
	var prepared: Dictionary = Tx.prepare(pending, Layout.life_geometry())
	assert_true(prepared.get("ok", false), str(prepared.get("diagnostic", "")))
	if not prepared.get("ok", false): return {}
	var recording: Dictionary = ModeCodec.begin(prepared["state"])
	assert_true(recording.get("ok", false), str(recording.get("diagnostic", "")))
	if not recording.get("ok", false): return {}
	return {"world": pending, "initial_world": world, "state": prepared["state"], "transcript": recording["transcript"], "steps": 0, "moved_roles": {}, "event_counts": {}}


func _mode_draft(state: Dictionary) -> Array:
	var commands: Array = []
	for actor: String in state["draft_pending_actors"]:
		commands.append(Injury.command(state, "draft_commit", {"card_instance_ids": [] if actor == "player" else state["actors"][actor]["deck_state"]["candidates"].slice(0, 1)}, actor))
	return commands


func _mode_checkpoint(ctx: Dictionary) -> bool:
	var saved: Dictionary = Injury.save_checkpoint(ctx)
	assert_true(saved.get("ok", false), str(saved.get("diagnostic", "")))
	if not saved.get("ok", false): return false
	var replayed: Dictionary = Tx.prepare(ctx["world"], Layout.life_geometry())
	assert_true(replayed.get("ok", false), str(replayed.get("diagnostic", "")))
	if not replayed.get("ok", false): return false
	assert_eq(replayed["state"], ctx["state"], "actual mode commands and physical report progress replay exactly")
	return true


func _mode_step(ctx: Dictionary, commands: Array) -> bool:
	var before: Dictionary = ctx["state"]
	var result: Dictionary = ModeStep.step(before, commands)
	assert_true(result.get("ok", false), str(result.get("diagnostics", "")))
	if not result.get("ok", false): return false
	var appended: Dictionary = ModeCodec.append_step(ctx["transcript"], before, commands, result)
	assert_true(appended.get("ok", false), str(appended.get("diagnostic", "")))
	if not appended.get("ok", false): return false
	ctx["transcript"] = appended["transcript"]
	ctx["state"] = result["state"]
	ctx["steps"] += 1
	for role: String in before["actors"]:
		var old_actor: Dictionary = before["actors"][role]
		var actor: Dictionary = result["state"]["actors"][role]
		if old_actor["cell_x"] != actor["cell_x"] or old_actor["cell_y"] != actor["cell_y"]: ctx["moved_roles"][role] = true
	var offense := false
	for event: Dictionary in result["events"]:
		var kind: String = str(event.get("kind", ""))
		ctx["event_counts"][kind] = int(ctx["event_counts"].get(kind, 0)) + 1
		if kind == "civil_offense_recorded": offense = true
	return _mode_checkpoint(ctx) if offense or int(ctx["steps"]) >= 100 else true


func _mode_run(ctx: Dictionary) -> bool:
	var budget: int = int(ctx["state"]["combat_tick_limit"]) + 1024
	for _index: int in range(budget):
		var state: Dictionary = ctx["state"]
		if not String(state["terminal_result"]).is_empty() and Tx.terminal_drain_diagnostic(state).is_empty(): return _mode_checkpoint(ctx)
		if not _mode_step(ctx, _mode_draft(state)): return false
	assert_true(false, "actual mode capture did not naturally drain within its source-derived finite budget")
	return false


func _mode_assert_settlement(ctx: Dictionary) -> Dictionary:
	var pending: Dictionary = ctx["world"]
	var state: Dictionary = ctx["state"]
	assert_eq(Tx.terminal_drain_diagnostic(state), "")
	var settled: Dictionary = Tx.settle(pending, Layout.life_geometry())
	assert_true(settled.get("ok", false), str(settled.get("diagnostic", "")))
	if not settled.get("ok", false): return {}
	var after: Dictionary = settled["candidate_state"]
	var receipt: Dictionary = settled["receipt"]
	assert_true(World.is_valid(after))
	assert_true(after[World.ACTIVE_BATTLE_KEY].is_empty())
	assert_eq(receipt["schema_version"], 12)
	assert_eq(Protocol.receipt_diagnostic(receipt, receipt["battle_id"], after[World.NEXT_ATTEMPT_SEQ_KEY]), "")
	assert_eq(after["inventory"], pending["inventory"], "mode settlement cannot add loot or rewrite owned items")
	assert_eq(after[World.RNG_CURSORS_KEY], pending[World.RNG_CURSORS_KEY], "terminal settlement cannot draw a world stream")
	assert_eq(after[World.NEXT_ATTEMPT_SEQ_KEY], pending[World.NEXT_ATTEMPT_SEQ_KEY])
	assert_eq(after["battles_fought"], ctx["initial_world"]["battles_fought"] + 1)
	assert_eq(after[World.SETTLEMENT_RECEIPTS_KEY].size(), pending[World.SETTLEMENT_RECEIPTS_KEY].size() + 1)
	var actual_export: Dictionary = Tx.local_terminal_export(pending[World.ACTIVE_BATTLE_KEY], state, receipt["receipt_payload"]["return_context"])
	assert_eq(after["qinghe_town"]["player_local_pose"], actual_export["player_pose"])
	for role: String in actual_export["actor_poses"]:
		var id: String = actual_export["actor_map"][role]
		var actual_address: Dictionary = {}
		for row: Dictionary in after["qinghe_town"]["life"]["residents"]:
			if row["id"] == id: actual_address = {"site_id": row["site_id"], "floor_id": row["floor_id"], "cell": row["cell"]}
		assert_eq(actual_address, actual_export["actor_poses"][role], "mode rebase and both resource owners retain the exact actual terminal body: " + role)
		var endpoint: Dictionary = state["actors"][role]
		var owned: Dictionary = after["companions"]["lu_qing"] if id == "npc.qinghe.lu_qing" else after[World.RESIDENT_RESOURCES_KEY]["residents"][id]
		assert_eq(owned["hp"], endpoint["stats"]["hp"], role)
		assert_eq(owned["qi"], endpoint["stats"]["qi"], role)
		assert_eq(owned["last_battle_id"], receipt["battle_id"], role)
	assert_true(Tx.lookup_receipt(after, receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"])["found"])
	assert_true(SaveManager.save(TEST_DIR, after))
	var cold: Variant = SaveManager.load_latest(TEST_DIR, World.save_state_migrations())
	assert_true(cold is Dictionary)
	if cold is Dictionary:
		assert_eq(cold, after)
		assert_true(Tx.lookup_receipt(cold, receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"])["found"])
	return after


func test_source6_response_actual_report_delivery_officer_arrival_and_capture_settle_exactly_once() -> void:
	var ctx: Dictionary = _mode_context("response")
	if ctx.is_empty(): return
	if not _mode_step(ctx, _mode_draft(ctx["state"])): return
	if not _mode_step(ctx, [Injury.command(ctx["state"], "basic_attack", {"target_id": "resident"})]): return
	if not _mode_run(ctx): return
	assert_eq(ctx["state"]["terminal_result"], "defeat")
	assert_gte(ctx["state"]["civil_response"]["report_tick"], 0)
	assert_gte(ctx["state"]["civil_response"]["officer_engage_tick"], ctx["state"]["civil_response"]["report_tick"])
	assert_gte(ctx["state"]["civil_response"]["officer_capture_tick"], 0)
	assert_gt(int(ctx["event_counts"].get("civil_report_committed", 0)), 0)
	assert_true(ctx["moved_roles"].has("reporter") and ctx["moved_roles"].has("officer"))
	var after: Dictionary = _mode_assert_settlement(ctx)
	if not after.is_empty(): assert_eq(after["player"]["stats"]["hp"], 1)


func test_source6_actual_ready_pursuit_capture_rebases_every_actor_then_both_resource_owners() -> void:
	var ctx: Dictionary = _mode_context("pursuit")
	if ctx.is_empty() or not _mode_run(ctx): return
	assert_eq(ctx["state"]["terminal_result"], "defeat")
	assert_eq(ctx["state"]["actors"]["player"]["stats"]["hp"], 0)
	var after: Dictionary = _mode_assert_settlement(ctx)
	if after.is_empty(): return
	var active: Dictionary = ctx["world"][World.ACTIVE_BATTLE_KEY]
	var job_id: String = active["setup_snapshot"]["pursuit_contact"]["job_id"]
	assert_eq(after["qinghe_town"]["response_jobs"][job_id]["phase"], "completed")
	assert_eq(after["qinghe_town"]["response_jobs"][job_id]["resolution"], "captured")
	assert_eq(after["player"]["stats"]["hp"], 1)


func _local_idle_prefix() -> Dictionary:
	var ctx: Dictionary = Injury.begun(A_HE)
	assert_true(ctx.get("ok", false), str(ctx.get("diagnostic", "")))
	if not ctx.get("ok", false): return {}
	ctx["moved_roles"] = {}
	ctx["event_counts"] = {}
	assert_eq(ctx["state"]["ruleset"]["schema_version"], 21)
	assert_eq(ctx["state"]["ruleset"]["civil_precontact_policy"], "wait_for_offense_v1")
	if not _mode_step(ctx, Injury._draft(ctx["state"])): return {}
	assert_eq(ctx["state"]["combat_tick"], 0, "ordinary draft confirmation is not an offensive tick")
	var actors: Dictionary = ctx["state"]["actors"].duplicate(true)
	for _index: int in 120:
		if not _mode_step(ctx, []): return {}
		assert_eq(ctx["state"]["terminal_result"], "", "SourceV6 remains actionable until an actual offense or other terminal")
	assert_eq(ctx["state"]["combat_tick"], 120)
	assert_eq(ctx["state"]["civil_participation"]["offense_records"], [])
	assert_eq(ctx["world"][World.ACTIVE_BATTLE_KEY]["first_assault_commit"], {})
	assert_eq(ctx["world"]["wanted"], ctx["initial_world"]["wanted"])
	assert_eq(ctx["world"][World.RNG_CURSORS_KEY], ctx["pending_world"][World.RNG_CURSORS_KEY])
	for role: String in actors:
		assert_eq(ctx["state"]["actors"][role]["stats"], actors[role]["stats"], "waiting cannot damage or heal " + role)
	if not _mode_checkpoint(ctx): return {}
	return ctx


func test_source6_120_nonoffense_ticks_checkpoint_save22_cold_then_peaceful_withdrawal() -> void:
	var ctx := _local_idle_prefix()
	if ctx.is_empty(): return
	var pending: Dictionary = ctx["world"]
	assert_true(SaveManager.save(TEST_DIR, pending))
	var cold: Variant = SaveManager.load_latest(TEST_DIR, World.save_state_migrations())
	assert_eq(cold, pending, "Save22 cold read cannot end or adopt the untouched scene")
	var prepared: Dictionary = Tx.prepare(cold, Layout.life_geometry())
	assert_true(prepared.get("ok", false), str(prepared.get("diagnostic", "")))
	if not prepared.get("ok", false): return
	assert_eq(prepared["state"], ctx["state"])
	assert_eq(prepared["state"]["combat_tick"], 120)
	assert_eq(prepared["state"]["terminal_result"], "")
	var settled: Dictionary = Tx.settle(cold, Layout.life_geometry(), true)
	assert_true(settled.get("ok", false), str(settled.get("diagnostic", "")))
	if not settled.get("ok", false): return
	var after: Dictionary = settled["candidate_state"]
	var receipt: Dictionary = settled["receipt"]
	assert_eq(receipt["receipt_payload"]["result"], "withdrawal")
	assert_eq(receipt["receipt_payload"]["combat_tick"], 120)
	assert_eq(receipt["receipt_payload"]["first_assault_commit"], {})
	assert_eq(after[World.ACTIVE_BATTLE_KEY], {})
	for key: String in ["wanted", "inventory", "battles_fought", World.RECORD_KEY, World.RNG_CURSORS_KEY]:
		assert_eq(after[key], pending[key], key)
	for id: String in pending[World.RESIDENT_RESOURCES_KEY]["residents"]:
		var before_row: Dictionary = pending[World.RESIDENT_RESOURCES_KEY]["residents"][id]
		var after_row: Dictionary = after[World.RESIDENT_RESOURCES_KEY]["residents"][id]
		assert_eq(after_row["hp"], before_row["hp"])
		assert_eq(after_row["qi"], before_row["qi"])
	assert_eq(after["qinghe_town"]["life"]["recoveries"], {})
	var before := Hash.of(after)
	assert_true(Tx.lookup_receipt(after, receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"])["found"])
	assert_eq(Hash.of(after), before)


func test_source6_delayed_first_attack_records_once_then_natural_terminal_settles_once() -> void:
	var ctx := _local_idle_prefix()
	if ctx.is_empty(): return
	var health: Dictionary = ctx["state"]["actors"]["resident"]["stats"].duplicate(true)
	if not _mode_step(ctx, [Injury.command(ctx["state"], "basic_attack", {"target_id": "resident"})]): return
	assert_eq(int(ctx["event_counts"].get("civil_offense_recorded", 0)), 1)
	assert_eq(ctx["state"]["civil_participation"]["offense_records"].size(), 1)
	assert_eq(ctx["state"]["actors"]["resident"]["retaliation_started_tick"], 120)
	assert_eq(ctx["state"]["actors"]["resident"]["stats"], health, "crime is accepted at startup before its damage")
	var first: Dictionary = ctx["world"][World.ACTIVE_BATTLE_KEY]["first_assault_commit"].duplicate(true)
	assert_false(first.is_empty(), "actual accepted start passes the immediate World crime checkpoint")
	assert_eq(first["accepted_attack_proof"]["event"]["trigger"]["start_tick"], 120)
	assert_ne(ctx["world"]["wanted"], ctx["initial_world"]["wanted"])
	assert_false(Tx.settle(ctx["world"], Layout.life_geometry(), true).get("ok", false), "after offense the peaceful cancellation path is closed")
	# Existing fixture only chooses legal source cards/basic/movement commands;
	# all damage, RNG, downing and terminal outcomes still come from Step/replay.
	for _index: int in Injury.MAX_STEPS:
		var state: Dictionary = ctx["state"]
		if not String(state["terminal_result"]).is_empty() and Tx.terminal_drain_diagnostic(state).is_empty(): break
		var commands: Array = Injury._draft(state)
		if commands.is_empty() and String(state["terminal_result"]).is_empty(): commands = Injury._attack_or_approach(state)
		if not _mode_step(ctx, commands): return
	assert_eq(ctx["state"]["terminal_result"], "player_win")
	assert_eq(ctx["state"]["actors"]["resident"]["stats"]["hp"], 0)
	assert_eq(Tx.terminal_drain_diagnostic(ctx["state"]), "")
	if not _mode_checkpoint(ctx): return
	assert_eq(ctx["world"][World.ACTIVE_BATTLE_KEY]["first_assault_commit"], first)
	var records: Array = ctx["state"]["civil_participation"]["offense_records"]
	assert_eq(records.filter(func(row: Dictionary) -> bool: return row["victim_actor_id"] == "resident").size(), 1)
	var after: Dictionary = _mode_assert_settlement(ctx)
	if after.is_empty(): return
	assert_eq(after[World.RESIDENT_RESOURCES_KEY]["residents"][A_HE]["hp"], 0)
	assert_eq(after["qinghe_town"]["life"]["recoveries"][A_HE]["phase"], "unconscious")
