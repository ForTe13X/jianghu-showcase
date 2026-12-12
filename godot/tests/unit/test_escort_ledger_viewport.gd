extends GutTest
## Presentation-only regression. Existing content supplies battle/actor facts;
## mathematical focus cases are not live-world or controller evidence.

const FollowViewport = preload("res://labs/combat_rt_lab/presentation/cardinal_follow_viewport.gd")
const LedgerBoard = preload("res://labs/combat_rt_lab/presentation/escort_ledger_board.gd")
const DepthBoard = preload("res://labs/combat_rt_lab/presentation/escort_depth_board.gd")
const DEPTH_SCENE = preload("res://labs/combat_rt_lab/demo/rt_escort_depth_detached.tscn")
const Hash = preload("res://core/state_hash.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const LedgerGeometry = preload("res://labs/skeleton_lab/locations/escort_ledger_geometry.gd")
const LedgerDraft = preload("res://game/battle/escort_ledger_world_draft.gd")
const LedgerWorld = preload("res://labs/skeleton_lab/game_state.gd")
const LedgerGear = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const LedgerTx = preload("res://game/battle/escort_ledger_transaction.gd")
const LedgerSession = preload("res://game/battle/escort_ledger_world_session.gd")

# Mathematical display fixture only: supplied rectangles are not actor cells,
# source admission or canonical bodies. Actual-world coverage is separate below.
class OverviewCornerFixture:
	extends "res://labs/combat_rt_lab/presentation/escort_ledger_board.gd"
	var supplied_bodies: Array[Dictionary] = []
	func _depth_live_body_rects() -> Array[Dictionary]:
		return supplied_bodies.duplicate(true)

var _viewport: SubViewport
var _session: RtBattleSession
var _board: Control
var _clip: Control


func after_each() -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
	await get_tree().process_frame


func test_follow_basis_roundtrips_actual_z_and_retains_cardinal_axes_at_both_sizes() -> void:
	for dimensions: Vector2 in [Vector2(640, 360), Vector2(1280, 720)]:
		var factor := dimensions.x / 640.0
		var safe := Rect2(Vector2(0, 56) * factor, Vector2(640, 272) * factor)
		var frame := FollowViewport.frame(dimensions, safe, Vector2i(24, 18), Vector2(12, 9), 128)
		assert_eq(frame["cell_size"], 44.0 * factor)
		assert_eq(frame["cell_depth"], 33.0 * factor)
		assert_eq(frame["height_rise"], 22.0 * factor)
		for cell: Vector2 in [Vector2(0, 0), Vector2(12.25, 9.5), Vector2(23, 17)]:
			for z: float in [0.0, 128.0, 256.0]:
				var projected := FollowViewport.project(frame, cell, z)
				assert_almost_eq(FollowViewport.unproject(frame, projected, z), cell, Vector2.ONE * 0.0001)
		var point := FollowViewport.project(frame, Vector2(12, 9), 128)
		assert_almost_eq(FollowViewport.project(frame, Vector2(13, 9), 128) - point,
			Vector2(44, 0) * factor, Vector2.ONE * 0.0001)
		assert_almost_eq(FollowViewport.project(frame, Vector2(12, 10), 128) - point,
			Vector2(0, 33) * factor, Vector2.ONE * 0.0001)
		assert_almost_eq(FollowViewport.project(frame, Vector2(12, 9), 256) - point,
			Vector2(0, -22) * factor, Vector2.ONE * 0.0001)
		var mark := FollowViewport.cell_mark(frame, Vector2(12, 9), 128)
		assert_almost_eq(mark[1] - mark[0], Vector2(31.68, 0) * factor, Vector2.ONE * 0.0001)
		assert_almost_eq(mark[2] - mark[1], Vector2(0, 23.76) * factor, Vector2.ONE * 0.0001)


func test_follow_clamps_real_floor_bounds_and_focus_uses_current_height_without_mutating_input() -> void:
	var heights: Array = []
	for y: int in range(18):
		var row: Array = []
		for x: int in range(24):
			row.append(1 if x >= 16 and y < 8 else 0)
		heights.append(row)
	var before := Hash.of(heights)
	var clip := Rect2(0, 0, 640, 272)
	for focus: Vector2 in [Vector2(0, 0), Vector2(12, 9), Vector2(23, 17)]:
		var frame := FollowViewport.frame(Vector2(640, 360), clip, Vector2i(24, 18), focus, 0, heights)
		assert_true(clip.has_point(frame["focus_point"]))
		var world: Rect2 = frame["world_bounds"]
		var rendered := Rect2(Vector2(frame["origin"]) + world.position, world.size)
		assert_true(rendered.encloses(clip), "clamping prevents unbounded travel beyond the authored floor plus headroom")
	var ground := FollowViewport.frame(Vector2(640, 360), clip, Vector2i(24, 18), Vector2(12, 9), 0, heights)
	var raised := FollowViewport.frame(Vector2(640, 360), clip, Vector2i(24, 18), Vector2(12, 9), 128, heights)
	assert_almost_eq(Vector2(raised["origin"]) - Vector2(ground["origin"]), Vector2(0, 22), Vector2.ONE * 0.0001)
	assert_eq(raised["focus_point"], ground["focus_point"], "H1 focus keeps the actual feet at the same safe anchor")
	assert_eq(Hash.of(heights), before)
	assert_false(FollowViewport.accepts_point(ground, Vector2(5, -1)))
	assert_false(FollowViewport.accepts_point(ground, Vector2(640, 100)))
	assert_true(FollowViewport.accepts_point(ground, Vector2(5, 5)))
	assert_eq(FollowViewport.frame(Vector2.ZERO, clip, Vector2i(24, 18), Vector2.ZERO, 0), {})


func test_passive_bearing_uses_only_selected_known_actor_and_old_depth_default_stays_wholefit() -> void:
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		var original := Hash.of(_session.state)
		var old := DepthBoard.new()
		old.size = Vector2(dimensions)
		old.board_width = 24
		old.board_height = 18
		var old_geometry: Dictionary = old.board_projection_geometry()
		assert_eq(old_geometry.get("camera_policy", ""), "")
		assert_lt(float(old_geometry["cell_size"]), 44.0 * float(dimensions.x) / 640.0)
		old.free()
		var live: Dictionary = _board.call("board_projection_geometry")
		assert_eq(live["camera_policy"], "cardinal_follow_v1")
		assert_eq(live["cell_size"], 44.0 * float(dimensions.x) / 640.0)
		_board.set("selected_target_id", "not_a_presented_actor")
		assert_false(bool((_board.call("target_bearing_facts") as Dictionary)["visible"]))
		var known: Array = _board.get("actor_facts")
		var map: Dictionary = _board.call("overview_facts")
		assert_eq((map["actors"] as Array).size(), known.size())
		for marker: Dictionary in map["actors"]:
			assert_true(_session.state["actors"].has(marker["actor_id"]))
		assert_eq(Hash.of(_session.state), original)


func test_authored_room_materials_and_prop_locations_do_not_infer_rules_from_art_or_cost() -> void:
	var model := LedgerGeometry.definition()
	var original := Hash.of(model)
	var board := LedgerBoard.new()
	board.configure_live_viewport(Rect2(0, 0, 640, 272), 44.0, Vector2(640, 360))
	board.present_board(model)
	board.present_walk_context(model, {})
	board.configure_room_presentation(model)
	assert_eq(board.surface_kind(Vector2i(2, 14)), "stone", "ordinary-cost court stone is explicit source art metadata")
	assert_eq(board.surface_kind(Vector2i(14, 12)), "mud")
	assert_eq(board.surface_kind(Vector2i(8, 8)), "wood")
	assert_false(board._is_wall_cell(Vector2i(6, 5)), "the source names the actual pillar")
	assert_false(board._is_wall_cell(Vector2i(3, 3)), "the new source names storage here, never the old room's pillar")
	assert_true(board._is_wall_cell(Vector2i(17, 6)))
	assert_eq((board.depth_solid_geometry(Vector2i(6, 5))["base"] as PackedVector2Array).size(), 4)
	assert_eq(Hash.of(model), original, "art projection neither rewrites source nor grants terrain costs")
	model["surface_rows"][14][2] = "mud"
	assert_eq(board.surface_kind(Vector2i(2, 14)), "stone", "the model is a detached display copy")
	board.free()


func test_live_board_clips_hud_picks_and_keeps_height_surface_actor_and_ray_basis_shared() -> void:
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		var original := Hash.of(_session.state)
		assert_true(_clip.clip_contents)
		assert_true(_board.clip_contents)
		for point: Vector2 in [Vector2(-1, 20), Vector2(20, -1), Vector2(_board.size.x, 20), Vector2(20, _board.size.y)]:
			assert_eq(_board.call("order_cell_at_local_point", point), Vector2i(-1, -1))
			assert_eq(_board.call("_actor_at_local_point", point), "")
		var pose: Dictionary = _board.call("depth_actor_pose", "player")
		var foot: Vector2 = _board.call("depth_project", pose["cell"], pose["z"])
		var cell := Vector2i(int(_session.state["actors"]["player"]["cell_x"]), int(_session.state["actors"]["player"]["cell_y"]))
		assert_eq(_board.call("order_cell_center_local", cell), foot)
		assert_eq(_board.call("order_cell_at_local_point", foot), cell)
		var geometry: Dictionary = _board.call("board_projection_geometry")
		var ray: Vector2 = _board.call("height_ray_point", pose["cell"], 96.0)
		assert_almost_eq(foot - ray, Vector2(0, 96.0 * float(geometry["height_rise"]) / 128.0), Vector2.ONE * 0.0001)
		assert_eq(_board.call("board_direction_screen", Vector2.RIGHT), Vector2.RIGHT)
		assert_eq(_board.call("board_direction_screen", Vector2.UP), Vector2.UP)
		assert_eq(Hash.of(_session.state), original)


func test_current_action_and_own_queue_are_queryable_before_draw_and_recreated_after_resize() -> void:
	await _mount(Vector2i(640, 360))
	var loaded: Variant = ContentLoader.load_directory("res://labs/combat_rt_lab/data/experiments/escort_midpoint_v1")
	assert_true(loaded is Dictionary)
	if not loaded is Dictionary:
		return
	var content: Dictionary = loaded.duplicate()
	var scenario_id := "rt.scenario.escort_midpoint_trial_v1"
	var scenario: Dictionary = (content["scenarios"][scenario_id] as RtScenarioDef).to_dict()
	# Factory-authored adjacent manual trial, never a live actor/state mutation.
	for unit: Dictionary in scenario["units"]:
		unit["control_mode"] = "manual"
		unit.erase("npc_role_profile")
		if unit["unit_id"] == "looter":
			unit["cell"] = [7, 7]
	var parsed := RtScenarioDef.from_dict(scenario, content["rulesets"], content["decks"])
	assert_not_null(parsed)
	if parsed == null:
		return
	content["scenarios"] = content["scenarios"].duplicate()
	content["scenarios"][scenario_id] = parsed
	var opening: Variant = Factory.begin(content, scenario_id, "rt.battle.ledger_viewport_test", 2813)
	assert_true(opening is Dictionary)
	if not opening is Dictionary:
		return
	var commands: Array = []
	for actor_id: String in opening["draft_pending_actors"]:
		var offered: Array = opening["actors"][actor_id]["deck_state"]["candidates"]
		commands.append(_command(opening, actor_id, "draft_commit", {"card_instance_ids": offered.slice(0, mini(3, offered.size()))}))
	var result := BattleStep.step(opening, commands)
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	if not bool(result.get("ok", false)):
		return
	var idle: Dictionary = result["state"]
	var action := BattleStep.step(idle, [_command(idle, "player", "basic_attack", {"target_id": "looter"})])
	assert_true(bool(action.get("ok", false)), str(action.get("diagnostics", [])))
	if not bool(action.get("ok", false)):
		return
	var active: Dictionary = action["state"]
	assert_eq(active["actors"]["player"]["action_phase"], "windup")
	var original := Hash.of(active)
	_present(active)
	var labels: Array = _board.call("depth_phase_label_facts")
	var player_labels: Array = labels.filter(func(label: Dictionary) -> bool: return label["actor_id"] == "player")
	assert_eq(player_labels.size(), 1)
	if not player_labels.is_empty():
		assert_true(String(player_labels[0]["text"]).begins_with("我·"))
	var queue: Dictionary = _board.call("prepared_card_stack_facts")
	assert_true(bool(queue["visible"]))
	var instances: Array = []
	for card: Dictionary in queue["cards"]:
		instances.append(card["instance_id"])
	assert_eq(instances, active["actors"]["player"]["deck_state"]["prepared"])
	var captured := Codec.capture_checkpoint(active)
	assert_true(bool(captured.get("ok", false)), str(captured.get("diagnostic", "")))
	if not bool(captured.get("ok", false)):
		return
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	var decoded := Codec.decode_checkpoint(payload, content)
	assert_true(bool(decoded.get("ok", false)), str(decoded.get("diagnostic", "")))
	if not bool(decoded.get("ok", false)):
		return
	_board.call("configure_live_viewport", Rect2(0, 0, 1280, 544), 44.0, Vector2(1280, 720))
	_present(decoded["state"])
	assert_eq((_board.call("board_projection_geometry") as Dictionary)["cell_size"], 88.0)
	var scaled_queue: Dictionary = _board.call("prepared_card_stack_facts")
	assert_almost_eq((scaled_queue["bounds"] as Rect2).size, (queue["bounds"] as Rect2).size * 2.0, Vector2.ONE * 0.001)
	_present(idle)
	assert_eq((_board.call("depth_phase_label_facts") as Array).size(), 0, "no draw-frame wait may retain a previous windup")
	assert_eq(Hash.of(active), original)


func test_own_queue_stays_above_hero_during_real_lightness_without_avoiding_transparent_self_quad() -> void:
	var loaded: Variant = ContentLoader.load_directory("res://labs/combat_rt_lab/data/experiments/escort_midpoint_v1")
	assert_true(loaded is Dictionary)
	if not loaded is Dictionary: return
	var content: Dictionary = loaded.duplicate()
	var scenario_id := "rt.scenario.escort_midpoint_trial_v1"
	var scenario: Dictionary = (content["scenarios"][scenario_id] as RtScenarioDef).to_dict()
	# Explicit factory-authored presentation fixture: two legal QG copies
	# plus one standard card guarantee a real three-card offer. No ownership proof.
	var cards: Array[Dictionary] = []
	for index: int in range(2):
		cards.append({"instance_id": "queue_anchor_qg_%d" % index, "skill_id": "rt.skill.escort_zhuifeng_trial_v1"})
	cards.append({"instance_id": "queue_anchor_attack", "skill_id": "rt.skill.world_candidate_hengsao_qianjun"})
	var deck := RtDeckDef.from_dict({"schema_version": 2, "id": "rt.deck.ledger_queue_anchor_trial_v1",
		"ruleset_id": scenario["ruleset_id"], "cards": cards}, content["rulesets"], content["skills"])
	assert_not_null(deck)
	if deck == null: return
	content["decks"] = content["decks"].duplicate()
	content["decks"][deck.id] = deck
	for unit: Dictionary in scenario["units"]:
		unit["control_mode"] = "manual"
		unit.erase("npc_role_profile")
		if unit["unit_id"] == "player":
			unit["cell"] = [8, 5]
			unit["deck_id"] = deck.id
		elif unit["unit_id"] == "looter": unit["cell"] = [7, 5]
	var parsed := RtScenarioDef.from_dict(scenario, content["rulesets"], content["decks"])
	assert_not_null(parsed)
	if parsed == null: return
	content["scenarios"] = content["scenarios"].duplicate()
	content["scenarios"][scenario_id] = parsed
	var state: Variant = Factory.begin(content, scenario_id, "rt.battle.ledger_queue_anchor_test", 2813)
	assert_true(state is Dictionary)
	if not state is Dictionary: return
	var commits: Array = []
	for actor_id: String in state["draft_pending_actors"]:
		var offered: Array = state["actors"][actor_id]["deck_state"]["candidates"]
		var selected: Array = offered.slice(0, mini(3, offered.size()))
		if actor_id == "player":
			selected = []
			for instance: String in offered:
				if state["actors"][actor_id]["deck_state"]["skill_by_instance"][instance] == "rt.skill.escort_zhuifeng_trial_v1": selected.append(instance)
			for instance: String in offered:
				if state["actors"][actor_id]["deck_state"]["skill_by_instance"][instance] != "rt.skill.escort_zhuifeng_trial_v1": selected.append(instance)
		commits.append(_command(state, actor_id, "draft_commit", {"card_instance_ids": selected}))
	var drafted := BattleStep.step(state, commits)
	assert_true(bool(drafted.get("ok", false)), str(drafted.get("diagnostics", [])))
	if not bool(drafted.get("ok", false)): return
	state = drafted["state"]
	var prepared: Array = state["actors"]["player"]["deck_state"]["prepared"]
	assert_eq(prepared.size(), 3)
	if prepared.size() != 3: return
	var started := BattleStep.step(state, [_command(state, "player", "play_prepared",
		{"card_instance_id": prepared[0], "link_id": "escort_drain_east_v1"})])
	assert_true(bool(started.get("ok", false)), str(started.get("diagnostics", [])))
	if not bool(started.get("ok", false)): return
	state = started["state"]
	var samples: Dictionary = {}
	for index: int in range(120):
		var phase: String = state["actors"]["player"]["lightness_phase"]
		if phase in ["startup", "air", "recovery"] and not samples.has(phase): samples[phase] = state.duplicate(true)
		if samples.size() == 3: break
		var advanced := BattleStep.step(state, [])
		assert_true(bool(advanced.get("ok", false)), str(advanced.get("diagnostics", [])))
		if not bool(advanced.get("ok", false)): return
		state = advanced["state"]
	assert_eq(samples.size(), 3, "accepted Step execution must supply all three actual lightness phases")
	if samples.size() != 3: return
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		for phase: String in ["startup", "air", "recovery"]:
			var sample: Dictionary = samples[phase]
			var original := Hash.of(sample)
			_present(sample)
			var queue: Dictionary = _board.call("prepared_card_stack_facts")
			assert_true(bool(queue.get("visible", false)), phase)
			if not bool(queue.get("visible", false)): return
			var bounds: Rect2 = queue["bounds"]
			var foot: Vector2 = queue["foot"]
			var factor := float(dimensions.x) / 640.0
			assert_almost_eq(float(queue["horizontal_shift"]), 0.0, 0.001, "own transparent quad must not displace " + phase)
			assert_almost_eq((queue["cards"][0]["rect"] as Rect2).get_center().x, foot.x, 0.001)
			var sprite_size: Vector2 = _board.call("_room_character_size")
			assert_lte(bounds.end.y, foot.y - sprite_size.y - 8.0 * factor, "queue remains above its rendered hero")
			var actual_order: Array = []
			for card: Dictionary in queue["cards"]: actual_order.append(card["instance_id"])
			assert_eq(actual_order, sample["actors"]["player"]["deck_state"]["prepared"])
			for body: Dictionary in _board.call("_depth_live_body_rects"):
				if body["actor_id"] != "player": assert_false(bounds.grow(2 * factor).intersects(body["rect"]), "other actual bodies remain protected")
			var overview: Dictionary = _board.call("overview_facts")
			if bool(overview.get("visible", false)): assert_false(bounds.grow(2 * factor).intersects(overview["rect"]))
			assert_true(Rect2(Vector2.ZERO, _board.size).grow(-4 * factor).encloses(bounds))
			assert_eq(Hash.of(sample), original, "presentation must not move actors, reorder cards or mutate the accepted phase")


func test_compact_draft_details_keyboard_input_preserves_order_and_confirmed_proposal() -> void:
	# Actual factory offers, local view input only. This is not world ownership,
	# physical-controller or a new accepted combat-command trace.
	var content: Variant = ContentLoader.load_directory("res://labs/combat_rt_lab/data/rt_escort_ledger_source_v1")
	assert_true(content is Dictionary)
	if not content is Dictionary: return
	var initial: Variant = Factory.begin(content, "rt.scenario.escort_ledger_source_v1", "rt.battle.compact_draft_view", 2813)
	assert_true(initial is Dictionary)
	if not initial is Dictionary: return
	var state: Dictionary = initial
	var before := Hash.of(state)
	var deck: Dictionary = state["actors"]["player"]["deck_state"]
	assert_false(deck["candidates"].is_empty())
	if deck["candidates"].is_empty(): return
	_viewport = SubViewport.new()
	_viewport.size = Vector2i(640, 360)
	add_child(_viewport)
	var panel := LedgerDraft.new()
	_viewport.add_child(panel)
	panel.position = Vector2(12, 50)
	panel.size = Vector2(188, 0)
	panel.present_candidates(deck["candidates"], deck["skill_by_instance"], state["skills"], 60, 60)
	await get_tree().process_frame
	assert_gte(deck["candidates"].size(), 2)
	if deck["candidates"].size() < 2: return
	var hovered := String(deck["candidates"][1])
	var hover_button := panel.candidate_control(hovered, "toggle") as Button
	var motion := InputEventMouseMotion.new()
	motion.position = (hover_button.get_global_transform_with_canvas() * Rect2(Vector2.ZERO, hover_button.size)).get_center()
	_viewport.push_input(motion, true)
	await get_tree().process_frame
	await get_tree().process_frame
	assert_eq(panel.get("_focused_instance"), hovered, "ordinary pointer hover owns the single fixed detail area")
	assert_eq((panel.get("_preview_name") as Label).text, state["skills"][deck["skill_by_instance"][hovered]]["display_name"])
	assert_not_null((panel.get("_focus_icon") as TextureRect).texture)
	assert_eq(Array(panel.selected_instances), [], "hover is not selection")
	assert_eq(Hash.of(state), before)
	for instance: String in deck["candidates"]:
		var candidate := panel.candidate_control(instance, "toggle") as Button
		assert_eq(candidate.text, "", "compact candidates use icons rather than repeated prose")
		assert_eq(candidate.tooltip_text, "", "no floating tooltip may cover the real board")
	var offered := String(deck["candidates"][0])
	panel.candidate_control(offered, "toggle").grab_focus()
	await _draft_key(KEY_RIGHT)
	var focused := String(deck["candidates"][1])
	assert_eq(panel.get("_focused_instance"), focused, "directional focus updates the same fixed detail area")
	assert_eq((panel.get("_preview_name") as Label).text, state["skills"][deck["skill_by_instance"][focused]]["display_name"])
	assert_eq(Array(panel.selected_instances), [])
	assert_eq(Hash.of(state), before, "focus cannot spend, shuffle or commit")
	panel.candidate_control(offered, "toggle").grab_focus()
	await _draft_key(KEY_ENTER)
	assert_eq(Array(panel.selected_instances), [offered])
	var proposed := Array(panel.selected_instances).duplicate()
	assert_false(panel.get("_parameter_copy").visible)
	assert_string_contains(panel.get("_preview_detail").text, "耗气")
	assert_false(panel.get("_preview_detail").text.contains("配置相位"))
	var confirm: Button = panel.get("_confirm")
	var details: Button = panel.get("_parameter_button")
	panel.candidate_control(offered, "toggle").grab_focus()
	await _draft_key(KEY_UP)
	assert_eq(_viewport.gui_get_focus_owner(), details, "secondary details is reachable above the offer grid")
	await _draft_key(KEY_ENTER)
	assert_true(panel.get("_parameter_copy").visible)
	assert_string_contains(panel.get("_parameter_copy").text, "配置相位")
	assert_eq(Array(panel.selected_instances), proposed, "disclosure must not alter selection or order")
	assert_eq(panel.candidate_instances, deck["candidates"])
	assert_true(Rect2(Vector2.ZERO, Vector2(_viewport.size)).encloses(confirm.get_global_rect()))
	assert_true(Rect2(panel.position, panel.size).encloses(confirm.get_global_rect()), "confirm belongs to the compact panel, not a detached overlay")
	await _draft_key(KEY_ENTER)
	assert_false(panel.get("_parameter_copy").visible)
	var submissions: Array = []
	panel.confirmation_requested.connect(func(ids: Array) -> void: submissions.append(ids.duplicate()))
	confirm.grab_focus()
	await _draft_key(KEY_ENTER)
	assert_eq(submissions, [proposed], "ordinary confirm submits the unchanged ordered proposal")
	assert_eq(Hash.of(state), before, "local disclosure cannot commit a draft, spend Qi or change RNG")


func test_overview_yields_to_actual_world_crossbow_and_all_busy_corners_without_mutation() -> void:
	# Same declared arranged tile as the world-session fixture; all following
	# anchors/participants come from public room edges and Source/Tx preparation.
	var upgraded := LedgerWorld.plan_upgrade_rich_build(LedgerWorld.new_game(91), LedgerGear.load_v2())
	assert_true(bool(upgraded.get("ok", false)), str(upgraded.get("diagnostic", "")))
	if not upgraded.get("ok", false): return
	var world: Dictionary = Reducer.apply(upgraded["candidate_state"], [WorldDelta.from_dict({
		"target_path": "player_tile", "op": "set", "value": LedgerGeometry.TILE_ID,
		"source_system": "test", "reason": "arranged_overview_source_tile"})])
	var entered := LedgerWorld.plan_enter_escort_ledger(world, LedgerGeometry.definition())
	assert_true(bool(entered.get("ok", false)))
	if not entered.get("ok", false): return
	world = entered["candidate_state"]
	for direction: Array in [[1, 0], [0, -1], [0, -1], [0, -1], [0, -1], [0, -1], [0, -1]]:
		var walked := LedgerWorld.plan_step_escort_ledger(world, direction,
			LedgerWorld.escort_ledger_visit(world)["cell"], LedgerGeometry.definition())
		assert_true(bool(walked.get("ok", false)), str(walked.get("diagnostic", "")))
		if not walked.get("ok", false): return
		world = walked["candidate_state"]
	var begun := LedgerTx.begin(world, "saber")
	assert_true(bool(begun.get("ok", false)), str(begun.get("diagnostic", "")))
	if not begun.get("ok", false): return
	var prepared := LedgerTx.prepare(begun["candidate_state"])
	assert_true(bool(prepared.get("ok", false)), str(prepared.get("diagnostic", "")))
	if not prepared.get("ok", false): return
	var opening: Dictionary = prepared["state"]
	assert_eq([opening["actors"]["player"]["cell_x"], opening["actors"]["player"]["cell_y"]], [12, 10])
	var world_before := Hash.of(world)
	var opening_before := Hash.of(opening)
	var commits: Array = []
	for actor_id: String in opening["draft_pending_actors"]:
		var offered: Array = opening["actors"][actor_id]["deck_state"]["candidates"]
		commits.append(_command(opening, actor_id, "draft_commit", {"card_instance_ids": offered.slice(0, mini(3, offered.size()))}))
	var drafted := BattleStep.step(opening, commits)
	assert_true(bool(drafted.get("ok", false)), str(drafted.get("diagnostics", [])))
	if not drafted.get("ok", false): return
	var observed: Dictionary = drafted["state"]
	# Retained native20 row1162 has actual crossbow18,6 after walking from20,6.
	# Obtain that position through accepted source policy steps, never pose edits.
	for index: int in range(120):
		var crossbow: Dictionary = observed["actors"]["crossbow"]
		if [crossbow["cell_x"], crossbow["cell_y"]] == [18, 6] and not bool(crossbow.get("is_moving", false)): break
		var advanced := BattleStep.step(observed, [])
		assert_true(bool(advanced.get("ok", false)), str(advanced.get("diagnostics", [])))
		if not advanced.get("ok", false): return
		observed = advanced["state"]
	assert_eq([observed["actors"]["crossbow"]["cell_x"], observed["actors"]["crossbow"]["cell_y"]], [18, 6])
	assert_false(bool(observed["actors"]["crossbow"].get("is_moving", false)))
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		# This old detached scene supplies public facts only; its stale trial
		# height rows must not render the new24x18 room. The sibling ledger
		# board remains visible and renders the actual geometry under test.
		_session.hide()
		var factor := float(dimensions.x) / 640.0
		var safe: Rect2 = LedgerSession.viewport_rect(Vector2(dimensions))
		assert_eq(safe.size.y, 292.0 * factor, "use actual36/32 world rails, not the old272px mathematical mount")
		_clip.position = safe.position
		_clip.size = safe.size
		_board.call("configure_live_viewport", Rect2(Vector2.ZERO, safe.size), 44.0, Vector2(dimensions))
		_board.call("configure_room_presentation", LedgerGeometry.definition())
		var map_size := Vector2(84, 63) * factor
		var old_top_right := Rect2(Vector2(_board.size.x - map_size.x - 6 * factor, 6 * factor), map_size)
		for sample: Dictionary in [opening, observed]:
			var before := Hash.of(sample)
			_present(sample)
			_board.set("selected_target_id", "crossbow")
			var overview: Dictionary = _board.call("overview_facts")
			assert_true(bool(overview.get("visible", false)))
			if not overview.get("visible", false): return
			assert_eq((overview["rect"] as Rect2).size, map_size)
			assert_true(Rect2(Vector2.ZERO, _board.size).encloses(overview["rect"]))
			for body: Dictionary in _board.call("_depth_live_body_rects"):
				var bounds: Rect2 = body["rect"]
				assert_false((overview["rect"] as Rect2).intersects(bounds.grow_individual(3 * factor, 12 * factor, 3 * factor, 3 * factor)), "optional map never covers an actual body/HP reserve")
				if sample == observed and body["actor_id"] == "crossbow":
					assert_true(old_top_right.intersects(bounds), "the prior fixed corner must reproduce the native body occlusion")
			if sample == observed: assert_ne(overview["rect"], old_top_right)
			var stack: Dictionary = _board.call("prepared_card_stack_facts")
			if bool(stack.get("visible", false)):
				assert_false((stack["bounds"] as Rect2).grow(2 * factor).intersects(overview["rect"]), "cue placement still avoids the selected inset without recursion")
			assert_eq(_board.call("overview_facts"), overview, "same accepted facts choose the same corner before redraw")
			assert_eq(Hash.of(sample), before)
		var fixture := OverviewCornerFixture.new()
		fixture.configure_live_viewport(Rect2(Vector2.ZERO, safe.size), 44.0, Vector2(dimensions))
		fixture.present_battle(24, 18, opening["board"]["terrain"], _board.get("actor_facts"), "crossbow")
		fixture.present_walk_context(opening["board"], {})
		fixture.present_traversal_state(opening, {})
		var corners: Array[Rect2] = [old_top_right, Rect2(Vector2(6, 6) * factor, map_size),
			Rect2(Vector2(safe.size.x - map_size.x - 6 * factor, safe.size.y - map_size.y - 6 * factor), map_size),
			Rect2(Vector2(6 * factor, safe.size.y - map_size.y - 6 * factor), map_size)]
		var bearing: Dictionary = fixture.target_bearing_facts()
		assert_true(bool(bearing.get("visible", false)), "the actual opening crossbow is beyond the local view")
		for index: int in range(4):
			assert_eq(fixture.overview_facts()["rect"], corners[index], "TR/TL/BR/BL priority is deterministic")
			fixture.supplied_bodies.append({"actor_id": "mathematical_corner_%d" % index, "rect": corners[index]})
		assert_false(bool(fixture.overview_facts()["visible"]), "all occupied corners hide only this optional overlay")
		assert_eq(fixture.target_bearing_facts(), bearing, "map fallback never removes the existing offscreen target bearing")
		fixture.free()
	assert_eq(Hash.of(opening), opening_before)
	assert_eq(Hash.of(world), world_before)


func _draft_key(key: Key) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventKey.new()
		event.keycode = key
		event.pressed = pressed
		_viewport.push_input(event, true)
		await get_tree().process_frame


func _mount(dimensions: Vector2i) -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
		await get_tree().process_frame
	_viewport = SubViewport.new()
	_viewport.size = dimensions
	_viewport.disable_3d = true
	add_child(_viewport)
	_session = DEPTH_SCENE.instantiate() as RtBattleSession
	_viewport.add_child(_session)
	_session.set_process(false)
	_session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	var factor := float(dimensions.x) / 640.0
	_clip = Control.new()
	_clip.position = Vector2(0, 56) * factor
	_clip.size = Vector2(640, 272) * factor
	_clip.clip_contents = true
	_clip.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_viewport.add_child(_clip)
	_board = LedgerBoard.new()
	_clip.add_child(_board)
	_board.call("configure_live_viewport", Rect2(Vector2.ZERO, _clip.size), 44.0, Vector2(dimensions))
	_present(_session.state)


func _present(state: Dictionary) -> void:
	# The existing public presenter derives public actor/ray facts; the new
	# camera receives those same facts instead of inventing a parallel actor DTO.
	_session.board_view.present_battle(state, "looter")
	var source: RtBoardCanvas = _session.board_view.canvas
	_board.call("present_battle", source.board_width, source.board_height, source.terrain_rows,
		source.actor_facts, source.selected_target_id, source.projectile_facts, source.impact_facts,
		source.combat_tick, source.scenario_objective)
	_board.call("present_walk_context", state["board"], {})
	_board.call("present_traversal_state", state, {})


func _command(state: Dictionary, actor_id: String, kind: String, data: Dictionary) -> Dictionary:
	var seq := int(state["actors"][actor_id]["last_command_seq"]) + 1
	return {"schema_version": 3, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]), "seq": seq,
		"request_id": "ledger_%s_%d" % [actor_id, seq], "actor_id": actor_id,
		"kind": kind, "source": "manual", "payload": data}
