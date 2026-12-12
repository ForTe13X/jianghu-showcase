extends SceneTree

## Process-level B05 crash probe. Run only with a fresh, explicit E: save dir.
## It uses Main's normal schema-3 begin, replay sink, and settlement writer.
## The Python parent forcibly terminates this process after a READY marker.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const ContentLoader := preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const SnapshotCodec := preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const BattleStep := preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Candidate := preload("res://game/battle/world_sparring_settlement_candidate.gd")
const WorldState := preload("res://labs/skeleton_lab/game_state.gd")

var _mode := ""
var _save_dir := ""
var _marker := ""


func _initialize() -> void:
	for argument: String in OS.get_cmdline_user_args():
		if argument.begins_with("--mode="):
			_mode = argument.trim_prefix("--mode=")
		elif argument.begins_with("--save-dir="):
			_save_dir = argument.trim_prefix("--save-dir=")
		elif argument.begins_with("--marker="):
			_marker = argument.trim_prefix("--marker=")
	call_deferred("_run")


func _run() -> void:
	if not _save_dir.begins_with("E:/Jianghu/") or not _marker.begins_with("E:/Jianghu/"):
		_fail("save and marker paths must be explicit E:/Jianghu paths")
		return
	if not _mode in ["before", "after", "recover_before", "recover_after",
			"mid_temp_open", "mid_temp_closed", "mid_after_rotate",
			"mid_after_publish"]:
		_fail("unknown process phase")
		return
	var main: SkeletonMain = MAIN_SCENE.instantiate() as SkeletonMain
	if main == null:
		_fail("SkeletonMain scene could not be instantiated")
		return
	main.set_save_dir(_save_dir)
	main.set_run_seed(WorldState.BASE_SEED)
	root.add_child(main)
	var result: Dictionary = _setup(main) if _mode in ["before", "after",
			"mid_temp_open", "mid_temp_closed", "mid_after_rotate",
			"mid_after_publish"] \
		else _recover(main)
	if not bool(result.get("ok", false)):
		_fail(String(result.get("diagnostic", "probe failed")))
		return
	result["phase"] = _mode
	result["source_script"] = "res://tests/process/rt_b05_crash_worker.gd"
	result["engine_pid"] = OS.get_process_id()
	if not _write_marker(result):
		_fail("could not publish process marker")
		return
	if _mode in ["before", "after"]:
		# No Godot result-view call follows the marker. The supervising process
		# verifies that this worker is still alive and terminates it abruptly.
		while true:
			await process_frame
	quit(0)


func _setup(main: SkeletonMain) -> Dictionary:
	main.call("_on_new_game_requested")
	var world: Dictionary = main.game_state()
	if world.is_empty():
		return _bad("new game did not create a world")
	(world["player"]["stats"] as Dictionary)["inner"] = 10
	(world["player"] as Dictionary)[WorldState.PLAYER_CURRENT_QI_KEY] = 10
	if not WorldState.is_valid(world) or not SaveManager.save(_save_dir, world):
		return _bad("synthetic world could not be saved")
	var request := _request(main)
	if request.is_empty():
		return _bad("synthetic two-actor request could not be built")
	var planned: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	if not bool(planned.get("ok", false)):
		return _bad("Main attempt planning failed: %s" % planned.get("diagnostic", ""))
	var started: Dictionary = main.call("_commit_rt_sparring_pending", planned)
	if not bool(started.get("ok", false)):
		return _bad("Main pending commit failed: %s" % started.get("diagnostic", ""))
	var opening := String(started["active_battle"]["checkpoint_payload"])
	var replayed := _replay_to_terminal(opening)
	if not bool(replayed.get("ok", false)):
		return replayed
	var battle_id := String(planned["battle_id"])
	var attempt_seq := int(planned["attempt_seq"])
	var sink: Callable = main.call("_rt_sparring_checkpoint_sink", battle_id)
	if not bool(sink.call(replayed["checkpoint"], replayed["segment"])):
		return _bad("Main rejected reducer-replayed terminal checkpoint")
	var pending: Dictionary = main.game_state().duplicate(true)
	var active: Dictionary = pending[WorldState.ACTIVE_BATTLE_KEY]
	if int(active["schema_version"]) != WorldState.RT_ACTIVE_BATTLE_SCHEMA_VERSION \
			or String(active["checkpoint_payload"]) != String(replayed["checkpoint"]) \
			or int(active["checkpoint_seq"]) != 1:
		return _bad("schema-3 terminal checkpoint did not persist through Main sink")
	var settlement_plan := Candidate.plan(pending)
	if not bool(settlement_plan.get("ok", false)):
		return _bad("detached terminal plan failed: %s" % settlement_plan.get("diagnostic", ""))
	var terminal: Dictionary = replayed["state"]
	var terminal_stats: Dictionary = terminal["actors"]["world_player"]["stats"]
	var report := {
		"battle_id": battle_id,
		"attempt_seq": attempt_seq,
		"replay_steps": int(replayed["steps"]),
		"terminal_result": String(terminal["terminal_result"]),
		"terminal_state_hash": StateHash.of(terminal),
		"terminal_hp": int(terminal_stats["hp"]),
		"terminal_qi": int(terminal_stats["qi"]),
		"pending_hash": StateHash.of(pending),
		"pending_checkpoint_seq": int(active["checkpoint_seq"]),
		"content_hash": String(active["content_hash"]),
		"before_battles": int(pending["battles_fought"]),
		"before_seed": int(pending["next_seed"]),
		"before_rng": pending[WorldState.RNG_CURSORS_KEY],
		"before_hp": int(pending["player"]["stats"]["hp"]),
		"before_qi": int(pending["player"][WorldState.PLAYER_CURRENT_QI_KEY]),
		"planned_candidate_hash": StateHash.of(settlement_plan["candidate_state"]),
		"planned_receipt_hash": StateHash.of(settlement_plan["receipt"]),
		"planned_outcome_hash": String(settlement_plan["outcome_hash"]),
	}
	if _mode == "before":
		report["save_hash_at_marker"] = FileAccess.get_sha256(_save_dir.path_join("save.json"))
		report["boundary"] = "terminal outcome planned; Main settlement not called"
		return _good(report)
	if _mode.begins_with("mid_"):
		report["phase"] = _mode
		report["engine_pid"] = OS.get_process_id()
		report["save_hash_at_marker"] = FileAccess.get_sha256(_save_dir.path_join("save.json"))
		report["save_slots_at_marker"] = _slot_hashes()
		report["boundary"] = "terminal planned; entering instrumented SaveManager"
		if not _write_marker(_good(report)):
			return _bad("could not publish midwrite plan before arming barrier")
		OS.set_environment("JIANGHU_B05_MIDWRITE_PHASE", _mode.trim_prefix("mid_"))
		OS.set_environment("JIANGHU_B05_MIDWRITE_MARKER", _marker + ".barrier")
	var settled: Dictionary = main.call("_settle_rt_sparring_terminal", battle_id,
		attempt_seq, String(settlement_plan["outcome_hash"]))
	if _mode.begins_with("mid_"):
		return _bad("instrumented SaveManager barrier did not hold settlement")
	if not bool(settled.get("ok", false)) or bool(settled.get("already_settled", true)):
		return _bad("Main settlement did not commit: %s" % settled.get("diagnostic", ""))
	var post: Dictionary = main.game_state()
	if post != settlement_plan["candidate_state"]:
		return _bad("Main committed state differs from independently planned candidate")
	report["settled_hash"] = StateHash.of(post)
	report["receipt_hash"] = StateHash.of(settled["receipt"])
	report["save_hash_at_marker"] = FileAccess.get_sha256(_save_dir.path_join("save.json"))
	report["boundary"] = "Main settlement returned; no result UI call"
	return _good(report)


func _request(main: SkeletonMain) -> Dictionary:
	var base: Dictionary = main.call("_rt_sparring_transaction_base")
	var loaded: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	if typeof(loaded) != TYPE_DICTIONARY:
		return {}
	var content: Dictionary = loaded
	var source: RtScenarioDef = content["scenarios"][SCENARIO_ID]
	var scenario: Dictionary = source.to_dict()
	var player: Dictionary = {}
	var rival: Dictionary = {}
	for unit: Dictionary in scenario["units"]:
		if String(unit["unit_id"]) == "hero":
			player = unit.duplicate(true)
		elif String(unit["unit_id"]) == "blade":
			rival = unit.duplicate(true)
	if player.is_empty() or rival.is_empty():
		return {}
	player["unit_id"] = "world_player"
	rival["unit_id"] = "world_rival"
	player["control_mode"] = "auto"
	rival["cell"] = [2, 3]
	(rival["stats"] as Dictionary)["hp"] = 12
	(rival["stats"] as Dictionary)["hp_max"] = 12
	var player_world: Dictionary = base["player"]
	var player_stats: Dictionary = player["stats"]
	player_stats["hp"] = int(player_world["stats"]["hp"])
	player_stats["hp_max"] = int(player_world[WorldState.PLAYER_HP_MAX_KEY])
	player_stats["qi"] = int(player_world[WorldState.PLAYER_CURRENT_QI_KEY])
	player_stats["qi_max"] = int(player_world["stats"]["inner"])
	scenario["units"] = [player, rival]
	var ruleset: RtRulesetDef = content["rulesets"][source.ruleset_id]
	return {
		"source_world_hash": StateHash.of(base),
		"encounter_id": WorldState.RT_SPARRING_ENCOUNTER_ID,
		"participant_map": {"world_player": "player", "world_rival": "npc.qinghe.rival"},
		"player_actor_id": "world_player",
		"mapping_version": 30,
		"ruleset_id": source.ruleset_id,
		"ruleset_version": ruleset.version,
		"content_hash": content["content_hash"],
		"content_directory": CONTENT_DIRECTORY,
		"scenario_id": source.id,
		"setup_snapshot": {"scenario": scenario,
			"player_loadout_id": String(player_world["loadout_id"]),
			"mapping_version": 30},
		"return_context": {"screen_id": "world",
			"tile_id": WorldState.WORLD_START_TILE},
	}


func _replay_to_terminal(opening: String) -> Dictionary:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	if typeof(content) != TYPE_DICTIONARY:
		return _bad("C01 content could not be loaded for reducer replay")
	var restored: Dictionary = SnapshotCodec.decode_checkpoint(opening, content)
	if not bool(restored.get("ok", false)):
		return _bad("factory opening could not be restored")
	var state: Dictionary = restored["state"]
	var begun: Dictionary = SnapshotCodec.begin(state)
	if not bool(begun.get("ok", false)):
		return _bad("replay transcript could not begin")
	var transcript: Dictionary = begun["transcript"]
	var steps := 0
	while (String(state.get("terminal_result", "")).is_empty() \
			or not (state.get("projectiles", []) as Array).is_empty()) and steps < 1200:
		var commands: Array = _draft_commands(state) if String(state.get("phase", "")) == "draft" else []
		var result: Dictionary = BattleStep.step(state, commands)
		if not bool(result.get("ok", false)):
			return _bad("reducer step failed at %d" % steps)
		var appended: Dictionary = SnapshotCodec.append_step(transcript, state, commands, result)
		if not bool(appended.get("ok", false)):
			return _bad("replay append failed at %d" % steps)
		transcript = appended["transcript"]
		state = result["state"]
		steps += 1
	if String(state.get("terminal_result", "")).is_empty() \
			or not (state.get("projectiles", []) as Array).is_empty():
		return _bad("reducer did not drain a terminal within 1200 steps")
	var captured: Dictionary = SnapshotCodec.capture_checkpoint(state)
	if not bool(captured.get("ok", false)):
		return _bad("reducer terminal could not be captured")
	return _good({"checkpoint": SnapshotCodec.encode_checkpoint(captured["checkpoint"]),
		"segment": transcript, "state": state, "steps": steps})


func _draft_commands(state: Dictionary) -> Array:
	var commands: Array = []
	for actor_id_value in state["draft_pending_actors"]:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var candidates: Array = actor["deck_state"]["candidates"]
		var selected: Array = candidates.slice(0, mini(3, candidates.size()))
		if String(actor["side"]) == "player":
			for candidate_value in candidates:
				var candidate_id := String(candidate_value)
				var skill_id := String(actor["deck_state"]["skill_by_instance"].get(candidate_id, ""))
				var skill: Dictionary = state["skills"].get(skill_id, {})
				if int(skill.get("qi_cost", 0)) > 0:
					selected.erase(candidate_id)
					selected.push_front(candidate_id)
					while selected.size() > 3:
						selected.pop_back()
					break
		commands.append({"schema_version": 1, "battle_id": state["battle_id"],
			"delivery_tick": int(state["combat_tick"]),
			"seq": int(actor["last_command_seq"]) + 1,
			"request_id": "process_crash_draft_%s" % actor_id,
			"actor_id": actor_id,
			"source": "npc" if String(actor["side"]) == "enemy" else "auto",
			"kind": "draft_commit", "payload": {"card_instance_ids": selected}})
	return commands


func _recover(main: SkeletonMain) -> Dictionary:
	main.call("_on_continue_requested")
	var loaded: Dictionary = main.game_state().duplicate(true)
	if not WorldState.is_valid(loaded):
		return _bad("cold Continue did not load a valid world")
	var receipts: Dictionary = loaded[WorldState.SETTLEMENT_RECEIPTS_KEY]
	var report := {"loaded_hash": StateHash.of(loaded),
		"loaded_screen": main.current_screen_id(),
		"loaded_battles": int(loaded["battles_fought"]),
		"loaded_seed": int(loaded["next_seed"]),
		"loaded_rng": loaded[WorldState.RNG_CURSORS_KEY],
		"loaded_hp": int(loaded["player"]["stats"]["hp"]),
		"loaded_qi": int(loaded["player"][WorldState.PLAYER_CURRENT_QI_KEY]),
		"loaded_receipt_count": receipts.size(),
		"loaded_active": not (loaded[WorldState.ACTIVE_BATTLE_KEY] as Dictionary).is_empty(),
		"save_hash_before_retry": FileAccess.get_sha256(_save_dir.path_join("save.json"))
			if FileAccess.file_exists(_save_dir.path_join("save.json")) else "",
		"loaded_slot_hashes": _slot_hashes()}
	var battle_id := "rt.battle.qinghe_sparring_000001"
	var attempt_seq := 1
	if _mode == "recover_before":
		if (loaded[WorldState.ACTIVE_BATTLE_KEY] as Dictionary).is_empty() \
				or not receipts.is_empty() or main.current_screen_id() != "menu":
			return _bad("cold Continue did not retain pending terminal behind Menu")
		var planned := Candidate.plan(loaded)
		if not bool(planned.get("ok", false)):
			return _bad("cold pending terminal cannot be replanned")
		var settled: Dictionary = main.call("_settle_rt_sparring_terminal", battle_id,
			attempt_seq, String(planned["outcome_hash"]))
		if not bool(settled.get("ok", false)) or bool(settled.get("already_settled", true)):
			return _bad("cold terminal could not be settled once")
		if main.game_state() != planned["candidate_state"]:
			return _bad("cold settlement differs from recomputed reducer candidate")
		report["cold_commit_hash"] = StateHash.of(main.game_state())
		report["receipt_hash"] = StateHash.of(settled["receipt"])
	else:
		if not (loaded[WorldState.ACTIVE_BATTLE_KEY] as Dictionary).is_empty() \
				or receipts.size() != 1 \
				or not main.current_screen_id() in [SkeletonScreen.TOWN, SkeletonScreen.WORLD]:
			return _bad("cold Continue did not load committed navigation and one receipt")
		report["receipt_hash"] = StateHash.of(receipts[battle_id])
	var saved_before_duplicate := _slot_bytes()
	report["save_slots_before_retry"] = _slot_hashes()
	var receipt: Dictionary = (main.game_state()[WorldState.SETTLEMENT_RECEIPTS_KEY] \
		as Dictionary).get(battle_id, {})
	var duplicate: Dictionary = main.call("_settle_rt_sparring_terminal", battle_id,
		attempt_seq, String(receipt.get("outcome_hash", "")))
	if not bool(duplicate.get("ok", false)) or not bool(duplicate.get("already_settled", false)):
		return _bad("duplicate settlement was not acknowledged as already committed")
	if _slot_bytes() != saved_before_duplicate:
		return _bad("duplicate settlement rewrote or rotated save slots")
	var post: Dictionary = main.game_state()
	if (post[WorldState.SETTLEMENT_RECEIPTS_KEY] as Dictionary).size() != 1 \
			or not (post[WorldState.ACTIVE_BATTLE_KEY] as Dictionary).is_empty():
		return _bad("post-retry ledger is not one settled receipt")
	report["post_hash"] = StateHash.of(post)
	report["post_battles"] = int(post["battles_fought"])
	report["post_seed"] = int(post["next_seed"])
	report["post_rng"] = post[WorldState.RNG_CURSORS_KEY]
	report["post_hp"] = int(post["player"]["stats"]["hp"])
	report["post_qi"] = int(post["player"][WorldState.PLAYER_CURRENT_QI_KEY])
	report["save_hash_after_retry"] = FileAccess.get_sha256(_save_dir.path_join("save.json"))
	report["save_slots_after_retry"] = _slot_hashes()
	return _good(report)


func _slot_bytes() -> Dictionary:
	var slots := {}
	for name: String in ["save.json", "save.1.json", "save.2.json", "save.tmp.json"]:
		var path := _save_dir.path_join(name)
		if FileAccess.file_exists(path):
			slots[name] = FileAccess.get_file_as_bytes(path)
	return slots


func _slot_hashes() -> Dictionary:
	var slots := {}
	for name: String in ["save.json", "save.1.json", "save.2.json", "save.tmp.json"]:
		var path := _save_dir.path_join(name)
		if FileAccess.file_exists(path):
			slots[name] = FileAccess.get_sha256(path)
	return slots


func _write_marker(value: Dictionary) -> bool:
	var temporary := _marker + ".tmp"
	var file := FileAccess.open(temporary, FileAccess.WRITE)
	if file == null:
		return false
	file.store_string(JSON.stringify(value, "\t"))
	file.flush()
	file.close()
	return DirAccess.rename_absolute(temporary, _marker) == OK


func _fail(reason: String) -> void:
	push_error("B05 process crash probe: %s" % reason)
	_write_marker({"ok": false, "phase": _mode, "diagnostic": reason})
	quit(2)


static func _good(value: Dictionary) -> Dictionary:
	value["ok"] = true
	return value


static func _bad(reason: String) -> Dictionary:
	return {"ok": false, "diagnostic": reason}
