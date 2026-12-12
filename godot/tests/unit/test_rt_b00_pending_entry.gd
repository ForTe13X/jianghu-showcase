extends GutTest
## B00: a configured pending session must restore its explicit pins, never a demo fallback.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const BATTLE_ID := "rt.battle.b00_pending_entry_test"
const PLAYER_ACTOR_ID := "hero"
const BattleSession = preload("res://labs/combat_rt_lab/presentation/battle_session.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const ReplaySegmentVerifier = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const BATTLE_LAB_SCENE = preload("res://labs/combat_rt_lab/presentation/battle_lab.tscn")
var _checkpoint_writes: Array[String] = []
var _checkpoint_segments: Array[Dictionary] = []
var _checkpoint_results: Array[bool] = []
var _exit_requests := 0


func test_pending_entry_restores_only_the_explicit_checkpoint_and_identity() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var initial_state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71011)
	assert_typeof(initial_state, TYPE_DICTIONARY)
	if typeof(initial_state) != TYPE_DICTIONARY:
		return
	var captured := SnapshotCodec.capture_checkpoint(initial_state)
	assert_true(bool(captured.get("ok", false)), String(captured.get("diagnostic", "")))
	if not bool(captured.get("ok", false)):
		return
	var encoded_checkpoint := SnapshotCodec.encode_checkpoint(captured["checkpoint"])
	var inspected := SnapshotCodec.inspect_checkpoint(encoded_checkpoint)
	assert_true(bool(inspected.get("ok", false)), String(inspected.get("diagnostic", "")))
	assert_eq(inspected.get("state", {}), initial_state,
		"host-side inspection validates codec pins without replacing content-backed restore")
	assert_false(bool(SnapshotCodec.inspect_checkpoint("rtcp1:AA==").get("ok", true)),
		"a prefixed but undecodable payload is not a pending checkpoint")
	var context := _context(content, encoded_checkpoint)
	var result := BattleSession.restore_pending_entry(context, content)
	assert_true(bool(result.get("ok", false)), String(result.get("diagnostic", "")))
	if not bool(result.get("ok", false)):
		return
	assert_eq(result["state"], initial_state,
		"pending entry adopts the pinned checkpoint without building a replacement state")
	assert_eq(String(result["state"].get("scenario_id", "")), SCENARIO_ID)
	assert_eq(String(result["state"].get("battle_id", "")), BATTLE_ID)
	assert_eq(int(result["state"].get("world_seed", -1)), 71011)


func test_pending_session_uses_the_pinned_bundle_checkpoint_and_sink() -> void:
	_checkpoint_writes.clear()
	_checkpoint_segments.clear()
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var initial_state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71013)
	assert_typeof(initial_state, TYPE_DICTIONARY)
	if typeof(initial_state) != TYPE_DICTIONARY:
		return
	var captured := SnapshotCodec.capture_checkpoint(initial_state)
	assert_true(bool(captured.get("ok", false)))
	if not bool(captured.get("ok", false)):
		return
	var context := _context(content, SnapshotCodec.encode_checkpoint(captured["checkpoint"]), 71013)
	var viewport := SubViewport.new()
	viewport.size = Vector2i(1280, 720)
	viewport.disable_3d = true
	add_child(viewport)
	var session: Node = BATTLE_LAB_SCENE.instantiate()
	session.set_process(false)
	session.set_physics_process(false)
	session.call("configure_pending_entry", context, Callable(self, "_accept_checkpoint"))
	viewport.add_child(session)
	await get_tree().process_frame

	var live_state: Dictionary = session.get("state")
	var loaded_bundle: Dictionary = session.get("_content_bundle")
	assert_eq(String(live_state.get("scenario_id", "")), SCENARIO_ID)
	assert_eq(String(live_state.get("battle_id", "")), BATTLE_ID)
	assert_eq(int(live_state.get("world_seed", -1)), 71013)
	assert_eq(String(loaded_bundle.get("content_hash", "")), String(context["content_hash"]))
	assert_eq(session.get("_hero_id"), PLAYER_ACTOR_ID)
	assert_false(_checkpoint_writes.is_empty(),
		"pending entry checkpoints its accepted opening policy through the injected sink")
	assert_eq(_checkpoint_segments.size(), 1,
		"the opening checkpoint and its replay segment reach the sink together")
	if _checkpoint_segments.size() == 1:
		var submitted: Dictionary = _checkpoint_segments[0]
		assert_eq(String(submitted["initial_state_hash"]), StateHash.of(initial_state))
		assert_eq(String(submitted["final_state_hash"]), StateHash.of(live_state))
		var checked := ReplaySegmentVerifier.verify(context["checkpoint"],
			loaded_bundle, submitted)
		assert_true(bool(checked.get("ok", false)), String(checked.get("diagnostic", "")))
		if bool(checked.get("ok", false)):
			assert_eq(checked["state"], live_state)
	var saved_checkpoint := SnapshotCodec.decode_checkpoint(_checkpoint_writes.back(), loaded_bundle)
	assert_true(bool(saved_checkpoint.get("ok", false)),
		String(saved_checkpoint.get("diagnostic", "checkpoint sink received invalid data")))
	if bool(saved_checkpoint.get("ok", false)):
		assert_eq(saved_checkpoint["state"], live_state,
			"the injected sink receives the session's current canonical state")
	var status_label: Label = session.get("status_label")
	assert_false(status_label.text.contains("PENDING ENTRY INVALID"))

	viewport.queue_free()
	await get_tree().process_frame


func test_pending_session_replays_each_checkpoint_segment_and_refuses_local_state_forgery() -> void:
	_checkpoint_writes.clear()
	_checkpoint_segments.clear()
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var initial_state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71019)
	assert_typeof(initial_state, TYPE_DICTIONARY)
	if typeof(initial_state) != TYPE_DICTIONARY:
		return
	var captured := SnapshotCodec.capture_checkpoint(initial_state)
	assert_true(bool(captured.get("ok", false)))
	if not bool(captured.get("ok", false)):
		return
	var context := _context(content, SnapshotCodec.encode_checkpoint(captured["checkpoint"]), 71019)
	var viewport := SubViewport.new()
	viewport.size = Vector2i(1280, 720)
	viewport.disable_3d = true
	add_child(viewport)
	var session: Node = BATTLE_LAB_SCENE.instantiate()
	session.process_mode = Node.PROCESS_MODE_DISABLED
	session.set_process(false)
	session.set_physics_process(false)
	session.call("configure_pending_entry", context, Callable(self, "_accept_checkpoint"))
	viewport.add_child(session)
	await get_tree().process_frame
	assert_eq(_checkpoint_writes.size(), 1, "opening policy is saved before interaction")
	var opening_segment: Dictionary = session.get("_checkpoint_segment_transcript")
	assert_true((opening_segment.get("steps", []) as Array).is_empty(),
		"a successful opening save starts a fresh replay segment")

	var before_draft: Dictionary = session.get("state")
	var hero_deck: Dictionary = before_draft["actors"][PLAYER_ACTOR_ID]["deck_state"]
	var first_offer: Array = (hero_deck["candidates"] as Array).slice(0, 1)
	session.call("_on_draft_confirmation", first_offer)
	assert_eq(_checkpoint_writes.size(), 2,
		"a real draft reducer step is verified and saved through the sink")
	assert_eq(_checkpoint_segments.size(), 2)
	if _checkpoint_segments.size() == 2:
		var submitted: Dictionary = _checkpoint_segments[1]
		assert_eq(String(submitted["initial_state_hash"]), StateHash.of(before_draft),
			"the new segment begins at the preceding successful checkpoint")
		assert_eq((submitted["steps"] as Array).size(), 1,
			"the submitted segment includes the draft reducer step")
		assert_eq(String(submitted["final_state_hash"]), StateHash.of(session.get("state")))
		var checked := ReplaySegmentVerifier.verify(_checkpoint_writes[0],
			session.get("_content_bundle"), submitted)
		assert_true(bool(checked.get("ok", false)), String(checked.get("diagnostic", "")))
	var saved := SnapshotCodec.decode_checkpoint(_checkpoint_writes.back(),
		session.get("_content_bundle"))
	assert_true(bool(saved.get("ok", false)), String(saved.get("diagnostic", "")))
	if bool(saved.get("ok", false)):
		assert_eq(saved["state"], session.get("state"))
	var full_transcript: Dictionary = session.get("replay_transcript")
	assert_gt((full_transcript.get("steps", []) as Array).size(), 0,
		"the ordinary replay transcript still records the full restored session")
	var saved_segment: Dictionary = session.get("_checkpoint_segment_transcript")
	assert_true((saved_segment.get("steps", []) as Array).is_empty(),
		"the checkpoint segment resets only after a successful sink write")

	var forged: Dictionary = (session.get("state") as Dictionary).duplicate(true)
	forged["actors"][PLAYER_ACTOR_ID]["stats"]["hp"] = int(
		forged["actors"][PLAYER_ACTOR_ID]["stats"]["hp"]) - 1
	session.set("state", forged)
	var self_hashed := SnapshotCodec.inspect_checkpoint(session.call("export_checkpoint"))
	assert_true(bool(self_hashed.get("ok", false)),
		"the forged state has a valid self-hash and content pins")
	assert_false(bool(session.call("_request_checkpoint")),
		"the verifier refuses state that no reducer step produced")
	assert_eq(_checkpoint_writes.size(), 2, "a rejected segment never reaches the save sink")
	assert_true(bool(session.get("paused")))
	assert_true(bool(session.get("_checkpoint_failed")))
	assert_true((session.get("status_label") as Label).text.contains("REPLAY INVALID"))

	viewport.queue_free()
	await get_tree().process_frame


func test_pending_session_rejects_explicit_restore_of_a_self_hashed_forgery() -> void:
	_checkpoint_writes.clear()
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var initial_state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71020)
	assert_typeof(initial_state, TYPE_DICTIONARY)
	if typeof(initial_state) != TYPE_DICTIONARY:
		return
	var captured := SnapshotCodec.capture_checkpoint(initial_state)
	assert_true(bool(captured.get("ok", false)))
	if not bool(captured.get("ok", false)):
		return
	var context := _context(content, SnapshotCodec.encode_checkpoint(captured["checkpoint"]), 71020)
	var viewport := SubViewport.new()
	viewport.size = Vector2i(1280, 720)
	viewport.disable_3d = true
	add_child(viewport)
	var session: Node = BATTLE_LAB_SCENE.instantiate()
	session.process_mode = Node.PROCESS_MODE_DISABLED
	session.set_process(false)
	session.set_physics_process(false)
	session.call("configure_pending_entry", context, Callable(self, "_accept_checkpoint"))
	viewport.add_child(session)
	await get_tree().process_frame
	assert_eq(_checkpoint_writes.size(), 1)
	session.call("_toggle_pause")
	assert_true(bool(session.get("paused")))
	var trusted: Dictionary = (session.get("state") as Dictionary).duplicate(true)
	var segment_before: Dictionary = (session.get("_checkpoint_segment_transcript") as Dictionary).duplicate(true)
	var writes_before := _checkpoint_writes.size()
	var forged := trusted.duplicate(true)
	forged["actors"][PLAYER_ACTOR_ID]["stats"]["hp"] = int(
		forged["actors"][PLAYER_ACTOR_ID]["stats"]["hp"]) - 1
	var forged_capture := SnapshotCodec.capture_checkpoint(forged)
	assert_true(bool(forged_capture.get("ok", false)))
	if bool(forged_capture.get("ok", false)):
		var forged_payload := SnapshotCodec.encode_checkpoint(forged_capture["checkpoint"])
		assert_true(bool(SnapshotCodec.decode_checkpoint(forged_payload, content).get("ok", false)),
			"the forged checkpoint is content-valid and self-hashed")
		var restored: Dictionary = session.call("restore_checkpoint", forged_payload)
		assert_false(bool(restored.get("ok", true)))
		assert_true(String(restored.get("diagnostic", "")).contains("host entry context"))
		assert_eq(session.get("state"), trusted)
		assert_eq(session.get("_checkpoint_segment_transcript"), segment_before)
		assert_eq(_checkpoint_writes.size(), writes_before,
			"explicit restore cannot write or replace a pending checkpoint")
	viewport.queue_free()
	await get_tree().process_frame


func test_pending_session_pauses_on_checkpoint_failure_and_resumes_after_retry() -> void:
	_checkpoint_writes.clear()
	_checkpoint_segments.clear()
	_checkpoint_results = [false, true]
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var initial_state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71015)
	assert_typeof(initial_state, TYPE_DICTIONARY)
	if typeof(initial_state) != TYPE_DICTIONARY:
		return
	var captured := SnapshotCodec.capture_checkpoint(initial_state)
	assert_true(bool(captured.get("ok", false)))
	if not bool(captured.get("ok", false)):
		return
	var context := _context(content, SnapshotCodec.encode_checkpoint(captured["checkpoint"]), 71015)
	var viewport := SubViewport.new()
	viewport.size = Vector2i(1280, 720)
	viewport.disable_3d = true
	add_child(viewport)
	var session: Node = BATTLE_LAB_SCENE.instantiate()
	session.set_process(false)
	session.set_physics_process(false)
	session.call("configure_pending_entry", context,
		Callable(self, "_mutating_sequenced_checkpoint_sink"))
	viewport.add_child(session)
	await get_tree().process_frame

	var state_at_failure: Dictionary = session.get("state")
	var loaded_bundle: Dictionary = session.get("_content_bundle")
	assert_true(bool(session.get("_checkpoint_failed")))
	assert_true(bool(session.get("paused")), "a failed checkpoint keeps the session paused")
	assert_eq(_checkpoint_writes.size(), 1)
	assert_eq(_checkpoint_segments.size(), 1)
	if _checkpoint_segments.size() == 1:
		assert_eq(session.get("_checkpoint_segment_transcript"), _checkpoint_segments[0],
			"sink mutation of its copy cannot alter the unsaved session segment")
	assert_eq(int(state_at_failure.get("combat_tick", -1)), 0,
		"checkpoint failure does not advance the restored battle")
	var failed_write := SnapshotCodec.decode_checkpoint(_checkpoint_writes[0], loaded_bundle)
	assert_true(bool(failed_write.get("ok", false)),
		"the failed sink attempt still receives a valid current checkpoint")
	if bool(failed_write.get("ok", false)):
		assert_eq(failed_write["state"], state_at_failure)

	session.call("_toggle_pause")
	var state_after_retry: Dictionary = session.get("state")
	assert_false(bool(session.get("_checkpoint_failed")))
	assert_false(bool(session.get("paused")), "a successful retry clears the checkpoint pause")
	assert_eq(_checkpoint_writes.size(), 2)
	assert_eq(_checkpoint_writes[1], _checkpoint_writes[0],
		"a failed write retries the identical serialized checkpoint")
	assert_eq(_checkpoint_segments.size(), 2)
	if _checkpoint_segments.size() == 2:
		assert_eq(_checkpoint_segments[1], _checkpoint_segments[0],
			"the failed sink retries the identical host-anchored replay segment")
	assert_eq(state_after_retry, state_at_failure,
		"retry persists the same canonical state before resuming simulation")
	var retried_write := SnapshotCodec.decode_checkpoint(_checkpoint_writes[1], loaded_bundle)
	assert_true(bool(retried_write.get("ok", false)))
	if bool(retried_write.get("ok", false)):
		assert_eq(retried_write["state"], state_after_retry)

	viewport.queue_free()
	await get_tree().process_frame


func test_pending_exit_retry_clears_failed_checkpoint_status() -> void:
	_checkpoint_writes.clear()
	_checkpoint_results = [false, true]
	_exit_requests = 0
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var initial_state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71021)
	assert_typeof(initial_state, TYPE_DICTIONARY)
	if typeof(initial_state) != TYPE_DICTIONARY:
		return
	var captured := SnapshotCodec.capture_checkpoint(initial_state)
	assert_true(bool(captured.get("ok", false)))
	if not bool(captured.get("ok", false)):
		return
	var context := _context(content, SnapshotCodec.encode_checkpoint(captured["checkpoint"]), 71021)
	var viewport := SubViewport.new()
	viewport.size = Vector2i(1280, 720)
	viewport.disable_3d = true
	add_child(viewport)
	var session: Node = BATTLE_LAB_SCENE.instantiate()
	session.process_mode = Node.PROCESS_MODE_DISABLED
	session.set_process(false)
	session.set_physics_process(false)
	session.call("configure_pending_entry", context, Callable(self, "_sequenced_checkpoint_sink"))
	session.connect("exit_requested", Callable(self, "_count_exit_request"))
	viewport.add_child(session)
	await get_tree().process_frame
	assert_true(bool(session.get("_checkpoint_failed")))
	assert_true(bool(session.get("paused")))
	assert_eq(_checkpoint_writes.size(), 1)
	session.call("_request_exit")
	assert_eq(_exit_requests, 1)
	assert_eq(_checkpoint_writes.size(), 2)
	assert_false(bool(session.get("_checkpoint_failed")))
	assert_false(bool(session.get("paused")))
	assert_false((session.get("status_label") as Label).text.is_empty(),
		"a successful direct retry cannot leave an empty failure label")
	viewport.queue_free()
	await get_tree().process_frame


func test_manual_pause_checkpoint_failure_recovers_on_resume_without_extra_write() -> void:
	_checkpoint_writes.clear()
	_checkpoint_results = [true, false, true]
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var initial_state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71016)
	assert_typeof(initial_state, TYPE_DICTIONARY)
	if typeof(initial_state) != TYPE_DICTIONARY:
		return
	var captured := SnapshotCodec.capture_checkpoint(initial_state)
	assert_true(bool(captured.get("ok", false)))
	if not bool(captured.get("ok", false)):
		return
	var context := _context(content, SnapshotCodec.encode_checkpoint(captured["checkpoint"]), 71016)
	var viewport := SubViewport.new()
	viewport.size = Vector2i(1280, 720)
	viewport.disable_3d = true
	add_child(viewport)
	var session: Node = BATTLE_LAB_SCENE.instantiate()
	session.set_process(false)
	session.set_physics_process(false)
	session.call("configure_pending_entry", context, Callable(self, "_sequenced_checkpoint_sink"))
	viewport.add_child(session)
	await get_tree().process_frame
	var state_before_pause: Dictionary = session.get("state")
	assert_false(bool(session.get("_checkpoint_failed")))
	assert_false(bool(session.get("paused")))
	assert_eq(_checkpoint_writes.size(), 1, "entry's initial state is checkpointed before interaction")

	session.call("_toggle_pause")
	assert_true(bool(session.get("paused")))
	assert_true(bool(session.get("_checkpoint_failed")), "the failed pause write keeps the battle paused")
	assert_eq(_checkpoint_writes.size(), 2)
	var state_at_failure: Dictionary = session.get("state")
	assert_eq(state_at_failure, state_before_pause,
		"a failed pause checkpoint does not advance or rewrite canonical battle state")

	session.call("_toggle_pause")
	var state_after_retry: Dictionary = session.get("state")
	assert_false(bool(session.get("_checkpoint_failed")))
	assert_false(bool(session.get("paused")), "a successful retry resumes the existing battle")
	assert_eq(_checkpoint_writes.size(), 3,
		"successful recovery does not immediately issue a second checkpoint write")
	assert_eq(state_after_retry, state_at_failure)
	var retried_write := SnapshotCodec.decode_checkpoint(_checkpoint_writes[2],
		session.get("_content_bundle"))
	assert_true(bool(retried_write.get("ok", false)))
	if bool(retried_write.get("ok", false)):
		assert_eq(retried_write["state"], state_after_retry)

	viewport.queue_free()
	await get_tree().process_frame


func test_terminal_session_drains_projectiles_before_final_checkpoint_and_exit() -> void:
	_checkpoint_writes.clear()
	_checkpoint_segments.clear()
	_checkpoint_results = [false, true, true]
	_exit_requests = 0
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var initial_state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71017)
	assert_typeof(initial_state, TYPE_DICTIONARY)
	if typeof(initial_state) != TYPE_DICTIONARY:
		return
	var terminal_state: Dictionary = initial_state
	terminal_state["combat_tick"] = 6
	terminal_state["phase"] = "action"
	terminal_state["draft_pending_actors"] = []
	terminal_state["terminal_result"] = "player_win"
	# A released enemy bolt is one cell from the hero when the first result is set.
	# Its tick-7 impact must still change canonical HP before the final save.
	terminal_state["projectiles"] = [
		"late_archer_bolt|archer|enemy|2|3|-1|0|7|1|1000|1|0|0",
	]
	var captured := SnapshotCodec.capture_checkpoint(terminal_state)
	assert_true(bool(captured.get("ok", false)), String(captured.get("diagnostic", "")))
	if not bool(captured.get("ok", false)):
		return
	var context := _context(content, SnapshotCodec.encode_checkpoint(captured["checkpoint"]), 71017)
	var viewport := SubViewport.new()
	viewport.size = Vector2i(1280, 720)
	viewport.disable_3d = true
	add_child(viewport)
	var session: Node = BATTLE_LAB_SCENE.instantiate()
	session.process_mode = Node.PROCESS_MODE_DISABLED
	session.set_process(false)
	session.set_physics_process(false)
	session.call("configure_pending_entry", context, Callable(self, "_sequenced_checkpoint_sink"))
	session.connect("exit_requested", Callable(self, "_count_exit_request"))
	viewport.add_child(session)
	await get_tree().process_frame

	assert_eq(session.get("state"), terminal_state)
	assert_true(_checkpoint_writes.is_empty(),
		"restoring a terminal state with released projectiles does not save it as final")
	session.call("_on_party_order_requested", "companion", {"kind": "focus", "target_id": "blade"})
	session.call("_submit_card_command", "play_prepared", "ignored_instance")
	session.call("_request_exit")
	assert_eq(session.get("state"), terminal_state,
		"post-terminal UI requests cannot spend a projectile tick")
	assert_eq(_exit_requests, 0)
	assert_true(_checkpoint_writes.is_empty())

	session.call("_physics_process", 1.0 / 60.0)
	var first_drain: Dictionary = session.get("state")
	assert_eq(int(first_drain["combat_tick"]), 7)
	assert_eq((first_drain["projectiles"] as Array).size(), 1)
	assert_true(_checkpoint_writes.is_empty(), "a mid-flight terminal tick is not a final save")
	session.call("_physics_process", 1.0 / 60.0)
	var drained: Dictionary = session.get("state")
	assert_eq(String(drained["terminal_result"]), "player_win",
		"a late hit does not replace the first terminal result")
	assert_eq(int(drained["combat_tick"]), 8)
	assert_true((drained["projectiles"] as Array).is_empty())
	assert_true(bool(drained["actors"]["hero"]["is_downed"]))
	assert_eq(_checkpoint_writes.size(), 1,
		"the terminal transition writes one drained checkpoint")
	assert_eq(_checkpoint_segments.size(), 1)
	if _checkpoint_segments.size() == 1:
		assert_eq((_checkpoint_segments[0]["steps"] as Array).size(), 2,
			"the terminal sink receives both projectile-drain reducer steps")
	assert_true(bool(session.get("_checkpoint_failed")))
	assert_true(bool(session.get("paused")), "a failed final write freezes the drained state")
	var saved := SnapshotCodec.decode_checkpoint(_checkpoint_writes[0], session.get("_content_bundle"))
	assert_true(bool(saved.get("ok", false)), String(saved.get("diagnostic", "")))
	if bool(saved.get("ok", false)):
		assert_eq(saved["state"], drained)
	var transcript: Dictionary = session.get("replay_transcript")
	var steps: Array = transcript.get("steps", [])
	assert_eq(steps.size(), 2)
	for step in steps:
		assert_true((step["commands"] as Array).is_empty(),
			"terminal-only reducer steps receive no gameplay commands")
	session.call("_physics_process", 1.0 / 60.0)
	assert_eq(session.get("state"), drained)
	assert_eq(_checkpoint_writes.size(), 1, "a drained terminal does not save every frame")
	session.call("_toggle_pause")
	assert_false(bool(session.get("_checkpoint_failed")))
	assert_false(bool(session.get("paused")))
	assert_eq(session.get("state"), drained,
		"RESUME retries the same final state without advancing a projectile tick")
	assert_eq(_checkpoint_writes.size(), 2)
	assert_eq(_checkpoint_writes[1], _checkpoint_writes[0])
	assert_eq(_checkpoint_segments.size(), 2)
	if _checkpoint_segments.size() == 2:
		assert_eq(_checkpoint_segments[1], _checkpoint_segments[0],
			"failed terminal publication retries the same drained segment")
	session.call("_physics_process", 1.0 / 60.0)
	assert_eq(_checkpoint_writes.size(), 2, "retry does not schedule a second final write")
	session.call("_request_exit")
	assert_eq(_exit_requests, 1)
	assert_eq(_checkpoint_writes.size(), 3)
	var exit_saved := SnapshotCodec.decode_checkpoint(_checkpoint_writes.back(),
		session.get("_content_bundle"))
	assert_true(bool(exit_saved.get("ok", false)))
	if bool(exit_saved.get("ok", false)):
		assert_eq(exit_saved["state"], drained)

	viewport.queue_free()
	await get_tree().process_frame


func test_pending_entry_restores_current_producer_style_projectile_record() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var initial_state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71019)
	assert_typeof(initial_state, TYPE_DICTIONARY)
	if typeof(initial_state) != TYPE_DICTIONARY:
		return
	var terminal_state: Dictionary = initial_state
	terminal_state["combat_tick"] = 6
	terminal_state["phase"] = "action"
	terminal_state["draft_pending_actors"] = []
	terminal_state["terminal_result"] = "player_win"
	terminal_state["projectiles"] = [
		"late_archer_bolt|archer|enemy|2|3|-1|0|7|1|1000|1|0|0|none|0|10000|physical",
	]
	var captured := SnapshotCodec.capture_checkpoint(terminal_state)
	assert_true(bool(captured.get("ok", false)), String(captured.get("diagnostic", "")))
	if not bool(captured.get("ok", false)):
		return
	var context := _context(content, SnapshotCodec.encode_checkpoint(captured["checkpoint"]),
		71019)
	var restored := BattleSession.restore_pending_entry(context, content)
	assert_true(bool(restored.get("ok", false)), String(restored.get("diagnostic", "")))
	if bool(restored.get("ok", false)):
		assert_eq(restored["state"], terminal_state,
			"the current 17-field producer record remains loadable")


func test_pending_entry_rejects_missing_context_before_loading_default_fixture() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(1280, 720)
	viewport.disable_3d = true
	add_child(viewport)
	var session: Node = BATTLE_LAB_SCENE.instantiate()
	session.set_process(false)
	session.set_physics_process(false)
	session.call("configure_pending_entry", {}, Callable())
	viewport.add_child(session)
	await get_tree().process_frame

	var status_label: Label = session.get("status_label")
	assert_true(status_label.text.contains("PENDING ENTRY INVALID"))
	var session_state: Dictionary = session.get("state")
	var loaded_bundle: Dictionary = session.get("_content_bundle")
	assert_true(session_state.is_empty())
	assert_true(loaded_bundle.is_empty(),
		"an invalid pending request returns before loading the exported contract-smoke fixture")

	viewport.queue_free()
	await get_tree().process_frame
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var initial_state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71014)
	assert_typeof(initial_state, TYPE_DICTIONARY)
	if typeof(initial_state) != TYPE_DICTIONARY:
		return
	var captured := SnapshotCodec.capture_checkpoint(initial_state)
	assert_true(bool(captured.get("ok", false)))
	if not bool(captured.get("ok", false)):
		return
	var context := _context(content, SnapshotCodec.encode_checkpoint(captured["checkpoint"]), 71014)
	var sink_viewport := SubViewport.new()
	sink_viewport.size = Vector2i(1280, 720)
	sink_viewport.disable_3d = true
	add_child(sink_viewport)
	var sink_session: Node = BATTLE_LAB_SCENE.instantiate()
	sink_session.set_process(false)
	sink_session.set_physics_process(false)
	sink_session.call("configure_pending_entry", context, Callable())
	sink_viewport.add_child(sink_session)
	await get_tree().process_frame
	var sink_status: Label = sink_session.get("status_label")
	var sink_bundle: Dictionary = sink_session.get("_content_bundle")
	assert_true(sink_status.text.contains("PENDING ENTRY INVALID"))
	assert_true(sink_bundle.is_empty(), "a missing sink fails before loading or mounting a battle")
	sink_viewport.queue_free()
	await get_tree().process_frame


func test_pending_entry_rejects_malformed_projectile_ledger() -> void:
	_checkpoint_writes.clear()
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var initial_state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71018)
	assert_typeof(initial_state, TYPE_DICTIONARY)
	if typeof(initial_state) != TYPE_DICTIONARY:
		return
	for malformed_kind: String in ["missing", "non_array", "bad_record", "bad_channel"]:
		var malformed: Dictionary = (initial_state as Dictionary).duplicate(true)
		malformed["terminal_result"] = "player_win"
		match malformed_kind:
			"missing":
				malformed.erase("projectiles")
			"non_array":
				malformed["projectiles"] = "not_an_array"
			"bad_record":
				malformed["projectiles"] = ["bad"]
			"bad_channel":
				malformed["projectiles"] = [
					"bad_channel|archer|enemy|2|3|-1|0|7|1|1000|1|0|0|none|0|10000|unsupported",
				]
		var captured := SnapshotCodec.capture_checkpoint(malformed)
		assert_true(bool(captured.get("ok", false)),
			"the current codec permits this malformed checkpoint: %s" % malformed_kind)
		if not bool(captured.get("ok", false)):
			continue
		var context := _context(content, SnapshotCodec.encode_checkpoint(captured["checkpoint"]),
			71018)
		var restored := BattleSession.restore_pending_entry(context, content)
		assert_false(bool(restored.get("ok", true)), malformed_kind)
		assert_true(String(restored.get("diagnostic", "")).contains("projectile ledger"),
			malformed_kind)
		assert_true((restored.get("state", {}) as Dictionary).is_empty(), malformed_kind)

		var viewport := SubViewport.new()
		viewport.size = Vector2i(1280, 720)
		viewport.disable_3d = true
		add_child(viewport)
		var session: Node = BATTLE_LAB_SCENE.instantiate()
		session.process_mode = Node.PROCESS_MODE_DISABLED
		session.set_process(false)
		session.set_physics_process(false)
		session.call("configure_pending_entry", context, Callable(self, "_accept_checkpoint"))
		viewport.add_child(session)
		await get_tree().process_frame
		assert_true((session.get("state") as Dictionary).is_empty(), malformed_kind)
		assert_true((session.get("status_label") as Label).text.contains("PENDING ENTRY INVALID"),
			malformed_kind)
		assert_false(bool(session.call("_is_terminal_drained", malformed)),
			"malformed projectile data can never mean the terminal state is drained")
		session.set("paused", true)
		var explicit_restore: Dictionary = session.call("restore_checkpoint", context["checkpoint"])
		assert_false(bool(explicit_restore.get("ok", true)), malformed_kind)
		assert_true(String(explicit_restore.get("diagnostic", "")).contains("host entry context"),
			malformed_kind)
		assert_true(_checkpoint_writes.is_empty(), malformed_kind)
		viewport.queue_free()
		await get_tree().process_frame


func test_pending_entry_rejects_fixture_experiment_hash_and_actor_mismatches() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var initial_state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71012)
	assert_typeof(initial_state, TYPE_DICTIONARY)
	if typeof(initial_state) != TYPE_DICTIONARY:
		return
	var captured := SnapshotCodec.capture_checkpoint(initial_state)
	assert_true(bool(captured.get("ok", false)))
	if not bool(captured.get("ok", false)):
		return
	var encoded := SnapshotCodec.encode_checkpoint(captured["checkpoint"])
	var context := _context(content, encoded, 71012)
	var fixture_context := context.duplicate(true)
	fixture_context["content_directory"] = "res://labs/combat_rt_lab/data/fixtures/contract_smoke"
	assert_false(bool(BattleSession.validate_pending_entry_context(fixture_context).get("ok", false)))
	var experiment_context := context.duplicate(true)
	experiment_context["content_directory"] = "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1"
	assert_false(bool(BattleSession.validate_pending_entry_context(experiment_context).get("ok", false)))
	var hash_context := context.duplicate(true)
	hash_context["content_hash"] = "0".repeat(64)
	assert_false(bool(BattleSession.restore_pending_entry(hash_context, content).get("ok", false)))
	var actor_context := context.duplicate(true)
	actor_context["player_actor_id"] = "blade"
	assert_false(bool(BattleSession.restore_pending_entry(actor_context, content).get("ok", false)))
	var checkpoint_context := context.duplicate(true)
	checkpoint_context["checkpoint"] = ""
	assert_false(bool(BattleSession.validate_pending_entry_context(checkpoint_context).get("ok", false)))


func _context(content: Dictionary, encoded_checkpoint: String, world_seed: int = 71011) -> Dictionary:
	return {
		"schema_version": 1,
		"content_directory": CONTENT_DIRECTORY,
		"content_hash": String(content.get("content_hash", "")),
		"scenario_id": SCENARIO_ID,
		"battle_id": BATTLE_ID,
		"seed": world_seed,
		"checkpoint": encoded_checkpoint,
		"player_actor_id": PLAYER_ACTOR_ID,
		"attempt_id": "attempt.b00.pending_entry_test",
	}


func _accept_checkpoint(serialized_checkpoint: String, replay_segment: Dictionary) -> bool:
	_checkpoint_writes.append(serialized_checkpoint)
	_checkpoint_segments.append(replay_segment.duplicate(true))
	return not serialized_checkpoint.is_empty()


func _sequenced_checkpoint_sink(serialized_checkpoint: String,
		replay_segment: Dictionary) -> bool:
	_checkpoint_writes.append(serialized_checkpoint)
	_checkpoint_segments.append(replay_segment.duplicate(true))
	var accepted := true
	if not _checkpoint_results.is_empty():
		accepted = _checkpoint_results.pop_front()
	return accepted and not serialized_checkpoint.is_empty()


func _mutating_sequenced_checkpoint_sink(serialized_checkpoint: String,
		replay_segment: Dictionary) -> bool:
	var accepted := _sequenced_checkpoint_sink(serialized_checkpoint, replay_segment)
	replay_segment["initial_state_hash"] = "sink_mutated_its_copy"
	(replay_segment["steps"] as Array).clear()
	return accepted


func _count_exit_request() -> void:
	_exit_requests += 1
