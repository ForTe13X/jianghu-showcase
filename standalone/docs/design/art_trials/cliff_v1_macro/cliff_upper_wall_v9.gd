@tool
extends Node2D
## Candidate-only layered cliff face under the independently walkable upper ledge.
## The PixelLab ledge material stays on top; this is geological silhouette,
## not a new collision or gameplay authority.


func _ready() -> void:
	if get_child_count() > 0:
		return
	# The inherited opaque void is at -11 and hides every geological layer.
	# In this candidate only, put it behind the authored lower/upper silhouettes.
	var ground := get_parent().get_node_or_null("Ground") as CanvasItem
	if ground != null:
		ground.z_index = -20
	_add_polygon("FarShadow", PackedVector2Array([
		Vector2(1305, 548), Vector2(1390, 579), Vector2(1515, 505),
		Vector2(1638, 370), Vector2(1670, 270), Vector2(1730, 425),
		Vector2(1690, 572), Vector2(1552, 709), Vector2(1412, 745),
		Vector2(1300, 680)]), Color("#11232e"), -14)
	_add_polygon("DeepRockFace", PackedVector2Array([
		Vector2(1300, 552), Vector2(1390, 584), Vector2(1510, 511),
		Vector2(1630, 382), Vector2(1660, 275), Vector2(1701, 409),
		Vector2(1656, 539), Vector2(1530, 666), Vector2(1408, 698),
		Vector2(1300, 638)]), Color("#263b49"), -13)
	_add_polygon("NearRockPlanes", PackedVector2Array([
		Vector2(1370, 566), Vector2(1460, 544), Vector2(1548, 466),
		Vector2(1630, 382), Vector2(1660, 275), Vector2(1678, 398),
		Vector2(1590, 540), Vector2(1478, 624), Vector2(1390, 635)]),
		Color("#354b58"), -12)
	_add_polygon("LowerFacet", PackedVector2Array([
		Vector2(1390, 635), Vector2(1478, 624), Vector2(1590, 540),
		Vector2(1678, 398), Vector2(1656, 539), Vector2(1530, 666),
		Vector2(1408, 698)]), Color("#1a303d"), -12)
	_add_line("StratumA", PackedVector2Array([
		Vector2(1395, 615), Vector2(1488, 597), Vector2(1575, 526),
		Vector2(1663, 411)]), Color("#526473"), 3.0)
	_add_line("StratumB", PackedVector2Array([
		Vector2(1413, 670), Vector2(1508, 635), Vector2(1605, 555),
		Vector2(1682, 467)]), Color("#172d39"), 5.0)
	_add_line("FissureA", PackedVector2Array([
		Vector2(1477, 562), Vector2(1464, 603), Vector2(1472, 637),
		Vector2(1458, 665)]), Color("#142734"), 4.0)
	_add_line("FissureB", PackedVector2Array([
		Vector2(1602, 433), Vector2(1591, 475), Vector2(1582, 530),
		Vector2(1550, 601)]), Color("#162b37"), 4.0)


func _add_polygon(label: String, points: PackedVector2Array,
		shade: Color, layer: int) -> void:
	var polygon := Polygon2D.new()
	polygon.name = label
	polygon.polygon = points
	polygon.color = shade
	polygon.z_index = layer
	add_child(polygon)
	if Engine.is_editor_hint():
		polygon.owner = self


func _add_line(label: String, points: PackedVector2Array,
		shade: Color, thickness: float) -> void:
	var line := Line2D.new()
	line.name = label
	line.points = points
	line.default_color = shade
	line.width = thickness
	line.antialiased = false
	line.z_index = -12
	add_child(line)
	if Engine.is_editor_hint():
		line.owner = self
