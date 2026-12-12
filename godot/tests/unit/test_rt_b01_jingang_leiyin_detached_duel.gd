extends GutTest
## Exercise the owner-selected two-copy control build in a complete detached duel.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1"
const SCENARIO_ID := "rt.scenario.b01_jingang_leiyin_candidate_v1"
const BATTLE_ID := "rt.battle.b01_jingang_leiyin_contact_71904"
const PLAYER_ID := "world_player"
const BOSS_ID := "world_boss_jingang"
const LEIYIN_ID := "rt.skill.world_candidate_leiyin_quan"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")


func test_two_copy_control_build_resolves_a_deterministic_detached_duel() -> void:
	var first := _run_duel()
	assert_true(bool(first.get("ok", false)), "the first detached candidate run must complete")
	if not bool(first.get("ok", false)):
		return
	assert_false(String(first.get("terminal_result", "")).is_empty(),
		"the control build and Jin'gang must reach a terminal result")
	assert_ne(String(first.get("terminal_result", "")), "timeout",
		"the duel should resolve through the selected candidate combat rules")
	assert_gt(int(first["event_counts"]["action_started"]), 0)
	assert_gt(int(first["event_counts"]["hit"]) + int(first["event_counts"]["miss"]), 0)
	assert_gt(int(first["event_counts"]["control_toughness_attempt"]), 0,
		"the selected control deck should exercise Jin'gang's source toughness gate")
	assert_gt(int(first["event_counts"]["qi_regenerated"]), 0,
		"the completed trace should cross a selected 30-tick source-turn boundary")

	var repeated := _run_duel()
	assert_true(bool(repeated.get("ok", false)), "the replayed detached candidate run must complete")
	if not bool(repeated.get("ok", false)):
		return
	assert_eq(repeated.get("final_state_hash", ""), first.get("final_state_hash", ""),
		"the same content, seed, battle ID and auto trace must reproduce the final state")
	assert_eq(repeated.get("terminal_result", ""), first.get("terminal_result", ""))
	assert_eq(repeated.get("event_counts", {}), first.get("event_counts", {}))
	print("B01 Leiyin control duel seed 71904: %s at tick %d; Chen Yu HP %d, Jin'gang HP %d; %d actions, %d hits, %d misses, %d toughness attempts %s, %d stun effects applied, %d source-turn Qi events; damage by attacker %s; final hash %s" % [
		String(first["terminal_result"]), int(first["combat_tick"]),
		int(first["player_hp"]), int(first["boss_hp"]),
		int(first["event_counts"]["action_started"]), int(first["event_counts"]["hit"]),
		int(first["event_counts"]["miss"]), int(first["event_counts"]["control_toughness_attempt"]),
		JSON.stringify(first["control_attempts"]),
		int(first["event_counts"]["stun_applied"]), int(first["event_counts"]["qi_regenerated"]),
		JSON.stringify(first["damage_by_attacker"]), String(first["final_state_hash"])])


func test_manual_control_line_reaches_terminal_with_source_skill_commands() -> void:
	var first := _run_manual_control_duel()
	assert_true(bool(first.get("ok", false)), String(first.get("diagnostic", "")))
	if not bool(first.get("ok", false)):
		return
	var summary: Dictionary = first["summary"]
	assert_eq(String(summary["player_control_mode"]), "manual")
	assert_eq(String(summary["boss_control_mode"]), "npc")
	assert_false(String(summary["terminal_result"]).is_empty())
	assert_gt(int(summary["player_commands"].get("play_prepared", 0)), 0,
		"the manual control line must issue a source-matched Leiyin card command")
	assert_gt(int(summary["event_counts"].get("control_toughness_attempt", 0)), 0)
	assert_gt(int(summary["event_counts"].get("qi_regenerated", 0)), 0,
		"the candidate command trace must cross the selected source-turn boundary")
	assert_eq(String(summary["final_state_hash"]).length(), 64)

	var repeated := _run_manual_control_duel()
	assert_true(bool(repeated.get("ok", false)), String(repeated.get("diagnostic", "")))
	if not bool(repeated.get("ok", false)):
		return
	assert_eq(repeated["summary"].get("final_state_hash", ""), summary["final_state_hash"],
		"the same manual command policy, seed, content and battle ID must replay identically")
	assert_eq(repeated["summary"].get("control_attempts", []), summary["control_attempts"])
	print("B01 manual Leiyin control line seed %d: %s at tick %d; Chen Yu HP %d, Jin'gang HP %d; commands %s; events %s; control attempts %s; final hash %s" % [
		int(summary["seed"]), String(summary["terminal_result"]), int(summary["combat_tick"]),
		int(summary["player_hp"]), int(summary["boss_hp"]), JSON.stringify(summary["player_commands"]),
		JSON.stringify(summary["event_counts"]), JSON.stringify(summary["control_attempts"]),
		String(summary["final_state_hash"])])


func _run_manual_control_duel() -> Dictionary:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	if typeof(content) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "Leiyin candidate content failed to load"}
	var battle_id := "rt.battle.b01_jingang_manual_control_71905"
	var begun: Variant = BattleFactory.begin(content, SCENARIO_ID, battle_id, 71905)
	if typeof(begun) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "manual control duel factory rejected the source matchup"}
	var state: Dictionary = begun
	var player_mode := String(state["actors"][PLAYER_ID].get("control_mode", ""))
	var boss_mode := String(state["actors"][BOSS_ID].get("control_mode", ""))
	if player_mode != "manual" or boss_mode != "npc":
		return {"ok": false, "diagnostic": "manual control duel needs a manual player and NPC boss"}
	var player_commands := {"draft_commit": 0, "play_prepared": 0,
		"basic_attack": 0, "discard_prepared": 0}
	var event_counts := {"action_started": 0, "hit": 0, "miss": 0,
		"control_toughness_attempt": 0, "control_toughness_decayed": 0,
		"skill_effect_resolved": 0, "stun_applied": 0, "qi_regenerated": 0}
	var control_attempts: Array[Dictionary] = []
	var tick_limit := int(state.get("combat_tick_limit", 0))
	for _step_index in tick_limit:
		if not String(state.get("terminal_result", "")).is_empty():
			break
		var commands: Array[Dictionary] = []
		if String(state.get("phase", "")) == "draft":
			commands = _manual_control_draft_commands(state)
		else:
			var command := _manual_control_player_command(state)
			if not command.is_empty():
				commands.append(command)
		for command: Dictionary in commands:
			if String(command.get("actor_id", "")) != PLAYER_ID:
				continue
			var command_kind := String(command.get("kind", ""))
			if player_commands.has(command_kind):
				player_commands[command_kind] = int(player_commands[command_kind]) + 1
		var stepped := BattleStep.step(state, commands)
		if not bool(stepped.get("ok", false)):
			return {"ok": false, "diagnostic": str(stepped.get("diagnostics", []))}
		state = stepped["state"]
		for event_value in stepped.get("events", []):
			if typeof(event_value) != TYPE_DICTIONARY:
				continue
			var event: Dictionary = event_value
			var kind := String(event.get("kind", ""))
			if event_counts.has(kind):
				event_counts[kind] = int(event_counts[kind]) + 1
			if kind == "control_toughness_attempt" \
					and String(event.get("actor_id", "")) == BOSS_ID:
				control_attempts.append({"tick": int(event.get("tick", -1)),
					"meter_before": int(event.get("meter_before", -1)),
					"gain": int(event.get("gain", -1)),
					"meter_after": int(event.get("meter_after", -1)),
					"threshold": int(event.get("threshold", -1)),
					"accepted": bool(event.get("accepted_by_source_profile", false))})
			if kind == "skill_effect_resolved" \
					and String(event.get("effect_kind", "")) == "stun" \
					and bool(event.get("applied", false)):
				event_counts["stun_applied"] = int(event_counts["stun_applied"]) + 1
	var terminal := String(state.get("terminal_result", ""))
	var summary := {"seed": 71905, "scenario_id": SCENARIO_ID, "battle_id": battle_id,
		"terminal_result": terminal, "combat_tick": int(state.get("combat_tick", -1)),
		"player_control_mode": player_mode, "boss_control_mode": boss_mode,
		"player_hp": int(state["actors"][PLAYER_ID]["stats"]["hp"]),
		"boss_hp": int(state["actors"][BOSS_ID]["stats"]["hp"]),
		"player_commands": player_commands, "event_counts": event_counts,
		"control_attempts": control_attempts, "final_state_hash": StateHash.of(state)}
	return {"ok": not terminal.is_empty() and terminal != "timeout",
		"diagnostic": "manual control duel reached %s at tick %d" % [terminal,
		int(state.get("combat_tick", -1))], "summary": summary}


func _manual_control_draft_commands(state: Dictionary) -> Array[Dictionary]:
	var commands: Array[Dictionary] = []
	var tick := int(state.get("combat_tick", 0))
	for actor_id_value in state.get("draft_pending_actors", []):
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var deck_state: Dictionary = actor["deck_state"]
		var candidates: Array = deck_state.get("candidates", [])
		var skill_by_instance: Dictionary = deck_state.get("skill_by_instance", {})
		var maximum := mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
		var selected: Array[String] = []
		if actor_id == PLAYER_ID:
			# This is a control-focused command probe, not a recommended deck order.
			for card_id_value in candidates:
				var card_id := String(card_id_value)
				if String(skill_by_instance.get(card_id, "")) == LEIYIN_ID \
						and selected.size() < maximum:
					selected.append(card_id)
		if selected.is_empty():
			var selected_skills: Dictionary = {}
			for card_id_value in candidates:
				var card_id := String(card_id_value)
				var skill_id := String(skill_by_instance.get(card_id, ""))
				if not selected_skills.has(skill_id) and selected.size() < maximum:
					selected.append(card_id)
					selected_skills[skill_id] = true
		if selected.is_empty() and not candidates.is_empty():
			selected.append(String(candidates[0]))
		commands.append(_manual_control_command(state, actor_id, "draft_commit",
			{"card_instance_ids": selected}, "b01_manual_control_draft_%s_%d" % [actor_id, tick]))
	return commands


func _manual_control_player_command(state: Dictionary) -> Dictionary:
	var player: Dictionary = state["actors"][PLAYER_ID]
	var boss: Dictionary = state["actors"][BOSS_ID]
	if bool(player.get("is_downed", false)) or bool(player.get("is_moving", false)) \
			or String(player.get("action_phase", "")) != "idle" \
			or bool(boss.get("is_downed", false)):
		return {}
	var distance := absi(int(boss["cell_x"]) - int(player["cell_x"])) \
		+ absi(int(boss["cell_y"]) - int(player["cell_y"]))
	var deck_state: Dictionary = player["deck_state"]
	var prepared: Array = deck_state.get("prepared", [])
	if not prepared.is_empty():
		var card_id := String(prepared[0])
		var skill_id := String(deck_state["skill_by_instance"].get(card_id, ""))
		var skill: Dictionary = state.get("skills", {}).get(skill_id, {})
		var remaining_cooldown := int(ActionRules._skill_cooldown_remaining(player, skill_id)) \
			if int(skill.get("cooldown_action_windows", 0)) > 0 else 0
		if skill_id == LEIYIN_ID and distance == 1 \
				and int(player["stats"].get("qi", 0)) >= int(skill.get("qi_cost", 0)) \
				and remaining_cooldown == 0:
			return _manual_control_command(state, PLAYER_ID, "play_prepared",
				{"card_instance_id": card_id, "target_id": BOSS_ID},
				"b01_manual_leiyin_%d" % int(state.get("combat_tick", 0)))
	if distance == 1:
		return _manual_control_command(state, PLAYER_ID, "basic_attack",
			{"target_id": BOSS_ID}, "b01_manual_basic_%d" % int(state.get("combat_tick", 0)))
	return {}


func _manual_control_command(state: Dictionary, actor_id: String, kind: String,
		payload: Dictionary, request_id: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state.get("combat_tick", 0)), "seq": int(actor["last_command_seq"]) + 1,
		"request_id": request_id, "actor_id": actor_id,
		"source": "manual" if actor_id == PLAYER_ID else "npc",
		"kind": kind, "payload": payload}


func _run_duel() -> Dictionary:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY, "the separate Leiyin candidate content pack must pass the production loader")
	if typeof(content) != TYPE_DICTIONARY:
		return {}
	var begun: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71904)
	assert_typeof(begun, TYPE_DICTIONARY, "the detached open-board source matchup must initialize")
	if typeof(begun) != TYPE_DICTIONARY:
		return {}
	var state: Dictionary = begun
	assert_eq(state["board"]["terrain"], ["...", "...", "..."],
		"the candidate duel must not invent source arena walls or portals")
	assert_eq(int(state["ruleset"].get("legacy_turn_ticks", 0)), 30)
	var player: Dictionary = state["actors"][PLAYER_ID]
	var boss: Dictionary = state["actors"][BOSS_ID]
	assert_eq(String(player.get("control_mode", "")), "manual")
	assert_eq(String(boss.get("control_mode", "")), "npc")
	assert_eq(int(boss["stats"].get("speed", 0)), 10)
	assert_eq(int(boss.get("qi_regen_per_legacy_turn", -1)), 4)
	assert_eq(int(player.get("qi_regen_per_legacy_turn", -1)), 6)
	var player_copies := _copies_by_skill(player)
	assert_eq(int(player_copies.get(LEIYIN_ID, 0)), 2)
	assert_eq(player_copies.size(), 4, "the control deck must contain exactly its four source skills")
	var boss_copies := _copies_by_skill(boss)
	assert_eq(boss_copies.size(), 1)
	assert_eq(int(boss_copies.values()[0]), 2,
		"Jin'gang's single source slot must map to two candidate card instances")
	var control_profile: Dictionary = boss.get("control_toughness_profile", {})
	assert_eq(int(control_profile.get("threshold", -1)), 100)
	assert_eq(int(control_profile.get("gain_per_attempt", -1)), 40)
	assert_eq(int(control_profile.get("decay_per_legacy_turn", -1)), 15)

	var drafted := BattleStep.step(state, _draft_commands(state, "opening"))
	assert_true(bool(drafted.get("ok", false)), str(drafted.get("diagnostics", [])))
	if not bool(drafted.get("ok", false)):
		return {}
	state = drafted["state"]
	var automatic := BattleStep.step(state, [_command(state, PLAYER_ID, "set_mode",
		{"mode": "auto"}, "b01_leiyin_full_duel_auto")])
	assert_true(bool(automatic.get("ok", false)), str(automatic.get("diagnostics", [])))
	if not bool(automatic.get("ok", false)):
		return {}
	state = automatic["state"]
	var counts := {"action_started": 0, "hit": 0, "miss": 0,
		"control_toughness_attempt": 0, "qi_regenerated": 0,
		"control_toughness_decayed": 0, "skill_effect_resolved": 0,
		"stun_applied": 0}
	var damage_by_attacker := {PLAYER_ID: 0, BOSS_ID: 0}
	var control_attempts: Array[Dictionary] = []
	var tick_limit := int(state.get("combat_tick_limit", 0))
	for _tick_index in tick_limit:
		if not String(state.get("terminal_result", "")).is_empty():
			break
		var commands: Array[Dictionary] = []
		if String(state.get("phase", "")) == "draft":
			commands = _draft_commands(state, "periodic")
			assert_false(commands.is_empty(), "every periodic draft must have a pending actor")
			if commands.is_empty():
				return {}
		var stepped := BattleStep.step(state, commands)
		assert_true(bool(stepped.get("ok", false)), str(stepped.get("diagnostics", [])))
		if not bool(stepped.get("ok", false)):
			return {}
		state = stepped["state"]
		for event_value in stepped.get("events", []):
			if typeof(event_value) != TYPE_DICTIONARY:
				continue
			var event: Dictionary = event_value
			var kind := String(event.get("kind", ""))
			if counts.has(kind):
				counts[kind] = int(counts[kind]) + 1
			if kind == "hit":
				var attacker_id := String(event.get("attacker_id", ""))
				if damage_by_attacker.has(attacker_id):
					damage_by_attacker[attacker_id] = int(damage_by_attacker[attacker_id]) \
						+ int(event.get("damage", 0))
			if kind == "control_toughness_attempt":
				control_attempts.append({"tick": int(event.get("tick", -1)),
					"meter_before": int(event.get("meter_before", -1)),
					"gain": int(event.get("gain", -1)),
					"meter_after": int(event.get("meter_after", -1)),
					"threshold": int(event.get("threshold", -1)),
					"accepted": bool(event.get("accepted_by_source_profile", false))})
			if kind == "skill_effect_resolved" \
					and String(event.get("effect_kind", "")) == "stun" \
					and bool(event.get("applied", false)):
				counts["stun_applied"] = int(counts["stun_applied"]) + 1
	var terminal := String(state.get("terminal_result", ""))
	var final_hash := StateHash.of(state)
	assert_false(final_hash.is_empty(), "the complete detached trace must produce a state hash")
	return {"ok": true, "content_hash": String(content.get("content_hash", "")),
		"terminal_result": terminal, "combat_tick": int(state.get("combat_tick", -1)),
		"player_hp": int(state["actors"][PLAYER_ID]["stats"]["hp"]),
		"boss_hp": int(state["actors"][BOSS_ID]["stats"]["hp"]),
		"event_counts": counts, "damage_by_attacker": damage_by_attacker,
		"control_attempts": control_attempts, "final_state_hash": final_hash}


func _copies_by_skill(actor: Dictionary) -> Dictionary:
	var counts: Dictionary = {}
	var deck_state: Dictionary = actor.get("deck_state", {})
	var skill_by_instance: Dictionary = deck_state.get("skill_by_instance", {})
	for instance_id_value in skill_by_instance.keys():
		var skill_id := String(skill_by_instance[instance_id_value])
		counts[skill_id] = int(counts.get(skill_id, 0)) + 1
	return counts


func _draft_commands(state: Dictionary, request_prefix: String) -> Array[Dictionary]:
	var commands: Array[Dictionary] = []
	for actor_id_value in state.get("draft_pending_actors", []):
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var deck_state: Dictionary = actor["deck_state"]
		var candidates: Array = deck_state.get("candidates", [])
		var skill_by_instance: Dictionary = deck_state.get("skill_by_instance", {})
		var maximum := mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
		var selected: Array[String] = []
		var selected_skills: Dictionary = {}
		for card_id_value in candidates:
			var card_id := String(card_id_value)
			var skill_id := String(skill_by_instance.get(card_id, ""))
			if not selected_skills.has(skill_id) and selected.size() < maximum:
				selected.append(card_id)
				selected_skills[skill_id] = true
		for card_id_value in candidates:
			var card_id := String(card_id_value)
			if selected.size() >= maximum:
				break
			if not selected.has(card_id):
				selected.append(card_id)
		if selected.is_empty():
			continue
		commands.append(_command(state, actor_id, "draft_commit",
			{"card_instance_ids": selected}, "%s_%s_%d" % [request_prefix, actor_id,
			int(state.get("combat_tick", 0))]))
	return commands


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary,
		request_id: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]), "seq": int(actor["last_command_seq"]) + 1,
		"request_id": request_id, "actor_id": actor_id, "source": "manual",
		"kind": kind, "payload": payload}
