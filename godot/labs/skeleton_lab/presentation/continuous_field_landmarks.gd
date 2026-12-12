class_name SkeletonContinuousFieldLandmarks
extends RefCounted
## Expanded-map natural zones are placement bounds, never blanket colliders.
## Each admitted native sprite owns only its small visible base. No RNG stream,
## source action, canonical terrain fact or scene callback enters this builder.

const ART := "res://labs/skeleton_lab/assets/qinghe_town_v3/"
const OUTCROP := "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/mossy_outcrop_128x112.png"
const GRAVE_MARKERS := "res://labs/skeleton_lab/assets/field_landmarks_v1/grave_markers48.png"
const PLAYER_FOOT := Vector2(12, 33)
const MAX_COORDINATE := 1048576.0
const MODULUS := 2147483647


static func build(feature: Dictionary, routes: Array, patrols: Array) -> Array:
	if not _valid_feature(feature) or not _valid_corridors(routes) or not _valid_corridors(patrols):
		return []
	var kind := String(feature["kind"])
	var values := feature["rect"] as Array
	var zone := Rect2(float(values[0]), float(values[1]), float(values[2]), float(values[3]))
	var spec := _native_spec(kind)
	var size := spec["size"] as Vector2
	var foot := spec["foot"] as Vector2
	var base := spec["base"] as Rect2
	var relative_base := Rect2(base.position - foot, base.size)
	# Feet and the entire collider fit in the placement zone. Full native art can
	# overhang its zone, but it must not start outside the practical map origin.
	var first := zone.position - relative_base.position
	first = Vector2(maxf(first.x, foot.x), maxf(first.y, foot.y))
	var last := zone.end - relative_base.end
	if last.x <= first.x or last.y <= first.y or zone.get_area() < float(spec["area_per_object"]) * 0.35:
		return []
	var count := clampi(ceili(zone.get_area() / float(spec["area_per_object"])), 1, int(spec["maximum"]))
	var seed := int(zone.position.x) * 17 + int(zone.position.y) * 71 \
		+ int(zone.size.x) * 197 + int(zone.size.y) * 277 + int(spec["salt"])
	var radius := base.size.length() * 0.5
	var result: Array = []
	var centers: Array[Vector2] = []
	# Bounded rejection sampling gives unequal gaps and soft edges. A guarded or
	# narrow zone may produce fewer objects, including none; no count is forced.
	for index in mini(320, count * 32):
		var hx := _coordinate_hash(seed, index * 2 + 1)
		var hy := _coordinate_hash(seed, index * 2 + 2)
		var unit := Vector2(float(hx) / MODULUS, float(hy) / MODULUS)
		var ellipse := (unit - Vector2(0.5, 0.5)) * 2.0
		if ellipse.length_squared() > 1.0:
			continue
		var anchor := (first + (last - first) * unit).round()
		var native_foot := foot
		var native_base := base
		if kind == "grave":
			# The original sheet keeps each stone's own placement inside its48px
			# cell. Calibrate feet; never shift/crop/rescale production pixels.
			native_foot = _grave_foot(hx % 4)
			native_base = Rect2(native_foot - Vector2(8, 8), Vector2(16, 10))
		var origin := anchor - native_foot
		var physical := Rect2(origin + native_base.position, native_base.size)
		if origin.x < 0.0 or origin.y < 0.0 or not zone.encloses(physical):
			continue
		var center := physical.get_center()
		if _on_corridor(center, routes, radius + 4.0) \
				or _on_corridor(center - PLAYER_FOOT, routes, radius + 4.0) \
				or _on_corridor(center, patrols, radius + 64.0):
			continue
		var spaced := true
		for other: Vector2 in centers:
			if center.distance_to(other) < float(spec["spacing"]):
				spaced = false
				break
		if not spaced:
			continue
		var prop := {"texture": String(spec["texture"]), "position": [origin.x, origin.y],
			"size": [size.x, size.y], "feet_anchor": [native_foot.x, native_foot.y],
			"blockers": [[native_base.position.x, native_base.position.y, native_base.size.x, native_base.size.y]]}
		if kind == "orchard":
			prop["source_rect"] = [hx % 5 * 64, 0, 64, 80]
		elif kind == "bamboo":
			prop["source_rect"] = [0, 128, 48, 64]
		elif kind == "grave":
			# Dedicated native Chinese steles, admitted by the asset owner before
			# this expanded-map consumer is frozen. No Town lantern substitution.
			var variant := hx % 4
			prop["source_rect"] = [variant % 2 * 48, variant / 2 * 48, 48, 48]
		result.append(prop)
		centers.append(center)
		if result.size() >= count:
			break
	return result


static func _grave_foot(variant: int) -> Vector2:
	var feet: Array[Vector2] = [Vector2(27, 42), Vector2(18, 42), Vector2(27, 30), Vector2(18, 29)]
	return feet[variant]


static func _native_spec(kind: String) -> Dictionary:
	match kind:
		"orchard":
			return {"texture": ART + "trees_64x80.png", "size": Vector2(64, 80),
				"foot": Vector2(32, 70), "base": Rect2(22, 62, 20, 14),
				"area_per_object": 7000.0, "maximum": 14, "spacing": 62.0, "salt": 79}
		"bamboo":
			return {"texture": ART + "decor_48x64.png", "size": Vector2(48, 64),
				"foot": Vector2(24, 60), "base": Rect2(19, 54, 10, 10),
				"area_per_object": 4400.0, "maximum": 18, "spacing": 42.0, "salt": 197}
		"grave":
			return {"texture": GRAVE_MARKERS, "size": Vector2(48, 48),
				"foot": Vector2(24, 42), "base": Rect2(16, 34, 16, 10),
				"area_per_object": 4000.0, "maximum": 15, "spacing": 56.0, "salt": 277}
		"cliff":
			# No admitted32px small rock exists. Do not substitute a stone lantern
			# or shrink this128px original to populate a narrow placement zone.
			return {"texture": OUTCROP, "size": Vector2(128, 112),
				"foot": Vector2(64, 94), "base": Rect2(16, 76, 96, 32),
				"area_per_object": 18000.0, "maximum": 3, "spacing": 144.0, "salt": 313}
	return {}


static func _valid_feature(feature: Dictionary) -> bool:
	if not feature.get("kind") is String or String(feature["kind"]) not in ["orchard", "bamboo", "grave", "cliff"] \
			or not feature.get("rect") is Array:
		return false
	var values := feature["rect"] as Array
	if values.size() != 4:
		return false
	for value: Variant in values:
		if not (value is int or value is float) or not is_finite(float(value)) or absf(float(value)) > MAX_COORDINATE:
			return false
	return float(values[2]) > 0.0 and float(values[3]) > 0.0


static func _valid_corridors(corridors: Array) -> bool:
	for corridor_v: Variant in corridors:
		if not corridor_v is Dictionary:
			return false
		var corridor := corridor_v as Dictionary
		var width_v: Variant = corridor.get("half_width")
		if not (width_v is int or width_v is float) or not is_finite(float(width_v)) or float(width_v) < 0.0 \
				or not corridor.get("points") is Array or (corridor["points"] as Array).is_empty():
			return false
		for point_v: Variant in corridor["points"] as Array:
			if not point_v is Vector2:
				return false
			var point := point_v as Vector2
			if not point.is_finite() or absf(point.x) > MAX_COORDINATE or absf(point.y) > MAX_COORDINATE:
				return false
	return true


static func _on_corridor(point: Vector2, corridors: Array, clearance: float) -> bool:
	# The existing polyline query skips zero-length segments. Retain a stationary
	# NPC's single/repeated waypoint as a real exclusion circle as well.
	for corridor_v: Variant in corridors:
		var corridor := corridor_v as Dictionary
		var first := (corridor["points"] as Array)[0] as Vector2
		if point.distance_to(first) <= float(corridor["half_width"]) + clearance:
			return true
	return SkeletonEncounterRoutePainter.point_on_route(point, corridors, clearance)


static func _coordinate_hash(seed: int, salt: int) -> int:
	var value := posmod(seed * 374761393 + salt * 668265263, MODULUS)
	value = posmod((value ^ (value >> 13)) * 1274126177, MODULUS)
	return value ^ (value >> 16)
