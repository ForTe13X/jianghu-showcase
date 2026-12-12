extends GutTest
## B01: exercise the source Hantan Zhang chill against Jin'gang's detached source statline.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1"
const SCENARIO_ID := "rt.scenario.b01_jingang_source_statline_detached"
const BATTLE_ID := "rt.battle.b01_hantan_jingang_matchup_71903"
const PLAYER_ID := "world_player"
const BOSS_ID := "world_boss_jingang"
const HANTAN_SKILL_ID := "rt.skill.world_candidate_hantan_zhang"
const JINGANG_STATUS_ID := "status.qinghe.jingang_bufang"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")


func test_source_hantan_delays_jingang_future_action_windows() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY, "the exact detached source matchup bundle loads")
	if typeof(content) != TYPE_DICTIONARY:
		return
	var begun: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71903)
	assert_typeof(begun, TYPE_DICTIONARY, "the exact source-statline encounter initializes")
	if typeof(begun) != TYPE_DICTIONARY:
		return
	var state: Dictionary = begun
	var boss_before: Dictionary = state["actors"][BOSS_ID]
	assert_eq(String(state["scenario_id"]), SCENARIO_ID)
	assert_eq(int(boss_before["stats"]["speed"]), 10)
	assert_eq(boss_before.get("source_status_ids", []), [JINGANG_STATUS_ID])
	assert_eq(int(boss_before.get("control_toughness_meter", -1)), 0)

	var player_before: Dictionary = state["actors"][PLAYER_ID]
	var player_deck: Dictionary = player_before["deck_state"]
	var player_skills: Dictionary = player_deck["skill_by_instance"]
	var hantan_card_id := ""
	for candidate_value in player_deck["candidates"]:
		var candidate_id := String(candidate_value)
		if String(player_skills.get(candidate_id, "")) == HANTAN_SKILL_ID:
			hantan_card_id = candidate_id
			break
	assert_false(hantan_card_id.is_empty(), "a source Hantan slot is offered for the selected seed")
	if hantan_card_id.is_empty():
		return
	var boss_cards: Array = boss_before["deck_state"]["candidates"].duplicate()
	var drafted := BattleStep.step(state, [
		_command(state, PLAYER_ID, "draft_commit", {"card_instance_ids": [hantan_card_id]},
			"hantan_jingang_player_draft"),
		_command(state, BOSS_ID, "draft_commit", {"card_instance_ids": boss_cards},
			"hantan_jingang_boss_draft"),
	])
	assert_true(bool(drafted.get("ok", false)), str(drafted.get("diagnostics", [])))
	if not bool(drafted.get("ok", false)):
		return
	state = drafted["state"]
	var player: Dictionary = state["actors"][PLAYER_ID]
	var started := BattleStep.step(state, [{
		"schema_version": 1,
		"battle_id": BATTLE_ID,
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(player["last_command_seq"]) + 1,
		"request_id": "hantan_jingang_source_contact",
		"actor_id": PLAYER_ID,
		"source": "manual",
		"kind": "play_prepared",
		"payload": {"card_instance_id": hantan_card_id, "target_id": BOSS_ID},
	}])
	assert_true(bool(started.get("ok", false)), str(started.get("diagnostics", [])))
	if not bool(started.get("ok", false)):
		return
	state = started["state"]
	var action_profile: Array[int] = [int(state["actors"][PLAYER_ID]["action_windup_ticks"]),
		int(state["actors"][PLAYER_ID]["action_active_ticks"]),
		int(state["actors"][PLAYER_ID]["action_recovery_ticks"])]
	var hit_event: Dictionary = {}
	var effect_event: Dictionary = {}
	var delay_event: Dictionary = {}
	for _tick_index in 24:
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
			if event_kind == "action_window_delayed":
				if String(event.get("actor_id", "")) == BOSS_ID:
					delay_event = event
				continue
			if String(event.get("attacker_id", "")) != PLAYER_ID \
					or String(event.get("target_id", "")) != BOSS_ID:
				continue
			match event_kind:
				"hit":
					if String(event.get("source", "")) == "melee":
						hit_event = event
				"skill_effect_resolved":
					if String(event.get("effect_kind", "")) == "action_delay":
						effect_event = event
				"action_window_delayed":
					delay_event = event
		if not hit_event.is_empty():
			break
	assert_false(hit_event.is_empty(), "the source Hantan card resolves contact")
	if hit_event.is_empty():
		return
	assert_eq(action_profile, [16, 1, 17])
	assert_eq(int(hit_event.get("tick", -1)), 16)
	assert_eq(int(hit_event.get("roll", -1)), 2161)
	assert_eq(int(hit_event.get("hit_chance_bp", -1)), 8100)
	assert_eq(int(hit_event.get("damage", -1)), 42)
	assert_eq(int(hit_event.get("poise_damage", -1)), 5)
	assert_true(bool(hit_event.get("critical", false)))
	assert_eq(int(hit_event.get("critical_multiplier_bp", -1)), 25000)
	assert_false(effect_event.is_empty(), "Hantan's action-delay result is emitted beside contact")
	assert_eq(int(effect_event.get("tick", -1)), 16)
	assert_eq(int(effect_event.get("chance_bp", -1)), 3500)
	assert_true(bool(effect_event.get("applied", false)),
		"the deterministic effect roll applies the owner-mapped chill candidate")
	assert_false(delay_event.is_empty(), "the effect delays Jin'gang's future action window")
	assert_eq(String(delay_event.get("actor_id", "")), BOSS_ID)
	assert_eq(int(delay_event.get("duration_ticks", -1)), 60)
	var boss_after: Dictionary = state["actors"][BOSS_ID]
	assert_eq(int(boss_after["action_start_tick"]), 6,
		"the already-running source Pudaokan keeps its original start tick")
	assert_eq(String(boss_after["action_phase"]), "windup",
		"the current action is not canceled by the future-window delay")
	var current_action_ready_tick := int(boss_after["action_start_tick"]) \
		+ int(boss_after["action_windup_ticks"]) + int(boss_after["action_active_ticks"]) \
		+ int(boss_after["action_recovery_ticks"])
	assert_eq(current_action_ready_tick, 43)
	assert_eq(int(delay_event.get("until_tick", -1)), current_action_ready_tick + 60)
	assert_eq(int(boss_after.get("action_delay_until_tick", -1)), 103)
	assert_eq(int(boss_after.get("control_toughness_meter", -1)), 0,
		"Jin'gang's hard-control toughness does not gate this chill action delay")
	print("B01 exact Hantan/Jin'gang matchup seed 71903: tick 16 roll 2161/8100, chill applied, next window 43 -> 103")


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary,
		request_id: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(actor["last_command_seq"]) + 1,
		"request_id": request_id, "actor_id": actor_id, "source": "manual",
		"kind": kind, "payload": payload}
