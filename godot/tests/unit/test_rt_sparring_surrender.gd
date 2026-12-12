extends GutTest
## Detached B01 command, replay, drain, and saved-pending loss-cost evidence.
## Main's world Start/Resume signal remains closed.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const SAVE_DIR := "user://test_rt_sparring_surrender"
const Admission = preload("res://game/battle/world_sparring_source_admission.gd")
const Outcome = preload("res://game/battle/world_sparring_outcome.gd")
const Settlement = preload("res://game/battle/world_sparring_settlement_candidate.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const ReplayVerifier = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const WorldState = preload("res://labs/skeleton_lab/game_state.gd")
const BATTLE_ID := "rt.battle.qinghe_sparring_000001"
const SEED := 71013


func before_each() -> void:
	_wipe_saves()


func after_each() -> void:
	await get_tree().process_frame
	_wipe_saves()


func test_manual_surrender_is_replayable_and_applies_existing_spar_loss_cost_once() -> void:
	var fixture := _fixture()
	assert_true(bool(fixture.get("ok", false)), String(fixture.get("diagnostic", "")))
	if not bool(fixture.get("ok", false)):
		return
	var base: Dictionary = fixture["battle"]
	var base_hash := StateHash.of(base)
	var command := _command(base)
	var result := BattleStep.step(base, [command])
	assert_true(bool(result.get("ok", false)), String(result.get("diagnostic", "")))
	if not bool(result.get("ok", false)):
		return
	var terminal: Dictionary = result["state"]
	assert_eq(StateHash.of(base), base_hash, "the reducer cannot mutate its source checkpoint")
	assert_eq(String(terminal["terminal_result"]), "surrender")
	assert_eq(int(terminal["combat_tick"]), 13)
	assert_eq(String(terminal["terminal_surrender_actor_id"]), "world_player")
	assert_eq(int(terminal["terminal_surrender_command_seq"]), 0)
	assert_eq(int(terminal["terminal_surrender_tick"]), 12)
	assert_eq(int(terminal["actors"]["world_player"]["stats"]["hp"]), 83)
	assert_eq(int(terminal["actors"]["world_player"]["stats"]["qi"]), 23)
	assert_eq(String(result["events"][0]["kind"]), "actor_surrendered")
	assert_eq(String(result["events"][1]["result"]), "surrender")
	assert_eq(result["policy_trace"], {"evaluation_deltas": [], "policy_commands": []})

	var opening := SnapshotCodec.capture_checkpoint(base)
	var transcript := SnapshotCodec.begin(base)
	assert_true(bool(opening.get("ok", false)))
	assert_true(bool(transcript.get("ok", false)))
	if not bool(opening.get("ok", false)) or not bool(transcript.get("ok", false)):
		return
	var encoded_base := SnapshotCodec.encode_checkpoint(opening["checkpoint"])
	var recorded := SnapshotCodec.append_step(transcript["transcript"], base, [command], result)
	assert_true(bool(recorded.get("ok", false)))
	if not bool(recorded.get("ok", false)):
		return
	var replayed := ReplayVerifier.verify(encoded_base, fixture["content"], recorded["transcript"])
	assert_true(bool(replayed.get("ok", false)), String(replayed.get("diagnostic", "")))
	if bool(replayed.get("ok", false)):
		assert_eq(replayed["final_state_hash"], StateHash.of(terminal))
	var tampered: Dictionary = recorded["transcript"].duplicate(true)
	(tampered["steps"][0]["commands"][0] as Dictionary)["source"] = "auto"
	assert_false(bool(ReplayVerifier.verify(encoded_base, fixture["content"], tampered).get("ok", true)),
		"a replayed automatic proposal cannot impersonate explicit surrender")

	var world := _pending_world(fixture, terminal)
	assert_true(WorldState.is_valid(world))
	if not WorldState.is_valid(world):
		return
	var before := world.duplicate(true)
	var projected := Outcome.project(world)
	assert_true(bool(projected.get("ok", false)), String(projected.get("diagnostic", "")))
	if not bool(projected.get("ok", false)):
		return
	assert_eq(String(projected["outcome"]["result"]), "surrender")
	var planned := Settlement.plan(world)
	assert_true(bool(planned.get("ok", false)), String(planned.get("diagnostic", "")))
	if not bool(planned.get("ok", false)):
		return
	var candidate: Dictionary = planned["candidate_state"]
	assert_eq(candidate["player"]["stats"]["hp"], 83)
	assert_eq(candidate["player"][WorldState.PLAYER_CURRENT_QI_KEY], 23)
	assert_eq(candidate["battles_fought"], int(world["battles_fought"]) + 1)
	assert_eq(candidate["next_seed"], world["next_seed"])
	assert_eq(candidate[WorldState.RNG_CURSORS_KEY], world[WorldState.RNG_CURSORS_KEY])
	assert_eq(planned["receipt"]["receipt_payload"]["result"], "surrender")
	var expected := before.duplicate(true)
	expected["player"]["stats"]["hp"] = 83
	expected["player"][WorldState.PLAYER_CURRENT_QI_KEY] = 23
	expected["battles_fought"] = int(before["battles_fought"]) + 1
	expected[WorldState.ACTIVE_BATTLE_KEY] = {}
	expected[WorldState.SETTLEMENT_RECEIPTS_KEY][BATTLE_ID] = planned["receipt"].duplicate(true)
	assert_eq(candidate, expected, "surrender grants no reward, injury, death, crime or other world rewrite")
	assert_false(bool(Settlement.plan(candidate).get("ok", true)),
		"the receipted attempt cannot plan a second settlement")
	assert_eq(world, before, "detached projection and planning do not write the world")


func test_surrender_rejects_nonplayer_or_nonmanual_intent_and_forged_marker() -> void:
	var fixture := _fixture()
	assert_true(bool(fixture.get("ok", false)), String(fixture.get("diagnostic", "")))
	if not bool(fixture.get("ok", false)):
		return
	var base: Dictionary = fixture["battle"]
	for pair: Array in [["auto", "world_player"], ["npc", "world_rival"]]:
		var refused := BattleStep.step(base, [_command(base, String(pair[0]), String(pair[1]))])
		assert_true(bool(refused.get("ok", false)))
		if bool(refused.get("ok", false)):
			assert_eq(String(refused["state"]["terminal_result"]), "")
	var stale: Dictionary = base.duplicate(true)
	stale["actors"]["world_player"]["last_command_seq"] = 0
	var refused_seq := BattleStep.step(stale, [_command(stale)])
	assert_true(bool(refused_seq.get("ok", false)))
	if bool(refused_seq.get("ok", false)):
		assert_eq(String(refused_seq["state"]["terminal_result"]), "")
	var already_downed: Dictionary = base.duplicate(true)
	already_downed["actors"]["world_rival"]["stats"]["hp"] = 0
	already_downed["actors"]["world_rival"]["is_downed"] = true
	already_downed["actors"]["world_rival"]["downed_tick"] = 11
	var refused_after_win := BattleStep.step(already_downed, [_command(already_downed)])
	assert_true(bool(refused_after_win.get("ok", false)))
	if bool(refused_after_win.get("ok", false)):
		assert_ne(String(refused_after_win["state"]["terminal_result"]), "surrender",
			"a player cannot convert an already downed rival into a surrender loss")
	var ended := BattleStep.step(base, [_command(base)])
	assert_true(bool(ended.get("ok", false)))
	if not bool(ended.get("ok", false)):
		return
	var no_marker: Dictionary = ended["state"].duplicate(true)
	no_marker.erase("terminal_surrender_actor_id")
	var world := _pending_world(fixture, no_marker)
	assert_true(WorldState.is_valid(world))
	assert_false(bool(Outcome.project(world).get("ok", true)),
		"a self-hashed terminal without reducer intent evidence is insufficient")
	var wrong_actor: Dictionary = ended["state"].duplicate(true)
	wrong_actor["terminal_surrender_actor_id"] = "world_rival"
	assert_false(bool(Outcome.project(_pending_world(fixture, wrong_actor)).get("ok", true)))
	var wrong_tick: Dictionary = ended["state"].duplicate(true)
	wrong_tick["terminal_surrender_tick"] = int(wrong_tick["combat_tick"])
	assert_false(bool(Outcome.project(_pending_world(fixture, wrong_tick)).get("ok", true)))
	var win: Dictionary = ended["state"].duplicate(true)
	for key: String in ["terminal_surrender_actor_id", "terminal_surrender_request_id",
			"terminal_surrender_command_seq", "terminal_surrender_tick"]:
		win.erase(key)
	win["terminal_result"] = "player_win"
	win["actors"]["world_rival"]["stats"]["hp"] = 0
	win["actors"]["world_rival"]["is_downed"] = true
	win["actors"]["world_rival"]["downed_tick"] = 12
	assert_true(bool(Outcome.project(_pending_world(fixture, win)).get("ok", false)),
		"the original player-win terminal remains projectable")
	win["terminal_surrender_tick"] = 12
	assert_false(bool(Outcome.project(_pending_world(fixture, win)).get("ok", true)),
		"a partial surrender marker cannot coexist with another terminal result")


func test_surrender_keeps_released_projectiles_until_reducer_drain() -> void:
	var fixture := _fixture()
	assert_true(bool(fixture.get("ok", false)), String(fixture.get("diagnostic", "")))
	if not bool(fixture.get("ok", false)):
		return
	var base: Dictionary = fixture["battle"].duplicate(true)
	base["projectiles"] = [
		"same_tick_rival_bolt|world_rival|enemy|1|1|-1|0|12|1|100|1|0|0|none|0|10000|physical|10000",
		"late_rival_bolt|world_rival|enemy|2|1|-1|0|13|2|10|1|0|0|none|0|10000|physical|10000",
	]
	var result := BattleStep.step(base, [_command(base)])
	assert_true(bool(result.get("ok", false)), String(result.get("diagnostic", "")))
	if not bool(result.get("ok", false)):
		return
	var inflight: Dictionary = result["state"]
	assert_eq(String(inflight["terminal_result"]), "surrender")
	assert_eq((inflight["projectiles"] as Array).size(), 1)
	assert_true(_has_event(result["events"], "projectile_contact"),
		"a bolt due on the surrender tick still resolves through hit rules")
	assert_true(_has_event(result["events"], "hit"),
		"the due contact uses the ordinary deterministic hit channel")
	assert_lt(int(inflight["actors"]["world_player"]["stats"]["hp"]), 83,
		"same-tick released contact remains part of the exact terminal HP cost")
	var pending := Outcome.project(_pending_world(fixture, inflight))
	assert_false(bool(pending.get("ok", true)))
	assert_true(String(pending.get("diagnostic", "")).contains("projectiles"))
	var drained_state := inflight
	for _index in range(3):
		if (drained_state["projectiles"] as Array).is_empty():
			break
		var drained := BattleStep.step(drained_state, [])
		assert_true(bool(drained.get("ok", false)), String(drained.get("diagnostic", "")))
		if not bool(drained.get("ok", false)):
			return
		drained_state = drained["state"]
		assert_eq(String(drained_state["terminal_result"]), "surrender")
	assert_true((drained_state["projectiles"] as Array).is_empty())
	var terminal_world := _pending_world(fixture, drained_state)
	var projected := Outcome.project(terminal_world)
	assert_true(bool(projected.get("ok", false)), String(projected.get("diagnostic", "")))
	if bool(projected.get("ok", false)):
		assert_eq(int(projected["outcome"]["player_hp"]),
			int(drained_state["actors"]["world_player"]["stats"]["hp"]))
	var planned := Settlement.plan(terminal_world)
	assert_true(bool(planned.get("ok", false)), String(planned.get("diagnostic", "")))
	if bool(planned.get("ok", false)):
		assert_eq(int(planned["candidate_state"]["player"]["stats"]["hp"]),
			int(drained_state["actors"]["world_player"]["stats"]["hp"]),
			"loss cost uses HP after every same-tick and later released contact")


func test_main_saves_replayed_surrender_and_cold_duplicate_does_not_write() -> void:
	var main := _boot()
	# This held B01 source producer is a retained V1 consumer. Continue performs
	# the public geography/civil upgrades without adopting a rich build or
	# changing B01's independently pinned content and surrender semantics.
	var historical := WorldState.new_game(WorldState.BASE_SEED)
	assert_true(SaveManager.save(SAVE_DIR, historical))
	main.call("_on_continue_requested")
	assert_true(LtInventory.is_valid(main.game_state()[WorldState.INVENTORY_KEY]))
	assert_false(main.game_state().has(WorldState.MARTIAL_BUILD_KEY))
	var admitted := Admission.plan_start(main.game_state(), BattleAssembler.load_libs(),
		WorldState.load_item_defs())
	assert_true(bool(admitted.get("ok", false)), String(admitted.get("diagnostic", "")))
	if not bool(admitted.get("ok", false)):
		return
	var request: Dictionary = admitted["request"]
	var plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	assert_true(bool(plan.get("ok", false)), String(plan.get("diagnostic", "")))
	if not bool(plan.get("ok", false)):
		return
	var started: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_true(bool(started.get("ok", false)), String(started.get("diagnostic", "")))
	if not bool(started.get("ok", false)):
		return
	var pending_before: Dictionary = main.game_state().duplicate(true)
	var content: Dictionary = ContentLoader.load_directory(Admission.CONTENT_DIRECTORY)
	var opening := String(started["active_battle"]["checkpoint_payload"])
	var decoded := SnapshotCodec.decode_checkpoint(opening, content)
	assert_true(bool(decoded.get("ok", false)), String(decoded.get("diagnostic", "")))
	if not bool(decoded.get("ok", false)):
		return
	var battle: Dictionary = decoded["state"]
	assert_eq(String(battle["phase"]), "draft")
	var begun := SnapshotCodec.begin(battle)
	assert_true(bool(begun.get("ok", false)), String(begun.get("diagnostic", "")))
	if not bool(begun.get("ok", false)):
		return
	var command := _command(battle)
	var advanced := BattleStep.step(battle, [command])
	assert_true(bool(advanced.get("ok", false)), String(advanced.get("diagnostic", "")))
	if not bool(advanced.get("ok", false)):
		return
	var terminal: Dictionary = advanced["state"]
	assert_eq(String(terminal["terminal_result"]), "surrender")
	var recorded := SnapshotCodec.append_step(begun["transcript"], battle,
		[command], advanced)
	assert_true(bool(recorded.get("ok", false)), String(recorded.get("diagnostic", "")))
	if not bool(recorded.get("ok", false)):
		return
	var captured := SnapshotCodec.capture_checkpoint(terminal)
	assert_true(bool(captured.get("ok", false)), String(captured.get("diagnostic", "")))
	if not bool(captured.get("ok", false)):
		return
	var payload := SnapshotCodec.encode_checkpoint(captured["checkpoint"])
	var battle_id := String(plan["battle_id"])
	var sink: Callable = main.call("_rt_sparring_checkpoint_sink", battle_id)
	assert_true(bool(sink.call(payload, recorded["transcript"])),
		"Main saves only the replay-verified surrender checkpoint")
	var saved_pending: Dictionary = main.game_state().duplicate(true)
	assert_eq(String(saved_pending[WorldState.ACTIVE_BATTLE_KEY]["checkpoint_payload"]), payload)
	assert_eq(int(saved_pending[WorldState.ACTIVE_BATTLE_KEY]["checkpoint_seq"]), 1)
	var outcome_plan := Settlement.plan(saved_pending)
	assert_true(bool(outcome_plan.get("ok", false)),
		String(outcome_plan.get("diagnostic", "")))
	if not bool(outcome_plan.get("ok", false)):
		return
	var attempt_seq := int(plan["attempt_seq"])
	var outcome_hash := String(outcome_plan["outcome_hash"])
	var settled: Dictionary = main.call("_settle_rt_sparring_terminal",
		battle_id, attempt_seq, outcome_hash)
	assert_true(bool(settled.get("ok", false)), String(settled.get("diagnostic", "")))
	assert_false(bool(settled.get("already_settled", true)))
	if not bool(settled.get("ok", false)):
		return
	var world_after: Dictionary = main.game_state().duplicate(true)
	var receipt: Dictionary = settled["receipt"]
	assert_eq(String(receipt["receipt_payload"]["result"]), "surrender")
	assert_eq(int(world_after["player"]["stats"]["hp"]),
		int(terminal["actors"]["world_player"]["stats"]["hp"]))
	assert_eq(int(world_after["player"][WorldState.PLAYER_CURRENT_QI_KEY]),
		int(terminal["actors"]["world_player"]["stats"]["qi"]))
	assert_eq(int(world_after["battles_fought"]), int(pending_before["battles_fought"]) + 1)
	assert_eq(world_after["next_seed"], pending_before["next_seed"])
	assert_eq(world_after[WorldState.RNG_CURSORS_KEY], pending_before[WorldState.RNG_CURSORS_KEY])
	assert_true((world_after[WorldState.ACTIVE_BATTLE_KEY] as Dictionary).is_empty())
	var slots_after := _save_slots()
	var cold := _boot()
	cold.call("_on_continue_requested")
	assert_eq(cold.game_state(), world_after)
	var duplicate: Dictionary = cold.call("_settle_rt_sparring_terminal",
		battle_id, attempt_seq, outcome_hash)
	assert_true(bool(duplicate.get("ok", false)))
	assert_true(bool(duplicate.get("already_settled", false)))
	assert_eq(duplicate.get("receipt", {}), receipt)
	assert_eq(cold.game_state(), world_after)
	assert_eq(_save_slots(), slots_after,
		"a cold duplicate acknowledges the durable receipt without writing a save")


func _boot() -> SkeletonMain:
	var main: SkeletonMain = MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(SAVE_DIR)
	main.set_run_seed(WorldState.BASE_SEED)
	add_child_autofree(main)
	return main


func _save_slots() -> Dictionary:
	var slots := {}
	for name in ["save.json", "save.1.json", "save.2.json", SaveManager.TMP_NAME]:
		var path := SAVE_DIR.path_join(name)
		slots[name] = FileAccess.get_file_as_bytes(path) if FileAccess.file_exists(path) else null
	return slots


func _wipe_saves() -> void:
	var absolute := ProjectSettings.globalize_path(SAVE_DIR)
	if not DirAccess.dir_exists_absolute(absolute):
		return
	var directory := DirAccess.open(absolute)
	if directory == null:
		return
	for file_name in directory.get_files():
		directory.remove(file_name)
	DirAccess.remove_absolute(absolute)


func _has_event(events: Array, kind: String) -> bool:
	for event_value: Variant in events:
		if typeof(event_value) == TYPE_DICTIONARY \
				and String((event_value as Dictionary).get("kind", "")) == kind:
			return true
	return false


func _fixture() -> Dictionary:
	var world := WorldState.new_game(WorldState.BASE_SEED)
	var admitted := Admission.plan_start(world, BattleAssembler.load_libs(),
		WorldState.load_item_defs())
	if not bool(admitted.get("ok", false)):
		return {"ok": false, "diagnostic": String(admitted.get("diagnostic", "source admission failed"))}
	var content: Dictionary = ContentLoader.load_directory(Admission.CONTENT_DIRECTORY)
	if content.is_empty():
		return {"ok": false, "diagnostic": "closed B01 stage did not load"}
	var request: Dictionary = admitted["request"]
	var scenario: Dictionary = request["setup_snapshot"]["scenario"]
	var battle_value: Variant = BattleFactory.begin_with_scenario(content, scenario,
		BATTLE_ID, SEED)
	if typeof(battle_value) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "source-pinned B01 battle failed construction"}
	var battle: Dictionary = battle_value
	battle["phase"] = "action"
	battle["draft_pending_actors"] = []
	battle["combat_tick"] = 12
	battle["actors"]["world_player"]["stats"]["hp"] = 83
	battle["actors"]["world_player"]["stats"]["qi"] = 23
	return {"ok": true, "world": world, "request": request, "content": content,
		"battle": battle, "diagnostic": ""}


func _command(battle: Dictionary, source: String = "manual",
		actor_id: String = "world_player") -> Dictionary:
	return {"schema_version": 1, "battle_id": String(battle["battle_id"]),
		"delivery_tick": int(battle["combat_tick"]), "seq": 0,
		"request_id": "surrender_0", "actor_id": actor_id, "source": source,
		"kind": "surrender", "payload": {}}


func _pending_world(fixture: Dictionary, battle: Dictionary) -> Dictionary:
	var world: Dictionary = fixture["world"].duplicate(true)
	var request: Dictionary = fixture["request"]
	var snapshot: Dictionary = request["setup_snapshot"].duplicate(true)
	var captured := SnapshotCodec.capture_checkpoint(battle)
	if not bool(captured.get("ok", false)):
		return {}
	world[WorldState.NEXT_ATTEMPT_SEQ_KEY] = 2
	world[WorldState.ACTIVE_BATTLE_KEY] = {
		"schema_version": WorldState.RT_ACTIVE_BATTLE_SCHEMA_VERSION,
		"battle_id": BATTLE_ID, "attempt_seq": 1, "seed": SEED,
		"context_kind": WorldState.RT_SPARRING_CONTEXT_KIND,
		"encounter_id": WorldState.RT_SPARRING_ENCOUNTER_ID,
		"participant_map": request["participant_map"].duplicate(true),
		"player_actor_id": "world_player",
		"world_revision_hash": WorldState.rt_battle_world_revision_hash(world),
		"mapping_version": int(request["mapping_version"]),
		"setup_hash": StateHash.of(snapshot),
		"ruleset_id": String(request["ruleset_id"]),
		"ruleset_version": int(request["ruleset_version"]),
		"content_hash": String(request["content_hash"]),
		"content_directory": String(request["content_directory"]),
		"scenario_id": String(request["scenario_id"]),
		"setup_snapshot": snapshot,
		"checkpoint_payload": SnapshotCodec.encode_checkpoint(captured["checkpoint"]),
		"checkpoint_seq": 1,
		"return_context": request["return_context"].duplicate(true),
		"frozen_cost_policy": WorldState.rt_sparring_frozen_cost_policy(),
	}
	return world
