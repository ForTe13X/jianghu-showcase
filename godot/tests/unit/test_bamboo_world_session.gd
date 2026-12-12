extends GutTest
## Actual materialized Bamboo source with unit-mounted UI. Synthetic pointer
## events below prove this local GUI path only, not Main/native/controller art.

const SessionScene = preload("res://game/battle/bamboo_world_session.tscn")
const Session = preload("res://game/battle/bamboo_world_session.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Field = preload("res://game/world/bamboo_field_source.gd")
const Visit = preload("res://game/world/bamboo_field_visit.gd")
const Protocol = preload("res://game/battle/bamboo_battle_protocol.gd")
const Tx = preload("res://game/battle/bamboo_transaction.gd")
const Gear = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const Hash = preload("res://core/state_hash.gd")
var _pending := {}
var _prepared := {}
var _host_world := {}
var _viewport: SubViewport
var _session: RtBattleSession


func before_all() -> void:
	var rich := World.plan_upgrade_rich_build(World.new_game(91), Gear.load_v2())
	assert_true(rich.get("ok", false), str(rich.get("diagnostic")))
	if not rich.get("ok", false): return
	var placed: Dictionary = Reducer.apply(rich["candidate_state"], [WorldDelta.from_dict({
		"target_path": "player_tile", "op": "set", "value": Field.TILE_ID, "source_system": "test",
		"reason": "arranged_bamboo_presentation_locality"})])
	var world: Dictionary = Reducer.apply_with_dictionary_transitions(placed, [], [{"target_path": "", "key": World.BAMBOO_FIELD_VISIT_KEY,
		"expected": placed.get(World.BAMBOO_FIELD_VISIT_KEY), "value": Visit.create(Field.compile(), "spawn")}])
	var begun := Tx.begin(world)
	assert_true(begun.get("ok", false), str(begun.get("diagnostic")))
	if not begun.get("ok", false): return
	_pending = begun["candidate_state"]
	_prepared = Tx.prepare(_pending)
	assert_true(_prepared.get("ok", false), str(_prepared.get("diagnostic")))


func after_each() -> void:
	if is_instance_valid(_viewport): _viewport.queue_free()
	await get_tree().process_frame
	_viewport = null; _session = null


func test_layout_keeps_188_logical_picker_separate_from_frozen_board_at_both_sizes() -> void:
	for dimensions: Vector2 in [Vector2(640, 360), Vector2(1280, 720)]:
		var live := Session.layout_facts(dimensions, false)
		var draft := Session.layout_facts(dimensions, true)
		var factor: float = draft["scale"]
		assert_eq(live["board_rect"], live["full_board_rect"])
		assert_eq(draft["draft_rect"].size.x, 188.0 * factor)
		assert_false(draft["draft_rect"].intersects(draft["board_rect"]))
		assert_true(Rect2(Vector2.ZERO, dimensions).encloses(draft["board_rect"]))
		assert_gte(draft["board_rect"].position.y, 46 * factor)
		assert_lte(draft["board_rect"].end.y, dimensions.y - 22 * factor)
		assert_eq(draft["board_rect"].size.y, live["board_rect"].size.y)


func test_exact_host_tuple_and_real_source_geometry_are_both_required() -> void:
	if not _fixture_ready(): return
	assert_eq(Session.host_entry_diagnostic(_entry(), _prepared["content"]), "")
	assert_eq(Session.geometry_content_diagnostic(_geometry(), _prepared["content"]), "")
	for patch: Dictionary in [{"scenario_id": "rt.scenario.lu_qing_mass_grave_v1"},
			{"battle_id": "rt.battle.d01_mass_grave_000001"}, {"player_actor_id": "netter"}, {"content_hash": "0".repeat(64)}]:
		var entry := _entry(); entry.merge(patch, true)
		assert_ne(Session.host_entry_diagnostic(entry, _prepared["content"]), "")
	var bad: Dictionary = _geometry().duplicate(true)
	bad["source_origin_subpx"][0] += 32000
	assert_ne(Session.geometry_content_diagnostic(bad, _prepared["content"]), "")
	var session: Control = SessionScene.instantiate()
	assert_false(session.call("configure_bamboo_geometry", bad))
	assert_true(session.call("configure_bamboo_geometry", _geometry()))
	session.free()


func test_unhosted_bamboo_scene_never_begins_a_detached_or_cemetery_factory() -> void:
	_viewport = SubViewport.new(); _viewport.size = Vector2i(640, 360); add_child(_viewport)
	_session = SessionScene.instantiate(); _viewport.add_child(_session)
	await get_tree().process_frame
	assert_eq(_session.state, {})
	assert_false(_session.is_physics_processing())
	assert_false(_session.is_processing_input())
	assert_true(_session.status_label.text.contains("verified host"))


func test_actual_bamboo_model_contains_only_three_accepted_actors_and_shared_grid_feet_picking() -> void:
	if not _fixture_ready(): return
	var spans := {}
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		if _session.state.is_empty(): return
		var canvas: Control = _session.board_view.canvas
		for draft_open: bool in [true, false]:
			if not draft_open:
				var deck: Dictionary = _session.state["actors"]["player"]["deck_state"]
				_session.call("_on_draft_confirmation", deck["candidates"].slice(0, 1))
				_session.set_physics_process(false)
				await _layout_frames()
			assert_eq(_session.state["phase"], "draft" if draft_open else "action")
			var clip := _session.get_node("BambooBattleViewport") as Control
			var layout := Session.layout_facts(Vector2(dimensions), draft_open)
			assert_true(clip.clip_contents)
			assert_eq(clip.position, layout["board_rect"].position)
			assert_eq(clip.size, layout["board_rect"].size)
			assert_eq(canvas.position, Vector2.ZERO)
			assert_eq(canvas.size, clip.size)
			var before := [Hash.of(_session.state), Hash.of(_host_world), Hash.of(_session.replay_transcript)]
			var saved_view: Dictionary = canvas.get("traversal_state")
			var saved_context: Dictionary = canvas.get("traversal_context")
			var focus := _camera_probe_cell()
			assert_gte(focus.x, 0, "the actual source must offer a central walkable cross for camera probes")
			if focus.x < 0: return
			# Explicit detached view-only pose: avoid the opening crop edge while
			# measuring framing. This is neither an accepted move nor a source pose.
			var display := saved_view.duplicate(true)
			display["actors"]["player"]["cell_x"] = focus.x
			display["actors"]["player"]["cell_y"] = focus.y
			canvas.call("present_traversal_state", display, saved_context)
			var span := _assert_camera_registration(canvas, focus, draft_open)
			var phase := "draft" if draft_open else "live"
			if dimensions == Vector2i(640, 360):
				spans[phase] = span
			else:
				assert_lt(span.distance_to(spans[phase]), 0.01, "resolution changes cannot change the visible tactical span")
			canvas.call("present_traversal_state", saved_view, saved_context)
			assert_eq(Hash.of(canvas.get("traversal_state")), Hash.of(saved_view), "restore the original presentation pose after each probe")
			assert_eq([Hash.of(_session.state), Hash.of(_host_world), Hash.of(_session.replay_transcript)], before,
				"framing, source registration and picking cannot write canonical state or replay")
		_viewport.queue_free()
		await get_tree().process_frame
		_viewport = null; _session = null

func test_cardinal_art_reaches_actual_model_pixels_and_keeps_the_authorities_unchanged() -> void:
	if not _fixture_ready(): return
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		if _session.state.is_empty(): return
		var canvas: Control = _session.board_view.canvas
		var saved: Dictionary = canvas.get("traversal_state")
		var context: Dictionary = canvas.get("traversal_context")
		var authority := [Hash.of(_session.state), Hash.of(_host_world), Hash.of(_session.replay_transcript)]
		# Explicit presentation-only contradictory pose probes. These are not
		# accepted movement/actions or a claim of acquired player skills.
		for direction: Vector2i in [Vector2i.DOWN, Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP]:
			var display := saved.duplicate(true)
			for id: String in Protocol.ACTOR_IDS:
				var actor: Dictionary = display["actors"][id]
				actor.merge({"action_id": "view_only_facing_probe", "action_phase": "windup",
					"action_shape": "line_projectile", "action_skill_id": "unsupported_visual_probe",
					"action_card_instance_id": "unsupported_visual_probe", "action_start_tick": 0,
					"action_windup_ticks": 20, "action_active_ticks": 3, "action_recovery_ticks": 15,
					"action_facing_x": direction.x, "action_facing_y": direction.y,
					"facing_x": -direction.x, "facing_y": -direction.y, "is_moving": true,
					"move_from_x": 0, "move_from_y": 0, "move_to_x": -direction.x,
					"move_to_y": -direction.y}, true)
			canvas.call("present_traversal_state", display, context)
			var snapshot: Dictionary = canvas.call("bamboo_presentation_snapshot")
			assert_eq(snapshot["actor_art"].size(), 3)
			assert_eq(snapshot["model"]["actors"].size(), 3)
			for index in snapshot["actor_art"].size():
				var art: Dictionary = snapshot["actor_art"][index]
				var model: Dictionary = snapshot["model"]["actors"][index]
				assert_eq(art["id"], model["id"])
				assert_eq(art["facing"], direction)
				assert_eq(art["art_facing"], direction)
				assert_eq(art["facing_source"], "accepted_action_facing")
				assert_eq(art["clock"], "combat_tick")
				assert_true(art["fallback"])
				assert_false(art["action_animation"], "a static stance cannot claim the missing card's motion")
				assert_eq(art["kind"], "directional_stance_fallback")
				for key: String in ["texture_path", "region", "native_size", "feet_pivot"]:
					assert_eq(art[key], model[key], "the model must consume selected pixels, not merely publish a facing label")
				assert_eq(model["facing_row"], 2 if direction.x > 0 else 1 if direction.x < 0 else 3 if direction.y < 0 else 0)
				assert_lt((model["projected_feet"] as Vector2).distance_to(snapshot["source_to_board"] * model["source_feet"]), 0.05)
			assert_eq([Hash.of(_session.state), Hash.of(_host_world), Hash.of(_session.replay_transcript)], authority)
			assert_eq(canvas.call("bamboo_presentation_snapshot"), snapshot, "reading cannot age an animation")
		canvas.call("present_traversal_state", saved, context)
		_viewport.queue_free()
		await get_tree().process_frame
		_viewport = null; _session = null


func test_real_hover_changes_one_fixed_detail_without_mutating_world_deck_or_replay() -> void:
	if not _fixture_ready(): return
	await _mount(Vector2i(640, 360))
	if _session.state.is_empty(): return
	var draft: Control = _session.draft_panel
	var deck: Dictionary = _session.state["actors"]["player"]["deck_state"]
	var before := [Hash.of(_session.state), Hash.of(_host_world), Hash.of(_session.replay_transcript)]
	var clip := _session.get_node("BambooBattleViewport") as Control
	assert_true(clip.clip_contents)
	assert_false(clip.get_global_rect().intersects(draft.get_global_rect()), "picker never covers the registered frozen board")
	for instance: String in deck["candidates"]:
		var button := draft.call("candidate_control", instance, "toggle") as Button
		var motion := InputEventMouseMotion.new()
		motion.position = button.get_global_transform_with_canvas() * (button.size * 0.5)
		_viewport.push_input(motion, true)
		await get_tree().process_frame
		assert_eq(draft.get("_focused_instance"), instance)
		assert_eq(button.text, "")
		assert_eq(button.tooltip_text, "")
		assert_eq((draft.get("_preview_name") as Label).text, _session.state["skills"][deck["skill_by_instance"][instance]]["display_name"])
	assert_eq([Hash.of(_session.state), Hash.of(_host_world), Hash.of(_session.replay_transcript)], before)


func test_contact_ink_stays_compact_at_source_feet_and_target_brackets_clear_the_body() -> void:
	if not _fixture_ready(): return
	await _mount(Vector2i(640, 360))
	if _session.state.is_empty(): return
	var canvas: Control = _session.board_view.canvas
	var before := [Hash.of(_session.state), Hash.of(_host_world), Hash.of(_session.replay_transcript)]
	var source_frame: Dictionary = canvas.call("bamboo_presentation_snapshot")
	for selected: String in Protocol.ENEMY_IDS:
		canvas.set("selected_target_id", selected) # Local focus only, never a battle command.
		for actor: Dictionary in source_frame["model"]["actors"]:
			var marker: Dictionary = canvas.call("bamboo_actor_marker_facts", actor["id"])
			assert_true(marker["visible"])
			var expected: Vector2 = source_frame["source_to_board"] * actor["source_feet"]
			assert_lt(expected.distance_to(marker["foot"]), 0.05, "contact ink binds to the same source foot as the 3D body")
			var contact: Rect2 = marker["contact_bounds"]
			assert_lte(contact.size.x, 16.0, "contact cue cannot expand back into an occupancy slab")
			assert_lte(contact.size.y, 6.0)
			assert_true((marker["contact_outline"] as PackedVector2Array).size() > 2)
			var body: Rect2 = marker["body_rect"]
			assert_gt((marker["hp_rect"] as Rect2).position.y, body.end.y, "HP must leave the packet's lower legs and boots unobscured")
			var brackets: Array = marker["selection_brackets"]
			assert_eq(brackets.size(), 4 if actor["id"] == selected else 0)
			for bracket: PackedVector2Array in brackets:
				for index in range(bracket.size() - 1):
					var a := bracket[index]; var b := bracket[index + 1]
					assert_true(maxf(a.x, b.x) < body.position.x or minf(a.x, b.x) > body.end.x \
						or maxf(a.y, b.y) < body.position.y or minf(a.y, b.y) > body.end.y,
						"each target-bracket stroke stays outside the complete body/action canvas")
	assert_eq([Hash.of(_session.state), Hash.of(_host_world), Hash.of(_session.replay_transcript)], before)


func test_initial_draft_and_paused_resize_request_one_source_draw_without_simulation_ticks() -> void:
	if not _fixture_ready(): return
	await _mount(Vector2i(640, 360))
	if _session.state.is_empty(): return
	var canvas: Control = _session.board_view.canvas
	var before := [Hash.of(_session.state), Hash.of(_host_world), Hash.of(_session.replay_transcript)]
	canvas.call("set_bamboo_suspended", true)
	var frozen: Dictionary = canvas.call("bamboo_presentation_snapshot")
	assert_eq(frozen["model"]["viewport_update_mode"], SubViewport.UPDATE_ONCE,
		"a first frozen draft must render once rather than remain blank")
	canvas.size += Vector2(8, 0)
	var resized: Dictionary = canvas.call("bamboo_presentation_snapshot")
	assert_eq(resized["model"]["viewport_update_mode"], SubViewport.UPDATE_ONCE, "a paused resize requests the newly registered image")
	assert_gt(resized["model"]["render_target_size"].x, frozen["model"]["render_target_size"].x,
		"the paused draw request carries the resized source registration")
	canvas.hide()
	assert_eq(canvas.call("bamboo_presentation_snapshot")["model"]["viewport_update_mode"], SubViewport.UPDATE_DISABLED,
		"hidden owner retires its viewport")
	canvas.show(); canvas.call("set_bamboo_suspended", false)
	assert_eq(canvas.call("bamboo_presentation_snapshot")["model"]["viewport_update_mode"], SubViewport.UPDATE_ALWAYS,
		"live view policy renders continuously")
	assert_eq([Hash.of(_session.state), Hash.of(_host_world), Hash.of(_session.replay_transcript)], before)


func test_action_reclaims_full_view_and_overhead_vertical_icons_preserve_actual_queue_order() -> void:
	if not _fixture_ready(): return
	await _mount(Vector2i(640, 360))
	if _session.state.is_empty(): return
	var deck: Dictionary = _session.state["actors"]["player"]["deck_state"]
	var selected: Array = deck["candidates"].slice(0, mini(3, deck["candidates"].size()))
	assert_gte(selected.size(), 2)
	_session.call("_on_draft_confirmation", selected)
	_session.set_physics_process(false)
	await _layout_frames()
	assert_eq(_session.state["phase"], "action")
	assert_false(_session.draft_panel.visible)
	var clip := _session.get_node("BambooBattleViewport") as Control
	assert_eq(clip.position, Session.layout_facts(Vector2(640, 360))["board_rect"].position)
	assert_eq(clip.size, Session.layout_facts(Vector2(640, 360))["board_rect"].size)
	var stack: Dictionary = _session.board_view.canvas.call("prepared_card_stack_facts")
	assert_eq(_session.board_view.canvas.call("bamboo_presentation_snapshot")["model"]["viewport_update_mode"], SubViewport.UPDATE_ALWAYS)
	assert_true(stack["visible"])
	var prepared: Array = _session.state["actors"]["player"]["deck_state"]["prepared"]
	assert_eq(stack["cards"].size(), prepared.size())
	for index in prepared.size():
		assert_eq(stack["cards"][index]["instance_id"], prepared[index])
		assert_eq(stack["cards"][index]["rect"].size, Vector2(18, 18))
		if index > 0:
			assert_eq(stack["cards"][index]["rect"].position.x, stack["cards"][0]["rect"].position.x)
			assert_lt(stack["cards"][index]["rect"].position.y, stack["cards"][index - 1]["rect"].position.y)
	assert_false(_session.call("configure_bamboo_geometry", _geometry()), "a mounted source cannot be swapped")


func test_phase_badges_stay_in_view_clear_bodies_queue_and_frozen_state_at_both_sizes() -> void:
	if not _fixture_ready(): return
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		if _session.state.is_empty(): return
		var deck: Dictionary = _session.state["actors"]["player"]["deck_state"]
		_session.call("_on_draft_confirmation", deck["candidates"].slice(0, 3))
		_session.set_physics_process(false)
		await _layout_frames()
		var canvas: Control = _session.board_view.canvas
		var saved_view: Dictionary = canvas.get("traversal_state")
		var context: Dictionary = canvas.get("traversal_context")
		var before := [Hash.of(_session.state), Hash.of(_host_world), Hash.of(_session.replay_transcript)]
		# Explicit view-only pose/timing fixture over the real source/actors/queue.
		# The downed neighbor is still visible. These are not accepted placements,
		# attacks or counters; accepted kernel cue traces are tested separately.
		var display := saved_view.duplicate(true)
		display["combat_tick"] = 10
		var focus := _camera_probe_cell()
		assert_gte(focus.x, 0)
		if focus.x < 0: return
		var positions := {"player": focus + Vector2i.LEFT, "netter": focus, "thug": focus + Vector2i.RIGHT}
		for id: String in Protocol.ACTOR_IDS:
			var actor: Dictionary = display["actors"][id]
			actor["cell_x"] = positions[id].x; actor["cell_y"] = positions[id].y
			actor.merge({"action_id": "badge_layout_" + id, "action_phase": "recovery" if id == "player" else "windup",
				"action_start_tick": 0, "action_windup_ticks": 3 if id == "player" else 20,
				"action_active_ticks": 2, "action_recovery_ticks": 20, "action_can_counter": true,
				"action_counter_window_start": 8, "action_counter_window_end": 12}, true)
		display["actors"]["thug"]["is_downed"] = true
		canvas.call("present_traversal_state", display, context)
		canvas.call("set_bamboo_suspended", true)
		var badges: Array = canvas.call("bamboo_phase_badge_facts")
		assert_false(badges.is_empty(), "the real visible actors must receive compact phase cues")
		var stack: Dictionary = canvas.call("prepared_card_stack_facts")
		for badge: Dictionary in badges:
			var rect: Rect2 = badge["rect"]
			assert_true(Rect2(Vector2.ZERO, canvas.size).encloses(rect))
			if stack.get("visible", false): assert_false(rect.intersects(stack["bounds"]), "phase cue leaves the prepared stack clear")
			for id: String in Protocol.ACTOR_IDS:
				assert_false(rect.intersects(canvas.call("depth_actor_hit_rect", display["actors"][id])), "phase cue leaves complete body/action canvases clear")
			for other: Dictionary in badges:
				if other["actor_id"] != badge["actor_id"]: assert_false(rect.intersects(other["rect"]))
		assert_eq(canvas.call("bamboo_phase_badge_facts"), badges, "pause/redraw cannot advance a canonical timing cue")
		assert_eq(Hash.of(canvas.get("traversal_state")), Hash.of(display))
		assert_eq([Hash.of(_session.state), Hash.of(_host_world), Hash.of(_session.replay_transcript)], before)
		canvas.call("present_traversal_state", saved_view, context)
		_viewport.queue_free(); await get_tree().process_frame
		_viewport = null; _session = null


func _camera_probe_cell() -> Vector2i:
	var geometry := _geometry()
	var rows: Array = geometry["terrain"]
	var center := Vector2(int(geometry["width"]) - 1, int(geometry["height"]) - 1) * 0.5
	var best := Vector2i(-1, -1)
	var distance := INF
	for y in range(1, int(geometry["height"]) - 1):
		for x in range(1, int(geometry["width"]) - 1):
			var open := true
			for offset: Vector2i in [Vector2i.ZERO, Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]:
				if rows[y + offset.y].substr(x + offset.x, 1) == "#": open = false
			var candidate := Vector2i(x, y)
			var next_distance := center.distance_squared_to(Vector2(candidate))
			if open and next_distance < distance:
				best = candidate; distance = next_distance
	return best


func _assert_camera_registration(canvas: Control, focus: Vector2i, draft_open: bool) -> Vector2:
	var snapshot: Dictionary = canvas.call("bamboo_presentation_snapshot")
	assert_eq(snapshot["actor_ids"], Protocol.ACTOR_IDS)
	assert_false(snapshot["actor_ids"].has("herbalist"))
	assert_eq(snapshot["geometry_hash"], Hash.of(_geometry()))
	var model: Dictionary = snapshot["model"]
	assert_true(model["enabled"], str(model["diagnostic"]))
	assert_true(model["model_loaded"])
	assert_eq(model["renderer_kind"], "bamboo_road_shared_3d")
	assert_almost_eq(model["camera_pitch"], deg_to_rad(35.0), 0.0001)
	assert_eq(model["camera_yaw"], 0.0)
	assert_eq(model["battle_roof_policy"], "pavilion_shadow_only_v1")
	var cutaway: Dictionary = model["pavilion_cutaway"]
	assert_gt(int(cutaway["mesh_count"]), 0)
	assert_eq(cutaway["shadows_only_mesh_count"], cutaway["mesh_count"], "battle floor stays visible at every source pose")
	assert_eq(cutaway["visible_mesh_count"], cutaway["mesh_count"], "opaque roof owner retains its real cast shadows")
	assert_eq(cutaway["opaque_surface_count"], cutaway["surface_count"])
	assert_eq(cutaway["covered"], (model["faded_owners"] as Array).has("pavilion_roof"), "source coverage is not forged by battle policy")
	assert_eq(model["actors"].size(), 3)
	for actor: Dictionary in model["actors"]:
		assert_true(Protocol.ACTOR_IDS.has(actor["id"]))
		var expected: Vector2 = snapshot["source_to_board"] * actor["source_feet"]
		var pose: Dictionary = canvas.call("depth_actor_pose", actor["id"])
		var grid_foot: Vector2 = canvas.call("depth_project", pose["cell"], float(pose["z"]))
		assert_lt(expected.distance_to(actor["projected_feet"]), 0.05, "source model feet and tactical ink share one registration")
		assert_lt(grid_foot.distance_to(actor["projected_feet"]), 0.05, "the registered body stands on its actual projected grid cell")
	var point: Vector2 = canvas.call("depth_project", Vector2(focus), 0.0)
	var right: Vector2 = canvas.call("depth_project", Vector2(focus) + Vector2.RIGHT, 0.0) - point
	var down: Vector2 = canvas.call("depth_project", Vector2(focus) + Vector2.DOWN, 0.0) - point
	assert_gt(right.x, 0.0)
	assert_gt(down.y, 0.0)
	assert_almost_eq(right.y, 0.0, 0.001)
	assert_almost_eq(down.x, 0.0, 0.001)
	assert_almost_eq(right.length(), down.length(), 0.001, "screen-cardinal cells retain equal X/Y pitch")
	var visible := Rect2(Vector2.ZERO, canvas.size)
	var grid_size: Vector2i = snapshot["grid_size"]
	var first: Vector2 = canvas.call("depth_project", Vector2(-0.5, -0.5), 0.0)
	var last: Vector2 = canvas.call("depth_project", Vector2(grid_size) - Vector2.ONE * 0.5, 0.0)
	var grid_bounds := Rect2(first, last - first)
	assert_true(grid_bounds.encloses(visible), "the measured source view must stay away from crop edges")
	var shown := grid_bounds.intersection(visible)
	var span := Vector2(shown.size.x / right.length(), shown.size.y / down.length())
	assert_gte(span.x, 13.0 if draft_open else 19.0, "framing must expose useful approach/retreat space beside the hero")
	assert_gte(span.y, 8.5, "vertical approach space cannot collapse into the old tight view")
	assert_eq(canvas.call("order_cell_at_local_point", point), focus)
	for direction: Vector2i in [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]:
		var neighbor: Vector2i = focus + direction
		var projected: Vector2 = canvas.call("depth_project", Vector2(neighbor), 0.0)
		assert_true(visible.has_point(projected))
		assert_eq(canvas.call("order_cell_at_local_point", projected), neighbor, "a visible legal cardinal neighbor must pick its own cell")
		assert_eq(canvas.call("board_direction_screen", Vector2(direction)), Vector2(direction))
	var remote := Vector2i(-1, -1)
	var rows: Array = _geometry()["terrain"]
	var display: Dictionary = canvas.get("traversal_state")
	for y in grid_size.y:
		for x in grid_size.x:
			if rows[y].substr(x, 1) == "#" or absi(x - focus.x) + absi(y - focus.y) < 4: continue
			var occupied := false
			for actor: Dictionary in display["actors"].values():
				if Vector2i(int(actor["cell_x"]), int(actor["cell_y"])) == Vector2i(x, y): occupied = true
			if occupied: continue
			var cell_point: Vector2 = canvas.call("depth_project", Vector2(x, y), 0.0)
			if visible.grow(-right.length() * 0.5).has_point(cell_point): remote = Vector2i(x, y)
	assert_gte(remote.x, 0, "a complete legal off-hero cell must remain visible")
	if remote.x >= 0:
		var remote_point: Vector2 = canvas.call("depth_project", Vector2(remote), 0.0)
		var source_point: Vector2 = canvas.call("source_pixel_for_cell", Vector2(remote))
		assert_lt(remote_point.distance_to(snapshot["source_to_board"] * source_point), 0.05)
		assert_eq(canvas.call("order_cell_at_local_point", remote_point), remote)
	for outside: Vector2 in [Vector2(-1, -1), Vector2(-1, visible.size.y * 0.5), Vector2(visible.size.x + 1, visible.size.y * 0.5),
			Vector2(visible.size.x * 0.5, -1), Vector2(visible.size.x * 0.5, visible.size.y + 1)]:
		assert_eq(canvas.call("order_cell_at_local_point", outside), Vector2i(-1, -1), "picking cannot escape the actual draft/live clip")
	assert_true(canvas.call("depth_actor_hit_rect", display["actors"]["player"]).has_point(point - Vector2(0, 12)))
	return span


func _fixture_ready() -> bool:
	if _pending.is_empty() or not _prepared.get("ok", false): fail_test("actual Bamboo source fixture unavailable"); return false
	return true


func _geometry() -> Dictionary:
	return _pending[World.ACTIVE_BATTLE_KEY]["setup_snapshot"]["geometry"]


func _entry() -> Dictionary:
	var active: Dictionary = _pending[World.ACTIVE_BATTLE_KEY]
	return {"schema_version": 1, "content_directory": active["content_directory"], "content_hash": active["content_hash"],
		"scenario_id": active["scenario_id"], "battle_id": active["battle_id"], "seed": active["seed"],
		"checkpoint": active["checkpoint_payload"], "player_actor_id": "player"}


func _checkpoint(payload: String, segment: Dictionary) -> bool:
	var plan := Tx.checkpoint(_host_world, payload, segment)
	if not plan.get("ok", false): return false
	_host_world = plan["candidate_state"]
	return true


func _mount(dimensions: Vector2i) -> void:
	_host_world = _pending.duplicate(true)
	_viewport = SubViewport.new(); _viewport.size = dimensions
	_viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS; add_child(_viewport)
	var host := Control.new(); _viewport.add_child(host); host.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_session = SessionScene.instantiate()
	assert_true(_session.call("configure_bamboo_geometry", _geometry()))
	_session.configure_materialized_pending_entry(_entry(), _prepared["content"], _checkpoint)
	host.add_child(_session); _session.set_physics_process(false)
	await _layout_frames()
	assert_false(_session.state.is_empty())


func _layout_frames() -> void:
	for index in 3: await get_tree().process_frame
