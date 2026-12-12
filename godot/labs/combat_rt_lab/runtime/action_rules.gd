class_name RtActionRules
extends RefCounted
## Foreground action timing. Tick intervals are half-open; presentation has no authority.

const SourceAttack = preload("res://labs/combat_rt_lab/runtime/rt_source_attack_rules.gd")
const BASIC_WINDUP_TICKS := 10
const BASIC_ACTIVE_TICKS := 3
const BASIC_RECOVERY_TICKS := 15
const BASIC_BASE_DAMAGE := 1
const MIN_WINDUP_TICKS := 1
const MAX_ACTION_TICKS := 1000000
const POSITIVE_SPEED_POLICY := "source_ratio_cumulative_positive_v2"
const COUNTER_HARD_CC_TICKS := 24
const GUARD_BREAK_HARD_CC_TICKS := 36
const HARD_CC_PROTECTION_TICKS := 24
const HARD_CC_BUDGET_WINDOW_TICKS := 180
const HARD_CC_BUDGET_TICKS := 60
const ROOT_MAX_TICKS := 60
const ROOT_PROTECTION_TICKS := 30
const BurstRules = preload("res://labs/combat_rt_lab/runtime/burst_rules.gd")
const ElementRules = preload("res://labs/combat_rt_lab/runtime/rt_damage_element_rules.gd")
const Spatial = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")
const ProjectileRecord = preload("res://labs/combat_rt_lab/runtime/rt_projectile_record.gd")
const SupportRules = preload("res://labs/combat_rt_lab/runtime/rt_support_rules.gd")


static func start_basic_attack_deltas(state: Dictionary, actor_id: String,
		target_id: String, request_id: String) -> Dictionary:
	if not state["actors"].has(actor_id) or not state["actors"].has(target_id):
		return {"deltas": [], "diagnostic": "unknown attack actor or target"}
	var actor: Dictionary = state["actors"][actor_id]
	var target: Dictionary = state["actors"][target_id]
	if bool(actor["is_downed"]) or bool(target["is_downed"]) \
			or bool(actor.get("is_escaped", false)) or bool(target.get("is_escaped", false)) \
			or actor["side"] == target["side"]:
		return {"deltas": [], "diagnostic": "basic attack requires a living opposing target"}
	var dx: int = int(target["cell_x"]) - int(actor["cell_x"])
	var dy: int = int(target["cell_y"]) - int(actor["cell_y"])
	if not Spatial.lightness_enabled(state["board"]) and absi(dx) + absi(dy) != 1:
		return {"deltas": [], "diagnostic": "basic attack target must be cardinally adjacent at start"}
	return _start_profile_deltas(state, actor_id, target_id, request_id, {
		"shape": "single_adjacent", "range_cells": 1, "damage": BASIC_BASE_DAMAGE,
		"startup_ticks": BASIC_WINDUP_TICKS, "active_ticks": BASIC_ACTIVE_TICKS,
		"recovery_ticks": BASIC_RECOVERY_TICKS, "projectile_ticks_per_cell": 1,
	})


static func start_skill_deltas(state: Dictionary, actor_id: String, target_id: String,
		request_id: String, skill: RtSkillDef) -> Dictionary:
	if skill != null and skill.schema_version >= 8 and skill.action_kind == "support" \
			and SupportRules.is_enabled(state.get("ruleset", {})):
		return _start_support_deltas(state, actor_id, target_id, request_id, skill)
	if skill == null or skill.action_kind != "attack" \
			or not RtSkillDef.effects_are_supported(skill.effects):
		return {"deltas": [], "diagnostic": "RT-04 attack has an unsupported effect"}
	var profile := skill.to_dict()
	profile["control_kind"] = String(skill.effects[0]["kind"]) if not skill.effects.is_empty() else ""
	profile["control_ticks"] = int(skill.effects[0]["duration_ticks"]) \
		if not skill.effects.is_empty() else 0
	profile["control_chance_bp"] = int(skill.effects[0]["chance_bp"]) \
		if not skill.effects.is_empty() else 10000
	return _start_profile_deltas(state, actor_id, target_id, request_id, profile)


## Shared source-speed arithmetic for detached build admission. Burst is transient.
static func preview_action_phases(windup: int, active: int, recovery: int,
		speed_reference: int, source_speed: int, policy: String = "source_ratio_v1") -> Dictionary:
	if windup < 1 or active < 1 or recovery < 0 or speed_reference < 1 or source_speed < 1 \
			or windup > MAX_ACTION_TICKS or active > MAX_ACTION_TICKS \
			or recovery > MAX_ACTION_TICKS or speed_reference > MAX_ACTION_TICKS \
			or source_speed > MAX_ACTION_TICKS:
		return {"ok": false, "diagnostic": "action phase preview requires bounded positive timing/speed"}
	if policy == POSITIVE_SPEED_POLICY:
		return _scale_positive_action_phases(windup, active, recovery, speed_reference, source_speed)
	if policy != "source_ratio_v1":
		return {"ok": false, "diagnostic": "unknown source action speed policy"}
	return _scale_action_phases(windup, active, recovery, speed_reference, source_speed)


static func _start_support_deltas(state: Dictionary, actor_id: String, target_id: String,
		request_id: String, skill: RtSkillDef) -> Dictionary:
	var rules: Dictionary = state.get("ruleset", {})
	if not SupportRules.is_enabled(rules) or skill.schema_version < 8 \
			or skill.support_profile.get("kind", "") != "self_shield" \
			or target_id != actor_id or not state.get("actors", {}).has(actor_id):
		return {"deltas": [], "diagnostic": "support requires authored self-shield content and self target"}
	var actor: Dictionary = state["actors"][actor_id]
	var tick := int(state["combat_tick"])
	if bool(actor["is_downed"]) or bool(actor.get("is_escaped", false)) \
			or int(actor["stats"]["hp"]) <= 0 or String(actor["action_phase"]) != "idle" \
			or _lightness_busy(actor) or bool(actor.get("lightness_pending_downed", false)) \
			or tick < int(actor.get("action_delay_until_tick", 0)) \
			or tick < int(actor.get("hard_cc_until_tick", 0)) \
			or bool(actor.get("is_guarding", false)) or tick < int(actor.get("guard_release_until_tick", 0)):
		return {"deltas": [], "diagnostic": "actor cannot begin self support in its current foreground window"}
	if int(actor["stats"].get("qi", 0)) < skill.qi_cost:
		return {"deltas": [], "diagnostic": "insufficient Qi"}
	if skill.cooldown_action_windows > 0 and _skill_cooldown_remaining(actor, skill.id) != 0:
		return {"deltas": [], "diagnostic": "support skill cooldown is unavailable"}
	var windup := BurstRules.effective_startup(actor, skill.startup_ticks, tick)
	var active := skill.active_ticks
	var recovery := skill.recovery_ticks
	var speed_policy := String(rules.get("action_speed_policy", "none"))
	if speed_policy == POSITIVE_SPEED_POLICY:
		if int(rules.get("schema_version", 0)) < 15:
			return {"deltas": [], "diagnostic": "positive source timing requires ruleset schema15"}
		windup = mini(skill.startup_ticks, windup)
	if speed_policy in ["source_ratio_v1", POSITIVE_SPEED_POLICY]:
		var timing := preview_action_phases(windup, active, recovery,
			int(rules.get("action_speed_reference", 0)), int(actor["stats"].get("speed", 0)), speed_policy)
		if not bool(timing.get("ok", false)):
			return {"deltas": [], "diagnostic": timing.get("diagnostic", "invalid support timing")}
		windup = int(timing["windup_ticks"])
		active = int(timing["active_ticks"])
		recovery = int(timing["recovery_ticks"])
	var action_id := "act_%s_%d_%s" % [actor_id, tick, request_id]
	var values := {"action_phase": "windup", "action_id": action_id,
		"action_start_tick": tick, "action_windup_ticks": windup, "action_active_ticks": active,
		"action_recovery_ticks": recovery, "action_target_id": actor_id, "action_shape": "self",
		"action_range": 0, "action_base_damage": 0, "action_damage_channel": "physical",
		"action_facing_x": int(actor["facing_x"]), "action_facing_y": int(actor["facing_y"]),
		"action_projectile_ticks_per_cell": 1, "action_emitted": false, "action_poise_damage": 0,
		"action_root_ticks": 0, "action_control_kind": "", "action_control_ticks": 0,
		"action_control_chance_bp": 10000, "action_can_counter": false,
		"action_counter_window_start": -1, "action_counter_window_end": -1,
		"action_card_instance_id": "", "action_support_kind": "self_shield",
		"action_support_amount": int(skill.support_profile["amount"]), "action_skill_id": skill.id}
	# Clear optional attack pins only where the actor actually owns them.
	for field: String in ["action_accuracy_mod_bp", "action_aim_z", "action_aim_distance",
			"action_aim_x_fp", "action_aim_y_fp", "action_aim_distance_fp"]:
		if actor.has(field):
			values[field] = 0
	if actor.has("action_damage_element"):
		values["action_damage_element"] = "neutral"
	if actor.has("action_step_contact"):
		values["action_step_contact"] = false
	var deltas: Array[WorldDelta] = []
	for field: String in values:
		deltas.append(_delta("actors.%s.%s" % [actor_id, field], "set", values[field]))
	if skill.qi_cost > 0:
		deltas.append(_delta("actors.%s.stats.qi" % actor_id, "add", -skill.qi_cost))
	if skill.cooldown_action_windows > 0:
		deltas.append(_delta("actors.%s.deck_state.skill_cooldown_windows" % actor_id,
			"append", _cooldown_entry(skill.id, skill.cooldown_action_windows)))
	return {"deltas": deltas, "event": {"kind": "action_started", "action_kind": "support",
		"support_kind": "self_shield", "skill_id": skill.id, "action_id": action_id,
		"actor_id": actor_id, "target_id": actor_id, "start_tick": tick,
		"windup_end_tick": tick + windup, "active_end_tick": tick + windup + active,
		"recovery_end_tick": tick + windup + active + recovery}}


static func _start_profile_deltas(state: Dictionary, actor_id: String, target_id: String,
		request_id: String, profile: Dictionary) -> Dictionary:
	if not state["actors"].has(actor_id) or not state["actors"].has(target_id):
		return {"deltas": [], "diagnostic": "unknown attack actor or target"}
	var actor: Dictionary = state["actors"][actor_id]
	var target: Dictionary = state["actors"][target_id]
	if bool(actor["is_downed"]) or bool(target["is_downed"]) \
			or bool(actor.get("is_escaped", false)) or bool(target.get("is_escaped", false)) \
			or actor["side"] == target["side"]:
		return {"deltas": [], "diagnostic": "attack requires a living opposing target"}
	if String(actor["action_phase"]) != "idle" or _lightness_busy(actor) \
			or bool(actor.get("lightness_pending_downed", false)):
		return {"deltas": [], "diagnostic": "actor foreground action is busy"}
	if int(state["combat_tick"]) < int(actor.get("action_delay_until_tick", 0)):
		return {"deltas": [], "diagnostic": "actor's next foreground action window is delayed"}
	var skill_id := String(profile.get("id", ""))
	var cooldown_windows := int(profile.get("cooldown_action_windows", 0))
	if cooldown_windows < 0 or cooldown_windows > MAX_ACTION_TICKS \
			or (cooldown_windows > 0 and not skill_id.begins_with("rt.skill.")):
		return {"deltas": [], "diagnostic": "invalid skill cooldown profile"}
	if cooldown_windows > 0:
		var remaining_cooldown := _skill_cooldown_remaining(actor, skill_id)
		if remaining_cooldown < 0:
			return {"deltas": [], "diagnostic": "actor skill cooldown state is missing or invalid"}
		if remaining_cooldown > 0:
			return {"deltas": [], "diagnostic": "skill is cooling down for %d actor action window(s)" % remaining_cooldown}
	if int(state["combat_tick"]) < int(actor.get("hard_cc_until_tick", 0)):
		return {"deltas": [], "diagnostic": "actor is hard-controlled"}
	if bool(actor.get("is_guarding", false)) or int(state["combat_tick"]) < int(actor.get("guard_release_until_tick", 0)):
		return {"deltas": [], "diagnostic": "actor is guarding or recovering from guard"}
	var windup: int = int(profile.get("startup_ticks", 0))
	var base_windup: int = windup
	windup = BurstRules.effective_startup(actor, windup, int(state["combat_tick"]))
	var ruleset: Dictionary = state.get("ruleset", {})
	var speed_policy := String(ruleset.get("action_speed_policy", "none"))
	if speed_policy == POSITIVE_SPEED_POLICY:
		if int(ruleset.get("schema_version", 0)) < 15:
			return {"deltas": [], "diagnostic": "positive source timing requires ruleset schema15"}
		windup = mini(base_windup, windup)
	var active: int = int(profile.get("active_ticks", 0))
	var recovery: int = int(profile.get("recovery_ticks", 0))
	var range_cells: int = int(profile.get("range_cells", 0))
	var shape: String = String(profile.get("shape", ""))
	var damage: int = int(profile.get("damage", -1))
	var damage_channel := String(profile.get("damage_channel", "physical"))
	var damage_element := String(profile.get("damage_element", "neutral"))
	var elemental_damage_enabled := (ruleset.get("enabled_effect_kinds", []) as Array).has("elemental_damage")
	var ticks_per_cell: int = int(profile.get("projectile_ticks_per_cell", 1))
	var qi_cost: int = int(profile.get("qi_cost", 0))
	var poise_damage: int = int(profile.get("poise_damage", 0))
	var can_counter: bool = bool(profile.get("can_counter", false))
	var counter_window: Array = profile.get("counter_window", [])
	if can_counter:
		counter_window = BurstRules.effective_counter_window(counter_window, base_windup, windup)
	if windup < MIN_WINDUP_TICKS or windup > MAX_ACTION_TICKS \
			or active < 1 or active > MAX_ACTION_TICKS \
			or recovery < 0 or recovery > MAX_ACTION_TICKS \
			or range_cells < 1 or range_cells > 4096 or damage < 0 \
			or not RtSkillDef.DAMAGE_CHANNELS.has(damage_channel) \
			or not ElementRules.ELEMENTS.has(damage_element) \
			or (damage_element != "neutral" and not elemental_damage_enabled) \
			or poise_damage < 0 or qi_cost < 0 \
			or ticks_per_cell < 1 or ticks_per_cell > MAX_ACTION_TICKS \
			or not ["single_adjacent", "adjacent_all", "line_projectile"].has(shape) \
			or (shape == "adjacent_all" and range_cells != 1):
		return {"deltas": [], "diagnostic": "unsupported or invalid RT-04 attack profile"}
	if can_counter and (counter_window.size() != 2 or int(counter_window[0]) < 0 \
			or int(counter_window[0]) >= int(counter_window[1]) or int(counter_window[1]) > windup):
		return {"deltas": [], "diagnostic": "invalid counter window"}
	if speed_policy in ["source_ratio_v1", POSITIVE_SPEED_POLICY]:
		var speed_reference := int(ruleset.get("action_speed_reference", 0))
		var source_speed := int(actor.get("stats", {}).get("speed", 0))
		if speed_reference < 1 or source_speed < 1:
			return {"deltas": [], "diagnostic": "source speed policy requires positive reference and actor speed"}
		var scaled: Dictionary = preview_action_phases(windup, active, recovery, speed_reference, source_speed, speed_policy) \
			if speed_policy == POSITIVE_SPEED_POLICY else _scale_action_phases(windup, active, recovery, speed_reference, source_speed)
		if not bool(scaled.get("ok", false)):
			return {"deltas": [], "diagnostic": String(scaled.get("diagnostic", "action timing is outside supported limits"))}
		windup = int(scaled["windup_ticks"])
		active = int(scaled["active_ticks"])
		recovery = int(scaled["recovery_ticks"])
		if can_counter:
			counter_window = _scale_counter_window(counter_window, speed_reference,
				source_speed, windup)
	var dx: int = int(target["cell_x"]) - int(actor["cell_x"])
	var dy: int = int(target["cell_y"]) - int(actor["cell_y"])
	var distance: int = absi(dx) + absi(dy)
	var cardinal: bool = (dx == 0) != (dy == 0)
	var lightness_enabled := Spatial.lightness_enabled(state["board"])
	if not lightness_enabled and (distance < 1 or distance > range_cells or not cardinal):
		return {"deltas": [], "diagnostic": "attack target outside locked cardinal range"}
	var elevation_enabled := Spatial.is_enabled(state["board"])
	var step_contact := bool(profile.get("step_contact", false))
	var aim: Dictionary = {}
	if lightness_enabled:
		var target_is_airborne := bool(Spatial.actor_pose(state, target_id).get("airborne", false))
		var melee_facing: Array = [int(actor.get("facing_x", 0)), int(actor.get("facing_y", 0))] \
			if target_is_airborne and shape != "adjacent_all" else []
		if shape != "line_projectile" and not Spatial.actor_melee_contact(state,
				actor_id, target_id, range_cells, step_contact, melee_facing):
			return {"deltas": [], "diagnostic": "melee target lacks legal spatial contact"}
		if shape == "line_projectile":
			aim = Spatial.actor_aim_profile(state, actor_id, target_id, range_cells)
		else:
			var target_pose := Spatial.actor_pose(state, target_id)
			var from_pose := Spatial.actor_pose(state, actor_id)
			var air_target := bool(target_pose.get("airborne", false))
			aim = {"ok": bool(from_pose.get("ok", false)) and bool(target_pose.get("ok", false)),
				"z0": int(from_pose.get("z", 0)) + Spatial.MUZZLE_Z,
				"dz": int(target_pose.get("z", 0)) - int(from_pose.get("z", 0)),
				"aim_distance": maxi(1, distance), "aim_distance_fp": maxi(128, distance * 128),
				"aim_x_fp": int(target_pose.get("x_fp", 0)), "aim_y_fp": int(target_pose.get("y_fp", 0)),
				"dx": int(actor.get("facing_x", 0)) if air_target else signi(dx),
				"dy": int(actor.get("facing_y", 0)) if air_target else signi(dy)}
		if not bool(aim.get("ok", false)):
			return {"deltas": [], "diagnostic": "attack fixedpoint aim is invalid"}
	elif elevation_enabled:
		var from_cell := [int(actor["cell_x"]), int(actor["cell_y"])]
		var to_cell := [int(target["cell_x"]), int(target["cell_y"])]
		if shape != "line_projectile" and not Spatial.melee_contact(state["board"],
				from_cell, to_cell, range_cells, step_contact):
			return {"deltas": [], "diagnostic": "melee target lacks legal height contact"}
		aim = Spatial.aim_profile(state["board"], from_cell, to_cell)
		if not bool(aim.get("ok", false)):
			return {"deltas": [], "diagnostic": "attack height aim is invalid"}
	var face_x: int = clampi(dx, -1, 1)
	var face_y: int = clampi(dy, -1, 1)
	if lightness_enabled:
		face_x = int(aim["dx"])
		face_y = int(aim["dy"])
	var start_tick: int = int(state["combat_tick"])
	var action_id := "act_%s_%d_%s" % [actor_id, start_tick, request_id]
	var deltas: Array[WorldDelta] = [
		_delta("actors.%s.action_phase" % actor_id, "set", "windup"),
		_delta("actors.%s.action_id" % actor_id, "set", action_id),
		_delta("actors.%s.action_start_tick" % actor_id, "set", start_tick),
		_delta("actors.%s.action_windup_ticks" % actor_id, "set", windup),
		_delta("actors.%s.action_active_ticks" % actor_id, "set", active),
		_delta("actors.%s.action_recovery_ticks" % actor_id, "set", recovery),
		_delta("actors.%s.action_target_id" % actor_id, "set", target_id),
		_delta("actors.%s.action_shape" % actor_id, "set", shape),
		_delta("actors.%s.action_range" % actor_id, "set", range_cells),
		_delta("actors.%s.action_base_damage" % actor_id, "set", damage),
		_delta("actors.%s.action_damage_channel" % actor_id, "set", damage_channel),
		_delta("actors.%s.action_facing_x" % actor_id, "set", face_x),
		_delta("actors.%s.action_facing_y" % actor_id, "set", face_y),
		_delta("actors.%s.action_projectile_ticks_per_cell" % actor_id, "set", ticks_per_cell),
		_delta("actors.%s.action_emitted" % actor_id, "set", false),
		_delta("actors.%s.action_poise_damage" % actor_id, "set", poise_damage),
		_delta("actors.%s.action_root_ticks" % actor_id, "set",
			int(profile.get("control_ticks", 0)) if String(profile.get("control_kind", "")) == "root" else 0),
		_delta("actors.%s.action_control_kind" % actor_id, "set", String(profile.get("control_kind", ""))),
		_delta("actors.%s.action_control_ticks" % actor_id, "set", int(profile.get("control_ticks", 0))),
		_delta("actors.%s.action_control_chance_bp" % actor_id, "set",
			int(profile.get("control_chance_bp", 10000))),
		_delta("actors.%s.action_can_counter" % actor_id, "set", can_counter),
		_delta("actors.%s.action_counter_window_start" % actor_id, "set", int(counter_window[0]) if can_counter else -1),
		_delta("actors.%s.action_counter_window_end" % actor_id, "set", int(counter_window[1]) if can_counter else -1),
		_delta("actors.%s.action_card_instance_id" % actor_id, "set", ""),
		_delta("actors.%s.facing_x" % actor_id, "set", face_x),
		_delta("actors.%s.facing_y" % actor_id, "set", face_y),
	]
	if elemental_damage_enabled:
		deltas.append(_delta("actors.%s.action_damage_element" % actor_id, "set", damage_element))
	deltas.append_array(SupportRules.clear_deltas(actor_id, actor))
	if elevation_enabled:
		deltas.append(_delta("actors.%s.action_step_contact" % actor_id, "set", step_contact))
		deltas.append(_delta("actors.%s.action_aim_z" % actor_id, "set", int(aim["z0"]) + int(aim["dz"])))
		deltas.append(_delta("actors.%s.action_aim_distance" % actor_id, "set", int(aim["aim_distance"])))
	if lightness_enabled:
		for field: String in ["aim_x_fp", "aim_y_fp", "aim_distance_fp"]:
			deltas.append(_delta("actors.%s.action_%s" % [actor_id, field], "set", int(aim[field])))
	if String(state.get("ruleset", {}).get("hit_chance_policy", "")) == "legacy_skill_evasion_v1":
		deltas.append(_delta("actors.%s.action_accuracy_mod_bp" % actor_id, "set",
			int(profile.get("accuracy_mod_bp", 0))))
	var current_qi: int = int(actor["stats"].get("qi", 0))
	if current_qi < qi_cost:
		return {"deltas": [], "diagnostic": "insufficient Qi"}
	if qi_cost > 0:
		deltas.append(_delta("actors.%s.stats.qi" % actor_id, "add", -qi_cost))
	if cooldown_windows > 0:
		deltas.append(_delta("actors.%s.deck_state.skill_cooldown_windows" % actor_id,
			"append", _cooldown_entry(skill_id, cooldown_windows)))
	return {"deltas": deltas, "event": {"kind": "action_started", "action_id": action_id,
		"actor_id": actor_id, "target_id": target_id, "start_tick": start_tick,
		"windup_end_tick": start_tick + windup, "active_end_tick": start_tick + windup + active,
		"recovery_end_tick": start_tick + windup + active + recovery}}


## Integer cumulative deadlines. Only the explicit schema15 policy borrows from
## recovery or extends a cycle to preserve each authored positive phase.
static func _scale_positive_action_phases(windup: int, active: int, recovery: int,
		speed_reference: int, source_speed: int) -> Dictionary:
	@warning_ignore("integer_division")
	var end_w: int = maxi(1, (windup * speed_reference + source_speed - 1) / source_speed)
	@warning_ignore("integer_division")
	var ideal_a: int = ((windup + active) * speed_reference + source_speed - 1) / source_speed
	var end_a: int = maxi(end_w + 1, ideal_a)
	@warning_ignore("integer_division")
	var ideal_r: int = ((windup + active + recovery) * speed_reference + source_speed - 1) / source_speed
	var end_r: int = maxi(end_a + (1 if recovery > 0 else 0), ideal_r)
	if end_r > MAX_ACTION_TICKS:
		return {"ok": false, "diagnostic": "scaled action cycle exceeds supported limits"}
	return {"ok": true, "windup_ticks": end_w, "active_ticks": end_a - end_w,
		"recovery_ticks": end_r - end_a, "diagnostic": ""}


static func _scale_action_phases(windup: int, active: int, recovery: int,
		speed_reference: int, source_speed: int) -> Dictionary:
	var scaled_windup := _ceil_scaled_tick(windup, speed_reference, source_speed)
	var scaled_active_end := _ceil_scaled_tick(windup + active, speed_reference, source_speed)
	var scaled_recovery_end := _ceil_scaled_tick(windup + active + recovery,
		speed_reference, source_speed)
	var scaled_active := scaled_active_end - scaled_windup
	var scaled_recovery := scaled_recovery_end - scaled_active_end
	if scaled_windup < MIN_WINDUP_TICKS or scaled_windup > MAX_ACTION_TICKS \
			or scaled_active < 1 or scaled_active > MAX_ACTION_TICKS \
			or scaled_recovery < 0 or scaled_recovery > MAX_ACTION_TICKS \
			or scaled_recovery_end > MAX_ACTION_TICKS:
		return {"ok": false, "diagnostic": "source speed ratio collapses a phase or exceeds RT action timing limits"}
	return {"ok": true, "windup_ticks": scaled_windup,
		"active_ticks": scaled_active, "recovery_ticks": scaled_recovery}


static func _scale_counter_window(window: Array, speed_reference: int,
		source_speed: int, scaled_windup: int) -> Array:
	if window.size() != 2:
		return []
	var start := _ceil_scaled_tick(int(window[0]), speed_reference, source_speed)
	var end := _ceil_scaled_tick(int(window[1]), speed_reference, source_speed)
	start = clampi(start, 0, scaled_windup - 1)
	end = clampi(end, start + 1, scaled_windup)
	return [start, end]


static func _ceil_scaled_tick(tick: int, speed_reference: int, source_speed: int) -> int:
	var numerator := tick * speed_reference
	var quotient := floori(float(numerator) / float(source_speed))
	return quotient if numerator % source_speed == 0 else quotient + 1


## Read-only query for policies using the actor's projected cooldown ledger.
## Missing or malformed cooldown data is -1; an absent skill entry is ready (0).
static func skill_cooldown_remaining(actor: Dictionary, skill_id: String) -> int:
	return _skill_cooldown_remaining(actor, skill_id)


static func _skill_cooldown_remaining(actor: Dictionary, skill_id: String) -> int:
	var deck_state: Variant = actor.get("deck_state", {})
	if typeof(deck_state) != TYPE_DICTIONARY \
			or not deck_state.has("skill_cooldown_windows") \
			or typeof(deck_state["skill_cooldown_windows"]) != TYPE_ARRAY:
		return -1
	var found := false
	var remaining := 0
	for entry_value in deck_state["skill_cooldown_windows"]:
		var entry: Dictionary = _parse_cooldown_entry(entry_value)
		if entry.is_empty():
			return -1
		if String(entry["skill_id"]) == skill_id:
			if found:
				return -1
			found = true
			remaining = int(entry["remaining_windows"])
	return remaining


static func _cooldown_entry(skill_id: String, remaining_windows: int) -> String:
	return "%s|%d" % [skill_id, remaining_windows]


static func _parse_cooldown_entry(value: Variant) -> Dictionary:
	if typeof(value) != TYPE_STRING:
		return {}
	var separator := String(value).rfind("|")
	if separator <= 0:
		return {}
	var skill_id := String(value).substr(0, separator)
	var remaining_text := String(value).substr(separator + 1)
	if not skill_id.begins_with("rt.skill.") or not remaining_text.is_valid_int():
		return {}
	var remaining := int(remaining_text)
	if remaining <= 0:
		return {}
	return {"skill_id": skill_id, "remaining_windows": remaining}


static func _cooldown_window_deltas(actor_id: String, actor: Dictionary) -> Array[WorldDelta]:
	var deck_state: Variant = actor.get("deck_state", {})
	if typeof(deck_state) != TYPE_DICTIONARY \
			or not deck_state.has("skill_cooldown_windows"):
		return []
	var current_entries: Variant = deck_state["skill_cooldown_windows"]
	if typeof(current_entries) != TYPE_ARRAY or current_entries.is_empty():
		return []
	var next_entries: Array[String] = []
	for entry_value in current_entries:
		var entry: Dictionary = _parse_cooldown_entry(entry_value)
		if entry.is_empty():
			push_error("RtActionRules: skill cooldown window entry is invalid")
			return []
		var remaining := int(entry["remaining_windows"])
		if remaining > 1:
			next_entries.append(_cooldown_entry(String(entry["skill_id"]), remaining - 1))
	next_entries.sort()
	var path := "actors.%s.deck_state.skill_cooldown_windows" % actor_id
	var deltas: Array[WorldDelta] = []
	for entry_value in current_entries:
		deltas.append(_delta(path, "remove", entry_value))
	for entry in next_entries:
		deltas.append(_delta(path, "append", entry))
	return deltas


## Authored traversal owns one foreground window even when absolute hard control
## overlaps its recovery. Caller finishes the active card separately, once.
static func finish_foreground_window_deltas(state: Dictionary, actor_id: String) -> Array[WorldDelta]:
	if not state.get("actors", {}).has(actor_id):
		return []
	var actor: Dictionary = state["actors"][actor_id]
	if not actor.has("lightness_window_finished") or bool(actor["lightness_window_finished"]):
		return []
	var deltas := _cooldown_window_deltas(actor_id, actor)
	deltas.append(_delta("actors.%s.lightness_window_finished" % actor_id, "set", true))
	return deltas


static func finish_terminal_support_deltas(state: Dictionary) -> Array[WorldDelta]:
	var deltas: Array[WorldDelta] = []
	var ids: Array = state["actors"].keys()
	ids.sort()
	for actor_id: String in ids:
		var actor: Dictionary = state["actors"][actor_id]
		if actor.get("action_support_kind", "") != "self_shield":
			continue
		deltas.append_array(SupportRules.clear_deltas(actor_id, actor))
		deltas.append(_delta("actors.%s.action_phase" % actor_id, "set", "idle"))
		deltas.append(_delta("actors.%s.action_id" % actor_id, "set", ""))
		deltas.append_array(_cooldown_window_deltas(actor_id, actor))
	return deltas


static func _lightness_busy(actor: Dictionary) -> bool:
	return String(actor.get("lightness_phase", "idle")) != "idle"


static func advance_phases(state: Dictionary, tick: int) -> Dictionary:
	var deltas: Array[WorldDelta] = []
	var events: Array[Dictionary] = []
	var actor_ids: Array = state["actors"].keys()
	actor_ids.sort()
	for actor_id in actor_ids:
		var actor: Dictionary = state["actors"][actor_id]
		if bool(actor["is_downed"]) or bool(actor.get("is_escaped", false)):
			continue
		if int(actor.get("root_until_tick", 0)) > 0 and tick == int(actor["root_until_tick"]):
			events.append({"kind": "root_ended", "actor_id": actor_id, "tick": tick})
		var phase: String = String(actor["action_phase"])
		var action_id: String = String(actor["action_id"])
		if phase == "hard_cc":
			if tick >= int(actor.get("hard_cc_until_tick", 0)):
				deltas.append(_delta("actors.%s.action_phase" % actor_id, "set", "idle"))
				deltas.append_array(SupportRules.clear_deltas(actor_id, actor))
				if not _lightness_busy(actor):
					deltas.append(_delta("actors.%s.action_id" % actor_id, "set", ""))
				if bool(actor.get("hard_cc_window_pending", true)):
					deltas.append_array(_cooldown_window_deltas(actor_id, actor))
				if actor.has("hard_cc_window_pending"):
					deltas.append(_delta("actors.%s.hard_cc_window_pending" % actor_id, "set", true))
				events.append({"kind": "hard_cc_ended", "actor_id": actor_id, "tick": tick})
			continue
		var start: int = int(actor["action_start_tick"])
		var active_start: int = start + int(actor["action_windup_ticks"])
		var active_end: int = active_start + int(actor["action_active_ticks"])
		var recovery_end: int = active_end + int(actor["action_recovery_ticks"])
		if phase == "windup" and tick >= active_start:
			deltas.append(_delta("actors.%s.action_phase" % actor_id, "set", "active"))
			events.append({"kind": "phase_changed", "actor_id": actor_id,
				"action_id": action_id, "from": "windup", "to": "active", "tick": tick})
			if actor["action_shape"] == "line_projectile" and not bool(actor["action_emitted"]):
				var shot := _projectile_record(actor, actor_id, tick, state["board"])
				deltas.append(_delta("projectiles", "append", shot))
				deltas.append(_delta("actors.%s.action_emitted" % actor_id, "set", true))
				events.append({"kind": "projectile_spawned", "projectile_id": shot.split("|", false)[0],
					"actor_id": actor_id, "tick": tick})
			elif actor.get("action_support_kind", "") == "self_shield" and not bool(actor["action_emitted"]):
				var shield_before := int(actor["shield"])
				var shield_after := maxi(shield_before, int(actor["action_support_amount"]))
				deltas.append(_delta("actors.%s.shield" % actor_id, "set", shield_after))
				deltas.append(_delta("actors.%s.action_emitted" % actor_id, "set", true))
				events.append({"kind": "support_effect_resolved", "actor_id": actor_id,
					"action_id": action_id, "skill_id": actor["action_skill_id"], "tick": tick,
					"effect_kind": "self_shield", "amount": int(actor["action_support_amount"]),
					"shield_before": shield_before, "shield_after": shield_after})
		elif phase == "active" and tick >= active_end:
			var next_phase := "recovery" if int(actor["action_recovery_ticks"]) > 0 else "idle"
			deltas.append(_delta("actors.%s.action_phase" % actor_id, "set", next_phase))
			events.append({"kind": "phase_changed", "actor_id": actor_id,
				"action_id": action_id, "from": "active", "to": next_phase, "tick": tick})
			if next_phase == "idle":
				deltas.append_array(SupportRules.clear_deltas(actor_id, actor))
				deltas.append(_delta("actors.%s.action_id" % actor_id, "set", ""))
				deltas.append_array(_cooldown_window_deltas(actor_id, actor))
		elif phase == "recovery" and tick >= recovery_end:
			deltas.append_array(SupportRules.clear_deltas(actor_id, actor))
			deltas.append(_delta("actors.%s.action_phase" % actor_id, "set", "idle"))
			deltas.append(_delta("actors.%s.action_id" % actor_id, "set", ""))
			deltas.append_array(_cooldown_window_deltas(actor_id, actor))
			events.append({"kind": "phase_changed", "actor_id": actor_id,
				"action_id": action_id, "from": "recovery", "to": "idle", "tick": tick})
	return {"deltas": deltas, "events": events}


static func resolve_hard_control_requests(state: Dictionary, requests: Dictionary, tick: int) -> Dictionary:
	var deltas: Array[WorldDelta] = []
	var events: Array[Dictionary] = []
	var accepted: Dictionary = {}
	var actor_ids: Array = requests.keys()
	actor_ids.sort()
	for actor_id_value in actor_ids:
		var actor_id := String(actor_id_value)
		if not state["actors"].has(actor_id):
			continue
		var actor: Dictionary = state["actors"][actor_id]
		var request: Dictionary = requests[actor_id]
		var reason := ""
		if bool(actor["is_downed"]) or bool(actor.get("is_escaped", false)) \
				or int(actor["stats"]["hp"]) <= 0:
			reason = "downed"
		elif tick < int(actor.get("hard_cc_until_tick", 0)):
			reason = "already_controlled"
		elif tick < int(actor.get("hard_cc_protection_until_tick", 0)):
			reason = "protected"
		var history: Array = actor.get("hard_cc_tick_history", []).duplicate()
		var recent: Array[int] = []
		for controlled_tick in history:
			if int(controlled_tick) >= tick - HARD_CC_BUDGET_WINDOW_TICKS + 1:
				recent.append(int(controlled_tick))
		var remaining_budget: int = maxi(0, HARD_CC_BUDGET_TICKS - recent.size())
		var duration: int = mini(int(request.get("duration", 0)), remaining_budget)
		if reason.is_empty() and duration <= 0:
			reason = "budget_exhausted"
		if not reason.is_empty():
			events.append({"kind": "control_rejected", "control": "hard_cc", "actor_id": actor_id,
				"tick": tick, "reason": reason, "requested_ticks": int(request.get("duration", 0))})
			continue
		var sources: Array = request.get("sources", []).duplicate()
		sources.sort()
		var related_actions: Array = request.get("action_ids", []).duplicate()
		related_actions.sort()
		for old_tick in history:
			if int(old_tick) < tick - HARD_CC_BUDGET_WINDOW_TICKS + 1:
				deltas.append(_delta("actors.%s.hard_cc_tick_history" % actor_id, "remove", int(old_tick)))
		for offset in duration:
			deltas.append(_delta("actors.%s.hard_cc_tick_history" % actor_id, "append", tick + offset))
		deltas.append(_delta("actors.%s.hard_cc_until_tick" % actor_id, "set", tick + duration))
		deltas.append(_delta("actors.%s.hard_cc_protection_until_tick" % actor_id, "set",
			tick + duration + HARD_CC_PROTECTION_TICKS))
		deltas.append(_delta("actors.%s.action_phase" % actor_id, "set", "hard_cc"))
		deltas.append_array(SupportRules.clear_deltas(actor_id, actor))
		if not _lightness_busy(actor):
			deltas.append(_delta("actors.%s.action_id" % actor_id, "set", ""))
		if actor.has("hard_cc_window_pending"):
			deltas.append(_delta("actors.%s.hard_cc_window_pending" % actor_id, "set", not _lightness_busy(actor)))
		if bool(actor.get("is_guarding", false)):
			deltas.append(_delta("actors.%s.is_guarding" % actor_id, "set", false))
			deltas.append(_delta("actors.%s.guard_release_until_tick" % actor_id, "set", tick + 3))
		accepted[actor_id] = duration
		events.append({"kind": "hard_cc_started", "control": "hard_cc", "actor_id": actor_id,
			"tick": tick, "duration_ticks": duration, "requested_ticks": int(request.get("duration", 0)),
			"sources": sources, "related_action_ids": related_actions})
	return {"deltas": deltas, "events": events, "accepted": accepted}


static func request_root(state: Dictionary, actor_id: String, tick: int, duration: int, source: String) -> Dictionary:
	var result := resolve_root_requests(state, [{"actor_id": actor_id, "duration": duration, "source": source}], tick)
	return {"deltas": result["deltas"], "events": result["events"],
		"accepted": result["accepted"].has(actor_id)}


static func resolve_root_requests(state: Dictionary, requests: Array, tick: int) -> Dictionary:
	var merged: Dictionary = {}
	for request in requests:
		if typeof(request) != TYPE_DICTIONARY:
			continue
		var actor_id := String(request.get("actor_id", ""))
		if actor_id.is_empty():
			continue
		if not merged.has(actor_id):
			merged[actor_id] = {"duration": 0, "sources": []}
		var entry: Dictionary = merged[actor_id]
		entry["duration"] = maxi(int(entry["duration"]), int(request.get("duration", 0)))
		var source := String(request.get("source", "unknown"))
		if not entry["sources"].has(source):
			entry["sources"].append(source)
	var deltas: Array[WorldDelta] = []
	var events: Array[Dictionary] = []
	var accepted: Dictionary = {}
	var actor_ids: Array = merged.keys()
	actor_ids.sort()
	for actor_id_value in actor_ids:
		var actor_id := String(actor_id_value)
		var request: Dictionary = merged[actor_id]
		if not state["actors"].has(actor_id) or int(request["duration"]) < 1:
			events.append({"kind": "control_rejected", "control": "root", "actor_id": actor_id,
				"tick": tick, "reason": "invalid_request"})
			continue
		var actor: Dictionary = state["actors"][actor_id]
		var reason := ""
		if bool(actor["is_downed"]) or bool(actor.get("is_escaped", false)) \
				or int(actor["stats"]["hp"]) <= 0:
			reason = "downed"
		elif tick < int(actor.get("root_until_tick", 0)):
			reason = "already_rooted"
		elif tick < int(actor.get("root_protection_until_tick", 0)):
			reason = "protected"
		if not reason.is_empty():
			events.append({"kind": "control_rejected", "control": "root", "actor_id": actor_id,
				"tick": tick, "reason": reason, "sources": request["sources"].duplicate()})
			continue
		var duration: int = mini(int(request["duration"]), ROOT_MAX_TICKS)
		var sources: Array = request["sources"].duplicate()
		sources.sort()
		deltas.append(_delta("actors.%s.root_until_tick" % actor_id, "set", tick + duration))
		deltas.append(_delta("actors.%s.root_protection_until_tick" % actor_id, "set",
			tick + duration + ROOT_PROTECTION_TICKS))
		accepted[actor_id] = duration
		events.append({"kind": "root_started", "actor_id": actor_id, "tick": tick,
			"duration_ticks": duration, "sources": sources})
	return {"deltas": deltas, "events": events, "accepted": accepted}


static func _projectile_record(actor: Dictionary, actor_id: String, tick: int,
		board: Dictionary = {}) -> String:
	var projectile_id: String = String(actor["action_id"]) + "_p0"
	var control_kind := String(actor.get("action_control_kind", ""))
	var control_ticks := int(actor.get("action_control_ticks", 0))
	var control_chance_bp := int(actor.get("action_control_chance_bp", 10000))
	if control_kind.is_empty() and int(actor.get("action_root_ticks", 0)) > 0:
		control_kind = "root"
		control_ticks = int(actor["action_root_ticks"])
		control_chance_bp = 10000
	var committed_damage := int(actor["action_base_damage"])
	if actor.has(SourceAttack.PROFILE_KEY):
		# New source-profile content locks the whole attack term at release.
		# Old actors keep their original serialized damage and impact arithmetic.
		var source_attack := SourceAttack.effective_attack(actor, true)
		committed_damage += int(source_attack["attack"])
	var fields: Array[String] = [projectile_id, actor_id, String(actor["side"]),
		str(actor["cell_x"]), str(actor["cell_y"]), str(actor["action_facing_x"]),
		str(actor["action_facing_y"]), str(tick + int(actor["action_projectile_ticks_per_cell"])),
		str(actor["action_range"]), str(committed_damage),
		str(actor["action_projectile_ticks_per_cell"]), str(int(actor["action_poise_damage"])),
		str(int(actor["action_can_counter"])), control_kind if not control_kind.is_empty() else "none",
		str(control_ticks), str(control_chance_bp), String(actor.get("action_damage_channel", "physical"))]
	var damage_element := String(actor.get("action_damage_element", "neutral"))
	if actor.has("action_accuracy_mod_bp") or damage_element != "neutral":
		fields.append(str(actor.get("action_accuracy_mod_bp", 0)))
	if damage_element != "neutral":
		fields.append(damage_element)
	if Spatial.is_enabled(board):
		# Preserve current horizontal release position and committed facing. Only
		# the target's aim height/distance are frozen at accepted action start.
		while fields.size() < 18:
			fields.append("0")
		if fields.size() < 19:
			fields.append(damage_element)
		var z0: int = Spatial.height_z(board, [int(actor["cell_x"]), int(actor["cell_y"])]) + Spatial.MUZZLE_Z
		fields.append_array([ProjectileRecord.LIGHTNESS_MARKER if Spatial.lightness_enabled(board) else ProjectileRecord.MARKER, str(z0),
			str(int(actor["action_aim_z"]) - z0), str(actor["action_aim_distance_fp"] if Spatial.lightness_enabled(board) \
			else actor["action_aim_distance"]), "0"])
	return "|".join(fields)


static func _delta(path: String, operation: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": operation, "value": value,
		"source_system": "combat_rt_lab", "reason": "RT-04 action timing"})
