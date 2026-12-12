extends Node2D

const ATLAS_PATH := "res://labs/skeleton_lab/assets/encounter_tiles/candidates/bamboo_path_kit_2026-10-08/bamboo_path_masks_16px.png"
const CAPTURE_PATH := "res://reports/next_stage/bamboo_path_kit_review_20261008.png"
const SOURCE_TILE_SIZE := 16
const ATLAS_COLUMNS := 4
const ATLAS_SCALE := 4
const SAMPLE_SCALE := 3
const SAMPLE_MASKS: Array[Array] = [
	[0, 0, 4, 0, 0],
	[2, 10, 11, 10, 8],
	[0, 0, 0, 0, 0],
]

var _atlas: Texture2D


func _ready() -> void:
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_atlas = load(ATLAS_PATH) as Texture2D
	if _atlas == null:
		push_error("Bamboo path review atlas could not be loaded")
		return
	queue_redraw()
	await RenderingServer.frame_post_draw
	_capture_viewport()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, Vector2(640.0, 360.0)), Color("#151b17"), true)
	var font: Font = ThemeDB.fallback_font
	draw_string(font, Vector2(20.0, 29.0), "BAMBOO PASS  /  PATH MASK REVIEW", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 17, Color("#e4d6b6"))
	draw_string(font, Vector2(20.0, 46.0), "16 px candidate art  ·  all N/E/S/W connector masks", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#a9b69a"))

	draw_rect(Rect2(16.0, 58.0, 296.0, 294.0), Color("#202720"), true)
	draw_rect(Rect2(328.0, 58.0, 296.0, 294.0), Color("#202720"), true)
	draw_string(font, Vector2(26.0, 78.0), "ATLAS  ·  index = four-bit mask", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 11, Color("#d7c9a9"))
	draw_string(font, Vector2(340.0, 78.0), "CONNECTED SAMPLE  ·  T-JUNCTION", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 11, Color("#d7c9a9"))

	if _atlas == null:
		return
	draw_texture_rect(_atlas, Rect2(24.0, 87.0, SOURCE_TILE_SIZE * ATLAS_COLUMNS * ATLAS_SCALE, SOURCE_TILE_SIZE * ATLAS_COLUMNS * ATLAS_SCALE), false)
	for grid_index: int in range(1, ATLAS_COLUMNS):
		var grid_x := 24.0 + float(grid_index * SOURCE_TILE_SIZE * ATLAS_SCALE)
		var grid_y := 87.0 + float(grid_index * SOURCE_TILE_SIZE * ATLAS_SCALE)
		draw_line(Vector2(grid_x, 87.0), Vector2(grid_x, 343.0), Color("#394237"), 1.0, false)
		draw_line(Vector2(24.0, grid_y), Vector2(280.0, grid_y), Color("#394237"), 1.0, false)

	var sample_origin := Vector2(352.0, 121.0)
	var sample_tile_size := float(SOURCE_TILE_SIZE * SAMPLE_SCALE)
	for row_index: int in range(SAMPLE_MASKS.size()):
		var row: Array = SAMPLE_MASKS[row_index]
		for column_index: int in range(row.size()):
			var mask := int(row[column_index])
			var source_x := float((mask % ATLAS_COLUMNS) * SOURCE_TILE_SIZE)
			var source_y := float(floori(float(mask) / float(ATLAS_COLUMNS)) * SOURCE_TILE_SIZE)
			var destination := Rect2(
				sample_origin.x + float(column_index) * sample_tile_size,
				sample_origin.y + float(row_index) * sample_tile_size,
				sample_tile_size,
				sample_tile_size
			)
			draw_texture_rect_region(_atlas, destination, Rect2(source_x, source_y, SOURCE_TILE_SIZE, SOURCE_TILE_SIZE))
			draw_rect(destination, Color("#374137"), false, 1.0)

	draw_string(font, Vector2(340.0, 285.0), "bit 1 = N     bit 2 = E     bit 4 = S     bit 8 = W", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#c5b794"))
	draw_string(font, Vector2(340.0, 307.0), "Static connector preview; no collision or navigation data.", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 9, Color("#a9b69a"))
	draw_string(font, Vector2(340.0, 337.0), "REVIEW CANDIDATE  ·  runtime layout unchanged", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 9, Color("#d2a97b"))


func _capture_viewport() -> void:
	var capture_absolute_path := ProjectSettings.globalize_path(CAPTURE_PATH)
	var capture_directory := capture_absolute_path.get_base_dir()
	DirAccess.make_dir_recursive_absolute(capture_directory)
	var image := get_viewport().get_texture().get_image()
	var error := image.save_png(capture_absolute_path)
	if error != OK:
		push_error("Bamboo path review capture failed: %s" % error_string(error))
	else:
		print("Bamboo path review capture saved: %s" % capture_absolute_path)
