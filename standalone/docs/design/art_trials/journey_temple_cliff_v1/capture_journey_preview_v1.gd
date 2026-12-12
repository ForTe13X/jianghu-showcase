extends Node
## Static Journey UI fixtures only; they never ask Main to commit travel.

const JOURNEY: PackedScene = preload("res://labs/skeleton_lab/screens/journey_screen.tscn")
const PAINT: PackedScene = preload("res://docs/design/art_trials/journey_temple_cliff_v1/journey_paint_overlay_v1.tscn")
const TEMPLE_TILE := "tile.qinghe.ruined_temple"
const CLIFF_TILE := "tile.qinghe.stone_buddha_cliff"

@export var reverse := false
@export var use_candidate := true
@export var redacted := false
@export var caravan_cell := Vector2i(19, 6)


func _ready() -> void:
	var values := {
		"activity": {},
		"binding": "isolated-static-temple-cliff-art-preview",
		"days": 2,
		"reroute": {},
		"return_screen": SkeletonScreen.WORLD,
		"satiety_after": 60,
		"satiety_before": 80,
		"source_id": CLIFF_TILE if reverse else TEMPLE_TILE,
		"source_name": "石佛崖" if reverse else "破庙",
		"source_terrain": "mountain" if reverse else "ruin",
		"target_id": TEMPLE_TILE if reverse else CLIFF_TILE,
		"target_name": "未探明地" if redacted else ("破庙" if reverse else "石佛崖"),
		"target_redacted": redacted,
		"target_terrain": "fog" if redacted else ("ruin" if reverse else "mountain"),
	}
	var context: Dictionary = {}
	for key in SkeletonJourneyScreen.CONTEXT_KEYS:
		context[key] = values[key]
	assert(SkeletonJourneyScreen.is_valid_context(context))
	var journey := JOURNEY.instantiate() as SkeletonJourneyScreen
	journey.enter(context)
	add_child(journey)
	journey.set("_caravan_cell", caravan_cell)
	journey.queue_redraw()
	if use_candidate:
		var paint := PAINT.instantiate() as Control
		journey.add_child(paint)
		assert(bool(paint.visible) == (not redacted))
	print("Temple/Cliff static preview: candidate=", use_candidate,
		" reverse=", reverse, " redacted=", redacted, " cell=", caravan_cell)
	for _frame in 8:
		await get_tree().process_frame
	get_tree().quit()
