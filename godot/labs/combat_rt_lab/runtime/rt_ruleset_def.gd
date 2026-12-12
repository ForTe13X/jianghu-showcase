class_name RtRulesetDef
extends RefCounted

const Schema = preload("res://labs/combat_rt_lab/runtime/rt_schema.gd")
const SCHEMA_VERSION: int = 21
const KEYS_V1 := ["schema_version", "id", "version", "tick_rate_hz", "qi_cap",
	"deck_size", "draft_offer_size", "draft_select_count", "prepared_limit", "draft_period_ticks",
	"move_ticks_per_cell", "board_cell_limit", "enabled_effect_kinds"]
const KEYS_V2 := ["schema_version", "id", "version", "tick_rate_hz", "qi_cap",
	"deck_size", "draft_offer_size", "draft_select_count", "prepared_limit", "draft_period_ticks",
	"move_ticks_per_cell", "board_cell_limit", "enabled_effect_kinds",
	"qi_regen_interval_ticks", "qi_regen_amount"]
const KEYS_V3 := ["schema_version", "id", "version", "tick_rate_hz", "qi_cap",
	"deck_size", "draft_offer_size", "draft_select_count", "prepared_limit", "draft_period_ticks",
	"move_ticks_per_cell", "board_cell_limit", "enabled_effect_kinds", "hit_chance_policy"]
const KEYS_V3_ALLOWED := ["schema_version", "id", "version", "tick_rate_hz", "qi_cap",
	"deck_size", "draft_offer_size", "draft_select_count", "prepared_limit", "draft_period_ticks",
	"move_ticks_per_cell", "board_cell_limit", "enabled_effect_kinds", "hit_chance_policy",
	"qi_regen_interval_ticks", "qi_regen_amount"]
const KEYS_V4 := ["schema_version", "id", "version", "tick_rate_hz", "qi_cap",
	"deck_size", "draft_offer_size", "draft_select_count", "prepared_limit", "draft_period_ticks",
	"move_ticks_per_cell", "board_cell_limit", "enabled_effect_kinds", "hit_chance_policy",
	"action_speed_policy", "action_speed_reference"]
const KEYS_V4_ALLOWED := ["schema_version", "id", "version", "tick_rate_hz", "qi_cap",
	"deck_size", "draft_offer_size", "draft_select_count", "prepared_limit", "draft_period_ticks",
	"move_ticks_per_cell", "board_cell_limit", "enabled_effect_kinds", "hit_chance_policy",
	"action_speed_policy", "action_speed_reference", "qi_regen_interval_ticks", "qi_regen_amount"]
const KEYS_V5 := KEYS_V4
const KEYS_V5_ALLOWED := KEYS_V4_ALLOWED
const KEYS_V6 := KEYS_V5
const KEYS_V6_ALLOWED := KEYS_V5_ALLOWED
const KEYS_V7 := KEYS_V6
const KEYS_V7_ALLOWED := KEYS_V6_ALLOWED
const KEYS_V8 := ["schema_version", "id", "version", "tick_rate_hz", "qi_cap",
	"deck_size", "draft_offer_size", "draft_select_count", "prepared_limit", "draft_period_ticks",
	"move_ticks_per_cell", "board_cell_limit", "enabled_effect_kinds", "hit_chance_policy",
	"action_speed_policy", "action_speed_reference", "legacy_turn_ticks"]
const KEYS_V8_ALLOWED := ["schema_version", "id", "version", "tick_rate_hz", "qi_cap",
	"deck_size", "draft_offer_size", "draft_select_count", "prepared_limit", "draft_period_ticks",
	"move_ticks_per_cell", "board_cell_limit", "enabled_effect_kinds", "hit_chance_policy",
	"action_speed_policy", "action_speed_reference", "legacy_turn_ticks",
	"qi_regen_interval_ticks", "qi_regen_amount"]
const KEYS_V9 := ["schema_version", "id", "version", "tick_rate_hz", "qi_cap",
	"deck_size", "draft_offer_size", "draft_select_count", "prepared_limit", "draft_period_ticks",
	"move_ticks_per_cell", "board_cell_limit", "enabled_effect_kinds", "hit_chance_policy",
	"action_speed_policy", "action_speed_reference", "legacy_turn_ticks",
	"movement_policy", "minimum_walk_ticks"]
const KEYS_V9_ALLOWED := ["schema_version", "id", "version", "tick_rate_hz", "qi_cap",
	"deck_size", "draft_offer_size", "draft_select_count", "prepared_limit", "draft_period_ticks",
	"move_ticks_per_cell", "board_cell_limit", "enabled_effect_kinds", "hit_chance_policy",
	"action_speed_policy", "action_speed_reference", "legacy_turn_ticks",
	"qi_regen_interval_ticks", "qi_regen_amount", "movement_policy", "minimum_walk_ticks"]
const KEYS_V10 := KEYS_V9
const KEYS_V10_ALLOWED := KEYS_V9_ALLOWED
const EFFECT_KINDS_V5 := ["root", "stun", "action_delay", "shield_on_hit", "shield_on_hp_below",
	"qi_steal", "guaranteed_crit"]
const EFFECT_KINDS_V6 := ["root", "stun", "action_delay", "shield_on_hit", "shield_on_hp_below",
	"qi_steal", "guaranteed_crit", "elemental_damage"]
const EFFECT_KINDS_V7 := ["root", "stun", "action_delay", "shield_on_hit", "shield_on_hp_below",
	"qi_steal", "guaranteed_crit", "elemental_damage", "flat_damage_reduction"]
const EFFECT_KINDS := ["root", "stun", "action_delay", "shield_on_hit", "shield_on_hp_below",
	"qi_steal", "guaranteed_crit", "elemental_damage", "flat_damage_reduction",
	"control_toughness"]

var schema_version: int = SCHEMA_VERSION
var id: String = ""
var version: int = 0
var tick_rate_hz: int = 0
var qi_cap: int = 0
var deck_size: int = 0
var draft_offer_size: int = 0
var draft_select_count: int = 0
var prepared_limit: int = 0
var draft_period_ticks: int = 0
var move_ticks_per_cell: int = 0
var board_cell_limit: int = 0
var enabled_effect_kinds: Array[String] = []
var qi_regen_interval_ticks: int = 0
var qi_regen_amount: int = 0
var hit_chance_policy: String = "none"
var action_speed_policy: String = "none"
var action_speed_reference: int = 0
var legacy_turn_ticks: int = 0
var movement_policy: String = "fixed"
var minimum_walk_ticks: int = 0
var lightness_policy: String = "none"
var movement_commit_policy: String = "end_step"
var support_policy: String = "none"
var passive_reaction_policy: String = "single_v1"
var civilian_retaliation_policy: String = "none"
var npc_action_policy: String = "none"
var civil_response_policy: String = "none"
var civil_participation_policy: String = "none"
var civil_precontact_policy: String = "none"


static func from_dict(raw: Variant) -> RtRulesetDef:
	if typeof(raw) != TYPE_DICTIONARY:
		push_error("RtRulesetDef must be an object")
		return null
	var d: Dictionary = raw
	var sv: Variant = Schema.integer(d.get("schema_version", null), 1, SCHEMA_VERSION, "ruleset.schema_version")
	if sv == null:
		return null
	var allowed_keys: Array = KEYS_V1
	var required_keys: Array = KEYS_V1
	match int(sv):
		2:
			allowed_keys = KEYS_V2
			required_keys = KEYS_V2
		3:
			allowed_keys = KEYS_V3_ALLOWED
			required_keys = KEYS_V3
		4:
			allowed_keys = KEYS_V4_ALLOWED
			required_keys = KEYS_V4
		5:
			allowed_keys = KEYS_V5_ALLOWED
			required_keys = KEYS_V5
		6:
			allowed_keys = KEYS_V6_ALLOWED
			required_keys = KEYS_V6
		7:
			allowed_keys = KEYS_V7_ALLOWED
			required_keys = KEYS_V7
		8:
			allowed_keys = KEYS_V8_ALLOWED
			required_keys = KEYS_V8
		9:
			allowed_keys = KEYS_V9_ALLOWED
			required_keys = KEYS_V9
		10:
			allowed_keys = KEYS_V10_ALLOWED
			required_keys = KEYS_V10
		11:
			allowed_keys = KEYS_V10_ALLOWED + ["lightness_policy"]
			required_keys = KEYS_V10 + ["lightness_policy"]
		12, 13:
			allowed_keys = KEYS_V10_ALLOWED + ["lightness_policy", "movement_commit_policy"]
			required_keys = KEYS_V10 + ["lightness_policy", "movement_commit_policy"]
		14, 15:
			allowed_keys = KEYS_V10_ALLOWED + ["lightness_policy", "movement_commit_policy", "support_policy", "passive_reaction_policy"]
			required_keys = KEYS_V10 + ["lightness_policy", "movement_commit_policy", "support_policy", "passive_reaction_policy"]
		16:
			allowed_keys = KEYS_V10_ALLOWED + ["lightness_policy", "movement_commit_policy", "support_policy", "passive_reaction_policy", "civilian_retaliation_policy"]
			required_keys = KEYS_V10 + ["lightness_policy", "movement_commit_policy", "support_policy", "passive_reaction_policy", "civilian_retaliation_policy"]
		17, 18, 19, 20, 21:
			allowed_keys = KEYS_V10_ALLOWED + ["lightness_policy", "movement_commit_policy", "support_policy", "passive_reaction_policy", "civilian_retaliation_policy", "npc_action_policy"]
			required_keys = KEYS_V10 + ["lightness_policy", "movement_commit_policy", "support_policy", "passive_reaction_policy", "civilian_retaliation_policy", "npc_action_policy"]
	if int(sv) >= 18:
		allowed_keys = allowed_keys + ["civil_response_policy"]
		required_keys = required_keys + ["civil_response_policy"]
	if int(sv) >= 19:
		allowed_keys = allowed_keys + ["civil_participation_policy"]
		required_keys = required_keys + ["civil_participation_policy"]
	if int(sv) >= 21:
		allowed_keys = allowed_keys + ["civil_precontact_policy"]
		required_keys = required_keys + ["civil_precontact_policy"]
	if not Schema.exact_keys(raw, allowed_keys, required_keys, "RtRulesetDef"):
		return null
	var parsed_id: Variant = Schema.namespaced_id(d["id"], "rt.ruleset.", "ruleset.id")
	var version_value: Variant = Schema.integer(d["version"], 1, 1000000, "ruleset.version")
	var rate: Variant = Schema.integer(d["tick_rate_hz"], 1, 240, "ruleset.tick_rate_hz")
	var qi: Variant = Schema.integer(d["qi_cap"], 0, 1000000, "ruleset.qi_cap")
	var deck: Variant = Schema.integer(d["deck_size"], 1, 64, "ruleset.deck_size")
	var offers: Variant = Schema.integer(d["draft_offer_size"], 0, 64, "ruleset.draft_offer_size")
	var select_count: Variant = Schema.integer(d["draft_select_count"], 0, 64, "ruleset.draft_select_count")
	var prepared: Variant = Schema.integer(d["prepared_limit"], 1, 64, "ruleset.prepared_limit")
	var interval: Variant = Schema.integer(d["draft_period_ticks"], 1, 10000000, "ruleset.draft_period_ticks")
	var move_ticks: Variant = Schema.integer(d["move_ticks_per_cell"], 1, 1000000, "ruleset.move_ticks_per_cell")
	var cells: Variant = Schema.integer(d["board_cell_limit"], 1, 4096, "ruleset.board_cell_limit")
	var effect_kinds: Array = (EFFECT_KINDS + ["source_low_hp_attack"]) if int(sv) >= 13 else (EFFECT_KINDS if int(sv) >= 8 else (EFFECT_KINDS_V7 if int(sv) >= 7 else (
		EFFECT_KINDS_V6 if int(sv) >= 6 else EFFECT_KINDS_V5)))
	var effects: Variant = Schema.string_array(d["enabled_effect_kinds"], effect_kinds,
		"ruleset.enabled_effect_kinds")
	var regen_interval: Variant = 0
	var regen_amount: Variant = 0
	var hit_policy: Variant = ""
	if int(sv) == 2:
		regen_interval = Schema.integer(d["qi_regen_interval_ticks"], 1, 10000000,
			"ruleset.qi_regen_interval_ticks")
		regen_amount = Schema.integer(d["qi_regen_amount"], 1, 1000000,
			"ruleset.qi_regen_amount")
	elif int(sv) >= 3 and (d.has("qi_regen_interval_ticks") or d.has("qi_regen_amount")):
		if not d.has("qi_regen_interval_ticks") or not d.has("qi_regen_amount"):
			push_error("RtRulesetDef: Qi recovery fields must be supplied together")
			return null
		regen_interval = Schema.integer(d["qi_regen_interval_ticks"], 1, 10000000,
			"ruleset.qi_regen_interval_ticks")
		regen_amount = Schema.integer(d["qi_regen_amount"], 1, 1000000,
			"ruleset.qi_regen_amount")
	if int(sv) >= 3:
		hit_policy = Schema.enum_string(d["hit_chance_policy"],
			PackedStringArray(["none", "legacy_skill_evasion_v1"]), "ruleset.hit_chance_policy")
	var speed_policy: Variant = "none"
	var speed_reference: Variant = 0
	if int(sv) >= 4:
		var speed_choices := PackedStringArray(["none", "source_ratio_v1"])
		if int(sv) >= 15:
			speed_choices.append("source_ratio_cumulative_positive_v2")
		speed_policy = Schema.enum_string(d["action_speed_policy"],
			speed_choices, "ruleset.action_speed_policy")
		speed_reference = Schema.integer(d["action_speed_reference"], 0, 1000000,
			"ruleset.action_speed_reference")
	var parsed_legacy_turn_ticks: Variant = 0
	if int(sv) >= 8:
		parsed_legacy_turn_ticks = Schema.integer(d["legacy_turn_ticks"], 1, 1000000,
			"ruleset.legacy_turn_ticks")
	var parsed_movement_policy: Variant = "fixed"
	var parsed_minimum_walk_ticks: Variant = 0
	var parsed_lightness_policy: Variant = "none"
	var parsed_commit_policy: Variant = "end_step"
	if int(sv) >= 12:
		parsed_commit_policy = Schema.enum_string(d["movement_commit_policy"],
			PackedStringArray(["end_step", "midpoint_v1"]), "ruleset.movement_commit_policy")
		if parsed_commit_policy == null:
			return null
	if int(sv) >= 11:
		parsed_lightness_policy = Schema.enum_string(d["lightness_policy"],
			PackedStringArray(["none", "authored_link_v1"]), "ruleset.lightness_policy")
		if parsed_lightness_policy == null:
			return null
	if int(sv) >= 9:
		var movement_choices := PackedStringArray(["fixed", "terrain_average_v1"])
		if int(sv) >= 10:
			movement_choices.append("terrain_stairs_v1")
		parsed_movement_policy = Schema.enum_string(d["movement_policy"],
			movement_choices, "ruleset.movement_policy")
		parsed_minimum_walk_ticks = Schema.integer(d["minimum_walk_ticks"], 0, 1000000,
			"ruleset.minimum_walk_ticks")
	for value in [sv, parsed_id, version_value, rate, qi, deck, offers, select_count, prepared, interval, move_ticks, cells, effects]:
		if value == null:
			return null
	if regen_interval == null or regen_amount == null or int(regen_amount) > int(qi):
		push_error("RtRulesetDef: Qi recovery exceeds the ruleset cap")
		return null
	if hit_policy == null or speed_policy == null or speed_reference == null \
			or parsed_legacy_turn_ticks == null or parsed_movement_policy == null \
			or parsed_minimum_walk_ticks == null:
		return null
	if String(parsed_movement_policy) == "fixed" and int(parsed_minimum_walk_ticks) != 0:
		push_error("RtRulesetDef: fixed movement requires minimum_walk_ticks zero")
		return null
	if parsed_lightness_policy == "authored_link_v1" and parsed_movement_policy != "terrain_stairs_v1":
		push_error("RtRulesetDef: authored_link_v1 requires terrain_stairs_v1")
		return null
	if String(parsed_movement_policy) != "fixed" and int(parsed_minimum_walk_ticks) < 1:
		push_error("RtRulesetDef: %s requires positive minimum_walk_ticks" % String(parsed_movement_policy))
		return null
	if String(speed_policy) != "none" and int(speed_reference) < 1:
		push_error("RtRulesetDef: %s requires a positive action_speed_reference" % String(speed_policy))
		return null
	if String(speed_policy) == "none" and int(speed_reference) != 0:
		push_error("RtRulesetDef: action_speed_reference must be zero when action_speed_policy is none")
		return null
	if effects.has("control_toughness") and int(parsed_legacy_turn_ticks) < 1:
		push_error("RtRulesetDef: control_toughness requires a positive legacy_turn_ticks interval")
		return null
	if int(sv) < 3 and effects.has("action_delay"):
		push_error("RtRulesetDef: action_delay requires ruleset schema_version 3")
		return null
	if int(sv) < 5 and effects.has("guaranteed_crit"):
		push_error("RtRulesetDef: guaranteed_crit requires ruleset schema_version 5")
		return null
	if int(select_count) > int(prepared) or int(prepared) > int(deck) \
			or int(offers) < int(select_count) or int(offers) > int(deck):
		push_error("RtRulesetDef: 理招候选/选择/预备/牌组数量关系非法")
		return null
	var parsed_support: Variant = "none"
	var parsed_reactions: Variant = "single_v1"
	if int(sv) >= 14:
		parsed_support = Schema.enum_string(d["support_policy"], ["none", "self_shield_v1"], "ruleset.support_policy")
		parsed_reactions = Schema.enum_string(d["passive_reaction_policy"], ["single_v1", "ordered_sources_v1"], "ruleset.passive_reaction_policy")
		if parsed_support == null or parsed_reactions == null:
			return null
	var retaliation: Variant = "none"
	if int(sv) >= 16:
		retaliation = Schema.enum_string(d["civilian_retaliation_policy"],
			["none", "player_offensive_start_v1"], "ruleset.civilian_retaliation_policy")
		if retaliation == null:
			return null
	var npc_policy: Variant = "none"
	if int(sv) >= 17:
		var choices: Array = ["none", "flat_roles_ready_v1"]
		if int(sv) >= 20: choices.append("spatial_commit_v1")
		npc_policy = Schema.enum_string(d["npc_action_policy"], choices, "ruleset.npc_action_policy")
		if npc_policy == null:
			return null
	if npc_policy == "spatial_commit_v1" and (parsed_lightness_policy != "authored_link_v1" \
			or parsed_movement_policy != "terrain_stairs_v1" or parsed_commit_policy != "midpoint_v1"):
		push_error("spatial_commit_v1 requires authored spatial ground and midpoint movement")
		return null
	var response_policy: Variant = "none"
	if int(sv) >= 18:
		response_policy = Schema.enum_string(d["civil_response_policy"], ["none", "physical_report_v1"], "ruleset.civil_response_policy")
		if response_policy == null:
			return null
		if response_policy != "none" and (retaliation != "player_offensive_start_v1" or npc_policy != "flat_roles_ready_v1" or parsed_movement_policy != "fixed" or parsed_lightness_policy != "none"):
			push_error("physical response requires flat, fixed, ready civilian rules")
			return null
	var participation_policy: Variant = "none"
	if int(sv) >= 19:
		participation_policy = Schema.enum_string(d["civil_participation_policy"], ["none", "neutral_retaliation_v1"], "ruleset.civil_participation_policy")
		if participation_policy == null: return null
		if participation_policy != "none" and (response_policy != "none" or retaliation != "player_offensive_start_v1" or npc_policy != "flat_roles_ready_v1" or parsed_movement_policy != "fixed" or parsed_lightness_policy != "none"):
			push_error("civil participation requires flat ready retaliation rules without physical report")
			return null
	var precontact_policy: Variant = "none"
	if int(sv) >= 21:
		precontact_policy = Schema.enum_string(d["civil_precontact_policy"], ["none", "wait_for_offense_v1"], "ruleset.civil_precontact_policy")
		if precontact_policy == null: return null
		if precontact_policy != "none" and participation_policy != "neutral_retaliation_v1":
			push_error("civil precontact requires explicit neutral participation")
			return null
	var result := RtRulesetDef.new()
	result.schema_version = sv
	result.id = parsed_id
	result.version = version_value
	result.tick_rate_hz = rate
	result.qi_cap = qi
	result.deck_size = deck
	result.draft_offer_size = offers
	result.draft_select_count = select_count
	result.prepared_limit = prepared
	result.draft_period_ticks = interval
	result.move_ticks_per_cell = move_ticks
	result.board_cell_limit = cells
	result.enabled_effect_kinds = effects
	result.qi_regen_interval_ticks = regen_interval
	result.qi_regen_amount = regen_amount
	result.hit_chance_policy = String(hit_policy)
	result.action_speed_policy = String(speed_policy)
	result.action_speed_reference = int(speed_reference)
	result.legacy_turn_ticks = int(parsed_legacy_turn_ticks)
	result.movement_policy = String(parsed_movement_policy)
	result.minimum_walk_ticks = int(parsed_minimum_walk_ticks)
	result.lightness_policy = String(parsed_lightness_policy)
	result.movement_commit_policy = String(parsed_commit_policy)
	result.support_policy = String(parsed_support)
	result.passive_reaction_policy = String(parsed_reactions)
	result.civilian_retaliation_policy = String(retaliation)
	result.npc_action_policy = String(npc_policy)
	result.civil_response_policy = String(response_policy)
	result.civil_participation_policy = String(participation_policy)
	result.civil_precontact_policy = String(precontact_policy)
	return result


func to_dict() -> Dictionary:
	var serialized := {"schema_version": schema_version, "id": id, "version": version, "tick_rate_hz": tick_rate_hz,
		"qi_cap": qi_cap, "deck_size": deck_size, "draft_offer_size": draft_offer_size,
		"draft_select_count": draft_select_count, "prepared_limit": prepared_limit,
		"draft_period_ticks": draft_period_ticks, "move_ticks_per_cell": move_ticks_per_cell,
		"board_cell_limit": board_cell_limit, "enabled_effect_kinds": enabled_effect_kinds.duplicate()}
	if schema_version == 2 or (qi_regen_interval_ticks > 0 and qi_regen_amount > 0):
		serialized["qi_regen_interval_ticks"] = qi_regen_interval_ticks
		serialized["qi_regen_amount"] = qi_regen_amount
	if schema_version >= 3:
		serialized["hit_chance_policy"] = hit_chance_policy
	if schema_version >= 4:
		serialized["action_speed_policy"] = action_speed_policy
		serialized["action_speed_reference"] = action_speed_reference
	if schema_version >= 8:
		serialized["legacy_turn_ticks"] = legacy_turn_ticks
	if schema_version >= 9:
		serialized["movement_policy"] = movement_policy
		serialized["minimum_walk_ticks"] = minimum_walk_ticks
	if schema_version >= 11:
		serialized["lightness_policy"] = lightness_policy
	if schema_version >= 12:
		serialized["movement_commit_policy"] = movement_commit_policy
	if schema_version >= 14:
		serialized["support_policy"] = support_policy
		serialized["passive_reaction_policy"] = passive_reaction_policy
	if schema_version >= 16:
		serialized["civilian_retaliation_policy"] = civilian_retaliation_policy
	if schema_version >= 17:
		serialized["npc_action_policy"] = npc_action_policy
	if schema_version >= 18:
		serialized["civil_response_policy"] = civil_response_policy
	if schema_version >= 19:
		serialized["civil_participation_policy"] = civil_participation_policy
	if schema_version >= 21:
		serialized["civil_precontact_policy"] = civil_precontact_policy
	return serialized
