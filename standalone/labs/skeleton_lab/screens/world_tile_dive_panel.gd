class_name SkeletonWorldTileDivePanel
extends Control
## Full-panel, presentation-only view into deterministic atomic world cells.

signal closed

const GENERATOR := preload("res://labs/skeleton_lab/screens/world_tile_generator.gd")
const TRAVELER: Texture2D = preload("res://labs/skeleton_lab/assets/world_map/traveler/south.png")
const BAMBOO_BOUNDARY: Texture2D = preload(
	"res://labs/skeleton_lab/assets/encounter_tiles/biome_props/bamboo_boundary_160.png")
const OUTDOOR_TOOLBOX: Array[Texture2D] = [
	preload("res://labs/skeleton_lab/assets/outdoor_toolbox/source/outdoor_00.png"),
	preload("res://labs/skeleton_lab/assets/outdoor_toolbox/source/outdoor_01.png"),
	preload("res://labs/skeleton_lab/assets/outdoor_toolbox/source/outdoor_02.png"),
	preload("res://labs/skeleton_lab/assets/outdoor_toolbox/source/outdoor_03.png"),
	preload("res://labs/skeleton_lab/assets/outdoor_toolbox/source/outdoor_04.png"),
	preload("res://labs/skeleton_lab/assets/outdoor_toolbox/source/outdoor_05.png"),
	preload("res://labs/skeleton_lab/assets/outdoor_toolbox/source/outdoor_06.png"),
	preload("res://labs/skeleton_lab/assets/outdoor_toolbox/source/outdoor_07.png"),
	preload("res://labs/skeleton_lab/assets/outdoor_toolbox/source/outdoor_08.png"),
	preload("res://labs/skeleton_lab/assets/outdoor_toolbox/source/outdoor_09.png"),
	preload("res://labs/skeleton_lab/assets/outdoor_toolbox/source/outdoor_10.png"),
	preload("res://labs/skeleton_lab/assets/outdoor_toolbox/source/outdoor_11.png"),
	preload("res://labs/skeleton_lab/assets/outdoor_toolbox/source/outdoor_12.png"),
	preload("res://labs/skeleton_lab/assets/outdoor_toolbox/source/outdoor_13.png"),
	preload("res://labs/skeleton_lab/assets/outdoor_toolbox/source/outdoor_14.png"),
	preload("res://labs/skeleton_lab/assets/outdoor_toolbox/source/outdoor_15.png"),
]
const MAP_RECT := Rect2(6, 34, 608, 208)
const MIN_CELL_PX: int = 6
const MAX_CELL_PX: int = 12
const TERRAIN_COLORS := {
	"plain": Color("879267"), "forest": Color("486444"),
	"riverland": Color("6f8a66"), "wetland": Color("587460"),
	"steppe": Color("9b9568"), "desert": Color("b49b62"),
	"highland": Color("778078"), "mountain": Color("657078"),
	"road": Color("a68958"), "water": Color("355e73"),
	"sea": Color("314f68"), "void": Color("111716"),
}

@onready var _coord_label: Label = %CoordLabel
@onready var _meta_label: Label = %MetaLabel
@onready var _trail_map: SkeletonEncounterTrailMap = %TrailMap
@onready var _leave: Button = %LeaveTile

var _origin_global := Vector2i.ZERO
var _selected_world := Vector2i.ZERO
var _cell_px: int = 8
var _dragging: bool = false
var _drag_anchor := Vector2.ZERO
var _drag_remainder := Vector2.ZERO


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	_leave.pressed.connect(close)
	_update_labels()


func present(world_cell: Vector2i) -> bool:
	var tile_profile := GENERATOR.profile(world_cell)
	if tile_profile.is_empty():
		return false
	_selected_world = world_cell
	_origin_global = world_cell * GENERATOR.LOCAL_SIZE
	_cell_px = 8
	visible = true
	_update_labels()
	_leave.grab_focus()
	queue_redraw()
	return true


func close() -> void:
	visible = false
	closed.emit()


func current_world_cell() -> Vector2i:
	var center_global := _origin_global + Vector2i(
		int(MAP_RECT.size.x / float(_cell_px) * 0.5),
		int(MAP_RECT.size.y / float(_cell_px) * 0.5))
	return (GENERATOR.global_to_parts(center_global) as Dictionary)["world"] as Vector2i


func pan_local(delta_cells: Vector2i) -> void:
	_origin_global += delta_cells
	_update_labels()
	queue_redraw()


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		var mouse := event as InputEventMouseButton
		if mouse.button_index == MOUSE_BUTTON_WHEEL_UP and mouse.pressed:
			_cell_px = mini(_cell_px + 1, MAX_CELL_PX)
			_update_labels()
			queue_redraw()
			accept_event()
		elif mouse.button_index == MOUSE_BUTTON_WHEEL_DOWN and mouse.pressed:
			_cell_px = maxi(_cell_px - 1, MIN_CELL_PX)
			_update_labels()
			queue_redraw()
			accept_event()
		elif mouse.button_index == MOUSE_BUTTON_LEFT or mouse.button_index == MOUSE_BUTTON_MIDDLE:
			_dragging = mouse.pressed and MAP_RECT.has_point(mouse.position)
			_drag_anchor = mouse.position
			_drag_remainder = Vector2.ZERO
			accept_event()
	elif event is InputEventMouseMotion and _dragging:
		var motion := event as InputEventMouseMotion
		_drag_remainder += motion.position - _drag_anchor
		_drag_anchor = motion.position
		var cells := Vector2i(-int(_drag_remainder.x / _cell_px), -int(_drag_remainder.y / _cell_px))
		if cells != Vector2i.ZERO:
			pan_local(cells)
			_drag_remainder += Vector2(cells * _cell_px)
		accept_event()
	elif event is InputEventKey and event.is_pressed() and not event.is_echo():
		if event.is_action_pressed("ui_cancel"):
			close()
			accept_event()
		elif event.is_action_pressed("ui_left"):
			pan_local(Vector2i.LEFT)
			accept_event()
		elif event.is_action_pressed("ui_right"):
			pan_local(Vector2i.RIGHT)
			accept_event()
		elif event.is_action_pressed("ui_up"):
			pan_local(Vector2i.UP)
			accept_event()
		elif event.is_action_pressed("ui_down"):
			pan_local(Vector2i.DOWN)
			accept_event()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color("111716"))
	draw_rect(MAP_RECT.grow(2), Color("c39a55"), false, 2.0)
	draw_rect(MAP_RECT, Color("18221f"))
	var columns := ceili(MAP_RECT.size.x / float(_cell_px))
	var rows := ceili(MAP_RECT.size.y / float(_cell_px))
	var profiles: Dictionary = {}
	for screen_y in rows:
		for screen_x in columns:
			var global := _origin_global + Vector2i(screen_x, screen_y)
			var parts := GENERATOR.global_to_parts(global)
			var world := parts["world"] as Vector2i
			var local := parts["local"] as Vector2i
			var tile_profile: Dictionary = profiles.get(world, {})
			if tile_profile.is_empty():
				tile_profile = GENERATOR.profile(world)
				profiles[world] = tile_profile
			var cell := GENERATOR.local_cell(world, local, tile_profile)
			var area := Rect2(MAP_RECT.position + Vector2(screen_x, screen_y) * _cell_px,
				Vector2(_cell_px, _cell_px))
			_draw_local_cell(area, cell)
	_draw_outdoor_toolbox(profiles)
	_draw_tile_seams(columns, rows)
	var traveler_rect := Rect2(MAP_RECT.get_center() - Vector2(15, 24), Vector2(30, 48))
	draw_texture_rect_region(TRAVELER, traveler_rect, Rect2(12, 0, 40, 64))


## PixelLab-authored outdoor landmarks populate each generated atomic tile at its
## deterministic settlement hub. They remain visual samples: collision, NPCs and
## gameplay still come only from the generator's closed cell record.
func _draw_outdoor_toolbox(profiles: Dictionary) -> void:
	for world_v in profiles:
		var world := world_v as Vector2i
		var profile := profiles[world] as Dictionary
		if profile.is_empty() or int(profile.get("building_count", 0)) <= 0:
			continue
		var signature := int(profile["signature"])
		var hub := Vector2i(12 + signature % 52, 7 + (signature / 53) % 12)
		var global_hub := world * GENERATOR.LOCAL_SIZE + hub
		var center := MAP_RECT.position + Vector2(global_hub - _origin_global) * _cell_px
		var side := clampf(float(_cell_px * 8), 48.0, 88.0)
		var area := Rect2(center - Vector2(side, side) * 0.5, Vector2(side, side))
		if not area.intersects(MAP_RECT):
			continue
		var index := toolbox_index_for_profile(profile)
		if world == GENERATOR.BAMBOO_WORLD_CELL:
			draw_texture_rect(BAMBOO_BOUNDARY, area, false)
		else:
			_draw_toolbox_vignette(OUTDOOR_TOOLBOX[index], area)


func _draw_toolbox_vignette(texture: Texture2D, area: Rect2) -> void:
	# Clip the authored square into an irregular eight-sided ground patch.  This
	# lets its dense art read as one settlement anchor without pasting a visible
	# square over the continuous generated road and terrain.
	var x0 := area.position.x
	var y0 := area.position.y
	var x1 := area.end.x
	var y1 := area.end.y
	var inset := area.size.x * 0.16
	var points := PackedVector2Array([
		Vector2(x0 + inset, y0), Vector2(x1 - inset * 0.6, y0 + inset * 0.25),
		Vector2(x1, y0 + inset), Vector2(x1 - inset * 0.2, y1 - inset),
		Vector2(x1 - inset, y1), Vector2(x0 + inset * 0.7, y1 - inset * 0.1),
		Vector2(x0, y1 - inset), Vector2(x0 + inset * 0.15, y0 + inset),
	])
	var uvs := PackedVector2Array()
	for point in points:
		uvs.append((point - area.position) / area.size)
	draw_colored_polygon(points, Color("25352c88"))
	draw_polygon(points, PackedColorArray([Color(1, 1, 1, 0.96)]), uvs, texture)


static func toolbox_index_for_profile(profile: Dictionary) -> int:
	var signature := int(profile.get("signature", 0))
	match String(profile.get("biome", "plain")):
		"mountain", "highland": return [0, 1, 8][signature % 3]
		"forest": return [2, 11, 12][signature % 3]
		"wetland": return [3, 9, 13][signature % 3]
		"riverland": return [5, 9, 10][signature % 3]
		"desert", "steppe": return [6, 7, 8][signature % 3]
		_: return [4, 10, 14, 15][signature % 4]


func _draw_local_cell(area: Rect2, cell: Dictionary) -> void:
	if cell.is_empty():
		draw_rect(area, TERRAIN_COLORS["void"])
		return
	var terrain := String(cell["terrain"])
	var base: Color = TERRAIN_COLORS.get(terrain, TERRAIN_COLORS["plain"])
	var shade := int(cell["shade"])
	base = base.lightened(float(maxi(shade, 0)) * 0.025).darkened(float(maxi(-shade, 0)) * 0.025)
	draw_rect(area, base)
	match String(cell["object"]):
		"building":
			draw_rect(area.grow(-1), Color("7b563b"))
			draw_line(area.position + Vector2(1, 1), area.end - Vector2(1, 1), Color("c09158"), 1.0)
		"tree":
			draw_circle(area.get_center(), maxf(1.0, _cell_px * 0.28), Color("294b35"))
		"rock":
			draw_colored_polygon(PackedVector2Array([area.position + Vector2(1, _cell_px - 1),
				area.position + Vector2(_cell_px * 0.5, 1), area.end - Vector2(1, 1)]), Color("87908b"))
		"shrine":
			draw_rect(Rect2(area.get_center() - Vector2(1, 2), Vector2(3, 4)), Color("c46f52"))
	if String(cell["npc_role"]) != "none":
		draw_circle(area.get_center(), maxf(1.0, _cell_px * 0.18), Color("efd089"))


func _draw_tile_seams(columns: int, rows: int) -> void:
	for screen_x in columns:
		var global_x := _origin_global.x + screen_x
		if global_x % GENERATOR.LOCAL_SIZE.x == 0:
			var x := MAP_RECT.position.x + screen_x * _cell_px
			draw_line(Vector2(x, MAP_RECT.position.y), Vector2(x, MAP_RECT.end.y),
				Color(0.95, 0.80, 0.48, 0.18), 1.0)
	for screen_y in rows:
		var global_y := _origin_global.y + screen_y
		if global_y % GENERATOR.LOCAL_SIZE.y == 0:
			var y := MAP_RECT.position.y + screen_y * _cell_px
			draw_line(Vector2(MAP_RECT.position.x, y), Vector2(MAP_RECT.end.x, y),
				Color(0.95, 0.80, 0.48, 0.18), 1.0)


func _update_labels() -> void:
	if not is_node_ready():
		return
	var center := current_world_cell()
	var tile_profile := GENERATOR.profile(center)
	_coord_label.text = "%d,%d  Z%d" % [center.x, center.y, _cell_px]
	_trail_map.visible = center == GENERATOR.BAMBOO_WORLD_CELL
	if tile_profile.is_empty():
		_meta_label.text = "OUTSIDE WORLD"
		return
	_meta_label.text = "%s · %s · B%d · NPC%d" % [
		String(tile_profile["biome"]), String(tile_profile["building_style"]),
		int(tile_profile["building_count"]), (tile_profile["npc_roles"] as Array).size()]
	if center == GENERATOR.BAMBOO_WORLD_CELL:
		_meta_label.text = "竹林古道 · 竹林双环"
