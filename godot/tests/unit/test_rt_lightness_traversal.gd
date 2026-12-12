extends GutTest
## M3 authored link: actual content, resource ledger, occupancy and replay.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/experiments/escort_traversal_v1"
const SCENARIO := "rt.scenario.escort_traversal_measure_lightness_v1"
const RULESET := "rt.ruleset.escort_traversal_trial_v1"
const HERO_DECK := "rt.deck.escort_traversal_hero_trial_v1"
const LINK := "escort_drain_east_v1"
const SKILL := "rt.skill.escort_zhuifeng_trial_v1"
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const RulesetDef = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const DeckDef = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Geometry = preload("res://labs/combat_rt_lab/runtime/rt_traversal_geometry.gd")
const Traversal = preload("res://labs/combat_rt_lab/runtime/rt_traversal_rules.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const Action = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const Command = preload("res://labs/combat_rt_lab/runtime/rt_command_def.gd")

var _content: Dictionary = {}


func before_all() -> void:
	var loaded: Variant = Loader.load_directory(CONTENT_DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if loaded is Dictionary:
		_content = loaded


func test_actual_bundle_roundtrips_explicit_void_link_capability_and_no_old_shape_drift() -> void:
	if _content.is_empty():
		return
	var rule: RtRulesetDef = _content["rulesets"][RULESET]
	assert_eq(rule.schema_version, 11)
	assert_eq(rule.lightness_policy, "authored_link_v1")
	assert_eq(RulesetDef.from_dict(rule.to_dict()).to_dict(), rule.to_dict())
	assert_eq(_content["scenarios"].size(), 4)
	for scenario: RtScenarioDef in _content["scenarios"].values():
		assert_eq(scenario.schema_version, 14)
		assert_eq(scenario.elevation["void_cells"], [[9, 5]])
		assert_eq(scenario.lightness_links, [{"id": LINK, "from": [8, 5], "to": [11, 5],
			"ability_tag": "zhuifeng", "arc_z": 192, "ceiling_z": 768}])
		var parsed: RtScenarioDef = ScenarioDef.from_dict(scenario.to_dict(), _content["rulesets"], _content["decks"])
		assert_not_null(parsed)
		if parsed != null:
			assert_eq(parsed.to_dict(), scenario.to_dict())
	var old: Variant = Loader.load_directory("res://labs/combat_rt_lab/data/experiments/escort_height_v1")
	assert_typeof(old, TYPE_DICTIONARY)
	if old is Dictionary:
		var state: Variant = Factory.begin(old, "rt.scenario.escort_height_trial_v1", "rt.battle.lightness_old_shape", 2812)
		assert_typeof(state, TYPE_DICTIONARY)
		if state is Dictionary:
			assert_false(state.has("spatial_tick"))
			assert_false(state.has("pending_terminal_result"))
			assert_false(state["board"].has("lightness"))
			assert_false(state["board"]["elevation"].has("void_cells"))
			for actor: Dictionary in state["actors"].values():
				assert_false(actor.has("lightness_phase"))
				assert_false(actor.has("action_aim_distance_fp"))
	assert_eq(Command.from_dict(_envelope("play_prepared", {"card_instance_id": "x"}, 1)).to_dict()["schema_version"], 1)
	assert_not_null(Command.from_dict(_envelope("play_prepared", {"card_instance_id": "x", "link_id": LINK}, 2)))
	assert_null(Command.from_dict(_envelope("play_prepared", {"card_instance_id": "x", "link_id": LINK}, 1)))
	assert_push_error("未知键")
	assert_null(Command.from_dict(_envelope("play_prepared", {"card_instance_id": "x", "link_id": LINK, "target_id": "enemy"}, 2)))
	assert_push_error("mutually exclusive")


func test_closed_swept_body_clearance_uses_full_curve_and_authored_ceiling() -> void:
	var state := _begin(_fixture())
	if state.is_empty():
		return
	var board: Dictionary = state["board"]
	var link := Traversal.link_by_id(board, LINK)
	assert_true(RtGridRules.is_void(board, [9, 5]))
	assert_false(RtGridRules.is_walkable(board, [9, 5]))
	assert_false(RtGridRules.can_walk_edge(board, [8, 5], [9, 5]))
	assert_eq(Geometry.BODY_HALF, 48)
	assert_true(Geometry.validate_link(board, link, 18)["ok"])
	var too_low := link.duplicate(true)
	too_low["arc_z"] = 1
	assert_false(Geometry.validate_link(board, too_low, 18)["ok"])
	var low_roof := link.duplicate(true)
	low_roof["ceiling_z"] = 300
	assert_false(Geometry.validate_link(board, low_roof, 18)["ok"])
	var wall := board.duplicate(true)
	wall["elevation"]["blocker_top_rows"][5][9] = 384
	assert_false(Geometry.validate_link(wall, link, 18)["ok"], "a real wall cannot become a free flight link")
	assert_true(Geometry.segment_box_contact([0, 0, 0], [10, 0, 0], [10, -1, -1], [11, 1, 1]))
	assert_false(Geometry.segment_box_contact([0, 0, 0], [9, 0, 0], [10, -1, -1], [11, 1, 1]))


func test_actual_start_takeoff_landing_recovery_preserve_exact_once_resource_and_occupancy() -> void:
	var state := _begin(_fixture())
	if state.is_empty():
		return
	var instance := _head(state)
	var qi := int(state["actors"]["player"]["stats"]["qi"])
	var preview := Deck.preview_lightness(state, "player", instance, LINK)
	assert_true(preview["ok"])
	assert_eq([preview["takeoff_tick"], preview["landing_tick"], preview["recovery_end_tick"]], [12, 30, 42])
	state = _step(state, [_jump(state)])
	assert_eq(state["actors"]["player"]["stats"]["qi"], qi - 8)
	assert_eq(state["actors"]["player"]["deck_state"]["in_flight"], [instance])
	assert_eq(RtGridRules.occupant_at(state["occupancy"], [8, 5]), "player")
	assert_eq(state["move_reservations"], ["11,5=player"])
	state = _until(state, 12)
	assert_eq(state["spatial_tick"], 11)
	assert_eq(state["actors"]["player"]["lightness_phase"], "startup")
	assert_false(Traversal.actor_pose(state, "player")["airborne"])
	state = _step(state, [])
	assert_eq(state["spatial_tick"], 12)
	assert_eq(state["actors"]["player"]["lightness_phase"], "air")
	assert_eq(RtGridRules.occupant_at(state["occupancy"], [8, 5]), "")
	assert_eq(_cell(state), [8, 5], "last-ground anchor is not the airborne hit location")
	state = _until(state, 19)
	var pose := Traversal.actor_pose(state, "player")
	assert_eq([pose["x_fp"], pose["y_fp"], pose["z"]], [1152, 640, 213])
	assert_true(pose["airborne"])
	state = _until(state, 30)
	assert_eq(state["actors"]["player"]["lightness_phase"], "air")
	state = _step(state, [])
	assert_eq(state["spatial_tick"], 30)
	assert_eq(_cell(state), [11, 5])
	assert_eq(RtGridRules.occupant_at(state["occupancy"], [11, 5]), "player")
	assert_eq(state["move_reservations"], [])
	assert_eq(state["actors"]["player"]["lightness_phase"], "recovery")
	assert_false(Traversal.actor_pose(state, "player")["airborne"])
	assert_eq(Traversal.actor_pose(state, "player")["z"], 128)
	state = _until(state, 42)
	assert_eq(state["actors"]["player"]["lightness_phase"], "recovery")
	state = _step(state, [])
	assert_eq(state["actors"]["player"]["lightness_phase"], "idle")
	assert_true(state["actors"]["player"]["lightness_window_finished"])
	assert_eq(state["actors"]["player"]["deck_state"]["in_flight"], [])
	assert_eq((state["actors"]["player"]["deck_state"]["discard"] as Array).count(instance), 1)
	assert_true(Deck.instance_locations(state["actors"]["player"]["deck_state"])["ok"])
	assert_eq(state["actors"]["player"]["stats"]["qi"], qi - 8)


func test_lightness_durations_ignore_movement_rate_and_source_action_speed() -> void:
	for rate: int in [10000, 15000]:
		var state := _begin(_fixture())
		if state.is_empty():
			return
		state = _fixture_set(state, "actors.player.move_rate_bp", rate)
		state = _fixture_set(state, "actors.player.stats.speed", 28)
		state = _step(state, [_jump(state)])
		assert_eq([state["actors"]["player"]["lightness_takeoff_tick"], state["actors"]["player"]["lightness_landing_tick"],
			state["actors"]["player"]["lightness_recovery_end_tick"]], [12, 30, 42])


func test_invalid_start_and_same_actor_conflict_never_charge_or_move_cards() -> void:
	var state := _begin(_fixture())
	if state.is_empty():
		return
	var qi := int(state["actors"]["player"]["stats"]["qi"])
	var instance := _head(state)
	var bad := _jump(state)
	bad["payload"]["link_id"] = "unknown_link"
	state = _step(state, [bad])
	assert_eq(state["actors"]["player"]["stats"]["qi"], qi)
	assert_eq(_head(state), instance)
	assert_eq(state["move_reservations"], [])
	var jump := _jump(state)
	var move := _command(state, "player", "move", {"cell": [8, 6]})
	move["seq"] = int(jump["seq"]) + 1
	move["request_id"] = "conflicting_move"
	state = _step(state, [jump, move])
	assert_eq(state["actors"]["player"]["stats"]["qi"], qi)
	assert_eq(_head(state), instance)
	assert_false(state["actors"]["player"]["is_moving"])
	assert_eq(state["actors"]["player"]["lightness_phase"], "idle")
	state = _fixture_array(state, "actors.player.lightness_tags", [])
	assert_false(Deck.preview_lightness(state, "player", instance, LINK)["ok"])
	state = _step(state, [_jump(state)])
	assert_eq(state["actors"]["player"]["stats"]["qi"], qi)
	assert_eq(_head(state), instance)


func test_lightness_and_ordinary_walk_share_destination_arbitration_before_charge() -> void:
	var state := _begin(_fixture())
	if state.is_empty():
		return
	var qi := int(state["actors"]["player"]["stats"]["qi"])
	var instance := _head(state)
	state = _step(state, [_jump(state), _command(state, "gallery_archer", "move", {"cell": [11, 5]})])
	assert_true(state["actors"]["gallery_archer"]["is_moving"], "equal age uses stable actor id")
	assert_eq(state["move_reservations"], ["11,5=gallery_archer"])
	assert_eq(state["actors"]["player"]["lightness_phase"], "idle")
	assert_eq(state["actors"]["player"]["stats"]["qi"], qi)
	assert_eq(_head(state), instance)
	assert_false(state["actors"]["player"]["has_move_intent"])


func test_startup_cancellation_no_refund_and_window_finishes_once() -> void:
	var state := _begin(_fixture())
	if state.is_empty():
		return
	var instance := _head(state)
	state = _fixture_array(state, "actors.player.deck_state.skill_cooldown_windows", ["rt.skill.world_candidate_hantan_zhang|2"])
	state = _step(state, [_jump(state)])
	var cancelled := RtBattleReducer.cancel_lightness_startup(state, "player", "test_interrupt")
	assert_true(cancelled["ok"])
	state = cancelled["state"]
	var finish: Array[WorldDelta] = Deck.finish_action_deltas(state, "player", "interrupted")
	finish.append_array(Action.finish_foreground_window_deltas(state, "player"))
	state = Reducer.apply(state, finish)
	assert_eq(state["move_reservations"], [])
	assert_eq(RtGridRules.occupant_at(state["occupancy"], [8, 5]), "player")
	assert_eq(state["actors"]["player"]["stats"]["qi"], 52)
	assert_eq((state["actors"]["player"]["deck_state"]["discard"] as Array).count(instance), 1)
	assert_eq(Action.skill_cooldown_remaining(state["actors"]["player"], "rt.skill.world_candidate_hantan_zhang"), 1)
	assert_eq(Action.finish_foreground_window_deltas(state, "player"), [])
	assert_eq(Deck.finish_action_deltas(state, "player", "duplicate"), [])


func test_air_zero_hp_is_disabled_without_early_ground_down_or_reservation_release() -> void:
	var state := _begin(_fixture())
	if state.is_empty():
		return
	state = _step(state, [_jump(state)])
	state = _until(state, 13)
	var deferred := RtBattleReducer.down_actor(state, "player", int(state["combat_tick"]))
	state = deferred["state"]
	assert_true(state["actors"]["player"]["lightness_pending_downed"])
	assert_false(state["actors"]["player"]["is_downed"])
	assert_eq(state["occupancy"], ["12,5=gallery_archer"])
	assert_eq(state["move_reservations"], ["11,5=player"])
	state = _step(state, [_command(state, "player", "move", {"cell": [8, 6]})])
	assert_eq(state["terminal_result"], "")
	assert_eq(state["pending_terminal_result"], "defeat")
	state = _until(state, 30)
	state = _step(state, [])
	assert_true(state["actors"]["player"]["is_downed"])
	assert_false(state["actors"]["player"]["lightness_pending_downed"])
	assert_eq(_cell(state), [11, 5])
	assert_eq(state["move_reservations"], [])
	assert_eq(RtGridRules.occupant_at(state["occupancy"], [11, 5]), "player")
	assert_eq(state["terminal_result"], "defeat")
	assert_eq(state["pending_terminal_result"], "")
	assert_eq(state["actors"]["player"]["deck_state"]["in_flight"], [])


func test_draft_freezes_sampled_air_pose_and_preserves_committed_card() -> void:
	var state := _begin(_fixture())
	if state.is_empty():
		return
	var instance := _head(state)
	state = _step(state, [_jump(state)])
	state = _until(state, 19)
	state = _fixture_set(state, "next_draft_tick", int(state["combat_tick"]))
	var before_pose := Traversal.actor_pose(state, "player")
	var before_tick := int(state["combat_tick"])
	state = _step(state, [])
	assert_eq(state["phase"], "draft")
	assert_eq(Traversal.actor_pose(state, "player"), before_pose)
	var frozen_hash := StateHash.of(state)
	for index in 4:
		state = _step(state, [])
		assert_eq(StateHash.of(state), frozen_hash)
		assert_eq(state["combat_tick"], before_tick)
	assert_eq(state["actors"]["player"]["deck_state"]["in_flight"], [instance])
	state = _commit_draft(state)
	assert_eq(state["phase"], "action")
	assert_eq(Traversal.actor_pose(state, "player"), before_pose)
	state = _step(state, [])
	assert_eq(state["spatial_tick"], before_tick)
	assert_ne(Traversal.actor_pose(state, "player"), before_pose)


func test_midair_checkpoint_replay_and_self_hashed_corruption_fail_closed() -> void:
	var content := _fixture()
	var state := _begin(content)
	if state.is_empty():
		return
	state = _step(state, [_jump(state)])
	state = _until(state, 19)
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured["ok"])
	var encoded := Codec.encode_checkpoint(captured["checkpoint"])
	var restored := Codec.decode_checkpoint(encoded, content)
	assert_true(restored["ok"], str(restored.get("diagnostic", "")))
	if not bool(restored["ok"]):
		return
	assert_eq(restored["state"], state)
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	for index in 30:
		var result := Step.step(state, [])
		assert_true(result["ok"])
		if not bool(result["ok"]):
			return
		transcript = Codec.append_step(transcript, state, [], result)["transcript"]
		state = result["state"]
	var replay := Replay.verify(encoded, content, transcript)
	assert_true(replay["ok"], str(replay.get("diagnostic", "")))
	for corruption: String in ["reservation", "phase", "idle_phase", "height", "capability", "board", "actors", "stats", "deck", "skills", "skill"]:
		var checkpoint: Dictionary = captured["checkpoint"].duplicate(true)
		var changed: Dictionary = checkpoint["state"]
		match corruption:
			"reservation": changed["move_reservations"] = []
			"phase": changed["actors"]["player"]["lightness_landing_tick"] += 1
			"idle_phase": changed["actors"]["player"]["lightness_phase"] = "idle"
			"height": changed["actors"]["player"]["lightness_to_z"] = 0
			"capability": changed["actors"]["player"]["lightness_tags"] = []
			"board": changed["board"]["lightness"]["links"][0]["arc_z"] = 512
			"actors": changed["actors"]["player"] = []
			"stats": changed["actors"]["player"]["stats"] = "bad_stats"
			"deck": changed["actors"]["player"]["deck_state"] = []
			"skills": changed["skills"] = []
			"skill": changed["skills"][SKILL] = "bad_skill"
		checkpoint["state_hash"] = StateHash.of(changed)
		var rejected := Codec.restore_checkpoint(checkpoint, content)
		assert_false(rejected["ok"], "self-hashed corruption: " + corruption)
	var broken := (captured["checkpoint"]["state"] as Dictionary).duplicate(true)
	for malformed_board: Variant in [[], "invalid_board", null]:
		var malformed := broken.duplicate(true)
		malformed["board"] = malformed_board
		assert_false(Codec.capture_checkpoint(malformed)["ok"], "malformed M3 board fails without script error")
	var malformed_actor_id := broken.duplicate(true)
	malformed_actor_id["actors"][7] = malformed_actor_id["actors"]["player"].duplicate(true)
	assert_false(Codec.capture_checkpoint(malformed_actor_id)["ok"], "actor id fails before canonical hashing")
	broken["move_reservations"] = []
	assert_false(Step.step(broken, [])["ok"])
	assert_push_error("reservation is corrupt")


func test_live_reinforcement_respects_landing_reservation_and_initializes_opt_in_ledger() -> void:
	if _content.is_empty():
		return
	var raw: Dictionary = _content["scenarios"][SCENARIO].to_dict()
	var reserve: Dictionary = raw["units"][1].duplicate(true)
	reserve["unit_id"] = "reserve"
	reserve["cell"] = [11, 5]
	raw["reinforcements"] = [{"at_tick": 1, "units": [reserve]}]
	var state := _begin(_fixture(raw))
	if state.is_empty():
		return
	state = _step(state, [_jump(state)])
	state = _until(state, 31)
	assert_false(state["actors"].has("reserve"))
	assert_eq(state["reinforcement_queue"].size(), 1)
	assert_eq(_cell(state), [11, 5])
	state = _until(state, 43)
	state = _step(state, [_command(state, "player", "move", {"cell": [11, 6]})])
	var finish := int(state["actors"]["player"]["move_finish_tick"])
	state = _until(state, finish + 2)
	assert_true(state["actors"].has("reserve"))
	if state["actors"].has("reserve"):
		assert_eq(state["actors"]["reserve"]["lightness_tags"], [])
		assert_eq(state["actors"]["reserve"]["lightness_phase"], "idle")
		assert_true(state["actors"]["reserve"]["lightness_window_finished"])
		assert_eq(state["actors"]["reserve"]["action_aim_distance_fp"], 0)
		assert_eq(Traversal.state_diagnostic(state), "")
	reserve.erase("lightness_tags")
	assert_null(ScenarioDef.from_dict(raw, _content["rulesets"], _content["decks"]))
	assert_push_error("lightness_tags")


func _fixture(raw: Dictionary = {}) -> Dictionary:
	if _content.is_empty():
		return {}
	var content := _content.duplicate()
	content["decks"] = (_content["decks"] as Dictionary).duplicate()
	var deck_raw: Dictionary = _content["decks"][HERO_DECK].to_dict()
	var cards: Array = deck_raw["cards"]
	for index in cards.size():
		if cards[index]["skill_id"] == SKILL:
			var core: Dictionary = cards[index]
			cards.remove_at(index)
			cards.push_front(core)
			break
	var deck: RtDeckDef = DeckDef.from_dict(deck_raw, content["rulesets"], content["skills"])
	assert_not_null(deck)
	if deck == null:
		return {}
	content["decks"][HERO_DECK] = deck
	var scenario_raw: Dictionary = _content["scenarios"][SCENARIO].to_dict() if raw.is_empty() else raw.duplicate(true)
	for unit: Dictionary in scenario_raw["units"]:
		unit["control_mode"] = "manual"
		unit["qi_regen_per_legacy_turn"] = 0
	var scenario: RtScenarioDef = ScenarioDef.from_dict(scenario_raw, content["rulesets"], content["decks"])
	assert_not_null(scenario)
	if scenario == null:
		return {}
	content["scenarios"] = (_content["scenarios"] as Dictionary).duplicate()
	content["scenarios"][SCENARIO] = scenario
	content["content_hash"] = StateHash.of({"source": _content["content_hash"], "scenario": scenario.to_dict(), "deck": deck.to_dict()})
	return content


func _begin(content: Dictionary) -> Dictionary:
	if content.is_empty():
		return {}
	var state: Variant = Factory.begin(content, SCENARIO, "rt.battle.lightness_geometry_test", 2812)
	assert_typeof(state, TYPE_DICTIONARY)
	return _commit_draft(state) if state is Dictionary else {}


func _commit_draft(state: Dictionary) -> Dictionary:
	var commands: Array = []
	for actor_id: String in state["draft_pending_actors"]:
		var selected: Array = []
		if actor_id == "player":
			var deck: Dictionary = state["actors"][actor_id]["deck_state"]
			for instance: String in deck["candidates"]:
				if deck["skill_by_instance"][instance] == SKILL:
					selected.append(instance)
					break
		commands.append(_command(state, actor_id, "draft_commit", {"card_instance_ids": selected}))
	return _step(state, commands)


func _step(state: Dictionary, commands: Array) -> Dictionary:
	var result := Step.step(state, commands)
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	return result["state"] if bool(result.get("ok", false)) else {}


func _until(state: Dictionary, target: int) -> Dictionary:
	for index in maxi(0, target - int(state.get("combat_tick", target))):
		state = _step(state, [])
		if state.is_empty():
			return {}
	assert_eq(state["combat_tick"], target)
	return state


func _fixture_set(state: Dictionary, path: String, value: Variant) -> Dictionary:
	return Reducer.apply(state, [WorldDelta.from_dict({"target_path": path, "op": "set", "value": value,
		"source_system": "combat_rt_lab", "reason": "lightness test fixture"})])


func _fixture_array(state: Dictionary, path: String, values: Array) -> Dictionary:
	var existing: Variant = state
	for key: String in path.split("."):
		existing = existing[key]
	var deltas: Array[WorldDelta] = []
	for value: Variant in existing:
		deltas.append(WorldDelta.from_dict({"target_path": path, "op": "remove", "value": value,
			"source_system": "combat_rt_lab", "reason": "lightness test fixture"}))
	for value: Variant in values:
		deltas.append(WorldDelta.from_dict({"target_path": path, "op": "append", "value": value,
			"source_system": "combat_rt_lab", "reason": "lightness test fixture"}))
	return Reducer.apply(state, deltas)


func _head(state: Dictionary) -> String:
	return String(state["actors"]["player"]["deck_state"]["prepared"][0])


func _jump(state: Dictionary) -> Dictionary:
	return _command(state, "player", "play_prepared", {"card_instance_id": _head(state), "link_id": LINK})


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary) -> Dictionary:
	var command := _envelope(kind, payload, 2 if payload.has("link_id") else 1)
	var seq := int(state["actors"][actor_id]["last_command_seq"]) + 1
	command.merge({"battle_id": state["battle_id"], "delivery_tick": int(state["combat_tick"]), "actor_id": actor_id,
		"seq": seq, "request_id": "lightness_%s_%d" % [actor_id, seq]}, true)
	return command


func _envelope(kind: String, payload: Dictionary, version: int) -> Dictionary:
	return {"schema_version": version, "battle_id": "rt.battle.lightness_command", "delivery_tick": 0,
		"seq": 0, "request_id": "lightness_command", "actor_id": "player", "source": "manual", "kind": kind, "payload": payload}


func _cell(state: Dictionary) -> Array:
	return [int(state["actors"]["player"]["cell_x"]), int(state["actors"]["player"]["cell_y"])]
