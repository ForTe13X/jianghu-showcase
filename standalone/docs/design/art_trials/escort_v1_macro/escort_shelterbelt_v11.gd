@tool
extends Node2D
## Reusable tree belt kept outside the three documented approach routes.

const TREE: Texture2D = preload("res://docs/design/art_trials/escort_v1_macro/escort_roadside_tree_128x160.png")
const WORLD_PROP: PackedScene = preload("res://labs/skeleton_lab/screens/encounter/components/world_prop.tscn")
var _roots := PackedVector2Array([
	Vector2(92, 160), Vector2(215, 145), Vector2(342, 178), Vector2(476, 130), Vector2(590, 190),
	Vector2(130, 295), Vector2(290, 320), Vector2(427, 310), Vector2(560, 365),
	Vector2(84, 460), Vector2(222, 490), Vector2(365, 470), Vector2(525, 520),
	Vector2(105, 755), Vector2(235, 718), Vector2(148, 895), Vector2(285, 880),
	Vector2(95, 1030), Vector2(260, 1040),
])


func _ready() -> void:
	if get_child_count() > 0:
		return
	for index in _roots.size():
		var tree := WORLD_PROP.instantiate() as SkeletonWorldProp
		tree.name = "RoadsideTree_%02d" % index
		tree.position = _roots[index]
		tree.texture = TREE
		tree.sprite_offset = Vector2(-64, -151)
		tree.footprints = [Rect2(-12, -10, 24, 18)]
		tree.scale = Vector2.ONE * (0.87 + 0.07 * (index % 4))
		tree.modulate = Color(0.90 + 0.02 * (index % 3), 0.92, 0.85)
		add_child(tree)
		if Engine.is_editor_hint():
			tree.owner = self
