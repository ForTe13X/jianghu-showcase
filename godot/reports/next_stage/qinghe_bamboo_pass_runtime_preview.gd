extends Control
## Launches the real Bamboo Road encounter screen for Godot viewport review.

const TILE_ID := "tile.qinghe.bamboo_road"
const ENCOUNTER_SCENE := "res://labs/skeleton_lab/screens/encounter_tile_screen.tscn"


func _ready() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var world_rng := RngService.new(SkeletonGameState.run_seed(state))
	var moved := SkeletonGameState.move_to(state, TILE_ID, world_rng)
	var moved_state := moved.get("state", {}) as Dictionary
	if String(moved_state.get("player_tile", "")) != TILE_ID:
		push_error("Could not assemble the canonical Bamboo Road state")
		return
	var context := SkeletonMain.encounter_context(moved_state)
	if context.is_empty():
		push_error("Could not resolve the canonical Bamboo Road encounter context")
		return
	var encounter := load(ENCOUNTER_SCENE).instantiate() as SkeletonEncounterTileScreen
	encounter.enter(context)
	add_child(encounter)
