@tool
extends "res://docs/design/art_trials/bandit_v1_macro/bandit_route_network_v6.gd"
## Candidate-only textured road surface; V6 curves and widths stay fixed.

const ROAD_ATLAS: Texture2D = preload("res://docs/design/art_trials/bandit_v1_macro/bandit_foothill_wang64.png")
const ROAD_SHADER: Shader = preload("res://docs/design/art_trials/bandit_v1_macro/bandit_road_atlas_v9.gdshader")


func _make_road(curve: Curve2D, core_width: float) -> MeshInstance2D:
	var road := super._make_road(curve, core_width)
	var atlas_material := ShaderMaterial.new()
	atlas_material.shader = ROAD_SHADER
	atlas_material.set_shader_parameter("road_atlas", ROAD_ATLAS)
	road.material = atlas_material
	return road
