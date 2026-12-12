extends GutTest
## AC-26: a reducer-owned released bolt survives the first terminal, reaches
## its target during terminal drain, and only that saved final state settles.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c02_group_training_v2"
const SCENARIO_ID := "rt.scenario.c02_initial_auto"
const SAVE_DIR := "user://test_rt_ac26_terminal_projectile"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")


func before_each() -> void:
	_wipe_saves()


func after_each() -> void:
	await get_tree().process_frame
	_wipe_saves()


func test_released_bolt_drains_after_first_terminal_before_main_settles() -> void:
	var content_value: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_typeof(content_value, TYPE_DICTIONARY)
	if typeof(content_value) != TYPE_DICTIONARY:
		return
	var content: Dictionary = content_value
	var main := _boot()
	main.call("_on_new_game_requested")
	var world: Dictionary = main.game_state()
	(world["player"]["stats"] as Dictionary)["inner"] = 10
	(world["player"] as Dictionary)[SkeletonGameState.PLAYER_CURRENT_QI_KEY] = 10
	assert_true(SkeletonGameState.is_valid(world))
	assert_true(SaveManager.save(SAVE_DIR, world))
	var request := _request(main, content)
	assert_false(request.is_empty())
	if request.is_empty():
		return
	var plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	assert_true(bool(plan.get("ok", false)), String(plan.get("diagnostic", "")))
	if not bool(plan.get("ok", false)):
		return
	var started: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_true(bool(started.get("ok", false)), String(started.get("diagnostic", "")))
	if not bool(started.get("ok", false)):
		return
	var opening := String(started["active_battle"]["checkpoint_payload"])
	var restored: Dictionary = SnapshotCodec.decode_checkpoint(opening, content)
	assert_true(bool(restored.get("ok", false)), String(restored.get("diagnostic", "")))
	if not bool(restored.get("ok", false)):
		return
	var state: Dictionary = restored["state"]
	assert_eq(String(state["phase"]), "draft")
	assert_eq((state["actors"] as Dictionary).size(), 2)
	var begun: Dictionary = SnapshotCodec.begin(state)
	assert_true(bool(begun.get("ok", false)), String(begun.get("diagnostic", "")))
	if not bool(begun.get("ok", false)):
		return
	var transcript: Dictionary = begun["transcript"]
	var needle := _offered_skill(state, "world_player", "rt.skill.c01_fly_needle")
	var crossbow := _offered_skill(state, "world_rival", "rt.skill.c02_crossbow_bolt")
	assert_false(needle.is_empty(), "the real C02 opening offers Fly Needle")
	assert_false(crossbow.is_empty(), "the real C02 opening offers the slow crossbow")
	if needle.is_empty() or crossbow.is_empty():
		return
	var draft_commands := [
		_command(state, "world_player", "manual", "draft_commit",
			{"card_instance_ids": [needle]}, "draft_hero"),
		_command(state, "world_rival", "npc", "draft_commit",
			{"card_instance_ids": [crossbow]}, "draft_archer"),
	]
	var advanced := _advance(state, transcript, draft_commands)
	if advanced.is_empty():
		return
	state = advanced["state"]
	transcript = advanced["transcript"]
	assert_eq(String(state["phase"]), "action")
	assert_eq(String(state["actors"]["world_player"]["deck_state"]["prepared"][0]), needle)
	assert_eq(String(state["actors"]["world_rival"]["deck_state"]["prepared"][0]), crossbow)

	var bolt_id := ""
	var release_tick := -1
	while bolt_id.is_empty() and int(state["combat_tick"]) < 90:
		advanced = _advance(state, transcript, [])
		if advanced.is_empty():
			return
		state = advanced["state"]
		transcript = advanced["transcript"]
		for event_value: Variant in advanced["events"]:
			var event: Dictionary = event_value
			if String(event.get("kind", "")) == "projectile_spawned" \
					and String(event.get("actor_id", "")) == "world_rival":
				bolt_id = String(event["projectile_id"])
				release_tick = int(event["tick"])
	assert_false(bolt_id.is_empty(), "the rival must release a real reducer projectile")
	if bolt_id.is_empty():
		return
	assert_true(_has_projectile(state, bolt_id))
	assert_eq(String(state["terminal_result"]), "")
	assert_eq(String(state["actors"]["world_rival"]["deck_state"]["skill_by_instance"][crossbow]),
		"rt.skill.c02_crossbow_bolt")
	var hp_before := int(state["actors"]["world_player"]["stats"]["hp"])
	var play := _command(state, "world_player", "manual", "play_prepared",
		{"card_instance_id": needle, "target_id": "world_rival"}, "needle_after_bolt")
	advanced = _advance(state, transcript, [play])
	if advanced.is_empty():
		return
	state = advanced["state"]
	transcript = advanced["transcript"]
	assert_eq(String(state["actors"]["world_player"]["action_card_instance_id"]), needle,
		"the player must actually start the prepared Needle action")
	var needle_hit := false
	var finished := false
	while String(state["terminal_result"]).is_empty() and int(state["combat_tick"]) < 90:
		advanced = _advance(state, transcript, [])
		if advanced.is_empty():
			return
		state = advanced["state"]
		transcript = advanced["transcript"]
		for event_value: Variant in advanced["events"]:
			var event: Dictionary = event_value
			if String(event.get("kind", "")) == "hit" \
					and String(event.get("attacker_id", "")) == "world_player" \
					and String(event.get("target_id", "")) == "world_rival":
				needle_hit = true
			if String(event.get("kind", "")) == "battle_finished" \
					and String(event.get("result", "")) == "player_win":
				finished = true
	assert_true(needle_hit, "Fly Needle must hit the one-HP rival through the reducer")
	assert_true(finished, "the reducer must produce the first terminal")
	assert_eq(String(state["terminal_result"]), "player_win")
	assert_true(bool(state["actors"]["world_rival"]["is_downed"]),
		"the real Needle hit must down the one-HP rival")
	assert_true(_has_projectile(state, bolt_id),
		"the same released crossbow bolt must remain at the first terminal")
	if String(state["terminal_result"]) != "player_win" or not _has_projectile(state, bolt_id):
		return
	var first_terminal_tick := int(state["combat_tick"])
	assert_gt(first_terminal_tick, release_tick)
	assert_eq(int(state["actors"]["world_player"]["stats"]["hp"]), hp_before)
	var first_payload := _capture(state)
	assert_false(first_payload.is_empty())
	if first_payload.is_empty():
		return
	var sink: Callable = main.call("_rt_sparring_checkpoint_sink", String(plan["battle_id"]))
	assert_true(bool(sink.call(first_payload, transcript)),
		"Main must save the replay-verified first terminal with its in-flight bolt")
	var intermediate := main.game_state().duplicate(true)
	assert_eq(String(intermediate[SkeletonGameState.ACTIVE_BATTLE_KEY]["checkpoint_payload"]),
		first_payload)
	assert_eq(int(intermediate[SkeletonGameState.ACTIVE_BATTLE_KEY]["checkpoint_seq"]), 1)
	var saved_first: Dictionary = SnapshotCodec.decode_checkpoint(first_payload, content)
	assert_true(bool(saved_first.get("ok", false)))
	if not bool(saved_first.get("ok", false)):
		return
	assert_eq(StateHash.of(saved_first["state"]), StateHash.of(state))
	assert_false(bool(WorldSparringSettlementCandidate.plan(intermediate).get("ok", true)),
		"an in-flight terminal has no settleable outcome")
	var intermediate_slots := _save_slots()
	var intermediate_rng := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	var battle_id := String(plan["battle_id"])
	var attempt_seq := int(plan["attempt_seq"])
	var unavailable_hash := "0".repeat(64)
	var premature: Dictionary = main.call("_settle_rt_sparring_terminal",
		battle_id, attempt_seq, unavailable_hash)
	assert_false(bool(premature.get("ok", true)),
		"Main must refuse settlement until released attacks drain")
	assert_eq(main.game_state(), intermediate)
	assert_true((main.game_state()[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY] as Dictionary).is_empty())
	assert_eq(_save_slots(), intermediate_slots)
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(),
		intermediate_rng)

	# Resume from the actual durable checkpoint, with a new replay segment whose
	# base matches Main's latest save rather than the original opening.
	state = saved_first["state"]
	begun = SnapshotCodec.begin(state)
	assert_true(bool(begun.get("ok", false)), String(begun.get("diagnostic", "")))
	if not bool(begun.get("ok", false)):
		return
	transcript = begun["transcript"]
	var bolt_contact := false
	var contact_tick := -1
	var bolt_hit := false
	while _has_projectile(state, bolt_id) and int(state["combat_tick"]) < 120:
		advanced = _advance(state, transcript, [])
		if advanced.is_empty():
			return
		state = advanced["state"]
		transcript = advanced["transcript"]
		assert_eq(String(state["terminal_result"]), "player_win",
			"terminal result must remain fixed during projectile drain")
		for event_value: Variant in advanced["events"]:
			var event: Dictionary = event_value
			if String(event.get("kind", "")) == "projectile_contact" \
					and String(event.get("projectile_id", "")) == bolt_id \
					and String(event.get("target_id", "")) == "world_player":
				bolt_contact = true
				contact_tick = int(event["tick"])
			if String(event.get("kind", "")) == "hit" \
					and String(event.get("source", "")) == "projectile" \
					and String(event.get("attacker_id", "")) == "world_rival" \
					and String(event.get("target_id", "")) == "world_player" \
					and String(event.get("ledger_key", "")).begins_with(bolt_id + "|"):
				bolt_hit = true
	assert_true(bolt_contact, "the exact pre-terminal bolt must contact the player")
	assert_true(bolt_hit, "the exact pre-terminal bolt must hit after first terminal")
	assert_gt(contact_tick, first_terminal_tick,
		"the same bolt must contact after the first battle_finished event")
	assert_false(_has_projectile(state, bolt_id))
	assert_true((state["projectiles"] as Array).is_empty())
	assert_lt(int(state["actors"]["world_player"]["stats"]["hp"]), hp_before)
	assert_eq(String(state["terminal_result"]), "player_win")
	if not bolt_contact or not bolt_hit or not (state["projectiles"] as Array).is_empty():
		return
	var final_payload := _capture(state)
	assert_false(final_payload.is_empty())
	assert_true(bool(sink.call(final_payload, transcript)),
		"Main must verify and save the final empty-command drain segment")
	var final_pending := main.game_state().duplicate(true)
	assert_eq(String(final_pending[SkeletonGameState.ACTIVE_BATTLE_KEY]["checkpoint_payload"]),
		final_payload)
	assert_eq(int(final_pending[SkeletonGameState.ACTIVE_BATTLE_KEY]["checkpoint_seq"]), 2)
	var saved_final: Dictionary = SnapshotCodec.decode_checkpoint(String(
		final_pending[SkeletonGameState.ACTIVE_BATTLE_KEY]["checkpoint_payload"]), content)
	assert_true(bool(saved_final.get("ok", false)))
	if not bool(saved_final.get("ok", false)):
		return
	assert_eq(saved_final["state"], state,
		"Main's final durable checkpoint must equal the reducer drain state")
	var outcome_plan := WorldSparringSettlementCandidate.plan(final_pending)
	assert_true(bool(outcome_plan.get("ok", false)),
		String(outcome_plan.get("diagnostic", "")))
	if not bool(outcome_plan.get("ok", false)):
		return
	var expected_hash := String(outcome_plan["outcome_hash"])
	var wrong_hash := ("1" if expected_hash.begins_with("0") else "0") \
		+ expected_hash.substr(1)
	var final_slots := _save_slots()
	var rejected: Dictionary = main.call("_settle_rt_sparring_terminal",
		battle_id, attempt_seq, wrong_hash)
	assert_false(bool(rejected.get("ok", true)),
		"a conflicting first outcome token cannot authorize the saved result")
	assert_eq(main.game_state(), final_pending)
	assert_eq(_save_slots(), final_slots)
	var settled: Dictionary = main.call("_settle_rt_sparring_terminal",
		battle_id, attempt_seq, expected_hash)
	assert_true(bool(settled.get("ok", false)), String(settled.get("diagnostic", "")))
	assert_false(bool(settled.get("already_settled", true)))
	if not bool(settled.get("ok", false)):
		return
	var world_after := main.game_state().duplicate(true)
	var receipt: Dictionary = settled["receipt"]
	var payload: Dictionary = receipt["receipt_payload"]
	var terminal_hp := int(state["actors"]["world_player"]["stats"]["hp"])
	var terminal_qi := int(state["actors"]["world_player"]["stats"]["qi"])
	assert_eq(int(world_after["player"]["stats"]["hp"]), terminal_hp)
	assert_eq(int(world_after["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY]), terminal_qi)
	assert_eq(int(payload["player_hp_after"]), terminal_hp)
	assert_eq(int(payload["player_qi_after"]), terminal_qi)
	assert_eq(String(payload["result"]), "player_win")
	assert_eq(String(payload["checkpoint_state_hash"]), StateHash.of(state))
	assert_eq(int(world_after["battles_fought"]), int(final_pending["battles_fought"]) + 1)
	assert_eq(int(world_after["next_seed"]), int(final_pending["next_seed"]))
	assert_eq(world_after[SkeletonGameState.RNG_CURSORS_KEY],
		final_pending[SkeletonGameState.RNG_CURSORS_KEY])
	assert_true((world_after[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary).is_empty())
	assert_eq(world_after[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY][battle_id], receipt)
	var settled_slots := _save_slots()
	var cold := _boot()
	cold.call("_on_continue_requested")
	assert_eq(cold.game_state(), world_after)
	var conflict: Dictionary = cold.call("_settle_rt_sparring_terminal",
		battle_id, attempt_seq, wrong_hash)
	assert_false(bool(conflict.get("ok", true)))
	assert_eq(cold.game_state(), world_after)
	assert_eq(_save_slots(), settled_slots,
		"cold conflicting duplicate cannot write or rotate a save slot")
	var duplicate: Dictionary = cold.call("_settle_rt_sparring_terminal",
		battle_id, attempt_seq, expected_hash)
	assert_true(bool(duplicate.get("ok", false)))
	assert_true(bool(duplicate.get("already_settled", false)))
	assert_eq(duplicate.get("receipt", {}), receipt)
	assert_eq(cold.game_state(), world_after)
	assert_eq(_save_slots(), settled_slots,
		"matching cold duplicate must acknowledge without a write")
	print("AC26 reducer trace release=%d first_terminal=%d contact=%d drain=%d HP=%d Qi=%d" % [
		release_tick, first_terminal_tick, contact_tick, int(state["combat_tick"]),
		terminal_hp, terminal_qi])


func _boot() -> SkeletonMain:
	var main: SkeletonMain = MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(SAVE_DIR)
	main.set_run_seed(SkeletonGameState.BASE_SEED)
	add_child_autofree(main)
	return main


func _request(main: SkeletonMain, content: Dictionary) -> Dictionary:
	var base: Dictionary = main.call("_rt_sparring_transaction_base")
	var source: RtScenarioDef = content["scenarios"][SCENARIO_ID]
	var scenario: Dictionary = source.to_dict()
	var player: Dictionary = {}
	var rival: Dictionary = {}
	for unit_value: Variant in scenario["units"]:
		var unit: Dictionary = unit_value
		if String(unit["unit_id"]) == "hero":
			player = unit.duplicate(true)
		elif String(unit["unit_id"]) == "archer":
			rival = unit.duplicate(true)
	if player.is_empty() or rival.is_empty():
		return {}
	player["unit_id"] = "world_player"
	player["control_mode"] = "manual"
	player["cell"] = [2, 2]
	rival["unit_id"] = "world_rival"
	rival["cell"] = [5, 2]
	(rival["stats"] as Dictionary)["hp"] = 1
	(rival["stats"] as Dictionary)["hp_max"] = 1
	var world_player: Dictionary = base["player"]
	var world_stats: Dictionary = world_player["stats"]
	var stats: Dictionary = player["stats"]
	stats["hp"] = int(world_stats["hp"])
	stats["hp_max"] = int(world_player[SkeletonGameState.PLAYER_HP_MAX_KEY])
	stats["qi"] = int(world_player[SkeletonGameState.PLAYER_CURRENT_QI_KEY])
	stats["qi_max"] = int(world_stats["inner"])
	scenario["objective"] = "defeat"
	scenario["units"] = [player, rival]
	scenario["reinforcements"] = []
	var ruleset: RtRulesetDef = content["rulesets"][source.ruleset_id]
	return {"source_world_hash": StateHash.of(base),
		"encounter_id": SkeletonGameState.RT_SPARRING_ENCOUNTER_ID,
		"participant_map": {"world_player": "player", "world_rival": "npc.qinghe.rival"},
		"player_actor_id": "world_player", "mapping_version": 30,
		"ruleset_id": source.ruleset_id, "ruleset_version": ruleset.version,
		"content_hash": content["content_hash"], "content_directory": CONTENT_DIR,
		"scenario_id": source.id,
		"setup_snapshot": {"scenario": scenario,
			"player_loadout_id": String(world_player["loadout_id"]),
			"mapping_version": 30},
		"return_context": {"screen_id": SkeletonScreen.WORLD,
			"tile_id": SkeletonGameState.WORLD_START_TILE}}


func _offered_skill(state: Dictionary, actor_id: String, skill_id: String) -> String:
	var deck_state: Dictionary = state["actors"][actor_id]["deck_state"]
	for instance_value: Variant in deck_state["candidates"]:
		var instance_id := String(instance_value)
		if String(deck_state["skill_by_instance"][instance_id]) == skill_id:
			return instance_id
	return ""


func _command(state: Dictionary, actor_id: String, source: String,
		kind: String, payload: Dictionary, request_id: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	return {"schema_version": 1, "battle_id": state["battle_id"],
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(actor["last_command_seq"]) + 1,
		"request_id": "ac26_%s" % request_id, "actor_id": actor_id,
		"source": source, "kind": kind, "payload": payload}


func _advance(state: Dictionary, transcript: Dictionary, commands: Array) -> Dictionary:
	var result: Dictionary = BattleStep.step(state, commands)
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	if not bool(result.get("ok", false)):
		return {}
	var appended: Dictionary = SnapshotCodec.append_step(transcript, state, commands, result)
	assert_true(bool(appended.get("ok", false)), String(appended.get("diagnostic", "")))
	if not bool(appended.get("ok", false)):
		return {}
	return {"state": result["state"], "transcript": appended["transcript"],
		"events": result["events"]}


func _capture(state: Dictionary) -> String:
	var captured: Dictionary = SnapshotCodec.capture_checkpoint(state)
	assert_true(bool(captured.get("ok", false)), String(captured.get("diagnostic", "")))
	return SnapshotCodec.encode_checkpoint(captured["checkpoint"]) \
		if bool(captured.get("ok", false)) else ""


func _has_projectile(state: Dictionary, projectile_id: String) -> bool:
	for encoded_value: Variant in state["projectiles"]:
		if String(encoded_value).begins_with(projectile_id + "|"):
			return true
	return false


func _save_slots() -> Dictionary:
	var slots := {}
	for name in ["save.json", "save.1.json", "save.2.json", SaveManager.TMP_NAME]:
		var path := SAVE_DIR.path_join(name)
		slots[name] = FileAccess.get_file_as_bytes(path) if FileAccess.file_exists(path) else null
	return slots


func _wipe_saves() -> void:
	var absolute := ProjectSettings.globalize_path(SAVE_DIR)
	if not DirAccess.dir_exists_absolute(absolute):
		return
	var directory := DirAccess.open(absolute)
	if directory == null:
		return
	for file_name in directory.get_files():
		directory.remove(file_name)
	DirAccess.remove_absolute(absolute)
