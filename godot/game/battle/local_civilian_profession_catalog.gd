class_name JianghuLocalCivilianProfessionCatalog
extends RefCounted
## Explicit authored skills/roles, separate from the genuine base character.
const DATA_PATH := "res://game/battle/data/local_civilian_professions_v1.json"
const RAW_SHA256 := "2f3e7cb91f0c8a442694131e0e0576f1c564de23e47a9c94458d77feaf24cf22"
const CATALOG_ID := "qinghe.local_civilian_professions.v1"
const BaseCatalog = preload("res://game/battle/local_civilian_combat_catalog.gd")
const ROW_KEYS := ["id", "role_id", "role_label", "skill_id", "deck_id", "npc_position_policy",
	"min_range", "preferred_range", "card_copies", "content_note"]


static func load_catalog() -> Dictionary:
	if FileAccess.get_sha256(DATA_PATH) != RAW_SHA256:
		return _failed("profession catalog bytes changed or are unavailable")
	var parser := JSON.new()
	if parser.parse(FileAccess.get_file_as_string(DATA_PATH)) != OK or not parser.data is Dictionary:
		return _failed("profession catalog is not a JSON object")
	var raw: Dictionary = parser.data
	if raw.size() != 3 or not raw.has_all(["schema_version", "id", "profiles"]) \
			or CoreNum.coerce_int(raw["schema_version"]) != 1 or raw["id"] != CATALOG_ID \
			or not raw["profiles"] is Array or raw["profiles"].size() != BaseCatalog.NPC_IDS.size():
		return _failed("profession catalog shape differs")
	var profiles: Dictionary = {}
	for index in BaseCatalog.NPC_IDS.size():
		var value: Variant = raw["profiles"][index]
		if not value is Dictionary or value.size() != ROW_KEYS.size() or not value.has_all(ROW_KEYS):
			return _failed("profession row keys differ")
		var row: Dictionary = value.duplicate(true)
		if row["id"] != BaseCatalog.NPC_IDS[index]:
			return _failed("profession identity/order differs")
		for key: String in ["id", "role_id", "role_label", "skill_id", "deck_id", "npc_position_policy", "content_note"]:
			if typeof(row[key]) != TYPE_STRING or String(row[key]).is_empty():
				return _failed("profession text/identity is missing")
		for key: String in ["min_range", "preferred_range", "card_copies"]:
			var number: Variant = CoreNum.coerce_int(row[key])
			if number == null or number < 1 or number > 4:
				return _failed("profession range/copy tuning is invalid")
			row[key] = number
		if row["min_range"] > row["preferred_range"] or not row["npc_position_policy"] in [
				"default_v1", "gatekeeper_v1", "ranged_post_v1"]:
			return _failed("profession position policy differs")
		if row["npc_position_policy"] == "ranged_post_v1" and row["min_range"] < 2:
			return _failed("ranged profession must retain a real minimum distance")
		if row["npc_position_policy"] != "ranged_post_v1" and (
				row["min_range"] != 1 or row["preferred_range"] != 1):
			return _failed("close profession range differs")
		profiles[row["id"]] = row
	return {"ok": true, "profiles": profiles, "catalog_hash": RAW_SHA256,
		"source_json_pins": {DATA_PATH: RAW_SHA256}, "diagnostic": ""}


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "profiles": {}, "catalog_hash": "", "source_json_pins": {}, "diagnostic": diagnostic}
