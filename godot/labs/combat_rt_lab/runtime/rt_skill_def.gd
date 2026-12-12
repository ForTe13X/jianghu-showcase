class_name RtSkillDef
extends RefCounted

const Schema = preload("res://labs/combat_rt_lab/runtime/rt_schema.gd")
const ElementRules = preload("res://labs/combat_rt_lab/runtime/rt_damage_element_rules.gd")
const SCHEMA_VERSION: int = 8
const MAX_PROJECTILE_TICKS_PER_CELL: int = 60
const KEYS := ["schema_version", "id", "display_name", "action_kind", "qi_cost",
	"startup_ticks", "active_ticks", "recovery_ticks", "counter_window", "can_counter", "damage",
	"poise_damage", "shape", "range_cells", "rarity", "effects"]
const KEYS_V3 := ["schema_version", "id", "display_name", "action_kind", "qi_cost",
	"startup_ticks", "active_ticks", "recovery_ticks", "counter_window", "can_counter", "damage",
	"poise_damage", "shape", "range_cells", "rarity", "effects", "accuracy_mod_bp"]
const KEYS_V4 := ["schema_version", "id", "display_name", "action_kind", "qi_cost",
	"startup_ticks", "active_ticks", "recovery_ticks", "counter_window", "can_counter", "damage",
	"poise_damage", "shape", "range_cells", "rarity", "effects", "accuracy_mod_bp", "damage_element"]
const KEYS_V5 := ["schema_version", "id", "display_name", "action_kind", "qi_cost",
	"startup_ticks", "active_ticks", "recovery_ticks", "counter_window", "can_counter", "damage",
	"poise_damage", "shape", "range_cells", "rarity", "effects", "accuracy_mod_bp", "damage_element"]
const ACTION_KINDS := ["attack", "move", "defense", "support"]
const DAMAGE_CHANNELS := ["physical", "internal"]
const RARITIES := ["standard", "ultimate"]
const SHAPES := ["single_adjacent", "adjacent_all", "frontal_arc", "step_path", "line_projectile",
	"self", "target_ally", "forward_line"]

var schema_version: int = SCHEMA_VERSION
var id: String = ""
var display_name: String = ""
var action_kind: String = ""
var qi_cost: int = 0
var startup_ticks: int = 0
var active_ticks: int = 0
var recovery_ticks: int = 0
var cooldown_action_windows: int = 0
var accuracy_mod_bp: int = 0
var counter_window: Array[int] = []
var can_counter: bool = false
var damage: int = 0
var damage_channel: String = "physical"
var damage_element: String = "neutral"
var poise_damage: int = 0
var shape: String = ""
var range_cells: int = 0
var projectile_ticks_per_cell: int = 1
var step_contact: bool = false
var rarity: String = "standard"
var effects: Array = []
var lightness_profile: Dictionary = {}
var support_profile: Dictionary = {}


static func from_dict(raw: Variant, ruleset: RtRulesetDef) -> RtSkillDef:
	if typeof(raw) != TYPE_DICTIONARY:
		push_error("RtSkillDef must be an object")
		return null
	var d: Dictionary = raw
	var sv: Variant = Schema.integer(d.get("schema_version", null), 2, SCHEMA_VERSION, "skill.schema_version")
	if sv == null:
		return null
	var required_keys: Array = KEYS_V5 if int(sv) >= 5 else (
		KEYS_V4 if int(sv) == 4 else (KEYS_V3 if int(sv) == 3 else KEYS))
	if int(sv) >= 5 and d.get("shape", null) == "line_projectile":
		required_keys = required_keys + ["projectile_ticks_per_cell"]
	var allowed_keys: Array = KEYS + ["damage_channel", "cooldown_action_windows", "accuracy_mod_bp"]
	if int(sv) >= 4:
		allowed_keys.append("damage_element")
	if int(sv) >= 5:
		allowed_keys.append("projectile_ticks_per_cell")
	if int(sv) >= 6:
		allowed_keys.append("step_contact")
	if int(sv) >= 7:
		allowed_keys.append("lightness_profile")
		if d.get("shape", "") == "lightness_link":
			required_keys = required_keys + ["lightness_profile"]
	if int(sv) >= 8:
		allowed_keys.append("support_profile")
		if d.get("action_kind", "") == "support":
			required_keys = required_keys + ["support_profile"]
	if not Schema.exact_keys(raw, allowed_keys,
		required_keys, "RtSkillDef"):
		return null
	if ruleset == null:
		push_error("RtSkillDef: ruleset 不能为 null")
		return null
	if int(sv) < 3 and d.has("accuracy_mod_bp"):
		push_error("RtSkillDef: accuracy_mod_bp requires schema_version 3")
		return null
	var parsed_id: Variant = Schema.namespaced_id(d["id"], "rt.skill.", "skill.id")
	var name: Variant = Schema.nonempty_string(d["display_name"], "skill.display_name", 80)
	var action: Variant = Schema.enum_string(d["action_kind"], ACTION_KINDS, "skill.action_kind")
	var qi: Variant = Schema.integer(d["qi_cost"], 0, ruleset.qi_cap, "skill.qi_cost")
	var startup: Variant = Schema.integer(d["startup_ticks"], 1, 1000000, "skill.startup_ticks")
	var active: Variant = Schema.integer(d["active_ticks"], 1, 1000000, "skill.active_ticks")
	var recovery: Variant = Schema.integer(d["recovery_ticks"], 0, 1000000, "skill.recovery_ticks")
	var cooldown_windows: Variant = Schema.integer(d.get("cooldown_action_windows", 0),
		0, 1000000, "skill.cooldown_action_windows")
	var accuracy_mod: Variant = 0
	if int(sv) >= 3:
		accuracy_mod = Schema.integer(d.get("accuracy_mod_bp", null), -10000, 10000,
			"skill.accuracy_mod_bp")
	var parsed_damage_element: Variant = "neutral"
	if int(sv) >= 4:
		parsed_damage_element = Schema.enum_string(d.get("damage_element", null), ElementRules.ELEMENTS,
			"skill.damage_element")
	var damage_value: Variant = Schema.integer(d["damage"], 0, 1000000, "skill.damage")
	var poise: Variant = Schema.integer(d["poise_damage"], 0, 1000000, "skill.poise_damage")
	var range_value: Variant = Schema.integer(d["range_cells"], 0, 4096, "skill.range_cells")
	var shapes: Array = SHAPES.duplicate()
	if int(sv) >= 7:
		shapes.append("lightness_link")
	var parsed_shape: Variant = Schema.enum_string(d["shape"], shapes, "skill.shape")
	var parsed_projectile_ticks_per_cell: Variant = 1
	if int(sv) >= 5:
		if parsed_shape == "line_projectile":
			parsed_projectile_ticks_per_cell = Schema.integer(
				d.get("projectile_ticks_per_cell", null), 1, MAX_PROJECTILE_TICKS_PER_CELL,
				"skill.projectile_ticks_per_cell")
		elif d.has("projectile_ticks_per_cell"):
			push_error("RtSkillDef: projectile_ticks_per_cell requires shape line_projectile")
			return null
	var parsed_step_contact: Variant = _boolean(d.get("step_contact", false), "skill.step_contact")
	if parsed_step_contact == null:
		return null
	if bool(parsed_step_contact) and (String(ruleset.movement_policy) != "terrain_stairs_v1" \
			or action != "attack" or parsed_shape not in ["single_adjacent", "adjacent_all"] \
			or range_value != 1):
		push_error("RtSkillDef: step_contact requires terrain_stairs_v1 and adjacent melee")
		return null
	var rarity_value: Variant = Schema.enum_string(d["rarity"], RARITIES, "skill.rarity")
	var counter_value: Variant = _counter_window(d["counter_window"], startup)
	var can_counter_value: Variant = _boolean(d["can_counter"], "skill.can_counter")
	var damage_channel_value: Variant = Schema.enum_string(d.get("damage_channel", "physical"),
		DAMAGE_CHANNELS, "skill.damage_channel")
	var parsed_effects: Variant = _effects(d["effects"])
	for value in [sv, parsed_id, name, action, qi, startup, active, recovery, cooldown_windows,
		accuracy_mod, parsed_damage_element, damage_value, poise,
		range_value, parsed_shape, parsed_projectile_ticks_per_cell, rarity_value,
		counter_value, can_counter_value,
		damage_channel_value, parsed_effects]:
		if value == null:
			return null
	if String(parsed_damage_element) != "neutral" and not ruleset.enabled_effect_kinds.has("elemental_damage"):
		push_error("RtSkillDef: non-neutral damage_element requires the elemental_damage ruleset gate")
		return null
	if int(sv) < 3 and not parsed_effects.is_empty() \
			and String(parsed_effects[0].get("kind", "")) == "action_delay":
		push_error("RtSkillDef: action_delay requires skill schema_version 3")
		return null
	for effect: Dictionary in parsed_effects:
		if not ruleset.enabled_effect_kinds.has(String(effect["kind"])):
			push_error("RtSkillDef: ruleset '%s' 未启用效果 '%s'" % [ruleset.id, String(effect["kind"])])
			return null
	var parsed_lightness: Dictionary = {}
	if parsed_shape == "lightness_link":
		if String(ruleset.get("lightness_policy")) != "authored_link_v1" \
				or action != "move" or can_counter_value or not counter_value.is_empty() \
				or damage_value != 0 or poise != 0 or not parsed_effects.is_empty() \
				or cooldown_windows != 0 or parsed_step_contact or parsed_damage_element != "neutral" \
				or damage_channel_value != "physical" or accuracy_mod != 0 \
				or startup > 600 or active > 600 or recovery < 1 or recovery > 600:
			push_error("RtSkillDef: lightness_link requires authored_link_v1 and a pure fixed move profile")
			return null
		var lightness: Variant = d.get("lightness_profile", null)
		if typeof(lightness) != TYPE_DICTIONARY or not Schema.exact_keys(lightness,
				["ability_tag", "max_span", "max_rise", "max_drop"],
				["ability_tag", "max_span", "max_rise", "max_drop"], "skill.lightness_profile"):
			return null
		var ability: Variant = Schema.nonempty_string(lightness["ability_tag"], "skill.lightness_profile.ability_tag", 80)
		var span: Variant = Schema.integer(lightness["max_span"], 1, 8, "skill.lightness_profile.max_span")
		var rise: Variant = Schema.integer(lightness["max_rise"], 0, 1, "skill.lightness_profile.max_rise")
		var drop: Variant = Schema.integer(lightness["max_drop"], 0, 1, "skill.lightness_profile.max_drop")
		if ability == null or span == null or rise == null or drop == null or range_value != span:
			push_error("RtSkillDef: lightness range must equal its bounded max_span")
			return null
		parsed_lightness = {"ability_tag": ability, "max_span": span, "max_rise": rise, "max_drop": drop}
	elif d.has("lightness_profile"):
		push_error("RtSkillDef: lightness_profile requires shape lightness_link")
		return null
	var parsed_support: Dictionary = {}
	if d.has("support_profile"):
		if int(sv) < 8 or ruleset.schema_version < 14 or ruleset.support_policy != "self_shield_v1" \
				or action != "support" or parsed_shape != "self" or range_value != 0 \
				or damage_value != 0 or poise != 0 or not parsed_effects.is_empty() \
				or can_counter_value or not counter_value.is_empty() or accuracy_mod != 0 \
				or parsed_damage_element != "neutral" or damage_channel_value != "physical" \
				or parsed_step_contact or d.has("lightness_profile") or d.has("projectile_ticks_per_cell"):
			push_error("RtSkillDef: support requires an opted-in pure self shield profile")
			return null
		var support: Variant = d["support_profile"]
		if not Schema.exact_keys(support, ["kind", "amount"], ["kind", "amount"], "skill.support_profile"):
			return null
		var support_kind: Variant = Schema.enum_string(support["kind"], ["self_shield"], "skill.support_profile.kind")
		var support_amount: Variant = Schema.integer(support["amount"], 1, 1000000, "skill.support_profile.amount")
		if support_kind == null or support_amount == null:
			return null
		parsed_support = {"kind": support_kind, "amount": int(support_amount)}
	elif int(sv) >= 8 and action == "support":
		push_error("RtSkillDef: support schema8 requires support_profile")
		return null
	var result := RtSkillDef.new()
	result.schema_version = int(sv)
	result.id = parsed_id
	result.display_name = name
	result.action_kind = action
	result.qi_cost = qi
	result.startup_ticks = startup
	result.active_ticks = active
	result.recovery_ticks = recovery
	result.cooldown_action_windows = cooldown_windows
	result.accuracy_mod_bp = int(accuracy_mod)
	var normalized_window: Array[int] = []
	for offset in counter_value:
		normalized_window.append(int(offset))
	result.counter_window = normalized_window
	result.can_counter = can_counter_value
	result.damage = damage_value
	result.damage_channel = damage_channel_value
	result.damage_element = String(parsed_damage_element)
	result.poise_damage = poise
	result.shape = parsed_shape
	result.range_cells = range_value
	result.projectile_ticks_per_cell = int(parsed_projectile_ticks_per_cell)
	result.step_contact = bool(parsed_step_contact)
	result.rarity = rarity_value
	result.effects = parsed_effects
	result.lightness_profile = parsed_lightness
	result.support_profile = parsed_support
	return result


static func _boolean(value: Variant, label: String) -> Variant:
	if typeof(value) != TYPE_BOOL:
		push_error("%s 必须是布尔值" % label)
		return null
	return bool(value)


static func _counter_window(value: Variant, startup: Variant) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("skill.counter_window 必须是 [] 或 [start,end]")
		return null
	if value.is_empty():
		return []
	if value.size() != 2:
		push_error("skill.counter_window 必须是 [] 或 [start,end]")
		return null
	var start: Variant = Schema.integer(value[0], 0, 1000000, "skill.counter_window.start")
	var end: Variant = Schema.integer(value[1], 1, 1000000, "skill.counter_window.end")
	if start == null or end == null:
		return null
	if int(start) >= int(end) or int(end) > int(startup):
		push_error("skill.counter_window 必须满足 0 <= start < end <= startup_ticks（半开区间）")
		return null
	return [int(start), int(end)]


static func _effects(value: Variant) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("skill.effects 必须是数组")
		return null
	if value.is_empty():
		return []
	if value.size() != 1 or not Schema.exact_keys(value[0], ["kind", "duration_ticks", "chance_bp"],
		["kind", "duration_ticks"], "skill.effects[0]"):
		push_error("skill.effects 目前只接受一个已实现的 control 效果")
		return null
	var effect: Dictionary = value[0]
	if not ["root", "stun", "action_delay"].has(effect.get("kind")):
		push_error("skill.effects[0].kind 目前只支持 root、stun 或 action_delay")
		return null
	var duration: Variant = Schema.integer(effect.get("duration_ticks"), 1, 60,
		"skill.effects[0].duration_ticks")
	var chance_bp: Variant = Schema.integer(effect.get("chance_bp", 10000), 0, 10000,
		"skill.effects[0].chance_bp")
	if duration == null or chance_bp == null:
		return null
	return [{"kind": String(effect["kind"]), "duration_ticks": int(duration),
		"chance_bp": int(chance_bp)}]


static func effects_are_supported(value: Variant) -> bool:
	if typeof(value) != TYPE_ARRAY:
		return false
	if value.is_empty():
		return true
	if value.size() != 1 or typeof(value[0]) != TYPE_DICTIONARY:
		return false
	var effect: Dictionary = value[0]
	return ["root", "stun", "action_delay"].has(effect.get("kind")) \
		and typeof(effect.get("duration_ticks")) == TYPE_INT \
		and int(effect["duration_ticks"]) >= 1 and int(effect["duration_ticks"]) <= 60 \
		and typeof(effect.get("chance_bp")) == TYPE_INT \
		and int(effect["chance_bp"]) >= 0 and int(effect["chance_bp"]) <= 10000


func to_dict() -> Dictionary:
	var result := {"schema_version": schema_version, "id": id, "display_name": display_name,
		"action_kind": action_kind, "qi_cost": qi_cost, "startup_ticks": startup_ticks,
		"active_ticks": active_ticks, "recovery_ticks": recovery_ticks,
		"counter_window": counter_window.duplicate(), "can_counter": can_counter,
		"damage": damage, "poise_damage": poise_damage, "shape": shape,
		"range_cells": range_cells, "rarity": rarity, "effects": effects.duplicate(true)}
	if damage_channel != "physical":
		result["damage_channel"] = damage_channel
	if cooldown_action_windows > 0:
		result["cooldown_action_windows"] = cooldown_action_windows
	if schema_version >= 3:
		result["accuracy_mod_bp"] = accuracy_mod_bp
	if schema_version >= 4:
		result["damage_element"] = damage_element
	if schema_version >= 5 and shape == "line_projectile":
		result["projectile_ticks_per_cell"] = projectile_ticks_per_cell
	if schema_version >= 6 and step_contact:
		result["step_contact"] = true
	if schema_version >= 7 and shape == "lightness_link":
		result["lightness_profile"] = lightness_profile.duplicate(true)
	if schema_version >= 8 and action_kind == "support":
		result["support_profile"] = support_profile.duplicate(true)
	return result
