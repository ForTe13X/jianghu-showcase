extends Node2D

const ATLAS_PATH := "res://labs/skeleton_lab/assets/encounter_tiles/candidates/qinghe_cliff_face_fragments_64px_2026-10-08/qinghe_cliff_face_fragments_64px.png"
const CAPTURE_PATH := "res://reports/next_stage/qinghe_cliff_face_fragments_64px_review_20261008.png"
const TILE_SIZE := 64
const ATLAS_COLUMNS := 4
const PREVIEW_ORDER := [1, 2, 5, 7]

var _atlas: Texture2D


func _ready() -> void:
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_atlas = load(ATLAS_PATH) as Texture2D
	if _atlas == null:
		push_error("Qinghe cliff face fragment review atlas could not be loaded")
		return
	queue_redraw()
	await RenderingServer.frame_post_draw
	_capture_viewport()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, Vector2(640.0, 360.0)), Color("#171d21"), true)
	var font: Font = ThemeDB.fallback_font
	draw_string(font, Vector2(20.0, 28.0), "QINGHE CLIFF FACE FRAGMENTS  /  64 PX REVIEW", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 17, Color("#e4d6b6"))
	draw_string(font, Vector2(20.0, 47.0), "Eight isolated vertical surface samples  ·  strata, fractures and sparse lichen", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#a9b6bd"))
	draw_string(font, Vector2(20.0, 78.0), "ATLAS  ·  8 VARIANTS / 64 PX CELLS", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 11, Color("#d7c9a9"))
	draw_string(font, Vector2(344.0, 78.0), "ENLARGED SURFACE SAMPLES", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 11, Color("#d7c9a9"))
	if _atlas == null:
		return
	draw_texture_rect(_atlas, Rect2(20.0, 90.0, 256.0, 128.0), false)
	for column: int in range(1, ATLAS_COLUMNS):
		var x := 20.0 + float(column * TILE_SIZE)
		draw_line(Vector2(x, 90.0), Vector2(x, 218.0), Color("#59645d"), 1.0, false)
	draw_line(Vector2(20.0, 154.0), Vector2(276.0, 154.0), Color("#59645d"), 1.0, false)
	draw_rect(Rect2(20.0, 90.0, 256.0, 128.0), Color("#59645d"), false, 1.0)
	var panel_origin := Vector2(344.0, 92.0)
	var panel_rect := Rect2(panel_origin, Vector2(192.0, 224.0))
	draw_rect(panel_rect, Color("#33433f"), true)
	draw_string(font, Vector2(354.0, 112.0), "SELECTED CELLS  ·  1.5×", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 9, Color("#c5b794"))
	draw_rect(Rect2(panel_origin + Vector2(0.0, 32.0), Vector2(192.0, 192.0)), Color("#283630"), true)
	for i: int in range(PREVIEW_ORDER.size()):
		var row := floori(float(i) / 2.0)
		var destination := panel_origin + Vector2(float((i % 2) * 96), 32.0 + float(row * 96))
		_draw_tile(PREVIEW_ORDER[i], Rect2(destination, Vector2(96.0, 96.0)))
		draw_rect(Rect2(destination, Vector2(96.0, 96.0)), Color("#596f60"), false, 1.0)
	draw_rect(panel_rect, Color("#596f60"), false, 1.0)
	draw_string(font, Vector2(344.0, 328.0), "Distinct silhouettes  ·  no shadows", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 9, Color("#c5b794"))
	draw_string(font, Vector2(20.0, 250.0), "Isolated samples; no connected wall or seam is defined.", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#c5b794"))
	draw_string(font, Vector2(20.0, 269.0), "No ledge, passage, portal, collision or walkability is encoded.", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#a9b6bd"))
	draw_string(font, Vector2(20.0, 346.0), "REVIEW CANDIDATE  ·  NO TOPOLOGY OR COLLISION AUTHORITY  ·  RUNTIME UNCHANGED", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 8, Color("#d2a97b"))


func _draw_tile(index: int, destination: Rect2) -> void:
	var source_x := float((index % ATLAS_COLUMNS) * TILE_SIZE)
	var source_y := float(floori(float(index) / float(ATLAS_COLUMNS)) * TILE_SIZE)
	draw_texture_rect_region(_atlas, destination, Rect2(source_x, source_y, float(TILE_SIZE), float(TILE_SIZE)))


func _capture_viewport() -> void:
	var capture_absolute_path := ProjectSettings.globalize_path(CAPTURE_PATH)
	DirAccess.make_dir_recursive_absolute(capture_absolute_path.get_base_dir())
	var image := get_viewport().get_texture().get_image()
	var error := image.save_png(capture_absolute_path)
	if error != OK:
		push_error("Qinghe cliff face fragment review capture failed: %s" % error_string(error))
	else:
		print("Qinghe cliff face fragment review capture saved: %s" % capture_absolute_path)
