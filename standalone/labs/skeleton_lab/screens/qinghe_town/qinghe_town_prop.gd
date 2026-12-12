extends Node2D
## Reusable Sprite2D component for authored Town street scenery and market goods.

@onready var _art_anchor := $ArtAnchor as Node2D
@onready var _sprite := $ArtAnchor/Sprite as Sprite2D
@onready var _shadow := $ContactShadow as Node2D

var visual_id := ""
var visual_kind := ""
var scenery_kind := ""

func configure(_town: Node, record: Dictionary) -> void:
	visual_id = String(record["visual_id"])
	visual_kind = String(record["kind"])
	var data: Dictionary = record["data"] as Dictionary
	scenery_kind = String(data.get("kind", "market_goods"))
	var art := QingheTownArt.market_goods_sprite_data(Vector2(data["center"])) \
		if visual_kind == "market" else QingheTownArt.scenery_sprite_data(data)
	var texture := art["texture"] as Texture2D
	if texture == null:
		push_error("QingheTownProp: missing texture for %s" % visual_id)
		visible = false
		return
	visible = true
	var sort_y := float(record["sort_y"])
	position = Vector2(0.0, sort_y)
	var destination := art["destination"] as Rect2
	var source := art["source"] as Rect2
	var source_size := source.size if bool(art["region"]) else Vector2(texture.get_size())
	_sprite.texture = texture
	_sprite.region_enabled = bool(art["region"])
	_sprite.region_rect = source
	_sprite.centered = false
	if bool(art["mirror"]):
		_art_anchor.position = Vector2(destination.end.x, destination.position.y - sort_y)
		_art_anchor.scale = Vector2(-destination.size.x / source_size.x,
			destination.size.y / source_size.y)
	else:
		_art_anchor.position = destination.position - Vector2(0.0, sort_y)
		_art_anchor.scale = destination.size / source_size
	_art_anchor.rotation = 0.0
	_shadow.call("configure", art["shadow"], sort_y)

