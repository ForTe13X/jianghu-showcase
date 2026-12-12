extends SceneTree
## Unified entry/trial-return smoke. Synthetic input and terminal fixtures are
## explicit; this is not controller feel, balance or save migration acceptance.

const MENU := "res://labs/skeleton_lab/main.tscn"
const BRIDGE := "res://game/launch/jianghu_start.tscn"
const REALTIME := "res://game/battle/causeway_default.tscn"
const GROUP := "res://game/battle/group_trial_c02.tscn"
const INDOOR := "res://game/battle/indoor_accounts_trial.tscn"
const PROBE := "res://game/launch/tests/route_probe.tscn"
const TEST_SAVE_DIR := "user://tests/unified_launch_smoke_no_world_allocation"
const CanonicalHash = preload("res://core/state_hash.gd")
const INDOOR_ROWS := ["##############", "#....##..#...#", "#............#", "#..#.........#",
	"#........#...#", "#.....#..#...#", ".............#", ".............#",
	"#........#...#", "##############"]
var _checks := 0
var _failures: Array[String] = []


func _initialize() -> void:
	# Inject the test save directory before each real Main._ready, including
	# Main instantiated through the unchanged detached-trial return address.
	node_added.connect(_prepare_test_main)
	_run.call_deferred()


func _prepare_test_main(node: Node) -> void:
	if node is SkeletonMain:
		(node as SkeletonMain).set_save_dir(TEST_SAVE_DIR)
		(node as SkeletonMain).set_run_seed(43)


func _check(condition: bool, description: String) -> void:
	_checks += 1
	if not condition:
		_failures.append(description)
	print("%s %s" % ["PASS" if condition else "FAIL", description])


func _run() -> void:
	var input_map_before := _input_map_snapshot()
	_check(not SaveManager.save_exists(TEST_SAVE_DIR), "the dedicated smoke save directory starts empty")
	if SaveManager.save_exists(TEST_SAVE_DIR):
		_finish()
		return
	_check(String(ProjectSettings.get_setting("application/run/main_scene")) == MENU,
		"startup selects the actual world/save owner menu")
	for path in [MENU, BRIDGE, REALTIME, GROUP, INDOOR]:
		_check(ResourceLoader.exists(path, "PackedScene"), "entry dependency exists: %s" % path)
	var main := (load(MENU) as PackedScene).instantiate() as SkeletonMain
	root.add_child(main)
	current_scene = main
	await _settle_scene()
	var menu := _owned_menu()
	if menu == null:
		_finish()
		return
	_check((menu.get_node("%NewGame") as Button).has_focus(), "fresh startup focuses the actual New journey action")
	_check(main.game_state().is_empty() and not SaveManager.save_exists(TEST_SAVE_DIR),
		"viewing the title does not initialize or save a world")
	_check(_has_pad_button("ui_accept", JOY_BUTTON_A) and _has_pad_button("ui_cancel", JOY_BUTTON_B),
		"the owned Menu supplies controller confirm and cancel")
	menu.show_help()
	_check(not menu.request_training("causeway"), "Help cannot submit a detached training intent")
	await _tap_pad(JOY_BUTTON_START)
	_check(current_scene == main and (menu.get_node("%HelpPanel") as Control).is_visible_in_tree(),
		"Start cannot escape Help or allocate a world")
	await _tap_pad(JOY_BUTTON_B)
	_check((menu.get_node("%HelpButton") as Button).has_focus(), "B closes Help and restores its focus")
	_check(not menu.request_training("unregistered"), "undeclared training identities are refused")
	await _open_training("%RealtimeButton")
	if not _at(REALTIME):
		_finish()
		return
	var battle := current_scene as Control
	_check(String(battle.get("standalone_exit_scene_path")) == BRIDGE,
		"retained Causeway exits through the compatibility return address")
	var draft := battle.get_node("%DraftPanel") as Control
	var first_offer := draft.call("candidate_control", String(draft.get("candidate_instances")[0]), "toggle") as Control
	first_offer.grab_focus()
	await _press_space()
	_check(bool(battle.get("paused")), "Space pauses even while a draft control has focus")
	await _press_space()
	_check(not bool(battle.get("paused")), "Space resumes from the focused pause control")
	# Synthetic terminal fixture tests only the inherited retry UI route.
	var battle_state: Dictionary = battle.get("state")
	battle_state["terminal_result"] = "defeat"
	battle.call("_refresh")
	await create_timer(0.4).timeout
	var terminal := battle.get_node("TerminalCardTrial") as Control
	var retry := terminal.get("_restart_action") as Button
	_check(terminal.visible and retry.visible and retry.has_focus(), "Causeway terminal focuses retry")
	retry.pressed.emit()
	await _settle_scene()
	_check(_at(REALTIME) and String(current_scene.get("state").get("phase", "")) == "draft",
		"retry creates a fresh Causeway draft")
	(current_scene.get_node("%ExitButton") as Button).pressed.emit()
	await _settle_scene()
	if _owned_menu() == null:
		_finish()
		return
	_check(not SaveManager.save_exists(TEST_SAVE_DIR), "Causeway return creates no world save")
	await _open_training("%GroupTrialButton")
	if not _at(GROUP):
		_finish()
		return
	var group := current_scene as Control
	var group_state: Dictionary = group.get("state")
	var actors: Dictionary = group_state.get("actors", {})
	_check(String(group_state.get("scenario_id", "")) == "rt.scenario.c02_initial_auto" and actors.size() == 5,
		"group route mounts its actual five-actor C02 scenario")
	_check(String(actors.get("hero", {}).get("control_mode", "")) == "auto"
		and String(group.get("player_actor_id")) == "hero" and String(group.get("_hero_id")) == "hero",
		"group keeps hero identity independent of its initial auto mode")
	var board := group.get_node("%BoardView") as RtBoardView
	_check(board.canvas.qinghe_c01_environment_art and board.canvas.terrain_rows == [
		".......E", "..#.....", "........", "...#....", "........", "....#...", "........"],
		"C01 art remains restricted to the matching C02 geometry")
	_check(bool(group.get("gamepad_input_enabled")) and not bool(group.get("causeway_gamepad_input_preview")),
		"group uses shared controller input rather than Causeway-only presentation")
	_check(String(group.get("standalone_exit_scene_path")) == BRIDGE, "group preserves the compatibility return address")
	(group.get_node("%ExitButton") as Button).pressed.emit()
	await _settle_scene()
	if _owned_menu() == null:
		_finish()
		return
	await _open_training("%IndoorTrialButton")
	if not _at(INDOOR):
		_finish()
		return
	var room := current_scene as Control
	var room_canvas: Control = room.get("board_view").get("canvas")
	_check(bool(room_canvas.get("orthogonal_projection")) and bool(room_canvas.get("orthogonal_depth_projection")),
		"indoor remains unrotated depth with cardinal input")
	var room_state: Dictionary = room.get("state")
	var room_board: Dictionary = room_state.get("board", {})
	var room_actors: Dictionary = room_state.get("actors", {})
	_check(String(room_state.get("scenario_id", "")) == "rt.scenario.escort_midpoint_trial_v1"
		and String(room_state.get("battle_id", "")) == "rt.battle.escort_roles_comparison_v1",
		"indoor keeps its detached battle and scenario identity")
	_check(int(room_board.get("width", 0)) == 14 and int(room_board.get("height", 0)) == 10
		and room_board.get("terrain", []) == INDOOR_ROWS, "indoor mounts authored14 by10 walls and doors")
	_check(room_actors.size() == 3 and room_actors.has("player") and room_actors.has("looter")
		and room_actors.has("gallery_archer") and String(room.get("_hero_id")) == "player",
		"indoor preserves actual player/gatekeeper/archer identities")
	_check(String(room_actors.get("looter", {}).get("npc_role_profile", {}).get("policy", "")) == "gatekeeper_v1"
		and String(room_actors.get("gallery_archer", {}).get("npc_role_profile", {}).get("policy", "")) == "ranged_post_v1"
		and room_board.get("lightness", {}).get("links", []).size() == 1
		and room_board.get("elevation", {}).get("void_cells", []) == [[9, 5]],
		"indoor retains opt-in roles and authored lightness gap")
	_check(String(room_board.get("movement_commit_policy", "")) == "midpoint_v1"
		and int(room_actors.get("player", {}).get("move_commit_tick", -1)) == 0
		and not bool(room_actors.get("player", {}).get("move_committed", true)),
		"indoor starts clean midpoint movement commitments")
	_check(bool(room.get("gamepad_input_enabled")) and (room.get("_pending_entry") as Dictionary).is_empty(),
		"indoor remains detached with controller input enabled")
	_check(String(room.get("standalone_exit_scene_path")) == BRIDGE, "indoor preserves its compatibility return address")
	var initial_room_hash := CanonicalHash.of(room_state)
	await _tap_pad(JOY_BUTTON_START)
	_check(bool(room.get("paused")) and (room.get("_room_pause") as Button).has_focus(),
		"Start pauses the draft and focuses actual room controls")
	_check(CanonicalHash.of(room.get("state")) == initial_room_hash, "pause preserves draft/ticks/RNG")
	await _tap_pad(JOY_BUTTON_DPAD_DOWN)
	_check((room.get("_room_exit") as Button).has_focus(), "Down reaches indoor return")
	await _tap_pad(JOY_BUTTON_A)
	await _settle_scene()
	if _owned_menu() == null:
		_finish()
		return
	await _open_training("%IndoorTrialButton")
	if not _at(INDOOR):
		_finish()
		return
	room = current_scene as Control
	_check(CanonicalHash.of(room.get("state")) == initial_room_hash, "indoor reentry starts a fresh deterministic draft")
	var room_draft := room.get_node("%DraftPanel") as Control
	var selected := String(room_draft.get("candidate_instances")[0])
	(room_draft.call("candidate_control", selected, "toggle") as Button).grab_focus()
	await _tap_pad(JOY_BUTTON_A)
	_check(room_draft.get("selected_instances") == [selected], "A selects an actual offered card")
	await _tap_pad(JOY_BUTTON_DPAD_DOWN)
	_check((room_draft.get("_confirm") as Button).has_focus(), "Down reaches actual draft confirmation")
	await _tap_pad(JOY_BUTTON_A)
	var action_state: Dictionary = room.get("state")
	_check(String(action_state.get("phase", "")) == "action"
		and action_state["actors"]["player"]["deck_state"]["prepared"] == [selected],
		"confirmation commits the offered card through the inherited draft path")
	await _tap_pad(JOY_BUTTON_START)
	_check(bool(room.get("paused")), "Start pauses actual indoor combat")
	await _tap_pad(JOY_BUTTON_DPAD_DOWN)
	_check((room.get("_room_exit") as Button).has_focus(), "active pause exposes controller return")
	await _tap_pad(JOY_BUTTON_A)
	await _settle_scene()
	if _owned_menu() == null:
		_finish()
		return
	_check((current_scene as SkeletonMain).game_state().is_empty() and not SaveManager.save_exists(TEST_SAVE_DIR),
		"all training visits and returns preserve an unallocated world and empty save directory")
	current_scene.free()
	current_scene = null
	await _bridge_guards()
	_check(_input_map_snapshot() == input_map_before,
		"Menu and all trial visits restore incoming actions/controller events/deadzones")
	_finish()


func _owned_menu() -> SkeletonMenuScreen:
	_check(_at(MENU), "route returns to the actual Main owner")
	if not _at(MENU):
		return null
	var main := current_scene as SkeletonMain
	_check(main.current_screen() is SkeletonMenuScreen, "Main mounts its source-projected title Menu")
	return main.current_screen() as SkeletonMenuScreen


func _open_training(button_name: String) -> void:
	var menu := _owned_menu()
	if menu == null:
		return
	(menu.get_node("%Training") as Button).grab_focus()
	await _tap_pad(JOY_BUTTON_A)
	_check((menu.get_node("%RealtimeButton") as Button).has_focus(), "training opens with the first actual route focused")
	if button_name != "%RealtimeButton":
		await _tap_pad(JOY_BUTTON_DPAD_DOWN)
	if button_name == "%IndoorTrialButton":
		await _tap_pad(JOY_BUTTON_DPAD_DOWN)
	_check((menu.get_node(button_name) as Button).has_focus(), "controller reaches %s" % button_name)
	await _tap_pad(JOY_BUTTON_A)
	await _settle_scene()
	var expected: String = {"%RealtimeButton": REALTIME, "%GroupTrialButton": GROUP, "%IndoorTrialButton": INDOOR}[button_name]
	_check(_at(expected), "A opens the selected detached route")


func _bridge_guards() -> void:
	var bridge := (load(BRIDGE) as PackedScene).instantiate() as Control
	bridge.set("auto_forward", false)
	root.add_child(bridge)
	current_scene = bridge
	_check(not bool(bridge.call("request_destination", PROBE)), "bridge refuses undeclared destinations")
	bridge.set("world_scene_path", "res://game/launch/tests/missing_scene.tscn")
	_check(not bool(bridge.call("request_destination", bridge.get("world_scene_path"))),
		"missing declared entry fails closed")
	_check(not bool(bridge.call("is_transition_pending")) and not (bridge.get_node("%RetryButton") as Button).disabled,
		"missing entry restores a real retry action")
	bridge.set("world_scene_path", PROBE)
	_check(bool(bridge.call("request_destination", PROBE)), "declared probe entry can queue")
	_check(not bool(bridge.call("request_destination", PROBE)), "same-frame duplicate entry cannot queue")
	root.remove_child(bridge)
	var sentinel := Node.new()
	root.add_child(sentinel)
	current_scene = sentinel
	await _settle_scene()
	_check(current_scene == sentinel, "removed bridge cannot redirect a replacement scene")
	bridge.free()
	sentinel.free()
	current_scene = null


func _at(path: String) -> bool:
	return is_instance_valid(current_scene) and current_scene.scene_file_path == path


func _settle_scene() -> void:
	for ignored in range(6):
		await process_frame


func _input_map_snapshot() -> Dictionary:
	var snapshot := {}
	for action_name: StringName in InputMap.get_actions():
		var events: Array[String] = []
		for event: InputEvent in InputMap.action_get_events(action_name):
			events.append("%s|%d|%s" % [event.get_class(), event.device, event.as_text()])
		snapshot[String(action_name)] = {"events": events, "deadzone": InputMap.action_get_deadzone(action_name)}
	return snapshot


func _press_space() -> void:
	var press := InputEventKey.new()
	press.physical_keycode = KEY_SPACE
	press.pressed = true
	Input.parse_input_event(press)
	await process_frame
	var release := InputEventKey.new()
	release.physical_keycode = KEY_SPACE
	Input.parse_input_event(release)
	await process_frame


func _tap_pad(button_index: int) -> void:
	var press := InputEventJoypadButton.new()
	press.device = 0
	press.button_index = button_index as JoyButton
	press.pressed = true
	Input.parse_input_event(press)
	await process_frame
	var release := InputEventJoypadButton.new()
	release.device = 0
	release.button_index = button_index as JoyButton
	Input.parse_input_event(release)
	await process_frame


func _has_pad_button(action_name: String, button_index: int) -> bool:
	var event := InputEventJoypadButton.new()
	event.device = -1
	event.button_index = button_index as JoyButton
	return InputMap.has_action(action_name) and InputMap.action_has_event(action_name, event)


func _finish() -> void:
	print("LAUNCH_SMOKE checks=%d failures=%d" % [_checks, _failures.size()])
	quit(0 if _failures.is_empty() else 1)
