extends Node2D
## A self-contained, native-pixel Qinghe street and teahouse interaction slice.

const TOWN := "res://labs/skeleton_lab/assets/qinghe_town_v3/"
const ROOM := "res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/"
const SPEED := 105.0
const EXTERIOR_SIZE := Vector2(1024, 600)
const INTERIOR_SIZE := Vector2(640, 360)

var _player: Sprite2D
var _camera: Camera2D
var _outside: Node2D
var _inside: Node2D
var _hud: CanvasLayer
var _prompt: Label
var _message: Label
var _inventory: Label
var _position := Vector2(500, 382)
var _indoors := false
var _tea := 0
var _herbs := 0
var _clue := false
var _walk_clock := 0.0
var _facing := 0
var _frame := 0
var _message_clock := 0.0
var _demo := false
var _demo_time := 0.0
var _demo_stage := 0


func _ready() -> void:
	get_window().content_scale_size = Vector2i(640, 360)
	get_window().size = Vector2i(1280, 720)
	_build_world()
	_build_hud()
	_update_mode()
	_show_message("Qinghe · morning market")
	if OS.get_cmdline_user_args().has("--demo"):
		start_demo()


func _build_world() -> void:
	_outside = Node2D.new()
	_outside.name = "Street"
	add_child(_outside)
	_inside = Node2D.new()
	_inside.name = "Teahouse"
	add_child(_inside)
	_make_sprite(_outside, TOWN + "building_east_teahouse.png", Vector2(85, 47), 3, "East Teahouse")
	_make_sprite(_outside, TOWN + "building_huichun_clinic.png", Vector2(396, 65), 3, "Huichun Clinic")
	_make_sprite(_outside, TOWN + "house_wineshop.png", Vector2(746, 110), 3, "Wine Shop")
	_make_sprite(_outside, TOWN + "actor_a_he.png", Vector2(321, 300), 9, "A He", Vector2i(48, 48), Vector2i(0, 0))
	_make_sprite(_outside, TOWN + "actor_lin_wan.png", Vector2(594, 300), 9, "Lin Wan", Vector2i(48, 48), Vector2i(0, 0))
	_make_sprite(_outside, "res://labs/standalone_qinghe/assets/tea_cart.png", Vector2(355, 300), 8, "Tea Cart")
	_make_sprite(_outside, "res://labs/standalone_qinghe/assets/herb_display.png", Vector2(633, 300), 8, "Herb Display")
	_make_sprite(_outside, TOWN + "decor_48x64.png", Vector2(745, 300), 7, "Notice Board", Vector2i(48, 64), Vector2i(2, 1))
	_make_sprite(_outside, TOWN + "trees_64x80.png", Vector2(12, 295), 6, "West Willow", Vector2i(64, 80), Vector2i(0, 0))
	_make_sprite(_outside, TOWN + "trees_64x80.png", Vector2(910, 310), 6, "East Willow", Vector2i(64, 80), Vector2i(2, 0))
	_make_sprite(_inside, ROOM + "floor_material.png", Vector2.ZERO, 1, "Floor")
	_make_sprite(_inside, ROOM + "wall_perimeter.png", Vector2.ZERO, 2, "Wall")
	_make_sprite(_inside, ROOM + "furniture_tea_counter.png", Vector2(142, 134), 7, "Tea Counter")
	_make_sprite(_inside, ROOM + "furniture_east_tea_table.png", Vector2(430, 157), 7, "Tea Table")
	_make_sprite(_inside, ROOM + "furniture_teahouse_partition_upper.png", Vector2(308, 108), 7, "Screen")
	_make_sprite(_inside, ROOM + "furniture_teahouse_partition_lower.png", Vector2(308, 165), 7, "Screen Lower")
	_make_sprite(_inside, TOWN + "furniture_32.png", Vector2(108, 108), 6, "Tea Cabinet", Vector2i(32, 32), Vector2i(5, 4))
	_make_sprite(_inside, TOWN + "furniture_32.png", Vector2(476, 109), 6, "Cup Shelf", Vector2i(32, 32), Vector2i(6, 1))
	_make_sprite(_inside, TOWN + "furniture_32.png", Vector2(110, 218), 6, "West Tea Table", Vector2i(32, 32), Vector2i(1, 0))
	_make_sprite(_inside, TOWN + "furniture_32.png", Vector2(99, 252), 6, "West Bench", Vector2i(32, 32), Vector2i(0, 1))
	_make_sprite(_inside, TOWN + "furniture_32.png", Vector2(150, 252), 6, "East Bench", Vector2i(32, 32), Vector2i(1, 1))
	_make_sprite(_inside, TOWN + "furniture_32.png", Vector2(439, 250), 6, "Window Bench", Vector2i(32, 32), Vector2i(1, 1))
	_make_sprite(_inside, TOWN + "furniture_32.png", Vector2(493, 247), 6, "Tea Basket", Vector2i(32, 32), Vector2i(1, 5))
	_make_sprite(_inside, TOWN + "furniture_32.png", Vector2(252, 100), 6, "Tea Screen", Vector2i(32, 32), Vector2i(2, 7))
	_make_sprite(_inside, TOWN + "actor_a_he.png", Vector2(195, 141), 9, "Innkeeper", Vector2i(48, 48), Vector2i(0, 0))
	_make_sprite(_inside, TOWN + "actor_storyteller.png", Vector2(493, 123), 9, "Storyteller", Vector2i(48, 48), Vector2i(0, 0))
	_player = Sprite2D.new()
	_player.name = "ChenYu"
	_player.texture = load(TOWN + "actor_chen_yu.png")
	_player.hframes = 3
	_player.vframes = 4
	_player.centered = false
	_player.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_player.z_index = 12
	add_child(_player)
	_camera = Camera2D.new()
	_camera.name = "Camera"
	_camera.enabled = true
	_camera.position_smoothing_enabled = true
	_camera.position_smoothing_speed = 6.0
	add_child(_camera)


func _make_sprite(parent: Node2D, path: String, pos: Vector2, depth: int, title: String, cell := Vector2i.ZERO, atlas := Vector2i.ZERO) -> void:
	var s := Sprite2D.new()
	s.name = title.replace(" ", "")
	s.texture = load(path)
	s.centered = false
	s.position = pos
	s.z_index = depth
	s.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	if cell != Vector2i.ZERO:
		s.region_enabled = true
		s.region_rect = Rect2(atlas * cell, cell)
	parent.add_child(s)


func _build_hud() -> void:
	_hud = CanvasLayer.new()
	_hud.name = "HUD"
	add_child(_hud)
	var bar := ColorRect.new()
	bar.color = Color("172a27ee")
	bar.position = Vector2(0, 0)
	bar.size = Vector2(640, 39)
	_hud.add_child(bar)
	var title := Label.new()
	title.text = "QINGHE  /  EAST STREET"
	title.position = Vector2(13, 8)
	title.add_theme_color_override("font_color", Color("edddb5"))
	_hud.add_child(title)
	_inventory = Label.new()
	_inventory.position = Vector2(440, 8)
	_inventory.add_theme_color_override("font_color", Color("dccda5"))
	_hud.add_child(_inventory)
	var bottom := ColorRect.new()
	bottom.color = Color("172a27ee")
	bottom.position = Vector2(0, 318)
	bottom.size = Vector2(640, 42)
	_hud.add_child(bottom)
	_prompt = Label.new()
	_prompt.position = Vector2(13, 324)
	_prompt.add_theme_color_override("font_color", Color("f3e3bc"))
	_hud.add_child(_prompt)
	_message = Label.new()
	_message.position = Vector2(13, 342)
	_message.add_theme_color_override("font_color", Color("acc8b4"))
	_hud.add_child(_message)
	_refresh_hud()


func _draw() -> void:
	if _indoors:
		draw_rect(Rect2(Vector2.ZERO, INTERIOR_SIZE), Color("2a2722"))
		draw_rect(Rect2(68, 52, 504, 254), Color("5b5648"))
		draw_rect(Rect2(260, 295, 120, 18), Color("765b3e"))
		draw_rect(Rect2(296, 300, 48, 13), Color("b49a6b"))
		return
	draw_rect(Rect2(Vector2.ZERO, EXTERIOR_SIZE), Color("475447"))
	draw_rect(Rect2(0, 280, 1024, 164), Color("766c59"))
	draw_rect(Rect2(0, 443, 1024, 48), Color("655a45"))
	for row in 11:
		for col in 53:
			var x := col * 20 + (10 if row % 2 == 1 else 0)
			var y := 282 + row * 15
			var tone := Color("857b68") if (col * 13 + row * 7) % 5 == 0 else Color("6c6555")
			draw_rect(Rect2(x + 1, y + 1, 18, 13), tone)
	for i in 235:
		var px := float((i * 89 + i * i * 13) % 1024)
		var py := float((i * 53 + i * i * 3) % 600)
		if py < 276 or py > 493:
			draw_rect(Rect2(px, py, 2, 1), Color("6c7459"))
	for gate_x in [197.0, 500.0, 841.0]:
		draw_rect(Rect2(gate_x - 26.0, 268.0, 52.0, 13.0), Color("9a886a"))
	draw_rect(Rect2(0, 494, 1024, 5), Color("3c5a62"))
	draw_rect(Rect2(0, 500, 1024, 100), Color("354a4c"))
	for i in 28:
		draw_rect(Rect2(float(i * 39), float(513 + (i * 17) % 76), 17, 1), Color("627674"))


func _process(delta: float) -> void:
	if _message_clock > 0.0:
		_message_clock -= delta
		if _message_clock <= 0.0:
			_message.text = "WASD / arrows move    E interact"
	if _demo:
		_drive_demo(delta)
	else:
		var input_direction := Input.get_vector("ui_left", "ui_right", "ui_up", "ui_down")
		if Input.is_key_pressed(KEY_A): input_direction.x -= 1.0
		if Input.is_key_pressed(KEY_D): input_direction.x += 1.0
		if Input.is_key_pressed(KEY_W): input_direction.y -= 1.0
		if Input.is_key_pressed(KEY_S): input_direction.y += 1.0
		if input_direction.length_squared() > 1.0: input_direction = input_direction.normalized()
		_move(input_direction, delta)
	_player.position = _position - Vector2(24, 45)
	_player.frame_coords = Vector2i(_frame, _facing)
	_camera.global_position = Vector2(320.0, 180.0) if _indoors else Vector2(_position.x, 245.0)
	_prompt.text = _nearest_prompt()
	_refresh_hud()


func _unhandled_key_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo and event.keycode == KEY_E:
		_interact()


func _move(direction: Vector2, delta: float) -> void:
	var candidate := _position + direction * SPEED * delta
	if _can_move(candidate):
		_position = candidate
	else:
		direction = Vector2.ZERO
	if direction.length_squared() > 0.01:
		_facing = 2 if absf(direction.x) > absf(direction.y) and direction.x > 0.0 else (1 if absf(direction.x) > absf(direction.y) else (0 if direction.y > 0.0 else 3))
		_walk_clock += delta
		if _walk_clock >= 0.13:
			_walk_clock = 0.0
			_frame = 2 if _frame == 1 else 1
	else:
		_frame = 0
		_walk_clock = 0.0


func _can_move(p: Vector2) -> bool:
	if _indoors:
		if p.x < 87.0 or p.x > 552.0 or p.y < 91.0 or p.y > 316.0:
			return false
		for obstacle in [Rect2(143, 150, 47, 30), Rect2(430, 172, 47, 28), Rect2(307, 125, 49, 87), Rect2(112, 226, 30, 23)]:
			if obstacle.grow(7).has_point(p): return false
		return true
	if p.x < 18.0 or p.x > 1006.0 or p.y < 272.0 or p.y > 385.0:
		return false
	for obstacle in [Rect2(355, 314, 58, 48), Rect2(632, 314, 58, 48), Rect2(745, 318, 46, 48)]:
		if obstacle.grow(5).has_point(p): return false
	return true


func _targets() -> Array[Dictionary]:
	if _indoors:
		return [
			{"id": "exit", "pos": Vector2(320, 300), "name": "Leave teahouse"},
			{"id": "counter", "pos": Vector2(189, 191), "name": "Order tea"},
			{"id": "table", "pos": Vector2(465, 213), "name": "Tea table"},
			{"id": "innkeeper", "pos": Vector2(225, 196), "name": "Speak with A He"},
			{"id": "storyteller", "pos": Vector2(510, 178), "name": "Hear a story"},
		]
	return [
		{"id": "teahouse", "pos": Vector2(205, 293), "name": "Enter East Teahouse"},
		{"id": "clinic", "pos": Vector2(500, 298), "name": "Visit Huichun Clinic"},
		{"id": "wine", "pos": Vector2(841, 297), "name": "Speak at wine shop"},
		{"id": "cart", "pos": Vector2(383, 378), "name": "Tea cart"},
		{"id": "herbs", "pos": Vector2(661, 378), "name": "Herb display"},
		{"id": "board", "pos": Vector2(770, 378), "name": "Notice board"},
		{"id": "ahe", "pos": Vector2(345, 354), "name": "Speak with A He"},
	]


func _nearest() -> Dictionary:
	var best: Dictionary = {}
	var distance := 52.0
	for target: Dictionary in _targets():
		var d := _position.distance_to(target["pos"])
		if d < distance:
			distance = d
			best = target
	return best


func _nearest_prompt() -> String:
	var target := _nearest()
	return "E  " + String(target["name"]) if not target.is_empty() else "Explore Qinghe · approach a doorway or object"


func _interact() -> void:
	var target := _nearest()
	if target.is_empty(): return
	match String(target["id"]):
		"teahouse":
			_indoors = true
			_position = Vector2(320, 270)
			_update_mode()
			_show_message("Warm steam and conversation fill the teahouse.")
		"exit":
			_indoors = false
			_position = Vector2(205, 325)
			_update_mode()
			_show_message("You step back onto East Street.")
		"cart", "counter":
			_tea += 1
			_show_message("A He pours fragrant tea. Tea +1")
		"herbs", "clinic":
			_herbs += 1
			_show_message("Lin Wan prepares a healing herb. Herbs +1")
		"board":
			_clue = true
			_show_message("Notice: the bamboo pass lies beyond the western road. Clue found.")
		"table":
			_show_message("You rest by the low tea table; porcelain catches the light.")
		"ahe", "innkeeper":
			_show_message("A He: Travelers speak of a quiet trail through the bamboo.")
		"storyteller":
			_show_message("The storyteller recounts a duel beside the western bamboo pass.")
		"wine":
			_show_message("The wine seller offers warm plum wine and road gossip.")
	_refresh_hud()


func _update_mode() -> void:
	_outside.visible = not _indoors
	_inside.visible = _indoors
	_camera.limit_left = 0
	_camera.limit_top = 0
	_camera.limit_right = int(INTERIOR_SIZE.x if _indoors else EXTERIOR_SIZE.x)
	_camera.limit_bottom = int(INTERIOR_SIZE.y if _indoors else EXTERIOR_SIZE.y)
	_camera.position_smoothing_enabled = not _indoors
	queue_redraw()


func _refresh_hud() -> void:
	_inventory.text = "TEA %d   HERBS %d   CLUE %s" % [_tea, _herbs, "YES" if _clue else "—"]


func _show_message(s: String) -> void:
	_message.text = s
	_message_clock = 5.0


func start_demo() -> void:
	_demo = true
	_demo_time = 0.0
	_demo_stage = 0
	_position = Vector2(500, 382)
	_indoors = false
	_update_mode()


func _drive_demo(delta: float) -> void:
	_demo_time += delta
	if _demo_time >= 13.5:
		get_tree().quit()
		return
	if _demo_stage == 0:
		_move(Vector2(-1, 0), delta)
		if _position.x <= 430.0:
			_demo_stage = 1
	elif _demo_stage == 1:
		_move(Vector2(-0.6, -0.8), delta)
		if _position.distance_to(Vector2(383, 378)) < 48.0:
			_interact()
			_demo_stage = 2
	elif _demo_stage == 2:
		if _position.x > 205.0:
			_move(Vector2(-1, 0), delta)
		else:
			_move(Vector2(0, -1), delta)
		if _position.x <= 206.0 and _position.y <= 325.0:
			_position = Vector2(205, 325)
			_interact()
			_demo_stage = 3
	elif _demo_stage == 3:
		_move(Vector2(-1, -0.5).normalized(), delta)
		if _position.distance_to(Vector2(177, 205)) < 24.0:
			_interact()
			_demo_stage = 4
	elif _demo_stage == 4:
		if _position.y < 245.0:
			_move(Vector2(0, 1), delta)
		elif _position.x < 455.0:
			_move(Vector2(1, 0), delta)
		else:
			_move(Vector2(0, -1), delta)
		if _position.distance_to(Vector2(465, 213)) < 48.0:
			_interact()
			_demo_stage = 5
