class_name SkeletonQingheJournal
extends Control

signal closed()
signal equip_requested(item_id: String)
signal unequip_requested(slot: String)
signal consume_requested(item_id: String)
signal market_requested(side: String, item_id: String)
signal rich_market_requested(request: Dictionary)
signal build_workspace_requested()
signal a_he_tea_requested()
signal qinghe_inn_rest_requested()
signal town_exit_requested()

const Ui = preload("res://assets/themes/jianghu_ui.gd")
const FONT: Font = Ui.BODY_FONT
const PLAYER_SHEET: Texture2D = preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_chen_yu.png")
const PAGE_ROLE := 0
const PAGE_EQUIPMENT := 1
const PAGE_INVENTORY := 2
const PAGE_SETTINGS := 3
const PAGE_LIVING := 4
const PAGE_TRAVEL := 5
const PAGE_LEDGER := 6
const TAB_SPECS := [
	{"page": PAGE_ROLE, "text_key": "journal_tab_role"},
	{"page": PAGE_EQUIPMENT, "text_key": "journal_tab_equipment"},
	{"page": PAGE_INVENTORY, "text_key": "journal_tab_inventory"},
	{"page": PAGE_LIVING, "text_key": "journal_tab_living"},
	{"page": PAGE_TRAVEL, "text_key": "journal_living_exit"},
	{"page": PAGE_LEDGER, "text_key": "journal_living_receipts"},
	{"page": PAGE_SETTINGS, "text_key": "journal_tab_settings"},
]
const FOCUS_KEY_META := "journal_focus_key"
const RECEIPT_RECENT_LIMIT := 3
const UI_THEME: Theme = preload("res://assets/themes/jianghu_theme.tres")
const FOCUS_REFLOW_FRAME_LIMIT := 12
# Original production pack, explicit known display rows only; unknown content stays text.
const RICH_MARKET_ICONS := {
	"buy:market.qinghe.basic_headwrap": preload("res://assets/build_workspace_v1/icons/gear.basic.head.png"),
	"buy:market.qinghe.basic_bracers": preload("res://assets/build_workspace_v1/icons/gear.basic.wrist.png"),
	"buy:market.qinghe.basic_gloves": preload("res://assets/build_workspace_v1/icons/gear.basic.gloves.png"),
	"buy:market.qinghe.basic_belt": preload("res://assets/build_workspace_v1/icons/gear.basic.belt.png"),
	"buy:market.qinghe.basic_shoes": preload("res://assets/build_workspace_v1/icons/gear.basic.feet.png"),
	"buy:market.qinghe.basic_cloak": preload("res://assets/build_workspace_v1/icons/gear.basic.cloak.png"),
	"buy:market.qinghe.basic_necklace": preload("res://assets/build_workspace_v1/icons/gear.basic.neck.png"),
	"buy:market.qinghe.basic_ring": preload("res://assets/build_workspace_v1/icons/gear.basic.ring.png"),
	"buy:market.qinghe.basic_talisman": preload("res://assets/build_workspace_v1/icons/gear.basic.talisman.png"),
	"buy:market.qinghe.tieyi_feet_quick": preload("res://assets/build_workspace_v1/icons/gear.tieyi.feet.png"),
	"buy:market.qinghe.tieyi_feet_thick": preload("res://assets/build_workspace_v1/icons/gear.tieyi.feet.png"),
	"buy:market.qinghe.tieyi_head": preload("res://assets/build_workspace_v1/icons/gear.tieyi.head.png"),
	"buy:market.qinghe.tieyi_wrist": preload("res://assets/build_workspace_v1/icons/gear.tieyi.wrist.png"),
	"buy:market.qinghe.tieyi_belt": preload("res://assets/build_workspace_v1/icons/gear.tieyi.belt.png"),
	"buy:market.qinghe.qingzhu_head": preload("res://assets/build_workspace_v1/icons/gear.qingzhu.head.png"),
	"buy:market.qinghe.qingzhu_gloves": preload("res://assets/build_workspace_v1/icons/gear.qingzhu.gloves.png"),
	"buy:market.qinghe.qingzhu_feet": preload("res://assets/build_workspace_v1/icons/gear.qingzhu.feet.png"),
	"buy:market.qinghe.qingzhu_cloak": preload("res://assets/build_workspace_v1/icons/gear.qingzhu.cloak.png"),
	"buy:market.qinghe.huqishi": preload("res://assets/build_workspace_v1/icons/technique.huqishi.png"),
	"buy:market.qinghe.shouxi_jue": preload("res://assets/build_workspace_v1/icons/mindlaw.shouxi.png"),
	"buy:market.qinghe.xingxi_jue": preload("res://assets/build_workspace_v1/icons/mindlaw.xingxi.png"),
	"buy:market.qinghe.xingqi_xiaotu": preload("res://assets/build_workspace_v1/icons/meridian.xingqi.png"),
	"buy:market.qinghe.qinghe_shaobing": preload("res://assets/build_workspace_v1/icons/item.food.png"),
	"buy:market.qinghe.jinchuang_yao": preload("res://assets/build_workspace_v1/icons/item.medicine.png"),
	"buy:market.qinghe.huipo_dan": preload("res://assets/build_workspace_v1/icons/item.medicine.png"),
	"buy:item.consumable.qinghe_shaobing": preload("res://assets/build_workspace_v1/icons/item.food.png"),
	"buy:item.consumable.jinchuang_yao": preload("res://assets/build_workspace_v1/icons/item.medicine.png"),
	"buy:item.consumable.huipo_dan": preload("res://assets/build_workspace_v1/icons/item.medicine.png"),
}

var _context: Dictionary = {}
var _page := PAGE_ROLE
var _page_host: MarginContainer
var _log: Label
var _close_button: Button
var _tab_buttons: Array[Button] = []
var _living_buttons: Array[Button] = []
var _rich_market_sequence := 0
var _rich_market_side := SkeletonMarket.SIDE_BUY
var _living_pending := false
var _living_intent := ""
var _refresh_scheduled := false
var _refresh_focus_key := ""
var _focus_reveal_generation := 0
var _focus_reveal_pending := false
var _focus_reveal_target := 0
var _focus_layout_key: Array = []
var _focus_reveal_previous: Array = []
var _focus_reveal_frames := 0
var _focus_reveal_stable := 0
var _focus_reveal_tick := Callable()


func setup(context: Dictionary) -> void:
	_context = context.duplicate(true)
	if is_node_ready() and is_inside_tree() and not is_queued_for_deletion():
		if visible:
			# A visible refresh may arrive synchronously from the pressed equip/consume
			# button through Main. Defer so we never free the emitting control in its callback.
			var focus_key := _capture_page_focus_key()
			if not focus_key.is_empty():
				_refresh_focus_key = focus_key
			if not _refresh_scheduled:
				_refresh_scheduled = true
				call_deferred("_refresh_from_context", true)
		else:
			_refresh_from_context(false)


func _refresh_from_context(restore_focus := false) -> void:
	_refresh_scheduled = false
	_living_pending = false
	_living_intent = ""
	var focus_key := _refresh_focus_key
	_refresh_focus_key = ""
	if not is_inside_tree() or is_queued_for_deletion():
		return
	var restore_page_focus := restore_focus and visible
	if restore_page_focus:
		var owner := get_viewport().gui_get_focus_owner()
		if owner != null and not _page_host.is_ancestor_of(owner):
			# Navigation or an external control won focus while refresh was queued.
			# Rebuilding page content must not restore the older action over it.
			restore_page_focus = false
		else:
			var current_key := _capture_page_focus_key()
			if not current_key.is_empty():
				focus_key = current_key
	_render_page()
	_render_log()
	if restore_page_focus:
		if not _focus_page_action(focus_key):
			_focus_navigation_fallback()


func _ready() -> void:
	visibility_changed.connect(_on_visibility_changed)
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	var shade := ColorRect.new()
	shade.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	shade.color = Color(0.025, 0.035, 0.04, 0.82)
	shade.mouse_filter = Control.MOUSE_FILTER_STOP
	add_child(shade)

	var panel := PanelContainer.new()
	panel.name = "JournalPaper"
	panel.position = Vector2(36, 28)
	panel.size = Vector2(568, 304)
	panel.clip_contents = true
	panel.add_theme_stylebox_override("panel", _panel_style(Ui.SURFACE, Ui.BRASS, 1))
	add_child(panel)

	var margin := MarginContainer.new()
	for side in ["margin_left", "margin_top", "margin_right", "margin_bottom"]:
		margin.add_theme_constant_override(side, 10)
	panel.add_child(margin)
	var stack := VBoxContainer.new()
	stack.add_theme_constant_override("separation", 6)
	margin.add_child(stack)

	var header := HBoxContainer.new()
	header.add_theme_constant_override("separation", 8)
	stack.add_child(header)
	var title := _label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_title"]), 24, Color("e9dcb5"))
	title.custom_minimum_size = Vector2(96, 28)
	header.add_child(title)
	var spacer := Control.new()
	spacer.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(spacer)
	_close_button = _button(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_close"]))
	_close_button.custom_minimum_size = Vector2(54, 28)
	_close_button.pressed.connect(func() -> void: closed.emit())
	header.add_child(_close_button)

	var body := HBoxContainer.new()
	body.add_theme_constant_override("separation", 8)
	body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	stack.add_child(body)
	var rail := VBoxContainer.new()
	rail.name = "JournalRail"
	rail.custom_minimum_size = Vector2(96, 0)
	rail.add_theme_constant_override("separation", 3)
	body.add_child(rail)
	for spec in TAB_SPECS:
		var page := int(spec["page"])
		var tab := _button(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[spec["text_key"]]))
		tab.custom_minimum_size = Vector2(96, 28)
		tab.theme_type_variation = &"TownTabButton"
		tab.set_meta("journal_page", page)
		tab.pressed.connect(_show_page.bind(page))
		rail.add_child(tab)
		_tab_buttons.append(tab)

	_page_host = MarginContainer.new()
	_page_host.custom_minimum_size = Vector2(0, 236)
	_page_host.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_page_host.size_flags_vertical = Control.SIZE_EXPAND_FILL
	for side in ["margin_left", "margin_top", "margin_right", "margin_bottom"]:
		_page_host.add_theme_constant_override(side, 8)
	body.add_child(_page_host)
	_render_page()
	_render_log()


func _input(event: InputEvent) -> void:
	if not visible:
		return
	if event.is_action_pressed(&"ui_cancel"):
		get_viewport().set_input_as_handled()
		closed.emit()
		return
	var direction := 0
	if event.is_action_pressed(&"ui_down") or event.is_action_pressed(&"ui_right"):
		direction = 1
	elif event.is_action_pressed(&"ui_up") or event.is_action_pressed(&"ui_left"):
		direction = -1
	if direction != 0:
		get_viewport().set_input_as_handled()
		if not event.is_echo():
			_focus_step(direction)
		return
	if not event is InputEventKey:
		return
	var key := event as InputEventKey
	if key.keycode == KEY_TAB and key.pressed:
		get_viewport().set_input_as_handled()
		if key.echo:
			return
		_focus_step(-1 if key.shift_pressed else 1)
	elif key.keycode == KEY_E or key.echo:
		get_viewport().set_input_as_handled()


func _focus_step(direction: int) -> void:
	var choices: Array[Button] = []
	for node in find_children("*", "Button", true, false):
		var button := node as Button
		if button.is_visible_in_tree() and not button.disabled and button.focus_mode != Control.FOCUS_NONE:
			choices.append(button)
	if not choices.is_empty():
		var index := choices.find(get_viewport().gui_get_focus_owner())
		choices[posmod(index + direction, choices.size())].grab_focus()


func focus_first() -> void:
	# Explicit open/tab navigation preserves the established active-tab focus contract.
	# Context refreshes use `_focus_page_action` below and never land on this disabled tab.
	for tab in _tab_buttons:
		if int(tab.get_meta("journal_page", -1)) == _page:
			tab.grab_focus()
			return


func _capture_page_focus_key() -> String:
	if _page_host == null:
		return ""
	var owner := get_viewport().gui_get_focus_owner()
	if owner == null or not _page_host.is_ancestor_of(owner):
		return ""
	return String(owner.get_meta(FOCUS_KEY_META, ""))


func _focus_page_action(focus_key: String) -> bool:
	if not visible or _page_host == null:
		return false
	var fallback: Button = null
	for node in _page_host.find_children("*", "Button", true, false):
		var button := node as Button
		if button == null or button.disabled or button.focus_mode == Control.FOCUS_NONE \
				or not button.is_visible_in_tree():
			continue
		if fallback == null:
			fallback = button
		if not focus_key.is_empty() and String(button.get_meta(FOCUS_KEY_META, "")) == focus_key:
			button.grab_focus()
			return true
	if fallback != null:
		fallback.grab_focus()
		return true
	return false


func _focus_navigation_fallback() -> void:
	for tab in _tab_buttons:
		if not tab.disabled and tab.focus_mode != Control.FOCUS_NONE and tab.is_visible_in_tree():
			tab.grab_focus()
			return
	if _close_button != null and not _close_button.disabled \
			and _close_button.focus_mode != Control.FOCUS_NONE and _close_button.is_visible_in_tree():
		_close_button.grab_focus()


## Local focus identity survives a host-owned workspace mounted above this journal.
func page_focus_key() -> String:
	return _capture_page_focus_key()


func restore_page_focus(key: String) -> void:
	if not _focus_page_action(key):
		focus_first()


func current_page() -> int:
	return _page


func _show_page(page: int) -> void:
	if page < PAGE_ROLE or page > PAGE_LEDGER:
		return
	_page = page
	_render_page()
	focus_first()


func open_equipment_page() -> void:
	_show_page(PAGE_EQUIPMENT)


func open_living_page() -> void:
	_show_page(PAGE_LIVING)


func open_inventory_page() -> void:
	_show_page(PAGE_INVENTORY)


func _render_page() -> void:
	if not is_inside_tree() or is_queued_for_deletion():
		return
	if _page_host == null:
		return
	_cancel_focus_reveal()
	var focus_owner := get_viewport().gui_get_focus_owner()
	if focus_owner != null and _page_host.is_ancestor_of(focus_owner):
		focus_owner.release_focus()
	for child in _page_host.get_children():
		child.free()
	_living_buttons.clear()
	_log = null
	for tab in _tab_buttons:
		var active := int(tab.get_meta("journal_page", -1)) == _page
		tab.disabled = false
		tab.theme_type_variation = &"TownTabActiveButton" if active else &"TownTabButton"
		_style_paper_button(tab, active)
	match _page:
		PAGE_ROLE:
			_page_host.add_child(_role_page())
		PAGE_EQUIPMENT:
			_page_host.add_child(_equipment_page())
		PAGE_INVENTORY:
			_page_host.add_child(_inventory_page())
		PAGE_SETTINGS:
			_page_host.add_child(_settings_page())
		PAGE_LIVING:
			_page_host.add_child(_living_page())
		PAGE_TRAVEL:
			_page_host.add_child(_travel_page())
		PAGE_LEDGER:
			_page_host.add_child(_ledger_page())
	for node in _page_host.find_children("*", "Container", true, false):
		(node as Container).sort_children.connect(_on_page_layout_changed)


func _role_page() -> Control:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 12)
	var portrait_box := VBoxContainer.new()
	portrait_box.custom_minimum_size = Vector2(128, 0)
	# 32x48 walk cell at an exact 3x: 96x144. The old 96x116 box forced 2.41x and
	# smeared every pixel of the only portrait in the game.
	var plate := PanelContainer.new()
	var plate_style := StyleBoxFlat.new()
	plate_style.bg_color = Ui.INK
	plate_style.set_border_width_all(1)
	plate_style.border_color = Ui.BRASS
	plate_style.set_content_margin_all(4)
	plate.add_theme_stylebox_override("panel", plate_style)
	plate.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	var portrait := TextureRect.new()
	var atlas := AtlasTexture.new()
	atlas.atlas = PLAYER_SHEET
	atlas.region = Rect2(8, 0, 32, 48)
	portrait.texture = atlas
	portrait.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	portrait.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	portrait.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	portrait.custom_minimum_size = Vector2(96, 144)
	plate.add_child(portrait)
	portrait_box.add_child(plate)
	var role_copy := "陈羽 · 行者" if _is_true(_context.get("build_workspace_ready", false)) \
		else String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_role_name"])
	var role_name := _label(role_copy, 14, Color("f0d39a"))
	role_name.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	portrait_box.add_child(role_name)
	row.add_child(portrait_box)

	var facts := VBoxContainer.new()
	facts.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var state: Dictionary = _context.get("state", {})
	var player: Dictionary = state.get("player", {})
	var stats: Dictionary = player.get("stats", {})
	var record: Dictionary = state.get("record", {})
	var loadout_id := String(player.get("loadout_id", ""))
	var build_name := String(SkeletonBattleLog.BUILD_NAME.get(loadout_id, loadout_id))
	facts.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_hp"]) % [
		int(stats.get("hp", 0)), int(player.get("hp_max", 0))], 14, Color("f2dfb3")))
	facts.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_build"]) % build_name, 12))
	var grid := GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation", 24)
	grid.add_theme_constant_override("v_separation", 4)
	for entry in [
		["journal_stat_attack", "attack"], ["journal_stat_defense", "defense"],
		["journal_stat_speed", "speed"], ["journal_stat_evasion", "evasion"],
		["journal_stat_inner", "inner"], ["journal_stat_stamina", "stamina"],
	]:
		var stat_label := _label(
			String(SkeletonBattleLog.QINGHE_TOWN_TEXT[entry[0]]) % int(stats.get(entry[1], 0)), 12)
		stat_label.custom_minimum_size = Vector2(96, 18)
		stat_label.autowrap_mode = TextServer.AUTOWRAP_OFF
		grid.add_child(stat_label)
	facts.add_child(grid)
	facts.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_record"]) % [
		int(record.get("wins", 0)), int(record.get("losses", 0)), int(record.get("loss_streak", 0))], 12, Color("d4bc86")))
	var battle_copy := "战斗：实时 ACT；暂停或理牌时冻结。手动、辅助与自动共用同一套战斗规则。" \
		if _is_true(_context.get("build_workspace_ready", false)) \
		else String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_auto_battle"])
	facts.add_child(_label(battle_copy, 10, Color("91a18e")))
	row.add_child(facts)
	return row


func _equipment_page() -> Control:
	if _is_true(_context.get("build_workspace_ready", false)):
		var content := VBoxContainer.new()
		content.add_theme_constant_override("separation", 8)
		content.add_child(_label("行装与武学", 14, Color("f0d39a")))
		content.add_child(_label("比较装备、研习典籍，保存并应用自己的构筑。", 12))
		var open := _button("打开构筑")
		open.set_meta(FOCUS_KEY_META, "build:workspace")
		open.pressed.connect(func() -> void:
			if _button_eligible(open) and _is_true(_context.get("build_workspace_ready", false)):
				build_workspace_requested.emit())
		content.add_child(open)
		return _scroll_page(content)
	var row := VBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	var worn := VBoxContainer.new()
	worn.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_equipped_title"]), 13, Color("f0d39a")))
	var equipped_v: Variant = _context.get("equipped_rows", [])
	if equipped_v is Array:
		for value in equipped_v as Array:
			if not value is Dictionary:
				continue
			var entry: Dictionary = value
			var slot := String(entry.get("slot", ""))
			var slot_name := String(SkeletonBattleLog.EQUIP_SLOT_TEXT.get(slot, slot))
			var item_name := String(entry.get("display_name", ""))
			if item_name.is_empty():
				worn.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_equipped_empty"]) % slot_name, 11))
			else:
				var unequip := _button(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_unequip"]) % [slot_name, item_name])
				unequip.pressed.connect(func() -> void:
					if _button_eligible(unequip): unequip_requested.emit(slot))
				worn.add_child(unequip)
	row.add_child(worn)

	var available := VBoxContainer.new()
	available.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	available.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_equipment_title"]), 13, Color("f0d39a")))
	var choices := VBoxContainer.new()
	choices.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var choice_count := 0
	var equippables_v: Variant = _context.get("equippables", [])
	if equippables_v is Array:
		for value in equippables_v as Array:
			if not value is Dictionary:
				continue
			var entry: Dictionary = value
			var item_id := String(entry.get("id", ""))
			var slot := String(entry.get("slot", ""))
			if item_id.is_empty() or slot.is_empty():
				continue
			var equip := _button(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_equip"]) % [
				String(entry.get("display_name", item_id)),
				String(SkeletonBattleLog.EQUIP_SLOT_TEXT.get(slot, slot)),
				SkeletonWorldScreen._preview_text(entry.get("stat_preview", {})),
			])
			equip.pressed.connect(func() -> void:
				if _button_eligible(equip): equip_requested.emit(item_id))
			choices.add_child(equip)
			choice_count += 1
	if choice_count == 0:
		choices.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_equipment_none"]), 11))
	available.add_child(choices)
	row.add_child(available)
	return _scroll_page(row)


func _inventory_page() -> Control:
	var row := VBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	var items := VBoxContainer.new()
	items.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_inventory_title"]), 13, Color("f0d39a")))
	var rows_v: Variant = _context.get("inventory_rows", [])
	var row_count := 0
	if rows_v is Array:
		for value in rows_v as Array:
			if not value is Dictionary:
				continue
			var entry: Dictionary = value
			items.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_inventory_row"]) % [
				String(entry.get("display_name", entry.get("id", ""))), int(entry.get("count", 0))], 11))
			row_count += 1
	if row_count == 0:
		items.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_inventory_none"]), 11))
	var state: Dictionary = _context.get("state", {})
	var inventory: Dictionary = state.get("inventory", {})
	var learned_v: Variant = inventory.get("learned_skills", [])
	var learned_count := (learned_v as Array).size() if learned_v is Array else 0
	items.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_learned_count"]) % learned_count, 11, Color("91a18e")))
	row.add_child(items)

	var medicine := VBoxContainer.new()
	medicine.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	medicine.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_medicine_title"]), 13, Color("f0d39a")))
	var consumables_v: Variant = _context.get("consumables", [])
	var medicine_count := 0
	if consumables_v is Array:
		for value in consumables_v as Array:
			if not value is Dictionary:
				continue
			var entry: Dictionary = value
			var item_id := String(entry.get("id", ""))
			if item_id.is_empty():
				continue
			var consume := _button(SkeletonWorldScreen._consume_text(entry, false))
			consume.disabled = not _is_true(entry.get("usable", false))
			consume.pressed.connect(func() -> void:
				if _button_eligible(consume): consume_requested.emit(item_id))
			medicine.add_child(consume)
			medicine_count += 1
	if medicine_count == 0:
		medicine.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_medicine_none"]), 11))
	row.add_child(medicine)
	return _scroll_page(row)


func _settings_page() -> Control:
	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", 8)
	box.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_settings_title"]), 14, Color("f0d39a")))
	box.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_settings_runtime"]), 11, Color("91a18e")))
	var bus := AudioServer.get_bus_index("Master")
	var muted := bus >= 0 and AudioServer.is_bus_mute(bus)
	var mute := _button(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
		"journal_unmute" if muted else "journal_mute"]))
	mute.pressed.connect(_toggle_mute)
	box.add_child(mute)
	box.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_controls"]), 11))
	var battle_controls := "战斗操作以现场提示为准：移动、普攻、格挡、使用头牌与调整牌序；暂停后可从容理牌。" \
		if _is_true(_context.get("build_workspace_ready", false)) \
		else String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_battle_controls"])
	box.add_child(_label(battle_controls, 11, Color("d4bc86")))
	return box


## Sparse composition of Main-projected living DTOs.  This page neither reads catalogues nor
## derives prices, healing, travel cost or locality rules; it only renders the supplied facts and
## emits the same item-id / zero-argument intents already owned by Town and Main.
func _living_page() -> Control:
	if _is_true(_context.get("build_workspace_ready", false)):
		return _rich_living_page()
	var scroll := ScrollContainer.new()
	# This screen owns one layout-aware reveal path; avoid racing the engine's
	# early follow-focus sort against refreshed wrapping/column geometry.
	scroll.follow_focus = false
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	var content := VBoxContainer.new()
	content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	content.add_theme_constant_override("separation", 6)
	scroll.add_child(content)
	content.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_living_title"]),
		14, Color("f0d39a")))

	var living_v: Variant = _context.get("living", null)
	if not living_v is Dictionary:
		content.add_child(_label(String(
			SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_living_unavailable"]), 11))
		return scroll
	var living := living_v as Dictionary
	var vitals_v: Variant = living.get("vitals", null)
	if vitals_v is Dictionary:
		var vitals := vitals_v as Dictionary
		content.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
			"journal_living_vitals"]) % [
			int(vitals.get("hp", 0)), int(vitals.get("hp_max", 0)),
			int(vitals.get("satiety", 0)), int(vitals.get("coin", 0)),
		], 12, Color("f2dfb3")))

	var columns := HBoxContainer.new()
	columns.add_theme_constant_override("separation", 10)
	content.add_child(columns)
	var daily := VBoxContainer.new()
	daily.custom_minimum_size = Vector2(244, 0)
	daily.add_theme_constant_override("separation", 4)
	columns.add_child(daily)

	var equipment := _button(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
		"journal_living_gear"]) % int(living.get("equipment_count", 0)))
	equipment.set_meta(FOCUS_KEY_META, "living:equipment")
	equipment.pressed.connect(_defer_page.bind(PAGE_EQUIPMENT))
	daily.add_child(equipment)
	var food := _button(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
		"journal_living_food"]) % int(living.get("consumable_count", 0)))
	food.set_meta(FOCUS_KEY_META, "living:inventory")
	food.pressed.connect(_defer_page.bind(PAGE_INVENTORY))
	daily.add_child(food)

	var locality_v: Variant = living.get("locality", null)
	var locality: Dictionary = locality_v if locality_v is Dictionary else {}
	var tea_v: Variant = living.get("tea", null)
	var tea: Dictionary = tea_v if tea_v is Dictionary else {}
	_add_living_action(daily, String(tea.get("label", SkeletonBattleLog.QINGHE_TOWN_TEXT[
		"journal_living_tea"])), _is_true(tea.get("available", false)),
		_is_true(locality.get("tea", false)), _request_a_he_tea, "living:tea")
	var rest_v: Variant = living.get("rest", null)
	var rest: Dictionary = rest_v if rest_v is Dictionary else {}
	var rest_quote := _label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["qinghe_inn_rest_quote"]))
	daily.add_child(rest_quote)
	_add_living_action(daily, String(rest.get("label", SkeletonBattleLog.QINGHE_TOWN_TEXT[
		"journal_living_rest"])), _is_true(rest.get("available", false)),
		_is_true(locality.get("rest", false)), _request_inn_rest, "living:rest")
	_living_buttons.back().set_meta("journal_required_reading", rest_quote)
	var market_box := VBoxContainer.new()
	market_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	market_box.add_theme_constant_override("separation", 4)
	columns.add_child(market_box)
	market_box.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
		"journal_living_market"]), 13, Color("f0d39a")))
	var market_v: Variant = living.get("market", null)
	var market: Dictionary = market_v if market_v is Dictionary else {}
	_add_market_projection(market_box, market, _is_true(locality.get("market", false)))
	return scroll


## Rich living keeps services and quote navigation stationary while only goods scroll.
## All values still come from Main's closed projection; tab choice is local view state.
func _rich_living_page() -> Control:
	var content := VBoxContainer.new()
	content.name = "RichLivingPage"
	content.add_theme_constant_override("separation", 6)
	var living_v: Variant = _context.get("living", null)
	if not living_v is Dictionary:
		content.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
			"journal_living_unavailable"]), 12))
		return content
	var living := living_v as Dictionary
	var vitals_v: Variant = living.get("vitals", null)
	if vitals_v is Dictionary:
		var vitals := vitals_v as Dictionary
		var reading := _label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
			"journal_living_vitals"]) % [
			int(vitals.get("hp", 0)), int(vitals.get("hp_max", 0)),
			int(vitals.get("satiety", 0)), int(vitals.get("coin", 0)),
		], 12, Color("f2dfb3"))
		reading.name = "RichLivingVitals"
		content.add_child(reading)

	var locality_v: Variant = living.get("locality", null)
	var locality: Dictionary = locality_v if locality_v is Dictionary else {}
	var columns := HBoxContainer.new()
	columns.add_theme_constant_override("separation", 8)
	columns.size_flags_vertical = Control.SIZE_EXPAND_FILL
	content.add_child(columns)

	var services_panel := _rich_paper_section()
	services_panel.name = "RichServices"
	services_panel.custom_minimum_size.x = 128
	columns.add_child(services_panel)
	var services_stack := VBoxContainer.new()
	services_stack.add_theme_constant_override("separation", 5)
	services_panel.add_child(services_stack)
	services_stack.add_child(_label("市集服务", 12, Color("f0d39a")))
	var daily := VBoxContainer.new()
	daily.add_theme_constant_override("separation", 5)
	var services_scroll := _scroll_page(daily)
	services_scroll.name = "RichServiceScroll"
	services_stack.add_child(services_scroll)
	var equipment := _button("行装配置\n持有 %d 件" % int(living.get("equipment_count", 0)))
	equipment.set_meta(FOCUS_KEY_META, "living:equipment")
	equipment.pressed.connect(_defer_page.bind(PAGE_EQUIPMENT))
	daily.add_child(equipment)
	var food := _button("背包补给\n可用 %d 件" % int(living.get("consumable_count", 0)))
	food.set_meta(FOCUS_KEY_META, "living:inventory")
	food.pressed.connect(_defer_page.bind(PAGE_INVENTORY))
	daily.add_child(food)
	var tea_v: Variant = living.get("tea", null)
	var tea: Dictionary = tea_v if tea_v is Dictionary else {}
	_add_living_action(daily, String(tea.get("label", SkeletonBattleLog.QINGHE_TOWN_TEXT[
		"journal_living_tea"])), _is_true(tea.get("available", false)),
		_is_true(locality.get("tea", false)), _request_a_he_tea, "living:tea")
	var rest_v: Variant = living.get("rest", null)
	var rest: Dictionary = rest_v if rest_v is Dictionary else {}
	var rest_quote := _label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["qinghe_inn_rest_quote"]))
	daily.add_child(rest_quote)
	_add_living_action(daily, String(rest.get("label", SkeletonBattleLog.QINGHE_TOWN_TEXT[
		"journal_living_rest"])), _is_true(rest.get("available", false)),
		_is_true(locality.get("rest", false)), _request_inn_rest, "living:rest")
	_living_buttons.back().set_meta("journal_required_reading", rest_quote)

	var market_panel := _rich_paper_section()
	market_panel.name = "RichGoods"
	market_panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	columns.add_child(market_panel)
	var market_stack := VBoxContainer.new()
	market_stack.add_theme_constant_override("separation", 5)
	market_panel.add_child(market_stack)
	var tabs := HBoxContainer.new()
	tabs.add_theme_constant_override("separation", 4)
	market_stack.add_child(tabs)
	var title := _label("市集货物", 12, Color("f0d39a"))
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	tabs.add_child(title)
	var side_group := ButtonGroup.new()
	for side: String in [SkeletonMarket.SIDE_BUY, SkeletonMarket.SIDE_SELL]:
		var tab := _button("购入" if side == SkeletonMarket.SIDE_BUY else "售出")
		tab.custom_minimum_size.x = 48
		tab.toggle_mode = true
		tab.button_group = side_group
		tab.button_pressed = side == _rich_market_side
		tab.set_meta(FOCUS_KEY_META, "rich_market_side:" + side)
		_style_paper_button(tab, side == _rich_market_side)
		tab.pressed.connect(_select_rich_market_side.bind(side, tab))
		tabs.add_child(tab)
		_living_buttons.append(tab)
	var goods := VBoxContainer.new()
	goods.add_theme_constant_override("separation", 5)
	var goods_scroll := _scroll_page(goods)
	goods_scroll.name = "RichMarketScroll"
	market_stack.add_child(goods_scroll)
	_add_rich_market_projection(goods, _rich_market_projection(),
		_is_true(locality.get("market", false)))
	var hint := _label("方向键移动 · A 确认 · B 返回", 12, Color("91a18e"))
	hint.name = "RichLivingControls"
	content.add_child(hint)
	return content


func _rich_paper_section() -> PanelContainer:
	var panel := PanelContainer.new()
	var style := _panel_style(Ui.INK, Ui.LINE, 1)
	style.set_content_margin_all(5)
	panel.add_theme_stylebox_override("panel", style)
	return panel


func _select_rich_market_side(side: String, button: Button) -> void:
	if side not in [SkeletonMarket.SIDE_BUY, SkeletonMarket.SIDE_SELL] \
			or _page != PAGE_LIVING or _living_pending \
			or not _is_true(_context.get("build_workspace_ready", false)) \
			or not _button_commit_ready(button):
		return
	if _rich_market_side == side:
		return
	_rich_market_side = side
	button.grab_focus()
	_refresh_focus_key = "rich_market_side:" + side
	_refresh_scheduled = true
	# Do not free the emitting tab or reconstruct a pending transaction in its callback.
	call_deferred("_refresh_from_context", true)


func _travel_page() -> Control:
	var content := VBoxContainer.new()
	content.add_theme_constant_override("separation", 8)
	content.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
		"journal_living_exit"]), 14, Color("e9dcb5")))
	var living_v: Variant = _context.get("living", null)
	if not living_v is Dictionary:
		content.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
			"journal_living_unavailable"]), 12))
		return _scroll_page(content)
	var living := living_v as Dictionary
	var locality_v: Variant = living.get("locality", null)
	var locality: Dictionary = locality_v if locality_v is Dictionary else {}
	var exit_v: Variant = living.get("exit", null)
	var exit_offer: Dictionary = exit_v if exit_v is Dictionary else {}
	_add_living_action(content, String(exit_offer.get("label",
		SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_living_exit"])),
		_exit_available(exit_offer), _is_true(locality.get("exit", false)),
		_request_town_exit, "travel:exit")
	return _scroll_page(content)


func _ledger_page() -> Control:
	var scroll := ScrollContainer.new()
	scroll.follow_focus = false
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	var content := VBoxContainer.new()
	content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	content.add_theme_constant_override("separation", 8)
	scroll.add_child(content)
	content.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
		"journal_living_receipts"]), 14, Color("e9dcb5")))
	_log = _label(_ledger_text(), 12, Color("d3c39a"))
	# Receipt hashes are authority-bearing text; arbitrary wrapping keeps every byte visible
	# without enabling a horizontal scroll surface or inserting display truncation.
	_log.autowrap_mode = TextServer.AUTOWRAP_ARBITRARY
	content.add_child(_log)
	return scroll


func _defer_page(page: int) -> void:
	call_deferred("_show_page", page)


func _add_living_action(host: VBoxContainer, display_text: String, canonical_available: bool,
		local_available: bool, callback: Callable, focus_key: String) -> void:
	var status_key := "journal_living_unavailable"
	if canonical_available:
		status_key = "journal_living_available" if local_available else "journal_living_locality"
	var button := _button(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
		"journal_living_action_status"]) % [
		display_text,
		String(SkeletonBattleLog.QINGHE_TOWN_TEXT[status_key]),
	])
	button.disabled = not canonical_available or not local_available
	button.focus_mode = Control.FOCUS_NONE if button.disabled else Control.FOCUS_ALL
	button.set_meta(FOCUS_KEY_META, focus_key)
	button.pressed.connect(callback)
	host.add_child(button)
	_living_buttons.append(button)


func _is_true(value: Variant) -> bool:
	return typeof(value) == TYPE_BOOL and value == true


func _exit_available(projected: Dictionary) -> bool:
	var offer_v: Variant = projected.get("offer", null)
	if not offer_v is Dictionary:
		return false
	var offer := offer_v as Dictionary
	var terminal_v: Variant = offer.get("terminal_on_arrival", false)
	return _is_true(offer.get("allowed", false)) \
		and typeof(terminal_v) == TYPE_BOOL and not terminal_v \
		and typeof(projected.get("exit_id", null)) == TYPE_STRING \
		and not String(projected["exit_id"]).is_empty() \
		and typeof(projected.get("target_id", null)) == TYPE_STRING \
		and not String(projected["target_id"]).is_empty()


## Closed display rows carry no offer, instance selection or canonical price authority.
func _rich_market_projection() -> Dictionary:
	var living_v: Variant = _context.get("living", null)
	if not living_v is Dictionary:
		return {}
	var market_v: Variant = living_v.get("rich_market", null)
	if not market_v is Dictionary:
		return {}
	var market := market_v as Dictionary
	if market.size() != 5 or typeof(market.get("schema_version")) != TYPE_INT \
			or market.get("schema_version") != 1 or not market.get("rows") is Array:
		return {}
	for key in ["session_id", "base_binding", "content_binding"]:
		if typeof(market.get(key)) != TYPE_STRING or String(market[key]).is_empty():
			return {}
	return market


func _valid_rich_market_row(row: Dictionary) -> bool:
	if row.size() != 7 or typeof(row.get("price")) != TYPE_INT or int(row["price"]) < 0 \
			or typeof(row.get("enabled")) != TYPE_BOOL:
		return false
	for key in ["row_id", "label", "detail", "reason", "quote_binding"]:
		if typeof(row.get(key)) != TYPE_STRING:
			return false
	return not String(row["row_id"]).is_empty() and not String(row["label"]).is_empty() \
		and not String(row["quote_binding"]).is_empty()


func _add_rich_market_projection(host: VBoxContainer, market: Dictionary,
		local_available: bool) -> void:
	if market.is_empty():
		host.add_child(_label("市集报价暂不可用", 11))
		return
	if not local_available:
		host.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
			"journal_living_market_locality"]), 10, Color("91a18e")))
	var counts := {}
	for value in market["rows"]:
		if value is Dictionary and _valid_rich_market_row(value):
			var identity := String(value["row_id"])
			counts[identity] = int(counts.get(identity, 0)) + 1
	var count := 0
	for value in market["rows"]:
		if not value is Dictionary or not _valid_rich_market_row(value):
			continue
		var row := value as Dictionary
		var row_id := String(row["row_id"])
		# Main's display row namespace supplies the grouping, never trade authority.
		# The full opaque identity and quote binding are returned unchanged on press.
		if counts.get(row_id, 0) != 1 or not row_id.begins_with(_rich_market_side + ":"):
			continue
		var enabled := _is_true(row["enabled"]) and local_available
		var card := _rich_paper_section()
		host.add_child(card)
		var row_stack := VBoxContainer.new()
		row_stack.add_theme_constant_override("separation", 3)
		card.add_child(row_stack)
		var heading := HBoxContainer.new()
		heading.add_theme_constant_override("separation", 4)
		row_stack.add_child(heading)
		if RICH_MARKET_ICONS.has(row_id):
			var icon := TextureRect.new()
			icon.texture = RICH_MARKET_ICONS[row_id]
			icon.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
			icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
			icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
			icon.custom_minimum_size = Vector2(32, 32)
			icon.mouse_filter = Control.MOUSE_FILTER_IGNORE
			heading.add_child(icon)
		var button := _button(String(row["label"]))
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		button.disabled = not enabled
		button.focus_mode = Control.FOCUS_ALL if enabled else Control.FOCUS_NONE
		button.set_meta(FOCUS_KEY_META, "rich_market:" + row_id)
		button.pressed.connect(_request_rich_market.bind(row_id))
		heading.add_child(button)
		var price := _label("%d 文" % int(row["price"]), 12, Color("f0d39a"))
		price.custom_minimum_size.x = 42
		price.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		heading.add_child(price)
		if not String(row["detail"]).is_empty():
			row_stack.add_child(_label(String(row["detail"]), 12, Color("91a18e")))
		if not enabled and not String(row["reason"]).is_empty():
			row_stack.add_child(_label(String(row["reason"]), 12, Color("91a18e")))
		# Price, variant, quantity and availability stay inside the same exposure gate.
		button.set_meta("journal_required_reading", card)
		_living_buttons.append(button)
		count += 1
	if count == 0:
		host.add_child(_label("暂无可交易物品", 11))


func _request_rich_market(row_id: String) -> void:
	if not _is_true(_context.get("build_workspace_ready", false)):
		return
	var living_v: Variant = _context.get("living", null)
	var locality_v: Variant = living_v.get("locality", null) if living_v is Dictionary else null
	if not locality_v is Dictionary or not _is_true(locality_v.get("market", false)):
		return
	var market := _rich_market_projection()
	if market.is_empty():
		return
	var matches: Array = []
	for value in market["rows"]:
		if value is Dictionary and _valid_rich_market_row(value) and value["row_id"] == row_id:
			matches.append(value)
	if matches.size() != 1 or not _is_true(matches[0]["enabled"]) \
			or not _arm_living_intent("rich_market:" + row_id):
		return
	_rich_market_sequence += 1
	rich_market_requested.emit({
		"schema_version": 1, "session_id": market["session_id"],
		"request_id": "market.%d.%d" % [get_instance_id(), _rich_market_sequence],
		"base_binding": market["base_binding"], "content_binding": market["content_binding"],
		"row_id": row_id, "quote_binding": matches[0]["quote_binding"],
	})


func _add_market_projection(host: VBoxContainer, market: Dictionary,
		local_available: bool) -> void:
	var status := String(market.get("status", "catalog_unavailable"))
	match status:
		"open":
			host.add_child(_label(String(SkeletonBattleLog.UI["market_open"]) % [
				int(market.get("coin", 0))], 11))
		"no_access":
			host.add_child(_label(String(SkeletonBattleLog.UI["market_no_access"]), 11))
		"terminal":
			host.add_child(_label(String(SkeletonBattleLog.UI["market_terminal"]) % [
				int(market.get("coin", 0))], 11))
		_:
			host.add_child(_label(String(SkeletonBattleLog.UI[
				"market_catalog_unavailable"]), 11))
	if status != "open":
		return
	if not local_available:
		host.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
			"journal_living_market_locality"]), 10, Color("91a18e")))
	var count := 0
	count += _add_market_rows(host, market.get("buy_rows", []), SkeletonMarket.SIDE_BUY,
		local_available)
	count += _add_market_rows(host, market.get("sell_rows", []), SkeletonMarket.SIDE_SELL,
		local_available)
	if count == 0:
		host.add_child(_label(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
			"journal_living_market_none"]), 10))


func _add_market_rows(host: VBoxContainer, rows_v: Variant, expected_side: String,
		local_available: bool) -> int:
	if not rows_v is Array:
		return 0
	var count := 0
	var seen := {}
	for row_v in rows_v as Array:
		if not row_v is Dictionary:
			continue
		var row := row_v as Dictionary
		if not _valid_market_row(row, expected_side):
			continue
		var item_id := String(row["item_id"])
		if seen.has(item_id):
			continue
		seen[item_id] = true
		var enabled := _is_true(row["allowed"]) and local_available
		var reason := String(row["reason"])
		if _is_true(row["allowed"]) and not local_available:
			reason = SkeletonMarket.REASON_NO_MARKET
		var button := _button(_market_button_text(row, enabled, reason))
		button.disabled = not enabled
		button.focus_mode = Control.FOCUS_NONE if button.disabled else Control.FOCUS_ALL
		button.set_meta("market_side", expected_side)
		button.set_meta("item_id", item_id)
		button.set_meta(FOCUS_KEY_META, "market:%s:%s" % [expected_side, item_id])
		button.pressed.connect(_request_market.bind(expected_side, item_id))
		host.add_child(button)
		_living_buttons.append(button)
		count += 1
	return count


func _valid_market_row(row: Dictionary, expected_side: String) -> bool:
	for key in ["side", "item_id", "display_name", "unit_price", "allowed", "reason",
			"owned", "equipped_count", "sellable_count"]:
		if not row.has(key):
			return false
	return typeof(row["side"]) == TYPE_STRING and String(row["side"]) == expected_side \
		and typeof(row["item_id"]) == TYPE_STRING and not String(row["item_id"]).is_empty() \
		and typeof(row["display_name"]) == TYPE_STRING \
		and typeof(row["unit_price"]) == TYPE_INT and int(row["unit_price"]) >= 0 \
		and typeof(row["allowed"]) == TYPE_BOOL and typeof(row["reason"]) == TYPE_STRING \
		and typeof(row["owned"]) == TYPE_INT and typeof(row["equipped_count"]) == TYPE_INT \
		and typeof(row["sellable_count"]) == TYPE_INT


func _market_button_text(row: Dictionary, enabled: bool, reason: String) -> String:
	var side := String(row["side"])
	var item_name := String(row["display_name"])
	var unit_price := int(row["unit_price"])
	var reason_text := SkeletonWorldScreen._market_disabled_text(reason)
	if side == SkeletonMarket.SIDE_BUY:
		return String(SkeletonBattleLog.UI["market_buy"]) % [item_name, unit_price] if enabled else \
			String(SkeletonBattleLog.UI["market_buy_disabled"]) % [
				item_name, unit_price, reason_text]
	if side == SkeletonMarket.SIDE_SELL:
		var count := int(row["sellable_count"])
		return String(SkeletonBattleLog.UI["market_sell"]) % [item_name, count, unit_price] \
			if enabled else String(SkeletonBattleLog.UI["market_sell_disabled"]) % [
				item_name, count, unit_price, reason_text]
	return reason_text


func living_intent_pending(key: String) -> bool:
	var action_page_valid := _page == PAGE_LIVING and key != "exit" \
		or _page == PAGE_TRAVEL and key == "exit"
	return is_inside_tree() and is_visible_in_tree() and not is_queued_for_deletion() \
		and action_page_valid and _living_pending and _living_intent == key


func take_living_intent(key: String) -> bool:
	if not living_intent_pending(key):
		return false
	# Consume synchronously before the Main signal; deferred UI refresh is not authorization.
	_living_intent = ""
	return true


func _living_action_allowed(key: String) -> bool:
	var living_v: Variant = _context.get("living", null)
	if not living_v is Dictionary:
		return false
	var living := living_v as Dictionary
	var locality_v: Variant = living.get("locality", null)
	var action_v: Variant = living.get(key, null)
	if not locality_v is Dictionary or not _is_true((locality_v as Dictionary).get(key, false)) \
			or not action_v is Dictionary:
		return false
	return _exit_available(action_v) if key == "exit" else _is_true((action_v as Dictionary).get("available", false))


func _market_intent_allowed(side: String, item_id: String) -> bool:
	var living_v: Variant = _context.get("living", null)
	if not living_v is Dictionary:
		return false
	var living := living_v as Dictionary
	var locality_v: Variant = living.get("locality", null)
	var market_v: Variant = living.get("market", null)
	if not locality_v is Dictionary or not _is_true((locality_v as Dictionary).get("market", false)) \
			or not market_v is Dictionary:
		return false
	var market := market_v as Dictionary
	if market.get("status", "") != "open":
		return false
	var rows_v: Variant = market.get("buy_rows" if side == SkeletonMarket.SIDE_BUY else "sell_rows", null)
	if not rows_v is Array:
		return false
	for row_v in rows_v as Array:
		if row_v is Dictionary and _valid_market_row(row_v, side) \
				and String(row_v["item_id"]) == item_id:
			return row_v["allowed"] == true
	return false


func _projected_flag(projected: Dictionary, key: String) -> bool:
	return typeof(projected.get(key)) == TYPE_BOOL and bool(projected[key])


func _button_eligible(button: Button) -> bool:
	return is_instance_valid(button) and is_visible_in_tree() and not is_queued_for_deletion() \
		and not button.is_queued_for_deletion() and not _refresh_scheduled \
		and _page_host.is_ancestor_of(button) and button.is_visible_in_tree() \
		and not button.disabled and button.focus_mode != Control.FOCUS_NONE


func _button_commit_ready(button: Button) -> bool:
	if not _button_eligible(button):
		return false
	var reading: Control = button.get_meta("journal_required_reading") \
		if button.has_meta("journal_required_reading") else null
	if not _fully_exposed(button) or (reading != null and not _fully_exposed(reading)):
		_reveal_action(button)
		if button.has_focus():
			_queue_focus_reveal(button)
		return false
	return true


func _arm_living_intent(key: String) -> bool:
	var action_page_valid := _page == PAGE_LIVING and key != "exit" \
		or _page == PAGE_TRAVEL and key == "exit"
	if _living_pending or not is_inside_tree() or not is_visible_in_tree() \
			or is_queued_for_deletion() or not action_page_valid:
		return false
	var action_key := "travel:exit" if key == "exit" else ("living:" + key if key in ["tea", "rest"] else key)
	var action: Button = null
	for button in _living_buttons:
		if String(button.get_meta(FOCUS_KEY_META, "")) == action_key and _button_eligible(button):
			action = button
			break
	if action == null:
		return false
	# Neither a focus key nor text somewhere in the tree permits commitment.
	# Reveal any clipped action/quote and require a later explicit press.
	if not _button_commit_ready(action):
		return false
	var focus_key := _capture_page_focus_key()
	if not focus_key.is_empty():
		_refresh_focus_key = focus_key
	_living_pending = true
	_living_intent = key
	for button in _living_buttons:
		if is_instance_valid(button):
			button.disabled = true
			button.focus_mode = Control.FOCUS_NONE
	return true


func _request_a_he_tea() -> void:
	if _living_action_allowed("tea") and _arm_living_intent("tea"):
		a_he_tea_requested.emit()


func _request_inn_rest() -> void:
	if _living_action_allowed("rest") and _arm_living_intent("rest"):
		qinghe_inn_rest_requested.emit()


func _request_town_exit() -> void:
	if _living_action_allowed("exit") and _arm_living_intent("exit"):
		town_exit_requested.emit()


func _request_market(side: String, item_id: String) -> void:
	if side not in [SkeletonMarket.SIDE_BUY, SkeletonMarket.SIDE_SELL] \
			or item_id.is_empty() or not _market_intent_allowed(side, item_id) \
			or not _arm_living_intent("market:%s:%s" % [side, item_id]):
		return
	market_requested.emit(side, item_id)


func _living_receipt_lines(living: Dictionary) -> Array[String]:
	var lines: Array[String] = []
	var receipts_v: Variant = living.get("receipts", null)
	if receipts_v is Array:
		for value in receipts_v as Array:
			if value is String and not String(value).is_empty():
				var compact := _compact_receipt_text(String(value))
				if not compact.is_empty():
					lines.append(compact)
	var market_v: Variant = living.get("market", null)
	if market_v is Dictionary:
		var receipt_v: Variant = (market_v as Dictionary).get("receipt", null)
		if receipt_v is Dictionary:
			var text := _market_receipt_text(receipt_v as Dictionary)
			if not text.is_empty():
				lines.append(_compact_receipt_text(text))
	var recent: Array[String] = []
	for i in range(maxi(0, lines.size() - RECEIPT_RECENT_LIMIT), lines.size()):
		recent.append(lines[i])
	return recent


func _ledger_receipt_lines() -> Array[String]:
	var living_v: Variant = _context.get("living", null)
	if living_v is Dictionary:
		var living_lines := _living_receipt_lines(living_v as Dictionary)
		if not living_lines.is_empty():
			return living_lines
	var lines: Array[String] = []
	for key in ["scavenge_receipt", "a_he_tea_receipt", "qinghe_inn_rest_receipt"]:
		var value_v: Variant = _context.get(key, null)
		if value_v is String and not String(value_v).is_empty():
			lines.append(_compact_receipt_text(String(value_v)))
	for spec in [
		["qinghe_disturb_receipt", "disturb_receipt"],
		["qinghe_resident_violence_receipt", "resident_violent_receipt"],
	]:
		var receipt_v: Variant = _context.get(spec[0], null)
		if not receipt_v is Dictionary or (receipt_v as Dictionary).is_empty():
			continue
		var rendered := _crime_receipt_text(receipt_v as Dictionary, String(spec[1]))
		if not rendered.is_empty():
			lines.append(_compact_receipt_text(rendered))
	var recent: Array[String] = []
	for i in range(maxi(0, lines.size() - RECEIPT_RECENT_LIMIT), lines.size()):
		recent.append(lines[i])
	return recent


func _ledger_text() -> String:
	var state_v: Variant = _context.get("state", null)
	var state: Dictionary = state_v if state_v is Dictionary else {}
	var record_v: Variant = state.get("record", null)
	var record: Dictionary = record_v if record_v is Dictionary else {}
	var receipts := _ledger_receipt_lines()
	var history_valid := typeof(state.get("current_day")) == TYPE_INT \
		and record_v is Dictionary and typeof(record.get("wins")) == TYPE_INT \
		and typeof(record.get("losses")) == TYPE_INT
	if not history_valid:
		return "\n".join(receipts) if not receipts.is_empty() else String(
			SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_living_receipt_none"])
	var latest := String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_log_none"])
	if not receipts.is_empty():
		latest = receipts.back()
	var summary := String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_log"]) % [
		int(state.get("current_day", 0)), int(record.get("wins", 0)),
		int(record.get("losses", 0)), latest,
	]
	if receipts.size() <= 1:
		return summary
	var previous: Array[String] = []
	for i in range(receipts.size() - 1):
		previous.append(receipts[i])
	return "%s\n%s" % [summary, "\n".join(previous)]


func _crime_receipt_text(receipt: Dictionary, text_key: String) -> String:
	for key in ["crime_instance_id", "wanted_points_after", "law_heat_after", "report_hash"]:
		if not receipt.has(key):
			return ""
	if typeof(receipt["crime_instance_id"]) != TYPE_STRING \
			or typeof(receipt["wanted_points_after"]) != TYPE_INT \
			or typeof(receipt["law_heat_after"]) != TYPE_INT \
			or typeof(receipt["report_hash"]) != TYPE_STRING \
			or String(receipt["crime_instance_id"]).is_empty() \
			or String(receipt["report_hash"]).is_empty():
		return ""
	return String(SkeletonBattleLog.QINGHE_TOWN_TEXT[text_key]) % [
		String(receipt["crime_instance_id"]), int(receipt["wanted_points_after"]),
		int(receipt["law_heat_after"]), String(receipt["report_hash"]),
	]


func _compact_receipt_text(text: String) -> String:
	return text.replace("\r", " ").replace("\n", " ").strip_edges()


func _market_receipt_text(receipt: Dictionary) -> String:
	var side := String(receipt.get("side", ""))
	if side not in [SkeletonMarket.SIDE_BUY, SkeletonMarket.SIDE_SELL]:
		return ""
	return String(SkeletonBattleLog.UI["market_receipt"]) % [
		String(SkeletonBattleLog.MARKET_SIDE_TEXT.get(side, side)),
		String(receipt.get("display_name", receipt.get("item_id", ""))),
		int(receipt.get("quantity", 1)), int(receipt.get("unit_price", 0)),
		int(receipt.get("coin_before", 0)), int(receipt.get("coin_after", 0)),
	]


func _toggle_mute() -> void:
	var bus := AudioServer.get_bus_index("Master")
	if bus < 0:
		return
	AudioServer.set_bus_mute(bus, not AudioServer.is_bus_mute(bus))
	call_deferred("_render_page")


func _render_log() -> void:
	if _log == null:
		return
	_log.text = _ledger_text()


func _button(text: String) -> Button:
	var button := Button.new()
	button.text = text
	button.theme_type_variation = &"TownJournalButton"
	button.clip_text = false
	button.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	button.text_overrun_behavior = TextServer.OVERRUN_NO_TRIMMING
	button.custom_minimum_size.y = 28
	button.focus_mode = Control.FOCUS_ALL
	button.add_theme_font_override("font", FONT)
	button.add_theme_font_size_override("font_size", 12)
	button.focus_entered.connect(_reveal_focused_action.bind(button))
	_style_paper_button(button)
	return button


func _label(text: String, size := 12, _color := Color("cad5c6")) -> Label:
	var label := Label.new()
	label.text = text
	label.add_theme_font_override("font", Ui.TITLE_FONT if size >= 13 else FONT)
	var role_size: int = Ui.TITLE_SIZE if size >= 24 else Ui.HEADING_SIZE if size >= 13 else Ui.CAPTION_SIZE if size < 12 else Ui.BODY_SIZE
	label.add_theme_font_size_override("font_size", role_size)
	label.add_theme_color_override("font_color", Ui.MUTED if size < 12 else Ui.TEXT)
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	return label


func _style_paper_button(button: Button, selected := false) -> void:
	button.add_theme_stylebox_override("normal", Ui.box(Ui.RAISED if selected else Ui.SURFACE,
		Ui.BRASS if selected else Ui.LINE))
	button.add_theme_stylebox_override("hover", Ui.box(Ui.RAISED, Ui.FOCUS))
	button.add_theme_stylebox_override("pressed", Ui.box(Ui.INK, Ui.FOCUS, 2))
	button.add_theme_stylebox_override("disabled", Ui.box(Ui.DISABLED_SURFACE, Ui.LINE))
	for state in ["font_color", "font_hover_color", "font_focus_color", "font_pressed_color"]:
		button.add_theme_color_override(state, Ui.TEXT)
	button.add_theme_color_override("font_disabled_color", Ui.DISABLED)
	button.add_theme_stylebox_override("focus", Ui.focus_box())


func _scroll_page(content: Control) -> ScrollContainer:
	var scroll := ScrollContainer.new()
	scroll.follow_focus = false
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(content)
	return scroll


func _reveal_focused_action(button: Button) -> void:
	_reveal_action(button)
	_queue_focus_reveal(button)


func _cancel_focus_reveal() -> void:
	if is_inside_tree() and _focus_reveal_tick.is_valid() \
			and get_tree().process_frame.is_connected(_focus_reveal_tick):
		get_tree().process_frame.disconnect(_focus_reveal_tick)
	_focus_reveal_tick = Callable()
	_focus_reveal_generation += 1
	_focus_reveal_pending = false
	_focus_reveal_target = 0
	_focus_layout_key.clear()


func _on_visibility_changed() -> void:
	if not is_visible_in_tree():
		_cancel_focus_reveal()


func _queue_focus_reveal(button: Button) -> void:
	if not is_visible_in_tree() or not button.has_focus() or not _page_host.is_ancestor_of(button):
		return
	var instance_id := button.get_instance_id()
	if _focus_reveal_pending and _focus_reveal_target == instance_id:
		return
	_focus_reveal_generation += 1
	_focus_reveal_pending = true
	_focus_reveal_target = instance_id
	_focus_reveal_previous.clear()
	_focus_reveal_frames = 0
	_focus_reveal_stable = 0
	_schedule_focus_reveal_tick(_focus_reveal_generation, instance_id)


func _on_page_layout_changed() -> void:
	if not is_visible_in_tree():
		return
	var owner := get_viewport().gui_get_focus_owner() as Button
	if owner == null or not _page_host.is_ancestor_of(owner):
		return
	if _focus_geometry_key(owner) != _focus_layout_key:
		_queue_focus_reveal(owner)


func _focus_geometry_key(button: Button) -> Array:
	var key: Array = [button.get_instance_id()]
	var node: Node = button
	while node != null and node != _page_host:
		if node is Control:
			var control := node as Control
			# Scrolling translates the content, not its layout. Excluding that
			# translation avoids rearming a reveal on user wheel/scroll changes.
			key.append(Vector2.ZERO if node.get_parent() is ScrollContainer else control.position)
			key.append(control.size)
			if node is ScrollContainer:
				var bar := (node as ScrollContainer).get_v_scroll_bar()
				key.append(Vector2(bar.max_value, bar.page))
		node = node.get_parent()
	return key


func _schedule_focus_reveal_tick(generation: int, instance_id: int) -> void:
	if generation != _focus_reveal_generation or instance_id != _focus_reveal_target \
			or not _focus_reveal_pending or not is_inside_tree():
		return
	if _focus_reveal_tick.is_valid() and get_tree().process_frame.is_connected(_focus_reveal_tick):
		get_tree().process_frame.disconnect(_focus_reveal_tick)
	_focus_reveal_tick = _settle_focus_reveal.bind(generation, instance_id)
	# Unlike an awaited member coroutine, this receiver-bound one-shot connection
	# is automatically removed if the Journal is freed before the next frame.
	get_tree().process_frame.connect(_focus_reveal_tick, CONNECT_ONE_SHOT)


func _settle_focus_reveal(generation: int, instance_id: int) -> void:
	# One-shot listeners are copied and disconnected before process_frame callbacks run.
	# An earlier callback can rearm a newer generation; a copied old tick must not
	# erase that newer tick's handle, which cancellation/replacement still owns.
	if generation != _focus_reveal_generation or instance_id != _focus_reveal_target:
		return
	_focus_reveal_tick = Callable()
	var button := instance_from_id(instance_id) as Button
	if button == null or not _button_eligible(button) or not button.has_focus():
		_focus_reveal_pending = false
		return
	# Finite work after a focus/layout event, never a permanent frame callback.
	# Two unchanged geometry observations follow the real nested container sorts;
	# later size/sort changes schedule a fresh bounded generation if necessary.
	_focus_reveal_frames += 1
	var geometry := _focus_geometry_key(button)
	_reveal_action(button)
	if generation != _focus_reveal_generation or instance_id != _focus_reveal_target:
		return
	var reading: Control = button.get_meta("journal_required_reading") \
		if button.has_meta("journal_required_reading") else null
	var exposed := _fully_exposed(button) and (reading == null or _fully_exposed(reading))
	_focus_reveal_stable = _focus_reveal_stable + 1 \
		if geometry == _focus_reveal_previous and exposed else 0
	_focus_reveal_previous = geometry
	if _focus_reveal_stable >= 2 or _focus_reveal_frames >= FOCUS_REFLOW_FRAME_LIMIT:
		_focus_layout_key = geometry
		_focus_reveal_pending = false
		return
	_schedule_focus_reveal_tick(generation, instance_id)


func _reveal_action(button: Button) -> void:
	if not is_instance_valid(button) or not button.is_inside_tree() or not visible:
		return
	var reading: Control = button.get_meta("journal_required_reading") \
		if button.has_meta("journal_required_reading") else null
	var ancestor := button.get_parent()
	while ancestor != null and ancestor != self:
		if ancestor is ScrollContainer:
			var scroll := ancestor as ScrollContainer
			scroll.ensure_control_visible(button)
			if reading != null and is_instance_valid(reading):
				scroll.ensure_control_visible(reading)
		ancestor = ancestor.get_parent()


func _fully_exposed(control: Control) -> bool:
	if not control.is_visible_in_tree() or control.size.x <= 0 or control.size.y <= 0:
		return false
	var rect := control.get_global_rect()
	var ancestor := control.get_parent()
	while ancestor != null:
		if ancestor is Control and (ancestor as Control).clip_contents \
				and not (ancestor as Control).get_global_rect().encloses(rect):
			return false
		ancestor = ancestor.get_parent()
	return get_viewport_rect().encloses(rect)


func _panel_style(fill: Color, border: Color, width: int) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = fill
	style.border_color = border
	style.set_border_width_all(width)
	style.corner_radius_top_left = 3
	style.corner_radius_top_right = 3
	style.corner_radius_bottom_left = 3
	style.corner_radius_bottom_right = 3
	return style
