@tool
extends Node2D
## V7 macro contract: isolate the new ravine pixels and carry the west crossing.
## The stone/wood bridge silhouette is a layout placeholder pending PixelLab art.

const WEST_TONE := Color(0.20, 0.27, 0.31, 0.50)


func _ready() -> void:
	if get_child_count() > 0:
		return
	var topology := get_parent().get_node_or_null("CliffMacroTopologyV2")
	if topology == null:
		push_error("Cliff bridge requires V2 topology")
		return
	for old_name in ["WestOuterSteps", "SouthLowerRoute"]:
		var old_route := topology.get_node_or_null(old_name) as CanvasItem
		if old_route != null:
			old_route.visible = false
	_add_ribbon(topology, "WestBridgeApproach", _west_route())
	_add_ribbon(topology, "SouthLandingRoute", _south_route())
	_add_ravine_blockers()
	_add_bridge_deck()


func _west_route() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 7.0
	curve.add_point(Vector2(1070, 820), Vector2.ZERO, Vector2(-14, 52))
	curve.add_point(Vector2(985, 925), Vector2(30, -42), Vector2(-52, -8))
	curve.add_point(Vector2(825, 914), Vector2(52, 5), Vector2(-72, -10))
	curve.add_point(Vector2(470, 870), Vector2(90, 8), Vector2.ZERO)
	return curve


func _south_route() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 7.0
	curve.add_point(Vector2(1102, 687), Vector2.ZERO, Vector2(-15, 45))
	curve.add_point(Vector2(1070, 820), Vector2(14, -52), Vector2(-22, 58))
	curve.add_point(Vector2(985, 925), Vector2(38, -30), Vector2(20, 57))
	curve.add_point(Vector2(1040, 1152), Vector2(-16, -90), Vector2.ZERO)
	return curve


func _add_ribbon(topology: Node, label: String, curve: Curve2D) -> void:
	var ribbon := topology.call("_make_ribbon", curve, 34.0, Color("#899ba0")) as MeshInstance2D
	ribbon.name = label
	ribbon.z_index = -10
	ribbon.modulate = WEST_TONE
	add_child(ribbon)
	if Engine.is_editor_hint():
		ribbon.owner = self


func _add_ravine_blockers() -> void:
	var body := StaticBody2D.new()
	body.name = "SouthRavineBlockers"
	body.collision_layer = 1
	body.collision_mask = 0
	add_child(body)
	if Engine.is_editor_hint():
		body.owner = self
	_add_blocker(body, "UpperRavine", PackedVector2Array([
		Vector2(856, 768), Vector2(1012, 768),
		Vector2(1000, 888), Vector2(856, 888)]))
	_add_blocker(body, "LowerRavine", PackedVector2Array([
		Vector2(856, 942), Vector2(970, 942),
		Vector2(970, 1030), Vector2(856, 1030)]))


func _add_blocker(body: StaticBody2D, label: String,
		points: PackedVector2Array) -> void:
	var shape := CollisionPolygon2D.new()
	shape.name = label
	shape.polygon = points
	body.add_child(shape)
	if Engine.is_editor_hint():
		shape.owner = self


func _add_bridge_deck() -> void:
	var shadow := Polygon2D.new()
	shadow.name = "BridgeShadow"
	shadow.polygon = PackedVector2Array([
		Vector2(825, 886), Vector2(988, 897),
		Vector2(983, 957), Vector2(820, 946)])
	shadow.color = Color("#14222b")
	shadow.z_index = -8
	add_child(shadow)
	if Engine.is_editor_hint():
		shadow.owner = self
	var deck := Polygon2D.new()
	deck.name = "BridgeDeckLayout"
	deck.polygon = PackedVector2Array([
		Vector2(827, 892), Vector2(986, 903),
		Vector2(981, 949), Vector2(822, 938)])
	deck.color = Color("#746451")
	deck.z_index = -7
	add_child(deck)
	if Engine.is_editor_hint():
		deck.owner = self
