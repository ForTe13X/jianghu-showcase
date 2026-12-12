extends GutTest
## Copied source/presentation regressions; these do not certify native input feel.

const WORLD_SCENE = preload("res://game/battle/d01_world_encounter_session.tscn")
const GENERIC_SCENE = preload("res://labs/combat_rt_lab/presentation/battle_lab.tscn")
const Admission = preload("res://game/battle/d01_world_encounter_source_admission.gd")
const Readiness = preload("res://game/battle/d01_encounter_readiness.gd")
const Icons = preload("res://labs/combat_rt_lab/presentation/d01_world_technique_icons.gd")
const Hash = preload("res://core/state_hash.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
var _viewport: SubViewport
var _session: RtBattleSession


func after_each() -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
	await get_tree().process_frame


func _source_world(sword: bool = false) -> Dictionary:
	var world := SkeletonGameState.new_game(27)
	world["player_tile"] = Readiness.TILE_ID
	if sword:
		world["inventory"]["owned"]["item.weapon.old_iron_sword"] = 1
		var items := SkeletonGameState.load_item_defs()
		world = Reducer.apply(world, LtLootLedger.equip(world, items["item.weapon.old_iron_sword"], "main_hand"))
		world["player"]["stats"]["attack"] = 29
	world["player"]["stats"]["hp"] = 111
	world["player"]["current_qi"] = 19
	return world


func _mount(dimensions: Vector2i = Vector2i(640, 360), sword: bool = false,
		generic: bool = false) -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
		await get_tree().process_frame
	var world := _source_world(sword)
	var plan := Admission.plan_start(world)
	assert_true(plan["ok"], plan["diagnostic"])
	var request: Dictionary = plan["request"]
	var opening := Admission.build_opening(world, request, "rt.battle.d01_world_ui", 2701)
	assert_true(opening["ok"], opening["diagnostic"])
	var content := Admission.content_for_setup(world, request["setup_snapshot"])
	assert_true(content["ok"], content["diagnostic"])
	var context := {"schema_version": 1, "content_directory": Admission.CONTENT_DIRECTORY,
		"content_hash": Admission.CONTENT_HASH, "scenario_id": request["scenario_id"],
		"battle_id": "rt.battle.d01_world_ui", "seed": 2701,
		"checkpoint": opening["checkpoint_payload"], "player_actor_id": "player"}
	_viewport = SubViewport.new()
	_viewport.size = dimensions
	_viewport.disable_3d = true
	add_child(_viewport)
	_session = (GENERIC_SCENE if generic else WORLD_SCENE).instantiate() as RtBattleSession
	_session.configure_materialized_pending_entry(context, content["content"],
		func(_checkpoint: String, _segment: Dictionary) -> bool: return true)
	_viewport.add_child(_session)
	_session.set_process(false)
	_session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame


func _action() -> void:
	var offers: Array = _session.state["actors"]["player"]["deck_state"]["candidates"]
	_session._on_draft_confirmation(offers.slice(0, 3))
	var focus := _viewport.gui_get_focus_owner()
	if focus != null:
		focus.release_focus()
	await get_tree().process_frame


func test_world_scene_requires_host_materialized_source_entry() -> void:
	_viewport = SubViewport.new()
	_viewport.size = Vector2i(640, 360)
	add_child(_viewport)
	_session = WORLD_SCENE.instantiate() as RtBattleSession
	_viewport.add_child(_session)
	_session.set_process(false)
	_session.set_physics_process(false)
	await get_tree().process_frame
	assert_true(_session.state.is_empty())
	assert_true(_session.status_label.text.contains("materialized source entry"))
	assert_eq(_session.content_directory, "", "the production scene has no fixture fallback")


func test_scene_preserves_generic_source_authority_and_dynamic_equipment() -> void:
	for sword: bool in [false, true]:
		await _mount(Vector2i(640, 360), sword, true)
		var canonical_hash := Hash.of(_session.state)
		await _mount(Vector2i(640, 360), sword)
		assert_eq(Hash.of(_session.state), canonical_hash,
			"scene construction must preserve source stats, offers, enemy draft and RNG")
		assert_eq(_session.state["actors"]["player"]["stats"]["hp"], 111)
		assert_eq(_session.state["actors"]["player"]["stats"]["qi"], 19)
		assert_eq(_session.state["actors"]["player"]["stats"]["attack"], 7 if sword else 4)
		assert_eq(_session.state["actors"]["player"].has("source_low_hp_attack_profile"), sword)
		assert_false(_session.state["board"].has("elevation"))
		assert_false(_session.state["board"].has("lightness"))


func test_cardinal_grid_has_exact_source_footprint_and_no_scenery_picks() -> void:
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		var board := _session.board_view.canvas
		var before := Hash.of(_session.state)
		var g: Dictionary = board.call("board_projection_geometry")
		assert_eq(g["mode"], "orthogonal_depth")
		assert_eq(g["height_projection"], "flat_source_with_scenic_volume")
		assert_almost_eq(float(g["cell_depth"]) / float(g["cell_size"]), 5.0 / 9.0, 0.0001)
		var open := 0
		for surface: Dictionary in board.call("depth_surface_facts"):
			var cell: Vector2i = surface["cell"]
			var polygon: PackedVector2Array = surface["polygon"]
			assert_eq(surface["height"], 0.0)
			assert_almost_eq(polygon[1] - polygon[0], Vector2(g["cell_size"], 0), Vector2.ONE * 0.001)
			assert_almost_eq(polygon[2] - polygon[1], Vector2(0, g["cell_depth"]), Vector2.ONE * 0.001)
			if bool(surface["walkable"]):
				open += 1
				assert_true(Grid.is_walkable(_session.state["board"], [cell.x, cell.y]))
		assert_eq(open, 16)
		# The center throat stays visible; foreground rows are not hidden by
		# decorations outside the real footprint. Tomb silhouettes may correctly
		# refuse a covered patch of the rear floor.
		for y: int in range(6):
			var cell := Vector2i(1, y)
			assert_eq(board.call("order_cell_at_local_point", board.call("order_cell_center_local", cell)), cell)
		for y: int in range(3, 6):
			for x: int in [0, 2]:
				var cell := Vector2i(x, y)
				assert_eq(board.call("order_cell_at_local_point", board.call("order_cell_center_local", cell)), cell)
		for cell: Vector2i in [Vector2i(0, 2), Vector2i(2, 2)]:
			assert_eq(board.call("order_cell_at_local_point", board.call("order_cell_center_local", cell)), Vector2i(-1, -1))
		assert_eq(board.call("order_cell_at_local_point", Vector2(20, 150) * (dimensions.x / 640.0)), Vector2i(-1, -1))
		for direction: Vector2i in [Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT]:
			assert_eq(board.call("board_direction_screen", Vector2(direction)), Vector2(direction))
		assert_eq(Hash.of(_session.state), before)


func test_source_tombs_are_cutaway_props_and_robbers_keep_actual_identity() -> void:
	await _mount()
	await _action()
	var board := _session.board_view.canvas
	var before := Hash.of(_session.state)
	var solids: Array = board.call("_depth_solid_items")
	assert_eq(solids.size(), 2)
	assert_eq(solids[0]["cell"], Vector2i(0, 2))
	assert_eq(solids[1]["cell"], Vector2i(2, 2))
	assert_eq(solids[0]["asset"], "tomb_a")
	assert_eq(solids[1]["asset"], "tomb_b")
	for solid: Dictionary in solids:
		assert_true(board.call("depth_solid_geometry", solid["cell"])["visual_volume_only"])
	assert_true(String(board.get("_room_textures")["escort_looter"].resource_path).ends_with("grave_robber.png"))
	for fact: Dictionary in board.actor_facts:
		var actor_id := String(fact["unit_id"])
		var rect: Rect2 = board.call("depth_actor_hit_rect", fact)
		assert_eq(board.call("_actor_at_local_point", rect.get_center()), actor_id)
	assert_eq(Hash.of(_session.state), before)


func test_flat_blade_windup_stops_at_source_tomb_or_opposing_occupant() -> void:
	await _mount()
	await _action()
	var board := _session.board_view.canvas
	var before := Hash.of(_session.state)
	var display: Dictionary = _session.state.duplicate(true)
	var hero: Dictionary = display["actors"]["player"]
	hero["cell_x"] = 0
	hero["cell_y"] = 1
	hero["action_phase"] = "windup"
	hero["action_shape"] = "line_projectile"
	hero["action_range"] = 3
	hero["action_facing_x"] = 0
	hero["action_facing_y"] = 1
	board.call("present_traversal_state", display, {})
	var segments: Array = board.call("d01_windup_segments", "player")
	assert_eq(segments.size(), 1)
	assert_true(segments[0]["blocked"])
	assert_eq(segments[0]["to"], Vector2(0, 1.5))
	# The center throat is clear; an opposing occupant ends the current ray.
	hero["cell_x"] = 1
	display["occupancy"] = [Grid.occupancy_entry([1, 1], "player"), Grid.occupancy_entry([1, 3], "robber_a")]
	board.call("present_traversal_state", display, {})
	segments = board.call("d01_windup_segments", "player")
	assert_eq(segments.size(), 2)
	assert_false(segments[1]["blocked"])
	assert_eq(segments[1]["target_id"], "robber_a")
	assert_eq(segments[1]["to"], Vector2(1, 3))
	assert_eq(Hash.of(_session.state), before, "copied view queries cannot change the actual battle")


func test_flat_projectiles_without_height_fields_are_visible_and_capped_at_tomb() -> void:
	await _mount()
	var board := _session.board_view.canvas
	var before := Hash.of(_session.state)
	var projectile := {"cell": [0, 1], "facing_x": 0, "facing_y": 1,
		"next_tick": board.combat_tick, "ticks_per_cell": 4}
	var motion: Dictionary = board.call("d01_projectile_motion", projectile)
	assert_true(motion["blocked"])
	assert_eq(motion["progress"], 0.5)
	assert_eq(motion["source"], "flat_projectile_ledger")
	assert_eq(motion["direction"], Vector2.DOWN)
	projectile["cell"] = [1, 1]
	motion = board.call("d01_projectile_motion", projectile)
	assert_false(motion["blocked"])
	assert_eq(motion["progress"], 1.0)
	assert_eq(Hash.of(_session.state), before)


func test_end_step_without_spatial_tick_interpolates_body_and_reads_real_counter_window() -> void:
	await _mount()
	await _action()
	var board := _session.board_view.canvas
	assert_false(_session.state.has("spatial_tick"), "source end_step has no artificial height clock")
	var before := Hash.of(_session.state)
	var display: Dictionary = _session.state.duplicate(true)
	display["combat_tick"] = 110
	var hero: Dictionary = display["actors"]["player"]
	hero["cell_x"] = 1
	hero["cell_y"] = 3
	hero["is_moving"] = true
	hero["move_from_x"] = 1
	hero["move_from_y"] = 3
	hero["move_to_x"] = 1
	hero["move_to_y"] = 4
	hero["move_start_tick"] = 106
	hero["move_finish_tick"] = 114
	hero["action_phase"] = "windup"
	hero["action_can_counter"] = true
	hero["action_start_tick"] = 100
	hero["action_counter_window_start"] = 8
	hero["action_counter_window_end"] = 12
	display["occupancy"] = [Grid.occupancy_entry([1, 3], "player"),
		Grid.occupancy_entry([0, 4], "robber_a"), Grid.occupancy_entry([2, 4], "robber_b")]
	display["move_reservations"] = [Grid.occupancy_entry([1, 4], "player")]
	board.call("present_traversal_state", display, {})
	var pose: Dictionary = board.call("depth_actor_pose", "player")
	assert_eq(pose["cell"], Vector2(1, 3.5))
	assert_eq(pose["z"], 0.0)
	var marker: Dictionary = board.call("midpoint_actor_marker", "player")
	assert_eq(marker["current_cell"], [1, 3], "smooth body cannot advance canonical occupancy early")
	assert_true(marker["reserved"])
	assert_ne(marker["current_point"], marker["sprite_point"])
	assert_eq(board.call("d01_action_label", "player"), "破招窗")
	display["combat_tick"] = 112
	board.call("present_traversal_state", display, {})
	assert_eq(board.call("d01_action_label", "player"), "起手", "the window end is exclusive")
	display["combat_tick"] = 110
	for key: String in ["terminal_result", "pending_terminal_result"]:
		display[key] = "player_win"
		board.call("present_traversal_state", display, {})
		assert_ne(board.call("d01_action_label", "player"), "破招窗", "a retained terminal windup is not an available counter window")
		if key == "pending_terminal_result":
			display.erase(key)
		else:
			display[key] = ""
	for key: String in ["is_downed", "is_escaped"]:
		hero[key] = true
		board.call("present_traversal_state", display, {})
		assert_ne(board.call("d01_action_label", "player"), "破招窗")
		hero[key] = false
	assert_eq(Hash.of(_session.state), before)


func test_d01_icons_draft_and_own_stack_follow_actual_source_skill_order() -> void:
	await _mount()
	assert_eq(_session.draft_panel.get("_title").text, "理招 · 乱葬岗")
	for skill_id: String in Icons.REGIONS:
		assert_not_null(Icons.texture_for_skill(skill_id), skill_id)
	assert_null(Icons.texture_for_skill("rt.skill.escort_zhuifeng_trial_v1"))
	assert_null(Icons.texture_for_skill("invented.skill"))
	await _action()
	var board := _session.board_view.canvas
	var stack: Dictionary = board.call("prepared_card_stack_facts")
	var deck: Dictionary = _session.state["actors"]["player"]["deck_state"]
	assert_true(stack["visible"])
	assert_eq(stack["actor_id"], "player")
	assert_eq(stack["source"], "own_prepared_order")
	assert_eq(stack["cards"].size(), deck["prepared"].size())
	for index: int in range(stack["cards"].size()):
		assert_eq(stack["cards"][index]["instance_id"], deck["prepared"][index])
		assert_eq(stack["cards"][index]["icon"], Icons.kind_for_skill(stack["cards"][index]["skill_id"]))
	var before: Array = deck["prepared"].duplicate()
	var command: Dictionary = _session._command("discard_prepared", {"card_instance_id": String(before[0])})
	assert_eq(command["kind"], "cycle_prepared", "Y selects rather than discards in the new skin")
	assert_eq(command["schema_version"], 3)
	var result: Dictionary = _session._run_recorded_step([command])
	assert_true(result["ok"], result.get("diagnostic", ""))
	if result["ok"]:
		_session.state = result["state"]
		_session._refresh()
		stack = board.call("prepared_card_stack_facts")
		assert_eq(stack["cards"][0]["instance_id"], before[1])
		assert_eq(stack["cards"].size(), before.size())


func test_world_hud_shows_source_resources_and_waits_for_host_receipt() -> void:
	await _mount(Vector2i(1280, 720), true)
	var hud: Control = _session.get("room_hud")
	var summary: Dictionary = hud.call("world_summary")
	assert_eq(summary["hp"], 111)
	assert_eq(summary["qi"], 19)
	assert_eq(summary["poise"], 40)
	assert_false(summary["settled"])
	var before := Hash.of(_session.state)
	var damaged: Dictionary = _session.state.duplicate(true)
	for remaining_poise: int in [17, 3, 0]:
		damaged["actors"]["player"]["stats"]["poise"] = remaining_poise
		hud.call("present_room", damaged, _session.get("_target_id"), false, "",
			_session.actor_display_names, "返回世界", true)
		assert_eq(hud.call("world_summary")["poise"], remaining_poise,
			"the HUD follows changing canonical stats.poise rather than actor-root/default values")
	assert_eq(_session.state["actors"]["player"]["stats"]["poise"], 40)
	damaged["terminal_result"] = "player_win"
	damaged["projectiles"] = ["synthetic_inflight_view_record"]
	hud.call("present_room", damaged, _session.get("_target_id"), false, "", _session.actor_display_names, "返回世界", true)
	assert_eq(hud.call("world_summary")["result_copy"], "余招仍在落定")
	damaged["projectiles"] = []
	hud.call("present_room", damaged, _session.get("_target_id"), false, "", _session.actor_display_names, "返回世界", true)
	assert_eq(hud.call("world_summary")["result_copy"], "返回后保存战果")
	hud.call("present_host_state", {}, "save failed")
	summary = hud.call("world_summary")
	assert_false(summary["settled"])
	assert_eq(summary["host_diagnostic"], "save failed")
	hud.call("present_host_state", {"receipt_id": "synthetic_view_receipt"}, "")
	assert_true(hud.call("world_summary")["settled"])
	assert_eq(hud.call("world_summary")["result_copy"], "世界结算已保存")
	assert_eq(Hash.of(_session.state), before, "a displayed receipt cannot award loot or write a battle")


func test_failed_live_checkpoint_and_host_retry_explain_recovery_without_rule_changes() -> void:
	await _mount()
	assert_eq(_session.state["phase"], "draft", "opening draft failure also needs a visible retry message")
	var before := Hash.of(_session.state)
	var replay_before := Hash.of(_session.replay_transcript)
	var hud: Control = _session.get("room_hud")
	var failed_calls := [0]
	_session.set("_checkpoint_sink", func(_checkpoint: String, _segment: Dictionary) -> bool:
		failed_calls[0] += 1
		return false)
	assert_false(_session._request_checkpoint())
	assert_eq(failed_calls[0], 1)
	assert_true(_session.get("_checkpoint_failed"))
	assert_true(_session.paused)
	assert_eq(hud.call("world_summary")["host_diagnostic"], "进度尚未保存；按暂停键重试。")
	assert_true(hud.call("world_summary")["retry_visible"])
	assert_true(String(_session.get("_checkpoint_failure_diagnostic")).contains("CHECKPOINT SAVE FAILED"),
		"the actual session diagnostic remains intact under local Chinese recovery copy")
	assert_eq(Hash.of(_session.state), before)
	assert_eq(Hash.of(_session.replay_transcript), replay_before)
	_session.set("_checkpoint_sink", func(_checkpoint: String, _segment: Dictionary) -> bool: return true)
	_session._toggle_pause()
	assert_false(_session.get("_checkpoint_failed"))
	assert_false(_session.paused)
	assert_eq(hud.call("world_summary")["host_diagnostic"], "")
	_session.present_host_retry_diagnostic("synthetic raw domain settlement diagnostic")
	assert_eq(hud.call("world_summary")["host_diagnostic"], "结算暂未保存；按返回重试。")
	assert_eq(_session.get("_host_retry_diagnostic"), "synthetic raw domain settlement diagnostic")
	assert_eq(Hash.of(_session.state), before, "failure/retry copy cannot change resources, RNG or actions")
	assert_eq(Hash.of(_session.replay_transcript), replay_before)


func test_real_source_terminal_checkpoint_failure_retries_via_pause_and_then_returns() -> void:
	await _mount()
	await _action()
	var automatic: Dictionary = _session._run_recorded_step([_session._command("set_mode", {"mode": "auto"})])
	assert_true(automatic["ok"], automatic.get("diagnostic", ""))
	if not automatic["ok"]:
		return
	_session.state = automatic["state"]
	assert_eq(_session.state["actors"]["player"]["control_mode"], "auto")
	_session._refresh()
	# Reach a real supported result with unchanged source HP, damage and roster.
	# Periodic offers use only actual offered instances and their normal commit.
	var steps := 0
	while not _session.state.is_empty() and not _session._is_terminal_drained(_session.state) and steps < 6000:
		if String(_session.state.get("phase", "")) == "draft" \
				and String(_session.state.get("terminal_result", "")).is_empty() \
				and _session.state.get("draft_pending_actors", []).has("player"):
			var offered: Array = _session.state["actors"]["player"]["deck_state"]["candidates"]
			_session._on_draft_confirmation(offered.slice(0, mini(3, offered.size())))
		else:
			_session._advance_tick()
		steps += 1
	assert_true(_session._is_terminal_drained(_session.state), "source battle must reach a drained result within the bounded trace")
	if not _session._is_terminal_drained(_session.state):
		return
	assert_true(String(_session.state["terminal_result"]) in ["player_win", "defeat", "draw"])
	var before := Hash.of(_session.state)
	var replay_before := Hash.of(_session.replay_transcript)
	var exits := [0]
	_session.exit_requested.connect(func() -> void: exits[0] += 1)
	_session.set("_checkpoint_sink", func(_checkpoint: String, _segment: Dictionary) -> bool: return false)
	_session._request_exit()
	assert_eq(exits[0], 0, "a failed final checkpoint cannot return to the host")
	assert_true(_session.get("_checkpoint_failed"))
	assert_true(_session.paused)
	var hud: Control = _session.get("room_hud")
	assert_eq(hud.call("world_summary")["host_diagnostic"], "进度尚未保存；按暂停键重试。")
	assert_true(hud.call("world_summary")["retry_visible"])
	_session.set("_checkpoint_sink", func(_checkpoint: String, _segment: Dictionary) -> bool: return true)
	_session._toggle_pause()
	assert_false(_session.get("_checkpoint_failed"), "terminal Start must reach the existing checkpoint recovery branch")
	assert_false(_session.paused)
	assert_eq(hud.call("world_summary")["host_diagnostic"], "")
	assert_eq(hud.call("world_summary")["result_copy"], "返回后保存战果")
	assert_eq(exits[0], 0, "checkpoint recovery cannot itself settle or exit")
	assert_eq(Hash.of(_session.state), before)
	assert_eq(Hash.of(_session.replay_transcript), replay_before)
	_session._request_exit()
	assert_eq(exits[0], 1)
	assert_true((_session.get("_settlement_receipt") as Dictionary).is_empty(), "only the host can supply a world settlement receipt")
	assert_eq(Hash.of(_session.state), before)
	assert_eq(Hash.of(_session.replay_transcript), replay_before)
