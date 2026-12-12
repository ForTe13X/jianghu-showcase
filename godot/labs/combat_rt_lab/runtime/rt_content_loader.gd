class_name RtContentLoader
extends RefCounted
## Reads one closed, versioned RT-01 fixture/content bundle. No state, RNG, Node or save access.

const SourceAttack = preload("res://labs/combat_rt_lab/runtime/rt_source_attack_rules.gd")
const Schema = preload("res://labs/combat_rt_lab/runtime/rt_schema.gd")
const RulesetDef = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const RtSkillDefScript = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const DeckDef = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")

const DATA_ROOT: String = "res://labs/combat_rt_lab/data/"
const BUNDLE_SCHEMA_VERSION: int = 1
const FILES := ["rulesets.json", "skills.json", "decks.json", "scenarios.json"]
const ENVELOPE_KEYS := ["schema_version", "items"]


static func load_directory(directory_path: String) -> Variant:
	if not directory_path.begins_with(DATA_ROOT) or directory_path.contains(".."):
		push_error("RtContentLoader: 目录必须位于 combat_rt_lab/data 下")
		return null
	var directory := DirAccess.open(directory_path)
	if directory == null:
		push_error("RtContentLoader: 无法打开目录 '%s'" % directory_path)
		return null
	var actual_files: PackedStringArray = directory.get_files()
	actual_files.sort()
	var expected_files := PackedStringArray(FILES)
	expected_files.sort()
	if actual_files != expected_files or not directory.get_directories().is_empty():
		push_error("RtContentLoader: bundle 目录必须只含 rulesets/skills/decks/scenarios.json")
		return null
	var raw_by_kind: Dictionary = {}
	var bytes_by_name: Dictionary = {}
	for filename in FILES:
		var full_path := directory_path.path_join(filename)
		var file := FileAccess.open(full_path, FileAccess.READ)
		if file == null:
			push_error("RtContentLoader: 无法读取 '%s'" % filename)
			return null
		var bytes := file.get_buffer(file.get_length())
		if FileAccess.get_open_error() != OK or bytes.is_empty():
			push_error("RtContentLoader: '%s' 为空或读取失败" % filename)
			return null
		var parsed_json := JSON.new()
		var parse_error := parsed_json.parse(bytes.get_string_from_utf8())
		if parse_error != OK or typeof(parsed_json.data) != TYPE_DICTIONARY:
			push_error("RtContentLoader: '%s' JSON 无效或顶层不是对象（%s）" % [filename, parsed_json.get_error_message()])
			return null
		var envelope: Dictionary = parsed_json.data
		if not Schema.exact_keys(envelope, ENVELOPE_KEYS, ENVELOPE_KEYS, "%s envelope" % filename):
			return null
		var version: Variant = Schema.integer(envelope["schema_version"], BUNDLE_SCHEMA_VERSION,
			BUNDLE_SCHEMA_VERSION, "%s.schema_version" % filename)
		if version == null or typeof(envelope["items"]) != TYPE_ARRAY:
			push_error("RtContentLoader: '%s' items 必须是数组" % filename)
			return null
		var kind: String = String(filename.get_basename())
		raw_by_kind[kind] = envelope["items"]
		bytes_by_name[filename] = bytes
	return _build_bundle(raw_by_kind, bytes_by_name)


static func _build_bundle(raw: Dictionary, source_bytes: Dictionary) -> Variant:
	for kind in ["rulesets", "skills", "decks", "scenarios"]:
		if not raw.has(kind) or typeof(raw[kind]) != TYPE_ARRAY or raw[kind].is_empty():
			push_error("RtContentLoader: %s 内容必须是非空数组" % kind)
			return null
	var rulesets: Dictionary = {}
	for raw_def in raw["rulesets"]:
		var def: RtRulesetDef = RulesetDef.from_dict(raw_def)
		if def == null or rulesets.has(def.id):
			push_error("RtContentLoader: ruleset 无效或 id 重复")
			return null
		rulesets[def.id] = def
	if rulesets.size() != 1:
		push_error("RtContentLoader: RT-01 bundle 必须声明且只声明一个 ruleset")
		return null
	var ruleset: RtRulesetDef = rulesets.values()[0]
	var skills: Dictionary = {}
	for raw_def in raw["skills"]:
		var def: RtSkillDef = RtSkillDefScript.from_dict(raw_def, ruleset)
		if def == null or skills.has(def.id):
			push_error("RtContentLoader: skill 无效或 id 重复")
			return null
		skills[def.id] = def
	var decks: Dictionary = {}
	for raw_def in raw["decks"]:
		var def: RtDeckDef = DeckDef.from_dict(raw_def, rulesets, skills)
		if def == null or decks.has(def.id):
			push_error("RtContentLoader: deck 无效或 id 重复")
			return null
		var referenced_ruleset: RtRulesetDef = rulesets[def.ruleset_id]
		for card in def.cards:
			var skill: RtSkillDef = skills[card["skill_id"]]
			if skill.qi_cost > referenced_ruleset.qi_cap:
				push_error("RtContentLoader: deck 引用了超出 ruleset Qi 上限的 skill")
				return null
		decks[def.id] = def
	var scenarios: Dictionary = {}
	for raw_def in raw["scenarios"]:
		var def: RtScenarioDef = ScenarioDef.from_dict(raw_def, rulesets, decks)
		if def == null or scenarios.has(def.id):
			push_error("RtContentLoader: scenario 无效或 id 重复")
			return null
		var source_damage_diagnostic := SourceAttack.content_damage_diagnostic(def, decks, skills)
		if not source_damage_diagnostic.is_empty():
			push_error("RtContentLoader: " + source_damage_diagnostic)
			return null
		scenarios[def.id] = def
	var digest: String = _content_hash(source_bytes)
	if digest.is_empty():
		push_error("RtContentLoader: 无法计算 bundle content_hash")
		return null
	return {"schema_version": BUNDLE_SCHEMA_VERSION, "rulesets": rulesets, "skills": skills,
		"decks": decks, "scenarios": scenarios, "content_hash": digest}


static func _content_hash(source_bytes: Dictionary) -> String:
	var context := HashingContext.new()
	if context.start(HashingContext.HASH_SHA256) != OK:
		return ""
	for filename in FILES:
		if not source_bytes.has(filename):
			return ""
		var name_bytes: PackedByteArray = String(filename).to_utf8_buffer()
		var size_bytes: PackedByteArray = str(source_bytes[filename].size()).to_utf8_buffer()
		if context.update(name_bytes) != OK or context.update(PackedByteArray([0])) != OK \
				or context.update(size_bytes) != OK or context.update(PackedByteArray([0])) != OK \
				or context.update(source_bytes[filename]) != OK:
			return ""
	return context.finish().hex_encode().to_lower()
