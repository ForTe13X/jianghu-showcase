@tool
extends Node2D
## Fixed-seed small PixelLab ground cover; one batch keeps the macro trial cheap.

const TUFT: Texture2D = preload("res://docs/design/art_trials/burial_v1_macro/burial_short_grass_tuft_64.png")
const ROUTES = preload("res://docs/design/art_trials/burial_v1_macro/burial_route_network_v1.gd")
const COUNT := 1250


func _ready() -> void:
	if get_child_count() > 0:
		return
	var routes: Array[Curve2D] = [ROUTES.south_route(), ROUTES.west_route(),
		ROUTES.drainage_route(), ROUTES.east_route()]
	var rng := RandomNumberGenerator.new()
	rng.seed = 461001
	var placements: Array[Transform2D] = []
	for _attempt in COUNT * 18:
		if placements.size() >= COUNT:
			break
		var at := Vector2(rng.randf_range(24.0, 2024.0), rng.randf_range(24.0, 1128.0))
		if not _clear(at, routes):
			continue
		var size := rng.randf_range(0.58, 1.03)
		var horizontal := -size if rng.randf() > 0.5 else size
		placements.append(Transform2D(Vector2(horizontal, 0.0), Vector2(0.0, size), at))
	var quad := QuadMesh.new()
	quad.size = TUFT.get_size()
	var instances := MultiMesh.new()
	instances.transform_format = MultiMesh.TRANSFORM_2D
	instances.mesh = quad
	instances.instance_count = placements.size()
	for index in placements.size():
		instances.set_instance_transform_2d(index, placements[index])
	var batch := MultiMeshInstance2D.new()
	batch.name = "BurialGrassBatch"
	batch.texture = TUFT
	batch.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	batch.multimesh = instances
	batch.z_index = -9
	add_child(batch)
	if Engine.is_editor_hint():
		batch.owner = self
	set_meta("grass_instances", placements.size())


func _clear(point: Vector2, routes: Array[Curve2D]) -> bool:
	for route in routes:
		if point.distance_to(route.get_closest_point(point)) < 79.0:
			return false
	if Rect2(650, 360, 748, 438).has_point(point):
		return false
	return true
