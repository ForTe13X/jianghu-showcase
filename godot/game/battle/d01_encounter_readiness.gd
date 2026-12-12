class_name D01EncounterReadiness
extends RefCounted
## Read-only inspection of the authored Mass Grave encounter and approved RT
## geometry. Other D01 route gates remain held; this never constructs an RT state.

const TILE_ID := "tile.qinghe.mass_grave"
const TRIGGER_ID := "enc.qinghe.grave_robbers"
const ENCOUNTER_ID := "encounter.qinghe.grave_robbers"
const TOPOLOGY_ID := "topology.arena.standoff"
const ARENA_PATH := "res://labs/combat_lab/data/arenas/standoff.json"
const AUTHORED_TOPOLOGY_ID := "topology.arena.standoff_rt_v2"
const ENEMY_LOADOUT := "npc.qinghe.bailian_crossbow"
const ENEMY_SKILL := "skill.hidden_weapon.liuye_feidao"
const ENEMY_TARGET_RULE := "nearest_enemy"
const GeometryProjection = preload("res://game/battle/d01_mass_grave_geometry_projection.gd")


static func inspect(world_state: Variant, trigger_id: String,
		source_setup: Variant) -> Dictionary:
	var out := {"ok": false, "route_ready": false, "diagnostic": "",
		"tile_id": TILE_ID, "trigger_id": TRIGGER_ID,
		"encounter_id": ENCOUNTER_ID, "topology_id": TOPOLOGY_ID,
		"template_hash": "", "setup_hash": "", "arena_hash": "", "roster": [],
		"authored_topology_id": AUTHORED_TOPOLOGY_ID,
		"authored_arena_hash": "", "geometry_projection_hash": "", "geometry": {},
		"source_definitions_hash": "", "source_profiles_hash": "",
		"source_profiles": [], "source_target_gaps": [], "equipped": [], "blockers": []}
	if not world_state is Dictionary or not SkeletonGameState.is_valid(world_state) \
			or String((world_state as Dictionary).get("player_tile", "")) != TILE_ID \
			or not SkeletonGameState.can_act(world_state):
		return _reject(out, "Mass Grave world state is unavailable or cannot act")
	if trigger_id != TRIGGER_ID \
			or SkeletonWorldEncounter.resolve_trigger(trigger_id) != ENCOUNTER_ID:
		return _reject(out, "Mass Grave trigger no longer resolves to the authored encounter")
	if not source_setup is EncounterSetup:
		return _reject(out, "Live world encounter could not be assembled")
	var setup := source_setup as EncounterSetup
	if setup.id != ENCOUNTER_ID or setup.topology_id != TOPOLOGY_ID:
		return _reject(out, "Live encounter identity or arena changed")
	var template := SkeletonWorldEncounter.load_template(ENCOUNTER_ID)
	if template == null or template.topology_id != TOPOLOGY_ID:
		return _reject(out, "Authored encounter template is unavailable or changed")
	if not FileAccess.file_exists(ARENA_PATH):
		return _reject(out, "Authored standoff arena is unavailable")
	var arena := TacticalMapSpec.from_json_string(FileAccess.get_file_as_string(ARENA_PATH))
	if arena == null or arena.id != TOPOLOGY_ID:
		return _reject(out, "Authored standoff arena is invalid or changed")
	# Keep the existing encounter on its schema-1 carrier. The separate RT-only
	# arena supplies approved cells without rewriting legacy battle semantics.
	if arena.schema_version != TacticalMapSpec.LEGACY_SCHEMA_VERSION:
		return _reject(out, "Standoff arena changed; review its RT geometry before inspection")
	var authored_arena := BattleAssembler.load_arena(AUTHORED_TOPOLOGY_ID)
	var geometry: Dictionary = GeometryProjection.project(setup, arena, authored_arena)
	if not bool(geometry.get("ok", false)):
		return _reject(out, "D01 authored RT geometry differs: %s" % String(
			geometry.get("reason", "geometry projection failed")))
	var setup_data := setup.to_dict()
	var roster: Array = []
	var player_count := 0
	var enemy_count := 0
	for unit_value: Variant in setup_data["units"]:
		var unit: Dictionary = unit_value
		var character: Dictionary = unit["character"]
		var side := String(unit["side"])
		roster.append({"unit_id": String(unit["id"]), "side": side,
			"character_id": String(character["id"]),
			"display_name": String(character["display_name"]),
			"loadout_id": String(unit["loadout_id"]),
			"hp": int((character["stats"] as Dictionary)["hp"])})
		if side == "player":
			player_count += 1
		elif side == "enemy":
			enemy_count += 1
	if player_count != 1 or enemy_count != 2 or roster.size() != 3 \
			or String(roster[0]["unit_id"]) != "player" \
			or String(roster[0]["character_id"]) != "npc.qinghe.chen_yu" \
			or String(roster[1]["unit_id"]) != "robber_a" \
			or String(roster[2]["unit_id"]) != "robber_b" \
			or String(roster[1]["loadout_id"]) != ENEMY_LOADOUT \
			or String(roster[2]["loadout_id"]) != ENEMY_LOADOUT:
		return _reject(out, "Authored 1v2 roster or enemy loadouts changed")
	var source_profiles := project_source_profiles(setup_data, BattleAssembler.load_libs())
	if not bool(source_profiles.get("ok", false)):
		return _reject(out, String(source_profiles.get("diagnostic", "Source unit profiles are unavailable")))
	var setup_hash := StateHash.of(setup_data)
	var template_hash := StateHash.of(template.to_dict())
	var arena_hash := StateHash.of(arena.to_dict())
	if template_hash.is_empty() or setup_hash.is_empty() or arena_hash.is_empty():
		return _reject(out, "Source template, live setup or arena cannot be hashed")
	var state: Dictionary = world_state
	var player: Dictionary = state["player"]
	var equipped: Dictionary = (state[SkeletonGameState.INVENTORY_KEY] as Dictionary)["equipped"]
	var slots: Array = equipped.keys()
	slots.sort()
	var equipment_rows: Array = []
	for slot_value: Variant in slots:
		var item_id := String(equipped[slot_value])
		if not item_id.is_empty():
			equipment_rows.append({"slot": String(slot_value), "item_id": item_id})
	out["ok"] = true
	out["template_hash"] = template_hash
	out["setup_hash"] = setup_hash
	out["arena_hash"] = arena_hash
	out["authored_arena_hash"] = geometry["authored_arena_hash"]
	out["geometry_projection_hash"] = geometry["projection_hash"]
	out["geometry"] = geometry
	out["roster"] = roster
	out["source_definitions_hash"] = source_profiles["source_definitions_hash"]
	out["source_profiles_hash"] = source_profiles["source_profiles_hash"]
	out["source_profiles"] = source_profiles["source_profiles"]
	out["source_target_gaps"] = source_role_target_gaps(source_profiles["source_profiles"])
	out["equipped"] = equipment_rows
	out["player_resources"] = {"hp": SkeletonGameState.player_hp(state),
		"hp_max": SkeletonGameState.player_hp_max(state),
		"qi": int(player[SkeletonGameState.PLAYER_CURRENT_QI_KEY]),
		"qi_cap": int((player["stats"] as Dictionary)["inner"])}
	var group_detail := "已核对来源就近选敌；两名弩手的实时牌组与群战目标判定仍待映射。"
	if not (out["source_target_gaps"] as Array).is_empty():
		group_detail = "来源弩手就近选敌；陈羽柳叶飞刀需控制者，当前敌方无此角色。实时群战目标与牌组仍待映射。"
	out["blockers"] = [
		{"code": "group_mapping", "detail": group_detail},
		{"code": "world_route", "detail": "这场遭遇尚无正式实时内容、进入与战后收益事务。"},
	]
	return out


## A missing source role is a topology-independent target gap. This does not
## decide RT group targeting or whether a role could be reached on a cell board.
static func source_role_target_gaps(profiles: Array) -> Array:
	var gaps: Array = []
	for profile_value: Variant in profiles:
		if typeof(profile_value) != TYPE_DICTIONARY:
			continue
		var profile: Dictionary = profile_value
		var side := String(profile.get("side", ""))
		for slot_value: Variant in profile.get("slots", []):
			if typeof(slot_value) != TYPE_DICTIONARY:
				continue
			var slot: Dictionary = slot_value
			var rule := String(slot.get("target_rule", ""))
			var required_role := ""
			match rule:
				"priority_controller": required_role = TargetRules.ROLE_CONTROLLER
				"priority_crossbow": required_role = TargetRules.ROLE_CROSSBOW
				"enemy_leader": required_role = TargetRules.ROLE_LEADER
			if required_role.is_empty():
				continue
			var found := false
			for opponent_value: Variant in profiles:
				if typeof(opponent_value) != TYPE_DICTIONARY:
					continue
				var opponent: Dictionary = opponent_value
				if String(opponent.get("side", "")) == side:
					continue
				var roles_value: Variant = opponent.get("roles", null)
				if typeof(roles_value) == TYPE_ARRAY and (roles_value as Array).has(required_role):
					found = true
					break
			if not found:
				gaps.append({"unit_id": String(profile.get("unit_id", "")),
					"skill_id": String(slot.get("skill_id", "")),
					"target_rule": rule, "required_role": required_role})
	return gaps


## Project only the authored combat facts of this 1v2. No RT card count,
## timing, poise or cell geometry is inferred from the legacy source.
static func project_source_profiles(setup_data: Variant, legacy_libs: Variant) -> Dictionary:
	var denied := {"ok": false, "diagnostic": "", "source_definitions_hash": "",
		"source_profiles_hash": "", "source_profiles": []}
	if not setup_data is Dictionary or not legacy_libs is Dictionary:
		return _reject(denied, "D01 source setup or combat libraries are unavailable")
	var setup: Dictionary = setup_data
	var libs: Dictionary = legacy_libs
	if String(setup.get("id", "")) != ENCOUNTER_ID \
			or String(setup.get("topology_id", "")) != TOPOLOGY_ID \
			or typeof(setup.get("units", null)) != TYPE_ARRAY \
			or (setup["units"] as Array).size() != 3 \
			or typeof(libs.get("loadouts", null)) != TYPE_DICTIONARY \
			or typeof(libs.get("skills", null)) != TYPE_DICTIONARY \
			or typeof(libs.get("mindlaws", null)) != TYPE_DICTIONARY \
			or typeof(libs.get("statuses", null)) != TYPE_DICTIONARY:
		return _reject(denied, "D01 source encounter or validated libraries changed")
	var loadouts: Dictionary = libs["loadouts"]
	var skills: Dictionary = libs["skills"]
	var mindlaws: Dictionary = libs["mindlaws"]
	var statuses: Dictionary = libs["statuses"]
	# Resolve authored definitions through combat_lab's loader, which indexes IDs
	# independently of JSON filenames. The supplied library may be a test double.
	var authored_libs := BattleAssembler.load_libs()
	var selected_loadouts: Dictionary = {}
	var selected_skills: Dictionary = {}
	var selected_mindlaws: Dictionary = {}
	var selected_statuses: Dictionary = {}
	var referenced_statuses: Dictionary = {}
	var profiles: Array = []
	var expected_ids := ["player", "robber_a", "robber_b"]
	for index in 3:
		var unit_value: Variant = (setup["units"] as Array)[index]
		if typeof(unit_value) != TYPE_DICTIONARY:
			return _reject(denied, "D01 source unit is malformed")
		var unit: Dictionary = unit_value
		var unit_id := String(unit.get("id", ""))
		var expected_side := "player" if index == 0 else "enemy"
		var character_value: Variant = unit.get("character", null)
		if unit_id != expected_ids[index] or String(unit.get("side", "")) != expected_side \
				or typeof(character_value) != TYPE_DICTIONARY:
			return _reject(denied, "D01 1v2 source unit identity changed")
		var character: Dictionary = character_value
		var expected_character := "npc.qinghe.chen_yu" if index == 0 else \
			"npc.qinghe.grave_robber_%s" % ("a" if index == 1 else "b")
		var stats_value: Variant = character.get("stats", null)
		var statuses_value: Variant = character.get("statuses", null)
		var roles_value: Variant = unit.get("roles", null)
		if String(character.get("id", "")) != expected_character \
				or typeof(stats_value) != TYPE_DICTIONARY \
				or typeof(statuses_value) != TYPE_ARRAY \
				or typeof(roles_value) != TYPE_ARRAY \
				or typeof(unit.get("qi_regen", null)) != TYPE_INT:
			return _reject(denied, "D01 source character, stats, roles or Qi regeneration changed")
		var loadout_id := String(unit.get("loadout_id", ""))
		if index > 0 and loadout_id != ENEMY_LOADOUT:
			return _reject(denied, "D01 robber loadout identity changed")
		var loadout_value: Variant = loadouts.get(loadout_id, null)
		if not loadout_value is LoadoutDef:
			return _reject(denied, "D01 loadout is missing: %s" % loadout_id)
		var loadout: LoadoutDef = loadout_value
		if loadout.character_id != loadout_id:
			return _reject(denied, "D01 loadout definition identity changed: %s" % loadout_id)
		var loadout_data := loadout.to_dict()
		var loadout_hash := StateHash.of(loadout_data)
		if loadout_hash.is_empty():
			return _reject(denied, "D01 loadout cannot be hashed: %s" % loadout_id)
		selected_loadouts[loadout_id] = loadout_data
		if index > 0 and loadout.slots.size() != 1:
			return _reject(denied, "D01 robber source skill slots changed")
		if not loadout.lightness_id.is_empty():
			return _reject(denied, "D01 source lightness definition is not projected")
		var passive_id := loadout.passive_id
		var passive_hash := ""
		if index > 0 and not passive_id.is_empty():
			return _reject(denied, "D01 robber source passive changed")
		if not passive_id.is_empty():
			var passive_value: Variant = mindlaws.get(passive_id, null)
			if not passive_value is MindlawDef:
				return _reject(denied, "D01 source passive mindlaw is missing: %s" % passive_id)
			var passive: MindlawDef = passive_value
			if passive.id != passive_id or not _matches_authored_mindlaw(passive, authored_libs):
				return _reject(denied, "D01 source passive mindlaw changed: %s" % passive_id)
			var passive_data := passive.to_dict()
			passive_hash = StateHash.of(passive_data)
			if passive_hash.is_empty():
				return _reject(denied, "D01 source passive mindlaw cannot be hashed: %s" % passive_id)
			selected_mindlaws[passive_id] = passive_data
			if passive.trigger == "on_status_gained":
				if not _record_status_ref(referenced_statuses, passive.trigger_param):
					return _reject(denied, "D01 source passive status trigger is malformed")
			for effect_value: Variant in passive.effects:
				if not _record_effect_status_ref(referenced_statuses, effect_value):
					return _reject(denied, "D01 source passive status effect is malformed")
		for status_value: Variant in (statuses_value as Array):
			if typeof(status_value) != TYPE_DICTIONARY or not _record_status_ref(
					referenced_statuses, (status_value as Dictionary).get("status_id", null)):
				return _reject(denied, "D01 assembled character status is malformed")
		var slot_profiles: Array = []
		for slot_index in loadout.slots.size():
			var slot: Dictionary = loadout.slots[slot_index]
			for condition_value: Variant in slot.get("conditions", []):
				if typeof(condition_value) != TYPE_DICTIONARY:
					return _reject(denied, "D01 source slot condition is malformed")
				var condition: Dictionary = condition_value
				if condition.has("status") and not _record_status_ref(
						referenced_statuses, condition["status"]):
					return _reject(denied, "D01 source slot condition status is malformed")
			var skill_id := String(slot.get("skill_id", ""))
			var skill_value: Variant = skills.get(skill_id, null)
			if not skill_value is SkillDef:
				return _reject(denied, "D01 source skill is missing: %s" % skill_id)
			var skill: SkillDef = skill_value
			if skill.id != skill_id:
				return _reject(denied, "D01 source skill identity changed: %s" % skill_id)
			var target_rule := String(slot.get("target_rule", ""))
			if target_rule.is_empty():
				target_rule = skill.target_rule_default
			if not TargetRules.is_rule(target_rule) \
					or not skill.target_rules_allowed.has(target_rule):
				return _reject(denied, "D01 source target rule is unsupported: %s" % skill_id)
			if index > 0 and (skill_id != ENEMY_SKILL \
					or target_rule != ENEMY_TARGET_RULE \
					or skill.display_name != "柳叶飞刀" \
					or skill.action_type != "attack" or skill.cooldown != 0 \
					or skill.qi_cost != 0 or skill.attack_range != 3 \
					or skill.power != 60 or skill.damage_type != "physical" \
					or skill.accuracy_mod != 0 or not skill.effects.is_empty()):
				return _reject(denied, "D01 robber Liuye source profile changed")
			var skill_data := skill.to_dict()
			var skill_hash := StateHash.of(skill_data)
			if skill_hash.is_empty():
				return _reject(denied, "D01 source skill cannot be hashed: %s" % skill_id)
			selected_skills[skill_id] = skill_data
			if skill.consume_status != null and not _record_status_ref(
					referenced_statuses, skill.consume_status):
				return _reject(denied, "D01 source skill consumed status is malformed")
			for effect_value: Variant in skill.effects:
				if not _record_effect_status_ref(referenced_statuses, effect_value):
					return _reject(denied, "D01 source skill status effect is malformed")
			slot_profiles.append({"slot_index": slot_index, "skill_id": skill_id,
				"display_name": skill.display_name, "target_rule": target_rule,
				"skill_hash": skill_hash, "action_type": skill.action_type,
				"range": skill.attack_range, "power": skill.power,
				"qi_cost": skill.qi_cost, "cooldown": skill.cooldown})
		profiles.append({"unit_id": unit_id, "side": expected_side,
			"character_id": String(character["id"]), "loadout_id": loadout_id,
			"loadout_hash": loadout_hash, "stance": loadout.stance,
			"passive_id": passive_id, "passive_hash": passive_hash,
			"stats": (stats_value as Dictionary).duplicate(true),
			"statuses": (statuses_value as Array).duplicate(true),
			"qi_regen": int(unit["qi_regen"]), "roles": (roles_value as Array).duplicate(true),
			"slots": slot_profiles})
	for status_id_value: Variant in referenced_statuses:
		var status_id := String(status_id_value)
		var status_value: Variant = statuses.get(status_id, null)
		if not status_value is StatusDef:
			return _reject(denied, "D01 referenced status definition is missing: %s" % status_id)
		var status_def: StatusDef = status_value
		if status_def.id != status_id or not _matches_authored_status(status_def, authored_libs):
			return _reject(denied, "D01 referenced status definition changed: %s" % status_id)
		var status_data := status_def.to_dict()
		if StateHash.of(status_data).is_empty():
			return _reject(denied, "D01 referenced status cannot be hashed: %s" % status_id)
		selected_statuses[status_id] = status_data
	var definitions_hash := StateHash.of({"loadouts": selected_loadouts,
		"skills": selected_skills, "mindlaws": selected_mindlaws,
		"statuses": selected_statuses})
	var profiles_hash := StateHash.of(profiles)
	if definitions_hash.is_empty() or profiles_hash.is_empty():
		return _reject(denied, "D01 source definitions or profiles cannot be hashed")
	return {"ok": true, "diagnostic": "", "source_definitions_hash": definitions_hash,
		"source_profiles_hash": profiles_hash, "source_profiles": profiles}


static func _record_status_ref(refs: Dictionary, value: Variant) -> bool:
	if typeof(value) != TYPE_STRING or not String(value).begins_with("status."):
		return false
	refs[String(value)] = true
	return true


static func _record_effect_status_ref(refs: Dictionary, effect_value: Variant) -> bool:
	if typeof(effect_value) != TYPE_DICTIONARY:
		return false
	var effect: Dictionary = effect_value
	return not effect.has("status") or _record_status_ref(refs, effect["status"])


static func _matches_authored_mindlaw(definition: MindlawDef, authored_libs: Dictionary) -> bool:
	var definitions_value: Variant = authored_libs.get("mindlaws", null)
	if typeof(definitions_value) != TYPE_DICTIONARY:
		return false
	var authored: Variant = (definitions_value as Dictionary).get(definition.id, null)
	return authored is MindlawDef and (authored as MindlawDef).to_dict() == definition.to_dict()


static func _matches_authored_status(definition: StatusDef, authored_libs: Dictionary) -> bool:
	var definitions_value: Variant = authored_libs.get("statuses", null)
	if typeof(definitions_value) != TYPE_DICTIONARY:
		return false
	var authored: Variant = (definitions_value as Dictionary).get(definition.id, null)
	return authored is StatusDef and (authored as StatusDef).to_dict() == definition.to_dict()


static func _reject(out: Dictionary, diagnostic: String) -> Dictionary:
	out["diagnostic"] = diagnostic
	return out
