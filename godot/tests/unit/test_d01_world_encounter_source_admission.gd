extends GutTest
## Source assembly and replay proof, without a world Start/save/reward writer.

const Admission = preload("res://game/battle/d01_world_encounter_source_admission.gd")
const Readiness = preload("res://game/battle/d01_encounter_readiness.gd")
const SourceAttack = preload("res://labs/combat_rt_lab/runtime/rt_source_attack_rules.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")


func test_unarmed_source_request_has_real_roster_geometry_resources_and_no_world_mutation() -> void:
	var world := _world()
	world["player"]["stats"]["hp"] = 95
	world["player"]["current_qi"] = 19
	var before := StateHash.of(world)
	var plan := Admission.plan_start(world)
	assert_true(plan["ok"], plan["diagnostic"])
	if not plan["ok"]:
		return
	assert_false(plan["world_entry_allowed"])
	assert_true(plan["source_mapping_complete"])
	assert_true(plan.is_read_only())
	assert_true(plan["request"].is_read_only())
	assert_eq(plan["request"]["context_kind"], "ordinary_encounter")
	assert_eq(plan["request"]["trigger_id"], "enc.qinghe.grave_robbers")
	assert_eq(plan["request"]["encounter_id"], "encounter.qinghe.grave_robbers")
	assert_eq(plan["request"]["participant_map"], Admission.PARTICIPANT_MAP)
	assert_eq(plan["request"]["return_context"], {"screen_id": "world", "tile_id": Readiness.TILE_ID})
	var scenario: Dictionary = plan["request"]["setup_snapshot"]["scenario"]
	assert_eq(scenario["schema_version"], 16)
	assert_eq(scenario["terrain"], ["...", "...", "#.#", "...", "...", "..."])
	assert_false(scenario.has("elevation"))
	assert_false(scenario.has("lightness_links"))
	assert_eq(scenario["units"].size(), 3)
	assert_eq(scenario["units"][0]["stats"]["hp"], 95)
	assert_eq(scenario["units"][0]["stats"]["qi"], 19)
	assert_false(scenario["units"][0].has(SourceAttack.PROFILE_KEY))
	var opening := Admission.build_opening(world, plan["request"], "rt.battle.d01_source_opening", 2701)
	assert_true(opening["ok"], opening["diagnostic"])
	if opening["ok"]:
		assert_eq(opening["state"]["actors"]["player"]["stats"]["hp"], 95)
		assert_ne(opening["state"]["actors"]["robber_a"]["deck_rng_seed"],
			opening["state"]["actors"]["robber_b"]["deck_rng_seed"])
	assert_eq(StateHash.of(world), before)
	assert_eq(Loader.load_directory(Admission.CONTENT_DIRECTORY)["content_hash"], Admission.CONTENT_HASH)


func test_actual_guaranteed_drop_equips_with_stats_and_live_beishui_profile_once() -> void:
	var world := _sword_world()
	world["player"]["stats"]["hp"] = 111
	var before := StateHash.of(world)
	var plan := Admission.plan_start(world)
	assert_true(plan["ok"], plan["diagnostic"])
	if not plan["ok"]:
		return
	assert_eq(plan["request"]["scenario_id"], Admission.SWORD_SCENARIO_ID)
	var unit: Dictionary = plan["request"]["setup_snapshot"]["scenario"]["units"][0]
	assert_eq(unit["stats"]["attack"], 6)
	assert_eq(unit["stats"]["speed"], 13)
	assert_eq(unit["source_status_ids"], ["status.beishui"])
	assert_eq(unit[SourceAttack.PROFILE_KEY], {"source_status_id": "status.beishui",
		"source_attack": 32, "source_ramp_cap": 60, "damage_scale_divisor": 5})
	assert_eq(SourceAttack.effective_attack(unit, true)["attack"], 7,
		"source32+floor(60*9/120)=36, then one /5 gives7")
	assert_eq(world["player"]["stats"]["attack"], 24)
	assert_eq(world["player"]["stats"]["speed"], 14)
	var again := Admission.plan_start(world)
	assert_eq(again, plan)
	assert_eq(StateHash.of(world), before)


func test_dynamic_source_attack_restores_only_after_independent_world_setup_projection() -> void:
	var world := _sword_world()
	world["player"]["stats"]["attack"] = 29
	var plan := Admission.plan_start(world)
	assert_true(plan["ok"], plan["diagnostic"])
	if not plan["ok"]:
		return
	var setup: Dictionary = plan["request"]["setup_snapshot"]
	assert_eq(setup["scenario"]["units"][0][SourceAttack.PROFILE_KEY]["source_attack"], 37)
	var prepared := Admission.content_for_setup(world, setup)
	assert_true(prepared["ok"], prepared["diagnostic"])
	var opening := Admission.build_opening(world, plan["request"], "rt.battle.d01_dynamic_source", 2702)
	assert_true(opening["ok"], opening["diagnostic"])
	if not opening["ok"]:
		return
	assert_true(Codec.decode_checkpoint(opening["checkpoint_payload"], prepared["content"])["ok"])
	var templates: Dictionary = Loader.load_directory(Admission.CONTENT_DIRECTORY)
	assert_false(Codec.decode_checkpoint(opening["checkpoint_payload"], templates)["ok"],
		"a static sword template is not the authority for changed live source attack")
	var forged := setup.duplicate(true)
	forged["scenario"]["units"][0][SourceAttack.PROFILE_KEY]["source_attack"] = 42
	forged["scenario"]["units"][0]["stats"]["attack"] = 8
	assert_ne(StateHash.of(forged), StateHash.of(setup))
	assert_false(Admission.content_for_setup(world, forged)["ok"],
		"a valid profile and recomputed setup hash cannot replace actual equipped source stats")
	var changed_world := world.duplicate(true)
	changed_world["player"]["stats"]["hp"] -= 1
	assert_false(Admission.content_for_setup(changed_world, setup)["ok"])


func test_source_admission_refuses_wrong_route_unmapped_status_and_control_loadout() -> void:
	var world := _world()
	assert_false(Admission.plan_start(world, "enc.qinghe.bamboo_ambush")["ok"])
	world["player_tile"] = SkeletonGameState.WORLD_START_TILE
	assert_false(Admission.plan_start(world)["ok"])
	world = _world()
	world["player"]["stats"]["hp"] = 0
	assert_false(Admission.plan_start(world)["ok"])
	world = _world()
	world["player"]["loadout_id"] = "npc.qinghe.chen_yu.control"
	assert_false(Admission.plan_start(world)["ok"])
	world = _world()
	world["inventory"]["owned"]["item.accessory.beiming_pei"] = 1
	var items := SkeletonGameState.load_item_defs()
	world = Reducer.apply(world, LtLootLedger.equip(world, items["item.accessory.beiming_pei"], "accessory"))
	var rejected := Admission.plan_start(world)
	assert_false(rejected["ok"])
	assert_string_contains(rejected["diagnostic"], "unmapped source status")
	assert_true(rejected["request"].is_empty())


func test_opening_rejects_caller_forged_resources_roster_profile_and_content_pins() -> void:
	var world := _sword_world()
	var plan := Admission.plan_start(world)
	assert_true(plan["ok"], plan["diagnostic"])
	if not plan["ok"]:
		return
	var changed: Dictionary = plan["request"].duplicate(true)
	changed["setup_snapshot"]["scenario"]["units"][0]["stats"]["hp"] -= 1
	assert_false(Admission.build_opening(world, changed, "rt.battle.d01_forged", 2701)["ok"])
	changed = plan["request"].duplicate(true)
	changed["setup_snapshot"]["scenario"]["units"].pop_back()
	assert_false(Admission.build_opening(world, changed, "rt.battle.d01_forged", 2701)["ok"])
	changed = plan["request"].duplicate(true)
	changed["setup_snapshot"]["scenario"]["units"][0][SourceAttack.PROFILE_KEY]["source_ramp_cap"] = 61
	assert_false(Admission.build_opening(world, changed, "rt.battle.d01_forged", 2701)["ok"])
	changed = plan["request"].duplicate(true)
	changed["content_hash"] = "0".repeat(64)
	assert_false(Admission.build_opening(world, changed, "rt.battle.d01_forged", 2701)["ok"])


func test_source_checkpoint_segment_replays_exactly_and_forged_folded_shot_is_refused() -> void:
	var world := _sword_world()
	world["player"]["stats"]["hp"] = 111
	var before := StateHash.of(world)
	var plan := Admission.plan_start(world)
	assert_true(plan["ok"], plan["diagnostic"])
	if not plan["ok"]:
		return
	var setup: Dictionary = plan["request"]["setup_snapshot"]
	var opening := Admission.build_opening(world, plan["request"], "rt.battle.d01_source_replay", 2703)
	assert_true(opening["ok"], opening["diagnostic"])
	if not opening["ok"]:
		return
	var state: Dictionary = opening["state"]
	var recording := Codec.begin(state)
	var observed_hit := false
	var observed_shot := false
	for index in 181:
		var commands: Array = _draft_commands(state) if state["phase"] == "draft" else []
		if index == 1:
			commands = [{"schema_version": 1, "battle_id": state["battle_id"],
				"delivery_tick": state["combat_tick"], "seq": state["actors"]["player"]["last_command_seq"] + 1,
				"request_id": "source_auto", "actor_id": "player", "source": "manual",
				"kind": "set_mode", "payload": {"mode": "auto"}}]
		var stepped := Step.step(state, commands)
		assert_true(stepped["ok"], str(stepped.get("diagnostics", [])))
		if not stepped["ok"]:
			return
		for event: Dictionary in stepped["events"]:
			observed_hit = observed_hit or event.get("kind", "") in ["hit", "blocked"]
			observed_shot = observed_shot or event.get("kind", "") == "projectile_spawned"
		recording = Codec.append_step(recording["transcript"], state, commands, stepped)
		assert_true(recording["ok"])
		state = stepped["state"]
	var payload := Codec.encode_checkpoint(Codec.capture_checkpoint(state)["checkpoint"])
	var verified := Admission.verify_checkpoint_submission(world, setup,
		opening["checkpoint_payload"], payload, recording["transcript"])
	assert_true(verified["ok"], verified["diagnostic"])
	if verified["ok"]:
		assert_eq(verified["state"], state)
	assert_true(observed_hit)
	assert_true(observed_shot)
	var forged := state.duplicate(true)
	# This is syntactically valid but absent from the reducer history; decoding
	# alone cannot reconstruct release HP. The host must require the replay.
	forged["projectiles"].append("forged|player|player|1|1|0|1|999|1|999|1|0|0|none|0|10000|physical|0")
	var forged_payload := Codec.encode_checkpoint(Codec.capture_checkpoint(forged)["checkpoint"])
	assert_false(Admission.verify_checkpoint_submission(world, setup,
		opening["checkpoint_payload"], forged_payload, recording["transcript"])["ok"])
	assert_eq(StateHash.of(world), before)


func test_manual_prepared_liuye_release_is_folded_and_replays_through_contact() -> void:
	var world := _sword_world()
	world["player"]["stats"]["hp"] = 111
	var plan := Admission.plan_start(world)
	assert_true(plan["ok"], plan["diagnostic"])
	if not plan["ok"]:
		return
	var opening: Dictionary = {}
	var chosen := ""
	for seed in range(2710, 2726):
		var candidate := Admission.build_opening(world, plan["request"], "rt.battle.d01_manual_liuye", seed)
		assert_true(candidate["ok"], candidate["diagnostic"])
		if not candidate["ok"]:
			return
		var hero: Dictionary = candidate["state"]["actors"]["player"]
		for card_id: String in hero["deck_state"]["candidates"]:
			if hero["deck_state"]["skill_by_instance"][card_id] == "rt.skill.d01_liuye_feidao":
				chosen = card_id
				opening = candidate
				break
		if not chosen.is_empty():
			break
	assert_false(chosen.is_empty(), "a detached seed sweep chooses an offered real source Liuye card")
	if chosen.is_empty():
		return
	var state: Dictionary = opening["state"]
	var recording := Codec.begin(state)
	var submitted := false
	var released := ""
	var contacted := false
	for index in 150:
		var commands: Array = _draft_commands(state) if state["phase"] == "draft" else []
		if index == 0:
			for command: Dictionary in commands:
				if command["actor_id"] == "player":
					var order: Array = state["actors"]["player"]["deck_state"]["candidates"].duplicate()
					order.erase(chosen)
					order.push_front(chosen)
					command["payload"]["card_instance_ids"] = order.slice(0, 3)
		elif not submitted and state["phase"] == "action":
			for target_id in ["robber_a", "robber_b"]:
				var preview := Deck.start_prepared_deltas(state, "player", chosen, target_id, "source_manual_liuye")
				if preview.get("ok", false):
					commands = [{"schema_version": 1, "battle_id": state["battle_id"],
						"delivery_tick": state["combat_tick"], "seq": state["actors"]["player"]["last_command_seq"] + 1,
						"request_id": "source_manual_liuye", "actor_id": "player", "source": "manual",
						"kind": "play_prepared", "payload": {"card_instance_id": chosen, "target_id": target_id}}]
					submitted = true
					break
		var stepped := Step.step(state, commands)
		assert_true(stepped["ok"], str(stepped.get("diagnostics", [])))
		if not stepped["ok"]:
			return
		for event: Dictionary in stepped["events"]:
			if event.get("kind", "") == "projectile_spawned" and event.get("actor_id", "") == "player":
				released = event["projectile_id"]
				var expected := 12 + int(SourceAttack.effective_attack(state["actors"]["player"], true)["attack"])
				for shot: String in stepped["state"]["projectiles"]:
					if shot.split("|")[0] == released:
						assert_eq(int(shot.split("|")[9]), expected)
			if event.get("kind", "") == "projectile_contact" and event.get("projectile_id", "") == released:
				contacted = true
		recording = Codec.append_step(recording["transcript"], state, commands, stepped)
		assert_true(recording["ok"])
		state = stepped["state"]
	assert_true(submitted)
	assert_false(released.is_empty())
	assert_true(contacted, "actual manual prepared-card release reaches geometry contact; accuracy may still miss")
	var payload := Codec.encode_checkpoint(Codec.capture_checkpoint(state)["checkpoint"])
	var verified := Admission.verify_checkpoint_submission(world, plan["request"]["setup_snapshot"],
		opening["checkpoint_payload"], payload, recording["transcript"])
	assert_true(verified["ok"], verified["diagnostic"])
	if verified["ok"]:
		assert_eq(verified["state"], state)


func _world() -> Dictionary:
	var world := SkeletonGameState.new_game(27)
	world["player_tile"] = Readiness.TILE_ID
	return world


func _sword_world() -> Dictionary:
	var world := _world()
	var path := "res://labs/loot_lab/data/loot/escort_scrap.json"
	var table := LtLootTableDef.from_json_string(FileAccess.get_file_as_string(path))
	assert_not_null(table)
	assert_true(table.guaranteed.has("item.weapon.old_iron_sword"))
	var report: Dictionary = LtLootSystem.roll(table, RngService.new(27))
	assert_true(report["items"].has("item.weapon.old_iron_sword"))
	world = Reducer.apply(world, LtLootLedger.grant(world, report))
	var items := SkeletonGameState.load_item_defs()
	world = Reducer.apply(world, LtLootLedger.equip(world, items["item.weapon.old_iron_sword"], "main_hand"))
	assert_true(SkeletonGameState.is_valid(world))
	return world


func _draft_commands(state: Dictionary) -> Array:
	var commands: Array = []
	for actor_id: String in state["draft_pending_actors"]:
		var actor: Dictionary = state["actors"][actor_id]
		var candidates: Array = actor["deck_state"]["candidates"]
		commands.append({"schema_version": 1, "battle_id": state["battle_id"],
			"delivery_tick": state["combat_tick"], "seq": actor["last_command_seq"] + 1,
			"request_id": "source_draft_" + actor_id, "actor_id": actor_id,
			"source": "manual" if actor_id == "player" else "npc", "kind": "draft_commit",
			"payload": {"card_instance_ids": candidates.slice(0, mini(3, candidates.size()))}})
	return commands
