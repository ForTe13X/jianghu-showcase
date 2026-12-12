extends GutTest

const PREVIEW_SCENE := preload("res://labs/skeleton_lab/screens/encounter/preview/bamboo_movement_preview.tscn")
const FOOT_SHAPE := Vector2(12, 6)
const STEP := 8
const WORLD := Vector2(2048, 1152)
const EDGE := 8.0
const REACH := 58.0

func test_spawn_connects_to_all_nine_actions_with_native_foot_collision() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	add_child_autofree(viewport)
	var preview := PREVIEW_SCENE.instantiate() as Node2D
	viewport.add_child(preview)
	await get_tree().process_frame
	await get_tree().physics_frame
	var map := preview.get_node("BambooPass") as Node2D
	var player := map.get_node("Props/PlayerActor") as CharacterBody2D
	var anchors := map.get_node("ActionAnchors")
	var start := player.global_position
	var offset := Vector2(2, 3)
	var start_cell := Vector2i(roundi((start.x - offset.x) / STEP), roundi((start.y - offset.y) / STEP))
	var queue: Array[Vector2i] = [start_cell]
	var visited: Dictionary = {start_cell: true}
	var query := PhysicsShapeQueryParameters2D.new()
	var shape := RectangleShape2D.new()
	shape.size = FOOT_SHAPE
	query.shape = shape
	query.collision_mask = 1
	query.exclude = [player.get_rid()]
	var space := preview.get_world_2d().direct_space_state
	var directions: Array[Vector2i] = [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]
	var cursor := 0
	while cursor < queue.size():
		var cell := queue[cursor]
		cursor += 1
		for direction in directions:
			var next := cell + direction
			if visited.has(next):
				continue
			var candidate := Vector2(next.x * STEP + offset.x, next.y * STEP + offset.y)
			if not Rect2(Vector2(EDGE, EDGE), WORLD - Vector2.ONE * EDGE * 2.0).has_point(candidate):
				continue
			query.transform = Transform2D(0.0, candidate + Vector2(0, -3))
			if not space.intersect_shape(query, 1).is_empty():
				continue
			visited[next] = true
			queue.append(next)
	var reachable: Array[String] = []
	for marker in anchors.get_children():
		var found := false
		for cell in queue:
			var point := Vector2(cell.x * STEP + offset.x, cell.y * STEP + offset.y)
			if point.distance_to((marker as Node2D).global_position + Vector2(0, 15)) <= REACH:
				found = true
				break
		if found:
			reachable.append(String(marker.get_meta("action_id")))
	assert_eq(reachable.size(), anchors.get_child_count(),
		"all existing static Bamboo action anchors remain reachable under the 12x6 foot collider")
