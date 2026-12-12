class_name SkeletonInteractionController
extends Node
## One selection path for proximity, E, and pointer requests. The Area is only a hint.

signal target_changed(anchor: SkeletonInteractionAnchor)
signal interaction_requested(anchor: SkeletonInteractionAnchor)

@export var exact_radius := 58.0
var _player_origin: Node2D
var _anchors: Array[SkeletonInteractionAnchor] = []
var _actors: Array[SkeletonPatrolActor] = []
var _bound_offsets: Dictionary = {}
var _focused: SkeletonInteractionAnchor

func configure(player_origin: Node2D, anchors: Array[SkeletonInteractionAnchor],
		actors: Array[SkeletonPatrolActor] = []) -> void:
	_player_origin = player_origin
	_anchors = anchors.duplicate()
	_actors = actors.duplicate()
	_bound_offsets.clear()
	for anchor in _anchors:
		if anchor.actor_name.is_empty():
			continue
		for actor in _actors:
			if actor.actor_name == anchor.actor_name:
				_bound_offsets[anchor] = [actor, anchor.global_position - actor.global_position]
				break
	_refresh_target()

func nearest_target() -> SkeletonInteractionAnchor:
	if not is_instance_valid(_player_origin):
		return null
	var best: SkeletonInteractionAnchor
	var best_distance := INF
	for anchor in _anchors:
		if not is_instance_valid(anchor) or not anchor.interaction_enabled:
			continue
		var distance := _player_origin.global_position.distance_to(anchor.global_position)
		if distance < best_distance:
			best = anchor
			best_distance = distance
	return best if best_distance <= exact_radius else null

func request_interaction() -> bool:
	var target := nearest_target()
	if target == null:
		return false
	interaction_requested.emit(target)
	return true

func request_pointer_target(anchor: SkeletonInteractionAnchor) -> bool:
	if not is_instance_valid(anchor) or not anchor.interaction_enabled or not _anchors.has(anchor):
		return false
	if nearest_target() != anchor:
		return false
	interaction_requested.emit(anchor)
	return true

func request_pointer_position(world_position: Vector2, pick_radius := 18.0) -> bool:
	var candidate: SkeletonInteractionAnchor
	var best_distance := pick_radius
	for anchor in _anchors:
		if not is_instance_valid(anchor) or not anchor.interaction_enabled:
			continue
		var distance := anchor.global_position.distance_to(world_position)
		if distance <= best_distance:
			candidate = anchor
			best_distance = distance
	return request_pointer_target(candidate) if candidate != null else false

func _process(_delta: float) -> void:
	for anchor in _bound_offsets:
		if not is_instance_valid(anchor):
			continue
		var binding: Array = _bound_offsets[anchor]
		var actor := binding[0] as SkeletonPatrolActor
		if is_instance_valid(actor):
			anchor.global_position = actor.global_position + (binding[1] as Vector2)
	_refresh_target()

func _refresh_target() -> void:
	var nearest := nearest_target()
	if nearest == _focused:
		return
	if is_instance_valid(_focused):
		_focused.set_focused(false)
	_focused = nearest
	if is_instance_valid(_focused):
		_focused.set_focused(true)
	target_changed.emit(_focused)
