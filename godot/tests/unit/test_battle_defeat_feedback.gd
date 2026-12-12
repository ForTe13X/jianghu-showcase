extends GutTest

## R10-13 product-scene contract: the fixed loss panel is a projection of the
## exact report already being played. It reports observations, never causes or
## recommendations, and refuses any DTO shape outside the accepted facade.

const BATTLE_SCENE := preload("res://labs/skeleton_lab/screens/battle_screen.tscn")
const RUNNER := preload("res://labs/skeleton_lab/shot_runner.gd")
const VIEW_SIZE := Vector2i(640, 360)

const GOLDEN := {
	CbtDefeatAnalysis.CODE_ESCAPE_BLOCKED_IMMOBILIZED:
		"本场记录：我方撤离行因被缠住而未执行。",
	CbtDefeatAnalysis.CODE_PLAYER_TOOK_REFLECT_DAMAGE:
		"本场记录：敌方反弹伤害落在我方。",
	CbtDefeatAnalysis.CODE_ESCAPE_ROUTE_BLOCKED:
		"本场记录：我方撤离行因当时无撤离路线而未执行。",
	CbtDefeatAnalysis.CODE_PLAYER_ACTION_SKIPPED_STUNNED:
		"本场记录：我方有行动因眩晕而跳过。",
	CbtDefeatAnalysis.CODE_ENEMY_DAMAGE_IMMUNE:
		"本场记录：我方攻击曾被敌方免疫。",
	CbtDefeatAnalysis.CODE_ENEMY_SHIELD_ABSORBED_DAMAGE:
		"本场记录：敌方护盾曾吸收我方伤害。",
	CbtDefeatAnalysis.CODE_PLAYER_SKILL_BLOCKED_INSUFFICIENT_QI:
		"本场记录：我方招式曾因内力不足而未放。",
	CbtDefeatAnalysis.CODE_PLAYER_SKILL_BLOCKED_COOLDOWN:
		"本场记录：我方招式曾因冷却中而未放。",
	CbtDefeatAnalysis.CODE_PLAYER_ATTACK_MISSED:
		"本场记录：我方攻击曾未命中。",
}


func _unit(unit_id: String, side: String) -> Dictionary:
	return {"id": unit_id, "side": side, "character_id": "character.%s" % unit_id}


func _setup() -> EncounterSetup:
	return EncounterSetup.from_dict({
		"id": "encounter.fixture.feedback",
		"display_name": "败局面板夹具",
		"topology_id": "topology.arena.standoff",
		"units": [
			{"id": "wanderer", "side": "player", "zone": "player_line",
				"character": {"id": "character.wanderer", "display_name": "行者"},
				"loadout_id": "loadout.fixture.player"},
			{"id": "opponent", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "character.opponent", "display_name": "对手"},
				"loadout_id": "loadout.fixture.enemy"},
		],
	})


func _report(result: String, events: Array, encounter_id: String = "encounter.fixture.feedback") -> Dictionary:
	var player_alive := result != "lose"
	var enemy_alive := result != "win"
	return {
		"schema_version": BattleSim.REPORT_SCHEMA_VERSION,
		"encounter_id": encounter_id,
		"topology_id": "topology.arena.standoff",
		"seed": 7,
		"result": result,
		"turns": 2,
		"objective_result": "failure" if result == "lose" else "success",
		"summary": {
			"survivors": {"player": 1 if player_alive else 0, "enemy": 1 if enemy_alive else 0},
			"casualties": {"player": 0 if player_alive else 1, "enemy": 0 if enemy_alive else 1},
		},
		"events": events,
		"outcome": {
			"schema_version": BattleSim.OUTCOME_SCHEMA_VERSION,
			"result": result,
			"units": [_unit("wanderer", "player"), _unit("opponent", "enemy")],
			"casualties": {
				"player": [] if player_alive else ["wanderer"],
				"enemy": [] if enemy_alive else ["opponent"],
			},
		},
	}


func _event(event_type: String, fields: Dictionary = {}, turn: int = 1) -> Dictionary:
	var event := {"turn": turn, "type": event_type}
	for key in fields:
		event[key] = fields[key]
	return event


func _rule(row_id: String, slot_index: int, skill_id: String, reason: String,
		detail: String = "fixture detail") -> Dictionary:
	return {
		"row_id": row_id,
		"slot_index": slot_index,
		"skill_id": skill_id,
		"outcome": "skipped",
		"reason": reason,
		"detail": detail,
	}


func _decision(rows: Array, actor: String = "wanderer", turn: int = 1) -> Dictionary:
	return _event(BattleSim.EV_DECISION, {"actor": actor, "rule_fire": rows}, turn)


func _dto(code: String, ref: String = "/events/0") -> Dictionary:
	return {
		"code": code,
		"priority": int(CbtDefeatAnalysis.PRIORITIES[code]),
		"evidence_refs": [ref],
	}


func _supported_loss() -> Dictionary:
	return _report("lose", [
		_event(BattleSim.EV_STUNNED, {"actor": "wanderer"}),
		_event(BattleSim.EV_DAMAGE_IMMUNE, {"actor": "wanderer", "target": "opponent"}),
	])


func _three_long_rows_loss() -> Dictionary:
	return _report("lose", [_decision([
		_rule(ActionExecutor.ROW_BREAKOUT_FLEE, -1, "", ActionExecutor.R_IMMOBILIZED),
		_rule(ActionExecutor.ROW_BREAKOUT_FLEE, -1, "", ActionExecutor.R_NO_ESCAPE_ROUTE),
		_rule("slot_0", 0, "skill.fixture", ActionExecutor.R_INSUFFICIENT_QI),
	])])


func _mount(report: Dictionary, extra_context: Dictionary = {}) -> SkeletonBattleScreen:
	var viewport := SubViewport.new()
	viewport.size = VIEW_SIZE
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var screen := BATTLE_SCENE.instantiate() as SkeletonBattleScreen
	var context := {
		"setup": _setup().to_dict(),
		"report": report,
		"return_screen": SkeletonScreen.WORLD,
		"presentation_role": SkeletonMain.BATTLE_ROLE_FIXTURE,
	}
	for key in extra_context:
		context[key] = extra_context[key]
	screen.enter(context)
	viewport.add_child(screen)
	_force_layout(screen)
	return screen


func _force_layout(node: Node) -> void:
	_sort_pass(node)
	_sort_pass(node)


func _sort_pass(node: Node) -> void:
	if node is Container:
		node.notification(Container.NOTIFICATION_SORT_CHILDREN)
	for child in node.get_children():
		_sort_pass(child)


func _panel_text(screen: SkeletonBattleScreen) -> String:
	return (screen.get_node("%DefeatFeedback") as Label).text


func _panel_lines(screen: SkeletonBattleScreen) -> PackedStringArray:
	return _panel_text(screen).split("\n")


func _codes(observations: Array) -> Array[String]:
	var out: Array[String] = []
	for row in observations:
		out.append(String((row as Dictionary)["code"]))
	return out


func test_product_scene_projects_the_exact_report_and_ignores_context_rows() -> void:
	var report := _supported_loss()
	var expected_observations: Array = CbtDefeatAnalysis.project(report.duplicate(true))
	var expected_lines := SkeletonBattleLog.render_defeat_observations("lose", expected_observations)
	var forged := [_dto(CbtDefeatAnalysis.CODE_PLAYER_ATTACK_MISSED, "/events/999")]
	var screen := _mount(report, {"defeat_observations": forged})
	screen.call("_set_result_banner", "lose")
	screen.call("_reveal_result", false)
	assert_true((screen.get_node("%DefeatFeedbackPanel") as PanelContainer).visible)
	assert_eq(Array(_panel_lines(screen)), Array(expected_lines),
		"panel must come from the report being played, not caller-supplied rows")
	assert_ne(Array(_panel_lines(screen)), Array(
		SkeletonBattleLog.render_defeat_observations("lose", forged)))
	var source := FileAccess.get_file_as_string(
		"res://labs/skeleton_lab/screens/battle_screen.gd")
	assert_eq(source.count("CbtDefeatAnalysis.project(_report)"), 1,
		"the product screen must project its exact report exactly once")


func test_all_nine_codes_have_exact_observational_copy_and_three_is_the_cap() -> void:
	for code in GOLDEN:
		var lines := SkeletonBattleLog.render_defeat_observations("lose", [_dto(String(code))])
		assert_eq(lines, ["败局观察 · 仅记录本场", String(GOLDEN[code])])
		var joined := "\n".join(lines)
		assert_false(joined.contains(String(code)), "raw code must not leak")
		assert_false(joined.contains("/events/"), "evidence pointer must not leak")
		assert_false(joined.contains("priority"), "priority must not become severity copy")

	var three := [
		_dto(CbtDefeatAnalysis.CODE_ESCAPE_BLOCKED_IMMOBILIZED),
		_dto(CbtDefeatAnalysis.CODE_ESCAPE_ROUTE_BLOCKED, "/events/1"),
		_dto(CbtDefeatAnalysis.CODE_PLAYER_SKILL_BLOCKED_INSUFFICIENT_QI, "/events/2"),
	]
	var capped := SkeletonBattleLog.render_defeat_observations("lose", three)
	assert_eq(capped.size(), 4, "title plus exactly three observation rows")
	assert_eq(capped.slice(1), [GOLDEN[three[0]["code"]], GOLDEN[three[1]["code"]], GOLDEN[three[2]["code"]]])


func test_translation_vocabulary_matches_the_facade_in_both_directions() -> void:
	var facade_codes: Array = CbtDefeatAnalysis.PRIORITIES.keys()
	var translation_codes: Array = SkeletonBattleLog.DEFEAT_OBSERVATION_TEXT.keys()
	facade_codes.sort()
	translation_codes.sort()
	assert_eq(translation_codes, facade_codes,
		"every facade code has one translation and no UI-only code exists")
	assert_eq(GOLDEN.keys().size(), facade_codes.size(), "golden must cover the same closed vocabulary")
	for code in facade_codes:
		assert_eq(String(SkeletonBattleLog.DEFEAT_OBSERVATION_TEXT[code]), String(GOLDEN[code]))


func test_loss_gate_refuses_win_escape_and_timeout_even_with_supported_rows() -> void:
	var observations := [_dto(CbtDefeatAnalysis.CODE_PLAYER_ACTION_SKIPPED_STUNNED)]
	assert_eq(SkeletonBattleLog.render_defeat_observations("lose", observations).size(), 2)
	for result in ["win", "escape", "timeout"]:
		assert_eq(SkeletonBattleLog.render_defeat_observations(String(result), observations), [])
		var report := _report(String(result), [
			_event(BattleSim.EV_STUNNED, {"actor": "wanderer"}),
		])
		var screen := _mount(report)
		assert_false((screen.get_node("%DefeatFeedbackPanel") as PanelContainer).visible)
		assert_eq(_panel_text(screen), "")


func test_evidence_free_and_every_malformed_dto_fail_closed_atomically() -> void:
	var evidence_free := _mount(_report("lose", [_event("future_event")]))
	assert_false((evidence_free.get_node("%DefeatFeedbackPanel") as PanelContainer).visible)
	assert_eq(_panel_text(evidence_free), "", "no evidence means silence, not generic advice")

	var invalids: Array = [
		null,
		"not-an-array",
		["not-a-row"],
		[{"code": CbtDefeatAnalysis.CODE_PLAYER_ATTACK_MISSED}],
		[{"code": "future_unknown", "priority": 1, "evidence_refs": ["/events/0"]}],
		[{"code": CbtDefeatAnalysis.CODE_PLAYER_ATTACK_MISSED, "priority": "20", "evidence_refs": ["/events/0"]}],
		[{"code": CbtDefeatAnalysis.CODE_PLAYER_ATTACK_MISSED, "priority": 20, "evidence_refs": []}],
		[{"code": CbtDefeatAnalysis.CODE_PLAYER_ATTACK_MISSED, "priority": 20, "evidence_refs": [7]}],
		[{"code": CbtDefeatAnalysis.CODE_PLAYER_ATTACK_MISSED, "priority": 20, "evidence_refs": ["raw"]}],
		[_dto(CbtDefeatAnalysis.CODE_PLAYER_ATTACK_MISSED),
			_dto(CbtDefeatAnalysis.CODE_PLAYER_ATTACK_MISSED, "/events/1")],
		[
			_dto(CbtDefeatAnalysis.CODE_ESCAPE_BLOCKED_IMMOBILIZED),
			_dto(CbtDefeatAnalysis.CODE_PLAYER_TOOK_REFLECT_DAMAGE, "/events/1"),
			_dto(CbtDefeatAnalysis.CODE_ESCAPE_ROUTE_BLOCKED, "/events/2"),
			_dto(CbtDefeatAnalysis.CODE_PLAYER_ACTION_SKIPPED_STUNNED, "/events/3"),
		],
	]
	for invalid in invalids:
		assert_eq(SkeletonBattleLog.render_defeat_observations("lose", invalid), [],
			"malformed DTO must never leave a partial title/row")
		assert_push_error("SkeletonBattleLog.render_defeat_observations")

	var malformed := _supported_loss()
	malformed["schema_version"] = 999
	var malformed_screen := _mount(malformed)
	assert_false((malformed_screen.get_node("%DefeatFeedbackPanel") as PanelContainer).visible)
	assert_eq(_panel_text(malformed_screen), "")
	assert_push_error("report.schema_version is incompatible")
	assert_push_error("projection rejected the report")


func test_identity_and_detail_renames_do_not_select_copy_but_side_flip_removes_it() -> void:
	var original := _report("lose", [
		_event(BattleSim.EV_DAMAGE_IMMUNE, {"actor": "wanderer", "target": "opponent", "detail": "boss prose"}),
	], "encounter.legendary.boss")
	var original_screen := _mount(original)
	var expected := _panel_text(original_screen)

	var renamed := original.duplicate(true)
	renamed["encounter_id"] = "encounter.ordinary.renamed"
	renamed["outcome"]["units"][0]["id"] = "traveler_renamed"
	renamed["outcome"]["units"][1]["id"] = "foe_renamed"
	renamed["outcome"]["casualties"]["player"] = ["traveler_renamed"]
	renamed["events"][0]["actor"] = "traveler_renamed"
	renamed["events"][0]["target"] = "foe_renamed"
	renamed["events"][0]["detail"] = "pursuit recommendation-looking prose is irrelevant"
	var renamed_screen := _mount(renamed)
	assert_eq(_panel_text(renamed_screen), expected,
		"encounter/unit/detail identity is not a feedback classification surface")

	var flipped := renamed.duplicate(true)
	flipped["events"][0]["actor"] = "foe_renamed"
	flipped["events"][0]["target"] = "traveler_renamed"
	var flipped_screen := _mount(flipped)
	assert_false((flipped_screen.get_node("%DefeatFeedbackPanel") as PanelContainer).visible,
		"the relationship change must remove the analyzer row; UI must not repair it")


func test_formatter_preserves_accepted_dto_order_without_resorting() -> void:
	var rows := [
		_dto(CbtDefeatAnalysis.CODE_PLAYER_SKILL_BLOCKED_INSUFFICIENT_QI),
		_dto(CbtDefeatAnalysis.CODE_PLAYER_SKILL_BLOCKED_COOLDOWN, "/events/1"),
		_dto(CbtDefeatAnalysis.CODE_PLAYER_ATTACK_MISSED, "/events/2"),
	]
	var alphabetical := _codes(rows)
	alphabetical.sort()
	assert_ne(_codes(rows), alphabetical, "fixture order must differ from alphabetical order")
	assert_eq(SkeletonBattleLog.render_defeat_observations("lose", rows).slice(1), [
		GOLDEN[rows[0]["code"]], GOLDEN[rows[1]["code"]], GOLDEN[rows[2]["code"]],
	])


func test_rendering_is_read_only_and_feedback_emits_no_signal() -> void:
	var report := _supported_loss()
	var report_before := report.duplicate(true)
	var dto: Array = CbtDefeatAnalysis.project(report)
	var dto_before := dto.duplicate(true)
	SkeletonBattleLog.render_defeat_observations("lose", dto)
	var screen := _mount(report)
	watch_signals(screen)
	assert_eq(report, report_before, "screen/formatter must not mutate the deep report")
	assert_eq(dto, dto_before, "formatter must not mutate the accepted DTO")
	assert_signal_emit_count(screen, "navigate_requested", 0)
	(screen.get_node("%Back") as Button).pressed.emit()
	assert_signal_emit_count(screen, "navigate_requested", 1)
	assert_signal_emitted_with_parameters(screen, "navigate_requested", [SkeletonScreen.WORLD])


func test_action_history_title_declaims_the_old_false_causal_frame() -> void:
	assert_eq(String(SkeletonBattleLog.UI["section_reasons"]),
		"出招记录 · 这些招为什么没放")
	assert_false(String(SkeletonBattleLog.UI["section_reasons"]).contains("归因小结"))
	for text in SkeletonBattleLog.all_display_text():
		assert_false(String(text).contains("归因小结"),
			"old causal heading must be absent from every player-visible copy table")


func test_three_rows_and_back_fit_while_hidden_panel_costs_zero_layout_height() -> void:
	var unmounted := BATTLE_SCENE.instantiate() as SkeletonBattleScreen
	assert_false((unmounted.get_node("%DefeatFeedbackPanel") as PanelContainer).visible,
		"panel must be hidden in the scene before any report is projected")
	unmounted.free()

	var visible_screen := _mount(_three_long_rows_loss())
	visible_screen.call("_set_result_banner", "lose")
	visible_screen.call("_reveal_result", false)
	var panel := visible_screen.get_node("%DefeatFeedbackPanel") as PanelContainer
	var label := visible_screen.get_node("%DefeatFeedback") as Label
	var log := visible_screen.get_node("%Log") as RichTextLabel
	var back := visible_screen.get_node("%Back") as Button
	var controls := visible_screen.get_node("%Controls") as HBoxContainer
	var box := visible_screen.get_node("Margin/Box") as VBoxContainer
	assert_true(panel.visible)
	assert_eq(_panel_lines(visible_screen).size(), 4, "title plus maximum three rows")
	assert_eq(panel.get_parent(), box)
	assert_lt(log.get_index(), panel.get_index(), "fixed panel belongs after scrolling log")
	assert_lt(panel.get_index(), controls.get_index(), "fixed panel belongs before the control bar")
	assert_true(panel.get_global_rect().end.y <= back.get_global_rect().position.y)
	assert_true(back.get_global_rect().end.y <= 356.0, "Back must stay inside the 4px safe margin")
	assert_true(label.get_global_rect().position.x >= panel.get_global_rect().position.x)
	assert_true(label.get_global_rect().end.x <= panel.get_global_rect().end.x)
	var font := label.get_theme_font("font")
	var font_size := label.get_theme_font_size("font_size")
	for line in _panel_lines(visible_screen):
		assert_lte(font.get_string_size(String(line), HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x,
			label.size.x, "feedback line must fit without horizontal clipping: %s" % line)
	assert_true(back.has_focus(), "read-only feedback must not steal focus from Back")

	var hidden_screen := _mount(_report("lose", [_event("future_event")]))
	var hidden_panel := hidden_screen.get_node("%DefeatFeedbackPanel") as PanelContainer
	var hidden_log := hidden_screen.get_node("%Log") as RichTextLabel
	var hidden_back := hidden_screen.get_node("%Back") as Button
	assert_false(hidden_panel.visible)
	var log_rect := hidden_log.get_global_rect()
	var back_rect := hidden_back.get_global_rect()
	hidden_panel.visible = true
	_force_layout(hidden_screen)
	assert_eq(hidden_log.get_global_rect().size.y, log_rect.size.y,
		"control: terminal feedback overlay must not take layout height")
	hidden_panel.visible = false
	_force_layout(hidden_screen)
	assert_eq(hidden_log.get_global_rect(), log_rect,
		"hidden panel must consume exactly zero layout height")
	assert_eq(hidden_back.get_global_rect(), back_rect)


func test_fully_revealed_loss_keeps_feedback_result_and_return_inside_native_viewport() -> void:
	# This is the complete terminal composition: the loss observations and result
	# banner are both revealed before measuring the production 640x360 layout.
	var screen := _mount(_three_long_rows_loss())
	# This formatter fixture intentionally omits production replay provenance; mount
	# the same sourced result banner explicitly so the regression measures the full
	# terminal composition rather than the pre-result state.
	screen.call("_set_result_banner", "lose")
	screen.call("_reveal_result", false)
	_force_layout(screen)
	var viewport_rect := Rect2(Vector2.ZERO, Vector2(VIEW_SIZE))
	var required_paths: Array[String] = [
		"%EncounterHeader", "%FocusBar", "%Arena", "%Field",
		"Margin/Box/Arena/Field/ResultBanner", "%Log", "%DefeatFeedbackPanel", "%Controls", "%Back", "%Pause",
	]
	for path in required_paths:
		var control := screen.get_node(path) as Control
		assert_true(control.visible, "%s must be visible in the fully revealed terminal" % path)
		assert_true(viewport_rect.encloses(control.get_global_rect()),
			"%s must fit inside the native viewport: %s" % [path, control.get_global_rect()])
	var result_rect := (screen.get_node("Margin/Box/Arena/Field/ResultBanner") as Control).get_global_rect()
	var field_rect := (screen.get_node("%Field") as Control).get_global_rect()
	var feedback_rect := (screen.get_node("%DefeatFeedbackPanel") as Control).get_global_rect()
	var feedback_label := screen.get_node("%DefeatFeedback") as Label
	var log := screen.get_node("%Log") as RichTextLabel
	var controls_rect := (screen.get_node("%Controls") as Control).get_global_rect()
	var back_rect := (screen.get_node("%Back") as Control).get_global_rect()
	var pause_rect := (screen.get_node("%Pause") as Control).get_global_rect()
	assert_eq(_panel_lines(screen).size(), 4, "terminal loss keeps heading plus three observation rows")
	assert_true(feedback_rect.encloses(feedback_label.get_global_rect()),
		"all defeat feedback text must remain inside its panel")
	assert_gte(feedback_label.size.y, feedback_label.get_combined_minimum_size().y,
		"heading and three rows must have their measured minimum height")
	assert_gte(log.size.y, 48.0, "terminal log keeps its readable minimum")
	assert_true(field_rect.encloses(result_rect), "result banner must stay inside the central battlefield: field=%s result=%s" % [field_rect, result_rect])
	assert_true(result_rect.end.y <= controls_rect.position.y,
		"result banner must not overlap the fixed control bar")
	assert_true(feedback_rect.end.y <= controls_rect.position.y,
		"defeat feedback must not overlap the fixed control bar")
	assert_false(result_rect.intersects(log.get_global_rect()), "result banner must not cover the log")
	assert_false(result_rect.intersects(feedback_rect), "result banner must not cover defeat feedback")
	assert_false(result_rect.intersects(controls_rect), "result banner must not cover controls")
	assert_false(result_rect.intersects(back_rect), "result banner must not cover Back")
	assert_false(result_rect.intersects(pause_rect), "result banner must not cover Pause")
	assert_false(feedback_rect.intersects(back_rect), "feedback must not cover the return hitbox")
	assert_true((screen.get_node("%Back") as Button).has_focus(),
		"terminal return remains keyboard-focusable")


func test_fixed_visual_recipes_are_real_distinct_supported_losses() -> void:
	var encounters: PackedStringArray = [
		"enc.qinghe.blackwind_patrol",
		"enc.qinghe.jingang_trial",
		"enc.qinghe.six_doors_pursuit_dragnet",
	]
	var seen_code_arrays: Dictionary = {}
	for encounter_id in encounters:
		var spec: Dictionary = RUNNER.parse_args([
			"--screen", "battle", "--world-encounter", encounter_id,
			"--seed", "1", "--frames", "20", "--out", "C:/r10_13_test.png",
		])
		assert_eq(String(spec.get("error", "")), "")
		var context: Dictionary = RUNNER.context_for(spec)
		assert_false(context.has(RUNNER.CONTEXT_ERROR), String(context.get(RUNNER.CONTEXT_ERROR, "")))
		var report: Dictionary = context.get("report", {})
		assert_eq(String(report.get("result", "")), "lose", "%s must remain a real loss" % encounter_id)
		var observations: Variant = CbtDefeatAnalysis.project(report)
		assert_true(observations is Array)
		assert_between((observations as Array).size(), 1, 3)
		var codes := _codes(observations as Array)
		var key := JSON.stringify(codes)
		assert_false(seen_code_arrays.has(key), "the three fixed code arrays must be pairwise distinct")
		seen_code_arrays[key] = true
		var product_screen := BATTLE_SCENE.instantiate() as SkeletonBattleScreen
		product_screen.enter(context)
		add_child_autofree(product_screen)
		assert_eq(_panel_text(product_screen), "", "complete observations wait for result")
		assert_eq((product_screen.get_node("%ReportDetail") as RichTextLabel).text, "")
		assert_true((product_screen.get_node("%Report") as Button).disabled)
		product_screen.call("_on_report_pressed")
		assert_false((product_screen.get_node("%ReportDialog") as Control).visible)
		await get_tree().process_frame
		await get_tree().process_frame
		(product_screen.get("_beat_timer") as Timer).stop()
		product_screen.call("_apply_beats_up_to", (product_screen.get("_beats") as Array).size() - 1)
		assert_eq(Array(_panel_lines(product_screen)), Array(
			SkeletonBattleLog.render_defeat_observations("lose", observations)))
		assert_false((product_screen.get_node("%Report") as Button).disabled)
		(product_screen.get_node("%Report") as Button).pressed.emit()
		assert_true((product_screen.get_node("%ReportDialog") as Control).visible)
		for line in SkeletonBattleLog.render_defeat_observations("lose", observations):
			assert_true((product_screen.get_node("%ReportDetail") as RichTextLabel).text.contains(line))
		assert_eq(product_screen.get("_report"), report)
	assert_eq(seen_code_arrays.size(), 3)


func test_feedback_implementation_has_no_second_resolution_or_identity_branch() -> void:
	var screen_source := FileAccess.get_file_as_string(
		"res://labs/skeleton_lab/screens/battle_screen.gd")
	var screen_start := screen_source.find("func _render_defeat_feedback()")
	var screen_end := screen_source.find("# ---------- 色块 ----------", screen_start)
	assert_gte(screen_start, 0)
	assert_gt(screen_end, screen_start)
	var screen_impl := screen_source.substr(screen_start, screen_end - screen_start)
	assert_eq(screen_impl.count("CbtDefeatAnalysis.project(_report)"), 1)
	assert_false(screen_impl.contains("BattleSim.resolve("))
	for token in ["enc.qinghe", "encounter_id", "boss", "pursuit", "GameState", "SaveManager"]:
		assert_false(screen_impl.contains(String(token)), "identity/state token forbidden in feedback path: %s" % token)

	var log_source := FileAccess.get_file_as_string("res://labs/skeleton_lab/battle_log.gd")
	var log_start := log_source.find("static func render_defeat_observations")
	var log_end := log_source.find("static func _defeat_feedback_fail", log_start)
	assert_gte(log_start, 0)
	assert_gt(log_end, log_start)
	var formatter_impl := log_source.substr(log_start, log_end - log_start)
	for token in ["enc.qinghe", "encounter_id", "detail", "BattleSim.resolve(", "GameState", "SaveManager"]:
		assert_false(formatter_impl.contains(String(token)), "formatter may validate DTO shape only: %s" % token)
	var copy_start := log_source.find("const DEFEAT_OBSERVATION_TEXT")
	var copy_end := log_source.find("## damage_breakdown", copy_start)
	var copy_block := log_source.substr(copy_start, copy_end - copy_start)
	for forbidden in ["胜率", "推荐", "最佳", "应该", "必须换", "克制", "去刷", "去买"]:
		assert_false(copy_block.contains(String(forbidden)), "forbidden recommendation copy: %s" % forbidden)
