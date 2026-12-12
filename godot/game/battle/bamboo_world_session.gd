extends "res://labs/combat_rt_lab/presentation/escort_depth_session.gd"
## Host-only Bamboo ACT surface. Accepted commands, controller release barriers,
## replay and checkpoint delivery stay owned by the inherited RT session.

signal pending_menu_requested

const BambooProtocol = preload("res://game/battle/bamboo_battle_protocol.gd")
const BambooRegion = preload("res://game/battle/bamboo_scene_region.gd")
const BambooField = preload("res://game/world/bamboo_field_source.gd")
const BambooGrid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const BambooTraversal = preload("res://labs/combat_rt_lab/runtime/rt_traversal_rules.gd")
var _bamboo_geometry: Dictionary = {}
var _bamboo_ui_ready := false
var _bamboo_clip: Control
var _bamboo_layout_size := Vector2.ZERO
var _bamboo_layout_draft := false


class BambooHud extends Control:
	const ThemeInk = preload("res://assets/themes/jianghu_ui.gd")
	var _battle: Dictionary = {}
	var _selected := ""
	var _paused := false
	var _gamepad := true
	var _names: Dictionary = {}
	var _retry := ""
	var _receipt := false
	var _drained := false

	func _ready() -> void:
		mouse_filter = Control.MOUSE_FILTER_IGNORE
		resized.connect(queue_redraw)

	func present_room(battle: Dictionary, selected: String, held: bool, _diagnostic: String,
			names: Dictionary, _exit_copy: String, gamepad: bool) -> void:
		_battle = battle.duplicate(true); _selected = selected; _paused = held
		_names = names.duplicate(); _gamepad = gamepad; queue_redraw()

	func present_walk_context(_context: Dictionary) -> void: pass
	func present_traversal_context(_context: Dictionary) -> void: pass

	func present_host_state(receipt: Dictionary, drained: bool, retry: String) -> void:
		_receipt = not receipt.is_empty(); _drained = drained; _retry = retry; queue_redraw()

	func _draw() -> void:
		if _battle.is_empty(): return
		var factor := maxf(0.5, minf(size.x / 640.0, size.y / 360.0))
		draw_rect(Rect2(Vector2.ZERO, Vector2(size.x, 46 * factor)), Color("#17241ff2"))
		draw_line(Vector2(0, 46 * factor), Vector2(size.x, 46 * factor), Color("#8e91644f"), factor)
		draw_rect(Rect2(Vector2(0, size.y - 22 * factor), Vector2(size.x, 22 * factor)), Color("#17241ff2"))
		var hero: Dictionary = _battle.get("actors", {}).get("player", {})
		var stats: Dictionary = hero.get("stats", {})
		_copy(Vector2(10, 17) * factor, "竹道 · 伏击", 12, Color("#e4cf9d"), factor)
		_copy(Vector2(130, 16) * factor, "气血 %d/%d" % [stats.get("hp", 0), stats.get("hp_max", 1)], 10, Color("#ddd9bd"), factor)
		_copy(Vector2(250, 16) * factor, "气 %d/%d" % [stats.get("qi", 0), stats.get("qi_max", 0)], 10, Color("#93bca8"), factor)
		_copy(Vector2(250, 32) * factor, "势 %d/%d" % [stats.get("poise", 0), stats.get("poise_max", 1)], 9, Color("#b8b98c"), factor)
		var bar := Rect2(Vector2(130, 22) * factor, Vector2(104, 4) * factor)
		draw_rect(bar, Color("#303b30"))
		var ratio := clampf(float(stats.get("hp", 0)) / maxf(1, float(stats.get("hp_max", 1))), 0, 1)
		draw_rect(Rect2(bar.position, Vector2(bar.size.x * ratio, bar.size.y)), Color("#c3b879"))
		var mode := String(hero.get("control_mode", "manual"))
		_copy(Vector2(340, 16) * factor, "手动" if mode == "manual" else "辅助" if mode == "assist" else "自动", 10, Color("#b0baa2"), factor)
		var phase := "理招 · 时间暂停" if _battle.get("phase") == "draft" else "暂停" if _paused else "交锋"
		if _drained: phase = "战斗结束 · 已保存" if _receipt else "战斗结束 · 返回结算"
		if not _retry.is_empty(): phase = _retry
		var selected: Dictionary = _battle.get("actors", {}).get(_selected, {})
		if not selected.is_empty() and not _drained and _battle.get("phase") != "draft":
			phase += "   " + String(_names.get(_selected, _selected)) + "  %d" % int(selected.get("stats", {}).get("hp", 0))
		_copy(Vector2(10, 39) * factor, phase, 10, Color("#d2be84") if _retry.is_empty() else Color("#e2a37a"), factor)
		var hints := "方向移动   A 普攻   X 出招   Y 换牌   LT 格挡   LB/RB 锁定" if _gamepad \
			else "方向移动   J 普攻   L 出招   U 换牌   K 格挡   Q/E 锁定"
		if _battle.get("phase") == "draft": hints = "选择即入列   A 确认   B 取消末张   牌用尽后重新理招" if _gamepad else "选择即入列   Enter 确认   Esc 取消末张"
		_copy(Vector2(10 * factor, size.y - 7 * factor), hints, 9, Color("#b9c2aa"), factor)

	func _copy(at: Vector2, value: String, point: int, color: Color, factor: float) -> void:
		draw_string(ThemeInk.BODY_FONT, at, value, HORIZONTAL_ALIGNMENT_LEFT, -1, maxi(8, roundi(point * factor)), color)


func configure_bamboo_geometry(geometry: Dictionary) -> bool:
	if is_inside_tree() or not BambooRegion.validate(BambooField.compile(), geometry): return false
	_bamboo_geometry = geometry.duplicate(true)
	return true


static func host_entry_diagnostic(context: Dictionary, content: Dictionary) -> String:
	var base := RtBattleSession.validate_pending_entry_context(context)
	if not base.get("ok", false): return String(base.get("diagnostic", "invalid host entry"))
	if context["content_directory"] != BambooProtocol.CONTENT_DIRECTORY or context["scenario_id"] != BambooProtocol.SCENARIO_ID \
			or context["player_actor_id"] != "player" or not BambooProtocol.battle_id_valid(context["battle_id"]):
		return "Bamboo presentation requires its exact pending source tuple"
	var materialized := RtBattleSession.materialized_pending_content_diagnostic(context, content)
	if not materialized.is_empty(): return materialized
	var scenario: RtScenarioDef = content["scenarios"][BambooProtocol.SCENARIO_ID]
	if scenario.ruleset_id != BambooProtocol.RULESET_ID: return "Bamboo materialized ruleset differs"
	var ids: Array[String] = []
	for unit: Dictionary in scenario.to_dict()["units"]: ids.append(unit["unit_id"])
	ids.sort()
	return "" if ids == BambooProtocol.ACTOR_IDS else "Bamboo materialized actor identities differ"


static func geometry_content_diagnostic(geometry: Dictionary, content: Dictionary) -> String:
	if not BambooRegion.validate(BambooField.compile(), geometry): return "Bamboo visual geometry is not an actual source crop"
	var scenario: Variant = content.get("scenarios", {}).get(BambooProtocol.SCENARIO_ID)
	if not scenario is RtScenarioDef: return "Bamboo visual scenario is missing"
	var physical: Dictionary = scenario.to_dict()
	for key: String in ["width", "height", "terrain"]:
		if physical.get(key) != geometry[key]: return "Bamboo visual grid differs from accepted content: " + key
	for unit: Dictionary in physical["units"]:
		var id: String = unit["unit_id"]
		var source_id: String = BambooProtocol.FIELD_ACTOR_IDS.get(id, "")
		if not geometry["actor_anchors"].has(source_id) or unit["cell"] != geometry["actor_anchors"][source_id]["cell"]:
			return "Bamboo visual source anchor differs: " + id
	return ""


func _ready() -> void:
	var diagnostic := "Bamboo presentation requires a verified host and source geometry"
	if _pending_entry_configured and _materialized_pending_configured and _checkpoint_sink.is_valid() \
			and not _bamboo_geometry.is_empty(): diagnostic = host_entry_diagnostic(_pending_entry, _materialized_pending_content)
	if diagnostic.is_empty(): diagnostic = geometry_content_diagnostic(_bamboo_geometry, _materialized_pending_content)
	if not diagnostic.is_empty():
		_reject_pending_entry(diagnostic); set_physics_process(false); set_process_input(false); return
	super._ready()
	if state.is_empty(): set_physics_process(false); return
	remove_child(room_hud); room_hud.queue_free()
	room_hud = BambooHud.new(); room_hud.name = "BambooCompactHud"; add_child(room_hud)
	room_hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT); room_hud.z_index = 5
	_bamboo_clip = Control.new(); _bamboo_clip.name = "BambooBattleViewport"
	_bamboo_clip.clip_contents = true; _bamboo_clip.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_bamboo_clip)
	board_view.canvas.reparent(_bamboo_clip)
	if not board_view.canvas.call("configure_bamboo_geometry", _bamboo_geometry):
		_reject_pending_entry("Bamboo board refused its exact physical source"); set_physics_process(false); return
	resized.connect(_layout_bamboo_viewport)
	_bamboo_ui_ready = true
	_layout_bamboo_viewport(); _refresh()


static func layout_facts(canvas_size: Vector2, draft_open: bool = false) -> Dictionary:
	var factor := maxf(0.5, minf(canvas_size.x / 640.0, canvas_size.y / 360.0))
	var full_board := Rect2(Vector2(6, 48) * factor, Vector2(maxf(1, canvas_size.x - 12 * factor), maxf(1, canvas_size.y - 72 * factor)))
	var split := chip_draft_layout(canvas_size, full_board)
	return {"scale": factor, "full_board_rect": full_board, "board_rect": split["board_rect"] if draft_open else full_board,
		"draft_rect": split["sidebar_rect"], "pause_rect": Rect2(Vector2(canvas_size.x - 144 * factor, 7 * factor), Vector2(62, 25) * factor),
		"exit_rect": Rect2(Vector2(canvas_size.x - 78 * factor, 7 * factor), Vector2(72, 25) * factor)}


static func viewport_rect(canvas_size: Vector2) -> Rect2:
	return layout_facts(canvas_size)["full_board_rect"]


func _layout_bamboo_viewport() -> void:
	if not _bamboo_ui_ready: return
	if size != _bamboo_layout_size or draft_panel.visible != _bamboo_layout_draft:
		_bamboo_layout_size = size; _bamboo_layout_draft = draft_panel.visible
		var safe: Rect2 = layout_facts(size, draft_panel.visible)["board_rect"]
		_bamboo_clip.position = safe.position; _bamboo_clip.size = safe.size
		# Leave room to read approaching enemies and retreat routes at both sizes.
		board_view.canvas.call("configure_live_viewport", Rect2(Vector2.ZERO, safe.size), 32.0, size)
	board_view.canvas.call("set_bamboo_suspended", paused or draft_panel.visible)


func _layout_room_draft() -> void:
	_room_draft_layout_pending = false
	if _room_built and _bamboo_ui_ready: _fit_chip_draft(viewport_rect(size))


func _refresh() -> void:
	super._refresh()
	if not _bamboo_ui_ready or state.is_empty(): return
	_layout_bamboo_viewport()
	board_view.hide(); board_view.canvas.show(); board_view.canvas.modulate = Color.WHITE
	var terminal := not String(state.get("terminal_result", "")).is_empty()
	var drained := terminal_drained(state)
	standalone_exit_button_text = "返回竹道" if terminal else "保存·菜单"
	var retry := "进度未保存 · 暂停键重试" if _checkpoint_failed else "结算未保存 · 返回重试" if not _host_retry_diagnostic.is_empty() else ""
	room_hud.call("present_host_state", _settlement_receipt, drained, retry)
	room_hud.call("present_room", state, _target_id, paused, _last_diagnostic, actor_display_names, standalone_exit_button_text, _causeway_gamepad_hints)
	var layout := layout_facts(size, draft_panel.visible)
	var factor: float = layout["scale"]
	_room_pause.position = layout["pause_rect"].position; _room_pause.size = layout["pause_rect"].size
	_room_pause.text = ("Start" if _causeway_gamepad_hints else "Space") + (" 继续" if paused else " 暂停")
	_room_exit.position = layout["exit_rect"].position; _room_exit.size = layout["exit_rect"].size
	_room_exit.text = standalone_exit_button_text; _room_exit.disabled = terminal and not drained
	for button: Button in [_room_pause, _room_exit]:
		button.add_theme_font_size_override("font_size", maxi(8, roundi(9 * factor)))
		button.visible = not draft_panel.visible
	_room_pause.visible = not draft_panel.visible and not drained
	board_view.set_combat_target_selection(not paused and not draft_panel.visible and not terminal)


func _request_exit() -> void:
	if state.is_empty(): return
	if String(state.get("terminal_result", "")).is_empty():
		if _request_checkpoint(): pending_menu_requested.emit()
		return
	super._request_exit()


func _is_terminal_drained(battle: Dictionary) -> bool:
	return terminal_drained(battle)


static func terminal_drained(battle: Dictionary) -> bool:
	if not BambooProtocol.RESULT_MAP.has(battle.get("terminal_result", "")) \
			or not battle.get("actors") is Dictionary or not battle.get("board") is Dictionary \
			or not String(battle.get("pending_terminal_result", "")).is_empty() \
			or not battle.get("projectiles", []).is_empty() or not battle.get("move_reservations", []).is_empty() \
			or BambooTraversal.has_airborne(battle): return false
	for id: String in BambooProtocol.ACTOR_IDS:
		var actor: Dictionary = battle["actors"].get(id, {})
		if actor.is_empty() or actor.get("is_moving", true) or BambooTraversal.is_busy(actor): return false
		var cell := [int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1))]
		if not BambooGrid.is_walkable(battle["board"], cell) or BambooGrid.height_at(battle["board"], cell) != 0: return false
	return true
