@tool
extends "res://docs/design/art_trials/bandit_v1_macro/bandit_route_network_v6.gd"
## Candidate-only narrower road geometry and calmer atlas material.

const ROAD_ATLAS: Texture2D = preload("res://docs/design/art_trials/bandit_v1_macro/bandit_foothill_wang64.png")
const ROAD_SHADER: Shader = preload("res://docs/design/art_trials/bandit_v1_macro/bandit_road_atlas_v10.gdshader")


func _ready() -> void:
	if get_child_count() > 0:
		return
	var floor := TextureRect.new()
	floor.name = "FoothillFloorTrial"
	floor.size = Vector2(2048, 1152)
	floor.texture = floor_texture
	floor.stretch_mode = TextureRect.STRETCH_TILE
	floor.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	floor.modulate = Color(0.43, 0.62, 0.64, 1.0)
	floor.mouse_filter = Control.MOUSE_FILTER_IGNORE
	floor.z_index = -11
	add_child(floor)
	for definition in [
		{"name": "SouthSupplyRoad", "curve": south_route(), "width": 31.0},
		{"name": "WestWatchShedSpur", "curve": west_route(), "width": 24.0},
		{"name": "EastGrainRoad", "curve": east_route(), "width": 25.0},
	]:
		var road := _make_road(definition["curve"] as Curve2D, float(definition["width"]))
		road.name = String(definition["name"])
		add_child(road)
		if Engine.is_editor_hint():
			road.owner = self
	if Engine.is_editor_hint():
		floor.owner = self


func _make_road(curve: Curve2D, core_width: float) -> MeshInstance2D:
	var road := super._make_road(curve, core_width)
	var atlas_material := ShaderMaterial.new()
	atlas_material.shader = ROAD_SHADER
	atlas_material.set_shader_parameter("road_atlas", ROAD_ATLAS)
	road.material = atlas_material
	return road
