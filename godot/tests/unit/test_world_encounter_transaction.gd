extends GutTest
## Source-backed domain checks. Terminal-order fixtures deliberately edit a
## factory state: they test projection/settlement arithmetic, not replay lineage.
## The separate reducer segment test verifies real commands against saved base.
## No Main route, failed storage write or human/controller claim is made here.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Admission = preload("res://game/battle/d01_world_encounter_source_admission.gd")
const AdmissionV2 = preload("res://game/battle/d01_world_encounter_source_admission_v2.gd")
const Registry = preload("res://game/battle/world_encounter_source_registry.gd")
const Rewards = preload("res://game/battle/world_encounter_reward_policy.gd")
const Outcome = preload("res://game/battle/world_encounter_outcome.gd")
const Settlement = preload("res://game/battle/world_encounter_settlement_candidate.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const V10_PATH: String = "res://data/saves/fixtures/save_v10_pre_ordinary.json"
const V10_SHA: String = "0f77b8cd025b7c6abebe7bac0ecb4487a41b1e376587f5344e437a74376a4993"
const SWORD: String = "item.weapon.old_iron_sword"


func test_genuine_v10_migration_preserves_all_facts_and_bytes() -> void:
	assert_eq(FileAccess.get_sha256(V10_PATH), V10_SHA)
	var envelope_v: Variant = SaveManager.read_envelope(V10_PATH)
	assert_not_null(envelope_v)
	if envelope_v == null:
		return
	var envelope: Dictionary = envelope_v
	assert_eq(envelope["save_version"], 10)
	assert_eq(envelope["state_hash"], "88dab0cb0277743cb94369970c5299ccdeb45330b66bfbd760da57ab7dc79967")
	var before: Dictionary = envelope["state"].duplicate(true)
	var migrated_v: Variant = SaveManager.migrate(before, 10, 11, World.save_state_migrations())
	assert_eq(migrated_v, before)
	assert_true(World.is_valid(migrated_v))
	assert_eq(StateHash.of(migrated_v), envelope["state_hash"])
	assert_eq(FileAccess.get_sha256(V10_PATH), V10_SHA, "migration never rewrites the historical fixture")
	var migrated: Dictionary = migrated_v
	migrated["inventory"]["owned"][SWORD] = 1
	assert_ne(migrated, before, "migration result must be a detached deep copy")
	assert_eq(envelope["state"], before)
	assert_eq(SaveManager.CURRENT_SAVE_VERSION, 23)
	assert_eq(World.SAVE_STATE_MIGRATION_STEPS, PackedInt32Array([1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22]))
	# Save21 is another explicit identity step, not automatic companion adoption.
	var v21: Variant = SaveManager.migrate(before, 20, 21, World.save_state_migrations())
	assert_eq(v21, before, "v20 to v21 preserves genuine facts and adds no companion or visit")
	assert_eq(FileAccess.get_sha256(V10_PATH), V10_SHA, "the additional identity step never rewrites the fixture")


func test_v10_gate_rejects_early_ordinary_active_and_receipt_claims() -> void:
	var fixture: Dictionary = _terminal_fixture("player_win")
	if fixture.is_empty():
		return
	var world: Dictionary = fixture["world"]
	var migrate: Callable = World.save_state_migrations()[10]
	assert_true(World.is_valid(world))
	assert_null(migrate.call(world))
	assert_push_error("historical state cannot contain ordinary RT variants")
	var planned: Dictionary = Settlement.plan(world)
	assert_true(planned["ok"], planned["diagnostic"])
	if not planned["ok"]:
		return
	assert_null(migrate.call(planned["candidate_state"]))
	assert_push_error("historical state cannot contain ordinary RT variants")
	assert_true(World.is_valid(planned["candidate_state"]), "the same union is valid in current envelope11")


func test_historical_spar_union_retains_exact_old_shapes_and_migration() -> void:
	var fixture: Dictionary = _pending_world()
	if fixture.is_empty():
		return
	var world: Dictionary = fixture["world"].duplicate(true)
	var active: Dictionary = world["active_battle"]
	for key: String in ["trigger_id", "source_admission_id", "reward_snapshot"]:
		active.erase(key)
	active["context_kind"] = World.RT_SPARRING_CONTEXT_KIND
	active["encounter_id"] = World.RT_SPARRING_ENCOUNTER_ID
	active["player_actor_id"] = "world_player"
	active["participant_map"] = {"world_player": "player", "world_rival": "npc.qinghe.rival"}
	active["frozen_cost_policy"] = World.rt_sparring_frozen_cost_policy()
	for version: int in [2, 3]:
		active["schema_version"] = version
		assert_true(World.is_valid(world), "historical structural variant%d remains valid" % version)
		assert_eq(World.save_state_migrations()[10].call(world), world)
		var extra: Dictionary = world.duplicate(true)
		extra["active_battle"]["trigger_id"] = World.RT_ORDINARY_TRIGGER_ID
		assert_false(World.is_valid(extra), "ordinary fields cannot leak into an old spar record")
	world["active_battle"] = {}
	world["settlement_receipts"]["old-spar"] = {"schema_version": 1, "battle_id": "old-spar",
		"attempt_seq": 1, "outcome_hash": "a".repeat(64),
		"settlement_policy_version": World.RT_SPARRING_POLICY_ID,
		"receipt_payload": {"old": "opaque canonical receipt"}}
	assert_true(World.is_valid(world), "historical receipt1 stays readable without a new payload schema")
	assert_eq(World.save_state_migrations()[10].call(world), world)
	assert_eq(World.RT_ACTIVE_BATTLE_SCHEMA_VERSION, 3)
	assert_eq(World.RT_SETTLEMENT_RECEIPT_SCHEMA_VERSION, 1)


func test_registry_rebuilds_exact_real_roster_geometry_and_dynamic_sword_after_cold_roundtrip() -> void:
	var fixture: Dictionary = _pending_world(111, 19, true)
	if fixture.is_empty():
		return
	var world: Dictionary = fixture["world"]
	var cold: Dictionary = _integers(JSON.parse_string(JSON.stringify(world)))
	assert_eq(cold, world)
	var prepared: Dictionary = Registry.prepare_pending_content(cold)
	assert_true(prepared["ok"], prepared["diagnostic"])
	if not prepared["ok"]:
		return
	var active: Dictionary = cold["active_battle"]
	for key: String in Registry.DESCRIPTOR_PINS:
		assert_eq(prepared["descriptor"][key], active[key])
	assert_true(prepared["descriptor"].is_read_only())
	assert_true(Registry.can_offer_resume(cold))
	var restored: Dictionary = Codec.decode_checkpoint(active["checkpoint_payload"], prepared["content"])
	assert_true(restored["ok"], restored.get("diagnostic", ""))
	if restored["ok"]:
		assert_eq(restored["state"]["actors"].size(), 3)
		assert_eq(restored["state"]["actors"]["player"]["source_low_hp_attack_profile"]["source_attack"], 32)
		assert_eq(restored["state"]["actors"]["player"]["stats"]["speed"], 13)
	assert_eq(active["setup_snapshot"]["scenario"]["terrain"], ["...", "...", "#.#", "...", "...", "..."])
	assert_eq(cold["player"]["stats"]["attack"], 24)
	assert_eq(cold["player"]["stats"]["speed"], 14)
	assert_eq(cold, world, "materialization cannot mutate world/setup/RNG")


func test_registry_refuses_self_hashed_source_forgery_and_stale_reward() -> void:
	var fixture: Dictionary = _pending_world()
	if fixture.is_empty():
		return
	var original: Dictionary = fixture["world"]
	var forged: Dictionary = original.duplicate(true)
	forged["active_battle"]["setup_snapshot"]["scenario"]["units"][0]["stats"]["attack"] += 1
	forged["active_battle"]["setup_hash"] = StateHash.of(forged["active_battle"]["setup_snapshot"])
	assert_true(World.is_valid(forged), "shape/hash is not source authorization")
	assert_false(Registry.describe_pending(forged)["ok"])
	forged = original.duplicate(true)
	forged["active_battle"]["reward_snapshot"]["table_hash"] = "b".repeat(64)
	assert_true(World.is_valid(forged))
	assert_false(Registry.describe_pending(forged)["ok"])
	forged = original.duplicate(true)
	forged["active_battle"]["participant_map"]["robber_b"] = "npc.qinghe.rival"
	assert_false(World.is_valid(forged))
	forged = original.duplicate(true)
	forged["coin"] += 1
	assert_false(Registry.describe_pending(forged)["ok"])
	assert_eq(fixture["world"], original)


func test_reward_recipe_pins_every_weighted_and_guaranteed_real_item() -> void:
	var described: Dictionary = Rewards.describe(World.RT_ORDINARY_TRIGGER_ID)
	assert_true(described["ok"], described["diagnostic"])
	if not described["ok"]:
		return
	var table: LtLootTableDef = described["table"]
	assert_eq(table.id, World.battle_spoils_table_id(World.RT_ORDINARY_TRIGGER_ID))
	assert_eq(table.guaranteed, [SWORD])
	assert_eq(table.roll_count, 1)
	var snapshot: Dictionary = described["reward_snapshot"]
	assert_eq(snapshot["table_hash"], StateHash.of(table.to_dict()))
	assert_eq(snapshot["item_definition_hashes"].size(), 8)
	for item_id: String in snapshot["item_definition_hashes"]:
		assert_eq(snapshot["item_definition_hashes"][item_id], StateHash.of(described["item_defs"][item_id].to_dict()))
	assert_true(Rewards.matches_snapshot(World.RT_ORDINARY_TRIGGER_ID, snapshot)["ok"])
	var changed: Dictionary = snapshot.duplicate(true)
	changed["item_definition_hashes"][SWORD] = "c".repeat(64)
	assert_false(Rewards.matches_snapshot(World.RT_ORDINARY_TRIGGER_ID, changed)["ok"])
	assert_true(Rewards.describe("unmapped-trigger")["reward_snapshot"]["table_id"].is_empty())


func test_win_candidate_has_exact_resources_records_guaranteed_loot_and_only_loot_rng_change() -> void:
	var fixture: Dictionary = _terminal_fixture("player_win", 95, 19)
	if fixture.is_empty():
		return
	var world: Dictionary = fixture["world"]
	var before: Dictionary = world.duplicate(true)
	var first: Dictionary = Settlement.plan(world)
	var second: Dictionary = Settlement.plan(world)
	assert_true(first["ok"], first["diagnostic"])
	assert_true(second["ok"], second["diagnostic"])
	if not first["ok"] or not second["ok"]:
		return
	assert_eq(first, second, "failed-save retry plans from the same saved precursor/cursor")
	assert_true(first.is_read_only())
	assert_true(first["candidate_state"].is_read_only())
	assert_true(first["receipt"].is_read_only())
	var candidate: Dictionary = first["candidate_state"]
	assert_true(World.is_valid(candidate))
	assert_eq(candidate["player"]["stats"]["hp"], 77)
	assert_eq(candidate["player"]["current_qi"], 37, "in-battle Qi gain persists exactly")
	assert_eq(candidate["player"]["hp_max"], 120)
	assert_eq(candidate["battles_fought"], before["battles_fought"] + 1)
	assert_eq(candidate["next_seed"], before["next_seed"])
	assert_eq(candidate["current_day"], before["current_day"])
	assert_eq(candidate["record"], {"wins": 1, "losses": 0, "loss_streak": 0,
		"defeated": {"npc.qinghe.grave_robber_a": 1, "npc.qinghe.grave_robber_b": 1}})
	assert_true(candidate["active_battle"].is_empty())
	assert_eq(candidate["settlement_receipts"][world["active_battle"]["battle_id"]], first["receipt"])
	assert_true(first["receipt"]["receipt_payload"]["loot_report"]["items"].has(SWORD))
	assert_eq(first["receipt"]["receipt_payload"]["loot_report"]["items"].size(), 2)
	assert_true(int(candidate["inventory"]["owned"][SWORD]) >= 1)
	var old_cursors: Dictionary = before["world_rng_cursors"]
	var new_cursors: Dictionary = candidate["world_rng_cursors"]
	assert_ne(new_cursors.get("loot", ""), old_cursors.get("loot", ""))
	for name: String in old_cursors:
		if name != "loot":
			assert_eq(new_cursors[name], old_cursors[name])
	assert_eq(candidate["inventory"]["equipped"], before["inventory"]["equipped"])
	assert_eq(world, before, "planner never publishes its working RNG or intermediate world")
	assert_false(Settlement.plan(candidate)["ok"], "cleared attempt cannot settle again")


func test_defeat_low_hp_reuses_collapse_cost_and_counts_actual_enemy_even_on_loss() -> void:
	var fixture: Dictionary = _terminal_fixture("defeat", 1, 2)
	if fixture.is_empty():
		return
	var world: Dictionary = fixture["world"]
	var planned: Dictionary = Settlement.plan(world)
	assert_true(planned["ok"], planned["diagnostic"])
	if not planned["ok"]:
		return
	var candidate: Dictionary = planned["candidate_state"]
	assert_eq(candidate["player"]["stats"]["hp"], 0)
	assert_eq(candidate["player"]["hp_max"], 120 - World.collapse_bruise(1, 120))
	assert_eq(candidate["record"], {"wins": 0, "losses": 1, "loss_streak": 1,
		"defeated": {"npc.qinghe.grave_robber_a": 1}})
	assert_eq(candidate["inventory"], world["inventory"])
	assert_eq(candidate["world_rng_cursors"], world["world_rng_cursors"])
	assert_true(planned["receipt"]["receipt_payload"]["loot_report"]["items"].is_empty())
	assert_false(World.can_act(candidate))


func test_pinned_win_can_end_downed_after_last_enemy_and_still_grants_authored_loot() -> void:
	var fixture: Dictionary = _terminal_fixture("player_win", 1, 2, true)
	if fixture.is_empty():
		return
	var projected: Dictionary = Outcome.project(fixture["world"])
	assert_true(projected["ok"], projected["diagnostic"])
	var planned: Dictionary = Settlement.plan(fixture["world"])
	assert_true(planned["ok"], planned["diagnostic"])
	if planned["ok"]:
		assert_eq(planned["candidate_state"]["player"]["stats"]["hp"], 0)
		assert_eq(planned["candidate_state"]["player"]["hp_max"], 96)
		assert_eq(planned["candidate_state"]["record"]["wins"], 1)
		assert_true(planned["receipt"]["receipt_payload"]["loot_report"]["items"].has(SWORD))
		assert_false(Admission.plan_start(planned["candidate_state"])["ok"], "existing recovery must restore positive HP before a new fight")


func test_draw_and_timeout_clear_streak_without_win_loss_or_loot() -> void:
	for result: String in ["draw", "timeout"]:
		var fixture: Dictionary = _terminal_fixture(result)
		if fixture.is_empty():
			return
		var world: Dictionary = fixture["world"]
		world["record"]["loss_streak"] = 3
		_repin_world(world)
		var planned: Dictionary = Settlement.plan(world)
		assert_true(planned["ok"], planned["diagnostic"])
		if not planned["ok"]:
			continue
		var candidate: Dictionary = planned["candidate_state"]
		assert_eq(candidate["record"]["wins"], 0)
		assert_eq(candidate["record"]["losses"], 0)
		assert_eq(candidate["record"]["loss_streak"], 0)
		assert_eq(candidate["record"]["defeated"].size(), 2, "timeout may preserve an early casualty then drain the other after the limit")
		assert_eq(candidate["inventory"], world["inventory"])
		assert_eq(candidate["world_rng_cursors"], world["world_rng_cursors"])


func test_terminal_projection_refuses_wrong_first_result_order_and_undrained_shots() -> void:
	var fixture: Dictionary = _terminal_fixture("player_win", 120, 60, true)
	if fixture.is_empty():
		return
	var battle: Dictionary = fixture["battle"].duplicate(true)
	var world: Dictionary = fixture["world"].duplicate(true)
	battle["actors"]["player"]["downed_tick"] = 7
	_set_checkpoint(world, battle)
	assert_false(Outcome.project(world)["ok"], "player fell before the last enemy; a win label is invalid")
	battle = fixture["battle"].duplicate(true)
	battle["terminal_result"] = "draw"
	_set_checkpoint(world, battle)
	assert_false(Outcome.project(world)["ok"], "late projectile downing cannot relabel first win as draw")
	battle = fixture["battle"].duplicate(true)
	battle["terminal_result"] = "surrender"
	_set_checkpoint(world, battle)
	assert_false(Outcome.project(world)["ok"], "ordinary1v2 has no invented surrender path")
	battle = fixture["battle"].duplicate(true)
	battle["projectiles"] = ["synthetic_inflight_projectile"]
	_set_checkpoint(world, battle)
	assert_false(Outcome.project(world)["ok"], "released shots cannot be omitted from a terminal settlement")


func test_real_terminal_drain_keeps_first_win_after_a_synthetic_released_enemy_shot() -> void:
	# Normal source world0 allocates battle577895734 and the real legacy hit
	# stream rolls4875 against7700bp here. World27 legitimately rolls7978/misses;
	# do not force a hit or edit/reseed any actor cursor to manufacture downing.
	var fixture: Dictionary = _terminal_fixture("player_win", 120, 60, false, 0)
	if fixture.is_empty():
		return
	var state: Dictionary = fixture["battle"].duplicate(true)
	# Fixture-only release; the subsequent three drain ticks use real HitRules.
	# This does not establish the earlier release's replay authority.
	state["projectiles"] = ["late_robber_bolt|robber_b|enemy|1|3|0|-1|13|2|1000|1|0|0"]
	var world: Dictionary = fixture["world"].duplicate(true)
	_set_checkpoint(world, state)
	assert_false(Outcome.project(world)["ok"], "pre-drain terminal refuses settlement")
	var contact_seen: bool = false
	var hit_seen: bool = false
	var shield_seen: bool = false
	for index: int in 4:
		if state["projectiles"].is_empty():
			break
		var stepped: Dictionary = Step.step(state, [])
		assert_true(stepped["ok"], str(stepped.get("diagnostics", [])))
		if not stepped["ok"]:
			return
		for event: Dictionary in stepped["events"]:
			if String(event.get("kind", "")) == "projectile_contact":
				assert_eq(event["target_id"], "player")
				assert_eq(event["tick"], 14)
				contact_seen = true
			elif String(event.get("kind", "")) == "hit":
				assert_eq(event["target_id"], "player")
				assert_eq(event["attacker_id"], "robber_b")
				assert_eq(event["tick"], 14)
				assert_eq(event["hit_chance_bp"], 7700)
				assert_eq(event["roll"], 4875)
				assert_eq(event["shield_absorbed"], 40)
				assert_eq(event["pre_shield_damage"], 999)
				assert_eq(event["damage"], 959)
				hit_seen = true
			elif String(event.get("kind", "")) == "passive_effect_resolved":
				assert_eq(event["actor_id"], "player")
				assert_eq(event["passive_id"], "mindlaw.tiebushan")
				assert_eq(event["amount"], 40)
				assert_eq(event["charges_remaining"], 2)
				shield_seen = true
		state = stepped["state"]
	assert_true(contact_seen, "two-cell range must reach the hero at the actual contact boundary")
	assert_true(hit_seen, "the normal sourced hit stream must pass its actual accuracy/evasion gate")
	assert_true(shield_seen, "real Tiebushan shield resolves before the lethal HP consequence")
	assert_true(state["projectiles"].is_empty())
	assert_eq(state["terminal_result"], "player_win")
	assert_eq(state["actors"]["player"]["stats"]["hp"], 0)
	assert_eq(state["actors"]["player"]["downed_tick"], 14)
	assert_gt(state["actors"]["player"]["downed_tick"], maxi(
		state["actors"]["robber_a"]["downed_tick"], state["actors"]["robber_b"]["downed_tick"]),
		"late downing follows the latest enemy, preserving the first win")
	_set_checkpoint(world, state)
	var planned: Dictionary = Settlement.plan(world)
	assert_true(planned["ok"], planned["diagnostic"])
	if planned["ok"]:
		assert_eq(planned["candidate_state"]["record"]["wins"], 1)
		assert_true(planned["receipt"]["receipt_payload"]["loot_report"]["items"].has(SWORD))


func test_receipt_lookup_is_idempotent_conflict_checked_and_source_independent() -> void:
	var fixture: Dictionary = _terminal_fixture("player_win")
	if fixture.is_empty():
		return
	var planned: Dictionary = Settlement.plan(fixture["world"])
	assert_true(planned["ok"], planned["diagnostic"])
	if not planned["ok"]:
		return
	var committed: Dictionary = planned["candidate_state"].duplicate(true)
	var receipt: Dictionary = planned["receipt"]
	var before: Dictionary = committed.duplicate(true)
	var lookup: Dictionary = Settlement.lookup_receipt(committed, receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"])
	assert_true(lookup["ok"])
	assert_true(lookup["found"])
	assert_true(lookup["already_settled"])
	assert_eq(lookup["receipt"], receipt)
	assert_false(Registry.can_offer_resume(committed), "receipt lookup works without a pending source rebuild")
	assert_eq(committed, before, "reading receipt cannot grant, equip, roll or count")
	assert_false(Settlement.lookup_receipt(committed, receipt["battle_id"], receipt["attempt_seq"], "d".repeat(64))["ok"])
	assert_false(Settlement.lookup_receipt(committed, receipt["battle_id"], 2, receipt["outcome_hash"])["ok"])
	assert_false(Settlement.lookup_receipt(committed, "unknown", 1, receipt["outcome_hash"])["found"])


func test_duplicate_weighted_and_guaranteed_sword_are_both_owned_then_real_equip_changes_next_source() -> void:
	var reward: Dictionary = Rewards.describe(World.RT_ORDINARY_TRIGGER_ID)
	assert_true(reward["ok"])
	if not reward["ok"]:
		return
	var selected_seed: int = -1
	for seed: int in 256:
		var report: Dictionary = LtLootSystem.roll(reward["table"], RngService.new(seed))
		if report["items"] == [SWORD, SWORD]:
			selected_seed = seed
			break
	assert_true(selected_seed >= 0, "authored weighted pool can duplicate its guaranteed sword")
	if selected_seed < 0:
		return
	var fixture: Dictionary = _terminal_fixture("player_win", 120, 60, false, selected_seed)
	if fixture.is_empty():
		return
	var planned: Dictionary = Settlement.plan(fixture["world"])
	assert_true(planned["ok"], planned["diagnostic"])
	if not planned["ok"]:
		return
	var candidate: Dictionary = planned["candidate_state"]
	assert_eq(planned["receipt"]["receipt_payload"]["loot_report"]["items"], [SWORD, SWORD])
	assert_eq(candidate["inventory"]["owned"][SWORD], 2)
	var items: Dictionary = World.load_item_defs()
	var equipped: Dictionary = Reducer.apply(candidate, LtLootLedger.equip(candidate, items[SWORD], "main_hand"))
	var next: Dictionary = Admission.plan_start(equipped)
	assert_true(next["ok"], next["diagnostic"])
	if next["ok"]:
		var unit: Dictionary = next["request"]["setup_snapshot"]["scenario"]["units"][0]
		assert_eq(unit["source_low_hp_attack_profile"]["source_attack"], 32)
		assert_eq(unit["stats"]["speed"], 13)
		assert_eq(unit["source_status_ids"], ["status.beishui"])
		assert_eq(unit["source_low_hp_attack_profile"]["source_ramp_cap"], 60)
	assert_eq(equipped["player"]["stats"]["attack"], 24)
	assert_eq(equipped["player"]["stats"]["speed"], 14)
	assert_eq(equipped["settlement_receipts"], candidate["settlement_receipts"])
	assert_eq(LtLootLedger.equip(equipped, items[SWORD], "main_hand"), [], "two owned copies do not equip twice")


func test_matching_old_receipt_is_readable_while_a_fresh_source_attempt_is_active() -> void:
	var fixture: Dictionary = _terminal_fixture("player_win")
	if fixture.is_empty():
		return
	var planned: Dictionary = Settlement.plan(fixture["world"])
	assert_true(planned["ok"], planned["diagnostic"])
	if not planned["ok"]:
		return
	var committed: Dictionary = planned["candidate_state"].duplicate(true)
	var next: Dictionary = _begin_pending(committed)
	if next.is_empty():
		return
	var pending: Dictionary = next["world"]
	assert_true(World.is_valid(pending))
	assert_eq(pending["next_attempt_seq"], 3)
	assert_eq(pending["active_battle"]["battle_id"], "rt.battle.d01_mass_grave_000002")
	assert_ne(pending["world_rng_cursors"]["battle"], committed["world_rng_cursors"]["battle"])
	var receipt: Dictionary = planned["receipt"]
	var before: Dictionary = pending.duplicate(true)
	var lookup: Dictionary = Settlement.lookup_receipt(pending, receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"])
	assert_true(lookup["ok"])
	assert_true(lookup["found"])
	assert_true(lookup["already_settled"])
	assert_eq(lookup["receipt"], receipt)
	assert_eq(pending, before, "old receipt retry cannot replace, advance or settle the new attempt")


func test_record_and_battle_overflow_abort_without_world_or_cursor_mutation() -> void:
	var fixture: Dictionary = _terminal_fixture("player_win")
	if fixture.is_empty():
		return
	for dimension: String in ["battles_fought", "wins", "defeated"]:
		var world: Dictionary = fixture["world"].duplicate(true)
		if dimension == "battles_fought":
			world[dimension] = World.INT64_MAX
		elif dimension == "wins":
			world["record"]["wins"] = World.INT64_MAX
		else:
			world["record"]["defeated"]["npc.qinghe.grave_robber_a"] = World.INT64_MAX
		_repin_world(world)
		var before: Dictionary = world.duplicate(true)
		assert_true(World.is_valid(world))
		assert_false(Settlement.plan(world)["ok"])
		assert_eq(world, before)


func test_loot_ledger_overflow_discards_detached_working_cursor() -> void:
	var fixture: Dictionary = _terminal_fixture("player_win")
	if fixture.is_empty():
		return
	var world: Dictionary = fixture["world"]
	world["inventory"]["owned"][SWORD] = World.INT64_MAX
	_repin_world(world)
	var before: Dictionary = world.duplicate(true)
	assert_false(Settlement.plan(world)["ok"])
	assert_push_error("将溢出 int64")
	assert_eq(world, before)
	assert_true(world["settlement_receipts"].is_empty())
	assert_false(world["active_battle"].is_empty())


func test_consequence_dto_rejects_missing_ids_duplicates_healing_and_fabricated_casualties() -> void:
	var fixture: Dictionary = _terminal_fixture("player_win")
	if fixture.is_empty():
		return
	var projected: Dictionary = Outcome.project(fixture["world"])
	assert_true(projected["ok"], projected["diagnostic"])
	if not projected["ok"]:
		return
	var dto: Dictionary = projected["consequence"]
	assert_not_null(World.ordinary_battle_outcome_deltas(fixture["world"], dto))
	var changed: Dictionary = dto.duplicate(true)
	changed["units"][0].erase("id")
	changed["units"][0]["unit_id"] = "player"
	assert_null(World.ordinary_battle_outcome_deltas(fixture["world"], changed))
	changed = dto.duplicate(true)
	changed["units"].append(changed["units"][0].duplicate(true))
	assert_null(World.ordinary_battle_outcome_deltas(fixture["world"], changed))
	changed = dto.duplicate(true)
	changed["units"][0]["hp_lost"] = 0
	assert_null(World.ordinary_battle_outcome_deltas(fixture["world"], changed))
	changed = dto.duplicate(true)
	changed["casualties"]["enemy"] = ["robber_a"]
	assert_null(World.ordinary_battle_outcome_deltas(fixture["world"], changed))


func test_real_source_commands_replay_from_saved_pending_base_and_forged_segment_refuses() -> void:
	var fixture: Dictionary = _pending_world(111, 19, true)
	if fixture.is_empty():
		return
	var world: Dictionary = fixture["world"]
	var state: Dictionary = fixture["opening"]["state"]
	var recording: Dictionary = Codec.begin(state)
	assert_true(recording["ok"])
	for index: int in 25:
		var commands: Array = _draft_commands(state) if String(state["phase"]) == "draft" else []
		if index == 1:
			commands = [{"schema_version": 1, "battle_id": state["battle_id"],
				"delivery_tick": state["combat_tick"], "seq": state["actors"]["player"]["last_command_seq"] + 1,
				"request_id": "ordinary_domain_auto", "actor_id": "player", "source": "manual",
				"kind": "set_mode", "payload": {"mode": "auto"}}]
		var stepped: Dictionary = Step.step(state, commands)
		assert_true(stepped["ok"], str(stepped.get("diagnostics", [])))
		if not stepped["ok"]:
			return
		recording = Codec.append_step(recording["transcript"], state, commands, stepped)
		assert_true(recording["ok"])
		state = stepped["state"]
	var payload: String = Codec.encode_checkpoint(Codec.capture_checkpoint(state)["checkpoint"])
	var verified: Dictionary = Admission.verify_checkpoint_submission(world, world["active_battle"]["setup_snapshot"],
		world["active_battle"]["checkpoint_payload"], payload, recording["transcript"])
	assert_true(verified["ok"], verified["diagnostic"])
	if verified["ok"]:
		assert_eq(verified["state"], state)
	var forged: Dictionary = state.duplicate(true)
	forged["actors"]["player"]["stats"]["qi"] = 0
	var forged_payload: String = Codec.encode_checkpoint(Codec.capture_checkpoint(forged)["checkpoint"])
	assert_false(Admission.verify_checkpoint_submission(world, world["active_battle"]["setup_snapshot"],
		world["active_battle"]["checkpoint_payload"], forged_payload, recording["transcript"])["ok"])
	assert_false(Outcome.project(world)["ok"], "nonterminal replay checkpoint cannot produce loot")


func test_old_and_large_active4_sources_cold_restore_without_mixing_identity_tuples() -> void:
	for large: bool in [false, true]:
		var fixture := _pending_world(111, 19, true, 27, large)
		if fixture.is_empty():
			return
		var world: Dictionary = _integers(JSON.parse_string(JSON.stringify(fixture["world"])))
		var prepared := Registry.prepare_pending_content(world)
		assert_true(prepared["ok"], prepared["diagnostic"])
		if not prepared["ok"]:
			return
		var active: Dictionary = world["active_battle"]
		var restored := Codec.decode_checkpoint(active["checkpoint_payload"], prepared["content"])
		assert_true(restored["ok"], restored.get("diagnostic", ""))
		if restored["ok"]:
			assert_eq(restored["state"]["board"]["width"], 18 if large else 3)
			assert_eq(restored["state"]["actors"]["player"]["source_low_hp_attack_profile"]["source_attack"], 32)
		for key: String in ["source_admission_id", "mapping_version", "ruleset_id", "content_directory", "scenario_id"]:
			var forged := world.duplicate(true)
			var other := World.rt_ordinary_source_identity(World.RT_ORDINARY_SOURCE_ADMISSION_ID if large
				else World.RT_ORDINARY_SOURCE_ADMISSION_V2_ID)
			forged["active_battle"][key] = other["scenario_ids"][0] if key == "scenario_id" else other[key]
			assert_false(World.is_valid(forged), "mixed active tuple: " + key)
			assert_false(Registry.describe_pending(forged)["ok"])
		var forged := world.duplicate(true)
		forged["active_battle"]["setup_snapshot"]["scenario"]["units"][0]["stats"]["attack"] += 1
		forged["active_battle"]["setup_hash"] = StateHash.of(forged["active_battle"]["setup_snapshot"])
		assert_true(World.is_valid(forged), "shape/hash alone cannot authorize either source")
		assert_false(Registry.describe_pending(forged)["ok"])


func test_old_receipt2_remains_readable_during_large_source_and_new_receipt_uses_its_own_tuple() -> void:
	var old_fixture := _terminal_fixture("player_win")
	if old_fixture.is_empty():
		return
	var old_settled := Settlement.plan(old_fixture["world"])
	assert_true(old_settled["ok"], old_settled["diagnostic"])
	if not old_settled["ok"]:
		return
	var source: Dictionary = old_settled["candidate_state"]
	var old_receipt: Dictionary = old_settled["receipt"]
	var large_pending := _begin_pending(source, true)
	if large_pending.is_empty():
		return
	var pending_world: Dictionary = large_pending["world"]
	assert_true(Registry.can_offer_resume(pending_world))
	assert_eq(pending_world["settlement_receipts"][old_receipt["battle_id"]], old_receipt)
	assert_true(Settlement.lookup_receipt(pending_world, old_receipt["battle_id"],
		old_receipt["attempt_seq"], old_receipt["outcome_hash"])["already_settled"])
	# A source-backed synthetic terminal isolates receipt compatibility. It is
	# deliberately separate from the real replay check below.
	var large_fixture := large_pending
	var battle: Dictionary = large_fixture["opening"]["state"].duplicate(true)
	battle["combat_tick"] = 12
	battle["spatial_tick"] = 11
	battle["terminal_result"] = "player_win"
	_down(battle["actors"]["robber_a"], 8)
	_down(battle["actors"]["robber_b"], 9)
	_set_checkpoint(large_fixture["world"], battle)
	var large_settled := Settlement.plan(large_fixture["world"])
	assert_true(large_settled["ok"], large_settled["diagnostic"])
	if not large_settled["ok"]:
		return
	var receipt: Dictionary = large_settled["receipt"]
	var payload: Dictionary = receipt["receipt_payload"]
	assert_eq(payload["source_admission_id"], AdmissionV2.SOURCE_ADMISSION_ID)
	assert_eq(payload["source_pins"]["mapping_version"], 2)
	assert_eq(payload["source_pins"]["ruleset_id"], AdmissionV2.RULESET_ID)
	assert_true(World.is_valid(large_settled["candidate_state"]))
	assert_eq(large_settled["candidate_state"]["settlement_receipts"][old_receipt["battle_id"]], old_receipt)
	assert_eq(large_settled["candidate_state"]["settlement_receipts"].size(), 2)
	assert_gt(large_settled["candidate_state"]["inventory"]["owned"].get(SWORD, 0), 0)
	for key: String in ["source_admission_id", "mapping_version", "ruleset_id", "scenario_id"]:
		var forged: Dictionary = large_settled["candidate_state"].duplicate(true)
		var forged_payload: Dictionary = forged["settlement_receipts"][receipt["battle_id"]]["receipt_payload"]
		if key == "source_admission_id":
			forged_payload[key] = World.RT_ORDINARY_SOURCE_ADMISSION_ID
		else:
			var identity := World.rt_ordinary_source_identity(World.RT_ORDINARY_SOURCE_ADMISSION_ID)
			forged_payload["source_pins"][key] = identity["scenario_ids"][0] if key == "scenario_id" else identity[key]
		assert_false(World.is_valid(forged), "mixed receipt tuple: " + key)
	var migrate: Callable = World.save_state_migrations()[10]
	assert_null(migrate.call(large_fixture["world"]))
	assert_push_error("historical state cannot contain ordinary RT variants")
	assert_null(migrate.call(large_settled["candidate_state"]))
	assert_push_error("historical state cannot contain ordinary RT variants")


func test_registry_checkpoint_dispatch_replays_the_saved_large_source_base() -> void:
	var fixture := _pending_world(120, 60, false, 29, true)
	if fixture.is_empty():
		return
	var world: Dictionary = fixture["world"]
	var state: Dictionary = fixture["opening"]["state"]
	var before := StateHash.of(world)
	var recording := Codec.begin(state)
	for index in 3:
		var commands: Array = _draft_commands(state) if state["phase"] == "draft" else []
		var stepped := Step.step(state, commands)
		assert_true(stepped["ok"], str(stepped.get("diagnostics", [])))
		if not stepped["ok"]:
			return
		recording = Codec.append_step(recording["transcript"], state, commands, stepped)
		assert_true(recording["ok"])
		state = stepped["state"]
	var payload := Codec.encode_checkpoint(Codec.capture_checkpoint(state)["checkpoint"])
	var verified := Registry.verify_checkpoint_submission(world, payload, recording["transcript"])
	assert_true(verified["ok"], verified.get("diagnostic", ""))
	if verified["ok"]:
		assert_eq(verified["state"], state)
	assert_eq(StateHash.of(world), before)
	assert_false(Registry.verify_checkpoint_submission(world,
		world["active_battle"]["checkpoint_payload"], recording["transcript"])["ok"])


func _pending_world(hp: int = 120, qi: int = 60, sword: bool = false, run_seed: int = 27,
		large: bool = false) -> Dictionary:
	var source: Dictionary = World.new_game(run_seed)
	source["player_tile"] = "tile.qinghe.mass_grave"
	source["player"]["stats"]["hp"] = hp
	source["player"]["current_qi"] = qi
	if sword:
		var described: Dictionary = Rewards.describe(World.RT_ORDINARY_TRIGGER_ID)
		var report: Dictionary = LtLootSystem.roll(described["table"], RngService.new(run_seed))
		source = Reducer.apply(source, LtLootLedger.grant(source, report))
		source = Reducer.apply(source, LtLootLedger.equip(source, described["item_defs"][SWORD], "main_hand"))
	return _begin_pending(source, large)


func _begin_pending(source: Dictionary, large: bool = false) -> Dictionary:
	var attempt_seq: int = int(source["next_attempt_seq"])
	var battle_id: String = "rt.battle.d01_mass_grave_%06d" % attempt_seq
	var admitted: Dictionary = AdmissionV2.plan_start(source) if large else Admission.plan_start(source)
	assert_true(admitted["ok"], admitted["diagnostic"])
	if not admitted["ok"]:
		return {}
	var request: Dictionary = admitted["request"]
	var working_rng: RngService = RngService.new(World.run_seed(source))
	working_rng.restore_cursors(World.decode_rng_cursors(source["world_rng_cursors"]))
	var seed: int = working_rng.stream("battle").next_int(0, 2147483647)
	var opening: Dictionary = AdmissionV2.build_opening(source, request, battle_id, seed) if large \
		else Admission.build_opening(source, request, battle_id, seed)
	assert_true(opening["ok"], opening["diagnostic"])
	if not opening["ok"]:
		return {}
	var world: Dictionary = source.duplicate(true)
	world["world_rng_cursors"] = World.encode_rng_cursors(working_rng.snapshot_cursors())
	world["next_attempt_seq"] = attempt_seq + 1
	var active: Dictionary = {"schema_version": World.RT_ORDINARY_ACTIVE_BATTLE_SCHEMA_VERSION,
		"battle_id": battle_id, "attempt_seq": attempt_seq, "seed": seed,
		"world_revision_hash": World.rt_battle_world_revision_hash(world), "setup_hash": admitted["setup_hash"],
		"checkpoint_payload": opening["checkpoint_payload"], "checkpoint_seq": 0,
		"source_admission_id": AdmissionV2.SOURCE_ADMISSION_ID if large else World.RT_ORDINARY_SOURCE_ADMISSION_ID,
		"frozen_cost_policy": World.rt_ordinary_frozen_cost_policy(),
		"reward_snapshot": Rewards.describe(World.RT_ORDINARY_TRIGGER_ID)["reward_snapshot"]}
	for key: String in ["context_kind", "trigger_id", "encounter_id", "participant_map", "player_actor_id",
			"mapping_version", "ruleset_id", "ruleset_version", "content_hash", "content_directory",
			"scenario_id", "setup_snapshot", "return_context"]:
		active[key] = request[key].duplicate(true) if typeof(request[key]) == TYPE_DICTIONARY else request[key]
	world["active_battle"] = active
	assert_true(World.is_valid(world), "source-backed structural pending fixture")
	return {"world": world, "opening": opening, "source": source}


func _terminal_fixture(result: String, hp: int = 120, qi: int = 60,
		late_player_down: bool = false, run_seed: int = 27, large: bool = false) -> Dictionary:
	var fixture: Dictionary = _pending_world(hp, qi, false, run_seed, large)
	if fixture.is_empty():
		return {}
	var battle: Dictionary = fixture["opening"]["state"].duplicate(true)
	battle["combat_tick"] = 12
	battle["terminal_result"] = result
	var player: Dictionary = battle["actors"]["player"]
	var robber_a: Dictionary = battle["actors"]["robber_a"]
	var robber_b: Dictionary = battle["actors"]["robber_b"]
	player["stats"]["hp"] = mini(hp, 77)
	player["stats"]["qi"] = 37
	_down(robber_a, 8)
	_down(robber_b, 9)
	if result == "defeat":
		_down(player, 9)
		robber_b["stats"]["hp"] = 50
		robber_b["is_downed"] = false
		robber_b["downed_tick"] = -1
	elif result == "draw":
		_down(player, 9)
	elif result == "timeout":
		battle["combat_tick"] = int(battle["combat_tick_limit"]) + 2
		robber_b["downed_tick"] = int(battle["combat_tick_limit"]) + 1
	elif late_player_down:
		_down(player, 10)
	if battle.has("spatial_tick"):
		battle["spatial_tick"] = int(battle["combat_tick"]) - 1
	_set_checkpoint(fixture["world"], battle)
	fixture["battle"] = battle
	return fixture


func _down(actor: Dictionary, tick: int) -> void:
	actor["stats"]["hp"] = 0
	actor["is_downed"] = true
	actor["downed_tick"] = tick


func _set_checkpoint(world: Dictionary, battle: Dictionary) -> void:
	var captured: Dictionary = Codec.capture_checkpoint(battle)
	assert_true(captured["ok"], captured.get("diagnostic", ""))
	if captured["ok"]:
		world["active_battle"]["checkpoint_payload"] = Codec.encode_checkpoint(captured["checkpoint"])
	assert_true(World.is_valid(world))


func _repin_world(world: Dictionary) -> void:
	world["active_battle"]["world_revision_hash"] = World.rt_battle_world_revision_hash(world)


func _draft_commands(state: Dictionary) -> Array:
	var commands: Array = []
	for actor_id: String in state["draft_pending_actors"]:
		var actor: Dictionary = state["actors"][actor_id]
		var offers: Array = actor["deck_state"]["candidates"]
		commands.append({"schema_version": 1, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
			"seq": actor["last_command_seq"] + 1, "request_id": "ordinary_domain_draft_" + actor_id,
			"actor_id": actor_id, "source": "manual" if actor_id == "player" else "npc", "kind": "draft_commit",
			"payload": {"card_instance_ids": offers.slice(0, mini(3, offers.size()))}})
	return commands


func _integers(value: Variant) -> Variant:
	if typeof(value) == TYPE_FLOAT and float(value) == floor(float(value)):
		return int(value)
	if typeof(value) == TYPE_DICTIONARY:
		var out: Dictionary = {}
		for key: String in value:
			out[key] = _integers(value[key])
		return out
	if typeof(value) == TYPE_ARRAY:
		var out: Array = []
		for item: Variant in value:
			out.append(_integers(item))
		return out
	return value
