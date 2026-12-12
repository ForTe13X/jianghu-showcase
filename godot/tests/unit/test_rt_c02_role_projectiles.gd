extends GutTest
## Launcher C02 trains against released crossbow and net techniques.

const GROUP_SCENE := preload("res://game/battle/group_trial_c02.tscn")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Reducer = preload("res://core/reducer.gd")
const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c02_group_training_v2"


func test_launcher_archer_shot_hits_after_its_source_is_interrupted() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var scenario: RtScenarioDef = content["scenarios"]["rt.scenario.c02_initial_auto"] as RtScenarioDef
	var archer_deck_id := ""
	for unit: Dictionary in scenario.units:
		if String(unit["unit_id"]) == "archer":
			archer_deck_id = String(unit["deck_id"])
	assert_eq(archer_deck_id, "rt.deck.c02_crossbow_archer")
	var archer_deck: RtDeckDef = content["decks"][archer_deck_id] as RtDeckDef
	assert_eq(String(archer_deck.cards[0]["skill_id"]), "rt.skill.c02_crossbow_bolt")
	assert_eq(String(archer_deck.cards[0]["target_policy"]), "lowest_hp_enemy",
		"NPC policy needs a ranged target policy on its prepared queue head")

	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var session: Node = GROUP_SCENE.instantiate()
	session.process_mode = Node.PROCESS_MODE_DISABLED
	session.set_process(false)
	session.set_physics_process(false)
	viewport.add_child(session)
	await get_tree().process_frame
	var state: Dictionary = session.get("state")
	assert_eq(int(state.get("world_seed", -1)), 1713)
	var shot := ""
	while int(state["combat_tick"]) < 250 and shot.is_empty():
		session.call("_advance_tick")
		state = session.get("state")
		shot = _archer_projectile(state)
	assert_false(shot.is_empty(),
		"fixed-seed launcher combat releases a real archer projectile before tick 250")
	if shot.is_empty():
		viewport.queue_free()
		return
	var shot_id := String(shot.split("|", false)[0])
	var release_tick := int(state["combat_tick"])
	var action_id := String(state["actors"]["archer"]["action_id"])
	var companion_hp_before := int(state["actors"]["companion"]["stats"]["hp"])
	assert_false(action_id.is_empty(), "the projectile was released by an active archer action")
	var controlled: Dictionary = ActionRules.resolve_hard_control_requests(state,
		{"archer": {"duration": 8, "sources": ["c02_role_test"],
			"action_ids": [action_id]}}, release_tick)
	assert_true(controlled["accepted"].has("archer"))
	var interrupted_value: Variant = Reducer.apply(state, controlled["deltas"])
	assert_typeof(interrupted_value, TYPE_DICTIONARY)
	if typeof(interrupted_value) != TYPE_DICTIONARY:
		viewport.queue_free()
		return
	var interrupted: Dictionary = interrupted_value
	assert_eq(String(interrupted["actors"]["archer"]["action_phase"]), "hard_cc")
	assert_eq(_archer_projectile(interrupted), shot,
		"the released projectile remains in canonical state after the source is stopped")
	var projectile_hit := false
	for _index in range(24):
		var stepped: Dictionary = BattleStep.step(interrupted, [])
		assert_true(bool(stepped.get("ok", false)), str(stepped.get("diagnostics", [])))
		if not bool(stepped.get("ok", false)):
			break
		interrupted = stepped["state"]
		for event_value: Variant in stepped["events"]:
			var event: Dictionary = event_value
			if String(event.get("kind", "")) == "hit" \
					and String(event.get("source", "")) == "projectile" \
					and String(event.get("attacker_id", "")) == "archer" \
					and String(event.get("target_id", "")) == "companion" \
					and String(event.get("ledger_key", "")).begins_with(shot_id + "|"):
				projectile_hit = true
		if projectile_hit:
			break
	assert_true(projectile_hit,
		"the already released archer shot still hits after its source is interrupted")
	assert_lt(int(interrupted["actors"]["companion"]["stats"]["hp"]), companion_hp_before)
	assert_gt(int(interrupted["combat_tick"]) - release_tick, 8,
		"the released bolt can arrive after its source's control duration ends")
	print("C02 archer projectile: seed=1713 release_tick=%d hit_after_interrupt=%s" % [
		release_tick, str(projectile_hit)])
	viewport.queue_free()
	await get_tree().process_frame


func _archer_projectile(state: Dictionary) -> String:
	for encoded: Variant in state.get("projectiles", []):
		var fields := String(encoded).split("|", false)
		if fields.size() > 1 and String(fields[1]) == "archer":
			return String(encoded)
	return ""
