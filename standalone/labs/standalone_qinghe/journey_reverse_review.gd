extends Node
## Visual QA only: Bamboo Pass -> Qinghe Journey direction in the native scene.

const JOURNEY := preload("res://labs/skeleton_lab/screens/journey_screen.tscn")
var _elapsed := 0.0


func _ready() -> void:
	var state := SkeletonGameState.new_game(1707)
	state["player_tile"] = SkeletonJourneyScreen.BAMBOO_TILE
	var context := SkeletonMain.journey_context(state,
		SkeletonJourneyScreen.QINGHE_TILE, SkeletonScreen.WORLD)
	if not SkeletonJourneyScreen.is_valid_context(context) \
			or SkeletonJourneyScreen.journey_art_direction(context) != -1:
		push_error("Reverse Journey review context invalid")
		get_tree().quit(1)
		return
	var screen := JOURNEY.instantiate() as SkeletonJourneyScreen
	screen.enter(context)
	add_child(screen)
	print("REVERSE REVIEW ", context["source_name"], " -> ", context["target_name"])


func _process(delta: float) -> void:
	_elapsed += delta
	if _elapsed > 2.0:
		get_tree().quit()
