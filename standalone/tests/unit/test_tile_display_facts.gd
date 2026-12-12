extends GutTest
## DEMO-V1：world-owned、visibility-safe 的 TileDisplayFacts 派生投影。


func _tile(visibility: String) -> WorldTileState:
	return WorldTileState.from_dict({
		"id": "tile.qinghe.ruined_temple",
		"display_name": "破庙",
		"terrain": "ruin",
		"visibility": visibility,
		"known_pois": ["poi.qinghe.ruined_temple.well_path"],
		"hidden_pois": ["poi.qinghe.ruined_temple.hidden_cache"],
	})


func test_projection_has_one_exact_closed_shape() -> void:
	var facts := WorldTileDisplayFacts.project(_tile("known")) as Dictionary
	assert_eq(facts.keys(), Array(WorldTileDisplayFacts.KEYS))
	assert_true(WorldTileDisplayFacts.is_valid(facts))
	for mutation in [
		{"drop": "terrain"},
		{"add": "raw_state"},
		{"wrong_schema": true},
	]:
		var malformed := facts.duplicate(true)
		if mutation.has("drop"):
			malformed.erase(String(mutation["drop"]))
		elif mutation.has("add"):
			malformed[String(mutation["add"])] = {}
		else:
			malformed["schema_version"] = 2
		assert_false(WorldTileDisplayFacts.is_valid(malformed),
			"missing / extra / schema drift 必须 fail closed: %s" % [mutation])


func test_unknown_redacts_identity_terrain_and_every_landmark() -> void:
	var tile := _tile("unknown")
	var facts := WorldTileDisplayFacts.project(tile) as Dictionary
	assert_eq(facts["tile_id"], tile.id, "内部 intent 仍可携稳定 tile id")
	assert_eq(facts["display_name"], "")
	assert_eq(facts["terrain"], "")
	assert_eq(facts["known_landmark_ids"], [])
	assert_false(JSON.stringify(facts).contains("hidden_cache"))
	assert_false(JSON.stringify(facts).contains("well_path"))


func test_rough_discloses_place_and_terrain_but_not_landmark_ids() -> void:
	var facts := WorldTileDisplayFacts.project(_tile("rough")) as Dictionary
	assert_eq(facts["display_name"], "破庙")
	assert_eq(facts["terrain"], "ruin")
	assert_eq(facts["known_landmark_ids"], [])


func test_known_and_insight_disclose_only_authored_known_landmarks() -> void:
	for visibility in ["known", "insight"]:
		var facts := WorldTileDisplayFacts.project(_tile(visibility)) as Dictionary
		assert_eq(facts["known_landmark_ids"], ["poi.qinghe.ruined_temple.well_path"])
		assert_false(JSON.stringify(facts).contains("hidden_cache"))


func test_projection_is_pure_and_defensively_copies_landmarks() -> void:
	var tile := _tile("known")
	var before := tile.to_dict()
	var facts := WorldTileDisplayFacts.project(tile) as Dictionary
	(facts["known_landmark_ids"] as Array).append("poi.injected")
	assert_eq(tile.to_dict(), before, "projection 与 consumer mutation 都不得回写 WorldTileState")
	assert_eq(tile.known_pois, ["poi.qinghe.ruined_temple.well_path"])
	assert_false(JSON.stringify(tile.to_dict()).contains("poi.injected"))
