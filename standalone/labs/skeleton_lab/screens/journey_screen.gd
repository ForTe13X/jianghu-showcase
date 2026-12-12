class_name SkeletonJourneyScreen
extends SkeletonScreen
## Interruptible, presentation-only midpoint map for one already quoted journey.
## The screen never advances time, spends resources, rolls an encounter, or changes
## world location. Plain travel emits `move_requested`; bound caravan branches emit
## `caravan_activity_requested`. Main remains the owner of every existing
## TravelOffer -> TravelResolver -> Reducer transaction.

const CONTEXT_KEYS: PackedStringArray = [
	"activity", "binding", "days", "reroute", "return_screen", "satiety_after", "satiety_before",
	"source_id", "source_name", "source_terrain", "target_id", "target_name",
	"target_redacted", "target_terrain",
]
const ACTIVITY_KEYS: PackedStringArray = ["delta_path", "delta_value", "id", "risk_text", "title"]
const AMBUSH_ACTIVITY_ID: String = "caravan.activity.ambush_watch"
const REROUTE_ACTIVITY_ID: String = "caravan.activity.reroute"
const MAP_RECT := Rect2(16, 72, 608, 208)
const CELL := 16
const GRID_SIZE := Vector2i(38, 13)
const START_CELL := Vector2i(4, 6)
const PAINTED_ROAD_TOP_ROW := 5
const PAINTED_ROAD_BOTTOM_ROW := 7
const TERRAIN_COLORS := {
	"town": Color("9b8254"),
	"bamboo_forest": Color("526f42"),
	"forest": Color("405d3a"),
	"ruin": Color("746658"),
	"camp": Color("71533a"),
	"hill": Color("6b7049"),
	"mountain": Color("65707b"),
	"road": Color("9a7a4c"),
	"fog": Color("4c5358"),
}
const CARAVAN: Texture2D = preload("res://labs/skeleton_lab/assets/world_map/qinghe_caravan_32.png")
const QINGHE_BAMBOO_MIDPOINT: Texture2D = preload(
	"res://labs/skeleton_lab/assets/journey/qinghe_bamboo_midpoint_608x208.png")
const BAMBOO_TEMPLE_MIDPOINT: Texture2D = preload(
	"res://labs/skeleton_lab/assets/journey/qinghe_bamboo_temple_midpoint_608x208.png")
const BAMBOO_ESCORT_MIDPOINT: Texture2D = preload(
	"res://labs/skeleton_lab/assets/journey/qinghe_bamboo_escort_midpoint_608x208.png")
const QINGHE_TILE := "tile.qinghe.town"
const BAMBOO_TILE := "tile.qinghe.bamboo_road"
const TEMPLE_TILE := "tile.qinghe.ruined_temple"
const ESCORT_TILE := "tile.qinghe.abandoned_escort"
const BLACKWIND_TILE := "tile.qinghe.blackwind_foothill"
const CLIFF_TILE := "tile.qinghe.stone_buddha_cliff"
const GRAVE_TILE := "tile.qinghe.mass_grave"

@export var temple_midpoint_candidate: Texture2D

@onready var _route_label: Label = %RouteLabel
@onready var _cost_label: Label = %CostLabel
@onready var _phase_label: Label = %PhaseLabel
@onready var _hint_label: Label = %HintLabel
@onready var _continue: Button = %Continue
@onready var _reroute: Button = %Reroute
@onready var _turn_back: Button = %TurnBack

var _context: Dictionary = {}
var _caravan_cell := START_CELL


func enter(context: Dictionary) -> void:
	_context = context.duplicate(true) if is_valid_context(context) else {}


static func is_valid_context(value: Variant) -> bool:
	if typeof(value) != TYPE_DICTIONARY:
		return false
	var context := value as Dictionary
	if context.keys() != Array(CONTEXT_KEYS):
		return false
	for key in ["binding", "return_screen", "source_id", "source_name", "source_terrain",
			"target_id", "target_name", "target_terrain"]:
		if typeof(context.get(key)) != TYPE_STRING or String(context[key]).is_empty():
			return false
	if not String(context["return_screen"]) in [SkeletonScreen.WORLD, SkeletonScreen.TOWN]:
		return false
	for key in ["days", "satiety_before", "satiety_after"]:
		if typeof(context.get(key)) != TYPE_INT or int(context[key]) < 0:
			return false
	if typeof(context.get("target_redacted")) != TYPE_BOOL \
			or not context.get("activity") is Dictionary \
			or not context.get("reroute") is Dictionary:
		return false
	var activity := context["activity"] as Dictionary
	var reroute := context["reroute"] as Dictionary
	return _activity_shape_is_valid(activity) and _activity_shape_is_valid(reroute) \
		and (activity.is_empty() or (String(activity["id"]) == AMBUSH_ACTIVITY_ID \
		and String(activity["delta_path"]) == "player_tile" \
		and String(activity["delta_value"]) == String(context["target_id"]) \
		and not bool(context["target_redacted"]))) \
		and (reroute.is_empty() or (String(reroute["id"]) == REROUTE_ACTIVITY_ID \
		and String(reroute["delta_path"]) == "player_tile" \
		and String(reroute["delta_value"]) != String(context["target_id"])))


static func _activity_shape_is_valid(activity: Dictionary) -> bool:
	if activity.is_empty():
		return true
	if activity.keys() != Array(ACTIVITY_KEYS):
		return false
	for key in ACTIVITY_KEYS:
		if typeof(activity.get(key)) != TYPE_STRING or String(activity[key]).is_empty():
			return false
	return true


func _ready() -> void:
	if _context.is_empty():
		push_error("SkeletonJourneyScreen: invalid midpoint context")
		_continue.disabled = true
		_route_label.text = "旅途资料不可用"
		return
	_route_label.text = "%s  →  %s" % [_context["source_name"], _context["target_name"]]
	_cost_label.text = "路程 %d 天 · 温饱 %d → %d" % [
		int(_context["days"]), int(_context["satiety_before"]), int(_context["satiety_after"])]
	_phase_label.text = "区域选路  →  中途地貌  →  遭逢检定  →  抵达"
	_hint_label.text = "WASD／方向键观察路边；继续赶路后才结算天数、资源与遭逢。"
	var activity := _context["activity"] as Dictionary
	var reroute := _context["reroute"] as Dictionary
	if not activity.is_empty():
		_phase_label.text = "区域选路  →  戒备遇袭  →  抵达"
		_hint_label.text = "%s · %s；前行才提交既有出行。" % [
			String(activity["title"]), String(activity["risk_text"])]
		_continue.text = "戒备前行"
	if not reroute.is_empty():
		_reroute.visible = true
		_reroute.disabled = false
		_reroute.text = String(reroute["title"]).replace("改道前往 ", "改道·")
		_reroute.tooltip_text = String(reroute["risk_text"])
		_phase_label.text = "区域选路  →  %s  →  抵达" % [
			"戒备遇袭 / 可改道" if not activity.is_empty() else "可改道"]
		_hint_label.text += " · %s（%s）" % [String(reroute["title"]), String(reroute["risk_text"])]
	_continue.pressed.connect(_on_continue_pressed)
	_reroute.pressed.connect(_on_reroute_pressed)
	_turn_back.pressed.connect(_on_turn_back_pressed)
	_continue.grab_focus()
	queue_redraw()


func journey_context() -> Dictionary:
	return _context.duplicate(true)


## Read observation keys before focused footer buttons consume arrow navigation.
## The project maps WASD to move_* and arrows to the built-in ui_* actions.
func _input(event: InputEvent) -> void:
	if _context.is_empty() or not event.is_pressed() or event.is_echo():
		return
	var step := Vector2i.ZERO
	if event.is_action_pressed("ui_left") or event.is_action_pressed("move_left"):
		step = Vector2i.LEFT
	elif event.is_action_pressed("ui_right") or event.is_action_pressed("move_right"):
		step = Vector2i.RIGHT
	elif event.is_action_pressed("ui_up") or event.is_action_pressed("move_up"):
		step = Vector2i.UP
	elif event.is_action_pressed("ui_down") or event.is_action_pressed("move_down"):
		step = Vector2i.DOWN
	elif event.is_action_pressed("ui_cancel"):
		_on_turn_back_pressed()
		get_viewport().set_input_as_handled()
		return
	if step == Vector2i.ZERO:
		return
	var on_painted_road := journey_art_direction(_context) != 0 \
		or temple_art_direction(_context) != 0 \
		or escort_art_direction(_context) != 0 \
		or blackwind_art_direction(_context) != 0 \
		or cliff_art_direction(_context) != 0 \
		or grave_art_direction(_context) != 0
	_caravan_cell = Vector2i(
		clampi(_caravan_cell.x + step.x, 1, GRID_SIZE.x - 2),
		clampi(_caravan_cell.y + step.y,
			PAINTED_ROAD_TOP_ROW if on_painted_road else 2,
			PAINTED_ROAD_BOTTOM_ROW if on_painted_road else GRID_SIZE.y - 2))
	_hint_label.text = "中途地貌 · 路边观察（%d，%d）" % [_caravan_cell.x, _caravan_cell.y]
	queue_redraw()
	get_viewport().set_input_as_handled()


func _on_continue_pressed() -> void:
	if _context.is_empty():
		return
	var activity := _context["activity"] as Dictionary
	if not activity.is_empty():
		caravan_activity_requested.emit(
			String(activity["id"]), String(_context["target_id"]), String(_context["binding"]))
		return
	move_requested.emit(String(_context["target_id"]))


func _on_reroute_pressed() -> void:
	if _context.is_empty():
		return
	var reroute := _context["reroute"] as Dictionary
	if reroute.is_empty():
		return
	caravan_activity_requested.emit(
		String(reroute["id"]), String(reroute["delta_value"]), String(_context["binding"]))


func _on_turn_back_pressed() -> void:
	if _context.is_empty():
		return
	navigate_requested.emit(String(_context["return_screen"]))


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color("111716"))
	draw_rect(MAP_RECT.grow(3), Color("c19a55"), false, 2.0)
	draw_rect(MAP_RECT, Color("202a25"))
	if _context.is_empty():
		return
	var art_direction := journey_art_direction(_context)
	var escort_direction := escort_art_direction(_context)
	if art_direction != 0:
		if art_direction == 1:
			draw_texture_rect(QINGHE_BAMBOO_MIDPOINT, MAP_RECT, false)
		else:
			draw_set_transform(Vector2(MAP_RECT.end.x, MAP_RECT.position.y),
				0.0, Vector2(-1, 1))
			draw_texture_rect(QINGHE_BAMBOO_MIDPOINT,
				Rect2(Vector2.ZERO, MAP_RECT.size), false)
			draw_set_transform(Vector2.ZERO)
	elif temple_art_direction(_context) != 0:
		var midpoint := temple_midpoint_candidate if temple_midpoint_candidate != null \
			else BAMBOO_TEMPLE_MIDPOINT
		if temple_art_direction(_context) == 1:
			draw_texture_rect(midpoint, MAP_RECT, false)
		else:
			draw_set_transform(Vector2(MAP_RECT.end.x, MAP_RECT.position.y),
				0.0, Vector2(-1, 1))
			draw_texture_rect(midpoint,
				Rect2(Vector2.ZERO, MAP_RECT.size), false)
			draw_set_transform(Vector2.ZERO)
	elif escort_direction != 0:
		if escort_direction == 1:
			draw_texture_rect(BAMBOO_ESCORT_MIDPOINT, MAP_RECT, false)
		else:
			draw_set_transform(Vector2(MAP_RECT.end.x, MAP_RECT.position.y),
				0.0, Vector2(-1, 1))
			draw_texture_rect(BAMBOO_ESCORT_MIDPOINT,
				Rect2(Vector2.ZERO, MAP_RECT.size), false)
			draw_set_transform(Vector2.ZERO)
	else:
		var source := _terrain_color(String(_context["source_terrain"]))
		var target := _terrain_color(String(_context["target_terrain"]))
		for y in GRID_SIZE.y:
			for x in GRID_SIZE.x:
				var blend := smoothstep(0.34, 0.66, float(x) / float(GRID_SIZE.x - 1))
				var base: Color = source.lerp(target, blend)
				var noise := float((_coord_hash(x, y, 31) % 9) - 4) / 100.0
				base = base.lightened(maxf(noise, 0.0)).darkened(maxf(-noise, 0.0))
				var cell := Rect2(MAP_RECT.position + Vector2(x * CELL, y * CELL), Vector2(CELL, CELL))
				draw_rect(cell, base)
				draw_line(cell.position + Vector2(0, CELL - 1), cell.end - Vector2(0, 1),
					Color(0.07, 0.08, 0.06, 0.20), 1.0)
				_draw_ground_detail(x, y, cell, base)
		_draw_road()
		_draw_midpoint_landmark()
	var road_offset := Vector2.ZERO
	if escort_direction != 0:
		var progress := clampf((float(_caravan_cell.x) - 4.0) / 32.0, 0.0, 1.0)
		var bend := progress * progress * (3.0 - 2.0 * progress)
		road_offset.y = 16.0 * (bend if escort_direction == 1 else 1.0 - bend)
	var caravan_pos := MAP_RECT.position + Vector2(_caravan_cell * CELL) - Vector2(8, 14) + road_offset
	draw_circle(MAP_RECT.position + Vector2(_caravan_cell * CELL) + Vector2(8, 13) + road_offset, 8,
		Color(0.08, 0.06, 0.03, 0.30))
	draw_texture_rect(CARAVAN, Rect2(caravan_pos, Vector2(32, 32)), false)


## This is only an art selection. It never changes a TravelOffer or reveals an
## undiscovered destination's terrain. All other pairs retain the old map.
static func journey_art_direction(context: Dictionary) -> int:
	if context.is_empty() or bool(context.get("target_redacted", true)):
		return 0
	var source := String(context.get("source_id", ""))
	var target := String(context.get("target_id", ""))
	if source == QINGHE_TILE and target == BAMBOO_TILE:
		return 1
	if source == BAMBOO_TILE and target == QINGHE_TILE:
		return -1
	return 0


## The disclosed route check prevents the painted Temple approach from
## revealing terrain that the canonical world has not discovered yet.
static func temple_art_direction(context: Dictionary) -> int:
	if context.is_empty() or bool(context.get("target_redacted", true)):
		return 0
	var source := String(context.get("source_id", ""))
	var target := String(context.get("target_id", ""))
	if source == BAMBOO_TILE and target == TEMPLE_TILE:
		return 1
	if source == TEMPLE_TILE and target == BAMBOO_TILE:
		return -1
	return 0


## Disclosed Bamboo/Escort travel uses one reversible painted panel. This
## selection changes only presentation; Main still owns the travel commit.
static func escort_art_direction(context: Dictionary) -> int:
	if context.is_empty() or bool(context.get("target_redacted", true)):
		return 0
	var source := String(context.get("source_id", ""))
	var target := String(context.get("target_id", ""))
	if source == BAMBOO_TILE and target == ESCORT_TILE:
		return 1
	if source == ESCORT_TILE and target == BAMBOO_TILE:
		return -1
	return 0


## The instantiated map layer reads this same disclosure gate. It never changes
## the Journey quote or canonical travel transaction.
static func blackwind_art_direction(context: Dictionary) -> int:
	if context.is_empty() or bool(context.get("target_redacted", true)):
		return 0
	var source := String(context.get("source_id", ""))
	var target := String(context.get("target_id", ""))
	if source == TEMPLE_TILE and target == BLACKWIND_TILE:
		return 1
	if source == BLACKWIND_TILE and target == TEMPLE_TILE:
		return -1
	return 0


## Exact disclosed Temple/Cliff route; the child only changes presentation.
static func cliff_art_direction(context: Dictionary) -> int:
	if context.is_empty() or bool(context.get("target_redacted", true)):
		return 0
	var source := String(context.get("source_id", ""))
	var target := String(context.get("target_id", ""))
	if source == TEMPLE_TILE and target == CLIFF_TILE:
		return 1
	if source == CLIFF_TILE and target == TEMPLE_TILE:
		return -1
	return 0


## Exact disclosed Escort/Grave route; the child only changes presentation.
static func grave_art_direction(context: Dictionary) -> int:
	if context.is_empty() or bool(context.get("target_redacted", true)):
		return 0
	var source := String(context.get("source_id", ""))
	var target := String(context.get("target_id", ""))
	if source == ESCORT_TILE and target == GRAVE_TILE:
		return 1
	if source == GRAVE_TILE and target == ESCORT_TILE:
		return -1
	return 0


func _draw_road() -> void:
	var points := PackedVector2Array()
	for x in GRID_SIZE.x + 1:
		var y := 6.5 + sin(float(x) * 0.34) * 0.55
		points.append(MAP_RECT.position + Vector2(x * CELL, y * CELL))
	draw_polyline(points, Color("4a3825"), 12.0, false)
	draw_polyline(points, Color("b5935d"), 8.0, false)
	draw_polyline(points, Color(0.92, 0.77, 0.48, 0.25), 2.0, false)


func _draw_midpoint_landmark() -> void:
	var center := MAP_RECT.position + Vector2(MAP_RECT.size.x * 0.5, MAP_RECT.size.y * 0.5)
	draw_circle(center + Vector2(0, 7), 12, Color(0.07, 0.05, 0.03, 0.28))
	draw_circle(center, 5, Color("d9813f"))
	draw_circle(center - Vector2(0, 2), 2, Color("ffd27a"))
	for side in [-1, 1]:
		draw_line(center + Vector2(side * 7, 6), center + Vector2(side * 2, -5),
			Color("443224"), 2.0)


func _draw_ground_detail(x: int, y: int, cell: Rect2, base: Color) -> void:
	var h := _coord_hash(x, y, 73)
	if h % 11 != 0 or absf(float(y) - (6.5 + sin(float(x) * 0.34) * 0.55)) < 1.2:
		return
	var p := cell.position + Vector2(4 + int((h >> 4) % 8), 5 + int((h >> 8) % 6))
	if String(_context["target_terrain"]) == "mountain" and x > GRID_SIZE.x / 2:
		draw_colored_polygon(PackedVector2Array([p + Vector2(-4, 4), p + Vector2(0, -5), p + Vector2(5, 4)]),
			base.lightened(0.18))
	else:
		draw_line(p, p + Vector2(0, -5), base.darkened(0.28), 2.0)
		draw_line(p + Vector2(0, -3), p + Vector2(-3, -5), base.lightened(0.12), 1.0)


static func _terrain_color(terrain: String) -> Color:
	return TERRAIN_COLORS.get(terrain, TERRAIN_COLORS["fog"])


static func _coord_hash(x: int, y: int, salt: int) -> int:
	var n := x * 374761393 + y * 668265263 + salt * 69069
	n = (n ^ (n >> 13)) * 1274126177
	return absi(n ^ (n >> 16))
