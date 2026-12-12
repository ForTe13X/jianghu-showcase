class_name QingheResidentResources
extends RefCounted
## Seven concrete resident resource rows. Callers authenticate source catalogs,
## actual terminal endpoints, home positions and elapsed canonical minutes.
## This helper returns detached candidates; it owns no World/save/clock writer.

const Hash = preload("res://core/state_hash.gd")
const SCHEMA_VERSION := 1
const NPC_IDS := ["npc.qinghe.a_he", "npc.qinghe.shen_shuoshu", "npc.qinghe.lin_wan",
	"npc.qinghe.liu_yunniang", "npc.qinghe.liang_sihai", "npc.qinghe.song_sao",
	"npc.qinghe.zhao_yicheng"]
const HP_CAPS := [72, 72, 64, 58, 88, 64, 76]
const ROOT_KEYS := ["schema_version", "residents"]
const ROW_KEYS := ["character_id", "source_profile_hash", "profession_hash", "hp", "hp_max",
	"qi", "qi_max", "last_battle_id"]
const RECOVERY_KEYS := ["battle_id", "phase", "progress_minutes"]
const ENDPOINT_KEYS := ["hp", "hp_max", "qi", "qi_max", "downed_tick"]
const PHASES := ["unconscious", "returning", "resting"]
const RECOVERY_MINUTES := 60
const BED_HP_GAIN := 10
const INT64_MAX := 9223372036854775807


static func initial(profiles: Dictionary, professions: Dictionary) -> Dictionary:
	var residents: Dictionary = {}
	for index in range(NPC_IDS.size()):
		var npc_id: String = NPC_IDS[index]
		var profile: Variant = profiles.get(npc_id)
		var profession: Variant = professions.get(npc_id)
		if not profile is Dictionary or not profession is Dictionary \
				or not _source_valid(profile, profession, npc_id, HP_CAPS[index]): return {}
		residents[npc_id] = {"character_id": npc_id,
			"source_profile_hash": Hash.of(profile), "profession_hash": Hash.of(profession),
			"hp": HP_CAPS[index], "hp_max": HP_CAPS[index], "qi": 0, "qi_max": 0,
			"last_battle_id": ""}
	var result := {"schema_version": SCHEMA_VERSION, "residents": residents}
	return result if is_valid(result) else {}


static func is_valid(value: Variant) -> bool:
	if not _keys(value, ROOT_KEYS) or typeof(value["schema_version"]) != TYPE_INT \
			or value["schema_version"] != SCHEMA_VERSION \
			or not _keys(value["residents"], NPC_IDS): return false
	for index in range(NPC_IDS.size()):
		var npc_id: String = NPC_IDS[index]
		var row: Variant = value["residents"][npc_id]
		if not _keys(row, ROW_KEYS) or typeof(row["character_id"]) != TYPE_STRING \
				or row["character_id"] != npc_id or not _sha(row["source_profile_hash"]) \
				or not _sha(row["profession_hash"]) \
				or not _integer(row["hp_max"], HP_CAPS[index], HP_CAPS[index]) \
				or not _integer(row["qi_max"], 0, 0) \
				or not _integer(row["hp"], 0, HP_CAPS[index]) \
				or not _integer(row["qi"], 0, 0) \
				or typeof(row["last_battle_id"]) != TYPE_STRING: return false
		if row["last_battle_id"].is_empty():
			if row["hp"] != row["hp_max"]: return false
		elif not _battle_id(row["last_battle_id"]): return false
	return true


static func source_matches(value: Dictionary, profiles: Dictionary, professions: Dictionary) -> bool:
	if not is_valid(value): return false
	var baseline: Dictionary = initial(profiles, professions)
	if baseline.is_empty(): return false
	for npc_id: String in NPC_IDS:
		var row: Dictionary = value["residents"][npc_id]
		var source: Dictionary = baseline["residents"][npc_id]
		for field: String in ["source_profile_hash", "profession_hash", "hp_max", "qi_max"]:
			if row[field] != source[field]: return false
	return true


static func facts(value: Dictionary, npc_id: String) -> Dictionary:
	if not is_valid(value) or not NPC_IDS.has(npc_id): return {}
	return value["residents"][npc_id].duplicate(true)


static func recovery_rows_valid(rows: Variant, resources: Dictionary = {}) -> bool:
	if not rows is Dictionary: return false
	for npc_id: Variant in rows:
		var row: Variant = rows[npc_id]
		if typeof(npc_id) != TYPE_STRING or not NPC_IDS.has(npc_id) \
				or not _keys(row, RECOVERY_KEYS) or not _battle_id(row["battle_id"]) \
				or typeof(row["phase"]) != TYPE_STRING or not PHASES.has(row["phase"]) \
				or not _integer(row["progress_minutes"], 0, RECOVERY_MINUTES - 1): return false
		if row["phase"] == "returning" and row["progress_minutes"] != 0: return false
	if resources.is_empty(): return true
	if not is_valid(resources): return false
	for npc_id: String in NPC_IDS:
		var resource: Dictionary = resources["residents"][npc_id]
		if resource["hp"] == resource["hp_max"]:
			if rows.has(npc_id): return false
			continue
		if not rows.has(npc_id) or rows[npc_id]["battle_id"] != resource["last_battle_id"] \
				or (resource["hp"] == 0) != (rows[npc_id]["phase"] == "unconscious"): return false
	return true


static func plan_terminal(resources: Dictionary, recoveries: Dictionary,
		endpoints: Dictionary, battle_id: String) -> Dictionary:
	if not is_valid(resources) or not recovery_rows_valid(recoveries, resources) \
			or not _battle_id(battle_id): return _failed(resources, recoveries, "invalid resident terminal input")
	for npc_id: Variant in endpoints:
		if typeof(npc_id) != TYPE_STRING or not NPC_IDS.has(npc_id):
			return _failed(resources, recoveries, "terminal resident identity is unsupported")
		var row: Dictionary = resources["residents"][npc_id]
		if row["last_battle_id"] == battle_id:
			return _failed(resources, recoveries, "resident terminal was already applied")
		if not _endpoint_valid(endpoints[npc_id], row):
			return _failed(resources, recoveries, "terminal resident caps, health or types differ")
	var result: Dictionary = _result(resources, recoveries)
	for npc_id: String in NPC_IDS:
		if not endpoints.has(npc_id): continue
		var before: Dictionary = resources["residents"][npc_id]
		var after: Dictionary = result["resources"]["residents"][npc_id]
		var endpoint: Dictionary = endpoints[npc_id]
		after["hp"] = endpoint["hp"]
		after["qi"] = endpoint["qi"]
		after["last_battle_id"] = battle_id
		var phase := ""
		if after["hp"] < after["hp_max"]:
			phase = "unconscious" if after["hp"] == 0 else "returning"
			result["recoveries"][npc_id] = {"battle_id": battle_id, "phase": phase, "progress_minutes": 0}
		else:
			result["recoveries"].erase(npc_id)
		result["changed_ids"].append(npc_id)
		result["events"].append({"type": "resident_injury_terminal", "character_id": npc_id,
			"battle_id": battle_id, "hp_before": before["hp"], "hp_after": after["hp"],
			"qi_before": before["qi"], "qi_after": after["qi"], "phase": phase})
	return result


static func advance_minute(resources: Dictionary, recoveries: Dictionary, at_home_ids: Array) -> Dictionary:
	if not is_valid(resources) or not recovery_rows_valid(recoveries, resources):
		return _failed(resources, recoveries, "invalid resident recovery input")
	var home: Dictionary = {}
	for npc_id: Variant in at_home_ids:
		if typeof(npc_id) != TYPE_STRING or not NPC_IDS.has(npc_id) or home.has(npc_id):
			return _failed(resources, recoveries, "actual home identities are unsupported or duplicated")
		home[npc_id] = true
	var result: Dictionary = _result(resources, recoveries)
	for npc_id: String in NPC_IDS:
		if not recoveries.has(npc_id): continue
		var resource: Dictionary = result["resources"]["residents"][npc_id]
		var recovery: Dictionary = result["recoveries"][npc_id]
		if recovery["phase"] == "unconscious":
			recovery["progress_minutes"] += 1
			if recovery["progress_minutes"] == RECOVERY_MINUTES:
				resource["hp"] = 1
				recovery["phase"] = "returning"
				recovery["progress_minutes"] = 0
				result["awakened_ids"].append(npc_id)
				result["events"].append({"type": "resident_awakened", "character_id": npc_id,
					"battle_id": recovery["battle_id"], "hp_after": 1})
		elif not home.has(npc_id):
			recovery["phase"] = "returning"
			recovery["progress_minutes"] = 0
		elif recovery["phase"] == "returning":
			recovery["phase"] = "resting"
			recovery["progress_minutes"] = 0
		else:
			recovery["progress_minutes"] += 1
			if recovery["progress_minutes"] == RECOVERY_MINUTES:
				var gain: int = mini(BED_HP_GAIN, resource["hp_max"] - resource["hp"])
				resource["hp"] += gain
				recovery["progress_minutes"] = 0
				result["healed_ids"].append(npc_id)
				result["events"].append({"type": "resident_bed_recovered", "character_id": npc_id,
					"battle_id": recovery["battle_id"], "hp_gain": gain, "hp_after": resource["hp"]})
				if resource["hp"] == resource["hp_max"]:
					result["recoveries"].erase(npc_id)
					result["released_ids"].append(npc_id)
		if resources["residents"][npc_id] != resource \
				or recoveries.get(npc_id) != result["recoveries"].get(npc_id):
			result["changed_ids"].append(npc_id)
	return result


static func _source_valid(profile: Dictionary, profession: Dictionary, npc_id: String, hp_cap: int) -> bool:
	if not _canonical_value(profile) or not _canonical_value(profession) \
			or profile.get("id") != npc_id or profession.get("id") != npc_id \
			or not profile.get("character") is Dictionary: return false
	var character: Dictionary = profile["character"]
	if character.get("id") != npc_id or not character.get("stats") is Dictionary: return false
	var stats: Dictionary = character["stats"]
	return _integer(stats.get("hp"), hp_cap, hp_cap) and _integer(stats.get("inner"), 0, 0)


static func _endpoint_valid(value: Variant, resource: Dictionary) -> bool:
	if not _keys(value, ENDPOINT_KEYS) \
			or not _integer(value["hp_max"], resource["hp_max"], resource["hp_max"]) \
			or not _integer(value["qi_max"], resource["qi_max"], resource["qi_max"]) \
			or not _integer(value["hp"], 0, resource["hp_max"]) \
			or not _integer(value["qi"], 0, resource["qi_max"]) \
			or not _integer(value["downed_tick"], -1, INT64_MAX): return false
	return (value["hp"] == 0) == (value["downed_tick"] >= 0)


static func _result(resources: Dictionary, recoveries: Dictionary) -> Dictionary:
	return {"ok": true, "resources": resources.duplicate(true), "recoveries": recoveries.duplicate(true),
		"changed_ids": [], "events": [], "diagnostic": "", "awakened_ids": [], "healed_ids": [], "released_ids": []}


static func _failed(resources: Dictionary, recoveries: Dictionary, diagnostic: String) -> Dictionary:
	var result: Dictionary = _result(resources, recoveries)
	result["ok"] = false
	result["diagnostic"] = diagnostic
	return result


static func _battle_id(value: Variant) -> bool:
	return typeof(value) == TYPE_STRING and String(value).begins_with("rt.battle.") \
		and String(value).length() > "rt.battle.".length()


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


static func _canonical_value(value: Variant) -> bool:
	match typeof(value):
		TYPE_NIL, TYPE_BOOL, TYPE_INT, TYPE_STRING:
			return true
		TYPE_ARRAY:
			for item: Variant in value:
				if not _canonical_value(item): return false
			return true
		TYPE_DICTIONARY:
			for key: Variant in value:
				if typeof(key) != TYPE_STRING or not _canonical_value(value[key]): return false
			return true
	return false
