class_name RtBattleStep
extends RefCounted
## One deterministic ACTION tick owner for the RT lab's first movement slice.

const SourceAttack = preload("res://labs/combat_rt_lab/runtime/rt_source_attack_rules.gd")
const CivilResponse = preload("res://labs/combat_rt_lab/runtime/rt_civil_response_rules.gd")
const Participation = preload("res://labs/combat_rt_lab/runtime/rt_civil_participation_rules.gd")
const Civilian = preload("res://labs/combat_rt_lab/runtime/civilian_retaliation_rules.gd")
const SupportRules = preload("res://labs/combat_rt_lab/runtime/rt_support_rules.gd")
const PassiveRules = preload("res://labs/combat_rt_lab/runtime/rt_passive_rules.gd")
const CommandDef = preload("res://labs/combat_rt_lab/runtime/rt_command_def.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const DeckRules = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const PolicyRules = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const CommandRules = preload("res://labs/combat_rt_lab/runtime/command_rules.gd")
const PartyOrderRules = preload("res://labs/combat_rt_lab/runtime/party_order_rules.gd")
const ActorStateFactory = preload("res://labs/combat_rt_lab/runtime/actor_state_factory.gd")
const ObjectiveRules = preload("res://labs/combat_rt_lab/runtime/objective_rules.gd")
const RulesetDef = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const RtSkillDefScript = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const DeckDef = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const BurstRules = preload("res://labs/combat_rt_lab/runtime/burst_rules.gd")
const Traversal = preload("res://labs/combat_rt_lab/runtime/rt_traversal_rules.gd")
const WalkCommit = preload("res://labs/combat_rt_lab/runtime/rt_walk_commit_rules.gd")
const SOURCE_ORDER := {"manual": 0, "assist": 1, "auto": 2, "npc": 3, "session": 4}


static func step(current_state: Dictionary, raw_commands: Array,
		replay_policy_trace: Variant = null, profile: Variant = null) -> Dictionary:
	var profile_enabled: bool = typeof(profile) == TYPE_DICTIONARY
	var profile_started_usec := Time.get_ticks_usec() if profile_enabled else 0
	var state_variant: Variant = Reducer.apply(current_state, [])
	if profile_enabled: _profile_add(profile, "input_clone", profile_started_usec)
	if state_variant == null:
		return _failed("could not clone input state")
	var state: Dictionary = state_variant
	for diagnostic: String in [SupportRules.state_diagnostic(state), PassiveRules.reactions_state_diagnostic(state),
			Civilian.state_diagnostic(state), CivilResponse.state_diagnostic(state), Participation.state_diagnostic(state)]:
		if not diagnostic.is_empty():
			return _failed(diagnostic)
	var source_attack_diagnostic := SourceAttack.state_diagnostic(state)
	if not source_attack_diagnostic.is_empty():
		return _failed(source_attack_diagnostic)
	var walk_diagnostic := WalkCommit.state_diagnostic(state)
	if not walk_diagnostic.is_empty():
		return _failed(walk_diagnostic)
	var traversal_diagnostic := Traversal.state_diagnostic(state)
	if not traversal_diagnostic.is_empty():
		return _failed(traversal_diagnostic)
	if not String(state.get("pending_terminal_result", "")).is_empty():
		return _step_terminal_traversal(state)
	if not String(state.get("terminal_result", "")).is_empty():
		if not state.get("projectiles", []).is_empty():
			return _step_terminal_projectiles(state)
		return {"ok": true, "state": state, "events": [], "diagnostics": ["battle is terminal"]}
	var surrender := _try_surrender(state, raw_commands)
	if bool(surrender.get("accepted", false)):
		return surrender["result"]
	var tick: int = int(state["combat_tick"])
	profile_started_usec = Time.get_ticks_usec() if profile_enabled else 0
	var events: Array[Dictionary] = []
	var diagnostics: Array[String] = []
	if String(state.get("phase", "action")) == "draft":
		return _step_draft(state, raw_commands)
	var legacy_turn_effects := _legacy_turn_effect_deltas(state, tick)
	if not legacy_turn_effects.get("ok", false):
		return _failed(String(legacy_turn_effects.get("diagnostic",
			"source-turn candidate processing failed")))
	if not legacy_turn_effects["deltas"].is_empty():
		state = _apply(state, legacy_turn_effects["deltas"])
		if state.is_empty():
			return _failed("core reducer rejected source-turn candidate effects")
		events.append_array(legacy_turn_effects["events"])
	var reinforcement_result := _spawn_due_reinforcements(state, tick)
	if not reinforcement_result.get("ok", false):
		return _failed(String(reinforcement_result.get("diagnostic", "reinforcement processing failed")))
	state = reinforcement_result["state"]
	events.append_array(reinforcement_result["events"])
	if profile_enabled: _profile_add(profile, "reinforcement", profile_started_usec)
	if tick >= int(state.get("next_draft_tick", 2147483647)):
		var opened: Dictionary = DeckRules.open_round_draft_deltas(state, tick)
		if not opened.get("ok", false):
			return _failed(String(opened.get("diagnostic", "draft open failed")))
		if not opened["deltas"].is_empty():
			state = _apply(state, opened["deltas"])
			if state.is_empty():
				return _failed("core reducer rejected draft open")
		events.append_array(opened["events"])
		return {"ok": true, "state": state, "events": events, "diagnostics": diagnostics}
	var qi_recovery := _recover_qi_deltas(state, tick)
	if not qi_recovery["deltas"].is_empty():
		state = _apply(state, qi_recovery["deltas"])
		if state.is_empty():
			return _failed("core reducer rejected Qi recovery")
		events.append_array(qi_recovery["events"])
	var actor_ids: Array = state["actors"].keys()
	actor_ids.sort()

	# P1: due midpoint transfers and finishes precede new intents and all hits.
	profile_started_usec = Time.get_ticks_usec() if profile_enabled else 0
	if Traversal.is_enabled(state["board"]) or WalkCommit.is_enabled(state["board"]):
		state = _apply(state, [_delta("spatial_tick", "set", tick)])
	if Traversal.is_enabled(state["board"]):
		var traversal_update := _advance_traversal(state, tick)
		if not bool(traversal_update.get("ok", false)):
			return _failed(String(traversal_update.get("diagnostic", "lightness boundary failed")))
		state = traversal_update["state"]
		events.append_array(traversal_update["events"])
	if WalkCommit.is_enabled(state["board"]):
		var commit_deltas: Array[WorldDelta] = []
		for actor_id: String in actor_ids:
			var moving_actor: Dictionary = state["actors"][actor_id]
			if not bool(moving_actor["is_moving"]) or bool(moving_actor["move_committed"]) \
					or tick < int(moving_actor["move_commit_tick"]) \
					or tick < int(moving_actor.get("root_until_tick", 0)):
				continue
			var committed := RtBattleReducer.commit_movement_deltas(state, actor_id)
			if committed.is_empty():
				return _failed("midpoint movement commitment invariant failed for '%s'" % actor_id)
			commit_deltas.append_array(committed["deltas"])
			events.append(committed["event"])
		if not commit_deltas.is_empty():
			state = _apply(state, commit_deltas)
			if state.is_empty():
				return _failed("core reducer rejected midpoint commitment batch")
	var completion_deltas: Array[WorldDelta] = []
	for actor_id in actor_ids:
		var actor: Dictionary = state["actors"][actor_id]
		if bool(actor.get("is_escaped", false)):
			continue
		if bool(actor["is_moving"]) and tick < int(actor.get("root_until_tick", 0)):
			var rooted_move: Dictionary = RtBattleReducer.cancel_movement(state, actor_id, "rooted")
			if typeof(rooted_move.get("state")) != TYPE_DICTIONARY:
				return _failed("rooted movement cancellation failed for '%s'" % actor_id)
			state = rooted_move["state"]
			if not rooted_move["event"].is_empty():
				events.append(rooted_move["event"])
			continue
		if bool(actor["is_moving"]) and int(actor["move_finish_tick"]) <= tick:
			var completion: Dictionary = RtBattleReducer.complete_movement_deltas(state, actor_id)
			if completion.is_empty():
				return _failed("movement completion invariant failed for '%s'" % actor_id)
			completion_deltas.append_array(completion["deltas"])
			events.append(completion["event"])
	if not completion_deltas.is_empty():
		state = _apply(state, completion_deltas)
		if state.is_empty():
			return _failed("core reducer rejected movement completion batch")
	var phase_update: Dictionary = ActionRules.advance_phases(state, tick)
	if profile_enabled: _profile_add(profile, "movement_completion_and_phase", profile_started_usec)
	if not phase_update["deltas"].is_empty():
		state = _apply(state, phase_update["deltas"])
		if state.is_empty():
			return _failed("core reducer rejected action phase transition")
	events.append_array(phase_update["events"])
	var response_update := CivilResponse.advance_deltas(state, tick)
	if not response_update["deltas"].is_empty() or not response_update["transitions"].is_empty():
		state = _apply_response(state, response_update)
		if state.is_empty():
			return _failed("response progression reducer rejected deltas")
	events.append_array(response_update["events"])
	var burst_update: Dictionary = BurstRules.advance_deltas(state, tick)
	profile_started_usec = Time.get_ticks_usec() if profile_enabled else 0
	if not burst_update["deltas"].is_empty():
		state = _apply(state, burst_update["deltas"])
		if state.is_empty():
			return _failed("core reducer rejected Tongming expiry")
	events.append_array(burst_update["events"])
	var policy_trace := {"evaluation_deltas": [], "policy_commands": []}
	var policy_schedule: Array[WorldDelta] = []
	if replay_policy_trace == null:
		policy_schedule = PolicyRules.prepare_evaluations_deltas(state, tick)
	else:
		if typeof(replay_policy_trace) != TYPE_DICTIONARY \
				or typeof(replay_policy_trace.get("evaluation_deltas", null)) != TYPE_ARRAY \
				or typeof(replay_policy_trace.get("policy_commands", null)) != TYPE_ARRAY:
			return _failed("replay policy trace is malformed")
		for delta_dict in replay_policy_trace["evaluation_deltas"]:
			if typeof(delta_dict) != TYPE_DICTIONARY:
				return _failed("replay policy delta is malformed")
			var replay_delta := WorldDelta.from_dict(delta_dict)
			if replay_delta == null:
				return _failed("replay policy delta is invalid")
			policy_schedule.append(replay_delta)
		policy_trace = replay_policy_trace.duplicate(true)
	if not policy_schedule.is_empty():
		state = _apply(state, policy_schedule)
		if state.is_empty():
			return _failed("core reducer rejected policy evaluation schedule")
	if profile_enabled: _profile_add(profile, "policy_and_lifecycle", profile_started_usec)
	var finished_cards: Array[WorldDelta] = []
	for phase_event in phase_update["events"]:
		if phase_event.get("kind") == "phase_changed" and phase_event.get("to") == "idle":
			finished_cards.append_array(DeckRules.finish_action_deltas(state,
				String(phase_event["actor_id"]), "completed"))
	if not finished_cards.is_empty():
		state = _apply(state, finished_cards)
		if state.is_empty():
			return _failed("core reducer rejected completed card lifecycle")

	# Normalize and validate envelope order independently of array/SceneTree order.
	profile_started_usec = Time.get_ticks_usec() if profile_enabled else 0
	var commands_started_usec := profile_started_usec
	var commands: Array[RtCommandDef] = []
	var manual_actor_ids: Dictionary = {}
	for raw in raw_commands:
		var command: RtCommandDef = CommandDef.from_dict(raw)
		if command == null:
			diagnostics.append("invalid command envelope")
			continue
		commands.append(command)
		if command.battle_id == state["battle_id"] and command.delivery_tick == tick \
				and state["actors"].has(command.actor_id) and command.source == "manual":
			manual_actor_ids[command.actor_id] = true
	var policy_commands: Array = PolicyRules.commands_due(state, tick, manual_actor_ids) \
		if replay_policy_trace == null else replay_policy_trace["policy_commands"].duplicate(true)
	policy_trace["evaluation_deltas"] = policy_schedule.map(func(delta: WorldDelta) -> Dictionary:
		return delta.to_dict()) if replay_policy_trace == null else policy_trace["evaluation_deltas"]
	policy_trace["policy_commands"] = policy_commands.duplicate(true)
	for policy_command in policy_commands:
		var policy_def: RtCommandDef = CommandDef.from_dict(policy_command)
		if policy_def != null:
			commands.append(policy_def)
	var delivered_policy_deltas: Array[WorldDelta] = PolicyRules.clear_delivered_deltas(state, tick)
	commands.sort_custom(func(left: RtCommandDef, right: RtCommandDef) -> bool:
		if left.actor_id != right.actor_id:
			return left.actor_id < right.actor_id
		if left.seq != right.seq:
			return left.seq < right.seq
		if left.source != right.source:
			return int(SOURCE_ORDER.get(left.source, 99)) < int(SOURCE_ORDER.get(right.source, 99))
		return left.request_id < right.request_id)
	var command_deltas: Array[WorldDelta] = delivered_policy_deltas
	var commands_by_actor: Dictionary = {}
	var guard_requests: Dictionary = {}
	var guard_seq_cursor: Dictionary = {}
	var jump_actor_ids: Dictionary = {}
	var foreground_counts: Dictionary = {}
	for candidate in commands:
		if candidate.battle_id != state["battle_id"] or candidate.delivery_tick != tick \
				or not state["actors"].has(candidate.actor_id):
			continue
		var candidate_last_seq: int = int(guard_seq_cursor.get(candidate.actor_id,
			state["actors"][candidate.actor_id]["last_command_seq"]))
		if candidate.seq <= candidate_last_seq:
			continue
		guard_seq_cursor[candidate.actor_id] = candidate.seq
		if candidate.kind in ["move", "guard", "basic_attack", "play_prepared", "discard_prepared", "cycle_prepared"]:
			foreground_counts[candidate.actor_id] = int(foreground_counts.get(candidate.actor_id, 0)) + 1
		if candidate.kind == "play_prepared" and candidate.payload.has("link_id"):
			jump_actor_ids[candidate.actor_id] = true
		if candidate.kind == "guard":
			guard_requests[candidate.actor_id] = true
	var latest_seq: Dictionary = {}
	var jump_requests: Dictionary = {}
	for command in commands:
		if command.battle_id != state["battle_id"] or command.delivery_tick != tick:
			diagnostics.append("stale or foreign command %s" % command.request_id)
			continue
		if not state["actors"].has(command.actor_id):
			diagnostics.append("unknown actor %s" % command.actor_id)
			continue
		var actor: Dictionary = state["actors"][command.actor_id]
		var last_seq: int = int(latest_seq.get(command.actor_id, actor["last_command_seq"]))
		if command.seq <= last_seq:
			diagnostics.append("non-increasing command seq for %s" % command.actor_id)
			continue
		latest_seq[command.actor_id] = command.seq
		command_deltas.append(_actor_delta(command.actor_id, "last_command_seq", command.seq))
		if command.kind == "set_order":
			var order_result: Dictionary = PartyOrderRules.set_order_deltas(state, command.actor_id,
				command.payload)
			if not order_result.get("ok", false):
				diagnostics.append(String(order_result.get("diagnostic", "party order rejected")))
			else:
				command_deltas.append_array(order_result["deltas"])
				events.append(order_result["event"])
			continue
		if command.kind == "set_mode":
			var mode_result: Dictionary = CommandRules.set_mode_deltas(state, command.actor_id,
				String(command.payload["mode"]))
			if not mode_result.get("ok", false):
				diagnostics.append(String(mode_result.get("diagnostic", "mode change rejected")))
			else:
				command_deltas.append_array(mode_result["deltas"])
				events.append(mode_result["event"])
			continue
		if command.kind == "activate_burst":
			if Traversal.is_busy(actor) or Traversal.is_incapacitated(actor):
				diagnostics.append("actor %s cannot activate burst during lightness" % command.actor_id)
				continue
			var burst: Dictionary = BurstRules.activation_deltas(state, command.actor_id)
			if not burst.get("ok", false):
				diagnostics.append(String(burst.get("diagnostic", "Tongming activation rejected")))
			else:
				command_deltas.append_array(burst["deltas"])
				events.append(burst["event"])
			continue
		var channel := "movement" if command.kind == "move" else ("defense" if command.kind == "guard" else "foreground")
		if not ["move", "basic_attack", "guard", "play_prepared", "discard_prepared", "cycle_prepared"].has(command.kind):
			diagnostics.append("RT-09 does not implement command kind %s" % command.kind)
			continue
		if not commands_by_actor.has(command.actor_id):
			commands_by_actor[command.actor_id] = {}
		if commands_by_actor[command.actor_id].has(channel):
			diagnostics.append("multiple %s commands for %s" % [channel, command.actor_id])
			continue
		commands_by_actor[command.actor_id][channel] = true
		if jump_actor_ids.has(command.actor_id) and int(foreground_counts.get(command.actor_id, 0)) > 1:
			diagnostics.append("lightness conflicts with another movement/foreground/guard command for %s" % command.actor_id)
			continue
		if Traversal.is_busy(actor) or Traversal.is_incapacitated(actor):
			diagnostics.append("actor %s is committed to lightness" % command.actor_id)
			continue
		if bool(actor["is_downed"]) or bool(actor.get("is_escaped", false)):
			diagnostics.append("downed actor %s cannot act" % command.actor_id)
			continue
		if tick < int(actor.get("hard_cc_until_tick", 0)):
			diagnostics.append("hard-controlled actor %s cannot act" % command.actor_id)
			continue
		if command.kind == "move":
			if tick < int(actor.get("root_until_tick", 0)):
				diagnostics.append("rooted actor %s cannot move" % command.actor_id)
				command_deltas.append_array(RtBattleReducer.clear_intent_deltas(command.actor_id))
				continue
			if bool(actor["is_moving"]):
				diagnostics.append("actor %s already moving" % command.actor_id)
				continue
			var target: Array = command.payload["cell"]
			var origin: Array = [int(actor["cell_x"]), int(actor["cell_y"])]
			if not RtGridRules.can_walk_edge(state["board"], origin, target):
				command_deltas.append_array(RtBattleReducer.clear_intent_deltas(command.actor_id))
				diagnostics.append("illegal cardinal destination for %s" % command.actor_id)
				continue
			var existing_age: int = int(actor["move_wait_age"]) \
				if bool(actor["has_move_intent"]) and [int(actor["intent_x"]), int(actor["intent_y"])] == target else 0
			command_deltas.append_array(RtBattleReducer.intent_deltas(command.actor_id, target, existing_age))
		elif command.kind == "guard":
			if bool(actor["is_downed"]):
				diagnostics.append("downed actor %s cannot guard" % command.actor_id)
			elif tick < int(actor.get("guard_release_until_tick", 0)):
				diagnostics.append("actor %s is recovering from guard" % command.actor_id)
		elif command.kind == "basic_attack":
			if Civilian.waiting(actor):
				diagnostics.append("civilian awaits an authorized player offensive start")
				continue
			if guard_requests.has(command.actor_id):
				diagnostics.append("guard and attack cannot be submitted together for %s" % command.actor_id)
				continue
			var attack: Dictionary = ActionRules.start_basic_attack_deltas(state, command.actor_id,
				String(command.payload["target_id"]), command.request_id)
			if attack["deltas"].is_empty():
				diagnostics.append(String(attack.get("diagnostic", "basic attack rejected")))
				continue
			command_deltas.append_array(attack["deltas"])
			command_deltas.append_array(Civilian.offensive_start_deltas(state, attack["event"]))
			events.append(attack["event"])
		elif command.kind == "play_prepared":
			if Civilian.waiting(actor):
				diagnostics.append("civilian awaits an authorized player offensive start")
				continue
			if command.payload.has("link_id"):
				var preview := DeckRules.preview_lightness(state, command.actor_id,
					String(command.payload["card_instance_id"]), String(command.payload["link_id"]))
				if not bool(preview.get("ok", false)):
					diagnostics.append(String(preview.get("diagnostic", "lightness card rejected")))
				else:
					jump_requests[command.actor_id] = command
				continue
			var played: Dictionary = DeckRules.start_prepared_deltas(state, command.actor_id,
				String(command.payload["card_instance_id"]), String(command.payload.get("target_id", "")), command.request_id)
			if not played.get("ok", false):
				diagnostics.append(String(played.get("diagnostic", "card action rejected")))
				continue
			command_deltas.append_array(played["deltas"])
			command_deltas.append_array(Civilian.offensive_start_deltas(state, played["event"]))
			events.append(played["event"])
		elif command.kind == "cycle_prepared":
			if command.source != "manual":
				diagnostics.append("prepared cycling requires manual selection")
				continue
			var cycled: Dictionary = DeckRules.cycle_prepared_deltas(state, command.actor_id,
				String(command.payload["card_instance_id"]))
			if not cycled.get("ok", false):
				diagnostics.append(String(cycled.get("diagnostic", "prepared cycle rejected")))
				continue
			command_deltas.append_array(cycled["deltas"])
			events.append(cycled["event"])
		else:
			var discarded: Dictionary = DeckRules.discard_head_deltas(state, command.actor_id,
				String(command.payload["card_instance_id"]), command.request_id)
			if not discarded.get("ok", false):
				diagnostics.append(String(discarded.get("diagnostic", "discard rejected")))
				continue
			command_deltas.append_array(discarded["deltas"])
			events.append(discarded["event"])
	# Guard is a one-tick held command. Omission releases it and starts the documented
	# three-tick recovery; facing is locked when guard first becomes active.
	for actor_id in actor_ids:
		var guard_actor: Dictionary = state["actors"][actor_id]
		if bool(guard_actor.get("is_escaped", false)):
			continue
		var wants_guard: bool = guard_requests.has(actor_id) and not bool(guard_actor["is_downed"]) \
			and not Traversal.is_busy(guard_actor) and not Traversal.is_incapacitated(guard_actor) \
			and not jump_actor_ids.has(actor_id) \
			and tick >= int(guard_actor.get("hard_cc_until_tick", 0))
		if bool(guard_actor.get("is_guarding", false)) and not wants_guard:
			command_deltas.append(_actor_delta(actor_id, "is_guarding", false))
			command_deltas.append(_actor_delta(actor_id, "guard_release_until_tick", tick + 3))
			guard_requests.erase(actor_id)
		elif wants_guard and not bool(guard_actor.get("is_guarding", false)) \
				and tick >= int(guard_actor.get("guard_release_until_tick", 0)):
			command_deltas.append(_actor_delta(actor_id, "is_guarding", true))
			command_deltas.append(_actor_delta(actor_id, "guard_start_tick", tick))
			command_deltas.append(_actor_delta(actor_id, "guard_facing_x", int(guard_actor["facing_x"])))
			command_deltas.append(_actor_delta(actor_id, "guard_facing_y", int(guard_actor["facing_y"])))
	if not command_deltas.is_empty():
		if profile_enabled: _profile_add(profile, "command_prepare", profile_started_usec)
		profile_started_usec = Time.get_ticks_usec() if profile_enabled else 0
		state = _apply(state, command_deltas)
		if state.is_empty():
			return _failed("core reducer rejected command batch")
		if profile_enabled: _profile_add(profile, "command_batch_reduce", profile_started_usec)
	else:
		if profile_enabled: _profile_add(profile, "command_prepare", profile_started_usec)

	var offense_update := CivilResponse.offense_deltas(state, events, tick)
	if not offense_update["deltas"].is_empty() or not offense_update["transitions"].is_empty():
		state = _apply_response(state, offense_update)
		if state.is_empty():
			return _failed("response offense reducer rejected deltas")
	events.append_array(offense_update["events"])
	var participation_offenses := Participation.offense_deltas(state, events, tick)
	if not participation_offenses["deltas"].is_empty() or not participation_offenses["transitions"].is_empty():
		state = _apply_response(state, participation_offenses)
		if state.is_empty(): return _failed("participation offense reducer rejected deltas")
	events.append_array(participation_offenses["events"])

	# P2: collect all viable intents, then arbitrate once per destination cell.
	profile_started_usec = Time.get_ticks_usec() if profile_enabled else 0
	actor_ids = state["actors"].keys()
	actor_ids.sort()
	var intents_by_target: Dictionary = {}
	var intent_deltas: Array[WorldDelta] = []
	for actor_id in actor_ids:
		var actor: Dictionary = state["actors"][actor_id]
		if bool(actor.get("is_escaped", false)) or bool(actor["is_moving"]) \
				or Traversal.is_busy(actor) or Traversal.is_incapacitated(actor) or jump_requests.has(actor_id) \
				or not bool(actor["has_move_intent"]):
			continue
		if tick < int(actor.get("root_until_tick", 0)) or tick < int(actor.get("hard_cc_until_tick", 0)):
			intent_deltas.append_array(RtBattleReducer.clear_intent_deltas(actor_id))
			diagnostics.append("controlled actor %s cannot begin movement" % actor_id)
			continue
		var target: Array = [int(actor["intent_x"]), int(actor["intent_y"])]
		var target_key := RtGridRules.cell_key(target)
		var occupant: String = RtGridRules.occupant_at(state["occupancy"], target)
		var reservation: String = RtGridRules.reservation_at(state["move_reservations"], target)
		if not RtGridRules.can_walk_edge(state["board"],
				[int(actor["cell_x"]), int(actor["cell_y"])], target):
			intent_deltas.append_array(RtBattleReducer.clear_intent_deltas(actor_id))
			diagnostics.append("intent destination became illegal for %s" % actor_id)
			continue
		if not occupant.is_empty() and occupant != actor_id:
			intent_deltas.append_array(RtBattleReducer.clear_intent_deltas(actor_id))
			diagnostics.append("destination occupied for %s" % actor_id)
			continue
		if not reservation.is_empty() and reservation != actor_id:
			intent_deltas.append(RtBattleReducer.increment_wait_delta(actor_id, int(actor["move_wait_age"])))
			continue
		if not intents_by_target.has(target_key):
			intents_by_target[target_key] = []
		intents_by_target[target_key].append(actor_id)
	for jump_actor_id: String in jump_requests:
		var request: RtCommandDef = jump_requests[jump_actor_id]
		var link := Traversal.link_by_id(state["board"], String(request.payload["link_id"]))
		var key := RtGridRules.cell_key(link["to"])
		if not intents_by_target.has(key):
			intents_by_target[key] = []
		intents_by_target[key].append(jump_actor_id)
	if not intent_deltas.is_empty():
		state = _apply(state, intent_deltas)
		if state.is_empty():
			return _failed("core reducer rejected retained intent batch")
		intent_deltas.clear()

	var target_keys: Array = intents_by_target.keys()
	target_keys.sort()
	var winners: Array[String] = []
	for target_key in target_keys:
		var contenders: Array = intents_by_target[target_key]
		if jump_requests.is_empty():
			RtGridRules.sort_contenders(contenders, state["actors"])
		else:
			contenders.sort_custom(func(a: String, b: String) -> bool:
				var age_a := 0 if jump_requests.has(a) else int(state["actors"][a]["move_wait_age"])
				var age_b := 0 if jump_requests.has(b) else int(state["actors"][b]["move_wait_age"])
				return age_a > age_b if age_a != age_b else a < b)
		winners.append(String(contenders[0]))
		for loser_index in range(1, contenders.size()):
			var loser_id: String = contenders[loser_index]
			if jump_requests.has(loser_id):
				diagnostics.append("lightness landing reservation contest lost for %s" % loser_id)
				continue
			var loser: Dictionary = state["actors"][loser_id]
			intent_deltas.append(RtBattleReducer.increment_wait_delta(loser_id, int(loser["move_wait_age"])))
	if not intent_deltas.is_empty():
		state = _apply(state, intent_deltas)
		if state.is_empty():
			return _failed("core reducer rejected arbitration wait batch")
	if profile_enabled: _profile_add(profile, "movement_arbitration", profile_started_usec)

	profile_started_usec = Time.get_ticks_usec() if profile_enabled else 0
	winners.sort()
	var start_deltas: Array[WorldDelta] = []
	for actor_id in winners:
		if jump_requests.has(actor_id):
			var request: RtCommandDef = jump_requests[actor_id]
			var played := DeckRules.start_prepared_deltas(state, actor_id,
				String(request.payload["card_instance_id"]), "", request.request_id, String(request.payload["link_id"]))
			if not bool(played.get("ok", false)):
				return _failed(String(played.get("diagnostic", "winning lightness start failed")))
			start_deltas.append_array(played["deltas"])
			events.append(played["event"])
			continue
		var actor: Dictionary = state["actors"][actor_id]
		var intent: Array = [int(actor["intent_x"]), int(actor["intent_y"])]
		var started: Dictionary = RtBattleReducer.start_movement_deltas(state, actor_id, intent)
		if started.is_empty():
			continue
		start_deltas.append_array(started["deltas"])
		events.append(started["event"])
	if not start_deltas.is_empty():
		state = _apply(state, start_deltas)
		if state.is_empty():
			return _failed("core reducer rejected movement start batch")
	if profile_enabled: _profile_add(profile, "movement_start_batch", profile_started_usec)
	if profile_enabled: _profile_add(profile, "commands_and_movement", commands_started_usec)

	# P3-P5 (RT-04 slice): collect contact, advance released projectiles, batch damage.
	profile_started_usec = Time.get_ticks_usec() if profile_enabled else 0
	var hit_result: Dictionary = HitRules.resolve_tick(state, tick)
	if profile_enabled: _profile_add(profile, "hit_resolution", profile_started_usec)
	if not hit_result.get("ok", false):
		return _failed("hit/projectile tick failed")
	state = hit_result["state"]
	events.append_array(hit_result["events"])
	diagnostics.append_array(hit_result["diagnostics"])
	profile_started_usec = Time.get_ticks_usec() if profile_enabled else 0
	var objective_result: Dictionary = ObjectiveRules.resolve_tick(state, tick, hit_result["events"])
	if profile_enabled: _profile_add(profile, "objective_resolution", profile_started_usec)
	if not objective_result.get("ok", false):
		return _failed(String(objective_result.get("diagnostic", "objective processing failed")))
	state = objective_result["state"]
	events.append_array(objective_result["events"])
	if String(state["terminal_result"]).is_empty() \
			and tick + 1 >= int(state.get("combat_tick_limit", 2147483647)):
		state = _apply(state, [_delta("terminal_result", "set", "timeout")])
		if state.is_empty():
			return _failed("core reducer rejected timeout result")
		events.append({"kind": "battle_finished", "tick": tick, "result": "timeout"})
	if not String(state["terminal_result"]).is_empty():
		state = _finish_terminal_support(state)
		if state.is_empty():
			return _failed("terminal support cleanup failed")
	if WalkCommit.is_enabled(state["board"]) and not String(state["terminal_result"]).is_empty():
		var walk_cleanup := _settle_terminal_walks(state)
		if not bool(walk_cleanup.get("ok", false)):
			return _failed("terminal ordinary movement cleanup failed")
		state = walk_cleanup["state"]
		events.append_array(walk_cleanup["events"])
	if Traversal.is_enabled(state["board"]) and not String(state["terminal_result"]).is_empty():
		var first_result := String(state["terminal_result"])
		var cleanup := _settle_grounded_traversals(state)
		if not bool(cleanup.get("ok", false)):
			return _failed(String(cleanup.get("diagnostic", "terminal lightness cleanup failed")))
		state = cleanup["state"]
		events.append_array(cleanup["events"])
		if Traversal.has_airborne(state):
			state = _apply(state, [_delta("pending_terminal_result", "set", first_result),
				_delta("terminal_result", "set", "")])
			var retained_events: Array[Dictionary] = []
			for event: Dictionary in events:
				if String(event.get("kind", "")) != "battle_finished":
					retained_events.append(event)
			events = retained_events
			events.append({"kind": "battle_terminal_pending", "tick": tick, "result": first_result})

	state = _apply(state, [_delta("combat_tick", "add", 1)])
	if state.is_empty():
		return _failed("core reducer rejected tick advance")
	return {"ok": true, "state": state, "events": events, "diagnostics": diagnostics,
		"policy_trace": policy_trace}


static func _finish_terminal_support(state: Dictionary) -> Dictionary:
	var deltas := ActionRules.finish_terminal_support_deltas(state)
	for actor_id: String in state["actors"]:
		if state["actors"][actor_id].get("action_support_kind", "") == "self_shield":
			deltas.append_array(DeckRules.finish_action_deltas(state, actor_id, "terminal"))
	return _apply(state, deltas) if not deltas.is_empty() else state


static func _profile_add(profile: Variant, stage: String, started_usec: int) -> void:
	if typeof(profile) != TYPE_DICTIONARY:
		return
	var samples: Array = profile.get(stage, [])
	samples.append(float(Time.get_ticks_usec() - started_usec) / 1000.0)
	profile[stage] = samples


static func _spawn_due_reinforcements(current_state: Dictionary, tick: int) -> Dictionary:
	var state := current_state
	var events: Array[Dictionary] = []
	var queue: Array = state.get("reinforcement_queue", []).duplicate(true)
	if queue.is_empty():
		return {"ok": true, "state": state, "events": events}
	var ruleset: RtRulesetDef = RulesetDef.from_dict(state["ruleset"])
	if ruleset == null:
		return {"ok": false, "state": {}, "events": [], "diagnostic": "could not restore reinforcement ruleset"}
	var rulesets: Dictionary = {ruleset.id: ruleset}
	var skills: Dictionary = {}
	for skill_id in state["skills"]:
		skills[String(skill_id)] = RtSkillDefScript.from_dict(state["skills"][skill_id], ruleset)
	var decks: Dictionary = {}
	for deck_id in state["decks"]:
		decks[String(deck_id)] = DeckDef.from_dict(state["decks"][deck_id], rulesets, skills)
	for wave_id_value in queue:
		var wave_id := String(wave_id_value)
		var wave: Dictionary = state["reinforcement_waves"][wave_id]
		if int(wave["at_tick"]) > tick:
			break
		var blocked_unit := ""
		var blocked_cell: Array = []
		for unit in wave["units"]:
			var unit_id := String(unit["unit_id"])
			var cell: Array = unit["cell"]
			if state["actors"].has(unit_id) or not RtGridRules.is_walkable(state["board"], cell) \
					or not RtGridRules.occupant_at(state["occupancy"], cell).is_empty() \
					or not RtGridRules.reservation_at(state["move_reservations"], cell).is_empty():
				blocked_unit = unit_id
				blocked_cell = cell.duplicate()
				break
		if not blocked_unit.is_empty():
			events.append({"kind": "reinforcement_deferred", "tick": tick,
				"scheduled_tick": int(wave["at_tick"]), "wave_id": wave_id,
				"unit_id": blocked_unit, "cell": blocked_cell})
			break
		var deltas: Array[WorldDelta] = []
		var dictionary_inserts: Array[Dictionary] = []
		var spawned: Array[String] = []
		for unit in wave["units"]:
			var built: Dictionary = ActorStateFactory.build(unit, decks, skills,
				String(state["battle_id"]), int(state.get("world_seed", 0)), ruleset)
			if not built.get("ok", false):
				return {"ok": false, "state": {}, "events": [],
					"diagnostic": String(built.get("diagnostic", "reinforcement actor construction failed"))}
			var actor: Dictionary = built["actor"]
			var deck_state: Dictionary = actor["deck_state"]
			var candidates: Array = deck_state["candidates"].duplicate()
			var select_count: int = mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
			var selected: Array = candidates.slice(0, select_count)
			deck_state["prepared"] = selected.duplicate()
			deck_state["discard"] = candidates.slice(select_count)
			deck_state["candidates"] = []
			actor["deck_state"] = deck_state
			var actor_id := String(unit["unit_id"])
			dictionary_inserts.append({"target_path": "actors", "key": actor_id, "value": actor})
			deltas.append(_delta("occupancy", "append", String(built["occupancy"])))
			spawned.append(actor_id)
		var remove_wave := _delta("reinforcement_queue", "remove", wave_id)
		deltas.append(remove_wave)
		state = _apply_with_inserts(state, deltas, dictionary_inserts)
		if state.is_empty():
			return {"ok": false, "state": {}, "events": [], "diagnostic": "reinforcement reducer rejected spawn"}
		events.append({"kind": "reinforcements_spawned", "tick": tick,
			"scheduled_tick": int(wave["at_tick"]), "wave_id": wave_id, "unit_ids": spawned})
	return {"ok": true, "state": state, "events": events}


static func _finish_traversal_cards(state: Dictionary, actor_ids: Array) -> Dictionary:
	var deltas: Array[WorldDelta] = []
	for actor_id: String in actor_ids:
		deltas.append_array(DeckRules.finish_action_deltas(state, actor_id, "lightness_finished"))
		deltas.append_array(ActionRules.finish_foreground_window_deltas(state, actor_id))
	if not deltas.is_empty():
		state = _apply(state, deltas)
	return state


static func _advance_traversal(state: Dictionary, tick: int) -> Dictionary:
	var update := Traversal.advance_deltas(state, tick)
	if not bool(update.get("ok", false)):
		return update
	if not update["deltas"].is_empty():
		state = _apply(state, update["deltas"])
		if state.is_empty():
			return {"ok": false, "diagnostic": "lightness boundary reducer rejected deltas"}
	var events: Array[Dictionary] = update["events"]
	for actor_id: String in update["downed_actor_ids"]:
		var downed := RtBattleReducer.down_actor(state, actor_id, tick)
		if typeof(downed.get("state", null)) != TYPE_DICTIONARY:
			return {"ok": false, "diagnostic": "lightness landing downing failed"}
		state = downed["state"]
		events.append_array(downed["events"])
	state = _finish_traversal_cards(state, update["finished_actor_ids"])
	if state.is_empty():
		return {"ok": false, "diagnostic": "lightness completion card/window reducer failed"}
	return {"ok": true, "state": state, "events": events}


static func _settle_grounded_traversals(state: Dictionary) -> Dictionary:
	var events: Array[Dictionary] = []
	var finished: Array[String] = []
	var ids: Array = state["actors"].keys()
	ids.sort()
	for actor_id: String in ids:
		var phase := String(state["actors"][actor_id].get("lightness_phase", "idle"))
		if phase == "startup":
			var cancelled := RtBattleReducer.cancel_lightness_startup(state, actor_id, "battle_terminal")
			if not bool(cancelled.get("ok", false)):
				return {"ok": false, "diagnostic": cancelled.get("diagnostic", "terminal startup cancellation failed")}
			state = cancelled["state"]
			events.append(cancelled["event"])
			finished.append(actor_id)
		elif phase == "recovery":
			state = _apply(state, [_actor_delta(actor_id, "lightness_phase", "idle"),
				_actor_delta(actor_id, "action_id", "")])
			finished.append(actor_id)
			events.append({"kind": "lightness_terminal_cleanup", "actor_id": actor_id,
				"tick": int(state["combat_tick"])})
	state = _finish_traversal_cards(state, finished)
	return {"ok": not state.is_empty(), "state": state, "events": events}


## First result cancels ordinary motion at its last authoritative cell. This is
## midpoint-only: old terminal traces retain their exact historical behavior.
static func _settle_terminal_walks(state: Dictionary) -> Dictionary:
	var events: Array[Dictionary] = []
	if not WalkCommit.is_enabled(state.get("board", {})):
		return {"ok": true, "state": state, "events": events}
	var ids: Array = state["actors"].keys()
	ids.sort()
	for actor_id: String in ids:
		if not bool(state["actors"][actor_id]["is_moving"]):
			continue
		var cancelled := RtBattleReducer.cancel_movement(state, actor_id, "battle_terminal")
		if typeof(cancelled.get("state", null)) != TYPE_DICTIONARY:
			return {"ok": false, "state": {}, "events": []}
		state = cancelled["state"]
		if not cancelled["event"].is_empty():
			events.append(cancelled["event"])
	return {"ok": true, "state": state, "events": events}


## First provisional result is pinned; only already released rays and airborne
## commitments drain. No policy, draft, regeneration, spawn, or new action runs.
static func _step_terminal_traversal(state: Dictionary) -> Dictionary:
	var tick := int(state["combat_tick"])
	var first_result := String(state["pending_terminal_result"])
	var walk_cleanup := _settle_terminal_walks(state)
	if not bool(walk_cleanup.get("ok", false)):
		return _failed("pending-terminal ordinary movement cleanup failed")
	state = walk_cleanup["state"]
	state = _apply(state, [_delta("spatial_tick", "set", tick)])
	var advanced := _advance_traversal(state, tick)
	if not bool(advanced.get("ok", false)):
		return _failed(String(advanced.get("diagnostic", "terminal lightness advance failed")))
	state = advanced["state"]
	var events: Array[Dictionary] = advanced["events"]
	events.append_array(walk_cleanup["events"])
	# Suppress a second outcome computation while resolving existing rays.
	state = _apply(state, [_delta("terminal_result", "set", first_result)])
	var hit := HitRules.resolve_tick(state, tick, false)
	if not bool(hit.get("ok", false)):
		return _failed("pending-terminal projectile tick failed")
	state = hit["state"]
	events.append_array(hit["events"])
	if Traversal.has_airborne(state) or not (state["projectiles"] as Array).is_empty():
		state = _apply(state, [_delta("terminal_result", "set", "")])
	else:
		var cleanup := _settle_grounded_traversals(state)
		if not bool(cleanup.get("ok", false)):
			return _failed("pending-terminal grounded traversal cleanup failed")
		state = cleanup["state"]
		events.append_array(cleanup["events"])
		state = _apply(state, [_delta("pending_terminal_result", "set", "")])
		events.append({"kind": "battle_finished", "tick": tick, "result": first_result})
	state = _apply(state, [_delta("combat_tick", "add", 1)])
	if state.is_empty():
		return _failed("pending-terminal tick reducer failed")
	return {"ok": true, "state": state, "events": events, "diagnostics": hit.get("diagnostics", []),
		"policy_trace": {"evaluation_deltas": [], "policy_commands": []}}


static func _step_terminal_projectiles(state: Dictionary) -> Dictionary:
	var tick := int(state["combat_tick"])
	var walk_cleanup := _settle_terminal_walks(state)
	if not bool(walk_cleanup.get("ok", false)):
		return _failed("terminal projectile ordinary movement cleanup failed")
	state = walk_cleanup["state"]
	if Traversal.is_enabled(state["board"]) or WalkCommit.is_enabled(state["board"]):
		state = _apply(state, [_delta("spatial_tick", "set", tick)])
	var result: Dictionary = HitRules.resolve_tick(state, tick, false)
	if not result.get("ok", false):
		return _failed("terminal projectile tick failed")
	state = result["state"]
	var events: Array[Dictionary] = walk_cleanup["events"]
	events.append_array(result["events"])
	var ticked := _apply(state, [_delta("combat_tick", "add", 1)])
	if ticked.is_empty():
		return _failed("core reducer rejected terminal projectile tick")
	return {"ok": true, "state": ticked, "events": events,
		"diagnostics": ["battle is terminal; resolving outstanding released projectiles only"]}


## A voluntary loss is an explicit player command, including during a draft.
## It preempts other commands at this boundary, then advances only projectiles
## already released. The marker is reducer-owned evidence for world projection.
static func _try_surrender(state: Dictionary, raw_commands: Array) -> Dictionary:
	if Traversal.is_enabled(state.get("board", {})):
		for candidate: Dictionary in state["actors"].values():
			if Traversal.is_busy(candidate):
				return {"accepted": false}
	if String(state.get("objective", "")) != "defeat" \
			or typeof(state.get("actors", null)) != TYPE_DICTIONARY \
			or (state["actors"] as Dictionary).size() != 2 \
			or not (state.get("reinforcement_queue", []) as Array).is_empty() \
			or state.has("terminal_surrender_actor_id"):
		return {"accepted": false}
	var candidates: Array[RtCommandDef] = []
	for raw: Variant in raw_commands:
		if typeof(raw) != TYPE_DICTIONARY \
				or String((raw as Dictionary).get("kind", "")) != "surrender":
			continue
		var command: RtCommandDef = CommandDef.from_dict(raw)
		if command != null:
			candidates.append(command)
	candidates.sort_custom(func(left: RtCommandDef, right: RtCommandDef) -> bool:
		if left.actor_id != right.actor_id:
			return left.actor_id < right.actor_id
		if left.seq != right.seq:
			return left.seq < right.seq
		return left.request_id < right.request_id)
	var tick := int(state["combat_tick"])
	for command: RtCommandDef in candidates:
		if command.source != "manual" or command.battle_id != String(state["battle_id"]) \
				or command.delivery_tick != tick or not state["actors"].has(command.actor_id):
			continue
		var actor: Dictionary = state["actors"][command.actor_id]
		if String(actor.get("side", "")) != "player" or bool(actor.get("is_downed", false)) \
				or bool(actor.get("is_escaped", false)) \
				or int(actor.get("stats", {}).get("hp", 0)) < 1 \
				or command.seq <= int(actor.get("last_command_seq", -1)):
			continue
		var other_is_enemy := false
		for other_id: Variant in state["actors"]:
			if String(other_id) != command.actor_id:
				var other: Dictionary = state["actors"][other_id]
				other_is_enemy = String(other.get("side", "")) == "enemy" \
					and not bool(other.get("is_downed", false)) \
					and int(other.get("stats", {}).get("hp", 0)) > 0
		if not other_is_enemy:
			continue
		var deltas: Array[WorldDelta] = [
			_actor_delta(command.actor_id, "last_command_seq", command.seq),
			_delta("terminal_result", "set", "surrender"),
			_delta("terminal_surrender_actor_id", "set", command.actor_id),
			_delta("terminal_surrender_command_seq", "set", command.seq),
			_delta("terminal_surrender_request_id", "set", command.request_id),
			_delta("terminal_surrender_tick", "set", tick),
		]
		var terminal: Dictionary = _apply(state, deltas)
		if terminal.is_empty():
			return {"accepted": true, "result": _failed("core reducer rejected surrender")}
		terminal = _finish_terminal_support(terminal)
		if terminal.is_empty():
			return {"accepted": true, "result": _failed("surrender support cleanup failed")}
		var had_projectiles := not (terminal["projectiles"] as Array).is_empty()
		var drained := _step_terminal_projectiles(terminal)
		if not bool(drained.get("ok", false)):
			return {"accepted": true, "result": drained}
		var events: Array[Dictionary] = [
			{"kind": "actor_surrendered", "tick": tick, "actor_id": command.actor_id,
				"request_id": command.request_id},
			{"kind": "battle_finished", "tick": tick, "result": "surrender"},
		]
		events.append_array(drained["events"])
		return {"accepted": true, "result": {"ok": true, "state": drained["state"],
			"events": events, "diagnostics": drained["diagnostics"] if had_projectiles else [],
			"policy_trace": {"evaluation_deltas": [], "policy_commands": []}}}
	return {"accepted": false}


static func _step_draft(state: Dictionary, raw_commands: Array) -> Dictionary:
	var commands: Array[RtCommandDef] = []
	var diagnostics: Array[String] = []
	for raw in raw_commands:
		var command: RtCommandDef = CommandDef.from_dict(raw)
		if command == null:
			diagnostics.append("invalid command envelope")
		elif command.kind == "draft_commit":
			commands.append(command)
		else:
			diagnostics.append("only draft_commit is accepted during draft")
	commands.sort_custom(func(left: RtCommandDef, right: RtCommandDef) -> bool:
		if left.actor_id != right.actor_id:
			return left.actor_id < right.actor_id
		if left.seq != right.seq:
			return left.seq < right.seq
		return left.request_id < right.request_id)
	var events: Array[Dictionary] = []
	for command in commands:
		if command.battle_id != state["battle_id"] or command.delivery_tick != int(state["combat_tick"]) \
				or not state["actors"].has(command.actor_id):
			diagnostics.append("stale or foreign draft command %s" % command.request_id)
			continue
		var actor: Dictionary = state["actors"][command.actor_id]
		if command.seq <= int(actor["last_command_seq"]):
			diagnostics.append("non-increasing command seq for %s" % command.actor_id)
			continue
		var accepted: Dictionary = DeckRules.commit_draft_deltas(state, command.actor_id,
			command.payload["card_instance_ids"])
		var seq_delta := _actor_delta(command.actor_id, "last_command_seq", command.seq)
		var batch: Array[WorldDelta] = [seq_delta]
		if accepted.get("ok", false):
			batch.append_array(accepted["deltas"])
			events.append_array(accepted["events"])
		else:
			diagnostics.append(String(accepted.get("diagnostic", "draft rejected")))
		state = _apply(state, batch)
		if state.is_empty():
			return _failed("core reducer rejected draft transaction")
	return {"ok": true, "state": state, "events": events, "diagnostics": diagnostics}


static func _actor_delta(actor_id: String, field: String, value: Variant) -> WorldDelta:
	return _delta("actors.%s.%s" % [actor_id, field], "set", value)


static func _recover_qi_deltas(state: Dictionary, tick: int) -> Dictionary:
	var deltas: Array[WorldDelta] = []
	var events: Array[Dictionary] = []
	var ruleset: Dictionary = state.get("ruleset", {})
	var interval := int(ruleset.get("qi_regen_interval_ticks", 0))
	var amount := int(ruleset.get("qi_regen_amount", 0))
	if interval <= 0 or amount <= 0 or tick <= 0 or tick % interval != 0:
		return {"deltas": deltas, "events": events}
	var actor_ids: Array = state["actors"].keys()
	actor_ids.sort()
	for actor_id_value in actor_ids:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		if bool(actor.get("is_downed", false)) or bool(actor.get("is_escaped", false)) or Traversal.is_incapacitated(actor):
			continue
		var current_qi := int(actor["stats"].get("qi", 0))
		var cap := mini(int(actor["stats"].get("qi_max", 0)), int(ruleset.get("qi_cap", 0)))
		var new_qi := mini(cap, current_qi + amount)
		if new_qi <= current_qi:
			continue
		deltas.append(WorldDelta.from_dict({"target_path": "actors.%s.stats.qi" % actor_id,
			"op": "set", "value": new_qi, "source_system": "combat_rt_lab",
			"reason": "versioned Qi recovery"}))
		events.append({"kind": "qi_regenerated", "actor_id": actor_id,
			"tick": tick, "amount": new_qi - current_qi, "qi": new_qi})
	return {"deltas": deltas, "events": events}


static func _legacy_turn_effect_deltas(state: Dictionary, tick: int) -> Dictionary:
	var deltas: Array[WorldDelta] = []
	var events: Array[Dictionary] = []
	var ruleset: Dictionary = state.get("ruleset", {})
	var interval := int(ruleset.get("legacy_turn_ticks", 0))
	if interval <= 0 or tick <= 0 or tick % interval != 0:
		return {"ok": true, "deltas": deltas, "events": events, "diagnostic": ""}
	var actor_ids: Array = state.get("actors", {}).keys()
	actor_ids.sort()
	for actor_id_value in actor_ids:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		if bool(actor.get("is_downed", false)) or bool(actor.get("is_escaped", false)) or Traversal.is_incapacitated(actor):
			continue
		if actor.has("qi_regen_per_legacy_turn"):
			var amount := int(actor["qi_regen_per_legacy_turn"])
			var stats: Dictionary = actor.get("stats", {})
			var current_qi := int(stats.get("qi", -1))
			var qi_max := mini(int(stats.get("qi_max", -1)), int(ruleset.get("qi_cap", -1)))
			if amount < 0 or current_qi < 0 or qi_max < 0:
				return {"ok": false, "deltas": [], "events": [],
					"diagnostic": "actor '%s' has an invalid source-turn Qi profile or resource" % actor_id}
			var new_qi := mini(qi_max, current_qi + amount)
			if new_qi > current_qi:
				deltas.append(WorldDelta.from_dict({"target_path": "actors.%s.stats.qi" % actor_id,
					"op": "set", "value": new_qi, "source_system": "combat_rt_lab",
					"reason": "source per-legacy-turn Qi regeneration candidate"}))
				events.append({"kind": "qi_regenerated", "actor_id": actor_id, "tick": tick,
					"amount": new_qi - current_qi, "qi": new_qi,
					"source": "legacy_turn_source_candidate_v1"})
		if actor.has("control_toughness_profile"):
			var profile: Dictionary = actor["control_toughness_profile"]
			var current_meter := int(actor.get("control_toughness_meter", -1))
			var decay := int(profile.get("decay_per_legacy_turn", -1))
			if current_meter < 0 or decay < 0:
				return {"ok": false, "deltas": [], "events": [],
					"diagnostic": "actor '%s' has an invalid control-toughness state" % actor_id}
			var new_meter := maxi(0, current_meter - decay)
			if new_meter != current_meter:
				deltas.append(WorldDelta.from_dict({"target_path": "actors.%s.control_toughness_meter" % actor_id,
					"op": "set", "value": new_meter, "source_system": "combat_rt_lab",
					"reason": "source per-legacy-turn control toughness decay candidate"}))
				events.append({"kind": "control_toughness_decayed", "actor_id": actor_id,
					"source_status_id": String(profile.get("source_status_id", "")), "tick": tick,
					"meter_before": current_meter, "meter_after": new_meter,
					"decay": decay, "interval_ticks": interval})
	return {"ok": true, "deltas": deltas, "events": events, "diagnostic": ""}


static func _delta(path: String, operation: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": operation, "value": value,
		"source_system": "combat_rt_lab", "reason": "RT-03 movement"})


static func _apply_response(state: Dictionary, update: Dictionary) -> Dictionary:
	if update["deltas"].is_empty() and update["transitions"].is_empty():
		return state
	var result: Variant = Reducer.apply_with_dictionary_transitions(state, update["deltas"], update["transitions"])
	return result if typeof(result) == TYPE_DICTIONARY else {}


static func _apply(state: Dictionary, deltas: Array[WorldDelta]) -> Dictionary:
	var result: Variant = Reducer.apply(state, deltas)
	return result if typeof(result) == TYPE_DICTIONARY else {}


static func _apply_with_inserts(state: Dictionary, deltas: Array[WorldDelta],
		inserts: Array[Dictionary]) -> Dictionary:
	var result: Variant = Reducer.apply_with_dictionary_inserts(state, deltas, inserts)
	return result if typeof(result) == TYPE_DICTIONARY else {}


static func _failed(reason: String) -> Dictionary:
	push_error("RtBattleStep: " + reason)
	return {"ok": false, "state": {}, "events": [], "diagnostics": [reason]}
