class_name SkeletonTileVignettePresenter
extends RefCounted
## Deterministic, read-only art lookup for TileVignetteContext.
## Paths and animation names are presentation metadata, never canonical state.

const KEYS: PackedStringArray = ["backdrop", "accent", "ambient_track", "avatar_condition"]
const BACKDROPS: Dictionary = {
	"tile.qinghe.town": "res://labs/skeleton_lab/assets/backdrops/qinghe_town.png",
	"tile.qinghe.bamboo_road": "res://labs/skeleton_lab/assets/backdrops/bamboo_path.png",
	"tile.qinghe.ruined_temple": "res://labs/skeleton_lab/assets/backdrops/ruined_temple.png",
}
const ACCENTS: Dictionary = {
	"tile.qinghe.town": "c89a52",
	"tile.qinghe.bamboo_road": "6fa66f",
	"tile.qinghe.ruined_temple": "a66d59",
}
const AMBIENT: Dictionary = {
	"tile.qinghe.town": "water_market",
	"tile.qinghe.bamboo_road": "bamboo_wind",
	"tile.qinghe.ruined_temple": "dust_shafts",
}


static func project(context: Dictionary) -> Variant:
	if not SkeletonTileVignetteContext.is_valid(context):
		return null
	var tile := context["tile"] as Dictionary
	var tile_id := String(tile["tile_id"])
	var avatar := context["avatar"] as Dictionary
	return {
		"backdrop": String(BACKDROPS.get(tile_id, "")),
		"accent": String(ACCENTS.get(tile_id, "7d8791")),
		"ambient_track": String(AMBIENT.get(tile_id, "quiet")),
		"avatar_condition": String(avatar["condition_key"]),
	}


static func is_valid(value: Variant) -> bool:
	if typeof(value) != TYPE_DICTIONARY:
		return false
	var profile := value as Dictionary
	if profile.keys() != Array(KEYS):
		return false
	for key in KEYS:
		if typeof(profile[key]) != TYPE_STRING:
			return false
	return Color.html_is_valid(String(profile["accent"]))
