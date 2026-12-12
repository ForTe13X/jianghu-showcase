class_name RtCombatantView
extends PanelContainer
## Disposable display projection; owns a deep copy and has no rule authority.

var preview_facts: Dictionary = {}

@onready var name_label: Label = %NameLabel
@onready var role_label: Label = %RoleLabel
@onready var vitals_label: Label = %VitalsLabel
@onready var identity_label: Label = %IdentityLabel


func present_actor(actor_facts: Dictionary) -> void:
	preview_facts = actor_facts.duplicate(true)
	_refresh_labels()


func _refresh_labels() -> void:
	if not is_node_ready() or preview_facts.is_empty():
		return
	var stats: Dictionary = preview_facts.get("stats", {})
	var is_player: bool = preview_facts.get("side", "") == "player"
	name_label.text = "PLAYER / 主角" if is_player else "OPPONENT / 对手"
	name_label.add_theme_color_override("font_color", Color("#76d7c4") if is_player else Color("#f2a16b"))
	role_label.text = "PLAYER CHARACTER" if is_player else "NPC PREVIEW"
	vitals_label.text = "HP  %d / %d     QI  %d / %d     POISE  %d / %d" % [
		int(stats.get("hp", 0)), int(stats.get("hp_max", 0)),
		int(stats.get("qi", 0)), int(stats.get("qi_max", 0)),
		int(stats.get("poise", 0)), int(stats.get("poise_max", 0))]
	var cell: Array = preview_facts.get("cell", [preview_facts.get("cell_x", 0), preview_facts.get("cell_y", 0)])
	var actor_state := "DOWNED" if bool(preview_facts.get("is_downed", false)) else \
		("ESCAPED" if bool(preview_facts.get("is_escaped", false)) else \
		String(preview_facts.get("action_phase", preview_facts.get("control_mode", "—"))).to_upper())
	var escape_progress := int(preview_facts.get("escape_progress", 0))
	var root_remaining: int = maxi(0, int(preview_facts.get("root_until_tick", 0)) \
		- int(preview_facts.get("combat_tick", 0)))
	var root_line := "\nROOTED %d TICKS" % root_remaining if root_remaining > 0 else ""
	identity_label.text = "ACTOR  %s\nCELL   %s\nSTATE  %s%s%s" % [
		String(preview_facts.get("display_name", preview_facts.get("unit_id", "—"))),
		str(cell),
		actor_state, root_line,
		"\nESCAPE %d/90" % escape_progress if escape_progress > 0 else ""]
