@tool
class_name SkeletonWorldProp
extends Node2D
## Reusable foot-anchored scenery instance for static encounter maps.

@export var texture: Texture2D:
	set(value):
		texture = value
		_sync_visual()
@export var sprite_offset := Vector2.ZERO
@export var footprints: Array[Rect2] = []:
	set(value):
		footprints = value
		_sync_collision()
@export var interaction_label := ""

@onready var _sprite: Sprite2D = %Sprite
@onready var _body: StaticBody2D = %Body

func _ready() -> void:
	_sync_visual()
	_sync_collision()

func _sync_visual() -> void:
	if not is_instance_valid(_sprite):
		return
	_sprite.texture = texture
	_sprite.position = sprite_offset

func _sync_collision() -> void:
	if not is_instance_valid(_body):
		return
	for child in _body.get_children():
		child.queue_free()
	for footprint in footprints:
		var shape_node := CollisionShape2D.new()
		var shape := RectangleShape2D.new()
		shape.size = footprint.size
		shape_node.shape = shape
		shape_node.position = footprint.position + footprint.size * 0.5
		_body.add_child(shape_node)
		if Engine.is_editor_hint():
			shape_node.owner = owner
