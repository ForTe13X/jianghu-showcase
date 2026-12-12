extends Node2D

const ATLAS_PATH := "res://labs/skeleton_lab/assets/encounter_tiles/candidates/bamboo_path_kit_64px_2026-10-08/bamboo_path_connectors_64px.png"
const CAPTURE_PATH := "res://reports/next_stage/bamboo_path_kit_64px_review_20261008.png"
const TILE_SIZE := 64
const ATLAS_COLUMNS := 4
const SAMPLE_MASKS: Array[Array] = [
	[0, 4, 0],
	[2, 15, 8],
	[0, 1, 0],
]

var _atlas: Texture2D


func _ready() -> void:
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_atlas = load(ATLAS_PATH) as Texture2D
	if _atlas == null:
		push_error("Bamboo 64 px path review atlas could not be loaded")
		return
	queue_redraw()
	await RenderingServer.frame_post_draw
	_capture_viewport()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, Vector2(640.0, 360.0)), Color("#151b17"), true)
	var font: Font = ThemeDB.fallback_font
	draw_string(font, Vector2(20.0, 28.0), "BAMBOO PASS  /  64 PX CONNECTOR REVIEW", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 17, Color("#e4d6b6"))
	draw_string(font, Vector2(20.0, 46.0), "Nine-color Qinghe palette  ·  visual candidate only", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#a9b69a"))
	draw_string(font, Vector2(24.0, 74.0), "ATLAS  ·  row-major masks 0–15", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 11, Color("#d7c9a9"))
	draw_string(font, Vector2(312.0, 74.0), "CONNECTED CROSS SAMPLE", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 11, Color("#d7c9a9"))

	if _atlas == null:
		return
	draw_texture_rect(_atlas, Rect2(24.0, 82.0, 256.0, 256.0), false)
	for grid_index: int in range(1, ATLAS_COLUMNS):
		var grid_x := 24.0 + float(grid_index * TILE_SIZE)
		var grid_y := 82.0 + float(grid_index * TILE_SIZE)
		draw_line(Vector2(grid_x, 82.0), Vector2(grid_x, 338.0), Color("#394237"), 1.0, false)
		draw_line(Vector2(24.0, grid_y), Vector2(280.0, grid_y), Color("#394237"), 1.0, false)

	var sample_origin := Vector2(352.0, 104.0)
	for row_index: int in range(SAMPLE_MASKS.size()):
		var row: Array = SAMPLE_MASKS[row_index]
		for column_index: int in range(row.size()):
			var mask := int(row[column_index])
			var source_x := float((mask % ATLAS_COLUMNS) * TILE_SIZE)
			var source_y := float(floori(float(mask) / float(ATLAS_COLUMNS)) * TILE_SIZE)
			var destination := Rect2(
				sample_origin.x + float(column_index * TILE_SIZE),
				sample_origin.y + float(row_index * TILE_SIZE),
				float(TILE_SIZE),
				float(TILE_SIZE)
			)
			draw_texture_rect_region(_atlas, destination, Rect2(source_x, source_y, float(TILE_SIZE), float(TILE_SIZE)))
			draw_rect(destination, Color("#59614e"), false, 1.0)

	draw_string(font, Vector2(312.0, 313.0), "bit 1=N  ·  2=E  ·  4=S  ·  8=W", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#c5b794"))
	draw_string(font, Vector2(312.0, 333.0), "Static masks only; no collision or navigation.", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 9, Color("#a9b69a"))
	draw_string(font, Vector2(312.0, 350.0), "REVIEW CANDIDATE  ·  runtime layout unchanged", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 9, Color("#d2a97b"))


func _capture_viewport() -> void:
	var capture_absolute_path := ProjectSettings.globalize_path(CAPTURE_PATH)
	var capture_directory := capture_absolute_path.get_base_dir()
	DirAccess.make_dir_recursive_absolute(capture_directory)
	var image := get_viewport().get_texture().get_image()
	var error := image.save_png(capture_absolute_path)
	if error != OK:
		push_error("Bamboo 64 px path review capture failed: %s" % error_string(error))
	else:
		print("Bamboo 64 px path review capture saved: %s" % capture_absolute_path)
