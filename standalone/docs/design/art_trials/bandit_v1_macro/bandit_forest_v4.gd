@tool
extends Node2D
## Candidate-only Blackwind shelterbelts of PixelLab-rooted, reusable WorldProps.

const TREE: Texture2D = preload("res://docs/design/art_trials/bandit_v1_macro/bandit_dusk_pine_128x160_v4.png")
const PROP: PackedScene = preload("res://labs/skeleton_lab/screens/encounter/components/world_prop.tscn")
const ROUTES = preload("res://docs/design/art_trials/bandit_v1_macro/bandit_route_network_v1.gd")


func _ready() -> void:
	if get_child_count() > 0:
		return
	y_sort_enabled = true
	var south: Curve2D = ROUTES.south_route()
	var west: Curve2D = ROUTES.west_route()
	var east: Curve2D = ROUTES.east_route()
	var index := 0
	for block: Rect2 in [
		Rect2(75, 105, 500, 600),
		Rect2(150, 765, 325, 280),
		Rect2(565, 80, 920, 285),
		Rect2(1500, 365, 440, 600),
		Rect2(1560, 955, 360, 155),
	]:
		var columns := maxi(1, int(block.size.x / 87.0))
		var rows := maxi(1, int(block.size.y / 92.0))
		for row in rows:
			for col in columns:
				var seed := float(index * 19 + row * 47 + col * 83)
				var position_in_block := Vector2((float(col) + 0.5) * block.size.x / columns,
					(float(row) + 0.5) * block.size.y / rows)
				var point := block.position + position_in_block + Vector2(24.0 * sin(seed * 0.39),
					20.0 * cos(seed * 0.27))
				index += 1
				if not _safe_root(point, south, west, east):
					continue
				var tree := PROP.instantiate() as SkeletonWorldProp
				tree.name = "BlackwindPine_%03d" % index
				tree.position = point
				tree.texture = TREE
				tree.sprite_offset = Vector2(-64, -154)
				tree.footprints = [Rect2(-10, -9, 20, 16)]
				tree.modulate = Color(0.91 + 0.07 * sin(seed * 0.17),
					0.90 + 0.06 * cos(seed * 0.11), 0.94 + 0.05 * sin(seed * 0.23), 1.0)
				add_child(tree)
				if Engine.is_editor_hint():
					tree.owner = self


func _safe_root(point: Vector2, south: Curve2D, west: Curve2D, east: Curve2D) -> bool:
	if point.x < 48 or point.x > 2000 or point.y < 48 or point.y > 1110:
		return false
	if Rect2(624, 328, 800, 488).has_point(point):
		return false
	if point.distance_to(Vector2(370, 874)) < 135.0:
		return false
	if point.distance_to(Vector2(1540, 258)) < 130.0:
		return false
	if point.distance_to(Vector2(1290, 874)) < 135.0:
		return false
	for curve: Curve2D in [south, west, east]:
		if point.distance_to(curve.get_closest_point(point)) < 93.0:
			return false
	return true
