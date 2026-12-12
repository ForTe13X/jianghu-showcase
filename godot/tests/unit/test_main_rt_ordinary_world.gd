extends GutTest
## Main's retained source1/2 transaction seams with real admission/content and
## real reducer checkpoint replay. Synthetic terminal checkpoints are explicitly
## initialized through SaveManager only to exercise host CAS/receipt behavior;
## they are not claimed as completed gameplay or prior replay lineage.
## All saves use this dedicated test directory, never the user's real slot.

const MAIN_SCENE = preload("res://labs/skeleton_lab/main.tscn")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Admission = preload("res://game/battle/d01_world_encounter_source_admission.gd")
const AdmissionV2 = preload("res://game/battle/d01_world_encounter_source_admission_v2.gd")
const Registry = preload("res://game/battle/world_encounter_source_registry.gd")
const Rewards = preload("res://game/battle/world_encounter_reward_policy.gd")
const Outcome = preload("res://game/battle/world_encounter_outcome.gd")
const Settlement = preload("res://game/battle/world_encounter_settlement_candidate.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Session = preload("res://labs/combat_rt_lab/presentation/battle_session.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const TEST_DIR: String = "user://test_main_rt_ordinary_world"
const SWORD: String = "item.weapon.old_iron_sword"


func before_each() -> void:
	_wipe_slots()


func after_each() -> void:
	await get_tree().process_frame
	_wipe_slots()


func test_real_source_start_saves_opening_and_one_battle_cursor_before_mount() -> void:
	var main: SkeletonMain = _boot_source()
	var before: Dictionary = main.game_state().duplicate(true)
	var expected_rng: RngService = RngService.new(World.run_seed(before))
	expected_rng.restore_cursors(World.decode_rng_cursors(before["world_rng_cursors"]))
	var expected_seed: int = expected_rng.stream("battle").next_int(0, 2147483647)
	var started: Dictionary = main.call("_begin_rt_ordinary_pending", World.RT_ORDINARY_TRIGGER_ID)
	assert_true(started.get("ok", false), started.get("diagnostic", ""))
	if not started.get("ok", false):
		return
	var active: Dictionary = started["active_battle"]
	assert_eq(active["schema_version"], 4)
	assert_eq(active["battle_id"], "rt.battle.d01_mass_grave_000001")
	assert_eq(active["attempt_seq"], 1)
	assert_eq(active["seed"], expected_seed)
	assert_eq(active["participant_map"], Admission.PARTICIPANT_MAP)
	assert_eq(active["source_admission_id"], AdmissionV2.SOURCE_ADMISSION_ID)
	assert_eq(active["mapping_version"], AdmissionV2.MAPPING_VERSION)
	assert_eq(active["content_hash"], AdmissionV2.CONTENT_HASH)
	assert_eq(active["frozen_cost_policy"], World.rt_ordinary_frozen_cost_policy())
	assert_null(main.mounted_rt_session(), "allocation commits before any session is mounted")
	var committed: Dictionary = SaveManager.load_latest(TEST_DIR, World.save_state_migrations())
	assert_eq(committed, main.game_state())
	assert_eq(committed["next_attempt_seq"], 2)
	assert_eq(committed["world_rng_cursors"], World.encode_rng_cursors(expected_rng.snapshot_cursors()))
	assert_eq(committed["next_seed"], before["next_seed"])
	assert_eq(committed["battles_fought"], before["battles_fought"])
	var materialized: Dictionary = Registry.prepare_pending_content(committed)
	assert_true(materialized["ok"], materialized["diagnostic"])
	if materialized["ok"]:
		var restored: Dictionary = Codec.decode_checkpoint(active["checkpoint_payload"], materialized["content"])
		assert_true(restored["ok"], restored.get("diagnostic", ""))
		if restored["ok"]:
			assert_eq(restored["state"]["combat_tick"], 0)
			assert_eq(restored["state"]["actors"].size(), 3)
			assert_eq(restored["state"]["terminal_result"], "")
	var slots: Dictionary = _slots()
	var repeated: Dictionary = main.call("_begin_rt_ordinary_pending", World.RT_ORDINARY_TRIGGER_ID)
	assert_true(repeated.get("already_pending", false))
	assert_eq(repeated["active_battle"], active)
	assert_eq(_slots(), slots, "identical start retry cannot rotate a save or draw another seed")


func test_failed_start_preserves_live_world_rng_sequence_and_slots_for_identical_retry() -> void:
	var main: SkeletonMain = _boot_source()
	var before: Dictionary = main.game_state().duplicate(true)
	var rng: RngService = main.call("_get_world_rng")
	var cursors: Dictionary = rng.snapshot_cursors()
	var slots: Dictionary = _slots()
	main.set_save_dir(_blocker())
	var failed: Dictionary = main.call("_begin_rt_ordinary_pending", World.RT_ORDINARY_TRIGGER_ID)
	assert_false(failed.get("ok", true))
	assert_push_error("存档路径已是文件")
	assert_eq(main.game_state(), before)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(_slots(), slots)
	assert_eq(main.game_state()["next_attempt_seq"], 1)
	assert_true(main.game_state()["active_battle"].is_empty())
	main.set_save_dir(TEST_DIR)
	var retried: Dictionary = main.call("_begin_rt_ordinary_pending", World.RT_ORDINARY_TRIGGER_ID)
	assert_true(retried.get("ok", false), retried.get("diagnostic", ""))
	if retried.get("ok", false):
		var expected: RngService = RngService.new(World.run_seed(before))
		expected.restore_cursors(World.decode_rng_cursors(before["world_rng_cursors"]))
		assert_eq(retried["active_battle"]["seed"], expected.stream("battle").next_int(0, 2147483647))
		assert_eq(retried["active_battle"]["attempt_seq"], 1)


func test_stale_start_cannot_replace_newer_world_or_advance_live_rng() -> void:
	var main: SkeletonMain = _boot_source()
	var before: Dictionary = main.game_state().duplicate(true)
	var rng: RngService = main.call("_get_world_rng")
	var rng_before: Dictionary = rng.snapshot_cursors()
	var newer: Dictionary = before.duplicate(true)
	newer["coin"] += 1
	assert_true(SaveManager.save(TEST_DIR, newer))
	var slots: Dictionary = _slots()
	var rejected: Dictionary = main.call("_begin_rt_ordinary_pending", World.RT_ORDINARY_TRIGGER_ID)
	assert_false(rejected.get("ok", true))
	assert_push_error("latest committed state changed")
	assert_eq(main.game_state(), before)
	assert_eq(rng.snapshot_cursors(), rng_before)
	assert_eq(_slots(), slots)
	var cold: SkeletonMain = _boot()
	cold.call("_on_world_requested")
	assert_eq(cold.game_state(), newer)
	assert_true(cold.call("_begin_rt_ordinary_pending", World.RT_ORDINARY_TRIGGER_ID).get("ok", false))


func test_actual_checkpoint_replay_failed_write_retry_and_no_write_acknowledgement() -> void:
	var main: SkeletonMain = _boot_source(true, 29)
	if not _start(main):
		return
	var advanced: Dictionary = _real_segment(main.game_state(), 18)
	if advanced.is_empty():
		return
	var before: Dictionary = main.game_state().duplicate(true)
	var slots: Dictionary = _slots()
	var rng_before: Dictionary = (main.call("_get_world_rng") as RngService).snapshot_cursors()
	var battle_id: String = before["active_battle"]["battle_id"]
	main.set_save_dir(_blocker())
	assert_false(main.call("_persist_rt_sparring_checkpoint", advanced["payload"], advanced["transcript"], battle_id))
	assert_push_error("存档路径已是文件")
	assert_eq(main.game_state(), before)
	assert_eq(_slots(), slots)
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), rng_before)
	main.set_save_dir(TEST_DIR)
	assert_true(main.call("_persist_rt_sparring_checkpoint", advanced["payload"], advanced["transcript"], battle_id))
	assert_eq(main.game_state()["active_battle"]["checkpoint_seq"], 1)
	assert_eq(main.game_state()["active_battle"]["checkpoint_payload"], advanced["payload"])
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), main.game_state())
	var committed_slots: Dictionary = _slots()
	var empty_segment: Dictionary = Codec.begin(advanced["state"])
	assert_true(main.call("_persist_rt_sparring_checkpoint", advanced["payload"], empty_segment["transcript"], battle_id))
	assert_eq(_slots(), committed_slots, "same committed payload with a valid empty lineage is a no-write acknowledgement")
	assert_false(main.call("_persist_rt_sparring_checkpoint", advanced["payload"], {}, battle_id),
		"identical payload cannot bypass ordinary replay lineage")
	assert_eq(_slots(), committed_slots)


func test_checkpoint_refuses_forged_result_and_newer_disk_revision() -> void:
	var main: SkeletonMain = _boot_source()
	if not _start(main):
		return
	var advanced: Dictionary = _real_segment(main.game_state(), 18)
	if advanced.is_empty():
		return
	var before: Dictionary = main.game_state().duplicate(true)
	var slots: Dictionary = _slots()
	var battle_id: String = before["active_battle"]["battle_id"]
	var forged: Dictionary = advanced["state"].duplicate(true)
	var stats: Dictionary = forged["actors"]["player"]["stats"]
	stats["qi"] = (int(stats["qi"]) + 1) % (int(stats["qi_max"]) + 1)
	assert_false(main.call("_persist_rt_sparring_checkpoint", _capture(forged), advanced["transcript"], battle_id))
	assert_eq(main.game_state(), before)
	assert_eq(_slots(), slots)
	# A separately committed real reducer result models another checkpoint owner.
	var newer: Dictionary = before.duplicate(true)
	newer["active_battle"]["checkpoint_payload"] = advanced["payload"]
	newer["active_battle"]["checkpoint_seq"] = 1
	assert_true(SaveManager.save(TEST_DIR, newer))
	var newer_slots: Dictionary = _slots()
	assert_false(main.call("_persist_rt_sparring_checkpoint", advanced["payload"], advanced["transcript"], battle_id))
	assert_push_error("latest committed state changed")
	assert_eq(main.game_state(), before)
	assert_eq(_slots(), newer_slots)


func test_cold_mount_uses_exact_dynamic_source_and_nonterminal_exit_retains_attempt() -> void:
	var main: SkeletonMain = _boot_source(true, 29)
	if not _start(main):
		return
	var advanced: Dictionary = _real_segment(main.game_state(), 18)
	if advanced.is_empty():
		return
	var battle_id: String = main.game_state()["active_battle"]["battle_id"]
	assert_true(main.call("_persist_rt_sparring_checkpoint", advanced["payload"], advanced["transcript"], battle_id))
	var committed: Dictionary = main.game_state().duplicate(true)
	assert_false(Codec.decode_checkpoint(advanced["payload"], Loader.load_directory(Admission.CONTENT_DIRECTORY))["ok"],
		"changed actual source37 cannot restore from the static sword32 template")
	var cold: SkeletonMain = _boot()
	var mounted: Dictionary = cold.call("_mount_saved_rt_sparring")
	assert_true(mounted.get("ok", false), mounted.get("diagnostic", ""))
	if not mounted.get("ok", false):
		return
	var session: RtBattleSession = mounted["session"]
	session.set_process(false)
	session.set_physics_process(false)
	assert_eq(session.scene_file_path, "res://game/battle/d01_large_world_encounter_session.tscn")
	assert_eq(session.state["board"]["width"], 18)
	assert_eq(session.state["board"]["height"], 12)
	assert_eq(session.board_view.canvas.call("board_projection_geometry")["height_projection"], "absolute_z")
	assert_eq(session.state, advanced["state"])
	assert_eq(session.state["actors"]["player"]["source_low_hp_attack_profile"]["source_attack"], 37)
	assert_eq(session.state["actors"]["player"]["stats"]["speed"], 13)
	assert_eq(session.state["world_seed"], committed["active_battle"]["seed"])
	assert_eq(session.state["actors"]["player"]["deck_state"], advanced["state"]["actors"]["player"]["deck_state"])
	assert_eq(cold.game_state(), committed)
	var generation: int = int(cold.get("_rt_mount_generation"))
	var slots: Dictionary = _slots()
	session.call("_request_exit")
	assert_null(cold.mounted_rt_session())
	assert_eq(cold.current_screen_id(), SkeletonScreen.MENU)
	assert_eq(cold.game_state(), committed)
	assert_eq(_slots(), slots)
	assert_false(cold.call("_mounted_rt_checkpoint_sink", "forged", {}, generation, session, battle_id, 1),
		"retired session callback cannot replace a retained pending attempt")
	assert_true(Registry.can_offer_resume(cold.game_state()))


func test_historical_v1_pending_cold_mount_keeps_the_old_scene() -> void:
	var source: Dictionary = World.new_game(27)
	assert_eq(source["world"]["tiles"].size(), 7, "this pending fixture explicitly retains legacy geography")
	assert_false(source["world"].has("topology_id"))
	source["player_tile"] = "tile.qinghe.mass_grave"
	var admitted: Dictionary = Admission.plan_start(source)
	assert_true(admitted.get("ok", false), admitted.get("diagnostic", ""))
	if not admitted.get("ok", false):
		return
	var request: Dictionary = admitted["request"]
	var rng := RngService.new(World.run_seed(source))
	rng.restore_cursors(World.decode_rng_cursors(source["world_rng_cursors"]))
	var seed: int = rng.stream("battle").next_int(0, 2147483647)
	var battle_id := "rt.battle.d01_mass_grave_000001"
	var opening: Dictionary = Admission.build_opening(source, request, battle_id, seed)
	assert_true(opening.get("ok", false), opening.get("diagnostic", ""))
	if not opening.get("ok", false):
		return
	var world: Dictionary = source.duplicate(true)
	world["world_rng_cursors"] = World.encode_rng_cursors(rng.snapshot_cursors())
	world["next_attempt_seq"] = 2
	var active: Dictionary = {
		"schema_version": World.RT_ORDINARY_ACTIVE_BATTLE_SCHEMA_VERSION,
		"battle_id": battle_id, "attempt_seq": 1, "seed": seed,
		"world_revision_hash": World.rt_battle_world_revision_hash(world),
		"setup_hash": admitted["setup_hash"],
		"checkpoint_payload": opening["checkpoint_payload"], "checkpoint_seq": 0,
		"source_admission_id": World.RT_ORDINARY_SOURCE_ADMISSION_ID,
		"frozen_cost_policy": World.rt_ordinary_frozen_cost_policy(),
		"reward_snapshot": Rewards.describe(World.RT_ORDINARY_TRIGGER_ID)["reward_snapshot"]}
	for key: String in ["context_kind", "trigger_id", "encounter_id", "participant_map",
			"player_actor_id", "mapping_version", "ruleset_id", "ruleset_version",
			"content_hash", "content_directory", "scenario_id", "setup_snapshot", "return_context"]:
		active[key] = request[key].duplicate(true) if typeof(request[key]) == TYPE_DICTIONARY else request[key]
	world["active_battle"] = active
	assert_true(World.is_valid(world))
	assert_true(SaveManager.save(TEST_DIR, world))
	var cold: SkeletonMain = _boot()
	var mounted: Dictionary = cold.call("_mount_saved_rt_sparring")
	assert_true(mounted.get("ok", false), mounted.get("diagnostic", ""))
	if not mounted.get("ok", false):
		return
	var session: RtBattleSession = mounted["session"]
	session.set_process(false)
	session.set_physics_process(false)
	assert_eq(session.scene_file_path, "res://game/battle/d01_world_encounter_session.tscn")
	assert_eq(session.state["board"]["width"], 3)
	assert_eq(session.state["board"]["height"], 6)
	var mounted_world: Dictionary = cold.game_state()
	var expected: Dictionary = world.duplicate(true)
	# Old scene may commit its first saved replay segment synchronously in _ready.
	# Recovery can advance that checkpoint but must preserve every world fact.
	expected["active_battle"]["checkpoint_payload"] = mounted_world["active_battle"]["checkpoint_payload"]
	expected["active_battle"]["checkpoint_seq"] = mounted_world["active_battle"]["checkpoint_seq"]
	assert_eq(mounted_world, expected)
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), mounted_world)


func test_source_pin_mount_refusal_keeps_pending_and_slots_intact() -> void:
	var main: SkeletonMain = _boot_source()
	if not _start(main):
		return
	var malformed: Dictionary = main.game_state().duplicate(true)
	malformed["active_battle"]["content_hash"] = "a".repeat(64)
	assert_true(World.is_valid(malformed), "structural hash pins do not establish source authority")
	assert_true(SaveManager.save(TEST_DIR, malformed))
	var slots: Dictionary = _slots()
	var cold: SkeletonMain = _boot()
	var refused: Dictionary = cold.call("_mount_saved_rt_sparring")
	assert_false(refused.get("ok", true))
	assert_null(cold.mounted_rt_session())
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), malformed)
	assert_eq(_slots(), slots, "failed mount cannot replace a pending record or allocate a fallback")


func test_terminal_failed_save_retries_same_loot_then_duplicate_conflict_and_cold_receipt() -> void:
	var main: SkeletonMain = _boot_source()
	var fixture: Dictionary = _synthetic_saved_terminal(main)
	if fixture.is_empty():
		return
	var before: Dictionary = main.game_state().duplicate(true)
	var planned: Dictionary = Settlement.plan(before)
	assert_true(planned["ok"], planned["diagnostic"])
	if not planned["ok"]:
		return
	var slots: Dictionary = _slots()
	var rng_before: Dictionary = (main.call("_get_world_rng") as RngService).snapshot_cursors()
	main.set_save_dir(_blocker())
	var failed: Dictionary = main.call("_settle_rt_ordinary_terminal", fixture["battle_id"], 1, fixture["outcome_hash"])
	assert_false(failed.get("ok", true))
	assert_push_error("存档路径已是文件")
	assert_eq(main.game_state(), before)
	assert_eq(_slots(), slots)
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), rng_before)
	main.set_save_dir(TEST_DIR)
	var settled: Dictionary = main.call("_settle_rt_ordinary_terminal", fixture["battle_id"], 1, fixture["outcome_hash"])
	assert_true(settled.get("ok", false), settled.get("diagnostic", ""))
	if not settled.get("ok", false):
		return
	assert_eq(settled["receipt"], planned["receipt"], "failed-write retry preserves exact ordered loot")
	assert_eq(main.game_state(), planned["candidate_state"])
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(),
		World.decode_rng_cursors(main.game_state()["world_rng_cursors"]), "saved post-loot cursor becomes live immediately")
	var committed_slots: Dictionary = _slots()
	var repeated: Dictionary = main.call("_settle_rt_ordinary_terminal", fixture["battle_id"], 1, fixture["outcome_hash"])
	assert_true(repeated.get("already_settled", false))
	assert_false(main.call("_settle_rt_ordinary_terminal", fixture["battle_id"], 1, "f".repeat(64)).get("ok", true))
	assert_eq(_slots(), committed_slots)
	var cold: SkeletonMain = _boot()
	cold.call("_on_world_requested")
	var cold_retry: Dictionary = cold.call("_settle_rt_ordinary_terminal", fixture["battle_id"], 1, fixture["outcome_hash"])
	assert_true(cold_retry.get("already_settled", false))
	assert_eq(cold_retry["receipt"], settled["receipt"])
	assert_eq(_slots(), committed_slots)


func test_terminal_exit_returns_to_same_tile_and_displays_committed_loot_with_close_focus() -> void:
	var warm: SkeletonMain = _boot_source()
	var fixture: Dictionary = _synthetic_saved_terminal(warm)
	if fixture.is_empty():
		return
	var cold: SkeletonMain = _boot()
	var mounted: Dictionary = cold.call("_mount_saved_rt_sparring")
	assert_true(mounted.get("ok", false), mounted.get("diagnostic", ""))
	if not mounted.get("ok", false):
		return
	var session: RtBattleSession = mounted["session"]
	session.set_process(false)
	session.set_physics_process(false)
	session.call("_request_exit")
	assert_null(cold.mounted_rt_session())
	assert_eq(cold.current_screen_id(), SkeletonScreen.WORLD)
	assert_eq(cold.game_state()["player_tile"], "tile.qinghe.mass_grave")
	assert_true(cold.game_state()["active_battle"].is_empty())
	var world: SkeletonWorldScreen = cold.current_screen() as SkeletonWorldScreen
	assert_not_null(world)
	if world == null:
		return
	var receipt: Dictionary = cold.game_state()["settlement_receipts"][fixture["battle_id"]]
	assert_eq(receipt["outcome_hash"], fixture["outcome_hash"])
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), cold.game_state())
	var overlay: Control = world.get_node("%RtSparReceiptOverlay")
	var close: Button = world.get_node("%RtSparReceiptClose")
	assert_true(overlay.visible, "the saved ordinary result is visible on World return")
	assert_eq((world.get_node("%RtSparReceiptTitle") as Label).text, "迎战获胜")
	assert_eq((world.get_node("%RtSparReceiptMeta") as Label).text, "乱葬岗 · 击倒 2 / 2")
	assert_eq((world.get_node("%RtSparReceiptHp") as Label).text, "气血  120 → 77")
	assert_eq((world.get_node("%RtSparReceiptQi") as Label).text, "内力  60 → 37")
	var sword: LtItemDef = World.load_item_defs()[SWORD]
	assert_string_contains((world.get_node("%RtSparReceiptRival") as Label).text, sword.display_name)
	assert_eq(world.get_viewport().gui_get_focus_owner(), close)
	var slots: Dictionary = _slots()
	close.pressed.emit()
	assert_false(overlay.visible)
	var focused: Control = world.get_viewport().gui_get_focus_owner()
	assert_not_null(focused, "closing the receipt restores a real World action focus")
	if focused != null:
		assert_ne(focused, close)
		assert_true(world.is_ancestor_of(focused))
	assert_true(cold.call("_settle_rt_ordinary_terminal", fixture["battle_id"], 1, fixture["outcome_hash"]).get("already_settled", false))
	assert_false(overlay.visible, "reading a receipt does not show it or grant its loot again")
	assert_eq(_slots(), slots)


func test_stale_terminal_settlement_refuses_newer_checkpoint_without_publication() -> void:
	var main: SkeletonMain = _boot_source()
	var fixture: Dictionary = _synthetic_saved_terminal(main)
	if fixture.is_empty():
		return
	var before: Dictionary = main.game_state().duplicate(true)
	var rng_before: Dictionary = (main.call("_get_world_rng") as RngService).snapshot_cursors()
	var newer: Dictionary = before.duplicate(true)
	newer["active_battle"]["checkpoint_seq"] += 1
	assert_true(SaveManager.save(TEST_DIR, newer))
	var slots: Dictionary = _slots()
	assert_false(main.call("_settle_rt_ordinary_terminal", fixture["battle_id"], 1, fixture["outcome_hash"]).get("ok", true))
	assert_push_error("latest committed state changed")
	assert_eq(main.game_state(), before)
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), rng_before)
	assert_eq(_slots(), slots)


func test_real_equip_action_then_fresh_source_attempt_preserves_old_receipt() -> void:
	var main: SkeletonMain = _boot_source()
	var fixture: Dictionary = _synthetic_saved_terminal(main)
	if fixture.is_empty():
		return
	var settled: Dictionary = main.call("_settle_rt_ordinary_terminal", fixture["battle_id"], 1, fixture["outcome_hash"])
	assert_true(settled.get("ok", false), settled.get("diagnostic", ""))
	if not settled.get("ok", false):
		return
	var receipt: Dictionary = settled["receipt"].duplicate(true)
	assert_true(int(main.game_state()["inventory"]["owned"].get(SWORD, 0)) >= 1)
	var legacy_seed: int = int(main.game_state()["next_seed"])
	main.call("_on_equip_requested", SWORD)
	assert_eq(main.game_state()["inventory"]["equipped"]["main_hand"], SWORD)
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), main.game_state())
	assert_eq(main.game_state()["player"]["stats"]["attack"], 24)
	assert_eq(main.game_state()["player"]["stats"]["speed"], 14)
	var previous_battle_cursor: String = main.game_state()["world_rng_cursors"]["battle"]
	var started: Dictionary = main.call("_begin_rt_ordinary_pending", World.RT_ORDINARY_TRIGGER_ID)
	assert_true(started.get("ok", false), started.get("diagnostic", ""))
	if not started.get("ok", false):
		return
	var active: Dictionary = started["active_battle"]
	assert_eq(active["battle_id"], "rt.battle.d01_mass_grave_000002")
	assert_eq(active["attempt_seq"], 2)
	var unit: Dictionary = active["setup_snapshot"]["scenario"]["units"][0]
	assert_eq(unit["source_low_hp_attack_profile"]["source_attack"], 32)
	assert_eq(unit["source_low_hp_attack_profile"]["source_ramp_cap"], 60)
	assert_eq(unit["source_status_ids"], ["status.beishui"])
	assert_eq(unit["stats"]["speed"], 13)
	assert_ne(main.game_state()["world_rng_cursors"]["battle"], previous_battle_cursor)
	assert_eq(main.game_state()["next_seed"], legacy_seed)
	assert_eq(main.game_state()["settlement_receipts"][fixture["battle_id"]], receipt)
	var pending: Dictionary = main.game_state().duplicate(true)
	var slots: Dictionary = _slots()
	var retry: Dictionary = main.call("_settle_rt_ordinary_terminal", fixture["battle_id"], 1, fixture["outcome_hash"])
	assert_true(retry.get("already_settled", false))
	assert_eq(retry["receipt"], receipt)
	assert_eq(main.game_state(), pending)
	assert_eq(_slots(), slots, "old terminal retry cannot grant/count or replace fresh attempt2")


func _boot() -> SkeletonMain:
	var main: SkeletonMain = MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_DIR)
	main.set_run_seed(27)
	add_child_autofree(main)
	return main


func _boot_source(sword: bool = false, attack: int = 24) -> SkeletonMain:
	# These exact source2/content/receipt2 and definition-ID equipment assertions
	# retain their historical V1 owner. Public upgrades add the hex/civil world;
	# new rich production source3 is exercised by its explicit integration cases.
	var world: Dictionary = World.new_game(27)
	var expanded: Variant = World.plan_qinghe_hex_expansion(world)
	assert_true(expanded is Dictionary)
	if not expanded is Dictionary: return null
	world = expanded["candidate_state"]
	var civil := World.plan_upgrade_civil_life(world)
	assert_true(civil["ok"], civil.get("diagnostic", ""))
	if not civil["ok"]: return null
	world = civil["candidate_state"]
	assert_true(LtInventory.is_valid(world[World.INVENTORY_KEY]))
	assert_false(world.has(World.MARTIAL_BUILD_KEY))
	assert_eq(world["world"]["tiles"].size(), 19)
	assert_eq(world["world"]["topology_id"], "hex_axial_6_v1")
	world["player_tile"] = "tile.qinghe.mass_grave"
	world["player"]["stats"]["attack"] = attack
	if sword:
		world["player"]["stats"]["hp"] = 111
		world["player"]["current_qi"] = 19
		var described: Dictionary = Rewards.describe(World.RT_ORDINARY_TRIGGER_ID)
		var report: Dictionary = LtLootSystem.roll(described["table"], RngService.new(27))
		world = Reducer.apply(world, LtLootLedger.grant(world, report))
		world = Reducer.apply(world, LtLootLedger.equip(world, described["item_defs"][SWORD], "main_hand"))
	assert_true(World.is_valid(world))
	assert_true(SaveManager.save(TEST_DIR, world))
	# The first durable image deliberately remains genuine Town2/four-life.
	# Continue owns a separate explicit roster adoption; loading and planning do not.
	assert_eq(world[World.QINGHE_TOWN_KEY]["schema_version"], World.QINGHE_CIVIL_SCHEMA_VERSION)
	assert_eq(world[World.QINGHE_TOWN_KEY]["life"]["schema_version"], 1)
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), world)
	var input_image := var_to_bytes(world)
	var slots_before_plan := _slots()
	var roster_plan := World.plan_expand_civil_roster(world, QingheTownLayout.life_geometry())
	assert_true(roster_plan.get("ok", false), roster_plan.get("diagnostic", ""))
	assert_eq(var_to_bytes(world), input_image, "roster planning cannot alter the original saved source")
	assert_eq(_slots(), slots_before_plan, "a detached plan cannot rotate the historical save")
	if not roster_plan.get("ok", false): return null
	assert_false(roster_plan.get("already_upgraded", true))
	assert_eq(roster_plan["pre_state_hash"], StateHash.of(world))
	assert_true(roster_plan.get("candidate_state") is Dictionary)
	if not roster_plan.get("candidate_state") is Dictionary: return null
	var expected: Dictionary = roster_plan["candidate_state"]
	assert_true(World.is_valid(expected))
	assert_eq(expected[World.QINGHE_TOWN_KEY]["schema_version"], World.QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION)
	assert_eq(expected[World.QINGHE_TOWN_KEY]["life"]["schema_version"], 2)
	var original_life: Dictionary = world[World.QINGHE_TOWN_KEY]["life"]
	var expected_life: Dictionary = expected[World.QINGHE_TOWN_KEY]["life"]
	assert_eq(expected_life["residents"].size(), 8)
	assert_eq(var_to_bytes(expected_life["residents"].slice(0, 4)), var_to_bytes(original_life["residents"]))
	assert_eq(var_to_bytes(expected_life["kitchen"]), var_to_bytes(original_life["kitchen"]))
	assert_eq(expected_life["minute_of_day"], original_life["minute_of_day"])
	var unchanged: Dictionary = expected.duplicate(true)
	unchanged[World.QINGHE_TOWN_KEY] = world[World.QINGHE_TOWN_KEY].duplicate(true)
	assert_eq(unchanged, world, "the complete candidate changes only the explicit Town roster child")
	assert_true(LtInventory.is_valid(expected[World.INVENTORY_KEY]))
	assert_false(expected.has(World.MARTIAL_BUILD_KEY), "roster adoption cannot replace historical InventoryV1/source2")
	var main: SkeletonMain = _boot()
	main.call("_on_world_requested")
	assert_eq(main.game_state(), expected)
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), expected)
	assert_eq(var_to_bytes(world), input_image)
	return main


func _start(main: SkeletonMain) -> bool:
	var started: Dictionary = main.call("_begin_rt_ordinary_pending", World.RT_ORDINARY_TRIGGER_ID)
	assert_true(started.get("ok", false), started.get("diagnostic", ""))
	return bool(started.get("ok", false))


func _real_segment(world: Dictionary, count: int) -> Dictionary:
	var prepared: Dictionary = Registry.prepare_pending_content(world)
	assert_true(prepared["ok"], prepared["diagnostic"])
	if not prepared["ok"]:
		return {}
	var restored: Dictionary = Codec.decode_checkpoint(world["active_battle"]["checkpoint_payload"], prepared["content"])
	assert_true(restored["ok"], restored.get("diagnostic", ""))
	if not restored["ok"]:
		return {}
	var state: Dictionary = restored["state"]
	var recording: Dictionary = Codec.begin(state)
	for index: int in count:
		var commands: Array = _draft_commands(state) if String(state["phase"]) == "draft" else []
		if index == 1:
			commands = [{"schema_version": 1, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
				"seq": state["actors"]["player"]["last_command_seq"] + 1, "request_id": "ordinary_host_auto",
				"actor_id": "player", "source": "manual", "kind": "set_mode", "payload": {"mode": "auto"}}]
		var stepped: Dictionary = Step.step(state, commands)
		assert_true(stepped["ok"], str(stepped.get("diagnostics", [])))
		if not stepped["ok"]:
			return {}
		recording = Codec.append_step(recording["transcript"], state, commands, stepped)
		assert_true(recording["ok"])
		state = stepped["state"]
	return {"state": state, "payload": _capture(state), "transcript": recording["transcript"]}


func _synthetic_saved_terminal(main: SkeletonMain) -> Dictionary:
	if not _start(main):
		return {}
	var world: Dictionary = main.game_state().duplicate(true)
	var prepared: Dictionary = Registry.prepare_pending_content(world)
	assert_true(prepared["ok"], prepared["diagnostic"])
	if not prepared["ok"]:
		return {}
	var restored: Dictionary = Codec.decode_checkpoint(world["active_battle"]["checkpoint_payload"], prepared["content"])
	assert_true(restored["ok"])
	if not restored["ok"]:
		return {}
	var battle: Dictionary = restored["state"]
	battle["combat_tick"] = 12
	if battle.has("spatial_tick"):
		battle["spatial_tick"] = 11
	battle["terminal_result"] = "player_win"
	battle["actors"]["player"]["stats"]["hp"] = 77
	battle["actors"]["player"]["stats"]["qi"] = 37
	for pair: Array in [["robber_a", 8], ["robber_b", 9]]:
		var actor: Dictionary = battle["actors"][pair[0]]
		actor["stats"]["hp"] = 0
		actor["is_downed"] = true
		actor["downed_tick"] = pair[1]
	world["active_battle"]["checkpoint_payload"] = _capture(battle)
	world["active_battle"]["checkpoint_seq"] = 1
	assert_true(World.is_valid(world))
	# Deliberate test initialization outside the host replay sink. Never describe
	# this fixture as an accepted view payload or a completed live battle.
	assert_true(SaveManager.save(TEST_DIR, world))
	main.set("_state", world.duplicate(true))
	main.set("_last_saved_state", world.duplicate(true))
	main.set("_world_rng", null)
	var projected: Dictionary = Outcome.project(world)
	assert_true(projected["ok"], projected["diagnostic"])
	if not projected["ok"]:
		return {}
	return {"battle_id": world["active_battle"]["battle_id"], "outcome_hash": projected["outcome_hash"]}


func _capture(state: Dictionary) -> String:
	var captured: Dictionary = Codec.capture_checkpoint(state)
	assert_true(captured["ok"], captured.get("diagnostic", ""))
	return Codec.encode_checkpoint(captured["checkpoint"]) if captured["ok"] else ""


func _draft_commands(state: Dictionary) -> Array:
	var commands: Array = []
	for actor_id: String in state["draft_pending_actors"]:
		var actor: Dictionary = state["actors"][actor_id]
		var offers: Array = actor["deck_state"]["candidates"]
		commands.append({"schema_version": 1, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
			"seq": actor["last_command_seq"] + 1, "request_id": "ordinary_host_draft_" + actor_id,
			"actor_id": actor_id, "source": "manual" if actor_id == "player" else "npc", "kind": "draft_commit",
			"payload": {"card_instance_ids": offers.slice(0, mini(3, offers.size()))}})
	return commands


func _blocker() -> String:
	var path: String = TEST_DIR.path_join("not_a_directory")
	var file: FileAccess = FileAccess.open(path, FileAccess.WRITE)
	assert_not_null(file)
	if file != null:
		file.store_string("ordinary host storage failure fixture")
		file.close()
	return path


func _slots() -> Dictionary:
	var result: Dictionary = {}
	for name: String in ["save.json", "save.1.json", "save.2.json"]:
		var path: String = TEST_DIR.path_join(name)
		result[name] = FileAccess.get_file_as_bytes(path) if FileAccess.file_exists(path) else PackedByteArray()
	return result


func _wipe_slots() -> void:
	# Only remove files in this explicitly named test directory. Unexpected
	# subdirectories are left intact; no recursive deletion or user-save path.
	var path: String = ProjectSettings.globalize_path(TEST_DIR)
	if not path.replace("\\", "/").ends_with("/test_main_rt_ordinary_world"):
		return
	var directory: DirAccess = DirAccess.open(path)
	if directory == null:
		return
	for name: String in directory.get_files():
		directory.remove(name)
	DirAccess.remove_absolute(path)
