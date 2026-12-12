extends GutTest
## Actual immutable case + public source/clock + deterministic commands/replay.
## No edited battle stats, fabricated terminal snapshots, or human input claim.
const Case = preload("res://tests/unit/support/civil_pursuit_test_world.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Tx = preload("res://game/battle/local_civilian_pursuit_transaction.gd")
const ProfessionTx = preload("res://game/battle/local_civilian_battle_transaction.gd")
const Protocol = preload("res://game/battle/local_civilian_battle_protocol_v4.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
var _ready_case: Dictionary = {}


func before_all() -> void:
	_ready_case = Case.ready()


func _pending() -> Dictionary:
	assert_true(_ready_case.get("ok", false), String(_ready_case.get("diagnostic", "case unavailable")))
	if not _ready_case.get("ok", false): return {}
	var world: Dictionary = _ready_case["world"]
	var begun := Tx.begin(world, Layout.life_geometry(), _ready_case["contact"], _ready_case["contact"]["player_pose"])
	assert_true(begun.get("ok", false), String(begun.get("diagnostic", "")))
	return begun.get("candidate_state", {})


func _context() -> Dictionary:
	return _context_for(Tx, _pending())


func _context_for(transaction: GDScript, pending: Dictionary) -> Dictionary:
	if pending.is_empty(): return {}
	var prepared: Dictionary = transaction.prepare(pending, Layout.life_geometry())
	assert_true(prepared.get("ok", false), String(prepared.get("diagnostic", "")))
	if not prepared.get("ok", false): return {}
	return {"transaction": transaction, "world": pending, "state": prepared["state"], "transcript": Codec.begin(prepared["state"])["transcript"], "steps": 0}


func _command(state: Dictionary, kind: String, payload: Dictionary, actor := "player") -> Dictionary:
	var seq: int = state["actors"][actor]["last_command_seq"] + 1
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "pursuit_%s_%d" % [actor, seq], "actor_id": actor,
		"source": "manual" if actor == "player" else "npc", "kind": kind, "payload": payload}


func _draft(state: Dictionary) -> Array:
	var out: Array = []
	for id: String in state["draft_pending_actors"]:
		out.append(_command(state, "draft_commit", {"card_instance_ids": [] if id == "player" else state["actors"][id]["deck_state"]["candidates"].slice(0, 1)}, id))
	return out


func _save(ctx: Dictionary) -> bool:
	var capture := Codec.capture_checkpoint(ctx["state"])
	if not capture.get("ok", false):
		assert_true(false, str(capture.get("diagnostic")))
		return false
	var payload := Codec.encode_checkpoint(capture["checkpoint"])
	var transaction: GDScript = ctx["transaction"]
	var saved: Dictionary = transaction.checkpoint(ctx["world"], Layout.life_geometry(), payload, ctx["transcript"])
	assert_true(saved.get("ok", false), String(saved.get("diagnostic", "")))
	if not saved.get("ok", false): return false
	ctx["world"] = saved["candidate_state"]
	ctx["transcript"] = Codec.begin(ctx["state"])["transcript"]
	ctx["steps"] = 0
	return true


func _step(ctx: Dictionary, commands: Array = []) -> bool:
	var state: Dictionary = ctx["state"]
	var result := Step.step(state, commands)
	assert_true(result.get("ok", false), str(result.get("diagnostics")))
	if not result.get("ok", false): return false
	var appended := Codec.append_step(ctx["transcript"], state, commands, result)
	assert_true(appended.get("ok", false), str(appended.get("diagnostic")))
	if not appended.get("ok", false): return false
	ctx["transcript"] = appended["transcript"]
	ctx["state"] = result["state"]
	ctx["steps"] += 1
	var barrier := false
	for event: Dictionary in result["events"]:
		if event.get("kind") == "civil_offense_recorded": barrier = true
	return _save(ctx) if barrier or ctx["steps"] >= 120 or not result["state"]["terminal_result"].is_empty() else true


func _run(ctx: Dictionary, strategy: String, limit := 0) -> bool:
	# Use the source limit, including enough nonadvancing draft submissions.
	# The genuine build has three shields; do not tune stats to shorten proof.
	var budget: int = int(ctx["state"]["combat_tick_limit"]) + 1024 if limit == 0 else limit
	for _index in range(budget):
		var state: Dictionary = ctx["state"]
		if not state["terminal_result"].is_empty() and state["projectiles"].is_empty(): return _save(ctx) if ctx["steps"] > 0 else true
		var commands := _draft(state)
		var hero: Dictionary = state["actors"]["player"]
		if _index % 2000 == 0: print("PursuitTrace ", strategy, " tick=", state["combat_tick"], " HP=", hero["stats"]["hp"], " shield=", hero.get("shield", 0))
		if commands.is_empty() and state["terminal_result"].is_empty() and not hero["is_moving"] and hero["action_phase"] == "idle":
			if strategy == "attack": commands.append(_command(state, "basic_attack", {"target_id": "officer"}))
			elif strategy == "escape":
				var occupied: Array = []
				for id: String in state["actors"]:
					if id != "player" and state["actors"][id]["downed_tick"] == -1:
						var actor: Dictionary = state["actors"][id]
						occupied.append("%d,%d=%s" % [actor["cell_x"], actor["cell_y"], id])
				var exits: Array = []
				for exit: Dictionary in ctx["world"][World.ACTIVE_BATTLE_KEY]["setup_snapshot"]["authorized_exits"]: exits.append(exit["cell"])
				var path := Grid.best_path(state["board"], [hero["cell_x"], hero["cell_y"]], exits, occupied)
				if path.get("positions", []).size() > 1: commands.append(_command(state, "move", {"cell": path["positions"][1]}))
		if not _step(ctx, commands): return false
	assert_true(false, "actual pursuit trace did not drain within source budget: " + str({"budget": budget, "tick": ctx["state"]["combat_tick"], "phase": ctx["state"]["phase"], "hero": ctx["state"]["actors"]["player"]["stats"]}))
	return false


func test_actual_ready_case_admission_consumes_one_existing_stream_seed_without_recharging_case() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	var world: Dictionary = _ready_case["world"]
	assert_eq(pending["wanted"], world["wanted"])
	assert_eq(pending["qinghe_town"], world["qinghe_town"])
	assert_eq(pending["battles_fought"], world["battles_fought"])
	assert_eq(pending[World.NEXT_ATTEMPT_SEQ_KEY], world[World.NEXT_ATTEMPT_SEQ_KEY] + 1)
	var a: Dictionary = pending[World.ACTIVE_BATTLE_KEY]
	assert_eq(a["schema_version"], 9)
	assert_eq(a["setup_snapshot"]["pursuit_contact"], _ready_case["contact"])
	assert_eq(a["first_assault_commit"], {})
	assert_eq(Tx.begin(pending, Layout.life_geometry(), _ready_case["contact"], _ready_case["contact"]["player_pose"])["ok"], false)
	assert_eq(Tx.prepare(pending, Layout.life_geometry())["state"]["civil_participation"]["offense_records"], [])


func test_pending_roundtrip_remains_source_bound_and_cannot_withdraw_for_free() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	assert_true(SaveManager.save("user://test_pursuit_roundtrip", pending))
	var copy: Dictionary = SaveManager.load_latest("user://test_pursuit_roundtrip", World.save_state_migrations())
	assert_eq(copy, pending)
	assert_true(Tx.prepare(copy, Layout.life_geometry()).get("ok", false))
	assert_false(Tx.settle(copy, Layout.life_geometry(), true).get("ok", true))
	var forged := pending.duplicate(true)
	forged[World.ACTIVE_BATTLE_KEY]["setup_snapshot"]["pursuit_contact"]["crime_id"] = "crime#999999"
	assert_false(Tx.prepare(forged, Layout.life_geometry()).get("ok", true))


func test_attacking_actual_already_hostile_officer_adds_only_one_new_proved_victim() -> void:
	var ctx := _context()
	if ctx.is_empty(): return
	for _index in range(180):
		var state: Dictionary = ctx["state"]
		var commands := _draft(state)
		if commands.is_empty(): commands.append(_command(state, "basic_attack", {"target_id": "officer"}))
		if not _step(ctx, commands): return
		if not ctx["world"][World.ACTIVE_BATTLE_KEY]["first_assault_commit"].is_empty(): break
	var a: Dictionary = ctx["world"][World.ACTIVE_BATTLE_KEY]
	assert_false(a["first_assault_commit"].is_empty(), "real accepted action must create a save barrier")
	if a["first_assault_commit"].is_empty(): return
	assert_eq(a["first_assault_commit"]["victim_actor_id"], "officer")
	assert_eq(ctx["world"]["wanted"]["crimes"].size(), _ready_case["world"]["wanted"]["crimes"].size() + 1)
	assert_false(ctx["state"]["actors"]["officer"].has("retaliation_trigger_actor_id"), "hostile officer needs no invented retaliation")
	assert_true(Tx.prepare(ctx["world"], Layout.life_geometry()).get("ok", false))
	for _index in range(40):
		if not _step(ctx, _draft(ctx["state"])): return
	if not _save(ctx): return
	assert_eq(ctx["world"][World.ACTIVE_BATTLE_KEY]["additional_assault_commits"], [])


func test_actual_idle_capture_is_nonlethal_resolves_case_and_counts_battle_once() -> void:
	var ctx := _context()
	if ctx.is_empty() or not _run(ctx, "idle"): return
	assert_eq(ctx["state"]["terminal_result"], "defeat")
	assert_eq(ctx["state"]["actors"]["player"]["stats"]["hp"], 0)
	var settled := Tx.settle(ctx["world"], Layout.life_geometry())
	assert_true(settled.get("ok", false), String(settled.get("diagnostic", "")))
	if not settled.get("ok", false): return
	var after: Dictionary = settled["candidate_state"]
	var receipt: Dictionary = settled["receipt"]
	assert_eq(after["player"]["stats"]["hp"], 1)
	assert_eq(after["battles_fought"], _ready_case["world"]["battles_fought"] + 1)
	assert_eq(receipt["receipt_payload"]["first_assault_commit"], {})
	assert_eq(receipt["receipt_payload"]["response_settlement"]["disposition"], "captured")
	assert_eq(Protocol.receipt_diagnostic(receipt, receipt["battle_id"], after[World.NEXT_ATTEMPT_SEQ_KEY]), "")
	var job: Dictionary = after["qinghe_town"]["response_jobs"][_ready_case["contact"]["job_id"]]
	assert_eq(job["phase"], "completed")
	assert_eq(job["resolution"], "captured")
	assert_eq(job["crime_id"], _ready_case["contact"]["crime_id"])
	assert_true(Tx.lookup_receipt(after, receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"])["found"])
	assert_false(Tx.lookup_receipt(after, receipt["battle_id"], receipt["attempt_seq"], "0".repeat(64))["ok"])


func test_actual_escape_returns_every_body_and_keeps_original_job_and_new_sight_memory() -> void:
	var ctx := _context()
	if ctx.is_empty() or not _run(ctx, "escape"): return
	assert_eq(ctx["state"]["terminal_result"], "escape")
	var settled := Tx.settle(ctx["world"], Layout.life_geometry())
	assert_true(settled.get("ok", false), String(settled.get("diagnostic", "")))
	if not settled.get("ok", false): return
	var after: Dictionary = settled["candidate_state"]
	var receipt: Dictionary = settled["receipt"]
	assert_eq(after["wanted"], _ready_case["world"]["wanted"])
	assert_eq(after["battles_fought"], _ready_case["world"]["battles_fought"] + 1)
	var job: Dictionary = after["qinghe_town"]["response_jobs"][_ready_case["contact"]["job_id"]]
	assert_eq(job["phase"], "approaching")
	assert_eq(job["crime_id"], _ready_case["contact"]["crime_id"])
	assert_eq(job["last_interception_battle_id"], receipt["battle_id"])
	assert_eq(job["contact"], {})
	var dto: Dictionary = receipt["receipt_payload"]["response_settlement"]
	assert_eq(after["qinghe_town"]["player_local_pose"], dto["player_pose"])
	for role: String in dto["actor_poses"]:
		var actual: Dictionary = {}
		for row: Dictionary in after["qinghe_town"]["life"]["residents"]:
			if row["id"] == dto["actor_map"][role]: actual = {"site_id": row["site_id"], "floor_id": row["floor_id"], "cell": row["cell"]}
		assert_eq(actual, dto["actor_poses"][role])
	assert_eq(Protocol.receipt_diagnostic(receipt, receipt["battle_id"], after[World.NEXT_ATTEMPT_SEQ_KEY]), "")


func after_each() -> void:
	var directory := DirAccess.open("user://test_pursuit_roundtrip")
	if directory != null:
		for filename: String in directory.get_files(): directory.remove(filename)
		DirAccess.remove_absolute("user://test_pursuit_roundtrip")


func test_existing_profession_escape_on_town5_keeps_its_return_pose_and_original_job() -> void:
	var envelope: Dictionary = SaveManager.read_envelope(Case.FIXTURE)
	var enabled := World.plan_enable_civil_pursuit(envelope["state"], Layout.life_geometry())
	assert_true(enabled.get("ok", false), String(enabled.get("diagnostic", "")))
	if not enabled.get("ok", false): return
	var before: Dictionary = enabled["candidate_state"]
	assert_eq(before["qinghe_town"]["response_jobs"].values()[0]["phase"], "approaching")
	var pose: Dictionary = before["qinghe_town"]["player_local_pose"]
	@warning_ignore("integer_division")
	var binding := {"schema_version": 2, "target_id": "npc.qinghe.lu_qing", "site_id": pose["site_id"], "floor_id": pose["floor_id"],
		"player_source_cell": [int(pose["player_position_milli"][0]) / 16000, int(pose["player_position_milli"][1]) / 16000]}
	var begun := ProfessionTx.begin_profession(before, Layout.life_geometry(), binding, pose)
	assert_true(begun.get("ok", false), String(begun.get("diagnostic", "")))
	if not begun.get("ok", false): return
	assert_eq(begun["candidate_state"][World.ACTIVE_BATTLE_KEY]["schema_version"], 7)
	var ctx := _context_for(ProfessionTx, begun["candidate_state"])
	if ctx.is_empty() or not _run(ctx, "escape", 3000): return
	assert_eq(ctx["state"]["terminal_result"], "escape")
	var settled := ProfessionTx.settle(ctx["world"], Layout.life_geometry())
	assert_true(settled.get("ok", false), String(settled.get("diagnostic", "")))
	if not settled.get("ok", false): return
	var after: Dictionary = settled["candidate_state"]
	var returned: Dictionary = settled["receipt"]["receipt_payload"]["return_context"]
	assert_ne(returned, pose, "actual exit must end at a different source destination")
	assert_eq(after["qinghe_town"]["player_local_pose"], returned)
	assert_eq(after["qinghe_town"]["life"], before["qinghe_town"]["life"], "retain the old source version's snapshot-reset NPC promise")
	assert_eq(after["qinghe_town"]["response_jobs"], before["qinghe_town"]["response_jobs"])
	assert_true(SaveManager.save("user://test_pursuit_roundtrip", after))
	var restored: Dictionary = SaveManager.load_latest("user://test_pursuit_roundtrip", World.save_state_migrations())
	assert_eq(restored["qinghe_town"]["player_local_pose"], returned)
