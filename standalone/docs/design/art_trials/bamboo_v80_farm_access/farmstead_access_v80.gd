extends Node2D
## Candidate-only service lane; original field and crop row remain reusable WorldProps.


func _ready() -> void:
	var map := get_parent() as Node2D
	if map == null:
		push_error("V80 farm access requires a BambooPass parent")
		return
	var field := map.get_node_or_null("Props/_TextureRect_10") as Node2D
	var roadside_row := map.get_node_or_null("Props/_TextureRect_26") as Node2D
	if field == null or roadside_row == null:
		push_error("V80 farm props missing")
		return
	field.position = Vector2(1774, 526.56)
	roadside_row.position.x = 1980.0
	var lane := get_node_or_null("FarmsteadServiceLane") as MeshInstance2D
	if lane == null:
		push_error("V80 service lane missing")
		return
	var path := Curve2D.new()
	path.bake_interval = 3.0
	path.add_point(Vector2(1800, 520), Vector2.ZERO, Vector2(32, 0))
	path.add_point(Vector2(1855, 525), Vector2(-22, 0), Vector2(19, 0))
	path.add_point(Vector2(1880, 490), Vector2(0, 21), Vector2(0, -20))
	path.add_point(Vector2(1880, 420), Vector2(0, 22), Vector2(0, -22))
	path.add_point(Vector2(1880, 360), Vector2(0, 20), Vector2(-18, -10))
	path.add_point(Vector2(1825, 300), Vector2(28, 30), Vector2.ZERO)
	lane.set("curve", path)
	print("V80 farmstead lane: ", path.point_count, " cubic anchors; field shifted 16px")
