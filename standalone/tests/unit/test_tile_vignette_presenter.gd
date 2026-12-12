extends GutTest


func _context(tile_id: String) -> Dictionary:
	var state := SkeletonGameState.new_game()
	state["player_tile"] = tile_id
	var grid := SkeletonGameState.assemble_world_grid(state) as WorldGrid
	var facts := WorldTileDisplayFacts.project(SkeletonGameState.find_tile(grid, tile_id)) as Dictionary
	return SkeletonTileVignetteContext.compose(state, facts, [{
		"kind": "scavenge", "target_id": tile_id, "enabled": true,
		"reason": "", "offer": {},
	}]) as Dictionary


func test_three_admitted_tiles_have_stable_profiles() -> void:
	var expected := {
		"tile.qinghe.town": "qinghe_town.png",
		"tile.qinghe.bamboo_road": "bamboo_path.png",
		"tile.qinghe.ruined_temple": "ruined_temple.png",
	}
	for tile_id in expected:
		var profile := SkeletonTileVignettePresenter.project(_context(tile_id)) as Dictionary
		assert_true(SkeletonTileVignettePresenter.is_valid(profile))
		assert_eq(profile.keys(), Array(SkeletonTileVignettePresenter.KEYS))
		assert_true(String(profile["backdrop"]).ends_with(String(expected[tile_id])))


func test_unadmitted_tile_uses_quiet_fallback_without_guessing_art() -> void:
	var profile := SkeletonTileVignettePresenter.project(
		_context("tile.qinghe.abandoned_escort")) as Dictionary
	assert_eq(profile["backdrop"], "")
	assert_eq(profile["ambient_track"], "quiet")


func test_malformed_context_fails_closed() -> void:
	var context := _context("tile.qinghe.town")
	context["tile"] = {"tile_id": "tile.qinghe.ruined_temple"}
	assert_null(SkeletonTileVignettePresenter.project(context))
