class_name LuQingCompanionBattleProtocol
extends RefCounted
## Closed persistence grammar; Source independently reconstructs content and Tx
## replays checkpoints. This module neither imports World nor owns live writes.

const Geometry = preload("res://labs/skeleton_lab/locations/mass_grave_companion_geometry.gd")
const ACTIVE_SCHEMA_VERSION := 11
const RECEIPT_SCHEMA_VERSION := 10
const CONTEXT_KIND := "ordinary_companion_encounter"
const SOURCE_ADMISSION_ID := "lu_qing_mass_grave_source_v1"
const TRIGGER_ID := "enc.qinghe.mass_grave_companion"
const ENCOUNTER_ID := "encounter.qinghe.mass_grave_companion"
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/rt_lu_qing_mass_grave_v1"
const RULESET_ID := "rt.ruleset.lu_qing_mass_grave_v1"
const SCENARIO_ID := "rt.scenario.lu_qing_mass_grave_v1"
const POLICY_ID := "qinghe_lu_qing_exact_resources_v1"
const MAPPING_VERSION := 1
const BATTLE_PREFIX := "rt.battle.lu_qing_mass_grave_"
const INT64_MAX := 9223372036854775807
const MAX_CHECKPOINT_ENCODED_CHARS := 1398110
const PARTICIPANT_MAP := {"player": "player", "lu_qing": "npc.qinghe.lu_qing",
	"saber": "npc.qinghe.bailian_thug_b", "netter": "npc.qinghe.bailian_netter",
	"crossbow": "npc.qinghe.grave_robber_a"}
const ACTOR_IDS := ["crossbow", "lu_qing", "netter", "player", "saber"]
const ENEMY_IDS := ["crossbow", "netter", "saber"]
const ENEMY_HP := {"crossbow": 120, "netter": 65, "saber": 85}
const ENEMY_QI := {"crossbow": 10, "netter": 16, "saber": 16}
const ENEMY_POISE := 35 # Explicit initial RT tuning, not a legacy stat.
const RESULT_MAP := {"player_win": "win", "defeat": "lose", "draw": "draw", "timeout": "timeout", "escape": "escape"}
const VISIT_KEYS := ["schema_version", "tile_id", "location_id", "geometry_id", "geometry_hash",
	"cell", "height", "actors", "step_ticks", "encounter_cleared", "last_encounter_battle_id"]
const RETURN_KEYS := ["screen_id", "tile_id", "location_id", "geometry_id", "geometry_hash", "cell", "height"]
const ACTIVE_KEYS := ["schema_version", "battle_id", "attempt_seq", "seed", "context_kind", "encounter_id",
	"participant_map", "player_actor_id", "world_revision_hash", "mapping_version", "setup_hash", "ruleset_id",
	"ruleset_version", "content_hash", "content_directory", "scenario_id", "setup_snapshot", "checkpoint_payload",
	"checkpoint_seq", "return_context", "frozen_cost_policy", "trigger_id", "source_admission_id", "reward_snapshot", "last_checkpoint_commit"]
const SETUP_KEYS := ["schema_version", "mapping_version", "player_loadout_id", "source_definitions_hash",
	"geometry", "visit_before", "source_participant_map", "source_profiles", "companion_before", "assignment_hash",
	"build_snapshot", "resolved_skills", "player_deck", "scenario", "materialized_content_hash"]
const ENDPOINT_KEYS := ["actor_id", "character_id", "side", "cell", "height", "hp", "hp_max", "qi", "qi_max",
	"poise", "poise_max", "downed_tick", "is_escaped"]
const OUTCOME_KEYS := ["schema_version", "battle_id", "attempt_seq", "seed", "context_kind", "trigger_id", "encounter_id",
	"source_admission_id", "world_revision_hash", "setup_hash", "content_hash", "mapping_version", "ruleset_id", "ruleset_version",
	"scenario_id", "reward_snapshot", "checkpoint_state_hash", "combat_tick", "combat_tick_limit", "result", "world_result",
	"actor_endpoints", "entry_resources", "downed_enemy_ids", "consequence", "visit_before", "visit_after", "return_evidence",
	"assignment_id", "assignment_hash"]
const RECEIPT_KEYS := ["schema_version", "battle_id", "attempt_seq", "outcome_hash", "settlement_policy_version", "receipt_payload"]
const SOURCE_PIN_KEYS := ["world_revision_hash", "setup_hash", "content_hash", "mapping_version", "ruleset_id",
	"ruleset_version", "scenario_id", "seed", "reward_snapshot", "geometry_hash", "visit_hash", "assignment_hash"]
const RECEIPT_PAYLOAD_KEYS := ["schema_version", "outcome", "source_pins", "player", "companion_before", "companion_after",
	"record_before", "record_after", "battles_fought_before", "battles_fought_after", "loot_report", "loot_cursor_before",
	"loot_cursor_after", "inventory_grant", "return_context", "visit_before", "visit_after", "return_evidence"]
const RETURN_EVIDENCE_KEYS := ["schema_version", "checkpoint_state_hash", "geometry_id", "geometry_hash", "player_actor_id",
	"cell", "height", "terminal_result", "projectiles_drained", "airborne_drained", "walks_settled"]

static func frozen_cost_policy() -> Dictionary:
	return {"policy_id": POLICY_ID, "policy_version": 1, "terminal_hp": "exact_within_result_cap_v1",
		"terminal_qi": "exact_within_cap", "record": "ordinary_with_escape_v1", "companion_down": "assignment_ends_return_to_qinghe",
		"existing_injury_policy": "collapse_bruise_v1", "new_loot": "mapped_win_only", "advance_world_day": false,
		"world_death": false, "transport": "macro_return_required_no_carry_animation"}

static func battle_id_valid(value: Variant, sequence: int = -1) -> bool:
	if not value is String or not value.begins_with(BATTLE_PREFIX): return false
	var suffix: String = value.trim_prefix(BATTLE_PREFIX)
	if not suffix.is_valid_int(): return false
	var seq: int = suffix.to_int()
	return seq >= 1 and seq < INT64_MAX and value == BATTLE_PREFIX + "%06d" % seq and (sequence == -1 or seq == sequence)

static func visit_diagnostic(value: Variant, require_initial := false) -> String:
	if not _plain(value) or not _exact(value, VISIT_KEYS) or not _ints(value, ["schema_version", "height", "step_ticks"]) \
			or value["schema_version"] != 1 or value["step_ticks"] < 0 or typeof(value["encounter_cleared"]) != TYPE_BOOL \
			or not value["last_encounter_battle_id"] is String: return "companion visit shape differs"
	if value["tile_id"] != Geometry.TILE_ID or value["location_id"] != Geometry.LOCATION_ID \
			or value["geometry_id"] != Geometry.GEOMETRY_ID or value["geometry_hash"] != Geometry.geometry_hash() \
			or not _exact(value["actors"], ACTOR_IDS): return "companion visit source differs"
	for id: String in ACTOR_IDS:
		var pose: Variant = value["actors"][id]
		if not _exact(pose, ["cell", "height"]) or typeof(pose["height"]) != TYPE_INT \
				or not Geometry.is_passable(pose["cell"]) or pose["height"] != Geometry.standing_height(pose["cell"]): return "companion visit actor ground differs"
	if value["cell"] != value["actors"]["player"]["cell"] or value["height"] != value["actors"]["player"]["height"]:
		return "companion visit hero alias differs"
	var last: String = value["last_encounter_battle_id"]
	if (last.is_empty() and value["encounter_cleared"]) or (not last.is_empty() and not battle_id_valid(last)): return "companion visit receipt pointer differs"
	if require_initial and (not last.is_empty() or value["encounter_cleared"]): return "companion encounter already resolved this visit"
	return ""

static func return_context_diagnostic(value: Variant) -> String:
	if not _plain(value) or not _exact(value, RETURN_KEYS) or value["screen_id"] != "mass_grave_companion" \
			or value["tile_id"] != Geometry.TILE_ID or value["location_id"] != Geometry.LOCATION_ID \
			or value["geometry_id"] != Geometry.GEOMETRY_ID or value["geometry_hash"] != Geometry.geometry_hash() \
			or typeof(value["height"]) != TYPE_INT or not Geometry.is_passable(value["cell"]) \
			or value["height"] != Geometry.standing_height(value["cell"]): return "companion return context differs"
	return ""

static func active_diagnostic(value: Variant, next_seq: int, revision: String) -> String:
	if not _plain(value) or not _exact(value, ACTIVE_KEYS): return "companion active keys/data differ"
	var a: Dictionary = value
	if not _ints(a, ["schema_version", "attempt_seq", "seed", "mapping_version", "ruleset_version", "checkpoint_seq"]) \
			or a["schema_version"] != ACTIVE_SCHEMA_VERSION or a["attempt_seq"] + 1 != next_seq \
			or not battle_id_valid(a["battle_id"], a["attempt_seq"]) or a["seed"] < 0 or a["seed"] > 2147483647 \
			or a["checkpoint_seq"] < 0: return "companion active sequence differs"
	var expected := {"context_kind": CONTEXT_KIND, "encounter_id": ENCOUNTER_ID, "trigger_id": TRIGGER_ID,
		"source_admission_id": SOURCE_ADMISSION_ID, "player_actor_id": "player", "mapping_version": 1,
		"ruleset_id": RULESET_ID, "ruleset_version": 1, "scenario_id": SCENARIO_ID, "content_directory": CONTENT_DIRECTORY}
	for key: String in expected:
		if a[key] != expected[key]: return "companion active identity differs: " + key
	if a["participant_map"] != PARTICIPANT_MAP or a["frozen_cost_policy"] != frozen_cost_policy() \
			or not _sha(a["world_revision_hash"]) or a["world_revision_hash"] != revision \
			or not _sha(a["setup_hash"]) or StateHash.of(a["setup_snapshot"]) != a["setup_hash"] \
			or not _sha(a["content_hash"]) or not _payload(a["checkpoint_payload"]) \
			or not reward_snapshot_valid(a["reward_snapshot"]): return "companion active source/hash differs"
	var d := setup_diagnostic(a["setup_snapshot"], a["content_hash"])
	if not d.is_empty(): return d
	d = return_context_diagnostic(a["return_context"])
	if not d.is_empty(): return d
	for key: String in ["tile_id", "location_id", "geometry_id", "geometry_hash", "cell", "height"]:
		if a["return_context"][key] != a["setup_snapshot"]["visit_before"][key]: return "companion opening return pose differs"
	return checkpoint_commit_diagnostic(a["last_checkpoint_commit"], a["checkpoint_payload"], a["checkpoint_seq"])

static func setup_diagnostic(value: Variant, content_hash: String) -> String:
	if not _plain(value) or not _exact(value, SETUP_KEYS) or value["schema_version"] != 1 or value["mapping_version"] != 1 \
			or value["source_participant_map"] != PARTICIPANT_MAP or value["materialized_content_hash"] != content_hash \
			or not _sha(value["assignment_hash"]) or not _sha(value["source_definitions_hash"]) \
			or not Geometry.validate_geometry(value["geometry"]): return "companion setup source shape differs"
	var d := visit_diagnostic(value["visit_before"], true)
	if not d.is_empty(): return d
	if not value["companion_before"] is Dictionary or value["companion_before"].get("phase") != "accompanying" \
			or value["companion_before"].get("hp", 0) < 1: return "companion setup assignment differs"
	for key: String in ["build_snapshot", "resolved_skills", "player_deck", "source_profiles", "scenario"]:
		if not value[key] is Dictionary or value[key].is_empty(): return "companion setup definition missing"
	var scenario: Dictionary = value["scenario"]
	if scenario.get("id") != SCENARIO_ID or scenario.get("ruleset_id") != RULESET_ID \
			or scenario.get("schema_version") != 18 or scenario.get("objective") != "defeat_or_escape" \
			or scenario.get("escape_actor_id") != "player" or not scenario.get("units") is Array \
			or scenario["units"].size() != 5 or scenario.get("reinforcements", []) != []: return "companion setup scenario differs"
	for key: String in ["width", "height", "terrain", "tile_metadata", "lightness_links"]:
		if scenario.get(key) != value["geometry"][key]: return "companion setup geometry differs"
	var seen := {}
	for unit: Variant in scenario["units"]:
		if not unit is Dictionary or not ACTOR_IDS.has(unit.get("unit_id")) or seen.has(unit["unit_id"]): return "companion setup roster differs"
		var id: String = unit["unit_id"]
		if unit.get("side") != side_for(id) or unit.get("cell") != value["visit_before"]["actors"][id]["cell"]: return "companion setup actor pose/side differs"
		seen[id] = true
	return ""

static func checkpoint_commit_diagnostic(value: Variant, payload: String, sequence: int) -> String:
	if not value is Dictionary: return "companion checkpoint commit missing"
	if sequence == 0: return "" if value.is_empty() else "companion opening commit must be empty"
	if not _exact(value, ["schema_version", "base_checkpoint_hash", "proposed_checkpoint_hash", "segment_hash", "verified_state_hash"]) \
			or value["schema_version"] != 1: return "companion checkpoint commit shape differs"
	for key: String in ["base_checkpoint_hash", "proposed_checkpoint_hash", "segment_hash", "verified_state_hash"]:
		if not _sha(value[key]): return "companion checkpoint pin differs"
	return "" if value["proposed_checkpoint_hash"] == payload.sha256_text() else "companion checkpoint payload differs"

static func side_for(id: String) -> String:
	return "player" if id in ["player", "lu_qing"] else "enemy"

static func endpoint_diagnostic(value: Variant, id: String, tick: int) -> String:
	if not _exact(value, ENDPOINT_KEYS) or value["actor_id"] != id or value["character_id"] != PARTICIPANT_MAP.get(id) \
			or value["side"] != side_for(id) or typeof(value["is_escaped"]) != TYPE_BOOL \
			or not _ints(value, ["height", "hp", "hp_max", "qi", "qi_max", "poise", "poise_max", "downed_tick"]): return "companion endpoint shape differs"
	if not Geometry.is_passable(value["cell"]) or value["height"] != Geometry.standing_height(value["cell"]) \
			or value["hp_max"] < 1 or value["hp"] < 0 or value["hp"] > value["hp_max"] \
			or value["qi_max"] < 0 or value["qi"] < 0 or value["qi"] > value["qi_max"] \
			or value["poise_max"] < 1 or value["poise"] < 0 or value["poise"] > value["poise_max"]: return "companion endpoint bounds differ"
	if ENEMY_IDS.has(id) and (value["hp_max"] != ENEMY_HP[id] or value["qi_max"] != ENEMY_QI[id] or value["poise_max"] != 35): return "companion enemy caps differ"
	if id == "lu_qing" and (value["hp_max"] != 96 or value["qi_max"] != 0 or value["poise_max"] != 25): return "Lu source caps differ"
	if (value["hp"] == 0 and (value["downed_tick"] < 0 or value["downed_tick"] >= tick)) \
			or (value["hp"] > 0 and value["downed_tick"] != -1): return "companion downed facts differ"
	if value["is_escaped"] and (side_for(id) != "player" or value["hp"] == 0 or not Geometry.exit_cells().has(value["cell"])): return "companion escaped endpoint differs"
	return ""

static func outcome_diagnostic(value: Variant) -> String:
	if not _plain(value) or not _exact(value, OUTCOME_KEYS): return "companion outcome keys/data differ"
	var o: Dictionary = value
	if not _ints(o, ["schema_version", "attempt_seq", "seed", "mapping_version", "ruleset_version", "combat_tick", "combat_tick_limit"]) \
			or o["schema_version"] != 1 or o["mapping_version"] != 1 or o["ruleset_version"] != 1 or o["combat_tick"] < 1 \
			or o["combat_tick_limit"] < 1 or o["seed"] < 0 or o["seed"] > 2147483647 \
			or not battle_id_valid(o["battle_id"], o["attempt_seq"]): return "companion outcome sequence differs"
	for pair: Array in [["context_kind", CONTEXT_KIND], ["trigger_id", TRIGGER_ID], ["encounter_id", ENCOUNTER_ID],
			["source_admission_id", SOURCE_ADMISSION_ID], ["ruleset_id", RULESET_ID], ["scenario_id", SCENARIO_ID]]:
		if o[pair[0]] != pair[1]: return "companion outcome identity differs"
	for key: String in ["world_revision_hash", "setup_hash", "content_hash", "checkpoint_state_hash", "assignment_hash"]:
		if not _sha(o[key]): return "companion outcome hash differs"
	if not o["assignment_id"] is String or o["assignment_id"].is_empty() or not RESULT_MAP.has(o["result"]) \
			or o["world_result"] != RESULT_MAP[o["result"]] or not reward_snapshot_valid(o["reward_snapshot"]) \
			or not _exact(o["actor_endpoints"], ACTOR_IDS) or not _exact(o["entry_resources"], ACTOR_IDS): return "companion outcome identity/roster differs"
	var dead: Array = []
	var occupied := {}
	var dto_units: Array = []
	for id: String in ACTOR_IDS:
		var e: Dictionary = o["actor_endpoints"][id]
		var d := endpoint_diagnostic(e, id, o["combat_tick"])
		if not d.is_empty(): return d
		var entry: Variant = o["entry_resources"][id]
		if not _exact(entry, ["hp", "hp_max", "qi", "qi_max"]) or not _ints(entry, entry.keys()) \
				or entry["hp"] < 1 or entry["hp"] > entry["hp_max"] or entry["qi"] < 0 or entry["qi"] > entry["qi_max"] \
				or entry["hp_max"] != e["hp_max"] or entry["qi_max"] != e["qi_max"]: return "companion entry resources differ"
		if e["hp"] > 0 and not e["is_escaped"]:
			var key := str(e["cell"])
			if occupied.has(key): return "companion living endpoints overlap"
			occupied[key] = true
		if ENEMY_IDS.has(id) and e["hp"] == 0: dead.append(id)
		dto_units.append({"id": id, "character_id": e["character_id"], "side": e["side"], "hp": e["hp"], "hp_max": e["hp_max"],
			"qi": e["qi"], "qi_max": e["qi_max"], "downed_tick": e["downed_tick"], "is_escaped": e["is_escaped"]})
	if o["downed_enemy_ids"] != dead or o["consequence"] != {"schema_version": 1, "battle_id": o["battle_id"],
			"result": o["world_result"], "units": dto_units, "casualties": {"enemy": dead}}: return "companion full resource DTO differs"
	var hero: Dictionary = o["actor_endpoints"]["player"]
	var lu: Dictionary = o["actor_endpoints"]["lu_qing"]
	var last_enemy := -1
	for id: String in ENEMY_IDS: last_enemy = maxi(last_enemy, o["actor_endpoints"][id]["downed_tick"])
	match o["result"]:
		"player_win":
			if dead.size() != 3 or (hero["downed_tick"] >= 0 and hero["downed_tick"] <= last_enemy): return "companion win order differs"
		"defeat":
			if hero["downed_tick"] < 0 or (dead.size() == 3 and last_enemy < hero["downed_tick"]): return "companion defeat order differs"
		"draw":
			if dead.size() != 3 or hero["downed_tick"] < 0 or hero["downed_tick"] != last_enemy: return "companion draw order differs"
		"escape":
			if not hero["is_escaped"] or (lu["hp"] > 0 and not lu["is_escaped"]): return "companion living party has not escaped"
		"timeout":
			if o["combat_tick"] < o["combat_tick_limit"] or (hero["downed_tick"] >= 0 and hero["downed_tick"] < o["combat_tick_limit"]) \
					or (dead.size() == 3 and last_enemy < o["combat_tick_limit"]): return "companion timeout order differs"
	var d := visit_diagnostic(o["visit_before"], true)
	if not d.is_empty(): return d
	d = visit_diagnostic(o["visit_after"])
	if not d.is_empty(): return d
	for key: String in ["tile_id", "location_id", "geometry_id", "geometry_hash", "step_ticks"]:
		if o["visit_after"][key] != o["visit_before"][key]: return "companion terminal visit source/time differs"
	for id: String in ACTOR_IDS:
		if o["visit_after"]["actors"][id] != {"cell": o["actor_endpoints"][id]["cell"], "height": o["actor_endpoints"][id]["height"]}: return "companion visit grounded actor differs"
	if o["visit_after"]["last_encounter_battle_id"] != o["battle_id"] or o["visit_after"]["encounter_cleared"] != (dead.size() == 3): return "companion terminal visit pointer differs"
	return return_evidence_diagnostic(o["return_evidence"], o)

static func return_evidence_diagnostic(value: Variant, outcome: Dictionary) -> String:
	if not _exact(value, RETURN_EVIDENCE_KEYS) or value["schema_version"] != 1 \
			or value["checkpoint_state_hash"] != outcome["checkpoint_state_hash"] or value["geometry_id"] != Geometry.GEOMETRY_ID \
			or value["geometry_hash"] != Geometry.geometry_hash() or value["player_actor_id"] != "player" \
			or value["cell"] != outcome["actor_endpoints"]["player"]["cell"] or value["height"] != outcome["actor_endpoints"]["player"]["height"] \
			or value["terminal_result"] != outcome["result"]: return "companion return evidence differs"
	for key: String in ["projectiles_drained", "airborne_drained", "walks_settled"]:
		if typeof(value[key]) != TYPE_BOOL or not value[key]: return "companion return not drained"
	return ""

static func receipt_diagnostic(value: Variant, battle_id: String, next_seq: int) -> String:
	if not _plain(value) or not _exact(value, RECEIPT_KEYS): return "companion receipt shape differs"
	var r: Dictionary = value
	if not _ints(r, ["schema_version", "attempt_seq"]) or r["schema_version"] != RECEIPT_SCHEMA_VERSION \
			or r["attempt_seq"] >= next_seq or not battle_id_valid(battle_id, r["attempt_seq"]) or r["battle_id"] != battle_id \
			or r["settlement_policy_version"] != POLICY_ID or not _sha(r["outcome_hash"]): return "companion receipt identity differs"
	var p: Variant = r["receipt_payload"]
	if not _exact(p, RECEIPT_PAYLOAD_KEYS) or p["schema_version"] != 1 \
			or not _ints(p, ["battles_fought_before", "battles_fought_after"]) or p["battles_fought_before"] < 0 \
			or p["battles_fought_before"] == INT64_MAX or p["battles_fought_after"] != p["battles_fought_before"] + 1: return "companion receipt count differs"
	var d := outcome_diagnostic(p["outcome"])
	if not d.is_empty(): return d
	var o: Dictionary = p["outcome"]
	if o["battle_id"] != battle_id or o["attempt_seq"] != r["attempt_seq"] or StateHash.of(o) != r["outcome_hash"]: return "companion receipt outcome differs"
	for key: String in ["visit_before", "visit_after", "return_evidence"]:
		if p[key] != o[key]: return "companion receipt duplicate fact differs"
	d = return_context_diagnostic(p["return_context"])
	if not d.is_empty(): return d
	for key: String in ["cell", "height", "geometry_hash"]:
		if p["return_context"][key] != p["visit_after"][key]: return "companion receipt return pose differs"
	if not p["source_pins"] is Dictionary or p["source_pins"].get("assignment_hash") != o["assignment_hash"] \
			or not p["player"] is Dictionary or not p["companion_before"] is Dictionary or not p["companion_after"] is Dictionary:
		return "companion receipt cost facts missing"
	var lu: Dictionary = o["actor_endpoints"]["lu_qing"]
	if p["companion_before"].get("assignment_id") != o["assignment_id"] \
			or p["companion_after"].get("assignment_id") != o["assignment_id"] or p["companion_after"].get("hp") != lu["hp"] \
			or p["companion_after"].get("qi") != lu["qi"] or p["companion_after"].get("last_battle_id") != battle_id: return "companion receipt Lu resource differs"
	if not _exact(p["loot_report"], ["from_table", "items"]) or p["loot_report"]["from_table"] != o["reward_snapshot"]["table_id"] \
			or not p["loot_report"]["items"] is Array: return "companion receipt loot differs"
	for item: Variant in p["loot_report"]["items"]:
		if not item is String or not o["reward_snapshot"]["item_definition_hashes"].has(item): return "companion receipt loot item differs"
	for key: String in ["loot_cursor_before", "loot_cursor_after"]:
		if not p[key] is String or (not p[key].is_empty() and not p[key].is_valid_int()): return "companion receipt cursor differs"
	if o["world_result"] != "win" and (not p["loot_report"]["items"].is_empty() or p["loot_cursor_before"] != p["loot_cursor_after"]): return "companion nonwin reward differs"
	return ""

static func reward_snapshot_valid(value: Variant) -> bool:
	if not _exact(value, ["schema_version", "table_id", "table_hash", "item_definition_hashes"]) or value["schema_version"] != 1 \
			or value["table_id"] != "loot.qinghe.escort_scrap" or not _sha(value["table_hash"]) \
			or not value["item_definition_hashes"] is Dictionary or value["item_definition_hashes"].is_empty(): return false
	for key: Variant in value["item_definition_hashes"]:
		if not key is String or key.is_empty() or not _sha(value["item_definition_hashes"][key]): return false
	return true

static func _exact(value: Variant, keys: Array) -> bool:
	return value is Dictionary and value.size() == keys.size() and value.has_all(keys)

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
