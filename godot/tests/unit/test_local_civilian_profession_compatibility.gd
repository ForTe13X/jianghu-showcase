extends GutTest
## Real detached source/replay planners plus a byte-exact prior writer fixture.
## These tests do not constitute native input, animation or balance acceptance.
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Tx = preload("res://game/battle/local_civilian_battle_transaction.gd")
const V1 = preload("res://game/battle/local_civilian_battle_protocol.gd")
const V2 = preload("res://game/battle/local_civilian_battle_protocol_v2.gd")
const LifeCatalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const CivilProjection = preload("res://labs/skeleton_lab/presentation/qinghe_life_projection.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const FIXTURE := "res://data/saves/fixtures/save_v16_local_civilian_active6.json"
const PROFESSIONS := ["npc.qinghe.shen_shuoshu", "npc.qinghe.lu_qing", "npc.qinghe.liang_sihai"]


func test_new_source_is_an_exact_separate_identity_and_keeps_the_same_battle_rng_stream() -> void:
	var world := World.new_hex_game(2417)
	var binding := _binding(world, PROFESSIONS[0])
	var before := var_to_bytes(world)
	var old := Tx.begin(world, QingheTownLayout.life_geometry(), binding, _bookmark(binding))
	var next := Tx.begin_profession(world, QingheTownLayout.life_geometry(), binding, _bookmark(binding))
	assert_true(old.get("ok", false), old.get("diagnostic", ""))
	assert_true(next.get("ok", false), next.get("diagnostic", ""))
	if not old.get("ok", false) or not next.get("ok", false): return
	var old_active: Dictionary = old["candidate_state"][World.ACTIVE_BATTLE_KEY]
	var active: Dictionary = next["candidate_state"][World.ACTIVE_BATTLE_KEY]
	assert_eq(old_active["schema_version"], 6)
	assert_eq(active["schema_version"], 7)
	assert_eq(active["battle_id"], "rt.battle.local_civilian_v2_000001")
	assert_eq(active["source_admission_id"], "local_civilian_source_v2")
	assert_eq(active["ruleset_id"], "rt.ruleset.local_civilian_v2")
	assert_eq(active["seed"], old_active["seed"])
	assert_eq(next["candidate_state"][World.RNG_CURSORS_KEY], old["candidate_state"][World.RNG_CURSORS_KEY])
	assert_eq(next["candidate_state"][World.NEXT_ATTEMPT_SEQ_KEY], world[World.NEXT_ATTEMPT_SEQ_KEY] + 1)
	assert_eq(var_to_bytes(world), before)
	assert_eq(V2.active_diagnostic(active, 2, World.rt_battle_world_revision_hash(next["candidate_state"])), "")
	assert_false(V1.active_diagnostic(active, 2, World.rt_battle_world_revision_hash(next["candidate_state"])).is_empty())
	assert_false(V2.active_diagnostic(old_active, 2, World.rt_battle_world_revision_hash(old["candidate_state"])).is_empty())


func test_three_actual_profession_openings_prepare_independently_and_rehashed_pack_forgery_is_refused() -> void:
	for id: String in PROFESSIONS:
		var pending := _pending(id)
		if pending.is_empty(): return
		var active: Dictionary = pending[World.ACTIVE_BATTLE_KEY]
		var pack: Dictionary = active["setup_snapshot"]["resident_combat_profile"]["profession_pack"]
		assert_false(pack.is_empty())
		assert_eq(active["participant_map"], {"player": "player", "resident": id})
		assert_true(Tx.prepare(pending, QingheTownLayout.life_geometry()).get("ok", false))
		var forged := pending.duplicate(true)
		var forged_active: Dictionary = forged[World.ACTIVE_BATTLE_KEY]
		forged_active["setup_snapshot"]["resident_combat_profile"]["profession_pack"]["role_id"] = "invented_role"
		forged_active["setup_hash"] = StateHash.of(forged_active["setup_snapshot"])
		assert_false(Tx.prepare(forged, QingheTownLayout.life_geometry()).get("ok", true),
			"source independently rebuilds the whole authored pack, not just its refreshed hash")


func test_first_accepted_v2_start_saves_one_crime_and_recovers_same_replay_without_post_assault_withdrawal() -> void:
	var pending := _pending(PROFESSIONS[1])
	if pending.is_empty(): return
	var submission := _attack_submission(pending)
	if submission.is_empty(): return
	var planned := Tx.checkpoint(pending, QingheTownLayout.life_geometry(), submission["payload"], submission["segment"])
	assert_true(planned.get("ok", false), planned.get("diagnostic", ""))
	if not planned.get("ok", false): return
	var state: Dictionary = planned["candidate_state"]
	assert_eq(state["wanted"]["wanted_points"], pending["wanted"]["wanted_points"] + 30)
	assert_eq(state["wanted"]["crimes"].size(), pending["wanted"]["crimes"].size() + 1)
	assert_eq(state["next_seed"], pending["next_seed"])
	assert_eq(state["battles_fought"], pending["battles_fought"])
	assert_true(Tx.prepare(state, QingheTownLayout.life_geometry()).get("ok", false))
	assert_false(Tx.settle(state, QingheTownLayout.life_geometry(), true).get("ok", true))
	var retry := Tx.checkpoint(state, QingheTownLayout.life_geometry(), submission["payload"], submission["segment"])
	assert_true(retry.get("already_committed", false))
	assert_eq(retry.get("candidate_state"), state)
	var forged: Dictionary = submission["segment"].duplicate(true)
	forged["steps"][-1]["diagnostics"].append("not_the_saved_submission")
	assert_false(Tx.checkpoint(state, QingheTownLayout.life_geometry(), submission["payload"], forged).get("ok", true))


func test_receipt6_withdrawal_and_duplicate_lookup_preserve_exact_resources_law_seed_and_bookmark() -> void:
	var pending := _pending(PROFESSIONS[2])
	if pending.is_empty(): return
	var planned := Tx.settle(pending, QingheTownLayout.life_geometry(), true)
	assert_true(planned.get("ok", false), planned.get("diagnostic", ""))
	if not planned.get("ok", false): return
	var receipt: Dictionary = planned["receipt"]
	var result: Dictionary = planned["candidate_state"]
	assert_eq(receipt["schema_version"], 6)
	assert_eq(receipt["settlement_policy_version"], V2.POLICY_ID)
	assert_eq(V2.receipt_diagnostic(receipt, receipt["battle_id"], result[World.NEXT_ATTEMPT_SEQ_KEY]), "")
	assert_false(V1.receipt_diagnostic(receipt, receipt["battle_id"], result[World.NEXT_ATTEMPT_SEQ_KEY]).is_empty())
	for key: String in ["wanted", "battles_fought", "record", "next_seed", "coin", "inventory", "qinghe_town"]:
		assert_eq(result[key], pending[key], key)
	assert_eq(result["player"], pending["player"])
	assert_eq(receipt["receipt_payload"]["return_context"], pending[World.ACTIVE_BATTLE_KEY]["return_context"])
	assert_true(Tx.lookup_receipt(result, receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"]).get("found", false))
	assert_false(Tx.lookup_receipt(result, receipt["battle_id"], receipt["attempt_seq"], "0".repeat(64)).get("ok", true))
	var forged := receipt.duplicate(true)
	forged["receipt_payload"]["source_admission_id"] = V1.SOURCE_ADMISSION_ID
	forged["outcome_hash"] = StateHash.of(forged["receipt_payload"])
	assert_false(V2.receipt_diagnostic(forged, forged["battle_id"], result[World.NEXT_ATTEMPT_SEQ_KEY]).is_empty())


func test_v2_source_exit_drains_real_terminal_and_receipt6_returns_to_the_authorized_physical_neighbor() -> void:
	var pending := _pending(PROFESSIONS[0])
	if pending.is_empty(): return
	var submission := _escape_submission(pending)
	if submission.is_empty(): return
	var saved := Tx.checkpoint(pending, QingheTownLayout.life_geometry(), submission["payload"], submission["segment"])
	assert_true(saved.get("ok", false), saved.get("diagnostic", ""))
	if not saved.get("ok", false): return
	var planned := Tx.settle(saved["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(planned.get("ok", false), planned.get("diagnostic", ""))
	if not planned.get("ok", false): return
	var receipt: Dictionary = planned["receipt"]
	var payload: Dictionary = receipt["receipt_payload"]
	assert_eq(receipt["schema_version"], 6)
	assert_eq(payload["result"], "escape")
	assert_eq(payload["player"]["hp_after"], submission["state"]["actors"]["player"]["stats"]["hp"])
	assert_eq(payload["player"]["qi_after"], submission["state"]["actors"]["player"]["stats"]["qi"])
	var exit: Dictionary = payload["return_evidence"]["authorized_exit"]
	assert_false(exit.is_empty())
	assert_eq(payload["return_context"]["site_id"], exit["to"]["site_id"])
	assert_eq(payload["return_context"]["floor_id"], exit["to"]["floor_id"])
	assert_eq(payload["return_context"]["player_position_milli"],
		[int(exit["to"]["cell"][0]) * 16000 + 8000, int(exit["to"]["cell"][1]) * 16000 + 8000])
	assert_eq(V2.receipt_diagnostic(receipt, receipt["battle_id"], planned["candidate_state"][World.NEXT_ATTEMPT_SEQ_KEY]), "")
	assert_eq(planned["candidate_state"]["wanted"], pending["wanted"])
	assert_eq(planned["candidate_state"]["next_seed"], pending["next_seed"])
	assert_eq(planned["candidate_state"]["battles_fought"], pending["battles_fought"], "a neutral escape remains unassaulted")


func test_genuine_save16_active6_and_prior_receipt5_migrate_exactly_and_rebuild_only_v1() -> void:
	var envelope: Variant = SaveManager.read_envelope(FIXTURE)
	assert_not_null(envelope)
	if envelope == null: return
	assert_eq(envelope["save_version"], 16)
	var world: Dictionary = envelope["state"]
	var before := var_to_bytes(world)
	assert_true(World.is_valid(world))
	assert_eq(world[World.ACTIVE_BATTLE_KEY]["schema_version"], 6)
	var moved: Variant = SaveManager.migrate(world, 16, 17, World.save_state_migrations())
	assert_not_null(moved)
	if moved == null: return
	assert_eq(var_to_bytes(moved), before)
	assert_eq(var_to_bytes(world), before)
	var prepared := Tx.prepare(moved, QingheTownLayout.life_geometry())
	assert_true(prepared.get("ok", false), prepared.get("diagnostic", ""))
	assert_eq(moved[World.ACTIVE_BATTLE_KEY]["source_admission_id"], V1.SOURCE_ADMISSION_ID)
	var old_receipts := 0
	for id: String in moved[World.SETTLEMENT_RECEIPTS_KEY]:
		var receipt: Dictionary = moved[World.SETTLEMENT_RECEIPTS_KEY][id]
		assert_eq(receipt["schema_version"], 5)
		assert_eq(V1.receipt_diagnostic(receipt, id, moved[World.NEXT_ATTEMPT_SEQ_KEY]), "")
		old_receipts += 1
	assert_gt(old_receipts, 0)


func test_save16_cannot_claim_future_active7_or_receipt6_and_ordinary_identity_is_not_roster_adoption() -> void:
	var current := World.new_hex_game(2417)
	var before := var_to_bytes(current)
	var ordinary: Variant = SaveManager.migrate(current, 16, 17, World.save_state_migrations())
	assert_eq(var_to_bytes(ordinary), before)
	assert_eq(var_to_bytes(current), before)
	var pending := _pending(PROFESSIONS[0])
	if pending.is_empty(): return
	assert_null(SaveManager.migrate(pending, 16, 17, World.save_state_migrations()))
	assert_push_error("迁移器返回非对象")
	var settled := Tx.settle(pending, QingheTownLayout.life_geometry(), true)
	assert_true(settled.get("ok", false))
	if not settled.get("ok", false): return
	assert_null(SaveManager.migrate(settled["candidate_state"], 16, 17, World.save_state_migrations()))
	assert_push_error("迁移器返回非对象")
	assert_true(World.is_valid(pending), "migration rejection cannot mutate the new writer state")


func test_current_core_identity_step_keeps_opaque_consumers_and_deep_copy_semantics() -> void:
	var old := {"consumer": {"pending": "opaque", "counter": 9}}
	var moved: Variant = SaveManager.migrate(old, 16, 17, SaveManager._migrations())
	assert_eq(moved, old)
	moved["consumer"]["counter"] = 11
	assert_eq(old["consumer"]["counter"], 9)


func _pending(id: String) -> Dictionary:
	var world := World.new_hex_game(2417)
	var binding := _binding(world, id)
	if binding.is_empty(): return {}
	var planned := Tx.begin_profession(world, QingheTownLayout.life_geometry(), binding, _bookmark(binding))
	assert_true(planned.get("ok", false), planned.get("diagnostic", ""))
	return planned.get("candidate_state", {})


func _binding(world: Dictionary, id: String) -> Dictionary:
	var npc := CivilProjection.npc(world, id)
	assert_false(npc.is_empty())
	if npc.is_empty(): return {}
	var source := LifeCatalog.compile_geometry(QingheTownLayout.life_geometry())
	for direction: Vector2i in [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]:
		var cell: Vector2i = npc["cell"] + direction
		var address := {"site_id": npc["site_id"], "floor_id": npc["floor_id"], "cell": [cell.x, cell.y]}
		if not source.address_valid(address): continue
		var occupied := false
		for other: Dictionary in CivilProjection.roster(world):
			if other["site_id"] == npc["site_id"] and other["floor_id"] == npc["floor_id"] and other["cell"] == cell: occupied = true
		if not occupied:
			return {"schema_version": 2, "target_id": id, "site_id": npc["site_id"],
				"floor_id": npc["floor_id"], "player_source_cell": [cell.x, cell.y]}
	fail_test("no actual free legal resident neighbor")
	return {}


func _bookmark(binding: Dictionary) -> Dictionary:
	return {"schema_version": 1, "screen": "town", "tile_id": QingheTownLayout.TILE_ID,
		"site_id": binding["site_id"], "floor_id": binding["floor_id"],
		"player_position_milli": [int(binding["player_source_cell"][0]) * 16000 + 8000,
			int(binding["player_source_cell"][1]) * 16000 + 8000], "transition": "none", "facing_row": 0}


func _escape_submission(pending: Dictionary) -> Dictionary:
	var prepared := Tx.prepare(pending, QingheTownLayout.life_geometry())
	assert_true(prepared.get("ok", false), prepared.get("diagnostic", ""))
	if not prepared.get("ok", false): return {}
	var state: Dictionary = prepared["state"]
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	var commands: Array[Dictionary] = []
	for id: String in state["draft_pending_actors"]:
		var actor: Dictionary = state["actors"][id]
		commands.append(_command(state, 0 if id == "player" else int(actor["last_command_seq"]) + 1,
			"draft_commit", {"card_instance_ids": [] if id == "player" else actor["deck_state"]["candidates"].slice(0, 1)}, id))
	var result := Step.step(state, commands)
	assert_true(result.get("ok", false))
	transcript = Codec.append_step(transcript, state, commands, result)["transcript"]
	state = result["state"]
	var occupied: Array = []
	for entry: String in state["occupancy"]:
		if not entry.ends_with("=player"): occupied.append(entry)
	var hero: Dictionary = state["actors"]["player"]
	var route := Grid.best_path(state["board"], [hero["cell_x"], hero["cell_y"]], state["escape_cells"], occupied)
	assert_false(route.is_empty(), "the actual source must admit an ordinary route to its authorized exit")
	if route.is_empty(): return {}
	var seq := 1
	for cell: Array in route["positions"].slice(1):
		commands = [_command(state, seq, "move", {"cell": cell}, "player")]
		seq += 1
		result = Step.step(state, commands)
		assert_true(result.get("ok", false))
		transcript = Codec.append_step(transcript, state, commands, result)["transcript"]
		state = result["state"]
		var waited := 0
		while state["actors"]["player"]["is_moving"] and waited < 60:
			result = Step.step(state, [])
			transcript = Codec.append_step(transcript, state, [], result)["transcript"]
			state = result["state"]
			waited += 1
		assert_false(state["actors"]["player"]["is_moving"])
	for tick in range(90):
		if not String(state["terminal_result"]).is_empty(): break
		result = Step.step(state, [])
		transcript = Codec.append_step(transcript, state, [], result)["transcript"]
		state = result["state"]
	assert_eq(state["terminal_result"], "escape")
	if state["terminal_result"] != "escape": return {}
	return {"state": state, "segment": transcript,
		"payload": Codec.encode_checkpoint(Codec.capture_checkpoint(state)["checkpoint"])}


func _attack_submission(pending: Dictionary) -> Dictionary:
	var prepared := Tx.prepare(pending, QingheTownLayout.life_geometry())
	assert_true(prepared.get("ok", false), prepared.get("diagnostic", ""))
	if not prepared.get("ok", false): return {}
	var state: Dictionary = prepared["state"]
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	var commands: Array[Dictionary] = []
	for id: String in state["draft_pending_actors"]:
		var actor: Dictionary = state["actors"][id]
		commands.append(_command(state, 0 if id == "player" else int(actor["last_command_seq"]) + 1,
			"draft_commit", {"card_instance_ids": [] if id == "player" else actor["deck_state"]["candidates"].slice(0, 1)}, id))
	var result := Step.step(state, commands)
	assert_true(result.get("ok", false))
	transcript = Codec.append_step(transcript, state, commands, result)["transcript"]
	state = result["state"]
	commands = [_command(state, 1, "basic_attack", {"target_id": "resident"}, "player")]
	result = Step.step(state, commands)
	assert_true(result.get("ok", false))
	transcript = Codec.append_step(transcript, state, commands, result)["transcript"]
	state = result["state"]
	return {"state": state, "segment": transcript,
		"payload": Codec.encode_checkpoint(Codec.capture_checkpoint(state)["checkpoint"])}


func _command(state: Dictionary, seq: int, kind: String, payload: Dictionary, id: String) -> Dictionary:
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "profession_test_%s_%d" % [id, seq], "actor_id": id,
		"source": "manual" if id == "player" else "npc", "kind": kind, "payload": payload}
