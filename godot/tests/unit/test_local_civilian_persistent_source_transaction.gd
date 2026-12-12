extends GutTest
## Public source/World + real Step/replay cases. Resource/locality arrangements
## below are labelled unit inputs, not acquired damage, physical travel or native evidence.
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Jobs = preload("res://labs/skeleton_lab/life/qinghe_civil_response_jobs.gd")
const Fixture = preload("res://tests/unit/lu_qing_companion_fixture.gd")
const PursuitCase = preload("res://tests/unit/support/civil_pursuit_test_world.gd")
const Source = preload("res://game/battle/local_civilian_source_v5.gd")
const Old = preload("res://game/battle/local_civilian_source_v2.gd")
const OldResponse = preload("res://game/battle/local_civilian_source_v3.gd")
const Tx = preload("res://game/battle/local_civilian_persistent_transaction.gd")
const Protocol = preload("res://game/battle/local_civilian_battle_protocol_v5.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Board = preload("res://game/battle/local_civilian_board.gd")
const LU := "npc.qinghe.lu_qing"
const AHE := "npc.qinghe.a_he"


func _rng(world: Dictionary) -> RngService:
	var rng := RngService.new(World.run_seed(world))
	rng.restore_cursors(World.decode_rng_cursors(world[World.RNG_CURSORS_KEY]))
	return rng


func _enable(state: Dictionary) -> Dictionary:
	var plan: Dictionary = World.plan_enable_lu_qing_companion(state, Layout.life_geometry())
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	return plan.get("candidate_state", {})


func _town6(hp: int = 96) -> Dictionary:
	var state: Dictionary = _enable(Fixture.town5())
	if state.is_empty(): return {}
	return _resources(state, hp)


func _bridge(hp: int = 96) -> Dictionary:
	var fresh: Dictionary = World.new_hex_game(91)
	var advanced: Dictionary = World.plan_advance_civil_time(fresh, 24, Layout.life_geometry(), _rng(fresh))
	assert_true(advanced.get("ok", false), str(advanced.get("diagnostic")))
	if not advanced.get("ok", false): return {}
	var pose: Dictionary = Fixture.pose({"site_id": "street", "floor_id": "exterior", "cell": [32, 72]})
	var enabled: Dictionary = World.plan_enable_civil_response(advanced["candidate_state"], Layout.life_geometry(), pose)
	assert_true(enabled.get("ok", false), str(enabled.get("diagnostic")))
	if not enabled.get("ok", false): return {}
	var pursuit: Dictionary = World.plan_enable_civil_pursuit(enabled["candidate_state"], Layout.life_geometry())
	assert_true(pursuit.get("ok", false), str(pursuit.get("diagnostic")))
	return _resources(_enable(pursuit.get("candidate_state", {})), hp)


func _resources(state: Dictionary, hp: int) -> Dictionary:
	if state.is_empty(): return {}
	# Explicit resource precondition fixture, never a fake terminal/receipt.
	var child: Dictionary = state["companions"].duplicate(true)
	child["lu_qing"]["hp"] = hp
	var out: Variant = Reducer.apply_with_dictionary_transitions(state, [], [{"target_path": "", "key": "companions", "expected": state["companions"], "value": child}])
	assert_true(out is Dictionary and World.is_valid(out))
	return out if out is Dictionary else {}


func _pose(state: Dictionary, address: Dictionary) -> Dictionary:
	var plan: Dictionary = World.plan_set_player_local_pose(state, Layout.life_geometry(), Fixture.pose(address))
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	return plan.get("candidate_state", {})


func _binding(world: Dictionary, id: String) -> Dictionary:
	var pose: Dictionary = world["qinghe_town"]["player_local_pose"]
	var point: Array = pose["player_position_milli"]
	@warning_ignore("integer_division")
	var cell := [int(point[0]) / 16000, int(point[1]) / 16000]
	return {"schema_version": 2, "target_id": id, "site_id": pose["site_id"], "floor_id": pose["floor_id"], "player_source_cell": cell}


func test_partial_owned_lu_is_initialized_once_without_old96_tuple_or_query_mutation() -> void:
	var world: Dictionary = _town6(47)
	if world.is_empty(): return
	var before: Dictionary = world.duplicate(true)
	var binding: Dictionary = _binding(world, LU)
	var result: Dictionary = Source.project_source(world, Layout.life_geometry(), binding)
	assert_true(result.get("ok", false), str(result.get("diagnostic")))
	if not result.get("ok", false): return
	var setup: Dictionary = result["setup_snapshot"]
	assert_eq(setup["civilian_mode"], "local")
	assert_eq(setup["companion_before"], world["companions"])
	var opening: Dictionary = Source.build_opening(world, Layout.life_geometry(), binding, setup, "rt.battle.local_civilian_v5_000001", 91)
	assert_true(opening.get("ok", false), str(opening.get("diagnostic")))
	if not opening.get("ok", false): return
	assert_eq(opening["state"]["actors"]["resident"]["stats"]["hp"], 47)
	assert_eq(opening["state"]["actors"]["resident"]["stats"]["hp_max"], 96)
	assert_eq(opening["state"]["actors"]["resident"]["stats"]["qi"], world["companions"]["lu_qing"]["qi"])
	assert_eq(Codec.decode_checkpoint(opening["checkpoint_payload"], result["content"])["state"], opening["state"])
	assert_false(Old.project_source(world, Layout.life_geometry(), binding).get("ok", true), "adopted Lu cannot start an old96 resource tuple")
	assert_eq(world, before)
	assert_eq(world[World.RNG_CURSORS_KEY], before[World.RNG_CURSORS_KEY])


func test_self_hashed_resource_pose_and_reserved_body_edits_do_not_authorize_a_source() -> void:
	var world: Dictionary = _town6(47)
	var binding: Dictionary = _binding(world, LU)
	var source: Dictionary = Source.project_source(world, Layout.life_geometry(), binding)
	assert_true(source.get("ok", false), str(source.get("diagnostic")))
	if not source.get("ok", false): return
	for edit: String in ["resource", "profile", "pose", "mode"]:
		var forged: Dictionary = source["setup_snapshot"].duplicate(true)
		match edit:
			"resource": forged["scenario"]["units"][1]["stats"]["hp"] = 96
			"profile": forged["companion_before"]["lu_qing"]["source_profile_hash"] = "0".repeat(64)
			"pose": forged["geometry_projection"]["starts"]["resident"]["source_cell"][0] += 1
			"mode": forged["civilian_mode"] = "pursuit"
		assert_false(Source.content_for_setup(world, Layout.life_geometry(), binding, forged).get("ok", true), edit)
	var stale: Dictionary = binding.duplicate(true)
	stale["player_source_cell"][0] += 1
	assert_false(Source.project_source(world, Layout.life_geometry(), stale).get("ok", true))


func test_actual_bridge_response_and_existing_pursuit_keep_owned_officer_resources() -> void:
	var bridge: Dictionary = _bridge(47)
	if bridge.is_empty(): return
	var response: Dictionary = Source.project_source(bridge, Layout.life_geometry(), _binding(bridge, AHE), "response")
	assert_true(response.get("ok", false), str(response.get("diagnostic")))
	if not response.get("ok", false): return
	assert_eq(response["setup_snapshot"]["participant_map"]["officer"], LU)
	for unit: Dictionary in response["setup_snapshot"]["scenario"]["units"]:
		if unit["unit_id"] == "officer": assert_eq(unit["stats"]["hp"], 47)
	assert_false(OldResponse.project_source(bridge, Layout.life_geometry(), _binding(bridge, AHE)).get("ok", true))
	var actual: Dictionary = PursuitCase.ready()
	assert_true(actual.get("ok", false), str(actual.get("diagnostic")))
	if not actual.get("ok", false): return
	var pursuit_world: Dictionary = _resources(_enable(actual["world"]), 47)
	var contact: Dictionary = World.civil_pursuit_contact(pursuit_world, Layout.life_geometry())
	var pursuit: Dictionary = Source.project_pursuit(pursuit_world, Layout.life_geometry(), contact)
	assert_true(pursuit.get("ok", false), str(pursuit.get("diagnostic")))
	if not pursuit.get("ok", false): return
	assert_eq(pursuit["setup_snapshot"]["pursuit_contact"], contact)
	assert_eq(pursuit["setup_snapshot"]["scenario"]["units"][1]["stats"]["hp"], 47)
	assert_false(Source.project_source(pursuit_world, Layout.life_geometry(), _binding(pursuit_world, LU)).get("ok", true), "ready job cannot be double-claimed by local mode")
	var forged: Dictionary = contact.duplicate(true)
	forged["job_hash"] = "0".repeat(64)
	assert_false(Source.project_pursuit(pursuit_world, Layout.life_geometry(), forged).get("ok", true))


func test_away_and_returned_recovery_do_not_disable_other_real_town_resident_fights() -> void:
	var world: Dictionary = _bridge(47)
	if world.is_empty(): return
	world = _pose(world, {"site_id": "street", "floor_id": "exterior", "cell": [32, 75]})
	var departure: Dictionary = World.plan_start_lu_qing_assignment(world, Layout.life_geometry(), Fixture.lu_address(world))
	assert_true(departure.get("ok", false), str(departure.get("diagnostic")))
	if not departure.get("ok", false): return
	var away: Dictionary = _pose(departure["candidate_state"], {"site_id": "street", "floor_id": "exterior", "cell": [32, 72]})
	var local: Dictionary = Source.project_source(away, Layout.life_geometry(), _binding(away, AHE))
	assert_true(local.get("ok", false), str(local.get("diagnostic")))
	if not local.get("ok", false): return
	assert_false(local["setup_snapshot"]["participant_map"].values().has(LU))
	assert_true(local["setup_snapshot"]["reserved_bodies"].is_empty())
	assert_false(Source.project_source(away, Layout.life_geometry(), _binding(away, AHE), "response").get("ok", true))
	var return_pose: Dictionary = Fixture.pose({"site_id": "street", "floor_id": "exterior", "cell": [32, 74]})
	var returned: Dictionary = World.plan_return_lu_qing_assignment(away, Layout.life_geometry(), return_pose, away["companions"]["lu_qing"]["assignment_id"])
	assert_true(returned.get("ok", false), str(returned.get("diagnostic")))
	if not returned.get("ok", false): return
	var recovering: Dictionary = returned["candidate_state"]
	var projected: Dictionary = Source.project_source(recovering, Layout.life_geometry(), _binding(recovering, AHE))
	assert_true(projected.get("ok", false), str(projected.get("diagnostic")))
	if not projected.get("ok", false): return
	var setup: Dictionary = projected["setup_snapshot"]
	assert_false(setup["participant_map"].values().has(LU))
	assert_true(setup["reserved_bodies"].has(LU))
	var body: Dictionary = setup["reserved_bodies"][LU]
	assert_eq(body["source_cell"], Fixture.lu_address(recovering)["cell"])
	assert_eq(String(setup["geometry_projection"]["terrain"][body["cell"][1]]).substr(body["cell"][0], 1), "#")
	assert_eq(String(setup["source_geometry"]["terrain"][body["cell"][1]]).substr(body["cell"][0], 1), ".")
	var board: Node = Board.new()
	board.call("configure_persistent_participants", setup["participant_map"], {}, "local", setup["reserved_bodies"])
	var facts: Array = board.call("reserved_body_facts")
	assert_eq(facts.size(), 1)
	assert_false(facts[0]["targetable"])
	assert_eq(facts[0]["status"], "休养")
	assert_true(facts[0]["idle_fallback"])
	board.free()
	var forged: Dictionary = setup.duplicate(true)
	forged["reserved_bodies"][LU]["cell"][0] += 1
	assert_false(Source.content_for_setup(recovering, Layout.life_geometry(), _binding(recovering, AHE), forged).get("ok", true))


func test_real_replayed_town_knockdown_persists_exact_lu_and_recovery_once() -> void:
	var world: Dictionary = _town6(1) # declared low-HP unit entry, not prior earned damage
	if world.is_empty(): return
	var begun: Dictionary = Tx.begin(world, Layout.life_geometry(), _binding(world, LU), world["qinghe_town"]["player_local_pose"])
	assert_true(begun.get("ok", false), str(begun.get("diagnostic")))
	if not begun.get("ok", false): return
	var prepared: Dictionary = Tx.prepare(begun["candidate_state"], Layout.life_geometry())
	assert_true(prepared.get("ok", false), str(prepared.get("diagnostic")))
	if not prepared.get("ok", false): return
	var ctx := {"world": begun["candidate_state"], "state": prepared["state"], "transcript": Codec.begin(prepared["state"])["transcript"], "steps": 0}
	var down := false
	for _index in 500:
		var state: Dictionary = ctx["state"]
		if not state["terminal_result"].is_empty() and Tx.terminal_drain_diagnostic(state).is_empty(): break
		var commands: Array = _draft(state)
		var hero: Dictionary = state["actors"]["player"]
		if commands.is_empty() and state["terminal_result"].is_empty() and hero["action_phase"] == "idle" and not hero["is_moving"]:
			commands.append(_command(state, "basic_attack", {"target_id": "resident"}))
		if not _step(ctx, commands): return
		down = down or ctx["state"]["actors"]["resident"]["stats"]["hp"] == 0
	assert_true(down, "actual authored attack must down the labelled 1HP source fixture")
	assert_eq(Tx.terminal_drain_diagnostic(ctx["state"]), "")
	if not _save(ctx): return
	assert_eq(ctx["world"]["companions"]["lu_qing"]["hp"], 1, "checkpoint alone cannot write Lu terminal resources")
	var settled: Dictionary = Tx.settle(ctx["world"], Layout.life_geometry())
	assert_true(settled.get("ok", false), str(settled.get("diagnostic")))
	if not settled.get("ok", false): return
	var after: Dictionary = settled["candidate_state"]
	var receipt: Dictionary = settled["receipt"]
	assert_eq(after["companions"]["lu_qing"]["hp"], ctx["state"]["actors"]["resident"]["stats"]["hp"])
	assert_eq(after["companions"]["lu_qing"]["qi"], ctx["state"]["actors"]["resident"]["stats"]["qi"])
	assert_eq(after["companions"]["lu_qing"]["phase"], "rest_required")
	assert_eq(after["qinghe_town"]["life"]["assignments"][LU]["presence"], "recovering")
	assert_eq(after["companions"]["next_assignment_seq"], 2, "first Town down creates a recovery handle, not a departure")
	assert_eq(after[World.RNG_CURSORS_KEY], ctx["world"][World.RNG_CURSORS_KEY])
	assert_eq(after["inventory"], world["inventory"])
	assert_eq(receipt["schema_version"], 11)
	assert_eq(Protocol.receipt_diagnostic(receipt, receipt["battle_id"], after[World.NEXT_ATTEMPT_SEQ_KEY]), "")
	assert_true(Tx.lookup_receipt(after, receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"])["found"])
	assert_false(Tx.lookup_receipt(after, receipt["battle_id"], receipt["attempt_seq"], "0".repeat(64))["ok"])
	assert_false(Source.project_source(after, Layout.life_geometry(), _binding(after, LU)).get("ok", true))
	var forged: Dictionary = receipt.duplicate(true)
	forged["receipt_payload"]["companions_after"]["lu_qing"]["hp"] = 30
	forged["outcome_hash"] = StateHash.of(forged["receipt_payload"])
	assert_ne(Protocol.receipt_diagnostic(forged, forged["battle_id"], after[World.NEXT_ATTEMPT_SEQ_KEY]), "")


func test_saved_opening_cold_materialization_and_nonoffense_withdrawal_are_exact() -> void:
	var world: Dictionary = _town6(47)
	var begun: Dictionary = Tx.begin(world, Layout.life_geometry(), _binding(world, LU), world["qinghe_town"]["player_local_pose"])
	assert_true(begun.get("ok", false), str(begun.get("diagnostic")))
	if not begun.get("ok", false): return
	var pending: Dictionary = begun["candidate_state"]
	assert_true(SaveManager.save("user://test_persistent_civilian_v5", pending))
	var cold: Dictionary = SaveManager.load_latest("user://test_persistent_civilian_v5", World.save_state_migrations())
	assert_eq(cold, pending)
	var loaded: Dictionary = Tx.prepare(cold, Layout.life_geometry())
	assert_true(loaded.get("ok", false), str(loaded.get("diagnostic")))
	var settled: Dictionary = Tx.settle(cold, Layout.life_geometry(), true)
	assert_true(settled.get("ok", false), str(settled.get("diagnostic")))
	if settled.get("ok", false):
		assert_eq(settled["candidate_state"]["companions"]["lu_qing"]["hp"], 47)
		assert_eq(settled["candidate_state"]["companions"]["lu_qing"]["phase"], "ready")
		assert_eq(settled["candidate_state"]["battles_fought"], world["battles_fought"])
		assert_eq(settled["candidate_state"]["wanted"], world["wanted"])


func _command(state: Dictionary, kind: String, payload: Dictionary, actor: String = "player") -> Dictionary:
	var seq: int = state["actors"][actor]["last_command_seq"] + 1
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"], "seq": seq,
		"request_id": "persistent_%s_%d" % [actor, seq], "actor_id": actor, "source": "manual" if actor == "player" else "npc", "kind": kind, "payload": payload}


func _draft(state: Dictionary) -> Array:
	var commands: Array = []
	for id: String in state["draft_pending_actors"]:
		commands.append(_command(state, "draft_commit", {"card_instance_ids": [] if id == "player" else state["actors"][id]["deck_state"]["candidates"].slice(0, 1)}, id))
	return commands


func _step(ctx: Dictionary, commands: Array) -> bool:
	var state: Dictionary = ctx["state"]
	var stepped: Dictionary = Step.step(state, commands)
	assert_true(stepped.get("ok", false), str(stepped.get("diagnostics")))
	if not stepped.get("ok", false): return false
	var appended: Dictionary = Codec.append_step(ctx["transcript"], state, commands, stepped)
	assert_true(appended.get("ok", false), str(appended.get("diagnostic")))
	if not appended.get("ok", false): return false
	ctx["transcript"] = appended["transcript"]
	ctx["state"] = stepped["state"]
	ctx["steps"] += 1
	var barrier := false
	for event: Dictionary in stepped["events"]:
		if event.get("kind") == "civil_offense_recorded": barrier = true
	return _save(ctx) if barrier or ctx["steps"] >= 100 else true


func _save(ctx: Dictionary) -> bool:
	var captured: Dictionary = Codec.capture_checkpoint(ctx["state"])
	assert_true(captured.get("ok", false), str(captured.get("diagnostic")))
	if not captured.get("ok", false): return false
	var saved: Dictionary = Tx.checkpoint(ctx["world"], Layout.life_geometry(), Codec.encode_checkpoint(captured["checkpoint"]), ctx["transcript"])
	assert_true(saved.get("ok", false), str(saved.get("diagnostic")))
	if not saved.get("ok", false): return false
	ctx["world"] = saved["candidate_state"]
	ctx["transcript"] = Codec.begin(ctx["state"])["transcript"]
	ctx["steps"] = 0
	return true
