extends GutTest
## Pure resource/recovery cases. Public catalogs supply genuine source rows;
## terminal resources and at-home lists below are declared unit inputs, not
## replay, physical arrival, World adoption or native gameplay evidence.

const Resources = preload("res://labs/skeleton_lab/life/qinghe_resident_resources.gd")
const Combat = preload("res://game/battle/local_civilian_combat_catalog.gd")
const Profession = preload("res://game/battle/local_civilian_profession_catalog.gd")
const Hash = preload("res://core/state_hash.gd")
const A_HE := "npc.qinghe.a_he"
const SHEN := "npc.qinghe.shen_shuoshu"
const LIN := "npc.qinghe.lin_wan"
const LIU := "npc.qinghe.liu_yunniang"
const LU := "npc.qinghe.lu_qing"
const BATTLE := "rt.battle.local_civilian_v6_resource_unit_1"


func _sources() -> Dictionary:
	var combat: Dictionary = Combat.load_catalog()
	var profession: Dictionary = Profession.load_catalog()
	assert_true(combat.get("ok", false), str(combat.get("diagnostic", "")))
	assert_true(profession.get("ok", false), str(profession.get("diagnostic", "")))
	return {"profiles": combat.get("profiles", {}), "professions": profession.get("profiles", {})}


func _initial() -> Dictionary:
	var sources: Dictionary = _sources()
	var result: Dictionary = Resources.initial(sources["profiles"], sources["professions"])
	assert_true(Resources.is_valid(result), "actual public seven-resident sources initialize")
	return result


func _endpoint(resources: Dictionary, npc_id: String, hp: int) -> Dictionary:
	var row: Dictionary = Resources.facts(resources, npc_id)
	return {"hp": hp, "hp_max": row["hp_max"], "qi": row["qi"], "qi_max": row["qi_max"],
		"downed_tick": 19 if hp == 0 else -1}


func _injured(npc_id: String, hp: int) -> Dictionary:
	var resources: Dictionary = _initial()
	var result: Dictionary = Resources.plan_terminal(resources, {},
		{npc_id: _endpoint(resources, npc_id, hp)}, BATTLE)
	assert_true(result["ok"], result["diagnostic"])
	return result


func _minutes(candidate: Dictionary, count: int, home: Array) -> Dictionary:
	var result: Dictionary = candidate
	for _minute in range(count):
		result = Resources.advance_minute(result["resources"], result["recoveries"], home)
		assert_true(result["ok"], result["diagnostic"])
	return result


func test_actual_seven_sources_exclude_lu_pin_complete_rows_and_detach_facts() -> void:
	var sources: Dictionary = _sources()
	var before: String = Hash.of(sources)
	var resources: Dictionary = Resources.initial(sources["profiles"], sources["professions"])
	assert_true(Resources.is_valid(resources))
	assert_eq(resources["residents"].keys(), Resources.NPC_IDS)
	assert_eq(resources["residents"].size(), 7)
	assert_false(resources["residents"].has(LU), "Lu keeps his existing sole companion resource owner")
	for index in range(Resources.NPC_IDS.size()):
		var npc_id: String = Resources.NPC_IDS[index]
		var row: Dictionary = Resources.facts(resources, npc_id)
		assert_eq(row["character_id"], npc_id)
		assert_eq(row["hp"], Resources.HP_CAPS[index])
		assert_eq(row["qi"], 0)
		assert_eq(row["source_profile_hash"], Hash.of(sources["profiles"][npc_id]))
		assert_eq(row["profession_hash"], Hash.of(sources["professions"][npc_id]))
		row["hp"] = 0
		assert_gt(resources["residents"][npc_id]["hp"], 0)
	assert_eq(Hash.of(sources), before)
	assert_true(Resources.source_matches(resources, sources["profiles"], sources["professions"]))
	assert_eq(Resources.facts(resources, LU), {})


func test_source_caps_identity_and_full_profile_or_profession_drift_refuse() -> void:
	var sources: Dictionary = _sources()
	var resources: Dictionary = Resources.initial(sources["profiles"], sources["professions"])
	var profiles: Dictionary = sources["profiles"].duplicate(true)
	profiles[A_HE]["character"]["stats"]["hp"] += 1
	assert_eq(Resources.initial(profiles, sources["professions"]), {})
	assert_false(Resources.source_matches(resources, profiles, sources["professions"]))
	profiles = sources["profiles"].duplicate(true)
	profiles[A_HE]["character"]["stats"]["inner"] = 1
	assert_eq(Resources.initial(profiles, sources["professions"]), {})
	profiles = sources["profiles"].duplicate(true)
	profiles[A_HE]["character"]["id"] = SHEN
	assert_eq(Resources.initial(profiles, sources["professions"]), {})
	profiles = sources["profiles"].duplicate(true)
	profiles[A_HE]["content_note"] += " changed"
	assert_false(Resources.source_matches(resources, profiles, sources["professions"]),
		"the entire source profile, not only resource caps, is pinned")
	var professions: Dictionary = sources["professions"].duplicate(true)
	professions[A_HE]["role_label"] += " changed"
	assert_false(Resources.source_matches(resources, sources["profiles"], professions))
	profiles = sources["profiles"].duplicate(true)
	profiles.erase(LIN)
	assert_eq(Resources.initial(profiles, sources["professions"]), {})
	profiles = sources["profiles"].duplicate(true)
	profiles[A_HE]["character"]["stats"]["hp"] = 72.0
	assert_eq(Resources.initial(profiles, sources["professions"]), {}, "canonical helper does not coerce live types")


func test_closed_resource_and_recovery_grammar_rejects_missing_extra_and_typed_facts() -> void:
	var resources: Dictionary = _initial()
	var bad: Dictionary = resources.duplicate(true)
	bad["residents"][LU] = bad["residents"][A_HE].duplicate(true)
	assert_false(Resources.is_valid(bad))
	bad = resources.duplicate(true)
	bad["residents"][A_HE]["qi_max"] = false
	assert_false(Resources.is_valid(bad))
	bad = resources.duplicate(true)
	bad["residents"][A_HE]["hp"] = 71
	assert_false(Resources.is_valid(bad), "an injured resource cannot claim no terminal provenance")
	bad = resources.duplicate(true)
	bad["residents"][A_HE]["source_profile_hash"] = "g".repeat(64)
	assert_false(Resources.is_valid(bad))
	assert_true(Resources.recovery_rows_valid({}))
	var rows: Dictionary = {A_HE: {"battle_id": BATTLE, "phase": "returning", "progress_minutes": 0}}
	assert_true(Resources.recovery_rows_valid(rows), "Life may validate structural grammar before World crossbinding")
	assert_false(Resources.recovery_rows_valid(rows, resources), "healthy people cannot have recovery rows")
	rows[A_HE]["progress_minutes"] = 1
	assert_false(Resources.recovery_rows_valid(rows))
	rows[A_HE] = {"battle_id": BATTLE, "phase": "resting", "progress_minutes": 60}
	assert_false(Resources.recovery_rows_valid(rows))
	rows[A_HE]["progress_minutes"] = 0.0
	assert_false(Resources.recovery_rows_valid(rows))


func test_mixed_terminal_subset_preserves_exact_resources_unaffected_rows_and_source_pins() -> void:
	var resources: Dictionary = _initial()
	var before: String = Hash.of(resources)
	var endpoints: Dictionary = {LIN: _endpoint(resources, LIN, 0),
		A_HE: _endpoint(resources, A_HE, 31), SHEN: _endpoint(resources, SHEN, 72)}
	var endpoint_before: String = Hash.of(endpoints)
	var result: Dictionary = Resources.plan_terminal(resources, {}, endpoints, BATTLE)
	assert_true(result["ok"], result["diagnostic"])
	assert_eq(result["changed_ids"], [A_HE, SHEN, LIN], "output order follows the registered source order")
	assert_eq(result["resources"]["residents"][A_HE]["hp"], 31)
	assert_eq(result["resources"]["residents"][LIN]["hp"], 0)
	assert_eq(result["recoveries"][A_HE], {"battle_id": BATTLE, "phase": "returning", "progress_minutes": 0})
	assert_eq(result["recoveries"][LIN], {"battle_id": BATTLE, "phase": "unconscious", "progress_minutes": 0})
	assert_false(result["recoveries"].has(SHEN))
	assert_eq(result["resources"]["residents"][LIU], resources["residents"][LIU])
	assert_true(Resources.recovery_rows_valid(result["recoveries"], result["resources"]))
	for npc_id: String in Resources.NPC_IDS:
		assert_eq(result["resources"]["residents"][npc_id]["source_profile_hash"],
			resources["residents"][npc_id]["source_profile_hash"])
	assert_eq(Hash.of(resources), before)
	assert_eq(Hash.of(endpoints), endpoint_before)
	result["resources"]["residents"][LIU]["hp"] = 0
	assert_eq(Hash.of(resources), before, "returned candidates cannot alias input rows")


func test_terminal_replay_and_bad_endpoint_refuse_whole_plan_without_alias_or_partial_effect() -> void:
	var applied: Dictionary = _injured(A_HE, 31)
	var resources: Dictionary = applied["resources"]
	var recoveries: Dictionary = applied["recoveries"]
	var before: String = Hash.of([resources, recoveries])
	var replay: Dictionary = Resources.plan_terminal(resources, recoveries,
		{A_HE: _endpoint(resources, A_HE, 31)}, BATTLE)
	assert_false(replay["ok"], "same battle cannot reset recovery even if terminal HP is identical")
	var good: Dictionary = _endpoint(resources, LIN, 12)
	var wrongs: Array = []
	for field: String in ["hp", "hp_max", "qi", "qi_max", "downed_tick"]:
		var wrong: Dictionary = good.duplicate(true)
		wrong[field] = float(wrong[field])
		wrongs.append(wrong)
	var over: Dictionary = good.duplicate(true)
	over["hp"] = over["hp_max"] + 1
	wrongs.append(over)
	var zero_without_down: Dictionary = good.duplicate(true)
	zero_without_down["hp"] = 0
	wrongs.append(zero_without_down)
	var positive_down: Dictionary = good.duplicate(true)
	positive_down["downed_tick"] = 3
	wrongs.append(positive_down)
	var extra: Dictionary = good.duplicate(true)
	extra["is_escaped"] = false
	wrongs.append(extra)
	for wrong: Dictionary in wrongs:
		var result: Dictionary = Resources.plan_terminal(resources, recoveries,
			{SHEN: _endpoint(resources, SHEN, 2), LIN: wrong}, BATTLE + "_next")
		assert_false(result["ok"])
		assert_eq(Hash.of([result["resources"], result["recoveries"]]), before)
		assert_eq(result["events"], [])
		result["resources"]["residents"][SHEN]["hp"] = 0
		assert_eq(Hash.of([resources, recoveries]), before)
	assert_false(Resources.plan_terminal(resources, recoveries, {LU: good}, BATTLE + "_next")["ok"])
	assert_true(Resources.plan_terminal(resources, recoveries, {}, BATTLE + "_next")["ok"],
		"an empty actual participant subset changes no resident facts")


func test_terminal_actual_healing_within_source_cap_is_retained_and_full_health_releases() -> void:
	var injured: Dictionary = _injured(A_HE, 31)
	var result: Dictionary = Resources.plan_terminal(injured["resources"], injured["recoveries"],
		{A_HE: _endpoint(injured["resources"], A_HE, 52)}, BATTLE + "_healed")
	assert_true(result["ok"])
	assert_eq(result["resources"]["residents"][A_HE]["hp"], 52,
		"terminal resources are exact, not min(entry,terminal)")
	var full: Dictionary = Resources.plan_terminal(result["resources"], result["recoveries"],
		{A_HE: _endpoint(result["resources"], A_HE, 72)}, BATTLE + "_full")
	assert_true(full["ok"])
	assert_eq(full["recoveries"], {})
	assert_eq(full["resources"]["residents"][A_HE]["last_battle_id"], BATTLE + "_full")


func test_unconscious_sixtieth_minute_wakes_one_without_same_minute_home_recovery() -> void:
	var injured: Dictionary = _injured(A_HE, 0)
	var original: String = Hash.of(injured)
	var held: Dictionary = _minutes(injured, 59, [A_HE])
	assert_eq(held["resources"]["residents"][A_HE]["hp"], 0)
	assert_eq(held["recoveries"][A_HE]["progress_minutes"], 59)
	var awake: Dictionary = _minutes(held, 1, [A_HE])
	assert_eq(awake["resources"]["residents"][A_HE]["hp"], 1)
	assert_eq(awake["recoveries"][A_HE], {"battle_id": BATTLE, "phase": "returning", "progress_minutes": 0})
	assert_eq(awake["awakened_ids"], [A_HE])
	assert_eq(awake["healed_ids"], [])
	assert_true(Resources.recovery_rows_valid(awake["recoveries"], awake["resources"]))
	var arrived: Dictionary = _minutes(awake, 1, [A_HE])
	assert_eq(arrived["resources"]["residents"][A_HE]["hp"], 1)
	assert_eq(arrived["recoveries"][A_HE]["phase"], "resting")
	assert_eq(arrived["recoveries"][A_HE]["progress_minutes"], 0)
	assert_eq(Hash.of(injured), original)


func test_home_arrival_grants_no_heal_then_full_bed_interval_caps_and_releases_once() -> void:
	var injured: Dictionary = _injured(A_HE, 65)
	var away: Dictionary = _minutes(injured, 120, [])
	assert_eq(away["resources"]["residents"][A_HE]["hp"], 65)
	var arrival: Dictionary = _minutes(away, 1, [A_HE])
	assert_eq(arrival["resources"]["residents"][A_HE]["hp"], 65)
	assert_eq(arrival["recoveries"][A_HE]["progress_minutes"], 0)
	var not_yet: Dictionary = _minutes(arrival, 59, [A_HE])
	assert_eq(not_yet["resources"]["residents"][A_HE]["hp"], 65)
	var full: Dictionary = _minutes(not_yet, 1, [A_HE])
	assert_eq(full["resources"]["residents"][A_HE]["hp"], 72)
	assert_eq(full["resources"]["residents"][A_HE]["qi"], 0)
	assert_eq(full["healed_ids"], [A_HE])
	assert_eq(full["released_ids"], [A_HE])
	assert_eq(full["events"][0]["hp_gain"], 7)
	assert_eq(full["recoveries"], {})
	assert_eq(full["resources"]["residents"][A_HE]["last_battle_id"], BATTLE)
	var after: Dictionary = _minutes(full, 120, [A_HE])
	assert_eq(after["resources"], full["resources"])
	assert_eq(after["events"], [])
	assert_eq(after["released_ids"], [])


func test_leaving_home_interrupts_bed_progress_and_return_does_not_reuse_it() -> void:
	var injured: Dictionary = _injured(LIN, 12)
	var resting: Dictionary = _minutes(injured, 60, [LIN])
	assert_eq(resting["recoveries"][LIN]["progress_minutes"], 59)
	var interrupted: Dictionary = _minutes(resting, 1, [])
	assert_eq(interrupted["recoveries"][LIN], {"battle_id": BATTLE, "phase": "returning", "progress_minutes": 0})
	var returned: Dictionary = _minutes(interrupted, 60, [LIN])
	assert_eq(returned["resources"]["residents"][LIN]["hp"], 12)
	assert_eq(returned["recoveries"][LIN]["progress_minutes"], 59)
	var healed: Dictionary = _minutes(returned, 1, [LIN])
	assert_eq(healed["resources"]["residents"][LIN]["hp"], 22)
	assert_eq(healed["healed_ids"], [LIN])


func test_resource_recovery_crossbinding_and_unknown_home_refuse_without_changes() -> void:
	var injured: Dictionary = _injured(LIN, 0)
	var resources: Dictionary = injured["resources"]
	var recoveries: Dictionary = injured["recoveries"]
	var before: String = Hash.of([resources, recoveries])
	assert_false(Resources.recovery_rows_valid({}, resources), "every injured resident needs its recovery episode")
	var wrong: Dictionary = recoveries.duplicate(true)
	wrong[LIN]["battle_id"] = BATTLE + "_other"
	assert_false(Resources.recovery_rows_valid(wrong, resources))
	wrong = recoveries.duplicate(true)
	wrong[LIN]["phase"] = "returning"
	assert_false(Resources.recovery_rows_valid(wrong, resources), "zero HP must remain unconscious")
	for home: Array in [[LU], [LIN, LIN], [1]]:
		var result: Dictionary = Resources.advance_minute(resources, recoveries, home)
		assert_false(result["ok"])
		assert_eq(Hash.of([result["resources"], result["recoveries"]]), before)
		assert_eq(result["awakened_ids"], [])
		result["recoveries"][LIN]["progress_minutes"] = 50
		assert_eq(Hash.of([resources, recoveries]), before)
