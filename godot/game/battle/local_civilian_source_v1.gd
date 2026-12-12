class_name JianghuLocalCivilianSourceV1
extends RefCounted
## Read-only source materialization. The host owns admission, law and recovery.

const OwnershipCatalogs = preload("res://game/build/ownership_catalog_compatibility.gd")
const SOURCE_ADMISSION_ID := "local_civilian_source_v1"
const MAPPING_VERSION := 1
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/local_civilian_v1"
const BASE_CONTENT_HASH := "17bfb00fbcda65dc653f5e140143bf52ef423308df4ab4e974a43887d296077a"
const MATERIALIZED_HASH_PROTOCOL := "local_civilian_materialized_v1"
const RULESET_ID := "rt.ruleset.local_civilian_v1"
const SCENARIO_ID := "rt.scenario.local_civilian_v1"
const NPC_DECK_ID := "rt.deck.local_civilian_self_defense_v1"
const ENCOUNTER_ID := "encounter.qinghe.local_civilian_assault_v1"
const SOURCE_TO_RT := {"skill.fist.hengsao_qianjun": "rt.skill.local_civilian_hengsao_qianjun",
	"skill.palm.hantan_zhang": "rt.skill.local_civilian_hantan_zhang",
	"skill.hidden_weapon.liuye_feidao": "rt.skill.local_civilian_liuye_feidao",
	"skill.blade.pofeng_dao": "rt.skill.local_civilian_pofeng_dao", "skill.support.huqishi": "rt.skill.huqishi"}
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
const Geometry = preload("res://game/battle/local_civilian_scene_region.gd")
const ResidentCatalog = preload("res://game/battle/local_civilian_combat_catalog.gd")
const Encounter = preload("res://labs/skeleton_lab/world_encounter.gd")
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
	return _project_source(origin_world, town_geometry, scene_binding, "")


## New explicit materialization seam. Existing project_source still selects its
## own connected two-body window. This route keeps a real canonical anchor's
## window and includes an actual in-window body even in a separate component.
static func project_source_for_anchor(origin_world: Dictionary, town_geometry: Dictionary,
		scene_binding: Dictionary, anchor_target_id: String) -> Dictionary:
	if anchor_target_id.is_empty(): return _failed("participant materialization needs an explicit actual anchor")
	return _project_source(origin_world, town_geometry, scene_binding, anchor_target_id)


## Read-only materialization for the explicit V5 owner. This is not an old-tuple
## battle admission and does not adopt/change World or initialize live resources.
static func materialize_persistent_participant(world: Dictionary, geometry: Dictionary,
		binding: Dictionary, anchor_target_id: String = "") -> Dictionary:
	if not World.is_valid(world) or world.get("qinghe_town", {}).get("schema_version") != 6 or not world.has("companions"):
		return _failed("persistent participant materialization requires actual Town6")
	return _project_source(world, geometry, binding, anchor_target_id, true)


## Raw authored definitions on an independently valid Town7. This public
## composition input does not admit a baseline battle or replace owned resources.
static func materialize_injury_participant(world: Dictionary, geometry: Dictionary,
		binding: Dictionary, anchor_target_id: String = "") -> Dictionary:
	if not World.is_valid(world) or world.get("qinghe_town", {}).get("schema_version") != 7 \
			or not World.validate_resident_injury_town(world, geometry):
		return _failed("injury participant materialization requires actual Town7 resources")
	return _project_source(world, geometry, binding, anchor_target_id, true)


static func _project_source(origin_world: Dictionary, town_geometry: Dictionary,
		scene_binding: Dictionary, anchor_target_id: String, persistent_materialization: bool = false) -> Dictionary:
	if not World.is_valid(origin_world) or not Inventory.is_valid(origin_world[World.INVENTORY_KEY]) \
			or not origin_world.has(World.MARTIAL_BUILD_KEY) \
			or origin_world["player"]["loadout_id"] != "npc.qinghe.chen_yu":
		return _failed("civilian source requires the actual supported rich player")
	if not _binding_valid(scene_binding) or origin_world["player_tile"] != "tile.qinghe.town":
		return _failed("local civilian source requires an explicit schema2 Town scene binding")
	if origin_world.has("resident_resources") and not persistent_materialization:
		return _failed("owned resident resources require their explicit injury source")
	var life: Variant = origin_world.get(World.QINGHE_TOWN_KEY, {}).get("life")
	if not Life.validate_source(life, town_geometry):
		return _failed("civilian source requires valid canonical life on the complete Town geometry")
	var catalog := ResidentCatalog.load_catalog()
	if not catalog.get("ok", false):
		return _failed(catalog.get("diagnostic", "local resident combat catalog unavailable"))
	var target_id: String = scene_binding["target_id"]
	if target_id == "npc.qinghe.lu_qing" and origin_world.has("companions") and not persistent_materialization:
		return _failed("adopted Lu resources require the explicit persistent source, not an old baseline tuple")
	if life["schema_version"] in [Life.ASSIGNMENT_SCHEMA_VERSION, 5] and not Life.resident_available(life, target_id):
		return _failed("assigned resident is absent or recovering and cannot use a baseline Town combat projection")
	if not catalog["profiles"].has(target_id):
		return _failed("resident has no explicitly authored combat source")
	var profile: Dictionary = catalog["profiles"][target_id]
	var resident: Dictionary = {}
	var pose_authority := "canonical_life_projection_v1"
	for row: Dictionary in Life.projection(life):
		if row["id"] == target_id:
			resident = row
	if resident.is_empty():
		if profile["pose_policy"] != "canonical_or_authored_v1":
			return _failed("canonical resident pose is required and cannot fall back to an authored anchor")
		pose_authority = "authored_named_town_pose_v1"
		resident = profile["authored_pose"].duplicate(true)
		resident["id"] = target_id
	if resident["site_id"] != scene_binding["site_id"] or resident["floor_id"] != scene_binding["floor_id"]:
		return _failed("actual resident is not on the selected source plane")
	var anchor := resident
	if not anchor_target_id.is_empty():
		anchor = {}
		for row: Dictionary in Life.projection(life):
			if row["id"] == anchor_target_id: anchor = row
		if anchor.is_empty() or anchor["site_id"] != scene_binding["site_id"] or anchor["floor_id"] != scene_binding["floor_id"]:
			return _failed("participant materialization anchor is not actual canonical same-plane life")
	var extracted := Geometry.extract(town_geometry, scene_binding["site_id"], scene_binding["floor_id"],
		scene_binding["player_source_cell"], anchor["cell"])
	if not extracted["ok"]:
		return _failed(extracted["diagnostic"])
	var geometry: Dictionary = extracted["geometry"]
	if not anchor_target_id.is_empty():
		var local := [int(resident["cell"][0]) - int(geometry["origin"][0]), int(resident["cell"][1]) - int(geometry["origin"][1])]
		if local[0] < 0 or local[1] < 0 or local[0] >= int(geometry["width"]) or local[1] >= int(geometry["height"]) \
				or String(geometry["terrain"][local[1]]).substr(local[0], 1) == "#" \
				or local == geometry["starts"]["player"]["cell"]:
			return _failed("actual materialized body is not free source ground inside the anchor window")
		geometry["starts"]["resident"] = {"source_cell": resident["cell"].duplicate(), "cell": local}
		geometry["selection_policy"] = "town_actual_anchor_32x24_margin4_v1"
	var exits := _authorized_exits(geometry)
	var pins := _source_pins()
	if pins.is_empty():
		return _failed("civilian source definitions changed or are unavailable")
	pins.merge(catalog["source_json_pins"])
	var loaded: Variant = Loader.load_directory(CONTENT_DIRECTORY)
	if not loaded is Dictionary or loaded["content_hash"] != BASE_CONTENT_HASH:
		return _failed("independent civilian content is unavailable or changed")
	var content: Dictionary = loaded.duplicate()
	var ruleset: RtRulesetDef = content["rulesets"][RULESET_ID]
	var gear := OwnershipCatalogs.load_for_inventory(origin_world[World.INVENTORY_KEY])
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
	if selection["deck_id"] in [NPC_DECK_ID, "rt.deck.local_civilian_template_hero_v1"]:
		return _failed("actual player deck collides with a civilian source deck")
	var player_deck: RtDeckDef = Deck.from_dict({"schema_version": 3, "id": selection["deck_id"],
		"ruleset_id": RULESET_ID, "cards": cards}, content["rulesets"], skills)
	if player_deck == null:
		return _failed("actual player deck failed the public RT parser")
	# The player regeneration source remains the genuine existing player unit;
	# resident stats/loadout instead come from the explicit resident catalog.
	var player_template: EncounterSetup = Encounter.load_template("encounter.qinghe.a_he_teahouse_assault")
	if player_template == null:
		return _failed("genuine player regeneration source is unavailable")
	var npc_source: Dictionary = profile["character"].duplicate(true)
	var player_regen := -1
	var npc_regen: int = profile["qi_regen"]
	for unit: Dictionary in player_template.to_dict()["units"]:
		if unit["id"] == "player" and unit["character"]["id"] == "npc.qinghe.chen_yu":
			player_regen = int(unit["qi_regen"])
	if npc_source.is_empty() or player_regen < 0 or npc_regen < 0:
		return _failed("actual resident or player resource source changed")
	var scenario: Dictionary = content["scenarios"][SCENARIO_ID].to_dict()
	var terrain: Array = geometry["terrain"].duplicate()
	for exit: Dictionary in exits:
		var cell: Array = exit["cell"]
		terrain[int(cell[1])] = String(terrain[int(cell[1])]).substr(0, int(cell[0])) \
			+ "E" + String(terrain[int(cell[1])]).substr(int(cell[0]) + 1)
	scenario["width"] = geometry["width"]
	scenario["height"] = geometry["height"]
	scenario["terrain"] = terrain
	scenario["objective"] = "defeat_or_escape" if not exits.is_empty() else "defeat"
	if not exits.is_empty():
		scenario["escape_actor_id"] = "player"
	else:
		scenario.erase("escape_actor_id")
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
	npc["stats"] = _stats(npc_stats, int(npc_stats["hp"]), int(npc_stats["inner"]), int(profile["poise"]))
	npc["qi_regen_per_legacy_turn"] = npc_regen
	var decks := {player_deck.id: player_deck, NPC_DECK_ID: content["decks"][NPC_DECK_ID]}
	var parsed_scenario: RtScenarioDef = Scenario.from_dict(scenario, content["rulesets"], decks)
	if parsed_scenario == null:
		return _failed("actual source poses or resources failed civilian scenario18 validation")
	content["skills"] = skills
	content["decks"] = decks
	content["scenarios"] = {SCENARIO_ID: parsed_scenario}
	var serialized := {"protocol": MATERIALIZED_HASH_PROTOCOL, "base_content_hash": BASE_CONTENT_HASH,
		"resident_id": target_id, "resident_catalog_hash": catalog["catalog_hash"], "authorized_exits": exits}
	for kind: String in ["rulesets", "skills", "decks", "scenarios"]:
		serialized[kind] = _definitions(content[kind])
	content["content_hash"] = StateHash.of(serialized)
	var snapshot := {"schema_version": 1, "mapping_version": MAPPING_VERSION,
		"source_admission_id": SOURCE_ADMISSION_ID, "scene_binding": scene_binding.duplicate(true),
		"participant_map": {"player": "player", "resident": target_id},
		"resident_pose_authority": pose_authority, "resident_life": resident.duplicate(true),
		"geometry_projection": geometry.duplicate(true), "authorized_exits": exits.duplicate(true),
		"source_json_pins": pins, "resident_catalog_hash": catalog["catalog_hash"],
		"resident_combat_profile": profile.duplicate(true),
		"source_template_hash": profile["legacy_template_hash"],
		"npc_source": npc_source, "npc_loadout": profile["loadout"].duplicate(true), "npc_qi_regen": npc_regen,
		"build_snapshot": {"selection": selection.duplicate(true), "inventory_hash": StateHash.of(inventory),
			"martial_hash": StateHash.of(build), "projection_hash": resolved["projection_hash"],
			"gear_catalog_hash": gear["content_hash"], "martial_catalog_hash": martial["content_hash"]},
		"resolved_skills": _definitions(skills), "player_deck": player_deck.to_dict(),
		"scenario": parsed_scenario.to_dict(), "materialized_content_hash": content["content_hash"]}
	if not anchor_target_id.is_empty():
		snapshot["materialization_anchor"] = {"id": anchor_target_id, "life": anchor.duplicate(true)}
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
		and typeof(binding["schema_version"]) == TYPE_INT and binding["schema_version"] == 2 \
		and typeof(binding["target_id"]) == TYPE_STRING and ResidentCatalog.NPC_IDS.has(binding["target_id"]) \
		and typeof(binding["site_id"]) == TYPE_STRING and not String(binding["site_id"]).is_empty() \
		and typeof(binding["floor_id"]) == TYPE_STRING and not String(binding["floor_id"]).is_empty() \
		and binding["player_source_cell"] is Array and binding["player_source_cell"].size() == 2 \
		and typeof(binding["player_source_cell"][0]) == TYPE_INT and typeof(binding["player_source_cell"][1]) == TYPE_INT


static func _authorized_exits(geometry: Dictionary) -> Array:
	var exits: Array = []
	var origin: Array = geometry["origin"]
	if geometry["site_id"] == "street" and geometry["floor_id"] == "exterior":
		var seen_cells: Dictionary = {}
		# Region metadata is north/east/south/west per row-major boundary cell.
		# This explicit source policy chooses exactly its first legal direction.
		for edge: Dictionary in geometry["boundary_neighbors"]:
			var key := "%d,%d" % [edge["cell"][0], edge["cell"][1]]
			if seen_cells.has(key):
				continue
			seen_cells[key] = true
			exits.append({"id": "local_disengage.%d.%d.%d.%d" % [edge["from"]["cell"][0],
				edge["from"]["cell"][1], edge["direction"][0], edge["direction"][1]],
				"policy": "local_disengage_v1", "cell": edge["cell"].duplicate(),
				"from": edge["from"].duplicate(true), "to": edge["to"].duplicate(true),
				"direction": edge["direction"].duplicate()})
		return exits
	if geometry["selection_kind"] != "whole_plane":
		return exits
	for link: Dictionary in geometry["source_links"]:
		if link["from"]["site_id"] != geometry["site_id"] \
				or link["from"]["floor_id"] != geometry["floor_id"] \
				or link["to"]["site_id"] != "street" or link["to"]["floor_id"] != "exterior":
			continue
		var reciprocal := false
		for other: Dictionary in geometry["source_links"]:
			if other["kind"] == "door" and other["from"] == link["to"] and other["to"] == link["from"]:
				reciprocal = true
		if not reciprocal:
			continue
		var from_cell: Array = link["from"]["cell"]
		var to_cell: Array = link["to"]["cell"]
		exits.append({"id": link["id"], "policy": "reciprocal_door_v1",
			"cell": [int(from_cell[0]) - int(origin[0]), int(from_cell[1]) - int(origin[1])],
			"from": link["from"].duplicate(true), "to": link["to"].duplicate(true),
			"direction": [int(to_cell[0]) - int(from_cell[0]), int(to_cell[1]) - int(from_cell[1])]})
	return exits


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
		result["res://labs/combat_lab/data/" + path] = actual
	for filename: String in ["rulesets.json", "skills.json", "decks.json", "scenarios.json"]:
		var parser := JSON.new()
		var path := CONTENT_DIRECTORY.path_join(filename)
		if parser.parse(FileAccess.get_file_as_string(path)) != OK:
			return {}
		result[path] = StateHash.of(parser.data)
	return result


static func _definitions(definitions: Dictionary) -> Dictionary:
	var result: Dictionary = {}
	for id: String in definitions:
		result[id] = definitions[id].to_dict()
	return result


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "setup_snapshot": {}, "setup_hash": "", "content": {}, "diagnostic": diagnostic}
