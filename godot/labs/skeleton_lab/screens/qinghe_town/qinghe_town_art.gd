class_name QingheTownArt
extends RefCounted
## Presentation-only native-art painter for the continuous Qinghe compound.
##
## Reads `QingheTownLayout` geometry and draws onto a caller CanvasItem. It owns no
## state, emits nothing, and never feeds collision, focus or snapshots: every
## decision here is a pure function of authored cells, so the same town always
## paints the same pixels. Variation uses a coordinate hash, never RngService or
## global random (presentation must not advance or depend on gameplay streams).

const CELL := QingheTownLayout.CELL_SIZE
const ROOT := "res://labs/skeleton_lab/assets/qinghe_town_v3/"

const GRASS_WANG: Texture2D = preload(ROOT + "terrain_dirt_grass_wang16.png")
const GROUND_DETAILS: Texture2D = preload(ROOT + "ground_details_64.png")
const PROPS: Texture2D = preload(ROOT + "props_street_32.png")
const DECOR: Texture2D = preload(ROOT + "decor_48x64.png")
const TREES: Texture2D = preload(ROOT + "trees_64x80.png")
const STALLS: Texture2D = preload(ROOT + "stalls_64.png")
const WALL: Texture2D = preload(ROOT + "town_wall_64x48.png")
const PORCH: Texture2D = preload(ROOT + "porch_48.png")
const FLOORS: Texture2D = preload(ROOT + "floors_16.png")
const YARD: Texture2D = preload(ROOT + "yard_32x48.png")
const FURNITURE: Texture2D = preload(ROOT + "furniture_32.png")
const BOATS: Texture2D = preload(ROOT + "boats_80x40.png")
const FOCUS := Color("f2cf7a")
const BUILDING_ART := {
	"qinghe.yunshang_cloth": preload(ROOT + "building_yunshang_cloth.png"),
	"qinghe.huichun_clinic": preload(ROOT + "building_huichun_clinic.png"),
	"qinghe.east_teahouse": preload(ROOT + "building_east_teahouse.png"),
	"qinghe.sihai_inn": preload(ROOT + "building_sihai_inn.png"),
	"qinghe.post_station": preload(ROOT + "building_post_station.png"),
	"qinghe.six_doors": preload(ROOT + "building_six_doors.png"),
	"qinghe.south_residence": preload(ROOT + "house_residence.png"),
}
## Non-enterable street fabric. Each texture is drawn into its scenery `solid`
## rect at exactly 16px per cell, so a house art file's pixel size IS its
## footprint: 192x176 = 12x11 cells, 96x176 = 6x11, and so on. Adding a house
## art of a size that is not a multiple of 16 would silently stretch it.
const HOUSE_ART := {
	"residence": preload(ROOT + "house_residence.png"),
	"granary": preload(ROOT + "house_granary.png"),
	"school": preload(ROOT + "house_school.png"),
	"shops_row": preload(ROOT + "house_shops_row.png"),
	"wineshop": preload(ROOT + "house_wineshop.png"),
	"smithy": preload(ROOT + "house_smithy.png"),
	"compound": preload(ROOT + "house_compound.png"),
	"shop_narrow": preload(ROOT + "house_shop_narrow.png"),
	"dwelling": preload(ROOT + "house_dwelling.png"),
}
## Interior floor tile column in floors_16.png per enterable site.
const FLOOR_TILE := {
	"qinghe.yunshang_cloth": 4, "qinghe.huichun_clinic": 0, "qinghe.east_teahouse": 7,
	"qinghe.sihai_inn": 4, "qinghe.post_station": 15, "qinghe.six_doors": 13,
	"qinghe.south_residence": 4,
}

const SHADOW := Color(0.08, 0.06, 0.05, 0.28)
const WALL_TOP := Color("3b2a20")
const WALL_TOP_LIGHT := Color("5d4331")
const WALL_FACE := Color("d9ccb0")
const WALL_FACE_SHADE := Color("b8a988")
const WALL_BEAM := Color("5a3b28")
const INTERIOR_DIM := Color(0.04, 0.03, 0.05, 0.55)
const PLAQUE_BG := Color("2a1d16")
const PLAQUE_EDGE := Color("c79a4a")
const PLAQUE_TEXT := Color("f4e2b8")

static var _ground: ImageTexture = null


## One-time bake of the whole exterior ground (grass/dirt dual-grid + flagstone
## roads). Cached across screen instances because the geometry is a closed const.
static func ground_texture() -> Texture2D:
	if _ground == null:
		_ground = ImageTexture.create_from_image(_bake_ground())
	return _ground


static func _hash(x: int, y: int, salt: int = 0) -> int:
	var h := (x * 374761393 + y * 668265263 + salt * 2147483647) & 0x7fffffff
	h = ((h ^ (h >> 13)) * 1274126177) & 0x7fffffff
	return h ^ (h >> 16)


static func _cell_is_road(cell: Vector2i) -> bool:
	var clamped := Vector2i(clampi(cell.x, 0, QingheTownLayout.GRID_SIZE.x - 1),
		clampi(cell.y, 0, QingheTownLayout.GRID_SIZE.y - 1))
	return QingheTownLayout.is_road(clamped)


## 0 = grass, 1 = dirt. Dirt rings roads/buildings so grass never meets paving.
static func _cell_ground(cell: Vector2i) -> int:
	if QingheTownLayout.exterior_surface(cell) in ["packed_earth", "field"]:
		return 1
	for dy in range(-1, 2):
		for dx in range(-1, 2):
			if _cell_is_road(cell + Vector2i(dx, dy)):
				return 1
	for entry in QingheTownLayout.BUILDINGS:
		if QingheTownLayout.footprint(entry).grow(1).has_point(cell):
			return 1
	for item in QingheTownLayout.EXTERIOR_SCENERY:
		if String(item["kind"]) in ["house", "stall"] and (item["solid"] as Rect2i).grow(1).has_point(cell):
			return 1
	return 0


static func _bake_ground() -> Image:
	var size := Vector2i(QingheTownLayout.MAP_SIZE)
	var grid := QingheTownLayout.GRID_SIZE
	var image := Image.create(size.x, size.y, false, Image.FORMAT_RGBA8)
	var wang := GRASS_WANG.get_image()
	wang.convert(Image.FORMAT_RGBA8)
	var ground := PackedByteArray()
	ground.resize((grid.x + 2) * (grid.y + 2))
	for y in range(-1, grid.y + 1):
		for x in range(-1, grid.x + 1):
			var c := Vector2i(clampi(x, 0, grid.x - 1), clampi(y, 0, grid.y - 1))
			ground[(y + 1) * (grid.x + 2) + x + 1] = _cell_ground(c)
	# Dual grid: each 16px tile is centred on a cell corner, so its four corner
	# samples are exactly the four surrounding cell terrains.
	for vy in range(grid.y + 1):
		for vx in range(grid.x + 1):
			var stride := grid.x + 2
			var nw := ground[vy * stride + vx] == 0
			var ne := ground[vy * stride + vx + 1] == 0
			var sw := ground[(vy + 1) * stride + vx] == 0
			var se := ground[(vy + 1) * stride + vx + 1] == 0
			var mask := (1 if nw else 0) + (2 if ne else 0) + (4 if sw else 0) + (8 if se else 0)
			var src := Rect2i((mask % 4) * CELL, (mask / 4) * CELL, CELL, CELL)
			image.blit_rect(wang, src, Vector2i(vx * CELL - CELL / 2, vy * CELL - CELL / 2))
	_stamp_ground_details(image, ground, grid.x + 2)
	_scatter_ground_detail(image, ground, grid.x + 2)
	_paint_work_surfaces(image)
	_paint_roads(image)
	_paint_canal(image)
	_paint_bridges(image)
	return image


## Sparse 32px PixelLab decals give each lawn and worn verge a larger material
## rhythm than single-pixel noise can provide. Placement is derived only from
## world coordinates, so presentation remains stable and consumes no RNG stream.
static func _stamp_ground_details(image: Image, ground: PackedByteArray, stride: int) -> void:
	var atlas := GROUND_DETAILS.get_image()
	atlas.convert(Image.FORMAT_RGBA8)
	var grid := QingheTownLayout.GRID_SIZE
	for block_y in range(0, grid.y, 4):
		for block_x in range(0, grid.x, 4):
			var h := _hash(block_x, block_y, 47)
			if h % 2 == 0:
				continue
			var cell := Vector2i(
				mini(block_x + int((h >> 4) % 4), grid.x - 1),
				mini(block_y + int((h >> 7) % 4), grid.y - 1))
			var grass := ground[(cell.y + 1) * stride + cell.x + 1] == 0
			var variant := (1 if (h >> 10) % 4 == 0 else 0) if grass \
				else 2 + int((h >> 10) & 1)
			var src := Rect2i((variant % 2) * 32, (variant / 2) * 32, 32, 32)
			var offset := Vector2i(int((h >> 12) % 11) - 5, int((h >> 16) % 9) - 4)
			var destination := cell * CELL - Vector2i(16, 16) + offset
			image.blend_rect(atlas, src, destination)


## Packed courts and cultivated furrows are local material cues only. The same
## native dirt/grass kit remains beneath them; nothing is a harvestable resource.
static func _paint_work_surfaces(image: Image) -> void:
	for surface in QingheTownLayout.EXTERIOR_SURFACES:
		var area := surface["rect"] as Rect2i
		var kind := String(surface["kind"])
		if kind != "field":
			continue
		for py in range(area.position.y * CELL + 3, area.end.y * CELL - 2):
			for px in range(area.position.x * CELL + 3, area.end.x * CELL - 2):
				var furrow := (py - area.position.y * CELL) % 8
				var tone := int(_hash(px / 5, py / 8, 53) % 13)
				var color := Color8(109 + tone, 83 + tone, 49 + tone)
				if furrow in [0, 1]:
					color = color.darkened(0.25)
				elif furrow == 6 and px % 9 in [3, 4]:
					color = Color8(91, 114, 57)
				image.set_pixel(px, py, color)


## A continuous stepped river shares one authored collision silhouette. Coping
## and its shaded face give the northern quay depth; water follows every bend.
static func _paint_canal(image: Image) -> void:
	for px in image.get_width():
		var span := QingheTownLayout.river_span(px / CELL)
		if span.x < 0:
			continue
		var top := span.x * CELL
		var bottom := span.y * CELL
		var coping_end := top + 5
		var face_end := top + 22
		for py in range(top, bottom):
			var color: Color
			if py < coping_end:
				var joint := (px + 7) % 22 == 0
				var base := 176 - (py - top) * 6 + int(_hash(px / 22, 0, 31) % 13)
				color = Color8(base, base - 6, base - 18) if not joint else Color8(96, 86, 74)
				if py == top:
					color = color.lightened(0.12)
			elif py < face_end:
				var course := (py - coping_end) / 6
				var offset := 0 if course % 2 == 0 else 9
				var mortar := (py - coping_end) % 6 == 5 or (px + offset) % 18 == 0
				var shade := 104 - (py - coping_end) * 2 + int(_hash((px + offset) / 18, course, 37) % 15)
				color = Color8(58, 56, 52) if mortar else Color8(shade, shade - 4, shade - 10)
			elif py >= bottom - 4:
				color = Color8(96, 107, 72).lightened(0.08 if py == bottom - 1 else 0.0)
			elif py < face_end + 2:
				color = Color8(22, 38, 44)
			else:
				var depth := float(py - face_end) / float(bottom - face_end)
				color = Color8(48, 96, 104).lerp(Color8(34, 72, 86), depth)
				var ripple := _hash(px / 6, py / 3, 43) % 17
				if ripple == 0 and (px + py) % 3 == 0:
					color = Color8(116, 170, 168)
				elif ripple == 1:
					color = color.darkened(0.12)
			image.set_pixel(px, py, color)


## Decks use original native16 floor pixels. Narrow edge rails and their shadow
## distinguish a legal crossing from the blocked water beside it.
static func _paint_bridges(image: Image) -> void:
	var floors := FLOORS.get_image()
	floors.convert(Image.FORMAT_RGBA8)
	for area_v in QingheTownLayout.BRIDGES:
		var area: Rect2i = area_v
		for cy in range(area.position.y, area.end.y):
			for cx in range(area.position.x, area.end.x):
				image.blit_rect(floors, Rect2i(4 * CELL, 0, CELL, CELL), Vector2i(cx, cy) * CELL)
		var left: int = area.position.x * CELL
		var right: int = area.end.x * CELL - 1
		for py in range(area.position.y * CELL, area.end.y * CELL):
			for offset in 4:
				image.set_pixel(left + offset, py, Color8(82, 67, 49))
				image.set_pixel(right - offset, py, Color8(47, 43, 37))
			if py % 32 < 5:
				for offset in 6:
					image.set_pixel(left + offset, py, Color8(166, 143, 102))
					image.set_pixel(right - offset, py, Color8(130, 109, 78))


## Grass tufts, tiny flowers and pebbles break up flat fills; one hash per cell.
static func _scatter_ground_detail(image: Image, ground: PackedByteArray, stride: int) -> void:
	var tuft_dark := Color8(78, 92, 52)
	var tuft_light := Color8(150, 158, 96)
	var flowers := [Color8(226, 206, 120), Color8(214, 150, 150), Color8(236, 232, 214)]
	var pebble := Color8(150, 128, 102)
	for cy in QingheTownLayout.GRID_SIZE.y:
		for cx in QingheTownLayout.GRID_SIZE.x:
			var h := _hash(cx, cy, 29)
			var px := cx * CELL + 3 + int(h % 10)
			var py := cy * CELL + 4 + int((h >> 5) % 9)
			if ground[(cy + 1) * stride + cx + 1] == 0:
				match h % 6:
					0, 1:
						image.set_pixel(px, py, tuft_dark)
						image.set_pixel(px + 2, py, tuft_dark)
						image.set_pixel(px + 1, py - 1, tuft_light)
						image.set_pixel(px + 1, py, tuft_dark)
					2:
						image.set_pixel(px, py, flowers[(h >> 9) % 3])
						image.set_pixel(px + 4, py + 2, tuft_dark)
					_:
						pass
			elif h % 5 == 0:
				image.set_pixel(px, py, pebble)
				image.set_pixel(px + 1, py, pebble.darkened(0.25))


## Running-bond flagstones laid in world pixels so slabs span cell seams; road
## borders get a chipped kerb shadow instead of a hard tile edge.
static func _paint_roads(image: Image) -> void:
	const ROW_H := 10
	var width := image.get_width()
	var rows := image.get_height() / ROW_H + 1
	var slab_of_row: Array[PackedInt32Array] = []
	var edge_of_row: Array[PackedByteArray] = []
	for r in rows:
		var ids := PackedInt32Array()
		ids.resize(width)
		var edges := PackedByteArray()
		edges.resize(width)
		var x := -int(_hash(r, 0, 3) % 17)
		var slab := 0
		while x < width:
			var w := 12 + int(_hash(r, slab, 5) % 15)
			for px in range(maxi(x, 0), mini(x + w, width)):
				ids[px] = slab
				edges[px] = 1 if px == x else (2 if px == x + w - 1 else 0)
			x += w
			slab += 1
		slab_of_row.append(ids)
		edge_of_row.append(edges)
	var mortar := Color8(88, 78, 66)
	for cy in QingheTownLayout.GRID_SIZE.y:
		for cx in QingheTownLayout.GRID_SIZE.x:
			var cell := Vector2i(cx, cy)
			if not QingheTownLayout.is_road(cell):
				continue
			var open_n := not _cell_is_road(cell + Vector2i.UP) and cy > 0
			var open_s := not _cell_is_road(cell + Vector2i.DOWN)
			var open_w := not _cell_is_road(cell + Vector2i.LEFT) and cx > 0
			var open_e := not _cell_is_road(cell + Vector2i.RIGHT)
			for ly in CELL:
				for lx in CELL:
					var px := cx * CELL + lx
					var py := cy * CELL + ly
					var edge_n := open_n and ly == 0
					var edge_s := open_s and ly == CELL - 1
					var edge_w := open_w and lx == 0
					var edge_e := open_e and lx == CELL - 1
					if (edge_n or edge_s or edge_w or edge_e) and _hash(px, py, 11) % 3 == 0:
						continue  # chipped border keeps the dirt pixel
					var r := py / ROW_H
					var ry := py % ROW_H
					var slab: int = slab_of_row[r][px]
					var edge: int = edge_of_row[r][px]
					var color: Color
					if ry == ROW_H - 1 or edge == 1:
						color = mortar
						if _hash(px, py, 13) % 9 == 0:
							color = Color8(86, 96, 62)  # moss in the joint
					else:
						var tone := int(_hash(slab, r, 17) % 23) - 11
						var grain := int(_hash(px, py, 19) % 7) - 3
						var base := 158 + tone + grain
						if ry == 0:
							base += 12
						elif ry == ROW_H - 2 or edge == 2:
							base -= 14
						color = Color8(clampi(base, 0, 255), clampi(base - 8, 0, 255),
							clampi(base - 20, 0, 255))
					if edge_n or edge_s or edge_w or edge_e:
						color = color.darkened(0.28)
					image.set_pixel(px, py, color)


## Sort key = world y of the thing's ground contact; smaller draws first.
static func scenery_drawables() -> Array:
	var out: Array = []
	for item in QingheTownLayout.EXTERIOR_SCENERY:
		var solid := item["solid"] as Rect2i
		out.append({"sort_y": float((solid.position.y + solid.size.y) * CELL) - 0.5, "scenery": item})
	return out


static func draw_perimeter(canvas: CanvasItem) -> void:
	var size := QingheTownLayout.MAP_SIZE
	# North wall face: 48px tall band along rows 0-2.
	var x := 0
	var segment := 0
	while x < int(size.x):
		var column := 1 if _hash(segment, 0, 23) % 5 else 0
		canvas.draw_texture_rect_region(WALL, Rect2(x, 0, 64, 48), Rect2(column * 64, 0, 64, 48))
		x += 64
		segment += 1
	# South and east bands read as wall ridges seen from above.
	_draw_ridge(canvas, Rect2(0, size.y - 32, size.x, 32))
	_draw_ridge(canvas, Rect2(size.x - 16, 48, 16, size.y - 80))
	# West edge: a narrow ridge broken by the gate opening on the main road.
	var gate_top := 27 * CELL
	var gate_bottom := 31 * CELL
	_draw_ridge(canvas, Rect2(0, 48, 12, gate_top - 48))
	_draw_ridge(canvas, Rect2(0, gate_bottom, 12, size.y - 32 - gate_bottom))
	for gate_y in [gate_top - 40, gate_bottom - 8]:
		canvas.draw_rect(Rect2(0, gate_y, 18, 48), Color("4a4540"))
		canvas.draw_rect(Rect2(0, gate_y, 18, 6), Color("2c2a2b"))
		canvas.draw_rect(Rect2(16, gate_y + 6, 2, 42), Color("2a2522"))


static func _draw_ridge(canvas: CanvasItem, area: Rect2) -> void:
	canvas.draw_rect(area, Color("2e3033"))
	var step := 6.0
	if area.size.x >= area.size.y:
		var ix := area.position.x
		while ix < area.end.x:
			canvas.draw_rect(Rect2(ix, area.position.y + 2, 4, area.size.y - 6), Color("45484c"))
			ix += step
		canvas.draw_rect(Rect2(area.position.x, area.end.y - 4, area.size.x, 4), Color("1f2022"))
	else:
		var iy := area.position.y
		while iy < area.end.y:
			canvas.draw_rect(Rect2(area.position.x + 2, iy, area.size.x - 6, 4), Color("45484c"))
			iy += step
		canvas.draw_rect(Rect2(area.end.x - 4, area.position.y, 4, area.size.y), Color("1f2022"))


## Soft contact shadow toward the lower right (key light from the upper left).
static func draw_footprint_shadow(canvas: CanvasItem, area: Rect2) -> void:
	var points := PackedVector2Array([
		Vector2(area.end.x, area.position.y + 20), Vector2(area.end.x + 10, area.position.y + 30),
		Vector2(area.end.x + 10, area.end.y + 6), Vector2(area.position.x + 10, area.end.y + 6),
		Vector2(area.position.x, area.end.y),
		Vector2(area.end.x, area.end.y),
	])
	canvas.draw_colored_polygon(points, SHADOW)


static func draw_actor_shadow(canvas: CanvasItem, feet: Vector2, width: float = 12.0) -> void:
	var points := PackedVector2Array()
	for i in 12:
		var a := TAU * i / 12.0
		points.append(feet + Vector2(cos(a) * width, sin(a) * width * 0.38) + Vector2(1, 1))
	canvas.draw_colored_polygon(points, SHADOW)


static func draw_scenery(canvas: CanvasItem, item: Dictionary) -> void:
	var solid := item["solid"] as Rect2i
	var base := Vector2((solid.position.x + solid.size.x * 0.5) * CELL, (solid.position.y + solid.size.y) * CELL)
	match String(item["kind"]):
		"house":
			var art := String(item["art"])
			var rect := Rect2(Vector2(solid.position * CELL), Vector2(solid.size * CELL))
			draw_footprint_shadow(canvas, rect)
			var mirror := art.ends_with("_mirror")
			var tex: Texture2D = HOUSE_ART[art.trim_suffix("_mirror")]
			if mirror:
				canvas.draw_set_transform(Vector2(rect.end.x, rect.position.y), 0.0, Vector2(-1, 1))
				canvas.draw_texture_rect(tex, Rect2(Vector2.ZERO, rect.size), false)
				canvas.draw_set_transform(Vector2.ZERO)
			else:
				canvas.draw_texture_rect(tex, rect, false)
		"stall":
			draw_actor_shadow(canvas, base - Vector2(0, 4), 26.0)
			canvas.draw_texture_rect_region(STALLS, Rect2(base - Vector2(32, 62), Vector2(64, 64)),
				Rect2(int(item["art"]) * 64, 0, 64, 64))
		"decor":
			var index := int(item["art"])
			draw_actor_shadow(canvas, base - Vector2(0, 3), 8.0 + 8.0 * solid.size.x)
			canvas.draw_texture_rect_region(DECOR, Rect2(base - Vector2(24, 62), Vector2(48, 64)),
				Rect2((index % 4) * 48, (index / 4) * 64, 48, 64))
		"tree":
			draw_actor_shadow(canvas, base - Vector2(-4, 4), 20.0)
			canvas.draw_texture_rect_region(TREES, Rect2(base - Vector2(32, 78), Vector2(64, 80)),
				Rect2(int(item["art"]) * 64, 0, 64, 80))
		"yard":
			var yard_index := int(item["art"])
			draw_actor_shadow(canvas, base - Vector2(0, 3), 9.0)
			canvas.draw_texture_rect_region(YARD, Rect2(base - Vector2(16, 46), Vector2(32, 48)),
				Rect2(yard_index * 32, 0, 32, 48))
		"wall_h":
			var left := solid.position.x * CELL
			var end := solid.end.x * CELL
			while left < end:
				canvas.draw_texture_rect_region(WALL, Rect2(left, base.y - 48, 64, 48), Rect2(0, 0, 64, 48))
				left += 64
		"wall_v":
			_draw_ridge(canvas, Rect2(Vector2(solid.position * CELL), Vector2(solid.size * CELL)))
		"boat":
			var boat_center := Vector2((solid.position.x + solid.size.x * 0.5) * CELL,
				(solid.position.y + 0.5) * CELL)
			canvas.draw_texture_rect_region(BOATS, Rect2(boat_center - Vector2(40, 20), Vector2(80, 40)),
				Rect2(int(item["art"]) * 80, 0, 80, 40))
		"prop":
			var prop_index := int(item["art"])
			draw_actor_shadow(canvas, base - Vector2(0, 3), 7.0 + 8.0 * (solid.size.x - 1))
			canvas.draw_texture_rect_region(PROPS, Rect2(base - Vector2(16, 31), Vector2(32, 32)),
				Rect2((prop_index % 8) * 32, (prop_index / 8) * 32, 32, 32))


static func draw_building_exterior(canvas: CanvasItem, entry: Dictionary) -> void:
	var rect := QingheTownLayout.building_rect(entry)
	draw_footprint_shadow(canvas, rect)
	var tex: Texture2D = BUILDING_ART.get(String(entry["id"]), null)
	if tex != null:
		canvas.draw_texture_rect(tex, rect, false)
	var door := entry["door_cell"] as Vector2i
	if door.y == QingheTownLayout.footprint(entry).position.y:
		# North-facing doors sit behind the roof in 3/4 view: a porch marks them.
		var door_center := QingheTownLayout.cell_center(door)
		canvas.draw_texture_rect_region(PORCH, Rect2(door_center + Vector2(-24, -32), Vector2(48, 48)),
			Rect2(0, 0, 48, 48))


## Signboard label above the entrance; text comes from the caller's const table.
static func draw_plaque(canvas: CanvasItem, font: Font, entry: Dictionary, text: String) -> void:
	var door := QingheTownLayout.cell_center(entry["door_cell"] as Vector2i)
	var width := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, 12).x + 10.0
	var north_door := (entry["door_cell"] as Vector2i).y == QingheTownLayout.footprint(entry).position.y
	var top := door.y - 52.0 if north_door else door.y - 76.0
	var box := Rect2(roundf(door.x - width * 0.5), top, roundf(width), 16)
	canvas.draw_rect(box.grow(1), PLAQUE_EDGE)
	canvas.draw_rect(box, PLAQUE_BG)
	canvas.draw_string(font, box.position + Vector2(5, 12), text, HORIZONTAL_ALIGNMENT_LEFT, -1, 12,
		PLAQUE_TEXT)


## Cutaway of the entered building: floor, walls with 3/4 faces, partitions, stairs.
static func draw_interior(canvas: CanvasItem, entry: Dictionary, floor_id: String) -> void:
	var area := QingheTownLayout.footprint(entry)
	var rect := QingheTownLayout.building_rect(entry)
	var tile := int(FLOOR_TILE.get(String(entry["id"]), 0))
	if floor_id == QingheTownLayout.FLOOR_2:
		tile = 13
	canvas.draw_rect(rect.grow(2), Color("1a1411"))
	for y in range(area.position.y + 1, area.end.y - 1):
		for x in range(area.position.x + 1, area.end.x - 1):
			canvas.draw_texture_rect_region(FLOORS, Rect2(x * CELL, y * CELL, CELL, CELL),
				Rect2(tile * CELL, 0, CELL, CELL))
	# Floor ambient occlusion under the north wall.
	canvas.draw_rect(Rect2(rect.position.x + CELL, rect.position.y + CELL, rect.size.x - CELL * 2, 5),
		Color(0, 0, 0, 0.22))
	var door := entry["door_cell"] as Vector2i
	# North wall: visible plaster face with a timber beam and lattice windows.
	for x in range(area.position.x, area.end.x):
		var cell := Vector2i(x, area.position.y)
		var r := QingheTownLayout.cell_rect(cell)
		if cell == door and floor_id == QingheTownLayout.FLOOR_1:
			_draw_doorway(canvas, r)
			continue
		canvas.draw_rect(r, WALL_FACE)
		canvas.draw_rect(Rect2(r.position, Vector2(CELL, 4)), WALL_BEAM)
		canvas.draw_rect(Rect2(r.position.x, r.end.y - 3, CELL, 3), WALL_FACE_SHADE)
		if (x - area.position.x) % 4 == 2 and x < area.end.x - 1:
			canvas.draw_rect(Rect2(r.position.x + 3, r.position.y + 6, 10, 6), Color("6b4a33"))
			canvas.draw_rect(Rect2(r.position.x + 4, r.position.y + 7, 8, 4), Color("e9dcc0"))
			canvas.draw_line(Vector2(r.position.x + 8, r.position.y + 7),
				Vector2(r.position.x + 8, r.position.y + 11), Color("6b4a33"))
	# Side and south walls: continuous timber wall tops seen from above.
	var west := Rect2(rect.position.x, rect.position.y + CELL, CELL, rect.size.y - CELL)
	var east := Rect2(rect.end.x - CELL, rect.position.y + CELL, CELL, rect.size.y - CELL)
	var south := Rect2(rect.position.x, rect.end.y - CELL, rect.size.x, CELL)
	for band in [west, east, south]:
		_draw_beam(canvas, band)
	if door.y == area.end.y - 1 and floor_id == QingheTownLayout.FLOOR_1:
		_draw_doorway(canvas, QingheTownLayout.cell_rect(door))
	for wall in QingheTownLayout.interior_walls(entry, floor_id):
		_draw_partition(canvas, wall as Rect2)
	if entry.has("stair_cell"):
		_draw_stairs(canvas, QingheTownLayout.stair_zone(entry), floor_id == QingheTownLayout.FLOOR_1)


static func _draw_beam(canvas: CanvasItem, band: Rect2) -> void:
	canvas.draw_rect(band, WALL_TOP)
	canvas.draw_rect(band.grow(-3), WALL_TOP_LIGHT)
	var grain := band.grow(-5)
	if grain.size.x > grain.size.y:
		canvas.draw_line(Vector2(grain.position.x, grain.get_center().y), Vector2(grain.end.x, grain.get_center().y),
			WALL_TOP)
	else:
		canvas.draw_line(Vector2(grain.get_center().x, grain.position.y), Vector2(grain.get_center().x, grain.end.y),
			WALL_TOP)


static func _draw_doorway(canvas: CanvasItem, r: Rect2) -> void:
	canvas.draw_rect(r, Color("8f8577"))
	canvas.draw_rect(Rect2(r.position.x, r.position.y + 6, CELL, 4), Color("6e6457"))
	canvas.draw_rect(Rect2(r.position.x - 2, r.position.y, 2, CELL), Color("7a2a20"))
	canvas.draw_rect(Rect2(r.end.x, r.position.y, 2, CELL), Color("7a2a20"))


static func _draw_partition(canvas: CanvasItem, wall: Rect2) -> void:
	if wall.size.x > wall.size.y:
		# Horizontal: a lattice screen whose face is visible from the south.
		canvas.draw_rect(Rect2(wall.position.x, wall.position.y - 6, wall.size.x, 6), WALL_TOP)
		canvas.draw_rect(wall, Color("6b4a33"))
		var x := wall.position.x + 3
		while x < wall.end.x - 2:
			canvas.draw_rect(Rect2(x, wall.position.y + 3, 2, CELL - 6), Color("e9dcc0"))
			x += 5
		canvas.draw_rect(Rect2(wall.position.x, wall.end.y - 2, wall.size.x, 2), Color("3b2a20"))
	else:
		_draw_beam(canvas, wall)
		canvas.draw_rect(Rect2(wall.end.x, wall.position.y + 2, 3, wall.size.y), Color(0, 0, 0, 0.2))


static func _draw_stairs(canvas: CanvasItem, zone: Rect2, going_up: bool) -> void:
	canvas.draw_rect(zone.grow(1), Color("2a1d16"))
	for i in 4:
		var shade := 0.10 * (i if going_up else 3 - i)
		canvas.draw_rect(Rect2(zone.position.x, zone.position.y + i * 4, zone.size.x, 3),
			Color("a67c52").darkened(shade))


static func draw_interior_dim(canvas: CanvasItem, focus: Rect2) -> void:
	var size := QingheTownLayout.MAP_SIZE
	var f := focus.grow(2)
	canvas.draw_rect(Rect2(0, 0, size.x, f.position.y), INTERIOR_DIM)
	canvas.draw_rect(Rect2(0, f.end.y, size.x, size.y - f.end.y), INTERIOR_DIM)
	canvas.draw_rect(Rect2(0, f.position.y, f.position.x, f.size.y), INTERIOR_DIM)
	canvas.draw_rect(Rect2(f.end.x, f.position.y, size.x - f.end.x, f.size.y), INTERIOR_DIM)


## Walk-around goods on the junction scavenge spot (flat, never solid: the spot is road).
static func draw_market_goods(canvas: CanvasItem, center: Vector2) -> void:
	canvas.draw_rect(Rect2(center + Vector2(-22, -10), Vector2(44, 18)), Color("5b3a2a"))
	canvas.draw_rect(Rect2(center + Vector2(-20, -8), Vector2(40, 14)), Color("8a5a3c"))
	for i in 3:
		var index: int = [24, 27, 40][i]
		canvas.draw_texture_rect_region(PROPS, Rect2(center + Vector2(-30 + i * 20, -26), Vector2(24, 24)),
			Rect2((index % 8) * 32, (index / 8) * 32, 32, 32))


## Furnishings anchor bottom-centre on their (solid) cell; wide pieces span `size` cells.
static func draw_furnishing(canvas: CanvasItem, item: Dictionary) -> void:
	var cell := item["cell"] as Vector2i
	var size := Vector2i(item.get("size", Vector2i.ONE))
	var base := Vector2((cell.x + size.x * 0.5) * CELL, (cell.y + size.y) * CELL)
	var index := int(item["art"])
	draw_actor_shadow(canvas, base - Vector2(0, 2), 6.0 + 8.0 * (size.x - 1))
	if String(item.get("atlas", "furniture")) == "yard":
		canvas.draw_texture_rect_region(YARD, Rect2(base - Vector2(16, 46), Vector2(32, 48)),
			Rect2(index * 32, 0, 32, 48))
		return
	var span := 32.0 * maxi(size.x, 1)
	canvas.draw_texture_rect_region(FURNITURE, Rect2(base - Vector2(span * 0.5, span - 1), Vector2(span, span)),
		Rect2((index % 8) * 32, (index / 8) * 32, 32, 32))


## World-space affordance for the one focused interaction: ground ring plus a
## chevron above actors, or a glowing threshold for doors/stairs/exits.
static func draw_focus_actor(canvas: CanvasItem, feet: Vector2) -> void:
	_draw_ellipse_outline(canvas, feet, Vector2(15, 6), FOCUS)
	var tip := feet + Vector2(0, -64)
	canvas.draw_colored_polygon(PackedVector2Array([tip + Vector2(-5, -6), tip + Vector2(5, -6), tip]),
		Color(0.1, 0.07, 0.04, 0.9))
	canvas.draw_colored_polygon(PackedVector2Array([tip + Vector2(-3, -5), tip + Vector2(3, -5), tip + Vector2(0, -1)]),
		FOCUS)


static func draw_focus_zone(canvas: CanvasItem, zone: Rect2) -> void:
	canvas.draw_rect(zone.grow(2), Color(FOCUS, 0.22))
	canvas.draw_rect(zone.grow(2), FOCUS, false, 1.0)


static func draw_player_ring(canvas: CanvasItem, feet: Vector2) -> void:
	_draw_ellipse_outline(canvas, feet, Vector2(11, 4), Color(0.95, 0.85, 0.55, 0.55))


static func _draw_ellipse_outline(canvas: CanvasItem, center: Vector2, radii: Vector2, color: Color) -> void:
	var points := PackedVector2Array()
	for i in 21:
		var a := TAU * i / 20.0
		points.append(center + Vector2(cos(a) * radii.x, sin(a) * radii.y))
	canvas.draw_polyline(points, color, 1.0)
