extends SceneTree
## Reproducible B01 draft-offer audit through the production RT content loader/factory.

const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const CONTENT_DIR := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1"
const OUTPUT_PATH := "res://reports/next_stage/b01/b01_deck_offer_distribution_20261007.json"
const HASHED_SOURCE_PATHS: Array[String] = [
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/rulesets.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/skills.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/decks.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/scenarios.json",
	"res://labs/combat_rt_lab/runtime/rt_content_loader.gd",
	"res://labs/combat_rt_lab/runtime/rt_deck_def.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_factory.gd",
	"res://labs/combat_rt_lab/runtime/deck_rules.gd",
	"res://reports/next_stage/b01/deck_offer_profile_runner.gd",
]
const SCENARIO_IDS: Array[String] = [
	"rt.scenario.b01_world_duel_baseline_timing",
	"rt.scenario.b01_world_duel_control_timing",
]
const ACTOR_IDS: Array[String] = ["world_player", "rival"]
const SEED_START := 1
const SEED_END := 2048
const PREVIEW_SEED := 71000
const BATTLE_ID := "rt.battle.b01_deck_offer_profile"

var _errors: Array[String] = []


func _initialize() -> void:
	var content_value: Variant = ContentLoader.load_directory(CONTENT_DIR)
	if typeof(content_value) != TYPE_DICTIONARY:
		_errors.append("B01 experiment bundle did not load through RtContentLoader")
		_finish({})
		return
	var content: Dictionary = content_value
	var scenario_profiles: Array[Dictionary] = []
	for scenario_id: String in SCENARIO_IDS:
		var profile := _profile_scenario(content, scenario_id)
		if profile.is_empty():
			_errors.append("scenario profile failed: " + scenario_id)
		else:
			scenario_profiles.append(profile)
	var source_hashes: Array[Dictionary] = []
	for source_path: String in HASHED_SOURCE_PATHS:
		var source_hash := _sha256(source_path)
		if source_hash.is_empty():
			_errors.append("could not hash audit input: " + source_path)
		source_hashes.append({"path": "godot/" + source_path.trim_prefix("res://"),
			"sha256": source_hash})
	var version_info: Dictionary = Engine.get_version_info()
	var ruleset_ids: Array = content.get("rulesets", {}).keys()
	ruleset_ids.sort()
	var result := {
		"schema_version": 1,
		"status": "detached_candidate_offer_audit",
		"capture_engine": String(version_info.get("string", "")),
		"ruleset_ids": ruleset_ids,
		"content_directory": CONTENT_DIR,
		"candidate_content_hash": String(content.get("content_hash", "")),
		"source_hashes": source_hashes,
		"battle_id": BATTLE_ID,
		"seed_range_inclusive": [SEED_START, SEED_END],
		"seed_count_per_scenario": SEED_END - SEED_START + 1,
		"preview_seed": PREVIEW_SEED,
		"scenarios": scenario_profiles,
		"audit_rules": {
			"runtime_path": "RtContentLoader.load_directory -> RtBattleFactory.begin -> RtDeckRules.initialize_actor",
			"offer_size": "min(ruleset.draft_offer_size, authored deck card count)",
			"opening_core": "RtDeckDef uses its first authored card instance; DeckRules places it first in every opening offer",
			"meaning": "deterministic seed sample over the actual initializer; not a probability claim or balance test",
			"draft_cadence": "600 RT ticks remains an inherited candidate value and is not changed or validated here",
			"limits": ["Seed sample covers only 1..2048 plus the displayed seed 71000.",
				"Does not model player choices, later draft rounds, combat outcomes, or balance."]
		},
		"errors": _errors.duplicate(),
		"ok": _errors.is_empty(),
	}
	_finish(result)


func _profile_scenario(content: Dictionary, scenario_id: String) -> Dictionary:
	var actors: Dictionary = {}
	for world_seed in range(SEED_START, SEED_END + 1):
		var state_value: Variant = BattleFactory.begin(content, scenario_id, BATTLE_ID, world_seed)
		if typeof(state_value) != TYPE_DICTIONARY:
			_errors.append("BattleFactory rejected %s seed %d" % [scenario_id, world_seed])
			return {}
		var state: Dictionary = state_value
		for actor_id: String in ACTOR_IDS:
			if not state.get("actors", {}).has(actor_id):
				_errors.append("scenario %s lacks actor %s" % [scenario_id, actor_id])
				return {}
			var actor: Dictionary = state["actors"][actor_id]
			var deck_state: Dictionary = actor["deck_state"]
			if not actors.has(actor_id):
				actors[actor_id] = _new_actor_profile(actor, deck_state, state)
			_record_offer(actors[actor_id], deck_state, world_seed)
	var preview_value: Variant = BattleFactory.begin(content, scenario_id, BATTLE_ID, PREVIEW_SEED)
	if typeof(preview_value) != TYPE_DICTIONARY:
		_errors.append("BattleFactory rejected preview seed for " + scenario_id)
		return {}
	var preview_state: Dictionary = preview_value
	for actor_id: String in ACTOR_IDS:
		var actor_profile: Dictionary = actors[actor_id]
		var deck_state: Dictionary = preview_state["actors"][actor_id]["deck_state"]
		var skill_by_instance: Dictionary = deck_state["skill_by_instance"]
		var preview_skills: Array[String] = []
		for instance_value in deck_state["candidates"]:
			preview_skills.append(String(skill_by_instance[String(instance_value)]))
		actor_profile["preview_seed_offer_instances"] = deck_state["candidates"].duplicate()
		actor_profile["preview_seed_offer_skills"] = preview_skills
		if int(actor_profile["core_first_count"]) != SEED_END - SEED_START + 1:
			_errors.append("opening core was not first in every offer for %s/%s" % [scenario_id, actor_id])
		if int(actor_profile["core_present_count"]) != SEED_END - SEED_START + 1:
			_errors.append("opening core was absent from an offer for %s/%s" % [scenario_id, actor_id])
		if actor_id == "world_player" and not _all_player_offers_have_at_least_three_skills(actor_profile):
			_errors.append("player offer had fewer than three unique skills for %s" % scenario_id)
		if actor_id == "rival" and not _rival_offers_preserve_both_skills(actor_profile):
			_errors.append("rival offer failed to show both source skills for %s" % scenario_id)
	return {"scenario_id": scenario_id, "actors": actors}


func _new_actor_profile(actor: Dictionary, deck_state: Dictionary, state: Dictionary) -> Dictionary:
	var all_instances: Array = deck_state.get("all_instances", []).duplicate()
	var skill_by_instance: Dictionary = deck_state.get("skill_by_instance", {}).duplicate()
	var skill_ids: Array[String] = []
	var card_offer_counts: Dictionary = {}
	for instance_value in all_instances:
		var instance_id := String(instance_value)
		var skill_id := String(skill_by_instance.get(instance_id, ""))
		if skill_id.is_empty():
			_errors.append("deck instance has no skill identity: " + instance_id)
		if not skill_ids.has(skill_id):
			skill_ids.append(skill_id)
		card_offer_counts[instance_id] = 0
	skill_ids.sort()
	var skill_presence_counts: Dictionary = {}
	for skill_id: String in skill_ids:
		skill_presence_counts[skill_id] = 0
	var ruleset: Dictionary = state.get("ruleset", {})
	var expected_offer_size := mini(int(ruleset.get("draft_offer_size", 0)), all_instances.size())
	var expected_deck_size := 8 if String(actor.get("unit_id", "")) == "world_player" else 4
	if all_instances.size() != expected_deck_size:
		_errors.append("unexpected candidate deck size for " + String(actor.get("unit_id", "")))
	return {
		"actor_id": String(actor.get("unit_id", "")),
		"deck_id": String(actor.get("deck_id", "")),
		"deck_size": all_instances.size(),
		"offer_limit": int(ruleset.get("draft_offer_size", 0)),
		"expected_offer_size": expected_offer_size,
		"core_instance_id": String(all_instances[0]) if not all_instances.is_empty() else "",
		"sample_count": 0,
		"offer_size_counts": {},
		"core_first_count": 0,
		"core_present_count": 0,
		"distinct_skill_count_histogram": {},
		"skill_composition_histogram": {},
		"skill_presence_counts": skill_presence_counts,
		"card_offer_counts": card_offer_counts,
	}


func _record_offer(profile: Dictionary, deck_state: Dictionary, world_seed: int) -> void:
	var offers: Array = deck_state.get("candidates", [])
	var skill_by_instance: Dictionary = deck_state.get("skill_by_instance", {})
	profile["sample_count"] = int(profile["sample_count"]) + 1
	var size_key := str(offers.size())
	profile["offer_size_counts"][size_key] = int(profile["offer_size_counts"].get(size_key, 0)) + 1
	var core_id := String(profile["core_instance_id"])
	if not offers.is_empty() and String(offers[0]) == core_id:
		profile["core_first_count"] = int(profile["core_first_count"]) + 1
	if offers.has(core_id):
		profile["core_present_count"] = int(profile["core_present_count"]) + 1
	var counts_by_skill: Dictionary = {}
	for instance_value in offers:
		var instance_id := String(instance_value)
		var skill_id := String(skill_by_instance.get(instance_id, ""))
		if skill_id.is_empty():
			_errors.append("offer instance has no skill identity: " + instance_id)
			continue
		counts_by_skill[skill_id] = int(counts_by_skill.get(skill_id, 0)) + 1
		profile["card_offer_counts"][instance_id] = int(profile["card_offer_counts"].get(instance_id, 0)) + 1
	for skill_id_value in counts_by_skill.keys():
		var skill_id := String(skill_id_value)
		profile["skill_presence_counts"][skill_id] = int(profile["skill_presence_counts"].get(skill_id, 0)) + 1
	var distinct_key := str(counts_by_skill.size())
	profile["distinct_skill_count_histogram"][distinct_key] = int(
		profile["distinct_skill_count_histogram"].get(distinct_key, 0)) + 1
	var composition_parts: Array[String] = []
	var sorted_skill_ids: Array = counts_by_skill.keys()
	sorted_skill_ids.sort()
	for skill_id_value in sorted_skill_ids:
		var skill_id := String(skill_id_value)
		var short_name := skill_id.trim_prefix("rt.skill.world_candidate_")
		composition_parts.append("%s:%d" % [short_name, int(counts_by_skill[skill_id])])
	var composition_key := ",".join(composition_parts)
	profile["skill_composition_histogram"][composition_key] = int(
		profile["skill_composition_histogram"].get(composition_key, 0)) + 1
	if offers.size() != int(profile["expected_offer_size"]):
		_errors.append("offer size changed in seed %d for %s" % [world_seed, String(profile["actor_id"])])


func _all_player_offers_have_at_least_three_skills(profile: Dictionary) -> bool:
	var histogram: Dictionary = profile.get("distinct_skill_count_histogram", {})
	var observed := 0
	for distinct_count_value in histogram.keys():
		if int(distinct_count_value) < 3:
			return false
		observed += int(histogram[distinct_count_value])
	return observed == int(profile.get("sample_count", 0))


func _rival_offers_preserve_both_skills(profile: Dictionary) -> bool:
	var presence: Dictionary = profile.get("skill_presence_counts", {})
	if presence.size() != 2:
		return false
	for count_value in presence.values():
		if int(count_value) != SEED_END - SEED_START + 1:
			return false
	var composition: Dictionary = profile.get("skill_composition_histogram", {})
	return composition.size() == 1 and int(
		composition.get("pofeng_dao:2,pudao_kan:2", 0)) == SEED_END - SEED_START + 1


func _sha256(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	if context.start(HashingContext.HASH_SHA256) != OK:
		file.close()
		return ""
	while not file.eof_reached():
		var chunk := file.get_buffer(65536)
		if chunk.is_empty():
			break
		if context.update(chunk) != OK:
			file.close()
			return ""
	file.close()
	return context.finish().hex_encode()


func _finish(result: Dictionary) -> void:
	if result.is_empty():
		result = {"schema_version": 1, "status": "failed", "ok": false, "errors": _errors.duplicate()}
	var output := FileAccess.open(OUTPUT_PATH, FileAccess.WRITE)
	if output == null:
		push_error("could not create B01 deck offer report")
		print(JSON.stringify(result, "\t"))
		quit(1)
		return
	var serialized := JSON.stringify(result, "\t")
	output.store_string(serialized + "\n")
	output.close()
	print(JSON.stringify({"ok": result.get("ok", false), "report_path": OUTPUT_PATH,
		"scenarios": (result.get("scenarios", []) as Array).size(),
		"seed_count_per_scenario": result.get("seed_count_per_scenario", 0),
		"errors": result.get("errors", [])}))
	quit(0 if bool(result.get("ok", false)) else 1)
