extends Control
## R10-06 isolated macro-map projection and renderer.
##
## The panel receives only four-field display rows. Coordinates place nodes and reveal visual
## edges; only caller-supplied neighbor_ids grant an action. It never loads content or state.

signal move_requested(tile_id: String)
signal action_highlighted(tile_id: String)
signal submap_entered(cell: Vector2i)

const PANEL_W: int = 628
const PANEL_H: int = 356
const NODE_W: int = 68
const NODE_H: int = 28
const ORIGIN_X: int = 194
const ORIGIN_Y: int = 42
const STEP_X: int = 78
const STEP_Y: int = 40
const TILE_COUNT: int = 7
const GRID_WIDTH: int = 20
const GRID_HEIGHT: int = 20
const CAMERA_MIN_ZOOM: float = 1.0
const CAMERA_MAX_ZOOM: float = 3.0
const CAMERA_ZOOM_STEP: float = 0.16
const CONTROLLER_PAN_STEP: float = 18.0
const CONTROLLER_DEADZONE: float = 0.35
const REGION_ZOOM_THRESHOLD: float = 1.64
const DETAIL_ZOOM_THRESHOLD: float = 2.36
const QINGHE_REGION_ZOOM: float = 1.80
const QINGHE_REGION_CENTER := Vector2i(52, 21)
const REGION_CELL_SPAN := Vector2i(9, 7)
## Camera origin and half extents for the full rectangular world canvas. The legacy
## names stay public because screenshot tooling and tests use them as presentation anchors.
const GLOBE_CENTER := Vector2(314.0, 178.0)
const GLOBE_RADII := Vector2(314.0, 178.0)
## Exact flat-top hex pitch: width equals the column stride and height is 4/3 of the
## row stride. Adjacent cells therefore share one edge instead of drawing over it.
const DUMMY_CELL_SIZE := Vector2(8.1, 7.466667)
const DUMMY_COLUMNS: int = 77
const DUMMY_ROWS: int = 62
const CHINA_CONCEPT_ART: Texture2D = preload(
	"res://labs/skeleton_lab/assets/world_map/china_concept_v8_688x384.png")
const METROPOLITAN_MARKER: Texture2D = preload(
	"res://assets/ui/world_map/markers/metropolitan.png")
const IMPORTANT_SITE_MARKER: Texture2D = preload(
	"res://assets/ui/world_map/markers/important_site.png")
const QINGHE_ATOMIC_CELLS := {
	"tile.qinghe.town": Vector2i(52, 21),
	"tile.qinghe.bamboo_road": Vector2i(44, 21),
	"tile.qinghe.ruined_temple": Vector2i(60, 21),
	"tile.qinghe.blackwind_foothill": Vector2i(66, 15),
	"tile.qinghe.stone_buddha_cliff": Vector2i(60, 14),
	"tile.qinghe.abandoned_escort": Vector2i(44, 28),
	"tile.qinghe.mass_grave": Vector2i(52, 31),
}
const METROPOLITAN_TILE_IDS: PackedStringArray = [
	"tile.qinghe.town", "tile.qinghe.stone_buddha_cliff",
]
## Canonical world coordinates select the curated geographic cell. Keeping this lookup keyed by
## coordinates preserves the existing runtime contract: swapping two tile coordinates also swaps
## their rendered positions and rewires their visible edges.
const QINGHE_ATOMIC_BY_COORD := {
	Vector2i(5, 5): Vector2i(52, 21),
	Vector2i(6, 5): Vector2i(44, 21),
	Vector2i(7, 5): Vector2i(60, 21),
	Vector2i(8, 5): Vector2i(66, 15),
	Vector2i(7, 4): Vector2i(60, 14),
	Vector2i(6, 6): Vector2i(44, 28),
	Vector2i(6, 7): Vector2i(52, 31),
}

const INPUT_KEYS: PackedStringArray = [
	"current_tile_id", "movement_enabled", "neighbor_ids", "tiles",
]
const TILE_KEYS: PackedStringArray = [
	"coords", "display_name", "tile_id", "visibility",
]
const VISIBILITIES: PackedStringArray = ["unknown", "rough", "known", "insight"]
const UNKNOWN_TITLE: String = "?"

@onready var _canvas: Control = %Canvas
@onready var _backdrop: TextureRect = %Backdrop
@onready var _avatar: Control = %Avatar
@onready var _you_are_here: Label = %YouAreHere
@onready var _caravan_preview: Control = %CaravanPreview
@onready var _zoom_in: Button = %ZoomIn
@onready var _zoom_out: Button = %ZoomOut
@onready var _reset_view: Button = %ResetView
@onready var _region_focus: Button = %RegionFocus
@onready var _title_world: Label = %TitleWorld
@onready var _title_region: Label = %TitleRegion
@onready var _title_detail: Label = %TitleDetail
@onready var _tile_dive: Control = %TileDive

var _model: Dictionary = {}
var _buttons: Dictionary = {}
var _enabled_by_id: Dictionary = {}
var _descriptions_by_id: Dictionary = {}
var _vignette_profile: Dictionary = {}
var _caravan_route: Dictionary = {}
var _camera_zoom: float = 1.0
var _camera_offset := Vector2.ZERO
var _dragging: bool = false
var _drag_origin := Vector2.ZERO
var _drag_distance: float = 0.0
var _selected_atomic_cell := Vector2i(-1, -1)


## Pure safe-row projection. Empty output means validation failed and a push_error was emitted.
static func project(input: Dictionary) -> Dictionary:
	if not _has_exact_keys(input, INPUT_KEYS, "map input"):
		return {}
	var tiles_v: Variant = input.get("tiles", null)
	var current_v: Variant = input.get("current_tile_id", null)
	var neighbors_v: Variant = input.get("neighbor_ids", null)
	var movement_v: Variant = input.get("movement_enabled", null)
	if typeof(tiles_v) != TYPE_ARRAY or (tiles_v as Array).size() != TILE_COUNT:
		push_error("WorldMapPanel.project: tiles must be an Array of exactly 7 rows")
		return {}
	if typeof(current_v) != TYPE_STRING or (current_v as String).is_empty():
		push_error("WorldMapPanel.project: current_tile_id must be a non-empty String")
		return {}
	if typeof(neighbors_v) != TYPE_ARRAY:
		push_error("WorldMapPanel.project: neighbor_ids must be an Array")
		return {}
	if typeof(movement_v) != TYPE_BOOL:
		push_error("WorldMapPanel.project: movement_enabled must be bool")
		return {}

	var rows: Array = []
	var rows_by_id: Dictionary = {}
	var coords_seen: Dictionary = {}
	var min_x: int = GRID_WIDTH
	var min_y: int = GRID_HEIGHT
	var max_x: int = -1
	var max_y: int = -1
	for row_v in tiles_v as Array:
		if typeof(row_v) != TYPE_DICTIONARY:
			push_error("WorldMapPanel.project: every tile row must be a Dictionary")
			return {}
		var row := row_v as Dictionary
		if not _has_exact_keys(row, TILE_KEYS, "tile row"):
			return {}
		var id_v: Variant = row.get("tile_id", null)
		var name_v: Variant = row.get("display_name", null)
		var coords_v: Variant = row.get("coords", null)
		var visibility_v: Variant = row.get("visibility", null)
		if typeof(id_v) != TYPE_STRING or (id_v as String).is_empty():
			push_error("WorldMapPanel.project: tile_id must be a non-empty String")
			return {}
		if rows_by_id.has(id_v):
			push_error("WorldMapPanel.project: duplicate tile_id '%s'" % [id_v])
			return {}
		if typeof(name_v) != TYPE_STRING or (name_v as String).is_empty():
			push_error("WorldMapPanel.project: display_name must be a non-empty String")
			return {}
		if typeof(coords_v) != TYPE_ARRAY or (coords_v as Array).size() != 2:
			push_error("WorldMapPanel.project: coords must be [int,int]")
			return {}
		var coords := coords_v as Array
		if typeof(coords[0]) != TYPE_INT or typeof(coords[1]) != TYPE_INT:
			push_error("WorldMapPanel.project: coords must be [int,int]")
			return {}
		var x: int = int(coords[0])
		var y: int = int(coords[1])
		if x < 0 or x >= GRID_WIDTH or y < 0 or y >= GRID_HEIGHT:
			push_error("WorldMapPanel.project: coords are outside the 20x20 world grid")
			return {}
		var coord_key := "%d,%d" % [x, y]
		if coords_seen.has(coord_key):
			push_error("WorldMapPanel.project: duplicate coords %s" % [coord_key])
			return {}
		if typeof(visibility_v) != TYPE_STRING or not VISIBILITIES.has(visibility_v):
			push_error("WorldMapPanel.project: invalid visibility '%s'" % [visibility_v])
			return {}
		var safe_row := {
			"tile_id": String(id_v),
			"display_name": String(name_v),
			"coords": [x, y],
			"visibility": String(visibility_v),
		}
		rows.append(safe_row)
		rows_by_id[String(id_v)] = safe_row
		coords_seen[coord_key] = true
		min_x = mini(min_x, x)
		min_y = mini(min_y, y)
		max_x = maxi(max_x, x)
		max_y = maxi(max_y, y)

	var current_id := String(current_v)
	if not rows_by_id.has(current_id):
		push_error("WorldMapPanel.project: current_tile_id is not present in tiles")
		return {}
	var neighbor_ids: Array = []
	var neighbor_set: Dictionary = {}
	for neighbor_v in neighbors_v as Array:
		if typeof(neighbor_v) != TYPE_STRING or (neighbor_v as String).is_empty():
			push_error("WorldMapPanel.project: neighbor_ids entries must be non-empty Strings")
			return {}
		var neighbor_id := String(neighbor_v)
		if neighbor_id == current_id:
			push_error("WorldMapPanel.project: current tile cannot be its own neighbor")
			return {}
		if not rows_by_id.has(neighbor_id):
			push_error("WorldMapPanel.project: neighbor_id '%s' is not present in tiles" % [neighbor_id])
			return {}
		if neighbor_set.has(neighbor_id):
			push_error("WorldMapPanel.project: duplicate neighbor_id '%s'" % [neighbor_id])
			return {}
		neighbor_ids.append(neighbor_id)
		neighbor_set[neighbor_id] = true

	rows.sort_custom(_row_less)
	var nodes: Array = []
	var node_by_id: Dictionary = {}
	var edge_revealed: Dictionary = {}
	for row in rows:
		var id: String = String(row["tile_id"])
		var coords: Array = row["coords"]
		var visibility: String = String(row["visibility"])
		var is_current: bool = id == current_id
		var reachable: bool = neighbor_set.has(id)
		var named: bool = is_current or visibility != "unknown"
		var revealed: bool = is_current or reachable or visibility != "unknown"
		var col: int = int(coords[0]) - min_x
		var line: int = int(coords[1]) - min_y
		var runtime_coords := Vector2i(int(coords[0]), int(coords[1]))
		var atomic_cell: Vector2i = QINGHE_ATOMIC_BY_COORD.get(
			runtime_coords, Vector2i(col, line))
		var geo_center := presentation_cell_world_center(atomic_cell.x, atomic_cell.y)
		var rect := [roundi(geo_center.x - NODE_W * 0.5),
			roundi(geo_center.y - NODE_H * 0.5), NODE_W, NODE_H]
		var node := {
			"atomic_cell": [atomic_cell.x, atomic_cell.y],
			"tile_id": id,
			"slot": [col, line],
			"rect": rect,
			"title_text": String(row["display_name"]) if named else UNKNOWN_TITLE,
			"visibility_text": String(SkeletonBattleLog.VISIBILITY_TEXT[visibility]),
			"current": is_current,
			"reachable": reachable,
			"enabled": reachable and bool(movement_v),
			"redacted": not named,
		}
		nodes.append(node)
		node_by_id[id] = node
		edge_revealed[id] = revealed

	var edges: Array = []
	for i in rows.size():
		var a: Dictionary = rows[i]
		var ac: Array = a["coords"]
		for j in range(i + 1, rows.size()):
			var b: Dictionary = rows[j]
			var bc: Array = b["coords"]
			if absi(int(ac[0]) - int(bc[0])) + absi(int(ac[1]) - int(bc[1])) != 1:
				continue
			var aid: String = String(a["tile_id"])
			var bid: String = String(b["tile_id"])
			if not bool(edge_revealed[aid]) or not bool(edge_revealed[bid]):
				continue
			edges.append([aid, bid] if aid < bid else [bid, aid])
	edges.sort_custom(_edge_less)

	var focus_order: Array = []
	if bool(movement_v):
		focus_order.assign(neighbor_ids)
	return {
		"bounds": [min_x, min_y, max_x, max_y],
		"nodes": nodes,
		"edges": edges,
		"focus_order": focus_order,
	}


## Stores and renders one projection. It never grabs focus unless it is restoring focus already inside the panel.
func enter(input: Dictionary) -> bool:
	var previous_focus := focused_tile_id()
	_descriptions_by_id.clear()
	_clear_caravan_preview()
	var projected := project(input)
	if projected.is_empty():
		_model = {}
		if is_node_ready():
			_render("")
		return false
	_model = projected
	if is_node_ready():
		_render(previous_focus)
	return true


func clear() -> void:
	_model = {}
	_descriptions_by_id.clear()
	_clear_caravan_preview()
	if is_node_ready():
		_render("")


## Binds art only to the current TileVignetteContext. Hovered destinations never swap it.
func set_vignette(context: Dictionary) -> bool:
	if context.is_empty():
		_vignette_profile = {}
		_apply_vignette()
		return true
	var projected: Variant = SkeletonTileVignettePresenter.project(context)
	if projected == null:
		_vignette_profile = {}
		_apply_vignette()
		return false
	_vignette_profile = (projected as Dictionary).duplicate(true)
	_apply_vignette()
	return true


func _ready() -> void:
	custom_minimum_size = Vector2(PANEL_W, PANEL_H)
	_zoom_in.pressed.connect(zoom_in)
	_zoom_out.pressed.connect(zoom_out)
	_reset_view.pressed.connect(reset_camera)
	_region_focus.pressed.connect(focus_qinghe_region)
	_tile_dive.connect("closed", _on_tile_dive_closed)
	_apply_vignette()
	_render("")
	_update_camera_controls()


func camera_state() -> Dictionary:
	return {"zoom": _camera_zoom, "offset": _camera_offset}


func view_lod() -> String:
	if _camera_zoom >= DETAIL_ZOOM_THRESHOLD:
		return "detail"
	if _camera_zoom >= REGION_ZOOM_THRESHOLD:
		return "region"
	return "world"


## Centers the authored starting region without changing scene, model, or topology. The result is
## still the same continuous world grid; only its presentation camera and detail level change.
func focus_qinghe_region() -> void:
	_camera_zoom = QINGHE_REGION_ZOOM
	var center := presentation_cell_world_center(QINGHE_REGION_CENTER.x, QINGHE_REGION_CENTER.y)
	_camera_offset = -(center - GLOBE_CENTER) * _camera_zoom
	_clamp_camera()
	_apply_camera()


func reset_camera() -> void:
	_camera_zoom = 1.0
	_camera_offset = Vector2.ZERO
	_apply_camera()


func zoom_in() -> void:
	_set_camera_zoom(_camera_zoom + CAMERA_ZOOM_STEP, GLOBE_CENTER)


func zoom_out() -> void:
	_set_camera_zoom(_camera_zoom - CAMERA_ZOOM_STEP, GLOBE_CENTER)


func pan_camera(delta: Vector2) -> void:
	_camera_offset += delta
	_clamp_camera()
	_apply_camera()


## Controller camera surface. The right stick moves the view, shoulder buttons zoom, and
## clicking the right stick restores the whole-world view. It only calls the same transient
## camera methods as pointer controls and never touches the projected model.
func handle_controller_input(event: InputEvent) -> bool:
	if event is InputEventJoypadButton:
		var button := event as InputEventJoypadButton
		if not button.pressed:
			return false
		match button.button_index:
			JOY_BUTTON_LEFT_SHOULDER:
				zoom_out()
				return true
			JOY_BUTTON_RIGHT_SHOULDER:
				zoom_in()
				return true
			JOY_BUTTON_RIGHT_STICK:
				reset_camera()
				return true
	if event is InputEventJoypadMotion:
		var motion := event as InputEventJoypadMotion
		if absf(motion.axis_value) < CONTROLLER_DEADZONE:
			return false
		if motion.axis == JOY_AXIS_RIGHT_X:
			pan_camera(Vector2(-motion.axis_value * CONTROLLER_PAN_STEP, 0.0))
			return true
		if motion.axis == JOY_AXIS_RIGHT_Y:
			pan_camera(Vector2(0.0, -motion.axis_value * CONTROLLER_PAN_STEP))
			return true
	return false


func _unhandled_input(event: InputEvent) -> void:
	if not is_visible_in_tree() or _tile_dive.visible:
		return
	if handle_controller_input(event):
		get_viewport().set_input_as_handled()


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		var mouse := event as InputEventMouseButton
		if mouse.button_index == MOUSE_BUTTON_WHEEL_UP and mouse.pressed:
			_set_camera_zoom(_camera_zoom + CAMERA_ZOOM_STEP, mouse.position)
			accept_event()
		elif mouse.button_index == MOUSE_BUTTON_WHEEL_DOWN and mouse.pressed:
			_set_camera_zoom(_camera_zoom - CAMERA_ZOOM_STEP, mouse.position)
			accept_event()
		elif mouse.button_index == MOUSE_BUTTON_LEFT or mouse.button_index == MOUSE_BUTTON_MIDDLE:
			if mouse.pressed and mouse.button_index == MOUSE_BUTTON_LEFT and mouse.double_click:
				var dive_cell := atomic_cell_at_screen(mouse.position)
				if dive_cell.x >= 0:
					enter_atomic_tile(dive_cell)
				accept_event()
				return
			_dragging = mouse.pressed
			_drag_origin = mouse.position
			if mouse.pressed:
				_drag_distance = 0.0
			elif _drag_distance < 4.0 and mouse.button_index == MOUSE_BUTTON_LEFT:
				_selected_atomic_cell = atomic_cell_at_screen(mouse.position)
				queue_redraw()
			accept_event()
	elif event is InputEventMouseMotion and _dragging:
		var motion := event as InputEventMouseMotion
		var drag_delta := motion.position - _drag_origin
		_drag_distance += drag_delta.length()
		pan_camera(drag_delta)
		_drag_origin = motion.position
		accept_event()
	elif event is InputEventScreenDrag:
		pan_camera((event as InputEventScreenDrag).relative)
		accept_event()


func _set_camera_zoom(value: float, anchor: Vector2) -> void:
	var previous := _camera_zoom
	_camera_zoom = clampf(value, CAMERA_MIN_ZOOM, CAMERA_MAX_ZOOM)
	if is_equal_approx(previous, _camera_zoom):
		return
	var world_anchor := (anchor - GLOBE_CENTER - _camera_offset) / previous + GLOBE_CENTER
	_camera_offset = anchor - GLOBE_CENTER - (world_anchor - GLOBE_CENTER) * _camera_zoom
	_clamp_camera()
	_apply_camera()


func _clamp_camera() -> void:
	var limit := Vector2(PANEL_W * 0.34, PANEL_H * 0.34) * maxf(_camera_zoom - 1.0, 0.0)
	_camera_offset.x = clampf(_camera_offset.x, -limit.x, limit.x)
	_camera_offset.y = clampf(_camera_offset.y, -limit.y, limit.y)


func _world_to_screen(point: Vector2) -> Vector2:
	return GLOBE_CENTER + (point - GLOBE_CENTER) * _camera_zoom + _camera_offset


func _screen_rect(rect_values: Array) -> Array:
	var world := Rect2(float(rect_values[0]), float(rect_values[1]),
		float(rect_values[2]), float(rect_values[3]))
	var center := _world_to_screen(world.get_center())
	return [roundi(center.x - NODE_W * 0.5), roundi(center.y - NODE_H * 0.5), NODE_W, NODE_H]


func _apply_camera() -> void:
	for node_v in _model.get("nodes", []):
		var node := node_v as Dictionary
		var button_v: Variant = _buttons.get(String(node["tile_id"]), null)
		if button_v is Button:
			var rect := _screen_rect(node["rect"] as Array)
			(button_v as Button).position = Vector2(float(rect[0]), float(rect[1]))
	_place_avatar_on_current()
	if not _caravan_route.is_empty():
		_prepare_caravan_preview(String(_caravan_route.get("tile_id", "")))
	_assign_directional_focus()
	_update_camera_controls()
	queue_redraw()


func _update_camera_controls() -> void:
	if not is_node_ready():
		return
	_zoom_in.disabled = _camera_zoom >= CAMERA_MAX_ZOOM
	_zoom_out.disabled = _camera_zoom <= CAMERA_MIN_ZOOM
	var lod := view_lod()
	_title_world.visible = lod == "world"
	_title_region.visible = lod == "region"
	_title_detail.visible = lod == "detail"


func _apply_vignette() -> void:
	if not is_node_ready():
		return
	var path := String(_vignette_profile.get("backdrop", ""))
	if not path.is_empty() and ResourceLoader.exists(path, "Texture2D"):
		_backdrop.texture = load(path) as Texture2D
		_backdrop.visible = true
	else:
		_backdrop.texture = null
		_backdrop.visible = false
	var accent := Color(String(_vignette_profile.get("accent", "7d8791")))
	_avatar.call("configure", String(_vignette_profile.get("avatar_condition", "ready")), accent)
	_you_are_here.modulate = accent.lightened(0.35)
	_place_avatar_on_current()


## The avatar is a transient marker attached to the already projected `current` node. It does not add a
## local coordinate, route, or save field. Highlighting another destination therefore never moves it.
func _place_avatar_on_current() -> void:
	if not is_node_ready() or _model.is_empty():
		_avatar.visible = false
		_you_are_here.visible = false
		return
	for node_v in _model["nodes"]:
		var node := node_v as Dictionary
		if not bool(node["current"]):
			continue
		var rect := _screen_rect(node["rect"] as Array)
		var center_x: float = float(rect[0]) + float(rect[2]) / 2.0
		var marker_size := Vector2(_avatar.size.x + 1.0 + _you_are_here.size.x,
			maxf(_avatar.size.y, _you_are_here.size.y))
		var marker_x: float = clampf(center_x - _avatar.size.x / 2.0,
			0.0, PANEL_W - marker_size.x)
		var above_y: float = float(rect[1]) - marker_size.y - 1.0
		var below_y: float = float(rect[1]) + float(rect[3]) + 1.0
		var avatar_y: float = above_y
		if not _marker_position_is_clear(Vector2(marker_x, above_y), marker_size, String(node["tile_id"])):
			avatar_y = below_y
		_avatar.position = Vector2(marker_x, avatar_y)
		_you_are_here.position = Vector2(
			marker_x + _avatar.size.x + 1.0,
			avatar_y + 2.0)
		_avatar.visible = true
		_you_are_here.visible = true
		return
	_avatar.visible = false
	_you_are_here.visible = false


func _marker_position_is_clear(position: Vector2, size: Vector2, current_id: String) -> bool:
	var marker := Rect2(position, size)
	if marker.position.y < 0.0 or marker.end.y > PANEL_H:
		return false
	for node_v in _model["nodes"]:
		var node := node_v as Dictionary
		if String(node["tile_id"]) == current_id:
			continue
		var rect := _screen_rect(node["rect"] as Array)
		if marker.intersects(Rect2(float(rect[0]), float(rect[1]), float(rect[2]), float(rect[3]))):
			return false
	return true


func _draw() -> void:
	if _model.is_empty():
		return
	_draw_planet_surface()
	_draw_dummy_world()
	var nodes_by_id: Dictionary = {}
	for node_v in _model["nodes"]:
		var node := node_v as Dictionary
		nodes_by_id[String(node["tile_id"])] = node
		_draw_terrain_field(node)
		_draw_world_marker(node)
	for edge_v in _model["edges"]:
		var edge := edge_v as Array
		var a: Dictionary = nodes_by_id[String(edge[0])]
		var b: Dictionary = nodes_by_id[String(edge[1])]
		_draw_ink_route(route_points(_screen_rect(a["rect"] as Array),
			_screen_rect(b["rect"] as Array)))


## The world atlas fills the playfield. Camera movement happens inside this single
## continuous rectangular surface, without a decorative globe or oval viewport.
## It owns no ids, routes, visibility, state, save data, or simulation entropy.
func _draw_planet_surface() -> void:
	draw_rect(Rect2(Vector2.ZERO, Vector2(PANEL_W, PANEL_H)), Color(0.055, 0.095, 0.11, 1.0))
	_draw_china_concept()


## Samples one continuous, north-up China atlas through the presentation camera.
## The source is presentation-only and contains no ids, routes, or hidden world facts.
func _draw_china_concept() -> void:
	var source_size := CHINA_CONCEPT_ART.get_size()
	var map_origin := GLOBE_CENTER - GLOBE_RADII
	var destination := Rect2(Vector2.ZERO, Vector2(PANEL_W, PANEL_H))
	var world_left := GLOBE_CENTER + \
		(destination.position - GLOBE_CENTER - _camera_offset) / _camera_zoom
	var world_right := GLOBE_CENTER + \
		(destination.end - GLOBE_CENTER - _camera_offset) / _camera_zoom
	var source := Rect2(
		Vector2((world_left.x - map_origin.x) / (GLOBE_RADII.x * 2.0) * source_size.x,
			(world_left.y - map_origin.y) / (GLOBE_RADII.y * 2.0) * source_size.y),
		Vector2((world_right.x - world_left.x) / (GLOBE_RADII.x * 2.0) * source_size.x,
			(world_right.y - world_left.y) / (GLOBE_RADII.y * 2.0) * source_size.y))
	draw_texture_rect_region(CHINA_CONCEPT_ART, destination, source, Color.WHITE)


## A fine cartographic lattice over the continuous atlas. Every cell is backed by the same
## deterministic submap generator used by tile dive; 9 by 7 cell groups provide a regional
## reading while staying in one world camera. None of this grants an action or changes topology.
func _draw_dummy_world() -> void:
	var lod := view_lod()
	for row in DUMMY_ROWS:
		for col in DUMMY_COLUMNS:
			var world_center := presentation_cell_world_center(col, row)
			var center := _world_to_screen(world_center)
			if not Rect2(-DUMMY_CELL_SIZE, Vector2(PANEL_W, PANEL_H) \
					+ DUMMY_CELL_SIZE * 2.0).has_point(center):
				continue
			var size := DUMMY_CELL_SIZE * _camera_zoom
			var area := Rect2(center - size * 0.5, size)
			var points := _hex_points(area)
			var profile: Dictionary = {}
			if lod != "world":
				profile = SkeletonWorldTileGenerator.profile(Vector2i(col, row))
				var fill := _biome_detail_tint(String(profile.get("biome", "plain")))
				fill.a = 0.055 if lod == "region" else 0.10
				draw_colored_polygon(points, fill)
			var border_alpha := 0.13
			if lod == "region":
				border_alpha = 0.22
			elif lod == "detail":
				border_alpha = 0.34
			_draw_hex_grid_edges(points, row, col, lod, border_alpha)
			if lod == "detail":
				_draw_atomic_detail(center, size, profile)
			if _selected_atomic_cell == Vector2i(col, row):
				draw_polyline(PackedVector2Array(Array(points) + [points[0]]),
					Color("ffd27a"), 2.0, false)


static func region_for_cell(cell: Vector2i) -> Vector2i:
	return Vector2i(cell.x / REGION_CELL_SPAN.x, cell.y / REGION_CELL_SPAN.y)


## The grid owns only the east and south edges of each pointy-top hex. Neighbours no
## longer repaint the same boundary, which keeps the line weight uniform at every zoom.
func _draw_hex_grid_edges(points: PackedVector2Array, row: int, col: int,
		lod: String, alpha: float) -> void:
	var color := Color(0.18, 0.14, 0.09, alpha)
	var regional := lod != "world"
	var east_width := 1.5 if regional and (col + 1) % REGION_CELL_SPAN.x == 0 else 1.0
	var south_width := 1.5 if regional and (row + 1) % REGION_CELL_SPAN.y == 0 else 1.0
	draw_line(points[1], points[2], color, east_width, false)
	draw_line(points[2], points[3], color, south_width, false)
	draw_line(points[3], points[4], color, south_width, false)
	if row == 0:
		draw_line(points[5], points[0], color, 1.0, false)
		draw_line(points[0], points[1], color, 1.0, false)
	if col == 0:
		draw_line(points[4], points[5], color, 1.0, false)


static func _biome_detail_tint(biome: String) -> Color:
	match biome:
		"sea", "lake": return Color("315c68")
		"mountain", "highland": return Color("6d6653")
		"forest": return Color("3f694b")
		"wetland", "riverland": return Color("49736a")
		"desert", "steppe": return Color("9a7844")
		_: return Color("78845a")


## Close zoom exposes a legible summary of each generated submap: the shared road axis,
## waterways, settlement mass, and a deterministic landmark speck. Full contents remain in dive.
func _draw_atomic_detail(center: Vector2, size: Vector2, profile: Dictionary) -> void:
	var signature := int(profile.get("signature", 0))
	var half := size * Vector2(0.34, 0.28)
	var horizontal := signature % 2 == 0
	var road_start := center + (Vector2(-half.x, 0) if horizontal else Vector2(0, -half.y))
	var road_end := center + (Vector2(half.x, 0) if horizontal else Vector2(0, half.y))
	draw_line(road_start, road_end, Color(0.83, 0.70, 0.44, 0.58), 1.0, false)
	if String(profile.get("biome", "")) in ["sea", "lake", "wetland", "riverland"]:
		draw_line(center + Vector2(-half.x, -half.y * 0.45),
			center + Vector2(half.x, half.y * 0.45), Color(0.25, 0.61, 0.69, 0.72), 1.0, false)
	var buildings := mini(int(profile.get("building_count", 0)), 3)
	for index in buildings:
		var shift := Vector2(float(index - 1) * 2.1, -2.0 + float((signature + index) % 3))
		draw_rect(Rect2(center + shift - Vector2.ONE, Vector2(2, 2)),
			Color(0.24, 0.15, 0.10, 0.78))
	if signature % 11 == 0:
		draw_circle(center + Vector2(2.5, 2.0), 0.9, Color(0.92, 0.76, 0.37, 0.90))


static func _ellipse_points(center: Vector2, radii: Vector2) -> PackedVector2Array:
	var points := PackedVector2Array()
	for index in 72:
		var angle := TAU * float(index) / 72.0
		points.append(center + Vector2(cos(angle) * radii.x, sin(angle) * radii.y))
	return points


static func presentation_cell_world_center(col: int, row: int) -> Vector2:
	return Vector2(-2.0 + col * 8.1 + (4.05 if row % 2 == 1 else 0.0),
		10.0 + row * 5.6)


func atomic_cell_at_screen(screen_point: Vector2) -> Vector2i:
	var world_point := GLOBE_CENTER + \
		(screen_point - GLOBE_CENTER - _camera_offset) / _camera_zoom
	var row := roundi((world_point.y - 10.0) / 5.6)
	if row < 0 or row >= DUMMY_ROWS:
		return Vector2i(-1, -1)
	var row_offset := 4.05 if row % 2 == 1 else 0.0
	var col := roundi((world_point.x + 2.0 - row_offset) / 8.1)
	if col < 0 or col >= DUMMY_COLUMNS:
		return Vector2i(-1, -1)
	if not Rect2(Vector2.ZERO, Vector2(PANEL_W, PANEL_H)).has_point(screen_point):
		return Vector2i(-1, -1)
	return Vector2i(col, row)


func enter_atomic_tile(cell: Vector2i) -> bool:
	if cell.x < 0 or cell.y < 0 or cell.x >= DUMMY_COLUMNS or cell.y >= DUMMY_ROWS:
		return false
	_selected_atomic_cell = cell
	if not bool(_tile_dive.call("present", cell)):
		return false
	submap_entered.emit(cell)
	return true


func _on_tile_dive_closed() -> void:
	queue_redraw()


func _draw_globe_shading() -> void:
	draw_colored_polygon(_ellipse_points(GLOBE_CENTER + Vector2(112, 12),
		Vector2(170, 108)), Color(0.01, 0.025, 0.03, 0.18))
	var rim := _ellipse_points(GLOBE_CENTER, GLOBE_RADII - Vector2(2, 2))
	draw_polyline(PackedVector2Array(Array(rim) + [rim[0]]),
		Color(0.82, 0.91, 0.76, 0.16), 2.0, false)


static func route_midpoint(points: PackedVector2Array) -> Vector2:
	if points.size() < 2:
		return Vector2.ZERO
	var total := 0.0
	for index in range(points.size() - 1):
		total += points[index].distance_to(points[index + 1])
	if total <= 0.0:
		return points[0]
	var remaining := total * 0.5
	for index in range(points.size() - 1):
		var start := points[index]
		var finish := points[index + 1]
		var length := start.distance_to(finish)
		if remaining <= length:
			return start.lerp(finish, remaining / length)
		remaining -= length
	return points[points.size() - 1]


## Which field a node stands on, as a pure function so the redaction rule is testable
## rather than buried in a draw call (same shape as `_node_icon`). Unexplored always
## returns the one haze; so does an unregistered tile, which is why forgetting to
## register a new tile is a cosmetic miss and never a leak.
static func terrain_tint(tile_id: String, redacted: bool) -> Color:
	if redacted:
		return MAP_FOG_TINT
	return MAP_TERRAIN_TINT.get(tile_id, MAP_FOG_TINT)


## Ground art is sampled through the same atomic cells and camera as the surrounding atlas.
## There is no separate landmark plate: each location occupies a 5 by 5 cell footprint.
func _draw_terrain_field(node: Dictionary) -> void:
	if bool(node["redacted"]):
		return
	var art := terrain_art(String(node["tile_id"]), false)
	if art == null:
		return
	var anchor: Array = node["atomic_cell"]
	var origin := presentation_cell_world_center(int(anchor[0]), int(anchor[1]))
	var radius := 3 if METROPOLITAN_TILE_IDS.has(String(node["tile_id"])) else 2
	var field_size := Vector2((radius * 2 + 1) * 8.1, (radius * 2 + 1) * 5.6)
	for dy in range(-radius, radius + 1):
		for dx in range(-radius, radius + 1):
			var ground := presentation_cell_world_center(int(anchor[0]) + dx, int(anchor[1]) + dy)
			var center := _world_to_screen(ground)
			if not Rect2(-DUMMY_CELL_SIZE, Vector2(PANEL_W, PANEL_H) \
					+ DUMMY_CELL_SIZE * 2.0).has_point(center):
				continue
			var area := Rect2(center - DUMMY_CELL_SIZE * _camera_zoom * 0.5,
				DUMMY_CELL_SIZE * _camera_zoom)
			var points := _hex_points(area)
			var uvs := PackedVector2Array()
			for point in points:
				var local := (point - center) / _camera_zoom + ground - origin
				uvs.append(Vector2(clampf(local.x / field_size.x + 0.5, 0, 1),
					clampf(local.y / field_size.y + 0.5, 0, 1)))
			var opacity := 0.48 if maxi(absi(dx), absi(dy)) == radius else 1.0
			draw_polygon(points, PackedColorArray([Color(1, 1, 1, opacity)]), uvs, art)
			if bool(node["current"]) and dx == 0 and dy == 0:
				draw_polyline(PackedVector2Array(Array(points) + [points[0]]),
					Color("f2d085"), 1.0, false)


## Known metropolitan and site markers remain visible at every LOD. The Qinghe
## metropolis sits over its 7x7 city field; the surrounding authored places keep
## their 5x5 satellite skirts, so region structure reads before labels do.
func _draw_world_marker(node: Dictionary) -> void:
	if bool(node.get("redacted", true)):
		return
	var rect := _screen_rect(node["rect"] as Array)
	var center := Rect2(rect[0], rect[1], rect[2], rect[3]).get_center()
	var metropolitan := METROPOLITAN_TILE_IDS.has(String(node["tile_id"]))
	var texture := METROPOLITAN_MARKER if metropolitan else IMPORTANT_SITE_MARKER
	var marker_side := clampf((20.0 if metropolitan else 14.0) * sqrt(_camera_zoom),
		18.0 if metropolitan else 12.0, 30.0 if metropolitan else 22.0)
	var halo := marker_side * (0.66 if metropolitan else 0.58)
	draw_circle(center, halo, Color(0.08, 0.055, 0.035, 0.56))
	if metropolitan:
		draw_arc(center, halo + 2.0, 0.0, TAU, 20, Color(0.86, 0.67, 0.32, 0.78), 1.0)
	draw_texture_rect(texture,
		Rect2(center - Vector2.ONE * marker_side * 0.5, Vector2.ONE * marker_side), false)


static func _hex_points(area: Rect2) -> PackedVector2Array:
	var center := area.get_center()
	return PackedVector2Array([
		Vector2(center.x, area.position.y),
		Vector2(area.end.x, area.position.y + area.size.y * 0.25),
		Vector2(area.end.x, area.position.y + area.size.y * 0.75),
		Vector2(center.x, area.end.y),
		Vector2(area.position.x, area.position.y + area.size.y * 0.75),
		Vector2(area.position.x, area.position.y + area.size.y * 0.25),
	])


## Roads follow the narrow gutters, not the text inside translucent node chips.
## Input is the already-projected pair of adjacent node rectangles: this describes
## a stroke, never discovers an edge or grants a travel action. Canonical ordering
## makes the same road look identical when its endpoints are supplied in reverse.
static func route_points(a: Array, b: Array) -> PackedVector2Array:
	var first := Rect2(float(a[0]), float(a[1]), float(a[2]), float(a[3]))
	var second := Rect2(float(b[0]), float(b[1]), float(b[2]), float(b[3]))
	var horizontal := first.position.y == second.position.y
	if (horizontal and first.position.x > second.position.x) \
			or (not horizontal and first.position.y > second.position.y):
		var swap := first
		first = second
		second = swap
	if horizontal:
		var start := Vector2(first.get_center().x, first.position.y - 1.0)
		var finish := Vector2(second.get_center().x, second.position.y - 1.0)
		# Run through the two-pixel upper seam: the neighboring row starts
		# immediately below the cell after the atlas became a dense hex field.
		return PackedVector2Array([
			start, start + Vector2(3, -2), finish + Vector2(-3, -2), finish,
		])
	var start := Vector2(first.position.x - 1.0, first.get_center().y)
	var finish := Vector2(second.position.x - 1.0, second.get_center().y)
	# Vertical roads use the west gutter so the route cannot cut through the
	# eastward branch of the dense atlas.
	return PackedVector2Array([
		start, start + Vector2(-4, 4), finish + Vector2(-4, -4), finish,
	])


## A continuous, pale road bed with fine ink edges. No dash crosses a node label.
func _draw_ink_route(points: PackedVector2Array) -> void:
	var ink := Color(0.2, 0.14, 0.1, 0.85)
	draw_polyline(points, ink, 3.0, false)
	draw_polyline(points, Color(0.86, 0.74, 0.49, 1.0), 1.0, false)
	for point in [points[0], points[points.size() - 1]]:
		draw_rect(Rect2(point - Vector2(1, 1), Vector2(2, 2)), Color(0.55, 0.16, 0.12, 0.9))


func focus_first_reachable() -> bool:
	if _model.is_empty():
		return false
	for id_v in _model["focus_order"]:
		if focus_tile(String(id_v)):
			return true
	return false


func focus_tile(tile_id: String) -> bool:
	var button: Variant = _buttons.get(tile_id, null)
	if not (button is Button) or not bool(_enabled_by_id.get(tile_id, false)):
		return false
	if (button as Button).disabled or (button as Button).focus_mode == Control.FOCUS_NONE:
		return false
	(button as Button).grab_focus()
	return (button as Button).has_focus()


func focused_tile_id() -> String:
	for id_v in _buttons:
		var button := _buttons[id_v] as Button
		if button.has_focus():
			return String(id_v)
	return ""


## Terrain glyph for a map chip. Which glyph a place gets is a skeleton-side
## presentation decision (same habit as the battle cast's portrait table), so the
## mapping lives here and reads only the content id it was handed. Unknown places
## always show the question mark, never their real terrain.
## PixelLab A218-S3 terrain reliefs. The source set is curated here for the same reason
## as the battle portrait tables: mapping content ids to presentation assets belongs to skeleton.
## A redacted or unregistered tile receives no texture at all, so decorative art cannot
## reveal a biome that the projection deliberately withholds.
const QINGHE_TERRAIN_ATLAS: Texture2D = preload(
	"res://labs/skeleton_lab/assets/world_map/qinghe_terrain_atlas_deep.png")
const MAP_TERRAIN_ART := {
	"tile.qinghe.town": 1,
	"tile.qinghe.bamboo_road": 3,
	"tile.qinghe.ruined_temple": 2,
	"tile.qinghe.blackwind_foothill": 4,
	"tile.qinghe.stone_buddha_cliff": 0,
	"tile.qinghe.abandoned_escort": 5,
	"tile.qinghe.mass_grave": 6,
}
## Terrain washes under the route chips (A218-S3). The map placed its nodes at real
## world coordinates from the start, so it was already geographically truthful — what
## it lacked was any sense that the places differ. Each revealed node now sits on a
## soft field of its own biome's colour.
##
## **An unexplored node gets one identical grey haze, never its own terrain**: the
## chip's glyph is already forced to a question mark for exactly that reason, and a
## coloured field would hand back the very fact the glyph withholds. That is the
## ADR-0017 rule — presentation may not raise the information content of a tile the
## player has not seen. A tile missing from this table also reads as haze, so
## forgetting to register a new tile leaks nothing; it just looks unexplored.
const MAP_TERRAIN_TINT := {
	"tile.qinghe.town": Color(0.70, 0.53, 0.28, 0.36),
	"tile.qinghe.bamboo_road": Color(0.27, 0.52, 0.32, 0.38),
	"tile.qinghe.ruined_temple": Color(0.55, 0.39, 0.28, 0.36),
	"tile.qinghe.abandoned_escort": Color(0.62, 0.43, 0.24, 0.36),
	"tile.qinghe.blackwind_foothill": Color(0.18, 0.32, 0.29, 0.42),
	"tile.qinghe.stone_buddha_cliff": Color(0.36, 0.45, 0.53, 0.38),
	"tile.qinghe.mass_grave": Color(0.34, 0.37, 0.31, 0.38),
}
const MAP_FOG_TINT := Color(0.34, 0.37, 0.39, 0.28)
const MAP_FIELD_PAD := 7.0


static func terrain_art(tile_id: String, redacted: bool) -> Texture2D:
	if redacted:
		return null
	if not MAP_TERRAIN_ART.has(tile_id):
		return null
	var index := int(MAP_TERRAIN_ART[tile_id])
	var art := AtlasTexture.new()
	art.atlas = QINGHE_TERRAIN_ATLAS
	art.region = Rect2((index % 4) * 64, (index / 4) * 64, 64, 64)
	return art


## Marks one already-reachable node as an armed presentation choice. This is
## transient UI state only; it never changes the projection model or emits movement.
func set_pending_route(tile_id: String) -> bool:
	var button_v: Variant = _buttons.get(tile_id, null)
	if not (button_v is Button) or not bool(_enabled_by_id.get(tile_id, false)):
		push_error("WorldMapPanel: pending route must be a reachable tile")
		return false
	if not _prepare_caravan_preview(tile_id):
		return false
	for id_v in _buttons:
		var id := String(id_v)
		var button := _buttons[id] as Button
		if not _model.is_empty():
			for node_v in _model["nodes"]:
				var node := node_v as Dictionary
				if String(node["tile_id"]) == id:
					button.text = String(node["title_text"])
					break
	if String((button_v as Button).text).contains(String(SkeletonBattleLog.UI["travel_press_again"])):
		return true
	(button_v as Button).text += String(SkeletonBattleLog.UI["equip_sep"]) \
		+ String(SkeletonBattleLog.UI["travel_press_again"])
	return true


func clear_pending_route() -> void:
	if _model.is_empty():
		return
	for node_v in _model["nodes"]:
		var node := node_v as Dictionary
		var id := String(node["tile_id"])
		var button_v: Variant = _buttons.get(id, null)
		if button_v is Button:
			(button_v as Button).text = String(node["title_text"])
	_clear_caravan_preview()


func _prepare_caravan_preview(tile_id: String) -> bool:
	if _model.is_empty():
		push_error("WorldMapPanel: caravan preview requires a valid projection")
		return false
	var current: Dictionary = {}
	var target: Dictionary = {}
	for node_v in _model["nodes"]:
		var node := node_v as Dictionary
		if bool(node["current"]):
			current = node
		if String(node["tile_id"]) == tile_id:
			target = node
	if current.is_empty() or target.is_empty() or bool(target["redacted"]) and not bool(target["reachable"]):
		push_error("WorldMapPanel: caravan preview route is invalid")
		return false
	var current_rect := _screen_rect(current["rect"] as Array)
	var target_rect := _screen_rect(target["rect"] as Array)
	var midpoint := route_midpoint(route_points(current_rect, target_rect))
	_caravan_route = {
		"tile_id": tile_id,
		"anchor": midpoint,
		"source_tint": terrain_tint(String(current["tile_id"]), bool(current["redacted"])),
		"target_tint": terrain_tint(String(target["tile_id"]), bool(target["redacted"])),
	}
	if is_node_ready():
		var current_center := Vector2(float(current_rect[0]) + float(current_rect[2]) * 0.5,
			float(current_rect[1]) + float(current_rect[3]) * 0.5)
		var target_center := Vector2(float(target_rect[0]) + float(target_rect[2]) * 0.5,
			float(target_rect[1]) + float(target_rect[3]) * 0.5)
		_avatar.call("set_direction", SkeletonVignetteAvatar.direction_for_delta(
			target_center - current_center))
		_caravan_preview.call("present", midpoint, _caravan_route["source_tint"],
			_caravan_route["target_tint"])
	queue_redraw()
	return true


func _clear_caravan_preview() -> void:
	_caravan_route.clear()
	if is_instance_valid(_avatar):
		_avatar.call("set_direction", "south")
	if is_instance_valid(_caravan_preview):
		_caravan_preview.call("clear")
	queue_redraw()


## Applies product-owned route copy to the real accessibility surface without widening
## the four-field geometry DTO. The key set must match projected reachability exactly.
func set_action_descriptions(descriptions_by_id: Dictionary) -> bool:
	if _model.is_empty():
		push_error("WorldMapPanel: cannot set action descriptions without a valid projection")
		return false
	var reachable: Dictionary = {}
	var nodes_by_id: Dictionary = {}
	for node_v in _model["nodes"]:
		var node := node_v as Dictionary
		var tile_id := String(node["tile_id"])
		nodes_by_id[tile_id] = node
		if bool(node["reachable"]):
			reachable[tile_id] = true
	if descriptions_by_id.size() != reachable.size():
		push_error("WorldMapPanel: action description keys must exactly equal reachable ids")
		return false
	var validated: Dictionary = {}
	for key_v in descriptions_by_id:
		if typeof(key_v) != TYPE_STRING:
			push_error("WorldMapPanel: action description ids must be Strings")
			return false
		var tile_id := String(key_v)
		if tile_id.is_empty() or not reachable.has(tile_id):
			push_error("WorldMapPanel: action description keys must exactly equal reachable ids")
			return false
		var value_v: Variant = descriptions_by_id[key_v]
		if typeof(value_v) != TYPE_STRING or (value_v as String).is_empty():
			push_error("WorldMapPanel: action descriptions must be non-empty Strings")
			return false
		var description := String(value_v)
		var node := nodes_by_id[tile_id] as Dictionary
		if bool(node["redacted"]):
			var button := _buttons[tile_id] as Button
			if description != button.text:
				push_error("WorldMapPanel: redacted action description must equal redacted node text")
				return false
		validated[tile_id] = description

	_descriptions_by_id = validated.duplicate()
	for id_v in _buttons:
		var tile_id := String(id_v)
		var button := _buttons[tile_id] as Button
		button.accessibility_name = ""
		button.accessibility_description = ""
		var node := nodes_by_id[tile_id] as Dictionary
		button.tooltip_text = "" if bool(node["redacted"]) else button.text
		if not _descriptions_by_id.has(tile_id):
			continue
		var description := String(_descriptions_by_id[tile_id])
		button.accessibility_name = description
		if not bool(node["redacted"]):
			button.tooltip_text = description
	return true


## Adds the cost/consequence of each reachable action to accessibility without lengthening the compact map button.
## The visible WorldScreen route-detail label consumes the same strings. Unknown destinations may receive this
## description because a visible road's price is not destination identity or hidden encounter content.
func set_action_consequences(consequences_by_id: Dictionary) -> bool:
	if _model.is_empty():
		push_error("WorldMapPanel: cannot set action consequences without a valid projection")
		return false
	var reachable_ids: Array = []
	for node_v in _model["nodes"]:
		var node := node_v as Dictionary
		if bool(node["reachable"]):
			reachable_ids.append(String(node["tile_id"]))
	if consequences_by_id.size() != reachable_ids.size():
		push_error("WorldMapPanel: action consequence keys must exactly equal reachable ids")
		return false
	var validated: Dictionary = {}
	for tile_id_v in reachable_ids:
		var tile_id := String(tile_id_v)
		var value: Variant = consequences_by_id.get(tile_id, null)
		if typeof(value) != TYPE_STRING or String(value).is_empty():
			push_error("WorldMapPanel: action consequences must be non-empty Strings")
			return false
		validated[tile_id] = String(value)
	for tile_id_v in reachable_ids:
		var tile_id := String(tile_id_v)
		(_buttons[tile_id] as Button).accessibility_description = String(validated[tile_id])
	return true


func _render(previous_focus: String) -> void:
	for child in _canvas.get_children():
		_canvas.remove_child(child)
		child.free()
	_buttons.clear()
	_enabled_by_id.clear()
	if _model.is_empty():
		_place_avatar_on_current()
		queue_redraw()
		return

	var nodes_by_id: Dictionary = {}
	for node_v in _model["nodes"]:
		var node := node_v as Dictionary
		nodes_by_id[String(node["tile_id"])] = node
	var render_nodes: Array = []
	var appended: Dictionary = {}
	for id_v in _model["focus_order"]:
		var id := String(id_v)
		render_nodes.append(nodes_by_id[id])
		appended[id] = true
	for node_v in _model["nodes"]:
		var node := node_v as Dictionary
		var id := String(node["tile_id"])
		if not appended.has(id):
			render_nodes.append(node)

	for index in render_nodes.size():
		var node := render_nodes[index] as Dictionary
		var id := String(node["tile_id"])
		var rect: Array = _screen_rect(node["rect"] as Array)
		var button := Button.new()
		button.name = "MapNode%d" % [index]
		button.set_meta("tile_id", id)
		button.set_meta("intent_label", String(node["title_text"]))
		button.position = Vector2(int(rect[0]), int(rect[1]))
		button.size = Vector2(int(rect[2]), int(rect[3]))
		button.custom_minimum_size = button.size
		button.text = String(node["title_text"])
		button.clip_text = true
		button.tooltip_text = "" if bool(node["redacted"]) else \
			String(node["title_text"]) + String(SkeletonBattleLog.UI["equip_sep"]) \
			+ String(node["visibility_text"])
		button.theme_type_variation = &"MapNodeButton"
		# Geography owns the hex fill and outline. The Button supplies input,
		# focus and text without stamping an opaque rectangular card over it.
		var clear_style := StyleBoxEmpty.new()
		button.add_theme_stylebox_override("normal", clear_style)
		button.add_theme_stylebox_override("hover", clear_style)
		button.add_theme_stylebox_override("pressed", clear_style)
		button.add_theme_stylebox_override("disabled", clear_style)
		button.add_theme_stylebox_override("focus", clear_style)
		button.add_theme_font_size_override("font_size", 8)
		button.add_theme_color_override("font_color", Color("f0ddb0"))
		button.add_theme_color_override("font_hover_color", Color("fff0ba"))
		button.add_theme_color_override("font_pressed_color", Color("ffd27a"))
		button.add_theme_color_override("font_disabled_color", Color("aaa99d"))
		button.add_theme_color_override("font_outline_color", Color("17150f"))
		button.add_theme_constant_override("outline_size", 1)
		button.icon = null # Ground artwork belongs to the atomic field, not the label.
		button.add_theme_constant_override("icon_max_width", 20)
		button.expand_icon = false
		button.disabled = not bool(node["enabled"])
		button.focus_mode = Control.FOCUS_ALL if bool(node["enabled"]) else Control.FOCUS_NONE
		button.accessibility_name = ""
		button.accessibility_description = ""
		if bool(node["current"]):
			button.self_modulate = Color("f2d58a")
		elif bool(node["redacted"]):
			button.self_modulate = Color("888888")
		button.pressed.connect(_on_node_pressed.bind(id))
		button.focus_entered.connect(_on_node_highlighted.bind(id))
		button.mouse_entered.connect(_on_node_highlighted.bind(id))
		_canvas.add_child(button)
		_buttons[id] = button
		_enabled_by_id[id] = bool(node["enabled"])

	_assign_directional_focus()
	_place_avatar_on_current()
	queue_redraw()
	if not previous_focus.is_empty():
		if not focus_tile(previous_focus):
			focus_first_reachable()


func _assign_directional_focus() -> void:
	for from_id_v in _buttons:
		var from_id := String(from_id_v)
		if not bool(_enabled_by_id.get(from_id, false)):
			continue
		var from_button := _buttons[from_id] as Button
		var from_center := from_button.position + from_button.size / 2.0
		var left: Variant = _nearest_focus(from_id, from_center, Vector2.LEFT)
		var right: Variant = _nearest_focus(from_id, from_center, Vector2.RIGHT)
		var up: Variant = _nearest_focus(from_id, from_center, Vector2.UP)
		var down: Variant = _nearest_focus(from_id, from_center, Vector2.DOWN)
		if left != null:
			from_button.focus_neighbor_left = from_button.get_path_to(left as Button)
		if right != null:
			from_button.focus_neighbor_right = from_button.get_path_to(right as Button)
		if up != null:
			from_button.focus_neighbor_top = from_button.get_path_to(up as Button)
		if down != null:
			from_button.focus_neighbor_bottom = from_button.get_path_to(down as Button)


func _nearest_focus(from_id: String, from_center: Vector2, direction: Vector2) -> Variant:
	var candidates: Array = []
	for id_v in _buttons:
		var id := String(id_v)
		if id == from_id or not bool(_enabled_by_id.get(id, false)):
			continue
		var button := _buttons[id] as Button
		var center := button.position + button.size / 2.0
		var delta := center - from_center
		if direction.x < 0.0 and delta.x >= 0.0:
			continue
		if direction.x > 0.0 and delta.x <= 0.0:
			continue
		if direction.y < 0.0 and delta.y >= 0.0:
			continue
		if direction.y > 0.0 and delta.y <= 0.0:
			continue
		candidates.append({
			"button": button,
			"distance": absi(int(delta.x)) + absi(int(delta.y)),
			"row": int(button.position.y),
			"col": int(button.position.x),
			"tile_id": id,
		})
	if candidates.is_empty():
		return null
	candidates.sort_custom(_focus_less)
	return (candidates[0] as Dictionary)["button"]


func _on_node_pressed(tile_id: String) -> void:
	if not bool(_enabled_by_id.get(tile_id, false)):
		push_error("WorldMapPanel: rejected press for disabled or non-neighbor tile '%s'" % [tile_id])
		return
	# Pointer and keyboard activation must leave the same visible focus owner.
	# Focus first, then emit: Return can never activate a stale off-screen action.
	focus_tile(tile_id)
	move_requested.emit(tile_id)


func _on_node_highlighted(tile_id: String) -> void:
	if _model.is_empty():
		return
	for node_v in _model["nodes"]:
		var node := node_v as Dictionary
		if String(node["tile_id"]) == tile_id and bool(node["reachable"]):
			action_highlighted.emit(tile_id)
			return


static func _has_exact_keys(value: Dictionary, expected: PackedStringArray, who: String) -> bool:
	var got: Array = value.keys()
	for key_v in got:
		if typeof(key_v) != TYPE_STRING:
			push_error("WorldMapPanel.project: %s has a non-String key" % [who])
			return false
	got.sort()
	var wanted: Array = Array(expected)
	wanted.sort()
	if got != wanted:
		push_error("WorldMapPanel.project: %s has unexpected keys" % [who])
		return false
	return true


static func _row_less(a: Dictionary, b: Dictionary) -> bool:
	var ac: Array = a["coords"]
	var bc: Array = b["coords"]
	if int(ac[1]) != int(bc[1]):
		return int(ac[1]) < int(bc[1])
	if int(ac[0]) != int(bc[0]):
		return int(ac[0]) < int(bc[0])
	return String(a["tile_id"]) < String(b["tile_id"])


static func _edge_less(a: Array, b: Array) -> bool:
	if String(a[0]) != String(b[0]):
		return String(a[0]) < String(b[0])
	return String(a[1]) < String(b[1])


static func _focus_less(a: Dictionary, b: Dictionary) -> bool:
	if int(a["distance"]) != int(b["distance"]):
		return int(a["distance"]) < int(b["distance"])
	if int(a["row"]) != int(b["row"]):
		return int(a["row"]) < int(b["row"])
	if int(a["col"]) != int(b["col"]):
		return int(a["col"]) < int(b["col"])
	return String(a["tile_id"]) < String(b["tile_id"])
