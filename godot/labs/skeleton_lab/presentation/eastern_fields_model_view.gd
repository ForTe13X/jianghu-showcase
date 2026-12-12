class_name EasternFieldsModelView
extends "res://labs/skeleton_lab/presentation/outdoor_scene_model_view.gd"
## Exact Eastern Fields adapter. The shared renderer cannot select a new source
## through an incoming frame; legacy Eastern public entry points remain intact.

const MODEL_PATH := "res://labs/skeleton_lab/assets/eastern_fields_model_v1/eastern_fields.glb"
const Layout := preload("res://labs/skeleton_lab/presentation/eastern_fields_layout.gd")
const SOURCE_TILE := "tile.qinghe.eastern_fields"
const FIELD_GROUPS := ["Ground", "Water", "Cultivation", "Waystation", "StoneBridge", "FarmBridge", "Vegetation", "Details", "SourceAnchors"]
## Preserve the exact approved source roles and imported unique mesh aliases.
const ROOF_NODE_PATHS := {"NorthHall/Roof": "NorthHall/Roof_NorthHall",
	"WestBarn/Roof": "WestBarn/Roof_WestBarn", "EastStable/Roof": "EastStable/Roof_EastStable",
	"SouthShed/Roof": "SouthShed/Roof_SouthShed"}


func _profile_definition() -> Dictionary:
	return {"source_tile_id": SOURCE_TILE, "model_path": MODEL_PATH,
		"groups": FIELD_GROUPS, "occluder_aliases": ROOF_NODE_PATHS,
		"renderer_kind": "eastern_fields_shared_3d", "node_prefix": "EasternFields"}


func _valid_source_frame(candidate: Dictionary) -> bool:
	return Layout.is_valid_definition(candidate["layout"])
