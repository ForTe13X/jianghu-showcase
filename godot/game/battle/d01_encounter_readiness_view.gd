class_name D01EncounterReadinessView
extends Control
## Close-only source inspection. Main owns the live source and modal lifetime.

signal close_requested

@onready var _status: Label = %Status
@onready var _facts: Label = %Facts
@onready var _close: Button = %Close


func _ready() -> void:
	_close.pressed.connect(func() -> void: close_requested.emit())
	visible = false


## Human-readable preview only. Main independently checks eligibility on engage.
func present_ordinary_preview(resources: Dictionary, roster: Array,
		equipment_names: Array[String], entry_available: bool,
		arena_summary: String = "战场来源待核验") -> void:
	_status.text = "迎战来源可用；关闭后可在热点发起实时战斗。" if entry_available else \
		"此构筑的迎战支持尚未开放；当前进度已保留。"
	var lines: Array[String] = [
		"陈羽当前气血 %d/%d  ·  内力 %d/%d" % [resources["hp"], resources["hp_max"],
			resources["qi"], resources["qi_cap"]],
		"已装备：%s" % ("、".join(equipment_names) if not equipment_names.is_empty() else "无"),
		"对阵：",
	]
	for row_value: Variant in roster:
		var row: Dictionary = row_value
		lines.append("  %s · 气血 %d" % [row["display_name"], row["hp"]])
	lines.append(arena_summary)
	lines.append("实时移动与出招；暂停时选择武学并排列牌序。")
	lines.append("本页只供查看，关闭后仍需主动迎战。")
	_facts.text = "\n".join(lines)
	visible = true
	_close.grab_focus()


func present_inspection(inspection: Dictionary) -> void:
	var safe := inspection.duplicate(true)
	var valid := bool(safe.get("ok", false))
	_status.text = "来源装配已核验；实时入口未开放" if valid else \
		"来源核验失败；实时入口未开放"
	if not valid:
		_facts.text = String(safe.get("diagnostic", "无法检查当前遭遇"))
	else:
		var resources: Dictionary = safe["player_resources"]
		var lines: Array[String] = [
			"地点 %s  ·  触发 %s" % [safe["tile_id"], safe["trigger_id"]],
			"遭遇 %s  ·  地形 %s" % [safe["encounter_id"], safe["topology_id"]],
			"来源模板 %s  ·  本次装配 %s  ·  地形 %s" % [
				String(safe["template_hash"]).left(10), String(safe["setup_hash"]).left(10),
				String(safe["arena_hash"]).left(10)],
			"实时格点 %s  ·  中央通口/双墓标 %s" % [
				String(safe["authored_topology_id"]),
				String(safe["authored_arena_hash"]).left(10)],
			"陈羽当前气血 %d/%d  ·  内力 %d/%d" % [resources["hp"], resources["hp_max"],
				resources["qi"], resources["qi_cap"]],
			"当前内力来自世界存档，未计入旧战斗装配哈希。",
		]
		var equipment: Array = safe["equipped"]
		var items: Array[String] = []
		for row_value: Variant in equipment:
			var row: Dictionary = row_value
			items.append("%s=%s" % [row["slot"], row["item_id"]])
		lines.append("已装备：%s" % ("、".join(items) if not items.is_empty() else "无"))
		lines.append("来源名册：")
		for row_value: Variant in safe["roster"]:
			var row: Dictionary = row_value
			lines.append("  %s · %s · %s · %s · HP %d" % [row["unit_id"],
				row["display_name"], row["character_id"], row["loadout_id"], row["hp"]])
		var profiles: Array = safe.get("source_profiles", [])
		if profiles.size() == 3:
			var robber_a: Dictionary = profiles[1]
			var robber_b: Dictionary = profiles[2]
			var slots_a: Array = robber_a.get("slots", [])
			var slots_b: Array = robber_b.get("slots", [])
			if slots_a.size() == 1 and slots_b.size() == 1:
				var skill_a: Dictionary = slots_a[0]
				var skill_b: Dictionary = slots_b[0]
				var skill_names := String(skill_a.get("display_name", ""))
				if skill_names != String(skill_b.get("display_name", "")):
					skill_names += "、%s" % String(skill_b.get("display_name", ""))
				var target_label := "来源目标规则不同"
				if String(skill_a.get("target_rule", "")) == "nearest_enemy" \
						and String(skill_b.get("target_rule", "")) == "nearest_enemy":
					target_label = "就近敌人"
				lines.append("敌招：甲乙 %s／%s · 回气 %d／%d" % [
					skill_names, target_label,
					int(robber_a.get("qi_regen", 0)), int(robber_b.get("qi_regen", 0))])
		lines.append("实时阻碍：")
		for row_value: Variant in safe["blockers"]:
			lines.append("  · %s" % String((row_value as Dictionary)["detail"]))
		_facts.text = "\n".join(lines)
	visible = true
	_close.grab_focus()


func _unhandled_input(event: InputEvent) -> void:
	# Godot sends joypad events through the general hook, not the key hook.
	if event is InputEventJoypadButton:
		_unhandled_key_input(event)


func _unhandled_key_input(event: InputEvent) -> void:
	if not is_visible_in_tree() or is_queued_for_deletion():
		return
	# Exploration owns physical pad bindings locally; Menu removes its temporary
	# ui_cancel mapping on exit. Do not depend on that former screen's InputMap.
	var pad_back: bool = event is InputEventJoypadButton \
		and event.button_index == JOY_BUTTON_B and event.pressed
	if pad_back or event.is_action_pressed("ui_cancel"):
		get_viewport().set_input_as_handled()
		close_requested.emit()
