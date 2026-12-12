extends GutTest
## Real source/replay and isolated disk CAS. These calls are integration tests,
## not ordinary-input or human/controller evidence.

const MAIN = preload("res://labs/skeleton_lab/main.tscn")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Tx = preload("res://game/battle/civilian_battle_transaction.gd")
const LocalTx = preload("res://game/battle/local_civilian_battle_transaction.gd")
const InjuryTx = preload("res://game/battle/local_civilian_injury_transaction.gd")
const InjuryProtocol = preload("res://game/battle/local_civilian_battle_protocol_v6.gd")
const CivilProjection = preload("res://labs/skeleton_lab/presentation/qinghe_life_projection.gd")
const Arrivals = preload("res://tests/unit/support/civilian_source_test_world.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const DIR := "user://test_main_civilian_battle"
const SAVE16_ACTIVE6 := "res://data/saves/fixtures/save_v16_local_civilian_active6.json"
const PROFESSIONS := ["npc.qinghe.shen_shuoshu", "npc.qinghe.lu_qing", "npc.qinghe.liang_sihai"]


func before_each() -> void:
	_wipe()


func after_each() -> void:
	await get_tree().process_frame
	_wipe()


func test_failed_assault_save_preserves_world_and_retries_identical_segment_once() -> void:
	var main := _pending_main()
	var before := main.game_state().duplicate(true)
	var submission := _segment(before, true)
	var slots := _slots()
	main.set_save_dir(_blocker())
	assert_false(main.call("_persist_rt_sparring_checkpoint", submission["payload"], submission["segment"],
		before["active_battle"]["battle_id"]))
	assert_push_error("存档路径已是文件")
	assert_eq(main.game_state(), before)
	assert_eq(_slots(), slots)
	main.set_save_dir(DIR)
	assert_true(main.call("_persist_rt_sparring_checkpoint", submission["payload"], submission["segment"],
		before["active_battle"]["battle_id"]))
	assert_eq(main.game_state()["wanted"]["wanted_points"], 30)
	var saved := _slots()
	assert_true(main.call("_persist_rt_sparring_checkpoint", submission["payload"], submission["segment"],
		before["active_battle"]["battle_id"]))
	assert_eq(_slots(), saved, "acknowledgement does not rotate the slots")
	assert_eq(main.game_state()["wanted"]["crimes"], ["crime#000001"])


func test_stale_checkpoint_cannot_replace_another_hosts_actual_saved_draft() -> void:
	var main := _pending_main()
	var before := main.game_state().duplicate(true)
	var attack := _segment(before, true)
	var harmless := _segment(before, false)
	var other := Tx.checkpoint(before, QingheTownLayout.life_geometry(), harmless["payload"], harmless["segment"])
	assert_true(other.get("ok", false), str(other.get("diagnostic")))
	if not other.get("ok", false): return
	assert_true(SaveManager.save_if_latest_matches(DIR, StateHash.of(before), other["candidate_state"], World.save_state_migrations()))
	var slots := _slots()
	assert_false(main.call("_persist_rt_sparring_checkpoint", attack["payload"], attack["segment"], before["active_battle"]["battle_id"]))
	assert_push_error("latest committed state changed")
	assert_eq(main.game_state(), before)
	assert_eq(_slots(), slots)
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), other["candidate_state"])


func test_cold_mount_restores_actual_town_and_opening_withdrawal_receipt_once() -> void:
	var main := _pending_main()
	var before := main.game_state().duplicate(true)
	assert_true(main.call("_can_resume_rt_attempt", before))
	var mounted: Dictionary = main.call("_mount_saved_rt_sparring")
	assert_true(mounted.get("ok", false), str(mounted.get("diagnostic")))
	if not mounted.get("ok", false): return
	var session: RtBattleSession = main.mounted_rt_session()
	assert_not_null(session)
	assert_eq(session.state["actors"]["a_he"]["cell_x"], 2)
	assert_eq(session.state["actors"]["a_he"]["cell_y"], 3)
	assert_eq(main.current_screen_id(), "rt_pending")
	assert_true(main.civil_clock_snapshot()["paused"])
	# This integration call follows the session's actual checkpoint-before-exit.
	session.call("_request_exit")
	assert_null(main.mounted_rt_session())
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(main.game_state()["wanted"], before["wanted"])
	assert_eq(main.game_state()["battles_fought"], before["battles_fought"])
	var id: String = before["active_battle"]["battle_id"]
	var receipt: Dictionary = main.game_state()["settlement_receipts"][id]
	var slots := _slots()
	var retried: Dictionary = main.call("_settle_rt_civilian_terminal", id, 1, receipt["outcome_hash"], true)
	assert_true(retried.get("already_settled", false))
	assert_eq(_slots(), slots)
	assert_eq(main.game_state()["settlement_receipts"][id], receipt)


func test_actual_rich_arrival_continue_and_real_two_stage_button_enters_neutral_scene() -> void:
	# Public arrival kernels, real save/Continue and actual button handlers.
	# This is method/UI integration, not native input, locomotion or controller evidence.
	var world := Arrivals.world_at_resident_cell([48, 7])
	assert_false(world.is_empty())
	if world.is_empty(): return
	assert_eq(world[World.INVENTORY_KEY]["schema_version"], 2)
	assert_true(world.has(World.MARTIAL_BUILD_KEY), "keep the real rich owner intact")
	assert_true(SaveManager.save(DIR, world))
	var main := MAIN.instantiate() as SkeletonMain
	main.set_save_dir(DIR)
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	viewport.add_child(main)
	# Only this test's exploration-clock callback is held while checking layout.
	# No resident/time/state values are assigned; arrival came from public kernels.
	main.set_physics_process(false)
	var continue_button := main.current_screen().get_node("%Continue") as Button
	assert_true(continue_button.visible)
	assert_false(continue_button.disabled)
	continue_button.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	var expected := _expected_current_rich_town(world)
	assert_false(expected.is_empty())
	if expected.is_empty(): return
	assert_eq(main.game_state(), expected, "Continue adopts only the public current rich Town owners")
	assert_eq(world["qinghe_town"]["schema_version"], 3, "detached adoption preserves the original arrival source")
	world = expected
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_not_null(town)
	if town == null: return
	var bookmark := {"schema_version": 1, "screen": "town", "tile_id": "tile.qinghe.town",
		"site_id": "qinghe.east_teahouse", "floor_id": "floor_1", "player_position_milli": [792000, 120000],
		"transition": "door_in", "facing_row": 1}
	assert_true(town.restore_civilian_act_bookmark(bookmark), "public local bookmark restores only player presentation")
	var dto := town.violent_target_dto("npc.qinghe.a_he")
	assert_true(dto.get("allowed", false), str(dto.get("reason", "")))
	var button := town.get("_violent") as Button
	assert_true(button.visible)
	assert_false(button.disabled)
	watch_signals(town)
	await get_tree().process_frame
	await get_tree().process_frame
	var slots := _slots()
	button.pressed.emit()
	assert_signal_emit_count(town, "violent_requested", 0)
	assert_eq(main.game_state(), world, "the first activation only arms local confirmation")
	assert_eq(_slots(), slots)
	await get_tree().process_frame
	await get_tree().process_frame
	var label := town.get("_detail_text") as Label
	var scroll := label.get_parent() as ScrollContainer
	assert_true(label.is_visible_in_tree())
	assert_true(scroll.get_global_rect().encloses(label.get_global_rect()), "the actual second-stage warning is fully visible")
	button.pressed.emit()
	assert_signal_emit_count(town, "violent_requested", 1)
	assert_eq(main.current_screen_id(), "rt_pending")
	assert_same(main.current_screen(), town, "current-scene ACT preserves the actual Town instance")
	var session := main.mounted_rt_session()
	assert_not_null(session)
	if session == null: return
	await get_tree().process_frame
	await get_tree().process_frame
	var clip: Control = session.get("_civilian_clip")
	var panel: Control = session.draft_panel
	assert_eq(clip.name, &"CivilianBattleViewport")
	assert_true(clip.clip_contents)
	assert_false(Rect2(clip.position, clip.size).intersects(Rect2(panel.position, panel.size * panel.scale)),
		"the ordinary Main-mounted conflict gives scenery a real neighboring viewport")
	assert_gte(clip.size.x, session.size.x * 0.68)
	assert_false((session.get("room_hud") as Control).visible, "the draft replaces repeated field copy while the real board stays visible")
	assert_true((session.board_view.canvas.call("board_projection_geometry")["board_rect"] as Rect2).position.x >= clip.position.x)
	var active: Dictionary = main.game_state()[World.ACTIVE_BATTLE_KEY]
	assert_eq(active["schema_version"], InjuryProtocol.ACTIVE_SCHEMA_VERSION)
	assert_eq(active["source_admission_id"], InjuryProtocol.SOURCE_ADMISSION_ID)
	assert_eq(active["first_assault_commit"], {}, "admission is not an assault")
	assert_eq(main.game_state()["wanted"], world["wanted"])
	assert_eq(main.game_state()["battles_fought"], world["battles_fought"])
	assert_eq(main.game_state()["next_seed"], world["next_seed"])
	assert_eq(main.game_state()[World.NEXT_ATTEMPT_SEQ_KEY], world[World.NEXT_ATTEMPT_SEQ_KEY] + 1)
	assert_eq(main.game_state()[World.INVENTORY_KEY]["schema_version"], 2)
	assert_true(main.game_state().has(World.MARTIAL_BUILD_KEY))
	assert_eq(active["return_context"], bookmark)
	var setup: Dictionary = active["setup_snapshot"]
	assert_eq(setup["resident_life"]["cell"], [48, 7], "actual arrival supplies the resident pose")
	var geometry: Dictionary = setup["geometry_projection"]
	assert_eq(geometry["source_bounds"], [46, 4, 15, 15])
	assert_eq(geometry["width"], 15)
	assert_eq(geometry["height"], 15)
	assert_eq(geometry["starts"]["player"]["source_cell"], [49, 7])
	assert_eq(geometry["starts"]["resident"]["source_cell"], [48, 7])
	assert_eq(geometry["terrain"].size(), 15, "admission retains the complete actual floor")
	var blocked := 0
	for row: String in geometry["terrain"]:
		assert_eq(row.length(), 15)
		blocked += row.count("#")
	assert_eq(blocked, 80)
	assert_eq([session.state["actors"]["player"]["cell_x"], session.state["actors"]["player"]["cell_y"]], [3, 3])
	assert_eq([session.state["actors"]["resident"]["cell_x"], session.state["actors"]["resident"]["cell_y"]], [2, 3])
	assert_eq(session.state["actors"]["resident"]["retaliation_started_tick"], -1)
	assert_eq(session.state["actors"]["player"]["control_mode"], "manual")
	assert_true(main.civil_clock_snapshot()["paused"])
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), main.game_state(), "neutral pending entry is genuinely saved")
	# Real Main-mounted civilian input must reach the compact picker before
	# this scene's action-mode Escape shortcut can pause or leave combat.
	var offers: Array = panel.get("candidate_instances")
	assert_false(offers.is_empty())
	if offers.is_empty(): return
	var offered_button := panel.call("candidate_control", String(offers[0]), "toggle") as Button
	var point := (offered_button.get_global_transform_with_canvas() * Rect2(Vector2.ZERO, offered_button.size)).get_center()
	for pressed: bool in [true, false]:
		var click := InputEventMouseButton.new()
		click.button_index = MOUSE_BUTTON_LEFT
		click.position = point
		click.pressed = pressed
		viewport.push_input(click, true)
		await get_tree().process_frame
	assert_eq(panel.get("selected_instances"), [offers[0]])
	var before_cancel := {"world": StateHash.of(main.game_state()), "battle": StateHash.of(session.state),
		"record": StateHash.of(session.replay_transcript), "slots": _slots()}
	for pressed: bool in [true, false, true, false]:
		var cancel := InputEventJoypadButton.new()
		cancel.device = 0
		cancel.button_index = JOY_BUTTON_B
		cancel.pressed = pressed
		viewport.push_input(cancel, true)
		await get_tree().process_frame
	assert_eq(panel.get("selected_instances"), [], "B removes the last pick, then consumes the empty-queue B")
	assert_false(session.paused, "draft B does not enter the civilian action pause shortcut")
	assert_true(panel.is_visible_in_tree())
	assert_same(main.mounted_rt_session(), session, "empty-queue B cannot exit the actual mounted battle")
	assert_eq({"world": StateHash.of(main.game_state()), "battle": StateHash.of(session.state),
		"record": StateHash.of(session.replay_transcript), "slots": _slots()}, before_cancel)
	# Resize the real host viewport while simulation is frozen. No manual
	# _refresh/layout call may hide an incomplete resized-signal path.
	var frozen := {"world": StateHash.of(main.game_state()), "battle": StateHash.of(session.state),
		"record": StateHash.of(session.replay_transcript), "slots": _slots()}
	watch_signals(session)
	for dimensions: Vector2i in [Vector2i(1280, 720), Vector2i(640, 360)]:
		viewport.size = dimensions
		for frame: int in range(4): await get_tree().process_frame
		var factor := float(dimensions.x) / 640.0
		assert_eq(session.size, Vector2(dimensions))
		assert_eq(clip.position, Vector2(200 * factor, 0))
		assert_eq(clip.size, Vector2(440, 360) * factor)
		assert_eq(session.board_view.size, Vector2(dimensions), "clipping retains the full font/sprite basis")
		assert_eq(session.board_view.position + clip.position, Vector2.ZERO, "actor/ray/HUD coordinates retain their common canvas origin")
		assert_false(Rect2(clip.position, clip.size).intersects(Rect2(panel.position, panel.size * panel.scale)))
		var projection: Dictionary = session.board_view.canvas.call("board_projection_geometry")
		assert_true(Rect2(clip.position, clip.size).encloses(projection["board_rect"]))
		assert_eq({"world": StateHash.of(main.game_state()), "battle": StateHash.of(session.state),
			"record": StateHash.of(session.replay_transcript), "slots": _slots()}, frozen)
	assert_signal_emitted(session, "resized")
	session.call("_toggle_pause")
	assert_true(session.paused)
	var paused_before := {"world": StateHash.of(main.game_state()), "battle": StateHash.of(session.state),
		"record": StateHash.of(session.replay_transcript), "slots": _slots()}
	viewport.size = Vector2i(1280, 720)
	for frame: int in range(4): await get_tree().process_frame
	assert_false(panel.visible)
	assert_eq(Rect2(clip.position, clip.size), Rect2(Vector2.ZERO, Vector2(1280, 720)), "paused resize restores the entire physical board viewport")
	assert_eq({"world": StateHash.of(main.game_state()), "battle": StateHash.of(session.state),
		"record": StateHash.of(session.replay_transcript), "slots": _slots()}, paused_before)
	session.call("_toggle_pause")
	for frame: int in range(3): await get_tree().process_frame
	assert_true(panel.visible)
	assert_false(Rect2(clip.position, clip.size).intersects(Rect2(panel.position, panel.size * panel.scale)))


func test_three_fresh_profession_intents_cold_resume_exact_pack_then_withdraw_once() -> void:
	# Real New/confirmation/Resume signals; only the player's local navigation
	# bookmark is positioned. This is integration, not native-input evidence.
	for id: String in PROFESSIONS:
		_wipe()
		var main := MAIN.instantiate() as SkeletonMain
		main.set_save_dir(DIR)
		main.set_run_seed(2417)
		main.set_physics_process(false)
		add_child_autofree(main)
		(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
		var town := main.current_screen() as SkeletonQingheTownScreen
		assert_not_null(town)
		if town == null: return
		town.set_process(false)
		assert_true(_place_near_current_resident(town, main.game_state(), id), id)
		var before := main.game_state().duplicate(true)
		var button := town.get("_violent") as Button
		assert_true(button.visible and not button.disabled, id)
		await get_tree().process_frame
		await get_tree().process_frame
		button.pressed.emit()
		assert_eq(main.game_state(), before, "first press only confirms")
		await get_tree().process_frame
		await get_tree().process_frame
		var warning := town.get("_detail_text") as Label
		assert_true(warning.is_visible_in_tree(), "the real warning must be presented before confirmation")
		assert_true((warning.get_parent() as ScrollContainer).get_global_rect().encloses(warning.get_global_rect()))
		button.pressed.emit()
		var session := main.mounted_rt_session()
		assert_not_null(session, id)
		if session == null: return
		session.set_physics_process(false)
		var pending := main.game_state().duplicate(true)
		var active: Dictionary = pending[World.ACTIVE_BATTLE_KEY]
		assert_eq(active["schema_version"], InjuryProtocol.ACTIVE_SCHEMA_VERSION)
		assert_eq(active["participant_map"]["resident"], id)
		var pack: Dictionary = active["setup_snapshot"]["resident_combat_profile"]["profession_pack"]
		assert_eq((session.get("_response_profiles") as Dictionary).get("resident"), pack)
		assert_eq(active["setup_snapshot"]["scenario"]["units"][1]["deck_id"], pack["deck_id"])
		var deck: Dictionary = session.state["actors"]["resident"]["deck_state"]
		assert_eq(deck["all_instances"].size(), pack["card_copies"])
		for skill: String in deck["skill_by_instance"].values(): assert_eq(skill, pack["skill_id"])
		assert_eq(session.state["actors"]["resident"]["retaliation_started_tick"], -1)
		assert_true(InjuryTx.prepare(pending, QingheTownLayout.life_geometry()).get("ok", false))
		assert_eq(pending["wanted"], before["wanted"])
		var saved_slots := _slot_hashes()
		var mount_plan := _empty_mount_checkpoint(pending)
		assert_true(mount_plan.get("ok", false), mount_plan.get("diagnostic", ""))
		if not mount_plan.get("ok", false): return
		main.free()
		var cold := MAIN.instantiate() as SkeletonMain
		cold.set_save_dir(DIR)
		cold.set_physics_process(false)
		add_child_autofree(cold)
		var resume := cold.current_screen().get_node("%ResumeRt") as Button
		assert_true(resume.visible and not resume.disabled)
		resume.pressed.emit()
		var restored := cold.mounted_rt_session()
		assert_not_null(restored)
		if restored == null: return
		restored.set_physics_process(false)
		_assert_mount_checkpoint(cold.game_state(), pending, mount_plan["candidate_state"])
		assert_eq((restored.get("_response_profiles") as Dictionary).get("resident"), pack)
		_assert_mount_rotation(saved_slots, mount_plan)
		restored.call("_request_exit")
		assert_null(cold.mounted_rt_session())
		assert_eq(cold.current_screen_id(), SkeletonScreen.TOWN)
		var receipt: Dictionary = cold.game_state()[World.SETTLEMENT_RECEIPTS_KEY][active["battle_id"]]
		assert_eq(receipt["schema_version"], InjuryProtocol.RECEIPT_SCHEMA_VERSION)
		assert_eq(cold.game_state()["wanted"], before["wanted"])
		assert_eq(cold.game_state()["battles_fought"], before["battles_fought"])
		assert_eq(cold.game_state()["next_seed"], before["next_seed"])
		var settled_slots := _slots()
		var retry: Dictionary = cold.call("_settle_rt_civilian_terminal", active["battle_id"],
			active["attempt_seq"], receipt["outcome_hash"], true)
		assert_true(retry.get("already_settled", false))
		assert_eq(_slots(), settled_slots)
		cold.free()


func test_genuine_save16_cold_resume_keeps_saved_active6_checkpoint_and_v1_content() -> void:
	DirAccess.make_dir_recursive_absolute(DIR)
	var original := FileAccess.get_file_as_bytes(SAVE16_ACTIVE6)
	var file := FileAccess.open(DIR.path_join("save.json"), FileAccess.WRITE)
	assert_not_null(file)
	if file == null: return
	file.store_buffer(original)
	file.close()
	var envelope: Dictionary = SaveManager.read_envelope(SAVE16_ACTIVE6)
	var before: Dictionary = envelope["state"]
	var main := MAIN.instantiate() as SkeletonMain
	main.set_save_dir(DIR)
	main.set_physics_process(false)
	add_child_autofree(main)
	var resume := main.current_screen().get_node("%ResumeRt") as Button
	assert_true(resume.visible and not resume.disabled)
	resume.pressed.emit()
	var session := main.mounted_rt_session()
	assert_not_null(session)
	if session == null: return
	session.set_physics_process(false)
	var mount_plan := _empty_mount_checkpoint(before)
	assert_true(mount_plan.get("ok", false), mount_plan.get("diagnostic", ""))
	if not mount_plan.get("ok", false): return
	_assert_mount_checkpoint(main.game_state(), before, mount_plan["candidate_state"])
	assert_eq(session.get("_profession_pack"), {})
	assert_eq(session.content_directory, "res://labs/combat_rt_lab/data/local_civilian_v1")
	var prepared := LocalTx.prepare(before, QingheTownLayout.life_geometry())
	assert_true(prepared.get("ok", false), prepared.get("diagnostic", ""))
	if prepared.get("ok", false): assert_eq(StateHash.of(session.state), StateHash.of(prepared["state"]))
	var current: Dictionary = SaveManager.read_envelope(DIR.path_join("save.json"))
	assert_eq(current["save_version"], 23, "verified mount checkpoint uses the current writer envelope")
	assert_eq(StateHash.of(current["state"]), StateHash.of(mount_plan["candidate_state"]))
	assert_eq(FileAccess.get_sha256(DIR.path_join("save.1.json")), FileAccess.get_sha256(SAVE16_ACTIVE6),
		"normal rotation retains the original genuine Save16 bytes")
	assert_eq(main.game_state()[World.RNG_CURSORS_KEY], before[World.RNG_CURSORS_KEY])
	assert_eq(main.game_state()[World.NEXT_ATTEMPT_SEQ_KEY], before[World.NEXT_ATTEMPT_SEQ_KEY])


func _empty_mount_checkpoint(world: Dictionary) -> Dictionary:
	# Session._ready submits its verified current checkpoint before exposing
	# input, including when all NPC draft choices were already saved. Derive
	# that exact zero-step submission through the public replay/transaction APIs.
	var transaction = InjuryTx if world[World.ACTIVE_BATTLE_KEY]["schema_version"] == InjuryProtocol.ACTIVE_SCHEMA_VERSION else LocalTx
	var prepared: Dictionary = transaction.prepare(world, QingheTownLayout.life_geometry())
	if not prepared.get("ok", false): return prepared
	var segment: Dictionary = Codec.begin(prepared["state"])["transcript"]
	return transaction.checkpoint(world, QingheTownLayout.life_geometry(),
		world[World.ACTIVE_BATTLE_KEY]["checkpoint_payload"], segment)


func _assert_mount_checkpoint(actual: Dictionary, before: Dictionary, expected: Dictionary) -> void:
	# Compact hashes identify a failed path without dumping checkpoint/byte arrays.
	assert_eq(StateHash.of(actual), StateHash.of(expected), "exact planned mount checkpoint")
	for key: String in before:
		if key != World.ACTIVE_BATTLE_KEY:
			assert_eq(StateHash.of(actual[key]), StateHash.of(before[key]), "mount preserves world." + key)
	var active: Dictionary = actual[World.ACTIVE_BATTLE_KEY]
	for key: String in before[World.ACTIVE_BATTLE_KEY]:
		var expected_value: Variant = expected[World.ACTIVE_BATTLE_KEY][key]
		assert_eq(StateHash.of(active[key]), StateHash.of(expected_value), "mount active." + key)
		if key not in ["checkpoint_seq", "last_checkpoint_commit"]:
			assert_eq(StateHash.of(active[key]), StateHash.of(before[World.ACTIVE_BATTLE_KEY][key]),
				"resume preserves saved active." + key)


func _slot_hashes() -> Dictionary:
	var result := {}
	for name: String in ["save.json", "save.1.json", "save.2.json"]:
		var path := DIR.path_join(name)
		result[name] = FileAccess.get_sha256(path) if FileAccess.file_exists(path) else "absent"
	return result


func _assert_mount_rotation(previous: Dictionary, plan: Dictionary) -> void:
	var current := _slot_hashes()
	if plan.get("already_committed", false):
		assert_eq(current, previous, "identical saved submission does not rotate")
	else:
		assert_eq(current["save.1.json"], previous["save.json"], "original pending bytes rotate once")
		assert_eq(current["save.2.json"], previous["save.1.json"], "previous backup follows normal retention")
	var envelope: Dictionary = SaveManager.read_envelope(DIR.path_join("save.json"))
	assert_eq(envelope["save_version"], 23)
	assert_eq(StateHash.of(envelope["state"]), StateHash.of(plan["candidate_state"]))


func _place_near_current_resident(town: SkeletonQingheTownScreen, world: Dictionary, id: String) -> bool:
	var npc := CivilProjection.npc(world, id)
	if npc.is_empty(): return false
	for offset: Vector2i in [Vector2i.RIGHT, Vector2i.LEFT, Vector2i.DOWN, Vector2i.UP]:
		var cell: Vector2i = npc["cell"] + offset
		if QingheTownLayout.is_solid(cell, npc["site_id"], npc["floor_id"]): continue
		if not town.restore_navigation({"tile_id": QingheTownLayout.TILE_ID,
				"site_id": npc["site_id"], "floor_id": npc["floor_id"],
				"player_position": QingheTownLayout.cell_center(cell), "transition": "none", "facing_row": 0}): continue
		if town.violent_target_dto(id).get("allowed", false): return true
	return false


func _pending_main() -> SkeletonMain:
	var world := Arrivals.world_at_resident_cell([48, 7])
	assert_false(world.is_empty())
	assert_true(SaveManager.save(DIR, world))
	var main := MAIN.instantiate() as SkeletonMain
	main.set_save_dir(DIR)
	add_child_autofree(main)
	main.set("_state", world.duplicate(true))
	main.set("_last_saved_state", world.duplicate(true))
	var plan := Tx.begin(world, QingheTownLayout.life_geometry(), {"schema_version": 1,
		"target_id": "npc.qinghe.a_he", "site_id": "qinghe.east_teahouse", "floor_id": "floor_1",
		"player_source_cell": [49, 7]}, {"schema_version": 1, "screen": "town", "tile_id": "tile.qinghe.town",
		"site_id": "qinghe.east_teahouse", "floor_id": "floor_1", "player_position_milli": [792000, 120000],
		"transition": "door_in", "facing_row": 1})
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	if plan.get("ok", false): assert_true(main.call("_commit_civilian_plan", plan))
	return main


func _segment(world: Dictionary, attack: bool) -> Dictionary:
	var prepared := Tx.prepare(world, QingheTownLayout.life_geometry())
	var state: Dictionary = prepared["state"]
	var segment: Dictionary = Codec.begin(state)["transcript"]
	var commands: Array[Dictionary] = []
	for id: String in state["draft_pending_actors"]:
		var selected: Array = [] if id == "player" else state["actors"][id]["deck_state"]["candidates"].slice(0, 1)
		commands.append(_command(state, 0, "draft_commit", {"card_instance_ids": selected}, id))
	var stepped := Step.step(state, commands)
	segment = Codec.append_step(segment, state, commands, stepped)["transcript"]
	state = stepped["state"]
	if attack:
		commands = [_command(state, 1, "basic_attack", {"target_id": "a_he"})]
		stepped = Step.step(state, commands)
		segment = Codec.append_step(segment, state, commands, stepped)["transcript"]
		state = stepped["state"]
	return {"payload": Codec.encode_checkpoint(Codec.capture_checkpoint(state)["checkpoint"]), "segment": segment}


func _command(state: Dictionary, seq: int, kind: String, payload: Dictionary, actor_id := "player") -> Dictionary:
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "civilian_host_%s_%d" % [actor_id, seq], "actor_id": actor_id,
		"source": "manual" if actor_id == "player" else "npc",
		"kind": kind, "payload": payload}


func _blocker() -> String:
	var path := DIR.path_join("not_a_directory")
	var file := FileAccess.open(path, FileAccess.WRITE)
	file.store_string("isolated civilian CAS failure")
	file.close()
	return path


func _slots() -> Dictionary:
	var result := {}
	for name: String in ["save.json", "save.1.json", "save.2.json"]:
		var path := DIR.path_join(name)
		result[name] = FileAccess.get_file_as_bytes(path) if FileAccess.file_exists(path) else PackedByteArray()
	return result


func _wipe() -> void:
	var path := ProjectSettings.globalize_path(DIR)
	if not path.replace("\\", "/").ends_with("/test_main_civilian_battle"): return
	var directory := DirAccess.open(path)
	if directory == null: return
	for name: String in directory.get_files(): directory.remove(name)
	DirAccess.remove_absolute(path)


func _expected_current_rich_town(world: Dictionary) -> Dictionary:
	# Derive the ordinary supported-rich Town entry through public owner plans.
	# This is detached setup; it does not alter old pending/source fixtures.
	var cell := QingheTownLayout.EXTERIOR_SPAWN_CELL
	var pose: Dictionary = world.get("qinghe_town", {}).get("player_local_pose", {
		"schema_version": 1, "screen": "town", "tile_id": QingheTownLayout.TILE_ID,
		"site_id": QingheTownLayout.SITE_STREET, "floor_id": QingheTownLayout.FLOOR_EXTERIOR,
		"player_position_milli": [(cell.x * 16 + 8) * 1000, (cell.y * 16 + 8) * 1000],
		"transition": "none", "facing_row": 3}).duplicate(true)
	var response: Dictionary = World.plan_enable_civil_response(world, QingheTownLayout.life_geometry(), pose)
	assert_true(response.get("ok", false), str(response.get("diagnostic", "")))
	if not response.get("ok", false): return {}
	var located: Dictionary = World.plan_set_player_local_pose(response["candidate_state"], QingheTownLayout.life_geometry(), pose)
	assert_true(located.get("ok", false), str(located.get("diagnostic", "")))
	if not located.get("ok", false): return {}
	var pursuit: Dictionary = World.plan_enable_civil_pursuit(located["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(pursuit.get("ok", false), str(pursuit.get("diagnostic", "")))
	if not pursuit.get("ok", false): return {}
	var lu: Dictionary = World.plan_enable_lu_qing_companion(pursuit["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(lu.get("ok", false), str(lu.get("diagnostic", "")))
	if not lu.get("ok", false): return {}
	var injury: Dictionary = World.plan_enable_resident_injury(lu["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(injury.get("ok", false), str(injury.get("diagnostic", "")))
	return injury.get("candidate_state", {})
