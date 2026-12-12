extends GutTest
## C02's gutter readout must project only visible, committed battle facts.

const BOARD_VIEW_SCENE := preload("res://labs/combat_rt_lab/presentation/board_view.tscn")


func test_group_readout_tracks_target_order_and_head_without_mutating_state() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var view: RtBoardView = BOARD_VIEW_SCENE.instantiate() as RtBoardView
	viewport.add_child(view)
	await get_tree().process_frame
	view.group_tactical_readout = true
	view.qinghe_c01_environment_art = true
	view.present_scenario(_scenario())
	var state := _state()
	var original := state.duplicate(true)
	view.present_battle(state, "netter", {}, [], _names(), "hero")
	assert_eq(state, original, "readout cannot write canonical battle state")
	assert_true(view.canvas.group_readout_active)
	assert_eq(view.canvas.group_target_text, "网手  60 HP")
	assert_eq(view.canvas.group_companion_text, "集火 刀手")
	assert_eq(view.canvas.group_next_card_text, "飞针")
	assert_true(view.canvas.qinghe_c01_environment_art,
		"the opt-in readout shares the authored 8x7 arena")

	state["actors"]["companion"]["party_order_kind"] = "withdraw"
	state["actors"]["companion"]["party_order_cell_x"] = 1
	state["actors"]["companion"]["party_order_cell_y"] = 3
	state["actors"]["hero"]["deck_state"]["prepared"].clear()
	view.present_battle(state, "archer", {}, [], _names(), "hero")
	assert_eq(view.canvas.group_target_text, "弩手  40 HP")
	assert_eq(view.canvas.group_companion_text, "撤退 1,3")
	assert_eq(view.canvas.group_next_card_text, "无 · 普攻可用")

	state["terminal_result"] = "player_win"
	view.present_battle(state, "archer", {}, [], _names(), "hero")
	assert_false(view.canvas.group_readout_active,
		"the terminal result owns attention after battle ends")
	state["terminal_result"] = ""
	view.group_tactical_readout = false
	view.present_battle(state, "archer", {}, [], _names(), "hero")
	assert_false(view.canvas.group_readout_active,
		"other battle views keep their previous presentation")
	viewport.queue_free()
	await get_tree().process_frame


func _scenario() -> Dictionary:
	return {"id": "rt.scenario.c02_initial_auto", "objective": "defeat",
		"width": 8, "height": 7, "terrain": [
			".......E", "..#.....", "........", "...#....",
			"........", "....#...", "........"], "units": []}


func _state() -> Dictionary:
	return {"phase": "action", "terminal_result": "", "objective": "defeat",
		"combat_tick": 42, "board": {"width": 8, "height": 7,
			"terrain": _scenario()["terrain"]},
		"skills": {"fly_needle": {"display_name": "飞针"}},
		"projectiles": [],
		"actors": {
			"hero": {"side": "player", "cell_x": 2, "cell_y": 3,
				"stats": {"hp": 120, "hp_max": 120},
				"deck_state": {"prepared": ["hero_card"],
					"skill_by_instance": {"hero_card": "fly_needle"}}},
			"companion": {"side": "player", "cell_x": 2, "cell_y": 2,
				"stats": {"hp": 80, "hp_max": 80},
				"party_order_kind": "focus_target", "party_order_target_id": "blade"},
			"blade": {"side": "enemy", "cell_x": 3, "cell_y": 2,
				"stats": {"hp": 55, "hp_max": 55}},
			"archer": {"side": "enemy", "cell_x": 5, "cell_y": 2,
				"stats": {"hp": 40, "hp_max": 40}},
			"netter": {"side": "enemy", "cell_x": 5, "cell_y": 4,
				"stats": {"hp": 60, "hp_max": 60}}}}


func _names() -> Dictionary:
	return {"hero": "少侠", "companion": "同伴", "blade": "刀手",
		"archer": "弩手", "netter": "网手"}
