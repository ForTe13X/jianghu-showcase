class_name JianghuCivilianBattleProtocol
extends RefCounted
## Persisted shape only. Main owns source admission, replay/law authorization and CAS.
## No GameState or source-producer dependency: the owning GameState adds world validation.

const ACTIVE_SCHEMA_VERSION := 5
const RECEIPT_SCHEMA_VERSION := 4
const CONTEXT_KIND := "civilian_assault"
const SOURCE_ADMISSION_ID := "civilian_a_he_tea_source_v1"
const ENCOUNTER_ID := "encounter.qinghe.a_he_teahouse_assault"
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/civilian_a_he_tea_v1"
const RULESET_ID := "rt.ruleset.civilian_a_he_tea_v1"
const SCENARIO_ID := "rt.scenario.civilian_a_he_tea_v1"
const MAPPING_VERSION := 1
const POLICY_ID := "qinghe_civilian_assault_v1"
const PARTICIPANT_MAP := {"player": "player", "a_he": "npc.qinghe.a_he"}
const WITNESS_RULE := "targeted_action_alert_v1"
const NPC_PERSISTENCE := "battle_local_nonlethal"
const MAX_CHECKPOINT_ENCODED_CHARS := 1398110
const INT64_MAX := 9223372036854775807
const COMMON_ACTIVE_KEYS := ["schema_version", "battle_id", "attempt_seq", "seed", "context_kind", "encounter_id",
	"participant_map", "player_actor_id", "world_revision_hash", "mapping_version", "setup_hash", "ruleset_id",
	"ruleset_version", "content_hash", "content_directory", "scenario_id", "setup_snapshot", "checkpoint_payload",
	"checkpoint_seq", "return_context", "frozen_cost_policy"]
const ACTIVE_EXTRA_KEYS := ["source_admission_id", "source_origin_world_revision_hash", "origin_law_baseline",
	"first_assault_commit", "last_checkpoint_commit"]
const RECEIPT_KEYS := ["schema_version", "battle_id", "attempt_seq", "outcome_hash", "settlement_policy_version", "receipt_payload"]
const RECEIPT_PAYLOAD_KEYS := ["schema_version", "context_kind", "source_admission_id", "participant_map", "result",
	"combat_tick", "combat_tick_limit", "checkpoint_state_hash", "source_pins", "player", "resident",
	"first_assault_commit", "battles_fought_before", "battles_fought_after", "record_before", "record_after",
	"npc_persistence", "return_context"]
const SOURCE_PIN_KEYS := ["world_revision_hash", "source_origin_world_revision_hash", "setup_hash", "content_hash",
	"mapping_version", "ruleset_id", "ruleset_version", "scenario_id", "seed"]
const PLAYER_KEYS := ["hp_before", "hp_after", "hp_max_before", "hp_max_after", "qi_before", "qi_after", "qi_max", "downed_tick"]
const RESIDENT_KEYS := ["id", "character_id", "hp", "hp_max", "qi", "qi_max", "downed_tick"]


static func active_keys() -> Array:
	return COMMON_ACTIVE_KEYS + ACTIVE_EXTRA_KEYS


static func frozen_cost_policy() -> Dictionary:
	return {"policy_id": POLICY_ID, "preserve_hp_loss": true, "preserve_qi_loss": true,
		"existing_injury_policy": "collapse_bruise_v1", "new_loot": false, "assault": true,
		"world_death": false, "surrender_ends_attempt": false}


static func checkpoint_payload_hash(payload: String) -> String:
	return payload.sha256_text()


static func active_diagnostic(value: Variant, next_attempt_seq: int, current_owned_revision_hash: String) -> String:
	if not _plain(value) or not _exact(value, active_keys()): return "civilian active keys/data differ"
	var a: Dictionary = value
	if not _ints(a, ["schema_version", "attempt_seq", "seed", "mapping_version", "ruleset_version", "checkpoint_seq"]):
		return "civilian active integer fields differ"
	if a["schema_version"] != ACTIVE_SCHEMA_VERSION or a["attempt_seq"] < 1 or a["attempt_seq"] >= INT64_MAX \
			or a["attempt_seq"] + 1 != next_attempt_seq or a["seed"] < 0 or a["seed"] > 2147483647 or a["checkpoint_seq"] < 0:
		return "civilian active sequence/seed differs"
	var identity := {"context_kind": CONTEXT_KIND, "source_admission_id": SOURCE_ADMISSION_ID,
		"encounter_id": ENCOUNTER_ID, "player_actor_id": "player", "ruleset_id": RULESET_ID,
		"scenario_id": SCENARIO_ID, "content_directory": CONTENT_DIRECTORY, "mapping_version": 1, "ruleset_version": 1}
	for key: String in identity:
		if typeof(a[key]) != typeof(identity[key]) or a[key] != identity[key]: return "civilian active identity differs: " + key
	if a["battle_id"] != "rt.battle.civilian_a_he_tea_%06d" % a["attempt_seq"] \
			or not _same_dictionary(a["participant_map"], PARTICIPANT_MAP): return "civilian participants/battle differ"
	for key: String in ["world_revision_hash", "source_origin_world_revision_hash", "setup_hash", "content_hash"]:
		if not _sha(a[key]): return "civilian active hash differs"
	if a["world_revision_hash"] != current_owned_revision_hash or not a["setup_snapshot"] is Dictionary \
			or StateHash.of(a["setup_snapshot"]) != a["setup_hash"] or not _payload(a["checkpoint_payload"]):
		return "civilian active owned world/setup/checkpoint differs"
	if not _exact(a["origin_law_baseline"], ["wanted_before", "tile_id", "tile_state_before"]) \
			or not a["origin_law_baseline"]["wanted_before"] is Dictionary \
			or not a["origin_law_baseline"]["tile_state_before"] is Dictionary \
			or not _text(a["origin_law_baseline"]["tile_id"]): return "civilian origin law baseline differs"
	if not _same_dictionary(a["frozen_cost_policy"], frozen_cost_policy()): return "civilian frozen policy differs"
	var diagnostic := return_context_diagnostic(a["return_context"])
	if not diagnostic.is_empty(): return diagnostic
	diagnostic = first_assault_diagnostic(a["first_assault_commit"], a)
	if not diagnostic.is_empty(): return diagnostic
	if a["first_assault_commit"].is_empty() and a["world_revision_hash"] != a["source_origin_world_revision_hash"]:
		return "unassaulted civilian world differs from origin"
	if not a["first_assault_commit"].is_empty() and a["checkpoint_seq"] < 1: return "assault has no committed checkpoint"
	if (a["checkpoint_seq"] == 0) != a["last_checkpoint_commit"].is_empty(): return "civilian checkpoint commit sequence differs"
	return last_checkpoint_diagnostic(a["last_checkpoint_commit"], a["checkpoint_payload"], a["first_assault_commit"])


static func first_assault_diagnostic(value: Variant, active: Dictionary) -> String:
	if not _plain(value) or not value is Dictionary: return "civilian first assault is not plain data"
	if value.is_empty(): return ""
	if not _exact(value, ["schema_version", "crime_event", "witness_rule", "witness_npc_ids", "accepted_attack_proof",
			"world_revision_before", "world_revision_after"]) or typeof(value["schema_version"]) != TYPE_INT \
			or value["schema_version"] != 1: return "civilian assault commit keys/version differ"
	if not _sha(active.get("source_origin_world_revision_hash")) or not _sha(active.get("world_revision_hash")):
		return "civilian assault context revision differs"
	if value["witness_rule"] != WITNESS_RULE or value["witness_npc_ids"] != ["npc.qinghe.a_he"]:
		return "civilian target alert identity differs"
	if not _sha(value["world_revision_before"]) or not _sha(value["world_revision_after"]) \
			or value["world_revision_before"] != active["source_origin_world_revision_hash"] \
			or value["world_revision_after"] != active["world_revision_hash"] \
			or value["world_revision_before"] == value["world_revision_after"]: return "civilian crime world revision differs"
	var crime: Variant = value["crime_event"]
	if not _exact(crime, ["instance_id", "crime_id", "tile_id", "day", "witnessed", "victim_faction", "wanted_delta"]) \
			or not _crime_instance(crime["instance_id"]) or crime["crime_id"] != "crime.assault" \
			or not _text(crime["tile_id"]) or not _ints(crime, ["day", "wanted_delta"]) \
			or crime["day"] < 0 or crime["wanted_delta"] < 0 or typeof(crime["witnessed"]) != TYPE_BOOL \
			or not crime["witnessed"]: return "civilian crime event differs"
	if crime["victim_faction"] != null and (not _text(crime["victim_faction"]) \
			or not crime["victim_faction"].begins_with("faction.")): return "civilian victim faction differs"
	var proof: Variant = value["accepted_attack_proof"]
	if not _exact(proof, ["base_checkpoint_payload", "proposed_checkpoint_payload", "replay_segment", "segment_hash",
			"step_index", "event_index", "event"]) or not _payload(proof["base_checkpoint_payload"]) \
			or not _payload(proof["proposed_checkpoint_payload"]) or not proof["replay_segment"] is Dictionary \
			or not _sha(proof["segment_hash"]) or proof["segment_hash"] != StateHash.of(proof["replay_segment"]) \
			or not _ints(proof, ["step_index", "event_index"]): return "civilian accepted attack proof shape differs"
	var steps: Variant = proof["replay_segment"].get("steps")
	if not steps is Array or proof["step_index"] < 0 or proof["step_index"] >= steps.size(): return "civilian proof step differs"
	var step: Variant = steps[proof["step_index"]]
	if not step is Dictionary or not step.get("events") is Array or proof["event_index"] < 0 \
			or proof["event_index"] >= step["events"].size() or step["events"][proof["event_index"]] != proof["event"]:
		return "civilian proof event is not its recorded event"
	var event: Variant = proof["event"]
	if not _exact(event, ["kind", "action_id", "actor_id", "target_id", "start_tick", "windup_end_tick", "active_end_tick", "recovery_end_tick"]) \
			or event["kind"] != "action_started" or event["actor_id"] != "player" or event["target_id"] != "a_he" \
			or not _text(event["action_id"]) or not _ints(event, ["start_tick", "windup_end_tick", "active_end_tick", "recovery_end_tick"]) \
			or event["start_tick"] < 0 or event["windup_end_tick"] <= event["start_tick"] \
			or event["active_end_tick"] <= event["windup_end_tick"] or event["recovery_end_tick"] <= event["active_end_tick"]:
		return "civilian proof is not an offensive player-to-target start"
	return ""


static func last_checkpoint_diagnostic(value: Variant, checkpoint_payload: String, first_assault: Dictionary = {}) -> String:
	if not _plain(value) or not _plain(first_assault) or not value is Dictionary: return "civilian checkpoint commit is not plain data"
	if value.is_empty(): return ""
	if not _exact(value, ["schema_version", "base_checkpoint_hash", "proposed_checkpoint_hash", "segment_hash", "verified_state_hash", "first_assault_hash"]) \
			or typeof(value["schema_version"]) != TYPE_INT or value["schema_version"] != 1: return "civilian checkpoint commit keys/version differ"
	for key: String in ["base_checkpoint_hash", "proposed_checkpoint_hash", "segment_hash", "verified_state_hash", "first_assault_hash"]:
		if not _sha(value[key]): return "civilian checkpoint commit hash differs"
	if value["proposed_checkpoint_hash"] != checkpoint_payload_hash(checkpoint_payload) \
			or value["first_assault_hash"] != StateHash.of(first_assault): return "civilian checkpoint commit payload/assault binding differs"
	return ""


static func receipt_diagnostic(value: Variant, battle_id: String, next_attempt_seq: int) -> String:
	if not _plain(value) or not _exact(value, RECEIPT_KEYS): return "civilian receipt keys/data differ"
	var r: Dictionary = value
	if not _ints(r, ["schema_version", "attempt_seq"]) or r["schema_version"] != RECEIPT_SCHEMA_VERSION \
			or r["attempt_seq"] < 1 or r["attempt_seq"] >= next_attempt_seq or r["battle_id"] != battle_id \
			or battle_id != "rt.battle.civilian_a_he_tea_%06d" % r["attempt_seq"] or not _sha(r["outcome_hash"]) \
			or r["settlement_policy_version"] != POLICY_ID: return "civilian receipt identity differs"
	var p: Variant = r["receipt_payload"]
	if r["outcome_hash"] != StateHash.of(p): return "civilian receipt payload hash differs"
	if not _exact(p, RECEIPT_PAYLOAD_KEYS) or typeof(p["schema_version"]) != TYPE_INT or p["schema_version"] != 1 \
			or p["context_kind"] != CONTEXT_KIND or p["source_admission_id"] != SOURCE_ADMISSION_ID \
			or not _same_dictionary(p["participant_map"], PARTICIPANT_MAP) or p["npc_persistence"] != NPC_PERSISTENCE \
			or p["result"] not in ["player_win", "defeat", "draw", "timeout", "escape", "withdrawal"] \
			or not _ints(p, ["combat_tick", "combat_tick_limit", "battles_fought_before", "battles_fought_after"]) \
			or p["combat_tick"] < (0 if p["result"] == "withdrawal" else 1) or p["combat_tick_limit"] < 1 \
			or not _sha(p["checkpoint_state_hash"]): return "civilian receipt payload differs"
	var pins: Variant = p["source_pins"]
	if not _exact(pins, SOURCE_PIN_KEYS) or not _ints(pins, ["mapping_version", "ruleset_version", "seed"]) \
			or pins["mapping_version"] != 1 or pins["ruleset_version"] != 1 or pins["ruleset_id"] != RULESET_ID \
			or pins["scenario_id"] != SCENARIO_ID or pins["seed"] < 0 or pins["seed"] > 2147483647: return "civilian receipt source identity differs"
	for key: String in ["world_revision_hash", "source_origin_world_revision_hash", "setup_hash", "content_hash"]:
		if not _sha(pins[key]): return "civilian receipt source hash differs"
	var diagnostic := first_assault_diagnostic(p["first_assault_commit"], pins)
	if not diagnostic.is_empty(): return diagnostic
	if p["result"] == "withdrawal" and not p["first_assault_commit"].is_empty(): return "civilian withdrawal follows an assault"
	if p["first_assault_commit"].is_empty() and pins["world_revision_hash"] != pins["source_origin_world_revision_hash"]:
		return "unassaulted receipt world differs from origin"
	if p["battles_fought_before"] < 0 or p["battles_fought_before"] > INT64_MAX - (0 if p["first_assault_commit"].is_empty() else 1) \
			or p["battles_fought_after"] != p["battles_fought_before"] + (0 if p["first_assault_commit"].is_empty() else 1): return "civilian receipt battle count differs"
	if not _record(p["record_before"]) or not _same_dictionary(p["record_before"], p["record_after"]): return "civilian receipt farm record changed"
	var player: Variant = p["player"]
	if not _exact(player, PLAYER_KEYS) or not _ints(player, PLAYER_KEYS) \
			or player["hp_max_before"] < 1 or player["hp_max_after"] < 1 or player["hp_max_after"] > player["hp_max_before"] \
			or player["hp_before"] < 1 or player["hp_before"] > player["hp_max_before"] \
			or player["hp_after"] < 0 or player["hp_after"] > player["hp_max_after"] \
			or player["qi_max"] < 0 or player["qi_before"] < 0 or player["qi_after"] < 0 \
			or player["qi_before"] > player["qi_max"] or player["qi_after"] > player["qi_max"]: return "civilian receipt player caps differ"
	if not _downed(player["hp_after"], player["downed_tick"], p["combat_tick"]): return "civilian receipt player downing differs"
	var resident: Variant = p["resident"]
	if not _exact(resident, RESIDENT_KEYS) or resident["id"] != "a_he" or resident["character_id"] != "npc.qinghe.a_he" \
			or not _ints(resident, ["hp", "hp_max", "qi", "qi_max", "downed_tick"]) \
			or resident["hp_max"] < 1 or resident["hp"] < 0 or resident["hp"] > resident["hp_max"] \
			or resident["qi_max"] < 0 or resident["qi"] < 0 or resident["qi"] > resident["qi_max"] \
			or not _downed(resident["hp"], resident["downed_tick"], p["combat_tick"]): return "civilian receipt resident resources differ"
	var return_diagnostic := return_context_diagnostic(p["return_context"], true)
	if not return_diagnostic.is_empty(): return return_diagnostic
	if (p["result"] == "escape") != (p["return_context"]["site_id"] == "street"):
		return "civilian terminal return differs from escape result"
	return ""


static func return_context_diagnostic(value: Variant, allow_escape: bool = false) -> String:
	if not _plain(value) or not _exact(value, ["schema_version", "screen", "tile_id", "site_id", "floor_id",
			"player_position_milli", "transition", "facing_row"]): return "civilian return bookmark keys/data differ"
	if typeof(value["schema_version"]) != TYPE_INT or value["schema_version"] != 1 or value["screen"] != "town" \
			or value["tile_id"] != "tile.qinghe.town" \
			or typeof(value["facing_row"]) != TYPE_INT or value["facing_row"] < 0 or value["facing_row"] > 3:
		return "civilian return bookmark identity/facing differs"
	var tea: bool = value["site_id"] == "qinghe.east_teahouse" and value["floor_id"] == "floor_1" \
		and value["transition"] in ["none", "door_in"]
	var escaped: bool = allow_escape and value["site_id"] == "street" and value["floor_id"] == "exterior" \
		and value["transition"] == "door_out"
	if not tea and not escaped: return "civilian return locality differs"
	var point: Variant = value["player_position_milli"]
	if not point is Array or point.size() != 2 or typeof(point[0]) != TYPE_INT or typeof(point[1]) != TYPE_INT \
			or point[0] < 0 or point[0] > 2560000 or point[1] < 0 or point[1] > 1792000:
		return "civilian return bookmark fixed-point position differs"
	return ""


static func _exact(value: Variant, keys: Array) -> bool:
	if not value is Dictionary or value.size() != keys.size(): return false
	for key: String in keys:
		if not value.has(key): return false
	return true


static func _same_dictionary(value: Variant, expected: Dictionary) -> bool:
	return value is Dictionary and StateHash.of(value) == StateHash.of(expected)


static func _ints(value: Dictionary, keys: Array) -> bool:
	for key: String in keys:
		if typeof(value.get(key)) != TYPE_INT: return false
	return true


static func _sha(value: Variant) -> bool:
	if typeof(value) != TYPE_STRING or value.length() != 64: return false
	for index: int in range(64):
		var c: int = value.unicode_at(index)
		if not (c >= 48 and c <= 57 or c >= 97 and c <= 102): return false
	return true


static func _text(value: Variant) -> bool:
	return typeof(value) == TYPE_STRING and not value.is_empty()


static func _payload(value: Variant) -> bool:
	return typeof(value) == TYPE_STRING and value.begins_with("rtcp1:") and value.length() > 6 \
		and value.length() <= MAX_CHECKPOINT_ENCODED_CHARS


static func _crime_instance(value: Variant) -> bool:
	if typeof(value) != TYPE_STRING or value.length() != 12 or not value.begins_with("crime#"): return false
	for index: int in range(6, 12):
		if value.unicode_at(index) < 48 or value.unicode_at(index) > 57: return false
	return value.substr(6).to_int() > 0


static func _record(value: Variant) -> bool:
	if not _exact(value, ["wins", "losses", "loss_streak", "defeated"]) or not _ints(value, ["wins", "losses", "loss_streak"]): return false
	for key: String in ["wins", "losses", "loss_streak"]:
		if value[key] < 0: return false
	if not value["defeated"] is Dictionary: return false
	for key: Variant in value["defeated"]:
		if not _text(key) or typeof(value["defeated"][key]) != TYPE_INT or value["defeated"][key] < 1: return false
	return true


static func _downed(hp: int, tick: int, combat_tick: int) -> bool:
	return tick >= 0 and tick < combat_tick if hp == 0 else tick == -1


static func _plain(value: Variant, depth: int = 0) -> bool:
	if depth > 32: return false
	match typeof(value):
		TYPE_NIL, TYPE_BOOL, TYPE_INT, TYPE_STRING: return true
		TYPE_ARRAY:
			for item: Variant in value:
				if not _plain(item, depth + 1): return false
			return true
		TYPE_DICTIONARY:
			for key: Variant in value:
				if typeof(key) != TYPE_STRING or not _plain(value[key], depth + 1): return false
			return true
	return false
