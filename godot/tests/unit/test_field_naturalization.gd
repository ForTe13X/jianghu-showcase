extends GutTest
## Independent geometric connectivity over the actual authored blockers. This
## does not follow painted routes, invoke the layout generator's clearance
## helpers, write world state, or establish visual/controller acceptance.

const Catalog := preload("res://labs/skeleton_lab/encounter_tile_catalog.gd")
const Source := preload("res://labs/world_tile_lab/qinghe_hex_region.gd")
const Fields := preload("res://labs/skeleton_lab/presentation/eastern_fields_layout.gd")
const Bamboo := preload("res://labs/skeleton_lab/presentation/bamboo_road_layout.gd")
const SCREEN := preload("res://labs/skeleton_lab/screens/encounter_tile_screen.tscn")
const STEP := 16.0
const HALF_STEP := 8.0
const EPSILON := 0.001
const INTERACTION_RADIUS := 58.0
const FOOT := Catalog.LOCAL_PLAYER_FOOT_OFFSET
const BODY := Catalog.LOCAL_PLAYER_SIZE
const MARGIN := Catalog.LOCAL_EDGE_MARGIN
const CENTER_FROM_FOOT := BODY * 0.5 - FOOT
const ACTOR_ACTION_OFFSET := Vector2(16.0, 48.0 * 0.72)
const DIRECTIONS: Array[Vector2i] = [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]

# Base templates are immutable for this test run. Negative controls build their
# own grids; they never alter either this cache or the catalog's returned data.
var _base_analyses: Dictionary = {}


func test_all_nineteen_compounds_connect_spawn_to_actual_actions_places_and_keeper() -> void:
	assert_eq(Source.tile_ids().size(), 19)
	var generic_count := 0
	var authored_count := 0
	for tile_id: String in Source.tile_ids():
		var source := Source.tile_definition(tile_id)
		var source_before := source.duplicate(true)
		var template := Catalog.template_for(tile_id, source)
		var valid := Catalog.is_valid_template(template)
		assert_true(valid, tile_id + " requires a valid real expanded template")
		if not valid:
			continue
		var landscape := template["continuous_landscape"] as Dictionary
		if tile_id == Fields.TILE_ID:
			authored_count += 1
			assert_eq(landscape["schema"], 3, "authored Eastern source includes exact crop/trunk/rail/wall bases")
			assert_true(Fields.matches_template(template))
		elif tile_id == Bamboo.TILE_ID:
			authored_count += 1
			assert_eq(landscape["schema"], 3, "authored Bamboo source includes exact posts/benches/beds/rails/trunk bases")
			assert_true(Bamboo.matches_template(template))
		else:
			generic_count += 1
			assert_eq(landscape["schema"], 2, "expanded fields use the explicit object-collision schema")
		assert_eq(landscape.size(), 10)
		for feature: Dictionary in landscape["solid_features"] as Array:
			if tile_id == Fields.TILE_ID:
				assert_has(["compound_wall", "closed_building_base", "raised_cultivated_bed",
					"existing_narrative_prop", "closed_storage_base", "bridge_rail", "tree_trunk"],
					feature["kind"], "explicit authored3D occupied bases remain actual source solids")
			elif tile_id != Bamboo.TILE_ID:
				assert_has(["temple", "compound", "stockade"], feature["kind"],
					"only actual architecture retains a rectangular solid footprint")
		var analysis := _base_analysis(tile_id, template)
		if tile_id == Bamboo.TILE_ID:
			_assert_bamboo_source_solids(template, analysis)
		assert_gt(int(analysis["reachable_count"]), 0, tile_id + " exact spawn connects to free ground")
		for target: Dictionary in _exterior_action_targets(template):
			assert_true(_reachable_stance(analysis, target["position"] as Vector2),
				"%s action %s needs a reachable, legal stance within58px" % [tile_id, target["label"]])
		var locations := template["local_locations"] as Array
		assert_gte(locations.size(), 3)
		for index in mini(3, locations.size()):
			var location := locations[index] as Dictionary
			assert_true(_reachable_stance(analysis, _point(location["anchor"] as Array),
				_rect(location["bounds"] as Array)),
				"%s place %s must be enterable, not merely visible across a blocker" % [tile_id, location["id"]])
		for room_id: String in template["interiors"] as Dictionary:
			var room := template["interiors"][room_id] as Dictionary
			assert_true(_reachable_stance(analysis, _point(room["entrance"] as Array)),
				"%s room %s needs a reachable exterior door stance" % [tile_id, room_id])
			assert_true(_reachable_exact_foot(analysis, _point(room["return_position"] as Array) + FOOT),
				"%s room %s exact exterior return must reconnect without crossing a solid" % [tile_id, room_id])
		assert_eq(source, source_before, "connectivity inspection cannot change source identities or actions")
	assert_eq(generic_count, 17, "only the two explicit authored sources replace the generic object layout")
	assert_eq(authored_count, 2)


func _assert_bamboo_source_solids(template: Dictionary, analysis: Dictionary) -> void:
	# Reconstruct the exact occupied-base inventory from the public authoring
	# recipe, without calling its geometry builder or clearance helpers. Unknown,
	# missing or duplicate solids fail; accepting a kind name alone is insufficient.
	var recipe := Bamboo.definition()
	var expected: Dictionary = {}
	var keeper := Rect2()
	for row: Dictionary in recipe["solid_rects"] as Array:
		if row["key"] == "keeper_base":
			keeper = _rect(row["rect"] as Array)
			continue # The existing region prop owns this one collider.
		expected[row["key"]] = {"id": row["key"], "kind": row["kind"], "rect": row["rect"]}
	for bridge: Dictionary in recipe["bridges"] as Array:
		var rails := bridge["rail_solids"] as Array
		for index in rails.size():
			var id := "%s_rail_%d" % [bridge["key"], index]
			expected[id] = {"id": id, "kind": "bridge_rail", "rect": rails[index]}
	for tree: Dictionary in recipe["render_entities"]["trunks"] as Array:
		expected[tree["key"]] = {"id": tree["key"], "kind": "bamboo_base", "rect": tree["source_base"]}
	var actual := template["continuous_landscape"]["solid_features"] as Array
	assert_eq(actual.size(), expected.size(), "every exact authored occupied base is represented once")
	var seen: Dictionary = {}
	for feature: Dictionary in actual:
		var id := String(feature["id"])
		assert_false(seen.has(id), "duplicate authored occupied base " + id)
		seen[id] = true
		assert_true(expected.has(id), "unknown authored occupied base " + id)
		if not expected.has(id): continue
		assert_eq(feature, expected[id], "source identity, kind and exact rectangle for " + id)
		assert_false(_physical_foot_clear(analysis, _rect(feature["rect"] as Array).get_center()),
			"the independent physical collision oracle includes " + id)
	assert_eq(seen.size(), expected.size())
	var keeper_count := 0
	for blocker: Rect2 in analysis["blockers"] as Array[Rect2]:
		if blocker == keeper: keeper_count += 1
	assert_false(keeper.size.is_zero_approx())
	assert_eq(keeper_count, 1, "the reused keeper base is neither lost nor duplicated as a source solid")


func test_sealing_real_river_decks_disconnects_far_bank_but_keeps_near_bank_reachable() -> void:
	var template := Catalog.template_for("tile.qinghe.south_fields")
	var before := template.duplicate(true)
	var original := _base_analysis("tile.qinghe.south_fields", template)
	var near: Dictionary = template["local_locations"][0]
	var far: Dictionary = template["local_locations"][2]
	assert_true(_reachable_stance(original, _point(near["anchor"] as Array)))
	assert_true(_reachable_stance(original, _point(far["anchor"] as Array)))
	var sealed_decks: Array[Rect2] = []
	var landscape := template["continuous_landscape"] as Dictionary
	var cell_size := float(landscape["cell_size"])
	for cell_v: Variant in landscape["bridge_cells"] as Array:
		sealed_decks.append(Rect2(_point(cell_v as Array) * cell_size, Vector2.ONE * cell_size))
	assert_false(sealed_decks.is_empty(), "negative control closes actual authored decks")
	var closed := _analyze(template, sealed_decks)
	assert_true(_reachable_stance(closed, _point(near["anchor"] as Array)),
		"the negative control cannot pass by making the whole map unavailable")
	assert_false(_reachable_stance(closed, _point(far["anchor"] as Array)),
		"without any legal river crossing the far-bank location must become unreachable")
	assert_eq(template, before, "test-only blockers do not mutate authored water, decks or source actions")


func test_sealing_keeper_approach_is_detected_without_disabling_other_local_actions() -> void:
	var template := Catalog.template_for("tile.qinghe.south_fields")
	var before := template.duplicate(true)
	var room: Dictionary = template["interiors"]["keeper_hut"]
	var entrance := _point(room["entrance"] as Array)
	var original := _base_analysis("tile.qinghe.south_fields", template)
	assert_true(_reachable_stance(original, entrance))
	# Every possible in-range player center becomes blocked, rather than only
	# moving the target marker or modifying the generated road description.
	var stance_center := entrance - CENTER_FROM_FOOT
	var radius := INTERACTION_RADIUS + STEP
	var seal := Rect2(stance_center - Vector2.ONE * radius, Vector2.ONE * radius * 2.0)
	var closed := _analyze(template, [seal])
	assert_false(_reachable_stance(closed, entrance), "blocked keeper entrance has no legal in-range stance")
	var place: Dictionary = template["local_locations"][0]
	assert_true(_reachable_stance(closed, _point(place["anchor"] as Array)),
		"a specific inaccessible entrance is distinguished from a broken spawn")
	assert_eq(template, before)


func test_schema2_real_screen_walks_clear_plot_gaps_and_refuses_a_native_grave_base() -> void:
	# Two initialization-only local fixtures over the actual Mass Grave catalog.
	# No actor is moved by assignment, no world travel is claimed, and movement
	# below goes through the real screen's collision-sampled try_move API.
	var template := Catalog.template_for("tile.qinghe.mass_grave")
	var landscape := template["continuous_landscape"] as Dictionary
	assert_eq(landscape["schema"], 2)
	assert_false((landscape["landmark_props"] as Array).is_empty())
	var analysis := _base_analysis("tile.qinghe.mass_grave", template)
	var gap := _find_visible_plot_gap(template, analysis)
	assert_false(gap.is_empty(), "an old grave plot must contain a real clear gap between independent objects")
	if gap.is_empty():
		return
	var start := gap["start"] as Vector2
	var finish := gap["finish"] as Vector2
	var fixture := _mount_local_fixture(template, start - FOOT)
	var screen := fixture["screen"] as SkeletonEncounterTileScreen
	assert_eq(_collider_keys(screen.get("_blockers") as Array[Rect2]),
		_collider_keys(analysis["blockers"] as Array[Rect2]),
		"the mounted screen consumes object bases, architecture and water, without retired blanket solids")
	assert_true((gap["old_zone"] as Rect2).has_point(start))
	assert_true((gap["old_zone"] as Rect2).has_point(finish))
	assert_eq(screen.player_position(), start - FOOT, "the actual screen accepts this legal fixture spawn")
	assert_true(screen.try_move(finish - start), "clear ground inside the former blanket plot is walkable")
	assert_lt(screen.player_position().distance_to(finish - FOOT), 0.01,
		"partial movement must not count as crossing the clear gap")
	assert_eq(StateHash.of(fixture["world"] as Dictionary), fixture["world_hash"])
	var grave := _find_grave_base_probe(template, analysis)
	assert_false(grave.is_empty(), "the real grave objects need an accessible physical base to probe")
	if grave.is_empty():
		return
	var blocked_fixture := _mount_local_fixture(template, (grave["start"] as Vector2) - FOOT)
	var blocked_screen := blocked_fixture["screen"] as SkeletonEncounterTileScreen
	var blocked_start := blocked_screen.player_position()
	var target_origin := (grave["finish"] as Vector2) - FOOT
	assert_eq(blocked_start, (grave["start"] as Vector2) - FOOT)
	assert_true(blocked_screen.try_move(target_origin - blocked_start), "movement starts before reaching the grave base")
	var stopped := blocked_screen.player_position()
	assert_gt(stopped.distance_to(blocked_start), 0.0)
	assert_lt(stopped.distance_to(blocked_start), 8.01, "the actual base stops the approach before its entry edge")
	assert_gt(stopped.distance_to(target_origin), 0.01, "the headstone is not traversed")
	assert_false((grave["base"] as Rect2).has_point(stopped + FOOT))
	assert_false(blocked_screen.try_move(target_origin - stopped), "holding into the same base cannot advance")
	assert_eq(blocked_screen.player_position(), stopped)
	assert_eq(StateHash.of(blocked_fixture["world"] as Dictionary), blocked_fixture["world_hash"],
		"local ground collision cannot change persistent state")


func _base_analysis(tile_id: String, template: Dictionary) -> Dictionary:
	if not _base_analyses.has(tile_id):
		_base_analyses[tile_id] = _analyze(template)
	return _base_analyses[tile_id] as Dictionary


func _analyze(template: Dictionary, extra: Array[Rect2] = []) -> Dictionary:
	var size := _point(template["world_size"] as Array)
	var columns := ceili(size.x / STEP)
	var rows := ceili(size.y / STEP)
	var blockers := _blockers(template)
	blockers.append_array(extra)
	var blocked := PackedByteArray()
	blocked.resize(columns * rows)
	for y in rows:
		for x in columns:
			if not _body_inside(_grid_foot(x, y), size):
				blocked[y * columns + x] = 1
	# A node represents its whole16px square. Inflating solids by8px makes
	# neighboring free squares a conservative continuous walking corridor; a
	# thin trunk between two otherwise clear node centers cannot be skipped.
	for blocker: Rect2 in blockers:
		var guarded := blocker.grow(HALF_STEP + EPSILON)
		var first_x := maxi(0, floori((guarded.position.x - HALF_STEP) / STEP))
		var last_x := mini(columns - 1, ceili((guarded.end.x - HALF_STEP) / STEP))
		var first_y := maxi(0, floori((guarded.position.y - HALF_STEP) / STEP))
		var last_y := mini(rows - 1, ceili((guarded.end.y - HALF_STEP) / STEP))
		for y in range(first_y, last_y + 1):
			for x in range(first_x, last_x + 1):
				if guarded.has_point(_grid_foot(x, y)):
					blocked[y * columns + x] = 1
	var reachable := PackedByteArray()
	reachable.resize(columns * rows)
	var analysis := {"size": size, "columns": columns, "rows": rows,
		"blockers": blockers, "blocked": blocked, "reachable": reachable, "reachable_count": 0}
	var spawn := _point(template["district_origin"] as Array) + _point(template["player_spawn"] as Array) + FOOT
	var queue := PackedInt32Array()
	if _physical_foot_clear(analysis, spawn):
		for index: int in _near_indices(analysis, spawn, STEP * 2.0):
			if blocked[index] == 0 and _segment_clear(spawn, _index_foot(analysis, index), blockers):
				reachable[index] = 1
				queue.append(index)
	var head := 0
	while head < queue.size():
		var index := queue[head]
		head += 1
		var x := index % columns
		var y := index / columns
		for direction: Vector2i in DIRECTIONS:
			var nx := x + direction.x
			var ny := y + direction.y
			if nx < 0 or nx >= columns or ny < 0 or ny >= rows:
				continue
			var next := ny * columns + nx
			if blocked[next] == 0 and reachable[next] == 0:
				reachable[next] = 1
				queue.append(next)
	analysis["reachable"] = reachable
	analysis["reachable_count"] = queue.size()
	return analysis


func _reachable_stance(analysis: Dictionary, target: Vector2, place_bounds := Rect2()) -> bool:
	var reachable := analysis["reachable"] as PackedByteArray
	for index: int in _near_indices(analysis, target - CENTER_FROM_FOOT, INTERACTION_RADIUS):
		if reachable[index] == 0:
			continue
		var center := _index_foot(analysis, index) + CENTER_FROM_FOOT
		if center.distance_to(target) <= INTERACTION_RADIUS \
				and (place_bounds.size.is_zero_approx() or place_bounds.has_point(center)):
			return true
	return false


func _reachable_exact_foot(analysis: Dictionary, foot: Vector2) -> bool:
	if not _physical_foot_clear(analysis, foot):
		return false
	var reachable := analysis["reachable"] as PackedByteArray
	for index: int in _near_indices(analysis, foot, STEP * 2.0):
		if reachable[index] != 0 and _segment_clear(foot, _index_foot(analysis, index), analysis["blockers"] as Array[Rect2]):
			return true
	return false


func _near_indices(analysis: Dictionary, point: Vector2, radius: float) -> Array[int]:
	var columns := int(analysis["columns"])
	var rows := int(analysis["rows"])
	var result: Array[int] = []
	var first_x := maxi(0, floori((point.x - radius - HALF_STEP) / STEP))
	var last_x := mini(columns - 1, ceili((point.x + radius - HALF_STEP) / STEP))
	var first_y := maxi(0, floori((point.y - radius - HALF_STEP) / STEP))
	var last_y := mini(rows - 1, ceili((point.y + radius - HALF_STEP) / STEP))
	for y in range(first_y, last_y + 1):
		for x in range(first_x, last_x + 1):
			if _grid_foot(x, y).distance_to(point) <= radius:
				result.append(y * columns + x)
	return result


func _physical_foot_clear(analysis: Dictionary, foot: Vector2) -> bool:
	if not _body_inside(foot, analysis["size"] as Vector2):
		return false
	for blocker: Rect2 in analysis["blockers"] as Array[Rect2]:
		if blocker.has_point(foot):
			return false
	return true


func _body_inside(foot: Vector2, size: Vector2) -> bool:
	var origin := foot - FOOT
	return origin.x >= MARGIN.x and origin.y >= MARGIN.y \
		and origin.x + BODY.x <= size.x - MARGIN.x and origin.y + BODY.y <= size.y - MARGIN.y


func _segment_clear(start: Vector2, finish: Vector2, blockers: Array[Rect2]) -> bool:
	# Slab intersection is independent of the runtime's4px movement samples.
	for blocker: Rect2 in blockers:
		var rect := blocker.grow(EPSILON)
		var lower := 0.0
		var upper := 1.0
		var intersects := true
		for axis in 2:
			var delta := finish[axis] - start[axis]
			if absf(delta) <= EPSILON:
				if start[axis] < rect.position[axis] or start[axis] > rect.end[axis]:
					intersects = false
					break
				continue
			var first := (rect.position[axis] - start[axis]) / delta
			var last := (rect.end[axis] - start[axis]) / delta
			lower = maxf(lower, minf(first, last))
			upper = minf(upper, maxf(first, last))
			if lower > upper:
				intersects = false
				break
		if intersects:
			return false
	return true


func _blockers(template: Dictionary) -> Array[Rect2]:
	var result: Array[Rect2] = []
	var landscape := template["continuous_landscape"] as Dictionary
	for feature: Dictionary in landscape["solid_features"] as Array:
		result.append(_rect(feature["rect"] as Array))
	_append_rectangles(result, landscape["water_blockers"] as Array, Vector2.ZERO)
	for collection: Array in [template["region_props"], landscape["landmark_props"], landscape["scenery"]]:
		for prop: Dictionary in collection:
			_append_rectangles(result, prop["blockers"] as Array, _point(prop["position"] as Array))
	return result


func _mount_local_fixture(template: Dictionary, origin: Vector2) -> Dictionary:
	var state := SkeletonGameState.new_hex_game(27)
	state["player_tile"] = "tile.qinghe.mass_grave"
	state["world"]["tiles"]["tile.qinghe.mass_grave"]["visibility"] = "known"
	var before := StateHash.of(state)
	var context := SkeletonMain.encounter_context(state)
	context["template"] = template.duplicate(true)
	context["player_position"] = [origin.x, origin.y]
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var screen := SCREEN.instantiate() as SkeletonEncounterTileScreen
	screen.enter(context)
	viewport.add_child(screen)
	screen.set_process(false)
	return {"screen": screen, "world": state, "world_hash": before}


func _find_visible_plot_gap(template: Dictionary, analysis: Dictionary) -> Dictionary:
	var origin := _point(template["district_origin"] as Array)
	var landscape := template["continuous_landscape"] as Dictionary
	var sprites: Array[Rect2] = []
	for collection: Array in [template["region_props"], landscape["landmark_props"], landscape["scenery"]]:
		for prop: Dictionary in collection:
			sprites.append(Rect2(_point(prop["position"] as Array), _point(prop["size"] as Array)))
	for raw: Array in template["blockers"] as Array:
		var zone := _rect(raw)
		zone.position += origin
		var inner := zone.grow(-STEP)
		for y in range(ceili(inner.position.y / 4.0), floori(inner.end.y / 4.0) + 1):
			for x in range(ceili(inner.position.x / 4.0), floori(inner.end.x / 4.0) + 1):
				var start := Vector2(x * 4.0, y * 4.0)
				for direction: Vector2 in [Vector2.RIGHT, Vector2.DOWN]:
					var finish := start + direction * STEP
					if not zone.has_point(finish) or not _physical_foot_clear(analysis, start) \
							or not _physical_foot_clear(analysis, finish) \
							or not _segment_clear(start, finish, analysis["blockers"] as Array[Rect2]):
						continue
					# The feet cross visible ground between full native sprite bounds.
					# Upper-body overhang is normal in this presentation and is not
					# silently promoted into a second physical body collider.
					if _segment_clear(start, finish, sprites):
						return {"start": start, "finish": finish, "old_zone": zone}
	return {}


func _find_grave_base_probe(template: Dictionary, analysis: Dictionary) -> Dictionary:
	var origin := _point(template["district_origin"] as Array)
	var zones: Array[Rect2] = []
	for raw: Array in template["blockers"] as Array:
		var zone := _rect(raw)
		zone.position += origin
		zones.append(zone)
	for prop: Dictionary in template["continuous_landscape"]["landmark_props"] as Array:
		# Dedicated native Chinese steles distinguish the real grave base from
		# Town lanterns or unrelated rocks. Its actual blocker comes from data.
		if not String(prop["texture"]).ends_with("/grave_markers48.png") \
				or prop["size"] != [48.0, 48.0]:
			continue
		for raw: Array in prop["blockers"] as Array:
			var base := _rect(raw)
			base.position += _point(prop["position"] as Array)
			var in_grave_zone := false
			for zone: Rect2 in zones:
				if zone.has_point(base.get_center()):
					in_grave_zone = true
			if not in_grave_zone:
				continue
			var center := base.get_center()
			for direction: Vector2 in [Vector2.RIGHT, Vector2.LEFT, Vector2.DOWN, Vector2.UP]:
				var half_extent := base.size.x * 0.5 if direction.x != 0.0 else base.size.y * 0.5
				var start := center - direction * (half_extent + 8.0)
				var finish := center + direction * (half_extent + 8.0)
				var before_edge := center - direction * (half_extent + 4.0)
				if _physical_foot_clear(analysis, start) \
						and _segment_clear(start, before_edge, analysis["blockers"] as Array[Rect2]):
					return {"start": start, "finish": finish, "base": base}
	return {}


func _collider_keys(rectangles: Array[Rect2]) -> Array[String]:
	var keys: Array[String] = []
	for rect: Rect2 in rectangles:
		keys.append(JSON.stringify([rect.position.x, rect.position.y, rect.size.x, rect.size.y]))
	keys.sort()
	return keys


func _append_rectangles(target: Array[Rect2], raw: Array, origin: Vector2) -> void:
	for row: Array in raw:
		var rect := _rect(row)
		rect.position += origin
		target.append(rect)


func _exterior_action_targets(template: Dictionary) -> Array[Dictionary]:
	var actors: Dictionary = {}
	for collection: Array in [template["actors"], template["wilderness_actors"]]:
		for actor: Dictionary in collection:
			actors[String(actor["name"])] = actor
	var targets: Array[Dictionary] = []
	for collection: Array in [template["actions"], template["wilderness_actions"]]:
		for action: Dictionary in collection:
			if String(action.get("area_id", "exterior")) != "exterior":
				continue
			var name := String(action.get("actor_name", ""))
			if not name.is_empty():
				var actor := actors[name] as Dictionary
				var index := 0
				for point: Array in actor["patrol"] as Array:
					targets.append({"label": "%s@%s[%d]" % [action["id"], name, index],
						"position": _space_origin(template, actor) + _point(point) + ACTOR_ACTION_OFFSET})
					index += 1
			else:
				targets.append({"label": String(action["id"]),
					"position": _space_origin(template, action) + _point(action["position"] as Array)})
	return targets


func _space_origin(template: Dictionary, entry: Dictionary) -> Vector2:
	return Vector2.ZERO if String(entry.get("space", "district")) == "region" \
		else _point(template["district_origin"] as Array)


func _grid_foot(x: int, y: int) -> Vector2:
	return Vector2(x * STEP + HALF_STEP, y * STEP + HALF_STEP)


func _index_foot(analysis: Dictionary, index: int) -> Vector2:
	var columns := int(analysis["columns"])
	return _grid_foot(index % columns, index / columns)


func _point(raw: Array) -> Vector2:
	return Vector2(float(raw[0]), float(raw[1]))


func _rect(raw: Array) -> Rect2:
	return Rect2(float(raw[0]), float(raw[1]), float(raw[2]), float(raw[3]))
