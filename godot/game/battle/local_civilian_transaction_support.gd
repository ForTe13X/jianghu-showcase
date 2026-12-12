class_name JianghuLocalCivilianTransactionSupport
extends RefCounted
## Explicit V3/V4/V5/V6 source, replay and per-victim law planner. Main owns disk CAS.
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Protocol = preload("res://game/battle/local_civilian_battle_protocol_v3.gd")
const Source = preload("res://game/battle/local_civilian_source_v3.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const Event = preload("res://labs/crime_law_lab/crime_event.gd")
const Ledger = preload("res://labs/crime_law_lab/crime_ledger.gd")


const PursuitProtocol = preload("res://game/battle/local_civilian_battle_protocol_v4.gd")
const PursuitSource = preload("res://game/battle/local_civilian_source_v4.gd")
const PersistentProtocol = preload("res://game/battle/local_civilian_battle_protocol_v5.gd")
const PersistentSource = preload("res://game/battle/local_civilian_source_v5.gd")
const InjuryProtocol = preload("res://game/battle/local_civilian_battle_protocol_v6.gd")
const InjurySource = preload("res://game/battle/local_civilian_source_v6.gd")

static func begin(version: int, world: Dictionary, geometry: Dictionary, binding: Dictionary,
		return_context: Dictionary, mode: String = "local") -> Dictionary:
	if version not in [3, 4, 5, 6]: return _failed("unsupported civilian transaction version")
	var protocol: GDScript = InjuryProtocol if version == 6 else PersistentProtocol if version == 5 else Protocol if version == 3 else PursuitProtocol
	var source: GDScript = InjurySource if version == 6 else PersistentSource if version == 5 else Source if version == 3 else PursuitSource
	if not World.is_valid(world) or not world[World.ACTIVE_BATTLE_KEY].is_empty() \
			or not World.can_act(world) or World.is_run_terminal(world): return _failed("response requires an actionable nonpending world")
	if not protocol.return_context_diagnostic(return_context).is_empty() \
			or not _bookmark_matches_binding(return_context, binding if version == 3 or (version in [5, 6] and mode != "pursuit") else projected_binding(binding)): return _failed("response bookmark differs from actual admission cell")
	var projected: Dictionary = source.project_source(world, geometry, binding, mode) if version in [5, 6] else source.project_source(world, geometry, binding)
	if not projected.get("ok", false): return projected
	var seq: int = world[World.NEXT_ATTEMPT_SEQ_KEY]
	if seq >= World.INT64_MAX: return _failed("response attempt sequence cannot advance")
	var rng := RngService.new(World.run_seed(world))
	rng.restore_cursors(World.decode_rng_cursors(world.get(World.RNG_CURSORS_KEY, {})))
	var seed: int = (rng.stream("battle") as RngStream).next_int(0, 2147483647)
	var cursors := World.encode_rng_cursors(rng.snapshot_cursors())
	var battle_id := ("rt.battle.local_civilian_v6_%06d" if version == 6 else "rt.battle.local_civilian_v5_%06d" if version == 5 else "rt.battle.local_civilian_v3_%06d" if version == 3 else "rt.battle.local_civilian_v4_%06d") % seq
	var opening: Dictionary = source.build_opening(world, geometry, binding, projected["setup_snapshot"], battle_id, seed)
	if not opening.get("ok", false): return opening
	var origin := world.duplicate(true)
	origin[World.RNG_CURSORS_KEY] = cursors.duplicate(true)
	var origin_hash := World.rt_battle_world_revision_hash(origin)
	var active := {"schema_version": protocol.ACTIVE_SCHEMA_VERSION, "battle_id": battle_id,
		"attempt_seq": seq, "seed": seed, "context_kind": protocol.CONTEXT_KIND, "encounter_id": source.ENCOUNTER_ID,
		"source_admission_id": source.SOURCE_ADMISSION_ID,
		"participant_map": projected["setup_snapshot"]["participant_map"].duplicate(true), "player_actor_id": "player",
		"world_revision_hash": origin_hash, "source_origin_world_revision_hash": origin_hash,
		"mapping_version": 1, "setup_hash": opening["setup_hash"], "ruleset_id": source.RULESET_ID,
		"ruleset_version": 1, "content_hash": projected["content"]["content_hash"], "content_directory": source.CONTENT_DIRECTORY,
		"scenario_id": source.SCENARIO_ID, "setup_snapshot": projected["setup_snapshot"].duplicate(true),
		"checkpoint_payload": opening["checkpoint_payload"], "checkpoint_seq": 0,
		"return_context": return_context.duplicate(true), "frozen_cost_policy": protocol.frozen_cost_policy(),
		"origin_law_baseline": {"wanted_before": world["wanted"].duplicate(true), "tile_id": world["player_tile"],
			"tile_state_before": world["world"]["tiles"][world["player_tile"]].duplicate(true)},
		"first_assault_commit": {}, "additional_assault_commits": [], "last_checkpoint_commit": {}}
	return _candidate(world, Reducer.apply_with_dictionary_transitions(world,
		[_delta(World.NEXT_ATTEMPT_SEQ_KEY, "add", 1)], [_transition(World.ACTIVE_BATTLE_KEY, {}, active),
			_transition(World.RNG_CURSORS_KEY, world.get(World.RNG_CURSORS_KEY), cursors)]))



static func prepare(version: int, world: Dictionary, geometry: Dictionary) -> Dictionary:
	if version not in [3, 4, 5, 6]: return _failed("unsupported civilian transaction version")
	var protocol: GDScript = InjuryProtocol if version == 6 else PersistentProtocol if version == 5 else Protocol if version == 3 else PursuitProtocol
	var source: GDScript = InjurySource if version == 6 else PersistentSource if version == 5 else Source if version == 3 else PursuitSource
	if not World.is_valid(world): return _failed("response pending world is invalid")
	var active: Dictionary = world[World.ACTIVE_BATTLE_KEY]
	if active.get("schema_version") != protocol.ACTIVE_SCHEMA_VERSION: return _failed("no source response is pending")
	var diagnostic: String = protocol.active_diagnostic(active, world[World.NEXT_ATTEMPT_SEQ_KEY], World.rt_battle_world_revision_hash(world))
	if not diagnostic.is_empty(): return _failed(diagnostic)
	var restored := World.local_civilian_origin_world(world)
	if not restored.get("ok", false): return restored
	var origin: Dictionary = restored["origin_world"]
	var setup: Dictionary = active["setup_snapshot"]
	var materialized: Dictionary = source.content_for_setup(origin, geometry, (setup["scene_binding"] if version != 4 else setup["pursuit_contact"]), setup)
	if not materialized.get("ok", false): return materialized
	var content: Dictionary = materialized["content"]
	if content["content_hash"] != active["content_hash"]: return _failed("response actual source content changed")
	var decoded := Codec.decode_checkpoint(active["checkpoint_payload"], content)
	if not decoded.get("ok", false) or not _pins(decoded["state"], active): return _failed("response checkpoint differs from source pins")
	var state: Dictionary = decoded["state"]
	if active["checkpoint_seq"] == 0:
		var opening: Dictionary = source.build_opening(origin, geometry, (setup["scene_binding"] if version != 4 else setup["pursuit_contact"]), setup, active["battle_id"], active["seed"])
		if not opening.get("ok", false) or opening["state"] != state \
				or opening["checkpoint_payload"] != active["checkpoint_payload"]: return _failed("response opening differs from actual source")
	if not active["last_checkpoint_commit"].is_empty() \
			and active["last_checkpoint_commit"]["verified_state_hash"] != StateHash.of(state): return _failed("response saved state differs from replayed checkpoint")
	var expected := origin.duplicate(true)
	var seen := {}
	for commit: Dictionary in _commits(active):
		var proof: Dictionary = commit["accepted_attack_proof"]
		var verified := _submission(proof["base_checkpoint_payload"], proof["proposed_checkpoint_payload"], content, proof["replay_segment"], active)
		if not verified.get("ok", false): return verified
		var found := _offense(proof["replay_segment"], commit["victim_actor_id"])
		if found.is_empty() or found["step_index"] != proof["step_index"] or found["event_index"] != proof["event_index"] \
				or found["event"] != proof["event"] or found["step_index"] != proof["replay_segment"]["steps"].size() - 1:
			return _failed("response offense proof crossed its immediate per-victim save barrier")
		var victim: String = commit["victim_actor_id"]
		var record := {"victim_actor_id": victim, "trigger_kind": found["event"]["trigger_kind"],
			"trigger": found["event"]["trigger"].duplicate(true)}
		var before := Codec.decode_checkpoint(proof["base_checkpoint_payload"], content)
		if not before.get("ok", false) or not _record_for(before["state"], victim).is_empty() \
				or _record_for(verified["state"], victim) != record or _record_for(state, victim) != record \
				or int(state["combat_tick"]) < int(verified["state"]["combat_tick"]):
			return _failed("response saved offense differs from its first replayed per-victim fact")
		var crime := _crime_event(expected)
		if crime == null or crime.to_dict() != commit["crime_event"] \
				or World.rt_battle_world_revision_hash(expected) != commit["world_revision_before"]:
			return _failed("response ordered crime source differs")
		var deltas: Variant = Ledger.commit(expected, crime, World.load_crime_defs())
		if not deltas is Array: return _failed("response crime ledger refused")
		var applied: Variant = Reducer.apply(expected, deltas)
		if not applied is Dictionary: return _failed("response crime reducer refused")
		expected = applied
		if World.rt_battle_world_revision_hash(expected) != commit["world_revision_after"]: return _failed("response crime world proof differs")
		seen[commit["victim_actor_id"]] = true
	if World.rt_battle_world_revision_hash(expected) != World.rt_battle_world_revision_hash(world):
		return _failed("response owned world contains an unauthorized mutation")
	if not _offense_state_matches(state, seen): return _failed("response affected people differ from durable crime proofs")
	return {"ok": true, "origin_world": origin, "content": content, "state": state, "diagnostic": ""}



static func checkpoint(version: int, world: Dictionary, geometry: Dictionary, payload: String, segment: Variant) -> Dictionary:
	if version not in [3, 4, 5, 6]: return _failed("unsupported civilian transaction version")
	var protocol: GDScript = InjuryProtocol if version == 6 else PersistentProtocol if version == 5 else Protocol if version == 3 else PursuitProtocol
	var source: GDScript = InjurySource if version == 6 else PersistentSource if version == 5 else Source if version == 3 else PursuitSource
	var prepared := prepare(version, world, geometry)
	if not prepared.get("ok", false): return prepared
	if not segment is Dictionary: return _failed("response replay segment is not plain data")
	var active: Dictionary = world[World.ACTIVE_BATTLE_KEY]
	var last: Dictionary = active["last_checkpoint_commit"]
	if payload == active["checkpoint_payload"] and not last.is_empty() \
			and last["proposed_checkpoint_hash"] == payload.sha256_text() and last["segment_hash"] == StateHash.of(segment):
		return {"ok": true, "already_committed": true, "pre_state_hash": StateHash.of(world), "candidate_state": world.duplicate(true), "diagnostic": ""}
	var verified := _submission(active["checkpoint_payload"], payload, prepared["content"], segment, active)
	if not verified.get("ok", false): return verified
	if active["checkpoint_seq"] == World.INT64_MAX: return _failed("response checkpoint sequence cannot advance")
	var commits := _commits(active).duplicate(true)
	var seen := {}
	for commit: Dictionary in commits: seen[commit["victim_actor_id"]] = true
	var owned := world.duplicate(true)
	var deltas: Array = []
	for step: Dictionary in segment["steps"]:
		for event_index in step["events"].size():
			var event: Dictionary = step["events"][event_index]
			if event.get("kind") != "civil_offense_recorded": continue
			var victim: String = event.get("victim_actor_id", "")
			if seen.has(victim): continue
			if (victim == "player" or not active["participant_map"].has(victim)) or step["step_index"] != segment["steps"].size() - 1:
				return _failed("new response affected person must be saved before another simulation step")
			var crime := _crime_event(owned)
			if crime == null: return _failed("response crime identity cannot advance")
			var crime_deltas: Variant = Ledger.commit(owned, crime, World.load_crime_defs())
			if not crime_deltas is Array: return _failed("response crime source refused")
			var before_hash := World.rt_battle_world_revision_hash(owned)
			var applied: Variant = Reducer.apply(owned, crime_deltas)
			if not applied is Dictionary: return _failed("response law reducer refused")
			owned = applied
			deltas.append_array(crime_deltas)
			commits.append({"schema_version": 1, "crime_event": crime.to_dict(), "victim_actor_id": victim,
				"witness_rule": protocol.WITNESS_RULE, "witness_npc_ids": [active["participant_map"][victim]],
				"world_revision_before": before_hash, "world_revision_after": World.rt_battle_world_revision_hash(owned),
				"accepted_attack_proof": {"base_checkpoint_payload": active["checkpoint_payload"],
					"proposed_checkpoint_payload": payload, "replay_segment": segment.duplicate(true),
					"segment_hash": StateHash.of(segment), "step_index": step["step_index"], "event_index": event_index,
					"event": event.duplicate(true)}})
			seen[victim] = true
	if not _offense_state_matches(verified["state"], seen): return _failed("response checkpoint affected people have no law proofs")
	var next := active.duplicate(true)
	next["checkpoint_payload"] = payload
	next["checkpoint_seq"] += 1
	next["first_assault_commit"] = commits[0] if not commits.is_empty() else {}
	next["additional_assault_commits"] = commits.slice(1)
	next["world_revision_hash"] = World.rt_battle_world_revision_hash(owned)
	next["last_checkpoint_commit"] = {"schema_version": 1,
		"base_checkpoint_hash": String(active["checkpoint_payload"]).sha256_text(),
		"proposed_checkpoint_hash": payload.sha256_text(), "segment_hash": StateHash.of(segment),
		"verified_state_hash": StateHash.of(verified["state"]),
		"first_assault_hash": StateHash.of({"first": next["first_assault_commit"], "additional": next["additional_assault_commits"]})}
	return _candidate(world, Reducer.apply_with_dictionary_transitions(world, deltas, [_transition(World.ACTIVE_BATTLE_KEY, active, next)]))



static func _commits(active: Dictionary) -> Array:
	return [] if active["first_assault_commit"].is_empty() else [active["first_assault_commit"]] + active["additional_assault_commits"]



static func _offense(segment: Dictionary, victim: String) -> Dictionary:
	for step: Dictionary in segment["steps"]:
		for index in step["events"].size():
			var event: Dictionary = step["events"][index]
			if event.get("kind") == "civil_offense_recorded" and event.get("victim_actor_id") == victim:
				return {"step_index": step["step_index"], "event_index": index, "event": event}
	return {}



static func _offense_state_matches(state: Dictionary, seen: Dictionary) -> bool:
	var actual: Dictionary = {}
	for record: Dictionary in state.get("civil_participation", state.get("civil_response", {})).get("offense_records", []): actual[record["victim_actor_id"]] = true
	return actual == seen



static func _record_for(state: Dictionary, victim: String) -> Dictionary:
	for record: Dictionary in state.get("civil_participation", state.get("civil_response", {})).get("offense_records", []):
		if record["victim_actor_id"] == victim: return record
	return {}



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
	return state.get("actors", {}).size() == a["participant_map"].size() and state["actors"].has_all(a["participant_map"].keys())



static func _bookmark_matches_binding(bookmark: Dictionary, binding: Dictionary) -> bool:
	if bookmark.get("site_id") != binding.get("site_id") or bookmark.get("floor_id") != binding.get("floor_id"):
		return false
	var position: Variant = bookmark.get("player_position_milli")
	var cell: Variant = binding.get("player_source_cell")
	if not position is Array or position.size() != 2 or not cell is Array or cell.size() != 2:
		return false
	return [int(position[0]) / 16000, int(position[1]) / 16000] == cell



static func terminal_return(active: Dictionary, hero: Dictionary, result: String) -> Dictionary:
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


static func projected_binding(contact: Dictionary) -> Dictionary:
	var pose: Dictionary = contact.get("player_pose", {})
	var point: Array = pose.get("player_position_milli", [])
	if point.size() != 2: return {}
	@warning_ignore("integer_division")
	var cell := [int(point[0]) / 16000, int(point[1]) / 16000]
	return {"schema_version": 2, "target_id": "npc.qinghe.lu_qing", "site_id": pose.get("site_id"),
		"floor_id": pose.get("floor_id"), "player_source_cell": cell}
