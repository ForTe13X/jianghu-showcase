extends SceneTree

const MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn")
const OUTPUT_DIR := "res://labs/standalone_qinghe/evidence/scene_migration_sf02/"

func _initialize() -> void:
	call_deferred("_capture")

func _capture() -> void:
	await _capture_view("bamboo_map_overview.png", Vector2(1024, 576), Vector2(0.625, 0.625))
	await _capture_view("bamboo_map_district.png", Vector2(1024, 576), Vector2(2, 2))
	quit()

func _capture_view(filename: String, center: Vector2, zoom: Vector2) -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(1280, 720)
	viewport.transparent_bg = false
	viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	root.add_child(viewport)
	var map := MAP_SCENE.instantiate() as Node2D
	viewport.add_child(map)
	var camera := Camera2D.new()
	camera.position = center
	camera.zoom = zoom
	map.add_child(camera)
	camera.make_current()
	await process_frame
	await process_frame
	var viewport_texture := viewport.get_texture()
	if viewport_texture == null:
		push_error("Renderer returned no SubViewport texture")
		quit(1)
		return
	var image := viewport_texture.get_image()
	var absolute := ProjectSettings.globalize_path(OUTPUT_DIR + filename)
	var error := image.save_png(absolute)
	print("CAPTURE ", filename, " ", error, " ", image.get_width(), "x", image.get_height())
	viewport.queue_free()
	await process_frame
