extends GutTest
## Source reconstruction, actual reducer replay and exact settlement. Arranged
## locality is a unit fixture; native/Main travel evidence is separately captured.
const Fixture = preload("res://tests/unit/lu_qing_companion_fixture.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Source = preload("res://game/battle/lu_qing_companion_source.gd")
const Tx = preload("res://game/battle/lu_qing_companion_transaction.gd")
const Protocol = preload("res://game/battle/lu_qing_companion_battle_protocol.gd")
const Geometry = preload("res://labs/skeleton_lab/locations/mass_grave_companion_geometry.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
var _base := {}
var _pending := {}
var _prepared := {}
var _played := {}

func before_all() -> void:
	_base = Fixture.contact_world()
	assert_false(_base.is_empty(), "actual source unit construction")
	if _base.is_empty(): return
	var begun := Tx.begin(_base, "saber")
	assert_true(begun.get("ok", false), str(begun.get("diagnostic")))
	if not begun.get("ok", false): return
	_pending = begun["candidate_state"]
	_prepared = Tx.prepare(_pending)
	assert_true(_prepared.get("ok", false), str(_prepared.get("diagnostic")))

func test_real_roster_geometry_resources_and_owned_build_are_exact_without_free_lightness() -> void:
	if _pending.is_empty(): fail_test("source setup failed"); return
	var state: Dictionary = _prepared["state"]
	assert_eq(state["actors"].size(), 5)
	var before := StateHash.of(_base)
	var request := Source.plan_start(_base, "saber")
	assert_true(request["ok"])
	var setup: Dictionary = request["request"]["setup_snapshot"]
	assert_eq(setup["geometry"], Geometry.definition())
	assert_eq(setup["visit_before"]["actors"]["player"]["cell"], [8, 7])
	assert_eq(setup["visit_before"]["actors"]["lu_qing"]["cell"], [8, 8])
	assert_eq(setup["source_participant_map"], Protocol.PARTICIPANT_MAP)
	assert_eq(state["actors"]["lu_qing"]["stats"]["hp"], _base["companions"]["lu_qing"]["hp"])
	assert_eq(state["actors"]["lu_qing"]["stats"]["qi_max"], 0)
	for id: String in Protocol.ENEMY_IDS: assert_eq(state["actors"][id]["stats"]["hp_max"], Protocol.ENEMY_HP[id])
	for card: Dictionary in setup["player_deck"]["cards"]: assert_ne(card["skill_id"], "rt.skill.escort_zhuifeng_v1")
	assert_eq(StateHash.of(_base), before)

func test_admission_and_cold_restore_rebuild_frozen_source_and_refuse_mutated_lu_or_geometry() -> void:
	if _pending.is_empty(): fail_test("source setup failed"); return
	var active: Dictionary = _pending[World.ACTIVE_BATTLE_KEY]
	var changed: Dictionary = active["setup_snapshot"].duplicate(true)
	changed["companion_before"]["hp"] -= 1
	assert_false(Source.content_for_setup(_pending, changed)["ok"])
	changed = active["setup_snapshot"].duplicate(true)
	changed["geometry"]["terrain"][10] = "#................#"
	assert_false(Source.content_for_setup(_pending, changed)["ok"])
	var payload: String = active["checkpoint_payload"]
	var decoded := Codec.decode_checkpoint(payload, _prepared["content"])
	assert_true(decoded["ok"])
	assert_eq(decoded["state"], _prepared["state"])
	assert_true(Tx.prepare(_pending)["ok"])
	assert_eq(_pending["next_seed"], _base["next_seed"])

func _command(state: Dictionary, id: String, kind: String, payload: Dictionary) -> Dictionary:
	var seq: int = state["actors"][id]["last_command_seq"] + 1
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"], "seq": seq,
		"request_id": "lu_test_%s_%d" % [id, seq], "actor_id": id, "source": "manual" if id == "player" else "npc", "kind": kind, "payload": payload}

func _checkpoint(world: Dictionary, state: Dictionary, transcript: Dictionary) -> Dictionary:
	var captured := Codec.capture_checkpoint(state)
	if not captured.get("ok", false): fail_test("actual checkpoint capture"); return {}
	var plan := Tx.checkpoint(world, Codec.encode_checkpoint(captured["checkpoint"]), transcript)
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	return plan.get("candidate_state", {})

func _actual_terminal() -> Dictionary:
	if not _played.is_empty(): return _played
	if _pending.is_empty(): return {}
	var world := _pending.duplicate(true)
	var state: Dictionary = _prepared["state"].duplicate(true)
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	var segment_steps := 0
	for index in 12000:
		if Tx.terminal_drain_diagnostic(state).is_empty():
			if segment_steps > 0: world = _checkpoint(world, state, transcript)
			_played = {"world": world, "state": state, "steps": index}
			return _played
		var commands: Array[Dictionary] = []
		if state["phase"] == "draft":
			for id: String in state["draft_pending_actors"]:
				var offered: Array = state["actors"][id]["deck_state"]["candidates"]
				commands.append(_command(state, id, "draft_commit", {"card_instance_ids": offered.slice(0, mini(3, offered.size()))}))
		elif state["actors"]["player"]["control_mode"] != "auto":
			commands.append(_command(state, "player", "set_mode", {"mode": "auto"}))
		var result := Step.step(state, commands)
		if not result.get("ok", false): fail_test(str(result.get("diagnostics"))); return {}
		var recorded := Codec.append_step(transcript, state, commands, result)
		if not recorded.get("ok", false): fail_test(str(recorded.get("diagnostic"))); return {}
		transcript = recorded["transcript"]
		state = result["state"]
		segment_steps += 1
		if segment_steps >= 120:
			world = _checkpoint(world, state, transcript)
			if world.is_empty(): return {}
			transcript = Codec.begin(state)["transcript"]
			segment_steps = 0
	fail_test("actual source run did not drain within declared12000 accepted steps")
	return {}

func test_actual_replayed_terminal_settles_all_five_exact_resources_and_retry_is_read_only() -> void:
	var played := _actual_terminal()
	assert_false(played.is_empty())
	if played.is_empty(): return
	var world: Dictionary = played["world"]
	var terminal: Dictionary = played["state"]
	var projection := Tx.project_terminal(world)
	assert_true(projection.get("ok", false), str(projection.get("diagnostic")))
	if not projection.get("ok", false): return
	var settled := Tx.settle(world)
	assert_true(settled.get("ok", false), str(settled.get("diagnostic")))
	if not settled.get("ok", false): return
	var candidate: Dictionary = settled["candidate_state"]
	assert_true(World.is_valid(candidate))
	assert_true(candidate[World.ACTIVE_BATTLE_KEY].is_empty())
	assert_eq(World.player_hp(candidate), terminal["actors"]["player"]["stats"]["hp"])
	assert_eq(candidate["companions"]["lu_qing"]["hp"], terminal["actors"]["lu_qing"]["stats"]["hp"])
	assert_eq(candidate["battles_fought"], _base["battles_fought"] + 1)
	assert_eq(candidate["next_seed"], _base["next_seed"])
	assert_eq(candidate["mass_grave_companion_visit"]["actors"]["lu_qing"]["cell"], [terminal["actors"]["lu_qing"]["cell_x"], terminal["actors"]["lu_qing"]["cell_y"]])
	var receipt: Dictionary = settled["receipt"]
	var hash_before := StateHash.of(candidate)
	var retry := Tx.lookup_receipt(candidate, receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"])
	assert_true(retry.get("found", false))
	assert_eq(retry["receipt"], receipt)
	assert_eq(StateHash.of(candidate), hash_before)
	var changed := candidate.duplicate(true)
	changed[World.SETTLEMENT_RECEIPTS_KEY][receipt["battle_id"]]["receipt_payload"]["companion_after"]["hp"] = 96
	if terminal["actors"]["lu_qing"]["stats"]["hp"] != 96: assert_false(World.is_valid(changed))

func test_checkpoint_rejects_unreplayed_resource_patch_and_duplicate_has_same_candidate() -> void:
	if _pending.is_empty(): fail_test("source setup failed"); return
	var state: Dictionary = _prepared["state"].duplicate(true)
	var commands: Array[Dictionary] = []
	var result := Step.step(state, commands)
	assert_true(result["ok"])
	var transcript: Dictionary = Codec.append_step(Codec.begin(state)["transcript"], state, commands, result)["transcript"]
	var captured := Codec.capture_checkpoint(result["state"])
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	var committed := Tx.checkpoint(_pending, payload, transcript)
	assert_true(committed.get("ok", false), str(committed.get("diagnostic")))
	if not committed.get("ok", false): return
	var duplicate := Tx.checkpoint(committed["candidate_state"], payload, transcript)
	assert_true(duplicate.get("already_committed", false))
	assert_eq(duplicate["candidate_state"], committed["candidate_state"])
	var changed: Dictionary = result["state"].duplicate(true)
	changed["actors"]["lu_qing"]["stats"]["hp"] -= 1
	var forged := Codec.capture_checkpoint(changed)
	if forged.get("ok", false): assert_false(Tx.checkpoint(_pending, Codec.encode_checkpoint(forged["checkpoint"]), transcript)["ok"])
