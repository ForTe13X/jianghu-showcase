extends Node2D
## Exterior facade composition: contact shadow, authored PixelLab facade sprite,
## and (for north-facing thresholds) the porch sprite.

@onready var _shadow := $FootprintShadow as Node2D
@onready var _facade := $Facade as Sprite2D
@onready var _porch := $Porch as Sprite2D

var building_id := ""

func configure(_town: Node, record: Dictionary) -> void:
	var entry: Dictionary = (record["data"] as Dictionary).duplicate(true)
	var visual := QingheTownArt.building_visual_data(entry)
	building_id = String(visual["building_id"])
	var rect := visual["rect"] as Rect2
	var sort_y := float(record["sort_y"])
	position = Vector2(0.0, sort_y)
	var origin_cancel := Vector2(0.0, sort_y)
	_shadow.call("configure", rect, sort_y)
	var texture := visual["texture"] as Texture2D
	if texture == null:
		push_error("QingheTownBuilding: missing facade texture for %s" % building_id)
		_facade.visible = false
		return
	_facade.texture = texture
	_facade.position = (rect.position - origin_cancel)
	_facade.scale = rect.size / Vector2(texture.get_size())
	_facade.visible = true
	var porch_texture := visual["porch_texture"] as Texture2D
	var porch_rect := visual["porch_rect"] as Rect2
	_porch.texture = porch_texture
	_porch.region_enabled = true
	_porch.region_rect = Rect2(0, 0, 48, 48)
	_porch.position = porch_rect.position - origin_cancel
	_porch.visible = bool(visual["has_porch"])

