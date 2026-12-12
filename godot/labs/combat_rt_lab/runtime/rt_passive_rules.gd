class_name RtPassiveRules
extends RefCounted
## Closed RT passive slice for source-backed, charged shield reactions.

const Schema = preload("res://labs/combat_rt_lab/runtime/rt_schema.gd")
const PROFILE_KEYS := ["source_id", "trigger", "effect_kind", "amount", "charges_per_battle"]
const PROFILE_KEYS_HP_BELOW := ["source_id", "trigger", "effect_kind", "amount",
	"charges_per_battle", "trigger_param"]
const PROFILE_KEYS_GUARANTEED_CRIT := ["source_id", "trigger", "effect_kind",
	"crit_chance_bp", "crit_mult_delta_bp", "charges_per_battle"]
const MAX_SHIELD := 1000000000
const BASIS_POINTS_MAX := 10000
const CRIT_BASE_MULT_BP := 15000
const CRIT_MULT_MAX_BP := 100000


static func parse_profile(raw: Variant, enabled_effect_kinds: Array, label: String) -> Variant:
	if typeof(raw) != TYPE_DICTIONARY:
		push_error("%s must be an object" % label)
		return null
	var raw_trigger: Variant = (raw as Dictionary).get("trigger", null)
	var trigger_keys: Array = PROFILE_KEYS_GUARANTEED_CRIT if raw_trigger == "on_battle_start" else (
		PROFILE_KEYS_HP_BELOW if raw_trigger == "on_hp_below" else PROFILE_KEYS)
	if not Schema.exact_keys(raw, trigger_keys, trigger_keys, label):
		return null
	var source_id: Variant = _source_id(raw["source_id"], "%s.source_id" % label)
	var trigger: Variant = Schema.enum_string(raw["trigger"], PackedStringArray(["on_hit_taken", "on_hp_below", "on_battle_start"]),
		"%s.trigger" % label)
	var expected_effects: PackedStringArray = PackedStringArray(["guaranteed_crit"]) \
		if raw_trigger == "on_battle_start" else PackedStringArray(["shield"])
	var effect_kind: Variant = Schema.enum_string(raw["effect_kind"], expected_effects,
		"%s.effect_kind" % label)
	var charges: Variant = Schema.integer(raw["charges_per_battle"], 1, 1000000,
		"%s.charges_per_battle" % label)
	var amount: Variant = null
	var trigger_param: Variant = null
	var crit_chance_bp: Variant = null
	var crit_mult_delta_bp: Variant = null
	if effect_kind == "shield":
		amount = Schema.integer(raw.get("amount", null), 1, 1000000, "%s.amount" % label)
	if trigger == "on_hp_below":
		trigger_param = Schema.integer(raw.get("trigger_param", null), 1, BASIS_POINTS_MAX,
			"%s.trigger_param" % label)
	if trigger == "on_battle_start":
		crit_chance_bp = Schema.integer(raw.get("crit_chance_bp", null), BASIS_POINTS_MAX,
			BASIS_POINTS_MAX, "%s.crit_chance_bp" % label)
		crit_mult_delta_bp = Schema.integer(raw.get("crit_mult_delta_bp", null), 0,
			CRIT_MULT_MAX_BP - CRIT_BASE_MULT_BP, "%s.crit_mult_delta_bp" % label)
	for value in [source_id, trigger, effect_kind, charges]:
		if value == null:
			return null
	if effect_kind == "shield" and amount == null:
		return null
	if trigger == "on_hp_below" and trigger_param == null:
		return null
	if trigger == "on_battle_start" and (crit_chance_bp == null or crit_mult_delta_bp == null \
			or int(charges) != 1):
		push_error("%s guaranteed_crit requires one battle-start charge and a 10000/10000 crit profile" % label)
		return null
	var gate := "guaranteed_crit" if trigger == "on_battle_start" else (
		"shield_on_hit" if trigger == "on_hit_taken" else "shield_on_hp_below")
	if not enabled_effect_kinds.has(gate):
		push_error("%s requires ruleset opt-in for %s" % [label, gate])
		return null
	var result := {"source_id": source_id, "trigger": trigger, "effect_kind": effect_kind,
		"charges_per_battle": charges}
	if effect_kind == "shield":
		result["amount"] = amount
	if trigger == "on_battle_start":
		result["crit_chance_bp"] = int(crit_chance_bp)
		result["crit_mult_delta_bp"] = int(crit_mult_delta_bp)
	if trigger == "on_hp_below":
		result["trigger_param"] = int(trigger_param)
	return result


static func _source_id(value: Variant, label: String) -> Variant:
	var source_id: Variant = Schema.nonempty_string(value, label)
	if source_id == null or not String(source_id).begins_with("mindlaw."):
		push_error("%s must preserve a valid mindlaw.* source identity" % label)
		return null
	var parts := String(source_id).split(".", true)
	if parts.size() < 2:
		push_error("%s must preserve a valid mindlaw.* source identity" % label)
		return null
	for part in parts:
		if part.is_empty() or not part.is_valid_identifier() \
				or part.to_lower() != part or part[0] < "a" or part[0] > "z":
			push_error("%s must preserve a valid mindlaw.* source identity" % label)
			return null
	return String(source_id)


static func initialize_actor_state(actor: Dictionary, ruleset: RtRulesetDef) -> bool:
	if not actor.has("passive_reaction"):
		return true
	var profile: Variant = parse_profile(actor["passive_reaction"], ruleset.enabled_effect_kinds,
		"actor.passive_reaction")
	if profile == null:
		return false
	actor["passive_reaction"] = profile
	actor["passive_charges_remaining"] = 0 if String(profile["trigger"]) == "on_battle_start" \
		else int(profile["charges_per_battle"])
	actor["shield"] = 0
	return true


static func resolve_critical(attacker: Dictionary, enabled_effect_kinds: Array) -> Dictionary:
	if not attacker.has("passive_reaction"):
		return {"ok": true, "critical": false, "multiplier_bp": BASIS_POINTS_MAX}
	var profile: Variant = parse_profile(attacker["passive_reaction"], enabled_effect_kinds,
		"actor.passive_reaction")
	if profile == null:
		return {"ok": false, "diagnostic": "actor passive reaction profile is invalid"}
	if String(profile["trigger"]) != "on_battle_start":
		return {"ok": true, "critical": false, "multiplier_bp": BASIS_POINTS_MAX}
	if int(attacker.get("passive_charges_remaining", -1)) != 0:
		return {"ok": false, "diagnostic": "battle-start critical passive was not initialized"}
	var multiplier := CRIT_BASE_MULT_BP + int(profile["crit_mult_delta_bp"])
	if multiplier < BASIS_POINTS_MAX or multiplier > CRIT_MULT_MAX_BP:
		return {"ok": false, "diagnostic": "battle-start critical multiplier is outside supported bounds"}
	return {"ok": true, "critical": true, "multiplier_bp": multiplier,
		"source_id": String(profile["source_id"])}


static func resolve_hit_taken(actor: Dictionary, shield_before: int, charges_before: int,
		enabled_effect_kinds: Array) -> Dictionary:
	if not actor.has("passive_reaction"):
		return {"ok": true, "fired": false, "shield": shield_before,
			"charges_remaining": charges_before, "event": {}}
	var profile: Variant = parse_profile(actor["passive_reaction"], enabled_effect_kinds,
		"actor.passive_reaction")
	if profile == null:
		return {"ok": false, "diagnostic": "actor passive reaction profile is invalid"}
	if charges_before < 0 or charges_before > int(profile["charges_per_battle"]):
		return {"ok": false, "diagnostic": "actor passive reaction charge count is invalid"}
	if shield_before < 0 or shield_before > MAX_SHIELD:
		return {"ok": false, "diagnostic": "actor shield value is invalid"}
	if String(profile["trigger"]) != "on_hit_taken":
		return _unchanged_passive(shield_before, charges_before)
	if charges_before == 0:
		return _unchanged_passive(shield_before, charges_before)
	var amount := int(profile["amount"])
	if shield_before > MAX_SHIELD - amount:
		return {"ok": false, "diagnostic": "actor shield value would exceed its supported bound"}
	var remaining := charges_before - 1
	return {"ok": true, "fired": true, "shield": shield_before + amount,
		"charges_remaining": remaining, "event": {"kind": "passive_effect_resolved",
		"passive_id": String(profile["source_id"]), "actor_id": String(actor.get("unit_id", "")),
		"trigger": String(profile["trigger"]), "effect_kind": String(profile["effect_kind"]),
		"amount": amount, "charges_remaining": remaining}}


## Resolves the source on_hp_below trigger after an accepted nonlethal hit. `hp_after`
## is the projected value in stable hit-key order; newly granted shield can protect
## later contacts in the same frozen-contact batch, but never absorbs the triggering hit.
static func resolve_hp_below(actor: Dictionary, hp_after: int, shield_before: int,
		charges_before: int, enabled_effect_kinds: Array) -> Dictionary:
	if not actor.has("passive_reaction"):
		return _unchanged_passive(shield_before, charges_before)
	var profile: Variant = parse_profile(actor["passive_reaction"], enabled_effect_kinds,
		"actor.passive_reaction")
	if profile == null:
		return {"ok": false, "diagnostic": "actor passive reaction profile is invalid"}
	if charges_before < 0 or charges_before > int(profile["charges_per_battle"]):
		return {"ok": false, "diagnostic": "actor passive reaction charge count is invalid"}
	if shield_before < 0 or shield_before > MAX_SHIELD:
		return {"ok": false, "diagnostic": "actor shield value is invalid"}
	if String(profile["trigger"]) != "on_hp_below" or charges_before == 0:
		return _unchanged_passive(shield_before, charges_before)
	var stats: Variant = actor.get("stats", null)
	if typeof(stats) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "actor HP stats are invalid for on_hp_below"}
	var hp_max_value: Variant = Schema.integer((stats as Dictionary).get("hp_max", null), 1, 1000000,
		"actor.stats.hp_max")
	if hp_max_value == null or hp_after < 0 or hp_after > int(hp_max_value):
		return {"ok": false, "diagnostic": "actor projected HP is invalid for on_hp_below"}
	var threshold := int(profile["trigger_param"])
	if hp_after == 0 or hp_after * BASIS_POINTS_MAX >= threshold * int(hp_max_value):
		return _unchanged_passive(shield_before, charges_before)
	var amount := int(profile["amount"])
	if shield_before > MAX_SHIELD - amount:
		return {"ok": false, "diagnostic": "actor shield value would exceed its supported bound"}
	var remaining := charges_before - 1
	return {"ok": true, "fired": true, "shield": shield_before + amount,
		"charges_remaining": remaining, "event": {"kind": "passive_effect_resolved",
		"passive_id": String(profile["source_id"]), "actor_id": String(actor.get("unit_id", "")),
		"trigger": String(profile["trigger"]), "trigger_param": threshold,
		"effect_kind": String(profile["effect_kind"]), "amount": amount,
		"charges_remaining": remaining}}


static func _unchanged_passive(shield: int, charges: int) -> Dictionary:
	return {"ok": true, "fired": false, "shield": shield,
		"charges_remaining": charges, "event": {}}


# ADR-0043 is a separate protocol. Historical parse_profile/resolvers above keep
# their mindlaw-only vocabulary, event shapes and repeated-below semantics.
const REACTIONS_KEYS := ["schema_version", "entries"]
const REACTION_KEYS := ["reaction_id", "source_kind", "source_id", "order", "trigger",
	"effect_kind", "amount", "charges_per_battle"]
const REACTION_SOURCE_KINDS := ["mindlaw", "set", "affix", "meridian"]
const MAX_REACTIONS := 16
const MAX_SUPPORT_SHIELD := 1000000
const MAX_REACTION_ID_CHARS := 160


static func ordered_enabled(ruleset: Dictionary) -> bool:
	return typeof(ruleset.get("schema_version", null)) == TYPE_INT \
		and int(ruleset["schema_version"]) >= 14 \
		and ruleset.get("passive_reaction_policy", "") == "ordered_sources_v1"


static func parse_reactions(raw: Variant, ruleset: RtRulesetDef, label: String) -> Variant:
	if ruleset == null or ruleset.schema_version < 14 \
			or ruleset.passive_reaction_policy != "ordered_sources_v1":
		push_error(label + " requires ordered_sources_v1")
		return null
	if not Schema.exact_keys(raw, REACTIONS_KEYS, REACTIONS_KEYS, label):
		return null
	var version: Variant = Schema.integer(raw["schema_version"], 1, 1, label + ".schema_version")
	if version == null or typeof(raw["entries"]) != TYPE_ARRAY or raw["entries"].size() > MAX_REACTIONS:
		push_error(label + " entries must be a bounded array")
		return null
	var entries: Array[Dictionary] = []
	var seen: Dictionary = {}
	var budget: int = 0
	for index in raw["entries"].size():
		var value: Variant = raw["entries"][index]
		if typeof(value) != TYPE_DICTIONARY:
			push_error(label + " reaction must be an object")
			return null
		var keys: Array = REACTION_KEYS.duplicate()
		if value.get("trigger", "") == "on_hp_below":
			keys.append("trigger_param")
		if not Schema.exact_keys(value, keys, keys, label + ".entries[%d]" % index):
			return null
		var source_kind: Variant = Schema.enum_string(value["source_kind"], REACTION_SOURCE_KINDS, label + ".source_kind")
		if source_kind == null:
			return null
		var source_id: Variant = _reaction_identity(value["source_id"], String(source_kind), label + ".source_id")
		var reaction_id: Variant = _reaction_identity(value["reaction_id"], String(source_kind), label + ".reaction_id")
		var order: Variant = Schema.integer(value["order"], 0, 1000000, label + ".order")
		var trigger: Variant = Schema.enum_string(value["trigger"], ["on_hit_taken", "on_hp_below"], label + ".trigger")
		var effect: Variant = Schema.enum_string(value["effect_kind"], ["shield"], label + ".effect_kind")
		var amount: Variant = Schema.integer(value["amount"], 1, 1000000, label + ".amount")
		var charges: Variant = Schema.integer(value["charges_per_battle"], 1, 1000000, label + ".charges_per_battle")
		for parsed: Variant in [source_id, reaction_id, order, trigger, effect, amount, charges]:
			if parsed == null:
				return null
		if seen.has(reaction_id):
			push_error(label + " duplicate reaction identity")
			return null
		seen[reaction_id] = true
		var gate := "shield_on_hit" if trigger == "on_hit_taken" else "shield_on_hp_below"
		if not ruleset.enabled_effect_kinds.has(gate):
			push_error(label + " missing reaction effect gate")
			return null
		var entry := {"reaction_id": reaction_id, "source_kind": source_kind, "source_id": source_id,
			"order": int(order), "trigger": trigger, "effect_kind": effect,
			"amount": int(amount), "charges_per_battle": int(charges)}
		if trigger == "on_hp_below":
			var threshold: Variant = Schema.integer(value["trigger_param"], 1, 10000, label + ".trigger_param")
			if threshold == null:
				return null
			entry["trigger_param"] = int(threshold)
		budget += int(amount) * int(charges)
		if budget > MAX_SHIELD - MAX_SUPPORT_SHIELD:
			push_error(label + " potential shield budget exceeds the supported bound")
			return null
		entries.append(entry)
	entries.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return int(a["order"]) < int(b["order"]) or (a["order"] == b["order"] \
			and String(a["reaction_id"]) < String(b["reaction_id"])))
	return {"schema_version": 1, "entries": entries}


static func _reaction_identity(value: Variant, source_kind: String, label: String) -> Variant:
	# Source IDs such as mindlaw.tiebushan have two segments; RT definition IDs
	# use another grammar. Do not force source identities through that grammar.
	var parsed: Variant = Schema.nonempty_string(value, label, MAX_REACTION_ID_CHARS)
	if parsed == null:
		return null
	var id := String(parsed)
	var parts := id.split(".", true)
	if not id.begins_with(source_kind + ".") or parts.size() < 2:
		push_error(label + " must preserve the typed source namespace")
		return null
	for part: String in parts:
		if part.is_empty() or part.unicode_at(0) < 97 or part.unicode_at(0) > 122:
			push_error(label + " has an invalid identity segment")
			return null
		for index: int in part.length():
			var code := part.unicode_at(index)
			if not ((code >= 97 and code <= 122) or (code >= 48 and code <= 57) or code == 95):
				push_error(label + " has an invalid identity segment")
				return null
	return id


static func initialize_reactions_actor_state(actor: Dictionary, ruleset: RtRulesetDef) -> bool:
	if ruleset.passive_reaction_policy != "ordered_sources_v1":
		return not actor.has("passive_reactions") and not actor.has("passive_charges_by_reaction")
	if actor.has("passive_reaction") or actor.has("passive_charges_remaining"):
		return false
	var parsed: Variant = parse_reactions(actor.get("passive_reactions", null), ruleset, "actor.passive_reactions")
	if parsed == null:
		return false
	actor["passive_reactions"] = parsed
	var remaining: Dictionary = {}
	for entry: Dictionary in parsed["entries"]:
		remaining[String(entry["reaction_id"])] = int(entry["charges_per_battle"])
	actor["passive_charges_by_reaction"] = remaining
	actor["shield"] = 0
	return true


static func reactions_state_diagnostic(state: Dictionary) -> String:
	var rules_value: Variant = state.get("ruleset", null)
	var actors: Variant = state.get("actors", null)
	if typeof(rules_value) != TYPE_DICTIONARY or typeof(actors) != TYPE_DICTIONARY:
		return "reaction state rules/actors are invalid"
	var enabled := ordered_enabled(rules_value)
	var typed_rules: RtRulesetDef = null
	if enabled:
		typed_rules = RtRulesetDef.from_dict(rules_value)
		if typed_rules == null:
			return "reaction state ruleset is invalid"
	for actor: Variant in actors.values():
		if typeof(actor) != TYPE_DICTIONARY:
			return "reaction actor is invalid"
		if not enabled:
			if actor.has("passive_reactions") or actor.has("passive_charges_by_reaction"):
				return "ordered reaction fields lack ruleset opt-in"
			continue
		if actor.has("passive_reaction") or actor.has("passive_charges_remaining"):
			return "single and ordered reaction protocols cannot coexist"
		var parsed: Variant = parse_reactions(actor.get("passive_reactions", null), typed_rules, "actor.passive_reactions")
		if parsed == null or parsed != actor["passive_reactions"]:
			return "ordered reaction profiles are invalid or not canonical"
		var remaining: Variant = actor.get("passive_charges_by_reaction", null)
		if typeof(remaining) != TYPE_DICTIONARY or remaining.size() != parsed["entries"].size():
			return "ordered reaction charge identities are invalid"
		for entry: Dictionary in parsed["entries"]:
			var value: Variant = remaining.get(entry["reaction_id"], null)
			if typeof(value) != TYPE_INT or value < 0 or value > int(entry["charges_per_battle"]):
				return "ordered reaction charges are outside their source budget"
		if typeof(actor.get("shield", null)) != TYPE_INT or actor["shield"] < 0 or actor["shield"] > MAX_SHIELD:
			return "ordered reaction shield ledger is invalid"
	return ""


static func reactions_content_diagnostic(state: Dictionary, ruleset: RtRulesetDef,
		scenario: RtScenarioDef) -> String:
	var enabled := ruleset.schema_version >= 14 and ruleset.passive_reaction_policy == "ordered_sources_v1"
	var expected: Dictionary = {}
	for unit: Dictionary in scenario.units:
		expected[unit["unit_id"]] = unit
		if enabled and not state.get("actors", {}).has(unit["unit_id"]):
			return "reaction checkpoint is missing an initial source actor"
	for wave: Dictionary in scenario.reinforcements:
		for unit: Dictionary in wave["units"]:
			expected[unit["unit_id"]] = unit
	for actor_id: Variant in state.get("actors", {}):
		var actor: Variant = state["actors"][actor_id]
		if typeof(actor) != TYPE_DICTIONARY:
			return "reaction checkpoint actor is invalid"
		if not enabled:
			if actor.has("passive_reactions") or actor.has("passive_charges_by_reaction"):
				return "ordered reactions lack loaded content opt-in"
		elif not expected.has(actor_id) or actor.get("passive_reactions", null) != expected[actor_id].get("passive_reactions", null):
			return "ordered reaction profile differs from pinned source unit"
	return reactions_state_diagnostic(state)


static func resolve_reactions(actor: Dictionary, trigger: String, shield_before: int,
		remaining_by_id: Dictionary, hp_after: int, ruleset: RtRulesetDef, tick: int) -> Dictionary:
	var parsed: Variant = parse_reactions(actor.get("passive_reactions", null), ruleset, "actor.passive_reactions")
	if parsed == null or shield_before < 0 or shield_before > MAX_SHIELD:
		return {"ok": false, "diagnostic": "ordered reaction profile or shield is invalid"}
	var remaining := remaining_by_id.duplicate(true)
	if remaining.size() != parsed["entries"].size():
		return {"ok": false, "diagnostic": "ordered reaction charge identities are invalid"}
	var shield := shield_before
	var events: Array[Dictionary] = []
	for entry: Dictionary in parsed["entries"]:
		var id := String(entry["reaction_id"])
		var count: Variant = remaining.get(id, null)
		if typeof(count) != TYPE_INT or count < 0 or count > int(entry["charges_per_battle"]):
			return {"ok": false, "diagnostic": "ordered reaction charge count is invalid"}
		if String(entry["trigger"]) != trigger or count == 0:
			continue
		if trigger == "on_hp_below":
			var hp_max: Variant = actor.get("stats", {}).get("hp_max", null)
			if typeof(hp_max) != TYPE_INT or hp_max < 1 or hp_after < 0 or hp_after > hp_max:
				return {"ok": false, "diagnostic": "ordered reaction projected HP is invalid"}
			if hp_after == 0 or hp_after * 10000 >= int(entry["trigger_param"]) * int(hp_max):
				continue
		var amount := int(entry["amount"])
		if shield > MAX_SHIELD - amount:
			return {"ok": false, "diagnostic": "ordered reaction shield would overflow"}
		var before := shield
		shield += amount
		remaining[id] = int(count) - 1
		var event := {"kind": "passive_effect_resolved", "tick": tick,
			"actor_id": String(actor.get("unit_id", "")), "reaction_id": id,
			"passive_id": String(entry["source_id"]), "source_id": String(entry["source_id"]),
			"source_kind": String(entry["source_kind"]), "order": int(entry["order"]),
			"trigger": trigger, "effect_kind": "shield", "amount": amount,
			"charges_remaining": int(remaining[id]), "shield_before": before, "shield_after": shield}
		if trigger == "on_hp_below":
			event["trigger_param"] = int(entry["trigger_param"])
		events.append(event)
	return {"ok": true, "shield": shield, "remaining_by_id": remaining, "events": events}
