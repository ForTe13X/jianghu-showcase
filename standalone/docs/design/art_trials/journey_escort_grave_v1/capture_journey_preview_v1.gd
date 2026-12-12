extends Node
## Static Journey UI fixtures; they never ask Main to commit travel.

const JOURNEY: PackedScene = preload("res://labs/skeleton_lab/screens/journey_screen.tscn")
const PAINT: PackedScene = preload("res://docs/design/art_trials/journey_escort_grave_v1/journey_paint_overlay_v1.tscn")
const ESCORT_TILE := "tile.qinghe.abandoned_escort"
const GRAVE_TILE := "tile.qinghe.mass_grave"

@export var reverse := false
@export var use_candidate := true
@export var redacted := false
@export var caravan_cell := Vector2i(19, 6)


func _ready() -> void:
	var values := {
		"activity": {},
		"binding": "isolated-static-escort-grave-art-preview",
		"days": 2,
		"reroute": {},
		"return_screen": SkeletonScreen.WORLD,
		"satiety_after": 60,
		"satiety_before": 100,
		"source_id": GRAVE_TILE if reverse else ESCORT_TILE,
		"source_name": "乱葬岗" if reverse else "废弃镖局",
		"source_terrain": "hill" if reverse else "ruin",
		"target_id": ESCORT_TILE if reverse else GRAVE_TILE,
		"target_name": "未探明地" if redacted else ("废弃镖局" if reverse else "乱葬岗"),
		"target_redacted": redacted,
		"target_terrain": "fog" if redacted else ("ruin" if reverse else "hill"),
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
	print("Escort/Grave static preview: candidate=", use_candidate,
		" reverse=", reverse, " redacted=", redacted, " cell=", caravan_cell)
	for _frame in 8:
		await get_tree().process_frame
	get_tree().quit()
