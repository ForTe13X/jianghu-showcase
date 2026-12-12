extends GutTest
## Ordinary neutral clock/source and independently replayed owner transactions.
## Synthetic commands here do not claim native input or human controller feel.
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Source = preload("res://game/battle/local_civilian_source_v3.gd")
const Tx = preload("res://game/battle/local_civilian_response_transaction.gd")
const ProfessionTx = preload("res://game/battle/local_civilian_battle_transaction.gd")
const Protocol = preload("res://game/battle/local_civilian_battle_protocol_v3.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
var _world: Dictionary = {}


func before_all() -> void:
	var fresh := World.new_hex_game(91)
	var rng := RngService.new(World.run_seed(fresh))
	rng.restore_cursors(World.decode_rng_cursors(fresh[World.RNG_CURSORS_KEY]))
	var advanced := World.plan_advance_civil_time(fresh, 24, Layout.life_geometry(), rng)
	assert_true(advanced.get("ok", false), str(advanced.get("diagnostic")))
	if not advanced.get("ok", false): return
	var neutral: Dictionary = advanced["candidate_state"]
	assert_eq(neutral["wanted"]["crimes"], [])
	assert_eq(neutral["battles_fought"], 0)
	assert_true(neutral[World.ACTIVE_BATTLE_KEY].is_empty())
	var enabled := World.plan_enable_civil_response(neutral, Layout.life_geometry(), _bookmark())
	assert_true(enabled.get("ok", false), str(enabled.get("diagnostic")))
	if enabled.get("ok", false): _world = enabled["candidate_state"]


func test_neutral_public_clock_reproduces_actual_bridge_people_without_pose_injection() -> void:
	if _world.is_empty(): return
	var expected := {"npc.qinghe.a_he": [33, 72], "npc.qinghe.lin_wan": [32, 68], "npc.qinghe.lu_qing": [33, 75]}
	for row: Dictionary in _world["qinghe_town"]["life"]["residents"]:
		if expected.has(row["id"]): assert_eq(row["cell"], expected[row["id"]], row["id"])
	var original := StateHash.of(_world)
	var projected := Source.project_source(_world, Layout.life_geometry(), _binding())
	assert_true(projected.get("ok", false), str(projected.get("diagnostic")))
	if not projected.get("ok", false): return
	assert_eq(projected["setup_snapshot"]["participant_map"], {"player": "player", "resident": "npc.qinghe.a_he", "reporter": "npc.qinghe.lin_wan", "officer": "npc.qinghe.lu_qing"})
	assert_eq(projected["setup_snapshot"]["scenario"]["units"].size(), 4)
	assert_eq(projected["setup_snapshot"]["geometry_projection"]["origin"], [17, 60])
	assert_eq(StateHash.of(_world), original)
	var tampered: Dictionary = projected["setup_snapshot"].duplicate(true)
	tampered["response_participants"]["officer"]["life"]["cell"][0] += 1
	assert_false(Source.content_for_setup(_world, Layout.life_geometry(), _binding(), tampered)["ok"])


func test_opening_withdrawal_preserves_law_and_once_receipts_all_physical_people() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	assert_true(Tx.prepare(pending, Layout.life_geometry()).get("ok", false))
	var settled := Tx.settle(pending, Layout.life_geometry(), true)
	assert_true(settled.get("ok", false), str(settled.get("diagnostic")))
	if not settled.get("ok", false): return
	var world: Dictionary = settled["candidate_state"]
	assert_eq(world["wanted"], _world["wanted"])
	assert_eq(world["battles_fought"], 0)
	assert_eq(world["qinghe_town"]["life"], _world["qinghe_town"]["life"])
	assert_eq(world["qinghe_town"]["player_local_pose"], _bookmark())
	var receipt: Dictionary = settled["receipt"]
	assert_eq(Protocol.receipt_diagnostic(receipt, receipt["battle_id"], world[World.NEXT_ATTEMPT_SEQ_KEY]), "")
	assert_true(Tx.lookup_receipt(world, receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"])["found"])
	assert_false(Tx.lookup_receipt(world, receipt["battle_id"], receipt["attempt_seq"], "0".repeat(64))["ok"])


func test_malformed_response_jobs_are_refused_before_any_typed_life_query() -> void:
	if _world.is_empty(): return
	var world := _world.duplicate(true)
	world["qinghe_town"]["response_jobs"] = {"bad": 1}
	assert_false(Source.project_source(world, Layout.life_geometry(), _binding()).get("ok", true))


func test_recovery_binds_original_offense_record_not_only_affected_person_ids() -> void:
	var pending := _assaulted()
	if pending.is_empty(): return
	var prepared := Tx.prepare(pending, Layout.life_geometry())
	assert_true(prepared.get("ok", false), str(prepared.get("diagnostic")))
	if not prepared.get("ok", false): return
	var forged_state: Dictionary = prepared["state"].duplicate(true)
	var response: Dictionary = forged_state["civil_response"]
	response["offense_records"][0]["trigger"]["action_id"] += "_forged"
	response["primary_offense"] = response["offense_records"][0]["trigger"].duplicate(true)
	response["observed_offense"] = response["offense_records"][0]["trigger"].duplicate(true)
	var captured := Codec.capture_checkpoint(forged_state)
	assert_true(captured.get("ok", false), str(captured.get("diagnostic")))
	if not captured.get("ok", false): return
	var forged := pending.duplicate(true)
	forged[World.ACTIVE_BATTLE_KEY]["checkpoint_payload"] = Codec.encode_checkpoint(captured["checkpoint"])
	forged[World.ACTIVE_BATTLE_KEY]["last_checkpoint_commit"]["proposed_checkpoint_hash"] = String(forged[World.ACTIVE_BATTLE_KEY]["checkpoint_payload"]).sha256_text()
	forged[World.ACTIVE_BATTLE_KEY]["last_checkpoint_commit"]["verified_state_hash"] = StateHash.of(forged_state)
	assert_true(World.is_valid(forged), "shape/hash validity does not authorize the forged original trigger")
	assert_false(Tx.prepare(forged, Layout.life_geometry()).get("ok", true))


func test_receipt_binds_response_result_first_crime_and_no_unapproved_law_change() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	var settled := Tx.settle(pending, Layout.life_geometry(), true)
	assert_true(settled.get("ok", false), str(settled.get("diagnostic")))
	if not settled.get("ok", false): return
	var receipt: Dictionary = settled["receipt"]
	for modification: String in ["result", "crime", "law"]:
		var forged := receipt.duplicate(true)
		var payload: Dictionary = forged["receipt_payload"]
		match modification:
			"result": payload["response_settlement"]["disposition"] = "escape"
			"crime": payload["response_settlement"]["crime_id"] = "crime#999999"
			"law": payload["law_resolution"]["wanted_after_hash"] = "0".repeat(64)
		forged["outcome_hash"] = StateHash.of(payload)
		assert_ne(Protocol.receipt_diagnostic(forged, forged["battle_id"], settled["candidate_state"][World.NEXT_ATTEMPT_SEQ_KEY]), "", modification)


func test_town4_profession_fallback_atomically_persists_its_actual_return_pose() -> void:
	if _world.is_empty(): return
	var binding := _binding()
	binding["target_id"] = "npc.qinghe.lu_qing"
	binding["player_source_cell"] = [32, 75]
	var pose := _bookmark()
	pose["player_position_milli"] = [520000, 1208000]
	var begin := ProfessionTx.begin_profession(_world, Layout.life_geometry(), binding, pose)
	assert_true(begin.get("ok", false), str(begin.get("diagnostic")))
	if not begin.get("ok", false): return
	var settled := ProfessionTx.settle(begin["candidate_state"], Layout.life_geometry(), true)
	assert_true(settled.get("ok", false), str(settled.get("diagnostic")))
	if settled.get("ok", false):
		assert_eq(settled["candidate_state"]["qinghe_town"]["player_local_pose"], pose)
		assert_eq(settled["candidate_state"]["qinghe_town"]["life"], _world["qinghe_town"]["life"])


func test_actual_witness_reports_and_same_officer_walks_and_attacks_with_replayed_cold_progress() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	var prepared := Tx.prepare(pending, Layout.life_geometry())
	if not prepared.get("ok", false):
		assert_true(false, str(prepared.get("diagnostic")))
		return
	var state: Dictionary = prepared["state"]
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	var commands := _draft(state)
	var stepped := Step.step(state, commands)
	assert_true(stepped.get("ok", false), str(stepped.get("diagnostics")))
	if not stepped.get("ok", false): return
	transcript = Codec.append_step(transcript, state, commands, stepped)["transcript"]
	state = stepped["state"]
	commands = [_command(state, "basic_attack", {"target_id": "resident"})]
	stepped = Step.step(state, commands)
	assert_true(stepped.get("ok", false), str(stepped.get("diagnostics")))
	if not stepped.get("ok", false): return
	transcript = Codec.append_step(transcript, state, commands, stepped)["transcript"]
	state = stepped["state"]
	assert_eq(state["civil_response"]["phase"], "messenger")
	var saved := Tx.checkpoint(pending, Layout.life_geometry(), _payload(state), transcript)
	assert_true(saved.get("ok", false), str(saved.get("diagnostic")))
	if not saved.get("ok", false): return
	pending = saved["candidate_state"]
	assert_eq(pending["wanted"]["wanted_points"], 30)
	assert_eq(pending["wanted"]["crimes"].size(), 1)
	assert_eq(Tx.prepare(pending, Layout.life_geometry()).get("state"), state)
	assert_true(Tx.checkpoint(pending, Layout.life_geometry(), _payload(state), transcript).get("already_committed", false))
	transcript = Codec.begin(state)["transcript"]
	var initial_officer := [state["actors"]["officer"]["cell_x"], state["actors"]["officer"]["cell_y"]]
	var officer_moved := false
	var officer_action := false
	var reporter_moved := false
	var previous: Dictionary = state.duplicate(true)
	var report_seen := false
	for _index in range(850):
		var tick_commands: Array[Dictionary] = []
		if state["phase"] == "draft":
			tick_commands = _draft(state)
		elif state["actors"]["player"]["action_phase"] == "idle" and not state["actors"]["player"]["is_guarding"]:
			tick_commands.append(_command(state, "guard", {}))
		stepped = Step.step(state, tick_commands)
		assert_true(stepped.get("ok", false), str(stepped.get("diagnostics")))
		if not stepped.get("ok", false): return
		transcript = Codec.append_step(transcript, state, tick_commands, stepped)["transcript"]
		state = stepped["state"]
		for role: String in ["reporter", "officer"]:
			var old_actor: Dictionary = previous["actors"][role]
			var actor: Dictionary = state["actors"][role]
			var distance := absi(int(old_actor["cell_x"]) - int(actor["cell_x"])) + absi(int(old_actor["cell_y"]) - int(actor["cell_y"]))
			assert_lte(distance, 1, "one accepted tick cannot teleport a response body")
			if distance > 0:
				if role == "reporter": reporter_moved = true
				else: officer_moved = true
		if state["civil_response"]["report_tick"] < 0:
			assert_eq([state["actors"]["officer"]["cell_x"], state["actors"]["officer"]["cell_y"]], initial_officer)
		else: report_seen = true
		for event: Dictionary in stepped["events"]:
			if event.get("kind") == "action_started" and event.get("actor_id") == "officer": officer_action = true
		previous = state
		if officer_action or not String(state["terminal_result"]).is_empty(): break
	assert_true(reporter_moved)
	assert_true(report_seen)
	assert_true(officer_moved)
	assert_gte(state["civil_response"]["officer_engage_tick"], state["civil_response"]["report_tick"])
	assert_true(officer_action, "actual named constable must attack in the same attempt")
	var checkpointed := Tx.checkpoint(pending, Layout.life_geometry(), _payload(state), transcript)
	assert_true(checkpointed.get("ok", false), str(checkpointed.get("diagnostic")))
	if checkpointed.get("ok", false):
		assert_eq(Tx.prepare(checkpointed["candidate_state"], Layout.life_geometry()).get("state"), state)
		assert_eq(checkpointed["candidate_state"]["wanted"]["crimes"].size(), 1)


func _pending() -> Dictionary:
	if _world.is_empty(): return {}
	var plan := Tx.begin(_world, Layout.life_geometry(), _binding(), _bookmark())
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	return plan.get("candidate_state", {})


func _assaulted() -> Dictionary:
	var pending := _pending()
	if pending.is_empty(): return {}
	var prepared := Tx.prepare(pending, Layout.life_geometry())
	if not prepared.get("ok", false): return {}
	var state: Dictionary = prepared["state"]
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	for commands: Array in [_draft(state)]:
		var result := Step.step(state, commands)
		if not result.get("ok", false):
			assert_true(false, str(result.get("diagnostics")))
			return {}
		transcript = Codec.append_step(transcript, state, commands, result)["transcript"]
		state = result["state"]
	var commands := [_command(state, "basic_attack", {"target_id": "resident"})]
	var result := Step.step(state, commands)
	if not result.get("ok", false):
		assert_true(false, str(result.get("diagnostics")))
		return {}
	transcript = Codec.append_step(transcript, state, commands, result)["transcript"]
	var saved := Tx.checkpoint(pending, Layout.life_geometry(), _payload(result["state"]), transcript)
	assert_true(saved.get("ok", false), str(saved.get("diagnostic")))
	return saved.get("candidate_state", {})


func _binding() -> Dictionary:
	return {"schema_version": 2, "target_id": "npc.qinghe.a_he", "site_id": "street", "floor_id": "exterior", "player_source_cell": [32, 72]}


func _bookmark() -> Dictionary:
	return {"schema_version": 1, "screen": "town", "tile_id": "tile.qinghe.town", "site_id": "street", "floor_id": "exterior", "player_position_milli": [520000, 1160000], "transition": "none", "facing_row": 2}


func _payload(state: Dictionary) -> String:
	return Codec.encode_checkpoint(Codec.capture_checkpoint(state)["checkpoint"])


func _draft(state: Dictionary) -> Array[Dictionary]:
	var commands: Array[Dictionary] = []
	for id: String in state["draft_pending_actors"]:
		commands.append(_command(state, "draft_commit", {"card_instance_ids": [] if id == "player" else state["actors"][id]["deck_state"]["candidates"].slice(0, 1)}, id))
	return commands


func _command(state: Dictionary, kind: String, payload: Dictionary, actor := "player") -> Dictionary:
	var seq: int = state["actors"][actor]["last_command_seq"] + 1
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"], "seq": seq,
		"request_id": "response_test_%s_%d" % [actor, seq], "actor_id": actor, "source": "manual" if actor == "player" else "npc", "kind": kind, "payload": payload}
