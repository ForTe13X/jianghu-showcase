class_name BambooSourceAdmission
extends RefCounted
## Concrete world Bamboo source. Canonical field poses, real owned build and
## actual bamboo_ambush units are independently rebuilt at admission/restore.
## Lu's pinned bundle supplies reusable mechanics only, never its scene,
## companion, encounter identity or geometry. No live state writer or RNG.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Field = preload("res://game/world/bamboo_field_source.gd")
const Visit = preload("res://game/world/bamboo_field_visit.gd")
const Region = preload("res://game/battle/bamboo_scene_region.gd")
const Protocol = preload("res://game/battle/bamboo_battle_protocol.gd")
const RichProjection = preload("res://game/build/rich_martial_source_projection.gd")
const GearCatalog = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const MartialCatalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const MartialRules = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const OwnedMappings = preload("res://game/battle/escort_ledger_source_admission.gd")
const Encounter = preload("res://labs/skeleton_lab/world_encounter.gd")
const Rewards = preload("res://game/battle/world_encounter_reward_policy.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Ruleset = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Skill = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const SourceAttack = preload("res://labs/combat_rt_lab/runtime/rt_source_attack_rules.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const MAPPING_VERSION := 1
const TRIGGER_ID := "enc.qinghe.bamboo_ambush"
const ENCOUNTER_ID := "encounter.qinghe.bamboo_ambush"
const SOURCE_ADMISSION_ID := "bamboo_field_source_v1"
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/rt_lu_qing_mass_grave_v1"
const RULESET_ID := "rt.ruleset.bamboo_field_v1"
const SCENARIO_ID := "rt.scenario.bamboo_field_v1"
const BASE_RULESET_ID := "rt.ruleset.lu_qing_mass_grave_v1"
const BASE_SCENARIO_ID := "rt.scenario.lu_qing_mass_grave_v1"
const BASE_CONTENT_HASH := "09681ba0b15c5bfcb8facf745f5784bfb12233c636b16cdd33049ab3b16911eb"
const MATERIALIZED_HASH_PROTOCOL := "bamboo_field_materialized_content_v1"
const PARTICIPATION_POLICY := "concurrent_source_roster_v1"
const PARTICIPANT_MAP := {"player": "player", "netter": "npc.qinghe.bailian_netter", "thug": "npc.qinghe.bailian_thug_b"}
const FIELD_ACTOR_IDS := {"player": "player", "netter": "scout", "thug": "raider"}
const LEGACY_IDS := {"netter": "bandit_a", "thug": "bandit_b"}
const MECHANICS_IDS := {"netter": "netter", "thug": "saber"}
const ENEMY_SKILLS := {"netter": "rt.skill.mass_grave_pao_wang_v1", "thug": "rt.skill.mass_grave_pudao_v1"}
const SOURCE_JSON_PINS := {
	"encounters/bamboo_ambush.json": "84f934a00790b3dff2b74d03175ce093813cdcd32c5ba90679d96188657038f6",
	"loadouts/bailian_netter.json": "0921cf48537077e2666af7317c0ebfb748f3e88b288c9bfdb990af24605e52dd",
	"loadouts/bailian_thug.json": "b8666f95a34128894773fad1cf90e2397cfe98baaaa0ae52afd08432b6e562ff",
	"loadouts/chen_yu.json": "9c2959df2e69850b8a0822cfd0457bd9038a609d423b5e551d9fda5502639234",
	"mindlaws/tiebushan.json": "62db59d6601686158815f12b38ce944dc0598671a8e7c859342e86c980941d94",
	"skills/hantan_zhang.json": "81048b1a05fb97c5c0e99bdc6ef8c3433721a9381f2164082d76999d85103681",
	"skills/hengsao_qianjun.json": "002f382bffbdb4b45ef0a2f23af06bf56cbf2470cad44c41e35eddc3af0debf0",
	"skills/liuye_feidao.json": "b1d498881e7427e641f7b6e7d1b5e7b812f8a21b5c1ed9283492459031a544e4",
	"skills/pofeng_dao.json": "00d4bf69571973b62842a9057d8a751bdc8582849da18b85b34ad05214dd7e55",
	"skills/pudao_kan.json": "117f2c2aceda5b5b816252234cd1c99518bd157cdac91838d9a1a9e36110a44a",
	"skills/pao_wang.json": "ecd21b80cd2271b9ad32818b4c07a1247d0ad86b57f4e80043bfe7acd0a3acbf",
	"statuses/beishui.json": "c900023fbc987af048948f85ee95ceb8ae103696e66ddf330012ddd64313f05c",
	"statuses/chill.json": "fa2ae6fcde3629ea09de9c470d95807e52f0e03e41d85875293649cb4ccae27a",
	"statuses/net.json": "5a9c2fe02a0cf8f885daf12d6d4cb8893c115761db041800dbdadef7955e4590"}


static func project_build(world: Dictionary, chosen: Dictionary = {}) -> Dictionary:
	var loaded := _load_mechanics()
	if not loaded["ok"]: return loaded
	var sources := _source_definitions()
	if not sources["ok"]: return sources
	return _owned_build(world, chosen, loaded["content"], sources["source_definitions_hash"])


static func plan_start(world: Dictionary, requested_trigger_id: String) -> Dictionary:
	if requested_trigger_id != TRIGGER_ID:
		return _failed("Bamboo source accepts only its actual encounter trigger")
	if not World.is_valid(world) or not world[World.ACTIVE_BATTLE_KEY].is_empty():
		return _failed("Bamboo start requires a valid nonpending world")
	# Main proves local interaction reach or the canonical rolled arrival. This
	# pure source independently proves identity, current locality and real poses.
	var projected := _project_source(world)
	if not projected["ok"]: return projected
	var reward := Rewards.describe(TRIGGER_ID)
	if not reward["ok"] or not Protocol.reward_snapshot_valid(reward["reward_snapshot"]):
		return _failed("Bamboo ordinary reward source is unavailable")
	var setup: Dictionary = projected["setup_snapshot"]
	var request := {"context_kind": "ordinary_field_encounter", "trigger_id": TRIGGER_ID,
		"source_admission_id": SOURCE_ADMISSION_ID, "encounter_id": ENCOUNTER_ID,
		"source_world_hash": StateHash.of(world), "participant_map": PARTICIPANT_MAP.duplicate(),
		"player_actor_id": "player", "mapping_version": MAPPING_VERSION, "ruleset_id": RULESET_ID,
		"ruleset_version": 1, "content_hash": projected["content"]["content_hash"],
		"content_directory": CONTENT_DIRECTORY, "scenario_id": SCENARIO_ID, "setup_snapshot": setup,
		"return_context": return_context(setup["visit_before"]),
		"reward_snapshot": reward["reward_snapshot"].duplicate(true),
		"frozen_cost_policy": Protocol.frozen_cost_policy()}
	_freeze(request)
	return {"ok": true, "request": request, "setup_hash": StateHash.of(setup), "diagnostic": ""}


static func content_for_setup(world: Dictionary, frozen_setup: Dictionary) -> Dictionary:
	var projected := _project_source(world)
	if not projected["ok"]: return projected
	if projected["setup_snapshot"] != frozen_setup:
		return _failed("Bamboo frozen setup differs from independently rebuilt current sources")
	return projected


static func build_opening(world: Dictionary, request: Dictionary, battle_id: String, seed: int) -> Dictionary:
	if not Protocol.battle_id_valid(battle_id) or seed < 0 or seed > 2147483647:
		return _failed("Bamboo opening requires its allocated identity and bounded seed")
	var admitted := plan_start(world, TRIGGER_ID)
	if not admitted["ok"] or admitted["request"] != request:
		return _failed("Bamboo opening request differs from independently rebuilt current facts")
	var prepared := content_for_setup(world, request["setup_snapshot"])
	if not prepared["ok"]: return prepared
	var state: Variant = Factory.begin(prepared["content"], SCENARIO_ID, battle_id, seed)
	if not state is Dictionary: return _failed("Bamboo factory rejected actual source content")
	var captured := Codec.capture_checkpoint(state)
	if not captured.get("ok", false): return _failed("Bamboo opening checkpoint is invalid")
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	var decoded := Codec.decode_checkpoint(payload, prepared["content"])
	if not decoded.get("ok", false) or decoded["state"] != state:
		return _failed("Bamboo opening checkpoint does not round trip against the source")
	return {"ok": true, "state": state, "checkpoint_payload": payload,
		"setup_hash": StateHash.of(request["setup_snapshot"]), "diagnostic": ""}


static func return_context(visit: Dictionary) -> Dictionary:
	return {"screen_id": "encounter", "tile_id": Field.TILE_ID, "source_id": visit["source_id"],
		"source_hash": visit["source_hash"], "player_body_subpx": visit["player_body_subpx"].duplicate(),
		"facing": visit["facing"]}


static func _project_source(world: Dictionary) -> Dictionary:
	if not World.is_valid(world) or not World.can_act(world) or world["player_tile"] != Field.TILE_ID:
		return _failed("Bamboo source requires an able actual player on the actual Bamboo tile")
	var context := Field.compile()
	var visit := World.bamboo_field_visit(world)
	if context == null or not Visit.validate_snapshot(context, visit):
		return _failed("Bamboo source requires its valid current field visit")
	var region := Region.extract(context, Visit.project(context, visit))
	if not region.get("ok", false): return _failed("Bamboo source region refused: " + String(region.get("diagnostic", "")))
	var sources := _source_definitions()
	if not sources["ok"]: return sources
	var loaded := _load_mechanics()
	if not loaded["ok"]: return loaded
	var content: Dictionary = loaded["content"]
	var build := _owned_build(world, {}, content, sources["source_definitions_hash"])
	if not build["ok"]: return build
	var geometry: Dictionary = region["geometry"]
	var deck: RtDeckDef = build["deck"]
	var decks := {deck.id: deck}
	var skills: Dictionary = build["skills"].duplicate()
	var units: Array = []
	var enemies: Array = []
	for actor_id: String in ["player", "netter", "thug"]:
		var mechanics_id: String = "player" if actor_id == "player" else MECHANICS_IDS[actor_id]
		var unit: Dictionary = loaded["unit_templates"][mechanics_id].duplicate(true)
		# Audited against Scenario._parse_unit: the pinned three base templates
		# add only initial momentum, source Qi regen, ordered passives and the
		# netter's target_roles to the six required fields. All remain supported.
		# Their two spatial-only fields are forbidden even when empty/default.
		unit.erase("lightness_tags")
		unit.erase("move_rate_bp")
		unit["unit_id"] = actor_id
		unit["cell"] = geometry["actor_anchors"][FIELD_ACTOR_IDS[actor_id]]["cell"].duplicate()
		if actor_id == "player":
			unit["deck_id"] = deck.id
			var actor: Dictionary = build["actor_profile"]
			for key: String in ["stats", "qi_regen_per_legacy_turn", "passive_reactions"]:
				unit[key] = actor[key].duplicate(true) if actor[key] is Dictionary else actor[key]
			for key: String in ["source_status_ids", SourceAttack.PROFILE_KEY]:
				unit.erase(key)
				if actor.has(key) and not actor[key].is_empty(): unit[key] = actor[key].duplicate(true)
		else:
			var source: Dictionary = sources["enemies"][actor_id]
			var actual: Dictionary = source["character"]["stats"]
			unit["stats"] = {"hp": int(actual["hp"]), "hp_max": int(actual["hp"]),
				"qi": int(actual["inner"]), "qi_max": int(actual["inner"]), "poise": 35, "poise_max": 35,
				"attack": int(actual["attack"]) / 5, "defense": int(actual["defense"]) / 5,
				"speed": int(actual["speed"]), "evasion": int(actual["evasion"])}
			unit["qi_regen_per_legacy_turn"] = source["qi_regen"]
			var enemy_deck := _enemy_deck(actor_id, sources["loadouts"][actor_id], content)
			if enemy_deck == null: return _failed("Bamboo actual enemy loadout has no exact mechanics mapping")
			unit["deck_id"] = enemy_deck.id
			decks[enemy_deck.id] = enemy_deck
			for card: Dictionary in enemy_deck.cards:
				skills[card["skill_id"]] = content["skills"][card["skill_id"]]
			enemies.append({"actor_id": actor_id, "character_id": PARTICIPANT_MAP[actor_id],
				"loadout_id": source["loadout_id"], "source_unit": source.duplicate(true),
				"source_loadout": sources["loadouts"][actor_id].duplicate(true),
				"authored_skill_id": enemy_deck.cards[0]["skill_id"],
				"authored_role_profile": unit.get("npc_role_profile", {}).duplicate(true)})
		units.append(unit)
	# The source declares only H0 feet and opaque blocked cells. Flat rules do
	# not invent blocker heights, stairs, terrain costs or lightness routes.
	var scenario := {"schema_version": 18, "id": SCENARIO_ID, "ruleset_id": RULESET_ID,
		"width": geometry["width"], "height": geometry["height"], "objective": "defeat",
		"terrain": geometry["terrain"].duplicate(), "units": units, "reinforcements": [],
		"tile_metadata": {"traversal_costs": [], "cover_cells": [], "walk_costs_bp": []},
		"navigation_policy": "best_path_v1"}
	var parsed: RtScenarioDef = Scenario.from_dict(scenario, content["rulesets"], decks)
	if parsed == null or parsed.to_dict() != scenario:
		return _failed("Bamboo source scenario failed exact typed round trip")
	var damage_diagnostic := SourceAttack.content_damage_diagnostic(parsed, decks, skills)
	if not damage_diagnostic.is_empty(): return _failed(damage_diagnostic)
	content["skills"] = skills
	content["decks"] = decks
	content["scenarios"] = {SCENARIO_ID: parsed}
	content["content_hash"] = materialized_content_hash(content)
	var setup := {"schema_version": 1, "mapping_version": MAPPING_VERSION,
		"player_loadout_id": world["player"]["loadout_id"], "source_template_hash": sources["source_template_hash"],
		"source_definitions_hash": sources["source_definitions_hash"], "geometry": geometry,
		"field_source": context.snapshot(), "visit_before": visit.duplicate(true),
		"participation_policy": PARTICIPATION_POLICY, "source_participant_map": PARTICIPANT_MAP.duplicate(),
		"enemy_profiles": enemies, "build_snapshot": {"selection": build["selection"].duplicate(true),
			"inventory_hash": StateHash.of(world[World.INVENTORY_KEY]),
			"martial_hash": StateHash.of(world[World.MARTIAL_BUILD_KEY]), "projection_hash": build["projection_hash"],
			"source_pins": build["source_pins"].duplicate(true)},
		"resolved_skills": _serialize(skills), "player_deck": deck.to_dict(),
		"scenario": scenario, "materialized_content_hash": content["content_hash"]}
	return {"ok": true, "content": content, "setup_snapshot": setup,
		"setup_hash": StateHash.of(setup), "diagnostic": ""}


static func _owned_build(world: Dictionary, chosen: Dictionary, content: Dictionary,
		definitions_hash: String) -> Dictionary:
	if not World.is_valid(world) or not world.has(World.MARTIAL_BUILD_KEY):
		return _failed("Bamboo source requires the actual adopted rich inventory/martial build")
	var gear := GearCatalog.load()
	var martial := MartialCatalog.load_v2()
	if not gear.get("ok", false) or not martial.get("ok", false):
		return _failed("Bamboo owned inventory/martial catalogs are unavailable")
	var selection: Dictionary = MartialRules.selection(world.get(World.MARTIAL_BUILD_KEY, {}),
		world.get(World.INVENTORY_KEY, {}).get("equipped", {})) if chosen.is_empty() else chosen
	var selected_cards: Variant = selection.get("cards", [])
	if selected_cards is Array:
		for card: Variant in selected_cards:
			if card is Dictionary and card.get("technique_id") == "skill.lightness.zhuifeng_zong":
				return _failed("Bamboo H0 source has no authored lightness route; selected 追风纵 is unsupported here")
	var mapping: Dictionary = OwnedMappings.SOURCE_TO_RT.duplicate()
	mapping.erase("skill.lightness.zhuifeng_zong")
	var order: Array = OwnedMappings.SOURCE_ORDER.duplicate()
	order.erase("skill.lightness.zhuifeng_zong")
	return RichProjection.project(world, chosen, content, gear, martial,
		{"source_to_rt": mapping, "source_order": order, "ruleset_id": RULESET_ID,
		"player_qi_regen": 6, "source_pins": {"mapping_version": MAPPING_VERSION,
			"base_content_hash": BASE_CONTENT_HASH, "source_definitions_hash": definitions_hash}})


static func _enemy_deck(actor_id: String, source_loadout: Dictionary, content: Dictionary) -> RtDeckDef:
	var mapping := {"skill.net.pao_wang": "rt.skill.mass_grave_pao_wang_v1",
		"skill.blade.pudao_kan": "rt.skill.mass_grave_pudao_v1"}
	var cards: Array = []
	var slots: Array = source_loadout["slots"]
	for index in slots.size():
		var slot: Dictionary = slots[index]
		if not mapping.has(slot["skill_id"]) or slot["target_rule"] != "nearest_enemy" \
				or not (slot["conditions"] as Array).is_empty(): return null
		for copy in 2:
			cards.append({"instance_id": "%s_%d_%d" % [actor_id, index, copy],
				"skill_id": mapping[slot["skill_id"]]})
	return Deck.from_dict({"schema_version": 3, "id": "rt.deck.bamboo_%s_v1" % actor_id,
		"ruleset_id": RULESET_ID, "cards": cards}, content["rulesets"], content["skills"])


static func _source_definitions() -> Dictionary:
	for suffix: String in SOURCE_JSON_PINS:
		var raw: Variant = JSON.parse_string(FileAccess.get_file_as_string("res://labs/combat_lab/data/" + suffix))
		if not raw is Dictionary or StateHash.of(raw) != SOURCE_JSON_PINS[suffix]:
			return _failed("Bamboo actual source definition changed: " + suffix)
	if Encounter.resolve_trigger(TRIGGER_ID) != ENCOUNTER_ID:
		return _failed("Bamboo trigger no longer maps its actual encounter")
	var template: EncounterSetup = Encounter.load_template(ENCOUNTER_ID)
	if template == null or template.objective != "defeat" or not template.doctrine.is_empty():
		return _failed("Bamboo actual encounter template is unavailable")
	var libraries := BattleAssembler.load_libs()
	var enemies: Dictionary = {}
	var loadouts: Dictionary = {}
	var source_units: Array = template.to_dict()["units"]
	if source_units.size() != 3: return _failed("Bamboo actual source roster changed")
	for actor_id: String in ["netter", "thug"]:
		for unit: Dictionary in source_units:
			if unit["id"] != LEGACY_IDS[actor_id]: continue
			if unit["side"] != "enemy" or unit["character"]["id"] != PARTICIPANT_MAP[actor_id] \
					or unit["wave"] != (0 if actor_id == "netter" else 1):
				return _failed("Bamboo original enemy identity, side or legacy wave changed")
			var loadout: Variant = libraries["loadouts"].get(unit["loadout_id"])
			if not loadout is LoadoutDef: return _failed("Bamboo actual enemy loadout is unavailable")
			enemies[actor_id] = unit.duplicate(true)
			loadouts[actor_id] = loadout.to_dict()
	if enemies.size() != 2: return _failed("Bamboo actual enemies are missing")
	var definitions := {"json_pins": SOURCE_JSON_PINS.duplicate(),
		"encounter": template.to_dict(), "enemy_loadouts": loadouts}
	return {"ok": true, "source_template_hash": StateHash.of(template.to_dict()),
		"source_definitions_hash": StateHash.of(definitions), "enemies": enemies,
		"loadouts": loadouts, "diagnostic": ""}


static func _load_mechanics() -> Dictionary:
	var base: Variant = Loader.load_directory(CONTENT_DIRECTORY)
	if not base is Dictionary or base.get("content_hash") != BASE_CONTENT_HASH:
		return _failed("Bamboo reusable mechanics bundle differs from its exact admitted pin")
	var raw: Dictionary = base["rulesets"][BASE_RULESET_ID].to_dict()
	raw["id"] = RULESET_ID
	raw["board_cell_limit"] = 4096 # Existing kernel ceiling; never admit the full6144-cell field.
	raw["movement_policy"] = "fixed"
	raw["minimum_walk_ticks"] = 0
	raw["lightness_policy"] = "none"
	raw["npc_action_policy"] = "flat_roles_ready_v1"
	var ruleset: RtRulesetDef = Ruleset.from_dict(raw)
	if ruleset == null or ruleset.to_dict() != raw:
		return _failed("Bamboo flat ruleset failed exact typed round trip")
	var skills: Dictionary = {}
	var skill_ids: Array = OwnedMappings.SOURCE_TO_RT.values().duplicate()
	skill_ids.erase("rt.skill.escort_zhuifeng_v1")
	skill_ids.append("rt.skill.mass_grave_pudao_v1")
	skill_ids.append("rt.skill.mass_grave_pao_wang_v1")
	for id: String in skill_ids:
		var skill: RtSkillDef = Skill.from_dict(base["skills"][id].to_dict(), ruleset)
		if skill == null: return _failed("Bamboo reusable skill is outside its explicit flat ruleset")
		skills[id] = skill
	var templates: Dictionary = {}
	for unit: Dictionary in base["scenarios"][BASE_SCENARIO_ID].to_dict()["units"]:
		if ["player", "netter", "saber"].has(unit["unit_id"]): templates[unit["unit_id"]] = unit.duplicate(true)
	return {"ok": true, "content": {"schema_version": Loader.BUNDLE_SCHEMA_VERSION,
		"rulesets": {RULESET_ID: ruleset}, "skills": skills,
		"decks": {}, "scenarios": {}}, "unit_templates": templates, "diagnostic": ""}


static func materialized_content_hash(content: Dictionary) -> String:
	return StateHash.of({"protocol": MATERIALIZED_HASH_PROTOCOL, "base_content_hash": BASE_CONTENT_HASH,
		"rulesets": _serialize(content["rulesets"]), "skills": _serialize(content["skills"]),
		"decks": _serialize(content["decks"]), "scenarios": _serialize(content["scenarios"])})


static func _serialize(definitions: Dictionary) -> Dictionary:
	var result: Dictionary = {}
	for id: String in definitions: result[id] = definitions[id].to_dict()
	return result


static func _freeze(value: Variant) -> void:
	if value is Dictionary:
		for child: Variant in value.values(): _freeze(child)
		value.make_read_only()
	elif value is Array:
		for child: Variant in value: _freeze(child)
		value.make_read_only()


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "request": {}, "content": {}, "setup_snapshot": {}, "diagnostic": reason}
