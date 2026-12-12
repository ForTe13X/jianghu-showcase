@tool
extends Node2D
## Geometry-first lower shelf: PixelLab stone belongs to tested route corridors.
## The broad shelf remains available for separate scree/soil ownership layers.

const TOPOLOGY = preload("res://docs/design/art_trials/cliff_v1_macro/cliff_macro_topology_v16.gd")
const PAVING: Texture2D = preload("res://docs/design/art_trials/cliff_v1_macro/cliff_ledge_texture_trial_v5.png")


func _ready() -> void:
	if get_child_count() > 0:
		return
	_add_upper_ledge()
	for spec in [
		{"name": "SouthWornStone", "curve": TOPOLOGY.south_route(), "half_width": 63.0},
		{"name": "WestWornStone", "curve": TOPOLOGY.west_route(), "half_width": 66.0},
		{"name": "CreviceWornStone", "curve": TOPOLOGY.crevice_route(), "half_width": 55.0},
	]:
		_add_corridor(String(spec["name"]), spec["curve"] as Curve2D,
			float(spec["half_width"]))


func _add_upper_ledge() -> void:
	var surface := Polygon2D.new()
	surface.name = "UpperLedgePaving"
	surface.polygon = TOPOLOGY.upper_ledge_polygon()
	surface.uv = surface.polygon
	surface.texture = PAVING
	surface.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	surface.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	surface.z_index = -11
	add_child(surface)
	if Engine.is_editor_hint():
		surface.owner = self


func _add_corridor(label: String, curve: Curve2D, half_width: float) -> void:
	var points := curve.get_baked_points()
	var offsets := [-half_width - 32.0, -half_width, half_width, half_width + 32.0]
	var alphas := [0.0, 1.0, 1.0, 0.0]
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for index in range(points.size() - 1):
		var a := points[index]
		var b := points[index + 1]
		var an := _normal(points, index)
		var bn := _normal(points, index + 1)
		for band in range(3):
			var a0: Vector2 = a + an * offsets[band]
			var a1: Vector2 = a + an * offsets[band + 1]
			var b0: Vector2 = b + bn * offsets[band]
			var b1: Vector2 = b + bn * offsets[band + 1]
			_emit(builder, a0, alphas[band])
			_emit(builder, b0, alphas[band])
			_emit(builder, b1, alphas[band + 1])
			_emit(builder, a0, alphas[band])
			_emit(builder, b1, alphas[band + 1])
			_emit(builder, a1, alphas[band + 1])
	var surface := MeshInstance2D.new()
	surface.name = label
	surface.mesh = builder.commit()
	surface.texture = PAVING
	surface.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	surface.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	surface.z_index = -11
	add_child(surface)
	if Engine.is_editor_hint():
		surface.owner = self


func _normal(points: PackedVector2Array, index: int) -> Vector2:
	var before := (points[index] - points[maxi(index - 1, 0)]).normalized()
	var after := (points[mini(index + 1, points.size() - 1)] - points[index]).normalized()
	var tangent := (before + after).normalized()
	return Vector2(-tangent.y, tangent.x)


func _emit(builder: SurfaceTool, point: Vector2, alpha: float) -> void:
	builder.set_color(Color(1.0, 1.0, 1.0, alpha))
	builder.set_uv(point)
	builder.add_vertex(Vector3(point.x, point.y, 0.0))
