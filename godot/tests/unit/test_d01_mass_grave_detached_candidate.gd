extends GutTest
## Source-backed D01 experiment only; never exercises world Start or rewards.

const Factory = preload("res://game/battle/d01_mass_grave_candidate_factory.gd")
const Readiness = preload("res://game/battle/d01_encounter_readiness.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const ObservationRules = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const PolicyRules = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")


func test_detached_source_trial_has_three_distinct_actors_and_pinned_inputs() -> void:
	var world := _mass_grave_state()
	var world_hash := StateHash.of(world)
	var setup := _live_setup(world)
	assert_not_null(setup)
	if setup == null:
		return
	var inspected := Readiness.inspect(world, Readiness.TRIGGER_ID, setup)
	assert_true(inspected["ok"])
	var content_value: Variant = ContentLoader.load_directory(Factory.CONTENT_DIR)
	assert_true(content_value is Dictionary)
	if not (content_value is Dictionary):
		return
	var content: Dictionary = content_value
	var candidate: Dictionary = Factory.begin(world, Readiness.TRIGGER_ID, setup,
		"rt.battle.d01_mass_grave_source_trial", 2701)
	assert_true(candidate["ok"], str(candidate.get("reason", "")))
	if not candidate["ok"]:
		return
	assert_true(candidate["candidate_only"])
	assert_false(candidate["world_entry_allowed"])
	assert_eq(StateHash.of(world), world_hash,
		"candidate construction cannot mutate the canonical world state")
	assert_eq(candidate["source_setup_hash"], inspected["setup_hash"])
	assert_eq(candidate["source_arena_hash"], inspected["arena_hash"])
	assert_eq(candidate["authored_arena_hash"], inspected["authored_arena_hash"])
	assert_eq(candidate["geometry_projection_hash"], inspected["geometry_projection_hash"])
	assert_eq(candidate["source_definitions_hash"], inspected["source_definitions_hash"])
	assert_eq(candidate["source_profiles_hash"], inspected["source_profiles_hash"])
	assert_eq(candidate["candidate_content_hash"], content["content_hash"])
	assert_ne(candidate["source_arena_hash"], candidate["candidate_topology_hash"],
		"the detached RT board has a separate topology identity")
	assert_eq(candidate["setup_hash"], StateHash.of(candidate["setup_snapshot"]))
	var state: Dictionary = candidate["state"]
	assert_eq(state["content_hash"], content["content_hash"])
	assert_eq(state["scenario_id"], Factory.SCENARIO_ID)
	assert_eq(state["actors"].keys().size(), 3)
	assert_eq(state["board"]["terrain"], ["...", "...", "#.#", "...", "...", "..."])
	assert_eq(candidate["setup_snapshot"]["trial_policies"]["grid"],
		"d01_center_throat_two_blocked_markers_v1")
	var player: Dictionary = state["actors"]["player"]
	var robber_a: Dictionary = state["actors"]["robber_a"]
	var robber_b: Dictionary = state["actors"]["robber_b"]
	assert_eq([player["cell_x"], player["cell_y"]], [1, 1])
	assert_eq([robber_a["cell_x"], robber_a["cell_y"]], [0, 4])
	assert_eq([robber_b["cell_x"], robber_b["cell_y"]], [2, 4])
	assert_eq(player["stats"], {"hp": 120, "hp_max": 120, "qi": 60,
		"qi_max": 60, "poise": 40, "poise_max": 40, "attack": 4,
		"defense": 2, "evasion": 8, "speed": 14})
	assert_eq(robber_a["stats"], {"hp": 120, "hp_max": 120, "qi": 10,
		"qi_max": 10, "poise": 25, "poise_max": 25, "attack": 1,
		"defense": 1, "evasion": 3, "speed": 8})
	assert_eq(robber_b["stats"], {"hp": 120, "hp_max": 120, "qi": 10,
		"qi_max": 10, "poise": 25, "poise_max": 25, "attack": 1,
		"defense": 1, "evasion": 3, "speed": 7})
	assert_eq(player["passive_charges_remaining"], 3)
	assert_eq([player["qi_regen_per_legacy_turn"],
		robber_a["qi_regen_per_legacy_turn"], robber_b["qi_regen_per_legacy_turn"]],
		[6, 1, 1])
	assert_eq(player["deck_state"]["all_instances"].size(), 8)
	assert_eq(robber_a["deck_state"]["all_instances"].size(), 2)
	assert_eq(robber_b["deck_state"]["all_instances"].size(), 2)
	assert_ne(robber_a["deck_rng_seed"], robber_b["deck_rng_seed"],
		"the shared loadout must still yield independent actor-local deck streams")
	var repeated: Dictionary = Factory.begin(world, Readiness.TRIGGER_ID, setup,
		"rt.battle.d01_mass_grave_source_trial", 2701)
	assert_true(repeated["ok"])
	if repeated["ok"]:
		assert_eq(StateHash.of(repeated["state"]), StateHash.of(state),
			"same source, battle ID and seed construct the same deterministic state")


func test_detached_cards_preserve_source_target_selectors_without_invented_roles() -> void:
	var world := _mass_grave_state()
	var candidate: Dictionary = Factory.begin(world, Readiness.TRIGGER_ID, _live_setup(world),
		"rt.battle.d01_mass_grave_targets", 2702)
	assert_true(candidate["ok"], str(candidate.get("reason", "")))
	if not candidate["ok"]:
		return
	var state: Dictionary = candidate["state"]
	var player: Dictionary = state["actors"]["player"]
	var robber_a: Dictionary = state["actors"]["robber_a"]
	var robber_b: Dictionary = state["actors"]["robber_b"]
	var hero_policies: Dictionary = player["deck_state"]["target_policy_by_instance"]
	assert_eq(hero_policies["d01_hero_liuye_01"], "priority_controller")
	assert_eq(hero_policies["d01_hero_liuye_02"], "priority_controller")
	for robber: Dictionary in [robber_a, robber_b]:
		var policies: Dictionary = robber["deck_state"]["target_policy_by_instance"]
		assert_eq(policies["d01_robber_liuye_01"], "nearest_enemy")
		assert_eq(policies["d01_robber_liuye_02"], "nearest_enemy")
		assert_eq(robber.get("target_roles", []), [])
	var hero_view: Dictionary = ObservationRules.observe(state, "player")
	var hero_actor: Dictionary = PolicyRules.state_actor_from_observation(hero_view, "player")
	assert_eq(PolicyRules._select_target_by_policy(hero_view, hero_actor,
		"priority_controller"), {},
		"neither source robber has a controller role for Chen Yu's Liuye card")
	for robber_id in ["robber_a", "robber_b"]:
		var robber_view: Dictionary = ObservationRules.observe(state, robber_id)
		var robber_actor: Dictionary = PolicyRules.state_actor_from_observation(robber_view, robber_id)
		assert_eq(PolicyRules._select_target_by_policy(robber_view, robber_actor,
			"nearest_enemy").get("actor_id", ""), "player")


func test_manual_and_assist_can_explicitly_play_role_preferring_liuye_on_a_legal_robber() -> void:
	var world := _mass_grave_state()
	var world_hash := StateHash.of(world)
	for mode in ["manual", "assist"]:
		var candidate := _candidate_with_offered_liuye(world, "d01_explicit_%s" % mode)
		assert_true(candidate.get("ok", false), str(candidate.get("reason", "")))
		if not candidate.get("ok", false):
			return
		var state: Dictionary = candidate["state"]
		var liuye := _offered_liuye(state)
		assert_ne(liuye, "")
		assert_eq(state["actors"]["player"]["deck_state"]["target_policy_by_instance"][liuye],
			"priority_controller")
		assert_eq(state["actors"]["robber_a"].get("target_roles", []), [])
		var draft_commands := _draft_commands(state)
		for command in draft_commands:
			command["payload"]["card_instance_ids"] = [liuye] if command["actor_id"] == "player" else []
		var draft := BattleStep.step(state, draft_commands)
		assert_true(draft.get("ok", false), str(draft.get("diagnostics", [])))
		if not draft.get("ok", false):
			return
		state = draft["state"]
		assert_eq(state["phase"], "action")
		assert_eq(state["actors"]["player"]["deck_state"]["prepared"], [liuye])

		# Move on the actual D01 board; the source opening diagonal is outside the
		# card's cardinal range, and this west cell aligns with robber A's lane.
		var approach := BattleStep.step(state, [_command(state, "player", "manual",
			"move", {"cell": [0, 1]}, "align")])
		assert_true(approach.get("ok", false), str(approach.get("diagnostics", [])))
		if not approach.get("ok", false):
			return
		state = approach["state"]
		for tick in 18:
			if _actor_cell(state, "player") == [0, 1]:
				break
			var next := BattleStep.step(state, [])
			assert_true(next.get("ok", false), "D01 approach failed at tick %d" % tick)
			if not next.get("ok", false):
				return
			state = next["state"]
		assert_eq(_actor_cell(state, "player"), [0, 1])
		if mode == "assist":
			var switched := BattleStep.step(state, [_command(state, "player", "manual",
				"set_mode", {"mode": "assist"}, "assist")])
			assert_true(switched.get("ok", false), str(switched.get("diagnostics", [])))
			if not switched.get("ok", false):
				return
			state = switched["state"]
		assert_eq(state["actors"]["player"]["control_mode"], mode)
		var robber_cell := _actor_cell(state, "robber_a")
		assert_eq(robber_cell[0], 0, "the real source robber must remain in the aligned lane")
		assert_true(robber_cell[1] > 1 and robber_cell[1] <= 4,
			"robber A must be a living legal target within Liuye's three-cell range")
		var refused := BattleStep.step(state, [_command(state, "player", "manual",
			"play_prepared", {"card_instance_id": liuye, "target_id": "player"},
			"self_refused_%s" % mode)])
		assert_true(refused.get("ok", false))
		if refused.get("ok", false):
			assert_true((refused["state"]["actors"]["player"]["deck_state"]["prepared"]
				as Array).has(liuye), "an illegal same-side aim leaves the card prepared")
			assert_eq(refused["state"]["actors"]["player"]["action_card_instance_id"], "")
		var played := BattleStep.step(state, [_command(state, "player", "manual",
			"play_prepared", {"card_instance_id": liuye, "target_id": "robber_a"},
			"explicit_%s" % mode)])
		assert_true(played.get("ok", false), str(played.get("diagnostics", [])))
		if not played.get("ok", false):
			return
		var after: Dictionary = played["state"]
		assert_eq(after["actors"]["player"]["action_target_id"], "robber_a")
		assert_eq(after["actors"]["player"]["action_card_instance_id"], liuye)
		assert_true((after["actors"]["player"]["deck_state"]["in_flight"] as Array).has(liuye))
		assert_false((after["actors"]["player"]["deck_state"]["prepared"] as Array).has(liuye))
		assert_eq(after["board"]["terrain"][2], "#.#")
		assert_eq([after["actors"]["player"]["action_facing_x"],
			after["actors"]["player"]["action_facing_y"]], [0, 1],
			"range accepts the aligned target and fixes the shot toward the west grave marker")
		var robber_hp_before := int(after["actors"]["robber_a"]["stats"]["hp"])
		var shot_spawned := false
		var blocked_expiration := false
		var projectile_contact := false
		for tick in 40:
			var progressed := BattleStep.step(after, [])
			assert_true(progressed.get("ok", false),
				"D01 grave-marker shot failed at tick %d" % tick)
			if not progressed.get("ok", false):
				return
			after = progressed["state"]
			for event_value: Variant in progressed["events"]:
				var event: Dictionary = event_value
				if String(event.get("actor_id", "")) == "player" \
						and String(event.get("kind", "")) == "projectile_spawned":
					shot_spawned = true
				if String(event.get("kind", "")) == "projectile_expired" \
						and String(event.get("reason", "")) == "blocked_or_out_of_bounds":
					blocked_expiration = true
				if String(event.get("kind", "")) == "projectile_contact":
					projectile_contact = true
			if blocked_expiration:
				break
		assert_true(shot_spawned, "the accepted source card must release a real projectile")
		assert_true(blocked_expiration,
			"the west grave marker stops the released shot on the detached D01 board")
		assert_false(projectile_contact,
			"the blocked lane cannot credit an opponent contact")
		assert_eq(int(after["actors"]["robber_a"]["stats"]["hp"]), robber_hp_before)
		assert_eq(StateHash.of(world), world_hash,
			"explicit detached card play cannot mutate the Mass Grave world state")


func test_auto_skips_unmatched_controller_card_through_d01_reducer_ticks() -> void:
	var world := _mass_grave_state()
	var candidate := _candidate_with_offered_liuye(world, "d01_auto_no_controller")
	assert_true(candidate.get("ok", false), str(candidate.get("reason", "")))
	if not candidate.get("ok", false):
		return
	var state: Dictionary = candidate["state"]
	var liuye := _offered_liuye(state)
	var draft_commands := _draft_commands(state)
	for command in draft_commands:
		command["payload"]["card_instance_ids"] = [liuye] if command["actor_id"] == "player" else []
	var draft := BattleStep.step(state, draft_commands)
	assert_true(draft.get("ok", false), str(draft.get("diagnostics", [])))
	if not draft.get("ok", false):
		return
	state = draft["state"]
	var switched := BattleStep.step(state, [_command(state, "player", "manual",
		"set_mode", {"mode": "auto"}, "auto")])
	assert_true(switched.get("ok", false), str(switched.get("diagnostics", [])))
	if not switched.get("ok", false):
		return
	state = switched["state"]
	assert_eq(state["actors"]["player"]["control_mode"], "auto")
	var observation := ObservationRules.observe(state, "player")
	var own := PolicyRules.state_actor_from_observation(observation, "player")
	assert_eq(PolicyRules._select_target_by_policy(observation, own,
		"priority_controller"), {})
	assert_ne(PolicyRules._choose_action(observation, "player", "auto").get("kind", ""),
		"play_prepared", "auto cannot reinterpret Liuye as nearest-enemy")
	var seq_before := int(state["actors"]["player"]["last_command_seq"])
	for tick in 12:
		var result := BattleStep.step(state, [])
		assert_true(result.get("ok", false), "D01 auto step failed at tick %d" % tick)
		if not result.get("ok", false):
			return
		state = result["state"]
		for event_value: Variant in result["events"]:
			var event: Dictionary = event_value
			assert_false(String(event.get("kind", "")) == "action_started" \
				and String(event.get("actor_id", "")) == "player" \
				and String(state["actors"]["player"].get("action_card_instance_id", "")) == liuye,
				"auto must not launch the unmatched role-bound card")
	assert_gt(int(state["actors"]["player"]["last_command_seq"]), seq_before,
		"the auto fallback must issue a real reducer command")
	assert_true((state["actors"]["player"]["deck_state"]["prepared"] as Array).has(liuye))


func test_detached_kernel_advances_both_robbers_deterministically() -> void:
	var world := _mass_grave_state()
	var candidate: Dictionary = Factory.begin(world, Readiness.TRIGGER_ID, _live_setup(world),
		"rt.battle.d01_mass_grave_step_probe", 2705)
	assert_true(candidate["ok"], str(candidate.get("reason", "")))
	if not candidate["ok"]:
		return
	var opening: Dictionary = BattleStep.step(candidate["state"],
		_draft_commands(candidate["state"]))
	assert_true(opening.get("ok", false), str(opening.get("diagnostics", [])))
	if not opening.get("ok", false):
		return
	assert_eq(opening["state"]["phase"], "action")
	var first: Dictionary = opening["state"]
	var replay: Dictionary = opening["state"]
	for tick in 90:
		var result: Dictionary = BattleStep.step(first, [])
		var replay_result: Dictionary = BattleStep.step(replay, [])
		assert_true(result.get("ok", false), "D01 trial must advance at tick %d" % tick)
		assert_true(replay_result.get("ok", false), "D01 replay must advance at tick %d" % tick)
		if not result.get("ok", false) or not replay_result.get("ok", false):
			return
		first = result["state"]
		replay = replay_result["state"]
	assert_eq(first["combat_tick"], 90)
	assert_eq(StateHash.of(first), StateHash.of(replay))
	assert_gt(int(first["actors"]["robber_a"]["last_command_seq"]), 0)
	assert_gt(int(first["actors"]["robber_b"]["last_command_seq"]), 0)
	assert_eq(first["actors"].keys().size(), 3)


func test_live_hp_and_qi_change_candidate_but_do_not_rewrite_source_definitions() -> void:
	var world := _mass_grave_state()
	var baseline: Dictionary = Factory.begin(world, Readiness.TRIGGER_ID, _live_setup(world),
		"rt.battle.d01_mass_grave_resource_probe", 2703)
	assert_true(baseline["ok"])
	if not baseline["ok"]:
		return
	var depleted := world.duplicate(true)
	((depleted["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 95
	(depleted["player"] as Dictionary)[SkeletonGameState.PLAYER_CURRENT_QI_KEY] = 19
	assert_true(SkeletonGameState.is_valid(depleted))
	var depleted_hash := StateHash.of(depleted)
	var changed: Dictionary = Factory.begin(depleted, Readiness.TRIGGER_ID, _live_setup(depleted),
		"rt.battle.d01_mass_grave_resource_probe", 2703)
	assert_true(changed["ok"], str(changed.get("reason", "")))
	if not changed["ok"]:
		return
	assert_eq(changed["state"]["actors"]["player"]["stats"]["hp"], 95)
	assert_eq(changed["state"]["actors"]["player"]["stats"]["qi"], 19)
	assert_eq(changed["source_definitions_hash"], baseline["source_definitions_hash"])
	assert_ne(changed["source_setup_hash"], baseline["source_setup_hash"])
	assert_ne(changed["source_world_hash"], baseline["source_world_hash"])
	assert_ne(changed["setup_hash"], baseline["setup_hash"])
	assert_eq(StateHash.of(depleted), depleted_hash)


func test_detached_factory_refuses_wrong_route_and_forged_source_setup() -> void:
	var world := _mass_grave_state()
	var setup := _live_setup(world)
	assert_not_null(setup)
	if setup == null:
		return
	var before := StateHash.of(world)
	var wrong_trigger: Dictionary = Factory.begin(world, "enc.qinghe.duel_rival", setup,
		"rt.battle.d01_wrong_trigger", 2704)
	assert_false(wrong_trigger["ok"])
	var wrong_tile := world.duplicate(true)
	wrong_tile["player_tile"] = SkeletonGameState.WORLD_START_TILE
	assert_false(Factory.begin(wrong_tile, Readiness.TRIGGER_ID, setup,
		"rt.battle.d01_wrong_tile", 2704)["ok"])
	var forged_data: Dictionary = setup.to_dict()
	forged_data["units"][1]["cell"] = [1, 1]
	var forged := EncounterSetup.from_dict(forged_data)
	assert_not_null(forged)
	if forged != null:
		var rejected: Dictionary = Factory.begin(world, Readiness.TRIGGER_ID, forged,
			"rt.battle.d01_forged_setup", 2704)
		assert_false(rejected["ok"])
		assert_eq(rejected["state"], {})
	assert_eq(StateHash.of(world), before)


func test_detached_trial_refuses_source_standoff_footprint_or_contact_drift() -> void:
	var source := BattleAssembler.load_arena(Readiness.TOPOLOGY_ID)
	assert_not_null(source)
	if source == null:
		return
	assert_true(Factory._source_standoff_matches_trial(source))
	var widened_data := source.to_dict().duplicate(true)
	widened_data["zones"][0]["width"] = 4
	var widened := TacticalMapSpec.from_dict(widened_data)
	assert_not_null(widened)
	if widened != null:
		assert_false(Factory._source_standoff_matches_trial(widened),
			"the fixed 3x6 RT board cannot represent a widened source zone")
	var contact_data := source.to_dict().duplicate(true)
	contact_data["contact_edges"] = []
	var disconnected := TacticalMapSpec.from_dict(contact_data)
	assert_not_null(disconnected)
	if disconnected != null:
		assert_false(Factory._source_standoff_matches_trial(disconnected),
			"the center-throat projection cannot inherit a removed source contact")
	var changed_capacity_data := source.to_dict().duplicate(true)
	changed_capacity_data["enemy_max_onfield"] = 2
	var changed_capacity := TacticalMapSpec.from_dict(changed_capacity_data)
	assert_not_null(changed_capacity)
	if changed_capacity != null:
		assert_false(Factory._source_standoff_matches_trial(changed_capacity),
			"source deployment capacity is part of the detached assumption")


func _mass_grave_state() -> Dictionary:
	var state := SkeletonGameState.new_game(27)
	state["player_tile"] = Readiness.TILE_ID
	return state


func _live_setup(world: Dictionary) -> EncounterSetup:
	return SkeletonMain.world_battle_setup(Readiness.TRIGGER_ID, world,
		SkeletonGameState.load_item_defs())


func _draft_commands(state: Dictionary) -> Array[Dictionary]:
	var commands: Array[Dictionary] = []
	for actor_id_value in state["draft_pending_actors"]:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var candidates: Array = actor["deck_state"]["candidates"]
		var count := mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
		commands.append({"schema_version": 1, "battle_id": String(state["battle_id"]),
			"delivery_tick": int(state["combat_tick"]),
			"seq": int(actor["last_command_seq"]) + 1,
			"request_id": "d01_open_%s" % actor_id, "actor_id": actor_id,
			"source": "manual" if actor_id == "player" else "npc",
			"kind": "draft_commit", "payload": {"card_instance_ids": candidates.slice(0, count)}})
	return commands


func _candidate_with_offered_liuye(world: Dictionary, label: String) -> Dictionary:
	var setup := _live_setup(world)
	for seed in range(2700, 2710):
		var candidate: Dictionary = Factory.begin(world, Readiness.TRIGGER_ID, setup,
			"rt.battle.%s_%d" % [label, seed], seed)
		if not bool(candidate.get("ok", false)) or not _offered_liuye(candidate["state"]).is_empty():
			return candidate
	return {"ok": false, "reason": "no source Liuye card appeared in ten fixed D01 opening seeds"}


func _offered_liuye(state: Dictionary) -> String:
	var deck: Dictionary = state["actors"]["player"]["deck_state"]
	for instance_value: Variant in deck["candidates"]:
		var instance_id := String(instance_value)
		if String(deck["skill_by_instance"].get(instance_id, "")) == \
				"rt.skill.world_candidate_liuye_feidao":
			return instance_id
	return ""


func _actor_cell(state: Dictionary, actor_id: String) -> Array:
	var actor: Dictionary = state["actors"][actor_id]
	return [int(actor["cell_x"]), int(actor["cell_y"])]


func _command(state: Dictionary, actor_id: String, source: String,
		kind: String, payload: Dictionary, suffix: String) -> Dictionary:
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(state["actors"][actor_id]["last_command_seq"]) + 1,
		"request_id": "d01_%s_%d" % [suffix, int(state["combat_tick"])],
		"actor_id": actor_id, "source": source, "kind": kind, "payload": payload}
