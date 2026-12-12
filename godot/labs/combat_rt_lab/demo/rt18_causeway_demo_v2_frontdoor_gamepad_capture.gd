extends Node
## SYNTHETIC controller route for the opt-in RT-18 front-door demo.
## It injects joypad events through Godot's input path. It does not call combat
## commands, change canonical state, emit UI signals, or pretend to be a person.

@export_enum("first_exchange", "terminal_exit", "terminal_replay") var capture_goal := "first_exchange"
@export var showcase_three_card_draft := false

const MAX_FRAMES := 7200
const MAX_MENU_STEPS := 8
const MAX_DRAFT_STEPS := 18
const DEVICE := 0

var _frame := 0
var _stage := "boot"
var _stage_frame := 0
var _not_before := 0
var _nav_steps := 0
var _held_buttons: Dictionary = {}
var _held_axes: Dictionary = {}
var _button_presses := 0
var _axis_presses := 0
var _menu: Control
var _session: RtBattleSession
var _terminal_card: Control
var _overlay_backing: ColorRect
var _overlay_label: Label
var _first_offer := ""
var _showcase_current_draft := false
var _showcase_draft_committed := false
var _showcase_offer_ids: Array[String] = []
var _showcase_pick_index := 1
var _showcase_committed_order: Array[String] = []
var _showcase_play_inputs := 0
var _showcase_card_plays_started := 0
var _hero_start := Vector2i(-1, -1)
var _hero_cell := Vector2i(-1, -1)
var _guard_cell := Vector2i(-1, -1)
var _guard_observed := false
var _move_observed := false
var _attack_observed := false
var _attack_before := ""
var _last_action_frame := -100000
var _last_guard_tick := -100000
var _last_basic_tick := -100000
var _observed_actions: Dictionary = {}
var _terminal_result := ""
var _terminal_session_id := 0
var _last_paused := false
var _failed := false


func _ready() -> void:
	process_priority = -200
	# The Start button replaces its scene. Keep this observer and its log alive.
	call_deferred("_become_persistent")


func _become_persistent() -> void:
	if not is_inside_tree():
		return
	reparent(get_tree().root)
	var overlay := CanvasLayer.new()
	overlay.name = "SyntheticGamepadCaptureLabel"
	overlay.layer = 100
	add_child(overlay)
	var backing := ColorRect.new()
	_overlay_backing = backing
	backing.position = Vector2(2, 35)
	backing.size = Vector2(63, 14)
	backing.color = Color("#081519e0")
	backing.mouse_filter = Control.MOUSE_FILTER_IGNORE
	overlay.add_child(backing)
	_overlay_label = Label.new()
	_overlay_label.position = Vector2(4, 35)
	_overlay_label.size = Vector2(60, 14)
	_overlay_label.text = "SYNTH PAD"
	_overlay_label.add_theme_font_size_override("font_size", 8)
	_overlay_label.add_theme_color_override("font_color", Color("#f0d19b"))
	_overlay_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	overlay.add_child(_overlay_label)
	_menu = _find_menu()
	if _menu == null:
		_fail("front door is absent from the capture tree")
		return
	_log("scene_open_observed", {"scene": _scene_path(), "capture_goal": capture_goal,
		"input_device": DEVICE, "ui_accept_mapped": InputMap.has_action("ui_accept"),
		"ui_cancel_mapped": InputMap.has_action("ui_cancel")})
	var accept_events: Array[String] = []
	for mapped_event in InputMap.action_get_events("ui_accept"):
		accept_events.append(mapped_event.as_text())
	_log("ui_accept_bindings_observed", {"events": accept_events})
	_set_stage("menu_hold")


func _physics_process(_delta: float) -> void:
	if _stage in ["boot", "failed", "done"]:
		return
	_frame += 1
	_release_due_inputs()
	if is_instance_valid(_session) and _session.paused != _last_paused:
		_last_paused = _session.paused
		_log("pause_observed" if _last_paused else "resume_observed",
			{"pause_reasons": _session.pause_reasons.duplicate(true),
			"combat_tick": _combat_tick(), "stage": _stage})
	if _frame > MAX_FRAMES:
		_fail("capture exceeded %d physics frames" % MAX_FRAMES)
		return
	if _frame < _not_before:
		return
	match _stage:
		"menu_hold":
			if _frame - _stage_frame >= 45:
				_set_stage("menu_focus_controls")
		"menu_focus_controls":
			if _navigate_to(_menu_button("ControlsButton"), JOY_BUTTON_DPAD_DOWN,
					MAX_MENU_STEPS):
				_set_stage("menu_open_controls")
		"menu_open_controls":
			_tap_button(JOY_BUTTON_A)
			_set_stage("menu_wait_controls")
		"menu_wait_controls":
			var controls := _menu.get_node_or_null("ControlsLayer") as Control
			if controls != null and controls.visible and _frame - _stage_frame >= 45:
				_log("controls_open_observed", {"focus": _focus_name()})
				_set_stage("menu_close_controls")
		"menu_close_controls":
			_tap_button(JOY_BUTTON_B)
			_set_stage("menu_wait_closed")
		"menu_wait_closed":
			var controls := _menu.get_node_or_null("ControlsLayer") as Control
			if controls != null and not controls.visible and _frame - _stage_frame >= 15:
				_log("controls_closed_observed", {"focus": _focus_name()})
				_set_stage("menu_focus_start")
		"menu_focus_start":
			if _navigate_to(_menu_button("StartButton"), JOY_BUTTON_DPAD_UP,
					MAX_MENU_STEPS):
				_set_stage("menu_press_start")
		"menu_press_start":
			_tap_button(JOY_BUTTON_A)
			_set_stage("wait_battle")
		"wait_battle":
			var battle := get_tree().current_scene as RtBattleSession
			if battle != null and not battle.state.is_empty():
				_session = battle
				if not battle.causeway_gamepad_input_preview:
					_fail("front-door battle did not enable the opt-in controller map")
					return
				_log("battle_scene_observed", {"scene": _scene_path(),
					"phase": String(battle.state.get("phase", "")),
					"battle_id": String(battle.state.get("battle_id", "")),
					"content_hash": String(battle.state.get("content_hash", "")),
					"world_seed": int(battle.state.get("world_seed", -1))})
				_set_stage("draft_wait_focus")
		"draft_wait_focus":
			_wait_first_offer_focus()
		"draft_select_first":
			_tap_button(JOY_BUTTON_A)
			_set_stage("draft_wait_selected")
		"draft_wait_selected":
			if _session.draft_panel.selected_instances.has(_first_offer):
				_log("draft_selection_observed", {"instance_id": _first_offer,
					"selected_order": _session.draft_panel.selected_instances.duplicate(),
					"focus": _focus_name()})
				_set_stage("draft_focus_next" if _showcase_current_draft else "draft_focus_confirm")
		"draft_focus_next":
			var next_id := _showcase_offer_ids[_showcase_pick_index]
			if _navigate_to(_session.draft_panel.candidate_control(next_id, "toggle"),
					JOY_BUTTON_DPAD_DOWN, MAX_DRAFT_STEPS):
				_set_stage("draft_select_next")
		"draft_select_next":
			_tap_button(JOY_BUTTON_A)
			_set_stage("draft_wait_next_selected")
		"draft_wait_next_selected":
			var selected_id := _showcase_offer_ids[_showcase_pick_index]
			if _session.draft_panel.selected_instances.has(selected_id):
				_log("showcase_draft_selection_observed", {"instance_id": selected_id,
					"selected_order": _session.draft_panel.selected_instances.duplicate(),
					"focus": _focus_name()})
				_showcase_pick_index += 1
				_set_stage("draft_focus_next" if _showcase_pick_index < 3
					else "draft_focus_reorder")
		"draft_focus_reorder":
			var third_id := _showcase_offer_ids[2]
			if _navigate_to(_session.draft_panel.candidate_control(third_id, "up"),
					JOY_BUTTON_DPAD_RIGHT, MAX_DRAFT_STEPS):
				_set_stage("draft_press_reorder")
		"draft_press_reorder":
			_tap_button(JOY_BUTTON_A)
			_set_stage("draft_wait_reordered")
		"draft_wait_reordered":
			var expected: Array[String] = [
				_showcase_offer_ids[0], _showcase_offer_ids[2], _showcase_offer_ids[1]]
			if _session.draft_panel.selected_instances == expected:
				_showcase_committed_order = expected.duplicate()
				_log("showcase_draft_reorder_observed", {"selected_order": expected,
					"focus": _focus_name()})
				_set_stage("draft_reorder_return_toggle")
		"draft_reorder_return_toggle":
			if _navigate_to(_session.draft_panel.candidate_control(
					_showcase_offer_ids[2], "toggle"),
					JOY_BUTTON_DPAD_LEFT, MAX_DRAFT_STEPS):
				_set_stage("draft_focus_confirm")
		"draft_focus_confirm":
			if _navigate_to(_session.draft_panel.get("_confirm") as Button,
					JOY_BUTTON_DPAD_DOWN, MAX_DRAFT_STEPS):
				_set_stage("draft_press_confirm")
		"draft_press_confirm":
			if _showcase_current_draft \
					and _session.draft_panel.selected_instances != _showcase_committed_order:
				_fail("showcase three-card order changed before confirmation")
				return
			_tap_button(JOY_BUTTON_A)
			_set_stage("draft_wait_action")
		"draft_wait_action":
			if String(_session.state.get("phase", "")) == "action":
				if _showcase_current_draft:
					var prepared_cards: Array = _hero().get("deck_state", {}).get("prepared", [])
					if prepared_cards != _showcase_committed_order:
						_fail("showcase three-card order was not committed")
						return
					_showcase_draft_committed = true
					_showcase_current_draft = false
					_log("showcase_three_card_commit_observed", {
						"prepared": prepared_cards.duplicate(), "combat_tick": _combat_tick()})
				_log("draft_commit_observed", {"phase": "action",
					"combat_tick": int(_session.state.get("combat_tick", -1)),
					"prepared": _hero().get("deck_state", {}).get("prepared", []).duplicate(),
					"focus": _focus_name()})
				if capture_goal != "first_exchange" and _attack_observed:
					_set_stage("battle_to_terminal")
				else:
					_hero_start = _hero_position()
					_set_stage("battle_release_ui_focus")
		"battle_release_ui_focus":
			if _session.paused:
				return
			if _focus_is_battle_ui():
				_tap_button(JOY_BUTTON_BACK)
				_not_before = _frame + 6
			else:
				_log("combat_focus_clear_observed", {"focus": _focus_name()})
				_set_stage("battle_move")
		"battle_move":
			if _focus_is_battle_ui():
				_fail("battle UI retained focus during controller movement")
				return
			_tap_button(JOY_BUTTON_DPAD_RIGHT)
			_log("move_input_sent", {"from": _cell_array(_hero_start),
				"combat_tick": _combat_tick()})
			_set_stage("battle_wait_move")
		"battle_wait_move":
			_record_combat_observations()
			if _hero_position() != _hero_start:
				_move_observed = true
				_log("move_result_observed", {"from": _cell_array(_hero_start),
					"to": _cell_array(_hero_position()), "combat_tick": _combat_tick()})
				_set_stage("battle_guard")
		"battle_guard":
			if _hero_idle():
				_set_axis(JOY_AXIS_TRIGGER_LEFT, 1.0, 18)
				_log("guard_input_sent", {"combat_tick": _combat_tick()})
				_set_stage("battle_wait_guard")
		"battle_wait_guard":
			_record_combat_observations()
			if bool(_hero().get("is_guarding", false)):
				_guard_observed = true
				_log("guard_result_observed", {"combat_tick": _combat_tick(),
					"is_guarding": true})
				_set_stage("battle_release_guard")
		"battle_release_guard":
			_neutral_axis(JOY_AXIS_TRIGGER_LEFT)
			if not bool(_hero().get("is_guarding", false)):
				_log("guard_release_observed", {"combat_tick": _combat_tick()})
				_set_stage("battle_approach")
		"battle_approach":
			_record_combat_observations()
			_drive_to_first_attack()
		"battle_wait_attack":
			_record_combat_observations()
			if _attack_observed and _frame - _stage_frame >= 75:
				if showcase_three_card_draft:
					_set_stage("showcase_play_cards")
				elif capture_goal == "first_exchange":
					_complete()
				else:
					_set_stage("battle_to_terminal")
		"showcase_play_cards":
			_record_combat_observations()
			if _showcase_card_plays_started >= 3:
				_set_stage("showcase_hold")
			elif String(_session.state.get("phase", "")) != "action":
				_fail("showcase left action before three prepared cards were played")
			else:
				_drive_long_battle()
		"showcase_hold":
			_record_combat_observations()
			if _frame - _stage_frame >= 90:
				if capture_goal == "first_exchange":
					_complete()
				else:
					_set_stage("battle_to_terminal")
		"battle_to_terminal":
			_record_combat_observations()
			if _terminal_result_observed():
				_set_stage("terminal_hold")
			elif String(_session.state.get("phase", "")) == "draft":
				_log("repeat_draft_observed", {"combat_tick": _combat_tick(),
					"focus": _focus_name()})
				_set_stage("draft_wait_focus")
			else:
				_drive_long_battle()
		"terminal_hold":
			if _frame - _stage_frame >= 60:
				_set_stage("terminal_focus_action")
		"terminal_focus_action":
			var action := _terminal_button()
			if action == null:
				_fail("terminal action button is missing")
			elif action == get_viewport().gui_get_focus_owner():
				_set_stage("terminal_press_action")
			else:
				_navigate_to(action, JOY_BUTTON_DPAD_DOWN, MAX_MENU_STEPS)
		"terminal_press_action":
			_tap_button(JOY_BUTTON_A)
			_set_stage("terminal_wait_navigation")
		"terminal_wait_navigation":
			_observe_terminal_navigation()
		"post_navigation_hold":
			if _frame - _stage_frame >= 75:
				_complete()
	if _frame - _stage_frame > 900 and _stage not in ["battle_to_terminal"]:
		_fail("stage timeout: " + _stage)


func _wait_first_offer_focus() -> void:
	if not is_instance_valid(_session) or _session.state.is_empty():
		return
	if String(_session.state.get("phase", "")) != "draft":
		return
	var offered: Array = _session.draft_panel.candidate_instances
	if offered.is_empty():
		return
	_first_offer = String(offered[0])
	var first := _session.draft_panel.candidate_control(_first_offer, "toggle")
	if first == get_viewport().gui_get_focus_owner():
		_showcase_current_draft = showcase_three_card_draft and not _showcase_draft_committed
		if _showcase_current_draft:
			if offered.size() < 3:
				_fail("showcase draft has fewer than three offers")
				return
			_showcase_offer_ids.clear()
			for index in range(3):
				_showcase_offer_ids.append(String(offered[index]))
			_showcase_pick_index = 1
		_log("draft_focus_observed", {"first_offer": _first_offer,
			"offered_count": offered.size(), "focus": _focus_name(),
			"combat_tick": _combat_tick()})
		_set_stage("draft_select_first")


func _navigate_to(target: Control, direction: int, max_steps: int) -> bool:
	if target == null or not is_instance_valid(target) or not target.is_visible_in_tree():
		_fail("focus target is absent at stage " + _stage)
		return false
	if get_viewport().gui_get_focus_owner() == target:
		_log("focus_target_observed", {"target": target.name, "steps": _nav_steps})
		return true
	if _nav_steps >= max_steps:
		_fail("D-pad navigation could not reach %s from %s" % [target.name,
			_focus_name()])
		return false
	_tap_button(direction)
	_nav_steps += 1
	_not_before = _frame + 6
	return false


func _drive_to_first_attack() -> void:
	if _session.paused or _frame - _last_action_frame < 7 or not _hero_idle():
		return
	if _focus_is_battle_ui():
		_tap_button(JOY_BUTTON_BACK)
		_last_action_frame = _frame
		return
	var hero := _hero_position()
	var foe := _guard_position()
	if absi(hero.x - foe.x) + absi(hero.y - foe.y) == 1:
		_attack_before = String(_hero().get("action_id", ""))
		_tap_button(JOY_BUTTON_A)
		_log("attack_input_sent", {"combat_tick": _combat_tick(),
			"hero_cell": _cell_array(hero), "guard_cell": _cell_array(foe)})
		_last_action_frame = _frame
		_set_stage("battle_wait_attack")
		return
	var step := _next_step_to_adjacent(hero, foe)
	if step == Vector2i.ZERO:
		return
	_tap_button(_button_for_step(step))
	_last_action_frame = _frame


func _drive_long_battle() -> void:
	if _session.paused or _frame - _last_action_frame < 7 or not _hero_idle():
		return
	if _focus_is_battle_ui():
		_tap_button(JOY_BUTTON_BACK)
		_last_action_frame = _frame
		return
	var hero := _hero_position()
	var foe := _guard_position()
	var delta := foe - hero
	var distance := absi(delta.x) + absi(delta.y)
	var guard := _guard()
	var tick := _combat_tick()
	if distance == 1 and String(guard.get("action_phase", "")) == "windup" \
			and tick - _last_guard_tick >= 110:
		_set_axis(JOY_AXIS_TRIGGER_LEFT, 1.0, 16)
		_last_guard_tick = tick
		_last_action_frame = _frame + 16
		return
	var hero_state := _hero()
	var deck: Dictionary = hero_state.get("deck_state", {})
	var prepared: Array = deck.get("prepared", [])
	if not prepared.is_empty():
		var instance_id := String(prepared[0])
		var skill_id := String(deck.get("skill_by_instance", {}).get(instance_id, ""))
		var skill: Dictionary = _session.state.get("skills", {}).get(skill_id, {})
		if int(skill.get("qi_cost", 0)) > int(hero_state.get("stats", {}).get("qi", 0)):
			_tap_button(JOY_BUTTON_Y)
			_last_action_frame = _frame
			return
		if distance >= 1 and distance <= int(skill.get("range_cells", 0)) \
				and ((delta.x == 0) != (delta.y == 0)):
			if showcase_three_card_draft and _showcase_committed_order.has(instance_id):
				_showcase_play_inputs += 1
				_log("showcase_play_input_sent", {"instance_id": instance_id,
					"slot": _showcase_committed_order.find(instance_id) + 1,
					"skill_id": skill_id, "combat_tick": tick,
					"input_count": _showcase_play_inputs})
			_tap_button(JOY_BUTTON_X)
			_last_action_frame = _frame
			return
	if distance > 1:
		var step := _next_step_to_adjacent(hero, foe)
		if step != Vector2i.ZERO:
			_tap_button(_button_for_step(step))
			_last_action_frame = _frame
		return
	if distance == 1 and tick - _last_basic_tick >= 30:
		_tap_button(JOY_BUTTON_A)
		_last_basic_tick = tick
		_last_action_frame = _frame


func _next_step_to_adjacent(hero: Vector2i, foe: Vector2i) -> Vector2i:
	var best: Array[Vector2i] = []
	for offset in [Vector2i(0, 1), Vector2i(-1, 0), Vector2i(1, 0), Vector2i(0, -1)]:
		var goal: Vector2i = foe + offset
		if not _walkable(goal):
			continue
		var path := _path(hero, goal, foe)
		if not path.is_empty() and (best.is_empty() or path.size() < best.size()):
			best = path
	return best[0] - hero if not best.is_empty() else Vector2i.ZERO


func _path(start: Vector2i, goal: Vector2i, blocked: Vector2i) -> Array[Vector2i]:
	var empty: Array[Vector2i] = []
	if not _walkable(goal) or start == goal:
		return empty
	var frontier: Array[Vector2i] = [start]
	var parents: Dictionary = {}
	parents[start] = start
	while not frontier.is_empty():
		var cell: Vector2i = frontier.pop_front()
		if cell == goal:
			break
		for offset in [Vector2i(0, 1), Vector2i(1, 0), Vector2i(0, -1), Vector2i(-1, 0)]:
			var candidate: Vector2i = cell + offset
			if candidate == blocked or parents.has(candidate) or not _walkable(candidate):
				continue
			parents[candidate] = cell
			frontier.append(candidate)
	if not parents.has(goal):
		return empty
	var result: Array[Vector2i] = []
	var cursor := goal
	while cursor != start:
		result.push_front(cursor)
		cursor = parents[cursor]
	return result


func _walkable(cell: Vector2i) -> bool:
	var board: Dictionary = _session.state.get("board", {})
	if cell.x < 0 or cell.y < 0 or cell.x >= int(board.get("width", 0)) \
			or cell.y >= int(board.get("height", 0)):
		return false
	var terrain: Array = board.get("terrain", [])
	return String(terrain[cell.y]).unicode_at(cell.x) != 35


func _button_for_step(step: Vector2i) -> int:
	if step.x > 0:
		return JOY_BUTTON_DPAD_RIGHT
	if step.x < 0:
		return JOY_BUTTON_DPAD_LEFT
	return JOY_BUTTON_DPAD_DOWN if step.y > 0 else JOY_BUTTON_DPAD_UP


func _record_combat_observations() -> void:
	if not is_instance_valid(_session) or _session.state.is_empty():
		return
	var hero := _hero_position()
	var foe := _guard_position()
	if hero != _hero_cell or foe != _guard_cell:
		_hero_cell = hero
		_guard_cell = foe
		_log("cells_observed", {"combat_tick": _combat_tick(),
			"hero": _cell_array(hero), "guard": _cell_array(foe)})
	for actor_id in ["hero", "bridge_guard"]:
		var actor: Dictionary = _session.state.get("actors", {}).get(actor_id, {})
		var action_id := String(actor.get("action_id", ""))
		if action_id.is_empty() or _observed_actions.has(action_id):
			continue
		_observed_actions[action_id] = true
		var instance_id := String(actor.get("action_card_instance_id", ""))
		var skill_id := String(actor.get("deck_state", {}).get("skill_by_instance", {}).get(
			instance_id, "<basic_or_other>"))
		_log("action_start_observed", {"combat_tick": _combat_tick(),
			"actor_id": actor_id, "action_id": action_id, "skill_id": skill_id})
		if showcase_three_card_draft and actor_id == "hero" \
				and _showcase_committed_order.has(instance_id):
			_showcase_card_plays_started += 1
			_log("showcase_card_action_observed", {"instance_id": instance_id,
				"slot": _showcase_committed_order.find(instance_id) + 1,
				"skill_id": skill_id, "combat_tick": _combat_tick(),
				"accepted_count": _showcase_card_plays_started})
		if _stage == "battle_wait_attack" and actor_id == "hero" \
				and action_id != _attack_before:
			_attack_observed = true


func _terminal_result_observed() -> bool:
	if not is_instance_valid(_session):
		return false
	var result := String(_session.state.get("terminal_result", ""))
	if result.is_empty():
		return false
	_terminal_result = result
	_terminal_session_id = _session.get_instance_id()
	_terminal_card = _session.get_node_or_null("TerminalCardTrial") as Control
	_log("terminal_result_observed", {"result": result,
		"combat_tick": _combat_tick(), "hero_hp": int(_hero().get("stats", {}).get("hp", -1)),
		"guard_hp": int(_guard().get("stats", {}).get("hp", -1)),
		"card_visible": _terminal_card != null and _terminal_card.visible})
	return true


func _terminal_button() -> Button:
	if _terminal_card == null or not _terminal_card.visible:
		return null
	return _terminal_card.get("_restart_action" if capture_goal == "terminal_replay"
		else "_exit_action") as Button


func _observe_terminal_navigation() -> void:
	if capture_goal == "terminal_exit":
		var menu := _find_menu()
		if menu != null and menu != _menu:
			_menu = menu
			_log("terminal_exit_observed", {"scene": _scene_path(),
				"prior_result": _terminal_result})
			_set_stage("post_navigation_hold")
		return
	var battle := get_tree().current_scene as RtBattleSession
	if battle != null and battle.get_instance_id() != _terminal_session_id \
			and not battle.state.is_empty():
		_log("terminal_replay_observed", {"scene": _scene_path(),
			"prior_result": _terminal_result,
			"new_phase": String(battle.state.get("phase", "")),
			"new_tick": int(battle.state.get("combat_tick", -1))})
		_set_stage("post_navigation_hold")


func _find_menu() -> Control:
	var scene := get_tree().current_scene as Control
	if scene == null or scene.get_node_or_null("ContentLayer/StartButton") == null:
		return null
	return scene


func _menu_button(name: String) -> Button:
	if not is_instance_valid(_menu):
		return null
	return _menu.get_node_or_null("ContentLayer/" + name) as Button


func _focus_name() -> String:
	var owner := get_viewport().gui_get_focus_owner()
	return owner.name if owner != null else "<none>"


func _focus_is_battle_ui() -> bool:
	var owner := get_viewport().gui_get_focus_owner()
	return owner != null and is_instance_valid(_session) and _session.is_ancestor_of(owner)


func _hero() -> Dictionary:
	return _session.state.get("actors", {}).get("hero", {})


func _guard() -> Dictionary:
	return _session.state.get("actors", {}).get("bridge_guard", {})


func _hero_position() -> Vector2i:
	var actor := _hero()
	return Vector2i(int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1)))


func _guard_position() -> Vector2i:
	var actor := _guard()
	return Vector2i(int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1)))


func _hero_idle() -> bool:
	var actor := _hero()
	return not bool(actor.get("is_downed", false)) \
		and not bool(actor.get("is_moving", false)) \
		and not bool(actor.get("is_guarding", false)) \
		and String(actor.get("action_phase", "")) == "idle" \
		and _combat_tick() >= int(actor.get("guard_release_until_tick", 0))


func _combat_tick() -> int:
	return int(_session.state.get("combat_tick", -1)) if is_instance_valid(_session) else -1


func _cell_array(cell: Vector2i) -> Array[int]:
	return [cell.x, cell.y]


func _tap_button(button_index: int, held_frames: int = 1) -> void:
	if _held_buttons.has(button_index):
		return
	var event := InputEventJoypadButton.new()
	event.device = DEVICE
	event.button_index = button_index
	event.pressed = true
	event.pressure = 1.0
	Input.parse_input_event(event)
	_held_buttons[button_index] = _frame + held_frames
	_button_presses += 1
	_log("joypad_button_down", {"device": DEVICE, "button_index": button_index,
		"focus": _focus_name(), "scene": _scene_path()})


func _set_axis(axis_index: int, value: float, held_frames: int) -> void:
	if _held_axes.has(axis_index):
		return
	var event := InputEventJoypadMotion.new()
	event.device = DEVICE
	event.axis = axis_index
	event.axis_value = value
	Input.parse_input_event(event)
	_held_axes[axis_index] = _frame + held_frames
	_axis_presses += 1
	_log("joypad_motion", {"device": DEVICE, "axis_index": axis_index,
		"axis_value": value, "focus": _focus_name(), "scene": _scene_path()})


func _neutral_axis(axis_index: int) -> void:
	if not _held_axes.has(axis_index):
		return
	var event := InputEventJoypadMotion.new()
	event.device = DEVICE
	event.axis = axis_index
	event.axis_value = 0.0
	Input.parse_input_event(event)
	_held_axes.erase(axis_index)
	_log("joypad_motion", {"device": DEVICE, "axis_index": axis_index,
		"axis_value": 0.0, "focus": _focus_name(), "scene": _scene_path()})


func _release_due_inputs() -> void:
	for button_index in _held_buttons.keys():
		if _frame < int(_held_buttons[button_index]):
			continue
		_release_button(int(button_index))
	for axis_index in _held_axes.keys():
		if _frame >= int(_held_axes[axis_index]):
			_neutral_axis(int(axis_index))


func _release_button(button_index: int) -> void:
	if not _held_buttons.has(button_index):
		return
	var event := InputEventJoypadButton.new()
	event.device = DEVICE
	event.button_index = button_index
	event.pressed = false
	event.pressure = 0.0
	Input.parse_input_event(event)
	_held_buttons.erase(button_index)
	_log("joypad_button_up", {"device": DEVICE, "button_index": button_index,
		"focus": _focus_name(), "scene": _scene_path()})


func _scene_path() -> String:
	var scene := get_tree().current_scene
	return scene.scene_file_path if scene != null else "<scene-changing>"


func _set_stage(stage: String) -> void:
	_stage = stage
	_stage_frame = _frame
	_nav_steps = 0
	_not_before = _frame + 3
	if is_instance_valid(_overlay_backing) and is_instance_valid(_overlay_label):
		var action_view := stage.begins_with("battle_") or stage.begins_with("terminal_") \
			or stage.begins_with("showcase_")
		_overlay_backing.position = Vector2(2, 35) if action_view else Vector2(228, 8)
		_overlay_backing.size = Vector2(63, 14) if action_view else Vector2(204, 15)
		_overlay_label.position = Vector2(4, 35) if action_view else Vector2(232, 8)
		_overlay_label.size = Vector2(60, 14) if action_view else Vector2(196, 15)
		_overlay_label.text = "SYNTH PAD" if action_view else "SYNTHETIC GAMEPAD INPUT"
		_overlay_label.add_theme_font_size_override("font_size", 8 if action_view else 9)
	_log("stage", {"value": stage})


func _log(kind: String, data: Dictionary = {}) -> void:
	var entry := data.duplicate(true)
	entry["synthetic"] = true
	entry["kind"] = kind
	entry["physics_frame"] = _frame
	print("RT18_GAMEPAD_CAPTURE " + JSON.stringify(entry))


func _complete() -> void:
	if not _move_observed or not _guard_observed or not _attack_observed:
		_fail("first exchange did not observe movement, guard, and attack")
		return
	if showcase_three_card_draft and (not _showcase_draft_committed
			or _showcase_play_inputs < 3 or _showcase_card_plays_started < 3):
		_fail("three-card showcase did not observe three committed and played cards")
		return
	_log("route_complete", {"capture_goal": capture_goal,
		"button_presses": _button_presses, "axis_presses": _axis_presses,
		"move_observed": _move_observed, "guard_observed": _guard_observed,
		"attack_observed": _attack_observed,
		"showcase_three_card_draft": showcase_three_card_draft,
		"showcase_committed_order": _showcase_committed_order.duplicate(),
		"showcase_play_inputs": _showcase_play_inputs,
		"showcase_card_plays_started": _showcase_card_plays_started,
		"terminal_result": _terminal_result})
	_stage = "done"
	get_tree().quit()


func _fail(reason: String) -> void:
	if _failed:
		return
	_failed = true
	_log("route_failed", {"reason": reason, "stage": _stage,
		"focus": _focus_name(), "scene": _scene_path()})
	_stage = "failed"
	push_error("RT-18 synthetic gamepad capture: " + reason)
	get_tree().quit(1)


func _exit_tree() -> void:
	for button_index in _held_buttons.keys():
		_release_button(int(button_index))
	for axis_index in _held_axes.keys():
		_neutral_axis(int(axis_index))
