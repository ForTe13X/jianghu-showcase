extends GutTest
## Synthetic source-backed domain grants are not ordinary acquisition evidence.
## Tests do not activate Main/registry/save/rewards or claim physical controller behavior.

const Admission = preload("res://game/battle/d01_world_encounter_source_admission_v3.gd")
const OldAdmission = preload("res://game/battle/d01_world_encounter_source_admission.gd")
const AdmissionV2 = preload("res://game/battle/d01_world_encounter_source_admission_v2.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const Martial = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const MartialCatalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const BuildResolver = preload("res://game/build/build_resolver.gd")
const GearResolver = preload("res://labs/loot_lab/equipment_resolver.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Timing = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const DeckRules = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Core = preload("res://core/reducer.gd")
const TIMING_CONTEXT := {"policy": "source_ratio_cumulative_positive_v2", "reference_speed": 14}


func _rich() -> Dictionary:
	var plan: Dictionary = World.plan_upgrade_rich_build(World.new_game(43), Catalog.load())
	assert_true(plan["ok"], str(plan.get("diagnostic", "")))
	return plan.get("candidate_state", {})


func _grant(state: Dictionary, ids: Array) -> Dictionary:
	var rows: Array[Dictionary] = []
	for id: String in ids:
		rows.append({"definition_id": id, "quantity": 1, "fixed_option_id": ""})
	var catalog: Dictionary = Catalog.load()
	var plan: Dictionary = Ledger.plan_grant(state[World.INVENTORY_KEY], rows,
		{"kind": "test_fixture", "source_id": "test.source_v3", "transaction_id": "synthetic_source_v3"},
		catalog["item_defs"], catalog["affix_defs"])
	assert_true(plan["ok"], str(plan.get("diagnostic", "")))
	if not plan["ok"]: return {}
	return Core.apply_with_dictionary_transitions(state, [], [{"target_path": "", "key": World.INVENTORY_KEY,
		"expected": state[World.INVENTORY_KEY], "value": plan["inventory_after"]}])


func _study(state: Dictionary, id: String) -> Dictionary:
	var plan: Dictionary = World.plan_study_rich_manual(state, id, Catalog.load(), MartialCatalog.load_catalog())
	assert_true(plan["ok"], str(plan.get("diagnostic", "")))
	return plan.get("candidate_state", {})


func _apply(state: Dictionary, chosen: Dictionary) -> Dictionary:
	var plan: Dictionary = World.plan_apply_rich_build(state, chosen, "", Catalog.load(), MartialCatalog.load_catalog(), TIMING_CONTEXT)
	assert_true(plan["ok"], str(plan.get("diagnostic", "")))
	return plan.get("candidate_state", {})


func _add_huqi(state: Dictionary, chosen: Dictionary) -> Dictionary:
	var edited: Dictionary = Martial.edit_selection(state[World.MARTIAL_BUILD_KEY], state[World.INVENTORY_KEY], chosen,
		{"kind": "add_card", "technique_id": "skill.support.huqishi", "target_option_id": "", "condition_option_ids": []},
		MartialCatalog.load_catalog())
	assert_true(edited["ok"], str(edited.get("diagnostic", "")))
	return edited.get("selection", {})


func _route_selection(tieyi: bool) -> Dictionary:
	var equipment: Array = ["item.rich.tieyi_head", "item.rich.tieyi_wrist", "item.rich.tieyi_belt", "item.rich.tieyi_feet"] \
		if tieyi else ["item.rich.qingzhu_head", "item.rich.qingzhu_gloves", "item.rich.qingzhu_feet", "item.rich.qingzhu_cloak"]
	var mindlaw_book: String = "item.manual.shouxi_jue" if tieyi else "item.manual.xingxi_jue"
	var state := _grant(_rich(), equipment + ["item.manual.huqishi", mindlaw_book, "item.manual.xingqi_xiaotu"])
	if state.is_empty(): return {}
	for id: String in ["item.manual.huqishi", mindlaw_book, "item.manual.xingqi_xiaotu"]:
		state = _study(state, id)
		if state.is_empty(): return {}
	var chosen: Dictionary = Martial.selection(state[World.MARTIAL_BUILD_KEY], state[World.INVENTORY_KEY]["equipped"])
	for instance_id: String in state[World.INVENTORY_KEY]["instances"]:
		var definition: String = state[World.INVENTORY_KEY]["instances"][instance_id]["definition_id"]
		if equipment.has(definition):
			var slot: String = definition.trim_prefix("item.rich.tieyi_" if tieyi else "item.rich.qingzhu_")
			chosen["equipment_by_slot"][slot] = instance_id
	chosen["main_mindlaw_id"] = "mindlaw.tiebushan" if tieyi else "mindlaw.qinghe.xingxi"
	chosen["sub_mindlaw_id"] = "mindlaw.qinghe.shouxi" if tieyi else "mindlaw.tiebushan"
	chosen["meridian_node_ids"] = ["meridian.qinghe.guizang" if tieyi else "meridian.qinghe.tongxing"]
	chosen = _add_huqi(state, chosen)
	if chosen.is_empty(): return {}
	chosen = _add_huqi(state, chosen)
	if chosen.is_empty(): return {}
	# Exact occurrence identities remain public draft allocations; put Huqi first.
	var huqi: Array = chosen["cards"].slice(8)
	chosen["cards"] = huqi + chosen["cards"].slice(0, 8)
	return {"world": state, "selection": chosen}


func _tieyi_route() -> Dictionary:
	var fixture: Dictionary = _route_selection(true)
	if fixture.is_empty(): return {}
	return _apply(fixture["world"], fixture["selection"])


func _mass_grave(state: Dictionary) -> Dictionary:
	var out := state.duplicate(true)
	out["player_tile"] = "tile.qinghe.mass_grave"
	assert_true(World.is_valid(out))
	return out


func _opening(world: Dictionary) -> Dictionary:
	var plan: Dictionary = Admission.plan_start(world)
	assert_true(plan["ok"], str(plan.get("diagnostic", "")))
	if not plan["ok"]: return {}
	var built: Dictionary = Admission.build_opening(world, plan["request"], "rt.battle.source_v3_test", 2813)
	assert_true(built["ok"], str(built.get("diagnostic", "")))
	if not built["ok"]: return {}
	return {"world": world, "plan": plan, "opening": built}


func _draft(state: Dictionary) -> Dictionary:
	var commands: Array[Dictionary] = []
	for actor_id: String in state["draft_pending_actors"]:
		var actor: Dictionary = state["actors"][actor_id]
		var offered: Array = actor["deck_state"]["candidates"]
		commands.append({"schema_version": 1, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
			"seq": int(actor["last_command_seq"]) + 1, "request_id": "v3_draft_" + actor_id, "actor_id": actor_id,
			"source": "manual" if actor_id == "player" else "npc", "kind": "draft_commit",
			"payload": {"card_instance_ids": offered.slice(0, mini(3, offered.size()))}})
	var result: Dictionary = Step.step(state, commands)
	assert_true(result["ok"], str(result.get("diagnostics", [])))
	return result.get("state", {})


func test_town_preview_is_actual_read_only_and_includes_unlearned_definition_without_entitlement() -> void:
	var state := _rich()
	if state.is_empty(): return
	assert_ne(state["player_tile"], "tile.qinghe.mass_grave")
	var before: String = StateHash.of(state)
	var preview: Dictionary = Admission.project_build(state)
	assert_true(preview["ok"], str(preview.get("diagnostic", "")))
	if not preview["ok"]: return
	assert_eq(preview.keys().size(), 11)
	assert_true(preview["ruleset"] is RtRulesetDef)
	assert_true(preview["deck"] is RtDeckDef)
	assert_eq(preview["skills"].size(), 5)
	assert_eq(preview["preview_rows"].size(), 5)
	assert_eq(preview["deck"].cards.size(), 8)
	assert_eq(preview["actor_profile"]["stats"]["attack"], 4)
	assert_eq(preview["actor_profile"]["stats"]["defense"], 2)
	for row: Dictionary in preview["preview_rows"]:
		assert_eq(row["timing_label"], "来源速度相位（不含爆发）")
		assert_eq(row["damage_label"], "防御前伤害（命中后再结算）")
		if row["source_skill_id"] == "skill.support.huqishi":
			assert_false(row["available_to_deck"])
			assert_eq(row["shield_amount"], 8)
			assert_eq(row["damage_before_defense"], 0)
	assert_false(Admission.plan_start(state)["ok"], "Town preview does not authorize a Mass Grave attempt")
	var chosen: Dictionary = preview["selection"].duplicate(true)
	chosen["cards"][0]["technique_id"] = "skill.support.huqishi"
	chosen["cards"][0]["target_option_id"] = ""
	assert_false(Admission.project_build(state, chosen)["ok"], "available definition does not grant study rights")
	assert_eq(StateHash.of(state), before)


func test_owned_tieyi_route_materializes_skills_reactions_and_source_speed_phases() -> void:
	var world := _mass_grave(_tieyi_route())
	if world.is_empty(): return
	var before: String = StateHash.of(world)
	var preview: Dictionary = Admission.project_build(world)
	assert_true(preview["ok"], str(preview.get("diagnostic", "")))
	if not preview["ok"]: return
	var skill: RtSkillDef = preview["skills"]["rt.skill.huqishi"]
	assert_eq(skill.schema_version, 8)
	assert_eq(skill.support_profile["amount"], 14)
	assert_eq(skill.startup_ticks, 14)
	assert_eq(skill.recovery_ticks, 23)
	assert_eq(preview["actor_profile"]["stats"]["speed"], 13)
	assert_eq(preview["deck"].cards.size(), 10)
	var entries: Array = preview["actor_profile"]["passive_reactions"]["entries"]
	assert_eq(entries.size(), 2)
	assert_eq(entries[0]["reaction_id"], "mindlaw.tiebushan.primary_guard")
	assert_eq(entries[0]["charges_per_battle"], 3)
	assert_eq(entries[1]["reaction_id"], "set.qinghe.tieyi.four_guard")
	assert_eq(entries[1]["amount"], 2)
	assert_eq(entries[1]["charges_per_battle"], 1)
	var plan: Dictionary = Admission.plan_start(world)
	assert_true(plan["ok"], str(plan.get("diagnostic", "")))
	if not plan["ok"]: return
	var frozen: Dictionary = plan["request"]["setup_snapshot"]
	assert_eq(frozen["schema_version"], 2)
	assert_eq(frozen["scenario"]["schema_version"], 17)
	assert_eq(frozen["scenario"]["units"][0]["deck_id"], preview["deck"].id)
	assert_eq(frozen["scenario"]["units"][0]["stats"], preview["actor_profile"]["stats"])
	assert_eq(frozen["scenario"]["units"][0]["passive_reactions"], preview["actor_profile"]["passive_reactions"])
	assert_eq(frozen["scenario"]["units"][1]["passive_reactions"], {"schema_version": 1, "entries": []})
	assert_false(frozen["scenario"]["units"][0].has("passive_reaction"))
	assert_eq(plan["request"]["content_hash"], frozen["materialized_content_hash"])
	assert_ne(plan["request"]["content_hash"], Admission.BASE_CONTENT_HASH)
	var detached_choice: Dictionary = preview["selection"].duplicate(true)
	detached_choice["cards"] = detached_choice["cards"].slice(0, 1)
	var detached_preview: Dictionary = Admission.project_build(world, detached_choice)
	assert_true(detached_preview["ok"], str(detached_preview.get("diagnostic", "")))
	if detached_preview["ok"]: assert_eq(detached_preview["deck"].cards.size(), 1)
	assert_eq(Admission.plan_start(world)["request"]["setup_snapshot"]["player_deck"]["cards"].size(), 10,
		"the live producer never takes the Town draft override")
	assert_eq(StateHash.of(world), before)
	var baseline: Dictionary = Admission.plan_start(_mass_grave(_rich()))
	var heavy: Dictionary = Admission.plan_start(_mass_grave(_tieyi_route()))
	assert_true(baseline["ok"])
	assert_true(heavy["ok"])
	if baseline["ok"] and heavy["ok"]:
		assert_ne(baseline["request"]["content_hash"], heavy["request"]["content_hash"])


func test_full_owned_qingzhu_xingxi_tongxing_route_saves_applies_and_materializes_all_cards() -> void:
	var fixture: Dictionary = _route_selection(false)
	if fixture.is_empty(): return
	var world: Dictionary = fixture["world"]
	var chosen: Dictionary = fixture["selection"]
	var before: String = StateHash.of(world)
	var gear_catalog: Dictionary = Catalog.load()
	var martial_catalog: Dictionary = MartialCatalog.load_catalog()
	assert_false(Timing.preview_action_phases(5, 1, 18, 14, 17)["ok"], "retained v1 collapse is not silently changed")
	assert_false(BuildResolver.resolve(world["player"], world[World.INVENTORY_KEY],
		world[World.MARTIAL_BUILD_KEY], chosen, gear_catalog, martial_catalog)["ok"])
	var preview: Dictionary = Admission.project_build(world, chosen)
	assert_true(preview["ok"], str(preview.get("diagnostic", "")))
	if not preview["ok"]: return
	assert_eq(preview["ruleset"].schema_version, 15)
	assert_eq(preview["projection"]["timing_context"], TIMING_CONTEXT)
	assert_eq(preview["actor_profile"]["stats"]["speed"], 17)
	assert_eq(preview["deck"].cards.size(), 10)
	var support: RtSkillDef = preview["skills"]["rt.skill.huqishi"]
	assert_eq([support.startup_ticks, support.active_ticks, support.recovery_ticks], [5, 1, 18], "materialize authored values; runtime scales once")
	assert_eq(support.support_profile["amount"], 4)
	var phases: Dictionary = preview["projection"]["action_timing"]["skill.support.huqishi"]
	assert_eq([phases["windup_ticks"], phases["active_ticks"], phases["recovery_ticks"]], [5, 1, 14])
	for source_id: String in ["skill.fist.hengsao_qianjun", "skill.palm.hantan_zhang", "skill.hidden_weapon.liuye_feidao", "skill.blade.pofeng_dao"]:
		var count := 0
		for card: Dictionary in chosen["cards"]:
			if card["technique_id"] == source_id: count += 1
		assert_eq(count, 2, "all original skill occurrences remain selected")
	var saved: Dictionary = World.plan_save_rich_profile(world, chosen, "清竹通行", "", gear_catalog, martial_catalog, TIMING_CONTEXT)
	assert_true(saved["ok"], str(saved.get("diagnostic", "")))
	if not saved["ok"]: return
	assert_eq(saved["candidate_state"][World.MARTIAL_BUILD_KEY]["current"], world[World.MARTIAL_BUILD_KEY]["current"], "save is not apply")
	assert_eq(StateHash.of(world), before)
	var profile_id: String = saved["receipt"]["profile_id"]
	var saved_selection: Dictionary = saved["candidate_state"][World.MARTIAL_BUILD_KEY]["profiles"][profile_id]["selection"]
	var applied: Dictionary = World.plan_apply_rich_build(saved["candidate_state"], saved_selection,
		profile_id, gear_catalog, martial_catalog, TIMING_CONTEXT)
	assert_true(applied["ok"], str(applied.get("diagnostic", "")))
	if not applied["ok"]: return
	assert_eq(applied["candidate_state"]["world_rng_cursors"], world["world_rng_cursors"])
	assert_eq(applied["candidate_state"]["player"]["stats"], world["player"]["stats"], "derived speed is never baked into base stats")
	var opening: Dictionary = _opening(_mass_grave(applied["candidate_state"]))
	assert_false(opening.is_empty())
	if opening.is_empty(): return
	assert_eq(opening["opening"]["state"]["actors"]["player"]["stats"]["speed"], 17)
	assert_eq(opening["plan"]["request"]["setup_snapshot"]["player_deck"]["cards"].size(), 10)
	var heavy: Dictionary = Admission.plan_start(_mass_grave(_tieyi_route()))
	assert_true(heavy["ok"])
	if heavy["ok"]: assert_ne(opening["plan"]["request"]["content_hash"], heavy["request"]["content_hash"])


func test_qingzhu_retained_hantan_has_positive_active_phase_without_support_modifiers() -> void:
	var fixture: Dictionary = _route_selection(false)
	if fixture.is_empty(): return
	var world: Dictionary = fixture["world"]
	var chosen: Dictionary = fixture["selection"]
	chosen["main_mindlaw_id"] = "mindlaw.tiebushan"
	chosen["sub_mindlaw_id"] = ""
	chosen["meridian_node_ids"] = []
	assert_false(Timing.preview_action_phases(16, 1, 17, 14, 17)["ok"], "old v1 still refuses this collapse")
	world = _mass_grave(_apply(world, chosen))
	var before: String = StateHash.of(world)
	var preview: Dictionary = Admission.project_build(world)
	assert_true(preview["ok"], str(preview.get("diagnostic", "")))
	if not preview["ok"]: return
	var found := false
	for row: Dictionary in preview["preview_rows"]:
		if row["source_skill_id"] != "skill.palm.hantan_zhang": continue
		found = true
		assert_true(row["executable_at_source_speed"])
		assert_eq([row["phases"]["windup_ticks"], row["phases"]["active_ticks"], row["phases"]["recovery_ticks"]], [14, 1, 13])
	assert_true(found)
	assert_true(Admission.plan_start(world)["ok"])
	assert_eq(StateHash.of(world), before)


func test_genuine_source_support_executes_with_mapped_phases_and_untouched_startup_budget() -> void:
	for tieyi: bool in [true, false]:
		var route: Dictionary = _route_selection(tieyi)
		if route.is_empty(): return
		var fixture := _opening(_mass_grave(_apply(route["world"], route["selection"])))
		if fixture.is_empty(): return
		var state: Dictionary = _draft(fixture["opening"]["state"])
		if state.is_empty(): return
		var actor: Dictionary = state["actors"]["player"]
		var head: String = actor["deck_state"]["prepared"][0]
		assert_eq(actor["deck_state"]["skill_by_instance"][head], "rt.skill.huqishi")
		var charges_before: Dictionary = actor["passive_charges_by_reaction"].duplicate(true)
		var played: Dictionary = Step.step(state, [{"schema_version": 1, "battle_id": state["battle_id"],
			"delivery_tick": state["combat_tick"], "seq": int(actor["last_command_seq"]) + 1,
			"request_id": "v3_support", "actor_id": "player", "source": "manual", "kind": "play_prepared",
			"payload": {"card_instance_id": head, "target_id": "player"}}])
		assert_true(played["ok"], str(played.get("diagnostics", [])))
		if not played["ok"]: return
		state = played["state"]
		var preview: Dictionary = Admission.project_build(fixture["world"])
		var skill: RtSkillDef = preview["skills"]["rt.skill.huqishi"]
		var phases: Dictionary = Timing.preview_action_phases(skill.startup_ticks, skill.active_ticks,
			skill.recovery_ticks, 14, state["actors"]["player"]["stats"]["speed"], Timing.POSITIVE_SPEED_POLICY)
		assert_eq(state["actors"]["player"]["action_windup_ticks"], phases["windup_ticks"])
		assert_eq(state["actors"]["player"]["shield"], 0)
		var release_tick: int = int(state["actors"]["player"]["action_start_tick"]) + int(phases["windup_ticks"])
		while int(state["combat_tick"]) < release_tick:
			var advanced: Dictionary = Step.step(state, [])
			assert_true(advanced["ok"], str(advanced.get("diagnostics", [])))
			if not advanced["ok"]: return
			state = advanced["state"]
		var released: Dictionary = Step.step(state, [])
		assert_true(released["ok"], str(released.get("diagnostics", [])))
		if not released["ok"]: return
		assert_eq(released["state"]["actors"]["player"]["shield"], 14 if tieyi else 4)
		assert_eq(released["state"]["actors"]["player"]["passive_charges_by_reaction"], charges_before)
		var support_count := 0
		for event: Dictionary in released["events"]:
			if event.get("kind", "") == "support_effect_resolved" and event.get("actor_id", "") == "player": support_count += 1
		assert_eq(support_count, 1)


func test_one_card_short_deck_uses_actual_public_offer_and_draft_contract() -> void:
	var world := _rich()
	if world.is_empty(): return
	var chosen: Dictionary = Martial.selection(world[World.MARTIAL_BUILD_KEY], world[World.INVENTORY_KEY]["equipped"])
	chosen["cards"] = chosen["cards"].slice(0, 1)
	world = _mass_grave(_apply(world, chosen))
	var fixture := _opening(world)
	if fixture.is_empty(): return
	var opening: Dictionary = fixture["opening"]["state"]
	assert_eq(opening["ruleset"]["deck_size"], 64)
	assert_eq(opening["ruleset"]["draft_offer_size"], 5)
	assert_eq(opening["actors"]["player"]["deck_state"]["candidates"].size(), 1)
	var action := _draft(opening)
	assert_eq(action["phase"], "action")
	assert_eq(action["actors"]["player"]["deck_state"]["prepared"].size(), 1)
	var offered: Dictionary = DeckRules.open_round_draft_deltas(action, 600)
	assert_true(offered["ok"])
	var next: Dictionary = Core.apply(action, offered["deltas"])
	assert_eq(next["actors"]["player"]["deck_state"]["candidates"].size(), 1)
	assert_eq(DeckRules.instance_locations(next["actors"]["player"]["deck_state"])["ok"], true)


func test_frozen_source_rebuild_rejects_self_hashed_skill_deck_and_reaction_forgeries() -> void:
	var world := _mass_grave(_tieyi_route())
	var plan: Dictionary = Admission.plan_start(world)
	assert_true(plan["ok"], str(plan.get("diagnostic", "")))
	if not plan["ok"]: return
	for kind: String in ["skill", "deck", "reaction", "hash"]:
		var forged: Dictionary = plan["request"]["setup_snapshot"].duplicate(true)
		match kind:
			"skill": forged["resolved_skills"]["rt.skill.huqishi"]["support_profile"]["amount"] += 1
			"deck": forged["player_deck"]["cards"].reverse()
			"reaction": forged["scenario"]["units"][0]["passive_reactions"]["entries"][0]["charges_per_battle"] += 1
			"hash": forged["materialized_content_hash"] = Admission.BASE_CONTENT_HASH
		assert_false(StateHash.of(forged).is_empty(), "forgery has a legitimate structural self-hash")
		assert_false(Admission.content_for_setup(world, forged)["ok"], "independent source reconstruction rejects " + kind)
	var stale: Dictionary = plan["request"].duplicate(true)
	stale["source_world_hash"] = StateHash.of({"different": "world"})
	assert_false(Admission.build_opening(world, stale, "rt.battle.source_v3_stale", 2813)["ok"])


func test_materialized_source_rebuild_does_not_depend_on_allocated_rng_cursor() -> void:
	var world := _mass_grave(_rich())
	var plan: Dictionary = Admission.plan_start(world)
	assert_true(plan["ok"], str(plan.get("diagnostic", "")))
	if not plan["ok"]: return
	var rng: RngService = RngService.new(World.run_seed(world))
	rng.restore_cursors(World.decode_rng_cursors(world[World.RNG_CURSORS_KEY]))
	rng.stream("battle").next_int(0, 2147483647)
	var allocated := world.duplicate(true)
	allocated[World.RNG_CURSORS_KEY] = World.encode_rng_cursors(rng.snapshot_cursors())
	assert_true(World.is_valid(allocated))
	var rebuilt: Dictionary = Admission.content_for_setup(allocated, plan["request"]["setup_snapshot"])
	assert_true(rebuilt["ok"], str(rebuilt.get("diagnostic", "")))
	if rebuilt["ok"]: assert_eq(rebuilt["content"]["content_hash"], plan["request"]["content_hash"])


func test_owned_beishui_source_uses_one_quantization_and_current_hp_in_preview_and_opening() -> void:
	var world := _grant(_rich(), ["item.weapon.old_iron_sword"])
	if world.is_empty(): return
	var chosen: Dictionary = Martial.selection(world[World.MARTIAL_BUILD_KEY], world[World.INVENTORY_KEY]["equipped"])
	chosen["equipment_by_slot"]["main_hand"] = world[World.INVENTORY_KEY]["instances"].keys()[0]
	world = _apply(world, chosen)
	world["player"]["stats"]["hp"] = 95
	world = _mass_grave(world)
	var preview: Dictionary = Admission.project_build(world)
	assert_true(preview["ok"], str(preview.get("diagnostic", "")))
	if not preview["ok"]: return
	assert_eq(world["player"]["stats"]["attack"], 24, "persistent base stats were never augmented")
	assert_eq(preview["actor_profile"]["stats"]["attack"], 6, "32 source attack is quantized once")
	assert_eq(preview["actor_profile"]["source_low_hp_attack_profile"]["source_attack"], 32)
	assert_eq(preview["preview_rows"][0]["attack_term"], 8, "current missing HP adds12 source points before division")
	assert_eq(preview["preview_rows"][0]["damage_before_defense"], 24)
	var fixture := _opening(world)
	if fixture.is_empty(): return
	var actor: Dictionary = fixture["opening"]["state"]["actors"]["player"]
	assert_eq(actor["stats"]["hp_max"], 120)
	assert_eq(actor["stats"]["hp"], 95)
	assert_eq(actor["stats"]["attack"], 6)
	assert_eq(actor["source_low_hp_attack_profile"]["source_attack"], 32)


func test_owned_but_unmapped_gear_status_is_refused_instead_of_disappearing() -> void:
	var world := _grant(_rich(), ["item.accessory.beiming_pei"])
	if world.is_empty(): return
	var chosen: Dictionary = Martial.selection(world[World.MARTIAL_BUILD_KEY], world[World.INVENTORY_KEY]["equipped"])
	chosen["equipment_by_slot"]["accessory"] = world[World.INVENTORY_KEY]["instances"].keys()[0]
	world = _apply(world, chosen)
	if world.is_empty(): return
	var before: String = StateHash.of(world)
	var projected: Dictionary = Admission.project_build(world)
	assert_false(projected["ok"])
	assert_string_contains(projected["diagnostic"], "unmapped status")
	assert_eq(StateHash.of(world), before)


func test_exact_source_checkpoint_segment_replays_and_rejects_forged_future_state() -> void:
	var fixture := _opening(_mass_grave(_tieyi_route()))
	if fixture.is_empty(): return
	var state: Dictionary = fixture["opening"]["state"]
	var base: String = fixture["opening"]["checkpoint_payload"]
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	var commands: Array[Dictionary] = []
	for actor_id: String in state["draft_pending_actors"]:
		var actor: Dictionary = state["actors"][actor_id]
		commands.append({"schema_version": 1, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
			"seq": int(actor["last_command_seq"]) + 1, "request_id": "v3_replay_" + actor_id, "actor_id": actor_id,
			"source": "manual" if actor_id == "player" else "npc", "kind": "draft_commit",
			"payload": {"card_instance_ids": actor["deck_state"]["candidates"].slice(0, 1)}})
	var result: Dictionary = Step.step(state, commands)
	assert_true(result["ok"])
	if not result["ok"]: return
	transcript = Codec.append_step(transcript, state, commands, result)["transcript"]
	var next: Dictionary = Codec.capture_checkpoint(result["state"])
	assert_true(next["ok"])
	var proposed: String = Codec.encode_checkpoint(next["checkpoint"])
	var verified: Dictionary = Admission.verify_checkpoint_submission(fixture["world"],
		fixture["plan"]["request"]["setup_snapshot"], base, proposed, transcript)
	assert_true(verified["ok"], str(verified.get("diagnostic", "")))
	var forged: Dictionary = transcript.duplicate(true)
	forged["steps"][0]["state_hash"] = StateHash.of({"invented": "history"})
	assert_false(Admission.verify_checkpoint_submission(fixture["world"], fixture["plan"]["request"]["setup_snapshot"],
		base, proposed, forged)["ok"])


func test_old_inventory_sources_and_static_hashes_remain_independent() -> void:
	var old: Dictionary = World.new_game(43)
	old["player_tile"] = "tile.qinghe.mass_grave"
	var before: String = StateHash.of(old)
	assert_true(OldAdmission.plan_start(old)["ok"])
	assert_true(AdmissionV2.plan_start(old)["ok"])
	assert_false(Admission.plan_start(old)["ok"], "new source does not silently adopt or fabricate an inventory")
	for producer: Variant in [OldAdmission, AdmissionV2]:
		var content: Dictionary = Loader.load_directory(producer.CONTENT_DIRECTORY)
		assert_eq(content["content_hash"], producer.CONTENT_HASH)
	assert_eq(StateHash.of(old), before)
