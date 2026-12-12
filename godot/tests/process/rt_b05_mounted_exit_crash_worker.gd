extends "res://tests/process/rt_b05_crash_worker.gd"

## Process probe for Main's mounted pending-session Exit. The inherited helper
## creates a synthetic C01 two-actor, schema-3 terminal through Main's factory
## and replay sink. Only this worker mounts the public RT scene and uses Exit.


func _run() -> void:
	if not _save_dir.begins_with("E:/Jianghu/") or not _marker.begins_with("E:/Jianghu/"):
		_fail("save and marker paths must be explicit E:/Jianghu paths")
		return
	if not _mode in ["mounted_before", "mounted_after", "recover_mounted_before",
			"recover_mounted_after"]:
		_fail("unknown mounted Exit phase")
		return
	var main: SkeletonMain = MAIN_SCENE.instantiate() as SkeletonMain
	if main == null:
		_fail("SkeletonMain scene could not be instantiated")
		return
	main.set_save_dir(_save_dir)
	main.set_run_seed(WorldState.BASE_SEED)
	root.add_child(main)
	var result: Dictionary = _prepare_mounted(main) if _mode.begins_with("mounted_") \
		else _recover_mounted(main)
	if not bool(result.get("ok", false)):
		_fail(String(result.get("diagnostic", "mounted Exit probe failed")))
		return
	result["phase"] = _mode
	result["source_script"] = "res://tests/process/rt_b05_mounted_exit_crash_worker.gd"
	result["engine_pid"] = OS.get_process_id()
	if not _write_marker(result):
		_fail("could not publish mounted Exit marker")
		return
	if _mode.begins_with("mounted_"):
		while true:
			await process_frame
	quit(0)


func _prepare_mounted(main: SkeletonMain) -> Dictionary:
	# The inherited setup stops at a saved, reducer-replayed terminal. Its
	# `_mode == before` branch is deliberately selected before mounting.
	var requested_mode := _mode
	_mode = "before"
	var setup: Dictionary = _setup(main)
	_mode = requested_mode
	if not bool(setup.get("ok", false)):
		return setup
	main.call("_open_menu")
	var mounted: Dictionary = main.call("_mount_saved_rt_sparring")
	if not bool(mounted.get("ok", false)):
		return _bad("Main could not mount pending RT session: %s" % mounted.get("diagnostic", ""))
	var session: RtBattleSession = mounted["session"]
	session.set_physics_process(false)
	if main.current_screen_id() != SkeletonMain.RT_PENDING_SCREEN_ID \
			or not _drained_session(session):
		return _bad("mounted public session did not restore a drained terminal")
	var pending: Dictionary = main.game_state().duplicate(true)
	var plan: Dictionary = Candidate.plan(pending)
	if not bool(plan.get("ok", false)):
		return _bad("mounted terminal cannot be projected: %s" % plan.get("diagnostic", ""))
	var active: Dictionary = pending[WorldState.ACTIVE_BATTLE_KEY]
	var terminal: Dictionary = session.state
	var terminal_stats: Dictionary = terminal["actors"]["world_player"]["stats"]
	var report := {
		"battle_id": String(active["battle_id"]),
		"attempt_seq": int(active["attempt_seq"]),
		"replay_steps": int(setup["replay_steps"]),
		"mounted_screen": main.current_screen_id(),
		"pending_hash": StateHash.of(pending),
		"pending_checkpoint_seq": int(active["checkpoint_seq"]),
		"pending_slots": _slot_hashes(),
		"terminal_state_hash": StateHash.of(terminal),
		"terminal_hp": int(terminal_stats["hp"]),
		"terminal_qi": int(terminal_stats["qi"]),
		"before_battles": int(pending["battles_fought"]),
		"before_seed": int(pending["next_seed"]),
		"before_rng": pending[WorldState.RNG_CURSORS_KEY],
		"before_hp": int(pending["player"]["stats"]["hp"]),
		"before_qi": int(pending["player"][WorldState.PLAYER_CURRENT_QI_KEY]),
		"planned_candidate_hash": StateHash.of(plan["candidate_state"]),
		"planned_receipt_hash": StateHash.of(plan["receipt"]),
		"planned_outcome_hash": String(plan["outcome_hash"]),
	}
	if requested_mode == "mounted_before":
		report["boundary"] = "public session mounted; Exit has not been pressed"
		return _good(report)
	session.call("_request_exit")
	if main.current_screen_id() != SkeletonScreen.WORLD \
			or main.mounted_rt_session() != null:
		return _bad("mounted Exit did not settle and return to World")
	var settled: Dictionary = main.game_state()
	var receipt: Dictionary = settled[WorldState.SETTLEMENT_RECEIPTS_KEY].get(
		String(active["battle_id"]), {})
	if StateHash.of(settled) != String(report["planned_candidate_hash"]) \
			or StateHash.of(receipt) != String(report["planned_receipt_hash"]) \
			or not _receipt_visible(main):
		return _bad("mounted Exit did not present the exact committed receipt")
	report["settled_hash"] = StateHash.of(settled)
	report["receipt_hash"] = StateHash.of(receipt)
	report["receipt_visible_before_kill"] = true
	report["settled_slots"] = _slot_hashes()
	report["boundary"] = "public Exit returned to World; engine still alive"
	return _good(report)


func _recover_mounted(main: SkeletonMain) -> Dictionary:
	main.call("_on_continue_requested")
	var loaded: Dictionary = main.game_state().duplicate(true)
	if not WorldState.is_valid(loaded):
		return _bad("cold Continue did not load a valid world")
	var battle_id := "rt.battle.qinghe_sparring_000001"
	var report := {
		"loaded_hash": StateHash.of(loaded),
		"loaded_screen": main.current_screen_id(),
		"loaded_active": not (loaded[WorldState.ACTIVE_BATTLE_KEY] as Dictionary).is_empty(),
		"loaded_receipt_count": (loaded[WorldState.SETTLEMENT_RECEIPTS_KEY] as Dictionary).size(),
		"loaded_battles": int(loaded["battles_fought"]),
		"loaded_seed": int(loaded["next_seed"]),
		"loaded_rng": loaded[WorldState.RNG_CURSORS_KEY],
		"loaded_hp": int(loaded["player"]["stats"]["hp"]),
		"loaded_qi": int(loaded["player"][WorldState.PLAYER_CURRENT_QI_KEY]),
		"loaded_slots": _slot_hashes(),
	}
	if _mode == "recover_mounted_before":
		if main.current_screen_id() != SkeletonScreen.MENU \
				or (loaded[WorldState.ACTIVE_BATTLE_KEY] as Dictionary).is_empty() \
				or not (loaded[WorldState.SETTLEMENT_RECEIPTS_KEY] as Dictionary).is_empty():
			return _bad("cold Continue lost the pending terminal or escaped Menu hold")
		var plan: Dictionary = Candidate.plan(loaded)
		if not bool(plan.get("ok", false)):
			return _bad("cold terminal cannot be replanned")
		var mounted: Dictionary = main.call("_mount_saved_rt_sparring")
		if not bool(mounted.get("ok", false)):
			return _bad("cold Main could not remount terminal: %s" % mounted.get("diagnostic", ""))
		var session: RtBattleSession = mounted["session"]
		session.set_physics_process(false)
		if main.current_screen_id() != SkeletonMain.RT_PENDING_SCREEN_ID \
				or not _drained_session(session):
			return _bad("cold public session did not restore the saved terminal")
		report["cold_mounted"] = true
		report["cold_mounted_slots"] = _slot_hashes()
		session.call("_request_exit")
		if main.current_screen_id() != SkeletonScreen.WORLD \
				or main.mounted_rt_session() != null or not _receipt_visible(main):
			return _bad("cold mounted Exit did not settle and show the receipt")
		report["receipt_visible_after_recovery"] = true
		report["cold_planned_hash"] = StateHash.of(plan["candidate_state"])
		report["cold_planned_receipt_hash"] = StateHash.of(plan["receipt"])
	else:
		if not (loaded[WorldState.ACTIVE_BATTLE_KEY] as Dictionary).is_empty() \
				or (loaded[WorldState.SETTLEMENT_RECEIPTS_KEY] as Dictionary).size() != 1 \
				or not main.current_screen_id() in [SkeletonScreen.TOWN, SkeletonScreen.WORLD]:
			return _bad("cold Continue did not load the committed receipt")
	var before_duplicate := _slot_bytes()
	var post: Dictionary = main.game_state()
	var receipt: Dictionary = post[WorldState.SETTLEMENT_RECEIPTS_KEY].get(battle_id, {})
	if receipt.is_empty():
		return _bad("cold world has no matching receipt")
	var duplicate: Dictionary = main.call("_settle_rt_sparring_terminal", battle_id,
		int(receipt["attempt_seq"]), String(receipt["outcome_hash"]))
	if not bool(duplicate.get("ok", false)) or not bool(duplicate.get("already_settled", false)) \
			or _slot_bytes() != before_duplicate:
		return _bad("duplicate settlement was not a locked no-write acknowledgement")
	report["post_hash"] = StateHash.of(post)
	report["post_battles"] = int(post["battles_fought"])
	report["post_seed"] = int(post["next_seed"])
	report["post_rng"] = post[WorldState.RNG_CURSORS_KEY]
	report["post_hp"] = int(post["player"]["stats"]["hp"])
	report["post_qi"] = int(post["player"][WorldState.PLAYER_CURRENT_QI_KEY])
	report["receipt_hash"] = StateHash.of(receipt)
	report["post_slots"] = _slot_hashes()
	return _good(report)


static func _drained_session(session: RtBattleSession) -> bool:
	return not String(session.state.get("terminal_result", "")).is_empty() \
		and (session.state.get("projectiles", []) as Array).is_empty()


static func _receipt_visible(main: SkeletonMain) -> bool:
	var world := main.current_screen()
	if world == null:
		return false
	var overlay := world.get_node_or_null("%RtSparReceiptOverlay") as Control
	return overlay != null and overlay.visible
