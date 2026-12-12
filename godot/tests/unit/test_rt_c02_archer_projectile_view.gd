extends GutTest
## C02-only threat presentation reads committed action and projectile timing facts.

const BOARD_VIEW_SCENE := preload("res://labs/combat_rt_lab/presentation/board_view.tscn")


func test_c02_archer_projection_uses_encoded_shot_interval_without_changing_state() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var view: RtBoardView = BOARD_VIEW_SCENE.instantiate() as RtBoardView
	viewport.add_child(view)
	await get_tree().process_frame

	var scenario := {"id": "rt.scenario.c02_initial_auto", "objective": "defeat",
		"width": 8, "height": 7, "terrain": [
			"........", "........", "........", "........",
			"........", "........", "........"], "units": []}
	var state := _shot_state()
	var original := state.duplicate(true)
	view.group_enemy_windup_lanes = true
	view.present_scenario(scenario)
	view.present_battle(state)
	assert_true(view.canvas.group_enemy_windup_lanes)
	assert_eq(state, original, "projection cannot mutate canonical battle data")
	assert_eq(view.canvas.actor_facts[0]["action_skill_id"], "rt.skill.c02_crossbow_bolt",
		"the windup cue can read the committed archer card")
	assert_eq(view.canvas.projectile_facts.size(), 2)
	var shot: Dictionary = view.canvas.projectile_facts[0]
	assert_eq(String(shot["owner_id"]), "archer")
	assert_eq(int(shot["next_tick"]), 45)
	assert_eq(int(shot["ticks_per_cell"]), 6)
	assert_true(view.canvas._is_group_archer_projectile(shot))
	assert_eq(view.canvas._group_archer_projectile_center(shot,
		Vector2(100, 100), 40.0, 0.0), Vector2(120, 100),
		"the bolt is half a cell ahead halfway through its encoded interval")
	assert_false(view.canvas._is_group_archer_projectile(view.canvas.projectile_facts[1]),
		"the netter's separate shot keeps its previous presentation")

	view.group_enemy_windup_lanes = false
	view.present_scenario(scenario)
	view.present_battle(state)
	assert_false(view.canvas.group_enemy_windup_lanes)
	assert_false(view.canvas._is_group_archer_projectile(view.canvas.projectile_facts[0]))
	assert_eq(view.canvas._group_archer_projectile_center(view.canvas.projectile_facts[0],
		Vector2(100, 100), 40.0, 0.0), Vector2(100, 100),
		"the C01/default board keeps its existing projectile position")
	viewport.queue_free()
	await get_tree().process_frame


func _shot_state() -> Dictionary:
	return {"objective": "defeat", "combat_tick": 42,
		"board": {"width": 8, "height": 7, "terrain": [
			"........", "........", "........", "........",
			"........", "........", "........"]},
		"actors": {"archer": {"side": "enemy", "cell_x": 2, "cell_y": 2,
			"stats": {"hp": 40, "hp_max": 40}, "action_phase": "windup",
			"action_card_instance_id": "archer_card",
			"deck_state": {"skill_by_instance": {
				"archer_card": "rt.skill.c02_crossbow_bolt"}},
			"action_shape": "line_projectile", "action_range": 4,
			"action_facing_x": 1, "action_facing_y": 0,
			"action_start_tick": 40, "action_windup_ticks": 12}},
		"skills": {"rt.skill.c02_crossbow_bolt": {
			"display_name": "Readable C02 bolt"}},
		"projectiles": [
			"archer_p0|archer|enemy|3|2|1|0|45|5|4|6|1|0",
			"netter_p0|netter|enemy|2|4|0|-1|43|5|1|1|1|0"]}
