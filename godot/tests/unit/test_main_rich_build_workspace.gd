extends GutTest
## Main/View/catalog/reducer/SaveManager integration. Button emissions, explicit
## local position changes and external-writer deltas below are synthetic test
## inputs, not ordinary gameplay, framebuffer or physical-controller evidence.
## No mock projection or mock commit response authorizes a persistent change.

const MAIN := preload("res://labs/skeleton_lab/main.tscn")
const World := preload("res://labs/skeleton_lab/game_state.gd")
const Inventory := preload("res://labs/loot_lab/inventory_v2.gd")
const Martial := preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const RichCatalog := preload("res://labs/loot_lab/rich_build_catalog.gd")
const RichMarket := preload("res://labs/skeleton_lab/build/rich_market.gd")
const TEST_SAVE_DIR := "user://test_main_rich_build_workspace"
const PROFILE := "build.player.p0000000000000000001"
const PROFILE_DECK := "rt.deck.player.p0000000000000000001"


func before_each() -> void:
	_wipe_test_saves()


func after_each() -> void:
	Input.action_release(&"ui_right")
	await get_tree().process_frame
	_wipe_test_saves()


func _wipe_test_saves() -> void:
	var target := ProjectSettings.globalize_path(TEST_SAVE_DIR)
	_remove_test_dir(target)


func _remove_test_dir(target: String) -> void:
	var expected := ProjectSettings.globalize_path(TEST_SAVE_DIR)
	if target != expected and not target.begins_with(expected + "/") and not target.begins_with(expected + "\\"):
		fail_test("refusing to clean a path outside this suite's isolated save directory")
		return
	if not DirAccess.dir_exists_absolute(target): return
	var directory := DirAccess.open(target)
	if directory == null: return
	for name: String in directory.get_files():
		directory.remove(name)
	for name: String in directory.get_directories():
		_remove_test_dir(target.path_join(name))
	DirAccess.remove_absolute(target)


func _settle() -> void:
	for _index in 3:
		await get_tree().process_frame


func _boot(new_game: bool = true) -> SkeletonMain:
	var main := MAIN.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	main.set_run_seed(43)
	add_child_autofree(main)
	# Tests explicitly advance callbacks where relevant. Rendering frame latency
	# must not cause unrelated civil-minute writes between transaction assertions.
	main.set_physics_process(false)
	if new_game:
		main.call("_on_new_game_requested")
		assert_true(main.current_screen() is SkeletonQingheTownScreen)
		if main.current_screen() is SkeletonQingheTownScreen:
			main.current_screen().set_process(false)
	return main


func _disk() -> Dictionary:
	var loaded: Variant = SaveManager.load_latest(TEST_SAVE_DIR, World.save_state_migrations())
	assert_true(loaded is Dictionary)
	return loaded if loaded is Dictionary else {}


func _slot_bytes() -> PackedByteArray:
	return FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json"))


func _assert_saved(main: SkeletonMain) -> void:
	assert_true(World.is_valid(main.game_state()))
	assert_eq(_disk(), main.game_state(), "the complete disk winner equals adopted Main state")


func _open(main: SkeletonMain) -> BuildWorkspaceView:
	main.current_screen().build_workspace_requested.emit()
	var view := main.get("_build_workspace") as BuildWorkspaceView
	assert_not_null(view, "the actual current host mounts one workspace")
	return view


func _listen(view: BuildWorkspaceView, event_name: String) -> Array:
	var requests: Array = []
	view.connect(event_name, func(request: Dictionary) -> void: requests.append(request.duplicate(true)))
	return requests


func _button(view: BuildWorkspaceView, key: String) -> Button:
	for node: Node in view.find_children("*", "Button", true, false):
		if String(node.get_meta("build_focus_key", "")) == key and not node.is_queued_for_deletion():
			return node as Button
	return null


func _press(view: BuildWorkspaceView, key: String) -> void:
	var button := _button(view, key)
	assert_not_null(button, "actual view action exists: " + key)
	if button == null: return
	assert_false(button.disabled, "actual view action is enabled: " + key)
	if not button.disabled:
		button.pressed.emit()


func _save_named(view: BuildWorkspaceView, name: String) -> Dictionary:
	var requests := _listen(view, "profile_save_requested")
	view.request_preview()
	await _settle()
	assert_eq((view.get("_preview") as Dictionary).get("status", ""), "valid", "Main supplied a source-backed preview")
	_press(view, "save")
	var edit := view.get("_name_edit") as LineEdit
	assert_not_null(edit)
	if edit == null: return {}
	edit.text = name
	_press(view, "name:save")
	assert_eq(requests.size(), 1)
	return requests[0] if requests.size() == 1 else {}


func _apply(view: BuildWorkspaceView) -> Dictionary:
	var requests := _listen(view, "profile_apply_requested")
	view.request_preview()
	await _settle()
	# This invokes the same local callback as the view's Apply confirmation, so
	# the pending command exists before Main's synchronous result is delivered.
	view.call("_submit", "apply")
	assert_eq(requests.size(), 1)
	return requests[0] if requests.size() == 1 else {}


func _block_tmp() -> String:
	var target := ProjectSettings.globalize_path(TEST_SAVE_DIR.path_join(SaveManager.TMP_NAME))
	assert_false(FileAccess.file_exists(target))
	assert_eq(DirAccess.make_dir_absolute(target), OK)
	return target


func _assert_failed_save_retained(main: SkeletonMain, view: BuildWorkspaceView,
		before: Dictionary, bytes: PackedByteArray, draft: Dictionary, rng: RngService, cursors: Dictionary) -> Dictionary:
	assert_eq(main.game_state(), before, "failed save adopts no inventory/profile/resource/cursor fragment")
	assert_eq(_slot_bytes(), bytes, "the committed slot bytes remain intact")
	assert_eq(_disk(), before)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(main.get("_world_rng"), rng, "live RNG object is retained until success")
	assert_eq(view.get_draft_selection(), draft)
	var pending: Dictionary = view.get("_pending_command")
	var failed: Dictionary = main.get("_build_failed_operation")
	assert_false(pending.is_empty(), "view retains the exact pending request through host retry")
	assert_false(failed.is_empty(), "Main retains the whole original candidate")
	if not failed.is_empty():
		assert_eq(failed["request"]["request_id"], pending.get("request_id", ""))
		assert_eq(failed["plan"]["pre_state_hash"], StateHash.of(before))
		assert_eq(failed["plan"]["candidate_state"][World.MARTIAL_BUILD_KEY]["next_profile_seq"], before[World.MARTIAL_BUILD_KEY]["next_profile_seq"] + 1)
	assert_true(main.civil_clock_snapshot()["paused"])
	assert_true(is_instance_valid(main.get("_build_retry_layer")))
	return failed


func test_fresh_main_game_commits_v2_pair_while_historical_factory_remains_v1() -> void:
	var main := _boot()
	assert_true(Inventory.is_valid(main.game_state()[World.INVENTORY_KEY]))
	assert_true(Martial.is_valid(main.game_state()[World.MARTIAL_BUILD_KEY]))
	assert_eq(SaveManager.CURRENT_SAVE_VERSION, 23)
	assert_eq(main.game_state()["battles_fought"], 0)
	assert_eq(main.game_state()[World.SETTLEMENT_RECEIPTS_KEY], {})
	assert_eq(main.game_state()[World.RNG_CURSORS_KEY], {})
	_assert_saved(main)
	var historical := World.new_game(43)
	assert_true(LtInventory.is_valid(historical[World.INVENTORY_KEY]))
	assert_false(historical.has(World.MARTIAL_BUILD_KEY))
	assert_eq(SaveManager.read_envelope(TEST_SAVE_DIR.path_join("save.json"))["save_version"], 23)


func test_rich_d01_readiness_uses_real_names_and_rt_hp_without_mutating_state() -> void:
	var main := _boot()
	# Deliberate test positioning, not ordinary travel or input evidence.
	main.game_state()["player_tile"] = "tile.qinghe.mass_grave"
	main.call("_goto_encounter")
	var field := main.current_screen() as SkeletonEncounterTileScreen
	assert_not_null(field)
	if field == null: return
	field.set_process(false)
	var before := StateHash.of(main.game_state())
	var bytes := _slot_bytes()
	var admitted := WorldEncounterSourceRegistry.plan_start(main.game_state())
	assert_true(admitted["ok"])
	if not admitted["ok"]: return
	var template := SkeletonWorldEncounter.load_template("encounter.qinghe.grave_robbers")
	var carrier := SkeletonWorldEncounter.assemble(main.game_state()["player"], template)
	assert_not_null(carrier)
	if carrier == null: return
	main.call("_present_rich_d01_readiness", field)
	var view := main.get("_d01_readiness_view") as D01EncounterReadinessView
	assert_not_null(view)
	if view == null: return
	assert_true(view.is_visible_in_tree())
	assert_string_contains((view.get("_status") as Label).text, "迎战来源可用")
	var units: Array = admitted["request"]["setup_snapshot"]["scenario"]["units"]
	var authored: Array = carrier.to_dict()["units"]
	for index: int in units.size():
		assert_false(units[index].has("display_name"), "rules scenario deliberately has no presentation names")
		assert_eq(units[index]["unit_id"], authored[index]["id"])
		assert_string_contains((view.get("_facts") as Label).text, "%s · 气血 %d" % [authored[index]["character"]["display_name"], units[index]["stats"]["hp"]])
	assert_string_contains((view.get("_facts") as Label).text, "18×12")
	assert_true(main.civil_clock_snapshot()["paused"])
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq(_slot_bytes(), bytes)
	view.close_requested.emit()


func test_town_hud_workspace_discards_clock_debt_and_holds_local_movement() -> void:
	var main := _boot()
	var town := main.current_screen() as SkeletonQingheTownScreen
	var pose: Vector2 = town.get("_player")
	var before := StateHash.of(main.game_state())
	var bytes := _slot_bytes()
	main.set("_civil_tick_phase", 59)
	var view := _open(main)
	if view == null: return
	assert_eq(view.get_parent(), town.get_node("HUD"), "Town CanvasLayer owns the visible workspace")
	assert_true(view.is_visible_in_tree())
	assert_true(town.civil_time_paused())
	assert_eq(main.civil_clock_snapshot()["phase"], 0)
	Input.action_press(&"ui_right")
	for _tick in 120:
		main.call("_physics_process", 1.0 / 60.0)
		town.call("_process", 1.0 / 60.0)
	Input.action_release(&"ui_right")
	assert_eq(town.get("_player"), pose)
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq(_slot_bytes(), bytes)
	view.close_local()
	assert_eq(main.civil_clock_snapshot()["phase"], 0, "paused debt is never caught up after close")
	assert_false(town.civil_time_paused())


func test_actual_view_preview_resolves_card_edit_without_canonical_mutation() -> void:
	var main := _boot()
	var view := _open(main)
	if view == null: return
	var before := main.game_state().duplicate(true)
	var bytes := _slot_bytes()
	var previews := _listen(view, "preview_requested")
	var cards: Array = view.get_draft_selection()["cards"]
	view.request_preview({"kind": "remove_card", "occurrence_id": cards.back()["occurrence_id"]})
	assert_eq(previews.size(), 1)
	assert_eq((view.get("_preview") as Dictionary).get("status", ""), "valid")
	assert_eq(view.get_draft_selection()["cards"].size(), cards.size() - 1)
	assert_true(view.is_dirty())
	assert_eq(previews[0]["base_binding"], StateHash.of(before))
	assert_eq(main.game_state(), before)
	assert_eq(_slot_bytes(), bytes)
	assert_true((view.get("_pending_command") as Dictionary).is_empty())


func test_named_save_allocates_stable_deck_apply_is_separate_and_cold_continue_is_exact() -> void:
	var main := _boot()
	var view := _open(main)
	if view == null: return
	var original := main.game_state().duplicate(true)
	var cards: Array = view.get_draft_selection()["cards"]
	view.request_preview({"kind": "remove_card", "occurrence_id": cards.back()["occurrence_id"]})
	var save_request: Dictionary = await _save_named(view, "清河实配")
	if save_request.is_empty(): return
	var saved := main.game_state().duplicate(true)
	assert_eq(saved[World.MARTIAL_BUILD_KEY]["profiles"][PROFILE]["name"], "清河实配")
	assert_eq(saved[World.MARTIAL_BUILD_KEY]["profiles"][PROFILE]["selection"]["deck_id"], PROFILE_DECK)
	assert_eq(saved[World.MARTIAL_BUILD_KEY]["next_profile_seq"], 2)
	assert_eq(saved[World.MARTIAL_BUILD_KEY]["current"], original[World.MARTIAL_BUILD_KEY]["current"], "Save does not apply")
	assert_eq(saved[World.INVENTORY_KEY], original[World.INVENTORY_KEY])
	assert_eq(view.capture_session()["profile_id"], PROFILE)
	assert_eq(view.get_draft_selection()["deck_id"], PROFILE_DECK)
	_assert_saved(main)
	var saved_bytes := _slot_bytes()
	view.profile_save_requested.emit(save_request.duplicate(true))
	assert_eq(main.game_state(), saved, "duplicate same-ID save cannot allocate another profile")
	assert_eq(_slot_bytes(), saved_bytes)
	var applied_request: Dictionary = await _apply(view)
	if applied_request.is_empty(): return
	var applied := main.game_state().duplicate(true)
	assert_eq(applied[World.MARTIAL_BUILD_KEY]["current_profile_id"], PROFILE)
	assert_eq(applied[World.MARTIAL_BUILD_KEY]["current"]["deck_id"], PROFILE_DECK)
	assert_eq(applied[World.MARTIAL_BUILD_KEY]["current"]["cards"], saved[World.MARTIAL_BUILD_KEY]["profiles"][PROFILE]["selection"]["cards"])
	assert_eq(applied[World.MARTIAL_BUILD_KEY]["profiles"], saved[World.MARTIAL_BUILD_KEY]["profiles"], "Apply does not rewrite a named template")
	assert_eq(applied[World.RNG_CURSORS_KEY], original[World.RNG_CURSORS_KEY])
	assert_false(view.is_dirty())
	_assert_saved(main)
	view.close_local()
	main.call("_open_menu")
	var cold := _boot(false)
	cold.call("_on_continue_requested")
	cold.set_physics_process(false)
	assert_eq(cold.game_state(), applied)
	assert_true(cold.current_screen() is SkeletonQingheTownScreen)
	var cold_view := _open(cold)
	if cold_view != null:
		assert_eq(cold_view.get_draft_selection()["deck_id"], PROFILE_DECK)
		assert_eq(cold_view.capture_session()["profile_id"], PROFILE)


func test_cancel_discards_dirty_local_selection_without_save_rng_or_id_changes() -> void:
	var main := _boot()
	var before := main.game_state().duplicate(true)
	var bytes := _slot_bytes()
	var view := _open(main)
	if view == null: return
	var cards: Array = view.get_draft_selection()["cards"]
	view.request_preview({"kind": "remove_card", "occurrence_id": cards.back()["occurrence_id"]})
	assert_true(view.is_dirty())
	view.close_local()
	assert_null(main.get("_build_workspace"))
	assert_eq(main.game_state(), before)
	assert_eq(_slot_bytes(), bytes)
	var reopened := _open(main)
	if reopened != null:
		assert_eq(reopened.get_draft_selection(), Martial.selection(before[World.MARTIAL_BUILD_KEY], before[World.INVENTORY_KEY]["equipped"]))
		assert_false(reopened.is_dirty())


func test_hidden_and_retired_view_callbacks_cannot_commit_into_a_remounted_session() -> void:
	var main := _boot()
	var view := _open(main)
	if view == null: return
	var before := main.game_state().duplicate(true)
	var bytes := _slot_bytes()
	var draft := view.capture_session()
	draft["name"] = "隐藏回调"
	view.restore_session(draft)
	view.request_preview()
	var requests := _listen(view, "profile_save_requested")
	view.hide()
	view.call("_submit", "save")
	assert_eq(requests.size(), 1, "the actual view establishes a pending correlation before the host refuses hidden lifetime")
	if requests.is_empty(): return
	assert_eq(main.game_state(), before)
	assert_eq(_slot_bytes(), bytes)
	var old_session: String = requests[0]["session_id"]
	main.call("_close_build_workspace")
	var remounted := _open(main)
	if remounted == null: return
	assert_ne(remounted.capture_session()["session_id"], old_session)
	main.call("_on_build_workspace_intent", requests[0], "save", old_session, view)
	main.call("_on_build_workspace_intent", requests[0], "save", remounted.capture_session()["session_id"], view)
	assert_eq(main.game_state(), before)
	assert_eq(_slot_bytes(), bytes)
	assert_eq(remounted.capture_session()["profile_id"], "")


func test_stale_base_reused_request_id_and_authority_fields_refuse_after_a_success() -> void:
	var main := _boot()
	var view := _open(main)
	if view == null: return
	var original: Dictionary = await _save_named(view, "已保存来源")
	if original.is_empty(): return
	var before := main.game_state().duplicate(true)
	var bytes := _slot_bytes()
	var session: String = view.capture_session()["session_id"]
	var stale := original.duplicate(true)
	stale["request_id"] += ":stale"
	stale["name"] = "旧基底"
	main.call("_on_build_workspace_intent", stale, "save", session, view)
	assert_eq(main.get("_build_requests")[stale["request_id"]]["result"]["status"], "rejected")
	var collision := original.duplicate(true)
	collision["name"] = "另一负载复用编号"
	var cached_result: Dictionary = main.get("_build_requests")[original["request_id"]]["result"].duplicate(true)
	main.call("_on_build_workspace_intent", collision, "save", session, view)
	assert_eq(main.get("_build_requests")[original["request_id"]]["result"], cached_result,
		"a conflicting payload cannot poison the cached result for the original successful request")
	view.profile_save_requested.emit(original.duplicate(true))
	assert_eq(main.get("_build_requests")[original["request_id"]]["result"], cached_result)
	var injected := original.duplicate(true)
	injected["request_id"] += ":forged"
	injected["base_binding"] = StateHash.of(before)
	injected["resolved_stats"] = {"attack": 999999}
	main.call("_on_build_workspace_intent", injected, "save", session, view)
	assert_eq(main.game_state(), before)
	assert_eq(_slot_bytes(), bytes)
	assert_eq(main.game_state()[World.MARTIAL_BUILD_KEY]["profiles"].size(), 1)


func test_real_write_failure_retains_full_candidate_pending_draft_and_retry_commits_exactly_once() -> void:
	var main := _boot()
	var rng := main.call("_get_world_rng") as RngService
	var cursors := rng.snapshot_cursors()
	var view := _open(main)
	if view == null: return
	var before := main.game_state().duplicate(true)
	var bytes := _slot_bytes()
	var draft := view.get_draft_selection()
	var blocker := _block_tmp()
	var request: Dictionary = await _save_named(view, "写盘失败后重试")
	assert_push_error("无法打开写")
	if request.is_empty(): return
	var failed := _assert_failed_save_retained(main, view, before, bytes, draft, rng, cursors)
	if failed.is_empty(): return
	var exact_candidate: Dictionary = failed["plan"]["candidate_state"].duplicate(true)
	assert_eq(DirAccess.remove_absolute(blocker), OK)
	main.call("_retry_build_save")
	assert_eq(main.game_state(), exact_candidate)
	_assert_saved(main)
	assert_true((main.get("_build_failed_operation") as Dictionary).is_empty())
	assert_true((view.get("_pending_command") as Dictionary).is_empty())
	assert_eq(view.capture_session()["profile_id"], PROFILE)
	assert_eq(main.game_state()[World.MARTIAL_BUILD_KEY]["next_profile_seq"], 2)
	var success_bytes := _slot_bytes()
	main.call("_retry_build_save")
	view.profile_save_requested.emit(request)
	assert_eq(main.game_state(), exact_candidate)
	assert_eq(_slot_bytes(), success_bytes)


func test_failed_save_resume_editing_keeps_draft_and_new_request_id_can_succeed() -> void:
	var main := _boot()
	var view := _open(main)
	if view == null: return
	var before := main.game_state().duplicate(true)
	var bytes := _slot_bytes()
	var blocker := _block_tmp()
	var first: Dictionary = await _save_named(view, "继续编辑")
	assert_push_error("无法打开写")
	if first.is_empty(): return
	var draft := view.get_draft_selection()
	main.call("_resume_build_editing")
	assert_true((main.get("_build_failed_operation") as Dictionary).is_empty())
	assert_true((view.get("_pending_command") as Dictionary).is_empty())
	assert_eq(view.get_draft_selection(), draft)
	assert_eq(view.capture_session()["name"], "继续编辑")
	assert_eq(main.game_state(), before)
	assert_eq(_slot_bytes(), bytes)
	assert_eq(DirAccess.remove_absolute(blocker), OK)
	var second: Dictionary = await _save_named(view, "继续编辑后保存")
	if second.is_empty(): return
	assert_ne(first["request_id"], second["request_id"], "editing resume submits a new request, preserving failed request identity")
	assert_eq(main.game_state()[World.MARTIAL_BUILD_KEY]["profiles"][PROFILE]["name"], "继续编辑后保存")
	assert_eq(main.game_state()[World.MARTIAL_BUILD_KEY]["next_profile_seq"], 2)
	_assert_saved(main)
	var committed := main.game_state().duplicate(true)
	view.profile_save_requested.emit(first)
	assert_eq(main.game_state(), committed, "replaying the failed ID never allocates after the new success")


func test_disk_cas_external_winner_is_preserved_and_retry_cannot_publish_a_stale_profile() -> void:
	var main := _boot()
	var view := _open(main)
	if view == null: return
	var before := main.game_state().duplicate(true)
	# Explicit synthetic competing writer: the real reducer creates its complete
	# candidate and the real SaveManager publishes it before the losing request.
	var winner: Variant = Reducer.apply(before, [WorldDelta.from_dict({
		"target_path": World.COIN_KEY, "op": "add", "value": 1,
		"source_system": "test.rich_workspace.external_writer", "reason": "synthetic CAS race"})])
	assert_true(winner is Dictionary and World.is_valid(winner))
	assert_true(SaveManager.save(TEST_SAVE_DIR, winner))
	var bytes := _slot_bytes()
	var request: Dictionary = await _save_named(view, "拒绝旧盘基底")
	assert_push_error("latest committed state changed")
	if request.is_empty(): return
	assert_eq(main.game_state(), before)
	assert_eq(_disk(), winner)
	assert_eq(_slot_bytes(), bytes)
	main.call("_retry_build_save")
	assert_push_error("latest committed state changed")
	assert_eq(main.game_state(), before)
	assert_eq(_disk(), winner)
	assert_eq(_slot_bytes(), bytes)
	view.close_local()
	main.call("_on_continue_requested")
	assert_eq(main.game_state(), winner)
	assert_eq(main.game_state()[World.MARTIAL_BUILD_KEY]["profiles"], {})


func _market_request(main: SkeletonMain, row_id: String, request_id: String) -> Dictionary:
	var projection: Dictionary = main.call("_rich_market_projection")
	for row: Dictionary in projection["rows"]:
		if row["row_id"] == row_id:
			return {"schema_version": 1, "session_id": projection["session_id"], "request_id": request_id,
				"base_binding": projection["base_binding"], "content_binding": projection["content_binding"],
				"row_id": row_id, "quote_binding": row["quote_binding"]}
	fail_test("actual source market row was not projected: " + row_id)
	return {}


func test_actual_town_search_sale_fixed_boots_and_owned_huqi_study_use_complete_main_cas() -> void:
	var main := _boot()
	var town := main.current_screen() as SkeletonQingheTownScreen
	# Synthetic local pose at the actual authored outdoor stall. It grants no
	# durable money/ownership; search and every subsequent trade use Main/CAS.
	town.set("_player", SkeletonQingheTownScreen.MARKET_POS)
	town.call("_update_actions")
	assert_true(town.market_context_allowed())
	town.call("_on_scavenge")
	_assert_saved(main)
	var source_id := ""
	for instance_id: String in main.game_state()[World.INVENTORY_KEY]["instances"]:
		if main.game_state()[World.INVENTORY_KEY]["instances"][instance_id]["definition_id"] == "item.curio.zhenlei_fu":
			source_id = instance_id
	assert_ne(source_id, "", "the real Town recipe's guaranteed item is the sale source")
	if source_id.is_empty(): return
	var sale := _market_request(main, "sell:" + source_id, "sale.actual.source")
	if sale.is_empty(): return
	assert_eq(sale.size(), 7, "Main receives only the exact source-bound quote request")
	var before_sale := main.game_state().duplicate(true)
	var before_sale_bytes := _slot_bytes()
	town.set("_player", SkeletonQingheTownScreen.MARKET_POS + Vector2(58, 0))
	town.call("_update_actions")
	assert_false(town.market_context_allowed(), "the exact authored radius boundary is outside market access")
	town.rich_market_requested.emit(sale)
	assert_eq(main.game_state(), before_sale, "a previously projected quote cannot authorize a remote trade")
	assert_eq(_slot_bytes(), before_sale_bytes)
	town.set("_player", SkeletonQingheTownScreen.MARKET_POS)
	town.call("_update_actions")
	var forged_quote := sale.duplicate(true)
	forged_quote["request_id"] = "sale.forged.quote"
	forged_quote["quote_binding"] = "unowned.quote"
	town.rich_market_requested.emit(forged_quote)
	assert_eq(main.game_state(), before_sale)
	assert_eq(_slot_bytes(), before_sale_bytes)
	town.rich_market_requested.emit(sale)
	assert_false(main.game_state()[World.INVENTORY_KEY]["instances"].has(source_id))
	assert_eq(main.game_state()[World.COIN_KEY], 12)
	_assert_saved(main)
	var sale_state := main.game_state().duplicate(true)
	town.rich_market_requested.emit(sale)
	assert_eq(main.game_state(), sale_state, "the same successful sale cannot debit twice")
	var boots := _market_request(main, "buy:market.qinghe.tieyi_feet_quick", "buy.quick.boots")
	if boots.is_empty(): return
	var instance_seq: int = main.game_state()[World.INVENTORY_KEY]["next_instance_seq"]
	town.rich_market_requested.emit(boots)
	var assigned := Inventory.instance_id(instance_seq)
	assert_true(main.game_state()[World.INVENTORY_KEY]["instances"].has(assigned))
	var record: Dictionary = main.game_state()[World.INVENTORY_KEY]["instances"].get(assigned, {})
	assert_eq(record.get("definition_id", ""), "item.rich.tieyi_feet")
	if not record.is_empty():
		assert_eq(record["resolved_affixes"][0]["id"], "affix.qinghe.quick_stitching")
		assert_eq(record["origin"]["kind"], "market_buy")
	_assert_saved(main)
	assert_eq((main.call("_town_context") as Dictionary)["living"]["equipment_count"], 1, "the actual purchased boot instance is counted independently of retained V1 equip intents")
	var manual := _market_request(main, "buy:market.qinghe.huqishi", "buy.huqishi")
	if manual.is_empty(): return
	town.rich_market_requested.emit(manual)
	assert_eq(Inventory.count(main.game_state()[World.INVENTORY_KEY], "item.manual.huqishi"), 1)
	_assert_saved(main)
	var view := _open(main)
	if view == null: return
	var learned := false
	for row: Dictionary in view.get("_projection")["stack_rows"]:
		if row["definition_id"] == "item.manual.huqishi":
			assert_true(row["learn"]["enabled"])
			view.call("_learn", row["learning_action_id"], row["quote_binding"])
			learned = true
			break
	assert_true(learned, "actual owned manual quote was available to the real view")
	assert_true(main.game_state()[World.INVENTORY_KEY]["learned_skills"].has("skill.support.huqishi"))
	assert_eq(Inventory.count(main.game_state()[World.INVENTORY_KEY], "item.manual.huqishi"), 1, "study is nonconsuming")
	assert_eq((main.call("_town_context") as Dictionary)["living"]["equipment_count"], 1, "the held and studied manual is not equipment")
	assert_true((view.get("_pending_command") as Dictionary).is_empty())
	_assert_saved(main)



func _journal_market_button(journal: SkeletonQingheJournal, row_id: String) -> Button:
	for node: Node in journal.find_children("*", "Button", true, false):
		if String(node.get_meta("journal_focus_key", "")) == "rich_market:" + row_id \
				and not node.is_queued_for_deletion():
			return node as Button
	return null


func _journal_market_row(projected: Dictionary, row_id: String) -> Dictionary:
	for row: Dictionary in projected["rows"]:
		if row["row_id"] == row_id:
			return row
	return {}


## Explicit synthetic UI tab input; no quote or transaction bypass.
func _select_journal_market_side(journal: SkeletonQingheJournal, side: String) -> void:
	var tab: Button = null
	for node: Node in journal.find_children("*", "Button", true, false):
		if String(node.get_meta("journal_focus_key", "")) == "rich_market_side:" + side \
				and not node.is_queued_for_deletion():
			tab = node as Button
	assert_not_null(tab)
	if tab == null: return
	tab.grab_focus()
	assert_true(bool(journal.call("_fully_exposed", tab)))
	tab.pressed.emit()
	for _frame in 16:
		await get_tree().process_frame
	assert_eq(String(journal.get("_rich_market_side")), side)


func _reveal_journal_market_button(journal: SkeletonQingheJournal, row_id: String) -> Button:
	var button := _journal_market_button(journal, row_id)
	assert_not_null(button, "the current visible journal projects " + row_id)
	if button == null: return null
	assert_false(button.disabled, "a fresh actual quote enables the next trade")
	if button.disabled: return null
	button.grab_focus()
	journal.call("_reveal_action", button)
	for _frame in 16:
		await get_tree().process_frame
	assert_true(button.is_visible_in_tree())
	assert_true(button.has_focus())
	assert_true(bool(journal.call("_fully_exposed", button)))
	var reading := button.get_meta("journal_required_reading") as Control
	assert_not_null(reading)
	if reading != null:
		assert_true(bool(journal.call("_fully_exposed", reading)))
	return button


func test_visible_journal_refreshes_two_consecutive_real_trades_and_rejects_retired_quotes() -> void:
	var main := _boot()
	var town := main.current_screen() as SkeletonQingheTownScreen
	# Explicit synthetic local pose and button emissions. Actual search, quotes,
	# inventory allocation and both saved transactions still use Main and owners.
	town.set("_player", SkeletonQingheTownScreen.MARKET_POS)
	town.call("_update_actions")
	assert_true(town.market_context_allowed())
	town.call("_on_scavenge")
	_assert_saved(main)
	var source_id := ""
	for instance_id: String in main.game_state()[World.INVENTORY_KEY]["instances"]:
		if main.game_state()[World.INVENTORY_KEY]["instances"][instance_id]["definition_id"] == "item.curio.zhenlei_fu":
			source_id = instance_id
	assert_ne(source_id, "", "the unchanged actual Town recipe guarantees the sale source")
	if source_id.is_empty(): return
	var before_sale := main.game_state().duplicate(true)
	assert_eq(before_sale[World.COIN_KEY], 0, "search grants ownership, not fabricated spending money")
	assert_eq((main.call("_town_context") as Dictionary)["living"]["equipment_count"], 1, "the actual source-defined 镇雷符 has a trinket slot and counts as one owned equipment instance")
	var catalog := RichCatalog.load()
	var expected_sale := RichMarket.plan_sell_v2(before_sale,
		{"kind": "instance", "instance_id": source_id}, catalog)
	assert_true(expected_sale["ok"], str(expected_sale.get("diagnostic", "")))
	if not expected_sale["ok"]: return
	var position := Vector2(town.get("_player"))
	town.call("_open_journal")
	var journal := town.get("_journal") as SkeletonQingheJournal
	assert_not_null(journal)
	if journal == null: return
	journal.open_living_page()
	await _settle()
	var requests: Array[Dictionary] = []
	journal.rich_market_requested.connect(func(request: Dictionary) -> void: requests.append(request.duplicate(true)))
	var initial: Dictionary = (journal.get("_context") as Dictionary)["living"]["rich_market"].duplicate(true)
	assert_eq(initial["base_binding"], StateHash.of(before_sale))
	var buy_row_id := "buy:market.qinghe.tieyi_feet_quick"
	var old_boots := _journal_market_row(initial, buy_row_id)
	assert_false(old_boots.is_empty())
	if old_boots.is_empty(): return
	assert_false(old_boots["enabled"], "this actual purchase is unaffordable before the sale")
	var old_button := _journal_market_button(journal, buy_row_id)
	assert_not_null(old_button)
	if old_button == null: return
	assert_true(old_button.disabled)
	# A synthetic stale replay retains only the actual old display bindings.
	# It provides no selection, price, effect, inventory or receipt authority.
	var retired_quote := {"schema_version": 1, "session_id": initial["session_id"],
		"request_id": "retired.before.sale", "base_binding": initial["base_binding"],
		"content_binding": initial["content_binding"], "row_id": buy_row_id,
		"quote_binding": old_boots["quote_binding"]}
	await _select_journal_market_side(journal, "sell")
	var sale_button := await _reveal_journal_market_button(journal, "sell:" + source_id)
	if sale_button == null: return
	sale_button.pressed.emit()
	assert_eq(requests.size(), 1, "the Journal itself armed and emitted the actual first trade")
	assert_true(bool(journal.get("_living_pending")), "the emitting controls stay latched until safe deferred refresh")
	assert_true(bool(journal.get("_refresh_scheduled")), "Town's public committed-context refresh reaches the visible Journal")
	assert_eq(main.game_state(), expected_sale["candidate_state"])
	_assert_saved(main)
	var sale_state := main.game_state().duplicate(true)
	var sale_bytes := _slot_bytes()
	sale_button.pressed.emit()
	assert_eq(requests.size(), 1, "same-frame double press is blocked by the pending latch")
	assert_eq(main.game_state(), sale_state)
	assert_eq(_slot_bytes(), sale_bytes)
	await _settle()
	assert_false(bool(journal.get("_living_pending")), "the completed sale releases Journal input without close/reopen")
	assert_eq(journal.get("_living_intent"), "")
	assert_true(journal.is_visible_in_tree())
	assert_eq(journal.current_page(), SkeletonQingheJournal.PAGE_LIVING)
	assert_eq(town.get("_journal"), journal)
	var fresh: Dictionary = (journal.get("_context") as Dictionary)["living"]["rich_market"].duplicate(true)
	assert_eq(fresh["base_binding"], StateHash.of(sale_state))
	assert_eq((journal.get("_context") as Dictionary)["living"]["equipment_count"], 0, "selling the actual trinket leaves only the non-equipment medicine")
	assert_ne(fresh["session_id"], initial["session_id"])
	assert_true(_journal_market_row(fresh, "sell:" + source_id).is_empty(), "the sold instance row disappears")
	var fresh_boots := _journal_market_row(fresh, buy_row_id)
	assert_false(fresh_boots.is_empty())
	if fresh_boots.is_empty(): return
	assert_true(fresh_boots["enabled"], "the new source quote reflects money actually earned by the sale")
	assert_ne(fresh_boots["quote_binding"], old_boots["quote_binding"])
	town.rich_market_requested.emit(retired_quote)
	town.rich_market_requested.emit(requests[0])
	assert_eq(main.game_state(), sale_state, "a stale quote and duplicate sale cannot allocate or debit")
	assert_eq(_slot_bytes(), sale_bytes)
	var expected_buy := RichMarket.plan_buy_v2(sale_state, "market.qinghe.tieyi_feet_quick", catalog)
	assert_true(expected_buy["ok"], str(expected_buy.get("diagnostic", "")))
	if not expected_buy["ok"]: return
	await _select_journal_market_side(journal, "buy")
	var buy_button := await _reveal_journal_market_button(journal, buy_row_id)
	if buy_button == null: return
	buy_button.pressed.emit()
	assert_eq(requests.size(), 2, "a second genuine Journal action reaches Main in the same open page")
	assert_eq(requests[1]["base_binding"], StateHash.of(sale_state))
	assert_ne(requests[1]["request_id"], requests[0]["request_id"])
	assert_eq(main.game_state(), expected_buy["candidate_state"])
	_assert_saved(main)
	var bought := main.game_state().duplicate(true)
	var bought_bytes := _slot_bytes()
	assert_eq(bought[World.INVENTORY_KEY]["next_instance_seq"], sale_state[World.INVENTORY_KEY]["next_instance_seq"] + 1)
	assert_eq(bought[World.RNG_CURSORS_KEY], before_sale[World.RNG_CURSORS_KEY])
	town.rich_market_requested.emit(requests[1])
	town.rich_market_requested.emit(retired_quote)
	assert_eq(main.game_state(), bought, "successful purchase retry never allocates a second instance")
	assert_eq(_slot_bytes(), bought_bytes)
	await _settle()
	assert_false(bool(journal.get("_living_pending")))
	assert_true(journal.is_visible_in_tree())
	assert_eq(journal.current_page(), SkeletonQingheJournal.PAGE_LIVING)
	assert_eq(main.current_screen(), town)
	assert_eq(Vector2(town.get("_player")), position, "context refresh does not move the player")
	var final_projection: Dictionary = (journal.get("_context") as Dictionary)["living"]["rich_market"]
	assert_eq(final_projection["base_binding"], StateHash.of(bought))
	assert_true(main.civil_clock_snapshot()["paused"], "the open Journal continues to pause exploration")
	assert_eq((journal.get("_context") as Dictionary)["living"]["equipment_count"], 1, "the still-visible Journal refresh counts the purchased instance")
	_assert_saved(main)

	# The actual sale leaves enough coin for a second fixed variant. Keep all original
	# one-boot/duplicate checks above, then verify quantity rather than definition count.
	var expected_thick := RichMarket.plan_buy_v2(bought, "market.qinghe.tieyi_feet_thick", catalog)
	assert_true(expected_thick["ok"], str(expected_thick.get("diagnostic", "")))
	if not expected_thick["ok"]: return
	var thick_button := await _reveal_journal_market_button(journal, "buy:market.qinghe.tieyi_feet_thick")
	if thick_button == null: return
	thick_button.pressed.emit()
	assert_eq(requests.size(), 3, "a fresh real quote buys the second instance in the same open Journal")
	assert_eq(main.game_state(), expected_thick["candidate_state"])
	_assert_saved(main)
	var two_boots := main.game_state().duplicate(true)
	assert_eq(Inventory.count(two_boots[World.INVENTORY_KEY], "item.rich.tieyi_feet"), 2, "both fixed variants share one definition but remain two owned instances")
	assert_eq(two_boots[World.INVENTORY_KEY]["next_instance_seq"], bought[World.INVENTORY_KEY]["next_instance_seq"] + 1)
	assert_eq(two_boots[World.RNG_CURSORS_KEY], before_sale[World.RNG_CURSORS_KEY])
	await _settle()
	assert_false(bool(journal.get("_living_pending")))
	assert_true(journal.is_visible_in_tree())
	assert_eq(journal.current_page(), SkeletonQingheJournal.PAGE_LIVING)
	assert_eq((main.call("_town_context") as Dictionary)["living"]["equipment_count"], 2)
	assert_eq((journal.get("_context") as Dictionary)["living"]["equipment_count"], 2, "the real visible service projection counts both variants")
	assert_eq(Vector2(town.get("_player")), position)
	_assert_saved(main)
