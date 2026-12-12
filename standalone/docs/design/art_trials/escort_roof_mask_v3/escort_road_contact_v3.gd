@tool
extends Node2D
## Candidate-only visual road. Two full-map meshes share one alpha-unioned
## Bézier corridor texture, so three arms do not stack at the junction.

const UNDERCOAT: Texture2D = preload("res://docs/design/art_trials/escort_roof_mask_v3/escort_road_undercoat_v3.png")
const CORE: Texture2D = preload("res://docs/design/art_trials/escort_roof_mask_v3/escort_road_core_v3.png")
const WORLD_SIZE := Vector2(2048.0, 1152.0)


func _ready() -> void:
	if get_node_or_null("Undercoat") != null:
		return
	_add_layer("Undercoat", UNDERCOAT, -10)
	_add_layer("Core", CORE, -9)


func _add_layer(layer_name: String, source: Texture2D, order: int) -> void:
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for corner: Vector2 in [Vector2.ZERO, Vector2(WORLD_SIZE.x, 0.0), WORLD_SIZE,
			Vector2.ZERO, WORLD_SIZE, Vector2(0.0, WORLD_SIZE.y)]:
		builder.set_uv(corner / WORLD_SIZE)
		builder.add_vertex(Vector3(corner.x, corner.y, 0.0))
	var surface := MeshInstance2D.new()
	surface.name = layer_name
	surface.mesh = builder.commit()
	surface.texture = source
	surface.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	surface.z_index = order
	add_child(surface)
	if Engine.is_editor_hint():
		surface.owner = self
