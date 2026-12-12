@tool
extends "res://docs/design/art_trials/escort_v1_macro/escort_crop_fields_v11.gd"
## Soft irregular soil beds behind the reusable PixelLab crop rows.

const SOIL: Texture2D = preload("res://docs/design/art_trials/escort_v1_macro/escort_flat_soil_32.png")
var _bed_outlines := [
	PackedVector2Array([Vector2(1715, 170), Vector2(1930, 155), Vector2(2070, 180),
		Vector2(2065, 585), Vector2(1960, 615), Vector2(1810, 590), Vector2(1700, 550)]),
	PackedVector2Array([Vector2(1700, 750), Vector2(1810, 728), Vector2(1950, 745),
		Vector2(2070, 725), Vector2(2070, 1095), Vector2(1950, 1114),
		Vector2(1800, 1084), Vector2(1700, 1100)]),
]


func _ready() -> void:
	super._ready()
	for index in _bed_outlines.size():
		var mesh := _make_bed(_smoothed(_bed_outlines[index]))
		mesh.name = "SoilBed_%d" % index
		add_child(mesh)
		if Engine.is_editor_hint():
			mesh.owner = self


func _smoothed(vertices: PackedVector2Array) -> PackedVector2Array:
	var curve := Curve2D.new()
	curve.bake_interval = 12.0
	for index in vertices.size():
		var tangent := (vertices[(index + 1) % vertices.size()] -
			vertices[(index - 1 + vertices.size()) % vertices.size()]) * 0.10
		curve.add_point(vertices[index], -tangent, tangent)
	var tangent := (vertices[1] - vertices[vertices.size() - 1]) * 0.10
	curve.add_point(vertices[0], -tangent, tangent)
	var result := curve.get_baked_points()
	if result.size() > 1 and result[0].distance_to(result[-1]) < 0.1:
		result.remove_at(result.size() - 1)
	return result


func _make_bed(outer: PackedVector2Array) -> MeshInstance2D:
	var center := Vector2.ZERO
	for point in outer:
		center += point
	center /= float(outer.size())
	var inner := PackedVector2Array()
	for point in outer:
		inner.append(point.lerp(center, 0.10))
	var triangulated := Geometry2D.triangulate_polygon(inner)
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	var soil_color := Color(0.93, 0.90, 0.79, 0.96)
	var clear := Color(soil_color.r, soil_color.g, soil_color.b, 0.0)
	for index in range(0, triangulated.size(), 3):
		_emit(builder, inner[triangulated[index]], soil_color)
		_emit(builder, inner[triangulated[index + 1]], soil_color)
		_emit(builder, inner[triangulated[index + 2]], soil_color)
	for index in outer.size():
		var next := (index + 1) % outer.size()
		_emit(builder, outer[index], clear)
		_emit(builder, inner[index], soil_color)
		_emit(builder, inner[next], soil_color)
		_emit(builder, outer[index], clear)
		_emit(builder, inner[next], soil_color)
		_emit(builder, outer[next], clear)
	var result := MeshInstance2D.new()
	result.mesh = builder.commit()
	result.texture = SOIL
	result.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	result.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	result.z_index = -9
	return result


func _emit(builder: SurfaceTool, point: Vector2, color: Color) -> void:
	builder.set_color(color)
	builder.set_uv(point / 32.0)
	builder.add_vertex(Vector3(point.x, point.y, 0))
