class_name WorldTileDisplayFacts
extends RefCounted
## `WorldTileState` 的玩家安全、只读展示投影。
##
## 本类型只决定「当前可见度允许 presentation 知道什么」，不决定画什么、按钮能不能按，也不接触
## GameState / reducer / RNG。unknown 不泄露名字、terrain 或 landmark；rough 允许玩家识别地点与地貌，
## 但不交出具体 landmark；known / insight 才透传 authored `known_pois`。`hidden_pois` 永不进入 DTO。

const SCHEMA_VERSION: int = 1
const KEYS: PackedStringArray = [
	"schema_version", "tile_id", "display_name", "terrain", "visibility", "known_landmark_ids",
]


static func project(tile: WorldTileState) -> Variant:
	if tile == null or not WorldTileState.VISIBILITIES.has(tile.visibility):
		push_error("WorldTileDisplayFacts.project: tile 必须是合法 WorldTileState")
		return null
	var disclose_identity := tile.visibility != "unknown"
	var disclose_landmarks := tile.visibility == "known" or tile.visibility == "insight"
	var out := {
		"schema_version": SCHEMA_VERSION,
		"tile_id": tile.id,
		"display_name": tile.display_name if disclose_identity else "",
		"terrain": tile.terrain if disclose_identity else "",
		"visibility": tile.visibility,
		"known_landmark_ids": tile.known_pois.duplicate() if disclose_landmarks else [],
	}
	return out if is_valid(out) else null


static func is_valid(value: Variant) -> bool:
	if typeof(value) != TYPE_DICTIONARY:
		return false
	var facts := value as Dictionary
	if facts.size() != KEYS.size():
		return false
	for key in KEYS:
		if not facts.has(key):
			return false
	if typeof(facts["schema_version"]) != TYPE_INT or int(facts["schema_version"]) != SCHEMA_VERSION:
		return false
	if typeof(facts["tile_id"]) != TYPE_STRING or String(facts["tile_id"]).is_empty():
		return false
	if typeof(facts["display_name"]) != TYPE_STRING or typeof(facts["terrain"]) != TYPE_STRING:
		return false
	if typeof(facts["visibility"]) != TYPE_STRING \
			or not WorldTileState.VISIBILITIES.has(String(facts["visibility"])):
		return false
	if typeof(facts["known_landmark_ids"]) != TYPE_ARRAY:
		return false
	for landmark_id in (facts["known_landmark_ids"] as Array):
		if typeof(landmark_id) != TYPE_STRING or String(landmark_id).is_empty():
			return false
	var visibility := String(facts["visibility"])
	if visibility == "unknown":
		return String(facts["display_name"]).is_empty() and String(facts["terrain"]).is_empty() \
			and (facts["known_landmark_ids"] as Array).is_empty()
	if String(facts["display_name"]).is_empty() or String(facts["terrain"]).is_empty():
		return false
	if visibility == "rough" and not (facts["known_landmark_ids"] as Array).is_empty():
		return false
	return true
