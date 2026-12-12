extends GutTest
## B01 AC-09: the world-build preflight explains failure and cannot fall back to demo cards.

const VIEW_SCENE := preload("res://game/battle/world_sparring_preflight_view.tscn")
const PreflightService := preload("res://game/battle/world_sparring_preflight_service.gd")

var _legacy_libs: Dictionary
var _item_defs: Dictionary


func before_all() -> void:
	_legacy_libs = BattleAssembler.load_libs()
	_item_defs = SkeletonGameState.load_item_defs()


func test_real_starting_build_shows_blockers_and_keeps_entry_disabled() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(state, _item_defs)
	assert_not_null(source_setup, "the preflight must inspect Main's assembled source duel")
	if source_setup == null:
		return
	var inspection := PreflightService.inspect_duel(state, source_setup,
		_legacy_libs, _item_defs)
	var view := _make_view()
	await get_tree().process_frame
	view.call("present_inspection", inspection, true)
	await get_tree().process_frame

	var start_button := view.get_node("Center/Panel/Content/Actions/StartButton") as Button
	var blocker_list := view.get_node("Center/Panel/Content/BlockerScroll/BlockerList") as VBoxContainer
	var build_label := view.get_node("Center/Panel/Content/BuildLabel") as Label
	var resource_label := view.get_node("Center/Panel/Content/ResourceLabel") as Label
	var opponent_label := view.get_node("Center/Panel/Content/OpponentLabel") as Label
	var state_label := view.get_node("Center/Panel/Content/StateLabel") as Label
	var notice_label := view.get_node("Center/Panel/Content/NoticeLabel") as Label
	var deck_label := view.get_node("Center/Panel/Content/DeckLabel") as Label
	assert_false(inspection["ok"], "an unmapped world build must remain blocked")
	assert_true(start_button.disabled, "the host cannot override an incomplete mapping")
	assert_eq(build_label.text, "当前构筑：npc.qinghe.chen_yu",
		"when the source build has no display name, the UI shows its canonical ID only once")
	assert_eq(blocker_list.get_child_count(), inspection["reasons"].size(),
		"the preflight must display every mapper blocker")
	assert_true(resource_label.text.contains("气血 120/120"),
		"the preflight displays current world resources from the detached mapping")
	assert_true(opponent_label.text.contains("校场对手"))
	assert_true(opponent_label.text.contains("气血 135"),
		"the preflight identifies the authored rival and its source HP")
	assert_true(state_label.text.contains("已拒绝"))
	assert_true(notice_label.text.contains("不换演示牌"))
	assert_true(notice_label.text.contains("离线候选牌组"))
	assert_true(notice_label.text.contains("你 8 张/对手 4 张"),
		"the view explains both source-matched candidate deck sizes")
	assert_true(notice_label.text.contains("未纳入正式内容"),
		"experiment-only decks must not be presented as production mappings")
	assert_true(deck_label.text.contains("横扫千军 ×2"))
	assert_true(deck_label.text.contains("寒潭掌 ×2"))
	assert_true(deck_label.text.contains("柳叶飞刀 ×2"))
	assert_true(deck_label.text.contains("破风刀 ×2"))
	assert_true(deck_label.text.contains("朴刀劈砍 ×2"))
	assert_true(deck_label.text.contains("对手："),
		"the breakdown names both sides while preserving the candidate-only warning")
	var rendered := _blocker_text(blocker_list)
	assert_true(rendered.contains("寒潭掌"), "the unsupported source skill should be named in the UI")
	assert_true(rendered.contains("牌组与来源槽位匹配，但只有离线候选"),
		"a validated source deck should be described as a candidate, not as missing")
	assert_false(rendered.contains("该构筑尚无来源对应的实时牌组"),
		"a validated source deck must not be mislabeled as unmapped")
	var accuracy_preview: Dictionary = inspection["setup_preview"]["rt_skill_accuracy_preview"]
	assert_true(accuracy_preview.has("skill.palm.hantan_zhang"),
		"the preflight retains the source skill's mapped hit policy")
	assert_eq(accuracy_preview["skill.palm.hantan_zhang"]["policy"], "legacy_skill_evasion_v1")
	assert_false(rendered.contains("身法影响出手先后，实时节奏规则尚未映射"),
		"the selected source speed ratio removes speed from the current blocker list")
	assert_false(rendered.contains("rt.skill.causeway"), "the UI must not suggest demo cards")
	assert_false(rendered.contains("loader_smoke"), "the UI must not suggest smoke-test cards")


func test_missing_skill_is_explained_and_no_start_intent_is_emitted() -> void:
	var inspection := {"ok": false, "mapping_version": WorldSparringMapper.MAPPING_VERSION,
		"setup_hash": "", "setup_preview": {}, "reasons": [{
			"code": "missing_world_skill", "source_id": "skill.fist.unknown",
			"detail": "missing SkillDef"}]}
	var view := _make_view()
	await get_tree().process_frame
	view.call("present_inspection", inspection, true)
	watch_signals(view)
	var start_button := view.get_node("Center/Panel/Content/Actions/StartButton") as Button
	start_button.pressed.emit()
	assert_true(start_button.disabled)
	assert_signal_not_emitted(view, "start_requested")
	assert_true(_blocker_text(view.get_node("Center/Panel/Content/BlockerScroll/BlockerList") as VBoxContainer)
		.contains("武学定义缺失，不能替换为演示牌"))
	assert_true((view.get_node("Center/Panel/Content/NoticeLabel") as Label).text
		.contains("离线候选牌组未完成来源匹配"))
	assert_eq((view.get_node("Center/Panel/Content/DeckLabel") as Label).text,
		"候选牌组来源构成不可用。",
		"the view does not invent source names when candidate mapping is incomplete")


func test_missing_authored_rival_skill_stays_closed_through_real_preflight() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(state, _item_defs)
	assert_not_null(source_setup)
	if source_setup == null:
		return
	var state_hash := StateHash.of(state)
	var setup_hash := StateHash.of(source_setup.to_dict())
	var libs := _legacy_libs.duplicate()
	libs["skills"] = (_legacy_libs["skills"] as Dictionary).duplicate()
	libs["skills"].erase("skill.blade.pudao_kan")
	var inspection := PreflightService.inspect_duel(state, source_setup, libs, _item_defs)
	assert_false(inspection["ok"], "a missing rival source SkillDef cannot authorize entry")
	var missing_rival_skill := false
	for reason: Dictionary in inspection["reasons"]:
		if String(reason.get("code", "")) == "missing_world_skill" \
				and String(reason.get("source_id", "")) == "skill.blade.pudao_kan":
			missing_rival_skill = true
	assert_true(missing_rival_skill, "the real preflight names the missing authored rival skill")
	var view := _make_view()
	await get_tree().process_frame
	view.call("present_inspection", inspection, true)
	watch_signals(view)
	var start_button := view.get_node("Center/Panel/Content/Actions/StartButton") as Button
	var blockers := view.get_node("Center/Panel/Content/BlockerScroll/BlockerList") as VBoxContainer
	var notice := view.get_node("Center/Panel/Content/NoticeLabel") as Label
	var deck_label := view.get_node("Center/Panel/Content/DeckLabel") as Label
	start_button.pressed.emit()
	assert_true(start_button.disabled)
	assert_signal_not_emitted(view, "start_requested")
	assert_true(_blocker_text(blockers).contains("skill.blade.pudao_kan：武学定义缺失"))
	assert_true(notice.text.contains("离线候选牌组未完成来源匹配"),
		"a partial rival source cannot be presented as a matched candidate deck")
	assert_eq(deck_label.text, "候选牌组来源构成不可用。")
	assert_false(_blocker_text(blockers).contains("rt.skill.causeway"))
	assert_eq(StateHash.of(state), state_hash, "preflight must not mutate the world state")
	assert_eq(StateHash.of(source_setup.to_dict()), setup_hash,
		"preflight must not mutate the authored source encounter")


func test_a_complete_inspection_stays_closed_until_the_host_installs_b02_route() -> void:
	var inspection := {"ok": true, "mapping_version": WorldSparringMapper.MAPPING_VERSION,
		"setup_hash": "f".repeat(64), "setup_preview": {"world_identity": {
			"selected_loadout_id": "npc.qinghe.chen_yu"}, "world_loadout": {
			"display_name": "陈羽"}}, "reasons": []}
	var view := _make_view()
	await get_tree().process_frame
	view.call("present_inspection", inspection, false)
	var start_button := view.get_node("Center/Panel/Content/Actions/StartButton") as Button
	var state_label := view.get_node("Center/Panel/Content/StateLabel") as Label
	assert_true(start_button.disabled,
		"B01 mapping completion alone must not substitute for the B02 entry/settlement route")
	assert_true(state_label.text.contains("入口尚未接通"))


func _make_view() -> Control:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child_autofree(viewport)
	var view: Control = VIEW_SCENE.instantiate() as Control
	viewport.add_child(view)
	return view


func _blocker_text(container: VBoxContainer) -> String:
	var lines: Array[String] = []
	for child in container.get_children():
		if child is Label:
			lines.append((child as Label).text)
	return "\n".join(lines)
