extends GutTest
## Actual Town/world sources, detached public reducers and real NPC steps.
## This is not a native-input or human-controller acceptance claim.
const Source = preload("res://game/battle/local_civilian_source_v2.gd")
const BaseSource = preload("res://game/battle/local_civilian_source_v1.gd")
const Packs = preload("res://game/battle/local_civilian_profession_catalog.gd")
const BaseCatalog = preload("res://game/battle/local_civilian_combat_catalog.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const LifeCatalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Policy = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const Observe = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
var _world: Dictionary = {}


func before_all() -> void:
	var world := World.new_hex_game(91)
	var rng := RngService.new(World.run_seed(world))
	rng.restore_cursors(World.decode_rng_cursors(world[World.RNG_CURSORS_KEY]))
	var advanced := World.plan_advance_civil_time(world, 90, Layout.life_geometry(), rng)
	assert_true(advanced.get("ok", false), str(advanced.get("diagnostic")))
	if advanced.get("ok", false): _world = advanced["candidate_state"]


func test_new_bundle_and_explicit_pack_do_not_rewrite_genuine_base_character_facts() -> void:
	var catalog := Packs.load_catalog()
	assert_true(catalog["ok"], catalog["diagnostic"])
	if not catalog["ok"]: return
	assert_eq(catalog["profiles"].keys(), BaseCatalog.NPC_IDS)
	var loaded: Variant = Loader.load_directory(Source.CONTENT_DIRECTORY)
	assert_true(loaded is Dictionary)
	if not loaded is Dictionary: return
	assert_eq(loaded["content_hash"], Source.BASE_CONTENT_HASH)
	assert_eq(loaded["rulesets"][Source.RULESET_ID].schema_version, 17)
	assert_eq(loaded["rulesets"][Source.RULESET_ID].npc_action_policy, "flat_roles_ready_v1")
	var authored := 0
	for id: String in BaseCatalog.NPC_IDS:
		var pack: Dictionary = catalog["profiles"][id]
		var deck: RtDeckDef = loaded["decks"][pack["deck_id"]]
		assert_eq(deck.cards.size(), pack["card_copies"])
		if pack["npc_position_policy"] != "default_v1": authored += 1
	assert_eq(authored, 3)
	var old: Variant = Loader.load_directory(BaseSource.CONTENT_DIRECTORY)
	assert_eq(old["content_hash"], BaseSource.BASE_CONTENT_HASH)
	assert_eq(old["rulesets"][BaseSource.RULESET_ID].schema_version, 16)
	assert_false(old["rulesets"][BaseSource.RULESET_ID].to_dict().has("npc_action_policy"))


func test_all_eight_real_residents_keep_exact_geometry_build_base_stats_and_neutrality() -> void:
	if _world.is_empty(): return
	var before := StateHash.of(_world)
	for id: String in BaseCatalog.NPC_IDS:
		var binding := _binding(id)
		assert_false(binding.is_empty(), id)
		if binding.is_empty(): return
		var old := BaseSource.project_source(_world, Layout.life_geometry(), binding)
		var result := Source.project_source(_world, Layout.life_geometry(), binding)
		assert_true(result["ok"], id + ": " + result["diagnostic"])
		if not result["ok"] or not old["ok"]: return
		var setup: Dictionary = result["setup_snapshot"]
		for field: String in ["npc_source", "npc_loadout", "source_template_hash", "resident_life",
				"geometry_projection", "authorized_exits", "build_snapshot"]:
			assert_eq(setup[field], old["setup_snapshot"][field], id + " " + field)
		assert_eq(setup["npc_source"]["skills"], [])
		assert_eq(setup["source_admission_id"], Source.SOURCE_ADMISSION_ID)
		assert_ne(setup["materialized_content_hash"], old["content"]["content_hash"])
		assert_eq(setup["scenario"]["units"][0]["stats"], old["setup_snapshot"]["scenario"]["units"][0]["stats"])
		assert_eq(setup["scenario"]["units"][1]["retaliation_trigger_actor_id"], "player")
		assert_false(setup["scenario"].has("elevation"))
		var npc: Dictionary = setup["scenario"]["units"][1]
		if npc.has("npc_role_profile"):
			for cell: Array in npc["npc_role_profile"]["allowed_cells"]:
				assert_ne(String(setup["geometry_projection"]["terrain"][cell[1]]).substr(cell[0], 1), "#")
	assert_eq(StateHash.of(_world), before)


func test_self_hashed_profession_or_geometry_edits_cannot_authorize_a_frozen_setup() -> void:
	if _world.is_empty(): return
	var binding := _binding("npc.qinghe.shen_shuoshu")
	var result := Source.project_source(_world, Layout.life_geometry(), binding)
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]: return
	for change: String in ["pack", "role", "damage"]:
		var forged: Dictionary = result["setup_snapshot"].duplicate(true)
		match change:
			"pack": forged["resident_combat_profile"]["profession_pack"]["skill_id"] = "rt.skill.profession_lu_qinna_v1"
			"role": forged["scenario"]["units"][1]["npc_role_profile"]["preferred_range"] = 4
			"damage": forged["resolved_skills"]["rt.skill.profession_shen_xingmu_v1"]["damage"] = 99
		assert_ne(StateHash.of(forged), result["setup_hash"])
		assert_false(Source.content_for_setup(_world, Layout.life_geometry(), binding, forged)["ok"], change)
	assert_true(Source.content_for_setup(_world, Layout.life_geometry(), binding, result["setup_snapshot"])["ok"])


func test_actual_profession_opening_roundtrip_has_new_policy_without_changing_old_opening() -> void:
	if _world.is_empty(): return
	var binding := _binding("npc.qinghe.lu_qing")
	var result := Source.project_source(_world, Layout.life_geometry(), binding)
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]: return
	var opening := Source.build_opening(_world, Layout.life_geometry(), binding,
		result["setup_snapshot"], "rt.battle.profession_source_test", 71)
	assert_true(opening["ok"], opening["diagnostic"])
	if not opening["ok"]: return
	assert_eq(Policy.version_for_state(opening["state"]), "rt_policy_v4_flat_roles_ready")
	assert_eq(Observe.observe(opening["state"], "resident")["schema_version"], 16)
	var restored := Codec.decode_checkpoint(opening["checkpoint_payload"], result["content"])
	assert_true(restored["ok"])
	assert_eq(restored["state"], opening["state"])
	var old := BaseSource.project_source(_world, Layout.life_geometry(), binding)
	var retained := BaseSource.build_opening(_world, Layout.life_geometry(), binding,
		old["setup_snapshot"], "rt.battle.profession_old_source_test", 71)
	assert_true(retained["ok"], retained["diagnostic"])
	if retained["ok"]:
		assert_eq(Policy.version_for_state(retained["state"]), "rt_policy_v3_civilian_retaliation")
		assert_false(Observe.observe(retained["state"], "resident").has("npc_action_policy"))


func test_three_authored_cards_are_actually_started_by_real_town_resident_policy() -> void:
	if _world.is_empty(): return
	for id: String in ["npc.qinghe.shen_shuoshu", "npc.qinghe.lu_qing", "npc.qinghe.liang_sihai"]:
		var binding := _binding(id)
		var result := Source.project_source(_world, Layout.life_geometry(), binding)
		assert_true(result["ok"], result["diagnostic"])
		if not result["ok"]: return
		var expected: String = result["setup_snapshot"]["resident_combat_profile"]["profession_pack"]["skill_id"]
		var opened := Source.build_opening(_world, Layout.life_geometry(), binding,
			result["setup_snapshot"], "rt.battle.profession_policy_test", 71)
		assert_true(opened["ok"], opened["diagnostic"])
		if not opened["ok"]: return
		var state: Dictionary = opened["state"]
		var draft: Array[Dictionary] = []
		for actor_id: String in state["draft_pending_actors"]:
			var selected: Array = [] if actor_id == "player" else state["actors"][actor_id]["deck_state"]["candidates"].slice(0, 2)
			draft.append(_command(state, 0, "draft_commit", {"card_instance_ids": selected}, actor_id))
		var stepped := Step.step(state, draft)
		assert_true(stepped["ok"], str(stepped.get("diagnostics")))
		if not stepped["ok"]: return
		state = stepped["state"]
		stepped = Step.step(state, [_command(state, 1, "basic_attack", {"target_id": "resident"}, "player")])
		assert_true(stepped["ok"], str(stepped.get("diagnostics")))
		if not stepped["ok"]: return
		state = stepped["state"]
		var started := false
		for _tick in 300:
			stepped = Step.step(state, [])
			assert_true(stepped["ok"], str(stepped.get("diagnostics")))
			if not stepped["ok"]: return
			state = stepped["state"]
			for event: Dictionary in stepped["events"]:
				if event.get("kind") == "action_started" and event.get("actor_id") == "resident":
					var actor: Dictionary = state["actors"]["resident"]
					var instance: String = actor["action_card_instance_id"]
					started = actor["deck_state"]["skill_by_instance"].get(instance) == expected
			if started: break
		assert_true(started, id + " must execute its real authored card, not only parse it")


func _binding(id: String) -> Dictionary:
	var context := LifeCatalog.compile_geometry(Layout.life_geometry())
	for resident: Dictionary in Life.projection(_world[World.QINGHE_TOWN_KEY]["life"]):
		if resident["id"] != id: continue
		for direction: Array in [[-1, 0], [1, 0], [0, -1], [0, 1]]:
			var cell := [int(resident["cell"][0]) + int(direction[0]), int(resident["cell"][1]) + int(direction[1])]
			if context.address_valid({"site_id": resident["site_id"], "floor_id": resident["floor_id"], "cell": cell}):
				return {"schema_version": 2, "target_id": id, "site_id": resident["site_id"],
					"floor_id": resident["floor_id"], "player_source_cell": cell}
	return {}


func _command(state: Dictionary, seq: int, kind: String, payload: Dictionary, actor_id: String) -> Dictionary:
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "profession_source_%s_%d" % [actor_id, seq], "actor_id": actor_id,
		"source": "manual" if actor_id == "player" else "npc", "kind": kind, "payload": payload}
