extends GutTest
## A transcript must be recomputed from a committed RT checkpoint, not trusted.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt18_causeway_demo_v2"
const SCENARIO_ID := "rt.scenario.rt18_causeway_demo_v2"
const BATTLE_ID := "rt.battle.replay_segment_verifier"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Verifier = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")


func test_recomputes_each_step_and_returns_the_terminal_state() -> void:
	var fixture := _fixture()
	if fixture.is_empty():
		return
	var transcript: Dictionary = fixture["transcript"]
	assert_eq((transcript["steps"] as Array).size(), 2)
	assert_false((transcript["steps"][0]["policy_trace"]["evaluation_deltas"] as Array).is_empty(),
		"the test route must exercise independently recomputed NPC policy")
	var verified := Verifier.verify(fixture["checkpoint"], fixture["content"], transcript)
	assert_true(bool(verified.get("ok", false)), String(verified.get("diagnostic", "")))
	if not bool(verified.get("ok", false)):
		return
	assert_eq(verified["state"], fixture["final_state"])
	assert_eq(verified["final_state_hash"], StateHash.of(fixture["final_state"]))
	assert_eq(String(verified["state"]["terminal_result"]), "timeout")
	assert_eq(String(verified["diagnostic"]), "")
	assert_true((verified["state"] as Dictionary).is_read_only())
	assert_true((verified["state"]["actors"] as Dictionary).is_read_only())
	assert_true((verified["state"]["actors"]["hero"]["deck_state"] as Dictionary).is_read_only())
	assert_true((verified["state"]["occupancy"] as Array).is_read_only())


func test_empty_segment_stays_at_its_committed_base_only() -> void:
	var fixture := _fixture()
	if fixture.is_empty():
		return
	var begun := SnapshotCodec.begin(fixture["base_state"])
	assert_true(bool(begun.get("ok", false)))
	if not bool(begun.get("ok", false)):
		return
	var verified := Verifier.verify(fixture["checkpoint"], fixture["content"], begun["transcript"])
	assert_true(bool(verified.get("ok", false)), String(verified.get("diagnostic", "")))
	assert_eq(verified.get("state", {}), fixture["base_state"])
	assert_eq(String(verified.get("final_state_hash", "")), StateHash.of(fixture["base_state"]))
	var forged: Dictionary = begun["transcript"].duplicate(true)
	forged["final_state_hash"] = StateHash.of(fixture["final_state"])
	_assert_rejected(fixture, forged, "empty segment cannot claim a later state")


func test_rejects_foreign_or_unbound_base_even_when_the_transcript_is_self_consistent() -> void:
	var fixture := _fixture()
	if fixture.is_empty():
		return
	var transcript: Dictionary = fixture["transcript"]
	var wrong_hash := transcript.duplicate(true)
	wrong_hash["initial_state_hash"] = "missing-base-hash"
	_assert_rejected(fixture, wrong_hash, "the initial hash must bind the committed base")
	var missing_hash := transcript.duplicate(true)
	missing_hash.erase("initial_state_hash")
	_assert_rejected(fixture, missing_hash, "the initial hash cannot be omitted")
	var foreign_state: Dictionary = fixture["base_state"].duplicate(true)
	foreign_state["combat_tick_limit"] = 3
	var foreign_capture := SnapshotCodec.capture_checkpoint(foreign_state)
	assert_true(bool(foreign_capture.get("ok", false)))
	if not bool(foreign_capture.get("ok", false)):
		return
	var foreign_checkpoint := SnapshotCodec.encode_checkpoint(foreign_capture["checkpoint"])
	var foreign_result := Verifier.verify(foreign_checkpoint, fixture["content"], transcript)
	assert_false(bool(foreign_result.get("ok", true)),
		"a valid checkpoint from the same scenario cannot replace the committed base")
	var forged_initial := transcript.duplicate(true)
	forged_initial["initial_state"] = foreign_state
	forged_initial["initial_state_hash"] = StateHash.of(foreign_state)
	var foreign_begin := SnapshotCodec.begin(foreign_state)
	assert_true(bool(foreign_begin.get("ok", false)))
	if bool(foreign_begin.get("ok", false)):
		forged_initial["pins"] = foreign_begin["transcript"]["pins"]
		_assert_rejected(fixture, forged_initial,
			"a self-consistent replacement initial state cannot supplant the committed base")


func test_rejects_forged_commands_state_events_diagnostics_and_final_hash() -> void:
	var fixture := _fixture()
	if fixture.is_empty():
		return
	var transcript: Dictionary = fixture["transcript"]
	var commands := transcript.duplicate(true)
	commands["steps"][0]["commands"] = [{"schema_version": 1, "battle_id": BATTLE_ID,
		"delivery_tick": int(fixture["base_state"]["combat_tick"]),
		"seq": int(fixture["base_state"]["actors"]["hero"]["last_command_seq"]) + 1,
		"request_id": "forged_mode_change", "actor_id": "hero", "source": "session",
		"kind": "set_mode", "payload": {"mode": "auto"}}]
	_assert_rejected(fixture, commands, "a forged command batch changes the computed step")
	var malformed_commands := transcript.duplicate(true)
	malformed_commands["steps"][0]["commands"] = [null]
	_assert_rejected(fixture, malformed_commands, "a non-object command is malformed")
	var events := transcript.duplicate(true)
	events["steps"][0]["events"].append({"kind": "forged_event"})
	events["steps"][0]["event_hash"] = StateHash.of(events["steps"][0]["events"])
	_assert_rejected(fixture, events, "a rehashed forged event must still fail")
	var diagnostics := transcript.duplicate(true)
	diagnostics["steps"][0]["diagnostics"].append("forged diagnostic")
	diagnostics["steps"][0]["diagnostics_hash"] = StateHash.of(
		diagnostics["steps"][0]["diagnostics"])
	_assert_rejected(fixture, diagnostics, "a rehashed forged diagnostic must still fail")
	var state_hash := transcript.duplicate(true)
	state_hash["steps"][0]["state_hash"] = StateHash.of(fixture["base_state"])
	_assert_rejected(fixture, state_hash, "every intermediate state must match")
	var final_hash := transcript.duplicate(true)
	final_hash["final_state_hash"] = StateHash.of(fixture["base_state"])
	_assert_rejected(fixture, final_hash, "the final hash must match the computed state")


func test_recomputes_policy_instead_of_obeying_a_rewritten_policy_trace() -> void:
	var fixture := _fixture()
	if fixture.is_empty():
		return
	var fake_trace := {"evaluation_deltas": [], "policy_commands": []}
	var injected := BattleStep.step(fixture["base_state"], [], fake_trace)
	assert_true(bool(injected.get("ok", false)), str(injected.get("diagnostics", [])))
	if not bool(injected.get("ok", false)):
		return
	assert_ne(StateHash.of(injected["state"]), StateHash.of(fixture["first_state"]),
		"suppressing NPC policy must produce a distinct forged state")
	var begun := SnapshotCodec.begin(fixture["base_state"])
	assert_true(bool(begun.get("ok", false)))
	if not bool(begun.get("ok", false)):
		return
	var forged := SnapshotCodec.append_step(begun["transcript"], fixture["base_state"], [], injected)
	assert_true(bool(forged.get("ok", false)))
	if not bool(forged.get("ok", false)):
		return
	assert_true(bool(SnapshotCodec.validate(forged["transcript"]).get("ok", false)),
		"the forged trace is structurally valid and internally hashed")
	_assert_rejected(fixture, forged["transcript"],
		"the verifier must not supply the recorded policy trace to RtBattleStep")
	var malformed: Dictionary = fixture["transcript"].duplicate(true)
	malformed["steps"][0]["policy_trace"] = {"evaluation_deltas": "not-an-array",
		"policy_commands": []}
	_assert_rejected(fixture, malformed, "malformed policy trace must fail closed")


func _fixture() -> Dictionary:
	var loaded: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if typeof(loaded) != TYPE_DICTIONARY:
		return {}
	var content: Dictionary = loaded
	var begun_state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 19341)
	assert_typeof(begun_state, TYPE_DICTIONARY)
	if typeof(begun_state) != TYPE_DICTIONARY:
		return {}
	var state: Dictionary = begun_state
	var draft_commands: Array[Dictionary] = []
	for actor_id_value in state["draft_pending_actors"]:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var candidates: Array = actor["deck_state"]["candidates"]
		draft_commands.append({"schema_version": 1, "battle_id": BATTLE_ID,
			"delivery_tick": int(state["combat_tick"]),
			"seq": int(actor["last_command_seq"]) + 1,
			"request_id": "segment_draft_%s" % actor_id,
			"actor_id": actor_id,
			"source": "manual" if String(actor["side"]) == "player" else "npc",
			"kind": "draft_commit",
			"payload": {"card_instance_ids": candidates.slice(0, mini(3, candidates.size()))}})
	var drafted := BattleStep.step(state, draft_commands)
	assert_true(bool(drafted.get("ok", false)), str(drafted.get("diagnostics", [])))
	if not bool(drafted.get("ok", false)):
		return {}
	state = drafted["state"]
	assert_eq(String(state.get("phase", "")), "action")
	if String(state.get("phase", "")) != "action":
		return {}
	# A short synthetic timeout exercises a terminal segment without a long duel.
	state["combat_tick_limit"] = 2
	var base_state := state.duplicate(true)
	var captured := SnapshotCodec.capture_checkpoint(base_state)
	assert_true(bool(captured.get("ok", false)), String(captured.get("diagnostic", "")))
	if not bool(captured.get("ok", false)):
		return {}
	var checkpoint := SnapshotCodec.encode_checkpoint(captured["checkpoint"])
	var begun := SnapshotCodec.begin(base_state)
	assert_true(bool(begun.get("ok", false)), String(begun.get("diagnostic", "")))
	if not bool(begun.get("ok", false)):
		return {}
	var transcript: Dictionary = begun["transcript"]
	var first_state: Dictionary = {}
	for index in range(2):
		var result := BattleStep.step(state, [])
		assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
		if not bool(result.get("ok", false)):
			return {}
		var appended := SnapshotCodec.append_step(transcript, state, [], result)
		assert_true(bool(appended.get("ok", false)), String(appended.get("diagnostic", "")))
		if not bool(appended.get("ok", false)):
			return {}
		transcript = appended["transcript"]
		state = result["state"]
		if index == 0:
			first_state = state.duplicate(true)
	return {"content": content, "checkpoint": checkpoint, "base_state": base_state,
		"first_state": first_state, "transcript": transcript, "final_state": state}


func _assert_rejected(fixture: Dictionary, transcript: Variant, reason: String) -> void:
	var result := Verifier.verify(fixture["checkpoint"], fixture["content"], transcript)
	assert_false(bool(result.get("ok", true)), reason)
	assert_eq(result.get("state", {}), {}, "a rejected replay cannot expose a verified state")
	assert_eq(String(result.get("final_state_hash", "")), "")
	assert_false(String(result.get("diagnostic", "")).is_empty())
