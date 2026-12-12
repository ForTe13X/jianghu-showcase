extends "res://labs/skeleton_lab/screens/skeleton_screen.gd"
## Read-only room view. Main owns every accepted edge, fixed-tick deadline,
## save and encounter. Interpolation here is local animation, never a World.

signal step_requested(direction: Vector2i)
signal leave_requested
signal battle_requested(actor_id: String)
signal ledger_requested
signal menu_requested

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Geometry = preload("res://labs/skeleton_lab/locations/escort_ledger_geometry.gd")
const EncounterSource = preload("res://labs/skeleton_lab/world_encounter.gd")
const UI = preload("res://assets/themes/jianghu_ui.gd")
const FONT = UI.BODY_FONT
const STICK_DEADZONE := 0.35

## One art-only specialization keeps the real crossbow actor ID. It reuses
## the existing depth renderer's scoped texture binding, not a renamed actor.
class ExplorerBoard extends "res://labs/combat_rt_lab/presentation/escort_ledger_board.gd":
	const HeroArt = preload("res://game/battle/escort_ledger_hero_art.gd")

	## Source atlas idle + two ordinary walking poses, not the separate run6
	## packet. Main's accepted edge progress alone selects the moving frame;
	## repeated drawing, pausing and canvas size cannot accumulate a stride.
	func hero_locomotion_facts() -> Dictionary:
		var actor: Dictionary = traversal_state.get("actors", {}).get("player", {})
		if actor.is_empty(): return {}
		var pose := depth_actor_pose("player")
		if pose.is_empty(): return {}
		var foot := depth_project(pose["cell"], float(pose["z"]))
		var result := HeroArt.locomotion(actor, int(traversal_state.get("spatial_tick", 0)),
			foot, float(_room_geometry()["cell_size"]), _live_scale())
		result["source"] = "accepted_main_edge_progress"
		result["frame_count"] = 2 # Compatibility: the original getter counts walking poses.
		return result

	func hero_art_facts() -> Dictionary:
		var actor: Dictionary = traversal_state.get("actors", {}).get("player", {})
		if actor.is_empty(): return {}
		if not bool(actor.get("is_downed", false)):
			var art := hero_locomotion_facts()
			art["frame_count"] = 3 # Idle column0 plus actual walking columns1/2.
			return art
		var foot := _actor_foot(actor)
		var rect := super.depth_actor_hit_rect(actor)
		return {"visible": true, "handled": false, "actor_id": "player", "kind": "fallback",
			"atlas_path": "", "region": Rect2(), "rect": rect, "feet_pivot": foot - rect.position,
			"foot": foot, "facing": Vector2i(int(actor.get("facing_x", 0)), int(actor.get("facing_y", 1))),
			"phase": "idle", "source": "inherited_downed_art", "frame_index": 0, "frame_count": 1,
			"directional": false, "fallback": true}

	func depth_actor_hit_rect(actor: Dictionary) -> Rect2:
		if String(actor.get("unit_id", "")) == "player":
			var art := hero_art_facts()
			if not art.is_empty(): return art["rect"]
		return super.depth_actor_hit_rect(actor)

	func _actor_foot(actor: Dictionary) -> Vector2:
		var pose := depth_actor_pose(String(actor.get("unit_id", "")))
		if not pose.is_empty(): return depth_project(pose["cell"], float(pose["z"]))
		return super._actor_foot(actor)

	func _draw_room_actor_ground_mark(actor: Dictionary, foot: Vector2, _width: float) -> void:
		var actor_id := String(actor.get("unit_id", ""))
		var row: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
		if row.is_empty(): return
		var cell := Vector2(int(row["cell_x"]), int(row["cell_y"]))
		var z := float(_visual_height(Vector2i(cell))) * 128.0
		var color := Color("#d7e7ca") if actor_id == "player" else Color("#bd8b69")
		draw_set_transform(foot, 0.0, Vector2(1, 0.42))
		draw_circle(Vector2.ZERO, 5.5 * _live_scale(), Color("#0d151475"))
		draw_set_transform(Vector2.ZERO)
		var mark := FollowViewport.cell_mark(_room_geometry(), cell, z, 0.55)
		_outline(mark, color, _live_scale())

	# Exploration is not a kernel movement-policy opt-in; only the local
	# Main-driven pose above interpolates. Its completed-cell mark stays put.
	func _draw_room_actor(actor: Dictionary) -> void:
		if String(actor.get("unit_id", "")) == "player" and not bool(actor.get("is_downed", false)):
			var art := hero_art_facts()
			var foot: Vector2 = art["foot"]
			var w := float(_room_geometry()["half_width"])
			_draw_room_actor_ground_mark(actor, foot, w)
			# Four explicit atlas rows, no mirroring or pose-specific body shift.
			draw_texture_rect_region(HeroArt.texture_for(art["atlas_path"]), art["rect"], art["region"])
			return
		if String(actor.get("unit_id", "")) != "crossbow":
			super._draw_room_actor(actor)
			return
		var prior: Dictionary = {}
		for pose: String in ["", "_attack", "_hit", "_down"]:
			prior[pose] = _room_textures.get("escort_looter" + pose, null)
			_room_textures["escort_looter" + pose] = _room_textures.get("bailian_crossbow" + pose, null)
		super._draw_room_actor(actor)
		for pose: String in ["", "_attack", "_hit", "_down"]:
			_room_textures["escort_looter" + pose] = prior[pose]

	func exploration_player_cue() -> Dictionary:
		var pose := depth_actor_pose("player")
		var actor: Dictionary = traversal_state.get("actors", {}).get("player", {})
		if pose.is_empty() or actor.is_empty(): return {}
		var factor := _live_scale()
		var foot := depth_project(pose["cell"], float(pose["z"]))
		var text := "我·行走" if bool(actor.get("is_moving", false)) else "我·停步"
		if bool(actor.get("is_downed", false)): text = "我·倒下"
		var preferred := Rect2(foot + Vector2(18 * factor, -_room_character_size().y - 19 * factor), Vector2(56, 16) * factor)
		var bodies: Array[Rect2] = []
		for body: Dictionary in _depth_live_body_rects(): bodies.append(body["rect"])
		var offsets: Array[Vector2] = [Vector2.ZERO, Vector2(-92, 0) * factor, Vector2(0, -22) * factor]
		return {"actor_id": "player", "text": text, "foot": foot,
			"rect": _depth_place_copy(preferred, offsets, bodies), "source": "world_pose_and_owned_step_animation"}

	func _draw_depth_orientation() -> void:
		super._draw_depth_orientation()
		var cue := exploration_player_cue()
		if cue.is_empty(): return
		# The header and actual foot marker identify ordinary idle/walk already.
		if not bool(traversal_state.get("actors", {}).get("player", {}).get("is_downed", false)): return
		var rect: Rect2 = cue["rect"]
		var factor := _live_scale()
		draw_rect(rect, Color("#131e18eb"))
		draw_string(ROOM_FONT, rect.position + Vector2(4, 12) * factor, cue["text"],
			HORIZONTAL_ALIGNMENT_LEFT, -1, int(12 * factor), Color("#e1dfbc"))

var board: ExplorerBoard
var _clip: Control
var _header: Panel
var _footer: Panel
var _name: Label
var _resources: Label
var _location: Label
var _context: Label
var _hints: Label
var _fallback: Label
var _context_button: Button
var _exit_button: Button
var _menu_button: Button
var _build_button: Button
var _world: Dictionary = {}
var _visit: Dictionary = {}
var _actors: Dictionary = {}
var _names: Dictionary = {}
var _geometry: Dictionary = {}
var _motion: Dictionary = {}
var _keys: Dictionary = {}
var _dpad: Dictionary = {}
var _stick := Vector2.ZERO
var _facing := Vector2i.UP
var _last_intent := Vector2i.ZERO
var _step_request_latched := false
var _input_enabled := true
var _controller_hints := false
var _notice := ""
var _configuration_result: Dictionary = {"ok": false, "diagnostic": "尚未配置账房来源"}
var _build_open := false
var _civil_held := false
var _build_modal: Control
var _recovery_options: Array[Dictionary] = []


func enter(context: Dictionary) -> void:
	var state: Variant = context.get("state", null)
	if state is Dictionary:
		_configuration_result = configure(state)
		set_recovery_options(context.get("consumables", []))
	else:
		_configuration_result = {"ok": false, "diagnostic": "账房入口缺少实际世界"}


func configuration_result() -> Dictionary:
	return _configuration_result.duplicate(true)


func configure(world_state: Dictionary) -> Dictionary:
	_geometry = Geometry.definition()
	var template := EncounterSource.load_template("encounter.qinghe.escort_ledger")
	if template == null: return {"ok": false, "diagnostic": "ledger presentation source names unavailable"}
	_names.clear()
	for unit: Dictionary in template.to_dict()["units"]:
		_names[String(unit["id"])] = String(unit["character"]["display_name"])
	_configuration_result = snap_world(world_state)
	return _configuration_result.duplicate(true)


func sync_world(world_state: Dictionary) -> Dictionary:
	if not World.is_valid(world_state) or not world_state.get("active_battle", {}).is_empty():
		return {"ok": false, "diagnostic": "ledger explorer requires a valid nonpending world"}
	var visit := World.escort_ledger_visit(world_state)
	var actors := World.escort_ledger_room_actors(world_state)
	if visit.is_empty() or not actors.has("player") or _names.is_empty():
		return {"ok": false, "diagnostic": "ledger explorer requires its actual entered visit and actor endpoints"}
	_world = world_state.duplicate(true)
	_visit = visit.duplicate(true)
	_actors = actors.duplicate(true)
	if is_node_ready(): _present()
	return {"ok": true, "diagnostic": ""}


func snap_world(world_state: Dictionary) -> Dictionary:
	# Invalid restoration cannot replace the last good view or its local step.
	var result := sync_world(world_state)
	if not result.get("ok", false): return result
	_motion.clear()
	_step_request_latched = false
	_notice = ""
	if is_node_ready(): _present()
	return result


func begin_step(from_cell: Variant, to_cell: Variant, duration_ticks: int) -> bool:
	var from := _as_cell(from_cell)
	var to := _as_cell(to_cell)
	if _world.is_empty() or not _motion.is_empty() or duration_ticks < 1 \
			or from != _as_cell(_visit["cell"]) or absi(to.x - from.x) + absi(to.y - from.y) != 1:
		return false
	var probe := World.probe_escort_ledger_step(_world, [to.x - from.x, to.y - from.y], _geometry)
	if not probe.get("ok", false) or int(probe["duration_ticks"]) != duration_ticks \
			or _as_cell(probe["to_cell"]) != to:
		return false
	_motion = {"from": from, "to": to, "duration_ticks": duration_ticks, "alpha": 0.0}
	_facing = to - from
	_step_request_latched = true
	_notice = ""
	if is_node_ready(): _present()
	return true


func set_step_progress(alpha: float) -> void:
	if _motion.is_empty() or not is_finite(alpha): return
	_motion["alpha"] = clampf(alpha, 0.0, 1.0)
	if is_node_ready(): _present()


func finish_step(world_state: Dictionary) -> Dictionary:
	# Main supplies the committed winner; alpha==1 alone cannot move an anchor.
	return snap_world(world_state)


func set_input_enabled(enabled: bool) -> void:
	_input_enabled = enabled
	_clear_input()
	if is_node_ready(): _refresh_text()


func show_diagnostic(text: String) -> void:
	_notice = text
	if is_node_ready(): _refresh_text()


func build_workspace_context_allowed() -> bool:
	return _can_interact() and not _build_open and World.is_valid(_world) \
		and _world.get("active_battle", {}).is_empty()


func set_build_workspace_open(open: bool, view: Control = null) -> void:
	_build_open = open
	_build_modal = view if open else null
	_clear_input()
	if is_node_ready(): _refresh_text()


func set_civil_time_hold(held: bool) -> void:
	_civil_held = held
	_clear_input()
	if is_node_ready(): _refresh_text()


## Main's existing typed consumption projection owns usability/healing facts.
## This screen neither grants an item nor calculates an effect/delta.
func set_recovery_options(options: Array) -> void:
	_recovery_options.clear()
	for value: Variant in options:
		if not value is Dictionary: continue
		if not value.get("id") is String or not value.get("display_name") is String \
				or typeof(value.get("heal")) != TYPE_INT or typeof(value.get("count")) != TYPE_INT \
				or typeof(value.get("usable")) != TYPE_BOOL: continue
		if value["heal"] > 0 and value["count"] > 0 and value["usable"]:
			_recovery_options.append(value.duplicate(true))
	if is_node_ready(): _refresh_text()


func request_build_workspace() -> void:
	if build_workspace_context_allowed():
		_clear_input()
		build_workspace_requested.emit()


func request_rally() -> void:
	if _can_interact() and World.can_rally(_world): rally_requested.emit()


func request_recovery() -> void:
	if not _can_interact() or World.can_act(_world) or World.is_run_terminal(_world): return
	if not _recovery_options.is_empty(): consume_requested.emit(String(_recovery_options[0]["id"]))
	elif World.can_rally(_world): rally_requested.emit()


func view_facts() -> Dictionary:
	return {"visit": _visit.duplicate(true), "actors": _actors.duplicate(true),
		"names": _names.duplicate(true), "motion": _motion.duplicate(true),
		"facing": _facing, "context": context_facts(), "input_enabled": _input_enabled,
		"card_queue_visible": false, "animation_note": "敌方步行动画静帧回退",
		"workspace_open": _build_open, "civil_held": _civil_held,
		"recovery_options": _recovery_options.duplicate(true), "can_rally": World.can_rally(_world)}


func context_facts() -> Dictionary:
	if _visit.is_empty(): return {"kind": "none", "text": "未进入账房", "can_leave": false}
	var at := _as_cell(_visit["cell"])
	var can_leave := Geometry.exit_cells().has([at.x, at.y])
	if not _motion.is_empty(): return {"kind": "none", "text": "行走中 · 到达后交互", "can_leave": false}
	var nearby: Array[String] = []
	for actor_id: String in _actors:
		if actor_id == "player": continue
		var actor: Dictionary = _actors[actor_id]
		var cell := _as_cell(actor["cell"])
		if int(actor["hp"]) > 0 and int(actor["height"]) == int(_visit["height"]) \
				and absi(cell.x - at.x) + absi(cell.y - at.y) == 1:
			nearby.append(actor_id)
	nearby.sort()
	if not nearby.is_empty() and not String(_visit.get("last_encounter_battle_id", "")).is_empty():
		return {"kind": "none", "text": "此轮交锋已结束 · 可沿原路返回院落", "can_leave": can_leave}
	for actor_id: String in nearby:
		if _as_cell(_actors[actor_id]["cell"]) - at == _facing:
			return {"kind": "battle", "actor_id": actor_id, "text": "与%s交锋" % _names.get(actor_id, actor_id), "can_leave": can_leave}
	if not nearby.is_empty():
		return {"kind": "battle", "actor_id": nearby[0], "text": "与%s交锋" % _names.get(nearby[0], nearby[0]), "can_leave": can_leave}
	for desk: Array in _geometry.get("features", {}).get("ledger_desks", []):
		if absi(int(desk[0]) - at.x) + absi(int(desk[1]) - at.y) == 1 \
				and Geometry.definition()["elevation"]["height_rows"][int(desk[1])][int(desk[0])] == int(_visit["height"]):
			var cleared := bool(_visit.get("encounter_cleared", false))
			var claimed := World.escort_ledger_manual_claimed(_world)
			return {"kind": "ledger" if cleared and not claimed else "none",
				"text": "残卷已取得 · 可在行装中研习" if claimed else "收取追风纵残卷" if cleared \
				else "封存账册 · 先清理厅内敌手", "can_leave": can_leave}
	if can_leave: return {"kind": "leave", "text": "返回废镖局院落", "can_leave": true}
	return {"kind": "none", "text": "寻找账桌或沿宽梯登上高廊", "can_leave": false}


func request_context() -> void:
	if not _can_interact(): return
	if not World.can_act(_world):
		request_recovery()
		return
	var context := context_facts()
	match String(context["kind"]):
		"battle": battle_requested.emit(String(context["actor_id"]))
		"ledger": ledger_requested.emit()
		"leave": leave_requested.emit()


func request_leave() -> void:
	if _can_interact() and World.can_act(_world) and bool(context_facts().get("can_leave", false)): leave_requested.emit()


func request_menu() -> void:
	if _can_interact(): menu_requested.emit()


func _can_interact() -> bool:
	return _input_enabled and not _civil_held and not _build_open \
		and not _world.is_empty() and _motion.is_empty()


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_build_ui()
	resized.connect(_layout)
	_layout()
	if not _world.is_empty(): _present()


func _build_ui() -> void:
	_clip = Control.new()
	_clip.name = "WorldClip"
	_clip.clip_contents = true
	_clip.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_clip)
	board = ExplorerBoard.new()
	board.name = "LedgerBoard"
	board.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_clip.add_child(board)
	_header = _panel()
	_footer = _panel()
	_name = _label(_header)
	_resources = _label(_header)
	_location = _label(_header)
	_context = _label(_footer)
	_hints = _label(_footer)
	_fallback = _label(_footer)
	_context_button = _button(_footer, "交互", request_context)
	_exit_button = _button(_footer, "离开", _on_secondary_pressed)
	_menu_button = _button(_header, "菜单", request_menu)
	_build_button = _button(_header, "行装", request_build_workspace)


func _panel() -> Panel:
	var panel := Panel.new()
	var box := StyleBoxFlat.new()
	box.bg_color = UI.SURFACE
	box.border_color = UI.BRASS
	box.set_border_width_all(1)
	panel.add_theme_stylebox_override("panel", box)
	panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(panel)
	return panel


func _label(parent: Control) -> Label:
	var label := Label.new()
	label.add_theme_font_override("font", FONT)
	label.add_theme_color_override("font_color", UI.TEXT)
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	label.clip_text = true
	parent.add_child(label)
	return label


func _button(parent: Control, text: String, callback: Callable) -> Button:
	var button := Button.new()
	button.text = text
	button.focus_mode = Control.FOCUS_NONE
	button.add_theme_font_override("font", FONT)
	button.add_theme_color_override("font_color", UI.TEXT)
	button.add_theme_color_override("font_disabled_color", UI.DISABLED)
	button.add_theme_stylebox_override("normal", UI.box(UI.INK, UI.LINE, 1, 2))
	button.add_theme_stylebox_override("hover", UI.box(UI.RAISED, UI.FOCUS, 1, 2))
	button.add_theme_stylebox_override("pressed", UI.box(UI.RAISED, UI.FOCUS, 1, 2))
	button.add_theme_stylebox_override("disabled", UI.box(UI.DISABLED_SURFACE, UI.LINE, 1, 2))
	button.pressed.connect(callback)
	parent.add_child(button)
	return button


func _layout() -> void:
	if board == null: return
	var factor := maxf(0.5, minf(size.x / 640.0, size.y / 360.0))
	_name.add_theme_font_override("font", UI.TITLE_FONT)
	for label: Label in [_name, _resources, _location, _context, _hints, _fallback]:
		label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		label.add_theme_font_size_override("font_size", int((UI.HEADING_SIZE if label == _name else UI.BODY_SIZE if label == _resources else UI.CAPTION_SIZE) * factor))
	for button: Button in [_context_button, _exit_button, _menu_button, _build_button]:
		button.add_theme_font_size_override("font_size", int(11 * factor))
	_header.position = Vector2.ZERO
	_header.size = Vector2(size.x, 36 * factor)
	_footer.position = Vector2(0, size.y - 40 * factor)
	_footer.size = Vector2(size.x, 40 * factor)
	_clip.position = Vector2(0, 36 * factor)
	_clip.size = Vector2(size.x, maxf(1, size.y - 76 * factor))
	board.configure_live_viewport(Rect2(Vector2.ZERO, _clip.size), 44.0, size)
	_name.position = Vector2(8, 4) * factor
	_name.size = Vector2(94, 28) * factor
	_resources.position = Vector2(108, 4) * factor
	_resources.size = Vector2(208, 28) * factor
	_location.position = Vector2(324, 4) * factor
	_location.size = Vector2(size.x - 504 * factor, 28 * factor)
	_menu_button.position = Vector2(size.x - 82 * factor, 4 * factor)
	_menu_button.size = Vector2(74, 28) * factor
	_build_button.position = Vector2(size.x - 172 * factor, 4 * factor)
	_build_button.size = Vector2(84, 28) * factor
	_context.position = Vector2(8, 0) * factor
	_context.size = Vector2(size.x - 190 * factor, 21 * factor)
	_hints.position = Vector2(8, 21) * factor
	_hints.size = Vector2(180, 19) * factor
	_fallback.position = Vector2(size.x - 190 * factor, 21 * factor)
	_fallback.size = Vector2(182, 19) * factor
	_fallback.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_fallback.add_theme_color_override("font_color", UI.MUTED)
	_context_button.position = Vector2(size.x - 174 * factor, 0)
	_context_button.size = Vector2(88, 21) * factor
	_exit_button.position = Vector2(size.x - 80 * factor, 0)
	_exit_button.size = Vector2(72, 21) * factor
	_refresh_text()

func _present() -> void:
	var actors: Dictionary = {}
	var facts: Array[Dictionary] = []
	var animation_tick := floori(float(_motion.get("alpha", 0.0)) * int(_motion.get("duration_ticks", 0)))
	for actor_id: String in _actors:
		var row: Dictionary = _actors[actor_id]
		var cell := _as_cell(row["cell"])
		var moving := actor_id == "player" and not _motion.is_empty()
		var facing: Vector2i = (_motion["to"] - _motion["from"]) if moving else _facing \
			if actor_id == "player" else Vector2i.LEFT
		var view := {"unit_id": actor_id, "side": row["side"], "cell_x": cell.x, "cell_y": cell.y,
			"cell": [cell.x, cell.y], "is_moving": moving, "is_downed": int(row["hp"]) <= 0,
			"is_escaped": false, "lightness_phase": "idle", "action_phase": "idle",
			"facing_x": facing.x, "facing_y": facing.y, "hp": row["hp"], "hp_max": row["hp_max"]}
		if moving:
			view.merge({"move_from_x": _motion["from"].x, "move_from_y": _motion["from"].y,
				"move_to_x": _motion["to"].x, "move_to_y": _motion["to"].y,
				"move_start_tick": 0, "move_finish_tick": _motion["duration_ticks"]})
		actors[actor_id] = view
		facts.append(view.duplicate(true))
	# This is explicitly a view transport dictionary, not a kernel checkpoint:
	# no battle_id, rules, decks, RNG, offense, outcomes or fake pending source.
	var display := {"phase": "exploration", "terminal_result": "", "spatial_tick": animation_tick,
		"actors": actors, "board": _geometry}
	board.present_battle(Geometry.WIDTH, Geometry.HEIGHT, _geometry["terrain"], facts)
	board.present_walk_context(_geometry, _walk_facts())
	board.present_traversal_state(display, {})
	board.configure_room_presentation(_geometry)
	_refresh_text()


func _refresh_text() -> void:
	if _name == null or _actors.is_empty(): return
	var player: Dictionary = _actors["player"]
	_name.text = "%s · %s" % [_names.get("player", ""), "负伤" if World.is_wounded(_world) else "探索"]
	_resources.text = "气血 %d/%d   内息 %d/%d" % [player["hp"], player["hp_max"], player["qi"], player["qi_max"]]
	var at := _as_cell(_visit["cell"])
	_location.text = "账房 · %s · %s" % ["高廊" if int(_visit["height"]) > 0 else "主厅",
		"泥地" if Geometry.surface_at([at.x, at.y]) == "mud" else "石地" if Geometry.surface_at([at.x, at.y]) == "stone" else "木地"]
	var context := context_facts()
	_context.text = _notice if not _notice.is_empty() else String(context["text"])
	_context.tooltip_text = _context.text
	_hints.text = "LS/十字键 行走" if _controller_hints else "WASD/方向键 行走"
	_fallback.text = "敌方步行动画静帧回退"
	_menu_button.text = "菜单 Start" if _controller_hints else "菜单 Esc"
	_build_button.text = "行装 Back" if _controller_hints else "行装 Tab"
	_context_button.text = "A 交互" if _controller_hints else "E 交互"
	_exit_button.text = "B 离开" if _controller_hints else "离开"
	_context_button.disabled = not _can_interact() or String(context["kind"]) == "none"
	_exit_button.disabled = not _can_interact() or not bool(context.get("can_leave", false)) or not World.can_act(_world)
	_menu_button.disabled = not _can_interact()
	_build_button.disabled = not build_workspace_context_allowed()
	if not World.can_act(_world):
		_context.text = "已倒下 · 服药或勉强起身（气血上限-%d）" % World.COLLAPSE_HP_MAX_COST
		_context.tooltip_text = _context.text
		_context_button.text = ("A " if _controller_hints else "E ") + ("服药" if not _recovery_options.is_empty() else "起身")
		_context_button.disabled = not _can_interact() or World.is_run_terminal(_world) \
			or (_recovery_options.is_empty() and not World.can_rally(_world))
		if not _recovery_options.is_empty():
			_context_button.tooltip_text = "服用%s ×1（持有%d）" % [_recovery_options[0]["display_name"], _recovery_options[0]["count"]]
		_exit_button.text = "起身"
		_exit_button.disabled = not _can_interact() or not World.can_rally(_world)
		_exit_button.tooltip_text = "勉强起身：气血上限-%d" % World.COLLAPSE_HP_MAX_COST
	else:
		_context_button.tooltip_text = String(context["text"])
		_exit_button.tooltip_text = "由实际出口返回院落"


func _on_secondary_pressed() -> void:
	if World.can_act(_world): request_leave()
	else: request_rally()


func _walk_facts() -> Dictionary:
	if _visit.is_empty(): return {"visible": false}
	var from := _as_cell(_visit["cell"])
	if not _motion.is_empty():
		var to: Vector2i = _motion["to"]
		return {"visible": true, "from_cell": [from.x, from.y], "to_cell": [to.x, to.y],
			"legal": true, "accepted": true, "duration": _motion["duration_ticks"],
			"remaining": ceili((1.0 - float(_motion["alpha"])) * int(_motion["duration_ticks"]))}
	var target := from + _facing
	var probe := World.probe_escort_ledger_step(_world, [_facing.x, _facing.y], _geometry)
	return {"visible": true, "from_cell": [from.x, from.y], "to_cell": [target.x, target.y],
		"legal": bool(probe.get("ok", false)), "accepted": false,
		"duration": int(probe.get("duration_ticks", 0)), "remaining": 0}


func _process(_delta: float) -> void:
	if not _input_enabled or _civil_held or _build_open or not is_visible_in_tree() or _world.is_empty(): return
	var direction := _read_direction()
	if direction != _last_intent:
		_last_intent = direction
		_step_request_latched = false
		if direction != Vector2i.ZERO: _facing = direction
		if _motion.is_empty(): _present()
	if direction == Vector2i.ZERO or not _motion.is_empty() or _step_request_latched: return
	_step_request_latched = true
	var probe := World.probe_escort_ledger_step(_world, [direction.x, direction.y], _geometry)
	if not probe.get("ok", false):
		_notice = "前方不可通行" if not Geometry.is_passable([_as_cell(_visit["cell"]).x + direction.x, _as_cell(_visit["cell"]).y + direction.y]) else String(probe.get("diagnostic", "当前不可行走"))
		_refresh_text()
		return
	step_requested.emit(direction)


func _unhandled_input(event: InputEvent) -> void:
	if not _input_enabled or _civil_held or _build_open or not is_visible_in_tree(): return
	var request := Callable()
	if event is InputEventKey:
		if event.echo: return
		var key: int = int(event.physical_keycode) if event.physical_keycode != 0 else int(event.keycode)
		if key in [KEY_W, KEY_A, KEY_S, KEY_D, KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT]:
			_controller_hints = false
			_keys[key] = event.pressed
		elif event.pressed:
			if key in [KEY_E, KEY_ENTER]: request = request_context
			elif key == KEY_ESCAPE: request = request_menu
			elif key == KEY_TAB: request = request_build_workspace
	elif event is InputEventJoypadMotion and event.axis in [JOY_AXIS_LEFT_X, JOY_AXIS_LEFT_Y]:
		_controller_hints = true
		if event.axis == JOY_AXIS_LEFT_X: _stick.x = event.axis_value
		else: _stick.y = event.axis_value
	elif event is InputEventJoypadButton:
		_controller_hints = true
		if event.button_index in [JOY_BUTTON_DPAD_UP, JOY_BUTTON_DPAD_DOWN, JOY_BUTTON_DPAD_LEFT, JOY_BUTTON_DPAD_RIGHT]:
			_dpad[event.button_index] = event.pressed
		elif event.pressed:
			if event.button_index == JOY_BUTTON_A: request = request_context
			elif event.button_index == JOY_BUTTON_B: request = request_leave
			elif event.button_index == JOY_BUTTON_START: request = request_menu
			elif event.button_index == JOY_BUTTON_BACK: request = request_build_workspace
	else: return
	# A host callback may synchronously remove this screen from the tree.
	# Consume the event while its viewport is still owned, then leave without
	# touching view controls after dispatch. Input matching/gates stay local.
	get_viewport().set_input_as_handled()
	if request.is_valid():
		request.call()
		return
	_refresh_text()


func _read_direction() -> Vector2i:
	var digital := Vector2i(int(_keys.get(KEY_D, false) or _keys.get(KEY_RIGHT, false) or _dpad.get(JOY_BUTTON_DPAD_RIGHT, false)) \
		- int(_keys.get(KEY_A, false) or _keys.get(KEY_LEFT, false) or _dpad.get(JOY_BUTTON_DPAD_LEFT, false)),
		int(_keys.get(KEY_S, false) or _keys.get(KEY_DOWN, false) or _dpad.get(JOY_BUTTON_DPAD_DOWN, false)) \
		- int(_keys.get(KEY_W, false) or _keys.get(KEY_UP, false) or _dpad.get(JOY_BUTTON_DPAD_UP, false)))
	if digital != Vector2i.ZERO:
		if digital.x != 0 and digital.y != 0:
			return Vector2i(digital.x, 0) if _last_intent.x != 0 else Vector2i(0, digital.y)
		return digital
	if maxf(absf(_stick.x), absf(_stick.y)) < STICK_DEADZONE: return Vector2i.ZERO
	return Vector2i(int(signf(_stick.x)), 0) if absf(_stick.x) > absf(_stick.y) else Vector2i(0, int(signf(_stick.y)))


func _clear_input() -> void:
	_keys.clear()
	_dpad.clear()
	_stick = Vector2.ZERO
	_last_intent = Vector2i.ZERO
	_step_request_latched = false


func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_WINDOW_FOCUS_OUT or what == NOTIFICATION_VISIBILITY_CHANGED:
		_clear_input()


func _as_cell(value: Variant) -> Vector2i:
	if value is Vector2i: return value
	if value is Array and value.size() == 2 and typeof(value[0]) == TYPE_INT and typeof(value[1]) == TYPE_INT:
		return Vector2i(value[0], value[1])
	return Vector2i(-1, -1)
