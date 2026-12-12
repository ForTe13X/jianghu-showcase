extends Node2D
## Opt-in contours for the two district painting bases beside road shoulders.
## Both shapes retain their broad solid architecture/vegetation cores.

const BASE_01_POSITION := Vector2(772, 702)
const BASE_02_POSITION := Vector2(1221, 462)
const BASE_01_SIZE := Vector2(184, 132)
const BASE_02_SIZE := Vector2(218, 132)


func _ready() -> void:
	var map := get_parent() as Node2D
	if map == null:
		push_error("V88 district edge requires BambooPass parent")
		return
	# Base_01 was a tall legacy rectangle over open grass. Keep the solid
	# footprint under the visible shrub mass and free its southern grass margin.
	if not _replace_shape(map, "Base_01", BASE_01_POSITION, BASE_01_SIZE,
		PackedVector2Array([
			Vector2(-78, -66), Vector2(65, -66),
			Vector2(82, -50), Vector2(82, -28),
			Vector2(65, -12), Vector2(-78, -12),
			Vector2(-88, -28), Vector2(-88, -50)
		])):
		return
	# Base_02's southwest stone-pavilion apron steps back from the
	# district-hub road, while the main roof and east foundation stay solid.
	if not _replace_shape(map, "Base_02", BASE_02_POSITION, BASE_02_SIZE,
		PackedVector2Array([
			Vector2(-109, -66), Vector2(109, -66),
			Vector2(109, 66), Vector2(-65, 66), Vector2(-109, 56)
		])):
		return
	print("V88 district edges: Base_01 follows visible shrubs; Base_02 southwest pavilion corner tapered; bodies and painted landmarks retained")


func _replace_shape(map: Node2D, body_name: String, expected_position: Vector2,
		expected_size: Vector2, points: PackedVector2Array) -> bool:
	var body := map.get_node_or_null("DistrictBlockers/" + body_name) as StaticBody2D
	if body == null or body.position != expected_position or body.get_child_count() != 1:
		push_error("V88 district blocker layout differs: " + body_name)
		return false
	var collision := body.get_child(0) as CollisionShape2D
	if collision == null or not (collision.shape is RectangleShape2D):
		push_error("V88 expected one rectangular district shape: " + body_name)
		return false
	if (collision.shape as RectangleShape2D).size != expected_size:
		push_error("V88 district rectangle size differs: " + body_name)
		return false
	var contour := ConvexPolygonShape2D.new()
	contour.points = points
	collision.shape = contour
	return true
