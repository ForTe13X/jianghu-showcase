class_name JianghuLocalCivilianBattleProtocolV6
extends RefCounted
## Persisted shape only. Main owns source admission, replay/law authorization and CAS.
## Opt-in persistent Town local/report/pursuit; older active/receipts retain their versions.
## No GameState or source-producer dependency: the owning GameState adds world validation.

const ACTIVE_SCHEMA_VERSION := 13
const RECEIPT_SCHEMA_VERSION := 12
const ACTIVE_VERSION := ACTIVE_SCHEMA_VERSION
const RECEIPT_VERSION := RECEIPT_SCHEMA_VERSION
const CONTEXT_KIND := "local_civilian_injury"
const SOURCE_ADMISSION_ID := "local_civilian_source_v6"
const ENCOUNTER_ID := "encounter.qinghe.local_civilian_injury_v1"
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/local_civilian_v2"
const RULESET_ID := "rt.ruleset.local_civilian_v6"
const SCENARIO_ID := "rt.scenario.local_civilian_v6"
const MAPPING_VERSION := 1
const Resources = preload("res://labs/skeleton_lab/life/qinghe_resident_resources.gd")
const Companion = preload("res://labs/skeleton_lab/companions/lu_qing_companion_state.gd")
const Jobs = preload("res://labs/skeleton_lab/life/qinghe_civil_response_jobs.gd")
const POLICY_ID := "qinghe_local_civilian_injury_v1"
const SUPPORTED_RESIDENT_IDS := ["npc.qinghe.a_he", "npc.qinghe.shen_shuoshu", "npc.qinghe.lin_wan",
	"npc.qinghe.lu_qing", "npc.qinghe.liu_yunniang", "npc.qinghe.liang_sihai",
	"npc.qinghe.song_sao", "npc.qinghe.zhao_yicheng"]
const WITNESS_RULE := "source_person_injury_offense_v1"
const NPC_PERSISTENCE := "source_pose_owned_residents_v1"
const MAX_CHECKPOINT_ENCODED_CHARS := 1398110
const INT64_MAX := 9223372036854775807
const COMMON_ACTIVE_KEYS := ["schema_version", "battle_id", "attempt_seq", "seed", "context_kind", "encounter_id",
	"participant_map", "player_actor_id", "world_revision_hash", "mapping_version", "setup_hash", "ruleset_id",
	"ruleset_version", "content_hash", "content_directory", "scenario_id", "setup_snapshot", "checkpoint_payload",
	"checkpoint_seq", "return_context", "frozen_cost_policy"]
const ACTIVE_EXTRA_KEYS := ["source_admission_id", "source_origin_world_revision_hash", "origin_law_baseline",
	"first_assault_commit", "additional_assault_commits", "last_checkpoint_commit"]
const RECEIPT_KEYS := ["schema_version", "battle_id", "attempt_seq", "outcome_hash", "settlement_policy_version", "receipt_payload"]
const RECEIPT_PAYLOAD_KEYS := ["schema_version", "context_kind", "source_admission_id", "participant_map", "result",
	"combat_tick", "combat_tick_limit", "checkpoint_state_hash", "source_pins", "player", "residents",
	"first_assault_commit", "battles_fought_before", "battles_fought_after", "record_before", "record_after",
	"npc_persistence", "return_context", "scene_binding", "return_evidence", "additional_assault_commits", "response_settlement", "law_resolution", "civilian_mode", "companions_before", "companions_after", "lu_resource_transition", "resident_resources_before", "resident_resources_after", "recoveries_before", "recoveries_after", "resident_resource_transition"]
const SOURCE_PIN_KEYS := ["world_revision_hash", "source_origin_world_revision_hash", "setup_hash", "content_hash",
	"mapping_version", "ruleset_id", "ruleset_version", "scenario_id", "seed"]
const PLAYER_KEYS := ["hp_before", "hp_after", "hp_max_before", "hp_max_after", "qi_before", "qi_after", "qi_max", "downed_tick", "terminal_hp"]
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
	if a["battle_id"] != "rt.battle.local_civilian_v6_%06d" % a["attempt_seq"] \
			or not participant_map_diagnostic(a["participant_map"]).is_empty(): return "civilian participants/battle differ"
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
	diagnostic = _frozen_scene_diagnostic(a["setup_snapshot"], a["participant_map"], a["return_context"])
	if not diagnostic.is_empty(): return diagnostic
	diagnostic = assaults_diagnostic(a["first_assault_commit"], a["additional_assault_commits"], a)
	if not diagnostic.is_empty(): return diagnostic
	if a["first_assault_commit"].is_empty() and a["world_revision_hash"] != a["source_origin_world_revision_hash"]:
		return "unassaulted civilian world differs from origin"
	if not a["first_assault_commit"].is_empty() and a["checkpoint_seq"] < 1: return "assault has no committed checkpoint"
	if (a["checkpoint_seq"] == 0) != a["last_checkpoint_commit"].is_empty(): return "civilian checkpoint commit sequence differs"
	return last_checkpoint_diagnostic(a["last_checkpoint_commit"], a["checkpoint_payload"], {"first": a["first_assault_commit"], "additional": a["additional_assault_commits"]})


static func first_assault_diagnostic(value: Variant, active: Dictionary) -> String:
	if not _plain(value) or not value is Dictionary: return "response assault is not plain data"
	if value.is_empty(): return ""
	if not _exact(value, ["schema_version", "crime_event", "witness_rule", "witness_npc_ids", "accepted_attack_proof",
			"world_revision_before", "world_revision_after", "victim_actor_id"]) or typeof(value["schema_version"]) != TYPE_INT or value["schema_version"] != 1:
		return "response assault commit keys/version differ"
	if not participant_map_diagnostic(active.get("participant_map")).is_empty(): return "response map differs"
	if (value["victim_actor_id"] == "player" or not active["participant_map"].has(value["victim_actor_id"])) or value["witness_rule"] != WITNESS_RULE \
			or value["witness_npc_ids"] != [active["participant_map"][value["victim_actor_id"]]]:
		return "response affected-person identity differs"
	for key: String in ["world_revision_before", "world_revision_after"]:
		if not _sha(value[key]): return "response assault world pin differs"
	if value["world_revision_before"] == value["world_revision_after"]: return "response assault has no law transition"
	var crime: Variant = value["crime_event"]
	if not _exact(crime, ["instance_id", "crime_id", "tile_id", "day", "witnessed", "victim_faction", "wanted_delta"]) \
			or not _crime_instance(crime["instance_id"]) or crime["crime_id"] != "crime.assault" \
			or not _text(crime["tile_id"]) or not _ints(crime, ["day", "wanted_delta"]) or crime["day"] < 0 \
			or crime["wanted_delta"] < 0 or typeof(crime["witnessed"]) != TYPE_BOOL or not crime["witnessed"]:
		return "response crime event differs"
	if crime["victim_faction"] != null and (not _text(crime["victim_faction"]) \
			or not crime["victim_faction"].begins_with("faction.")): return "response victim faction differs"
	var proof: Variant = value["accepted_attack_proof"]
	if not _exact(proof, ["base_checkpoint_payload", "proposed_checkpoint_payload", "replay_segment", "segment_hash",
			"step_index", "event_index", "event"]) or not _payload(proof["base_checkpoint_payload"]) \
			or not _payload(proof["proposed_checkpoint_payload"]) or not proof["replay_segment"] is Dictionary \
			or proof["segment_hash"] != StateHash.of(proof["replay_segment"]) \
			or not _ints(proof, ["step_index", "event_index"]): return "response offense proof differs"
	var steps: Variant = proof["replay_segment"].get("steps")
	if not steps is Array or proof["step_index"] < 0 or proof["step_index"] >= steps.size(): return "response offense step differs"
	var step: Variant = steps[proof["step_index"]]
	if not step is Dictionary or not step.get("events") is Array or proof["event_index"] < 0 \
			or proof["event_index"] >= step["events"].size() or step["events"][proof["event_index"]] != proof["event"]:
		return "response offense event differs"
	var event: Variant = proof["event"]
	if not event is Dictionary or event.get("kind") != "civil_offense_recorded" \
			or event.get("victim_actor_id") != value["victim_actor_id"]:
		return "response offense is not a kernel-authorized affected person"
	return ""


static func assaults_diagnostic(first: Variant, additional: Variant, context: Dictionary) -> String:
	if not first is Dictionary or not additional is Array or additional.size() > 7: return "response assault chain shape differs"
	if first.is_empty():
		return "" if additional.is_empty() and context["world_revision_hash"] == context["source_origin_world_revision_hash"] else "empty response assault chain differs"
	var previous: String = context["source_origin_world_revision_hash"]
	var victims := {}
	var instances := {}
	for value: Variant in [first] + additional:
		var diagnostic := first_assault_diagnostic(value, context)
		if not diagnostic.is_empty(): return diagnostic
		if value["world_revision_before"] != previous or victims.has(value["victim_actor_id"]) \
				or instances.has(value["crime_event"]["instance_id"]): return "response assault order/uniqueness differs"
		victims[value["victim_actor_id"]] = true
		instances[value["crime_event"]["instance_id"]] = true
		previous = value["world_revision_after"]
	return "" if previous == context["world_revision_hash"] else "response assault final world pin differs"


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
			or battle_id != "rt.battle.local_civilian_v6_%06d" % r["attempt_seq"] or not _sha(r["outcome_hash"]) \
			or r["settlement_policy_version"] != POLICY_ID: return "civilian receipt identity differs"
	var p: Variant = r["receipt_payload"]
	if r["outcome_hash"] != StateHash.of(p): return "civilian receipt payload hash differs"
	if not _exact(p, RECEIPT_PAYLOAD_KEYS) or typeof(p["schema_version"]) != TYPE_INT or p["schema_version"] != 1 \
			or p["context_kind"] != CONTEXT_KIND or p["source_admission_id"] != SOURCE_ADMISSION_ID \
			or not participant_map_diagnostic(p["participant_map"]).is_empty() or p["npc_persistence"] != NPC_PERSISTENCE \
			or p["result"] not in ["player_win", "defeat", "draw", "timeout", "escape", "withdrawal"] \
			or p["civilian_mode"] not in ["local", "response", "pursuit"] \
			or not _ints(p, ["combat_tick", "combat_tick_limit", "battles_fought_before", "battles_fought_after"]) \
			or p["combat_tick"] < (0 if p["result"] == "withdrawal" else 1) or p["combat_tick_limit"] < 1 \
			or not _sha(p["checkpoint_state_hash"]): return "civilian receipt payload differs"
	var pins: Variant = p["source_pins"]
	if not _exact(pins, SOURCE_PIN_KEYS) or not _ints(pins, ["mapping_version", "ruleset_version", "seed"]) \
			or pins["mapping_version"] != 1 or pins["ruleset_version"] != 1 or pins["ruleset_id"] != RULESET_ID \
			or pins["scenario_id"] != SCENARIO_ID or pins["seed"] < 0 or pins["seed"] > 2147483647: return "civilian receipt source identity differs"
	for key: String in ["world_revision_hash", "source_origin_world_revision_hash", "setup_hash", "content_hash"]:
		if not _sha(pins[key]): return "civilian receipt source hash differs"
	var assault_context: Dictionary = pins.duplicate(true)
	assault_context["participant_map"] = p["participant_map"].duplicate(true)
	var diagnostic := assaults_diagnostic(p["first_assault_commit"], p["additional_assault_commits"], assault_context)
	if not diagnostic.is_empty(): return diagnostic
	if p["result"] == "withdrawal" and not p["first_assault_commit"].is_empty(): return "civilian withdrawal follows an assault"
	if p["first_assault_commit"].is_empty() and pins["world_revision_hash"] != pins["source_origin_world_revision_hash"]:
		return "unassaulted receipt world differs from origin"
	if p["battles_fought_before"] < 0 or p["battles_fought_before"] > INT64_MAX - 1 \
			or p["battles_fought_after"] != p["battles_fought_before"] + (1 if p["civilian_mode"] == "pursuit" or not p["first_assault_commit"].is_empty() else 0): return "civilian receipt battle count differs"
	if not _record(p["record_before"]) or not _same_dictionary(p["record_before"], p["record_after"]): return "civilian receipt farm record changed"
	var player: Variant = p["player"]
	if not _exact(player, PLAYER_KEYS) or not _ints(player, PLAYER_KEYS) \
			or player["hp_max_before"] < 1 or player["hp_max_after"] < 1 or player["hp_max_after"] > player["hp_max_before"] \
			or player["hp_before"] < 1 or player["hp_before"] > player["hp_max_before"] \
			or player["hp_after"] < 0 or player["hp_after"] > player["hp_max_after"] \
			or player["qi_max"] < 0 or player["qi_before"] < 0 or player["qi_after"] < 0 \
			or player["qi_before"] > player["qi_max"] or player["qi_after"] > player["qi_max"]: return "civilian receipt player caps differ"
	if not _downed(player["terminal_hp"], player["downed_tick"], p["combat_tick"]): return "response receipt actual terminal downing differs"
	var residents: Variant = p["residents"]
	var roles: Array = p["participant_map"].keys()
	roles.erase("player")
	if not _exact(residents, roles): return "pursuit terminal roster differs"
	for role: String in roles:
		var person: Variant = residents[role]
		if not _exact(person, RESIDENT_KEYS) or person["id"] != role or person["character_id"] != p["participant_map"][role] \
				or not _ints(person, ["hp", "hp_max", "qi", "qi_max", "downed_tick"]) \
				or person["hp_max"] < 1 or person["hp"] < 0 or person["hp"] > person["hp_max"] \
				or person["qi_max"] < 0 or person["qi"] < 0 or person["qi"] > person["qi_max"] \
				or not _downed(person["hp"], person["downed_tick"], p["combat_tick"]): return "pursuit terminal resources differ"
	if not p["response_settlement"] is Dictionary or not p["law_resolution"] is Dictionary:
		return "pursuit settlement is not data"
	var dto: Dictionary = p["response_settlement"]
	var mode: String = p["civilian_mode"]
	if dto.get("battle_id") != battle_id or dto.get("setup_hash") != pins["setup_hash"] or dto.get("player_pose") != p["return_context"]:
		return "persistent physical settlement pins differ"
	var captured := false
	if mode == "pursuit":
		if not Jobs.pursuit_terminal_export_valid(dto) or dto["actor_map"] != p["participant_map"] or dto["last_sighting_tick"] >= p["combat_tick"]:
			return "persistent pursuit export differs"
		var officer: Dictionary = residents.get("officer", {})
		if officer.is_empty(): return "persistent pursuit officer is missing"
		captured = player["terminal_hp"] == 0 and player["downed_tick"] >= 0 and officer["hp"] > 0 and officer["downed_tick"] == -1
		var disposition := "captured" if captured else ("officer_incapacitated" if officer["hp"] == 0 else "escaped")
		if dto["disposition"] != disposition: return "persistent pursuit disposition differs"
	elif mode == "response":
		if not Jobs.terminal_export_valid(dto) or dto.get("source_origin_world_revision_hash") != pins["source_origin_world_revision_hash"]:
			return "persistent physical report export differs"
		var expected_crime: String = "" if p["first_assault_commit"].is_empty() else p["first_assault_commit"]["crime_event"]["instance_id"]
		if dto["disposition"] != p["result"] or dto["crime_id"] != expected_crime: return "persistent report outcome/crime differs"
		for role: String in ["resident", "reporter", "officer"]:
			if dto["participant_map"][role] != p["participant_map"].get(role): return "persistent report person differs"
		for key: String in ["report_tick", "officer_engage_tick", "officer_capture_tick", "officer_self_defense_tick"]:
			if int(dto["progress"].get(key, -1)) >= p["combat_tick"]: return "persistent report has a future fact"
		captured = int(dto["progress"]["officer_capture_tick"]) >= 0
	else:
		if not Jobs.local_terminal_export_valid(dto) or dto["actor_map"] != p["participant_map"]: return "persistent local pose export differs"
	var lu_role := ""
	for actor_id: String in p["participant_map"]:
		if p["participant_map"][actor_id] == "npc.qinghe.lu_qing": lu_role = actor_id
	var expected_transition := "none" if lu_role.is_empty() else "town_recovery_episode" if residents[lu_role]["hp"] == 0 else "town_resource_consumption"
	if p["lu_resource_transition"] != expected_transition: return "persistent Lu transition meaning differs"
	var companion_diagnostic := companion_resources_diagnostic(p["companions_before"], p["companions_after"], p["participant_map"], residents, battle_id)
	if not companion_diagnostic.is_empty(): return companion_diagnostic
	var injury_diagnostic: String = resident_resources_diagnostic(p["resident_resources_before"],
		p["resident_resources_after"], p["recoveries_before"], p["recoveries_after"],
		p["participant_map"], residents, battle_id)
	if not injury_diagnostic.is_empty(): return injury_diagnostic
	var has_resident := false
	for actual_id: String in p["participant_map"].values():
		if Resources.NPC_IDS.has(actual_id): has_resident = true
	if p["resident_resource_transition"] != ("terminal_resources" if has_resident else "none"):
		return "injury resident transition meaning differs"
	var resolution: Dictionary = p["law_resolution"]
	if not _exact(resolution, ["captured", "wanted_before_hash", "wanted_after_hash", "law_heat_before", "law_heat_after"]) \
			or typeof(resolution["captured"]) != TYPE_BOOL or not _sha(resolution["wanted_before_hash"]) \
			or not _sha(resolution["wanted_after_hash"]) or not _ints(resolution, ["law_heat_before", "law_heat_after"]) \
			or resolution["law_heat_before"] < 0 or resolution["law_heat_before"] > 10000 \
			or resolution["law_heat_after"] < 0 or resolution["law_heat_after"] > 10000:
		return "response capture law result differs"
	if resolution["captured"] != captured: return "response capture proof differs"
	if not resolution["captured"] and (resolution["wanted_before_hash"] != resolution["wanted_after_hash"] \
			or resolution["law_heat_before"] != resolution["law_heat_after"]): return "uncaptured response claims a law resolution"
	if player["hp_after"] != (1 if resolution["captured"] and player["terminal_hp"] == 0 else player["terminal_hp"]):
		return "response persistent HP differs from exact terminal/capture floor"
	return _receipt_return_diagnostic(p)


static func participant_map_diagnostic(value: Variant) -> String:
	if not value is Dictionary or value.size() < 2 or value.size() > 9 or value.get("player") != "player": return "persistent participant map differs"
	var seen := {}
	var neutral_count := 0
	for role: Variant in value:
		if typeof(role) != TYPE_STRING: return "persistent actor key differs"
		if role == "player": continue
		var id: Variant = value[role]
		if typeof(id) != TYPE_STRING or id not in SUPPORTED_RESIDENT_IDS or seen.has(id): return "persistent actual person differs"
		seen[id] = true
		if role == "officer" and id != "npc.qinghe.lu_qing": return "persistent officer identity differs"
		elif role == "reporter" and id != "npc.qinghe.lin_wan": return "persistent reporter identity differs"
		elif role not in ["resident", "officer", "reporter"]:
			if not String(role).begins_with("resident_"): return "persistent actor role differs"
			neutral_count += 1
	for index in neutral_count:
		if not value.has("resident_%02d" % index): return "persistent bystander sequence differs"
	return ""


static func scene_binding_diagnostic(value: Variant, target_id: String) -> String:
	if not _exact(value, ["schema_version", "target_id", "site_id", "floor_id", "player_source_cell"]) \
			or typeof(value["schema_version"]) != TYPE_INT or value["schema_version"] != 2 \
			or value["target_id"] != target_id or target_id not in SUPPORTED_RESIDENT_IDS \
			or not _plane(value["site_id"], value["floor_id"]) or not _source_cell(value["player_source_cell"]):
		return "local civilian scene binding differs"
	return ""


static func return_context_diagnostic(value: Variant, _allow_escape: bool = false) -> String:
	if not _plain(value) or not _exact(value, ["schema_version", "screen", "tile_id", "site_id", "floor_id",
			"player_position_milli", "transition", "facing_row"]): return "local civilian return bookmark keys/data differ"
	if typeof(value["schema_version"]) != TYPE_INT or value["schema_version"] != 1 or value["screen"] != "town" \
			or value["tile_id"] != "tile.qinghe.town" or not _plane(value["site_id"], value["floor_id"]) \
			or typeof(value["facing_row"]) != TYPE_INT or value["facing_row"] < 0 or value["facing_row"] > 3:
		return "local civilian return bookmark identity/facing differs"
	var transitions: Array = ["none", "door_out"] if value["site_id"] == "street" else (
		["none", "door_in", "stairs_down"] if value["floor_id"] == "floor_1" else ["none", "stairs_up"])
	if value["transition"] not in transitions: return "local civilian return transition differs"
	var point: Variant = value["player_position_milli"]
	if not point is Array or point.size() != 2 or typeof(point[0]) != TYPE_INT or typeof(point[1]) != TYPE_INT \
			or point[0] < 0 or point[0] >= 2560000 or point[1] < 0 or point[1] >= 1792000:
		return "local civilian return fixed-point position differs"
	return ""


static func contact_diagnostic(value: Variant) -> String:
	if not _plain(value) or not _exact(value, ["ok", "eligible", "job_id", "job_hash", "officer_id", "crime_id", "officer_address", "player_pose", "day", "minute", "geometry_hash"]):
		return "pursuit contact descriptor differs"
	if typeof(value["ok"]) != TYPE_BOOL or not value["ok"] or typeof(value["eligible"]) != TYPE_BOOL or not value["eligible"] \
			or not _text(value["job_id"]) or not value["job_id"].begins_with("response.") \
			or not _sha(value["job_hash"]) or not _sha(value["geometry_hash"]) or value["officer_id"] != "npc.qinghe.lu_qing" \
			or not _crime_instance(value["crime_id"]) or not _address(value["officer_address"]) \
			or not _ints(value, ["day", "minute"]) or value["day"] < 0 or value["minute"] < 0 or value["minute"] >= 1440 \
			or not return_context_diagnostic(value["player_pose"]).is_empty(): return "pursuit contact identity/pose differs"
	return ""


static func _frozen_scene_diagnostic(setup: Dictionary, participants: Dictionary, bookmark: Dictionary) -> String:
	if setup.get("schema_version") != 1 or setup.get("mapping_version") != MAPPING_VERSION \
			or setup.get("source_admission_id") != SOURCE_ADMISSION_ID \
			or not _same_dictionary(setup.get("participant_map"), participants):
		return "local civilian frozen source identity/map differs"
	var binding: Variant = setup.get("scene_binding")
	var mode: Variant = setup.get("civilian_mode")
	if mode not in ["local", "response", "pursuit"]: return "persistent source mode differs"
	var target_role := "officer" if mode == "pursuit" else "resident"
	if not participants.has(target_role) or not scene_binding_diagnostic(binding, participants[target_role]).is_empty():
		return "local civilian frozen scene binding differs"
	if not _bookmark_matches_binding(bookmark, binding): return "local civilian opening bookmark differs from source cell"
	if not setup.get("pursuit_contact") is Dictionary: return "persistent contact is not data"
	if mode == "pursuit":
		if not contact_diagnostic(setup["pursuit_contact"]).is_empty() or setup["pursuit_contact"]["player_pose"] != bookmark:
			return "persistent pursuit physical contact differs"
	elif not setup["pursuit_contact"].is_empty(): return "nonpursuit source carries a pursuit contact"
	if mode == "response" and participants != {"player": "player", "resident": binding["target_id"], "reporter": "npc.qinghe.lin_wan", "officer": "npc.qinghe.lu_qing"}:
		return "persistent physical report roster differs"
	if mode == "local" and (participants.has("reporter") or participants.has("officer")): return "local roles claim a police response"
	if not Companion.is_valid(setup.get("companion_before")): return "persistent source companion preimage differs"
	if not Resources.is_valid(setup.get("resident_resources_before")) \
			or not Resources.recovery_rows_valid(setup.get("recoveries_before"), setup["resident_resources_before"]):
		return "injury frozen resident resources/recovery preimage differs"
	var geometry: Variant = setup.get("geometry_projection")
	if not geometry is Dictionary or geometry.get("site_id") != binding["site_id"] \
			or geometry.get("floor_id") != binding["floor_id"] or not _source_cell(geometry.get("origin")) \
			or not _ints(geometry, ["width", "height"]) or geometry["width"] < 1 or geometry["width"] > 32 \
			or geometry["height"] < 1 or geometry["height"] > 24 or geometry["width"] * geometry["height"] > 768 \
			or not geometry.get("starts") is Dictionary or not _exact(geometry["starts"], participants.keys()):
		return "local civilian frozen geometry/plane differs"
	var terrain: Variant = geometry.get("terrain")
	if not terrain is Array or terrain.size() != geometry["height"]: return "local civilian source terrain differs"
	for row: Variant in terrain:
		if typeof(row) != TYPE_STRING or row.length() != geometry["width"]: return "local civilian source row differs"
		for index in range(row.length()):
			if row.substr(index, 1) not in [".", "#"]: return "local civilian source terrain has a synthetic cell"
	for role: String in participants:
		var start: Variant = geometry["starts"][role]
		if not _exact(start, ["source_cell", "cell"]) or not _source_cell(start["source_cell"]) \
				or not _local_cell(start["cell"], geometry["width"], geometry["height"]):
			return "local civilian source start differs"
		var cell: Array = start["cell"]
		if start["source_cell"] != [int(geometry["origin"][0]) + int(cell[0]), int(geometry["origin"][1]) + int(cell[1])] \
				or String(terrain[cell[1]]).substr(cell[0], 1) != ".": return "local civilian source start translation differs"
	if geometry["starts"]["player"]["source_cell"] != binding["player_source_cell"]:
		return "local civilian participants differ from actual source starts"
	var source_geometry: Variant = setup.get("source_geometry")
	var reserved: Variant = setup.get("reserved_bodies")
	if not source_geometry is Dictionary or not reserved is Dictionary or source_geometry.get("origin") != geometry["origin"] \
			or source_geometry.get("width") != geometry["width"] or source_geometry.get("height") != geometry["height"] \
			or not source_geometry.get("terrain") is Array: return "persistent source geometry provenance differs"
	var collision: Array = source_geometry["terrain"].duplicate()
	if collision.size() != geometry["height"]: return "persistent original terrain height differs"
	for row: Variant in collision:
		if typeof(row) != TYPE_STRING or row.length() != geometry["width"]: return "persistent original terrain row differs"
	for id: Variant in reserved:
		var body: Variant = reserved[id]
		if id not in SUPPORTED_RESIDENT_IDS or participants.values().has(id) or not _exact(body, ["id", "life", "source_cell", "cell", "presence"]) \
				or body["id"] != id or body["presence"] != ("recovering" if id == "npc.qinghe.lu_qing" else "unconscious") or not body["life"] is Dictionary \
				or body["life"].get("id") != id or body["life"].get("cell") != body["source_cell"] \
				or body["life"].get("site_id") != binding["site_id"] or body["life"].get("floor_id") != binding["floor_id"] \
				or not _local_cell(body["cell"], geometry["width"], geometry["height"]) \
				or body["source_cell"] != [int(geometry["origin"][0]) + int(body["cell"][0]), int(geometry["origin"][1]) + int(body["cell"][1])]:
			return "persistent reserved body differs from actual noncombat presence"
		var cell: Array = body["cell"]
		if String(collision[cell[1]]).substr(cell[0], 1) != ".": return "reserved body is not source ground"
		if id == "npc.qinghe.lu_qing":
			if setup["companion_before"]["lu_qing"]["phase"] != "rest_required": return "reserved Lu is not recovering"
		elif setup["resident_resources_before"]["residents"][id]["hp"] != 0 \
				or setup["recoveries_before"].get(id, {}).get("phase") != "unconscious":
			return "reserved resident is not actually unconscious"
		collision[cell[1]] = String(collision[cell[1]]).substr(0, cell[0]) + "#" + String(collision[cell[1]]).substr(cell[0] + 1)
	if collision != terrain: return "persistent collision differs from source terrain and actual reserved bodies"
	var roles: Array = participants.keys()
	roles.erase("player")
	var roster: Variant = setup.get("source_participants")
	if not _exact(roster, roles): return "pursuit actual roster differs"
	for role: String in roles:
		var person: Variant = roster[role]
		if not _exact(person, ["id", "life", "npc_source", "npc_loadout", "combat_profile", "source_setup_hash"]) \
				or person["id"] != participants[role] or not _sha(person["source_setup_hash"]) \
				or not person["life"] is Dictionary or person["life"].get("id") != participants[role] \
				or person["life"].get("cell") != geometry["starts"][role]["source_cell"] \
				or person["life"].get("site_id") != binding["site_id"] or person["life"].get("floor_id") != binding["floor_id"] \
				or not person["npc_source"] is Dictionary or person["npc_source"].get("id") != participants[role]:
			return "pursuit actual participant identity/pose differs"
	var scenario: Variant = setup.get("scenario")
	if not scenario is Dictionary or scenario.get("width") != geometry["width"] or scenario.get("height") != geometry["height"] \
			or not scenario.get("units") is Array or scenario["units"].size() != participants.size():
		return "local civilian frozen scenario geometry differs"
	var seen_units := {}
	for unit: Variant in scenario["units"]:
		if not unit is Dictionary or not participants.has(unit.get("unit_id")) or seen_units.has(unit["unit_id"]):
			return "pursuit frozen scenario actor differs"
		var role: String = unit["unit_id"]
		if unit.get("cell") != geometry["starts"][role]["cell"]: return "pursuit frozen scenario start differs"
		seen_units[role] = true
		if participants[role] == "npc.qinghe.lu_qing":
			var lu: Dictionary = setup["companion_before"]["lu_qing"]
			if lu["phase"] != "ready" or lu["hp"] <= 0 or not unit.get("stats") is Dictionary: return "persistent Lu is not combat available"
			for key: String in ["hp", "hp_max", "qi", "qi_max"]:
				if unit["stats"].get(key) != lu[key]: return "persistent Lu opening resources differ"
		elif role != "player":
			var owned: Dictionary = Resources.facts(setup["resident_resources_before"], participants[role])
			if owned.is_empty() or owned["hp"] <= 0 or not unit.get("stats") is Dictionary:
				return "injury resident is not combat available"
			for key: String in ["hp", "hp_max", "qi", "qi_max"]:
				if unit["stats"].get(key) != owned[key]: return "injury opening resources differ"
	var exits: Variant = setup.get("authorized_exits")
	if not exits is Array: return "local civilian authorized exits differ"
	var expected: Array = terrain.duplicate()
	var seen := {}
	for exit: Variant in exits:
		if not _exit_record(exit) or not _local_cell(exit["cell"], geometry["width"], geometry["height"]):
			return "local civilian exit record differs"
		var cell: Array = exit["cell"]
		var key := "%d,%d" % [cell[0], cell[1]]
		if seen.has(key) or exit["from"]["site_id"] != binding["site_id"] or exit["from"]["floor_id"] != binding["floor_id"] \
				or exit["from"]["cell"] != [int(geometry["origin"][0]) + int(cell[0]), int(geometry["origin"][1]) + int(cell[1])] \
				or String(terrain[cell[1]]).substr(cell[0], 1) != ".": return "local civilian exit translation/uniqueness differs"
		seen[key] = true
		expected[cell[1]] = String(expected[cell[1]]).substr(0, cell[0]) + "E" + String(expected[cell[1]]).substr(cell[0] + 1)
	if scenario.get("terrain") != expected: return "local civilian scenario exit cells differ from authorized source"
	return ""


static func _receipt_return_diagnostic(payload: Dictionary) -> String:
	var binding: Variant = payload["scene_binding"]
	var target_role := "officer" if payload["civilian_mode"] == "pursuit" else "resident"
	if not payload["participant_map"].has(target_role) or not scene_binding_diagnostic(binding, payload["participant_map"][target_role]).is_empty():
		return "local civilian receipt scene binding differs"
	var evidence: Variant = payload["return_evidence"]
	if not _exact(evidence, ["schema_version", "origin_bookmark", "terminal_source_cell", "authorized_exit"]) \
			or typeof(evidence["schema_version"]) != TYPE_INT or evidence["schema_version"] != 1 \
			or not _source_cell(evidence["terminal_source_cell"]) \
			or not return_context_diagnostic(evidence["origin_bookmark"]).is_empty() \
			or not _bookmark_matches_binding(evidence["origin_bookmark"], binding):
		return "local civilian receipt return evidence differs"
	var returned: Variant = payload["return_context"]
	if not return_context_diagnostic(returned).is_empty(): return "local civilian receipt return bookmark differs"
	var exit: Variant = evidence["authorized_exit"]
	if not exit is Dictionary: return "local civilian receipt exit evidence differs"
	if payload["result"] == "withdrawal":
		return "" if exit.is_empty() and returned == evidence["origin_bookmark"] else "local civilian withdrawal lost opening bookmark"
	if payload["result"] != "escape":
		if not exit.is_empty() or returned["site_id"] != binding["site_id"] or returned["floor_id"] != binding["floor_id"] \
				or returned["transition"] != "none" or not _at_center(returned, evidence["terminal_source_cell"]):
			return "local civilian terminal return left the actual source cell"
		return ""
	if not _exit_record(exit) or exit["from"]["site_id"] != binding["site_id"] or exit["from"]["floor_id"] != binding["floor_id"] \
			or exit["from"]["cell"] != evidence["terminal_source_cell"] or returned["site_id"] != exit["to"]["site_id"] \
			or returned["floor_id"] != exit["to"]["floor_id"] or not _at_center(returned, exit["to"]["cell"]):
		return "local civilian escape did not use its source-admitted physical destination"
	var transition := "door_out" if exit["policy"] == "reciprocal_door_v1" else "none"
	return "" if returned["transition"] == transition else "local civilian escape transition differs"


static func _exit_record(value: Variant) -> bool:
	if not _exact(value, ["id", "policy", "cell", "from", "to", "direction"]) or not _text(value["id"]) \
			or value["policy"] not in ["reciprocal_door_v1", "local_disengage_v1"] \
			or not _local_cell(value["cell"], 32, 24) or not _address(value["from"]) or not _address(value["to"]) \
			or not value["direction"] is Array or value["direction"].size() != 2 \
			or typeof(value["direction"][0]) != TYPE_INT or typeof(value["direction"][1]) != TYPE_INT:
		return false
	if value["direction"] != [int(value["to"]["cell"][0]) - int(value["from"]["cell"][0]),
		int(value["to"]["cell"][1]) - int(value["from"]["cell"][1])]: return false
	if value["policy"] == "reciprocal_door_v1":
		return value["from"]["site_id"] != "street" and value["to"]["site_id"] == "street" \
			and value["to"]["floor_id"] == "exterior"
	return value["from"]["site_id"] == "street" and value["to"]["site_id"] == "street" \
		and value["from"]["floor_id"] == "exterior" and value["to"]["floor_id"] == "exterior" \
		and value["direction"] in [[0, -1], [1, 0], [0, 1], [-1, 0]]


static func _bookmark_matches_binding(bookmark: Dictionary, binding: Dictionary) -> bool:
	if bookmark["site_id"] != binding["site_id"] or bookmark["floor_id"] != binding["floor_id"]: return false
	@warning_ignore("integer_division")
	var cell := [int(bookmark["player_position_milli"][0]) / 16000, int(bookmark["player_position_milli"][1]) / 16000]
	return cell == binding["player_source_cell"]


static func _at_center(bookmark: Dictionary, cell: Array) -> bool:
	return bookmark["player_position_milli"] == [int(cell[0]) * 16000 + 8000, int(cell[1]) * 16000 + 8000]


static func _source_cell(value: Variant) -> bool:
	return _local_cell(value, 160, 112)


static func _local_cell(value: Variant, width: int, height: int) -> bool:
	return value is Array and value.size() == 2 and typeof(value[0]) == TYPE_INT and typeof(value[1]) == TYPE_INT \
		and value[0] >= 0 and value[0] < width and value[1] >= 0 and value[1] < height


static func _plane(site: Variant, floor: Variant) -> bool:
	return typeof(site) == TYPE_STRING and typeof(floor) == TYPE_STRING and (
		(site == "street" and floor == "exterior") or (site.begins_with("qinghe.") and floor in ["floor_1", "floor_2"]))


static func _address(value: Variant) -> bool:
	return _exact(value, ["site_id", "floor_id", "cell"]) and _plane(value["site_id"], value["floor_id"]) \
		and _source_cell(value["cell"])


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


## Historical receipt arithmetic only; the transaction separately replays the source.
static func companion_resources_diagnostic(before: Variant, after: Variant, actors: Dictionary,
		residents: Dictionary, battle_id: String) -> String:
	var endpoints_diagnostic: String = _terminal_residents_diagnostic(actors, residents)
	if not endpoints_diagnostic.is_empty(): return endpoints_diagnostic
	if not Companion.is_valid(before) or not Companion.is_valid(after): return "persistent companion grammar differs"
	var lu_actor := ""
	for actor: String in actors:
		if actors[actor] == "npc.qinghe.lu_qing": lu_actor = actor
	if lu_actor.is_empty(): return "" if before == after else "absent Lu resources changed"
	var expected: Dictionary = before.duplicate(true)
	var row: Dictionary = before["lu_qing"]
	var endpoint: Variant = residents.get(lu_actor)
	if row["phase"] != "ready" or row["hp"] <= 0 or not endpoint is Dictionary: return "persistent Lu endpoint is missing"
	if endpoint.get("hp_max") != row["hp_max"] or endpoint.get("qi_max") != row["qi_max"]: return "persistent Lu endpoint caps differ"
	expected["lu_qing"]["hp"] = endpoint["hp"]
	expected["lu_qing"]["qi"] = endpoint["qi"]
	expected["lu_qing"]["last_battle_id"] = battle_id
	expected["lu_qing"]["phase"] = "rest_required" if endpoint["hp"] == 0 else "ready"
	# A first Town knockdown creates only a recovery-episode handle, not a
	# historical invitation/departure or a healed/revived resource.
	if endpoint["hp"] == 0 and row["assignment_id"].is_empty():
		if before["next_assignment_seq"] >= Companion.INT64_MAX: return "recovery episode sequence would overflow"
		expected["lu_qing"]["assignment_id"] = Companion.assignment_id(before["next_assignment_seq"])
		expected["next_assignment_seq"] += 1
	return "" if after == expected else "persistent Lu resources differ from exact terminal endpoint"


## Shape/arithmetic proof for the new seven-person endpoint; source replay is
## still required by the owning transaction before this historical receipt exists.
static func resident_resources_diagnostic(before: Variant, after: Variant, recoveries_before: Variant,
		recoveries_after: Variant, actors: Dictionary, residents: Dictionary, battle_id: String) -> String:
	var endpoints_diagnostic: String = _terminal_residents_diagnostic(actors, residents)
	if not endpoints_diagnostic.is_empty(): return endpoints_diagnostic
	if not Resources.is_valid(before) or not Resources.is_valid(after) \
			or not Resources.recovery_rows_valid(recoveries_before, before) \
			or not Resources.recovery_rows_valid(recoveries_after, after):
		return "injury resource/recovery grammar differs"
	var endpoints := {}
	for role: String in actors:
		var actual_id: String = actors[role]
		if not Resources.NPC_IDS.has(actual_id): continue
		if not residents.has(role): return "injury resident endpoint missing"
		var endpoint: Dictionary = {}
		for key: String in ["hp", "hp_max", "qi", "qi_max", "downed_tick"]:
			endpoint[key] = residents[role].get(key)
		endpoints[actual_id] = endpoint
	var planned: Dictionary = Resources.plan_terminal(before, recoveries_before, endpoints, battle_id)
	if not planned.get("ok", false) or planned["resources"] != after or planned["recoveries"] != recoveries_after:
		return "injury resource/recovery receipt differs from exact terminal endpoints"
	return ""


## These public resource diagnostics also accept direct World-owned calls.
## Reject malformed full endpoint rows before indexing them. A receipt's
## combat_tick additionally bounds downed_tick in receipt_diagnostic above.
static func _terminal_residents_diagnostic(actors: Dictionary, residents: Dictionary) -> String:
	if not _plain(actors) or not _plain(residents) or not participant_map_diagnostic(actors).is_empty():
		return "injury terminal participant map/data differs"
	var roles: Array = actors.keys()
	roles.erase("player")
	if not _exact(residents, roles): return "injury terminal endpoint roster differs"
	for role: String in roles:
		var row: Variant = residents[role]
		if not _exact(row, RESIDENT_KEYS) or row["id"] != role or row["character_id"] != actors[role] \
				or not _ints(row, ["hp", "hp_max", "qi", "qi_max", "downed_tick"]) \
				or row["hp_max"] < 1 or row["hp"] < 0 or row["hp"] > row["hp_max"] \
				or row["qi_max"] < 0 or row["qi"] < 0 or row["qi"] > row["qi_max"] \
				or (row["hp"] == 0) != (row["downed_tick"] >= 0) or row["downed_tick"] < -1:
			return "injury terminal endpoint shape, identity or resources differ"
	return ""
