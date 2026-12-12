extends GutTest
## Deterministic H0/H1 contact, fixed straight aim, shared policy and restore gates.

const DIR := "res://labs/combat_rt_lab/data/experiments/escort_height_v1"
const STAIRS := "rt.scenario.escort_height_measure_stairs_v1"
const WALL := "rt.scenario.escort_height_measure_wall_v1"
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Action = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const Hit = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const Spatial = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")
const Record = preload("res://labs/combat_rt_lab/runtime/rt_projectile_record.gd")
const Skill = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const Observe = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const Policy = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const Move = preload("res://labs/combat_rt_lab/runtime/rt_battle_reducer.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")

var _content: Dictionary = {}


func before_all() -> void:
	var loaded: Variant = Loader.load_directory(DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if loaded is Dictionary:
		_content = loaded


func test_basic_refuses_cross_height_without_spending_and_same_height_still_starts() -> void:
	var state := _state({"player": [9, 6], "gallery_archer": [10, 6], "looter": [5, 2]})
	if state.is_empty(): return
	var before := StateHash.of(state)
	var refused := Action.start_basic_attack_deltas(state, "player", "gallery_archer", "height_basic")
	assert_true(refused["deltas"].is_empty())
	assert_true(String(refused["diagnostic"]).contains("legal height contact"))
	assert_eq(StateHash.of(state), before, "a rejected action spends neither Qi nor RNG")
	assert_false(Spatial.melee_contact(state["board"], [9, 6], [10, 6], 1))
	assert_true(Spatial.melee_contact(state["board"], [9, 6], [10, 6], 1, true))
	var flat := _state({"player": [7, 6], "looter": [8, 6], "gallery_archer": [11, 6]})
	var accepted := Action.start_basic_attack_deltas(flat, "player", "looter", "flat_basic")
	assert_false(accepted["deltas"].is_empty())
	assert_eq(StateHash.of(flat), StateHash.of(_state({"player": [7, 6], "looter": [8, 6], "gallery_archer": [11, 6]})))


func test_step_contact_is_a_versioned_adjacent_stair_ability() -> void:
	var ruleset: RtRulesetDef = _content["rulesets"].values()[0]
	var raw: Dictionary = _content["skills"]["rt.skill.world_candidate_pudao_kan"].to_dict()
	raw["schema_version"] = 6
	raw["damage_element"] = "neutral"
	raw["step_contact"] = true
	var skill: RtSkillDef = Skill.from_dict(raw, ruleset)
	assert_not_null(skill)
	if skill == null: return
	assert_true(skill.step_contact)
	assert_true(skill.to_dict()["step_contact"])
	var old := raw.duplicate(true)
	old["schema_version"] = 5
	assert_null(Skill.from_dict(old, ruleset))
	assert_push_error("未知键")
	var ranged := raw.duplicate(true)
	ranged["shape"] = "line_projectile"
	ranged["projectile_ticks_per_cell"] = 1
	assert_null(Skill.from_dict(ranged, ruleset))
	assert_push_error("step_contact requires")
	var legacy: Variant = Loader.load_directory("res://labs/combat_rt_lab/data/experiments/escort_walk_cost_v1")
	assert_not_null(legacy)
	if legacy == null: return
	assert_null(Skill.from_dict(raw, legacy["rulesets"].values()[0]))
	assert_push_error("step_contact requires")
	var board: Dictionary = _state()["board"]
	assert_true(Spatial.melee_contact(board, [10, 6], [9, 6], 1, true))
	var missing := board.duplicate(true)
	missing["elevation"]["stair_links"] = []
	assert_false(Spatial.melee_contact(missing, [9, 6], [10, 6], 1, true), "plane adjacency cannot invent a stair")
	assert_false(Spatial.melee_contact(board, [9, 6], [10, 6], 1, true, [-1, 0]))
	assert_false(Spatial.melee_contact(board, [8, 6], [10, 6], 2, true), "step contact grants no extra reach")


func test_active_area_checks_each_live_target_height_before_any_hit_rng() -> void:
	var state := _state({"player": [9, 6], "looter": [8, 6], "gallery_archer": [10, 6]})
	if state.is_empty(): return
	var raw: Dictionary = _content["skills"]["rt.skill.world_candidate_hengsao_qianjun"].to_dict()
	raw["startup_ticks"] = 1
	raw["active_ticks"] = 3
	raw["can_counter"] = false
	raw["counter_window"] = []
	var skill: RtSkillDef = Skill.from_dict(raw, _content["rulesets"].values()[0])
	assert_not_null(skill)
	if skill == null: return
	var started := Action.start_skill_deltas(state, "player", "looter", "area_height", skill)
	state = _apply(state, started["deltas"])
	var active := Action.advance_phases(state, int(state["combat_tick"]) + 1)
	state = _apply(state, active["deltas"])
	var archer_cursor := String(state["actors"]["gallery_archer"]["hit_rng_cursor"])
	var hp := int(state["actors"]["gallery_archer"]["stats"]["hp"])
	var hit := Hit.resolve_tick(state, int(state["combat_tick"]) + 1)
	assert_true(hit.get("ok", false))
	if not hit.get("ok", false): return
	assert_eq(hit["state"]["actors"]["gallery_archer"]["stats"]["hp"], hp)
	assert_eq(String(hit["state"]["actors"]["gallery_archer"]["hit_rng_cursor"]), archer_cursor)
	assert_eq(_targets(hit["events"]), ["looter"], "the sweep does not leak across a one-layer ledge")
	assert_false(hit["state"]["hit_ledger"].has("%s|gallery_archer" % state["actors"]["player"]["action_id"]))
	# A separately initialized action with the explicit flag reaches both stair neighbors.
	raw["schema_version"] = 6
	raw["damage_element"] = "neutral"
	raw["step_contact"] = true
	skill = Skill.from_dict(raw, _content["rulesets"].values()[0])
	state = _state({"player": [9, 6], "looter": [8, 6], "gallery_archer": [10, 6]})
	started = Action.start_skill_deltas(state, "player", "looter", "area_step", skill)
	state = _apply(state, started["deltas"])
	active = Action.advance_phases(state, int(state["combat_tick"]) + 1)
	state = _apply(state, active["deltas"])
	hit = Hit.resolve_tick(state, int(state["combat_tick"]) + 1)
	assert_true(hit.get("ok", false))
	if hit.get("ok", false): assert_eq(_targets(hit["events"]), ["gallery_archer", "looter"])


func test_integer_swept_ray_obeys_platform_wall_and_body_boundaries() -> void:
	var board := _small_board()
	board["elevation"]["height_rows"][1][2] = 1
	var shot := _shot(1, 1, 96, 0, 1)
	var contact := Spatial.projectile_step(board, shot, [], {})
	assert_true(contact["blocked"])
	assert_eq(contact["reason"], "platform")
	assert_eq([contact["num"], contact["den"]], [1, 2], "the entry seam is included")
	board["elevation"]["height_rows"][1][1] = 1
	board["elevation"]["height_rows"][1][2] = 0
	shot = _shot(1, 1, 224, 0, 1)
	contact = Spatial.projectile_step(board, shot, ["2,1=enemy"], {"enemy": {"side": "enemy"}})
	assert_false(contact["blocked"])
	assert_eq(contact["target_id"], "", "a level high shot passes above a low body")
	board["terrain"][1] = "..#..."
	board["elevation"]["blocker_top_rows"][1][2] = 223
	assert_false(Spatial.projectile_step(board, shot, [], {})["blocked"])
	board["elevation"]["blocker_top_rows"][1][2] = 224
	assert_true(Spatial.projectile_step(board, shot, [], {})["blocked"], "exact wall-top grazing blocks")
	board["terrain"][1] = "......"
	shot = _shot(1, 1, 224, -128, 1)
	contact = Spatial.projectile_step(board, shot, ["2,1=enemy"], {"enemy": {"side": "enemy"}})
	assert_false(contact["blocked"])
	assert_eq(contact["target_id"], "enemy", "a straight descending shot can hit the lower body")
	board["elevation"]["height_rows"][1][1] = 0
	board["elevation"]["height_rows"][1][2] = 1
	shot = _shot(1, 1, 96, 128, 2)
	contact = Spatial.projectile_step(board, shot, ["2,1=enemy"], {"enemy": {"side": "enemy"}})
	assert_true(contact["blocked"], "a shallow ascent touching the platform at its edge is obstructed")
	assert_eq(contact["reason"], "platform")
	shot = _shot(1, 1, 96, 128, 1)
	contact = Spatial.projectile_step(board, shot, ["2,1=enemy"], {"enemy": {"side": "enemy"}})
	assert_eq(contact["target_id"], "enemy", "steeper same-column aim clears the platform lip")
	assert_false(contact["blocked"])


func test_manual_wall_shot_releases_then_expires_without_damage_or_hit_roll() -> void:
	var state := _state({}, WALL)
	if state.is_empty(): return
	var before_hp := int(state["actors"]["gallery_archer"]["stats"]["hp"])
	var cursor := String(state["actors"]["player"]["hit_rng_cursor"])
	var skill: RtSkillDef = _content["skills"]["rt.skill.world_candidate_liuye_feidao"]
	state = _release(state, skill, "player", "gallery_archer")
	assert_eq(state["projectiles"].size(), 1)
	if state["projectiles"].is_empty(): return
	assert_eq(String(state["projectiles"][0]).split("|", false).size(), 24)
	var done := _drain(state)
	assert_eq(done["state"]["actors"]["gallery_archer"]["stats"]["hp"], before_hp)
	assert_eq(String(done["state"]["actors"]["player"]["hit_rng_cursor"]), cursor)
	assert_true(_has_event(done["events"], "projectile_expired"))
	assert_false(_has_event(done["events"], "projectile_contact"))
	assert_false(Spatial.clear_shot(state["board"], [8, 4], [10, 4], "player", state["occupancy"], state["actors"]))


func test_height_aim_is_pinned_at_start_but_release_uses_current_canonical_surface() -> void:
	var state := _state({"player": [9, 6], "gallery_archer": [11, 6], "looter": [5, 2]})
	if state.is_empty(): return
	var raw: Dictionary = _content["skills"]["rt.skill.world_candidate_liuye_feidao"].to_dict()
	raw["startup_ticks"] = 50
	var skill: RtSkillDef = Skill.from_dict(raw, _content["rulesets"].values()[0])
	var started := Action.start_skill_deltas(state, "player", "gallery_archer", "moving_release", skill)
	state = _apply(state, started["deltas"])
	assert_eq(state["actors"]["player"]["action_aim_z"], 224)
	assert_eq(state["actors"]["player"]["action_aim_distance"], 2)
	var moving := Move.start_movement_deltas(state, "player", [10, 6])
	assert_false(moving.is_empty())
	state = _apply(state, moving["deltas"])
	state = _apply(state, [_delta("combat_tick", int(state["actors"]["player"]["move_finish_tick"]))])
	var completion := Move.complete_movement_deltas(state, "player")
	state = _apply(state, completion["deltas"])
	var active := Action.advance_phases(state, int(state["actors"]["player"]["action_start_tick"]) + 50)
	state = _apply(state, active["deltas"])
	var shot := Record.decode(String(state["projectiles"][0]), true)
	assert_false(shot.is_empty())
	assert_eq([shot["x"], shot["y"], shot["z0"], shot["dz"], shot["aim_distance"]], [10, 6, 224, 0, 2])
	assert_eq(state["actors"]["player"]["action_facing_x"], 1)
	# The record contains no live target lookup; target motion cannot bend this line.
	assert_false(shot.has("target_id"))
	assert_eq(Record.encode_height(shot), String(state["projectiles"][0]))


func test_policy_routes_to_legal_contact_and_clear_firing_cells_using_public_projection() -> void:
	var state := _state({"player": [9, 6], "gallery_archer": [10, 6], "looter": [5, 2]})
	if state.is_empty(): return
	var observation := Observe.observe(state, "player")
	observation["self_cards"]["prepared"] = []
	var before := StateHash.of(state)
	var action: Dictionary = Policy._choose_action(observation, "player", "assist")
	assert_eq(action.get("kind", ""), "move", "a neighboring high target cannot trap policy in rejected basics")
	if action.get("kind", "") == "move":
		assert_true(RtGridRules.can_walk_edge(state["board"], [9, 6], [action["x"], action["y"]]))
	assert_eq(StateHash.of(state), before)
	state = _state({}, WALL)
	observation = Observe.observe(state, "gallery_archer")
	action = Policy._choose_action(observation, "gallery_archer", "npc")
	assert_eq(action.get("kind", ""), "move", "the archer chooses a reachable firing lane instead of shooting through a wall")
	assert_false(Spatial.clear_shot(state["board"], [10, 4], [8, 4], "enemy", state["occupancy"], state["actors"]))
	assert_false(observation.has("rng_cursor"))
	assert_false(observation["self_cards"].has("draw"))
	var crossed_stair := false
	var reached_firing_cell := false
	for _segment in 20:
		observation = Observe.observe(state, "gallery_archer")
		action = Policy._choose_action(observation, "gallery_archer", "npc")
		if action.get("kind", "") == "play_prepared":
			var actor: Dictionary = state["actors"]["gallery_archer"]
			var origin := [int(actor["cell_x"]), int(actor["cell_y"])]
			assert_true(Spatial.clear_shot(state["board"], origin, [8, 4], "enemy", state["occupancy"], state["actors"]))
			var result := Step.step(state, [_command(state, "gallery_archer", "play_prepared", {
				"target_id": "player", "card_instance_id": action["card_instance_id"]})])
			assert_true(result.get("ok", false))
			assert_eq(result.get("diagnostics", []), [])
			if result.get("ok", false): assert_eq(result["state"]["actors"]["gallery_archer"]["action_phase"], "windup")
			reached_firing_cell = true
			break
		assert_eq(action.get("kind", ""), "move")
		if action.get("kind", "") != "move": break
		var actor: Dictionary = state["actors"]["gallery_archer"]
		var origin := [int(actor["cell_x"]), int(actor["cell_y"])]
		var destination := [int(action["x"]), int(action["y"])]
		assert_true(RtGridRules.can_walk_edge(state["board"], origin, destination))
		crossed_stair = crossed_stair or RtGridRules.height_at(state["board"], origin) != RtGridRules.height_at(state["board"], destination)
		state = _walk_segment(state, "gallery_archer", destination)
	assert_true(crossed_stair, "the blocked firing lane is reached through an authored stair")
	assert_true(reached_firing_cell, "the policy must reach an accepted clear ranged action, not just make one plausible move")
	state = _state({}, STAIRS)
	observation = Observe.observe(state, "gallery_archer")
	action = Policy._choose_action(observation, "gallery_archer", "npc")
	assert_eq(action.get("kind", ""), "play_prepared", "a clear descending shot keeps the archer on its gallery")
	assert_eq([state["actors"]["gallery_archer"]["cell_x"], state["actors"]["gallery_archer"]["cell_y"]], [10, 6])
	assert_eq(RtGridRules.height_at(state["board"], [10, 6]), 1)


func test_two_hengsao_copies_use_basic_windows_until_the_head_is_ready() -> void:
	var fixture := _content.duplicate(true)
	var deck_id := "rt.deck.escort_accounts_hall_hero_trial_v1"
	var raw: Dictionary = fixture["decks"][deck_id].to_dict()
	raw["cards"] = raw["cards"].slice(0, 2)
	var deck: RtDeckDef = Deck.from_dict(raw, fixture["rulesets"], fixture["skills"])
	assert_not_null(deck)
	if deck == null: return
	fixture["decks"][deck_id] = deck
	var state := _state({"player": [7, 6], "looter": [8, 6], "gallery_archer": [11, 6]}, STAIRS, fixture)
	if state.is_empty(): return
	var chosen: Array = state["actors"]["player"]["deck_state"]["prepared"].duplicate()
	assert_eq(chosen.size(), 2)
	var action: Dictionary = Policy._choose_action(Observe.observe(state, "player"), "player", "auto")
	assert_eq(action.get("kind", ""), "play_prepared")
	state = _deliver_choice(state, "player", action)
	state = _complete_foreground(state, "player")
	var skill_id := "rt.skill.world_candidate_hengsao_qianjun"
	assert_eq(Action.skill_cooldown_remaining(state["actors"]["player"], skill_id), 2)
	assert_eq(state["actors"]["player"]["deck_state"]["prepared"], [chosen[1]])
	for remaining in [2, 1]:
		var observation := Observe.observe(state, "player")
		action = Policy._choose_action(observation, "player", "auto")
		assert_eq(action.get("kind", ""), "basic_attack", "cooldown head must advance a legal actor window instead of retrying the card")
		assert_eq(Action.skill_cooldown_remaining(state["actors"]["player"], skill_id), remaining)
		if action.get("kind", "") != "basic_attack": return
		state = _deliver_choice(state, "player", action)
		state = _complete_foreground(state, "player")
	assert_eq(Action.skill_cooldown_remaining(state["actors"]["player"], skill_id), 0)
	action = Policy._choose_action(Observe.observe(state, "player"), "player", "auto")
	assert_eq(action.get("kind", ""), "play_prepared")
	assert_eq(action.get("card_instance_id", ""), chosen[1])
	state = _deliver_choice(state, "player", action)
	assert_eq(state["actors"]["player"]["action_phase"], "windup")
	assert_true(state["actors"]["player"]["deck_state"]["prepared"].is_empty())


func test_midflight_checkpoint_and_replay_preserve_height_and_reject_forged_extensions() -> void:
	var state := _state({}, STAIRS)
	if state.is_empty(): return
	state = _release(state, _content["skills"]["rt.skill.escort_gallery_bolt_trial_v1"], "gallery_archer", "player")
	var checkpoint := _checkpoint(state)
	var restored := Codec.decode_checkpoint(checkpoint, _content)
	assert_true(restored.get("ok", false))
	if not restored.get("ok", false): return
	assert_eq(StateHash.of(restored["state"]), StateHash.of(state))
	var begun := Codec.begin(state)
	assert_true(begun.get("ok", false))
	if not begun.get("ok", false): return
	var transcript: Dictionary = begun["transcript"]
	var events: Array = []
	for _tick in 24:
		var pre := state
		var result := Step.step(state, [])
		assert_true(result.get("ok", false))
		if not result.get("ok", false): return
		var appended := Codec.append_step(transcript, pre, [], result)
		assert_true(appended.get("ok", false), str(appended.get("diagnostic", "")))
		if not appended.get("ok", false): return
		transcript = appended["transcript"]
		events.append_array(result["events"])
		state = result["state"]
		if state["projectiles"].is_empty(): break
	var verified := Replay.verify(checkpoint, _content, transcript)
	assert_true(verified.get("ok", false), str(verified.get("diagnostic", "")))
	assert_true(state["projectiles"].is_empty())
	assert_true(_has_event(events, "projectile_contact"))
	assert_true(_has_event(events, "hit") or _has_event(events, "miss"), "geometry contact retains the existing deterministic accuracy gate")
	var malformed: Dictionary = restored["state"].duplicate(true)
	var fields := String(malformed["projectiles"][0]).split("|", false)
	fields[19] = "height_line_v2"
	malformed["projectiles"] = ["|".join(fields)]
	var forged := _checkpoint(malformed)
	assert_false(Codec.decode_checkpoint(forged, _content)["ok"])
	malformed = restored["state"].duplicate(true)
	malformed["board"]["elevation"]["blocker_top_rows"][4][9] = 1
	forged = _checkpoint(malformed)
	assert_false(Codec.decode_checkpoint(forged, _content)["ok"])
	for invalid_board: Variant in [[], "not a board", null]:
		malformed = restored["state"].duplicate(true)
		malformed["board"] = invalid_board
		assert_false(Codec.decode_checkpoint(_checkpoint(malformed), _content)["ok"], "a self-hashed malformed board must fail without a runtime error")
	malformed = restored["state"].duplicate(true)
	malformed["board"]["elevation"] = []
	assert_false(Codec.decode_checkpoint(_checkpoint(malformed), _content)["ok"])


func test_projectile_codec_versions_are_explicit_and_numeric_extensions_fail_closed() -> void:
	var state := _release(_state(), _content["skills"]["rt.skill.world_candidate_liuye_feidao"], "player", "gallery_archer")
	if state.is_empty() or state["projectiles"].is_empty(): return
	var encoded := String(state["projectiles"][0])
	var decoded := Record.decode(encoded, true)
	assert_false(decoded.is_empty())
	assert_true(Record.decode(encoded, false).is_empty())
	var fields := encoded.split("|", false)
	for length in [13, 14, 15, 16, 17, 18, 19]:
		var legacy := "|".join(fields.slice(0, length))
		assert_false(Record.decode(legacy, false).is_empty())
		assert_true(Record.decode(legacy, true).is_empty())
	for index: int in [20, 21, 22, 23]:
		var bad := fields.duplicate()
		bad[index] = "1.5"
		assert_true(Record.decode("|".join(bad), true).is_empty())
	var zero := fields.duplicate()
	zero[22] = "0"
	assert_true(Record.decode("|".join(zero), true).is_empty())
	assert_eq(Record.encode_height(decoded), encoded)


func _state(placements: Dictionary = {}, scenario_id: String = STAIRS, fixture_content: Dictionary = {}) -> Dictionary:
	var content: Dictionary = _content if fixture_content.is_empty() else fixture_content
	if content.is_empty(): return {}
	var raw: Dictionary = content["scenarios"][scenario_id].to_dict()
	for unit: Dictionary in raw["units"]:
		unit["control_mode"] = "manual"
		if placements.has(unit["unit_id"]): unit["cell"] = placements[unit["unit_id"]]
	var value: Variant = Factory.begin_with_scenario(content, raw, "rt.battle.height_combat_test", 2812)
	assert_typeof(value, TYPE_DICTIONARY)
	if not value is Dictionary: return {}
	var state: Dictionary = value
	var commands: Array = []
	for actor_id: String in state["draft_pending_actors"]:
		var candidates: Array = state["actors"][actor_id]["deck_state"]["candidates"]
		commands.append(_command(state, actor_id, "draft_commit", {"card_instance_ids": candidates.slice(0, 3)}))
	var result := Step.step(state, commands)
	assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
	return result["state"] if result.get("ok", false) else {}


func _walk_segment(state: Dictionary, actor_id: String, destination: Array) -> Dictionary:
	var result := Step.step(state, [_command(state, actor_id, "move", {"cell": destination})])
	assert_true(result.get("ok", false))
	assert_eq(result.get("diagnostics", []), [])
	if not result.get("ok", false): return state
	state = result["state"]
	for _tick in 80:
		if not bool(state["actors"][actor_id]["is_moving"]): break
		result = Step.step(state, [])
		assert_true(result.get("ok", false))
		if not result.get("ok", false): return state
		state = result["state"]
	assert_false(state["actors"][actor_id]["is_moving"])
	assert_eq([state["actors"][actor_id]["cell_x"], state["actors"][actor_id]["cell_y"]], destination)
	return state


func _deliver_choice(state: Dictionary, actor_id: String, choice: Dictionary) -> Dictionary:
	var payload := {"target_id": String(choice.get("target_id", ""))}
	if choice.has("card_instance_id"): payload["card_instance_id"] = choice["card_instance_id"]
	var result := Step.step(state, [_command(state, actor_id, String(choice.get("kind", "")), payload)])
	assert_true(result.get("ok", false))
	assert_eq(result.get("diagnostics", []), [])
	return result["state"] if result.get("ok", false) else state


func _complete_foreground(state: Dictionary, actor_id: String) -> Dictionary:
	for _tick in 100:
		if String(state["actors"][actor_id]["action_phase"]) == "idle": break
		var result := Step.step(state, [])
		assert_true(result.get("ok", false))
		if not result.get("ok", false): return state
		state = result["state"]
	assert_eq(state["actors"][actor_id]["action_phase"], "idle")
	return state


func _release(state: Dictionary, skill: RtSkillDef, owner: String, target: String) -> Dictionary:
	if state.is_empty(): return {}
	var started := Action.start_skill_deltas(state, owner, target, "height_release", skill)
	assert_false(started["deltas"].is_empty(), String(started.get("diagnostic", "")))
	if started["deltas"].is_empty(): return {}
	state = _apply(state, started["deltas"])
	var release_tick := int(state["actors"][owner]["action_start_tick"]) + int(state["actors"][owner]["action_windup_ticks"])
	state = _apply(state, Action.advance_phases(state, release_tick)["deltas"])
	state = _apply(state, [_delta("combat_tick", release_tick)])
	return state


func _drain(state: Dictionary) -> Dictionary:
	var events: Array = []
	for index in 32:
		var tick := int(state["combat_tick"]) + 1
		var result := Hit.resolve_tick(state, tick, false)
		assert_true(result.get("ok", false))
		if not result.get("ok", false): break
		state = _apply(result["state"], [_delta("combat_tick", tick)])
		events.append_array(result["events"])
		if state["projectiles"].is_empty(): break
	assert_true(state["projectiles"].is_empty())
	return {"state": state, "events": events}


func _apply(state: Dictionary, deltas: Array) -> Dictionary:
	var value: Variant = Reducer.apply(state, deltas)
	assert_typeof(value, TYPE_DICTIONARY)
	return value if value is Dictionary else {}


func _checkpoint(state: Dictionary) -> String:
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured.get("ok", false), str(captured.get("diagnostic", "")))
	if not captured.get("ok", false): return ""
	var encoded := Codec.encode_checkpoint(captured["checkpoint"])
	assert_false(encoded.is_empty())
	return encoded


func _delta(path: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": "set", "value": value,
		"source_system": "combat_rt_lab", "reason": "height test fixture"})


func _command(state: Dictionary, actor: String, kind: String, payload: Dictionary) -> Dictionary:
	var seq := int(state["actors"][actor]["last_command_seq"]) + 1
	return {"schema_version": 1, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "height_%s_%d" % [actor, seq], "actor_id": actor,
		"source": "manual", "kind": kind, "payload": payload}


func _targets(events: Array) -> Array[String]:
	var targets: Array[String] = []
	for event: Dictionary in events:
		if event.get("kind", "") in ["hit", "miss"] and event.get("attacker_id", "") == "player":
			targets.append(String(event["target_id"]))
	targets.sort()
	return targets


func _has_event(events: Array, kind: String) -> bool:
	for event: Dictionary in events:
		if event.get("kind", "") == kind: return true
	return false


func _small_board() -> Dictionary:
	return {"width": 6, "height": 3, "terrain": ["......", "......", "......"],
		"elevation": {"policy": "h0_h1_stairs_v1", "height_rows": [[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]],
		"blocker_top_rows": [[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]], "stair_links": []}}


func _shot(x: int, y: int, z0: int, dz: int, distance: int) -> Dictionary:
	return {"x": x, "y": y, "dx": 1, "dy": 0, "z0": z0, "dz": dz,
		"aim_distance": distance, "travelled": 0, "owner_id": "owner", "owner_side": "player"}
