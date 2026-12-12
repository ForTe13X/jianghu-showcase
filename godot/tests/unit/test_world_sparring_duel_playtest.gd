extends GutTest
## Detached B01 duel content exercises both source loadouts without changing the closed demo bundle.

const CANDIDATE_DIR := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1"
const CLOSED_CONTENT_DIR := "res://labs/combat_rt_lab/data/rt18_causeway_demo_v2"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")


func test_detached_baseline_and_control_duels_load_exact_source_decks_and_tuning() -> void:
	var content: Variant = ContentLoader.load_directory(CANDIDATE_DIR)
	assert_not_null(content, "the detached B01 candidate bundle must pass the production loader")
	if content == null:
		return
	var closed_content: Variant = ContentLoader.load_directory(CLOSED_CONTENT_DIR)
	assert_not_null(closed_content)
	if closed_content == null:
		return
	assert_eq(content["content_hash"], ContentLoader.load_directory(CANDIDATE_DIR)["content_hash"])
	assert_false(content["skills"].has("rt.skill.causeway_bolt"))
	assert_false(closed_content["skills"].has("rt.skill.world_candidate_hengsao_qianjun"),
		"candidate skills must stay outside the closed Causeway content bundle")
	var ruleset: RtRulesetDef = content["rulesets"]["rt.ruleset.b01_world_duel_playtest_v1"]
	assert_eq(ruleset.schema_version, 8)
	assert_eq(ruleset.deck_size, 8, "the shared ruleset maximum fits Chen Yu's selected two-copy deck")
	assert_eq(ruleset.legacy_turn_ticks, 30,
		"source Qi regeneration follows the owner-selected 30 RT tick legacy-turn mapping")
	assert_eq(ruleset.draft_offer_size, 5)
	assert_true(ruleset.enabled_effect_kinds.has("shield_on_hit"),
		"both exact duel loadouts carry the source tiebushan profile")

	for scenario_id: String in [
		"rt.scenario.b01_world_duel_baseline_timing",
		"rt.scenario.b01_world_duel_baseline_hold_timing",
		"rt.scenario.b01_world_duel_projection_b_timing",
		"rt.scenario.b01_world_duel_control_timing",
		"rt.scenario.b01_world_duel_control_hold",
	]:
		var state_value: Variant = BattleFactory.begin(content, scenario_id,
			"rt.battle.%s" % scenario_id.trim_prefix("rt.scenario."), 71004)
		assert_typeof(state_value, TYPE_DICTIONARY)
		if typeof(state_value) != TYPE_DICTIONARY:
			continue
		var state: Dictionary = state_value
		var expected_terrain := ["##.", "E..", "##."] if scenario_id == \
			"rt.scenario.b01_world_duel_projection_b_timing" else ["#..", "E..", "#.."]
		assert_eq(state["board"], {"width": 3, "height": 3, "terrain": expected_terrain,
			"tile_metadata": {"traversal_costs": [], "cover_cells": []}})
		var player: Dictionary = state["actors"]["world_player"]
		var rival: Dictionary = state["actors"]["rival"]
		var expected_player_cell := [1, 1] if scenario_id in [
			"rt.scenario.b01_world_duel_baseline_hold_timing",
			"rt.scenario.b01_world_duel_control_hold",
		] else [0, 1]
		assert_eq([player["cell_x"], player["cell_y"]], expected_player_cell)
		assert_eq([rival["cell_x"], rival["cell_y"]], [2, 1])
		if scenario_id in ["rt.scenario.b01_world_duel_baseline_hold_timing",
				"rt.scenario.b01_world_duel_control_hold"]:
			assert_eq(rival["control_mode"], "manual",
				"the controlled target-hold case leaves the rival at its authored adjacent cell")
		assert_eq(player["stats"]["poise"], 40)
		assert_eq(rival["stats"]["poise"], 35)
		assert_eq(player["passive_charges_remaining"], 3)
		assert_eq(rival["passive_charges_remaining"], 3)
		assert_eq(int(player.get("qi_regen_per_legacy_turn", -1)), 6,
			"the exact detached Chen Yu participant keeps his source 6 Qi per turn")
		assert_eq(int(rival.get("qi_regen_per_legacy_turn", -1)), 5,
			"the exact detached rival keeps his source 5 Qi per turn")
		assert_eq(player["deck_state"]["all_instances"].size(), 8)
		assert_eq(player["deck_state"]["candidates"].size(), 5)
		assert_eq(rival["deck_state"]["all_instances"].size(), 4)
		assert_eq(rival["deck_state"]["candidates"].size(), 4,
			"the rival gets its four source-backed instances, with no invented cards")
		assert_eq(rival["deck_state"]["draw"], [])


func test_exact_duel_source_qi_regenerates_on_tick_30_without_rng_changes() -> void:
	var content: Variant = ContentLoader.load_directory(CANDIDATE_DIR)
	assert_not_null(content)
	if content == null:
		return
	var begun: Variant = BattleFactory.begin(content,
		"rt.scenario.b01_world_duel_baseline_hold_timing",
		"rt.battle.b01_source_qi_regeneration", 71000)
	assert_typeof(begun, TYPE_DICTIONARY)
	if typeof(begun) != TYPE_DICTIONARY:
		return
	var state: Dictionary = begun
	state["phase"] = "action"
	state["draft_pending_actors"] = []
	state["combat_tick"] = 30
	state["next_draft_tick"] = 600
	for actor_id in ["world_player", "rival"]:
		state["actors"][actor_id]["control_mode"] = "manual"
		state["actors"][actor_id]["stats"]["qi"] = 10
	var rng_before := _candidate_rng_cursors(state)
	var result: Dictionary = BattleStep.step(state, [])
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	if not bool(result.get("ok", false)):
		return
	state = result["state"]
	assert_eq(int(state["combat_tick"]), 31)
	assert_eq(int(state["actors"]["world_player"]["stats"]["qi"]), 16)
	assert_eq(int(state["actors"]["rival"]["stats"]["qi"]), 15)
	var player_regen := _find_candidate_event(result["events"], "qi_regenerated", "world_player")
	var rival_regen := _find_candidate_event(result["events"], "qi_regenerated", "rival")
	assert_eq(int(player_regen.get("tick", -1)), 30)
	assert_eq(int(player_regen.get("amount", -1)), 6)
	assert_eq(int(rival_regen.get("tick", -1)), 30)
	assert_eq(int(rival_regen.get("amount", -1)), 5)
	assert_eq(String(player_regen.get("source", "")), "legacy_turn_source_candidate_v1")
	assert_eq(_candidate_rng_cursors(state), rng_before,
		"the exact-pair source-turn mapping does not advance any RT RNG stream")


func test_projection_b_routes_through_one_center_contact_cell() -> void:
	var content: Variant = ContentLoader.load_directory(CANDIDATE_DIR)
	assert_not_null(content)
	if content == null:
		return
	var begun: Variant = BattleFactory.begin(content,
		"rt.scenario.b01_world_duel_projection_b_timing",
		"rt.battle.b01_world_duel_projection_b_timing", 71000)
	assert_typeof(begun, TYPE_DICTIONARY)
	if typeof(begun) != TYPE_DICTIONARY:
		return
	var state: Dictionary = begun
	assert_eq(state["board"]["terrain"], ["##.", "E..", "##."])
	assert_eq([state["actors"]["world_player"]["cell_x"],
		state["actors"]["world_player"]["cell_y"]], [0, 1])
	assert_eq([state["actors"]["rival"]["cell_x"],
		state["actors"]["rival"]["cell_y"]], [2, 1])
	var player_cards: Array = state["actors"]["world_player"]["deck_state"]["candidates"]
	var rival_cards: Array = state["actors"]["rival"]["deck_state"]["candidates"]
	var drafted: Dictionary = BattleStep.step(state, [
		_draft_command(String(state["battle_id"]), "world_player", String(player_cards[0]),
			"b01_projection_b_player_draft"),
		_draft_command(String(state["battle_id"]), "rival", String(rival_cards[0]),
			"b01_projection_b_rival_draft"),
	])
	assert_true(drafted.get("ok", false), str(drafted.get("diagnostics", [])))
	if not drafted.get("ok", false):
		return
	state = drafted["state"]
	var move_tick := int(state["combat_tick"])
	var move_result: Dictionary = BattleStep.step(state, [_move_command(state,
		"world_player", [1, 1], "b01_projection_b_enter_throat")])
	assert_true(move_result.get("ok", false), str(move_result.get("diagnostics", [])))
	if not move_result.get("ok", false):
		return
	state = move_result["state"]
	assert_true(bool(state["actors"]["world_player"]["is_moving"]))
	assert_eq(int(state["actors"]["world_player"]["move_finish_tick"]),
		move_tick + int(state["move_ticks_per_cell"]))
	for _tick_index in range(int(state["move_ticks_per_cell"]) + 1):
		if not bool(state["actors"]["world_player"]["is_moving"]):
			break
		var advanced: Dictionary = BattleStep.step(state, [])
		assert_true(advanced.get("ok", false), str(advanced.get("diagnostics", [])))
		if not advanced.get("ok", false):
			return
		state = advanced["state"]
	assert_eq([state["actors"]["world_player"]["cell_x"],
		state["actors"]["world_player"]["cell_y"]], [1, 1],
		"the projected source approach reaches the center throat")
	var blocked_route: Dictionary = BattleStep.step(state, [_move_command(state,
		"world_player", [1, 0], "b01_projection_b_top_flank")])
	assert_true(blocked_route.get("ok", false), str(blocked_route.get("diagnostics", [])))
	assert_false(bool(blocked_route["state"]["actors"]["world_player"]["is_moving"]),
		"candidate B's added wall closes the upper flank")
	assert_eq([blocked_route["state"]["actors"]["world_player"]["cell_x"],
		blocked_route["state"]["actors"]["world_player"]["cell_y"]], [1, 1])


func test_sweep_contact_uses_the_projected_center_approach_in_both_alley_candidates() -> void:
	var content: Variant = ContentLoader.load_directory(CANDIDATE_DIR)
	assert_not_null(content)
	if content == null:
		return
	var hengsao: RtSkillDef = content["skills"]["rt.skill.world_candidate_hengsao_qianjun"]
	assert_eq(hengsao.shape, "adjacent_all")
	assert_eq(hengsao.range_cells, 1)
	var cases: Array[Dictionary] = [
		{"scenario": "rt.scenario.b01_world_duel_baseline_hold_timing",
			"start_at_center": true, "terrain": ["#..", "E..", "#.."]},
		{"scenario": "rt.scenario.b01_world_duel_projection_b_timing",
			"start_at_center": false, "terrain": ["##.", "E..", "##."]},
	]
	for case: Dictionary in cases:
		var begun: Variant = BattleFactory.begin(content, String(case["scenario"]),
			"rt.battle.b01_sweep_contact_projection_review_71000", 71000)
		assert_typeof(begun, TYPE_DICTIONARY)
		if typeof(begun) != TYPE_DICTIONARY:
			continue
		var state: Dictionary = begun
		assert_eq(state["board"]["terrain"], case["terrain"])
		var player_before: Dictionary = state["actors"]["world_player"]
		var rival_before: Dictionary = state["actors"]["rival"]
		var player_card_id := ""
		for card_id_value in player_before["deck_state"]["candidates"]:
			var card_id := String(card_id_value)
			if String(player_before["deck_state"]["skill_by_instance"][card_id]) == hengsao.id:
				player_card_id = card_id
				break
		assert_false(player_card_id.is_empty(), "the selected seed must offer the source-core Hengsao card")
		if player_card_id.is_empty():
			continue
		var rival_card_id := String(rival_before["deck_state"]["candidates"][0])
		var draft_result: Dictionary = BattleStep.step(state, [
			_draft_command(String(state["battle_id"]), "world_player", player_card_id,
				"b01_contact_player_draft"),
			_draft_command(String(state["battle_id"]), "rival", rival_card_id,
				"b01_contact_rival_draft"),
		])
		assert_true(draft_result.get("ok", false), str(draft_result.get("diagnostics", [])))
		if not draft_result.get("ok", false):
			continue
		state = draft_result["state"]
		if bool(case["start_at_center"]):
			state = _move_and_wait(state, "world_player", [0, 1], "b01_contact_projected_start")
			if state.is_empty():
				continue
		assert_eq([state["actors"]["world_player"]["cell_x"],
			state["actors"]["world_player"]["cell_y"]], [0, 1])
		assert_eq([state["actors"]["rival"]["cell_x"],
			state["actors"]["rival"]["cell_y"]], [2, 1])
		var too_far := ActionRules.start_skill_deltas(state, "world_player", "rival",
			"b01_sweep_out_of_range", hengsao)
		assert_true(too_far.get("deltas", []).is_empty(),
			"the range-1 sweep must not start across the two-cell projected opening")
		assert_eq(too_far.get("diagnostic"), "attack target outside locked cardinal range")
		state = _move_and_wait(state, "world_player", [1, 1], "b01_contact_center_throat")
		if state.is_empty():
			continue
		assert_eq([state["actors"]["world_player"]["cell_x"],
			state["actors"]["world_player"]["cell_y"]], [1, 1])
		assert_eq([state["actors"]["rival"]["cell_x"],
			state["actors"]["rival"]["cell_y"]], [2, 1])
		var contact_start := ActionRules.start_skill_deltas(state, "world_player", "rival",
			"b01_sweep_in_range", hengsao)
		assert_false(contact_start.get("deltas", []).is_empty(),
			"both projections must allow the sweep after the player reaches the center contact cell")
		var start_tick := int(state["combat_tick"])
		var play_result: Dictionary = BattleStep.step(state, [{
			"schema_version": 1, "battle_id": String(state["battle_id"]),
			"delivery_tick": start_tick,
			"seq": int(state["actors"]["world_player"]["last_command_seq"]) + 1,
			"request_id": "b01_sweep_contact_%s" % String(case["scenario"]).get_slice(".", -1),
			"actor_id": "world_player", "source": "manual", "kind": "play_prepared",
			"payload": {"card_instance_id": player_card_id, "target_id": "rival"},
		}])
		assert_true(play_result.get("ok", false), str(play_result.get("diagnostics", [])))
		if not play_result.get("ok", false):
			continue
		state = play_result["state"]
		assert_eq(String(state["actors"]["world_player"]["action_shape"]), "adjacent_all")
		assert_eq(int(state["actors"]["world_player"]["action_range"]), 1)
		var contact_events: Array[Dictionary] = []
		for _tick_index in range(hengsao.startup_ticks + hengsao.active_ticks + 1):
			var step_result: Dictionary = BattleStep.step(state, [])
			assert_true(step_result.get("ok", false), str(step_result.get("diagnostics", [])))
			if not step_result.get("ok", false):
				break
			state = step_result["state"]
			for event: Dictionary in step_result.get("events", []):
				if String(event.get("kind", "")) in ["hit", "miss"] \
						and String(event.get("source", "")) == "melee":
					contact_events.append(event)
			if not contact_events.is_empty():
				break
		assert_eq(contact_events.size(), 1,
			"the exact 1v1 produces one area-shape contact at the active phase")
		if contact_events.size() != 1:
			continue
		var contact_event: Dictionary = contact_events[0]
		assert_eq(String(contact_event.get("attacker_id", "")), "world_player")
		assert_eq(String(contact_event.get("target_id", "")), "rival")
		assert_eq(int(contact_event.get("tick", -1)), start_tick + hengsao.startup_ticks)
		assert_eq([state["actors"]["world_player"]["cell_x"],
			state["actors"]["world_player"]["cell_y"]], [1, 1])
		assert_eq([state["actors"]["rival"]["cell_x"],
			state["actors"]["rival"]["cell_y"]], [2, 1])


func test_liuye_projectile_crosses_the_two_cell_opening_in_both_alley_candidates() -> void:
	var content: Variant = ContentLoader.load_directory(CANDIDATE_DIR)
	assert_not_null(content)
	if content == null:
		return
	var liuye: RtSkillDef = content["skills"]["rt.skill.world_candidate_liuye_feidao"]
	assert_eq(liuye.shape, "line_projectile")
	assert_eq(liuye.range_cells, 3)
	var cases: Array[Dictionary] = [
		{"scenario": "rt.scenario.b01_world_duel_baseline_hold_timing",
			"start_at_center": true, "terrain": ["#..", "E..", "#.."]},
		{"scenario": "rt.scenario.b01_world_duel_projection_b_timing",
			"start_at_center": false, "terrain": ["##.", "E..", "##."]},
	]
	for case: Dictionary in cases:
		var found := _find_offered_skill_state(content, {
			"scenario": String(case["scenario"]), "actor": "world_player", "skill": liuye.id,
		})
		assert_false(found.is_empty(), "the exact source deck must offer a Liuye instance")
		if found.is_empty():
			continue
		var state: Dictionary = found["state"]
		assert_eq(state["board"]["terrain"], case["terrain"])
		var player_before: Dictionary = state["actors"]["world_player"]
		var rival_before: Dictionary = state["actors"]["rival"]
		var rival_card_id := String(rival_before["deck_state"]["candidates"][0])
		var player_card_id := String(found["card_instance_id"])
		var draft_result: Dictionary = BattleStep.step(state, [
			_draft_command(String(state["battle_id"]), "world_player", player_card_id,
				"b01_liuye_player_draft"),
			_draft_command(String(state["battle_id"]), "rival", rival_card_id,
				"b01_liuye_rival_draft"),
		])
		assert_true(draft_result.get("ok", false), str(draft_result.get("diagnostics", [])))
		if not draft_result.get("ok", false):
			continue
		state = draft_result["state"]
		if bool(case["start_at_center"]):
			state = _move_and_wait(state, "world_player", [0, 1], "b01_liuye_projected_start")
			if state.is_empty():
				continue
		assert_eq([state["actors"]["world_player"]["cell_x"],
			state["actors"]["world_player"]["cell_y"]], [0, 1])
		assert_eq([state["actors"]["rival"]["cell_x"],
			state["actors"]["rival"]["cell_y"]], [2, 1])
		var in_range := ActionRules.start_skill_deltas(state, "world_player", "rival",
			"b01_liuye_opening_range", liuye)
		assert_false(in_range.get("deltas", []).is_empty(),
			"the owner-selected range-3 profile must start across the two-cell opening")
		var start_tick := int(state["combat_tick"])
		var play_result: Dictionary = BattleStep.step(state, [{
			"schema_version": 1, "battle_id": String(state["battle_id"]),
			"delivery_tick": start_tick,
			"seq": int(state["actors"]["world_player"]["last_command_seq"]) + 1,
			"request_id": "b01_liuye_opening_%s" % String(case["scenario"]).get_slice(".", -1),
			"actor_id": "world_player", "source": "manual", "kind": "play_prepared",
			"payload": {"card_instance_id": player_card_id, "target_id": "rival"},
		}])
		assert_true(play_result.get("ok", false), str(play_result.get("diagnostics", [])))
		if not play_result.get("ok", false):
			continue
		state = play_result["state"]
		assert_eq(String(state["actors"]["world_player"]["action_shape"]), "line_projectile")
		assert_eq(int(state["actors"]["world_player"]["action_range"]), 3)
		var projectile_spawn: Dictionary = {}
		var projectile_contact: Dictionary = {}
		var contact_resolution: Dictionary = {}
		for _tick_index in range(liuye.startup_ticks + liuye.range_cells + 4):
			var step_result: Dictionary = BattleStep.step(state, [])
			assert_true(step_result.get("ok", false), str(step_result.get("diagnostics", [])))
			if not step_result.get("ok", false):
				break
			state = step_result["state"]
			for event: Dictionary in step_result.get("events", []):
				match String(event.get("kind", "")):
					"projectile_spawned":
						projectile_spawn = event
					"projectile_contact":
						projectile_contact = event
					"hit", "miss":
						if String(event.get("source", "")) == "projectile":
							contact_resolution = event
			if not projectile_contact.is_empty():
				break
		assert_false(projectile_spawn.is_empty(), "Liuye releases only at the active phase")
		assert_false(projectile_contact.is_empty(), "the central projectile lane must reach the rival")
		assert_false(contact_resolution.is_empty(), "projectile contact must resolve one hit or miss")
		if projectile_contact.is_empty() or contact_resolution.is_empty():
			continue
		assert_eq(String(projectile_contact.get("target_id", "")), "rival")
		assert_eq(String(contact_resolution.get("attacker_id", "")), "world_player")
		assert_eq(String(contact_resolution.get("target_id", "")), "rival")
		assert_eq(String(contact_resolution.get("source", "")), "projectile")
		assert_true(int(projectile_contact.get("tick", -1)) >= int(projectile_spawn.get("tick", -1)))
		assert_true(int(projectile_contact.get("tick", -1)) <= int(projectile_spawn.get("tick", -1)) + 3,
			"a two-cell straight lane resolves shortly after the candidate projectile releases")


func test_control_hold_leiyin_lands_and_applies_the_selected_stun() -> void:
	var content: Variant = ContentLoader.load_directory(CANDIDATE_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state_value: Variant = BattleFactory.begin(content,
		"rt.scenario.b01_world_duel_control_hold",
		"rt.battle.b01_world_duel_control_hold", 71000)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = state_value
	var player_before: Dictionary = state["actors"]["world_player"]
	var rival_before: Dictionary = state["actors"]["rival"]
	assert_eq([player_before["cell_x"], player_before["cell_y"]], [1, 1])
	assert_eq([rival_before["cell_x"], rival_before["cell_y"]], [2, 1])
	assert_eq(String(rival_before["control_mode"]), "manual")
	var leiyin_card_id := ""
	for candidate_id_value in player_before["deck_state"]["candidates"]:
		var candidate_id := String(candidate_id_value)
		if String(player_before["deck_state"]["skill_by_instance"][candidate_id]) == \
				"rt.skill.world_candidate_leiyin_quan":
			leiyin_card_id = candidate_id
			break
	assert_false(leiyin_card_id.is_empty(), "the deterministic opening must offer a source-backed Leiyin copy")
	if leiyin_card_id.is_empty():
		return
	var battle_id := str(state["battle_id"])
	var draft_result := BattleStep.step(state, [
		{"schema_version": 1, "battle_id": battle_id, "delivery_tick": 0, "seq": 0,
			"request_id": "b01_hold_player_draft", "actor_id": "world_player", "source": "manual",
			"kind": "draft_commit", "payload": {"card_instance_ids": [leiyin_card_id]}},
		{"schema_version": 1, "battle_id": battle_id, "delivery_tick": 0, "seq": 0,
			"request_id": "b01_hold_rival_draft", "actor_id": "rival", "source": "npc",
			"kind": "draft_commit", "payload": {
				"card_instance_ids": rival_before["deck_state"]["candidates"].slice(0, 3)}}
	])
	assert_true(draft_result.get("ok", false), str(draft_result.get("diagnostics", [])))
	if not draft_result.get("ok", false):
		return
	state = draft_result["state"]
	assert_eq(String(state["phase"]), "action")
	assert_eq(state["actors"]["world_player"]["deck_state"]["prepared"], [leiyin_card_id])
	var hit_cursor_before := String(state["actors"]["world_player"]["hit_rng_cursor"])
	var effect_cursor_before := String(state["actors"]["world_player"]["effect_rng_cursor"])
	var play_result := BattleStep.step(state, [{"schema_version": 1, "battle_id": battle_id,
		"delivery_tick": int(state["combat_tick"]), "seq": 1,
		"request_id": "b01_hold_leiyin", "actor_id": "world_player", "source": "manual",
		"kind": "play_prepared", "payload": {"card_instance_id": leiyin_card_id, "target_id": "rival"}}])
	assert_true(play_result.get("ok", false), str(play_result.get("diagnostics", [])))
	if not play_result.get("ok", false):
		return
	state = play_result["state"]
	var contact_events: Array[Dictionary] = []
	for _tick_index in 24:
		var step_result: Dictionary = BattleStep.step(state, [])
		assert_true(step_result.get("ok", false), str(step_result.get("diagnostics", [])))
		if not step_result.get("ok", false):
			return
		state = step_result["state"]
		for event: Dictionary in step_result.get("events", []):
			if ["hit", "miss", "skill_effect_resolved", "hard_cc_started"].has(
					String(event.get("kind", ""))):
				contact_events.append(event)
		if String(state["actors"]["rival"]["action_phase"]) == "hard_cc":
			break
	var hit_event: Dictionary = {}
	var stun_event: Dictionary = {}
	var control_event: Dictionary = {}
	for event: Dictionary in contact_events:
		match String(event.get("kind", "")):
			"hit":
				hit_event = event
			"skill_effect_resolved":
				stun_event = event
			"hard_cc_started":
				control_event = event
	assert_eq(String(hit_event.get("kind", "")), "hit")
	assert_eq(int(hit_event.get("hit_chance_bp", -1)), 9800)
	assert_eq(int(hit_event.get("roll", -1)), 4938,
		"the selected world seed must replay the actor-local legacy hit stream")
	assert_eq(int(hit_event.get("shield_absorbed", -1)), 6)
	assert_eq(int(hit_event.get("poise_damage", -1)), 2)
	assert_eq(String(stun_event.get("effect_kind", "")), "stun")
	assert_true(bool(stun_event.get("applied", false)))
	assert_eq(int(stun_event.get("chance_bp", -1)), 9500)
	assert_eq(String(control_event.get("control", "")), "hard_cc")
	assert_eq(int(control_event.get("duration_ticks", -1)), 60)
	var rival_after: Dictionary = state["actors"]["rival"]
	assert_eq(String(rival_after["action_phase"]), "hard_cc")
	assert_eq(int(rival_after["hard_cc_until_tick"]), int(control_event["tick"]) + 60)
	assert_eq(int(rival_after["stats"]["hp"]), 135,
		"Tie Bu Shan absorbs the six damage points while the hit still deals poise and control")
	assert_eq(int(rival_after["stats"]["poise"]), 33)
	assert_ne(String(state["actors"]["world_player"]["hit_rng_cursor"]), hit_cursor_before)
	assert_ne(String(state["actors"]["world_player"]["effect_rng_cursor"]), effect_cursor_before)


func test_real_beiming_speed_moves_leiyin_contact_without_changing_rng_result() -> void:
	var content: Variant = ContentLoader.load_directory(CANDIDATE_DIR)
	assert_not_null(content)
	if content == null:
		return
	var world_state: Dictionary = SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var item_defs: Dictionary = SkeletonGameState.load_item_defs()
	world_state["inventory"]["owned"]["item.manual.fugu_zhang_pu"] = 1
	world_state = Reducer.apply(world_state,
		LtLootLedger.learn(world_state, item_defs["item.manual.fugu_zhang_pu"])) as Dictionary
	world_state = SkeletonGameState.set_loadout(world_state, "npc.qinghe.chen_yu.control")
	world_state["inventory"]["owned"]["item.accessory.beiming_pei"] = 1
	var equip_deltas: Variant = LtLootLedger.equip(world_state,
		item_defs["item.accessory.beiming_pei"], "accessory")
	assert_not_null(equip_deltas)
	if equip_deltas == null:
		return
	world_state = Reducer.apply(world_state, equip_deltas) as Dictionary
	var source_hash := StateHash.of(world_state)
	var source_content: Dictionary = ContentLoader.load_directory(CLOSED_CONTENT_DIR)
	var mapped := WorldSparringMapper.inspect(world_state, BattleAssembler.load_libs(), item_defs,
		String(source_content["content_hash"]))
	var beiming_speed := int(mapped["setup_preview"]["rt_actor_stat_preview"]["speed"])
	assert_false(mapped["ok"], "the speed probe must not promote the blocked mapper")
	assert_eq(beiming_speed, 11)
	assert_eq(StateHash.of(world_state), source_hash,
		"real accessory inspection must leave canonical world state unchanged")

	var control := _run_core_contact_action(content, "rt.scenario.b01_world_duel_control_hold",
		"rt.skill.world_candidate_leiyin_quan", "control")
	var beiming := _run_core_contact_action(content, "rt.scenario.b01_world_duel_control_hold",
		"rt.skill.world_candidate_leiyin_quan", "control", beiming_speed)
	assert_false(control.is_empty())
	assert_false(beiming.is_empty())
	if control.is_empty() or beiming.is_empty():
		return
	assert_eq(control["action_profile"], [14, 2, 17])
	assert_eq(beiming["initial_state"]["actors"]["world_player"]["stats"]["speed"], 11)
	assert_eq(beiming["action_profile"], [18, 3, 21])
	var control_start := _first_event_of_kind(control["events"], "action_started")
	var beiming_start := _first_event_of_kind(beiming["events"], "action_started")
	var control_hit := _first_event_of_kind(control["events"], "hit")
	var beiming_hit := _first_event_of_kind(beiming["events"], "hit")
	var beiming_effect := _first_event_of_kind(beiming["events"], "skill_effect_resolved")
	var beiming_control := _first_event_of_kind(beiming["events"], "hard_cc_started")
	assert_false(control_start.is_empty())
	assert_false(beiming_start.is_empty())
	assert_eq(int(control_hit.get("tick", -1)) - int(control_start.get("start_tick", -1)), 14)
	assert_eq(int(beiming_hit.get("tick", -1)) - int(beiming_start.get("start_tick", -1)), 18,
		"the speed-11 Leiyin contact follows its scaled startup boundary")
	assert_eq(int(control_hit.get("roll", -1)), int(beiming_hit.get("roll", -2)),
		"changing only source speed must preserve the selected first-hit RNG result")
	assert_eq(int(control_hit.get("poise_damage", -1)), 2)
	assert_eq(int(beiming_hit.get("poise_damage", -1)), 2)
	assert_true(bool(beiming_effect.get("applied", false)))
	assert_eq(int(beiming_control.get("duration_ticks", -1)), 60)
	assert_eq(String(beiming["final_state"]["actors"]["rival"]["action_phase"]), "hard_cc")
	assert_eq(int(beiming["final_state"]["actors"]["rival"]["stats"]["hp"]), 135)
	assert_eq(String(control["final_state"]["actors"]["world_player"]["hit_rng_cursor"]),
		String(beiming["final_state"]["actors"]["world_player"]["hit_rng_cursor"]))
	assert_eq(String(control["final_state"]["actors"]["world_player"]["effect_rng_cursor"]),
		String(beiming["final_state"]["actors"]["world_player"]["effect_rng_cursor"]))
	assert_eq(StateHash.of(world_state), source_hash)


func test_control_hold_hantan_lands_and_delays_the_rivals_next_action_window() -> void:
	var content: Variant = ContentLoader.load_directory(CANDIDATE_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state_value: Variant = BattleFactory.begin(content,
		"rt.scenario.b01_world_duel_control_hold",
		"rt.battle.b01_world_sparring_hantan_delay", 71000)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = state_value
	var player_before: Dictionary = state["actors"]["world_player"]
	var rival_before: Dictionary = state["actors"]["rival"]
	var hantan_card_id := ""
	for candidate_id_value in player_before["deck_state"]["candidates"]:
		var candidate_id := String(candidate_id_value)
		if String(player_before["deck_state"]["skill_by_instance"][candidate_id]) == \
				"rt.skill.world_candidate_hantan_zhang":
			hantan_card_id = candidate_id
			break
	assert_eq(hantan_card_id, "world_hantan_zhang_01",
		"the selected seed must offer a real Hantan card instance")
	if hantan_card_id.is_empty():
		return
	var battle_id := String(state["battle_id"])
	var draft_result := BattleStep.step(state, [
		{"schema_version": 1, "battle_id": battle_id, "delivery_tick": 0, "seq": 0,
			"request_id": "b01_hantan_player_draft", "actor_id": "world_player", "source": "manual",
			"kind": "draft_commit", "payload": {"card_instance_ids": [hantan_card_id]}},
		{"schema_version": 1, "battle_id": battle_id, "delivery_tick": 0, "seq": 0,
			"request_id": "b01_hantan_rival_draft", "actor_id": "rival", "source": "npc",
			"kind": "draft_commit", "payload": {
				"card_instance_ids": rival_before["deck_state"]["candidates"].slice(0, 3)}}
	])
	assert_true(draft_result.get("ok", false), str(draft_result.get("diagnostics", [])))
	if not draft_result.get("ok", false):
		return
	state = draft_result["state"]
	var hit_cursor_before := String(state["actors"]["world_player"]["hit_rng_cursor"])
	var effect_cursor_before := String(state["actors"]["world_player"]["effect_rng_cursor"])
	var play_result := BattleStep.step(state, [{"schema_version": 1, "battle_id": battle_id,
		"delivery_tick": 0, "seq": 1, "request_id": "b01_hantan_play",
		"actor_id": "world_player", "source": "manual", "kind": "play_prepared",
		"payload": {"card_instance_id": hantan_card_id, "target_id": "rival"}}])
	assert_true(play_result.get("ok", false), str(play_result.get("diagnostics", [])))
	if not play_result.get("ok", false):
		return
	state = play_result["state"]
	var contact_events: Array[Dictionary] = []
	for _tick_index in 20:
		var step_result: Dictionary = BattleStep.step(state, [])
		assert_true(step_result.get("ok", false), str(step_result.get("diagnostics", [])))
		if not step_result.get("ok", false):
			return
		state = step_result["state"]
		for event: Dictionary in step_result.get("events", []):
			if ["hit", "miss", "skill_effect_resolved", "action_window_delayed"].has(
					String(event.get("kind", ""))):
				contact_events.append(event)
	var hit_event: Dictionary = {}
	var effect_event: Dictionary = {}
	var delay_event: Dictionary = {}
	for event: Dictionary in contact_events:
		match String(event.get("kind", "")):
			"hit":
				hit_event = event
			"skill_effect_resolved":
				effect_event = event
			"action_window_delayed":
				delay_event = event
	assert_eq(String(hit_event.get("kind", "")), "hit")
	assert_eq(int(hit_event.get("tick", -1)), 16)
	assert_eq(int(hit_event.get("hit_chance_bp", -1)), 7800)
	assert_eq(int(hit_event.get("roll", -1)), 6813,
		"the source-backed hit must replay the actor-local legacy hit stream")
	assert_eq(int(hit_event.get("shield_absorbed", -1)), 27)
	assert_eq(int(hit_event.get("poise_damage", -1)), 5)
	assert_eq(String(effect_event.get("effect_kind", "")), "action_delay")
	assert_eq(int(effect_event.get("chance_bp", -1)), 3500)
	assert_true(bool(effect_event.get("applied", false)),
		"the pinned seed must exercise Hantan's selected chill conversion")
	assert_eq(String(delay_event.get("kind", "")), "action_window_delayed")
	assert_eq(int(delay_event.get("tick", -1)), 16)
	assert_eq(int(delay_event.get("duration_ticks", -1)), 60)
	assert_eq(int(delay_event.get("until_tick", -1)), 76)
	var rival_after: Dictionary = state["actors"]["rival"]
	assert_eq(String(rival_after["action_phase"]), "idle")
	assert_eq(int(rival_after["action_delay_until_tick"]), 76)
	assert_eq(int(rival_after["stats"]["hp"]), 135,
		"Tie Bu Shan absorbs the hit damage while Hantan still deals poise and applies chill")
	assert_eq(int(rival_after["stats"]["poise"]), 30)
	assert_ne(String(state["actors"]["world_player"]["hit_rng_cursor"]), hit_cursor_before)
	assert_ne(String(state["actors"]["world_player"]["effect_rng_cursor"]), effect_cursor_before)
	var before_window: Dictionary = state.duplicate(true)
	before_window["combat_tick"] = 75
	assert_true(ActionRules.start_basic_attack_deltas(before_window, "rival", "world_player",
		"b01_hantan_before_delay").get("deltas", []).is_empty(),
		"the mapped chill must prevent a new action during the delay")
	var ready_window: Dictionary = before_window.duplicate(true)
	ready_window["combat_tick"] = 76
	assert_false(ActionRules.start_basic_attack_deltas(ready_window, "rival", "world_player",
		"b01_hantan_after_delay").get("deltas", []).is_empty(),
		"the rival's next action window opens exactly at the selected deadline")


func test_source_action_timing_profiles_run_in_the_detached_duel() -> void:
	var content: Variant = ContentLoader.load_directory(CANDIDATE_DIR)
	assert_not_null(content)
	if content == null:
		return
	var cases: Array[Dictionary] = [
		{"scenario": "rt.scenario.b01_world_duel_baseline_hold_timing",
			"actor": "world_player", "skill": "rt.skill.world_candidate_hengsao_qianjun",
			"expected": [18, 2, 19], "counter": [12, 18]},
		{"scenario": "rt.scenario.b01_world_duel_baseline_hold_timing",
			"actor": "world_player", "skill": "rt.skill.world_candidate_hantan_zhang",
			"expected": [16, 1, 17], "counter": [10, 16]},
		{"scenario": "rt.scenario.b01_world_duel_baseline_hold_timing",
			"actor": "world_player", "skill": "rt.skill.world_candidate_liuye_feidao",
			"expected": [10, 1, 12], "counter": []},
		{"scenario": "rt.scenario.b01_world_duel_baseline_hold_timing",
			"actor": "world_player", "skill": "rt.skill.world_candidate_pofeng_dao",
			"expected": [12, 1, 13], "counter": [8, 12]},
		{"scenario": "rt.scenario.b01_world_duel_control_hold",
			"actor": "world_player", "skill": "rt.skill.world_candidate_leiyin_quan",
			"expected": [14, 2, 17], "counter": [9, 14]},
		{"scenario": "rt.scenario.b01_world_duel_baseline_hold_timing",
			"actor": "rival", "skill": "rt.skill.world_candidate_pofeng_dao",
			"expected": [13, 1, 14], "counter": [9, 13]},
		{"scenario": "rt.scenario.b01_world_duel_baseline_hold_timing",
			"actor": "rival", "skill": "rt.skill.world_candidate_pudao_kan",
			"expected": [13, 1, 14], "counter": [9, 13]},
	]
	for case: Dictionary in cases:
		var found: Dictionary = _find_offered_skill_state(content, case)
		assert_false(found.is_empty(), "the exact source deck must offer %s" % case["skill"])
		if found.is_empty():
			continue
		var state: Dictionary = found["state"]
		var actor_id := String(case["actor"])
		var skill_id := String(case["skill"])
		var other_actor_id := "rival" if actor_id == "world_player" else "world_player"
		var player_card := String(found["card_instance_id"]) if actor_id == "world_player" \
			else String(state["actors"]["world_player"]["deck_state"]["candidates"][0])
		var rival_card := String(found["card_instance_id"]) if actor_id == "rival" \
			else String(state["actors"]["rival"]["deck_state"]["candidates"][0])
		var battle_id := String(state["battle_id"])
		var draft_result: Dictionary = BattleStep.step(state, [
			_draft_command(battle_id, "world_player", player_card, "b01_timing_player_draft"),
			_draft_command(battle_id, "rival", rival_card, "b01_timing_rival_draft"),
		])
		assert_true(draft_result.get("ok", false), str(draft_result.get("diagnostics", [])))
		if not draft_result.get("ok", false):
			continue
		state = draft_result["state"]
		var card_id := String(found["card_instance_id"])
		var target_id := other_actor_id
		var start_result: Dictionary = BattleStep.step(state, [{
			"schema_version": 1, "battle_id": String(state["battle_id"]),
			"delivery_tick": int(state["combat_tick"]), "seq": 1,
			"request_id": "b01_timing_%s_%d" % [skill_id.trim_prefix("rt.skill.world_candidate_"),
				int(found["seed"])],
			"actor_id": actor_id, "source": "manual", "kind": "play_prepared",
			"payload": {"card_instance_id": card_id, "target_id": target_id},
		}])
		assert_true(start_result.get("ok", false), str(start_result.get("diagnostics", [])))
		if not start_result.get("ok", false):
			continue
		state = start_result["state"]
		var start_event: Dictionary = {}
		for event: Dictionary in start_result.get("events", []):
			if event.get("kind") == "action_started" and event.get("actor_id") == actor_id:
				start_event = event
		assert_false(start_event.is_empty(), "%s must publish its started action" % skill_id)
		if start_event.is_empty():
			continue
		var actor_started: Dictionary = state["actors"][actor_id]
		var expected: Array = case["expected"]
		var expected_counter: Array = case["counter"]
		assert_eq(String(actor_started["deck_state"]["skill_by_instance"][card_id]), skill_id)
		assert_eq(actor_started["stats"]["speed"], 14 if actor_id == "world_player" else 13)
		assert_eq([actor_started["action_windup_ticks"], actor_started["action_active_ticks"],
			actor_started["action_recovery_ticks"]], expected, "%s phase profile" % skill_id)
		assert_eq([actor_started["action_counter_window_start"],
			actor_started["action_counter_window_end"]],
			[-1, -1] if expected_counter.is_empty() else expected_counter,
			"%s counter window uses the selected speed ratio" % skill_id)
		var start_tick := int(start_event["start_tick"])
		var expected_active_tick := start_tick + int(expected[0])
		var expected_recovery_tick := expected_active_tick + int(expected[1])
		var expected_idle_tick := expected_recovery_tick + int(expected[2])
		assert_eq([int(start_event["windup_end_tick"]), int(start_event["active_end_tick"]),
			int(start_event["recovery_end_tick"])],
			[expected_active_tick, expected_recovery_tick, expected_idle_tick])
		var phase_ticks: Dictionary = {}
		for _tick_index in range(expected_idle_tick - int(state["combat_tick"]) + 2):
			var phase_result: Dictionary = BattleStep.step(state, [])
			assert_true(phase_result.get("ok", false), str(phase_result.get("diagnostics", [])))
			if not phase_result.get("ok", false):
				break
			state = phase_result["state"]
			for event: Dictionary in phase_result.get("events", []):
				if event.get("kind") == "phase_changed" and event.get("actor_id") == actor_id:
					phase_ticks[String(event.get("to", ""))] = int(event.get("tick", -1))
			if String(state["actors"][actor_id]["action_phase"]) == "idle":
				break
		assert_eq([int(phase_ticks.get("active", -1)), int(phase_ticks.get("recovery", -1)),
			int(phase_ticks.get("idle", -1))],
			[expected_active_tick, expected_recovery_tick, expected_idle_tick],
			"%s reducer phases follow the selected cumulative tick boundaries" % skill_id)
		assert_eq(String(state["actors"][other_actor_id].get("control_mode", "")), "manual")


func test_source_blade_skills_resolve_contact_from_their_authored_decks() -> void:
	var content: Variant = ContentLoader.load_directory(CANDIDATE_DIR)
	assert_not_null(content)
	if content == null:
		return
	var cases: Array[Dictionary] = [
		{"actor_id": "world_player", "target_id": "rival",
			"skill_id": "rt.skill.world_candidate_pofeng_dao", "label": "pofeng",
			"expected_profile": [12, 1, 13], "expected_hit_chance_bp": 7800},
		{"actor_id": "rival", "target_id": "world_player",
			"skill_id": "rt.skill.world_candidate_pudao_kan", "label": "pudao",
			"expected_profile": [13, 1, 14], "expected_hit_chance_bp": 7700},
	]
	for case: Dictionary in cases:
		var contact: Dictionary = _run_source_blade_contact_until_hit(content, case)
		assert_false(contact.is_empty(),
			"the authored %s source deck must land a deterministic blade contact" % case["label"])
		if contact.is_empty():
			continue
		var event: Dictionary = contact["event"]
		var actor_id := String(case["actor_id"])
		var target_id := String(case["target_id"])
		var before: Dictionary = contact["before"]
		var after: Dictionary = contact["after"]
		var attacker_before: Dictionary = before["actors"][actor_id]
		var target_before: Dictionary = before["actors"][target_id]
		var target_after: Dictionary = after["actors"][target_id]
		assert_eq(String(event.get("kind", "")), "hit")
		assert_eq(String(event.get("source", "")), "melee")
		assert_eq(String(event.get("attacker_id", "")), actor_id)
		assert_eq(String(event.get("target_id", "")), target_id)
		assert_eq(int(event.get("tick", -1)), int(contact["start_tick"])
			+ int(case["expected_profile"][0]), "blade contact resolves at the active boundary")
		assert_eq(int(event.get("hit_chance_bp", -1)),
			int(case["expected_hit_chance_bp"]), "source evasion feeds the selected hit policy")
		assert_lte(int(event.get("roll", 10001)), int(event.get("hit_chance_bp", 0)))
		assert_eq(contact["action_profile"], case["expected_profile"])
		assert_eq(int(event.get("damage", -1)), 0,
			"the duel passive absorbs the source blade's full physical damage")
		assert_eq(int(event.get("pre_shield_damage", -1)), 20)
		assert_eq(int(event.get("shield_absorbed", -1)), 20,
			"the exact-duel passive absorbs the mapped blade damage")
		assert_eq(int(target_after["stats"]["hp"]), int(target_before["stats"]["hp"]))
		assert_eq(int(target_before["stats"]["poise"])
			- int(target_after["stats"]["poise"]), 3,
			"the candidate blade retains its authored test poise damage")
		assert_eq(String(attacker_before["deck_state"]["skill_by_instance"][contact["card_id"]]),
			String(case["skill_id"]))


func test_real_baseline_and_control_builds_compare_their_core_contact_action() -> void:
	var content: Variant = ContentLoader.load_directory(CANDIDATE_DIR)
	assert_not_null(content)
	if content == null:
		return
	var source_loadouts: Dictionary = BattleAssembler.load_libs()["loadouts"]
	var baseline_source: LoadoutDef = source_loadouts["npc.qinghe.chen_yu"]
	var control_source: LoadoutDef = source_loadouts["npc.qinghe.chen_yu.control"]
	assert_eq(String(baseline_source.slots[0]["skill_id"]), "skill.fist.hengsao_qianjun")
	assert_eq(String(control_source.slots[0]["skill_id"]), "skill.fist.leiyin_quan")

	var baseline := _run_core_contact_action(content,
		"rt.scenario.b01_world_duel_baseline_hold_timing",
		"rt.skill.world_candidate_hengsao_qianjun", "baseline")
	var control := _run_core_contact_action(content,
		"rt.scenario.b01_world_duel_control_hold",
		"rt.skill.world_candidate_leiyin_quan", "control")
	assert_false(baseline.is_empty(), "the baseline source core must run on the hold board")
	assert_false(control.is_empty(), "the learned-control source core must run on the hold board")
	if baseline.is_empty() or control.is_empty():
		return

	var baseline_initial: Dictionary = baseline["initial_state"]
	var control_initial: Dictionary = control["initial_state"]
	assert_eq(baseline_initial["board"], control_initial["board"],
		"both real builds use the same provisional center-contact board")
	for actor_id in ["world_player", "rival"]:
		var baseline_actor: Dictionary = baseline_initial["actors"][actor_id]
		var control_actor: Dictionary = control_initial["actors"][actor_id]
		assert_eq([baseline_actor["cell_x"], baseline_actor["cell_y"]],
			[control_actor["cell_x"], control_actor["cell_y"]])
		assert_eq(baseline_actor["stats"], control_actor["stats"],
			"the build comparison holds actor tuning constant")
	assert_eq(baseline["candidate_skill_id"], "rt.skill.world_candidate_hengsao_qianjun")
	assert_eq(control["candidate_skill_id"], "rt.skill.world_candidate_leiyin_quan")
	assert_eq(baseline["action_profile"], [18, 2, 19])
	assert_eq(control["action_profile"], [14, 2, 17])
	assert_eq(baseline["shape"], "adjacent_all")
	assert_eq(control["shape"], "adjacent_all")

	var baseline_hit: Dictionary = _first_event_of_kind(baseline["events"], "hit")
	var control_hit: Dictionary = _first_event_of_kind(control["events"], "hit")
	assert_eq(String(baseline_hit.get("kind", "")), "hit")
	assert_eq(String(control_hit.get("kind", "")), "hit")
	assert_eq(int(baseline_hit.get("shield_absorbed", -1)),
		int(baseline_hit.get("pre_shield_damage", 0)),
		"the shared rival passive absorbs the baseline hit without changing HP")
	assert_eq(int(control_hit.get("shield_absorbed", -1)),
		int(control_hit.get("pre_shield_damage", 0)),
		"the shared rival passive absorbs the control hit without changing HP")
	assert_eq(int(baseline_hit.get("poise_damage", -1)), 4)
	assert_eq(int(control_hit.get("poise_damage", -1)), 2)
	assert_true(_first_event_of_kind(baseline["events"], "hard_cc_started").is_empty(),
		"the baseline source core has no stun effect")
	var control_stun := _first_event_of_kind(control["events"], "hard_cc_started")
	assert_eq(String(control_stun.get("control", "")), "hard_cc")
	assert_eq(int(control_stun.get("duration_ticks", -1)), 60,
		"the control source core exercises the selected two-turn stun candidate")
	assert_eq(int(baseline["final_state"]["actors"]["rival"]["stats"]["hp"]), 135)
	assert_eq(int(control["final_state"]["actors"]["rival"]["stats"]["hp"]), 135)


func test_source_opening_core_action_reaches_the_periodic_draft() -> void:
	var content: Variant = ContentLoader.load_directory(CANDIDATE_DIR)
	assert_not_null(content)
	if content == null:
		return
	var begun: Variant = BattleFactory.begin(content,
		"rt.scenario.b01_world_duel_baseline_hold_timing",
		"rt.battle.b01_opening_action_periodic_draft", 71000)
	assert_typeof(begun, TYPE_DICTIONARY)
	if typeof(begun) != TYPE_DICTIONARY:
		return
	var state: Dictionary = begun
	var battle_id := String(state["battle_id"])
	var player_opening: Dictionary = state["actors"]["world_player"]
	var rival_opening: Dictionary = state["actors"]["rival"]
	var player_deck: Dictionary = player_opening["deck_state"]
	var rival_deck: Dictionary = rival_opening["deck_state"]
	var player_offers: Array = player_deck["candidates"]
	var rival_offers: Array = rival_deck["candidates"]
	var player_skill_by_instance: Dictionary = player_deck["skill_by_instance"]
	var rival_skill_by_instance: Dictionary = rival_deck["skill_by_instance"]
	assert_eq(player_offers.size(), 5, "the real baseline build receives five opening offers")
	assert_eq(rival_offers.size(), 4, "the rival keeps its four source-backed card instances")
	if player_offers.size() != 5 or rival_offers.size() != 4:
		return

	var player_skills: Array[String] = []
	var hengsao_card_id := ""
	for offer_value in player_offers:
		var card_id := String(offer_value)
		var skill_id := String(player_skill_by_instance.get(card_id, ""))
		if skill_id == "rt.skill.world_candidate_hengsao_qianjun":
			hengsao_card_id = card_id
		if not player_skills.has(skill_id):
			player_skills.append(skill_id)
	assert_false(hengsao_card_id.is_empty(), "the source core skill appears in the opening offers")
	assert_gte(player_skills.size(), 3,
		"the opening supports a choice across at least three source skills")
	if hengsao_card_id.is_empty() or player_skills.size() < 3:
		return

	var rival_skills: Array[String] = []
	for offer_value in rival_offers:
		var skill_id := String(rival_skill_by_instance.get(String(offer_value), ""))
		if not rival_skills.has(skill_id):
			rival_skills.append(skill_id)
	assert_eq(rival_skills.size(), 2, "the rival offer set covers both authored source skills")

	var player_selection: Array[String] = [hengsao_card_id]
	var selected_skill_ids: Array[String] = [
		"rt.skill.world_candidate_hengsao_qianjun"]
	for offer_value in player_offers:
		var card_id := String(offer_value)
		var skill_id := String(player_skill_by_instance.get(card_id, ""))
		if not selected_skill_ids.has(skill_id):
			selected_skill_ids.append(skill_id)
			player_selection.append(card_id)
		if player_selection.size() == 3:
			break
	assert_eq(player_selection.size(), 3, "the initial draft commits three distinct source skills")
	if player_selection.size() != 3:
		return

	var drafted: Dictionary = BattleStep.step(state, [
		{"schema_version": 1, "battle_id": battle_id, "delivery_tick": 0, "seq": 0,
			"request_id": "b01_combined_player_opening", "actor_id": "world_player",
			"source": "manual", "kind": "draft_commit",
			"payload": {"card_instance_ids": player_selection}},
		{"schema_version": 1, "battle_id": battle_id, "delivery_tick": 0, "seq": 0,
			"request_id": "b01_combined_rival_opening", "actor_id": "rival",
			"source": "manual", "kind": "draft_commit",
			"payload": {"card_instance_ids": rival_offers.slice(0, 3)}}
	])
	assert_true(drafted.get("ok", false), str(drafted.get("diagnostics", [])))
	if not drafted.get("ok", false):
		return
	state = drafted["state"]
	assert_eq(String(state["phase"]), "action")
	assert_eq(state["actors"]["world_player"]["deck_state"]["prepared"], player_selection)
	assert_eq(int(state["next_draft_tick"]), 600)

	var player_before_hit: Dictionary = state["actors"]["world_player"]
	var rival_before_hit: Dictionary = state["actors"]["rival"]
	var play: Dictionary = BattleStep.step(state, [{
		"schema_version": 1, "battle_id": battle_id,
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(player_before_hit["last_command_seq"]) + 1,
		"request_id": "b01_combined_play_hengsao", "actor_id": "world_player",
		"source": "manual", "kind": "play_prepared",
		"payload": {"card_instance_id": hengsao_card_id, "target_id": "rival"}
	}])
	assert_true(play.get("ok", false), str(play.get("diagnostics", [])))
	if not play.get("ok", false):
		return
	state = play["state"]
	var player_action: Dictionary = state["actors"]["world_player"]
	assert_eq([int(player_action["action_windup_ticks"]),
		int(player_action["action_active_ticks"]), int(player_action["action_recovery_ticks"])],
		[18, 2, 19], "the first source core action uses the selected timing candidate")
	var events: Array[Dictionary] = []
	events.append_array(play.get("events", []))
	while String(state["actors"]["world_player"]["action_phase"]) != "idle" \
			and int(state["combat_tick"]) < 100:
		var phase_step: Dictionary = BattleStep.step(state, [])
		assert_true(phase_step.get("ok", false), str(phase_step.get("diagnostics", [])))
		if not phase_step.get("ok", false):
			return
		state = phase_step["state"]
		events.append_array(phase_step.get("events", []))
	assert_eq(String(state["actors"]["world_player"]["action_phase"]), "idle",
		"the source core action completes before the periodic draft")
	assert_eq(int(state["combat_tick"]), 40,
		"the actor is idle on the reducer step after the tick-39 phase boundary")
	var phase_boundaries: Dictionary = {}
	for event: Dictionary in events:
		if String(event.get("kind", "")) == "phase_changed" \
				and String(event.get("actor_id", "")) == "world_player":
			phase_boundaries[String(event.get("to", ""))] = int(event.get("tick", -1))
	assert_eq([int(phase_boundaries.get("active", -1)),
		int(phase_boundaries.get("recovery", -1)), int(phase_boundaries.get("idle", -1))],
		[18, 20, 39], "the full source core phase cycle follows its selected boundaries")
	var hit := _first_event_of_kind(events, "hit")
	assert_eq(String(hit.get("attacker_id", "")), "world_player")
	assert_eq(String(hit.get("target_id", "")), "rival")
	assert_eq(int(hit.get("poise_damage", -1)), 4)
	assert_eq(int(hit.get("shield_absorbed", -1)), int(hit.get("pre_shield_damage", 0)))
	assert_eq(int(state["actors"]["rival"]["stats"]["hp"]),
		int(rival_before_hit["stats"]["hp"]), "the source passive absorbs the core hit")
	assert_eq(int(state["actors"]["rival"]["stats"]["poise"]), 31)

	while int(state["combat_tick"]) < 600:
		var idle_step: Dictionary = BattleStep.step(state, [])
		assert_true(idle_step.get("ok", false), str(idle_step.get("diagnostics", [])))
		if not idle_step.get("ok", false):
			return
		state = idle_step["state"]
	assert_eq(int(state["combat_tick"]), 600)
	var periodic_open: Dictionary = BattleStep.step(state, [])
	assert_true(periodic_open.get("ok", false), str(periodic_open.get("diagnostics", [])))
	if not periodic_open.get("ok", false):
		return
	state = periodic_open["state"]
	assert_eq(String(state["phase"]), "draft")
	assert_eq(int(state["combat_tick"]), 600)
	assert_eq(state["draft_pending_actors"], ["rival", "world_player"])
	assert_eq(int(state["next_draft_tick"]), 600,
		"the current deadline remains pinned until both second-draft commits arrive")
	var player_second: Dictionary = state["actors"]["world_player"]
	var rival_second: Dictionary = state["actors"]["rival"]
	assert_eq(player_second["deck_state"]["candidates"].size(), 5)
	assert_eq(rival_second["deck_state"]["candidates"].size(), 4)
	assert_eq([int(player_second["stats"]["hp"]), int(rival_second["stats"]["hp"])],
		[120, 135], "no automatic attack or damage occurs while both actors wait")
	assert_eq([String(player_second["action_phase"]), String(rival_second["action_phase"])],
		["idle", "idle"])
	var second_draft: Dictionary = BattleStep.step(state, [
		{"schema_version": 1, "battle_id": battle_id, "delivery_tick": 600, "seq": 2,
			"request_id": "b01_combined_player_second_draft", "actor_id": "world_player",
			"source": "manual", "kind": "draft_commit",
			"payload": {"card_instance_ids": player_second["deck_state"]["candidates"].slice(0, 3)}},
		{"schema_version": 1, "battle_id": battle_id, "delivery_tick": 600, "seq": 2,
			"request_id": "b01_combined_rival_second_draft", "actor_id": "rival",
			"source": "manual", "kind": "draft_commit",
			"payload": {"card_instance_ids": rival_second["deck_state"]["candidates"].slice(0, 3)}}
	])
	assert_true(second_draft.get("ok", false), str(second_draft.get("diagnostics", [])))
	if not second_draft.get("ok", false):
		return
	state = second_draft["state"]
	assert_eq(String(state["phase"]), "action")
	assert_eq(int(state["combat_tick"]), 600)
	assert_eq(int(state["next_draft_tick"]), 1200,
		"the next interval starts after both actors commit the periodic draft")


func test_detached_baseline_and_control_candidates_finish_full_policy_duels() -> void:
	var content: Variant = ContentLoader.load_directory(CANDIDATE_DIR)
	assert_not_null(content)
	if content == null:
		return
	var cases: Array[Dictionary] = [
		{"scenario": "rt.scenario.b01_world_duel_baseline_timing", "label": "baseline"},
		{"scenario": "rt.scenario.b01_world_duel_control_timing", "label": "control"},
	]
	# This is a matched deterministic smoke sweep, not a win-rate or balance target.
	for seed in range(71000, 71010):
		for case: Dictionary in cases:
			var result := _run_candidate_policy_duel(content, String(case["scenario"]), seed)
			assert_true(bool(result.get("ok", false)),
				"%s seed %d detached duel should complete: %s" % [case["label"], seed,
				result.get("diagnostic", "")])
			if not bool(result.get("ok", false)):
				continue
			var summary: Dictionary = result["summary"]
			var expected_battle_id := "rt.battle.b01_full_policy_%s_%d" % [
				String(case["scenario"]).trim_prefix("rt.scenario."), seed]
			assert_eq(String(result["state"].get("battle_id", "")), expected_battle_id,
				"scenario-specific battle IDs keep deterministic RNG streams distinct")
			assert_true(["player_win", "defeat", "draw"].has(summary["terminal_result"]),
				"a complete duel has a terminal result other than timeout")
			assert_gt(int(summary["action_started"]), 0)
			assert_gt(int(summary["hit_events"]) + int(summary["miss_events"]), 0)
			print("B01 detached full duel %s seed %d: %s at tick %d; player HP %d, rival HP %d; %d actions, %d hits, %d misses" % [
				String(case["label"]), seed, String(summary["terminal_result"]),
				int(summary["combat_tick"]), int(summary["player_hp"]),
				int(summary["rival_hp"]), int(summary["action_started"]),
				int(summary["hit_events"]), int(summary["miss_events"])])


func test_scripted_manual_command_trial_uses_the_exact_world_rival_pair() -> void:
	var content: Variant = ContentLoader.load_directory(CANDIDATE_DIR)
	assert_not_null(content)
	if content == null:
		return
	var result := _run_manual_command_trial(content,
		"rt.scenario.b01_world_duel_baseline_timing", 71000)
	assert_true(bool(result.get("ok", false)), String(result.get("diagnostic", "")))
	if not bool(result.get("ok", false)):
		return
	var summary: Dictionary = result["summary"]
	assert_eq(summary["player_control_mode"], "manual",
		"the exact source player remains command-controlled for the detached trial")
	assert_eq(summary["rival_control_mode"], "npc",
		"the exact source rival remains under its opponent policy")
	assert_true(["player_win", "defeat", "draw"].has(summary["terminal_result"]),
		"the one-run command trial records an actual terminal outcome")
	assert_gt(int(summary["player_manual_commands"].get("play_prepared", 0)), 0)
	assert_gt(int(summary["player_manual_commands"].get("move", 0)), 0)
	assert_gt(int(summary["event_counts"].get("qi_regenerated", 0)), 0,
		"the command trace crosses the selected source-turn regeneration boundary")
	assert_gt(int(summary["event_counts"].get("action_started", 0)), 0)
	assert_eq(String(summary["final_state_hash"]).length(), 64)
	print("B01 scripted manual command trial seed %d: %s at tick %d; player HP %d, rival HP %d; final state %s; commands %s; events %s" % [
		int(summary["seed"]), String(summary["terminal_result"]),
		int(summary["combat_tick"]), int(summary["player_hp"]), int(summary["rival_hp"]),
		String(summary["final_state_hash"]),
		JSON.stringify(summary["player_manual_commands"]),
		JSON.stringify(summary["event_counts"])])


func _run_candidate_policy_duel(content: Dictionary, scenario_id: String, seed: int) -> Dictionary:
	var scenario_suffix := scenario_id.trim_prefix("rt.scenario.")
	var battle_id := "rt.battle.b01_full_policy_%s_%d" % [scenario_suffix, seed]
	var begun: Variant = BattleFactory.begin(content, scenario_id, battle_id, seed)
	if typeof(begun) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "candidate battle factory rejected %s" % scenario_id}
	var state: Dictionary = begun
	var opening_draft: Dictionary = BattleStep.step(state,
		_candidate_policy_draft_commands(state, "opening"))
	if not bool(opening_draft.get("ok", false)):
		return {"ok": false, "diagnostic": str(opening_draft.get("diagnostics", []))}
	state = opening_draft["state"]
	var player: Dictionary = state["actors"]["world_player"]
	var mode_result: Dictionary = BattleStep.step(state, [{
		"schema_version": 1, "battle_id": battle_id,
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(player["last_command_seq"]) + 1,
		"request_id": "b01_full_policy_auto_player",
		"actor_id": "world_player", "source": "manual", "kind": "set_mode",
		"payload": {"mode": "auto"},
	}])
	if not bool(mode_result.get("ok", false)):
		return {"ok": false, "diagnostic": str(mode_result.get("diagnostics", []))}
	state = mode_result["state"]
	var event_counts := {"action_started": 0, "hit": 0, "miss": 0}
	var tick_limit := int(state.get("combat_tick_limit", 0))
	for _step_index in tick_limit:
		if not String(state.get("terminal_result", "")).is_empty():
			break
		var commands: Array[Dictionary] = []
		if String(state.get("phase", "")) == "draft":
			commands = _candidate_policy_draft_commands(state, "periodic")
		if String(state.get("phase", "")) == "draft" and commands.is_empty():
			return {"ok": false, "diagnostic": "periodic draft opened without a selectable actor"}
		var stepped: Dictionary = BattleStep.step(state, commands)
		if not bool(stepped.get("ok", false)):
			return {"ok": false, "diagnostic": str(stepped.get("diagnostics", []))}
		state = stepped["state"]
		for event_value in stepped.get("events", []):
			if typeof(event_value) != TYPE_DICTIONARY:
				continue
			var kind := String(event_value.get("kind", ""))
			if event_counts.has(kind):
				event_counts[kind] = int(event_counts[kind]) + 1
	var terminal := String(state.get("terminal_result", ""))
	var summary := {
		"terminal_result": terminal,
		"combat_tick": int(state.get("combat_tick", -1)),
		"combat_tick_limit": tick_limit,
		"player_hp": int(state["actors"]["world_player"]["stats"]["hp"]),
		"rival_hp": int(state["actors"]["rival"]["stats"]["hp"]),
		"action_started": int(event_counts["action_started"]),
		"hit_events": int(event_counts["hit"]),
		"miss_events": int(event_counts["miss"]),
	}
	return {"ok": not terminal.is_empty() and terminal != "timeout",
		"diagnostic": "battle reached %s at tick %d" % [terminal, int(state["combat_tick"])],
		"state": state, "summary": summary}


func _run_manual_command_trial(content: Dictionary, scenario_id: String, seed: int) -> Dictionary:
	var battle_id := "rt.battle.b01_manual_command_trial_%d" % seed
	var begun: Variant = BattleFactory.begin(content, scenario_id, battle_id, seed)
	if typeof(begun) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "candidate battle factory rejected manual trial"}
	var state: Dictionary = begun
	var player_mode := String(state["actors"]["world_player"].get("control_mode", ""))
	var rival_mode := String(state["actors"]["rival"].get("control_mode", ""))
	if player_mode != "manual" or rival_mode != "npc":
		return {"ok": false, "diagnostic": "manual trial requires a manual player and NPC rival"}
	var player_commands := {"draft_commit": 0, "play_prepared": 0, "basic_attack": 0, "move": 0}
	var event_counts := {"action_started": 0, "hit": 0, "miss": 0, "qi_regenerated": 0,
		"move_started": 0, "move_completed": 0}
	var command_trace: Array[Dictionary] = []
	var tick_limit := int(state.get("combat_tick_limit", 0))
	for _step_index in tick_limit:
		if not String(state.get("terminal_result", "")).is_empty():
			break
		var commands: Array[Dictionary] = []
		if String(state.get("phase", "")) == "draft":
			commands = _manual_trial_draft_commands(state)
		else:
			var player_command := _manual_trial_player_command(state)
			if not player_command.is_empty():
				commands.append(player_command)
		for command: Dictionary in commands:
			if String(command.get("actor_id", "")) != "world_player":
				continue
			var kind := String(command.get("kind", ""))
			if player_commands.has(kind):
				player_commands[kind] = int(player_commands[kind]) + 1
			command_trace.append({"tick": int(command.get("delivery_tick", -1)), "kind": kind,
				"payload": (command.get("payload", {}) as Dictionary).duplicate(true)})
		var stepped: Dictionary = BattleStep.step(state, commands)
		if not bool(stepped.get("ok", false)):
			return {"ok": false, "diagnostic": str(stepped.get("diagnostics", []))}
		state = stepped["state"]
		for event_value in stepped.get("events", []):
			if typeof(event_value) != TYPE_DICTIONARY:
				continue
			var kind := String((event_value as Dictionary).get("kind", ""))
			if event_counts.has(kind):
				event_counts[kind] = int(event_counts[kind]) + 1
	var terminal := String(state.get("terminal_result", ""))
	var summary := {
		"seed": seed,
		"scenario_id": scenario_id,
		"battle_id": battle_id,
		"terminal_result": terminal,
		"combat_tick": int(state.get("combat_tick", -1)),
		"combat_tick_limit": tick_limit,
		"player_control_mode": player_mode,
		"rival_control_mode": rival_mode,
		"player_hp": int(state["actors"]["world_player"]["stats"]["hp"]),
		"rival_hp": int(state["actors"]["rival"]["stats"]["hp"]),
		"player_manual_commands": player_commands,
		"event_counts": event_counts,
		"command_trace": command_trace,
		"final_state_hash": StateHash.of(state),
	}
	return {"ok": not terminal.is_empty() and terminal != "timeout",
		"diagnostic": "manual command trial reached %s at tick %d" % [terminal,
		int(state["combat_tick"])], "state": state, "summary": summary}


func _manual_trial_draft_commands(state: Dictionary) -> Array[Dictionary]:
	var commands: Array[Dictionary] = []
	var tick := int(state.get("combat_tick", 0))
	# Choose a melee-first manual line so this trial exercises approach commands;
	# this is a test route, not a deck-order or tactical recommendation.
	var player_priority := ["rt.skill.world_candidate_hengsao_qianjun",
		"rt.skill.world_candidate_hantan_zhang", "rt.skill.world_candidate_liuye_feidao",
		"rt.skill.world_candidate_pofeng_dao"]
	var rival_priority := ["rt.skill.world_candidate_pofeng_dao", "rt.skill.world_candidate_pudao_kan"]
	for actor_id_value in state.get("draft_pending_actors", []):
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var deck_state: Dictionary = actor["deck_state"]
		var candidates: Array = deck_state.get("candidates", [])
		var skill_by_instance: Dictionary = deck_state.get("skill_by_instance", {})
		var priority: Array = player_priority if actor_id == "world_player" else rival_priority
		var maximum := mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
		var selected: Array[String] = []
		for desired_skill_value in priority:
			var desired_skill := String(desired_skill_value)
			for card_id_value in candidates:
				var card_id := String(card_id_value)
				if String(skill_by_instance.get(card_id, "")) == desired_skill:
					selected.append(card_id)
					break
			if selected.size() >= maximum:
				break
		for card_id_value in candidates:
			if selected.size() >= maximum:
				break
			var card_id := String(card_id_value)
			if not selected.has(card_id):
				selected.append(card_id)
		if selected.is_empty():
			continue
		commands.append({"schema_version": 1, "battle_id": String(state["battle_id"]),
			"delivery_tick": tick, "seq": int(actor["last_command_seq"]) + 1,
			"request_id": "b01_manual_draft_%s_%d" % [actor_id, tick],
			"actor_id": actor_id, "source": "manual" if actor_id == "world_player" else "npc",
			"kind": "draft_commit", "payload": {"card_instance_ids": selected}})
	return commands


func _manual_trial_player_command(state: Dictionary) -> Dictionary:
	var player: Dictionary = state["actors"]["world_player"]
	var rival: Dictionary = state["actors"]["rival"]
	if bool(player.get("is_downed", false)) or bool(player.get("is_escaped", false)) \
			or bool(player.get("is_moving", false)) or String(player.get("action_phase", "")) != "idle" \
			or bool(rival.get("is_downed", false)) or bool(rival.get("is_escaped", false)):
		return {}
	var dx := int(rival["cell_x"]) - int(player["cell_x"])
	var dy := int(rival["cell_y"]) - int(player["cell_y"])
	var distance := absi(dx) + absi(dy)
	var prepared: Array = player["deck_state"].get("prepared", [])
	if not prepared.is_empty():
		var card_id := String(prepared[0])
		var skill_id := String(player["deck_state"]["skill_by_instance"].get(card_id, ""))
		var skill: Dictionary = state.get("skills", {}).get(skill_id, {})
		var remaining_cooldown := ActionRules._skill_cooldown_remaining(player, skill_id) \
			if int(skill.get("cooldown_action_windows", 0)) > 0 else 0
		if not skill.is_empty() and distance >= 1 \
				and distance <= int(skill.get("range_cells", 0)) \
				and int(player["stats"].get("qi", 0)) >= int(skill.get("qi_cost", 0)) \
				and remaining_cooldown == 0:
			return _manual_trial_command(state, "play_prepared", {
				"card_instance_id": card_id, "target_id": "rival"})
	if distance == 1:
		return _manual_trial_command(state, "basic_attack", {"target_id": "rival"})
	var step_x := signi(dx)
	var step_y := signi(dy)
	var destinations: Array[Array] = []
	if absi(dx) >= absi(dy) and step_x != 0:
		destinations.append([int(player["cell_x"]) + step_x, int(player["cell_y"])])
	if step_y != 0:
		destinations.append([int(player["cell_x"]), int(player["cell_y"]) + step_y])
	if absi(dx) < absi(dy) and step_x != 0:
		destinations.append([int(player["cell_x"]) + step_x, int(player["cell_y"])])
	for destination in destinations:
		var remaining_distance := absi(int(rival["cell_x"]) - int(destination[0])) \
			+ absi(int(rival["cell_y"]) - int(destination[1]))
		if remaining_distance >= distance:
			continue
		if not RtGridRules.is_walkable(state["board"], destination) \
				or RtGridRules.occupant_at(state["occupancy"], destination) != "" \
				or RtGridRules.reservation_at(state["move_reservations"], destination) != "":
			continue
		return _manual_trial_command(state, "move", {"cell": destination})
	return {}


func _manual_trial_command(state: Dictionary, kind: String, payload: Dictionary) -> Dictionary:
	var player: Dictionary = state["actors"]["world_player"]
	var tick := int(state.get("combat_tick", 0))
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": tick, "seq": int(player["last_command_seq"]) + 1,
		"request_id": "b01_manual_%s_%d" % [kind, tick], "actor_id": "world_player",
		"source": "manual", "kind": kind, "payload": payload}


func _candidate_policy_draft_commands(state: Dictionary, request_prefix: String) -> Array[Dictionary]:
	var commands: Array[Dictionary] = []
	var tick := int(state.get("combat_tick", 0))
	for actor_id_value in state.get("draft_pending_actors", []):
		var actor_id := String(actor_id_value)
		if not state.get("actors", {}).has(actor_id):
			continue
		var actor: Dictionary = state["actors"][actor_id]
		var deck_state: Dictionary = actor["deck_state"]
		var candidates: Array = deck_state.get("candidates", [])
		var skill_by_instance: Dictionary = deck_state.get("skill_by_instance", {})
		var maximum := mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
		var selected: Array[String] = []
		var selected_skills: Dictionary = {}
		for card_id_value in candidates:
			var card_id := String(card_id_value)
			var skill_id := String(skill_by_instance.get(card_id, ""))
			if not skill_id.is_empty() and not selected_skills.has(skill_id):
				selected_skills[skill_id] = true
				selected.append(card_id)
			if selected.size() >= maximum:
				break
		for card_id_value in candidates:
			var card_id := String(card_id_value)
			if selected.size() >= maximum:
				break
			if not selected.has(card_id):
				selected.append(card_id)
		commands.append({
			"schema_version": 1,
			"battle_id": String(state["battle_id"]),
			"delivery_tick": tick,
			"seq": int(actor["last_command_seq"]) + 1,
			"request_id": "b01_full_%s_%s_%d" % [request_prefix, actor_id, tick],
			"actor_id": actor_id,
			"source": "manual",
			"kind": "draft_commit",
			"payload": {"card_instance_ids": selected},
		})
	return commands


func _run_core_contact_action(content: Dictionary, scenario_id: String,
		skill_id: String, label: String, speed_override: int = 0) -> Dictionary:
	var battle_id := "rt.battle.b01_core_compare_%s" % label
	var begun: Variant = BattleFactory.begin(content, scenario_id, battle_id, 71000)
	if typeof(begun) != TYPE_DICTIONARY:
		return {}
	var initial_state: Dictionary = begun
	if speed_override > 0:
		initial_state["actors"]["world_player"]["stats"]["speed"] = speed_override
	var initial_player: Dictionary = initial_state["actors"]["world_player"]
	var initial_rival: Dictionary = initial_state["actors"]["rival"]
	var card_id := ""
	var skill_by_instance: Dictionary = initial_player["deck_state"]["skill_by_instance"]
	for candidate_value in initial_player["deck_state"]["candidates"]:
		var candidate_id := String(candidate_value)
		if String(skill_by_instance.get(candidate_id, "")) == skill_id:
			card_id = candidate_id
			break
	if card_id.is_empty():
		return {}
	var rival_offer: Array = initial_rival["deck_state"]["candidates"]
	var drafted: Dictionary = BattleStep.step(initial_state, [
		_draft_command(battle_id, "world_player", card_id, "b01_%s_player_draft" % label),
		_draft_command(battle_id, "rival", String(rival_offer[0]), "b01_%s_rival_draft" % label),
	])
	if not bool(drafted.get("ok", false)):
		return {}
	var state: Dictionary = drafted["state"]
	var player: Dictionary = state["actors"]["world_player"]
	var play: Dictionary = BattleStep.step(state, [{
		"schema_version": 1, "battle_id": battle_id,
		"delivery_tick": int(state["combat_tick"]), "seq": int(player["last_command_seq"]) + 1,
		"request_id": "b01_%s_core_action" % label, "actor_id": "world_player",
		"source": "manual", "kind": "play_prepared",
		"payload": {"card_instance_id": card_id, "target_id": "rival"},
	}])
	if not bool(play.get("ok", false)):
		return {}
	state = play["state"]
	var actor: Dictionary = state["actors"]["world_player"]
	var action_profile := [int(actor["action_windup_ticks"]), int(actor["action_active_ticks"]),
		int(actor["action_recovery_ticks"])]
	var skill: RtSkillDef = content["skills"][skill_id]
	var events: Array[Dictionary] = []
	events.append_array(play.get("events", []))
	for _tick_index in range(action_profile[0] + action_profile[1] + action_profile[2] + 2):
		if String(state["actors"]["world_player"]["action_phase"]) == "idle":
			break
		var stepped: Dictionary = BattleStep.step(state, [])
		if not bool(stepped.get("ok", false)):
			return {}
		state = stepped["state"]
		events.append_array(stepped.get("events", []))
	return {"initial_state": initial_state, "final_state": state, "events": events,
		"candidate_skill_id": String(skill_id), "action_profile": action_profile,
		"shape": skill.shape, "range_cells": skill.range_cells}


func _run_source_blade_contact_until_hit(content: Dictionary, case: Dictionary) -> Dictionary:
	var actor_id := String(case["actor_id"])
	var target_id := String(case["target_id"])
	var skill_id := String(case["skill_id"])
	var label := String(case["label"])
	for seed in range(71000, 71100):
		var battle_id := "rt.battle.b01_blade_contact_%s_%d" % [label, seed]
		var begun: Variant = BattleFactory.begin(content,
			"rt.scenario.b01_world_duel_baseline_hold_timing", battle_id, seed)
		if typeof(begun) != TYPE_DICTIONARY:
			continue
		var state: Dictionary = begun
		var actor: Dictionary = state["actors"][actor_id]
		var deck: Dictionary = actor["deck_state"]
		var skill_by_instance: Dictionary = deck["skill_by_instance"]
		var card_id := ""
		for card_value: Variant in deck["candidates"]:
			var candidate_id := String(card_value)
			if String(skill_by_instance.get(candidate_id, "")) == skill_id:
				card_id = candidate_id
				break
		if card_id.is_empty():
			continue
		var player_card_id := card_id if actor_id == "world_player" else \
			String(state["actors"]["world_player"]["deck_state"]["candidates"][0])
		var rival_card_id := card_id if actor_id == "rival" else \
			String(state["actors"]["rival"]["deck_state"]["candidates"][0])
		var drafted: Dictionary = BattleStep.step(state, [
			_draft_command(battle_id, "world_player", player_card_id, "b01_%s_player_draft_%d" % [label, seed]),
			_draft_command(battle_id, "rival", rival_card_id, "b01_%s_rival_draft_%d" % [label, seed]),
		])
		if not bool(drafted.get("ok", false)):
			continue
		state = drafted["state"]
		actor = state["actors"][actor_id]
		var started: Dictionary = BattleStep.step(state, [{
			"schema_version": 1,
			"battle_id": battle_id,
			"delivery_tick": int(state["combat_tick"]),
			"seq": int(actor["last_command_seq"]) + 1,
			"request_id": "b01_%s_blade_%d" % [label, seed],
			"actor_id": actor_id,
			"source": "manual",
			"kind": "play_prepared",
			"payload": {"card_instance_id": card_id, "target_id": target_id},
		}])
		if not bool(started.get("ok", false)):
			continue
		state = started["state"]
		actor = state["actors"][actor_id]
		var action_profile: Array[int] = [int(actor["action_windup_ticks"]),
			int(actor["action_active_ticks"]), int(actor["action_recovery_ticks"])]
		var action_start_tick := int(actor["action_start_tick"])
		var contact_resolved := false
		for _tick_index in range(action_profile[0] + action_profile[1] + 1):
			var before: Dictionary = state
			var stepped: Dictionary = BattleStep.step(state, [])
			if not bool(stepped.get("ok", false)):
				return {}
			state = stepped["state"]
			for event_value: Variant in stepped.get("events", []):
				if typeof(event_value) != TYPE_DICTIONARY:
					continue
				var event: Dictionary = event_value
				if not ["hit", "miss"].has(String(event.get("kind", ""))) \
						or String(event.get("source", "")) != "melee" \
						or String(event.get("attacker_id", "")) != actor_id \
						or String(event.get("target_id", "")) != target_id:
					continue
				contact_resolved = true
				if String(event.get("kind", "")) == "hit":
					return {"event": event, "before": before, "after": state,
						"card_id": card_id, "seed": seed, "start_tick": action_start_tick,
						"action_profile": action_profile}
				break
			if contact_resolved:
				break
	return {}


func _first_event_of_kind(events: Array, kind: String) -> Dictionary:
	for event_value in events:
		if typeof(event_value) == TYPE_DICTIONARY \
				and String((event_value as Dictionary).get("kind", "")) == kind:
			return event_value
	return {}


func _find_offered_skill_state(content: Dictionary, case: Dictionary) -> Dictionary:
	var scenario_id := String(case["scenario"])
	var actor_id := String(case["actor"])
	var skill_id := String(case["skill"])
	for seed in range(71000, 71100):
		var battle_id := "rt.battle.b01_action_timing_%s_%d" % [
			skill_id.trim_prefix("rt.skill.world_candidate_"), seed]
		var begun: Variant = BattleFactory.begin(content, scenario_id, battle_id, seed)
		if typeof(begun) != TYPE_DICTIONARY:
			continue
		var state: Dictionary = begun
		var actor: Dictionary = state.get("actors", {}).get(actor_id, {})
		var deck_state: Dictionary = actor.get("deck_state", {})
		var skill_by_instance: Dictionary = deck_state.get("skill_by_instance", {})
		for card_id_value in deck_state.get("candidates", []):
			var card_id := String(card_id_value)
			if String(skill_by_instance.get(card_id, "")) == skill_id:
				return {"state": state, "card_instance_id": card_id, "seed": seed}
	return {}


func _candidate_rng_cursors(state: Dictionary) -> Dictionary:
	var result: Dictionary = {}
	for actor_id_value in state.get("actors", {}).keys():
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		result[actor_id] = {
			"deck": String(actor.get("deck_rng_cursor", "")),
			"hit": String(actor.get("hit_rng_cursor", "")),
			"effect": String(actor.get("effect_rng_cursor", "")),
		}
	return result


func _find_candidate_event(events: Array, kind: String, actor_id: String) -> Dictionary:
	for event_value in events:
		if typeof(event_value) != TYPE_DICTIONARY:
			continue
		var event: Dictionary = event_value
		if String(event.get("kind", "")) == kind \
				and String(event.get("actor_id", "")) == actor_id:
			return event
	return {}


func _draft_command(battle_id: String, actor_id: String, card_id: String,
		request_id: String) -> Dictionary:
	return {"schema_version": 1, "battle_id": battle_id, "delivery_tick": 0, "seq": 0,
		"request_id": request_id, "actor_id": actor_id, "source": "manual",
		"kind": "draft_commit", "payload": {"card_instance_ids": [card_id]}}


func _move_command(state: Dictionary, actor_id: String, cell: Array,
		request_id: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]), "seq": int(actor["last_command_seq"]) + 1,
		"request_id": request_id, "actor_id": actor_id, "source": "manual", "kind": "move",
		"payload": {"cell": cell}}


func _move_and_wait(state: Dictionary, actor_id: String, cell: Array,
		request_id: String) -> Dictionary:
	var move_result: Dictionary = BattleStep.step(state, [_move_command(state,
		actor_id, cell, request_id)])
	assert_true(move_result.get("ok", false), str(move_result.get("diagnostics", [])))
	if not move_result.get("ok", false):
		return {}
	state = move_result["state"]
	for _tick_index in range(int(state.get("move_ticks_per_cell", 0)) + 1):
		if not bool(state["actors"][actor_id].get("is_moving", false)):
			break
		var advanced: Dictionary = BattleStep.step(state, [])
		assert_true(advanced.get("ok", false), str(advanced.get("diagnostics", [])))
		if not advanced.get("ok", false):
			return {}
		state = advanced["state"]
	return state
