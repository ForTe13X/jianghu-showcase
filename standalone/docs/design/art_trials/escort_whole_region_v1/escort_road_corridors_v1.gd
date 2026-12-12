@tool
extends "res://docs/design/art_trials/escort_v1_macro/escort_landscape_v4.gd"
## Reuse the approved west/east Bézier centerlines and widths; the single
## ImageGen landscape owns all non-road land instead of the old zone polygons.


func _ready() -> void:
	if get_child_count() > 0:
		return
	var west := _make_road(west_route(), 35.0, 55.0)
	west.name = "WestSearchCorridor"
	west.z_index = -10
	add_child(west)
	var east := _make_road(east_route(), 31.0, 52.0)
	east.name = "EastMilestoneCorridor"
	east.z_index = -10
	add_child(east)
	if Engine.is_editor_hint():
		west.owner = self
		east.owner = self


func _emit(builder: SurfaceTool, point: Vector2, color: Color) -> void:
	builder.set_color(Color(0.98, 0.95, 0.90, color.a * 0.94))
	builder.set_uv(point / road_uv_size)
	builder.add_vertex(Vector3(point.x, point.y, 0))
