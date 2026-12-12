class_name EscortLedgerBattleProtocol
extends RefCounted
## Closed persisted shape only. Source/Tx independently rebuild and replay;
## Main owns disk CAS. No World/Source import and no RNG or file authority.

const Geometry = preload("res://labs/skeleton_lab/locations/escort_ledger_geometry.gd")
const ACTIVE_SCHEMA_VERSION := 10
const RECEIPT_SCHEMA_VERSION := 9
const CONTEXT_KIND := "ordinary_scene_encounter"
const SOURCE_ADMISSION_ID := "escort_ledger_source_v1"
const TRIGGER_ID := "enc.qinghe.escort_ledger"
const ENCOUNTER_ID := "encounter.qinghe.escort_ledger"
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/rt_escort_ledger_source_v1"
const RULESET_ID := "rt.ruleset.escort_ledger_source_v1"
const SCENARIO_ID := "rt.scenario.escort_ledger_source_v1"
const POLICY_ID := "qinghe_escort_ledger_ordinary_rich_v1"
const MAPPING_VERSION := 1
const BATTLE_PREFIX := "rt.battle.escort_ledger_"
const MAX_CHECKPOINT_ENCODED_CHARS := 1398110
const INT64_MAX := 9223372036854775807
const PARTICIPANT_MAP := {"player": "player", "saber": "npc.qinghe.escort_ledger_saber",
	"crossbow": "npc.qinghe.escort_ledger_crossbow"}
const ACTOR_IDS := ["crossbow", "player", "saber"]
const ENEMY_IDS := ["crossbow", "saber"]
const RESULT_MAP := {"player_win": "win", "defeat": "lose", "draw": "draw", "timeout": "timeout"}
const VISIT_KEYS := ["schema_version", "tile_id", "location_id", "geometry_id", "geometry_hash",
	"cell", "height", "step_ticks", "encounter_cleared", "last_encounter_battle_id"]
const RETURN_KEYS := ["screen_id", "tile_id", "location_id", "geometry_id", "geometry_hash", "cell", "height"]
const ACTIVE_KEYS := ["schema_version", "battle_id", "attempt_seq", "seed", "context_kind", "encounter_id",
	"participant_map", "player_actor_id", "world_revision_hash", "mapping_version", "setup_hash", "ruleset_id",
	"ruleset_version", "content_hash", "content_directory", "scenario_id", "setup_snapshot", "checkpoint_payload",
	"checkpoint_seq", "return_context", "frozen_cost_policy", "trigger_id", "source_admission_id", "reward_snapshot",
	"last_checkpoint_commit"]
const SETUP_KEYS := ["schema_version", "mapping_version", "player_loadout_id", "source_template_hash",
	"source_definitions_hash", "geometry", "visit_before", "source_participant_map", "enemy_profiles",
	"build_snapshot", "resolved_skills", "player_deck", "scenario", "materialized_content_hash"]
const ENEMY_PROFILE_KEYS := ["actor_id", "character_id", "loadout_id", "source_unit", "source_loadout", "authored_skill_id", "authored_role_profile"]
const ENEMY_LOADOUTS := {"saber": "npc.qinghe.bailian_thug", "crossbow": "npc.qinghe.bailian_crossbow"}
const ENEMY_HP := {"saber": 65, "crossbow": 55}
const ENEMY_SKILLS := {"saber": "rt.skill.escort_ledger_saber_v1", "crossbow": "rt.skill.escort_ledger_bolt_v1"}
const BUILD_KEYS := ["selection", "inventory_hash", "martial_hash", "projection_hash", "source_pins"]
const BUILD_PIN_KEYS := ["mapping_version", "base_content_hash", "source_definitions_hash", "gear_catalog_hash", "martial_catalog_hash"]
const SOURCE_PIN_KEYS := ["world_revision_hash", "setup_hash", "content_hash", "mapping_version", "ruleset_id",
	"ruleset_version", "scenario_id", "seed", "reward_snapshot", "geometry_hash", "visit_hash"]
const RECEIPT_KEYS := ["schema_version", "battle_id", "attempt_seq", "outcome_hash", "settlement_policy_version", "receipt_payload"]
const RECEIPT_PAYLOAD_KEYS := ["schema_version", "outcome", "source_pins", "player", "record_before", "record_after",
	"battles_fought_before", "battles_fought_after", "loot_report", "loot_cursor_before", "loot_cursor_after",
	"inventory_grant", "return_context", "visit_before", "visit_after", "return_evidence"]
const PLAYER_KEYS := ["hp_before", "hp_after", "hp_max_before", "hp_max_after", "qi_before", "qi_after", "qi_max", "downed_tick"]
const ENDPOINT_KEYS := ["actor_id", "character_id", "side", "cell", "height", "hp", "hp_max", "qi", "qi_max", "poise", "poise_max", "downed_tick"]
const OUTCOME_KEYS := ["schema_version", "battle_id", "attempt_seq", "seed", "context_kind", "trigger_id", "encounter_id",
	"source_admission_id", "world_revision_hash", "setup_hash", "content_hash", "mapping_version", "ruleset_id",
	"ruleset_version", "scenario_id", "reward_snapshot", "checkpoint_state_hash", "combat_tick", "combat_tick_limit",
	"result", "world_result", "player_actor_id", "player_hp", "player_hp_max", "player_qi", "player_qi_max",
	"player_downed_tick", "enemy_resources", "downed_enemy_ids", "consequence", "actor_endpoints", "visit_before",
	"visit_after", "return_evidence"]
const RETURN_EVIDENCE_KEYS := ["schema_version", "checkpoint_state_hash", "geometry_id", "geometry_hash",
	"player_actor_id", "cell", "height", "terminal_result", "projectiles_drained", "airborne_drained", "walks_settled"]


static func frozen_cost_policy() -> Dictionary:
	return {"policy_id": POLICY_ID, "policy_version": 1, "terminal_hp": "exact_no_hp_heal_v1",
		"terminal_qi": "exact_within_cap", "record": "ordinary_v1", "existing_injury_policy": "collapse_bruise_v1",
		"new_loot": "mapped_win_only", "advance_world_day": false, "assault": false,
		"world_death": false, "surrender_ends_attempt": false}


static func battle_id_valid(value: Variant, sequence: int = -1) -> bool:
	if not value is String or not value.begins_with(BATTLE_PREFIX): return false
	var suffix: String = value.trim_prefix(BATTLE_PREFIX)
	if not suffix.is_valid_int(): return false
	var seq: int = suffix.to_int()
	return seq >= 1 and seq < INT64_MAX and value == BATTLE_PREFIX + "%06d" % seq and (sequence == -1 or sequence == seq)


static func visit_diagnostic(value: Variant, require_initial := false) -> String:
	if not _plain(value) or not _exact(value, VISIT_KEYS): return "ledger visit keys/data differ"
	if not _ints(value, ["schema_version", "height", "step_ticks"]) or value["schema_version"] != 1 \
			or value["step_ticks"] < 0 or typeof(value["encounter_cleared"]) != TYPE_BOOL \
			or not value["last_encounter_battle_id"] is String:
		return "ledger visit version/time/flags differ"
	if value["tile_id"] != Geometry.TILE_ID or value["location_id"] != Geometry.LOCATION_ID \
			or value["geometry_id"] != Geometry.GEOMETRY_ID or value["geometry_hash"] != Geometry.geometry_hash() \
			or not Geometry.is_passable(value["cell"]) or value["height"] != Geometry.standing_height(value["cell"]):
		return "ledger visit geometry/anchor differs"
	var last: String = value["last_encounter_battle_id"]
	if (last.is_empty() and value["encounter_cleared"]) or (not last.is_empty() and not battle_id_valid(last)):
		return "ledger visit receipt pointer/clear differs"
	if require_initial and (not last.is_empty() or value["encounter_cleared"]): return "ledger source requires its first encounter in this visit"
	return ""


static func return_context_diagnostic(value: Variant) -> String:
	if not _plain(value) or not _exact(value, RETURN_KEYS) or value["screen_id"] != "escort_ledger" \
			or value["tile_id"] != Geometry.TILE_ID or value["location_id"] != Geometry.LOCATION_ID \
			or value["geometry_id"] != Geometry.GEOMETRY_ID or value["geometry_hash"] != Geometry.geometry_hash() \
			or typeof(value["height"]) != TYPE_INT or not Geometry.is_passable(value["cell"]) \
			or value["height"] != Geometry.standing_height(value["cell"]): return "ledger return context differs"
	return ""


static func active_diagnostic(value: Variant, next_attempt_seq: int, owned_revision: String) -> String:
	if not _plain(value) or not _exact(value, ACTIVE_KEYS): return "ledger active keys/data differ"
	var a: Dictionary = value
	if not _ints(a, ["schema_version", "attempt_seq", "seed", "mapping_version", "ruleset_version", "checkpoint_seq"]) \
			or a["schema_version"] != 10 or a["attempt_seq"] < 1 or a["attempt_seq"] >= INT64_MAX \
			or a["attempt_seq"] + 1 != next_attempt_seq or a["seed"] < 0 or a["seed"] > 2147483647 \
			or a["checkpoint_seq"] < 0 or not battle_id_valid(a["battle_id"], a["attempt_seq"]): return "ledger active sequence differs"
	var identities := {"context_kind": CONTEXT_KIND, "source_admission_id": SOURCE_ADMISSION_ID,
		"trigger_id": TRIGGER_ID, "encounter_id": ENCOUNTER_ID, "player_actor_id": "player",
		"ruleset_id": RULESET_ID, "ruleset_version": 1, "scenario_id": SCENARIO_ID,
		"content_directory": CONTENT_DIRECTORY, "mapping_version": 1}
	for key: String in identities:
		if typeof(a[key]) != typeof(identities[key]) or a[key] != identities[key]: return "ledger active identity differs: " + key
	if a["participant_map"] != PARTICIPANT_MAP or a["frozen_cost_policy"] != frozen_cost_policy(): return "ledger participants/cost policy differ"
	for key: String in ["world_revision_hash", "setup_hash", "content_hash"]:
		if not _sha(a[key]): return "ledger active hash differs"
	if a["world_revision_hash"] != owned_revision or not _payload(a["checkpoint_payload"]) \
			or not a["setup_snapshot"] is Dictionary or StateHash.of(a["setup_snapshot"]) != a["setup_hash"]:
		return "ledger owned revision/setup/checkpoint differs"
	var d := setup_diagnostic(a["setup_snapshot"], a["content_hash"])
	if not d.is_empty(): return d
	d = return_context_diagnostic(a["return_context"])
	if not d.is_empty(): return d
	var visit: Dictionary = a["setup_snapshot"]["visit_before"]
	for key: String in ["tile_id", "location_id", "geometry_id", "geometry_hash", "cell", "height"]:
		if a["return_context"][key] != visit[key]: return "ledger opening return differs from visit"
	if not reward_snapshot_valid(a["reward_snapshot"]): return "ledger reward source differs"
	return checkpoint_commit_diagnostic(a["last_checkpoint_commit"], a["checkpoint_payload"], a["checkpoint_seq"])


static func setup_diagnostic(value: Variant, content_hash: String) -> String:
	if not _exact(value, SETUP_KEYS) or not _plain(value) or not _ints(value, ["schema_version", "mapping_version"]) \
			or value["schema_version"] != 1 or value["mapping_version"] != 1 \
			or value["player_loadout_id"] != "npc.qinghe.chen_yu" or value["source_participant_map"] != PARTICIPANT_MAP:
		return "ledger setup shape/identity differs"
	for key: String in ["source_template_hash", "source_definitions_hash", "materialized_content_hash"]:
		if not _sha(value[key]): return "ledger setup source hash differs"
	if value["materialized_content_hash"] != content_hash or not Geometry.validate_geometry(value["geometry"]):
		return "ledger setup content/geometry differs"
	var d := visit_diagnostic(value["visit_before"], true)
	if not d.is_empty(): return d
	var build: Variant = value["build_snapshot"]
	if not _exact(build, BUILD_KEYS) or not build["selection"] is Dictionary: return "ledger build snapshot differs"
	for key: String in ["inventory_hash", "martial_hash", "projection_hash"]:
		if not _sha(build[key]): return "ledger build hash differs"
	var pins: Variant = build["source_pins"]
	if not _exact(pins, BUILD_PIN_KEYS) or typeof(pins["mapping_version"]) != TYPE_INT or pins["mapping_version"] != 1:
		return "ledger build source pin keys differ"
	for key: String in ["base_content_hash", "source_definitions_hash", "gear_catalog_hash", "martial_catalog_hash"]:
		if not _sha(pins[key]): return "ledger build source hash differs"
	if pins["source_definitions_hash"] != value["source_definitions_hash"]: return "ledger build/source definition pin differs"
	if not value["enemy_profiles"] is Array or value["enemy_profiles"].size() != 2: return "ledger enemy source roster differs"
	for index in 2:
		var id: String = ["saber", "crossbow"][index]
		var profile: Variant = value["enemy_profiles"][index]
		if not _exact(profile, ENEMY_PROFILE_KEYS) or profile["actor_id"] != id \
				or profile["character_id"] != PARTICIPANT_MAP[id] or profile["loadout_id"] != ENEMY_LOADOUTS[id] \
				or profile["authored_skill_id"] != ENEMY_SKILLS[id] or not profile["authored_role_profile"] is Dictionary:
			return "ledger enemy profile identity differs"
		var source: Variant = profile["source_unit"]
		if not _exact(source, ["id", "side", "zone", "cell", "character", "loadout_id", "roles", "qi_regen", "escape_threshold", "wave"]) \
				or source["id"] != id or source["side"] != "enemy" or source["loadout_id"] != ENEMY_LOADOUTS[id] \
				or not source["character"] is Dictionary or source["character"].get("id") != PARTICIPANT_MAP[id] \
				or not _ints(source, ["qi_regen", "escape_threshold", "wave"]) or source["qi_regen"] < 0:
			return "ledger enemy legacy source differs"
		var loadout: Variant = profile["source_loadout"]
		if not _exact(loadout, ["schema_version", "character_id", "grade", "stance", "passive_id", "lightness_id", "slots"]) \
				or not _ints(loadout, ["schema_version"]) or loadout["character_id"] != ENEMY_LOADOUTS[id] \
				or not loadout["slots"] is Array or loadout["slots"].is_empty(): return "ledger enemy legacy loadout differs"
	for key: String in ["resolved_skills", "player_deck", "scenario"]:
		if not value[key] is Dictionary or value[key].is_empty(): return "ledger serialized content is missing"
	var scenario: Dictionary = value["scenario"]
	if scenario.get("id") != SCENARIO_ID or scenario.get("ruleset_id") != RULESET_ID \
			or scenario.get("objective") != "defeat" or not scenario.get("units") is Array \
			or scenario["units"].size() != 3 or scenario.get("reinforcements", []) != []: return "ledger scenario identity/roster differs"
	for key: String in ["width", "height", "terrain", "tile_metadata", "lightness_links"]:
		if scenario.get(key) != value["geometry"][key]: return "ledger scenario geometry differs: " + key
	var elevation: Variant = scenario.get("elevation")
	if not elevation is Dictionary: return "ledger scenario elevation missing"
	var expected: Dictionary = value["geometry"]["elevation"].duplicate(true)
	# Source scenario retains its parser-owned policy spelling if present.
	var comparable: Dictionary = elevation.duplicate(true)
	comparable.erase("policy")
	expected.erase("policy")
	if comparable != expected: return "ledger scenario elevation differs"
	var seen := {}
	for unit: Variant in scenario["units"]:
		if not unit is Dictionary or not unit.get("unit_id") is String or not PARTICIPANT_MAP.has(unit["unit_id"]) \
				or seen.has(unit["unit_id"]) or not unit.get("stats") is Dictionary: return "ledger initial unit differs"
		var id: String = unit["unit_id"]
		if unit.get("side") != ("player" if id == "player" else "enemy"): return "ledger initial side differs"
		var cell: Array = value["visit_before"]["cell"] if id == "player" else value["geometry"]["actor_anchors"][id]
		if unit.get("cell") != cell or not Geometry.is_passable(cell): return "ledger initial anchor differs"
		if id != "player":
			var profile: Dictionary = value["enemy_profiles"][0 if id == "saber" else 1]
			if unit.get("npc_role_profile") != profile["authored_role_profile"]: return "ledger authored role/source profile differs"
		seen[id] = true
	return ""


static func checkpoint_commit_diagnostic(value: Variant, payload: String, sequence: int) -> String:
	if not value is Dictionary: return "ledger checkpoint commit is not a dictionary"
	if sequence == 0: return "" if value.is_empty() else "ledger opening has a checkpoint commit"
	if not _exact(value, ["schema_version", "base_checkpoint_hash", "proposed_checkpoint_hash", "segment_hash", "verified_state_hash"]) \
			or typeof(value["schema_version"]) != TYPE_INT or value["schema_version"] != 1: return "ledger checkpoint commit shape differs"
	for key: String in ["base_checkpoint_hash", "proposed_checkpoint_hash", "segment_hash", "verified_state_hash"]:
		if not _sha(value[key]): return "ledger checkpoint commit pin differs"
	return "" if value["proposed_checkpoint_hash"] == payload.sha256_text() else "ledger checkpoint payload/commit differs"


static func endpoint_diagnostic(value: Variant, actor_id: String, combat_tick: int) -> String:
	if not _exact(value, ENDPOINT_KEYS) or value["actor_id"] != actor_id \
			or value["character_id"] != PARTICIPANT_MAP.get(actor_id) \
			or value["side"] != ("player" if actor_id == "player" else "enemy") \
			or not _ints(value, ["height", "hp", "hp_max", "qi", "qi_max", "poise", "poise_max", "downed_tick"]):
		return "ledger endpoint identity/resource shape differs"
	if not Geometry.is_passable(value["cell"]) or value["height"] != Geometry.standing_height(value["cell"]) \
			or value["hp_max"] < 1 or value["hp"] < 0 or value["hp"] > value["hp_max"] \
			or value["qi_max"] < 0 or value["qi"] < 0 or value["qi"] > value["qi_max"] \
			or value["poise_max"] < 1 or value["poise"] < 0 or value["poise"] > value["poise_max"]:
		return "ledger endpoint geometry/resource bounds differ"
	if actor_id != "player" and (value["hp_max"] != ENEMY_HP[actor_id] or value["qi_max"] != 25 or value["poise_max"] != 35):
		return "ledger endpoint authored resource caps differ"
	if (value["hp"] == 0 and (value["downed_tick"] < 0 or value["downed_tick"] >= combat_tick)) \
			or (value["hp"] > 0 and value["downed_tick"] != -1): return "ledger endpoint downing differs"
	return ""


static func outcome_diagnostic(value: Variant) -> String:
	if not _plain(value) or not _exact(value, OUTCOME_KEYS): return "ledger outcome keys/data differ"
	var o: Dictionary = value
	if not _ints(o, ["schema_version", "attempt_seq", "seed", "mapping_version", "ruleset_version", "combat_tick", "combat_tick_limit",
			"player_hp", "player_hp_max", "player_qi", "player_qi_max", "player_downed_tick"]) \
			or o["schema_version"] != 1 or o["mapping_version"] != 1 or o["ruleset_version"] != 1 \
			or o["seed"] < 0 or o["seed"] > 2147483647 or o["combat_tick"] < 1 or o["combat_tick_limit"] < 1 \
			or not battle_id_valid(o["battle_id"], o["attempt_seq"]): return "ledger outcome integer/battle identity differs"
	var ids := {"context_kind": CONTEXT_KIND, "trigger_id": TRIGGER_ID, "encounter_id": ENCOUNTER_ID,
		"source_admission_id": SOURCE_ADMISSION_ID, "ruleset_id": RULESET_ID, "scenario_id": SCENARIO_ID, "player_actor_id": "player"}
	for key: String in ids:
		if o[key] != ids[key]: return "ledger outcome identity differs: " + key
	for key: String in ["world_revision_hash", "setup_hash", "content_hash", "checkpoint_state_hash"]:
		if not _sha(o[key]): return "ledger outcome hash differs"
	if not o["result"] is String or not RESULT_MAP.has(o["result"]) or o["world_result"] != RESULT_MAP[o["result"]] \
			or not reward_snapshot_valid(o["reward_snapshot"]) or not _exact(o["actor_endpoints"], ACTOR_IDS): return "ledger outcome result/roster differs"
	var endpoints: Dictionary = o["actor_endpoints"]
	var occupied := {}
	for id: String in ACTOR_IDS:
		var d := endpoint_diagnostic(endpoints[id], id, o["combat_tick"])
		if not d.is_empty(): return d
		var person: Dictionary = endpoints[id]
		if person["hp"] > 0:
			var key: String = str(person["cell"])
			if occupied.has(key): return "ledger living endpoints overlap"
			occupied[key] = true
	var hero: Dictionary = endpoints["player"]
	for pair: Array in [["player_hp", "hp"], ["player_hp_max", "hp_max"], ["player_qi", "qi"], ["player_qi_max", "qi_max"], ["player_downed_tick", "downed_tick"]]:
		if o[pair[0]] != hero[pair[1]]: return "ledger player outcome/endpoint differs"
	var dead: Array = []
	var enemies: Array = []
	for id: String in ENEMY_IDS:
		var enemy: Dictionary = endpoints[id]
		var row := {"id": id, "character_id": PARTICIPANT_MAP[id], "hp": enemy["hp"], "hp_max": enemy["hp_max"],
			"qi": enemy["qi"], "qi_max": enemy["qi_max"], "downed_tick": enemy["downed_tick"]}
		enemies.append(row)
		if enemy["hp"] == 0: dead.append(id)
	if o["enemy_resources"] != enemies or o["downed_enemy_ids"] != dead: return "ledger enemy resource/casualty rows differ"
	var last: int = maxi(endpoints["saber"]["downed_tick"], endpoints["crossbow"]["downed_tick"])
	var pt: int = hero["downed_tick"]
	match o["result"]:
		"player_win":
			if dead.size() != 2 or (pt >= 0 and pt <= last): return "ledger win first-terminal order differs"
		"defeat":
			if pt < 0 or (dead.size() == 2 and last <= pt): return "ledger defeat first-terminal order differs"
		"draw":
			if dead.size() != 2 or pt < 0 or pt != last: return "ledger draw order differs"
		"timeout":
			if o["combat_tick"] < o["combat_tick_limit"] or (pt >= 0 and pt < o["combat_tick_limit"]) \
					or (dead.size() == 2 and last < o["combat_tick_limit"]): return "ledger timeout order differs"
	var d := visit_diagnostic(o["visit_before"], true)
	if not d.is_empty(): return d
	d = visit_diagnostic(o["visit_after"])
	if not d.is_empty(): return d
	var before: Dictionary = o["visit_before"]
	var after: Dictionary = o["visit_after"]
	for key: String in ["tile_id", "location_id", "geometry_id", "geometry_hash", "step_ticks"]:
		if after[key] != before[key]: return "ledger terminal visit source/time differs"
	if after["last_encounter_battle_id"] != o["battle_id"] or after["cell"] != hero["cell"] \
			or after["height"] != hero["height"] or after["encounter_cleared"] != (dead.size() == 2): return "ledger terminal visit endpoint/clear/pointer differs"
	d = return_evidence_diagnostic(o["return_evidence"], o)
	if not d.is_empty(): return d
	var c: Variant = o["consequence"]
	if not _exact(c, ["schema_version", "result", "units", "casualties"]) or c["schema_version"] != 1 \
			or c["result"] != o["world_result"] or not c["units"] is Array or c["units"].size() != 3 \
			or c["casualties"] != {"enemy": dead}: return "ledger ordinary consequence differs"
	for index in ACTOR_IDS.size():
		var id: String = ACTOR_IDS[index]
		var row: Variant = c["units"][index]
		if not _exact(row, ["id", "character_id", "side", "hp", "hp_lost"]) \
				or row["id"] != id or row["character_id"] != PARTICIPANT_MAP[id] or row["side"] != endpoints[id]["side"] \
				or typeof(row["hp"]) != TYPE_INT or row["hp"] != endpoints[id]["hp"] \
				or typeof(row["hp_lost"]) != TYPE_INT or row["hp_lost"] < 0 \
				or row["hp_lost"] > INT64_MAX - row["hp"]: return "ledger sorted ordinary unit differs"
		if id != "player" and row["hp"] + row["hp_lost"] != ENEMY_HP[id]: return "ledger enemy no-heal initial resource differs"
	return ""


static func return_evidence_diagnostic(value: Variant, outcome: Dictionary) -> String:
	if not _exact(value, RETURN_EVIDENCE_KEYS) or value["schema_version"] != 1 \
			or value["checkpoint_state_hash"] != outcome["checkpoint_state_hash"] \
			or value["geometry_id"] != Geometry.GEOMETRY_ID or value["geometry_hash"] != Geometry.geometry_hash() \
			or value["player_actor_id"] != "player" or value["cell"] != outcome["actor_endpoints"]["player"]["cell"] \
			or value["height"] != outcome["actor_endpoints"]["player"]["height"] or value["terminal_result"] != outcome["result"]:
		return "ledger return evidence identity/anchor differs"
	for key: String in ["projectiles_drained", "airborne_drained", "walks_settled"]:
		if typeof(value[key]) != TYPE_BOOL or not value[key]: return "ledger return is not fully grounded/drained"
	return ""


static func receipt_diagnostic(value: Variant, battle_id: String, next_attempt_seq: int) -> String:
	if not _plain(value) or not _exact(value, RECEIPT_KEYS): return "ledger receipt keys/data differ"
	var r: Dictionary = value
	if not _ints(r, ["schema_version", "attempt_seq"]) or r["schema_version"] != 9 \
			or r["attempt_seq"] < 1 or r["attempt_seq"] >= next_attempt_seq or r["battle_id"] != battle_id \
			or not battle_id_valid(battle_id, r["attempt_seq"]) or r["settlement_policy_version"] != POLICY_ID \
			or not _sha(r["outcome_hash"]): return "ledger receipt identity differs"
	var p: Variant = r["receipt_payload"]
	if not _exact(p, RECEIPT_PAYLOAD_KEYS) or typeof(p["schema_version"]) != TYPE_INT or p["schema_version"] != 1 \
			or not _ints(p, ["battles_fought_before", "battles_fought_after"]) \
			or p["battles_fought_before"] < 0 or p["battles_fought_before"] == INT64_MAX \
			or p["battles_fought_after"] != p["battles_fought_before"] + 1: return "ledger receipt payload/count differs"
	var d := outcome_diagnostic(p["outcome"])
	if not d.is_empty(): return d
	var o: Dictionary = p["outcome"]
	if o["battle_id"] != battle_id or o["attempt_seq"] != r["attempt_seq"] or StateHash.of(o) != r["outcome_hash"]:
		return "ledger receipt outcome hash/identity differs"
	for key: String in ["visit_before", "visit_after", "return_evidence"]:
		if p[key] != o[key]: return "ledger receipt duplicate outcome fact differs: " + key
	d = return_context_diagnostic(p["return_context"])
	if not d.is_empty(): return d
	for key: String in ["tile_id", "location_id", "geometry_id", "geometry_hash", "cell", "height"]:
		if p["return_context"][key] != p["visit_after"][key]: return "ledger receipt return/visit differs"
	var pins: Variant = p["source_pins"]
	if not _exact(pins, SOURCE_PIN_KEYS): return "ledger receipt source pin keys differ"
	for key: String in ["world_revision_hash", "setup_hash", "content_hash", "mapping_version", "ruleset_id", "ruleset_version", "scenario_id", "seed", "reward_snapshot"]:
		if pins[key] != o[key]: return "ledger receipt source/outcome pin differs: " + key
	if pins["geometry_hash"] != Geometry.geometry_hash() or pins["visit_hash"] != StateHash.of(o["visit_before"]): return "ledger receipt geometry/visit pin differs"
	var player: Variant = p["player"]
	if not _exact(player, PLAYER_KEYS) or not _ints(player, PLAYER_KEYS) or player["hp_before"] < 1 \
			or player["hp_max_before"] != o["player_hp_max"] or player["hp_before"] > player["hp_max_before"] \
			or player["hp_after"] != o["player_hp"] or player["hp_after"] > player["hp_before"] \
			or player["hp_max_after"] < 1 or player["hp_max_after"] > player["hp_max_before"] \
			or player["hp_after"] > player["hp_max_after"] or player["qi_max"] != o["player_qi_max"] \
			or player["qi_before"] < 0 or player["qi_before"] > player["qi_max"] \
			or player["qi_after"] != o["player_qi"] or player["downed_tick"] != o["player_downed_tick"]:
		return "ledger receipt player cost/cap differs"
	if o["consequence"]["units"][1]["hp_lost"] != player["hp_before"] - player["hp_after"]:
		return "ledger receipt no-heal loss differs"
	if not _record(p["record_before"]) or not _record(p["record_after"]): return "ledger receipt ordinary record shape differs"
	if not _exact(p["loot_report"], ["from_table", "items"]) or p["loot_report"]["from_table"] != "loot.qinghe.escort_scrap" \
			or not p["loot_report"]["items"] is Array: return "ledger receipt loot report differs"
	for item: Variant in p["loot_report"]["items"]:
		if not item is String or not o["reward_snapshot"]["item_definition_hashes"].has(item): return "ledger receipt loot item differs"
	for key: String in ["loot_cursor_before", "loot_cursor_after"]:
		if not p[key] is String or (not p[key].is_empty() and not p[key].is_valid_int()): return "ledger loot cursor differs"
	if o["world_result"] != "win" and (p["loot_report"]["items"] != [] or p["loot_cursor_before"] != p["loot_cursor_after"]):
		return "ledger nonwin granted loot or changed its stream"
	return ""


static func reward_snapshot_valid(value: Variant) -> bool:
	if not _exact(value, ["schema_version", "table_id", "table_hash", "item_definition_hashes"]) \
			or typeof(value["schema_version"]) != TYPE_INT or value["schema_version"] != 1 \
			or value["table_id"] != "loot.qinghe.escort_scrap" or not _sha(value["table_hash"]) \
			or not value["item_definition_hashes"] is Dictionary or value["item_definition_hashes"].is_empty(): return false
	for key: Variant in value["item_definition_hashes"]:
		if not key is String or key.is_empty() or not _sha(value["item_definition_hashes"][key]): return false
	return true


static func _record(value: Variant) -> bool:
	if not _exact(value, ["wins", "losses", "loss_streak", "defeated"]) or not _ints(value, ["wins", "losses", "loss_streak"]) \
			or value["wins"] < 0 or value["losses"] < 0 or value["loss_streak"] < 0 or not value["defeated"] is Dictionary: return false
	for id: Variant in value["defeated"]:
		if not id is String or id.is_empty() or typeof(value["defeated"][id]) != TYPE_INT or value["defeated"][id] < 1: return false
	return true


static func _exact(value: Variant, keys: Array) -> bool:
	if not value is Dictionary or value.size() != keys.size(): return false
	for key: Variant in value:
		if not key is String or not keys.has(key): return false
	return true


static func _ints(value: Dictionary, keys: Array) -> bool:
	for key: String in keys:
		if typeof(value.get(key)) != TYPE_INT: return false
	return true


static func _sha(value: Variant) -> bool:
	if not value is String or value.length() != 64: return false
	for index in value.length():
		var c: int = value.unicode_at(index)
		if not (c >= 48 and c <= 57) and not (c >= 97 and c <= 102): return false
	return true


static func _payload(value: Variant) -> bool:
	return value is String and value.begins_with("rtcp1:") and value.length() > 6 and value.length() <= MAX_CHECKPOINT_ENCODED_CHARS


static func _plain(value: Variant) -> bool:
	if value is Dictionary:
		for key: Variant in value:
			if not key is String or not _plain(value[key]): return false
		return true
	if value is Array:
		for item: Variant in value:
			if not _plain(item): return false
		return true
	return typeof(value) in [TYPE_NIL, TYPE_BOOL, TYPE_INT, TYPE_STRING]
