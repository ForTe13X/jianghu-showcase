extends GutTest
## Actual materialized five-actor source and owning checkpoint planner.
## Fixture locality and synthetic GUI/action input are unit evidence, not Main
## travel, physical-controller, native-pixel or World settlement evidence.

const Fixture = preload("res://tests/unit/lu_qing_companion_fixture.gd")
const Scene = preload("res://game/battle/lu_qing_companion_world_session.tscn")
const Session = preload("res://game/battle/lu_qing_companion_world_session.gd")
const Hud = preload("res://game/battle/lu_qing_companion_world_hud.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Tx = preload("res://game/battle/lu_qing_companion_transaction.gd")
const Protocol = preload("res://game/battle/lu_qing_companion_battle_protocol.gd")
const Hash = preload("res://core/state_hash.gd")
var _pending: Dictionary = {}
var _prepared: Dictionary = {}
var _host_world: Dictionary = {}
var _viewport: SubViewport
var _host: Control
var _session: RtBattleSession
var _checkpoint_ok := true
var _menu_requests := 0


func before_all() -> void:
	var world := Fixture.contact_world()
	assert_false(world.is_empty(), "declared source fixture must construct through public World plans")
	if world.is_empty(): return
	var begun := Tx.begin(world, "saber")
	assert_true(begun.get("ok", false), str(begun.get("diagnostic")))
	if not begun.get("ok", false): return
	_pending = begun["candidate_state"]
	_prepared = Tx.prepare(_pending)
	assert_true(_prepared.get("ok", false), str(_prepared.get("diagnostic")))


func after_each() -> void:
	for action: String in ["rt08_play", "rt08_discard"]:
		if InputMap.has_action(action): Input.action_release(action)
	if is_instance_valid(_viewport): _viewport.queue_free()
	await get_tree().process_frame
	await get_tree().process_frame
	_viewport = null
	_host = null
	_session = null


func _entry() -> Dictionary:
	var active: Dictionary = _pending[World.ACTIVE_BATTLE_KEY]
	return {"schema_version": 1, "content_directory": active["content_directory"],
		"content_hash": active["content_hash"], "scenario_id": active["scenario_id"],
		"battle_id": active["battle_id"], "seed": active["seed"],
		"checkpoint": active["checkpoint_payload"], "player_actor_id": "player"}


func _checkpoint(payload: String, segment: Dictionary) -> bool:
	if not _checkpoint_ok: return false
	var plan := Tx.checkpoint(_host_world, payload, segment)
	if not plan.get("ok", false): return false
	_host_world = plan["candidate_state"]
	return true


func _mount(dimensions: Vector2i = Vector2i(640, 360)) -> void:
	_checkpoint_ok = true
	_menu_requests = 0
	_host_world = _pending.duplicate(true)
	_viewport = SubViewport.new()
	_viewport.size = dimensions
	_viewport.disable_3d = true
	_viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_viewport)
	_host = Control.new()
	_viewport.add_child(_host)
	_host.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_session = Scene.instantiate()
	_session.configure_materialized_pending_entry(_entry(), _prepared["content"], _checkpoint)
	_session.connect("pending_menu_requested", func() -> void: _menu_requests += 1)
	_host.add_child(_session)
	_session.set_process(false)
	_session.set_physics_process(false)
	await _layout_frames()
	assert_false(_session.state.is_empty())
	assert_false(_session.get("_checkpoint_failed"), "mount uses an actual independently replayed owning checkpoint")


func _layout_frames() -> void:
	for index in 3: await get_tree().process_frame


func _enter_action() -> void:
	var deck: Dictionary = _session.state["actors"]["player"]["deck_state"]
	var selected: Array = deck["candidates"].slice(0, mini(3, deck["candidates"].size()))
	assert_gte(selected.size(), 2, "the actual owned opening offers enough cards to exercise cycling")
	_session.call("_on_draft_confirmation", selected)
	_session.set_process(false)
	_session.set_physics_process(false)
	var focus := _viewport.gui_get_focus_owner()
	if focus != null: focus.release_focus()
	_session.call("_release_unheld_action_blocks")
	await _layout_frames()
	assert_eq(_session.state["phase"], "action")


func _click(control: Control) -> void:
	var point := (control.get_global_transform_with_canvas() * Rect2(Vector2.ZERO, control.size)).get_center()
	for pressed: bool in [true, false]:
		var event := InputEventMouseButton.new()
		event.button_index = MOUSE_BUTTON_LEFT
		event.position = point
		event.pressed = pressed
		_viewport.push_input(event, true)


func _draft_cancel(controller: bool = true) -> void:
	for pressed: bool in [true, false]:
		if controller:
			var button := InputEventJoypadButton.new()
			button.device = 0
			button.button_index = JOY_BUTTON_B
			button.pressed = pressed
			_viewport.push_input(button, true)
		else:
			var key := InputEventKey.new()
			key.keycode = KEY_ESCAPE
			key.pressed = pressed
			_viewport.push_input(key, true)
		await get_tree().process_frame


func _facts() -> Dictionary:
	return {"state": Hash.of(_session.state), "world": Hash.of(_host_world),
		"transcript": Hash.of(_session.replay_transcript), "tick": _session.state["combat_tick"],
		"steps": _session.replay_transcript["steps"].size()}


func test_exact_host_tuple_and_all_five_source_actors_are_required() -> void:
	assert_false(_prepared.is_empty())
	if _prepared.is_empty(): return
	var before := Hash.of(_pending)
	assert_eq(Session.host_entry_diagnostic(_entry(), _prepared["content"]), "")
	for mutation: Dictionary in [{"content_directory": "res://labs/combat_rt_lab/data/rt_escort_ledger_v1"},
		{"scenario_id": "rt.scenario.escort_midpoint_trial_v1"}, {"player_actor_id": "lu_qing"},
		{"battle_id": "rt.battle.detached_preview"}, {"content_hash": "0".repeat(64)}]:
		var entry := _entry()
		entry.merge(mutation, true)
		assert_ne(Session.host_entry_diagnostic(entry, _prepared["content"]), "")
	assert_ne(Session.host_entry_diagnostic({}, {}), "")
	await _mount()
	assert_eq(_session.state["actors"].size(), 5)
	for id: String in Protocol.ACTOR_IDS: assert_true(_session.state["actors"].has(id))
	assert_eq(_session.state["actors"]["lu_qing"]["stats"]["hp"], _pending["companions"]["lu_qing"]["hp"])
	assert_eq(Hash.of(_pending), before)


func test_unhosted_world_scene_never_enters_a_standalone_factory_or_clock() -> void:
	_viewport = SubViewport.new()
	_viewport.size = Vector2i(640, 360)
	add_child(_viewport)
	_session = Scene.instantiate()
	_viewport.add_child(_session)
	await _layout_frames()
	assert_eq(_session.state, {})
	assert_false(_session.is_physics_processing())
	assert_false(_session.is_processing_input())
	assert_true(_session.status_label.text.contains("host's materialized source entry"))


func test_two_resolutions_clip_real_board_and_reserve_sheet_without_advancing_source() -> void:
	await _mount()
	await _enter_action()
	var source_before := Hash.of(_session.state)
	var canvas: Control = _session.board_view.canvas
	var clip := canvas.get_parent() as Control
	assert_eq(clip.name, &"CompanionBattleViewport")
	assert_true(clip.clip_contents)
	assert_false(_session.board_view.visible)
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		_viewport.size = dimensions
		await _layout_frames()
		_session.call("_refresh")
		await _layout_frames()
		var safe := Session.viewport_rect(Vector2(dimensions))
		var scale_value := float(dimensions.x) / 640.0
		assert_eq(clip.position, safe.position)
		assert_eq(clip.size, safe.size)
		assert_eq(canvas.position, Vector2.ZERO)
		assert_eq(canvas.size, safe.size)
		var basis: Dictionary = canvas.call("board_projection_geometry")
		assert_eq(basis["cell_size"], 44.0 * scale_value)
		assert_eq(basis["cell_depth"], 33.0 * scale_value)
		assert_eq(basis["height_rise"], 22.0 * scale_value)
		assert_true(_session.open_compact_party_orders())
		await _layout_frames()
		# Opening a hosted pause may commit an empty checkpoint segment. That
		# owning save barrier is not a simulation tick or a local-sheet mutation.
		var before := _facts()
		assert_eq(before["state"], source_before)
		assert_eq(Tx.prepare(_host_world).get("state", {}), _session.state)
		var local_sheet: Dictionary = _session.compact_party_order_facts()["sheet"]
		var panel: Rect2 = local_sheet["panel_rect"]
		var clip_global := clip.get_global_transform_with_canvas() * Rect2(Vector2.ZERO, clip.size)
		assert_false(clip_global.intersects(panel), "actual clipped scenery cannot draw under the paused order rail")
		assert_eq(clip.size.x, safe.size.x - 212.0 * scale_value)
		assert_true(Rect2(Vector2.ZERO, Vector2(dimensions)).encloses(panel))
		assert_eq(_facts(), before, "pause selection/resize do not advance state, RNG, recorder or host World")
		_session.compact_party_order_sheet.call("cancel_selection")
		_session.call("_toggle_pause")
		await _layout_frames()
		assert_false(_session.paused)
		assert_eq(clip.size, safe.size, "cancel/reentry releases only the local sheet rail")
		assert_eq(_facts(), before)


func test_world_chip_draft_keeps_actual_board_visible_and_restores_full_view_after_pause_or_confirm() -> void:
	await _mount()
	var opening_hash := Hash.of(_session.state)
	var offered: Array = _session.state["actors"]["player"]["deck_state"]["candidates"].duplicate()
	assert_gte(offered.size(), 3)
	if offered.size() < 3: return
	var draft: Control = _session.draft_panel
	var canvas: Control = _session.board_view.canvas
	var clip := canvas.get_parent() as Control
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		_viewport.size = dimensions
		await _layout_frames()
		_session.call("_refresh")
		await _layout_frames()
		var panel_rect := Rect2(draft.position, draft.size * draft.scale)
		var board_rect := Rect2(clip.position, clip.size)
		assert_true(Session.viewport_rect(Vector2(dimensions)).encloses(panel_rect))
		assert_false(board_rect.intersects(panel_rect), "all real scenery, actors and rays use the neighboring clip")
		assert_lte(panel_rect.size.x, float(dimensions.x) * 0.30)
		assert_gte(board_rect.size.x, float(dimensions.x) * 0.68)
		assert_eq(canvas.call("board_direction_screen", Vector2.RIGHT), Vector2.RIGHT)
		assert_eq(canvas.call("board_direction_screen", Vector2.UP), Vector2.UP)
		var pose: Dictionary = canvas.call("depth_actor_pose", "player")
		var foot: Vector2 = canvas.call("depth_project", pose["cell"], pose["z"])
		assert_eq(canvas.call("order_cell_at_local_point", foot), Vector2i(pose["cell"]))
		assert_eq(Hash.of(_session.state), opening_hash)
		assert_eq(draft.get("candidate_instances"), offered)
		var rail := draft.get("_queue_row") as VBoxContainer
		var offers := draft.get("_offer_row") as Control
		var rail_rect := rail.get_global_transform_with_canvas() * Rect2(Vector2.ZERO, rail.size)
		var offers_rect := offers.get_global_transform_with_canvas() * Rect2(Vector2.ZERO, offers.size)
		assert_gte(rail_rect.position.x, offers_rect.end.x, "read-only queue is beside offers, never another row below them")
		assert_eq(rail.get_child_count(), 3)
		assert_true(rail.find_children("*", "Button", true, false).is_empty(), "automatic queue rail has no manual ordering controls")
		for instance: String in offered:
			assert_null(draft.call("candidate_control", instance, "up"))
			assert_null(draft.call("candidate_control", instance, "down"))
	for index: int in range(3):
		_click(draft.call("candidate_control", String(offered[index]), "toggle"))
		await _layout_frames()
	assert_eq(draft.get("selected_instances"), offered.slice(0, 3))
	var selected_facts := _facts()
	_click(draft.call("candidate_control", String(offered[1]), "toggle"))
	await _layout_frames()
	assert_eq(draft.get("selected_instances"), [offered[0], offered[2]], "selected offer cancels without moving other picks")
	await _draft_cancel()
	assert_eq(draft.get("selected_instances"), [offered[0]], "ordinary B undoes the last local pick")
	assert_eq(_facts(), selected_facts)
	_click(draft.call("candidate_control", String(offered[2]), "toggle"))
	await _layout_frames()
	_click(draft.call("candidate_control", String(offered[1]), "toggle"))
	await _layout_frames()
	var ordered: Array = [offered[0], offered[2], offered[1]]
	assert_eq(draft.get("selected_instances"), ordered)
	await _draft_cancel(false)
	assert_eq(draft.get("selected_instances"), [offered[0], offered[2]], "ordinary Esc uses the same local undo")
	_click(draft.call("candidate_control", String(offered[1]), "toggle"))
	await _layout_frames()
	assert_eq(draft.get("selected_instances"), ordered, "reselection appends and determines default order")
	assert_eq(Hash.of(_session.state), opening_hash, "GUI choice/cancel/reselect cannot spend, shuffle or commit")
	_session.call("_toggle_pause")
	await _layout_frames()
	assert_false(draft.visible)
	assert_eq(Rect2(clip.position, clip.size), Session.viewport_rect(_session.size), "pause releases the local draft rail")
	_session.call("_toggle_pause")
	await _layout_frames()
	assert_true(draft.visible)
	assert_eq(draft.get("selected_instances"), ordered)
	assert_eq(Hash.of(_session.state), opening_hash)
	assert_false(Rect2(clip.position, clip.size).intersects(Rect2(draft.position, draft.size * draft.scale)))
	_click(draft.get("_confirm") as Control)
	await _layout_frames()
	_session.set_physics_process(false)
	assert_eq(_session.state["phase"], "action")
	assert_eq(_session.state["actors"]["player"]["deck_state"]["prepared"], ordered)
	assert_false(draft.visible)
	assert_eq(Rect2(clip.position, clip.size), Session.viewport_rect(_session.size), "ordinary confirmation restores full battle framing")


func test_compact_draft_b_hold_release_and_empty_queue_only_edit_local_selection() -> void:
	await _mount()
	var draft: Control = _session.draft_panel
	var offered: Array = _session.state["actors"]["player"]["deck_state"]["candidates"]
	assert_gte(offered.size(), 3)
	if offered.size() < 3: return
	var canonical := _facts()
	for index: int in range(3):
		_click(draft.call("candidate_control", String(offered[index]), "toggle"))
		await _layout_frames()
	assert_eq(draft.get("selected_instances"), offered.slice(0, 3))
	for repeated_press: int in range(2):
		var held := InputEventJoypadButton.new()
		held.device = 0
		held.button_index = JOY_BUTTON_B
		held.pressed = true
		_viewport.push_input(held, true)
		await _layout_frames()
		assert_eq(draft.get("selected_instances"), offered.slice(0, 2), "a held B cannot drain multiple local slots")
	var released := InputEventJoypadButton.new()
	released.device = 0
	released.button_index = JOY_BUTTON_B
	_viewport.push_input(released, true)
	await _layout_frames()
	await _draft_cancel()
	assert_eq(draft.get("selected_instances"), offered.slice(0, 1), "release permits one fresh undo")
	await _draft_cancel()
	assert_eq(draft.get("selected_instances"), [])
	await _draft_cancel()
	await _draft_cancel(false)
	assert_eq(draft.get("selected_instances"), [], "B/Esc on zero picks is consumed without leaving combat")
	assert_true(draft.visible)
	assert_false(_session.paused)
	assert_eq(_facts(), canonical, "selection/held undo/empty undo cannot mutate World, battle, recorder, tick or RNG")


func test_compact_cancel_closes_help_and_cannot_be_reused_from_help_or_pause_without_release() -> void:
	await _mount()
	var draft: Control = _session.draft_panel
	var offered: Array = draft.get("candidate_instances")
	assert_gte(offered.size(), 2)
	if offered.size() < 2: return
	for index: int in range(2):
		_click(draft.call("candidate_control", String(offered[index]), "toggle"))
		await _layout_frames()
	var chosen: Array = offered.slice(0, 2)
	_session.call("_open_help")
	await _layout_frames()
	assert_true(_session.help_overlay.visible)
	assert_true(_session.paused)
	var help_facts := _facts()
	for repeated_press: int in range(2):
		var press := InputEventJoypadButton.new()
		press.device = 0
		press.button_index = JOY_BUTTON_B
		press.pressed = true
		_viewport.push_input(press, true)
		await _layout_frames()
		assert_false(_session.help_overlay.visible, "B belongs to the visible help owner first")
		assert_false(_session.paused)
		assert_eq(draft.get("selected_instances"), chosen, "help-closing B cannot also undo or be reused while held")
	assert_eq(_facts(), help_facts)
	var release := InputEventJoypadButton.new()
	release.device = 0
	release.button_index = JOY_BUTTON_B
	_viewport.push_input(release, true)
	await _layout_frames()
	await _draft_cancel()
	assert_eq(draft.get("selected_instances"), offered.slice(0, 1))
	_session.call("_toggle_pause")
	await _layout_frames()
	assert_true(_session.paused)
	var pause_facts := _facts()
	var paused_press := InputEventJoypadButton.new()
	paused_press.device = 0
	paused_press.button_index = JOY_BUTTON_B
	paused_press.pressed = true
	_viewport.push_input(paused_press, true)
	await _layout_frames()
	assert_true(_session.paused)
	_session.call("_toggle_pause")
	await _layout_frames()
	var held_press := InputEventJoypadButton.new()
	held_press.device = 0
	held_press.button_index = JOY_BUTTON_B
	held_press.pressed = true
	_viewport.push_input(held_press, true)
	await _layout_frames()
	assert_eq(draft.get("selected_instances"), offered.slice(0, 1), "pause-held B is not a new draft gesture")
	assert_eq(_facts(), pause_facts)
	var final_release := InputEventJoypadButton.new()
	final_release.device = 0
	final_release.button_index = JOY_BUTTON_B
	_viewport.push_input(final_release, true)
	await _layout_frames()
	await _draft_cancel()
	assert_eq(draft.get("selected_instances"), [], "a new press after release can undo normally")


func test_actual_paused_sheet_resume_records_one_lu_order_and_only_one_normal_tick() -> void:
	await _mount()
	await _enter_action()
	assert_true(_session.open_compact_party_orders())
	var before := _facts()
	var sheet: Control = _session.compact_party_order_sheet
	sheet.call("select_order", "hold_cell")
	sheet.call("select_cell", Vector2i(9, 8))
	assert_true(sheet.call("stage_proposal"))
	assert_eq(_session.compact_party_order_facts()["proposal"]["companion_id"], "lu_qing")
	await _layout_frames()
	assert_eq(_facts(), before)
	_click(sheet.call("control_for", "ContinueButton") as Control)
	await _layout_frames()
	assert_false(_session.paused)
	assert_false(sheet.visible)
	assert_eq(_session.state["combat_tick"], int(before["tick"]) + 1)
	assert_eq(_session.replay_transcript["steps"].size(), int(before["steps"]) + 1)
	var commands: Array = _session.replay_transcript["steps"].back()["commands"]
	assert_eq(commands.size(), 1)
	if commands.size() == 1:
		assert_eq(commands[0]["kind"], "set_order")
		assert_eq(commands[0]["actor_id"], "lu_qing")
		assert_eq(commands[0]["payload"], {"order": "hold_cell", "cell": [9, 8]})
	assert_eq(_session.state["actors"]["lu_qing"]["party_order_kind"], "hold_cell")
	assert_eq(_session.replay_transcript["final_state_hash"], Hash.of(_session.state))
	assert_true(String(_session.compact_party_order_facts()["feedback"]).contains("已下达"))
	var accepted := _facts()
	await _layout_frames()
	assert_eq(_facts(), accepted, "hidden sheet cannot retry the issued command")


func test_actual_hud_owned_queue_and_controller_x_play_y_cycle_keep_resource_identity() -> void:
	await _mount()
	await _enter_action()
	# Default sorted targeting starts on the distant crossbowman. Select the
	# actual adjacent Saber with the ordinary previous-target shoulder input
	# before asking X to start the three-cell owned flying-knife card.
	Input.action_press("rt08_target_prev")
	_session.call("_advance_tick")
	Input.action_release("rt08_target_prev")
	await get_tree().process_frame
	assert_eq(_session.get("_target_id"), "saber", "ordinary target input selects the actual adjacent guard")
	var hud: Control = _session.get("room_hud")
	var shown: Dictionary = hud.call("world_hud_facts")
	var hero: Dictionary = _session.state["actors"]["player"]
	var lu: Dictionary = _session.state["actors"]["lu_qing"]
	assert_eq(shown["hp"], hero["stats"]["hp"])
	assert_eq(shown["qi"], hero["stats"]["qi"])
	assert_eq(shown["companion_hp"], lu["stats"]["hp"])
	assert_eq(shown["companion_qi_max"], 0, "the real Lu source has no invented Qi capacity")
	assert_eq(shown["companion_qi"], lu["stats"]["qi"])
	var queue: Array = hero["deck_state"]["prepared"].duplicate()
	var stack: Dictionary = _session.board_view.canvas.call("prepared_card_stack_facts")
	assert_eq(stack["cards"].size(), queue.size())
	for index in queue.size(): assert_eq(shown["prepared"][index]["instance_id"], queue[index])
	# InputMap is scene-owned. The same registered controller actions are polled
	# by the real session and submitted through its ordinary recorded Step.
	assert_true(_has_controller_button("rt08_play", JOY_BUTTON_X))
	assert_true(_has_controller_button("rt08_discard", JOY_BUTTON_Y))
	Input.action_press("rt08_discard")
	_session.call("_advance_tick")
	Input.action_release("rt08_discard")
	await get_tree().process_frame
	assert_eq(_session.replay_transcript["steps"].back()["commands"][0]["kind"], "cycle_prepared")
	assert_eq(_session.state["actors"]["player"]["deck_state"]["prepared"], queue.slice(1) + queue.slice(0, 1))
	Input.action_press("rt08_play")
	_session.call("_advance_tick")
	Input.action_release("rt08_play")
	var played: Array = _session.replay_transcript["steps"].back()["commands"]
	assert_eq(played.size(), 1)
	if played.size() == 1:
		assert_eq(played[0]["kind"], "play_prepared")
		assert_eq(played[0]["payload"]["card_instance_id"], queue[1])
	assert_eq(_session.state["actors"]["player"]["action_card_instance_id"], queue[1], "X actually starts the current prepared card")
	var before := Hash.of(_session.state)
	shown["prepared"].clear()
	shown["target"].clear()
	assert_eq(Hash.of(_session.state), before)
	assert_false((hud.call("world_hud_facts") as Dictionary)["prepared"].is_empty())


func _has_controller_button(action: String, button: JoyButton) -> bool:
	for event: InputEvent in InputMap.action_get_events(action):
		if event is InputEventJoypadButton and event.button_index == button: return true
	return false


func test_lu_real_accepted_walk_uses_actual_direction_feet_and_explicit_static_art() -> void:
	await _mount()
	await _enter_action()
	assert_true(_session.open_compact_party_orders())
	var sheet: Control = _session.compact_party_order_sheet
	sheet.call("select_order", "hold_cell")
	sheet.call("select_cell", Vector2i(9, 8))
	assert_true(sheet.call("stage_proposal"))
	_session.call("_toggle_pause")
	var found := false
	for index in 80:
		var actor: Dictionary = _session.state["actors"]["lu_qing"]
		if actor["is_moving"]:
			found = true
			var before := Hash.of(_session.state)
			var canvas: Control = _session.board_view.canvas
			var shown: Dictionary = canvas.call("actor_art_facts", "lu_qing")
			assert_eq(shown["source"], "existing_directional_idle_static_fallback")
			assert_true(shown["fallback"])
			assert_eq(shown["facing"], Vector2i(int(actor["move_to_x"]) - int(actor["move_from_x"]), int(actor["move_to_y"]) - int(actor["move_from_y"])))
			assert_eq(shown["region"].position.x, 0.0, "Lu's repeated idle atlas columns are not relabelled as walk animation")
			assert_almost_eq(shown["rect"].position + Vector2(shown["feet_pivot"]), Vector2(shown["foot"]), Vector2.ONE * 0.0001)
			assert_eq(canvas.call("depth_actor_hit_rect", actor), shown["rect"])
			assert_eq(canvas.call("actor_art_facts", "lu_qing"), shown)
			assert_eq(Hash.of(_session.state), before)
			break
		_session.call("_advance_tick")
	assert_true(found, "an actual ordinary recorded Lu order must produce an accepted physical edge")


func test_terminal_drain_requires_all_five_grounded_actors_and_no_unfinished_commitment() -> void:
	# Detached view-gate fixture only: it does not claim a replayed win/settlement.
	var battle: Dictionary = _prepared.get("state", {}).duplicate(true)
	assert_false(battle.is_empty())
	if battle.is_empty(): return
	battle["terminal_result"] = "player_win"
	assert_true(Session.terminal_drained(battle))
	for kind: String in ["lu_walk", "lu_air", "missing_lu", "pending", "projectile", "reservation", "bad_ground"]:
		var busy := battle.duplicate(true)
		match kind:
			"lu_walk": busy["actors"]["lu_qing"]["is_moving"] = true
			"lu_air": busy["actors"]["lu_qing"]["lightness_phase"] = "air"
			"missing_lu": busy["actors"].erase("lu_qing")
			"pending": busy["pending_terminal_result"] = "player_win"
			"projectile": busy["projectiles"] = ["undrained_view_fixture"]
			"reservation": busy["move_reservations"] = ["9,8=lu_qing"]
			"bad_ground": busy["actors"]["player"]["cell_x"] = 0
		assert_false(Session.terminal_drained(busy), kind)
	assert_false(Session.terminal_drained({}))


func test_failed_pending_menu_checkpoint_holds_attempt_until_real_replay_save_succeeds() -> void:
	await _mount()
	var active_id: String = _host_world[World.ACTIVE_BATTLE_KEY]["battle_id"]
	var before := Hash.of(_host_world)
	_checkpoint_ok = false
	_session.call("_request_exit")
	assert_eq(_menu_requests, 0)
	assert_true(_session.get("_checkpoint_failed"))
	assert_true(_session.paused)
	assert_eq(Hash.of(_host_world), before)
	_checkpoint_ok = true
	_session.call("_request_exit")
	assert_eq(_menu_requests, 1)
	assert_false(_session.get("_checkpoint_failed"))
	assert_eq(_host_world[World.ACTIVE_BATTLE_KEY]["battle_id"], active_id)
	assert_true(_host_world[World.SETTLEMENT_RECEIPTS_KEY].is_empty(), "pending save is not loot, settlement or assignment completion")
