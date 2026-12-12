@tool
extends Node2D
## PixelLab bridge image layered over the independently tested V7 route contract.


func _ready() -> void:
	var bridge := get_parent().get_node_or_null("CliffWestBridgeV7")
	if bridge == null:
		push_error("Cliff bridge art requires V7 bridge contract")
		return
	var placeholder := bridge.get_node_or_null("BridgeDeckLayout") as CanvasItem
	if placeholder != null:
		placeholder.visible = false
