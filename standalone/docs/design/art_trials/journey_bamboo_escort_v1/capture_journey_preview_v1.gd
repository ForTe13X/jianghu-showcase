extends Node
## Static Journey UI scale check only. No Main travel or canonical state.

const JOURNEY: PackedScene = preload("res://labs/skeleton_lab/screens/journey_screen.tscn")
const PAINT: PackedScene = preload("res://docs/design/art_trials/journey_bamboo_escort_v1/journey_paint_overlay_v1.tscn")
const BAMBOO_TILE := "tile.qinghe.bamboo_road"
const ESCORT_TILE := "tile.qinghe.abandoned_escort"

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
		"source_id": ESCORT_TILE if reverse else BAMBOO_TILE,
		"source_name": "废镖局" if reverse else "竹林道",
		"source_terrain": "hill" if reverse else "bamboo_forest",
		"target_id": BAMBOO_TILE if reverse else ESCORT_TILE,
		"target_name": "未探明地" if redacted else ("竹林道" if reverse else "废镖局"),
		"target_redacted": redacted,
		"target_terrain": "fog" if redacted else ("bamboo_forest" if reverse else "hill"),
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
	print("Journey Bamboo/Escort static preview: candidate=", use_candidate,
		" reverse=", reverse, " redacted=", redacted, " cell=", caravan_cell)
	for _frame in 8:
		await get_tree().process_frame
	get_tree().quit()
