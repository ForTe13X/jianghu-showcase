extends "res://labs/combat_rt_lab/presentation/escort_depth_session.gd"
## World-owned D01 presentation. The host supplies source content and owns saves/loot.

const D01Hud = preload("res://labs/combat_rt_lab/presentation/d01_world_hud.gd")
const D01_DIRECTORY := "res://labs/combat_rt_lab/data/rt_d01_mass_grave_source_v1"
const D01_SCENARIOS := ["rt.scenario.d01_mass_grave_source_baseline_v1",
	"rt.scenario.d01_mass_grave_source_sword_v1"]
const D01_LARGE_DIRECTORY := "res://labs/combat_rt_lab/data/rt_d01_mass_grave_source_v2"
const D01_LARGE_SCENARIOS := ["rt.scenario.d01_mass_grave_source_baseline_v2",
	"rt.scenario.d01_mass_grave_source_sword_v2"]
const D01_RICH_DIRECTORY := "res://labs/combat_rt_lab/data/rt_d01_mass_grave_source_v3"
const D01_RICH_SCENARIOS := ["rt.scenario.d01_mass_grave_source_v3"]
var _d01_ready := false
var _d01_clip: Control
var _d01_layout_size := Vector2.ZERO
var _d01_layout_draft_open := false


func _ready() -> void:
	# A world view cannot silently begin a detached template or lab fixture.
	var directory := String(_pending_entry.get("content_directory", ""))
	var scenario := String(_pending_entry.get("scenario_id", ""))
	var source_supported := (directory == D01_DIRECTORY and scenario in D01_SCENARIOS) \
		or (directory == D01_LARGE_DIRECTORY and scenario in D01_LARGE_SCENARIOS) \
		or (directory == D01_RICH_DIRECTORY and scenario in D01_RICH_SCENARIOS)
	if not _pending_entry_configured or not _materialized_pending_configured \
			or not source_supported \
			or String(_pending_entry.get("player_actor_id", "")) != "player":
		_reject_pending_entry("D01 world presentation requires its host's materialized source entry")
		set_physics_process(false)
		return
	super._ready()
	remove_child(room_hud)
	room_hud.queue_free()
	room_hud = D01Hud.new()
	room_hud.name = "D01WorldHud"
	add_child(room_hud)
	room_hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	room_hud.z_index = 5
	_d01_clip = Control.new()
	_d01_clip.name = "D01BattleViewport"
	_d01_clip.clip_contents = true
	_d01_clip.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_d01_clip)
	board_view.canvas.reparent(_d01_clip)
	resized.connect(_layout_d01_viewport)
	_d01_ready = true
	_layout_d01_viewport()
	_refresh()


## This partition clips actual draw commands; it does not resize source cells.
func _layout_d01_viewport() -> void:
	if not _d01_ready: return
	if size == _d01_layout_size and draft_panel.visible == _d01_layout_draft_open: return
	_d01_layout_size = size
	_d01_layout_draft_open = draft_panel.visible
	var safe := Rect2(Vector2.ZERO, size)
	if draft_panel.visible: safe = chip_draft_layout(size, safe)["board_rect"]
	_d01_clip.position = safe.position
	_d01_clip.size = safe.size
	board_view.canvas.call("configure_live_viewport", Rect2(Vector2.ZERO, safe.size), size)


func _layout_room_draft() -> void:
	_room_draft_layout_pending = false
	if not _room_built or not _d01_ready: return
	_fit_chip_draft(Rect2(Vector2.ZERO, size))


func _refresh() -> void:
	super._refresh()
	if not _d01_ready or state.is_empty():
		return
	_layout_d01_viewport()
	board_view.hide()
	board_view.canvas.show()
	board_view.canvas.modulate = Color.WHITE
	# Preserve exact technical diagnostics in the inherited session/host. The
	# compact player-facing skin supplies the actual recovery action in Chinese.
	var retry_copy := "进度尚未保存；按暂停键重试。" if _checkpoint_failed else \
		"结算暂未保存；按返回重试。" if not _host_retry_diagnostic.is_empty() else ""
	room_hud.call("present_host_state", _settlement_receipt, retry_copy)
	var factor := maxf(0.5, minf(size.x / 640.0, size.y / 360.0))
	_room_pause.position = Vector2(size.x - 106 * factor, 62 * factor)
	_room_pause.size = Vector2(98, 23) * factor
	_room_exit.position = Vector2(size.x - 106 * factor,
		(62 if _is_terminal_drained(state) else 89) * factor)
	_room_exit.size = Vector2(98, 23) * factor
