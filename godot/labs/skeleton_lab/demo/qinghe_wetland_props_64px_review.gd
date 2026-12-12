extends Node2D

const ATLAS_PATH := "res://labs/skeleton_lab/assets/encounter_tiles/candidates/qinghe_wetland_props_64px_2026-10-08/qinghe_wetland_props_64px.png"
const CAPTURE_PATH := "res://reports/next_stage/qinghe_wetland_props_64px_review_20261008.png"
const TILE_SIZE := 64
const ATLAS_COLUMNS := 4

var _atlas: Texture2D


func _ready() -> void:
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_atlas = load(ATLAS_PATH) as Texture2D
	if _atlas == null:
		push_error("Qinghe wetland prop review atlas could not be loaded")
		return
	queue_redraw()
	await RenderingServer.frame_post_draw
	_capture_viewport()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, Vector2(640.0, 360.0)), Color("#151b17"), true)
	var font: Font = ThemeDB.fallback_font
	draw_string(font, Vector2(20.0, 28.0), "QINGHE WETLAND  /  64 PX PROP REVIEW", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 17, Color("#e4d6b6"))
	draw_string(font, Vector2(20.0, 47.0), "Twelve-color palette adapted from existing Qinghe ground and water tiles", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#a9b69a"))
	draw_string(font, Vector2(20.0, 78.0), "ATLAS  ·  8 PROPS / 64 PX CELLS", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 11, Color("#d7c9a9"))
	draw_string(font, Vector2(344.0, 78.0), "COLOR-BLOCK ENVIRONMENT STUDY", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 11, Color("#d7c9a9"))

	if _atlas == null:
		return
	draw_texture_rect(_atlas, Rect2(20.0, 90.0, 256.0, 128.0), false)
	for column: int in range(1, ATLAS_COLUMNS):
		var grid_x := 20.0 + float(column * TILE_SIZE)
		draw_line(Vector2(grid_x, 90.0), Vector2(grid_x, 218.0), Color("#59614e"), 1.0, false)
	draw_line(Vector2(20.0, 154.0), Vector2(276.0, 154.0), Color("#59614e"), 1.0, false)
	draw_rect(Rect2(20.0, 90.0, 256.0, 128.0), Color("#59614e"), false, 1.0)

	var sample_origin := Vector2(344.0, 92.0)
	var sample_rect := Rect2(sample_origin, Vector2(256.0, 192.0))
	draw_rect(sample_rect, Color("#336356"), true)
	var pond_edge := PackedVector2Array([
		sample_origin + Vector2(52.0, 23.0),
		sample_origin + Vector2(103.0, 17.0),
		sample_origin + Vector2(164.0, 30.0),
		sample_origin + Vector2(197.0, 48.0),
		sample_origin + Vector2(211.0, 79.0),
		sample_origin + Vector2(194.0, 122.0),
		sample_origin + Vector2(170.0, 153.0),
		sample_origin + Vector2(121.0, 161.0),
		sample_origin + Vector2(77.0, 146.0),
		sample_origin + Vector2(49.0, 119.0),
		sample_origin + Vector2(42.0, 78.0)
	])
	var pond_fill := PackedVector2Array([
		sample_origin + Vector2(60.0, 30.0),
		sample_origin + Vector2(104.0, 25.0),
		sample_origin + Vector2(158.0, 36.0),
		sample_origin + Vector2(188.0, 53.0),
		sample_origin + Vector2(202.0, 80.0),
		sample_origin + Vector2(187.0, 116.0),
		sample_origin + Vector2(166.0, 144.0),
		sample_origin + Vector2(120.0, 152.0),
		sample_origin + Vector2(83.0, 139.0),
		sample_origin + Vector2(57.0, 113.0),
		sample_origin + Vector2(50.0, 79.0)
	])
	draw_colored_polygon(pond_edge, Color("#24474a"))
	draw_colored_polygon(pond_fill, Color("#346769"))

	_draw_tile(0, sample_origin + Vector2(0.0, 0.0))
	_draw_tile(1, sample_origin + Vector2(192.0, 0.0))
	_draw_tile(6, sample_origin + Vector2(32.0, 64.0))
	_draw_tile(4, sample_origin + Vector2(96.0, 64.0))
	_draw_tile(7, sample_origin + Vector2(128.0, 64.0))
	_draw_tile(2, sample_origin + Vector2(0.0, 128.0))
	_draw_tile(5, sample_origin + Vector2(128.0, 128.0))
	_draw_tile(3, sample_origin + Vector2(192.0, 128.0))

	for column: int in range(1, 4):
		var sample_x := sample_origin.x + float(column * TILE_SIZE)
		draw_line(Vector2(sample_x, sample_origin.y), Vector2(sample_x, sample_origin.y + 192.0), Color("#64776a70"), 1.0, false)
	for row: int in range(1, 3):
		var sample_y := sample_origin.y + float(row * TILE_SIZE)
		draw_line(Vector2(sample_origin.x, sample_y), Vector2(sample_origin.x + 256.0, sample_y), Color("#64776a70"), 1.0, false)
	draw_rect(sample_rect, Color("#65796c"), false, 1.0)

	draw_string(font, Vector2(20.0, 246.0), "Reeds: sparse · broadleaf · cattail · leaning", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#c5b794"))
	draw_string(font, Vector2(20.0, 265.0), "Props: horizontal / vertical boards · stepping stones · ripples", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#c5b794"))
	draw_string(font, Vector2(344.0, 315.0), "Illustrative flat-color pond; not source map geometry.", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 9, Color("#a9b69a"))
	draw_string(font, Vector2(20.0, 346.0), "REVIEW CANDIDATE  ·  NO COLLISION, NAVIGATION OR TRAVERSAL PROOF  ·  RUNTIME UNCHANGED", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 9, Color("#d2a97b"))


func _draw_tile(index: int, destination: Vector2) -> void:
	var source_x := float((index % ATLAS_COLUMNS) * TILE_SIZE)
	var source_y := float(floori(float(index) / float(ATLAS_COLUMNS)) * TILE_SIZE)
	draw_texture_rect_region(
		_atlas,
		Rect2(destination, Vector2(float(TILE_SIZE), float(TILE_SIZE))),
		Rect2(source_x, source_y, float(TILE_SIZE), float(TILE_SIZE))
	)


func _capture_viewport() -> void:
	var capture_absolute_path := ProjectSettings.globalize_path(CAPTURE_PATH)
	var capture_directory := capture_absolute_path.get_base_dir()
	DirAccess.make_dir_recursive_absolute(capture_directory)
	var image := get_viewport().get_texture().get_image()
	var error := image.save_png(capture_absolute_path)
	if error != OK:
		push_error("Qinghe wetland prop review capture failed: %s" % error_string(error))
	else:
		print("Qinghe wetland prop review capture saved: %s" % capture_absolute_path)
