extends GutTest
## The launcher C02 route can interrupt the netter while an archer shot stays live.
## Explicit legacy live-Orders coverage; the paused-sheet default has its own suite.

const GROUP_SCENE := preload("res://game/battle/group_trial_c02.tscn")
const NEEDLE_SKILL_ID := "rt.skill.c01_fly_needle"
const SNARE_SKILL_ID := "rt.skill.c01_snare_net"
const SEARCH_TICK_LIMIT := 250


func test_focus_needle_interrupt_and_released_bolt_share_one_reducer_beat() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var session: Node = GROUP_SCENE.instantiate()
	session.set("compact_paused_party_orders", false)
	session.process_mode = Node.PROCESS_MODE_DISABLED
	session.set_process(false)
	session.set_physics_process(false)
	viewport.add_child(session)
	await get_tree().process_frame
	var state: Dictionary = session.get("state")
	assert_eq(String(session.get("content_directory")),
		"res://labs/combat_rt_lab/data/rt_c02_group_training_v2")
	assert_eq(int(state.get("world_seed", -1)), 1713,
		"this is the launcher scene's actual candidate seed")
	assert_eq(String(state.get("phase", "")), "action")
	assert_true(_needle_at_queue_head(state["actors"]["hero"]))

	# Keep the ordinary session command route and the exact opening decision.
	await _tap_action(session, "rt09_mode")
	session.call("_on_party_order_requested", "companion",
		{"order": "focus_target", "target_id": "blade"})
	state = session.get("state")
	assert_eq(String(state["actors"]["companion"]["party_order_kind"]), "focus_target")
	assert_eq(String(state["actors"]["companion"]["party_order_target_id"]), "blade")
	var order_steps: Array = (session.get("replay_transcript") as Dictionary)["steps"]
	var order_step: Dictionary = order_steps.back()
	assert_eq(String(order_step["commands"][0]["kind"]), "set_order",
		"the companion instruction must be a committed reducer command")
	await _tap_action(session, "rt08_target_next")
	await _tap_action(session, "rt08_target_next")
	assert_eq(String(session.get("_target_id")), "netter")
	await _tap_action(session, "rt08_right")
	_advance(session, 8)
	state = session.get("state")

	var archer_shot_id := ""
	var snare_action_id := ""
	while int(state["combat_tick"]) < SEARCH_TICK_LIMIT:
		state = session.get("state")
		var hero: Dictionary = state["actors"]["hero"]
		var companion: Dictionary = state["actors"]["companion"]
		var blade: Dictionary = state["actors"]["blade"]
		var netter: Dictionary = state["actors"]["netter"]
		var distance: int = absi(int(hero["cell_x"]) - int(netter["cell_x"])) \
			+ absi(int(hero["cell_y"]) - int(netter["cell_y"]))
		var companion_blade_distance: int = absi(int(companion["cell_x"]) - int(blade["cell_x"])) \
			+ absi(int(companion["cell_y"]) - int(blade["cell_y"]))
		var snare_card := String(netter["action_card_instance_id"])
		var snare_windup := String(netter["action_phase"]) == "windup" \
			and String(netter["deck_state"]["skill_by_instance"].get(snare_card, "")) == SNARE_SKILL_ID
		var shot := _shot_id(state, "archer")
		if snare_windup and not shot.is_empty() and companion_blade_distance == 1 \
				and String(hero["action_phase"]) == "idle" and not bool(hero["is_moving"]) \
				and not bool(hero["is_downed"]) and distance >= 1 and distance <= 3 \
				and (int(hero["cell_x"]) == int(netter["cell_x"]) \
				or int(hero["cell_y"]) == int(netter["cell_y"])) \
				and _needle_at_queue_head(hero):
			archer_shot_id = shot
			snare_action_id = String(netter["action_id"])
			break
		if not String(state.get("terminal_result", "")).is_empty():
			break
		session.call("_advance_tick")
	assert_false(archer_shot_id.is_empty(),
		"the real encounter must offer a Needle response while a released bolt is live")
	if archer_shot_id.is_empty():
		viewport.queue_free()
		await get_tree().process_frame
		return
	assert_eq(String(state["actors"]["companion"]["party_order_target_id"]), "blade")
	assert_false(snare_action_id.is_empty())
	assert_eq(_shot_id(state, "netter"), "", "the Snare has not released yet")
	(session.get_node("%CompactCards") as Button).pressed.emit()
	await get_tree().process_frame
	var threat := session.get_node("%GroupThreat") as Label
	assert_true(threat.is_visible_in_tree())
	assert_true(threat.text.contains("网手") and threat.text.contains("起手"),
		"the live C02 readout names the committed netter windup")
	assert_true(threat.text.contains("弩手弹道在途"),
		"the already released archer shot remains a separate visible threat")
	var threat_lines := threat.text.split("\n", false)
	assert_eq(threat_lines.size(), 2,
		"windup and released projectile occupy distinct native readout lines")
	assert_true(String(threat_lines[0]).begins_with("WINDUP "))
	assert_true(String(threat_lines[1]).begins_with("FLIGHT "))
	assert_false(threat.text.contains("命中") or threat.text.contains("伤害"),
		"the readout cannot promise future contact or damage")
	var overlap_hash := StateHash.of(state)
	session.call("_refresh")
	assert_eq(StateHash.of(session.get("state")), overlap_hash,
		"projecting threats cannot change canonical combat state")
	var shot_first_visible_tick := int(state["combat_tick"])
	for _index in range(15):
		session.call("_advance_tick")
		state = session.get("state")
		assert_eq(_shot_id(state, "archer"), archer_shot_id,
			"the same committed bolt remains visible through the response interval")
		assert_eq(String(state["actors"]["netter"]["action_id"]), snare_action_id)
		assert_eq(String(state["actors"]["netter"]["action_phase"]), "windup")
		assert_eq(_shot_id(state, "netter"), "")
	assert_eq(int(state["combat_tick"]) - shot_first_visible_tick, 15)
	assert_eq(String(session.get("_target_id")), "netter")
	assert_eq(String(state["actors"]["blade"]["action_phase"]), "windup",
		"the blade's earlier release creates the competing readout")
	var late_hash := StateHash.of(state)
	session.call("_refresh")
	await get_tree().process_frame
	assert_eq(StateHash.of(session.get("state")), late_hash)
	threat_lines = threat.text.split("\n", false)
	assert_eq(threat_lines.size(), 3,
		"the aimed netter, earlier blade and released bolt each have a line")
	assert_true(String(threat_lines[0]).begins_with("WINDUP ")
		and String(threat_lines[0]).contains("网手"),
		"manual aim keeps the committed Snare startup visible")
	assert_true(String(threat_lines[1]).begins_with("OTHER ")
		and String(threat_lines[1]).contains("刀手"),
		"the soonest other startup remains visible")
	assert_true(String(threat_lines[2]).begins_with("FLIGHT ")
		and String(threat_lines[2]).contains("弩手弹道在途"))
	assert_false(threat.text.contains("命中") or threat.text.contains("伤害"))
	var scroll := session.get_node("Margin/Layout/MainRow/ActorScroll") as ScrollContainer
	assert_false(scroll.get_h_scroll_bar().visible or scroll.get_v_scroll_bar().visible)
	assert_true(_inside(scroll, threat))
	assert_true(_inside(scroll, session.get_node("%GroupExit") as Control))
	(session.get_node("%CompactOrders") as Button).pressed.emit()
	await get_tree().process_frame
	assert_true(_inside(scroll, threat) and _inside(scroll,
		(session.get_node("%PartyOrders") as Control).get_node("%IssueButton") as Control),
		"the late three-threat readout and Issue fit together at 640x360")
	assert_false(scroll.get_h_scroll_bar().visible or scroll.get_v_scroll_bar().visible)
	(session.get_node("%CompactCards") as Button).pressed.emit()
	await get_tree().process_frame
	assert_eq(StateHash.of(session.get("state")), late_hash,
		"switching read-only compact panels cannot change the encounter")
	assert_true(_needle_at_queue_head(state["actors"]["hero"]))
	var prepared_id := String(state["actors"]["hero"]["deck_state"]["prepared"][0])
	var companion_hp_before := int(state["actors"]["companion"]["stats"]["hp"])
	var steps_before_play: Array = (session.get("replay_transcript") as Dictionary)["steps"]
	var archer_spawn_seen := false
	for step_value: Variant in steps_before_play:
		var step: Dictionary = step_value
		for event_value: Variant in step["events"]:
			var event: Dictionary = event_value
			if String(event.get("kind", "")) == "projectile_spawned" \
					and String(event.get("projectile_id", "")) == archer_shot_id \
					and String(event.get("actor_id", "")) == "archer":
				archer_spawn_seen = true
	assert_true(archer_spawn_seen, "the bolt has a canonical pre-Needle release event")

	await _tap_action(session, "rt08_play")
	state = session.get("state")
	assert_eq(String(state["actors"]["hero"]["action_card_instance_id"]), prepared_id)
	assert_false(state["actors"]["hero"]["deck_state"]["prepared"].has(prepared_id))
	assert_eq(_shot_id(state, "archer"), archer_shot_id,
		"the released bolt persists when Fly Needle is commanded")
	session.call("_advance_tick")
	state = session.get("state")
	assert_eq(_shot_id(state, "archer"), archer_shot_id,
		"the same bolt persists when Fly Needle releases")
	var needle_shot_id := _shot_id(state, "hero")
	assert_false(needle_shot_id.is_empty(), "Fly Needle releases a separate projectile")
	session.call("_advance_tick")
	state = session.get("state")
	assert_eq(String(state["actors"]["netter"]["action_phase"]), "hard_cc")
	assert_lt(int(state["actors"]["companion"]["stats"]["hp"]), companion_hp_before)
	for other_id in ["blade", "archer"]:
		assert_ne(String(state["actors"][other_id]["action_phase"]), "hard_cc",
			"Fly Needle only controls its target")

	var steps_after_play: Array = (session.get("replay_transcript") as Dictionary)["steps"]
	assert_eq(steps_after_play.size(), steps_before_play.size() + 3)
	var play_step: Dictionary = steps_after_play[steps_before_play.size()]
	assert_eq(String(play_step["commands"][0]["kind"]), "play_prepared")
	assert_eq(String(play_step["commands"][0]["payload"]["card_instance_id"]), prepared_id)
	assert_eq(String(play_step["commands"][0]["payload"]["target_id"]), "netter")
	var needle_spawned := false
	var snare_released := false
	for step_value: Variant in steps_after_play:
		var step: Dictionary = step_value
		for event_value: Variant in step["events"]:
			var event: Dictionary = event_value
			if String(event.get("kind", "")) != "projectile_spawned":
				continue
			if String(event.get("projectile_id", "")) == needle_shot_id \
					and String(event.get("actor_id", "")) == "hero":
				needle_spawned = true
			if String(event.get("projectile_id", "")) == snare_action_id + "_p0":
				snare_released = true
	assert_true(needle_spawned)
	assert_false(snare_released, "the interrupted Snare never releases a net")
	var impact_step: Dictionary = steps_after_play.back()
	var archer_contact := false
	var archer_hit_tick := -1
	var needle_hit_tick := -1
	var netter_control_tick := -1
	for event_value: Variant in impact_step["events"]:
		var event: Dictionary = event_value
		if String(event.get("kind", "")) == "projectile_contact" \
				and String(event.get("projectile_id", "")) == archer_shot_id \
				and String(event.get("target_id", "")) == "companion":
			archer_contact = true
		if String(event.get("kind", "")) == "hit" \
				and String(event.get("source", "")) == "projectile" \
				and String(event.get("attacker_id", "")) == "archer" \
				and String(event.get("target_id", "")) == "companion" \
				and String(event.get("ledger_key", "")).begins_with(archer_shot_id + "|"):
			archer_hit_tick = int(event["tick"])
		if String(event.get("kind", "")) == "hit" \
				and String(event.get("source", "")) == "projectile" \
				and String(event.get("attacker_id", "")) == "hero" \
				and String(event.get("target_id", "")) == "netter" \
				and String(event.get("ledger_key", "")).begins_with(needle_shot_id + "|"):
			needle_hit_tick = int(event["tick"])
		if String(event.get("kind", "")) == "hard_cc_started" \
				and String(event.get("actor_id", "")) == "netter":
			netter_control_tick = int(event["tick"])
	assert_true(archer_contact, "the same released bolt makes contact with the companion")
	assert_gte(archer_hit_tick, 0, "the same released bolt deals canonical damage")
	assert_gte(needle_hit_tick, 0, "Fly Needle hits the real Snare caster")
	assert_gte(netter_control_tick, 0, "Fly Needle interrupts the real Snare action")
	assert_eq(archer_hit_tick, needle_hit_tick)
	assert_eq(needle_hit_tick, netter_control_tick,
		"the bolt and target-local interrupt resolve in one reducer tick")
	print("C02 overlapping beat: seed=1713 bolt=%s reducer_tick=%d" % [
		archer_shot_id, archer_hit_tick])
	viewport.queue_free()
	await get_tree().process_frame


func _needle_at_queue_head(hero: Dictionary) -> bool:
	var prepared: Array = hero["deck_state"]["prepared"]
	if prepared.is_empty():
		return false
	var instance_id := String(prepared[0])
	return String(hero["deck_state"]["skill_by_instance"].get(instance_id, "")) == NEEDLE_SKILL_ID


func _shot_id(state: Dictionary, owner_id: String) -> String:
	for encoded_value: Variant in state.get("projectiles", []):
		var fields := String(encoded_value).split("|", false)
		if fields.size() > 1 and String(fields[1]) == owner_id:
			return String(fields[0])
	return ""


func _tap_action(session: Node, action: String) -> void:
	Input.action_press(action)
	session.call("_advance_tick")
	Input.action_release(action)
	await get_tree().process_frame


func _advance(session: Node, ticks: int) -> void:
	for _index in range(ticks):
		session.call("_advance_tick")


func _inside(container: Control, item: Control) -> bool:
	var bounds := container.get_global_rect()
	var item_bounds := item.get_global_rect()
	return item_bounds.position.x >= bounds.position.x - 0.5 \
		and item_bounds.position.y >= bounds.position.y - 0.5 \
		and item_bounds.end.x <= bounds.end.x + 0.5 \
		and item_bounds.end.y <= bounds.end.y + 0.5
