@tool
extends "res://docs/design/art_trials/escort_v1_macro/escort_shelterbelt_v11.gd"
## Second canopy layer makes the northwest and southwest clusters contiguous.

var _extra_roots := PackedVector2Array([
	Vector2(152, 115), Vector2(270, 106), Vector2(398, 110), Vector2(525, 110),
	Vector2(161, 235), Vector2(270, 226), Vector2(391, 233), Vector2(505, 250),
	Vector2(130, 390), Vector2(270, 406), Vector2(475, 430), Vector2(600, 475),
	Vector2(150, 573), Vector2(290, 548), Vector2(425, 561),
	Vector2(61, 694), Vector2(192, 793), Vector2(286, 765), Vector2(72, 855),
	Vector2(202, 985), Vector2(325, 1000), Vector2(92, 1110),
])


func _ready() -> void:
	_roots.append_array(_extra_roots)
	super._ready()
	for index in get_child_count():
		var tree := get_child(index) as Node2D
		var sprite := tree.get_node_or_null("Sprite") as Sprite2D
		if sprite != null:
			sprite.flip_h = (index % 3 == 1)
