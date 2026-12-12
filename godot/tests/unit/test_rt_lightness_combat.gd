extends GutTest
## M3 combat uses the committed body, fixed aim and existing absolute controls.
## Fixtures explicitly disable accuracy and passive shields to isolate contact.

const DIR := "res://labs/combat_rt_lab/data/experiments/escort_traversal_v1"
const MEASURE := "rt.scenario.escort_traversal_measure_lightness_v1"
const JUMP := "rt.skill.escort_zhuifeng_trial_v1"
const LINK := "escort_drain_east_v1"
const HERO_DECK := "rt.deck.escort_traversal_hero_trial_v1"
const COOLDOWN := "rt.skill.world_candidate_hantan_zhang"
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Action = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const Hit = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const Spatial = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")
const Record = preload("res://labs/combat_rt_lab/runtime/rt_projectile_record.gd")
const Skill = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const Ruleset = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const DeckDef = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Observe = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const Policy = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const Geometry = preload("res://labs/combat_rt_lab/runtime/rt_traversal_geometry.gd")

var _content: Dictionary = {}
var _fixture: Dictionary = {}
var _events: Array = []


func before_all() -> void:
	var loaded: Variant = Loader.load_directory(DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if not loaded is Dictionary: return
	_content = loaded
	_fixture = _content.duplicate(true)
	var raw_rules: Dictionary = _fixture["rulesets"].values()[0].to_dict()
	raw_rules["hit_chance_policy"] = "none"
	raw_rules["enabled_effect_kinds"].append_array(["root", "stun"])
	var rule: RtRulesetDef = Ruleset.from_dict(raw_rules)
	assert_not_null(rule)
	if rule == null: return
	_fixture["rulesets"][rule.id] = rule
	var deck_raw: Dictionary = _fixture["decks"][HERO_DECK].to_dict()
	var jump_cards: Array = []
	for card: Dictionary in deck_raw["cards"]:
		if card["skill_id"] == JUMP: jump_cards.append(card)
	# Keep a real cooldown-bearing skill in this deck so the ledger is created
	# by the owning factory rather than invented by a test mutation.
	for card: Dictionary in deck_raw["cards"]:
		if card["skill_id"] == COOLDOWN:
			jump_cards.append(card)
			break
	deck_raw["cards"] = jump_cards
	var deck: RtDeckDef = DeckDef.from_dict(deck_raw, _fixture["rulesets"], _fixture["skills"])
	assert_not_null(deck)
	if deck != null: _fixture["decks"][HERO_DECK] = deck


func before_each() -> void:
	_events = []


func test_skill7_is_explicit_pure_move_and_old_skill_shapes_stay_unchanged() -> void:
	if _content.is_empty(): return
	var raw: Dictionary = _content["skills"][JUMP].to_dict()
	assert_eq(raw["schema_version"], 7)
	assert_eq(raw["lightness_profile"], {"ability_tag": "zhuifeng", "max_span": 3, "max_rise": 1, "max_drop": 1})
	var rule: RtRulesetDef = _content["rulesets"].values()[0]
	assert_not_null(Skill.from_dict(raw, rule))
	var old: Variant = Loader.load_directory("res://labs/combat_rt_lab/data/experiments/escort_height_v1")
	assert_not_null(old)
	if old == null: return
	assert_null(Skill.from_dict(raw, old["rulesets"].values()[0]))
	assert_push_error("lightness_link requires")
	for key: String in ["damage", "poise_damage", "cooldown_action_windows"]:
		var bad := raw.duplicate(true)
		bad[key] = 1
		assert_null(Skill.from_dict(bad, rule))
		assert_push_error("lightness_link requires")
	var bad := raw.duplicate(true)
	bad["active_ticks"] = 601
	assert_null(Skill.from_dict(bad, rule))
	assert_push_error("lightness_link requires")
	bad = raw.duplicate(true)
	bad["range_cells"] = 4
	assert_null(Skill.from_dict(bad, rule))
	assert_push_error("lightness range")
	var old_skill: Dictionary = old["skills"]["rt.skill.world_candidate_liuye_feidao"].to_dict()
	assert_false(old_skill.has("lightness_profile"))
	assert_false(old_skill.has("step_contact"))
	assert_eq(old_skill["schema_version"], 3)


func test_air_melee_uses_current_body_and_height_instead_of_last_ground_anchor() -> void:
	var state := _query_state()
	state["actors"]["enemy"] = _air_actor([4, 1], [2, 1], 0, 10, 0)
	state["spatial_tick"] = 9
	var before := StateHash.of(state)
	assert_eq(state["actors"]["enemy"]["cell_x"], 4)
	assert_true(Spatial.actor_melee_contact(state, "owner", "enemy", 1, false, [1, 0]),
		"a body approaching the adjacent cell can be hit while its old anchor is distant")
	assert_false(Spatial.actor_melee_contact(state, "owner", "enemy", 1, false, [-1, 0]))
	state["actors"]["enemy"]["lightness_arc_z"] = 192
	state["spatial_tick"] = 5
	assert_false(Spatial.actor_melee_contact(state, "owner", "enemy", 4, false, [1, 0]),
		"an actual high body clears this low melee band")
	state["spatial_tick"] = 0
	assert_true(Spatial.actor_melee_contact(state, "owner", "enemy", 4, false, [1, 0]),
		"takeoff is not a universal invulnerability flag")
	state["spatial_tick"] = 9
	state["actors"]["enemy"]["lightness_arc_z"] = 0
	assert_eq(StateHash.of(state), before, "geometry queries do not mutate the fixture")


func test_tick_sweep_hits_an_airborne_body_crossing_the_ray_without_ground_occupancy() -> void:
	var state := _query_state()
	state["actors"]["enemy"] = _air_actor([2, 0], [2, 2], 0, 4, 0)
	state["spatial_tick"] = 3
	var shot := _shot(1, 1, 1, 0, 3, 1, 96, 0, 256)
	var before := StateHash.of(state)
	var contact := Spatial.projectile_contact(state, shot)
	assert_true(contact["ok"])
	assert_false(contact["blocked"])
	assert_eq(contact["target_id"], "enemy")
	assert_eq(int(contact["num"]) * 8, int(contact["den"]) * 5)
	var static_contact := Spatial.projectile_contact(state, shot, false)
	assert_eq(static_contact["target_id"], "",
		"startup preview uses the current body instead of repeating a historical crossing")
	assert_eq(state["occupancy"], ["1,1=owner"], "the air hit does not require or fabricate a ground occupant")
	assert_eq(StateHash.of(state), before)
	state["actors"]["enemy"]["lightness_arc_z"] = 192
	assert_eq(Spatial.projectile_contact(state, shot)["target_id"], "", "the same ray passes below the high arc")
	state["actors"]["enemy"]["lightness_pending_downed"] = true
	assert_eq(Spatial.projectile_contact(state, shot)["target_id"], "", "HP-zero committed flight cannot be hit repeatedly")


func test_obstruction_wins_closed_tie_and_equal_bodies_use_actor_id() -> void:
	var state := _query_state()
	var actor := _air_actor([1, 1], [2, 1], 0, 8, 0)
	state["actors"]["enemy"] = actor
	state["actors"]["aaa"] = actor.duplicate(true)
	state["spatial_tick"] = 7
	var a := [128, 128, 96]
	var b := [384, 128, 96]
	var contact := Spatial._fixed_contact(state, a, b, "owner", false)
	assert_eq(contact["target_id"], "aaa")
	state["board"]["terrain"][1] = "..#..."
	state["board"]["elevation"]["blocker_top_rows"][1][2] = 96
	contact = Spatial._fixed_contact(state, a, b, "owner", false)
	assert_true(contact["blocked"], "body front and wall begin at the same absolute point")
	assert_eq(int(contact["num"]) * 4, int(contact["den"]), "closed wall tie is at one quarter of this two-cell segment")
	assert_eq(contact["reason"], "wall")


func test_ground_to_air_aim_pins_pose_lane_and_height_until_grounded_release() -> void:
	var state := _start_jump(_state())
	if state.is_empty(): return
	state = _advance_to(state, 21)
	state = _fixture_set(state, "actors.gallery_archer.facing_x", -1)
	state = _fixture_set(state, "actors.gallery_archer.facing_y", 0)
	var pose := Spatial.actor_pose(state, "player")
	assert_true(pose["airborne"])
	assert_eq([pose["x_fp"], pose["z"]], [1216, 256])
	var aim := Spatial.actor_aim_profile(state, "gallery_archer", "player", 4)
	assert_true(aim["ok"])
	assert_eq([aim["aim_distance_fp"], aim["aim_z"]], [320, 352])
	var skill: RtSkillDef = _fixture["skills"]["rt.skill.escort_gallery_bolt_trial_v1"]
	var started := Action.start_skill_deltas(state, "gallery_archer", "player", "air_aim", skill)
	assert_false(started["deltas"].is_empty(), str(started.get("diagnostic", "")))
	state = _apply(state, started["deltas"])
	var release := int(state["actors"]["gallery_archer"]["action_start_tick"]) + int(state["actors"]["gallery_archer"]["action_windup_ticks"])
	state = _advance_to(state, release)
	assert_eq(state["actors"]["player"]["lightness_phase"], "recovery")
	assert_eq(state["actors"]["gallery_archer"]["action_aim_x_fp"], 1216)
	assert_eq(state["actors"]["gallery_archer"]["action_aim_z"], 352)
	assert_eq(state["projectiles"].size(), 1)
	if state["projectiles"].is_empty(): return
	var encoded := String(state["projectiles"][0])
	var shot := Record.decode(encoded, true, true)
	assert_false(shot.is_empty())
	assert_eq([shot["x"], shot["y"], shot["z0"], shot["dz"], shot["aim_distance_fp"]], [12, 5, 224, 128, 320])
	assert_eq(Record.encode_lightness(shot), encoded)
	assert_false(shot.has("target_id"))
	assert_true(Record.decode(encoded, true).is_empty(), "M2 never silently accepts the new record semantics")
	var wrong_facing := _start_jump(_state())
	wrong_facing = _advance_to(wrong_facing, 21)
	wrong_facing = _fixture_set(wrong_facing, "actors.gallery_archer.facing_x", 0)
	wrong_facing = _fixture_set(wrong_facing, "actors.gallery_archer.facing_y", -1)
	var before := StateHash.of(wrong_facing)
	var rejected := Action.start_skill_deltas(wrong_facing, "gallery_archer", "player", "no_auto_turn", skill)
	assert_true(rejected["deltas"].is_empty())
	assert_true(String(rejected["diagnostic"]).contains("fixedpoint aim"))
	assert_eq(StateHash.of(wrong_facing), before)
	assert_true(Action.start_basic_attack_deltas(wrong_facing, "player", "gallery_archer", "air_attack")["deltas"].is_empty())


func test_startup_root_and_stun_release_reservation_without_refund_or_double_window() -> void:
	for kind: String in ["root", "stun"]:
		var state := _state({"gallery_archer": [7, 5]})
		state = _with_cooldown(state, 3)
		state = _start_jump(state)
		state = _start_control_attack(state, kind, 10)
		state = _advance_to(state, 3)
		assert_eq(state["actors"]["player"]["lightness_phase"], "idle")
		assert_eq(state["actors"]["player"]["stats"]["qi"], 52)
		assert_true(state["move_reservations"].is_empty())
		assert_eq(state["actors"]["player"]["deck_state"]["in_flight"], [])
		assert_eq(state["actors"]["player"]["deck_state"]["discard"].size(), 1)
		assert_eq(Action.skill_cooldown_remaining(state["actors"]["player"], COOLDOWN), 2)
		assert_true(Action.finish_foreground_window_deltas(state, "player").is_empty())
		state = _advance_to(state, 20)
		assert_eq(Action.skill_cooldown_remaining(state["actors"]["player"], COOLDOWN), 2,
			"expiry of a control overlapping the interrupted jump is not a second actor action window")


func test_air_root_and_stun_keep_absolute_expiry_trajectory_and_one_paid_card_window() -> void:
	for kind: String in ["root", "stun"]:
		var state := _with_cooldown(_state({"gallery_archer": [7, 5]}), 3)
		state = _start_jump(state)
		state = _advance_to(state, 12)
		state = _start_control_attack(state, kind, 40 if kind == "stun" else 10)
		state = _advance_to(state, 14)
		var actor: Dictionary = state["actors"]["player"]
		assert_eq(actor["lightness_phase"], "air")
		assert_eq(actor["lightness_landing_tick"], 30)
		assert_eq(actor["lightness_recovery_end_tick"], 42)
		assert_eq(actor["deck_state"]["in_flight"].size(), 1)
		assert_eq(Action.skill_cooldown_remaining(actor, COOLDOWN), 3)
		assert_eq(actor["root_until_tick"] if kind == "root" else actor["hard_cc_until_tick"], 24 if kind == "root" else 54)
		if kind == "stun":
			assert_eq(actor["hard_cc_tick_history"].size(), 40)
			assert_false(actor["hard_cc_window_pending"])
		state = _advance_to(state, 30)
		assert_eq([state["actors"]["player"]["cell_x"], state["actors"]["player"]["cell_y"]], [11, 5])
		assert_eq(state["actors"]["player"]["lightness_phase"], "recovery")
		var finish := 54 if kind == "stun" else 42
		state = _advance_to(state, finish - 1)
		assert_eq(state["actors"]["player"]["deck_state"]["in_flight"].size(), 1)
		state = _advance_to(state, finish)
		assert_eq(state["actors"]["player"]["lightness_phase"], "idle")
		assert_eq(state["actors"]["player"]["deck_state"]["in_flight"], [])
		assert_eq(Action.skill_cooldown_remaining(state["actors"]["player"], COOLDOWN), 2)
		state = _advance_to(state, finish + 2)
		assert_eq(Action.skill_cooldown_remaining(state["actors"]["player"], COOLDOWN), 2)


func test_air_lethal_hit_disables_body_then_lands_before_terminal_notification() -> void:
	var state := _start_jump(_state({"gallery_archer": [7, 5]}))
	state = _advance_to(state, 12)
	state = _start_control_attack(state, "", 0, 1000)
	state = _advance_to(state, 14)
	assert_eq(state["actors"]["player"]["stats"]["hp"], 0)
	assert_true(state["actors"]["player"]["lightness_pending_downed"])
	assert_false(state["actors"]["player"]["is_downed"])
	assert_eq(state["terminal_result"], "")
	assert_false(String(state["pending_terminal_result"]).is_empty())
	assert_false(_has_event(_events, "battle_finished"))
	assert_eq(state["actors"]["player"]["deck_state"]["in_flight"].size(), 1)
	state = _advance_to(state, 30)
	assert_true(state["actors"]["player"]["is_downed"])
	assert_false(state["actors"]["player"]["lightness_pending_downed"])
	assert_eq([state["actors"]["player"]["cell_x"], state["actors"]["player"]["cell_y"]], [11, 5])
	assert_true(state["move_reservations"].is_empty())
	assert_true(state["actors"]["player"]["deck_state"]["in_flight"].is_empty())
	assert_eq(state["terminal_result"], "defeat")
	assert_true(_has_event(_events, "lightness_landed"))
	assert_true(_has_event(_events, "battle_finished"))


func test_released_bolt_can_down_air_survivor_during_first_result_drain() -> void:
	var state := _start_jump(_state({}, true))
	state = _advance_to(state, 21)
	state = _fixture_set(state, "actors.gallery_archer.facing_x", -1)
	state = _fixture_set(state, "actors.gallery_archer.facing_y", 0)
	var raw: Dictionary = _fixture["skills"]["rt.skill.escort_gallery_bolt_trial_v1"].to_dict()
	raw["startup_ticks"] = 1
	raw["active_ticks"] = 1
	raw["recovery_ticks"] = 0
	raw["qi_cost"] = 0
	raw["damage"] = 1000
	var bolt: RtSkillDef = Skill.from_dict(raw, _fixture["rulesets"].values()[0])
	assert_not_null(bolt)
	if bolt == null: return
	var started := Action.start_skill_deltas(state, "gallery_archer", "player", "late_air_bolt", bolt)
	assert_false(started["deltas"].is_empty(), str(started.get("diagnostic", "")))
	state = _apply(state, started["deltas"])
	state = _advance_to(state, 24)
	assert_eq(state["projectiles"].size(), 1)
	# A real simultaneous ground exchange kills both remaining ground units.
	# The already released bolt is allowed to continue after its owner falls.
	state = _start_control_attack(state, "", 0, 1000, "ally", "gallery_archer")
	state = _start_control_attack(state, "", 0, 1000, "gallery_archer", "ally")
	state = _advance_to(state, 26)
	assert_true(state["actors"]["gallery_archer"]["is_downed"])
	assert_true(state["actors"]["ally"]["is_downed"])
	assert_eq(state["pending_terminal_result"], "player_win")
	assert_eq(state["terminal_result"], "")
	assert_false(_has_event(_events, "battle_finished"))
	state = _advance_to(state, 29)
	assert_eq(state["actors"]["player"]["stats"]["hp"], 0)
	assert_true(state["actors"]["player"]["lightness_pending_downed"])
	assert_false(state["actors"]["player"]["is_downed"])
	assert_eq(state["pending_terminal_result"], "player_win", "late damage never replaces the first provisional result")
	assert_false(state["move_reservations"].is_empty())
	assert_true(_has_event(_events, "projectile_contact"))
	state = _advance_to(state, 30)
	assert_true(state["actors"]["player"]["is_downed"])
	assert_eq([state["actors"]["player"]["cell_x"], state["actors"]["player"]["cell_y"]], [11, 5])
	assert_true(state["move_reservations"].is_empty())
	assert_eq(state["terminal_result"], "player_win")
	assert_true(_has_event(_events, "battle_finished"))


func test_observation12_and_bounded_policy_use_real_body_without_implicit_jump_play() -> void:
	var state := _state({"gallery_archer": [7, 5]})
	var before := StateHash.of(state)
	var observation := Observe.observe(state, "player")
	assert_eq(observation["schema_version"], 12)
	assert_eq(observation["spatial_tick"], 0)
	assert_false(observation["self_cards"].has("draw"))
	assert_eq(Policy._choose_action(observation, "player", "auto").get("kind", ""), "basic_attack")
	assert_eq(StateHash.of(state), before, "the head jump is neither consumed nor discarded by auto fallback")
	state = _start_jump(state)
	state = _advance_to(state, 12)
	observation = Observe.observe(state, "player")
	assert_eq(Policy._choose_action(observation, "player", "auto"), {})
	var target: Dictionary = Observe.observe(state, "gallery_archer")
	assert_eq(Policy._choose_action(target, "gallery_archer", "assist"), {},
		"the enemy's default west facing cannot auto-turn toward an airborne body to its east")
	state = _fixture_set(state, "actors.gallery_archer.facing_x", 1)
	target = Observe.observe(state, "gallery_archer")
	assert_eq(Policy._choose_action(target, "gallery_archer", "assist").get("kind", ""), "basic_attack")
	state = _advance_to(state, 21)
	observation = Observe.observe(state, "gallery_archer")
	assert_eq(Policy._choose_action(observation, "gallery_archer", "assist"), {},
		"a low melee actor waits instead of pursuing an airborne target's old floor cell")
	var player: Dictionary = Policy.state_actor_from_observation(observation, "player")
	assert_eq(player["spatial_pose"], Spatial.actor_pose(state, "player"))
	before = StateHash.of(state)
	observation["board"]["lightness"]["links"].clear()
	player["lightness_tags"].clear()
	assert_eq(StateHash.of(state), before)


func test_air_checkpoint_replay_and_fixedpoint_record_forgery_fail_closed() -> void:
	var state := _start_jump(_state())
	state = _advance_to(state, 20)
	var checkpoint := _checkpoint(state)
	var restored := Codec.decode_checkpoint(checkpoint, _fixture)
	assert_true(restored.get("ok", false), str(restored.get("diagnostic", "")))
	if not restored.get("ok", false): return
	assert_eq(StateHash.of(restored["state"]), StateHash.of(state))
	var begun := Codec.begin(state)
	assert_true(begun.get("ok", false))
	if not begun.get("ok", false): return
	var transcript: Dictionary = begun["transcript"]
	for _tick in 25:
		var pre := state
		var result := Step.step(state, [])
		assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
		if not result.get("ok", false): return
		var appended := Codec.append_step(transcript, pre, [], result)
		assert_true(appended.get("ok", false), str(appended.get("diagnostic", "")))
		if not appended.get("ok", false): return
		transcript = appended["transcript"]
		state = result["state"]
	assert_true(Replay.verify(checkpoint, _fixture, transcript).get("ok", false))
	var forged: Dictionary = restored["state"].duplicate(true)
	forged["actors"]["player"]["lightness_landing_tick"] += 1
	assert_false(Codec.decode_checkpoint(_forge_checkpoint(checkpoint, forged), _fixture).get("ok", false))
	var shot := _shot(12, 5, -1, 0, 40, 6, 224, 128, 320)
	var encoded := Record.encode_lightness(shot)
	assert_false(Record.decode(encoded, true, true).is_empty())
	var fields := encoded.split("|", false)
	for index: int in [20, 21, 22, 23]:
		var bad := fields.duplicate()
		bad[index] = "1.5"
		assert_true(Record.decode("|".join(bad), true, true).is_empty())
	var bad := fields.duplicate()
	bad[22] = "127"
	assert_true(Record.decode("|".join(bad), true, true).is_empty())
	bad = fields.duplicate()
	bad[19] = Record.MARKER
	assert_true(Record.decode("|".join(bad), true, true).is_empty())
	forged = restored["state"].duplicate(true)
	forged["projectiles"] = ["|".join(bad)]
	assert_false(Codec.decode_checkpoint(_forge_checkpoint(checkpoint, forged), _fixture).get("ok", false))


func _state(placements: Dictionary = {}, with_ally: bool = false) -> Dictionary:
	if _fixture.is_empty(): return {}
	var raw: Dictionary = _fixture["scenarios"][MEASURE].to_dict()
	if with_ally:
		var ally: Dictionary = raw["units"][1].duplicate(true)
		ally["unit_id"] = "ally"
		ally["side"] = "player"
		ally["cell"] = [12, 6]
		raw["units"].append(ally)
	for unit: Dictionary in raw["units"]:
		unit["control_mode"] = "manual"
		unit.erase("passive_reaction")
		unit.erase("qi_regen_per_legacy_turn")
		unit["stats"]["speed"] = 14
		unit["stats"]["defense"] = 0
		if placements.has(unit["unit_id"]): unit["cell"] = placements[unit["unit_id"]]
	var value: Variant = Factory.begin_with_scenario(_fixture, raw, "rt.battle.lightness_combat", 2812)
	assert_typeof(value, TYPE_DICTIONARY)
	if not value is Dictionary: return {}
	var state: Dictionary = value
	var commands: Array = []
	for actor_id: String in state["draft_pending_actors"]:
		var candidates: Array = state["actors"][actor_id]["deck_state"]["candidates"]
		var selected: Array = []
		if actor_id == "player":
			for card: String in candidates:
				if state["actors"][actor_id]["deck_state"]["skill_by_instance"][card] == JUMP:
					selected.append(card)
		for card: String in candidates:
			if not selected.has(card): selected.append(card)
		commands.append(_command(state, actor_id, "draft_commit", {"card_instance_ids": selected.slice(0, 3)}))
	var result := Step.step(state, commands)
	assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
	return result["state"] if result.get("ok", false) else {}


func _start_jump(state: Dictionary) -> Dictionary:
	if state.is_empty(): return {}
	var prepared: Array = state["actors"]["player"]["deck_state"]["prepared"]
	assert_false(prepared.is_empty())
	if prepared.is_empty(): return {}
	var result := Step.step(state, [_command(state, "player", "play_prepared", {
		"card_instance_id": prepared[0], "link_id": LINK})])
	assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
	assert_eq(result.get("diagnostics", []), [])
	if not result.get("ok", false): return {}
	_events.append_array(result["events"])
	assert_eq(result["state"]["actors"]["player"]["lightness_phase"], "startup")
	return result["state"]


func _start_control_attack(state: Dictionary, kind: String, duration: int, damage: int = 1,
		owner: String = "gallery_archer", target: String = "player") -> Dictionary:
	if target == "player":
		state = _fixture_set(state, "actors.%s.facing_x" % owner, 1)
		state = _fixture_set(state, "actors.%s.facing_y" % owner, 0)
	var raw: Dictionary = _fixture["skills"]["rt.skill.world_candidate_pofeng_dao"].to_dict()
	raw["startup_ticks"] = 1
	raw["active_ticks"] = 1
	raw["recovery_ticks"] = 1
	raw["qi_cost"] = 0
	raw["cooldown_action_windows"] = 0
	raw["damage"] = damage
	raw["poise_damage"] = 0
	raw["can_counter"] = false
	raw["counter_window"] = []
	raw["effects"] = [] if kind.is_empty() else [{"kind": kind, "duration_ticks": duration, "chance_bp": 10000}]
	var skill: RtSkillDef = Skill.from_dict(raw, _fixture["rulesets"].values()[0])
	assert_not_null(skill)
	if skill == null: return state
	var started := Action.start_skill_deltas(state, owner, target, "control_air", skill)
	assert_false(started["deltas"].is_empty(), str(started.get("diagnostic", "")))
	return _apply(state, started["deltas"])


func _advance_to(state: Dictionary, spatial_tick: int) -> Dictionary:
	for _iteration in 200:
		if int(state.get("spatial_tick", -1)) >= spatial_tick: break
		var result := Step.step(state, [])
		assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
		if not result.get("ok", false): return state
		_events.append_array(result["events"])
		state = result["state"]
	assert_eq(int(state.get("spatial_tick", -1)), spatial_tick)
	return state


func _with_cooldown(state: Dictionary, remaining: int) -> Dictionary:
	return _apply(state, [_delta("actors.player.deck_state.skill_cooldown_windows", "append", "%s|%d" % [COOLDOWN, remaining])])


func _fixture_set(state: Dictionary, path: String, value: Variant) -> Dictionary:
	return _apply(state, [_delta(path, "set", value)])


func _apply(state: Dictionary, deltas: Array) -> Dictionary:
	var value: Variant = Reducer.apply(state, deltas)
	assert_typeof(value, TYPE_DICTIONARY)
	return value if value is Dictionary else {}


func _delta(path: String, operation: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": operation, "value": value,
		"source_system": "combat_rt_lab", "reason": "lightness combat fixture"})


func _command(state: Dictionary, actor: String, kind: String, payload: Dictionary) -> Dictionary:
	var seq := int(state["actors"][actor]["last_command_seq"]) + 1
	return {"schema_version": 2, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "lightness_%s_%d" % [actor, seq], "actor_id": actor,
		"source": "manual", "kind": kind, "payload": payload}


func _checkpoint(state: Dictionary) -> String:
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured.get("ok", false), str(captured.get("diagnostic", "")))
	return Codec.encode_checkpoint(captured["checkpoint"]) if captured.get("ok", false) else ""


func _forge_checkpoint(valid: String, state: Dictionary) -> String:
	# Bypass the live capture gate deliberately to exercise hostile self-hashed
	# restore data. Content pins stay unchanged; semantic restore must reject it.
	var inspected := Codec.inspect_checkpoint(valid)
	assert_true(inspected.get("ok", false))
	if not inspected.get("ok", false): return ""
	var checkpoint: Dictionary = inspected["checkpoint"].duplicate(true)
	checkpoint["state"] = state.duplicate(true)
	checkpoint["state_hash"] = StateHash.of(state)
	var encoded := Codec.encode_checkpoint(checkpoint)
	assert_false(encoded.is_empty())
	return encoded


func _has_event(events: Array, kind: String) -> bool:
	for event: Dictionary in events:
		if event.get("kind", "") == kind: return true
	return false


func _query_state() -> Dictionary:
	var rows: Array = []
	var tops: Array = []
	for _y in 3:
		rows.append([0,0,0,0,0,0])
		tops.append([0,0,0,0,0,0])
	return {"board": {"width": 6, "height": 3, "terrain": ["......", "......", "......"],
		"elevation": {"policy": "h0_h1_stairs_v1", "height_rows": rows, "blocker_top_rows": tops, "stair_links": []},
		"lightness": {"policy": "authored_link_v1", "links": []}}, "spatial_tick": 0,
		"occupancy": ["1,1=owner"], "actors": {"owner": {"cell_x": 1, "cell_y": 1,
		"side": "player", "facing_x": 1, "facing_y": 0, "lightness_phase": "idle"}}}


func _air_actor(from_cell: Array, to_cell: Array, takeoff: int, landing: int, arc: int) -> Dictionary:
	return {"side": "enemy", "cell_x": from_cell[0], "cell_y": from_cell[1], "lightness_phase": "air",
		"lightness_from_x": from_cell[0], "lightness_from_y": from_cell[1], "lightness_to_x": to_cell[0],
		"lightness_to_y": to_cell[1], "lightness_from_z": 0, "lightness_to_z": 0,
		"lightness_takeoff_tick": takeoff, "lightness_landing_tick": landing, "lightness_arc_z": arc}


func _shot(x: int, y: int, dx: int, dy: int, next_tick: int, period: int,
		z0: int, dz: int, distance_fp: int) -> Dictionary:
	return {"projectile_id": "test_ray", "owner_id": "owner", "owner_side": "player", "x": x, "y": y,
		"dx": dx, "dy": dy, "next_tick": next_tick, "ticks_per_cell": period, "remaining": 4,
		"damage": 4, "poise_damage": 0, "can_counter": false, "control_kind": "", "control_ticks": 0,
		"control_chance_bp": 10000, "damage_channel": "physical", "accuracy_mod_bp": 0, "damage_element": "neutral",
		"z0": z0, "dz": dz, "aim_distance_fp": distance_fp, "travelled": 0}
