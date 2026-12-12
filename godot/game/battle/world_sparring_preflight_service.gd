class_name WorldSparringPreflightService
extends RefCounted
## Game-layer adapter that gathers the pinned RT inputs for the read-only B01
## source inspection. It never creates an RT battle or grants runtime authority.

const RT_CONTENT_DIR := "res://labs/combat_rt_lab/data/rt18_causeway_demo_v2"
const SKILL_CANDIDATE_PATH := \
	"res://game/battle/data/rt_world_sparring_skill_candidates_v1.json"
const DECK_CANDIDATE_PATH := \
	"res://game/battle/data/rt_world_sparring_deck_candidates_v1.json"
const SnapshotCodec := preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")


## Game-layer bridge for the host's pending-save transaction. This verifies the
## serialized RT checkpoint's own pins; content loading and restore remain a
## separate explicit step before the session becomes interactive.
static func inspect_checkpoint_payload(serialized: String) -> Dictionary:
	return SnapshotCodec.inspect_checkpoint(serialized)


static func inspect_duel(world_state: Variant, source_setup: Variant,
		legacy_libs: Dictionary, item_defs: Dictionary) -> Dictionary:
	var rt_content_value: Variant = RtContentLoader.load_directory(RT_CONTENT_DIR)
	var rt_content: Dictionary = rt_content_value if rt_content_value is Dictionary else {}
	var candidate_catalog := _load_skill_candidate_catalog()
	var deck_candidate_catalog := _load_deck_candidate_catalog()
	var source_arena := BattleAssembler.load_arena(WorldSparringMapper.SOURCE_TOPOLOGY_ID)
	var authored_arena := BattleAssembler.load_arena(
		WorldSparringGeometryProjection.AUTHORED_TOPOLOGY_ID)
	return WorldSparringMapper.inspect_duel(world_state, source_setup, legacy_libs,
		item_defs, String(rt_content.get("content_hash", "")), candidate_catalog,
		deck_candidate_catalog, source_arena, authored_arena)


static func _load_skill_candidate_catalog() -> Dictionary:
	var file := FileAccess.open(SKILL_CANDIDATE_PATH, FileAccess.READ)
	if file == null:
		return _invalid_candidate_catalog("candidate catalog is unavailable")
	var parsed := JSON.new()
	if parsed.parse(file.get_as_text()) != OK or not (parsed.data is Dictionary):
		return _invalid_candidate_catalog("candidate catalog is not valid JSON object data")
	return (parsed.data as Dictionary).duplicate(true)


static func _invalid_candidate_catalog(detail: String) -> Dictionary:
	return {"schema_version": -1, "status": "unavailable", "not_runtime_content": false,
		"profiles": [], "load_error": detail}


static func _load_deck_candidate_catalog() -> Dictionary:
	var file := FileAccess.open(DECK_CANDIDATE_PATH, FileAccess.READ)
	if file == null:
		return _invalid_deck_candidate_catalog("candidate deck catalog is unavailable")
	var parsed := JSON.new()
	if parsed.parse(file.get_as_text()) != OK or not (parsed.data is Dictionary):
		return _invalid_deck_candidate_catalog("candidate deck catalog is not valid JSON object data")
	return (parsed.data as Dictionary).duplicate(true)


static func _invalid_deck_candidate_catalog(detail: String) -> Dictionary:
	return {"schema_version": -1, "status": "unavailable", "not_runtime_content": false,
		"builds": [], "opponents": [], "load_error": detail}
