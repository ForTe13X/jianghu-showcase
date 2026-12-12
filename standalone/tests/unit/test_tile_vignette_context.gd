extends GutTest
## DEMO-V1：skeleton-owned TileVignetteContext 只组合 contract DTO，不产生玩法权限。


func _facts() -> Dictionary:
	var grid := SkeletonGameState.assemble_world_grid(SkeletonGameState.new_game()) as WorldGrid
	var tile := SkeletonGameState.find_tile(grid, SkeletonGameState.WORLD_START_TILE)
	return WorldTileDisplayFacts.project(tile) as Dictionary


func _actions() -> Array:
	return [{
		"kind": "scavenge", "target_id": SkeletonGameState.WORLD_START_TILE,
		"enabled": true, "reason": "", "offer": {},
	}]


func test_context_is_exact_hash_bound_and_pure() -> void:
	var state := SkeletonGameState.new_game(77)
	var before := StateHash.of(state)
	var context := SkeletonTileVignetteContext.compose(state, _facts(), _actions()) as Dictionary
	assert_true(SkeletonTileVignetteContext.is_valid(context))
	assert_eq(context.keys(), Array(SkeletonTileVignetteContext.KEYS))
	assert_eq(context["snapshot_hash"], before)
	assert_eq(StateHash.of(state), before, "composition 不得修改 canonical state")
	(context["tile"] as Dictionary)["display_name"] = "伪造"
	assert_eq(StateHash.of(state), before, "consumer mutation 不得回写 canonical state")


func test_avatar_condition_is_derived_without_presentation_state() -> void:
	var ready := SkeletonGameState.new_game()
	var wounded := ready.duplicate(true)
	((wounded["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 10
	var down := ready.duplicate(true)
	((down["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 0
	for row in [[ready, "ready"], [wounded, "wounded"], [down, "down"]]:
		var context := SkeletonTileVignetteContext.compose(row[0], _facts(), _actions()) as Dictionary
		assert_eq((context["avatar"] as Dictionary)["condition_key"], row[1])
		assert_eq((context["avatar"] as Dictionary)["activity_key"], "idle")


func test_malformed_nested_dto_fails_closed() -> void:
	var context := SkeletonTileVignetteContext.compose(
		SkeletonGameState.new_game(), _facts(), _actions()) as Dictionary
	for mutation in ["extra_top", "missing_avatar", "extra_action", "unknown_action"]:
		var malformed := context.duplicate(true)
		match mutation:
			"extra_top": malformed["phase"] = 1
			"missing_avatar": (malformed["avatar"] as Dictionary).erase("activity_key")
			"extra_action": ((malformed["actions"] as Array)[0] as Dictionary)["label"] = "越权"
			"unknown_action": ((malformed["actions"] as Array)[0] as Dictionary)["kind"] = "sleep"
		assert_false(SkeletonTileVignetteContext.is_valid(malformed), mutation)


func test_invalid_state_fails_closed_before_nested_casts() -> void:
	var malformed := SkeletonGameState.new_game()
	(malformed["player"] as Dictionary)["stats"] = []
	assert_null(SkeletonTileVignetteContext.compose(malformed, _facts(), _actions()))
