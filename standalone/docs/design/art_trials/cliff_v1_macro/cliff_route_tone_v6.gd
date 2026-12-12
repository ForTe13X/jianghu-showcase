@tool
extends Node2D
## Candidate visual tuning only; V2 route mesh geometry and collision are unchanged.


func _ready() -> void:
	var topology := get_parent().get_node_or_null("CliffMacroTopologyV2")
	if topology == null:
		push_error("Cliff route tone requires V2 topology")
		return
	for route_name in ["SouthLowerRoute", "WestOuterSteps", "EastCreviceRoute"]:
		var ribbon := topology.get_node_or_null(route_name) as CanvasItem
		if ribbon != null:
			ribbon.modulate = Color(0.20, 0.27, 0.31, 0.50)
	var upper := topology.get_node_or_null("EastUpperLedge") as CanvasItem
	if upper != null:
		upper.modulate = Color(0.18, 0.31, 0.39, 0.49)
