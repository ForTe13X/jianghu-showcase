extends GutTest
## R10-06 contract gates for the isolated seven-node macro map.

const PANEL_SCENE := preload("res://labs/skeleton_lab/screens/world_map_panel.tscn")
const PANEL_SCRIPT := preload("res://labs/skeleton_lab/screens/world_map_panel.gd")
const OrganicTerrain := preload("res://labs/skeleton_lab/presentation/organic_region_terrain.gd")
const AVATAR_SCRIPT := preload("res://labs/skeleton_lab/screens/vignette_avatar.gd")
const TILE_DIR: String = "res://labs/world_tile_lab/data/tiles"

const ESCORT: String = "tile.qinghe.abandoned_escort"
const BAMBOO: String = "tile.qinghe.bamboo_road"
const BLACKWIND: String = "tile.qinghe.blackwind_foothill"
const MASS_GRAVE: String = "tile.qinghe.mass_grave"
const TEMPLE: String = "tile.qinghe.ruined_temple"
const STONE: String = "tile.qinghe.stone_buddha_cliff"
const TOWN: String = "tile.qinghe.town"


func test_authored_world_markers_distinguish_metropolitan_and_important_sites() -> void:
	assert_eq(Array(PANEL_SCRIPT.METROPOLITAN_TILE_IDS), [TOWN, STONE])
	assert_not_null(PANEL_SCRIPT.METROPOLITAN_MARKER)
	assert_not_null(PANEL_SCRIPT.IMPORTANT_SITE_MARKER)
	assert_eq(PANEL_SCRIPT.METROPOLITAN_MARKER.get_size(), Vector2(24, 24))
	assert_eq(PANEL_SCRIPT.IMPORTANT_SITE_MARKER.get_size(), Vector2(24, 24))


func _safe_rows() -> Array:
	var rows: Array = []
	var files := DirAccess.get_files_at(TILE_DIR)
	files.sort()
	for file in files:
		if not String(file).ends_with(".json"):
			continue
		var raw_v: Variant = JSON.parse_string(
			FileAccess.get_file_as_string(TILE_DIR.path_join(String(file))))
		assert_true(raw_v is Dictionary, "%s must parse as an object" % [file])
		if not raw_v is Dictionary:
			continue
		var raw := raw_v as Dictionary
		var raw_coords := raw["coords"] as Array
		rows.append({
			"tile_id": String(raw["id"]),
			"display_name": String(raw["display_name"]),
			"coords": [int(raw_coords[0]), int(raw_coords[1])],
			"visibility": String(raw["visibility"]),
		})
	assert_eq(rows.size(), 7, "the authored Qinghe fixture must contain seven tiles")
	return rows


func _map_input(current_id: String, neighbor_ids: Array, movement_enabled: bool = true,
		visibility: String = "known", current_entry_enabled: bool = true) -> Dictionary:
	var rows := _safe_rows()
	for row_v in rows:
		(row_v as Dictionary)["visibility"] = visibility
	return {
		"current_tile_id": current_id,
		"current_entry_enabled": current_entry_enabled,
		"movement_enabled": movement_enabled,
		"neighbor_ids": neighbor_ids.duplicate(),
		"tiles": rows,
	}


func _hex_id(q: int, r: int) -> String:
	return "tile.test.hex_%d_%d" % [q + 8, r + 8]


## The fixture enumerates a radius-two axial region independently of production
## content. Its exact source graph is explicit panel input, not renderer inference.
func _hex_input(visibility: String = "known") -> Dictionary:
	var rows: Array = []
	var coords_by_id: Dictionary = {}
	for r in range(-2, 3):
		for q in range(-2, 3):
			if absi(q + r) > 2:
				continue
			var id := _hex_id(q, r)
			coords_by_id[id] = Vector2i(q, r)
			rows.append({"tile_id": id, "display_name": "郊野%d%d" % [q + 8, r + 8],
				"coords": [q + 8, r + 8], "visibility": visibility})
	var edges: Array = []
	var neighbors: Array = []
	for first_v in coords_by_id:
		var first := String(first_v)
		var a: Vector2i = coords_by_id[first]
		for second_v in coords_by_id:
			var second := String(second_v)
			var b: Vector2i = coords_by_id[second]
			var delta := b - a
			if maxi(maxi(absi(delta.x), absi(delta.y)), absi(delta.x + delta.y)) != 1:
				continue
			if first < second:
				edges.append([first, second])
			if first == _hex_id(0, 0):
				neighbors.append(second)
	return {"tiles": rows, "current_tile_id": _hex_id(0, 0),
		"current_entry_enabled": true, "movement_enabled": true, "neighbor_ids": neighbors,
		"topology_id": "hex_axial_6_v1", "region_id": "region.qinghe.hex19_v1",
		"source_edges": edges}


func test_expanded_hex_region_projects_all_19_source_cells_and_exact_42_edges() -> void:
	var input := _hex_input()
	var before := JSON.stringify(input)
	var model: Dictionary = PANEL_SCRIPT.project(input)
	assert_eq((model["nodes"] as Array).size(), 19)
	assert_eq((model["edges"] as Array).size(), 42)
	assert_eq(model["topology_id"], "hex_axial_6_v1")
	assert_eq(model["region_id"], "region.qinghe.hex19_v1")
	var source_keys: Array = []
	for edge in input["source_edges"]:
		source_keys.append("%s|%s" % [edge[0], edge[1]])
	source_keys.sort()
	assert_eq(_edge_keys(model), source_keys)
	for row in input["tiles"]:
		var node := _node(model, String(row["tile_id"]))
		assert_true(bool(node["playable_hex"]))
		assert_true(bool(node["expanded_hex"]))
		assert_eq(node["hex_cell"], [int(row["coords"][0]) - 8, int(row["coords"][1]) - 8])
	assert_eq(JSON.stringify(input), before)
	(input["tiles"] as Array).reverse()
	(input["source_edges"] as Array).reverse()
	assert_eq(PANEL_SCRIPT.project(input), model, "source order cannot alter projection")


func test_organic_terrain_is_one_shared_lattice_and_deterministic_redacted_projection() -> void:
	var source := PANEL_SCRIPT.project(_hex_input())
	var before := source.duplicate(true)
	var terrain := OrganicTerrain.project(source)
	assert_false(terrain.is_empty())
	assert_eq(terrain["cells"].size(), 19)
	assert_eq(terrain["source_edge_count"], 42)
	assert_eq(terrain["routes"].size(), 42)
	var by_id: Dictionary = {}
	for cell: Dictionary in terrain["cells"]:
		by_id[cell["tile_id"]] = cell
		var ground: Array = cell["ground"]
		assert_eq(ground.size(), 2, "the known material owns one fallback and one exact surface")
		assert_eq(ground[0]["role"], "known_undercoat")
		assert_eq(ground[0]["points"], cell["polygon"])
		assert_eq((ground[0]["color"] as Color).a, 1.0)
		assert_false((ground[0] as Dictionary).has("texture_key"))
		assert_false((ground[0] as Dictionary).has("uvs"))
		assert_eq(ground[1]["role"], "known_surface")
		assert_eq(ground[1]["points"], cell["polygon"])
		assert_eq(ground[1]["texture_key"], "terrain_surface")
		assert_eq(ground[1]["color"], Color.WHITE)
	for edge: Array in source["edges"]:
		var a: PackedVector2Array = by_id[edge[0]]["polygon"]
		var b: PackedVector2Array = by_id[edge[1]]["polygon"]
		var shared := 0
		for vertex in a:
			for other in b:
				if vertex.distance_to(other) < 0.001:
					shared += 1
		assert_eq(shared, 2, "every source contact is one identical terrain edge")
	(source["nodes"] as Array).reverse()
	(source["edges"] as Array).reverse()
	assert_eq(OrganicTerrain.project(source), terrain, "presentation order changes no sampled geography")
	(source["nodes"] as Array).reverse()
	(source["edges"] as Array).reverse()
	assert_eq(source, before, "projection composes without mutating its parent DTO")


func test_organic_unknown_cells_have_opaque_shared_ground_without_hidden_features_or_clouds() -> void:
	var source := PANEL_SCRIPT.project(_hex_input("unknown"))
	var terrain := OrganicTerrain.project(source)
	assert_eq(terrain["routes"], [], "an unknown endpoint cannot disclose road geography")
	var hidden := 0
	for cell: Dictionary in terrain["cells"]:
		if not bool(cell["redacted"]):
			continue
		hidden += 1
		assert_eq(cell["landmark"], "")
		assert_eq(cell["features"], [])
		assert_eq(cell["landmarks"], [])
		assert_true(_has_complete_opaque_hidden_cover(cell),
			"the exact first hex undercoat covers every hidden point before opaque grain")
		assert_eq(cell["fog"], [], "hidden interiors cannot regain individual cloud mounds")
	assert_eq(hidden, 18, "current location is the only named cell in this fixture")
	var changed := source.duplicate(true)
	for node: Dictionary in changed["nodes"]:
		if bool(node["redacted"]):
			node["title_text"] = "SECRET TEMPLE"
	assert_eq(OrganicTerrain.project(changed), terrain,
		"concealed names cannot affect fog, terrain or silhouettes")


## Coverage is measured from the actual cached triangles, not a sum of grain
## plus its intentionally overlapping undercoat. This catches a missing cover,
## a translucent material and a missing submitted triangle independently.
func _has_complete_opaque_hidden_cover(cell: Dictionary) -> bool:
	var ground: Array = cell.get("ground", [])
	if ground.size() < 2:
		return false
	var cover: Dictionary = ground[0]
	if cover.get("role", "") != "unknown_undercoat" \
			or cover.get("points") != cell.get("polygon"):
		return false
	for primitive: Dictionary in ground:
		if primitive.has("texture_key") or primitive.has("uvs"):
			return false
		if not primitive.get("color") is Color or (primitive["color"] as Color).a != 1.0:
			return false
		for color: Color in primitive.get("colors", PackedColorArray()):
			if color.a != 1.0:
				return false
	return _cached_primitive_partition_complete(cover, cell["polygon"])


func _polygon_area(points: PackedVector2Array) -> float:
	var twice_area := 0.0
	for index in points.size():
		twice_area += points[index].cross(points[(index + 1) % points.size()])
	return absf(twice_area) * 0.5


func _edge_coordinate_key(points: PackedVector2Array) -> String:
	var endpoints: Array[String] = []
	for point in points:
		endpoints.append("%.6f,%.6f" % [point.x, point.y])
	endpoints.sort()
	return "|".join(endpoints)


## Independent boundary-edge ownership, rather than the renderer's search for
## two shared vertices between pairs of cells. Outer edges and equal-visibility
## contacts must never acquire a fog-frontier stroke.
func _expected_frontier_edges(cells: Array) -> Array:
	var owners: Dictionary = {}
	for cell: Dictionary in cells:
		var ring: PackedVector2Array = cell["polygon"]
		for index in ring.size():
			var key := _edge_coordinate_key(PackedVector2Array([
				ring[index], ring[(index + 1) % ring.size()]]))
			if not owners.has(key):
				owners[key] = []
			(owners[key] as Array).append(bool(cell["redacted"]))
	var expected: Array = []
	for key in owners:
		var states: Array = owners[key]
		if states.size() == 2 and states[0] != states[1]:
			expected.append(key)
	expected.sort()
	return expected


func _assert_exact_fog_frontier(terrain: Dictionary) -> void:
	var actual: Array = []
	var previous := PackedVector2Array()
	for frontier: Dictionary in terrain["fog_frontier"]:
		assert_eq(frontier.keys(), ["points"], "frontier metadata cannot carry a concealed identity")
		var points: PackedVector2Array = frontier["points"]
		assert_eq(points.size(), 2)
		if points.size() != 2:
			continue
		assert_true(points[0].is_finite() and points[1].is_finite())
		assert_true(points[0].x < points[1].x \
			or (points[0].x == points[1].x and points[0].y < points[1].y),
			"frontier endpoint order is canonical in public coordinates")
		if not previous.is_empty():
			assert_true(previous[0].x < points[0].x \
				or (previous[0].x == points[0].x and previous[0].y < points[0].y) \
				or (previous[0] == points[0] and (previous[1].x < points[1].x \
					or (previous[1].x == points[1].x and previous[1].y < points[1].y))))
		previous = points
		actual.append(_edge_coordinate_key(points))
	actual.sort()
	assert_eq(actual, _expected_frontier_edges(terrain["cells"]),
		"only exact shared known/unknown edges receive one frontier; never an unknown interior or outer hull")


## Diagnostic projector fixture: production input always names its current
## location. All-unknown exercises the painter alone without granting discovery.
func _all_unknown_terrain_source() -> Dictionary:
	var source: Dictionary = PANEL_SCRIPT.project(_hex_input("unknown"))
	for node: Dictionary in source["nodes"]:
		node["redacted"] = true
		node["title_text"] = "?"
	return source


func test_organic_fog_patterns_have_only_geographic_frontiers_and_stable_source_order() -> void:
	var known: Dictionary = PANEL_SCRIPT.project(_hex_input())
	var unknown := _all_unknown_terrain_source()
	var mixed: Dictionary = PANEL_SCRIPT.project(_hex_input("unknown"))
	for source: Dictionary in [known, unknown, mixed]:
		var before := source.duplicate(true)
		var terrain := OrganicTerrain.project(source)
		assert_false(terrain.is_empty())
		_assert_exact_fog_frontier(terrain)
		for cell: Dictionary in terrain["cells"]:
			assert_eq(cell["fog"], [])
			if bool(cell["redacted"]):
				assert_true(_has_complete_opaque_hidden_cover(cell))
				assert_eq(cell["landmark"], "")
				assert_eq(cell["features"], [])
				assert_eq(cell["landmarks"], [])
				assert_eq(cell["ground"][0]["color"], OrganicTerrain.fog_color(cell["center"]))
		if source == known or source == unknown:
			assert_eq(terrain["fog_frontier"], [], "uniform visibility has no internal fog frontier")
		else:
			assert_false((terrain["fog_frontier"] as Array).is_empty(),
				"a known island retains its own shared boundary rather than a convex fog hull")
		(source["nodes"] as Array).reverse()
		(source["edges"] as Array).reverse()
		assert_eq(OrganicTerrain.project(source), terrain)
		(source["nodes"] as Array).reverse()
		(source["edges"] as Array).reverse()
		assert_eq(source, before)
		# Removing cosmetic source routes cannot move geometric fog boundaries.
		var no_roads := source.duplicate(true)
		no_roads["edges"] = []
		assert_eq(OrganicTerrain.project(no_roads)["fog_frontier"], terrain["fog_frontier"])


func test_organic_unknown_cover_rejects_real_holes_or_translucency_in_negative_controls() -> void:
	var terrain := OrganicTerrain.project(_all_unknown_terrain_source())
	var cell: Dictionary = terrain["cells"][0]
	assert_true(_has_complete_opaque_hidden_cover(cell))
	var broken := cell.duplicate(true)
	(broken["ground"] as Array).remove_at(0)
	assert_false(_has_complete_opaque_hidden_cover(broken), "grain is not a replacement for the guaranteed cover")
	broken = cell.duplicate(true)
	broken["ground"][0]["color"] = Color(0.5, 0.5, 0.5, 0.5)
	assert_false(_has_complete_opaque_hidden_cover(broken))
	broken = cell.duplicate(true)
	var colors: PackedColorArray = broken["ground"][1]["colors"]
	colors[0] = Color(0.5, 0.5, 0.5, 0.5)
	broken["ground"][1]["colors"] = colors
	assert_false(_has_complete_opaque_hidden_cover(broken), "a grain vertex cannot reveal underlying geography")
	broken = cell.duplicate(true)
	var indices: PackedInt32Array = broken["ground"][0]["triangles"]
	indices.resize(indices.size() - 3)
	broken["ground"][0]["triangles"] = indices
	assert_false(_has_complete_opaque_hidden_cover(broken), "cached submission must cover the complete undercoat")


## Projector metadata only: this checks one global sampling domain, not source
## image opacity, texture lifetime, art admission or a native renderer result.
func test_organic_shared_texture_uvs_join_known_hexes_and_anonymous_margins() -> void:
	var terrain := OrganicTerrain.project(PANEL_SCRIPT.project(_hex_input()))
	var bounds: Rect2 = terrain["terrain_surface_bounds"]
	assert_eq(bounds, terrain["background_bounds"])
	assert_eq(bounds.size, Vector2(644, 376), "the admitted surface domain cannot reset per cell or zoom")
	var surfaces := _textured_surface_primitives(terrain)
	var samples: Dictionary = {}
	var shared_cells := 0
	var shared_margin := 0
	var mismatches := 0
	for surface: Dictionary in surfaces:
		var points: PackedVector2Array = surface["points"]
		var uvs: PackedVector2Array = surface["uvs"]
		assert_eq(uvs.size(), points.size())
		assert_eq(surface["color"], Color.WHITE, "the original surface is not tinted per hex")
		assert_eq(surface["texture_key"], "terrain_surface")
		for index in points.size():
			var expected: Vector2 = (points[index] - bounds.position) / bounds.size
			if uvs[index].distance_to(expected) > 0.000001 \
					or not uvs[index].is_finite() \
					or not Rect2(Vector2.ZERO, Vector2.ONE).grow(0.000001).has_point(uvs[index]):
				mismatches += 1
			if samples.has(points[index]):
				var prior: Dictionary = samples[points[index]]
				if (prior["uv"] as Vector2).distance_to(uvs[index]) > 0.000001:
					mismatches += 1
				if prior["primitive"] != surface and prior["role"] == "known_surface" \
						and surface["role"] == "known_surface":
					shared_cells += 1
				if prior["role"] != surface["role"]:
					shared_margin += 1
			else:
				samples[points[index]] = {"uv": uvs[index], "role": surface["role"], "primitive": surface}
	assert_gt(shared_cells, 0, "actual distinct known hexes must share tested world vertices")
	assert_gt(shared_margin, 0, "the source perimeter must join actual anonymous margin vertices")
	assert_eq(mismatches, 0, "a world vertex has one UV independent of its source cell or clipping polygon")


func test_organic_unknown_grain_colors_join_at_shared_coordinates_without_texture_metadata() -> void:
	var terrain := OrganicTerrain.project(_all_unknown_terrain_source())
	var samples: Dictionary = {}
	var shared := 0
	var mismatches := 0
	for cell: Dictionary in terrain["cells"]:
		for primitive: Dictionary in cell["ground"]:
			assert_false(primitive.has("texture_key"), "hidden geography has no original-art lookup")
			assert_false(primitive.has("uvs"), "opaque fog never carries a concealed surface coordinate")
			if primitive.get("role", "") == "unknown_undercoat":
				continue
			var points: PackedVector2Array = primitive["points"]
			var colors: PackedColorArray = primitive["colors"]
			for index in points.size():
				if colors[index] != OrganicTerrain.fog_color(points[index]) or colors[index].a != 1.0:
					mismatches += 1
				if samples.has(points[index]) and samples[points[index]]["cell"] != cell["tile_id"]:
					shared += 1
					if samples[points[index]]["color"] != colors[index]:
						mismatches += 1
				else:
					samples[points[index]] = {"cell": cell["tile_id"], "color": colors[index]}
	assert_gt(shared, 0, "compare actual shared vertices between distinct hidden cells")
	assert_eq(mismatches, 0, "fog grain and opacity continue to use only public world coordinates")


## Strip only identity annotations which are never drawn; retain the complete
## geometry, colors, triangle caches, order within a cell and all visible routes.
func _drawn_terrain_signature(terrain: Dictionary) -> Dictionary:
	var signature := terrain.duplicate(true)
	for cell: Dictionary in signature["cells"]:
		cell.erase("tile_id")
	(signature["cells"] as Array).sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		var x: Vector2 = a["center"]
		var y: Vector2 = b["center"]
		return x.y < y.y if x.x == y.x else x.x < y.x)
	for route: Dictionary in signature["routes"]:
		route.erase("source_edge")
	return signature


func test_organic_hidden_ids_biomes_and_titles_cannot_change_any_visible_primitive() -> void:
	var input := _hex_input("unknown")
	for row: Dictionary in input["tiles"]:
		if row["tile_id"] in [_hex_id(1, 0), _hex_id(0, 1)]:
			row["visibility"] = "known"
	var source: Dictionary = PANEL_SCRIPT.project(input)
	var before := source.duplicate(true)
	var terrain := OrganicTerrain.project(source)
	assert_false((terrain["routes"] as Array).is_empty(), "this case includes real visible routes to preserve")
	var changed := source.duplicate(true)
	var replacements: Dictionary = {}
	var secret_ids: Array[String] = [MASS_GRAVE, TEMPLE, STONE, BAMBOO, ESCORT, BLACKWIND]
	for node: Dictionary in changed["nodes"]:
		if not bool(node["redacted"]):
			continue
		var replacement: String = secret_ids.pop_back() if not secret_ids.is_empty() \
			else "tile.secret.hidden_%02d" % replacements.size()
		replacements[node["tile_id"]] = replacement
		node["tile_id"] = replacement
		node["title_text"] = "SECRET BURIAL TEMPLE"
		node["biome"] = "secret.marsh"
		node["terrain"] = "secret.mountain"
	for edge: Array in changed["edges"]:
		for index in 2:
			edge[index] = replacements.get(edge[index], edge[index])
		edge.sort()
	var altered := OrganicTerrain.project(changed)
	assert_false(altered.is_empty(), "identity substitution remains a valid projector-only redaction fixture")
	assert_eq(_drawn_terrain_signature(altered), _drawn_terrain_signature(terrain),
		"even recognized hidden landmark IDs cannot influence visible silhouettes, grain, frontier or routes")
	assert_eq(source, before, "renderer privacy checks cannot mutate the parent DTO")


func _cached_primitive_partition_complete(primitive: Dictionary, polygon: PackedVector2Array) -> bool:
	var identity := func(point: Vector2) -> Vector2: return point
	var triangles := OrganicTerrain.projected_triangles(primitive, identity)
	var covered := 0.0
	for index in triangles.size():
		var points: PackedVector2Array = triangles[index]["points"]
		var area := _polygon_area(points)
		covered += area
		if absf(_polygon_intersection_area(points, polygon) - area) > 0.05:
			return false
		for previous in index:
			if _polygon_intersection_area(points, triangles[previous]["points"]) > 0.05:
				return false
	return absf(covered - _polygon_area(polygon)) < 0.05


func _textured_surface_primitives(terrain: Dictionary) -> Array:
	var surfaces: Array = []
	for primitive: Dictionary in terrain["background"]:
		if primitive.has("texture_key"):
			surfaces.append(primitive)
	for cell: Dictionary in terrain["cells"]:
		for primitive: Dictionary in cell["ground"]:
			if primitive.has("texture_key"):
				surfaces.append(primitive)
	return surfaces


func _polygon_intersection_area(a: PackedVector2Array, b: PackedVector2Array) -> float:
	var area := 0.0
	for ring: PackedVector2Array in Geometry2D.intersect_polygons(a, b):
		area += _polygon_area(ring)
	return area


## Independent intersections and area conservation, not a second implementation
## of the proposed Y-band complement generator. Ignore the fallback undercoat
## when checking texture overlap: it intentionally covers the whole rectangle.
func _surface_partition_errors(terrain: Dictionary) -> Array[String]:
	var errors: Array[String] = []
	var bounds: Rect2 = terrain["terrain_surface_bounds"]
	var background: Array = terrain["background"]
	var rectangle := PackedVector2Array([bounds.position,
		Vector2(bounds.end.x, bounds.position.y), bounds.end,
		Vector2(bounds.position.x, bounds.end.y)])
	var undercoat: Dictionary = background[0]
	if undercoat.get("role") != "surface_undercoat" or undercoat.get("points") != rectangle \
			or (undercoat["color"] as Color).a != 1.0 \
			or undercoat.has("texture_key") or undercoat.has("uvs") \
			or not _cached_primitive_partition_complete(undercoat, rectangle):
		errors.append("opaque_rectangle_fallback")
	var outside_area := 0.0
	for index in range(1, background.size()):
		var surface: Dictionary = background[index]
		var points: PackedVector2Array = surface["points"]
		if surface.get("role") != "anonymous_surface" \
				or surface.get("texture_key") != "terrain_surface" or surface["color"] != Color.WHITE:
			errors.append("outside_surface_material")
		for point in points:
			if not bounds.grow(0.001).has_point(point):
				errors.append("outside_surface_out_of_bounds")
		var area := _polygon_area(points)
		outside_area += area
		if not _cached_primitive_partition_complete(surface, points):
			errors.append("outside_cached_triangle_cover")
		for cell: Dictionary in terrain["cells"]:
			if _polygon_intersection_area(points, cell["polygon"]) > 0.05:
				errors.append("texture_under_source_hex")
		for other in range(index + 1, background.size()):
			if _polygon_intersection_area(points, background[other]["points"]) > 0.05:
				errors.append("outside_texture_overlap")
	var source_area := 0.0
	for cell: Dictionary in terrain["cells"]:
		var area := _polygon_area(cell["polygon"])
		source_area += area
		if bool(cell["redacted"]):
			if not _has_complete_opaque_hidden_cover(cell):
				errors.append("hidden_surface_metadata_or_cover")
			continue
		var ground: Array = cell["ground"]
		if ground.size() != 2:
			errors.append("known_material_contract")
			continue
		var base: Dictionary = ground[0]
		var surface: Dictionary = ground[1]
		if base.get("role") != "known_undercoat" or base["points"] != cell["polygon"] \
				or (base["color"] as Color).a != 1.0 or base.has("uvs") or base.has("texture_key") \
				or not _cached_primitive_partition_complete(base, cell["polygon"]):
			errors.append("known_opaque_hex_fallback")
		if surface.get("role") != "known_surface" or surface["points"] != cell["polygon"] \
				or surface.get("texture_key") != "terrain_surface" or surface["color"] != Color.WHITE \
				or not _cached_primitive_partition_complete(surface, cell["polygon"]):
			errors.append("known_exact_hex_texture_cover")
	if absf(source_area + outside_area - bounds.get_area()) > 0.05:
		errors.append("surface_partition_gap_or_excess")
	return errors


func test_organic_surface_partition_covers_known_and_exterior_without_art_beneath_any_source_hex() -> void:
	var reference_background: Array = []
	for source: Dictionary in [PANEL_SCRIPT.project(_hex_input()),
			PANEL_SCRIPT.project(_hex_input("unknown")), _all_unknown_terrain_source()]:
		var terrain := OrganicTerrain.project(source)
		assert_eq(_surface_partition_errors(terrain), [],
			"actual cached surface geometry tiles the rectangle without gaps, overlap or hidden texture")
		if reference_background.is_empty():
			reference_background = (terrain["background"] as Array).duplicate(true)
		else:
			assert_eq(terrain["background"], reference_background,
				"anonymous margins exclude all19 hexes independently of discovery")


func test_organic_cached_surface_cover_refuses_equal_area_overlap_and_gap() -> void:
	# A diagnostic quad whose duplicated first triangle leaves an equal-sized
	# hole. Area conservation alone would falsely accept this cached cover.
	var points := PackedVector2Array([Vector2.ZERO, Vector2(2, 0), Vector2(2, 2), Vector2(0, 2)])
	var primitive := {"points": points, "triangles": PackedInt32Array([0, 1, 2, 0, 2, 3]),
		"color": Color.WHITE, "texture_key": "terrain_surface",
		"uvs": PackedVector2Array([Vector2.ZERO, Vector2.RIGHT, Vector2.ONE, Vector2.DOWN])}
	assert_true(_cached_primitive_partition_complete(primitive, points))
	primitive["triangles"] = PackedInt32Array([0, 1, 2, 0, 1, 2])
	var identity := func(point: Vector2) -> Vector2: return point
	var area := 0.0
	for triangle: Dictionary in OrganicTerrain.projected_triangles(primitive, identity):
		area += _polygon_area(triangle["points"])
	assert_eq(area, _polygon_area(points), "the negative control retains exactly the correct area")
	assert_false(_cached_primitive_partition_complete(primitive, points),
		"actual triangle intersection must detect overlap and its compensating uncovered hole")


func test_organic_surface_partition_negative_controls_detect_holes_overlap_and_hidden_texture() -> void:
	var terrain := OrganicTerrain.project(_all_unknown_terrain_source())
	assert_eq(_surface_partition_errors(terrain), [])
	var broken := terrain.duplicate(true)
	(broken["background"] as Array).remove_at(1)
	assert_true(_surface_partition_errors(broken).has("surface_partition_gap_or_excess"))
	broken = terrain.duplicate(true)
	(broken["background"] as Array).append((broken["background"][1] as Dictionary).duplicate(true))
	assert_true(_surface_partition_errors(broken).has("outside_texture_overlap"))
	broken = terrain.duplicate(true)
	var known := OrganicTerrain.project(PANEL_SCRIPT.project(_hex_input()))
	var hidden_texture: Dictionary = known["cells"][0]["ground"][1].duplicate(true)
	hidden_texture["role"] = "anonymous_surface"
	(broken["background"] as Array).append(hidden_texture)
	assert_true(_surface_partition_errors(broken).has("texture_under_source_hex"),
		"an opaque fog cover cannot excuse drawing original-art metadata under an unknown cell")
	broken = terrain.duplicate(true)
	broken["background"][0]["color"] = Color(0.5, 0.5, 0.5, 0.5)
	assert_true(_surface_partition_errors(broken).has("opaque_rectangle_fallback"))
	var cell: Dictionary = terrain["cells"][0].duplicate(true)
	cell["ground"][0]["texture_key"] = "terrain_surface"
	cell["ground"][0]["uvs"] = known["cells"][0]["ground"][1]["uvs"]
	assert_false(_has_complete_opaque_hidden_cover(cell), "even complete hidden cover must reject surface metadata")


func test_organic_paths_never_infer_missing_source_edges_and_reject_malformed_geometry() -> void:
	var source := PANEL_SCRIPT.project(_hex_input())
	(source["edges"] as Array).remove_at(0)
	var terrain := OrganicTerrain.project(source)
	assert_eq(terrain["source_edge_count"], 41)
	assert_eq(terrain["routes"].size(), 41)
	for route: Dictionary in terrain["routes"]:
		assert_true((source["edges"] as Array).has(route["source_edge"]))
	var malformed := source.duplicate(true)
	malformed["nodes"][0]["hex_cell"][0] = "0"
	assert_eq(OrganicTerrain.project(malformed), {})
	malformed = source.duplicate(true)
	malformed["nodes"][0]["rect"][0] = INF
	assert_eq(OrganicTerrain.project(malformed), {})
	malformed = source.duplicate(true)
	malformed["nodes"][0]["rect"][2] = 0
	assert_eq(OrganicTerrain.project(malformed), {})
	malformed = source.duplicate(true)
	malformed["edges"].append([_hex_id(-2, 0), _hex_id(2, 0)])
	assert_eq(OrganicTerrain.project(malformed), {})


func test_expanded_panel_selects_organic_surface_and_clear_retires_all_geometry() -> void:
	var panel := _mount(_hex_input())
	var scene: Dictionary = panel.get("_organic_scene")
	assert_eq(scene["schema_version"], 1)
	assert_eq(scene["cells"].size(), 19)
	panel.call("clear")
	assert_eq(panel.get("_organic_scene"), {}, "retired map has no old geography to paint")


func test_expanded_hex_map_never_adds_geometric_edges_missing_from_source() -> void:
	var input := _hex_input()
	var omitted := [_hex_id(1, 0), _hex_id(2, 0)]
	omitted.sort()
	assert_true((input["source_edges"] as Array).has(omitted))
	(input["source_edges"] as Array).erase(omitted)
	var model: Dictionary = PANEL_SCRIPT.project(input)
	assert_eq((model["edges"] as Array).size(), 41)
	assert_false(_edge_keys(model).has("%s|%s" % [omitted[0], omitted[1]]),
		"touching polygons alone cannot create travel")
	var current_edge := [_hex_id(0, 0), _hex_id(1, 0)]
	current_edge.sort()
	(input["source_edges"] as Array).erase(current_edge)
	assert_eq(PANEL_SCRIPT.project(input), {})
	assert_push_error("reachable neighbor lacks a source edge")


func test_expanded_hex_projection_rejects_wrong_pair_coords_and_forged_edges() -> void:
	var input := _hex_input()
	input["region_id"] = "region.qinghe.other"
	assert_eq(PANEL_SCRIPT.project(input), {})
	assert_push_error("unsupported source topology/region pair")
	input = _hex_input()
	(input["tiles"][0] as Dictionary)["coords"] = [5, 8]
	assert_eq(PANEL_SCRIPT.project(input), {})
	assert_push_error("outside radius 2")
	input = _hex_input()
	(input["source_edges"] as Array).append([_hex_id(-2, 0), _hex_id(2, 0)])
	assert_eq(PANEL_SCRIPT.project(input), {})
	assert_push_error("not an axial hex contact")
	input = _hex_input()
	(input["source_edges"] as Array).append((input["source_edges"][0] as Array).duplicate())
	assert_eq(PANEL_SCRIPT.project(input), {})
	assert_push_error("duplicate source edge")


func test_expanded_hex_focus_uses_screen_directions_and_reaches_all_six_routes() -> void:
	var input := _hex_input()
	var panel := _mount(input)
	panel.call("focus_qinghe_region")
	panel.call("_advance_camera_transition", 1.0)
	var current := _button(panel, _hex_id(0, 0))
	var east := _button(panel, _hex_id(1, 0))
	var west := _button(panel, _hex_id(-1, 0))
	assert_eq(current.get_node(current.focus_neighbor_right), east,
		"Right must select the horizontal neighbor before the diagonal")
	assert_eq(current.get_node(current.focus_neighbor_left), west)
	var northeast := _button(panel, _hex_id(1, -1))
	var southeast := _button(panel, _hex_id(0, 1))
	assert_eq(east.get_node(east.focus_neighbor_top), northeast)
	assert_eq(east.get_node(east.focus_neighbor_bottom), southeast)
	assert_eq(_focusable_child_ids(panel).size(), 7, "current entry and six source offers")
	for id in input["neighbor_ids"]:
		assert_true(bool(panel.call("focus_tile", String(id))))
		var focused: Button = _button(panel, String(id))
		assert_true(Rect2(Vector2.ZERO, Vector2(640, 360)).encloses(focused.get_rect()),
			"directional focus must reveal the actual permitted offer")
	assert_false(bool(panel.call("focus_tile", _hex_id(2, 0))))


func test_macro_map_uses_compact_markers_and_one_readable_current_route_plaque() -> void:
	var input := _hex_input()
	var panel := _mount(input)
	var model_before := (panel.get("_model") as Dictionary).duplicate(true)
	var plaque := panel.get_node("MacroLocation") as Label
	assert_true(plaque.visible)
	assert_string_contains(plaque.text, "郊野88", "the current place remains readable at macro scale")
	assert_eq(_focusable_child_ids(panel).size(), 7,
		"collapsing labels must retain current entry and all six real travel focus surfaces")
	var entry := panel.get_node("%RegionEntry") as Button
	for id_v in input["neighbor_ids"]:
		var id := String(id_v)
		var button := _button(panel, id)
		assert_lte(button.size.x, 16.0, "macro site names may not become overlapping full nameplates")
		assert_lte(button.size.y, 16.0)
		assert_eq(button.get_theme_color("font_color").a, 0.0,
			"the name is painted once in the plaque rather than repeated over the atlas")
		assert_false(entry.get_rect().intersects(button.get_rect()),
			"region entry must not cover a compact travel marker")
		assert_true(bool(panel.call("focus_tile", id)))
		assert_string_contains(plaque.text, button.text,
			"each cardinal-focus choice reveals the same supplied safe title")
	assert_eq(panel.get("_model"), model_before)


func test_organic_macro_fits_all_cells_with_transparent_markers_and_one_context_plaque() -> void:
	var panel := _mount(_hex_input())
	var nodes: Array = (panel.get("_model") as Dictionary)["nodes"]
	for viewport: Vector2 in [Vector2(628, 262), Vector2(628, 228), Vector2(1256, 524), Vector2(1256, 456)]:
		panel.size = viewport
		panel.call("_on_view_resized")
		panel.call("reset_camera")
		panel.call("_advance_camera_transition", 1.0)
		assert_true((panel.get_node("MacroLocation") as Label).visible,
			"one contextual nameplate remains readable without obscuring every source hex")
		var safe: Rect2 = panel.call("expanded_hex_safe_rect")
		for index in nodes.size():
			var first := _button(panel, String(nodes[index]["tile_id"]))
			assert_eq(first.get_theme_color("font_color").a, 0.0,
				"known names are read in the context plaque rather than painted across terrain")
			for state: String in ["normal", "hover", "pressed", "disabled", "focus"]:
				assert_true(first.get_theme_stylebox(state) is StyleBoxEmpty,
					"the source-backed hit region must not become an opaque terrain-covering rectangle")
			for point in panel.call("playable_hex_screen_points", String(nodes[index]["tile_id"])):
				assert_true(safe.grow(1.0).has_point(point),
					"macro overview retains all nineteen source polygons inside the actual map band")
			for other in range(index + 1, nodes.size()):
				var second := _button(panel, String(nodes[other]["tile_id"]))
				assert_false(first.get_rect().intersects(second.get_rect()),
					"source-backed pointer hit regions remain separated after macro fitting")
	assert_true(bool(panel.call("focus_tile", _hex_id(1, 0))))
	assert_string_contains((panel.get_node("MacroLocation") as Label).text, "郊野98")


func test_organic_region_zoom_magnifies_the_current_or_focused_cell_in_actual_short_map_bands() -> void:
	for current: String in [_hex_id(0, 0), _hex_id(2, 0)]:
		var input := _hex_input()
		input["current_tile_id"] = current
		var neighbors: Array = []
		for edge: Array in input["source_edges"]:
			if current in edge:
				neighbors.append(edge[1] if edge[0] == current else edge[0])
		input["neighbor_ids"] = neighbors
		var before := input.duplicate(true)
		var panel := _mount(input)
		var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
		var terrain_before: Dictionary = (panel.get("_organic_scene") as Dictionary).duplicate(true)
		for viewport: Vector2 in [Vector2(628, 262), Vector2(628, 228)]:
			panel.size = viewport
			panel.call("_on_view_resized")
			for target: String in [current, _hex_id(1, 0)]:
				panel.call("reset_camera")
				panel.call("_advance_camera_transition", 1.0)
				assert_true(bool(panel.call("focus_tile", target)))
				var macro: PackedVector2Array = panel.call("playable_hex_screen_points", target)
				var macro_span := macro[0].distance_to(macro[1])
				panel.call("focus_qinghe_region")
				panel.call("_advance_camera_transition", 1.0)
				var region: PackedVector2Array = panel.call("playable_hex_screen_points", target)
				assert_almost_eq(region[0].distance_to(region[1]) / macro_span, 1.60 / 0.90, 0.001,
					"region entry visibly magnifies real terrain by about 1.78 rather than changing labels alone")
				var safe: Rect2 = panel.call("expanded_hex_safe_rect")
				for point in region:
					assert_true(safe.grow(0.001).has_point(point),
						"the complete selected hex remains visible even from a boundary current location")
				var target_node := _node(model_before, target)
				var raw: Array = target_node["rect"]
				var source_center := Vector2(float(raw[0]) + float(raw[2]) * 0.5,
					float(raw[1]) + float(raw[3]) * 0.5)
				var actual_center: Vector2 = panel.call("_map_position_to_screen", source_center)
				assert_lt(actual_center.distance_to(safe.get_center()), 0.001,
					"region entry centers the current or focused permitted source cell")
				var outside := 0
				for node: Dictionary in model_before["nodes"]:
					for point in panel.call("playable_hex_screen_points", String(node["tile_id"])):
						if not safe.has_point(point):
							outside += 1
				assert_gt(outside, 0, "regional zoom intentionally shows a nearby subset rather than refitting all19")
		assert_eq(input, before)
		assert_eq(panel.get("_model"), model_before)
		assert_eq(panel.get("_organic_scene"), terrain_before)


func test_organic_camera_round_trips_actual_ground_and_magnifies_every_zoom_step() -> void:
	var input := _hex_input()
	var input_before := JSON.stringify(input)
	var panel := _mount(input)
	var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	var terrain_before: Dictionary = (panel.get("_organic_scene") as Dictionary).duplicate(true)
	assert_eq(model_before["nodes"].size(), 19)
	assert_eq(model_before["edges"].size(), 42)
	var origin: Vector2 = terrain_before["origin"]
	for viewport: Vector2 in [Vector2(628, 262), Vector2(628, 228), Vector2(628, 356), Vector2(1256, 712)]:
		panel.size = viewport
		panel.call("_on_view_resized")
		var previous_distance := 0.0
		for zoom: float in [1.0, 1.16, 1.30, 1.46, 2.05, 2.20, 2.36, 3.0]:
			panel.call("_begin_camera_transition", zoom, origin)
			panel.call("_advance_camera_transition", 1.0)
			var safe: Rect2 = panel.call("expanded_hex_safe_rect")
			var screen_origin: Vector2 = panel.call("_map_position_to_screen", origin)
			assert_lt(screen_origin.distance_to(safe.get_center()), 0.001,
				"organic ground stays centered on the actual reserved map band")
			for node: Dictionary in model_before["nodes"]:
				var raw: Array = node["rect"]
				var point := Vector2(float(raw[0]) + float(raw[2]) * 0.5,
					float(raw[1]) + float(raw[3]) * 0.5)
				var projected: Vector2 = panel.call("_map_position_to_screen", point)
				var restored: Vector2 = panel.call("_screen_to_world", projected)
				assert_lt(restored.distance_to(point), 0.001,
					"input inverse uses the same actual nineteen-cell ground transform")
			var screen_neighbor: Vector2 = panel.call("_map_position_to_screen", origin + Vector2(52, 0))
			var distance := screen_neighbor.distance_to(screen_origin)
			assert_gt(distance, previous_distance,
				"each zoom step magnifies real ground instead of only translating its markers")
			previous_distance = distance
	assert_eq(panel.get("_model"), model_before)
	assert_eq(panel.get("_organic_scene"), terrain_before)
	assert_eq(JSON.stringify(input), input_before)


func test_organic_wheel_zoom_preserves_off_center_ground_anchor_across_lod_boundaries() -> void:
	var panel := _mount(_hex_input())
	var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	var terrain: Dictionary = panel.get("_organic_scene")
	var origin: Vector2 = terrain["origin"]
	for viewport: Vector2 in [Vector2(628, 262), Vector2(628, 228), Vector2(628, 356), Vector2(1256, 712)]:
		panel.size = viewport
		panel.call("_on_view_resized")
		for from_zoom: float in [1.0, 1.24, 1.94, 2.12]:
			panel.call("_begin_camera_transition", from_zoom, origin)
			panel.call("_advance_camera_transition", 1.0)
			var anchor := viewport * Vector2(0.68, 0.35)
			var ground_at_cursor: Vector2 = panel.call("_screen_to_world", anchor)
			var span_before: float = panel.call("_expanded_hex_scale")
			var wheel := InputEventMouseButton.new()
			wheel.button_index = MOUSE_BUTTON_WHEEL_UP
			wheel.pressed = true
			wheel.position = anchor
			panel.call("_gui_input", wheel)
			panel.call("_advance_camera_transition", 1.0)
			var cursor_after: Vector2 = panel.call("_map_position_to_screen", ground_at_cursor)
			assert_lt(cursor_after.distance_to(anchor), 0.001,
				"off-center wheel keeps the same ground under the cursor across old blend and fit seams")
			assert_gt(float(panel.call("_expanded_hex_scale")), span_before)
	assert_eq(panel.get("_model"), model_before)


func test_organic_shoulder_zoom_preserves_view_center_from_macro_reset() -> void:
	var panel := _mount(_hex_input())
	var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	for viewport: Vector2 in [Vector2(628, 262), Vector2(628, 228), Vector2(628, 356), Vector2(1256, 712)]:
		panel.size = viewport
		panel.call("_on_view_resized")
		panel.call("reset_camera")
		panel.call("_advance_camera_transition", 1.0)
		var anchor := viewport * 0.5
		var ground_at_center: Vector2 = panel.call("_screen_to_world", anchor)
		var scale_before: float = panel.call("_expanded_hex_scale")
		var shoulder := InputEventJoypadButton.new()
		shoulder.button_index = JOY_BUTTON_RIGHT_SHOULDER
		shoulder.pressed = true
		assert_true(bool(panel.call("handle_controller_input", shoulder)))
		panel.call("_advance_camera_transition", 1.0)
		assert_almost_eq(float((panel.call("camera_state") as Dictionary)["zoom"]), 1.16, 0.0001)
		var screen_after: Vector2 = panel.call("_map_position_to_screen", ground_at_center)
		assert_lt(screen_after.distance_to(anchor), 0.001,
			"centered shoulder zoom must not drift toward a legacy painting anchor")
		assert_gt(float(panel.call("_expanded_hex_scale")), scale_before)
	assert_eq(panel.get("_model"), model_before)


func test_organic_panned_wheel_and_shoulder_zoom_keep_the_anchor_without_revealing_an_offscreen_current_hex() -> void:
	var input := _hex_input()
	var before := input.duplicate(true)
	var panel := _mount(input)
	var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	var terrain_before: Dictionary = (panel.get("_organic_scene") as Dictionary).duplicate(true)
	var bounds: Rect2 = terrain_before["background_bounds"]
	watch_signals(panel)
	for viewport: Vector2 in [Vector2(628, 262), Vector2(628, 228)]:
		panel.size = viewport
		panel.call("_on_view_resized")
		for kind: String in ["wheel", "shoulder"]:
			assert_true(bool(panel.call("focus_current_hex")))
			panel.call("focus_qinghe_region")
			panel.call("_advance_camera_transition", 1.0)
			assert_almost_eq(float((panel.call("camera_state") as Dictionary)["zoom"]), 2.2, 0.0001)
			var pan := Vector2(0, viewport.y * 0.75)
			panel.call("pan_camera", pan)
			var actual_pan: Vector2 = (panel.call("camera_state") as Dictionary)["offset"]
			assert_lt(actual_pan.distance_to(pan), 0.001, "the setup pan is not itself clamped")
			for point in panel.call("playable_hex_screen_points", _hex_id(0, 0)):
				assert_gt(point.y, viewport.y, "every corner of the still-focused current hex starts offscreen")
			var anchor := viewport * (Vector2(0.64, 0.42) if kind == "wheel" else Vector2(0.5, 0.5))
			var ground_at_anchor: Vector2 = panel.call("_screen_to_world", anchor)
			# Above region zoom, the public curve scales in direct zoom ratio.
			# Derive the requested world window independently of the clamp helper.
			var next_scale := float(panel.call("_expanded_hex_scale")) * 2.36 / 2.2
			var expected_window := Rect2(ground_at_anchor - anchor / next_scale, viewport / next_scale)
			assert_true(bounds.grow(0.001).encloses(expected_window),
				"the requested anchored window fits the real surface, so no clamp correction is needed")
			if kind == "wheel":
				var wheel := InputEventMouseButton.new()
				wheel.button_index = MOUSE_BUTTON_WHEEL_UP
				wheel.pressed = true
				wheel.position = anchor
				panel.call("_gui_input", wheel)
			else:
				var shoulder := InputEventJoypadButton.new()
				shoulder.button_index = JOY_BUTTON_RIGHT_SHOULDER
				shoulder.pressed = true
				assert_true(bool(panel.call("handle_controller_input", shoulder)))
			panel.call("_advance_camera_transition", 1.0)
			assert_almost_eq(float((panel.call("camera_state") as Dictionary)["zoom"]), 2.36, 0.0001)
			var restored: Vector2 = panel.call("_map_position_to_screen", ground_at_anchor)
			assert_lt(restored.distance_to(anchor), 0.001,
				"generic zoom preserves its real cursor/center anchor after pan instead of snapping to current focus")
			assert_eq(panel.call("focused_tile_id"), _hex_id(0, 0))
			for point in panel.call("playable_hex_screen_points", _hex_id(0, 0)):
				assert_gt(point.y, viewport.y, "camera zoom alone must not reveal the distant current hex")
	assert_eq(panel.get("_model"), model_before)
	assert_eq(panel.get("_organic_scene"), terrain_before)
	assert_eq(input, before)
	assert_signal_not_emitted(panel, "move_requested")
	assert_signal_not_emitted(panel, "current_hex_enter_requested")
	assert_signal_not_emitted(panel, "submap_entered")


func test_organic_pan_clamps_to_its_own_continuous_surface_at_both_viewport_sizes() -> void:
	var panel := _mount(_hex_input())
	var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	var terrain_before: Dictionary = (panel.get("_organic_scene") as Dictionary).duplicate(true)
	var origin: Vector2 = terrain_before["origin"]
	var bounds: Rect2 = terrain_before["background_bounds"]
	for viewport: Vector2 in [Vector2(628, 262), Vector2(628, 228), Vector2(628, 356), Vector2(1256, 712)]:
		panel.size = viewport
		panel.call("_on_view_resized")
		for zoom: float in [1.0, 2.2, 3.0]:
			for delta: Vector2 in [Vector2(10000, 10000), Vector2(-10000, 10000),
					Vector2(10000, -10000), Vector2(-10000, -10000)]:
				panel.call("_begin_camera_transition", zoom, origin)
				panel.call("_advance_camera_transition", 1.0)
				panel.call("pan_camera", delta)
				for corner: Vector2 in [Vector2.ZERO, Vector2(viewport.x, 0), viewport,
						Vector2(0, viewport.y)]:
					var world_corner: Vector2 = panel.call("_screen_to_world", corner)
					assert_true(bounds.grow(0.001).has_point(world_corner),
						"extreme pan cannot expose beyond the actual painted organic surface")
				var clamped: Dictionary = panel.call("camera_state")
				panel.call("pan_camera", delta)
				var repeated: Dictionary = panel.call("camera_state")
				assert_lt((clamped["offset"] as Vector2).distance_to(repeated["offset"]), 0.001,
					"the visible ground boundary is a stable clamp, independent of legacy painting bounds")
	panel.call("reset_camera")
	panel.call("_advance_camera_transition", 1.0)
	assert_eq(panel.call("camera_state"), {"zoom": 1.0, "offset": Vector2.ZERO})
	assert_eq(panel.get("_model"), model_before)
	assert_eq(panel.get("_organic_scene"), terrain_before)


func test_organic_clipped_terrain_caches_valid_local_triangles() -> void:
	for visibility: String in ["known", "unknown"]:
		var terrain := OrganicTerrain.project(PANEL_SCRIPT.project(_hex_input(visibility)))
		var groups: Array = [terrain.get("background", [])]
		for cell: Dictionary in terrain["cells"]:
			groups.append_array([cell["ground"], cell["features"], cell["landmarks"]])
		for primitives: Array in groups:
			for primitive: Dictionary in primitives:
				var points: PackedVector2Array = primitive["points"]
				assert_gte(points.size(), 3)
				var local := PackedVector2Array()
				for point in points:
					local.append(point - points[0])
				assert_eq(Geometry2D.triangulate_polygon(local).size(), (points.size() - 2) * 3,
					"source admission triangulates local rings before screen translation")
				assert_eq((primitive["triangles"] as PackedInt32Array).size(), (points.size() - 2) * 3)
				if primitive.has("colors"):
					assert_eq((primitive["colors"] as PackedColorArray).size(), points.size())
				if primitive.has("texture_key"):
					assert_eq(primitive["texture_key"], "terrain_surface")
					assert_eq((primitive["uvs"] as PackedVector2Array).size(), points.size())
	var repeated := PackedVector2Array([Vector2(0, 0), Vector2(2, 0), Vector2(2, 0),
		Vector2(2, 2), Vector2(0, 2), Vector2(0, 0)])
	assert_eq(OrganicTerrain.clean_polygon(repeated).size(), 4,
		"Clipper-style repeated and closing vertices do not reach the canvas triangulator")
	assert_eq(OrganicTerrain.clean_polygon(PackedVector2Array([Vector2.ZERO, Vector2.ONE,
		Vector2(2, 2)])), PackedVector2Array(), "zero-area contacts are discarded")
	assert_eq(OrganicTerrain.clean_polygon(PackedVector2Array([Vector2.ZERO, Vector2(2, 2),
		Vector2(0, 2), Vector2(2, 0)])), PackedVector2Array(), "crossed rings are discarded")


func test_organic_draw_triangles_survive_actual_macro_region_and_detail_projections() -> void:
	for visibility: String in ["known", "unknown"]:
		var panel := _mount(_hex_input(visibility))
		var terrain: Dictionary = panel.get("_organic_scene")
		var groups: Array = [terrain["background"]]
		for cell: Dictionary in terrain["cells"]:
			groups.append_array([cell["ground"], cell["features"], cell["landmarks"]])
		for viewport: Vector2 in [Vector2(628, 230), Vector2(1256, 460)]:
			panel.size = viewport
			panel.call("_on_view_resized")
			for zoom: float in [PANEL_SCRIPT.CAMERA_MIN_ZOOM, PANEL_SCRIPT.QINGHE_REGION_ZOOM,
					PANEL_SCRIPT.CAMERA_MAX_ZOOM]:
				var center: Vector2 = PANEL_SCRIPT.GLOBE_CENTER if zoom == PANEL_SCRIPT.CAMERA_MIN_ZOOM \
					else PANEL_SCRIPT.REGION_LANDSCAPE_RECT.get_center()
				panel.call("_begin_camera_transition", zoom, center)
				panel.call("_advance_camera_transition", 1.0)
				var submitted := 0
				var invalid := 0
				var color_mismatches := 0
				var uv_mismatches := 0
				var textured_submitted := 0
				for primitives: Array in groups:
					for primitive: Dictionary in primitives:
						for triangle: Dictionary in OrganicTerrain.projected_triangles(primitive,
								Callable(panel, "_map_position_to_screen")):
							submitted += 1
							var points: PackedVector2Array = triangle["points"]
							var colors: PackedColorArray = triangle["colors"]
							if primitive.has("texture_key"):
								textured_submitted += 1
								if triangle.get("texture_key", "") != "terrain_surface" \
										or (triangle.get("uvs", PackedVector2Array()) as PackedVector2Array).size() != 3:
									uv_mismatches += 1
									continue
							elif triangle.has("texture_key") or triangle.has("uvs"):
								uv_mismatches += 1
							if points.size() != 3 or colors.size() != 3:
								invalid += 1
								continue
							var twice_area := (points[1] - points[0]).cross(points[2] - points[0])
							if not points[0].is_finite() or not points[1].is_finite() \
									or not points[2].is_finite() \
									or absf(twice_area) <= OrganicTerrain.MIN_SCREEN_TRIANGLE_TWICE_AREA:
								invalid += 1
							for corner in 3:
								var index: int = triangle["source_indices"][corner]
								var expected: Color = primitive["colors"][index] if primitive.has("colors") \
									else primitive["color"]
								if colors[corner] != expected:
									color_mismatches += 1
								if primitive.has("texture_key") and triangle.has("uvs"):
									if triangle["uvs"][corner] != primitive["uvs"][index]:
										uv_mismatches += 1
				assert_gt(submitted, 0, "each real camera projection must retain drawable terrain")
				assert_eq(invalid, 0, "native draw receives only finite nondegenerate three-vertex primitives")
				assert_eq(color_mismatches, 0, "projected triangles preserve matching source vertex colors")
				assert_gt(textured_submitted, 0, "actual camera projection retains anonymous or known surface triangles")
				assert_eq(uv_mismatches, 0, "submitted UVs retain their actual source indices through camera changes")


func test_organic_screen_projection_discards_only_collapsed_triangles_without_color_reindexing() -> void:
	var primitive := {"points": PackedVector2Array([Vector2.ZERO, Vector2.RIGHT, Vector2.ONE, Vector2.DOWN]),
		"colors": PackedColorArray([Color.RED, Color.GREEN, Color.BLUE, Color.WHITE]),
		"triangles": PackedInt32Array([0, 1, 2, 0, 2, 3]), "color": Color.BLACK}
	var collapsed := func(point: Vector2) -> Vector2: return Vector2(point.x, 0)
	assert_eq(OrganicTerrain.projected_triangles(primitive, collapsed), [],
		"a final-coordinate zero-area feature has no drawable coverage")
	var flat_color: Dictionary = primitive.duplicate(true)
	flat_color.erase("colors")
	var translated := func(point: Vector2) -> Vector2: return point * 0.25 + Vector2(527.125, 219.375)
	var triangles := OrganicTerrain.projected_triangles(primitive, translated)
	assert_eq(triangles.size(), 2)
	assert_eq(triangles[0]["colors"], PackedColorArray([Color.RED, Color.GREEN, Color.BLUE]))
	assert_eq(triangles[1]["colors"], PackedColorArray([Color.RED, Color.BLUE, Color.WHITE]))
	for triangle: Dictionary in OrganicTerrain.projected_triangles(flat_color, translated):
		assert_eq(triangle["colors"], PackedColorArray([Color.BLACK, Color.BLACK, Color.BLACK]))


## Synthetic metadata only, deliberately without a Texture2D or admitted PNG.
## Each source vertex has a unique color and UV so discarded triangles cannot
## shift either array and pass by coincidence.
func test_organic_textured_triangle_uvs_keep_source_indices_when_either_triangle_collapses() -> void:
	var primitive := {"points": PackedVector2Array([Vector2.ZERO, Vector2(2, 0), Vector2(2, 2), Vector2(0, 2)]),
		"colors": PackedColorArray([Color.RED, Color.GREEN, Color.BLUE, Color.WHITE]),
		"triangles": PackedInt32Array([0, 1, 2, 0, 2, 3]), "color": Color.WHITE,
		"texture_key": "terrain_surface", "uvs": PackedVector2Array([
			Vector2(0.1, 0.2), Vector2(0.8, 0.2), Vector2(0.8, 0.9), Vector2(0.1, 0.9)])}
	var before := primitive.duplicate(true)
	var collapse_first := func(point: Vector2) -> Vector2:
		return Vector2(10, 20) if point == Vector2(2, 0) else point * 2.0 + Vector2(10, 20)
	var collapse_second := func(point: Vector2) -> Vector2:
		return Vector2(10, 20) if point == Vector2(0, 2) else point * 2.0 + Vector2(10, 20)
	var cases: Array = [[collapse_first, PackedInt32Array([0, 2, 3])],
		[collapse_second, PackedInt32Array([0, 1, 2])]]
	for row: Array in cases:
		var triangles := OrganicTerrain.projected_triangles(primitive, row[0])
		assert_eq(triangles.size(), 1)
		assert_eq(triangles[0]["source_indices"], row[1])
		assert_eq(triangles[0]["texture_key"], "terrain_surface")
		for corner in 3:
			var index: int = row[1][corner]
			assert_eq(triangles[0]["uvs"][corner], primitive["uvs"][index])
			assert_eq(triangles[0]["colors"][corner], primitive["colors"][index])
			assert_eq(triangles[0]["points"][corner], (row[0] as Callable).call(primitive["points"][index]))
	var collapse_all := func(point: Vector2) -> Vector2: return Vector2(point.x, 0)
	assert_eq(OrganicTerrain.projected_triangles(primitive, collapse_all), [])
	assert_eq(primitive, before)
	var untextured := primitive.duplicate(true)
	untextured.erase("texture_key")
	untextured.erase("uvs")
	for triangle: Dictionary in OrganicTerrain.projected_triangles(untextured, collapse_first):
		assert_false(triangle.has("texture_key"))
		assert_false(triangle.has("uvs"), "historical untextured triangle output retains its exact shape")


func test_organic_textured_triangle_projection_refuses_malformed_uv_metadata() -> void:
	var primitive := {"points": PackedVector2Array([Vector2.ZERO, Vector2.RIGHT, Vector2.ONE]),
		"triangles": PackedInt32Array([0, 1, 2]), "color": Color.WHITE,
		"texture_key": "terrain_surface", "uvs": PackedVector2Array([Vector2.ZERO, Vector2.RIGHT, Vector2.ONE])}
	var identity := func(point: Vector2) -> Vector2: return point
	assert_eq(OrganicTerrain.projected_triangles(primitive, identity).size(), 1)
	for invalid: Variant in [[Vector2.ZERO, Vector2.RIGHT, Vector2.ONE],
			PackedVector2Array(), PackedVector2Array([Vector2.ZERO, Vector2.ONE]),
			PackedVector2Array([Vector2.ZERO, Vector2(INF, 0), Vector2.ONE]),
			PackedVector2Array([Vector2.ZERO, Vector2(NAN, 0), Vector2.ONE])]:
		var broken := primitive.duplicate(true)
		broken["uvs"] = invalid
		assert_eq(OrganicTerrain.projected_triangles(broken, identity), [],
			"missing, wrong-type, truncated and nonfinite UVs cannot reach native draw calls")
	var broken := primitive.duplicate(true)
	broken["texture_key"] = "secret_surface"
	assert_eq(OrganicTerrain.projected_triangles(broken, identity), [])
	broken = primitive.duplicate(true)
	broken.erase("uvs")
	assert_eq(OrganicTerrain.projected_triangles(broken, identity), [])
	broken = primitive.duplicate(true)
	broken.erase("texture_key")
	assert_eq(OrganicTerrain.projected_triangles(broken, identity), [],
		"orphaned UVs cannot silently change the untextured API")


func test_macro_selected_route_plaque_keeps_fog_redaction_and_pending_confirmation() -> void:
	var panel := _mount(_hex_input("unknown"))
	var plaque := panel.get_node("MacroLocation") as Label
	var target := _hex_id(1, 0)
	assert_true(bool(panel.call("focus_tile", target)))
	assert_string_contains(plaque.text, "?")
	assert_false(plaque.text.contains("郊野98"), "macro focus cannot reveal an unknown source name")
	assert_true(bool(panel.call("set_pending_route", target)))
	assert_string_contains(plaque.text, String(SkeletonBattleLog.UI["travel_press_again"]))
	panel.call("clear_pending_route")
	assert_false(plaque.text.contains(String(SkeletonBattleLog.UI["travel_press_again"])))
	assert_eq(_button(panel, target).text, "?")
	panel.call("clear")
	assert_false(plaque.visible, "a retired projection cannot leave its old place name onscreen")


func test_organic_route_hint_follows_only_a_safe_permitted_selection_without_travel_or_graph_mutation() -> void:
	var current := _hex_id(0, 0)
	var selected := _hex_id(1, 0)
	var pending := _hex_id(0, 1)
	var unknown := _hex_id(1, -1)
	for hide_neighbor: bool in [false, true]:
		var input := _hex_input()
		if hide_neighbor:
			for row: Dictionary in input["tiles"]:
				if row["tile_id"] == unknown:
					row["visibility"] = "unknown"
		var input_before := input.duplicate(true)
		var panel := _mount(input)
		var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
		var terrain_before: Dictionary = (panel.get("_organic_scene") as Dictionary).duplicate(true)
		assert_eq(model_before["edges"].size(), 42, "suppressing the road web cannot remove source contacts")
		if not hide_neighbor:
			assert_eq(terrain_before["routes"].size(), 42)
		watch_signals(panel)
		assert_true(bool(panel.call("focus_current_hex")))
		assert_eq(panel.call("organic_route_presentation"), [], "current entry is not a travel hint")
		assert_true(bool(panel.call("focus_tile", selected)))
		var hints: Array = panel.call("organic_route_presentation")
		assert_eq(hints.size(), 1, "one focused offer cannot paint the whole contact graph")
		var selected_edge := [current, selected]
		selected_edge.sort()
		assert_eq(hints[0]["source_edge"], selected_edge)
		assert_true((terrain_before["routes"] as Array).has(hints[0]),
			"the hint must be an existing composed source edge, including its actual geometry")
		var original_hint: Dictionary = (hints[0] as Dictionary).duplicate(true)
		hints[0]["source_edge"][0] = "tile.secret.forged"
		var points: PackedVector2Array = hints[0]["points"]
		points[0] += Vector2(999, 999)
		hints[0]["points"] = points
		hints.append({"source_edge": [current, "tile.secret.forged"]})
		assert_eq(panel.call("organic_route_presentation"), [original_hint],
			"returned hint arrays, nested edges and packed points are defensive copies")
		assert_true(bool(panel.call("set_pending_route", pending)))
		assert_true(bool(panel.call("focus_current_hex")))
		var pending_hints: Array = panel.call("organic_route_presentation")
		var pending_edge := [current, pending]
		pending_edge.sort()
		assert_eq(pending_hints.size(), 1)
		assert_eq(pending_hints[0]["source_edge"], pending_edge,
			"an armed permitted route takes precedence over a different local focus")
		assert_true((terrain_before["routes"] as Array).has(pending_hints[0]))
		panel.call("clear_pending_route")
		assert_eq(panel.call("organic_route_presentation"), [])
		for invalid: String in [_hex_id(2, 0), "tile.secret.forged"]:
			assert_false(bool(panel.call("focus_tile", invalid)))
			assert_false(bool(panel.call("set_pending_route", invalid)))
			assert_push_error("pending route must be a reachable tile")
			assert_eq(panel.call("organic_route_presentation"), [],
				"neither a known nonneighbor nor a forged identity can create a road hint")
		if hide_neighbor:
			assert_true(bool(panel.call("focus_tile", unknown)))
			assert_eq(panel.call("organic_route_presentation"), [],
				"safe unknown focus preserves its marker without revealing a road")
			assert_true(bool(panel.call("set_pending_route", unknown)))
			assert_true(bool(panel.call("focus_tile", selected)))
			assert_eq(panel.call("organic_route_presentation"), [],
				"a pending unknown route cannot fall back to a different known road")
			panel.call("clear_pending_route")
			assert_eq(panel.call("organic_route_presentation"), [original_hint])
		assert_signal_not_emitted(panel, "move_requested")
		assert_signal_not_emitted(panel, "current_hex_enter_requested")
		assert_signal_not_emitted(panel, "submap_entered")
		assert_eq(panel.get("_model"), model_before)
		assert_eq(panel.get("_organic_scene"), terrain_before)
		assert_eq(input, input_before)
	var blocked_input := _hex_input()
	blocked_input["movement_enabled"] = false
	var blocked_before := blocked_input.duplicate(true)
	var blocked := _mount(blocked_input)
	var blocked_model: Dictionary = (blocked.get("_model") as Dictionary).duplicate(true)
	var blocked_terrain: Dictionary = (blocked.get("_organic_scene") as Dictionary).duplicate(true)
	watch_signals(blocked)
	assert_true(bool(blocked.call("focus_current_hex")))
	assert_false(bool(blocked.call("focus_tile", selected)))
	assert_false(bool(blocked.call("set_pending_route", selected)))
	assert_push_error("pending route must be a reachable tile")
	assert_eq(blocked.call("organic_route_presentation"), [], "a source contact does not override movement permission")
	assert_signal_not_emitted(blocked, "move_requested")
	assert_signal_not_emitted(blocked, "current_hex_enter_requested")
	assert_eq(blocked.get("_model"), blocked_model)
	assert_eq(blocked.get("_organic_scene"), blocked_terrain)
	assert_eq(blocked_input, blocked_before)


func test_organic_landmark_glyphs_stay_in_known_source_hexes_through_camera_changes() -> void:
	var expected: Dictionary = {TOWN: ["town", 0], TEMPLE: ["courtyard", 1], ESCORT: ["courtyard", 1],
		STONE: ["cliff", 2], BLACKWIND: ["cliff", 2], BAMBOO: ["bamboo", 3], MASS_GRAVE: ["grave", 4]}
	var state := SkeletonGameState.new_hex_game(1)
	var grid := SkeletonGameState.assemble_world_grid(state) as WorldGrid
	var rows: Array = []
	var edges: Array = []
	var diagnostic_current: WorldTileState = null
	for tile_v: Variant in grid.all_tiles():
		var tile := tile_v as WorldTileState
		rows.append({"tile_id": tile.id, "display_name": tile.display_name,
			"coords": [int(tile.coords[0]), int(tile.coords[1])], "visibility": "known"})
		if diagnostic_current == null and not expected.has(tile.id):
			diagnostic_current = tile
		for neighbor_v: Variant in grid.neighbors(tile.coords[0], tile.coords[1]):
			var neighbor := neighbor_v as WorldTileState
			if tile.id < neighbor.id:
				edges.append([tile.id, neighbor.id])
	assert_not_null(diagnostic_current)
	var neighbors: Array = []
	for neighbor_v: Variant in grid.neighbors(diagnostic_current.coords[0], diagnostic_current.coords[1]):
		neighbors.append((neighbor_v as WorldTileState).id)
	# A diagnostic Panel DTO uses real source coordinates/contacts and a generic
	# current cell. It changes no canonical player location or discovery, and lets
	# all seven semantic landmarks be unknown without hiding the current cell.
	var input := {"tiles": rows, "current_tile_id": diagnostic_current.id,
		"current_entry_enabled": true, "movement_enabled": true, "neighbor_ids": neighbors,
		"topology_id": "hex_axial_6_v1", "region_id": "region.qinghe.hex19_v1", "source_edges": edges}
	var input_before := input.duplicate(true)
	var state_before := state.duplicate(true)
	var panel := _mount(input)
	var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	var terrain_before: Dictionary = (panel.get("_organic_scene") as Dictionary).duplicate(true)
	var cells: Dictionary = {}
	for cell: Dictionary in terrain_before["cells"]:
		cells[cell["tile_id"]] = cell
	var glyph_texture: Texture2D = PANEL_SCRIPT.ORGANIC_LANDMARK_GLYPHS
	var terrain_texture: Texture2D = PANEL_SCRIPT.ORGANIC_TERRAIN_SURFACE
	assert_not_null(glyph_texture)
	assert_not_null(terrain_texture)
	assert_eq(glyph_texture.get_size(), Vector2(240, 48))
	assert_eq(terrain_texture.get_size(), Vector2(1288, 752))
	assert_eq(glyph_texture.resource_path, "res://labs/skeleton_lab/assets/organic_atlas_v1/landmark_glyphs48.png")
	assert_eq(terrain_texture.resource_path, "res://labs/skeleton_lab/assets/organic_atlas_v1/terrain_surface.png")
	watch_signals(panel)
	for viewport: Vector2 in [Vector2(628, 262), Vector2(628, 228), Vector2(1256, 524)]:
		panel.size = viewport
		panel.call("_on_view_resized")
		for zoom: float in [1.0, 2.2, 3.0]:
			panel.call("_begin_camera_transition", zoom, terrain_before["origin"])
			panel.call("_advance_camera_transition", 1.0)
			var glyphs: Array = panel.call("organic_landmark_presentation")
			assert_eq(glyphs.size(), expected.size(), "all seven known source landmarks receive their original semantic glyph")
			var seen: Dictionary = {}
			for glyph: Dictionary in glyphs:
				var id := String(glyph["tile_id"])
				assert_true(expected.has(id))
				assert_false(seen.has(id))
				seen[id] = true
				assert_eq(glyph["kind"], expected[id][0])
				var source_rect: Rect2 = glyph["source_rect"]
				assert_eq(source_rect, Rect2(float(expected[id][1]) * 48.0, 0, 48, 48))
				assert_true(Rect2(Vector2.ZERO, glyph_texture.get_size()).encloses(source_rect))
				var world_rect: Rect2 = glyph["world_rect"]
				assert_eq(world_rect.size, Vector2(16, 16))
				assert_eq(world_rect.get_center(), (cells[id]["center"] as Vector2) + Vector2(0, 6))
				var screen_rect: Rect2 = glyph["screen_rect"]
				var world_corners := PackedVector2Array([world_rect.position,
					Vector2(world_rect.end.x, world_rect.position.y), world_rect.end,
					Vector2(world_rect.position.x, world_rect.end.y)])
				var screen_corners := PackedVector2Array([screen_rect.position,
					Vector2(screen_rect.end.x, screen_rect.position.y), screen_rect.end,
					Vector2(screen_rect.position.x, screen_rect.end.y)])
				var hex: PackedVector2Array = panel.call("playable_hex_screen_points", id)
				for index in 4:
					assert_true(Geometry2D.is_point_in_polygon(world_corners[index], cells[id]["polygon"]))
					assert_true(Geometry2D.is_point_in_polygon(screen_corners[index], hex),
						"the complete rectangle, not only its center or visible ink, stays in its own known hex")
					var projected: Vector2 = panel.call("_map_position_to_screen", world_corners[index])
					assert_lt(projected.distance_to(screen_corners[index]), 0.001)
	var original: Array = panel.call("organic_landmark_presentation")
	var changed: Array = panel.call("organic_landmark_presentation")
	changed[0]["tile_id"] = "tile.secret.forged"
	changed[0]["kind"] = "secret"
	changed[0]["source_rect"] = Rect2(999, 999, 999, 999)
	changed[0]["world_rect"] = Rect2(999, 999, 999, 999)
	changed[0]["screen_rect"] = Rect2(999, 999, 999, 999)
	changed.append({"tile_id": "tile.secret.forged"})
	assert_eq(panel.call("organic_landmark_presentation"), original, "callers cannot mutate glyph draw metadata")
	assert_eq(panel.get("_model"), model_before)
	assert_eq(panel.get("_organic_scene"), terrain_before)
	assert_eq(input, input_before)
	panel.call("clear")
	assert_eq(panel.call("organic_landmark_presentation"), [])
	assert_true(is_instance_valid(glyph_texture) and is_instance_valid(terrain_texture),
		"the class preloads outlive a cleared projection; native deferred-draw proof remains a separate capture")
	var hidden := input.duplicate(true)
	for row: Dictionary in hidden["tiles"]:
		row["visibility"] = "unknown"
		row["display_name"] = "SECRET " + String(row["tile_id"])
	var hidden_before := hidden.duplicate(true)
	assert_true(bool(panel.call("enter", hidden)))
	var hidden_model: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	var hidden_terrain: Dictionary = (panel.get("_organic_scene") as Dictionary).duplicate(true)
	assert_eq(panel.call("organic_landmark_presentation"), [], "unknown semantic IDs, names and atlas art never become glyphs")
	assert_eq(panel.get("_model"), hidden_model)
	assert_eq(panel.get("_organic_scene"), hidden_terrain)
	assert_eq(hidden, hidden_before)
	assert_eq(state, state_before, "diagnostic display contexts never move or reveal the initialized canonical world")
	assert_signal_not_emitted(panel, "move_requested")
	assert_signal_not_emitted(panel, "current_hex_enter_requested")
	assert_signal_not_emitted(panel, "submap_entered")


func test_organic_labels_override_hostile_inherited_focus_and_hover_pressed_theme_states() -> void:
	var hostile := Theme.new()
	var opaque_ink := Color(1.0, 0.0, 0.2, 1.0)
	var font_states: Array[String] = ["font_color", "font_hover_color", "font_hover_pressed_color",
		"font_focus_color", "font_pressed_color", "font_disabled_color"]
	var box_states: Array[String] = ["normal", "hover", "hover_pressed", "pressed", "disabled", "focus"]
	var opaque_box := StyleBoxFlat.new()
	opaque_box.bg_color = Color(0.8, 0.0, 0.4, 1.0)
	for type: String in ["Button", "MapNodeButton"]:
		for state: String in font_states:
			hostile.set_color(state, type, opaque_ink)
		for state: String in box_states:
			hostile.set_stylebox(state, type, opaque_box)
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var host := Control.new()
	host.theme = hostile
	viewport.add_child(host)
	host.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var probe := Button.new()
	probe.theme_type_variation = &"MapNodeButton"
	probe.focus_mode = Control.FOCUS_NONE
	probe.visible = false
	host.add_child(probe)
	assert_eq(probe.get_theme_color("font_focus_color"), opaque_ink,
		"the diagnostic host must actually supply inherited hostile focus ink")
	assert_eq(probe.get_theme_color("font_hover_pressed_color"), opaque_ink)
	assert_eq(probe.get_theme_stylebox("hover_pressed"), opaque_box)
	var input := _hex_input()
	var unknown := _hex_id(0, 1)
	for row: Dictionary in input["tiles"]:
		if row["tile_id"] == unknown:
			row["visibility"] = "unknown"
	var input_before := input.duplicate(true)
	var panel := PANEL_SCENE.instantiate() as Control
	assert_true(bool(panel.call("enter", input)))
	host.add_child(panel)
	panel.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	var terrain_before: Dictionary = (panel.get("_organic_scene") as Dictionary).duplicate(true)
	var descriptions: Dictionary = {}
	for id in input["neighbor_ids"]:
		descriptions[id] = _button(panel, String(id)).text
	assert_true(bool(panel.call("set_action_descriptions", descriptions)))
	watch_signals(panel)
	for zoom: float in [1.0, 2.2]:
		panel.call("_begin_camera_transition", zoom, terrain_before["origin"])
		panel.call("_advance_camera_transition", 1.0)
		for node: Dictionary in model_before["nodes"]:
			var button := _button(panel, String(node["tile_id"]))
			assert_eq(button.theme_type_variation, &"MapNodeButton")
			for state: String in font_states:
				assert_eq(button.get_theme_color(state).a, 0.0,
					"every resolved font state must remain transparent despite inherited opaque theme colors")
			for state: String in box_states:
				assert_true(button.get_theme_stylebox(state) is StyleBoxEmpty,
					"no hover-pressed or focus fallback may cover the terrain with a themed rectangle")
			assert_eq(button.get_theme_constant("outline_size"), 0)
		for id: String in [_hex_id(1, 0), unknown]:
			assert_true(bool(panel.call("focus_tile", id)))
			var button := _button(panel, id)
			assert_true(button.has_focus())
			assert_eq(button.text, _node(model_before, id)["title_text"])
			assert_eq(button.accessibility_name, button.text,
				"hiding painted labels must preserve the same safe name for accessibility")
			assert_string_contains((panel.get_node("MacroLocation") as Label).text, button.text)
			if id == unknown:
				assert_eq(button.text, "?")
				assert_eq(button.tooltip_text, "")
				assert_false((panel.get_node("MacroLocation") as Label).text.contains("郊野89"))
	assert_eq(panel.get("_model"), model_before)
	assert_eq(panel.get("_organic_scene"), terrain_before)
	assert_eq(input, input_before)
	assert_signal_not_emitted(panel, "move_requested")
	assert_signal_not_emitted(panel, "current_hex_enter_requested")
	assert_signal_not_emitted(panel, "submap_entered")
	assert_eq(hostile.get_color("font_focus_color", "MapNodeButton"), opaque_ink,
		"the organic override must not mutate the shared Theme resource")
	assert_true(bool(panel.call("enter", _map_input(TOWN, [BAMBOO]))))
	panel.call("focus_qinghe_region")
	panel.call("_advance_camera_transition", 1.0)
	assert_eq(_button(panel, BAMBOO).get_theme_color("font_focus_color"), opaque_ink,
		"the historical seven-cell consumer retains its own inherited label behavior")


func test_organic_unknown_focus_has_a_safe_visible_offer_without_disclosing_or_travelling() -> void:
	var input := _hex_input("unknown")
	var known_remote := _hex_id(2, 0)
	for row: Dictionary in input["tiles"]:
		if row["tile_id"] == known_remote:
			row["visibility"] = "known"
	var input_before := input.duplicate(true)
	var panel := _mount(input)
	var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	var terrain_before: Dictionary = (panel.get("_organic_scene") as Dictionary).duplicate(true)
	var descriptions: Dictionary = {}
	for id in input["neighbor_ids"]:
		descriptions[id] = "?"
	assert_true(bool(panel.call("set_action_descriptions", descriptions)),
		"the host can expose only the same safe unknown title to accessibility")
	watch_signals(panel)
	assert_true(bool(panel.call("focus_current_hex")))
	var target := _hex_id(1, 0)
	var initial: Dictionary = panel.call("organic_cell_presentation", target)
	assert_true(bool(initial["redacted"]))
	assert_false(bool(initial["grid_visible"]))
	assert_false(bool(initial["outline_visible"]))
	assert_true(bool(initial["marker_visible"]), "a legal unknown offer remains visible before it is focused")
	assert_false(bool(initial["marker_highlighted"]))
	assert_true(bool(panel.call("focus_tile", target)))
	assert_signal_emitted_with_parameters(panel, "action_highlighted", [target])
	var button := _button(panel, target)
	assert_eq(button.text, "?")
	assert_eq(button.accessibility_name, "?")
	assert_eq(button.tooltip_text, "")
	var plaque := panel.get_node("MacroLocation") as Label
	assert_string_contains(plaque.text, "?")
	assert_false(plaque.text.contains("郊野98"))
	var expected_keys: Array = ["points", "center", "grid_visible", "outline_visible",
		"marker_visible", "marker_highlighted", "redacted", "current"]
	expected_keys.sort()
	for zoom: float in [1.0, 1.55, 2.2, 3.0]:
		panel.call("_begin_camera_transition", zoom, terrain_before["origin"])
		panel.call("_advance_camera_transition", 1.0)
		var presentation: Dictionary = panel.call("organic_cell_presentation", target)
		var keys: Array = presentation.keys()
		keys.sort()
		assert_eq(keys, expected_keys, "the public draw policy carries no hidden source fields")
		assert_eq(presentation["points"], panel.call("playable_hex_screen_points", target),
			"focus outline uses the same actual terrain transform at macro, transition and detail scales")
		assert_true(bool(presentation["outline_visible"]))
		assert_true(bool(presentation["marker_visible"]))
		assert_true(bool(presentation["marker_highlighted"]))
		assert_false(bool(presentation["grid_visible"]))
		assert_false(bool(presentation["current"]))
		for state: String in ["font_color", "font_hover_color", "font_pressed_color", "font_disabled_color"]:
			assert_eq(button.get_theme_color(state).a, 0.0,
				"unknown titles stay in the plaque and accessibility rather than floating over fog")
		var remote: Dictionary = panel.call("organic_cell_presentation", _hex_id(-2, 0))
		assert_false(bool(remote["grid_visible"]))
		assert_false(bool(remote["outline_visible"]))
		assert_false(bool(remote["marker_visible"]))
		var known: Dictionary = panel.call("organic_cell_presentation", known_remote)
		assert_true(bool(known["grid_visible"]))
		assert_false(bool(known["marker_visible"]), "revealed but unreachable terrain gains no travel marker")
	assert_eq(panel.call("organic_cell_presentation", "tile.secret.absent"), {})
	assert_signal_not_emitted(panel, "move_requested")
	assert_signal_not_emitted(panel, "current_hex_enter_requested")
	assert_signal_not_emitted(panel, "submap_entered")
	assert_eq(panel.get("_model"), model_before)
	assert_eq(panel.get("_organic_scene"), terrain_before)
	assert_eq(input, input_before, "focus and camera remain local rather than revealing a world fact")


func test_expanded_hex_fog_entry_and_route_intents_do_not_reveal_or_invent_actions() -> void:
	var input := _hex_input("unknown")
	var panel := _mount(input)
	watch_signals(panel)
	var model := panel.get("_model") as Dictionary
	assert_eq((model["edges"] as Array).size(), 12,
		"only current and the six offered neighbors reveal their mutual source edges")
	var remote := _button(panel, _hex_id(2, 0))
	assert_eq(remote.text, "?")
	assert_eq(remote.tooltip_text, "")
	assert_eq(remote.accessibility_name, "")
	assert_true(remote.disabled)
	panel.call("_on_node_pressed", _hex_id(2, 0))
	assert_push_error("rejected press for disabled")
	assert_signal_not_emitted(panel, "move_requested")
	_button(panel, _hex_id(0, 0)).pressed.emit()
	assert_signal_emitted_with_parameters(panel, "current_hex_enter_requested", [_hex_id(0, 0)])
	assert_signal_not_emitted(panel, "move_requested")
	_button(panel, _hex_id(1, 0)).pressed.emit()
	assert_signal_emitted_with_parameters(panel, "move_requested", [_hex_id(1, 0)])
	var blocked := _hex_input()
	blocked["current_entry_enabled"] = false
	assert_true(bool(panel.call("enter", blocked)))
	assert_true(_button(panel, _hex_id(0, 0)).disabled)
	assert_false(bool(panel.call("focus_current_hex")))


func _fresh_input() -> Dictionary:
	var input := _map_input(TOWN, [BAMBOO], true, "unknown")
	for row_v in input["tiles"]:
		var row := row_v as Dictionary
		if String(row["tile_id"]) == TOWN:
			row["visibility"] = "known"
		elif String(row["tile_id"]) == BAMBOO:
			row["visibility"] = "rough"
	return input


func _node(model: Dictionary, tile_id: String) -> Dictionary:
	for node_v in model.get("nodes", []):
		var node := node_v as Dictionary
		if String(node["tile_id"]) == tile_id:
			return node
	return {}


func _edge_keys(model: Dictionary) -> Array:
	var out: Array = []
	for edge_v in model.get("edges", []):
		var edge := edge_v as Array
		out.append("%s|%s" % [edge[0], edge[1]])
	out.sort()
	return out


func _mount(input: Dictionary) -> Control:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var panel := PANEL_SCENE.instantiate() as Control
	assert_true(panel.call("enter", input), "valid safe rows must enter")
	viewport.add_child(panel)
	return panel


func _button(panel: Control, tile_id: String) -> Button:
	var canvas := panel.get_node("%Canvas") as Control
	for child in canvas.get_children():
		if child is Button and String(child.get_meta("tile_id", "")) == tile_id:
			return child as Button
	return null


func _focusable_child_ids(panel: Control) -> Array:
	var out: Array = []
	for child in panel.get_node("%Canvas").get_children():
		if child is Button and (child as Button).focus_mode == Control.FOCUS_ALL:
			out.append(String(child.get_meta("tile_id")))
	return out


func test_projection_matches_authored_coords_and_six_edges() -> void:
	var model: Dictionary = PANEL_SCRIPT.project(
		_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	assert_eq(model["bounds"], [5, 4, 8, 7])
	assert_eq((model["nodes"] as Array).size(), 7)
	assert_eq(_node(model, STONE)["slot"], [2, 0])
	assert_eq(_node(model, TOWN)["slot"], [0, 1])
	assert_eq(_node(model, BAMBOO)["slot"], [1, 1])
	assert_eq(_node(model, TEMPLE)["slot"], [2, 1])
	assert_eq(_node(model, BLACKWIND)["slot"], [3, 1])
	assert_eq(_node(model, ESCORT)["slot"], [1, 2])
	assert_eq(_node(model, MASS_GRAVE)["slot"], [1, 3])
	assert_eq(_edge_keys(model), [
		ESCORT + "|" + BAMBOO,
		ESCORT + "|" + MASS_GRAVE,
		BAMBOO + "|" + TEMPLE,
		BAMBOO + "|" + TOWN,
		BLACKWIND + "|" + TEMPLE,
		TEMPLE + "|" + STONE,
	])


func test_seven_playable_hexes_share_exactly_the_source_route_edges() -> void:
	var model: Dictionary = PANEL_SCRIPT.project(
		_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var hex_edges: Array = []
	var nodes := model["nodes"] as Array
	for first_index in nodes.size():
		var first := nodes[first_index] as Dictionary
		assert_true(bool(first["playable_hex"]))
		assert_eq((first["hex_cell"] as Array).size(), 2)
		var a := Vector2i(int(first["hex_cell"][0]), int(first["hex_cell"][1]))
		for second_index in range(first_index + 1, nodes.size()):
			var second := nodes[second_index] as Dictionary
			var b := Vector2i(int(second["hex_cell"][0]), int(second["hex_cell"][1]))
			if not PANEL_SCRIPT.PLAYABLE_HEX_NEIGHBORS.has(b - a):
				continue
			var ids := [String(first["tile_id"]), String(second["tile_id"])]
			ids.sort()
			hex_edges.append("%s|%s" % [ids[0], ids[1]])
	hex_edges.sort()
	assert_eq(hex_edges, _edge_keys(model),
		"hex contact must neither invent nor hide a canonical route")
	assert_eq(hex_edges.size(), 6)


func test_qinghe_landmarks_are_embedded_in_the_eastern_river_corridor() -> void:
	var model: Dictionary = PANEL_SCRIPT.project(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var metro: Vector2i = PANEL_SCRIPT.QINGHE_ATOMIC_CELLS[TOWN]
	assert_eq(metro, PANEL_SCRIPT.QINGHE_REGION_CENTER)
	for tile_id_v in PANEL_SCRIPT.QINGHE_ATOMIC_CELLS:
		var tile_id := String(tile_id_v)
		var expected: Vector2i = PANEL_SCRIPT.QINGHE_ATOMIC_CELLS[tile_id]
		assert_eq(_node(model, tile_id)["atomic_cell"], [expected.x, expected.y])
		assert_gte(expected.x, 39, "Qinghe belongs in the lower Yellow River/eastern corridor")
		assert_lte(expected.distance_to(metro), 16.0,
			"every Qinghe satellite must read as part of the metropolitan cluster")
	assert_lt(PANEL_SCRIPT.QINGHE_ATOMIC_CELLS[TOWN].x,
		PANEL_SCRIPT.QINGHE_ATOMIC_CELLS[BLACKWIND].x)


func test_atomic_cell_can_open_and_close_its_generated_submap_without_moving() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	watch_signals(panel)
	var before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	var cell := Vector2i(41, 17)
	assert_true(bool(panel.call("enter_atomic_tile", cell)))
	assert_signal_emitted_with_parameters(panel, "submap_entered", [cell])
	var dive := panel.get_node("%TileDive") as Control
	assert_true(dive.visible)
	dive.call("close")
	assert_false(dive.visible)
	assert_eq(panel.get("_model"), before)


func test_product_double_click_does_not_enter_an_unauthored_atlas_cell() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	watch_signals(panel)
	var mouse := InputEventMouseButton.new()
	mouse.button_index = MOUSE_BUTTON_LEFT
	mouse.pressed = true
	mouse.double_click = true
	mouse.position = panel.call("_world_to_screen",
		PANEL_SCRIPT.presentation_cell_world_center(41, 17))
	panel.call("_gui_input", mouse)
	assert_signal_not_emitted(panel, "submap_entered")
	assert_false((panel.get_node("%TileDive") as Control).visible)


func test_projection_is_stable_under_input_row_shuffle() -> void:
	var input := _map_input(BAMBOO, [TEMPLE, ESCORT, TOWN])
	var expected: Dictionary = PANEL_SCRIPT.project(input)
	(input["tiles"] as Array).reverse()
	assert_eq(PANEL_SCRIPT.project(input), expected)


func test_projection_does_not_mutate_safe_rows() -> void:
	var input := _fresh_input()
	var before := JSON.stringify(input)
	PANEL_SCRIPT.project(input)
	assert_eq(JSON.stringify(input), before)


func test_vignette_binds_only_current_tile_art_and_never_changes_on_highlight() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var state := SkeletonGameState.new_game()
	state["player_tile"] = BAMBOO
	var grid := SkeletonGameState.assemble_world_grid(state) as WorldGrid
	var facts := WorldTileDisplayFacts.project(SkeletonGameState.find_tile(grid, BAMBOO)) as Dictionary
	var context := SkeletonTileVignetteContext.compose(state, facts, [{
		"kind": "travel", "target_id": TEMPLE, "enabled": true,
		"reason": "", "offer": {},
	}]) as Dictionary
	assert_true(bool(panel.call("set_vignette", context)))
	var backdrop := panel.get_node("%Backdrop") as TextureRect
	assert_true(backdrop.visible)
	assert_true(backdrop.texture.resource_path.ends_with("bamboo_path.png"))
	panel.call("_on_node_highlighted", TEMPLE)
	assert_true(backdrop.texture.resource_path.ends_with("bamboo_path.png"),
		"destination hover must not replace the current-scene backdrop")
	assert_eq(String((panel.get_node("%YouAreHere") as Label).text), "你在此")
	var avatar := panel.get_node("%Avatar") as Control
	var before := avatar.position
	assert_lt(absf((avatar.position.x + avatar.size.x * avatar.scale.x / 2.0) -
		(_button(panel, BAMBOO).position.x + _button(panel, BAMBOO).size.x / 2.0)), 0.5)
	panel.call("_on_node_highlighted", TEMPLE)
	assert_eq(avatar.position, before, "destination focus must never move the player marker")


func test_avatar_moves_with_current_projected_node_without_creating_a_local_coordinate() -> void:
	var bamboo := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var bamboo_x := (bamboo.get_node("%Avatar") as Control).position.x
	var temple := _mount(_map_input(TEMPLE, [BAMBOO, BLACKWIND, STONE]))
	var temple_avatar := temple.get_node("%Avatar") as Control
	assert_ne(temple_avatar.position.x, bamboo_x)
	assert_lt(absf((temple_avatar.position.x + temple_avatar.size.x * temple_avatar.scale.x / 2.0) -
		(_button(temple, TEMPLE).position.x + _button(temple, TEMPLE).size.x / 2.0)), 0.5)


func test_only_caller_supplied_neighbors_are_actionable() -> void:
	var model: Dictionary = PANEL_SCRIPT.project(_map_input(BAMBOO, [TEMPLE]))
	assert_true(bool(_node(model, TEMPLE)["reachable"]))
	assert_true(bool(_node(model, TEMPLE)["enabled"]))
	assert_false(bool(_node(model, TOWN)["reachable"]), "coordinate adjacency grants no action")
	assert_false(bool(_node(model, ESCORT)["reachable"]), "coordinate adjacency grants no action")
	assert_eq(model["focus_order"], [TEMPLE])


func test_fresh_unknown_tiles_redact_names_and_unrevealed_edges() -> void:
	var input := _fresh_input()
	var names_by_id: Dictionary = {}
	for row_v in input["tiles"]:
		var row := row_v as Dictionary
		names_by_id[String(row["tile_id"])] = String(row["display_name"])
	var model: Dictionary = PANEL_SCRIPT.project(input)
	assert_eq((model["nodes"] as Array).size(), 7)
	assert_false(bool(_node(model, TOWN)["redacted"]))
	assert_false(bool(_node(model, BAMBOO)["redacted"]))
	for id_v in [BLACKWIND, ESCORT, MASS_GRAVE, STONE, TEMPLE]:
		var id := String(id_v)
		var node := _node(model, id)
		assert_true(bool(node["redacted"]), "%s must remain redacted" % [id])
		assert_eq(node["title_text"], "?")
		assert_ne(node["title_text"], names_by_id[id])
	assert_eq(_edge_keys(model), [BAMBOO + "|" + TOWN])


func test_unknown_reachable_node_emits_internal_id_without_visible_name() -> void:
	var input := _map_input(TOWN, [BAMBOO], true, "unknown")
	var bamboo_name := String(_node(PANEL_SCRIPT.project(
		_map_input(TOWN, [BAMBOO], true, "known")), BAMBOO)["title_text"])
	var panel := _mount(input)
	var button := _button(panel, BAMBOO)
	assert_not_null(button)
	assert_false(button.text.contains(bamboo_name))
	assert_eq(button.tooltip_text, "")
	assert_false(button.disabled)
	var received: Array = []
	panel.connect("move_requested", func(tile_id: String) -> void: received.append(tile_id))
	button.pressed.emit()
	assert_eq(received, [BAMBOO])


func test_raw_tile_fields_are_rejected_instead_of_leaking() -> void:
	var input := _fresh_input()
	(input["tiles"][0] as Dictionary)["hidden_pois"] = ["poi.secret"]
	assert_eq(PANEL_SCRIPT.project(input), {})
	assert_push_error("tile row has unexpected keys")


func test_bad_input_shapes_fail_loud_and_return_empty() -> void:
	var short := _fresh_input()
	(short["tiles"] as Array).pop_back()
	assert_eq(PANEL_SCRIPT.project(short), {})
	assert_push_error("exactly 7 rows")
	var duplicate := _fresh_input()
	(duplicate["tiles"][1] as Dictionary)["coords"] = \
		(duplicate["tiles"][0] as Dictionary)["coords"].duplicate()
	assert_eq(PANEL_SCRIPT.project(duplicate), {})
	assert_push_error("duplicate coords")
	var non_neighbor := _fresh_input()
	non_neighbor["neighbor_ids"] = ["tile.qinghe.not_authored"]
	assert_eq(PANEL_SCRIPT.project(non_neighbor), {})
	assert_push_error("is not present in tiles")
	var bad_visibility := _fresh_input()
	(bad_visibility["tiles"][0] as Dictionary)["visibility"] = "omniscient"
	assert_eq(PANEL_SCRIPT.project(bad_visibility), {})
	assert_push_error("invalid visibility")
	var missing_current := _fresh_input()
	missing_current.erase("current_tile_id")
	assert_eq(PANEL_SCRIPT.project(missing_current), {})
	assert_push_error("map input has unexpected keys")


func test_wide_global_coordinate_line_is_kept_as_camera_space() -> void:
	var rows: Array = []
	for index in 7:
		rows.append({
			"tile_id": "tile.test.%d" % [index],
			"display_name": "Node %d" % [index],
			"coords": [index, 0],
			"visibility": "known",
		})
	var input := {
		"current_tile_id": "tile.test.0",
		"current_entry_enabled": true,
		"movement_enabled": true,
		"neighbor_ids": ["tile.test.1"],
		"tiles": rows,
	}
	var model: Dictionary = PANEL_SCRIPT.project(input)
	assert_eq((model["nodes"] as Array).size(), 7)
	assert_eq(_node(model, "tile.test.6")["slot"], [6, 0])


func test_tall_global_coordinate_line_is_kept_as_camera_space() -> void:
	var rows: Array = []
	for index in 7:
		rows.append({
			"tile_id": "tile.test.%d" % [index],
			"display_name": "Node %d" % [index],
			"coords": [0, index],
			"visibility": "known",
		})
	var input := {
		"current_tile_id": "tile.test.0",
		"current_entry_enabled": true,
		"movement_enabled": true,
		"neighbor_ids": ["tile.test.1"],
		"tiles": rows,
	}
	var model: Dictionary = PANEL_SCRIPT.project(input)
	assert_eq((model["nodes"] as Array).size(), 7)
	assert_eq(_node(model, "tile.test.6")["slot"], [0, 6])


func test_coordinate_swap_mutation_moves_nodes_and_recomputes_edges() -> void:
	var input := _map_input(BAMBOO, [TEMPLE, ESCORT, TOWN])
	var original: Dictionary = PANEL_SCRIPT.project(input)
	var temple_coords: Array
	var escort_coords: Array
	for row_v in input["tiles"]:
		var row := row_v as Dictionary
		if String(row["tile_id"]) == TEMPLE:
			temple_coords = (row["coords"] as Array).duplicate()
		elif String(row["tile_id"]) == ESCORT:
			escort_coords = (row["coords"] as Array).duplicate()
	for row_v in input["tiles"]:
		var row := row_v as Dictionary
		if String(row["tile_id"]) == TEMPLE:
			row["coords"] = escort_coords
		elif String(row["tile_id"]) == ESCORT:
			row["coords"] = temple_coords
	var model: Dictionary = PANEL_SCRIPT.project(input)
	assert_eq(_node(model, TEMPLE)["slot"], [1, 2])
	assert_eq(_node(model, ESCORT)["slot"], [2, 1])
	assert_eq(_node(model, TEMPLE)["hex_cell"], _node(original, ESCORT)["hex_cell"])
	assert_eq(_node(model, ESCORT)["hex_cell"], _node(original, TEMPLE)["hex_cell"])
	assert_eq(_node(model, TEMPLE)["rect"], _node(original, ESCORT)["rect"],
		"a source coordinate change must move the visible canonical hex")
	assert_eq(_node(model, ESCORT)["rect"], _node(original, TEMPLE)["rect"])
	assert_eq(_edge_keys(model), [
		ESCORT + "|" + BAMBOO,
		ESCORT + "|" + BLACKWIND,
		ESCORT + "|" + STONE,
		BAMBOO + "|" + TEMPLE,
		BAMBOO + "|" + TOWN,
		MASS_GRAVE + "|" + TEMPLE,
	])


func test_enter_does_not_steal_focus_from_an_external_control() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var external := Button.new()
	external.text = "External"
	viewport.add_child(external)
	var panel := PANEL_SCENE.instantiate() as Control
	viewport.add_child(panel)
	external.grab_focus()
	assert_true(external.has_focus(), "focus precondition")
	assert_true(panel.call("enter", _map_input(BAMBOO, [TEMPLE, ESCORT, TOWN])))
	assert_true(external.has_focus(), "enter must not steal focus")
	assert_eq(String(panel.call("focused_tile_id")), "")


func test_tab_order_matches_authoritative_neighbor_order() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	assert_eq(_focusable_child_ids(panel), [TEMPLE, ESCORT, TOWN, BAMBOO])
	assert_eq(String(_button(panel, BAMBOO).get_meta("hex_role")), "current")
	for id_v in [TEMPLE, ESCORT, TOWN]:
		assert_eq(String(_button(panel, String(id_v)).get_meta("hex_role")), "route")
	for id_v in [STONE, BLACKWIND, MASS_GRAVE]:
		assert_eq(_button(panel, String(id_v)).focus_mode, Control.FOCUS_NONE)
		assert_eq(String(_button(panel, String(id_v)).get_meta("hex_role")), "site")


func test_arrow_focus_uses_map_geometry_between_reachable_nodes() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var temple := _button(panel, TEMPLE)
	var town := _button(panel, TOWN)
	assert_eq(String(temple.get_node(temple.focus_neighbor_bottom).get_meta("tile_id")), ESCORT,
		"the widened regional hexes should follow the nearest visible node below Temple")
	assert_eq(String(town.get_node(town.focus_neighbor_right).get_meta("tile_id")), BAMBOO)
	assert_true(bool(panel.call("focus_current_hex")))
	assert_eq(String(panel.call("focused_tile_id")), BAMBOO)


func test_rerender_preserves_internal_focus_or_falls_back_to_first_neighbor() -> void:
	var first := _map_input(BAMBOO, [TEMPLE, ESCORT, TOWN])
	var panel := _mount(first)
	assert_true(bool(panel.call("focus_tile", TEMPLE)))
	assert_eq(String(panel.call("focused_tile_id")), TEMPLE)
	assert_true(bool(panel.call("enter", first)))
	assert_eq(String(panel.call("focused_tile_id")), TEMPLE)
	var changed := _map_input(BAMBOO, [ESCORT, TOWN])
	assert_true(bool(panel.call("enter", changed)))
	assert_eq(String(panel.call("focused_tile_id")), ESCORT)


func test_press_emits_once_and_rejects_non_neighbor() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE]))
	var received: Array = []
	panel.connect("move_requested", func(tile_id: String) -> void: received.append(tile_id))
	_button(panel, TEMPLE).pressed.emit()
	assert_true(_button(panel, TEMPLE).has_focus(),
		"a mouse press must make the emitted route the keyboard intent too")
	assert_eq(received, [TEMPLE])
	var entered: Array = []
	panel.connect("current_hex_enter_requested",
		func(tile_id: String) -> void: entered.append(tile_id))
	_button(panel, BAMBOO).pressed.emit()
	assert_true(_button(panel, BAMBOO).has_focus())
	assert_eq(entered, [BAMBOO])
	assert_eq(received, [TEMPLE], "entering the current hex cannot request travel")
	panel.call("_on_node_pressed", TOWN)
	assert_push_error("rejected press")
	assert_eq(received, [TEMPLE])


func test_clear_pending_route_restores_every_authored_node_without_emitting() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var received: Array = []
	panel.connect("move_requested", func(tile_id: String) -> void: received.append(tile_id))
	var before := {
		TEMPLE: _button(panel, TEMPLE).text,
		ESCORT: _button(panel, ESCORT).text,
		TOWN: _button(panel, TOWN).text,
	}
	assert_true(bool(panel.call("set_pending_route", ESCORT)))
	assert_ne(_button(panel, ESCORT).text, before[ESCORT])
	panel.call("clear_pending_route")
	assert_eq(_button(panel, TEMPLE).text, before[TEMPLE])
	assert_eq(_button(panel, ESCORT).text, before[ESCORT])
	assert_eq(_button(panel, TOWN).text, before[TOWN])
	assert_eq(received, [], "clearing transient presentation state must never travel")


func test_pending_route_places_a_terrain_matched_midpoint_caravan_without_world_state() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	assert_true(bool(panel.call("set_pending_route", TEMPLE)))
	var preview: Dictionary = panel.get("_caravan_route") as Dictionary
	assert_eq(preview.keys().size(), 4)
	assert_eq(preview["tile_id"], TEMPLE)
	assert_eq(preview["source_tint"], PANEL_SCRIPT.terrain_tint(BAMBOO, false))
	assert_eq(preview["target_tint"], PANEL_SCRIPT.terrain_tint(TEMPLE, false))
	assert_eq(preview["anchor"], PANEL_SCRIPT.route_midpoint(PANEL_SCRIPT.route_points(
		panel.call("_screen_rect", _node(model_before, BAMBOO)["rect"]),
		panel.call("_screen_rect", _node(model_before, TEMPLE)["rect"]))),
		"waypoint follows the same local camera as its two projected route nodes")
	assert_true((panel.get_node("%CaravanPreview") as Control).visible)
	assert_eq(panel.get("_model"), model_before, "route art must not mutate the map projection")
	panel.call("clear_pending_route")
	assert_true((panel.get("_caravan_route") as Dictionary).is_empty())
	assert_false((panel.get_node("%CaravanPreview") as Control).visible)


func test_unknown_route_uses_fog_for_the_destination_half_of_the_waypoint() -> void:
	var panel := _mount(_map_input(TOWN, [BAMBOO], true, "unknown"))
	assert_true(bool(panel.call("set_pending_route", BAMBOO)))
	var preview: Dictionary = panel.get("_caravan_route") as Dictionary
	assert_eq(preview["source_tint"], PANEL_SCRIPT.terrain_tint(TOWN, false))
	assert_eq(preview["target_tint"], PANEL_SCRIPT.MAP_FOG_TINT)


func test_every_authored_projected_rect_fits_the_initial_globe_view() -> void:
	var model: Dictionary = PANEL_SCRIPT.project(
		_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	for node_v in model["nodes"]:
		var rect := (node_v as Dictionary)["rect"] as Array
		assert_gte(int(rect[0]), 0)
		assert_gte(int(rect[1]), 0)
		assert_lte(int(rect[0]) + int(rect[2]), PANEL_SCRIPT.PANEL_W)
		assert_lte(int(rect[1]) + int(rect[3]), PANEL_SCRIPT.PANEL_H)


func test_longest_authored_name_stays_inside_one_node_row() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var button := _button(panel, BLACKWIND)
	assert_not_null(button)
	assert_lte(button.get_combined_minimum_size().x, 112.0)
	assert_lte(button.get_combined_minimum_size().y, 58.0)
	assert_eq(button.autowrap_mode, TextServer.AUTOWRAP_OFF)


func test_movement_disabled_hides_travel_but_keeps_current_hex_enterable() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN], false))
	var received: Array = []
	var entered: Array = []
	panel.connect("move_requested", func(tile_id: String) -> void: received.append(tile_id))
	panel.connect("current_hex_enter_requested", func(tile_id: String) -> void: entered.append(tile_id))
	assert_eq(_focusable_child_ids(panel), [BAMBOO],
		"the current place remains enterable for local recovery")
	assert_false(bool(panel.call("focus_first_reachable")))
	assert_true(bool(panel.call("focus_current_hex")))
	for id_v in [TEMPLE, ESCORT, TOWN]:
		assert_true(_button(panel, String(id_v)).disabled)
	panel.call("_on_node_pressed", TEMPLE)
	assert_push_error("rejected press")
	assert_eq(received, [], "callback must recheck movement_enabled after a forged press")
	_button(panel, BAMBOO).pressed.emit()
	assert_eq(entered, [BAMBOO], "current entry stays available for caller-side eligibility checks")
	assert_eq(received, [])


func test_current_hex_entry_eligibility_is_independent_of_movement() -> void:
	var downed := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN], false, "known", false))
	var current := _button(downed, BAMBOO)
	var entered: Array[String] = []
	downed.connect("current_hex_enter_requested", func(tile_id: String) -> void: entered.append(tile_id))
	assert_false(bool(_node(downed.get("_model") as Dictionary, BAMBOO)["entry_enabled"]))
	assert_true(current.disabled, "an ineligible field cannot present an executable current hex")
	assert_eq(current.focus_mode, Control.FOCUS_NONE)
	assert_false(bool(downed.call("focus_current_hex")))
	assert_string_contains(current.tooltip_text, "当前无法进入",
		"the disabled current location must explain why its local entry is blocked")
	assert_string_contains(current.accessibility_name, "当前无法进入")
	current.pressed.emit()
	assert_eq(entered, [], "a forged disabled press cannot bypass the entry gate")
	var town := _mount(_map_input(TOWN, [BAMBOO], false, "known", true))
	assert_false(_button(town, TOWN).disabled,
		"Town can remain an eligible local recovery scene while journeys are disabled")
	assert_true(_button(town, BAMBOO).disabled)
	assert_true(bool(town.call("focus_current_hex")))


func test_current_entry_input_requires_an_explicit_boolean() -> void:
	var input := _map_input(BAMBOO, [TEMPLE])
	input.erase("current_entry_enabled")
	assert_eq(PANEL_SCRIPT.project(input), {})
	assert_push_error("unexpected keys")
	input["current_entry_enabled"] = 1
	assert_eq(PANEL_SCRIPT.project(input), {})
	assert_push_error("current_entry_enabled must be bool")


func test_invalid_reentry_clears_the_previous_render() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE]))
	assert_eq((panel.get_node("%Canvas") as Control).get_child_count(), 7)
	var invalid := _map_input(BAMBOO, [TEMPLE])
	(invalid["tiles"] as Array).pop_back()
	assert_false(bool(panel.call("enter", invalid)))
	assert_push_error("exactly 7 rows")
	assert_eq((panel.get_node("%Canvas") as Control).get_child_count(), 0)


func test_action_descriptions_require_exactly_the_reachable_ids_and_apply_atomically() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	assert_false(bool(panel.call("set_action_descriptions", {TEMPLE: "Temple route"})))
	assert_push_error("exactly equal reachable ids")
	for id_v in [TEMPLE, ESCORT, TOWN]:
		assert_eq(_button(panel, String(id_v)).accessibility_name, "",
			"a rejected partial update must apply none")
	assert_false(bool(panel.call("set_action_descriptions", {
		TEMPLE: "Temple route", ESCORT: "Escort route", STONE: "Wrong route",
	})))
	assert_push_error("exactly equal reachable ids")
	assert_eq(_button(panel, TEMPLE).accessibility_name, "")
	assert_true(bool(panel.call("set_action_descriptions", {
		TEMPLE: "Temple route", ESCORT: "Escort route", TOWN: "Town route",
	})))
	assert_eq(_button(panel, TEMPLE).accessibility_name, "Temple route")
	assert_eq(_button(panel, ESCORT).accessibility_name, "Escort route")
	assert_eq(_button(panel, TOWN).accessibility_name, "Town route")
	# The separate consequence channel has the same all-or-nothing write contract.
	assert_false(bool(panel.call("set_action_consequences", {
		TEMPLE: "Temple cost", ESCORT: 9, TOWN: "Town cost",
	})))
	assert_push_error("must be non-empty Strings")
	for id_v in [TEMPLE, ESCORT, TOWN]:
		assert_eq(_button(panel, String(id_v)).accessibility_description, "",
			"a rejected consequence batch must apply none")
	assert_false(bool(panel.call("set_action_consequences", {TEMPLE: "Temple cost"})))
	assert_push_error("exactly equal reachable ids")
	assert_true(bool(panel.call("set_action_consequences", {
		TEMPLE: "Temple cost", ESCORT: "Escort cost", TOWN: "Town cost",
	})))
	assert_eq(_button(panel, TEMPLE).accessibility_description, "Temple cost")
	assert_eq(_button(panel, ESCORT).accessibility_description, "Escort cost")
	assert_eq(_button(panel, TOWN).accessibility_description, "Town cost")


func test_action_descriptions_set_real_accessibility_properties_without_changing_map_text_or_actions() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var temple := _button(panel, TEMPLE)
	var before := {
		"text": temple.text,
		"rect": temple.get_rect(),
		"disabled": temple.disabled,
		"focus_order": _focusable_child_ids(panel),
	}
	assert_true(bool(panel.call("set_action_descriptions", {
		TEMPLE: "Temple full route", ESCORT: "Escort full route", TOWN: "Town full route",
	})))
	assert_eq(temple.accessibility_name, "Temple full route")
	assert_eq(temple.accessibility_description, "")
	assert_eq(temple.tooltip_text, "Temple full route")
	assert_eq(temple.text, before["text"])
	assert_eq(temple.get_rect(), before["rect"])
	assert_eq(temple.disabled, before["disabled"])
	assert_eq(_focusable_child_ids(panel), before["focus_order"])
	var moved: Array = []
	panel.connect("move_requested", func(tile_id: String) -> void: moved.append(tile_id))
	temple.pressed.emit()
	assert_eq(moved, [TEMPLE], "description copy must not create or suppress movement")


func test_reentry_clears_old_descriptions_before_the_new_state_is_rendered() -> void:
	var first := _map_input(BAMBOO, [TEMPLE, ESCORT, TOWN])
	var panel := _mount(first)
	assert_true(bool(panel.call("set_action_descriptions", {
		TEMPLE: "Old temple secret", ESCORT: "Old escort route", TOWN: "Old town route",
	})))
	assert_true(bool(panel.call("enter", _map_input(TOWN, [BAMBOO]))))
	for child in (panel.get_node("%Canvas") as Control).get_children():
		if child is Button:
			var expected := "清河镇 · 进入" if String(child.get_meta("hex_role")) == "current" else ""
			assert_eq((child as Button).accessibility_name, expected)
			assert_false((child as Button).tooltip_text.contains("Old"))


func test_highlight_emits_only_for_reachable_nodes_and_never_emits_movement() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var highlighted: Array = []
	var moved: Array = []
	panel.connect("action_highlighted", func(tile_id: String) -> void: highlighted.append(tile_id))
	panel.connect("move_requested", func(tile_id: String) -> void: moved.append(tile_id))
	assert_true(bool(panel.call("focus_tile", TEMPLE)))
	_button(panel, ESCORT).mouse_entered.emit()
	panel.call("_on_node_highlighted", STONE)
	assert_eq(highlighted, [TEMPLE, ESCORT])
	assert_eq(moved, [], "focus and hover are read-only selection, never movement")


func test_unknown_reachable_description_cannot_reveal_a_name_cost_or_tooltip() -> void:
	var panel := _mount(_map_input(TOWN, [BAMBOO], true, "unknown"))
	var bamboo := _button(panel, BAMBOO)
	var redacted := bamboo.text
	assert_false(bool(panel.call("set_action_descriptions", {
		BAMBOO: "Bamboo Road costs 999 days",
	})))
	assert_push_error("must equal redacted node text")
	assert_eq(bamboo.accessibility_name, "")
	assert_eq(bamboo.tooltip_text, "")
	assert_true(bool(panel.call("set_action_descriptions", {BAMBOO: redacted})))
	assert_eq(bamboo.accessibility_name, redacted)
	assert_eq(bamboo.accessibility_description, "")
	assert_eq(bamboo.tooltip_text, "")


func test_roads_stay_deterministic_and_inside_the_atlas() -> void:
	var model: Dictionary = PANEL_SCRIPT.project(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var before := model.duplicate(true)
	var panel_bounds := Rect2(0, 0, PANEL_SCRIPT.PANEL_W, PANEL_SCRIPT.PANEL_H)
	for edge in model["edges"]:
		var a: Array = _node(model, String(edge[0]))["rect"]
		var b: Array = _node(model, String(edge[1]))["rect"]
		var points: PackedVector2Array = PANEL_SCRIPT.route_points(a, b)
		assert_eq(points, PANEL_SCRIPT.route_points(b, a), "edge order cannot alter the road")
		assert_gt(points.size(), 2, "the road must bend around the chips")
		var escaped_panel := false
		for segment in range(1, points.size()):
			var start := points[segment - 1]
			var finish := points[segment]
			var steps := int(ceilf(start.distance_to(finish)))
			for step in range(steps + 1):
				var point := start.lerp(finish, float(step) / maxf(steps, 1))
				escaped_panel = escaped_panel or not panel_bounds.has_point(point)
		assert_false(escaped_panel, "road leaves the fixed map budget: %s" % [edge])
	assert_eq(model, before, "drawing a road must not mutate reachability or visibility")


func test_camera_zoom_pan_and_reset_are_presentation_only() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	assert_eq(panel.call("view_lod"), "world")
	panel.call("reset_camera")
	panel.call("_advance_camera_transition", 1.0)
	var position_before := _button(panel, TEMPLE).position
	assert_eq(panel.call("view_lod"), "world")
	panel.call("zoom_in")
	panel.call("_advance_camera_transition", 1.0)
	var zoomed: Dictionary = panel.call("camera_state") as Dictionary
	assert_gt(float(zoomed["zoom"]), 1.0)
	assert_ne(_button(panel, TEMPLE).position, position_before)
	panel.call("pan_camera", Vector2(24, -11))
	var panned: Dictionary = panel.call("camera_state") as Dictionary
	assert_ne(panned["offset"], Vector2.ZERO)
	assert_eq(panel.get("_model"), model_before)
	panel.call("focus_qinghe_region")
	panel.call("_advance_camera_transition", 1.0)
	assert_eq(panel.call("view_lod"), "region")
	assert_eq(float((panel.call("camera_state") as Dictionary)["zoom"]),
		PANEL_SCRIPT.QINGHE_REGION_ZOOM)
	assert_eq(panel.get("_model"), model_before)
	for unused in 4:
		panel.call("zoom_in")
	panel.call("_advance_camera_transition", 1.0)
	assert_eq(panel.call("view_lod"), "detail")
	panel.call("reset_camera")
	panel.call("_advance_camera_transition", 1.0)
	assert_eq(panel.call("camera_state"), {"zoom": 1.0, "offset": Vector2.ZERO})
	assert_eq(panel.call("view_lod"), "world")
	assert_eq(_button(panel, TEMPLE).position, position_before)


func test_camera_zoom_is_bounded_and_dense_overlay_is_stable() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	for unused in 20:
		panel.call("zoom_in")
	panel.call("_advance_camera_transition", 1.0)
	assert_eq(float((panel.call("camera_state") as Dictionary)["zoom"]),
		PANEL_SCRIPT.CAMERA_MAX_ZOOM)
	for unused in 30:
		panel.call("zoom_out")
	panel.call("_advance_camera_transition", 1.0)
	assert_eq(float((panel.call("camera_state") as Dictionary)["zoom"]),
		PANEL_SCRIPT.CAMERA_MIN_ZOOM)
	assert_gte(PANEL_SCRIPT.DUMMY_COLUMNS, 77)
	assert_gte(PANEL_SCRIPT.DUMMY_ROWS, 41)
	assert_lte(PANEL_SCRIPT.DUMMY_CELL_SIZE.x, 10.0)
	assert_lte(PANEL_SCRIPT.DUMMY_CELL_SIZE.y, 8.0)
	var horizontal_pitch: float = PANEL_SCRIPT.presentation_cell_world_center(1, 0).x \
		- PANEL_SCRIPT.presentation_cell_world_center(0, 0).x
	var vertical_pitch: float = PANEL_SCRIPT.presentation_cell_world_center(0, 1).y \
		- PANEL_SCRIPT.presentation_cell_world_center(0, 0).y
	assert_almost_eq(PANEL_SCRIPT.DUMMY_CELL_SIZE.x, horizontal_pitch, 0.001,
		"same-row hexes must share one boundary without overlap")
	assert_almost_eq(PANEL_SCRIPT.DUMMY_CELL_SIZE.y * 0.75, vertical_pitch, 0.001,
		"staggered rows must share one boundary without overlap")
	assert_eq(PANEL_SCRIPT.region_for_cell(Vector2i(39, 18)), Vector2i(4, 2))
	assert_eq(PANEL_SCRIPT.region_for_cell(Vector2i(47, 20)), Vector2i(5, 2))
	assert_eq(PANEL_SCRIPT.region_for_cell(Vector2i(76, 40)), Vector2i(8, 5))
	for row in PANEL_SCRIPT.DUMMY_ROWS:
		for col in PANEL_SCRIPT.DUMMY_COLUMNS:
			var first: Vector2 = PANEL_SCRIPT.presentation_cell_world_center(col, row)
			assert_eq(first, PANEL_SCRIPT.presentation_cell_world_center(col, row))
			assert_true(first.is_finite())


func test_controller_camera_uses_right_stick_shoulders_and_reset_without_world_mutation() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	panel.call("reset_camera")
	var zoom_in_event := InputEventJoypadButton.new()
	zoom_in_event.button_index = JOY_BUTTON_RIGHT_SHOULDER
	zoom_in_event.pressed = true
	assert_true(bool(panel.call("handle_controller_input", zoom_in_event)))
	panel.call("_advance_camera_transition", 1.0)
	assert_gt(float((panel.call("camera_state") as Dictionary)["zoom"]), 1.0)

	var pan_x := InputEventJoypadMotion.new()
	pan_x.axis = JOY_AXIS_RIGHT_X
	pan_x.axis_value = 1.0
	assert_true(bool(panel.call("handle_controller_input", pan_x)))
	panel.call("_advance_controller_pan", 0.05, Vector2(1.0, 0.0))
	var after_x: Dictionary = panel.call("camera_state") as Dictionary
	assert_lt((after_x["offset"] as Vector2).x, 0.0)
	var pan_y := InputEventJoypadMotion.new()
	pan_y.axis = JOY_AXIS_RIGHT_Y
	pan_y.axis_value = -1.0
	assert_true(bool(panel.call("handle_controller_input", pan_y)))
	panel.call("_advance_controller_pan", 0.05, Vector2(0.0, -1.0))
	var after_y: Dictionary = panel.call("camera_state") as Dictionary
	assert_gt((after_y["offset"] as Vector2).y, 0.0)

	var deadzone := InputEventJoypadMotion.new()
	deadzone.axis = JOY_AXIS_RIGHT_X
	deadzone.axis_value = PANEL_SCRIPT.CONTROLLER_DEADZONE * 0.5
	var before_deadzone: Dictionary = panel.call("camera_state") as Dictionary
	assert_false(bool(panel.call("handle_controller_input", deadzone)))
	assert_eq(panel.call("camera_state"), before_deadzone)

	var reset_event := InputEventJoypadButton.new()
	reset_event.button_index = JOY_BUTTON_RIGHT_STICK
	reset_event.pressed = true
	assert_true(bool(panel.call("handle_controller_input", reset_event)))
	panel.call("_advance_camera_transition", 1.0)
	assert_eq(panel.call("camera_state"), {"zoom": 1.0, "offset": Vector2.ZERO})
	assert_eq(panel.get("_model"), model_before)


func test_continuous_china_atlas_and_directional_traveler_assets_are_authored() -> void:
	assert_eq(PANEL_SCRIPT.CHINA_CONCEPT_ART.get_size(), Vector2(688, 384))
	assert_eq(AVATAR_SCRIPT.DIRECTION_ART.size(), 8)
	for direction in ["south", "east", "north", "west"]:
		assert_true(AVATAR_SCRIPT.DIRECTION_ART.has(direction))
		assert_eq((AVATAR_SCRIPT.DIRECTION_ART[direction] as Texture2D).get_size(), Vector2(64, 64))
	assert_eq(AVATAR_SCRIPT.direction_for_delta(Vector2(4, 1)), "east")
	assert_eq(AVATAR_SCRIPT.direction_for_delta(Vector2(-4, 1)), "west")
	assert_eq(AVATAR_SCRIPT.direction_for_delta(Vector2(1, -4)), "north")
	assert_eq(AVATAR_SCRIPT.direction_for_delta(Vector2(1, 4)), "south")


func test_component_source_has_no_runtime_world_dependencies_or_han_literals() -> void:
	var source := FileAccess.get_file_as_string(
		"res://labs/skeleton_lab/screens/world_map_panel.gd")
	for forbidden in [
		"SkeletonGameState", "SkeletonMain", "SkeletonWorldScreen", "WorldGrid",
		"TravelResolver", "RngService", "Reducer", "SaveManager", "BattleSim",
		"StateHash", "SceneTree", "world_screen.gd", "main.gd",
	]:
		assert_false(source.contains(String(forbidden)), "forbidden dependency: %s" % [forbidden])
	var han_count := 0
	for index in source.length():
		var codepoint := source.unicode_at(index)
		if codepoint >= 0x3400 and codepoint <= 0x9fff:
			han_count += 1
	assert_eq(han_count, 0, "component source keeps product copy in the shared log catalog")


func test_region_camera_reveals_focused_routes_after_extreme_pan_and_resize() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	panel.call("focus_qinghe_region")
	panel.call("_advance_camera_transition", 1.0)
	var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	panel.size = Vector2(628, 230)
	panel.call("_on_view_resized")
	panel.call("pan_camera", Vector2(-10000, 10000))
	assert_true(bool(panel.call("focus_tile", TEMPLE)))
	assert_true(Rect2(Vector2.ZERO, panel.size).encloses(_button(panel, TEMPLE).get_rect()),
		"focused route must be visible inside the clipped map viewport")
	panel.call("pan_camera", Vector2(-10000, -10000))
	assert_true(bool(panel.call("focus_tile", TEMPLE)))
	assert_gte(_button(panel, TEMPLE).position.y, 40.0,
		"revealed focus must clear the visible title chrome as well as viewport clipping")
	panel.size = Vector2(1256, 460)
	panel.call("_on_view_resized")
	assert_true(bool(panel.call("focus_tile", ESCORT)))
	assert_true(Rect2(Vector2.ZERO, panel.size).encloses(_button(panel, ESCORT).get_rect()))
	assert_eq(panel.get("_model"), model_before, "camera and focus never rewrite safe rows")


func test_regional_landscape_fog_footprints_follow_projected_rows() -> void:
	var model: Dictionary = PANEL_SCRIPT.project(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	for node_v in model["nodes"]:
		var node := node_v as Dictionary
		var mask: Rect2 = PANEL_SCRIPT.regional_fog_rect(node)
		var rect: Array = node["rect"]
		var center := Vector2(float(rect[0]) + float(rect[2]) * 0.5,
			float(rect[1]) + float(rect[3]) * 0.5)
		assert_eq(mask.get_center(), center)
		assert_eq(mask.size, PANEL_SCRIPT.FOG_FOOTPRINT)
		assert_true(mask.has_point(center), "opaque raster mask covers each canonical anchor")
		if not bool(node["redacted"]):
			assert_eq(PANEL_SCRIPT.regional_fog_footprints(node).size(), 0,
				"integer projection rounding must not mask an unchanged revealed landmark")
	assert_eq(PANEL_SCRIPT.REGION_LANDSCAPE_RECT, Rect2(290, 40, 295, 172))
	var redacted := (_node(model, TEMPLE) as Dictionary).duplicate(true)
	redacted["redacted"] = true
	var fixed_anchor: Vector2 = PANEL_SCRIPT.presentation_cell_world_center(60, 21)
	redacted["rect"] = (_node(model, ESCORT)["rect"] as Array).duplicate()
	redacted["atomic_cell"] = (_node(model, ESCORT)["atomic_cell"] as Array).duplicate()
	var masks: Array[Rect2] = PANEL_SCRIPT.regional_fog_footprints(redacted)
	assert_eq(masks.size(), 2, "coordinate drift must mask projected and raster landmark footprints")
	assert_true(masks[0].has_point(fixed_anchor), "unknown silhouette stays hidden at its authored raster anchor")
	assert_true(masks[0].has_point(Vector2(490, 96)), "upper temple roof remains inside the inspected raster mask")
	var grave := (_node(model, "tile.qinghe.mass_grave") as Dictionary).duplicate(true)
	grave["redacted"] = true
	var grave_masks: Array[Rect2] = PANEL_SCRIPT.regional_fog_footprints(grave)
	assert_eq(grave_masks.size(), 1,
		"unchanged redacted sites mask actual silhouette ink without a second broad label-anchor cloud")
	assert_true(grave_masks[0].has_point(Vector2(480, 190)),
		"outer grave monuments cannot leak around a small anchor-only mask")
	assert_eq(PANEL_SCRIPT.cloud_core_color(Vector2(20, 30)).a, 1.0,
		"textured cloud cores remain opaque over hidden raster features")
	assert_ne(PANEL_SCRIPT.cloud_core_color(Vector2(20, 30)), PANEL_SCRIPT.cloud_core_color(Vector2(60, 80)),
		"cloud cover has tonal texture rather than a flat gray fill")


func test_controller_motion_event_frequency_cannot_add_extra_camera_speed() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	panel.call("zoom_in")
	panel.call("_advance_camera_transition", 1.0)
	var before: Dictionary = panel.call("camera_state")
	for sample in 60:
		var motion := InputEventJoypadMotion.new()
		motion.axis = JOY_AXIS_RIGHT_X
		motion.axis_value = 0.79 if sample % 2 == 0 else 0.81
		assert_true(bool(panel.call("handle_controller_input", motion)))
	assert_eq(panel.call("camera_state"), before, "events select the controller, without adding pan impulses")
	panel.call("_advance_controller_pan", 0.05, Vector2(0.8, 0.0))
	var after: Dictionary = panel.call("camera_state")
	assert_almost_eq((after["offset"] as Vector2).x, (before["offset"] as Vector2).x - 8.8, 0.001)


func test_macro_region_selection_animates_full_view_micro_and_reverses_without_mutation() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	panel.size = Vector2(628, 230)
	panel.call("_on_view_resized")
	var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	assert_eq(panel.call("view_lod"), "world", "first entry exposes the macro map")
	assert_eq((panel.call("camera_transition_state") as Dictionary)["region_mix"], 0.0)
	assert_true(bool(panel.call("focus_region_action")))
	(panel.get_node("%RegionFocus") as Button).pressed.emit()
	assert_true(bool((panel.call("camera_transition_state") as Dictionary)["active"]))
	assert_eq(float((panel.call("camera_state") as Dictionary)["zoom"]), 1.0,
		"selecting Qinghe starts a visible transition instead of snapping")
	panel.call("_advance_camera_transition", 0.30)
	var midpoint: Dictionary = panel.call("camera_transition_state")
	assert_true(bool(midpoint["active"]))
	assert_gt(float(midpoint["region_mix"]), 0.0)
	assert_lt(float(midpoint["region_mix"]), 1.0)
	assert_true((panel.call("regional_surface_rect") as Rect2).encloses(Rect2(Vector2.ZERO, panel.size)),
		"regional surface fills the same viewport even while its opacity transitions")
	panel.call("_advance_camera_transition", 0.30)
	assert_false(bool((panel.call("camera_transition_state") as Dictionary)["active"]))
	assert_eq(panel.call("view_lod"), "region")
	assert_eq(float((panel.call("camera_transition_state") as Dictionary)["region_mix"]), 1.0)
	assert_true((panel.call("regional_surface_rect") as Rect2).encloses(Rect2(Vector2.ZERO, panel.size)),
		"micro endpoint has no surrounding macro seam")
	(panel.get_node("%ResetView") as Button).pressed.emit()
	panel.call("_advance_camera_transition", 0.30)
	assert_true(bool((panel.call("camera_transition_state") as Dictionary)["active"]))
	panel.call("_advance_camera_transition", 0.30)
	assert_eq(panel.call("view_lod"), "world")
	assert_eq(panel.call("camera_state"), {"zoom": 1.0, "offset": Vector2.ZERO})
	assert_eq(panel.get("_model"), model_before, "transition, cover, fog and focus preserve authoritative projection")


func test_region_zoom_completion_respects_new_camera_focus() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	assert_true(bool(panel.call("focus_region_action")))
	var entry := panel.get_node("%RegionEntry") as Button
	entry.pressed.emit()
	assert_true(bool((panel.call("camera_transition_state") as Dictionary)["active"]))
	var camera := panel.get_node("%ZoomIn") as Button
	camera.grab_focus()
	assert_true(camera.has_focus(), "the player changed camera focus during the zoom")
	panel.call("_advance_camera_transition", 0.60)
	assert_eq(panel.call("view_lod"), "region")
	assert_true(camera.has_focus(), "transition completion cannot reclaim a later camera choice")
	assert_eq(String(panel.call("focused_tile_id")), "")
