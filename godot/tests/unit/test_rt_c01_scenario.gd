extends GutTest
## C01 content contract: authored 2v3 roles, cover cells, and exit load as one RT scenario.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const AC34_SCENARIO_ID := "rt.scenario.c01_ac34_target_local"
const AC34_NEEDLE_SKILL_ID := "rt.skill.c01_fly_needle"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")


func test_c01_scenario_loads_distinct_roles_with_cover_and_formal_exit() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content, "candidate RT content must validate before the scene can start")
	if content == null:
		return
	var scenario: RtScenarioDef = content["scenarios"].get(SCENARIO_ID) as RtScenarioDef
	assert_not_null(scenario)
	if scenario == null:
		return
	assert_eq(scenario.ruleset_id, "rt.ruleset.c01_group_decisions")
	var ruleset: RtRulesetDef = content["rulesets"][scenario.ruleset_id] as RtRulesetDef
	assert_eq(ruleset.draft_period_ticks, 600,
		"C01 must use a playable draft interval, not the 20-tick loader smoke fixture")
	assert_eq(ruleset.move_ticks_per_cell, 8)
	assert_eq(Vector2i(scenario.width, scenario.height), Vector2i(8, 7))
	assert_eq(scenario.objective, "defeat")
	assert_eq(scenario.units.size(), 5)
	var player_count := 0
	var enemy_count := 0
	var unit_by_id: Dictionary = {}
	for unit: Dictionary in scenario.units:
		unit_by_id[String(unit["unit_id"])] = unit
		if String(unit["side"]) == "player":
			player_count += 1
		else:
			enemy_count += 1
	assert_eq(player_count, 2)
	assert_eq(enemy_count, 3)
	assert_eq(String(unit_by_id["hero"]["control_mode"]), "manual")
	assert_eq(String(unit_by_id["companion"]["control_mode"]), "assist")
	assert_eq(String(unit_by_id["archer"]["deck_id"]), "rt.deck.c01_archer")
	assert_eq(String(unit_by_id["netter"]["deck_id"]), "rt.deck.c01_netter")
	var pillar_count := 0
	var exit_count := 0
	for row: String in scenario.terrain:
		pillar_count += row.count("#")
		exit_count += row.count("E")
	assert_eq(pillar_count, 3, "three pillars should create distinct cover and approach lanes")
	assert_eq(exit_count, 1, "the map needs one declared route marker")
	var archer_deck: RtDeckDef = content["decks"]["rt.deck.c01_archer"] as RtDeckDef
	var ranged_cards := 0
	for card: Dictionary in archer_deck.cards:
		var skill: RtSkillDef = content["skills"][String(card["skill_id"])] as RtSkillDef
		if skill.shape == "line_projectile":
			ranged_cards += 1
	assert_gte(ranged_cards, 5, "the archer deck should present ranged pressure as its main role")


func test_ac34_capture_route_loads_the_real_fly_needle_and_target_setup() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var scenario: RtScenarioDef = content["scenarios"].get(AC34_SCENARIO_ID) as RtScenarioDef
	assert_not_null(scenario)
	if scenario == null:
		return
	var unit_by_id: Dictionary = {}
	for unit: Dictionary in scenario.units:
		unit_by_id[String(unit["unit_id"])] = unit
	assert_eq(unit_by_id["hero"]["cell"], [1, 4])
	assert_eq(unit_by_id["netter"]["cell"], [4, 4])
	assert_eq(unit_by_id["blade"]["cell"], [5, 3])
	assert_eq(String(unit_by_id["hero"]["deck_id"]), "rt.deck.c01_ac34_hero")
	assert_eq(String(unit_by_id["netter"]["deck_id"]), "rt.deck.c01_ac34_netter")
	assert_eq(String(unit_by_id["blade"]["deck_id"]), "rt.deck.c01_ac34_blade")
	var hero_deck: RtDeckDef = content["decks"]["rt.deck.c01_ac34_hero"] as RtDeckDef
	assert_not_null(hero_deck)
	if hero_deck == null:
		return
	assert_eq(String(hero_deck.cards[0]["skill_id"]), AC34_NEEDLE_SKILL_ID,
		"the opening core keeps Fly Needle in the initial offer")
	var needle: RtSkillDef = content["skills"].get(AC34_NEEDLE_SKILL_ID) as RtSkillDef
	assert_not_null(needle)
	if needle == null:
		return
	assert_eq(needle.shape, "line_projectile")
	assert_eq(needle.range_cells, 3)
	assert_eq(needle.effects, [{"kind": "stun", "duration_ticks": 6, "chance_bp": 10000}])
