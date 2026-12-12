extends SceneTree

const PREVIEW := preload("res://labs/skeleton_lab/screens/encounter/preview/bamboo_movement_preview.tscn")
const OUTPUT := "res://labs/standalone_qinghe/evidence/scene_migration_sf03/"

func _initialize() -> void:
	call_deferred("_capture")

func _capture() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.transparent_bg = false
	viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	root.add_child(viewport)
	var preview := PREVIEW.instantiate() as Node2D
	viewport.add_child(preview)
	await process_frame
	await process_frame
	_save_capture(viewport, "player_actor_spawn.png")
	var map := preview.get_node("BambooPass") as Node2D
	var player := map.get_node("Props/PlayerActor") as CharacterBody2D
	var explore := map.get_node("ActionAnchors/explore") as Marker2D
	player.call("set_spawn_or_restore_position", explore.global_position + Vector2(0, 15))
	preview.get_node("CameraRig").call("sync_now")
	var interact := InputEventAction.new()
	interact.action = "interact"
	interact.pressed = true
	player.call("_unhandled_input", interact)
	await process_frame
	_save_capture(viewport, "player_actor_interaction.png")
	viewport.queue_free()
	await process_frame
	quit()

func _save_capture(viewport: SubViewport, filename: String) -> void:
	var texture := viewport.get_texture()
	if texture == null:
		push_error("Renderer returned no preview texture")
		quit(1)
		return
	var image := texture.get_image()
	image.resize(1280, 720, Image.INTERPOLATE_NEAREST)
	var path := ProjectSettings.globalize_path(OUTPUT + filename)
	var error := image.save_png(path)
	print("PLAYER_PREVIEW ", filename, " ", error, " ", image.get_width(), "x", image.get_height())
