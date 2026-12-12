extends GutTest
## Presentation replay contract: real BattleReport in, fixed derived DTO out; bad event
## streams fail atomically instead of letting the screen invent a plausible animation.

const ENCOUNTER_PATH := "res://labs/combat_lab/data/encounters/duel_rival.json"
const SPATIAL_ENCOUNTER_PATH := "res://labs/combat_lab/data/encounters/qinghe_spatial_duel.json"
const A11_SPATIAL_ENCOUNTER_PATHS: PackedStringArray = [
	"res://labs/combat_lab/data/encounters/qinghe_spatial_duel.json",
	"res://labs/combat_lab/data/encounters/a_he_teahouse_assault.json",
]
const A11_PLAYER_CUES := {
	"npc.qinghe.chen_yu.control": {
		"skill_id": "skill.fist.leiyin_quan", "cue": "fist_thunder_pulse",
	},
	"npc.qinghe.chen_yu.oneshot": {
		"skill_id": "skill.blade.benlei_dao", "cue": "blade_thunder_strike",
	},
}
const A11_CUE_SEED_WINDOW := 32
const REPLAY_KEYS: PackedStringArray = ["schema_version", "source", "units", "beats"]
const BEAT_KEYS: PackedStringArray = [
	"seq", "turn", "kind", "actor_id", "target_id", "skill_id", "amount", "text",
	"source_event_refs", "unit_updates", "position_updates",
]
const UPDATE_KEYS: PackedStringArray = ["unit_id", "hp_after", "gesture"]


func _setup() -> EncounterSetup:
	return EncounterSetup.from_json_string(FileAccess.get_file_as_string(ENCOUNTER_PATH))


func _report(setup: EncounterSetup, seed: int = 1) -> Dictionary:
	return BattleSim.resolve(setup, seed)


func _spatial_setup() -> EncounterSetup:
	return EncounterSetup.from_json_string(FileAccess.get_file_as_string(SPATIAL_ENCOUNTER_PATH))


func _spatial_setup_with_loadout(path: String, loadout_id: String) -> EncounterSetup:
	var raw := EncounterSetup.from_json_string(FileAccess.get_file_as_string(path)).to_dict()
	for unit_v in raw["units"]:
		var unit: Dictionary = unit_v
		if String(unit["side"]) == "player":
			unit["loadout_id"] = loadout_id
			break
	return EncounterSetup.from_dict(raw)


func _spatial_arena(setup: EncounterSetup) -> TacticalMapSpec:
	return BattleAssembler.load_arena(setup.topology_id)


func _spatial_report(seed: int = 7) -> Dictionary:
	return BattleSim.resolve(_spatial_setup(), seed)


func _event_index(report: Dictionary, kind: String, start: int = 0) -> int:
	for index in range(start, (report["events"] as Array).size()):
		if String(((report["events"] as Array)[index] as Dictionary).get("type", "")) == kind:
			return index
	return -1


func _shift_spatial_event_refs(event: Dictionary, insertion_index: int) -> void:
	for key in ["decision_event_seq", "path_event_seq", "source_event_seq",
			"prior_contact_event_seq", "technique_event_seq", "obstacle_use_event_seq"]:
		if event.has(key) and typeof(event[key]) == TYPE_INT \
				and int(event[key]) >= insertion_index:
			event[key] = int(event[key]) + 1
	if typeof(event.get("contact_event_seqs")) == TYPE_ARRAY:
		var refs: Array = event["contact_event_seqs"]
		for ref_index in range(refs.size()):
			if typeof(refs[ref_index]) == TYPE_INT and int(refs[ref_index]) >= insertion_index:
				refs[ref_index] = int(refs[ref_index]) + 1


func _insert_spatial_event(events: Array, insertion_index: int, raw_event: Dictionary) -> void:
	for event_v in events:
		var event: Dictionary = event_v
		_shift_spatial_event_refs(event, insertion_index)
		if int(event.get("seq", -1)) >= insertion_index:
			event["seq"] = int(event["seq"]) + 1
	var inserted := raw_event.duplicate(true)
	_shift_spatial_event_refs(inserted, insertion_index)
	inserted["seq"] = insertion_index
	events.insert(insertion_index, inserted)


func test_real_report_projects_fixed_shape_and_reconciled_hp() -> void:
	var setup := _setup()
	var report := _report(setup)
	var replay_v: Variant = SkeletonBattleReplay.project(report, setup)
	assert_not_null(replay_v)
	var replay: Dictionary = replay_v
	assert_eq(replay.keys(), Array(REPLAY_KEYS))
	assert_eq(int(replay["schema_version"]), SkeletonBattleReplay.SCHEMA_VERSION)
	assert_eq((replay["source"] as Dictionary)["final_state_hash"], report["final_state_hash"])
	assert_eq((replay["units"] as Array).size(), setup.units.size())
	assert_gt((replay["beats"] as Array).size(), 0)
	for beat_v in replay["beats"]:
		var beat: Dictionary = beat_v
		assert_eq(beat.keys(), Array(BEAT_KEYS))
		for update_v in beat["unit_updates"]:
			assert_eq((update_v as Dictionary).keys(), Array(UPDATE_KEYS))
	var last: Dictionary = (replay["beats"] as Array).back()
	assert_eq(last["kind"], "result")
	var settled: Dictionary = {}
	for update_v in last["unit_updates"]:
		var update: Dictionary = update_v
		settled[update["unit_id"]] = update["hp_after"]
	for unit_v in (report["outcome"] as Dictionary)["units"]:
		var unit: Dictionary = unit_v
		if int(unit["hp"]) <= 0:
			assert_eq(settled.get(unit["id"], -1), 0, "casualty must settle down only at a sourced result")


func test_same_report_is_bit_identical_and_return_is_detached() -> void:
	var setup := _setup()
	var report := _report(setup, 9)
	var a: Dictionary = SkeletonBattleReplay.project(report, setup)
	var b: Dictionary = SkeletonBattleReplay.project(report, setup)
	assert_eq(a, b)
	(a["source"] as Dictionary)["encounter_id"] = "mutated"
	((a["beats"] as Array)[0] as Dictionary)["kind"] = "mutated"
	assert_eq(report["encounter_id"], setup.id)
	assert_ne(((b["beats"] as Array)[0] as Dictionary)["kind"], "mutated")


func test_unknown_event_type_fails_without_partial_replay() -> void:
	var setup := _setup()
	var report := _report(setup)
	var bad := report.duplicate(true)
	(bad["events"] as Array).insert(1, {"turn": 1, "type": "future_uncontracted_event"})
	assert_null(SkeletonBattleReplay.project(bad, setup))
	assert_push_error("unknown event type")


func test_orphan_damage_and_setup_mismatch_fail_closed() -> void:
	var setup := _setup()
	var report := _report(setup)
	var orphan := report.duplicate(true)
	for index in range((orphan["events"] as Array).size()):
		if String(((orphan["events"] as Array)[index] as Dictionary)["type"]) == "hit":
			(orphan["events"] as Array).remove_at(index)
			break
	assert_null(SkeletonBattleReplay.project(orphan, setup))
	assert_push_error("orphan damage")
	var mismatch := report.duplicate(true)
	mismatch["encounter_id"] = "encounter.qinghe.not_this_fight"
	assert_null(SkeletonBattleReplay.project(mismatch, setup))
	assert_push_error("encounter_id does not match")


func test_natural_report_movement_projects_position_and_rejects_bad_variants() -> void:
	var setup := _setup()
	var report := _report(setup)
	var move_index := -1
	for i in range((report["events"] as Array).size()):
		if String(((report["events"] as Array)[i] as Dictionary).get("type", "")) == BattleSim.EV_MOVE:
			move_index = i
			break
	assert_gte(move_index, 0, "production duel_rival report must carry its natural move")
	if move_index < 0:
		return
	var move: Dictionary = (report["events"] as Array)[move_index]
	assert_eq(move["from_zone"], "exit_far")
	assert_eq(move["from_cell"], [0, 0])
	assert_eq(move["to_zone"], "player_stand")
	assert_eq(move["to_cell"], [0, 1])
	var replay_v: Variant = SkeletonBattleReplay.project(report, setup)
	assert_not_null(replay_v)
	var replay: Dictionary = replay_v
	var move_seen := false
	for beat_v in replay["beats"]:
		var beat: Dictionary = beat_v
		assert_eq(beat.keys(), Array(BEAT_KEYS))
		if beat["kind"] == "move_cue":
			move_seen = true
			assert_eq(beat["position_updates"], [{"unit_id": "player", "zone": "player_stand", "cell": [0, 1]}])
	assert_true(move_seen)
	var legacy := report.duplicate(true)
	(legacy["events"] as Array)[move_index]["movement_schema_version"] = 1
	assert_null(SkeletonBattleReplay.project(legacy, setup))
	assert_push_error("movement_schema_version is incompatible")
	var non_adjacent := report.duplicate(true)
	(non_adjacent["events"] as Array)[move_index]["to_zone"] = "alley_entrance"
	assert_null(SkeletonBattleReplay.project(non_adjacent, setup))
	assert_push_error("move transition crosses non-adjacent zones")
	var out_of_range := report.duplicate(true)
	(out_of_range["events"] as Array)[move_index]["to_cell"] = [0, 99]
	assert_null(SkeletonBattleReplay.project(out_of_range, setup))
	assert_push_error("move destination cell is outside topology")
	var wrong_actor := report.duplicate(true)
	(wrong_actor["events"] as Array)[move_index]["actor"] = "not_a_unit"
	assert_null(SkeletonBattleReplay.project(wrong_actor, setup))
	assert_push_error("BattleReport event actor references an unknown unit")
	var final_mismatch := report.duplicate(true)
	(final_mismatch["final_state"]["units"]["player"] as Dictionary)["zone"] = "exit_far"
	(final_mismatch["final_state"]["units"]["player"] as Dictionary)["cell"] = {"x": 0, "y": 0}
	assert_null(SkeletonBattleReplay.project(final_mismatch, setup))
	assert_push_error("replay/final_state position mismatch")


func test_spatial_report_projects_only_executed_positions_and_distinct_cues() -> void:
	var setup := _spatial_setup()
	var arena := _spatial_arena(setup)
	var report := _spatial_report()
	assert_eq(report["schema_version"], BattleSim.SPATIAL_REPORT_SCHEMA_VERSION)
	var replay_v: Variant = SkeletonBattleReplay.project(report, arena)
	assert_not_null(replay_v)
	var replay: Dictionary = replay_v
	assert_eq(replay.keys(), Array(REPLAY_KEYS))
	var first_path_index := _event_index(report, BattleSim.EV_PATH)
	var first_move_index := _event_index(report, BattleSim.EV_MOVE)
	assert_gte(first_path_index, 0)
	assert_gte(first_move_index, 0)
	var path: Dictionary = report["events"][first_path_index]
	var move: Dictionary = report["events"][first_move_index]
	assert_gt((path["planned_positions"] as Array).size(), 2,
		"the production carrier must expose more than the executed prefix")
	var saw_path := false
	var saw_move := false
	var cues: Dictionary = {}
	for beat_v in replay["beats"]:
		var beat: Dictionary = beat_v
		assert_eq(beat.keys(), Array(SkeletonBattleReplay.SPATIAL_BEAT_KEYS))
		match String(beat["kind"]):
			"path":
				if (beat["source_event_refs"] as Array) == [first_path_index]:
					saw_path = true
					assert_eq(beat["planned_positions"], path["planned_positions"])
				assert_eq(beat["position_updates"], [], "planned paths never mutate replay position")
			"move_cue":
				if (beat["source_event_refs"] as Array) == [first_move_index]:
					saw_move = true
					assert_eq(beat["position_updates"], [{"unit_id": move["actor"],
						"zone": move["to_zone"], "cell": move["to_cell"]}])
			"technique":
				cues[String(beat["animation_cue"])] = true
	assert_true(saw_path and saw_move)
	assert_gte(cues.size(), 2, "consumer exposes authored SkillDef cues without inventing animation")


func test_a11_control_and_oneshot_project_exact_cues_on_both_spatial_carriers() -> void:
	assert_eq(SkeletonBattleReplay.ADMITTED_ANIMATION_CUES, PackedStringArray([
		"basic_attack", "fist_sweeping_arc", "palm_cold_wave", "hidden_knife_flight",
		"blade_wind_cleave", "blade_pudao_chop", "fist_thunder_pulse",
		"blade_thunder_strike",
	]), "the replay admits exactly basic_attack plus the seven globally owned SkillDef v2 cues")
	for path in A11_SPATIAL_ENCOUNTER_PATHS:
		for loadout_id_v in A11_PLAYER_CUES:
			var loadout_id := String(loadout_id_v)
			var setup := _spatial_setup_with_loadout(path, loadout_id)
			assert_not_null(setup)
			if setup == null:
				continue
			var arena := _spatial_arena(setup)
			var expected: Dictionary = A11_PLAYER_CUES[loadout_id]
			var saw_exact_cue := false
			for seed in range(1, A11_CUE_SEED_WINDOW + 1):
				var report := BattleSim.resolve(setup, seed)
				assert_eq(int(report.get("schema_version", -1)), BattleSim.SPATIAL_REPORT_SCHEMA_VERSION)
				assert_false(report.has("error"), "%s must resolve %s" % [path, loadout_id])
				var replay_v: Variant = SkeletonBattleReplay.project(report, arena)
				assert_not_null(replay_v)
				if replay_v == null:
					continue
				for beat_v in (replay_v as Dictionary)["beats"]:
					var beat: Dictionary = beat_v
					if String(beat["kind"]) == "technique" \
							and String(beat["actor_id"]) == "player" \
							and String(beat["skill_id"]) == String(expected["skill_id"]):
						assert_eq(String(beat["animation_cue"]), String(expected["cue"]))
						saw_exact_cue = true
				if saw_exact_cue:
					break
			assert_true(saw_exact_cue, "%s must project %s" % [path, expected["skill_id"]])


func test_spatial_replay_rejects_mixed_versions_and_bad_path_closure() -> void:
	var spatial_setup := _spatial_setup()
	var arena := _spatial_arena(spatial_setup)
	var report := _spatial_report()
	assert_null(SkeletonBattleReplay.project(report, spatial_setup))
	assert_push_error("v3 requires TacticalMapSpec v2")
	var legacy_setup := _setup()
	assert_null(SkeletonBattleReplay.project(_report(legacy_setup), arena))
	assert_push_error("v2 requires EncounterSetup")

	var path_index := _event_index(report, BattleSim.EV_PATH)
	assert_gte(path_index, 0)
	var bad_prefix := report.duplicate(true)
	var prefix_path: Dictionary = bad_prefix["events"][path_index]
	assert_gt((prefix_path["planned_positions"] as Array).size(), 2)
	(prefix_path["executed_positions"] as Array)[1] = (prefix_path["planned_positions"] as Array)[2]
	assert_null(SkeletonBattleReplay.project(bad_prefix, arena))
	assert_push_error("planned/executed path prefix")

	var diagonal := report.duplicate(true)
	var diagonal_path: Dictionary = diagonal["events"][path_index]
	var origin: Dictionary = (diagonal_path["planned_positions"] as Array)[0]
	var diagonal_step := {"zone": String(origin["zone"]),
		"cell": [int(origin["cell"][0]) + 1, int(origin["cell"][1]) + 1]}
	(diagonal_path["planned_positions"] as Array)[1] = diagonal_step
	(diagonal_path["executed_positions"] as Array)[1] = diagonal_step.duplicate(true)
	assert_null(SkeletonBattleReplay.project(diagonal, arena))
	assert_push_error("diagonal/non-adjacent")

	var fake_avoidance := report.duplicate(true)
	(fake_avoidance["events"][path_index] as Dictionary)["obstacle_refs_avoided"] = ["not_an_obstacle"]
	assert_null(SkeletonBattleReplay.project(fake_avoidance, arena))
	assert_push_error("unknown obstacle")

	var stale_cost := report.duplicate(true)
	var stale_path: Dictionary = stale_cost["events"][path_index]
	var detoured: Array = (stale_path["planned_positions"] as Array).duplicate(true)
	assert_gt(detoured.size(), 2)
	# Keep every edge legal while inserting a reversible two-edge detour, but do
	# not rewrite the declared producer costs/steps. Structural certificate drift
	# remains fail-closed without asking the replay to run a path planner.
	detoured.insert(2, (detoured[0] as Dictionary).duplicate(true))
	detoured.insert(3, (detoured[1] as Dictionary).duplicate(true))
	stale_path["planned_positions"] = detoured
	assert_null(SkeletonBattleReplay.project(stale_cost, arena))
	assert_push_error("path cost/step closure")

	var move_index := _event_index(report, BattleSim.EV_MOVE)
	var bad_ref := report.duplicate(true)
	(bad_ref["events"][move_index] as Dictionary)["path_event_seq"] = -1
	assert_null(SkeletonBattleReplay.project(bad_ref, arena))
	assert_push_error("move path reference")

	var forbidden_skill_move := report.duplicate(true)
	(forbidden_skill_move["events"][move_index] as Dictionary)["type"] = "skill_move"
	assert_null(SkeletonBattleReplay.project(forbidden_skill_move, arena))
	assert_push_error("forbidden or unknown event type")

	var technique_index := _event_index(report, BattleSim.EV_TECHNIQUE)
	assert_gte(technique_index, 0)
	var half_action := report.duplicate(true)
	half_action["events"] = (half_action["events"] as Array).slice(0, technique_index)
	assert_null(SkeletonBattleReplay.project(half_action, arena))
	assert_push_error("executable decision lacks its technique")

	var skill_technique_index := -1
	for index in range((report["events"] as Array).size()):
		var candidate: Dictionary = report["events"][index]
		if String(candidate.get("type", "")) == BattleSim.EV_TECHNIQUE \
				and candidate.get("skill_id") != null:
			skill_technique_index = index
			break
	assert_gte(skill_technique_index, 0)
	if skill_technique_index >= 0:
		var skill_drift := report.duplicate(true)
		(skill_drift["events"][skill_technique_index] as Dictionary)["skill_id"] = "skill.future.not_decided"
		assert_null(SkeletonBattleReplay.project(skill_drift, arena))
		assert_push_error("skill/action does not bind its decision")

	var hit_index := _event_index(report, BattleSim.EV_HIT)
	assert_gte(hit_index, 0)
	if hit_index >= 0:
		var consequence_drift := report.duplicate(true)
		var hit: Dictionary = consequence_drift["events"][hit_index]
		hit["target"] = hit["actor"]
		assert_null(SkeletonBattleReplay.project(consequence_drift, arena))
		assert_push_error("does not bind its hostile technique")

		var hit_skill_drift := report.duplicate(true)
		(hit_skill_drift["events"][hit_index] as Dictionary)["skill"] = "skill.forged"
		assert_null(SkeletonBattleReplay.project(hit_skill_drift, arena))
		assert_push_error("hit/miss skill does not bind its technique")

	var stale_reactive := report.duplicate(true)
	var first_technique_by_actor: Dictionary = {}
	var stale_passive_index := -1
	var stale_technique_seq := -1
	for event_index in range((stale_reactive["events"] as Array).size()):
		var event: Dictionary = stale_reactive["events"][event_index]
		if String(event.get("type", "")) != BattleSim.EV_PASSIVE \
				or String(event.get("event", "")) != "on_hit_taken" \
				or not event.has("technique_event_seq"):
			continue
		var actor := String(event["actor"])
		if first_technique_by_actor.has(actor):
			stale_passive_index = event_index
			stale_technique_seq = int(first_technique_by_actor[actor])
			break
		first_technique_by_actor[actor] = int(event["technique_event_seq"])
	assert_gte(stale_passive_index, 0)
	if stale_passive_index >= 0:
		for event_index in range(stale_passive_index, stale_passive_index + 3):
			(stale_reactive["events"][event_index] as Dictionary)["technique_event_seq"] = stale_technique_seq
		assert_null(SkeletonBattleReplay.project(stale_reactive, arena))
		assert_push_error("stale/non-current technique")

	var decision_index := _event_index(report, BattleSim.EV_DECISION)
	assert_gte(decision_index, 0)
	if decision_index >= 0:
		var decision_drift := report.duplicate(true)
		(decision_drift["events"][decision_index] as Dictionary)["source"] = "idle"
		assert_null(SkeletonBattleReplay.project(decision_drift, arena))
		assert_push_error("decision actor/reference is invalid")

	var orphan_decision := report.duplicate(true)
	var result_index := _event_index(orphan_decision, BattleSim.EV_RESULT)
	var live_actor := ""
	for unit_v in (orphan_decision["outcome"] as Dictionary)["units"]:
		var unit: Dictionary = unit_v
		if bool(unit["alive"]) and bool(unit["onfield"]):
			live_actor = String(unit["id"])
			break
	assert_false(live_actor.is_empty())
	assert_gte(result_index, 0)
	if not live_actor.is_empty() and result_index >= 0:
		var turn := int((orphan_decision["events"][result_index] as Dictionary)["turn"])
		(orphan_decision["events"] as Array).insert(result_index, {
			"seq": result_index, "turn": turn, "type": BattleSim.EV_DECISION,
			"actor": live_actor, "source": "idle", "row_id": "idle", "slot_index": -1,
			"skill_id": "", "target_rule": "", "target_ids": [],
			"rule_fire": [{"row_id": "idle", "slot_index": -1, "skill_id": "",
				"target_rule": "", "outcome": "fired", "reason": "", "detail": ""}],
		})
		for seq in range(result_index + 1, (orphan_decision["events"] as Array).size()):
			(orphan_decision["events"][seq] as Dictionary)["seq"] = seq
		assert_null(SkeletonBattleReplay.project(orphan_decision, arena))
		assert_push_error("idle decision lacks its idle resolution")

	var death_index := _event_index(report, BattleSim.EV_DEATH)
	assert_gte(death_index, 0)
	if death_index >= 0:
		var premature_death := report.duplicate(true)
		var dead_id := String((premature_death["events"][death_index] as Dictionary)["actor"])
		for event_v in premature_death["events"]:
			var event: Dictionary = event_v
			if String(event.get("type", "")) == BattleSim.EV_DAMAGE \
					and String(event.get("target", "")) == dead_id:
				event["hp_loss"] = 0
		assert_null(SkeletonBattleReplay.project(premature_death, arena))
		assert_push_error("death precedes non-positive replay HP")


func test_spatial_path_rejects_dead_and_off_field_targets() -> void:
	var report := _spatial_report()
	var arena := _spatial_arena(_spatial_setup())
	var path_index := _event_index(report, BattleSim.EV_PATH)
	assert_gte(path_index, 0)
	if path_index < 0:
		return
	var path: Dictionary = report["events"][path_index]
	var unit_by_id: Dictionary = {}
	var hp: Dictionary = {}
	for unit_v in (report["outcome"] as Dictionary)["units"]:
		var unit: Dictionary = unit_v
		var uid := String(unit["id"])
		unit_by_id[uid] = {"unit_id": uid, "side": String(unit["side"]), "zone": "", "cell": []}
		hp[uid] = int(unit["hp_start"])
	var initialized: Dictionary = {}
	var positions: Dictionary = {}
	var decisions: Dictionary = {}
	for event_index in range(path_index):
		var event: Dictionary = report["events"][event_index]
		match String(event["type"]):
			BattleSim.EV_DEPLOY:
				var uid := String(event["unit_id"])
				var position: Dictionary = event["position"]
				(unit_by_id[uid] as Dictionary)["zone"] = String(position["zone"])
				(unit_by_id[uid] as Dictionary)["cell"] = (position["cell"] as Array).duplicate()
				positions[arena.position_key(position)] = uid
				initialized[uid] = true
			BattleSim.EV_REINFORCE:
				var uid := String(event["actor"])
				var position: Dictionary = event["position"]
				(unit_by_id[uid] as Dictionary)["zone"] = String(position["zone"])
				(unit_by_id[uid] as Dictionary)["cell"] = (position["cell"] as Array).duplicate()
				positions[arena.position_key(position)] = uid
				initialized[uid] = true
			BattleSim.EV_MOVE:
				var uid := String(event["actor"])
				var from := {"zone": String(event["from_zone"]),
					"cell": (event["from_cell"] as Array).duplicate()}
				var to := {"zone": String(event["to_zone"]),
					"cell": (event["to_cell"] as Array).duplicate()}
				positions.erase(arena.position_key(from))
				positions[arena.position_key(to)] = uid
				(unit_by_id[uid] as Dictionary)["zone"] = String(to["zone"])
				(unit_by_id[uid] as Dictionary)["cell"] = (to["cell"] as Array).duplicate()
			BattleSim.EV_DECISION:
				decisions[event_index] = event
	assert_true(SkeletonBattleReplay._validate_path_event(path, unit_by_id, initialized,
		positions, hp, {}, decisions, arena), "fixture path is live before mutation")
	var target := String(path["target_id"])
	var dead_hp := hp.duplicate()
	dead_hp[target] = 0
	assert_false(SkeletonBattleReplay._validate_path_event(path, unit_by_id, initialized,
		positions, dead_hp, {}, decisions, arena))
	assert_push_error("path actor/target is dead or off-field")
	var off_field_positions := positions.duplicate()
	var target_position := SkeletonBattleReplay._unit_dto_position(unit_by_id[target])
	off_field_positions.erase(arena.position_key(target_position))
	assert_false(SkeletonBattleReplay._validate_path_event(path, unit_by_id, initialized,
		off_field_positions, hp, {}, decisions, arena))
	assert_push_error("path actor/target is dead or off-field")


func test_spatial_replay_rejects_contact_cue_and_active_use_tampering() -> void:
	var setup := _spatial_setup()
	var arena := _spatial_arena(setup)
	var report := _spatial_report()
	var setup_before := setup.to_dict()
	var arena_before := arena.to_dict()
	var report_before := report.duplicate(true)
	var technique_index := _event_index(report, BattleSim.EV_TECHNIQUE)
	assert_gte(technique_index, 0)
	var unknown_cue := report.duplicate(true)
	(unknown_cue["events"][technique_index] as Dictionary)["animation_cue"] = "future_unadmitted_cue"
	assert_null(SkeletonBattleReplay.project(unknown_cue, arena))
	assert_push_error("animation_cue is missing or unknown")
	var missing_cue := report.duplicate(true)
	(missing_cue["events"][technique_index] as Dictionary)["animation_cue"] = ""
	assert_null(SkeletonBattleReplay.project(missing_cue, arena))
	assert_push_error("animation_cue is missing or unknown")
	var first_technique: Dictionary = report["events"][technique_index]
	var second_skill_index := -1
	for index in range(technique_index + 1, (report["events"] as Array).size()):
		var candidate: Dictionary = report["events"][index]
		if String(candidate["type"]) == BattleSim.EV_TECHNIQUE \
				and candidate["skill_id"] != null and first_technique["skill_id"] != null \
				and String(candidate["skill_id"]) != String(first_technique["skill_id"]):
			second_skill_index = index
			break
	assert_gte(second_skill_index, 0, "carrier must expose two distinct skill cue owners")
	if second_skill_index >= 0:
		var duplicate_cue := report.duplicate(true)
		(duplicate_cue["events"][second_skill_index] as Dictionary)["animation_cue"] = first_technique["animation_cue"]
		assert_null(SkeletonBattleReplay.project(duplicate_cue, arena))
		assert_push_error("animation_cue is duplicated")
	assert_eq(setup.to_dict(), setup_before)
	assert_eq(arena.to_dict(), arena_before)
	assert_eq(report, report_before, "consumer-side cue mutations remain detached from the source report")

	var maintained_index := -1
	var use_index := -1
	for index in range((report["events"] as Array).size()):
		var event: Dictionary = report["events"][index]
		if String(event["type"]) == BattleSim.EV_CONTACT and String(event["reason"]) == "maintained_in_range":
			maintained_index = index
		if String(event["type"]) == BattleSim.EV_OBSTACLE_USE:
			use_index = index
	assert_gte(maintained_index, 0, "production carrier must prove consecutive maintained contact")
	if maintained_index >= 0:
		var broken_contact := report.duplicate(true)
		(broken_contact["events"][maintained_index] as Dictionary)["prior_contact_event_seq"] = null
		assert_null(SkeletonBattleReplay.project(broken_contact, arena))
		assert_push_error("maintained contact chain")
		var inflated_range := report.duplicate(true)
		(inflated_range["events"][maintained_index] as Dictionary)["range"] = \
			int((inflated_range["events"][maintained_index] as Dictionary)["range"]) + 1
		assert_null(SkeletonBattleReplay.project(inflated_range, arena))
		assert_push_error("exact action footprint")
	assert_gte(use_index, 0, "production carrier must prove one authored obstacle use")
	if use_index >= 0:
		var fake_use := report.duplicate(true)
		(fake_use["events"][use_index] as Dictionary)["obstacle_key"] = "not_an_obstacle"
		assert_null(SkeletonBattleReplay.project(fake_use, arena))
		assert_push_error("does not match authored use")
		var current_technique_index := -1
		for index in range(use_index + 1, (report["events"] as Array).size()):
			var candidate: Dictionary = report["events"][index]
			if String(candidate["type"]) == BattleSim.EV_TECHNIQUE:
				current_technique_index = index
		assert_gte(current_technique_index, 0)
		if current_technique_index >= 0:
			var fake_effect := report.duplicate(true)
			var use: Dictionary = fake_effect["events"][use_index]
			var technique: Dictionary = fake_effect["events"][current_technique_index]
			var technique_actor := String(technique["actor"])
			var technique_target := String((technique["target_ids"] as Array)[0])
			var beneficiary := technique_target if technique_actor == String(use["actor"]) \
				else technique_actor
			var field := "defense_flat" if beneficiary == technique_target else "attack_flat"
			var final_index := (fake_effect["events"] as Array).size() - 1
			(fake_effect["events"] as Array)[final_index] = {
				"seq": final_index, "turn": int((fake_effect["events"][final_index] as Dictionary)["turn"]),
				"type": BattleSim.EV_OBSTACLE_EFFECT,
				"decision_event_seq": technique["decision_event_seq"],
				"technique_event_seq": current_technique_index,
				"actor": technique_actor, "target": technique_target,
				"beneficiary": beneficiary, "obstacle_key": use["obstacle_key"],
				"use_kind": use["use_kind"], "position": use["use_cell"],
				"obstacle_use_event_seq": use_index, "field": field,
				"base": 0, "modifier": 3, "result": 3,
			}
			assert_null(SkeletonBattleReplay.project(fake_effect, arena))
			assert_push_error("no active-use ledger")


func test_spatial_contact_requires_unique_latest_live_single_use_and_full_consumption() -> void:
	var report := _spatial_report()
	var arena := _spatial_arena(_spatial_setup())
	var technique_index := -1
	var contact_ref := -1
	for index in range((report["events"] as Array).size()):
		var candidate: Dictionary = report["events"][index]
		if String(candidate.get("type", "")) != BattleSim.EV_TECHNIQUE \
				or (candidate.get("target_ids", []) as Array).size() != 1:
			continue
		var refs: Array = candidate.get("contact_event_seqs", [])
		if refs.size() == 1 and typeof(refs[0]) == TYPE_INT \
				and ["initial_in_range", "entered_range", "aoe_covered"].has(
					String((report["events"][int(refs[0])] as Dictionary).get("reason", ""))):
			technique_index = index
			contact_ref = int(refs[0])
			break
	assert_gte(technique_index, 0)
	assert_gte(contact_ref, 0)
	if technique_index < 0 or contact_ref < 0:
		return
	var technique: Dictionary = report["events"][technique_index]
	var contact_event: Dictionary = report["events"][contact_ref]
	var actor := String(contact_event["actor"])
	var target := String(contact_event["target"])
	var decision_seq := int(contact_event["decision_event_seq"])
	var unit_by_id: Dictionary = {}
	var unit_rank: Dictionary = {}
	for rank in range(((report["outcome"] as Dictionary)["units"] as Array).size()):
		var outcome_unit: Dictionary = (report["outcome"] as Dictionary)["units"][rank]
		var uid := String(outcome_unit["id"])
		unit_by_id[uid] = {"unit_id": uid, "side": String(outcome_unit["side"]),
			"zone": "", "cell": []}
		unit_rank[uid] = rank
	(unit_by_id[actor] as Dictionary)["zone"] = String(contact_event["actor_position"]["zone"])
	(unit_by_id[actor] as Dictionary)["cell"] = \
		(contact_event["actor_position"]["cell"] as Array).duplicate()
	(unit_by_id[target] as Dictionary)["zone"] = String(contact_event["target_position"]["zone"])
	(unit_by_id[target] as Dictionary)["cell"] = \
		(contact_event["target_position"]["cell"] as Array).duplicate()
	var positions: Dictionary = {}
	positions[arena.position_key(contact_event["actor_position"])] = actor
	positions[arena.position_key(contact_event["target_position"])] = target
	var hp: Dictionary = {}
	hp[actor] = 1
	hp[target] = 1
	var decisions: Dictionary = {}
	decisions[decision_seq] = report["events"][decision_seq]
	var normalized := {"seq": contact_ref, "decision": decision_seq, "actor": actor,
		"target": target, "actor_position": contact_event["actor_position"],
		"target_position": contact_event["target_position"], "valid": true}
	var contact_by_seq: Dictionary = {}
	contact_by_seq[contact_ref] = normalized
	var latest: Dictionary = {}
	latest[actor + "\u001f" + target] = normalized
	assert_true(SkeletonBattleReplay._validate_technique_event(technique, unit_by_id,
		decisions, contact_by_seq, latest, {}, positions, hp, {}, {}, {}, {}, unit_rank, arena),
		"truthful contact fixture is admitted")

	var invalidated_latest := latest.duplicate(true)
	(invalidated_latest[actor + "\u001f" + target] as Dictionary)["valid"] = false
	assert_false(SkeletonBattleReplay._validate_technique_event(technique, unit_by_id,
		decisions, contact_by_seq, invalidated_latest, {}, positions, hp, {}, {}, {}, {},
		unit_rank, arena), "a move-invalidated contact cannot authorize technique")
	assert_push_error("contact is not latest/live/current")

	var dead_hp := hp.duplicate()
	dead_hp[target] = 0
	var death_positions := positions.duplicate()
	death_positions.erase(arena.position_key(contact_event["target_position"]))
	assert_false(SkeletonBattleReplay._validate_technique_event(technique, unit_by_id,
		decisions, contact_by_seq, latest, {}, death_positions, dead_hp, {}, {}, {}, {},
		unit_rank, arena), "a death-invalidated contact cannot authorize technique")
	assert_push_error("contact is not latest/live/current")

	var stale_latest := latest.duplicate(true)
	(stale_latest[actor + "\u001f" + target] as Dictionary)["seq"] = contact_ref + 1
	assert_false(SkeletonBattleReplay._validate_technique_event(technique, unit_by_id,
		decisions, contact_by_seq, stale_latest, {}, positions, hp, {}, {}, {}, {}, unit_rank,
		arena), "a historical contact cannot replace the latest contact")
	assert_push_error("contact is not latest/live/current")

	var already_consumed: Dictionary = {}
	already_consumed[contact_ref] = true
	assert_false(SkeletonBattleReplay._validate_technique_event(technique, unit_by_id,
		decisions, contact_by_seq, latest, already_consumed, positions, hp, {}, {}, {}, {},
		unit_rank, arena), "one contact cannot be consumed by two techniques")
	assert_push_error("contact was already consumed")

	var contact_ledger: Dictionary = {}
	var historical: Dictionary = {}
	var binding: Dictionary = {}
	var last_move_target: Dictionary = {}
	if String(contact_event["reason"]) == "entered_range":
		last_move_target[actor] = target
	assert_true(SkeletonBattleReplay._validate_contact_event(contact_event, unit_by_id, hp,
		positions, decisions, contact_ledger, historical, binding, last_move_target, arena))
	var duplicate := contact_event.duplicate(true)
	duplicate["seq"] = contact_ref + 1
	duplicate["reason"] = "maintained_in_range"
	duplicate["prior_contact_event_seq"] = contact_ref
	assert_false(SkeletonBattleReplay._validate_contact_event(duplicate, unit_by_id, hp,
		positions, decisions, contact_ledger, historical, binding, last_move_target, arena))
	assert_push_error("decision emits duplicate contact")
	assert_false(SkeletonBattleReplay._validate_contact_consumption_closure(
		contact_by_seq, {}), "every contact must close over one technique")
	assert_push_error("unconsumed contact")

	var orphan_report := report.duplicate(true)
	var orphan_technique_index := -1
	var orphan_contact_ref := -1
	for index in range((orphan_report["events"] as Array).size() - 1, -1, -1):
		var candidate: Dictionary = orphan_report["events"][index]
		if String(candidate.get("type", "")) != BattleSim.EV_TECHNIQUE:
			continue
		var refs: Array = candidate.get("contact_event_seqs", [])
		if refs.size() == 1 and typeof(refs[0]) == TYPE_INT:
			orphan_technique_index = index
			orphan_contact_ref = int(refs[0])
			break
	assert_gte(orphan_technique_index, 0)
	if orphan_technique_index >= 0:
		var last_contact: Dictionary = orphan_report["events"][orphan_contact_ref]
		var orphan_actor := String(last_contact["actor"])
		var move_decision_seq := -1
		for index in range(orphan_technique_index):
			var candidate: Dictionary = orphan_report["events"][index]
			if String(candidate.get("type", "")) == BattleSim.EV_DECISION \
					and String(candidate.get("actor", "")) == orphan_actor \
					and String(candidate.get("row_id", "")) == "move":
				move_decision_seq = index
		assert_gte(move_decision_seq, 0, "carrier has an earlier move decision for orphan binding")
		if move_decision_seq >= 0:
			var orphan_contact := last_contact.duplicate(true)
			orphan_contact["decision_event_seq"] = move_decision_seq
			orphan_contact["reason"] = "maintained_in_range"
			orphan_contact["prior_contact_event_seq"] = orphan_contact_ref
			_insert_spatial_event(orphan_report["events"], orphan_technique_index + 1, orphan_contact)
			assert_null(SkeletonBattleReplay.project(orphan_report, arena))
			assert_push_error("unconsumed contact")


func test_spatial_replay_never_calls_a_path_planner() -> void:
	var source := FileAccess.get_file_as_string("res://labs/skeleton_lab/battle_replay.gd")
	assert_eq(source.find("best_path("), -1,
		"presentation projection validates report certificates without pathfinding/resimulation")


func test_spatial_replay_rejects_forged_reflect_and_direct_skill_recipient() -> void:
	var units := {
		"player": {"unit_id": "player", "side": "player"},
		"enemy": {"unit_id": "enemy", "side": "enemy"},
	}
	var buff_techniques := {7: {"actor": "player", "action_kind": "buff",
		"skill_id": "skill.test.buff", "target_ids": ["player"]}}
	var fake_reflect := {"type": BattleSim.EV_REFLECT, "technique_event_seq": 7,
		"actor": "player", "target": "player", "amount": 0, "absorbed": 0, "hp_loss": 0}
	assert_false(SkeletonBattleReplay._validate_consequence_binding(fake_reflect,
		buff_techniques, units, {}, {}, {}), "a self buff cannot invent a reflect consequence")
	assert_push_error("does not reverse its hostile technique")

	var hostile_techniques := {9: {"actor": "player", "action_kind": "control",
		"skill_id": "skill.test.control", "target_ids": ["enemy"]}}
	var retargeted_status := {"type": BattleSim.EV_STATUS_APPLIED,
		"technique_event_seq": 9, "actor": "player", "source": "skill:skill.test.control"}
	assert_false(SkeletonBattleReplay._validate_consequence_binding(retargeted_status,
		hostile_techniques, units, {}, {}, {}),
		"a direct skill effect must remain on one of the technique's declared targets")
	assert_push_error("direct skill consequence does not bind its authored target")


func test_spatial_replay_rejects_passive_effect_without_fired_charge_pair() -> void:
	var setup := _spatial_setup()
	var arena := _spatial_arena(setup)
	var forged := _spatial_report().duplicate(true)
	var technique_index := _event_index(forged, BattleSim.EV_TECHNIQUE)
	var result_index := _event_index(forged, BattleSim.EV_RESULT)
	assert_gte(technique_index, 0)
	assert_gte(result_index, 0)
	if technique_index < 0 or result_index < 0:
		return
	var technique: Dictionary = forged["events"][technique_index]
	var result: Dictionary = forged["events"][result_index]
	(forged["events"] as Array).insert(result_index, {
		"seq": result_index, "turn": int(result["turn"]), "type": BattleSim.EV_SHIELD,
		"actor": String(technique["actor"]),
		"amount": 1, "source": "passive:bogus",
	})
	for seq in range(result_index + 1, (forged["events"] as Array).size()):
		(forged["events"][seq] as Dictionary)["seq"] = seq
	assert_null(SkeletonBattleReplay.project(forged, arena))
	assert_push_error("passive consequence lacks its fired/charged source")

	var stale := _spatial_report().duplicate(true)
	var passive_index := -1
	var stale_result_index := _event_index(stale, BattleSim.EV_RESULT)
	for index in range((stale["events"] as Array).size()):
		var event: Dictionary = stale["events"][index]
		if String(event.get("type", "")) == BattleSim.EV_PASSIVE \
				and event.has("technique_event_seq"):
			passive_index = index
			break
	assert_gte(passive_index, 0, "carrier must fire one technique-bound passive")
	assert_gte(stale_result_index, 0)
	if passive_index >= 0 and stale_result_index >= 0:
		var passive: Dictionary = stale["events"][passive_index]
		var stale_result: Dictionary = stale["events"][stale_result_index]
		(stale["events"] as Array).insert(stale_result_index, {
			"seq": stale_result_index, "turn": int(stale_result["turn"]),
			"type": BattleSim.EV_SHIELD,
			"actor": String(passive["actor"]), "amount": 1,
			"source": "passive:" + String(passive["passive"]),
		})
		for seq in range(stale_result_index + 1, (stale["events"] as Array).size()):
			(stale["events"][seq] as Dictionary)["seq"] = seq
		assert_null(SkeletonBattleReplay.project(stale, arena))
		assert_push_error("passive consequence lacks its fired/charged source")


func test_spatial_replay_accepts_a_truthful_unreleased_wave_and_rejects_bad_reinforce_side_zone() -> void:
	var raw := _spatial_setup().to_dict()
	var units: Array = raw["units"]
	var player: Dictionary = units[0]
	var rival: Dictionary = units[1]
	(player["character"]["stats"] as Dictionary)["hp"] = 1
	(player["character"]["stats"] as Dictionary)["speed"] = 1
	(rival["character"]["stats"] as Dictionary)["attack"] = 999
	(rival["character"]["stats"] as Dictionary)["speed"] = 99
	var reserve: Dictionary = rival.duplicate(true)
	reserve["id"] = "rival_reserve"
	reserve["wave"] = 1
	reserve["cell"] = [4, 4]
	reserve["character"]["id"] = "npc.qinghe.rival_reserve"
	units.append(reserve)
	var setup := EncounterSetup.from_dict(raw)
	assert_not_null(setup)
	if setup == null:
		return
	var arena := _spatial_arena(setup)
	var report := BattleSim.resolve(setup, 23)
	var reserve_outcome: Dictionary = {}
	var saw_reserve_event := false
	for unit_v in (report["outcome"] as Dictionary)["units"]:
		var unit: Dictionary = unit_v
		if String(unit["id"]) == "rival_reserve":
			reserve_outcome = unit
	for event_v in report["events"]:
		var event: Dictionary = event_v
		if String(event.get("actor", event.get("unit_id", ""))) == "rival_reserve" \
				and [BattleSim.EV_DEPLOY, BattleSim.EV_REINFORCE].has(String(event["type"])):
			saw_reserve_event = true
	assert_false(reserve_outcome.is_empty())
	assert_false(bool(reserve_outcome.get("onfield", true)))
	assert_false(saw_reserve_event)
	assert_not_null(SkeletonBattleReplay.project(report, arena))

	var unit_by_id := {"reserve": {"unit_id": "reserve", "side": "enemy", "zone": "", "cell": []}}
	var invalid_zone := {"seq": 0, "turn": 1, "type": BattleSim.EV_REINFORCE,
		"actor": "reserve", "wave": 1, "zone": "qinghe_west",
		"position": {"zone": "qinghe_west", "cell": [0, 0]}}
	assert_false(SkeletonBattleReplay._validate_reinforce_event(invalid_zone, unit_by_id,
		{}, {}, arena), "enemy reinforcement must enter through an authored enemy reinforce zone")
	unit_by_id["reserve"]["side"] = "player"
	var enemy_zone := invalid_zone.duplicate(true)
	enemy_zone["zone"] = "qinghe_east"
	enemy_zone["position"] = {"zone": "qinghe_east", "cell": [4, 4]}
	assert_false(SkeletonBattleReplay._validate_reinforce_event(enemy_zone, unit_by_id,
		{}, {}, arena), "player-side units cannot masquerade as reinforcements")
