extends Control
## A quiet, code-native focus motif. It illustrates a technique family only;
## all costs, ranges and damage continue to come from the authored skill data.

const INK := Color("#11221f")
const FRAME := Color("#94774f")
const TEAL := Color("#8bd8c8")
const BRONZE := Color("#e9bd79")
const PEARL := Color("#f1e1c2")
const AUTHORED_SIZE := 64
const AUTHORED_PROJECTILE = preload("res://labs/combat_rt_lab/assets/rt18_causeway/technique_motifs/projectile_80.png")
const AUTHORED_SWEEP = preload("res://labs/combat_rt_lab/assets/rt18_causeway/technique_motifs/sweep_80.png")
const AUTHORED_QUICK_CUT = preload("res://labs/combat_rt_lab/assets/rt18_causeway/technique_motifs/quick_cut_80.png")
const AUTHORED_FEINT = preload("res://labs/combat_rt_lab/assets/rt18_causeway/technique_motifs/feint_80.png")
const AUTHORED_FINISHER = preload("res://labs/combat_rt_lab/assets/rt18_causeway/technique_motifs/finisher_80.png")

var _skill_id := ""
var _is_ranged := false
var _is_ultimate := false
var authored_art_enabled := false
var authored_display_size := AUTHORED_SIZE


func _init() -> void:
	custom_minimum_size = Vector2(48, 48)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST


func set_authored_art_enabled(enabled: bool) -> void:
	if authored_art_enabled == enabled:
		return
	authored_art_enabled = enabled
	custom_minimum_size = Vector2(authored_display_size, authored_display_size) if enabled else Vector2(48, 48)
	queue_redraw()


func set_authored_display_size(display_size: int) -> void:
	authored_display_size = clampi(display_size, AUTHORED_SIZE, 80)
	if authored_art_enabled:
		custom_minimum_size = Vector2(authored_display_size, authored_display_size)
	queue_redraw()


func present_skill(definition: Dictionary) -> void:
	_skill_id = String(definition.get("id", ""))
	_is_ranged = String(definition.get("shape", "")) == "line_projectile"
	_is_ultimate = String(definition.get("rarity", "standard")) == "ultimate"
	queue_redraw()


func _draw() -> void:
	var authored_texture: Texture2D = _authored_texture() if authored_art_enabled else null
	if authored_texture != null:
		var frame_color := BRONZE if _is_ultimate else FRAME
		draw_rect(Rect2(0, 0, authored_display_size, authored_display_size), INK)
		if authored_display_size == 80:
			draw_texture_rect(authored_texture, Rect2(0, 0, 80, 80), false)
			draw_rect(Rect2(0, 0, 80, 80), frame_color, false, 1.0)
		else:
			draw_rect(Rect2(1, 1, AUTHORED_SIZE - 2, AUTHORED_SIZE - 2), frame_color, false, 1.0)
			draw_texture_rect(authored_texture, Rect2(0, 0, AUTHORED_SIZE, AUTHORED_SIZE), false)
		return
	draw_set_transform(Vector2.ZERO, 0.0, Vector2(0.75, 0.75))
	var accent := BRONZE if _is_ultimate else TEAL if _is_ranged else PEARL
	draw_rect(Rect2(0, 0, 64, 64), INK)
	draw_rect(Rect2(1, 1, 62, 62), FRAME, false, 1.0)
	draw_line(Vector2(5, 12), Vector2(5, 5), FRAME, 2.0)
	draw_line(Vector2(5, 5), Vector2(12, 5), FRAME, 2.0)
	draw_line(Vector2(52, 59), Vector2(59, 59), FRAME, 2.0)
	draw_line(Vector2(59, 52), Vector2(59, 59), FRAME, 2.0)
	if _is_ranged:
		_draw_projectile(accent)
	elif _skill_id.contains("sweeping"):
		_draw_sweep(accent)
	elif _skill_id.contains("feint"):
		_draw_feint(accent)
	elif _skill_id.contains("finisher"):
		_draw_finisher(accent)
	else:
		_draw_quick_cut(accent)


func _authored_texture() -> Texture2D:
	match _skill_id:
		"rt.skill.causeway_bolt", "rt.skill.causeway_piercing_bolt", \
			"rt.skill.causeway_heart_arrow":
			return AUTHORED_PROJECTILE
		"rt.skill.causeway_sweeping_cut":
			return AUTHORED_SWEEP
		"rt.skill.causeway_quick_cut":
			return AUTHORED_QUICK_CUT
		"rt.skill.causeway_feint":
			return AUTHORED_FEINT
		"rt.skill.causeway_finisher":
			return AUTHORED_FINISHER
	return null


func _draw_projectile(accent: Color) -> void:
	draw_line(Vector2(9, 32), Vector2(20, 32), FRAME, 2.0)
	draw_line(Vector2(12, 25), Vector2(25, 25), accent.darkened(0.35), 2.0)
	draw_line(Vector2(12, 39), Vector2(25, 39), accent.darkened(0.35), 2.0)
	draw_colored_polygon(PackedVector2Array([
		Vector2(22, 32), Vector2(36, 24), Vector2(52, 32), Vector2(36, 40)]), accent)
	draw_line(Vector2(27, 32), Vector2(51, 32), INK, 2.0)
	if _skill_id.contains("piercing") or _is_ultimate:
		draw_line(Vector2(27, 19), Vector2(43, 19), BRONZE, 2.0)
		draw_line(Vector2(27, 45), Vector2(43, 45), BRONZE, 2.0)


func _draw_sweep(accent: Color) -> void:
	draw_arc(Vector2(31, 32), 22, -2.45, 0.7, 24, accent, 4.0, false)
	draw_colored_polygon(PackedVector2Array([
		Vector2(49, 42), Vector2(54, 50), Vector2(43, 47)]), accent)
	draw_line(Vector2(15, 46), Vector2(35, 25), FRAME, 3.0)


func _draw_feint(accent: Color) -> void:
	draw_line(Vector2(14, 46), Vector2(44, 16), FRAME, 3.0)
	draw_line(Vector2(22, 48), Vector2(51, 19), accent, 3.0)
	draw_line(Vector2(37, 42), Vector2(51, 42), accent, 2.0)
	draw_line(Vector2(51, 42), Vector2(46, 37), accent, 2.0)


func _draw_finisher(accent: Color) -> void:
	draw_line(Vector2(10, 49), Vector2(49, 10), accent, 4.0)
	draw_line(Vector2(20, 17), Vector2(48, 45), BRONZE, 3.0)
	draw_colored_polygon(PackedVector2Array([
		Vector2(49, 10), Vector2(55, 8), Vector2(52, 16)]), PEARL)


func _draw_quick_cut(accent: Color) -> void:
	draw_line(Vector2(14, 49), Vector2(45, 18), FRAME, 4.0)
	draw_line(Vector2(19, 43), Vector2(49, 13), accent, 3.0)
	draw_line(Vector2(36, 16), Vector2(49, 16), accent, 2.0)
