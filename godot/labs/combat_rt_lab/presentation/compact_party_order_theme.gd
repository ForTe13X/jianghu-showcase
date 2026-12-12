extends RefCounted
## Local party-sheet composition. No project theme or selection state is changed.

const UI = preload("res://assets/themes/jianghu_ui.gd")
const FONT = UI.BODY_FONT
const SURFACE := UI.SURFACE
const FIELD := UI.INK
const BRASS := UI.BRASS
const FOCUS := UI.FOCUS
const IVORY := UI.TEXT
const MUTED := UI.MUTED


static func _box(fill: Color, edge: Color, width: int = 1, margin: int = 5) -> StyleBoxFlat:
	var box := StyleBoxFlat.new()
	box.bg_color = fill
	box.border_color = edge
	box.set_border_width_all(width)
	box.set_corner_radius_all(2)
	box.set_content_margin_all(margin)
	return box


static func make() -> Theme:
	var local := Theme.new()
	local.default_font = FONT
	local.default_font_size = 12
	for kind: String in ["Button", "OptionButton"]:
		local.set_font("font", kind, FONT)
		local.set_font_size("font_size", kind, 12)
		local.set_color("font_color", kind, IVORY)
		local.set_color("font_hover_color", kind, IVORY)
		local.set_color("font_focus_color", kind, FOCUS)
		local.set_color("font_pressed_color", kind, IVORY)
		local.set_color("font_hover_pressed_color", kind, IVORY)
		local.set_color("font_disabled_color", kind, UI.DISABLED)
		local.set_stylebox("normal", kind, _box(FIELD, BRASS))
		local.set_stylebox("hover", kind, _box(UI.RAISED, FOCUS))
		local.set_stylebox("pressed", kind, _box(UI.RAISED, FOCUS))
		local.set_stylebox("disabled", kind, _box(UI.DISABLED_SURFACE, UI.LINE))
		local.set_stylebox("focus", kind, _box(Color.TRANSPARENT, FOCUS, 2, 0))
	local.set_constant("modulate_arrow", "OptionButton", 1)
	local.set_constant("arrow_margin", "OptionButton", 5)
	local.set_constant("h_separation", "OptionButton", 6)
	local.set_type_variation("PartyOrderConfirm", "Button")
	local.set_stylebox("normal", "PartyOrderConfirm", _box(UI.RAISED, BRASS))
	local.set_stylebox("hover", "PartyOrderConfirm", _box(UI.RAISED, FOCUS))
	local.set_stylebox("panel", "PopupMenu", _box(SURFACE, BRASS, 1, 5))
	local.set_stylebox("hover", "PopupMenu", _box(UI.RAISED, FOCUS, 1, 2))
	local.set_font("font", "PopupMenu", FONT)
	local.set_font_size("font_size", "PopupMenu", 12)
	local.set_color("font_color", "PopupMenu", IVORY)
	local.set_color("font_hover_color", "PopupMenu", FOCUS)
	local.set_color("font_disabled_color", "PopupMenu", UI.DISABLED)
	local.set_color("font_accelerator_color", "PopupMenu", MUTED)
	local.set_constant("v_separation", "PopupMenu", 6)
	local.set_constant("h_separation", "PopupMenu", 6)
	local.set_constant("item_start_padding", "PopupMenu", 3)
	local.set_constant("item_end_padding", "PopupMenu", 3)
	return local


static func apply_option(option: OptionButton, local: Theme) -> void:
	option.theme = local
	# PopupMenu is a Window. Explicit composition covers its separate theme owner;
	# Godot scales the popup from the parent transform, so these sizes stay logical.
	var popup: PopupMenu = option.get_popup()
	popup.theme = local
	popup.prefer_native_menu = false
