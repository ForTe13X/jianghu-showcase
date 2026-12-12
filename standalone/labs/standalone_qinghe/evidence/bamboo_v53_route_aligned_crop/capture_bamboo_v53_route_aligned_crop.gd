extends Node2D
## Renders the current Bamboo map at the measured west-to-district camera crop.
## This is a static composition receipt; V49 remains the movement proof.

const CAPTURE_PATH := "res://labs/standalone_qinghe/evidence/bamboo_v53_route_aligned_crop/current_macro_crop.png"

@onready var _camera: Camera2D = $ReviewCamera


func _ready() -> void:
	_camera.make_current()
	await get_tree().process_frame
	await RenderingServer.frame_post_draw
	var capture := get_viewport().get_texture().get_image()
	if capture.is_empty():
		push_error("V53 camera crop produced an empty viewport image")
		get_tree().quit(1)
		return
	var result := capture.save_png(CAPTURE_PATH)
	if result != OK:
		push_error("V53 camera crop could not be saved: " + error_string(result))
		get_tree().quit(1)
		return
	print("V53 current Bamboo crop saved at ", CAPTURE_PATH, " size=", capture.get_size(), " player_foot=", $BambooPass/Props/PlayerActor.global_position, " camera_origin=(390,320)")
	get_tree().quit()
