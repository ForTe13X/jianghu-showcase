class_name SkeletonWorldTileGenerator
extends RefCounted
## Deterministic presentation generator for world-cell dive previews.
##
## It owns no ids, authority, save fields, simulation time, or RNG cursor. Neighboring
## previews share global coordinates, so roads, rivers, and vegetation continue across
## atomic-cell boundaries while authored content can replace any cell later.

const WORLD_SIZE := Vector2i(77, 62)
const LOCAL_SIZE := Vector2i(76, 26)
const BAMBOO_WORLD_CELL := Vector2i(44, 21)
const PROFILE_KEYS: PackedStringArray = [
	"biome", "building_count", "building_style", "cell", "environment",
	"moisture_band", "npc_roles", "relief_band", "signature",
]
const CELL_KEYS: PackedStringArray = ["npc_role", "object", "shade", "terrain"]
const NPC_ROLES: PackedStringArray = ["traveler", "woodcutter", "herbalist", "porter", "guard"]


static func profile(cell: Vector2i) -> Dictionary:
	if not _valid_world_cell(cell):
		return {}
	var signature := _hash(cell.x, cell.y, 1136)
	# This authored site has a known encounter biome; retain the generated
	# signature and continuous local coordinates while matching its forest read.
	var biome := "forest" if cell == BAMBOO_WORLD_CELL else _biome(cell)
	var style := "none"
	if biome == "plain" or biome == "riverland":
		style = "courtyard"
	elif biome == "forest" or biome == "wetland":
		style = "timber"
	elif biome == "highland" or biome == "mountain":
		style = "stone"
	elif biome == "steppe" or biome == "desert":
		style = "camp"
	var building_count := 0 if biome in ["sea", "lake", "mountain"] else 1 + signature % 5
	var roles: Array = []
	if building_count > 0:
		for index in 1 + signature % 3:
			roles.append(NPC_ROLES[(signature / 17 + index) % NPC_ROLES.size()])
	var environment: Array = _environment_for(biome)
	return {
		"biome": biome,
		"building_count": building_count,
		"building_style": style,
		"cell": cell,
		"environment": environment,
		"moisture_band": _moisture_band(cell),
		"npc_roles": roles,
		"relief_band": _relief_band(cell),
		"signature": signature,
	}


static func local_cell(world_cell: Vector2i, local: Vector2i, tile_profile: Dictionary = {}) -> Dictionary:
	if not _valid_world_cell(world_cell) or local.x < 0 or local.y < 0 \
			or local.x >= LOCAL_SIZE.x or local.y >= LOCAL_SIZE.y:
		return {}
	if tile_profile.is_empty():
		tile_profile = profile(world_cell)
	var gx := world_cell.x * LOCAL_SIZE.x + local.x
	var gy := world_cell.y * LOCAL_SIZE.y + local.y
	var terrain := String(tile_profile["biome"])
	var river_phase := _positive_mod(gy + _triangle_wave(gx / 3, 41), 173)
	var road_phase := _positive_mod(gy - _triangle_wave(gx / 5, 29), LOCAL_SIZE.y)
	if river_phase <= 2 or river_phase >= 171:
		terrain = "water"
	elif road_phase <= 1 or road_phase >= LOCAL_SIZE.y - 1:
		terrain = "road"

	var object_key := "none"
	var signature := int(tile_profile["signature"])
	var hub := Vector2i(12 + signature % 52, 7 + (signature / 53) % 12)
	var hub_delta := local - hub
	var building_count := int(tile_profile["building_count"])
	if building_count > 0 and absi(hub_delta.x) <= 2 + building_count \
			and absi(hub_delta.y) <= 2 and (local.x + local.y) % 3 != 0:
		object_key = "building"
	elif terrain != "water":
		var detail_hash := _hash(gx, gy, 220913)
		if detail_hash % 31 == 0:
			object_key = "tree" if String(tile_profile["biome"]) in ["forest", "wetland", "riverland"] else "rock"
		elif detail_hash % 79 == 0:
			object_key = "shrine"

	var npc_role := "none"
	if terrain != "water" and object_key != "building":
		var npc_hash := _hash(gx, gy, 625960)
		if npc_hash % 347 == 0 or (hub_delta.length_squared() < 45 and npc_hash % 97 == 0):
			npc_role = NPC_ROLES[npc_hash % NPC_ROLES.size()]
	return {
		"npc_role": npc_role,
		"object": object_key,
		"shade": _hash(gx, gy, 73) % 7 - 3,
		"terrain": terrain,
	}


static func global_to_parts(global_cell: Vector2i) -> Dictionary:
	var world := Vector2i(_floor_div(global_cell.x, LOCAL_SIZE.x),
		_floor_div(global_cell.y, LOCAL_SIZE.y))
	var local := Vector2i(_positive_mod(global_cell.x, LOCAL_SIZE.x),
		_positive_mod(global_cell.y, LOCAL_SIZE.y))
	return {"world": world, "local": local}


static func _biome(cell: Vector2i) -> String:
	if cell.x >= 69 and (cell.y < 8 or cell.y > 31):
		return "sea"
	if cell.x < 23 and cell.y > 16:
		return "highland"
	if cell.x < 18 and cell.y <= 16:
		return "desert"
	if cell.y < 8:
		return "steppe"
	if cell.y > 31 and cell.x > 31:
		return "wetland"
	if cell.x > 58:
		return "riverland"
	if cell.x < 34:
		return "mountain"
	return "forest" if _hash(cell.x, cell.y, 19) % 4 == 0 else "plain"


static func _environment_for(biome: String) -> Array:
	match biome:
		"sea", "lake": return ["shoal", "reed", "driftwood"]
		"mountain", "highland": return ["ridge", "boulder", "scrub"]
		"forest": return ["bamboo", "pine", "stream"]
		"wetland", "riverland": return ["willow", "reed", "pond"]
		"desert", "steppe": return ["dune", "dry_grass", "rock"]
		_: return ["field", "grove", "ditch"]


static func _relief_band(cell: Vector2i) -> int:
	return clampi(4 - cell.x / 17 + _hash(cell.x, cell.y, 5) % 3, 0, 6)


static func _moisture_band(cell: Vector2i) -> int:
	return clampi(cell.x / 14 + cell.y / 18 + _hash(cell.x, cell.y, 7) % 2, 0, 7)


static func _valid_world_cell(cell: Vector2i) -> bool:
	return cell.x >= 0 and cell.y >= 0 and cell.x < WORLD_SIZE.x and cell.y < WORLD_SIZE.y


static func _triangle_wave(value: int, period: int) -> int:
	var phase := _positive_mod(value, period)
	return phase if phase <= period / 2 else period - phase


static func _floor_div(value: int, divisor: int) -> int:
	return floori(float(value) / float(divisor))


static func _positive_mod(value: int, divisor: int) -> int:
	return ((value % divisor) + divisor) % divisor


static func _hash(x: int, y: int, salt: int) -> int:
	var n := x * 374761393 + y * 668265263 + salt * 69069
	n = (n ^ (n >> 13)) * 1274126177
	return absi(n ^ (n >> 16))
