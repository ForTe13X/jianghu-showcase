class_name BambooFieldSource
extends RefCounted
## Canonical Bamboo exterior physical source, compiled once per visit lifecycle.
## This is point-foot exploration geometry, not a combat grid or character build.
## Rectangles quantize outwards to millipixels; body/patrol points must already
## be exactly representable. Segment clipping is integer and half-open, matching
## Rect2.has_point without sampling past thin posts, trunks or bridge rails.

const Catalog := preload("res://labs/skeleton_lab/encounter_tile_catalog.gd")
const Layout := preload("res://labs/skeleton_lab/presentation/bamboo_road_layout.gd")
const Hash := preload("res://core/state_hash.gd")
const SUBPIXELS := 1000
const SOURCE_ID := "qinghe.bamboo_road.field_source.v1"
const TILE_ID := "tile.qinghe.bamboo_road"
const EAST_PORT_ID := "edge.qinghe.bamboo_road.east_fields"
const ACTOR_NAMES := {"herbalist": "采药人", "scout": "林间哨探", "raider": "巡林劫匪"}


class Context extends RefCounted:
	var _data: Dictionary = {}
	var _hash := ""
	var _compiled := false

	func is_valid() -> bool:
		return _compiled

	func source_id() -> String:
		return String(_data.get("source_id", ""))

	func source_hash() -> String:
		return _hash

	func geometry_id() -> String:
		return String(_data.get("geometry_id", ""))

	func world_size_subpx() -> Vector2i:
		var size: Array = _data.get("world_size_subpx", [0, 0])
		return Vector2i(size[0], size[1])

	func player_foot_offset_subpx() -> Vector2i:
		var offset: Array = _data.get("player_foot_offset_subpx", [0, 0])
		return Vector2i(offset[0], offset[1])

	## Inclusive body-origin bounds, allowing the real edge port to be attained.
	func player_body_bounds_subpx() -> Array:
		return (_data.get("player_body_bounds_subpx", []) as Array).duplicate()

	func actor_definitions() -> Dictionary:
		return (_data.get("actors", {}) as Dictionary).duplicate(true)

	func entry_body_subpx(entry_id: String) -> Array:
		var entries: Dictionary = _data.get("entries", {})
		return (entries.get(entry_id, []) as Array).duplicate()

	func collision_rectangles_subpx() -> Array:
		return (_data.get("collision_rectangles_subpx", []) as Array).duplicate(true)

	## source_hash is StateHash of this snapshot with that one field omitted.
	func snapshot() -> Dictionary:
		if not _compiled:
			return {}
		var result := _data.duplicate(true)
		result["source_hash"] = _hash
		return result

	func body_is_walkable(body_subpx: Array, actor_id: String = "player") -> bool:
		if not _compiled or not BambooFieldSource._integer_point(body_subpx):
			return false
		var offset := _offset(actor_id)
		if offset.is_empty():
			return false
		var world: Array = _data["world_size_subpx"]
		if actor_id == "player":
			var bounds: Array = _data["player_body_bounds_subpx"]
			if body_subpx[0] < bounds[0] or body_subpx[1] < bounds[1] \
					or body_subpx[0] > bounds[2] or body_subpx[1] > bounds[3]:
				return false
		else:
			# Source NPC patrols use body origins inside the world, not the
			# player's 24x36 clamp. Do not invent a larger NPC collision hull.
			if body_subpx[0] < 0 or body_subpx[1] < 0 \
					or body_subpx[0] >= world[0] or body_subpx[1] >= world[1]:
				return false
		var foot: Array = [body_subpx[0] + offset[0], body_subpx[1] + offset[1]]
		var margin: Array = _data["edge_margin_subpx"] if actor_id == "player" else [0, 0]
		if foot[0] < margin[0] or foot[1] < margin[1] \
				or foot[0] >= world[0] - margin[0] or foot[1] >= world[1] - margin[1]:
			return false
		for rect: Array in _data["collision_rectangles_subpx"]:
			if foot[0] >= rect[0] and foot[1] >= rect[1] \
					and foot[0] < rect[0] + rect[2] and foot[1] < rect[1] + rect[3]:
				return false
		return true

	func segment_is_clear(from_body_subpx: Array, to_body_subpx: Array,
			actor_id: String = "player") -> bool:
		if not body_is_walkable(from_body_subpx, actor_id) \
				or not body_is_walkable(to_body_subpx, actor_id):
			return false
		var offset := _offset(actor_id)
		var first: Array = [from_body_subpx[0] + offset[0], from_body_subpx[1] + offset[1]]
		var last: Array = [to_body_subpx[0] + offset[0], to_body_subpx[1] + offset[1]]
		# Bounds are convex; admitted endpoints keep the whole segment inside.
		for rect: Array in _data["collision_rectangles_subpx"]:
			if BambooFieldSource._segment_hits_rectangle(first, last, rect):
				return false
		return true

	func _offset(actor_id: String) -> Array:
		if actor_id == "player":
			return _data["player_foot_offset_subpx"]
		var actors: Dictionary = _data["actors"]
		return actors[actor_id]["foot_offset_subpx"] if actors.has(actor_id) else []


static func compile() -> Context:
	# Load the canonical public source independently. A view record, external
	# template or a source ID alone cannot admit geometry into this context.
	var template := Catalog.template_for(TILE_ID)
	if not Catalog.is_valid_template(template) or not Layout.matches_template(template):
		return null
	var world := _point_subpx(template["world_size"])
	var origin := _point_subpx(template["district_origin"])
	var player_size := _vector_subpx(Catalog.LOCAL_PLAYER_SIZE)
	var player_foot := _vector_subpx(Catalog.LOCAL_PLAYER_FOOT_OFFSET)
	var actor_foot := _vector_subpx(Catalog.LOCAL_ACTOR_FOOT_OFFSET)
	var margin := _vector_subpx(Catalog.LOCAL_EDGE_MARGIN)
	if world.is_empty() or origin.is_empty():
		return null
	var actors := _actors(template, origin, actor_foot)
	var port := Catalog.edge_port_for(template, EAST_PORT_ID)
	if actors.size() != ACTOR_NAMES.size() or port.is_empty():
		return null
	var spawn := _point_subpx(template["player_spawn"])
	spawn = [spawn[0] + origin[0], spawn[1] + origin[1]]
	var entries := {"spawn": spawn, "east": _point_subpx(port["entry_position"]),
		"keeper_return": _point_subpx(template["interiors"]["keeper_hut"]["return_position"])}
	var rectangles := _rectangles(template)
	if rectangles.is_empty():
		return null
	var data := {"schema_version": 1, "source_id": SOURCE_ID, "source_tile_id": TILE_ID,
		"source_template_id": template["id"], "geometry_id": Layout.GEOMETRY_ID,
		"subpixels_per_pixel": SUBPIXELS, "legal_actor_height": 0,
		"collision_policy": "continuous_exterior_half_open_point_feet_outward_millipixel_v1",
		"world_size_subpx": world, "player_size_subpx": player_size,
		"player_foot_offset_subpx": player_foot, "actor_size_subpx": [32000, 48000],
		"edge_margin_subpx": margin,
		"player_body_bounds_subpx": [margin[0], margin[1],
			world[0] - margin[0] - player_size[0], world[1] - margin[1] - player_size[1]],
		"entries": entries, "actors": actors, "collision_rectangles_subpx": rectangles}
	var fingerprint := Hash.of(data)
	if fingerprint.is_empty():
		return null
	var result := Context.new()
	result._data = data.duplicate(true)
	result._hash = fingerprint
	result._compiled = true
	for entry: String in entries:
		if not result.body_is_walkable(entries[entry]):
			return null
	# Validate every complete closed patrol continuously, including the last
	# segment back to its first point, before accepting the integer source.
	for actor_id: String in actors:
		var patrol: Array = actors[actor_id]["patrol_body_subpx"]
		for index in patrol.size():
			if not result.segment_is_clear(patrol[index], patrol[(index + 1) % patrol.size()], actor_id):
				return null
	_freeze(result._data)
	return result


static func _actors(template: Dictionary, origin: Array, foot: Array) -> Dictionary:
	var source: Array = (template["actors"] as Array).duplicate(true)
	source.append_array(template["wilderness_actors"] as Array)
	var result: Dictionary = {}
	for actor: Dictionary in source:
		var stable_id := ""
		for actor_id: String in ACTOR_NAMES:
			if actor["name"] == ACTOR_NAMES[actor_id]:
				stable_id = actor_id
		if stable_id.is_empty() or result.has(stable_id):
			return {}
		var expected_role := "neutral" if stable_id == "herbalist" else "hostile"
		if actor["role"] != expected_role:
			return {}
		var patrol: Array = []
		for point: Array in actor["patrol"]:
			var body := _point_subpx(point)
			if body.is_empty():
				return {}
			if actor.get("space", "district") == "district":
				body = [body[0] + origin[0], body[1] + origin[1]]
			patrol.append(body)
		var speed := _number_subpx(actor["speed"])
		if speed < 0:
			return {}
		result[stable_id] = {"source_name": actor["name"], "role": expected_role,
			"speed_subpx_per_second": speed, "patrol_body_subpx": patrol,
			"foot_offset_subpx": foot.duplicate()}
	return result


static func _rectangles(template: Dictionary) -> Array:
	# Once continuous_landscape exists, Screen._build_exterior does not install
	# template.blockers, region_blockers or extra_districts. Never revive them.
	var landscape: Dictionary = template["continuous_landscape"]
	var result: Array = []
	for feature: Dictionary in landscape["solid_features"]:
		result.append(_rectangle_subpx(feature["rect"], [0, 0]))
	for rect: Array in landscape["water_blockers"]:
		result.append(_rectangle_subpx(rect, [0, 0]))
	for collection: Array in [template["region_props"], landscape["scenery"], landscape["landmark_props"]]:
		for prop: Dictionary in collection:
			for rect: Array in prop["blockers"]:
				result.append(_rectangle_subpx(rect, prop["position"]))
	return result


static func _rectangle_subpx(rect: Array, origin: Array) -> Array:
	# Outward rounding applies to the global endpoints, not separately rounded
	# sizes/origins; it cannot lose a fractional sliver of a physical obstacle.
	var left := floori((float(origin[0]) + float(rect[0])) * SUBPIXELS)
	var top := floori((float(origin[1]) + float(rect[1])) * SUBPIXELS)
	var right := ceili((float(origin[0]) + float(rect[0]) + float(rect[2])) * SUBPIXELS)
	var bottom := ceili((float(origin[1]) + float(rect[1]) + float(rect[3])) * SUBPIXELS)
	return [left, top, right - left, bottom - top]


static func _vector_subpx(value: Vector2) -> Array:
	return _point_subpx([value.x, value.y])


static func _point_subpx(value: Array) -> Array:
	if value.size() != 2:
		return []
	var x := _number_subpx(value[0])
	var y := _number_subpx(value[1])
	return [x, y] if x >= 0 and y >= 0 else []


static func _number_subpx(value: Variant) -> int:
	if not (value is int or value is float) or not is_finite(float(value)):
		return -1
	var scaled := float(value) * SUBPIXELS
	return int(scaled) if scaled >= 0.0 and scaled == floorf(scaled) else -1


static func _integer_point(value: Array) -> bool:
	return value.size() == 2 and typeof(value[0]) == TYPE_INT and typeof(value[1]) == TYPE_INT


static func _segment_hits_rectangle(first: Array, last: Array, rect: Array) -> bool:
	# Clip t in [0,1] against [left,right) x [top,bottom). Rational bounds and
	# explicit inclusivity distinguish touching an excluded edge from entering.
	# Admitted world coordinates bound all cross-products below 10^13 (int64).
	var low_n := 0
	var low_d := 1
	var low_closed := true
	var high_n := 1
	var high_d := 1
	var high_closed := true
	for axis in 2:
		var start: int = first[axis]
		var delta: int = last[axis] - start
		var lower: int = rect[axis]
		var upper: int = lower + rect[axis + 2]
		if delta == 0:
			if start < lower or start >= upper:
				return false
			continue
		var denominator := absi(delta)
		var enter_n := lower - start if delta > 0 else start - upper
		var leave_n := upper - start if delta > 0 else start - lower
		var enter_closed := delta > 0
		var leave_closed := delta < 0
		var low_compare := enter_n * low_d - low_n * denominator
		if low_compare > 0:
			low_n = enter_n
			low_d = denominator
			low_closed = enter_closed
		elif low_compare == 0:
			low_closed = low_closed and enter_closed
		var high_compare := leave_n * high_d - high_n * denominator
		if high_compare < 0:
			high_n = leave_n
			high_d = denominator
			high_closed = leave_closed
		elif high_compare == 0:
			high_closed = high_closed and leave_closed
		var separation := low_n * high_d - high_n * low_d
		if separation > 0 or (separation == 0 and not (low_closed and high_closed)):
			return false
	return true


static func _freeze(value: Variant) -> void:
	if value is Dictionary:
		for child: Variant in value.values():
			_freeze(child)
		value.make_read_only()
	elif value is Array:
		for child: Variant in value:
			_freeze(child)
		value.make_read_only()
