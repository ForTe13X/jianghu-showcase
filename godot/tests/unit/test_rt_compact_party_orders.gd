extends GutTest
## Detached C02 presentation/input regression, not WORLD recruitment or real controller evidence.

const GROUP_SCENE := preload("res://game/battle/group_trial_c02.tscn")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const BattleReducer = preload("res://labs/combat_rt_lab/runtime/rt_battle_reducer.gd")
const WORLD_SCENES := [
	preload("res://game/battle/escort_ledger_world_session.tscn"),
	preload("res://game/battle/d01_world_encounter_session.tscn"),
	preload("res://game/battle/local_civilian_session.tscn"),
]


func test_default_sheet_pauses_real_scene_clock_without_state_rng_or_record_changes() -> void:
	for resolution: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		var mounted: Dictionary = await _mount(resolution)
		var viewport: SubViewport = mounted["viewport"]
		var session: RtBattleSession = mounted["session"]
		assert_true(session.compact_paused_party_orders, "the actual launcher scene opts in by default")
		var before := _canonical_facts(session)
		assert_true(session.open_compact_party_orders())
		var sheet: Control = session.compact_party_order_sheet
		assert_not_null(sheet)
		if sheet == null:
			await _dispose(viewport)
			return
		assert_true(session.paused)
		assert_true(sheet.is_visible_in_tree())
		assert_false(session.party_orders.is_visible_in_tree(), "the old live form is replaced only in this opt-in")
		assert_false(bool(sheet.call("view_facts")["dirty"]), "opening alone proposes no default Follow command")
		# This deliberately enables the actual scene physics callback while paused.
		# Holding a manually frozen scene would not demonstrate its pause guard.
		session.set_physics_process(true)
		for frame in range(4):
			await get_tree().physics_frame
			await get_tree().process_frame
			_assert_canonical_same(session, before, "paused frame %d" % frame)
		session.set_physics_process(false)
		for key: String in ["OrderPicker", "TargetPicker", "ContinueButton", "CancelButton"]:
			var control: Control = sheet.call("control_for", key)
			assert_not_null(control)
			if control != null:
				assert_true(_inside_viewport(viewport, control), "%s fits %s" % [key, resolution])
		await _dispose(viewport)


func test_cancel_clears_local_selection_and_resume_does_not_issue_it() -> void:
	var mounted: Dictionary = await _mount(Vector2i(640, 360))
	var viewport: SubViewport = mounted["viewport"]
	var session: RtBattleSession = mounted["session"]
	var before := _canonical_facts(session)
	assert_true(session.open_compact_party_orders())
	var sheet: Control = session.compact_party_order_sheet
	sheet.call("select_order", "hold_cell")
	sheet.call("select_cell", Vector2i(0, 5))
	assert_true(bool(sheet.call("stage_proposal")))
	assert_true(bool(session.compact_party_order_facts()["staged"]))
	# The caller may edit a returned DTO, but cannot edit the stored proposal.
	var detached: Dictionary = session.compact_party_order_facts()
	detached["proposal"]["payload"]["cell"][0] = 7
	assert_eq(session.compact_party_order_facts()["proposal"]["payload"]["cell"], [0, 5])
	_assert_canonical_same(session, before, "selection and staging are local")
	# Opening and selection queue container sorting before either footer button.
	await get_tree().process_frame
	await get_tree().process_frame
	var cancel: Control = sheet.call("control_for", "CancelButton")
	_click_control(viewport, cancel)
	await get_tree().process_frame
	assert_true(session.paused, "Cancel does not resume combat behind the sheet")
	assert_false(sheet.visible)
	assert_false(bool(session.compact_party_order_facts()["staged"]))
	_assert_canonical_same(session, before, "cancel leaves no command or tick")
	_click_control(viewport, session.pause_button)
	await get_tree().process_frame
	assert_false(session.paused)
	_assert_canonical_same(session, before, "resume after cancel has no queued order")
	await _dispose(viewport)


func test_confirm_uses_exactly_one_ordinary_recorded_advancing_step() -> void:
	var mounted: Dictionary = await _mount(Vector2i(640, 360))
	var viewport: SubViewport = mounted["viewport"]
	var session: RtBattleSession = mounted["session"]
	var before := _canonical_facts(session)
	assert_true(session.open_compact_party_orders())
	var sheet: Control = session.compact_party_order_sheet
	sheet.call("select_order", "hold_cell")
	sheet.call("select_cell", Vector2i(0, 5))
	assert_true(bool(sheet.call("stage_proposal")))
	_assert_canonical_same(session, before, "staging is not command delivery")
	# Visibility/text changes queue VBox/HBox sorting; click the laid-out button.
	await get_tree().process_frame
	await get_tree().process_frame
	var resume: Control = sheet.call("control_for", "ContinueButton")
	var cancel: Control = sheet.call("control_for", "CancelButton")
	assert_false(resume.get_global_rect().intersects(cancel.get_global_rect()),
		"settled Continue and Cancel rectangles must be distinct mouse targets")
	_click_control(viewport, resume)
	await get_tree().process_frame
	assert_false(session.paused)
	assert_false(sheet.visible)
	assert_eq(int(session.state["combat_tick"]), int(before["tick"]) + 1,
		"the unchanged ordinary Step also performs that tick's normal policy and combat work")
	assert_eq(session.replay_transcript["steps"].size(), int(before["steps"]) + 1)
	var recorded: Dictionary = session.replay_transcript["steps"].back()
	var commands: Array = recorded["commands"]
	assert_eq(commands.size(), 1)
	if commands.size() == 1:
		assert_eq(commands[0]["kind"], "set_order")
		assert_eq(commands[0]["actor_id"], "companion")
		assert_eq(commands[0]["payload"], {"order": "hold_cell", "cell": [0, 5]})
	assert_eq(session.state["actors"]["companion"]["party_order_kind"], "hold_cell")
	assert_eq(int(session.state["actors"]["companion"]["party_order_cell_x"]), 0)
	assert_eq(int(session.state["actors"]["companion"]["party_order_cell_y"]), 5)
	assert_eq(session.replay_transcript["final_state_hash"], StateHash.of(session.state))
	assert_false(bool(session.compact_party_order_facts()["staged"]))
	assert_true(String(session.compact_party_order_facts()["feedback"]).contains("已下达"),
		"accepted reducer evidence becomes issued feedback, not a pending selection")
	var accepted := _canonical_facts(session)
	for frame in range(3):
		await get_tree().process_frame
		_assert_canonical_same(session, accepted, "closed sheet cannot repeat its order")
	await _dispose(viewport)


func test_default_target_and_mouse_cell_picks_remain_local_with_occupied_feedback() -> void:
	var mounted: Dictionary = await _mount(Vector2i(640, 360))
	var viewport: SubViewport = mounted["viewport"]
	var session: RtBattleSession = mounted["session"]
	var before := _canonical_facts(session)
	_click_control(viewport, session.get_node("%CompactOrders") as Control)
	await get_tree().process_frame
	assert_true(session.paused)
	var sheet: Control = session.compact_party_order_sheet
	sheet.call("select_order", "focus_target")
	var targets: OptionButton = sheet.call("control_for", "TargetPicker")
	var target_index := _item_index(targets, "netter")
	assert_gte(target_index, 0, "the actual living enemy is an eligible Focus target")
	if target_index >= 0:
		targets.select(target_index)
		targets.item_selected.emit(target_index)
		assert_eq(sheet.call("view_facts")["target_id"], "netter")
		assert_eq(session.board_view.canvas.order_actor_preview_id, "netter")
	_assert_canonical_same(session, before, "target selection is not an issued order")
	sheet.call("select_order", "hold_cell")
	var canvas: RtBoardCanvas = session.board_view.canvas
	assert_true(canvas.order_cell_selection_enabled)
	_click_cell(viewport, canvas, Vector2i(0, 5))
	await get_tree().process_frame
	assert_eq(sheet.call("view_facts")["cell"], [0, 5])
	assert_eq(canvas.order_cell_preview, Vector2i(0, 5))
	assert_true(bool(sheet.call("stage_proposal")))
	_click_cell(viewport, canvas, Vector2i(1, 3))
	await get_tree().process_frame
	assert_eq(RtGridRules.occupant_at(session.state["occupancy"], [1, 3]), "hero")
	assert_false(bool(sheet.call("stage_proposal")), "an actual other actor's cell cannot become a valid order")
	assert_false(String(sheet.call("view_facts")["feedback"]).is_empty())
	_assert_canonical_same(session, before, "invalid picking cannot spend time or mutate the battle")
	await _dispose(viewport)


func test_resume_revalidates_stale_down_target_and_real_new_reservation_before_any_command() -> void:
	for invalidation: String in ["stale", "companion_downed", "target_downed", "reserved"]:
		var mounted: Dictionary = await _mount(Vector2i(640, 360))
		var viewport: SubViewport = mounted["viewport"]
		var session: RtBattleSession = mounted["session"]
		assert_true(session.open_compact_party_orders())
		var sheet: Control = session.compact_party_order_sheet
		if invalidation == "target_downed":
			sheet.call("select_order", "focus_target")
			sheet.call("select_target", "blade")
		else:
			sheet.call("select_order", "hold_cell")
			sheet.call("select_cell", Vector2i(0, 3))
		assert_true(bool(sheet.call("stage_proposal")))
		var pending_feedback := String(session.compact_party_order_facts()["feedback"])
		# Deliberate detached-host invalidation fixtures. Adopt only owning kernel
		# results; never forge actor HP/cells/flags. These are not claims that a
		# paused production clock normally advances, or that a native battle ran.
		var result: Dictionary
		if invalidation in ["companion_downed", "target_downed"]:
			result = BattleReducer.down_actor(session.state,
				"companion" if invalidation == "companion_downed" else "blade", int(session.state["combat_tick"]))
			assert_typeof(result.get("state"), TYPE_DICTIONARY)
		else:
			var commands: Array = []
			if invalidation == "reserved":
				commands.append(_command(session.state, "hero", "move", {"cell": [0, 3]}))
			result = Step.step(session.state, commands)
			assert_true(bool(result.get("ok", false)))
		if not result.get("state") is Dictionary:
			await _dispose(viewport)
			return
		session.state = result["state"]
		if invalidation == "reserved":
			assert_eq(RtGridRules.reservation_at(session.state["move_reservations"], [0, 3]), "hero",
				"the rejection case comes from an actual accepted ordinary movement")
		var current := _canonical_facts(session)
		_click_control(viewport, session.pause_button)
		await get_tree().process_frame
		assert_true(session.paused, "%s refuses resume with the invalid order" % invalidation)
		assert_false(bool(session.compact_party_order_facts()["staged"]))
		assert_false(String(session.compact_party_order_facts()["feedback"]).is_empty())
		assert_ne(String(session.compact_party_order_facts()["feedback"]), pending_feedback,
			"a refused order must replace the pending selection with feedback")
		_assert_canonical_same(session, current, "%s rejects before ordinary recorder submission" % invalidation)
		await _dispose(viewport)


func test_help_owns_input_and_draw_priority_without_cancelling_the_staged_order() -> void:
	var mounted: Dictionary = await _mount(Vector2i(640, 360))
	var viewport: SubViewport = mounted["viewport"]
	var session: RtBattleSession = mounted["session"]
	var before := _canonical_facts(session)
	assert_true(session.open_compact_party_orders())
	var sheet: Control = session.compact_party_order_sheet
	sheet.call("select_order", "hold_cell")
	sheet.call("select_cell", Vector2i(0, 5))
	assert_true(bool(sheet.call("stage_proposal")))
	var staged: Dictionary = session.compact_party_order_facts()["proposal"].duplicate(true)
	# Wait for the actual target/cell-row switch before reading its mouse rect.
	await get_tree().process_frame
	await get_tree().process_frame
	# Enter the actual direction-key selection mode before Help; this catches
	# a sheet input handler accidentally running through the higher modal.
	var picker: Control = sheet.call("control_for", "CellPicker")
	_click_control(viewport, picker)
	await get_tree().process_frame
	assert_true(bool(sheet.call("view_facts")["cell_picking"]))
	var cell_before: Array = sheet.call("view_facts")["cell"].duplicate()
	_click_control(viewport, session.compact_help)
	await get_tree().process_frame
	assert_true(session.help_overlay.is_visible_in_tree(), "the real Help control opens its existing modal")
	assert_true(session.paused)
	assert_false(sheet.is_visible_in_tree(), "the suspended sheet cannot cover the Help modal")
	assert_false(session.board_view.canvas.order_cell_selection_enabled,
		"Help also owns the board's selection surface")
	assert_eq(session.compact_party_order_facts()["proposal"], staged)
	await _joy_tap(viewport, JOY_BUTTON_DPAD_RIGHT)
	assert_eq(sheet.call("view_facts")["cell"], cell_before,
		"directions addressed to Help cannot move the hidden sheet cursor")
	assert_eq(session.compact_party_order_facts()["proposal"], staged)
	_assert_canonical_same(session, before, "Help drawing and input do not advance or issue an order")
	await _joy_tap(viewport, JOY_BUTTON_B)
	assert_false(session.help_overlay.visible, "B closes Help before any underlying Cancel handler")
	assert_true(session.paused, "the original manual pause still owns combat")
	assert_true(sheet.is_visible_in_tree())
	assert_eq(sheet.call("view_facts")["cell"], cell_before)
	assert_eq(session.compact_party_order_facts()["proposal"], staged,
		"closing Help preserves the exact locally staged command")
	var restored_focus: Control = viewport.gui_get_focus_owner()
	assert_not_null(restored_focus)
	if restored_focus != null:
		assert_true(sheet.is_ancestor_of(restored_focus), "focus returns to a real sheet control")
	_assert_canonical_same(session, before, "Help close does not submit or cancel the proposal")
	var resume: Control = sheet.call("control_for", "ContinueButton")
	_click_control(viewport, resume)
	await get_tree().process_frame
	assert_false(session.paused)
	assert_eq(int(session.state["combat_tick"]), int(before["tick"]) + 1)
	assert_eq(session.replay_transcript["steps"].size(), int(before["steps"]) + 1)
	var commands: Array = session.replay_transcript["steps"].back()["commands"]
	assert_eq(commands.size(), 1)
	if commands.size() == 1:
		assert_eq(commands[0]["kind"], "set_order")
		assert_eq(commands[0]["payload"], staged["payload"])
	await _dispose(viewport)


func test_synthetic_gamepad_cell_focus_and_resume_share_the_same_local_then_recorded_path() -> void:
	var mounted: Dictionary = await _mount(Vector2i(640, 360))
	var viewport: SubViewport = mounted["viewport"]
	var session: RtBattleSession = mounted["session"]
	var before := _canonical_facts(session)
	await _joy_tap(viewport, JOY_BUTTON_START)
	assert_true(session.paused, "synthetic Start opens the scoped sheet")
	var sheet: Control = session.compact_party_order_sheet
	assert_true(sheet.visible)
	await _joy_tap(viewport, JOY_BUTTON_START)
	assert_false(session.paused)
	_assert_canonical_same(session, before, "Start without a selection must not issue a default Follow")
	await _joy_tap(viewport, JOY_BUTTON_START)
	assert_true(session.paused)
	sheet.call("select_order", "hold_cell")
	var picker: Control = sheet.call("control_for", "CellPicker")
	picker.grab_focus()
	await get_tree().process_frame
	assert_eq(viewport.gui_get_focus_owner(), picker)
	await _joy_tap(viewport, JOY_BUTTON_A)
	assert_true(bool(sheet.call("view_facts")["cell_picking"]))
	await _joy_tap(viewport, JOY_BUTTON_DPAD_LEFT)
	assert_eq(sheet.call("view_facts")["cell"], [0, 5])
	_assert_canonical_same(session, before, "synthetic D-pad moves only the proposal cursor")
	await _joy_tap(viewport, JOY_BUTTON_A)
	assert_false(bool(sheet.call("view_facts")["cell_picking"]))
	assert_eq(viewport.gui_get_focus_owner(), picker)
	await _joy_tap(viewport, JOY_BUTTON_START)
	assert_false(session.paused)
	assert_eq(int(session.state["combat_tick"]), int(before["tick"]) + 1)
	assert_eq(session.replay_transcript["steps"].size(), int(before["steps"]) + 1)
	assert_eq(session.replay_transcript["steps"].back()["commands"][0]["kind"], "set_order")
	await _dispose(viewport)


func test_optout_keeps_live_orders_and_existing_world_scenes_do_not_opt_in() -> void:
	var mounted: Dictionary = await _mount(Vector2i(640, 360), false)
	var viewport: SubViewport = mounted["viewport"]
	var session: RtBattleSession = mounted["session"]
	assert_false(session.compact_paused_party_orders)
	assert_false(session.open_compact_party_orders())
	var before := _canonical_facts(session)
	_click_control(viewport, session.get_node("%CompactOrders") as Control)
	await get_tree().process_frame
	assert_false(session.paused)
	assert_true(session.party_orders.is_visible_in_tree(), "the explicit legacy live form remains available")
	_assert_canonical_same(session, before, "legacy panel opening is still local")
	session.call("_advance_tick")
	assert_eq(int(session.state["combat_tick"]), int(before["tick"]) + 1,
		"the legacy form retains its live clock instead of silently becoming paused")
	await _dispose(viewport)
	for scene: PackedScene in WORLD_SCENES:
		var world_session: RtBattleSession = scene.instantiate() as RtBattleSession
		assert_not_null(world_session)
		if world_session != null:
			assert_false(world_session.compact_paused_party_orders,
				"this detached C02 opt-in must not enable a new WORLD order route")
			assert_false(world_session.open_compact_party_orders())
			assert_true(world_session.state.is_empty(), "reading an unmounted host-only scene does not initialize a battle")
			world_session.free()


func test_compact_training_sprites_preserve_source_aspect_feet_and_live_readout() -> void:
	for resolution: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		var mounted: Dictionary = await _mount(resolution)
		var viewport: SubViewport = mounted["viewport"]
		var session: RtBattleSession = mounted["session"]
		var canvas: RtBoardCanvas = session.board_view.canvas
		var before := _canonical_facts(session)
		var layout: Dictionary = canvas.group_layout_facts()
		assert_false(layout.is_empty(), "the actual C02 default exposes its drawn compact grid")
		if layout.is_empty():
			await _dispose(viewport)
			return
		var local_bounds := Rect2(Vector2.ZERO, canvas.size)
		var board_rect: Rect2 = layout["board_rect"]
		assert_true(local_bounds.encloses(board_rect))
		var readout: Dictionary = canvas.group_readout_facts()
		var readout_rect: Rect2 = readout["rect"]
		assert_true(bool(readout["visible"]))
		assert_true(local_bounds.encloses(readout_rect), "the live summary fits its actual canvas")
		assert_false(readout_rect.intersects(board_rect), "the summary does not replace playable cells or EXIT")
		assert_false(String(readout["target"]).is_empty())
		assert_false(String(readout["next"]).is_empty())
		assert_false(String(readout["order"]).is_empty())
		_assert_readout_columns_fit(canvas)
		assert_eq(session.state["actors"].size(), 5, "this is the actual detached two-versus-three roster")
		for id: String in session.state["actors"]:
			var art: Dictionary = canvas.group_actor_art_facts(id)
			assert_false(art.is_empty(), "every actual training role has a source-bound drawing")
			if art.is_empty(): continue
			assert_eq(art["actor_id"], id)
			var texture := load(String(art["source_path"])) as Texture2D
			assert_not_null(texture)
			if texture == null: continue
			var region: Rect2 = art["region"]
			var rect: Rect2 = art["rect"]
			assert_gt(region.size.x, 0.0)
			assert_gt(region.size.y, 0.0)
			assert_true(Rect2(Vector2.ZERO, texture.get_size()).encloses(region), "the source region exists in the retained atlas")
			assert_almost_eq(rect.size.x / region.size.x, rect.size.y / region.size.y, 0.0001,
				"character pixels must have a single scale, without wide or narrow compression")
			assert_almost_eq(rect.size.x / region.size.x, float(art["uniform_scale"]), 0.0001)
			var feet: Vector2 = art["feet"]
			var pivot: Vector2 = art["feet_pivot"]
			assert_true((rect.position + pivot * float(art["uniform_scale"])).is_equal_approx(feet),
				"the native source pivot is the drawn foot, at both viewport sizes")
			var actor: Dictionary = session.state["actors"][id]
			assert_true(feet.is_equal_approx(canvas.order_cell_center_local(Vector2i(int(actor["cell_x"]), int(actor["cell_y"])))),
				"the art stands at the actual canonical cell rather than a view-only relocation")
			assert_false(rect.intersects(readout_rect), "a live role is not covered by the summary band")
			if id == "hero":
				assert_eq(pivot, Vector2(24, 45), "the retained hero atlas has this native source foot pivot")
				assert_false(bool(art["fallback"]), "the idle hero uses the existing directional atlas")
				assert_eq(art["source_facing"], art["facing"])
			else:
				assert_eq(pivot, Vector2(16, 45), "the retained NPC crop keeps its own native foot pivot")
				assert_true(bool(art["fallback"]), "training NPC standing art is not a new directional animation")
				assert_false(String(art["fallback_label"]).is_empty())
		# An accepted north move is projected without adopting it into this mounted
		# session. It separates locomotion direction from the old combat facing.
		var moved: Dictionary = Step.step(session.state, [_command(session.state, "hero", "move", {"cell": [1, 2]})])
		assert_true(bool(moved.get("ok", false)))
		if bool(moved.get("ok", false)):
			var projected: Dictionary = moved["state"]
			assert_true(bool(projected["actors"]["hero"]["is_moving"]))
			var projection_hash := StateHash.of(projected)
			session.board_view.present_battle(projected, String(session.get("_target_id")), {}, [], session.actor_display_names, "hero")
			var moving_art: Dictionary = canvas.group_actor_art_facts("hero")
			assert_eq(moving_art["facing"], Vector2i.UP)
			assert_eq(moving_art["source_facing"], Vector2i.UP)
			assert_gt(int(moving_art["frame_index"]), 0, "an accepted displacement selects a real walking pose")
			assert_eq(StateHash.of(projected), projection_hash, "drawing queries cannot edit the detached Step result")
		# The summary must also fit after an actual accepted companion order,
		# not only its short opening/default text. This is a detached Step result.
		var ordered: Dictionary = Step.step(session.state, [_command(session.state, "companion", "set_order",
			{"order": "focus_target", "target_id": "netter"})])
		assert_true(bool(ordered.get("ok", false)))
		if bool(ordered.get("ok", false)):
			var ordered_state: Dictionary = ordered["state"]
			assert_eq(ordered_state["actors"]["companion"]["party_order_kind"], "focus_target")
			assert_eq(ordered_state["actors"]["companion"]["party_order_target_id"], "netter")
			var ordered_hash := StateHash.of(ordered_state)
			session.board_view.present_battle(ordered_state, "netter", {}, [], session.actor_display_names, "hero")
			assert_true(String(canvas.group_readout_facts()["order"]).contains("集火"))
			_assert_readout_columns_fit(canvas)
			assert_eq(StateHash.of(ordered_state), ordered_hash)
		_assert_canonical_same(session, before, "art, summary and actual movement projection are read-only")
		# Resize the mounted view itself, not just a second factory fixture.
		viewport.size = Vector2i(1280, 720) if resolution.x == 640 else Vector2i(640, 360)
		await get_tree().process_frame
		await get_tree().process_frame
		session.call("_refresh")
		canvas.group_actor_art_facts("hero")
		canvas.group_layout_facts()
		canvas.group_readout_facts()
		_assert_canonical_same(session, before, "resize and re-presentation preserve simulation, RNG and recorder")
		await _dispose(viewport)


func test_paused_sheet_fits_its_content_and_leaves_actual_board_exit_and_people_clear() -> void:
	for resolution: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		var mounted: Dictionary = await _mount(resolution)
		var viewport: SubViewport = mounted["viewport"]
		var session: RtBattleSession = mounted["session"]
		var before := _canonical_facts(session)
		assert_true(session.open_compact_party_orders())
		var sheet: Control = session.compact_party_order_sheet
		var canvas: RtBoardCanvas = session.board_view.canvas
		sheet.call("select_order", "focus_target")
		await get_tree().process_frame
		await get_tree().process_frame
		var initial: Dictionary = sheet.call("view_facts")
		var initial_panel: Rect2 = initial["panel_rect"]
		_assert_sheet_geometry(viewport, session)
		assert_false(bool(canvas.group_readout_facts()["visible"]), "a paused order sheet owns the summary space")
		# An actual invalid cell produces the owning feedback, then a shorter order
		# must shrink back to its settled content instead of retaining a blank rail.
		sheet.call("select_order", "hold_cell")
		sheet.call("select_cell", Vector2i(1, 3))
		assert_false(bool(sheet.call("stage_proposal")))
		await get_tree().process_frame
		await get_tree().process_frame
		_assert_sheet_geometry(viewport, session)
		sheet.call("select_order", "focus_target")
		await get_tree().process_frame
		await get_tree().process_frame
		var restored: Dictionary = sheet.call("view_facts")
		assert_almost_eq((restored["panel_rect"] as Rect2).size.y, initial_panel.size.y, 1.0,
			"returning to the same actual content releases the previous layout height")
		_assert_sheet_geometry(viewport, session)
		_click_control(viewport, session.compact_help)
		await get_tree().process_frame
		assert_true(session.help_overlay.visible)
		assert_false(bool(canvas.group_readout_facts()["visible"]), "Help must not reveal the live band behind its modal")
		await _joy_tap(viewport, JOY_BUTTON_B)
		assert_true(sheet.is_visible_in_tree())
		_assert_canonical_same(session, before, "all content fitting and modal layout remain local")
		await _dispose(viewport)


func test_sprite_quad_pointer_selects_canonical_targets_without_picking_downed_roles() -> void:
	for resolution: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		var mounted: Dictionary = await _mount(resolution)
		var viewport: SubViewport = mounted["viewport"]
		var session: RtBattleSession = mounted["session"]
		var canvas: RtBoardCanvas = session.board_view.canvas
		var before := _canonical_facts(session)
		assert_true(canvas.combat_target_selection_enabled)
		var target := "netter" if String(session.get("_target_id")) != "netter" else "archer"
		var art: Dictionary = canvas.group_actor_art_facts(target)
		var point: Vector2 = art["pick_center"]
		assert_true((art["rect"] as Rect2).has_point(point))
		assert_eq(canvas.combat_target_actor_at_local_point(point), target,
			"the drawn sprite torso and canonical target ID agree")
		_click_point(viewport, canvas.get_global_transform() * point)
		await get_tree().process_frame
		assert_eq(String(session.get("_target_id")), target)
		assert_eq(canvas.selected_target_id, target)
		assert_true(String(canvas.group_readout_facts()["target"]).contains(String(session.actor_display_names[target])),
			"the compact target summary follows the same actual selected identity")
		_assert_readout_columns_fit(canvas)
		var ally_art: Dictionary = canvas.group_actor_art_facts("companion")
		_click_point(viewport, canvas.get_global_transform() * (ally_art["pick_center"] as Vector2))
		await get_tree().process_frame
		assert_eq(String(session.get("_target_id")), target, "the visible ally cannot become an enemy aim")
		# A detached owning-reducer result, not forged HP/flags, supplies the downed
		# presentation fixture. The live scene and its recorder remain untouched.
		var downed: Dictionary = BattleReducer.down_actor(session.state, "blade", int(session.state["combat_tick"]))
		assert_typeof(downed.get("state"), TYPE_DICTIONARY)
		if downed.get("state") is Dictionary:
			var projected: Dictionary = downed["state"]
			var projection_hash := StateHash.of(projected)
			session.board_view.present_battle(projected, target, {}, [], session.actor_display_names, "hero")
			var down_art: Dictionary = canvas.group_actor_art_facts("blade")
			var down_point: Vector2 = down_art["pick_center"]
			assert_eq(canvas.combat_target_actor_at_local_point(down_point), "",
				"a visible downed role intercepts the quad without selecting a hidden cell target")
			_click_point(viewport, canvas.get_global_transform() * down_point)
			await get_tree().process_frame
			assert_eq(String(session.get("_target_id")), target)
			assert_eq(StateHash.of(projected), projection_hash)
		_assert_canonical_same(session, before, "pointer targeting, readout and detached downed projection issue no command")
		await _dispose(viewport)


func _assert_readout_columns_fit(canvas: RtBoardCanvas) -> void:
	var facts: Dictionary = canvas.group_readout_facts()
	var band: Rect2 = facts["rect"]
	var columns: Array = facts["columns"]
	assert_eq(columns.size(), 3, "target, next card and issued order remain three distinct facts")
	for column: Dictionary in columns:
		var rect: Rect2 = column["rect"]
		var text := String(column["text"])
		assert_true(band.grow(0.5).encloses(rect))
		assert_false(text.is_empty())
		assert_true(bool(column["text_fits"]), "the actual compact summary must not silently clip: " + text)
		assert_lte(ThemeDB.fallback_font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1,
			int(facts["font_size"])).x, rect.size.x, "the drawn font independently fits its provided column")


func _assert_sheet_geometry(viewport: SubViewport, session: RtBattleSession) -> void:
	var sheet: Control = session.compact_party_order_sheet
	var facts: Dictionary = sheet.call("view_facts")
	var panel: Rect2 = facts["panel_rect"]
	var content: Rect2 = facts["content_rect"]
	assert_true(Rect2(Vector2.ZERO, Vector2(viewport.size)).grow(0.5).encloses(panel))
	assert_true(panel.grow(0.5).encloses(content))
	assert_lt(panel.size.x, float(viewport.size.x) * 0.5, "the order sheet is a side selection, not another full board")
	for key: String in ["OrderPicker", "TargetPicker", "CellPicker", "ContinueButton", "CancelButton", "CompanionPicker"]:
		var control: Control = sheet.call("control_for", key)
		if control != null and control.is_visible_in_tree():
			assert_true(content.grow(0.5).encloses(control.get_global_rect()), "%s fits settled content" % key)
	var confirm: Control = sheet.call("control_for", "ContinueButton")
	var cancel: Control = sheet.call("control_for", "CancelButton")
	var footer_height := maxf(confirm.get_global_rect().size.y, cancel.get_global_rect().size.y)
	var footer_bottom := maxf(confirm.get_global_rect().end.y, cancel.get_global_rect().end.y)
	assert_lte(panel.end.y - footer_bottom, footer_height,
		"the sheet ends within one footer line, without a tall empty lower rail")
	assert_false(confirm.get_global_rect().intersects(cancel.get_global_rect()))
	var canvas: RtBoardCanvas = session.board_view.canvas
	var layout: Dictionary = canvas.group_layout_facts()
	var transform := canvas.get_global_transform()
	assert_false(panel.intersects(transform * (layout["board_rect"] as Rect2)), "the real playable grid remains outside the sheet")
	for id: String in session.state["actors"]:
		var art: Dictionary = canvas.group_actor_art_facts(id)
		assert_false(panel.intersects(transform * (art["rect"] as Rect2)), "%s remains visible beside the sheet" % id)
	var terrain: Array = session.state["board"]["terrain"]
	var exits := 0
	for y: int in terrain.size():
		for x: int in String(terrain[y]).length():
			if String(terrain[y]).substr(x, 1) != "E": continue
			exits += 1
			var exit_point := transform * canvas.order_cell_center_local(Vector2i(x, y))
			assert_false(panel.has_point(exit_point), "the actual source EXIT stays available to point at")
	assert_gt(exits, 0, "this check uses the real source exit, not a decorative label")


func _mount(resolution: Vector2i, opt_in: bool = true) -> Dictionary:
	var viewport := SubViewport.new()
	viewport.size = resolution
	viewport.disable_3d = true
	add_child(viewport)
	var session: RtBattleSession = GROUP_SCENE.instantiate() as RtBattleSession
	# Leave the true scene default untouched in every new-default test.
	if not opt_in: session.compact_paused_party_orders = false
	viewport.add_child(session)
	session.set_process(false)
	session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	assert_false(session.state.is_empty())
	assert_eq(String(session.state.get("phase", "")), "action")
	return {"viewport": viewport, "session": session}


func _canonical_facts(session: RtBattleSession) -> Dictionary:
	var actor_rng: Dictionary = {}
	for id: String in session.state.get("actors", {}):
		var fields: Dictionary = {}
		for key: String in session.state["actors"][id]:
			if key.contains("rng"):
				fields[key] = session.state["actors"][id][key]
		actor_rng[id] = fields
	return {"state_hash": StateHash.of(session.state), "tick": int(session.state["combat_tick"]),
		"rng_hash": StateHash.of({"world": session.state.get("rng_states", {}), "actors": actor_rng}),
		"record_hash": StateHash.of(session.replay_transcript), "steps": session.replay_transcript["steps"].size()}


func _assert_canonical_same(session: RtBattleSession, before: Dictionary, why: String) -> void:
	assert_eq(StateHash.of(session.state), before["state_hash"], why + ": full state")
	assert_eq(int(session.state["combat_tick"]), int(before["tick"]), why + ": tick")
	assert_eq(_canonical_facts(session)["rng_hash"], before["rng_hash"], why + ": RNG")
	assert_eq(StateHash.of(session.replay_transcript), before["record_hash"], why + ": recorder")


func _command(state: Dictionary, actor: String, kind: String, payload: Dictionary) -> Dictionary:
	return {"schema_version": 1, "battle_id": state["battle_id"], "delivery_tick": int(state["combat_tick"]),
		"seq": int(state["actors"][actor]["last_command_seq"]) + 1, "request_id": "paused_order_fixture",
		"actor_id": actor, "source": "manual", "kind": kind, "payload": payload}


func _item_index(option: OptionButton, metadata: String) -> int:
	for index in option.item_count:
		if String(option.get_item_metadata(index)) == metadata: return index
	return -1


func _click_cell(viewport: SubViewport, canvas: RtBoardCanvas, cell: Vector2i) -> void:
	_click_point(viewport, canvas.get_global_transform() * canvas.order_cell_center_local(cell))


func _click_control(viewport: SubViewport, control: Control) -> void:
	assert_not_null(control)
	if control != null: _click_point(viewport, control.get_global_rect().get_center())


func _click_point(viewport: SubViewport, point: Vector2) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventMouseButton.new()
		event.button_index = MOUSE_BUTTON_LEFT
		event.pressed = pressed
		event.position = point
		event.global_position = point
		viewport.push_input(event, true)


func _joy_tap(viewport: SubViewport, button: int) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventJoypadButton.new()
		event.device = 0
		event.button_index = button as JoyButton
		event.pressed = pressed
		viewport.push_input(event, true)
		await get_tree().process_frame


func _inside_viewport(viewport: SubViewport, control: Control) -> bool:
	var rect := control.get_global_rect()
	return control.is_visible_in_tree() and rect.position.x >= -0.5 and rect.position.y >= -0.5 \
		and rect.end.x <= viewport.size.x + 0.5 and rect.end.y <= viewport.size.y + 0.5


func _dispose(viewport: SubViewport) -> void:
	viewport.queue_free()
	await get_tree().process_frame
	await get_tree().process_frame
