extends GutTest
## B01: exercise the source one-shot Benlei card against Jin'gang's detached source statline.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1"
const SCENARIO_ID := "rt.scenario.b01_jingang_source_statline_detached"
const BATTLE_ID := "rt.battle.b01_benlei_jingang_matchup_71902"
const PLAYER_ID := "world_player"
const BOSS_ID := "world_boss_jingang"
const BENLEI_SKILL_ID := "rt.skill.world_candidate_benlei_dao"
const JINGANG_STATUS_ID := "status.qinghe.jingang_bufang"
const HUIYAN_PASSIVE_ID := "mindlaw.huiyan_jue"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")


func test_source_benlei_resolves_jingang_weakness_reduction_and_huiyan_critical() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY, "the exact detached source matchup bundle loads")
	if typeof(content) != TYPE_DICTIONARY:
		return
	var begun: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71902)
	assert_typeof(begun, TYPE_DICTIONARY, "the exact source-statline encounter initializes")
	if typeof(begun) != TYPE_DICTIONARY:
		return
	var state: Dictionary = begun
	var player_before: Dictionary = state["actors"][PLAYER_ID]
	var boss_before: Dictionary = state["actors"][BOSS_ID]
	assert_eq(String(state["scenario_id"]), SCENARIO_ID)
	var source_boss_cards: Dictionary = boss_before["deck_state"]["skill_by_instance"]
	assert_eq(source_boss_cards.size(), 2)
	for source_card_id in source_boss_cards:
		assert_eq(String(source_boss_cards[source_card_id]), "rt.skill.world_candidate_pudao_kan")
	assert_eq(int(player_before["stats"]["speed"]), 14)
	assert_eq(int(boss_before["stats"]["speed"]), 10)
	assert_eq(boss_before.get("source_status_ids", []), [JINGANG_STATUS_ID])
	assert_eq(int(boss_before.get("element_resists_bp", {}).get("thunder", 0)), -10000)
	assert_eq(int(boss_before.get("flat_damage_reduction", -1)), 10)
	assert_eq(String(player_before.get("passive_reaction", {}).get("source_id", "")),
		HUIYAN_PASSIVE_ID)

	var player_deck: Dictionary = player_before["deck_state"]
	var player_skill_by_instance: Dictionary = player_deck["skill_by_instance"]
	var benlei_card_id := ""
	for candidate_value in player_deck["candidates"]:
		var candidate_id := String(candidate_value)
		if String(player_skill_by_instance.get(candidate_id, "")) == BENLEI_SKILL_ID \
				and candidate_id == "world_benlei_dao_01":
			benlei_card_id = candidate_id
			break
	assert_false(benlei_card_id.is_empty(), "the exact conditional source Benlei slot is offered")
	if benlei_card_id.is_empty():
		return
	assert_eq(player_deck.get("target_conditions_by_instance", {}).get(benlei_card_id, []),
		[{"kind": "target_has_status", "status": JINGANG_STATUS_ID}],
		"the selected source slot keeps its Jin'gang-status condition")
	var boss_deck: Dictionary = boss_before["deck_state"]
	var boss_cards: Array = boss_deck["candidates"].duplicate()
	var drafted := BattleStep.step(state, [
		_command(state, PLAYER_ID, "draft_commit", {"card_instance_ids": [benlei_card_id]},
			"benlei_jingang_player_draft"),
		_command(state, BOSS_ID, "draft_commit", {"card_instance_ids": boss_cards},
			"benlei_jingang_boss_draft"),
	])
	assert_true(bool(drafted.get("ok", false)), str(drafted.get("diagnostics", [])))
	if not bool(drafted.get("ok", false)):
		return
	state = drafted["state"]
	var player: Dictionary = state["actors"][PLAYER_ID]
	var player_seq := int(player["last_command_seq"]) + 1
	var started := BattleStep.step(state, [{
		"schema_version": 1,
		"battle_id": BATTLE_ID,
		"delivery_tick": int(state["combat_tick"]),
		"seq": player_seq,
		"request_id": "benlei_jingang_source_hit",
		"actor_id": PLAYER_ID,
		"source": "manual",
		"kind": "play_prepared",
		"payload": {"card_instance_id": benlei_card_id, "target_id": BOSS_ID},
	}])
	assert_true(bool(started.get("ok", false)), str(started.get("diagnostics", [])))
	if not bool(started.get("ok", false)):
		return
	state = started["state"]
	player = state["actors"][PLAYER_ID]
	assert_eq(String(player.get("action_card_instance_id", "")), benlei_card_id)
	assert_eq([int(player["action_windup_ticks"]), int(player["action_active_ticks"]),
		int(player["action_recovery_ticks"])], [12, 1, 13])
	var contact_event: Dictionary = {}
	for _tick_index in 16:
		var stepped := BattleStep.step(state, [])
		assert_true(bool(stepped.get("ok", false)), str(stepped.get("diagnostics", [])))
		if not bool(stepped.get("ok", false)):
			return
		state = stepped["state"]
		for event_value in stepped.get("events", []):
			if typeof(event_value) != TYPE_DICTIONARY:
				continue
			var event: Dictionary = event_value
			if String(event.get("kind", "")) == "hit" \
					and String(event.get("attacker_id", "")) == PLAYER_ID \
					and String(event.get("target_id", "")) == BOSS_ID \
					and String(state["actors"][PLAYER_ID].get("action_card_instance_id", "")) == benlei_card_id:
				contact_event = event
				break
		if not contact_event.is_empty():
			break
	assert_false(contact_event.is_empty(), "the conditional source Benlei card must resolve contact")
	if contact_event.is_empty():
		return
	assert_eq(int(contact_event.get("tick", -1)), 12)
	assert_eq(int(contact_event.get("hit_chance_bp", -1)), 8100)
	assert_eq(int(contact_event.get("damage", -1)), 30,
		"15 base + 4 attack - 3 defense - 10 reduction, doubled by thunder weakness, then 2.5x Huiyan")
	assert_eq(int(contact_event.get("poise_damage", -1)), 3)
	assert_eq(String(contact_event.get("damage_element", "")), "thunder")
	assert_eq(int(contact_event.get("element_resist_bp", 0)), -10000)
	assert_eq(int(contact_event.get("element_factor_bp", 0)), 20000)
	assert_eq(int(contact_event.get("flat_damage_reduction", -1)), 10)
	assert_true(bool(contact_event.get("critical", false)))
	assert_eq(int(contact_event.get("critical_multiplier_bp", 0)), 25000)
	assert_eq(String(contact_event.get("critical_passive_id", "")), HUIYAN_PASSIVE_ID)
	assert_eq(int(state["actors"][BOSS_ID]["stats"]["hp"]), 250)
	assert_eq(int(state["actors"][BOSS_ID]["stats"]["poise"]), 32)
	print("B01 exact Benlei/Jin'gang matchup seed 71902: tick %d roll %d/%d, thunder %d bp, flat reduction %d, critical %d bp, damage %d, Jin'gang HP %d" % [
		int(contact_event["tick"]), int(contact_event.get("roll", -1)),
		int(contact_event.get("hit_chance_bp", -1)), int(contact_event.get("element_resist_bp", 0)),
		int(contact_event.get("flat_damage_reduction", 0)),
		int(contact_event.get("critical_multiplier_bp", 0)), int(contact_event.get("damage", 0)),
		int(state["actors"][BOSS_ID]["stats"]["hp"])])


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary,
		request_id: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(actor["last_command_seq"]) + 1,
		"request_id": request_id, "actor_id": actor_id, "source": "manual",
		"kind": kind, "payload": payload}
