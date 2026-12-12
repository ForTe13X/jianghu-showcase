extends GutTest
## AC-23: a fresh pending-session mount preserves policy state but gates held device input.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.c02_initial_auto"
const BATTLE_ID := "rt.battle.b04_restore_device_policy"
const SEED := 71023
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const ReplaySegmentVerifier = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const BattleSession = preload("res://labs/combat_rt_lab/presentation/battle_session.gd")
const BATTLE_SCENE = preload("res://labs/combat_rt_lab/presentation/battle_lab.tscn")

var _captures: Array[Dictionary] = []
var _viewports: Array[SubViewport] = []
var _input_map_before: Dictionary = {}
var _exit_requests := 0


func before_each() -> void:
	# Keep these synthetic action states registered while the first scene exits.
	# A real held key remains in the device when a scene removes its mappings.
	for action_name in BattleSession.ACTIONS:
		var existed := InputMap.has_action(action_name)
		_input_map_before[action_name] = {"existed": existed,
			"events": InputMap.action_get_events(action_name).duplicate(true) if existed else [],
			"deadzone": InputMap.action_get_deadzone(action_name) if existed else 0.5}
		if not existed and action_name in ["rt08_right", "rt08_guard"]:
			InputMap.add_action(action_name)
		if action_name in ["rt08_right", "rt08_guard"]:
			Input.action_release(action_name)


func after_each() -> void:
	Input.action_release("rt08_right")
	Input.action_release("rt08_guard")
	if InputMap.has_action("rt08_up"):
		Input.action_release("rt08_up")
	for viewport in _viewports:
		if is_instance_valid(viewport):
			viewport.queue_free()
	_viewports.clear()
	await get_tree().process_frame
	for action_name in _input_map_before.keys():
		var prior: Dictionary = _input_map_before[action_name]
		if not bool(prior["existed"]):
			if InputMap.has_action(action_name):
				InputMap.erase_action(action_name)
			continue
		if not InputMap.has_action(action_name):
			InputMap.add_action(action_name)
		InputMap.action_erase_events(action_name)
		for event in prior["events"]:
			InputMap.action_add_event(action_name, event)
		InputMap.action_set_deadzone(action_name, float(prior["deadzone"]))
	_input_map_before.clear()
	_captures.clear()
	_exit_requests = 0


func test_exit_with_held_move_and_guard_preserves_queued_policy_on_fresh_mount() -> void:
	var content_value: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content_value, TYPE_DICTIONARY)
	if typeof(content_value) != TYPE_DICTIONARY:
		return
	var content: Dictionary = content_value
	var initial_value: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, SEED)
	assert_typeof(initial_value, TYPE_DICTIONARY)
	if typeof(initial_value) != TYPE_DICTIONARY:
		return
	var initial: Dictionary = initial_value
	var initial_capture: Dictionary = SnapshotCodec.capture_checkpoint(initial)
	assert_true(bool(initial_capture.get("ok", false)), String(initial_capture.get("diagnostic", "")))
	if not bool(initial_capture.get("ok", false)):
		return
	var context := _context(content, SnapshotCodec.encode_checkpoint(initial_capture["checkpoint"]))
	var first_mount: Dictionary = await _mount(context)
	var first: Node = first_mount["session"]
	assert_eq(String((first.get("state") as Dictionary).get("phase", "")), "action")
	assert_eq(_captures.size(), 1, "the opening automatic draft is published by the real sink")
	if _captures.size() != 1:
		return

	# Drive ordinary session/reducer steps until the authored auto hero has a
	# committed future policy action. No pending field is synthesized by the test.
	for _index in range(30):
		var actor: Dictionary = (first.get("state") as Dictionary)["actors"]["hero"]
		if not String(actor.get("policy_pending_kind", "")).is_empty():
			break
		first.call("_advance_tick")
	var live_state: Dictionary = first.get("state")
	var pending_hero: Dictionary = live_state["actors"]["hero"]
	var pending_kind := String(pending_hero.get("policy_pending_kind", ""))
	var pending_delivery := int(pending_hero.get("policy_pending_delivery_tick", -1))
	assert_eq(String(live_state.get("phase", "")), "action")
	assert_false(pending_kind.is_empty(), "a real automatic policy action is queued before Exit")
	assert_gt(pending_delivery, int(live_state["combat_tick"]))
	if pending_kind.is_empty() or pending_delivery <= int(live_state["combat_tick"]):
		return

	Input.action_press("rt08_right")
	Input.action_press("rt08_guard")
	assert_true(Input.is_action_pressed("rt08_right"))
	assert_true(Input.is_action_pressed("rt08_guard"))
	var before_exit_hash := StateHash.of(live_state)
	var writes_before_exit := _captures.size()
	first.call("_request_exit")
	assert_eq(_exit_requests, 1, "Exit follows the accepted checkpoint sink write")
	assert_eq(_captures.size(), writes_before_exit + 1,
		"holding input at Exit publishes the current canonical phase and pending policy")
	if _captures.size() != writes_before_exit + 1:
		return
	var saved_capture: Dictionary = _captures.back()
	var saved_encoded := String(saved_capture["checkpoint"])
	var decoded: Dictionary = SnapshotCodec.decode_checkpoint(saved_encoded, content)
	assert_true(bool(decoded.get("ok", false)), String(decoded.get("diagnostic", "")))
	if not bool(decoded.get("ok", false)):
		return
	var saved: Dictionary = decoded["state"]
	assert_eq(StateHash.of(saved), before_exit_hash)
	assert_eq(saved, first.get("state"), "Exit does not advance a held device command")
	assert_eq(String(saved["phase"]), "action", "the canonical phase survives the save")
	assert_eq(String(saved["actors"]["hero"]["policy_pending_kind"]), pending_kind)
	assert_eq(int(saved["actors"]["hero"]["policy_pending_delivery_tick"]), pending_delivery)
	var preceding_checkpoint := String(_captures[writes_before_exit - 1]["checkpoint"])
	var segment_check: Dictionary = ReplaySegmentVerifier.verify(preceding_checkpoint, content,
		saved_capture["segment"])
	assert_true(bool(segment_check.get("ok", false)), String(segment_check.get("diagnostic", "")))
	assert_eq(String(segment_check.get("final_state_hash", "")), before_exit_hash)

	# The uninterrupted reducer is the oracle for the saved pending policy.
	var expected_state: Dictionary = saved.duplicate(true)
	var expected_begin: Dictionary = SnapshotCodec.begin(expected_state)
	assert_true(bool(expected_begin.get("ok", false)))
	if not bool(expected_begin.get("ok", false)):
		return
	var expected_transcript: Dictionary = expected_begin["transcript"]
	var steps_to_delivery := pending_delivery - int(saved["combat_tick"]) + 2
	var early_hero_policy_commands := 0
	var due_hero_policy_commands := 0
	var exact_pending_commands := 0
	for _index in range(steps_to_delivery):
		var result: Dictionary = BattleStep.step(expected_state, [])
		assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
		if not bool(result.get("ok", false)):
			return
		for policy_command_value in result.get("policy_trace", {}).get("policy_commands", []):
			var policy_command: Dictionary = policy_command_value
			if String(policy_command.get("actor_id", "")) != "hero":
				continue
			var command_delivery := int(policy_command.get("delivery_tick", -1))
			if command_delivery < pending_delivery:
				early_hero_policy_commands += 1
			elif command_delivery == pending_delivery:
				due_hero_policy_commands += 1
				if String(policy_command.get("kind", "")) == pending_kind:
					exact_pending_commands += 1
		var appended: Dictionary = SnapshotCodec.append_step(expected_transcript,
			expected_state, [], result)
		assert_true(bool(appended.get("ok", false)), String(appended.get("diagnostic", "")))
		if not bool(appended.get("ok", false)):
			return
		expected_transcript = appended["transcript"]
		expected_state = result["state"]
	assert_eq(early_hero_policy_commands, 0,
		"the saved policy cannot run before its canonical delivery tick")
	assert_eq(due_hero_policy_commands, 1,
		"exactly one queued hero policy command runs on its saved delivery tick")
	assert_eq(exact_pending_commands, 1,
		"the command due at that tick is the saved pending policy kind")

	# A new scene is mounted from the exact Exit sink payload. This is a
	# same-process remount, not a separate-process cold restart.
	var old_viewport: SubViewport = first_mount["viewport"]
	old_viewport.queue_free()
	await get_tree().process_frame
	assert_true(Input.is_action_pressed("rt08_right"),
		"the synthetic movement hold remains live across the scene remount")
	assert_true(Input.is_action_pressed("rt08_guard"),
		"the continuous Guard hold remains live across the scene remount")
	var resumed_context := _context(content, saved_encoded)
	var second_mount: Dictionary = await _mount(resumed_context)
	var second: Node = second_mount["session"]
	var resumed_state: Dictionary = second.get("state")
	assert_eq(resumed_state, saved, "fresh mount adopts the entire saved canonical state")
	assert_eq(StateHash.of(resumed_state), before_exit_hash)
	assert_eq(String(resumed_state["phase"]), "action")
	assert_eq(String(resumed_state["actors"]["hero"]["policy_pending_kind"]), pending_kind)
	assert_eq(int(resumed_state["actors"]["hero"]["policy_pending_delivery_tick"]),
		pending_delivery)
	var blocked: Dictionary = second.get("_input_blocked_until_release")
	assert_true(blocked.has("rt08_right"), "a held movement press is latched at scene entry")
	assert_true(blocked.has("rt08_guard"), "held Guard is latched at scene entry")
	assert_true((second.call("_read_player_commands") as Array).is_empty(),
		"the original held movement and Guard create no command on restore")
	# A synthetic edge during the same input window must still be gated. The
	# release is not observed by the scene's once-per-physics latch cleanup yet.
	Input.action_release("rt08_right")
	Input.action_press("rt08_right")
	assert_true(Input.is_action_just_pressed("rt08_right"),
		"a movement press edge is live when command intake is checked")
	assert_true((second.call("_read_player_commands") as Array).is_empty(),
		"the latch blocks movement and continuous Guard before the reducer sees either")
	assert_eq(StateHash.of(second.get("state")), before_exit_hash,
		"device gate inspection cannot clear the saved policy or mutate battle state")

	for _index in range(steps_to_delivery):
		second.call("_advance_tick")
	var actual_transcript: Dictionary = second.get("replay_transcript")
	assert_eq(actual_transcript.get("steps", []), expected_transcript.get("steps", []),
		"held device input contributes no command; saved automatic policy replays identically")
	assert_eq(StateHash.of(second.get("state")), StateHash.of(expected_state))
	for step_value in actual_transcript.get("steps", []):
		assert_true((step_value.get("commands", []) as Array).is_empty(),
			"neither held movement nor continuous Guard crosses the restore barrier")

	Input.action_release("rt08_right")
	Input.action_release("rt08_guard")
	await get_tree().process_frame
	second.call("_release_unheld_action_blocks")
	blocked = second.get("_input_blocked_until_release")
	assert_false(blocked.has("rt08_right"))
	assert_false(blocked.has("rt08_guard"))
	Input.action_press("rt08_guard")
	var legal_commands: Array = second.call("_read_player_commands")
	assert_eq(legal_commands.size(), 1, "a new Guard press creates exactly one command")
	if legal_commands.size() == 1:
		assert_eq(String(legal_commands[0]["kind"]), "guard")
	second.call("_advance_tick")
	Input.action_release("rt08_guard")
	var final_steps: Array = (second.get("replay_transcript") as Dictionary)["steps"]
	assert_eq((final_steps.back().get("commands", []) as Array).size(), 1)
	assert_eq(String(final_steps.back()["commands"][0]["kind"]), "guard")
	assert_true(bool((second.get("state") as Dictionary)["actors"]["hero"]["is_guarding"]),
		"the reducer accepts Guard only after release and a new press")

	# The queued automatic move now finishes on its normal reducer schedule.
	# A fresh movement press then starts one legal cardinal move from [2,3].
	for _index in range(20):
		var moving_hero: Dictionary = (second.get("state") as Dictionary)["actors"]["hero"]
		if not bool(moving_hero["is_moving"]):
			break
		second.call("_advance_tick")
	var ready_hero: Dictionary = (second.get("state") as Dictionary)["actors"]["hero"]
	assert_false(bool(ready_hero["is_moving"]))
	assert_eq([int(ready_hero["cell_x"]), int(ready_hero["cell_y"])], [2, 3])
	Input.action_press("rt08_up")
	var move_commands: Array = second.call("_read_player_commands")
	assert_eq(move_commands.size(), 1)
	if move_commands.size() == 1:
		assert_eq(String(move_commands[0]["kind"]), "move")
		assert_eq(move_commands[0]["payload"]["cell"], [2, 2])
	second.call("_advance_tick")
	Input.action_release("rt08_up")
	var move_step: Dictionary = (second.get("replay_transcript") as Dictionary)["steps"].back()
	assert_eq((move_step["commands"] as Array).size(), 1,
		"the released device can issue one new movement command")
	assert_eq(String(move_step["commands"][0]["kind"]), "move")
	var moved_hero: Dictionary = (second.get("state") as Dictionary)["actors"]["hero"]
	assert_true(bool(moved_hero["is_moving"]), "the reducer accepts the new movement intent")
	assert_eq([int(moved_hero["move_to_x"]), int(moved_hero["move_to_y"])], [2, 2])


func _context(content: Dictionary, encoded_checkpoint: String) -> Dictionary:
	return {"schema_version": 1, "content_directory": CONTENT_DIRECTORY,
		"content_hash": String(content["content_hash"]), "scenario_id": SCENARIO_ID,
		"battle_id": BATTLE_ID, "seed": SEED, "checkpoint": encoded_checkpoint,
		"player_actor_id": "hero", "attempt_id": "attempt.b04.restore_device_policy"}


func _mount(context: Dictionary) -> Dictionary:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(1280, 720)
	viewport.disable_3d = true
	_viewports.append(viewport)
	add_child(viewport)
	var session: Node = BATTLE_SCENE.instantiate()
	session.process_mode = Node.PROCESS_MODE_DISABLED
	session.set_process(false)
	session.set_physics_process(false)
	session.call("configure_pending_entry", context, Callable(self, "_accept_checkpoint"))
	session.connect("exit_requested", Callable(self, "_count_exit_request"))
	viewport.add_child(session)
	await get_tree().process_frame
	return {"viewport": viewport, "session": session}


func _accept_checkpoint(serialized_checkpoint: String, replay_segment: Dictionary) -> bool:
	_captures.append({"checkpoint": serialized_checkpoint,
		"segment": replay_segment.duplicate(true)})
	return not serialized_checkpoint.is_empty()


func _count_exit_request() -> void:
	_exit_requests += 1
