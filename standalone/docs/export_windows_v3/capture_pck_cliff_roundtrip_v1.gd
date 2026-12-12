extends "res://docs/design/art_trials/journey_temple_cliff_v1/capture_normal_roundtrip_v1.gd"
## The production Main route from a release PCK. Captures go to writable user://.


func _shot(name: String) -> void:
	await RenderingServer.frame_post_draw
	var path := ProjectSettings.globalize_path(
		"user://pck_cliff_" + name + "_v1.png")
	var result := get_viewport().get_texture().get_image().save_png(path)
	if result != OK:
		_fail("PCK native screenshot failed: " + path)
