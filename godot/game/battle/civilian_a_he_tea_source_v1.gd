class_name CivilianAHeTeaSourceV1
extends RefCounted
## Read-only source materialization. The host owns admission, law and recovery.

const SOURCE_ADMISSION_ID := "civilian_a_he_tea_source_v1"
const MAPPING_VERSION := 1
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/civilian_a_he_tea_v1"
const BASE_CONTENT_HASH := "dffc9e1be235ca0ab5197cbc6c839383327966588787ea58fceeb6b7ee9c65a1"
const MATERIALIZED_HASH_PROTOCOL := "civilian_tea_materialized_v1"
const RULESET_ID := "rt.ruleset.civilian_a_he_tea_v1"
const SCENARIO_ID := "rt.scenario.civilian_a_he_tea_v1"
const NPC_DECK_ID := "rt.deck.civilian_a_he_self_defense_v1"
const TARGET_ID := "npc.qinghe.a_he"
const SITE_ID := "qinghe.east_teahouse"
const FLOOR_ID := "floor_1"
const ENCOUNTER_ID := "encounter.qinghe.a_he_teahouse_assault"
const PARTICIPANT_MAP := {"player": "player", "a_he": TARGET_ID}
const SOURCE_TO_RT := {"skill.fist.hengsao_qianjun": "rt.skill.civilian_tea_hengsao_qianjun",
	"skill.palm.hantan_zhang": "rt.skill.civilian_tea_hantan_zhang",
	"skill.hidden_weapon.liuye_feidao": "rt.skill.civilian_tea_liuye_feidao",
	"skill.blade.pofeng_dao": "rt.skill.civilian_tea_pofeng_dao", "skill.support.huqishi": "rt.skill.huqishi"}
const SOURCE_JSON_PINS := {
	"encounters/a_he_teahouse_assault.json": "72d13a8fbb7e2704264fcde200f9e034ebd1ee616e05bfb045d09c6e3d9baccf",
	"loadouts/a_he.json": "785c77c29c9cb4150e33456a9cb45f7830a6e92b1cafe3010bc8280dd57aa281",
	"skills/hengsao_qianjun.json": "002f382bffbdb4b45ef0a2f23af06bf56cbf2470cad44c41e35eddc3af0debf0",
	"skills/hantan_zhang.json": "81048b1a05fb97c5c0e99bdc6ef8c3433721a9381f2164082d76999d85103681",
	"skills/liuye_feidao.json": "b1d498881e7427e641f7b6e7d1b5e7b812f8a21b5c1ed9283492459031a544e4",
	"skills/pofeng_dao.json": "00d4bf69571973b62842a9057d8a751bdc8582849da18b85b34ad05214dd7e55",
	"mindlaws/tiebushan.json": "62db59d6601686158815f12b38ce944dc0598671a8e7c859342e86c980941d94",
	"statuses/chill.json": "fa2ae6fcde3629ea09de9c470d95807e52f0e03e41d85875293649cb4ccae27a",
	"statuses/beishui.json": "c900023fbc987af048948f85ee95ceb8ae103696e66ddf330012ddd64313f05c",
	"loadouts/chen_yu.json": "9c2959df2e69850b8a0822cfd0457bd9038a609d423b5e551d9fda5502639234"}
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Geometry = preload("res://game/battle/civilian_scene_geometry.gd")
const Encounter = preload("res://labs/skeleton_lab/world_encounter.gd")
const Loadout = preload("res://labs/combat_lab/loadout_def.gd")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const GearCatalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const Martial = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const MartialCatalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const Build = preload("res://game/build/build_resolver.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Skill = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Passive = preload("res://labs/combat_rt_lab/runtime/rt_passive_rules.gd")
const SourceAttack = preload("res://labs/combat_rt_lab/runtime/rt_source_attack_rules.gd")


static func project_source(origin_world: Dictionary, town_geometry: Dictionary,
		scene_binding: Dictionary) -> Dictionary:
	if not World.is_valid(origin_world) or not Inventory.is_valid(origin_world[World.INVENTORY_KEY]) \
			or not origin_world.has(World.MARTIAL_BUILD_KEY) \
			or origin_world["player"]["loadout_id"] != "npc.qinghe.chen_yu":
		return _failed("civilian source requires the actual supported rich player")
	if not _binding_valid(scene_binding) or origin_world["player_tile"] != "tile.qinghe.town":
		return _failed("civilian source requires the explicit A-He tea scene binding")
	var life: Variant = origin_world.get(World.QINGHE_TOWN_KEY, {}).get("life")
	if not Life.validate_source(life, town_geometry):
		return _failed("civilian source requires valid canonical life on the complete Town geometry")
	var resident: Dictionary = {}
	for row: Dictionary in Life.projection(life):
		if row["id"] == TARGET_ID:
			resident = row
	if resident.is_empty() or resident["site_id"] != SITE_ID or resident["floor_id"] != FLOOR_ID:
		return _failed("actual A-He is not on the selected tea plane")
	var extracted := Geometry.extract(town_geometry, SITE_ID, FLOOR_ID,
		scene_binding["player_source_cell"], resident["cell"])
	if not extracted["ok"]:
		return _failed(extracted["diagnostic"])
	var geometry: Dictionary = extracted["geometry"]
	if geometry["source_bounds"] != [46, 4, 15, 15]:
		return _failed("civilian source supports only the complete authored tea plane")
	var exit_link := _exit_link(geometry)
	if exit_link.is_empty():
		return _failed("actual reciprocal tea door cannot authorize the single civilian escape cell")
	var pins := _source_pins()
	if pins.is_empty():
		return _failed("civilian source definitions changed or are unavailable")
	var loaded: Variant = Loader.load_directory(CONTENT_DIRECTORY)
	if not loaded is Dictionary or loaded["content_hash"] != BASE_CONTENT_HASH:
		return _failed("independent civilian content is unavailable or changed")
	var content: Dictionary = loaded.duplicate()
	var ruleset: RtRulesetDef = content["rulesets"][RULESET_ID]
	var gear := GearCatalog.load()
	var martial := MartialCatalog.load_catalog()
	if not gear.get("ok", false) or not martial.get("ok", false):
		return _failed("actual rich catalogs are unavailable")
	var inventory: Dictionary = origin_world[World.INVENTORY_KEY]
	var build: Dictionary = origin_world[World.MARTIAL_BUILD_KEY]
	var selection := Martial.selection(build, inventory["equipped"])
	var resolved := Build.resolve(origin_world["player"], inventory, build, selection, gear, martial,
		{"policy": ruleset.action_speed_policy, "reference_speed": ruleset.action_speed_reference})
	if not resolved.get("ok", false):
		return _failed(resolved.get("diagnostic", "actual rich build is unsupported"))
	var projection: Dictionary = resolved["projection"]
	if int(projection["stats"]["inner"]) > ruleset.qi_cap:
		return _failed("actual player Qi cap exceeds the civilian ruleset")
	var grants: Array = projection["grant_status_ids"]
	if not grants.is_empty() and grants != ["status.beishui"]:
		return _failed("rich build grants an unmapped status; no effect can be dropped")
	var skills: Dictionary = {}
	for id: String in content["skills"]:
		var raw: Dictionary = content["skills"][id].to_dict()
		if id == "rt.skill.huqishi":
			var support: Dictionary = projection["support_profiles"]["skill.support.huqishi"]
			if support["rt_skill_id"] != id:
				return _failed("Huqi source identity differs from its public executable profile")
			for key: String in ["qi_cost", "startup_ticks", "active_ticks", "recovery_ticks"]:
				raw[key] = support[key]
			raw["support_profile"] = {"kind": "self_shield", "amount": support["shield_amount"]}
		var parsed: RtSkillDef = Skill.from_dict(raw, ruleset)
		if parsed == null:
			return _failed("actual rich skill cannot execute in the civilian ruleset")
		skills[id] = parsed
	for source_id: String in SOURCE_TO_RT:
		var definition: RtSkillDef = skills[SOURCE_TO_RT[source_id]]
		var authored: Dictionary = martial["techniques"][source_id]
		if authored["action_kind"] != definition.action_kind or authored["rarity"] != definition.rarity \
				or authored["label"] != definition.display_name:
			return _failed("source technique semantics changed")
	var cards: Array = []
	for selected: Dictionary in selection["cards"]:
		if not SOURCE_TO_RT.has(selected["technique_id"]) or not selected["condition_option_ids"].is_empty():
			return _failed("selected card or condition has no explicit civilian mapping")
		var card := {"instance_id": selected["occurrence_id"], "skill_id": SOURCE_TO_RT[selected["technique_id"]]}
		if not String(selected["target_option_id"]).is_empty():
			card["target_policy"] = selected["target_option_id"]
		cards.append(card)
	if selection["deck_id"] in [NPC_DECK_ID, "rt.deck.civilian_tea_template_hero_v1"]:
		return _failed("actual player deck collides with a civilian source deck")
	var player_deck: RtDeckDef = Deck.from_dict({"schema_version": 3, "id": selection["deck_id"],
		"ruleset_id": RULESET_ID, "cards": cards}, content["rulesets"], skills)
	if player_deck == null:
		return _failed("actual player deck failed the public RT parser")
	var template: EncounterSetup = Encounter.load_template(ENCOUNTER_ID)
	var loadout: LoadoutDef = Loadout.from_json_string(FileAccess.get_file_as_string(
		"res://labs/combat_lab/data/loadouts/a_he.json"))
	if template == null or loadout == null:
		return _failed("real A-He source profile is unavailable")
	var npc_source: Dictionary = {}
	var player_regen := -1
	var npc_regen := -1
	for unit: Dictionary in template.to_dict()["units"]:
		if unit["id"] == "player":
			player_regen = int(unit["qi_regen"])
		if unit["id"] == "a_he" and unit["character"]["id"] == TARGET_ID and unit["loadout_id"] == TARGET_ID:
			npc_source = unit["character"].duplicate(true)
			npc_regen = int(unit["qi_regen"])
	if npc_source.is_empty() or player_regen < 0 or npc_regen < 0 or not loadout.to_dict()["slots"].is_empty():
		return _failed("real A-He identity or basic-only source profile changed")
	var scenario: Dictionary = content["scenarios"][SCENARIO_ID].to_dict()
	var terrain: Array = geometry["terrain"].duplicate()
	terrain[14] = String(terrain[14]).substr(0, 7) + "E" + String(terrain[14]).substr(8)
	if terrain != scenario["terrain"]:
		return _failed("actual tea blockers differ from the explicitly authored civilian board")
	var player_stats: Dictionary = projection["stats"]
	var npc_stats: Dictionary = npc_source["stats"]
	var player: Dictionary = scenario["units"][0]
	player["cell"] = geometry["starts"]["player"]["cell"].duplicate()
	player["deck_id"] = player_deck.id
	player["stats"] = _stats(player_stats, World.player_hp_max(origin_world),
		int(origin_world["player"][World.PLAYER_CURRENT_QI_KEY]), 40)
	player["qi_regen_per_legacy_turn"] = player_regen
	var reactions: Variant = Passive.parse_reactions(projection["passive_reactions"], ruleset, "civilian player reactions")
	if reactions == null or reactions != projection["passive_reactions"]:
		return _failed("actual rich reactions cannot execute")
	player["passive_reactions"] = reactions
	if not grants.is_empty():
		player["source_status_ids"] = grants.duplicate()
		player[SourceAttack.PROFILE_KEY] = {"source_status_id": "status.beishui", "source_attack": player_stats["attack"],
			"source_ramp_cap": 60, "damage_scale_divisor": 5}
	var npc: Dictionary = scenario["units"][1]
	npc["cell"] = geometry["starts"]["resident"]["cell"].duplicate()
	npc["stats"] = _stats(npc_stats, int(npc_stats["hp"]), int(npc_stats["inner"]), 25)
	npc["qi_regen_per_legacy_turn"] = npc_regen
	var decks := {player_deck.id: player_deck, NPC_DECK_ID: content["decks"][NPC_DECK_ID]}
	var parsed_scenario: RtScenarioDef = Scenario.from_dict(scenario, content["rulesets"], decks)
	if parsed_scenario == null:
		return _failed("actual source poses or resources failed civilian scenario18 validation")
	content["skills"] = skills
	content["decks"] = decks
	content["scenarios"] = {SCENARIO_ID: parsed_scenario}
	var serialized := {"protocol": MATERIALIZED_HASH_PROTOCOL, "base_content_hash": BASE_CONTENT_HASH}
	for kind: String in ["rulesets", "skills", "decks", "scenarios"]:
		serialized[kind] = _definitions(content[kind])
	content["content_hash"] = StateHash.of(serialized)
	var snapshot := {"schema_version": 1, "mapping_version": MAPPING_VERSION,
		"source_admission_id": SOURCE_ADMISSION_ID, "scene_binding": scene_binding.duplicate(true),
		"participant_map": PARTICIPANT_MAP.duplicate(), "resident_life": resident.duplicate(true),
		"geometry_projection": geometry.duplicate(true), "authorized_exit_link": exit_link,
		"source_json_pins": pins, "source_template_hash": StateHash.of(template.to_dict()),
		"npc_source": npc_source, "npc_loadout": loadout.to_dict(), "npc_qi_regen": npc_regen,
		"build_snapshot": {"selection": selection.duplicate(true), "inventory_hash": StateHash.of(inventory),
			"martial_hash": StateHash.of(build), "projection_hash": resolved["projection_hash"],
			"gear_catalog_hash": gear["content_hash"], "martial_catalog_hash": martial["content_hash"]},
		"resolved_skills": _definitions(skills), "player_deck": player_deck.to_dict(),
		"scenario": parsed_scenario.to_dict(), "materialized_content_hash": content["content_hash"]}
	return {"ok": true, "setup_snapshot": snapshot, "setup_hash": StateHash.of(snapshot), "content": content, "diagnostic": ""}


static func content_for_setup(origin_world: Dictionary, town_geometry: Dictionary,
		scene_binding: Dictionary, frozen_setup: Dictionary) -> Dictionary:
	var projected := project_source(origin_world, town_geometry, scene_binding)
	if not projected["ok"]:
		return projected
	if projected["setup_snapshot"] != frozen_setup:
		return _failed("civilian frozen setup differs from independently rebuilt source facts")
	return projected


static func build_opening(origin_world: Dictionary, town_geometry: Dictionary,
		scene_binding: Dictionary, frozen_setup: Dictionary, battle_id: String, seed: int) -> Dictionary:
	if seed < 0 or seed > 2147483647:
		return _failed("civilian opening requires the host-allocated bounded battle seed")
	var prepared := content_for_setup(origin_world, town_geometry, scene_binding, frozen_setup)
	if not prepared["ok"]:
		return prepared
	var state: Variant = Factory.begin(prepared["content"], SCENARIO_ID, battle_id, seed)
	if not state is Dictionary:
		return _failed("civilian opening factory refused actual materialized content")
	var captured := Codec.capture_checkpoint(state)
	if not captured.get("ok", false):
		return _failed("civilian opening checkpoint is invalid")
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	var restored := Codec.decode_checkpoint(payload, prepared["content"])
	if not restored.get("ok", false) or restored["state"] != state:
		return _failed("civilian opening cannot restore against its actual content")
	return {"ok": true, "state": state, "checkpoint_payload": payload, "setup_hash": prepared["setup_hash"], "diagnostic": ""}


static func _binding_valid(binding: Dictionary) -> bool:
	var keys: Array = binding.keys()
	for key: Variant in keys:
		if typeof(key) != TYPE_STRING:
			return false
	keys.sort()
	return keys == ["floor_id", "player_source_cell", "schema_version", "site_id", "target_id"] \
		and typeof(binding["schema_version"]) == TYPE_INT and binding["schema_version"] == 1 \
		and typeof(binding["target_id"]) == TYPE_STRING and binding["target_id"] == TARGET_ID \
		and typeof(binding["site_id"]) == TYPE_STRING and binding["site_id"] == SITE_ID \
		and typeof(binding["floor_id"]) == TYPE_STRING and binding["floor_id"] == FLOOR_ID \
		and binding["player_source_cell"] is Array and binding["player_source_cell"].size() == 2 \
		and typeof(binding["player_source_cell"][0]) == TYPE_INT and typeof(binding["player_source_cell"][1]) == TYPE_INT


static func _exit_link(geometry: Dictionary) -> Dictionary:
	var inside := {"site_id": SITE_ID, "floor_id": FLOOR_ID, "cell": [53, 18]}
	var outside := {"site_id": "street", "floor_id": "exterior", "cell": [53, 19]}
	var forward := {"id": SITE_ID + ".door_out", "kind": "door", "from": inside, "to": outside}
	var reverse := {"id": SITE_ID + ".door_in", "kind": "door", "from": outside, "to": inside}
	return forward.duplicate(true) if geometry["source_links"].has(forward) \
		and geometry["source_links"].has(reverse) and geometry["terrain"][14][7] == "." else {}


static func _stats(source: Dictionary, hp_max: int, qi: int, poise: int) -> Dictionary:
	@warning_ignore("integer_division")
	var attack: int = int(source["attack"]) / 5
	@warning_ignore("integer_division")
	var defense: int = int(source["defense"]) / 5
	return {"hp": source["hp"], "hp_max": hp_max, "qi": qi, "qi_max": source["inner"],
		"poise": poise, "poise_max": poise, "attack": attack, "defense": defense,
		"speed": source["speed"], "evasion": source["evasion"]}


static func _source_pins() -> Dictionary:
	var result: Dictionary = {}
	for path: String in SOURCE_JSON_PINS:
		var parser := JSON.new()
		if parser.parse(FileAccess.get_file_as_string("res://labs/combat_lab/data/" + path)) != OK:
			return {}
		var actual := StateHash.of(parser.data)
		if actual != SOURCE_JSON_PINS[path]:
			return {}
		result[path] = actual
	return result


static func _definitions(definitions: Dictionary) -> Dictionary:
	var result: Dictionary = {}
	for id: String in definitions:
		result[id] = definitions[id].to_dict()
	return result


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "setup_snapshot": {}, "content": {}, "diagnostic": diagnostic}
