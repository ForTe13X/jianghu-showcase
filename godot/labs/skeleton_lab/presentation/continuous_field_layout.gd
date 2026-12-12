class_name SkeletonContinuousFieldLayout
extends RefCounted
## Local geometry for continuous Qinghe fields. Source encounter/action identities
## stay in the owning catalog; this data owns only transient walking and scenery.

const SCHEMA := 2
const CELL := 32
const RIVER_HALF_WIDTH := 70.0
const TOWN_ART := "res://labs/skeleton_lab/assets/qinghe_town_v3/"
const RIVER := [[2784, 0], [2624, 256], [2496, 512], [2432, 768],
	[2208, 1024], [2192, 1248], [1936, 1376], [1840, 1472], [1664, 1632], [1632, 2048]]
static var _cache: Dictionary = {}
static var _patrol_cache: Dictionary = {}


static func build(template: Dictionary) -> Dictionary:
	if template.get("local_definition_id") == SkeletonEasternFieldsLayout.TILE_ID:
		return SkeletonEasternFieldsLayout.build(template)
	if template.get("local_definition_id") == SkeletonBambooRoadLayout.TILE_ID:
		return SkeletonBambooRoadLayout.build(template)
	if not _has_inputs(template):
		return {}
	var inputs: Dictionary = {}
	for key: String in ["route_paths", "world_size", "backdrop", "district_origin",
			"blockers", "extra_districts", "region_props", "region_blockers", "biome_seed", "landscape_kit", "local_locations",
			"local_profile", "actors", "wilderness_actors"]:
		inputs[key] = template[key]
	var cache_key := JSON.stringify(inputs)
	if _cache.has(cache_key):
		return (_cache[cache_key] as Dictionary).duplicate(true)
	var routes := normalized_routes(template["route_paths"] as Array)
	var water: Array = []
	var bridges: Array = []
	var water_set: Dictionary = {}
	var bridge_set: Dictionary = {}
	var size := _point(template["world_size"] as Array)
	for y in int(size.y) / CELL:
		for x in int(size.x) / CELL:
			var cell := Vector2i(x, y)
			var center := Vector2(cell * CELL) + Vector2.ONE * CELL * 0.5
			if _river_distance(center) > RIVER_HALF_WIDTH:
				continue
			water.append([x, y])
			water_set[cell] = true
			# The walking foot is below the actor's origin. Protect both the visual
			# road and its actual foot corridor, including diagonal approaches.
			if SkeletonEncounterRoutePainter.point_on_route(center, routes, 36.0) \
					or SkeletonEncounterRoutePainter.point_on_route(center - Vector2(12, 33), routes, 36.0):
				bridges.append([x, y])
				bridge_set[cell] = true
	var blocked_water := _water_runs(water_set, bridge_set, int(size.y) / CELL, int(size.x) / CELL)
	var features: Array = []
	var clearings: Array = []
	_append_place(features, clearings, String(template["backdrop"]),
		_point(template["district_origin"] as Array), template["blockers"] as Array,
		String(template["local_locations"][0]["id"]))
	var place_index := 1
	for place_v: Variant in template["extra_districts"] as Array:
		var place := place_v as Dictionary
		_append_place(features, clearings, String(place["backdrop"]),
			_point(place["origin"] as Array), place["blockers"] as Array,
			String(template["local_locations"][place_index]["id"]))
		place_index += 1
	var solids: Array = []
	var landmarks: Array = []
	var patrols := _scenery_patrol_guards(template)
	for feature_v: Variant in features:
		var feature := feature_v as Dictionary
		if String(feature["kind"]) in ["orchard", "bamboo", "grave", "cliff"]:
			landmarks.append_array(SkeletonContinuousFieldLandmarks.build(feature, routes, patrols))
		else:
			solids.append(feature)
	for rect_v: Variant in template["region_blockers"] as Array:
		landmarks.append_array(SkeletonContinuousFieldLandmarks.build(
			{"kind": "cliff", "rect": rect_v}, routes, patrols))
	var result := {"schema": SCHEMA, "cell_size": CELL, "river": RIVER.duplicate(true),
		"water_cells": water, "bridge_cells": bridges, "water_blockers": blocked_water,
		"solid_features": solids, "landmark_props": landmarks, "clearings": clearings,
		"scenery": _scenery(template, routes, clearings, water_set)}
	if _cache.size() >= 64:
		_cache.clear()
	_cache[cache_key] = result.duplicate(true)
	return result


static func _has_inputs(template: Dictionary) -> bool:
	if not template.has_all(["route_paths", "world_size", "backdrop", "district_origin",
			"blockers", "extra_districts", "region_props", "region_blockers", "biome_seed", "landscape_kit", "local_locations",
			"local_profile", "actors", "wilderness_actors"]):
		return false
	for key: String in ["route_paths", "world_size", "district_origin", "blockers",
			"extra_districts", "region_props", "region_blockers", "local_locations", "actors", "wilderness_actors"]:
		if not template[key] is Array:
			return false
	for actors_key: String in ["actors", "wilderness_actors"]:
		for actor_v: Variant in template[actors_key] as Array:
			if not actor_v is Dictionary or not (actor_v as Dictionary).get("patrol") is Array:
				return false
			for point_v: Variant in actor_v["patrol"] as Array:
				if not point_v is Array or point_v.size() != 2:
					return false
				for coordinate: Variant in point_v:
					if not (coordinate is int or coordinate is float) or not is_finite(float(coordinate)):
						return false
	return template["landscape_kit"] is Dictionary \
		and (template["landscape_kit"] as Dictionary).get("field_patches") is Array \
		and (template["local_locations"] as Array).size() >= 3


static func normalized_routes(raw: Array) -> Array:
	var result: Array = []
	for route_v: Variant in raw:
		var route := route_v as Dictionary
		var points: Array = []
		for point_v: Variant in route["points"] as Array:
			points.append(_point(point_v as Array))
		result.append({"half_width": float(route["half_width"]), "points": points})
	return result


static func patrols_clear(template: Dictionary, foot_offset: Vector2) -> bool:
	var signature: Array = [foot_offset.x, foot_offset.y]
	for key: String in ["blockers", "district_origin", "region_blockers", "extra_districts",
			"region_props", "continuous_landscape", "actors", "wilderness_actors"]:
		signature.append(template[key])
	var cache_key := JSON.stringify(signature)
	if _patrol_cache.has(cache_key):
		return bool(_patrol_cache[cache_key])
	if _patrol_cache.size() >= 64:
		_patrol_cache.clear()
	var layout := template["continuous_landscape"] as Dictionary
	var blockers: Array[Rect2] = []
	for feature_v: Variant in layout["solid_features"] as Array:
		_append_rects(blockers, [feature_v["rect"]], Vector2.ZERO)
	_append_rects(blockers, layout["water_blockers"] as Array, Vector2.ZERO)
	var props := (template["region_props"] as Array).duplicate()
	props.append_array(layout["scenery"] as Array)
	props.append_array(layout["landmark_props"] as Array)
	for prop_v: Variant in props:
		var prop := prop_v as Dictionary
		_append_rects(blockers, prop["blockers"] as Array, _point(prop["position"] as Array))
	var actors := (template["actors"] as Array).duplicate()
	actors.append_array(template["wilderness_actors"] as Array)
	for actor_v: Variant in actors:
		var actor := actor_v as Dictionary
		var origin := Vector2.ZERO if String(actor.get("space", "district")) == "region" \
			else _point(template["district_origin"] as Array)
		var patrol := actor["patrol"] as Array
		for index in patrol.size():
			var start := _point(patrol[index] as Array) + origin + foot_offset
			var finish := _point(patrol[(index + 1) % patrol.size()] as Array) + origin + foot_offset
			var steps := maxi(1, ceili(start.distance_to(finish) / 4.0))
			for step in steps + 1:
				var point := start.lerp(finish, float(step) / steps)
				for rect in blockers:
					if rect.has_point(point):
						_patrol_cache[cache_key] = false
						return false
	_patrol_cache[cache_key] = true
	return true


static func _append_rects(result: Array[Rect2], raw: Array, origin: Vector2) -> void:
	for rect_v: Variant in raw:
		var rect := _rect(rect_v as Array)
		rect.position += origin
		result.append(rect)


static func point_is_water(point: Vector2) -> bool:
	var center := Vector2(Vector2i(point / CELL) * CELL) + Vector2.ONE * CELL * 0.5
	return _river_distance(center) <= RIVER_HALF_WIDTH


static func _river_distance(point: Vector2) -> float:
	var best := INF
	for index in RIVER.size() - 1:
		var start := _point(RIVER[index] as Array)
		var delta := _point(RIVER[index + 1] as Array) - start
		var fraction := clampf((point - start).dot(delta) / delta.length_squared(), 0.0, 1.0)
		best = minf(best, point.distance_to(start + fraction * delta))
	return best


static func _water_runs(water: Dictionary, bridges: Dictionary, rows: int, columns: int) -> Array:
	var result: Array = []
	for y in rows:
		var start := -1
		for x in columns + 1:
			var blocked := water.has(Vector2i(x, y)) and not bridges.has(Vector2i(x, y))
			if blocked and start < 0:
				start = x
			elif not blocked and start >= 0:
				result.append([start * CELL, y * CELL, (x - start) * CELL, CELL])
				start = -1
	return result


static func _append_place(features: Array, clearings: Array, source: String,
		origin: Vector2, blockers: Array, location_id: String) -> void:
	var kind := "compound"
	if source.contains("bamboo"):
		kind = "bamboo"
	elif source.contains("grave"):
		kind = "grave"
	elif source.contains("cliff"):
		kind = "cliff"
	elif source.contains("temple"):
		kind = "temple"
	elif source.contains("bandit"):
		kind = "stockade"
	# Reused collision footprints are not an art identity. The actual named
	# local place determines whether these solids are a grove, temple or yard.
	var name := location_id.get_slice(".", 3)
	if name.contains("bamboo"):
		kind = "bamboo"
	elif name.contains("grave") or name.contains("tomb") or name.contains("cemetery"):
		kind = "grave"
	elif name.contains("field") or name.contains("farm") or name.contains("mulberry") or name.contains("tea_terraces"):
		kind = "orchard"
	elif name.contains("temple") or name.contains("chapel") or name.contains("shrine") \
			or name.contains("school") or name.contains("hall") or name.contains("stupa"):
		kind = "temple"
	elif name.contains("cliff") or name.contains("quarry") or name.contains("steps") \
			or name.contains("stone_pass") or name.contains("eagle"):
		kind = "cliff"
	elif name.contains("camp") or name.contains("watch") or name.contains("kiln"):
		kind = "stockade"
	elif name.contains("shelter") or name.contains("huts") or name.contains("store") \
			or name.contains("waystation") or name.contains("grain_sheds") or name.contains("well"):
		kind = "compound"
	clearings.append({"rect": [origin.x - 32, origin.y - 32, 752, 448], "kind": kind})
	for blocker_v: Variant in blockers:
		var rect := blocker_v as Array
		features.append({"kind": kind, "rect": [origin.x + float(rect[0]),
			origin.y + float(rect[1]), rect[2], rect[3]]})


static func _scenery(template: Dictionary, routes: Array, clearings: Array, water: Dictionary) -> Array:
	var result: Array = []
	var seed := int(template["biome_seed"])
	var patrols := _scenery_patrol_guards(template)
	var occupied: Dictionary = {}
	var guards: Array[Rect2] = []
	for clearing_v: Variant in clearings:
		guards.append(_rect((clearing_v as Dictionary)["rect"] as Array).grow(32))
	for prop_v: Variant in template["region_props"] as Array:
		var prop := prop_v as Dictionary
		guards.append(Rect2(_point(prop["position"] as Array), _point(prop["size"] as Array)).grow(32))
	for rect_v: Variant in template["region_blockers"] as Array:
		guards.append(_rect(rect_v as Array).grow(16))
	var farm_patches := (template["landscape_kit"] as Dictionary)["field_patches"] as Array
	for patch_v: Variant in farm_patches:
		guards.append(_rect((patch_v as Dictionary)["rect"] as Array).grow(16))
	for y in range(32, 1952, 48):
		for x in range(32, 2976, 48):
			var hash_value := posmod(x * 374761 + y * 668265 + seed * 69069, 104729)
			var second_hash := posmod(x * 197933 + y * 313343 + seed * 83449, 104723)
			# Independent offsets and overlapping ellipses create irregular grove
			# edges and open meadows. No random stream or saved fact is consumed.
			var position := Vector2(x + hash_value % 47 - 23, y + second_hash % 47 - 23)
			var foot := position + Vector2(32, 70)
			var density := 0.055 + _grove_density(foot, seed) * 0.78
			if String(template["local_profile"]) == "cliff_approach":
				density *= 0.78
			if float(hash_value) / 104729.0 > density:
				continue
			# The trunk is20x14. Protect both the visible road and the actual
			# actor-foot corridor, permitting canopies near paths instead of the
			# former92px empty belt. A14px bound covers the trunk half-diagonal.
			var trunk_center := foot + Vector2(0, -1)
			if SkeletonEncounterRoutePainter.point_on_route(trunk_center, routes, 20.0) \
					or SkeletonEncounterRoutePainter.point_on_route(
						trunk_center - Vector2(12, 33), routes, 20.0) \
					or SkeletonEncounterRoutePainter.point_on_route(trunk_center, patrols, 64.0) \
					or water.has(Vector2i(foot / CELL)):
				continue
			var clear := true
			for guard in guards:
				if guard.intersects(Rect2(position, Vector2(64, 80))):
					clear = false
			if not clear:
				continue
			if not _tree_spacing_clear(foot, occupied):
				continue
			var bucket := Vector2i(foot / 64.0)
			if not occupied.has(bucket):
				occupied[bucket] = []
			(occupied[bucket] as Array).append(foot)
			var variant := hash_value % 5
			result.append({"texture": TOWN_ART + "trees_64x80.png",
				"source_rect": [variant * 64, 0, 64, 80],
				"position": [position.x, position.y], "size": [64, 80],
				"feet_anchor": [32, 70], "blockers": [[22, 62, 20, 14]]})
	return result


static func _grove_density(point: Vector2, seed: int) -> float:
	# Soft overlapping landform bands, rather than x/y forest rectangles.
	var shift := Vector2(posmod(seed, 113) - 56, posmod(seed / 113, 97) - 48)
	var groves := [[192, 320, 400, 560], [1440, 80, 800, 288],
		[2944, 448, 336, 704], [736, 1920, 736, 336],
		[1704, 1888, 496, 400], [1808, 624, 272, 224]]
	var density := 0.0
	for grove: Array in groves:
		var delta := (point - Vector2(grove[0], grove[1]) - shift) / Vector2(grove[2], grove[3])
		density = maxf(density, clampf((1.0 - delta.length_squared()) * 1.8, 0.0, 1.0))
	# Narrow woodland follows the river's actual winding course, not its bounds.
	density = maxf(density, clampf(1.0 - absf(_river_distance(point) - 164.0) / 96.0, 0.0, 0.72))
	return density


static func _tree_spacing_clear(foot: Vector2, occupied: Dictionary) -> bool:
	var bucket := Vector2i(foot / 64.0)
	for y in range(-1, 2):
		for x in range(-1, 2):
			for other: Vector2 in occupied.get(bucket + Vector2i(x, y), []):
				if foot.distance_squared_to(other) < 42.0 * 42.0:
					return false
	return true


static func _scenery_patrol_guards(template: Dictionary) -> Array:
	var result: Array = []
	var actors := (template["actors"] as Array).duplicate()
	actors.append_array(template["wilderness_actors"] as Array)
	for actor_v: Variant in actors:
		var actor := actor_v as Dictionary
		var origin := Vector2.ZERO if String(actor.get("space", "district")) == "region" \
			else _point(template["district_origin"] as Array)
		var points: Array = []
		for point_v: Variant in actor["patrol"] as Array:
			points.append(_point(point_v as Array) + origin)
		if points.size() == 1:
			points.append(points[0] + Vector2.ONE)
		elif points.size() > 1:
			points.append(points[0])
		result.append({"points": points, "half_width": 0.0})
	return result


static func is_valid(data: Variant, template: Dictionary) -> bool:
	if template.get("local_definition_id") == SkeletonEasternFieldsLayout.TILE_ID:
		return SkeletonEasternFieldsLayout.is_valid(data, template)
	if template.get("local_definition_id") == SkeletonBambooRoadLayout.TILE_ID:
		return SkeletonBambooRoadLayout.is_valid(data, template)
	if not data is Dictionary:
		return false
	var layout := data as Dictionary
	if layout.size() != 10 or layout.get("schema") != SCHEMA or not layout.get("schema") is int \
			or layout.get("cell_size") != CELL or not layout.get("cell_size") is int \
			or layout.get("river") != RIVER:
		return false
	for key: String in ["water_cells", "bridge_cells", "water_blockers", "solid_features", "landmark_props", "clearings", "scenery"]:
		if not layout.get(key) is Array:
			return false
	# This closed authored layout has no user-provided generator inputs. Rebuild
	# pins the water/bridge/collision correspondence and prevents ignored fields
	# or an altered bridge from weakening the actual walking geometry.
	return layout == build(template)


static func _point(values: Array) -> Vector2:
	return Vector2(float(values[0]), float(values[1]))


static func _rect(values: Array) -> Rect2:
	return Rect2(float(values[0]), float(values[1]), float(values[2]), float(values[3]))
