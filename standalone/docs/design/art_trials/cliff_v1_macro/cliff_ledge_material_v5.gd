@tool
extends Node2D
## Opt-in PixelLab paving sampled on the V2 shelf footprint; no collision authority.

const TOPOLOGY = preload("res://docs/design/art_trials/cliff_v1_macro/cliff_macro_topology_v2.gd")
const PAVING: Texture2D = preload("res://docs/design/art_trials/cliff_v1_macro/cliff_ledge_texture_trial_v5.png")


func _ready() -> void:
	if get_child_count() > 0:
		return
	_add_material("LowerLedgePaving", TOPOLOGY.lower_shelf_polygon())
	_add_material("UpperLedgePaving", TOPOLOGY.upper_ledge_polygon())


func _add_material(label: String, footprint: PackedVector2Array) -> void:
	var surface := Polygon2D.new()
	surface.name = label
	surface.polygon = footprint
	surface.uv = footprint
	surface.texture = PAVING
	surface.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	surface.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	surface.z_index = -11
	add_child(surface)
	if Engine.is_editor_hint():
		surface.owner = self
