class_name SkeletonVegetationMass2D
extends Node2D
## Reusable, non-colliding canopy mass. Ground ownership and route collision remain with the map.

@export var texture: Texture2D
@export var patch_scale := Vector2(3.5, 3.5)
@export var flip_h := false
@export var flip_v := false
@export var trunk_footprint_size := Vector2(64.0, 32.0)
@export var trunk_footprint_offset := Vector2(0.0, 72.0)


func _ready() -> void:
	var canopy := Sprite2D.new()
	canopy.name = "CanopyMass"
	canopy.texture = texture
	canopy.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	canopy.centered = true
	canopy.flip_h = flip_h
	canopy.flip_v = flip_v
	canopy.scale = patch_scale
	canopy.z_index = -8
	add_child(canopy)
	var body := StaticBody2D.new()
	body.name = "TrunkFootprint"
	body.position = trunk_footprint_offset
	var collider := CollisionShape2D.new()
	collider.name = "CollisionShape2D"
	var rectangle := RectangleShape2D.new()
	rectangle.size = trunk_footprint_size
	collider.shape = rectangle
	body.add_child(collider)
	add_child(body)
