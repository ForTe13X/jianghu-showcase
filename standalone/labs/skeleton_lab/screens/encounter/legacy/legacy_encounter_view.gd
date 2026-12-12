class_name SkeletonLegacyEncounterView
extends SkeletonScreen
## Walkable local view of one atomic world cell. Movement, collision, camera and
## proximity are transient presentation state. The screen still emits only an
## authored action id; Main rebuilds the live template before any state change.

const PLAYER_SIZE := Vector2(24.0, 36.0)
const BAMBOO_LAYERED_LAYOUT := preload("res://labs/skeleton_lab/assets/bamboo_pass_v1/layout.gd")
const PLAYER_SHEET_CELL := 48
const PLAYER_FRAME_CROP := Rect2(8, 0, 32, 48)
const PLAYER_WALK_FRAME_SECONDS := 0.12
const ACTOR_WALK_CELL := Vector2(32.0, 48.0)
const ACTOR_WALK_FRAME_SECONDS := 0.12
const ACTOR_WALK_SHEETS := {
	"res://labs/skeleton_lab/assets/sprites/bailian_netter.png": {
		"path": "res://labs/skeleton_lab/assets/encounter_tiles/actor_walk/bailian_netter_walk_224x192.png",
		"stride": 32, "crop_x": 0, "walk_frames": 6,
	},
	"res://labs/skeleton_lab/assets/sprites/a_he.png": {
		"path": "res://labs/skeleton_lab/assets/qinghe_town_v3/actor_a_he.png",
		"stride": 48, "crop_x": 8, "walk_frames": 2,
	},
}
const MOVE_SPEED := 118.0
const MOVE_STEP := 4.0
const INTERACTION_RADIUS := 58.0
const MAX_PATROL_ADVANCE_SECONDS := 60.0
const EDGE_MARGIN := Vector2(8.0, 8.0)
const CAMERA_ANCHOR := Vector2(0.5, 0.58)
const ACTION_MARKER_TEXTURES := {
	"clue": preload("res://labs/skeleton_lab/assets/encounter_tiles/action_markers/clue_24.png"),
	"forage": preload("res://labs/skeleton_lab/assets/encounter_tiles/action_markers/forage_24.png"),
	"cache": preload("res://labs/skeleton_lab/assets/encounter_tiles/action_markers/cache_24.png"),
	"danger": preload("res://labs/skeleton_lab/assets/encounter_tiles/action_markers/danger_24.png"),
}
const BIOME_PROP_PATHS := {
	"bamboo": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/bamboo_culms_bare_160.png",
	"canopy": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/woodland_canopy_192.png",
	"rock": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/mossy_outcrop_128x112.png",
	"pond": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/woodland_pond_192x144.png",
	"farm": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/farmstead_192.png",
	"bamboo_boundary": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/bamboo_boundary_bare_160.png",
	"wetland_boardwalk": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/wetland_boardwalk_192x144.png",
	"eastern_field": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/eastern_field_192.png",
	"rocky_cache": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/rocky_cache_192x160.png",
	"temple_shed": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/temple_incense_shed_192.png",
	"temple_lantern": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/temple_stone_lantern_128.png",
	"cliff_pine": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/cliff_pine_128.png",
}
const NATURE_TEXTURES := {
	"grass": "res://labs/skeleton_lab/assets/encounter_tiles/nature/grass_clump_24.png",
	"flowers": "res://labs/skeleton_lab/assets/encounter_tiles/nature/wildflowers_24.png",
	"vegetables": "res://labs/skeleton_lab/assets/encounter_tiles/nature/vegetable_rows_96x64.png",
	"hare": "res://labs/skeleton_lab/assets/encounter_tiles/nature/woodland_hare_profile_64x32.png",
	"scrub": "res://labs/skeleton_lab/assets/encounter_tiles/nature/dry_thorn_scrub_96x64.png",
	"reeds": "res://labs/skeleton_lab/assets/encounter_tiles/nature/marsh_reeds_96x64.png",
	"hedge": "res://labs/skeleton_lab/assets/encounter_tiles/nature/farm_hedgerow_96x48.png",
	"egret": "res://labs/skeleton_lab/assets/encounter_tiles/nature/marsh_egret_48.png",
}
const PATH_RENDER_TILE := 32
const PATH_TILE_BY_MASK := [0, 2, 3, 10, 4, 7, 8, 15, 5, 11, 6, 14, 9, 13, 12, 16]
const PATH_SPURS := {
	"bamboo_pass": [
		[[9, 15], [8, 15], [8, 14], [7, 14]],
		[[25, 8], [27, 8], [27, 7]],
		[[23, 15], [27, 15]],
	],
	"temple_wood": [
		[[24, 15], [26, 15]],
	],
}
const BIOME_PROFILES := {
	"bamboo_pass": {
		"road_column": 16,
		"grove_kind": "bamboo", "grove_count": 24, "tint": Color(0.91, 1.0, 0.88),
		"vegetable_patches": [[1500, 192], [1510, 490], [1890, 480]],
		"nature_patches": [
			["grass", 500, 728], ["flowers", 540, 822],
			["grass", 580, 930], ["flowers", 485, 1040],
		],
		"habitat_patches": [
			["reeds", 80, 730], ["reeds", 520, 690], ["reeds", 80, 930],
			["hedge", 1680, 100], ["hedge", 1880, 140],
			["scrub", 1400, 650], ["scrub", 1840, 650],
		],
		"wildlife": [[530, 870], [1790, 650], ["egret", 344, 770]],
		"landmarks": [
			["pond", 62, 814], ["wetland_boardwalk", 252, 856],
			["farm", 1730, 142], ["eastern_field", 1678, 332],
			["rock", 310, 166], ["rocky_cache", 1712, 832], ["rock", 1900, 694],
			["bamboo_boundary", 128, 216], ["bamboo_boundary", 202, 592],
			["bamboo", 28, 80], ["bamboo", 198, 54], ["bamboo", 315, 258],
			["bamboo", 32, 408], ["bamboo", 272, 430],
			["cliff_pine", 1370, 700], ["cliff_pine", 1850, 920],
		],
	},
	"temple_wood": {
		"road_column": 12,
		"grove_kind": "canopy", "grove_count": 22, "tint": Color(0.88, 0.94, 0.84),
		"vegetable_patches": [[1510, 740]],
		"wildlife": [[370, 484], [1730, 668]],
		"landmarks": [
			["pond", 1720, 208], ["rock", 92, 708], ["rock", 1820, 570],
			["bamboo", 420, 128], ["temple_lantern", 190, 204],
			["temple_shed", 1620, 780],
		],
	},
	"bandit_foothill": {
		"road_column": 20,
		"grove_kind": "canopy", "grove_count": 15,
		"tint": Color(0.96, 0.88, 0.78),
		"landmarks": [["farm", 166, 170], ["farm", 1458, 792], ["rock", 412, 884], ["rock", 1572, 230]],
	},
	"escort_farmland": {
		"road_column": 9,
		"grove_kind": "bamboo", "grove_count": 13,
		"tint": Color(1.0, 0.94, 0.82),
		"vegetable_patches": [[330, 800], [1370, 220], [1700, 850]],
		"wildlife": [[440, 540]],
		"landmarks": [["farm", 154, 754], ["farm", 1456, 182], ["farm", 1510, 824], ["pond", 310, 180]],
	},
	"burial_wetland": {
		"road_column": 23,
		"grove_kind": "canopy", "grove_count": 20,
		"tint": Color(0.82, 0.9, 0.82),
		"landmarks": [["pond", 184, 764], ["pond", 1488, 192], ["rock", 466, 212], ["rock", 1516, 846]],
	},
	"cliff_approach": {
		"road_column": 15,
		"grove_kind": "rock", "grove_count": 18,
		"tint": Color(0.83, 0.88, 0.9),
		"landmarks": [["rock", 210, 154], ["rock", 390, 824], ["rock", 1468, 178],
			["rock", 1582, 806], ["bamboo", 1210, 870]],
	},
}

@onready var _world_viewport: Control = %WorldViewport
@onready var _world_root: Control = %WorldRoot
@onready var _terrain_layer: Control = %TerrainLayer
@onready var _backdrop: TextureRect = %Backdrop
@onready var _nature_layer: Control = %NatureLayer
@onready var _prop_layer: Control = %PropLayer
@onready var _shade: ColorRect = %Shade
@onready var _actor_layer: Control = %ActorLayer
@onready var _action_layer: Control = %ActionLayer
@onready var _player: TextureRect = %Player
@onready var _player_shadow: Polygon2D = %PlayerShadow
@onready var _player_atlas: AtlasTexture = _player.texture as AtlasTexture
@onready var _title: Label = %Title
@onready var _subtitle: Label = %Subtitle
@onready var _trail_map: SkeletonEncounterTrailMap = %TrailMap
@onready var _detail: Label = %Detail
@onready var _receipt: Label = %Receipt
@onready var _exit: Button = %Exit

var _template: Dictionary = {}
var _receipt_text := ""
var _requested_position: Variant = null
var _can_act := false
var _scavenge_ready := false
var _world_size := Vector2(768.0, 432.0)
var _district_origin := Vector2.ZERO
var _player_position := Vector2.ZERO
var _player_facing_row := 0 # Same down/left/right/up rows as Qinghe Town.
var _player_walk_frame := 0
var _player_walk_clock := 0.0
var _blockers: Array[Rect2] = []
var _action_buttons: Array[Button] = []
var _actors_by_name: Dictionary = {}
var _hostile_warning := ""
var _layered_region: SkeletonEncounterLayeredRegion


func enter(context: Dictionary) -> void:
	var template_v: Variant = context.get("template", {})
	_template = (template_v as Dictionary).duplicate(true) if template_v is Dictionary else {}
	_receipt_text = String(context.get("receipt", ""))
	_can_act = bool(context.get("can_act", false))
	_scavenge_ready = bool(context.get("scavenge_ready", false))
	_requested_position = context.get("player_position", null)


func encounter_template() -> Dictionary:
	return _template.duplicate(true)


func player_position() -> Vector2:
	return _player_position


func camera_offset() -> Vector2:
	return -_world_root.position


func interaction_available(action_id: String) -> bool:
	var button := _action_button(action_id)
	return button != null and not button.disabled


func actor_position(actor_name: String) -> Vector2:
	var actor := _actors_by_name.get(actor_name, null) as TextureRect
	return actor.position if actor != null else Vector2.INF


func hostile_warning() -> String:
	return _hostile_warning


func biome_profile() -> String:
	return String(_template.get("biome_profile", ""))


func layered_region_report() -> Dictionary:
	return _layered_region.report() if is_instance_valid(_layered_region) else {}


func advance_actors(seconds: float) -> bool:
	if not is_finite(seconds) or seconds <= 0.0 or seconds > MAX_PATROL_ADVANCE_SECONDS:
		return false
	var moved := false
	for actor_v in _actors_by_name.values():
		var actor := actor_v as TextureRect
		var route := actor.get_meta("patrol", []) as Array
		var remaining := float(actor.get_meta("speed", 0.0)) * seconds
		if route.size() < 2 or remaining <= 0.0:
			continue
		var route_index := int(actor.get_meta("route_index", 1))
		var guard := 0
		var last_delta := Vector2.ZERO
		while remaining > 0.0 and guard < 512:
			var before := actor.position
			var target := route[route_index] as Vector2
			var distance := actor.position.distance_to(target)
			if distance <= remaining + 0.001:
				actor.position = target
				remaining -= distance
				route_index = (route_index + 1) % route.size()
				guard += 1
			else:
				actor.position = actor.position.move_toward(target, remaining)
				remaining = 0.0
			last_delta = actor.position - before
			moved = true
		actor.set_meta("route_index", route_index)
		_update_actor_walk(actor, last_delta, seconds)
	if moved:
		_sync_bound_actions()
		_refresh_action_reach()
	return moved


func _actor_facing_row(direction: Vector2) -> int:
	if absf(direction.x) > absf(direction.y):
		return 2 if direction.x > 0.0 else 1
	return 0 if direction.y > 0.0 else 3


func _update_actor_walk(actor: TextureRect, accepted: Vector2, elapsed: float) -> void:
	if not actor.has_meta("walk_atlas"):
		return
	var atlas := actor.get_meta("walk_atlas") as AtlasTexture
	if atlas == null:
		return
	var row := int(actor.get_meta("walk_row", 0))
	var frame := 0
	var clock := 0.0
	if not accepted.is_zero_approx():
		row = _actor_facing_row(accepted)
		var walk_frames := int(actor.get_meta("walk_frames"))
		clock = fmod(float(actor.get_meta("walk_clock", 0.0)) + elapsed,
			ACTOR_WALK_FRAME_SECONDS * float(walk_frames))
		frame = mini(walk_frames, int(floor(clock / ACTOR_WALK_FRAME_SECONDS)) + 1)
	atlas.region = Rect2(Vector2(float(int(actor.get_meta("walk_crop_x")) \
			+ frame * int(actor.get_meta("walk_stride"))),
		float(row) * ACTOR_WALK_CELL.y), ACTOR_WALK_CELL)
	actor.set_meta("walk_row", row)
	actor.set_meta("walk_frame", frame)
	actor.set_meta("walk_clock", clock)


func _ready() -> void:
	_player_atlas = _player_atlas.duplicate() as AtlasTexture
	_player.texture = _player_atlas
	_exit.pressed.connect(func() -> void: encounter_exit_requested.emit())
	if not SkeletonEncounterTileCatalog.is_valid_template(_template):
		_title.text = "地点装配失败"
		_subtitle.text = "返回区域地图后重试"
		_detail.text = "此地模板缺失或结构不完整。"
		_exit.grab_focus()
		return
	_apply_template()
	set_process(true)


func _process(delta: float) -> void:
	if not _can_act or delta <= 0.0:
		return
	advance_actors(delta)
	var axis := Input.get_vector("ui_left", "ui_right", "ui_up", "ui_down")
	var wasd := Vector2(
		float(Input.is_key_pressed(KEY_D)) - float(Input.is_key_pressed(KEY_A)),
		float(Input.is_key_pressed(KEY_S)) - float(Input.is_key_pressed(KEY_W)))
	if not wasd.is_zero_approx():
		axis = wasd.normalized()
	if not axis.is_zero_approx() and try_move(axis * MOVE_SPEED * delta):
		_player_walk_clock += delta
		while _player_walk_clock >= PLAYER_WALK_FRAME_SECONDS:
			_player_walk_clock -= PLAYER_WALK_FRAME_SECONDS
			_player_walk_frame = 2 if _player_walk_frame == 1 else 1
		_update_player_frame()
	else:
		_player_walk_clock = 0.0
		if _player_walk_frame != 0:
			_player_walk_frame = 0
			_update_player_frame()


func _unhandled_key_input(event: InputEvent) -> void:
	if event is InputEventKey and (event as InputEventKey).pressed \
			and not (event as InputEventKey).echo and (event as InputEventKey).keycode == KEY_E:
		var nearest := _nearest_action()
		if nearest != null and not nearest.disabled:
			get_viewport().set_input_as_handled()
			_request_action(String(nearest.get_meta("action_id", "")))


func try_move(displacement: Vector2) -> bool:
	if not displacement.is_finite() or displacement.is_zero_approx():
		return false
	var start := _player_position
	var steps := maxi(1, int(ceil(displacement.length() / MOVE_STEP)))
	var step := displacement / float(steps)
	var moved := false
	for _index in steps:
		var candidate := _player_position + step
		if not _position_is_walkable(candidate):
			break
		_player_position = candidate
		moved = true
	if moved:
		var accepted := _player_position - start
		_player_facing_row = (2 if accepted.x > 0.0 else 1) \
			if absf(accepted.x) > absf(accepted.y) \
			else (0 if accepted.y > 0.0 else 3)
		if _player_walk_frame == 0:
			_player_walk_frame = 1
		_update_player_frame()
		_sync_player()
	return moved


func _update_player_frame() -> void:
	_player_atlas.region = Rect2(
		PLAYER_FRAME_CROP.position + Vector2(_player_walk_frame * PLAYER_SHEET_CELL,
			_player_facing_row * PLAYER_SHEET_CELL), PLAYER_FRAME_CROP.size)


func _apply_template() -> void:
	_player_facing_row = 0
	_player_walk_frame = 0
	_player_walk_clock = 0.0
	_update_player_frame()
	_title.text = String(_template["display_name"])
	_subtitle.text = "%s · 方向键 / WASD 移动 · E 互动" % String(_template["subtitle"])
	var biome := String(_template["biome_profile"])
	_trail_map.visible = biome in ["bamboo_pass", "temple_wood"]
	_trail_map.route_profile = biome
	_trail_map.spine_column = int((BIOME_PROFILES[biome] as Dictionary)["road_column"])
	if biome == "temple_wood":
		_trail_map.tooltip_text = "破庙路线：旧香道、西侧石灯路、东侧荒田路"
		_trail_map.accessibility_name = "破庙林地双环路线概览"
	else:
		_trail_map.tooltip_text = "竹林路线：北南主道、西侧湿地环路、东侧田地与石隙环路"
		_trail_map.accessibility_name = "竹林路线概览"
	_trail_map.queue_redraw()
	_receipt.text = _receipt_text
	_receipt.visible = not _receipt_text.is_empty()
	_world_size = _vector(_template["world_size"] as Array)
	_district_origin = _vector(_template["district_origin"] as Array)
	_player_position = _district_origin + _vector(_template["player_spawn"] as Array)
	_blockers.clear()
	for blocker_v in _template["blockers"] as Array:
		var blocker := blocker_v as Array
		_blockers.append(Rect2(_district_origin + Vector2(float(blocker[0]), float(blocker[1])),
			Vector2(float(blocker[2]), float(blocker[3]))))
	for node in [_world_root, _terrain_layer, _nature_layer, _prop_layer, _shade, _actor_layer, _action_layer]:
		(node as Control).size = _world_size
	_build_terrain()
	var backdrop_path := String(_template["backdrop"])
	if ResourceLoader.exists(backdrop_path, "Texture2D"):
		_backdrop.texture = load(backdrop_path) as Texture2D
		_backdrop.position = _district_origin
		_backdrop.size = (_backdrop.texture as Texture2D).get_size()
	_build_biome_props()
	_build_nature()
	var accent := Color.from_string(String(_template["accent"]), Color(0.68, 0.52, 0.32))
	_title.add_theme_color_override("font_color", accent.lightened(0.28))
	_add_actors()
	_add_actions(accent)
	if biome == "bamboo_pass":
		var region := SkeletonEncounterLayeredRegion.new()
		if region.attach(self, BAMBOO_LAYERED_LAYOUT.descriptor()):
			_layered_region = region
		else:
			push_error("Bamboo layered presentation: " + region.last_error)
			region.free()
	# Narrative and battle returns must query the finished collision layout,
	# including open pavilion space and retained outer props.
	if _requested_position is Array and (_requested_position as Array).size() == 2:
		var requested := _vector(_requested_position as Array)
		if requested.is_finite() and _position_is_walkable(requested):
			_player_position = requested
	_sync_player()
	_exit.grab_focus()


func _add_actors() -> void:
	_actors_by_name.clear()
	var all_actors: Array = (_template["actors"] as Array).duplicate(true)
	all_actors.append_array(_template["wilderness_actors"] as Array)
	for actor_v in all_actors:
		var actor := actor_v as Dictionary
		var texture_path := String(actor["texture"])
		if not ResourceLoader.exists(texture_path, "Texture2D"):
			continue
		var sprite := TextureRect.new()
		sprite.name = "Actor_" + String(actor["name"])
		sprite.texture = load(texture_path) as Texture2D
		sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		sprite.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		sprite.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		sprite.mouse_filter = Control.MOUSE_FILTER_IGNORE
		sprite.position = _item_position(actor)
		sprite.size = Vector2(32, 48)
		sprite.modulate = Color(1.0, 0.82, 0.72) if String(actor["role"]) == "hostile" else Color.WHITE
		sprite.set_meta("actor_name", String(actor["name"]))
		sprite.set_meta("role", String(actor["role"]))
		sprite.set_meta("speed", float(actor["speed"]))
		sprite.set_meta("awareness", float(actor["awareness"]))
		var route: Array[Vector2] = []
		for point_v in actor["patrol"] as Array:
			route.append(_space_position(actor, _vector(point_v as Array)))
		sprite.set_meta("patrol", route)
		sprite.set_meta("route_index", 1 if route.size() > 1 else 0)
		var walk_config := ACTOR_WALK_SHEETS.get(texture_path, {}) as Dictionary
		var walk_path := String(walk_config.get("path", ""))
		if not walk_path.is_empty() and ResourceLoader.exists(walk_path, "Texture2D"):
			var atlas := AtlasTexture.new()
			atlas.atlas = load(walk_path) as Texture2D
			var row := _actor_facing_row(route[1] - route[0]) if route.size() > 1 else 0
			atlas.region = Rect2(Vector2(float(int(walk_config["crop_x"])),
				float(row) * ACTOR_WALK_CELL.y),
				ACTOR_WALK_CELL)
			sprite.texture = atlas
			sprite.set_meta("walk_atlas", atlas)
			sprite.set_meta("walk_row", row)
			sprite.set_meta("walk_frame", 0)
			sprite.set_meta("walk_clock", 0.0)
			sprite.set_meta("walk_stride", int(walk_config["stride"]))
			sprite.set_meta("walk_crop_x", int(walk_config["crop_x"]))
			sprite.set_meta("walk_frames", int(walk_config["walk_frames"]))
		_actor_layer.add_child(sprite)
		_actors_by_name[String(actor["name"])] = sprite
		sprite.tooltip_text = String(actor["name"])


func _add_actions(accent: Color) -> void:
	var all_actions: Array = (_template["actions"] as Array).duplicate(true)
	all_actions.append_array(_template["wilderness_actions"] as Array)
	for action_v in all_actions:
		var action := action_v as Dictionary
		var button := Button.new()
		var marker := _action_marker(action)
		if marker.is_empty():
			button.text = _action_glyph(String(action["kind"]))
		else:
			button.icon = ACTION_MARKER_TEXTURES[marker]
			button.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
			button.add_theme_color_override("icon_disabled_color", Color.WHITE)
			button.set_meta("marker_icon", marker)
		button.tooltip_text = String(action["detail"])
		button.accessibility_name = String(action["label"])
		button.set_meta("action_id", String(action["id"]))
		button.set_meta("kind", String(action["kind"]))
		button.set_meta("detail", String(action["detail"]))
		button.set_meta("label", String(action["label"]))
		button.set_meta("actor_name", String(action.get("actor_name", "")))
		var pos := _item_position(action)
		button.set_meta("world_position", pos)
		var marker_size := 32.0 if not marker.is_empty() else 24.0
		button.position = pos - Vector2.ONE * marker_size * 0.5
		button.size = Vector2.ONE * marker_size
		button.focus_mode = Control.FOCUS_NONE
		button.mouse_entered.connect(_show_action.bind(button))
		button.pressed.connect(_request_action.bind(String(action["id"])))
		var normal := StyleBoxFlat.new()
		normal.bg_color = Color(0.035, 0.03, 0.022, 0.72)
		normal.border_color = Color(accent.r, accent.g, accent.b, 0.9)
		normal.set_border_width_all(1)
		normal.set_corner_radius_all(int(marker_size * 0.5))
		button.add_theme_stylebox_override("normal", normal)
		var active := normal.duplicate() as StyleBoxFlat
		active.bg_color = Color(0.11, 0.075, 0.045, 0.96)
		active.border_color = accent.lightened(0.22)
		button.add_theme_stylebox_override("hover", active)
		button.add_theme_stylebox_override("pressed", active)
		button.add_theme_stylebox_override("disabled", normal)
		_action_layer.add_child(button)
		_action_buttons.append(button)
	_sync_bound_actions()


func _build_terrain() -> void:
	for child in _terrain_layer.get_children():
		child.queue_free()
	var tileset_path := String(_template["terrain_tileset"])
	if not ResourceLoader.exists(tileset_path, "Texture2D"):
		return
	var texture := load(tileset_path) as Texture2D
	var atlas := texture.get_image()
	var columns := int(ceil(_world_size.x / float(PATH_RENDER_TILE)))
	var rows := int(ceil(_world_size.y / float(PATH_RENDER_TILE)))
	var profile := BIOME_PROFILES[String(_template["biome_profile"])] as Dictionary
	var paths := _path_cells(rows, profile)
	var curved_bamboo := String(_template["biome_profile"]) == "bamboo_pass"
	var seed := int(_template["biome_seed"])
	var field := Image.create_empty(columns * PATH_RENDER_TILE, rows * PATH_RENDER_TILE,
		false, Image.FORMAT_RGBA8)
	for y in rows:
		for x in columns:
			var cell := Vector2i(x, y)
			var index := _path_tile_index(cell, paths) if paths.has(cell) and not curved_bamboo else \
				0 if posmod(x * x * 17 + y * y * 31 + x * y * 13 + seed, 11) == 0 else 1
			var source := Rect2i((index % 6) * PATH_RENDER_TILE,
				(index / 6) * PATH_RENDER_TILE, PATH_RENDER_TILE, PATH_RENDER_TILE)
			field.blit_rect(atlas, source, cell * PATH_RENDER_TILE)
	if curved_bamboo:
		_paint_curved_bamboo_road(field, atlas, rows, seed)
	var tile := TextureRect.new()
	tile.texture = ImageTexture.create_from_image(field)
	tile.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	tile.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	tile.stretch_mode = TextureRect.STRETCH_SCALE
	tile.size = _world_size
	tile.modulate = profile["tint"] as Color
	tile.set_meta("terrain_kind", "native_path_atlas")
	tile.set_meta("route_paint", "curved_native_dirt" if curved_bamboo else "cardinal_native_tiles")
	tile.set_meta("path_cell_count", paths.size())
	tile.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_terrain_layer.add_child(tile)


static func _paint_curved_bamboo_road(field: Image, atlas: Image, rows: int, seed: int) -> void:
	# All dirt pixels come from the native PixelLab atlas. Only the route mask is
	# computed here; the 64px planning waypoints and local collision stay intact.
	var spine_cells := [
		Vector2i(33, -1), Vector2i(33, 5), Vector2i(33, 7),
		Vector2i(34, 10), Vector2i(33, 13), Vector2i(33, 24),
		Vector2i(32, 27), Vector2i(33, 29), Vector2i(33, 31), Vector2i(33, rows),
	]
	var spine: Array[Vector2] = []
	for cell in spine_cells:
		spine.append(Vector2(cell * PATH_RENDER_TILE))
	_paint_road_curve(field, atlas, spine, seed)
	for branch_index in SkeletonEncounterTileCatalog.BAMBOO_BRANCHES.size():
		var branch := SkeletonEncounterTileCatalog.BAMBOO_BRANCHES[branch_index] as Array
		var cells := _branch_path_points(branch, branch_index)
		var points: Array[Vector2] = []
		for cell in cells:
			points.append(Vector2(cell * PATH_RENDER_TILE))
		_paint_road_curve(field, atlas, points, seed + branch_index * 31)
	for spur_v in PATH_SPURS["bamboo_pass"]:
		var points: Array[Vector2] = []
		for cell_v in spur_v as Array:
			var cell := cell_v as Array
			points.append(Vector2((Vector2i(int(cell[0]) * 2 + 1,
				int(cell[1]) * 2 + 1) * PATH_RENDER_TILE)))
		_paint_road_curve(field, atlas, points, seed)


static func _paint_road_curve(field: Image, atlas: Image, points: Array[Vector2], seed: int) -> void:
	for index in points.size() - 1:
		var a := points[maxi(index - 1, 0)]
		var b := points[index]
		var c := points[index + 1]
		var d := points[mini(index + 2, points.size() - 1)]
		var tangent_b := (c - a) * 0.32
		var tangent_c := (d - b) * 0.32
		var direction := (c - b).normalized()
		var lateral := Vector2(-direction.y, direction.x)
		var side := -1.0 if posmod(seed + index * 17, 2) == 0 else 1.0
		var steps := maxi(1, int(ceil(b.distance_to(c) / 3.0)))
		for step in steps + 1:
			var t := float(step) / float(steps)
			var t2 := t * t
			var t3 := t2 * t
			var center := (2.0 * t3 - 3.0 * t2 + 1.0) * b \
				+ (t3 - 2.0 * t2 + t) * tangent_b \
				+ (-2.0 * t3 + 3.0 * t2) * c \
				+ (t3 - t2) * tangent_c
			if b.distance_to(c) >= 160.0:
				center += lateral * (sin(PI * t) * sin(PI * t) * side * 9.0)
			_stamp_native_road(field, atlas, center)


static func _stamp_native_road(field: Image, atlas: Image, center: Vector2) -> void:
	const RADIUS := 5.5
	var bounds := Rect2i(Vector2i(floori(center.x - RADIUS), floori(center.y - RADIUS)),
		Vector2i(16, 16))
	for y in range(maxi(0, bounds.position.y), mini(field.get_height(), bounds.end.y)):
		for x in range(maxi(0, bounds.position.x), mini(field.get_width(), bounds.end.x)):
			if Vector2(x + 0.5, y + 0.5).distance_squared_to(center) > RADIUS * RADIUS:
				continue
			field.set_pixel(x, y, atlas.get_pixel(5 * PATH_RENDER_TILE + posmod(x, PATH_RENDER_TILE),
				2 * PATH_RENDER_TILE + posmod(y, PATH_RENDER_TILE)))


func _path_cells(rows: int, profile: Dictionary) -> Dictionary:
	var cells := {}
	var spine_x := int(profile["road_column"]) * 2 + 1
	var spine := [
		Vector2i(spine_x, -1), Vector2i(spine_x, 5), Vector2i(spine_x, 7),
		Vector2i(spine_x + 1, 10), Vector2i(spine_x, 13),
		Vector2i(spine_x, 24), Vector2i(spine_x - 1, 27),
		Vector2i(spine_x, 29), Vector2i(spine_x, 31), Vector2i(spine_x, rows),
	]
	for index in spine.size() - 1:
		_paint_path_segment(cells, spine[index], spine[index + 1])
	var biome := String(_template["biome_profile"])
	if biome in ["bamboo_pass", "temple_wood"]:
		var branches := SkeletonEncounterTileCatalog.BAMBOO_BRANCHES if biome == "bamboo_pass" \
			else SkeletonEncounterTileCatalog.TEMPLE_BRANCHES
		var spur_starts := {}
		for spur_v in PATH_SPURS[biome]:
			var start := (spur_v as Array)[0] as Array
			spur_starts[Vector2i(int(start[0]) * 2 + 1, int(start[1]) * 2 + 1)] = true
		for branch_index in branches.size():
			var points := _branch_path_points(branches[branch_index] as Array, branch_index)
			for index in points.size() - 1:
				_paint_winding_segment(cells, points[index], points[index + 1],
					int(_template["biome_seed"]) + branch_index * 32 + index * 17, spur_starts)
		for spur_v in PATH_SPURS[biome]:
			var spur := spur_v as Array
			for index in spur.size() - 1:
				var start := spur[index] as Array
				var finish := spur[index + 1] as Array
				_paint_path_segment(cells,
					Vector2i(int(start[0]) * 2 + 1, int(start[1]) * 2 + 1),
					Vector2i(int(finish[0]) * 2 + 1, int(finish[1]) * 2 + 1))
	return cells


static func _branch_path_points(branch: Array, branch_index: int) -> Array[Vector2i]:
	var points: Array[Vector2i] = []
	for cell_v in branch:
		var cell := cell_v as Array
		points.append(Vector2i(int(cell[0]) * 2 + 1, int(cell[1]) * 2 + 1))
	if branch_index == 1:
		# Both the atlas graph and the curved paint share the staggered east joins.
		points[0] += Vector2i(0, 2)
		points.insert(1, points[0] + Vector2i(4, 0))
		points.insert(2, points[1] + Vector2i(0, -2))
		points[points.size() - 1] += Vector2i(0, -2)
		points.insert(points.size() - 1, points[points.size() - 1] + Vector2i(4, 0))
		points.insert(points.size() - 2, points[points.size() - 2] + Vector2i(0, 2))
	return points


static func _paint_winding_segment(cells: Dictionary, from: Vector2i, to: Vector2i,
		seed: int, pinned: Dictionary) -> void:
	var delta := to - from
	var length := maxi(abs(delta.x), abs(delta.y))
	if length < 8 or (delta.x != 0 and delta.y != 0):
		_paint_path_segment(cells, from, to)
		return
	var direction := Vector2i(signi(delta.x), signi(delta.y))
	var lateral := Vector2i(-direction.y, direction.x)
	var side := -1 if posmod(seed, 2) == 0 else 1
	var previous := from
	for step in range(1, length + 1):
		var center := from + direction * step
		var wave := roundi(sin(TAU * float(step) / float(length))) * side
		var point := center + lateral * (0 if pinned.has(center) else wave)
		_paint_path_segment(cells, previous, point)
		previous = point


static func _paint_path_segment(cells: Dictionary, from: Vector2i, to: Vector2i) -> void:
	var cursor := from
	cells[cursor] = true
	while cursor != to:
		var delta := to - cursor
		if abs(delta.x) >= abs(delta.y) and delta.x != 0:
			cursor.x += signi(delta.x)
		else:
			cursor.y += signi(delta.y)
		cells[cursor] = true


static func _path_tile_index(cell: Vector2i, paths: Dictionary) -> int:
	var mask := 0
	if paths.has(cell + Vector2i.UP): mask |= 1
	if paths.has(cell + Vector2i.RIGHT): mask |= 2
	if paths.has(cell + Vector2i.DOWN): mask |= 4
	if paths.has(cell + Vector2i.LEFT): mask |= 8
	return PATH_TILE_BY_MASK[mask]


func _authored_route_cells() -> Dictionary:
	var cells := {}
	var biome := String(_template["biome_profile"])
	if biome not in ["bamboo_pass", "temple_wood"]:
		return cells
	var column := int((BIOME_PROFILES[biome] as Dictionary)["road_column"])
	for y in 18:
		if biome != "temple_wood" or y < 6 or y >= 12:
			cells[Vector2i(column, y)] = true
	var branches := SkeletonEncounterTileCatalog.BAMBOO_BRANCHES if biome == "bamboo_pass" \
		else SkeletonEncounterTileCatalog.TEMPLE_BRANCHES
	for branch_v in branches:
		var branch := branch_v as Array
		for index in branch.size() - 1:
			var start := branch[index] as Array
			var finish := branch[index + 1] as Array
			var from := Vector2i(int(start[0]), int(start[1]))
			var to := Vector2i(int(finish[0]), int(finish[1]))
			var step := Vector2i(signi(to.x - from.x), signi(to.y - from.y))
			var cursor := from
			while cursor != to:
				cells[cursor] = true
				cursor += step
			cells[to] = true
	return cells


func _build_biome_props() -> void:
	for child in _prop_layer.get_children():
		child.queue_free()
	var seed := int(_template["biome_seed"])
	var profile := BIOME_PROFILES[String(_template["biome_profile"])] as Dictionary
	var authored_roads := _authored_route_cells()
	var placements: Array[Dictionary] = []
	var landmark_guards: Array[Rect2] = []
	for landmark_v in profile["landmarks"] as Array:
		var landmark := landmark_v as Array
		var kind := String(landmark[0])
		var position := Vector2(landmark[1], landmark[2])
		placements.append({"kind": kind, "position": position})
		var path := String(BIOME_PROP_PATHS[kind])
		if not authored_roads.is_empty() and ResourceLoader.exists(path, "Texture2D"):
			var size := (load(path) as Texture2D).get_size()
			landmark_guards.append(Rect2(position - Vector2(24, 24), size + Vector2(48, 48)))
	var district_guard := Rect2(_district_origin - Vector2(120, 96), Vector2(928, 576))
	var activity_guards: Array[Vector2] = []
	for actor_v in _template["wilderness_actors"] as Array:
		activity_guards.append(_item_position(actor_v as Dictionary) + Vector2(16, 24))
	for action_v in _template["wilderness_actions"] as Array:
		activity_guards.append(_item_position(action_v as Dictionary))
	var road_x := float(int(profile["road_column"]) * int(_template["terrain_tile_size"]))
	for index in 12:
		var band := index % 6
		var y := 54 + band * 54 if index < 6 else 770 + band * 52
		var offset := 250 + posmod(seed + index * 43, 150)
		var x := road_x - offset if index % 2 == 0 else road_x + offset - 120
		var position := Vector2(clampf(x, 20.0, _world_size.x - 210.0), float(y))
		var center := position + Vector2(90, 90)
		if not district_guard.has_point(center) and not _near_any(center, activity_guards, 150.0) \
				and not _near_authored_road(position + Vector2(90, 145), authored_roads) \
				and not _overlaps_any_rect(Rect2(position, Vector2(192, 192)), landmark_guards):
			placements.append({"kind": String(profile["grove_kind"]), "position": position})
	for index in int(profile["grove_count"]):
		var x := 34 + posmod(seed * 7 + index * 337, 1810)
		var y := 58 + posmod(seed * 11 + index * 193, 920)
		var position := Vector2(x, y)
		var center := position + Vector2(90, 90)
		if district_guard.has_point(center) or abs(center.x - 1024.0) < 125.0 \
				or abs(center.y - 560.0) < 96.0 or _near_any(center, activity_guards, 150.0) \
				or _near_authored_road(position + Vector2(90, 145), authored_roads) \
				or _overlaps_any_rect(Rect2(position, Vector2(192, 192)), landmark_guards):
			continue
		placements.append({
			"kind": String(profile["grove_kind"]),
			"position": position,
		})
	if String(_template["biome_profile"]) == "temple_wood":
		# A few overlapping canopies turn isolated trees into woodland pockets.
		# Keep their trunks away from both route loops and activity approaches.
		var canopy_bases := placements.duplicate(true)
		for index in canopy_bases.size():
			var base := canopy_bases[index] as Dictionary
			if String(base["kind"]) != "canopy" or index % 3 != 0:
				continue
			var offset := Vector2(108, 42) if index % 2 == 0 else Vector2(-112, 38)
			var position := (base["position"] as Vector2) + offset
			var center := position + Vector2(90, 90)
			if position.x < 16.0 or position.x > _world_size.x - 208.0 \
					or position.y < 16.0 or position.y > _world_size.y - 208.0 \
					or district_guard.has_point(center) \
					or _near_any(center, activity_guards, 150.0) \
					or _near_authored_road(position + Vector2(90, 145), authored_roads) \
					or _overlaps_any_rect(Rect2(position, Vector2(192, 192)), landmark_guards):
				continue
			placements.append({"kind": "canopy", "position": position})
	placements.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return (a["position"] as Vector2).y < (b["position"] as Vector2).y)
	for index in placements.size():
		var placement := placements[index]
		var kind := String(placement["kind"])
		var path := String(BIOME_PROP_PATHS[kind])
		if not ResourceLoader.exists(path, "Texture2D"):
			continue
		var prop := TextureRect.new()
		prop.texture = load(path) as Texture2D
		prop.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		prop.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		prop.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		prop.position = placement["position"] as Vector2
		prop.size = (prop.texture as Texture2D).get_size()
		# Keep authored entrances, light and contact shadows facing the intended direction.
		prop.flip_h = false
		prop.mouse_filter = Control.MOUSE_FILTER_IGNORE
		_prop_layer.add_child(prop)
		_add_prop_blocker(kind, prop.position, prop.size)


func _build_nature() -> void:
	for child in _nature_layer.get_children():
		child.queue_free()
	var profile := BIOME_PROFILES[String(_template["biome_profile"])] as Dictionary
	var paths := _path_cells(int(ceil(_world_size.y / float(PATH_RENDER_TILE))), profile)
	var seed := int(_template["biome_seed"])
	var occupied: Array[Rect2] = []
	for animal_v in profile.get("wildlife", []) as Array:
		var animal := animal_v as Array
		var kind := String(animal[0]) if animal.size() == 3 else "hare"
		var offset := 1 if animal.size() == 3 else 0
		_place_nature(kind, Vector2(animal[offset], animal[offset + 1]), paths, occupied)
	for patch_v in profile.get("vegetable_patches", []) as Array:
		var patch := patch_v as Array
		_place_nature("vegetables", Vector2(patch[0], patch[1]), paths, occupied)
	for patch_v in profile.get("nature_patches", []) as Array:
		var patch := patch_v as Array
		_place_nature(String(patch[0]), Vector2(patch[1], patch[2]), paths, occupied)
	for patch_v in profile.get("habitat_patches", []) as Array:
		var patch := patch_v as Array
		_place_nature(String(patch[0]), Vector2(patch[1], patch[2]), paths, occupied)
	for cell_v in paths:
		var cell := cell_v as Vector2i
		var hash := posmod(cell.x * 67 + cell.y * 139 + cell.x * cell.y * 11 + seed, 997)
		if hash % 5 != 0:
			continue
		var horizontal := paths.has(cell + Vector2i.LEFT) or paths.has(cell + Vector2i.RIGHT)
		var side := -1 if hash % 2 == 0 else 1
		var offset := Vector2(0, side * 72) if horizontal else Vector2(side * 72, 0)
		var kind := "flowers" if hash % 4 == 0 else "grass"
		var center := Vector2(cell * PATH_RENDER_TILE) + Vector2(16, 16) + offset
		_place_nature(kind, center - Vector2(12, 12), paths, occupied)


func _place_nature(kind: String, position: Vector2, paths: Dictionary,
		occupied: Array[Rect2]) -> bool:
	var path := String(NATURE_TEXTURES[kind])
	if not ResourceLoader.exists(path, "Texture2D"):
		return false
	var texture := load(path) as Texture2D
	var rect := Rect2(position, texture.get_size())
	var district := Rect2(_district_origin - Vector2(20, 20), _backdrop.size + Vector2(40, 40))
	if position.x < 0.0 or position.y < 0.0 or rect.end.x > _world_size.x \
			or rect.end.y > _world_size.y or rect.intersects(district):
		return false
	for blocker in _blockers:
		if rect.grow(5.0).intersects(blocker):
			return false
	for cell_v in paths:
		var cell := cell_v as Vector2i
		if rect.grow(8.0).intersects(Rect2(Vector2(cell * PATH_RENDER_TILE),
				Vector2(PATH_RENDER_TILE, PATH_RENDER_TILE))):
			return false
	for used in occupied:
		if rect.grow(10.0).intersects(used):
			return false
	var detail := TextureRect.new()
	detail.texture = texture
	detail.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	detail.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	detail.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	detail.position = position
	detail.size = texture.get_size()
	detail.mouse_filter = Control.MOUSE_FILTER_IGNORE
	detail.set_meta("nature_kind", kind)
	_nature_layer.add_child(detail)
	occupied.append(rect)
	return true


static func _near_authored_road(point: Vector2, roads: Dictionary) -> bool:
	for cell_v in roads:
		var cell := cell_v as Vector2i
		if point.distance_to(Vector2(cell * 64) + Vector2(32, 32)) < 122.0:
			return true
	return false


static func _overlaps_any_rect(candidate: Rect2, guards: Array[Rect2]) -> bool:
	for guard in guards:
		if candidate.intersects(guard):
			return true
	return false


func _add_prop_blocker(kind: String, position: Vector2, prop_size: Vector2) -> void:
	var footprint := Rect2(position + Vector2(prop_size.x * 0.2, prop_size.y * 0.68),
		Vector2(prop_size.x * 0.6, prop_size.y * 0.25))
	if kind == "temple_shed":
		# Keep the south-facing doorway open while the roof and timber posts stay solid.
		_blockers.append(Rect2(position + Vector2(26, 20), Vector2(144, 80)))
		_blockers.append(Rect2(position + Vector2(28, 96), Vector2(52, 83)))
		_blockers.append(Rect2(position + Vector2(137, 96), Vector2(32, 83)))
		return
	if kind == "wetland_boardwalk":
		# Water on both sides is solid; the PixelLab planks through the center remain open.
		_blockers.append(Rect2(position + Vector2(8, 28), Vector2(70, 102)))
		_blockers.append(Rect2(position + Vector2(118, 28), Vector2(66, 102)))
		return
	if kind == "eastern_field":
		# The rows are closed ground, with a clear approach to the southern gate.
		_blockers.append(Rect2(position + Vector2(16, 12), Vector2(160, 136)))
		return
	if kind == "rocky_cache":
		# The cliff face blocks travel; stairs and the cache approach stay walkable.
		_blockers.append(Rect2(position + Vector2(16, 8), Vector2(160, 68)))
		return
	if kind == "pond" or kind == "farm":
		footprint = Rect2(position + Vector2(prop_size.x * 0.08, prop_size.y * 0.3),
			Vector2(prop_size.x * 0.84, prop_size.y * 0.62))
	_blockers.append(footprint)


func _item_position(item: Dictionary) -> Vector2:
	return _space_position(item, _vector(item["position"] as Array))


func _space_position(item: Dictionary, position: Vector2) -> Vector2:
	return position if String(item.get("space", "district")) == "region" else _district_origin + position


static func _near_any(point: Vector2, anchors: Array[Vector2], radius: float) -> bool:
	for anchor in anchors:
		if point.distance_to(anchor) < radius:
			return true
	return false


func _request_action(action_id: String) -> void:
	var button := _action_button(action_id)
	if button == null or button.disabled:
		_detail.text = "还够不到此处；沿道路靠近标记后再互动。"
		return
	encounter_action_requested.emit(action_id)


func _show_action(button: Button) -> void:
	var detail := "%s · %s" % [String(button.get_meta("label", "")), String(button.get_meta("detail", ""))]
	if button.disabled:
		if String(button.get_meta("kind", "")) == "scavenge" and not _scavenge_ready:
			detail += "  此地今日已搜过，或已经无物可取。"
		else:
			detail += "  靠近后可互动。"
	_detail.text = detail


func _sync_player() -> void:
	_player.position = _player_position
	_player_shadow.position = _player_position + Vector2(PLAYER_SIZE.x * 0.5, PLAYER_SIZE.y - 1.0)
	if _trail_map.visible:
		_trail_map.set_player_position(_player_position + PLAYER_SIZE * 0.5)
	_update_camera()
	_refresh_action_reach()


func _update_camera() -> void:
	var view_size := size
	if view_size.x <= 0.0 or view_size.y <= 0.0:
		view_size = Vector2(640.0, 360.0)
	var center := _player_position + PLAYER_SIZE * 0.5
	var max_offset := (_world_size - view_size).max(Vector2.ZERO)
	var offset := (center - view_size * CAMERA_ANCHOR).clamp(Vector2.ZERO, max_offset).round()
	_world_root.position = -offset


func _refresh_action_reach() -> void:
	_refresh_hostile_awareness()
	var nearest := _nearest_action()
	for button in _action_buttons:
		var close := _distance_to_button(button) <= INTERACTION_RADIUS
		var spent := String(button.get_meta("kind", "")) == "scavenge" and not _scavenge_ready
		button.disabled = not _can_act or not close or spent
		if not button.has_meta("marker_icon"):
			button.modulate = Color.WHITE if close else Color(0.68, 0.68, 0.68, 0.72)
		else:
			button.modulate = Color(0.68, 0.68, 0.68, 0.72) if spent else Color.WHITE
	if nearest == null:
		_detail.text = _hostile_warning if not _hostile_warning.is_empty() else "沿道路探索，靠近标记后互动。"
	elif nearest.disabled:
		if not _hostile_warning.is_empty():
			_detail.text = _hostile_warning
		else:
			_show_action(nearest)
	else:
		_detail.text = "E · %s" % String(nearest.get_meta("label", ""))
	if is_instance_valid(_layered_region):
		_layered_region.sync()


func _nearest_action() -> Button:
	var nearest: Button = null
	var nearest_distance := INF
	for button in _action_buttons:
		var distance := _distance_to_button(button)
		if distance < nearest_distance:
			nearest = button
			nearest_distance = distance
	return nearest


func _distance_to_button(button: Button) -> float:
	return (_player_position + PLAYER_SIZE * 0.5).distance_to(
		button.get_meta("world_position", Vector2.ZERO) as Vector2)


func _sync_bound_actions() -> void:
	for button in _action_buttons:
		var actor_name := String(button.get_meta("actor_name", ""))
		if actor_name.is_empty():
			continue
		var actor := _actors_by_name.get(actor_name, null) as TextureRect
		if actor == null:
			continue
		var position := actor.position + actor.size * Vector2(0.5, 0.72)
		button.set_meta("world_position", position)
		button.position = position - button.size * 0.5


func _refresh_hostile_awareness() -> void:
	_hostile_warning = ""
	var player_center := _player_position + PLAYER_SIZE * 0.5
	var nearest_distance := INF
	for actor_v in _actors_by_name.values():
		var actor := actor_v as TextureRect
		if String(actor.get_meta("role", "")) != "hostile":
			continue
		var distance := player_center.distance_to(actor.position + actor.size * 0.5)
		var aware := distance <= float(actor.get_meta("awareness", 0.0))
		actor.modulate = Color(1.0, 0.54, 0.42) if aware else Color(1.0, 0.82, 0.72)
		if aware and distance < nearest_distance:
			nearest_distance = distance
			_hostile_warning = "⚠ %s 察觉动静 · 靠近交战标记可先发制人" % String(actor.get_meta("actor_name", "敌人"))


func _action_button(action_id: String) -> Button:
	for button in _action_buttons:
		if String(button.get_meta("action_id", "")) == action_id:
			return button
	return null


func _position_is_walkable(position: Vector2) -> bool:
	var foot := position + Vector2(PLAYER_SIZE.x * 0.5, PLAYER_SIZE.y - 3.0)
	var bounds := Rect2(EDGE_MARGIN, _world_size - EDGE_MARGIN * 2.0)
	if not bounds.has_point(foot):
		return false
	for blocker in _blockers:
		if blocker.has_point(foot):
			return false
	return true


static func _vector(value: Array) -> Vector2:
	return Vector2(float(value[0]), float(value[1]))


static func _action_glyph(kind: String) -> String:
	match kind:
		"battle": return "⚔"
		"scavenge": return "◆"
		_: return "◇"


static func _action_marker(action: Dictionary) -> String:
	if String(action.get("space", "district")) != "region":
		return ""
	match String(action.get("id", "")):
		"trail_clue": return "clue"
		"hidden_cache": return "cache"
	match String(action.get("kind", "")):
		"scavenge": return "forage"
		"battle": return "danger"
	return ""
