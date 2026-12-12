class_name JianghuLocalCivilianBattleTransaction
extends RefCounted
## Detached planners. Only Main saves/adopts these complete reducer candidates.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Protocol = preload("res://game/battle/local_civilian_battle_protocol.gd")
const Source = preload("res://game/battle/local_civilian_source_v1.gd")
const ProfessionProtocol = preload("res://game/battle/local_civilian_battle_protocol_v2.gd")
const ProfessionSource = preload("res://game/battle/local_civilian_source_v2.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const Event = preload("res://labs/crime_law_lab/crime_event.gd")
const Ledger = preload("res://labs/crime_law_lab/crime_ledger.gd")


## Historical explicit V1 admission remains available to compatibility consumers.
static func begin(world: Dictionary, geometry: Dictionary, binding: Dictionary,
		return_context: Dictionary) -> Dictionary:
	return _begin(world, geometry, binding, return_context, Protocol.ACTIVE_SCHEMA_VERSION)


## Fresh production entry explicitly selects the new profession source.
static func begin_profession(world: Dictionary, geometry: Dictionary, binding: Dictionary,
		return_context: Dictionary) -> Dictionary:
	return _begin(world, geometry, binding, return_context, ProfessionProtocol.ACTIVE_SCHEMA_VERSION)


static func _descriptor(active_schema: int) -> Dictionary:
	match active_schema:
		Protocol.ACTIVE_SCHEMA_VERSION:
			return {"protocol": Protocol, "source": Source, "battle_prefix": "rt.battle.local_civilian_"}
		ProfessionProtocol.ACTIVE_SCHEMA_VERSION:
			return {"protocol": ProfessionProtocol, "source": ProfessionSource, "battle_prefix": "rt.battle.local_civilian_v2_"}
	return {}


static func _begin(world: Dictionary, geometry: Dictionary, binding: Dictionary,
		return_context: Dictionary, active_schema: int) -> Dictionary:
	var selected := _descriptor(active_schema)
	if selected.is_empty(): return _failed("unsupported local civilian admission version")
	var protocol: GDScript = selected["protocol"]
	var source: GDScript = selected["source"]
	if not World.is_valid(world) or not world[World.ACTIVE_BATTLE_KEY].is_empty() \
			or not World.can_act(world) or World.is_run_terminal(world):
		return _failed("civilian admission needs an actionable nonpending world")
	if not protocol.return_context_diagnostic(return_context).is_empty():
		return _failed("civilian return bookmark is invalid")
	if not _bookmark_matches_binding(return_context, binding):
		return _failed("civilian return bookmark and actual start cell differ")
	var projected: Dictionary = source.project_source(world, geometry, binding)
	if not projected.get("ok", false): return projected
	var seq: int = world[World.NEXT_ATTEMPT_SEQ_KEY]
	if seq >= World.INT64_MAX: return _failed("civilian attempt sequence cannot advance")
	var rng := RngService.new(World.run_seed(world))
	rng.restore_cursors(World.decode_rng_cursors(world.get(World.RNG_CURSORS_KEY, {})))
	var seed: int = (rng.stream("battle") as RngStream).next_int(0, 2147483647)
	var cursors := World.encode_rng_cursors(rng.snapshot_cursors())
	var battle_id := String(selected["battle_prefix"]) + ("%06d" % seq)
	var opening: Dictionary = source.build_opening(world, geometry, binding,
		projected["setup_snapshot"], battle_id, seed)
	if not opening.get("ok", false): return opening
	var origin := world.duplicate(true)
	origin[World.RNG_CURSORS_KEY] = cursors.duplicate(true)
	var origin_hash := World.rt_battle_world_revision_hash(origin)
	var active := {"schema_version": protocol.ACTIVE_SCHEMA_VERSION,
		"battle_id": battle_id, "attempt_seq": seq, "seed": seed,
		"context_kind": protocol.CONTEXT_KIND, "encounter_id": source.ENCOUNTER_ID,
		"source_admission_id": source.SOURCE_ADMISSION_ID,
		"participant_map": projected["setup_snapshot"]["participant_map"].duplicate(true), "player_actor_id": "player",
		"world_revision_hash": origin_hash, "source_origin_world_revision_hash": origin_hash,
		"mapping_version": source.MAPPING_VERSION, "setup_hash": opening["setup_hash"],
		"ruleset_id": source.RULESET_ID, "ruleset_version": 1,
		"content_hash": projected["content"]["content_hash"], "content_directory": source.CONTENT_DIRECTORY,
		"scenario_id": source.SCENARIO_ID, "setup_snapshot": projected["setup_snapshot"].duplicate(true),
		"checkpoint_payload": opening["checkpoint_payload"], "checkpoint_seq": 0,
		"return_context": return_context.duplicate(true), "frozen_cost_policy": protocol.frozen_cost_policy(),
		"origin_law_baseline": {"wanted_before": world["wanted"].duplicate(true),
			"tile_id": world["player_tile"], "tile_state_before": world["world"]["tiles"][world["player_tile"]].duplicate(true)},
		"first_assault_commit": {}, "last_checkpoint_commit": {}}
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(world,
		[_delta(World.NEXT_ATTEMPT_SEQ_KEY, "add", 1)], [
			_transition(World.ACTIVE_BATTLE_KEY, {}, active),
			_transition(World.RNG_CURSORS_KEY, world.get(World.RNG_CURSORS_KEY), cursors)])
	return _candidate(world, candidate)


## Rebuild source facts, independently replay the saved first attack proof and
## reproduce exactly the one authorized law transition before trusting recovery.
static func prepare(world: Dictionary, geometry: Dictionary) -> Dictionary:
	if not World.is_valid(world): return _failed("civilian pending world is invalid")
	var a: Dictionary = world[World.ACTIVE_BATTLE_KEY]
	var selected := _descriptor(int(a.get("schema_version", 0)))
	if a.is_empty() or selected.is_empty():
		return _failed("no civilian attempt is pending")
	var protocol: GDScript = selected["protocol"]
	var source: GDScript = selected["source"]
	var restored_origin: Dictionary = World.local_civilian_origin_world(world)
	if not restored_origin.get("ok", false): return restored_origin
	if not protocol.active_diagnostic(a, world[World.NEXT_ATTEMPT_SEQ_KEY], World.rt_battle_world_revision_hash(world)).is_empty():
		return _failed("civilian closed source/protocol identity differs")
	var origin: Dictionary = restored_origin["origin_world"]
	var setup: Dictionary = a["setup_snapshot"]
	if not _bookmark_matches_binding(a["return_context"], setup.get("scene_binding", {})):
		return _failed("civilian saved bookmark and source binding differ")
	var content_result: Dictionary = source.content_for_setup(origin, geometry, setup["scene_binding"], setup)
	if not content_result.get("ok", false): return content_result
	var content: Dictionary = content_result["content"]
	if content["content_hash"] != a["content_hash"]: return _failed("civilian content pin changed")
	var decoded := Codec.decode_checkpoint(a["checkpoint_payload"], content)
	if not decoded.get("ok", false) or not _pins(decoded["state"], a):
		return _failed("civilian saved checkpoint does not match source pins")
	var state: Dictionary = decoded["state"]
	if int(a["checkpoint_seq"]) == 0:
		var opening: Dictionary = source.build_opening(origin, geometry, setup["scene_binding"], setup,
			String(a["battle_id"]), int(a["seed"]))
		if not opening.get("ok", false) or opening["state"] != state \
				or opening["checkpoint_payload"] != a["checkpoint_payload"]:
			return _failed("civilian opening differs from its source factory")
	if not a["last_checkpoint_commit"].is_empty() \
			and a["last_checkpoint_commit"]["verified_state_hash"] != StateHash.of(state):
		return _failed("civilian checkpoint differs from its verified saved state hash")
	var first: Dictionary = a["first_assault_commit"]
	var expected := origin.duplicate(true)
	if not first.is_empty():
		var proof: Dictionary = first["accepted_attack_proof"]
		var verified := _submission(proof["base_checkpoint_payload"], proof["proposed_checkpoint_payload"],
			content, proof["replay_segment"], a)
		if not verified.get("ok", false): return verified
		var found := _first_attack(proof["replay_segment"])
		if found.is_empty() or found["step_index"] != proof["step_index"] \
				or found["event_index"] != proof["event_index"] or found["event"] != proof["event"]:
			return _failed("civilian crime proof is not the earliest accepted offensive start")
		if found["step_index"] != proof["replay_segment"]["steps"].size() - 1:
			return _failed("civilian first offense proof crossed its immediate save barrier")
		if int(verified["state"]["actors"]["resident"]["retaliation_started_tick"]) != int(found["event"]["start_tick"]) \
				or int(state["actors"]["resident"]["retaliation_started_tick"]) != int(found["event"]["start_tick"]) \
				or int(state["combat_tick"]) < int(verified["state"]["combat_tick"]):
			return _failed("civilian saved hostility differs from its verified first start")
		var before := Codec.decode_checkpoint(proof["base_checkpoint_payload"], content)
		if not before.get("ok", false) or int(before["state"]["actors"]["resident"]["retaliation_started_tick"]) != -1:
			return _failed("civilian first attack proof already begins hostile")
		var event := _crime_event(origin)
		if event == null or event.to_dict() != first["crime_event"]:
			return _failed("civilian crime instance/source differs")
		var deltas: Variant = Ledger.commit(origin, event, World.load_crime_defs())
		if not deltas is Array: return _failed("civilian law source refused the assault")
		var applied: Variant = Reducer.apply(origin, deltas)
		if not applied is Dictionary: return _failed("civilian law reducer refused")
		expected = applied
		if first["world_revision_before"] != a["source_origin_world_revision_hash"] \
				or first["world_revision_after"] != World.rt_battle_world_revision_hash(expected):
			return _failed("civilian first assault world proof differs")
	if World.rt_battle_world_revision_hash(expected) != World.rt_battle_world_revision_hash(world):
		return _failed("civilian owned world contains an unauthorized mutation")
	if (int(state["actors"]["resident"]["retaliation_started_tick"]) >= 0) != (not first.is_empty()):
		return _failed("civilian hostility and durable assault disagree")
	return {"ok": true, "origin_world": origin, "content": content, "state": state, "diagnostic": ""}


static func checkpoint(world: Dictionary, geometry: Dictionary, payload: String, segment: Variant) -> Dictionary:
	var prepared := prepare(world, geometry)
	if not prepared.get("ok", false): return prepared
	var a: Dictionary = world[World.ACTIVE_BATTLE_KEY]
	var protocol: GDScript = _descriptor(int(a["schema_version"]))["protocol"]
	if not segment is Dictionary: return _failed("civilian replay segment is not data")
	var replay: Dictionary = segment.duplicate(true)
	var commit: Dictionary = a["last_checkpoint_commit"]
	# A successful-save/failed-ack retry must match the entire original submission.
	if payload == a["checkpoint_payload"] and not commit.is_empty() \
			and commit["proposed_checkpoint_hash"] == payload.sha256_text() \
			and commit["segment_hash"] == StateHash.of(replay):
		return {"ok": true, "already_committed": true, "pre_state_hash": StateHash.of(world),
			"candidate_state": world.duplicate(true), "diagnostic": ""}
	var verified := _submission(a["checkpoint_payload"], payload, prepared["content"], replay, a)
	if not verified.get("ok", false): return verified
	if int(a["checkpoint_seq"]) == World.INT64_MAX: return _failed("civilian checkpoint sequence overflow")
	var state: Dictionary = verified["state"]
	var deltas: Array = []
	var first: Dictionary = a["first_assault_commit"].duplicate(true)
	var found := _first_attack(replay)
	if first.is_empty() and not found.is_empty():
		if found["step_index"] != replay["steps"].size() - 1:
			return _failed("civilian first offense must be checkpointed before another step")
		var event := _crime_event(world)
		if event == null: return _failed("civilian crime instance cannot advance")
		var crime_deltas: Variant = Ledger.commit(world, event, World.load_crime_defs())
		if not crime_deltas is Array: return _failed("civilian assault source refused")
		deltas.append_array(crime_deltas)
		var law_world: Variant = Reducer.apply(world, deltas)
		if not law_world is Dictionary: return _failed("civilian assault reducer refused")
		first = {"schema_version": 1, "crime_event": event.to_dict(), "witness_rule": protocol.WITNESS_RULE,
			"witness_npc_ids": [a["participant_map"]["resident"]], "world_revision_before": a["source_origin_world_revision_hash"],
			"world_revision_after": World.rt_battle_world_revision_hash(law_world),
			"accepted_attack_proof": {"base_checkpoint_payload": a["checkpoint_payload"],
				"proposed_checkpoint_payload": payload, "replay_segment": replay.duplicate(true),
				"segment_hash": StateHash.of(replay), "step_index": found["step_index"],
				"event_index": found["event_index"], "event": found["event"].duplicate(true)}}
	if (int(state["actors"]["resident"]["retaliation_started_tick"]) >= 0) != (not first.is_empty()):
		return _failed("civilian checkpoint hostility has no verified assault")
	var next := a.duplicate(true)
	next["checkpoint_payload"] = payload
	next["checkpoint_seq"] += 1
	next["first_assault_commit"] = first
	var owned: Variant = Reducer.apply(world, deltas)
	if not owned is Dictionary: return _failed("civilian checkpoint law candidate is invalid")
	next["world_revision_hash"] = World.rt_battle_world_revision_hash(owned)
	next["last_checkpoint_commit"] = {"schema_version": 1,
		"base_checkpoint_hash": String(a["checkpoint_payload"]).sha256_text(),
		"proposed_checkpoint_hash": payload.sha256_text(), "segment_hash": StateHash.of(replay),
		"verified_state_hash": StateHash.of(state), "first_assault_hash": StateHash.of(first)}
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(world, deltas,
		[_transition(World.ACTIVE_BATTLE_KEY, a, next)])
	return _candidate(world, candidate)


static func settle(world: Dictionary, geometry: Dictionary, withdrawal := false) -> Dictionary:
	var prepared := prepare(world, geometry)
	if not prepared.get("ok", false): return prepared
	var a: Dictionary = world[World.ACTIVE_BATTLE_KEY]
	var selected := _descriptor(int(a["schema_version"]))
	var protocol: GDScript = selected["protocol"]
	var source: GDScript = selected["source"]
	var state: Dictionary = prepared["state"]
	var result: String = state["terminal_result"]
	if withdrawal:
		if not result.is_empty() or not a["first_assault_commit"].is_empty():
			return _failed("only an unassaulted nonterminal attempt can withdraw")
		result = "withdrawal"
	elif result.is_empty() or not state["projectiles"].is_empty():
		return _failed("civilian settlement requires the saved drained terminal")
	var hero: Dictionary = state["actors"]["player"]
	var resident: Dictionary = state["actors"]["resident"]
	var player: Dictionary = world["player"]
	var hero_stats: Dictionary = hero["stats"]
	var resident_stats: Dictionary = resident["stats"]
	var hp: int = hero_stats["hp"]
	var qi: int = hero_stats["qi"]
	var hp_cap: int = player[World.PLAYER_HP_MAX_KEY]
	if hero_stats["hp_max"] != hp_cap or hero_stats["qi_max"] != player["stats"]["inner"]:
		return _failed("civilian terminal caps differ from actual source")
	if int(hero["downed_tick"]) >= 0:
		hp_cap -= World.collapse_bruise(maxi(int(player["stats"]["hp"]) - hp, 0), hp_cap)
	if hp < 0 or hp > hp_cap or qi < 0 or qi > int(hero_stats["qi_max"]):
		return _failed("civilian terminal resources exceed source caps")
	var count: int = 0 if a["first_assault_commit"].is_empty() else 1
	if count == 1 and int(world["battles_fought"]) >= World.INT64_MAX:
		return _failed("civilian battle count cannot advance")
	var pins := {}
	for key: String in protocol.SOURCE_PIN_KEYS: pins[key] = a[key]
	var returned := _terminal_return(a, hero, result)
	if not returned.get("ok", false): return returned
	var payload := {"schema_version": 1, "context_kind": protocol.CONTEXT_KIND,
		"source_admission_id": source.SOURCE_ADMISSION_ID, "participant_map": a["participant_map"].duplicate(true),
		"result": result, "combat_tick": state["combat_tick"], "combat_tick_limit": state["combat_tick_limit"],
		"checkpoint_state_hash": StateHash.of(state), "source_pins": pins,
		"player": {"hp_before": player["stats"]["hp"], "hp_after": hp,
			"hp_max_before": player[World.PLAYER_HP_MAX_KEY], "hp_max_after": hp_cap,
			"qi_before": player[World.PLAYER_CURRENT_QI_KEY], "qi_after": qi,
			"qi_max": hero_stats["qi_max"], "downed_tick": hero["downed_tick"]},
		"resident": {"id": "resident", "character_id": a["participant_map"]["resident"], "hp": resident_stats["hp"],
			"hp_max": resident_stats["hp_max"], "qi": resident_stats["qi"], "qi_max": resident_stats["qi_max"],
			"downed_tick": resident["downed_tick"]}, "first_assault_commit": a["first_assault_commit"].duplicate(true),
		"battles_fought_before": world["battles_fought"], "battles_fought_after": int(world["battles_fought"]) + count,
		"record_before": world[World.RECORD_KEY].duplicate(true), "record_after": world[World.RECORD_KEY].duplicate(true),
		"npc_persistence": protocol.NPC_PERSISTENCE, "return_context": returned["return_context"],
		"scene_binding": a["setup_snapshot"]["scene_binding"].duplicate(true),
		"return_evidence": returned["return_evidence"]}
	var receipt := {"schema_version": protocol.RECEIPT_SCHEMA_VERSION, "battle_id": a["battle_id"],
		"attempt_seq": a["attempt_seq"], "outcome_hash": StateHash.of(payload),
		"settlement_policy_version": protocol.POLICY_ID, "receipt_payload": payload}
	var deltas := [_delta("player.stats.hp", "set", hp), _delta("player.hp_max", "set", hp_cap),
		_delta("player.current_qi", "set", qi), _delta("battles_fought", "add", count)]
	var transitions: Array[Dictionary] = [
		_transition(World.ACTIVE_BATTLE_KEY, a, {}), {"target_path": World.SETTLEMENT_RECEIPTS_KEY,
			"key": a["battle_id"], "expected": null, "value": receipt}]
	# Town4/5 own the durable local position. Historical Town1–3 and
	# all old receipt meanings stay unchanged; compose this return in one save.
	if world[World.QINGHE_TOWN_KEY].get("schema_version") in [4, 5]:
		var town: Dictionary = world[World.QINGHE_TOWN_KEY].duplicate(true)
		town["player_local_pose"] = returned["return_context"].duplicate(true)
		transitions.append(_transition(World.QINGHE_TOWN_KEY, world[World.QINGHE_TOWN_KEY], town))
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(world, deltas, transitions)
	var planned := _candidate(world, candidate)
	if planned.get("ok", false):
		planned["receipt"] = receipt
		planned["outcome_hash"] = receipt["outcome_hash"]
	return planned


static func lookup_receipt(world: Dictionary, battle_id: String, seq: int, outcome_hash: String) -> Dictionary:
	if not World.is_valid(world): return _failed("civilian receipt world is invalid")
	var receipts: Dictionary = world[World.SETTLEMENT_RECEIPTS_KEY]
	if not receipts.has(battle_id): return {"ok": true, "found": false}
	var receipt: Dictionary = receipts[battle_id]
	var selected := _descriptor(Protocol.ACTIVE_SCHEMA_VERSION if receipt["schema_version"] == Protocol.RECEIPT_SCHEMA_VERSION else ProfessionProtocol.ACTIVE_SCHEMA_VERSION if receipt["schema_version"] == ProfessionProtocol.RECEIPT_SCHEMA_VERSION else 0)
	if selected.is_empty(): return _failed("unsupported local civilian receipt version")
	var protocol: GDScript = selected["protocol"]
	if not protocol.receipt_diagnostic(receipt, battle_id, world[World.NEXT_ATTEMPT_SEQ_KEY]).is_empty() or receipt["attempt_seq"] != seq \
			or receipt["outcome_hash"] != outcome_hash: return _failed("civilian receipt retry identity conflicts")
	return {"ok": true, "found": true, "receipt": receipt.duplicate(true)}


static func _submission(base: String, payload: String, content: Dictionary,
		segment: Dictionary, active: Dictionary) -> Dictionary:
	var verified := Replay.verify(base, content, segment)
	if not verified.get("ok", false): return verified
	var decoded := Codec.decode_checkpoint(payload, content)
	if not decoded.get("ok", false) or decoded["state"] != verified["state"] \
			or not _pins(verified["state"], active): return _failed("civilian checkpoint differs from replay/pins")
	return verified


static func _pins(state: Dictionary, a: Dictionary) -> bool:
	for pair: Array in [["battle_id", "battle_id"], ["world_seed", "seed"], ["content_hash", "content_hash"],
			["ruleset_id", "ruleset_id"], ["ruleset_version", "ruleset_version"], ["scenario_id", "scenario_id"]]:
		if state.get(pair[0]) != a.get(pair[1]): return false
	return state.get("actors", {}).has("player") and state["actors"].has("resident")


static func _bookmark_matches_binding(bookmark: Dictionary, binding: Dictionary) -> bool:
	if bookmark.get("site_id") != binding.get("site_id") or bookmark.get("floor_id") != binding.get("floor_id"):
		return false
	var position: Variant = bookmark.get("player_position_milli")
	var cell: Variant = binding.get("player_source_cell")
	if not position is Array or position.size() != 2 or not cell is Array or cell.size() != 2:
		return false
	return [int(position[0]) / 16000, int(position[1]) / 16000] == cell




static func _terminal_return(active: Dictionary, hero: Dictionary, result: String) -> Dictionary:
	var bookmark: Dictionary = active["return_context"].duplicate(true)
	var setup: Dictionary = active["setup_snapshot"]
	var origin: Array = setup["geometry_projection"]["origin"]
	var local_cell := [int(hero["cell_x"]), int(hero["cell_y"])]
	var source_cell := [int(origin[0]) + local_cell[0], int(origin[1]) + local_cell[1]]
	var evidence := {"schema_version": 1, "origin_bookmark": bookmark.duplicate(true),
		"terminal_source_cell": source_cell.duplicate(), "authorized_exit": {}}
	if result == "withdrawal":
		return {"ok": true, "return_context": bookmark, "return_evidence": evidence, "diagnostic": ""}
	var destination_cell := source_cell.duplicate()
	bookmark["transition"] = "none"
	if result == "escape":
		var selected: Dictionary = {}
		for exit: Dictionary in setup["authorized_exits"]:
			if exit["cell"] == local_cell:
				if not selected.is_empty(): return _failed("local civilian terminal exit is ambiguous")
				selected = exit
		if selected.is_empty(): return _failed("local civilian escape has no source-admitted exit at its terminal cell")
		evidence["authorized_exit"] = selected.duplicate(true)
		var destination: Dictionary = selected["to"]
		destination_cell = destination["cell"].duplicate()
		bookmark["site_id"] = destination["site_id"]
		bookmark["floor_id"] = destination["floor_id"]
		bookmark["transition"] = "door_out" if selected["policy"] == "reciprocal_door_v1" else "none"
	bookmark["player_position_milli"] = [int(destination_cell[0]) * 16000 + 8000, int(destination_cell[1]) * 16000 + 8000]
	var dx: int = hero["facing_x"]
	var dy: int = hero["facing_y"]
	bookmark["facing_row"] = 2 if dx > 0 else 1 if dx < 0 else 3 if dy < 0 else 0
	return {"ok": true, "return_context": bookmark, "return_evidence": evidence, "diagnostic": ""}


static func _first_attack(segment: Dictionary) -> Dictionary:
	for step: Dictionary in segment["steps"]:
		var events: Array = step["events"]
		for index in events.size():
			var event: Dictionary = events[index]
			if event.get("kind") == "action_started" and event.get("actor_id") == "player" \
					and event.get("target_id") == "resident" and event.get("action_kind", "attack") != "support":
				return {"step_index": step["step_index"], "event_index": index, "event": event}
	return {}


static func _crime_event(world: Dictionary) -> ClCrimeEvent:
	var max_seq := 0
	for id: String in world["wanted"]["crimes"]: max_seq = maxi(max_seq, int(id.substr(6)))
	if max_seq >= 999999: return null
	var defs := World.load_crime_defs()
	if not defs.get("crime.assault") is ClCrimeDef: return null
	return Event.from_dict({"instance_id": "crime#%06d" % (max_seq + 1), "crime_id": "crime.assault",
		"tile_id": world["player_tile"], "day": world["current_day"], "witnessed": true,
		"victim_faction": null, "wanted_delta": defs["crime.assault"].wanted_delta})


static func _delta(path: String, op: String, value: int) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": op, "value": value,
		"source_system": "local_civilian_battle_transaction", "reason": "local_civilian_act_commit"})


static func _transition(key: String, expected: Variant, value: Dictionary) -> Dictionary:
	return {"target_path": "", "key": key, "expected": expected, "value": value}


static func _candidate(world: Dictionary, candidate: Variant) -> Dictionary:
	if not candidate is Dictionary or not World.is_valid(candidate): return _failed("civilian complete reducer candidate is invalid")
	return {"ok": true, "already_committed": false, "pre_state_hash": StateHash.of(world),
		"candidate_state": candidate, "diagnostic": ""}


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "diagnostic": diagnostic}
