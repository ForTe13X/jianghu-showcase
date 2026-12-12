extends Control

const Ui = preload("res://assets/themes/jianghu_ui.gd")
## R10-06 isolated macro-map projection and renderer.
##
## The panel receives four-field display rows and, for expanded worlds, a source graph DTO.
## Coordinates place nodes; only supplied graph edges and travel offers authorize routes.
## It never loads content or state.

signal move_requested(tile_id: String)
signal action_highlighted(tile_id: String)
signal current_hex_enter_requested(tile_id: String)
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
const HEX_REGION_TILE_COUNT: int = 19
const HEX_TOPOLOGY_ID := "hex_axial_6_v1"
const HEX_REGION_ID := "region.qinghe.hex19_v1"
const HEX_COORD_ORIGIN := Vector2i(8, 8)
const HEX_REGION_HEX_SIZE := Vector2(52.0, 34.0)
const GRID_WIDTH: int = 20
const GRID_HEIGHT: int = 20
const CAMERA_MIN_ZOOM: float = 1.0
const CAMERA_MAX_ZOOM: float = 3.0
const CAMERA_ZOOM_STEP: float = 0.16
const CONTROLLER_PAN_STEP: float = 18.0
const CONTROLLER_PAN_SPEED: float = 220.0
const CONTROLLER_DEADZONE: float = 0.35
const REGION_ZOOM_THRESHOLD: float = 1.64
const DETAIL_ZOOM_THRESHOLD: float = 2.36
const QINGHE_REGION_ZOOM: float = 2.20
const CAMERA_TRANSITION_SECONDS: float = 0.60
const REGION_BLEND_START: float = 1.30
const REGION_BLEND_END: float = 2.05
const NODE_LABEL_REGION_MIX: float = 0.75
const MACRO_NODE_SIDE: float = 12.0
const REGION_LANDSCAPE_PATH := "res://labs/skeleton_lab/assets/world_map/qinghe_region_hex_landscape_v2.png"
const MACRO_LANDSCAPE_PATH := "res://labs/skeleton_lab/assets/world_map/qinghe_macro_landscape_v1.png"
const REGION_LANDSCAPE_RECT := Rect2(290.0, 40.0, 295.0, 172.0)
const FOG_FOOTPRINT := Vector2(53.0, 42.0)
## Normalized silhouette extents inspected in the topology-matched v2 landscape.
## These mask authored roofs, statue and tombs before site discovery.
const REGION_LANDMARK_FOOTPRINTS := {
	"tile.qinghe.bamboo_road": Rect2(0.29, 0.42, 0.18, 0.25),
	"tile.qinghe.abandoned_escort": Rect2(0.35, 0.62, 0.25, 0.20),
	"tile.qinghe.town": Rect2(0.01, 0.37, 0.24, 0.30),
	"tile.qinghe.mass_grave": Rect2(0.61, 0.57, 0.37, 0.34),
	"tile.qinghe.ruined_temple": Rect2(0.60, 0.24, 0.24, 0.34),
	"tile.qinghe.stone_buddha_cliff": Rect2(0.20, 0.02, 0.19, 0.29),
	"tile.qinghe.blackwind_foothill": Rect2(0.60, 0.11, 0.30, 0.35),
}
const MACRO_LANDMARK_FOOTPRINTS := {
	"tile.qinghe.town": Rect2(0.45, 0.37, 0.08, 0.11),
	"tile.qinghe.stone_buddha_cliff": Rect2(0.548, 0.34, 0.035, 0.076),
	"tile.qinghe.ruined_temple": Rect2(0.565, 0.425, 0.04, 0.07),
}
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

## The seven source tiles form one contiguous flat-top hex cluster. This is a
## presentation projection keyed by the supplied source coordinates, so moving a
## tile in the world DTO moves its hex and the visible route edges with it.
## The six source edges are exactly the six shared edges in this cluster.
const QINGHE_PLAYABLE_HEX_BY_COORD := {
	Vector2i(5, 5): Vector2i(-1, 0),  # town
	Vector2i(6, 5): Vector2i(0, 0),   # bamboo road
	Vector2i(6, 6): Vector2i(0, 1),   # escort yard
	Vector2i(6, 7): Vector2i(1, 1),   # mass grave
	Vector2i(7, 5): Vector2i(1, -1),  # ruined temple
	Vector2i(8, 5): Vector2i(2, -1),  # Blackwind foothill
	Vector2i(7, 4): Vector2i(1, -2),  # stone Buddha cliff
}
const PLAYABLE_HEX_ORIGIN := Vector2(394.0, 140.0)
const PLAYABLE_HEX_SIZE := Vector2(64.0, 40.0)
const PLAYABLE_HEX_NEIGHBORS: Array[Vector2i] = [
	Vector2i(1, 0), Vector2i(1, -1), Vector2i(0, -1),
	Vector2i(-1, 0), Vector2i(-1, 1), Vector2i(0, 1),
]

const INPUT_KEYS: PackedStringArray = [
	"current_tile_id", "current_entry_enabled", "movement_enabled", "neighbor_ids", "tiles",
]
const HEX_INPUT_KEYS: PackedStringArray = [
	"current_tile_id", "current_entry_enabled", "movement_enabled", "neighbor_ids", "tiles",
	"topology_id", "region_id", "source_edges",
]
const TILE_KEYS: PackedStringArray = [
	"coords", "display_name", "tile_id", "visibility",
]
const VISIBILITIES: PackedStringArray = ["unknown", "rough", "known", "insight"]
const UNKNOWN_TITLE: String = "?"
const OrganicTerrain := preload("res://labs/skeleton_lab/presentation/organic_region_terrain.gd")
const ORGANIC_TERRAIN_SURFACE: Texture2D = preload("res://labs/skeleton_lab/assets/organic_atlas_v1/terrain_surface.png")
const ORGANIC_LANDMARK_GLYPHS: Texture2D = preload("res://labs/skeleton_lab/assets/organic_atlas_v1/landmark_glyphs48.png")
const ORGANIC_GLYPH_KINDS := ["town", "courtyard", "cliff", "bamboo", "grave"]
const ORGANIC_GLYPH_SIZE := Vector2(16.0, 16.0)
const ORGANIC_GLYPH_OFFSET := Vector2(0.0, 6.0)
const ORGANIC_GLYPH_SOURCE_SIZE := Vector2(48.0, 48.0)

@onready var _canvas: Control = %Canvas
@onready var _backdrop: TextureRect = %Backdrop
@onready var _avatar: Control = %Avatar
@onready var _you_are_here: Label = %YouAreHere
@onready var _caravan_preview: Control = %CaravanPreview
@onready var _zoom_in: Button = %ZoomIn
@onready var _zoom_out: Button = %ZoomOut
@onready var _reset_view: Button = %ResetView
@onready var _region_focus: Button = %RegionFocus
@onready var _region_entry: Button = %RegionEntry
@onready var _title_world: Label = %TitleWorld
@onready var _title_region: Label = %TitleRegion
@onready var _title_detail: Label = %TitleDetail
@onready var _tile_dive: Control = %TileDive

var _model: Dictionary = {}
var _organic_scene: Dictionary = {}
var _buttons: Dictionary = {}
var _enabled_by_id: Dictionary = {}
var _focusable_by_id: Dictionary = {}
var _descriptions_by_id: Dictionary = {}
var _vignette_profile: Dictionary = {}
var _caravan_route: Dictionary = {}
var _camera_zoom: float = 1.0
var _camera_offset := Vector2.ZERO
var _dragging: bool = false
var _drag_origin := Vector2.ZERO
var _drag_distance: float = 0.0
var _selected_atomic_cell := Vector2i(-1, -1)
var _camera_initialized: bool = false
var _regional_landscape: Texture2D
var _macro_landscape: Texture2D
var _last_view_size := Vector2(PANEL_W, PANEL_H)
var _camera_device: int = -1
var _transition_active: bool = false
var _transition_elapsed: float = 0.0
var _transition_duration: float = CAMERA_TRANSITION_SECONDS
var _transition_from_zoom: float = 1.0
var _transition_to_zoom: float = 1.0
var _transition_from_center := GLOBE_CENTER
var _transition_to_center := GLOBE_CENTER
var _transition_region_focus: bool = false
var _transition_reveal_hex: bool = false
var _transition_expected_focus: Control
var _region_viewport: SubViewport
var _region_surface: RegionalSurface
var _macro_location: Label
var _highlighted_tile_id: String = ""
var _node_label_style: StyleBoxFlat
var _node_focus_style: StyleBoxFlat
var _macro_node_style: StyleBoxFlat
var _macro_current_style: StyleBoxFlat
var _macro_focus_style: StyleBoxFlat
var _organic_hit_style: StyleBoxEmpty


## Regional art and opaque fog compose before the whole surface crossfades.
## This is one local render layer inside the same camera viewport, without a second screen.
class RegionalSurface extends Control:
	var paint: Callable
	func _draw() -> void:
		if paint.is_valid():
			paint.call(self)


## Pure safe-row projection. Empty output means validation failed and a push_error was emitted.
static func project(input: Dictionary) -> Dictionary:
	var expanded_hex := input.has("topology_id") or input.has("region_id") or input.has("source_edges")
	if not _has_exact_keys(input, HEX_INPUT_KEYS if expanded_hex else INPUT_KEYS, "map input"):
		return {}
	if expanded_hex and (input["topology_id"] != HEX_TOPOLOGY_ID or input["region_id"] != HEX_REGION_ID):
		push_error("WorldMapPanel.project: unsupported source topology/region pair")
		return {}
	var tiles_v: Variant = input.get("tiles", null)
	var current_v: Variant = input.get("current_tile_id", null)
	var neighbors_v: Variant = input.get("neighbor_ids", null)
	var movement_v: Variant = input.get("movement_enabled", null)
	var current_entry_v: Variant = input.get("current_entry_enabled", null)
	var expected_count := HEX_REGION_TILE_COUNT if expanded_hex else TILE_COUNT
	if typeof(tiles_v) != TYPE_ARRAY or (tiles_v as Array).size() != expected_count:
		push_error("WorldMapPanel.project: tiles must be an Array of exactly %d rows" % expected_count)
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
	if typeof(current_entry_v) != TYPE_BOOL:
		push_error("WorldMapPanel.project: current_entry_enabled must be bool")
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
		if expanded_hex:
			var axial := Vector2i(x, y) - HEX_COORD_ORIGIN
			if maxi(maxi(absi(axial.x), absi(axial.y)), absi(axial.x + axial.y)) > 2:
				push_error("WorldMapPanel.project: source hex coords are outside radius 2")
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

	var source_edges: Array = []
	if expanded_hex:
		var edges_v: Variant = input["source_edges"]
		if not edges_v is Array:
			push_error("WorldMapPanel.project: source_edges must be an Array")
			return {}
		var seen_edges: Dictionary = {}
		for edge_v in edges_v as Array:
			if not edge_v is Array or (edge_v as Array).size() != 2 \
					or not edge_v[0] is String or not edge_v[1] is String:
				push_error("WorldMapPanel.project: each source edge must be [tile_id,tile_id]")
				return {}
			var aid := String(edge_v[0])
			var bid := String(edge_v[1])
			if aid == bid or not rows_by_id.has(aid) or not rows_by_id.has(bid):
				push_error("WorldMapPanel.project: source edge must join two supplied tiles")
				return {}
			var ac: Array = rows_by_id[aid]["coords"]
			var bc: Array = rows_by_id[bid]["coords"]
			if not PLAYABLE_HEX_NEIGHBORS.has(Vector2i(int(bc[0]) - int(ac[0]), int(bc[1]) - int(ac[1]))):
				push_error("WorldMapPanel.project: source edge is not an axial hex contact")
				return {}
			var edge := [aid, bid] if aid < bid else [bid, aid]
			var edge_key := "%s|%s" % [edge[0], edge[1]]
			if seen_edges.has(edge_key):
				push_error("WorldMapPanel.project: duplicate source edge")
				return {}
			seen_edges[edge_key] = true
			source_edges.append(edge)
		for neighbor_id_v in neighbor_ids:
			var neighbor_id := String(neighbor_id_v)
			var edge_key := "%s|%s" % [current_id, neighbor_id] if current_id < neighbor_id \
				else "%s|%s" % [neighbor_id, current_id]
			if not seen_edges.has(edge_key):
				push_error("WorldMapPanel.project: reachable neighbor lacks a source edge")
				return {}
		source_edges.sort_custom(_edge_less)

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
		var playable_hex: bool = expanded_hex or (QINGHE_ATOMIC_CELLS.has(id) \
			and QINGHE_PLAYABLE_HEX_BY_COORD.has(runtime_coords))
		var hex_cell: Vector2i = runtime_coords - HEX_COORD_ORIGIN if expanded_hex else \
			QINGHE_PLAYABLE_HEX_BY_COORD.get(runtime_coords, Vector2i(-999, -999))
		var geo_center := expanded_hex_world_center(hex_cell) if expanded_hex else \
			(playable_hex_world_center(hex_cell) if playable_hex \
			else presentation_cell_world_center(atomic_cell.x, atomic_cell.y))
		var rect := [geo_center.x - NODE_W * 0.5, geo_center.y - NODE_H * 0.5, NODE_W, NODE_H] \
			if expanded_hex else [roundi(geo_center.x - NODE_W * 0.5),
				roundi(geo_center.y - NODE_H * 0.5), NODE_W, NODE_H]
		var node := {
			"atomic_cell": [atomic_cell.x, atomic_cell.y],
			"hex_cell": [hex_cell.x, hex_cell.y] if playable_hex else [],
			"playable_hex": playable_hex,
			"expanded_hex": expanded_hex,
			"tile_id": id,
			"slot": [col, line],
			"rect": rect,
			"title_text": String(row["display_name"]) if named else UNKNOWN_TITLE,
			"visibility_text": String(SkeletonBattleLog.VISIBILITY_TEXT[visibility]),
			"current": is_current,
			"entry_enabled": is_current and bool(current_entry_v),
			"reachable": reachable,
			"enabled": reachable and bool(movement_v),
			"redacted": not named,
		}
		nodes.append(node)
		node_by_id[id] = node
		edge_revealed[id] = revealed

	var edges: Array = []
	if expanded_hex:
		for edge_v in source_edges:
			var edge := edge_v as Array
			if bool(edge_revealed[edge[0]]) and bool(edge_revealed[edge[1]]):
				edges.append(edge.duplicate())
	for i in (0 if expanded_hex else rows.size()):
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
		"topology_id": HEX_TOPOLOGY_ID if expanded_hex else "square_4_v1",
		"region_id": HEX_REGION_ID if expanded_hex else "",
		"bounds": [min_x, min_y, max_x, max_y],
		"nodes": nodes,
		"edges": edges,
		"focus_order": focus_order,
	}


## Stores and renders one projection. It never grabs focus unless it is restoring focus already inside the panel.
func enter(input: Dictionary) -> bool:
	var previous_focus := focused_tile_id()
	_highlighted_tile_id = ""
	_descriptions_by_id.clear()
	_clear_caravan_preview()
	var projected := project(input)
	if projected.is_empty():
		_model = {}
		_organic_scene = {}
		if is_node_ready():
			_render("")
		return false
	_model = projected
	_organic_scene = OrganicTerrain.project(_model) if _is_organic_region() else {}
	if _is_organic_region() and _organic_scene.is_empty():
		_model = {}
		return false
	if not _camera_initialized:
		_camera_initialized = true
		reset_camera()
	if is_node_ready():
		_render(previous_focus)
	return true


func clear() -> void:
	_model = {}
	_organic_scene = {}
	_highlighted_tile_id = ""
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
	custom_minimum_size = Vector2.ZERO
	_create_label_presentation()
	if ResourceLoader.exists(REGION_LANDSCAPE_PATH, "Texture2D"):
		_regional_landscape = load(REGION_LANDSCAPE_PATH) as Texture2D
	if ResourceLoader.exists(MACRO_LANDSCAPE_PATH, "Texture2D"):
		_macro_landscape = load(MACRO_LANDSCAPE_PATH) as Texture2D
	_region_viewport = SubViewport.new()
	_region_viewport.disable_3d = true
	_region_viewport.transparent_bg = true
	_region_viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_region_viewport)
	_region_surface = RegionalSurface.new()
	_region_surface.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_region_surface.paint = _draw_regional_landscape
	_region_viewport.add_child(_region_surface)
	resized.connect(_on_view_resized)
	_zoom_in.pressed.connect(zoom_in)
	_zoom_out.pressed.connect(zoom_out)
	_reset_view.pressed.connect(reset_camera)
	_region_focus.pressed.connect(focus_qinghe_region)
	_region_entry.pressed.connect(focus_qinghe_region)
	_tile_dive.connect("closed", _on_tile_dive_closed)
	_apply_vignette()
	_render("")
	_update_camera_controls()
	_on_view_resized()


func _on_view_resized() -> void:
	var previous_fit := maxf(_last_view_size.x / float(PANEL_W),
		_last_view_size.y / float(PANEL_H))
	var next_fit := maxf(_view_size().x / float(PANEL_W), _view_size().y / float(PANEL_H))
	if _is_organic_region():
		previous_fit = _expanded_hex_fit(_last_view_size)
		next_fit = _expanded_hex_fit(_view_size())
	if previous_fit > 0.0:
		_camera_offset *= next_fit / previous_fit
	_last_view_size = _view_size()
	if is_instance_valid(_region_viewport):
		_region_viewport.size = Vector2i(_view_size())
		_region_surface.size = _view_size()
	_clamp_camera()
	_apply_camera()


func _process(delta: float) -> void:
	_advance_camera_transition(delta)
	if _camera_device < 0 or not is_visible_in_tree() or not is_processing_unhandled_input() \
			or _tile_dive.visible:
		return
	var direction := Vector2(Input.get_joy_axis(_camera_device, JOY_AXIS_RIGHT_X),
		Input.get_joy_axis(_camera_device, JOY_AXIS_RIGHT_Y))
	_advance_controller_pan(delta, direction)


func _advance_controller_pan(delta: float, direction: Vector2) -> void:
	if direction.length() <= CONTROLLER_DEADZONE:
		return
	pan_camera(-direction.limit_length() * CONTROLLER_PAN_SPEED * minf(delta, 0.05))


func camera_state() -> Dictionary:
	return {"zoom": _camera_zoom, "offset": _camera_offset}


func camera_transition_state() -> Dictionary:
	return {"active": _transition_active, "progress": clampf(_transition_elapsed / _transition_duration, 0.0, 1.0),
		"from_zoom": _transition_from_zoom, "to_zoom": _transition_to_zoom, "region_mix": _region_mix()}


func view_lod() -> String:
	if _camera_zoom >= DETAIL_ZOOM_THRESHOLD:
		return "detail"
	if _camera_zoom >= REGION_ZOOM_THRESHOLD:
		return "region"
	return "world"


## Centers the authored starting region without changing scene, model, or topology. The result is
## still the same continuous world grid; only its presentation camera and detail level change.
func focus_qinghe_region() -> void:
	_transition_region_focus = is_node_ready() and _region_entry.has_focus()
	_transition_expected_focus = _region_entry if _transition_region_focus else null
	_begin_camera_transition(QINGHE_REGION_ZOOM,
		_organic_focus_center() if _is_organic_region() else REGION_LANDSCAPE_RECT.get_center(),
		CAMERA_TRANSITION_SECONDS, true)


func _organic_focus_center() -> Vector2:
	var focused := focused_tile_id()
	var current_center := _camera_origin()
	for node_v in _model.get("nodes", []):
		var node := node_v as Dictionary
		var rect: Array = node["rect"]
		var center := Vector2(float(rect[0]) + float(rect[2]) * 0.5,
			float(rect[1]) + float(rect[3]) * 0.5)
		if String(node["tile_id"]) == focused and bool(_focusable_by_id.get(focused, false)):
			return center
		if bool(node["current"]):
			current_center = center
	return current_center


func reset_camera() -> void:
	_transition_region_focus = false
	_begin_camera_transition(CAMERA_MIN_ZOOM, _camera_origin())


func focus_region_action() -> bool:
	if not is_node_ready() or not _region_entry.visible:
		return false
	_region_entry.grab_focus()
	return _region_entry.has_focus()


func _begin_camera_transition(zoom: float, center: Vector2, duration: float = CAMERA_TRANSITION_SECONDS,
		reveal_hex: bool = false) -> void:
	_transition_reveal_hex = reveal_hex
	_transition_from_zoom = _camera_zoom
	_transition_from_center = _screen_to_world(_camera_screen_center())
	_transition_to_zoom = clampf(zoom, CAMERA_MIN_ZOOM, CAMERA_MAX_ZOOM)
	_transition_to_center = center
	_transition_duration = maxf(duration, 0.01)
	_transition_elapsed = 0.0
	_transition_active = is_node_ready()
	if not _transition_active:
		_camera_zoom = _transition_to_zoom
		_camera_offset = -(center - _camera_origin()) * _camera_scale()
		_clamp_camera()
		_apply_camera()


func _advance_camera_transition(delta: float) -> void:
	if not _transition_active:
		return
	_transition_elapsed = minf(_transition_elapsed + maxf(delta, 0.0), _transition_duration)
	var progress := _transition_elapsed / _transition_duration
	var eased := smoothstep(0.0, 1.0, progress)
	_camera_zoom = lerpf(_transition_from_zoom, _transition_to_zoom, eased)
	var center := _transition_from_center.lerp(_transition_to_center, eased)
	_camera_offset = -(center - _camera_origin()) * _camera_scale()
	_clamp_camera()
	if progress >= 1.0:
		_transition_active = false
	_apply_camera()
	if not _transition_active and _transition_to_zoom >= REGION_BLEND_END \
			and (not _is_organic_region() or _transition_reveal_hex):
		var focus_id := focused_tile_id()
		if focus_id.is_empty():
			focus_id = _current_tile_id()
		for node_v in _model.get("nodes", []):
			var node := node_v as Dictionary
			if String(node["tile_id"]) == focus_id:
				var button: Variant = _buttons.get(String(node["tile_id"]))
				if button is Button:
					_reveal_focused_node(button as Button)
				break
		if _transition_region_focus and _transition_expected_focus != null \
				and _transition_expected_focus.has_focus() and is_visible_in_tree():
			focus_first_reachable()
		_transition_region_focus = false
		_transition_expected_focus = null


func zoom_in() -> void:
	_set_camera_zoom(_requested_zoom() + CAMERA_ZOOM_STEP, _view_size() * 0.5)


func zoom_out() -> void:
	_set_camera_zoom(_requested_zoom() - CAMERA_ZOOM_STEP, _view_size() * 0.5)


func pan_camera(delta: Vector2) -> void:
	_transition_active = false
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
		_camera_device = motion.device
		if absf(motion.axis_value) < CONTROLLER_DEADZONE:
			return false
		if motion.axis == JOY_AXIS_RIGHT_X:
			return true
		if motion.axis == JOY_AXIS_RIGHT_Y:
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
			_set_camera_zoom(_requested_zoom() + CAMERA_ZOOM_STEP, mouse.position)
			accept_event()
		elif mouse.button_index == MOUSE_BUTTON_WHEEL_DOWN and mouse.pressed:
			_set_camera_zoom(_requested_zoom() - CAMERA_ZOOM_STEP, mouse.position)
			accept_event()
		elif mouse.button_index == MOUSE_BUTTON_LEFT or mouse.button_index == MOUSE_BUTTON_MIDDLE:
			_dragging = mouse.pressed
			_drag_origin = mouse.position
			if mouse.pressed:
				_drag_distance = 0.0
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
	var world_anchor := _screen_to_world(anchor)
	var zoom := clampf(value, CAMERA_MIN_ZOOM, CAMERA_MAX_ZOOM)
	if is_equal_approx(_camera_zoom, zoom) and not _transition_active:
		return
	var center := world_anchor - (anchor - _camera_screen_center()) / _scale_for_zoom(zoom)
	_begin_camera_transition(zoom, center, 0.24)


func _requested_zoom() -> float:
	return _transition_to_zoom if _transition_active else _camera_zoom


func _clamp_camera() -> void:
	if _is_organic_region():
		var surface: Rect2 = _organic_scene["background_bounds"]
		var current_center := _screen_to_world(_view_size() * 0.5)
		var center := _clamp_surface_center(current_center, surface, _camera_scale())
		if center == current_center:
			return
		_camera_offset = _view_size() * 0.5 - _camera_screen_center() \
			- (center - _camera_origin()) * _camera_scale()
		return
	var mix := _region_mix()
	var bounds := Rect2(Vector2.ZERO.lerp(REGION_LANDSCAPE_RECT.position, mix),
		(GLOBE_RADII * 2.0).lerp(REGION_LANDSCAPE_RECT.size, mix))
	var center := _clamp_surface_center(_screen_to_world(_view_size() * 0.5), bounds, _camera_scale())
	_camera_offset = -(center - GLOBE_CENTER) * _camera_scale()


func _clamp_surface_center(center: Vector2, bounds: Rect2, surface_scale: float) -> Vector2:
	var half := _view_size() * 0.5 / surface_scale
	var minimum := bounds.position + half
	var maximum := bounds.end - half
	return Vector2(clampf(center.x, minimum.x, maximum.x) if minimum.x <= maximum.x else bounds.get_center().x,
		clampf(center.y, minimum.y, maximum.y) if minimum.y <= maximum.y else bounds.get_center().y)


func _world_to_screen(point: Vector2) -> Vector2:
	return _camera_screen_center() + (point - _camera_origin()) * _camera_scale() + _camera_offset


func _screen_to_world(point: Vector2) -> Vector2:
	return _camera_origin() + (point - _camera_screen_center() - _camera_offset) / _camera_scale()


func _camera_origin() -> Vector2:
	return _organic_scene["origin"] if _is_organic_region() else GLOBE_CENTER


func _camera_screen_center() -> Vector2:
	return expanded_hex_safe_rect().get_center() if _is_organic_region() else _view_size() * 0.5


func _view_size() -> Vector2:
	return Vector2(maxf(size.x, 1.0), maxf(size.y, 1.0))


func _camera_scale() -> float:
	return _scale_for_zoom(_camera_zoom)


func _scale_for_zoom(zoom: float) -> float:
	if _is_organic_region():
		return _expanded_hex_scale_for_zoom(zoom)
	var world_scale := maxf(_view_size().x / float(PANEL_W), _view_size().y / float(PANEL_H)) * zoom
	var region_scale := maxf(_view_size().x / REGION_LANDSCAPE_RECT.size.x,
		_view_size().y / REGION_LANDSCAPE_RECT.size.y) * zoom / QINGHE_REGION_ZOOM
	return lerpf(world_scale, region_scale, smoothstep(REGION_BLEND_START, REGION_BLEND_END, zoom))


func _region_mix() -> float:
	return smoothstep(REGION_BLEND_START, REGION_BLEND_END, _camera_zoom)


func _screen_rect(rect_values: Array) -> Array:
	var world := Rect2(float(rect_values[0]), float(rect_values[1]),
		float(rect_values[2]), float(rect_values[3]))
	var center := _map_position_to_screen(world.get_center())
	var node_size := Vector2(44.0, 22.0).lerp(Vector2(NODE_W, NODE_H), _region_mix())
	if String(_model.get("topology_id", "")) == HEX_TOPOLOGY_ID:
		var fitted_width := clampf(HEX_REGION_HEX_SIZE.x * _expanded_hex_scale() - 6.0, 44.0, NODE_W)
		node_size.x = lerpf(44.0, fitted_width, _region_mix())
		node_size.y = minf(node_size.y, maxf(18.0, HEX_REGION_HEX_SIZE.y * 0.75 * _expanded_hex_scale() - 4.0))
	if _region_mix() < NODE_LABEL_REGION_MIX:
		node_size = Vector2.ONE * MACRO_NODE_SIDE
	return [roundi(center.x - node_size.x * 0.5), roundi(center.y - node_size.y * 0.5),
		roundi(node_size.x), roundi(node_size.y)]


## Macro nodes stay real focus/activation surfaces with their full accessible
## names. Their painted form is a dot; one fixed plaque reads the current place
## and highlighted route without competing with the region entry on the atlas.
func _create_label_presentation() -> void:
	_organic_hit_style = StyleBoxEmpty.new()
	_node_label_style = StyleBoxFlat.new()
	_node_label_style.bg_color = Ui.SURFACE
	_node_label_style.set_corner_radius_all(3)
	_node_focus_style = StyleBoxFlat.new()
	_node_focus_style.bg_color = Color(Ui.SURFACE, 0.32)
	_node_focus_style.set_border_width_all(2)
	_node_focus_style.border_color = Ui.FOCUS
	_macro_node_style = StyleBoxFlat.new()
	_macro_node_style.bg_color = Ui.SURFACE
	_macro_node_style.set_border_width_all(1)
	_macro_node_style.border_color = Ui.LINE
	_macro_node_style.set_corner_radius_all(6)
	_macro_node_style.set_content_margin_all(0.0)
	_macro_current_style = _macro_node_style.duplicate() as StyleBoxFlat
	_macro_current_style.bg_color = Ui.RAISED
	_macro_current_style.border_color = Ui.FOCUS
	_macro_focus_style = _macro_node_style.duplicate() as StyleBoxFlat
	_macro_focus_style.bg_color = Color(0.0, 0.0, 0.0, 0.0)
	_macro_focus_style.border_color = Ui.FOCUS
	_macro_focus_style.set_border_width_all(2)
	_macro_location = Label.new()
	_macro_location.name = "MacroLocation"
	_macro_location.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_macro_location.position = Vector2(8.0, 36.0)
	_macro_location.clip_text = true
	_macro_location.add_theme_font_size_override("font_size", Ui.CAPTION_SIZE)
	_macro_location.add_theme_color_override("font_color", Ui.TEXT)
	var plaque := _node_label_style.duplicate() as StyleBoxFlat
	plaque.set_content_margin_all(5.0)
	_macro_location.add_theme_stylebox_override("normal", plaque)
	add_child(_macro_location)
	_macro_location.visible = false


func _apply_node_label_lod(button: Button, node: Dictionary) -> void:
	if _is_organic_region():
		# Keep the established source-backed hit/focus region, while the actual
		# ground marker is painted below. Names live in one contextual plaque.
		for state in ["normal", "hover", "hover_pressed", "pressed", "disabled", "focus"]:
			button.add_theme_stylebox_override(StringName(state), _organic_hit_style)
		button.add_theme_font_size_override("font_size", 8)
		# Names, including the safe unknown label, live in the context plaque.
		# A painted offer marker keeps hidden routes readable without floating
		# question marks over the neutral shared map surface.
		var tint := Color(0.25, 0.31, 0.26, 0.0)
		for state in ["font_color", "font_hover_color", "font_hover_pressed_color",
				"font_focus_color", "font_pressed_color", "font_disabled_color"]:
			button.add_theme_color_override(StringName(state), tint)
		button.add_theme_constant_override("outline_size", 0)
		return
	var macro := _region_mix() < NODE_LABEL_REGION_MIX
	var style := (_macro_current_style if bool(node["current"]) else _macro_node_style) \
		if macro else _node_label_style
	for state in ["normal", "hover", "pressed", "disabled"]:
		button.add_theme_stylebox_override(StringName(state), style)
	button.add_theme_stylebox_override("focus", _macro_focus_style if macro else _node_focus_style)
	var pending := String(_caravan_route.get("tile_id", "")) == String(node["tile_id"])
	button.add_theme_font_size_override("font_size", 1 if macro else (Ui.CAPTION_SIZE if pending else Ui.BODY_SIZE))
	var alpha := 0.0 if macro else 1.0
	button.add_theme_color_override("font_color", Color(Ui.TEXT, alpha))
	button.add_theme_color_override("font_hover_color", Color(Ui.TEXT, alpha))
	button.add_theme_color_override("font_pressed_color", Color(Ui.FOCUS, alpha))
	button.add_theme_color_override("font_disabled_color", Color(Ui.DISABLED, alpha))
	button.add_theme_constant_override("outline_size", 0 if macro else 1)


func _current_tile_id() -> String:
	for node_v in _model.get("nodes", []):
		var node := node_v as Dictionary
		if bool(node["current"]):
			return String(node["tile_id"])
	return ""


func _update_macro_location() -> void:
	if not is_instance_valid(_macro_location):
		return
	_macro_location.visible = not _model.is_empty() and (_is_organic_region() or _region_mix() < NODE_LABEL_REGION_MIX)
	if not _macro_location.visible:
		return
	var current_name := ""
	var target_name := ""
	var target_id := String(_caravan_route.get("tile_id", _highlighted_tile_id))
	for node_v in _model.get("nodes", []):
		var node := node_v as Dictionary
		if bool(node["current"]):
			current_name = String(node["title_text"])
		elif String(node["tile_id"]) == target_id:
			target_name = String(node["title_text"])
	_macro_location.text = _you_are_here.text + String(SkeletonBattleLog.UI["equip_sep"]) + current_name
	if not target_name.is_empty():
		_macro_location.text += "\n" + String(SkeletonBattleLog.UI["route_selected"]) % target_name
		if not _caravan_route.is_empty():
			_macro_location.text += String(SkeletonBattleLog.UI["equip_sep"]) \
				+ String(SkeletonBattleLog.UI["travel_press_again"])
	_macro_location.size = Vector2(minf(240.0 if _is_organic_region() else 300.0, maxf(_view_size().x - 16.0, 1.0)),
		44.0 if not target_name.is_empty() else 26.0)


## The source lattice has a distinct presentation fit from its full-viewport
## landscape. Reserve the actual chrome/control bands, including on short maps.
func expanded_hex_safe_rect() -> Rect2:
	return Rect2(Vector2(8.0, 36.0), Vector2(maxf(_view_size().x - 16.0, 1.0),
		maxf(_view_size().y - 76.0, 1.0)))


func _expanded_hex_scale() -> float:
	return _expanded_hex_scale_for_zoom(_camera_zoom)


func _expanded_hex_fit(view_size: Vector2) -> float:
	var hull := Vector2(HEX_REGION_HEX_SIZE.x * 5.0, HEX_REGION_HEX_SIZE.y * 4.0)
	return minf(maxf(view_size.x - 16.0, 1.0) / hull.x,
		maxf(view_size.y - 76.0, 1.0) / hull.y)


func _expanded_hex_scale_for_zoom(zoom: float) -> float:
	# One terrain surface zooms from a legible regional overview to its cells.
	# Every zoom step magnifies, including below the old painting blend threshold.
	var overview_fraction := clampf((zoom - CAMERA_MIN_ZOOM) \
		/ (QINGHE_REGION_ZOOM - CAMERA_MIN_ZOOM), 0.0, 1.0)
	return _expanded_hex_fit(_view_size()) * lerpf(0.90, 1.60, overview_fraction) \
		* maxf(zoom / QINGHE_REGION_ZOOM, 1.0)


func _map_position_to_screen(point: Vector2) -> Vector2:
	return _world_to_screen(point)


## Exact points shared by rendering and the viewport-framing regression query.
func playable_hex_screen_points(tile_id: String) -> PackedVector2Array:
	for node_v in _model.get("nodes", []):
		var node := node_v as Dictionary
		if String(node["tile_id"]) != tile_id or not bool(node.get("playable_hex", false)):
			continue
		var hex: Array = node["hex_cell"]
		var axial := Vector2i(int(hex[0]), int(hex[1]))
		var expanded_hex := bool(node.get("expanded_hex", false))
		var center := _map_position_to_screen(expanded_hex_world_center(axial) if expanded_hex \
			else playable_hex_world_center(axial))
		var scale := _expanded_hex_scale() if expanded_hex else _camera_scale()
		var size := (HEX_REGION_HEX_SIZE if expanded_hex else PLAYABLE_HEX_SIZE) * scale
		return _hex_points(Rect2(center - size * 0.5, size))
	return PackedVector2Array()


func _apply_camera() -> void:
	if not is_node_ready():
		return
	for node_v in _model.get("nodes", []):
		var node := node_v as Dictionary
		var button_v: Variant = _buttons.get(String(node["tile_id"]), null)
		if button_v is Button:
			var rect := _screen_rect(node["rect"] as Array)
			# Apply the LOD font before shrinking the actual Control. Its old
			# regional text minimum must not hold a compact macro dot open.
			_apply_node_label_lod(button_v as Button, node)
			(button_v as Button).position = Vector2(float(rect[0]), float(rect[1]))
			(button_v as Button).custom_minimum_size = Vector2(float(rect[2]), float(rect[3]))
			(button_v as Button).size = (button_v as Button).custom_minimum_size
			(button_v as Button).visible = _region_mix() > 0.05 or bool(node["current"]) or bool(node["reachable"])
	_update_macro_location()
	_place_avatar_on_current()
	if not _caravan_route.is_empty():
		_prepare_caravan_preview(String(_caravan_route.get("tile_id", "")))
	_assign_directional_focus()
	_update_camera_controls()
	if is_instance_valid(_region_surface):
		_region_surface.queue_redraw()
	queue_redraw()


func _update_camera_controls() -> void:
	if not is_node_ready():
		return
	_zoom_in.disabled = _requested_zoom() >= CAMERA_MAX_ZOOM
	_zoom_out.disabled = _requested_zoom() <= CAMERA_MIN_ZOOM
	var lod := view_lod()
	_title_world.visible = lod == "world"
	_title_region.visible = lod == "region"
	_title_detail.visible = lod == "detail"
	if _region_entry.has_focus() and _region_mix() >= 0.75:
		_region_focus.grab_focus()
		if _transition_region_focus and _transition_expected_focus == _region_entry:
			_transition_expected_focus = _region_focus
	_region_entry.visible = not _model.is_empty() and _region_mix() < 0.75
	var region_anchor := _world_to_screen(presentation_cell_world_center(
		QINGHE_REGION_CENTER.x, QINGHE_REGION_CENTER.y)) + Vector2(-54.0, 84.0)
	_region_entry.position = Vector2(clampf(region_anchor.x, 16.0, maxf(_view_size().x - 124.0, 16.0)),
		clampf(region_anchor.y, 40.0, maxf(_view_size().y - 72.0, 40.0)))
	var controls: Array[Control] = [_zoom_out, _reset_view, _region_focus, _zoom_in]
	for index in controls.size():
		controls[index].position = Vector2(_view_size().x - 116.0 + index * 28.0,
			_view_size().y - 32.0)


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
	if not is_node_ready():
		return
	if _model.is_empty():
		_avatar.visible = false
		_you_are_here.visible = false
		return
	for node_v in _model["nodes"]:
		var node := node_v as Dictionary
		if not bool(node["current"]):
			continue
		var rect := _screen_rect(node["rect"] as Array)
		var center_x: float = float(rect[0]) + float(rect[2]) / 2.0
		var marker_size := _avatar.size * _avatar.scale
		var marker_x: float = clampf(center_x - marker_size.x / 2.0,
			0.0, maxf(_view_size().x - marker_size.x, 0.0))
		var above_y: float = float(rect[1]) - marker_size.y - 1.0
		var below_y: float = float(rect[1]) + float(rect[3]) + 1.0
		var avatar_y: float = above_y
		if not _marker_position_is_clear(Vector2(marker_x, above_y), marker_size, String(node["tile_id"])):
			avatar_y = below_y
		_avatar.position = Vector2(marker_x, avatar_y)
		_you_are_here.position = Vector2(
			marker_x + marker_size.x + 1.0,
			avatar_y + 2.0)
		_avatar.visible = _region_mix() >= 0.65
		_you_are_here.visible = false
		return
	_avatar.visible = false
	_you_are_here.visible = false


func _marker_position_is_clear(position: Vector2, size: Vector2, current_id: String) -> bool:
	var marker := Rect2(position, size)
	if marker.position.y < 0.0 or marker.end.y > _view_size().y:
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
	if _is_organic_region():
		_draw_organic_region()
		return
	_draw_planet_surface()
	if _region_mix() > 0.0 and is_instance_valid(_region_viewport):
		draw_texture_rect(_region_viewport.get_texture(), Rect2(Vector2.ZERO, _view_size()),
			false, Color(1.0, 1.0, 1.0, _region_mix()))
	var nodes_by_id: Dictionary = {}
	for node_v in _model["nodes"]:
		var node := node_v as Dictionary
		nodes_by_id[String(node["tile_id"])] = node
		if _macro_landscape == null and (_region_mix() < 0.05 or _regional_landscape == null):
			_draw_terrain_field(node)
	if _region_mix() < 0.75:
		for edge_v in _model["edges"]:
			var edge := edge_v as Array
			# The macro atlas identifies a region, rather than drawing its entire
			# local travel graph on top of one small landscape patch.
			if _region_mix() < NODE_LABEL_REGION_MIX and (_caravan_route.is_empty() \
					or not edge.has(String(_caravan_route.get("tile_id", ""))) \
					or not edge.has(_current_tile_id())):
				continue
			var a: Dictionary = nodes_by_id[String(edge[0])]
			var b: Dictionary = nodes_by_id[String(edge[1])]
			_draw_ink_route(route_points(_screen_rect(a["rect"] as Array),
				_screen_rect(b["rect"] as Array)))
	if _region_mix() > 0.05:
		_draw_playable_hexes()
	for node_v in _model["nodes"]:
		_draw_world_marker(node_v as Dictionary)


func _is_organic_region() -> bool:
	return String(_model.get("topology_id", "")) == HEX_TOPOLOGY_ID


## Terrain is the map itself. An unlabelled mist margin is decorative context;
## only the 19 projected cells receive identity, focus and entry controls.
func _draw_organic_region() -> void:
	draw_rect(Rect2(Vector2.ZERO, _view_size()), Color("929b84"))
	var scale := _expanded_hex_scale()
	# Retain the original terrain resource for CanvasItem's deferred draw calls.
	# All cells and anonymous margins use its one authored world-space extent.
	# Travel contacts are not an authored road network. Paint only the selected
	# permitted connection as a navigation hint, keeping the full source graph
	# unchanged for focus, validation and intent consumers.
	var draw_scene := _organic_scene.duplicate(false)
	draw_scene["routes"] = organic_route_presentation()
	OrganicTerrain.paint(self, draw_scene, _map_position_to_screen, scale, ORGANIC_TERRAIN_SURFACE)
	for glyph: Dictionary in organic_landmark_presentation():
		draw_texture_rect_region(ORGANIC_LANDMARK_GLYPHS, glyph["screen_rect"], glyph["source_rect"])
	_draw_playable_hexes()


## Original cartographic glyphs stay wholly within their known source hex.
## No terrain facts or source identities are baked into the shared ground image.
func organic_landmark_presentation() -> Array:
	var glyphs: Array = []
	if not _is_organic_region():
		return glyphs
	for cell: Dictionary in _organic_scene.get("cells", []):
		if bool(cell["redacted"]):
			continue
		var kind := String(cell["landmark"])
		var index := ORGANIC_GLYPH_KINDS.find(kind)
		if index < 0:
			continue
		var world_rect := Rect2(cell["center"] + ORGANIC_GLYPH_OFFSET - ORGANIC_GLYPH_SIZE * 0.5,
			ORGANIC_GLYPH_SIZE)
		glyphs.append({"tile_id": String(cell["tile_id"]), "kind": kind,
			"world_rect": world_rect,
			"source_rect": Rect2(Vector2(index * ORGANIC_GLYPH_SOURCE_SIZE.x, 0.0), ORGANIC_GLYPH_SOURCE_SIZE),
			"screen_rect": Rect2(_map_position_to_screen(world_rect.position),
				ORGANIC_GLYPH_SIZE * _expanded_hex_scale())})
	return glyphs


func organic_route_presentation() -> Array:
	if not _is_organic_region():
		return []
	var target := String(_caravan_route.get("tile_id", _highlighted_tile_id))
	if target.is_empty() or not bool(_enabled_by_id.get(target, false)):
		return []
	var selected := [_current_tile_id(), target]
	selected.sort()
	for route: Dictionary in _organic_scene.get("routes", []):
		if route["source_edge"] == selected:
			return [route.duplicate(true)]
	# A redacted endpoint has no composed road geometry, even when it is a
	# safe, legal travel offer. Its marker and context plaque remain available.
	return []


## The world atlas fills the playfield. Camera movement happens inside this single
## continuous rectangular surface, without a decorative globe or oval viewport.
## It owns no ids, routes, visibility, state, save data, or simulation entropy.
func _draw_planet_surface() -> void:
	draw_rect(Rect2(Vector2.ZERO, _view_size()), Color(0.055, 0.095, 0.11, 1.0))
	_draw_china_concept()


## Samples one continuous, north-up China atlas through the presentation camera.
## The source is presentation-only and contains no ids, routes, or hidden world facts.
func _draw_china_concept() -> void:
	var destination := Rect2(_world_to_screen(GLOBE_CENTER - GLOBE_RADII),
		GLOBE_RADII * 2.0 * _camera_scale())
	draw_texture_rect(_macro_landscape if _macro_landscape != null else CHINA_CONCEPT_ART,
		destination, false, Color.WHITE)
	if _macro_landscape != null:
		for node_v in _model.get("nodes", []):
			var node := node_v as Dictionary
			var tile_id := String(node["tile_id"])
			if bool(node["redacted"]) and MACRO_LANDMARK_FOOTPRINTS.has(tile_id):
				var normalized: Rect2 = MACRO_LANDMARK_FOOTPRINTS[tile_id]
				_draw_cloud_mask(self, Rect2(destination.position + normalized.position * destination.size,
					normalized.size * destination.size))


## Separately authored regional landscape. Display rows alone authorize visible landmarks;
## opaque footprint masks cover unrevealed raster features before any route or node is drawn.
func _draw_regional_landscape(surface: Control) -> void:
	if _is_organic_region():
		return
	var area := regional_surface_rect()
	if _regional_landscape != null:
		surface.draw_texture_rect(_regional_landscape, area, false)
	else:
		surface.draw_rect(Rect2(Vector2.ZERO, _view_size()), Color(0.17, 0.22, 0.18, 1.0))
	for node_v in _model.get("nodes", []):
		var node := node_v as Dictionary
		for footprint in regional_fog_footprints(node):
			var normalized := Rect2((footprint.position - REGION_LANDSCAPE_RECT.position) / REGION_LANDSCAPE_RECT.size,
				footprint.size / REGION_LANDSCAPE_RECT.size)
			var mask := Rect2(area.position + normalized.position * area.size, normalized.size * area.size)
			_draw_cloud_mask(surface, mask)
		if bool(node.get("expanded_hex", false)) and bool(node["redacted"]):
			var points := playable_hex_screen_points(String(node["tile_id"]))
			surface.draw_colored_polygon(points, cloud_core_color(points[0]))


## The micro surface always covers the entire viewport. It is clamped to the independently
## authored region before compositing; no macro pixels or rectangular card edge can surround it.
func regional_surface_rect() -> Rect2:
	var surface_scale := maxf(_camera_scale(), maxf(_view_size().x / REGION_LANDSCAPE_RECT.size.x,
		_view_size().y / REGION_LANDSCAPE_RECT.size.y))
	var center := _clamp_surface_center(_screen_to_world(_view_size() * 0.5),
		REGION_LANDSCAPE_RECT, surface_scale)
	return Rect2(_view_size() * 0.5 + (REGION_LANDSCAPE_RECT.position - center) * surface_scale,
		REGION_LANDSCAPE_RECT.size * surface_scale)


## Opaque cloud cores hide all inspected silhouette ink. Overlapping rounded lobes and
## translucent outer mist remove the rectangular fog boundary without revealing the core.
func _draw_cloud_mask(surface: Control, mask: Rect2) -> void:
	var radius := maxf(minf(mask.size.x, mask.size.y) * 0.22, 6.0)
	var cloud := Color(0.57, 0.63, 0.59, 1.0)
	var lobes: Array[Vector2] = []
	for index in 7:
		var t := float(index) / 6.0
		var shift := sin(float(index) * 2.1) * radius * 0.18
		lobes.append(Vector2(lerpf(mask.position.x, mask.end.x, t), mask.position.y + shift))
		lobes.append(Vector2(lerpf(mask.position.x, mask.end.x, t), mask.end.y - shift))
	for index in 5:
		var t := float(index) / 4.0
		lobes.append(Vector2(mask.position.x, lerpf(mask.position.y, mask.end.y, t)))
		lobes.append(Vector2(mask.end.x, lerpf(mask.position.y, mask.end.y, t)))
	for lobe in lobes:
		surface.draw_circle(lobe, radius * 1.65, Color(cloud, 0.10))
		surface.draw_circle(lobe, radius * 1.32, Color(cloud, 0.24))
	for lobe in lobes:
		surface.draw_circle(lobe, radius, cloud_core_color(lobe))
	var grain := 3.0
	for row in ceili(mask.size.y / grain):
		for column in ceili(mask.size.x / grain):
			var origin := mask.position + Vector2(float(column), float(row)) * grain
			var cell := Rect2(origin, Vector2(minf(grain, mask.end.x - origin.x),
				minf(grain, mask.end.y - origin.y)))
			surface.draw_rect(cell, cloud_core_color(cell.get_center()))


static func cloud_core_color(point: Vector2) -> Color:
	var wave := clampf(0.5 + sin(point.x * 0.09 + point.y * 0.05) * 0.22 \
		+ sin(point.x * 0.037 - point.y * 0.12) * 0.18, 0.0, 1.0)
	return Color(0.43, 0.50, 0.46, 1.0).lerp(Color(0.64, 0.69, 0.64, 1.0), wave)


static func regional_fog_rect(node: Dictionary) -> Rect2:
	var rect: Array = node["rect"]
	var center := Vector2(float(rect[0]) + float(rect[2]) * 0.5,
		float(rect[1]) + float(rect[3]) * 0.5)
	return Rect2(center - FOG_FOOTPRINT * 0.5, FOG_FOOTPRINT)


## A changed display coordinate cannot uncover a fixed raster silhouette at its old anchor.
## Mask the authored location on redaction or coordinate drift; masks never authorize an action.
static func regional_fog_footprints(node: Dictionary) -> Array[Rect2]:
	var out: Array[Rect2] = []
	var projected := regional_fog_rect(node)
	var cell: Vector2i = QINGHE_ATOMIC_CELLS.get(String(node["tile_id"]), Vector2i(-1, -1))
	var drifted := cell.x < 0
	if cell.x >= 0:
		var authored_center := presentation_cell_world_center(cell.x, cell.y)
		var source_cell: Array = node.get("atomic_cell", [])
		if source_cell.size() == 2:
			drifted = authored_center.distance_to(presentation_cell_world_center(
				int(source_cell[0]), int(source_cell[1]))) > 1.0
		var normalized: Rect2 = REGION_LANDMARK_FOOTPRINTS[String(node["tile_id"])]
		var raster := Rect2(REGION_LANDSCAPE_RECT.position + normalized.position * REGION_LANDSCAPE_RECT.size,
			normalized.size * REGION_LANDSCAPE_RECT.size)
		if bool(node["redacted"]) or drifted:
			out.append(raster)
	if bool(node["redacted"]) and drifted and not out.has(projected) \
			and not bool(node.get("expanded_hex", false)):
		out.append(projected)
	return out


## Interactive cells come from the projected source graph. The generated atlas
## below remains a detached map preview and is not drawn as playable land.
func _draw_playable_hexes() -> void:
	var scale := _camera_scale()
	var alpha := clampf((_region_mix() - 0.05) / 0.55, 0.0, 1.0)
	var drawn_edges: Dictionary = {}
	for node_v in _model.get("nodes", []):
		var node := node_v as Dictionary
		if not bool(node.get("playable_hex", false)):
			continue
		var expanded_hex := bool(node.get("expanded_hex", false))
		var points := playable_hex_screen_points(String(node["tile_id"]))
		if expanded_hex:
			var presentation := organic_cell_presentation(String(node["tile_id"]))
			# Shared known edges are drawn once. Unknown/unknown interior edges
			# have no permanent ink; their cells join one opaque neutral field.
			if bool(presentation["grid_visible"]):
				var axial: Array = node["hex_cell"]
				var source_center := expanded_hex_world_center(Vector2i(int(axial[0]), int(axial[1])))
				var source_points := _hex_points(Rect2(source_center - HEX_REGION_HEX_SIZE * 0.5,
					HEX_REGION_HEX_SIZE))
				for index in points.size():
					var start := points[index]
					var finish := points[(index + 1) % points.size()]
					var source_start := source_points[index]
					var source_finish := source_points[(index + 1) % source_points.size()]
					if source_start.x > source_finish.x \
							or (source_start.x == source_finish.x and source_start.y > source_finish.y):
						var swap := source_start
						source_start = source_finish
						source_finish = swap
					# Deduplicate the exact shared source edge, independently of
					# screen interpolation, pan, scale or viewport size.
					var key := [source_start, source_finish]
					if not drawn_edges.has(key):
						drawn_edges[key] = true
						draw_line(start, finish, Color(0.25, 0.29, 0.23, 0.20), 0.6, true)
			if bool(presentation["outline_visible"]):
				var edge := Color("e7c477") if bool(presentation["current"]) else Color("f1d8a0")
				draw_polyline(PackedVector2Array(Array(points) + [points[0]]), edge, 1.25, true)
			if bool(presentation["marker_visible"]):
				var center: Vector2 = presentation["center"]
				var highlighted := bool(presentation["marker_highlighted"])
				var radius := 3.0 if highlighted else 1.8
				var color := Color("f5dea0") if highlighted else Color("c8c7a5")
				var diamond := PackedVector2Array([center + Vector2(0, -radius),
					center + Vector2(radius, 0), center + Vector2(0, radius),
					center + Vector2(-radius, 0), center + Vector2(0, -radius)])
				draw_polyline(diamond, color, 0.9, true)
			continue
		var shadow := PackedVector2Array()
		for point in points:
			shadow.append(point + Vector2(0.0, 4.0 * scale))
		draw_colored_polygon(shadow, Color(0.045, 0.055, 0.045, 0.24 * alpha))
		var redacted := bool(node["redacted"])
		var base := Color(0.13, 0.17, 0.15, alpha if expanded_hex else 0.88 * alpha) if redacted \
			else Color(0.15, 0.21, 0.16, (0.25 if bool(node["current"]) else 0.14) * alpha)
		draw_colored_polygon(points, base)
		# The regional painting remains continuous through known hexes. Terrain
		# cutouts would repeat landmarks at the wrong positions on this source graph.
		var outline := Color(0.39, 0.42, 0.38, 0.88 * alpha)
		if bool(node["reachable"]):
			outline = Color(0.79, 0.78, 0.60, alpha)
		if bool(node["current"]):
			outline = Color(0.98, 0.79, 0.38, alpha)
		draw_polyline(PackedVector2Array(Array(points) + [points[0]]), outline,
			2.4 if bool(node["current"]) else 1.6, true)


## This is the actual overlay policy used above, not a source permission.
## Safe unknown offers retain visible focus without exposing a name or biome.
func organic_cell_presentation(tile_id: String) -> Dictionary:
	if not _is_organic_region():
		return {}
	for node_v in _model.get("nodes", []):
		var node := node_v as Dictionary
		if String(node["tile_id"]) != tile_id:
			continue
		var points := playable_hex_screen_points(tile_id)
		var center := Vector2.ZERO
		for point in points:
			center += point
		center /= float(points.size())
		var current := bool(node["current"])
		var highlighted := tile_id == _highlighted_tile_id \
			or tile_id == String(_caravan_route.get("tile_id", ""))
		return {"points": points, "center": center,
			"grid_visible": not bool(node["redacted"]),
			"outline_visible": current or highlighted,
			"marker_visible": current or bool(node["enabled"]),
			"marker_highlighted": current or highlighted,
			"redacted": bool(node["redacted"]), "current": current}
	return {}


func _draw_regional_cell_selection() -> void:
	for row in DUMMY_ROWS:
		for col in DUMMY_COLUMNS:
			var selected := _selected_atomic_cell == Vector2i(col, row)
			if view_lod() != "detail" and not selected:
				continue
			var center := _world_to_screen(presentation_cell_world_center(col, row))
			if not Rect2(-DUMMY_CELL_SIZE, _view_size() + DUMMY_CELL_SIZE * 2.0).has_point(center):
				continue
			var cell_size := DUMMY_CELL_SIZE * _camera_scale()
			var points := _hex_points(Rect2(center - cell_size * 0.5, cell_size))
			if view_lod() == "detail":
				_draw_hex_grid_edges(points, row, col, "world", 0.10)
			if selected:
				draw_polyline(PackedVector2Array(Array(points) + [points[0]]),
					Color("ffd27a"), 2.0, false)


## Retained read-only atlas preview for diagnostic callers. The product map draws
## only source-backed hexes; these generated cells grant no entry or travel action.
func _draw_dummy_world() -> void:
	var lod := view_lod()
	for row in DUMMY_ROWS:
		for col in DUMMY_COLUMNS:
			var world_center := presentation_cell_world_center(col, row)
			var center := _world_to_screen(world_center)
			if not Rect2(-DUMMY_CELL_SIZE, _view_size() \
					+ DUMMY_CELL_SIZE * 2.0).has_point(center):
				continue
			var size := DUMMY_CELL_SIZE * _camera_scale()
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


static func playable_hex_world_center(hex_cell: Vector2i) -> Vector2:
	return PLAYABLE_HEX_ORIGIN + Vector2(
		PLAYABLE_HEX_SIZE.x * (float(hex_cell.x) + float(hex_cell.y) * 0.5),
		PLAYABLE_HEX_SIZE.y * 0.75 * float(hex_cell.y))


## Source axial coordinates share the same north-up direction vocabulary as the
## legacy region, with a smaller pitch fitting all radius-two cells in one view.
static func expanded_hex_world_center(hex_cell: Vector2i) -> Vector2:
	return REGION_LANDSCAPE_RECT.get_center() + Vector2(
		HEX_REGION_HEX_SIZE.x * (float(hex_cell.x) + float(hex_cell.y) * 0.5),
		HEX_REGION_HEX_SIZE.y * 0.75 * float(hex_cell.y))


func atomic_cell_at_screen(screen_point: Vector2) -> Vector2i:
	var world_point := _screen_to_world(screen_point)
	var row := roundi((world_point.y - 10.0) / 5.6)
	if row < 0 or row >= DUMMY_ROWS:
		return Vector2i(-1, -1)
	var row_offset := 4.05 if row % 2 == 1 else 0.0
	var col := roundi((world_point.x + 2.0 - row_offset) / 8.1)
	if col < 0 or col >= DUMMY_COLUMNS:
		return Vector2i(-1, -1)
	if not Rect2(Vector2.ZERO, _view_size()).has_point(screen_point):
		return Vector2i(-1, -1)
	return Vector2i(col, row)


## Retained direct preview API for visual tooling. Product pointer/controller input
## only activates the seven source-backed hex buttons, never these generated cells.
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
			if not Rect2(-DUMMY_CELL_SIZE, _view_size() \
					+ DUMMY_CELL_SIZE * 2.0).has_point(center):
				continue
			var area := Rect2(center - DUMMY_CELL_SIZE * _camera_scale() * 0.5,
				DUMMY_CELL_SIZE * _camera_scale())
			var points := _hex_points(area)
			var uvs := PackedVector2Array()
			for point in points:
				var local := (point - center) / _camera_scale() + ground - origin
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
	if _region_mix() >= 0.75 and bool(node.get("playable_hex", false)):
		return
	if _region_mix() <= 0.05 and not bool(node["current"]) and not bool(node["reachable"]):
		return
	if _region_mix() < NODE_LABEL_REGION_MIX:
		return # Compact actionable dots carry the macro hierarchy; no stacked site icons.
	var rect := _screen_rect(node["rect"] as Array)
	var center := Rect2(rect[0], rect[1], rect[2], rect[3]).get_center() - Vector2(0.0, 16.0)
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


func focus_current_hex() -> bool:
	if _model.is_empty():
		return false
	for node_v in _model["nodes"]:
		var node := node_v as Dictionary
		if bool(node["current"]):
			return focus_tile(String(node["tile_id"]))
	return false


func focus_tile(tile_id: String) -> bool:
	var button: Variant = _buttons.get(tile_id, null)
	if not (button is Button) or not bool(_focusable_by_id.get(tile_id, false)):
		return false
	if (button as Button).disabled or (button as Button).focus_mode == Control.FOCUS_NONE:
		return false
	_reveal_focused_node(button as Button)
	(button as Button).grab_focus()
	return (button as Button).has_focus()


func _reveal_focused_node(button: Button) -> void:
	var bounds := Rect2(Vector2(16.0, 40.0), _view_size() - Vector2(32.0, 82.0))
	var node_rect := button.get_rect()
	if _is_organic_region():
		bounds = expanded_hex_safe_rect()
		var polygon := playable_hex_screen_points(String(button.get_meta("tile_id", "")))
		if not polygon.is_empty():
			node_rect = Rect2(polygon[0], Vector2.ZERO)
			for point in polygon:
				node_rect = node_rect.expand(point)
	var correction := Vector2.ZERO
	if node_rect.position.x < bounds.position.x:
		correction.x = bounds.position.x - node_rect.position.x
	elif node_rect.end.x > bounds.end.x:
		correction.x = bounds.end.x - node_rect.end.x
	if node_rect.position.y < bounds.position.y:
		correction.y = bounds.position.y - node_rect.position.y
	elif node_rect.end.y > bounds.end.y:
		correction.y = bounds.end.y - node_rect.end.y
	if correction != Vector2.ZERO:
		pan_camera(correction)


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
	(button_v as Button).text += "\n" \
		+ String(SkeletonBattleLog.UI["travel_press_again"])
	_apply_camera()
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
	_apply_camera()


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
		var node := nodes_by_id[tile_id] as Dictionary
		button.accessibility_name = (String(node["title_text"]) + " · " \
			+ (String(SkeletonBattleLog.QINGHE_TOWN_TEXT["enter_button"]) \
			if bool(node["entry_enabled"]) else String(SkeletonBattleLog.UI["local_entry_blocked_short"]))) \
			if bool(node["current"]) else ""
		button.accessibility_description = ""
		button.tooltip_text = String(SkeletonBattleLog.UI["local_entry_blocked"]) \
			if bool(node["current"]) and not bool(node["entry_enabled"]) else \
			("" if bool(node["redacted"]) else button.text)
		if not _descriptions_by_id.has(tile_id):
			continue
		var description := String(_descriptions_by_id[tile_id])
		button.accessibility_name = description
		if not bool(node["redacted"]):
			button.tooltip_text = description
		if bool(node["current"]) and not bool(node["entry_enabled"]):
			button.tooltip_text = String(SkeletonBattleLog.UI["local_entry_blocked"])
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
	_focusable_by_id.clear()
	if _model.is_empty():
		_place_avatar_on_current()
		_update_macro_location()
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
		button.set_meta("hex_role", "current" if bool(node["current"]) else \
			("route" if bool(node["reachable"]) else "site"))
		button.position = Vector2(int(rect[0]), int(rect[1]))
		button.size = Vector2(int(rect[2]), int(rect[3]))
		button.custom_minimum_size = button.size
		button.text = String(node["title_text"])
		button.clip_text = true
		button.tooltip_text = "" if bool(node["redacted"]) else \
			String(node["title_text"]) + String(SkeletonBattleLog.UI["equip_sep"]) \
			+ String(node["visibility_text"])
		button.theme_type_variation = &"MapNodeButton"
		button.add_theme_color_override("font_outline_color", Color("17150f"))
		_apply_node_label_lod(button, node)
		button.icon = null # Ground artwork belongs to the atomic field, not the label.
		button.add_theme_constant_override("icon_max_width", 20)
		button.expand_icon = false
		var can_focus: bool = bool(node["entry_enabled"]) or bool(node["enabled"])
		button.disabled = not can_focus
		button.focus_mode = Control.FOCUS_ALL if can_focus else Control.FOCUS_NONE
		button.accessibility_name = (String(node["title_text"]) + " · " \
			+ (String(SkeletonBattleLog.QINGHE_TOWN_TEXT["enter_button"]) \
			if can_focus else String(SkeletonBattleLog.UI["local_entry_blocked_short"]))) \
			if bool(node["current"]) else ""
		if bool(node["current"]) and not can_focus:
			button.tooltip_text = String(SkeletonBattleLog.UI["local_entry_blocked"])
		button.accessibility_description = ""
		if bool(node["current"]):
			button.self_modulate = Color("f2d58a") if can_focus else Color("aaa99d")
		elif bool(node["redacted"]):
			button.self_modulate = Color("888888")
		button.pressed.connect(_on_node_pressed.bind(id))
		button.focus_entered.connect(_on_node_highlighted.bind(id))
		button.mouse_entered.connect(_on_node_highlighted.bind(id))
		button.focus_exited.connect(_on_node_unhighlighted.bind(id))
		button.mouse_exited.connect(_on_node_unhighlighted.bind(id))
		_canvas.add_child(button)
		_buttons[id] = button
		_enabled_by_id[id] = bool(node["enabled"])
		_focusable_by_id[id] = can_focus

	_apply_camera()
	if not previous_focus.is_empty():
		if not focus_tile(previous_focus):
			focus_first_reachable()


func _assign_directional_focus() -> void:
	for from_id_v in _buttons:
		var from_id := String(from_id_v)
		if not bool(_focusable_by_id.get(from_id, false)):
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
		if id == from_id or not bool(_focusable_by_id.get(id, false)):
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
		var distance := absi(int(delta.x)) + absi(int(delta.y))
		if String(_model.get("topology_id", "")) == HEX_TOPOLOGY_ID:
			# Cardinal input prioritizes the screen axis. With a six-neighbor
			# lattice, the slightly shorter diagonal must not steal Right/Left.
			var primary := absf(delta.dot(direction))
			var perpendicular := absf(delta.dot(Vector2(-direction.y, direction.x)))
			distance = roundi(primary + 2.0 * perpendicular)
		candidates.append({
			"button": button,
			"distance": distance,
			"row": int(button.position.y),
			"col": int(button.position.x),
			"tile_id": id,
		})
	if candidates.is_empty():
		return null
	candidates.sort_custom(_focus_less)
	return (candidates[0] as Dictionary)["button"]


func _on_node_pressed(tile_id: String) -> void:
	if _model.is_empty():
		push_error("WorldMapPanel: rejected press for missing model")
		return
	for node_v in _model["nodes"]:
		var node := node_v as Dictionary
		if String(node["tile_id"]) == tile_id and bool(node["current"]):
			if not bool(node["entry_enabled"]):
				return
			focus_tile(tile_id)
			current_hex_enter_requested.emit(tile_id)
			return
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
		if String(node["tile_id"]) == tile_id and (bool(node["current"]) or bool(node["reachable"])):
			_highlighted_tile_id = tile_id
			_update_macro_location()
			queue_redraw()
			var button: Variant = _buttons.get(tile_id)
			if button is Button and (button as Button).has_focus():
				_reveal_focused_node(button as Button)
			if bool(node["reachable"]):
				action_highlighted.emit(tile_id)
			return


func _on_node_unhighlighted(tile_id: String) -> void:
	var button_v: Variant = _buttons.get(tile_id)
	if _highlighted_tile_id == tile_id and button_v is Button and not (button_v as Button).has_focus():
		_highlighted_tile_id = ""
		_update_macro_location()
		queue_redraw()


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
