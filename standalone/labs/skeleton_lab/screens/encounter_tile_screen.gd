class_name SkeletonEncounterTileScreen
extends SkeletonScreen
## Stable host contract. The replaceable scene owns the current legacy renderer;
## Main continues to receive only this screen's existing intent signals.

const LEGACY_SCENE := preload("res://labs/skeleton_lab/screens/encounter/legacy/legacy_encounter_view.tscn")
const NATIVE_SCENE := preload("res://labs/skeleton_lab/screens/encounter/preview/bamboo_movement_preview.tscn")
## Public timing bound retained for tools and callers after the renderer split.
const MAX_PATROL_ADVANCE_SECONDS := 60.0
## Kept as a public compatibility handle for authored audit/shot-runner scripts.
const BIOME_PROP_PATHS := SkeletonLegacyEncounterView.BIOME_PROP_PATHS

var _legacy_view: SkeletonLegacyEncounterView
var _native_view: SkeletonBambooMovementPreview
var _context: Dictionary = {}
var _native_active := false


func _view() -> SkeletonLegacyEncounterView:
	if not is_instance_valid(_legacy_view):
		_legacy_view = LEGACY_SCENE.instantiate() as SkeletonLegacyEncounterView
		_legacy_view.name = "LegacyEncounterView"
		add_child(_legacy_view)
	return _legacy_view


func enter(context: Dictionary) -> void:
	_context = context.duplicate(true)
	_native_active = bool(context.get("native_encounter_view", false))
	if not _native_active:
		_view().enter(context)


func _ready() -> void:
	if _native_active:
		_native_view = NATIVE_SCENE.instantiate() as SkeletonBambooMovementPreview
		_native_view.enter(_context)
		_native_view.encounter_action_requested.connect(_relay_action_requested)
		_native_view.encounter_exit_requested.connect(_relay_exit_requested)
		add_child(_native_view)
	else:
		_view().encounter_action_requested.connect(_relay_action_requested)
		_view().encounter_exit_requested.connect(_relay_exit_requested)


func _relay_action_requested(action_id: String) -> void:
	encounter_action_requested.emit(action_id)


func _relay_exit_requested() -> void:
	encounter_exit_requested.emit()


func legacy_view() -> SkeletonLegacyEncounterView:
	return _view()


func encounter_template() -> Dictionary:
	return _native_view.encounter_template() if _native_active else _view().encounter_template()


func player_position() -> Vector2:
	return _native_view.player_position() if _native_active else _view().player_position()


func camera_offset() -> Vector2:
	return _native_view.camera_offset() if _native_active else _view().camera_offset()


func interaction_available(action_id: String) -> bool:
	return _native_view.interaction_available(action_id) if _native_active else _view().interaction_available(action_id)


func actor_position(actor_name: String) -> Vector2:
	return _native_view.actor_position(actor_name) if _native_active else _view().actor_position(actor_name)


func hostile_warning() -> String:
	return _native_view.hostile_warning() if _native_active else _view().hostile_warning()


func biome_profile() -> String:
	return _native_view.biome_profile() if _native_active else _view().biome_profile()


func layered_region_report() -> Dictionary:
	return _native_view.layered_region_report() if _native_active else _view().layered_region_report()


func advance_actors(seconds: float) -> bool:
	return _native_view.advance_actors(seconds) if _native_active else _view().advance_actors(seconds)


func try_move(displacement: Vector2) -> bool:
	return _native_view.try_move(displacement) if _native_active else _view().try_move(displacement)
