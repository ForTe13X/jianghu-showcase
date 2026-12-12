class_name SkeletonContinuousFieldPainter
extends Node2D
## Original pixel geometry plus admitted native Qinghe object/floor atlases.
## No landmark scene image or planning-image pixels enter this renderer.

const CELL := SkeletonContinuousFieldLayout.CELL
const ROOT := SkeletonContinuousFieldLayout.TOWN_ART
const DECOR: Texture2D = preload(ROOT + "decor_48x64.png")
const OBJECTS: Texture2D = preload(ROOT + "props_street_32.png")
const TREES: Texture2D = preload(ROOT + "trees_64x80.png")
const WALL: Texture2D = preload(ROOT + "town_wall_64x48.png")
const WANG: Texture2D = preload(ROOT + "terrain_dirt_grass_wang16.png")
const SCHOOL: Texture2D = preload(ROOT + "house_school.png")
const GRANARY: Texture2D = preload(ROOT + "house_granary.png")
const DWELLING: Texture2D = preload(ROOT + "house_dwelling.png")
const GROUND_DETAILS: Texture2D = preload(ROOT + "ground_details_64.png")
const ROCK: Texture2D = preload("res://labs/skeleton_lab/assets/encounter_tiles/biome_props/mossy_outcrop_128x112.png")

var _layout: Dictionary = {}
var _fields: Array = []
var _routes: Array = []
var _water: Dictionary = {}
var _bridges: Dictionary = {}
var _paving: Array = []
var _ground_details: Array = []


func configure(layout: Dictionary, fields: Array, normalized_routes: Array = []) -> void:
	_layout = layout.duplicate(true)
	_fields = fields.duplicate(true)
	_routes = normalized_routes.duplicate(true)
	_water.clear()
	_bridges.clear()
	for point_v: Variant in _layout["water_cells"] as Array:
		var point := point_v as Array
		_water[Vector2i(int(point[0]), int(point[1]))] = true
	for point_v: Variant in _layout["bridge_cells"] as Array:
		var point := point_v as Array
		_bridges[Vector2i(int(point[0]), int(point[1]))] = true
	_paving = _build_paving(_layout, _water)
	_ground_details = _build_ground_details(_layout, _fields, _water, _paving)
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	queue_redraw()


func _draw() -> void:
	if _layout.is_empty():
		return
	for patch_v: Variant in _fields:
		_draw_field(patch_v as Dictionary)
	for piece_v: Variant in _paving:
		var piece := piece_v as Dictionary
		_draw_courtyard(piece["rect"] as Rect2, String(piece["kind"]))
	# Original transparent32px atlas cells, on this ground node below actors.
	for detail_v: Variant in _ground_details:
		var detail := detail_v as Dictionary
		draw_texture_rect_region(GROUND_DETAILS, detail["destination"] as Rect2,
			detail["source"] as Rect2)
	for point_v: Variant in _layout["water_cells"] as Array:
		var values := point_v as Array
		var cell := Vector2i(int(values[0]), int(values[1]))
		var origin := Vector2(cell * CELL)
		var rect := Rect2(origin, Vector2.ONE * CELL)
		draw_rect(rect, Color("477b77"))
		for offset in [Vector2i.LEFT, Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN]:
			if not _water.has(cell + offset):
				var edge := Rect2(origin, Vector2(CELL, 5))
				if offset == Vector2i.DOWN:
					edge.position.y += CELL - 5
				elif offset == Vector2i.LEFT or offset == Vector2i.RIGHT:
					edge.size = Vector2(5, CELL)
					if offset == Vector2i.RIGHT:
						edge.position.x += CELL - 5
				draw_rect(edge, Color("777956"))
				draw_line(edge.position + Vector2(1, 2), edge.end - Vector2(1, 2), Color("9a9770"), 1.0)
		var hash_value := posmod(cell.x * 71 + cell.y * 197, 127)
		for index in 2:
			var point := origin + Vector2(8 + (hash_value + index * 13) % 17, 8 + index * 10)
			draw_line(point, point + Vector2(7, 0), Color("7ca39a"), 1.0)
	# Timber decks exactly cover the water cells removed from walking collision.
	# Continuous planks join across adjacent cells; no invisible bridge license.
	for cell_v: Variant in _bridges:
		var cell := cell_v as Vector2i
		var origin := Vector2(cell * CELL)
		draw_rect(Rect2(origin, Vector2.ONE * CELL), Color("66563b"))
		for offset in range(1, CELL, 7):
			draw_line(origin + Vector2(0, offset), origin + Vector2(CELL, offset), Color("ac9563"), 4.0)
			draw_line(origin + Vector2(0, offset + 3), origin + Vector2(CELL, offset + 3), Color("4e4434"), 1.0)
		for offset in [Vector2i.UP, Vector2i.DOWN, Vector2i.LEFT, Vector2i.RIGHT]:
			if _water.has(cell + offset) and not _bridges.has(cell + offset):
				if offset == Vector2i.UP or offset == Vector2i.DOWN:
					var rail_y := origin.y + (3 if offset == Vector2i.UP else CELL - 3)
					draw_line(Vector2(origin.x, rail_y), Vector2(origin.x + CELL, rail_y), Color("c7b183"), 3.0)
				else:
					var rail_x := origin.x + (3 if offset == Vector2i.LEFT else CELL - 3)
					draw_line(Vector2(rail_x, origin.y), Vector2(rail_x, origin.y + CELL), Color("c7b183"), 3.0)


func _draw_field(patch: Dictionary) -> void:
	# Shared world vertices select original16px grass/soil transitions. Whole
	# native cells stay inside the authored patch box; the patch never grows.
	for tile_v: Variant in _field_ground_cells(patch, _routes):
		var tile := tile_v as Dictionary
		draw_texture_rect_region(WANG, tile["destination"] as Rect2, tile["source"] as Rect2)
	# Cultivated soil is part of the shared ground. The furrows follow the same
	# cardinal axes as paths, clipped inside the actual rounded soil boundary.
	for row_v: Variant in _field_rows(patch, _routes):
		var row := row_v as Rect2
		var y := row.position.y
		draw_line(row.position, row.end, Color("7a6546"), 4.0)
		draw_line(row.position - Vector2(0, 2), row.end - Vector2(0, 2), Color("ab9260"), 2.0)
		for x in range(int(row.position.x) + 8, int(row.end.x) - 8, 28):
			var tip := Vector2(x - 4, y - 7)
			if not _crop_is_clear(Vector2(x, y), patch, _routes):
				continue
			draw_line(Vector2(x, y - 1), Vector2(x + 1, y - 6), Color("627944"), 2.0)
			draw_line(Vector2(x, y - 4), tip, Color("99a65b"), 1.0)


static func _crop_is_clear(origin: Vector2, patch: Dictionary, routes: Array) -> bool:
	# Both crop strokes fit inside this5px circle, including line width.
	return SkeletonEncounterRoutePainter.point_in_field_patch(origin + Vector2(-4, -7), patch) \
		and not SkeletonEncounterRoutePainter.point_on_route(origin + Vector2(-1.5, -4), routes, 5.0)


func _draw_courtyard(rect: Rect2, kind: String) -> void:
	if kind == "stockade":
		draw_texture_rect_region(WANG, rect, Rect2(0, 0, 16, 16))
		return
	# Individual worn slabs leave native ground visible in joints and broken
	# margins. There is no opaque district-sized foundation behind them.
	var shade := float(posmod(int(rect.position.x) * 73 + int(rect.position.y) * 19, 7)) * 0.012
	draw_rect(rect, Color(0.53 + shade, 0.54 + shade, 0.45 + shade))
	draw_line(rect.position, Vector2(rect.end.x, rect.position.y), Color("a5a18a"), 1.0)


static func _field_ground_cells(patch: Dictionary, routes: Array = []) -> Array:
	var rect := _rect(patch["rect"] as Array)
	var result: Array = []
	for y in range(ceili(rect.position.y / 16) * 16, int(rect.end.y) - 15, 16):
		for x in range(ceili(rect.position.x / 16) * 16, int(rect.end.x) - 15, 16):
			var origin := Vector2(x, y)
			# A bounding circle protects the whole native cell, including diagonal
			# crossings. The underlying route painter keeps its own path material.
			if SkeletonEncounterRoutePainter.point_on_route(origin + Vector2(8, 8),
					routes, Vector2(8, 8).length()):
				continue
			var mask := 0
			var corners: Array[Vector2] = [Vector2.ZERO, Vector2(16, 0), Vector2(0, 16), Vector2(16, 16)]
			for index in 4:
				if not SkeletonEncounterRoutePainter.point_in_field_patch(origin + corners[index], patch):
					mask |= 1 << index
			if mask != 15:
				result.append({"destination": Rect2(origin, Vector2(16, 16)),
					"source": Rect2(mask % 4 * 16, mask / 4 * 16, 16, 16)})
	return result


static func _field_rows(patch: Dictionary, routes: Array = []) -> Array:
	var inner := _rect(patch["rect"] as Array).grow(-12)
	var inset := {"rect": [inner.position.x, inner.position.y, inner.size.x, inner.size.y],
		"corner_radius": maxf(0.0, float(patch.get("corner_radius", 32.0)) - 12.0)}
	var rows: Array = []
	for y in range(int(inner.position.y), int(inner.end.y), 12):
		var left := int(inner.position.x)
		var right := int(inner.end.x) - 1
		while left < right and not SkeletonEncounterRoutePainter.point_in_field_patch(Vector2(left, y), inset):
			left += 1
		while right > left and not SkeletonEncounterRoutePainter.point_in_field_patch(Vector2(right, y), inset):
			right -= 1
		var start := -1
		for x in range(left, right + 2):
			# Four pixels include the4px furrow and its raised highlight.
			var clear := x <= right and not SkeletonEncounterRoutePainter.point_on_route(
				Vector2(x, y), routes, 4.0)
			if clear and start < 0:
				start = x
			elif not clear and start >= 0:
				if x - start > 1:
					rows.append(Rect2(start, y, x - start - 1, 0))
				start = -1
	return rows


static func _build_paving(layout: Dictionary, water: Dictionary) -> Array:
	var result: Array = []
	var seen: Dictionary = {}
	var all_solids: Array[Rect2] = []
	for feature_v: Variant in layout["solid_features"] as Array:
		all_solids.append(_rect(feature_v["rect"] as Array))
	for clearing_v: Variant in layout["clearings"] as Array:
		var clearing := clearing_v as Dictionary
		var kind := String(clearing["kind"])
		if kind not in ["temple", "compound", "stockade"]:
			continue
		var source := _rect(clearing["rect"] as Array).grow(-32)
		var solids: Array[Rect2] = []
		for feature_v: Variant in layout["solid_features"] as Array:
			var feature := feature_v as Dictionary
			var solid := _rect(feature["rect"] as Array)
			if String(feature["kind"]) == kind and source.encloses(solid):
				solids.append(solid)
		var center := source.get_center()
		var left := source.position.x
		var right := source.end.x
		for solid: Rect2 in solids:
			if solid.position.y <= center.y and solid.end.y > center.y:
				if solid.end.x <= center.x:
					left = maxf(left, solid.end.x)
				elif solid.position.x >= center.x:
					right = minf(right, solid.position.x)
		var top := source.position.y
		var bottom := source.end.y
		for solid: Rect2 in solids:
			if solid.end.x <= left or solid.position.x >= right:
				continue
			if solid.end.y <= center.y:
				top = maxf(top, solid.end.y)
			elif solid.position.y >= center.y:
				bottom = minf(bottom, solid.position.y)
		# A court needs opposing source structures, not a guessed full clearing.
		if left > source.position.x and right < source.end.x \
				and top > source.position.y and bottom < source.end.y:
			_append_paving(result, seen, Rect2(left, top, right - left, bottom - top), kind, all_solids, water)
		# Small south-facing door aprons are useful even for an open workyard.
		for solid: Rect2 in solids:
			var width := minf(96.0, solid.size.x - 16.0)
			if width >= 32.0:
				_append_paving(result, seen, Rect2(solid.get_center().x - width * 0.5,
					solid.end.y, width, 32).intersection(source), kind, all_solids, water)
		# Only bounded gaps in the source south edge become narrow entry aprons.
		var intervals: Array[Vector2] = []
		for solid: Rect2 in solids:
			if solid.position.y < source.end.y - 16 and solid.end.y > source.end.y - 16:
				intervals.append(Vector2(solid.position.x, solid.end.x))
		intervals.sort_custom(func(a: Vector2, b: Vector2) -> bool: return a.x < b.x)
		for index in intervals.size() - 1:
			var gap := intervals[index + 1].x - intervals[index].y
			if gap < 40:
				continue
			var width := minf(96.0, gap - 8.0)
			var x := (intervals[index].y + intervals[index + 1].x - width) * 0.5
			_append_paving(result, seen, Rect2(x, source.end.y - 64, width, 64), kind, all_solids, water)
	return result


static func _append_paving(result: Array, seen: Dictionary, patch: Rect2,
		kind: String, solids: Array[Rect2], water: Dictionary) -> void:
	var stride := Vector2i(16, 16) if kind == "stockade" else Vector2i(24, 12)
	for y in range(ceili(patch.position.y / stride.y) * stride.y, int(patch.end.y), stride.y):
		var offset := 12 if kind != "stockade" and posmod(y / stride.y, 2) == 0 else 0
		for x in range(ceili((patch.position.x - offset) / stride.x) * stride.x + offset, int(patch.end.x), stride.x):
			var cell := Rect2(Vector2(x, y), Vector2(stride))
			if not patch.encloses(cell) or _touches_water(cell, water) or _touches_any(cell, solids):
				continue
			var edge := true
			if patch.size.x > stride.x * 2 and patch.size.y > stride.x * 2:
				edge = not patch.grow(-stride.x).encloses(cell)
			if edge and posmod(x * 17 + y * 71, 7) < 2:
				continue
			var key := Vector2i(x, y)
			if seen.has(key):
				continue
			seen[key] = true
			result.append({"rect": cell if kind == "stockade" else cell.grow(-1), "kind": kind})


static func _touches_any(rect: Rect2, solids: Array[Rect2]) -> bool:
	for solid: Rect2 in solids:
		if rect.intersects(solid):
			return true
	return false


static func _touches_water(rect: Rect2, water: Dictionary) -> bool:
	for y in range(floori(rect.position.y / CELL), ceili(rect.end.y / CELL)):
		for x in range(floori(rect.position.x / CELL), ceili(rect.end.x / CELL)):
			if water.has(Vector2i(x, y)):
				return true
	return false


static func _build_ground_details(layout: Dictionary, fields: Array,
		water: Dictionary, paving: Array) -> Array:
	var result: Array = []
	var guards: Array[Rect2] = []
	var bounds := Rect2()
	for clearing_v: Variant in layout["clearings"] as Array:
		bounds = bounds.merge(_rect(clearing_v["rect"] as Array))
	for feature_v: Variant in layout["solid_features"] as Array:
		if String(feature_v["kind"]) in ["temple", "compound", "stockade"]:
			guards.append(_rect(feature_v["rect"] as Array))
	for patch_v: Variant in fields:
		var rect := _rect(patch_v["rect"] as Array)
		bounds = bounds.merge(rect)
		guards.append(rect.grow(8))
	for piece_v: Variant in paving:
		guards.append((piece_v["rect"] as Rect2).grow(4))
	for prop_v: Variant in layout["scenery"] as Array:
		var point := prop_v["position"] as Array
		bounds = bounds.expand(Vector2(float(point[0]) + 32, float(point[1]) + 70))
	# Clusters have broad, unequal offsets. This is not one decal per terrain tile.
	for y in range(maxi(0, int(bounds.position.y)), int(bounds.end.y) - 32, 192):
		for x in range(maxi(0, int(bounds.position.x)), int(bounds.end.x) - 32, 192):
			var hash_value := posmod(x * 73 + y * 197, 997)
			if hash_value % 5 > 1:
				continue
			var center := Vector2(x + 48 + hash_value % 97, y + 40 + hash_value % 83)
			for index in 3 + hash_value % 4:
				var h := posmod(hash_value + index * 277, 997)
				var position := center + Vector2(h % 83 - 41, h % 67 - 33)
				_append_detail(result, position, h % 4, bounds, guards, water)
	# Low moss/leaves remain on the land side of the exact32px water boundary.
	for cell_v: Variant in water:
		var cell := cell_v as Vector2i
		var hash_value := posmod(cell.x * 197 + cell.y * 71, 997)
		if hash_value % 7 != 0:
			continue
		for offset in [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]:
			if not water.has(cell + offset):
				_append_detail(result, Vector2((cell + offset) * CELL), hash_value % 2, bounds, guards, water)
	return result


static func _append_detail(result: Array, position: Vector2, variant: int,
		bounds: Rect2, guards: Array[Rect2], water: Dictionary) -> void:
	var destination := Rect2(position.round(), Vector2(32, 32))
	if not bounds.encloses(destination) or _touches_any(destination, guards) or _touches_water(destination, water):
		return
	result.append({"destination": destination,
		"source": Rect2(variant % 2 * 32, variant / 2 * 32, 32, 32)})


static func feature_texture(feature: Dictionary) -> Texture2D:
	var rect := _rect(feature["rect"] as Array)
	var size := Vector2i(rect.size) + Vector2i(0, 32)
	var image := Image.create(size.x, size.y, false, Image.FORMAT_RGBA8)
	var kind := String(feature["kind"])
	match kind:
		"bamboo": _paint_bamboo(image)
		"orchard": _paint_orchard(image)
		"grave": _paint_graves(image)
		"cliff": _paint_cliff(image)
		"compound_wall", "closed_building_base", "raised_cultivated_bed", \
				"existing_narrative_prop", "closed_storage_base", "bridge_rail", "tree_trunk":
			_paint_authored_base(image, kind)
		_: _paint_architecture(image, kind)
	return ImageTexture.create_from_image(image)


static func natural_instances(feature: Dictionary) -> Array:
	var rect := _rect(feature["rect"] as Array)
	var kind := String(feature["kind"])
	var texture := ROOT + "trees_64x80.png"
	var size := Vector2(64, 80)
	var foot := Vector2(32, 70)
	var spacing := Vector2(48, 56)
	var first_foot := Vector2(20, 40)
	var margin := Vector2(6, 8)
	var fixed_source: Array = []
	if kind == "bamboo":
		texture = ROOT + "decor_48x64.png"
		size = Vector2(48, 64)
		foot = Vector2(24, 60)
		spacing = Vector2(36, 40)
		first_foot = Vector2(16, 32)
	elif kind == "grave":
		texture = ROOT + "props_street_32.png"
		size = Vector2(32, 32)
		foot = Vector2(16, 28)
		spacing = Vector2(24, 24)
		first_foot = Vector2(16, 16)
	elif kind == "cliff":
		texture = "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/mossy_outcrop_128x112.png"
		size = Vector2(128, 112)
		foot = Vector2(64, 94)
		spacing = Vector2(80, 72)
		first_foot = Vector2(64, 64)
		margin = Vector2(minf(40.0, rect.size.x * 0.4), minf(18.0, rect.size.y * 0.4))
		if rect.size.x < 96 or rect.size.y < 56:
			texture = ROOT + "props_street_32.png"
			size = Vector2(32, 32)
			foot = Vector2(16, 28)
			spacing = Vector2(28, 28)
			first_foot = Vector2(16, 16)
			margin = Vector2(6, 8)
			fixed_source = [96, 192, 32, 32]
	var result: Array = []
	# Unequal, staggered spacing keeps neighboring canopies/outcrops overlapping.
	# We vary placement rather than deleting rows from a still-blocked rectangle.
	var seed := int(rect.position.x) * 17 + int(rect.position.y) * 71
	var row_positions := _irregular_axis(minf(first_foot.y, rect.size.y * 0.4),
		rect.size.y - margin.y, spacing.y * 0.68, spacing.y, seed)
	for row in row_positions.size():
		var row_hash := posmod(seed + row * 197, 997)
		var column_positions := _irregular_axis(minf(first_foot.x,
			rect.size.x * 0.4), rect.size.x - margin.x,
			spacing.x * 0.72, spacing.x * 1.08, row_hash)
		for column in column_positions.size():
			var hash_value := posmod(row * 197 + column * 79 + seed, 997)
			var jitter_x := maxi(1, mini(7, int((size.x - spacing.x * 1.08) * 0.35)))
			var jitter_y := maxi(1, mini(8, int((size.y - spacing.y) * 0.35)))
			var anchor := rect.position + Vector2(column_positions[column], row_positions[row]) \
				+ Vector2(hash_value % (jitter_x * 2 + 1) - jitter_x,
					hash_value % (jitter_y * 2 + 1) - jitter_y)
			anchor = anchor.clamp(rect.position + margin, rect.end - margin)
			var origin := anchor - foot
			var prop := {"texture": texture, "position": [origin.x, origin.y],
				"size": [size.x, size.y], "feet_anchor": [foot.x, foot.y],
				"blockers": [], "solid_footprint": rect}
			if kind == "bamboo":
				prop["source_rect"] = [0, 128, 48, 64]
			elif kind == "grave":
				var variant := int([2, 3, 4, 6, 7][hash_value % 5])
				prop["source_rect"] = [variant * 32, 192, 32, 32]
			elif kind == "orchard":
				prop["source_rect"] = [hash_value % 5 * 64, 0, 64, 80]
			if not fixed_source.is_empty():
				prop["source_rect"] = fixed_source.duplicate()
			result.append(prop)
	return result


static func _irregular_axis(start: float, finish: float, shortest: float,
		longest: float, seed: int) -> Array[float]:
	var values: Array[float] = [minf(start, finish)]
	while finish - values[-1] > longest:
		var hash_value := posmod(seed + values.size() * 277, 997)
		values.append(values[-1] + shortest + hash_value % maxi(1, int(longest - shortest)))
	if finish - values[-1] > shortest * 0.55:
		values.append(finish)
	elif values.size() > 1:
		values[-1] = finish
	return values


## Truthful source-base fallback when the Eastern field GLB is unavailable.
## Its lower image area is exactly the occupied source rectangle (screen places
## it32px north); only a small object silhouette rises above that rectangle.
## No old district image, copied house atlas or extra walking fact is emitted.
static func _paint_authored_base(image: Image, kind: String) -> void:
	var width := image.get_width()
	var depth := image.get_height() - 32
	var base := Rect2i(0, 32, width, depth)
	match kind:
		"raised_cultivated_bed":
			image.fill_rect(base, Color("70583e"))
			image.fill_rect(Rect2i(2, 34, width - 4, depth - 4), Color("89714b"))
			for y in range(39, image.get_height() - 3, 12):
				image.fill_rect(Rect2i(4, y, width - 8, 2), Color("555e35"))
				for x in range(8, width - 4, 16):
					image.fill_rect(Rect2i(x, y - 3, 2, 4), Color("a6ab60"))
		"tree_trunk":
			image.fill_rect(base, Color("665039"))
			image.fill_rect(Rect2i(width / 2 - 2, 12, 4, 20), Color("786044"))
			image.fill_rect(Rect2i(2, 4, width - 4, 13), Color("61714a"))
			image.fill_rect(Rect2i(0, 9, width, 9), Color("6f8053"))
		"bridge_rail":
			image.fill_rect(base, Color("76654b"))
			image.fill_rect(Rect2i(0, 18, width, 4), Color("ad9870"))
			for x in range(0, width, 48):
				image.fill_rect(Rect2i(x, 10, mini(4, width - x), depth + 22), Color("857255"))
		"compound_wall":
			image.fill_rect(base, Color("888578"))
			image.fill_rect(Rect2i(0, 22, width, 10), Color("b0ad97"))
			for y in range(36, image.get_height(), 12):
				image.fill_rect(Rect2i(0, y, width, 1), Color("706f66"))
		"existing_narrative_prop":
			image.fill_rect(base, Color("776047"))
			image.fill_rect(Rect2i(0, 20, width, 5), Color("ae8e61"))
			for x in range(4, width - 4, 16):
				image.fill_rect(Rect2i(x, 25, 3, 7), Color("9c7b54"))
		"closed_building_base", "closed_storage_base":
			image.fill_rect(base, Color("a3977d"))
			image.fill_rect(Rect2i(0, 15, width, 17), Color("596766"))
			image.fill_rect(Rect2i(0, 27, width, 5), Color("414e50"))
			for x in range(4, width, 32):
				image.fill_rect(Rect2i(x, 32, mini(3, width - x), depth), Color("76624b"))


static func _paint_architecture(image: Image, kind: String) -> void:
	var width := image.get_width()
	var height := image.get_height()
	_fill_native_ground(image, 0)
	var wall := WALL.get_image()
	wall.convert(Image.FORMAT_RGBA8)
	for x in range(0, width, 64):
		image.blend_rect(wall, Rect2i(0, 0, 64, 48), Vector2i(x, height - 48))
	if height < 176:
		for x in range(0, width, 64):
			image.blend_rect(wall, Rect2i(128, 0, 64, 48), Vector2i(x, 32))
		return
	var texture := GRANARY if kind == "stockade" else SCHOOL if width >= 192 else DWELLING
	var native := texture.get_image()
	native.convert(Image.FORMAT_RGBA8)
	var house_width := native.get_width()
	var house_height := native.get_height()
	var columns := maxi(1, roundi(width / float(house_width)))
	var rows := maxi(1, roundi(height / float(house_height)))
	for row in rows:
		var y := height - house_height if rows == 1 else row * (height - house_height) / (rows - 1)
		for column in columns:
			var x := (width - house_width) / 2 if columns == 1 else column * (width - house_width) / (columns - 1)
			image.blend_rect(native, Rect2i(0, 0, house_width, house_height), Vector2i(x, y))


static func _paint_graves(image: Image) -> void:
	var width := image.get_width()
	var height := image.get_height()
	_fill_native_ground(image, 15)
	var objects := OBJECTS.get_image()
	objects.convert(Image.FORMAT_RGBA8)
	var variants := [2, 3, 4, 6, 7]
	for y in range(12, height - 32, 48):
		for x in range(8, width - 32, 48):
			var hash_value := posmod(x * 17 + y * 71, 997)
			var px := clampi(x + hash_value % 13 - 6, 0, width - 32)
			var py := clampi(y + hash_value % 9 - 4, 0, height - 32)
			var variant := int(variants[hash_value % variants.size()])
			image.fill_rect(Rect2i(px - 3, py + 24, 38, 9), Color("8e825b"))
			image.blend_rect(objects, Rect2i(variant * 32, 192, 32, 32), Vector2i(px, py))
	# Broken low stonework marks a continuous raised burial plot, preserving its
	# actual blocked footprint without rows of identical giant debug headstones.
	for x in range(0, width, 12):
		image.fill_rect(Rect2i(x, height - 5, 10, 5), Color("71765a"))


static func _paint_cliff(image: Image) -> void:
	var width := image.get_width()
	var height := image.get_height()
	_fill_native_ground(image, 15)
	var native := ROCK.get_image()
	native.convert(Image.FORMAT_RGBA8)
	for y in range(-16, height, 72):
		for x in range(-24 + (y / 72 % 2) * 16, width, 80):
			image.blend_rect(native, Rect2i(0, 0, 128, 112), Vector2i(x, y))


static func _paint_bamboo(image: Image) -> void:
	var native := DECOR.get_image()
	native.convert(Image.FORMAT_RGBA8)
	_fill_native_ground(image, 15)
	for y in range(0, image.get_height() - 32, 36):
		for x in range(-16 + (y / 36 % 2) * 13, image.get_width(), 32):
			image.blend_rect(native, Rect2i(0, 128, 48, 64), Vector2i(x, y))


static func _paint_orchard(image: Image) -> void:
	_fill_native_ground(image, 15)
	var native := TREES.get_image()
	native.convert(Image.FORMAT_RGBA8)
	for y in range(0, image.get_height() - 32, 56):
		for x in range(-12 + (y / 56 % 2) * 18, image.get_width(), 48):
			var variant := posmod(x * 3 + y * 7, 5)
			image.blend_rect(native, Rect2i(variant * 64, 0, 64, 80), Vector2i(x, y))


static func _fill_native_ground(image: Image, mask: int) -> void:
	var ground := WANG.get_image()
	ground.convert(Image.FORMAT_RGBA8)
	for y in range(32, image.get_height(), 16):
		for x in range(0, image.get_width(), 16):
			image.blit_rect(ground, Rect2i(mask % 4 * 16, mask / 4 * 16, 16, 16), Vector2i(x, y))


static func _rect(values: Array) -> Rect2:
	return Rect2(float(values[0]), float(values[1]), float(values[2]), float(values[3]))
