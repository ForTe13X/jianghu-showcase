extends GutTest
## Wide D01 is a playable experiment copy, independent of the authored 3x6 route.

const BASE_DIR := "res://labs/combat_rt_lab/data/experiments/d01_mass_grave_1v2_v1"
const WIDE_DIR := "res://labs/combat_rt_lab/data/experiments/d01_mass_grave_wide_12x8_v1"
const SCENARIO_ID := "rt.scenario.d01_mass_grave_wide_12x8_trial_v1"
const RULESET_ID := "rt.ruleset.d01_mass_grave_wide_trial_v1"
const SCENE := preload("res://labs/combat_rt_lab/demo/rt_d01_mass_grave_wide_12x8_detached.tscn")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")

const ROWS := ["..#......#..", "............", "............", ".####.#####.",
	"............", "............", "............", "..#......#.."]
const STARTS := {"player": [5, 2], "robber_a": [4, 5], "robber_b": [6, 5]}


func test_wide_bundle_reuses_trial_cards_and_rules_with_explicit_96_cell_cap() -> void:
	var baseline_value: Variant = ContentLoader.load_directory(BASE_DIR)
	var wide_value: Variant = ContentLoader.load_directory(WIDE_DIR)
	assert_typeof(baseline_value, TYPE_DICTIONARY)
	assert_typeof(wide_value, TYPE_DICTIONARY)
	if not (baseline_value is Dictionary) or not (wide_value is Dictionary):
		return
	var baseline: Dictionary = baseline_value
	var wide: Dictionary = wide_value
	assert_ne(wide["content_hash"], baseline["content_hash"])
	assert_eq((wide["scenarios"] as Dictionary).keys(), [SCENARIO_ID])
	var ruleset: RtRulesetDef = wide["rulesets"].get(RULESET_ID) as RtRulesetDef
	var old_ruleset: RtRulesetDef = baseline["rulesets"].get(
		"rt.ruleset.d01_mass_grave_trial_v1") as RtRulesetDef
	assert_not_null(ruleset)
	assert_not_null(old_ruleset)
	if ruleset == null or old_ruleset == null:
		return
	assert_eq(ruleset.board_cell_limit, 96, "12x8 requires 96 allowed board cells")
	var wide_rules := ruleset.to_dict()
	var old_rules := old_ruleset.to_dict()
	wide_rules.erase("id")
	old_rules.erase("id")
	wide_rules.erase("board_cell_limit")
	old_rules.erase("board_cell_limit")
	assert_eq(wide_rules, old_rules,
		"the wide trial changes only identity and the board cell limit")
	assert_eq((wide["decks"] as Dictionary).keys().size(), 2)
	for deck_id_value: Variant in (wide["decks"] as Dictionary).keys():
		var deck_id := String(deck_id_value)
		var copy: RtDeckDef = wide["decks"][deck_id]
		var source: RtDeckDef = baseline["decks"][deck_id]
		assert_not_null(source)
		if source == null:
			return
		var copy_data := copy.to_dict()
		copy_data["ruleset_id"] = source.ruleset_id
		assert_eq(copy_data, source.to_dict(), "D01 deck cards are unchanged trial copies")
	for skill_id_value: Variant in (baseline["skills"] as Dictionary).keys():
		var skill_id := String(skill_id_value)
		var copy: RtSkillDef = wide["skills"].get(skill_id) as RtSkillDef
		assert_not_null(copy)
		if copy != null:
			assert_eq(copy.to_dict(), (baseline["skills"][skill_id] as RtSkillDef).to_dict())


func test_wide_board_embeds_center_throat_and_both_longer_flank_paths() -> void:
	var loaded: Variant = ContentLoader.load_directory(WIDE_DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if not (loaded is Dictionary):
		return
	var content: Dictionary = loaded
	var scenario: RtScenarioDef = content["scenarios"].get(SCENARIO_ID) as RtScenarioDef
	assert_not_null(scenario)
	if scenario == null:
		return
	assert_eq([scenario.width, scenario.height], [12, 8])
	assert_eq(scenario.terrain, ROWS)
	assert_eq(scenario.navigation_policy, "best_path_v1")
	var board := {"width": scenario.width, "height": scenario.height,
		"terrain": scenario.terrain, "tile_metadata": scenario.tile_metadata}
	var starts := {}
	for unit_value: Variant in scenario.units:
		var unit: Dictionary = unit_value
		starts[String(unit["unit_id"])] = unit["cell"]
	assert_eq(starts, STARTS)
	for actor_id: String in STARTS:
		assert_true(RtGridRules.is_walkable(board, STARTS[actor_id]))
	assert_eq(starts.values().size(), 3)
	assert_ne(starts["player"], starts["robber_a"])
	assert_ne(starts["player"], starts["robber_b"])
	assert_ne(starts["robber_a"], starts["robber_b"])
	for y in 6:
		for x in 3:
			var expected := "."
			if y == 2 and x != 1:
				expected = "#"
			assert_eq(ROWS[y + 1].substr(x + 4, 1), expected,
				"the authored 3x6 core must remain embedded without cell drift")
	assert_false(RtGridRules.is_walkable(board, [4, 3]))
	assert_true(RtGridRules.is_walkable(board, [5, 3]))
	assert_false(RtGridRules.is_walkable(board, [6, 3]))
	assert_true(RtGridRules.is_walkable(board, [0, 3]))
	assert_true(RtGridRules.is_walkable(board, [11, 3]))
	for robber_id: String in ["robber_a", "robber_b"]:
		var center: Dictionary = RtGridRules.best_path(board, STARTS["player"],
			[STARTS[robber_id]])
		assert_false(center.is_empty())
		if center.is_empty():
			return
		assert_eq(center["steps"], 4,
			"both opponents open within four walkable cardinal moves")
		assert_true((center["positions"] as Array).has([5, 3]))
		assert_true((center["positions"] as Array).has([5, 4]))
	var west: Dictionary = RtGridRules.best_path(board, STARTS["player"],
		[STARTS["robber_a"]], ["5,3=blocked", "11,3=blocked"])
	var east: Dictionary = RtGridRules.best_path(board, STARTS["player"],
		[STARTS["robber_b"]], ["5,3=blocked", "0,3=blocked"])
	assert_false(west.is_empty())
	assert_false(east.is_empty())
	if not west.is_empty() and not east.is_empty():
		assert_true((west["positions"] as Array).has([0, 3]))
		assert_true((east["positions"] as Array).has([11, 3]))
		assert_gt(int(west["steps"]), 4)
		assert_gt(int(east["steps"]), 4)


func test_wide_scene_mounts_manual_draft_and_accepts_keyboard_throat_move() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var session: RtBattleSession = SCENE.instantiate() as RtBattleSession
	assert_not_null(session)
	if session == null:
		viewport.queue_free()
		return
	session.process_mode = Node.PROCESS_MODE_DISABLED
	session.set_process(false)
	session.set_physics_process(false)
	viewport.add_child(session)
	await get_tree().process_frame
	assert_eq(session.content_directory, WIDE_DIR)
	assert_eq(session.scenario_id, SCENARIO_ID)
	assert_eq(session.player_actor_id, "player")
	assert_eq(session.state["phase"], "draft")
	assert_eq(session.state["board"]["terrain"], ROWS)
	assert_eq(session.state["actors"].keys().size(), 3)
	assert_eq(session.state["actors"]["player"]["control_mode"], "manual")
	assert_true(session.board_view.canvas.d01_mass_grave_wide_art_preview)
	assert_false(session.board_view.canvas.d01_mass_grave_surround_art_preview)
	var offered: Array = session.state["actors"]["player"]["deck_state"]["candidates"]
	assert_gte(offered.size(), 3)
	session._on_draft_confirmation(offered.slice(0, 3))
	await get_tree().process_frame
	assert_eq(session.state["phase"], "action")
	var before_seq := int(session.state["actors"]["player"]["last_command_seq"])
	Input.action_press("rt08_down")
	var commands: Array = session._read_player_commands()
	assert_eq(commands.size(), 1)
	if commands.size() == 1:
		assert_eq(commands[0]["kind"], "move")
		assert_eq(commands[0]["payload"]["cell"], [5, 3],
			"the first manual keyboard move enters the center throat")
	session._advance_tick()
	Input.action_release("rt08_down")
	assert_eq(int(session.state["actors"]["player"]["last_command_seq"]), before_seq + 1)
	assert_true(session.state["actors"]["player"]["is_moving"])
	assert_eq([session.state["actors"]["player"]["move_to_x"],
		session.state["actors"]["player"]["move_to_y"]], [5, 3])
	viewport.queue_free()
	await get_tree().process_frame
