extends Node
## Isolated Block 1 camera presentation. No gameplay, collision, state or RNG authority.
const PREVIEW := preload("res://labs/skeleton_lab/screens/bamboo_block1_art_preview.tscn")
const ROUTE: Array[Vector2] = [
	Vector2(89.58017, 340), Vector2(89.34076, 100),
	Vector2(90.88569, 288), Vector2(290, 288), Vector2(500, 288), Vector2(530, 288),
]
const SPEED := 85.0
var _preview: Node2D
var _route_index := 0
var _foot := ROUTE[0]
var _settle := 0.0
var _done := false

func _ready() -> void:
	_preview = PREVIEW.instantiate() as Node2D
	_preview.process_mode = Node.PROCESS_MODE_DISABLED
	_preview.set("_foot", _foot)
	add_child(_preview)
	await get_tree().process_frame
	print("V52 isolated Block 1 base preview: 640x360; actor follows V34 audited foot path; district overlaps at (290,64); art only, no collision/state/RNG claim")

func _process(delta: float) -> void:
	if _done:
		_settle += delta
		if _settle >= 1.2:
			print("V52 art preview complete at foot ", _foot)
			get_tree().quit()
		return
	var previous := _foot
	var target := ROUTE[_route_index + 1]
	var delta_position := target - _foot
	var step := SPEED * delta
	if delta_position.length() <= step:
		_foot = target
		_route_index += 1
		if _route_index >= ROUTE.size() - 1:
			_done = true
	else:
		_foot += delta_position.normalized() * step
	_preview.set("_foot", _foot)
	_preview.call("_advance_player_animation", _foot - previous, delta)
	_preview.call("_update_player")
