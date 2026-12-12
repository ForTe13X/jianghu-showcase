@tool
extends "res://docs/design/art_trials/cliff_v1_macro/cliff_ledge_material_v5.gd"
## Textured ledge follows the same curved contour as V16 collision.

const CURVED_TOPOLOGY = preload("res://docs/design/art_trials/cliff_v1_macro/cliff_macro_topology_v16.gd")


func _ready() -> void:
	if get_child_count() > 0:
		return
	_add_material("LowerLedgePaving", CURVED_TOPOLOGY.curved_lower_shelf_polygon())
	_add_material("UpperLedgePaving", TOPOLOGY.upper_ledge_polygon())
