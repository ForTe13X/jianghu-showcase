extends Node2D

const CAPTURE_PATH := "res://reports/next_stage/qinghe_bamboo_pass_kit_review_v4_20261008.png"
const CARD_WIDTH := 303.0
const CARD_HEIGHT := 45.0
const ROW_STEP := 47.0
const CANDIDATES := [
	{"label": "16 PX PATH MASKS", "caption": "Connector mask sheet", "path": "res://labs/skeleton_lab/assets/encounter_tiles/candidates/bamboo_path_kit_2026-10-08/bamboo_path_masks_16px.png"},
	{"label": "64 PX ROAD LINKS", "caption": "Road connector tiles", "path": "res://labs/skeleton_lab/assets/encounter_tiles/candidates/bamboo_path_kit_64px_2026-10-08/bamboo_path_connectors_64px.png"},
	{"label": "BAMBOO BOUNDARY", "caption": "Foliage edge props", "path": "res://labs/skeleton_lab/assets/encounter_tiles/candidates/qinghe_bamboo_boundary_64px_2026-10-08/qinghe_bamboo_boundary_64px.png"},
	{"label": "EAST FIELD ROWS", "caption": "Crop and furrow forms", "path": "res://labs/skeleton_lab/assets/encounter_tiles/candidates/qinghe_east_field_rows_64px_2026-10-08/qinghe_east_field_rows_64px.png"},
	{"label": "WETLAND PROPS", "caption": "Reeds and wet ground", "path": "res://labs/skeleton_lab/assets/encounter_tiles/candidates/qinghe_wetland_props_64px_2026-10-08/qinghe_wetland_props_64px.png"},
	{"label": "CLIFF STONES", "caption": "Loose rock decorations", "path": "res://labs/skeleton_lab/assets/encounter_tiles/candidates/qinghe_cliff_stone_props_64px_2026-10-08/qinghe_cliff_stone_props_64px.png"},
	{"label": "BRIDGE APPROACH", "caption": "Detached timber and rope", "path": "res://labs/skeleton_lab/assets/encounter_tiles/candidates/qinghe_bridge_approach_props_64px_2026-10-08/qinghe_bridge_approach_props_64px.png"},
	{"label": "CLIFF PATH ACCENTS", "caption": "Moss, fern, shale, marker", "path": "res://labs/skeleton_lab/assets/encounter_tiles/candidates/qinghe_cliff_path_accents_64px_2026-10-08/qinghe_cliff_path_accents_64px.png"},
	{"label": "CLIFF FACE FRAGMENTS", "caption": "Stratified surface studies", "path": "res://labs/skeleton_lab/assets/encounter_tiles/candidates/qinghe_cliff_face_fragments_64px_2026-10-08/qinghe_cliff_face_fragments_64px.png"},
	{"label": "ROADSIDE SHRINE", "caption": "Weathered roadside fragment", "path": "res://labs/skeleton_lab/assets/encounter_tiles/candidates/qinghe_roadside_shrine_fragment_64px_2026-10-08/qinghe_roadside_shrine_fragment_64px.png"},
	{"label": "ROUTE MARKERS", "caption": "Clue, forage, cache, danger", "path": "res://labs/skeleton_lab/assets/encounter_tiles/candidates/qinghe_route_markers_24px_2026-10-08/qinghe_route_markers_32px.png"}
]

var _atlases: Array = []


func _ready() -> void:
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	for candidate: Dictionary in CANDIDATES:
		var atlas := load(String(candidate["path"])) as Texture2D
		_atlases.append(atlas)
		if atlas == null:
			push_error("Bamboo Pass kit review could not load: %s" % candidate["path"])
	queue_redraw()
	await get_tree().process_frame
	await RenderingServer.frame_post_draw
	_capture_viewport()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, Vector2(640.0, 360.0)), Color("#171d20"), true)
	var font: Font = ThemeDB.fallback_font
	draw_string(font, Vector2(12.0, 24.0), "BAMBOO PASS  ·  CANDIDATE ART KIT REVIEW", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 17, Color("#e4d6b6"))
	draw_string(font, Vector2(12.0, 40.0), "Eleven separate sheets  ·  palette and silhouette review only  ·  geometry stays source-blocked", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 9, Color("#a9b6bd"))
	for i: int in range(CANDIDATES.size()):
		var column := i % 2
		var row := floori(float(i) / 2.0)
		var origin := Vector2(12.0 + float(column) * 308.0, 47.0 + float(row) * ROW_STEP)
		var card := Rect2(origin, Vector2(CARD_WIDTH, CARD_HEIGHT))
		draw_rect(card, Color("#222b2c"), true)
		draw_rect(card, Color("#4c5c54"), false, 1.0)
		draw_string(font, origin + Vector2(140.0, 18.0), String(CANDIDATES[i]["label"]), HORIZONTAL_ALIGNMENT_LEFT, 157.0, 8, Color("#d8c9a8"))
		var atlas: Texture2D = _atlases[i] as Texture2D
		if atlas != null:
			var texture_size := atlas.get_size()
			var preview_size := Vector2(128.0, 36.0)
			var scale_factor := minf(preview_size.x / texture_size.x, preview_size.y / texture_size.y)
			var draw_size := texture_size * scale_factor
			var draw_origin := origin + Vector2(6.0 + (preview_size.x - draw_size.x) / 2.0, 4.0 + (preview_size.y - draw_size.y) / 2.0)
			draw_texture_rect(atlas, Rect2(draw_origin, draw_size), false)
		draw_string(font, origin + Vector2(140.0, 33.0), String(CANDIDATES[i]["caption"]), HORIZONTAL_ALIGNMENT_LEFT, 157.0, 7, Color("#a9b6bd"))
	draw_string(font, Vector2(12.0, 346.0), "REVIEW CANDIDATES ONLY  ·  NO ENCOUNTER LAYOUT OR PORTAL AUTHORITY  ·  RUNTIME UNCHANGED", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 8, Color("#d2a97b"))


func _capture_viewport() -> void:
	var capture_absolute_path := ProjectSettings.globalize_path(CAPTURE_PATH)
	DirAccess.make_dir_recursive_absolute(capture_absolute_path.get_base_dir())
	var image := get_viewport().get_texture().get_image()
	var error := image.save_png(capture_absolute_path)
	if error != OK:
		push_error("Bamboo Pass art kit review capture failed: %s" % error_string(error))
	else:
		print("Bamboo Pass art kit review capture saved: %s" % capture_absolute_path)
