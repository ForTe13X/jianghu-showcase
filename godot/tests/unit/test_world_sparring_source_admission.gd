extends GutTest
## Source admission produces a held B01 request; Main has no Start caller.

const Admission = preload("res://game/battle/world_sparring_source_admission.gd")
const PendingBridge = preload("res://game/battle/world_sparring_pending_bridge.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")

var _libs: Dictionary
var _items: Dictionary


func before_all() -> void:
	_libs = BattleAssembler.load_libs()
	_items = SkeletonGameState.load_item_defs()


func test_baseline_request_is_source_pinned_frozen_and_bridge_compatible() -> void:
	var world := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var before := StateHash.of(world)
	var produced := Admission.plan_start(world, _libs, _items)
	assert_true(bool(produced.get("ok", false)), String(produced.get("diagnostic", "")))
	if not bool(produced.get("ok", false)):
		return
	assert_true(bool(produced["candidate_only"]))
	assert_false(bool(produced["world_entry_allowed"]))
	assert_true(produced.is_read_only())
	var request: Dictionary = produced["request"]
	assert_eq(request.size(), 12)
	assert_true(request.is_read_only())
	assert_true((request["setup_snapshot"] as Dictionary).is_read_only())
	assert_eq(request["source_world_hash"], before)
	assert_eq(request["mapping_version"], WorldSparringMapper.MAPPING_VERSION)
	assert_eq(request["content_directory"], Admission.CONTENT_DIRECTORY)
	assert_eq(request["content_hash"], Admission.CONTENT_HASH)
	assert_eq(request["scenario_id"], Admission.BASELINE_SCENARIO_ID)
	assert_eq(request["participant_map"], {"world_player": "player",
		"world_rival": "npc.qinghe.rival"})
	var snapshot: Dictionary = request["setup_snapshot"]
	assert_false(bool(snapshot["world_entry_allowed"]))
	assert_false(snapshot.has("source_world_hash"),
		"the pre-allocation world hash belongs to the request, not the cold-rebuilt setup")
	var scenario: Dictionary = snapshot["scenario"]
	assert_true(scenario.is_read_only())
	assert_eq(scenario["terrain"], ["#..", "E..", "#.."])
	assert_eq(scenario["tile_metadata"]["traversal_costs"], [
		{"cell": [1, 0], "cost": 2}, {"cell": [1, 2], "cost": 2}])
	var player := _unit(scenario, "world_player")
	var rival := _unit(scenario, "world_rival")
	assert_eq(player["deck_id"], Admission.BASELINE_DECK_ID)
	assert_eq(player["stats"]["hp"], 120)
	assert_eq(player["stats"]["qi"], 60)
	assert_eq(rival["deck_id"], Admission.RIVAL_DECK_ID)
	assert_eq(rival["stats"]["hp"], 135)
	var loaded: Dictionary = ContentLoader.load_directory(Admission.CONTENT_DIRECTORY)
	assert_eq(loaded["content_hash"], Admission.CONTENT_HASH)
	var opening := PendingBridge.build_opening_checkpoint(
		{"battle_id": "rt.battle.qinghe_sparring_000001", "seed": 71011}, request, world)
	assert_true(bool(opening.get("ok", false)), String(opening.get("diagnostic", "")))
	assert_eq(StateHash.of(world), before, "source admission cannot mutate canonical world")
	assert_eq(StateHash.of(loaded["scenarios"][Admission.BASELINE_SCENARIO_ID].to_dict()),
		String(snapshot["base_scenario_hash"]), "dynamic setup leaves bundle bytes intact")


func test_control_request_selects_its_real_unlocked_loadout_and_cards() -> void:
	var world := _unlocked_control_world()
	assert_true(SkeletonGameState.is_valid(world))
	if not SkeletonGameState.is_valid(world):
		return
	var before := StateHash.of(world)
	var produced := Admission.plan_start(world, _libs, _items)
	assert_true(bool(produced.get("ok", false)), String(produced.get("diagnostic", "")))
	if not bool(produced.get("ok", false)):
		return
	var request: Dictionary = produced["request"]
	assert_eq(request["scenario_id"], Admission.CONTROL_SCENARIO_ID)
	assert_eq(request["setup_snapshot"]["player_loadout_id"],
		Admission.PLAYER_CONTROL_LOADOUT_ID)
	var scenario: Dictionary = request["setup_snapshot"]["scenario"]
	assert_eq(_unit(scenario, "world_player")["deck_id"], Admission.CONTROL_DECK_ID)
	var loaded: Dictionary = ContentLoader.load_directory(Admission.CONTENT_DIRECTORY)
	var deck: RtDeckDef = loaded["decks"][Admission.CONTROL_DECK_ID]
	assert_eq(deck.cards.size(), 8)
	assert_eq(deck.cards[0]["skill_id"], "rt.skill.world_candidate_leiyin_quan")
	assert_eq(StateHash.of(world), before)


func test_wounded_equipped_current_resources_and_status_are_applied_once() -> void:
	var world := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	world["player"]["stats"]["hp"] = 83
	world["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY] = 23
	world = _equip(world, "item.accessory.beiming_pei", "accessory")
	assert_true(SkeletonGameState.is_valid(world))
	if not SkeletonGameState.is_valid(world):
		return
	var before := StateHash.of(world)
	var produced := Admission.plan_start(world, _libs, _items)
	assert_true(bool(produced.get("ok", false)), String(produced.get("diagnostic", "")))
	if not bool(produced.get("ok", false)):
		return
	var request: Dictionary = produced["request"]
	var scenario: Dictionary = request["setup_snapshot"]["scenario"]
	var player := _unit(scenario, "world_player")
	assert_eq(player["stats"]["hp"], 83)
	assert_eq(player["stats"]["hp_max"], 120)
	assert_eq(player["stats"]["qi"], 23)
	assert_eq(player["stats"]["qi_max"], 60)
	assert_eq(player["stats"]["attack"], 6,
		"Beiming's attack bonus is converted from one equipment augmentation")
	assert_eq(player["stats"]["speed"], 11)
	assert_eq(player["hit_effects"], {"source_status_id": "status.beiming",
		"qi_steal_bp": 5000})
	assert_eq(player["deck_id"], Admission.BASELINE_DECK_ID,
		"equipment skill grants do not become new world cards")
	var opening := PendingBridge.build_opening_checkpoint(
		{"battle_id": "rt.battle.qinghe_sparring_000002", "seed": 71012}, request, world)
	assert_true(bool(opening.get("ok", false)), String(opening.get("diagnostic", "")))
	assert_eq(StateHash.of(world), before)
	assert_eq(Admission.plan_start(world, _libs, _items)["request"], request,
		"repeated admission is deterministic and does not consume RNG")


func test_source_skill_drift_and_unsupported_equipment_fail_closed() -> void:
	var world := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var before := StateHash.of(world)
	var source_id := "skill.palm.hantan_zhang"
	var altered_raw: Dictionary = (_libs["skills"][source_id] as SkillDef).to_dict()
	altered_raw["power"] = int(altered_raw["power"]) + 5
	var altered := SkillDef.from_dict(altered_raw)
	assert_not_null(altered)
	if altered == null:
		return
	var altered_libs := _libs.duplicate()
	altered_libs["skills"] = (_libs["skills"] as Dictionary).duplicate()
	altered_libs["skills"][source_id] = altered
	var rejected := Admission.plan_start(world, altered_libs, _items)
	assert_false(bool(rejected.get("ok", true)))
	assert_string_contains(String(rejected.get("diagnostic", "")), "unmapped_world_skill")
	assert_true((rejected.get("request", {}) as Dictionary).is_empty())
	assert_eq(StateHash.of(world), before)

	var armored := _equip(world, "item.armor.bugui_ruanjia", "armor")
	assert_true(SkeletonGameState.is_valid(armored))
	if not SkeletonGameState.is_valid(armored):
		return
	var armored_before := StateHash.of(armored)
	var unsupported := Admission.plan_start(armored, _libs, _items)
	assert_false(bool(unsupported.get("ok", true)))
	assert_string_contains(String(unsupported.get("diagnostic", "")),
		"unmapped_equipment_stat")
	assert_true(unsupported.is_read_only())
	assert_eq(StateHash.of(armored), armored_before)

	var armor_raw: Dictionary = (_items["item.armor.bugui_ruanjia"] as LtItemDef).to_dict()
	armor_raw["stat_mods"] = {"defense": 8}
	var status_only_armor := LtItemDef.from_dict(armor_raw)
	assert_not_null(status_only_armor)
	if status_only_armor == null:
		return
	var status_item_defs := _items.duplicate()
	status_item_defs[status_only_armor.id] = status_only_armor
	var status_unsupported := Admission.plan_start(armored, _libs, status_item_defs)
	assert_false(bool(status_unsupported.get("ok", true)))
	assert_string_contains(String(status_unsupported.get("diagnostic", "")),
		"unmapped_equipment_status")
	assert_eq(StateHash.of(armored), armored_before)


func test_ruleset_cap_and_ineligible_state_refuse_without_a_request() -> void:
	var world := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	world["player"]["stats"]["inner"] = 70
	world["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY] = 70
	assert_true(SkeletonGameState.is_valid(world))
	var over_cap := Admission.plan_start(world, _libs, _items)
	assert_false(bool(over_cap.get("ok", true)))
	assert_string_contains(String(over_cap.get("diagnostic", "")), "ruleset")
	assert_true((over_cap.get("request", {}) as Dictionary).is_empty())
	world["player"]["stats"]["inner"] = 60
	world["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY] = 60
	world["player"]["stats"]["hp"] = 0
	assert_true(SkeletonGameState.is_valid(world))
	var exhausted := Admission.plan_start(world, _libs, _items)
	assert_false(bool(exhausted.get("ok", true)))
	assert_true((exhausted.get("request", {}) as Dictionary).is_empty())


func _unit(scenario: Dictionary, actor_id: String) -> Dictionary:
	for value: Variant in scenario["units"]:
		if typeof(value) == TYPE_DICTIONARY \
				and String((value as Dictionary).get("unit_id", "")) == actor_id:
			return value
	return {}


func _equip(world: Dictionary, item_id: String, slot: String) -> Dictionary:
	var state := world.duplicate(true)
	state["inventory"]["owned"][item_id] = 1
	var item: LtItemDef = _items.get(item_id, null)
	assert_not_null(item)
	if item == null:
		return state
	var deltas: Variant = LtLootLedger.equip(state, item, slot)
	assert_not_null(deltas)
	if deltas == null:
		return state
	var equipped: Variant = Reducer.apply(state, deltas as Array)
	return equipped as Dictionary if typeof(equipped) == TYPE_DICTIONARY else state


func _unlocked_control_world() -> Dictionary:
	var world := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var required_skill := String(SkeletonGameState.BUILD_UNLOCK_SKILL.get(
		Admission.PLAYER_CONTROL_LOADOUT_ID, ""))
	var manual: LtItemDef = null
	for item_value: Variant in _items.values():
		var item: LtItemDef = item_value
		if item.learn_skill_id == required_skill:
			manual = item
			break
	assert_not_null(manual)
	if manual == null:
		return {}
	world["inventory"]["owned"][manual.id] = 1
	var deltas: Variant = LtLootLedger.learn(world, manual)
	var learned: Variant = Reducer.apply(world, deltas as Array)
	return SkeletonGameState.set_loadout(learned as Dictionary,
		Admission.PLAYER_CONTROL_LOADOUT_ID) if typeof(learned) == TYPE_DICTIONARY else {}
