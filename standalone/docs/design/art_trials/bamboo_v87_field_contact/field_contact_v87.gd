extends Node2D
## Candidate-only layout correction for the east field beside the shared road.

const EXPECTED_V80_POSITION := Vector2(1774.0, 526.56)
const V87_POSITION := Vector2(1774.0, 494.56)


func _ready() -> void:
	var map := get_parent() as Node2D
	if map == null:
		push_error("V87 east field requires a BambooPass parent")
		return
	var field := map.get_node_or_null("Props/_TextureRect_10") as SkeletonWorldProp
	if field == null:
		push_error("V87 east field WorldProp is missing")
		return
	if field.position.distance_to(EXPECTED_V80_POSITION) > 0.1:
		push_error("V87 expected the V80 field placement, got %s" % field.position)
		return
	field.position = V87_POSITION
	var gate_spur := get_node_or_null("FieldGateSpur") as MeshInstance2D
	if gate_spur == null:
		push_error("V87 field gate spur is missing")
		return
	var path := Curve2D.new()
	path.bake_interval = 2.0
	path.add_point(Vector2(1774, 518), Vector2.ZERO, Vector2(0, -10))
	path.add_point(Vector2(1774, 480), Vector2(0, 10), Vector2.ZERO)
	gate_spur.set("curve", path)
	print("V87 east field: sprite and footprint shifted 32 px north to ", field.position, "; short Bézier gate spur joins the unchanged road")
