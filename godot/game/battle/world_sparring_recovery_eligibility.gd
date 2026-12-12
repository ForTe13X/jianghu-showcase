class_name WorldSparringRecoveryEligibility
extends RefCounted
## A saved reducer lineage is recoverable by Main, but does not by itself prove
## that the frozen duel came from an approved Qinghe world encounter.

const WorldState = preload("res://labs/skeleton_lab/game_state.gd")
const APPROVAL_ID := "qinghe_rival_source_v1"
const DESCRIPTOR_PINS: Array[String] = [
	"context_kind", "encounter_id", "participant_map", "player_actor_id",
	"world_revision_hash", "mapping_version", "setup_hash", "ruleset_id",
	"ruleset_version", "content_hash", "content_directory", "scenario_id",
	"return_context",
]


## The code-owned source approval seam. There is no approved production B01
## setup or authoritative alley geometry yet, so no saved attempt may be
## offered as a player-facing world-sparring Resume today. A future producer
## must derive these exact pins from its approved source setup, not from the
## active record it is asked to authorize.
static func approved_source_descriptor(_world_state: Dictionary) -> Dictionary:
	return {}


static func can_offer_resume(world_state: Dictionary) -> bool:
	return matches_approved_descriptor(world_state,
		approved_source_descriptor(world_state))


## Public for a focused descriptor contract test. Main always calls the
## code-owned can_offer_resume path; a caller-supplied descriptor cannot grant
## authority to the Menu or session mount.
static func matches_approved_descriptor(world_state: Dictionary,
		descriptor: Dictionary) -> bool:
	if descriptor.size() != DESCRIPTOR_PINS.size() + 1 \
			or String(descriptor.get("approval_id", "")) != APPROVAL_ID \
			or not WorldState.is_valid(world_state):
		return false
	var active: Dictionary = world_state[WorldState.ACTIVE_BATTLE_KEY]
	if active.is_empty() or int(active.get("schema_version", 0)) \
			!= WorldState.RT_ACTIVE_BATTLE_SCHEMA_VERSION:
		return false
	for key: String in DESCRIPTOR_PINS:
		if not descriptor.has(key) \
				or StateHash.of(descriptor[key]) != StateHash.of(active[key]):
			return false
	return true
