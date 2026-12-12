class_name QingheTownLifeCatalog
extends RefCounted
## Authored civil-life content and detached routing over an explicit source DTO.
## No screen, SceneTree, resource, clock, state writer or random dependency.

const GEOMETRY_SOURCE_ID := "qinghe.town.life_geometry.v1"
const RESIDENCE := "qinghe.south_residence"
const TEAHOUSE := "qinghe.east_teahouse"
const CLINIC := "qinghe.huichun_clinic"
const SIX_DOORS := "qinghe.six_doors"
const INN := "qinghe.sihai_inn"
const CLOTH := "qinghe.yunshang_cloth"
const POST := "qinghe.post_station"
const INITIAL_MINUTE := 480
const ROUTE_CACHE_LIMIT := 64
const NPC_IDS := ["npc.qinghe.a_he", "npc.qinghe.lin_wan",
	"npc.qinghe.lu_qing", "npc.qinghe.shen_shuoshu"]
## Existing four-person content remains the schema1 default and frozen source.
const EXPANDED_NPC_IDS := ["npc.qinghe.a_he", "npc.qinghe.lin_wan",
	"npc.qinghe.lu_qing", "npc.qinghe.shen_shuoshu", "npc.qinghe.liu_yunniang",
	"npc.qinghe.liang_sihai", "npc.qinghe.song_sao", "npc.qinghe.zhao_yicheng"]
const ANCHORS := {
	"home_a_he": {"id": "home_a_he", "site_id": RESIDENCE, "floor_id": "floor_1", "cell": [11, 96], "capacity": 1},
	"home_lin_wan": {"id": "home_lin_wan", "site_id": RESIDENCE, "floor_id": "floor_1", "cell": [16, 96], "capacity": 1},
	"home_lu_qing": {"id": "home_lu_qing", "site_id": RESIDENCE, "floor_id": "floor_1", "cell": [11, 101], "capacity": 1},
	"home_shen_shuoshu": {"id": "home_shen_shuoshu", "site_id": RESIDENCE, "floor_id": "floor_1", "cell": [16, 101], "capacity": 1},
	"work_a_he": {"id": "work_a_he", "site_id": TEAHOUSE, "floor_id": "floor_1", "cell": [49, 10], "capacity": 1},
	"cook_a_he": {"id": "cook_a_he", "site_id": TEAHOUSE, "floor_id": "floor_1", "cell": [48, 7], "capacity": 1},
	"work_lin_wan": {"id": "work_lin_wan", "site_id": CLINIC, "floor_id": "floor_1", "cell": [30, 10], "capacity": 1},
	"work_lu_qing": {"id": "work_lu_qing", "site_id": SIX_DOORS, "floor_id": "floor_1", "cell": [78, 43], "capacity": 1},
	"work_shen_shuoshu": {"id": "work_shen_shuoshu", "site_id": TEAHOUSE, "floor_id": "floor_1", "cell": [57, 12], "capacity": 1},
	"meal_a_he": {"id": "meal_a_he", "site_id": TEAHOUSE, "floor_id": "floor_1", "cell": [50, 15], "capacity": 1},
	"meal_lin_wan": {"id": "meal_lin_wan", "site_id": TEAHOUSE, "floor_id": "floor_1", "cell": [56, 6], "capacity": 1},
	"meal_lu_qing": {"id": "meal_lu_qing", "site_id": TEAHOUSE, "floor_id": "floor_1", "cell": [57, 6], "capacity": 1},
	"meal_shen_shuoshu": {"id": "meal_shen_shuoshu", "site_id": TEAHOUSE, "floor_id": "floor_1", "cell": [56, 13], "capacity": 1},
	"social_a_he": {"id": "social_a_he", "site_id": "street", "floor_id": "exterior", "cell": [52, 25], "capacity": 1},
	"social_lin_wan": {"id": "social_lin_wan", "site_id": "street", "floor_id": "exterior", "cell": [51, 25], "capacity": 1},
	"social_lu_qing": {"id": "social_lu_qing", "site_id": "street", "floor_id": "exterior", "cell": [75, 35], "capacity": 1},
	"social_shen_shuoshu": {"id": "social_shen_shuoshu", "site_id": "street", "floor_id": "exterior", "cell": [54, 25], "capacity": 1},
	"patrol_lu_west": {"id": "patrol_lu_west", "site_id": "street", "floor_id": "exterior", "cell": [14, 28], "capacity": 1},
	"patrol_lu_middle": {"id": "patrol_lu_middle", "site_id": "street", "floor_id": "exterior", "cell": [52, 28], "capacity": 1},
	"patrol_lu_east": {"id": "patrol_lu_east", "site_id": "street", "floor_id": "exterior", "cell": [75, 35], "capacity": 1},
}
const ACTIVITIES := {
	"rest": {"duration": 30}, "sleep": {"duration": 60},
	"eat": {"duration": 8}, "social": {"duration": 20},
	"work": {"duration": 30}, "patrol": {"duration": 10},
	"cook": {"duration": 12},
}
## Additional schema2-only anchors. Do not add these to the legacy ANCHORS
## geometry gate: old source/diagnostic planes need no unused new destination.
const EXPANDED_ANCHORS := {
	"home_liu_yunniang": {"id": "home_liu_yunniang", "site_id": CLOTH, "floor_id": "floor_2", "cell": [18, 7], "capacity": 1},
	"home_liang_sihai": {"id": "home_liang_sihai", "site_id": INN, "floor_id": "floor_2", "cell": [14, 39], "capacity": 1},
	"home_song_sao": {"id": "home_song_sao", "site_id": INN, "floor_id": "floor_2", "cell": [13, 41], "capacity": 1},
	"home_zhao_yicheng": {"id": "home_zhao_yicheng", "site_id": INN, "floor_id": "floor_2", "cell": [13, 45], "capacity": 1},
	"work_liu_yunniang": {"id": "work_liu_yunniang", "site_id": CLOTH, "floor_id": "floor_1", "cell": [11, 10], "capacity": 1},
	"work_liang_sihai": {"id": "work_liang_sihai", "site_id": INN, "floor_id": "floor_1", "cell": [13, 42], "capacity": 1},
	"work_song_sao": {"id": "work_song_sao", "site_id": INN, "floor_id": "floor_1", "cell": [20, 46], "capacity": 1},
	"work_zhao_yicheng": {"id": "work_zhao_yicheng", "site_id": POST, "floor_id": "floor_1", "cell": [44, 42], "capacity": 1},
	"meal_liu_yunniang": {"id": "meal_liu_yunniang", "site_id": TEAHOUSE, "floor_id": "floor_1", "cell": [59, 6], "capacity": 1},
	"meal_liang_sihai": {"id": "meal_liang_sihai", "site_id": TEAHOUSE, "floor_id": "floor_1", "cell": [54, 10], "capacity": 1},
	"meal_song_sao": {"id": "meal_song_sao", "site_id": TEAHOUSE, "floor_id": "floor_1", "cell": [58, 8], "capacity": 1},
	"meal_zhao_yicheng": {"id": "meal_zhao_yicheng", "site_id": TEAHOUSE, "floor_id": "floor_1", "cell": [54, 13], "capacity": 1},
	"social_liu_yunniang": {"id": "social_liu_yunniang", "site_id": "street", "floor_id": "exterior", "cell": [15, 29], "capacity": 1},
	"social_liang_sihai": {"id": "social_liang_sihai", "site_id": "street", "floor_id": "exterior", "cell": [19, 29], "capacity": 1},
	"social_song_sao": {"id": "social_song_sao", "site_id": "street", "floor_id": "exterior", "cell": [43, 28], "capacity": 1},
	"social_zhao_yicheng": {"id": "social_zhao_yicheng", "site_id": "street", "floor_id": "exterior", "cell": [40, 28], "capacity": 1},
}
const RECIPE := {"id": "qinghe.tea_meal.v1", "worker_id": "npc.qinghe.a_he",
	"anchor_id": "cook_a_he", "grain_cost": 1, "servings": 2,
	"duration": 12, "capacity": 8}


## A per-plan index of fully validated source data. It has no persistent-world
## fields or global lifetime. Accessors return new addresses and event records.
class SourceContext extends RefCounted:
	var _planes: Dictionary = {}
	var _links: Dictionary = {}
	# Static-source paths only, owned by this single compiled plan. FIFO limits
	# retained memory; hits do not change order or any canonical life state.
	var _route_cache: Dictionary = {}
	var _route_cache_order: Array[String] = []
	var _compiled := false

	func is_valid() -> bool:
		return _compiled

	func address_valid(address: Variant) -> bool:
		if not _compiled or not address is Dictionary:
			return false
		# Raw nested components preserve the declared DTO grammar, including a
		# slash inside one component, without admitting a flattened alias.
		var site_v: Variant = address.get("site_id", null)
		var floor_v: Variant = address.get("floor_id", null)
		if typeof(site_v) != TYPE_STRING or typeof(floor_v) != TYPE_STRING \
				or not _planes.has(site_v):
			return false
		var floors: Dictionary = _planes[site_v]
		if not floors.has(floor_v):
			return false
		# Source installation already proved names nonempty. The incoming cell
		# still requires exactly two integer coordinates before any index lookup.
		var cell_v: Variant = address.get("cell", null)
		if not cell_v is Array:
			return false
		var cell: Array = cell_v
		if cell.size() != 2 or typeof(cell[0]) != TYPE_INT or typeof(cell[1]) != TYPE_INT:
			return false
		var plane: Dictionary = floors[floor_v]
		if not QingheTownLifeCatalog._inside(cell, plane["bounds"]):
			return false
		var index: int = int(cell[1]) * 160 + int(cell[0])
		return not (plane["blocked"] as Dictionary).has(index)

	func edge_valid(from_address: Dictionary, to_address: Dictionary) -> bool:
		if not address_valid(from_address) or not address_valid(to_address):
			return false
		if from_address["site_id"] == to_address["site_id"] \
				and from_address["floor_id"] == to_address["floor_id"]:
			return QingheTownLifeCatalog._distance(from_address["cell"], to_address["cell"]) == 1
		var from_key: String = QingheTownLifeCatalog._key(from_address)
		if not _links.has(from_key):
			return false
		var outgoing: Dictionary = _links[from_key]
		return outgoing.has(QingheTownLifeCatalog._key(to_address))

	func edge_descriptor(from_address: Dictionary, to_address: Dictionary) -> Dictionary:
		if not edge_valid(from_address, to_address):
			return {}
		# Full endpoint/bounds/blocker/edge admission precedes this hot path.
		if from_address["site_id"] == to_address["site_id"] \
				and from_address["floor_id"] == to_address["floor_id"]:
			return {"from": QingheTownLifeCatalog._address(from_address),
				"to": QingheTownLifeCatalog._address(to_address), "kind": "cardinal", "link_id": ""}
		var outgoing: Dictionary = _links[QingheTownLifeCatalog._key(from_address)]
		var link: Dictionary = outgoing[QingheTownLifeCatalog._key(to_address)]
		return {"from": QingheTownLifeCatalog._address(from_address),
			"to": QingheTownLifeCatalog._address(to_address),
			"kind": String(link["kind"]), "link_id": String(link["id"])}

	func route(from_address: Dictionary, to_address: Dictionary) -> Array:
		if not address_valid(from_address) or not address_valid(to_address):
			return []
		var start: Dictionary = QingheTownLifeCatalog._address(from_address)
		var target: Dictionary = QingheTownLifeCatalog._address(to_address)
		var start_key: String = QingheTownLifeCatalog._key(start)
		var target_key: String = QingheTownLifeCatalog._key(target)
		# JSON encodes the pair without separator collisions. Endpoint admission
		# stays before cache lookup, including for a cached empty path.
		var cache_key: String = JSON.stringify([start_key, target_key])
		if _route_cache.has(cache_key):
			return (_route_cache[cache_key] as Array).duplicate(true)
		if start == target:
			return _remember_route(cache_key, [])
		var queue: Array = [start]
		var parents: Dictionary = {start_key: ""}
		var records: Dictionary = {start_key: start}
		var cursor := 0
		while cursor < queue.size():
			var current: Dictionary = queue[cursor]
			cursor += 1
			var current_key: String = QingheTownLifeCatalog._key(current)
			if current_key == target_key:
				var result: Array = []
				var back: String = target_key
				while not String(parents[back]).is_empty():
					result.push_front((records[back] as Dictionary).duplicate(true))
					back = String(parents[back])
				return _remember_route(cache_key, result)
			var neighbours: Array = []
			for offset: Array in [[-1, 0], [1, 0], [0, -1], [0, 1]]:
				neighbours.append({"site_id": current["site_id"], "floor_id": current["floor_id"],
					"cell": [int(current["cell"][0]) + int(offset[0]), int(current["cell"][1]) + int(offset[1])]})
			if _links.has(current_key):
				var outgoing: Dictionary = _links[current_key]
				for destination: String in outgoing:
					neighbours.append(outgoing[destination]["to"])
			for next_v: Variant in neighbours:
				var next: Dictionary = next_v
				var next_key: String = QingheTownLifeCatalog._key(next)
				if parents.has(next_key) or not edge_valid(current, next):
					continue
				parents[next_key] = current_key
				records[next_key] = next
				queue.append(next)
		return _remember_route(cache_key, [])

	func _remember_route(cache_key: String, path: Array) -> Array:
		if _route_cache_order.size() >= QingheTownLifeCatalog.ROUTE_CACHE_LIMIT:
			var oldest: String = _route_cache_order.pop_front()
			_route_cache.erase(oldest)
		_route_cache[cache_key] = path.duplicate(true)
		_route_cache_order.append(cache_key)
		return path.duplicate(true)

	func _install(geometry: Dictionary) -> void:
		# Called only by compile_geometry after complete DTO validation. Never keep
		# references owned by the caller, even inside a link or a bounds array.
		_route_cache.clear()
		_route_cache_order.clear()
		_planes.clear()
		_links.clear()
		var detached: Dictionary = geometry.duplicate(true)
		for plane: Dictionary in detached["planes"]:
			var blocked: Dictionary = {}
			for cell: Array in plane["solid_cells"]:
				blocked[int(cell[1]) * 160 + int(cell[0])] = true
			if not _planes.has(plane["site_id"]):
				_planes[plane["site_id"]] = {}
			var floors: Dictionary = _planes[plane["site_id"]]
			floors[plane["floor_id"]] = {"bounds": plane["bounds"], "blocked": blocked}
		for link: Dictionary in detached["links"]:
			var from_key: String = QingheTownLifeCatalog._key(link["from"])
			if not _links.has(from_key):
				_links[from_key] = {}
			_links[from_key][QingheTownLifeCatalog._key(link["to"])] = link
		_compiled = true


static func compile_geometry(geometry: Dictionary) -> SourceContext:
	if not geometry_valid(geometry):
		return null
	var context := SourceContext.new()
	context._install(geometry)
	return context


static func profiles() -> Array:
	return [profile(NPC_IDS[0]), profile(NPC_IDS[1]), profile(NPC_IDS[2]), profile(NPC_IDS[3])]


static func expanded_profiles() -> Array:
	var out: Array = []
	for npc_id: String in EXPANDED_NPC_IDS:
		out.append(profile(npc_id))
	return out


static func profile(npc_id: String) -> Dictionary:
	var suffix := ""
	match npc_id:
		"npc.qinghe.a_he": suffix = "a_he"
		"npc.qinghe.lin_wan": suffix = "lin_wan"
		"npc.qinghe.lu_qing": suffix = "lu_qing"
		"npc.qinghe.shen_shuoshu": suffix = "shen_shuoshu"
		_: return _expanded_profile(npc_id)
	var schedule: Array = []
	match suffix:
		"a_he":
			schedule = [_period(0, 360, "sleep", "home_a_he"),
				_period(360, 420, "rest", "home_a_he"),
				_period(420, 720, "cook", "cook_a_he"),
				_period(720, 780, "eat", "meal_a_he"),
				_period(780, 1080, "work", "work_a_he"),
				_period(1080, 1140, "social", "social_a_he"),
				_period(1140, 1320, "rest", "home_a_he"),
				_period(1320, 1440, "sleep", "home_a_he")]
		"lin_wan":
			schedule = [_period(0, 420, "sleep", "home_lin_wan"),
				_period(420, 480, "rest", "home_lin_wan"),
				_period(480, 720, "work", "work_lin_wan"),
				_period(720, 780, "eat", "meal_lin_wan"),
				_period(780, 1080, "work", "work_lin_wan"),
				_period(1080, 1200, "social", "social_lin_wan"),
				_period(1200, 1320, "rest", "home_lin_wan"),
				_period(1320, 1440, "sleep", "home_lin_wan")]
		"lu_qing":
			schedule = [_period(0, 360, "sleep", "home_lu_qing"),
				_period(360, 480, "rest", "home_lu_qing"),
				_period(480, 600, "work", "work_lu_qing"),
				_period(600, 720, "patrol", "patrol_lu_west"),
				_period(720, 780, "eat", "meal_lu_qing"),
				_period(780, 1020, "work", "work_lu_qing"),
				_period(1020, 1140, "patrol", "patrol_lu_middle"),
				_period(1140, 1320, "rest", "home_lu_qing"),
				_period(1320, 1440, "sleep", "home_lu_qing")]
		"shen_shuoshu":
			schedule = [_period(0, 420, "sleep", "home_shen_shuoshu"),
				_period(420, 540, "rest", "home_shen_shuoshu"),
				_period(540, 660, "social", "social_shen_shuoshu"),
				_period(660, 720, "work", "work_shen_shuoshu"),
				_period(720, 780, "eat", "meal_shen_shuoshu"),
				_period(780, 1020, "work", "work_shen_shuoshu"),
				_period(1020, 1140, "social", "social_shen_shuoshu"),
				_period(1140, 1320, "rest", "home_shen_shuoshu"),
				_period(1320, 1440, "sleep", "home_shen_shuoshu")]
	return {"id": npc_id, "home_anchor": "home_" + suffix,
		"work_anchor": "work_" + suffix, "meal_anchor": "meal_" + suffix,
		"rest_anchor": "home_" + suffix, "social_anchor": "social_" + suffix,
		"patrol_anchors": ["patrol_lu_west", "patrol_lu_middle", "patrol_lu_east"] if suffix == "lu_qing" else [],
		"work_activity": "cook" if suffix == "a_he" else "patrol" if suffix == "lu_qing" else "work",
		"schedule": schedule}


static func anchor(anchor_id: String) -> Dictionary:
	var value: Dictionary = ANCHORS.get(anchor_id, EXPANDED_ANCHORS.get(anchor_id, {}))
	return value.duplicate(true)


static func anchor_for_schema(anchor_id: String, schema_version: int) -> Dictionary:
	if schema_version == 1:
		return (ANCHORS.get(anchor_id, {}) as Dictionary).duplicate(true)
	return anchor(anchor_id) if schema_version == 2 else {}


static func _expanded_profile(npc_id: String) -> Dictionary:
	var suffix := ""
	var schedule: Array = []
	match npc_id:
		"npc.qinghe.liu_yunniang":
			suffix = "liu_yunniang"
			schedule = [_period(0, 360, "sleep", "home_liu_yunniang"),
				_period(360, 450, "rest", "home_liu_yunniang"),
				_period(450, 690, "work", "work_liu_yunniang"),
				_period(690, 750, "eat", "meal_liu_yunniang"),
				_period(750, 1110, "work", "work_liu_yunniang"),
				_period(1110, 1200, "social", "social_liu_yunniang"),
				_period(1200, 1320, "rest", "home_liu_yunniang"),
				_period(1320, 1440, "sleep", "home_liu_yunniang")]
		"npc.qinghe.liang_sihai":
			suffix = "liang_sihai"
			schedule = [_period(0, 390, "sleep", "home_liang_sihai"),
				_period(390, 450, "rest", "home_liang_sihai"),
				_period(450, 750, "work", "work_liang_sihai"),
				_period(750, 810, "eat", "meal_liang_sihai"),
				_period(810, 1170, "work", "work_liang_sihai"),
				_period(1170, 1260, "social", "social_liang_sihai"),
				_period(1260, 1380, "rest", "home_liang_sihai"),
				_period(1380, 1440, "sleep", "home_liang_sihai")]
		"npc.qinghe.song_sao":
			suffix = "song_sao"
			schedule = [_period(0, 330, "sleep", "home_song_sao"),
				_period(330, 390, "rest", "home_song_sao"),
				_period(390, 660, "work", "work_song_sao"),
				_period(660, 720, "eat", "meal_song_sao"),
				_period(720, 1050, "work", "work_song_sao"),
				_period(1050, 1170, "social", "social_song_sao"),
				_period(1170, 1320, "rest", "home_song_sao"),
				_period(1320, 1440, "sleep", "home_song_sao")]
		"npc.qinghe.zhao_yicheng":
			suffix = "zhao_yicheng"
			schedule = [_period(0, 360, "sleep", "home_zhao_yicheng"),
				_period(360, 480, "rest", "home_zhao_yicheng"),
				_period(480, 720, "work", "work_zhao_yicheng"),
				_period(720, 780, "eat", "meal_zhao_yicheng"),
				_period(780, 1080, "work", "work_zhao_yicheng"),
				_period(1080, 1170, "social", "social_zhao_yicheng"),
				_period(1170, 1320, "rest", "home_zhao_yicheng"),
				_period(1320, 1440, "sleep", "home_zhao_yicheng")]
		_: return {}
	return {"id": npc_id, "home_anchor": "home_" + suffix,
		"work_anchor": "work_" + suffix, "meal_anchor": "meal_" + suffix,
		"rest_anchor": "home_" + suffix, "social_anchor": "social_" + suffix,
		"patrol_anchors": [], "work_activity": "work", "schedule": schedule}


static func activities() -> Dictionary:
	return ACTIVITIES.duplicate(true)


## Scalar read: callers cannot mutate the authored duration through this API.
## Preserve the historical Rules fallback for an unrecognized activity.
static func activity_duration(activity: String) -> int:
	if not ACTIVITIES.has(activity):
		return 1
	return int(ACTIVITIES[activity]["duration"])


static func recipe() -> Dictionary:
	return RECIPE.duplicate(true)


static func geometry_valid(geometry: Dictionary) -> bool:
	if not _keys(geometry, ["schema_version", "source_id", "planes", "links"]) \
			or typeof(geometry["schema_version"]) != TYPE_INT or int(geometry["schema_version"]) != 1 \
			or geometry["source_id"] != GEOMETRY_SOURCE_ID \
			or not geometry["planes"] is Array or not geometry["links"] is Array:
		return false
	var plane_ids: Dictionary = {}
	for plane_v: Variant in geometry["planes"]:
		if not plane_v is Dictionary:
			return false
		var plane: Dictionary = plane_v
		if not _keys(plane, ["site_id", "floor_id", "bounds", "solid_cells"]) \
				or not plane["site_id"] is String or not plane["floor_id"] is String \
				or String(plane["site_id"]).is_empty() or String(plane["floor_id"]).is_empty() \
				or not _ints(plane["bounds"], 4) or not plane["solid_cells"] is Array:
			return false
		var bounds: Array = plane["bounds"]
		if int(bounds[0]) < 0 or int(bounds[1]) < 0 or int(bounds[2]) <= 0 or int(bounds[3]) <= 0 \
				or int(bounds[0]) + int(bounds[2]) > 160 or int(bounds[1]) + int(bounds[3]) > 112:
			return false
		var plane_id: String = _plane_key(plane)
		if plane_ids.has(plane_id):
			return false
		plane_ids[plane_id] = true
		var previous := -1
		for cell_v: Variant in plane["solid_cells"]:
			if not _ints(cell_v, 2) or not _inside(cell_v, bounds):
				return false
			var index: int = int(cell_v[1]) * 160 + int(cell_v[0])
			if index <= previous:
				return false
			previous = index
	if plane_ids.size() != 10 or not plane_ids.has("street/exterior"):
		return false
	var link_ids: Dictionary = {}
	for link_v: Variant in geometry["links"]:
		if not link_v is Dictionary:
			return false
		var link: Dictionary = link_v
		if not _keys(link, ["id", "kind", "from", "to"]) or not link["id"] is String \
				or String(link["id"]).is_empty() or link_ids.has(link["id"]) \
				or not link["kind"] in ["door", "stairs"] \
				or not _strict_address(link["from"]) or not _strict_address(link["to"]) \
				or not address_valid(link["from"], geometry) or not address_valid(link["to"], geometry):
			return false
		link_ids[link["id"]] = true
		var from: Dictionary = link["from"]
		var to: Dictionary = link["to"]
		if String(link["kind"]) == "stairs":
			if from["site_id"] != to["site_id"] or from["cell"] != to["cell"] \
					or not [from["floor_id"], to["floor_id"]] in [["floor_1", "floor_2"], ["floor_2", "floor_1"]]:
				return false
		else:
			if not (from["floor_id"] == "exterior" and from["site_id"] == "street" and to["floor_id"] == "floor_1" \
					or to["floor_id"] == "exterior" and to["site_id"] == "street" and from["floor_id"] == "floor_1") \
					or _distance(from["cell"], to["cell"]) != 1:
				return false
		var reciprocal := false
		for other_v: Variant in geometry["links"]:
			if other_v is Dictionary and other_v.get("from", {}) == to \
					and other_v.get("to", {}) == from and other_v.get("kind", "") == link["kind"]:
				reciprocal = true
				break
		if not reciprocal:
			return false
	for anchor_id: String in ANCHORS:
		if not address_valid(ANCHORS[anchor_id], geometry):
			return false
	return true


## Geometry is validated once by the owning source admission. Sorted solids
## support bounded binary lookup instead of rescanning the whole town per edge.
static func address_valid(address: Variant, geometry: Dictionary) -> bool:
	if not address is Dictionary or not _address_fields(address):
		return false
	var plane: Dictionary = _plane(address, geometry)
	if plane.is_empty() or not _ints(plane.get("bounds", null), 4) \
			or not plane.get("solid_cells", null) is Array:
		return false
	var cell: Array = address["cell"]
	if not _inside(cell, plane["bounds"]):
		return false
	var solids: Array = plane["solid_cells"]
	var sought: int = int(cell[1]) * 160 + int(cell[0])
	var low := 0
	var high: int = solids.size() - 1
	while low <= high:
		var middle: int = (low + high) >> 1
		if not _ints(solids[middle], 2):
			return false
		var candidate: int = int(solids[middle][1]) * 160 + int(solids[middle][0])
		if candidate == sought:
			return false
		if candidate < sought:
			low = middle + 1
		else:
			high = middle - 1
	return true


static func edge_valid(from_address: Dictionary, to_address: Dictionary, geometry: Dictionary) -> bool:
	if not address_valid(from_address, geometry) or not address_valid(to_address, geometry):
		return false
	if from_address["site_id"] == to_address["site_id"] \
			and from_address["floor_id"] == to_address["floor_id"]:
		return _distance(from_address["cell"], to_address["cell"]) == 1
	return not _link(from_address, to_address, geometry).is_empty()


static func edge_descriptor(from_address: Dictionary, to_address: Dictionary, geometry: Dictionary) -> Dictionary:
	if not edge_valid(from_address, to_address, geometry):
		return {}
	var link: Dictionary = _link(from_address, to_address, geometry)
	return {"from": _address(from_address), "to": _address(to_address),
		"kind": String(link.get("kind", "cardinal")), "link_id": String(link.get("id", ""))}


## Excludes the start and includes the destination. An empty path is ambiguous
## between already-there and refusal; callers compare the validated addresses.
static func route(from_address: Dictionary, to_address: Dictionary, geometry: Dictionary) -> Array:
	var context: SourceContext = compile_geometry(geometry)
	return [] if context == null else context.route(from_address, to_address)


static func _period(start: int, end: int, activity: String, anchor_id: String) -> Dictionary:
	return {"start": start, "end": end, "activity": activity, "anchor_id": anchor_id}


static func _plane(address: Dictionary, geometry: Dictionary) -> Dictionary:
	var planes_v: Variant = geometry.get("planes", [])
	if not planes_v is Array:
		return {}
	for plane_v: Variant in planes_v:
		if plane_v is Dictionary and plane_v.get("site_id", "") == address["site_id"] \
				and plane_v.get("floor_id", "") == address["floor_id"]:
			return plane_v
	return {}


static func _link(from_address: Dictionary, to_address: Dictionary, geometry: Dictionary) -> Dictionary:
	var links_v: Variant = geometry.get("links", [])
	if not links_v is Array:
		return {}
	for link_v: Variant in links_v:
		if link_v is Dictionary and link_v.get("from", {}) == _address(from_address) \
				and link_v.get("to", {}) == _address(to_address):
			return link_v
	return {}


static func _address(address: Dictionary) -> Dictionary:
	return {"site_id": address["site_id"], "floor_id": address["floor_id"], "cell": (address["cell"] as Array).duplicate()}


static func _address_fields(address: Dictionary) -> bool:
	return address.get("site_id", null) is String and not String(address["site_id"]).is_empty() \
		and address.get("floor_id", null) is String and not String(address["floor_id"]).is_empty() \
		and _ints(address.get("cell", null), 2)


static func _strict_address(value: Variant) -> bool:
	return value is Dictionary and _keys(value, ["site_id", "floor_id", "cell"]) and _address_fields(value)


static func _inside(cell: Array, bounds: Array) -> bool:
	return int(cell[0]) >= int(bounds[0]) and int(cell[1]) >= int(bounds[1]) \
		and int(cell[0]) < int(bounds[0]) + int(bounds[2]) and int(cell[1]) < int(bounds[1]) + int(bounds[3])


static func _distance(a: Array, b: Array) -> int:
	return absi(int(a[0]) - int(b[0])) + absi(int(a[1]) - int(b[1]))


static func _plane_key(address: Dictionary) -> String:
	return String(address["site_id"]) + "/" + String(address["floor_id"])


static func _key(address: Dictionary) -> String:
	return "%s:%d,%d" % [_plane_key(address), int(address["cell"][0]), int(address["cell"][1])]


static func _ints(value: Variant, count: int) -> bool:
	if not value is Array or value.size() != count:
		return false
	for item: Variant in value:
		if typeof(item) != TYPE_INT:
			return false
	return true


static func _keys(value: Dictionary, expected: Array) -> bool:
	if value.size() != expected.size():
		return false
	for key: Variant in expected:
		if not value.has(key):
			return false
	return true
