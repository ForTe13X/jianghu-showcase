extends Control

const RESULT_PATH := "res://reports/next_stage/b01/b01_runtime_capture.json"
var _capture_count := 0
var _captures: Array[Dictionary] = []


func _ready() -> void:
	call_deferred("_capture_after_render", "opening")


func _input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed:
		_capture_count += 1
		call_deferred("_capture_after_render", "input_%02d" % _capture_count)
	elif event is InputEventKey and event.pressed and not event.echo:
		_capture_count += 1
		call_deferred("_capture_after_render", "key_%02d" % _capture_count)


func _capture_after_render(label: String) -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	var image := get_viewport().get_texture().get_image()
	var path := "res://reports/next_stage/b01/b01_runtime_%s.png" % label
	var error := image.save_png(path)
	_captures.append({
		"label": label,
		"path": path,
		"frame": Engine.get_process_frames(),
		"viewport_size": [image.get_width(), image.get_height()],
		"save_error": error,
		"captured": error == OK,
	})
	var file := FileAccess.open(RESULT_PATH, FileAccess.WRITE)
	if file != null:
		file.store_string(JSON.stringify({
			"scene": get_tree().current_scene.scene_file_path,
			"editor_feature": OS.has_feature("editor"),
			"headless_child_env": OS.has_environment("GODOT_MCP_HEADLESS_CHILD"),
			"user_data_dir": OS.get_user_data_dir(),
			"runtime_autoloads": _runtime_autoload_state(),
			"captures": _captures,
		}, "\t"))
		file.close()


func _runtime_autoload_state() -> Dictionary:
	var result: Dictionary = {}
	var scene := get_tree().current_scene
	for node_name in ["MCPGameInspector", "MCPInputService", "MCPScreenshot"]:
		var service := scene.get_node_or_null(node_name) if scene != null else null
		result[node_name] = {
			"present": service != null,
			"process_mode": service.process_mode if service != null else -1,
			"is_processing": service.is_processing() if service != null else false,
		}
	return result
