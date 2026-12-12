@tool
class_name SkeletonPatrolActor
extends Node2D
## Foot-pivoted visual for an existing catalog actor. Patrols are presentation only.

@export var actor_name := ""
@export_enum("neutral", "hostile") var role := "neutral"
@export var sprite_texture: Texture2D
@export var patrol_points := PackedVector2Array()
@export var patrol_speed := 0.0
@export var awareness_radius := 0.0
@export var linked_action_id := ""

@onready var _sprite: Sprite2D = %Sprite
var _route_index := 1

func _ready() -> void:
	if not actor_name.is_empty():
		name = StringName("Actor_" + actor_name)
	if is_instance_valid(_sprite):
		_sprite.texture = sprite_texture
		_sprite.modulate = Color(1.0, 0.82, 0.72) if role == "hostile" else Color.WHITE

func _process(delta: float) -> void:
	if delta <= 0.0 or patrol_speed <= 0.0 or patrol_points.size() < 2:
		return
	var remaining := patrol_speed * delta
	var guard := 0
	while remaining > 0.0 and guard < 32:
		var target: Vector2 = patrol_points[_route_index]
		var distance := position.distance_to(target)
		if distance <= remaining + 0.001:
			position = target
			remaining -= distance
			_route_index = (_route_index + 1) % patrol_points.size()
		else:
			position = position.move_toward(target, remaining)
			remaining = 0.0
		guard += 1

func set_alerted(alerted: bool) -> void:
	if is_instance_valid(_sprite):
		_sprite.modulate = Color(1.0, 0.54, 0.42) if alerted else (Color(1.0, 0.82, 0.72) if role == "hostile" else Color.WHITE)

func _get_configuration_warnings() -> PackedStringArray:
	var warnings := PackedStringArray()
	if actor_name.is_empty():
		warnings.append("Bind this visual to a catalog actor name.")
	if sprite_texture == null:
		warnings.append("Assign the actor's existing catalog texture.")
	if patrol_points.is_empty():
		warnings.append("Assign the catalog patrol path (a stationary actor uses one point).")
	if patrol_speed < 0.0 or awareness_radius < 0.0:
		warnings.append("Patrol speed and awareness radius must be non-negative.")
	return warnings
