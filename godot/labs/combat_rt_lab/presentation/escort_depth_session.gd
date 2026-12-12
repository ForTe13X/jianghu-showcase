extends "res://labs/combat_rt_lab/presentation/escort_midpoint_session.gd"
## Depth HUD and draft-focus recovery; midpoint still owns battle command routing.

const DepthHud = preload("res://labs/combat_rt_lab/presentation/escort_depth_hud.gd")
var _depth_hud_ready := false
var _depth_draft_focus_bookmark: Dictionary = {}
var _depth_draft_accept_blocked_until_release := false


func _ready() -> void:
	super._ready()
	remove_child(room_hud)
	room_hud.queue_free()
	room_hud = DepthHud.new()
	room_hud.name = "DepthHud"
	add_child(room_hud)
	room_hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	room_hud.z_index = 5
	_depth_hud_ready = true
	_refresh()


func _refresh() -> void:
	super._refresh()
	if not _depth_hud_ready:
		return
	var factor := maxf(0.5, minf(size.x / 640.0, size.y / 360.0))
	_room_pause.position = Vector2(size.x - 96 * factor, 82 * factor)
	_room_pause.size = Vector2(88, 23) * factor
	_room_exit.position = Vector2(size.x - 96 * factor, (82 if _is_terminal_drained(state) else 109) * factor)
	_room_exit.size = Vector2(88, 23) * factor


func _depth_bookmark_draft_focus() -> Dictionary:
	var focus := get_viewport().gui_get_focus_owner()
	var token := {"draft_key": _shown_draft_key, "instance_id": "", "action": "toggle"}
	if focus != null and focus == draft_panel.get("_confirm"):
		token["action"] = "confirm"
		return token
	for instance_value: Variant in draft_panel.candidate_instances:
		var instance_id := String(instance_value)
		for action: String in ["toggle", "up", "down"]:
			if focus != null and focus == draft_panel.candidate_control(instance_id, action):
				token["instance_id"] = instance_id
				token["action"] = action
				return token
	# OS focus can leave before the notification arrives. A valid default offer
	# restores navigation without changing the local selection or its ordering.
	if not draft_panel.candidate_instances.is_empty():
		token["instance_id"] = String(draft_panel.candidate_instances[0])
	return token


func _set_pause_reason(reason: String, active: bool) -> void:
	if reason == "focus_lost" and is_node_ready() and not state.is_empty() \
			and String(state.get("phase", "")) == "draft" \
			and String(state.get("terminal_result", "")).is_empty():
		if active and draft_panel.is_visible_in_tree():
			_depth_draft_focus_bookmark = _depth_bookmark_draft_focus()
		if active:
			_depth_draft_accept_blocked_until_release = _depth_draft_accept_blocked_until_release \
				or _action_is_held("ui_accept")
		else:
			# An accept released while the app was inactive may have no GUI release
			# event. Reconcile only at focus recovery. If it is still held here,
			# _input must consume its eventual release before GUI buttons see it.
			_depth_draft_accept_blocked_until_release = _action_is_held("ui_accept")
	super._set_pause_reason(reason, active)
	if not paused and not _depth_draft_focus_bookmark.is_empty():
		_controller_draft_focus_pending = false
		_restore_depth_draft_focus.call_deferred()


func _toggle_pause() -> void:
	super._toggle_pause()
	if not paused and not _depth_draft_focus_bookmark.is_empty():
		_controller_draft_focus_pending = false
		_restore_depth_draft_focus.call_deferred()


func _restore_depth_draft_focus() -> void:
	if paused or _depth_draft_focus_bookmark.is_empty():
		return
	if state.is_empty() or String(state.get("phase", "")) != "draft" \
			or not draft_panel.is_visible_in_tree() \
			or String(_depth_draft_focus_bookmark.get("draft_key", "")) != _shown_draft_key:
		_depth_draft_focus_bookmark.clear()
		return
	var token := _depth_draft_focus_bookmark
	var target: Control
	if String(token["action"]) == "confirm":
		target = draft_panel.get("_confirm") as Control
	else:
		target = draft_panel.candidate_control(String(token["instance_id"]), String(token["action"]))
		if target is BaseButton and (target as BaseButton).disabled:
			target = draft_panel.candidate_control(String(token["instance_id"]), "toggle")
	if target == null and not draft_panel.candidate_instances.is_empty():
		target = draft_panel.candidate_control(String(draft_panel.candidate_instances[0]), "toggle")
	if target != null and target.is_visible_in_tree():
		_controller_draft_focus_pending = false
		target.grab_focus()
		_depth_draft_focus_bookmark.clear()


func _input(event: InputEvent) -> void:
	# GUI accept bypasses the inherited gameplay-action release barrier. Consume
	# both halves of an accept held through an OS focus pause, including release,
	# before a newly restored draft control can turn it into a selection/commit.
	if _depth_draft_accept_blocked_until_release and event.is_action("ui_accept"):
		if not event.is_pressed():
			_depth_draft_accept_blocked_until_release = false
		get_viewport().set_input_as_handled()
		return
	super._input(event)
