extends GutTest
## Actual Source11 session and pure display queries; no human/pixel claim.
const Fixture = preload("res://tests/unit/lu_qing_companion_fixture.gd")
const Scene = preload("res://game/battle/lu_qing_companion_world_session.tscn")
const Tx = preload("res://game/battle/lu_qing_companion_transaction.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Hash = preload("res://core/state_hash.gd")
const Placement = preload("res://game/battle/lu_qing_cue_placement.gd")
var _pending: Dictionary = {}
var _prepared: Dictionary = {}
var _host_world: Dictionary = {}
var _viewport: SubViewport
var _session: RtBattleSession

func before_all() -> void:
	var world := Fixture.contact_world()
	assert_false(world.is_empty())
	var begun := Tx.begin(world, "saber")
	assert_true(begun.get("ok", false), str(begun.get("diagnostic")))
	_pending = begun.get("candidate_state", {})
	_prepared = Tx.prepare(_pending)
	assert_true(_prepared.get("ok", false), str(_prepared.get("diagnostic")))

func after_each() -> void:
	await _unmount()

func _unmount() -> void:
	if InputMap.has_action("rt08_right"): Input.action_release("rt08_right")
	if is_instance_valid(_viewport): _viewport.queue_free()
	await get_tree().process_frame
	await get_tree().process_frame
	_viewport = null
	_session = null

func _checkpoint(payload: String, segment: Dictionary) -> bool:
	var plan := Tx.checkpoint(_host_world, payload, segment)
	if not plan.get("ok", false): return false
	_host_world = plan["candidate_state"]
	return true

func _mount(dimensions: Vector2i) -> void:
	await _unmount()
	_host_world = _pending.duplicate(true)
	var active: Dictionary = _pending[World.ACTIVE_BATTLE_KEY]
	var entry := {"schema_version": 1, "content_directory": active["content_directory"],
		"content_hash": active["content_hash"], "scenario_id": active["scenario_id"],
		"battle_id": active["battle_id"], "seed": active["seed"],
		"checkpoint": active["checkpoint_payload"], "player_actor_id": "player"}
	_viewport = SubViewport.new()
	_viewport.size = dimensions
	_viewport.disable_3d = true
	_viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_viewport)
	var host := Control.new()
	_viewport.add_child(host)
	host.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_session = Scene.instantiate()
	_session.configure_materialized_pending_entry(entry, _prepared["content"], _checkpoint)
	host.add_child(_session)
	_session.set_process(false)
	_session.set_physics_process(false)
	for index in 3: await get_tree().process_frame
	assert_false(_session.state.is_empty())
	var deck: Dictionary = _session.state["actors"]["player"]["deck_state"]
	_session.call("_on_draft_confirmation", deck["candidates"].slice(0, mini(3, deck["candidates"].size())))
	_session.set_process(false)
	_session.set_physics_process(false)
	for index in 3: await get_tree().process_frame
	assert_eq(_session.state["phase"], "action")

func _source_facts() -> Dictionary:
	return {"state": Hash.of(_session.state), "transcript": Hash.of(_session.replay_transcript),
		"world": Hash.of(_host_world)}

func _assert_bound_cues() -> void:
	var board: Control = _session.board_view.canvas
	var before := _source_facts()
	var art_before: Dictionary = {}
	for id: String in ["player", "lu_qing", "saber", "netter", "crossbow"]:
		art_before[id] = board.call("actor_art_facts", id)
	var shown: Dictionary = board.call("readability_cue_facts")
	var bodies: Dictionary = {}
	for body: Dictionary in shown["bodies"]:
		bodies[body["actor_id"]] = body
		var art: Dictionary = art_before[body["actor_id"]]
		assert_eq(body["foot"], art["foot"], "cue ownership must not relocate the source foot")
		assert_eq(body["rect"], art["rect"], "padded source quad and frame are preserved")
		assert_eq(board.call("depth_actor_hit_rect", _session.state["actors"][body["actor_id"]]), art["rect"])
		assert_true((body["rect"] as Rect2).grow(0.01).encloses(body["ink_rect"]), "ink excludes transparent source padding only")
		assert_true((body["ink_rect"] as Rect2).grow(0.01).has_point(body["anchor"]))
	var stack: Dictionary = shown["stack"]
	assert_true(stack.get("visible", false))
	if stack.get("visible", false):
		var prepared: Array = _session.state["actors"]["player"]["deck_state"]["prepared"]
		assert_eq(stack["actor_id"], "player")
		assert_eq(stack["cards"].size(), prepared.size(), "show every actual prepared instance, including the third")
		assert_eq(stack["anchor"], bodies["player"]["anchor"], "leader must terminate on the player's actual art")
		assert_true((shown["safe_rect"] as Rect2).grow(0.01).encloses(stack["bounds"]))
		for index in prepared.size():
			assert_eq(stack["cards"][index]["instance_id"], prepared[index])
			assert_eq(stack["cards"][index]["current"], index == 0)
			assert_false(String(stack["cards"][index]["icon"]).is_empty(), "actual source skill IDs must resolve to visible icons")
			assert_not_null(board.call("prepared_icon_texture", stack["cards"][index]["skill_id"]))
		if not stack["crowded"]:
			for body: Dictionary in shown["bodies"]:
				assert_false((stack["bounds"] as Rect2).intersects(body["ink_rect"]), "uncrowded queue must clear every visible body")
	var owners := {"player": "羽", "lu_qing": "青", "saber": "刀", "netter": "网", "crossbow": "弩"}
	for label: Dictionary in shown["labels"]:
		assert_true(String(label["text"]).begins_with(owners[label["actor_id"]] + "·"))
		assert_eq(label["anchor"], bodies[label["actor_id"]]["anchor"])
		assert_eq(label["phase"], _session.state["actors"][label["actor_id"]]["action_phase"])
		assert_true((shown["safe_rect"] as Rect2).grow(0.01).encloses(label["rect"]))
		if not label["crowded"]:
			for body: Dictionary in shown["bodies"]:
				assert_false((label["rect"] as Rect2).intersects(body["ink_rect"]))
			if stack.get("visible", false): assert_false((label["rect"] as Rect2).intersects(stack["bounds"]))
	# Re-query and caller edits cannot mutate the simulation or the local cache.
	var again: Dictionary = board.call("readability_cue_facts")
	assert_eq(again, shown)
	shown["stack"]["visible"] = false
	assert_eq(board.call("readability_cue_facts"), again)
	assert_eq(_source_facts(), before, "view, texture-mask and layout queries do not advance state, RNG or host")

func test_actual_five_actor_queue_and_feet_at_640_and_1280() -> void:
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		_assert_bound_cues()
		assert_eq(_session.state["actors"].size(), 5)

func test_current_phases_and_accepted_move_remain_source_bound() -> void:
	await _mount(Vector2i(640, 360))
	var focus := _viewport.gui_get_focus_owner()
	if focus != null: focus.release_focus()
	_session.call("_release_unheld_action_blocks")
	Input.action_press("rt08_right")
	_session.call("_advance_tick")
	Input.action_release("rt08_right")
	await get_tree().process_frame
	var seen_phase := false
	for index in 36:
		_session.call("_advance_tick")
		var shown: Dictionary = _session.board_view.canvas.call("readability_cue_facts")
		if not shown["labels"].is_empty(): seen_phase = true
		if index % 6 == 0: _assert_bound_cues()
	assert_true(seen_phase, "ordinary accepted ticks must expose at least one real action phase")
	assert_false(_session.get("_checkpoint_failed"))
	assert_eq(_session.replay_transcript["final_state_hash"], Hash.of(_session.state))

func test_paused_rail_resize_keeps_cues_out_of_panel_without_world_mutation() -> void:
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		assert_true(_session.open_compact_party_orders())
		for index in 3: await get_tree().process_frame
		var before := _source_facts()
		_assert_bound_cues()
		var board: Control = _session.board_view.canvas
		var sheet: Dictionary = _session.compact_party_order_facts()["sheet"]
		var global_board: Rect2 = board.get_global_transform_with_canvas() * Rect2(Vector2.ZERO, board.size)
		assert_false(global_board.intersects(sheet["panel_rect"]))
		assert_eq(_source_facts(), before)

func test_dense_display_fallback_is_deterministic_and_keeps_the_owned_cue() -> void:
	# Synthetic display rectangles exercise an impossible free-space case only.
	var safe := Rect2(0, 0, 100, 80)
	var obstacles: Array[Rect2] = [safe]
	var preferred := Rect2(35, 25, 30, 20)
	var first := Placement.place(preferred, safe, obstacles, 1, Vector2(50, 50))
	assert_true(first["crowded"])
	assert_true(first["inside_safe_rect"])
	assert_gt(first["overlap_area"], 0.0)
	assert_eq(Placement.place(preferred, safe, obstacles, 1, Vector2(50, 50)), first)
	assert_true((first["rect"] as Rect2).has_area(), "dense fallback reports obstruction without hiding the cue")

func test_source_skill_icons_use_existing_authored_regions_and_support_art() -> void:
	await _mount(Vector2i(640, 360))
	var board: Control = _session.board_view.canvas
	var before := _source_facts()
	var expected := {"rt.skill.d01_hengsao_qianjun": "icon_sweep", "rt.skill.d01_hantan_zhang": "icon_palm",
		"rt.skill.d01_liuye_feidao": "icon_throw", "rt.skill.d01_pofeng_dao": "icon_saber",
		"rt.skill.huqishi": "icon_shield", "rt.skill.escort_zhuifeng_v1": "icon_lightness"}
	for skill_id: String in expected:
		assert_true(_session.state["skills"].has(skill_id), "check actual source skills, not substitute demo IDs")
		assert_eq(board.call("_prepared_icon_kind", skill_id), expected[skill_id])
		var texture: Texture2D = board.call("prepared_icon_texture", skill_id)
		assert_not_null(texture)
		if texture != null: assert_true(texture.get_size().x > 0 and texture.get_size().y > 0)
	assert_eq(_source_facts(), before)
