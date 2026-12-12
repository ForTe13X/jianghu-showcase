@tool
extends "res://docs/design/art_trials/escort_v1_macro/escort_terrain_v1.gd"
## Same south Bézier centerline and width; color matched to the new soil tile.


func _emit(builder: SurfaceTool, point: Vector2, alpha: float) -> void:
	builder.set_color(Color(0.98, 0.95, 0.90, alpha * 0.94))
	builder.set_uv(point / road_uv_size)
	builder.add_vertex(Vector3(point.x, point.y, 0))
