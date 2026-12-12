extends GutTest
## Rules/reducer/replay evidence for manual selection; no scene or native-input claim.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/experiments/escort_midpoint_v1"
const SCENARIO_ID := "rt.scenario.escort_midpoint_trial_v1"
const BATTLE_ID := "rt.battle.escort_roles_comparison_v1"
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Command = preload("res://labs/combat_rt_lab/runtime/rt_command_def.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const Move = preload("res://labs/combat_rt_lab/runtime/rt_battle_reducer.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const CoreReducer = preload("res://core/reducer.gd")
const Hash = preload("res://core/state_hash.gd")
var _content: Dictionary = {}


func before_all() -> void:
	var loaded: Variant = Loader.load_directory(CONTENT_DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if loaded is Dictionary:
		_content = loaded


func _fixture() -> Dictionary:
	if _content.is_empty():
		return {}
	var initial: Variant = Factory.begin(_content, SCENARIO_ID, BATTLE_ID, 2813)
	assert_typeof(initial, TYPE_DICTIONARY)
	if not initial is Dictionary:
		return {}
	var state: Dictionary = initial
	var commands: Array[Dictionary] = []
	for actor_id: String in state["draft_pending_actors"]:
		var actor: Dictionary = state["actors"][actor_id]
		var offered: Array = actor["deck_state"]["candidates"]
		commands.append({"schema_version": 1, "battle_id": BATTLE_ID,
			"delivery_tick": int(state["combat_tick"]), "seq": int(actor["last_command_seq"]) + 1,
			"request_id": "cycle_draft_" + actor_id, "actor_id": actor_id,
			"source": "manual" if actor_id == "player" else "npc", "kind": "draft_commit",
			"payload": {"card_instance_ids": offered.slice(0, mini(3, offered.size()))}})
	var result := _step(state, commands)
	if not bool(result.get("ok", false)):
		return {}
	state = result["state"]
	assert_eq(state["phase"], "action")
	assert_eq((state["actors"]["player"]["deck_state"]["prepared"] as Array).size(), 3)
	return state


func _command(state: Dictionary, kind: String, payload: Dictionary, offset: int = 1,
		source: String = "manual") -> Dictionary:
	var seq := int(state["actors"]["player"]["last_command_seq"]) + offset
	return {"schema_version": 3 if kind == "cycle_prepared" else 1,
		"battle_id": String(state["battle_id"]), "delivery_tick": int(state["combat_tick"]),
		"seq": seq, "request_id": "cycle_test_%s_%d_%d" % [kind, int(state["combat_tick"]), seq],
		"actor_id": "player", "source": source, "kind": kind, "payload": payload.duplicate(true)}


func _cycle(state: Dictionary, offset: int = 1, source: String = "manual") -> Dictionary:
	return _command(state, "cycle_prepared", {"card_instance_id":
		String(state["actors"]["player"]["deck_state"]["prepared"][0])}, offset, source)


func _step(state: Dictionary, commands: Array) -> Dictionary:
	var before := Hash.of(state)
	var result := Step.step(state, commands)
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	assert_eq(Hash.of(state), before, "the step must not mutate its caller's state")
	return result


func _rotated(cards: Array) -> Array:
	return cards.slice(1) + [cards[0]]


func _event_count(result: Dictionary, kind: String) -> int:
	var count := 0
	for event: Dictionary in result.get("events", []):
		if String(event.get("kind", "")) == kind and String(event.get("actor_id", "")) == "player":
			count += 1
	return count


func _apply_only_rotation(state: Dictionary) -> Dictionary:
	var prepared: Array = state["actors"]["player"]["deck_state"]["prepared"]
	var before := Hash.of(state)
	var result := Deck.cycle_prepared_deltas(state, "player", String(prepared[0]))
	assert_true(bool(result.get("ok", false)), String(result.get("diagnostic", "")))
	assert_eq(Hash.of(state), before, "selection validation is pure")
	if not bool(result.get("ok", false)):
		return {}
	var reduced: Variant = CoreReducer.apply(state, result["deltas"])
	assert_typeof(reduced, TYPE_DICTIONARY)
	if not reduced is Dictionary:
		return {}
	var after: Dictionary = reduced
	var expected := state.duplicate(true)
	expected["actors"]["player"]["deck_state"]["prepared"] = _rotated(prepared)
	assert_eq(after, expected, "only prepared order may change: no cost, draw, discard, action, clock, cooldown or RNG mutation")
	assert_eq(result["event"], {"kind": "prepared_card_cycled", "actor_id": "player",
		"instance_id": prepared[0], "next_instance_id": prepared[1], "tick": int(state["combat_tick"])})
	assert_true(Deck.instance_locations(after["actors"]["player"]["deck_state"])["ok"],
		"every actual deck instance remains in exactly one container")
	assert_eq(Hash.of(state), before, "applying the selected deltas also preserves the original")
	return after


func test_cycle_has_a_strict_v3_envelope_and_only_a_head_instance_payload() -> void:
	var state := _fixture()
	if state.is_empty(): return
	var raw := _cycle(state)
	var parsed: RtCommandDef = Command.from_dict(raw)
	assert_not_null(parsed)
	if parsed != null:
		assert_eq(parsed.to_dict(), raw)
	for version: int in [1, 2]:
		var old := raw.duplicate(true)
		old["schema_version"] = version
		assert_null(Command.from_dict(old))
		assert_push_error("cycle_prepared requires command schema 3")
		old["kind"] = "discard_prepared"
		assert_not_null(Command.from_dict(old), "legacy discard remains valid under its existing versions")
	for payload: Variant in [{}, {"card_instance_id": ""}, {"card_instance_id": 7},
			{"card_instance_id": raw["payload"]["card_instance_id"], "target_id": "looter"},
			{"card_instance_id": raw["payload"]["card_instance_id"], "link_id": "escort_drain_east_v1"},
			{"card_instance_ids": [raw["payload"]["card_instance_id"]]}, [], null]:
		var bad := raw.duplicate(true)
		bad["payload"] = payload
		assert_null(Command.from_dict(bad))
		assert_push_error("payload")
	var future := raw.duplicate(true)
	future["schema_version"] = 4
	assert_null(Command.from_dict(future))
	assert_push_error("schema_version")
	var extra := raw.duplicate(true)
	extra["grant_card"] = true
	assert_null(Command.from_dict(extra))
	assert_push_error("RtCommandDef")


func test_three_rotations_restore_the_exact_original_state_and_conserve_every_card() -> void:
	var state := _fixture()
	if state.is_empty(): return
	var before := state.duplicate(true)
	for _index: int in range(3):
		state = _apply_only_rotation(state)
		if state.is_empty(): return
	assert_eq(state, before, "three selections are identity on the complete canonical state")
	assert_eq(Hash.of(state), Hash.of(before))


func test_cycle_preserves_an_existing_walk_and_attack_windup_active_or_recovery() -> void:
	var base := _fixture()
	if base.is_empty(): return
	var movement := Move.start_movement_deltas(base, "player", [5, 7])
	assert_false(movement.is_empty())
	if movement.is_empty(): return
	var moving: Variant = CoreReducer.apply(base, movement["deltas"])
	assert_typeof(moving, TYPE_DICTIONARY)
	if not moving is Dictionary: return
	for phase: String in ["windup", "active", "recovery"]:
		# A direct rule-boundary fixture supplies an already active card/window.
		# It is not offered to checkpoint validation or presented as an input route.
		var state: Dictionary = moving.duplicate(true)
		var actor: Dictionary = state["actors"]["player"]
		var in_flight: String = actor["deck_state"]["prepared"].pop_front()
		actor["deck_state"]["in_flight"].append(in_flight)
		actor["action_phase"] = phase
		actor["action_id"] = "existing_attack_window"
		actor["action_card_instance_id"] = in_flight
		actor["action_start_tick"] = 0
		actor["action_windup_ticks"] = 10
		actor["action_active_ticks"] = 3
		actor["action_recovery_ticks"] = 15
		var rotated := _apply_only_rotation(state)
		if rotated.is_empty(): return
		assert_true(rotated["actors"]["player"]["is_moving"])
		assert_eq(rotated["move_reservations"], state["move_reservations"])
		assert_eq(rotated["actors"]["player"]["action_phase"], phase)
		assert_eq(rotated["actors"]["player"]["deck_state"]["in_flight"], [in_flight])


func test_unavailable_stale_empty_and_single_card_requests_return_no_mutation() -> void:
	var base := _fixture()
	if base.is_empty(): return
	var head := String(base["actors"]["player"]["deck_state"]["prepared"][0])
	var variants: Array[Dictionary] = []
	for size: int in [0, 1]:
		var state := base.duplicate(true)
		state["actors"]["player"]["deck_state"]["prepared"] = [head] if size == 1 else []
		variants.append(state)
	for fields: Dictionary in [{"control_mode": "npc"}, {"is_downed": true}, {"is_escaped": true},
			{"hard_cc_until_tick": int(base["combat_tick"]) + 10}, {"lightness_pending_downed": true},
			{"lightness_phase": "startup"}, {"lightness_phase": "air"}, {"lightness_phase": "recovery"}]:
		var state := base.duplicate(true)
		for key: String in fields:
			state["actors"]["player"][key] = fields[key]
		variants.append(state)
	for fields: Dictionary in [{"phase": "draft"}, {"terminal_result": "player_win"},
			{"pending_terminal_result": "player_win"}]:
		var state := base.duplicate(true)
		for key: String in fields:
			state[key] = fields[key]
		variants.append(state)
	for state: Dictionary in variants:
		_assert_rule_rejected(state, "player", head)
	_assert_rule_rejected(base, "missing_actor", head)
	_assert_rule_rejected(base, "player", String(base["actors"]["player"]["deck_state"]["prepared"][1]))
	_assert_rule_rejected(base, "player", "missing_instance")


func _assert_rule_rejected(state: Dictionary, actor_id: String, instance: String) -> void:
	var before := Hash.of(state)
	var result := Deck.cycle_prepared_deltas(state, actor_id, instance)
	assert_false(bool(result.get("ok", true)))
	assert_eq(result.get("deltas", []), [])
	assert_false(result.has("event"), "a rejected selection cannot claim a card event")
	assert_false(String(result.get("diagnostic", "")).is_empty())
	assert_eq(Hash.of(state), before)


func test_duplicate_and_mixed_foreground_batches_select_at_most_once() -> void:
	var state := _fixture()
	if state.is_empty(): return
	var prepared: Array = state["actors"]["player"]["deck_state"]["prepared"]
	var first := _cycle(state)
	for second: Dictionary in [first.duplicate(true), _cycle(state, 2)]:
		var result := _step(state, [second, first])
		assert_eq(_event_count(result, "prepared_card_cycled"), 1)
		assert_eq(result["state"]["actors"]["player"]["deck_state"]["prepared"], _rotated(prepared))
		assert_true(Deck.instance_locations(result["state"]["actors"]["player"]["deck_state"])["ok"])
		assert_false((result["diagnostics"] as Array).is_empty())
	var discard := _command(state, "discard_prepared", {"card_instance_id": prepared[0]}, 2)
	var cycled := _step(state, [discard, first])
	assert_eq(_event_count(cycled, "prepared_card_cycled"), 1)
	assert_eq(_event_count(cycled, "card_discarded"), 0)
	assert_eq(cycled["state"]["actors"]["player"]["deck_state"]["prepared"], _rotated(prepared))
	discard = _command(state, "discard_prepared", {"card_instance_id": prepared[0]})
	var discarded := _step(state, [_cycle(state, 2), discard])
	assert_eq(_event_count(discarded, "prepared_card_cycled"), 0)
	assert_eq(_event_count(discarded, "card_discarded"), 1)
	assert_eq(discarded["state"]["actors"]["player"]["deck_state"]["prepared"], prepared.slice(1))
	assert_true(Deck.instance_locations(discarded["state"]["actors"]["player"]["deck_state"])["ok"])
	var stale := _command(cycled["state"], "cycle_prepared", {"card_instance_id": prepared[0]})
	var rejected := _step(cycled["state"], [stale])
	assert_eq(_event_count(rejected, "prepared_card_cycled"), 0)
	assert_eq(rejected["state"]["actors"]["player"]["deck_state"]["prepared"], _rotated(prepared))
	assert_true((rejected["diagnostics"] as Array).has("prepared cycle head is stale"))


func test_manual_cycle_can_share_walk_and_guard_but_not_lightness_or_automatic_selection() -> void:
	var state := _fixture()
	if state.is_empty(): return
	var prepared: Array = state["actors"]["player"]["deck_state"]["prepared"]
	var move := _command(state, "move", {"cell": [5, 7]})
	var guard := _command(state, "guard", {}, 2)
	var baseline := _step(state, [move, guard])
	var result := _step(state, [_cycle(state, 3), guard, move])
	assert_eq(_event_count(result, "prepared_card_cycled"), 1)
	assert_true(result["state"]["actors"]["player"]["is_moving"])
	assert_true(result["state"]["actors"]["player"]["is_guarding"])
	var expected: Dictionary = baseline["state"].duplicate(true)
	expected["actors"]["player"]["deck_state"]["prepared"] = _rotated(prepared)
	expected["actors"]["player"]["last_command_seq"] += 1
	assert_eq(result["state"], expected, "a cycle adds no extra cost, action, movement, policy or RNG change to the same tick")
	for source: String in ["assist", "auto", "npc", "session"]:
		var rejected := _step(state, [_cycle(state, 1, source)])
		assert_eq(_event_count(rejected, "prepared_card_cycled"), 0)
		assert_eq(rejected["state"]["actors"]["player"]["deck_state"]["prepared"], prepared)
		assert_true((rejected["diagnostics"] as Array).has("prepared cycling requires manual selection"))
	var jump := _command(state, "play_prepared", {"card_instance_id": prepared[0], "link_id": "escort_drain_east_v1"}, 2)
	jump["schema_version"] = 2
	var conflict := _step(state, [_cycle(state), jump])
	assert_eq(_event_count(conflict, "prepared_card_cycled"), 0)
	assert_eq(conflict["state"]["actors"]["player"]["deck_state"]["prepared"], prepared)
	assert_true((conflict["diagnostics"] as Array).has(
		"lightness conflicts with another movement/foreground/guard command for player"))


func test_real_content_cycle_commands_replay_and_restore_with_the_same_future_continuation() -> void:
	var state := _fixture()
	if state.is_empty(): return
	var original_order: Array = state["actors"]["player"]["deck_state"]["prepared"].duplicate()
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured.get("ok", false), String(captured.get("diagnostic", "")))
	if not bool(captured.get("ok", false)): return
	var base := Codec.encode_checkpoint(captured["checkpoint"])
	assert_false(base.is_empty())
	var begun := Codec.begin(state)
	assert_true(begun.get("ok", false))
	if not bool(begun.get("ok", false)): return
	var transcript: Dictionary = begun["transcript"]
	for _index: int in range(3):
		var commands := [_cycle(state)]
		var result := _step(state, commands)
		assert_eq(_event_count(result, "prepared_card_cycled"), 1)
		var appended := Codec.append_step(transcript, state, commands, result)
		assert_true(appended.get("ok", false), String(appended.get("diagnostic", "")))
		if not bool(appended.get("ok", false)): return
		transcript = appended["transcript"]
		state = result["state"]
	assert_eq(state["actors"]["player"]["deck_state"]["prepared"], original_order)
	var verified := Replay.verify(base, _content, transcript)
	assert_true(verified.get("ok", false), String(verified.get("diagnostic", "")))
	assert_eq(verified.get("state", {}), state)
	assert_eq(verified.get("final_state_hash", ""), Hash.of(state))
	captured = Codec.capture_checkpoint(state)
	assert_true(captured.get("ok", false), String(captured.get("diagnostic", "")))
	if not bool(captured.get("ok", false)): return
	var encoded := Codec.encode_checkpoint(captured["checkpoint"])
	var restored := Codec.decode_checkpoint(encoded, _content)
	assert_true(restored.get("ok", false), String(restored.get("diagnostic", "")))
	if not bool(restored.get("ok", false)): return
	assert_eq(restored["state"], state)
	var commands := [_cycle(state)]
	assert_eq(_step(restored["state"], commands), _step(state, commands),
		"the same next manual selection has exact state/events/diagnostics/policy after restore")
	var wrong_content := _content.duplicate()
	wrong_content["content_hash"] = "different_bundle"
	assert_false(Codec.decode_checkpoint(encoded, wrong_content)["ok"], "restore still requires the pinned current content")
	var forged := transcript.duplicate(true)
	forged["steps"][0]["commands"][0]["payload"]["card_instance_id"] = original_order[1]
	assert_false(Replay.verify(base, _content, forged)["ok"], "replay must recompute the recorded head selection")
