class_name QingheLifeProjection
extends RefCounted
## Read-only bridge from committed civil records to existing Town art metadata.
## Interaction uses the committed cell; any visual interpolation is local.

const Rules := preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Catalog := preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const ACTIVITY_NAMES := {"walk": "赶路", "travel": "赶路", "sleep": "睡眠",
	"rest": "歇息", "eat": "用餐", "social": "闲谈", "work": "当值",
	"cook": "备餐", "patrol": "巡街", "idle": "等候", "waiting": "等候"}


static func enabled(state: Dictionary) -> bool:
	var town: Variant = state.get("qinghe_town", {})
	return town is Dictionary and typeof(town.get("schema_version", null)) == TYPE_INT \
		and town["schema_version"] in [2, 3, 4, 5, 6, 7]


static func source_valid(state: Dictionary) -> bool:
	if not enabled(state):
		return false
	if state["qinghe_town"]["schema_version"] == 7:
		return SkeletonGameState.validate_resident_injury_town(state, QingheTownLayout.life_geometry())
	if state["qinghe_town"]["schema_version"] in [4, 5, 6]:
		return SkeletonGameState.validate_civil_response_town(state, QingheTownLayout.life_geometry())
	return Rules.validate_source((state["qinghe_town"] as Dictionary).get("life"), QingheTownLayout.life_geometry())


static func clock_text(state: Dictionary) -> String:
	if not enabled(state):
		return ""
	var minute := int(((state["qinghe_town"] as Dictionary).get("life", {}) as Dictionary)
		.get("minute_of_day", 0))
	return "%02d:%02d" % [minute / 60, minute % 60]


static func roster(state: Dictionary) -> Array:
	var civil_by_id: Dictionary = {}
	var civil_ids: Array = []
	if enabled(state):
		var life: Dictionary = (state["qinghe_town"] as Dictionary).get("life", {})
		civil_ids = Rules.roster_ids(life)
		# A malformed enabled record cannot recreate static copies of its people.
		if civil_ids.is_empty():
			civil_ids = Catalog.EXPANDED_NPC_IDS if state["qinghe_town"]["schema_version"] in [3, 4, 5, 6, 7] else Catalog.NPC_IDS
		for row: Dictionary in Rules.activity_projection(life):
			civil_by_id[row["id"]] = row
	var out: Array = []
	for original: Dictionary in QingheTownLayout.NPCS:
		var authored := original.duplicate(true)
		var npc_id := String(authored["id"])
		if enabled(state) and civil_ids.has(npc_id):
			if String(state.get("player_tile", "")) != QingheTownLayout.TILE_ID \
					or not civil_by_id.has(npc_id):
				continue
			var row: Dictionary = civil_by_id[npc_id]
			authored["site_id"] = row["site_id"]
			authored["floor_id"] = row["floor_id"]
			authored["cell"] = Vector2i(int(row["cell"][0]), int(row["cell"][1]))
			authored["civil"] = row.duplicate(true)
		out.append(authored)
	return out


static func npc(state: Dictionary, npc_id: String) -> Dictionary:
	for authored: Dictionary in roster(state):
		if authored["id"] == npc_id:
			return authored
	return {}


static func at_legacy_anchor(state: Dictionary, npc_id: String) -> bool:
	var current := npc(state, npc_id)
	var authored := QingheTownLayout.npc(npc_id)
	return not current.is_empty() and not authored.is_empty() \
		and current["site_id"] == authored["site_id"] \
		and current["floor_id"] == authored["floor_id"] and current["cell"] == authored["cell"]


static func activity_text(npc: Dictionary) -> String:
	var civil: Dictionary = npc.get("civil", {})
	if civil.is_empty():
		return ""
	var activity := String(civil["activity"])
	var text := String(ACTIVITY_NAMES.get(activity, activity))
	if not (civil["movement_edges"] as Array).is_empty():
		text = "前往" + String(ACTIVITY_NAMES.get(String(civil["goal_activity"]), "目的地"))
	if not String(civil["blocked_reason"]).is_empty():
		text += " · 等候"
	return "%s\n饥饿 %d · 疲劳 %d" % [text, int(civil["hunger"]), int(civil["fatigue"])]
