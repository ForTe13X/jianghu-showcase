extends Node
## Isolated UI scale and disclosure gate. This scene does not exercise Main travel.

const JOURNEY: PackedScene = preload("res://labs/skeleton_lab/screens/journey_screen.tscn")
const PAINT: PackedScene = preload("res://docs/design/art_trials/journey_temple_blackwind_v1/journey_paint_overlay_v1.tscn")
const TEMPLE_TILE := "tile.qinghe.ruined_temple"
const BLACKWIND_TILE := "tile.qinghe.blackwind_foothill"

@export var reverse := false
@export var use_candidate := true
@export var redacted := false
@export var caravan_cell := Vector2i(19, 6)


func _ready() -> void:
	var values := {
		"activity": {},
		"binding": "isolated-static-art-preview",
		"days": 2,
		"reroute": {},
		"return_screen": SkeletonScreen.WORLD,
		"satiety_after": 60,
		"satiety_before": 80,
		"source_id": BLACKWIND_TILE if reverse else TEMPLE_TILE,
		"source_name": "黑风山麓" if reverse else "破庙",
		"source_terrain": "camp" if reverse else "ruin",
		"target_id": TEMPLE_TILE if reverse else BLACKWIND_TILE,
		"target_name": "未探明地" if redacted else ("破庙" if reverse else "黑风山麓"),
		"target_redacted": redacted,
		"target_terrain": "fog" if redacted else ("ruin" if reverse else "camp"),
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
	print("Temple/Blackwind static preview: candidate=", use_candidate,
		" reverse=", reverse, " redacted=", redacted, " cell=", caravan_cell)
	for _frame in 8:
		await get_tree().process_frame
	get_tree().quit()
