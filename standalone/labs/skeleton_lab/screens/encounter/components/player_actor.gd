class_name SkeletonPlayerActor
extends CharacterBody2D
## Native world-space controller. Its root pivot is the player's feet.

signal interaction_requested

const LEGACY_PLAYER_OFFSET := Vector2(12, 33)

@export var walk_speed := 118.0
@export var input_enabled := true:
	set(value):
		input_enabled = value
		_update_input_gate()

@onready var _interaction_origin: Marker2D = %InteractionOrigin

var _modal_open := false
var _request_pending := false
var _window_focused := true
var _release_gate := false

func _ready() -> void:
	_ensure_movement_actions()
	velocity = Vector2.ZERO

func _physics_process(_delta: float) -> void:
	if not _world_input_available():
		velocity = Vector2.ZERO
		return
	if _release_gate:
		if not _any_movement_action_pressed():
			_release_gate = false
		velocity = Vector2.ZERO
		return
	var axis := Input.get_vector("move_left", "move_right", "move_up", "move_down")
	velocity = axis * walk_speed
	move_and_slide()

func _unhandled_input(event: InputEvent) -> void:
	if _world_input_available() and event.is_action_pressed("interact"):
		interaction_requested.emit()
		var viewport := get_viewport()
		if viewport != null:
			viewport.set_input_as_handled()

func set_spawn_or_restore_position(feet_position: Vector2) -> bool:
	if not feet_position.is_finite():
		return false
	global_position = feet_position
	velocity = Vector2.ZERO
	return true

func get_interaction_origin() -> Vector2:
	return _interaction_origin.global_position

func get_legacy_top_left_position() -> Vector2:
	return global_position - LEGACY_PLAYER_OFFSET

func set_modal_open(open: bool) -> void:
	_modal_open = open
	_update_input_gate()

func set_request_pending(pending: bool) -> void:
	_request_pending = pending
	_update_input_gate()

func set_window_focused(focused: bool) -> void:
	if not focused:
		_release_gate = true
	_window_focused = focused
	_update_input_gate()

func _notification(what: int) -> void:
	if what == NOTIFICATION_APPLICATION_FOCUS_OUT or what == NOTIFICATION_WM_WINDOW_FOCUS_OUT:
		set_window_focused(false)
	elif what == NOTIFICATION_APPLICATION_FOCUS_IN or what == NOTIFICATION_WM_WINDOW_FOCUS_IN:
		set_window_focused(true)

func _world_input_available() -> bool:
	return input_enabled and not _modal_open and not _request_pending and _window_focused and is_inside_tree()

func _update_input_gate() -> void:
	if not is_node_ready() or _world_input_available():
		return
	velocity = Vector2.ZERO

func _ensure_movement_actions() -> void:
	var actions := ["move_left", "move_right", "move_up", "move_down"]
	var sources := ["ui_left", "ui_right", "ui_up", "ui_down"]
	var wasm: Array[Key] = [KEY_A, KEY_D, KEY_W, KEY_S]
	for index in actions.size():
		var action := String(actions[index])
		if not InputMap.has_action(action):
			InputMap.add_action(action, 0.2)
		if InputMap.action_get_events(action).is_empty():
			for source_event in InputMap.action_get_events(String(sources[index])):
				InputMap.action_add_event(action, source_event.duplicate())
		var physical := InputEventKey.new()
		physical.physical_keycode = wasm[index]
		_add_event_if_missing(action, physical)
	if not InputMap.has_action("interact"):
		InputMap.add_action("interact", 0.2)
	var interact_key := InputEventKey.new()
	interact_key.physical_keycode = KEY_E
	_add_event_if_missing("interact", interact_key)

func _add_event_if_missing(action: String, event: InputEvent) -> void:
	for existing in InputMap.action_get_events(action):
		if existing.as_text() == event.as_text():
			return
	InputMap.action_add_event(action, event)

func _any_movement_action_pressed() -> bool:
	return Input.is_action_pressed("move_left") or Input.is_action_pressed("move_right") \
		or Input.is_action_pressed("move_up") or Input.is_action_pressed("move_down")
