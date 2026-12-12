class_name D01WorldEncounterSourceAdmissionV2
extends RefCounted
## Code-owned ordinary source producer. No world writer, seed allocation or UI.
## This new identity keeps the historical v1 producer and bundle resumable.

const MAPPING_VERSION := 2
const SOURCE_ADMISSION_ID := "d01_mass_grave_source_v2"
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/rt_d01_mass_grave_source_v2"
const CONTENT_HASH := "59a929423a0ac92cd7cafa4d2e8980b17710a0824f4c66d9d7964f6fe2a12320"
const RULESET_ID := "rt.ruleset.d01_mass_grave_source_v2"
const BASELINE_SCENARIO_ID := "rt.scenario.d01_mass_grave_source_baseline_v2"
const SWORD_SCENARIO_ID := "rt.scenario.d01_mass_grave_source_sword_v2"
const PLAYER_DECK_ID := "rt.deck.d01_mass_grave_source_hero_v2"
const ROBBER_DECK_ID := "rt.deck.d01_mass_grave_source_robber_v2"
const SOURCE_SKILLS := ["skill.fist.hengsao_qianjun", "skill.palm.hantan_zhang",
	"skill.hidden_weapon.liuye_feidao", "skill.blade.pofeng_dao"]
const RT_SKILLS := ["rt.skill.d01_hengsao_qianjun", "rt.skill.d01_hantan_zhang",
	"rt.skill.d01_liuye_feidao", "rt.skill.d01_pofeng_dao"]
const TARGET_RULES := ["all_adjacent_enemies", "nearest_enemy", "priority_controller", "nearest_enemy"]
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
const WorldState = preload("res://labs/skeleton_lab/game_state.gd")
const SourceEncounter = preload("res://labs/skeleton_lab/world_encounter.gd")
const Readiness = preload("res://game/battle/d01_encounter_readiness.gd")
const Geometry = preload("res://game/battle/d01_mass_grave_large_geometry_projection.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const SourceAttack = preload("res://labs/combat_rt_lab/runtime/rt_source_attack_rules.gd")


static func plan_start(world_state: Dictionary, trigger_id: String = Readiness.TRIGGER_ID) -> Dictionary:
	if not WorldState.is_valid(world_state):
		return _failed("D01 source world is invalid")
	if not (world_state[WorldState.ACTIVE_BATTLE_KEY] as Dictionary).is_empty():
		return _failed("a realtime attempt is already pending")
	if trigger_id != Readiness.TRIGGER_ID:
		return _failed("D01 source trigger differs from the admitted ordinary encounter")
	var projected := _project_source(world_state)
	if not bool(projected.get("ok", false)):
		return projected
	var snapshot: Dictionary = projected["setup_snapshot"]
	var request := {"context_kind": "ordinary_encounter", "trigger_id": Readiness.TRIGGER_ID,
		"source_admission_id": SOURCE_ADMISSION_ID,
		"encounter_id": Readiness.ENCOUNTER_ID, "source_world_hash": StateHash.of(world_state),
		"participant_map": PARTICIPANT_MAP.duplicate(), "player_actor_id": "player",
		"mapping_version": MAPPING_VERSION, "ruleset_id": RULESET_ID, "ruleset_version": 1,
		"content_hash": CONTENT_HASH, "content_directory": CONTENT_DIRECTORY,
		"scenario_id": String(snapshot["scenario"]["id"]), "setup_snapshot": snapshot,
		"return_context": {"screen_id": "world", "tile_id": Readiness.TILE_ID}}
	var result := {"ok": true, "source_mapping_complete": true, "world_entry_allowed": false,
		"request": request, "setup_hash": StateHash.of(snapshot), "diagnostic": ""}
	_freeze_tree(result)
	return result


## Independently reassemble source facts before materializing dynamic content.
## A self-hashed supplied scenario cannot authorize its attack/profile/stats.
## Host checkpoint, replay and pending-session consumers must use this returned
## content to restore, not the static template loaded from the directory alone.
static func content_for_setup(world_state: Dictionary, frozen_setup: Dictionary) -> Dictionary:
	var projected := _project_source(world_state)
	if not bool(projected.get("ok", false)):
		return projected
	if projected["setup_snapshot"] != frozen_setup \
			or StateHash.of(projected["setup_snapshot"]) != StateHash.of(frozen_setup):
		return _failed("D01 frozen setup differs from independently rebuilt source facts")
	var loaded: Variant = Loader.load_directory(CONTENT_DIRECTORY)
	if typeof(loaded) != TYPE_DICTIONARY or String(loaded.get("content_hash", "")) != CONTENT_HASH:
		return _failed("D01 production bundle differs from the admitted content identity")
	var content: Dictionary = loaded.duplicate()
	var scenario := RtScenarioDef.from_dict(frozen_setup["scenario"], content["rulesets"], content["decks"])
	if scenario == null:
		return _failed("D01 independently projected scenario failed RT validation")
	var scenarios: Dictionary = content["scenarios"].duplicate()
	scenarios[scenario.id] = scenario
	content["scenarios"] = scenarios
	return {"ok": true, "content": content, "setup_hash": StateHash.of(frozen_setup),
		"diagnostic": ""}


static func build_opening(world_state: Dictionary, request: Dictionary,
		battle_id: String, seed: int) -> Dictionary:
	if seed < 0 or seed > 2147483647:
		return _failed("D01 opening seed is outside the allocated battle stream range")
	var admitted := plan_start(world_state, String(request.get("trigger_id", "")))
	if not bool(admitted.get("ok", false)) or admitted.get("request", {}) != request:
		return _failed("D01 opening request is stale or differs from the code-owned source producer")
	var prepared := content_for_setup(world_state, request["setup_snapshot"])
	if not bool(prepared.get("ok", false)):
		return prepared
	var state: Variant = Factory.begin(prepared["content"], request["scenario_id"], battle_id, seed)
	if typeof(state) != TYPE_DICTIONARY:
		return _failed("D01 factory rejected the source opening")
	var captured := Codec.capture_checkpoint(state)
	if not bool(captured.get("ok", false)):
		return _failed("D01 source opening checkpoint is invalid")
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	var restored := Codec.decode_checkpoint(payload, prepared["content"])
	if not bool(restored.get("ok", false)) or restored["state"] != state:
		return _failed("D01 source opening cannot be restored against its approved setup")
	return {"ok": true, "state": state, "checkpoint_payload": payload,
		"setup_hash": admitted["setup_hash"], "diagnostic": ""}


## Host supplies the checkpoint from its committed active record. An outcome or
## checkpoint payload cannot substitute for the exact reducer-replayed segment.
static func verify_checkpoint_submission(world_state: Dictionary, frozen_setup: Dictionary,
		saved_checkpoint: String, proposed_checkpoint: String, segment: Variant) -> Dictionary:
	var prepared := content_for_setup(world_state, frozen_setup)
	if not bool(prepared.get("ok", false)):
		return prepared
	var verified := Replay.verify(saved_checkpoint, prepared["content"], segment)
	if not bool(verified.get("ok", false)):
		return _failed("D01 checkpoint segment differs from saved authority: %s" % verified.get("diagnostic", ""))
	var proposed := Codec.decode_checkpoint(proposed_checkpoint, prepared["content"])
	if not bool(proposed.get("ok", false)) or proposed.get("state", {}) != verified["state"]:
		return _failed("D01 proposed checkpoint is not the exact reducer-replayed result")
	return {"ok": true, "state": verified["state"], "state_hash": verified["final_state_hash"],
		"diagnostic": ""}


static func _project_source(world_state: Dictionary) -> Dictionary:
	if not WorldState.is_valid(world_state) or String(world_state.get("player_tile", "")) != Readiness.TILE_ID \
			or not WorldState.can_act(world_state):
		return _failed("D01 requires an able source player at Mass Grave")
	if String(world_state["player"]["loadout_id"]) != "npc.qinghe.chen_yu":
		return _failed("D01 source loadout is outside the supported Chen Yu baseline")
	if SourceEncounter.resolve_trigger(Readiness.TRIGGER_ID) != Readiness.ENCOUNTER_ID:
		return _failed("D01 source trigger no longer resolves to the admitted template")
	for suffix: String in SOURCE_JSON_PINS:
		var path := "res://labs/combat_lab/data/" + suffix
		var raw: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
		if typeof(raw) != TYPE_DICTIONARY or StateHash.of(raw) != SOURCE_JSON_PINS[suffix]:
			return _failed("D01 source definition changed; remap %s" % suffix)
	var item_defs := WorldState.load_item_defs()
	var template := SourceEncounter.load_template(Readiness.ENCOUNTER_ID)
	if template == null or template.objective != "defeat" or not template.doctrine.is_empty():
		return _failed("D01 source template is unavailable")
	var setup := SourceEncounter.assemble(world_state["player"], template,
		world_state[WorldState.INVENTORY_KEY], item_defs)
	if setup == null or setup.objective != "defeat" or not setup.doctrine.is_empty():
		return _failed("D01 source objective differs from the supported defeat encounter")
	var inspection := Readiness.project_source_profiles(setup.to_dict(), BattleAssembler.load_libs())
	if not bool(inspection.get("ok", false)):
		return _failed("D01 real source assembly failed: %s" % inspection.get("diagnostic", ""))
	var profiles: Array = inspection["source_profiles"]
	if profiles.size() != 3:
		return _failed("D01 source roster is not the admitted 1v2")
	var mapped_status := _player_status_profile(profiles[0])
	if not bool(mapped_status.get("ok", false)):
		return mapped_status
	var scenario_id := SWORD_SCENARIO_ID if mapped_status.has("profile") else BASELINE_SCENARIO_ID
	var loaded: Variant = Loader.load_directory(CONTENT_DIRECTORY)
	if typeof(loaded) != TYPE_DICTIONARY or String(loaded.get("content_hash", "")) != CONTENT_HASH:
		return _failed("D01 production content is unavailable or changed")
	var content: Dictionary = loaded
	var scenario: Dictionary = (content["scenarios"][scenario_id] as RtScenarioDef).to_dict()
	var geometry := Geometry.project(setup)
	if not bool(geometry.get("ok", false)):
		return _failed(String(geometry.get("diagnostic", "D01 large geometry is unavailable")))
	var board: Dictionary = geometry["board"]
	for key: String in ["width", "height", "terrain", "tile_metadata", "elevation"]:
		if scenario.get(key) != board[key]:
			return _failed("D01 production board differs from authored large geometry: %s" % key)
	for index in profiles.size():
		var profile: Dictionary = profiles[index]
		var unit: Dictionary = scenario["units"][index]
		var player := index == 0
		if not (profile["roles"] as Array).is_empty():
			return _failed("D01 source roles changed; this source subset has no role-tagged actors")
		if not _source_slots_match(profile, player, content):
			return _failed("D01 source loadout, passive, skill or target selector changed")
		if String(unit["unit_id"]) != String(profile["unit_id"]) \
				or unit["cell"] != board["actor_cells"].get(unit["unit_id"], []) \
				or String(profile["character_id"]) != String(PARTICIPANT_MAP[unit["unit_id"]] \
					if not player else "npc.qinghe.chen_yu"):
			return _failed("D01 source actor identity or opening cell changed")
		if not player and not (profile["statuses"] as Array).is_empty():
			return _failed("D01 enemy has an unsupported source status")
		var stats: Dictionary = profile["stats"]
		var resource := {"hp_max": WorldState.player_hp_max(world_state),
			"qi": int(world_state["player"][WorldState.PLAYER_CURRENT_QI_KEY])}
		unit["stats"] = {"hp": int(stats["hp"]),
			"hp_max": int(resource["hp_max"]) if player else int(stats["hp"]),
			"qi": int(resource["qi"]) if player else int(stats["inner"]),
			"qi_max": int(stats["inner"]), "poise": 40 if player else 25,
			"poise_max": 40 if player else 25, "attack": int(stats["attack"]) / 5,
			"defense": int(stats["defense"]) / 5, "speed": int(stats["speed"]),
			"evasion": int(stats["evasion"])}
		unit["qi_regen_per_legacy_turn"] = int(profile["qi_regen"])
		unit.erase("target_roles")
		if player and mapped_status.has("profile"):
			unit["source_status_ids"] = ["status.beishui"]
			unit[SourceAttack.PROFILE_KEY] = mapped_status["profile"].duplicate(true)
		else:
			unit.erase("source_status_ids")
			unit.erase(SourceAttack.PROFILE_KEY)
	var parsed := RtScenarioDef.from_dict(scenario, content["rulesets"], content["decks"])
	if parsed == null or parsed.to_dict() != scenario:
		return _failed("D01 live source projection is outside the supported RT schema")
	var snapshot := {"schema_version": 1, "mapping_version": MAPPING_VERSION,
		"player_loadout_id": String(world_state["player"]["loadout_id"]),
		"source_template_hash": StateHash.of(template.to_dict()),
		"source_setup_hash": StateHash.of(setup.to_dict()),
		"source_definitions_hash": inspection["source_definitions_hash"],
		"source_profiles_hash": inspection["source_profiles_hash"],
		"geometry_projection": geometry.duplicate(true),
		"source_participant_map": PARTICIPANT_MAP.duplicate(), "scenario": scenario}
	return {"ok": true, "setup_snapshot": snapshot, "diagnostic": ""}


static func _player_status_profile(profile: Dictionary) -> Dictionary:
	var statuses: Array = profile["statuses"]
	if statuses.is_empty():
		return {"ok": true}
	if statuses.size() != 1 or statuses[0] != {"status_id": "status.beishui",
			"stacks": 1, "duration": -1, "source": ""}:
		return _failed("D01 player has an unmapped source status; only permanent single Beishui is supported")
	return {"ok": true, "profile": {"source_status_id": "status.beishui",
		"source_attack": int(profile["stats"]["attack"]), "source_ramp_cap": 60,
		"damage_scale_divisor": 5}}


static func _source_slots_match(profile: Dictionary, player: bool, content: Dictionary) -> bool:
	var expected_loadout := "npc.qinghe.chen_yu" if player else "npc.qinghe.bailian_crossbow"
	var expected_passive := "mindlaw.tiebushan" if player else ""
	var expected_ids: Array = SOURCE_SKILLS if player else [SOURCE_SKILLS[2]]
	var expected_policies: Array = TARGET_RULES if player else ["nearest_enemy"]
	if profile["loadout_id"] != expected_loadout or profile["passive_id"] != expected_passive \
			or profile["slots"].size() != expected_ids.size():
		return false
	var deck: RtDeckDef = content["decks"][PLAYER_DECK_ID if player else ROBBER_DECK_ID]
	if deck.cards.size() != expected_ids.size() * 2:
		return false
	for index in expected_ids.size():
		var slot: Dictionary = profile["slots"][index]
		var source_id: String = expected_ids[index]
		var rt_id: String = RT_SKILLS[SOURCE_SKILLS.find(source_id)]
		if slot["skill_id"] != source_id or slot["target_rule"] != expected_policies[index]:
			return false
		for copy_index in 2:
			var card: Dictionary = deck.cards[index * 2 + copy_index]
			var target_policy: String = "" if expected_policies[index] == "all_adjacent_enemies" else expected_policies[index]
			if card["skill_id"] != rt_id or card.get("target_policy", "") != target_policy:
				return false
	return true


static func _freeze_tree(value: Variant) -> void:
	if typeof(value) == TYPE_DICTIONARY:
		for item: Variant in value.values():
			_freeze_tree(item)
		value.make_read_only()
	elif typeof(value) == TYPE_ARRAY:
		for item: Variant in value:
			_freeze_tree(item)
		value.make_read_only()


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "world_entry_allowed": false, "request": {}, "diagnostic": diagnostic}
