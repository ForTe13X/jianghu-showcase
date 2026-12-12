extends GutTest
## B01: run the owner-approved timing and source-statline candidates in a detached duel.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1"
const SCENARIO_ID := "rt.scenario.b01_jingang_source_statline_detached"
const BATTLE_ID := "rt.battle.b01_jingang_source_statline_duel_71902"
const PLAYER_ID := "world_player"
const BOSS_ID := "world_boss_jingang"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")


func test_fixed_seed_candidate_duel_reaches_a_terminal_result_without_world_entry() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY, "the detached source candidate bundle must pass the production loader")
	if typeof(content) != TYPE_DICTIONARY:
		return
	print("B01 detached Jin'gang candidate content hash: %s" % String(content["content_hash"]))
	var begun: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 71902)
	assert_typeof(begun, TYPE_DICTIONARY, "the open 3x3 candidate fixture initializes")
	if typeof(begun) != TYPE_DICTIONARY:
		return
	var state: Dictionary = begun
	assert_eq(String(state["phase"]), "draft")
	assert_eq(state["board"]["terrain"], ["...", "...", "..."],
		"the source arena geometry remains excluded from this duel")
	assert_eq(String(state["actors"][BOSS_ID]["control_mode"]), "npc")
	assert_eq(int(state["actors"][BOSS_ID]["stats"]["speed"]), 10,
		"the detached actor speed feeds the approved action-cycle mapping")

	var opening_draft: Dictionary = BattleStep.step(state, _draft_commands(state, "opening"))
	assert_true(opening_draft.get("ok", false), str(opening_draft.get("diagnostics", [])))
	if not opening_draft.get("ok", false):
		return
	state = opening_draft["state"]
	assert_eq(String(state["phase"]), "action")
	var player: Dictionary = state["actors"][PLAYER_ID]
	var auto_result: Dictionary = BattleStep.step(state, [_command(state, PLAYER_ID, "set_mode",
		{"mode": "auto"}, "b01_jingang_detached_auto")])
	assert_true(auto_result.get("ok", false), str(auto_result.get("diagnostics", [])))
	if not auto_result.get("ok", false):
		return
	state = auto_result["state"]
	assert_eq(String(state["actors"][PLAYER_ID]["control_mode"]), "auto")
	assert_eq(String(state["actors"][BOSS_ID]["control_mode"]), "npc")

	var event_counts := {"action_started": 0, "hit": 0, "miss": 0}
	var tick_limit := int(state.get("combat_tick_limit", 0))
	for _tick_index in tick_limit:
		if not String(state.get("terminal_result", "")).is_empty():
			break
		var commands: Array[Dictionary] = []
		if String(state.get("phase", "")) == "draft":
			commands = _draft_commands(state, "periodic")
			if commands.is_empty():
				assert_true(false, "a periodic draft must have at least one pending actor")
				return
		var stepped: Dictionary = BattleStep.step(state, commands)
		assert_true(stepped.get("ok", false), str(stepped.get("diagnostics", [])))
		if not stepped.get("ok", false):
			return
		state = stepped["state"]
		for event_value in stepped.get("events", []):
			if typeof(event_value) != TYPE_DICTIONARY:
				continue
			var kind := String(event_value.get("kind", ""))
			if event_counts.has(kind):
				event_counts[kind] = int(event_counts[kind]) + 1

	var terminal := String(state.get("terminal_result", ""))
	assert_false(terminal.is_empty(), "the fixed-seed detached duel must terminate before the tick limit")
	assert_ne(terminal, "timeout", "this candidate playtest must resolve through the duel rules")
	assert_gt(int(event_counts["action_started"]), 0)
	assert_gt(int(event_counts["hit"]) + int(event_counts["miss"]), 0)
	print("B01 detached Jin'gang duel seed 71902: %s at tick %d; Chen Yu HP %d, Jin'gang HP %d; %d actions, %d hits, %d misses" % [
		terminal, int(state["combat_tick"]), int(state["actors"][PLAYER_ID]["stats"]["hp"]),
		int(state["actors"][BOSS_ID]["stats"]["hp"]), int(event_counts["action_started"]),
		int(event_counts["hit"]), int(event_counts["miss"])])


func test_jingang_source_pudao_card_starts_and_resolves_at_speed_scaled_contact() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY, "the detached source candidate bundle must load")
	if typeof(content) != TYPE_DICTIONARY:
		return
	var begun: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.b01_jingang_pudao_contact_71902", 71902)
	assert_typeof(begun, TYPE_DICTIONARY, "the source-statline encounter initializes")
	if typeof(begun) != TYPE_DICTIONARY:
		return
	var state: Dictionary = begun
	var drafted := BattleStep.step(state, _draft_commands(state, "pudao_contact"))
	assert_true(bool(drafted.get("ok", false)), str(drafted.get("diagnostics", [])))
	if not bool(drafted.get("ok", false)):
		return
	state = drafted["state"]
	var boss: Dictionary = state["actors"][BOSS_ID]
	var deck_state: Dictionary = boss["deck_state"]
	var skill_by_instance: Dictionary = deck_state["skill_by_instance"]
	var card_id := ""
	for prepared_value in deck_state["prepared"]:
		var candidate_id := String(prepared_value)
		if String(skill_by_instance.get(candidate_id, "")) == "rt.skill.world_candidate_pudao_kan":
			card_id = candidate_id
			break
	assert_false(card_id.is_empty(), "Jin'gang's prepared source deck must contain Pudaokan")
	if card_id.is_empty():
		return
	var start_tick := int(state["combat_tick"])
	var started := BattleStep.step(state, [{
		"schema_version": 1,
		"battle_id": String(state["battle_id"]),
		"delivery_tick": start_tick,
		"seq": int(boss["last_command_seq"]) + 1,
		"request_id": "jingang_pudao_source_contact",
		"actor_id": BOSS_ID,
		"source": "npc",
		"kind": "play_prepared",
		"payload": {"card_instance_id": card_id, "target_id": PLAYER_ID},
	}])
	assert_true(bool(started.get("ok", false)), str(started.get("diagnostics", [])))
	if not bool(started.get("ok", false)):
		return
	state = started["state"]
	boss = state["actors"][BOSS_ID]
	assert_eq(String(boss["deck_state"]["skill_by_instance"][card_id]),
		"rt.skill.world_candidate_pudao_kan")
	assert_eq([int(boss["action_windup_ticks"]), int(boss["action_active_ticks"]),
		int(boss["action_recovery_ticks"])], [17, 2, 18],
		"Pudaokan's 12/1/13 reference profile scales cumulatively from speed 14 to source speed 10")
	assert_eq([int(boss["action_counter_window_start"]),
		int(boss["action_counter_window_end"])], [12, 17])
	var contact_event: Dictionary = {}
	var contact_tick := -1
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
			if ["hit", "miss"].has(String(event.get("kind", ""))) \
					and String(event.get("attacker_id", "")) == BOSS_ID \
					and String(event.get("target_id", "")) == PLAYER_ID \
					and String(state["actors"][BOSS_ID].get("action_card_instance_id", "")) == card_id:
				contact_event = event
				contact_tick = int(event.get("tick", -1))
				break
		if not contact_event.is_empty():
			break
	assert_false(contact_event.is_empty(), "Jin'gang's prepared Pudaokan must resolve its contact")
	if contact_event.is_empty():
		return
	assert_eq(String(contact_event["kind"]), "hit", "the selected fixed-seed source-card roll hits")
	assert_eq(contact_tick, start_tick + 17, "melee contact resolves at the scaled active boundary")
	assert_eq(int(contact_event.get("roll", -1)), 5051,
		"the explicit battle ID and seed preserve the selected deterministic hit stream")
	assert_eq(int(contact_event.get("hit_chance_bp", -1)), 7700)
	assert_eq(int(contact_event.get("damage", -1)), 19)
	assert_eq(int(contact_event.get("poise_damage", -1)), 3)
	assert_eq(int(state["actors"][PLAYER_ID]["stats"]["poise"]), 37)
	assert_eq(int(state["actors"][PLAYER_ID]["stats"]["hp"]), 101)
	print("B01 Jin'gang Pudaokan seed 71902: speed 10 profile 17/2/18, contact tick %d, roll %d/%d, damage %d, player HP %d, poise %d" % [
		contact_tick, int(contact_event.get("roll", -1)), int(contact_event.get("hit_chance_bp", -1)),
		int(contact_event.get("damage", 0)), int(state["actors"][PLAYER_ID]["stats"]["hp"]),
		int(state["actors"][PLAYER_ID]["stats"]["poise"])])


func _draft_commands(state: Dictionary, request_prefix: String) -> Array[Dictionary]:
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
			{"card_instance_ids": selected}, "%s_%s_%d" % [request_prefix, actor_id, tick]))
	return commands


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary,
		request_id: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(actor["last_command_seq"]) + 1,
		"request_id": request_id, "actor_id": actor_id, "source": "manual",
		"kind": kind, "payload": payload}
