extends Node2D
## Reference-led review-only 32x18 composition using the current 64 px candidate atlases.
## This scene renders static art and route masks; it does not load world state.

@export var capture_camera_views: bool = false

const LAYOUT_PATH := "res://reports/next_stage/bamboo_pass_route_grid_candidate_20261009/candidate_layout.json"
const PATH_MANIFEST_PATH := "res://labs/skeleton_lab/assets/encounter_tiles/candidates/bamboo_path_kit_64px_2026-10-08/mask_manifest.json"
const CAPTURE_PATH := "res://reports/next_stage/bamboo_pass_route_grid_candidate_20261009/route_grid_review.png"
const CAMERA_VIEW_CAPTURE_DIR := "res://reports/next_stage/bamboo_pass_route_grid_candidate_20261009/camera_views"
const TILE_SIZE := 64
const MAP_ORIGIN := Vector2(12.0, 54.0)
const MAP_SCALE := 0.22
const CAMERA_VIEWS: Array[Dictionary] = [
	{"id": "north_approach", "origin": Vector2i(11, 0)},
	{"id": "west_bamboo_loop", "origin": Vector2i(5, 3)},
	{"id": "east_field_loop", "origin": Vector2i(21, 2)},
	{"id": "southwest_wetland", "origin": Vector2i(1, 11)},
	{"id": "battle_cache_spur", "origin": Vector2i(21, 11)},
]
const DIRECTIONS: Array[Dictionary] = [
	{"delta": Vector2i(0, -1), "bit": 1},
	{"delta": Vector2i(1, 0), "bit": 2},
	{"delta": Vector2i(0, 1), "bit": 4},
	{"delta": Vector2i(-1, 0), "bit": 8},
]

var _layout: Dictionary = {}
var _assets: Dictionary = {}
var _path_atlas: Texture2D
var _road_textures: Dictionary = {}
var _road_masks: Dictionary = {}
var _font: Font
var _active_camera_view: Dictionary = {}


func _ready() -> void:
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_font = ThemeDB.fallback_font
	var layout_text := FileAccess.get_file_as_string(LAYOUT_PATH)
	var parsed: Variant = JSON.parse_string(layout_text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("Bamboo Pass route candidate JSON did not load")
		return
	_layout = parsed
	for asset_id_value in _layout.get("assets", {}).keys():
		var asset_id := String(asset_id_value)
		var asset: Dictionary = _layout["assets"][asset_id]
		_assets[asset_id] = load(String(asset["texture"])) as Texture2D
		if _assets[asset_id] == null:
			push_error("Bamboo Pass route candidate asset failed to load: %s" % asset_id)
			return
	_path_atlas = _assets.get("path_connectors") as Texture2D
	if _path_atlas == null:
		push_error("Bamboo Pass route candidate connector atlas failed to load")
		return
	_build_road_masks()
	_build_road_textures()
	if capture_camera_views:
		for camera_view: Dictionary in CAMERA_VIEWS:
			_active_camera_view = camera_view
			queue_redraw()
			await RenderingServer.frame_post_draw
			_capture_viewport("%s/%s.png" % [CAMERA_VIEW_CAPTURE_DIR, String(camera_view["id"])])
		_active_camera_view = {}
		return
	queue_redraw()
	await RenderingServer.frame_post_draw
	_capture_viewport()


func _draw() -> void:
	if capture_camera_views:
		_draw_camera_view()
		return
	draw_rect(Rect2(Vector2.ZERO, Vector2(640.0, 360.0)), Color("101714"), true)
	draw_rect(Rect2(0.0, 0.0, 640.0, 42.0), Color("18211d"), true)
	draw_line(Vector2(10.0, 41.0), Vector2(630.0, 41.0), Color("9b8055"), 1.0)
	draw_string(_font, Vector2(12.0, 20.0), "QINGHE BAMBOO PASS  /  REFERENCE-LED COMPOSITION", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 14, Color("e8d8b6"))
	draw_string(_font, Vector2(12.0, 34.0), "32 × 18 cells  ·  framed bamboo path  ·  grouped east field  ·  candidate art only", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 9, Color("a7b4a8"))

	draw_set_transform(MAP_ORIGIN, 0.0, Vector2(MAP_SCALE, MAP_SCALE))
	_draw_map()
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
	_draw_panel()
	draw_rect(Rect2(MAP_ORIGIN - Vector2(1.0, 1.0), Vector2(32.0 * TILE_SIZE * MAP_SCALE + 2.0, 18.0 * TILE_SIZE * MAP_SCALE + 2.0)), Color("7d876e"), false, 1.0)
	draw_string(_font, Vector2(12.0, 326.0), "Visual path masks only · no collision, navigation, portal authority, or world-battle geometry", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 8, Color("c3b391"))
	draw_string(_font, Vector2(12.0, 344.0), "Existing world state, resources, encounters, saves, and RNG are untouched.", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 8, Color("8f9f91"))


func _draw_camera_view() -> void:
	draw_rect(Rect2(Vector2.ZERO, Vector2(640.0, 360.0)), Color("19251e"), true)
	if _active_camera_view.is_empty():
		return
	var origin: Vector2i = _active_camera_view["origin"]
	draw_set_transform(Vector2(-origin.x * TILE_SIZE, -origin.y * TILE_SIZE), 0.0, Vector2.ONE)
	_draw_map()
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


func _draw_map() -> void:
	var region: Dictionary = _layout["region"]
	var width := int(region["width_cells"])
	var height := int(region["height_cells"])
	var base_rect := Rect2(0.0, 0.0, TILE_SIZE, TILE_SIZE)
	for y in range(height):
		for x in range(width):
			var shade := 0.94 + float(posmod(x * 17 + y * 29, 7)) * 0.012
			var tint := Color(shade * 0.98, shade, shade * 0.96, 1.0)
			draw_texture_rect_region(_path_atlas, Rect2(x * TILE_SIZE, y * TILE_SIZE, TILE_SIZE, TILE_SIZE), base_rect, tint)

	_draw_biome_washes()
	_draw_existing_landmarks()
	for cell_value in _road_masks.keys():
		var cell: Vector2i = cell_value
		var mask := int(_road_masks[cell])
		if mask == 0:
			continue
		var road_texture := _road_textures.get(mask, null) as Texture2D
		if road_texture != null:
			draw_texture(road_texture, Vector2(cell.x * TILE_SIZE, cell.y * TILE_SIZE))
	_draw_patrol_route()
	_draw_candidate_props()
	_draw_activity_markers()
	_draw_exits()


func _draw_biome_washes() -> void:
	for biome_value in _layout.get("biomes", []):
		var biome: Dictionary = biome_value
		var rect_cells: Array = biome["rect_cells"]
		var tint := Color("274534")
		var tint_alpha := 0.16
		match String(biome["id"]):
			"eastern_fields":
				tint = Color("c4a452")
				tint_alpha = 0.28
			"southwest_wetland":
				tint = Color("20545a")
				tint_alpha = 0.19
			"southeast_rocky_slopes":
				tint = Color("536052")
				tint_alpha = 0.18
			"central_district": tint = Color("76624a")
		tint.a = tint_alpha
		draw_rect(Rect2(
			float(rect_cells[0]) * TILE_SIZE,
			float(rect_cells[1]) * TILE_SIZE,
			float(rect_cells[2]) * TILE_SIZE,
			float(rect_cells[3]) * TILE_SIZE), tint, true)


func _draw_existing_landmarks() -> void:
	var district: Dictionary = _layout["assets"]["central_district"]
	draw_texture(_assets["central_district"], Vector2(district["origin_px"][0], district["origin_px"][1]))
	for scenery_value in _layout.get("scenery", []):
		var scenery: Dictionary = scenery_value
		var origin: Array = scenery["origin_px"]
		draw_texture(_assets[String(scenery["asset"])], Vector2(origin[0], origin[1]))


func _draw_candidate_props() -> void:
	for placement_value in _layout.get("placements", []):
		var placement: Dictionary = placement_value
		var asset_id := String(placement["asset"])
		var asset: Dictionary = _layout["assets"][asset_id]
		var columns := int(asset["columns"])
		var tile_px := int(asset["tile_px"])
		var tile := int(placement["tile"])
		var source := Rect2(
			float((tile % columns) * tile_px),
			float(floori(float(tile) / float(columns)) * tile_px),
			float(tile_px), float(tile_px))
		var cell: Array = placement["cell"]
		var destination := Rect2(float(cell[0] * TILE_SIZE), float(cell[1] * TILE_SIZE), float(tile_px), float(tile_px))
		draw_texture_rect_region(_assets[asset_id], destination, source)


func _draw_patrol_route() -> void:
	var patrol_path: Array = _layout["paths"][String(_layout["patrol_loop"])]
	for index in range(0, patrol_path.size(), 2):
		var cell: Array = patrol_path[index]
		var center := Vector2((float(cell[0]) + 0.5) * TILE_SIZE, (float(cell[1]) + 0.5) * TILE_SIZE)
		draw_circle(center, 7.0, Color("e0c37a"))


func _draw_activity_markers() -> void:
	var asset: Dictionary = _layout["assets"]["route_markers"]
	var texture := _assets["route_markers"] as Texture2D
	var markers: Array = _layout.get("activities", [])
	for marker_value in markers:
		var marker: Dictionary = marker_value
		var cell: Array = marker["cell"]
		var tile := int(marker["marker_tile"])
		var tile_px := int(asset["tile_px"])
		var source := Rect2(float(tile * tile_px), 0.0, float(tile_px), float(tile_px))
		var center := Vector2((float(cell[0]) + 0.5) * TILE_SIZE, (float(cell[1]) + 0.5) * TILE_SIZE)
		draw_circle(center, 21.0, Color("10201c"))
		draw_circle(center, 16.0, Color("d8bb75"))
		var icon_rect := Rect2(center - Vector2(16.0, 16.0), Vector2(32.0, 32.0))
		draw_texture_rect_region(texture, icon_rect, source)


func _draw_exits() -> void:
	var north: Array = _layout["exits"]["north"]
	var south: Array = _layout["exits"]["south"]
	_draw_exit_arrow(Vector2((float(north[0]) + 0.5) * TILE_SIZE, 12.0), true)
	_draw_exit_arrow(Vector2((float(south[0]) + 0.5) * TILE_SIZE, 18.0 * TILE_SIZE - 12.0), false)


func _draw_exit_arrow(center: Vector2, north: bool) -> void:
	var direction := -1.0 if north else 1.0
	draw_line(center - Vector2(0.0, 7.0 * direction), center + Vector2(0.0, 7.0 * direction), Color("f4dfaa"), 4.0)
	draw_colored_polygon(PackedVector2Array([
		center + Vector2(0.0, 13.0 * direction),
		center + Vector2(-7.0, -6.0 * direction),
		center + Vector2(7.0, -6.0 * direction),
	]), Color("f4dfaa"))


func _draw_panel() -> void:
	var panel := Rect2(470.0, 50.0, 158.0, 262.0)
	draw_rect(panel, Color("18211d"), true)
	draw_rect(panel, Color("746548"), false, 1.0)
	draw_string(_font, Vector2(479.0, 68.0), "ROUTE GRAPH", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 10, Color("e6d8b7"))
	draw_string(_font, Vector2(479.0, 86.0), "95 cells  ·  4 return loops", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 8, Color("b9c5b8"))
	draw_string(_font, Vector2(479.0, 100.0), "North/south exits connected", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 8, Color("b9c5b8"))
	draw_line(Vector2(479.0, 109.0), Vector2(619.0, 109.0), Color("514d3f"), 1.0)
	draw_string(_font, Vector2(479.0, 125.0), "PATH · BAMBOO FRAME", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 8, Color("dfc88f"))
	draw_string(_font, Vector2(479.0, 140.0), "West loop + north approach", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 7, Color("d5ddcf"))
	draw_string(_font, Vector2(479.0, 159.0), "FIELD COMPOUND", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 9, Color("dfc88f"))
	draw_string(_font, Vector2(479.0, 176.0), "12 beds in a linked 4×3 plot", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 7, Color("d5ddcf"))
	draw_string(_font, Vector2(479.0, 190.0), "Clue at shrine approach", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 7, Color("d5ddcf"))
	draw_string(_font, Vector2(479.0, 204.0), "Forage · battle → cache", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 7, Color("d5ddcf"))
	draw_string(_font, Vector2(479.0, 221.0), "CAMERA DENSITY", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 8, Color("dfc88f"))
	draw_string(_font, Vector2(479.0, 235.0), "≤2 markers / 640×360 view", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 7, Color("d5ddcf"))
	draw_string(_font, Vector2(479.0, 251.0), "PIXELLAB 64 PX CANDIDATES", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 7, Color("dfc88f"))
	draw_string(_font, Vector2(479.0, 265.0), "Bamboo · fields · wetland", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 7, Color("b9c5b8"))
	draw_string(_font, Vector2(479.0, 278.0), "Cliff · bridge · shrine", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 7, Color("b9c5b8"))
	draw_line(Vector2(479.0, 285.0), Vector2(619.0, 285.0), Color("514d3f"), 1.0)
	draw_string(_font, Vector2(479.0, 298.0), "REVIEW ONLY · RUNTIME UNCHANGED", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 7, Color("e0b67b"))


func _build_road_masks() -> void:
	var paths: Dictionary = _layout.get("paths", {})
	for path_cells_value in paths.values():
		var path_cells: Array = path_cells_value
		for cell_value in path_cells:
			var raw_cell: Array = cell_value
			_road_masks[Vector2i(int(raw_cell[0]), int(raw_cell[1]))] = 0
	for cell_value in _road_masks.keys():
		var cell: Vector2i = cell_value
		var mask := 0
		for direction in DIRECTIONS:
			var neighbor: Vector2i = cell + direction["delta"]
			if _road_masks.has(neighbor):
				mask |= int(direction["bit"])
		_road_masks[cell] = mask


func _build_road_textures() -> void:
	var source_image := _path_atlas.get_image()
	if source_image == null or source_image.is_empty():
		push_error("Could not read path connector atlas pixels for the review composite")
		return
	var manifest_text := FileAccess.get_file_as_string(PATH_MANIFEST_PATH)
	var manifest: Variant = JSON.parse_string(manifest_text)
	if typeof(manifest) != TYPE_DICTIONARY:
		push_error("Path connector mask manifest did not load")
		return
	var palette: Dictionary = manifest["palette"]
	var background_colors: Dictionary = {}
	for color_name in ["moss_base", "moss_mid", "fern", "olive"]:
		background_colors[Color(String(palette[color_name])).to_rgba32()] = true
	for mask in range(1, 16):
		var source_x := (mask % 4) * TILE_SIZE
		var source_y := floori(float(mask) / 4.0) * TILE_SIZE
		var tile_image := source_image.get_region(Rect2i(source_x, source_y, TILE_SIZE, TILE_SIZE))
		for y in range(TILE_SIZE):
			for x in range(TILE_SIZE):
				var pixel := tile_image.get_pixel(x, y)
				if background_colors.has(pixel.to_rgba32()):
					tile_image.set_pixel(x, y, Color(0.0, 0.0, 0.0, 0.0))
		_road_textures[mask] = ImageTexture.create_from_image(tile_image)


func _capture_viewport(output_path: String = CAPTURE_PATH) -> void:
	var absolute_path := ProjectSettings.globalize_path(output_path)
	DirAccess.make_dir_recursive_absolute(absolute_path.get_base_dir())
	var image := get_viewport().get_texture().get_image()
	var error := image.save_png(absolute_path)
	if error != OK:
		push_error("Bamboo Pass route-grid viewport capture failed: %s" % error_string(error))
	else:
		print("Bamboo Pass route-grid Godot in-game capture saved: %s (%dx%d)" % [absolute_path, image.get_width(), image.get_height()])
