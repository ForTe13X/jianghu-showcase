extends Node2D
## Candidate-only visual connection from the east loop to the canonical cache anchor.


func _ready() -> void:
	var lane := get_node_or_null("CacheSpurRibbon") as MeshInstance2D
	if lane == null:
		push_error("V82 cache spur ribbon missing")
		return
	var path := Curve2D.new()
	path.bake_interval = 3.0
	path.add_point(Vector2(1675, 922), Vector2.ZERO, Vector2(20, 18))
	path.add_point(Vector2(1710, 955), Vector2(-17, -14), Vector2(23, 14))
	path.add_point(Vector2(1750, 982), Vector2(-21, -13), Vector2(15, 9))
	path.add_point(Vector2(1785, 995), Vector2(-17, -4), Vector2.ZERO)
	lane.set("curve", path)
	print("V82 hidden-cache approach: 4 cubic anchors, same road texture")
