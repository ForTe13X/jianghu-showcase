extends GutTest
## Exercise the owner-selected two-copy baseline build in a complete detached duel.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_jingang_baseline_candidate_v1"
const SCENARIO_ID := "rt.scenario.b01_jingang_baseline_candidate_v1"
const BATTLE_ID := "rt.battle.b01_jingang_baseline_detached_71904"
const PLAYER_ID := "world_player"
const BOSS_ID := "world_boss_jingang"
const BASELINE_SKILLS := [
	"rt.skill.world_candidate_hengsao_qianjun",
	"rt.skill.world_candidate_hantan_zhang",
	"rt.skill.world_candidate_liuye_feidao",
	"rt.skill.world_candidate_pofeng_dao",
]
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")


func test_two_copy_baseline_build_resolves_a_deterministic_detached_duel() -> void:
	var first := _run_duel()
	assert_true(bool(first.get("ok", false)), "the first detached candidate run must complete")
	if not bool(first.get("ok", false)):
		return
	assert_false(String(first.get("terminal_result", "")).is_empty(),
		"the baseline build and Jin'gang must reach a terminal result")
	assert_ne(String(first.get("terminal_result", "")), "timeout",
		"the duel should resolve through the selected candidate combat rules")
	assert_gt(int(first["event_counts"]["action_started"]), 0)
	assert_gt(int(first["event_counts"]["hit"]) + int(first["event_counts"]["miss"]), 0)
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
	print("B01 four-skill baseline duel seed 71904: %s at tick %d; Chen Yu HP %d, Jin'gang HP %d; %d actions, %d hits, %d misses, %d source-turn Qi events; damage by attacker %s; final hash %s" % [
		String(first["terminal_result"]), int(first["combat_tick"]),
		int(first["player_hp"]), int(first["boss_hp"]),
		int(first["event_counts"]["action_started"]), int(first["event_counts"]["hit"]),
		int(first["event_counts"]["miss"]), int(first["event_counts"]["qi_regenerated"]),
		JSON.stringify(first["damage_by_attacker"]), String(first["final_state_hash"])])


func _run_duel() -> Dictionary:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY, "the separate baseline candidate content pack must pass the production loader")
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
	assert_eq(player_copies.size(), BASELINE_SKILLS.size(),
		"the baseline deck must contain exactly Chen Yu's four source skills")
	for skill_id: String in BASELINE_SKILLS:
		assert_eq(int(player_copies.get(skill_id, 0)), 2,
			"the selected baseline deck must use two copies of each source skill")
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
		{"mode": "auto"}, "b01_baseline_full_duel_auto")])
	assert_true(bool(automatic.get("ok", false)), str(automatic.get("diagnostics", [])))
	if not bool(automatic.get("ok", false)):
		return {}
	state = automatic["state"]
	var counts := {"action_started": 0, "hit": 0, "miss": 0, "qi_regenerated": 0}
	var damage_by_attacker := {PLAYER_ID: 0, BOSS_ID: 0}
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
	var terminal := String(state.get("terminal_result", ""))
	var final_hash := StateHash.of(state)
	assert_false(final_hash.is_empty(), "the complete detached trace must produce a state hash")
	return {"ok": true, "content_hash": String(content.get("content_hash", "")),
		"terminal_result": terminal, "combat_tick": int(state.get("combat_tick", -1)),
		"player_hp": int(state["actors"][PLAYER_ID]["stats"]["hp"]),
		"boss_hp": int(state["actors"][BOSS_ID]["stats"]["hp"]),
		"event_counts": counts, "damage_by_attacker": damage_by_attacker,
		"final_state_hash": final_hash}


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
