class_name JianghuBuildResolver
extends RefCounted
## One detached projection for workspace preview and source-v3 admission.
## No GameState, file, RNG, reducer or SceneTree authority here.

const Martial = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const GearLedger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const GearResolver = preload("res://labs/loot_lab/equipment_resolver.gd")
const Timing = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const MOD_KEYS := ["shield_amount", "startup_ticks", "recovery_ticks"]
const STAT_KEYS := ["attack", "defense", "speed", "evasion"]


static func resolve(player: Dictionary, inventory: Dictionary, build: Dictionary,
		chosen: Dictionary, gear_catalog: Dictionary, martial_catalog: Dictionary,
		timing_context: Dictionary = {}) -> Dictionary:
	var timing_policy := "source_ratio_v1"
	var timing_reference := 14
	if not timing_context.is_empty():
		if timing_context.size() != 2 or not timing_context.has("policy") or not timing_context.has("reference_speed") \
				or not timing_context["policy"] is String or typeof(timing_context["reference_speed"]) != TYPE_INT \
				or timing_context["policy"] not in ["source_ratio_v1", Timing.POSITIVE_SPEED_POLICY] \
				or timing_context["reference_speed"] < 1 or timing_context["reference_speed"] > 1000000:
			return _failed("build timing context requires an admitted source policy and positive bounded reference")
		timing_policy = timing_context["policy"]
		timing_reference = timing_context["reference_speed"]
	var checked := Martial.validate_selection(build, inventory, chosen, martial_catalog)
	if not bool(checked.get("ok", false)) or not bool(gear_catalog.get("ok", false)):
		return _failed(String(checked.get("diagnostic", "build catalogs are unavailable")))
	if not player.get("stats") is Dictionary:
		return _failed("build projection requires actual base player stats")
	var assignment: Dictionary = GearLedger.plan_replace_equipped(inventory, chosen["equipment_by_slot"],
		gear_catalog["item_defs"], gear_catalog["affix_defs"])
	if not bool(assignment.get("ok", false)):
		return _failed(String(assignment.get("diagnostic", "equipment assignment is invalid")))
	var gear: Dictionary = GearResolver.resolve(assignment["inventory_after"], gear_catalog["item_defs"],
		gear_catalog["affix_defs"], gear_catalog["set_defs"])
	if not bool(gear.get("ok", false)):
		return _failed(String(gear.get("diagnostic", "equipment effects are unavailable")))
	var stats: Dictionary = player["stats"].duplicate(true)
	for key: String in STAT_KEYS:
		if typeof(stats.get(key)) != TYPE_INT or stats[key] < 0:
			return _failed("base player stat is not an admitted integer: " + key)
		var modifier: int = int(gear["stat_mods"].get(key, 0))
		# Base Stats admits INT64_MAX. Preserve one post-sum clamp without overflow.
		stats[key] = 10000 if modifier > 0 and stats[key] > 9223372036854775807 - modifier else clampi(stats[key] + modifier, 0, 10000)
	if stats["speed"] < 1:
		return _failed("source-speed action timing requires positive effective speed")
	var modifiers: Dictionary = gear["skill_mods"].duplicate(true)
	var reactions: Array = gear["passive_reactions"].duplicate(true)
	var sources: Array = gear["source_rows"].duplicate(true)
	for role: String in ["main", "sub"]:
		var id: String = chosen[role + "_mindlaw_id"]
		if id.is_empty():
			continue
		var law: Dictionary = martial_catalog["mindlaws"][id]
		_merge_mods(modifiers, law["skill_mods"])
		reactions.append_array(law["reactions_by_role"][role].duplicate(true))
		sources.append({"source_kind": "mindlaw", "source_id": id, "role": role,
			"skill_mods": law["skill_mods"].duplicate(true), "passive_reactions": law["reactions_by_role"][role].duplicate(true)})
	for node_id: String in chosen["meridian_node_ids"]:
		for node: Dictionary in martial_catalog["meridian_graph"]["nodes"]:
			if node["id"] != node_id:
				continue
			_merge_mods(modifiers, node["skill_mods"])
			sources.append({"source_kind": "meridian", "source_id": node_id,
				"skill_mods": node["skill_mods"].duplicate(true), "passive_reactions": []})
	var support: Dictionary = martial_catalog["support_profiles"].duplicate(true)
	for skill_id: String in modifiers:
		if not support.has(skill_id):
			return _failed("static skill modifier has no admitted executable profile: " + skill_id)
		for key: String in modifiers[skill_id]:
			if not MOD_KEYS.has(key) or typeof(modifiers[skill_id][key]) != TYPE_INT:
				return _failed("unknown or noninteger skill modifier")
			support[skill_id][key] += modifiers[skill_id][key]
	var timing_rows: Dictionary = {}
	for skill_id: String in support:
		var profile: Dictionary = support[skill_id]
		for key: String in ["startup_ticks", "active_ticks", "recovery_ticks", "shield_amount"]:
			if typeof(profile[key]) != TYPE_INT or profile[key] < 1 or profile[key] > 1000000:
				return _failed("resolved support profile is outside executable bounds: " + key)
		var timing: Dictionary = Timing.preview_action_phases(profile["startup_ticks"], profile["active_ticks"],
			profile["recovery_ticks"], timing_reference, stats["speed"], timing_policy)
		if not bool(timing.get("ok", false)):
			return _failed(String(timing.get("diagnostic", "resolved source-speed profile cannot execute")))
		timing_rows[skill_id] = timing
	if reactions.size() > 16:
		return _failed("resolved reaction list exceeds the explicit execution bound")
	var seen: Dictionary = {}
	var shield_budget := 0
	for entry: Variant in reactions:
		if not entry is Dictionary or not entry.get("reaction_id") is String or seen.has(entry["reaction_id"]) \
				or typeof(entry.get("order")) != TYPE_INT or typeof(entry.get("amount")) != TYPE_INT \
				or typeof(entry.get("charges_per_battle")) != TYPE_INT or entry["amount"] < 1 or entry["amount"] > 1000000 \
				or entry["charges_per_battle"] < 1 or entry["charges_per_battle"] > 1000000:
			return _failed("resolved reaction identity or independent budget is invalid")
		seen[entry["reaction_id"]] = true
		shield_budget += entry["amount"] * entry["charges_per_battle"]
		if shield_budget > 998999999:
			return _failed("resolved reactions exceed the conservative shield budget")
	reactions.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return a["reaction_id"] < b["reaction_id"] if a["order"] == b["order"] else a["order"] < b["order"])
	var projection := {"stats": stats, "grant_status_ids": gear["grant_status_ids"].duplicate(),
		"skill_mods": modifiers, "support_profiles": support, "action_timing": timing_rows,
		"passive_reactions": {"schema_version": 1, "entries": reactions},
		"deck_id": chosen["deck_id"], "cards": chosen["cards"].duplicate(true),
		"set_rows": gear["set_rows"].duplicate(true), "source_rows": sources,
		"gear_content_hash": gear_catalog["content_hash"], "martial_content_hash": martial_catalog["content_hash"]}
	if not timing_context.is_empty():
		projection["timing_context"] = timing_context.duplicate(true)
	return {"ok": true, "projection": projection, "projection_hash": StateHash.of(projection), "diagnostic": ""}


## A display count projection cannot authorize legacy combat. This descriptor is
## explicitly lossless only for the exact old baseline deck/mindlaw semantics.
static func legacy_compatibility(build: Dictionary, chosen: Dictionary, resolved: Dictionary) -> Dictionary:
	if not bool(resolved.get("ok", false)):
		return _failed("build has no complete source projection")
	var baseline: Dictionary = Martial.new_empty()["current"]
	for key: String in ["main_mindlaw_id", "sub_mindlaw_id", "meridian_node_ids", "cards"]:
		if chosen[key] != baseline[key]:
			return _failed("selected martial configuration has no lossless legacy consumer mapping")
	var projection: Dictionary = resolved["projection"]
	if not projection["skill_mods"].is_empty() or projection["passive_reactions"]["entries"] != \
			[{"reaction_id": "mindlaw.tiebushan.primary_guard", "source_kind": "mindlaw", "source_id": "mindlaw.tiebushan", "order": 0,
			"trigger": "on_hit_taken", "effect_kind": "shield", "amount": 40, "charges_per_battle": 3}]:
		return _failed("selected equipment has realtime-only effects without a legacy mapping")
	if not Martial.is_valid(build):
		return _failed("martial ledger is invalid")
	return {"ok": true, "stats": projection["stats"].duplicate(true),
		"grant_status_ids": projection["grant_status_ids"].duplicate(), "loadout_id": "npc.qinghe.chen_yu", "diagnostic": ""}


static func _merge_mods(total: Dictionary, contribution: Dictionary) -> void:
	for skill_id: String in contribution:
		if not total.has(skill_id):
			total[skill_id] = {}
		for key: String in contribution[skill_id]:
			total[skill_id][key] = int(total[skill_id].get(key, 0)) + int(contribution[skill_id][key])


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "diagnostic": diagnostic}
