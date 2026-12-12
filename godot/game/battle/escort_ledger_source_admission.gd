class_name EscortLedgerSourceAdmission
extends RefCounted
## Concrete ordinary indoor source. Availability of a definition never grants a
## technique, equipment, HP, Qi or a different pose. No live writer or RNG.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Geometry = preload("res://labs/skeleton_lab/locations/escort_ledger_geometry.gd")
const RichProjection = preload("res://game/build/rich_martial_source_projection.gd")
const GearCatalog = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const MartialCatalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const SourceEncounter = preload("res://labs/skeleton_lab/world_encounter.gd")
const Rewards = preload("res://game/battle/world_encounter_reward_policy.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const SourceAttack = preload("res://labs/combat_rt_lab/runtime/rt_source_attack_rules.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Protocol = preload("res://game/battle/escort_ledger_battle_protocol.gd")

const MAPPING_VERSION := 1
const TRIGGER_ID := "enc.qinghe.escort_ledger"
const ENCOUNTER_ID := "encounter.qinghe.escort_ledger"
const SOURCE_ADMISSION_ID := "escort_ledger_source_v1"
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/rt_escort_ledger_source_v1"
const RULESET_ID := "rt.ruleset.escort_ledger_source_v1"
const SCENARIO_ID := "rt.scenario.escort_ledger_source_v1"
const BASE_CONTENT_HASH := "50a473d04e4bffa9c9f98833c30275da326b2d53eac321ca71b0ddd51a912203"
const MATERIALIZED_HASH_PROTOCOL := "escort_ledger_materialized_content_v1"
const PARTICIPANT_MAP := {"player": "player", "saber": "npc.qinghe.escort_ledger_saber",
	"crossbow": "npc.qinghe.escort_ledger_crossbow"}
const SOURCE_TO_RT := {"skill.fist.hengsao_qianjun": "rt.skill.d01_hengsao_qianjun",
	"skill.palm.hantan_zhang": "rt.skill.d01_hantan_zhang",
	"skill.hidden_weapon.liuye_feidao": "rt.skill.d01_liuye_feidao",
	"skill.blade.pofeng_dao": "rt.skill.d01_pofeng_dao", "skill.support.huqishi": "rt.skill.huqishi",
	"skill.lightness.zhuifeng_zong": "rt.skill.escort_zhuifeng_v1"}
const SOURCE_ORDER := ["skill.fist.hengsao_qianjun", "skill.palm.hantan_zhang",
	"skill.hidden_weapon.liuye_feidao", "skill.blade.pofeng_dao", "skill.support.huqishi",
	"skill.lightness.zhuifeng_zong"]
const SOURCE_JSON_PINS := {
	"encounters/escort_ledger.json": "154fff449a7c76d04192e6d3cf8e8050fdf826c2185fcbfc643f0283d435058a",
	"loadouts/bailian_crossbow.json": "6c99dd98eae15469b74af85213febc3779a311e9b60daddf9b48f3ece0f1524a",
	"loadouts/bailian_thug.json": "b8666f95a34128894773fad1cf90e2397cfe98baaaa0ae52afd08432b6e562ff",
	"loadouts/chen_yu.json": "9c2959df2e69850b8a0822cfd0457bd9038a609d423b5e551d9fda5502639234",
	"mindlaws/tiebushan.json": "62db59d6601686158815f12b38ce944dc0598671a8e7c859342e86c980941d94",
	"skills/hantan_zhang.json": "81048b1a05fb97c5c0e99bdc6ef8c3433721a9381f2164082d76999d85103681",
	"skills/hengsao_qianjun.json": "002f382bffbdb4b45ef0a2f23af06bf56cbf2470cad44c41e35eddc3af0debf0",
	"skills/liuye_feidao.json": "b1d498881e7427e641f7b6e7d1b5e7b812f8a21b5c1ed9283492459031a544e4",
	"skills/pofeng_dao.json": "00d4bf69571973b62842a9057d8a751bdc8582849da18b85b34ad05214dd7e55",
	"skills/pudao_kan.json": "117f2c2aceda5b5b816252234cd1c99518bd157cdac91838d9a1a9e36110a44a",
	"statuses/beishui.json": "c900023fbc987af048948f85ee95ceb8ae103696e66ddf330012ddd64313f05c",
	"statuses/chill.json": "fa2ae6fcde3629ea09de9c470d95807e52f0e03e41d85875293649cb4ccae27a"
}


## Detached preview: actual owned build, regardless of current locality. Pending
## restore uses the same pinned v2 catalogs; old sources keep their v1 catalogs.
static func project_build(world: Dictionary, chosen: Dictionary = {}) -> Dictionary:
	var loaded := _load_base()
	if not loaded["ok"]: return loaded
	var pins := _check_source_definitions()
	if not pins["ok"]: return pins
	var martial := MartialCatalog.load_v2()
	var gear := GearCatalog.load()
	if not martial.get("ok", false) or not gear.get("ok", false):
		return _failed("ledger source requires its actual versioned owned-build catalogs")
	var profile := MartialCatalog.lightness_profile(martial, "skill.lightness.zhuifeng_zong")
	var skill: Dictionary = loaded["content"]["skills"]["rt.skill.escort_zhuifeng_v1"].to_dict()
	if profile.is_empty() or profile["rt_skill_id"] != skill["id"]:
		return _failed("ledger lightness source profile differs from the executable definition")
	for key: String in ["qi_cost", "startup_ticks", "active_ticks", "recovery_ticks"]:
		if profile[key] != skill[key]: return _failed("ledger lightness timing/cost source changed: " + key)
	for key: String in ["ability_tag", "max_span", "max_rise", "max_drop"]:
		if profile[key] != skill["lightness_profile"][key]:
			return _failed("ledger lightness capability source changed: " + key)
	return RichProjection.project(world, chosen, loaded["content"], gear, martial,
		{"source_to_rt": SOURCE_TO_RT, "source_order": SOURCE_ORDER, "ruleset_id": RULESET_ID,
		"player_qi_regen": 6, "source_pins": {"mapping_version": MAPPING_VERSION,
		"base_content_hash": BASE_CONTENT_HASH, "source_definitions_hash": pins["source_definitions_hash"]}})


static func plan_start(world: Dictionary, requested_actor_id: String) -> Dictionary:
	if not World.is_valid(world) or not world[World.ACTIVE_BATTLE_KEY].is_empty():
		return _failed("ledger start requires a valid nonpending world")
	var eligibility := interaction_diagnostic(world, requested_actor_id)
	if not eligibility.is_empty(): return _failed(eligibility)
	var projected := _project_source(world)
	if not projected["ok"]: return projected
	var reward := Rewards.describe(TRIGGER_ID)
	if not reward["ok"] or reward["reward_snapshot"]["table_id"] != "loot.qinghe.escort_scrap":
		return _failed("ledger ordinary reward recipe is unavailable")
	var setup: Dictionary = projected["setup_snapshot"]
	var request := {"context_kind": "ordinary_scene_encounter", "trigger_id": TRIGGER_ID,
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


static func interaction_diagnostic(world: Dictionary, actor_id: String) -> String:
	if not World.is_valid(world) or not World.can_act(world): return "ledger interaction requires an able actual player"
	var visit := World.escort_ledger_visit(world)
	if visit.is_empty() or visit["tile_id"] != Geometry.TILE_ID \
			or visit["geometry_hash"] != Geometry.geometry_hash() or visit["encounter_cleared"] \
			or not String(visit.get("last_encounter_battle_id", "")).is_empty():
		return "ledger encounter requires the initial uncleared actual room visit"
	var anchors: Dictionary = Geometry.definition()["actor_anchors"]
	if not anchors.has(actor_id): return "ledger interaction has no authored guard identity"
	var target: Array = anchors[actor_id]
	var cell: Array = visit["cell"]
	if Geometry.standing_height(target) != visit["height"] \
			or absi(int(target[0]) - int(cell[0])) + absi(int(target[1]) - int(cell[1])) != 1:
		return "ledger guard requires actual same-height cardinal adjacency"
	return ""


static func content_for_setup(world: Dictionary, frozen_setup: Dictionary) -> Dictionary:
	var projected := _project_source(world)
	if not projected["ok"]: return projected
	if projected["setup_snapshot"] != frozen_setup:
		return _failed("ledger frozen setup differs from independently rebuilt current facts")
	return {"ok": true, "content": projected["content"], "setup_hash": StateHash.of(frozen_setup), "diagnostic": ""}


static func build_opening(world: Dictionary, request: Dictionary, battle_id: String, seed: int) -> Dictionary:
	if seed < 0 or seed > 2147483647 or not battle_id.begins_with("rt.battle.escort_ledger_"):
		return _failed("ledger opening has an invalid allocated identity or seed")
	# Admission intent was proved before allocation. Reconstruct every supplied
	# request pin now; a request's self-hash is never its source authorization.
	var candidate_actor := ""
	for actor_id: String in ["saber", "crossbow"]:
		if interaction_diagnostic(world, actor_id).is_empty(): candidate_actor = actor_id
	if candidate_actor.is_empty(): return _failed("ledger opening has no actual eligible guard")
	var admitted := plan_start(world, candidate_actor)
	if not admitted["ok"] or admitted["request"] != request: return _failed("ledger opening request is stale")
	var prepared := content_for_setup(world, request["setup_snapshot"])
	if not prepared["ok"]: return prepared
	var state: Variant = Factory.begin(prepared["content"], SCENARIO_ID, battle_id, seed)
	if not state is Dictionary: return _failed("ledger factory rejected actual materialized content")
	var captured := Codec.capture_checkpoint(state)
	if not captured["ok"]: return _failed("ledger opening checkpoint is invalid")
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	var restored := Codec.decode_checkpoint(payload, prepared["content"])
	if not restored["ok"] or restored["state"] != state:
		return _failed("ledger opening does not round trip against its source")
	return {"ok": true, "state": state, "checkpoint_payload": payload,
		"setup_hash": StateHash.of(request["setup_snapshot"]), "diagnostic": ""}


static func return_context(visit: Dictionary) -> Dictionary:
	return {"screen_id": "escort_ledger", "tile_id": visit["tile_id"],
		"location_id": visit["location_id"], "geometry_id": visit["geometry_id"],
		"geometry_hash": visit["geometry_hash"], "cell": visit["cell"].duplicate(), "height": visit["height"]}


static func _project_source(world: Dictionary) -> Dictionary:
	if not World.is_valid(world) or not World.can_act(world): return _failed("ledger source requires a valid able world player")
	var visit := World.escort_ledger_visit(world)
	if visit.is_empty() or visit["encounter_cleared"] \
			or not String(visit.get("last_encounter_battle_id", "")).is_empty():
		return _failed("ledger source has no unconsumed actual visit")
	if not interaction_diagnostic(world, "saber").is_empty() \
			and not interaction_diagnostic(world, "crossbow").is_empty():
		return _failed("ledger source visit is not adjacent to either actual posted guard")
	if SourceEncounter.resolve_trigger(TRIGGER_ID) != ENCOUNTER_ID:
		return _failed("ledger trigger changed its ordinary encounter identity")
	var template: EncounterSetup = SourceEncounter.load_template(ENCOUNTER_ID)
	if template == null or template.objective != "defeat" or not template.doctrine.is_empty():
		return _failed("ledger actual encounter template is unavailable")
	var build := project_build(world)
	if not build["ok"]: return build
	var loaded := _load_base()
	if not loaded["ok"]: return loaded
	var pins := _check_source_definitions()
	if not pins["ok"]: return pins
	var content: Dictionary = loaded["content"].duplicate()
	var scenario: Dictionary = content["scenarios"][SCENARIO_ID].to_dict()
	var geometry := Geometry.definition()
	for key: String in ["width", "height", "terrain", "tile_metadata", "elevation", "lightness_links"]:
		if scenario[key] != geometry[key]: return _failed("ledger RT source differs from exploration geometry: " + key)
	var deck: RtDeckDef = build["deck"]
	if content["decks"].has(deck.id): return _failed("owned deck collides with an authored template deck")
	var decks := {deck.id: deck}
	var skills: Dictionary = build["skills"].duplicate()
	var enemies: Array = []
	var source_units: Array = template.to_dict()["units"]
	var libs := BattleAssembler.load_libs()
	for index in range(3):
		var unit: Dictionary = scenario["units"][index]
		var id: String = unit["unit_id"]
		if source_units[index]["id"] != id or source_units[index]["side"] != unit["side"]:
			return _failed("ledger source actor ordering or side changed")
		if id == "player":
			unit["cell"] = visit["cell"].duplicate()
			unit["deck_id"] = deck.id
			var actor: Dictionary = build["actor_profile"]
			for key: String in ["stats", "qi_regen_per_legacy_turn", "passive_reactions"]:
				unit[key] = actor[key].duplicate(true) if actor[key] is Dictionary else actor[key]
			for key: String in ["source_status_ids", SourceAttack.PROFILE_KEY]:
				unit.erase(key)
				if actor.has(key) and not actor[key].is_empty(): unit[key] = actor[key].duplicate(true)
			unit["lightness_tags"] = []
			for card: Dictionary in deck.cards:
				if card["skill_id"] == "rt.skill.escort_zhuifeng_v1": unit["lightness_tags"] = ["zhuifeng"]
		else:
			var source: Dictionary = source_units[index]
			if source["character"]["id"] != PARTICIPANT_MAP[id] \
					or unit["cell"] != geometry["actor_anchors"][id]: return _failed("ledger authored enemy identity changed")
			var source_loadout: Variant = libs["loadouts"].get(source["loadout_id"])
			if not source_loadout is LoadoutDef: return _failed("ledger real enemy loadout is unavailable")
			var stats: Dictionary = source["character"]["stats"]
			unit["stats"] = {"hp": int(stats["hp"]), "hp_max": int(stats["hp"]),
				"qi": int(stats["inner"]), "qi_max": int(stats["inner"]), "poise": 35, "poise_max": 35,
				"attack": int(stats["attack"]) / 5, "defense": int(stats["defense"]) / 5,
				"speed": int(stats["speed"]), "evasion": int(stats["evasion"])}
			unit["qi_regen_per_legacy_turn"] = int(source["qi_regen"])
			var enemy_deck: RtDeckDef = content["decks"][unit["deck_id"]]
			decks[enemy_deck.id] = enemy_deck
			for card: Dictionary in enemy_deck.cards:
				skills[card["skill_id"]] = content["skills"][card["skill_id"]]
			enemies.append({"actor_id": id, "character_id": PARTICIPANT_MAP[id],
				"loadout_id": source["loadout_id"], "source_unit": source.duplicate(true),
				"source_loadout": source_loadout.to_dict(), "authored_skill_id": enemy_deck.cards[0]["skill_id"],
				"authored_role_profile": unit["npc_role_profile"].duplicate(true)})
	var parsed: RtScenarioDef = Scenario.from_dict(scenario, content["rulesets"], decks)
	if parsed == null or parsed.to_dict() != scenario: return _failed("ledger materialized scenario failed exact typed round trip")
	var damage_check := SourceAttack.content_damage_diagnostic(parsed, decks, skills)
	if not damage_check.is_empty(): return _failed(damage_check)
	content["skills"] = skills
	content["decks"] = decks
	content["scenarios"] = {SCENARIO_ID: parsed}
	content["content_hash"] = materialized_content_hash(content)
	var setup := {"schema_version": 1, "mapping_version": MAPPING_VERSION,
		"player_loadout_id": world["player"]["loadout_id"], "source_template_hash": StateHash.of(template.to_dict()),
		"source_definitions_hash": pins["source_definitions_hash"], "geometry": geometry,
		"visit_before": visit.duplicate(true), "source_participant_map": PARTICIPANT_MAP.duplicate(),
		"enemy_profiles": enemies, "build_snapshot": {"selection": build["selection"].duplicate(true),
			"inventory_hash": StateHash.of(world[World.INVENTORY_KEY]),
			"martial_hash": StateHash.of(world[World.MARTIAL_BUILD_KEY]), "projection_hash": build["projection_hash"],
			"source_pins": build["source_pins"].duplicate(true)},
		"resolved_skills": _serialize(skills), "player_deck": deck.to_dict(),
		"scenario": scenario, "materialized_content_hash": content["content_hash"]}
	return {"ok": true, "content": content, "setup_snapshot": setup, "diagnostic": ""}


static func materialized_content_hash(content: Dictionary) -> String:
	return StateHash.of({"protocol": MATERIALIZED_HASH_PROTOCOL, "base_content_hash": BASE_CONTENT_HASH,
		"rulesets": _serialize(content["rulesets"]), "skills": _serialize(content["skills"]),
		"decks": _serialize(content["decks"]), "scenarios": _serialize(content["scenarios"])})


static func _load_base() -> Dictionary:
	var loaded: Variant = Loader.load_directory(CONTENT_DIRECTORY)
	if not loaded is Dictionary or loaded.get("content_hash", "") != BASE_CONTENT_HASH:
		return _failed("ledger base bundle changed from its admitted source identity")
	return {"ok": true, "content": loaded, "diagnostic": ""}


static func _check_source_definitions() -> Dictionary:
	for suffix: String in SOURCE_JSON_PINS:
		var raw: Variant = JSON.parse_string(FileAccess.get_file_as_string("res://labs/combat_lab/data/" + suffix))
		if not raw is Dictionary or StateHash.of(raw) != SOURCE_JSON_PINS[suffix]:
			return _failed("ledger source definition changed: " + suffix)
	return {"ok": true, "source_definitions_hash": StateHash.of(SOURCE_JSON_PINS), "diagnostic": ""}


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
	return {"ok": false, "content": {}, "request": {}, "setup_snapshot": {}, "diagnostic": reason}
