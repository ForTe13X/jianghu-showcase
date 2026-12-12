extends Node2D
## Review a single Qinghe shrine prop and save a Godot-owned viewport capture.

const ASSET_PATH := "res://labs/skeleton_lab/assets/encounter_tiles/candidates/qinghe_roadside_shrine_fragment_64px_2026-10-08/qinghe_roadside_shrine_fragment_64px.png"
const IMAGE_PATH := "res://reports/next_stage/qinghe_roadside_shrine_fragment_64px_review_20261008.png"
const REPORT_PATH := "res://reports/next_stage/qinghe_roadside_shrine_fragment_64px_review_20261008.json"
const SOURCE_PATHS := [
	ASSET_PATH,
	"res://labs/skeleton_lab/demo/qinghe_roadside_shrine_fragment_64px_review.gd",
	"res://labs/skeleton_lab/demo/qinghe_roadside_shrine_fragment_64px_review.tscn",
]

var _prop: Texture2D


func _ready() -> void:
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_prop = load(ASSET_PATH) as Texture2D
	if _prop == null:
		push_error("Qinghe roadside shrine review prop could not be loaded")
		return
	queue_redraw()
	await get_tree().process_frame
	await RenderingServer.frame_post_draw
	_capture_viewport()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, Vector2(640.0, 360.0)), Color("#171d21"), true)
	var font: Font = ThemeDB.fallback_font
	draw_string(font, Vector2(20.0, 28.0), "QINGHE ROADSIDE SHRINE FRAGMENT  /  64 PX", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 16, Color("#e4d6b6"))
	draw_string(font, Vector2(20.0, 48.0), "One isolated prop study for the Bamboo Pass environment kit", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#a9b6bd"))
	draw_string(font, Vector2(20.0, 70.0), "NATIVE 1:1", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#d7c9a9"))
	draw_string(font, Vector2(142.0, 70.0), "ENLARGED 4X / NEAREST", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#d7c9a9"))
	draw_string(font, Vector2(438.0, 70.0), "ART NOTES", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("#d7c9a9"))
	if _prop == null:
		return
	var native_rect := Rect2(20.0, 82.0, 72.0, 72.0)
	draw_rect(native_rect, Color("#27312e"), true)
	draw_texture_rect(_prop, Rect2(24.0, 86.0, 64.0, 64.0), false)
	draw_rect(native_rect, Color("#596f60"), false, 1.0)
	var enlarged_rect := Rect2(142.0, 78.0, 256.0, 256.0)
	draw_rect(Rect2(138.0, 74.0, 264.0, 264.0), Color("#27312e"), true)
	draw_texture_rect(_prop, enlarged_rect, false)
	draw_rect(Rect2(138.0, 74.0, 264.0, 264.0), Color("#596f60"), false, 1.0)
	draw_string(font, Vector2(438.0, 104.0), "Broken tablet", HORIZONTAL_ALIGNMENT_LEFT, 174.0, 10, Color("#c5b794"))
	draw_string(font, Vector2(438.0, 122.0), "Low stepped footing", HORIZONTAL_ALIGNMENT_LEFT, 174.0, 10, Color("#c5b794"))
	draw_string(font, Vector2(438.0, 140.0), "Shallow carving", HORIZONTAL_ALIGNMENT_LEFT, 174.0, 10, Color("#c5b794"))
	draw_string(font, Vector2(438.0, 158.0), "Blue-gray stone", HORIZONTAL_ALIGNMENT_LEFT, 174.0, 10, Color("#c5b794"))
	draw_string(font, Vector2(438.0, 176.0), "Sparse lichen", HORIZONTAL_ALIGNMENT_LEFT, 174.0, 10, Color("#c5b794"))
	draw_line(Vector2(438.0, 194.0), Vector2(616.0, 194.0), Color("#46544e"), 1.0, false)
	draw_string(font, Vector2(438.0, 214.0), "ART ONLY", HORIZONTAL_ALIGNMENT_LEFT, 174.0, 9, Color("#d2a97b"))
	draw_string(font, Vector2(438.0, 234.0), "No floor tile or seam", HORIZONTAL_ALIGNMENT_LEFT, 174.0, 9, Color("#a9b6bd"))
	draw_string(font, Vector2(438.0, 251.0), "No collision or nav", HORIZONTAL_ALIGNMENT_LEFT, 174.0, 9, Color("#a9b6bd"))
	draw_string(font, Vector2(438.0, 268.0), "No portal / route", HORIZONTAL_ALIGNMENT_LEFT, 174.0, 9, Color("#a9b6bd"))
	draw_string(font, Vector2(20.0, 178.0), "64 x 64 / 9 colors", HORIZONTAL_ALIGNMENT_LEFT, 112.0, 9, Color("#a9b6bd"))
	draw_string(font, Vector2(20.0, 199.0), "Isolated prop study", HORIZONTAL_ALIGNMENT_LEFT, 112.0, 9, Color("#c5b794"))
	draw_string(font, Vector2(20.0, 220.0), "No route or collider", HORIZONTAL_ALIGNMENT_LEFT, 112.0, 9, Color("#a9b6bd"))
	draw_string(font, Vector2(20.0, 241.0), "Art review pending", HORIZONTAL_ALIGNMENT_LEFT, 112.0, 9, Color("#c5b794"))
	draw_string(font, Vector2(20.0, 350.0), "REVIEW CANDIDATE  ·  NO TOPOLOGY AUTHORITY  ·  RUNTIME UNCHANGED", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 8, Color("#d2a97b"))


func _capture_viewport() -> void:
	var screenshot_absolute_path := ProjectSettings.globalize_path(IMAGE_PATH)
	var screenshot_directory := screenshot_absolute_path.get_base_dir()
	if DirAccess.make_dir_recursive_absolute(screenshot_directory) != OK:
		push_error("Qinghe roadside shrine review capture directory could not be created")
		return
	var screenshot := get_viewport().get_texture().get_image()
	if screenshot == null or screenshot.is_empty():
		push_error("Qinghe roadside shrine review received an empty viewport image")
		return
	if screenshot.save_png(screenshot_absolute_path) != OK:
		push_error("Qinghe roadside shrine review could not save its viewport image")
		return
	var report := {
		"schema_version": 1,
		"evidence_type": "qinghe_shrine_prop_godot_viewport_capture",
		"captured_utc": Time.get_datetime_string_from_system(true),
		"git_head": _git_head(),
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"scene": "res://labs/skeleton_lab/demo/qinghe_roadside_shrine_fragment_64px_review.tscn",
		"asset": ASSET_PATH,
		"capture_method": "Godot running-scene ViewportTexture saved by this scene; no desktop capture",
		"viewport_resolution": [screenshot.get_width(), screenshot.get_height()],
		"image_sha256": _sha256_path(screenshot_absolute_path),
		"source_sha256": _source_hashes(),
		"limits": [
			"Static art review only; this is not gameplay or human acceptance evidence.",
			"The prop does not define collision, navigation, walkability, a connected wall, portal, or route.",
			"Owner visual approval and full kit review remain pending."
		]
	}
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		push_error("Qinghe roadside shrine review could not write its capture report")
		return
	report_file.store_string(JSON.stringify(report, "\t") + "\n")
	report_file.close()
	print("QINGHE_SHRINE_REVIEW_CAPTURE " + JSON.stringify(report))


func _source_hashes() -> Array[Dictionary]:
	var hashes: Array[Dictionary] = []
	for source_path in SOURCE_PATHS:
		var absolute_path := ProjectSettings.globalize_path(source_path)
		hashes.append({
			"path": source_path.replace("res://", "godot/"),
			"sha256": _sha256_path(absolute_path),
		})
	return hashes


func _sha256_path(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	if context.start(HashingContext.HASH_SHA256) != OK:
		return ""
	context.update(file.get_buffer(file.get_length()))
	return context.finish().hex_encode()


func _git_head() -> String:
	var output: Array = []
	if OS.execute("git", ["rev-parse", "HEAD"], output, true) != 0 or output.is_empty():
		return "unavailable"
	return String(output[0]).strip_edges()
