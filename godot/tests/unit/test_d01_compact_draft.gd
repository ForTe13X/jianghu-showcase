extends GutTest
## Source-definition UI projections. These checks do not run a battle or
## certify physical controller feel, native pixels or world settlement.

const D01Draft = preload("res://labs/combat_rt_lab/presentation/d01_world_draft.gd")
const RoomDraft = preload("res://labs/combat_rt_lab/presentation/escort_accounts_draft.gd")
const D01Icons = preload("res://labs/combat_rt_lab/presentation/d01_world_technique_icons.gd")
const RoomIcons = preload("res://labs/combat_rt_lab/presentation/escort_technique_icons.gd")
const Hash = preload("res://core/state_hash.gd")
const DIRECTORIES := ["rt_d01_mass_grave_source_v1", "rt_d01_mass_grave_source_v2",
	"rt_d01_mass_grave_source_v3"]
var _viewport: SubViewport
var _panel: RtDraftPanel


func after_each() -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
	await get_tree().process_frame


func _definitions(directory: String) -> Dictionary:
	var document: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(
		"res://labs/combat_rt_lab/data/%s/skills.json" % directory))
	var result := {}
	for definition: Dictionary in document["items"]:
		result[String(definition["id"])] = definition
	return result


func _mount(definitions: Dictionary, compact_d01: bool = true) -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
		await get_tree().process_frame
	_viewport = SubViewport.new()
	_viewport.size = Vector2i(640, 360)
	_viewport.disable_3d = true
	add_child(_viewport)
	_panel = D01Draft.new() if compact_d01 else RoomDraft.new()
	_viewport.add_child(_panel)
	_panel.size = Vector2(188, 0) if compact_d01 else Vector2(616, 0)
	var instances: Array = []
	var instance_skills := {}
	for skill_id: String in definitions:
		var instance := "offer." + skill_id
		instances.append(instance)
		instance_skills[instance] = skill_id
	_panel.present_candidates(instances, instance_skills, definitions, 60, 60)
	await get_tree().process_frame
	await get_tree().process_frame


func _offer_icon(instance: String) -> TextureRect:
	var button := _panel.candidate_control(instance, "toggle")
	for child: Node in button.get_children():
		if child is TextureRect:
			return child as TextureRect
	return null


func test_all_d01_sources_use_small_icons_and_one_source_vocabulary() -> void:
	for directory: String in DIRECTORIES:
		var definitions := _definitions(directory)
		var source_hash := Hash.of(definitions)
		await _mount(definitions)
		assert_true(_panel.get("compact_chip_layout"))
		assert_true(_panel.get("_offer_row") is GridContainer)
		assert_true(_panel.get("_queue_row") is VBoxContainer)
		assert_eq((_panel.get("_queue_controls") as Array).size(), 0)
		for instance_value: Variant in _panel.candidate_instances:
			var instance := String(instance_value)
			var skill_id := String(_panel.skill_by_instance[instance])
			var button := _panel.candidate_control(instance, "toggle") as Button
			var expected := D01Icons.texture_for_skill(skill_id)
			assert_not_null(expected, "%s has a production icon" % skill_id)
			assert_eq(_offer_icon(instance).texture, expected, "candidate uses D01 art")
			assert_eq(button.text, "", "the small offer has no parameter paragraph")
			assert_eq(button.tooltip_text, "", "detail is fixed, never a floating tooltip")
			assert_null(_panel.candidate_control(instance, "up"))
			assert_null(_panel.candidate_control(instance, "down"))
			button.grab_focus()
			assert_eq((_panel.get("_focus_icon") as TextureRect).texture, expected)
			assert_eq(_panel.selected_instances, [], "focus alone does not select")
		assert_eq(Hash.of(definitions), source_hash, "projection cannot change source definitions")


func test_hover_and_focus_share_fixed_detail_and_support_avoids_attack_claims() -> void:
	await _mount(_definitions(DIRECTORIES[2]))
	var detail := _panel.get("_preview_detail") as Label
	var purpose := _panel.get("_purpose") as Label
	var fixed_parent := detail.get_parent()
	var support := "offer.rt.skill.huqishi"
	(_panel.candidate_control(support, "toggle") as Button).mouse_entered.emit()
	assert_eq((_panel.get("_preview_name") as Label).text, "护气式")
	assert_eq(purpose.text, "凝气护体 · 刷新自身护盾")
	assert_eq(detail.text, "耗气6 · 护盾8")
	assert_false(detail.text.contains("伤"))
	assert_false(detail.text.contains("距"))
	assert_eq((_panel.get("_focus_icon") as TextureRect).texture,
		D01Icons.texture_for_skill("rt.skill.huqishi"))
	var knife := "offer.rt.skill.d01_liuye_feidao"
	_panel.candidate_control(knife, "toggle").grab_focus()
	assert_eq(purpose.text, "直线飞刀 · 墓碑可挡")
	assert_eq(detail.text, "耗气0 · 距3格")
	assert_eq(detail.get_parent(), fixed_parent, "hover and focus reuse the same detail node")
	assert_eq(_panel.selected_instances, [])
	_panel.candidate_control("offer.rt.skill.d01_hengsao_qianjun", "toggle").grab_focus()
	assert_eq(purpose.text, "横扫相邻四向")
	assert_eq(detail.text, "耗气15 · 距1格")


func test_cancel_reselect_and_undo_determine_order_without_manual_sort_controls() -> void:
	await _mount(_definitions(DIRECTORIES[2]))
	var ordered: Array = ["offer.rt.skill.huqishi", "offer.rt.skill.d01_liuye_feidao",
		"offer.rt.skill.d01_hantan_zhang"]
	for instance: String in ordered:
		(_panel.candidate_control(instance, "toggle") as Button).button_pressed = true
	assert_eq(_panel.selected_instances, ordered)
	(_panel.candidate_control(String(ordered[1]), "toggle") as Button).button_pressed = false
	assert_eq(_panel.selected_instances, [ordered[0], ordered[2]])
	(_panel.candidate_control(String(ordered[1]), "toggle") as Button).button_pressed = true
	var reselected: Array = [ordered[0], ordered[2], ordered[1]]
	assert_eq(_panel.selected_instances, reselected)
	var icons: Array = _panel.get("_queue_icons")
	for index: int in range(3):
		assert_eq((icons[index] as TextureRect).texture, D01Icons.texture_for_skill(
			String(_panel.skill_by_instance[reselected[index]])))
	assert_true(_panel.call("undo_last_selection"))
	assert_eq(_panel.selected_instances, [ordered[0], ordered[2]])
	assert_null((icons[2] as TextureRect).texture)
	var confirmed: Array = []
	_panel.confirmation_requested.connect(func(proposal: Array) -> void: confirmed.append(proposal))
	_panel._confirm_selection()
	assert_eq(confirmed, [[ordered[0], ordered[2]]], "confirmation emits exact ordered instances")


func test_duplicate_skill_instances_keep_distinct_automatic_slots() -> void:
	var definitions := _definitions(DIRECTORIES[2])
	await _mount(definitions)
	var duplicate_skill := "rt.skill.d01_liuye_feidao"
	var offers: Array = ["knife.a", "knife.b", "support"]
	_panel.present_candidates(offers, {"knife.a": duplicate_skill, "knife.b": duplicate_skill,
		"support": "rt.skill.huqishi"}, definitions, 60, 60)
	for instance: String in offers:
		(_panel.candidate_control(instance, "toggle") as Button).button_pressed = true
	(_panel.candidate_control("knife.a", "toggle") as Button).button_pressed = false
	assert_eq(_panel.selected_instances, ["knife.b", "support"])
	(_panel.candidate_control("knife.a", "toggle") as Button).button_pressed = true
	assert_eq(_panel.selected_instances, ["knife.b", "support", "knife.a"],
		"same icon does not merge two card instances")
	var icons: Array = _panel.get("_queue_icons")
	assert_eq((icons[0] as TextureRect).texture, (icons[2] as TextureRect).texture)
	assert_ne((icons[1] as TextureRect).texture, (icons[0] as TextureRect).texture)


func test_shared_noncompact_lab_preserves_existing_reorder_controls_and_icons() -> void:
	await _mount(_definitions(DIRECTORIES[0]), false)
	assert_false(_panel.get("compact_chip_layout"))
	assert_true(_panel.get("_offer_row") is HBoxContainer)
	var offers: Array = _panel.candidate_instances.slice(0, 3)
	for instance: String in offers:
		(_panel.candidate_control(instance, "toggle") as Button).button_pressed = true
	assert_not_null(_panel.candidate_control(String(offers[0]), "down"))
	assert_not_null(_panel.candidate_control(String(offers[1]), "up"))
	_panel._move_selected(String(offers[2]), -1)
	assert_eq(_panel.selected_instances, [offers[0], offers[2], offers[1]])
	var first_skill := String(_panel.skill_by_instance[offers[0]])
	_panel.call("set_technique_icons_enabled", true)
	_panel.candidate_control(String(offers[0]), "toggle").grab_focus()
	assert_eq((_panel.get("_focus_icon") as TextureRect).texture, RoomIcons.texture_for_skill(first_skill))
	assert_false(_panel.call("undo_last_selection"), "opt-out labs keep their existing operation")


func test_unknown_skill_icon_does_not_borrow_an_unowned_technique() -> void:
	assert_eq(D01Icons.kind_for_skill("rt.skill.huqishi"), "icon_shield")
	assert_eq(D01Icons.texture_for_skill("rt.skill.huqishi"), RoomIcons.texture_for_skill("rt.skill.huqishi"))
	assert_null(D01Icons.texture_for_skill("rt.skill.escort_zhuifeng_trial_v1"))
	assert_null(D01Icons.texture_for_skill("invented.skill"))
