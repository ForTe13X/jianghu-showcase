class_name SkeletonQingheTownScreen
extends SkeletonScreen

signal town_scavenge_requested()
signal disturb_requested()
signal violent_requested(target_id: String, binding: String)
signal a_he_tea_requested()
signal qinghe_inn_rest_requested()
signal town_exit_requested(exit_id: String, to_tile_id: String, projection_binding: String)

const MAP_SIZE := QingheTownLayout.MAP_SIZE
const VIEWPORT_SIZE := QingheTownLayout.VIEWPORT_SIZE
const PLAYER_SPEED := 180.0
const KEY_NUDGE_DISTANCE := 8.0
const NPCS := QingheTownLayout.NPCS
const FONT: Font = preload("res://assets/fonts/fusion-pixel-12px-monospaced-zh_hans.ttf")
const ICON_HEALTH: Texture2D = preload("res://assets/ui/qinghe_town/icon_health_16.png")
const ICON_SATIETY: Texture2D = preload("res://assets/ui/qinghe_town/icon_satiety_16.png")
const METER_HEIGHT := 4
const METER_HEALTHY := Color("6f9e78")
const METER_LOW := Color("c8a24a")
const METER_CRITICAL := Color("a8453c")
const SATIETY_TINT := Color("8c7551")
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
const MARKET_GOODS_POS := MARKET_POS + Vector2(0.0, -32.0)
const RECOVERY_INLINE_LIMIT := 2
const POST_DISPATCH_LEDGER_PROMPT := "E · 向赵驿丞查问驿路"
const POST_DISPATCH_LEDGER_UNAVAILABLE := "驿路簿：当前行程资料不可用。"
const CONTEXT_ACTIONS := [
	"_scavenge", "_rival", "_disturb", "_violent", "_site_action", "_talk",
	"_tea", "_wardrobe", "_housing_rest",
]
const UI_THEME: Theme = preload("res://assets/themes/pixel_theme.tres")

var _context: Dictionary = {}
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
var _walk_clock := 0.0
var _scavenge: Button
var _rival: Button
var _disturb: Button
var _violent: Button
var _talk: Button
var _tea: Button
var _wardrobe: Button
var _housing_rest: Button
var _site_action: Button
var _menu: Button
var _journal_button: Button
var _journal: SkeletonQingheJournal
var _journal_focus_return: Control
var _interaction_sheet: PanelContainer
var _interaction_box: VBoxContainer
var _actor_label: Label
var _role_label: Label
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
var _detail_action_original_text := ""
var _detail_action_parent: Node
var _detail_action_index := -1
var _detail_near_key := ""
var _detail_focus_return: Control
var _modal_control_state: Dictionary = {}

func enter(context: Dictionary) -> void:
	_context = context.duplicate(true)
	_scavenge_receipt = String(context.get("scavenge_receipt", ""))
	_tea_receipt = String(context.get("a_he_tea_receipt", ""))
	_housing_rest_receipt = String(context.get("qinghe_inn_rest_receipt", ""))
	var disturb_v: Variant = context.get("qinghe_disturb_receipt", {})
	_disturb_receipt = (disturb_v as Dictionary).duplicate(true) if disturb_v is Dictionary else {}
	var violent_v: Variant = context.get("qinghe_resident_violence_receipt", {})
	_violent_receipt = (violent_v as Dictionary).duplicate(true) if violent_v is Dictionary else {}
	_reset_projection_from_context()
	var world := get_node_or_null("World")
	if world != null:
		world.call("refresh")

func _ready() -> void:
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
	_journal.a_he_tea_requested.connect(_on_journal_tea)
	_journal.qinghe_inn_rest_requested.connect(_on_journal_inn_rest)
	_journal.town_exit_requested.connect(_on_journal_town_exit)
	_hud_layer.add_child(_journal)
	_journal.visible = false
	_build_detail_layer()
	_update_actions()
	_sync_camera()
	$World.refresh()
	_menu.grab_focus()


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
	_location.add_theme_color_override("font_color", Color("d2b778"))
	_location.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	strip.add_child(_location)
	_hud_layer.add_child(strip)
	var vitals := PanelContainer.new()
	vitals.name = "Vitals"
	vitals.theme_type_variation = &"TownStatusPanel"
	vitals.position = Vector2(400, 8)
	vitals.size = Vector2(232, 44)
	vitals.set_meta("persistent_chrome_surface", true)
	_tint_panel(vitals, Color("1d2b27"))
	# Two 12px-font lines plus two 4px meters measure 35px. Keep the target 44px
	# by shrinking the bottom inset, not by clipping/removing any vital fact.
	var vitals_style := vitals.get_theme_stylebox("panel").duplicate() as StyleBoxTexture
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
	# inside the pinned 232x44 panel: two 12px lines + two 4px meters = 32px.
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
	_hud.add_theme_color_override("font_color", Color("e5d9b9"))
	status_stack.add_child(_hud)
	status_stack.add_child(_hp_bar)
	status_stack.add_child(_satiety_bar)
	_hud_layer.add_child(vitals)
	_status_actions = HBoxContainer.new()
	_status_actions.name = "PersistentDock"
	_status_actions.position = Vector2(544, 320)
	_status_actions.size = Vector2(88, 32)
	_status_actions.add_theme_constant_override("separation", 8)
	_status_actions.set_meta("persistent_chrome_surface", true)
	_hud_layer.add_child(_status_actions)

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
	hint_backing.bg_color = Color(0.07, 0.05, 0.04, 0.82)
	hint_backing.border_color = Color(0.55, 0.46, 0.32, 0.65)
	hint_backing.set_border_width_all(1)
	hint_backing.content_margin_left = 4.0
	hint_backing.content_margin_right = 4.0
	_hint.add_theme_stylebox_override("normal", hint_backing)
	_hint.add_theme_color_override("font_color", Color("d8c9a6"))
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
	_actor_label.add_theme_color_override("font_color", Color("d2b778"))
	header.add_child(_actor_label)
	_role_label = Label.new()
	_role_label.theme_type_variation = &"TownMutedLabel"
	_role_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_role_label.clip_text = true
	_role_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(_role_label)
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
	_scavenge = Button.new()
	_scavenge.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["scavenge_button"]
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


func _build_persistent_dock() -> void:
	if _status_actions == null:
		return
	_menu = Button.new()
	_menu.text = ""
	_menu.tooltip_text = SkeletonBattleLog.QINGHE_TOWN_TEXT["menu_button"]
	_prepare_action_button(_menu, ICON_SAVE)
	_prepare_toolbar_button(_menu)
	_menu.pressed.connect(_on_menu)
	_status_actions.add_child(_menu)
	_journal_button = Button.new()
	_journal_button.text = ""
	_journal_button.tooltip_text = SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_button"]
	_prepare_action_button(_journal_button, ICON_LOG)
	_prepare_toolbar_button(_journal_button)
	_journal_button.pressed.connect(_open_journal_from_button)
	_status_actions.add_child(_journal_button)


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


func _tint_panel(panel: PanelContainer, tint: Color) -> void:
	var style := UI_THEME.get_stylebox("panel", "TownStatusPanel").duplicate() as StyleBoxTexture
	# v3 frames carry their own lacquer/gold palette; tint only nudges warmth.
	style.modulate_color = Color.WHITE.lerp(tint, 0.08)
	panel.add_theme_stylebox_override("panel", style)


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
	_detail_panel.position = Vector2(112, 72)
	_detail_panel.size = Vector2(416, 216)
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
	_detail_text.add_theme_color_override("font_color", Color("e5d9b9"))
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
	var long_action := FONT.get_string_size(button.text, HORIZONTAL_ALIGNMENT_LEFT, -1, 12).x > 200.0
	var long_notice := _near_kind == "town_exit" \
		and FONT.get_string_size(_dialogue.text, HORIZONTAL_ALIGNMENT_LEFT, -1, 12).x > 240.0
	var long_name := FONT.get_string_size(_actor_label.text, HORIZONTAL_ALIGNMENT_LEFT, -1, 12).x > 72.0
	var direct_site_action := button == _site_action \
		and _near_kind in ["door_in", "door_out", "stairs_up", "stairs_down", "notice_board", "docket"]
	if not direct_site_action and (long_action or long_notice or long_name or button == _housing_rest):
		_open_detail(button, facts)
		return
	callback.call()


func _context_detail_facts(button: Button = null) -> String:
	if _near_kind == "housing_rest":
		return "\n".join([
			_actor_label.text,
			String(SkeletonBattleLog.QINGHE_TOWN_TEXT["qinghe_inn_rest_quote"]),
		])
	var lines: Array[String] = [_actor_label.text, _role_label.text, _dialogue.text]
	if _post_dispatch_ledger_near():
		lines.append(_post_dispatch_ledger_facts())
	if button != null:
		lines.append(button.text)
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
	if _detail.visible:
		_dismiss_detail(false, false)
	_detail_focus_return = button if button != null else get_viewport().gui_get_focus_owner()
	_detail_near_key = _previous_near_key
	_detail_text.text = facts
	(_detail_text.get_parent() as ScrollContainer).scroll_vertical = 0
	_detail_action = button
	if button != null:
		_detail_action_original_text = button.text
		_detail_action_parent = button.get_parent()
		_detail_action_index = button.get_index()
		button.reparent(_detail_footer)
		_detail_footer.move_child(button, 0)
		if button == _housing_rest:
			button.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["qinghe_inn_rest_confirm"]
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
		_detail_action.text = _detail_action_original_text
		_detail_action.reparent(_detail_action_parent)
		_detail_action_parent.move_child(_detail_action, mini(
			_detail_action_index, _detail_action_parent.get_child_count() - 1))
	_detail_action = null
	_detail_action_original_text = ""
	_detail_action_parent = null
	_detail_near_key = ""
	if cancel_arm:
		_violent_armed_binding = ""
		_violent.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["resident_violent_button"]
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
	if _top_modal() != null:
		_settle_movement_presentation()
		return
	var axis := _held_movement_axis()
	if axis.length() > 0.0:
		_move_with_presentation(axis.normalized() * PLAYER_SPEED * delta, delta)
	else:
		_settle_movement_presentation()

func _input(event: InputEvent) -> void:
	if not _projection_allowed():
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
	if not event is InputEventKey:
		return
	var key_event := event as InputEventKey
	if _journal != null and _journal.visible:
		_trap_modal_input(event, _journal)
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
		var action: Button = null
		if _near_kind in ["town_exit", "door_in", "door_out", "stairs_up", "stairs_down", "notice_board", "docket"]:
			action = _site_action
		elif _near_kind == "tea_cart":
			action = _tea
		elif _near_kind == "market":
			action = _scavenge
		elif _near_kind == "rival":
			action = _rival
		elif _near_kind == "talk":
			action = _tea if _tea_urn_action_ready() else (
				_wardrobe if _wardrobe_context_allowed() else _talk)
		elif _near_kind == "housing_rest":
			action = _housing_rest
		if action != null and action.is_visible_in_tree() and not action.disabled:
			get_viewport().set_input_as_handled()
			action.pressed.emit()

func _held_movement_axis() -> Vector2:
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
		discrete := false) -> bool:
	if offset.is_zero_approx() or not is_finite(elapsed):
		_settle_movement_presentation()
		return false
	var start := _player
	var accepted := _try_move(offset)
	if not accepted:
		_settle_movement_presentation()
		return false
	var accepted_displacement := _player - start
	_commit_accepted_movement_presentation(accepted_displacement, elapsed, discrete)
	return true


func _commit_accepted_movement_presentation(accepted_vector: Vector2,
		elapsed: float, discrete: bool) -> void:
	if accepted_vector.is_zero_approx() or not is_finite(accepted_vector.x) \
			or not is_finite(accepted_vector.y):
		_settle_movement_presentation()
		return
	_update_facing(accepted_vector)
	if discrete:
		_walk_clock = 0.0
		_walk_frame = 1
		$World.refresh()
		return
	if _walk_frame == 0:
		_walk_frame = 1
	if is_finite(elapsed) and elapsed > 0.0:
		_walk_clock += elapsed
		while _walk_clock >= 0.12:
			_walk_clock -= 0.12
			_walk_frame = 2 if _walk_frame == 1 else 1
	$World.refresh()


func _settle_movement_presentation() -> void:
	var changed := _walk_frame != 0 or not is_zero_approx(_walk_clock)
	_walk_frame = 0
	_walk_clock = 0.0
	if changed:
		$World.refresh()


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
	$World.refresh()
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
	$World.refresh()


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
	$World.refresh()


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
	$World.refresh()


func _face_local_transition(previous_player: Vector2) -> void:
	var displacement := _player - previous_player
	if is_finite(displacement.x) and is_finite(displacement.y) \
			and not displacement.is_zero_approx():
		_update_facing(displacement)


func location_projection() -> Dictionary:
	return _location_projection.duplicate(true)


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
	if town_context_valid and local_valid and floor_id != QingheTownLayout.FLOOR_EXTERIOR:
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
			"frame_kind": "idle" if _walk_frame == 0 else "walk_%d" % _walk_frame,
			"walk_clock": _walk_clock,
		},
	}


func _current_local_interaction_enabled() -> bool:
	match _near_kind:
		"door_in", "door_out", "stairs_up", "stairs_down", "town_exit", "notice_board", "docket":
			return _site_action != null and _site_action.visible and not _site_action.disabled
		"market":
			return _scavenge != null and _scavenge.visible and not _scavenge.disabled
		"tea_cart":
			return _tea != null and _tea.visible and not _tea.disabled \
				and a_he_tea_context_allowed()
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


func _notice_board_near() -> bool:
	return _site_id == QingheTownLayout.SITE_STREET \
		and _floor_id == QingheTownLayout.FLOOR_EXTERIOR \
		and QingheTownLayout.west_notice_board_rect().grow(20.0).has_point(_player)


func _docket_near() -> bool:
	return _site_id == "qinghe.six_doors" \
		and _floor_id == QingheTownLayout.FLOOR_1 \
		and _player.distance_to(QingheTownLayout.cell_center(
			QingheTownLayout.SIX_DOORS_DOCKET_CELL)) < 24.0


func _tea_cart_near() -> bool:
	return _site_id == QingheTownLayout.SITE_STREET \
		and _floor_id == QingheTownLayout.FLOOR_EXTERIOR \
		and QingheTownLayout.east_tea_cart_rect().grow(20.0).has_point(_player)


func _notice_board_facts() -> String:
	var projected := _town_exit_projection(QingheTownLayout.EXIT_WEST_GATE)
	var detail := String(SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_board_unavailable"])
	if not projected.is_empty():
		detail = String(SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_board_detail"]) \
			% String(projected["target_name"])
	return "%s\n%s" % [SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_board_name"], detail]


func _docket_facts() -> String:
	var state_v: Variant = _context.get("state", null)
	if not state_v is Dictionary or not SkeletonGameState.is_valid(state_v):
		return String(SkeletonBattleLog.QINGHE_TOWN_TEXT["docket_unavailable"])
	var state := state_v as Dictionary
	var wanted := state["wanted"] as Dictionary
	var tier := String(wanted["wanted_tier"])
	var grid_v: Variant = SkeletonGameState.assemble_world_grid(state)
	var tile: WorldTileState = SkeletonGameState.find_tile(grid_v as WorldGrid,
		String(state["player_tile"])) if grid_v is WorldGrid else null
	if tile == null or not SkeletonBattleLog.WANTED_TIER_TEXT.has(tier):
		return String(SkeletonBattleLog.QINGHE_TOWN_TEXT["docket_unavailable"])
	return "%s\n%s\n%s" % [
		SkeletonBattleLog.QINGHE_TOWN_TEXT["docket_name"],
		String(SkeletonBattleLog.UI["wanted"]) % [
			String(SkeletonBattleLog.WANTED_TIER_TEXT[tier]),
			int(wanted["wanted_points"]), int(wanted["bounty"])],
		String(SkeletonBattleLog.QINGHE_TOWN_TEXT["docket_heat"]) % tile.law_heat,
	]


func _site_action_text() -> String:
	match _near_kind:
		"notice_board":
			return String(SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_board_button"])
		"docket":
			return String(SkeletonBattleLog.QINGHE_TOWN_TEXT["docket_button"])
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
			if _notice_board_near():
				_near_kind = "notice_board"
			elif _tea_cart_near():
				_near_kind = "tea_cart"
			elif not town_exit.is_empty():
				_near_kind = "town_exit"
				_near_actor_id = String(town_exit["id"])
			else:
				_near_kind = "market" if market_near else ("rival" if rival_near else "")
				if _near_kind == "rival":
					_near_actor_id = String(RIVAL["id"])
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
		elif _docket_near():
			_near_kind = "docket"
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
	_violent.text = String(SkeletonBattleLog.QINGHE_TOWN_TEXT["resident_violent_confirm_named"]) \
		% String(violent_dto.get("display_name", "")) if not _violent_armed_binding.is_empty() \
		else String(SkeletonBattleLog.QINGHE_TOWN_TEXT["resident_violent_button"])
	_violent.disabled = not _violent.visible or not bool(violent_dto.get("allowed", false)) \
		or _violent_pending
	_talk.visible = _near_kind == "talk"
	_tea.visible = (_near_kind == "talk" and _near_actor_id == "npc.qinghe.a_he") \
		or _near_kind == "tea_cart"
	_tea.disabled = not is_same(_context.get("a_he_tea_available", false), true)
	_site_action.visible = _near_kind in ["town_exit", "door_in", "door_out", "stairs_up", "stairs_down", "notice_board", "docket"]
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
	elif _near_kind == "notice_board":
		_notice = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_board_prompt"]
	elif _near_kind == "docket":
		_notice = SkeletonBattleLog.QINGHE_TOWN_TEXT["docket_prompt"]
	elif _near_kind == "tea_cart":
		_notice = SkeletonBattleLog.QINGHE_TOWN_TEXT[
			"notice_tea_cart_unavailable" if _tea.disabled else "notice_tea_cart"]
	elif _near_kind in ["door_in", "door_out", "stairs_up", "stairs_down"]:
		_notice = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_site_transition"]
	elif _near_kind == "talk":
		if _tea_urn_action_ready():
			_notice = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_tea_urn"]
		elif _clinic_herb_near():
			_notice = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_clinic_herbs"]
		elif _cloth_rack_near():
			_notice = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_cloth_rack"]
		elif _post_dispatch_ledger_near():
			_notice = POST_DISPATCH_LEDGER_PROMPT
		else:
			_notice = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_talk"]
	elif _near_kind == "housing_rest":
		_notice = SkeletonBattleLog.QINGHE_TOWN_TEXT["qinghe_inn_rest_quote"]
		if not housing_rest_context_allowed():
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
	_hud.text += "\n" + (String(SkeletonBattleLog.UI["satiety_vitals"]) % [satiety]).trim_prefix(" · ")
	var scar := SkeletonGameState.hp_max_scar(state)
	if scar > 0:
		_hud.text += String(SkeletonBattleLog.UI["vitals_scar"]) % [scar]
	_hint.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["hint_idle"] if _notice.is_empty() \
		else SkeletonBattleLog.QINGHE_TOWN_TEXT["hint_notice"] % _notice
	var wounded := hp < hp_max
	var near_healer := _near_kind == "talk" and _near_actor_id == "npc.qinghe.lin_wan" \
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
	if previous_near_key != _previous_near_key:
		_move_focus_for_context_change(previous_near_key)
	_sync_modal_controls()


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
		_violent.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["resident_violent_button"]
	_violent_armed_binding = ""
	_violent_pending = false
	if _talk != null:
		_talk.visible = false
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
	for button in [_scavenge, _rival, _disturb, _violent, _talk, _tea,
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


func _tea_urn_near() -> bool:
	return _site_id == QingheTownLayout.EAST_TEAHOUSE_ID \
		and _floor_id == QingheTownLayout.FLOOR_1 \
		and _near_kind == "talk" and _near_actor_id == "npc.qinghe.a_he" \
		and _player.distance_to(QingheTownLayout.cell_center(
			QingheTownLayout.EAST_TEAHOUSE_URN_CELL)) < 24.0


func _tea_urn_action_ready() -> bool:
	return _tea_urn_near() and _tea != null and _tea.visible \
		and not _tea.disabled and a_he_tea_context_allowed()


func _clinic_herb_near() -> bool:
	return _site_id == "qinghe.huichun_clinic" \
		and _floor_id == QingheTownLayout.FLOOR_1 \
		and _near_kind == "talk" and _near_actor_id == "npc.qinghe.lin_wan" \
		and _player.distance_to(QingheTownLayout.cell_center(
			QingheTownLayout.HUICHUN_HERBS_CELL)) < 24.0


func _cloth_rack_near() -> bool:
	return _site_id == "qinghe.yunshang_cloth" \
		and _floor_id == QingheTownLayout.FLOOR_1 \
		and _near_kind == "talk" and _near_actor_id == "npc.qinghe.liu_yunniang" \
		and _wardrobe_context_allowed() \
		and _player.distance_to(QingheTownLayout.cell_center(
			QingheTownLayout.YUNSHANG_CLOTH_RACK_CELL)) < 24.0


## Cabinet focus supplements Zhao's existing dialogue; travel remains owned by Main.
func _post_dispatch_ledger_near() -> bool:
	return _projection_allowed() \
		and _site_id == "qinghe.post_station" and _floor_id == QingheTownLayout.FLOOR_1 \
		and _near_kind == "talk" and _near_actor_id == "npc.qinghe.zhao_yicheng" \
		and _player.distance_to(QingheTownLayout.cell_center(
			QingheTownLayout.POST_DISPATCH_LEDGER_CELL)) < 24.0 \
		and String(_nearest_visible_npc().get("id", "")) == _near_actor_id


func _post_dispatch_ledger_facts() -> String:
	var projected := _town_exit_projection(QingheTownLayout.EXIT_WEST_GATE)
	if projected.is_empty():
		return POST_DISPATCH_LEDGER_UNAVAILABLE
	var offer := projected["offer"] as Dictionary
	var quote := offer["quote"] as Dictionary
	var lines: Array[String] = [
		"驿路簿 · 西门行程",
		"前往%s · 脚程%d天 · 温饱%d→%d" % [String(projected["target_name"]),
			int(quote["days_elapsed"]), int(offer["satiety_before"]), int(offer["satiety_after"])],
	]
	if not bool(offer["allowed"]):
		lines.append("当前无法出行。")
	if bool(offer["terminal_on_arrival"]):
		lines.append(String(SkeletonBattleLog.UI["travel_terminal"]) % [
			int(offer["satiety_before"]), int(offer["satiety_after"])])
	lines.append("出行请至西门，依世界行程确认。")
	return "\n".join(lines)


func _refresh_interaction_sheet() -> void:
	if _interaction_sheet == null:
		return
	var visible_context := not _near_kind.is_empty()
	_interaction_sheet.visible = visible_context
	_hint.visible = not visible_context
	if not visible_context:
		_actor_label.text = ""
		_role_label.text = ""
		_proximity_label.text = ""
		_dialogue.text = ""
		return
	if _near_kind == "docket":
		_proximity_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["docket_prompt"]
	elif _near_kind == "notice_board":
		_proximity_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_board_prompt"]
	elif _near_kind == "tea_cart":
		_proximity_label.text = _notice
	elif _tea_urn_action_ready():
		_proximity_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_tea_urn"]
	elif _clinic_herb_near():
		_proximity_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_clinic_herbs"]
	elif _cloth_rack_near():
		_proximity_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_cloth_rack"]
	elif _post_dispatch_ledger_near():
		_proximity_label.text = POST_DISPATCH_LEDGER_PROMPT
	else:
		_proximity_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_talk"]
	_dialogue.text = _notice
	if _near_kind == "market":
		_actor_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["scavenge_button"]
		_role_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_market"]
	elif _near_kind == "rival":
		_actor_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["rival_name"]
		_role_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_rival"]
	elif _near_kind == "town_exit":
		var declared := QingheTownLayout.declared_exit(_near_actor_id)
		_actor_label.text = String(SkeletonBattleLog.QINGHE_TOWN_TEXT.get(
			String(declared.get("name_key", "town_exit_west_gate")), ""))
		_role_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["town_exit_role"]
	elif _near_kind == "notice_board":
		_actor_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_board_name"]
		_role_label.text = _site_action_text()
	elif _near_kind == "docket":
		_actor_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["docket_name"]
		_role_label.text = _site_action_text()
	elif _near_kind == "tea_cart":
		_actor_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["tea_cart_name"]
		_role_label.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["a_he_tea_button"]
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
				return


func _layout_interaction_sheet() -> void:
	if _interaction_sheet == null:
		return
	_dialogue.tooltip_text = _context_detail_facts()
	if _recovery_panel != null and _recovery_panel.visible:
		_interaction_box.add_theme_constant_override("separation", 2)
		_interaction_sheet.position = Vector2(8, 140)
		_interaction_sheet.size = Vector2(624, 184)
	elif _cloth_rack_near():
		_interaction_box.add_theme_constant_override("separation", 4)
		_interaction_sheet.position = Vector2(VIEWPORT_SIZE.x - 264, 164)
		_interaction_sheet.size = Vector2(256, 128)
	elif _near_kind == "housing_rest":
		# Keep the guest bed and player visible while the rest offer is focused.
		_interaction_box.add_theme_constant_override("separation", 4)
		_interaction_sheet.position = Vector2(VIEWPORT_SIZE.x - 264, 164)
		_interaction_sheet.size = Vector2(256, 160)
	else:
		_interaction_box.add_theme_constant_override("separation", 4)
		_interaction_sheet.position = Vector2(8, 164)
		_interaction_sheet.size = Vector2(256, 160)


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
	if _near_kind == "housing_rest" and _housing_rest != null \
			and _housing_rest.visible and not _housing_rest.disabled:
		return _housing_rest
	if _near_kind == "market":
		return _scavenge
	if _near_kind == "tea_cart":
		return _tea
	if _near_kind == "rival":
		return _rival
	if _near_kind in ["town_exit", "door_in", "door_out", "stairs_up", "stairs_down", "notice_board", "docket"]:
		return _site_action
	if _near_kind == "talk":
		if _tea_urn_action_ready():
			return _tea
		if _wardrobe != null and _wardrobe.visible and not _wardrobe.disabled:
			return _wardrobe
		return _talk
	return null


func _refresh_recovery() -> void:
	if _recovery_panel == null:
		return
	for child in _recovery_actions.get_children():
		child.free()
	var state: Dictionary = _context.get("state", {})
	var player: Dictionary = state.get("player", {})
	var stats: Dictionary = player.get("stats", {})
	var hp := int(stats.get("hp", 0))
	var hp_max := int(player.get("hp_max", 0))
	var terminal := SkeletonGameState.is_run_terminal(state)
	var near_healer := _near_kind == "talk" and _near_actor_id == "npc.qinghe.lin_wan" \
		and _site_id == "qinghe.huichun_clinic" and _floor_id == QingheTownLayout.FLOOR_1
	_recovery_panel.visible = hp < hp_max and not terminal and near_healer and _recovery_open
	_talk.visible = _near_kind == "talk" and not _recovery_panel.visible
	_tea.visible = (_near_kind == "tea_cart" and _tea_cart_near() \
		or (_near_kind == "talk" and _near_actor_id == "npc.qinghe.a_he" \
		and String(_nearest_visible_npc().get("id", "")) == "npc.qinghe.a_he")) \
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
		"notice_board":
			if _notice_board_near():
				_open_detail(null, _notice_board_facts())
		"docket":
			if _docket_near():
				_open_detail(null, _docket_facts())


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
	if not is_inside_tree() or not is_visible_in_tree() or is_queued_for_deletion() \
			or _journal == null or _journal.visible or not _projection_allowed():
		return {}
	var target := QingheTownLayout.npc(target_id)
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
		_violent.text = String(SkeletonBattleLog.QINGHE_TOWN_TEXT["resident_violent_confirm_named"]) \
			% String(dto["display_name"])
		_notice = String(SkeletonBattleLog.QINGHE_TOWN_TEXT["resident_violent_armed_named"]) \
			% String(dto["display_name"])
		_hint.text = _notice
		_dialogue.text = _notice
		_open_detail(_violent, _context_detail_facts(_violent))
		return
	if _violent_armed_binding != binding:
		_clear_violent_arm()
		return
	var warning := String(SkeletonBattleLog.QINGHE_TOWN_TEXT["resident_violent_armed_named"]) \
		% String(dto["display_name"])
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
		_violent.text = SkeletonBattleLog.QINGHE_TOWN_TEXT["resident_violent_button"]

func _on_talk() -> void:
	if not _projection_allowed() or _near_kind != "talk" or not _action_layer_allowed(_talk):
		return
	if _near_actor_id == "npc.qinghe.zhao_yicheng" \
			and String(_nearest_visible_npc().get("id", "")) != _near_actor_id:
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
			$World.refresh()
			return


func _on_a_he_tea() -> void:
	if _tea == null or _tea.disabled or not a_he_tea_context_allowed():
		return
	_clear_violent_arm()
	_tea.disabled = true
	a_he_tea_requested.emit()


func a_he_tea_context_allowed() -> bool:
	var state_v: Variant = _context.get("state", null)
	var a_he_near := _near_kind == "talk" \
		and _near_actor_id == "npc.qinghe.a_he" \
		and String(_nearest_visible_npc().get("id", "")) == "npc.qinghe.a_he"
	var cart_near := _near_kind == "tea_cart" and _tea_cart_near()
	return _live_action_allowed() and (a_he_near or cart_near) \
		and state_v is Dictionary and not SkeletonGameState.is_run_terminal(state_v as Dictionary) \
		and typeof(_context.get("a_he_tea_available", false)) == TYPE_BOOL \
		and _context.get("a_he_tea_available", false) == true


func _wardrobe_context_allowed() -> bool:
	if not _projection_allowed() or _near_kind != "talk" \
			or _near_actor_id != "npc.qinghe.liu_yunniang" \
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
		and _projection_allowed()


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
		$World.refresh()
		return
	if _location_projection.is_empty():
		_location_projection = (_context["location_projection"] as Dictionary).duplicate(true)
	if _hud_layer != null:
		_hud_layer.visible = true
	_sync_location_projection()
	_update_actions()
	if _journal != null:
		_journal.setup(_journal_context())
	$World.refresh()


func _open_journal(return_focus: Control = null) -> void:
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
		navigate_requested.emit(SkeletonScreen.MENU)

func draw_world(canvas: CanvasItem) -> void:
	var snapshot := _build_visual_snapshot()
	if not bool(snapshot["town_context_valid"]):
		return
	var floor_id := String(snapshot["floor_id"])
	var exterior := floor_id == QingheTownLayout.FLOOR_EXTERIOR
	canvas.draw_texture(QingheTownArt.ground_texture(), Vector2.ZERO)
	QingheTownArt.draw_perimeter(canvas)
	if exterior:
		return
	# Street scenery and facades stay behind the interior cutaway. Interior
	# furnishings, residents and player are the feet-sorted scene instances.
	for item in _world_drawables(snapshot, false):
		if item.has("scenery"):
			QingheTownArt.draw_scenery(canvas, item["scenery"])
		elif item.has("building"):
			QingheTownArt.draw_building_exterior(canvas, item["building"])


func _world_drawables(snapshot: Dictionary, include_exterior_actors: bool) -> Array:
	var drawables: Array = QingheTownArt.scenery_drawables()
	var entered := _entered_building(snapshot)
	for entry in QingheTownLayout.BUILDINGS:
		if entry == entered:
			continue
		drawables.append({"sort_y": QingheTownLayout.building_rect(entry).end.y - 1.0,
			"building": entry})
	if include_exterior_actors:
		drawables.append({"sort_y": MARKET_GOODS_POS.y + 16.0, "market": true})
		for index in range(QingheTownLayout.EXTERIOR_AMBIENT.size()):
			var actor: Dictionary = QingheTownLayout.EXTERIOR_AMBIENT[index]
			drawables.append({"sort_y": QingheTownLayout.cell_center(actor["cell"]).y,
				"actor": {"art_kind": String(actor["art_kind"]),
					"pos": QingheTownLayout.cell_center(actor["cell"]),
					"column": int(actor["art_column"])}, "visual_id": "actor:ambient:%02d" % index})
		drawables.append({"sort_y": Vector2(RIVAL["pos"]).y, "actor": {
			"art_kind": "rival", "pos": Vector2(RIVAL["pos"]), "column": 0},
			"visual_id": "actor:rival"})
		var player: Dictionary = snapshot["player"]
		drawables.append({"sort_y": Vector2(player["position"]).y, "player": player,
			"visual_id": "actor:player"})
	drawables.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return float(a["sort_y"]) < float(b["sort_y"]))
	return drawables


func _world_depth_items() -> Array:
	var snapshot := _build_visual_snapshot()
	if not bool(snapshot["town_context_valid"]):
		return []
	if String(snapshot["floor_id"]) == QingheTownLayout.FLOOR_EXTERIOR:
		var drawables := _world_drawables(snapshot, true)
		var outside: Array = []
		for index in range(drawables.size()):
			var visual: Dictionary = drawables[index]
			var kind := ""
			var data: Dictionary = {}
			if visual.has("scenery"):
				kind = "scenery"
				data = visual["scenery"]
			elif visual.has("building"):
				kind = "building"
				data = visual["building"]
			elif visual.has("market"):
				kind = "market"
				data = {"center": MARKET_GOODS_POS}
			elif visual.has("actor"):
				kind = "actor"
				data = visual["actor"]
			elif visual.has("player"):
				kind = "player"
				data = visual["player"]
			var visual_id := String(visual.get("visual_id", ""))
			if visual_id.is_empty():
				visual_id = "street:%s:%03d" % [kind, index]
			outside.append({"visual_id": visual_id, "kind": kind,
				"sort_y": float(visual["sort_y"]), "data": data})
		return outside
	var entered := _entered_building(snapshot)
	if entered.is_empty():
		return []
	var floor_id := String(snapshot["floor_id"])
	var result: Array = []
	for furnishing in QingheTownLayout.furnishings(String(entered["id"]), floor_id):
		var cell := furnishing["cell"] as Vector2i
		var foot := QingheTownLayout.cell_rect(cell).end.y - 1.0
		result.append({"visual_id": "furnishing:%s:%d:%d" % [String(entered["id"]), cell.x, cell.y],
			"kind": "furnishing", "sort_y": foot, "data": furnishing})
	for npc in _visible_npcs():
		result.append({"visual_id": "actor:%s" % String(npc["id"]), "kind": "npc",
			"sort_y": QingheTownLayout.npc_position(npc).y, "data": npc})
	var player: Dictionary = snapshot["player"]
	result.append({"visual_id": "actor:player", "kind": "player",
		"sort_y": Vector2(player["position"]).y, "data": player})
	return result


func _entered_building(snapshot: Dictionary) -> Dictionary:
	var building_states := snapshot.get("buildings", []) as Array
	for index in range(QingheTownLayout.BUILDINGS.size()):
		if index >= building_states.size() or not building_states[index] is Dictionary:
			continue
		if bool((building_states[index] as Dictionary).get("roof_hidden", false)):
			return QingheTownLayout.BUILDINGS[index]
	return {}


func _world_site_shell() -> Dictionary:
	var snapshot := _build_visual_snapshot()
	if not bool(snapshot["town_context_valid"]):
		return {}
	var entry := _entered_building(snapshot)
	if entry.is_empty():
		return {}
	return {"entry": entry, "floor_id": String(snapshot["floor_id"])}


func draw_depth_visual(canvas: CanvasItem, record: Dictionary) -> void:
	var kind := String(record["kind"])
	var data: Dictionary = record["data"]
	var sort_y := float(record["sort_y"])
	match kind:
		"scenery":
			QingheTownArt.draw_scenery(canvas, data, sort_y)
		"building":
			QingheTownArt.draw_building_exterior(canvas, data)
		"market":
			QingheTownArt.draw_market_goods(canvas, MARKET_GOODS_POS)
		"actor":
			var pos := Vector2(data["pos"])
			QingheTownArt.draw_actor_shadow(canvas, pos)
			_draw_projection_actor(canvas, String(data["art_kind"]), pos, int(data["column"]))
		"furnishing":
			QingheTownArt.draw_furnishing(canvas, data)
		"npc":
			var pos := QingheTownLayout.npc_position(data)
			QingheTownArt.draw_actor_shadow(canvas, pos)
			_draw_projection_actor(canvas, String(data["art_kind"]), pos, int(data["art_column"]))
		"player":
			var pos := Vector2(data["position"])
			QingheTownArt.draw_actor_shadow(canvas, pos)
			QingheTownArt.draw_player_ring(canvas, pos)
			_draw_actor_texture(canvas, PLAYER_SHEET, pos, int(data["frame"]), int(data["facing_row"]))


func draw_world_overlay(canvas: CanvasItem) -> void:
	var snapshot := _build_visual_snapshot()
	if not bool(snapshot["town_context_valid"]):
		return
	var exterior := String(snapshot["floor_id"]) == QingheTownLayout.FLOOR_EXTERIOR
	var entered := _entered_building(snapshot)
	if not entered.is_empty():
		QingheTownArt.draw_interior_dim(canvas, QingheTownLayout.building_rect(entered))
	_draw_focus_affordance(canvas, exterior)
	_draw_labels(canvas, exterior, entered)


## Presentation mirror of `_near_kind`; never decides focus, only shows it.
func _draw_focus_affordance(canvas: CanvasItem, exterior: bool) -> void:
	match _near_kind:
		"talk":
			if _tea_urn_action_ready():
				var urn_center := QingheTownLayout.cell_center(
					QingheTownLayout.EAST_TEAHOUSE_URN_CELL)
				QingheTownArt.draw_focus_zone(canvas,
					Rect2(urn_center - Vector2(8, 8), Vector2(16, 16)))
			elif _clinic_herb_near():
				var herbs_center := QingheTownLayout.cell_center(
					QingheTownLayout.HUICHUN_HERBS_CELL)
				QingheTownArt.draw_focus_zone(canvas,
					Rect2(herbs_center - Vector2(8, 8), Vector2(16, 16)))
			elif _cloth_rack_near():
				var rack_center := QingheTownLayout.cell_center(
					QingheTownLayout.YUNSHANG_CLOTH_RACK_CELL)
				QingheTownArt.draw_focus_zone(canvas,
					Rect2(rack_center - Vector2(8, 8), Vector2(16, 16)))
			elif _post_dispatch_ledger_near():
				QingheTownArt.draw_focus_zone(canvas,
					QingheTownLayout.cell_rect(QingheTownLayout.POST_DISPATCH_LEDGER_CELL))
			else:
				var npc := QingheTownLayout.npc(_near_actor_id)
				if not npc.is_empty():
					QingheTownArt.draw_focus_actor(canvas, QingheTownLayout.npc_position(npc))
		"rival":
			QingheTownArt.draw_focus_actor(canvas, Vector2(RIVAL["pos"]))
		"market":
			QingheTownArt.draw_focus_zone(canvas,
				Rect2(MARKET_GOODS_POS - Vector2(30, 26), Vector2(62, 42)))
		"notice_board":
			QingheTownArt.draw_focus_zone(canvas, QingheTownLayout.west_notice_board_rect())
		"docket":
			QingheTownArt.draw_focus_zone(canvas,
				QingheTownLayout.cell_rect(QingheTownLayout.SIX_DOORS_DOCKET_CELL).grow(8.0))
		"tea_cart":
			QingheTownArt.draw_focus_zone(canvas, QingheTownLayout.east_tea_cart_rect())
		"door_in":
			var building := _near_building()
			if not building.is_empty():
				QingheTownArt.draw_focus_zone(canvas, QingheTownLayout.exterior_door_zone(building))
		"door_out":
			var here := QingheTownLayout.building(_site_id)
			if not here.is_empty():
				QingheTownArt.draw_focus_zone(canvas, QingheTownLayout.interior_exit_zone(here))
		"stairs_up", "stairs_down":
			var stairs := QingheTownLayout.building(_site_id)
			if not stairs.is_empty():
				QingheTownArt.draw_focus_zone(canvas, QingheTownLayout.stair_zone(stairs))
		"town_exit":
			var exit := QingheTownLayout.declared_exit(_near_actor_id)
			if not exit.is_empty():
				QingheTownArt.draw_focus_zone(canvas, QingheTownLayout.exit_zone(exit))
		"housing_rest":
			if not exterior:
				QingheTownArt.draw_focus_zone(canvas, QingheTownLayout.sihai_inn_rest_zone().grow(-16.0))


func _draw_labels(canvas: CanvasItem, exterior: bool, entered: Dictionary) -> void:
	for entry in QingheTownLayout.BUILDINGS:
		if entry == entered:
			continue
		QingheTownArt.draw_plaque(canvas, FONT, entry,
			String(SkeletonBattleLog.QINGHE_TOWN_TEXT[entry["name_key"]]))
	if exterior:
		_draw_name_tag(canvas, Vector2(RIVAL["pos"]), String(SkeletonBattleLog.QINGHE_TOWN_TEXT[RIVAL["name_key"]]))
		return
	for npc in _visible_npcs():
		_draw_name_tag(canvas, QingheTownLayout.npc_position(npc),
			String(SkeletonBattleLog.QINGHE_TOWN_TEXT[npc["name_key"]]))


func _draw_name_tag(canvas: CanvasItem, feet: Vector2, text: String) -> void:
	var width := FONT.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, 12).x
	var origin := Vector2(roundf(feet.x - width * 0.5), feet.y - 50)
	canvas.draw_rect(Rect2(origin + Vector2(-3, -11), Vector2(width + 6, 14)), Color(0.08, 0.06, 0.05, 0.62))
	canvas.draw_string(FONT, origin, text, HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color("f2d8a0"))


## Only A He, Lin Wan, and Lu Qing consume the canonical-day schedule. The other five
## density projections preserve their existing presentation-only visibility unchanged.
func _visible_npcs() -> Array:
	var state_v: Variant = _context.get("state", {})
	var state: Dictionary = state_v if state_v is Dictionary else {}
	var scheduled: PackedStringArray = SkeletonGameState.qinghe_town_present_npc_ids(state)
	var out: Array = []
	for npc in QingheTownLayout.visible_npcs(_site_id, _floor_id):
		var npc_id := String(npc["id"])
		if not SkeletonGameState.QINGHE_SCHEDULED_NPCS.has(npc_id) or scheduled.has(npc_id):
			out.append(npc)
	return out


func _draw_projection_actor(canvas: CanvasItem, art_kind: String, pos: Vector2, column: int, row: int = 0) -> void:
	var sheet: Texture2D = ACTOR_SHEETS.get(art_kind, null)
	if art_kind == "ambient":
		sheet = AMBIENT_SHEETS[posmod(column, AMBIENT_SHEETS.size())]
	if sheet == null:
		return
	_draw_actor_texture(canvas, sheet, pos, 0, row)


func _draw_actor_texture(canvas: CanvasItem, sheet: Texture2D, pos: Vector2, column: int, row: int) -> void:
	var source := Rect2(column * ACTOR_CELL, row * ACTOR_CELL, ACTOR_CELL, ACTOR_CELL)
	canvas.draw_texture_rect_region(sheet, Rect2((pos - ACTOR_PIVOT).round(), Vector2(ACTOR_CELL, ACTOR_CELL)), source)
