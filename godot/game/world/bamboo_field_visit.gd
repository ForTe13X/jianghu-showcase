class_name JianghuBambooFieldVisit
extends RefCounted
## Detached Bamboo exploration. Main supplies one command per unpaused 60 Hz
## tick and publishes a snapshot at its existing world/save barriers. A view
## never supplies elapsed time, an accepted position or an NPC pose.

const Source := preload("res://game/world/bamboo_field_source.gd")
const CoreReducer := preload("res://core/reducer.gd")
const SCHEMA_VERSION := 1
const TICKS_PER_SECOND := 60
const WALK_SUBPX_PER_SECOND := 118000
const RUN_SUBPX_PER_SECOND := 194700 # Existing 118 px/s * 1.65.
const DIAGONAL_NUMERATOR := 707107
const DIAGONAL_DENOMINATOR := 1000000
const MAX_ELAPSED_TICKS := 9223372036854775807
const VISIT_KEYS := ["schema_version", "source_id", "source_hash", "elapsed_ticks",
	"player_body_subpx", "facing"]
const FACINGS := ["north", "east", "south", "west"]


static func create(context: Source.Context, entry_id: String) -> Dictionary:
	if not _valid_context(context): return {}
	var body: Array = context.entry_body_subpx(entry_id)
	if not _point(body) or not context.body_is_walkable(body): return {}
	# New source arrivals have no held input. The existing east port faces west;
	# the spawn and the south-facing keeper doorway start facing south.
	return {"schema_version": SCHEMA_VERSION, "source_id": context.source_id(),
		"source_hash": context.source_hash(), "elapsed_ticks": 0,
		"player_body_subpx": body.duplicate(), "facing": "west" if entry_id == "east" else "south"}


static func validate_snapshot(context: Source.Context, visit: Variant) -> bool:
	return _valid_context(context) and visit is Dictionary and _exact(visit, VISIT_KEYS) \
		and typeof(visit["schema_version"]) == TYPE_INT and visit["schema_version"] == SCHEMA_VERSION \
		and typeof(visit["source_id"]) == TYPE_STRING and visit["source_id"] == context.source_id() \
		and typeof(visit["source_hash"]) == TYPE_STRING and visit["source_hash"] == context.source_hash() \
		and typeof(visit["elapsed_ticks"]) == TYPE_INT and visit["elapsed_ticks"] >= 0 \
		and typeof(visit["facing"]) == TYPE_STRING and visit["facing"] in FACINGS \
		and _point(visit["player_body_subpx"]) and context.body_is_walkable(visit["player_body_subpx"])


## A real source arrival keeps the already elapsed patrol clock. Main authorizes
## the door/edge transition; this method admits only named physical entries.
static func reenter(context: Source.Context, visit: Variant, entry_id: String) -> Dictionary:
	if not validate_snapshot(context, visit): return _failed("Bamboo visit snapshot is invalid")
	var body: Array = context.entry_body_subpx(entry_id)
	if not _point(body) or not context.body_is_walkable(body): return _failed("Bamboo source entry is invalid")
	var after: Dictionary = visit.duplicate(true)
	after["player_body_subpx"] = body
	after["facing"] = "west" if entry_id == "east" else "south"
	return _commit_visit(context, visit, after)


## This validates the physical return only. Its caller must first prove the
## terminal occupancy through the owning replay/settlement and inverse mapping;
## calling this function does not authorize a battle result or a world write.
static func with_terminal_body(context: Source.Context, visit: Variant,
		body_subpx: Variant, facing: Variant) -> Dictionary:
	if not validate_snapshot(context, visit): return _failed("Bamboo visit snapshot is invalid")
	if not _point(body_subpx) or typeof(facing) != TYPE_STRING or facing not in FACINGS \
			or not context.body_is_walkable(body_subpx): return _failed("Bamboo terminal body is invalid")
	var after: Dictionary = visit.duplicate(true)
	after["player_body_subpx"] = body_subpx.duplicate()
	after["facing"] = facing
	return _commit_visit(context, visit, after)


static func step(context: Source.Context, visit: Variant, command: Variant) -> Dictionary:
	if not validate_snapshot(context, visit): return _failed("Bamboo visit snapshot is invalid")
	if not _valid_command(command): return _failed("Bamboo command requires only integer move and boolean run")
	var ticks: int = visit["elapsed_ticks"]
	if ticks == MAX_ELAPSED_TICKS: return _failed("Bamboo elapsed tick limit reached")
	var move: Array = command["move"]
	var before: Array = visit["player_body_subpx"]
	var speed := RUN_SUBPX_PER_SECOND if command["run"] else WALK_SUBPX_PER_SECOND
	var component := _tick_component(speed, ticks, move[0] != 0 and move[1] != 0)
	var bounds: Array = context.player_body_bounds_subpx()
	var proposed := [clampi(before[0] + move[0] * component, bounds[0], bounds[2]),
		clampi(before[1] + move[1] * component, bounds[1], bounds[3])]
	var accepted: Array = before.duplicate()
	# At most 3.245 px per tick (below the old 4 px subdivision). The source's
	# continuous segment check additionally prevents crossing a thin base/rail.
	if proposed != before and context.segment_is_clear(before, proposed): accepted = proposed
	var after: Dictionary = visit.duplicate(true)
	after["elapsed_ticks"] = ticks + 1
	after["player_body_subpx"] = accepted
	after["facing"] = _facing(accepted[0] - before[0], accepted[1] - before[1], visit["facing"])
	return _commit_visit(context, visit, after)


static func project(context: Source.Context, visit: Variant) -> Dictionary:
	if not validate_snapshot(context, visit): return {}
	var actors := {}
	var ticks: int = visit["elapsed_ticks"]
	var definitions: Dictionary = context.actor_definitions()
	var ids: Array = definitions.keys()
	ids.sort()
	for id: String in ids:
		var definition: Dictionary = definitions[id]
		var body := _patrol_body(definition, ticks)
		var previous := _patrol_body(definition, maxi(0, ticks - 1))
		actors[id] = {"body_subpx": body,
			"facing": _facing(body[0] - previous[0], body[1] - previous[1], "south")}
	return {"player": {"body_subpx": (visit["player_body_subpx"] as Array).duplicate(),
		"facing": visit["facing"]}, "actors": actors}


## Each uninterrupted command has <1 subpixel cumulative rounding error. The
## phase uses accepted exploration ticks only; pauses do not accumulate debt.
## The diagonal rational is an explicit approximation of 1/sqrt(2), not a float.
@warning_ignore("integer_division")
static func _tick_component(speed: int, ticks: int, diagonal: bool) -> int:
	var numerator := speed * (DIAGONAL_NUMERATOR if diagonal else 1)
	var denominator := TICKS_PER_SECOND * (DIAGONAL_DENOMINATOR if diagonal else 1)
	var whole: int = numerator / denominator
	var remainder: int = numerator % denominator
	var phase: int = ticks % denominator
	return whole + ((phase + 1) * remainder) / denominator - (phase * remainder) / denominator


## Authored patrols close from their final point back to their first. Segment
## lengths are floor(sqrt(dx^2+dy^2)) millipixels and interpolation truncates
## signed components toward zero. Endpoints remain exact source points.
@warning_ignore("integer_division")
static func _patrol_body(definition: Dictionary, ticks: int) -> Array:
	var path: Array = definition["patrol_body_subpx"]
	if path.size() < 2 or definition["speed_subpx_per_second"] == 0:
		return (path[0] as Array).duplicate()
	var lengths: Array[int] = []
	var total := 0
	for index in path.size():
		var next: int = (index + 1) % path.size()
		var dx: int = path[next][0] - path[index][0]
		var dy: int = path[next][1] - path[index][1]
		var length := _integer_sqrt(dx * dx + dy * dy)
		lengths.append(length)
		total += length
	if total == 0: return (path[0] as Array).duplicate()
	var speed: int = definition["speed_subpx_per_second"]
	var distance: int = _add_mod(_multiply_mod(ticks / TICKS_PER_SECOND, speed, total),
		((ticks % TICKS_PER_SECOND) * speed / TICKS_PER_SECOND) % total, total)
	for index in path.size():
		var length: int = lengths[index]
		if length == 0: continue
		if distance >= length:
			distance -= length
			continue
		var next: int = (index + 1) % path.size()
		return [path[index][0] + (path[next][0] - path[index][0]) * distance / length,
			path[index][1] + (path[next][1] - path[index][1]) * distance / length]
	return (path[0] as Array).duplicate()


## Binary modular multiplication avoids tick*speed overflow even at int64 max.
@warning_ignore("integer_division")
static func _multiply_mod(value: int, multiplier: int, modulus: int) -> int:
	var result := 0
	var addend: int = value % modulus
	while multiplier > 0:
		if multiplier % 2 == 1: result = _add_mod(result, addend, modulus)
		multiplier = multiplier / 2
		if multiplier > 0: addend = _add_mod(addend, addend, modulus)
	return result


static func _add_mod(left: int, right: int, modulus: int) -> int:
	return left - (modulus - right) if left >= modulus - right else left + right


@warning_ignore("integer_division")
static func _integer_sqrt(value: int) -> int:
	if value <= 0: return 0
	var low := 1
	var high := mini(value, 3037000499)
	var result := 0
	while low <= high:
		var middle: int = low + (high - low) / 2
		if middle <= value / middle:
			result = middle
			low = middle + 1
		else:
			high = middle - 1
	return result


static func _facing(dx: int, dy: int, previous: String) -> String:
	if dx == 0 and dy == 0: return previous
	if absi(dx) > absi(dy): return "east" if dx > 0 else "west"
	return "south" if dy > 0 else "north"


static func _valid_context(context: Source.Context) -> bool:
	return context != null and context.is_valid()


static func _commit_visit(context: Source.Context, before: Dictionary, after: Dictionary) -> Dictionary:
	var reduced: Variant = CoreReducer.apply_with_dictionary_transitions({"visit": before}, [], [
		{"target_path": "", "key": "visit", "expected": before, "value": after}])
	if not reduced is Dictionary or not validate_snapshot(context, reduced["visit"]):
		return _failed("Bamboo visit reducer rejected the accepted transition")
	return {"ok": true, "visit": reduced["visit"], "diagnostic": ""}


static func _valid_command(command: Variant) -> bool:
	if not command is Dictionary or not _exact(command, ["move", "run"]) \
			or typeof(command["run"]) != TYPE_BOOL or not _point(command["move"]): return false
	for component: int in command["move"]:
		if component < -1 or component > 1: return false
	return true


static func _point(value: Variant) -> bool:
	return value is Array and value.size() == 2 \
		and typeof(value[0]) == TYPE_INT and typeof(value[1]) == TYPE_INT


static func _exact(value: Dictionary, keys: Array) -> bool:
	if value.size() != keys.size(): return false
	for key: Variant in keys:
		if not value.has(key): return false
	return true


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "visit": {}, "diagnostic": diagnostic}
