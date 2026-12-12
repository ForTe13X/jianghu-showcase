extends GutTest
## B01: exercise the complete source Leiyin card against Jin'gang's detached source profile.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1"
const SCENARIO_ID := "rt.scenario.b01_jingang_leiyin_candidate_v1"
const BATTLE_ID := "rt.battle.b01_jingang_leiyin_contact_71904"
const PLAYER_ID := "world_player"
const BOSS_ID := "world_boss_jingang"
const LEIYIN_SKILL_ID := "rt.skill.world_candidate_leiyin_quan"
const JINGANG_STATUS_ID := "status.qinghe.jingang_bufang"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")


func test_source_leiyin_contact_obeys_jingang_control_toughness_and_source_turn_cadence() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY, "the separate detached candidate bundle passes the production content loader")
	if typeof(content) != TYPE_DICTIONARY:
		return
	var begun: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71904)
	assert_typeof(begun, TYPE_DICTIONARY, "the exact source-profile matchup initializes")
	if typeof(begun) != TYPE_DICTIONARY:
		return
	var state: Dictionary = begun
	assert_eq(String(state["scenario_id"]), SCENARIO_ID)
	assert_eq(state["board"]["terrain"], ["...", "...", "..."],
		"only adjacent-card contact is represented on this detached board")
	assert_eq(int(state["ruleset"].get("legacy_turn_ticks", 0)), 30)
	var player_before: Dictionary = state["actors"][PLAYER_ID]
	var boss_before: Dictionary = state["actors"][BOSS_ID]
	assert_eq(int(player_before["stats"]["speed"]), 14)
	assert_eq(int(boss_before["stats"]["speed"]), 10)
	assert_eq(boss_before.get("source_status_ids", []), [JINGANG_STATUS_ID])
	assert_eq(boss_before.get("control_toughness_profile", {}), {
		"source_status_id": JINGANG_STATUS_ID,
		"threshold": 100,
		"gain_per_attempt": 40,
		"decay_per_legacy_turn": 15,
	})
	assert_eq(int(player_before.get("qi_regen_per_legacy_turn", -1)), 6)
	assert_eq(int(boss_before.get("qi_regen_per_legacy_turn", -1)), 4)
	var deck_state: Dictionary = player_before["deck_state"]
	var skill_by_instance: Dictionary = deck_state["skill_by_instance"]
	var leiyin_card_id := ""
	for candidate_value in deck_state["candidates"]:
		var candidate_id := String(candidate_value)
		if String(skill_by_instance.get(candidate_id, "")) == LEIYIN_SKILL_ID:
			leiyin_card_id = candidate_id
			break
	assert_false(leiyin_card_id.is_empty(), "seed 71904 offers one of the two source Leiyin copies")
	if leiyin_card_id.is_empty():
		return
	var player_selection: Array[String] = [leiyin_card_id]
	for candidate_value in deck_state["candidates"]:
		var candidate_id := String(candidate_value)
		if candidate_id != leiyin_card_id and player_selection.size() < 3:
			player_selection.append(candidate_id)
	assert_eq(player_selection.size(), 3)
	var boss_cards: Array = boss_before["deck_state"]["candidates"].duplicate()
	var drafted := BattleStep.step(state, [
		_command(state, PLAYER_ID, "draft_commit", {"card_instance_ids": player_selection},
			"leiyin_jingang_player_draft"),
		_command(state, BOSS_ID, "draft_commit", {"card_instance_ids": boss_cards},
			"leiyin_jingang_boss_draft"),
	])
	assert_true(bool(drafted.get("ok", false)), str(drafted.get("diagnostics", [])))
	if not bool(drafted.get("ok", false)):
		return
	state = drafted["state"]
	var player: Dictionary = state["actors"][PLAYER_ID]
	assert_eq(int(player["stats"]["qi"]), 60)
	var start_tick := int(state["combat_tick"])
	var started := BattleStep.step(state, [_command(state, PLAYER_ID, "play_prepared",
		{"card_instance_id": leiyin_card_id, "target_id": BOSS_ID}, "leiyin_jingang_contact")])
	assert_true(bool(started.get("ok", false)), str(started.get("diagnostics", [])))
	if not bool(started.get("ok", false)):
		return
	state = started["state"]
	player = state["actors"][PLAYER_ID]
	assert_eq(int(player["stats"]["qi"]), 50, "the complete candidate card charges its source Qi cost")
	assert_eq([int(player["action_windup_ticks"]), int(player["action_active_ticks"]),
		int(player["action_recovery_ticks"])], [14, 2, 17])
	var hit_event: Dictionary = {}
	var effect_event: Dictionary = {}
	var toughness_event: Dictionary = {}
	for _tick_index in 20:
		var stepped := BattleStep.step(state, [])
		assert_true(bool(stepped.get("ok", false)), str(stepped.get("diagnostics", [])))
		if not bool(stepped.get("ok", false)):
			return
		state = stepped["state"]
		for event_value in stepped.get("events", []):
			if typeof(event_value) != TYPE_DICTIONARY:
				continue
			var event: Dictionary = event_value
			var event_kind := String(event.get("kind", ""))
			if event_kind == "control_toughness_attempt" \
					and String(event.get("actor_id", "")) == BOSS_ID \
					and String(event.get("attacker_id", "")) == PLAYER_ID:
				toughness_event = event
				continue
			if String(event.get("attacker_id", "")) != PLAYER_ID \
					or String(event.get("target_id", "")) != BOSS_ID:
				continue
			match event_kind:
				"hit":
					if String(event.get("source", "")) == "melee":
						hit_event = event
				"skill_effect_resolved":
					if String(event.get("effect_kind", "")) == "stun":
						effect_event = event
		if not hit_event.is_empty():
			break
	assert_false(hit_event.is_empty(), "the source Leiyin card resolves adjacent contact")
	assert_false(effect_event.is_empty(), "the source stun attempt is recorded beside contact")
	assert_false(toughness_event.is_empty(), "Jin'gang's mapped control-toughness gate is exercised")
	if hit_event.is_empty() or effect_event.is_empty() or toughness_event.is_empty():
		return
	assert_eq(int(hit_event.get("tick", -1)), start_tick + 14)
	assert_eq(int(hit_event.get("roll", -1)), 2259)
	assert_eq(int(hit_event.get("hit_chance_bp", -1)), 9900)
	assert_eq(int(hit_event.get("damage", -1)), 1)
	assert_eq(int(hit_event.get("poise_damage", -1)), 2)
	assert_eq(int(effect_event.get("chance_bp", -1)), 9500)
	assert_true(bool(effect_event.get("chance_passed", false)),
		"the selected deterministic source-effect roll passes Leiyin's 95% chance")
	assert_false(bool(toughness_event.get("accepted_by_source_profile", true)),
		"one 40-point attempt does not meet the 100-point source threshold")
	assert_eq(int(toughness_event.get("meter_before", -1)), 0)
	assert_eq(int(toughness_event.get("gain", -1)), 40)
	assert_eq(int(toughness_event.get("meter_after", -1)), 40)
	assert_false(bool(effect_event.get("applied", true)),
		"Jin'gang resists this control attempt through the source toughness profile")
	assert_eq(int(state["actors"][BOSS_ID].get("control_toughness_meter", -1)), 40)
	assert_eq(int(state["actors"][BOSS_ID].get("hard_cc_until_tick", -1)), 0)
	assert_eq(int(state["actors"][PLAYER_ID]["stats"]["qi"]), 50)
	print("B01 Leiyin/Jin'gang candidate seed 71904: contact tick %d, source chance %d bp, Jin'gang toughness 0 -> 40 / 100, no stun" % [
		int(hit_event["tick"]), int(effect_event.get("chance_bp", -1))])

	while int(state["combat_tick"]) < 30:
		var before_boundary := BattleStep.step(state, [])
		assert_true(bool(before_boundary.get("ok", false)), str(before_boundary.get("diagnostics", [])))
		if not bool(before_boundary.get("ok", false)):
			return
		state = before_boundary["state"]
	var rng_before_boundary := _actor_rng_cursors(state)
	var boundary := BattleStep.step(state, [])
	assert_true(bool(boundary.get("ok", false)), str(boundary.get("diagnostics", [])))
	if not bool(boundary.get("ok", false)):
		return
	state = boundary["state"]
	var player_regen := _find_actor_event(boundary.get("events", []), "qi_regenerated", PLAYER_ID)
	var boss_regen := _find_actor_event(boundary.get("events", []), "qi_regenerated", BOSS_ID)
	var toughness_decay := _find_actor_event(boundary.get("events", []),
		"control_toughness_decayed", BOSS_ID)
	assert_eq(int(player_regen.get("amount", -1)), 6)
	assert_eq(int(boss_regen.get("amount", -1)), 4)
	assert_eq(int(toughness_decay.get("interval_ticks", -1)), 30)
	assert_eq(int(toughness_decay.get("decay", -1)), 15)
	assert_eq(int(toughness_decay.get("meter_before", -1)), 40)
	assert_eq(int(toughness_decay.get("meter_after", -1)), 25)
	assert_eq(int(state["actors"][PLAYER_ID]["stats"]["qi"]), 56)
	assert_eq(int(state["actors"][BOSS_ID].get("control_toughness_meter", -1)), 25)
	assert_eq(_actor_rng_cursors(state), rng_before_boundary,
		"the 30-tick Qi and toughness effects do not advance RNG")


func _find_actor_event(events: Array, kind: String, actor_id: String) -> Dictionary:
	for event_value in events:
		if typeof(event_value) != TYPE_DICTIONARY:
			continue
		var event: Dictionary = event_value
		if String(event.get("kind", "")) == kind and String(event.get("actor_id", "")) == actor_id:
			return event
	return {}


func _actor_rng_cursors(state: Dictionary) -> Dictionary:
	var cursors: Dictionary = {}
	var actors: Dictionary = state.get("actors", {})
	for actor_id_value in actors.keys():
		var actor_id := String(actor_id_value)
		var actor: Dictionary = actors[actor_id]
		var actor_cursors: Dictionary = {}
		for field: String in ["deck_rng_cursor", "hit_rng_cursor", "effect_rng_cursor"]:
			if actor.has(field):
				actor_cursors[field] = String(actor[field])
		cursors[actor_id] = actor_cursors
	return cursors


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary,
		request_id: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(actor["last_command_seq"]) + 1,
		"request_id": request_id, "actor_id": actor_id, "source": "manual",
		"kind": kind, "payload": payload}
