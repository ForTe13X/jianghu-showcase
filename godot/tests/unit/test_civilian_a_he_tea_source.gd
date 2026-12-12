extends GutTest
## Detached source/kernel evidence; no native input or world-crime acceptance.

const Source = preload("res://game/battle/civilian_a_he_tea_source_v1.gd")
const Arrivals = preload("res://tests/unit/support/civilian_source_test_world.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const Policy = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const Civilian = preload("res://labs/combat_rt_lab/runtime/civilian_retaliation_rules.gd")
const Rules = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")


func test_actual_cook_and_meal_arrivals_keep_full_source_board_build_resources_and_own_identity() -> void:
	for pair: Array in [[[48, 7], [49, 7]], [[50, 15], [50, 14]]]:
		var world := Arrivals.world_at_resident_cell(pair[0])
		assert_false(world.is_empty(), "actual civil life must reach this nonlegacy anchor")
		if world.is_empty(): return
		var before := StateHash.of(world)
		var binding := _binding(pair[1])
		var projected := Source.project_source(world, QingheTownLayout.life_geometry(), binding)
		assert_true(projected["ok"], projected["diagnostic"])
		if not projected["ok"]: return
		var setup: Dictionary = projected["setup_snapshot"]
		assert_eq(setup["resident_life"]["cell"], pair[0])
		assert_ne(setup["resident_life"]["cell"], [49, 10], "no legacy-anchor fallback")
		assert_eq(setup["geometry_projection"]["source_bounds"], [46, 4, 15, 15])
		assert_eq(setup["geometry_projection"]["blocked_cells"].size(), 80)
		assert_eq(setup["participant_map"], {"player": "player", "a_he": "npc.qinghe.a_he"})
		assert_eq(setup["npc_source"]["stats"], {"hp": 72, "stamina": 0, "inner": 0, "attack": 7, "defense": 4, "speed": 10, "evasion": 4})
		assert_eq(setup["npc_loadout"]["slots"], [])
		assert_eq(setup["scenario"]["objective"], "defeat_or_escape")
		assert_eq(setup["scenario"]["escape_actor_id"], "player")
		assert_eq(String(setup["scenario"]["terrain"][14]).substr(7, 1), "E")
		assert_eq(String(setup["geometry_projection"]["terrain"][14]).substr(7, 1), ".", "geometry never inferred an escape")
		var opening := Source.build_opening(world, QingheTownLayout.life_geometry(), binding,
			setup, "rt.battle.civilian_actual_arrival", 47)
		assert_true(opening["ok"], opening["diagnostic"])
		if not opening["ok"]: return
		var actors: Dictionary = opening["state"]["actors"]
		assert_eq(actors.keys(), ["a_he", "player"])
		assert_eq(actors["player"]["stats"]["hp"], World.player_hp(world))
		assert_eq(actors["player"]["stats"]["qi"], world["player"]["current_qi"])
		assert_eq(actors["a_he"]["stats"]["poise"], 25)
		assert_eq(actors["a_he"][Civilian.STARTED], -1)
		assert_eq(opening["state"]["escape_cells"], [[7, 14]])
		assert_eq(opening["state"]["escape_actor_id"], "player")
		assert_false(opening["state"]["board"].has("elevation"))
		assert_false(opening["state"]["board"].has("movement_timing"))
		assert_false(actors["player"].has("move_rate_bp"))
		assert_eq(opening["state"]["move_ticks_per_cell"], 20)
		assert_eq(StateHash.of(world), before)
		assert_false(Source.CONTENT_DIRECTORY.contains("d01"))


func test_source_rejects_wrong_identity_stale_pose_bad_cells_and_changed_blockers() -> void:
	var world := Arrivals.world_at_resident_cell([48, 7])
	assert_false(world.is_empty())
	if world.is_empty(): return
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	var binding := _binding([49, 7])
	var current := Source.project_source(world, geometry, binding)
	assert_true(current["ok"], current["diagnostic"])
	if not current["ok"]: return
	for change: Dictionary in [{"target_id": "npc.qinghe.shen_shuoshu"},
		{"floor_id": "floor_2"}, {"player_source_cell": [49.0, 7]},
		{"player_source_cell": [48, 7]}, {"player_source_cell": [47, 7]}]:
		var bad: Dictionary = binding.duplicate(true)
		bad.merge(change, true)
		assert_false(Source.project_source(world, geometry, bad)["ok"])
	var initial := World.new_hex_game(91)
	assert_false(Source.project_source(initial, geometry, binding)["ok"], "a resident still at home cannot become a tea enemy")
	var stale: Dictionary = current["setup_snapshot"].duplicate(true)
	stale["resident_life"]["cell"] = [49, 10]
	assert_false(Source.content_for_setup(world, geometry, binding, stale)["ok"])
	var bad_geometry: Dictionary = geometry.duplicate(true)
	for plane: Dictionary in bad_geometry["planes"]:
		if plane["site_id"] == Source.SITE_ID:
			plane["solid_cells"].erase([55, 6])
	assert_false(Source.project_source(world, bad_geometry, binding)["ok"], "an invented open table cell cannot silently change the authored source board")


func test_source_setup_ignores_allocated_world_cursor_and_detaches_returned_snapshots() -> void:
	var world := Arrivals.world_at_resident_cell([48, 7])
	assert_false(world.is_empty())
	if world.is_empty(): return
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	var binding := _binding([49, 7])
	var original := Source.project_source(world, geometry, binding)
	assert_true(original["ok"], original["diagnostic"])
	if not original["ok"]: return
	var rng := RngService.new(World.run_seed(world))
	rng.stream("battle").next_int(0, 2147483647)
	var allocated: Variant = Reducer.apply_with_dictionary_transitions(world, [], [
		{"target_path": "", "key": World.RNG_CURSORS_KEY, "expected": world[World.RNG_CURSORS_KEY],
			"value": World.encode_rng_cursors(rng.snapshot_cursors())}])
	assert_true(allocated is Dictionary)
	if not allocated is Dictionary: return
	var after := Source.project_source(allocated, geometry, binding)
	assert_true(after["ok"], after["diagnostic"])
	if not after["ok"]: return
	assert_eq(after["setup_snapshot"], original["setup_snapshot"])
	var before := StateHash.of(world)
	after["setup_snapshot"]["scene_binding"]["player_source_cell"][0] = -1
	after["setup_snapshot"]["geometry_projection"]["blocked_cells"].clear()
	assert_eq(StateHash.of(world), before)
	assert_eq(binding["player_source_cell"], [49, 7])
	assert_eq(original["setup_snapshot"]["geometry_projection"]["blocked_cells"].size(), 80)


func test_older_rules_scenarios_and_policy_serialize_without_any_retaliation_fields() -> void:
	var old: Dictionary = Loader.load_directory("res://labs/combat_rt_lab/data/rt_d01_mass_grave_source_v3")
	var rule: RtRulesetDef = old["rulesets"].values()[0]
	var roundtrip: RtRulesetDef = Rules.from_dict(rule.to_dict())
	assert_eq(rule.schema_version, 15)
	assert_eq(roundtrip.to_dict(), rule.to_dict())
	assert_false(rule.to_dict().has("civilian_retaliation_policy"))
	var state: Dictionary = Factory.begin(old, old["scenarios"].keys()[0], "rt.battle.civilian_old_path", 9)
	for actor: Dictionary in state["actors"].values():
		assert_false(actor.has(Civilian.TRIGGER))
		assert_false(actor.has(Civilian.STARTED))
	assert_false(state.has("escape_actor_id"))
	assert_false(old["scenarios"].values()[0].to_dict().has("escape_actor_id"))
	var injected: Dictionary = state.duplicate(true)
	for id: String in injected["actors"]:
		if injected["actors"][id]["side"] == "player":
			injected["escape_actor_id"] = id
			break
	assert_false(Codec.decode_checkpoint(_checkpoint(injected), old)["ok"], "old content cannot acquire a self-hashed escape role")
	assert_eq(Policy.version_for_state(state), "rt_policy_v2_self_shield")
	assert_eq(Civilian.state_diagnostic(state), "")
	var checkpoint := _checkpoint(state)
	assert_true(Codec.decode_checkpoint(checkpoint, old)["ok"])


func test_rules_and_scenario_require_the_explicit_versioned_retaliation_binding() -> void:
	var projected := _project()
	if projected.is_empty(): return
	var content: Dictionary = projected["content"]
	var rule: Dictionary = content["rulesets"][Source.RULESET_ID].to_dict()
	assert_eq(Rules.from_dict(rule).to_dict(), rule)
	rule["schema_version"] = 15
	assert_null(Rules.from_dict(rule))
	assert_push_error("未知键 'civilian_retaliation_policy'")
	var raw: Dictionary = content["scenarios"][Source.SCENARIO_ID].to_dict()
	raw["schema_version"] = 17
	raw.erase("escape_actor_id")
	assert_null(Scenario.from_dict(raw, content["rulesets"], content["decks"]))
	assert_push_error("civilian retaliation requires scenario18")
	raw["schema_version"] = 18
	assert_null(Scenario.from_dict(raw, content["rulesets"], content["decks"]))
	assert_push_error("scenario18 defeat_or_escape requires escape_actor_id")
	raw["escape_actor_id"] = "a_he"
	assert_null(Scenario.from_dict(raw, content["rulesets"], content["decks"]))
	assert_push_error("escape_actor_id must name an initial player-side actor")
	raw["escape_actor_id"] = "player"
	raw["units"][1][Civilian.TRIGGER] = "a_he"
	assert_null(Scenario.from_dict(raw, content["rulesets"], content["decks"]))
	assert_push_error("trigger must name an initial player-side actor")
	raw["units"][1][Civilian.TRIGGER] = "player"
	raw["units"][1]["control_mode"] = "manual"
	assert_null(Scenario.from_dict(raw, content["rulesets"], content["decks"]))
	assert_push_error("retaliation trigger requires an opted-in enemy NPC")


func test_waiting_npc_neither_schedules_policy_nor_accepts_direct_basic_or_card_attacks() -> void:
	var boot := _boot()
	if boot.is_empty(): return
	var state: Dictionary = boot["state"]
	var before_rng := _rngs(state)
	for _tick in range(20):
		var result := _step(state)
		state = result["state"]
		assert_eq(_events(result, "action_started"), [])
	assert_eq(state["actors"]["a_he"]["cell_x"], 2)
	assert_eq(state["actors"]["a_he"]["policy_pending_kind"], "")
	assert_eq(_rngs(state), before_rng)
	for command: Dictionary in [_command(state, "basic_attack", {"target_id": "player"}, "a_he"),
		_command(state, "play_prepared", {"card_instance_id": "a_he_self_defense_01", "target_id": "player"}, "a_he")]:
		command["seq"] = int(state["actors"]["a_he"]["last_command_seq"]) + 1
		var result := _step(state, [command])
		state = result["state"]
		assert_eq(_events(result, "action_started"), [])
		assert_false(result["diagnostics"].is_empty())
	assert_eq(state["actors"]["a_he"][Civilian.STARTED], -1)
	assert_eq(state["actors"]["player"]["stats"]["hp"], 120)
	assert_eq(_rngs(state), before_rng)


func test_guard_move_rejected_attack_and_draft_never_alert_the_civilian() -> void:
	for input: Array in [["guard", {}], ["move", {"cell": [3, 4]}],
		["basic_attack", {"target_id": "missing"}]]:
		var boot := _boot()
		if boot.is_empty(): return
		var state: Dictionary = boot["state"]
		assert_eq(state["actors"]["a_he"][Civilian.STARTED], -1, "opening draft did not alert")
		var result := _step(state, [_command(state, input[0], input[1])])
		assert_eq(result["state"]["actors"]["a_he"][Civilian.STARTED], -1)
		assert_eq(_events(result, "action_started"), [])


func test_authorized_basic_start_alerts_once_before_contact_then_retaliates_after_normal_delay() -> void:
	var boot := _boot()
	if boot.is_empty(): return
	var state: Dictionary = boot["state"]
	var result := _step(state, [_command(state, "basic_attack", {"target_id": "a_he"})])
	state = result["state"]
	assert_eq(state["actors"]["a_he"][Civilian.STARTED], 0)
	assert_eq(state["actors"]["a_he"]["stats"]["hp"], 72, "acceptance precedes contact")
	assert_eq(_events(result, "action_started").size(), 1)
	assert_eq(Policy.version_for_state(state), "rt_policy_v3_civilian_retaliation")
	var first_npc_tick := -1
	while int(state["combat_tick"]) < 12:
		result = _step(state)
		state = result["state"]
		for event: Dictionary in _events(result, "action_started"):
			if event["actor_id"] == "a_he": first_npc_tick = int(event["start_tick"])
	assert_eq(first_npc_tick, 7, "first post-alert evaluation plus the existing six-tick delay")
	assert_eq(state["actors"]["a_he"][Civilian.STARTED], 0)
	assert_eq(state["actors"]["a_he"]["stats"]["qi"], 0)
	assert_eq(state["actors"]["a_he"]["deck_state"]["in_flight"], ["a_he_self_defense_01"])


func test_attack_card_alerts_but_real_huqi_support_does_not() -> void:
	var boot := _boot()
	if boot.is_empty(): return
	var state: Dictionary = boot["state"]
	var head: String = state["actors"]["player"]["deck_state"]["prepared"][0]
	var result := _step(state, [_command(state, "play_prepared", {"card_instance_id": head, "target_id": "a_he"})])
	assert_eq(result["state"]["actors"]["a_he"][Civilian.STARTED], 0)
	# A synthetic kernel-only deck variant exercises the real supplied Huqi def.
	# It makes no source entitlement or acquisition claim.
	var content: Dictionary = boot["content"].duplicate()
	var scenario_raw: Dictionary = content["scenarios"][Source.SCENARIO_ID].to_dict()
	var deck_id: String = scenario_raw["units"][0]["deck_id"]
	var support_deck: RtDeckDef = Deck.from_dict({"schema_version": 3, "id": deck_id,
		"ruleset_id": Source.RULESET_ID, "cards": [{"instance_id": "civilian_huqi_test",
			"skill_id": "rt.skill.huqishi"}]}, content["rulesets"], content["skills"])
	content["decks"] = content["decks"].duplicate()
	content["decks"][deck_id] = support_deck
	content["scenarios"] = {Source.SCENARIO_ID: Scenario.from_dict(scenario_raw, content["rulesets"], content["decks"])}
	content["content_hash"] = _content_hash(content)
	state = _draft(Factory.begin(content, Source.SCENARIO_ID, "rt.battle.civilian_huqi_only", 47))
	result = _step(state, [_command(state, "play_prepared", {"card_instance_id": "civilian_huqi_test", "target_id": "player"})])
	assert_eq(_events(result, "action_started")[0]["action_kind"], "support")
	assert_eq(result["state"]["actors"]["a_he"][Civilian.STARTED], -1)
	assert_eq(result["state"]["actors"]["player"]["stats"]["qi"], 54)


func test_accepted_start_remains_alerting_when_the_actual_deterministic_hit_roll_misses() -> void:
	var base := _project()
	if base.is_empty(): return
	var found := false
	for seed in range(128):
		var state := _draft(Factory.begin(base["content"], Source.SCENARIO_ID, "rt.battle.civilian_miss", seed))
		var actor: Dictionary = state["actors"]["player"]
		var roll := RngService.new(int(actor["hit_rng_seed"])).stream("battle").next_int(1, 10000)
		if roll <= 8100: continue
		var result := _step(state, [_command(state, "basic_attack", {"target_id": "a_he"})])
		state = result["state"]
		assert_eq(state["actors"]["a_he"][Civilian.STARTED], 0)
		while int(state["combat_tick"]) <= 10:
			result = _step(state)
			state = result["state"]
			if not _events(result, "miss").is_empty():
				found = true
		assert_true(found, "the predicted existing hit stream is exercised by a real missed contact")
		assert_eq(state["actors"]["a_he"]["stats"]["hp"], 72)
		assert_eq(state["actors"]["a_he"][Civilian.STARTED], 0)
		break
	assert_true(found, "bounded deterministic seed search must exercise a miss")


func test_codec_binds_retaliation_marker_trigger_mode_and_loaded_content_gate() -> void:
	var boot := _boot()
	if boot.is_empty(): return
	var state: Dictionary = boot["state"]
	for mutation: Dictionary in [{Civilian.STARTED: 0}, {Civilian.STARTED: 0.0},
		{Civilian.STARTED: -2}, {Civilian.TRIGGER: "missing"}, {"control_mode": "auto"}]:
		var bad: Dictionary = state.duplicate(true)
		bad["actors"]["a_he"].merge(mutation, true)
		assert_false(Codec.capture_checkpoint(bad)["ok"])
	for role: Variant in ["a_he", "missing", 1]:
		var bad: Dictionary = state.duplicate(true)
		bad["escape_actor_id"] = role
		assert_false(Codec.capture_checkpoint(bad)["ok"])
	var no_role: Dictionary = state.duplicate(true)
	no_role.erase("escape_actor_id")
	assert_false(Codec.decode_checkpoint(_checkpoint(no_role), boot["content"])["ok"], "loaded scenario requires its designated escape actor")
	var missing: Dictionary = state.duplicate(true)
	missing["actors"]["a_he"].erase(Civilian.STARTED)
	assert_false(Codec.capture_checkpoint(missing)["ok"])
	var forged: Dictionary = state.duplicate(true)
	forged["actors"]["a_he"].erase(Civilian.TRIGGER)
	forged["actors"]["a_he"].erase(Civilian.STARTED)
	assert_false(Codec.decode_checkpoint(_checkpoint(forged), boot["content"])["ok"], "self-hash cannot erase scenario-bound neutrality")
	assert_true(Codec.decode_checkpoint(_checkpoint(state), boot["content"])["ok"])


func test_replay_recomputes_the_accepted_alert_and_refuses_self_hashed_event_forgery() -> void:
	var boot := _boot()
	if boot.is_empty(): return
	var state: Dictionary = boot["state"]
	var checkpoint := _checkpoint(state)
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	var commands: Array = [_command(state, "basic_attack", {"target_id": "a_he"})]
	var result := _step(state, commands)
	transcript = Codec.append_step(transcript, state, commands, result)["transcript"]
	var verified := Replay.verify(checkpoint, boot["content"], transcript)
	assert_true(verified["ok"], verified["diagnostic"])
	if not verified["ok"]: return
	assert_eq(verified["state"]["actors"]["a_he"][Civilian.STARTED], 0)
	var forged: Dictionary = transcript.duplicate(true)
	forged["steps"][0]["events"][0]["target_id"] = "player"
	forged["steps"][0]["event_hash"] = StateHash.of(forged["steps"][0]["events"])
	assert_false(Replay.verify(checkpoint, boot["content"], forged)["ok"])


func test_the_only_authored_escape_requires_a_real_walk_then_the_existing_hold() -> void:
	var boot := _boot()
	if boot.is_empty(): return
	var state: Dictionary = boot["state"]
	var path := Grid.best_path(state["board"], [3, 3], [[7, 14]], ["2,3=a_he"])
	assert_false(path.is_empty())
	if path.is_empty(): return
	for cell: Array in path["positions"].slice(1):
		state = _step(state, [_command(state, "move", {"cell": cell})])["state"]
		while state["actors"]["player"]["is_moving"]:
			state = _step(state)["state"]
	assert_eq(state["actors"]["player"]["cell_x"], 7)
	assert_eq(state["actors"]["player"]["cell_y"], 14)
	assert_eq(state["terminal_result"], "")
	var held := 0
	while state["terminal_result"] == "" and held < 90:
		state = _step(state)["state"]
		held += 1
	assert_true(state["actors"]["player"]["is_escaped"])
	assert_eq(state["actors"]["player"]["escape_progress"], 90)
	assert_eq(state["terminal_result"], "escape", "real source player reaches the escape terminal, not merely an escaped flag")
	var after: Dictionary = _step(state)["state"]
	assert_eq(after["terminal_result"], "escape", "a later drained step cannot turn escape into defeat")
	assert_eq(after, state)
	assert_eq(state["actors"]["a_he"][Civilian.STARTED], -1)


func _binding(player_cell: Array) -> Dictionary:
	return {"schema_version": 1, "target_id": Source.TARGET_ID, "site_id": Source.SITE_ID,
		"floor_id": Source.FLOOR_ID, "player_source_cell": player_cell.duplicate()}


func _project() -> Dictionary:
	var world := Arrivals.world_at_resident_cell([48, 7])
	assert_false(world.is_empty(), "actual cooking arrival is required")
	if world.is_empty(): return {}
	var result := Source.project_source(world, QingheTownLayout.life_geometry(), _binding([49, 7]))
	assert_true(result["ok"], result["diagnostic"])
	return result if result["ok"] else {}


func _boot() -> Dictionary:
	var projected := _project()
	if projected.is_empty(): return {}
	return {"state": _draft(Factory.begin(projected["content"], Source.SCENARIO_ID,
		"rt.battle.civilian_kernel", 47)), "content": projected["content"]}


func _draft(initial: Dictionary) -> Dictionary:
	var commands: Array = []
	for id: String in initial["draft_pending_actors"]:
		var candidates: Array = initial["actors"][id]["deck_state"]["candidates"]
		commands.append(_command(initial, "draft_commit", {"card_instance_ids": candidates.slice(0, mini(3, candidates.size()))}, id))
	return _step(initial, commands)["state"]


func _command(state: Dictionary, kind: String, payload: Dictionary, id: String = "player") -> Dictionary:
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": int(state["actors"][id]["last_command_seq"]) + 1, "request_id": "civilian_%s_%d" % [id, int(state["combat_tick"])],
		"actor_id": id, "source": "npc" if id == "a_he" else "manual", "kind": kind, "payload": payload}


func _step(state: Dictionary, commands: Array = []) -> Dictionary:
	var before := StateHash.of(state)
	var result := Step.step(state, commands)
	assert_true(result["ok"], str(result.get("diagnostic", "")))
	assert_eq(StateHash.of(state), before)
	return result


func _checkpoint(state: Dictionary) -> String:
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured["ok"], captured.get("diagnostic", ""))
	return Codec.encode_checkpoint(captured["checkpoint"]) if captured["ok"] else ""


func _events(result: Dictionary, kind: String) -> Array:
	return result.get("events", []).filter(func(event: Dictionary) -> bool: return event.get("kind", "") == kind)


func _rngs(state: Dictionary) -> Array:
	var result: Array = []
	for actor: Dictionary in state["actors"].values():
		for key: String in ["deck_rng_cursor", "effect_rng_cursor", "hit_rng_cursor"]:
			result.append(actor.get(key, ""))
	return result


func _content_hash(content: Dictionary) -> String:
	var raw := {"protocol": "civilian_synthetic_support_test"}
	for kind: String in ["rulesets", "skills", "decks", "scenarios"]:
		raw[kind] = {}
		for id: String in content[kind]: raw[kind][id] = content[kind][id].to_dict()
	return StateHash.of(raw)
