extends RefCounted
## Declared source-local initialization; all injury/receipt facts below are earned
## through real SourceV6 -> Step -> Codec/Tx replay -> settlement. No HP edits.
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Catalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Jobs = preload("res://labs/skeleton_lab/life/qinghe_civil_response_jobs.gd")
const Fixture = preload("res://tests/unit/lu_qing_companion_fixture.gd")
const Tx = preload("res://game/battle/local_civilian_injury_transaction.gd")
const Source = preload("res://game/battle/local_civilian_source_v6.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Action = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const A_HE := "npc.qinghe.a_he"
const LIN := "npc.qinghe.lin_wan"
const MAX_STEPS := 6000
static var _terminal_cache: Dictionary = {}


static func initial(npc_id: String = A_HE, seed: int = 91) -> Dictionary:
	var state: Dictionary = Fixture.town5(seed)
	if state.is_empty(): return _failed("original public Town fixture refused")
	var companion: Dictionary = World.plan_enable_lu_qing_companion(state, Layout.life_geometry())
	if not companion.get("ok", false): return companion
	var adopted: Dictionary = World.plan_enable_resident_injury(companion["candidate_state"], Layout.life_geometry())
	if not adopted.get("ok", false): return adopted
	state = adopted["candidate_state"]
	if not state["resident_resources"]["residents"].has(npc_id): return _failed("unsupported fixture target")
	var row: Dictionary = resident(state, npc_id)
	var address: Dictionary = _address(row)
	var source: Catalog.SourceContext = Life.compile_source(Layout.life_geometry())
	if source == null: return _failed("actual source geometry missing")
	for delta: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]:
		var candidate: Dictionary = address.duplicate(true)
		candidate["cell"] = [int(address["cell"][0]) + int(delta[0]), int(address["cell"][1]) + int(delta[1])]
		if not source.edge_valid(candidate, address): continue
		var occupied: bool = false
		for other: Dictionary in Life.present_residents(state["qinghe_town"]["life"]):
			if _address(other) == candidate: occupied = true
		if occupied: continue
		# Public source-valid initial pose, not physical journey evidence.
		var pose: Dictionary = Fixture.pose(candidate)
		var placed: Dictionary = World.plan_set_player_local_pose(state, Layout.life_geometry(), pose)
		if not placed.get("ok", false): continue
		state = placed["candidate_state"]
		var binding: Dictionary = {"schema_version": 2, "target_id": npc_id,
			"site_id": candidate["site_id"], "floor_id": candidate["floor_id"], "player_source_cell": candidate["cell"].duplicate()}
		var projected: Dictionary = Source.project_source(state, Layout.life_geometry(), binding)
		if not projected.get("ok", false): return projected
		return {"ok": true, "world": state, "binding": binding, "npc_id": npc_id, "diagnostic": ""}
	return _failed("no actual adjacent player source cell")


static func begun(npc_id: String = A_HE) -> Dictionary:
	var start: Dictionary = initial(npc_id)
	if not start.get("ok", false): return start
	var world: Dictionary = start["world"]
	var started: Dictionary = Tx.begin(world, Layout.life_geometry(), start["binding"], world["qinghe_town"]["player_local_pose"], "local")
	if not started.get("ok", false): return started
	var prepared: Dictionary = Tx.prepare(started["candidate_state"], Layout.life_geometry())
	if not prepared.get("ok", false): return prepared
	var recording: Dictionary = Codec.begin(prepared["state"])
	if not recording.get("ok", false): return recording
	return {"ok": true, "world": started["candidate_state"], "state": prepared["state"],
		"initial_world": world, "pending_world": started["candidate_state"].duplicate(true),
		"transcript": recording["transcript"], "steps": 0, "npc_id": npc_id, "diagnostic": ""}


static func terminal(npc_id: String = A_HE) -> Dictionary:
	if _terminal_cache.has(npc_id): return _terminal_cache[npc_id].duplicate(true)
	var ctx: Dictionary = begun(npc_id)
	if not ctx.get("ok", false): return ctx
	for _index: int in range(MAX_STEPS):
		var state: Dictionary = ctx["state"]
		if not String(state["terminal_result"]).is_empty() and Tx.terminal_drain_diagnostic(state).is_empty(): break
		var commands: Array = _draft(state)
		if commands.is_empty() and String(state["terminal_result"]).is_empty():
			commands = _attack_or_approach(state)
		var advanced: Dictionary = _step(ctx, commands)
		if not advanced.get("ok", false): return advanced
	var final_state: Dictionary = ctx["state"]
	if String(final_state["terminal_result"]).is_empty() or not Tx.terminal_drain_diagnostic(final_state).is_empty():
		return _failed("actual full-HP fight did not naturally reach drained terminal within its finite budget")
	var saved: Dictionary = save_checkpoint(ctx)
	if not saved.get("ok", false): return saved
	var settled: Dictionary = Tx.settle(ctx["world"], Layout.life_geometry())
	if not settled.get("ok", false): return settled
	var endpoint: Dictionary = final_state["actors"]["resident"]
	if int(endpoint["stats"]["hp"]) != 0: return _failed("actual fixture outcome did not knock down the intended full-HP resident")
	var result: Dictionary = {"ok": true, "npc_id": npc_id, "initial_world": ctx["initial_world"],
		"pending_world": ctx["pending_world"], "checkpoint_world": ctx["world"], "terminal_state": final_state,
		"settled_world": settled["candidate_state"], "receipt": settled["receipt"],
		"endpoint_hp": endpoint["stats"]["hp"], "endpoint_qi": endpoint["stats"]["qi"], "diagnostic": ""}
	_terminal_cache[npc_id] = result.duplicate(true)
	return result.duplicate(true)


static func at_recovery(npc_id: String, phase: String, progress: int = 0) -> Dictionary:
	if phase not in ["unconscious", "returning", "resting"] or progress < 0 or progress > 59:
		return _failed("unsupported recovery fixture request")
	var actual: Dictionary = terminal(npc_id)
	if not actual.get("ok", false): return actual
	var world: Dictionary = actual["settled_world"]
	if phase == "unconscious":
		return advance(world, progress)
	var woke: Dictionary = advance(world, 60)
	if not woke.get("ok", false): return woke
	world = woke["world"]
	if phase == "returning": return {"ok": true, "world": world, "diagnostic": ""} if progress == 0 else _failed("returning has no rest counter")
	for _minute: int in range(720):
		var recovery: Dictionary = world["qinghe_town"]["life"]["recoveries"].get(npc_id, {})
		if recovery.get("phase") == "resting":
			return advance(world, progress)
		var next: Dictionary = advance(world, 1)
		if not next.get("ok", false): return next
		world = next["world"]
	return _failed("actual wounded body could not reach its home within the finite source-route budget")


static func advance(world: Dictionary, minutes: int) -> Dictionary:
	var rng := RngService.new(World.run_seed(world))
	rng.restore_cursors(World.decode_rng_cursors(world[World.RNG_CURSORS_KEY]))
	# No explicit live player pose: this is canonical offscreen civil time,
	# and the old Town bookmark must not become a ghost recovery blocker.
	var plan: Dictionary = World.plan_advance_civil_time(world, minutes, Layout.life_geometry(), rng)
	if not plan.get("ok", false): return plan
	return {"ok": true, "world": plan["candidate_state"], "events": plan["events"], "diagnostic": ""}


static func resident(world: Dictionary, npc_id: String) -> Dictionary:
	for row: Dictionary in world["qinghe_town"]["life"]["residents"]:
		if row["id"] == npc_id: return row.duplicate(true)
	return {}


static func binding(world: Dictionary, npc_id: String) -> Dictionary:
	var pose: Dictionary = world["qinghe_town"]["player_local_pose"]
	var address: Dictionary = Jobs.pose_address(pose)
	return {"schema_version": 2, "target_id": npc_id, "site_id": address["site_id"],
		"floor_id": address["floor_id"], "player_source_cell": address["cell"].duplicate()}


static func save_checkpoint(ctx: Dictionary) -> Dictionary:
	var captured: Dictionary = Codec.capture_checkpoint(ctx["state"])
	if not captured.get("ok", false): return captured
	var saved: Dictionary = Tx.checkpoint(ctx["world"], Layout.life_geometry(),
		Codec.encode_checkpoint(captured["checkpoint"]), ctx["transcript"])
	if not saved.get("ok", false): return saved
	ctx["world"] = saved["candidate_state"]
	var recording: Dictionary = Codec.begin(ctx["state"])
	if not recording.get("ok", false): return recording
	ctx["transcript"] = recording["transcript"]
	ctx["steps"] = 0
	return {"ok": true, "diagnostic": ""}


static func command(state: Dictionary, kind: String, payload: Dictionary, actor: String = "player") -> Dictionary:
	var seq: int = int(state["actors"][actor]["last_command_seq"]) + 1
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"], "seq": seq,
		"request_id": "injury_unit_%s_%d" % [actor, seq], "actor_id": actor,
		"source": "manual" if actor == "player" else "npc", "kind": kind, "payload": payload}


static func _draft(state: Dictionary) -> Array:
	var commands: Array = []
	for id: String in state["draft_pending_actors"]:
		commands.append(command(state, "draft_commit", {"card_instance_ids": state["actors"][id]["deck_state"]["candidates"].slice(0, 3 if id == "player" else 1)}, id))
	return commands


static func _attack_or_approach(state: Dictionary) -> Array:
	var actor: Dictionary = state["actors"]["player"]
	var target: Dictionary = state["actors"]["resident"]
	if actor["is_downed"] or actor["is_moving"] or actor["action_phase"] != "idle" or target["is_downed"]: return []
	var prepared: Array = actor["deck_state"]["prepared"]
	if not prepared.is_empty():
		var play: Dictionary = command(state, "play_prepared", {"card_instance_id": prepared[0], "target_id": "resident"})
		var preview: Dictionary = Deck.start_prepared_deltas(state, "player", prepared[0], "resident", play["request_id"])
		if preview.get("ok", false): return [play]
	var basic: Dictionary = command(state, "basic_attack", {"target_id": "resident"})
	if not Action.start_basic_attack_deltas(state, "player", "resident", basic["request_id"])["deltas"].is_empty(): return [basic]
	var from: Array = [actor["cell_x"], actor["cell_y"]]
	var target_cell: Array = [target["cell_x"], target["cell_y"]]
	if Grid.is_cardinal_neighbor(from, target_cell): return []
	var goals: Array = []
	for delta: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]: goals.append([int(target_cell[0]) + int(delta[0]), int(target_cell[1]) + int(delta[1])])
	var occupied: Array = []
	for id: String in state["actors"]:
		if id == "player": continue
		var other: Dictionary = state["actors"][id]
		if not other.get("is_escaped", false): occupied.append(Grid.occupancy_entry([other["cell_x"], other["cell_y"]], id))
	var route: Dictionary = Grid.best_path(state["board"], from, goals, occupied, state["move_reservations"])
	if route.is_empty() or route["path"].size() < 2: return []
	return [command(state, "move", {"cell": route["path"][1]})]


static func _step(ctx: Dictionary, commands: Array) -> Dictionary:
	var before: Dictionary = ctx["state"]
	var stepped: Dictionary = Step.step(before, commands)
	if not stepped.get("ok", false): return _failed("actual Step rejected: " + str(stepped.get("diagnostics")))
	var appended: Dictionary = Codec.append_step(ctx["transcript"], before, commands, stepped)
	if not appended.get("ok", false): return appended
	ctx["transcript"] = appended["transcript"]
	ctx["state"] = stepped["state"]
	ctx["steps"] += 1
	var offense: bool = false
	for event: Dictionary in stepped["events"]:
		if event.get("kind") == "civil_offense_recorded": offense = true
	if offense or int(ctx["steps"]) >= 100: return save_checkpoint(ctx)
	return {"ok": true, "diagnostic": ""}


static func _address(row: Dictionary) -> Dictionary:
	return {"site_id": row["site_id"], "floor_id": row["floor_id"], "cell": row["cell"].duplicate()}


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "diagnostic": diagnostic}
