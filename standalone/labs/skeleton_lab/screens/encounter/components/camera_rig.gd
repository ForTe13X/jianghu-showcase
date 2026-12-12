class_name SkeletonCameraRig
extends Node2D
## Clamped camera that keeps the player's legacy interaction center at its old anchor.

@export var target_path: NodePath
@export var world_bounds := Rect2(Vector2.ZERO, Vector2(2048, 1152))
@export var screen_anchor := Vector2(0.5, 0.58)

@onready var _camera: Camera2D = %Camera2D
var _target: Node2D

func _ready() -> void:
	_target = get_node_or_null(target_path) as Node2D
	_camera.make_current()
	_sync_camera()

func _process(_delta: float) -> void:
	_sync_camera()

func sync_now() -> void:
	_sync_camera()

func set_target(target: Node2D) -> void:
	_target = target
	_sync_camera()

func _sync_camera() -> void:
	if not is_instance_valid(_camera) or not is_instance_valid(_target):
		return
	var view_size := get_viewport_rect().size / _camera.zoom
	if view_size.x <= 0.0 or view_size.y <= 0.0:
		return
	var target_point := _target.call("get_interaction_origin") as Vector2 if _target.has_method("get_interaction_origin") \
		else _target.global_position
	var max_origin := (world_bounds.size - view_size).max(Vector2.ZERO)
	var origin := (target_point - view_size * screen_anchor).clamp(world_bounds.position,
		world_bounds.position + max_origin).round()
	_camera.position = origin + view_size * 0.5 - global_position
