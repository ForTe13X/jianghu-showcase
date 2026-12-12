extends Node2D

const ATLAS_PATH := "res://labs/skeleton_lab/assets/encounter_tiles/candidates/qinghe_east_field_rows_64px_2026-10-08/qinghe_east_field_rows_64px.png"
const CAPTURE_PATH := "res://reports/next_stage/qinghe_east_field_rows_64px_review_20261008.png"
const TILE_SIZE := 64
const ATLAS_COLUMNS := 4
const SAMPLE_ORDER := [[0, 1, 3, 5], [4, 6, 2, 7]]

var _atlas: Texture2D


func _ready() -> void:
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_atlas = load(ATLAS_PATH) as Texture2D
	if _atlas == null:
		push_error("Qinghe East Fields crop review atlas could not be loaded")
		return
	queue_redraw()
	await RenderingServer.frame_post_draw
	_capture_viewport()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, Vector2(640.0, 360.0)), Color("#151b17"), true)
	var font: Font = ThemeDB.fallback_font
	draw_string(font, Vector2(20.0, 28.0), "QINGHE EAST FIELDS  /  64 PX CROP REVIEW", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 17, Color("#e4d6b6"))
	draw_string(font, Vector2(20.0, 47.0), "Twelve-color Qinghe palette  ·  decorative crops only", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#a9b69a"))
	draw_string(font, Vector2(20.0, 78.0), "ATLAS  ·  8 VARIANTS / 64 PX CELLS", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 11, Color("#d7c9a9"))
	draw_string(font, Vector2(344.0, 78.0), "ILLUSTRATIVE FIELD PLOT", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 11, Color("#d7c9a9"))

	if _atlas == null:
		return
	draw_texture_rect(_atlas, Rect2(20.0, 90.0, 256.0, 128.0), false)
	for column: int in range(1, ATLAS_COLUMNS):
		var x := 20.0 + float(column * TILE_SIZE)
		draw_line(Vector2(x, 90.0), Vector2(x, 218.0), Color("#59614e"), 1.0, false)
	draw_line(Vector2(20.0, 154.0), Vector2(276.0, 154.0), Color("#59614e"), 1.0, false)
	draw_rect(Rect2(20.0, 90.0, 256.0, 128.0), Color("#59614e"), false, 1.0)

	var panel_origin := Vector2(344.0, 92.0)
	var panel_rect := Rect2(panel_origin, Vector2(256.0, 192.0))
	draw_rect(panel_rect, Color("#336356"), true)
	draw_rect(Rect2(panel_origin + Vector2(0.0, 32.0), Vector2(256.0, 128.0)), Color("#2E5B54"), true)
	for row: int in range(SAMPLE_ORDER.size()):
		var items: Array = SAMPLE_ORDER[row]
		for column: int in range(items.size()):
			var destination := panel_origin + Vector2(float(column * TILE_SIZE), 32.0 + float(row * TILE_SIZE))
			_draw_tile(int(items[column]), destination)
			draw_rect(Rect2(destination, Vector2(64.0, 64.0)), Color("#65796c"), false, 1.0)
	draw_rect(panel_rect, Color("#65796c"), false, 1.0)

	draw_string(font, Vector2(20.0, 250.0), "Seedlings · grain · stubble · leafy beds", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#c5b794"))
	draw_string(font, Vector2(20.0, 269.0), "Vertical rows · flowers · mixed edge · sheaves", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#c5b794"))
	draw_string(font, Vector2(344.0, 315.0), "Green plot backdrop is illustrative, not map data.", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 9, Color("#a9b69a"))
	draw_string(font, Vector2(20.0, 346.0), "REVIEW CANDIDATE  ·  NO FARM LOGIC, COLLISION OR TRAVERSAL PROOF  ·  RUNTIME UNCHANGED", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 9, Color("#d2a97b"))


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
	DirAccess.make_dir_recursive_absolute(capture_absolute_path.get_base_dir())
	var image := get_viewport().get_texture().get_image()
	var error := image.save_png(capture_absolute_path)
	if error != OK:
		push_error("Qinghe East Fields crop review capture failed: %s" % error_string(error))
	else:
		print("Qinghe East Fields crop review capture saved: %s" % capture_absolute_path)
