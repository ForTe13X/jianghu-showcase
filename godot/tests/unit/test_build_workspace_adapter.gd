extends GutTest
## Actual adopted owner states and loaded source. Grants are labelled test inputs;
## this suite does not claim ordinary acquisition, disk CAS or native interaction.

const Adapter = preload("res://game/build/build_workspace_adapter.gd")
const DTO = preload("res://labs/skeleton_lab/presentation/build_workspace/build_workspace_dto.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const CatalogV2 = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const WorkspaceScene = preload("res://labs/skeleton_lab/presentation/build_workspace/build_workspace.tscn")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const Martial = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const MartialCatalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const Source = preload("res://game/battle/d01_world_encounter_source_admission_v3.gd")
const LedgerSource = preload("res://game/battle/escort_ledger_source_admission.gd")
const Room = preload("res://labs/skeleton_lab/locations/escort_ledger_geometry.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Traversal = preload("res://labs/combat_rt_lab/runtime/rt_traversal_rules.gd")
const Market = preload("res://labs/skeleton_lab/build/rich_market.gd")
const SESSION := "workspace:adapter:actual:1"
const HUQI := "skill.support.huqishi"
const BOOT := "item.rich.tieyi_feet"
const QUICK := "affix.qinghe.quick_stitching"
const THICK := "affix.qinghe.thick_lining"


func _rich() -> Dictionary:
	var plan := World.plan_upgrade_rich_build(World.new_game(43), Catalog.load())
	assert_true(plan["ok"], plan.get("diagnostic", ""))
	return plan.get("candidate_state", {})


func _grant(state: Dictionary, rows: Array) -> Dictionary:
	var catalog := Catalog.load()
	var plan := Ledger.plan_grant(state[World.INVENTORY_KEY], rows,
		{"kind": "test_fixture", "source_id": "test.workspace_adapter", "transaction_id": "synthetic_owned_source"},
		catalog["item_defs"], catalog["affix_defs"])
	assert_true(plan["ok"], plan.get("diagnostic", ""))
	if not plan["ok"]:
		return {}
	return Reducer.apply_with_dictionary_transitions(state, [], [{"target_path": "", "key": World.INVENTORY_KEY,
		"expected": state[World.INVENTORY_KEY], "value": plan["inventory_after"]}])


func _row(id: String, affix: String = "") -> Dictionary:
	return {"definition_id": id, "quantity": 1, "fixed_option_id": affix}


func _owned() -> Dictionary:
	return _grant(_rich(), [_row(BOOT, THICK), _row(BOOT, QUICK), _row("item.manual.huqishi"),
		_row("item.manual.shouxi_jue"), _row("item.manual.xingxi_jue"), _row("item.manual.xingqi_xiaotu"),
		_row("item.rich.basic_ring"), _row("item.rich.basic_talisman"), _row("item.consumable.qinghe_shaobing"),
		_row("item.consumable.jinchuang_yao"), _row("item.curio.zhenlei_fu")])


func _study(state: Dictionary, manual: String) -> Dictionary:
	var plan := World.plan_study_rich_manual(state, manual, Catalog.load(), MartialCatalog.load_catalog())
	assert_true(plan["ok"], plan.get("diagnostic", ""))
	return plan.get("candidate_state", {})


func _workspace(state: Dictionary) -> Dictionary:
	var result := Adapter.workspace(state, SESSION)
	assert_true(result["ok"], result.get("diagnostic", ""))
	assert_eq(DTO.validate(result["dto"]), "")
	return result


func _request(dto: Dictionary, selected: Dictionary = {}) -> Dictionary:
	return {"schema_version": 1, "session_id": dto["session_id"], "request_id": SESSION + ":ui:1", "draft_revision": 1,
		"base_binding": dto["base_binding"], "content_binding": dto["content_binding"], "profile_id": "",
		"selection": dto["applied_selection"].duplicate(true) if selected.is_empty() else selected.duplicate(true), "edit": null}


func _find(rows: Array, key: String, id: String) -> Dictionary:
	for row: Dictionary in rows:
		if row[key] == id:
			return row
	return {}


func _boot_id(state: Dictionary, affix: String) -> String:
	for id: String in state[World.INVENTORY_KEY]["instances"]:
		var instance: Dictionary = state[World.INVENTORY_KEY]["instances"][id]
		if instance["definition_id"] == BOOT and not instance["resolved_affixes"].is_empty() and instance["resolved_affixes"][0]["id"] == affix:
			return id
	return ""


func test_actual_source_projects_source_unit_stats_and_typed_context_without_mutation() -> void:
	var state := _rich()
	var before := StateHash.of(state)
	var result := _workspace(state)
	var source := Source.project_build(state)
	assert_true(source["ok"], source.get("diagnostic", ""))
	if not source["ok"]: return
	var rules: RtRulesetDef = source["ruleset"]
	assert_eq(result["timing_context"], {"policy": rules.action_speed_policy, "reference_speed": rules.action_speed_reference})
	assert_eq(result["timing_context"]["policy"], "source_ratio_cumulative_positive_v2")
	assert_eq(result["dto"]["content_binding"], StateHash.of({"source_pins": source["source_pins"], "timing_context": result["timing_context"]}))
	assert_eq(result["dto"]["base_binding"], before)
	assert_eq(result["dto"]["applied_selection"], source["selection"])
	assert_eq(result["dto"]["slot_rows"].size(), 16)
	assert_eq(_find(result["dto"]["actor"]["stat_rows"], "key", "attack")["value"], 24,
		"source units are not RT attack/divisor units")
	assert_ne(source["actor_profile"]["stats"]["attack"], 24)
	var hantan := _find(result["dto"]["technique_rows"], "technique_id", "skill.palm.hantan_zhang")
	assert_eq(_find(hantan["stat_rows"], "key", "source_tick_rate_hz")["value"], rules.tick_rate_hz)
	assert_eq(_find(hantan["stat_rows"], "key", "source_tick_rate_hz")["unit"], "刻/秒")
	assert_eq(_find(hantan["stat_rows"], "key", "authored_startup_ticks")["unit"], "刻")
	assert_eq(_find(hantan["stat_rows"], "key", "source_startup_ticks")["unit"], "刻")
	var delay := _find(hantan["effect_rows"], "effect_id", "skill.palm.hantan_zhang:effect:0")
	assert_eq(delay["label"], "行动迟滞")
	assert_string_contains(delay["description"], "60 刻")
	assert_string_contains(delay["description"], "3500/10000")
	assert_eq(delay["condition_label"], "命中且未被格挡")
	assert_false(delay["description"].contains("duration_ticks"), "raw rule payloads do not leak into product details")
	assert_eq(StateHash.of(state), before)
	var mutated: Dictionary = result["dto"].duplicate(true)
	mutated["actor"]["stat_rows"][0]["value"] = 999
	assert_eq(StateHash.of(state), before)
	assert_eq(Adapter.workspace(state, SESSION)["dto"], result["dto"], "DTO edits cannot become saved projection authority")


func test_actual_market_curio_projects_a_visible_native_icon_without_mutating_owned_facts() -> void:
	# Detached source acquisition, not a live Main/CAS or physical-input claim.
	var initial := World.new_hex_game(43)
	var initial_before := StateHash.of(initial)
	var catalogs := Adapter.load_catalogs(initial)
	var table_id := World.tile_loot_table_id(initial, String(initial["player_tile"]))
	var tables := World.load_loot_tables()
	assert_true(tables.has(table_id))
	if not tables.has(table_id): return
	var rng := RngService.new(World.run_seed(initial))
	rng.restore_cursors(World.decode_rng_cursors(initial[World.RNG_CURSORS_KEY]))
	var acquired := World.scavenge(initial, tables[table_id], rng, catalogs["gear"])
	assert_true(acquired.get("committed",false))
	if not acquired.get("committed",false): return
	var state: Dictionary = acquired["state"]
	var state_before := StateHash.of(state)
	var cursors_before: Dictionary = rng.snapshot_cursors().duplicate(true)
	var dto: Dictionary = _workspace(state)["dto"]
	var dto_before := StateHash.of(dto)
	var curio := _find(dto["instance_rows"], "definition_id", "item.curio.zhenlei_fu")
	assert_false(curio.is_empty())
	if curio.is_empty(): return
	var descriptor := Catalog.describe_item(catalogs["gear"]["item_defs"][curio["definition_id"]])
	assert_eq(curio["label"],descriptor["display_name"])
	assert_eq(curio["visual_key"],"gear.basic.talisman")
	assert_eq(state[World.INVENTORY_KEY]["instances"][curio["instance_id"]]["origin"]["kind"],"scavenge")
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640,360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var view := WorkspaceScene.instantiate() as BuildWorkspaceView
	view.configure(dto)
	var draft_before: Dictionary = view.get_draft_selection()
	var intents: Array = []
	for signal_name: String in ["preview_requested","profile_save_requested","profile_apply_requested","profile_delete_requested","learning_requested","meridian_unlock_requested"]:
		view.connect(signal_name,func(request: Dictionary) -> void: intents.append(request.duplicate(true)))
	viewport.add_child(view)
	for frame: int in 3: await get_tree().process_frame
	var identity: String = "instance:"+String(curio["instance_id"])
	var cell: Button
	for node: Node in view.find_children("*","Button",true,false):
		if node.get_meta("build_focus_key","") == identity: cell = node as Button; break
	assert_not_null(cell)
	if cell == null: return
	assert_true(cell.is_visible_in_tree())
	assert_eq(cell.size,Vector2(36,36))
	assert_not_null(cell.icon,"the actually acquired curio cannot be an invisible selectable cell")
	if cell.icon != null: assert_eq(cell.icon.get_size(),Vector2(32,32))
	assert_eq(cell.get_theme_constant("icon_max_width"),32)
	assert_eq(cell.texture_filter,CanvasItem.TEXTURE_FILTER_NEAREST)
	assert_string_contains(cell.tooltip_text,descriptor["display_name"])
	assert_string_contains(cell.tooltip_text,curio["distinguishing_label"])
	cell.grab_focus()
	assert_eq(view.focus_key(),identity,"shared charm art keeps the actual stable instance identity")
	assert_eq(view.get_draft_selection(),draft_before)
	assert_eq(StateHash.of(view.get("_projection")),dto_before)
	assert_eq(StateHash.of(dto),dto_before)
	assert_eq(StateHash.of(state),state_before)
	assert_eq(StateHash.of(initial),initial_before)
	assert_eq(rng.snapshot_cursors(),cursors_before)
	assert_eq(intents.size(),0,"projecting and focusing the curio cannot equip, learn or persist")


func test_two_same_name_boots_keep_actual_ids_variants_affixes_and_slot_compatibility() -> void:
	var state := _owned()
	var before := StateHash.of(state)
	var dto: Dictionary = _workspace(state)["dto"]
	var thick := _boot_id(state, THICK)
	var quick := _boot_id(state, QUICK)
	assert_ne(thick, "")
	assert_ne(quick, "")
	assert_ne(thick, quick)
	var left := _find(dto["instance_rows"], "instance_id", thick)
	var right := _find(dto["instance_rows"], "instance_id", quick)
	assert_eq(left["label"], right["label"])
	assert_ne(left["variant_label"], right["variant_label"])
	assert_ne(left["distinguishing_label"], right["distinguishing_label"])
	assert_eq(left["visual_key"], "gear.tieyi.feet")
	assert_eq(right["visual_key"], "gear.tieyi.feet", "shared art does not collapse instance identity")
	assert_eq(_find(dto["slot_rows"], "slot_id", "feet")["compatible_instance_ids"], [thick, quick])
	assert_true(_find(dto["slot_rows"], "slot_id", "head")["compatible_instance_ids"].is_empty())
	assert_eq(_find(dto["instance_rows"], "definition_id", "item.rich.basic_ring")["category_id"], "ring")
	assert_eq(_find(dto["instance_rows"], "definition_id", "item.rich.basic_talisman")["category_id"], "talisman")
	assert_false(_find(dto["instance_rows"], "definition_id", "item.curio.zhenlei_fu").is_empty())
	for stack: Dictionary in dto["stack_rows"]:
		assert_eq(stack["category_id"], "manual", "the existing 典籍 pane only receives manuals")
		assert_gt(stack["count"], 0)
	assert_true(_find(dto["stack_rows"], "definition_id", "item.consumable.qinghe_shaobing").is_empty())
	assert_true(_find(dto["stack_rows"], "definition_id", "item.consumable.jinchuang_yao").is_empty())
	var negative := _find(right["affix_rows"], "effect_id", QUICK + ":stat:defense")
	assert_eq(negative["description"], "-5")
	assert_eq(negative["support_status"], "supported", "actual negative modifier is implemented, not blanket unsupported")
	assert_eq(StateHash.of(state), before)


func test_preview_compares_actual_current_and_draft_stats_and_source_speed_phases() -> void:
	var state := _owned()
	var result := _workspace(state)
	var selected: Dictionary = result["dto"]["applied_selection"].duplicate(true)
	selected["equipment_by_slot"]["feet"] = _boot_id(state, QUICK)
	var before := StateHash.of(state)
	var request := _request(result["dto"], selected)
	var response := Adapter.preview(state, request, SESSION)
	assert_eq(DTO.validate(response, "Preview"), "")
	assert_eq(response["status"], "valid")
	assert_eq(response["resolved_selection"], selected)
	var speed := _find(response["stat_changes"], "key", "speed")
	assert_eq([speed["before"], speed["after"], speed["delta"]], [14, 15, 1])
	var defense := _find(response["stat_changes"], "key", "defense")
	assert_eq([defense["before"], defense["after"], defense["delta"]], [12, 8, -4])
	var technique := _find(response["technique_changes"], "technique_id", "skill.palm.hantan_zhang")
	var authored := _find(technique["stat_changes"], "key", "authored_startup_ticks")
	var timing := _find(technique["stat_changes"], "key", "source_startup_ticks")
	assert_eq([authored["before"], authored["after"]], [16, 16])
	assert_eq([timing["before"], timing["after"]], [16, 15])
	var source := Source.project_build(state, selected)
	var source_row := _find(source["preview_rows"], "source_skill_id", "skill.palm.hantan_zhang")
	assert_eq(timing["after"], source_row["phases"]["windup_ticks"])
	assert_eq(response["slot_changes"], [{"slot_id": "feet", "before_instance_id": "", "after_instance_id": _boot_id(state, QUICK), "occupied_by_instance_id": _boot_id(state, QUICK)}])
	assert_eq(StateHash.of(state), before)
	assert_eq(request["selection"], selected)


func test_add_remove_uses_domain_occurrences_and_missing_entitlement_cannot_preview() -> void:
	var state := _owned()
	var dto: Dictionary = _workspace(state)["dto"]
	var request := _request(dto)
	request["edit"] = {"kind": "add_card", "technique_id": HUQI, "target_option_id": "", "condition_option_ids": []}
	var denied := Adapter.preview(state, request, SESSION)
	assert_eq(denied["status"], "invalid", "manual presence is not study entitlement")
	state = _study(state, "item.manual.huqishi")
	dto = _workspace(state)["dto"]
	request = _request(dto)
	request["edit"] = {"kind": "add_card", "technique_id": HUQI, "target_option_id": "", "condition_option_ids": []}
	var before := StateHash.of(state)
	var domain := Martial.edit_selection(state[World.MARTIAL_BUILD_KEY], state[World.INVENTORY_KEY], request["selection"], request["edit"], MartialCatalog.load_catalog())
	var response := Adapter.preview(state, request, SESSION)
	assert_eq(response["status"], "valid")
	assert_eq(response["resolved_selection"], domain["selection"])
	assert_eq(response["resolved_selection"]["cards"][-1]["occurrence_id"], "card_0009")
	assert_eq(request["selection"]["cards"].size(), 8)
	request = _request(dto, response["resolved_selection"])
	request["edit"] = {"kind": "remove_card", "occurrence_id": "card_0009"}
	assert_eq(Adapter.preview(state, request, SESSION)["resolved_selection"], dto["applied_selection"])
	assert_eq(StateHash.of(state), before)


func test_manual_quotes_bind_actual_source_and_graph_root_never_enters_selection() -> void:
	var state := _owned()
	var result := _workspace(state)
	var graph: Dictionary = MartialCatalog.load_catalog()["meridian_graph"]
	var root := _find(result["dto"]["meridian"]["node_rows"], "node_id", graph["root_id"])
	assert_false(root["choice"]["enabled"])
	assert_true(root["unlock"]["enabled"])
	var quote: Dictionary = result["quotes"]["meridian"][graph["root_id"]]
	assert_eq(quote["manual_id"], "item.manual.xingqi_xiaotu")
	assert_eq(quote["recipe"], {"kind": "meridian_graph", "id": graph["id"]})
	assert_eq(quote["owned_count"], 1)
	assert_eq(quote["session_id"], SESSION)
	assert_eq(quote["base_binding"], result["dto"]["base_binding"])
	assert_eq(quote["content_binding"], result["dto"]["content_binding"])
	assert_eq(root["quote_binding"], quote["quote_binding"])
	assert_eq(quote["definition_hash"], Catalog.item_hash(Catalog.load()["item_defs"][quote["manual_id"]]))
	for node: Dictionary in graph["nodes"]:
		var row := _find(result["dto"]["meridian"]["node_rows"], "node_id", node["id"])
		assert_false(row["choice"]["enabled"])
		assert_false(row["unlock"]["enabled"])
		assert_false(result["quotes"]["meridian"].has(node["id"]))
	var selected: Dictionary = result["dto"]["applied_selection"].duplicate(true)
	selected["meridian_node_ids"] = [graph["root_id"]]
	assert_eq(Adapter.preview(state, _request(result["dto"], selected), SESSION)["status"], "invalid")
	state = _study(state, quote["manual_id"])
	result = _workspace(state)
	assert_eq(Inventory.count(state[World.INVENTORY_KEY], quote["manual_id"]), 1)
	assert_false(_find(result["dto"]["meridian"]["node_rows"], "node_id", graph["root_id"])["choice"]["enabled"])
	assert_false(_find(result["dto"]["meridian"]["node_rows"], "node_id", graph["root_id"])["unlock"]["enabled"])
	assert_true(_find(result["dto"]["meridian"]["node_rows"], "node_id", graph["nodes"][0]["id"])["choice"]["enabled"])


func test_new_manual_detail_shows_actual_purpose_cost_and_consumption_before_learning() -> void:
	# The pre-study detail is rendered from actual V2 adapter output. This
	# labelled unit grant is not evidence of room discovery or live input.
	var actual := _rich()
	var catalog := CatalogV2.load_v2()
	var grant := Ledger.plan_grant(actual[World.INVENTORY_KEY], [_row(CatalogV2.MANUAL_ID)],
		{"kind": "test_fixture", "source_id": "test.workspace_adapter", "transaction_id": "manual_detail_before_study"},
		catalog["item_defs"], catalog["affix_defs"])
	assert_true(grant.get("ok", false), str(grant.get("diagnostic")))
	if not grant.get("ok", false): return
	var transitions: Array[Dictionary] = [{"target_path": "", "key": World.INVENTORY_KEY,
		"expected": actual[World.INVENTORY_KEY], "value": grant["inventory_after"]}]
	actual = Reducer.apply_with_dictionary_transitions(actual, [], transitions)
	var shown := _workspace(actual)
	var manual := _find(shown["dto"]["stack_rows"], "definition_id", CatalogV2.MANUAL_ID)
	var technique := _find(shown["dto"]["technique_rows"], "technique_id", CatalogV2.SKILL_ID)
	assert_false(manual.is_empty())
	assert_false(technique.is_empty())
	if manual.is_empty() or technique.is_empty(): return
	var before_detail := StateHash.of(actual)
	var dto_before := StateHash.of(shown["dto"])
	var view: Control = WorkspaceScene.instantiate()
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(viewport)
	var host := Control.new()
	viewport.add_child(host)
	host.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	view.call("configure", shown["dto"])
	host.add_child(view)
	await get_tree().process_frame
	view.call("_stack_detail", manual)
	var detail: VBoxContainer = view.get("_detail_content") as VBoxContainer
	var text: String = (detail.get_child(0) as Label).text
	var profile := MartialCatalog.lightness_profile(MartialCatalog.load_v2(), CatalogV2.SKILL_ID)
	assert_string_contains(text, "内息消耗 "+str(profile["qi_cost"]))
	assert_string_contains(text, _find(technique["effect_rows"], "effect_id", CatalogV2.SKILL_ID+":authored_link")["description"])
	assert_string_contains(text, _find(technique["requirement_rows"], "key", CatalogV2.MANUAL_ID)["detail"])
	assert_string_contains(text, "加入有序牌组并应用")
	assert_eq(Inventory.count(actual[World.INVENTORY_KEY], CatalogV2.MANUAL_ID), 1)
	assert_false(actual[World.INVENTORY_KEY]["learned_skills"].has(CatalogV2.SKILL_ID))
	assert_eq(StateHash.of(actual), before_detail, "opening the detail cannot study, consume, apply or change RNG")
	assert_eq(StateHash.of(shown["dto"]), dto_before)
	viewport.queue_free()
	await get_tree().process_frame


func test_owned_lightness_with_real_slow_gear_displays_actual_unscaled_traversal_deadlines() -> void:
	# Explicit unit ownership grant, not ordinary room acquisition. The actual
	# owned build supplies speed13; factory placement at the authored link only
	# exercises the public traversal query, not travel/input/settlement proof.
	var catalog := CatalogV2.load_v2()
	var martial := MartialCatalog.load_v2()
	var state := _rich()
	var grant := Ledger.plan_grant(state[World.INVENTORY_KEY], [_row(CatalogV2.MANUAL_ID), _row("item.weapon.old_iron_sword")],
		{"kind": "test_fixture", "source_id": "test.workspace_adapter", "transaction_id": "slow_gear_traversal_preview"},
		catalog["item_defs"], catalog["affix_defs"])
	assert_true(grant.get("ok", false), str(grant.get("diagnostic")))
	if not grant.get("ok", false): return
	state = Reducer.apply_with_dictionary_transitions(state, [], [{"target_path": "", "key": World.INVENTORY_KEY,
		"expected": state[World.INVENTORY_KEY], "value": grant["inventory_after"]}])
	var studied := World.plan_study_rich_manual(state, CatalogV2.MANUAL_ID, catalog, martial)
	assert_true(studied.get("ok", false), str(studied.get("diagnostic")))
	if not studied.get("ok", false): return
	state = studied["candidate_state"]
	var sword := ""
	for instance_id: String in state[World.INVENTORY_KEY]["instances"]:
		if state[World.INVENTORY_KEY]["instances"][instance_id]["definition_id"] == "item.weapon.old_iron_sword": sword = instance_id
	assert_ne(sword, "")
	if sword.is_empty(): return
	var before_apply := _workspace(state)
	var chosen: Dictionary = before_apply["dto"]["applied_selection"].duplicate(true)
	chosen["equipment_by_slot"]["main_hand"] = sword
	var edited := Martial.edit_selection(state[World.MARTIAL_BUILD_KEY], state[World.INVENTORY_KEY], chosen,
		{"kind": "add_card", "technique_id": CatalogV2.SKILL_ID, "target_option_id": "", "condition_option_ids": []}, martial)
	assert_true(edited.get("ok", false), str(edited.get("diagnostic")))
	if not edited.get("ok", false): return
	var applied := World.plan_apply_rich_build(state, edited["selection"], "", catalog, martial, before_apply["timing_context"])
	assert_true(applied.get("ok", false), str(applied.get("diagnostic")))
	if not applied.get("ok", false): return
	state = applied["candidate_state"]
	var before := StateHash.of(state)
	var source := LedgerSource.project_build(state)
	assert_true(source.get("ok", false), str(source.get("diagnostic")))
	if not source.get("ok", false): return
	assert_eq(source["actor_profile"]["stats"]["speed"], 13, "actual old iron sword lowers effective source speed")
	var shown: Dictionary = _workspace(state)["dto"]
	var technique := _find(shown["technique_rows"], "technique_id", CatalogV2.SKILL_ID)
	var source_row := _find(source["preview_rows"], "source_skill_id", CatalogV2.SKILL_ID)
	assert_false(technique.is_empty())
	assert_eq(source_row["timing_context"], "authored_traversal_phases")
	if technique.is_empty(): return
	var loaded: Variant = ContentLoader.load_directory(LedgerSource.CONTENT_DIRECTORY)
	assert_true(loaded is Dictionary)
	if not loaded is Dictionary: return
	var content: Dictionary = loaded.duplicate(true)
	content["decks"][source["deck"].id] = source["deck"]
	for skill_id: String in source["skills"]: content["skills"][skill_id] = source["skills"][skill_id]
	var scenario: Dictionary = content["scenarios"][LedgerSource.SCENARIO_ID].to_dict()
	for unit: Dictionary in scenario["units"]:
		if unit["unit_id"] != "player": continue
		unit["cell"] = Room.definition()["lightness_links"][0]["from"].duplicate()
		unit["deck_id"] = source["deck"].id
		for key: String in source["actor_profile"]:
			var value: Variant = source["actor_profile"][key]
			unit[key] = value.duplicate(true) if value is Dictionary or value is Array else value
		unit["lightness_tags"] = ["zhuifeng"]
	var parsed := RtScenarioDef.from_dict(scenario, content["rulesets"], content["decks"])
	assert_not_null(parsed)
	if parsed == null: return
	content["scenarios"][LedgerSource.SCENARIO_ID] = parsed
	content["content_hash"] = LedgerSource.materialized_content_hash(content)
	var initial: Variant = BattleFactory.begin(content, LedgerSource.SCENARIO_ID, "rt.battle.workspace_traversal_preview", 2813)
	assert_true(initial is Dictionary)
	if not initial is Dictionary: return
	var rt_state: Dictionary = initial
	var rt_before := StateHash.of(rt_state)
	var preview := Traversal.preview_start(rt_state, "player", source["skills"]["rt.skill.escort_zhuifeng_v1"], Room.LINK_ID)
	assert_true(preview.get("ok", false), str(preview.get("diagnostic")))
	if not preview.get("ok", false): return
	var actual: Array[int] = [int(preview["takeoff_tick"]) - int(rt_state["combat_tick"]),
		int(preview["landing_tick"]) - int(preview["takeoff_tick"]),
		int(preview["recovery_end_tick"]) - int(preview["landing_tick"])]
	assert_eq(actual, [12, 18, 12], "public traversal uses authored phases despite effective speed13")
	for index: int in range(3):
		var suffix: String = ["startup_ticks", "active_ticks", "recovery_ticks"][index]
		var display := _find(technique["stat_rows"], "key", "source_" + suffix)
		assert_eq(display["value"], actual[index], "displayed phase must match actual traversal deadline")
		assert_string_contains(display["label"], "不按速度缩放")
		assert_string_contains(_find(technique["stat_rows"], "key", "authored_" + suffix)["label"], "固定刻数")
	assert_eq(StateHash.of(rt_state), rt_before, "public preview cannot execute the movement")
	assert_eq(StateHash.of(state), before, "preview cannot change ownership, build or world RNG")


func test_source_support_effects_and_independent_reaction_budgets_are_visible() -> void:
	var state := _grant(_owned(), [_row("item.rich.tieyi_head"), _row("item.rich.tieyi_wrist"), _row("item.rich.tieyi_belt")])
	state = _study(_study(state, "item.manual.huqishi"), "item.manual.shouxi_jue")
	var result := _workspace(state)
	var selected: Dictionary = result["dto"]["applied_selection"].duplicate(true)
	selected["sub_mindlaw_id"] = "mindlaw.qinghe.shouxi"
	for id: String in state[World.INVENTORY_KEY]["instances"]:
		var definition: String = state[World.INVENTORY_KEY]["instances"][id]["definition_id"]
		if definition in ["item.rich.tieyi_head", "item.rich.tieyi_wrist", "item.rich.tieyi_belt"]:
			selected["equipment_by_slot"][definition.trim_prefix("item.rich.tieyi_")] = id
	selected["equipment_by_slot"]["feet"] = _boot_id(state, THICK)
	var response := Adapter.preview(state, _request(result["dto"], selected), SESSION)
	assert_eq(response["status"], "valid")
	assert_eq(DTO.validate(response, "Preview"), "")
	var source := Source.project_build(state, selected)
	assert_eq(response["budget_rows"].size(), source["projection"]["passive_reactions"]["entries"].size())
	assert_gte(response["budget_rows"].size(), 2)
	for reaction: Dictionary in source["projection"]["passive_reactions"]["entries"]:
		var effect := _find(response["effect_sources"], "effect_id", reaction["reaction_id"])
		assert_string_contains(effect["budget_label"], reaction["reaction_id"])
		assert_string_contains(effect["budget_label"], str(reaction["charges_per_battle"]))
		assert_eq(effect["support_status"], "supported")
	var set_id: String = Catalog.describe_item(Catalog.load()["item_defs"][BOOT])["set_id"]
	assert_eq(_find(response["set_threshold_changes"], "set_id", set_id)["after_parts"], 4)
	var huqi := _find(response["technique_changes"], "technique_id", HUQI)
	assert_eq(_find(huqi["stat_changes"], "key", "shield_amount")["after"], source["projection"]["support_profiles"][HUQI]["shield_amount"])
	assert_true(not huqi["effect_sources"].is_empty())
	var law := _find(result["dto"]["mindlaw_rows"], "mindlaw_id", "mindlaw.tiebushan")
	assert_eq(law["budget_rows"].size(), 2, "primary and secondary recipes remain separate source budgets")


func test_save_returns_allocated_profile_deck_and_named_apply_uses_that_selection() -> void:
	var state := _owned()
	var result := _workspace(state)
	var chosen: Dictionary = result["dto"]["applied_selection"].duplicate(true)
	chosen["equipment_by_slot"]["feet"] = _boot_id(state, QUICK)
	var saved := World.plan_save_rich_profile(state, chosen, "行气试装", "", Catalog.load(), MartialCatalog.load_catalog(), result["timing_context"])
	assert_true(saved["ok"], saved.get("diagnostic", ""))
	if not saved["ok"]: return
	var candidate: Dictionary = saved["candidate_state"]
	var id: String = saved["receipt"]["profile_id"]
	var returned := _workspace(candidate)
	var profile := _find(returned["dto"]["profile_rows"], "profile_id", id)
	assert_eq(profile["selection"], candidate[World.MARTIAL_BUILD_KEY]["profiles"][id]["selection"])
	assert_eq(profile["deck_id"], "rt.deck.player.p0000000000000000001")
	assert_ne(profile["deck_id"], chosen["deck_id"])
	assert_eq(returned["dto"]["applied_selection"], result["dto"]["applied_selection"], "Save does not apply")
	assert_false(profile["is_applied"])
	var commit := {"schema_version": 1, "session_id": SESSION, "request_id": SESSION + ":ui:1", "draft_revision": 1,
		"status": "committed", "diagnostic": "", "receipt_id": "local:receipt:1", "profile_id": id, "projection": returned["dto"]}
	assert_eq(DTO.validate(commit, "Commit"), "", "Main constructs Commit from the actual plan receipt and returned workspace")
	assert_false(World.plan_apply_rich_build(candidate, chosen, id, Catalog.load(), MartialCatalog.load_catalog(), returned["timing_context"])["ok"], "pre-Save deck identity is not the named profile deck")
	var request := _request(returned["dto"], profile["selection"])
	request["profile_id"] = id
	assert_true(Adapter.preview(candidate, request, SESSION)["apply"]["enabled"])
	var applied := World.plan_apply_rich_build(candidate, profile["selection"], id, Catalog.load(), MartialCatalog.load_catalog(), returned["timing_context"])
	assert_true(applied["ok"], applied.get("diagnostic", ""))
	if not applied["ok"]: return
	var after: Dictionary = applied["candidate_state"]
	var actual := _workspace(after)
	assert_eq(actual["dto"]["applied_profile_id"], id)
	assert_true(actual["dto"]["applied_matches_saved"])
	assert_eq(actual["dto"]["applied_selection"], profile["selection"])
	assert_eq(after["player"]["stats"], state["player"]["stats"], "effective gear stats are never baked into base")
	assert_eq(after[World.RNG_CURSORS_KEY], state[World.RNG_CURSORS_KEY])
	assert_eq(Inventory.count(after[World.INVENTORY_KEY], BOOT), 2)


func test_saved_profile_referencing_a_sold_instance_has_actual_disabled_reason() -> void:
	var state := _owned()
	var result := _workspace(state)
	var chosen: Dictionary = result["dto"]["applied_selection"].duplicate(true)
	var boot := _boot_id(state, QUICK)
	chosen["equipment_by_slot"]["feet"] = boot
	var saved := World.plan_save_rich_profile(state, chosen, "待试靴", "", Catalog.load(), MartialCatalog.load_catalog(), result["timing_context"])
	assert_true(saved["ok"])
	if not saved["ok"]: return
	state = saved["candidate_state"]
	var sold := Market.plan_sell_v2(state, {"kind": "instance", "instance_id": boot}, Catalog.load())
	assert_true(sold["ok"], sold.get("diagnostic", ""))
	if not sold["ok"]: return
	state = sold["candidate_state"]
	var dto: Dictionary = _workspace(state)["dto"]
	var profile := _find(dto["profile_rows"], "profile_id", saved["receipt"]["profile_id"])
	assert_false(profile["validity"]["enabled"])
	assert_string_contains(profile["validity"]["reason"], boot)
	assert_true(_find(dto["instance_rows"], "instance_id", boot).is_empty())


func test_closed_intent_headers_and_edits_reject_ui_authority_and_wrong_numeric_types() -> void:
	var dto: Dictionary = _workspace(_owned())["dto"]
	var preview := _request(dto)
	for key: String in ["stats", "price", "timing_context", "projection", "candidate_state", "seed"]:
		var forged := preview.duplicate(true)
		forged[key] = {}
		assert_ne(Adapter.validate_intent(forged, "preview"), "", key)
	for pair: Array in [["draft_revision", 1.0], ["schema_version", true], ["session_id", ""], ["request_id", 4]]:
		var bad := preview.duplicate(true)
		bad[pair[0]] = pair[1]
		assert_ne(Adapter.validate_intent(bad, "preview"), "")
	var forged := preview.duplicate(true)
	forged["edit"] = {"kind": "add_card", "technique_id": HUQI, "target_option_id": "", "condition_option_ids": [], "occurrence_id": "card_0009"}
	assert_ne(Adapter.validate_intent(forged, "preview"), "", "UI cannot allocate occurrence")
	for kind: String in ["save", "apply", "delete", "learn", "unlock"]:
		var intent := preview.duplicate(true)
		intent.erase("edit")
		if kind == "save": intent["name"] = "新方案"
		elif kind == "delete": intent.erase("selection")
		elif kind in ["learn", "unlock"]:
			intent.erase("selection")
			intent.erase("profile_id")
			intent["source_action_id" if kind == "learn" else "node_id"] = "study:manual" if kind == "learn" else "meridian.qinghe.rumen"
			intent["quote_binding"] = "actual:quote"
		assert_eq(Adapter.validate_intent(intent, kind), "", kind)
		intent["learned"] = true
		assert_ne(Adapter.validate_intent(intent, kind), "", kind)


func test_stale_base_content_session_and_bad_selection_never_return_valid_preview() -> void:
	var state := _owned()
	var result := _workspace(state)
	var before := StateHash.of(state)
	var request := _request(result["dto"])
	for key: String in ["session_id", "base_binding", "content_binding"]:
		var stale := request.duplicate(true)
		stale[key] = "forged:old"
		var response := Adapter.preview(state, stale, SESSION)
		assert_eq(response["status"], "stale", key)
		assert_eq(DTO.validate(response, "Preview"), "")
	var changed := state.duplicate(true)
	changed[World.COIN_KEY] += 1
	assert_true(World.is_valid(changed))
	assert_eq(Adapter.preview(changed, request, SESSION)["status"], "stale")
	var invalid := request.duplicate(true)
	invalid["selection"]["equipment_by_slot"]["feet"] = "equip.player.i0000000000000000999"
	assert_eq(Adapter.preview(state, invalid, SESSION)["status"], "invalid")
	invalid = request.duplicate(true)
	invalid["session_id"] = "x".repeat(4097)
	var response := Adapter.preview(state, invalid, SESSION)
	assert_eq(response["status"], "invalid")
	assert_eq(DTO.validate(response, "Preview"), "", "even malformed input returns the closed response grammar")
	for field: String in ["deck_id", "target_option_id"]:
		invalid = request.duplicate(true)
		if field == "deck_id": invalid["selection"][field] = "x".repeat(4097)
		else: invalid["selection"]["cards"][0][field] = "x".repeat(4097)
		assert_ne(Adapter.validate_intent(invalid, "preview"), "")
		response = Adapter.preview(state, invalid, SESSION)
		assert_eq(response["status"], "invalid")
		assert_eq(DTO.validate(response, "Preview"), "", "oversized selection strings cannot escape in a rejected response")
	assert_eq(StateHash.of(state), before)


func test_legacy_pending_terminal_and_unmapped_preset_show_reasons_without_baseline_substitution() -> void:
	var legacy := World.new_game(43)
	var before := StateHash.of(legacy)
	var result := Adapter.workspace(legacy, SESSION)
	assert_false(result["ok"])
	assert_eq(DTO.validate(result["dto"]), "")
	assert_eq(result["dto"]["mode"], "legacy_read_only")
	assert_eq(result["dto"]["applied_selection"]["deck_id"], "")
	assert_true(result["dto"]["applied_selection"]["cards"].is_empty())
	assert_ne(result["dto"]["actions"]["save_profile"]["reason"], "")
	assert_eq(StateHash.of(legacy), before)
	var envelope: Variant = SaveManager.read_envelope("res://data/saves/fixtures/save_v13_rich_build_pre_adoption_pending_active4.json")
	var pending: Dictionary = envelope["state"]
	assert_true(World.is_valid(pending))
	assert_false(pending[World.ACTIVE_BATTLE_KEY].is_empty())
	result = Adapter.workspace(pending, SESSION)
	assert_eq(result["dto"]["mode"], "pending_read_only")
	assert_false(result["dto"]["actions"]["apply_selection"]["enabled"])
	assert_ne(result["diagnostic"], "")
	var state := _rich()
	state[World.SATIETY_KEY] = 0
	assert_true(World.is_valid(state))
	result = _workspace(state)
	assert_eq(result["dto"]["mode"], "terminal_read_only")
	assert_false(result["dto"]["actions"]["apply_selection"]["enabled"])
	assert_ne(result["diagnostic"], "")
	state = _rich()
	state["player"]["loadout_id"] = "npc.qinghe.chen_yu.control"
	assert_true(World.is_valid(state))
	result = Adapter.workspace(state, SESSION)
	assert_false(result["ok"])
	assert_eq(result["dto"]["mode"], "unavailable")
	assert_eq(result["dto"]["applied_selection"]["deck_id"], "")
	assert_string_contains(result["diagnostic"], "preset")
