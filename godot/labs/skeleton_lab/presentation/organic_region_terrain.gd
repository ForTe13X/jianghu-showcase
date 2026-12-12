extends RefCounted
## Cosmetic geography from a parent-validated, redacted map projection. This
## painter owns no world, travel, discovery, save, or random-stream authority.
## All ground samples use shared coordinates; cells are clipping boundaries,
## never raised cards. Generated paths are only supplied visible source edges.

const SCHEMA := 1
const HEX_SIZE := Vector2(52.0, 34.0)
const GRAIN := 8.0
const GROUND_DARK := Color("68715a")
const GROUND_LIGHT := Color("a8a077")
const FOG_DARK := Color("a3aa98")
const FOG_LIGHT := Color("bcc0ae")
const POLYGON_EPSILON := 0.001
const MIN_POLYGON_AREA := 0.001
const MIN_SCREEN_TRIANGLE_TWICE_AREA := 0.000001
const BACKGROUND_MARGIN := Vector2(192.0, 120.0)


static func project(source_projection: Dictionary) -> Dictionary:
	if source_projection.get("topology_id", "") != "hex_axial_6_v1" \
			or source_projection.get("region_id", "") != "region.qinghe.hex19_v1":
		return {}
	var nodes_v: Variant = source_projection.get("nodes")
	var edges_v: Variant = source_projection.get("edges")
	if not nodes_v is Array or (nodes_v as Array).size() != 19 or not edges_v is Array:
		return {}
	var cells: Array = []
	var by_id: Dictionary = {}
	var coords_seen: Dictionary = {}
	var all_points := PackedVector2Array()
	for node_v in nodes_v:
		if not node_v is Dictionary:
			return {}
		var node := node_v as Dictionary
		var axial_v: Variant = node.get("hex_cell")
		var rect_v: Variant = node.get("rect")
		if not axial_v is Array or (axial_v as Array).size() != 2 \
				or not rect_v is Array or (rect_v as Array).size() != 4 \
				or not node.get("redacted") is bool or not bool(node.get("expanded_hex", false)):
			return {}
		for value in axial_v:
			if not value is int:
				return {}
		for value in rect_v:
			if (not value is int and not value is float) or not is_finite(float(value)):
				return {}
		if float(rect_v[2]) <= 0.0 or float(rect_v[3]) <= 0.0:
			return {}
		var axial := Vector2i(int(axial_v[0]), int(axial_v[1]))
		var id := String(node.get("tile_id", ""))
		if id.is_empty() or by_id.has(id) or coords_seen.has(axial) \
				or maxi(maxi(absi(axial.x), absi(axial.y)), absi(axial.x + axial.y)) > 2:
			return {}
		var center := Vector2(float(rect_v[0]) + float(rect_v[2]) * 0.5,
			float(rect_v[1]) + float(rect_v[3]) * 0.5)
		var polygon := clean_polygon(_hex(center))
		if polygon.size() < 3:
			return {}
		var redacted := bool(node["redacted"])
		var cell := {"tile_id": id, "axial": axial, "center": center, "polygon": polygon,
			"redacted": redacted, "landmark": "" if redacted else _landmark(id),
			"ground": [], "features": [], "landmarks": [], "fog": []}
		cells.append(cell)
		by_id[id] = cell
		coords_seen[axial] = true
		all_points.append_array(polygon)
	cells.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a["tile_id"] < b["tile_id"])
	var routes: Array = []
	var seen_routes: Dictionary = {}
	for edge_v in edges_v:
		if not edge_v is Array or (edge_v as Array).size() != 2:
			return {}
		var a_id := String(edge_v[0])
		var b_id := String(edge_v[1])
		if not by_id.has(a_id) or not by_id.has(b_id) or a_id >= b_id:
			return {}
		var a: Dictionary = by_id[a_id]
		var b: Dictionary = by_id[b_id]
		var delta: Vector2i = a["axial"] - b["axial"]
		if maxi(maxi(absi(delta.x), absi(delta.y)), absi(delta.x + delta.y)) != 1:
			return {}
		var key := a_id + "|" + b_id
		if seen_routes.has(key):
			return {}
		seen_routes[key] = true
		# Redacted cells contribute no path, silhouette or environment decoration.
		if not bool(a["redacted"]) and not bool(b["redacted"]):
			var start: Vector2 = a["center"]
			var finish: Vector2 = b["center"]
			var middle := (start + finish) * 0.5
			var bend := (finish - start).orthogonal().normalized() * 2.0
			routes.append({"source_edge": [a_id, b_id],
				"points": PackedVector2Array([start, start.lerp(middle, 0.65) + bend,
					middle, middle.lerp(finish, 0.35) - bend, finish])})
	routes.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return String(a["source_edge"][0]) + "|" + String(a["source_edge"][1]) \
			< String(b["source_edge"][0]) + "|" + String(b["source_edge"][1]))
	var hull := clean_polygon(Geometry2D.convex_hull(all_points))
	if hull.size() < 3:
		return {}
	var bounds := Rect2(all_points[0], Vector2.ZERO)
	for point in all_points:
		bounds = bounds.expand(point)
	var origin := bounds.get_center()
	# Neutral original geography continues beyond the source-cell outline.
	# It reads coordinates only: no source IDs, biomes, routes or landmarks.
	var background_bounds := Rect2(bounds.position - BACKGROUND_MARGIN,
		bounds.size + BACKGROUND_MARGIN * 2.0)
	var background_polygon := clean_polygon(PackedVector2Array([
		background_bounds.position, Vector2(background_bounds.end.x, background_bounds.position.y),
		background_bounds.end, Vector2(background_bounds.position.x, background_bounds.end.y)]))
	var background: Array = []
	# A neutral, nonidentity undercoat covers the surface even if art is absent.
	# Textured margins exclude every source polygon, including hidden cells.
	background.append({"role": "surface_undercoat", "points": background_polygon,
		"color": GROUND_DARK})
	var outside_polygons := _outside_source_polygons(background_bounds, cells)
	if outside_polygons.is_empty():
		return {}
	for outside: PackedVector2Array in outside_polygons:
		background.append(_surface_primitive(outside, background_bounds, "anonymous_surface"))
	for cell: Dictionary in cells:
		_compose_cell(cell, background_bounds)
	if not _cache_triangles(background):
		return {}
	for cell: Dictionary in cells:
		for primitives: Array in [cell["ground"], cell["features"], cell["landmarks"]]:
			if not _cache_triangles(primitives):
				return {}
	return {"schema_version": SCHEMA, "cells": cells, "routes": routes,
		"hull": hull, "bounds": bounds, "origin": origin,
		"background": background, "background_bounds": background_bounds,
		"terrain_surface_bounds": background_bounds,
		"fog_frontier": _fog_frontier(cells),
		"source_edge_count": (edges_v as Array).size(), "cosmetic_only": true}


static func _hex(center: Vector2) -> PackedVector2Array:
	return PackedVector2Array([center + Vector2(0, -17), center + Vector2(26, -8.5),
		center + Vector2(26, 8.5), center + Vector2(0, 17),
		center + Vector2(-26, 8.5), center + Vector2(-26, -8.5)])


## Smooth analytic values are presentation grain, not gameplay randomness.
static func ground_color(point: Vector2) -> Color:
	var amount := clampf(0.48 + sin(point.x * 0.039 + point.y * 0.014) * 0.22
		+ cos(point.y * 0.062 - point.x * 0.019) * 0.19, 0.0, 1.0)
	return GROUND_DARK.lerp(GROUND_LIGHT, amount)


## Unknown material depends on public coordinates only, never a concealed ID,
## biome, landmark or route. Every sample is opaque before frontier softening.
static func fog_color(point: Vector2) -> Color:
	var amount := clampf(0.5 + sin(point.x * 0.013 + point.y * 0.021) * 0.16
		+ cos(point.y * 0.027 - point.x * 0.009) * 0.10, 0.0, 1.0)
	return FOG_DARK.lerp(FOG_LIGHT, amount)


## Coordinate-only shared world edges. Geometric contact controls fog shape;
## it does not add to the separately validated source routes or travel offers.
static func _fog_frontier(cells: Array) -> Array:
	var result: Array = []
	for first in cells.size():
		for second in range(first + 1, cells.size()):
			var a := cells[first] as Dictionary
			var b := cells[second] as Dictionary
			if bool(a["redacted"]) == bool(b["redacted"]):
				continue
			var shared := PackedVector2Array()
			for point: Vector2 in a["polygon"]:
				for other: Vector2 in b["polygon"]:
					if point.distance_squared_to(other) <= POLYGON_EPSILON * POLYGON_EPSILON:
						shared.append(point)
			if shared.size() != 2:
				continue
			if _point_less(shared[1], shared[0]):
				shared.reverse()
			result.append({"points": shared})
	result.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		var first: PackedVector2Array = a["points"]
		var second: PackedVector2Array = b["points"]
		return _point_less(first[1], second[1]) if first[0] == second[0] \
			else _point_less(first[0], second[0]))
	return result


static func _point_less(a: Vector2, b: Vector2) -> bool:
	return a.y < b.y if a.x == b.x else a.x < b.x


## Clip results may repeat vertices or retain a microscopic boundary sliver.
## Admit the exact cached ring before colors are assigned or drawing begins.
static func clean_polygon(points: PackedVector2Array) -> PackedVector2Array:
	var cleaned := PackedVector2Array()
	var epsilon_squared := POLYGON_EPSILON * POLYGON_EPSILON
	for point in points:
		if not point.is_finite():
			return PackedVector2Array()
		var repeated := false
		for existing in cleaned:
			if point.distance_squared_to(existing) <= epsilon_squared:
				repeated = true
				break
		if not repeated:
			cleaned.append(point)
	var changed := true
	while changed and cleaned.size() >= 3:
		changed = false
		for index in cleaned.size():
			var previous := cleaned[(index + cleaned.size() - 1) % cleaned.size()]
			var current := cleaned[index]
			var next := cleaned[(index + 1) % cleaned.size()]
			var incoming := current - previous
			var outgoing := next - current
			var tolerance := POLYGON_EPSILON * maxf(1.0, incoming.length() + outgoing.length())
			if absf(incoming.cross(outgoing)) <= tolerance:
				# A doubled-back edge is ambiguous geometry, not a redundant point.
				if incoming.dot(outgoing) < -epsilon_squared:
					return PackedVector2Array()
				cleaned.remove_at(index)
				changed = true
				break
	if cleaned.size() < 3:
		return PackedVector2Array()
	var twice_area := 0.0
	var anchor := cleaned[0]
	for index in cleaned.size():
		twice_area += (cleaned[index] - anchor).cross(cleaned[(index + 1) % cleaned.size()] - anchor)
	if absf(twice_area) * 0.5 <= MIN_POLYGON_AREA:
		return PackedVector2Array()
	for first in cleaned.size():
		var first_next := (first + 1) % cleaned.size()
		for second in range(first + 1, cleaned.size()):
			var second_next := (second + 1) % cleaned.size()
			if first_next == second or second_next == first:
				continue
			if _segments_intersect(cleaned[first], cleaned[first_next], cleaned[second], cleaned[second_next]):
				return PackedVector2Array()
	var triangles := _triangulate_local(cleaned)
	if triangles.size() != (cleaned.size() - 2) * 3:
		return PackedVector2Array()
	return cleaned


static func _triangulate_local(points: PackedVector2Array) -> PackedInt32Array:
	if points.size() < 3:
		return PackedInt32Array()
	# Ear clipping's signed-area calculation is less stable when a tiny clip
	# feature is far from the origin. Translation leaves topology unchanged.
	var local := PackedVector2Array()
	for point in points:
		local.append(point - points[0])
	return Geometry2D.triangulate_polygon(local)


static func _point_on_segment(point: Vector2, start: Vector2, finish: Vector2) -> bool:
	var edge := finish - start
	if absf(edge.cross(point - start)) > POLYGON_EPSILON * maxf(1.0, edge.length()):
		return false
	return point.x >= minf(start.x, finish.x) - POLYGON_EPSILON \
		and point.x <= maxf(start.x, finish.x) + POLYGON_EPSILON \
		and point.y >= minf(start.y, finish.y) - POLYGON_EPSILON \
		and point.y <= maxf(start.y, finish.y) + POLYGON_EPSILON


static func _segments_intersect(a: Vector2, b: Vector2, c: Vector2, d: Vector2) -> bool:
	if _point_on_segment(a, c, d) or _point_on_segment(b, c, d) \
			or _point_on_segment(c, a, b) or _point_on_segment(d, a, b):
		return true
	var ab_c := (b - a).cross(c - a)
	var ab_d := (b - a).cross(d - a)
	var cd_a := (d - c).cross(a - c)
	var cd_b := (d - c).cross(b - c)
	return ((ab_c > 0.0 and ab_d < 0.0) or (ab_c < 0.0 and ab_d > 0.0)) \
		and ((cd_a > 0.0 and cd_b < 0.0) or (cd_a < 0.0 and cd_b > 0.0))


static func _polygon_bounds(polygon: PackedVector2Array) -> Rect2:
	var bounds := Rect2(polygon[0], Vector2.ZERO)
	for point in polygon:
		bounds = bounds.expand(point)
	return bounds


static func _compose_cell(cell: Dictionary, surface_bounds: Rect2) -> void:
	var center: Vector2 = cell["center"]
	var polygon: PackedVector2Array = cell["polygon"]
	if bool(cell["redacted"]):
		# Adjacent hidden cells sample one material. No per-cell cloud mound,
		# hidden environment or internal fog boundary is composed.
		# Full opaque coverage survives even a discarded microscopic grain clip.
		cell["ground"].append({"role": "unknown_undercoat", "points": polygon,
			"color": fog_color(center)})
		_compose_ground(cell["ground"], polygon, true)
		return
	cell["ground"].append({"role": "known_undercoat", "points": polygon, "color": GROUND_DARK})
	cell["ground"].append(_surface_primitive(polygon, surface_bounds, "known_surface"))
	# Keep the known semantic landmark key for an independently admitted glyph
	# overlay. Do not combine the new surface with rejected vector symbols.


## All source vertices sample one global art surface. No ID or biome is read.
static func _surface_primitive(polygon: PackedVector2Array, surface_bounds: Rect2,
		role: String) -> Dictionary:
	var uvs := PackedVector2Array()
	for point: Vector2 in polygon:
		uvs.append((point - surface_bounds.position) / surface_bounds.size)
	return {"role": role, "points": polygon, "color": Color.WHITE,
		"texture_key": "terrain_surface", "uvs": uvs}


## Exact complement of ALL source hexes, not their convex hull. Splitting at
## every vertex Y makes each remaining occupied interval linear in its band.
## Complements are simple trapezoids: no holes or inferred travel geometry.
static func _outside_source_polygons(surface_bounds: Rect2, cells: Array) -> Array:
	var levels: Array[float] = [surface_bounds.position.y, surface_bounds.end.y]
	for cell: Dictionary in cells:
		for point: Vector2 in cell["polygon"]:
			if not levels.has(point.y):
				levels.append(point.y)
	levels.sort()
	var result: Array = []
	for band in range(levels.size() - 1):
		var top: float = levels[band]
		var bottom: float = levels[band + 1]
		if bottom - top <= POLYGON_EPSILON:
			continue
		var middle := (top + bottom) * 0.5
		var occupied: Array = []
		for cell: Dictionary in cells:
			var polygon: PackedVector2Array = cell["polygon"]
			var crossings: Array = []
			for edge in polygon.size():
				var a: Vector2 = polygon[edge]
				var b: Vector2 = polygon[(edge + 1) % polygon.size()]
				if middle <= minf(a.y, b.y) or middle >= maxf(a.y, b.y):
					continue
				var slope := (b.x - a.x) / (b.y - a.y)
				crossings.append({"x": a.x + (middle - a.y) * slope,
					"top": a.x + (top - a.y) * slope,
					"bottom": a.x + (bottom - a.y) * slope})
			if crossings.is_empty():
				continue
			# Source polygons are validated convex six-vertex hexes.
			if crossings.size() != 2:
				return []
			crossings.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
				return float(a["x"]) < float(b["x"]))
			occupied.append({"left": crossings[0], "right": crossings[1]})
		occupied.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
			return float(a["left"]["x"]) < float(b["left"]["x"]))
		var merged: Array = []
		for interval: Dictionary in occupied:
			if merged.is_empty():
				merged.append(interval.duplicate(true))
				continue
			var last: Dictionary = merged.back()
			if float(interval["left"]["x"]) <= float(last["right"]["x"]) + POLYGON_EPSILON:
				if float(interval["right"]["x"]) > float(last["right"]["x"]):
					last["right"] = interval["right"]
			else:
				merged.append(interval.duplicate(true))
		var cursor := {"x": surface_bounds.position.x, "top": surface_bounds.position.x,
			"bottom": surface_bounds.position.x}
		for interval: Dictionary in merged:
			_append_outside_band(result, cursor, interval["left"], top, bottom)
			cursor = interval["right"]
		var finish := {"x": surface_bounds.end.x, "top": surface_bounds.end.x,
			"bottom": surface_bounds.end.x}
		_append_outside_band(result, cursor, finish, top, bottom)
	return result


static func _append_outside_band(out: Array, left: Dictionary, right: Dictionary,
		top: float, bottom: float) -> void:
	if float(right["x"]) - float(left["x"]) <= POLYGON_EPSILON:
		return
	var polygon := clean_polygon(PackedVector2Array([
		Vector2(float(left["top"]), top), Vector2(float(right["top"]), top),
		Vector2(float(right["bottom"]), bottom), Vector2(float(left["bottom"]), bottom)]))
	if polygon.size() >= 3:
		out.append(polygon)


static func _compose_ground(out: Array, polygon: PackedVector2Array, unknown: bool = false) -> void:
	var bounds := _polygon_bounds(polygon)
	for y in range(floori(bounds.position.y / GRAIN), ceili(bounds.end.y / GRAIN)):
		for x in range(floori(bounds.position.x / GRAIN), ceili(bounds.end.x / GRAIN)):
			var at := Vector2(x, y) * GRAIN
			var square := PackedVector2Array([at, at + Vector2(GRAIN, 0), at + Vector2.ONE * GRAIN,
				at + Vector2(0, GRAIN)])
			for clipped in Geometry2D.intersect_polygons(square, polygon):
				var admitted := clean_polygon(clipped)
				if admitted.size() < 3:
					continue
				var vertex_colors := PackedColorArray()
				for vertex in admitted:
					vertex_colors.append(fog_color(vertex) if unknown else ground_color(vertex))
				out.append({"points": admitted, "colors": vertex_colors,
					"color": fog_color(at + Vector2.ONE * GRAIN * 0.5) if unknown \
						else ground_color(at + Vector2.ONE * GRAIN * 0.5)})








static func _landmark(id: String) -> String:
	match id:
		"tile.qinghe.town": return "town"
		"tile.qinghe.ruined_temple", "tile.qinghe.abandoned_escort": return "courtyard"
		"tile.qinghe.stone_buddha_cliff", "tile.qinghe.blackwind_foothill": return "cliff"
		"tile.qinghe.mass_grave": return "grave"
		"tile.qinghe.bamboo_road": return "bamboo"
	return "none"


static func paint(surface: CanvasItem, scene: Dictionary, to_screen: Callable, scale: float,
		terrain_texture: Texture2D = null) -> void:
	if scene.get("schema_version", 0) != SCHEMA or not to_screen.is_valid():
		return
	_draw_primitives(surface, scene.get("background", []), to_screen, terrain_texture)
	for cell: Dictionary in scene["cells"]:
		_draw_primitives(surface, cell["ground"], to_screen, terrain_texture)
	for cell: Dictionary in scene["cells"]:
		_draw_primitives(surface, cell["features"], to_screen, terrain_texture)
	for route: Dictionary in scene["routes"]:
		var points := _transform(route["points"], to_screen)
		surface.draw_polyline(points, Color("77775b"), maxf(1.1 * scale, 0.7), true)
		surface.draw_polyline(points, Color("c0b18a"), maxf(0.55 * scale, 0.45), true)
	for cell: Dictionary in scene["cells"]:
		_draw_primitives(surface, cell["landmarks"], to_screen, terrain_texture)
	# Only the shared known/unknown frontier receives a thin diffuse edge.
	# Hidden interiors are already fully covered; there are no raised cell lobes.
	for frontier: Dictionary in scene.get("fog_frontier", []):
		var points := _transform(frontier["points"], to_screen)
		surface.draw_polyline(points, Color(FOG_LIGHT, 0.16), maxf(2.2 * scale, 1.0), true)
		surface.draw_polyline(points, Color(FOG_DARK, 0.40), maxf(0.55 * scale, 0.6), true)


static func _draw_primitives(surface: CanvasItem, primitives: Array, to_screen: Callable,
		terrain_texture: Texture2D = null) -> void:
	for primitive: Dictionary in primitives:
		for triangle: Dictionary in projected_triangles(primitive, to_screen):
			# Submit an explicit triangle. Re-triangulating a translated float32
			# clip ring can fail even after its source ring passed Geometry2D.
			if primitive.get("texture_key", "") == "terrain_surface":
				if terrain_texture != null:
					surface.draw_primitive(triangle["points"], triangle["colors"], triangle["uvs"], terrain_texture)
			else:
				surface.draw_primitive(triangle["points"], triangle["colors"], PackedVector2Array())


static func _cache_triangles(primitives: Array) -> bool:
	for primitive: Dictionary in primitives:
		var points: PackedVector2Array = primitive["points"]
		var indices := _triangulate_local(points)
		if indices.size() != (points.size() - 2) * 3:
			return false
		primitive["triangles"] = indices
	return true


## The exact screen-space triangles submitted to CanvasItem. Colors use the
## same retained source indices; removing a collapsed triangle cannot shift
## the color correspondence of any remaining vertex.
static func projected_triangles(primitive: Dictionary, to_screen: Callable) -> Array:
	var out: Array = []
	if not to_screen.is_valid() or not primitive.get("triangles") is PackedInt32Array:
		return out
	var points: PackedVector2Array = primitive["points"]
	var indices: PackedInt32Array = primitive["triangles"]
	var colors: PackedColorArray = primitive.get("colors", PackedColorArray())
	var uvs_v: Variant = primitive.get("uvs", PackedVector2Array())
	if not uvs_v is PackedVector2Array:
		return out
	var uvs: PackedVector2Array = uvs_v
	var textured: bool = primitive.has("texture_key")
	if textured and (primitive["texture_key"] != "terrain_surface" or uvs.size() != points.size()):
		return out
	if not textured and not uvs.is_empty():
		return out
	for uv: Vector2 in uvs:
		if not uv.is_finite():
			return out
	if indices.size() % 3 != 0 or (not colors.is_empty() and colors.size() != points.size()):
		return out
	var projected := _transform(points, to_screen)
	for offset in range(0, indices.size(), 3):
		var triangle := PackedVector2Array()
		var vertex_colors := PackedColorArray()
		var source_indices := PackedInt32Array()
		var triangle_uvs := PackedVector2Array()
		for corner in 3:
			var index := indices[offset + corner]
			if index < 0 or index >= points.size():
				return []
			triangle.append(projected[index])
			vertex_colors.append(colors[index] if not colors.is_empty() else primitive["color"])
			source_indices.append(index)
			if textured:
				triangle_uvs.append(uvs[index])
		if not triangle[0].is_finite() or not triangle[1].is_finite() or not triangle[2].is_finite():
			continue
		var twice_area := (triangle[1] - triangle[0]).cross(triangle[2] - triangle[0])
		# A clip sliver can collapse at the final float32 translation. It has
		# no drawable area; all nondegenerate triangles retain their coverage.
		if absf(twice_area) <= MIN_SCREEN_TRIANGLE_TWICE_AREA:
			continue
		var row := {"points": triangle, "colors": vertex_colors, "source_indices": source_indices}
		if textured:
			row["uvs"] = triangle_uvs
			row["texture_key"] = "terrain_surface"
		out.append(row)
	return out


static func _transform(points: PackedVector2Array, to_screen: Callable) -> PackedVector2Array:
	var out := PackedVector2Array()
	for point in points:
		out.append(to_screen.call(point))
	return out
