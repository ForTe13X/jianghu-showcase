class_name SkeletonQingheTownScreen
extends SkeletonScreen

signal town_scavenge_requested()
signal rich_market_requested(request: Dictionary)
signal disturb_requested()
signal violent_requested(target_id: String, binding: String)
signal a_he_tea_requested()
signal qinghe_inn_rest_requested()
signal qinghe_civil_sleep_requested()
signal town_exit_requested(exit_id: String, to_tile_id: String, projection_binding: String)
signal lu_qing_departure_requested(address: Dictionary)
signal lu_qing_rest_requested

var _lu_companion_context: Dictionary = {}
var _lu_depart: Button
var _lu_rest: Button
var _lu_service_hint: Label
var _lu_service_pending := false

const MAP_SIZE := QingheTownLayout.MAP_SIZE
const VIEWPORT_SIZE := QingheTownLayout.VIEWPORT_SIZE
const PLAYER_SPEED := 180.0
const RUN_SPEED_MULTIPLIER := 1.65
const ResidentMotion := preload("res://labs/skeleton_lab/presentation/resident_actor_motion.gd")
const LocalResidentCatalog := preload("res://game/battle/local_civilian_combat_catalog.gd")
const LocalCivilianSource := preload("res://game/battle/local_civilian_source_v1.gd")
const LocalCivilianSourceV2 := preload("res://game/battle/local_civilian_source_v2.gd")
const LocalActorMotion := preload("res://labs/skeleton_lab/presentation/local_actor_motion.gd")
const CivilLifeProjection := preload("res://labs/skeleton_lab/presentation/qinghe_life_projection.gd")
const CivilLifeRules := preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const CivilLifeCatalog := preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const InnModelView := preload("res://labs/skeleton_lab/presentation/sihai_inn_model_view.gd")
const PLAYER_RUN_SHEET: Texture2D = preload("res://labs/skeleton_lab/assets/local_actor_motion/chen_yu_run6.png")
const KEY_NUDGE_DISTANCE := 8.0
const NPCS := QingheTownLayout.NPCS
const Ui = preload("res://assets/themes/jianghu_ui.gd")
const FONT: Font = Ui.BODY_FONT
const ICON_HEALTH: Texture2D = preload("res://assets/ui/qinghe_town/icon_health_16.png")
const ICON_SATIETY: Texture2D = preload("res://assets/ui/qinghe_town/icon_satiety_16.png")
const METER_HEIGHT := 4
const METER_HEALTHY := Ui.SUCCESS
const METER_LOW := Ui.FOCUS
const METER_CRITICAL := Ui.DANGER
const SATIETY_TINT := Ui.JADE
const ICON_INTERACT: Texture2D = preload("res://assets/ui/qinghe_town/icon_interact_16.png")
const ICON_LOG: Texture2D = preload("res://assets/ui/qinghe_town/icon_log_16.png")
const ICON_SAVE: Texture2D = preload("res://assets/ui/qinghe_town/icon_save_16.png")
const ICON_WARNING: Texture2D = preload("res://assets/ui/qinghe_town/icon_warning_16.png")
const BUILDING_STATES: Texture2D = preload("res://labs/skeleton_lab/assets/qinghe_town/dense/qinghe_building_states.png")
const SITE_MARKER: Texture2D = preload("res://labs/skeleton_lab/assets/qinghe_town/dense/current_site_marker_16.png")
const ACTOR_CELL := 48
const ACTOR_PIVOT := Vector2(24, 45)
const PLAYER_SHEET: Texture2D = preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_chen_yu.png")
## 48x48 cells: rows down/left/right/up, columns idle/walk_1/walk_2 (see import_character.py).
const ACTOR_SHEETS := {
	"a_he": preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_a_he.png"),
	"lu_qing": preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_lu_qing.png"),
	"lin_wan": preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_lin_wan.png"),
	"rival": preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_rival.png"),
	"storyteller": preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_storyteller.png"),
}
## `ambient` art_column 0..7 selects a resident role sheet. Columns 0-3 are the
## four named residents' sheets (they are also the interior projections' art);
## 4-7 are street-only trades, added so a crowded street is not four faces
## repeated. `art_column` wraps, so an out-of-range column can never crash.
const AMBIENT_SHEETS: Array[Texture2D] = [
	preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_innkeeper.png"),
	preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_kitchen_aunt.png"),
	preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_courier.png"),
	preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_cloth_merchant.png"),
	preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_farmer.png"),
	preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_water_carrier.png"),
	preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_old_scholar.png"),
	preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_market_woman.png"),
]
const RIVAL := {"id": "npc.qinghe.rival", "name_key": "rival_name", "pos": QingheTownLayout.RIVAL_POSITION}
const MARKET_POS := QingheTownLayout.JUNCTION_POSITION
const RECOVERY_INLINE_LIMIT := 2
const CONTEXT_ACTIONS := [
	"_scavenge", "_rival", "_disturb", "_violent", "_site_action", "_talk",
	"_tea", "_wardrobe", "_housing_rest", "_civil_sleep",
	"_lu_depart", "_lu_rest",
]
const UI_THEME: Theme = preload("res://assets/themes/jianghu_theme.tres")

var _context: Dictionary = {}
# Canvas draw commands retain an RID, not the temporary load() Resource.
# Keep admitted walk atlases alive until this renderer is destroyed.
var _resident_walk_textures: Dictionary = {}
var _player := Vector2(40, 456)
var _site_id := QingheTownLayout.SITE_STREET
var _floor_id := QingheTownLayout.FLOOR_EXTERIOR
var _transition := "none"
var _location_projection: Dictionary = {}
var _scavenge_receipt := ""
var _tea_receipt := ""
var _housing_rest_receipt := ""
var _disturb_receipt: Dictionary = {}
var _violent_receipt: Dictionary = {}
var _notice := ""
var _near_kind := ""
var _near_actor_id := ""
var _previous_near_key := ""
var _facing_row := 0
var _walk_frame := 0
# Retained local snapshot field for old consumers; stride now follows distance.
var _walk_clock := 0.0
var _player_motion := LocalActorMotion.new()
var _run_keyboard_held := false
var _run_trigger_devices: Dictionary = {}
var _fallback_joy_held: Dictionary = {}
var _window_focused := true
var _scavenge: Button
var _rival: Button
var _disturb: Button
var _violent: Button
var _talk: Button
var _tea: Button
var _wardrobe: Button
var _housing_rest: Button
var _civil_sleep: Button
var _civil_time_held := false
var _civil_visual_phase := 1.0
## Immutable physical source only; current life is revalidated for every intent.
var _civil_source: CivilLifeCatalog.SourceContext
var _civil_facing: Dictionary = {}
var _site_action: Button
var _menu: Button
var _atlas_button: Button
var _journal_button: Button
var _journal: SkeletonQingheJournal
var _journal_focus_return: Control
var _build_workspace_open := false
var _build_workspace_modal: Control
var _build_workspace_opener: Control
var _build_journal_suspended := false
var _build_journal_focus_key := ""
var _movement_rearm := false
var _interaction_sheet: PanelContainer
var _interaction_box: VBoxContainer
var _actor_label: Label
var _role_label: Label
var _resident_health: VBoxContainer
var _resident_health_label: Label
var _resident_health_bar: ProgressBar
var _proximity_label: Label
var _dialogue: Label
var _recovery_panel: PanelContainer
var _recovery_title: Label
var _recovery_actions: VBoxContainer
var _recovery_open := false
var _recovery_pending := false
var _housing_rest_pending := false
var _disturb_pending := false
var _violent_pending := false
var _violent_armed_binding := ""
var _hint: Label
var _hud: Label
var _location: Label
var _hp_bar: ProgressBar
var _satiety_bar: ProgressBar
var _hp_value: Label
var _status_actions: HBoxContainer
var _camera: Camera2D
var _hud_layer: CanvasLayer
var _local_actions: VBoxContainer
var _detail: Control
var _detail_panel: PanelContainer
var _detail_text: Label
var _detail_footer: HBoxContainer
var _detail_close: Button
var _detail_action: Button
var _detail_action_parent: Node
var _detail_action_index := -1
var _detail_near_key := ""
var _detail_focus_return: Control
var _modal_control_state: Dictionary = {}
const CIVILIAN_TARGET_ID := "npc.qinghe.a_he"
const CIVILIAN_SOURCE_ID := "civilian_a_he_tea_source_v1"
const CIVILIAN_SCENARIO_ID := "rt.scenario.civilian_a_he_tea_v1"
const CIVILIAN_TECHNIQUE_ICONS := {
	"rt.skill.civilian_tea_hengsao_qianjun": preload("res://assets/build_workspace_v1/icons/technique.hengsao_qianjun.png"),
	"rt.skill.civilian_tea_hantan_zhang": preload("res://assets/build_workspace_v1/icons/technique.hantan_zhang.png"),
	"rt.skill.civilian_tea_liuye_feidao": preload("res://assets/build_workspace_v1/icons/technique.liuye_feidao.png"),
	"rt.skill.civilian_tea_pofeng_dao": preload("res://assets/build_workspace_v1/icons/technique.pofeng_dao.png"),
	"rt.skill.huqishi": preload("res://assets/build_workspace_v1/icons/technique.huqishi.png")}
var _civilian_act_active := false
var _civilian_target_id := CIVILIAN_TARGET_ID
var _civilian_scene_geometry: Dictionary = {}
var _civilian_actor_projection: Dictionary = {}
var _civilian_board_terrain: Array = []
var _civilian_projectile_projection: Array[Dictionary] = []
var _civilian_visual_tick := 0
var _civilian_player_offset := Vector2.ZERO
var _civilian_resident_offset := Vector2.ZERO
var _civilian_hud_was_visible := true
var _civilian_prepared_skills: Array[String] = []
var _sihai_model_layer: CanvasLayer
var _sihai_model_view: SihaiInnModelView
var _sihai_model_active := false
var _sihai_inspect_button: Button
var _sihai_inspector: Control
var _sihai_inspect_panel: PanelContainer
var _sihai_inspect_close: Button
var _sihai_inspect_focus_return: Control
var _sihai_inspect_held: Dictionary = {}
var _sihai_card_fit_queued := false

func enter(context: Dictionary) -> void:
	_context = context.duplicate(true)
	var lu_facts: Variant = context.get("lu_qing_companion", {})
	_lu_companion_context = lu_facts.duplicate(true) if lu_facts is Dictionary else {}
	_civil_source = null
	_scavenge_receipt = String(context.get("scavenge_receipt", ""))
	_tea_receipt = String(context.get("a_he_tea_receipt", ""))
	_housing_rest_receipt = String(context.get("qinghe_inn_rest_receipt", ""))
	var disturb_v: Variant = context.get("qinghe_disturb_receipt", {})
	_disturb_receipt = (disturb_v as Dictionary).duplicate(true) if disturb_v is Dictionary else {}
	var violent_v: Variant = context.get("qinghe_resident_violence_receipt", {})
	_violent_receipt = (violent_v as Dictionary).duplicate(true) if violent_v is Dictionary else {}
	_reset_projection_from_context()

func _ready() -> void:
	_player_motion.set_run_art_available(true)
	# Control culling follows its rectangle, not the custom map draw extent.
	# Grow toward the map edge so camera/HUD origins stay fixed on resize.
	grow_horizontal = Control.GROW_DIRECTION_END
	grow_vertical = Control.GROW_DIRECTION_END
	custom_minimum_size = MAP_SIZE
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_camera = get_node("Camera2D") as Camera2D
	_hud_layer = get_node("HUD") as CanvasLayer
	set_process_input(true)
	_build_status_hud()
	_build_interaction_sheet()
	_build_persistent_dock()
	_journal = SkeletonQingheJournal.new()
	if _context_targets_town(_context):
		_journal.setup(_journal_context())
	_journal.closed.connect(_close_journal)
	_journal.equip_requested.connect(_forward_equip_requested)
	_journal.unequip_requested.connect(_forward_unequip_requested)
	_journal.consume_requested.connect(_forward_consume_requested)
	_journal.market_requested.connect(_forward_market_requested)
	_journal.rich_market_requested.connect(_forward_rich_market_requested)
	_journal.build_workspace_requested.connect(_on_journal_build_workspace_requested)
	_journal.a_he_tea_requested.connect(_on_journal_tea)
	_journal.qinghe_inn_rest_requested.connect(_on_journal_inn_rest)
	_journal.town_exit_requested.connect(_on_journal_town_exit)
	_hud_layer.add_child(_journal)
	_journal.visible = false
	_build_detail_layer()
	_build_sihai_model_view()
	visibility_changed.connect(_sync_sihai_model_view)
	_update_actions()
	_sync_camera()
	queue_redraw()
	_menu.grab_focus()


func _build_sihai_model_view() -> void:
	_sihai_model_layer = CanvasLayer.new()
	_sihai_model_layer.name = "SihaiModelLayer"
	_sihai_model_layer.layer = 3
	add_child(_sihai_model_layer)
	_sihai_model_view = InnModelView.new()
	_sihai_model_view.name = "SihaiInnModelView"
	_sihai_model_layer.add_child(_sihai_model_view)
	_sihai_model_layer.hide()
	_sihai_inspector = Control.new()
	_sihai_inspector.name = "SihaiModelInspector"
	_sihai_inspector.mouse_filter = Control.MOUSE_FILTER_STOP
	_hud_layer.add_child(_sihai_inspector)
	_sihai_inspector.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_sihai_inspect_panel = PanelContainer.new()
	_sihai_inspect_panel.name = "SihaiInspectControls"
	_sihai_inspect_panel.theme_type_variation = &"TownInteractionPanel"
	_tint_panel(_sihai_inspect_panel, Color("24312c"))
	_sihai_inspector.add_child(_sihai_inspect_panel)
	var controls := HBoxContainer.new()
	controls.add_theme_constant_override("separation", 10)
	_sihai_inspect_panel.add_child(controls)
	var hint := Label.new()
	hint.text = "检视 · ← → 转向  ↑ ↓ 远近"
	hint.add_theme_font_override("font", FONT)
	hint.add_theme_font_size_override("font_size", 12)
	hint.mouse_filter = Control.MOUSE_FILTER_IGNORE
	controls.add_child(hint)
	_sihai_inspect_close = Button.new()
	_sihai_inspect_close.name = "SihaiInspectClose"
	_sihai_inspect_close.text = "返回 B"
	_prepare_action_button(_sihai_inspect_close, null)
	_sihai_inspect_close.pressed.connect(_close_sihai_inspector)
	controls.add_child(_sihai_inspect_close)
	_sihai_inspector.hide()
	get_viewport().size_changed.connect(_layout_sihai_inspector)
	_layout_sihai_inspector()


func _layout_sihai_inspector() -> void:
	if _sihai_inspect_panel == null:
		return
	var viewport_size := get_viewport_rect().size
	_sihai_inspect_panel.size = Vector2(350, 38)
	_sihai_inspect_panel.position = Vector2(maxf(8.0, (viewport_size.x - 350.0) * 0.5),
		maxf(8.0, viewport_size.y - 46.0))


func _sihai_source_context_allowed() -> bool:
	return is_inside_tree() and is_visible_in_tree() and not is_queued_for_deletion() \
		and not _civilian_act_active and _projection_allowed() \
		and (_context.get("state", {}) as Dictionary).get("player_tile", "") == QingheTownLayout.TILE_ID


func _sihai_interior() -> bool:
	return _site_id == QingheTownLayout.SIHAI_INN_ID \
		and _floor_id in [QingheTownLayout.FLOOR_1, QingheTownLayout.FLOOR_2]


func _sihai_inspect_context_allowed() -> bool:
	if not _sihai_source_context_allowed():
		return false
	if _sihai_interior():
		return true
	return _floor_id == QingheTownLayout.FLOOR_EXTERIOR and _near_kind == "door_in" \
		and String(_near_building().get("id", "")) == QingheTownLayout.SIHAI_INN_ID


## Read-only scene DTO. Source collision, actions and canonical poses stay here.
func sihai_model_projection() -> Dictionary:
	var inspecting := _sihai_inspector != null and _sihai_inspector.visible
	if not _sihai_source_context_allowed() or not (_sihai_interior() or inspecting):
		return {"schema_version": 1, "enabled": false}
	var floor_id := _floor_id if _sihai_interior() else "exterior"
	var entry := QingheTownLayout.building(QingheTownLayout.SIHAI_INN_ID)
	var local_crop := QingheTownLayout.building_rect(entry).grow(64.0)
	var actors: Array[Dictionary] = [{"id": "player", "position": _player,
		"texture": _player_pose_sheet(), "frame": _walk_frame, "row": _facing_row,
		"name": "陈羽", "focused": false, "activity_fraction": 0.0, "player": true}]
	for npc: Dictionary in _visible_npcs():
		if floor_id == "exterior" and not local_crop.has_point(QingheTownLayout.npc_position(npc)):
			continue
		var npc_id := String(npc["id"])
		var civil: Dictionary = npc.get("civil", {})
		var motion := ResidentMotion.sample(civil, _civil_visual_phase, _site_id, _floor_id,
			int(_civil_facing.get(npc_id, 0)), civil_time_paused(), null, _civilian_visual_tick)
		_civil_facing[npc_id] = int(motion["row"])
		var art := ResidentMotion.art_selection(npc_id, motion, resident_walk_paths())
		var texture: Texture2D
		var frame := 0
		if art["uses_walk_art"]:
			texture = _resident_walk_texture(String(art["path"]))
			frame = int(motion["frame"])
		elif npc["art_kind"] == "ambient":
			texture = AMBIENT_SHEETS[posmod(int(npc["art_column"]), AMBIENT_SHEETS.size())]
		else:
			texture = ACTOR_SHEETS.get(npc["art_kind"])
		if texture == null:
			continue
		var duration := int(civil.get("activity_duration", 0))
		var progress := clampf(float(civil.get("activity_progress", 0)) / float(duration), 0.0, 1.0) \
			if duration > 0 else 0.0
		actors.append({"id": npc_id, "position": _civil_npc_visual_position(npc),
			"texture": texture, "frame": frame, "row": int(motion["row"]),
			"name": String(SkeletonBattleLog.QINGHE_TOWN_TEXT.get(npc["name_key"], "居民")),
			"focused": _near_kind == "talk" and _near_actor_id == npc_id,
			"activity_fraction": progress, "player": false})
	var projection := {"schema_version": 1, "enabled": true, "site_id": _site_id,
		"floor_id": floor_id, "player_position": _player, "actors": actors}
	if _near_kind == "door_in":
		projection["focus_position"] = QingheTownLayout.exterior_door_zone(entry).get_center()
	elif _near_kind == "door_out":
		projection["focus_position"] = QingheTownLayout.interior_exit_zone(entry).get_center()
	elif _near_kind in ["stairs_up", "stairs_down"]:
		projection["focus_position"] = QingheTownLayout.stair_zone(entry).get_center()
	return projection


func inn_model_snapshot() -> Dictionary:
	var snapshot := _sihai_model_view.inspection_snapshot() if _sihai_model_view != null \
		else {"schema_version": 1, "enabled": false, "model_loaded": false}
	snapshot["inspector_visible"] = _sihai_inspector != null and _sihai_inspector.visible
	snapshot["source_eligible"] = _sihai_inspect_context_allowed()
	return snapshot.duplicate(true)


func _sync_sihai_model_view() -> void:
	if _sihai_model_view == null:
		return
	# Children leave the tree before Town's exit notification settles its gait.
	# That final presentation update must retire the view, not remount its camera.
	if not is_inside_tree() or not is_node_ready() \
			or not _sihai_model_view.is_inside_tree() or not _sihai_model_view.is_node_ready():
		_sihai_model_active = false
		if _sihai_model_layer != null:
			_sihai_model_layer.hide()
		if _sihai_inspector != null:
			_sihai_inspector.hide()
		_sihai_model_view.clear_projection()
		return
	var was_active := _sihai_model_active
	var eligible := _sihai_inspect_context_allowed()
	if _sihai_inspector.visible and not eligible:
		_dismiss_sihai_inspector(false)
	var projection := sihai_model_projection()
	_sihai_model_layer.visible = bool(projection["enabled"])
	_sihai_model_view.present(projection)
	var state := _sihai_model_view.inspection_snapshot()
	_sihai_model_active = bool(state["enabled"]) and bool(state["model_loaded"])
	if not _sihai_model_active:
		_sihai_model_layer.hide()
		if _sihai_inspector.visible:
			_dismiss_sihai_inspector(false)
	var was_visible := _sihai_inspect_button.visible
	_sihai_inspect_button.visible = eligible
	_sihai_inspect_button.disabled = not eligible or _civil_time_held \
		or _top_modal() != null or not ResourceLoader.exists(InnModelView.MODEL_PATH)
	if was_visible != _sihai_inspect_button.visible:
		_sync_dock_focus_graph()
		if not eligible and _sihai_inspect_button.has_focus() and _top_modal() == null:
			_menu.grab_focus()
	_sync_sihai_context_visibility()
	if was_active != _sihai_model_active:
		_layout_interaction_sheet()
	queue_redraw()


func _sync_sihai_context_visibility() -> void:
	if _interaction_sheet == null:
		return
	var inspecting := _sihai_inspector != null and _sihai_inspector.visible
	var allowed := is_inside_tree() and is_visible_in_tree() and not _civilian_act_active \
		and _projection_allowed() and not inspecting
	_interaction_sheet.visible = allowed and not _near_kind.is_empty()
	if _hint != null:
		_hint.visible = allowed and _near_kind.is_empty()
	if _status_actions != null:
		_status_actions.visible = allowed


func _open_sihai_inspector() -> void:
	if not _sihai_inspect_context_allowed() or not _live_action_allowed() or not _window_focused \
			or _top_modal() != null or not ResourceLoader.exists(InnModelView.MODEL_PATH):
		return
	_sihai_inspect_focus_return = get_viewport().gui_get_focus_owner()
	_clear_run_input()
	_settle_movement_presentation()
	_sihai_inspector.show()
	_sync_sihai_model_view()
	if not _sihai_model_active:
		_dismiss_sihai_inspector(true)
		return
	_sihai_model_view.set_inspecting(true)
	_sync_modal_controls()
	_sync_sihai_context_visibility()
	_sihai_inspect_close.grab_focus()


func _dismiss_sihai_inspector(restore_focus: bool) -> void:
	if _sihai_inspector == null or not _sihai_inspector.visible:
		return
	_sihai_inspector.hide()
	_sihai_model_view.set_inspecting(false)
	_clear_run_input()
	_settle_movement_presentation()
	_movement_rearm = not _raw_movement_axis().is_zero_approx()
	_sync_modal_controls()
	_sync_sihai_context_visibility()
	if restore_focus and is_instance_valid(_sihai_inspect_focus_return) \
			and _sihai_inspect_focus_return.is_visible_in_tree() \
			and _sihai_inspect_focus_return.focus_mode != Control.FOCUS_NONE:
		_sihai_inspect_focus_return.grab_focus()
	_sihai_inspect_focus_return = null


func _close_sihai_inspector() -> void:
	_dismiss_sihai_inspector(true)
	# Refresh from the current source locality, including service availability
	# which may have changed while the modal held ordinary controls.
	_update_actions()


func _handle_sihai_inspect_toggle(event: InputEvent) -> bool:
	var pressed := event.is_pressed() and not event.is_echo()
	var keyboard := event is InputEventKey and (event as InputEventKey).keycode == KEY_Q
	var joypad := event is InputEventJoypadButton \
		and (event as InputEventJoypadButton).button_index == JOY_BUTTON_RIGHT_STICK
	if not pressed or not (keyboard or joypad) or not _sihai_inspect_context_allowed() \
			or _top_modal() != null:
		return false
	_open_sihai_inspector()
	if joypad and _sihai_inspector.visible:
		_sihai_inspect_held[Vector2i((event as InputEventJoypadButton).device,
			(event as InputEventJoypadButton).button_index)] = true
	get_viewport().set_input_as_handled()
	return true


func _handle_sihai_inspector_input(event: InputEvent) -> bool:
	var inspecting := _sihai_inspector != null and _sihai_inspector.visible
	if event is InputEventJoypadButton:
		var joy := event as InputEventJoypadButton
		var held_key := Vector2i(joy.device, joy.button_index)
		if _sihai_inspect_held.has(held_key):
			if not joy.pressed:
				_sihai_inspect_held.erase(held_key)
			get_viewport().set_input_as_handled()
			return true
		if not inspecting:
			return false
		get_viewport().set_input_as_handled()
		if not joy.pressed or joy.is_echo() or not _window_focused:
			return true
		_sihai_inspect_held[held_key] = true
		match joy.button_index:
			JOY_BUTTON_A, JOY_BUTTON_B, JOY_BUTTON_RIGHT_STICK:
				_close_sihai_inspector()
			JOY_BUTTON_DPAD_LEFT:
				_sihai_model_view.adjust_inspection(-PI / 12.0, 0.0)
			JOY_BUTTON_DPAD_RIGHT:
				_sihai_model_view.adjust_inspection(PI / 12.0, 0.0)
			JOY_BUTTON_DPAD_UP:
				_sihai_model_view.adjust_inspection(0.0, 0.1)
			JOY_BUTTON_DPAD_DOWN:
				_sihai_model_view.adjust_inspection(0.0, -0.1)
		return true
	if not inspecting:
		return false
	if event.is_action_pressed(&"ui_cancel") and not event.is_echo():
		_close_sihai_inspector()
		get_viewport().set_input_as_handled()
		return true
	if event is InputEventKey:
		get_viewport().set_input_as_handled()
		var key := event as InputEventKey
		if not key.pressed or key.echo or not _window_focused:
			return true
		if key.keycode in [KEY_Q, KEY_ESCAPE]:
			_close_sihai_inspector()
		else:
			var axis := _movement_axis_for_key(key)
			_sihai_model_view.adjust_inspection(axis.x * PI / 12.0, -axis.y * 0.1)
		return true
	if event is InputEventJoypadMotion:
		get_viewport().set_input_as_handled()
		return true
	if event is InputEventMouseButton:
		var mouse := event as InputEventMouseButton
		if mouse.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN] and mouse.pressed:
			_sihai_model_view.adjust_inspection(0.0, 0.1 if mouse.button_index == MOUSE_BUTTON_WHEEL_UP else -0.1)
			get_viewport().set_input_as_handled()
			return true
	return false


func _build_status_hud() -> void:
	var strip := PanelContainer.new()
	strip.name = "StatusStrip"
	strip.theme_type_variation = &"TownStatusPanel"
	strip.position = Vector2(8, 8)
	strip.size = Vector2(200, 44)
	_tint_panel(strip, Color("1d2b27"))
	strip.mouse_filter = Control.MOUSE_FILTER_STOP
	strip.set_meta("persistent_chrome_surface", true)
	_location = Label.new()
	_location.theme_type_variation = &"TownGoldLabel"
	_location.add_theme_color_override("font_color", Ui.TEXT)
	_location.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	strip.add_child(_location)
	_hud_layer.add_child(strip)
	var vitals := PanelContainer.new()
	vitals.name = "Vitals"
	vitals.theme_type_variation = &"TownStatusPanel"
	vitals.position = Vector2(400, 8)
	vitals.size = Vector2(232, 56)
	vitals.set_meta("persistent_chrome_surface", true)
	_tint_panel(vitals, Color("1d2b27"))
	# The admitted body font measures18px per12px line; retain both facts
	# and both meters in a56px panel rather than clipping or shrinking text.
	var vitals_style := vitals.get_theme_stylebox("panel").duplicate() as StyleBoxFlat
	vitals_style.content_margin_bottom = 1.0
	vitals.add_theme_stylebox_override("panel", vitals_style)
	var status_stack := VBoxContainer.new()
	status_stack.add_theme_constant_override("separation", 0)
	vitals.add_child(status_stack)
	_hp_bar = ProgressBar.new()
	_hp_bar.theme_type_variation = &"TownHpBar"
	_hp_bar.custom_minimum_size = Vector2(0, METER_HEIGHT)
	_hp_bar.show_percentage = false
	# Second meter for the other standing budget the prose already names. Both stay
	# inside the measured panel; font height is not the old pixel-font size.
	_satiety_bar = ProgressBar.new()
	_satiety_bar.theme_type_variation = &"TownHpBar"
	_satiety_bar.custom_minimum_size = Vector2(0, METER_HEIGHT)
	_satiety_bar.show_percentage = false
	_satiety_bar.max_value = 100
	_hp_value = Label.new()
	_hp_value.visible = false
	status_stack.add_child(_hp_value)
	_hud = Label.new()
	_hud.theme_type_variation = &"TownMutedLabel"
	_hud.add_theme_font_size_override("font_size", Ui.BODY_SIZE)
	_hud.add_theme_color_override("font_color", Ui.TEXT)
	status_stack.add_child(_hud)
	status_stack.add_child(_hp_bar)
	status_stack.add_child(_satiety_bar)
	_hud_layer.add_child(vitals)
	_status_actions = HBoxContainer.new()
	_status_actions.name = "PersistentDock"
	_status_actions.position = Vector2(496, 320)
	_status_actions.size = Vector2(136, 32)
	_status_actions.add_theme_constant_override("separation", 8)
	_status_actions.set_meta("persistent_chrome_surface", true)
	_hud_layer.add_child(_status_actions)
	_status_actions.minimum_size_changed.connect(_layout_persistent_dock)

	_hint = Label.new()
	_hint.name = "ContextHint"
	_hint.theme_type_variation = &"TownMutedLabel"
	_hint.position = Vector2(8, 332)
	_hint.size = Vector2(352, 20)
	_hint.autowrap_mode = TextServer.AUTOWRAP_OFF
	_hint.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_hint.clip_text = true
	_hint.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_hint.set_meta("persistent_chrome_surface", true)
	# Same lacquer/gold language as the framed corner panels, but drawn with a flat box:
	# a StyleBoxTexture's frame margins would push this label past its pinned 352x20.
	var hint_backing := StyleBoxFlat.new()
	hint_backing.bg_color = Ui.INK
	hint_backing.border_color = Ui.LINE
	hint_backing.set_border_width_all(1)
	hint_backing.content_margin_left = 4.0
	hint_backing.content_margin_right = 4.0
	_hint.add_theme_stylebox_override("normal", hint_backing)
	_hint.add_theme_color_override("font_color", Ui.MUTED)
	_hud_layer.add_child(_hint)


func _build_interaction_sheet() -> void:
	_interaction_sheet = PanelContainer.new()
	_interaction_sheet.name = "InteractionSheet"
	_interaction_sheet.theme_type_variation = &"TownInteractionPanel"
	_interaction_sheet.position = Vector2(8, 164)
	_interaction_sheet.size = Vector2(256, 160)
	_tint_panel(_interaction_sheet, Color("1d2b27"))
	_interaction_sheet.mouse_filter = Control.MOUSE_FILTER_STOP
	_interaction_sheet.visible = false
	_interaction_box = VBoxContainer.new()
	_interaction_box.add_theme_constant_override("separation", 4)
	_interaction_sheet.add_child(_interaction_box)
	var header := HBoxContainer.new()
	header.add_theme_constant_override("separation", 4)
	_interaction_box.add_child(header)
	header.add_child(_make_icon(ICON_INTERACT))
	_proximity_label = Label.new()
	_proximity_label.theme_type_variation = &"TownGoldLabel"
	_proximity_label.visible = false
	header.add_child(_proximity_label)
	_actor_label = Label.new()
	_actor_label.theme_type_variation = &"TownGoldLabel"
	_actor_label.clip_text = true
	_actor_label.custom_minimum_size.x = 72
	_actor_label.add_theme_color_override("font_color", Ui.TEXT)
	header.add_child(_actor_label)
	_role_label = Label.new()
	_role_label.theme_type_variation = &"TownMutedLabel"
	_role_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_role_label.clip_text = true
	_role_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_role_label.max_lines_visible = 1
	header.add_child(_role_label)
	_resident_health = VBoxContainer.new()
	_resident_health.name = "ResidentHealth"
	_resident_health.add_theme_constant_override("separation", 2)
	_resident_health.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_resident_health.hide()
	_interaction_box.add_child(_resident_health)
	_resident_health_label = Label.new()
	_resident_health_label.name = "ResidentHealthSummary"
	_resident_health_label.add_theme_font_override("font", FONT)
	_resident_health_label.add_theme_font_size_override("font_size", Ui.CAPTION_SIZE)
	_resident_health_label.add_theme_color_override("font_color", Ui.TEXT)
	_resident_health_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_resident_health.add_child(_resident_health_label)
	_resident_health_bar = ProgressBar.new()
	_resident_health_bar.name = "ResidentHealthMeter"
	_resident_health_bar.custom_minimum_size = Vector2(0, 3)
	_resident_health_bar.show_percentage = false
	_resident_health_bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var health_background := StyleBoxFlat.new()
	health_background.bg_color = Ui.INK
	var health_fill := StyleBoxFlat.new()
	health_fill.bg_color = METER_HEALTHY
	_resident_health_bar.add_theme_stylebox_override("background", health_background)
	_resident_health_bar.add_theme_stylebox_override("fill", health_fill)
	_resident_health.add_child(_resident_health_bar)
	_dialogue = Label.new()
	_dialogue.autowrap_mode = TextServer.AUTOWRAP_OFF
	_dialogue.custom_minimum_size = Vector2(0, 16)
	_dialogue.max_lines_visible = 1
	_dialogue.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_dialogue.clip_text = true
	_dialogue.focus_mode = Control.FOCUS_ALL
	_dialogue.mouse_filter = Control.MOUSE_FILTER_STOP
	_dialogue.gui_input.connect(_on_summary_input)
	_dialogue.draw.connect(_draw_summary_focus)
	_dialogue.focus_entered.connect(_dialogue.queue_redraw)
	_dialogue.focus_exited.connect(_dialogue.queue_redraw)
	_interaction_box.add_child(_dialogue)

	var local_actions := VBoxContainer.new()
	_local_actions = local_actions
	local_actions.add_theme_constant_override("separation", 4)
	_interaction_box.add_child(local_actions)
	_lu_depart = Button.new()
	_lu_depart.name = "LuQingDeparture"
	_lu_depart.text = "同行巡查"
	_prepare_action_button(_lu_depart, ICON_INTERACT)
	_lu_depart.pressed.connect(_activate_context_action.bind(_lu_depart, _on_lu_qing_departure))
	_lu_depart.hide()
	local_actions.add_child(_lu_depart)
	_lu_rest = Button.new()
	_lu_rest.name = "LuQingRest"
	_prepare_action_button(_lu_rest, ICON_HEALTH)
	_lu_rest.pressed.connect(_activate_context_action.bind(_lu_rest, _on_lu_qing_rest))
	_lu_rest.hide()
	local_actions.add_child(_lu_rest)
	_lu_service_hint = Label.new()
	_lu_service_hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_lu_service_hint.add_theme_font_size_override("font_size", Ui.CAPTION_SIZE)
	_lu_service_hint.add_theme_color_override("font_color", Ui.MUTED)
	_lu_service_hint.hide()
	local_actions.add_child(_lu_service_hint)
	_scavenge = Button.new()
	_scavenge.text = "搜寻  E / A"
	_prepare_action_button(_scavenge, ICON_INTERACT)
	_scavenge.pressed.connect(_activate_context_action.bind(_scavenge, _on_scavenge))
	local_actions.add_child(_scavenge)
	_rival = Button.new()
	_rival.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["rival_button"]
	_prepare_action_button(_rival, ICON_WARNING)
	_rival.pressed.connect(_activate_context_action.bind(_rival, _on_rival))
	_rival.visible = false
	local_actions.add_child(_rival)
	_disturb = Button.new()
	_disturb.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["disturb_button"]
	_prepare_action_button(_disturb, ICON_WARNING)
	_disturb.pressed.connect(_activate_context_action.bind(_disturb, _on_disturb))
	_disturb.visible = false
	local_actions.add_child(_disturb)
	_violent = Button.new()
	_violent.name = "ResidentViolent"
	_violent.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["resident_violent_button"]
	_prepare_action_button(_violent, ICON_WARNING)
	_violent.pressed.connect(_on_violent)
	_violent.visible = false
	local_actions.add_child(_violent)
	_site_action = Button.new()
	_site_action.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["enter_button"]
	_prepare_action_button(_site_action, ICON_INTERACT)
	_site_action.pressed.connect(_activate_context_action.bind(_site_action, _on_site_action))
	_site_action.visible = false
	local_actions.add_child(_site_action)
	_talk = Button.new()
	_talk.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["talk_button"]
	_prepare_action_button(_talk, ICON_INTERACT)
	_talk.pressed.connect(_on_talk)
	_talk.visible = false
	local_actions.add_child(_talk)
	_tea = Button.new()
	_tea.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["a_he_tea_button"]
	_prepare_action_button(_tea, ICON_SATIETY)
	_tea.pressed.connect(_activate_context_action.bind(_tea, _on_a_he_tea))
	_tea.visible = false
	local_actions.add_child(_tea)
	_wardrobe = Button.new()
	_wardrobe.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["wardrobe_button"]
	_prepare_action_button(_wardrobe, ICON_INTERACT)
	_wardrobe.pressed.connect(_on_wardrobe)
	_wardrobe.visible = false
	local_actions.add_child(_wardrobe)
	_housing_rest = Button.new()
	_housing_rest.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["qinghe_inn_rest_button"]
	_prepare_action_button(_housing_rest, ICON_HEALTH)
	_housing_rest.pressed.connect(_activate_context_action.bind(_housing_rest, _on_qinghe_inn_rest))
	_housing_rest.visible = false
	local_actions.add_child(_housing_rest)
	_civil_sleep = Button.new()
	_civil_sleep.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["civil_sleep_button"]
	_prepare_action_button(_civil_sleep, ICON_HEALTH)
	_civil_sleep.pressed.connect(_activate_context_action.bind(_civil_sleep, _on_civil_sleep))
	_civil_sleep.visible = false
	local_actions.add_child(_civil_sleep)
	_recovery_panel = PanelContainer.new()
	_recovery_panel.mouse_filter = Control.MOUSE_FILTER_STOP
	var recovery_box := VBoxContainer.new()
	recovery_box.add_theme_constant_override("separation", 4)
	_recovery_panel.add_child(recovery_box)
	_recovery_title = Label.new()
	_recovery_title.theme_type_variation = &"TownGoldLabel"
	recovery_box.add_child(_recovery_title)
	_recovery_actions = VBoxContainer.new()
	_recovery_actions.add_theme_constant_override("separation", 4)
	recovery_box.add_child(_recovery_actions)
	_interaction_box.add_child(_recovery_panel)
	_hud_layer.add_child(_interaction_sheet)
	_interaction_sheet.minimum_size_changed.connect(_queue_sihai_card_fit)


func _build_persistent_dock() -> void:
	if _status_actions == null:
		return
	_menu = Button.new()
	_menu.name = "MenuButton"
	_menu.text = ""
	_menu.tooltip_text = SkeletonBattleLog.QINGHE_TOWN_TEXT["menu_button"]
	_prepare_action_button(_menu, ICON_SAVE)
	_prepare_toolbar_button(_menu)
	_menu.pressed.connect(_on_menu)
	_status_actions.add_child(_menu)
	_journal_button = Button.new()
	_journal_button.name = "JournalButton"
	_journal_button.text = ""
	_journal_button.tooltip_text = SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_button"]
	_prepare_action_button(_journal_button, ICON_LOG)
	_prepare_toolbar_button(_journal_button)
	_journal_button.pressed.connect(_open_journal_from_button)
	_status_actions.add_child(_journal_button)
	_atlas_button = Button.new()
	_atlas_button.name = "AtlasButton"
	_atlas_button.text = "舆图"
	_atlas_button.tooltip_text = "舆图 · M / View"
	_prepare_action_button(_atlas_button, null)
	_prepare_toolbar_button(_atlas_button)
	_atlas_button.pressed.connect(_on_atlas)
	_status_actions.add_child(_atlas_button)
	_sihai_inspect_button = Button.new()
	_sihai_inspect_button.name = "SihaiInspectButton"
	_sihai_inspect_button.text = "检视"
	_sihai_inspect_button.tooltip_text = "建筑检视 · Q / R3"
	_prepare_action_button(_sihai_inspect_button, null)
	_prepare_toolbar_button(_sihai_inspect_button)
	_sihai_inspect_button.pressed.connect(_open_sihai_inspector)
	_sihai_inspect_button.hide()
	_status_actions.add_child(_sihai_inspect_button)
	_sync_dock_focus_graph()


func _sync_dock_focus_graph() -> void:
	if _menu == null or _journal_button == null or _atlas_button == null:
		return
	var dock: Array[Button] = [_menu, _journal_button, _atlas_button]
	if _sihai_inspect_button != null and _sihai_inspect_button.visible:
		dock.append(_sihai_inspect_button)
	_layout_persistent_dock()
	var local: Array[Button] = []
	for property_name in CONTEXT_ACTIONS:
		var button := get(property_name) as Button
		if button != null and button.visible and not button.disabled:
			local.append(button)
	for index in dock.size():
		var button := dock[index]
		button.focus_neighbor_left = button.get_path_to(dock[posmod(index - 1, dock.size())])
		button.focus_neighbor_right = button.get_path_to(dock[(index + 1) % dock.size()])
		var target := local[0] if not local.is_empty() else button
		button.focus_neighbor_top = button.get_path_to(target)
		button.focus_neighbor_bottom = button.get_path_to(target)
	for index in local.size():
		var button := local[index]
		var previous := local[index - 1] if index > 0 else _atlas_button
		var next := local[index + 1] if index + 1 < local.size() else _menu
		button.focus_neighbor_top = button.get_path_to(previous)
		button.focus_neighbor_bottom = button.get_path_to(next)


func _layout_persistent_dock() -> void:
	if _status_actions == null:
		return
	var width := 0.0
	var height := 0.0
	var count := 0
	for child in _status_actions.get_children():
		if child is Button and (child as Button).visible:
			var minimum := (child as Button).get_combined_minimum_size()
			width += minimum.x
			height = maxf(height, minimum.y)
			count += 1
	if count == 0:
		return
	width += float(_status_actions.get_theme_constant("separation") * (count - 1))
	_status_actions.size = Vector2(width, height)
	# Use the actual size while a deferred container minimum is still settling.
	# The minimum_size_changed signal also restores the three-button geometry.
	_status_actions.position = VIEWPORT_SIZE - _status_actions.size - Vector2(8, 8)


func _prepare_toolbar_button(button: Button) -> void:
	button.custom_minimum_size = Vector2(40, 32)
	button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	button.theme_type_variation = &"TownSecondaryButton"


func _prepare_action_button(button: Button, icon: Texture2D) -> void:
	button.theme_type_variation = &"TownActionButton"
	button.custom_minimum_size = Vector2(72, 32)
	button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	button.focus_mode = Control.FOCUS_ALL
	button.clip_text = true
	button.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	button.add_theme_font_size_override("font_size", 12)
	button.icon = icon
	button.expand_icon = false


func _make_icon(texture: Texture2D) -> TextureRect:
	var icon := TextureRect.new()
	icon.texture = texture
	icon.custom_minimum_size = Vector2(16, 16)
	icon.stretch_mode = TextureRect.STRETCH_KEEP
	icon.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	icon.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return icon


## The meters carry the same facts as the prose line above them; colour only states how
## urgent that fact is, so a glance at the strip is enough while walking.
static func _meter_tint(fraction: float) -> Color:
	if fraction <= 0.25:
		return METER_CRITICAL
	return METER_LOW if fraction <= 0.5 else METER_HEALTHY


static func _paint_meter(bar: ProgressBar, tint: Color) -> void:
	var fill := bar.get_theme_stylebox("fill").duplicate() as StyleBoxFlat
	fill.bg_color = tint
	bar.add_theme_stylebox_override("fill", fill)


func _tint_panel(panel: PanelContainer, _tint: Color) -> void:
	panel.add_theme_stylebox_override("panel", Ui.panel())

func _build_detail_layer() -> void:
	_detail = Control.new()
	_detail.name = "ContextDetail"
	_detail.size = VIEWPORT_SIZE
	_detail.mouse_filter = Control.MOUSE_FILTER_STOP
	var shade := ColorRect.new()
	shade.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	shade.color = Color(0.04, 0.07, 0.05, 0.78)
	shade.mouse_filter = Control.MOUSE_FILTER_STOP
	_detail.add_child(shade)
	_detail_panel = PanelContainer.new()
	_detail_panel.position = Vector2(64, 40)
	_detail_panel.size = Vector2(512, 280)
	_detail_panel.theme_type_variation = &"TownInteractionPanel"
	_tint_panel(_detail_panel, Color("1d2b27"))
	_detail.add_child(_detail_panel)
	var stack := VBoxContainer.new()
	stack.add_theme_constant_override("separation", 8)
	_detail_panel.add_child(stack)
	var scroll := ScrollContainer.new()
	scroll.name = "DetailScroll"
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	stack.add_child(scroll)
	_detail_text = Label.new()
	_detail_text.add_theme_font_override("font", FONT)
	_detail_text.add_theme_font_size_override("font_size", 12)
	_detail_text.add_theme_color_override("font_color", Ui.TEXT)
	_detail_text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_detail_text.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(_detail_text)
	_detail_footer = HBoxContainer.new()
	_detail_footer.add_theme_constant_override("separation", 8)
	stack.add_child(_detail_footer)
	_detail_close = Button.new()
	_detail_close.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_close"]
	_prepare_action_button(_detail_close, ICON_LOG)
	_detail_close.pressed.connect(_close_detail)
	_detail_footer.add_child(_detail_close)
	_hud_layer.add_child(_detail)
	_detail.visible = false


func _top_modal() -> Control:
	if _build_workspace_open and is_instance_valid(_build_workspace_modal):
		return _build_workspace_modal
	if _sihai_inspector != null and _sihai_inspector.visible:
		return _sihai_inspector
	if _detail != null and _detail.visible:
		return _detail
	if _journal != null and _journal.visible:
		return _journal
	return null


func _action_layer_allowed(button: Button) -> bool:
	if not _live_action_allowed() or not is_instance_valid(button) or button.is_queued_for_deletion():
		return false
	var top := _top_modal()
	return top == null or (button != null and top.is_ancestor_of(button))


## The original button moves to the fixed footer; confirmation is not a cloned signal route.
## Full facts precede any costly/long action. This layer has no gameplay authority.
func _activate_context_action(button: Button, callback: Callable) -> void:
	if button == null or button.disabled or not button.is_visible_in_tree() \
			or not _action_layer_allowed(button):
		return
	if _detail_action == button and _detail.visible:
		_dismiss_detail(false, false)
		callback.call()
		return
	var facts := _context_detail_facts(button)
	var long_action := button.get_theme_font("font").get_string_size(button.text, HORIZONTAL_ALIGNMENT_LEFT, -1, button.get_theme_font_size("font_size")).x > 200.0
	var long_notice := _near_kind == "town_exit" \
		and _dialogue.get_theme_font("font").get_string_size(_dialogue.text, HORIZONTAL_ALIGNMENT_LEFT, -1, _dialogue.get_theme_font_size("font_size")).x > 240.0
	var long_name := _actor_label.get_theme_font("font").get_string_size(_actor_label.text, HORIZONTAL_ALIGNMENT_LEFT, -1, _actor_label.get_theme_font_size("font_size")).x > 72.0
	var free_transition := button == _site_action \
		and _near_kind in ["door_in", "door_out", "stairs_up", "stairs_down"]
	if not free_transition and (long_action or long_notice or long_name or button == _housing_rest):
		_open_detail(button, facts)
		return
	callback.call()


func _context_detail_facts(button: Button = null) -> String:
	if button == _lu_depart and _lu_depart != null:
		return "同行巡查\n南乡→南泽→山台→乱葬岗 · 带足干粮\n确认出行后同行；取消不离镇。伤势与消耗保留。"
	if button == _lu_rest and _lu_rest != null:
		return "陆青休整\n费用%d钱 · %d分钟\n至多恢复%d血；保留实际伤势。" % [int(_lu_companion_context.get("rest_coin_cost", 0)), int(_lu_companion_context.get("rest_minutes", 0)), int(_lu_companion_context.get("rest_hp_gain", 0))]
	var lines: Array[String] = [_actor_label.text, _role_label.text, _notice]
	if not _dialogue.text.is_empty() and _dialogue.text != _notice:
		lines.append(_dialogue.text)
	var health := resident_health_view(_near_actor_id) if _near_kind == "talk" else {}
	if not health.is_empty():
		lines.append(String(health["text"]))
		if not String(health["detail"]).is_empty(): lines.append(String(health["detail"]))
	if button != null:
		lines.append(button.text)
	if button == _civil_sleep:
		lines.append(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["civil_sleep_quote"]))
	if _near_kind == "housing_rest":
		lines.append(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["qinghe_inn_rest_quote"]))
	return "\n".join(lines)


func _on_summary_input(event: InputEvent) -> void:
	if _top_modal() != null or not _interaction_sheet.visible:
		return
	var clicked := event is InputEventMouseButton and (event as InputEventMouseButton).pressed \
		and (event as InputEventMouseButton).button_index == MOUSE_BUTTON_LEFT
	var accepted := event.is_action_pressed(&"ui_accept") and not event.is_echo()
	if clicked or accepted:
		_dialogue.accept_event()
		_open_detail(null, _context_detail_facts())


func _draw_summary_focus() -> void:
	if _dialogue.has_focus():
		_dialogue.draw_style_box(UI_THEME.get_stylebox("focus", "TownActionButton"),
			Rect2(Vector2.ZERO, _dialogue.size))


func _open_detail(button: Button, facts: String) -> void:
	if _detail == null or not _projection_allowed():
		return
	if _sihai_inspector != null and _sihai_inspector.visible:
		return
	if _detail.visible:
		_dismiss_detail(false, false)
	_detail_focus_return = button if button != null else get_viewport().gui_get_focus_owner()
	_detail_near_key = _previous_near_key
	_detail_text.text = facts
	(_detail_text.get_parent() as ScrollContainer).scroll_vertical = 0
	_detail_action = button
	if button != null:
		_detail_action_parent = button.get_parent()
		_detail_action_index = button.get_index()
		button.reparent(_detail_footer)
		_detail_footer.move_child(button, 0)
	_clear_run_input()
	_settle_movement_presentation()
	_detail.visible = true
	_sync_modal_controls()
	if button != null and not button.disabled:
		button.grab_focus()
	else:
		_detail_close.grab_focus()


func _close_detail() -> void:
	_dismiss_detail(true, true)


func _dismiss_detail(cancel_arm: bool, restore_focus: bool) -> void:
	if _detail == null or not _detail.visible:
		return
	_detail.visible = false
	if _detail_action != null and is_instance_valid(_detail_action) \
			and _detail_action_parent != null and is_instance_valid(_detail_action_parent):
		_detail_action.reparent(_detail_action_parent)
		_detail_action_parent.move_child(_detail_action, mini(
			_detail_action_index, _detail_action_parent.get_child_count() - 1))
	_detail_action = null
	_detail_action_parent = null
	_detail_near_key = ""
	if cancel_arm:
		_violent_armed_binding = ""
		_violent.text = _violent_button_copy({}, false)
	_sync_modal_controls()
	if restore_focus and _detail_focus_return != null and is_instance_valid(_detail_focus_return) \
			and _detail_focus_return.is_visible_in_tree() \
			and _detail_focus_return.focus_mode != Control.FOCUS_NONE:
		_detail_focus_return.grab_focus()


func _sync_modal_controls() -> void:
	for control_v in _modal_control_state:
		if is_instance_valid(control_v):
			var control := control_v as Control
			var previous: Array = _modal_control_state[control_v]
			control.focus_mode = int(previous[0])
			control.mouse_filter = int(previous[1])
	_modal_control_state.clear()
	var top := _top_modal()
	if top == null:
		return
	for node in _hud_layer.find_children("*", "Control", true, false):
		var control := node as Control
		if control == top or top.is_ancestor_of(control):
			continue
		_modal_control_state[control] = [control.focus_mode, control.mouse_filter]
		control.focus_mode = Control.FOCUS_NONE
		control.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var owner := get_viewport().gui_get_focus_owner()
	if owner != null and not top.is_ancestor_of(owner):
		owner.release_focus()


func _trap_modal_input(event: InputEvent, modal: Control) -> void:
	# Reading keys (including controller ui_up/ui_down) belong to the top detail,
	# even while its fixed action footer owns focus. They never reach Town movement.
	if modal == _detail and _scroll_detail_input(event):
		return
	if not event is InputEventKey:
		return
	var key := event as InputEventKey
	if key.keycode == KEY_TAB and key.pressed:
		get_viewport().set_input_as_handled()
		if key.echo:
			return
		var choices: Array[Control] = []
		for node in modal.find_children("*", "Button", true, false):
			var button := node as Button
			if button.is_visible_in_tree() and not button.disabled and button.focus_mode != Control.FOCUS_NONE:
				choices.append(button)
		if not choices.is_empty():
			var index := choices.find(get_viewport().gui_get_focus_owner())
			choices[posmod(index + (-1 if key.shift_pressed else 1), choices.size())].grab_focus()
	elif key.keycode == KEY_E or _movement_axis_for_key(key) != Vector2.ZERO or key.echo:
		get_viewport().set_input_as_handled()


func _scroll_detail_input(event: InputEvent) -> bool:
	var direction := 0
	var page := false
	if event.is_action_pressed(&"ui_down"):
		direction = 1
	elif event.is_action_pressed(&"ui_up"):
		direction = -1
	elif event.is_action_pressed(&"ui_page_down"):
		direction = 1
		page = true
	elif event.is_action_pressed(&"ui_page_up"):
		direction = -1
		page = true
	if direction == 0:
		return false
	get_viewport().set_input_as_handled()
	if not event.is_echo():
		var scroll := _detail_text.get_parent() as ScrollContainer
		var step := maxi(12, int(scroll.size.y) - 12) if page else 24
		scroll.scroll_vertical += direction * step
	return true

func _process(delta: float) -> void:
	if civil_time_paused():
		_clear_run_input()
		_settle_movement_presentation()
		_sync_sihai_model_view()
		return
	if _civil_visual_phase < 1.0:
		_civil_visual_phase = minf(1.0, _civil_visual_phase + maxf(delta, 0.0))
		queue_redraw()
	var axis := _held_movement_axis()
	if axis.length() > 0.0:
		var running := _run_requested()
		var speed := PLAYER_SPEED * (RUN_SPEED_MULTIPLIER if running else 1.0)
		_move_with_presentation(axis.normalized() * speed * delta, delta, false, running)
	else:
		_settle_movement_presentation()
	_sync_sihai_model_view()


func civil_time_paused() -> bool:
	return _civil_time_held or not _window_focused or not _projection_allowed() \
		or _top_modal() != null or not is_visible_in_tree() or is_queued_for_deletion()


func set_civil_time_hold(held: bool) -> void:
	if held == _civil_time_held:
		return
	_civil_time_held = held
	if held:
		_dismiss_sihai_inspector(false)
		_fallback_joy_held.clear()
		_clear_run_input()
		_settle_movement_presentation()
	else:
		_movement_rearm = not _raw_movement_axis().is_zero_approx()
		if _journal != null and _journal.visible:
			_journal.setup(_journal_context())


## Clock and committed-context refresh preserve local pose and the open UI.
## Journal.setup safely defers visible reconstruction out of a pressed callback.
func refresh_civil_context(context: Dictionary) -> void:
	_context = context.duplicate(true)
	var lu_facts: Variant = context.get("lu_qing_companion", {})
	_lu_companion_context = lu_facts.duplicate(true) if lu_facts is Dictionary else {}
	_lu_service_pending = false
	_civil_visual_phase = 0.0
	_update_actions()
	if _journal != null and _journal.visible:
		_journal.setup(_journal_context())
	queue_redraw()


func _notification(what: int) -> void:
	if what == NOTIFICATION_APPLICATION_FOCUS_OUT or what == NOTIFICATION_EXIT_TREE:
		_window_focused = false
		_sihai_inspect_held.clear()
		_clear_run_input()
		_fallback_joy_held.clear()
		_settle_movement_presentation()
		if what == NOTIFICATION_EXIT_TREE:
			_sync_sihai_model_view()
	elif what == NOTIFICATION_APPLICATION_FOCUS_IN:
		_window_focused = true


func _clear_run_input() -> void:
	_run_keyboard_held = false
	_run_trigger_devices.clear()


func _run_requested() -> bool:
	return not _civil_time_held and _window_focused and _projection_allowed() and _top_modal() == null \
		and (_run_keyboard_held or not _run_trigger_devices.is_empty())


func motion_snapshot() -> Dictionary:
	var result := _player_motion.snapshot()
	# Town's declared local facing also covers explicit door/stair landings, which
	# are not walking strides. Keep that parent-owned row in the projected sprite.
	result["facing_row"] = _facing_row
	result["frame"] = _walk_frame
	result["frame_kind"] = "idle" if _walk_frame == 0 and not _player_motion.uses_run_art() \
		else ("run_%d" if _player_motion.uses_run_art() else "walk_%d") % _walk_frame
	result["run_requested"] = _run_requested()
	return result


func _input(event: InputEvent) -> void:
	if _civil_time_held:
		return
	# Releases precede all pressed-only and modal gates, so run cannot latch.
	if event is InputEventKey and (event as InputEventKey).keycode == KEY_SHIFT:
		_run_keyboard_held = event.is_pressed() and _window_focused \
			and _projection_allowed() and _top_modal() == null
		get_viewport().set_input_as_handled()
		return
	if event is InputEventJoypadMotion and (event as InputEventJoypadMotion).axis == JOY_AXIS_TRIGGER_RIGHT:
		var trigger := event as InputEventJoypadMotion
		if trigger.axis_value >= 0.55 and _window_focused and _projection_allowed() and _top_modal() == null:
			_run_trigger_devices[trigger.device] = true
		else:
			_run_trigger_devices.erase(trigger.device)
		get_viewport().set_input_as_handled()
		return
	if _handle_sihai_inspector_input(event):
		return
	if _handle_sihai_inspect_toggle(event):
		return
	if _handle_unmapped_joypad_button(event):
		return
	if not _projection_allowed():
		_clear_run_input()
		_settle_movement_presentation()
		if _journal != null and _journal.visible:
			_hide_journal_controls()
		return
	if _detail != null and _detail.visible:
		if event.is_action_pressed(&"ui_cancel") or (event is InputEventKey \
				and (event as InputEventKey).pressed and not (event as InputEventKey).echo \
				and (event as InputEventKey).keycode == KEY_E):
			get_viewport().set_input_as_handled()
			_close_detail()
			return
		_trap_modal_input(event, _detail)
		return
	if _journal != null and _journal.visible and event.is_action_pressed(&"ui_cancel"):
		get_viewport().set_input_as_handled()
		_close_journal()
		return
	if event is InputEventJoypadButton and event.is_pressed() and not event.is_echo() \
			and (event as InputEventJoypadButton).button_index == JOY_BUTTON_BACK \
			and _top_modal() == null:
		get_viewport().set_input_as_handled()
		_on_atlas()
		return
	if not event is InputEventKey:
		return
	var key_event := event as InputEventKey
	if _journal != null and _journal.visible:
		_trap_modal_input(event, _journal)
		return
	if key_event.pressed and not key_event.echo and key_event.keycode == KEY_M:
		get_viewport().set_input_as_handled()
		_on_atlas()
		return
	if key_event.pressed and not key_event.echo and key_event.keycode in [KEY_TAB, KEY_ESCAPE]:
		get_viewport().set_input_as_handled()
		if _journal != null and _journal.visible:
			_close_journal()
		elif key_event.keycode == KEY_TAB:
			_open_journal()
		return
	var movement_axis := _movement_axis_for_key(key_event)
	if movement_axis != Vector2.ZERO:
		get_viewport().set_input_as_handled()
		if key_event.pressed and not key_event.echo:
			_move_with_presentation(movement_axis * KEY_NUDGE_DISTANCE, 0.0, true)
		else:
			_settle_movement_presentation()
		return
	if key_event.pressed and not key_event.echo and key_event.keycode == KEY_E:
		# A second idle Town may coexist during cold-load verification. Only an
		# eligible local action consumes E; an unrelated screen must not swallow it.
		var action := _nearby_interact_action()
		if action != null and action.is_visible_in_tree() and not action.disabled:
			get_viewport().set_input_as_handled()
			action.pressed.emit()


## Godot's default ui_accept/ui_cancel do not promise physical A/B bindings.
## Keep the fallback local, and let an existing mapped event reach GUI once.
func _handle_unmapped_joypad_button(event: InputEvent) -> bool:
	if not event is InputEventJoypadButton:
		return false
	var button_event := event as InputEventJoypadButton
	if button_event.button_index not in [JOY_BUTTON_A, JOY_BUTTON_B]:
		return false
	var held_key := Vector2i(button_event.device, int(button_event.button_index))
	if not button_event.pressed:
		_fallback_joy_held.erase(held_key)
		return false
	if event.is_action(&"ui_accept") or event.is_action(&"ui_cancel"):
		return false
	var owner := get_viewport().gui_get_focus_owner()
	if not _window_focused or not _live_action_allowed() or owner == null \
			or not is_ancestor_of(owner) or not owner.is_visible_in_tree():
		return false
	get_viewport().set_input_as_handled()
	if _fallback_joy_held.has(held_key):
		return true
	_fallback_joy_held[held_key] = true
	if button_event.button_index == JOY_BUTTON_B:
		if _detail != null and _detail.visible:
			_close_detail()
		elif _journal != null and _journal.visible:
			_close_journal()
		else:
			_on_menu()
		return true
	var action := owner as Button
	# A disabled focused button never falls through into another nearby action.
	if action == null and _top_modal() == null:
		action = _nearby_interact_action()
	if action != null and action.is_visible_in_tree() and not action.disabled \
			and action.focus_mode != Control.FOCUS_NONE and _action_layer_allowed(action):
		if action.toggle_mode:
			var group := action.get_button_group()
			if not action.button_pressed or group == null or group.allow_unpress:
				action.button_pressed = not action.button_pressed
		action.pressed.emit()
	return true


func _nearby_interact_action() -> Button:
	if _near_kind in ["town_exit", "door_in", "door_out", "stairs_up", "stairs_down"]:
		return _site_action
	if _near_kind == "market":
		return _scavenge
	if _near_kind == "rival":
		return _rival
	if _near_kind == "talk":
		if _lu_depart != null and _lu_depart.visible and not _lu_depart.disabled: return _lu_depart
		return _wardrobe if _wardrobe_context_allowed() else _talk
	if _near_kind == "housing_rest":
		if _lu_rest != null and _lu_rest.visible and not _lu_rest.disabled: return _lu_rest
		return _housing_rest
	return null


func _held_movement_axis() -> Vector2:
	var axis := _raw_movement_axis()
	if _movement_rearm:
		_movement_rearm = not axis.is_zero_approx()
		return Vector2.ZERO
	return axis


func _raw_movement_axis() -> Vector2:
	var action_axis := Input.get_vector("ui_left", "ui_right", "ui_up", "ui_down")
	var wasd_axis := Vector2(
		float(Input.is_physical_key_pressed(KEY_D)) - float(Input.is_physical_key_pressed(KEY_A)),
		float(Input.is_physical_key_pressed(KEY_S)) - float(Input.is_physical_key_pressed(KEY_W)),
	)
	return _combine_movement_axes(action_axis, wasd_axis)

func _combine_movement_axes(action_axis: Vector2, wasd_axis: Vector2) -> Vector2:
	return (action_axis + wasd_axis).limit_length(1.0)

func _movement_axis_for_key(event: InputEventKey) -> Vector2:
	# physical_keycode carries a platform scan-code mask and is intentionally not
	# comparable to KEY_A/KEY_LEFT. Use the resolved logical key for discrete
	# presses; continuous WASD still reads the physical keyboard state above.
	var key := event.keycode
	match key:
		KEY_A, KEY_LEFT:
			return Vector2.LEFT
		KEY_D, KEY_RIGHT:
			return Vector2.RIGHT
		KEY_W, KEY_UP:
			return Vector2.UP
		KEY_S, KEY_DOWN:
			return Vector2.DOWN
		_:
			return Vector2.ZERO

func _update_facing(axis: Vector2) -> void:
	if absf(axis.x) > absf(axis.y):
		_facing_row = 2 if axis.x > 0.0 else 1
	else:
		_facing_row = 0 if axis.y > 0.0 else 3


func _move_with_presentation(offset: Vector2, elapsed := 0.0,
		discrete := false, running := false) -> bool:
	if offset.is_zero_approx() or not is_finite(elapsed):
		_settle_movement_presentation()
		return false
	var start := _player
	var accepted := _try_move(offset)
	if not accepted:
		_settle_movement_presentation()
		return false
	var accepted_displacement := _player - start
	_commit_accepted_movement_presentation(accepted_displacement, elapsed, discrete, running)
	return true


func _commit_accepted_movement_presentation(accepted_vector: Vector2,
		_elapsed: float, _discrete: bool, running := false) -> void:
	if accepted_vector.is_zero_approx() or not accepted_vector.is_finite():
		_settle_movement_presentation()
		return
	_player_motion.accept_displacement(accepted_vector, running)
	var pose := _player_motion.snapshot()
	_facing_row = int(pose["facing_row"])
	_walk_frame = int(_player_motion.frame_region().position.x / ACTOR_CELL)
	_walk_clock = 0.0
	_sync_sihai_model_view()
	queue_redraw()


func _settle_movement_presentation() -> void:
	var changed := _walk_frame != 0 or not is_zero_approx(_walk_clock) \
		or bool(_player_motion.snapshot()["moving"])
	_player_motion.stop()
	_walk_frame = 0
	_walk_clock = 0.0
	if changed:
		_sync_sihai_model_view()
		queue_redraw()


func _player_pose_sheet() -> Texture2D:
	return PLAYER_RUN_SHEET if _player_motion.uses_run_art() else PLAYER_SHEET


func _try_move(offset: Vector2) -> bool:
	if not _projection_allowed():
		return false
	var start := _player
	if not is_finite(start.x) or not is_finite(start.y) \
			or not is_finite(offset.x) or not is_finite(offset.y):
		return false
	var finish := start + offset
	if not _inside_map(start) or not _inside_map(finish) or _hits_wall(start):
		return false
	var swept_cells := _swept_cells(start, finish)
	if swept_cells.is_empty():
		return false
	var previous_probe := start
	var transition_event: Dictionary = {}
	# Phase one is read-only: validate the complete segment in the current
	# projection and remember (but never commit) its one possible door event.
	for index in range(swept_cells.size()):
		var cell: Vector2i = swept_cells[index]
		var candidate_probe := finish if index == swept_cells.size() - 1 \
			else QingheTownLayout.cell_center(cell)
		if not _inside_map(candidate_probe) or _hits_wall(candidate_probe):
			return false
		if index > 0:
			var candidate_event := _movement_transition_event(previous_probe, candidate_probe)
			if not candidate_event.is_empty():
				if not transition_event.is_empty():
					return false
				transition_event = candidate_event
		previous_probe = candidate_probe
	# Phase two performs exactly one mutation after every crossed and terminal
	# cell has passed. Door overshoots therefore reject above without changing
	# player, site, floor, camera, actions, or the public projection.
	_clear_violent_arm()
	if not transition_event.is_empty():
		_commit_movement_transition(transition_event)
		return true
	_player = finish
	_sync_camera()
	_update_actions()
	queue_redraw()
	return true


func _swept_cells(start: Vector2, finish: Vector2) -> Array[Vector2i]:
	# Amanatides-Woo traversal over half-open [x,x+CELL_SIZE) cells. Only exactly
	# equal cross-products are a corner event: approximate equality would erase a
	# real, non-zero interval in an orthogonal cell. An exact tie advances both
	# axes once, while an exact boundary belongs to pixel_cell()'s floor side.
	var traversed: Array[Vector2i] = []
	var current := QingheTownLayout.pixel_cell(start)
	var target := QingheTownLayout.pixel_cell(finish)
	traversed.append(current)
	if current == target:
		return traversed
	# Promote the stored endpoints before subtraction. A Vector2 difference
	# rounds to float32 again and can reverse two distinct boundary events.
	var dx := float(finish.x) - float(start.x)
	var dy := float(finish.y) - float(start.y)
	var step_x := 1 if dx > 0.0 else -1 if dx < 0.0 else 0
	var step_y := 1 if dy > 0.0 else -1 if dy < 0.0 else 0
	var span_x := absf(dx)
	var span_y := absf(dy)
	var maximum_cells := absi(target.x - current.x) + absi(target.y - current.y) + 1
	# A valid straight movement cannot cross more cells than the complete authored
	# grid. Reject pathological finite offsets before allocating or looping over
	# an attacker-sized distance; ordinary out-of-domain moves still reach and
	# fail on their first invalid cell below.
	if maximum_cells > QingheTownLayout.GRID_SIZE.x + QingheTownLayout.GRID_SIZE.y + 2:
		return []
	while current != target and traversed.size() <= maximum_cells:
		var advance_x := false
		var advance_y := false
		if step_x == 0:
			advance_y = true
		elif step_y == 0:
			advance_x = true
		else:
			# Compare the exact event fractions nx / |dx| and ny / |dy| by
			# cross multiplication. Boundary numerators are always recomputed
			# from the immutable start, so no repeated t_max rounding accumulates.
			var boundary_x := float((current.x + 1) * QingheTownLayout.CELL_SIZE) \
				if step_x > 0 else float(current.x * QingheTownLayout.CELL_SIZE)
			var boundary_y := float((current.y + 1) * QingheTownLayout.CELL_SIZE) \
				if step_y > 0 else float(current.y * QingheTownLayout.CELL_SIZE)
			var numerator_x := absf(boundary_x - start.x)
			var numerator_y := absf(boundary_y - start.y)
			var x_event_scaled := numerator_x * span_y
			var y_event_scaled := numerator_y * span_x
			advance_x = x_event_scaled <= y_event_scaled
			advance_y = y_event_scaled <= x_event_scaled
		if advance_x and advance_y:
			current += Vector2i(step_x, step_y)
		elif advance_x:
			current.x += step_x
		else:
			current.y += step_y
		traversed.append(current)
	if current != target:
		return []
	return traversed


func _movement_transition_event(previous: Vector2, candidate: Vector2) -> Dictionary:
	if _floor_id == QingheTownLayout.FLOOR_EXTERIOR:
		for entry in QingheTownLayout.BUILDINGS:
			var door := QingheTownLayout.exterior_door_zone(entry)
			if door.has_point(candidate) and not door.has_point(previous):
				return {"kind": "enter", "entry": entry}
	elif _floor_id == QingheTownLayout.FLOOR_1:
		var current := QingheTownLayout.building(_site_id)
		var exit_zone := QingheTownLayout.interior_exit_zone(current)
		if not current.is_empty() and exit_zone.has_point(candidate) and not exit_zone.has_point(previous):
			return {"kind": "exit", "entry": current}
	return {}


func _commit_movement_transition(event: Dictionary) -> void:
	var entry_v: Variant = event.get("entry", null)
	if not entry_v is Dictionary:
		return
	var entry := entry_v as Dictionary
	match String(event.get("kind", "")):
		"enter":
			_enter_building(entry)
		"exit":
			_exit_building(entry)

func _inside_map(p: Vector2) -> bool:
	# Validate pixels before narrowing to Vector2i: huge finite coordinates can
	# wrap to an in-bounds integer cell, and nonfinite coordinates are invalid.
	if not is_finite(p.x) or not is_finite(p.y) or p.x < 0.0 or p.y < 0.0 \
			or p.x >= MAP_SIZE.x or p.y >= MAP_SIZE.y:
		return false
	var cell := QingheTownLayout.pixel_cell(p)
	if _floor_id == QingheTownLayout.FLOOR_EXTERIOR:
		return cell.x >= 0 and cell.y >= 0 \
			and cell.x < QingheTownLayout.GRID_SIZE.x and cell.y < QingheTownLayout.GRID_SIZE.y
	var entry := QingheTownLayout.building(_site_id)
	return not entry.is_empty() and QingheTownLayout.footprint(entry).has_point(cell)

func _hits_wall(p: Vector2) -> bool:
	return QingheTownLayout.is_solid(QingheTownLayout.pixel_cell(p), _site_id, _floor_id)


func _sync_camera() -> void:
	if _camera == null:
		return
	_camera.position = _camera_target_for(_player)


## ADR-0017 camera contract, in one pure function of three declared inputs: where
## you stand, which way you face, and whether you are on an interior plane. It
## reads no canonical state, draws no randomness, and never feeds back into
## collision or focus — `_camera_target_for` below is the only thing that knows
## which screen fields those three arguments come from.
##
## **The order is the contract**: offset, then clamp, then round. Clamping before
## the offset would let the lead shove the view past the town edge; rounding
## before the clamp would leave a pixel-art frame on a half pixel at the border,
## which smears every tile on screen.
##
## Outdoors the view leads the way you walk, so you see what you are walking into
## rather than what you already passed. Indoors it does not: a room is smaller
## than the viewport, so leading would slide the whole room around every time you
## turned. Indoors gets a fixed lift instead, which puts the cutaway's north wall
## and the far side of the room in frame.
const CAMERA_LEAD_PX := 12.0
const CAMERA_INDOOR_LIFT_PX := 12.0
## Indexed by `_facing_row` (0 down, 1 left, 2 right, 3 up), the same row order
## as the actor sheets. Out-of-range rows wrap rather than crash.
const CAMERA_FACING_LEAD: Array[Vector2] = [
	Vector2(0.0, 1.0), Vector2(-1.0, 0.0), Vector2(1.0, 0.0), Vector2(0.0, -1.0),
]


static func camera_target(point: Vector2, facing_row: int, indoors: bool) -> Vector2:
	var safe_point := point
	if not is_finite(safe_point.x) or not is_finite(safe_point.y):
		safe_point = QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL)
	var offset := Vector2(0.0, -CAMERA_INDOOR_LIFT_PX)
	if not indoors:
		offset = CAMERA_FACING_LEAD[posmod(facing_row, CAMERA_FACING_LEAD.size())] * CAMERA_LEAD_PX
	var half := VIEWPORT_SIZE / 2.0
	var maximum := MAP_SIZE - half
	var aimed := safe_point + offset
	return Vector2(
		roundf(clampf(aimed.x, half.x, maximum.x)),
		roundf(clampf(aimed.y, half.y, maximum.y)))


func _camera_target_for(point: Vector2) -> Vector2:
	return camera_target(point, _facing_row, _floor_id != QingheTownLayout.FLOOR_EXTERIOR)


func _reset_projection_from_context() -> void:
	_clear_run_input()
	_site_id = QingheTownLayout.SITE_STREET
	_floor_id = QingheTownLayout.FLOOR_EXTERIOR
	_transition = "none"
	_player = QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL)
	_settle_movement_presentation()
	_location_projection = {}
	if not _context_targets_town(_context):
		return
	_location_projection = QingheTownLayout.location_projection()
	var projection_v: Variant = _context.get("location_projection", {})
	if projection_v is Dictionary:
		var projection: Dictionary = projection_v
		if QingheTownLayout.supports_tile(String(projection.get("tile_id", ""))):
			_location_projection = projection.duplicate(true)
	_sync_location_projection()


func _context_targets_town(context: Dictionary) -> bool:
	var state_v: Variant = context.get("state", null)
	if not state_v is Dictionary:
		return false
	var player_tile_v: Variant = (state_v as Dictionary).get("player_tile", null)
	if not player_tile_v is String or not QingheTownLayout.supports_tile(player_tile_v):
		return false
	var projection_v: Variant = context.get("location_projection", null)
	if not projection_v is Dictionary:
		return false
	var projection_tile_v: Variant = (projection_v as Dictionary).get("tile_id", null)
	return projection_tile_v is String and projection_tile_v == player_tile_v


func _projection_allowed() -> bool:
	if not _town_projection_allowed():
		return false
	return bool(_validated_projection_context()["valid"])


func _validated_local_context() -> Dictionary:
	return QingheTownLayout.validated_local_context(
		_site_id, _floor_id, _player, _transition)


func _validated_public_transition() -> Dictionary:
	var site_v: Variant = _location_projection.get("site_id", null)
	var floor_v: Variant = _location_projection.get("floor_id", null)
	var transition_v: Variant = _location_projection.get("transition", null)
	if not site_v is String or not floor_v is String or not transition_v is String:
		return QingheTownLayout.validated_transition("", "", "")
	return QingheTownLayout.validated_transition(
		String(site_v), String(floor_v), String(transition_v))


func _validated_projection_context() -> Dictionary:
	var local := _validated_local_context()
	var public := _validated_public_transition()
	var local_valid := bool(local["valid"])
	var public_valid := bool(public["valid"])
	var public_matches := local_valid and public_valid \
		and String(public["site_id"]) == String(local["site_id"]) \
		and String(public["floor_id"]) == String(local["floor_id"]) \
		and String(public["transition"]) == String(local["transition"])
	return {
		"site_id": String(local["site_id"]),
		"floor_id": String(local["floor_id"]),
		"player_position": Vector2(local["player_position"]),
		"transition": String(local["transition"]),
		"local_valid": local_valid,
		"public_valid": public_valid,
		"public_matches": public_matches,
		"valid": local_valid and public_valid and public_matches,
	}


func _town_projection_allowed() -> bool:
	if not _context_targets_town(_context):
		return false
	var active_tile_v: Variant = _location_projection.get("tile_id", null)
	var state := _context.get("state", {}) as Dictionary
	return active_tile_v is String and QingheTownLayout.supports_tile(active_tile_v) \
		and active_tile_v == state.get("player_tile", "")


func _enter_building(entry: Dictionary) -> void:
	# Swept movement and validated E/button actions share this locality change.
	# Facing consumes its accepted displacement; swept movement alone advances
	# the walk frame in _move_with_presentation, avoiding a double step.
	if entry.is_empty() or not _town_projection_allowed():
		return
	var previous_player := _player
	_clear_violent_arm()
	_site_id = String(entry["id"])
	_floor_id = QingheTownLayout.FLOOR_1
	_transition = "door_in"
	_player = QingheTownLayout.interior_spawn(entry)
	_face_local_transition(previous_player)
	_settle_movement_presentation()
	_recovery_open = false
	_sync_location_projection()
	_sync_camera()
	_update_actions()
	queue_redraw()


func _exit_building(entry: Dictionary) -> void:
	if entry.is_empty() or not _projection_allowed():
		return
	var previous_player := _player
	_clear_violent_arm()
	_player = QingheTownLayout.exterior_spawn(entry)
	_site_id = QingheTownLayout.SITE_STREET
	_floor_id = QingheTownLayout.FLOOR_EXTERIOR
	_transition = "door_out"
	_face_local_transition(previous_player)
	_settle_movement_presentation()
	_recovery_open = false
	_sync_location_projection()
	_sync_camera()
	_update_actions()
	queue_redraw()


func _change_floor(next_floor: String) -> void:
	var entry := QingheTownLayout.building(_site_id)
	if entry.is_empty() or not _projection_allowed() or not (next_floor in entry.get("floors", [])):
		return
	var previous_player := _player
	_clear_violent_arm()
	_floor_id = next_floor
	_transition = "stairs_up" if next_floor == QingheTownLayout.FLOOR_2 else "stairs_down"
	_player = QingheTownLayout.stair_zone(entry).get_center()
	_face_local_transition(previous_player)
	_settle_movement_presentation()
	_recovery_open = false
	_sync_location_projection()
	_sync_camera()
	_update_actions()
	queue_redraw()


func _face_local_transition(previous_player: Vector2) -> void:
	var displacement := _player - previous_player
	if is_finite(displacement.x) and is_finite(displacement.y) \
			and not displacement.is_zero_approx():
		_update_facing(displacement)


func location_projection() -> Dictionary:
	return _location_projection.duplicate(true)


## Transient atlas navigation only. No modal, held input, camera or world facts.
func navigation_snapshot() -> Dictionary:
	if not _live_action_allowed() or not _projection_allowed() or _top_modal() != null:
		return {}
	return {"tile_id": String(_location_projection["tile_id"]),
		"site_id": _site_id, "floor_id": _floor_id, "player_position": _player,
		"transition": _transition, "facing_row": _facing_row}


## Validate against this live Town and its owning collision plane before mutation.
## A stale/foreign snapshot is refused, leaving the current presentation intact.
func restore_navigation(snapshot: Dictionary) -> bool:
	var keys := ["tile_id", "site_id", "floor_id", "player_position", "transition", "facing_row"]
	if not _live_action_allowed() or _top_modal() != null or snapshot.size() != keys.size() \
			or not snapshot.has_all(keys):
		return false
	for key: String in ["tile_id", "site_id", "floor_id", "transition"]:
		if not snapshot[key] is String:
			return false
	if snapshot["tile_id"] != _location_projection.get("tile_id", "") \
			or not snapshot["player_position"] is Vector2 or not snapshot["facing_row"] is int \
			or int(snapshot["facing_row"]) < 0 or int(snapshot["facing_row"]) > 3:
		return false
	var local := QingheTownLayout.validated_local_context(String(snapshot["site_id"]),
		String(snapshot["floor_id"]), snapshot["player_position"] as Vector2,
		String(snapshot["transition"]))
	if not bool(local["valid"]):
		return false
	_site_id = String(local["site_id"])
	_floor_id = String(local["floor_id"])
	_player = local["player_position"] as Vector2
	_transition = String(local["transition"])
	_facing_row = int(snapshot["facing_row"])
	_clear_run_input()
	_settle_movement_presentation()
	_clear_violent_arm()
	_recovery_open = false
	_sync_location_projection()
	_sync_camera()
	_update_actions()
	_menu.grab_focus()
	queue_redraw()
	return true


func _visual_snapshot() -> Dictionary:
	return _build_visual_snapshot().duplicate(true)


func _build_visual_snapshot() -> Dictionary:
	var validated := _validated_projection_context()
	var town_context_valid := _context_targets_town(_context) \
		and QingheTownLayout.supports_tile(String(_location_projection.get("tile_id", "")))
	var local_valid := town_context_valid and bool(validated["valid"])
	var site_id := String(validated["site_id"]) if local_valid else QingheTownLayout.SITE_STREET
	var floor_id := String(validated["floor_id"]) if local_valid \
		else QingheTownLayout.FLOOR_EXTERIOR
	var effective_player := Vector2(validated["player_position"]) if local_valid \
		else QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL)
	var buildings := []
	var hidden_roof_count := 0
	for entry in QingheTownLayout.BUILDINGS:
		var state := "exterior_roof"
		var roof_hidden := false
		if local_valid and String(entry["id"]) == site_id \
				and floor_id != QingheTownLayout.FLOOR_EXTERIOR:
			state = "interior_floor_1" if floor_id == QingheTownLayout.FLOOR_1 \
				else "interior_floor_2"
			roof_hidden = true
			hidden_roof_count += 1
		buildings.append({
			"site_id": String(entry["id"]),
			"state": state,
			"roof_hidden": roof_hidden,
			"art_column": int(entry["art_column"]),
		})
	var visible_npc_ids: Array[String] = []
	var focusable_npc_ids: Array[String] = []
	if town_context_valid and local_valid:
		for npc in _visible_npcs():
			visible_npc_ids.append(String(npc["id"]))
		if _near_kind == "talk" and visible_npc_ids.has(_near_actor_id):
			focusable_npc_ids.append(_near_actor_id)
	var interactions: Array[String] = []
	if town_context_valid and local_valid and _current_local_interaction_enabled():
		interactions.append(_near_kind)
	return {
		"town_context_valid": town_context_valid,
		"local_context_valid": local_valid,
		"site_id": site_id,
		"floor_id": floor_id,
		"transition": String(validated["transition"]) if local_valid else "none",
		"buildings": buildings,
		"hidden_roof_count": hidden_roof_count,
		"collision_plane": {"site_id": site_id, "floor_id": floor_id},
		"visible_npc_ids": visible_npc_ids,
		"focusable_npc_ids": focusable_npc_ids,
		"enabled_local_interactions": interactions,
		"camera": {
			"target": _camera_target_for(effective_player),
			"viewport_size": VIEWPORT_SIZE,
			"world_bounds": Rect2(Vector2.ZERO, MAP_SIZE),
		},
		"player": {
			"position": effective_player,
			"facing_row": _facing_row,
			"frame": _walk_frame,
			"frame_kind": String(motion_snapshot()["frame_kind"]),
			"locomotion": String(_player_motion.snapshot()["locomotion"]),
			"run_art": _player_motion.uses_run_art(),
			"stride_distance": float(_player_motion.snapshot()["stride_distance"]),
			"walk_clock": _walk_clock,
		},
	}


func _current_local_interaction_enabled() -> bool:
	match _near_kind:
		"door_in", "door_out", "stairs_up", "stairs_down", "town_exit":
			return _site_action != null and _site_action.visible and not _site_action.disabled
		"market":
			return _scavenge != null and _scavenge.visible and not _scavenge.disabled
		"rival":
			return _rival != null and _rival.visible and not _rival.disabled
		"talk":
			return _talk != null and _talk.visible and not _talk.disabled
		"housing_rest":
			return _housing_rest != null and _housing_rest.visible \
				and not _housing_rest.disabled
		_:
			return false


func _sync_location_projection() -> void:
	if not _context_targets_town(_context):
		_location_projection = {}
		_site_id = QingheTownLayout.SITE_STREET
		_floor_id = QingheTownLayout.FLOOR_EXTERIOR
		_transition = "none"
		_player = QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL)
		_settle_movement_presentation()
		return
	var validated := _validated_projection_context()
	if not bool(validated["local_valid"]) or not bool(validated["public_valid"]):
		_site_id = QingheTownLayout.SITE_STREET
		_floor_id = QingheTownLayout.FLOOR_EXTERIOR
		_transition = "none"
		_player = QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL)
		_settle_movement_presentation()
		_clear_invalid_local_interactions()
	elif not bool(validated["public_matches"]):
		# A known, authored previous tuple is expected while an enter/exit/stair
		# helper atomically replaces locality. Hide stale controls until the
		# caller updates actions after this public receipt is rewritten.
		_clear_invalid_local_interactions()
	var tile_name := String(_location_projection.get("tile_name", ""))
	if tile_name.is_empty():
		tile_name = String(SkeletonBattleLog.QINGHE_TOWN_TEXT["tile_qinghe_name"])
	var site_key := "site_street"
	if _site_id != QingheTownLayout.SITE_STREET:
		var entry := QingheTownLayout.building(_site_id)
		if entry.is_empty():
			_site_id = QingheTownLayout.SITE_STREET
			_floor_id = QingheTownLayout.FLOOR_EXTERIOR
			_transition = "none"
		else:
			site_key = String(entry["name_key"])
	var floor_key := "floor_exterior"
	if _floor_id == QingheTownLayout.FLOOR_1:
		floor_key = "floor_one"
	elif _floor_id == QingheTownLayout.FLOOR_2:
		floor_key = "floor_two"
	var state := _context.get("state", {}) as Dictionary
	_location_projection = {
		"tile_id": String(state.get("player_tile", QingheTownLayout.TILE_ID)),
		"tile_name": tile_name,
		"site_id": _site_id,
		"site_name": String(SkeletonBattleLog.QINGHE_TOWN_TEXT[site_key]),
		"floor_id": _floor_id,
		"floor_name": String(SkeletonBattleLog.QINGHE_TOWN_TEXT[floor_key]),
		"transition": _transition,
	}


func _near_building() -> Dictionary:
	if _floor_id != QingheTownLayout.FLOOR_EXTERIOR:
		return QingheTownLayout.building(_site_id)
	for entry in QingheTownLayout.BUILDINGS:
		if QingheTownLayout.exterior_door_zone(entry).grow(12.0).has_point(_player):
			return entry
	return {}


func _site_action_text() -> String:
	match _near_kind:
		"town_exit":
			var projected := _town_exit_projection(_near_actor_id)
			return String(SkeletonBattleLog.QINGHE_TOWN_TEXT["town_exit_button"]) % [
				String(projected.get("target_name", ""))]
		"door_in":
			return String(SkeletonBattleLog.QINGHE_TOWN_TEXT["enter_button"])
		"door_out":
			return String(SkeletonBattleLog.QINGHE_TOWN_TEXT["exit_button"])
		"stairs_up":
			return String(SkeletonBattleLog.QINGHE_TOWN_TEXT["stairs_up_button"])
		"stairs_down":
			return String(SkeletonBattleLog.QINGHE_TOWN_TEXT["stairs_down_button"])
		_:
			return ""

func _update_actions() -> void:
	var previous_near_key := _previous_near_key
	_sync_camera()
	if not _projection_allowed():
		_clear_projection_ui()
		_sync_sihai_model_view()
		return
	var exterior := _floor_id == QingheTownLayout.FLOOR_EXTERIOR
	var market_near := exterior and _player.distance_to(MARKET_POS) < 58.0
	var rival_near := exterior and _site_id == QingheTownLayout.SITE_STREET \
		and _player.distance_to(Vector2(RIVAL["pos"])) < 58.0
	var town_exit := QingheTownLayout.declared_exit_near(_player) if exterior else {}
	_near_kind = ""
	_near_actor_id = ""
	if exterior:
		for entry in QingheTownLayout.BUILDINGS:
			if QingheTownLayout.exterior_door_zone(entry).grow(12.0).has_point(_player):
				_near_kind = "door_in"
				break
		if _near_kind.is_empty():
			if not town_exit.is_empty():
				_near_kind = "town_exit"
				_near_actor_id = String(town_exit["id"])
			else:
				_near_kind = "market" if market_near else ("rival" if rival_near else "")
				if _near_kind == "rival":
					_near_actor_id = String(RIVAL["id"])
		if _near_kind.is_empty():
			var nearby := _nearest_visible_npc()
			if not nearby.is_empty():
				_near_kind = "talk"
				_near_actor_id = String(nearby["id"])
	else:
		var entry := QingheTownLayout.building(_site_id)
		if not entry.is_empty() and _floor_id == QingheTownLayout.FLOOR_1 \
				and QingheTownLayout.interior_exit_zone(entry).grow(5.0).has_point(_player):
			_near_kind = "door_out"
		elif not entry.is_empty() and entry.get("floors", []).size() == 2 \
				and QingheTownLayout.stair_zone(entry).grow(8.0).has_point(_player):
			_near_kind = "stairs_up" if _floor_id == QingheTownLayout.FLOOR_1 else "stairs_down"
		elif _housing_rest_zone_near():
			_near_kind = "housing_rest"
		else:
			var npc := _nearest_visible_npc()
			if not npc.is_empty():
				_near_kind = "talk"
				_near_actor_id = String(npc["id"])
	_previous_near_key = "%s:%s" % [_near_kind, _near_actor_id]
	if _detail != null and _detail.visible and _detail_near_key != _previous_near_key:
		_dismiss_detail(true, false)
	_scavenge.visible = market_near
	_rival.visible = rival_near
	_disturb.visible = rival_near
	_disturb.disabled = not _disturb_context_available() or _disturb_pending \
		or not _disturb_receipt.is_empty()
	var violent_dto := violent_target_dto(_near_actor_id)
	_violent.visible = _near_kind == "talk" and not violent_dto.is_empty() \
		and not String(violent_dto.get("encounter_id", "")).is_empty()
	if not _violent_armed_binding.is_empty() and (violent_dto.is_empty() \
			or String(violent_dto.get("binding", "")) != _violent_armed_binding \
			or not bool(violent_dto.get("allowed", false))):
		_clear_violent_arm()
	_violent.text = _violent_button_copy(violent_dto, not _violent_armed_binding.is_empty())
	_violent.disabled = not _violent.visible or not bool(violent_dto.get("allowed", false)) \
		or _violent_pending
	_talk.visible = _near_kind == "talk"
	_talk.disabled = _resident_unconscious(_near_actor_id)
	_refresh_lu_qing_actions()
	_tea.visible = _near_kind == "talk" and _near_actor_id == "npc.qinghe.a_he"
	_tea.disabled = not is_same(_context.get("a_he_tea_available", false), true) \
		or _resident_unconscious("npc.qinghe.a_he")
	_site_action.visible = _near_kind in ["town_exit", "door_in", "door_out", "stairs_up", "stairs_down"]
	_site_action.disabled = false
	if _site_action.visible:
		_site_action.text = _site_action_text()
		if _near_kind == "town_exit":
			var projected := _town_exit_projection(_near_actor_id)
			_site_action.disabled = projected.is_empty() or not bool(
				(projected["offer"] as Dictionary)["allowed"]) or bool(
				(projected["offer"] as Dictionary)["terminal_on_arrival"])
	if market_near:
		_notice = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_market"]
	elif rival_near:
		_notice = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_rival"]
	elif _near_kind == "town_exit":
		var projected := _town_exit_projection(_near_actor_id)
		if projected.is_empty() or not bool((projected.get("offer", {}) as Dictionary).get("allowed", false)):
			_notice = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_town_exit_blocked"]
		else:
			var offer := projected["offer"] as Dictionary
			var quote := offer["quote"] as Dictionary
			_notice = String(SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_town_exit"]) % [
				String(projected["target_name"]), int(quote["days_elapsed"]),
				int(offer["satiety_before"]), int(offer["satiety_after"])]
			if bool(offer["terminal_on_arrival"]):
				_notice += " · " + String(SkeletonBattleLog.UI["travel_terminal"]) % [
					int(offer["satiety_before"]), int(offer["satiety_after"])]
	elif _near_kind in ["door_in", "door_out", "stairs_up", "stairs_down"]:
		_notice = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_site_transition"]
	elif _near_kind == "talk":
		_notice = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_talk"]
	elif _near_kind == "housing_rest":
		_notice = SkeletonBattleLog.QINGHE_TOWN_TEXT["qinghe_inn_rest_quote"]
		if CivilLifeProjection.enabled(_context.get("state", {})):
			_notice += "\n" + String(SkeletonBattleLog.QINGHE_TOWN_TEXT["civil_sleep_quote"])
		elif not housing_rest_context_allowed():
			_notice += "\n" + String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_living_unavailable"])
	else:
		_notice = ""
	if not _disturb_receipt.is_empty():
		_notice = "%s · %s" % [
			SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_living_receipts"],
			SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_button"],
		]
	if not _violent_receipt.is_empty():
		_notice = "%s · %s" % [
			SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_living_receipts"],
			SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_button"],
		]
	var state: Dictionary = _context.get("state", {})
	var wardrobe_near := _wardrobe_context_allowed()
	_wardrobe.visible = wardrobe_near
	_wardrobe.disabled = not wardrobe_near
	var housing_rest_near := housing_rest_context_allowed()
	_housing_rest.visible = _near_kind == "housing_rest"
	_housing_rest.disabled = not housing_rest_near or _housing_rest_pending
	_civil_sleep.visible = _near_kind == "housing_rest" and CivilLifeProjection.enabled(state)
	_civil_sleep.disabled = not civil_sleep_context_allowed()
	var player: Dictionary = state.get("player", {})
	var stats: Dictionary = player.get("stats", {})
	var hp := int(stats.get("hp", 0))
	var hp_max := int(player.get("hp_max", 0))
	var day := int(state.get("current_day", 0))
	var satiety := int(state.get(SkeletonGameState.SATIETY_KEY, 0))
	var town_name := ""
	var world_v: Variant = state.get("world", null)
	if world_v is Dictionary and (world_v as Dictionary).get("tiles", null) is Dictionary:
		var grid_v: Variant = SkeletonGameState.assemble_world_grid(state)
		if grid_v is WorldGrid:
			var tile: WorldTileState = SkeletonGameState.find_tile(
				grid_v as WorldGrid, String(state.get("player_tile", "")))
			if tile != null:
				town_name = tile.display_name
	if town_name.is_empty():
		town_name = String(SkeletonBattleLog.QINGHE_TOWN_TEXT["tile_qinghe_name"])
	if String(state.get("player_tile", "")) == QingheTownLayout.LIUXI_TEMPLATE_TILE_ID:
		town_name = String(SkeletonBattleLog.QINGHE_TOWN_TEXT["tile_liuxi_name"])
	_location_projection["tile_name"] = town_name
	_sync_location_projection()
	_location.text = String(SkeletonBattleLog.QINGHE_TOWN_TEXT["location_header"]) % [
		_location_projection["tile_name"], _location_projection["site_name"],
		_location_projection["floor_name"]]
	_hp_bar.max_value = maxi(hp_max, 1)
	_hp_bar.value = clampi(hp, 0, maxi(hp_max, 1))
	_paint_meter(_hp_bar, _meter_tint(float(hp) / float(maxi(hp_max, 1))))
	_satiety_bar.value = clampf(float(satiety), 0.0, 100.0)
	_paint_meter(_satiety_bar, SATIETY_TINT)
	_hp_value.text = ""
	_hud.text = String(SkeletonBattleLog.UI["day_vitals"]) % [day, hp, hp_max]
	var clock := CivilLifeProjection.clock_text(state)
	if not clock.is_empty():
		_hud.text += " · " + clock
	_hud.text += "\n" + (String(SkeletonBattleLog.UI["satiety_vitals"]) % [satiety]).trim_prefix(" · ")
	var scar := SkeletonGameState.hp_max_scar(state)
	if scar > 0:
		_hud.text += String(SkeletonBattleLog.UI["vitals_scar"]) % [scar]
	_hint.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["hint_idle"] if _notice.is_empty() \
		else SkeletonBattleLog.QINGHE_TOWN_TEXT["hint_notice"] % _notice
	var wounded := hp < hp_max
	var near_healer := _near_kind == "talk" and _near_actor_id == "npc.qinghe.lin_wan" \
		and not _resident_unconscious("npc.qinghe.lin_wan") \
		and _site_id == "qinghe.huichun_clinic" and _floor_id == QingheTownLayout.FLOOR_1
	if not near_healer:
		_recovery_open = false
	if wounded and not SkeletonGameState.is_run_terminal(state):
		if near_healer and _recovery_open:
			_hint.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["hint_recovery_ready"]
		elif _near_kind.is_empty():
			_hint.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["hint_recovery_seek"]
	_refresh_interaction_sheet()
	_refresh_recovery()
	_layout_interaction_sheet()
	_style_context_actions()
	_sync_dock_focus_graph()
	if previous_near_key != _previous_near_key:
		_move_focus_for_context_change(previous_near_key)
	_sync_modal_controls()
	_sync_sihai_model_view()


func _clear_projection_ui() -> void:
	_dismiss_detail(true, false)
	_near_kind = ""
	_near_actor_id = ""
	_previous_near_key = ""
	_notice = ""
	_recovery_open = false
	_recovery_pending = false
	if _hud_layer != null:
		_hud_layer.visible = false
	if _journal != null:
		_hide_journal_controls()
	if _scavenge != null:
		_scavenge.visible = false
	if _rival != null:
		_rival.visible = false
	if _disturb != null:
		_disturb.visible = false
		_disturb.disabled = true
	if _violent != null:
		_violent.visible = false
		_violent.disabled = true
		_violent.text = _violent_button_copy({}, false)
	_violent_armed_binding = ""
	_violent_pending = false
	if _talk != null:
		_talk.visible = false
	if _lu_depart != null: _lu_depart.hide()
	if _lu_rest != null: _lu_rest.hide()
	if _lu_service_hint != null: _lu_service_hint.hide()
	if _tea != null:
		_tea.visible = false
	if _wardrobe != null:
		_wardrobe.visible = false
		_wardrobe.disabled = true
	if _housing_rest != null:
		_housing_rest.visible = false
		_housing_rest.disabled = true
	if _site_action != null:
		_site_action.visible = false
	if _interaction_sheet != null:
		_interaction_sheet.visible = false
	if _recovery_panel != null:
		_recovery_panel.visible = false
	if _location != null:
		_location.text = ""
	if _hud != null:
		_hud.text = ""
	if _hint != null:
		_hint.text = ""


func _clear_invalid_local_interactions() -> void:
	_dismiss_detail(true, false)
	_near_kind = ""
	_near_actor_id = ""
	_previous_near_key = ""
	_notice = ""
	_recovery_open = false
	_recovery_pending = false
	_housing_rest_pending = false
	_disturb_pending = false
	_violent_pending = false
	_clear_violent_arm()
	for button in [_scavenge, _rival, _disturb, _violent, _talk, _tea, _lu_depart, _lu_rest,
			_wardrobe, _housing_rest, _site_action]:
		if button != null:
			button.visible = false
	if _disturb != null:
		_disturb.disabled = true
	if _violent != null:
		_violent.disabled = true
	if _wardrobe != null:
		_wardrobe.disabled = true
	if _housing_rest != null:
		_housing_rest.disabled = true
	if _interaction_sheet != null:
		_interaction_sheet.visible = false
	if _recovery_panel != null:
		_recovery_panel.visible = false


func _nearest_visible_npc() -> Dictionary:
	var nearest: Dictionary = {}
	var nearest_distance := 52.0
	for npc in _visible_npcs():
		var distance := _player.distance_to(QingheTownLayout.npc_position(npc))
		if distance < nearest_distance:
			nearest = npc
			nearest_distance = distance
	return nearest


func _refresh_interaction_sheet() -> void:
	if _interaction_sheet == null:
		return
	var visible_context := not _near_kind.is_empty()
	_sync_sihai_context_visibility()
	_refresh_resident_health()
	if not visible_context:
		_actor_label.text = ""
		_role_label.text = ""
		_proximity_label.text = ""
		_dialogue.text = ""
		return
	_proximity_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_talk"]
	_dialogue.text = _notice
	if _near_kind == "market":
		_actor_label.text = "市场摊位"
		_role_label.text = ""
	elif _near_kind == "rival":
		_actor_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["rival_name"]
		_role_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_rival"]
	elif _near_kind == "town_exit":
		var declared := QingheTownLayout.declared_exit(_near_actor_id)
		_actor_label.text = String(SkeletonBattleLog.QINGHE_TOWN_TEXT.get(
			String(declared.get("name_key", "town_exit_west_gate")), ""))
		_role_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["town_exit_role"]
	elif _near_kind in ["door_in", "door_out", "stairs_up", "stairs_down"]:
		var entry := _near_building()
		_actor_label.text = String(SkeletonBattleLog.QINGHE_TOWN_TEXT.get(
			String(entry.get("name_key", "site_street")), ""))
		_role_label.text = _site_action_text()
	elif _near_kind == "housing_rest":
		_actor_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_living_rest"]
		_role_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["qinghe_inn_rest_quote"]
	else:
		for npc in NPCS:
			if String(npc["id"]) == _near_actor_id:
				_actor_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT[npc["name_key"]]
				_role_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT[npc["role_key"]]
				var health := resident_health_view(_near_actor_id)
				# Recovery has its own concise current status; do not repeat the
				# ordinary work/hunger/fatigue paragraph beside it.
				if health.is_empty() or not bool(health["facts"]["recovery_needed"]):
					var civil := CivilLifeProjection.activity_text(_projected_npc(_near_actor_id))
					if not civil.is_empty(): _role_label.text += "\n" + civil
				if not resident_walk_paths().has(_near_actor_id):
					_role_label.text += "\n静止帧回退"
				return


## Presentation only. The public World reader owns adoption, source caps and
## recovery phase; absence must never invent a healthy resident or start a timer.
func resident_health_view(npc_id: String) -> Dictionary:
	var state_v: Variant = _context.get("state", null)
	if not state_v is Dictionary or npc_id.is_empty(): return {}
	var facts: Dictionary = SkeletonGameState.resident_health_facts(state_v, npc_id)
	if facts.is_empty(): return {}
	var phase := String(facts["recovery_phase"])
	var status := ""
	var detail := ""
	match phase:
		"unconscious":
			status = "昏迷%d分" % int(facts["unconscious_minutes_left"])
			detail = "昏迷中 · 距苏醒%d分钟" % int(facts["unconscious_minutes_left"])
		"returning": status = "返家休养"
		"resting":
			status = "居家休养"
			detail = "本轮已在家静养%d分钟" % int(facts["bed_minutes"])
		"lu_rest_required": status = "客栈休整"
	var text := "气血 %d/%d" % [int(facts["hp"]), int(facts["hp_max"])]
	if int(facts["qi_max"]) > 0:
		text += " · 内息 %d/%d" % [int(facts["qi"]), int(facts["qi_max"])]
	if not status.is_empty(): text += " · " + status
	return {"facts": facts.duplicate(true), "text": text, "status": status,
		"detail": detail, "fraction": float(facts["hp"]) / maxf(1.0, float(facts["hp_max"]))}


## Detached facts for the actual nearby actor panel, in logical HUD coordinates.
func resident_health_context_facts() -> Dictionary:
	if _resident_health == null or not _resident_health.is_visible_in_tree() \
			or _near_kind != "talk": return {}
	var view := resident_health_view(_near_actor_id)
	if view.is_empty(): return {}
	view["actor_id"] = _near_actor_id
	view["panel_rect"] = _interaction_sheet.get_global_rect()
	view["summary_rect"] = _resident_health_label.get_global_rect()
	view["meter_rect"] = _resident_health_bar.get_global_rect()
	view["font_size"] = _resident_health_label.get_theme_font_size("font_size")
	return view


func _resident_unconscious(npc_id: String) -> bool:
	var view := resident_health_view(npc_id)
	return not view.is_empty() and view["facts"]["recovery_phase"] == "unconscious"


func _refresh_resident_health() -> void:
	if _resident_health == null: return
	var health := resident_health_view(_near_actor_id) if _near_kind == "talk" else {}
	_resident_health.visible = not health.is_empty()
	if health.is_empty():
		_resident_health_label.text = ""
		return
	_resident_health_label.text = String(health["text"])
	_resident_health.tooltip_text = String(health["detail"])
	_resident_health_bar.max_value = maxi(1, int(health["facts"]["hp_max"]))
	_resident_health_bar.value = int(health["facts"]["hp"])
	_paint_meter(_resident_health_bar, _meter_tint(float(health["fraction"])))


func _context_status_text() -> String:
	# Only Main-supplied receipts are displayed; this surface never settles actions.
	if _near_kind == "market":
		if not _scavenge_receipt.is_empty(): return _scavenge_receipt
		if _scavenge.disabled:
			var state_v: Variant = _context.get("state", {})
			if state_v is Dictionary:
				var state: Dictionary = state_v
				var tile := String(state.get("player_tile", ""))
				if not SkeletonGameState.can_scavenge(state, tile):
					return "第%d天可再搜" % SkeletonGameState.scavenge_ready_day(state, tile)
			return "暂不可用"
		return ""
	if _near_kind == "talk" and _near_actor_id == "npc.qinghe.a_he" and not _tea_receipt.is_empty():
		return _tea_receipt
	if _near_kind == "housing_rest" and not _housing_rest_receipt.is_empty():
		return _housing_rest_receipt
	if _notice in [String(SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_talk"]),
			String(SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_site_transition"]),
			String(SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_rival"])]:
		return ""
	return _notice if _notice != _role_label.text else ""


func _layout_interaction_sheet() -> void:
	if _interaction_sheet == null:
		return
	_dialogue.text = _context_status_text()
	_dialogue.tooltip_text = _context_detail_facts()
	_interaction_sheet.tooltip_text = _dialogue.tooltip_text
	var compact_inn := _sihai_model_active and _sihai_interior()
	var has_receipt := (_near_kind == "market" and not _scavenge_receipt.is_empty()) \
		or (_near_kind == "housing_rest" and not _housing_rest_receipt.is_empty()) \
		or (_near_kind == "talk" and _near_actor_id == "npc.qinghe.a_he" and not _tea_receipt.is_empty())
	_dialogue.visible = not _dialogue.text.is_empty() and (not compact_inn or has_receipt)
	_role_label.visible = not _role_label.text.is_empty() and not compact_inn
	_interaction_box.add_theme_constant_override("separation", 4)
	var width := 224.0
	var top := 88.0
	var anchor := _player
	if _near_kind == "talk":
		var npc := _projected_npc(_near_actor_id)
		if not npc.is_empty(): anchor = _civil_npc_visual_position(npc)
	var view_x := anchor.x - _camera_target_for(_player).x + VIEWPORT_SIZE.x * 0.5
	if _sihai_model_active and _sihai_interior():
		width = 208.0
		top = 64.0
		view_x = _sihai_model_view.project_source_position(anchor, _floor_id).x
	if _recovery_panel != null and _recovery_panel.visible:
		width = 624.0
		top = 96.0
	_interaction_sheet.position = Vector2(8.0 if view_x >= VIEWPORT_SIZE.x * 0.5 or width > 320.0 else VIEWPORT_SIZE.x - width - 8.0, top)
	# All contexts fit actual visible rows, including a shrink after a larger card.
	_interaction_sheet.size = Vector2(width, 0)
	_queue_sihai_card_fit()


func _queue_sihai_card_fit() -> void:
	# Retain the existing deferred seam, now shared by every contextual card.
	if _sihai_card_fit_queued or _interaction_sheet == null:
		return
	_sihai_card_fit_queued = true
	_fit_sihai_card_after_layout.call_deferred()


func _fit_sihai_card_after_layout() -> void:
	_sihai_card_fit_queued = false
	if not is_inside_tree() or not is_node_ready() or _interaction_sheet == null:
		return
	_interaction_sheet.size = Vector2(_interaction_sheet.size.x, 0)
	var bottom := VIEWPORT_SIZE.y - 8.0
	if _status_actions != null and _status_actions.visible:
		bottom = minf(bottom, _status_actions.position.y - 8.0)
	_interaction_sheet.position.y = minf(_interaction_sheet.position.y,
		maxf(56.0, bottom - _interaction_sheet.size.y))


func _style_context_actions() -> void:
	for property_name in CONTEXT_ACTIONS:
		var value: Variant = get(property_name)
		if not value is Button:
			continue
		var button := value as Button
		button.set_meta("context_action_role", "secondary")
		button.theme_type_variation = &"TownDangerButton" \
			if button in [_disturb, _violent] else &"TownSecondaryButton"
	var primary := _primary_local_action()
	if _recovery_panel != null and _recovery_panel.visible:
		primary = null
		for child in _recovery_actions.get_children():
			if child is Button:
				var recovery_button := child as Button
				recovery_button.set_meta("context_action_role", "secondary")
				recovery_button.theme_type_variation = &"TownSecondaryButton"
				if primary == null and not recovery_button.disabled:
					primary = recovery_button
	if primary != null and primary.visible:
		primary.set_meta("context_action_role", "primary")
		primary.theme_type_variation = &"TownPrimaryButton"


func _move_focus_for_context_change(previous_near_key: String) -> void:
	if _top_modal() != null:
		return
	if _near_kind.is_empty():
		var owner := get_viewport().gui_get_focus_owner()
		if not previous_near_key.is_empty() and (owner == null or _interaction_sheet.is_ancestor_of(owner)):
			_menu.grab_focus()
		return
	if not previous_near_key.is_empty() and previous_near_key == _previous_near_key:
		return
	var primary := _primary_local_action()
	if primary != null and primary.visible and not primary.disabled:
		primary.grab_focus()


func _primary_local_action() -> Button:
	if _lu_depart != null and _lu_depart.visible and not _lu_depart.disabled: return _lu_depart
	if _lu_rest != null and _lu_rest.visible and not _lu_rest.disabled: return _lu_rest
	if _near_kind == "housing_rest" and _housing_rest != null \
			and _housing_rest.visible and not _housing_rest.disabled:
		return _housing_rest
	if _near_kind == "market":
		return _scavenge
	if _near_kind == "rival":
		return _rival
	if _near_kind in ["town_exit", "door_in", "door_out", "stairs_up", "stairs_down"]:
		return _site_action
	if _near_kind == "talk":
		if _wardrobe != null and _wardrobe.visible and not _wardrobe.disabled:
			return _wardrobe
		return _talk
	return null


func _refresh_recovery() -> void:
	if _recovery_panel == null:
		return
	# A pose CAS may synchronously refresh while a recovery button emits.
	# Retire its capability now, then delete only after the signal unwinds.
	for child in _recovery_actions.get_children():
		if child is Button:
			var retired := child as Button
			retired.disabled = true
			retired.focus_mode = Control.FOCUS_NONE
			retired.hide()
			for connection: Dictionary in retired.pressed.get_connections():
				var callback: Callable = connection["callable"]
				retired.pressed.disconnect(callback)
		_recovery_actions.remove_child(child)
		child.queue_free()
	var state: Dictionary = _context.get("state", {})
	var player: Dictionary = state.get("player", {})
	var stats: Dictionary = player.get("stats", {})
	var hp := int(stats.get("hp", 0))
	var hp_max := int(player.get("hp_max", 0))
	var terminal := SkeletonGameState.is_run_terminal(state)
	var near_healer := _near_kind == "talk" and _near_actor_id == "npc.qinghe.lin_wan" \
		and not _resident_unconscious("npc.qinghe.lin_wan") \
		and _site_id == "qinghe.huichun_clinic" and _floor_id == QingheTownLayout.FLOOR_1
	_recovery_panel.visible = hp < hp_max and not terminal and near_healer and _recovery_open
	_talk.visible = _near_kind == "talk" and not _recovery_panel.visible
	_tea.visible = _near_kind == "talk" and _near_actor_id == "npc.qinghe.a_he" \
		and String(_nearest_visible_npc().get("id", "")) == "npc.qinghe.a_he" \
		and not _recovery_panel.visible
	if _recovery_panel.visible:
		_violent.visible = false
	if terminal or not _recovery_panel.visible:
		return
	_recovery_title.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_title"]
	var entries_v: Variant = _context.get("consumables", [])
	if not entries_v is Array:
		entries_v = []
	var first_enabled: Button = null
	var seen_ids := {}
	var valid_entries: Array[Dictionary] = []
	for entry_v in entries_v as Array:
		if not entry_v is Dictionary:
			continue
		var entry: Dictionary = entry_v
		var required := ["id", "display_name", "count", "heal", "satiety", "waste", "satiety_waste", "usable"]
		var complete := true
		for key in required:
			if not entry.has(key):
				complete = false
		if not complete or typeof(entry["id"]) != TYPE_STRING or typeof(entry["display_name"]) != TYPE_STRING \
				or typeof(entry["count"]) != TYPE_INT or typeof(entry["heal"]) != TYPE_INT \
				or typeof(entry["satiety"]) != TYPE_INT or typeof(entry["waste"]) != TYPE_INT \
				or typeof(entry["satiety_waste"]) != TYPE_INT or typeof(entry["usable"]) != TYPE_BOOL:
			continue
		var item_id := String(entry.get("id", ""))
		var item_name := String(entry.get("display_name", ""))
		var count := int(entry.get("count", 0))
		var heal := int(entry.get("heal", 0))
		if item_id.is_empty() or item_name.is_empty() or seen_ids.has(item_id) or count <= 0 or heal <= 0 \
				or int(entry["satiety"]) < 0 or int(entry["waste"]) < 0 or int(entry["satiety_waste"]) < 0:
			continue
		seen_ids[item_id] = true
		valid_entries.append(entry)
	var any_enabled := false
	for entry in valid_entries:
		if bool(entry.get("usable", false)):
			any_enabled = true
	for entry in valid_entries.slice(0, mini(RECOVERY_INLINE_LIMIT, valid_entries.size())):
		var item_id := String(entry["id"])
		var button := Button.new()
		button.text = SkeletonWorldScreen._consume_text(entry, false)
		button.disabled = not bool(entry.get("usable", false))
		_prepare_action_button(button, ICON_HEALTH)
		button.focus_mode = Control.FOCUS_NONE if button.disabled else Control.FOCUS_ALL
		button.pressed.connect(_on_recovery_pressed.bind(item_id))
		_recovery_actions.add_child(button)
		if not button.disabled and first_enabled == null:
			first_enabled = button
	if valid_entries.size() > RECOVERY_INLINE_LIMIT and any_enabled:
		var journal_route := Button.new()
		journal_route.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_medicine_title"]
		journal_route.tooltip_text = SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_button"]
		_prepare_action_button(journal_route, ICON_LOG)
		journal_route.pressed.connect(_on_recovery_journal_pressed.bind(journal_route))
		_recovery_actions.add_child(journal_route)
		if first_enabled == null:
			first_enabled = journal_route
	if first_enabled == null:
		var none := Label.new()
		none.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_none"]
		none.theme_type_variation = &"TownDangerLabel"
		_recovery_actions.add_child(none)
	if first_enabled != null:
		first_enabled.grab_focus()
	else:
		# A visible recovery panel must never strand Return on the persistent Menu
		# button. When Main supplied no valid enabled medicine, this is the only
		# focusable action: it reuses the existing World projection, whose Rally,
		# market and true-dead-end branches already own the recovery rules.
		var route := Button.new()
		route.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_world_route"]
		_prepare_action_button(route, ICON_WARNING)
		route.pressed.connect(_on_recovery_world_route_pressed)
		_recovery_actions.add_child(route)
		route.grab_focus()
	_dialogue.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["hint_recovery_ready"]


func _on_recovery_journal_pressed(opener: Button) -> void:
	if not _projection_allowed() or opener == null or not is_instance_valid(opener):
		return
	_open_journal(opener)
	if _journal.visible:
		_journal.open_inventory_page()


func _on_recovery_pressed(item_id: String) -> void:
	if not _projection_allowed() or _recovery_pending or item_id.is_empty() \
			or SkeletonGameState.is_run_terminal(_context.get("state", {})):
		return
	_recovery_pending = true
	for child in _recovery_actions.get_children():
		if child is Button:
			(child as Button).disabled = true
	call_deferred("_emit_recovery_requested", item_id)


func _emit_recovery_requested(item_id: String) -> void:
	if not _projection_allowed() or item_id.is_empty() \
			or SkeletonGameState.is_run_terminal(_context.get("state", {})):
		return
	consume_requested.emit(item_id)


func _on_recovery_world_route_pressed() -> void:
	if not _projection_allowed() or _recovery_pending or _recovery_panel == null or not _recovery_panel.visible \
			or SkeletonGameState.is_run_terminal(_context.get("state", {})):
		return
	_recovery_pending = true
	for child in _recovery_actions.get_children():
		if child is Button:
			(child as Button).disabled = true
	navigate_requested.emit(SkeletonScreen.WORLD)


func _on_site_action() -> void:
	if _site_action == null or _site_action.disabled or not _action_layer_allowed(_site_action):
		return
	match _near_kind:
		"town_exit":
			_commit_town_exit()
		"door_in":
			var entry := _near_building()
			if not entry.is_empty():
				_enter_building(entry)
		"door_out":
			var entry := QingheTownLayout.building(_site_id)
			if not entry.is_empty():
				_exit_building(entry)
		"stairs_up":
			_change_floor(QingheTownLayout.FLOOR_2)
		"stairs_down":
			_change_floor(QingheTownLayout.FLOOR_1)


func _town_exit_projection(expected_exit_id: String = "") -> Dictionary:
	var projected_v: Variant = _context.get("town_exit_offer", null)
	if not projected_v is Dictionary:
		return {}
	var projected := projected_v as Dictionary
	var required := ["exit_id", "target_id", "target_name", "offer", "binding"]
	if projected.size() != required.size():
		return {}
	for key in required:
		if not projected.has(key):
			return {}
	if typeof(projected["exit_id"]) != TYPE_STRING or typeof(projected["target_id"]) != TYPE_STRING \
			or typeof(projected["target_name"]) != TYPE_STRING or not projected["offer"] is Dictionary \
			or typeof(projected["binding"]) != TYPE_STRING or String(projected["binding"]).is_empty():
		return {}
	var declared := QingheTownLayout.declared_exit(String(projected["exit_id"]))
	var state := _context.get("state", {}) as Dictionary
	var origin_id := String(state.get("player_tile", ""))
	var expected_target := "tile.qinghe.ruined_temple" \
		if origin_id == QingheTownLayout.LIUXI_TEMPLATE_TILE_ID \
		else String(declared.get("target_id", ""))
	if declared.is_empty() or expected_target != String(projected["target_id"]) \
			or String(projected["target_name"]).is_empty() \
			or (not expected_exit_id.is_empty() and String(projected["exit_id"]) != expected_exit_id):
		return {}
	var offer := projected["offer"] as Dictionary
	if not SkeletonGameState.is_valid_travel_offer(
			offer, origin_id, String(projected["target_id"])):
		return {}
	if String(projected["binding"]) != QingheTownLayout.exit_projection_binding(projected):
		return {}
	return projected.duplicate(true)


func _on_scavenge() -> void:
	if not _live_action_allowed() or _near_kind != "market" or _scavenge.disabled \
			or not _action_layer_allowed(_scavenge):
		return
	_scavenge.disabled = true
	town_scavenge_requested.emit()


## Exact authored outdoor-market locality.  Main rechecks this live query for every market intent;
## the Journal never supplies coordinates, price, quantity or access authority.
func market_context_allowed() -> bool:
	return _live_action_allowed() \
		and _site_id == QingheTownLayout.SITE_STREET \
		and _floor_id == QingheTownLayout.FLOOR_EXTERIOR \
		and _near_kind == "market" \
		and _player.distance_to(MARKET_POS) < 58.0


## Main's live-locality witness for the zero-argument rival intent.  This is a
## query over the current Town instance, not a durable location DTO: local
## coordinates/site/floor remain presentation-only and are deliberately never
## copied into GameState or the save.  Keep the strict `< 58` edge identical to
## `_update_actions`; equality is outside the interaction radius.
func rival_context_allowed() -> bool:
	if _civil_time_held:
		return false
	if not is_visible_in_tree() or is_queued_for_deletion() \
			or _journal == null or _journal.visible:
		return false
	return _projection_allowed() \
		and _site_id == QingheTownLayout.SITE_STREET \
		and _floor_id == QingheTownLayout.FLOOR_EXTERIOR \
		and _near_kind == "rival" \
		and _near_actor_id == String(RIVAL["id"]) \
		and _player.distance_to(Vector2(RIVAL["pos"])) < 58.0


func _on_rival() -> void:
	if _rival == null or _rival.disabled or not rival_context_allowed():
		return
	_rival.disabled = true
	rival_requested.emit()


## The authored disturb control emits no target, crime or witness payload.
## Main rebuilds those durable facts after rechecking this live-locality query.
func _disturb_context_available() -> bool:
	return rival_context_allowed() and bool(_context.get("qinghe_disturb_available", false))


func _on_disturb() -> void:
	if _disturb == null or _disturb.disabled or _disturb_pending \
			or not _disturb_context_available():
		return
	_disturb_pending = true
	_disturb.disabled = true
	disturb_requested.emit()


func release_disturb_intent() -> void:
	_disturb_pending = false
	if _disturb != null:
		_disturb.disabled = not _disturb_context_available() or not _disturb_receipt.is_empty()


## Read-only locality probe for the sole authored resident mapping. Main calls
## this again at signal time and revalidates every field against live state,
## schedule, mapping and content before any resolve or transaction work.
func violent_locality(target_id: String) -> Dictionary:
	if _civil_time_held:
		return {}
	if not is_inside_tree() or not is_visible_in_tree() or is_queued_for_deletion() \
			or _journal == null or _journal.visible or not _projection_allowed():
		return {}
	var target := _projected_npc(target_id)
	if target.is_empty():
		return {}
	var target_cell := target.get("cell", Vector2i(-1, -1)) as Vector2i
	var player_cell := QingheTownLayout.pixel_cell(_player)
	var same_floor := String(target["site_id"]) == _site_id \
		and String(target["floor_id"]) == _floor_id
	var visible := false
	for current in _visible_npcs():
		if String(current["id"]) == target_id:
			visible = true
			break
	var focused := _near_kind == "talk" and _near_actor_id == target_id
	var in_range := _player.distance_to(QingheTownLayout.npc_position(target)) < 52.0
	var reachable := same_floor and visible and QingheTownLayout.is_reachable(
		player_cell, target_cell, _site_id, _floor_id)
	return {
		"target_id": target_id,
		"site": _site_id,
		"floor": _floor_id,
		"visible": visible,
		"same_floor": same_floor,
		"focused": focused,
		"in_range": in_range,
		"reachable": reachable,
		"player_position": _player,
		"target_position": QingheTownLayout.npc_position(target),
		"player_cell": player_cell,
		"target_cell": target_cell,
	}


func violent_target_dto(target_id: String = "") -> Dictionary:
	var selected := target_id if not target_id.is_empty() else _near_actor_id
	if _uses_civilian_target(selected):
		return _civilian_violent_target_dto(selected)
	if not CivilLifeProjection.at_legacy_anchor(_context.get("state", {}), selected):
		return {}
	var seeds_v: Variant = _context.get("violent_target_seeds", null)
	var state_v: Variant = _context.get("state", null)
	if selected.is_empty() or not state_v is Dictionary \
			or not QingheTownLayout.violent_target_seeds_valid(seeds_v, state_v as Dictionary):
		return {}
	var seed: Dictionary = {}
	for row in seeds_v as Array:
		if (row as Dictionary)["target_id"] == selected:
			seed = row
	if seed.is_empty():
		return {}
	var locality := violent_locality(selected)
	if locality.is_empty():
		return {}
	return QingheTownLayout.violent_target_projection(
		seed, state_v as Dictionary, locality)


func _uses_civilian_target(target_id: String) -> bool:
	var state_value: Variant = _context.get("state", {})
	if not state_value is Dictionary:
		return false
	var state: Dictionary = state_value
	var inventory_value: Variant = state.get(SkeletonGameState.INVENTORY_KEY, {})
	if not inventory_value is Dictionary:
		return false
	var inventory: Dictionary = inventory_value
	return LocalResidentCatalog.NPC_IDS.has(target_id) and inventory.get("schema_version", 0) == 2 \
		and CivilLifeProjection.enabled(state)


## A distinct source binding for the rich-life route. The legacy pair's seed
## schema remains unchanged; Main still rechecks and materializes actual source.
## Screen-owned compiled snapshot of the immutable authored Town geometry.
## A context refresh changes current life, never this source; no validity result
## is cached. Main independently rebuilds/adopts source at battle admission.
func _civil_source_valid(state: Dictionary) -> bool:
	if not CivilLifeProjection.enabled(state): return false
	if _civil_source == null:
		_civil_source = CivilLifeRules.compile_source(QingheTownLayout.life_geometry())
	return CivilLifeRules.validate_compiled_source(
		state[SkeletonGameState.QINGHE_TOWN_KEY].get("life"), _civil_source)


func _civilian_violent_target_dto(target_id: String) -> Dictionary:
	if not _uses_civilian_target(target_id): return {}
	var state: Dictionary = _context.get("state", {})
	var locality := violent_locality(target_id)
	var resident := CivilLifeProjection.npc(state, target_id)
	if locality.is_empty() or resident.is_empty() or not _civil_source_valid(state): return {}
	var reason := "available"
	if not SkeletonGameState.can_act(state) or SkeletonGameState.is_run_terminal(state): reason = "cannot_act"
	for key: String in ["same_floor", "visible", "focused", "in_range", "reachable"]:
		if not locality.get(key, false): reason = key
	if locality["player_cell"] == locality["target_cell"]: reason = "occupied_start"
	if _resident_unconscious(target_id): reason = "unconscious"
	var binding := _civilian_scene_binding(locality)
	var cell: Vector2i = resident["cell"]
	return {"target_id": target_id, "display_name": String(SkeletonBattleLog.QINGHE_TOWN_TEXT[resident["name_key"]]),
		"environment_key": QingheTownLayout.environment_key(_site_id, _floor_id),
		"encounter_id": LocalCivilianSourceV2.ENCOUNTER_ID, "visible": locality["visible"],
		"same_floor": locality["same_floor"], "reachable": locality["reachable"], "protected": false,
		"allowed": reason == "available", "reason": reason,
		"binding": StateHash.of({"source_admission_id": LocalCivilianSourceV2.SOURCE_ADMISSION_ID,
			"pre_state_hash": StateHash.of(state), "scene_binding": binding, "resident_source_cell": [cell.x, cell.y]})}


func _civilian_scene_binding(locality: Dictionary) -> Dictionary:
	var cell: Vector2i = locality["player_cell"]
	return {"schema_version": 2, "target_id": String(locality["target_id"]),
		"site_id": String(locality["site"]), "floor_id": String(locality["floor"]),
		"player_source_cell": [cell.x, cell.y]}


## Read only: actual second activation, same live binding, then integer bookmark.
## The confirmation modal deliberately stays open until Main has saved admission.
func civilian_act_handoff(target_id: String, binding: String) -> Dictionary:
	var dto := _civilian_violent_target_dto(target_id)
	if dto.is_empty() or not bool(dto.get("allowed", false)) \
			or dto["binding"] != binding or not has_pending_violent_intent(target_id, binding) \
			or not _transition in ["none", "door_in", "door_out", "stairs_up", "stairs_down"]:
		return {"ok": false, "diagnostic": "现场冲突来源或确认已失效"}
	var locality := violent_locality(target_id)
	if locality.is_empty():
		return {"ok": false, "diagnostic": "现场位置已失效"}
	var milli := [roundi(_player.x * 1000.0), roundi(_player.y * 1000.0)]
	if QingheTownLayout.pixel_cell(Vector2(float(milli[0]) / 1000.0, float(milli[1]) / 1000.0)) \
			!= locality["player_cell"]:
		return {"ok": false, "diagnostic": "位置落在精度边界，请稍移一步后重试"}
	return {"ok": true, "scene_binding": _civilian_scene_binding(locality),
		"return_context": {"schema_version": 1, "screen": "town", "tile_id": QingheTownLayout.TILE_ID,
			"site_id": _site_id, "floor_id": _floor_id,
			"player_position_milli": milli,
			"transition": _transition, "facing_row": _facing_row}}


func begin_civilian_act_handoff(target_id: String = CIVILIAN_TARGET_ID) -> void:
	if _civilian_act_active:
		return
	_civilian_target_id = target_id
	var npc := _projected_npc(target_id)
	_civilian_player_offset = _player - QingheTownLayout.cell_center(QingheTownLayout.pixel_cell(_player))
	_civilian_resident_offset = _civil_npc_visual_position(npc) - QingheTownLayout.npc_position(npc) \
		if not npc.is_empty() else Vector2.ZERO
	_clear_violent_arm()
	set_civil_time_hold(true)
	_civilian_act_active = true
	_civilian_hud_was_visible = _hud_layer.visible
	_hud_layer.hide()
	var owner := get_viewport().gui_get_focus_owner()
	if owner != null and is_ancestor_of(owner):
		owner.release_focus()
	_sync_sihai_model_view()
	queue_redraw()


## Validated read-only local pose, including held menus and pending conflict.
## Main decides whether and when it belongs in a durable world transaction.
func current_civilian_act_bookmark() -> Dictionary:
	var local := QingheTownLayout.validated_local_context(_site_id, _floor_id, _player, _transition)
	if not bool(local.get("valid", false)) or _facing_row < 0 or _facing_row > 3:
		return {}
	var milli := [roundi(_player.x * 1000.0), roundi(_player.y * 1000.0)]
	var rounded := Vector2(float(milli[0]) / 1000.0, float(milli[1]) / 1000.0)
	if not bool(QingheTownLayout.validated_local_context(_site_id, _floor_id, rounded, _transition).get("valid", false)):
		return {}
	return {"schema_version": 1, "screen": "town", "tile_id": QingheTownLayout.TILE_ID,
		"site_id": _site_id, "floor_id": _floor_id, "player_position_milli": milli,
		"transition": _transition, "facing_row": _facing_row}


## Restore presentation only. Cold Main validates the persisted source separately.
## No live-action gate: pending saves intentionally hold Town input during restore.
func restore_civilian_act_bookmark(bookmark: Dictionary) -> bool:
	var keys := ["schema_version", "screen", "tile_id", "site_id", "floor_id",
		"player_position_milli", "transition", "facing_row"]
	if bookmark.size() != keys.size() or not bookmark.has_all(keys) \
			or typeof(bookmark["schema_version"]) != TYPE_INT or bookmark["schema_version"] != 1 \
			or bookmark["screen"] != "town" or bookmark["tile_id"] != QingheTownLayout.TILE_ID \
			or typeof(bookmark["transition"]) != TYPE_STRING \
			or typeof(bookmark["facing_row"]) != TYPE_INT or int(bookmark["facing_row"]) < 0 \
			or int(bookmark["facing_row"]) > 3 or not bookmark["player_position_milli"] is Array:
		return false
	for key: String in ["screen", "tile_id", "site_id", "floor_id"]:
		if typeof(bookmark[key]) != TYPE_STRING:
			return false
	var milli: Array = bookmark["player_position_milli"]
	if milli.size() != 2 or typeof(milli[0]) != TYPE_INT or typeof(milli[1]) != TYPE_INT \
			or milli[0] < 0 or milli[1] < 0 or milli[0] >= int(MAP_SIZE.x * 1000) \
			or milli[1] >= int(MAP_SIZE.y * 1000) or not _context_targets_town(_context):
		return false
	var point := Vector2(float(milli[0]) / 1000.0, float(milli[1]) / 1000.0)
	var local := QingheTownLayout.validated_local_context(String(bookmark["site_id"]),
		String(bookmark["floor_id"]), point, String(bookmark["transition"]))
	if not bool(local.get("valid", false)):
		return false
	_site_id = String(bookmark["site_id"])
	_floor_id = String(bookmark["floor_id"])
	_player = point
	_transition = String(bookmark["transition"])
	_facing_row = int(bookmark["facing_row"])
	_clear_run_input()
	_settle_movement_presentation()
	_sync_location_projection()
	_sync_camera()
	_update_actions()
	queue_redraw()
	return true


func set_local_battle_presentation(active: bool) -> void:
	visible = not active
	_sync_sihai_model_view()


func end_civilian_act_handoff(return_bookmark: Dictionary = {}) -> bool:
	_civilian_actor_projection.clear()
	_civilian_scene_geometry.clear()
	_civilian_prepared_skills.clear()
	_civilian_board_terrain.clear()
	_civilian_projectile_projection.clear()
	if not return_bookmark.is_empty() and not restore_civilian_act_bookmark(return_bookmark):
		push_error("Civilian committed return bookmark cannot restore; Town remains held")
		return false
	_civilian_act_active = false
	show()
	_violent_pending = false
	set_civil_time_hold(false)
	_hud_layer.visible = _civilian_hud_was_visible
	_sync_sihai_model_view()
	queue_redraw()
	return true


## A detached presentation projection: Town's original pixels, facing and camera
## remain untouched, while its existing painter replaces these two identities.
func present_civilian_act(geometry: Dictionary, battle: Dictionary, projectile_facts: Array = []) -> bool:
	if not _civilian_act_active or not _civil_time_held \
			or geometry.get("site_id", "") != QingheTownLayout.EAST_TEAHOUSE_ID \
			or geometry.get("floor_id", "") != QingheTownLayout.FLOOR_1 \
			or geometry.get("source_bounds", []) != [46, 4, 15, 15] \
			or battle.get("scenario_id", "") != CIVILIAN_SCENARIO_ID:
		return false
	var actors: Dictionary = battle.get("actors", {})
	var board: Dictionary = battle.get("board", {})
	if not actors.has_all(["player", "a_he"]) or board.get("width", 0) != 15 or board.get("height", 0) != 15:
		return false
	for fact: Variant in projectile_facts:
		if not fact is Dictionary or not fact.get("cell") is Array or fact["cell"].size() != 2 \
				or typeof(fact["cell"][0]) != TYPE_INT or typeof(fact["cell"][1]) != TYPE_INT \
				or fact.get("side") not in ["player", "enemy"] \
				or typeof(fact.get("facing_x")) != TYPE_INT or typeof(fact.get("facing_y")) != TYPE_INT \
				or absi(fact["facing_x"]) + absi(fact["facing_y"]) != 1:
			return false
	_civilian_scene_geometry = geometry.duplicate(true)
	_civilian_actor_projection = {"player": actors["player"].duplicate(true), "a_he": actors["a_he"].duplicate(true)}
	_civilian_board_terrain = board["terrain"].duplicate(true)
	_civilian_projectile_projection.clear()
	for fact: Dictionary in projectile_facts:
		_civilian_projectile_projection.append(fact.duplicate(true))
	_civilian_prepared_skills.clear()
	var deck: Dictionary = actors["player"]["deck_state"]
	var prepared: Array = deck.get("prepared", [])
	for index in range(mini(3, prepared.size())):
		_civilian_prepared_skills.append(String(deck["skill_by_instance"].get(String(prepared[index]), "")))
	_civilian_visual_tick = int(battle.get("spatial_tick", battle.get("combat_tick", 0)))
	queue_redraw()
	return true


func _civilian_actor_position(actor_id: String) -> Vector2:
	var actor: Dictionary = _civilian_actor_projection[actor_id]
	var cell := Vector2(float(actor["cell_x"]), float(actor["cell_y"]))
	if bool(actor.get("is_moving", false)):
		var start := int(actor["move_start_tick"])
		var finish := int(actor["move_finish_tick"])
		var progress := clampf(float(_civilian_visual_tick - start) / maxf(1.0, float(finish - start)), 0.0, 1.0)
		cell = Vector2(actor["move_from_x"], actor["move_from_y"]).lerp(
			Vector2(actor["move_to_x"], actor["move_to_y"]), progress)
	var origin: Array = _civilian_scene_geometry["origin"]
	var offset := _civilian_player_offset if actor_id == "player" else _civilian_resident_offset
	return (cell + Vector2(origin[0], origin[1])) * QingheTownLayout.CELL_SIZE + Vector2.ONE * 8.0 + offset


func _civilian_actor_facing(actor_id: String) -> int:
	var actor: Dictionary = _civilian_actor_projection[actor_id]
	var dx := int(actor["facing_x"])
	var dy := int(actor["facing_y"])
	if bool(actor.get("is_moving", false)):
		dx = int(actor["move_to_x"]) - int(actor["move_from_x"])
		dy = int(actor["move_to_y"]) - int(actor["move_from_y"])
	return 2 if dx > 0 else 1 if dx < 0 else 3 if dy < 0 else 0


func _draw_civilian_grid() -> void:
	if _civilian_actor_projection.is_empty():
		return
	var origin: Array = _civilian_scene_geometry["origin"]
	var rows: Array = _civilian_scene_geometry["terrain"]
	for y in range(rows.size()):
		for x in range(String(rows[y]).length()):
			if String(rows[y]).substr(x, 1) == ".":
				draw_rect(QingheTownLayout.cell_rect(Vector2i(origin[0] + x, origin[1] + y)),
					Color(0.83, 0.74, 0.5, 0.18), false, 1.0)


func _civilian_open_cell(cell: Vector2i) -> bool:
	return cell.y >= 0 and cell.y < _civilian_board_terrain.size() and cell.x >= 0 \
		and cell.x < String(_civilian_board_terrain[cell.y]).length() \
		and String(_civilian_board_terrain[cell.y]).substr(cell.x, 1) != "#"


func _civilian_cell_center(cell: Vector2i) -> Vector2:
	var origin: Array = _civilian_scene_geometry["origin"]
	return QingheTownLayout.cell_center(cell + Vector2i(origin[0], origin[1]))


## Intent footprint only. Actual contacts, misses and damage remain kernel facts.
func _draw_civilian_action_intents() -> void:
	for actor_id: String in _civilian_actor_projection:
		var actor: Dictionary = _civilian_actor_projection[actor_id]
		var phase := String(actor.get("action_phase", ""))
		if bool(actor.get("is_downed", false)) or bool(actor.get("is_escaped", false)) \
				or phase not in ["windup", "active"]:
			continue
		var shape := String(actor.get("action_shape", ""))
		var source := Vector2i(int(actor["cell_x"]), int(actor["cell_y"]))
		var facing := Vector2i(int(actor.get("action_facing_x", 0)), int(actor.get("action_facing_y", 0)))
		var cells: Array[Vector2i] = []
		if shape == "adjacent_all":
			for direction: Vector2i in [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]:
				if _civilian_open_cell(source + direction): cells.append(source + direction)
		elif shape in ["single_adjacent", "line_projectile"] and absi(facing.x) + absi(facing.y) == 1:
			var reach := 1 if shape == "single_adjacent" else clampi(int(actor.get("action_range", 0)), 0, 15)
			for distance in range(1, reach + 1):
				var cell := source + facing * distance
				if not _civilian_open_cell(cell): break
				cells.append(cell)
		var color := Color("#e9d5a0") if actor_id == "player" else Color("#d87860")
		for cell: Vector2i in cells:
			var rect := Rect2(_civilian_cell_center(cell) - Vector2.ONE * 6.0, Vector2.ONE * 12.0)
			draw_rect(rect, Color(color, 0.12 if phase == "windup" else 0.22))
			draw_rect(rect, Color(color, 0.40 if phase == "windup" else 0.64), false, 1.0)


func _draw_civilian_projectiles() -> void:
	for fact: Dictionary in _civilian_projectile_projection:
		var cell := Vector2i(fact["cell"][0], fact["cell"][1])
		if not _civilian_open_cell(cell): continue
		var center := _civilian_cell_center(cell)
		var heading := Vector2(fact["facing_x"], fact["facing_y"])
		var normal := Vector2(-heading.y, heading.x)
		var color := Color("#f6e8bc") if fact["side"] == "player" else Color("#d87156")
		draw_line(center - heading * 4.0, center + heading * 4.0, color, 1.5)
		draw_colored_polygon(PackedVector2Array([center + heading * 4.0,
			center + heading + normal * 2.0, center + heading - normal * 2.0]), color)


func _draw_civilian_vitals(actor_id: String, feet: Vector2) -> void:
	if not _civilian_actor_projection.has(actor_id):
		return
	var actor: Dictionary = _civilian_actor_projection[actor_id]
	var stats: Dictionary = actor["stats"]
	var fraction := clampf(float(stats["hp"]) / maxf(1.0, float(stats["hp_max"])), 0.0, 1.0)
	var bar := Rect2(feet + Vector2(-15, -48), Vector2(30, 3))
	draw_rect(bar, Color("#1c2428"))
	draw_rect(Rect2(bar.position, Vector2(30.0 * fraction, 3)), Color("#8fbd80") if actor_id == "player" else Color("#d4a27b"))
	var phase := String(actor.get("action_phase", "idle"))
	var copy := {"windup": "起手", "active": "出招", "recovery": "收招"}.get(phase, "") as String
	if not copy.is_empty():
		draw_string(FONT, feet + Vector2(-12, -52), copy, HORIZONTAL_ALIGNMENT_LEFT, -1, 10, Color("#f5df9b"))
	if actor_id == "player":
		for index in range(_civilian_prepared_skills.size()):
			var icon: Texture2D = CIVILIAN_TECHNIQUE_ICONS.get(_civilian_prepared_skills[index], null)
			if icon == null:
				continue
			var rect := Rect2(feet + Vector2(-19 + index * 13, -83), Vector2(12, 12))
			draw_rect(rect.grow(1.0), Color("#1a211d"))
			draw_texture_rect(icon, rect, false)
			draw_rect(rect.grow(1.0), Color("#efd184") if index == 0 else Color("#8a8270"), false, 1.0)


func _violent_button_copy(dto: Dictionary, armed: bool) -> String:
	if _uses_civilian_target(String(dto.get("target_id", _near_actor_id))):
		if dto.get("reason", "") == "occupied_start": return "请先移开一格"
		if dto.get("reason", "") == "unconscious": return "昏迷中"
		return "确认进入冲突（再按一次）" if armed else "进入现场冲突"
	return String(SkeletonBattleLog.QINGHE_TOWN_TEXT["resident_violent_confirm_named"]) \
		% String(dto.get("display_name", "")) if armed else String(SkeletonBattleLog.QINGHE_TOWN_TEXT["resident_violent_button"])


func _violent_warning(dto: Dictionary) -> String:
	if _uses_civilian_target(String(dto.get("target_id", ""))):
		return "与%s进入现场冲突。你首次获准攻击即记罪，落空也算。出手前可退出，之后须逃离或结束。再按确认。" % String(dto["display_name"])
	return String(SkeletonBattleLog.QINGHE_TOWN_TEXT["resident_violent_armed_named"]) % String(dto["display_name"])


func _violent_context_available() -> bool:
	var dto := violent_target_dto(_near_actor_id)
	return dto.size() == QingheTownLayout.VIOLENT_TARGET_DTO_KEYS.size() \
		and bool(dto.get("allowed", false))


## First press arms only. Second press emits the bounded target+binding intent
## exactly once and latches until Main either routes away or explicitly releases
## a rejected/failed-save attempt.
func _on_violent() -> void:
	if _violent == null or _violent.disabled or _violent_pending \
			or not _violent.is_visible_in_tree() \
			or not get_viewport().get_visible_rect().encloses(_violent.get_global_rect()) \
			or not _violent_context_available() or not _action_layer_allowed(_violent):
		return
	var dto := violent_target_dto(_near_actor_id)
	var binding := String(dto.get("binding", ""))
	if binding.is_empty():
		return
	if _violent_armed_binding.is_empty():
		_violent_armed_binding = binding
		_violent.text = _violent_button_copy(dto, true)
		_notice = _violent_warning(dto)
		_hint.text = _notice
		_dialogue.text = _notice
		_open_detail(_violent, _context_detail_facts(_violent))
		return
	if _violent_armed_binding != binding:
		_clear_violent_arm()
		return
	var warning := _violent_warning(dto)
	var warning_scroll := _detail_text.get_parent() as ScrollContainer
	if _detail_action != _violent or not _detail.is_visible_in_tree() \
			or not _detail_text.is_visible_in_tree() or not _detail_text.text.contains(warning) \
			or warning_scroll == null or not warning_scroll.is_visible_in_tree() \
			or not warning_scroll.get_global_rect().encloses(_detail_text.get_global_rect()) \
			or not get_viewport().get_visible_rect().encloses(_detail_panel.get_global_rect()):
		_clear_violent_arm()
		return
	_violent_pending = true
	_violent.disabled = true
	violent_requested.emit(String(dto["target_id"]), binding)


## Main consumes this read-only view only after rebuilding all live authority.
## Pending is set solely by the real second activation immediately before emit.
func has_pending_violent_intent(target_id: String, binding: String) -> bool:
	if target_id.is_empty() or binding.is_empty() or not _violent_pending \
			or _violent_armed_binding != binding or _near_actor_id != target_id:
		return false
	var dto := violent_target_dto(target_id)
	return dto.size() == QingheTownLayout.VIOLENT_TARGET_DTO_KEYS.size() \
		and String(dto.get("target_id", "")) == target_id \
		and String(dto.get("binding", "")) == binding \
		and bool(dto.get("allowed", false))


func release_violent_intent() -> void:
	_violent_pending = false
	_clear_violent_arm()
	if _violent != null:
		_violent.disabled = not _violent_context_available()


func _clear_violent_arm() -> void:
	if _detail_action == _violent and _detail != null and _detail.visible:
		_dismiss_detail(false, false)
	_violent_armed_binding = ""
	if _violent != null:
		_violent.text = _violent_button_copy({}, false)

## Facts are supplied by the owning World plan. This view only binds them to
## the genuinely nearby resident/service; opening Journey does not recruit him.
func set_lu_qing_companion_context(facts: Dictionary) -> void:
	_lu_companion_context = facts.duplicate(true)
	_lu_service_pending = false
	if is_node_ready(): _update_actions()


func lu_qing_companion_context() -> Dictionary:
	return _lu_companion_context.duplicate(true)


func _refresh_lu_qing_actions() -> void:
	if _lu_depart == null or _lu_rest == null: return
	var nearby := _near_kind == "talk" and _near_actor_id == "npc.qinghe.lu_qing"
	_lu_depart.visible = nearby and not _lu_companion_context.is_empty()
	_lu_depart.disabled = _lu_service_pending or not bool(_lu_companion_context.get("eligible", false))
	_lu_depart.tooltip_text = String(_lu_companion_context.get("diagnostic", ""))
	_lu_service_hint.visible = _lu_depart.visible or (not _lu_companion_context.is_empty() and _housing_rest_zone_near())
	_lu_service_hint.text = String(_lu_companion_context.get("diagnostic", "")) if nearby and _lu_depart.disabled \
		else "南乡→南泽→山台→乱葬岗 · 带足干粮" if nearby else String(_lu_companion_context.get("rest_diagnostic", ""))
	_lu_rest.visible = not _lu_companion_context.is_empty() and _housing_rest_zone_near()
	_lu_rest.disabled = _lu_service_pending or not bool(_lu_companion_context.get("rest_eligible", false))
	_lu_rest.text = "陆青休整 · %d钱" % int(_lu_companion_context.get("rest_coin_cost", 0))
	_lu_rest.tooltip_text = String(_lu_companion_context.get("rest_diagnostic", "")) if _lu_rest.disabled \
		else "%d分钟 · 至多恢复%d血" % [int(_lu_companion_context.get("rest_minutes", 0)), int(_lu_companion_context.get("rest_hp_gain", 0))]


func _on_lu_qing_departure() -> void:
	if _lu_depart == null or _lu_depart.disabled or not _action_layer_allowed(_lu_depart) \
			or _near_kind != "talk" or _near_actor_id != "npc.qinghe.lu_qing": return
	var locality := violent_locality("npc.qinghe.lu_qing")
	if not locality.get("visible", false) or not locality.get("same_floor", false) \
			or not locality.get("in_range", false) or not locality.get("reachable", false): return
	var npc := _projected_npc("npc.qinghe.lu_qing")
	if npc.is_empty(): return
	var cell: Vector2i = npc["cell"]
	var address := {"site_id": String(npc["site_id"]), "floor_id": String(npc["floor_id"]), "cell": [cell.x, cell.y]}
	_lu_service_pending = true
	_lu_depart.disabled = true
	lu_qing_departure_requested.emit(address)


func _on_lu_qing_rest() -> void:
	if _lu_rest == null or _lu_rest.disabled or not _action_layer_allowed(_lu_rest) \
			or not _housing_rest_zone_near(): return
	_lu_service_pending = true
	_lu_rest.disabled = true
	lu_qing_rest_requested.emit()


func _on_talk() -> void:
	if not _projection_allowed() or _near_kind != "talk" or not _action_layer_allowed(_talk) \
			or _resident_unconscious(_near_actor_id):
		return
	_clear_violent_arm()
	for npc in _visible_npcs():
		if String(npc["id"]) == _near_actor_id:
			if _near_actor_id == "npc.qinghe.lin_wan":
				_recovery_open = true
			_notice = String(SkeletonBattleLog.QINGHE_TOWN_TEXT[npc["talk_key"]])
			_hint.text = _notice
			_dialogue.text = _notice
			_refresh_recovery()
			_style_context_actions()
			if _near_actor_id == "npc.qinghe.lin_wan":
				_hint.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["hint_recovery_ready"]
			_layout_interaction_sheet()
			if not _recovery_panel.visible:
				_open_detail(null, _context_detail_facts())
			queue_redraw()
			return


func _on_a_he_tea() -> void:
	if _tea == null or _tea.disabled or not a_he_tea_context_allowed():
		return
	_clear_violent_arm()
	_tea.disabled = true
	a_he_tea_requested.emit()


func a_he_tea_context_allowed() -> bool:
	var state_v: Variant = _context.get("state", null)
	return _live_action_allowed() and _near_kind == "talk" \
		and _near_actor_id == "npc.qinghe.a_he" \
		and not _resident_unconscious("npc.qinghe.a_he") \
		and String(_nearest_visible_npc().get("id", "")) == "npc.qinghe.a_he" \
		and state_v is Dictionary and not SkeletonGameState.is_run_terminal(state_v as Dictionary) \
		and typeof(_context.get("a_he_tea_available", false)) == TYPE_BOOL \
		and _context.get("a_he_tea_available", false) == true


func _wardrobe_context_allowed() -> bool:
	if not _projection_allowed() or _near_kind != "talk" \
			or _near_actor_id != "npc.qinghe.liu_yunniang" \
			or _resident_unconscious("npc.qinghe.liu_yunniang") \
			or _site_id != "qinghe.yunshang_cloth" or _floor_id != QingheTownLayout.FLOOR_1:
		return false
	var nearest := _nearest_visible_npc()
	if String(nearest.get("id", "")) != "npc.qinghe.liu_yunniang":
		return false
	var state_v: Variant = _context.get("state", null)
	return state_v is Dictionary and not SkeletonGameState.is_run_terminal(state_v as Dictionary)


func _on_wardrobe() -> void:
	if not is_visible_in_tree() or is_queued_for_deletion() \
			or _journal == null or _journal.visible \
			or _wardrobe == null or _wardrobe.disabled or not _wardrobe_context_allowed() \
			or not _action_layer_allowed(_wardrobe):
		return
	if _build_workspace_ready():
		_request_build_workspace(_wardrobe)
		return
	_open_journal(_wardrobe)
	if _journal.visible:
		_journal.open_equipment_page()


## Main calls this again at intent time. It rechecks the live screen projection,
## exact site/floor and the authored bed zone; the screen supplies no price/heal data.
func housing_rest_context_allowed() -> bool:
	if _journal == null or (_journal.visible and not _journal_rest_dispatch):
		return false
	return _housing_rest_locality_allowed()


func _housing_rest_locality_allowed() -> bool:
	if not _live_action_allowed():
		return false
	if not _projection_allowed() or _near_kind != "housing_rest" or not _housing_rest_zone_near():
		return false
	var state_v: Variant = _context.get("state", null)
	var available_v: Variant = _context.get("qinghe_inn_rest_available", false)
	return state_v is Dictionary and not SkeletonGameState.is_run_terminal(state_v as Dictionary) \
		and typeof(available_v) == TYPE_BOOL and available_v == true


func _housing_rest_zone_near() -> bool:
	return _site_id == QingheTownLayout.SIHAI_INN_ID \
		and _floor_id == QingheTownLayout.FLOOR_2 \
		and QingheTownLayout.sihai_inn_rest_zone().has_point(_player)


var _journal_rest_dispatch := false


func _on_journal_tea() -> void:
	if _journal == null or not _journal.take_living_intent("tea"):
		return
	_on_a_he_tea()
	_journal.setup(_journal_context())


func _on_journal_inn_rest() -> void:
	if _journal == null or not _journal.take_living_intent("rest"):
		return
	_journal_rest_dispatch = true
	_on_qinghe_inn_rest()
	_journal_rest_dispatch = false
	# Also release the Journal latch if stale live locality rejected the request.
	_journal.setup(_journal_context())


func _live_action_allowed() -> bool:
	return is_inside_tree() and is_visible_in_tree() and not is_queued_for_deletion() \
		and _projection_allowed() and not _civil_time_held \
		and (_sihai_inspector == null or not _sihai_inspector.visible)


func civil_sleep_context_allowed() -> bool:
	return _live_action_allowed() and _housing_rest_zone_near() \
		and _near_kind == "housing_rest" and bool(_context.get("civil_sleep_available", false)) \
		and (_journal == null or not _journal.visible)


func _on_civil_sleep() -> void:
	if _civil_sleep == null or _civil_sleep.disabled or not civil_sleep_context_allowed():
		return
	_civil_sleep.disabled = true
	qinghe_civil_sleep_requested.emit()


func _on_qinghe_inn_rest() -> void:
	if _housing_rest == null or _housing_rest.disabled or _housing_rest_pending \
			or not housing_rest_context_allowed():
		return
	_housing_rest_pending = true
	_housing_rest.disabled = true
	qinghe_inn_rest_requested.emit()

func set_context(context: Dictionary) -> void:
	_dismiss_detail(true, false)
	_context = context.duplicate(true)
	if _rival != null:
		_rival.disabled = false
	_settle_movement_presentation()
	_recovery_pending = false
	_housing_rest_pending = false
	_disturb_pending = false
	_violent_pending = false
	_violent_armed_binding = ""
	_scavenge_receipt = String(context.get("scavenge_receipt", ""))
	_tea_receipt = String(context.get("a_he_tea_receipt", ""))
	_housing_rest_receipt = String(context.get("qinghe_inn_rest_receipt", ""))
	var disturb_v: Variant = context.get("qinghe_disturb_receipt", {})
	_disturb_receipt = (disturb_v as Dictionary).duplicate(true) if disturb_v is Dictionary else {}
	var violent_v: Variant = context.get("qinghe_resident_violence_receipt", {})
	_violent_receipt = (violent_v as Dictionary).duplicate(true) if violent_v is Dictionary else {}
	if not _context_targets_town(_context):
		_reset_projection_from_context()
		_clear_projection_ui()
		_sync_sihai_model_view()
		queue_redraw()
		return
	if _location_projection.is_empty():
		_location_projection = (_context["location_projection"] as Dictionary).duplicate(true)
	if _hud_layer != null:
		_hud_layer.visible = true
	_sync_location_projection()
	_update_actions()
	if _journal != null:
		_journal.setup(_journal_context())
	queue_redraw()


func _open_journal(return_focus: Control = null) -> void:
	_clear_run_input()
	_clear_violent_arm()
	if _journal == null or not _live_action_allowed():
		return
	if _detail != null and _detail.visible:
		return
	_settle_movement_presentation()
	var owner := get_viewport().gui_get_focus_owner()
	_journal_focus_return = return_focus if return_focus != null else (owner if owner is Control else _journal_button)
	_journal.setup(_journal_context())
	_journal.visible = true
	_sync_modal_controls()
	_journal.focus_first()


func _open_journal_from_button() -> void:
	_open_journal(_journal_button)


func _close_journal() -> void:
	if _journal == null:
		return
	_hide_journal_controls()
	_sync_modal_controls()
	if _journal_focus_return != null and is_instance_valid(_journal_focus_return) \
			and _journal_focus_return.visible and _journal_focus_return.focus_mode != Control.FOCUS_NONE:
		_journal_focus_return.grab_focus()
	else:
		_menu.grab_focus()


func _build_workspace_ready() -> bool:
	return typeof(_context.get("build_workspace_ready", false)) == TYPE_BOOL \
		and _context.get("build_workspace_ready", false) == true


func build_workspace_context_allowed() -> bool:
	var top := _top_modal()
	return _build_workspace_ready() and _live_action_allowed() and not _build_workspace_open \
		and (top == null or top == _journal)


func _request_build_workspace(opener: Control) -> void:
	if not build_workspace_context_allowed():
		return
	_build_workspace_opener = opener
	_clear_run_input()
	_settle_movement_presentation()
	build_workspace_requested.emit()


func _on_journal_build_workspace_requested() -> void:
	if _journal != null and _journal.is_visible_in_tree():
		_request_build_workspace(get_viewport().gui_get_focus_owner())


## Main owns the OR of civil holds; this method owns only modal/focus visibility.
func set_build_workspace_open(open: bool, modal: Control = null) -> void:
	if open == _build_workspace_open:
		return
	_build_workspace_open = open
	_build_workspace_modal = modal if open else null
	if open:
		_dismiss_sihai_inspector(false)
		_build_journal_suspended = _journal != null and _journal.visible
		if _build_journal_suspended:
			_build_journal_focus_key = _journal.page_focus_key()
			_hide_journal_controls()
	else:
		_sync_modal_controls()
		if _build_journal_suspended and _journal != null:
			_journal.visible = true
			_journal.setup(_journal_context())
			_journal.call_deferred("restore_page_focus", _build_journal_focus_key)
		_build_journal_focus_key = ""
		_build_journal_suspended = false
	_sync_modal_controls()
	if not open:
		if is_instance_valid(_build_workspace_opener) and _build_workspace_opener.is_visible_in_tree() \
				and _build_workspace_opener.focus_mode != Control.FOCUS_NONE:
			_build_workspace_opener.grab_focus()
		elif _journal != null and _journal.visible:
			_journal.focus_first()
		_build_workspace_opener = null


func _forward_rich_market_requested(request: Dictionary) -> void:
	var row_id := String(request.get("row_id", ""))
	if _journal == null or not _journal.take_living_intent("rich_market:" + row_id):
		return
	if _build_workspace_ready() and market_context_allowed():
		rich_market_requested.emit(request.duplicate(true))
	else:
		_journal.setup(_journal_context())


func _forward_equip_requested(item_id: String) -> void:
	if _live_action_allowed() and _journal != null and _journal.is_visible_in_tree():
		equip_requested.emit(item_id)


func _forward_unequip_requested(slot: String) -> void:
	if _live_action_allowed() and _journal != null and _journal.is_visible_in_tree():
		unequip_requested.emit(slot)


func _forward_consume_requested(item_id: String) -> void:
	if _live_action_allowed() and _journal != null and _journal.is_visible_in_tree():
		consume_requested.emit(item_id)


func _forward_market_requested(side: String, item_id: String) -> void:
	if _journal == null or not _journal.take_living_intent("market:%s:%s" % [side, item_id]):
		return
	if market_context_allowed() and side in [SkeletonMarket.SIDE_BUY, SkeletonMarket.SIDE_SELL] \
			and not item_id.is_empty():
		market_requested.emit(side, item_id)
	_journal.setup(_journal_context())


func _on_journal_town_exit() -> void:
	if _journal == null or not _journal.take_living_intent("exit"):
		return
	if town_exit_context_allowed():
		_commit_town_exit()
	if _live_action_allowed():
		_journal.setup(_journal_context())


# Both the eligible site button and a synchronously consumed Journal intent
# reach this locality-checked commit; opening a modal is not itself permission.
func _commit_town_exit() -> void:
	if not town_exit_context_allowed() or _site_action == null \
			or _site_action.is_queued_for_deletion() or _site_action.disabled:
		return
	var projected := _town_exit_projection(_near_actor_id)
	_site_action.disabled = true
	town_exit_requested.emit(String(projected["exit_id"]), String(projected["target_id"]), String(projected["binding"]))


func town_exit_context_allowed() -> bool:
	if not _live_action_allowed() or _near_kind != "town_exit" \
			or _site_id != QingheTownLayout.SITE_STREET \
			or _floor_id != QingheTownLayout.FLOOR_EXTERIOR \
			or String(QingheTownLayout.declared_exit_near(_player).get("id", "")) != _near_actor_id:
		return false
	var projected := _town_exit_projection(_near_actor_id)
	return not projected.is_empty() and bool((projected["offer"] as Dictionary)["allowed"]) \
		and not bool((projected["offer"] as Dictionary)["terminal_on_arrival"])


func _journal_context() -> Dictionary:
	var projected := _context.duplicate(true)
	var living_v: Variant = projected.get("living", null)
	var living: Dictionary = (living_v as Dictionary).duplicate(true) \
		if living_v is Dictionary else {}
	living["locality"] = {
		"market": market_context_allowed(),
		"tea": a_he_tea_context_allowed(),
		"rest": _housing_rest_locality_allowed(),
		"exit": town_exit_context_allowed(),
	}
	projected["living"] = living
	return projected


func _hide_journal_controls() -> void:
	if _journal == null:
		return
	var owner := get_viewport().gui_get_focus_owner()
	if owner != null and _journal.is_ancestor_of(owner):
		owner.release_focus()
	_journal.visible = false
	_sync_modal_controls()


func _on_menu() -> void:
	if _live_action_allowed() and _top_modal() == null:
		_clear_run_input()
		_settle_movement_presentation()
		navigate_requested.emit(SkeletonScreen.MENU)


func _on_atlas() -> void:
	if _live_action_allowed() and _top_modal() == null:
		_clear_run_input()
		_settle_movement_presentation()
		navigate_requested.emit(SkeletonScreen.WORLD)

func _draw() -> void:
	if _sihai_model_active and _sihai_model_view != null:
		var model := _sihai_model_view.inspection_snapshot()
		if bool(model["enabled"]) and bool(model["model_loaded"]):
			return
	var snapshot := _build_visual_snapshot()
	if not bool(snapshot["town_context_valid"]):
		return
	var floor_id := String(snapshot["floor_id"])
	var exterior := floor_id == QingheTownLayout.FLOOR_EXTERIOR
	draw_texture(QingheTownArt.ground_texture(), Vector2.ZERO)
	QingheTownArt.draw_perimeter(self)
	# Painter's order: every drawable sorts by the world y of its ground contact.
	var drawables: Array = QingheTownArt.scenery_drawables()
	var building_states := snapshot.get("buildings", []) as Array
	var entered: Dictionary = {}
	for index in range(QingheTownLayout.BUILDINGS.size()):
		var entry: Dictionary = QingheTownLayout.BUILDINGS[index]
		var projected: Dictionary = building_states[index] if index < building_states.size() 			and building_states[index] is Dictionary else {}
		if bool(projected.get("roof_hidden", false)):
			entered = entry
			continue
		drawables.append({"sort_y": QingheTownLayout.building_rect(entry).end.y - 1.0, "building": entry})
	var player := snapshot["player"] as Dictionary
	if _civilian_actor_projection.has("player"):
		player = player.duplicate(true)
		player["position"] = _civilian_actor_position("player")
		player["facing_row"] = _civilian_actor_facing("player")
		var actor: Dictionary = _civilian_actor_projection["player"]
		var elapsed := maxi(0, _civilian_visual_tick - int(actor.get("move_start_tick", 0)))
		player["frame"] = 1 + posmod(int(float(elapsed) / 6.0), 2) if bool(actor.get("is_moving", false)) else 0
	var player_sheet: Texture2D = PLAYER_SHEET if _civilian_actor_projection.has("player") else _player_pose_sheet()
	var player_position := Vector2(player["position"])
	if exterior:
		drawables.append({"sort_y": MARKET_POS.y - 10.0, "market": true})
		for actor in QingheTownLayout.EXTERIOR_AMBIENT:
			drawables.append({"sort_y": QingheTownLayout.cell_center(actor["cell"]).y, "actor": {
				"art_kind": String(actor["art_kind"]), "pos": QingheTownLayout.cell_center(actor["cell"]),
				"column": int(actor["art_column"])}})
		drawables.append({"sort_y": Vector2(RIVAL["pos"]).y, "actor": {
			"art_kind": "rival", "pos": Vector2(RIVAL["pos"]), "column": 0}})
		for npc in _visible_npcs():
			drawables.append({"sort_y": _civil_npc_visual_position(npc).y, "civil_npc": npc})
	if entered.is_empty():
		drawables.append({"sort_y": player_position.y, "player": player})
	drawables.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return float(a["sort_y"]) < float(b["sort_y"]))
	for item in drawables:
		if item.has("scenery"):
			QingheTownArt.draw_scenery(self, item["scenery"])
		elif item.has("market"):
			QingheTownArt.draw_market_goods(self, MARKET_POS)
		elif item.has("building"):
			QingheTownArt.draw_building_exterior(self, item["building"])
		elif item.has("actor"):
			var actor_item: Dictionary = item["actor"]
			QingheTownArt.draw_actor_shadow(self, Vector2(actor_item["pos"]))
			_draw_projection_actor(String(actor_item["art_kind"]), Vector2(actor_item["pos"]),
				int(actor_item["column"]))
		elif item.has("civil_npc"):
			_draw_civil_npc(item["civil_npc"])
		elif item.has("player"):
			QingheTownArt.draw_actor_shadow(self, player_position)
			QingheTownArt.draw_player_ring(self, player_position)
			_draw_actor_texture(player_sheet, player_position, int(player["frame"]),
				int(player["facing_row"]))
	if not entered.is_empty():
		# Cutaway pass: interior shell, then furnishings and people sorted by feet.
		QingheTownArt.draw_interior(self, entered, floor_id)
		_draw_civilian_grid()
		_draw_civilian_action_intents()
		var inside: Array = []
		for furnishing in QingheTownLayout.furnishings(String(entered["id"]), floor_id):
			inside.append({"sort_y": QingheTownLayout.cell_rect(furnishing["cell"]).end.y - 1.0,
				"furnishing": furnishing})
		for npc in _visible_npcs():
			inside.append({"sort_y": _civil_npc_visual_position(npc).y, "npc": npc})
		inside.append({"sort_y": player_position.y, "player": player})
		inside.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
			return float(a["sort_y"]) < float(b["sort_y"]))
		for item in inside:
			if item.has("furnishing"):
				QingheTownArt.draw_furnishing(self, item["furnishing"])
			elif item.has("npc"):
				_draw_civil_npc(item["npc"])
			else:
				QingheTownArt.draw_actor_shadow(self, player_position)
				_draw_actor_texture(player_sheet, player_position, int(player["frame"]),
					int(player["facing_row"]))
				_draw_civilian_vitals("player", player_position)
		QingheTownArt.draw_interior_dim(self, QingheTownLayout.building_rect(entered))
		_draw_civilian_projectiles()
	_draw_focus_affordance(exterior)
	_draw_labels(exterior, entered)


## Presentation mirror of `_near_kind`; never decides focus, only shows it.
func _draw_focus_affordance(exterior: bool) -> void:
	match _near_kind:
		"talk":
			var npc := _projected_npc(_near_actor_id)
			if not npc.is_empty():
				QingheTownArt.draw_focus_actor(self, _civil_npc_visual_position(npc))
		"rival":
			QingheTownArt.draw_focus_actor(self, Vector2(RIVAL["pos"]))
		"market":
			QingheTownArt.draw_focus_zone(self, Rect2(MARKET_POS - Vector2(22, 10), Vector2(44, 18)))
		"door_in":
			var building := _near_building()
			if not building.is_empty():
				QingheTownArt.draw_focus_zone(self, QingheTownLayout.exterior_door_zone(building))
		"door_out":
			var here := QingheTownLayout.building(_site_id)
			if not here.is_empty():
				QingheTownArt.draw_focus_zone(self, QingheTownLayout.interior_exit_zone(here))
		"stairs_up", "stairs_down":
			var stairs := QingheTownLayout.building(_site_id)
			if not stairs.is_empty():
				QingheTownArt.draw_focus_zone(self, QingheTownLayout.stair_zone(stairs))
		"town_exit":
			var exit := QingheTownLayout.declared_exit(_near_actor_id)
			if not exit.is_empty():
				QingheTownArt.draw_focus_zone(self, QingheTownLayout.exit_zone(exit))
		"housing_rest":
			if not exterior:
				QingheTownArt.draw_focus_zone(self, QingheTownLayout.sihai_inn_rest_zone().grow(-16.0))


func _draw_labels(exterior: bool, entered: Dictionary) -> void:
	for entry in QingheTownLayout.BUILDINGS:
		if entry == entered:
			continue
		QingheTownArt.draw_plaque(self, FONT, entry,
			String(SkeletonBattleLog.QINGHE_TOWN_TEXT[entry["name_key"]]))
	if exterior:
		_draw_name_tag(Vector2(RIVAL["pos"]), String(SkeletonBattleLog.QINGHE_TOWN_TEXT[RIVAL["name_key"]]))
	for npc in _visible_npcs():
		_draw_name_tag(_civil_npc_visual_position(npc),
			String(SkeletonBattleLog.QINGHE_TOWN_TEXT[npc["name_key"]]))


func _draw_name_tag(feet: Vector2, text: String) -> void:
	var width := FONT.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, 12).x
	var origin := Vector2(roundf(feet.x - width * 0.5), feet.y - 50)
	draw_rect(Rect2(origin + Vector2(-3, -11), Vector2(width + 6, 14)), Color(0.08, 0.06, 0.05, 0.62))
	draw_string(FONT, origin, text, HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color("f2d8a0"))


## Legacy day attendance gates three identities. Rich-life poses for every
## admitted resident still come from the canonical CivilLifeProjection roster.
func _visible_npcs() -> Array:
	var state_v: Variant = _context.get("state", {})
	var state: Dictionary = state_v if state_v is Dictionary else {}
	var scheduled: PackedStringArray = SkeletonGameState.qinghe_town_present_npc_ids(state)
	var out: Array = []
	for npc: Dictionary in CivilLifeProjection.roster(state):
		if npc.is_empty() or npc["site_id"] != _site_id or npc["floor_id"] != _floor_id:
			continue
		var npc_id := String(npc["id"])
		if not SkeletonGameState.QINGHE_SCHEDULED_NPCS.has(npc_id) or scheduled.has(npc_id):
			out.append(npc)
	return out


func _projected_npc(npc_id: String) -> Dictionary:
	return CivilLifeProjection.npc(_context.get("state", {}), npc_id)


func _civil_npc_visual_position(npc: Dictionary) -> Vector2:
	if npc.get("id", "") == CIVILIAN_TARGET_ID and _civilian_actor_projection.has("a_he"):
		return _civilian_actor_position("a_he")
	var canonical := QingheTownLayout.npc_position(npc)
	var civil: Dictionary = npc.get("civil", {})
	var edges: Array = civil.get("movement_edges", [])
	# Menus freeze visual phase too; keep that position when the gait becomes
	# idle so closing a panel cannot rewind from the canonical destination.
	if edges.is_empty() or _civil_visual_phase >= 1.0:
		return canonical
	for accepted in edges:
		if accepted["kind"] != "cardinal":
			return canonical
	var phase := _civil_visual_phase * edges.size()
	var edge: Dictionary = edges[mini(int(phase), edges.size() - 1)]
	var from: Dictionary = edge["from"]
	var to: Dictionary = edge["to"]
	# Portals are actual discrete links, never a line through walls.
	if edge["kind"] != "cardinal" or from["site_id"] != _site_id \
			or from["floor_id"] != _floor_id or to["site_id"] != _site_id \
			or to["floor_id"] != _floor_id:
		return canonical
	var start := QingheTownLayout.cell_center(Vector2i(from["cell"][0], from["cell"][1]))
	var end := QingheTownLayout.cell_center(Vector2i(to["cell"][0], to["cell"][1]))
	return start.lerp(end, fposmod(phase, 1.0))


func resident_walk_paths() -> Dictionary:
	# Only individually reviewed production atlases are admitted here.
	return {"npc.qinghe.a_he": "res://labs/skeleton_lab/assets/qinghe_town_v3/actor_a_he_walk6.png",
		"npc.qinghe.lin_wan": "res://labs/skeleton_lab/assets/qinghe_town_v3/actor_lin_wan_walk6.png"}


func resident_display_name(target_id: String) -> String:
	var npc := _projected_npc(target_id)
	return String(SkeletonBattleLog.QINGHE_TOWN_TEXT.get(npc.get("name_key", ""), "居民"))


func local_battle_location_title() -> String:
	var entry := QingheTownLayout.building(_site_id)
	return "清河街巷" if entry.is_empty() else String(SkeletonBattleLog.QINGHE_TOWN_TEXT.get(entry["name_key"], "清河镇"))


func local_battle_actor_sheets() -> Dictionary:
	var out := {"player": PLAYER_SHEET}
	for npc: Dictionary in CivilLifeProjection.roster(_context.get("state", {})):
		var sheet: Texture2D = ACTOR_SHEETS.get(npc["art_kind"])
		if npc["art_kind"] == "ambient": sheet = AMBIENT_SHEETS[posmod(int(npc["art_column"]), AMBIENT_SHEETS.size())]
		out[npc["id"]] = sheet
	return out


func _draw_civil_npc(npc: Dictionary) -> void:
	var pos := _civil_npc_visual_position(npc)
	var retained := int(_civil_facing.get(npc["id"], 0))
	var civil: Dictionary = npc.get("civil", {})
	var target: bool = npc.get("id", "") == CIVILIAN_TARGET_ID and _civilian_actor_projection.has("a_he")
	var act: Variant = _civilian_actor_projection["a_he"] if target else null
	var motion := ResidentMotion.sample(civil, _civil_visual_phase, _site_id, _floor_id, retained,
		_civil_time_held or _top_modal() != null, act, _civilian_visual_tick)
	if not target: _civil_facing[npc["id"]] = motion["row"]
	QingheTownArt.draw_actor_shadow(self, pos)
	var art := ResidentMotion.art_selection(npc["id"], motion, resident_walk_paths())
	if art["uses_walk_art"]:
		_draw_actor_texture(_resident_walk_texture(art["path"]), pos, motion["frame"], motion["row"])
	else:
		_draw_projection_actor(npc["art_kind"], pos, npc["art_column"], motion["row"])
	if target: _draw_civilian_vitals("a_he", pos)
	# Actual committed finite action progress, no local invented production ticks.
	var duration := int(civil.get("activity_duration", 0))
	if duration > 0 and int(civil.get("activity_progress", 0)) > 0 and not target:
		var fraction := clampf(float(civil["activity_progress"]) / duration, 0, 1)
		draw_rect(Rect2(pos + Vector2(-10, 3), Vector2(20, 2)), Color("#302b21"))
		draw_rect(Rect2(pos + Vector2(-10, 3), Vector2(20 * fraction, 2)), Color("#c5aa6c"))


func _draw_projection_actor(art_kind: String, pos: Vector2, column: int, row: int = 0) -> void:
	var sheet: Texture2D = ACTOR_SHEETS.get(art_kind, null)
	if art_kind == "ambient":
		sheet = AMBIENT_SHEETS[posmod(column, AMBIENT_SHEETS.size())]
	if sheet == null:
		return
	_draw_actor_texture(sheet, pos, 0, row)


func _resident_walk_texture(path: String) -> Texture2D:
	if not _resident_walk_textures.has(path):
		_resident_walk_textures[path] = load(path) as Texture2D
	return _resident_walk_textures[path]


func _draw_actor_texture(sheet: Texture2D, pos: Vector2, column: int, row: int) -> void:
	var source := Rect2(column * ACTOR_CELL, row * ACTOR_CELL, ACTOR_CELL, ACTOR_CELL)
	draw_texture_rect_region(sheet, Rect2((pos - ACTOR_PIVOT).round(), Vector2(ACTOR_CELL, ACTOR_CELL)), source)
