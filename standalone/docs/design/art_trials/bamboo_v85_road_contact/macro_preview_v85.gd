extends "res://docs/design/art_trials/bamboo_v84_road_material/macro_preview_v84.gd"
## One bounded north-contact palette test on the otherwise unchanged V84 composition.

const NORTH_CONTACT_SHADER := preload("res://docs/design/art_trials/bamboo_v85_road_contact/north_contact_palette_v85.gdshader")


func _ready() -> void:
	super._ready()
	var contact := get_node_or_null("BambooPass/PixelLabWestRoadContactV67") as Sprite2D
	if contact == null:
		push_error("V85 west contact missing")
		return
	var correction := ShaderMaterial.new()
	correction.shader = NORTH_CONTACT_SHADER
	contact.material = correction
	print("V85 north contact color correction mounted on the existing V67 sprite")
