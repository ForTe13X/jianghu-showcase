class_name SkeletonMartialBuildCatalog
extends RefCounted
## Authored build capabilities. Reading this catalog grants no ownership.

const PATH := "res://labs/skeleton_lab/build/martial_catalog_v1.json"
const PATH_V2 := "res://labs/skeleton_lab/build/martial_catalog_v2.json"
const LIGHTNESS_SKILL_ID := "skill.lightness.zhuifeng_zong"
const LIGHTNESS_PROFILE_KEYS := ["rt_skill_id", "qi_cost", "startup_ticks", "active_ticks",
	"recovery_ticks", "ability_tag", "max_span", "max_rise", "max_drop"]
const MOD_KEYS := ["shield_amount", "startup_ticks", "recovery_ticks"]


static func load_catalog(path: String = PATH) -> Dictionary:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return _failed("martial catalog is unavailable")
	var parser := JSON.new()
	if parser.parse(file.get_as_text()) != OK:
		return _failed("martial catalog JSON is invalid")
	var normalized: Variant = _normalize(parser.data)
	return parse(normalized)


static func parse(raw: Variant) -> Dictionary:
	if not exact(raw, ["schema_version", "id", "techniques", "mindlaws", "meridian_graph", "support_profiles"]) \
			or typeof(raw["schema_version"]) != TYPE_INT or raw["schema_version"] != 1 or raw["id"] != "build.qinghe.martial_v1":
		return _failed("martial catalog shape/version is invalid")
	var techniques: Dictionary = {}
	var mindlaws: Dictionary = {}
	for section: String in ["techniques", "mindlaws"]:
		if not raw[section] is Array or raw[section].is_empty() or raw[section].size() > 4096:
			return _failed("martial catalog section is invalid: " + section)
		for row: Variant in raw[section]:
			var keys: Array = ["id", "label", "baseline", "action_kind", "rarity", "default_target_option_id", "target_option_ids", "condition_option_ids", "visual_key"] \
				if section == "techniques" else ["id", "label", "baseline", "skill_mods", "reactions_by_role", "visual_key"]
			if not exact(row, keys) or not text_id(row["id"], "skill." if section == "techniques" else "mindlaw.") \
					or not row["label"] is String or row["label"].is_empty() or not row["visual_key"] is String \
					or typeof(row["baseline"]) != TYPE_BOOL:
				return _failed("martial catalog row is invalid: " + section)
			var index: Dictionary = techniques if section == "techniques" else mindlaws
			if index.has(row["id"]):
				return _failed("martial catalog has duplicate identity")
			if section == "techniques":
				if not ["attack", "support"].has(row["action_kind"]) or not ["standard", "ultimate"].has(row["rarity"]) \
						or not string_list(row["target_option_ids"], 4, true) or not string_list(row["condition_option_ids"], 16, true) \
						or not row["target_option_ids"].has(row["default_target_option_id"]):
					return _failed("martial technique choices are invalid")
				for option: String in row["target_option_ids"]:
					if not ["", "nearest_enemy", "lowest_hp_enemy", "priority_controller"].has(option):
						return _failed("martial target option has no RT mapping")
				if row["action_kind"] == "support" and (row["target_option_ids"] != [""] or not row["condition_option_ids"].is_empty()):
					return _failed("self support cannot select enemy policies")
			else:
				if not mods_valid(row["skill_mods"]) or not exact(row["reactions_by_role"], ["main", "sub"]):
					return _failed("mindlaw source modifiers/roles are invalid")
				for role: String in ["main", "sub"]:
					if not row["reactions_by_role"][role] is Array or row["reactions_by_role"][role].size() > 16:
						return _failed("mindlaw reaction list is invalid")
					var reactions_seen: Dictionary = {}
					for reaction: Variant in row["reactions_by_role"][role]:
						if not _reaction_valid(reaction, row["id"]) or reactions_seen.has(reaction["reaction_id"]):
							return _failed("mindlaw reaction source/identity is invalid")
						reactions_seen[reaction["reaction_id"]] = true
			index[row["id"]] = row.duplicate(true)
	var graph: Variant = raw["meridian_graph"]
	if not exact(graph, ["id", "label", "root_id", "nodes"]) or not text_id(graph["id"], "meridian.") \
			or not text_id(graph["root_id"], "meridian.") or not graph["label"] is String \
			or not graph["nodes"] is Array or graph["nodes"].size() > 64:
		return _failed("meridian graph is invalid")
	var node_ids: Array = []
	for node: Variant in graph["nodes"]:
		if not exact(node, ["id", "label", "position", "exclusive_group", "skill_mods", "visual_key"]) \
				or not text_id(node["id"], "meridian.") or node_ids.has(node["id"]) \
				or not node["label"] is String or not node["exclusive_group"] is String or not node["visual_key"] is String \
				or not node["position"] is Array or node["position"].size() != 2 or not mods_valid(node["skill_mods"]):
			return _failed("meridian node is invalid")
		for coordinate: Variant in node["position"]:
			if typeof(coordinate) != TYPE_INT or coordinate < 0 or coordinate > 64:
				return _failed("meridian layout coordinate is invalid")
		node_ids.append(node["id"])
	if not raw["support_profiles"] is Dictionary:
		return _failed("support profiles must be a dictionary")
	for source_id: Variant in raw["support_profiles"]:
		var profile: Variant = raw["support_profiles"][source_id]
		if not techniques.has(source_id) or techniques[source_id]["action_kind"] != "support" \
				or not exact(profile, ["rt_skill_id", "qi_cost", "startup_ticks", "active_ticks", "recovery_ticks", "shield_amount"]) \
				or not text_id(profile["rt_skill_id"], "rt.skill."):
			return _failed("support source profile is invalid")
		for key: String in ["qi_cost", "startup_ticks", "active_ticks", "recovery_ticks", "shield_amount"]:
			if typeof(profile[key]) != TYPE_INT or profile[key] < (0 if key == "qi_cost" else 1) or profile[key] > 1000000:
				return _failed("support source integer is out of range")
	return {"ok": true, "content_hash": StateHash.of(raw), "techniques": techniques,
		"mindlaws": mindlaws, "meridian_graph": graph.duplicate(true),
		"support_profiles": raw["support_profiles"].duplicate(true), "diagnostic": ""}


## Explicit new source. Default load_catalog/parse and their result/hash stay v1.
static func load_v2(path: String = PATH_V2) -> Dictionary:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null: return _failed("martial v2 catalog is unavailable")
	var parser := JSON.new()
	if parser.parse(file.get_as_text()) != OK: return _failed("martial v2 catalog JSON is invalid")
	return parse_v2(_normalize(parser.data))


static func parse_v2(raw: Variant) -> Dictionary:
	if not exact(raw, ["schema_version", "id", "techniques", "mindlaws", "meridian_graph",
			"support_profiles", "lightness_profiles"]) or typeof(raw["schema_version"]) != TYPE_INT \
			or raw["schema_version"] != 2 or raw["id"] != "build.qinghe.martial_v2" \
			or not raw["techniques"] is Array or raw["techniques"].size() > 4096 \
			or not exact(raw["lightness_profiles"], [LIGHTNESS_SKILL_ID]):
		return _failed("martial v2 catalog shape/version is invalid")
	var carrier: Dictionary = raw.duplicate(true)
	carrier["schema_version"] = 1
	carrier["id"] = "build.qinghe.martial_v1"
	carrier.erase("lightness_profiles")
	carrier["techniques"] = []
	var lightness: Dictionary = {}
	for row: Variant in raw["techniques"]:
		if row is Dictionary and row.get("action_kind", "") == "move":
			if not lightness.is_empty() or not exact(row, ["id", "label", "baseline", "action_kind",
					"rarity", "default_target_option_id", "target_option_ids", "condition_option_ids", "visual_key"]) \
					or row["id"] != LIGHTNESS_SKILL_ID or typeof(row["baseline"]) != TYPE_BOOL \
					or row["baseline"] or row["rarity"] != "standard" or not row["label"] is String \
					or row["label"].is_empty() or not row["visual_key"] is String \
					or row["default_target_option_id"] != "" or row["target_option_ids"] != [""] \
					or row["condition_option_ids"] != []:
				return _failed("lightness requires one learned move with explicit link targeting")
			lightness = row.duplicate(true)
		else:
			if row is Dictionary and row.get("id", "") == LIGHTNESS_SKILL_ID:
				return _failed("lightness identity cannot become an attack or support technique")
			carrier["techniques"].append(row)
	if lightness.is_empty() or not _lightness_profile_valid(raw["lightness_profiles"][LIGHTNESS_SKILL_ID]):
		return _failed("lightness source profile is absent or outside the admitted traversal grammar")
	var parsed := parse(carrier)
	if not parsed["ok"]: return parsed
	parsed["techniques"][LIGHTNESS_SKILL_ID] = lightness
	parsed["lightness_profiles"] = raw["lightness_profiles"].duplicate(true)
	parsed["content_hash"] = StateHash.of(raw)
	return parsed


static func lightness_profile(catalog: Dictionary, source_skill_id: String) -> Dictionary:
	var profiles: Variant = catalog.get("lightness_profiles", {})
	if not catalog.get("ok", false) or not profiles is Dictionary \
			or source_skill_id != LIGHTNESS_SKILL_ID or not profiles.has(source_skill_id) \
			or not _lightness_profile_valid(profiles[source_skill_id]):
		return {}
	return profiles[source_skill_id].duplicate(true)


static func _lightness_profile_valid(profile: Variant) -> bool:
	if not exact(profile, LIGHTNESS_PROFILE_KEYS) \
			or profile["rt_skill_id"] != "rt.skill.escort_zhuifeng_v1" or profile["ability_tag"] != "zhuifeng":
		return false
	for key: String in ["qi_cost", "startup_ticks", "active_ticks", "recovery_ticks"]:
		if typeof(profile[key]) != TYPE_INT or profile[key] < (0 if key == "qi_cost" else 1) or profile[key] > 1000000:
			return false
	return (typeof(profile["max_span"]) == TYPE_INT and profile["max_span"] >= 1 and profile["max_span"] <= 8
		and typeof(profile["max_rise"]) == TYPE_INT and profile["max_rise"] in [0, 1]
		and typeof(profile["max_drop"]) == TYPE_INT and profile["max_drop"] in [0, 1])


static func _reaction_valid(value: Variant, source_id: String) -> bool:
	if not exact(value, ["reaction_id", "source_kind", "source_id", "order", "trigger", "effect_kind", "amount", "charges_per_battle"]) \
			or value["source_kind"] != "mindlaw" or value["source_id"] != source_id \
			or not text_id(value["reaction_id"], source_id + ".") or value["trigger"] != "on_hit_taken" or value["effect_kind"] != "shield":
		return false
	for key: String in ["amount", "charges_per_battle", "order"]:
		if typeof(value[key]) != TYPE_INT or value[key] < (0 if key == "order" else 1) or value[key] > 1000000:
			return false
	return true


static func mods_valid(value: Variant) -> bool:
	if not value is Dictionary or value.size() > 64:
		return false
	for skill_id: Variant in value:
		if not text_id(skill_id, "skill.") or not value[skill_id] is Dictionary or value[skill_id].is_empty():
			return false
		for key: Variant in value[skill_id]:
			if not MOD_KEYS.has(key) or typeof(value[skill_id][key]) != TYPE_INT or value[skill_id][key] < -10000 or value[skill_id][key] > 10000:
				return false
	return true


static func exact(value: Variant, keys: Array) -> bool:
	if not value is Dictionary or value.size() != keys.size():
		return false
	for key: Variant in value:
		if typeof(key) != TYPE_STRING:
			return false
	for key: Variant in keys:
		if not value.has(key):
			return false
	return true


static func text_id(value: Variant, prefix: String) -> bool:
	if not value is String or value.length() > 160 or not value.begins_with(prefix) or value.length() <= prefix.length() or value.ends_with(".") or value.contains(".."):
		return false
	for segment: String in value.split("."):
		if segment.is_empty() or segment.unicode_at(0) < 97 or segment.unicode_at(0) > 122:
			return false
		for code: int in segment.to_ascii_buffer():
			if not ((code >= 97 and code <= 122) or (code >= 48 and code <= 57) or code == 95):
				return false
	return true


static func string_list(value: Variant, limit: int, allow_empty: bool = false) -> bool:
	if not value is Array or value.size() > limit:
		return false
	var seen: Dictionary = {}
	for entry: Variant in value:
		if not entry is String or entry.length() > 160 or (entry.is_empty() and not allow_empty) or seen.has(entry):
			return false
		seen[entry] = true
	return true


static func _normalize(value: Variant) -> Variant:
	if typeof(value) == TYPE_FLOAT:
		if not is_finite(value) or value != floor(value) or absf(value) > 9007199254740991.0:
			return null
		return int(value)
	if value is Array:
		var result: Array = []
		for item: Variant in value:
			var normalized: Variant = _normalize(item)
			if normalized == null:
				return null
			result.append(normalized)
		return result
	if value is Dictionary:
		var result: Dictionary = {}
		for key: Variant in value:
			if not key is String:
				return null
			var normalized: Variant = _normalize(value[key])
			if normalized == null:
				return null
			result[key] = normalized
		return result
	return value


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "diagnostic": diagnostic}
