class_name LuQingCompanionSource
extends RefCounted
## Concrete new authored World encounter. Real Lu and owned hero build are
## reconstructed before allocation and on cold restore. No live writer/RNG.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Geometry = preload("res://labs/skeleton_lab/locations/mass_grave_companion_geometry.gd")
const Protocol = preload("res://game/battle/lu_qing_companion_battle_protocol.gd")
const Companion = preload("res://labs/skeleton_lab/companions/lu_qing_companion_state.gd")
const Profiles = preload("res://game/battle/local_civilian_combat_catalog.gd")
const Professions = preload("res://game/battle/local_civilian_profession_catalog.gd")
const RichProjection = preload("res://game/build/rich_martial_source_projection.gd")
const GearCatalog = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const MartialCatalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const OwnedMappings = preload("res://game/battle/escort_ledger_source_admission.gd")
const Encounter = preload("res://labs/skeleton_lab/world_encounter.gd")
const Rewards = preload("res://game/battle/world_encounter_reward_policy.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const SourceAttack = preload("res://labs/combat_rt_lab/runtime/rt_source_attack_rules.gd")
const CONTENT_DIRECTORY := Protocol.CONTENT_DIRECTORY
const SCENARIO_ID := Protocol.SCENARIO_ID
const RULESET_ID := Protocol.RULESET_ID
const TRIGGER_ID := Protocol.TRIGGER_ID
const BASE_CONTENT_HASH := "09681ba0b15c5bfcb8facf745f5784bfb12233c636b16cdd33049ab3b16911eb"
const ENEMY_SOURCE := {"saber": ["encounter.qinghe.bamboo_ambush", "bandit_b"],
	"netter": ["encounter.qinghe.bamboo_ambush", "bandit_a"], "crossbow": ["encounter.qinghe.grave_robbers", "robber_a"]}

static func project_build(world: Dictionary, chosen: Dictionary = {}) -> Dictionary:
	var loaded := _load_base()
	if not loaded["ok"]: return loaded
	var pins := _source_definitions()
	if not pins["ok"]: return pins
	return RichProjection.project(world, chosen, loaded["content"], GearCatalog.load(), MartialCatalog.load_v2(),
		{"source_to_rt": OwnedMappings.SOURCE_TO_RT, "source_order": OwnedMappings.SOURCE_ORDER,
		"ruleset_id": RULESET_ID, "player_qi_regen": 6, "source_pins": {"mapping_version": 1,
		"base_content_hash": BASE_CONTENT_HASH, "source_definitions_hash": pins["hash"]}})

static func interaction_diagnostic(world: Dictionary, actor_id: String) -> String:
	if not World.is_valid(world) or not World.can_act(world): return "同行战需要能够行动的真实玩家"
	var row: Dictionary = world.get("companions", {}).get("lu_qing", {})
	if row.get("phase") != "accompanying" or int(row.get("hp", 0)) < 1: return "陆青本次同行已结束，需返回清河"
	var visit: Dictionary = World.mass_grave_companion_visit(world)
	var d := Protocol.visit_diagnostic(visit, true)
	if not d.is_empty(): return d
	if not Protocol.ENEMY_IDS.has(actor_id): return "没有这名截路者"
	var hero: Array = visit["cell"]
	var target: Array = visit["actors"][actor_id]["cell"]
	if visit["height"] != visit["actors"][actor_id]["height"] \
			or absi(hero[0] - target[0]) + absi(hero[1] - target[1]) != 1: return "需要实际相邻后交锋"
	return ""

static func plan_start(world: Dictionary, requested_actor_id: String) -> Dictionary:
	if not World.is_valid(world) or not world[World.ACTIVE_BATTLE_KEY].is_empty(): return _failed("同行战需要非待续世界")
	var diagnostic := interaction_diagnostic(world, requested_actor_id)
	if not diagnostic.is_empty(): return _failed(diagnostic)
	var projected := _project_source(world)
	if not projected["ok"]: return projected
	var reward := Rewards.describe(TRIGGER_ID)
	if not reward["ok"] or not Protocol.reward_snapshot_valid(reward["reward_snapshot"]): return _failed("同行战奖励来源不可用")
	var setup: Dictionary = projected["setup_snapshot"]
	var request := {"context_kind": Protocol.CONTEXT_KIND, "trigger_id": TRIGGER_ID,
		"source_admission_id": Protocol.SOURCE_ADMISSION_ID, "encounter_id": Protocol.ENCOUNTER_ID,
		"source_world_hash": StateHash.of(world), "participant_map": Protocol.PARTICIPANT_MAP.duplicate(),
		"player_actor_id": "player", "mapping_version": 1, "ruleset_id": RULESET_ID, "ruleset_version": 1,
		"content_hash": projected["content"]["content_hash"], "content_directory": CONTENT_DIRECTORY,
		"scenario_id": SCENARIO_ID, "setup_snapshot": setup, "return_context": return_context(setup["visit_before"]),
		"reward_snapshot": reward["reward_snapshot"], "frozen_cost_policy": Protocol.frozen_cost_policy()}
	_freeze(request)
	return {"ok": true, "request": request, "setup_hash": StateHash.of(setup), "diagnostic": ""}

static func content_for_setup(world: Dictionary, frozen_setup: Dictionary) -> Dictionary:
	var projected := _project_source(world)
	if not projected["ok"]: return projected
	if projected["setup_snapshot"] != frozen_setup: return _failed("同行战保存来源与独立重建结果不符")
	return projected

static func build_opening(world: Dictionary, request: Dictionary, battle_id: String, seed: int) -> Dictionary:
	if not Protocol.battle_id_valid(battle_id) or seed < 0 or seed > 2147483647: return _failed("同行战分配身份不合法")
	var prepared := content_for_setup(world, request.get("setup_snapshot", {}))
	if not prepared["ok"]: return prepared
	var expected: Dictionary = request.duplicate(true)
	expected.erase("source_world_hash")
	var reward := Rewards.describe(TRIGGER_ID)
	if not reward["ok"] or expected.get("reward_snapshot") != reward["reward_snapshot"] \
			or expected.get("participant_map") != Protocol.PARTICIPANT_MAP \
			or expected.get("return_context") != return_context(prepared["setup_snapshot"]["visit_before"]): return _failed("同行战请求来源不符")
	var state: Variant = Factory.begin(prepared["content"], SCENARIO_ID, battle_id, seed)
	if not state is Dictionary: return _failed("同行战工厂拒绝实际来源")
	var captured := Codec.capture_checkpoint(state)
	if not captured.get("ok", false): return _failed("同行战开局快照不可编码")
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	var decoded := Codec.decode_checkpoint(payload, prepared["content"])
	if not decoded.get("ok", false) or decoded["state"] != state: return _failed("同行战开局编码往返不一致")
	return {"ok": true, "state": state, "checkpoint_payload": payload, "diagnostic": ""}

static func return_context(visit: Dictionary) -> Dictionary:
	return {"screen_id": "mass_grave_companion", "tile_id": Geometry.TILE_ID, "location_id": Geometry.LOCATION_ID,
		"geometry_id": Geometry.GEOMETRY_ID, "geometry_hash": Geometry.geometry_hash(), "cell": visit["cell"].duplicate(), "height": visit["height"]}

static func _project_source(world: Dictionary) -> Dictionary:
	if not World.is_valid(world): return _failed("同行战世界不合法")
	var visit := World.mass_grave_companion_visit(world)
	var d := Protocol.visit_diagnostic(visit, true)
	if not d.is_empty(): return _failed(d)
	var catalogs := _source_definitions()
	if not catalogs["ok"]: return catalogs
	var row: Dictionary = world.get("companions", {}).get("lu_qing", {})
	if not Companion.source_matches(world.get("companions", {}), catalogs["lu_profile"], catalogs["lu_profession"]) \
			or row["phase"] != "accompanying" or row["hp"] <= 0: return _failed("真实陆青来源或同行状态不符")
	var build := project_build(world)
	if not build["ok"]: return build
	var loaded := _load_base()
	if not loaded["ok"]: return loaded
	var content: Dictionary = loaded["content"].duplicate()
	var scenario: Dictionary = content["scenarios"][SCENARIO_ID].to_dict()
	var deck: RtDeckDef = build["deck"]
	var decks := {deck.id: deck}
	var skills: Dictionary = build["skills"].duplicate()
	for unit: Dictionary in scenario["units"]:
		var id: String = unit["unit_id"]
		unit["cell"] = visit["actors"][id]["cell"].duplicate()
		if id == "player":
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
			var actual: Dictionary = catalogs["lu_profile"]["character"]["stats"] if id == "lu_qing" else catalogs["enemies"][id]["character"]["stats"]
			var poise: int = 25 if id == "lu_qing" else Protocol.ENEMY_POISE
			unit["stats"] = {"hp": row["hp"] if id == "lu_qing" else actual["hp"], "hp_max": actual["hp"],
				"qi": row["qi"] if id == "lu_qing" else actual["inner"], "qi_max": actual["inner"], "poise": poise,
				"poise_max": poise, "attack": int(actual["attack"]) / 5, "defense": int(actual["defense"]) / 5,
				"speed": actual["speed"], "evasion": actual["evasion"]}
			var npc_deck: RtDeckDef = content["decks"][unit["deck_id"]]
			decks[npc_deck.id] = npc_deck
			for card: Dictionary in npc_deck.cards: skills[card["skill_id"]] = content["skills"][card["skill_id"]]
	var parsed: RtScenarioDef = Scenario.from_dict(scenario, content["rulesets"], decks)
	if parsed == null or parsed.to_dict() != scenario: return _failed("同行战来源未通过精确类型往返")
	var damage_d := SourceAttack.content_damage_diagnostic(parsed, decks, skills)
	if not damage_d.is_empty(): return _failed(damage_d)
	content["skills"] = skills
	content["decks"] = decks
	content["scenarios"] = {SCENARIO_ID: parsed}
	content["content_hash"] = materialized_content_hash(content)
	var setup := {"schema_version": 1, "mapping_version": 1, "player_loadout_id": world["player"]["loadout_id"],
		"source_definitions_hash": catalogs["hash"], "geometry": Geometry.definition(), "visit_before": visit.duplicate(true),
		"source_participant_map": Protocol.PARTICIPANT_MAP.duplicate(), "source_profiles": catalogs["sources"],
		"companion_before": row.duplicate(true), "assignment_hash": Companion.assignment_hash(row),
		"build_snapshot": {"selection": build["selection"].duplicate(true), "inventory_hash": StateHash.of(world[World.INVENTORY_KEY]),
			"martial_hash": StateHash.of(world[World.MARTIAL_BUILD_KEY]), "projection_hash": build["projection_hash"], "source_pins": build["source_pins"].duplicate(true)},
		"resolved_skills": _serialize(skills), "player_deck": deck.to_dict(), "scenario": scenario, "materialized_content_hash": content["content_hash"]}
	return {"ok": true, "content": content, "setup_snapshot": setup, "setup_hash": StateHash.of(setup), "diagnostic": ""}

static func _source_definitions() -> Dictionary:
	var profiles := Profiles.load_catalog()
	var professions := Professions.load_catalog()
	if not profiles["ok"] or not professions["ok"]: return _failed("陆青职业或人物来源不可用")
	var template: EncounterSetup = Encounter.load_template(Protocol.ENCOUNTER_ID)
	if template == null or template.objective != "defeat": return _failed("新的截路者来源不可用")
	var enemies := {}
	var loadouts := {}
	var actual: Array = template.to_dict()["units"]
	var libs := BattleAssembler.load_libs()
	for id: String in Protocol.ENEMY_IDS:
		var origin: EncounterSetup = Encounter.load_template(ENEMY_SOURCE[id][0])
		if origin == null: return _failed("实际敌方来源不可用")
		var source: Dictionary = {}
		for unit: Dictionary in origin.to_dict()["units"]:
			if unit["id"] == ENEMY_SOURCE[id][1]: source = unit
		if source.is_empty() or source["character"]["id"] != Protocol.PARTICIPANT_MAP[id]: return _failed("实际敌人身份变化")
		var found := false
		for unit: Dictionary in actual:
			if unit["id"] == id:
				if unit["character"] != source["character"] or unit["loadout_id"] != source["loadout_id"] or unit["wave"] != 0: return _failed("新遭遇变更了来源人物或首波声明")
				found = true
		if not found: return _failed("新遭遇缺少真实敌方")
		var loadout: LoadoutDef = libs["loadouts"].get(source["loadout_id"])
		if loadout == null: return _failed("真实敌方武学配置缺失")
		enemies[id] = source
		loadouts[id] = loadout.to_dict()
	var lu: Dictionary = profiles["profiles"][Companion.CHARACTER_ID]
	var profession: Dictionary = professions["profiles"][Companion.CHARACTER_ID]
	var sources := {"encounter": template.to_dict(), "enemies": enemies, "loadouts": loadouts,
		"lu_profile": lu, "lu_profession": profession, "legacy_mapping_pins": OwnedMappings.SOURCE_JSON_PINS}
	# The existing shared owned mapping pins remain independently checked here.
	for suffix: String in OwnedMappings.SOURCE_JSON_PINS:
		var raw: Variant = JSON.parse_string(FileAccess.get_file_as_string("res://labs/combat_lab/data/" + suffix))
		if not raw is Dictionary or StateHash.of(raw) != OwnedMappings.SOURCE_JSON_PINS[suffix]: return _failed("已有武学来源变化")
	return {"ok": true, "hash": StateHash.of(sources), "sources": sources, "enemies": enemies,
		"lu_profile": lu, "lu_profession": profession, "diagnostic": ""}

static func materialized_content_hash(content: Dictionary) -> String:
	return StateHash.of({"protocol": "lu_qing_mass_grave_materialized_v1", "base_content_hash": BASE_CONTENT_HASH,
		"rulesets": _serialize(content["rulesets"]), "skills": _serialize(content["skills"]),
		"decks": _serialize(content["decks"]), "scenarios": _serialize(content["scenarios"])})

static func _load_base() -> Dictionary:
	var loaded: Variant = Loader.load_directory(CONTENT_DIRECTORY)
	if not loaded is Dictionary or loaded.get("content_hash") != BASE_CONTENT_HASH: return _failed("同行战版本化内容已变化")
	return {"ok": true, "content": loaded, "diagnostic": ""}

static func _serialize(values: Dictionary) -> Dictionary:
	var result := {}
	for id: String in values: result[id] = values[id].to_dict()
	return result

static func _freeze(value: Variant) -> void:
	if value is Dictionary:
		for item: Variant in value.values(): _freeze(item)
		value.make_read_only()
	elif value is Array:
		for item: Variant in value: _freeze(item)
		value.make_read_only()

static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "content": {}, "request": {}, "setup_snapshot": {}, "diagnostic": reason}
