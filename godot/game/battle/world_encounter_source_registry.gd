class_name WorldEncounterSourceRegistry
extends RefCounted
## Code-owned ordinary source dispatch. GameState validates shapes without
## importing this registry, since source admission itself validates GameState.

const WorldState = preload("res://labs/skeleton_lab/game_state.gd")
const Admission = preload("res://game/battle/d01_world_encounter_source_admission.gd")
const AdmissionV2 = preload("res://game/battle/d01_world_encounter_source_admission_v2.gd")
const AdmissionV3 = preload("res://game/battle/d01_world_encounter_source_admission_v3.gd")
const RichInventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Rewards = preload("res://game/battle/world_encounter_reward_policy.gd")
const DESCRIPTOR_PINS: Array[String] = ["context_kind", "trigger_id", "encounter_id",
	"source_admission_id", "participant_map", "player_actor_id", "world_revision_hash",
	"mapping_version", "setup_hash", "ruleset_id", "ruleset_version", "content_hash",
	"content_directory", "scenario_id", "return_context", "reward_snapshot", "frozen_cost_policy"]


## New starts use the actual owning inventory/build pair. Never upgrade while
## loading or replace a historical persisted source with the current default.
static func plan_start(world_state: Dictionary,
		trigger_id: String = WorldState.RT_ORDINARY_TRIGGER_ID) -> Dictionary:
	if not WorldState.is_valid(world_state):
		return _failed("ordinary start world is invalid")
	if RichInventory.is_valid(world_state[WorldState.INVENTORY_KEY]):
		return AdmissionV3.plan_start(world_state, trigger_id)
	return AdmissionV2.plan_start(world_state, trigger_id)


static func build_opening(world_state: Dictionary, request: Dictionary,
		battle_id: String, seed: int) -> Dictionary:
	match String(request.get("source_admission_id", "")):
		WorldState.RT_ORDINARY_SOURCE_ADMISSION_ID:
			return Admission.build_opening(world_state, request, battle_id, seed)
		WorldState.RT_ORDINARY_SOURCE_ADMISSION_V2_ID:
			return AdmissionV2.build_opening(world_state, request, battle_id, seed)
		WorldState.RT_ORDINARY_SOURCE_ADMISSION_V3_ID:
			return AdmissionV3.build_opening(world_state, request, battle_id, seed)
	return _failed("ordinary opening has an unknown explicit source identity")


static func _content_for_setup(world_state: Dictionary, source_id: String,
		setup: Dictionary) -> Dictionary:
	match source_id:
		WorldState.RT_ORDINARY_SOURCE_ADMISSION_ID:
			return Admission.content_for_setup(world_state, setup)
		WorldState.RT_ORDINARY_SOURCE_ADMISSION_V2_ID:
			return AdmissionV2.content_for_setup(world_state, setup)
		WorldState.RT_ORDINARY_SOURCE_ADMISSION_V3_ID:
			return AdmissionV3.content_for_setup(world_state, setup)
	return _failed("ordinary pending has an unknown explicit source identity")


static func describe_pending(world_state: Dictionary) -> Dictionary:
	if not WorldState.is_valid(world_state):
		return _failed("ordinary pending world state is invalid")
	var active: Dictionary = world_state[WorldState.ACTIVE_BATTLE_KEY]
	if active.is_empty() or int(active["schema_version"]) != WorldState.RT_ORDINARY_ACTIVE_BATTLE_SCHEMA_VERSION:
		return _failed("pending attempt is not an approved ordinary source variant")
	var source_id := String(active["source_admission_id"])
	var identity := WorldState.rt_ordinary_source_identity(source_id)
	if identity.is_empty():
		return _failed("pending attempt has an unknown ordinary source identity")
	# This producer independently assembles source stats, equipment, statuses,
	# definitions, geometry and actors. Hashing the supplied setup is insufficient.
	var prepared := _content_for_setup(world_state, source_id, active["setup_snapshot"])
	if not bool(prepared.get("ok", false)):
		return _failed("ordinary source rebuild failed: %s" % prepared.get("diagnostic", ""))
	var reward: Dictionary = Rewards.matches_snapshot(String(active["trigger_id"]), active["reward_snapshot"])
	if not bool(reward.get("ok", false)):
		return _failed(String(reward.get("diagnostic", "ordinary reward source is unavailable")))
	var scenario: Dictionary = active["setup_snapshot"]["scenario"]
	var descriptor: Dictionary = {"context_kind": WorldState.RT_ORDINARY_CONTEXT_KIND,
		"trigger_id": WorldState.RT_ORDINARY_TRIGGER_ID, "encounter_id": WorldState.RT_ORDINARY_ENCOUNTER_ID,
		"source_admission_id": source_id,
		"participant_map": Admission.PARTICIPANT_MAP.duplicate(), "player_actor_id": "player",
		"world_revision_hash": WorldState.rt_battle_world_revision_hash(world_state),
		"mapping_version": identity["mapping_version"], "setup_hash": String(prepared["setup_hash"]),
		"ruleset_id": identity["ruleset_id"], "ruleset_version": identity["ruleset_version"],
		"content_hash": String(prepared["content"]["content_hash"]), "content_directory": identity["content_directory"],
		"scenario_id": String(scenario["id"]),
		"return_context": {"screen_id": "world", "tile_id": "tile.qinghe.mass_grave"},
		"reward_snapshot": reward["reward_snapshot"].duplicate(true),
		"frozen_cost_policy": WorldState.rt_ordinary_frozen_cost_policy()}
	for key: String in DESCRIPTOR_PINS:
		if StateHash.of(descriptor[key]) != StateHash.of(active[key]):
			return _failed("ordinary pending source pin changed: %s" % key)
	_freeze_tree(descriptor)
	return {"ok": true, "descriptor": descriptor, "content": prepared["content"], "diagnostic": ""}


static func prepare_pending_content(world_state: Dictionary) -> Dictionary:
	return describe_pending(world_state)


## Derive every replay base/source pin from the active record. New content never
## substitutes for a historical pending checkpoint with the old source identity.
static func verify_checkpoint_submission(world_state: Dictionary,
		proposed_checkpoint: String, segment: Variant) -> Dictionary:
	var prepared := describe_pending(world_state)
	if not bool(prepared.get("ok", false)):
		return prepared
	var active: Dictionary = world_state[WorldState.ACTIVE_BATTLE_KEY]
	match String(active["source_admission_id"]):
		WorldState.RT_ORDINARY_SOURCE_ADMISSION_ID:
			return Admission.verify_checkpoint_submission(world_state, active["setup_snapshot"],
				String(active["checkpoint_payload"]), proposed_checkpoint, segment)
		WorldState.RT_ORDINARY_SOURCE_ADMISSION_V2_ID:
			return AdmissionV2.verify_checkpoint_submission(world_state, active["setup_snapshot"],
				String(active["checkpoint_payload"]), proposed_checkpoint, segment)
		WorldState.RT_ORDINARY_SOURCE_ADMISSION_V3_ID:
			return AdmissionV3.verify_checkpoint_submission(world_state, active["setup_snapshot"],
				String(active["checkpoint_payload"]), proposed_checkpoint, segment)
	return _failed("ordinary checkpoint has an unknown explicit source identity")


static func can_offer_resume(world_state: Dictionary) -> bool:
	return bool(describe_pending(world_state).get("ok", false))


static func _freeze_tree(value: Variant) -> void:
	if typeof(value) == TYPE_DICTIONARY:
		for item: Variant in value.values():
			_freeze_tree(item)
		value.make_read_only()
	elif typeof(value) == TYPE_ARRAY:
		for item: Variant in value:
			_freeze_tree(item)
		value.make_read_only()


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "descriptor": {}, "content": {}, "diagnostic": reason}
