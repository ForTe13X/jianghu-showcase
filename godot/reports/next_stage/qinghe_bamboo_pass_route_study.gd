extends Control
## Review-only composition study for the Qinghe encounter region.
## Paths, activity markers, vegetation, and sightlines are planning overlays;
## this scene does not define collision, traversal, or persistent world state.

const TILE_SIZE := 64.0
const REGION_SIZE := Vector2(2048.0, 1152.0)
const MAP_ORIGIN := Vector2(22.0, 106.0)
const MAP_SCALE := 0.46875
const ATLAS_PATH := "res://labs/skeleton_lab/assets/encounter_tiles/qinghe_forest_road_64.png"
const DISTRICT_PATH := "res://labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png"
const PROP_PATHS := {
	"bamboo": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/bamboo_grove_160.png",
	"canopy": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/woodland_canopy_192.png",
	"rock": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/mossy_outcrop_128x112.png",
	"pond": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/woodland_pond_192x144.png",
	"farm": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/farmstead_192.png",
}
const PROPS := [
	["bamboo", Vector2(18, 24)], ["bamboo", Vector2(172, 34)],
	["bamboo", Vector2(310, 22)], ["canopy", Vector2(468, 42)],
	["bamboo", Vector2(64, 162)], ["bamboo", Vector2(194, 276)],
	["bamboo", Vector2(80, 416)], ["bamboo", Vector2(350, 482)],
	["bamboo", Vector2(530, 208)],
	["farm", Vector2(1450, 92)], ["farm", Vector2(1700, 280)],
	["canopy", Vector2(1420, 510)], ["pond", Vector2(172, 788)],
	["pond", Vector2(432, 930)], ["bamboo", Vector2(110, 986)],
	["rock", Vector2(1470, 724)], ["rock", Vector2(1710, 656)],
	["rock", Vector2(1810, 920)], ["canopy", Vector2(1320, 1000)],
]

var _atlas: Texture2D
var _district: Texture2D
var _props: Dictionary = {}
var _font: Font


func _ready() -> void:
	_atlas = load(ATLAS_PATH) as Texture2D
	_district = load(DISTRICT_PATH) as Texture2D
	_font = get_theme_default_font()
	for kind_value in PROP_PATHS:
		var kind := String(kind_value)
		_props[kind] = load(String(PROP_PATHS[kind])) as Texture2D
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	queue_redraw()


func _draw() -> void:
	draw_set_transform(Vector2.ZERO, 0.0, Vector2(0.5, 0.5))
	draw_rect(Rect2(Vector2.ZERO, size * 2.0), Color("0a100f"))
	draw_rect(Rect2(0, 0, size.x * 2.0, 76), Color("101917"))
	draw_line(Vector2(0, 76), Vector2(size.x * 2.0, 76), Color("b3935c"), 2.0)
	draw_string(_font, Vector2(24, 36), "QINGHE BAMBOO PASS  /  ROUTE STUDY", HORIZONTAL_ALIGNMENT_LEFT, -1, 24, Color("ead9b7"))
	draw_string(_font, Vector2(24, 61), "32 × 18 cells  ·  64 px native grid  ·  central district kept at 1:1", HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color("9fb0a4"))

	if _atlas == null or _district == null:
		draw_string(_font, Vector2(24, 130), "Required PixelLab terrain assets did not load.", HORIZONTAL_ALIGNMENT_LEFT, -1, 20, Color("ff9b87"))
		return

	draw_set_transform(MAP_ORIGIN * 0.5, 0.0, Vector2(MAP_SCALE * 0.5, MAP_SCALE * 0.5))
	_draw_region()
	draw_set_transform(Vector2.ZERO, 0.0, Vector2(0.5, 0.5))
	_draw_review_panel()
	draw_rect(Rect2(18, 102, 968, 548), Color("d2bd91"), false, 2.0)
	draw_string(_font, Vector2(22, 681), "Existing PixelLab production art · routes and markers are planning overlays · no collision or sightline claim", HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color("b0b8ad"))
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


func _draw_region() -> void:
	for y in range(18):
		for x in range(32):
			var shade := 0.94 + float(posmod(x * 17 + y * 29, 7)) * 0.012
			var tint := Color(shade * 0.84, shade * 0.94, shade * 0.85, 1.0)
			draw_texture_rect_region(_atlas, Rect2(x * TILE_SIZE, y * TILE_SIZE, TILE_SIZE, TILE_SIZE), Rect2(128, 128, TILE_SIZE, TILE_SIZE), tint)

	# Biome blocks are low-opacity planning guides beneath the existing props.
	draw_rect(Rect2(0, 0, 690, 545), Color(0.08, 0.20, 0.12, 0.25))
	draw_rect(Rect2(1350, 86, 698, 486), Color(0.62, 0.48, 0.20, 0.18))
	draw_rect(Rect2(0, 770, 714, 382), Color(0.08, 0.34, 0.38, 0.25))
	draw_rect(Rect2(1375, 696, 673, 456), Color(0.34, 0.34, 0.30, 0.24))
	_draw_field_rows()
	_draw_props()
	draw_texture_rect(_district, Rect2(680, 384, 688, 384), false)
	_draw_district_edge_props()

	# The smooth strokes are route intent only. The final route must use the
	# reviewed atlas transitions and its walkability must be tested separately.
	_draw_road(PackedVector2Array([
		Vector2(1024, -20), Vector2(1024, 242), Vector2(1024, 408),
		Vector2(1024, 780), Vector2(1024, 1170),
	]), 62.0)
	_draw_road(PackedVector2Array([
		Vector2(1024, 242), Vector2(910, 222), Vector2(780, 232), Vector2(652, 270),
		Vector2(550, 326), Vector2(508, 394), Vector2(560, 466), Vector2(676, 514),
		Vector2(802, 507), Vector2(916, 454), Vector2(1024, 408),
	]), 46.0)
	_draw_road(PackedVector2Array([
		Vector2(1024, 242), Vector2(1125, 250), Vector2(1255, 218), Vector2(1405, 224), Vector2(1550, 278),
		Vector2(1664, 362), Vector2(1690, 450), Vector2(1610, 516), Vector2(1480, 532),
		Vector2(1345, 492), Vector2(1210, 432), Vector2(1125, 386), Vector2(1024, 408),
	]), 46.0)
	_draw_road(PackedVector2Array([
		Vector2(1024, 780), Vector2(916, 824), Vector2(812, 878), Vector2(690, 912),
		Vector2(560, 922), Vector2(438, 892), Vector2(358, 830), Vector2(364, 770),
		Vector2(456, 728), Vector2(584, 732), Vector2(714, 760), Vector2(844, 776),
		Vector2(960, 740),
	]), 42.0)
	_draw_road(PackedVector2Array([
		Vector2(1024, 780), Vector2(1082, 786), Vector2(1200, 832), Vector2(1355, 900), Vector2(1510, 952),
		Vector2(1640, 936), Vector2(1740, 864), Vector2(1740, 798), Vector2(1642, 754),
		Vector2(1510, 760), Vector2(1372, 788), Vector2(1224, 770), Vector2(1090, 730), Vector2(1024, 780),
	]), 42.0)
	_draw_patrol_route(PackedVector2Array([
		Vector2(390, 318), Vector2(424, 258), Vector2(520, 232), Vector2(610, 276),
		Vector2(624, 354), Vector2(552, 398), Vector2(450, 380), Vector2(390, 318),
	]))

	_draw_zone_label(Vector2(86, 252), "BAMBOO COVER")
	_draw_zone_label(Vector2(1420, 326), "EASTERN FIELDS")
	_draw_zone_label(Vector2(92, 1100), "SOUTHWEST WETLAND")
	_draw_zone_label(Vector2(1486, 1112), "ROCKY SLOPES")
	_draw_marker(Vector2(884, 330), 1)
	_draw_marker(Vector2(512, 324), 2)
	_draw_marker(Vector2(1568, 438), 3)
	_draw_marker(Vector2(474, 884), 4)
	_draw_marker(Vector2(1640, 824), 5)
	_draw_marker(Vector2(1834, 1048), 6)
	_draw_exit(Vector2(1024, 46), true)
	_draw_exit(Vector2(1024, 1104), false)


func _draw_field_rows() -> void:
	for row in range(5):
		var y := 150.0 + float(row) * 74.0
		draw_line(Vector2(1400, y), Vector2(1992, y + 20), Color(0.82, 0.68, 0.35, 0.30), 5.0)
		draw_line(Vector2(1412, y + 26), Vector2(1984, y + 46), Color(0.82, 0.68, 0.35, 0.22), 3.0)


func _draw_props() -> void:
	for placement: Array in PROPS:
		var kind := String(placement[0])
		var texture := _props.get(kind, null) as Texture2D
		if texture == null:
			continue
		var point := placement[1] as Vector2
		draw_texture_rect(texture, Rect2(point, texture.get_size()), false)


func _draw_district_edge_props() -> void:
	for placement: Array in [
		["bamboo", Vector2(606, 330)], ["canopy", Vector2(1272, 330)],
		["bamboo", Vector2(614, 694)], ["canopy", Vector2(1280, 688)],
	]:
		var texture := _props.get(String(placement[0]), null) as Texture2D
		if texture != null:
			draw_texture_rect(texture, Rect2(placement[1] as Vector2, texture.get_size()), false)


func _draw_road(points: PackedVector2Array, width: float) -> void:
	var route_width := clampf(width * 0.20, 8.0, 14.0)
	draw_polyline(points, Color(0.08, 0.10, 0.08, 0.72), route_width + 4.0, true)
	draw_polyline(points, Color(0.88, 0.72, 0.43, 0.94), route_width, true)


func _draw_patrol_route(points: PackedVector2Array) -> void:
	var color := Color(0.90, 0.78, 0.46, 0.90)
	for index in range(points.size() - 1):
		var start := points[index]
		var finish := points[index + 1]
		var vector := finish - start
		var length := vector.length()
		if length <= 0.001:
			continue
		var direction := vector / length
		var cursor := 0.0
		while cursor < length:
			var dash_end := minf(cursor + 18.0, length)
			draw_line(start + direction * cursor, start + direction * dash_end, color, 5.0, true)
			cursor += 31.0


func _draw_zone_label(point: Vector2, label: String) -> void:
	draw_string(_font, point, label, HORIZONTAL_ALIGNMENT_LEFT, -1, 25, Color(0.84, 0.83, 0.68, 0.76))


func _draw_marker(point: Vector2, index: int) -> void:
	draw_circle(point, 25.0, Color(0.06, 0.09, 0.08, 0.95))
	draw_circle(point, 20.0, Color("dfbd76"))
	draw_string(_font, Vector2(point.x - 7.5, point.y + 8.0), str(index), HORIZONTAL_ALIGNMENT_LEFT, -1, 24, Color("22251c"))


func _draw_exit(point: Vector2, north: bool) -> void:
	var direction := -1.0 if north else 1.0
	draw_line(point + Vector2(0, 18 * direction), point - Vector2(0, 18 * direction), Color("f0d799"), 8.0, true)
	var tip := point + Vector2(0, 28 * direction)
	var wing := point + Vector2(16, 8 * direction)
	var other_wing := point + Vector2(-16, 8 * direction)
	draw_colored_polygon(PackedVector2Array([tip, wing, other_wing]), Color("f0d799"))


func _draw_review_panel() -> void:
	var panel := Rect2(1004, 96, 258, 554)
	draw_rect(panel, Color("111916"))
	draw_rect(panel, Color("88734f"), false, 2.0)
	draw_string(_font, Vector2(1022, 128), "ROUTE KEY", HORIZONTAL_ALIGNMENT_LEFT, -1, 19, Color("ead9b7"))
	draw_string(_font, Vector2(1022, 157), "continuous north–south spine", HORIZONTAL_ALIGNMENT_LEFT, -1, 13, Color("aab8a9"))
	var rows := [
		["1", "Clue before junction"], ["2", "Bamboo patrol loop"],
		["3", "Eastern forage"], ["4", "Wetland forage"],
		["5", "Visible battle pocket"], ["6", "Cache beyond sightline"],
	]
	for index in rows.size():
		var y := 210.0 + float(index) * 50.0
		draw_circle(Vector2(1038, y - 5), 13.0, Color("dfbd76"))
		draw_string(_font, Vector2(1034, y), String(rows[index][0]), HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color("22251c"))
		draw_string(_font, Vector2(1060, y), String(rows[index][1]), HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color("d0d6c8"))
	draw_line(Vector2(1022, 535), Vector2(1244, 535), Color("564f3c"), 1.0)
	draw_string(_font, Vector2(1022, 566), "EXISTING ASSETS", HORIZONTAL_ALIGNMENT_LEFT, -1, 13, Color("d7c38f"))
	draw_string(_font, Vector2(1022, 590), "Wang road atlas · grove · pond", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color("aab8a9"))
	draw_string(_font, Vector2(1022, 611), "farm · rock · canopy · district", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color("aab8a9"))
	draw_string(_font, Vector2(1022, 635), "Planning study only", HORIZONTAL_ALIGNMENT_LEFT, -1, 13, Color("e5c276"))
