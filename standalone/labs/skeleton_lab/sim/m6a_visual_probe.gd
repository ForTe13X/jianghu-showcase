extends SceneTree

## Replayable framebuffer probe for the mainline M6a port.
##
## Snapshot mode renders four canonical projection fixtures: enabled, HP0
## disabled, equipped-last-copy disabled, and committed receipt.  Their
## prerequisite location/inventory/HP are deliberately injected through
## Reducer/ledger helpers; they are UI state evidence, not a claim that the
## producer played a whole run to reach them.
##
## Demo mode starts from the enabled fixture, mounts the real SkeletonMain,
## focuses and activates the real projected Button, then lets the production
## market_requested -> Main -> planner -> one Reducer batch -> persist -> screen
## replacement path run.  The script is evidence tooling only; it owns no
## projection, pricing, settlement, or save rule.

const ShotRunner = preload("res://labs/skeleton_lab/shot_runner.gd")
const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const TILE_ID := "tile.qinghe.blackwind_foothill"
const ENABLED_ITEM_ID := "item.consumable.duyao_fen"
const EQUIPPED_ITEM_ID := "item.hidden_weapon.dumang_zhen"
const PREFIX := "隐蔽出手"
const FRAMES := 20
const DEMO_ENGINE_FRAMES := 90
const DEMO_CAPTURE_COUNT := 30
const DEMO_CAPTURE_SIZE := Vector2i(640, 360)
const MODE_SNAPSHOT := "snapshot"
const MODE_DEMO := "demo"
const CASE_ENABLED := "enabled"
const CASE_HP0 := "hp0"
const CASE_EQUIPPED := "equipped"
const CASE_RECEIPT := "receipt"
const CASES := [CASE_ENABLED, CASE_HP0, CASE_EQUIPPED, CASE_RECEIPT]

var _screen: SkeletonScreen
var _target: Control
var _frame := 0
var _out := ""
var _case_name := CASE_ENABLED
var _mode := MODE_SNAPSHOT
var _main: SkeletonMain
var _demo_dir := ""
var _demo_save_dir := ""
var _demo_button: Button
var _demo_capture_index := 0
var _demo_intent_count := 0
var _demo_intent_side := ""
var _demo_intent_item_id := ""
var _demo_pre_hash := ""
var _demo_post_hash := ""
var _demo_reload_hash := ""
var _demo_pre_cursors: Dictionary = {}
var _demo_receipt: Dictionary = {}
var _demo_fixture_state: Dictionary = {}


func _initialize() -> void:
	var args := _parse_args(OS.get_cmdline_user_args())
	if args.is_empty():
		quit(2)
		return
	DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
	DisplayServer.window_set_size(DEMO_CAPTURE_SIZE)
	_mode = String(args["mode"])
	if _mode == MODE_DEMO:
		_initialize_demo(args)
		return
	_case_name = String(args["case"])
	_out = String(args["out"])
	var fixture := _fixture(_case_name)
	if fixture.is_empty():
		quit(3)
		return
	var state: Dictionary = fixture["state"]
	var item_defs := SkeletonGameState.load_item_defs()
	var ctx := SkeletonMain.world_context(
		state, SkeletonGameState.load_crime_defs(), item_defs,
		SkeletonGameState.load_status_names(), [], false,
		SkeletonGameState.load_status_resists(), SkeletonGameState.load_loot_tables(),
		BattleAssembler.load_libs(), fixture.get("receipt", {}))
	_screen = (SkeletonMain.SCREENS[SkeletonScreen.WORLD] as PackedScene).instantiate() \
		as SkeletonScreen
	_screen.enter(ctx)
	root.add_child(_screen)


func _process(_delta: float) -> bool:
	if _mode == MODE_DEMO:
		return _process_demo()
	return _process_snapshot()


func _process_snapshot() -> bool:
	_frame += 1
	if _frame == 3:
		_target = _find_target(_screen, _case_name)
		if _target == null:
			push_error("M6a visual fixture: case '%s' has no unique target" % [_case_name])
			quit(4)
			return true
		if _target is BaseButton:
			var expected_disabled := _case_name in [CASE_HP0, CASE_EQUIPPED]
			if (_target as BaseButton).disabled != expected_disabled:
				push_error("M6a visual fixture: case '%s' disabled mismatch" % [_case_name])
				quit(4)
				return true
		var err := ShotRunner.scroll_into_view(_target)
		if not err.is_empty():
			push_error(err)
			quit(4)
			return true
	if _frame < FRAMES:
		return false
	var landing := ShotRunner.landing_error(_target)
	if not landing.is_empty():
		push_error(landing)
		quit(4)
		return true
	var back := _screen.get_node("%Back") as Button
	if not back.visible or back.get_global_rect().end.y > 360.0:
		push_error("M6a visual fixture: fixed Back is not inside 640x360")
		quit(4)
		return true
	var image := root.get_texture().get_image()
	if image.get_width() != 640 or image.get_height() != 360:
		push_error("M6a visual fixture: framebuffer is %dx%d, expected 640x360" % [
			image.get_width(), image.get_height()])
		quit(4)
		return true
	var mkdir_err := DirAccess.make_dir_recursive_absolute(_out.get_base_dir())
	if mkdir_err != OK:
		push_error("M6a visual fixture: cannot create output directory (%d)" % [mkdir_err])
		quit(1)
		return true
	var err := image.save_png(_out)
	if err != OK:
		push_error("M6a visual fixture: save_png failed %d" % err)
		quit(1)
		return true
	print("[m6a visual] case=", _case_name, " target=", _target.get("text"), " -> ", _out,
		" (", image.get_width(), "x", image.get_height(), ")")
	quit(0)
	return true


func _initialize_demo(args: Dictionary) -> void:
	_demo_dir = String(args["demo_dir"])
	_demo_save_dir = String(args["save_dir"])
	if not _prepare_fresh_dir(_demo_dir, "frame") \
			or not _prepare_fresh_dir(_demo_save_dir, "save"):
		quit(3)
		return
	var fixture := _fixture(CASE_ENABLED)
	if fixture.is_empty():
		quit(3)
		return
	var state: Dictionary = (fixture["state"] as Dictionary).duplicate(true)
	state[SkeletonGameState.RNG_CURSORS_KEY] = {
		"world": "123456789", "loot": "-42",
	}
	if not SkeletonGameState.is_valid(state):
		push_error("M6a demo: enabled prerequisite fixture is not a valid GameState")
		quit(3)
		return
	_demo_fixture_state = state
	_demo_pre_hash = StateHash.of(state)
	_demo_pre_cursors = (state[SkeletonGameState.RNG_CURSORS_KEY] as Dictionary).duplicate(true)
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main.set_save_dir(_demo_save_dir)
	_main.set_run_seed(43)
	root.add_child(_main)


func _process_demo() -> bool:
	_frame += 1
	if _frame == 3:
		# Adding Main during SceneTree initialization schedules its _ready for the
		# first engine frame.  Wait for that real startup, then replace only the
		# prerequisite state and enter the production world route.
		if _main.current_screen_id() != SkeletonScreen.MENU:
			return _demo_fail("Main did not complete its real menu startup")
		_main._state = _demo_fixture_state
		_main._world_rng = null
		_main._goto_world()
		_screen = _main.current_screen()
		_screen.market_requested.connect(_on_demo_market_requested)
	if _frame == 10:
		# Establish from the actual top of the world panel so the player can read
		# current place and vitals before the camera follows the action row.
		var scroll := _screen.get_node("%Scroll") as ScrollContainer
		scroll.scroll_vertical = 0
	# Establishing shot: location/vitals at the real post-route scroll origin.
	if _frame >= 12 and _frame <= 17:
		if not _capture_demo_frame():
			return true
	if _frame == 18:
		_screen = _main.current_screen()
		if _screen == null or not is_instance_valid(_screen):
			return _demo_fail("Main no longer owns a live world screen")
		_demo_button = _find_target(_screen, CASE_ENABLED) as Button
		if _demo_button == null or _demo_button.disabled:
			return _demo_fail("enabled fixture has no enabled liquidation button")
		_demo_button.grab_focus()
		var err := ShotRunner.scroll_into_view(_demo_button)
		if not err.is_empty():
			return _demo_fail(err)
	# Decision shot: the focused production button and its full consequence copy.
	if _frame >= 24 and _frame <= 33:
		if _demo_button == null or not _demo_button.has_focus():
			return _demo_fail("liquidation button lost focus before activation")
		var landing := ShotRunner.landing_error(_demo_button)
		if not landing.is_empty():
			return _demo_fail(landing)
		if not _capture_demo_frame():
			return true
	if _frame == 34:
		_send_demo_accept(true)
	if _frame == 35:
		# Drive the focused production Button through the same ui_accept action a
		# keyboard/controller player uses.  Its release emits pressed; Main then
		# persists and replaces the screen synchronously.
		_send_demo_accept(false)
	if _frame == 36:
		_demo_button = null
		_screen = _main.current_screen()
		if not _verify_demo_commit():
			return true
	# Honest post-click beat: the new screen starts at its normal top/focus.
	if _frame >= 37 and _frame <= 40:
		if not _capture_demo_frame():
			return true
	if _frame == 42:
		_target = _find_target(_screen, CASE_RECEIPT)
		if _target == null:
			return _demo_fail("committed screen has no liquidation receipt")
		# This is deterministic camera placement for the evidence clip, not a
		# product claim that the receipt auto-scrolls into view.
		var err := ShotRunner.scroll_into_view(_target)
		if not err.is_empty():
			return _demo_fail(err)
	# Receipt shot: committed state, transient receipt, and fixed Back together.
	if _frame >= 48 and _frame <= 57:
		var landing := ShotRunner.landing_error(_target)
		if not landing.is_empty():
			return _demo_fail(landing)
		if not _capture_demo_frame():
			return true
	if _frame < DEMO_ENGINE_FRAMES:
		return false
	if _demo_capture_index != DEMO_CAPTURE_COUNT:
		return _demo_fail("captured %d frames, expected %d" % [
			_demo_capture_index, DEMO_CAPTURE_COUNT])
	if StateHash.of(_main.game_state()) != _demo_post_hash:
		return _demo_fail("rendering or idle frames mutated the committed state")
	var back := _screen.get_node("%Back") as Button
	if not back.visible or back.disabled or back.get_global_rect().end.y > 360.0:
		return _demo_fail("fixed Back is not usable inside 640x360")
	var summary := {
		"case": "m6a_liquidation_player_path",
		"prerequisite": "canonical_injected_projection_fixture",
		"seed": 43,
		"capture_count": _demo_capture_index,
		"capture_size": [DEMO_CAPTURE_SIZE.x, DEMO_CAPTURE_SIZE.y],
		"pre_hash": _demo_pre_hash,
		"post_hash": _demo_post_hash,
		"reload_hash": _demo_reload_hash,
		"intent_count": _demo_intent_count,
		"intent_side": _demo_intent_side,
		"intent_item_id": _demo_intent_item_id,
		"coin_before": 0,
		"coin_after": int(_main.game_state()[SkeletonGameState.COIN_KEY]),
		"owned_before": 1,
		"owned_after": _owned_count(_main.game_state(), ENABLED_ITEM_ID),
		"wanted_after": int((_main.game_state()["wanted"] as Dictionary)["wanted_points"]),
		"law_heat_after": _current_law_heat(_main.game_state()),
		"rng_cursors_unchanged": _main.game_state().get(
			SkeletonGameState.RNG_CURSORS_KEY, {}) == _demo_pre_cursors,
		"receipt_crime_instance_id": String(_demo_receipt.get("crime_instance_id", "")),
	}
	print("M6A_DEMO_SUMMARY=", JSON.stringify(summary))
	quit(0)
	return true


func _capture_demo_frame() -> bool:
	var image := root.get_texture().get_image()
	if image.get_size() != DEMO_CAPTURE_SIZE:
		_demo_fail("framebuffer is %dx%d, expected 640x360" % [
			image.get_width(), image.get_height()])
		return false
	var path := _demo_dir.path_join("f%04d.png" % [_demo_capture_index])
	var err := image.save_png(path)
	if err != OK:
		_demo_fail("save_png failed %d at %s" % [err, path])
		return false
	_demo_capture_index += 1
	return true


func _verify_demo_commit() -> bool:
	if _demo_intent_count != 1 \
			or _demo_intent_side != SkeletonMarket.SIDE_LIQUIDATE \
			or _demo_intent_item_id != ENABLED_ITEM_ID:
		_demo_fail("button did not emit exactly one side+item liquidation intent")
		return false
	var state: Dictionary = _main.game_state()
	if int(state[SkeletonGameState.COIN_KEY]) != 1 \
			or _owned_count(state, ENABLED_ITEM_ID) != 0 \
			or int((state["wanted"] as Dictionary)["wanted_points"]) != 20 \
			or _current_law_heat(state) != 500:
		_demo_fail("committed state does not match coin/item/wanted/heat aftermath")
		return false
	if state.get(SkeletonGameState.RNG_CURSORS_KEY, {}) != _demo_pre_cursors:
		_demo_fail("zero-RNG liquidation changed RNG cursors")
		return false
	_demo_post_hash = StateHash.of(state)
	if _demo_post_hash.is_empty() or _demo_post_hash == _demo_pre_hash:
		_demo_fail("committed state hash is empty or unchanged")
		return false
	_demo_receipt = ((_screen as SkeletonWorldScreen)._market.get(
		"receipt", {}) as Dictionary).duplicate(true)
	if String(_demo_receipt.get("crime_instance_id", "")) != "crime#000001" \
			or int(_demo_receipt.get("coin_before", -1)) != 0 \
			or int(_demo_receipt.get("coin_after", -1)) != 1:
		_demo_fail("post-commit screen receipt is missing canonical settlement fields")
		return false
	var loaded_v: Variant = SaveManager.load_latest(
		_demo_save_dir, SkeletonGameState.save_state_migrations())
	if not (loaded_v is Dictionary):
		_demo_fail("committed save cannot be reloaded")
		return false
	_demo_reload_hash = StateHash.of(loaded_v as Dictionary)
	if _demo_reload_hash != _demo_post_hash:
		_demo_fail("save reload hash differs from committed state")
		return false
	return true


func _on_demo_market_requested(side: String, item_id: String) -> void:
	_demo_intent_count += 1
	_demo_intent_side = side
	_demo_intent_item_id = item_id


func _send_demo_accept(pressed: bool) -> void:
	var event := InputEventAction.new()
	event.action = "ui_accept"
	event.pressed = pressed
	Input.parse_input_event(event)


func _demo_fail(message: String) -> bool:
	push_error("M6a demo: " + message)
	quit(4)
	return true


func _prepare_fresh_dir(path: String, label: String) -> bool:
	var err := DirAccess.make_dir_recursive_absolute(path)
	if err != OK:
		push_error("M6a demo: cannot create %s directory '%s' (%d)" % [label, path, err])
		return false
	var dir := DirAccess.open(path)
	if dir == null:
		push_error("M6a demo: cannot open %s directory '%s'" % [label, path])
		return false
	if not dir.get_files().is_empty() or not dir.get_directories().is_empty():
		push_error("M6a demo: %s directory must be fresh and empty: %s" % [label, path])
		return false
	return true


func _parse_args(argv: PackedStringArray) -> Dictionary:
	var out := {
		"mode": MODE_SNAPSHOT, "case": CASE_ENABLED, "out": "",
		"demo_dir": "", "save_dir": "",
	}
	var snapshot_option_seen := false
	var i := 0
	while i < argv.size():
		match argv[i]:
			"--case":
				snapshot_option_seen = true
				i += 1
				if i >= argv.size() or not CASES.has(argv[i]):
					push_error("M6a visual fixture: --case must be one of %s" % [CASES])
					return {}
				out["case"] = argv[i]
			"--out":
				snapshot_option_seen = true
				i += 1
				if i >= argv.size() or argv[i].is_empty():
					push_error("M6a visual fixture: --out requires a path")
					return {}
				out["out"] = argv[i]
			"--demo-dir":
				i += 1
				if i >= argv.size() or argv[i].is_empty():
					push_error("M6a visual fixture: --demo-dir requires a path")
					return {}
				out["demo_dir"] = argv[i]
			"--save-dir":
				i += 1
				if i >= argv.size() or argv[i].is_empty():
					push_error("M6a visual fixture: --save-dir requires a path")
					return {}
				out["save_dir"] = argv[i]
			_:
				push_error("M6a visual fixture: unknown argument '%s'" % [argv[i]])
				return {}
		i += 1
	if not String(out["demo_dir"]).is_empty():
		if snapshot_option_seen or String(out["save_dir"]).is_empty():
			push_error("M6a visual fixture: demo mode requires --demo-dir + --save-dir and no --case/--out")
			return {}
		out["mode"] = MODE_DEMO
		for key in ["demo_dir", "save_dir"]:
			var path := String(out[key])
			out[key] = ProjectSettings.globalize_path(path) if path.begins_with("res://") else path
			if not String(out[key]).is_absolute_path():
				push_error("M6a visual fixture: --%s must be absolute or res://" % [
					String(key).replace("_", "-")])
				return {}
		return out
	if not String(out["save_dir"]).is_empty():
		push_error("M6a visual fixture: --save-dir is only valid with --demo-dir")
		return {}
	if String(out["out"]).is_empty():
		out["out"] = ProjectSettings.globalize_path(
			"res://../reports/raw/se2/m6a_%s_mainline_port.png" % [out["case"]])
	else:
		out["out"] = ProjectSettings.globalize_path(String(out["out"])) \
			if String(out["out"]).begins_with("res://") else String(out["out"])
	return out


func _owned_count(state: Dictionary, item_id: String) -> int:
	return int(((state["inventory"] as Dictionary)["owned"] as Dictionary).get(item_id, 0))


func _current_law_heat(state: Dictionary) -> int:
	var tile_id := String(state["player_tile"])
	return int(((((state["world"] as Dictionary)["tiles"] as Dictionary)[tile_id]
		as Dictionary).get("law_heat", -1)))


func _fixture(which: String) -> Dictionary:
	var state := SkeletonGameState.new_game(43)
	state = _place_at_venue(state)
	if state.is_empty():
		return {}
	var item_id := EQUIPPED_ITEM_ID if which == CASE_EQUIPPED else ENABLED_ITEM_ID
	state = _grant(state, item_id)
	if state.is_empty():
		return {}
	if which == CASE_HP0:
		var down: Variant = Reducer.apply(state, [WorldDelta.from_dict({
			"target_path": "player.stats.hp", "op": "set", "value": 0,
			"source_system": "visual_fixture", "reason": "hp0_disabled_case",
		})])
		if down == null:
			push_error("M6a visual fixture: hp0 reducer batch failed")
			return {}
		state = down as Dictionary
	elif which == CASE_EQUIPPED:
		var item: LtItemDef = SkeletonGameState.load_item_defs()[item_id]
		var equipped: Variant = Reducer.apply(state, LtLootLedger.equip(state, item, item.equip_slot))
		if equipped == null:
			push_error("M6a visual fixture: equip ledger batch failed")
			return {}
		state = equipped as Dictionary
	elif which == CASE_RECEIPT:
		var crimes := SkeletonGameState.load_crime_defs()
		var planned: Variant = SkeletonMarket.plan_liquidation(state, item_id, "crime#000001", crimes)
		var committed: Variant = SkeletonMain._commit_liquidation_plan(state, planned, crimes)
		if not (committed is Dictionary):
			push_error("M6a visual fixture: committed receipt path failed")
			return {}
		var receipt: Dictionary = committed["settlement"]
		receipt["display_name"] = SkeletonMain._item_name(
			SkeletonGameState.load_item_defs(), item_id)
		return {"state": committed["state"], "receipt": receipt}
	return {"state": state, "receipt": {}}


func _place_at_venue(state: Dictionary) -> Dictionary:
	var moved: Variant = Reducer.apply(state, [
		WorldDelta.from_dict({
			"target_path": "player_tile", "op": "set", "value": TILE_ID,
			"source_system": "visual_fixture", "reason": "place_at_authored_venue",
		}),
		WorldDelta.from_dict({
			"target_path": WorldDelta.join_segments(["world", "tiles", TILE_ID, "visibility"]),
			"op": "set", "value": "known",
			"source_system": "visual_fixture", "reason": "player_knows_current_tile",
		}),
	])
	if moved == null:
		push_error("M6a visual fixture: venue reducer batch failed")
		return {}
	return moved as Dictionary


func _grant(state: Dictionary, item_id: String) -> Dictionary:
	var deltas: Variant = LtLootLedger.grant(state, {"items": [item_id], "from_table": ""})
	if not (deltas is Array):
		push_error("M6a visual fixture: real ledger grant failed")
		return {}
	var granted: Variant = Reducer.apply(state, deltas as Array)
	if granted == null:
		push_error("M6a visual fixture: grant reducer batch failed")
		return {}
	return granted as Dictionary


func _find_target(node: Node, which: String) -> Control:
	var hits: Array[Control] = []
	if which == CASE_RECEIPT and node is Label and (node as Label).text.begins_with(PREFIX):
		hits.append(node as Label)
	elif which != CASE_RECEIPT and node is Button and (node as Button).text.begins_with(PREFIX):
		hits.append(node as Button)
	for child in node.get_children():
		var found := _find_target(child, which)
		if found != null:
			hits.append(found)
	if hits.size() > 1:
		push_error("M6a visual fixture: case '%s' has %d targets" % [which, hits.size()])
		return null
	return hits[0] if hits.size() == 1 else null
