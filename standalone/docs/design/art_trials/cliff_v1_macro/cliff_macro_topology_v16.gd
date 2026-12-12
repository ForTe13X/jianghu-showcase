@tool
extends "res://docs/design/art_trials/cliff_v1_macro/cliff_macro_topology_v2.gd"
## Curved lower shelf contour with the same route and collision authority.


func _ready() -> void:
	if get_child_count() > 0:
		return
	_lower_walkable = curved_lower_shelf_polygon()
	var shadow := PackedVector2Array()
	for point in lower_ridge():
		shadow.append(point + Vector2(-3, -13))
	shadow.append_array(PackedVector2Array([
		Vector2(1550, 1152), Vector2(930, 1152), Vector2(910, 1030),
		Vector2(690, 977), Vector2(400, 953), Vector2(300, 900)]))
	_add_shelf("LowerShelfShadow", shadow, Color("#1a2c39"), -12)
	_add_shelf("LowerShelfFace", _lower_walkable, Color("#435560"), -11)
	_add_shelf("UpperLedgeShadow", PackedVector2Array([
		Vector2(1280, 559), Vector2(1350, 536), Vector2(1400, 491),
		Vector2(1455, 340), Vector2(1490, 190), Vector2(1590, 152),
		Vector2(1700, 265), Vector2(1680, 400), Vector2(1530, 535),
		Vector2(1390, 610)]), Color("#142d3b"), -12)
	_upper_walkable = upper_ledge_polygon()
	_add_shelf("UpperLedgeFace", _upper_walkable, Color("#3a6378"), -11)
	for definition in [
		{"name": "SouthLowerRoute", "curve": south_route(), "width": 37.0, "color": Color("#8499a0")},
		{"name": "WestOuterSteps", "curve": west_route(), "width": 35.0, "color": Color("#899ba0")},
		{"name": "EastCreviceRoute", "curve": crevice_route(), "width": 33.0, "color": Color("#869ba2")},
		{"name": "EastUpperLedge", "curve": upper_route(), "width": 36.0, "color": Color("#78b7c5")},
	]:
		var ribbon := _make_ribbon(definition["curve"] as Curve2D,
			float(definition["width"]), definition["color"] as Color)
		ribbon.name = String(definition["name"])
		ribbon.z_index = -10
		add_child(ribbon)
		if Engine.is_editor_hint():
			ribbon.owner = self
	_add_void_collision()


static func lower_ridge() -> PackedVector2Array:
	var curve := Curve2D.new()
	curve.bake_interval = 8.0
	curve.add_point(Vector2(342, 796), Vector2.ZERO, Vector2(75, -14))
	curve.add_point(Vector2(548, 780), Vector2(-72, 5), Vector2(52, 3))
	curve.add_point(Vector2(680, 807), Vector2(-60, -14), Vector2(48, 9))
	curve.add_point(Vector2(810, 800), Vector2(-52, 12), Vector2(61, -12))
	curve.add_point(Vector2(1005, 794), Vector2(-69, 7), Vector2(67, -11))
	curve.add_point(Vector2(1190, 749), Vector2(-67, 14), Vector2(57, 5))
	curve.add_point(Vector2(1380, 801), Vector2(-70, -3), Vector2(45, 42))
	curve.add_point(Vector2(1500, 930), Vector2(-25, -42), Vector2.ZERO)
	return curve.get_baked_points()


static func curved_lower_shelf_polygon() -> PackedVector2Array:
	var result := lower_ridge()
	result.append_array(PackedVector2Array([
		Vector2(1500, 1152), Vector2(973, 1152), Vector2(955, 1020),
		Vector2(704, 954), Vector2(430, 933), Vector2(322, 888)]))
	return result
