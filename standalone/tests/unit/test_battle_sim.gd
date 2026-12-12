extends GutTest
## C7b BattleSim.resolve 单测。覆盖 backlog 验收：
##   1) 决定性（不变量①）：同 (setup, seed) 两跑逐位一致（整份 report 相等，含 final_hash + 事件日志）；
##   2) 结构不变量②：每个 decision 事件标注来源（source/row_id 非空）+ 保留 rule_fire trace；
##   3) 三 arena（standoff/encircle/narrow_alley）各能 resolve 到终局；
##   4) 四结局可达：win / lose / escape / timeout；
##   5) 缝合点：被动发动（on_hit_taken→shield 反应预算）、增援波次入场、objective_result 映射；
##   6) 公共入口 resolve()（从磁盘加载内容）与错误路径（未知 topology → 错误报告）。

var _libs: Dictionary

const A11_SPATIAL_CARRIERS: PackedStringArray = [
	"qinghe_spatial_duel", "a_he_teahouse_assault",
]
const A11_PLAYER_CUES := {
	"npc.qinghe.chen_yu.control": {
		"skill_id": "skill.fist.leiyin_quan", "cue": "fist_thunder_pulse",
	},
	"npc.qinghe.chen_yu.oneshot": {
		"skill_id": "skill.blade.benlei_dao", "cue": "blade_thunder_strike",
	},
}
const A11_LEGACY_IDENTITY_ENCOUNTERS: PackedStringArray = [
	"escort_chain_grab_control", "pareto_boss_control", "pareto_swarm_control",
	"skirmish_control_1v3", "encircle_breakout_master", "pareto_boss_elemental",
	"pareto_swarm_elemental", "skirmish_thunder_ward", "temple_thunder_guard",
]
const A11_CUE_SEED_WINDOW := 32
const A11_LEGACY_IDENTITY_SEEDS := 32


func before_all() -> void:
	_libs = BattleAssembler.load_libs()


func _arena(topo: String) -> TacticalMapSpec:
	return BattleAssembler.load_arena(topo)


func _seed_setup(name: String) -> EncounterSetup:
	return EncounterSetup.from_json_string(FileAccess.get_file_as_string("res://labs/combat_lab/data/encounters/%s.json" % name))


func _setup_with_player_loadout(name: String, loadout_id: String) -> EncounterSetup:
	var raw := _seed_setup(name).to_dict()
	for unit_v in raw["units"]:
		var unit: Dictionary = unit_v
		if String(unit["side"]) == "player":
			unit["loadout_id"] = loadout_id
			break
	return EncounterSetup.from_dict(raw)


func _legacy_a11_skill_libs() -> Dictionary:
	var libs := _libs.duplicate(true)
	var skills: Dictionary = libs["skills"]
	for skill_id in ["skill.fist.leiyin_quan", "skill.blade.benlei_dao"]:
		var current: SkillDef = skills[skill_id]
		var raw := current.to_dict()
		raw["schema_version"] = SkillDef.LEGACY_SCHEMA_VERSION
		raw.erase("animation_cue")
		var legacy := SkillDef.from_dict(raw)
		assert_not_null(legacy)
		skills[skill_id] = legacy
	return libs


## 注入合成 loadout 的 libs 副本（不污染共享 _libs）。
func _libs_with(char_id: String, loadout: Dictionary) -> Dictionary:
	var libs := _libs.duplicate(true)
	(libs["loadouts"] as Dictionary)[char_id] = LoadoutDef.from_dict(loadout)
	return libs


## 注入合成 loadout/skill/mindlaw/status 的 libs 副本（S1 暴击测试用；不污染共享 _libs）。
func _libs_with_content(loadouts: Dictionary, skills: Dictionary, mindlaws: Dictionary, statuses: Dictionary = {}) -> Dictionary:
	var libs := _libs.duplicate(true)
	for char_id in loadouts:
		(libs["loadouts"] as Dictionary)[char_id] = LoadoutDef.from_dict(loadouts[char_id])
	for sid in skills:
		(libs["skills"] as Dictionary)[sid] = SkillDef.from_dict(skills[sid])
	for mid in mindlaws:
		(libs["mindlaws"] as Dictionary)[mid] = MindlawDef.from_dict(mindlaws[mid])
	for stid in statuses:
		(libs["statuses"] as Dictionary)[stid] = StatusDef.from_dict(statuses[stid])
	return libs


func _resolve(setup: EncounterSetup, seed: int, libs := {}) -> Dictionary:
	var use_libs: Dictionary = libs if not libs.is_empty() else _libs
	return BattleSim.resolve_with(setup, seed, [], use_libs, _arena(setup.topology_id))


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


func test_objective_result_maps_only_the_two_current_objectives() -> void:
	var setup := _seed_setup("duel_standoff")
	for result in [BattleSim.RESULT_WIN, BattleSim.RESULT_LOSE,
			BattleSim.RESULT_ESCAPE, BattleSim.RESULT_TIMEOUT]:
		setup.objective = "defeat"
		assert_eq(BattleSim._objective_result(setup, result),
			"success" if result == BattleSim.RESULT_WIN else "fail",
			"defeat must succeed only on win: %s" % result)
		setup.objective = "escape"
		assert_eq(BattleSim._objective_result(setup, result),
			"success" if result == BattleSim.RESULT_ESCAPE else "fail",
			"escape must succeed only on escape: %s" % result)


func test_deleted_and_unknown_objectives_fail_closed_after_direct_mutation() -> void:
	var setup := _seed_setup("duel_standoff")
	for objective in ["delay", "rescue", "seize", "future_objective"]:
		setup.objective = objective
		assert_eq(BattleSim._objective_result(setup, BattleSim.RESULT_WIN), "fail",
			"direct mutation must not fall back to defeat-success: %s" % objective)
		assert_push_error("unsupported objective '%s'; allowed: defeat, escape" % objective)


# ---------- 决定性（不变量①）----------

func test_determinism_same_seed_bitwise() -> void:
	var setup := _seed_setup("encircle_1v6")
	var r1 := _resolve(setup, 424242)
	var r2 := _resolve(setup, 424242)
	assert_eq(r1, r2, "同 (setup, seed) 两跑逐位一致（整份 report 含 final_hash + 事件日志）")
	assert_ne(r1["final_state_hash"], "", "final_state_hash 非空（canonical 可指纹）")


func test_qinghe_spatial_production_carrier_emits_closed_v3_facts() -> void:
	var setup := _seed_setup("qinghe_spatial_duel")
	var arena := _arena(setup.topology_id)
	var a := BattleSim.resolve_with(setup, 7, [], _libs, arena)
	var b := BattleSim.resolve_with(setup, 7, [], _libs, arena)
	assert_eq(a, b, "spatial producer must be bit-identical")
	assert_eq(a["schema_version"], BattleSim.SPATIAL_REPORT_SCHEMA_VERSION)
	var deploys: Array = []
	var paths: Array = []
	var moves: Array = []
	var uses: Array = []
	var contacts: Array = []
	var cues: Dictionary = {}
	for index in range((a["events"] as Array).size()):
		var event: Dictionary = a["events"][index]
		assert_eq(event["seq"], index, "all v3 events have exact monotonic seq")
		match String(event["type"]):
			"deploy": deploys.append(event)
			"path": paths.append(event)
			"move": moves.append(event)
			"obstacle_use": uses.append(event)
			"contact": contacts.append(event)
			"technique": cues[String(event["animation_cue"])] = true
	assert_eq(deploys.size(), 2)
	assert_eq(deploys[0]["position"], {"zone": "qinghe_west", "cell": [0, 2]})
	assert_eq(deploys[1]["position"], {"zone": "qinghe_east", "cell": [4, 2]})
	assert_gt(paths.size(), 0)
	assert_eq(paths[0]["intended_action_kind"], "basic_contact")
	assert_eq((paths[0]["executed_positions"] as Array).size(), 2,
		"first spatial batch executes exactly one edge")
	assert_eq((paths[0]["planned_positions"] as Array).slice(0, 2), paths[0]["executed_positions"])
	assert_true((paths[0]["obstacle_refs_avoided"] as Array).has("market_mud"))
	var first_path: Dictionary = paths[0]
	var target_deploy: Dictionary = {}
	var occupied: Dictionary = {}
	for deploy_v in deploys:
		var deploy: Dictionary = deploy_v
		occupied[arena.position_key(deploy["position"])] = String(deploy["unit_id"])
		if String(deploy["unit_id"]) == String(first_path["target_id"]):
			target_deploy = deploy
	occupied.erase(arena.position_key(first_path["from"]))
	var without_target := occupied.duplicate()
	without_target.erase(arena.position_key(target_deploy["position"]))
	var contact_goals: Array = []
	for goal_v in arena.neighbors(target_deploy["position"], without_target):
		if not occupied.has(arena.position_key(goal_v)):
			contact_goals.append(goal_v)
	var canonical := arena.best_path(first_path["from"], contact_goals, occupied)
	assert_eq(first_path["planned_positions"], canonical["positions"],
		"combat producer, not replay, owns canonical target/path planning")
	var certificate_path := {"positions": first_path["planned_positions"],
		"total_cost": first_path["total_cost"], "steps": first_path["steps"]}
	assert_true(BattleSim._spatial_path_certificate_valid(arena, first_path["from"],
		target_deploy["position"], contact_goals, occupied, String(first_path["decision_kind"]),
		first_path["planned_obstacle_use"], certificate_path, first_path["obstacle_refs_avoided"]))
	var fake_avoided: Array = (first_path["obstacle_refs_avoided"] as Array).duplicate()
	fake_avoided.clear()
	assert_false(BattleSim._spatial_path_certificate_valid(arena, first_path["from"],
		target_deploy["position"], contact_goals, occupied, String(first_path["decision_kind"]),
		first_path["planned_obstacle_use"], certificate_path, fake_avoided),
		"producer refuses an incomplete counterfactual obstacle truth set before publish")
	var detour_positions: Array = (first_path["planned_positions"] as Array).duplicate(true)
	assert_gt(detour_positions.size(), 2)
	if detour_positions.size() > 2:
		detour_positions.insert(2, (detour_positions[0] as Dictionary).duplicate(true))
		detour_positions.insert(3, (detour_positions[1] as Dictionary).duplicate(true))
		var detour_path := {"positions": detour_positions,
			"total_cost": arena.path_cost(detour_positions), "steps": detour_positions.size() - 1}
		var detour_goals: Array = [detour_positions.back()] \
				if String(first_path["decision_kind"]) == "cover_reposition" else contact_goals
		var detour_avoided := BattleSim._counterfactual_avoided(arena, first_path["from"],
			detour_goals, occupied, detour_path)
		assert_false(BattleSim._spatial_path_certificate_valid(arena, first_path["from"],
			target_deploy["position"], contact_goals, occupied, String(first_path["decision_kind"]),
			first_path["planned_obstacle_use"], detour_path, detour_avoided),
			"producer rejects a legal, self-consistent detour that is not the canonical best path")
	assert_gt(moves.size(), 0)
	assert_gt(uses.size(), 0, "deployment chokepoint establishes one explicit active use")
	assert_gt(contacts.size(), 0)
	assert_gte(cues.size(), 2, "production carrier reaches at least two distinct skill cues")
	assert_true(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
		_libs["loadouts"], _libs["skills"], _libs["mindlaws"], a["events"]),
		"combat closes authored setup/SkillDef facts before publishing v3")
	assert_not_null(SkeletonBattleReplay.project(a, arena), "pure v3 replay must accept producer output")


func test_spatial_authored_certificate_rejects_deploy_skill_and_reinforce_frontier_drift() -> void:
	var setup := _seed_setup("qinghe_spatial_duel")
	var arena := _arena(setup.topology_id)
	var report := BattleSim.resolve_with(setup, 7, [], _libs, arena)
	var deploy_drift: Array = (report["events"] as Array).duplicate(true)
	for event_v in deploy_drift:
		var event: Dictionary = event_v
		if String(event["type"]) == BattleSim.EV_DEPLOY:
			event["position"] = {"zone": "qinghe_west", "cell": [0, 1]}
			break
	assert_false(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
		_libs["loadouts"], _libs["skills"], _libs["mindlaws"], deploy_drift),
		"authored deployment start is producer-owned")

	var skill_drift: Array = (report["events"] as Array).duplicate(true)
	for event_v in skill_drift:
		var event: Dictionary = event_v
		if String(event["type"]) == BattleSim.EV_TECHNIQUE and event["skill_id"] != null:
			event["action_kind"] = "buff" if String(event["action_kind"]) != "buff" else "control"
			break
	assert_false(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
		_libs["loadouts"], _libs["skills"], _libs["mindlaws"], skill_drift),
		"SkillDef action_type is certified before report publication")

	var hit_skill_drift: Array = (report["events"] as Array).duplicate(true)
	for event_v in hit_skill_drift:
		var event: Dictionary = event_v
		if [BattleSim.EV_HIT, BattleSim.EV_MISS].has(String(event["type"])):
			event["skill"] = "skill.forged"
			break
	assert_false(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
		_libs["loadouts"], _libs["skills"], _libs["mindlaws"], hit_skill_drift),
		"hit/miss skill identity is certified against its technique")

	var effect_drift: Array = (report["events"] as Array).duplicate(true)
	var authored_technique_index := -1
	var effect_result_index := -1
	for index in range(effect_drift.size()):
		var event: Dictionary = effect_drift[index]
		if String(event["type"]) == BattleSim.EV_TECHNIQUE and event["skill_id"] != null:
			var skill: SkillDef = _libs["skills"][String(event["skill_id"])]
			var has_shield := false
			for effect_v in skill.effects:
				has_shield = has_shield or String(effect_v.get("type", "")) == "shield"
			if not has_shield:
				authored_technique_index = index
		if String(event["type"]) == BattleSim.EV_RESULT:
			effect_result_index = index
	assert_gte(authored_technique_index, 0)
	assert_gte(effect_result_index, 0)
	if authored_technique_index >= 0 and effect_result_index >= 0:
		var technique: Dictionary = effect_drift[authored_technique_index]
		var skill_id := String(technique["skill_id"])
		effect_drift.insert(effect_result_index, {"seq": effect_result_index,
			"turn": int((effect_drift[effect_result_index] as Dictionary)["turn"]),
			"type": BattleSim.EV_SHIELD, "technique_event_seq": authored_technique_index,
			"actor": String((technique["target_ids"] as Array)[0]),
			"amount": 1, "source": "skill:" + skill_id})
		for seq in range(effect_result_index + 1, effect_drift.size()):
			(effect_drift[seq] as Dictionary)["seq"] = seq
		assert_false(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
			_libs["loadouts"], _libs["skills"], _libs["mindlaws"], effect_drift),
			"combat producer rejects a consequence absent from the authored SkillDef")

	var reserve_raw := setup.to_dict()
	var base_enemy: Dictionary = (reserve_raw["units"][1] as Dictionary).duplicate(true)
	var first_reserve: Dictionary = base_enemy.duplicate(true)
	first_reserve["id"] = "reserve_first"
	first_reserve["wave"] = 1
	first_reserve["cell"] = [4, 4]
	first_reserve["character"]["id"] = "npc.qinghe.reserve_first"
	var later_reserve: Dictionary = base_enemy.duplicate(true)
	later_reserve["id"] = "reserve_later"
	later_reserve["wave"] = 1
	later_reserve["cell"] = [4, 3]
	later_reserve["character"]["id"] = "npc.qinghe.reserve_later"
	(reserve_raw["units"] as Array).append(first_reserve)
	(reserve_raw["units"] as Array).append(later_reserve)
	var reserve_setup := EncounterSetup.from_dict(reserve_raw)
	assert_not_null(reserve_setup)
	if reserve_setup != null:
		var later_first: Array = (report["events"] as Array).duplicate(true)
		var result_index := -1
		for index in range(later_first.size()):
			if String((later_first[index] as Dictionary)["type"]) == BattleSim.EV_RESULT:
				result_index = index
				break
		assert_gte(result_index, 0)
		if result_index >= 0:
			var turn := int((later_first[result_index] as Dictionary)["turn"])
			later_first.insert(result_index, {"seq": result_index, "turn": turn,
				"type": BattleSim.EV_REINFORCE, "actor": "reserve_later", "wave": 1,
				"zone": "qinghe_east", "position": {"zone": "qinghe_east", "cell": [4, 3]}})
			for seq in range(result_index + 1, later_first.size()):
				(later_first[seq] as Dictionary)["seq"] = seq
			assert_false(BattleSim._spatial_report_authored_certificate_valid(reserve_setup,
				arena, _libs["loadouts"], _libs["skills"], _libs["mindlaws"], later_first),
				"a later authored reserve cannot jump an unreleased earlier declaration")


func test_spatial_authored_certificate_rejects_contact_ledger_forgery() -> void:
	var setup := _seed_setup("qinghe_spatial_duel")
	var arena := _arena(setup.topology_id)
	var report := BattleSim.resolve_with(setup, 7, [], _libs, arena)
	var technique_index := -1
	var contact_ref := -1
	for index in range((report["events"] as Array).size()):
		var event: Dictionary = report["events"][index]
		if String(event.get("type", "")) != BattleSim.EV_TECHNIQUE \
				or (event.get("target_ids", []) as Array).size() != 1:
			continue
		var refs: Array = event.get("contact_event_seqs", [])
		if refs.size() == 1 and typeof(refs[0]) == TYPE_INT:
			technique_index = index
			contact_ref = int(refs[0])
			break
	assert_gte(technique_index, 0)
	assert_gte(contact_ref, 0)
	if technique_index < 0 or contact_ref < 0:
		return
	var technique: Dictionary = report["events"][technique_index]
	var contact: Dictionary = report["events"][contact_ref]
	var actor := String(contact["actor"])
	var target := String(contact["target"])
	var move_decision_seq := -1
	for index in range(technique_index):
		var event: Dictionary = report["events"][index]
		if String(event.get("type", "")) == BattleSim.EV_DECISION \
				and String(event.get("actor", "")) == actor \
				and String(event.get("row_id", "")) == "move":
			move_decision_seq = index
	assert_gte(move_decision_seq, 0, "carrier exposes an earlier move decision for a distinct binding")
	assert_true(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
		_libs["loadouts"], _libs["skills"], _libs["mindlaws"], report["events"]))

	var wrong_position: Array = (report["events"] as Array).duplicate(true)
	(wrong_position[contact_ref] as Dictionary)["target_position"] = contact["actor_position"]
	(wrong_position[contact_ref] as Dictionary)["range"] = 1
	assert_false(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
		_libs["loadouts"], _libs["skills"], _libs["mindlaws"], wrong_position),
		"contact positions must equal live occupied positions")

	var duplicate_contact: Array = (report["events"] as Array).duplicate(true)
	var duplicate := contact.duplicate(true)
	duplicate["reason"] = "maintained_in_range"
	duplicate["prior_contact_event_seq"] = contact_ref
	_insert_spatial_event(duplicate_contact, technique_index, duplicate)
	assert_false(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
		_libs["loadouts"], _libs["skills"], _libs["mindlaws"], duplicate_contact),
		"one decision cannot emit duplicate actor/target contact")

	var reused_contact: Array = (report["events"] as Array).duplicate(true)
	_insert_spatial_event(reused_contact, technique_index + 1, technique)
	assert_false(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
		_libs["loadouts"], _libs["skills"], _libs["mindlaws"], reused_contact),
		"one contact cannot authorize a second technique")

	var occupied: Dictionary = {}
	occupied[arena.position_key(contact["target_position"])] = target
	var destinations: Array = arena.neighbors(contact["actor_position"], occupied)
	assert_gt(destinations.size(), 0)
	if not destinations.is_empty():
		var destination: Dictionary = destinations[0]
		var move_event := {"seq": technique_index, "turn": int(technique["turn"]),
			"type": BattleSim.EV_MOVE, "actor": actor,
			"from_zone": String(contact["actor_position"]["zone"]),
			"from_cell": (contact["actor_position"]["cell"] as Array).duplicate(),
			"to_zone": String(destination["zone"]),
			"to_cell": (destination["cell"] as Array).duplicate()}
		var moved_between: Array = (report["events"] as Array).duplicate(true)
		_insert_spatial_event(moved_between, technique_index, move_event)
		assert_false(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
			_libs["loadouts"], _libs["skills"], _libs["mindlaws"], moved_between),
			"movement invalidates contact before technique")

	var died_between: Array = (report["events"] as Array).duplicate(true)
	_insert_spatial_event(died_between, technique_index,
		{"seq": technique_index, "turn": int(technique["turn"]),
			"type": BattleSim.EV_DEATH, "actor": target, "by": actor})
	assert_false(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
		_libs["loadouts"], _libs["skills"], _libs["mindlaws"], died_between),
		"death invalidates contact before technique")

	if move_decision_seq >= 0:
		var newer := contact.duplicate(true)
		newer["decision_event_seq"] = move_decision_seq
		newer["reason"] = "maintained_in_range"
		newer["prior_contact_event_seq"] = contact_ref
		var stale_reference: Array = (report["events"] as Array).duplicate(true)
		_insert_spatial_event(stale_reference, technique_index, newer)
		assert_false(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
			_libs["loadouts"], _libs["skills"], _libs["mindlaws"], stale_reference),
			"technique must cite the latest contact, not a valid historical contact")

		var orphan: Array = (report["events"] as Array).duplicate(true)
		_insert_spatial_event(orphan, technique_index + 1, newer)
		assert_false(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
			_libs["loadouts"], _libs["skills"], _libs["mindlaws"], orphan),
			"every authored contact must be consumed by exactly one technique")


func test_spatial_authored_certificate_binds_passive_owner_trigger_and_charge_budget() -> void:
	var setup := _seed_setup("qinghe_spatial_duel")
	var arena := _arena(setup.topology_id)
	var report := BattleSim.resolve_with(setup, 7, [], _libs, arena)
	var deploys: Array = []
	for event_v in report["events"]:
		var event: Dictionary = event_v
		if String(event["type"]) == BattleSim.EV_DEPLOY:
			deploys.append(event.duplicate(true))
	assert_eq(deploys.size(), 2)
	if deploys.size() != 2:
		return
	for deploy_index in range(deploys.size()):
		(deploys[deploy_index] as Dictionary)["seq"] = deploy_index
	var forged_run: Array = deploys.duplicate(true)
	forged_run.append({"seq": 2, "turn": 0, "type": BattleSim.EV_PASSIVE,
		"actor": "player", "passive": "mindlaw.poyao_jue",
		"event": "on_battle_start", "fired": true})
	forged_run.append({"seq": 3, "turn": 0, "type": BattleSim.EV_REACTION_CHARGE,
		"actor": "player", "passive": "mindlaw.poyao_jue"})
	forged_run.append({"seq": 4, "turn": 0, "type": BattleSim.EV_STATUS_APPLIED,
		"actor": "player", "status": "status.poyao",
		"source": "passive:mindlaw.poyao_jue", "stacks": 1,
		"duration": -1, "merged": false})
	assert_false(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
		_libs["loadouts"], _libs["skills"], _libs["mindlaws"], forged_run),
		"a globally valid passive cannot be forged onto an actor that does not own it")

	var authorized_loadouts: Dictionary = (_libs["loadouts"] as Dictionary).duplicate()
	var poyao_loadout: LoadoutDef = (authorized_loadouts["npc.qinghe.chen_yu"] as LoadoutDef).duplicate_def()
	poyao_loadout.passive_id = "mindlaw.poyao_jue"
	authorized_loadouts["npc.qinghe.chen_yu"] = poyao_loadout
	assert_true(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
		authorized_loadouts, _libs["skills"], _libs["mindlaws"], forged_run),
		"one owned passive fire with its authored trigger/effect stays admissible")

	var wrong_trigger: Array = forged_run.duplicate(true)
	(wrong_trigger[2] as Dictionary)["event"] = "on_hit_taken"
	assert_false(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
		authorized_loadouts, _libs["skills"], _libs["mindlaws"], wrong_trigger),
		"a passive event must name its MindlawDef trigger")

	var over_budget: Array = forged_run.duplicate(true)
	for extra_v in (forged_run as Array).slice(2):
		var extra: Dictionary = (extra_v as Dictionary).duplicate(true)
		extra["seq"] = int(extra["seq"]) + 3
		over_budget.append(extra)
	assert_false(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
		authorized_loadouts, _libs["skills"], _libs["mindlaws"], over_budget),
		"passive fires cannot exceed MindlawDef.charges_per_battle")

	var stale_reactive: Array = (report["events"] as Array).duplicate(true)
	var first_technique_by_actor: Dictionary = {}
	var stale_passive_index := -1
	var stale_technique_seq := -1
	for event_index in range(stale_reactive.size()):
		var event: Dictionary = stale_reactive[event_index]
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
		assert_eq(String((stale_reactive[stale_passive_index + 1] as Dictionary)["type"]),
			BattleSim.EV_REACTION_CHARGE)
		assert_eq(String((stale_reactive[stale_passive_index + 2] as Dictionary)["type"]),
			BattleSim.EV_SHIELD)
		for event_index in range(stale_passive_index, stale_passive_index + 3):
			(stale_reactive[event_index] as Dictionary)["technique_event_seq"] = stale_technique_seq
		assert_false(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
			_libs["loadouts"], _libs["skills"], _libs["mindlaws"], stale_reactive),
			"a reactive passive cannot cite an older technique that happened to share its actor")


func test_spatial_reinforcement_frontier_does_not_skip_a_blocked_earlier_candidate() -> void:
	var raw := _seed_setup("qinghe_spatial_duel").to_dict()
	var units: Array = raw["units"]
	var first: Dictionary = (units[1] as Dictionary).duplicate(true)
	first["id"] = "reserve_first"
	first["wave"] = 1
	first["cell"] = [4, 0]
	first["character"]["id"] = "npc.qinghe.reserve_first"
	var later: Dictionary = (units[1] as Dictionary).duplicate(true)
	later["id"] = "reserve_later"
	later["wave"] = 1
	later["cell"] = [4, 4]
	later["character"]["id"] = "npc.qinghe.reserve_later"
	units.append(first)
	units.append(later)
	var setup := EncounterSetup.from_dict(raw)
	assert_not_null(setup)
	if setup == null:
		return
	var arena := _arena(setup.topology_id)
	var assembled: Dictionary = BattleAssembler.assemble(setup, arena)
	var state: Dictionary = assembled["state"]
	state["units"]["rival"]["hp"] = 0
	state["units"]["player"]["zone"] = "qinghe_east"
	state["units"]["player"]["cell"] = {"x": 4, "y": 0}
	var ctx := {"arena": arena, "order": assembled["order"], "events": [],
		"turn": 1, "spatial": true, "next_seq": 0}
	var next := BattleSim._reinforce(state, ctx)
	assert_false(bool(next["units"]["reserve_first"]["onfield"]))
	assert_false(bool(next["units"]["reserve_later"]["onfield"]),
		"a later declaration cannot jump an occupied earlier reinforcement start")
	assert_eq(ctx["events"], [])


func test_spatial_position_mutating_skill_preflight_keeps_rng_and_inputs_unchanged() -> void:
	var setup := _seed_setup("qinghe_spatial_duel")
	var arena := _arena(setup.topology_id)
	var base_setup := setup.to_dict()
	var base_arena := arena.to_dict()
	for mode in ["action", "move_self", "move_target"]:
		var libs := _libs.duplicate(true)
		var skill: SkillDef = (libs["skills"] as Dictionary)["skill.blade.pofeng_dao"].duplicate_def()
		if mode == "action":
			skill.action_type = "move"
		else:
			skill.effects.append({"type": mode})
		(libs["skills"] as Dictionary)[skill.id] = skill
		var probe := BattleSim.resolve_probe(setup, 7, [], libs, arena)
		assert_eq(probe["rng_cursor"], 0, "%s rejection happens before RNG" % mode)
		assert_eq(probe["report"]["events"], [])
		assert_eq(setup.to_dict(), base_setup)
		assert_eq(arena.to_dict(), base_arena)
		assert_push_error("position-mutating")


func test_spatial_cue_closure_rejects_missing_and_duplicate_before_rng() -> void:
	var setup := _seed_setup("qinghe_spatial_duel")
	var arena := _arena(setup.topology_id)
	var base_setup := setup.to_dict()
	var base_arena := arena.to_dict()
	for mode in ["missing", "duplicate", "reserved", "malformed"]:
		var libs := _libs.duplicate(true)
		var pofeng: SkillDef = (libs["skills"] as Dictionary)["skill.blade.pofeng_dao"].duplicate_def()
		if mode == "missing":
			pofeng.animation_cue = ""
		elif mode == "duplicate":
			var pudao: SkillDef = (libs["skills"] as Dictionary)["skill.blade.pudao_kan"]
			pofeng.animation_cue = pudao.animation_cue
		else:
			var raw := pofeng.to_dict()
			raw["animation_cue"] = "basic_attack" if mode == "reserved" else "bad-cue"
			pofeng = SkillDef.from_dict(raw)
			assert_null(pofeng)
			assert_push_error("animation_cue")
		(libs["skills"] as Dictionary)["skill.blade.pofeng_dao"] = pofeng
		var probe := BattleSim.resolve_probe(setup, 7, [], libs, arena)
		assert_eq(probe["rng_cursor"], 0)
		assert_eq(probe["report"]["events"], [])
		assert_eq(setup.to_dict(), base_setup)
		assert_eq(arena.to_dict(), base_arena)
		if mode == "missing":
			assert_push_error("cue closure")
		elif mode == "duplicate":
			assert_push_error("animation_cue is duplicated")
		else:
			assert_push_error("is unavailable")


func test_a11_control_and_oneshot_close_both_production_spatial_carriers() -> void:
	var oneshot: LoadoutDef = (_libs["loadouts"] as Dictionary)["npc.qinghe.chen_yu.oneshot"]
	var repeated_benlei := 0
	for slot_v in oneshot.slots:
		if String((slot_v as Dictionary)["skill_id"]) == "skill.blade.benlei_dao":
			repeated_benlei += 1
	assert_eq(repeated_benlei, 2, "the same SkillDef/cue owner may appear in two priority slots")
	for carrier in A11_SPATIAL_CARRIERS:
		for loadout_id_v in A11_PLAYER_CUES:
			var loadout_id := String(loadout_id_v)
			var setup := _setup_with_player_loadout(carrier, loadout_id)
			assert_not_null(setup)
			if setup == null:
				continue
			var arena := _arena(setup.topology_id)
			var setup_before := setup.to_dict()
			var arena_before := arena.to_dict()
			var expected: Dictionary = A11_PLAYER_CUES[loadout_id]
			var saw_exact_cue := false
			for seed in range(1, A11_CUE_SEED_WINDOW + 1):
				var probe := BattleSim.resolve_probe(setup, seed, [], _libs, arena)
				var report: Dictionary = probe["report"]
				assert_false(report.has("error"), "%s must admit %s" % [carrier, loadout_id])
				assert_eq(int(report["schema_version"]), BattleSim.SPATIAL_REPORT_SCHEMA_VERSION)
				assert_ne(probe["rng_cursor"], 0)
				assert_eq(setup.to_dict(), setup_before)
				assert_eq(arena.to_dict(), arena_before)
				assert_true(BattleSim._spatial_report_authored_certificate_valid(setup, arena,
					_libs["loadouts"], _libs["skills"], _libs["mindlaws"], report["events"]))
				assert_not_null(SkeletonBattleReplay.project(report, arena))
				for event_v in report["events"]:
					var event: Dictionary = event_v
					if String(event.get("type", "")) == BattleSim.EV_TECHNIQUE \
							and String(event.get("actor", "")) == "player" \
							and String(event.get("skill_id", "")) == String(expected["skill_id"]):
						assert_eq(String(event["animation_cue"]), String(expected["cue"]))
						saw_exact_cue = true
				if saw_exact_cue:
					break
			assert_true(saw_exact_cue, "%s must execute %s" % [carrier, expected["skill_id"]])


func test_a11_existing_legacy_encounters_keep_report_and_rng_identity() -> void:
	var legacy_libs := _legacy_a11_skill_libs()
	var comparisons := 0
	for encounter_name in A11_LEGACY_IDENTITY_ENCOUNTERS:
		var setup := _seed_setup(encounter_name)
		assert_not_null(setup)
		if setup == null:
			continue
		var arena := _arena(setup.topology_id)
		assert_eq(arena.schema_version, TacticalMapSpec.LEGACY_SCHEMA_VERSION,
			"identity carrier must remain a legacy v1 arena")
		var setup_before := setup.to_dict()
		var arena_before := arena.to_dict()
		for seed in range(1, A11_LEGACY_IDENTITY_SEEDS + 1):
			var current := BattleSim.resolve_probe(setup, seed, [], _libs, arena)
			var legacy := BattleSim.resolve_probe(setup, seed, [], legacy_libs, arena)
			assert_eq(current["report"], legacy["report"],
				"SkillDef v2 cue metadata cannot change legacy report: %s seed %d" % [encounter_name, seed])
			assert_eq(current["rng_cursor"], legacy["rng_cursor"],
				"SkillDef v2 cue metadata cannot move legacy RNG: %s seed %d" % [encounter_name, seed])
			comparisons += 1
		assert_eq(setup.to_dict(), setup_before)
		assert_eq(arena.to_dict(), arena_before)
	assert_eq(comparisons, A11_LEGACY_IDENTITY_ENCOUNTERS.size() * A11_LEGACY_IDENTITY_SEEDS,
		"nine affected legacy carriers x the bounded 32-seed window")


func test_spatial_breakout_stance_is_rejected_before_rng() -> void:
	for carrier in A11_SPATIAL_CARRIERS:
		var setup := _setup_with_player_loadout(carrier,
			"npc.qinghe.chen_yu.breakout_focus")
		var arena := _arena(setup.topology_id)
		var setup_before := setup.to_dict()
		var arena_before := arena.to_dict()
		var probe := BattleSim.resolve_probe(setup, 7, [], _libs, arena)
		assert_eq(probe["rng_cursor"], 0, "legacy flee is rejected before RNG creation")
		assert_eq(probe["report"]["events"], [])
		assert_eq(setup.to_dict(), setup_before)
		assert_eq(arena.to_dict(), arena_before)
		assert_push_error("legacy breakout/flee stance")


func test_spatial_buff_and_heal_each_emit_one_non_damage_technique() -> void:
	for action_kind in ["buff", "heal"]:
		var skill_id := "skill.test.spatial_%s" % action_kind
		var player_loadout := "npc.test.spatial_%s" % action_kind
		var libs := _libs_with_content(
			{player_loadout: {"character_id": player_loadout,
				"slots": [{"skill_id": skill_id, "target_rule": "self"}]},
			"npc.test.spatial_basic": {"character_id": "npc.test.spatial_basic", "slots": []}},
			{skill_id: {"schema_version": 2, "id": skill_id, "display_name": action_kind,
				"school": "internal", "tags": [], "action_type": action_kind,
				"cooldown": 0, "qi_cost": 0, "range": 0, "power": 0,
				"damage_type": "internal", "target_rules_allowed": ["self"],
				"target_rule_default": "self",
				"effects": [{"type": "shield", "amount": 1}],
				"animation_cue": "palm_cold_wave"}}, {})
		var raw := _seed_setup("qinghe_spatial_duel").to_dict()
		(raw["units"][0] as Dictionary)["loadout_id"] = player_loadout
		(raw["units"][1] as Dictionary)["loadout_id"] = "npc.test.spatial_basic"
		var setup := EncounterSetup.from_dict(raw)
		assert_not_null(setup)
		if setup == null:
			continue
		var report := _resolve(setup, 7, libs)
		var decision_seqs: Dictionary = {}
		var technique_counts: Dictionary = {}
		var player_damage_events := 0
		for event_v in report["events"]:
			var event: Dictionary = event_v
			if String(event["type"]) == BattleSim.EV_DECISION \
					and String(event.get("actor", "")) == "player" \
					and String(event.get("skill_id", "")) == skill_id:
				decision_seqs[int(event["seq"])] = true
			if String(event["type"]) == BattleSim.EV_TECHNIQUE \
					and String(event.get("actor", "")) == "player":
				var decision_seq := int(event["decision_event_seq"])
				technique_counts[decision_seq] = int(technique_counts.get(decision_seq, 0)) + 1
				assert_eq(String(event["action_kind"]), action_kind)
				assert_eq(event["target_ids"], ["player"])
				assert_eq(event["contact_event_seqs"], [null])
			if [BattleSim.EV_HIT, BattleSim.EV_MISS, BattleSim.EV_DAMAGE].has(String(event["type"])) \
					and String(event.get("actor", "")) == "player":
				player_damage_events += 1
		assert_gt(decision_seqs.size(), 0)
		for decision_seq_v in decision_seqs:
			assert_eq(int(technique_counts.get(int(decision_seq_v), 0)), 1,
				"each %s decision emits exactly one technique" % action_kind)
		assert_eq(player_damage_events, 0, "spatial %s never falls into hit/damage" % action_kind)
		assert_not_null(SkeletonBattleReplay.project(report, _arena(setup.topology_id)))


func test_spatial_multi_target_emits_contacts_then_exactly_one_technique() -> void:
	var setup := _seed_setup("qinghe_spatial_duel")
	var arena := _arena(setup.topology_id)
	var assembled: Dictionary = BattleAssembler.assemble(setup, arena)
	var state: Dictionary = assembled["state"]
	state["units"]["player"]["zone"] = "qinghe_west"
	state["units"]["player"]["cell"] = {"x": 1, "y": 3}
	state["units"]["rival"]["zone"] = "qinghe_west"
	state["units"]["rival"]["cell"] = {"x": 2, "y": 3}
	var rival_two: Dictionary = (state["units"]["rival"] as Dictionary).duplicate(true)
	rival_two["zone"] = "qinghe_west"
	rival_two["cell"] = {"x": 1, "y": 4}
	state["units"]["rival_two"] = rival_two
	var skill := SkillDef.from_dict({"schema_version": 2, "id": "skill.test.spatial_multi",
		"display_name": "multi", "school": "external", "tags": [], "action_type": "attack",
		"cooldown": 0, "qi_cost": 0, "range": 1, "power": 100,
		"damage_type": "physical", "target_rules_allowed": ["all_adjacent_enemies"],
		"target_rule_default": "all_adjacent_enemies", "effects": [{"type": "damage"}],
		"animation_cue": "fist_sweeping_arc"})
	assert_not_null(skill)
	if skill == null:
		return
	var ctx := {"arena": arena, "events": [], "turn": 1, "spatial": true,
		"next_seq": 0, "decision_seq": 42, "latest_contact": {}, "last_move_target": {}}
	var technique_seq := BattleSim._emit_spatial_technique(state, ctx, "player",
		{"target_ids": ["rival", "rival_two"]}, skill)
	assert_eq(technique_seq, 2)
	assert_eq((ctx["events"] as Array).size(), 3)
	assert_eq((ctx["events"][0] as Dictionary)["type"], BattleSim.EV_CONTACT)
	assert_eq((ctx["events"][1] as Dictionary)["type"], BattleSim.EV_CONTACT)
	var technique: Dictionary = ctx["events"][2]
	assert_eq(technique["type"], BattleSim.EV_TECHNIQUE)
	assert_eq(technique["target_ids"], ["rival", "rival_two"])
	assert_eq(technique["contact_event_seqs"], [0, 1])


func test_legacy_arena_stays_report_v2_without_spatial_event_keys() -> void:
	var setup := _seed_setup("duel_rival")
	var report := BattleSim.resolve_with(setup, 7, [], _libs, _arena(setup.topology_id))
	assert_eq(report["schema_version"], BattleSim.REPORT_SCHEMA_VERSION)
	assert_ne(report["schema_version"], BattleSim.SPATIAL_REPORT_SCHEMA_VERSION)
	for event_v in report["events"]:
		var event: Dictionary = event_v
		assert_false(event.has("seq"), "legacy event shape must remain byte-compatible")
		assert_false([BattleSim.EV_DEPLOY, BattleSim.EV_PATH, BattleSim.EV_CONTACT,
			BattleSim.EV_TECHNIQUE, BattleSim.EV_OBSTACLE_USE, BattleSim.EV_OBSTACLE_EFFECT].has(String(event["type"])))


func test_move_commits_zone_and_cell_atomically_and_reconciles_consecutive_moves() -> void:
	var arena := _arena("topology.arena.narrow_alley")
	var assembled: Dictionary = BattleAssembler.assemble(_seed_setup("duel_rival"), arena)
	var state: Dictionary = assembled["state"]
	var ctx := {"arena": arena, "events": [], "turn": 1}
	var moved := BattleSim._resolve_decision(state, ctx, "player", {"row_id": "move"})
	assert_eq((ctx["events"] as Array).size(), 1)
	var event: Dictionary = (ctx["events"] as Array)[0]
	assert_eq(event["movement_schema_version"], BattleSim.MOVEMENT_PAYLOAD_SCHEMA_VERSION)
	assert_eq(moved["units"]["player"]["zone"], event["to_zone"])
	assert_eq([moved["units"]["player"]["cell"]["x"], moved["units"]["player"]["cell"]["y"]], event["to_cell"])
	var ctx2 := {"arena": arena, "events": [], "turn": 2}
	var moved2 := BattleSim._resolve_decision(moved, ctx2, "player", {"row_id": "move"})
	if not (ctx2["events"] as Array).is_empty():
		var event2: Dictionary = (ctx2["events"] as Array)[0]
		assert_eq(event2["from_zone"], moved["units"]["player"]["zone"])
		assert_eq(event2["from_cell"], [moved["units"]["player"]["cell"]["x"], moved["units"]["player"]["cell"]["y"]])
		assert_eq([moved2["units"]["player"]["cell"]["x"], moved2["units"]["player"]["cell"]["y"]], event2["to_cell"])


func test_temple_thunder_guard_production_fixture_naturally_moves_then_resolves() -> void:
	var report := _resolve(_seed_setup("temple_thunder_guard"), 1)
	var moves: Array = []
	var saw_skill := false
	var saw_hit := false
	var saw_damage := false
	for event_v in report["events"]:
		var event: Dictionary = event_v
		if String(event.get("type", "")) == "move":
			moves.append(event)
		if String(event.get("type", "")) == "decision" and String(event.get("skill_id", "")).begins_with("skill."):
			saw_skill = true
		if String(event.get("type", "")) == "hit":
			saw_hit = true
		if String(event.get("type", "")) == "damage":
			saw_damage = true
	assert_gt(moves.size(), 0, "真实破庙触发模板必须自然产生至少一次 move")
	var move: Dictionary = moves[0]
	assert_eq(move["from_zone"], "exit_front")
	assert_eq(move["to_zone"], "player_pocket")
	assert_eq(move["from_cell"], [0, 0])
	assert_eq(move["to_cell"], [0, 0])
	assert_true(saw_skill and saw_hit and saw_damage, "move 后必须继续产生招式/命中/伤害事件")
	assert_false(String(report["result"]).is_empty(), "真实模板必须完成到终局")
	var final_player: Dictionary = report["final_state"]["units"]["player"]
	assert_eq(final_player["zone"], move["to_zone"])
	assert_eq([final_player["cell"]["x"], final_player["cell"]["y"]], move["to_cell"])


func test_duel_rival_production_fixture_naturally_moves_before_damage() -> void:
	var setup := _seed_setup("duel_rival")
	var arena := _arena(setup.topology_id)
	var first := BattleSim.resolve_probe(setup, 1, [], _libs, arena)
	var repeat := BattleSim.resolve_probe(setup, 1, [], _libs, arena)
	assert_eq(first["report"], repeat["report"],
		"declared production seed must produce a byte-identical rival report")
	assert_eq(int(first["rng_cursor"]), int(repeat["rng_cursor"]),
		"declared production seed must consume the same named battle-stream cursor")
	var report: Dictionary = first["report"]
	var move_index := -1
	var skill_index := -1
	var hit_index := -1
	var damage_index := -1
	var move: Dictionary = {}
	for i in range((report["events"] as Array).size()):
		var event: Dictionary = (report["events"] as Array)[i]
		var event_type := String(event.get("type", ""))
		if move_index < 0 and event_type == BattleSim.EV_MOVE:
			move_index = i
			move = event
		if skill_index < 0 and event_type == BattleSim.EV_DECISION \
				and String(event.get("skill_id", "")).begins_with("skill."):
			skill_index = i
		if hit_index < 0 and event_type == BattleSim.EV_HIT:
			hit_index = i
		if damage_index < 0 and event_type == BattleSim.EV_DAMAGE:
			damage_index = i
	assert_gte(move_index, 0, "production duel_rival must naturally emit a move")
	assert_true(skill_index > move_index and hit_index > move_index and damage_index > move_index,
		"the natural move must precede the first skill, hit, and damage events")
	if move_index < 0:
		return
	assert_eq(move["movement_schema_version"], BattleSim.MOVEMENT_PAYLOAD_SCHEMA_VERSION)
	assert_eq(move["actor"], "player")
	assert_eq(move["from_zone"], "exit_far")
	assert_eq(move["from_cell"], [0, 0])
	assert_eq(move["to_zone"], "player_stand")
	assert_eq(move["to_cell"], [0, 1])
	var final_player: Dictionary = report["final_state"]["units"]["player"]
	assert_eq(final_player["zone"], move["to_zone"])
	assert_eq([final_player["cell"]["x"], final_player["cell"]["y"]], move["to_cell"],
		"the report final state must reconcile with the canonical move destination")


func test_different_seed_can_differ() -> void:
	# 不强断言必不同（可能巧合），只验 resolve 消费 seed：跑一批，至少两种结果或两种 hash。
	var setup := _seed_setup("duel_standoff")
	var hashes := {}
	for s in [1, 2, 3, 7, 11, 19, 101, 777]:
		hashes[_resolve(setup, s)["final_state_hash"]] = true
	assert_gt(hashes.size(), 1, "不同 seed 至少产出 >1 种终态（seed 确实影响掷骰）")


# ---------- 结构不变量②：每 Action 标注来源 ----------

func test_invariant_actions_annotated() -> void:
	var rep := _resolve(_seed_setup("encircle_1v6"), 424242)
	var decisions := 0
	for e in rep["events"]:
		if e["type"] != "decision":
			continue
		decisions += 1
		assert_false(String(e["source"]).is_empty(), "decision 必标注 source")
		assert_false(String(e["row_id"]).is_empty(), "decision 必标注 row_id")
		assert_true(e.has("rule_fire") and e["rule_fire"] is Array, "decision 必带 rule_fire trace")
	assert_gt(decisions, 0, "至少有一个 decision 事件")


# ---------- 三 arena 各能 resolve ----------

func test_three_arenas_resolve() -> void:
	assert_ne(_resolve(_seed_setup("duel_standoff"), 5)["result"], "", "standoff 能 resolve 到终局")
	assert_ne(_resolve(_seed_setup("encircle_1v6"), 5)["result"], "", "encircle 能 resolve 到终局")
	var rep := _resolve(_narrow_duel(), 5)
	assert_ne(rep["result"], "", "narrow_alley 能 resolve 到终局")


## narrow_alley 上一个普通对局（kill 双方），供 arena 覆盖用。
func _narrow_duel() -> EncounterSetup:
	return EncounterSetup.from_dict({
		"id": "encounter.test.narrow", "topology_id": "topology.arena.narrow_alley",
		"units": [
			{"id": "p", "side": "player", "zone": "player_stand",
				"character": {"id": "npc.p", "stats": {"hp": 120, "inner": 60, "attack": 24, "defense": 10, "speed": 14}}, "loadout_id": "npc.qinghe.chen_yu"},
			{"id": "e", "side": "enemy", "zone": "alley_entrance",
				"character": {"id": "npc.e", "stats": {"hp": 100, "inner": 40, "attack": 20, "defense": 8, "speed": 12}}, "loadout_id": "npc.qinghe.chen_yu"},
		],
	})


# ---------- Bestiary v0：rival 专属 kit + #4 基线解耦 ----------
# 敌方不再全共用教众 kit：新 loadout npc.qinghe.rival（铁布衫 + 破风刀/朴刀，hp 135）= 竞争 rival，
# 落 duel_rival（narrow_alley，1v1·normal·narrow_alley·kill 空格）→ 玩家优势但可输（还 duel 竞争性）。
# duel_standoff 解耦为 #4 的 1v1 单教众统计基线（standoff，trivial 近全胜）——竞争 rival 移出此格，
# #4 分母（per-turn 受击）不受竞争 rival 的耐久拖长污染（决策确定性 → 逐 seed 胜负固定，非随机）。

func _sweep_player_wins(scenario: String, seeds: int) -> int:
	var setup := _seed_setup(scenario)
	var wins := 0
	for i in range(seeds):
		if String(_resolve(setup, i + 1)["result"]) == "win":
			wins += 1
	return wins


func test_rival_duel_is_competitive() -> void:
	# 竞争 rival：40 seed 玩家既非全胜也非全败（rival 是真威胁，非 trivial）。实测 ~71% → ~28/40。
	var wins := _sweep_player_wins("duel_rival", 40)
	assert_gt(wins, 5, "玩家应常胜（protagonist-favored，非不可能）")
	assert_lt(wins, 40, "rival 应偶尔取胜（非 trivial，还了 duel 竞争性）")


func test_duel_standoff_baseline_is_trivial() -> void:
	# #4 1v1 单教众基线：解耦后玩家近全胜（统计基线非竞争 rival）→ 确保 rival kit 未污染 #4 分母格。
	assert_gt(_sweep_player_wins("duel_standoff", 40), 36, "1v1 单教众基线玩家近全胜（rival 已移出此格）")


# ---------- Bestiary v1：encircle 三角色差异化 kit ----------
# encircle_1v6 的锁链手/弩手/头目不再全共用教众 kit，各挂 per-archetype loadout：
#   controller→擒拿手（施 status.cripple 削玩家攻/速，战斗相关控制——非 net，defeat 场景 net 惰性）·
#   crossbow→柳叶飞刀（range 3 后排 poke）· leader→护体神功被动 + 破风刀/朴刀轮换（耐久重击）。
# 目的：让 roles 与 priority_* 目标规则有集火价值。断言 #1（1v6 硬刚胜率 <10%）仍应维持（敌更强非更弱）。

func test_encircle_roles_have_distinct_loadouts() -> void:
	var setup := _seed_setup("encircle_1v6")
	var by_role := {}
	for u in setup.units:
		if String(u["side"]) != "enemy":
			continue
		for r in (u["roles"] as Array):
			by_role[r] = String(u["loadout_id"])
	assert_eq(by_role.get("controller"), "npc.qinghe.bailian_controller", "锁链手挂专属 controller kit")
	assert_eq(by_role.get("crossbow"), "npc.qinghe.bailian_crossbow", "弩手挂专属 crossbow kit")
	assert_eq(by_role.get("leader"), "npc.qinghe.bailian_leader", "头目挂专属 leader kit")


func test_encircle_controller_applies_cripple() -> void:
	# 锁链手擒拿手施 status.cripple（chance 8000 高概率）；扫多 seed，至少一场里玩家中招 = controller kit 生效。
	var setup := _seed_setup("encircle_1v6")
	var saw_cripple := false
	for s in range(1, 21):
		for e in _resolve(setup, s)["events"]:
			if String(e["type"]) == "status_applied" and String(e.get("status", "")) == "status.cripple":
				saw_cripple = true
				break
		if saw_cripple:
			break
	assert_true(saw_cripple, "锁链手擒拿手确实施加 status.cripple（controller kit 生效）")


func test_encircle_1v6_still_unwinnable_after_differentiation() -> void:
	# 断言 #1 载体：三角色差异化后 1v6 硬刚仍近乎不可胜（deterministic → 逐 seed 胜负固定）。
	var setup := _seed_setup("encircle_1v6")
	var wins := 0
	for s in range(1, 31):
		if String(_resolve(setup, s)["result"]) == "win":
			wins += 1
	assert_eq(wins, 0, "1v6 硬刚差异化后仍 0 胜（#1 <10% 维持）")


# ---------- 四结局可达 ----------

func test_outcome_win() -> void:
	# 玩家碾压（attack 500 vs 敌 hp 10）→ 稳定 win，不依赖 seed。
	var setup := EncounterSetup.from_dict({
		"id": "encounter.test.win", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 200, "inner": 100, "attack": 500, "speed": 20}}, "loadout_id": "npc.qinghe.chen_yu"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 10, "speed": 1}}, "loadout_id": "npc.qinghe.chen_yu"},
		],
	})
	var rep := _resolve(setup, 3)
	assert_eq(rep["result"], "win")
	assert_eq(rep["objective_result"], "success", "objective=defeat + win → success")


func test_outcome_lose() -> void:
	# 玩家 hp 1、敌先手且碾压 → 稳定 lose。
	var setup := EncounterSetup.from_dict({
		"id": "encounter.test.lose", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 1, "attack": 1, "speed": 1}}, "loadout_id": "npc.qinghe.chen_yu"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 999, "inner": 100, "attack": 500, "defense": 999, "speed": 30}}, "loadout_id": "npc.qinghe.chen_yu"},
		],
	})
	assert_eq(_resolve(setup, 3)["result"], "lose")


func test_outcome_escape() -> void:
	# breakout 玩家（hp 999、高速）在有 exit 的窄巷 → 撤离 3 回合达阈值，脱离胜利。
	var libs := _libs_with("npc.test.runner", {"character_id": "npc.test.runner", "stance": "breakout", "slots": []})
	var setup := EncounterSetup.from_dict({
		"id": "encounter.test.escape", "topology_id": "topology.arena.narrow_alley", "objective": "escape",
		"units": [
			{"id": "hero", "side": "player", "zone": "player_stand",
				"character": {"id": "npc.h", "stats": {"hp": 999, "defense": 200, "speed": 30}}, "loadout_id": "npc.test.runner"},
			{"id": "thug", "side": "enemy", "zone": "alley_entrance",
				"character": {"id": "npc.t", "stats": {"hp": 60, "attack": 10, "speed": 5}}, "loadout_id": "npc.qinghe.chen_yu"},
		],
	})
	var rep := _resolve(setup, 1, libs)
	assert_eq(rep["result"], "escape")
	assert_eq(rep["objective_result"], "success", "objective=escape + escape → success")


func test_outcome_timeout() -> void:
	# 双方高防高血、伤害触底（MIN_DAMAGE）→ 50 回合未分胜负 → timeout。
	var setup := EncounterSetup.from_dict({
		"id": "encounter.test.timeout", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "wa", "side": "player", "zone": "player_line",
				"character": {"id": "npc.wa", "stats": {"hp": 999, "defense": 999, "attack": 1, "speed": 10}}, "loadout_id": "npc.qinghe.chen_yu"},
			{"id": "wb", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.wb", "stats": {"hp": 999, "defense": 999, "attack": 1, "speed": 9}}, "loadout_id": "npc.qinghe.chen_yu"},
		],
	})
	var rep := _resolve(setup, 1)
	assert_eq(rep["result"], "timeout")
	assert_eq(rep["turns"], BattleSim.MAX_ROUNDS, "timeout 跑满 MAX_ROUNDS 回合")


# ---------- 缝合点：被动 / 增援 / 摘要 ----------

func test_passive_fires_and_spends_charges() -> void:
	# 耐久玩家（chen_yu 装 tiebushan on_hit_taken→shield）被反复命中 → 被动发动 + 反应预算落账，且不超 charges_per_battle。
	var setup := EncounterSetup.from_dict({
		"id": "encounter.test.passive", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 999, "inner": 0, "attack": 1, "defense": 0, "evasion": 0, "speed": 1}}, "loadout_id": "npc.qinghe.chen_yu"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 999, "inner": 0, "attack": 30, "defense": 999, "speed": 9}}, "loadout_id": "npc.qinghe.chen_yu"},
		],
	})
	var rep := _resolve(setup, 1)
	var passive_p := 0
	var charges_p := 0
	var shields := 0
	for e in rep["events"]:
		if e["type"] == "passive" and e["actor"] == "p" and e["fired"]:
			passive_p += 1
		if e["type"] == "reaction_charge_spent" and e["actor"] == "p":
			charges_p += 1
		if e["type"] == "shield" and e["actor"] == "p":
			shields += 1
	assert_gt(passive_p, 0, "tiebushan 受击发动")
	assert_eq(charges_p, passive_p, "每次发动落账一次反应预算")
	assert_lte(passive_p, 3, "反应预算封顶 charges_per_battle=3（tiebushan）")
	assert_gt(shields, 0, "on_hit_taken 效果施加护盾")


func test_reinforcement_enters_on_slot_open() -> void:
	# 强玩家歼灭在场敌 → 腾位 → wave-1 敌入场（reinforce 事件）。窄巷 cap=2。
	var setup := EncounterSetup.from_dict({
		"id": "encounter.test.reinforce", "topology_id": "topology.arena.narrow_alley",
		"units": [
			{"id": "hero", "side": "player", "zone": "player_stand",
				"character": {"id": "npc.h", "stats": {"hp": 999, "inner": 0, "attack": 500, "speed": 30}}, "loadout_id": "npc.qinghe.chen_yu"},
			{"id": "e0", "side": "enemy", "zone": "alley_entrance",
				"character": {"id": "npc.e0", "stats": {"hp": 20, "speed": 5}}, "loadout_id": "npc.qinghe.chen_yu", "wave": 0},
			{"id": "e1", "side": "enemy", "zone": "alley_entrance",
				"character": {"id": "npc.e1", "stats": {"hp": 20, "speed": 5}}, "loadout_id": "npc.qinghe.chen_yu", "wave": 1},
		],
	})
	var rep := _resolve(setup, 1)
	var reinforced := []
	for e in rep["events"]:
		if e["type"] == "reinforce":
			reinforced.append(e["actor"])
	assert_true(reinforced.has("e1"), "wave-1 敌在腾位后入场")
	assert_eq(rep["result"], "win", "歼灭全部（含增援）→ win")


# ---------- S0：结算顺位契约 + 可解释层（DP2 §2.2/§12/§13）----------

## 逐场找出第一个 damage 事件（seed 内容必有交火）。
func _first_damage_event(rep: Dictionary) -> Dictionary:
	for e in (rep["events"] as Array):
		if String((e as Dictionary)["type"]) == BattleSim.EV_DAMAGE:
			return e
	return {}


func test_resolve_stages_contract_is_13_named_anchors() -> void:
	# **结构断言**：顺位契约是一行硬契约（对标决策顺位契约）——13 个命名 stage，序即流派宪法。
	# 改这个数组 = 改契约，须先动 DP2 §2.2 + CONTRACT + combat_lab/CLAUDE.md。
	assert_eq(BattleSim.RESOLVE_STAGES.size(), 13, "13 stage（§2.2）")
	assert_eq(BattleSim.RESOLVE_STAGES, [
		"S1_hit_roll", "S2_on_hit_taken", "S3_snapshot", "S4_crit_roll", "S5_raw", "S6_fold",
		"S7_variance_scale_pincer_floor", "S8_resolution", "S9_commit", "S10_reflow",
		"S11_side_damage", "S12_death", "S13_effects",
	], "stage 名与序均为契约")
	# snapshot 必须在 on_hit_taken **之后**（铁布衫本击起的盾对本击生效；放前面 = 行为改变 = 破 S0 硬门）。
	assert_gt(BattleSim.RESOLVE_STAGES.find("S3_snapshot"), BattleSim.RESOLVE_STAGES.find("S2_on_hit_taken"),
		"snapshot 裁在 on_hit_taken 之后（§2.2 顺位裁决 1）")
	# fold 必须在 variance/scale **之前**（否则 SCALE=2000 缩到个位数后乘性因子被整除吃光，§2.1）。
	assert_lt(BattleSim.RESOLVE_STAGES.find("S6_fold"), BattleSim.RESOLVE_STAGES.find("S7_variance_scale_pincer_floor"),
		"bp 因子 fold 在 raw 尺度、variance/scale 之前（§2.1）")


# ---------- S2 → S3 顺位的**执行证据**（DP2 §2.2 顺位裁决 1）----------
# 上面那条契约测试只比对 `RESOLVE_STAGES` **名字数组的下标先后**——把 `_resolve_hit` 里 S2
# （`_fire_unit_passive(on_hit_taken)`）与 S3（`_damage_snapshot`）两行**对调**，数组一字未动：RNG 中性
# （on_hit_taken 起盾无 chance → 不消费 battle 流）、战报文字不变（事件序不变）、整场总吸收量近似不变
# （只是每次吸收都晚一击兑现）→ 全仓照样绿。铁布衫「**本击起的盾对本击生效**」这条裁决因此零执行证据。
# 下面这场把它变成可执行断言：守方满血挨一记「伤害 < 盾量」的攻击，**hp 必须一点不掉**。

const ORDER_DEFENDER_HP: int = 100      # 守方满血 = hp_max；期望值就是它本身（差值 0）
const ORDER_SHIELD_AMOUNT: int = 100    # on_hit_taken 起盾量，远大于攻方单击伤害 → 本击应被全额吸掉
const ORDER_TARGET_HP: int = 10         # 攻方血量：守方一记重击即殛 → 战斗压在 1 回合内，盾不会被多击耗穿


## 守方 = 合成铁布衫（on_hit_taken → 起 100 点盾，effect 无 chance 故零掷骰）+ 一记速殛重击；
## 攻方 = **无被动**（禁止出现第二个起盾来源）+ 一记稳命中中量伤害（accuracy_mod 9000 → hit_bp 顶到 9900）。
func _order_libs() -> Dictionary:
	return _libs_with_content(
		{
			"npc.test.order_defender": {
				"character_id": "npc.test.order_defender", "passive_id": "mindlaw.test.on_hit_shield",
				"slots": [{"skill_id": "skill.test.order_finisher", "target_rule": "nearest_enemy"}],
			},
			"npc.test.order_attacker": {
				"character_id": "npc.test.order_attacker",
				"slots": [{"skill_id": "skill.test.order_poke", "target_rule": "nearest_enemy"}],
			},
		},
		{
			"skill.test.order_poke": {
				"id": "skill.test.order_poke", "school": "external", "action_type": "attack",
				"power": 200, "accuracy_mod": 9000, "cooldown": 0, "qi_cost": 0,
			},
			"skill.test.order_finisher": {
				"id": "skill.test.order_finisher", "school": "external", "action_type": "attack",
				"power": 500, "accuracy_mod": 9000, "cooldown": 0, "qi_cost": 0,
			},
		},
		{"mindlaw.test.on_hit_shield": {
			"id": "mindlaw.test.on_hit_shield", "trigger": "on_hit_taken",
			"effects": [{"type": "shield", "amount": ORDER_SHIELD_AMOUNT}], "charges_per_battle": 3,
		}},
	)


## 攻方 speed 30 先手打一记 → 守方 speed 1 后手一记速殛 → 回合 1 即 win（`turns == 1` 由测试钉死）。
func _order_setup() -> EncounterSetup:
	return EncounterSetup.from_dict({
		"id": "encounter.test.stage_order", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": ORDER_DEFENDER_HP, "defense": 0, "evasion": 0, "speed": 1}},
				"loadout_id": "npc.test.order_defender"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": ORDER_TARGET_HP, "defense": 0, "evasion": 0, "speed": 30}},
				"loadout_id": "npc.test.order_attacker"},
		],
	})


func test_on_hit_taken_shield_absorbs_the_very_hit_that_triggered_it() -> void:
	# 【变异钉】把 `_resolve_hit` 的 S2（`_fire_unit_passive(on_hit_taken)`）与 S3（`_damage_snapshot`）两行对调
	#   → 本击 snapshot 读到的 `shield` 仍是 0 → absorbed=0、首击全额进 hp → 末条 final_state 断言立刻变红。
	# 期望值取**差值 0**（守方 hp 一点不掉），不取阈值：no-op（盾根本没起 / 盾晚一击才生效）都落不进「差为 0」。
	var rep := _resolve(_order_setup(), 1, _order_libs())
	assert_eq(String(rep["result"]), "win", "守方一记速殛 → 回合 1 结束（前提：盾不会被后续多击耗穿）")
	assert_eq(int(rep["turns"]), 1, "战斗必须恰好 1 回合（前提：守方总共只挨这一击）")
	var first: Dictionary = {}
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) == BattleSim.EV_DAMAGE and String(ev["target"]) == "p":
			first = ev
			break
	# 两条前提守卫（不是期望值）：确有一记真实的、且小于盾量的攻击落在守方身上，否则「hp 不掉」恒真无判别力。
	assert_false(first.is_empty(), "守方必须真的挨到一击（否则本测试无判别力）")
	assert_gt(int(first["amount"]), 0, "这一击的 pre_shield 伤害 > 0（不是空砍）")
	assert_lt(int(first["amount"]), ORDER_SHIELD_AMOUNT, "本击伤害须 < 盾量，才谈得上「被本击起的盾全额吸掉」")
	# 杀手断言：盾是**这一击的 on_hit_taken** 起的，却必须吸掉**这一击**。
	assert_eq(int((rep["final_state"] as Dictionary)["units"]["p"]["hp"]), ORDER_DEFENDER_HP,
		"S2 起的盾对本击生效 → 守方 hp 差值恰为 0（S2/S3 对调则掉 amount 点，§2.2 顺位裁决 1）")


func test_damage_event_carries_breakdown_and_real_hp_loss() -> void:
	var rep := _resolve(_seed_setup("duel_standoff"), 4)
	var ev := _first_damage_event(rep)
	assert_false(ev.is_empty(), "seed 遭遇应有 damage 事件")
	# 旧字段保名（§14 的稳定事件投影用旧字段集作比较基线，改名会让等价证明失去可比基线）。
	for k in ["amount", "absorbed", "to_hp", "dmg_type", "pincer_bp"]:
		assert_true(ev.has(k), "旧字段 '%s' 必须保名" % k)
	# 新增解释层（§12/§13）：不进 canonical GameState、不入等价投影。
	for k in ["hp_loss", "overkill", "damage_breakdown"]:
		assert_true(ev.has(k), "新增解释层字段 '%s'" % k)
	assert_eq(int(ev["to_hp"]), int(ev["hp_loss"]) + int(ev["overkill"]), "to_hp（过盾伤害）= hp_loss + overkill")
	assert_eq(int(ev["amount"]), int(ev["absorbed"]) + int(ev["to_hp"]), "amount（pre_shield）= absorbed + to_hp")


func test_damage_breakdown_is_readable_and_ends_at_amount() -> void:
	# §13 的验收命题（W1 消费）：「为什么这一下是 1 / 是 300」可读到底 —— 贡献度 = |after − before| 降序 top 2–3。
	var rep := _resolve(_seed_setup("duel_standoff"), 4)
	var bd: Array = _first_damage_event(rep)["damage_breakdown"]
	assert_eq(bd.size(), 9, "raw + 4 fold group + variance + scale + pincer + floor")
	assert_eq(int((bd[-1] as Dictionary)["after"]), int(_first_damage_event(rep)["amount"]), "末 stage 的 after = 落地伤害")
	for st in bd:
		for k in ["stage", "source_id", "before", "factor_bp", "after"]:
			assert_true((st as Dictionary).has(k), "stage 记录须含 '%s'（§13 钉死形状）" % k)


func test_neutral_content_keeps_all_fold_groups_inert() -> void:
	# S0 无任何内容参与 fold → 四个 group 因子恒 10000 → 逐位恒等（这正是 832 场等价成立的机制）。
	var rep := _resolve(_seed_setup("skirmish_config_serious"), 11)
	var seen := 0
	for e in (rep["events"] as Array):
		if String((e as Dictionary)["type"]) != BattleSim.EV_DAMAGE:
			continue
		for st in ((e as Dictionary)["damage_breakdown"] as Array):
			var sd: Dictionary = st
			if not DamagePipeline.FOLD_GROUPS.has(String(sd["stage"])):
				continue
			seen += 1
			assert_eq(int(sd["factor_bp"]), BattleSim.BP_MAX, "S0 的 fold group '%s' 因子必须恰为 10000" % sd["stage"])
			assert_eq(int(sd["before"]), int(sd["after"]), "identity 因子 → before == after（整除精确）")
	assert_gt(seen, 0, "应实际检查到 fold group 记录")


func test_probe_exposes_rng_cursor_and_advances() -> void:
	# cursor = **唯一**能证明掷骰次数与顺序一致的量（事件与终态 hash 都证明不了「没多掷一格」）。
	# S1+ 用它把铁则 2「新掷骰点必须条件守卫、中性默认时禁止消费 battle 流」变成可执行断言。
	var setup := _seed_setup("duel_standoff")
	var a := BattleSim.resolve_probe(setup, 5, [], _libs, _arena(setup.topology_id))
	var b := BattleSim.resolve_probe(setup, 5, [], _libs, _arena(setup.topology_id))
	assert_eq(int(a["rng_cursor"]), int(b["rng_cursor"]), "同 seed 二跑 cursor 必须一致（掷骰次数确定）")
	assert_ne(int(a["rng_cursor"]), 0, "resolve 后 cursor 应已推进")
	assert_eq(a["report"], b["report"], "探针不改变 report（不变量①）")


func test_neutral_crit_field_consumes_no_battle_stream() -> void:
	# **铁则 2 的可执行形式**（S1 起每个新掷骰点都该复用本形状）：中性默认（crit_chance_bp = 0）时守卫
	# 必须让掷骰**根本不发生**——否则每次命中多消耗一格 battle 流 → 之后所有掷骰全体偏移 → 六断言读数全崩
	# （这是 RNG 流扰动，任何「默认值很小」都救不了）。S0 全域 crit_chance_bp = 0 → 全程零 crit 掷骰。
	var setup := _seed_setup("duel_standoff")
	var probe := BattleSim.resolve_probe(setup, 5, [], _libs, _arena(setup.topology_id))
	var hits := 0
	for e in (probe["report"]["events"] as Array):
		if String((e as Dictionary)["type"]) == BattleSim.EV_DAMAGE:
			hits += 1
	assert_gt(hits, 0, "本场应有命中（否则测不出守卫）")
	assert_false(DamagePipeline.needs_crit_roll(0), "S0 的 crit_chance_bp 恒 0 → 守卫必须判「不掷」")


# ---------- S1：暴击（DP2 §10）----------
# 端到端验证「双载体求和 + 守卫掷骰 + crit fold group + on_crit_dealt emit」的真实接线（合成内容，不碰 seed 文件）。

## crit_chance_mod_bp=10000（§10.3 端点约定：10000=不掷骰必暴击）+ crit_mult_mod_bp=5000 的 sure-crit 技能，
## 配一门 on_crit_dealt→shield 的合成心法。
func _crit_libs() -> Dictionary:
	return _libs_with_content(
		{"npc.test.crit_player": {
			"character_id": "npc.test.crit_player", "passive_id": "mindlaw.test.crit_watcher",
			"slots": [{"skill_id": "skill.test.sure_crit", "target_rule": "nearest_enemy"}],
		}},
		{"skill.test.sure_crit": {
			"id": "skill.test.sure_crit", "school": "external", "action_type": "attack",
			"power": 30, "accuracy_mod": 9000, "crit_chance_mod_bp": 10000, "crit_mult_mod_bp": 5000,
		}},
		{"mindlaw.test.crit_watcher": {
			"id": "mindlaw.test.crit_watcher", "trigger": "on_crit_dealt",
			"effects": [{"type": "shield", "amount": 7}], "charges_per_battle": 3,
		}},
	)


func _crit_setup() -> EncounterSetup:
	return EncounterSetup.from_dict({
		"id": "encounter.test.crit", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 999, "attack": 20, "defense": 10, "speed": 30}},
				"loadout_id": "npc.test.crit_player"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 500, "defense": 0, "evasion": 0, "speed": 1}},
				"loadout_id": "npc.qinghe.chen_yu"},
		],
	})


func test_sure_crit_skill_fires_on_crit_dealt() -> void:
	# crit_chance_mod_bp=10000 → needs_crit_roll 恒 false（不掷骰、必暴击）→ 每次命中都是暴击、都该触发
	# on_crit_dealt（攻击方反应）。合成 mindlaw 挂 on_crit_dealt→shield，验证「终于 emit」真正接到 PassiveResolver、
	# 效果真正施加（非只是「trigger 存在于枚举里」）。
	var rep := _resolve(_crit_setup(), 1, _crit_libs())
	var crit_hits := 0
	var on_crit_fired := 0
	var shields_p := 0
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) == BattleSim.EV_DAMAGE and ev["actor"] == "p" and bool(ev.get("crit", false)):
			crit_hits += 1
		if String(ev["type"]) == "passive" and ev["actor"] == "p" and String(ev.get("event", "")) == "on_crit_dealt" and bool(ev["fired"]):
			on_crit_fired += 1
		if String(ev["type"]) == "shield" and ev["actor"] == "p":
			shields_p += 1
	assert_gt(crit_hits, 0, "guaranteed-crit 技能命中即暴击")
	assert_eq(on_crit_fired, mini(crit_hits, 3), "on_crit_dealt 随每次暴击发动，封顶 charges_per_battle=3")
	assert_gt(shields_p, 0, "on_crit_dealt 效果真正施加（护盾）")


func test_crit_fold_factor_reflects_mult_delta() -> void:
	# fold_group=crit 的因子 = CRIT_BASE_MULT_BP(15000) + Σcrit_mult_mod_bp(5000) = 20000（DP2 §2.3/§10.3）。
	var rep := _resolve(_crit_setup(), 1, _crit_libs())
	var found := false
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) != BattleSim.EV_DAMAGE or ev["actor"] != "p" or not bool(ev.get("crit", false)):
			continue
		for st in (ev["damage_breakdown"] as Array):
			var s: Dictionary = st
			if String(s["stage"]) == "crit":
				assert_eq(int(s["factor_bp"]), 20000, "CRIT_BASE_MULT_BP(15000) + delta(5000) = 20000")
				found = true
		break
	assert_true(found, "应观察到一条暴击命中的 crit fold stage 记录")


func test_status_granted_crit_continues_basic_attack() -> void:
	# §3「攻击侧字段是双载体」的核心断言：普攻 skill==null 时 skill 侧取中性，但攻击方身上 status 的
	# crit_chance_mod_bp 照常生效——「会心是修出来的」build 暴击对普攻同样成立（DP2 §10.1「双源相加」）。
	var libs := _libs_with_content(
		{"npc.test.crit_basic": {"character_id": "npc.test.crit_basic", "slots": []}},  # 无槽 → 恒普攻
		{}, {},
		{"status.test.crit_boost": {"id": "status.test.crit_boost", "crit_chance_mod_bp": 10000}},
	)
	var setup := EncounterSetup.from_dict({
		"id": "encounter.test.crit_basic", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 999, "attack": 30, "speed": 30},
					"statuses": [{"status_id": "status.test.crit_boost"}]},
				"loadout_id": "npc.test.crit_basic"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 500, "defense": 0, "evasion": 0, "speed": 1}},
				"loadout_id": "npc.qinghe.chen_yu"},
		],
	})
	var rep := _resolve(setup, 1, libs)
	var crit_hits := 0
	var basic_attacks := 0
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) == "decision" and ev["actor"] == "p":
			assert_eq(String(ev["row_id"]), "basic_attack", "无槽 loadout 恒普攻（skill==null，row_id=basic_attack）")
			basic_attacks += 1
		if String(ev["type"]) == BattleSim.EV_DAMAGE and ev["actor"] == "p" and bool(ev.get("crit", false)):
			crit_hits += 1
	assert_gt(basic_attacks, 0, "应观察到至少一次普攻决策")
	assert_gt(crit_hits, 0, "status 授予的暴击继承到普攻（skill==null 时 status 侧照常生效）")


# ---------- P0-B #8b：无伤 buff action（BattleSim._resolve_buff_action）----------
# 端到端验证「action_type=="buff" 的技能不进命中/伤害管线、效果直接施加」的真实接线（合成内容，不碰 seed 文件）。

## cooldown=0/qi_cost=0：buff 技能全程恒可用，杜绝「本槽冷却中 → 决策顺位契约兜底行(普攻)」的假阳性——
## 单槽 loadout 若技能一度不可用，兜底普攻会照常触发（这是决策契约的既有正确行为，非本 buff 机制的缺陷；
## 见 test_status_granted_crit_continues_basic_attack「无槽恒普攻」同一族现象）。测试要证明的是「buff 技能
## 本身」零命中掷骰/零伤害，故用 cd0/cost0 让它逐回合稳定命中槽 1、永不让位给兜底。
func _buff_libs() -> Dictionary:
	return _libs_with_content(
		{"npc.test.buff_player": {
			"character_id": "npc.test.buff_player",
			"slots": [{"skill_id": "skill.test.buff_strike", "target_rule": "self"}],
		}},
		{"skill.test.buff_strike": {
			"id": "skill.test.buff_strike", "school": "internal", "action_type": "buff",
			"cooldown": 0, "qi_cost": 0, "range": 0,
			"target_rules_allowed": ["self"], "target_rule_default": "self",
			"effects": [{"type": "apply_status", "status": "status.test.xuli_test", "stacks": 1, "duration": 5}],
		}},
		{},
		{"status.test.xuli_test": {"id": "status.test.xuli_test", "stat_mods": {"attack": 10}}},
	)


func _buff_setup() -> EncounterSetup:
	return EncounterSetup.from_dict({
		"id": "encounter.test.buff", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 999, "inner": 50, "attack": 10, "defense": 10, "speed": 30}},
				"loadout_id": "npc.test.buff_player"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 999, "attack": 10, "defense": 10, "speed": 1}},
				"loadout_id": "npc.qinghe.bailian_thug"},
		],
	})


func test_buff_action_no_hit_roll_no_damage_applies_effect() -> void:
	# 核心断言：buff 出招不产生任何 hit/miss/damage 事件（不进 S1 命中掷骰、不进 RESOLVE_STAGES 伤害管线），
	# 但效果确实施加（buff_used + status_applied 真正出现，同被动系统复用的 _apply_one_effect 语义）。
	var rep := _resolve(_buff_setup(), 1, _buff_libs())
	var player_combat_events := 0
	var buff_used := 0
	var status_applied := 0
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		var t: String = String(ev["type"])
		if String(ev.get("actor", "")) == "p" and (t == BattleSim.EV_HIT or t == BattleSim.EV_MISS or t == BattleSim.EV_DAMAGE):
			player_combat_events += 1
		if t == BattleSim.EV_BUFF_USED and String(ev.get("actor", "")) == "p":
			buff_used += 1
		if t == BattleSim.EV_STATUS_APPLIED and String(ev.get("actor", "")) == "p":
			status_applied += 1
	assert_eq(player_combat_events, 0, "buff 出招不得产生任何 hit/miss/damage 事件（无命中掷骰、不进伤害管线）")
	assert_gt(buff_used, 0, "buff_used 事件应真正出现（EV_BUFF_USED）")
	assert_gt(status_applied, 0, "buff 效果应真正施加到自身（复用 _apply_one_effect，同被动系统）")


func test_legacy_heal_action_keeps_historical_attack_pipeline() -> void:
	# SkillDef v1 historically admitted heal through the ordinary attack path.
	# Spatial v2 gives heal a non-damage technique meaning, but that must not
	# rewrite v1 reports or their battle RNG consumption.
	var heal_libs := _libs_with_content(
		{"npc.test.legacy_heal_player": {
			"character_id": "npc.test.legacy_heal_player",
			"slots": [{"skill_id": "skill.test.legacy_heal", "target_rule": "nearest_enemy"}],
		}},
		{"skill.test.legacy_heal": {
			"schema_version": 1, "id": "skill.test.legacy_heal", "school": "internal",
			"action_type": "heal", "cooldown": 0, "qi_cost": 0, "range": 1,
			"power": 90, "damage_type": "internal",
			"target_rules_allowed": ["nearest_enemy"], "target_rule_default": "nearest_enemy",
			"effects": [{"type": "damage"}],
		}},
		{})
	var setup := EncounterSetup.from_dict({
		"id": "encounter.test.legacy_heal", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 999, "inner": 50,
					"attack": 40, "defense": 10, "speed": 30}},
				"loadout_id": "npc.test.legacy_heal_player"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 999, "attack": 1,
					"defense": 1, "speed": 1}},
				"loadout_id": "npc.qinghe.bailian_thug"},
		],
	})
	var report := _resolve(setup, 1, heal_libs)
	var heal_decisions := 0
	var heal_hit_results := 0
	var heal_buff_used := 0
	for event_v in report["events"]:
		var event: Dictionary = event_v
		if String(event.get("type", "")) == BattleSim.EV_DECISION \
				and String(event.get("actor", "")) == "p" \
				and String(event.get("skill_id", "")) == "skill.test.legacy_heal":
			heal_decisions += 1
		if [BattleSim.EV_HIT, BattleSim.EV_MISS, BattleSim.EV_DAMAGE].has(String(event.get("type", ""))) \
				and String(event.get("actor", "")) == "p" \
				and String(event.get("skill", "")) == "skill.test.legacy_heal":
			heal_hit_results += 1
		if String(event.get("type", "")) == BattleSim.EV_BUFF_USED \
				and String(event.get("actor", "")) == "p":
			heal_buff_used += 1
	assert_gt(heal_decisions, 0)
	assert_gt(heal_hit_results, 0, "v1 heal must still consume the hit/damage path")
	assert_eq(heal_buff_used, 0, "v1 heal must not be reinterpreted as a spatial non-damage technique")


## 与 _buff_libs 的唯一差异：cooldown=2/qi_cost=5（真正测出冷却门，代价是唯一槽位冷却期间会触发
## 兜底普攻——决策契约既有正确行为，本测试只关心 rule_fire 是否正确记了 cooldown 跳过原因，不关心兜底本身）。
func _buff_libs_with_cooldown() -> Dictionary:
	return _libs_with_content(
		{"npc.test.buff_player": {
			"character_id": "npc.test.buff_player",
			"slots": [{"skill_id": "skill.test.buff_strike", "target_rule": "self"}],
		}},
		{"skill.test.buff_strike": {
			"id": "skill.test.buff_strike", "school": "internal", "action_type": "buff",
			"cooldown": 2, "qi_cost": 5, "range": 0,
			"target_rules_allowed": ["self"], "target_rule_default": "self",
			"effects": [{"type": "apply_status", "status": "status.test.xuli_test", "stacks": 1, "duration": 5}],
		}},
		{},
		{"status.test.xuli_test": {"id": "status.test.xuli_test", "stat_mods": {"attack": 10}}},
	)


func test_buff_action_shares_qi_and_cooldown_deduction_with_attack_path() -> void:
	# _resolve_buff_action 复用 _spend_qi_and_cooldown（与 _resolve_attack_action 同惯例）：第 1 回合放蓄力
	# 后应进入冷却（cooldown=2），第 2 回合唯一槽位应因冷却被跳过（rule_fire 记 reason=="cooldown"）。
	var rep := _resolve(_buff_setup(), 1, _buff_libs_with_cooldown())
	var decisions_p: Array = []
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) == "decision" and String(ev.get("actor", "")) == "p":
			decisions_p.append(ev)
	assert_gt(decisions_p.size(), 1, "至少覆盖 2 回合决策才能看出冷却门")
	assert_eq(String((decisions_p[0] as Dictionary)["skill_id"]), "skill.test.buff_strike", "第 1 回合应放蓄力")
	var turn2_rule_fire: Array = (decisions_p[1] as Dictionary)["rule_fire"]
	var found_cooldown_skip := false
	for rf in turn2_rule_fire:
		if String((rf as Dictionary).get("reason", "")) == "cooldown":
			found_cooldown_skip = true
	assert_true(found_cooldown_skip, "第 2 回合唯一槽位应因冷却被跳过（证明 _spend_qi_and_cooldown 真正写入 cooldowns）")


# ---------- S2：穿甲/抗性（DP2 §10.2/§10.3）----------
# 端到端验证「攻击方穿甲双载体求和 + 防御方抗性单载体求和 + resist fold group」的真实接线（合成内容，不碰
# seed 文件）。DamagePipeline 本体（GROUP_RESIST 因子公式、mitig 的先减后除公式）S0 即已就位，S2 零改动。

func _pen_libs(pen: int) -> Dictionary:
	return _libs_with_content(
		{"npc.test.pen_player": {
			"character_id": "npc.test.pen_player",
			"slots": [{"skill_id": "skill.test.pen_strike", "target_rule": "nearest_enemy"}],
		}},
		{"skill.test.pen_strike": {
			"id": "skill.test.pen_strike", "school": "external", "action_type": "attack",
			"power": 200, "accuracy_mod": 9000, "armor_pen_flat": pen,
		}},
		{},
	)


func _pen_setup() -> EncounterSetup:
	return EncounterSetup.from_dict({
		"id": "encounter.test.pen", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 999, "speed": 30}},
				"loadout_id": "npc.test.pen_player"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 500, "defense": 50, "evasion": 0, "speed": 1}},
				"loadout_id": "npc.qinghe.chen_yu"},
		],
	})


func _first_stage_value(rep: Dictionary, stage: String, key: String) -> int:
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) != BattleSim.EV_DAMAGE or ev["actor"] != "p":
			continue
		for st in (ev["damage_breakdown"] as Array):
			var s: Dictionary = st
			if String(s["stage"]) == stage:
				return int(s[key])
	return -1


func test_armor_pen_flat_reduces_mitigation() -> void:
	# 穿甲 = flat + 先减后除（§0.95）：mitig = max(eff_def − pen, 0)。同一 setup 只换 pen，对比 raw stage
	# 的 after 值，验证「减防先于折算」真正接线到内容来源（攻击方双载体求和 `_eff_attacker_field` 复用）。
	var raw0 := _first_stage_value(_resolve(_pen_setup(), 1, _pen_libs(0)), "raw", "after")
	var raw20 := _first_stage_value(_resolve(_pen_setup(), 1, _pen_libs(20)), "raw", "after")
	assert_gt(raw0, 0, "pen=0 应观察到至少一条 raw stage 记录")
	assert_eq(raw20 - raw0, 20, "20 点穿甲应使 raw 提升恰好 20（mitig 少扣 20，未触及 floor）")


func _resist_libs(resist_bp: int) -> Dictionary:
	return _libs_with_content(
		{"npc.test.resist_basic": {"character_id": "npc.test.resist_basic", "slots": []}},  # 无槽 → 恒普攻（element=neutral）
		{}, {},
		{"status.test.resist_neutral": {"id": "status.test.resist_neutral", "resists": {"neutral": resist_bp}}},
	)


func _resist_setup() -> EncounterSetup:
	return EncounterSetup.from_dict({
		"id": "encounter.test.resist", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 999, "attack": 30, "speed": 30}},
				"loadout_id": "npc.test.resist_basic"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 999, "defense": 0, "evasion": 0, "speed": 1},
					"statuses": [{"status_id": "status.test.resist_neutral"}]},
				"loadout_id": "npc.qinghe.chen_yu"},
		],
	})


func test_defender_resists_fold_factor_applies_to_basic_attack() -> void:
	# resists 是**单载体**（仅 StatusDef，无 skill_def 对应项）、防御方字段——element 取攻击招固有属性，
	# 普攻 skill==null 则中性 neutral（同 dmg_type 的 "physical" 硬编码惯例）。正抗性减伤（factor<10000）、
	# 负抗性=弱点增伤（factor>10000），对普攻同样生效（防御方 `_eff_resist_field` 新求和函数）。
	var f_pos := _first_stage_value(_resolve(_resist_setup(), 1, _resist_libs(5000)), "resist", "factor_bp")
	var f_neg := _first_stage_value(_resolve(_resist_setup(), 1, _resist_libs(-5000)), "resist", "factor_bp")
	assert_ne(f_pos, -1, "应至少观察到一次命中的 resist stage 记录（正抗性）")
	assert_ne(f_neg, -1, "应至少观察到一次命中的 resist stage 记录（负抗性/弱点）")
	assert_eq(f_pos, 5000, "10000 − 5000 = 5000（减伤）")
	assert_eq(f_neg, 15000, "10000 − (−5000) = 15000（弱点增伤）")


func test_skirmish_thunder_ward_resist_factor_matches_declared_bp() -> void:
	# **真实 seed 内容端到端**（经 before_all 的 `BattleAssembler.load_libs()` 磁盘加载，非合成 libs/setup）：
	# `encounter.qinghe.skirmish_thunder_ward`（1v2 off-matrix 演示遭遇）里玩家挂 `npc.qinghe.chen_yu.thunder`
	# （单槽 `skill.blade.benlei_dao`，element=thunder），两个同源 `bailian_thug` 教众仅 `thug_warded` 内嵌
	# `status.thunder_ward`（resists.thunder=3000）、`thug_bare` 无——同战内天然 A/B。之前只用
	# `--sim --keep-events` 人工核验过：seed=2（`--seed 1 --runs 50` 的第 2 场，`resolve_with` 的 seed
	# 直接等于 base_seed+i）起会命中 thug_warded；本测试把那次人工核验钉成自动化门，防内容漂移。
	var setup := _seed_setup("skirmish_thunder_ward")
	var rep := _resolve(setup, 2)
	var warded_factor := -1
	var bare_factor := -1
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) != BattleSim.EV_DAMAGE or ev["actor"] != "player":
			continue
		var target := String(ev["target"])
		for st in (ev["damage_breakdown"] as Array):
			var s: Dictionary = st
			if String(s["stage"]) != "resist":
				continue
			if target == "thug_warded" and warded_factor == -1:
				warded_factor = int(s["factor_bp"])
			elif target == "thug_bare" and bare_factor == -1:
				bare_factor = int(s["factor_bp"])
	assert_ne(warded_factor, -1, "应观察到至少一次命中 thug_warded（seed=2 的已知先例）")
	assert_ne(bare_factor, -1, "应观察到至少一次命中 thug_bare")
	assert_eq(warded_factor, 7000, "thug_warded 的 resist 因子须 = 10000 − status.thunder_ward.resists.thunder(3000)")
	assert_eq(bare_factor, 10000, "thug_bare 无 thunder_ward，resist 因子须是 identity 10000（完全惰性）")


# ---------- S3：吸血/吸气（DP2 §10.2/§10.3）----------
# 端到端验证「双载体求和（skill+status）+ hp_max/qi_max 落账夹取」的真实接线（合成内容，不碰 seed 文件）。
# DamagePipeline 本体（S10 lifesteal/qi_transfer 原始量计算）已在 test_damage_pipeline.gd 覆盖；本节验证
# BattleSim 侧的双载体求和 wiring + 落账/clamp（S10「pipeline 算数、BattleSim 落账」的分工，同 S9 absorbed）。

const REFLOW_DEFENDER_QI_MAX := 30
const REFLOW_TOTAL_LIFESTEAL_BP := 5000   # skill 3000 + status 2000
const REFLOW_TOTAL_QI_STEAL_BP := 5000    # skill 1000 + status 4000

func _reflow_libs() -> Dictionary:
	return _libs_with_content(
		{
			"npc.test.reflow_player": {
				"character_id": "npc.test.reflow_player",
				"slots": [{"skill_id": "skill.test.reflow_strike", "target_rule": "nearest_enemy"}],
			},
			"npc.test.reflow_defender": {"character_id": "npc.test.reflow_defender", "slots": []},
		},
		{"skill.test.reflow_strike": {
			"id": "skill.test.reflow_strike", "school": "external", "action_type": "attack",
			"power": 200, "accuracy_mod": 9000, "lifesteal_bp": 3000, "qi_steal_bp": 1000,
		}},
		{},
		{"status.test.reflow_boost": {"id": "status.test.reflow_boost", "lifesteal_bp": 2000, "qi_steal_bp": 4000}},
	)


## 玩家 hp=60（低 hp_max，快速触发吸血 clamp）、未设 inner（qi_max=0，任何吸气都无处可去，clamp 验证载体）；
## 敌方 hp=999（不死、battle 打满多回合，给吸血/吸气多次开火机会）、inner=REFLOW_DEFENDER_QI_MAX 且**无槽**
## （恒普攻，`qi_cost` 恒 0 → 自身不耗内力，qi_before 首击前恒等于 qi_max，供 qi_steal 首击断言用）。
func _reflow_setup() -> EncounterSetup:
	return EncounterSetup.from_dict({
		"id": "encounter.test.reflow", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 60, "speed": 30},
					"statuses": [{"status_id": "status.test.reflow_boost"}]},
				"loadout_id": "npc.test.reflow_player"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 999, "inner": REFLOW_DEFENDER_QI_MAX, "defense": 0, "evasion": 0, "speed": 1}},
				"loadout_id": "npc.test.reflow_defender"},
		],
	})


func test_lifesteal_double_carrier_sum_and_hp_max_clamp() -> void:
	var rep := _resolve(_reflow_setup(), 1, _reflow_libs())
	var checked := false
	var total_lifesteal := 0
	var total_taken_by_p := 0
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) != BattleSim.EV_DAMAGE:
			continue
		if String(ev["target"]) == "p":
			total_taken_by_p += int(ev["hp_loss"])
			continue
		if ev["actor"] != "p":
			continue
		var expected: int = DamagePipeline.mul_bp_floor(int(ev["hp_loss"]), REFLOW_TOTAL_LIFESTEAL_BP)
		assert_eq(int(ev["lifesteal"]), expected, "lifesteal 应为双载体 Σbp(5000=skill 3000+status 2000) 对 hp_loss 的分成")
		total_lifesteal += int(ev["lifesteal"])
		checked = true
	assert_true(checked, "应至少观察到一次命中")
	# 【变异钉】非空转守卫：下面那条 `<= 60` 单独看同时接受「夹取正确」与「根本没回血」。本条证明本场
	#   吸血总量确实超过挨打总量 —— 一个**不夹取**的实现在这里必然把 hp 顶过 hp_max，`<= 60` 才有判别力。
	assert_gt(total_lifesteal, total_taken_by_p,
		"本场吸血总量须 > 挨打总量（否则不夹取也不会溢出，下条 clamp 断言空转）")
	assert_lte(int((rep["final_state"] as Dictionary)["units"]["p"]["hp"]), 60, "吸血回血必须夹到 hp_max（60），不能溢出")


func test_qi_steal_double_carrier_sum_first_hit() -> void:
	# 只验第一击——此后 defender 的 qi 被逐击消耗，qi_before 不再等于 qi_max，该分支已由
	# test_damage_pipeline.gd 的 test_qi_steal_capped_by_target_qi 覆盖，此处只证接线（双载体求和）。
	var rep := _resolve(_reflow_setup(), 1, _reflow_libs())
	var first_qi_transfer := -1
	var first_hp_loss := -1
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) != BattleSim.EV_DAMAGE or ev["actor"] != "p":
			continue
		first_qi_transfer = int(ev["qi_transfer"])
		first_hp_loss = int(ev["hp_loss"])
		break
	assert_ne(first_hp_loss, -1, "应观察到至少一次命中")
	var expected_qi_loss: int = mini(REFLOW_DEFENDER_QI_MAX, first_hp_loss)
	var expected_transfer: int = DamagePipeline.mul_bp_floor(expected_qi_loss, REFLOW_TOTAL_QI_STEAL_BP)
	assert_eq(first_qi_transfer, expected_transfer, "首击 qi_transfer 应为双载体 Σbp(5000=skill 1000+status 4000) 对 min(qi_max,hp_loss) 的分成")


func test_qi_steal_attacker_qi_max_clamp() -> void:
	# player 未设 inner（qi_max=0）→ 任何 qi_transfer 都无处可去，验证落账 clamp 真正拦住溢出（非只是理论上界）。
	var rep := _resolve(_reflow_setup(), 1, _reflow_libs())
	var total_transfer := 0
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) == BattleSim.EV_DAMAGE and ev["actor"] == "p":
			total_transfer += int(ev["qi_transfer"])
	# 【变异钉】非空转守卫：`qi == 0` 单独看同时接受「夹取正确」与「压根没吸到气」。本条证明本场确实
	#   产生了非零 qi_transfer —— 一个**不夹取**的实现在这里必然把 attacker 的 qi 顶到正数。
	assert_gt(total_transfer, 0, "本场须真的抽到过内力（否则下条 clamp 断言空转）")
	assert_eq(int((rep["final_state"] as Dictionary)["units"]["p"]["qi"]), 0, "player qi_max=0，qi 回流必须夹到 0（clamp 生效）")


# ---------- S10 回流的**落账**证据（审计 #10）----------
# 上面三条只读 `EV_DAMAGE` 事件里 DamagePipeline 算出的**原始量**（lifesteal / qi_transfer），而「BattleSim
# 把它写进 state」这一半零覆盖：把 S10 的三条 delta（吸血回血 / 吸气进攻方 / 吸气出守方）任意删掉一条，
# 事件里的数字一字不变、战报照打「吸血 6」，血条却不动 —— 今天 skeleton 没有走吸血流的 seed build，**无人会看见**。
#
# 本场把三笔账全部钉成 **final_state 的字面量差值**，且三个期望值都由设计独立推导、与被测代码无关：
#   · 攻方回合起始吃一记 **定值 dot 20**（免 RNG，不掷骰）→ 出手前恰有 20 点血亏空（吸血不会被 hp_max 夹掉）；
#   · 这一击把守方 10 点血全部打光，**hp_loss = 10**（overkill 不计入，§12）→ 吸血 50% = **5**；
#   · qi_loss = min(守方现有内力 8, hp_loss 10) = 8 → 吸气 50% = **4**；攻方出招先耗 10 内力，余额 10 > 4，不夹取。
const LEDGER_ATTACKER_HP: int = 100
const LEDGER_ATTACKER_QI: int = 20
const LEDGER_QI_COST: int = 10
const LEDGER_BLEED_DOT: int = 20        # 回合起始定值扣血（ST3 dot 免 RNG、不减防御）
const LEDGER_TARGET_HP: int = 10        # 守方满血 = 本击 hp_loss
const LEDGER_TARGET_QI: int = 8         # 守方内力 < hp_loss → qi_loss 由它封顶
const LEDGER_LIFESTEAL_BP: int = 5000
const LEDGER_QI_STEAL_BP: int = 5000
const LEDGER_EXPECT_LIFESTEAL: int = 5      # 10 × 50%
const LEDGER_EXPECT_QI_TRANSFER: int = 4    # min(8, 10) × 50%


func _ledger_libs() -> Dictionary:
	return _libs_with_content(
		{
			"npc.test.ledger_thief": {"character_id": "npc.test.ledger_thief",
				"slots": [{"skill_id": "skill.test.ledger_drain", "target_rule": "nearest_enemy"}]},
			"npc.test.ledger_prey": {"character_id": "npc.test.ledger_prey", "slots": []},
		},
		{"skill.test.ledger_drain": {
			"id": "skill.test.ledger_drain", "school": "external", "action_type": "attack",
			"power": 200, "accuracy_mod": 9000, "cooldown": 0, "qi_cost": LEDGER_QI_COST,
			"lifesteal_bp": LEDGER_LIFESTEAL_BP, "qi_steal_bp": LEDGER_QI_STEAL_BP,
		}},
		{},
		{"status.test.ledger_bleed": {"id": "status.test.ledger_bleed",
			"dot": {"amount": LEDGER_BLEED_DOT, "damage_type": "physical"}}},
	)


func _ledger_setup() -> EncounterSetup:
	return EncounterSetup.from_dict({
		"id": "encounter.test.reflow_ledger", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": LEDGER_ATTACKER_HP, "inner": LEDGER_ATTACKER_QI, "speed": 30},
					"statuses": [{"status_id": "status.test.ledger_bleed", "stacks": 1, "duration": -1}]},
				"loadout_id": "npc.test.ledger_thief"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": LEDGER_TARGET_HP, "inner": LEDGER_TARGET_QI,
					"defense": 0, "evasion": 0, "speed": 1}},
				"loadout_id": "npc.test.ledger_prey"},
		],
	})


func test_reflow_lands_on_state_not_only_in_the_event() -> void:
	# 【变异钉】删掉 BattleSim S10 的任意一条 delta：
	#   ① `_d("add", ["units", attacker, "hp"], heal, "吸血回流")`      → 攻方 hp 差值断言变红
	#   ② `_d("add", ["units", attacker, "qi"], qi_gain, "吸气回流")`   → 攻方 qi 差值断言变红
	#   ③ `_d("add", ["units", defender, "qi"], -qi_transfer, ...)`     → 守方 qi 差值断言变红
	# 三条 delta 全删 = 审计里的「S10 不落账」变异：事件里的 lifesteal/qi_transfer 一字不变（那是
	# DamagePipeline 的原始量），本测试三条 final_state 断言全红。期望值全是字面量，删掉整个 BattleSim 也写得出来。
	var rep := _resolve(_ledger_setup(), 1, _ledger_libs())
	assert_eq(String(rep["result"]), "win", "攻方一击速殛 → 守方来不及还手")
	assert_eq(int(rep["turns"]), 1, "战斗必须恰好 1 回合（只 dot 一次、只出手一次，账才对得上字面量）")
	var hit: Dictionary = {}
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) == BattleSim.EV_DAMAGE and ev["actor"] == "p":
			hit = ev
			break
	assert_false(hit.is_empty(), "攻方必须真的命中一次（否则本测试无判别力）")
	# 前提 + 原始量（字面量，非由其它字段反推）：这一击把守方 10 点血全打光，回流原始量恰为 5 / 4。
	assert_eq(int(hit["hp_loss"]), LEDGER_TARGET_HP, "本击 hp_loss = 守方全部 10 点血（overkill 不计入）")
	assert_eq(int(hit["lifesteal"]), LEDGER_EXPECT_LIFESTEAL, "吸血原始量 = 10 × 50% = 5")
	assert_eq(int(hit["qi_transfer"]), LEDGER_EXPECT_QI_TRANSFER, "吸气原始量 = min(8, 10) × 50% = 4")
	# 杀手断言：三笔账必须落到 final_state 上（差值形式，no-op 一律落不进）。
	var fs: Dictionary = rep["final_state"]
	assert_eq(int(fs["units"]["p"]["hp"]), LEDGER_ATTACKER_HP - LEDGER_BLEED_DOT + LEDGER_EXPECT_LIFESTEAL,
		"攻方 hp = 100 − dot 20 + 吸血 5 = 85（吸血必须真的回到血条上，不能只写进事件）")
	assert_eq(int(fs["units"]["p"]["qi"]), LEDGER_ATTACKER_QI - LEDGER_QI_COST + LEDGER_EXPECT_QI_TRANSFER,
		"攻方 qi = 20 − 出招 10 + 吸气 4 = 14（吸气必须真的进攻方内力）")
	assert_eq(int(fs["units"]["e"]["qi"]), LEDGER_TARGET_QI - LEDGER_EXPECT_QI_TRANSFER,
		"守方 qi = 8 − 4 = 4（对称转移：守方损失恰为完整 qi_transfer）")


func test_skirmish_lifesteal_qisteal_matches_observed_sim_output() -> void:
	# **真实 seed 内容端到端**（经 before_all 的 `BattleAssembler.load_libs()` 磁盘加载，非合成 libs/setup）：
	# `encounter.qinghe.skirmish_lifesteal_qisteal`（1v2 off-matrix 演示遭遇）里玩家挂
	# `npc.qinghe.chen_yu.lifesteal`（单槽 `skill.palm.xihun_zhang`，lifesteal_bp=4000）+ 内嵌
	# `status.beiming`（qi_steal_bp=5000）。两教众同源 `bailian_thug` 仅 `inner` 不同：`thug_qi`（20，
	# 自耗 `pudao_kan` qi_cost 4 > regen 3 → 逐回合净减，命中时天然 qi_before<qi_max，覆盖「被目标现有内力
	# 封顶」分支）、`thug_noqi`（0 → qi_max 0，覆盖「目标 0 内力→零转移」端点）。之前只用
	# `--sim --keep-events` 人工核验过（seed=1，`reports/raw/s3_final_check.json`）：本测试把那次人工核验钉成
	# 自动化门，防内容漂移。
	var setup := _seed_setup("skirmish_lifesteal_qisteal")
	var rep := _resolve(setup, 1)
	var noqi_transfer := -1
	var qi_transfer := -1
	var qi_hp_loss := -1
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) != BattleSim.EV_DAMAGE or ev["actor"] != "player":
			continue
		var target := String(ev["target"])
		if target == "thug_noqi" and noqi_transfer == -1:
			noqi_transfer = int(ev["qi_transfer"])
			assert_eq(int(ev["lifesteal"]), DamagePipeline.mul_bp_floor(int(ev["hp_loss"]), 4000), "lifesteal 应恰为 hp_loss 的 40%（下取整）")
		elif target == "thug_qi" and qi_transfer == -1:
			qi_transfer = int(ev["qi_transfer"])
			qi_hp_loss = int(ev["hp_loss"])
			assert_eq(int(ev["lifesteal"]), DamagePipeline.mul_bp_floor(int(ev["hp_loss"]), 4000), "lifesteal 应恰为 hp_loss 的 40%（下取整）")
	assert_ne(noqi_transfer, -1, "应观察到至少一次命中 thug_noqi（seed=1 的已知先例）")
	assert_ne(qi_transfer, -1, "应观察到至少一次命中 thug_qi")
	assert_eq(noqi_transfer, 0, "thug_noqi 的 qi_max=0（inner=0），qi_transfer 须恒为 0（目标 0 内力端点）")
	assert_eq(qi_hp_loss, 16, "thug_qi 首击 hp_loss 须为 16（seed=1 已知先例，内容漂移会在此变红）")
	assert_eq(qi_transfer, 7, "thug_qi 首击 qi_transfer 须为 7（qi_before=14 被自耗 pudao_kan 拖低后 ×50%，seed=1 已知先例）")


func test_skirmish_boss_ragqi_matches_observed_sim_output() -> void:
	# **真实 seed 内容端到端**（磁盘加载，非合成 libs/setup）：`encounter.qinghe.skirmish_boss_ragqi`
	# （1v2 off-matrix 演示遭遇）玩家挂 `npc.qinghe.chen_yu.dianxue`（雷神印 AoE 控制 + 点中罩门易伤攻击）
	# vs `boss_ragqi`（铁骨神功 flat_reduction+control_toughness + 以彼之道还施彼身 reflect_bp）与
	# `guardian_jinzhong`（金钟罩 immune）——五个 S4b 新字段在同一遭遇内一并端到端验证。之前只用
	# `--sim --keep-events` 人工核验过（seed=1，`reports/raw/s4b_boss_ragqi_probe.json`）：本测试把那次
	# 人工核验钉成自动化门，防内容漂移。
	var rep := _resolve(_seed_setup("skirmish_boss_ragqi"), 1)
	var immune_hits := 0
	var first_reflect: Dictionary = {}
	var first_resisted: Dictionary = {}
	var first_boss_raw_mitig := -1
	var first_boss_vuln_factor := -1
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		match String(ev["type"]):
			BattleSim.EV_DAMAGE_IMMUNE:
				if String(ev.get("target", "")) == "guardian_jinzhong":
					immune_hits += 1
			BattleSim.EV_REFLECT:
				if first_reflect.is_empty():
					first_reflect = ev
			BattleSim.EV_STATUS_RESISTED:
				if first_resisted.is_empty() and String(ev.get("status", "")) == "status.stun":
					first_resisted = ev
			BattleSim.EV_DAMAGE:
				if String(ev.get("actor", "")) == "player" and String(ev.get("target", "")) == "boss_ragqi":
					for st in (ev["damage_breakdown"] as Array):
						var s: Dictionary = st
						if String(s["stage"]) == "raw" and first_boss_raw_mitig == -1:
							first_boss_raw_mitig = int(s["before"]) - int(s["after"])
						if String(s["stage"]) == "vulnerability" and int(s["factor_bp"]) != 10000 and first_boss_vuln_factor == -1:
							first_boss_vuln_factor = int(s["factor_bp"])
	assert_gt(immune_hits, 0, "guardian_jinzhong 应至少拦下一次伤害（金钟罩 immune）")
	assert_false(first_reflect.is_empty(), "应观察到至少一次反弹（boss_ragqi 的以彼之道还施彼身 reflect_bp=5000）")
	assert_eq(String(first_reflect["actor"]), "boss_ragqi")
	assert_eq(String(first_reflect["target"]), "player")
	assert_eq(int(first_reflect["amount"]), 2, "首次反弹量须为 2（seed=1 已知先例，内容漂移会在此变红）")
	assert_false(first_resisted.is_empty(), "应观察到至少一次 status.stun 被拦下（boss_ragqi 的铁骨神功 control_toughness）")
	assert_eq(String(first_resisted["toughness"]), "status.qinghe.tiegu_shen")
	assert_eq(int(first_resisted["meter"]), 40, "首次拦下的破韧值须为 40（gain_per_attempt，seed=1 已知先例）")
	assert_eq(first_boss_raw_mitig, 20, "boss_ragqi 的 mitig 须为 defense(14)+flat_reduction(6)=20（flat_reduction 真正接线）")
	assert_eq(first_boss_vuln_factor, 13000, "点中罩门命中后 vulnerability 因子须变为 13000（10000+damage_taken_mod_bp 3000）")


# ---------- S4b：控制韧性门（韧性条形态定案，DP2 §9-5，取代 S4a 实验性钩子）----------
# S4a 的 `ctx["control_resilience"]` 探针钩子与三个探针策略（`prototype/cbt_control_resilience.gd`）已随本
# session 删除——`--matrix` 数据支持韧性条定案后，钩子被替换为下方的真实 `StatusDef.control_toughness` 字段 +
# `_apply_status_instance`/`_tick_statuses` 接线点（不再是「非正式契约」）。

func _cc_libs_no_toughness() -> Dictionary:
	return _libs_with_content(
		{
			"npc.test.cc_controller": {"character_id": "npc.test.cc_controller",
				"slots": [{"skill_id": "skill.test.cc_strike", "target_rule": "nearest_enemy"}]},
			"npc.test.cc_target": {"character_id": "npc.test.cc_target", "slots": []},
		},
		{"skill.test.cc_strike": {
			"id": "skill.test.cc_strike", "school": "external", "action_type": "attack",
			"power": 10, "accuracy_mod": 9000,
			"effects": [
				{"type": "damage"},
				{"type": "apply_status", "status": "status.test.hardcc", "stacks": 1, "duration": 4, "chance": 10000},
				{"type": "apply_status", "status": "status.test.softcc", "stacks": 1, "duration": 4, "chance": 10000},
			],
		}},
		{},
		{
			"status.test.hardcc": {"id": "status.test.hardcc", "action_gate": "skip"},
			"status.test.softcc": {"id": "status.test.softcc", "stat_mods": {"speed": -1}},
		},
	)


## 同 `_cc_libs_no_toughness`，额外给 target 挂一个激活的 `control_toughness` 状态
## （threshold=100/gain_per_attempt=40/decay_per_turn=15——沿用 S4a 探针参数作首轮定标，见 StatusDef 字段头）。
func _cc_libs_with_toughness() -> Dictionary:
	var libs := _cc_libs_no_toughness()
	(libs["statuses"] as Dictionary)["status.test.toughness"] = StatusDef.from_dict({
		"id": "status.test.toughness",
		"control_toughness": {"threshold": 100, "gain_per_attempt": 40, "decay_per_turn": 15},
	})
	return libs


func _cc_setup(target_statuses: Array = []) -> EncounterSetup:
	var e_char: Dictionary = {"id": "npc.e", "stats": {"hp": 999, "speed": 1}}
	if not target_statuses.is_empty():
		e_char["statuses"] = target_statuses
	return EncounterSetup.from_dict({
		"id": "encounter.test.cc_toughness", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 999, "speed": 30}},
				"loadout_id": "npc.test.cc_controller"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": e_char, "loadout_id": "npc.test.cc_target"},
		],
	})


func _cc_events_by(rep: Dictionary, type: String, status: String) -> Array:
	var out: Array = []
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) == type and String(ev.get("status", "")) == status:
			out.append(ev)
	return out


func test_control_toughness_absent_is_zero_behavior_change() -> void:
	# target 未挂任何 control_toughness 状态（现所有真实内容/既有测试的常态）→ `_find_control_toughness_status`
	# 恒返回空串 → 硬控像 ST3 落地时一样正常施加，duration 未被改写，永不出现 status_resisted。
	var rep := _resolve(_cc_setup(), 1, _cc_libs_no_toughness())
	var applied := _cc_events_by(rep, BattleSim.EV_STATUS_APPLIED, "status.test.hardcc")
	var resisted := _cc_events_by(rep, BattleSim.EV_STATUS_RESISTED, "status.test.hardcc")
	assert_gt(applied.size(), 0, "未激活控制韧性时硬控应正常施加")
	assert_eq(int(applied[0]["duration"]), 4, "duration 须是原始请求值，未被改写")
	assert_eq(resisted.size(), 0, "未激活控制韧性时永不应出现 status_resisted（零行为改变）")


func test_control_toughness_blocks_until_threshold_then_triggers_full_duration() -> void:
	# threshold=100/gain=40/decay=15。target 经 character.statuses 起手（core StatusEffect 强制 stacks>=1，
	# 传不了 0），但回合起始衰减先于本战首次行动发生，第一次 tick 就把这 1 点吃掉——效果等效空条起手。
	# 每次硬控施加尝试 +40，每回合起始衰减 −15（floor 0）。序列（p 每回合命中一次，无冷却）：T1 tick 衰减
	# 1→0 →尝试+40=40(<100,拦)→T2 tick 衰减至25→尝试+40=65(<100,拦)→T3 tick 衰减至50→尝试+40=90(<100,拦)
	# →T4 tick 衰减至75→尝试+40=115(>=100,放行满时长并清零)。此后每 4 回合循环重复（target hp 999 不死，
	# 战斗打满 MAX_ROUNDS=50）——本测试只钉死首个周期 + 触发后确实清零重开（第 4 组 resisted 从 40 重启）。
	var rep := _resolve(_cc_setup([{"status_id": "status.test.toughness", "duration": -1}]), 1, _cc_libs_with_toughness())
	var resisted := _cc_events_by(rep, BattleSim.EV_STATUS_RESISTED, "status.test.hardcc")
	var applied := _cc_events_by(rep, BattleSim.EV_STATUS_APPLIED, "status.test.hardcc")
	assert_gte(resisted.size(), 4, "至少覆盖首周期 3 次拦下 + 触发后下一周期首次拦下")
	assert_eq(int(resisted[0]["meter"]), 40)
	assert_eq(int(resisted[1]["meter"]), 65)
	assert_eq(int(resisted[2]["meter"]), 90)
	assert_gt(applied.size(), 0, "破韧后应观察到真正施加")
	assert_eq(int(applied[0]["duration"]), 4, "韧性条形态只做二元门，不削减 duration——放行即满时长")
	assert_eq(int(resisted[3]["meter"]), 40, "触发后破韧值清零——紧随其后的下一次拦下应从 40 重新起步，非累加在旧值上")


func test_control_toughness_only_gates_hard_cc_not_soft_status() -> void:
	var rep := _resolve(_cc_setup([{"status_id": "status.test.toughness", "duration": -1}]), 1, _cc_libs_with_toughness())
	var soft_applied := _cc_events_by(rep, BattleSim.EV_STATUS_APPLIED, "status.test.softcc")
	var soft_resisted := _cc_events_by(rep, BattleSim.EV_STATUS_RESISTED, "status.test.softcc")
	assert_gt(soft_applied.size(), 0, "无 action_gate/immobilize 的软控状态不受韧性门拦截，应正常施加")
	assert_eq(soft_resisted.size(), 0, "软控状态不应触发 status_resisted（韧性门只挡硬控）")


# ---------- S4b：immune（floor 后独立免伤门）----------

func _immune_libs() -> Dictionary:
	return _libs_with_content(
		{"npc.test.immune_basic": {"character_id": "npc.test.immune_basic", "slots": []}},
		{}, {},
		{"status.test.immune_shield": {"id": "status.test.immune_shield", "immune": true}},
	)


func _immune_setup() -> EncounterSetup:
	return EncounterSetup.from_dict({
		"id": "encounter.test.immune", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 999, "attack": 30, "speed": 30}},
				"loadout_id": "npc.test.immune_basic"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 999, "defense": 0, "evasion": 0, "speed": 1},
					"statuses": [{"status_id": "status.test.immune_shield"}]},
				"loadout_id": "npc.qinghe.chen_yu"},
		],
	})


func test_immune_status_blocks_all_damage_and_emits_event() -> void:
	var rep := _resolve(_immune_setup(), 1, _immune_libs())
	var immune_hits := 0
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) == BattleSim.EV_DAMAGE_IMMUNE and String(ev.get("target", "")) == "e":
			immune_hits += 1
	assert_gt(immune_hits, 0, "免疫状态应至少拦下一次对 e 的伤害并 emit damage_immune")
	assert_eq(int((rep["final_state"] as Dictionary)["units"]["e"]["hp"]), 999, "e 全程免疫，hp 应保持满血不变")


# ---------- S4b：reflect_bp（S11 非递归副伤害）----------

func _reflect_libs() -> Dictionary:
	return _libs_with_content(
		{"npc.test.reflect_basic": {"character_id": "npc.test.reflect_basic", "slots": []}},
		{}, {},
		{
			"status.test.reflector": {"id": "status.test.reflector", "reflect_bp": 10000},
			"status.test.immune_shield": {"id": "status.test.immune_shield", "immune": true},
		},
	)


func _reflect_setup(attacker_statuses: Array = []) -> EncounterSetup:
	var p_char: Dictionary = {"id": "npc.p", "stats": {"hp": 999, "attack": 30, "speed": 30}}
	if not attacker_statuses.is_empty():
		p_char["statuses"] = attacker_statuses
	return EncounterSetup.from_dict({
		"id": "encounter.test.reflect", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line", "character": p_char, "loadout_id": "npc.test.reflect_basic"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 999, "defense": 0, "evasion": 0, "speed": 1},
					"statuses": [{"status_id": "status.test.reflector"}]},
				"loadout_id": "npc.test.reflect_basic"},
		],
	})


func test_reflect_bounces_damage_to_attacker() -> void:
	var rep := _resolve(_reflect_setup(), 1, _reflect_libs())
	var reflect_events: Array = []
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) == BattleSim.EV_REFLECT:
			reflect_events.append(ev)
	assert_gt(reflect_events.size(), 0, "应观察到至少一次反弹（reflect_bp=10000=100%）")
	var first: Dictionary = reflect_events[0]
	assert_eq(String(first["actor"]), "e", "反弹的发起方 = 承受主伤害的防御方")
	assert_eq(String(first["target"]), "p", "反弹命中原 attacker")
	assert_gt(int(first["amount"]), 0, "反弹量 > 0")
	# 【变异钉】原写法 `hp_loss == amount − absorbed` 三个字段由 S11 同一次计算写出（自证式期望，恒真）。
	#   改成对**本 setup 的字面量事实**下断言：attacker 身上没有任何护盾来源（无 passive、无 shield 效果），
	#   故 absorbed 只能是 0；absorbed 若被误接成非 0（例如错读 defender 的盾），本条立刻变红。
	assert_eq(int(first["absorbed"]), 0, "本 setup 的 attacker 无任何护盾来源 → absorbed 必须恰为 0（字面量，非由 amount−hp_loss 反推）")
	assert_eq(int(first["hp_loss"]), int(first["amount"]), "无盾 → 反弹全额记入 hp_loss")


# ---------- S11 反弹的**落账**证据（审计 #11）----------
# 上面那条只证明反弹事件的三个字段自洽；「BattleSim 真的扣了 attacker 的血」零覆盖 —— 删掉 S11 的
# `_d("add", ["units", attacker, "hp"], -r_post, "反弹伤害")`，事件照发、amount/hp_loss 一字不变，
# 只是 boss 战胜率悄悄上移，而**没有 golden 去比**。本场把它钉成 final_state 的字面量差值。
#
# 独立推导（删掉整个 BattleSim 也写得出来）：守方 reflect_bp=10000（100%）、满血 10 点；这一击把它打死，
# hp_loss = 10（overkill 不计入，§12）→ 反弹 10 点；攻方无任何护盾来源 → 全额进 hp → 100 − 10 = 90。
const REFLECT_ATTACKER_HP: int = 100
const REFLECT_TARGET_HP: int = 10
const REFLECT_EXPECT_AMOUNT: int = 10   # hp_loss(10) × reflect_bp(10000/10000)


func _reflect_ledger_libs() -> Dictionary:
	return _libs_with_content(
		{
			"npc.test.reflect_striker": {"character_id": "npc.test.reflect_striker",
				"slots": [{"skill_id": "skill.test.reflect_probe", "target_rule": "nearest_enemy"}]},
			"npc.test.reflect_prey": {"character_id": "npc.test.reflect_prey", "slots": []},
		},
		{"skill.test.reflect_probe": {
			"id": "skill.test.reflect_probe", "school": "external", "action_type": "attack",
			"power": 200, "accuracy_mod": 9000, "cooldown": 0, "qi_cost": 0,
		}},
		{},
		{"status.test.full_reflector": {"id": "status.test.full_reflector", "reflect_bp": 10000}},
	)


func _reflect_ledger_setup() -> EncounterSetup:
	return EncounterSetup.from_dict({
		"id": "encounter.test.reflect_ledger", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": REFLECT_ATTACKER_HP, "speed": 30}},
				"loadout_id": "npc.test.reflect_striker"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": REFLECT_TARGET_HP, "defense": 0, "evasion": 0, "speed": 1},
					"statuses": [{"status_id": "status.test.full_reflector", "stacks": 1, "duration": -1}]},
				"loadout_id": "npc.test.reflect_prey"},
		],
	})


func test_reflect_deducts_attacker_hp_in_state() -> void:
	# 【变异钉】删掉 S11 的 `_d("add", ["units", attacker, "hp"], -r_post, "反弹伤害")`（或把 r_post 置 0）
	#   → EV_REFLECT 的 amount/absorbed/hp_loss 三个字段一字不变（它们来自 DamagePipeline 的原始量 + 本地
	#     shield 拆分），只有下面这条 final_state 差值断言变红。差值 10 ≠ 0，no-op 落不进。
	var rep := _resolve(_reflect_ledger_setup(), 1, _reflect_ledger_libs())
	assert_eq(String(rep["result"]), "win", "攻方一击速殛 → 守方来不及还手（攻方 hp 的唯一减项只剩反弹）")
	assert_eq(int(rep["turns"]), 1, "战斗必须恰好 1 回合（账才对得上字面量）")
	var first: Dictionary = {}
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) == BattleSim.EV_REFLECT:
			first = ev
			break
	assert_false(first.is_empty(), "应观察到一次反弹（reflect_bp=10000）")
	assert_eq(int(first["amount"]), REFLECT_EXPECT_AMOUNT, "反弹量 = 守方全部 10 点血 × 100%（字面量）")
	assert_eq(int(first["absorbed"]), 0, "攻方无任何护盾来源 → 反弹不被吸收（字面量）")
	# 杀手断言：反弹必须真的从 attacker 的血条上扣走。
	assert_eq(int((rep["final_state"] as Dictionary)["units"]["p"]["hp"]), REFLECT_ATTACKER_HP - REFLECT_EXPECT_AMOUNT,
		"攻方 hp = 100 − 反弹 10 = 90（反弹必须落账，不能只发事件）")


func test_reflect_respects_attacker_immune_gate() -> void:
	# 走 attacker 侧 immune 门（§10.3）——否则免疫对反弹形同虚设。
	var rep := _resolve(_reflect_setup([{"status_id": "status.test.immune_shield"}]), 1, _reflect_libs())
	var reflect_hits := 0
	var reflect_immune_hits := 0
	for e in (rep["events"] as Array):
		var ev: Dictionary = e
		if String(ev["type"]) == BattleSim.EV_REFLECT:
			reflect_hits += 1
		if String(ev["type"]) == BattleSim.EV_DAMAGE_IMMUNE and String(ev.get("detail", "")) == "reflect":
			reflect_immune_hits += 1
	assert_eq(reflect_hits, 0, "attacker 免疫时反弹绝不应真正命中")
	assert_gt(reflect_immune_hits, 0, "应观察到反弹被 attacker 侧 immune 门拦下")


# ---------- 公共入口 + 错误路径 ----------

func test_public_resolve_loads_from_disk() -> void:
	var rep := BattleSim.resolve(_seed_setup("duel_standoff"), 777)
	assert_ne(rep["result"], "", "public resolve() 自磁盘加载内容并结算到终局")
	assert_false(rep.has("error"), "正常路径无 error")


func test_unknown_topology_error_report() -> void:
	var setup := EncounterSetup.from_dict({
		"id": "encounter.test.badtopo", "topology_id": "topology.arena.does_not_exist",
		"units": [
			{"id": "p", "side": "player", "zone": "z", "character": {"id": "npc.p"}, "loadout_id": "npc.p"},
			{"id": "e", "side": "enemy", "zone": "z", "character": {"id": "npc.e"}, "loadout_id": "npc.e"},
		],
	})
	var rep := BattleSim.resolve(setup, 1)
	assert_eq(rep["result"], "", "未知 topology → 错误报告（result 空）")
	assert_true(rep.has("error"), "错误报告带 error 字段")
	# 两层 fail-loud：load_arena 报「未找到 topology」，resolve 再报「未找到 arena」——各消费一次。
	assert_push_error("未找到 topology")
	assert_push_error("未找到 arena")


func test_null_setup_error_report() -> void:
	var rep := BattleSim.resolve(null, 1)
	assert_eq(rep["result"], "")
	assert_true(rep.has("error"))
	assert_push_error("setup 为 null")


# ---------- 阶段 D：战果投影 report["outcome"]（纯增字段，消费方唯一稳定读取面）----------
# 覆盖：字段完整性 · 同 seed 逐位一致 · **不进 canonical state** · 玩家掉血反映在投影 ·
#       击杀归因/伤亡名单 · 残留状态 · 撤离标记 · overkill 不计入 hp_lost · 错误路径空投影。

const OUTCOME_KEYS: Array = [
	"schema_version", "result", "objective_result", "turns", "units", "casualties", "kills",
]
const OUTCOME_UNIT_KEYS: Array = [
	"id", "side", "character_id", "alive", "onfield", "hp", "hp_start", "hp_max", "hp_lost",
	"qi", "qi_max", "statuses", "escaped", "killed_by",
]


func _outcome_unit(outcome: Dictionary, uid: String) -> Dictionary:
	for u in (outcome["units"] as Array):
		if String((u as Dictionary)["id"]) == uid:
			return u
	return {}


func test_outcome_projection_shape_is_complete() -> void:
	var rep := _resolve(_seed_setup("encircle_1v6"), 424242)
	assert_true(rep.has("outcome"), "报告带 outcome 投影")
	var oc: Dictionary = rep["outcome"]
	assert_eq(_sorted(oc.keys()), _sorted(OUTCOME_KEYS), "outcome 顶层字段集完整且无冗余")
	assert_eq(int(oc["schema_version"]), BattleSim.OUTCOME_SCHEMA_VERSION, "投影自带版本号")
	assert_eq(String(oc["result"]), String(rep["result"]), "投影里的 result 与顶层同值（稳定入口）")
	assert_eq(String(oc["objective_result"]), String(rep["objective_result"]), "objective_result 同值")
	assert_eq(int(oc["turns"]), int(rep["turns"]), "turns 同值")
	assert_eq((oc["units"] as Array).size(), (rep["final_state"]["units"] as Dictionary).size(), "全部单位入投影")
	for side in ["player", "enemy"]:
		assert_true((oc["casualties"] as Dictionary).has(side), "casualties 恒含 %s 侧（哪怕为空）" % side)
		assert_true((oc["kills"] as Dictionary).has(side), "kills 恒含 %s 侧（哪怕为空）" % side)
	for u in (oc["units"] as Array):
		assert_eq(_sorted((u as Dictionary).keys()), _sorted(OUTCOME_UNIT_KEYS), "unit 投影字段集完整且无冗余")


func _sorted(a: Array) -> Array:
	var out := a.duplicate()
	out.sort()
	return out


func test_outcome_projection_deterministic_bitwise() -> void:
	# 同 setup + 同 seed → 投影逐位相同（无 dict 遍历序依赖）。
	var setup := _seed_setup("encircle_1v6")
	assert_eq(_resolve(setup, 424242)["outcome"], _resolve(setup, 424242)["outcome"], "同 seed 两跑 outcome 逐位一致")


func test_outcome_not_in_canonical_state() -> void:
	# 铁则：投影是**报告字段**，不是 GameState 的一部分——canonical state 的形状必须一字未动。
	var rep := _resolve(_seed_setup("duel_standoff"), 7)
	var st: Dictionary = rep["final_state"]
	assert_eq(_sorted(st.keys()), _sorted(["turn", "result", "units"]), "canonical state 顶层键未新增（无 outcome）")
	var expected_unit_keys: Array = []
	for k in BattleAssembler.UNIT_STATE_KEYS:
		expected_unit_keys.append(k)
	for uid in (st["units"] as Dictionary):
		var u: Dictionary = st["units"][uid]
		assert_eq(_sorted(u.keys()), _sorted(expected_unit_keys), "unit canonical 键集 == UNIT_STATE_KEYS（投影未污染）")
	assert_eq(StateHash.of(st), String(rep["final_state_hash"]), "终态指纹仍只覆盖 canonical state")


func test_outcome_reflects_player_hp_loss() -> void:
	# 玩家挨打但不死（敌高防打不动、玩家攻 1）→ 投影必须落下「打完掉了多少血」。
	var setup := EncounterSetup.from_dict({
		"id": "encounter.test.outcome_hp", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 999, "inner": 0, "attack": 1, "defense": 0, "evasion": 0, "speed": 1}}, "loadout_id": "npc.qinghe.chen_yu"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 999, "inner": 0, "attack": 30, "defense": 999, "speed": 9}}, "loadout_id": "npc.qinghe.chen_yu"},
		],
	})
	var rep := _resolve(setup, 1)
	var p := _outcome_unit(rep["outcome"], "p")
	assert_true(bool(p["alive"]), "玩家存活（打不死的对拼）")
	assert_eq(int(p["hp_start"]), 999, "hp_start = 战前 hp")
	assert_eq(int(p["hp"]), int(rep["final_state"]["units"]["p"]["hp"]), "投影 hp 逐位取自 final_state")
	assert_lt(int(p["hp"]), 999, "确实掉了血（否则本测试无判别力）")
	assert_eq(int(p["hp_lost"]), 999 - int(p["hp"]), "hp_lost = 战前 − 战后")
	assert_eq(int(p["qi"]), int(rep["final_state"]["units"]["p"]["qi"]), "qi 同样落投影")
	assert_eq(String(p["character_id"]), "npc.p", "带 npc 内容身份（局部 uid 之外，掉落/归因的键）")


func test_outcome_casualties_kills_and_overkill_clamp() -> void:
	# 玩家碾压（attack 500 vs 敌 hp 10）→ 伤亡名单 + 击杀归因；overkill 不计入 hp_lost。
	var setup := EncounterSetup.from_dict({
		"id": "encounter.test.outcome_kill", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 200, "inner": 100, "attack": 500, "speed": 20}}, "loadout_id": "npc.qinghe.chen_yu"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 10, "speed": 1}}, "loadout_id": "npc.qinghe.chen_yu"},
		],
	})
	var rep := _resolve(setup, 3)
	assert_eq(String(rep["result"]), "win")
	var oc: Dictionary = rep["outcome"]
	assert_eq(oc["casualties"], {"player": [], "enemy": ["e"]}, "伤亡名单取自终态 hp<=0")
	assert_eq(oc["kills"], {"player": ["e"], "enemy": []}, "击杀归入击杀者所属阵营")
	var e := _outcome_unit(oc, "e")
	assert_false(bool(e["alive"]), "敌方已死")
	assert_eq(String(e["killed_by"]), "p", "killed_by = death 事件的 by")
	assert_lte(int(e["hp"]), 0, "hp 原样取自 final_state（可为负 = overkill）")
	assert_eq(int(e["hp_lost"]), 10, "hp_lost 夹取到战前 hp——overkill 不计入")
	var p := _outcome_unit(oc, "p")
	assert_eq(String(p["killed_by"]), "", "存活者 killed_by 空")


func test_outcome_escaped_flag_and_residual_statuses() -> void:
	# breakout 撤离成功 → escaped 标记；起手永久 buff（status.tiaoxi）应作为残留状态落投影。
	var libs := _libs_with("npc.test.runner", {"character_id": "npc.test.runner", "stance": "breakout", "slots": []})
	var setup := EncounterSetup.from_dict({
		"id": "encounter.test.outcome_escape", "topology_id": "topology.arena.narrow_alley", "objective": "escape",
		"units": [
			{"id": "hero", "side": "player", "zone": "player_stand",
				"character": {"id": "npc.h", "stats": {"hp": 999, "defense": 200, "speed": 30},
					"statuses": [{"status_id": "status.tiaoxi", "stacks": 1, "duration": -1}]}, "loadout_id": "npc.test.runner"},
			{"id": "thug", "side": "enemy", "zone": "alley_entrance",
				"character": {"id": "npc.t", "stats": {"hp": 60, "attack": 10, "speed": 5}}, "loadout_id": "npc.qinghe.chen_yu"},
		],
	})
	var rep := _resolve(setup, 1, libs)
	assert_eq(String(rep["result"]), "escape")
	var oc: Dictionary = rep["outcome"]
	var hero := _outcome_unit(oc, "hero")
	assert_true(bool(hero["escaped"]), "达阈值的玩家单位标 escaped")
	assert_eq(hero["statuses"], [{"id": "status.tiaoxi", "stacks": 1, "duration": -1}], "残留状态带层数/剩余时长")
	assert_false(bool(_outcome_unit(oc, "thug")["escaped"]), "未撤离者不标 escaped")
	assert_eq(oc["casualties"], {"player": [], "enemy": []}, "escape 结局下双方无伤亡")


func test_outcome_dot_death_has_no_attribution_but_counts_as_casualty() -> void:
	# 口径钉死：dot 致死不发 death 事件（既有行为）→ killed_by 空、不进 kills；
	# 但 casualties 取自终态 hp<=0，必须照样记上（casualties 是伤亡权威，kills 只是有归属的子集）。
	var libs := _libs_with_content(
		{"npc.test.dotter": {"character_id": "npc.test.dotter", "slots": [{"skill_id": "skill.test.dot"}]},
			"npc.test.idle": {"character_id": "npc.test.idle", "slots": []}},
		{"skill.test.dot": {"id": "skill.test.dot", "school": "external", "action_type": "control",
			"power": 0, "range": 3, "cooldown": 0, "qi_cost": 0,
			"effects": [{"type": "apply_status", "status": "status.test.dot", "duration": 30, "chance": 10000}],
			"target_rules_allowed": ["nearest_enemy"], "target_rule_default": "nearest_enemy"}},
		{},
		{"status.test.dot": {"id": "status.test.dot", "dot": {"amount": 40, "damage_type": "physical"}}})
	var setup := EncounterSetup.from_dict({
		"id": "encounter.test.outcome_dot", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 999, "inner": 0, "defense": 999, "speed": 20}}, "loadout_id": "npc.test.dotter"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 60, "inner": 0, "attack": 1, "defense": 0, "evasion": 0, "speed": 1}}, "loadout_id": "npc.test.idle"},
		],
	})
	var rep := _resolve(setup, 11, libs)
	var oc: Dictionary = rep["outcome"]
	var e := _outcome_unit(oc, "e")
	assert_false(bool(e["alive"]), "dot 把敌方 tick 死")
	var saw_death_event := false
	for ev in rep["events"]:
		if String(ev["type"]) == "death":
			saw_death_event = true
	assert_false(saw_death_event, "dot 致死不发 death 事件（既有行为，本 stride 不改）")
	assert_eq(String(e["killed_by"]), "", "无 death 事件 → 归因为空（best-effort，不编造）")
	assert_eq(oc["casualties"], {"player": [], "enemy": ["e"]}, "casualties 仍记上（取自终态，是伤亡权威）")
	assert_eq(oc["kills"], {"player": [], "enemy": []}, "kills 只收有归因的死亡（casualties 的子集）")


func test_outcome_reinforcement_not_onfield_is_marked() -> void:
	# 未入场的增援单位（wave>=1 且在场位未腾出）→ onfield=false，消费方据此不给它算掉落/伤亡代价。
	# 窄巷 enemy_max_onfield=2：两名 wave-0 敌占满在场位（玩家 attack 1 vs defense 999 打不死）→ 空位恒 0，
	# wave-9 增援全程留在场外。
	var setup := EncounterSetup.from_dict({
		"id": "encounter.test.outcome_wave", "topology_id": "topology.arena.narrow_alley",
		"units": [
			{"id": "p", "side": "player", "zone": "player_stand",
				"character": {"id": "npc.p", "stats": {"hp": 1, "attack": 1, "speed": 1}}, "loadout_id": "npc.qinghe.chen_yu"},
			{"id": "e0", "side": "enemy", "zone": "alley_entrance",
				"character": {"id": "npc.e0", "stats": {"hp": 999, "inner": 100, "attack": 500, "defense": 999, "speed": 30}}, "loadout_id": "npc.qinghe.chen_yu", "wave": 0},
			{"id": "e1", "side": "enemy", "zone": "alley_entrance",
				"character": {"id": "npc.e1", "stats": {"hp": 999, "inner": 100, "attack": 500, "defense": 999, "speed": 29}}, "loadout_id": "npc.qinghe.chen_yu", "wave": 0},
			{"id": "e9", "side": "enemy", "zone": "alley_entrance",
				"character": {"id": "npc.e9", "stats": {"hp": 999, "speed": 5}}, "loadout_id": "npc.qinghe.chen_yu", "wave": 9},
		],
	})
	var rep := _resolve(setup, 3)
	assert_eq(String(rep["result"]), "lose", "玩家秒死 → 增援来不及入场")
	assert_true(bool(_outcome_unit(rep["outcome"], "e0")["onfield"]), "初始在场者 onfield")
	assert_false(bool(_outcome_unit(rep["outcome"], "e9")["onfield"]), "未放行的增援 onfield=false")
	assert_eq(rep["outcome"]["casualties"], {"player": ["p"], "enemy": []}, "玩家阵亡入 player 侧伤亡")
	assert_eq(rep["outcome"]["kills"], {"player": [], "enemy": ["p"]}, "敌方击杀玩家 → 记 enemy 侧")


func test_outcome_error_report_has_empty_projection() -> void:
	var rep := BattleSim.resolve(null, 1)
	assert_true(rep.has("outcome"), "错误报告同样带 outcome 键（消费方无需特判）")
	assert_eq(rep["outcome"], {}, "错误路径给空投影（同 summary 惯例）")
	assert_push_error("setup 为 null")


# ---------- V1：同速出手权是**一条被声明的规则**，不是排序算法的副产品 ----------
# 本门钉的不是「顺序对不对」，是**顺序由谁决定**。`BattleSim._act_order` 的第三级键必须是
# `ACT_ORDER_TIE_RULE` / `ACT_ORDER_SIDE_RANK`（side = 玩家可见量，COMBAT_DESIGN §2），
# **不得是 unit id 的字典序**——后者会让「谁先出手」绑在内容 ID 的拼写上：
# `bandit_a` < `"player"` < `thug_a`，于是同一条并列在两份遭遇里给出**相反**的先手
# （combat_lab/CLAUDE.md 红线② 点名的「顺序绑内容 ID 则改名即改伤害」同型）。
#
# **分母必须是两格一起**：两份逐位同构、只差敌方 id 拼写的同速 1v1。
#   · 落回 `a < b` 的旧写法在这两格给出相反先手 → `thug_a` 那格红；
#   · `bandit_a` 那格新旧同解、**单跑它恒绿**，抓不到任何东西。
# 第三格（玩家严格更快）是正对照：证明本规则只管**同速**，不是「敌方恒先」。

## 同速格的双方速度（相等 → 先手完全由并列规则决定，不由速度决定）。
const TIE_SPEED: int = 12
## 本门的 seed 与结论无关（行动序在任何掷骰之前算定），钉一个定值只为读数可复现。
const TIE_SEED: int = 1
## 敌方 id 的两种拼写：一个排在 `"player"` 之前，一个之后（旧写法在两者上给出相反先手）。
const TIE_ENEMY_BEFORE_PLAYER: String = "bandit_a"
const TIE_ENEMY_AFTER_PLAYER: String = "thug_a"


## 同速 1v1：玩家 id 恒为真实的 `"player"`（拼写对照的另一半），敌方 id 与速度可变。
## 双方血厚、伤害低 → 战斗不会在第一回合内终结，首个 decision 事件即本回合首个出手者。
func _tie_setup(enemy_id: String, player_speed: int) -> EncounterSetup:
	return EncounterSetup.from_dict({
		"id": "encounter.test.speed_tie", "topology_id": "topology.arena.narrow_alley",
		"units": [
			{"id": "player", "side": "player", "zone": "player_stand",
				"character": {"id": "npc.p", "stats": {"hp": 400, "inner": 60, "attack": 10, "defense": 40, "speed": player_speed}},
				"loadout_id": "npc.qinghe.chen_yu"},
			{"id": enemy_id, "side": "enemy", "zone": "alley_entrance",
				"character": {"id": "npc.e", "stats": {"hp": 400, "inner": 40, "attack": 10, "defense": 40, "speed": TIE_SPEED}},
				"loadout_id": "npc.qinghe.chen_yu"},
		],
	})


## 本场第一个真正出手的单位 id（decision 事件按发生序 append，故首条即首个出手者）。
func _first_actor(rep: Dictionary) -> String:
	for ev in rep["events"]:
		if String(ev["type"]) == BattleSim.EV_DECISION:
			return String(ev["actor"])
	return ""


func test_equal_speed_initiative_rule_is_declared_and_names_its_intent() -> void:
	# 规则必须有名字，而名字要说出意图（「严格更快才买得到先手」）——不是一个裸的 `a < b`。
	assert_eq(String(BattleSim.ACT_ORDER_TIE_RULE), "strictly_faster_wins_initiative",
		"同速出手权必须是一条**具名**规则，名字说出语义：速度买的是「严格更快」，同速不算快")
	assert_lt(int(BattleSim.ACT_ORDER_SIDE_RANK["enemy"]), int(BattleSim.ACT_ORDER_SIDE_RANK["player"]),
		"该规则的内容 = 同速时敌方先出手（玩家必须严格快过场上最快的敌人才买得到先手）")
	# 权威实现读的是 side，不是 id：同一个 uid 换 side 就换序位。
	assert_eq(BattleSim.act_order_side_rank({"units": {"x": {"side": "enemy"}}}, "x"),
		int(BattleSim.ACT_ORDER_SIDE_RANK["enemy"]), "act_order_side_rank 读的是 side（enemy）")
	assert_eq(BattleSim.act_order_side_rank({"units": {"x": {"side": "player"}}}, "x"),
		int(BattleSim.ACT_ORDER_SIDE_RANK["player"]), "act_order_side_rank 读的是 side（player）")


func test_equal_speed_initiative_is_not_decided_by_unit_id_spelling() -> void:
	# 两格只差敌方 id 的拼写（`"player"` 之前 / 之后），同速先手必须**同一个答案**。
	for enemy_id in [TIE_ENEMY_BEFORE_PLAYER, TIE_ENEMY_AFTER_PLAYER]:
		var first := _first_actor(_resolve(_tie_setup(String(enemy_id), TIE_SPEED), TIE_SEED))
		assert_eq(first, String(enemy_id),
			("同速（双方 speed %d）时的先手必须由 ACT_ORDER_TIE_RULE(%s) 决定——" +
			"速度买的是「严格更快」，同速不算快，故**同速时敌方先出手**。" +
			"实测敌方 id='%s' 时首个出手者是 '%s'，不是规则说的那一侧。两种病因各自的读法：" +
			"① 两格答案**相反** → 先手被 unit id 的字典序改写了（'player' 与 '%s' 的相对拼写），" +
			"这条规则退化成排序算法的副产品——改一个内容 ID 的名字就能改先手" +
			"（combat_lab/CLAUDE.md 红线② 同型）；" +
			"② 两格答案**一致但反了** → ACT_ORDER_SIDE_RANK 被改向了，那是一次**内容平衡决策**" +
			"（改判 5 格矩阵读数。**注意不是「退掉三条状态各一点效力」——T1 实测 chill 与 frostbite " +
			"在全部 42 份 fixture 里制造的跨侧翻转是 0 条，五处翻转全部出自 cripple 一条**），" +
			"不是排序细节，不该由这一行悄悄发生。")
			% [TIE_SPEED, String(BattleSim.ACT_ORDER_TIE_RULE), String(enemy_id), first, String(enemy_id)])


func test_strictly_faster_player_still_acts_first_in_both_spellings() -> void:
	# 正对照：本规则只管**同速**。玩家严格更快（+1）时先手仍归玩家，两种敌方拼写下都一样
	# ——否则上一条会被一个「敌方恒先」的错实现同样地满足。
	for enemy_id in [TIE_ENEMY_BEFORE_PLAYER, TIE_ENEMY_AFTER_PLAYER]:
		assert_eq(_first_actor(_resolve(_tie_setup(String(enemy_id), TIE_SPEED + 1), TIE_SEED)), "player",
			"玩家严格更快（%d > %d）时先手归玩家：同速规则不得越界成「敌方恒先」（敌方 id='%s'）"
			% [TIE_SPEED + 1, TIE_SPEED, String(enemy_id)])


func test_act_order_is_a_strict_total_order_so_stability_is_irrelevant() -> void:
	# `sort_custom` 不保证稳定（skeleton_lab/CONTRACT.md §命中飘字 已为此立过纪律）。
	# 三级键的最后一级是 uid，而 uid 是 `state["units"]` 的键 → 唯一 → 比较器是严格全序，
	# 排序结果与算法是否稳定无关。这里用「全场同速、只差 id」直接证：两跑逐位一致且顺序确定。
	var setup := EncounterSetup.from_dict({
		"id": "encounter.test.all_same_speed", "topology_id": "topology.arena.narrow_alley",
		"units": [
			{"id": "player", "side": "player", "zone": "player_stand",
				"character": {"id": "npc.p", "stats": {"hp": 400, "inner": 60, "attack": 10, "defense": 40, "speed": TIE_SPEED}},
				"loadout_id": "npc.qinghe.chen_yu"},
			{"id": "thug_b", "side": "enemy", "zone": "alley_entrance",
				"character": {"id": "npc.e", "stats": {"hp": 400, "inner": 40, "attack": 10, "defense": 40, "speed": TIE_SPEED}},
				"loadout_id": "npc.qinghe.chen_yu"},
			{"id": "thug_a", "side": "enemy", "zone": "alley_entrance",
				"character": {"id": "npc.e", "stats": {"hp": 400, "inner": 40, "attack": 10, "defense": 40, "speed": TIE_SPEED}},
				"loadout_id": "npc.qinghe.chen_yu"},
		],
	})
	var r1 := _resolve(setup, 77)
	assert_eq(r1, _resolve(setup, 77), "全场同速两跑逐位一致（确定性不依赖 sort_custom 的稳定性）")
	var actors: Array = []
	for ev in r1["events"]:
		if String(ev["type"]) == BattleSim.EV_DECISION:
			actors.append(String(ev["actor"]))
		if actors.size() >= 3:
			break
	assert_eq(actors, ["thug_a", "thug_b", "player"],
		"同速时：先按 ACT_ORDER_TIE_RULE 分侧（敌先），同侧同速再落 id 升序（最后一级确定性兜底）")


# ---------- U1：同波增援次序是**一条被声明的规则**，不是「`units[]` 恰好是那个顺序」 ----------
# 本门与 V1 那道门**同一套机制**（不是第二套）：分母 = 两份逐位同构、**只差增援单位 id 拼写**的 fixture，
# **必须两格一起跑**——
#   · 「同波按 uid 升序」的错实现在 B 格（声明序恰与 id 序一致）**恒绿**，单跑它抓不到任何东西；
#   · 只有 A 格（声明序与 id 序**相反**）会红。
# 第三个单位（`wave 2`，**刻意声明在两个 wave 1 之前**）是主键对照：证明波次压过声明序，
# 也就是说本规则不是「一律按数组序」。

## 同波两人的两种拼写：A 格声明序与 id 序**相反**，B 格一致（两格其余逐位同构）。
const RF_SPELLINGS: Array = [
	{"first": "zzz_vanguard", "second": "aaa_rear"},   # A：声明序 ≠ id 序（唯一能抓到病的一格）
	{"first": "aaa_vanguard", "second": "zzz_rear"},   # B：声明序 == id 序（错实现在这里恒绿）
]
## 后到的那一波（**声明在两个 wave 1 之前**，故它排最后只能由波次主键解释）。
const RF_LATE_WAVE_ID: String = "mmm_late"
## 本门的 seed 与结论无关（放行次序在任何掷骰之前算定），钉定值只为读数可复现。
const RF_SEED: int = 5


## 增援次序 fixture：encircle（`enemy_max_onfield=6`）+ 1 个 wave 0 敌方占位 → 回合 1 收尾腾出 5 个空位
## → 三个 pending **同一次 `_reinforce` 全部放行**，故 `reinforce` 事件的发生序 = 放行次序（可观测）。
## 双方血厚伤害低 → 战斗撑过回合 1。**`units[]` 的声明序刻意是 (wave2, wave1-first, wave1-second)**。
func _reinforce_order_setup(spelling: Dictionary) -> EncounterSetup:
	var tanky := {"hp": 400, "inner": 40, "attack": 8, "defense": 40, "speed": 10}
	return EncounterSetup.from_dict({
		"id": "encounter.test.reinforce_order", "topology_id": "topology.arena.encircle",
		"units": [
			{"id": "player", "side": "player", "zone": "player_pocket",
				"character": {"id": "npc.p", "stats": tanky}, "loadout_id": "npc.qinghe.chen_yu"},
			{"id": "hold", "side": "enemy", "zone": "enemy_left",
				"character": {"id": "npc.e", "stats": tanky}, "loadout_id": "npc.qinghe.chen_yu", "wave": 0},
			{"id": RF_LATE_WAVE_ID, "side": "enemy", "zone": "enemy_rear",
				"character": {"id": "npc.e", "stats": tanky}, "loadout_id": "npc.qinghe.chen_yu", "wave": 2},
			{"id": String(spelling["first"]), "side": "enemy", "zone": "enemy_rear",
				"character": {"id": "npc.e", "stats": tanky}, "loadout_id": "npc.qinghe.chen_yu", "wave": 1},
			{"id": String(spelling["second"]), "side": "enemy", "zone": "enemy_rear",
				"character": {"id": "npc.e", "stats": tanky}, "loadout_id": "npc.qinghe.chen_yu", "wave": 1},
		],
	})


## `reinforce` 事件按发生序 append，故这就是放行次序。
func _release_order(rep: Dictionary) -> Array:
	var out: Array = []
	for ev in rep["events"]:
		if String(ev["type"]) == BattleSim.EV_REINFORCE:
			out.append(String(ev["actor"]))
	return out


func test_reinforce_release_order_rule_is_declared_and_names_its_intent() -> void:
	# 规则必须有名字，而名字要说出意图（「波次为主键，同波按作者声明序」）——不是一个裸的局部下标 `i`。
	assert_eq(String(BattleSim.REINFORCE_ORDER_RULE), "wave_first_then_author_declared_order",
		"增援放行次序必须是一条**具名**规则：波次是主键，同波内按作者在 setup `units[]` 里的声明序")
	assert_eq(String(BattleSim.REINFORCE_WITHIN_WAVE_KEY), "setup_units_declaration_index",
		"同波那一级键必须点名它读的是**声明序位**（不是 uid 字典序）")
	# 权威实现读的是声明序位，不是拼写：把字典序**更小**的 uid 声明在后面，它的序位必须**更大**。
	var ctx := {"order": ["player", "zzz_vanguard", "aaa_rear"]}
	assert_eq(BattleSim.reinforce_release_rank(ctx, "zzz_vanguard"), 1, "先声明的 uid 序位更小")
	assert_gt(BattleSim.reinforce_release_rank(ctx, "aaa_rear"),
		BattleSim.reinforce_release_rank(ctx, "zzz_vanguard"),
		"'aaa_rear' 字典序更小但声明在后 → 序位必须更大（判据是声明序，不是 id 拼写）")
	assert_eq(BattleSim.reinforce_release_rank(ctx, "not_in_setup"), BattleSim.REINFORCE_RANK_UNKNOWN,
		"不在 setup 里的 uid fail-soft 排最后")


func test_reinforce_release_order_is_not_decided_by_unit_id_spelling() -> void:
	# 两格只差同波两人的 id 拼写，放行次序必须**都等于各自的声明序**（而非各自的 id 序）。
	for spelling in RF_SPELLINGS:
		var sp: Dictionary = spelling
		var want: Array = [String(sp["first"]), String(sp["second"]), RF_LATE_WAVE_ID]
		var got := _release_order(_resolve(_reinforce_order_setup(sp), RF_SEED))
		assert_eq(got, want,
			("增援放行次序必须由 REINFORCE_ORDER_RULE(%s) 决定：波次升序为主键，" +
			"同波按 REINFORCE_WITHIN_WAVE_KEY(%s) = 作者在 setup `units[]` 里的声明序。" +
			"本 fixture 声明序 = (%s[wave2], %s[wave1], %s[wave1])，故正解 = %s；实测 %s。" +
			"三种病因各自的读法：" +
			"① 两格答案**相反**（A 格红、B 格绿）→ 同波次序被 unit id 的字典序改写了，" +
			"这一级键退化成排序算法/拼写的副产品——改一个内容 ID 的名字就能改谁先进场" +
			"（combat_lab/CLAUDE.md 红线② 同型，同 V1 修掉的 ACT_ORDER_TIE_RULE）；" +
			"② 两格答案**一致但同波两人对调**了 → 同波那一级键被改向（改成「后声明的先上」），" +
			"那是一次**内容编排决策**（`enemy_max_onfield` 只腾一个空位时它单独决定谁进场)，" +
			"不该由这一行悄悄发生；" +
			"③ '%s' 跑到了最前 → **波次主键被绕过**了（它 wave=2 但声明在两个 wave 1 之前）。")
			% [String(BattleSim.REINFORCE_ORDER_RULE), String(BattleSim.REINFORCE_WITHIN_WAVE_KEY),
				RF_LATE_WAVE_ID, String(sp["first"]), String(sp["second"]), str(want), str(got),
				RF_LATE_WAVE_ID])


func test_cover_hit_clamp_preserves_full_int64_boundaries() -> void:
	assert_eq(BattleSim._cover_hit_bp(TacticalMapSpec.INT64_MIN, 10000), BattleSim.HIT_FLOOR_BP)
	assert_eq(BattleSim._cover_hit_bp(TacticalMapSpec.INT64_MAX, 10000), BattleSim.HIT_CEIL_BP)
	assert_eq(BattleSim._cover_hit_bp(6000, 500), 5500)
	assert_eq(BattleSim._cover_hit_bp(BattleSim.HIT_FLOOR_BP + 500, 500), BattleSim.HIT_FLOOR_BP)


func test_invalid_spatial_certificate_cannot_publish_partial_outcome() -> void:
	var report := BattleSim._build_report(null, 7, {}, {"spatial_error": "invalid spatial path certificate"})
	assert_push_error("invalid spatial path certificate")
	assert_eq(report["schema_version"], BattleSim.SPATIAL_REPORT_SCHEMA_VERSION)
	assert_eq(report["result"], "")
	assert_eq(report["error"], "invalid spatial path certificate")
	assert_true((report["events"] as Array).is_empty())
	assert_true((report["outcome"] as Dictionary).is_empty())
