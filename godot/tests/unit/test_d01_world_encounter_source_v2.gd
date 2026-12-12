extends GutTest
## Source, geometry and real reducer replay checks. No route, render or human claim.

const Admission = preload("res://game/battle/d01_world_encounter_source_admission_v2.gd")
const OldAdmission = preload("res://game/battle/d01_world_encounter_source_admission.gd")
const Geometry = preload("res://game/battle/d01_mass_grave_large_geometry_projection.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const Spatial = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")


func test_large_source_maps_actual_resources_stats_decks_and_named_identities() -> void:
	var world := _world()
	world["player"]["stats"]["hp"] = 95
	world["player"]["current_qi"] = 19
	var before := StateHash.of(world)
	var plan := Admission.plan_start(world)
	var old := OldAdmission.plan_start(world)
	assert_true(plan["ok"], plan["diagnostic"])
	assert_true(old["ok"], old["diagnostic"])
	if not plan["ok"] or not old["ok"]:
		return
	assert_eq(plan["request"]["source_admission_id"], "d01_mass_grave_source_v2")
	assert_eq(plan["request"]["mapping_version"], 2)
	assert_eq(plan["request"]["participant_map"], OldAdmission.PARTICIPANT_MAP)
	var setup: Dictionary = plan["request"]["setup_snapshot"]
	var scenario: Dictionary = setup["scenario"]
	assert_eq([scenario["width"], scenario["height"]], [18, 12])
	assert_eq(scenario["schema_version"], 16)
	assert_false(scenario.has("lightness_links"))
	assert_eq(scenario["reinforcements"], [])
	assert_true(plan["request"].is_read_only())
	for key: String in ["source_template_hash", "source_setup_hash", "source_definitions_hash",
			"source_profiles_hash", "source_participant_map"]:
		assert_eq(setup[key], old["request"]["setup_snapshot"][key])
	for index in 3:
		var unit: Dictionary = scenario["units"][index]
		var old_unit: Dictionary = old["request"]["setup_snapshot"]["scenario"]["units"][index]
		assert_eq(unit["stats"], old_unit["stats"])
		assert_eq(unit["qi_regen_per_legacy_turn"], old_unit["qi_regen_per_legacy_turn"])
		assert_eq(unit["control_mode"], old_unit["control_mode"])
		assert_eq(unit["cell"], Geometry.OPENING_GLOBAL[unit["unit_id"]])
		assert_eq(unit["move_rate_bp"], 10000)
		assert_false(unit.has("lightness_tags"))
	var content: Dictionary = Loader.load_directory(Admission.CONTENT_DIRECTORY)
	var old_content: Dictionary = Loader.load_directory(OldAdmission.CONTENT_DIRECTORY)
	assert_eq(content["content_hash"], Admission.CONTENT_HASH)
	assert_eq(old_content["content_hash"], OldAdmission.CONTENT_HASH)
	for pair: Array in [[Admission.PLAYER_DECK_ID, OldAdmission.PLAYER_DECK_ID],
			[Admission.ROBBER_DECK_ID, OldAdmission.ROBBER_DECK_ID]]:
		assert_eq(content["decks"][pair[0]].cards, old_content["decks"][pair[1]].cards)
	for id: String in content["skills"]:
		assert_eq(content["skills"][id].to_dict(), old_content["skills"][id].to_dict())
	assert_eq(StateHash.of(world), before)


func test_three_routes_have_real_cardinal_paths_height_and_terrain_tradeoffs() -> void:
	var opening := _opening()
	if opening.is_empty():
		return
	var board: Dictionary = opening["state"]["board"]
	assert_eq(board["movement_timing"]["policy"], "terrain_stairs_v1")
	assert_eq(board["movement_commit_policy"], "midpoint_v1")
	assert_eq(board["elevation"]["policy"], "h0_h1_stairs_v1")
	assert_false(board.has("lightness"))
	var start := [8, 10]
	var goal := [8, 3]
	var center := _via(board, start, [8, 5], goal)
	var west := _via(board, start, [3, 5], goal)
	var east := _via(board, start, [14, 5], goal)
	for path: Dictionary in [center, west, east]:
		assert_false(path.is_empty())
		if not path.is_empty():
			var cells: Array = path["positions"]
			for index in cells.size() - 1:
				assert_true(Grid.can_walk_edge(board, cells[index], cells[index + 1]))
	if center.is_empty() or west.is_empty() or east.is_empty():
		return
	assert_gt(west["cost"], center["cost"], "raised flank trades distance/stair time for its firing angle")
	assert_gt(east["cost"], center["cost"], "eastern approach is a longer alternative")
	assert_eq(Grid.height_at(board, [3, 5]), 1)
	assert_eq(Grid.height_at(board, [3, 6]), 0)
	assert_true(Grid.can_walk_edge(board, [3, 6], [3, 5]))
	assert_true(Grid.can_walk_edge(board, [3, 5], [3, 6]))
	assert_false(Grid.can_walk_edge(board, [4, 4], [5, 4]), "the retaining wall has no imaginary stair")
	assert_false(Grid.can_walk_edge(board, [4, 4], [4, 5]), "grave wall remains blocked")
	assert_eq(Grid.walk_ticks(board, [13, 8], [14, 8]), 36)
	assert_eq(Grid.walk_ticks(board, [14, 5], [14, 6]), 16)
	assert_eq(Grid.walk_ticks(board, [6, 6], [7, 6]), 20)
	assert_gt(Grid.walk_ticks(board, [3, 6], [3, 5]), Grid.walk_ticks(board, [3, 5], [3, 6]))
	for id: String in Geometry.OPENING_GLOBAL:
		assert_true(Grid.is_walkable(board, Geometry.OPENING_GLOBAL[id]))
	for row: Array in board["elevation"]["height_rows"]:
		for height: int in row:
			assert_true(height in [0, 1])


func test_authored_height_and_grave_volume_change_contact_without_damage_bonus() -> void:
	var opening := _opening()
	if opening.is_empty():
		return
	var board: Dictionary = opening["state"]["board"]
	assert_false(Spatial.clear_shot(board, [6, 3], [9, 3], "player", [], {}), "ground ray meets the low grave marker")
	assert_true(Spatial.clear_shot(board, [5, 3], [9, 3], "player", [], {}), "raised ray clears that marker")
	assert_false(Spatial.melee_contact(board, [5, 3], [6, 3], 1), "source melee has no cross-height permission")
	assert_true(Spatial.melee_contact(board, [3, 3], [4, 3], 1))
	assert_eq(opening["state"]["actors"]["player"]["stats"]["attack"], 4)


func test_dynamic_sword_and_cold_restore_pin_both_actual_source_and_large_board() -> void:
	var world := _world()
	var items := World.load_item_defs()
	world["inventory"]["owned"]["item.weapon.old_iron_sword"] = 1
	world = Reducer.apply(world, LtLootLedger.equip(world,
		items["item.weapon.old_iron_sword"], "main_hand"))
	world["player"]["stats"]["hp"] = 111
	world["player"]["current_qi"] = 23
	var before := StateHash.of(world)
	var plan := Admission.plan_start(world)
	assert_true(plan["ok"], plan["diagnostic"])
	if not plan["ok"]:
		return
	var setup: Dictionary = plan["request"]["setup_snapshot"]
	var prepared := Admission.content_for_setup(world, setup)
	assert_true(prepared["ok"], prepared["diagnostic"])
	var opening := Admission.build_opening(world, plan["request"], "rt.battle.d01_v2_sword", 2802)
	assert_true(opening["ok"], opening["diagnostic"])
	if not opening["ok"] or not prepared["ok"]:
		return
	var actor: Dictionary = opening["state"]["actors"]["player"]
	assert_eq(actor["source_low_hp_attack_profile"]["source_attack"], 32)
	assert_eq(actor["stats"]["attack"], 6)
	assert_eq(actor["stats"]["speed"], 13)
	assert_eq(actor["stats"]["hp"], 111)
	assert_eq(actor["stats"]["qi"], 23)
	assert_eq(Codec.decode_checkpoint(opening["checkpoint_payload"], prepared["content"])["state"], opening["state"])
	assert_false(Codec.decode_checkpoint(opening["checkpoint_payload"],
		Loader.load_directory(OldAdmission.CONTENT_DIRECTORY))["ok"])
	assert_eq(StateHash.of(world), before)
	assert_eq(world["player"]["stats"]["attack"], 24)


func test_self_hashed_board_stats_and_lightness_capabilities_do_not_authorize_source() -> void:
	var world := _world()
	var plan := Admission.plan_start(world)
	assert_true(plan["ok"], plan["diagnostic"])
	if not plan["ok"]:
		return
	var original: Dictionary = plan["request"]["setup_snapshot"]
	for mutation: String in ["terrain", "height", "stat", "lightness"]:
		var forged := original.duplicate(true)
		match mutation:
			"terrain": forged["scenario"]["terrain"][5] = "#................#"
			"height": forged["scenario"]["elevation"]["height_rows"][3][5] = 0
			"stat": forged["scenario"]["units"][0]["stats"]["attack"] += 1
			"lightness": forged["scenario"]["units"][0]["lightness_tags"] = ["zhuifeng"]
		assert_false(Admission.content_for_setup(world, forged)["ok"], mutation)
	assert_eq(plan["request"]["setup_snapshot"], original)


func test_real_reducer_walk_segment_restores_exactly_and_refuses_forged_state() -> void:
	var world := _world()
	var plan := Admission.plan_start(world)
	assert_true(plan["ok"], plan["diagnostic"])
	if not plan["ok"]:
		return
	var opening := Admission.build_opening(world, plan["request"], "rt.battle.d01_v2_replay", 2803)
	assert_true(opening["ok"], opening["diagnostic"])
	if not opening["ok"]:
		return
	var state: Dictionary = opening["state"]
	var recording := Codec.begin(state)
	var moved := false
	for index in 25:
		var commands: Array = _draft_commands(state) if state["phase"] == "draft" else []
		if index == 1:
			commands = [{"schema_version": 1, "battle_id": state["battle_id"],
				"delivery_tick": state["combat_tick"], "seq": state["actors"]["player"]["last_command_seq"] + 1,
				"request_id": "large_source_walk", "actor_id": "player", "source": "manual",
				"kind": "move", "payload": {"cell": [8, 9]}}]
		var stepped := Step.step(state, commands)
		assert_true(stepped["ok"], str(stepped.get("diagnostics", [])))
		if not stepped["ok"]:
			return
		for event: Dictionary in stepped["events"]:
			moved = moved or (event.get("kind", "") == "move_committed" and event.get("actor_id", "") == "player")
		recording = Codec.append_step(recording["transcript"], state, commands, stepped)
		assert_true(recording["ok"])
		state = stepped["state"]
	assert_true(moved)
	var payload := Codec.encode_checkpoint(Codec.capture_checkpoint(state)["checkpoint"])
	var verified := Admission.verify_checkpoint_submission(world, plan["request"]["setup_snapshot"],
		opening["checkpoint_payload"], payload, recording["transcript"])
	assert_true(verified["ok"], verified["diagnostic"])
	if verified["ok"]:
		assert_eq(verified["state"], state)
	var forged := state.duplicate(true)
	forged["actors"]["player"]["stats"]["qi"] -= 1
	var forged_payload := Codec.encode_checkpoint(Codec.capture_checkpoint(forged)["checkpoint"])
	assert_false(Admission.verify_checkpoint_submission(world, plan["request"]["setup_snapshot"],
		opening["checkpoint_payload"], forged_payload, recording["transcript"])["ok"])


func _world() -> Dictionary:
	var world := World.new_game(28)
	world["player_tile"] = "tile.qinghe.mass_grave"
	return world


func _opening() -> Dictionary:
	var world := _world()
	var plan := Admission.plan_start(world)
	assert_true(plan["ok"], plan["diagnostic"])
	if not plan["ok"]:
		return {}
	var result := Admission.build_opening(world, plan["request"], "rt.battle.d01_v2_geometry", 2801)
	assert_true(result["ok"], result["diagnostic"])
	return result if result["ok"] else {}


func _via(board: Dictionary, start: Array, via: Array, goal: Array) -> Dictionary:
	var first := Grid.best_path(board, start, [via])
	var second := Grid.best_path(board, via, [goal])
	if first.is_empty() or second.is_empty():
		return {}
	return {"positions": first["positions"] + second["positions"].slice(1),
		"cost": int(first["total_cost"]) + int(second["total_cost"])}


func _draft_commands(state: Dictionary) -> Array:
	var commands: Array = []
	for actor_id: String in state["draft_pending_actors"]:
		var actor: Dictionary = state["actors"][actor_id]
		var candidates: Array = actor["deck_state"]["candidates"]
		commands.append({"schema_version": 1, "battle_id": state["battle_id"],
			"delivery_tick": state["combat_tick"], "seq": actor["last_command_seq"] + 1,
			"request_id": "large_draft_" + actor_id, "actor_id": actor_id,
			"source": "manual" if actor_id == "player" else "npc", "kind": "draft_commit",
			"payload": {"card_instance_ids": candidates.slice(0, mini(3, candidates.size()))}})
	return commands
