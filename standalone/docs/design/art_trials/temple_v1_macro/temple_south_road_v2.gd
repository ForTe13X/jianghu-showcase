@tool
extends MeshInstance2D
## Reusable scene wrapper around the established layered Bezier road mesh.

const MATERIAL := preload("res://docs/design/art_trials/temple_v1_macro/temple_macro_candidate_v1.gd")


func _ready() -> void:
	if mesh != null:
		return
	var maker := MATERIAL.new()
	var generated := maker._make_south_road()
	mesh = generated.mesh
	texture = generated.texture
	generated.free()
	maker.free()
