extends RefCounted
## Detached synthetic evidence only; never used as a world character or source.

const DIR := "res://labs/combat_rt_lab/data/fixtures/rich_build_support_v1"
const SCENARIO := "rt.scenario.rich_build_support_v1"
const RULESET := "rt.ruleset.rich_build_support_v1"
const SKILL := "rt.skill.huqishi"
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Rules = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const Core = preload("res://core/reducer.gd")


static func setup(reactions: bool = false, accuracy: bool = false, hp_below: bool = false,
		secondary: bool = false) -> Dictionary:
	var loaded: Variant = Loader.load_directory(DIR)
	if not loaded is Dictionary:
		return {}
	var content: Dictionary = loaded
	if accuracy:
		var raw_rules: Dictionary = content["rulesets"][RULESET].to_dict()
		raw_rules["hit_chance_policy"] = "legacy_skill_evasion_v1"
		content["rulesets"][RULESET] = Rules.from_dict(raw_rules)
	var raw: Dictionary = content["scenarios"][SCENARIO].to_dict()
	if not reactions:
		raw["units"][0]["passive_reactions"]["entries"] = []
	if hp_below:
		raw["units"][0]["passive_reactions"]["entries"] = [{
			"reaction_id": "mindlaw.test.hp_guard", "source_kind": "mindlaw", "source_id": "mindlaw.test",
			"order": 0, "trigger": "on_hp_below", "trigger_param": 5000,
			"effect_kind": "shield", "amount": 8, "charges_per_battle": 3}]
	if secondary:
		var entry: Dictionary = raw["units"][0]["passive_reactions"]["entries"][0].duplicate(true)
		entry["reaction_id"] = "mindlaw.tiebushan.secondary_guard"
		entry["charges_per_battle"] = 1
		raw["units"][0]["passive_reactions"]["entries"] = [entry]
	content["scenarios"][SCENARIO] = Scenario.from_dict(raw, content["rulesets"], content["decks"])
	if content["scenarios"][SCENARIO] == null:
		return {}
	var definitions: Dictionary = {}
	for kind: String in ["rulesets", "skills", "decks", "scenarios"]:
		definitions[kind] = {}
		for id: String in content[kind]:
			definitions[kind][id] = content[kind][id].to_dict()
	content["content_hash"] = StateHash.of(definitions)
	var initial: Variant = Factory.begin(content, SCENARIO, "rt.battle.rich_support_test", 2813)
	if not initial is Dictionary:
		return {}
	var state: Dictionary = initial
	var commands: Array[Dictionary] = []
	for actor_id: String in state["draft_pending_actors"]:
		var offered: Array = state["actors"][actor_id]["deck_state"]["candidates"].duplicate()
		offered.sort() # blade_a, guard_a, guard_b; choose actual offers, guard first.
		var selected: Array = []
		for card: String in ["guard_a", "guard_b", "blade_a"]:
			if offered.has(card): selected.append(card)
		commands.append(command(state, "draft_commit", {"card_instance_ids": selected}, actor_id))
	var draft := Step.step(state, commands)
	if not bool(draft.get("ok", false)):
		return {}
	return {"state": draft["state"], "content": content}


static func command(state: Dictionary, kind: String, payload: Dictionary, actor_id: String = "player") -> Dictionary:
	var seq := int(state["actors"][actor_id]["last_command_seq"]) + 1
	return {"schema_version": 3 if kind == "cycle_prepared" else 1,
		"battle_id": state["battle_id"], "delivery_tick": int(state["combat_tick"]), "seq": seq,
		"request_id": "rich_%s_%s_%d_%d" % [actor_id, kind, state["combat_tick"], seq],
		"actor_id": actor_id, "source": "manual", "kind": kind, "payload": payload.duplicate(true)}


static func start(state: Dictionary, target: String = "player", card: String = "guard_a") -> Dictionary:
	var result := Deck.start_prepared_deltas(state, "player", card, target, "support_start")
	if not bool(result.get("ok", false)):
		return {}
	var applied: Variant = Core.apply(state, result["deltas"])
	return applied if applied is Dictionary else {}


static func projectile(id: String, tick: int, damage: int = 50, poise: int = 0,
		control: String = "none", duration: int = 0, accuracy: int = 0, counter: bool = false) -> String:
	return "|".join([id, "rival", "enemy", "2", "1", "0", "1", str(tick), "1", str(damage),
		"1", str(poise), str(int(counter)), control, str(duration), "10000", "physical", str(accuracy)])


static func events(result: Dictionary, kind: String) -> Array[Dictionary]:
	var selected: Array[Dictionary] = []
	for event: Dictionary in result.get("events", []):
		if event.get("kind", "") == kind: selected.append(event)
	return selected
