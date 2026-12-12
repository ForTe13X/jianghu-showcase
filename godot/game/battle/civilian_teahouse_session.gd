extends "res://labs/combat_rt_lab/presentation/escort_depth_session.gd"
## Existing command/tick/replay owner; this skin projects onto the real Town.

signal pending_menu_requested

const TeaHud = preload("res://game/battle/civilian_teahouse_hud.gd")
const TEA_SCENARIO := "rt.scenario.civilian_a_he_tea_v1"
const TEA_CONTENT := "res://labs/combat_rt_lab/data/civilian_a_he_tea_v1"
var _civilian_town: SkeletonQingheTownScreen
var _civilian_geometry: Dictionary = {}
var _civilian_ui_ready := false
var _civilian_ui_layer: CanvasLayer


## Main supplies the existing live or cold-restored Town and admitted geometry.
## Canonical content/checkpoint/sink use configure_materialized_pending_entry.
func configure_civilian_town(town: SkeletonQingheTownScreen, geometry_projection: Dictionary) -> void:
	if is_inside_tree():
		push_error("Civilian Town dependency must be configured before mount")
		return
	_civilian_town = town
	_civilian_geometry = geometry_projection.duplicate(true)


func _ready() -> void:
	if not is_instance_valid(_civilian_town) or not _pending_entry_configured \
			or not _materialized_pending_configured \
			or _pending_entry.get("scenario_id", "") != TEA_SCENARIO \
			or _pending_entry.get("content_directory", "") != TEA_CONTENT:
		push_error("Civilian presentation requires the actual source-backed pending entry and Town")
		return
	super._ready()
	if state.is_empty():
		return
	remove_child(room_hud)
	room_hud.queue_free()
	room_hud = TeaHud.new()
	room_hud.name = "CivilianTeaHud"
	add_child(room_hud)
	_civilian_ui_layer = CanvasLayer.new()
	_civilian_ui_layer.name = "CivilianUI"
	_civilian_ui_layer.layer = 20
	add_child(_civilian_ui_layer)
	for control: Control in [room_hud, draft_panel, _room_pause, _room_exit, help_overlay]:
		control.reparent(_civilian_ui_layer, false)
	room_hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	help_overlay.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_civilian_ui_ready = true
	_room_pause.name = "CivilianPause"
	_room_exit.name = "CivilianExit"
	_block_held_actions_until_release()
	_depth_draft_accept_blocked_until_release = Input.is_action_pressed("ui_accept")
	_refresh()


func _refresh() -> void:
	super._refresh()
	if not _civilian_ui_ready or state.is_empty():
		return
	board_view.hide()
	if not is_instance_valid(_civilian_town) or not _civilian_town.present_civilian_act(
			_civilian_geometry, state, _project_civilian_projectiles()):
		pause_reasons["civilian_scene_unavailable"] = true
		paused = true
		_tick_clock.clear_debt()
		_last_diagnostic = "现场画面来源不可用，战斗已暂停"
	var hostile := int(state.get("actors", {}).get("a_he", {}).get("retaliation_started_tick", -1)) >= 0
	var terminal := not String(state.get("terminal_result", "")).is_empty()
	standalone_exit_button_text = "返回镇中" if terminal else "保存并返回菜单" if hostile else "退出冲突"
	room_hud.set("checkpoint_failed", _checkpoint_failed)
	room_hud.call("present_room", state, _target_id, paused, _last_diagnostic,
		actor_display_names, standalone_exit_button_text, _causeway_gamepad_hints)
	var factor := maxf(0.5, minf(size.x / 640.0, size.y / 360.0))
	_room_pause.position = Vector2(size.x - 126 * factor, 8 * factor)
	_room_pause.size = Vector2(118, 23) * factor
	_room_pause.visible = not draft_panel.visible and not _is_terminal_drained(state)
	_room_exit.position = Vector2(size.x - 126 * factor, 35 * factor)
	_room_exit.size = Vector2(118, 23) * factor
	_room_exit.text = standalone_exit_button_text
	_room_exit.visible = true
	_room_exit.disabled = terminal and not _is_terminal_drained(state)
	_layout_room_draft()


func _project_civilian_projectiles() -> Array[Dictionary]:
	var facts: Array[Dictionary] = []
	for encoded: String in state.get("projectiles", []):
		var decoded := ProjectileRecord.decode(encoded, false)
		if decoded.is_empty():
			continue
		var fields: PackedStringArray = decoded["fields"]
		facts.append({"cell": [int(fields[3]), int(fields[4])], "side": String(fields[2]),
			"facing_x": int(fields[5]), "facing_y": int(fields[6])})
	return facts


func _source_checkpoint_barrier_required(before: Dictionary, after: Dictionary) -> bool:
	if String(after.get("scenario_id", "")) != TEA_SCENARIO or content_directory != TEA_CONTENT:
		return false
	var old_actor: Dictionary = before.get("actors", {}).get("a_he", {})
	var new_actor: Dictionary = after.get("actors", {}).get("a_he", {})
	return old_actor.get("retaliation_trigger_actor_id", "") == "player" \
		and new_actor.get("retaliation_trigger_actor_id", "") == "player" \
		and int(old_actor.get("retaliation_started_tick", -2)) == -1 \
		and int(new_actor.get("retaliation_started_tick", -1)) >= 0


func _request_exit() -> void:
	if state.is_empty():
		return
	var hostile := int(state.get("actors", {}).get("a_he", {}).get("retaliation_started_tick", -1)) >= 0
	if hostile and String(state.get("terminal_result", "")).is_empty():
		if _request_checkpoint():
			pending_menu_requested.emit()
		return
	super._request_exit()


func _input(event: InputEvent) -> void:
	if _civilian_ui_ready and event.is_action_pressed("ui_cancel") and not event.is_echo() \
			and not help_overlay.visible:
		_set_causeway_command_hints(event is InputEventJoypadButton)
		if not paused and not _is_terminal_drained(state):
			_set_pause_reason("manual", true)
		if _is_terminal_drained(state):
			_room_exit.grab_focus()
		else:
			_room_pause.grab_focus()
		get_viewport().set_input_as_handled()
		return
	super._input(event)
