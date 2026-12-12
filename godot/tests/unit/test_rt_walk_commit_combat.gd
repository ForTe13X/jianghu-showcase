extends GutTest
## Midpoint follow-up: contact/control at the real boundary, height and terminal.
## Contact fixtures disable accuracy/passives explicitly; they are not balance runs.

const DIR := "res://labs/combat_rt_lab/data/experiments/escort_traversal_v1"
const RULE := "rt.ruleset.escort_traversal_trial_v1"
const SCENE := "rt.scenario.escort_traversal_measure_lightness_v1"
const JUMP := "rt.skill.escort_zhuifeng_trial_v1"
const LINK := "escort_drain_east_v1"
# Fixture ray base4 + the authored archer's attack3 - explicit defense0.
const CONTACT_HP_DAMAGE := 7
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Rules = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Scenarios = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Skills = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const Decks = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Action = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const Walk = preload("res://labs/combat_rt_lab/runtime/rt_walk_commit_rules.gd")
const Spatial = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")
const Record = preload("res://labs/combat_rt_lab/runtime/rt_projectile_record.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")

var _base: Dictionary = {}
var _content: Dictionary = {}
var _events: Array = []


func before_all() -> void:
	var value: Variant = Loader.load_directory(DIR)
	assert_typeof(value, TYPE_DICTIONARY)
	if value is Dictionary: _base = value


func before_each() -> void:
	_events = []


func test_same_released_ray_hits_old_source_but_new_midpoint_step_leaves_its_lane() -> void:
	for policy: String in ["end_step", "midpoint_v1"]:
		var state := _state(policy, {"player": [10, 4], "gallery_archer": [10, 6]})
		if state.is_empty(): return
		state = _add_ray(state, 16)
		var initial_hp: int = state["actors"]["player"]["stats"]["hp"]
		state = _step(state, [_command(state, "player", "move", {"cell": [11, 4]})])
		assert_eq(state["actors"]["player"]["move_finish_tick"], 20)
		state = _until(state, 10)
		assert_eq(_cell(state, "player"), [10, 4])
		assert_eq(state["actors"]["player"]["stats"]["hp"], initial_hp)
		state = _step(state, []) # P1 midpoint 10 before closed body contact at 10.
		assert_eq(state["spatial_tick"], 10)
		if policy == "midpoint_v1":
			assert_eq(_cell(state, "player"), [11, 4])
			assert_eq(state["actors"]["player"]["stats"]["hp"], initial_hp)
			assert_true(state["actors"]["player"]["is_moving"])
		else:
			assert_eq(_cell(state, "player"), [10, 4])
			assert_eq(state["actors"]["player"]["stats"]["hp"], initial_hp - CONTACT_HP_DAMAGE)
		_events = []


func test_starting_late_does_not_grant_source_invulnerability() -> void:
	var state := _state("midpoint_v1", {"player": [10, 4], "gallery_archer": [10, 6]})
	if state.is_empty(): return
	state = _add_ray(state, 16)
	state = _until(state, 5)
	state = _step(state, [_command(state, "player", "move", {"cell": [11, 4]})])
	assert_eq(state["actors"]["player"]["move_commit_tick"], 15)
	state = _until(state, 11)
	assert_eq(_cell(state, "player"), [10, 4])
	assert_eq(state["actors"]["player"]["stats"]["hp"], 120 - CONTACT_HP_DAMAGE)
	assert_false(state["actors"]["player"]["move_committed"])


func test_destination_body_is_hittable_on_exact_commit_boundary() -> void:
	var state := _state("midpoint_v1", {"player": [10, 4], "gallery_archer": [11, 6]})
	if state.is_empty(): return
	state = _add_ray(state, 16, 11)
	state = _step(state, [_command(state, "player", "move", {"cell": [11, 4]})])
	state = _until(state, 10)
	assert_eq(state["actors"]["player"]["stats"]["hp"], 120)
	state = _step(state, [])
	assert_eq(_cell(state, "player"), [11, 4])
	assert_eq(state["actors"]["player"]["stats"]["hp"], 120 - CONTACT_HP_DAMAGE)
	assert_eq(_count("move_committed"), 1)
	assert_eq(_count("hit"), 1)


func test_real_root_and_stun_before_at_after_commit_preserve_the_right_cell() -> void:
	for kind: String in ["root", "stun"]:
		for hit_tick: int in [9, 10, 11]:
			var state := _state("midpoint_v1", {"player": [10, 4], "gallery_archer": [12, 4]})
			if state.is_empty(): return
			state = _start_control(state, kind, hit_tick)
			state = _step(state, [_command(state, "player", "move", {"cell": [11, 4]})])
			state = _until(state, hit_tick + 1)
			assert_false(state["actors"]["player"]["is_moving"], "accepted control cancels in the SAME hit boundary")
			assert_eq(_cell(state, "player"), [10, 4] if hit_tick < 10 else [11, 4])
			assert_eq(state["move_reservations"], [])
			assert_eq(state["actors"]["player"]["move_commit_tick"], 0)
			assert_false(state["actors"]["player"]["move_committed"])
			assert_eq(_count("movement_cancelled"), 1)
			assert_eq(Walk.state_diagnostic(state), "")
			state = _until(state, 26)
			assert_eq(_cell(state, "player"), [10, 4] if hit_tick < 10 else [11, 4], "no delayed transfer or rebound")
			_events = []


func test_stair_commit_changes_authoritative_body_height_before_finish_and_attacks_remain_legal() -> void:
	var state := _state("midpoint_v1", {"player": [9, 3], "gallery_archer": [10, 4]})
	if state.is_empty(): return
	state = _step(state, [_command(state, "player", "move", {"cell": [10, 3]})])
	assert_eq(state["actors"]["player"]["move_finish_tick"], 24)
	assert_eq(state["actors"]["player"]["move_commit_tick"], 12)
	state = _until(state, 12)
	assert_eq(Spatial.actor_pose(state, "player")["z"], 0)
	assert_false(Spatial.actor_melee_contact(state, "gallery_archer", "player", 1))
	state = _step(state, [])
	assert_eq(Spatial.actor_pose(state, "player")["z"], 128)
	assert_true(Spatial.actor_melee_contact(state, "gallery_archer", "player", 1))
	assert_true(state["actors"]["player"]["is_moving"])
	var attack := Action.start_basic_attack_deltas(state, "player", "gallery_archer", "walking_attack")
	assert_false(attack["deltas"].is_empty(), "midpoint does not silently forbid an existing walking attack")
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured.get("ok", false), str(captured.get("diagnostic", "")))
	if captured.get("ok", false):
		var restored := Codec.decode_checkpoint(Codec.encode_checkpoint(captured["checkpoint"]), _content)
		assert_true(restored.get("ok", false), str(restored.get("diagnostic", "")))


func test_mid_step_rate_change_only_changes_next_locked_segment_and_mode_change_preserves_current() -> void:
	var state := _state("midpoint_v1", {"player": [10, 4], "gallery_archer": [12, 7]})
	if state.is_empty(): return
	state = _step(state, [_command(state, "player", "move", {"cell": [11, 4]})])
	state = _apply(state, [_delta("actors.player.move_rate_bp", "set", 15000)])
	state = _step(state, [_command(state, "player", "set_mode", {"mode": "assist"})])
	assert_eq(state["actors"]["player"]["move_commit_tick"], 10)
	assert_eq(state["actors"]["player"]["move_finish_tick"], 20)
	# Switch back before the next evaluation can issue an ordinary proposal.
	state = _step(state, [_command(state, "player", "set_mode", {"mode": "manual"})])
	state = _until(state, 21)
	state = _step(state, [_command(state, "player", "move", {"cell": [10, 4]})])
	assert_eq(state["actors"]["player"]["move_start_tick"], 21)
	assert_eq(state["actors"]["player"]["move_finish_tick"], 35)
	assert_eq(state["actors"]["player"]["move_commit_tick"], 28)


func test_timeout_cleans_each_half_without_moving_the_surviving_cell() -> void:
	for boundary: int in [9, 10, 11]:
		var state := _state("midpoint_v1", {"player": [10, 4], "gallery_archer": [12, 7]})
		if state.is_empty(): return
		state = _apply(state, [_delta("combat_tick_limit", "set", boundary + 1)])
		state = _step(state, [_command(state, "player", "move", {"cell": [11, 4]})])
		state = _until(state, boundary + 1)
		assert_eq(state["terminal_result"], "timeout")
		assert_eq(_cell(state, "player"), [10, 4] if boundary < 10 else [11, 4])
		_assert_clean(state, "player")
		assert_eq(_count("movement_cancelled"), 1)
		assert_eq(Walk.state_diagnostic(state), "")
		_events = []


func test_surrender_preempts_due_commit_and_drains_released_projectile_without_restarting_motion() -> void:
	for request_tick: int in [10, 11]:
		var state := _state("midpoint_v1", {"player": [10, 4], "gallery_archer": [10, 6]})
		if state.is_empty(): return
		state = _add_ray(state, 32)
		state = _step(state, [_command(state, "player", "move", {"cell": [11, 4]})])
		state = _until(state, request_tick)
		state = _step(state, [_command(state, "player", "surrender", {})])
		assert_eq(state["terminal_result"], "surrender")
		var retained := [10, 4] if request_tick == 10 else [11, 4]
		assert_eq(_cell(state, "player"), retained, "surrender preempts P1 and keeps the last PROCESSED cell")
		_assert_clean(state, "player")
		# The missed fixture ray has three 32-tick cells remaining. Preserve
		# the complete natural drain; beginning movement grants no free expiry.
		for _i in 3 * 32 + 1:
			if state["projectiles"].is_empty(): break
			state = _step(state, [])
		assert_eq(state["projectiles"], [])
		assert_eq(state["terminal_result"], "surrender")
		assert_eq(_cell(state, "player"), retained)
		_assert_clean(state, "player")
		assert_eq(_count("movement_cancelled"), 1)
		_events = []


func test_pending_airborne_terminal_cleans_other_ordinary_walk_then_lands_and_drains() -> void:
	var state := _state("midpoint_v1", {"player": [8, 5], "gallery_archer": [12, 7]}, true)
	if state.is_empty(): return
	var prepared: Array = state["actors"]["player"]["deck_state"]["prepared"]
	assert_eq(state["actors"]["player"]["deck_state"]["skill_by_instance"][prepared[0]], JUMP)
	state = _step(state, [_command(state, "player", "play_prepared", {"card_instance_id": prepared[0], "link_id": LINK})])
	state = _until(state, 12)
	state = _step(state, [_command(state, "gallery_archer", "move", {"cell": [11, 7]})])
	assert_eq(state["actors"]["player"]["lightness_phase"], "air")
	assert_true(state["actors"]["gallery_archer"]["is_moving"])
	state = _apply(state, [_delta("combat_tick_limit", "set", 14)])
	state = _step(state, [])
	assert_eq(state["pending_terminal_result"], "timeout")
	assert_eq(state["terminal_result"], "")
	_assert_clean(state, "gallery_archer")
	assert_eq(state["move_reservations"], ["11,5=player"], "only the already-paid airborne landing remains")
	for _i in 70:
		if not String(state["terminal_result"]).is_empty(): break
		state = _step(state, [])
	assert_eq(state["terminal_result"], "timeout")
	assert_eq(state["pending_terminal_result"], "")
	assert_eq(state["move_reservations"], [])
	assert_eq(_cell(state, "player"), [11, 5])
	assert_eq(_cell(state, "gallery_archer"), [12, 7])
	_assert_clean(state, "gallery_archer")
	assert_eq(Walk.state_diagnostic(state), "")


func _state(policy: String, placements: Dictionary, jump_head: bool = false) -> Dictionary:
	if _base.is_empty(): return {}
	var raw: Dictionary = _base["rulesets"][RULE].to_dict()
	raw["schema_version"] = 12
	raw["movement_commit_policy"] = policy
	raw["hit_chance_policy"] = "none"
	raw["enabled_effect_kinds"].append_array(["root", "stun"])
	var rule: RtRulesetDef = Rules.from_dict(raw)
	assert_not_null(rule)
	if rule == null: return {}
	var rules := {RULE: rule}
	var skills: Dictionary = {}
	var decks: Dictionary = {}
	var skill_raw: Array = []
	var deck_raw: Array = []
	for old_skill: RtSkillDef in _base["skills"].values():
		var value := old_skill.to_dict()
		var skill: RtSkillDef = Skills.from_dict(value, rule)
		assert_not_null(skill)
		if skill == null: return {}
		skills[skill.id] = skill
		skill_raw.append(value)
	for old_deck: RtDeckDef in _base["decks"].values():
		var value := old_deck.to_dict()
		if jump_head and String(value["id"]).contains("hero"):
			var cards: Array = []
			for card: Dictionary in value["cards"]:
				if card["skill_id"] == JUMP: cards.append(card)
			value["cards"] = cards
		var deck: RtDeckDef = Decks.from_dict(value, rules, skills)
		assert_not_null(deck)
		if deck == null: return {}
		decks[deck.id] = deck
		deck_raw.append(value)
	var scenario_raw: Dictionary = _base["scenarios"][SCENE].to_dict()
	for unit: Dictionary in scenario_raw["units"]:
		unit["control_mode"] = "manual"
		unit.erase("passive_reaction")
		unit.erase("qi_regen_per_legacy_turn")
		unit["stats"]["speed"] = 14
		unit["stats"]["defense"] = 0
		if placements.has(unit["unit_id"]): unit["cell"] = placements[unit["unit_id"]]
	var scenario: RtScenarioDef = Scenarios.from_dict(scenario_raw, rules, decks)
	assert_not_null(scenario)
	if scenario == null: return {}
	_content = {"schema_version": 1, "rulesets": rules, "skills": skills, "decks": decks,
		"scenarios": {SCENE: scenario}, "content_hash": StateHash.of({"rulesets": [raw], "skills": skill_raw,
			"decks": deck_raw, "scenarios": [scenario_raw]})}
	var value: Variant = Factory.begin(_content, SCENE, "rt.battle.walk_commit_combat", 71914)
	assert_typeof(value, TYPE_DICTIONARY)
	if not value is Dictionary: return {}
	var state: Dictionary = value
	var commands: Array = []
	for id: String in state["draft_pending_actors"]:
		var cards: Array = state["actors"][id]["deck_state"]["candidates"]
		commands.append(_command(state, id, "draft_commit", {"card_instance_ids": cards.slice(0, mini(3, cards.size()))}))
	return _step(state, commands)


func _start_control(state: Dictionary, kind: String, startup: int) -> Dictionary:
	var raw: Dictionary = _content["skills"]["rt.skill.world_candidate_pofeng_dao"].to_dict()
	raw["startup_ticks"] = startup
	raw["active_ticks"] = 1
	raw["recovery_ticks"] = 1
	raw["qi_cost"] = 0
	raw["cooldown_action_windows"] = 0
	raw["damage"] = 1
	raw["poise_damage"] = 0
	raw["can_counter"] = false
	raw["counter_window"] = []
	# Explicit test-only long contact covers source distance2 and destination
	# distance1 on the same H1 row. The authored Pofeng card remains range1.
	raw["range_cells"] = 2
	raw["effects"] = [{"kind": kind, "duration_ticks": 10, "chance_bp": 10000}]
	var skill: RtSkillDef = Skills.from_dict(raw, _content["rulesets"][RULE])
	assert_not_null(skill)
	if skill == null: return {}
	var started := Action.start_skill_deltas(state, "gallery_archer", "player", "midpoint_control", skill)
	assert_false(started["deltas"].is_empty(), str(started.get("diagnostic", "")))
	return _apply(state, started["deltas"])


func _add_ray(state: Dictionary, period: int, x: int = 10) -> Dictionary:
	# An already released fixed-point ray, exactly one cell north of its owner.
	# Its front reaches the source/destination body at ceil(80*period/128).
	var shot := {"projectile_id": "midpoint_contact_ray", "owner_id": "gallery_archer", "owner_side": "enemy",
		"x": x, "y": 5, "dx": 0, "dy": -1, "next_tick": period, "remaining": 3,
		"damage": 4, "ticks_per_cell": period, "poise_damage": 0, "can_counter": false,
		"control_kind": "", "control_ticks": 0, "control_chance_bp": 10000,
		"damage_channel": "physical", "accuracy_mod_bp": 0, "damage_element": "neutral",
		"z0": 224, "dz": 0, "aim_distance_fp": 512, "travelled": 1}
	var encoded := Record.encode_lightness(shot)
	assert_false(encoded.is_empty())
	return _apply(state, [_delta("projectiles", "append", encoded)])


func _step(state: Dictionary, commands: Array) -> Dictionary:
	if state.is_empty(): return {}
	var result := Step.step(state, commands)
	assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
	if not result.get("ok", false): return {}
	_events.append_array(result["events"])
	return result["state"]


func _until(state: Dictionary, next_tick: int) -> Dictionary:
	while not state.is_empty() and int(state["combat_tick"]) < next_tick:
		state = _step(state, [])
	return state


func _apply(state: Dictionary, deltas: Array) -> Dictionary:
	var value: Variant = Reducer.apply(state, deltas)
	assert_typeof(value, TYPE_DICTIONARY)
	return value if value is Dictionary else {}


func _delta(path: String, operation: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": operation, "value": value,
		"source_system": "combat_rt_lab", "reason": "midpoint contact fixture"})


func _command(state: Dictionary, actor: String, kind: String, payload: Dictionary) -> Dictionary:
	var seq: int = int(state["actors"][actor]["last_command_seq"]) + 1
	return {"schema_version": 2, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "midpoint_combat_%s_%d" % [actor, seq], "actor_id": actor,
		"source": "manual", "kind": kind, "payload": payload}


func _cell(state: Dictionary, actor: String) -> Array:
	return [state["actors"][actor]["cell_x"], state["actors"][actor]["cell_y"]]


func _assert_clean(state: Dictionary, id: String) -> void:
	assert_false(state["actors"][id]["is_moving"])
	assert_eq(state["actors"][id]["move_commit_tick"], 0)
	assert_false(state["actors"][id]["move_committed"])
	for entry: String in state["move_reservations"]: assert_false(entry.ends_with("=" + id))


func _count(kind: String) -> int:
	var result := 0
	for event: Dictionary in _events:
		if event.get("kind", "") == kind: result += 1
	return result
