extends GutTest
## Actual source/accepted-step samples exercise display semantics. These checks
## do not certify pixels, physical controller input or the response balance.
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Source = preload("res://game/battle/local_civilian_source_v3.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Board = preload("res://game/battle/local_civilian_board.gd")
const Session = preload("res://game/battle/local_civilian_session.gd")
const Hud = preload("res://game/battle/local_civilian_hud.gd")
const View = preload("res://labs/combat_rt_lab/presentation/board_view.gd")
const TownScene = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.tscn")
var _world: Dictionary = {}
var _source: Dictionary = {}
var _samples: Dictionary = {}
var _profiles: Dictionary = {}
var _views: Array[Node] = []
var _contact_events: Array[Dictionary] = []
const NAMES := {"player": "陈羽", "resident": "阿禾", "reporter": "林晚", "officer": "陆青"}
const FONT = preload("res://assets/fonts/fusion-pixel-12px-monospaced-zh_hans.ttf")
const READABILITY_SAMPLES := ["opening", "prepared", "reporting", "engaged", "reporter_moving",
	"officer_moving", "officer_windup", "officer_active", "officer_recovery", "contact"]


func before_all() -> void:
	var world := World.new_hex_game(91)
	var pose := {"schema_version": 1, "screen": "town", "tile_id": Layout.TILE_ID,
		"site_id": "street", "floor_id": "exterior", "player_position_milli": [520000, 1160000],
		"transition": "none", "facing_row": 2}
	var rng := RngService.new(World.run_seed(world))
	rng.restore_cursors(World.decode_rng_cursors(world[World.RNG_CURSORS_KEY]))
	var advanced := World.plan_advance_civil_time(world, 24, Layout.life_geometry(), rng)
	assert_true(advanced.get("ok", false), str(advanced.get("diagnostic")))
	if not advanced.get("ok", false): return
	# Ordinary New exploration precedes explicit Main response adoption. Holding
	# the future bridge player pose during those earlier minutes changes life paths.
	var enabled := World.plan_enable_civil_response(advanced["candidate_state"], Layout.life_geometry(), pose)
	assert_true(enabled.get("ok", false), str(enabled.get("diagnostic")))
	if not enabled.get("ok", false): return
	_world = enabled["candidate_state"]
	_source = Source.project_source(_world, Layout.life_geometry(), {"schema_version": 2,
		"target_id": "npc.qinghe.a_he", "site_id": "street", "floor_id": "exterior",
		"player_source_cell": [32, 72]})
	assert_true(_source.get("ok", false), str(_source.get("diagnostic")))
	if not _source.get("ok", false): return
	for actor_id: String in _source["setup_snapshot"]["response_participants"]:
		_profiles[actor_id] = _source["setup_snapshot"]["response_participants"][actor_id]["combat_profile"]["profession_pack"]
	var initial: Variant = Factory.begin(_source["content"], Source.SCENARIO_ID, "rt.battle.response_presentation", 47)
	assert_true(initial is Dictionary)
	if not initial is Dictionary: return
	_samples["opening"] = initial.duplicate(true)
	var state := _draft(initial)
	if state.is_empty(): return
	_samples["prepared"] = state.duplicate(true)
	var first := Step.step(state, [_command(state, "player", "basic_attack", {"target_id": "resident"})])
	assert_true(first.get("ok", false), str(first.get("diagnostics", [])))
	if not first.get("ok", false): return
	state = first["state"]
	_samples["first_offense"] = state.duplicate(true)
	for _tick: int in range(900):
		var response: Dictionary = state["civil_response"]
		var phase := String(response["phase"])
		if phase == "reporting" and int(response["report_progress_ticks"]) > 0 and not _samples.has("reporting"):
			_samples["reporting"] = state.duplicate(true)
		if phase == "engaged" and not _samples.has("engaged"):
			_samples["engaged"] = state.duplicate(true)
		for actor_id: String in ["reporter", "officer"]:
			if state["actors"][actor_id]["is_moving"] and not _samples.has(actor_id + "_moving"):
				_samples[actor_id + "_moving"] = state.duplicate(true)
		var officer: Dictionary = state["actors"]["officer"]
		var officer_phase := String(officer["action_phase"])
		var officer_skill := String(officer["deck_state"]["skill_by_instance"].get(
			String(officer["action_card_instance_id"]), ""))
		if officer_phase in ["windup", "active", "recovery"] \
				and officer_skill == _profiles["officer"]["skill_id"] \
				and not _samples.has("officer_" + officer_phase):
			_samples["officer_" + officer_phase] = state.duplicate(true)
		if _samples.has_all(READABILITY_SAMPLES): break
		if not String(state.get("terminal_result", "")).is_empty(): break
		if state["phase"] == "draft":
			state = _draft(state)
			if state.is_empty(): return
		else:
			var commands: Array[Dictionary] = []
			if state["actors"]["player"]["action_phase"] == "idle":
				commands.append(_command(state, "player", "guard", {}))
			var result := Step.step(state, commands)
			assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
			if not result.get("ok", false): return
			state = result["state"]
			if not _samples.has("contact"):
				for event: Dictionary in result.get("events", []):
					if event.get("kind", "") in ["hit", "blocked", "hard_cc_started", "countered"]:
						_samples["contact"] = state.duplicate(true)
						for actual_event: Dictionary in result["events"]:
							_contact_events.append(actual_event.duplicate(true))
						break


func after_each() -> void:
	for view: Node in _views:
		view.free()
	_views.clear()
	await get_tree().process_frame


func _command(state: Dictionary, id: String, kind: String, payload: Dictionary) -> Dictionary:
	var seq := int(state["actors"][id]["last_command_seq"]) + 1
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "response_view_%s_%d" % [id, seq], "actor_id": id,
		"source": "manual" if id == "player" else "npc", "kind": kind, "payload": payload}


func _draft(state: Dictionary) -> Dictionary:
	var commands: Array[Dictionary] = []
	for id: String in state["draft_pending_actors"]:
		var offered: Array = state["actors"][id]["deck_state"]["candidates"]
		commands.append(_command(state, id, "draft_commit", {"card_instance_ids": offered.slice(0, 2 if id == "player" else 1)}))
	var result := Step.step(state, commands)
	assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
	return result.get("state", {})


func _board(state: Dictionary, dimensions: Vector2i = Vector2i(640, 360),
		target_id: String = "resident", events: Array[Dictionary] = []) -> Control:
	var viewport := SubViewport.new()
	viewport.size = dimensions
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var board := Board.new()
	board.size = Vector2(dimensions)
	var town := TownScene.instantiate()
	board.configure_source(_source["setup_snapshot"]["geometry_projection"], "npc.qinghe.a_he", {},
		town.resident_walk_paths(), _profiles["resident"])
	town.free()
	board.configure_response_participants(_source["setup_snapshot"]["participant_map"], _profiles)
	board.response_display_names = NAMES.duplicate()
	viewport.add_child(board)
	var view := View.new()
	view.board_title = Label.new()
	view.board_subtitle = Label.new()
	view.add_child(view.board_title)
	view.add_child(view.board_subtitle)
	view.canvas = board
	_views.append(view)
	board.present_walk_context(state["board"], {})
	board.present_height_facts(state["occupancy"], state["actors"])
	board.present_traversal_state(state, {})
	view.present_battle(state, target_id, {}, [], NAMES, "player")
	if not events.is_empty(): board.present_room_events(events)
	await get_tree().process_frame
	await get_tree().process_frame
	return board


func test_v3_uses_its_exact_tuple_and_copies_only_admitted_participant_profiles() -> void:
	if _source.is_empty() or not _source.get("ok", false): return
	var session := Session.new()
	assert_true(session.call("_supports_civilian_tuple", Source.SCENARIO_ID, Source.CONTENT_DIRECTORY, Source.RULESET_ID))
	assert_false(session.call("_supports_civilian_tuple", Source.SCENARIO_ID, Source.CONTENT_DIRECTORY, "rt.ruleset.local_civilian_v2"))
	var map: Dictionary = _source["setup_snapshot"]["participant_map"].duplicate(true)
	var profiles := _profiles.duplicate(true)
	session.configure_response_participants(map, profiles)
	map["officer"] = "npc.qinghe.a_he"
	profiles["officer"]["role_label"] = "forged"
	assert_eq(session.get("_response_participant_map"), _source["setup_snapshot"]["participant_map"])
	assert_eq(session.get("_response_profiles"), _profiles)
	session.free()


func test_actual_four_bodies_keep_identity_neutrality_and_explicit_officer_fallback() -> void:
	assert_true(_samples.has("opening"))
	if not _samples.has("opening"): return
	var before := var_to_bytes(_samples["opening"])
	var board := await _board(_samples["opening"])
	assert_eq(board.get("actor_facts").size(), 4, "no copied ambient or invented reinforcement body")
	var seen := {}
	for fact: Dictionary in board.response_actor_facts():
		seen[fact["actor_id"]] = true
		assert_eq(fact["source_id"], _source["setup_snapshot"]["participant_map"][fact["actor_id"]])
		assert_false(fact["hostile"], "enemy storage side does not imply an alarm or attack")
		assert_eq(fact["idle_fallback"], fact["actor_id"] == "officer")
		if fact["actor_id"] == "officer": assert_true(String(fact["text"]).ends_with("静帧替代"))
	assert_eq(seen.size(), 3)
	assert_eq(var_to_bytes(_samples["opening"]), before)


func test_real_first_offense_requests_the_checkpoint_barrier_but_ordinary_response_motion_does_not() -> void:
	assert_true(_samples.has_all(["prepared", "first_offense", "reporter_moving"]))
	if not _samples.has_all(["prepared", "first_offense", "reporter_moving"]): return
	var session := Session.new()
	session.content_directory = Source.CONTENT_DIRECTORY
	assert_true(session.call("_source_checkpoint_barrier_required", _samples["prepared"], _samples["first_offense"]))
	assert_false(session.call("_source_checkpoint_barrier_required", _samples["first_offense"], _samples["reporter_moving"]))
	assert_true(session.call("_has_civilian_offense", _samples["reporter_moving"]))
	assert_false(session.call("_has_civilian_offense", _samples["prepared"]))
	session.free()


func test_actual_report_counter_and_phase_drive_copy_and_freeze_when_paused() -> void:
	assert_true(_samples.has("reporting"))
	if not _samples.has("reporting"): return
	var state: Dictionary = _samples["reporting"]
	var before := var_to_bytes(state)
	var hud := Hud.new()
	hud.configure_response_participants(_source["setup_snapshot"]["participant_map"], _profiles)
	hud.present_room(state, "resident", false, "", NAMES)
	var running := hud.response_status_facts()
	assert_eq(running["phase"], "reporting")
	assert_true(String(running["text"]).contains("林晚报告中"))
	assert_eq(running["report_progress"], float(state["civil_response"]["report_progress_ticks"]) / state["civil_response"]["plan"]["report_ticks"])
	hud.present_room(state, "resident", true, "", NAMES)
	assert_eq(hud.response_status_facts(), running, "no rendering-time timer advances the report")
	assert_eq(var_to_bytes(state), before)
	hud.free()


func test_reporter_and_officer_route_cues_are_only_their_real_accepted_cardinal_edges() -> void:
	for actor_id: String in ["reporter", "officer"]:
		assert_true(_samples.has(actor_id + "_moving"))
		if not _samples.has(actor_id + "_moving"): return
		var state: Dictionary = _samples[actor_id + "_moving"]
		var before := var_to_bytes(state)
		var board := await _board(state)
		var found := false
		for edge: Dictionary in board.response_movement_facts():
			var actor: Dictionary = state["actors"][edge["actor_id"]]
			assert_true(actor["is_moving"])
			assert_eq(edge["from"], Vector2i(actor["move_from_x"], actor["move_from_y"]))
			assert_eq(edge["to"], Vector2i(actor["move_to_x"], actor["move_to_y"]))
			assert_eq(edge["finish_tick"], actor["move_finish_tick"])
			assert_eq(edge["source"], "accepted_movement_edge")
			if edge["actor_id"] == actor_id: found = true
		assert_true(found)
		assert_eq(var_to_bytes(state), before)


func test_actual_officer_engagement_and_profession_marker_follow_the_officer_not_victim_skin() -> void:
	assert_true(_samples.has_all(["engaged", "officer_windup"]))
	if not _samples.has_all(["engaged", "officer_windup"]): return
	var board := await _board(_samples["engaged"])
	for actor: Dictionary in board.response_actor_facts():
		if actor["actor_id"] == "officer":
			assert_true(actor["hostile"])
			assert_eq(actor["status"], "交战")
	var windup := await _board(_samples["officer_windup"])
	var cue: Dictionary = windup.profession_action_cue_facts("officer")
	assert_eq(cue.get("actor_id"), "officer")
	assert_eq(cue.get("skill_id"), _profiles["officer"]["skill_id"])
	assert_true(String(cue.get("text", "")).begins_with("擒拿"))
	assert_eq(windup.profession_action_cue_facts(), {}, "A-He does not acquire Lu's profession or telegraph")


func test_four_role_labels_and_stacked_player_cards_fit_without_covering_real_bodies() -> void:
	assert_true(_samples.has("reporting"))
	if not _samples.has("reporting"): return
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		var board := await _board(_samples["reporting"], dimensions)
		var stack: Dictionary = board.prepared_card_stack_facts()
		assert_true(stack["visible"])
		for label: Dictionary in board.response_label_facts():
			var rect: Rect2 = label["rect"]
			assert_true((board.board_projection_geometry()["play_safe_rect"] as Rect2).encloses(rect))
			assert_false(rect.intersects(stack["bounds"]), "name/status may not cover the player queue")
			for body: Dictionary in board.call("_depth_live_body_rects"):
				assert_false(rect.intersects(body["rect"]), "labels must preserve real body readout")
		var cards: Array = stack["cards"]
		assert_eq(cards.size(), _samples["reporting"]["actors"]["player"]["deck_state"]["prepared"].size())
		if cards.size() > 1:
			assert_true((cards[0]["rect"] as Rect2).intersects(cards[1]["rect"]), "compact overlapping stack, not a horizontal queue panel")


func _assert_response_rows_match_actual_state(board: Control, state: Dictionary,
		overlay: Dictionary, selected: String) -> void:
	var semantic := {}
	for actor: Dictionary in board.response_actor_facts():
		semantic[actor["actor_id"]] = actor
	var projected := {}
	for fact: Dictionary in board.get("actor_facts"):
		projected[fact["unit_id"]] = fact
	var seen := {}
	var badges := {}
	var rows: Array = overlay["rows"]
	assert_eq(rows.size(), 3, "the panel describes the three real admitted residents")
	for row: Dictionary in rows:
		var id := String(row["actor_id"])
		assert_true(semantic.has(id), "no invented person or player row enters the resident panel")
		if not semantic.has(id): continue
		assert_false(seen.has(id), "each admitted identity appears once")
		seen[id] = true
		var actor: Dictionary = state["actors"][id]
		assert_eq(row["source_id"], _source["setup_snapshot"]["participant_map"][id])
		assert_eq(row["name"], NAMES[id])
		assert_eq(row["badge"], String(NAMES[id]).right(1))
		assert_false(badges.has(row["badge"]), "these actual three identities have distinct body badges")
		badges[row["badge"]] = true
		assert_eq(row["status"], semantic[id]["status"])
		assert_eq(row["role"], _profiles[id]["role_label"])
		assert_eq(row["idle_fallback"], id == "officer", "only the actually missing gait is labelled in this cast")
		assert_eq(row["hp"], actor["stats"]["hp"])
		assert_eq(row["hp_max"], actor["stats"]["hp_max"])
		assert_eq(row["hostile"], semantic[id]["hostile"])
		assert_eq(row["selected"], id == selected)
		assert_eq(row["report_progress"], semantic[id]["report_progress"])
		var cue: Dictionary = board.profession_action_cue_facts(id)
		var action: Dictionary = row["action"]
		if not cue.is_empty():
			assert_eq(action["text"], cue["text"])
			assert_eq(action["phase"], cue["phase"])
			assert_eq(action["progress"], cue["progress"])
		elif String(actor["action_phase"]) in ["windup", "active", "recovery", "hard_cc"]:
			assert_false(action.is_empty(), "moving NPC phase copy into the panel must retain actual basic actions and control")
			if action.is_empty(): continue
			assert_eq(action["phase"], actor["action_phase"])
			if actor["action_phase"] == "hard_cc":
				assert_eq(action["text"], "受制")
				assert_eq(action["progress"], -1.0)
			else:
				assert_gte(float(action["progress"]), 0.0)
				assert_lte(float(action["progress"]), 1.0)
				var actual_name := String(projected[id].get("action_skill_name", ""))
				if not actual_name.is_empty():
					assert_true(String(action["text"]).begins_with(actual_name), "name comes from the current actual action, not the occupation")
		elif id == "reporter" and float(semantic[id]["report_progress"]) >= 0:
			assert_eq(action["text"], "报告中")
			assert_eq(action["phase"], "reporting")
			assert_eq(action["progress"], semantic[id]["report_progress"])
		else:
			assert_true(action.is_empty(), "an idle actor without a real report does not acquire a future action cue")
	assert_eq(seen.size(), 3)


func _assert_response_geometry_clear_for_sample(board: Control, overlay: Dictionary,
		state: Dictionary, sample_name: String) -> void:
	var viewport_rect := Rect2(Vector2.ZERO, board.size)
	var safe: Rect2 = board.board_projection_geometry()["play_safe_rect"]
	var bodies: Array = board.response_body_rects()
	assert_eq(bodies.size(), 4, sample_name + ": every actual visible body is reserved")
	var panel: Rect2 = overlay["panel_rect"]
	assert_true(viewport_rect.encloses(panel), sample_name + ": panel stays inside the viewport")
	var stack: Dictionary = board.prepared_card_stack_facts()
	var reserved: Array[Rect2] = [panel]
	if bool(stack["visible"]):
		reserved.append(stack["bounds"])
		assert_false(panel.intersects(stack["bounds"]), sample_name + ": panel clears the real prepared queue")
		var cards: Array = stack["cards"]
		assert_eq(cards.map(func(card: Dictionary) -> String: return card["instance_id"]),
			state["actors"]["player"]["deck_state"]["prepared"], "layout preserves the actual instance order")
		if cards.size() > 1:
			assert_true((cards[0]["rect"] as Rect2).intersects(cards[1]["rect"]), "the hero keeps a compact stack")
	for body: Dictionary in bodies:
		assert_true(state["actors"].has(body["actor_id"]))
		assert_false(panel.intersects(body["rect"]), sample_name + ": panel clears rendered body " + String(body["actor_id"]))
		if bool(stack["visible"]):
			assert_false((stack["bounds"] as Rect2).intersects(body["rect"]), sample_name + ": queue clears rendered bodies")
		reserved.append(body["rect"])
	for phase: Dictionary in board.depth_phase_label_facts():
		assert_eq(phase["actor_id"], "player", "NPC phase detail lives in its identity row, not a second overhead plaque")
		for obstacle: Rect2 in reserved:
			assert_false((phase["rect"] as Rect2).intersects(obstacle), sample_name + ": player phase clears panel, queue and bodies")
		reserved.append(phase["rect"])
	for contact: Dictionary in board.profession_contact_facts():
		for obstacle: Rect2 in reserved:
			assert_false((contact["rect"] as Rect2).intersects(obstacle), sample_name + ": contact cue clears panel, queue, bodies, phase and other contacts")
		reserved.append(contact["rect"])
	var labels: Array = board.response_label_facts()
	assert_eq(overlay["labels"], labels)
	assert_eq(labels.size(), 3, sample_name + ": all three active real residents retain an attached badge")
	var semantic := {}
	for fact: Dictionary in board.response_actor_facts(): semantic[fact["actor_id"]] = fact
	for label: Dictionary in labels:
		var rect: Rect2 = label["rect"]
		var id := String(label["actor_id"])
		assert_true(safe.encloses(rect), sample_name + ": attached badge stays in the play area")
		assert_true(rect.encloses(label["hp_rect"]), "the HP bar belongs to the one reserved badge unit")
		assert_eq(label["text"], String(NAMES[id]).right(1))
		assert_eq(label["full_text"], semantic[id]["text"], "compaction preserves the full status/fallback meaning")
		assert_eq(label["source_id"], semantic[id]["source_id"])
		assert_eq(label["idle_fallback"], semantic[id]["idle_fallback"])
		assert_eq(label["hp"], state["actors"][id]["stats"]["hp"])
		assert_eq(label["hp_max"], state["actors"][id]["stats"]["hp_max"])
		assert_eq(label["selected"], id == String(board.get("selected_target_id")))
		var text_width := FONT.get_string_size(label["text"], HORIZONTAL_ALIGNMENT_LEFT, -1, int(label["font_size"])).x
		assert_lte(text_width, rect.size.x, "the actual drawn glyph fits its compact unit")
		for obstacle: Rect2 in reserved:
			assert_false(rect.intersects(obstacle), sample_name + ": badge/HP clears bodies, queue, panel, phase, contact and other badges")
		reserved.append(rect)


func test_compact_response_layout_matches_actual_phases_and_moving_people_at_both_sizes() -> void:
	assert_true(_samples.has_all(READABILITY_SAMPLES), "real accepted steps must reach every layout sample")
	if not _samples.has_all(READABILITY_SAMPLES): return
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		for sample_name: String in READABILITY_SAMPLES:
			var state: Dictionary = _samples[sample_name]
			var before := var_to_bytes(state)
			var actual_events: Array[Dictionary] = []
			if sample_name == "contact": actual_events = _contact_events
			var board := await _board(state, dimensions, "officer", actual_events)
			var overlay: Dictionary = board.response_overlay_facts()
			assert_true(overlay.has("visible"))
			_assert_response_rows_match_actual_state(board, state, overlay, "officer")
			_assert_response_geometry_clear_for_sample(board, overlay, state, sample_name)
			assert_eq(board.response_overlay_facts(), overlay, "repeated queries keep stable local placement")
			assert_eq(var_to_bytes(state), before, "drawing and annotation queries do not mutate the accepted state")


func test_response_layout_resize_and_represent_preserve_state_and_detached_return_values() -> void:
	assert_true(_samples.has("officer_windup"))
	if not _samples.has("officer_windup"): return
	var state: Dictionary = _samples["officer_windup"]
	var before := var_to_bytes(state)
	var board := await _board(state, Vector2i(640, 360), "reporter")
	var overlay: Dictionary = board.response_overlay_facts()
	var expected := overlay.duplicate(true)
	var returned_rows: Array = overlay["rows"]
	var returned_labels: Array = overlay["labels"]
	returned_rows[0]["hp"] = -1
	returned_labels[0]["full_text"] = "changed local return value"
	assert_eq(board.response_overlay_facts(), expected, "returned layout dictionaries cannot rewrite the board source")
	var viewport := board.get_parent() as SubViewport
	viewport.size = Vector2i(1280, 720)
	board.size = Vector2(1280, 720)
	board.present_traversal_state(state, {})
	await get_tree().process_frame
	var resized: Dictionary = board.response_overlay_facts()
	_assert_response_rows_match_actual_state(board, state, resized, "reporter")
	_assert_response_geometry_clear_for_sample(board, resized, state, "resized actual Qinna windup")
	assert_eq(var_to_bytes(state), before, "resize and re-presentation remain local")


func test_hud_copies_actual_response_phase_fallback_and_selection_without_mutating_source() -> void:
	for sample_name: String in ["reporting", "officer_windup"]:
		assert_true(_samples.has(sample_name))
		if not _samples.has(sample_name): return
		var state: Dictionary = _samples[sample_name]
		var before := var_to_bytes(state)
		var board := await _board(state, Vector2i(1280, 720), "officer")
		var overlay: Dictionary = board.response_overlay_facts()
		_assert_response_rows_match_actual_state(board, state, overlay, "officer")
		var expected := overlay.duplicate(true)
		var hud := Hud.new()
		hud.configure_response_participants(_source["setup_snapshot"]["participant_map"], _profiles)
		hud.present_room(state, "officer", false, "", NAMES)
		hud.present_response_overlay(overlay)
		assert_eq(hud.response_overlay_facts(), expected)
		var caller_rows: Array = overlay["rows"]
		caller_rows[0]["name"] = "changed caller DTO"
		assert_eq(hud.response_overlay_facts(), expected, "HUD keeps a deep copy of the caller's overlay")
		var readback: Dictionary = hud.response_overlay_facts()
		for row: Dictionary in readback["rows"]:
			if not (row["action"] as Dictionary).is_empty():
				row["action"]["text"] = "changed nested action DTO"
		assert_eq(hud.response_overlay_facts(), expected, "the HUD's readback is detached too")
		hud.present_room(state, "officer", true, "", NAMES)
		assert_eq(hud.response_overlay_facts(), expected, "a pause redraw does not advance or invent phase progress")
		assert_eq(var_to_bytes(state), before)
		hud.free()


func test_response_phase_and_panel_use_current_state_before_the_next_draw() -> void:
	assert_true(_samples.has_all(["opening", "first_offense"]))
	if not _samples.has_all(["opening", "first_offense"]): return
	var board := await _board(_samples["opening"])
	var view := _views.back() as RtBoardView
	for sample_name: String in ["first_offense", "opening"]:
		var state: Dictionary = _samples[sample_name]
		var before := var_to_bytes(state)
		board.size = Vector2(1280, 720) if sample_name == "first_offense" else Vector2(640, 360)
		board.present_height_facts(state["occupancy"], state["actors"])
		board.present_traversal_state(state, {})
		view.present_battle(state, "resident", {}, [], NAMES, "player")
		# Deliberately no process_frame: this is the session's pre-draw boundary.
		var labels: Array = board.depth_phase_label_facts()
		var phase := String(state["actors"]["player"]["action_phase"])
		if phase in ["windup", "active", "recovery", "hard_cc"]:
			assert_eq(labels.size(), 1)
			if not labels.is_empty():
				assert_eq(labels[0]["text"], {"windup": "起手", "active": "出招", "recovery": "收势", "hard_cc": "受制"}[phase])
		else:
			assert_eq(labels.size(), 0, "an old draw phase cannot survive a new idle state")
		var overlay: Dictionary = board.response_overlay_facts()
		for label: Dictionary in labels:
			assert_false((overlay["panel_rect"] as Rect2).intersects(label["rect"]))
		assert_eq(var_to_bytes(state), before)


func test_actual_town_scenery_extends_view_without_adding_any_combat_cells() -> void:
	assert_true(_samples.has("prepared"))
	if not _samples.has("prepared"): return
	var state: Dictionary = _samples["prepared"]
	var before := var_to_bytes(state["board"])
	var board := await _board(state, Vector2i(1280, 720))
	var geometry: Dictionary = _source["setup_snapshot"]["geometry_projection"]
	var admitted := Rect2(geometry["origin"][0] * 16, geometry["origin"][1] * 16, geometry["width"] * 16, geometry["height"] * 16)
	var scenery: Rect2 = board.surrounding_source_rect()
	assert_gt(scenery.get_area(), admitted.get_area())
	assert_true(scenery.encloses(admitted))
	assert_true(Rect2(Vector2.ZERO, Layout.MAP_SIZE).encloses(scenery))
	assert_eq(board.get("board_width"), geometry["width"])
	assert_eq(board.get("board_height"), geometry["height"])
	assert_eq(var_to_bytes(state["board"]), before)


func test_town_pose_getter_remains_read_only_during_real_handoff_hold() -> void:
	if _world.is_empty(): return
	var town := TownScene.instantiate()
	add_child_autofree(town)
	town.set_context({"state": _world, "location_projection": Layout.location_projection()})
	var navigation: Dictionary = town.navigation_snapshot()
	assert_false(navigation.is_empty())
	if navigation.is_empty(): return
	var before := var_to_bytes(_world)
	var pose: Dictionary = town.current_civilian_act_bookmark()
	assert_false(pose.is_empty())
	town.begin_civilian_act_handoff("npc.qinghe.a_he")
	assert_eq(town.current_civilian_act_bookmark(), pose)
	assert_true(town.restore_civilian_act_bookmark(pose))
	assert_eq(town.current_civilian_act_bookmark(), pose)
	assert_eq(var_to_bytes(_world), before)
