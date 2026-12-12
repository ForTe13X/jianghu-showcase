class_name RtDeckRules
extends RefCounted

const Traversal = preload("res://labs/combat_rt_lab/runtime/rt_traversal_rules.gd")
## Per-actor card lifecycle. Mutations are WorldDelta batches; each instance occupies one container.

const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const SupportRules = preload("res://labs/combat_rt_lab/runtime/rt_support_rules.gd")
const RtSkillDefScript = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const RulesetDef = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const TargetConditionRules = preload("res://labs/combat_rt_lab/runtime/rt_target_condition_rules.gd")
const RngServiceScript = preload("res://core/rng_service.gd")
const CONTAINERS := ["draw", "candidates", "prepared", "in_flight", "discard", "exhaust"]
const DISCARD_RECOVERY_TICKS := 6


static func initialize_actor(deck: RtDeckDef, skills: Dictionary, battle_id: String,
		actor_id: String, world_seed: int, ruleset: RtRulesetDef) -> Dictionary:
	if deck == null or ruleset == null or deck.cards.is_empty():
		return {"ok": false, "diagnostic": "actor deck or ruleset is unavailable"}
	var seed_name := "combat_rt_v1|%s|%s|%s|%d" % [battle_id, actor_id, deck.id, ruleset.version]
	var actor_seed: int = RngServiceScript._derive_seed(world_seed, seed_name)
	var stream: RngStream = RngServiceScript.new(actor_seed).stream("battle")
	if stream == null:
		return {"ok": false, "diagnostic": "could not create actor deck stream"}
	# Effects use a derived independent stream so proc rolls never shift deck shuffles.
	var effect_seed: int = RngServiceScript._derive_seed(world_seed, seed_name + "|effects")
	var effect_stream: RngStream = RngServiceScript.new(effect_seed).stream("battle")
	if effect_stream == null:
		return {"ok": false, "diagnostic": "could not create actor effect stream"}
	var hit_seed_text := ""
	var hit_cursor_text := ""
	if ruleset.hit_chance_policy == "legacy_skill_evasion_v1":
		var hit_seed: int = RngServiceScript._derive_seed(world_seed, seed_name + "|hit_chance_v1")
		var hit_stream: RngStream = RngServiceScript.new(hit_seed).stream("battle")
		if hit_stream == null:
			return {"ok": false, "diagnostic": "could not create actor hit-chance stream"}
		hit_seed_text = str(hit_seed)
		hit_cursor_text = str(hit_stream.cursor())
	var all_cards: Dictionary = {}
	var skill_by_instance: Dictionary = {}
	var rarity_by_instance: Dictionary = {}
	var target_policy_by_instance: Dictionary = {}
	var target_conditions_by_instance: Dictionary = {}
	for card in deck.cards:
		var instance_id: String = String(card["instance_id"])
		var skill_id: String = String(card["skill_id"])
		if not skills.has(skill_id):
			return {"ok": false, "diagnostic": "deck card references a missing skill"}
		all_cards[instance_id] = true
		skill_by_instance[instance_id] = skill_id
		rarity_by_instance[instance_id] = String(skills[skill_id].rarity)
		if card.has("target_policy"):
			target_policy_by_instance[instance_id] = String(card["target_policy"])
		if not (card.get("conditions", []) as Array).is_empty():
			target_conditions_by_instance[instance_id] = card["conditions"].duplicate(true)
	var shuffled: Array = stream.shuffle_sorted_keys(all_cards)
	var core_id: String = deck.opening_core_instance_id
	shuffled.erase(core_id)
	var offers: Array[String] = [core_id]
	var draw: Array[String] = []
	for index in shuffled.size():
		if index < ruleset.draft_offer_size - 1:
			offers.append(String(shuffled[index]))
		else:
			draw.append(String(shuffled[index]))
	var deck_state := {"draw": draw, "candidates": offers,
		"prepared": [], "in_flight": [], "discard": [], "exhaust": [],
		"all_instances": deck.cards.map(func(card: Dictionary) -> String: return String(card["instance_id"])),
		"skill_by_instance": skill_by_instance, "rarity_by_instance": rarity_by_instance}
	if not target_policy_by_instance.is_empty():
		deck_state["target_policy_by_instance"] = target_policy_by_instance
	if not target_conditions_by_instance.is_empty():
		deck_state["target_conditions_by_instance"] = target_conditions_by_instance
	for skill_id_value in skill_by_instance.values():
		var skill_id := String(skill_id_value)
		var skill: RtSkillDef = skills[skill_id]
		if skill.cooldown_action_windows > 0:
			deck_state["skill_cooldown_windows"] = []
			break
	var result := {"ok": true, "deck_state": deck_state,
		"rng_seed": str(actor_seed), "rng_cursor": str(stream.cursor()),
		"effect_rng_seed": str(effect_seed), "effect_rng_cursor": str(effect_stream.cursor()),
		"opening_core_instance_id": core_id}
	if not hit_seed_text.is_empty():
		result["hit_rng_seed"] = hit_seed_text
		result["hit_rng_cursor"] = hit_cursor_text
	return result


static func commit_draft_deltas(state: Dictionary, actor_id: String, selected_instances: Array) -> Dictionary:
	if not state["actors"].has(actor_id):
		return _rejected("unknown draft actor")
	var pending: Array = state.get("draft_pending_actors", [])
	if not pending.has(actor_id):
		return _rejected("actor has no open draft")
	var deck_state: Dictionary = state["actors"][actor_id]["deck_state"]
	var candidates: Array = deck_state["candidates"].duplicate()
	var maximum: int = mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
	if selected_instances.size() > maximum:
		return _rejected("draft may select at most %d available cards" % maximum)
	if deck_state["prepared"].size() + selected_instances.size() > int(state["ruleset"]["prepared_limit"]):
		return _rejected("prepared queue limit would be exceeded")
	var selected: Array[String] = []
	var seen: Dictionary = {}
	for instance_value in selected_instances:
		var instance_id := String(instance_value)
		if not candidates.has(instance_id) or seen.has(instance_id):
			return _rejected("draft selection must contain unique offered instances")
		seen[instance_id] = true
		selected.append(instance_id)
	var deltas: Array[WorldDelta] = _replace_array_deltas("actors.%s.deck_state.candidates" % actor_id,
		candidates, [])
	var prepared: Array = deck_state["prepared"].duplicate()
	var discard: Array = deck_state["discard"].duplicate()
	for instance_id in selected:
		prepared.append(instance_id)
		deltas.append(_delta("actors.%s.deck_state.prepared" % actor_id, "append", instance_id))
	var unselected: Array[String] = []
	for instance_id in candidates:
		if not seen.has(instance_id):
			unselected.append(String(instance_id))
			discard.append(instance_id)
			deltas.append(_delta("actors.%s.deck_state.discard" % actor_id, "append", instance_id))
	deltas.append(_delta("draft_pending_actors", "remove", actor_id))
	var remaining: Array = pending.duplicate()
	remaining.erase(actor_id)
	var events: Array[Dictionary] = [{"kind": "draft_committed", "actor_id": actor_id,
		"selected": selected.duplicate(), "discarded": unselected.duplicate()}]
	if remaining.is_empty():
		deltas.append(_delta("phase", "set", "action"))
		deltas.append(_delta("next_draft_tick", "set",
			int(state["combat_tick"]) + int(state["ruleset"]["draft_period_ticks"])))
		events.append({"kind": "draft_closed", "tick": int(state["combat_tick"])})
	return {"ok": true, "deltas": deltas, "events": events}


static func open_round_draft_deltas(state: Dictionary, tick: int) -> Dictionary:
	var deltas: Array[WorldDelta] = []
	var events: Array[Dictionary] = []
	var pending: Array[String] = []
	var actor_ids: Array = state["actors"].keys()
	actor_ids.sort()
	for actor_id_value in actor_ids:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		if bool(actor["is_downed"]) or bool(actor.get("is_escaped", false)):
			continue
		var deck_state: Dictionary = actor["deck_state"]
		var candidates: Array[String] = []
		var draw: Array[String] = []
		var discard: Array[String] = []
		for instance_id in deck_state["draw"]:
			draw.append(String(instance_id))
		for instance_id in deck_state["discard"]:
			discard.append(String(instance_id))
		for instance_id in deck_state["prepared"]:
			discard.append(String(instance_id))
		var working_rng: Dictionary = {"seed": String(actor["deck_rng_seed"]),
			"cursor": String(actor["deck_rng_cursor"])}
		var offer_limit: int = int(state["ruleset"]["draft_offer_size"])
		var rng_advanced := false
		while candidates.size() < offer_limit:
			if draw.is_empty():
				if discard.is_empty():
					break
				var stream: RngStream = _restored_stream(working_rng)
				if stream == null:
					return {"ok": false, "diagnostic": "actor deck cursor is invalid"}
				var discard_map: Dictionary = {}
				for instance_id in discard:
					discard_map[instance_id] = true
				var shuffled_discard: Array = stream.shuffle_sorted_keys(discard_map)
				draw.clear()
				for shuffled_instance in shuffled_discard:
					draw.append(String(shuffled_instance))
				discard.clear()
				working_rng["cursor"] = str(stream.cursor())
				rng_advanced = true
			var instance_id: String = String(draw.pop_front())
			candidates.append(String(instance_id))
		var actor_path := "actors.%s.deck_state." % actor_id
		var old_candidates: Array = deck_state["candidates"]
		if not old_candidates.is_empty():
			return {"ok": false, "diagnostic": "cannot open a draft while candidates remain"}
		# Return unused prepared cards first, then perform all draw/discard transfers.
		deltas.append_array(_replace_array_deltas(actor_path + "prepared", deck_state["prepared"], []))
		# The projected discard includes old discard followed by prepared cards. Rebuild both sides.
		deltas.append_array(_replace_array_deltas(actor_path + "discard", deck_state["discard"], discard))
		deltas.append_array(_replace_array_deltas(actor_path + "draw", deck_state["draw"], draw))
		deltas.append_array(_replace_array_deltas(actor_path + "candidates", deck_state["candidates"], candidates))
		if rng_advanced:
			deltas.append(_delta("actors.%s.deck_rng_cursor" % actor_id, "set", working_rng["cursor"]))
		for instance_id in candidates:
			pending.append(actor_id)
			break
		if not candidates.is_empty():
			events.append({"kind": "draft_offered", "actor_id": actor_id, "tick": tick,
				"candidate_instances": candidates.duplicate()})
	if not pending.is_empty():
		deltas.append(_delta("phase", "set", "draft"))
		deltas.append_array(_replace_array_deltas("draft_pending_actors",
			state.get("draft_pending_actors", []), pending))
		events.append({"kind": "draft_opened", "tick": tick, "actors": pending.duplicate()})
	else:
		deltas.append(_delta("next_draft_tick", "set", tick + int(state["ruleset"]["draft_period_ticks"])))
	return {"ok": true, "deltas": deltas, "events": events}


static func start_prepared_deltas(state: Dictionary, actor_id: String, instance_id: String,
		target_id: String, request_id: String, link_id: String = "") -> Dictionary:
	if not link_id.is_empty():
		if not target_id.is_empty():
			return _rejected("lightness link and actor target are mutually exclusive")
		var preview := preview_lightness(state, actor_id, instance_id, link_id)
		if not bool(preview.get("ok", false)):
			return preview
		var skill_id := String(state["actors"][actor_id]["deck_state"]["skill_by_instance"][instance_id])
		var skill: RtSkillDef = RtSkillDefScript.from_dict(state["skills"][skill_id], RulesetDef.from_dict(state["ruleset"]))
		var started := Traversal.start_deltas(state, actor_id, skill, link_id, request_id)
		if not bool(started.get("ok", false)):
			return started
		var lightness_deltas: Array[WorldDelta] = started["deltas"]
		lightness_deltas.append(_delta("actors.%s.action_card_instance_id" % actor_id, "set", instance_id))
		lightness_deltas.append(_delta("actors.%s.deck_state.prepared" % actor_id, "remove", instance_id))
		lightness_deltas.append(_delta("actors.%s.deck_state.in_flight" % actor_id, "append", instance_id))
		return {"ok": true, "deltas": lightness_deltas, "event": started["event"], "card_instance_id": instance_id}
	if not state["actors"].has(actor_id):
		return _rejected("unknown card actor")
	var actor: Dictionary = state["actors"][actor_id]
	var deck_state: Dictionary = actor["deck_state"]
	var prepared: Array = deck_state["prepared"]
	if prepared.is_empty() or String(prepared[0]) != instance_id:
		return _rejected("only the prepared queue head can start")
	if not String(target_id).is_empty() and not state["actors"].has(target_id):
		return _rejected("unknown card target")
	var skill_id: String = String(deck_state["skill_by_instance"].get(instance_id, ""))
	if skill_id.is_empty() or not state["skills"].has(skill_id):
		return _rejected("card skill definition is missing")
	var skill: RtSkillDef = RtSkillDefScript.from_dict(state["skills"][skill_id],
		RulesetDef.from_dict(state["ruleset"]))
	if skill == null:
		return _rejected("card skill definition failed validation")
	var resolved_target := target_id
	if resolved_target.is_empty() and skill.shape == "self":
		resolved_target = actor_id
	if resolved_target.is_empty():
		return _rejected("card requires an explicit target")
	var conditions_by_instance: Dictionary = deck_state.get("target_conditions_by_instance", {})
	var conditions: Variant = conditions_by_instance.get(instance_id, [])
	if not TargetConditionRules.matches(conditions, state["actors"][resolved_target]):
		return _rejected("card target does not satisfy its source conditions")
	var started: Dictionary = ActionRules.start_skill_deltas(state, actor_id, resolved_target, request_id, skill)
	if started["deltas"].is_empty():
		return _rejected(String(started.get("diagnostic", "card action rejected")))
	var deltas: Array[WorldDelta] = started["deltas"]
	deltas.append(_delta("actors.%s.action_card_instance_id" % actor_id, "set", instance_id))
	deltas.append(_delta("actors.%s.deck_state.prepared" % actor_id, "remove", instance_id))
	deltas.append(_delta("actors.%s.deck_state.in_flight" % actor_id, "append", instance_id))
	return {"ok": true, "deltas": deltas, "event": started["event"],
		"card_instance_id": instance_id}


## Same validation used by native preview and the winning P2 reservation request.
static func preview_lightness(state: Dictionary, actor_id: String, instance_id: String,
		link_id: String) -> Dictionary:
	if not state.get("actors", {}).has(actor_id):
		return _rejected("unknown card actor")
	var actor: Dictionary = state["actors"][actor_id]
	var deck: Dictionary = actor["deck_state"]
	if (deck["prepared"] as Array).is_empty() or String(deck["prepared"][0]) != instance_id:
		return _rejected("only the prepared queue head can start")
	var skill_id := String(deck["skill_by_instance"].get(instance_id, ""))
	if not state["skills"].has(skill_id):
		return _rejected("card skill definition is missing")
	var skill: RtSkillDef = RtSkillDefScript.from_dict(state["skills"][skill_id], RulesetDef.from_dict(state["ruleset"]))
	if skill == null or skill.shape != "lightness_link":
		return _rejected("prepared card is not an authored lightness skill")
	if not (deck.get("target_conditions_by_instance", {}).get(instance_id, []) as Array).is_empty():
		return _rejected("lightness card cannot require an actor target condition")
	var remaining := ActionRules.skill_cooldown_remaining(actor, skill_id)
	if deck.has("skill_cooldown_windows") and remaining != 0:
		return _rejected("lightness skill is cooling down or its cooldown ledger is invalid")
	var preview := Traversal.preview_start(state, actor_id, skill, link_id)
	return preview


static func cycle_prepared_deltas(state: Dictionary, actor_id: String, instance_id: String) -> Dictionary:
	if String(state.get("phase", "")) != "action" or not String(state.get("terminal_result", "")).is_empty() \
			or not String(state.get("pending_terminal_result", "")).is_empty():
		return _rejected("prepared cards can only cycle during live action")
	if not state["actors"].has(actor_id):
		return _rejected("unknown prepared cycle actor")
	var actor: Dictionary = state["actors"][actor_id]
	if String(actor.get("control_mode", "npc")) == "npc" or bool(actor["is_downed"]) \
			or bool(actor.get("is_escaped", false)) or Traversal.is_busy(actor) or Traversal.is_incapacitated(actor) \
			or int(state["combat_tick"]) < int(actor.get("hard_cc_until_tick", 0)):
		return _rejected("actor cannot cycle prepared cards while unavailable")
	var prepared: Array = actor["deck_state"]["prepared"]
	if prepared.size() < 2:
		return _rejected("prepared cycle needs at least two cards")
	if String(prepared[0]) != instance_id:
		return _rejected("prepared cycle head is stale")
	# Selection may change during an existing attack/recovery or ordinary walk.
	# Only the prepared order changes: no action cancellation, draw, cost or RNG.
	var deltas: Array[WorldDelta] = [
		_delta("actors.%s.deck_state.prepared" % actor_id, "remove", instance_id),
		_delta("actors.%s.deck_state.prepared" % actor_id, "append", instance_id),
	]
	return {"ok": true, "deltas": deltas, "event": {"kind": "prepared_card_cycled", "actor_id": actor_id,
		"instance_id": instance_id, "next_instance_id": String(prepared[1]), "tick": int(state["combat_tick"])}}


static func discard_head_deltas(state: Dictionary, actor_id: String, instance_id: String, request_id: String) -> Dictionary:
	if not state["actors"].has(actor_id):
		return _rejected("unknown discard actor")
	var actor: Dictionary = state["actors"][actor_id]
	var prepared: Array = actor["deck_state"]["prepared"]
	if prepared.is_empty() or String(prepared[0]) != instance_id:
		return _rejected("only the prepared queue head can be discarded")
	if bool(actor["is_downed"]) or bool(actor.get("is_escaped", false)) \
			or Traversal.is_busy(actor) or Traversal.is_incapacitated(actor) \
			or String(actor["action_phase"]) != "idle" \
			or int(state["combat_tick"]) < int(actor.get("hard_cc_until_tick", 0)):
		return _rejected("actor cannot discard while unavailable")
	var tick: int = int(state["combat_tick"])
	var action_id := "discard_%s_%d_%s" % [actor_id, tick, request_id]
	var deltas: Array[WorldDelta] = [
		_delta("actors.%s.deck_state.prepared" % actor_id, "remove", instance_id),
		_delta("actors.%s.deck_state.discard" % actor_id, "append", instance_id),
		_delta("actors.%s.action_phase" % actor_id, "set", "recovery"),
		_delta("actors.%s.action_id" % actor_id, "set", action_id),
		_delta("actors.%s.action_start_tick" % actor_id, "set", tick),
		_delta("actors.%s.action_windup_ticks" % actor_id, "set", 0),
		_delta("actors.%s.action_active_ticks" % actor_id, "set", 0),
		_delta("actors.%s.action_recovery_ticks" % actor_id, "set", DISCARD_RECOVERY_TICKS),
	]
	deltas.append_array(SupportRules.clear_deltas(actor_id, actor))
	return {"ok": true, "deltas": deltas, "event": {"kind": "card_discarded", "actor_id": actor_id,
		"instance_id": instance_id, "action_id": action_id, "tick": tick,
		"recovery_end_tick": tick + DISCARD_RECOVERY_TICKS}}


static func finish_action_deltas(state: Dictionary, actor_id: String, _reason: String) -> Array[WorldDelta]:
	if not state["actors"].has(actor_id):
		return []
	var instance_id := String(state["actors"][actor_id].get("action_card_instance_id", ""))
	if instance_id.is_empty():
		return []
	var deck_state: Dictionary = state["actors"][actor_id]["deck_state"]
	if not deck_state["in_flight"].has(instance_id):
		push_error("RtDeckRules: action card '%s' is not in_flight" % instance_id)
		return []
	var destination := "exhaust" if String(deck_state["rarity_by_instance"].get(instance_id, "standard")) == "ultimate" else "discard"
	var deltas: Array[WorldDelta] = [
		_delta("actors.%s.deck_state.in_flight" % actor_id, "remove", instance_id),
		_delta("actors.%s.deck_state.%s" % [actor_id, destination], "append", instance_id),
		_delta("actors.%s.action_card_instance_id" % actor_id, "set", ""),
	]
	deltas.append_array(SupportRules.clear_deltas(actor_id, state["actors"][actor_id]))
	return deltas


static func instance_locations(deck_state: Dictionary) -> Dictionary:
	var locations: Dictionary = {}
	for container in CONTAINERS:
		for instance_value in deck_state.get(container, []):
			var instance_id := String(instance_value)
			if locations.has(instance_id):
				return {"ok": false, "diagnostic": "instance '%s' occurs in multiple containers" % instance_id}
			locations[instance_id] = container
	var expected: Array = deck_state.get("all_instances", []).duplicate()
	expected.sort()
	var actual: Array = locations.keys()
	actual.sort()
	if expected != actual:
		return {"ok": false, "diagnostic": "instance container ledger does not conserve the deck"}
	return {"ok": true, "locations": locations}


static func _restored_stream(rng_state: Dictionary) -> RngStream:
	var seed_text := String(rng_state.get("seed", ""))
	var cursor_text := String(rng_state.get("cursor", ""))
	if not seed_text.is_valid_int() or not cursor_text.is_valid_int():
		return null
	var rng := RngServiceScript.new(int(seed_text))
	var stream: RngStream = rng.stream("battle")
	stream.set_cursor(int(cursor_text))
	return stream


static func _replace_array_deltas(path: String, before: Array, after: Array) -> Array[WorldDelta]:
	var deltas: Array[WorldDelta] = []
	for value in before:
		deltas.append(_delta(path, "remove", value))
	for value in after:
		deltas.append(_delta(path, "append", value))
	return deltas


static func _delta(path: String, operation: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": operation, "value": value,
		"source_system": "combat_rt_lab", "reason": "RT-07 card transaction"})


static func _rejected(reason: String) -> Dictionary:
	return {"ok": false, "deltas": [], "diagnostic": reason}
