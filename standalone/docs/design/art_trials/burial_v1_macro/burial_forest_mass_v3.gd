@tool
extends Node2D
## Candidate-only PixelLab forest mass. Placement uses a private fixed seed and
## never touches the canonical run or world RNG.

const PROP: PackedScene = preload("res://labs/skeleton_lab/screens/encounter/components/world_prop.tscn")
const TREE: Texture2D = preload("res://docs/design/art_trials/burial_v1_macro/burial_conifer_cluster_160.png")
const UNDERGROWTH: Texture2D = preload("res://docs/design/art_trials/burial_v1_macro/burial_reed_undergrowth_160x96.png")
const ROUTES = preload("res://docs/design/art_trials/burial_v1_macro/burial_route_network_v1.gd")

const TREE_ZONES := [
	{"rect": Rect2(0, 0, 650, 740), "count": 30},
	{"rect": Rect2(1380, 0, 668, 740), "count": 34},
	{"rect": Rect2(0, 995, 800, 157), "count": 9},
	{"rect": Rect2(1270, 1020, 778, 132), "count": 8},
]
const REED_ZONES := [
	{"rect": Rect2(0, 0, 670, 780), "count": 95},
	{"rect": Rect2(1360, 0, 688, 790), "count": 105},
	{"rect": Rect2(0, 910, 840, 242), "count": 35},
	{"rect": Rect2(1200, 950, 848, 202), "count": 35},
]
const ACTIONS := [Vector2(1138, 536), Vector2(1024, 616), Vector2(918, 670),
	Vector2(916, 570), Vector2(280, 220), Vector2(420, 900), Vector2(1510, 870)]
const EXISTING_PROPS := [Vector2(1660, 756), Vector2(1740, 980),
	Vector2(1450, 934), Vector2(316, 842), Vector2(1810, 1010)]


func _ready() -> void:
	if get_child_count() > 0:
		return
	y_sort_enabled = true
	var rng := RandomNumberGenerator.new()
	rng.seed = 291001
	var routes: Array[Curve2D] = [ROUTES.south_route(), ROUTES.west_route(),
		ROUTES.drainage_route(), ROUTES.east_route()]
	var tree_count := 0
	for zone: Dictionary in TREE_ZONES:
		tree_count += _fill_zone(zone["rect"], int(zone["count"]), true, rng, routes)
	var reed_count := 0
	for zone: Dictionary in REED_ZONES:
		reed_count += _fill_zone(zone["rect"], int(zone["count"]), false, rng, routes)
	set_meta("tree_instances", tree_count)
	set_meta("undergrowth_instances", reed_count)


func _fill_zone(rect: Rect2, count: int, is_tree: bool,
		rng: RandomNumberGenerator, routes: Array[Curve2D]) -> int:
	var placed := 0
	for attempt in count * 24:
		if placed >= count:
			break
		var point := Vector2(rng.randf_range(rect.position.x, rect.end.x),
			rng.randf_range(rect.position.y, rect.end.y))
		if not _clear(point, is_tree, routes):
			continue
		var prop := PROP.instantiate() as SkeletonWorldProp
		prop.name = ("Conifer%03d" if is_tree else "Undergrowth%03d") % placed
		prop.position = point
		prop.texture = TREE if is_tree else UNDERGROWTH
		prop.sprite_offset = Vector2(-80, -143) if is_tree else Vector2(-80, -88)
		if is_tree:
			prop.footprints = [Rect2(-23, -15, 46, 18)]
		var variation := rng.randf_range(0.88, 1.14)
		prop.scale = Vector2(variation * (-1.0 if rng.randf() < 0.48 else 1.0), variation)
		add_child(prop)
		if Engine.is_editor_hint():
			prop.owner = self
		placed += 1
	return placed


func _clear(point: Vector2, is_tree: bool, routes: Array[Curve2D]) -> bool:
	var route_margin := 102.0 if is_tree else 51.0
	for route in routes:
		if point.distance_to(route.get_closest_point(point)) < route_margin:
			return false
	for action in ACTIONS:
		if point.distance_to(action) < (105.0 if is_tree else 65.0):
			return false
	for prop in EXISTING_PROPS:
		if point.distance_to(prop) < (122.0 if is_tree else 76.0):
			return false
	var grave: Rect2 = Rect2(680, 384, 688, 384)
	if grave.grow(12.0 if is_tree else -5.0).has_point(point):
		return false
	return point.x >= 35.0 and point.x <= 2013.0 and point.y >= 130.0 and point.y <= 1148.0
