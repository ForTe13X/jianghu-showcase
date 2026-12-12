extends GutTest
## The two closed-stage scenes alone show full names in the compact Action slots.

const BASELINE := preload("res://labs/combat_rt_lab/demo/rt_b01_source_stage_baseline_manual_playtest.tscn")
const CONTROL := preload("res://labs/combat_rt_lab/demo/rt_b01_source_stage_control_manual_playtest.tscn")
const EXISTING_B01 := preload("res://game/battle/b01_world_sparring_duel_baseline_playtest.tscn")
const STAGE_SUFFIX := "（试招）"


func test_stage_slots_keep_every_source_card_name_qi_and_range_inside_the_compact_panel() -> void:
	for scene: PackedScene in [BASELINE, CONTROL]:
		var viewport := SubViewport.new()
		viewport.size = Vector2i(640, 360)
		viewport.disable_3d = true
		add_child(viewport)
		var session: RtBattleSession = scene.instantiate() as RtBattleSession
		viewport.add_child(session)
		await get_tree().process_frame
		assert_true(session.b01_full_prepared_labels)
		assert_false(session.state.is_empty())
		if session.state.is_empty():
			viewport.queue_free()
			await get_tree().process_frame
			continue
		var player: Dictionary = session.state["actors"]["world_player"]
		var deck: Dictionary = player["deck_state"]
		var offers: Array = deck["candidates"]
		session._on_draft_confirmation(offers.slice(0, 3))
		await get_tree().process_frame
		assert_eq(session.state["phase"], "action")
		assert_true(session._qinghe_slot_bar.visible)
		assert_eq(session.board_view.canvas.path_cost_facts,
			[{"cell": [1, 0], "cost": 2}, {"cell": [1, 2], "cost": 2}])
		var state_hash := StateHash.of(session.state)
		player = session.state["actors"]["world_player"]
		deck = player["deck_state"]
		for instance_value: Variant in deck["all_instances"]:
			var instance_id := String(instance_value)
			var skill_id := String(deck["skill_by_instance"][instance_id])
			var definition: Dictionary = session.state["skills"][skill_id]
			var full_name := String(definition["display_name"])
			assert_true(full_name.ends_with(STAGE_SUFFIX))
			session._refresh_qinghe_compact_slots([instance_id], deck, player)
			var title: Label = session._qinghe_slot_title_labels[0]
			var detail: Label = session._qinghe_slot_detail_labels[0]
			var panel: PanelContainer = session._qinghe_slot_panels[0]
			assert_true(title.text.contains(full_name.trim_suffix(STAGE_SUFFIX)),
				"the source name's base must not be clipped in %s" % skill_id)
			assert_true(detail.text.contains(STAGE_SUFFIX),
				"the provisional qualifier remains visible for %s" % skill_id)
			assert_true(detail.text.contains("%d气" % int(definition["qi_cost"])),
				"the Qi cost remains visible for %s" % skill_id)
			assert_true(detail.text.ends_with("%d格" % int(definition["range_cells"])),
				"the range remains visible for %s" % skill_id)
			assert_lte(_text_width(title), panel.size.x - 6.0,
				"title fits the first 640px slot for %s" % skill_id)
			assert_lte(_text_width(detail), panel.size.x - 6.0,
				"detail fits the first 640px slot for %s" % skill_id)
		assert_eq(StateHash.of(session.state), state_hash,
			"read-only slot formatting cannot change the battle or RNG state")
		viewport.queue_free()
		await get_tree().process_frame


func test_existing_b01_preview_keeps_its_original_compact_slot_format() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var session: RtBattleSession = EXISTING_B01.instantiate() as RtBattleSession
	viewport.add_child(session)
	await get_tree().process_frame
	assert_false(session.b01_full_prepared_labels)
	assert_false(session.state.is_empty())
	if not session.state.is_empty():
		var player: Dictionary = session.state["actors"]["world_player"]
		var deck: Dictionary = player["deck_state"]
		var instance_id := String(deck["all_instances"][0])
		var skill_id := String(deck["skill_by_instance"][instance_id])
		var full_name := String(session.state["skills"][skill_id]["display_name"])
		session._refresh_qinghe_compact_slots([instance_id], deck, player)
		assert_true(session._qinghe_slot_title_labels[0].text.contains(full_name.left(5)))
		assert_true(session._qinghe_slot_detail_labels[0].text.begins_with("耗气 "))
	viewport.queue_free()
	await get_tree().process_frame


func _text_width(label: Label) -> float:
	return label.get_theme_font("font").get_string_size(label.text,
		HORIZONTAL_ALIGNMENT_LEFT, -1, label.get_theme_font_size("font_size")).x
