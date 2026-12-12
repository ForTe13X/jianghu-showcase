class_name D01WorldEncounterSourceAdmissionV3
extends RefCounted
## Source-owned rich build projection and independently materialized D01 content.
## Source-v3 producer; registry/Main/save/reward activation is a separate owner route.

const OwnershipCatalogs = preload("res://game/build/ownership_catalog_compatibility.gd")
const MAPPING_VERSION := 3
const SOURCE_ADMISSION_ID := "d01_mass_grave_source_v3"
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/rt_d01_mass_grave_source_v3"
const BASE_CONTENT_HASH := "ffd53fea9a126a70d5a89c5c1876b1e80d24c5d703f3653263555454e60dcea9"
const MATERIALIZED_HASH_PROTOCOL := "d01_materialized_content_v3"
const RULESET_ID := "rt.ruleset.d01_mass_grave_source_v3"
const SCENARIO_ID := "rt.scenario.d01_mass_grave_source_v3"
const TEMPLATE_PLAYER_DECK_ID := "rt.deck.d01_mass_grave_source_hero_v3"
const ROBBER_DECK_ID := "rt.deck.d01_mass_grave_source_robber_v3"
const SOURCE_TO_RT := {"skill.fist.hengsao_qianjun": "rt.skill.d01_hengsao_qianjun",
	"skill.palm.hantan_zhang": "rt.skill.d01_hantan_zhang",
	"skill.hidden_weapon.liuye_feidao": "rt.skill.d01_liuye_feidao",
	"skill.blade.pofeng_dao": "rt.skill.d01_pofeng_dao", "skill.support.huqishi": "rt.skill.huqishi"}
const SOURCE_ORDER := ["skill.fist.hengsao_qianjun", "skill.palm.hantan_zhang",
	"skill.hidden_weapon.liuye_feidao", "skill.blade.pofeng_dao", "skill.support.huqishi"]
const PARTICIPANT_MAP := {"player": "player", "robber_a": "npc.qinghe.grave_robber_a",
	"robber_b": "npc.qinghe.grave_robber_b"}
const SOURCE_JSON_PINS := {
	"encounters/grave_robbers.json": "be8710eb4edb01ecc2d6740f964ecc01de93aff32ea2f010cf67cf6688a67f50",
	"skills/hengsao_qianjun.json": "002f382bffbdb4b45ef0a2f23af06bf56cbf2470cad44c41e35eddc3af0debf0",
	"skills/hantan_zhang.json": "81048b1a05fb97c5c0e99bdc6ef8c3433721a9381f2164082d76999d85103681",
	"skills/liuye_feidao.json": "b1d498881e7427e641f7b6e7d1b5e7b812f8a21b5c1ed9283492459031a544e4",
	"skills/pofeng_dao.json": "00d4bf69571973b62842a9057d8a751bdc8582849da18b85b34ad05214dd7e55",
	"mindlaws/tiebushan.json": "62db59d6601686158815f12b38ce944dc0598671a8e7c859342e86c980941d94",
	"statuses/chill.json": "fa2ae6fcde3629ea09de9c470d95807e52f0e03e41d85875293649cb4ccae27a",
	"statuses/beishui.json": "c900023fbc987af048948f85ee95ceb8ae103696e66ddf330012ddd64313f05c",
	"loadouts/chen_yu.json": "9c2959df2e69850b8a0822cfd0457bd9038a609d423b5e551d9fda5502639234",
	"loadouts/bailian_crossbow.json": "6c99dd98eae15469b74af85213febc3779a311e9b60daddf9b48f3ece0f1524a",
}

const PlayerProjection = preload("res://game/build/rich_martial_source_projection.gd")
const WorldState = preload("res://labs/skeleton_lab/game_state.gd")
const RichInventory = preload("res://labs/loot_lab/inventory_v2.gd")
const RichCatalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const Martial = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const MartialCatalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const BuildResolver = preload("res://game/build/build_resolver.gd")
const SourceEncounter = preload("res://labs/skeleton_lab/world_encounter.gd")
const Readiness = preload("res://game/battle/d01_encounter_readiness.gd")
const Geometry = preload("res://game/battle/d01_mass_grave_large_geometry_projection.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const RtSkillDefScript = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const DeckDef = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const PassiveRules = preload("res://labs/combat_rt_lab/runtime/rt_passive_rules.gd")
const SourceAttack = preload("res://labs/combat_rt_lab/runtime/rt_source_attack_rules.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")


## Town-safe read-only preview. Definition availability never grants entitlement.
## No locality, can_act or pending-start gate applies to this detached query.
static func project_build(world_state: Dictionary, chosen: Dictionary = {}) -> Dictionary:
	if not WorldState.is_valid(world_state) or not RichInventory.is_valid(world_state[WorldState.INVENTORY_KEY]) \
			or not world_state.has(WorldState.MARTIAL_BUILD_KEY):
		return _build_failed("rich source preview requires the valid adopted inventory/martial pair")
	if world_state["player"]["loadout_id"] != "npc.qinghe.chen_yu":
		return _build_failed("rich source preview has no mapping for the preserved legacy preset")
	var pins := _check_source_definitions()
	if not bool(pins.get("ok", false)):
		return _build_failed(String(pins.get("diagnostic", "source definitions are unavailable")))
	var gear_catalog: Dictionary = OwnershipCatalogs.load_for_inventory(world_state[WorldState.INVENTORY_KEY])
	var martial_catalog: Dictionary = MartialCatalog.load_catalog()
	if not bool(gear_catalog.get("ok", false)) or not bool(martial_catalog.get("ok", false)):
		return _build_failed("actual rich source catalogs are unavailable")
	var loaded := _load_base()
	if not bool(loaded.get("ok", false)):
		return _build_failed(String(loaded.get("diagnostic", "V3 base content is unavailable")))
	# The source definition pin above fixes the actual player regeneration to six.
	return PlayerProjection.project(world_state, chosen, loaded["content"], gear_catalog, martial_catalog,
		{"source_to_rt": SOURCE_TO_RT, "source_order": SOURCE_ORDER, "ruleset_id": RULESET_ID,
		"player_qi_regen": 6, "source_pins": {"mapping_version": MAPPING_VERSION,
		"base_content_hash": BASE_CONTENT_HASH, "source_definitions_hash": pins["source_definitions_hash"]}})

static func plan_start(world_state: Dictionary, trigger_id: String = Readiness.TRIGGER_ID) -> Dictionary:
	if not WorldState.is_valid(world_state):
		return _failed("D01 V3 source world is invalid")
	if not (world_state[WorldState.ACTIVE_BATTLE_KEY] as Dictionary).is_empty():
		return _failed("a realtime attempt is already pending")
	if trigger_id != Readiness.TRIGGER_ID:
		return _failed("D01 V3 trigger differs from the admitted ordinary encounter")
	var projected := _project_source(world_state)
	if not bool(projected.get("ok", false)):
		return projected
	var snapshot: Dictionary = projected["setup_snapshot"]
	var request := {"context_kind": "ordinary_encounter", "trigger_id": Readiness.TRIGGER_ID,
		"source_admission_id": SOURCE_ADMISSION_ID, "encounter_id": Readiness.ENCOUNTER_ID,
		"source_world_hash": StateHash.of(world_state), "participant_map": PARTICIPANT_MAP.duplicate(),
		"player_actor_id": "player", "mapping_version": MAPPING_VERSION, "ruleset_id": RULESET_ID,
		"ruleset_version": 1, "content_hash": projected["content"]["content_hash"],
		"content_directory": CONTENT_DIRECTORY, "scenario_id": SCENARIO_ID, "setup_snapshot": snapshot,
		"return_context": {"screen_id": "world", "tile_id": Readiness.TILE_ID}}
	var result := {"ok": true, "source_mapping_complete": true, "world_entry_allowed": false,
		"request": request, "setup_hash": StateHash.of(snapshot), "diagnostic": ""}
	_freeze_tree(result)
	return result


static func content_for_setup(world_state: Dictionary, frozen_setup: Dictionary) -> Dictionary:
	var projected := _project_source(world_state)
	if not bool(projected.get("ok", false)):
		return projected
	if projected["setup_snapshot"] != frozen_setup \
			or StateHash.of(projected["setup_snapshot"]) != StateHash.of(frozen_setup):
		return _failed("D01 V3 frozen setup differs from independently rebuilt source facts")
	return {"ok": true, "content": projected["content"], "setup_hash": StateHash.of(frozen_setup), "diagnostic": ""}


static func build_opening(world_state: Dictionary, request: Dictionary,
		battle_id: String, seed: int) -> Dictionary:
	if seed < 0 or seed > 2147483647:
		return _failed("D01 V3 opening seed is outside the allocated battle stream range")
	var admitted := plan_start(world_state, String(request.get("trigger_id", "")))
	if not bool(admitted.get("ok", false)) or admitted.get("request", {}) != request:
		return _failed("D01 V3 opening request is stale or differs from actual current source")
	var prepared := content_for_setup(world_state, request["setup_snapshot"])
	if not bool(prepared.get("ok", false)):
		return prepared
	var state: Variant = Factory.begin(prepared["content"], SCENARIO_ID, battle_id, seed)
	if typeof(state) != TYPE_DICTIONARY:
		return _failed("D01 V3 factory rejected the independently materialized opening")
	var captured := Codec.capture_checkpoint(state)
	if not bool(captured.get("ok", false)):
		return _failed("D01 V3 opening checkpoint is invalid")
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	var restored := Codec.decode_checkpoint(payload, prepared["content"])
	if not bool(restored.get("ok", false)) or restored["state"] != state:
		return _failed("D01 V3 opening cannot restore against actual source content")
	return {"ok": true, "state": state, "checkpoint_payload": payload,
		"setup_hash": admitted["setup_hash"], "diagnostic": ""}


static func verify_checkpoint_submission(world_state: Dictionary, frozen_setup: Dictionary,
		saved_checkpoint: String, proposed_checkpoint: String, segment: Variant) -> Dictionary:
	var prepared := content_for_setup(world_state, frozen_setup)
	if not bool(prepared.get("ok", false)):
		return prepared
	var verified := Replay.verify(saved_checkpoint, prepared["content"], segment)
	if not bool(verified.get("ok", false)):
		return _failed("D01 V3 checkpoint segment differs from saved authority: %s" % verified.get("diagnostic", ""))
	var proposed := Codec.decode_checkpoint(proposed_checkpoint, prepared["content"])
	if not bool(proposed.get("ok", false)) or proposed.get("state", {}) != verified["state"]:
		return _failed("D01 V3 proposed checkpoint is not the exact reducer-replayed result")
	return {"ok": true, "state": verified["state"], "state_hash": verified["final_state_hash"], "diagnostic": ""}


static func _project_source(world_state: Dictionary) -> Dictionary:
	if not WorldState.is_valid(world_state) or String(world_state.get("player_tile", "")) != Readiness.TILE_ID \
			or not WorldState.can_act(world_state):
		return _failed("D01 V3 admission requires an able actual player at Mass Grave")
	if SourceEncounter.resolve_trigger(Readiness.TRIGGER_ID) != Readiness.ENCOUNTER_ID:
		return _failed("D01 V3 source trigger no longer resolves to its admitted template")
	# No chosen override: live admission always derives the actual current build.
	var build := project_build(world_state)
	if not bool(build.get("ok", false)):
		return _failed(String(build.get("diagnostic", "D01 V3 actual build cannot be projected")))
	var template: EncounterSetup = SourceEncounter.load_template(Readiness.ENCOUNTER_ID)
	if template == null or template.objective != "defeat" or not template.doctrine.is_empty():
		return _failed("D01 V3 source template is unavailable or changed")
	# Documented no-equipment carrier is used ONLY for source enemies/geometry.
	# Rich player effects below come solely from the actual owning build resolver.
	var carrier: EncounterSetup = SourceEncounter.assemble(world_state["player"], template)
	if carrier == null:
		return _failed("D01 V3 actual source identity/geometry carrier is invalid")
	var inspection := Readiness.project_source_profiles(carrier.to_dict(), BattleAssembler.load_libs())
	if not bool(inspection.get("ok", false)) or inspection.get("source_profiles", []).size() != 3:
		return _failed("D01 V3 real source enemy inspection failed")
	var geometry := Geometry.project(carrier)
	if not bool(geometry.get("ok", false)):
		return _failed(String(geometry.get("diagnostic", "D01 V3 approved large geometry is unavailable")))
	var loaded := _load_base()
	if not bool(loaded.get("ok", false)):
		return loaded
	var content: Dictionary = loaded["content"].duplicate()
	var scenario: Dictionary = (content["scenarios"][SCENARIO_ID] as RtScenarioDef).to_dict()
	var board: Dictionary = geometry["board"]
	for key: String in ["width", "height", "terrain", "tile_metadata", "elevation"]:
		if scenario.get(key) != board[key]:
			return _failed("D01 V3 template differs from approved source geometry: " + key)
	var player_deck: RtDeckDef = build["deck"]
	var skills: Dictionary = build["skills"].duplicate()
	var decks: Dictionary = {player_deck.id: player_deck, ROBBER_DECK_ID: content["decks"][ROBBER_DECK_ID]}
	if player_deck.id == ROBBER_DECK_ID or player_deck.id == TEMPLATE_PLAYER_DECK_ID:
		return _failed("D01 V3 actual deck identity collides with a source template identity")
	var enemy_profiles: Array[Dictionary] = []
	for index: int in range(3):
		var source: Dictionary = inspection["source_profiles"][index]
		var unit: Dictionary = scenario["units"][index]
		var is_player: bool = index == 0
		if String(unit["unit_id"]) != String(source["unit_id"]) \
				or unit["cell"] != board["actor_cells"].get(unit["unit_id"], []) \
				or String(source["character_id"]) != ("npc.qinghe.chen_yu" if is_player else PARTICIPANT_MAP[unit["unit_id"]]):
			return _failed("D01 V3 source actor identity or opening cell changed")
		if not (source["roles"] as Array).is_empty():
			return _failed("D01 V3 source roster acquired an unmapped role")
		unit.erase("passive_reaction")
		unit.erase("target_roles")
		unit.erase("source_status_ids")
		unit.erase(SourceAttack.PROFILE_KEY)
		if is_player:
			var actor: Dictionary = build["actor_profile"]
			unit["deck_id"] = player_deck.id
			unit["stats"] = actor["stats"].duplicate(true)
			unit["qi_regen_per_legacy_turn"] = actor["qi_regen_per_legacy_turn"]
			unit["passive_reactions"] = actor["passive_reactions"].duplicate(true)
			if not actor["source_status_ids"].is_empty():
				unit["source_status_ids"] = actor["source_status_ids"].duplicate()
			if actor.has(SourceAttack.PROFILE_KEY):
				unit[SourceAttack.PROFILE_KEY] = actor[SourceAttack.PROFILE_KEY].duplicate(true)
		else:
			if not _enemy_source_matches(source):
				return _failed("D01 V3 actual enemy skills/passive/statuses changed")
			var stats: Dictionary = source["stats"]
			unit["deck_id"] = ROBBER_DECK_ID
			unit["stats"] = {"hp": int(stats["hp"]), "hp_max": int(stats["hp"]),
				"qi": int(stats["inner"]), "qi_max": int(stats["inner"]), "poise": 25, "poise_max": 25,
				"attack": int(stats["attack"]) / 5, "defense": int(stats["defense"]) / 5,
				"speed": int(stats["speed"]), "evasion": int(stats["evasion"])}
			unit["qi_regen_per_legacy_turn"] = int(source["qi_regen"])
			unit["passive_reactions"] = {"schema_version": 1, "entries": []}
			enemy_profiles.append(source.duplicate(true))
		unit["move_rate_bp"] = 10000
	var parsed: RtScenarioDef = ScenarioDef.from_dict(scenario, content["rulesets"], decks)
	if parsed == null or parsed.to_dict() != scenario:
		return _failed("D01 V3 actual actor/build projection failed scenario17 validation")
	var damage_diagnostic := SourceAttack.content_damage_diagnostic(parsed, decks, skills)
	if not damage_diagnostic.is_empty():
		return _failed(damage_diagnostic)
	content["skills"] = skills
	content["decks"] = decks
	content["scenarios"] = {SCENARIO_ID: parsed}
	var materialized_hash := _materialized_content_hash(content)
	if materialized_hash.is_empty() or materialized_hash == BASE_CONTENT_HASH:
		return _failed("D01 V3 materialized content identity is invalid")
	content["content_hash"] = materialized_hash
	var snapshot := {"schema_version": 2, "mapping_version": MAPPING_VERSION,
		"player_loadout_id": String(world_state["player"]["loadout_id"]),
		"source_template_hash": StateHash.of(template.to_dict()), "source_carrier_hash": StateHash.of(carrier.to_dict()),
		"source_definitions_hash": inspection["source_definitions_hash"], "enemy_profiles_hash": StateHash.of(enemy_profiles),
		"geometry_projection": geometry.duplicate(true), "source_participant_map": PARTICIPANT_MAP.duplicate(),
		"build_snapshot": {"selection": build["selection"].duplicate(true),
			"inventory_hash": StateHash.of(world_state[WorldState.INVENTORY_KEY]),
			"martial_hash": StateHash.of(world_state[WorldState.MARTIAL_BUILD_KEY]),
			"projection_hash": build["projection_hash"], "source_pins": build["source_pins"].duplicate(true)},
		"resolved_skills": _serialize_definitions(skills), "player_deck": player_deck.to_dict(),
		"scenario": scenario, "materialized_content_hash": materialized_hash}
	return {"ok": true, "setup_snapshot": snapshot, "content": content, "diagnostic": ""}


static func _enemy_source_matches(source: Dictionary) -> bool:
	if source["loadout_id"] != "npc.qinghe.bailian_crossbow" or source["passive_id"] != "" \
			or not (source["statuses"] as Array).is_empty() or source["slots"].size() != 1:
		return false
	var slot: Dictionary = source["slots"][0]
	return slot["skill_id"] == "skill.hidden_weapon.liuye_feidao" and slot["target_rule"] == "nearest_enemy"


static func _check_source_definitions() -> Dictionary:
	for suffix: String in SOURCE_JSON_PINS:
		var raw: Variant = JSON.parse_string(FileAccess.get_file_as_string("res://labs/combat_lab/data/" + suffix))
		if typeof(raw) != TYPE_DICTIONARY or StateHash.of(raw) != SOURCE_JSON_PINS[suffix]:
			return _failed("D01 V3 source definition changed; remap " + suffix)
	return {"ok": true, "source_definitions_hash": StateHash.of(SOURCE_JSON_PINS), "diagnostic": ""}


static func _load_base() -> Dictionary:
	var loaded: Variant = Loader.load_directory(CONTENT_DIRECTORY)
	if typeof(loaded) != TYPE_DICTIONARY or loaded.get("content_hash", "") != BASE_CONTENT_HASH:
		return _failed("D01 V3 production base bundle differs from the admitted identity")
	if not loaded["rulesets"].has(RULESET_ID) or not loaded["scenarios"].has(SCENARIO_ID) \
			or not loaded["decks"].has(ROBBER_DECK_ID):
		return _failed("D01 V3 production base identities are incomplete")
	return {"ok": true, "content": loaded, "diagnostic": ""}


static func _serialize_definitions(definitions: Dictionary) -> Dictionary:
	var result: Dictionary = {}
	for id: String in definitions:
		result[id] = definitions[id].to_dict()
	return result


static func _materialized_content_hash(content: Dictionary) -> String:
	var source := {"protocol": MATERIALIZED_HASH_PROTOCOL, "base_content_hash": BASE_CONTENT_HASH}
	for kind: String in ["rulesets", "skills", "decks", "scenarios"]:
		source[kind] = _serialize_definitions(content[kind])
	return StateHash.of(source)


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
