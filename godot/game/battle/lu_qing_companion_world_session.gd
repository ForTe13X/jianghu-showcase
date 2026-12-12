extends "res://labs/combat_rt_lab/presentation/escort_depth_session.gd"
## Host-only actual companion encounter. The inherited session owns commands,
## accepted ticks and replay; Main owns checkpoint CAS and world settlement.

signal pending_menu_requested

const CompanionHud = preload("res://game/battle/lu_qing_companion_world_hud.gd")
const CompanionGeometry = preload("res://labs/skeleton_lab/locations/mass_grave_companion_geometry.gd")
const CompanionProtocol = preload("res://game/battle/lu_qing_companion_battle_protocol.gd")
const CompanionGrid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const CompanionTraversal = preload("res://labs/combat_rt_lab/runtime/rt_traversal_rules.gd")
var _companion_ui_ready := false
var _companion_clip: Control
var _companion_layout_size := Vector2.ZERO
var _companion_orders_button: Button
var _companion_layout_order_open := false
var _companion_layout_draft_open := false


static func host_entry_diagnostic(context: Dictionary, content: Dictionary) -> String:
	var base := RtBattleSession.validate_pending_entry_context(context)
	if not bool(base.get("ok", false)): return String(base.get("diagnostic", "invalid host entry"))
	if context["content_directory"] != CompanionProtocol.CONTENT_DIRECTORY \
			or context["scenario_id"] != CompanionProtocol.SCENARIO_ID \
			or context["player_actor_id"] != "player" \
			or not CompanionProtocol.battle_id_valid(context["battle_id"]):
		return "companion world presentation requires its exact source tuple"
	var materialized := RtBattleSession.materialized_pending_content_diagnostic(context, content)
	if not materialized.is_empty(): return materialized
	var scenario: RtScenarioDef = content["scenarios"][CompanionProtocol.SCENARIO_ID]
	if scenario.ruleset_id != CompanionProtocol.RULESET_ID:
		return "companion materialized ruleset differs from its source"
	var actors: Array[String] = []
	for row: Dictionary in scenario.to_dict().get("units", []): actors.append(String(row["unit_id"]))
	actors.sort()
	if actors != CompanionProtocol.ACTOR_IDS: return "companion materialized actor identities differ from its source"
	return ""


func _ready() -> void:
	# Reject before the inherited standalone factory branch can execute.
	var diagnostic := "companion world presentation requires its host's materialized source entry"
	if _pending_entry_configured and _materialized_pending_configured and _checkpoint_sink.is_valid():
		diagnostic = host_entry_diagnostic(_pending_entry, _materialized_pending_content)
	if not diagnostic.is_empty():
		_reject_pending_entry(diagnostic)
		set_physics_process(false)
		set_process_input(false)
		return
	compact_paused_party_orders = true
	super._ready()
	if state.is_empty():
		set_physics_process(false)
		return
	remove_child(room_hud)
	room_hud.queue_free()
	room_hud = CompanionHud.new()
	room_hud.name = "LuQingWorldHud"
	add_child(room_hud)
	room_hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	room_hud.z_index = 5
	_companion_clip = Control.new()
	_companion_clip.name = "CompanionBattleViewport"
	_companion_clip.clip_contents = true
	_companion_clip.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_companion_clip)
	board_view.canvas.reparent(_companion_clip)
	board_view.canvas.call("configure_room_presentation", CompanionGeometry.definition())
	_companion_orders_button = Button.new()
	_companion_orders_button.name = "WorldCompanionOrders"
	_companion_orders_button.text = "同行"
	_companion_orders_button.pressed.connect(open_compact_party_orders)
	add_child(_companion_orders_button)
	_companion_orders_button.z_index = 6
	resized.connect(_layout_companion_viewport)
	_companion_ui_ready = true
	_layout_companion_viewport()
	_refresh()


## Physical canvas rect; no cell/pose changes accompany resize or following.
static func viewport_rect(canvas_size: Vector2) -> Rect2:
	return CompanionHud.layout_facts(canvas_size)["board_rect"]


func _layout_companion_viewport() -> void:
	if not _companion_ui_ready: return
	var order_open: bool = bool(compact_party_order_facts().get("visible",false)) or bool(compact_party_order_facts().get("suspended",false))
	if size == _companion_layout_size and order_open == _companion_layout_order_open \
		and draft_panel.visible == _companion_layout_draft_open: return
	_companion_layout_order_open = order_open
	_companion_layout_draft_open = draft_panel.visible
	_companion_layout_size = size
	var safe := viewport_rect(size)
	if draft_panel.visible: safe = chip_draft_layout(size, safe)["board_rect"]
	if order_open: safe.size.x = maxf(1.0,safe.size.x-212.0*float(CompanionHud.layout_facts(size)["scale"]))
	_companion_clip.position = safe.position
	_companion_clip.size = safe.size
	board_view.canvas.call("configure_live_viewport", Rect2(Vector2.ZERO, safe.size), 44.0, size)
	board_view.canvas.show()
	room_hud.queue_redraw()


func _layout_room_draft() -> void:
	_room_draft_layout_pending = false
	if not _room_built or not _companion_ui_ready: return
	_fit_chip_draft(viewport_rect(size))


func _refresh() -> void:
	super._refresh()
	if not _companion_ui_ready or state.is_empty(): return
	_layout_companion_viewport()
	board_view.hide() # The same canvas now belongs to the clipping viewport.
	board_view.canvas.show()
	board_view.canvas.modulate = Color.WHITE
	var terminal := not String(state.get("terminal_result", "")).is_empty()
	var drained := _is_terminal_drained(state)
	standalone_exit_button_text = "返回现场" if terminal else "保存并返回菜单"
	var retry_copy := "进度未保存；按暂停键重试" if _checkpoint_failed else \
		"结算未保存；按返回重试" if not _host_retry_diagnostic.is_empty() else ""
	room_hud.call("present_host_state", _settlement_receipt, drained, retry_copy)
	room_hud.call("present_room", state, _target_id, paused, _last_diagnostic,
		actor_display_names, standalone_exit_button_text, _causeway_gamepad_hints)
	var layout := CompanionHud.layout_facts(size)
	var factor := float(layout["scale"])
	var pause_rect: Rect2 = layout["pause_rect"]
	var exit_rect: Rect2 = layout["exit_rect"]
	_room_pause.position = pause_rect.position
	_room_pause.size = pause_rect.size
	_room_pause.text = ("Start" if _causeway_gamepad_hints else "Space") + (" 继续" if paused else " 暂停")
	_room_pause.add_theme_font_size_override("font_size", maxi(8, roundi(10 * factor)))
	_room_pause.visible = not draft_panel.visible and not drained
	_room_exit.position = exit_rect.position
	_room_exit.size = exit_rect.size
	_room_exit.add_theme_font_size_override("font_size", maxi(8, roundi(10 * factor)))
	_room_exit.text = standalone_exit_button_text
	_room_exit.visible = not draft_panel.visible
	_room_exit.disabled = terminal and not drained
	_companion_orders_button.position = layout["orders_rect"].position
	_companion_orders_button.size = layout["orders_rect"].size
	_companion_orders_button.add_theme_font_size_override("font_size",maxi(8,roundi(10*factor)))
	_companion_orders_button.visible = not draft_panel.visible and not terminal
	_companion_orders_button.disabled = not _compact_party_orders_available()


func _request_exit() -> void:
	if state.is_empty(): return
	if String(state.get("terminal_result", "")).is_empty():
		if _request_checkpoint(): pending_menu_requested.emit()
		return
	super._request_exit()


func _is_terminal_drained(battle: Dictionary) -> bool:
	return terminal_drained(battle)


static func terminal_drained(battle: Dictionary) -> bool:
	if not CompanionProtocol.RESULT_MAP.has(battle.get("terminal_result", "")) \
			or not battle.get("actors", null) is Dictionary or not battle.get("board", null) is Dictionary \
			or not String(battle.get("pending_terminal_result", "")).is_empty() \
			or not battle.get("projectiles", []).is_empty() \
			or not battle.get("move_reservations", []).is_empty() \
			or CompanionTraversal.has_airborne(battle): return false
	for actor_id: String in CompanionProtocol.ACTOR_IDS:
		var actor: Dictionary = battle.get("actors", {}).get(actor_id, {})
		if actor.is_empty() or bool(actor.get("is_moving", true)) \
				or String(actor.get("lightness_phase", "")) != "idle": return false
		var cell := [int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1))]
		if not CompanionGeometry.is_passable(cell) \
				or CompanionGrid.height_at(battle.get("board", {}), cell) != CompanionGeometry.standing_height(cell): return false
	return true
