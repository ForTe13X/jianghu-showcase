class_name JianghuLocalCivilianCombatCatalog
extends RefCounted
## Explicit content authorship, separate from life pose and combat authority.

const DATA_PATH := "res://game/battle/data/local_civilian_profiles_v1.json"
const CATALOG_HASH := "e0d9ce465f10337a891d11047488f6e68402988401bd9daf42702f984c3a21ed"
const CATALOG_ID := "qinghe.local_civilian_combat.v1"
const NPC_IDS := ["npc.qinghe.a_he", "npc.qinghe.shen_shuoshu", "npc.qinghe.lin_wan",
	"npc.qinghe.lu_qing", "npc.qinghe.liu_yunniang", "npc.qinghe.liang_sihai",
	"npc.qinghe.song_sao", "npc.qinghe.zhao_yicheng"]
const LEGACY_JSON_PINS := {
	"res://labs/combat_lab/data/encounters/a_he_teahouse_assault.json": "72d13a8fbb7e2704264fcde200f9e034ebd1ee616e05bfb045d09c6e3d9baccf",
	"res://labs/combat_lab/data/loadouts/a_he.json": "785c77c29c9cb4150e33456a9cb45f7830a6e92b1cafe3010bc8280dd57aa281",
	"res://labs/combat_lab/data/encounters/shen_shuoshu_teahouse_assault.json": "151d08166b94a877beaa105098bb3e3a2ceb98fccdd92b6dc3931bc5ef14e0db",
	"res://labs/combat_lab/data/loadouts/shen_shuoshu.json": "71213f91767ed99d026f86248846a17059e1b096b6615a00560ffaa17668849b"}
const Encounter := preload("res://labs/skeleton_lab/world_encounter.gd")
const Loadout := preload("res://labs/combat_lab/loadout_def.gd")
const Character := preload("res://core/character_state.gd")
const Hash := preload("res://core/state_hash.gd")
const BattleLog := preload("res://labs/skeleton_lab/battle_log.gd")


static func load_catalog() -> Dictionary:
	var parser := JSON.new()
	if parser.parse(FileAccess.get_file_as_string(DATA_PATH)) != OK \
			or not parser.data is Dictionary or Hash.of(parser.data) != CATALOG_HASH:
		return _failed("local civilian authored catalog is unavailable or changed")
	var raw: Dictionary = parser.data
	if raw.keys().size() != 3 or not raw.has_all(["schema_version", "id", "profiles"]) \
			or CoreNum.coerce_int(raw["schema_version"]) != 1 or raw["id"] != CATALOG_ID \
			or not raw["profiles"] is Array or raw["profiles"].size() != NPC_IDS.size():
		return _failed("local civilian authored catalog shape differs")
	var pins := {DATA_PATH: CATALOG_HASH}
	for path: String in LEGACY_JSON_PINS:
		var legacy_parser := JSON.new()
		if legacy_parser.parse(FileAccess.get_file_as_string(path)) != OK \
				or Hash.of(legacy_parser.data) != LEGACY_JSON_PINS[path]:
			return _failed("genuine legacy civilian source changed: " + path)
		pins[path] = LEGACY_JSON_PINS[path]
	var profiles: Dictionary = {}
	for index in range(NPC_IDS.size()):
		var row: Dictionary = raw["profiles"][index]
		if row.get("id", "") != NPC_IDS[index] or not BattleLog.QINGHE_TOWN_TEXT.has(row["name_key"]):
			return _failed("local civilian catalog identity or display name differs")
		var display_name: String = BattleLog.QINGHE_TOWN_TEXT[row["name_key"]]
		var character: Dictionary = {}
		var loadout: Dictionary = {}
		var template_hash := ""
		if row["source_kind"] == "legacy_encounter_v1":
			var legacy: Dictionary = row["legacy_source"]
			var template: EncounterSetup = Encounter.load_template(legacy["encounter_id"])
			var parsed_loadout: LoadoutDef = Loadout.from_json_string(FileAccess.get_file_as_string(legacy["loadout_path"]))
			if template == null or parsed_loadout == null:
				return _failed("genuine resident template/loadout is unavailable")
			var serialized: Dictionary = template.to_dict()
			template_hash = Hash.of(serialized)
			for unit: Dictionary in serialized["units"]:
				if unit["id"] == legacy["unit_id"] and unit["character"]["id"] == row["id"] \
						and unit["loadout_id"] == row["id"] and unit["side"] == "enemy" \
						and int(unit["qi_regen"]) == int(row["qi_regen"]):
					character = unit["character"].duplicate(true)
			loadout = parsed_loadout.to_dict()
		else:
			if row["source_kind"] != "authored_provisional_v1" or not row["legacy_source"].is_empty():
				return _failed("resident combat source kind is unsupported")
			var parsed_character: CharacterState = Character.from_dict({"id": row["id"],
				"display_name": display_name, "stats": row["authored_stats"]})
			var parsed_loadout: LoadoutDef = Loadout.from_dict({"schema_version": 1,
				"character_id": row["id"], "grade": "normal", "stance": "kill",
				"passive_id": "", "lightness_id": "", "slots": []})
			if parsed_character == null or parsed_loadout == null:
				return _failed("new authored provisional resident profile failed its public parser")
			character = parsed_character.to_dict()
			loadout = parsed_loadout.to_dict()
		if character.is_empty() or character["id"] != row["id"] or character["display_name"] != display_name \
				or loadout["character_id"] != row["id"] or not loadout["slots"].is_empty() \
				or not String(loadout["passive_id"]).is_empty() or not String(loadout["lightness_id"]).is_empty():
			return _failed("actual basic-only resident identity or source loadout differs")
		for field: String in ["skills", "statuses", "equipped_items", "traits", "tags"]:
			if not character[field].is_empty():
				return _failed("resident source has an unmapped ability or effect")
		var profile: Dictionary = row.duplicate(true)
		profile["poise"] = int(row["poise"])
		profile["qi_regen"] = int(row["qi_regen"])
		if row["source_kind"] == "authored_provisional_v1":
			profile["authored_stats"] = character["stats"].duplicate()
		profile["authored_pose"]["cell"] = [int(row["authored_pose"]["cell"][0]), int(row["authored_pose"]["cell"][1])]
		profile["character"] = character
		profile["loadout"] = loadout
		profile["display_name"] = display_name
		profile["legacy_template_hash"] = template_hash
		profiles[row["id"]] = profile
	return {"ok": true, "profiles": profiles, "catalog_hash": CATALOG_HASH,
		"source_json_pins": pins, "diagnostic": ""}


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "profiles": {}, "catalog_hash": "", "source_json_pins": {}, "diagnostic": diagnostic}
