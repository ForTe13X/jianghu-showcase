extends Control
## Compatibility return address for retained detached trials and old shortcuts.
## The actual title and save projection belong to Main. This bridge routes only.

signal scene_change_started(destination: String)
signal scene_change_failed(destination: String, error_code: int)

@export_file("*.tscn") var world_scene_path := "res://labs/skeleton_lab/main.tscn"
@export var auto_forward := true

@onready var _status: Label = %Status
@onready var _retry: Button = %RetryButton

var _transition_pending := false


func _ready() -> void:
	_retry.pressed.connect(func() -> void: request_destination(world_scene_path))
	_retry.hide()
	if auto_forward:
		request_destination(world_scene_path)


func is_transition_pending() -> bool:
	return _transition_pending


func request_destination(destination: String) -> bool:
	if _transition_pending or destination != world_scene_path:
		return false
	if destination.is_empty() or not ResourceLoader.exists(destination, "PackedScene"):
		_report_failure(destination, ERR_FILE_NOT_FOUND)
		return false
	_transition_pending = true
	_status.text = %LoadingCopy.text
	_retry.disabled = true
	scene_change_started.emit(destination)
	_commit_destination.call_deferred(destination)
	return true


func _commit_destination(destination: String) -> void:
	if not is_inside_tree() or not _transition_pending:
		return
	var error := get_tree().change_scene_to_file(destination)
	if error != OK:
		_report_failure(destination, error)


func _report_failure(destination: String, error_code: int) -> void:
	_transition_pending = false
	_status.text = %FailureCopy.text % error_code
	_retry.show()
	_retry.disabled = false
	_retry.grab_focus()
	scene_change_failed.emit(destination, error_code)
