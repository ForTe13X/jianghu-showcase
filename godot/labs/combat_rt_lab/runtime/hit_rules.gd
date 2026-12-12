class_name RtHitRules
extends RefCounted

const CivilResponse = preload("res://labs/combat_rt_lab/runtime/rt_civil_response_rules.gd")
const Participation = preload("res://labs/combat_rt_lab/runtime/rt_civil_participation_rules.gd")
const SourceAttack = preload("res://labs/combat_rt_lab/runtime/rt_source_attack_rules.gd")
## Collects contact from a frozen tick state, then commits all accepted HP changes as a batch.

const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const BattleReducer = preload("res://labs/combat_rt_lab/runtime/rt_battle_reducer.gd")
const DeckRules = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const BurstRules = preload("res://labs/combat_rt_lab/runtime/burst_rules.gd")
const PassiveRules = preload("res://labs/combat_rt_lab/runtime/rt_passive_rules.gd")
const SupportRules = preload("res://labs/combat_rt_lab/runtime/rt_support_rules.gd")
const HitEffectRules = preload("res://labs/combat_rt_lab/runtime/rt_hit_effect_rules.gd")
const RngServiceScript = preload("res://core/rng_service.gd")
const ElementRules = preload("res://labs/combat_rt_lab/runtime/rt_damage_element_rules.gd")
const Spatial = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")
const ProjectileRecord = preload("res://labs/combat_rt_lab/runtime/rt_projectile_record.gd")
const INTERNAL_DEFENSE_DIVISOR := 2
const LEGACY_BASE_HIT_BP := 8500
const LEGACY_HIT_FLOOR_BP := 500
const LEGACY_HIT_CEIL_BP := 9900
const LEGACY_EVASION_TO_BP := 100


static func resolve_tick(current_state: Dictionary, tick: int, include_melee: bool = true) -> Dictionary:
	for diagnostic: String in [SupportRules.state_diagnostic(current_state), PassiveRules.reactions_state_diagnostic(current_state)]:
		if not diagnostic.is_empty():
			return _failed(diagnostic)
	var ordered := PassiveRules.ordered_enabled(current_state.get("ruleset", {}))
	var reaction_rules: RtRulesetDef = RtRulesetDef.from_dict(current_state["ruleset"]) if ordered else null
	var source_attack_enabled: bool = int(current_state.get("ruleset", {}).get("schema_version", 0)) >= 13 \
		and current_state.get("ruleset", {}).get("enabled_effect_kinds", []).has(SourceAttack.EFFECT_KIND)
	for source_actor: Variant in current_state.get("actors", {}).values():
		var source_diagnostic := SourceAttack.actor_diagnostic(source_actor, source_attack_enabled)
		if not source_diagnostic.is_empty():
			return _failed(source_diagnostic)
	var state: Dictionary = current_state
	var candidates: Array[Dictionary] = []
	if include_melee:
		candidates = _collect_melee_candidates(state, tick)
	var projectile_result: Dictionary = _advance_projectiles(state, tick)
	if not projectile_result.get("ok", false):
		return _failed("could not advance projectile batch")
	candidates.append_array(projectile_result["candidates"])
	var projectile_deltas: Array[WorldDelta] = projectile_result["deltas"]
	var projectile_events: Array[Dictionary] = projectile_result["events"]
	if not projectile_deltas.is_empty():
		state = _apply(state, projectile_deltas)
		if state.is_empty():
			return _failed("core reducer rejected projectile step")

	# All candidates above came from the same pre-damage actor snapshot.
	candidates.sort_custom(func(left: Dictionary, right: Dictionary) -> bool:
		return String(left["hit_key"]) < String(right["hit_key"]))
	var hit_events: Array[Dictionary] = []
	var hit_deltas: Array[WorldDelta] = []
	var damage_by_target: Dictionary = {}
	var projected_hp_by_actor: Dictionary = {}
	var projected_qi_by_actor: Dictionary = {}
	var qi_changed_by_actor: Dictionary = {}
	var attackers_by_target: Dictionary = {}
	var poise_by_target: Dictionary = {}
	var root_requests: Array[Dictionary] = []
	var control_requests: Dictionary = {}
	var control_toughness_meter_by_actor: Dictionary = {}
	var control_toughness_events: Array[Dictionary] = []
	var counter_by_action: Dictionary = {}
	var hit_rng_cursor_by_actor: Dictionary = {}
	var effect_rng_cursor_by_actor: Dictionary = {}
	var action_delay_until_by_target: Dictionary = {}
	var shield_by_target: Dictionary = {}
	var passive_charges_by_target: Dictionary = {}
	var reaction_charges_by_target: Dictionary = {}
	var enabled_effect_kinds: Array = state.get("ruleset", {}).get("enabled_effect_kinds", [])
	var hit_keys: Array[String] = []
	for candidate in candidates:
		var target_id: String = String(candidate["target_id"])
		var attacker_id: String = String(candidate["attacker_id"])
		if not state["actors"].has(target_id) or not state["actors"].has(attacker_id):
			continue
		var target: Dictionary = state["actors"][target_id]
		var attacker: Dictionary = state["actors"][attacker_id]
		if bool(target["is_downed"]) or bool(target.get("is_escaped", false)) \
				or bool(target.get("lightness_pending_downed", false)) \
				or bool(attacker.get("is_escaped", false)) \
				or String(target["side"]) == String(attacker["side"]):
			continue
		var hit_key: String = String(candidate["hit_key"])
		var ledger_key: String = String(candidate["ledger_key"])
		if state["hit_ledger"].has(ledger_key):
			continue
		var hit_resolution: Dictionary = {}
		if String(state.get("ruleset", {}).get("hit_chance_policy", "")) == "legacy_skill_evasion_v1":
			var prior_hit_cursor := String(hit_rng_cursor_by_actor.get(attacker_id,
				String(attacker.get("hit_rng_cursor", ""))))
			hit_resolution = _roll_legacy_hit(attacker, prior_hit_cursor,
				int(candidate.get("accuracy_mod_bp", 0)), int(target["stats"].get("evasion", -1)))
			if not bool(hit_resolution.get("ok", false)):
				return _failed(String(hit_resolution.get("diagnostic", "hit chance roll failed")))
			hit_rng_cursor_by_actor[attacker_id] = String(hit_resolution["cursor"])
			if not bool(hit_resolution["passed"]):
				hit_events.append({"kind": "miss", "tick": tick, "hit_key": hit_key,
					"attacker_id": attacker_id, "target_id": target_id,
					"accuracy_mod_bp": int(candidate.get("accuracy_mod_bp", 0)),
					"evasion": int(target["stats"]["evasion"]),
					"hit_chance_bp": int(hit_resolution["hit_chance_bp"]),
					"roll": int(hit_resolution["roll"]), "source": candidate["source"]})
				continue
		var shield_before := int(shield_by_target.get(target_id, target.get("shield", 0)))
		var initial_passive_charges := 0
		if target.has("passive_reaction"):
			initial_passive_charges = int(target.get("passive_charges_remaining", -1))
		var charges_before := int(passive_charges_by_target.get(target_id, initial_passive_charges))
		if ordered:
			var remaining: Dictionary = reaction_charges_by_target.get(target_id, target["passive_charges_by_reaction"])
			var passive := PassiveRules.resolve_reactions(target, "on_hit_taken", shield_before,
				remaining, int(projected_hp_by_actor.get(target_id, target["stats"]["hp"])), reaction_rules, tick)
			if not bool(passive.get("ok", false)):
				return _failed(String(passive.get("diagnostic", "ordered reaction failed")))
			shield_before = int(passive["shield"])
			reaction_charges_by_target[target_id] = passive["remaining_by_id"]
			hit_events.append_array(passive["events"])
		else:
			var passive := PassiveRules.resolve_hit_taken(target, shield_before, charges_before, enabled_effect_kinds)
			if not bool(passive.get("ok", false)):
				return _failed(String(passive.get("diagnostic", "passive reaction failed")))
			shield_before = int(passive["shield"])
			passive_charges_by_target[target_id] = int(passive["charges_remaining"])
			if bool(passive.get("fired", false)):
				hit_events.append(passive["event"])
		if target.has("passive_reaction") or target.has("shield"):
			shield_by_target[target_id] = shield_before
		var base_damage: int = int(candidate["base_damage"])
		var attack_result := SourceAttack.effective_attack(attacker,
			int(state.get("ruleset", {}).get("schema_version", 0)) >= 13 \
				and enabled_effect_kinds.has(SourceAttack.EFFECT_KIND))
		if not bool(attack_result.get("ok", false)):
			return _failed(String(attack_result.get("diagnostic", "source attack profile failed")))
		var attack_flat: int = int(attack_result["attack"])
		if candidate["source"] == "projectile" and attacker.has(SourceAttack.PROFILE_KEY):
			# This opt-in already folded source attack into damage at release.
			attack_flat = 0
		var defense_flat: int = int(target["stats"].get("defense", 0))
		var damage_channel := String(candidate.get("damage_channel", "physical"))
		if not RtSkillDef.DAMAGE_CHANNELS.has(damage_channel):
			return _failed("hit candidate has an unsupported damage channel")
		var damage_element := String(candidate.get("damage_element", "neutral"))
		var element_resists: Variant = target.get("element_resists_bp", {})
		if not ElementRules.ELEMENTS.has(damage_element) or typeof(element_resists) != TYPE_DICTIONARY:
			return _failed("hit candidate or target has an invalid damage element profile")
		var elemental_damage_enabled := enabled_effect_kinds.has("elemental_damage")
		var flat_damage_reduction_enabled := enabled_effect_kinds.has("flat_damage_reduction")
		if not elemental_damage_enabled and (damage_element != "neutral" \
				or not (element_resists as Dictionary).is_empty()):
			return _failed("elemental damage profile is not enabled by the ruleset")
		if not flat_damage_reduction_enabled and target.has("flat_damage_reduction"):
			return _failed("flat damage reduction profile is not enabled by the ruleset")
		var element_resist_bp := int((element_resists as Dictionary).get(damage_element, 0))
		var element_factor_bp := ElementRules.resistance_factor_bp(element_resist_bp)
		var effective_defense := defense_flat
		if damage_channel == "internal":
			effective_defense = floori(float(defense_flat) / float(INTERNAL_DEFENSE_DIVISOR))
		var damage: int = base_damage + attack_flat - effective_defense
		if flat_damage_reduction_enabled:
			damage -= int(target.get("flat_damage_reduction", 0))
		if elemental_damage_enabled:
			damage = ElementRules.multiply_floor(damage, element_factor_bp)
		var critical := PassiveRules.resolve_critical(attacker, enabled_effect_kinds)
		if not bool(critical.get("ok", false)):
			return _failed(String(critical.get("diagnostic", "critical profile failed")))
		if flat_damage_reduction_enabled or elemental_damage_enabled:
			if bool(critical.get("critical", false)):
				damage = floori(float(damage) * float(critical["multiplier_bp"]) / 10000.0)
			damage = maxi(1, damage)
		else:
			damage = maxi(1, damage)
			if bool(critical.get("critical", false)):
				damage = floori(float(damage) * float(critical["multiplier_bp"]) / 10000.0)
		var pre_shield_damage := damage
		var poise_damage: int = int(candidate.get("poise_damage", 0))
		var control_kind: String = String(candidate.get("control_kind", ""))
		var control_ticks: int = int(candidate.get("control_ticks", 0))
		var control_chance_bp: int = int(candidate.get("control_chance_bp", 10000))
		var guarded: bool = _is_front_guard(target, candidate)
		var precise: bool = guarded and tick >= int(target.get("guard_start_tick", -100)) \
			and tick < int(target.get("guard_start_tick", -100)) + 6
		if guarded:
			poise_damage = int(floor(float(poise_damage) * (0.5 if precise else 1.0)))
			damage = 0 if precise else int(floor(float(damage) * 0.25))
		var shield_absorbed := mini(shield_before, damage)
		shield_before -= shield_absorbed
		damage -= shield_absorbed
		if target.has("passive_reaction") or target.has("shield"):
			shield_by_target[target_id] = shield_before
		if damage > 0:
			damage_by_target[target_id] = int(damage_by_target.get(target_id, 0)) + damage
		var hp_remaining := int(projected_hp_by_actor.get(target_id,
			int(target["stats"].get("hp", -1))))
		if hp_remaining < 0:
			return _failed("hit target HP is invalid for the current batch")
		var hp_loss := mini(damage, hp_remaining)
		projected_hp_by_actor[target_id] = hp_remaining - hp_loss
		if poise_damage > 0:
			poise_by_target[target_id] = int(poise_by_target.get(target_id, 0)) + poise_damage
		if not attackers_by_target.has(target_id):
			attackers_by_target[target_id] = []
		attackers_by_target[target_id].append(attacker_id)
		hit_deltas.append(_delta("hit_ledger", "append", ledger_key))
		hit_keys.append(hit_key)
		var effective: bool = damage > 0 or poise_damage > 0
		var counter_window_start: int = int(target.get("action_start_tick", -1)) + int(target.get("action_counter_window_start", -1))
		var counter_window_end: int = int(target.get("action_start_tick", -1)) + int(target.get("action_counter_window_end", -1))
		var countered: bool = bool(candidate.get("can_counter", false)) and not guarded and effective \
			and String(target["action_phase"]) == "windup" and bool(target.get("action_can_counter", false)) \
			and tick >= counter_window_start and tick < counter_window_end
		if countered:
			var target_action_id := String(target["action_id"])
			if not target_action_id.is_empty() and not target.get("countered_action_ids", []).has(target_action_id) \
				and not counter_by_action.has(target_action_id):
				counter_by_action[target_action_id] = {"target_id": target_id, "attacker_id": attacker_id, "hit_key": hit_key,
					"action_id": target_action_id}
		var hit_event := {"kind": "blocked" if guarded else "hit", "tick": tick, "hit_key": hit_key, "ledger_key": ledger_key,
			"attacker_id": attacker_id, "target_id": target_id, "damage": damage,
			"poise_damage": poise_damage, "guarded": guarded, "precise_guard": precise,
			"counter_eligible": countered, "countered": false, "source": candidate["source"]}
		if flat_damage_reduction_enabled and target.has("flat_damage_reduction"):
			hit_event["flat_damage_reduction"] = int(target["flat_damage_reduction"])
		if elemental_damage_enabled and (damage_element != "neutral" or element_resist_bp != 0):
			hit_event["damage_element"] = damage_element
			hit_event["element_resist_bp"] = element_resist_bp
			hit_event["element_factor_bp"] = element_factor_bp
		if bool(critical.get("critical", false)):
			hit_event["critical"] = true
			hit_event["critical_multiplier_bp"] = int(critical["multiplier_bp"])
			hit_event["critical_passive_id"] = String(critical.get("source_id", ""))
		if not hit_resolution.is_empty():
			hit_event["hit_chance_bp"] = int(hit_resolution["hit_chance_bp"])
			hit_event["roll"] = int(hit_resolution["roll"])
		if shield_absorbed > 0:
			hit_event["shield_absorbed"] = shield_absorbed
			hit_event["pre_shield_damage"] = pre_shield_damage
		if attacker.has("hit_effects"):
			var hit_effects: Variant = HitEffectRules.parse_profile(attacker["hit_effects"],
				enabled_effect_kinds, "actor.hit_effects")
			if hit_effects == null:
				return _failed("attacker hit effect profile is invalid")
			var target_qi: Variant = _projected_qi_for(target_id, state["actors"],
				projected_qi_by_actor)
			var attacker_qi: Variant = _projected_qi_for(attacker_id, state["actors"],
				projected_qi_by_actor)
			if target_qi == null or attacker_qi == null:
				return _failed("hit effect actor Qi state is invalid")
			var qi_loss := mini(int(target_qi), hp_loss)
			var qi_transfer := floori(float(qi_loss * int(hit_effects["qi_steal_bp"])) / 10000.0)
			var attacker_qi_max := int(attacker["stats"].get("qi_max", -1))
			if attacker_qi_max < int(attacker_qi):
				return _failed("hit effect attacker Qi exceeds its maximum")
			var qi_gained := mini(qi_transfer, attacker_qi_max - int(attacker_qi))
			projected_qi_by_actor[target_id] = int(target_qi) - qi_transfer
			projected_qi_by_actor[attacker_id] = int(attacker_qi) + qi_gained
			if qi_transfer > 0:
				qi_changed_by_actor[target_id] = int(projected_qi_by_actor[target_id])
			if qi_gained > 0:
				qi_changed_by_actor[attacker_id] = int(projected_qi_by_actor[attacker_id])
			hit_event["hp_loss"] = hp_loss
			hit_event["qi_transfer"] = qi_transfer
			hit_event["qi_gained"] = qi_gained
		hit_events.append(hit_event)
		if ordered:
			var hp_reaction := PassiveRules.resolve_reactions(target, "on_hp_below",
				int(shield_by_target.get(target_id, shield_before)), reaction_charges_by_target[target_id],
				int(projected_hp_by_actor[target_id]), reaction_rules, tick)
			if not bool(hp_reaction.get("ok", false)):
				return _failed(String(hp_reaction.get("diagnostic", "ordered HP reaction failed")))
			shield_by_target[target_id] = int(hp_reaction["shield"])
			reaction_charges_by_target[target_id] = hp_reaction["remaining_by_id"]
			hit_events.append_array(hp_reaction["events"])
		elif target.has("passive_reaction"):
			var hp_after_hit := int(projected_hp_by_actor[target_id])
			var shield_after_hit := int(shield_by_target.get(target_id, shield_before))
			var charges_after_hit := int(passive_charges_by_target.get(target_id, charges_before))
			var hp_below_passive := PassiveRules.resolve_hp_below(target, hp_after_hit,
				shield_after_hit, charges_after_hit, enabled_effect_kinds)
			if not bool(hp_below_passive.get("ok", false)):
				return _failed(String(hp_below_passive.get("diagnostic",
					"HP-threshold passive reaction failed")))
			if bool(hp_below_passive.get("fired", false)):
				shield_by_target[target_id] = int(hp_below_passive["shield"])
				passive_charges_by_target[target_id] = int(hp_below_passive["charges_remaining"])
				hit_events.append(hp_below_passive["event"])
		if control_kind.is_empty() and int(candidate.get("root_ticks", 0)) > 0:
			control_kind = "root"
			control_ticks = int(candidate["root_ticks"])
		var effect_applied := false
		if control_ticks > 0 and not guarded and ["root", "stun", "action_delay"].has(control_kind):
			var current_cursor := String(effect_rng_cursor_by_actor.get(attacker_id,
				String(attacker.get("effect_rng_cursor", ""))))
			var roll := _roll_effect_chance(attacker, current_cursor, control_chance_bp)
			if not bool(roll.get("ok", false)):
				return _failed(String(roll.get("diagnostic", "effect chance roll failed")))
			effect_applied = bool(roll["passed"])
			if bool(roll.get("advanced", false)):
				effect_rng_cursor_by_actor[attacker_id] = String(roll["cursor"])
			var source_control_toughness_gated := false
			var source_control_toughness_passed := false
			if effect_applied and ["root", "stun"].has(control_kind) \
					and target.has("control_toughness_profile"):
				if not enabled_effect_kinds.has("control_toughness"):
					return _failed("target control-toughness profile is missing its ruleset opt-in")
				var toughness_profile: Dictionary = target["control_toughness_profile"]
				var threshold := int(toughness_profile.get("threshold", 0))
				var gain := int(toughness_profile.get("gain_per_attempt", 0))
				var meter_before := int(control_toughness_meter_by_actor.get(target_id,
					int(target.get("control_toughness_meter", -1))))
				if threshold < 1 or gain < 1 or meter_before < 0:
					return _failed("target control-toughness profile or meter is invalid")
				var accumulated := meter_before + gain
				source_control_toughness_passed = accumulated >= threshold
				var meter_after := 0 if source_control_toughness_passed else accumulated
				control_toughness_meter_by_actor[target_id] = meter_after
				control_toughness_events.append({"kind": "control_toughness_attempt",
					"actor_id": target_id,
					"source_status_id": String(toughness_profile.get("source_status_id", "")),
					"attacker_id": attacker_id, "tick": tick, "effect_kind": control_kind,
					"meter_before": meter_before, "gain": gain, "accumulated": accumulated,
					"meter_after": meter_after, "threshold": threshold,
					"accepted_by_source_profile": source_control_toughness_passed})
				effect_applied = source_control_toughness_passed
				source_control_toughness_gated = true
			var resolved_effect_event := {"kind": "skill_effect_resolved", "tick": tick,
				"attacker_id": attacker_id, "target_id": target_id,
				"effect_kind": control_kind, "chance_bp": control_chance_bp,
				"applied": effect_applied, "source": candidate["source"]}
			if source_control_toughness_gated:
				resolved_effect_event["chance_passed"] = true
				resolved_effect_event["resisted_by_control_toughness"] = not source_control_toughness_passed
			hit_events.append(resolved_effect_event)
		if effect_applied and control_kind == "root":
			root_requests.append({"actor_id": target_id, "duration": control_ticks,
				"source": "net:%s" % String(candidate["attacker_id"])})
		elif effect_applied and control_kind == "stun":
			_add_control_request(control_requests, target_id, control_ticks,
				"stun:%s" % String(candidate["attacker_id"]), String(candidate.get("action_id", "")))
		elif effect_applied and control_kind == "action_delay":
			var ready_tick := _foreground_ready_tick(target, tick)
			var requested_until := ready_tick + control_ticks
			var current_until := int(action_delay_until_by_target.get(target_id,
				int(target.get("action_delay_until_tick", 0))))
			var delay_until := maxi(current_until, requested_until)
			action_delay_until_by_target[target_id] = delay_until
			hit_events.append({"kind": "action_window_delayed", "tick": tick,
				"actor_id": target_id, "until_tick": delay_until,
				"duration_ticks": control_ticks, "source": candidate["source"]})
	var hit_rng_actor_ids: Array = hit_rng_cursor_by_actor.keys()
	hit_rng_actor_ids.sort()
	for actor_id_value in hit_rng_actor_ids:
		var actor_id := String(actor_id_value)
		hit_deltas.append(_delta("actors.%s.hit_rng_cursor" % actor_id, "set",
			String(hit_rng_cursor_by_actor[actor_id_value])))
	var effect_rng_actor_ids: Array = effect_rng_cursor_by_actor.keys()
	effect_rng_actor_ids.sort()
	for actor_id_value in effect_rng_actor_ids:
		var actor_id := String(actor_id_value)
		hit_deltas.append(_delta("actors.%s.effect_rng_cursor" % actor_id, "set",
			String(effect_rng_cursor_by_actor[actor_id_value])))
	var toughness_actor_ids: Array = control_toughness_meter_by_actor.keys()
	toughness_actor_ids.sort()
	for actor_id_value in toughness_actor_ids:
		var actor_id := String(actor_id_value)
		hit_deltas.append(_delta("actors.%s.control_toughness_meter" % actor_id, "set",
			int(control_toughness_meter_by_actor[actor_id_value])))
	var delayed_actor_ids: Array = action_delay_until_by_target.keys()
	delayed_actor_ids.sort()
	for actor_id_value in delayed_actor_ids:
		var actor_id := String(actor_id_value)
		hit_deltas.append(_delta("actors.%s.action_delay_until_tick" % actor_id, "set",
			int(action_delay_until_by_target[actor_id_value])))
	var shield_target_ids: Array = shield_by_target.keys()
	shield_target_ids.sort()
	for target_id_value in shield_target_ids:
		var shield_target_id := String(target_id_value)
		var old_shield := int(state["actors"][shield_target_id].get("shield", 0))
		var new_shield := int(shield_by_target[target_id_value])
		if new_shield != old_shield:
			hit_deltas.append(_delta("actors.%s.shield" % shield_target_id, "set", new_shield))
	var passive_target_ids: Array = passive_charges_by_target.keys()
	passive_target_ids.sort()
	for target_id_value in passive_target_ids:
		var passive_target_id := String(target_id_value)
		if not state["actors"][passive_target_id].has("passive_reaction"):
			continue
		var old_charges := int(state["actors"][passive_target_id].get("passive_charges_remaining", -1))
		var new_charges := int(passive_charges_by_target[target_id_value])
		if new_charges != old_charges:
			hit_deltas.append(_delta("actors.%s.passive_charges_remaining" % passive_target_id,
				"set", new_charges))
	var reaction_target_ids: Array = reaction_charges_by_target.keys()
	reaction_target_ids.sort()
	for target_id: String in reaction_target_ids:
		var remaining: Dictionary = reaction_charges_by_target[target_id]
		var reaction_ids: Array = remaining.keys()
		reaction_ids.sort()
		for reaction_id: String in reaction_ids:
			if remaining[reaction_id] != state["actors"][target_id]["passive_charges_by_reaction"][reaction_id]:
				hit_deltas.append(_delta("actors.%s.passive_charges_by_reaction./%s/" % [target_id, reaction_id],
					"set", remaining[reaction_id]))
	for target_id in damage_by_target:
		var hp: int = int(state["actors"][target_id]["stats"]["hp"])
		var new_hp: int = maxi(0, hp - int(damage_by_target[target_id]))
		hit_deltas.append(_delta("actors.%s.stats.hp" % target_id, "set", new_hp))
	var qi_actor_ids: Array = qi_changed_by_actor.keys()
	qi_actor_ids.sort()
	for qi_actor_id_value in qi_actor_ids:
		var qi_actor_id := String(qi_actor_id_value)
		var new_qi := int(qi_changed_by_actor[qi_actor_id_value])
		if new_qi != int(state["actors"][qi_actor_id]["stats"].get("qi", -1)):
			hit_deltas.append(_delta("actors.%s.stats.qi" % qi_actor_id, "set", new_qi))
	for target_id in poise_by_target:
		var poise: int = int(state["actors"][target_id]["stats"]["poise"])
		hit_deltas.append(_delta("actors.%s.stats.poise" % target_id, "set",
			maxi(0, poise - int(poise_by_target[target_id]))))
	for action_id in counter_by_action:
		var credit: Dictionary = counter_by_action[action_id]
		_add_control_request(control_requests, String(credit["target_id"]), ActionRules.COUNTER_HARD_CC_TICKS,
			"counter", String(action_id))
	for target_id in poise_by_target:
		var old_poise: int = int(state["actors"][target_id]["stats"]["poise"])
		var new_poise: int = maxi(0, old_poise - int(poise_by_target[target_id]))
		if old_poise > 0 and new_poise == 0:
			_add_control_request(control_requests, String(target_id), ActionRules.GUARD_BREAK_HARD_CC_TICKS,
				"guard_break", "")
	if not hit_deltas.is_empty():
		state = _apply(state, hit_deltas)
		if state.is_empty():
			return _failed("core reducer rejected hit batch")
	var control_result: Dictionary = ActionRules.resolve_hard_control_requests(state, control_requests, tick)
	if not control_result["deltas"].is_empty():
		state = _apply(state, control_result["deltas"])
		if state.is_empty():
			return _failed("core reducer rejected hard-control batch")
	var control_events: Array[Dictionary] = control_toughness_events.duplicate(true)
	control_events.append_array(control_result["events"])
	var root_result: Dictionary = ActionRules.resolve_root_requests(state, root_requests, tick)
	if not root_result["deltas"].is_empty():
		state = _apply(state, root_result["deltas"])
		if state.is_empty():
			return _failed("core reducer rejected root-control batch")
	control_events.append_array(root_result["events"])
	var accepted_controls: Dictionary = control_result["accepted"]
	var accepted_actor_ids: Array = accepted_controls.keys()
	accepted_actor_ids.sort()
	var interrupted_cards: Array[WorldDelta] = []
	for controlled_actor in accepted_actor_ids:
		var controlled_id := String(controlled_actor)
		var lightness_phase := String(state["actors"][controlled_id].get("lightness_phase", "idle"))
		if lightness_phase == "startup":
			var cancelled := BattleReducer.cancel_lightness_startup(state, controlled_id, "hard_control")
			if not bool(cancelled.get("ok", false)):
				return _failed(String(cancelled.get("diagnostic", "could not cancel lightness startup")))
			state = cancelled["state"]
			control_events.append(cancelled["event"])
			interrupted_cards.append_array(ActionRules.finish_foreground_window_deltas(state, controlled_id))
		elif lightness_phase in ["air", "recovery"]:
			continue
		interrupted_cards.append_array(DeckRules.finish_action_deltas(state,
			String(controlled_actor), "hard_control"))
		var move_cancel: Dictionary = BattleReducer.cancel_movement(state, String(controlled_actor), "hard_control")
		if typeof(move_cancel.get("state")) == TYPE_DICTIONARY:
			state = move_cancel["state"]
			if not move_cancel["event"].is_empty():
				control_events.append(move_cancel["event"])
	for rooted_actor: String in root_result["accepted"].keys():
		if state["board"].get("movement_commit_policy", "end_step") == "midpoint_v1" \
				and bool(state["actors"][rooted_actor]["is_moving"]):
			var rooted_move := BattleReducer.cancel_movement(state, rooted_actor, "rooted")
			if typeof(rooted_move.get("state", null)) != TYPE_DICTIONARY:
				return _failed("midpoint rooted movement cancellation failed")
			state = rooted_move["state"]
			if not rooted_move["event"].is_empty():
				control_events.append(rooted_move["event"])
		if String(state["actors"][rooted_actor].get("lightness_phase", "idle")) != "startup":
			continue
		var cancelled := BattleReducer.cancel_lightness_startup(state, rooted_actor, "root")
		if not bool(cancelled.get("ok", false)):
			return _failed(String(cancelled.get("diagnostic", "could not cancel rooted lightness startup")))
		state = cancelled["state"]
		control_events.append(cancelled["event"])
		interrupted_cards.append_array(DeckRules.finish_action_deltas(state, rooted_actor, "root"))
		interrupted_cards.append_array(ActionRules.finish_foreground_window_deltas(state, rooted_actor))
	if not interrupted_cards.is_empty():
		state = _apply(state, interrupted_cards)
		if state.is_empty():
			return _failed("core reducer rejected interrupted card lifecycle")
	for action_id in counter_by_action:
		var credit: Dictionary = counter_by_action[action_id]
		var target_id: String = String(credit["target_id"])
		if accepted_controls.has(target_id):
			var credit_delta := _delta("actors.%s.countered_action_ids" % target_id, "append", String(action_id))
			var reward: Dictionary = BurstRules.award_counter_delta(state, String(credit["attacker_id"]))
			var credit_deltas: Array[WorldDelta] = [credit_delta]
			credit_deltas.append_array(reward["deltas"])
			state = _apply(state, credit_deltas)
			control_events.append_array(reward["events"])
			for hit_event in hit_events:
				if String(hit_event.get("hit_key", "")) == String(credit["hit_key"]):
					hit_event["countered"] = true
			control_events.append({"kind": "countered", "tick": tick, "target_id": target_id,
				"action_id": action_id, "hit_key": credit["hit_key"], "hard_control_applied": true})

	var events: Array[Dictionary] = projectile_events
	events.append_array(hit_events)
	events.append_array(control_events)
	var target_ids: Array = damage_by_target.keys()
	target_ids.sort()
	for target_id in target_ids:
		if int(state["actors"][target_id]["stats"]["hp"]) == 0:
			if String(state["actors"][target_id].get("lightness_phase", "idle")) == "air":
				var deferred := BattleReducer.defer_air_downing(state, String(target_id), tick)
				if not bool(deferred.get("ok", false)):
					return _failed(String(deferred.get("diagnostic", "could not defer airborne downing")))
				state = deferred["state"]
				events.append(deferred["event"])
				continue
			var downed: Dictionary = RtBattleReducer.down_actor(state, String(target_id), tick)
			if downed["state"] == null:
				return _failed("could not commit actor downing")
			state = downed["state"]
			var downed_card_deltas: Array[WorldDelta] = DeckRules.finish_action_deltas(state,
				String(target_id), "downed")
			downed_card_deltas.append_array(ActionRules.finish_foreground_window_deltas(state, String(target_id)))
			if not downed_card_deltas.is_empty():
				state = _apply(state, downed_card_deltas)
				if state.is_empty():
					return _failed("core reducer rejected downed card lifecycle")
			events.append_array(downed["events"])
	var offenses := CivilResponse.offense_deltas(state, events, tick)
	if not offenses["deltas"].is_empty() or not offenses["transitions"].is_empty():
		state = _apply_response(state, offenses)
		if state.is_empty():
			return _failed("collateral offense reducer rejected deltas")
	events.append_array(offenses["events"])
	var participation_offenses := Participation.offense_deltas(state, events, tick)
	if not participation_offenses["deltas"].is_empty() or not participation_offenses["transitions"].is_empty():
		state = _apply_response(state, participation_offenses)
		if state.is_empty(): return _failed("participation collateral reducer rejected deltas")
	events.append_array(participation_offenses["events"])
	var sight := Participation.advance_memory_deltas(state, tick)
	if not sight["transitions"].is_empty():
		state = _apply_response(state, sight)
		if state.is_empty(): return _failed("participation sight memory reducer rejected deltas")
	events.append_array(sight["events"])
	var response := CivilResponse.advance_deltas(state, tick, false)
	if not response["deltas"].is_empty() or not response["transitions"].is_empty():
		state = _apply_response(state, response)
		if state.is_empty():
			return _failed("response terminal reducer rejected deltas")
	events.append_array(response["events"])
	var terminal: String = _terminal_result(state, tick)
	if not terminal.is_empty() and String(state["terminal_result"]).is_empty():
		state = _apply(state, [_delta("terminal_result", "set", terminal)])
		if state.is_empty():
			return _failed("core reducer rejected terminal result")
		events.append({"kind": "battle_finished", "tick": tick, "result": terminal,
			"hit_keys": hit_keys.duplicate()})
	return {"ok": true, "state": state, "events": events, "diagnostics": []}


static func _collect_melee_candidates(state: Dictionary, tick: int) -> Array[Dictionary]:
	var candidates: Array[Dictionary] = []
	var actor_ids: Array = state["actors"].keys()
	actor_ids.sort()
	for actor_id in actor_ids:
		var actor: Dictionary = state["actors"][actor_id]
		if bool(actor["is_downed"]) or bool(actor.get("is_escaped", false)) \
				or bool(actor.get("lightness_pending_downed", false)) \
				or String(actor["action_phase"]) != "active" \
				or not ["single_adjacent", "adjacent_all"].has(String(actor["action_shape"])):
			continue
		var actor_key := String(actor_id)
		var target_ids: Array[String] = []
		if Spatial.lightness_enabled(state["board"]):
			for target_id_value: Variant in actor_ids:
				var candidate_id := String(target_id_value)
				var target: Dictionary = state["actors"][candidate_id]
				if String(target["side"]) == String(actor["side"]):
					continue
				if String(actor["action_shape"]) != "adjacent_all" and candidate_id != String(actor["action_target_id"]):
					continue
				var facing: Array = [] if String(actor["action_shape"]) == "adjacent_all" else \
					[int(actor["action_facing_x"]), int(actor["action_facing_y"])]
				if Spatial.actor_melee_contact(state, actor_key, candidate_id, int(actor["action_range"]),
						bool(actor.get("action_step_contact", false)), facing):
					target_ids.append(candidate_id)
		elif String(actor["action_shape"]) == "adjacent_all":
			for target_id_value in actor_ids:
				var candidate_id := String(target_id_value)
				var candidate: Dictionary = state["actors"][candidate_id]
				if bool(candidate["is_downed"]) or bool(candidate.get("is_escaped", false)) \
						or String(candidate["side"]) == String(actor["side"]):
					continue
				var area_dx: int = int(candidate["cell_x"]) - int(actor["cell_x"])
				var area_dy: int = int(candidate["cell_y"]) - int(actor["cell_y"])
				if absi(area_dx) + absi(area_dy) == 1:
					target_ids.append(candidate_id)
		else:
			var locked_target_id := String(actor["action_target_id"])
			if not state["actors"].has(locked_target_id):
				continue
			var locked_target: Dictionary = state["actors"][locked_target_id]
			if bool(locked_target["is_downed"]) or bool(locked_target.get("is_escaped", false)) \
					or String(locked_target["side"]) == String(actor["side"]):
				continue
			var locked_dx: int = int(locked_target["cell_x"]) - int(actor["cell_x"])
			var locked_dy: int = int(locked_target["cell_y"]) - int(actor["cell_y"])
			var distance: int = absi(locked_dx) + absi(locked_dy)
			var is_locked_line: bool = locked_dx * int(actor["action_facing_x"]) + locked_dy * int(actor["action_facing_y"]) > 0 \
				and ((int(actor["action_facing_x"]) != 0 and locked_dy == 0) \
				or (int(actor["action_facing_y"]) != 0 and locked_dx == 0))
			if distance > 0 and distance <= int(actor["action_range"]) and is_locked_line:
				target_ids.append(locked_target_id)
		for target_id in target_ids:
			var target: Dictionary = state["actors"][target_id]
			if not Spatial.lightness_enabled(state["board"]) and Spatial.is_enabled(state["board"]) and not Spatial.melee_contact(state["board"],
					[int(actor["cell_x"]), int(actor["cell_y"])],
					[int(target["cell_x"]), int(target["cell_y"])], int(actor["action_range"]),
					bool(actor.get("action_step_contact", false)),
					[] if String(actor["action_shape"]) == "adjacent_all" else
					[int(actor["action_facing_x"]), int(actor["action_facing_y"])]):
				continue
			var dx: int = int(target["cell_x"]) - int(actor["cell_x"])
			var dy: int = int(target["cell_y"]) - int(actor["cell_y"])
			var attack_id: String = String(actor["action_id"])
			candidates.append({"source": "melee", "hit_key": "%d|%s|0|%s" % [tick, attack_id, target_id],
				"ledger_key": "%s|%s" % [attack_id, target_id],
				"attacker_id": actor_key, "target_id": target_id,
				"action_id": attack_id,
				"base_damage": int(actor["action_base_damage"]),
				"accuracy_mod_bp": int(actor.get("action_accuracy_mod_bp", 0)),
				"damage_channel": String(actor.get("action_damage_channel", "physical")),
				"damage_element": String(actor.get("action_damage_element", "neutral")),
				"poise_damage": int(actor.get("action_poise_damage", 0)),
				"control_kind": String(actor.get("action_control_kind", "")),
				"control_ticks": int(actor.get("action_control_ticks", 0)),
				"control_chance_bp": int(actor.get("action_control_chance_bp", 10000)),
				"root_ticks": int(actor.get("action_root_ticks", 0)),
				"can_counter": bool(actor.get("action_can_counter", false)),
				"incoming": [-clampi(dx, -1, 1), -clampi(dy, -1, 1)]})
	return candidates


static func _advance_projectiles(state: Dictionary, tick: int) -> Dictionary:
	if Spatial.lightness_enabled(state["board"]):
		return _advance_lightness_projectiles(state, tick)
	if Spatial.is_enabled(state["board"]):
		return _advance_height_projectiles(state, tick)
	var candidates: Array[Dictionary] = []
	var events: Array[Dictionary] = []
	var deltas: Array[WorldDelta] = []
	var old_projectiles: Array = state["projectiles"].duplicate()
	old_projectiles.sort()
	var new_records: Array[String] = []
	for encoded in old_projectiles:
		var fields: PackedStringArray = String(encoded).split("|", false)
		if fields.size() not in [13, 14, 15, 16, 17, 18, 19]:
			push_error("RtHitRules: malformed projectile record")
			return {"ok": false, "candidates": [], "events": [], "deltas": []}
		var projectile_id: String = fields[0]
		var owner_id: String = fields[1]
		var owner_side: String = fields[2]
		var x: int = int(fields[3])
		var y: int = int(fields[4])
		var dx: int = int(fields[5])
		var dy: int = int(fields[6])
		var next_tick: int = int(fields[7])
		var remaining: int = int(fields[8])
		var damage: int = int(fields[9])
		var ticks_per_cell: int = int(fields[10])
		var poise_damage: int = int(fields[11])
		var can_counter: bool = fields[12] == "1"
		var control_kind := ""
		var control_ticks := 0
		var control_chance_bp := 10000
		var damage_channel := "physical"
		var accuracy_mod_bp := 0
		var damage_element := "neutral"
		if fields.size() == 14:
			control_kind = "root" if int(fields[13]) > 0 else ""
			control_ticks = int(fields[13])
		elif fields.size() == 15:
			control_kind = "" if fields[13] == "none" else String(fields[13])
			control_ticks = int(fields[14])
		elif fields.size() >= 16:
			control_kind = "" if fields[13] == "none" else String(fields[13])
			control_ticks = int(fields[14])
			control_chance_bp = int(fields[15])
		if fields.size() >= 17:
			damage_channel = String(fields[16])
		if fields.size() >= 18:
			accuracy_mod_bp = int(fields[17])
		if fields.size() == 19:
			damage_element = String(fields[18])
		if not RtSkillDef.DAMAGE_CHANNELS.has(damage_channel) \
				or not ElementRules.ELEMENTS.has(damage_element):
			push_error("RtHitRules: malformed projectile damage channel")
			return {"ok": false, "candidates": [], "events": [], "deltas": []}
		if damage_element != "neutral" \
				and not (state.get("ruleset", {}).get("enabled_effect_kinds", []) as Array).has("elemental_damage"):
			push_error("RtHitRules: elemental projectile is not enabled by the ruleset")
			return {"ok": false, "candidates": [], "events": [], "deltas": []}
		if tick < next_tick:
			new_records.append(String(encoded))
			continue
		var next_cell: Array[int] = [x + dx, y + dy]
		if not RtGridRules.is_walkable(state["board"], next_cell):
			events.append({"kind": "projectile_expired", "projectile_id": projectile_id,
				"tick": tick, "reason": "blocked_or_out_of_bounds"})
			continue
		var occupant: String = RtGridRules.occupant_at(state["occupancy"], next_cell)
		if not occupant.is_empty() and state["actors"].has(occupant) \
				and String(state["actors"][occupant]["side"]) != owner_side:
			candidates.append({"source": "projectile", "hit_key": "%d|%s|0|%s" % [tick, projectile_id, occupant],
				"ledger_key": "%s|%s" % [projectile_id, occupant],
				"attacker_id": owner_id, "target_id": occupant, "base_damage": damage,
				"damage_channel": damage_channel, "accuracy_mod_bp": accuracy_mod_bp,
				"damage_element": damage_element,
				"poise_damage": poise_damage, "can_counter": can_counter,
				"control_kind": control_kind, "control_ticks": control_ticks,
				"control_chance_bp": control_chance_bp,
				"action_id": projectile_id,
				"incoming": [-dx, -dy]})
			events.append({"kind": "projectile_contact", "projectile_id": projectile_id,
				"target_id": occupant, "tick": tick})
			continue
		remaining -= 1
		if remaining <= 0:
			events.append({"kind": "projectile_expired", "projectile_id": projectile_id,
				"tick": tick, "reason": "range_exhausted"})
			continue
		var updated_fields: Array[String] = [projectile_id, owner_id, owner_side, str(next_cell[0]),
			str(next_cell[1]), str(dx), str(dy), str(tick + ticks_per_cell),
			str(remaining), str(damage), str(ticks_per_cell), str(poise_damage), str(int(can_counter)),
			control_kind if not control_kind.is_empty() else "none", str(control_ticks), str(control_chance_bp),
			damage_channel]
		if fields.size() >= 18:
			updated_fields.append(str(accuracy_mod_bp))
		if fields.size() == 19:
			updated_fields.append(damage_element)
		new_records.append("|".join(updated_fields))
	if new_records != old_projectiles:
		for encoded in old_projectiles:
			deltas.append(_delta("projectiles", "remove", String(encoded)))
		new_records.sort()
		for encoded in new_records:
			deltas.append(_delta("projectiles", "append", encoded))
	return {"ok": true, "candidates": candidates, "events": events, "deltas": deltas}


static func _advance_height_projectiles(state: Dictionary, tick: int) -> Dictionary:
	var candidates: Array[Dictionary] = []
	var events: Array[Dictionary] = []
	var deltas: Array[WorldDelta] = []
	var old_records: Array = state["projectiles"].duplicate()
	old_records.sort()
	var new_records: Array[String] = []
	for encoded: String in old_records:
		var shot := ProjectileRecord.decode(encoded, true)
		if shot.is_empty():
			push_error("RtHitRules: malformed height projectile record")
			return {"ok": false}
		if String(shot["damage_element"]) != "neutral" and not \
				(state.get("ruleset", {}).get("enabled_effect_kinds", []) as Array).has("elemental_damage"):
			push_error("RtHitRules: elemental projectile is not enabled by the ruleset")
			return {"ok": false}
		if tick < int(shot["next_tick"]):
			new_records.append(encoded)
			continue
		var contact := Spatial.projectile_step(state["board"], shot, state["occupancy"], state["actors"])
		if not bool(contact.get("ok", false)):
			return {"ok": false}
		var projectile_id := String(shot["projectile_id"])
		if bool(contact["blocked"]):
			events.append({"kind": "projectile_expired", "projectile_id": projectile_id,
				"tick": tick, "reason": "blocked_or_out_of_bounds", "spatial_reason": contact["reason"],
				"cell": contact.get("cell", contact["next_cell"])})
			continue
		var target_id := String(contact["target_id"])
		if not target_id.is_empty():
			candidates.append({"source": "projectile", "hit_key": "%d|%s|0|%s" % [tick, projectile_id, target_id],
				"ledger_key": "%s|%s" % [projectile_id, target_id],
				"attacker_id": shot["owner_id"], "target_id": target_id, "base_damage": shot["damage"],
				"damage_channel": shot["damage_channel"], "accuracy_mod_bp": shot["accuracy_mod_bp"],
				"damage_element": shot["damage_element"], "poise_damage": shot["poise_damage"],
				"can_counter": shot["can_counter"], "control_kind": shot["control_kind"],
				"control_ticks": shot["control_ticks"], "control_chance_bp": shot["control_chance_bp"],
				"action_id": projectile_id, "incoming": [-int(shot["dx"]), -int(shot["dy"])]})
			events.append({"kind": "projectile_contact", "projectile_id": projectile_id,
				"target_id": target_id, "tick": tick})
			continue
		shot["remaining"] = int(shot["remaining"]) - 1
		if int(shot["remaining"]) <= 0:
			events.append({"kind": "projectile_expired", "projectile_id": projectile_id,
				"tick": tick, "reason": "range_exhausted"})
			continue
		shot["x"] = contact["next_cell"][0]
		shot["y"] = contact["next_cell"][1]
		shot["travelled"] = int(shot["travelled"]) + 1
		shot["next_tick"] = tick + int(shot["ticks_per_cell"])
		new_records.append(ProjectileRecord.encode_height(shot))
	if new_records != old_records:
		for encoded: String in old_records:
			deltas.append(_delta("projectiles", "remove", encoded))
		new_records.sort()
		for encoded: String in new_records:
			deltas.append(_delta("projectiles", "append", encoded))
	return {"ok": true, "candidates": candidates, "events": events, "deltas": deltas}


## M3 retains the compact cell-boundary record, but resolves its straight ray
## against relative airborne body motion on every processed spatial boundary.
static func _advance_lightness_projectiles(state: Dictionary, tick: int) -> Dictionary:
	var candidates: Array[Dictionary] = []
	var events: Array[Dictionary] = []
	var deltas: Array[WorldDelta] = []
	var old_records: Array = state["projectiles"].duplicate()
	old_records.sort()
	var new_records: Array[String] = []
	for encoded: String in old_records:
		var shot := ProjectileRecord.decode(encoded, true, true)
		if shot.is_empty():
			push_error("RtHitRules: malformed lightness projectile record")
			return {"ok": false}
		if String(shot["damage_element"]) != "neutral" and not \
				(state.get("ruleset", {}).get("enabled_effect_kinds", []) as Array).has("elemental_damage"):
			return {"ok": false}
		var contact := Spatial.projectile_contact(state, shot)
		if not bool(contact.get("ok", false)):
			return {"ok": false}
		var projectile_id := String(shot["projectile_id"])
		if bool(contact["blocked"]):
			events.append({"kind": "projectile_expired", "projectile_id": projectile_id,
				"tick": tick, "reason": "blocked_or_out_of_bounds", "spatial_reason": contact["reason"],
				"point_fp": contact["point_fp"]})
			continue
		var target_id := String(contact["target_id"])
		if not target_id.is_empty():
			candidates.append({"source": "projectile", "hit_key": "%d|%s|0|%s" % [tick, projectile_id, target_id],
				"ledger_key": "%s|%s" % [projectile_id, target_id], "attacker_id": shot["owner_id"],
				"target_id": target_id, "base_damage": shot["damage"], "damage_channel": shot["damage_channel"],
				"accuracy_mod_bp": shot["accuracy_mod_bp"], "damage_element": shot["damage_element"],
				"poise_damage": shot["poise_damage"], "can_counter": shot["can_counter"],
				"control_kind": shot["control_kind"], "control_ticks": shot["control_ticks"],
				"control_chance_bp": shot["control_chance_bp"], "action_id": projectile_id,
				"incoming": [-int(shot["dx"]), -int(shot["dy"])]})
			events.append({"kind": "projectile_contact", "projectile_id": projectile_id,
				"target_id": target_id, "tick": tick, "point_fp": contact["point_fp"]})
			continue
		if tick < int(shot["next_tick"]):
			new_records.append(encoded)
			continue
		shot["remaining"] = int(shot["remaining"]) - 1
		if int(shot["remaining"]) <= 0:
			events.append({"kind": "projectile_expired", "projectile_id": projectile_id,
				"tick": tick, "reason": "range_exhausted"})
			continue
		shot["x"] = int(shot["x"]) + int(shot["dx"])
		shot["y"] = int(shot["y"]) + int(shot["dy"])
		shot["travelled"] = int(shot["travelled"]) + 1
		shot["next_tick"] = tick + int(shot["ticks_per_cell"])
		new_records.append(ProjectileRecord.encode_lightness(shot))
	if new_records != old_records:
		for encoded: String in old_records:
			deltas.append(_delta("projectiles", "remove", encoded))
		new_records.sort()
		for encoded: String in new_records:
			deltas.append(_delta("projectiles", "append", encoded))
	return {"ok": true, "candidates": candidates, "events": events, "deltas": deltas}


static func _terminal_result(state: Dictionary, tick: int) -> String:
	var objective := String(state.get("objective", ""))
	if not ["defeat", "defeat_or_escape"].has(objective):
		return ""
	var has_player := false
	var has_enemy := false
	var pending_reinforcements: bool = not state.get("reinforcement_queue", []).is_empty() or CivilResponse.prospective_threat(state)
	for actor_id: String in state["actors"]:
		var actor: Dictionary = state["actors"][actor_id]
		if not Participation.hostile(state, actor_id) or bool(actor["is_downed"]) or bool(actor.get("is_escaped", false)) \
				or bool(actor.get("lightness_pending_downed", false)):
			continue
		if actor["side"] == "player":
			has_player = true
		elif actor["side"] == "enemy":
			has_enemy = true
	var escape_actor_id := String(state.get("escape_actor_id", "hero"))
	if state["actors"].has(escape_actor_id) and bool(state["actors"][escape_actor_id]["is_downed"]):
		var last_enemy_downed_tick := -1
		for enemy_id: String in state["actors"]:
			var actor: Dictionary = state["actors"][enemy_id]
			if (not Participation.enabled(state.get("ruleset")) or Participation.hostile(state, enemy_id)) \
					and String(actor["side"]) == "enemy" and bool(actor["is_downed"]):
				last_enemy_downed_tick = maxi(last_enemy_downed_tick, int(actor.get("downed_tick", -1)))
		return "draw" if not has_enemy and not pending_reinforcements \
			and int(state["actors"][escape_actor_id].get("downed_tick", -1)) == tick \
			and last_enemy_downed_tick == tick else "defeat"
	# In mixed battles the escaped hero still qualifies for defeat victory. If an
	# ally falls after the hero leaves, escape completion resolves after hits.
	if objective == "defeat_or_escape" and state["actors"].has(escape_actor_id) \
			and bool(state["actors"][escape_actor_id].get("is_escaped", false)):
		has_player = true
	if has_player and has_enemy:
		return ""
	if has_player and not has_enemy and pending_reinforcements:
		return ""
	if not has_player and not has_enemy and not pending_reinforcements:
		return "draw"
	if not has_player:
		return "defeat"
	if Participation.awaiting_first_offense(state):
		return ""
	return "player_win" if has_player else "enemy_win"


static func _is_front_guard(target: Dictionary, candidate: Dictionary) -> bool:
	if not bool(target.get("is_guarding", false)) or String(target.get("lightness_phase", "idle")) == "air":
		return false
	var incoming: Array = candidate.get("incoming", [0, 0])
	var fx: int = int(target.get("guard_facing_x", 0))
	var fy: int = int(target.get("guard_facing_y", 0))
	var forward: int = int(incoming[0]) * fx + int(incoming[1]) * fy
	var lateral: int = absi(int(incoming[0]) * fy - int(incoming[1]) * fx)
	return forward > 0 and lateral <= forward


static func _add_control_request(requests: Dictionary, actor_id: String, duration: int,
		source: String, action_id: String) -> void:
	if not requests.has(actor_id):
		requests[actor_id] = {"duration": duration, "sources": [], "action_ids": []}
	var request: Dictionary = requests[actor_id]
	request["duration"] = maxi(int(request["duration"]), duration)
	if not request["sources"].has(source):
		request["sources"].append(source)
	if not action_id.is_empty() and not request["action_ids"].has(action_id):
		request["action_ids"].append(action_id)


static func _roll_legacy_hit(actor: Dictionary, cursor_text: String, accuracy_mod_bp: int,
		evasion: int) -> Dictionary:
	if evasion < 0 or accuracy_mod_bp < -10000 or accuracy_mod_bp > 10000:
		return {"ok": false, "diagnostic": "legacy hit inputs are outside their supported ranges"}
	var seed_text := String(actor.get("hit_rng_seed", ""))
	if not seed_text.is_valid_int() or not cursor_text.is_valid_int():
		return {"ok": false, "diagnostic": "legacy hit chance requires valid actor hit RNG seed and cursor"}
	var rng_service := RngServiceScript.new(int(seed_text))
	var stream: RngStream = rng_service.stream("battle")
	if stream == null:
		return {"ok": false, "diagnostic": "could not restore actor hit RNG stream"}
	stream.set_cursor(int(cursor_text))
	var hit_chance_bp := clampi(LEGACY_BASE_HIT_BP + accuracy_mod_bp
		- evasion * LEGACY_EVASION_TO_BP, LEGACY_HIT_FLOOR_BP, LEGACY_HIT_CEIL_BP)
	var roll := stream.next_int(1, 10000)
	return {"ok": true, "passed": roll <= hit_chance_bp,
		"hit_chance_bp": hit_chance_bp, "roll": roll, "cursor": str(stream.cursor())}


static func _foreground_ready_tick(actor: Dictionary, tick: int) -> int:
	var ready_tick := tick
	if String(actor.get("lightness_phase", "idle")) != "idle":
		ready_tick = maxi(ready_tick, int(actor.get("lightness_recovery_end_tick", tick)))
	var phase := String(actor.get("action_phase", "idle"))
	if ["windup", "active", "recovery"].has(phase):
		var action_end := int(actor.get("action_start_tick", tick)) \
			+ int(actor.get("action_windup_ticks", 0)) \
			+ int(actor.get("action_active_ticks", 0)) \
			+ int(actor.get("action_recovery_ticks", 0))
		ready_tick = maxi(ready_tick, action_end)
	if phase == "hard_cc":
		ready_tick = maxi(ready_tick, int(actor.get("hard_cc_until_tick", tick)))
	ready_tick = maxi(ready_tick, int(actor.get("guard_release_until_tick", tick)))
	return ready_tick


static func _roll_effect_chance(actor: Dictionary, cursor_text: String, chance_bp: int) -> Dictionary:
	if chance_bp < 0 or chance_bp > 10000:
		return {"ok": false, "diagnostic": "effect chance must be in [0,10000] basis points"}
	if chance_bp == 0:
		return {"ok": true, "passed": false, "advanced": false, "cursor": cursor_text}
	if chance_bp == 10000:
		return {"ok": true, "passed": true, "advanced": false, "cursor": cursor_text}
	var seed_text := String(actor.get("effect_rng_seed", ""))
	if not seed_text.is_valid_int() or not cursor_text.is_valid_int():
		return {"ok": false, "diagnostic": "chance-based effect requires a valid actor effect RNG seed and cursor"}
	var rng_service := RngServiceScript.new(int(seed_text))
	var stream: RngStream = rng_service.stream("battle")
	if stream == null:
		return {"ok": false, "diagnostic": "could not restore actor effect RNG stream"}
	stream.set_cursor(int(cursor_text))
	var passed := stream.next_int(1, 10000) <= chance_bp
	return {"ok": true, "passed": passed, "advanced": true, "cursor": str(stream.cursor())}


static func _delta(path: String, operation: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": operation, "value": value,
		"source_system": "combat_rt_lab", "reason": "RT-04 hit resolution"})


static func _apply_response(state: Dictionary, update: Dictionary) -> Dictionary:
	if update["deltas"].is_empty() and update["transitions"].is_empty():
		return state
	var result: Variant = Reducer.apply_with_dictionary_transitions(state, update["deltas"], update["transitions"])
	return result if typeof(result) == TYPE_DICTIONARY else {}


static func _apply(state: Dictionary, deltas: Array[WorldDelta]) -> Dictionary:
	var result: Variant = Reducer.apply(state, deltas)
	return result if typeof(result) == TYPE_DICTIONARY else {}


static func _projected_qi_for(actor_id: String, actors: Dictionary,
		projected_qi_by_actor: Dictionary) -> Variant:
	if projected_qi_by_actor.has(actor_id):
		return projected_qi_by_actor[actor_id]
	if not actors.has(actor_id):
		return null
	var stats: Variant = actors[actor_id].get("stats")
	if typeof(stats) != TYPE_DICTIONARY:
		return null
	var qi: Variant = stats.get("qi")
	var qi_max: Variant = stats.get("qi_max")
	if typeof(qi) != TYPE_INT or typeof(qi_max) != TYPE_INT \
			or int(qi) < 0 or int(qi_max) < int(qi):
		return null
	projected_qi_by_actor[actor_id] = int(qi)
	return int(qi)


static func _failed(reason: String) -> Dictionary:
	push_error("RtHitRules: " + reason)
	return {"ok": false, "state": {}, "events": [], "diagnostics": [reason]}
