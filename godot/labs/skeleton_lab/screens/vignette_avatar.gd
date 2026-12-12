class_name SkeletonVignetteAvatar
extends Control
## Decorative player marker. Animation phase is transient presentation state only.

const DIRECTION_ART := {
	"south": preload("res://labs/skeleton_lab/assets/world_map/traveler/south.png"),
	"east": preload("res://labs/skeleton_lab/assets/world_map/traveler/east.png"),
	"north": preload("res://labs/skeleton_lab/assets/world_map/traveler/north.png"),
	"west": preload("res://labs/skeleton_lab/assets/world_map/traveler/west.png"),
	"south-east": preload("res://labs/skeleton_lab/assets/world_map/traveler/south-east.png"),
	"north-east": preload("res://labs/skeleton_lab/assets/world_map/traveler/north-east.png"),
	"north-west": preload("res://labs/skeleton_lab/assets/world_map/traveler/north-west.png"),
	"south-west": preload("res://labs/skeleton_lab/assets/world_map/traveler/south-west.png"),
}
const SOURCE_CROP := Rect2(12, 0, 40, 64)

var condition_key: String = "ready"
var accent: Color = Color("c89a52")
var direction_key: String = "south"
var _phase: float = 0.0


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	set_process(true)


func configure(condition: String, color: Color) -> void:
	condition_key = condition
	accent = color
	queue_redraw()


func set_direction(direction: String) -> void:
	if DIRECTION_ART.has(direction):
		direction_key = direction
		queue_redraw()


static func direction_for_delta(delta: Vector2) -> String:
	if absf(delta.x) > absf(delta.y):
		return "east" if delta.x >= 0.0 else "west"
	return "south" if delta.y >= 0.0 else "north"


func _process(delta: float) -> void:
	_phase = fmod(_phase + delta, 2.0)
	queue_redraw()


func _draw() -> void:
	var bob: float = sin(_phase * PI) * 1.5 if condition_key == "ready" else 0.0
	var tint := Color.WHITE
	if condition_key == "terminal":
		tint = Color(0.58, 0.54, 0.50, 0.88)
	var texture := DIRECTION_ART[direction_key] as Texture2D
	draw_texture_rect_region(texture, Rect2(0, -bob, 30, 48), SOURCE_CROP, tint)
	draw_line(Vector2(5, 47), Vector2(25, 47), Color(accent, 0.70), 1.0)
	if condition_key == "wounded" or condition_key == "down":
		draw_line(Vector2(3, 46), Vector2(27, 46), Color("bb5f52"), 2.0)
