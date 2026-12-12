extends GutTest
## A registered move can dodge an already released C02 archer bolt.

const GROUP_SCENE := preload("res://game/battle/group_trial_c02.tscn")
const SHOT_ID := "act_archer_82_rt09_archer_82_p0"


func test_released_archer_bolt_hits_idle_hero_but_misses_after_left_input() -> void:
	var control: Dictionary = await _run_case(false)
	var dodge: Dictionary = await _run_case(true)
	assert_eq(control["shot_id"], SHOT_ID)
	assert_eq(dodge["shot_id"], SHOT_ID,
		"both branches must respond to the same deterministic released shot")
	assert_eq(control["shot_tick"], 95)
	assert_eq(dodge["shot_tick"], 95)
	assert_eq(control["hero_release_cell"], [2, 3])
	assert_eq(dodge["hero_release_cell"], [2, 3])
	assert_eq(control["ticks_per_cell"], 6)
	assert_eq(dodge["ticks_per_cell"], 6)
	assert_eq(control["contact_tick"], 106)
	assert_eq(control["hit_tick"], 106)
	assert_eq(control["hit_target"], "hero")
	assert_eq(control["hit_damage"], 4)
	assert_eq(control["expired_tick"], -1)
	assert_eq(dodge["move_command_kind"], "move")
	assert_eq(dodge["move_command_source"], "manual")
	assert_eq(dodge["move_command_cell"], [1, 3])
	assert_eq(dodge["hero_new_cell_tick"], 104)
	assert_eq(dodge["contact_tick"], -1,
		"the bolt must not contact the hero after the move commits")
	assert_eq(dodge["hit_tick"], -1,
		"the same shot must not cause a canonical hit")
	assert_eq(dodge["expired_tick"], 118)
	assert_eq(dodge["expired_reason"], "blocked_or_out_of_bounds")
	print("C02 released bolt dodge: shot=%s idle_hit=%d left_move=%d expired=%d" % [
		SHOT_ID, control["hit_tick"], dodge["hero_new_cell_tick"], dodge["expired_tick"]])


func _run_case(move_left: bool) -> Dictionary:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var session: Node = GROUP_SCENE.instantiate()
	session.process_mode = Node.PROCESS_MODE_DISABLED
	session.set_process(false)
	session.set_physics_process(false)
	viewport.add_child(session)
	await get_tree().process_frame
	var state: Dictionary = session.get("state")
	assert_eq(int(state.get("world_seed", -1)), 1713)
	assert_eq(String(session.get("content_directory")),
		"res://labs/combat_rt_lab/data/rt_c02_group_training_v2")
	await _tap_action(session, "rt09_mode")
	session.call("_on_party_order_requested", "companion",
		{"order": "focus_target", "target_id": "blade"})
	await _tap_action(session, "rt08_target_next")
	await _tap_action(session, "rt08_target_next")
	await _tap_action(session, "rt08_right")
	for _index in range(8):
		session.call("_advance_tick")
	state = session.get("state")
	var shot := _archer_shot(state)
	while shot.is_empty() and int(state["combat_tick"]) < 200:
		session.call("_advance_tick")
		state = session.get("state")
		shot = _archer_shot(state)
	assert_false(shot.is_empty(), "the launcher route must release an archer bolt")
	if shot.is_empty():
		viewport.queue_free()
		await get_tree().process_frame
		return {}
	var fields := shot.split("|", false)
	var hero: Dictionary = state["actors"]["hero"]
	var out := {"shot_id": String(fields[0]), "shot_tick": int(state["combat_tick"]),
		"ticks_per_cell": int(fields[10]), "hero_release_cell": [int(hero["cell_x"]), int(hero["cell_y"])],
		"contact_tick": -1, "hit_tick": -1, "hit_target": "", "hit_damage": -1,
		"expired_tick": -1, "expired_reason": "", "hero_new_cell_tick": -1,
		"move_command_kind": "", "move_command_source": "", "move_command_cell": []}
	assert_eq(String(hero["action_phase"]), "idle")
	assert_eq([int(fields[3]), int(fields[4])], [2, 5])
	assert_eq([int(fields[5]), int(fields[6])], [0, -1])
	assert_true(String(session.call("_group_context_threat_text")).contains(
		"弩手弹道在途"), "the readout labels an actual released shot")
	if move_left:
		await _tap_action(session, "rt08_left")
		state = session.get("state")
		var move_step: Dictionary = (session.get("replay_transcript") as Dictionary)["steps"].back()
		var commands: Array = move_step["commands"]
		assert_eq(commands.size(), 1, "left input must produce one recorded command")
		if commands.size() == 1:
			var command: Dictionary = commands[0]
			assert_eq(String(command["actor_id"]), "hero")
			out["move_command_kind"] = String(command["kind"])
			out["move_command_source"] = String(command["source"])
			out["move_command_cell"] = command["payload"]["cell"]
	for _index in range(40):
		session.call("_advance_tick")
		state = session.get("state")
		hero = state["actors"]["hero"]
		if int(out["hero_new_cell_tick"]) < 0 and [int(hero["cell_x"]), int(hero["cell_y"])] == [1, 3]:
			out["hero_new_cell_tick"] = int(state["combat_tick"])
		var step: Dictionary = (session.get("replay_transcript") as Dictionary)["steps"].back()
		for event_value: Variant in step["events"]:
			var event: Dictionary = event_value
			if String(event.get("projectile_id", "")) == String(out["shot_id"]):
				if String(event.get("kind", "")) == "projectile_contact":
					out["contact_tick"] = int(event["tick"])
				elif String(event.get("kind", "")) == "projectile_expired":
					out["expired_tick"] = int(event["tick"])
					out["expired_reason"] = String(event["reason"])
			if String(event.get("kind", "")) == "hit" \
					and String(event.get("ledger_key", "")).begins_with(String(out["shot_id"]) + "|"):
				out["hit_tick"] = int(event["tick"])
				out["hit_target"] = String(event["target_id"])
				out["hit_damage"] = int(event["damage"])
		if int(out["hit_tick"]) >= 0 or int(out["expired_tick"]) >= 0:
			break
	viewport.queue_free()
	await get_tree().process_frame
	return out


func _archer_shot(state: Dictionary) -> String:
	for raw: Variant in state.get("projectiles", []):
		var fields := String(raw).split("|", false)
		if fields.size() > 1 and String(fields[1]) == "archer":
			return String(raw)
	return ""


func _tap_action(session: Node, action: String) -> void:
	Input.action_press(action)
	session.call("_advance_tick")
	Input.action_release(action)
	await get_tree().process_frame
