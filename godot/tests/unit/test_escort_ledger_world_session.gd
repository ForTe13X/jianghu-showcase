extends GutTest
## Materialized real source and accepted commands exercise local presentation.
## Arranged tile is a unit fixture; no Main input, controller or pixel claim.

const SessionScene = preload("res://game/battle/escort_ledger_world_session.tscn")
const Session = preload("res://game/battle/escort_ledger_world_session.gd")
const Hud = preload("res://game/battle/escort_ledger_world_hud.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Geometry = preload("res://labs/skeleton_lab/locations/escort_ledger_geometry.gd")
const Protocol = preload("res://game/battle/escort_ledger_battle_protocol.gd")
const Tx = preload("res://game/battle/escort_ledger_transaction.gd")
const RichCatalog = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const Hash = preload("res://core/state_hash.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const TechniqueIcons = preload("res://labs/combat_rt_lab/presentation/escort_technique_icons.gd")
var _pending_world: Dictionary = {}
var _prepared: Dictionary = {}
var _host_world: Dictionary = {}
var _viewport: SubViewport
var _host: Control
var _session: RtBattleSession
var _checkpoint_ok := true
var _menu_requests := 0


func before_all() -> void:
	var world := World.new_game(91)
	var rich := World.plan_upgrade_rich_build(world, RichCatalog.load_v2())
	assert_true(rich.get("ok", false), str(rich.get("diagnostic")))
	if not rich.get("ok", false): return
	world = rich["candidate_state"]
	var placed := WorldDelta.from_dict({"target_path": "player_tile", "op": "set", "value": Geometry.TILE_ID,
		"source_system": "test", "reason": "arranged_ledger_presentation_tile"})
	world = Reducer.apply(world, [placed])
	var entered := World.plan_enter_escort_ledger(world, Geometry.definition())
	assert_true(entered.get("ok", false), str(entered.get("diagnostic")))
	if not entered.get("ok", false): return
	world = entered["candidate_state"]
	# Real public edges reach the actual saber, with neither NPC nor player pose
	# overwritten. This straight corridor is authored and two cells wide.
	for direction: Array in [[1, 0], [0, -1], [0, -1], [0, -1], [0, -1], [0, -1], [0, -1]]:
		var from: Array = World.escort_ledger_visit(world)["cell"]
		var walked := World.plan_step_escort_ledger(world, direction, from, Geometry.definition())
		assert_true(walked.get("ok", false), str(walked.get("diagnostic")))
		if not walked.get("ok", false): return
		world = walked["candidate_state"]
	var begun := Tx.begin(world, "saber")
	assert_true(begun.get("ok", false), str(begun.get("diagnostic")))
	if not begun.get("ok", false): return
	_pending_world = begun["candidate_state"]
	_prepared = Tx.prepare(_pending_world)
	assert_true(_prepared.get("ok", false), str(_prepared.get("diagnostic")))


func after_each() -> void:
	if is_instance_valid(_viewport): _viewport.queue_free()
	await get_tree().process_frame
	_viewport = null
	_host = null
	_session = null


func _entry() -> Dictionary:
	var active: Dictionary = _pending_world[World.ACTIVE_BATTLE_KEY]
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


func _mount(dimensions: Vector2i) -> void:
	_checkpoint_ok = true
	_menu_requests = 0
	_host_world = _pending_world.duplicate(true)
	_viewport = SubViewport.new()
	_viewport.size = dimensions
	_viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_viewport)
	_host = Control.new()
	_viewport.add_child(_host)
	_host.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_session = SessionScene.instantiate()
	_session.configure_materialized_pending_entry(_entry(), _prepared["content"], _checkpoint)
	_session.connect("pending_menu_requested", func() -> void: _menu_requests += 1)
	_host.add_child(_session)
	_session.set_physics_process(false)
	await get_tree().process_frame
	assert_false(_session.state.is_empty())
	assert_false(_session.get("_checkpoint_failed"), "mount checkpoint uses the actual owning Tx planner")


func test_host_guard_accepts_only_exact_materialized_new_source_and_never_a_trial_tuple() -> void:
	assert_false(_prepared.is_empty())
	if _prepared.is_empty(): return
	var source_hash := Hash.of(_pending_world)
	var content_hash := String(_prepared["content"]["content_hash"])
	assert_eq(Session.host_entry_diagnostic(_entry(), _prepared["content"]), "")
	for mutation: Dictionary in [{"content_directory": "res://labs/combat_rt_lab/data/experiments/escort_midpoint_v1"},
		{"scenario_id": "rt.scenario.escort_midpoint_trial_v1"}, {"player_actor_id": "saber"},
		{"battle_id": "rt.battle.detached_preview"}, {"content_hash": "0".repeat(64)}]:
		var entry := _entry()
		entry.merge(mutation, true)
		assert_ne(Session.host_entry_diagnostic(entry, _prepared["content"]), "")
	assert_ne(Session.host_entry_diagnostic({}, {}), "")
	assert_eq(Hash.of(_pending_world), source_hash)
	assert_eq(_prepared["content"]["content_hash"], content_hash)


func test_unhosted_scene_refuses_before_factory_or_tick_driver_can_start() -> void:
	var world_before := Hash.of(_pending_world)
	_viewport = SubViewport.new()
	_viewport.size = Vector2i(640, 360)
	add_child(_viewport)
	_session = SessionScene.instantiate()
	_viewport.add_child(_session)
	await get_tree().process_frame
	assert_eq(_session.state, {})
	assert_false(_session.is_physics_processing())
	assert_false(_session.is_processing_input())
	assert_true(_session.status_label.text.contains("host's materialized source entry"))
	assert_eq(Hash.of(_pending_world), world_before)


func test_actual_owned_offer_icons_hover_and_focus_share_one_detail_without_selecting_or_committing() -> void:
	await _mount(Vector2i(640, 360))
	if _session.state.is_empty(): return
	for frame: int in range(3): await get_tree().process_frame
	var draft: Control = _session.draft_panel
	var deck: Dictionary = _session.state["actors"]["player"]["deck_state"]
	var offered: Array = deck["candidates"].duplicate()
	assert_false(offered.is_empty())
	var frozen := {"battle": Hash.of(_session.state), "world": Hash.of(_host_world),
		"record": Hash.of(_session.replay_transcript), "offers": offered.duplicate()}
	# All currently owned source skills need real faces, even if this shuffle
	# did not offer every skill. No extra card or fixture is inserted.
	for skill_id: String in deck["skill_by_instance"].values():
		assert_not_null(TechniqueIcons.texture_for_skill(skill_id), "owned source icon: " + skill_id)
	var offers_control := draft.get("_offer_row") as Control
	var fixed_offer_rect := offers_control.get_global_rect()
	for instance: String in offered:
		var button := draft.call("candidate_control", instance, "toggle") as Button
		var motion := InputEventMouseMotion.new()
		motion.position = (button.get_global_transform_with_canvas() * Rect2(Vector2.ZERO, button.size)).get_center()
		_viewport.push_input(motion, true)
		await get_tree().process_frame
		var skill_id := String(deck["skill_by_instance"][instance])
		var definition: Dictionary = draft.get("skills")[skill_id]
		assert_eq(draft.get("_focused_instance"), instance, "actual hovered instance owns the fixed detail")
		assert_eq((draft.get("_preview_name") as Label).text, definition["display_name"])
		assert_eq((draft.get("_focus_icon") as TextureRect).texture, TechniqueIcons.texture_for_skill(skill_id))
		assert_eq(button.text, "", "candidate face is a small icon, not duplicated detail text")
		assert_eq(button.tooltip_text, "", "compact detail never becomes a floating board tooltip")
		button.grab_focus()
		await get_tree().process_frame
		assert_eq(draft.get("_focused_instance"), instance, "controller/keyboard focus uses the same detail owner")
		assert_eq(offers_control.get_global_rect(), fixed_offer_rect, "hover does not move the candidate grid")
		assert_eq(draft.get("selected_instances"), [])
		assert_eq({"battle": Hash.of(_session.state), "world": Hash.of(_host_world),
			"record": Hash.of(_session.replay_transcript), "offers": draft.get("candidate_instances")}, frozen)
	assert_engine_error_count(0)


func test_mounted_source_uses_true_clip_follow_viewport_and_resize_preserves_state_and_checkpoint() -> void:
	await _mount(Vector2i(1280, 720))
	if _session.state.is_empty(): return
	var before := Hash.of(_session.state)
	var saved := Hash.of(_host_world)
	var canvas: Control = _session.board_view.canvas
	var clip := canvas.get_parent() as Control
	assert_true(clip.clip_contents)
	assert_eq(clip.name, &"LedgerBattleViewport")
	assert_false(_session.board_view.visible)
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		_viewport.size = dimensions
		await get_tree().process_frame
		_session.call("_refresh")
		await get_tree().process_frame
		await get_tree().process_frame
		assert_eq((_session.draft_panel.get("_title") as Label).text, "理招",
			"the world-source draft keeps its identity after actual refresh and resize")
		assert_eq(_session.size, Vector2(dimensions), "the actual full-rect parent supplies the viewport layout")
		var safe := Session.viewport_rect(Vector2(dimensions))
		var chip_layout: Dictionary = _session.call("chip_draft_layout", Vector2(dimensions), safe)
		var board_rect: Rect2 = chip_layout["board_rect"]
		assert_eq(clip.position, board_rect.position)
		assert_eq(clip.size, board_rect.size)
		assert_eq(canvas.position, Vector2.ZERO)
		assert_eq(canvas.size, board_rect.size)
		var layout := Hud.layout_facts(Vector2(dimensions))
		var factor := float(dimensions.x) / 640.0
		assert_gte(safe.size.y, 290.0 * factor, "compact rails restore meaningful floor area without shrinking its44px basis")
		var footer: Rect2 = layout["footer_rect"]
		var draft: Control = _session.draft_panel
		assert_eq(draft.scale, Vector2.ONE * factor, "draft uses the same logical scale at640 and1280")
		assert_true(safe.encloses(Rect2(draft.position, draft.size * draft.scale)), "actual minimum-height draft stays inside the board rails")
		assert_false(board_rect.intersects(Rect2(draft.position, draft.size * draft.scale)), "real scene viewport excludes the complete draft column")
		assert_gte(board_rect.size.x, 440.0 * factor, "the battle retains most of the physical screen")
		assert_lte(draft.size.x, 188.0, "compact chip hierarchy cannot return to the full-width overlay")
		assert_eq((draft.get("_offer_row") as GridContainer).columns, 3)
		assert_almost_eq(draft.size.y, draft.get_combined_minimum_size().y, 0.01, "no fixed218px empty draft height")
		# Exercise the actual scoped details control through viewport GUI input.
		# Its visible minimum and center must settle without changing the offer,
		# selected order, accepted session or saved checkpoint.
		var details := draft.get("_parameter_button") as Button
		var parameters := draft.get("_parameter_copy") as Label
		var selected_before: Array = draft.get("selected_instances").duplicate()
		for expanded: bool in [true, false]:
			var point := (details.get_global_transform_with_canvas() * Rect2(Vector2.ZERO, details.size)).get_center()
			var press := InputEventMouseButton.new()
			press.button_index = MOUSE_BUTTON_LEFT
			press.position = point
			press.pressed = true
			_viewport.push_input(press, true)
			var release := InputEventMouseButton.new()
			release.button_index = MOUSE_BUTTON_LEFT
			release.position = point
			_viewport.push_input(release, true)
			await get_tree().process_frame
			await get_tree().process_frame
			assert_eq(parameters.visible, expanded)
			assert_true(safe.encloses(Rect2(draft.position, draft.size * draft.scale)),
				"expanded/collapsed actual draft fits between rails; expanded=%s panel=%s minimum=%s parameters=%s safe=%s" % [
					expanded, Rect2(draft.position, draft.size * draft.scale), draft.get_combined_minimum_size(),
					parameters.get_global_rect(), safe])
			if expanded:
				var parameter_rect := parameters.get_global_transform_with_canvas() * Rect2(Vector2.ZERO, parameters.size)
				assert_true(Rect2(draft.position, draft.size * draft.scale).encloses(parameter_rect),
					"the disclosed actual numbers belong to the bounded sidebar")
				assert_eq(parameters.size.x, (draft.get("_preview_detail") as Label).size.x,
					"cost/range and expanded numbers both use the full detail module width")
				assert_gt(parameters.size.x, (draft.get("_preview_name") as Label).size.x,
					"numeric facts do not compete with the focused icon")
			assert_false(board_rect.intersects(Rect2(draft.position, draft.size * draft.scale)))
			assert_eq(draft.get("selected_instances"), selected_before, "local disclosure cannot reorder or choose cards")
			assert_eq(Hash.of(_session.state), before)
			assert_eq(Hash.of(_host_world), saved)
		for key: String in ["hero_rect", "target_rect", "context_rect"]:
			assert_true((layout["header_rect"] as Rect2).encloses(layout[key]), "primary HUD stays in the header: " + key)
		assert_false((layout["hero_rect"] as Rect2).intersects(layout["context_rect"]))
		assert_false((layout["target_rect"] as Rect2).intersects(layout["context_rect"]))
		for key: String in ["pause_rect", "exit_rect", "controls_rect", "fallback_rect"]:
			assert_true(footer.encloses(layout[key]), "footer keeps actual buttons and short text in bounds: " + key)
		assert_false((layout["pause_rect"] as Rect2).intersects(layout["exit_rect"]))
		for key: String in ["controls_rect", "fallback_rect"]:
			assert_false((layout[key] as Rect2).intersects(layout["pause_rect"]))
			assert_false((layout[key] as Rect2).intersects(layout["exit_rect"]))
		var pause_button := _session.get("_room_pause") as Button
		var exit_button := _session.get("_room_exit") as Button
		assert_eq(pause_button.position, (layout["pause_rect"] as Rect2).position)
		assert_eq(exit_button.position, (layout["exit_rect"] as Rect2).position)
		for button: Button in [pause_button, exit_button]:
			assert_gte(button.size.y, 23.0 * factor)
			var font := button.get_theme_font("font")
			var font_size := button.get_theme_font_size("font_size")
			assert_lte(font.get_string_size(button.text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x, button.size.x - 6,
				"actual pause/save copy fits its reachable button")
		var basis: Dictionary = canvas.call("board_projection_geometry")
		assert_eq(basis["camera_policy"], "cardinal_follow_v1")
		assert_eq(basis["cell_size"], 44.0 * dimensions.x / 640.0)
		assert_eq(basis["cell_depth"], 33.0 * dimensions.x / 640.0)
		assert_eq(basis["height_rise"], 22.0 * dimensions.x / 640.0)
		assert_eq(Hash.of(_session.state), before)
		assert_eq(Hash.of(_host_world), saved)
	var art: Array = canvas.call("source_art_facts")
	assert_eq(art.size(), 3)
	assert_eq(art[2]["actor_id"], "crossbow")
	assert_eq(art[2]["art_id"], "bailian_crossbow")
	assert_true(art[2]["walk_fallback"])
	assert_eq(art[2]["source_id"], Protocol.PARTICIPANT_MAP["crossbow"])


func test_hud_displays_actual_resources_and_accepted_prepared_order_with_detached_readback() -> void:
	await _mount(Vector2i(640, 360))
	if _session.state.is_empty(): return
	var deck: Dictionary = _session.state["actors"]["player"]["deck_state"]
	var selected: Array = deck["candidates"].slice(0, mini(3, deck["candidates"].size()))
	_session.call("_on_draft_confirmation", selected)
	assert_eq(_session.state["phase"], "action")
	var current := Hash.of(_session.state)
	var hud := _session.get("room_hud") as Control
	var shown: Dictionary = hud.call("world_hud_facts")
	var hero: Dictionary = _session.state["actors"]["player"]
	assert_eq(shown["hp"], hero["stats"]["hp"])
	assert_eq(shown["qi"], hero["stats"]["qi"])
	assert_eq(shown["poise"], hero["stats"]["poise"])
	assert_eq(shown["phase"], hero["action_phase"])
	var actual: Array = hero["deck_state"]["prepared"]
	assert_eq(shown["prepared"].size(), actual.size())
	for index: int in range(actual.size()):
		assert_eq(shown["prepared"][index]["instance_id"], actual[index])
		assert_eq(shown["prepared"][index]["skill_id"], hero["deck_state"]["skill_by_instance"][actual[index]])
	assert_true(String(shown["walk_art_note"]).contains("静帧回退"))
	assert_true(String(shown["controls"]).contains("L出招"), "the actual initial mount presents keyboard hints")
	assert_true(String(shown["controls"]).contains("U切牌"))
	hud.call("present_room", _session.state, _session.get("_target_id"), false, "",
		_session.actor_display_names, "保存并返回菜单", true)
	shown = hud.call("world_hud_facts")
	assert_true(String(shown["controls"]).contains("X出招"))
	assert_true(String(shown["controls"]).contains("Y切牌"))
	assert_false(String(shown["controls"]).contains("下一式"), "body queue owns card detail; the footer only teaches current controls")
	assert_eq(shown["notice"], "")
	var layout := Hud.layout_facts(hud.size)
	var font: Font = preload("res://assets/fonts/fusion-pixel-12px-monospaced-zh_hans.ttf")
	assert_lte(font.get_string_size(String(shown["controls"]), HORIZONTAL_ALIGNMENT_LEFT, -1, 10).x,
		(layout["controls_rect"] as Rect2).size.x, "the full normal hint line fits at640")
	hud.call("present_host_state", {}, false, "进度未保存；按暂停键重试")
	assert_eq((hud.call("world_hud_facts") as Dictionary)["notice"], "进度未保存；按暂停键重试")
	hud.call("present_host_state", {}, false, "")
	hud.call("present_room", _session.state, _session.get("_target_id"), false, "目标格已被占据",
		_session.actor_display_names, "保存并返回菜单", false)
	assert_eq((hud.call("world_hud_facts") as Dictionary)["notice"], "目标格已被占据", "real contextual rejection remains available")
	assert_true(String((hud.call("world_hud_facts") as Dictionary)["controls"]).contains("L出招"))
	shown["prepared"].clear()
	shown["target"]["hp"] = -1
	assert_eq(Hash.of(_session.state), current)
	assert_eq((hud.call("world_hud_facts") as Dictionary)["prepared"].size(), actual.size())
	assert_eq(_session.board_view.canvas.call("prepared_card_stack_facts")["cards"].size(), actual.size())


func test_terminal_guard_refuses_each_unfinished_commitment_and_invalid_standing_source() -> void:
	# Source-derived snapshots with explicit terminal fixture mutations test only
	# the view gate, never a settlement or replay-valid terminal outcome.
	var battle: Dictionary = _prepared.get("state", {}).duplicate(true)
	assert_false(battle.is_empty())
	if battle.is_empty(): return
	battle["terminal_result"] = "player_win"
	assert_true(Session.terminal_drained(battle))
	var base := Hash.of(battle)
	for kind: String in ["pending", "projectile", "reservation", "walk", "startup", "air", "recovery", "void", "missing_actor", "unknown_terminal"]:
		var busy := battle.duplicate(true)
		match kind:
			"pending": busy["pending_terminal_result"] = "player_win"
			"projectile": busy["projectiles"] = ["not_a_drained_ledger"]
			"reservation": busy["move_reservations"] = ["12,10=player"]
			"walk": busy["actors"]["player"]["is_moving"] = true
			"startup", "air", "recovery": busy["actors"]["player"]["lightness_phase"] = kind
			"void":
				busy["actors"]["player"]["cell_x"] = 17
				busy["actors"]["player"]["cell_y"] = 9
			"missing_actor": busy["actors"].erase("crossbow")
			"unknown_terminal": busy["terminal_result"] = "made_up_win"
		assert_false(Session.terminal_drained(busy), kind)
	assert_eq(Hash.of(battle), base)
	assert_false(Session.terminal_drained({}))


func test_actual_accepted_north_walk_uses_directional_hero_poses_and_keeps_only_enemy_fallbacks() -> void:
	await _mount(Vector2i(640, 360))
	if _session.state.is_empty(): return
	_session.call("_on_draft_confirmation", [])
	var state: Dictionary = _session.state
	var original := Hash.of(state)
	var seq := int(state["actors"]["player"]["last_command_seq"]) + 1
	var command := {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "hero_north_walk", "actor_id": "player", "source": "manual", "kind": "move", "payload": {"cell": [12, 9]}}
	var started := Step.step(state, [command])
	assert_true(started["ok"])
	if not started["ok"]: return
	state = started["state"]
	assert_true(state["actors"]["player"]["is_moving"])
	var board: Control = _session.board_view.canvas
	var columns: Dictionary = {}
	for index: int in range(18):
		board.call("present_traversal_state", state, {})
		var before := Hash.of(state)
		var shown: Dictionary = board.call("hero_locomotion_facts")
		assert_eq(shown["source"], "accepted_rt_walk_progress")
		assert_eq(shown["frame_count"], 2)
		assert_false(shown["walk_fallback"])
		var region: Rect2 = shown["region"]
		assert_true(shown["moving"], "this sample remains inside its genuine accepted north edge")
		assert_eq(region.position.y, 144.0, "north uses the actual atlas north row")
		if bool(shown["moving"]): columns[int(region.position.x / 48)] = true
		var rect: Rect2 = shown["rect"]
		assert_almost_eq(rect.position + Vector2(shown["feet_pivot"]), Vector2(shown["foot"]), Vector2.ONE * 0.0001)
		assert_eq(board.call("hero_locomotion_facts"), shown, "query does not accumulate animation time")
		assert_eq(Hash.of(state), before)
		var next := Step.step(state, [])
		assert_true(next["ok"])
		if not next["ok"]: return
		state = next["state"]
	assert_true(columns.has(1))
	assert_true(columns.has(2))
	assert_eq(Hash.of(_session.state), original, "the detached display sample cannot mutate its source session")
	var art: Array = board.call("source_art_facts")
	assert_false(art[0]["walk_fallback"])
	assert_true(art[1]["walk_fallback"])
	assert_true(art[2]["walk_fallback"])


func test_pending_menu_request_requires_successful_real_checkpoint_without_settling_world() -> void:
	await _mount(Vector2i(640, 360))
	if _session.state.is_empty(): return
	var active_id: String = _host_world[World.ACTIVE_BATTLE_KEY]["battle_id"]
	_checkpoint_ok = false
	_session.call("_request_exit")
	assert_eq(_menu_requests, 0)
	assert_true(_session.get("_checkpoint_failed"))
	assert_eq(_host_world[World.ACTIVE_BATTLE_KEY]["battle_id"], active_id)
	_checkpoint_ok = true
	_session.call("_request_exit")
	assert_eq(_menu_requests, 1)
	assert_false(_session.get("_checkpoint_failed"))
	assert_eq(_host_world[World.ACTIVE_BATTLE_KEY]["battle_id"], active_id)
	assert_true(_host_world[World.SETTLEMENT_RECEIPTS_KEY].is_empty(), "saving pending state does not settle or grant loot")
