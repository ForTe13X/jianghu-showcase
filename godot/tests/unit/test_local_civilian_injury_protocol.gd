extends GutTest
## Actual public catalog/source construction and pure protocol arithmetic.
## Declared endpoint/forged-setup inputs below are not replay or earned injury.
## Root's integration suite owns real offensive checkpoints/terminal replay.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Fixture = preload("res://tests/unit/lu_qing_companion_fixture.gd")
const Resources = preload("res://labs/skeleton_lab/life/qinghe_resident_resources.gd")
const Companion = preload("res://labs/skeleton_lab/companions/lu_qing_companion_state.gd")
const Combat = preload("res://game/battle/local_civilian_combat_catalog.gd")
const Professions = preload("res://game/battle/local_civilian_profession_catalog.gd")
const Source = preload("res://game/battle/local_civilian_source_v6.gd")
const Protocol = preload("res://game/battle/local_civilian_battle_protocol_v6.gd")
const OldProtocol = preload("res://game/battle/local_civilian_battle_protocol_v5.gd")
const Tx = preload("res://game/battle/local_civilian_injury_transaction.gd")
const Hash = preload("res://core/state_hash.gd")
const A_HE := "npc.qinghe.a_he"
const LIN := "npc.qinghe.lin_wan"
const LU := "npc.qinghe.lu_qing"
const BATTLE := "rt.battle.local_civilian_v6_000001"


func _sources() -> Dictionary:
	var combat: Dictionary = Combat.load_catalog()
	var professions: Dictionary = Professions.load_catalog()
	assert_true(combat.get("ok", false), str(combat.get("diagnostic", "")))
	assert_true(professions.get("ok", false), str(professions.get("diagnostic", "")))
	return {"profiles": combat.get("profiles", {}), "professions": professions.get("profiles", {})}


func _resources() -> Dictionary:
	var source: Dictionary = _sources()
	var child: Dictionary = Resources.initial(source["profiles"], source["professions"])
	assert_true(Resources.is_valid(child))
	return child


func _companion() -> Dictionary:
	var source: Dictionary = _sources()
	var child: Dictionary = Companion.initial(source["profiles"][LU], source["professions"][LU])
	assert_true(Companion.is_valid(child))
	return child


func _row(role: String, id: String, hp: int, cap: int) -> Dictionary:
	return {"id": role, "character_id": id, "hp": hp, "hp_max": cap,
		"qi": 0, "qi_max": 0, "downed_tick": 19 if hp == 0 else -1}


func _planned(before: Dictionary, residents: Dictionary, actors: Dictionary) -> Dictionary:
	var endpoints: Dictionary = {}
	for role: String in actors:
		var id: String = actors[role]
		if not Resources.NPC_IDS.has(id): continue
		var row: Dictionary = residents[role]
		endpoints[id] = {"hp": row["hp"], "hp_max": row["hp_max"],
			"qi": row["qi"], "qi_max": row["qi_max"], "downed_tick": row["downed_tick"]}
	var result: Dictionary = Resources.plan_terminal(before, {}, endpoints, BATTLE)
	assert_true(result["ok"], result["diagnostic"])
	return result


func _town6() -> Dictionary:
	var state: Dictionary = Fixture.town5(91)
	assert_false(state.is_empty())
	if state.is_empty(): return {}
	var adopted: Dictionary = World.plan_enable_lu_qing_companion(state, Layout.life_geometry())
	assert_true(adopted.get("ok", false), str(adopted.get("diagnostic", "")))
	return adopted.get("candidate_state", {})


func _town7() -> Dictionary:
	var before: Dictionary = _town6()
	if before.is_empty(): return {}
	var plan: Dictionary = World.plan_enable_resident_injury(before, Layout.life_geometry())
	assert_true(plan.get("ok", false), str(plan.get("diagnostic", "")))
	return plan.get("candidate_state", {})


func _binding(world: Dictionary) -> Dictionary:
	var pose: Dictionary = world["qinghe_town"]["player_local_pose"]
	var point: Array = pose["player_position_milli"]
	@warning_ignore("integer_division")
	var cell: Array = [int(point[0]) / 16000, int(point[1]) / 16000]
	return {"schema_version": 2, "target_id": LU, "site_id": pose["site_id"],
		"floor_id": pose["floor_id"], "player_source_cell": cell}


func _pending(world: Dictionary) -> Dictionary:
	var plan: Dictionary = Tx.begin(world, Layout.life_geometry(), _binding(world),
		world["qinghe_town"]["player_local_pose"])
	assert_true(plan.get("ok", false), str(plan.get("diagnostic", "")))
	return plan.get("candidate_state", {})


func test_new_source_active_and_receipt_identities_do_not_upgrade_v5() -> void:
	var world: Dictionary = _town7()
	if world.is_empty(): return
	var before: String = Hash.of(world)
	var pending: Dictionary = _pending(world)
	if pending.is_empty(): return
	var active: Dictionary = pending[World.ACTIVE_BATTLE_KEY]
	assert_eq(active["schema_version"], 13)
	assert_eq(active["source_admission_id"], "local_civilian_source_v6")
	assert_eq(active["context_kind"], "local_civilian_injury")
	assert_eq(active["setup_snapshot"]["resident_resources_before"], world[World.RESIDENT_RESOURCES_KEY])
	assert_eq(active["setup_snapshot"]["recoveries_before"], world["qinghe_town"]["life"]["recoveries"])
	assert_eq(Protocol.active_diagnostic(active, pending[World.NEXT_ATTEMPT_SEQ_KEY],
		World.rt_battle_world_revision_hash(pending)), "")
	assert_ne(OldProtocol.active_diagnostic(active, pending[World.NEXT_ATTEMPT_SEQ_KEY],
		World.rt_battle_world_revision_hash(pending)), "", "old pending grammar retains its own identity")
	var forged: Dictionary = active.duplicate(true)
	for unit: Dictionary in forged["setup_snapshot"]["scenario"]["units"]:
		if unit["unit_id"] == "resident": unit["stats"]["hp"] -= 1
	forged["setup_hash"] = Hash.of(forged["setup_snapshot"])
	assert_ne(Protocol.active_diagnostic(forged, pending[World.NEXT_ATTEMPT_SEQ_KEY],
		World.rt_battle_world_revision_hash(pending)), "", "self hashing does not replace the owned opening resources")
	var prepared: Dictionary = Tx.prepare(pending, Layout.life_geometry())
	assert_true(prepared.get("ok", false), str(prepared.get("diagnostic", "")))
	assert_eq(Hash.of(world), before, "admission plans do not write the caller's World")


func test_resource_arithmetic_binds_mixed_people_exact_terminal_and_untouched_rows() -> void:
	var before: Dictionary = _resources()
	var actors := {"player": "player", "resident": A_HE, "resident_00": LIN}
	var residents := {"resident": _row("resident", A_HE, 0, 72), "resident_00": _row("resident_00", LIN, 27, 64)}
	var planned: Dictionary = _planned(before, residents, actors)
	var old_hash: String = Hash.of([before, residents])
	assert_eq(Protocol.resident_resources_diagnostic(before, planned["resources"], {},
		planned["recoveries"], actors, residents, BATTLE), "")
	for change: String in ["health", "identity", "caps", "source", "episode", "progress", "untouched"]:
		var after: Dictionary = planned["resources"].duplicate(true)
		var recoveries: Dictionary = planned["recoveries"].duplicate(true)
		match change:
			"health": after["residents"][LIN]["hp"] += 1
			"identity": after["residents"][A_HE]["character_id"] = LIN
			"caps": after["residents"][LIN]["hp_max"] += 1
			"source": after["residents"][LIN]["source_profile_hash"] = "0".repeat(64)
			"episode": recoveries[A_HE]["battle_id"] += "_other"
			"progress": recoveries[A_HE]["progress_minutes"] = 1
			"untouched": after["residents"]["npc.qinghe.song_sao"]["last_battle_id"] = BATTLE
		assert_ne(Protocol.resident_resources_diagnostic(before, after, {}, recoveries, actors, residents, BATTLE), "", change)
	assert_eq(Hash.of([before, residents]), old_hash)


func test_public_resource_diagnostics_refuse_incomplete_or_misbound_full_endpoint_rows() -> void:
	var before: Dictionary = _resources()
	var companion: Dictionary = _companion()
	var actors := {"player": "player", "resident": A_HE}
	var good: Dictionary = _row("resident", A_HE, 20, 72)
	var wrongs: Array = [null, {}, 7]
	for key: String in ["id", "character_id", "hp", "hp_max", "qi", "qi_max", "downed_tick"]:
		var missing: Dictionary = good.duplicate(true)
		missing.erase(key)
		wrongs.append(missing)
	var mistyped: Dictionary = good.duplicate(true)
	mistyped["hp"] = 20.0
	wrongs.append(mistyped)
	var misbound: Dictionary = good.duplicate(true)
	misbound["character_id"] = LIN
	wrongs.append(misbound)
	var dead_without_tick: Dictionary = good.duplicate(true)
	dead_without_tick["hp"] = 0
	wrongs.append(dead_without_tick)
	for row: Variant in wrongs:
		assert_ne(Protocol.resident_resources_diagnostic(before, before, {}, {}, actors, {"resident": row}, BATTLE), "")
		assert_ne(Protocol.companion_resources_diagnostic(companion, companion, actors, {"resident": row}, BATTLE), "")
	assert_ne(Protocol.resident_resources_diagnostic(before, before, {}, {}, actors, {}, BATTLE), "")


func test_lu_only_resource_transition_does_not_create_a_second_lu_row_or_recovery() -> void:
	var before: Dictionary = _resources()
	var companion: Dictionary = _companion()
	var actors := {"player": "player", "resident": LU}
	var residents := {"resident": _row("resident", LU, 0, 96)}
	var after: Dictionary = companion.duplicate(true)
	after["lu_qing"]["hp"] = 0
	after["lu_qing"]["phase"] = "rest_required"
	after["lu_qing"]["last_battle_id"] = BATTLE
	after["lu_qing"]["assignment_id"] = Companion.assignment_id(1)
	after["next_assignment_seq"] = 2
	assert_eq(Protocol.companion_resources_diagnostic(companion, after, actors, residents, BATTLE), "")
	assert_eq(Protocol.resident_resources_diagnostic(before, before, {}, {}, actors, residents, BATTLE), "")
	assert_false(before["residents"].has(LU))
	var double_owned: Dictionary = before.duplicate(true)
	double_owned["residents"][LU] = after["lu_qing"].duplicate(true)
	assert_ne(Protocol.resident_resources_diagnostic(before, double_owned, {}, {}, actors, residents, BATTLE), "")
	var healed: Dictionary = after.duplicate(true)
	healed["lu_qing"]["hp"] = 30
	assert_ne(Protocol.companion_resources_diagnostic(companion, healed, actors, residents, BATTLE), "")


func test_self_hashed_healthy_reserved_body_is_refused_and_shape_cannot_authorize_source() -> void:
	var world: Dictionary = _town7()
	if world.is_empty(): return
	var pending: Dictionary = _pending(world)
	if pending.is_empty(): return
	var active: Dictionary = pending[World.ACTIVE_BATTLE_KEY].duplicate(true)
	var setup: Dictionary = active["setup_snapshot"]
	var geometry: Dictionary = setup["geometry_projection"]
	var bystanders: Array = []
	for role: String in active["participant_map"]:
		if role.begins_with("resident_") and Resources.NPC_IDS.has(active["participant_map"][role]):
			bystanders.append(role)
	bystanders.sort()
	assert_false(bystanders.is_empty(), "actual opening supplies a healthy present bystander")
	if bystanders.is_empty(): return
	# Remove the last numbered role so the remaining source roster stays
	# contiguous. The forged reserved body retains that person's real pose.
	var role: String = bystanders.back()
	var id: String = active["participant_map"][role]
	var cell: Array = geometry["starts"][role]["cell"].duplicate()
	var source_cell: Array = geometry["starts"][role]["source_cell"].duplicate()
	var life: Dictionary = setup["source_participants"][role]["life"].duplicate(true)
	active["participant_map"].erase(role)
	setup["participant_map"].erase(role)
	setup["source_participants"].erase(role)
	geometry["starts"].erase(role)
	var units: Array = []
	for unit: Dictionary in setup["scenario"]["units"]:
		if unit["unit_id"] != role: units.append(unit)
	setup["scenario"]["units"] = units
	setup["reserved_bodies"][id] = {"id": id, "life": life,
		"source_cell": source_cell, "cell": cell, "presence": "unconscious"}
	geometry["terrain"][cell[1]] = String(geometry["terrain"][cell[1]]).substr(0, cell[0]) + "#" \
		+ String(geometry["terrain"][cell[1]]).substr(cell[0] + 1)
	setup["scenario"]["terrain"][cell[1]] = String(setup["scenario"]["terrain"][cell[1]]).substr(0, cell[0]) + "#" \
		+ String(setup["scenario"]["terrain"][cell[1]]).substr(cell[0] + 1)
	active["setup_hash"] = Hash.of(setup)
	var diagnostic: String = Protocol.active_diagnostic(active, pending[World.NEXT_ATTEMPT_SEQ_KEY],
		World.rt_battle_world_revision_hash(pending))
	assert_true(diagnostic.contains("not actually unconscious"), diagnostic)
	# A plausible self-hashed resource/pose tuple still has no authority to
	# replace the independently loaded World/source. This is a forged input.
	setup["resident_resources_before"]["residents"][id]["hp"] = 0
	setup["resident_resources_before"]["residents"][id]["last_battle_id"] = BATTLE + "_previous"
	setup["recoveries_before"][id] = {"battle_id": BATTLE + "_previous", "phase": "unconscious", "progress_minutes": 0}
	assert_false(Source.content_for_setup(world, Layout.life_geometry(), _binding(world), setup).get("ok", true))


func test_new_transaction_nonoffense_withdrawal_commits_one_receipt_for_actual_roster() -> void:
	var world: Dictionary = _town7()
	if world.is_empty(): return
	var pending: Dictionary = _pending(world)
	if pending.is_empty(): return
	var actors: Dictionary = pending[World.ACTIVE_BATTLE_KEY]["participant_map"]
	assert_eq(actors["resident"], LU)
	var before: String = Hash.of(pending)
	var settled: Dictionary = Tx.settle(pending, Layout.life_geometry(), true)
	assert_true(settled.get("ok", false), str(settled.get("diagnostic", "")))
	if not settled.get("ok", false): return
	var candidate: Dictionary = settled["candidate_state"]
	var receipt: Dictionary = settled["receipt"]
	assert_eq(receipt["schema_version"], 12)
	assert_eq(receipt["receipt_payload"]["result"], "withdrawal")
	var expected: Dictionary = world[World.RESIDENT_RESOURCES_KEY].duplicate(true)
	var present_ids: Array = []
	for id: String in Resources.NPC_IDS:
		if actors.values().has(id):
			expected["residents"][id]["last_battle_id"] = receipt["battle_id"]
			present_ids.append(id)
	assert_false(present_ids.is_empty(), "actual outdoor fixture includes owned healthy bystanders")
	assert_eq(receipt["receipt_payload"]["resident_resource_transition"], "terminal_resources")
	assert_eq(candidate[World.RESIDENT_RESOURCES_KEY], expected,
		"healthy actual participants retain exact resources and acquire only their receipt provenance")
	assert_eq(candidate["qinghe_town"]["life"]["recoveries"], {})
	assert_eq(candidate[World.ACTIVE_BATTLE_KEY], {})
	for key: String in ["inventory", "wanted", World.RNG_CURSORS_KEY, "battles_fought", World.RECORD_KEY]:
		assert_eq(candidate[key], pending[key], key)
	assert_eq(Protocol.receipt_diagnostic(receipt, receipt["battle_id"], candidate[World.NEXT_ATTEMPT_SEQ_KEY]), "")
	var committed: String = Hash.of(candidate)
	var retry: Dictionary = Tx.lookup_receipt(candidate, receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"])
	assert_true(retry.get("ok", false) and retry.get("found", false))
	assert_eq(retry["receipt"], receipt)
	assert_false(Tx.lookup_receipt(candidate, receipt["battle_id"], receipt["attempt_seq"], "0".repeat(64))["ok"])
	retry["receipt"]["receipt_payload"]["player"]["hp_after"] = 0
	assert_eq(Hash.of(candidate), committed, "receipt lookup cannot mutate the committed resource image")
	assert_eq(Hash.of(pending), before, "settlement remains a pure complete-candidate plan")


func test_new_transaction_refuses_unadopted_world_without_any_rng_or_law_change() -> void:
	var world: Dictionary = _town6()
	if world.is_empty(): return
	var before: String = Hash.of(world)
	var plan: Dictionary = Tx.begin(world, Layout.life_geometry(), _binding(world), world["qinghe_town"]["player_local_pose"])
	assert_false(plan.get("ok", false))
	assert_eq(Hash.of(world), before)
	assert_false(world.has(World.RESIDENT_RESOURCES_KEY), "loading/querying does not adopt the new seven-person child")
