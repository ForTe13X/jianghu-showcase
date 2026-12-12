extends "res://labs/combat_rt_lab/presentation/escort_depth_session.gd"
## Existing command/tick/replay owner; this skin projects onto the real Town.

signal pending_menu_requested

const TeaHud = preload("res://game/battle/local_civilian_hud.gd")
const TEA_SCENARIO := "rt.scenario.local_civilian_v1"
const TEA_CONTENT := "res://labs/combat_rt_lab/data/local_civilian_v1"
const PROFESSION_SCENARIO := "rt.scenario.local_civilian_v2"
const PROFESSION_CONTENT := "res://labs/combat_rt_lab/data/local_civilian_v2"
const RESPONSE_SCENARIO := "rt.scenario.local_civilian_v3"
const PURSUIT_SCENARIO := "rt.scenario.local_civilian_v4"
const PERSISTENT_SCENARIO := "rt.scenario.local_civilian_v5"
const INJURY_SCENARIO := "rt.scenario.local_civilian_v6"
var _persistent_mode := ""
var _reserved_bodies: Dictionary = {}
var _pursuit_mode := false
var _resident_id := ""
var _profession_pack: Dictionary = {}
var _response_participant_map: Dictionary = {}
var _response_profiles: Dictionary = {}
var _civilian_town: SkeletonQingheTownScreen
var _civilian_geometry: Dictionary = {}
var _civilian_ui_ready := false
var _civilian_ui_layer: CanvasLayer
var _response_overlay_layout_pending := false
var _civilian_clip: Control


## Main supplies the existing live or cold-restored Town and admitted geometry.
## Canonical content/checkpoint/sink use configure_materialized_pending_entry.
func configure_civilian_town(town: SkeletonQingheTownScreen, geometry_projection: Dictionary) -> void:
	if is_inside_tree():
		push_error("Civilian Town dependency must be configured before mount")
		return
	_civilian_town = town
	_civilian_geometry = geometry_projection.duplicate(true)


func configure_local_resident(target_id: String, profession_pack: Dictionary = {}) -> void:
	_resident_id = target_id
	_profession_pack = profession_pack.duplicate(true)


## Source-admitted identities only. The session never creates response actors.
func configure_response_participants(participant_map: Dictionary, profiles: Dictionary) -> void:
	_response_participant_map = participant_map.duplicate(true)
	_response_profiles = profiles.duplicate(true)


func configure_pursuit_participants(participant_map: Dictionary, profiles: Dictionary) -> void:
	configure_response_participants(participant_map, profiles)
	_pursuit_mode = true


func configure_persistent_participants(participant_map: Dictionary, profiles: Dictionary,
		mode: String, reserved_bodies: Dictionary = {}) -> void:
	configure_response_participants(participant_map, profiles)
	_persistent_mode = mode
	_pursuit_mode = mode == "pursuit"
	_reserved_bodies = reserved_bodies.duplicate(true)


func _supports_civilian_tuple(source_scenario: String, source_directory: String, source_ruleset: String) -> bool:
	return (source_scenario == TEA_SCENARIO and source_directory == TEA_CONTENT
		and source_ruleset == "rt.ruleset.local_civilian_v1") \
		or (source_scenario == PROFESSION_SCENARIO and source_directory == PROFESSION_CONTENT
			and source_ruleset == "rt.ruleset.local_civilian_v2") \
		or (source_scenario == RESPONSE_SCENARIO and source_directory == PROFESSION_CONTENT
			and source_ruleset == "rt.ruleset.local_civilian_v3") \
		or (source_scenario == PURSUIT_SCENARIO and source_directory == PROFESSION_CONTENT
			and source_ruleset == "rt.ruleset.local_civilian_v4") \
		or (source_scenario == PERSISTENT_SCENARIO and source_directory == PROFESSION_CONTENT
			and source_ruleset == "rt.ruleset.local_civilian_v5") \
		or (source_scenario == INJURY_SCENARIO and source_directory == PROFESSION_CONTENT
			and source_ruleset == "rt.ruleset.local_civilian_v6")


func _supported_materialized_entry() -> bool:
	var source_scenario := String(_pending_entry.get("scenario_id", ""))
	var definition: Variant = _materialized_pending_content.get("scenarios", {}).get(source_scenario)
	return definition is RtScenarioDef and _supports_civilian_tuple(source_scenario,
		String(_pending_entry.get("content_directory", "")), (definition as RtScenarioDef).ruleset_id)


func _ready() -> void:
	if not is_instance_valid(_civilian_town) or not _pending_entry_configured \
			or not _materialized_pending_configured \
			or not _supported_materialized_entry():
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
	_civilian_clip = Control.new()
	_civilian_clip.name = "CivilianBattleViewport"
	_civilian_clip.clip_contents = true
	_civilian_clip.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_civilian_ui_layer.add_child(_civilian_clip)
	board_view.reparent(_civilian_clip, false)
	# GUI picking follows sibling order, independently of the drawing z_index.
	# This decorative board must not cover the draft or its pointer controls.
	_civilian_ui_layer.move_child(_civilian_clip, 0)
	board_view.mouse_filter = Control.MOUSE_FILTER_IGNORE
	(board_view.get_node("Padding") as Control).mouse_filter = Control.MOUSE_FILTER_IGNORE
	(board_view.get_node("Padding/Layout") as Control).mouse_filter = Control.MOUSE_FILTER_IGNORE
	board_view.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	board_view.z_index = -1
	var sheets := _civilian_town.local_battle_actor_sheets()
	board_view.canvas.call("configure_source", _civilian_geometry, _resident_id, sheets,
		_civilian_town.resident_walk_paths(), _profession_pack)
	actor_display_names = {"player": "陈羽", "resident": _civilian_town.resident_display_name(_resident_id)}
	if String(state.get("scenario_id", "")) in [RESPONSE_SCENARIO, PURSUIT_SCENARIO, PERSISTENT_SCENARIO, INJURY_SCENARIO]:
		var configure_method := "configure_pursuit_participants" if _pursuit_mode else "configure_response_participants"
		if String(state.get("scenario_id", "")) in [PERSISTENT_SCENARIO, INJURY_SCENARIO]:
			board_view.canvas.call("configure_persistent_participants", _response_participant_map, _response_profiles, _persistent_mode, _reserved_bodies)
		else:
			board_view.canvas.call(configure_method, _response_participant_map, _response_profiles)
		for actor_id: String in _response_participant_map:
			if actor_id != "player":
				actor_display_names[actor_id] = _civilian_town.resident_display_name(String(_response_participant_map[actor_id]))
		board_view.canvas.set("response_display_names", actor_display_names.duplicate())
		if String(state.get("scenario_id", "")) in [PERSISTENT_SCENARIO, INJURY_SCENARIO]:
			room_hud.call("configure_persistent_participants", _response_participant_map, _response_profiles, _persistent_mode)
		else:
			room_hud.call(configure_method, _response_participant_map, _response_profiles)
	room_hud.set("location_title", _civilian_town.local_battle_location_title())
	room_hud.set("profession_pack", _profession_pack.duplicate(true))
	room_hud.set("resident_idle_fallback", not _civilian_town.resident_walk_paths().has(_resident_id))
	_civilian_town.set_local_battle_presentation(true)
	_civilian_ui_ready = true
	board_view.canvas.resized.connect(_queue_response_overlay_layout)
	_room_pause.name = "CivilianPause"
	_room_exit.name = "CivilianExit"
	_block_held_actions_until_release()
	_depth_draft_accept_blocked_until_release = Input.is_action_pressed("ui_accept")
	_refresh()


func _has_civilian_offense(current: Dictionary) -> bool:
	if String(current.get("scenario_id", "")) in [PERSISTENT_SCENARIO, INJURY_SCENARIO]:
		return not current.get("civil_participation", current.get("civil_response", {})).get("offense_records", []).is_empty()
	if String(current.get("scenario_id", "")) == PURSUIT_SCENARIO:
		return not current.get("civil_participation", {}).get("offense_records", []).is_empty()
	if String(current.get("scenario_id", "")) == RESPONSE_SCENARIO:
		return not current.get("civil_response", {}).get("offense_records", []).is_empty()
	return int(current.get("actors", {}).get("resident", {}).get("retaliation_started_tick", -1)) >= 0


func _refresh() -> void:
	super._refresh()
	if not _civilian_ui_ready or state.is_empty():
		return
	board_view.show()
	_layout_civilian_viewport()
	var hostile := _has_civilian_offense(state)
	var terminal := not String(state.get("terminal_result", "")).is_empty()
	standalone_exit_button_text = "返回镇中" if terminal else "保存并返回菜单" if hostile or _pursuit_mode else "退出冲突"
	room_hud.set("checkpoint_failed", _checkpoint_failed)
	_refresh_response_overlay()
	room_hud.call("present_room", state, _target_id, paused, _last_diagnostic,
		actor_display_names, standalone_exit_button_text, _causeway_gamepad_hints)
	var factor := maxf(0.5, minf(size.x / 640.0, size.y / 360.0))
	_room_pause.position = Vector2(size.x - 126 * factor, 8 * factor)
	_room_pause.size = Vector2(118, 23) * factor
	_room_pause.visible = not draft_panel.visible and not _is_terminal_drained(state)
	_room_exit.position = Vector2(size.x - 126 * factor, 35 * factor)
	_room_exit.size = Vector2(118, 23) * factor
	_room_exit.text = standalone_exit_button_text
	_room_exit.visible = not draft_panel.visible
	_room_exit.disabled = terminal and not _is_terminal_drained(state)
	room_hud.visible = not draft_panel.visible
	_layout_room_draft()


func _layout_room_draft() -> void:
	_room_draft_layout_pending = false
	if not _room_built or not _civilian_ui_ready: return
	_fit_chip_draft(Rect2(Vector2.ZERO, size))
	# Resized signals can settle after the viewport's first notification. A
	# frozen draft/menu has no simulation refresh to repair stale clip bounds.
	_layout_civilian_viewport()
	_queue_response_overlay_layout()


func _layout_civilian_viewport() -> void:
	var safe := Rect2(Vector2.ZERO, size)
	if draft_panel.visible: safe = chip_draft_layout(size, safe)["board_rect"]
	_civilian_clip.position = safe.position
	_civilian_clip.size = safe.size
	# Keep the full logical canvas basis for native font/sprite scaling and
	# response-overlay coordinates, then project all board facts into safe.
	board_view.set_anchors_preset(Control.PRESET_TOP_LEFT)
	board_view.position = -safe.position
	board_view.size = size
	board_view.canvas.call("configure_presentation_bounds", safe)


func _queue_response_overlay_layout() -> void:
	if not _civilian_ui_ready or _response_overlay_layout_pending:
		return
	_response_overlay_layout_pending = true
	_refresh_response_overlay.call_deferred()


func _refresh_response_overlay() -> void:
	_response_overlay_layout_pending = false
	if _civilian_ui_ready and is_inside_tree() and String(state.get("scenario_id", "")) in [RESPONSE_SCENARIO, PURSUIT_SCENARIO, PERSISTENT_SCENARIO, INJURY_SCENARIO]:
		# Canvas resize is local. Reproject its last accepted facts without
		# advancing a paused session or replaying any input/focus action.
		room_hud.call("present_response_overlay", board_view.canvas.call("response_overlay_facts"))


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
	if not _supports_civilian_tuple(String(after.get("scenario_id", "")), content_directory,
			String(after.get("ruleset_id", ""))):
		return false
	if String(after.get("scenario_id", "")) in [PERSISTENT_SCENARIO, INJURY_SCENARIO]:
		return after.get("civil_participation", after.get("civil_response", {})).get("offense_records", []).size() \
			> before.get("civil_participation", before.get("civil_response", {})).get("offense_records", []).size()
	if String(after.get("scenario_id", "")) == PURSUIT_SCENARIO:
		return after.get("civil_participation", {}).get("offense_records", []).size() \
			> before.get("civil_participation", {}).get("offense_records", []).size()
	if String(after.get("scenario_id", "")) == RESPONSE_SCENARIO:
		# Every newly accepted victim has its own durable assault barrier.
		return after.get("civil_response", {}).get("offense_records", []).size() \
			> before.get("civil_response", {}).get("offense_records", []).size()
	var old_actor: Dictionary = before.get("actors", {}).get("resident", {})
	var new_actor: Dictionary = after.get("actors", {}).get("resident", {})
	return old_actor.get("retaliation_trigger_actor_id", "") == "player" \
		and new_actor.get("retaliation_trigger_actor_id", "") == "player" \
		and int(old_actor.get("retaliation_started_tick", -2)) == -1 \
		and int(new_actor.get("retaliation_started_tick", -1)) >= 0


func _request_exit() -> void:
	if state.is_empty():
		return
	var hostile := _has_civilian_offense(state)
	if (hostile or _pursuit_mode) and String(state.get("terminal_result", "")).is_empty():
		if _request_checkpoint():
			pending_menu_requested.emit()
		return
	super._request_exit()


func _input(event: InputEvent) -> void:
	if _civilian_ui_ready and draft_panel.get("compact_chip_layout") == true \
			and event.is_action_pressed("ui_cancel"):
		if help_overlay.visible or (not paused and draft_panel.is_visible_in_tree()):
			# The shared picker/help owner consumes B before this scene's action
			# pause shortcut. Empty local selection must not become a menu exit.
			super._input(event)
			return
		_room_draft_cancel_pressed = true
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
