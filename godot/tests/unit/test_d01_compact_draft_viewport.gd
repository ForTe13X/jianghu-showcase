extends GutTest
## Component regression over admitted source content and real scene composition.
## GUI signals/direct pause calls are synthetic: no native input, physical
## controller feel, pixel acceptance, world settlement or acquisition claim.

const UI = preload("res://assets/themes/jianghu_ui.gd")
const SMALL_SCENE = preload("res://game/battle/d01_world_encounter_session.tscn")
const LARGE_SCENE = preload("res://game/battle/d01_large_world_encounter_session.tscn")
const AdmissionV1 = preload("res://game/battle/d01_world_encounter_source_admission.gd")
const AdmissionV2 = preload("res://game/battle/d01_world_encounter_source_admission_v2.gd")
const AdmissionV3 = preload("res://game/battle/d01_world_encounter_source_admission_v3.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const RichCatalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const Hash = preload("res://core/state_hash.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const DIMENSIONS := [Vector2i(640, 360), Vector2i(1280, 720)]

var _viewport: SubViewport
var _session: RtBattleSession
var _source_world: Dictionary = {}
var _source_hash := ""


func after_each() -> void:
	await _unmount()


func _unmount() -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
		await get_tree().process_frame
	_viewport = null
	_session = null


func _settle_layout() -> void:
	await get_tree().process_frame
	await get_tree().process_frame


func _mount(version: int, dimensions: Vector2i) -> bool:
	await _unmount()
	_source_world = World.new_game(27)
	if version == 3:
		# Adopt the actual inherited inventory/build pair. No fixture grant,
		# unowned support card or template player replaces the world character.
		var adoption: Dictionary = World.plan_upgrade_rich_build(_source_world, RichCatalog.load())
		assert_true(adoption.get("ok", false), str(adoption.get("diagnostic", "")))
		if not adoption.get("ok", false): return false
		_source_world = adoption["candidate_state"]
	_source_world["player_tile"] = "tile.qinghe.mass_grave"
	assert_true(World.is_valid(_source_world))
	_source_hash = Hash.of(_source_world)
	var admission: Script = AdmissionV1 if version == 1 else AdmissionV2 if version == 2 else AdmissionV3
	var planned: Dictionary = admission.plan_start(_source_world)
	assert_true(planned.get("ok", false), str(planned.get("diagnostic", "")))
	if not planned.get("ok", false): return false
	var request: Dictionary = planned["request"]
	var battle_id := "rt.battle.d01_compact_viewport_v%d" % version
	var opening: Dictionary = admission.build_opening(_source_world, request, battle_id, 2701)
	var materialized: Dictionary = admission.content_for_setup(_source_world, request["setup_snapshot"])
	assert_true(opening.get("ok", false), str(opening.get("diagnostic", "")))
	assert_true(materialized.get("ok", false), str(materialized.get("diagnostic", "")))
	if not opening.get("ok", false) or not materialized.get("ok", false): return false
	var context := {"schema_version": 1, "content_directory": request["content_directory"],
		"content_hash": request["content_hash"], "scenario_id": request["scenario_id"],
		"battle_id": battle_id, "seed": 2701, "checkpoint": opening["checkpoint_payload"],
		"player_actor_id": "player"}
	_viewport = SubViewport.new()
	_viewport.size = dimensions
	_viewport.disable_3d = true
	add_child(_viewport)
	_session = (SMALL_SCENE if version == 1 else LARGE_SCENE).instantiate() as RtBattleSession
	_session.configure_materialized_pending_entry(context, materialized["content"],
		func(_checkpoint: String, _segment: Dictionary) -> bool: return true)
	_viewport.add_child(_session)
	_session.set_process(false)
	_session.set_physics_process(false)
	await _settle_layout()
	assert_false(_session.state.is_empty(), "scene must restore the admitted actual source opening")
	assert_eq(Hash.of(_source_world), _source_hash, "admission/materialization are read-only")
	return not _session.state.is_empty()


func _factor() -> float:
	return float(_viewport.size.x) / 640.0


func _assert_partition(draft_open: bool) -> void:
	var clip := _session.get_node("D01BattleViewport") as Control
	var board := _session.board_view.canvas
	var screen := Rect2(Vector2.ZERO, Vector2(_viewport.size))
	var expected := Rect2(Vector2(200, 0) * _factor(), Vector2(440, 360) * _factor()) \
		if draft_open else screen
	assert_eq(board.get_parent(), clip, "real draw commands belong to the clipped viewport")
	assert_true(clip.clip_contents)
	assert_true(board.clip_contents)
	assert_true(board.is_visible_in_tree(), "hiding the legacy BoardView must not hide the real canvas")
	assert_almost_eq(clip.position, expected.position, Vector2.ONE * 0.01)
	assert_almost_eq(clip.size, expected.size, Vector2.ONE * 0.01)
	assert_almost_eq(board.position, Vector2.ZERO, Vector2.ONE * 0.01)
	assert_almost_eq(board.size, expected.size, Vector2.ONE * 0.01)
	if draft_open:
		var panel := _session.draft_panel
		var panel_rect := panel.get_global_rect()
		var heading := panel.get("_title") as Label
		var preview := panel.get("_preview_name") as Label
		var note := panel.get("_input_note") as Label
		assert_same(heading.get_theme_font("font"), UI.TITLE_FONT)
		assert_same(preview.get_theme_font("font"), UI.TITLE_FONT)
		assert_same(note.get_theme_font("font"), UI.BODY_FONT)
		assert_eq(heading.get_theme_font_size("font_size"), UI.HEADING_SIZE)
		assert_eq(note.get_theme_font_size("font_size"), UI.CAPTION_SIZE)
		assert_lte(UI.TITLE_FONT.get_string_size(heading.text, HORIZONTAL_ALIGNMENT_LEFT, -1,
			UI.HEADING_SIZE).x, heading.size.x, "actual title glyphs fit beside the source count")
		assert_true(screen.encloses(panel_rect), "compact details/offers/queue stay inside the actual window")
		assert_lte(panel_rect.end.x, clip.global_position.x, "draft never overlays the board's visible pane")
		var backdrop := _session.get("_chip_draft_backdrop") as ColorRect
		assert_not_null(backdrop)
		if backdrop != null:
			assert_true(backdrop.is_visible_in_tree())
			assert_eq(backdrop.mouse_filter, Control.MOUSE_FILTER_IGNORE)
			assert_almost_eq(backdrop.get_global_rect().end.x, clip.global_position.x, 0.01)
	else:
		assert_false(_session.draft_panel.visible)
		var backdrop := _session.get("_chip_draft_backdrop") as ColorRect
		if backdrop != null: assert_false(backdrop.visible)


func _assert_source_geometry(version: int) -> void:
	var board := _session.board_view.canvas
	var geometry: Dictionary = board.call("board_projection_geometry")
	var width := 72.0 if version == 1 else 44.0
	assert_eq(geometry["mode"], "orthogonal_depth")
	assert_almost_eq(float(geometry["cell_size"]), width * _factor(), 0.01,
		"draft crops the actual board without shrinking source cells to fit")
	assert_almost_eq(float(geometry["cell_depth"]), width * 5.0 / 9.0 * _factor(), 0.01)
	assert_eq(_session.state["board"]["width"], 3 if version == 1 else 18)
	assert_eq(_session.state["board"]["height"], 6 if version == 1 else 12)
	for direction: Vector2i in [Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT]:
		assert_eq(board.call("board_direction_screen", Vector2(direction)), Vector2(direction))
	var visible_pickable := 0
	var offscreen_surfaces := 0
	var local_bounds := Rect2(Vector2.ZERO, board.size)
	for outside: Vector2 in [Vector2(-1, board.size.y * 0.5), Vector2(board.size.x * 0.5, -1),
			Vector2(board.size.x, board.size.y * 0.5), Vector2(board.size.x * 0.5, board.size.y),
			Vector2(board.size.x + 1, board.size.y + 1)]:
		assert_eq(board.call("order_cell_at_local_point", outside), Vector2i(-1, -1),
			"negative/outside/exclusive-end viewport coordinates cannot order a hidden cell")
		assert_eq(board.call("_actor_at_local_point", outside), "",
			"clipping applies equally to actor targeting")
	for surface: Dictionary in board.call("depth_surface_facts"):
		var cell: Vector2i = surface["cell"]
		var polygon: PackedVector2Array = surface["polygon"]
		assert_almost_eq(polygon[1] - polygon[0], Vector2(width * _factor(), 0), Vector2.ONE * 0.01)
		assert_almost_eq(polygon[2] - polygon[1], Vector2(0, width * 5.0 / 9.0 * _factor()), Vector2.ONE * 0.01)
		assert_eq(bool(surface["walkable"]), Grid.is_walkable(_session.state["board"], [cell.x, cell.y]))
		var point: Vector2 = board.call("order_cell_center_local", cell)
		if not local_bounds.has_point(point):
			assert_eq(board.call("order_cell_at_local_point", point), Vector2i(-1, -1),
				"a real source cell projected beyond the viewport remains unpickable")
			assert_eq(board.call("_actor_at_local_point", point), "")
			offscreen_surfaces += 1
			continue
		var picked: Vector2i = board.call("order_cell_at_local_point", point)
		if picked == Vector2i(-1, -1): continue # Genuine scenery/raised-surface occlusion can refuse a floor.
		assert_true(Grid.is_walkable(_session.state["board"], [picked.x, picked.y]),
			"a visible hit can only return an actually legal source cell")
		var screen_point := board.get_global_transform() * point
		assert_true((_session.get_node("D01BattleViewport") as Control).get_global_rect().has_point(screen_point))
		visible_pickable += 1
	assert_gt(visible_pickable, 0, "the neighboring pane retains actual legal targetable terrain")
	if version != 1:
		assert_gt(offscreen_surfaces, 0, "the large actual board remains larger than its camera viewport")


func _toggle_offer(instance: String, selected: bool) -> void:
	var button := _session.draft_panel.candidate_control(instance, "toggle") as Button
	assert_not_null(button)
	if button != null: button.button_pressed = selected
	await _settle_layout()


func test_all_admitted_source_boards_share_clipped_cardinal_viewport_at_both_sizes() -> void:
	for version: int in [1, 2, 3]:
		for dimensions: Vector2i in DIMENSIONS:
			if not await _mount(version, dimensions): return
			var before := Hash.of(_session.state)
			_assert_partition(true)
			_assert_source_geometry(version)
			assert_eq(Hash.of(_session.state), before, "projection/picking cannot alter source state or RNG")


func test_hover_selection_cancel_reselect_are_local_until_exact_ordered_confirmation() -> void:
	for version: int in [1, 2, 3]:
		for dimensions: Vector2i in DIMENSIONS:
			if not await _mount(version, dimensions): return
			var panel := _session.draft_panel
			var before := Hash.of(_session.state)
			var transcript_before := Hash.of(_session.replay_transcript)
			var offered: Array = _session.state["actors"]["player"]["deck_state"]["candidates"].duplicate()
			assert_gte(offered.size(), 3)
			if offered.size() < 3: return
			var detail := (panel.get("_preview_stack") as Control).get_parent() as Control
			var detail_rect := detail.get_global_rect()
			for instance_value: Variant in offered:
				var instance := String(instance_value)
				(panel.candidate_control(instance, "toggle") as Button).mouse_entered.emit()
				await _settle_layout()
				assert_eq(panel.get("_focused_instance"), instance)
				assert_eq(panel.selected_instances, [])
				assert_eq(detail.get_global_rect(), detail_rect, "hover uses the same fixed detail region")
				panel.candidate_control(instance, "toggle").grab_focus()
				assert_eq(panel.get("_focused_instance"), instance)
				assert_eq(panel.selected_instances, [], "focus cannot prepare a card")
			for instance: String in offered.slice(0, 3):
				await _toggle_offer(instance, true)
			await _toggle_offer(String(offered[1]), false)
			assert_eq(panel.selected_instances, [offered[0], offered[2]])
			await _toggle_offer(String(offered[1]), true)
			var proposed: Array = [offered[0], offered[2], offered[1]]
			assert_eq(panel.selected_instances, proposed)
			assert_eq(Hash.of(_session.state), before, "all pre-confirm UI operations are local proposals")
			assert_eq(Hash.of(_session.replay_transcript), transcript_before, "local proposals are not battle commands")
			assert_eq(Hash.of(_source_world), _source_hash)
			_assert_partition(true)
			panel.call("_confirm_selection")
			await _settle_layout()
			assert_eq(_session.state["phase"], "action")
			assert_eq(_session.state["actors"]["player"]["deck_state"]["prepared"], proposed,
				"ordinary scene confirmation commits the exact selected instance sequence")
			assert_ne(Hash.of(_session.replay_transcript), transcript_before, "only confirmation records the real command")
			_assert_partition(false)
			_assert_source_geometry(version)
			assert_eq(Hash.of(_source_world), _source_hash, "a presentation test has no host world writer")


func test_pause_from_draft_restores_full_view_then_returns_same_compact_proposal() -> void:
	for version: int in [1, 2, 3]:
		for dimensions: Vector2i in DIMENSIONS:
			if not await _mount(version, dimensions): return
			var panel := _session.draft_panel
			var offered: Array = panel.candidate_instances.duplicate()
			await _toggle_offer(String(offered[1]), true)
			await _toggle_offer(String(offered[0]), true)
			var proposed: Array = panel.selected_instances.duplicate()
			var before := Hash.of(_session.state)
			var transcript_before := Hash.of(_session.replay_transcript)
			_session._toggle_pause()
			await _settle_layout()
			assert_true(_session.paused)
			_assert_partition(false)
			_assert_source_geometry(version)
			assert_eq(panel.selected_instances, proposed)
			assert_eq(Hash.of(_session.state), before)
			_session._toggle_pause()
			await _settle_layout()
			assert_false(_session.paused)
			assert_true(panel.visible)
			assert_eq(panel.selected_instances, proposed, "resume does not rebuild away the current local picks")
			_assert_partition(true)
			_assert_source_geometry(version)
			assert_eq(Hash.of(_session.state), before, "pause/resume neither advances the draft clock nor changes RNG")
			assert_eq(Hash.of(_session.replay_transcript), transcript_before)
			assert_eq(Hash.of(_source_world), _source_hash)
