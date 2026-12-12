class_name RtSourceAttackRules
extends RefCounted
## Source-unit attack arithmetic. The profile is immutable setup data, never RNG.

const Schema = preload("res://labs/combat_rt_lab/runtime/rt_schema.gd")
const EFFECT_KIND := "source_low_hp_attack"
const PROFILE_KEY := "source_low_hp_attack_profile"
const PROFILE_KEYS := ["source_status_id", "source_attack", "source_ramp_cap",
	"damage_scale_divisor"]
const MAX_SOURCE_ATTACK := 1000000
const MAX_SOURCE_CAP := 1000000


static func profile_diagnostic(value: Variant) -> String:
	if typeof(value) != TYPE_DICTIONARY or value.size() != PROFILE_KEYS.size():
		return "source attack profile must have its exact four fields"
	for key: Variant in value:
		if typeof(key) != TYPE_STRING or not PROFILE_KEYS.has(key):
			return "source attack profile has an unknown field"
	for key: String in PROFILE_KEYS:
		if not value.has(key):
			return "source attack profile is missing a field"
	if typeof(value["source_status_id"]) != TYPE_STRING \
			or String(value["source_status_id"]) != "status.beishui":
		return "source attack profile status is unsupported"
	for key: String in ["source_attack", "source_ramp_cap", "damage_scale_divisor"]:
		if typeof(value[key]) != TYPE_INT:
			return "source attack profile arithmetic fields must be integers"
	if value["source_attack"] < 0 or value["source_attack"] > MAX_SOURCE_ATTACK \
			or value["source_ramp_cap"] < 1 or value["source_ramp_cap"] > MAX_SOURCE_CAP \
			or value["damage_scale_divisor"] < 1 or value["damage_scale_divisor"] > 1000000:
		return "source attack profile arithmetic fields are out of range"
	return ""


static func parse_profile(value: Variant, label: String) -> Variant:
	if not Schema.exact_keys(value, PROFILE_KEYS, PROFILE_KEYS, label):
		return null
	var normalized: Dictionary = value.duplicate(true)
	for key: String in ["source_attack", "source_ramp_cap", "damage_scale_divisor"]:
		var parsed: Variant = Schema.integer(value[key], 0 if key == "source_attack" else 1,
			1000000, label + "." + key)
		if parsed == null:
			return null
		normalized[key] = int(parsed)
	var diagnostic := profile_diagnostic(normalized)
	if not diagnostic.is_empty():
		push_error("%s: %s" % [label, diagnostic])
		return null
	return normalized


static func actor_diagnostic(actor: Variant, enabled: bool) -> String:
	if typeof(actor) != TYPE_DICTIONARY:
		return "source attack actor is not an object"
	if not actor.has(PROFILE_KEY):
		return ""
	if not enabled:
		return "source attack profile lacks loaded ruleset opt-in"
	var profile: Variant = actor[PROFILE_KEY]
	var diagnostic := profile_diagnostic(profile)
	if not diagnostic.is_empty():
		return diagnostic
	var stats: Variant = actor.get("stats", null)
	if typeof(stats) != TYPE_DICTIONARY:
		return "source attack actor stats are missing"
	for key: String in ["hp", "hp_max", "attack"]:
		if typeof(stats.get(key, null)) != TYPE_INT:
			return "source attack actor resources must be integers"
	if stats["hp_max"] < 1 or stats["hp_max"] > 1000000 \
			or stats["hp"] < 0 or stats["hp"] > stats["hp_max"] \
			or stats["attack"] != int(profile["source_attack"]) / int(profile["damage_scale_divisor"]):
		return "source attack actor base attack or resources differ from the profile"
	var statuses: Variant = actor.get("source_status_ids", null)
	if typeof(statuses) != TYPE_ARRAY or not statuses.has(profile["source_status_id"]):
		return "source attack profile status is not present on the actor"
	return ""


static func source_bonus(hp: int, hp_max: int, cap: int) -> int:
	if hp_max <= 0 or cap <= 0:
		return 0
	var missing := clampi(hp_max - hp, 0, hp_max)
	return cap * missing / hp_max


static func effective_attack(actor: Dictionary, enabled: bool) -> Dictionary:
	var diagnostic := actor_diagnostic(actor, enabled)
	if not diagnostic.is_empty():
		return {"ok": false, "diagnostic": diagnostic}
	if not actor.has(PROFILE_KEY):
		return {"ok": true, "attack": int(actor["stats"].get("attack", 0)),
			"source_bonus": 0, "diagnostic": ""}
	var profile: Dictionary = actor[PROFILE_KEY]
	var stats: Dictionary = actor["stats"]
	var bonus := source_bonus(stats["hp"], stats["hp_max"], profile["source_ramp_cap"])
	return {"ok": true,
		"attack": (int(profile["source_attack"]) + bonus) / int(profile["damage_scale_divisor"]),
		"source_bonus": bonus, "diagnostic": ""}


static func state_diagnostic(state: Dictionary) -> String:
	var rules: Variant = state.get("ruleset", null)
	var actors: Variant = state.get("actors", null)
	if typeof(rules) != TYPE_DICTIONARY or typeof(actors) != TYPE_DICTIONARY:
		return "source attack state rules or actors are invalid"
	var enabled: bool = int(rules.get("schema_version", 0)) >= 13 \
		and rules.get("enabled_effect_kinds", []).has(EFFECT_KIND)
	for actor: Variant in actors.values():
		var diagnostic := actor_diagnostic(actor, enabled)
		if not diagnostic.is_empty():
			return diagnostic
	return ""


## Both loader and dynamic factory check this cross-definition emission bound.
static func content_damage_diagnostic(scenario: RtScenarioDef, decks: Dictionary,
		skills: Dictionary) -> String:
	var units: Array = scenario.units.duplicate()
	for wave: Dictionary in scenario.reinforcements:
		units.append_array(wave["units"])
	for unit: Dictionary in units:
		if not unit.has(PROFILE_KEY):
			continue
		var profile: Dictionary = unit[PROFILE_KEY]
		var maximum_attack: int = (int(profile["source_attack"]) + int(profile["source_ramp_cap"])) \
			/ int(profile["damage_scale_divisor"])
		var deck: RtDeckDef = decks[unit["deck_id"]]
		for card: Dictionary in deck.cards:
			var skill: RtSkillDef = skills[card["skill_id"]]
			if skill.shape == "line_projectile" and skill.damage + maximum_attack > 1000000:
				return "source attack folded projectile exceeds supported damage range"
	return ""


static func content_diagnostic(state: Dictionary, ruleset: RtRulesetDef,
		scenario: RtScenarioDef) -> String:
	var enabled: bool = ruleset.schema_version >= 13 and ruleset.enabled_effect_kinds.has(EFFECT_KIND)
	var actors: Variant = state.get("actors", null)
	if typeof(actors) != TYPE_DICTIONARY:
		return "source attack checkpoint actors are invalid"
	var expected: Dictionary = {}
	for unit: Dictionary in scenario.units:
		expected[String(unit["unit_id"])] = unit
	for wave: Dictionary in scenario.reinforcements:
		for unit: Dictionary in wave["units"]:
			expected[String(unit["unit_id"])] = unit
	for actor_id: Variant in actors:
		var actor: Variant = actors[actor_id]
		var diagnostic := actor_diagnostic(actor, enabled)
		if not diagnostic.is_empty():
			return diagnostic
		if not enabled:
			continue
		if not expected.has(actor_id):
			return "source attack checkpoint actor has no pinned source unit"
		var unit: Dictionary = expected[actor_id]
		if unit["control_mode"] == "npc" and actor.get("control_mode", "") != "npc":
			return "source attack checkpoint source NPC control mode changed"
		if unit["control_mode"] != "npc" and (typeof(actor.get("control_mode", null)) != TYPE_STRING \
				or actor["control_mode"] not in ["manual", "assist", "auto"]):
			return "source attack checkpoint player control mode is invalid"
		if StateHash.of(actor.get(PROFILE_KEY, null)) != StateHash.of(unit.get(PROFILE_KEY, null)):
			return "source attack checkpoint profile differs from pinned source unit"
		for key: String in unit:
			if key in ["cell", "control_mode", "initial_momentum", "stats"]:
				continue
			if StateHash.of(actor.get(key, null)) != StateHash.of(unit[key]):
				return "source attack checkpoint immutable actor facts differ from pinned source unit"
		for key: String in [PROFILE_KEY, "source_status_ids", "target_roles", "passive_reaction",
				"hit_effects", "element_resists_bp", "flat_damage_reduction", "control_toughness_profile",
				"qi_regen_per_legacy_turn", "lightness_tags", "npc_role_profile", "move_rate_bp"]:
			if actor.has(key) != unit.has(key):
				return "source attack checkpoint has an unpinned actor profile"
		var stats: Variant = actor.get("stats", null)
		if typeof(stats) != TYPE_DICTIONARY or stats.size() != unit["stats"].size():
			return "source attack checkpoint immutable stats differ from pinned source unit"
		for resource: String in ["hp", "qi", "poise"]:
			var cap_key := resource + "_max"
			if typeof(stats.get(resource, null)) != TYPE_INT or typeof(stats.get(cap_key, null)) != TYPE_INT \
					or stats[resource] < 0 or stats[resource] > stats[cap_key]:
				return "source attack checkpoint live resources exceed their source caps"
		for key: String in unit["stats"]:
			if not stats.has(key) or typeof(stats[key]) != TYPE_INT:
				return "source attack checkpoint actor stats have invalid types"
			if key not in ["hp", "qi", "poise"] and stats[key] != unit["stats"][key]:
				return "source attack checkpoint immutable stats differ from pinned source unit"
	if enabled:
		for unit: Dictionary in scenario.units:
			if not actors.has(unit["unit_id"]):
				return "source attack checkpoint is missing an initial source actor"
		if String(state.get("objective", "")) != scenario.objective \
				or typeof(state.get("combat_tick_limit", null)) != TYPE_INT \
				or state["combat_tick_limit"] != ruleset.tick_rate_hz * 600:
			return "source attack checkpoint objective differs from pinned content"
	return ""
