extends GutTest
## The prior seed-1701 C02 route still makes a target-local needle decision.

const GROUP_SCENE := preload("res://game/battle/group_trial_c02.tscn")
const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c02_group_training_v2"
const ORIGINAL_CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const NEEDLE_SKILL_ID := "rt.skill.c01_fly_needle"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")


func test_seed_1701_group_needle_can_interrupt_netter_windup() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	var original: Variant = ContentLoader.load_directory(ORIGINAL_CONTENT_DIR)
	assert_typeof(content, TYPE_DICTIONARY)
	assert_typeof(original, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY or typeof(original) != TYPE_DICTIONARY:
		return
	var scenario: RtScenarioDef = content["scenarios"]["rt.scenario.c02_initial_auto"] as RtScenarioDef
	var original_scenario: RtScenarioDef = original["scenarios"]["rt.scenario.c02_initial_auto"] as RtScenarioDef
	var hero_deck_id := ""
	var original_hero_deck_id := ""
	for unit: Dictionary in scenario.units:
		if String(unit["unit_id"]) == "hero":
			hero_deck_id = String(unit["deck_id"])
	for unit: Dictionary in original_scenario.units:
		if String(unit["unit_id"]) == "hero":
			original_hero_deck_id = String(unit["deck_id"])
	assert_eq(original_hero_deck_id, "rt.deck.c01_close",
		"the original C01/C02 bundle remains on its established deck")
	assert_eq(hero_deck_id, "rt.deck.c02_needle_hero")
	assert_ne(String(content["content_hash"]), String(original["content_hash"]),
		"the revised training content has a distinct save/checkpoint pin")
	var hero_deck: RtDeckDef = content["decks"][hero_deck_id] as RtDeckDef
	assert_eq(String(hero_deck.cards[0]["skill_id"]), NEEDLE_SKILL_ID,
		"the first card is the guaranteed opening core")
	var needle_count := 0
	for card: Dictionary in hero_deck.cards:
		if String(card["skill_id"]) == NEEDLE_SKILL_ID:
			needle_count += 1
	assert_eq(needle_count, 2,
		"the two source-neutral training copies give later drafts another needle")

	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var session: Node = GROUP_SCENE.instantiate()
	assert_eq(int(session.get("preview_seed")), 1713,
		"the launcher now pins the fuller three-threat training route")
	session.set("preview_seed", 1701)
	session.process_mode = Node.PROCESS_MODE_DISABLED
	session.set_process(false)
	session.set_physics_process(false)
	viewport.add_child(session)
	await get_tree().process_frame
	var state: Dictionary = session.get("state")
	assert_eq(int(state.get("world_seed", -1)), 1701)
	assert_eq(int(state.get("combat_tick", -1)), 0)
	assert_eq(String(state.get("phase", "")), "action")
	assert_eq(String(state["actors"]["hero"]["control_mode"]), "auto")
	assert_true(session.get("board_view").canvas.group_enemy_windup_lanes,
		"only the optional C02 wrapper opts into phase-bound lane warnings")
	var prepared: Array = state["actors"]["hero"]["deck_state"]["prepared"]
	assert_false(prepared.is_empty(), "the opening auto draft prepares a player card")
	if prepared.is_empty():
		viewport.queue_free()
		return
	var opening_id := String(prepared[0])
	assert_eq(String(state["actors"]["hero"]["deck_state"]["skill_by_instance"][opening_id]),
		NEEDLE_SKILL_ID, "the first playable card is Fly Needle at seed 1701")

	# These are the same registered actions used by the controller mapping. Keep
	# the session's real command path and factory state; do not reposition actors.
	await _tap_action(session, "rt09_mode")
	await _tap_action(session, "rt08_target_next")
	await _tap_action(session, "rt08_target_next")
	state = session.get("state")
	assert_eq(String(state["actors"]["hero"]["control_mode"]), "manual")
	assert_eq(String(session.get("_target_id")), "netter")
	await _tap_action(session, "rt08_right")
	_advance(session, 8)
	await _tap_action(session, "rt08_down")
	_advance(session, 8)
	await _tap_action(session, "rt08_down")
	_advance(session, 8)
	state = session.get("state")
	assert_eq(int(state["combat_tick"]), 30)
	assert_eq([state["actors"]["hero"]["cell_x"], state["actors"]["hero"]["cell_y"]],
		[2, 5], "manual movement reaches the lower approach lane")
	while int(state["combat_tick"]) < 102:
		session.call("_advance_tick")
		state = session.get("state")
	assert_eq(String(state["actors"]["netter"]["action_phase"]), "windup")
	var netter_card := String(state["actors"]["netter"]["action_card_instance_id"])
	assert_eq(String(state["actors"]["netter"]["deck_state"]["skill_by_instance"].get(
		netter_card, "")), "rt.skill.c01_snare_net",
		"the needle interrupts a real Snare Net startup, not a basic attack")
	assert_eq([state["actors"]["netter"]["cell_x"], state["actors"]["netter"]["cell_y"]],
		[2, 4], "the netter winds up in the adjacent lane")
	assert_eq(String(state["actors"]["hero"]["deck_state"]["prepared"][0]), opening_id,
		"manual control saved the opening needle for this threat")
	await _tap_action(session, "rt08_play")
	state = session.get("state")
	assert_eq(int(state["combat_tick"]), 103)
	assert_eq(String(state["actors"]["hero"]["action_card_instance_id"]), opening_id)
	assert_false(state["actors"]["hero"]["deck_state"]["prepared"].has(opening_id))
	session.call("_advance_tick")
	state = session.get("state")
	assert_eq(int(state["combat_tick"]), 104)
	assert_eq(state["projectiles"].size(), 1,
		"the committed needle exists independently while it travels")
	session.call("_advance_tick")
	state = session.get("state")
	assert_eq(int(state["combat_tick"]), 105)
	assert_eq(String(state["actors"]["netter"]["action_phase"]), "hard_cc",
		"the needle interrupts the netter's live windup")
	assert_eq(int(state["actors"]["netter"]["hard_cc_until_tick"]), 110)
	assert_eq(int(state["actors"]["netter"]["stats"]["hp"]), 59)
	for other_id in ["blade", "archer"]:
		assert_ne(String(state["actors"][other_id]["action_phase"]), "hard_cc",
			"the needle does not stop the other enemy: %s" % other_id)
	print("C02 Fly Needle route: seed=1701 windup=102 play=103 projectile=104 netter_stunned=105")
	viewport.queue_free()
	await get_tree().process_frame


func _tap_action(session: Node, action: String) -> void:
	Input.action_press(action)
	session.call("_advance_tick")
	Input.action_release(action)
	await get_tree().process_frame


func _advance(session: Node, ticks: int) -> void:
	for _index in range(ticks):
		session.call("_advance_tick")
