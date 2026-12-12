class_name RichMartialSourceProjection
extends RefCounted
## Game-layer materializer shared by concrete live sources. No file, RNG or save
## authority: callers load and pin their own catalogs, rules and source template.

const WorldState = preload("res://labs/skeleton_lab/game_state.gd")
const RichInventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Martial = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const MartialCatalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const BuildResolver = preload("res://game/build/build_resolver.gd")
const RtSkillDefScript = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const DeckDef = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const PassiveRules = preload("res://labs/combat_rt_lab/runtime/rt_passive_rules.gd")
const SourceAttack = preload("res://labs/combat_rt_lab/runtime/rt_source_attack_rules.gd")


static func project(world_state: Dictionary, chosen: Dictionary, base: Dictionary,
		gear_catalog: Dictionary, martial_catalog: Dictionary, config: Dictionary) -> Dictionary:
	if not MartialCatalog.exact(config, ["source_to_rt", "source_order", "ruleset_id", "player_qi_regen", "source_pins"]) \
			or not config["source_to_rt"] is Dictionary or not config["source_order"] is Array \
			or not config["ruleset_id"] is String or typeof(config["player_qi_regen"]) != TYPE_INT \
			or not config["source_pins"] is Dictionary or not base.get("rulesets") is Dictionary \
			or not base.get("skills") is Dictionary or not base["rulesets"].has(config["ruleset_id"]) \
			or not base["rulesets"][config["ruleset_id"]] is RtRulesetDef \
			or config["player_qi_regen"] < 0 or config["player_qi_regen"] > 1000000:
		return _build_failed("rich source projection requires an explicit complete source configuration")
	var mapped_sources: Dictionary = {}
	var mapped_skills: Dictionary = {}
	if config["source_order"].is_empty() or config["source_order"].size() > 4096 \
			or config["source_order"].size() != config["source_to_rt"].size():
		return _build_failed("rich source projection requires exact ordered mapping coverage")
	for source_v: Variant in config["source_order"]:
		if not source_v is String or source_v.is_empty() or mapped_sources.has(source_v) \
				or not config["source_to_rt"].has(source_v):
			return _build_failed("rich source projection has an invalid ordered source identity")
		var target_v: Variant = config["source_to_rt"][source_v]
		if not target_v is String or target_v.is_empty() or mapped_skills.has(target_v) \
				or not base["skills"].has(target_v) or not base["skills"][target_v] is RtSkillDef \
				or base["skills"][target_v].id != target_v:
			return _build_failed("rich source projection has an invalid executable skill mapping")
		mapped_sources[source_v] = true
		mapped_skills[target_v] = true
	if not WorldState.is_valid(world_state) or not RichInventory.is_valid(world_state[WorldState.INVENTORY_KEY]) \
			or not world_state.has(WorldState.MARTIAL_BUILD_KEY):
		return _build_failed("rich source preview requires the valid adopted inventory/martial pair")
	if world_state["player"]["loadout_id"] != "npc.qinghe.chen_yu":
		return _build_failed("rich source preview has no mapping for the preserved legacy preset")
	if not bool(gear_catalog.get("ok", false)) or not bool(martial_catalog.get("ok", false)):
		return _build_failed("actual rich source catalogs are unavailable")
	var inventory: Dictionary = world_state[WorldState.INVENTORY_KEY]
	var build: Dictionary = world_state[WorldState.MARTIAL_BUILD_KEY]
	var selection: Dictionary = Martial.selection(build, inventory["equipped"]) if chosen.is_empty() else chosen.duplicate(true)
	var source_to_rt: Dictionary = config["source_to_rt"]
	var source_order: Array = config["source_order"]
	var ruleset_id: String = config["ruleset_id"]
	var ruleset: RtRulesetDef = base["rulesets"][ruleset_id]
	var timing_context := {"policy": ruleset.action_speed_policy, "reference_speed": ruleset.action_speed_reference}
	var resolved: Dictionary = BuildResolver.resolve(world_state["player"], inventory, build, selection,
		gear_catalog, martial_catalog, timing_context)
	if not bool(resolved.get("ok", false)):
		return _build_failed(String(resolved.get("diagnostic", "actual rich build cannot be resolved")))
	var projection: Dictionary = resolved["projection"].duplicate(true)
	var reactions: Variant = PassiveRules.parse_reactions(projection["passive_reactions"], ruleset,
		"D01V3 resolved passive_reactions")
	if reactions == null or reactions != projection["passive_reactions"]:
		return _build_failed("actual resolved reactions are outside the ordered RT protocol")
	var actor_result := _player_actor_profile(world_state, projection, int(config["player_qi_regen"]))
	if not bool(actor_result.get("ok", false)):
		return _build_failed(String(actor_result.get("diagnostic", "player source profile is unsupported")))
	var actor_profile: Dictionary = actor_result["actor_profile"]
	if int(actor_profile["stats"]["qi_max"]) > ruleset.qi_cap:
		return _build_failed("source Qi capacity exceeds the independently authored V3 ruleset")
	var skills: Dictionary = {}
	var preview_rows: Array[Dictionary] = []
	var selected_sources: Dictionary = {}
	for selected: Dictionary in selection["cards"]:
		selected_sources[String(selected["technique_id"])] = true
	var attack: Dictionary = SourceAttack.effective_attack(actor_profile, true)
	if not bool(attack.get("ok", false)):
		return _build_failed(String(attack.get("diagnostic", "source attack projection is invalid")))
	for source_id: String in source_order:
		var rt_id: String = source_to_rt[source_id]
		if not martial_catalog["techniques"].has(source_id) or not base["skills"].has(rt_id):
			return _build_failed("explicit source technique mapping is unavailable: " + source_id)
		var raw: Dictionary = (base["skills"][rt_id] as RtSkillDef).to_dict()
		if source_id == "skill.support.huqishi":
			if not projection["support_profiles"].has(source_id):
				return _build_failed("actual Huqi support profile is unavailable")
			var support: Dictionary = projection["support_profiles"][source_id]
			if support["rt_skill_id"] != rt_id:
				return _build_failed("Huqi source identity differs from its explicit RT mapping")
			for key: String in ["qi_cost", "startup_ticks", "active_ticks", "recovery_ticks"]:
				raw[key] = support[key]
			raw["support_profile"] = {"kind": "self_shield", "amount": support["shield_amount"]}
		var skill: RtSkillDef = RtSkillDefScript.from_dict(raw, ruleset)
		if skill == null:
			return _build_failed("resolved skill failed the actual RT parser: " + source_id)
		var technique: Dictionary = martial_catalog["techniques"][source_id]
		if technique["action_kind"] != skill.action_kind or technique["rarity"] != skill.rarity \
				or technique["label"] != skill.display_name:
			return _build_failed("authored technique semantics differ from the explicit RT definition: " + source_id)
		# Authored traversal commits its own raw phase deadlines; ordinary
		# attack/support actions retain the existing source-speed query exactly.
		var authored_traversal: bool = skill.action_kind == "move" and skill.shape == "lightness_link"
		var timing: Dictionary
		if authored_traversal:
			timing = {"ok": true, "windup_ticks": skill.startup_ticks,
				"active_ticks": skill.active_ticks, "recovery_ticks": skill.recovery_ticks}
		else:
			timing = ActionRules.preview_action_phases(skill.startup_ticks, skill.active_ticks,
				skill.recovery_ticks, ruleset.action_speed_reference, int(actor_profile["stats"]["speed"]), ruleset.action_speed_policy)
		if not bool(timing.get("ok", false)) and selected_sources.has(source_id):
			return _build_failed("resolved source-speed technique cannot execute: " + source_id)
		skills[rt_id] = skill
		var is_attack: bool = skill.action_kind == "attack"
		var available: bool = bool(martial_catalog["techniques"][source_id]["baseline"]) \
			or inventory["learned_skills"].has(source_id)
		preview_rows.append({"source_skill_id": source_id, "rt_skill_id": rt_id,
			"available_to_deck": available, "executable_at_source_speed": bool(timing.get("ok", false)),
			"skill": skill.to_dict(), "phases": timing.duplicate(true),
			"timing_context": "authored_traversal_phases" if authored_traversal else "source_speed_without_burst",
			"timing_label": "轻功固定相位（不按速度缩放）" if authored_traversal else "来源速度相位（不含爆发）",
			"damage_base": skill.damage, "attack_term": int(attack["attack"]) if is_attack else 0,
			"damage_before_defense": skill.damage + int(attack["attack"]) if is_attack else 0,
			"damage_context": "before_defense_guard_shield_and_hit_roll", "damage_label": "防御前伤害（命中后再结算）",
			"shield_amount": int(skill.support_profile.get("amount", 0))})
	var cards: Array[Dictionary] = []
	for selected: Dictionary in selection["cards"]:
		var source_id: String = selected["technique_id"]
		if not source_to_rt.has(source_id):
			return _build_failed("selected technique has no explicit executable source mapping")
		if not (selected["condition_option_ids"] as Array).is_empty():
			return _build_failed("selected condition has no authored V3 option mapping")
		var card := {"instance_id": selected["occurrence_id"], "skill_id": source_to_rt[source_id]}
		if not String(selected["target_option_id"]).is_empty():
			card["target_policy"] = selected["target_option_id"]
		cards.append(card)
	var deck: RtDeckDef = DeckDef.from_dict({"schema_version": 3, "id": selection["deck_id"],
		"ruleset_id": ruleset_id, "cards": cards}, base["rulesets"], skills)
	if deck == null:
		return _build_failed("selected deck is outside the actual public RT deck contract")
	var source_pins: Dictionary = config["source_pins"].duplicate(true)
	source_pins["gear_catalog_hash"] = gear_catalog["content_hash"]
	source_pins["martial_catalog_hash"] = martial_catalog["content_hash"]
	var result := {"ok": true, "ruleset": ruleset, "skills": skills, "deck": deck,
		"selection": selection.duplicate(true), "projection": projection,
		"projection_hash": String(resolved["projection_hash"]), "actor_profile": actor_profile,
		"preview_rows": preview_rows, "source_pins": source_pins, "diagnostic": ""}
	_freeze_tree(result)
	return result


static func _player_actor_profile(world_state: Dictionary, projection: Dictionary, qi_regen: int) -> Dictionary:
	var stats: Dictionary = projection["stats"]
	var grants: Array = projection["grant_status_ids"]
	if not grants.is_empty() and grants != ["status.beishui"]:
		return _failed("D01 V3 equipment grants an unmapped status; no effect may be dropped")
	if qi_regen < 0:
		return _failed("D01 V3 actual player regeneration source is missing")
	var actor := {"stats": {"hp": int(stats["hp"]), "hp_max": WorldState.player_hp_max(world_state),
		"qi": int(world_state["player"][WorldState.PLAYER_CURRENT_QI_KEY]), "qi_max": int(stats["inner"]),
		"poise": 40, "poise_max": 40, "attack": int(stats["attack"]) / 5,
		"defense": int(stats["defense"]) / 5, "speed": int(stats["speed"]), "evasion": int(stats["evasion"])},
		"qi_regen_per_legacy_turn": qi_regen, "source_status_ids": grants.duplicate(),
		"passive_reactions": projection["passive_reactions"].duplicate(true)}
	if grants.has("status.beishui"):
		actor[SourceAttack.PROFILE_KEY] = {"source_status_id": "status.beishui",
			"source_attack": int(stats["attack"]), "source_ramp_cap": 60, "damage_scale_divisor": 5}
	return {"ok": true, "actor_profile": actor, "diagnostic": ""}


static func _freeze_tree(value: Variant) -> void:
	if typeof(value) == TYPE_DICTIONARY:
		for item: Variant in value.values():
			_freeze_tree(item)
		value.make_read_only()
	elif typeof(value) == TYPE_ARRAY:
		for item: Variant in value:
			_freeze_tree(item)
		value.make_read_only()


static func _build_failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "ruleset": null, "skills": {}, "deck": null, "selection": {}, "projection": {},
		"projection_hash": "", "actor_profile": {}, "preview_rows": [], "source_pins": {}, "diagnostic": diagnostic}


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "world_entry_allowed": false, "request": {}, "diagnostic": diagnostic}
