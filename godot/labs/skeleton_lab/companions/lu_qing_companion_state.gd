class_name LuQingCompanionState
extends RefCounted
## Concrete Save21 resource/assignment grammar. This helper does not load a
## world, schedule residents, authorize a source or write a save. World plans
## independently load the actual public civilian/profession catalogs.

const SCHEMA_VERSION := 1
const CHARACTER_ID := "npc.qinghe.lu_qing"
const ASSIGNMENT_PREFIX := "qinghe.lu.assignment_"
const INT64_MAX := 9223372036854775807
const PHASES := ["ready", "accompanying", "return_required", "rest_required"]
const ROOT_KEYS := ["schema_version", "next_assignment_seq", "lu_qing"]
const ROW_KEYS := ["character_id", "source_profile_hash", "profession_hash", "hp", "hp_max",
	"qi", "qi_max", "phase", "assignment_id", "last_battle_id"]


static func initial(profile: Dictionary, profession: Dictionary) -> Dictionary:
	var character: Variant = profile.get("character")
	if not character is Dictionary: return {}
	var stats: Variant = character.get("stats")
	if profile.get("id") != CHARACTER_ID or profession.get("id") != CHARACTER_ID \
			or not stats is Dictionary or typeof(stats.get("hp")) != TYPE_INT \
			or typeof(stats.get("inner")) != TYPE_INT or stats["hp"] != 96 or stats["inner"] != 0:
		return {}
	var result := {"schema_version": SCHEMA_VERSION, "next_assignment_seq": 1,
		"lu_qing": {"character_id": CHARACTER_ID, "source_profile_hash": StateHash.of(profile),
			"profession_hash": StateHash.of(profession), "hp": stats["hp"], "hp_max": stats["hp"],
			"qi": stats["inner"], "qi_max": stats["inner"], "phase": "ready",
			"assignment_id": "", "last_battle_id": ""}}
	return result if is_valid(result) else {}


static func is_valid(value: Variant) -> bool:
	if not _keys(value, ROOT_KEYS) or typeof(value["schema_version"]) != TYPE_INT \
			or value["schema_version"] != SCHEMA_VERSION \
			or not _integer(value["next_assignment_seq"], 1, INT64_MAX) \
			or not row_valid(value["lu_qing"]): return false
	var row: Dictionary = value["lu_qing"]
	if row["assignment_id"].is_empty():
		return value["next_assignment_seq"] == 1 and row["phase"] == "ready"
	return assignment_id_valid(row["assignment_id"], int(value["next_assignment_seq"]) - 1)


static func row_valid(value: Variant) -> bool:
	if not _keys(value, ROW_KEYS) or value["character_id"] != CHARACTER_ID \
			or not _sha(value["source_profile_hash"]) or not _sha(value["profession_hash"]) \
			or value["hp_max"] != 96 or value["qi_max"] != 0 \
			or typeof(value["hp_max"]) != TYPE_INT or typeof(value["qi_max"]) != TYPE_INT \
			or not _integer(value["hp"], 0, 96) or not _integer(value["qi"], 0, 0) \
			or typeof(value["phase"]) != TYPE_STRING or not PHASES.has(value["phase"]) \
			or typeof(value["assignment_id"]) != TYPE_STRING \
			or typeof(value["last_battle_id"]) != TYPE_STRING: return false
	if value["phase"] in ["ready", "accompanying"] and value["hp"] == 0: return false
	if value["phase"] == "return_required" and value["hp"] != 0: return false
	if value["phase"] != "ready" and value["assignment_id"].is_empty(): return false
	if not value["assignment_id"].is_empty() and not assignment_id_valid(value["assignment_id"]): return false
	return value["last_battle_id"].is_empty() or String(value["last_battle_id"]).begins_with("rt.battle.")


static func assignment_id(sequence: int) -> String:
	return ASSIGNMENT_PREFIX + "%06d" % sequence if sequence >= 1 else ""


static func assignment_id_valid(value: Variant, sequence: int = -1) -> bool:
	if typeof(value) != TYPE_STRING or not String(value).begins_with(ASSIGNMENT_PREFIX): return false
	var suffix := String(value).trim_prefix(ASSIGNMENT_PREFIX)
	if not suffix.is_valid_int(): return false
	var parsed := suffix.to_int()
	return parsed >= 1 and String(value) == assignment_id(parsed) and (sequence < 0 or parsed == sequence)


static func assignment_hash(row: Dictionary) -> String:
	if not row_valid(row) or row["assignment_id"].is_empty(): return ""
	return StateHash.of({"assignment_id": row["assignment_id"],
		"source_profile_hash": row["source_profile_hash"], "profession_hash": row["profession_hash"]})


static func source_matches(value: Dictionary, profile: Dictionary, profession: Dictionary) -> bool:
	return is_valid(value) and value["lu_qing"]["source_profile_hash"] == StateHash.of(profile) \
		and value["lu_qing"]["profession_hash"] == StateHash.of(profession)


static func _integer(value: Variant, minimum: int, maximum: int) -> bool:
	return typeof(value) == TYPE_INT and value >= minimum and value <= maximum


static func _sha(value: Variant) -> bool:
	if typeof(value) != TYPE_STRING or String(value).length() != 64: return false
	for character: String in String(value):
		if not "0123456789abcdef".contains(character): return false
	return true


static func _keys(value: Variant, expected: Array) -> bool:
	if not value is Dictionary or value.size() != expected.size(): return false
	for key: Variant in value:
		if typeof(key) != TYPE_STRING or not expected.has(key): return false
	return value.has_all(expected)
