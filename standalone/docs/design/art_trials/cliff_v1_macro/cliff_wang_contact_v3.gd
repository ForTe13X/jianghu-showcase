@tool
extends Node2D
## Bounded native-scale PixelLab 25-tile cliff contact test, not admitted map art.

const SHEET: Texture2D = preload("res://docs/design/art_trials/cliff_v1_macro/cliff_wang_trial_v1.png")
const META_PATH := "res://docs/design/art_trials/cliff_v1_macro/cliff_wang_trial_v1.json"
const TILE_SIZE := 64
const ORIGIN := Vector2(1368, 384)
const COLS := 6
const ROW_TILE_NAMES := [
	"t1_5_r5_c2", # flat flagstone shelf
	"t1_5_r5_c2",
	"t1_17_r6_c5", # upper-to-wall transition
	"t1_20_r7_c5", # wall-to-ravine transition, one cell below the lip
	"t1_0_r1_c0",
	"t1_0_r1_c0",
]


func _ready() -> void:
	if get_child_count() > 0:
		return
	var file := FileAccess.open(META_PATH, FileAccess.READ)
	if file == null:
		push_error("Cliff Wang contact metadata missing")
		return
	var metadata: Variant = JSON.parse_string(file.get_as_text())
	if not metadata is Dictionary:
		push_error("Cliff Wang contact metadata invalid")
		return
	var by_name := {}
	for entry in metadata["tileset_data"]["tiles"]:
		by_name[String(entry["name"])] = entry
	for row in ROW_TILE_NAMES.size():
		var name: String = ROW_TILE_NAMES[row]
		if not by_name.has(name):
			push_error("Cliff Wang contact tile missing: " + name)
			return
		var box: Dictionary = by_name[name]["bounding_box"]
		for col in COLS:
			var tile := Sprite2D.new()
			tile.name = "Wang%02d_%02d" % [row, col]
			var region := AtlasTexture.new()
			region.atlas = SHEET
			region.region = Rect2(int(box["x"]), int(box["y"]),
				int(box["width"]), int(box["height"]))
			tile.texture = region
			tile.centered = false
			tile.position = ORIGIN + Vector2(col * TILE_SIZE, row * TILE_SIZE)
			tile.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
			tile.z_index = -10
			add_child(tile)
			if Engine.is_editor_hint():
				tile.owner = self
