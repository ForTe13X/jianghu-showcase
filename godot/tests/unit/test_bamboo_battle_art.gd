extends GutTest
## Detached pose fixtures cover source selection. One disclosed Factory-positioned
## real-Step trace separately checks an accepted basic action, not input or feel.

const Art = preload("res://game/battle/bamboo_battle_art.gd")
const HeroArt = preload("res://game/battle/escort_ledger_hero_art.gd")
const Hash = preload("res://core/state_hash.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const DIRECTIONS := [Vector2i.DOWN, Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP]
const NAMES := ["south", "west", "east", "north"]
const FOOT := Vector2(142, 209)
const SCENARIO_ID := "rt.scenario.escort_ledger_source_v1"


func test_basic_hand_strike_uses_locked_cardinal_facing_during_every_phase_and_never_walking() -> void:
	for row: int in range(4):
		var actor := _actor("player", DIRECTIONS[row])
		for sample: Array in [["windup", 100, 0], ["windup", 119, 3], ["active", 122, 4],
				["recovery", 124, 4], ["recovery", 128, 2], ["recovery", 131, 0]]:
			actor["action_phase"] = sample[0]
			var before := Hash.of(actor)
			var packet := Art.select(actor, sample[1], FOOT)
			_assert_facing(packet, DIRECTIONS[row], "accepted_action_facing")
			assert_eq(packet["texture"], HeroArt.PALM)
			assert_eq(packet["region"], Rect2(sample[2] * 68, row * 68, 68, 68))
			assert_eq(packet["native_size"], Vector2(68, 68)); assert_eq(packet["feet_pivot"], Vector2(34, 55))
			assert_eq(packet["frame_index"], sample[2]); assert_eq(packet["kind"], "basic_strike")
			assert_eq(packet["source"], "basic_hand_strike_shared_palm_pose")
			assert_true(packet["action_animation"]); assert_false(packet["fallback"])
			assert_eq(Art.select(actor, sample[1], FOOT), packet, "reading cannot advance a pose")
			assert_eq(Hash.of(actor), before)


func test_projectile_sweep_support_and_incomplete_basic_never_borrow_hand_strike_animation() -> void:
	for row: int in range(4):
		for variation: Dictionary in [
				{"action_shape": "line_projectile", "action_card_instance_id": "knife", "action_skill_id": "rt.skill.d01_liuye_feidao"},
				{"action_shape": "adjacent_all", "action_card_instance_id": "sweep", "action_skill_id": "rt.skill.d01_hengsao_qianjun"},
				{"action_shape": "self", "action_skill_id": "rt.skill.support"},
				{"action_card_instance_id": "unknown_single_card"}, {"action_skill_id": "unknown_skill"},
				{"action_id": ""}]:
			var actor := _actor("player", DIRECTIONS[row]); actor.merge(variation, true)
			for phase: String in ["windup", "active", "recovery"]:
				actor["action_phase"] = phase
				var packet := Art.select(actor, 122, FOOT)
				var facing: Vector2i = DIRECTIONS[row] if not String(actor["action_id"]).is_empty() else -DIRECTIONS[row]
				_assert_facing(packet, facing, "accepted_action_facing" if not String(actor["action_id"]).is_empty() else "accepted_facing")
				assert_eq(packet["texture"], HeroArt.WALK)
				assert_eq(packet["region"], Rect2(0, _row(facing) * 48, 48, 48))
				assert_eq(packet["kind"], "directional_stance_fallback")
				assert_true(packet["fallback"]); assert_false(packet["action_animation"])


func test_genuine_named_palm_keeps_selected_action_direction_and_its_own_source() -> void:
	for direction: Vector2i in DIRECTIONS:
		var actor := _actor("player", direction)
		actor["action_card_instance_id"] = "real_palm_slot"
		actor["deck_state"] = {"skill_by_instance": {"real_palm_slot": "rt.skill.d01_hantan_zhang"}}
		for phase: String in ["windup", "active", "recovery"]:
			actor["action_phase"] = phase
			var selected := HeroArt.select(actor, 122, FOOT, 48.0, 1.0)
			var packet := Art.select(actor, 122, FOOT)
			_assert_facing(packet, direction, "accepted_action_facing")
			assert_eq(packet["region"], selected["region"])
			assert_eq(packet["frame_index"], selected["frame_index"])
			assert_eq(packet["kind"], "palm")
			assert_eq(packet["source"], "named_palm_action:rt.skill.d01_hantan_zhang")
			assert_true(packet["action_animation"]); assert_false(packet["fallback"])
		actor["action_id"] = ""
		var stale := Art.select(actor, 122, FOOT)
		assert_eq(stale["texture"], HeroArt.WALK, "a remembered card alone is not a live commitment")
		assert_eq(stale["kind"], "directional_stance_fallback")
		assert_false(stale["action_animation"])


func test_cardinal_enemy_rotations_are_actual_source_and_west_attack_remains_explicit_static_fallback() -> void:
	for id: String in ["netter", "thug"]:
		for row: int in range(4):
			var actor := _actor(id, DIRECTIONS[row])
			for phase: String in ["windup", "active", "recovery"]:
				actor["action_phase"] = phase
				var before := Hash.of(actor)
				var packet := Art.select(actor, 122, FOOT)
				_assert_facing(packet, DIRECTIONS[row], "accepted_action_facing")
				assert_true(packet["fallback"]); assert_false(packet["action_animation"])
				if phase == "active" and DIRECTIONS[row] == Vector2i.LEFT:
					assert_true(packet["texture"].resource_path.ends_with("bailian_" + id + "_attack.png"))
					assert_eq(packet["native_size"], Vector2(32, 48)); assert_eq(packet["feet_pivot"], Vector2(16, 41))
					assert_eq(packet["kind"], "attack_static_fallback")
				else:
					_assert_enemy_idle_source(packet, id, NAMES[row])
					assert_eq(packet["kind"], "directional_stance_fallback")
				assert_eq(Art.select(actor, 122, FOOT), packet)
				assert_eq(Hash.of(actor), before)


func test_idle_walk_and_hard_cc_use_actual_facing_or_accepted_edge_without_inventing_enemy_walks() -> void:
	for id: String in ["player", "netter", "thug"]:
		for row: int in range(4):
			var actor := _actor(id, DIRECTIONS[row])
			actor["action_phase"] = "idle"; actor["action_id"] = ""; actor["is_moving"] = false
			var idle := Art.select(actor, 122, FOOT)
			_assert_facing(idle, -DIRECTIONS[row], "accepted_facing")
			assert_eq(idle["kind"], "idle"); assert_false(idle["fallback"])
			actor["is_moving"] = true
			actor["move_to_x"] = 7 + DIRECTIONS[row].x; actor["move_to_y"] = 8 + DIRECTIONS[row].y
			var moving := Art.select(actor, 122, FOOT)
			_assert_facing(moving, DIRECTIONS[row], "accepted_edge_direction")
			assert_false(moving["action_animation"])
			assert_eq(moving["kind"], "walk" if id == "player" else "directional_stance_fallback")
			assert_eq(moving["fallback"], id != "player")
			actor["action_phase"] = "hard_cc"
			var interrupted := Art.select(actor, 122, FOOT)
			_assert_facing(interrupted, -DIRECTIONS[row], "accepted_facing")
			assert_eq(interrupted["kind"], "directional_stance_fallback")
			assert_false(interrupted["action_animation"])
			assert_true(interrupted["fallback"])


func test_downed_source_direction_and_escape_visibility_are_truthful_without_flips() -> void:
	for id: String in ["player", "netter", "thug"]:
		for direction: Vector2i in DIRECTIONS:
			var actor := _actor(id, direction)
			actor["is_downed"] = true; actor["action_phase"] = "idle"; actor["action_id"] = ""
			var down := Art.select(actor, 122, FOOT)
			assert_eq(down["kind"], "down_static_fallback")
			assert_eq(down["facing"], -direction)
			assert_eq(down["art_facing"], Vector2i.RIGHT if id == "player" else Vector2i.LEFT)
			assert_true(down["fallback"]); assert_false(down["action_animation"]); assert_true(down["visible"])
			assert_eq(down["native_size"], Vector2(32, 48))
			actor["is_escaped"] = true
			assert_false(Art.select(actor, 122, FOOT)["visible"])
	assert_eq(Art.select({"unit_id": "herbalist"}, 122, FOOT), {}, "only battle roster gets combat art")


func test_real_step_accepted_cardinal_basics_drive_directional_phases_without_changing_state() -> void:
	var loaded: Variant = Loader.load_directory("res://labs/combat_rt_lab/data/rt_escort_ledger_source_v1")
	assert_true(loaded is Dictionary)
	if not loaded is Dictionary: return
	for row: int in range(4):
		# Same authored rules/content, disclosed Factory-only adjacent placement;
		# all actors manual so this test observes one ordinary basic command.
		var content: Dictionary = loaded.duplicate()
		var scenario: Dictionary = content["scenarios"][SCENARIO_ID].to_dict()
		for unit: Dictionary in scenario["units"]:
			unit["control_mode"] = "manual"; unit.erase("npc_role_profile")
			if unit["unit_id"] == "player": unit["cell"] = [12, 8]
			elif unit["unit_id"] == "saber": unit["cell"] = [12 + DIRECTIONS[row].x, 8 + DIRECTIONS[row].y]
		var parsed := RtScenarioDef.from_dict(scenario, content["rulesets"], content["decks"])
		assert_not_null(parsed)
		if parsed == null: return
		content["scenarios"] = content["scenarios"].duplicate(); content["scenarios"][SCENARIO_ID] = parsed
		var opening: Variant = Factory.begin(content, SCENARIO_ID, "rt.battle.bamboo_art_%d" % row, 2813)
		assert_true(opening is Dictionary)
		if not opening is Dictionary: return
		var state: Dictionary = opening
		var commands: Array = []
		for id: String in state["draft_pending_actors"]:
			commands.append(_command(state, id, "draft_commit", {"card_instance_ids": []}))
		var drafted := Step.step(state, commands)
		assert_true(drafted.get("ok", false), str(drafted.get("diagnostics")))
		assert_eq(drafted.get("diagnostics", []), [])
		if not drafted.get("ok", false): return
		state = drafted["state"]
		assert_eq(state["phase"], "action")
		var stepped := Step.step(state, [_command(state, "player", "basic_attack", {"target_id": "saber"})])
		assert_true(stepped.get("ok", false), str(stepped.get("diagnostics")))
		assert_eq(stepped.get("diagnostics", []), [])
		if not stepped.get("ok", false): return
		var accepted_id := ""
		for event: Dictionary in stepped.get("events", []):
			if event.get("kind") == "action_started" and event.get("actor_id") == "player": accepted_id = event["action_id"]
		assert_false(accepted_id.is_empty(), "the basic action actually committed")
		var phases: Dictionary = {}
		for _index: int in range(120):
			state = stepped["state"]
			var actor: Dictionary = state["actors"]["player"]
			var before := Hash.of(state)
			var packet := Art.select(actor, state["combat_tick"], FOOT)
			assert_eq(Hash.of(state), before)
			if actor["action_phase"] in ["windup", "active", "recovery"]:
				phases[actor["action_phase"]] = true
				assert_eq(actor["action_id"], accepted_id)
				assert_eq(packet["kind"], "basic_strike")
				_assert_facing(packet, DIRECTIONS[row], "accepted_action_facing")
			elif actor["action_phase"] == "idle":
				assert_eq(packet["kind"], "idle", "no visual attack tail after the real recovery")
				break
			stepped = Step.step(state, [])
			assert_true(stepped.get("ok", false), str(stepped.get("diagnostics")))
			assert_eq(stepped.get("diagnostics", []), [])
			if not stepped.get("ok", false): return
		assert_eq(phases.size(), 3, "actual kernel supplied all three action phases")


func _actor(id: String, locked: Vector2i) -> Dictionary:
	return {"unit_id": id, "facing_x": -locked.x, "facing_y": -locked.y,
		"is_downed": false, "is_escaped": false, "is_moving": true,
		"move_from_x": 7, "move_from_y": 8, "move_to_x": 8, "move_to_y": 8,
		"move_start_tick": 100, "move_finish_tick": 140,
		"action_phase": "windup", "action_id": "synthetic_commit", "action_start_tick": 100,
		"action_windup_ticks": 20, "action_active_ticks": 4, "action_recovery_ticks": 8,
		"action_shape": "single_adjacent", "action_skill_id": "", "action_card_instance_id": "",
		"action_facing_x": locked.x, "action_facing_y": locked.y, "lightness_phase": "idle"}


func _assert_facing(packet: Dictionary, direction: Vector2i, source: String) -> void:
	assert_eq(packet["facing"], direction); assert_eq(packet["art_facing"], direction)
	assert_eq(packet["facing_source"], source)
	assert_not_null(packet["texture"])
	if packet["texture"] != null:
		assert_true(Rect2(Vector2.ZERO, packet["texture"].get_size()).encloses(packet["region"]))


func _assert_enemy_idle_source(packet: Dictionary, id: String, direction: String) -> void:
	assert_eq(packet["texture"].resource_path, Art.SOURCE_ROOT + id + "/idle/" + direction + ".png")
	assert_eq(packet["region"], Rect2(0, 0, 48, 48))
	assert_eq(packet["native_size"], Vector2(48, 48)); assert_eq(packet["feet_pivot"], Vector2(24, 45))


func _row(direction: Vector2i) -> int:
	return 2 if direction.x > 0 else 1 if direction.x < 0 else 3 if direction.y < 0 else 0


func _command(state: Dictionary, id: String, kind: String, payload: Dictionary) -> Dictionary:
	var seq: int = state["actors"][id]["last_command_seq"] + 1
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "bamboo_art_%s_%d" % [id, seq], "actor_id": id,
		"source": "manual", "kind": kind, "payload": payload}
