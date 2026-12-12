extends Node2D
## Isolated native-scale art and footpath review for Bamboo Pass block 1.
## This scene has no world-tile, resource, save, encounter or RNG authority.

const ART_SIZE := Vector2i(640, 360)
const PLAYER_FOOT_OFFSET := Vector2(24.0, 36.0)
const WALK_SPEED := 85.0
const PATH_HALF_WIDTH := 17.0
const PATH_KNOTS := [
	Vector2(0.0, 130.0), Vector2(60.0, 136.0),
	Vector2(120.0, 140.0), Vector2(180.0, 132.0),
	Vector2(240.0, 130.0), Vector2(300.0, 119.0),
	Vector2(360.0, 125.0),
]
const SOLID_FOOTPRINTS := [
	Vector3(205.0, 153.0, 23.0), # Foreground tree base.
	Vector3(174.0, 150.0, 18.0), # Dense understory at path edge.
]
const REVIEW_FOOTPRINTS := [
	Vector3(205.0, 153.0, 22.0), # PixelLab hero tree roots.
	Vector3(55.0, 177.0, 21.0), # Northwest bamboo clump.
	Vector3(454.0, 113.0, 20.0), # Upper-right bent bamboo.
	Vector3(475.0, 252.0, 7.0), # Reeds on the bank.
]
const REVIEW_FOOTPRINT_NAMES := ["tree", "west_bamboo", "east_bamboo", "reeds"]
const PLAYER_COLLISION_RADIUS := 6.0
const WATER_SAMPLES := [
	Vector2i.ZERO, Vector2i(6, 0), Vector2i(-6, 0),
	Vector2i(0, 6), Vector2i(0, -6),
]

@onready var _backdrop: Sprite2D = $Backdrop
@onready var _player: Sprite2D = $Player
@onready var _canopy: Sprite2D = $ForegroundCanopy

var _foot := Vector2(124.0, 330.0)
var _player_anchor: Node2D
var _demo := false
var _animation_demo := false
var _demo_elapsed := 0.0
var _facing_row := 3 # Existing Chen Yu sheet: down, left, right, up.
var _walk_frame := 0
var _walk_clock := 0.0
var _review_ground := false
var _review_ground_image: Image
var _collision_review := false
var _collision_demo := false
var _collision_elapsed := 0.0
var _depth_demo := false
var _depth_elapsed := 0.0
var _blocked_counts := {}


func _ready() -> void:
	get_window().content_scale_size = ART_SIZE
	get_window().size = ART_SIZE
	var args := OS.get_cmdline_user_args()
	_animation_demo = args.has("--animation-demo")
	_demo = args.has("--demo") or _animation_demo
	_review_ground = _load_review_ground(args)
	var world_contact := _review_ground and args.has("--review-world-contact")
	var review_vegetation := _review_ground and args.has("--review-vegetation")
	_collision_review = review_vegetation and (args.has("--collision-review") \
		or args.has("--collision-demo") or args.has("--depth-demo"))
	_collision_demo = _collision_review and args.has("--collision-demo")
	_depth_demo = _collision_review and args.has("--depth-demo")
	if _collision_demo or _depth_demo:
		_demo = false
		_foot = Vector2(245, 90) if _depth_demo else Vector2(125, 330)
	if _collision_review:
		_enable_review_depth()
	_canopy.visible = not args.has("--hide-canopy") and not world_contact \
		and (not _review_ground or review_vegetation)
	if world_contact:
		# V2 working camera: (710,500) center => (390,320) origin. The
		# catalog's district at (680,384) begins at (290,64) on this camera.
		_add_review_object("res://labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png",
			Vector2(290, 64), Vector2.ZERO)
		if args.has("--review-new-edge"):
			_add_review_object("res://docs/design/art_trials/bamboo_v29/bamboo_edge_culms_26.png",
				Vector2(214, 101), Vector2(294, 287))
		print("BAMBOO WORLD CONTACT review camera origin (390,320); district screen (290,64); new edge ",
			args.has("--review-new-edge"))
	if review_vegetation:
		_load_review_canopy(args)
		_add_review_object("res://docs/design/art_trials/bamboo_v29/hero_tree_trunk_candidate.png", Vector2(141, 31), Vector2(205, 153))
		_add_review_object("res://docs/design/art_trials/bamboo_v29/bamboo_edge_mass_candidate.png", Vector2(-24, 29), Vector2(55, 177))
		_add_review_object("res://docs/design/art_trials/bamboo_v29/bamboo_lateral_candidate.png", Vector2(366, -32), Vector2(454, 113))
		_add_review_object("res://docs/design/art_trials/bamboo_v29/bank_reeds_trimmed_17.png", Vector2(445, 175), Vector2(475, 252))
		if args.has("--review-understory"):
			_add_review_object("res://docs/design/art_trials/bamboo_v29/understory_low_19.png", Vector2(290, 174), Vector2(337, 227))
		if args.has("--review-understory-edge"):
			_add_review_object("res://docs/design/art_trials/bamboo_v29/understory_low_19.png", Vector2(344, 112), Vector2(391, 165))
	if _collision_review and args.has("--show-footprints"):
		_add_footprint_guides()
	_update_player()


func _enable_review_depth() -> void:
	y_sort_enabled = true
	_backdrop.z_index = -2
	_player_anchor = Node2D.new()
	_player_anchor.name = "PlayerDepthAnchor"
	_player_anchor.position = _foot
	add_child(_player_anchor)
	_player.reparent(_player_anchor, false)
	_player.z_index = 0
	_player.position = -PLAYER_FOOT_OFFSET


func _add_footprint_guides() -> void:
	for footprint: Vector3 in REVIEW_FOOTPRINTS:
		var line := Line2D.new()
		line.width = 1.0
		line.default_color = Color(1.0, 0.75, 0.2, 0.75)
		line.z_index = 4
		var radius := footprint.z + PLAYER_COLLISION_RADIUS
		for step in range(33):
			var angle := TAU * float(step) / 32.0
			line.add_point(Vector2(footprint.x, footprint.y)
				+ Vector2.from_angle(angle) * radius)
		add_child(line)


func _load_review_canopy(args: PackedStringArray) -> void:
	var index := args.find("--review-canopy")
	if index < 0:
		return
	if index + 1 >= args.size():
		push_error("--review-canopy requires an absolute PNG path")
		return
	var source := Image.new()
	if source.load(args[index + 1]) != OK:
		push_error("Cannot load canopy review source: %s" % args[index + 1])
		return
	_canopy.texture = ImageTexture.create_from_image(source)
	_canopy.position = Vector2(135, -20)


func _add_review_object(path: String, top_left: Vector2, ground_foot: Vector2) -> void:
	var source := Image.new()
	if source.load(ProjectSettings.globalize_path(path)) != OK:
		push_error("Cannot load review object: %s" % path)
		return
	var sprite := Sprite2D.new()
	sprite.centered = false
	sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	sprite.texture = ImageTexture.create_from_image(source)
	if _collision_review:
		var anchor := Node2D.new()
		anchor.position = ground_foot
		add_child(anchor)
		sprite.position = top_left - ground_foot
		anchor.add_child(sprite)
	else:
		sprite.position = top_left
		add_child(sprite)


func _load_review_ground(args: PackedStringArray) -> bool:
	var index := args.find("--review-ground")
	if index < 0:
		return false
	if index + 1 >= args.size():
		push_error("--review-ground requires an absolute PNG path")
		return false
	var source := Image.new()
	var err := source.load(args[index + 1])
	if err != OK or source.get_size() != ART_SIZE:
		push_error("Ground review needs a readable 640x360 PNG: %s" % args[index + 1])
		return false
	_backdrop.texture = ImageTexture.create_from_image(source)
	_review_ground_image = source
	return true


func _process(delta: float) -> void:
	if _depth_demo:
		_drive_depth_demo(delta)
		return
	if _collision_demo:
		_drive_collision_demo(delta)
		return
	if _demo:
		_demo_elapsed += delta
		if _animation_demo and _demo_elapsed >= 6.4:
			_drive_animation_demo(delta)
			return
		var next_y := maxf(24.0, 330.0 - _demo_elapsed * 34.0)
		var canopy_bend := 0.0
		if next_y >= 50.0 and next_y <= 110.0:
			canopy_bend = 10.0 * sin((110.0 - next_y) / 60.0 * PI)
		var next_foot := Vector2(_path_center(next_y) + canopy_bend, next_y)
		var previous_foot := _foot
		if _can_walk(next_foot):
			_foot = next_foot
		_advance_player_animation(_foot - previous_foot, delta)
		_update_player()
		if _demo_elapsed >= 9.1:
			get_tree().quit()
		return
	var direction := Input.get_vector("ui_left", "ui_right", "ui_up", "ui_down")
	if Input.is_key_pressed(KEY_A): direction.x -= 1.0
	if Input.is_key_pressed(KEY_D): direction.x += 1.0
	if Input.is_key_pressed(KEY_W): direction.y -= 1.0
	if Input.is_key_pressed(KEY_S): direction.y += 1.0
	if direction.length_squared() > 1.0:
		direction = direction.normalized()
	var candidate := _foot + direction * WALK_SPEED * delta
	var previous_foot := _foot
	if _can_walk(candidate):
		_foot = candidate
	_advance_player_animation(_foot - previous_foot, delta)
	_update_player()


func _drive_depth_demo(delta: float) -> void:
	_depth_elapsed += delta
	var direction := Vector2.ZERO
	if _depth_elapsed < 1.5:
		direction = Vector2.DOWN
	elif _depth_elapsed < 2.4:
		direction = Vector2.LEFT
	elif _depth_elapsed < 3.9:
		direction = Vector2.UP
	var previous_foot := _foot
	var candidate := _foot + direction * WALK_SPEED * delta
	if _can_walk(candidate):
		_foot = candidate
	_advance_player_animation(_foot - previous_foot, delta)
	_update_player()
	if _depth_elapsed >= 3.9:
		print("BAMBOO DEPTH REVIEW final foot: ", _foot,
			"; tree anchor y: ", REVIEW_FOOTPRINTS[0].y)
		get_tree().quit()


func _drive_collision_demo(delta: float) -> void:
	_collision_elapsed += delta
	var direction := Vector2.ZERO
	if _collision_elapsed < 1.8:
		direction = Vector2.UP
	elif _collision_elapsed < 2.6:
		direction = Vector2.LEFT
	elif _collision_elapsed < 4.0:
		direction = Vector2.RIGHT
	elif _collision_elapsed < 5.2:
		direction = Vector2.DOWN
	elif _collision_elapsed < 6.3:
		direction = Vector2.RIGHT
	elif _collision_elapsed < 7.4:
		direction = Vector2.UP
	elif _collision_elapsed < 9.9:
		direction = Vector2.RIGHT
	elif _collision_elapsed < 11.0:
		direction = Vector2.LEFT
	var previous_foot := _foot
	var candidate := _foot + direction * WALK_SPEED * delta
	if _can_walk(candidate):
		_foot = candidate
	_advance_player_animation(_foot - previous_foot, delta)
	_update_player()
	if _collision_elapsed >= 11.0:
		print("BAMBOO COLLISION REVIEW blocked counts: ", _blocked_counts,
			"; final foot: ", _foot)
		get_tree().quit()


func _drive_animation_demo(delta: float) -> void:
	var previous_foot := _foot
	var sideways := 0.0
	if _demo_elapsed >= 6.8 and _demo_elapsed < 7.1:
		sideways = -40.0
	elif _demo_elapsed >= 7.4 and _demo_elapsed < 7.7:
		sideways = 40.0
	var candidate := _foot + Vector2(sideways * delta, 0.0)
	if _can_walk(candidate):
		_foot = candidate
	_advance_player_animation(_foot - previous_foot, delta)
	_update_player()
	if _demo_elapsed >= 8.0:
		get_tree().quit()


func _can_walk(candidate: Vector2) -> bool:
	if _collision_review:
		if candidate.x < 8.0 or candidate.x > ART_SIZE.x - 8.0 \
				or candidate.y < 8.0 or candidate.y > ART_SIZE.y - 8.0:
			return false
		for index in REVIEW_FOOTPRINTS.size():
			var footprint: Vector3 = REVIEW_FOOTPRINTS[index]
			if candidate.distance_to(Vector2(footprint.x, footprint.y)) \
					< footprint.z + PLAYER_COLLISION_RADIUS:
				_record_block(REVIEW_FOOTPRINT_NAMES[index])
				return false
		for offset: Vector2i in WATER_SAMPLES:
			var point := Vector2i(candidate) + offset
			if _review_water_at(point):
				_record_block("water")
				return false
		return true
	if candidate.y < 18.0 or candidate.y > 348.0 \
			or absf(candidate.x - _path_center(candidate.y)) > PATH_HALF_WIDTH:
		return false
	if not _review_ground:
		for footprint: Vector3 in SOLID_FOOTPRINTS:
			if candidate.distance_to(Vector2(footprint.x, footprint.y)) < footprint.z + 6.0:
				return false
	return true


func _review_water_at(point: Vector2i) -> bool:
	if _review_ground_image == null or point.x < 0 or point.y < 0 \
			or point.x >= ART_SIZE.x or point.y >= ART_SIZE.y:
		return false
	var pixel := _review_ground_image.get_pixelv(point)
	return pixel.b8 > pixel.r8 + 8 and pixel.b8 > pixel.g8 + 4


func _record_block(name: String) -> void:
	if _collision_demo:
		_blocked_counts[name] = int(_blocked_counts.get(name, 0)) + 1


func _path_center(y: float) -> float:
	for index in PATH_KNOTS.size() - 1:
		var start: Vector2 = PATH_KNOTS[index]
		var finish: Vector2 = PATH_KNOTS[index + 1]
		if y <= finish.x:
			return lerpf(start.y, finish.y, inverse_lerp(start.x, finish.x, y))
	return PATH_KNOTS[-1].y


func _update_player() -> void:
	if _player_anchor != null:
		_player_anchor.position = _foot
	else:
		_player.position = _foot - PLAYER_FOOT_OFFSET
	_player.frame_coords = Vector2i(_walk_frame, _facing_row)


func _advance_player_animation(accepted_move: Vector2, delta: float) -> void:
	if accepted_move.length_squared() < 0.0001:
		_walk_frame = 0
		_walk_clock = 0.0
		return
	if absf(accepted_move.x) > absf(accepted_move.y):
		_facing_row = 2 if accepted_move.x > 0.0 else 1
	else:
		_facing_row = 0 if accepted_move.y > 0.0 else 3
	if _walk_frame == 0:
		_walk_frame = 1
		_walk_clock = 0.0
	_walk_clock += delta
	while _walk_clock >= 0.12:
		_walk_clock -= 0.12
		_walk_frame = 2 if _walk_frame == 1 else 1
