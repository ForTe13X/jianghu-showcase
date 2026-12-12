extends RefCounted
## Presentation roles shared by the active launcher, exploration and martial UI.
## Explicit local consumers only; no singleton, scene state or gameplay authority.

const BODY_FONT: Font = preload("res://assets/fonts/jianghu_body.tres")
const TITLE_FONT: Font = preload("res://assets/fonts/jianghu_title.tres")
const LEGACY_FONT: Font = preload("res://assets/fonts/fusion-pixel-12px-monospaced-zh_hans.ttf")
const BODY_SIZE := 12
const CAPTION_SIZE := 11
const HEADING_SIZE := 16
const TITLE_SIZE := 22

const INK := Color("#11191c")
const SURFACE := Color("#192327")
const RAISED := Color("#263237")
const TEXT := Color("#f0eadf")
const MUTED := Color("#b8c1bf")
const LINE := Color("#596765")
const BRASS := Color("#a8966f")
const FOCUS := Color("#efc87d")
const JADE := Color("#77aaa0")
const DANGER := Color("#d46759")
const SUCCESS := Color("#88b59a")
const DISABLED := Color("#84908e")
const DISABLED_SURFACE := Color("#1b2629")


static func box(fill: Color, edge: Color = LINE, width: int = 1, margin: int = 5) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = fill
	style.border_color = edge
	style.set_border_width_all(width)
	style.set_corner_radius_all(2)
	style.set_content_margin_all(margin)
	return style


static func panel(fill: Color = SURFACE, margin: int = 8) -> StyleBoxFlat:
	var style := box(fill, BRASS, 1, margin)
	style.shadow_color = Color(0.0, 0.0, 0.0, 0.2)
	style.shadow_size = 3
	style.shadow_offset = Vector2(0, 2)
	return style


static func focus_box() -> StyleBoxFlat:
	return box(Color.TRANSPARENT, FOCUS, 2, 0)
