class_name QingheResidentPresence
extends RefCounted
## Pure Life4/5 presence grammar shared by Life/Jobs without a dependency cycle.
## The World owner authenticates the matching assignment and owns HP/Qi/CAS.
const Resources = preload("res://labs/skeleton_lab/life/qinghe_resident_resources.gd")
const LIFE_SCHEMA_VERSION := 4
const INJURY_LIFE_SCHEMA_VERSION := 5
const NPC_ID := "npc.qinghe.lu_qing"
const ASSIGNMENT_KEYS := ["schema_version", "assignment_id", "presence"]


static func assignment_id_valid(value: Variant) -> bool:
	return typeof(value) == TYPE_STRING and not String(value).is_empty() \
		and String(value).length() <= 128 and String(value).strip_edges() == value


static func valid(life: Variant) -> bool:
	if not life is Dictionary or typeof(life.get("schema_version")) != TYPE_INT \
			or not life.get("residents") is Array: return false
	var version: int = life["schema_version"]
	if version in [1, 2, 3]: return not life.has("assignments") and not life.has("recoveries")
	if version not in [LIFE_SCHEMA_VERSION, INJURY_LIFE_SCHEMA_VERSION] or not life.get("assignments") is Dictionary: return false
	if version == LIFE_SCHEMA_VERSION and life.has("recoveries"): return false
	if version == INJURY_LIFE_SCHEMA_VERSION and not Resources.recovery_rows_valid(life.get("recoveries")): return false
	var assignments: Dictionary = life["assignments"]
	if assignments.size() > 1: return false
	for id: Variant in assignments:
		if id != NPC_ID or not assignments[id] is Dictionary: return false
		var row: Dictionary = assignments[id]
		var keys: Array = row.keys()
		keys.sort()
		var expected := ASSIGNMENT_KEYS.duplicate()
		expected.sort()
		if keys != expected or typeof(row["schema_version"]) != TYPE_INT \
				or row["schema_version"] != 1 or not assignment_id_valid(row["assignment_id"]) \
				or row["presence"] not in ["away", "recovering"]: return false
	return true


static func assignment(life: Variant, npc_id: String) -> Dictionary:
	if not valid(life) or life["schema_version"] not in [LIFE_SCHEMA_VERSION, INJURY_LIFE_SCHEMA_VERSION]: return {}
	return (life["assignments"].get(npc_id, {}) as Dictionary).duplicate(true)


static func kind(life: Variant, npc_id: String) -> String:
	if valid(life) and life["schema_version"] == INJURY_LIFE_SCHEMA_VERSION and life["recoveries"].has(npc_id):
		var phase: String = life["recoveries"][npc_id]["phase"]
		return "unconscious" if phase == "unconscious" else "injured_" + phase
	return String(assignment(life, npc_id).get("presence", ""))


static func resident_present(life: Variant, npc_id: String) -> bool:
	if not valid(life) or kind(life, npc_id) == "away": return false
	for row: Variant in life["residents"]:
		if row is Dictionary and row.get("id") == npc_id: return true
	return false


static func resident_available(life: Variant, npc_id: String) -> bool:
	return resident_present(life, npc_id) and kind(life, npc_id) in ["", "injured_returning", "injured_resting"]
