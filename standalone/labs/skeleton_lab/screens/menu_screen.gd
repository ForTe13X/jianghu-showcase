class_name SkeletonMenuScreen
extends SkeletonScreen
## 主菜单（W0-a：新游戏/退出；W0-c：继续）。屏只发意图信号，不认识 SaveManager、不持有 state。
##
## **「继续」按存档存在与否显隐，不放灰按钮**：walking skeleton 的价值是"它一直真的能跑"，摆一个
## 按不动的按钮就是开始骗自己。有档才显示 —— 这也是 W0-c 存档生效的**肉眼证据**（开一局返回，
## 继续从无到有）。has_save 由 Main 经 enter 下推（菜单不自己查盘）。
##
## **按钮文案为什么长（D-15 / R10-11）**：入口差别全在**后果**上，而后果必须在按下前可见。
##   · **无档新游戏**：开一局新的（满血、第 0 天、出生 tile），直接进入清河镇；
##   · **普通存档继续**：读档并按存档落位进入 Town/World，不自动开战、不改战绩；
##   · **有档世界/继续游历**：只读档回世界，**不打仗**；
##   · **有档开启新旅程**：先开本屏局部的 cancel-first 确认，只有明确 Confirm 才发既有
##     `new_game_requested`。Cancel 不发 Main 信号，不碰 state/save。
## 文案只准进 `.tscn` 的 `text`（缺字门只扫得到这里与 battle_log 的 const 表），故写在场景里而
## 不是这里拼串。R10-11 没有新增屏幕、信号或状态键；确认层只是菜单的一种瞬态视图。

@onready var _new_game: Button = %NewGame
@onready var _continue: Button = %Continue
@onready var _world: Button = %World
@onready var _quit: Button = %Quit
@onready var _first_step_fresh: Label = %FirstStepFresh
@onready var _first_step_save: Label = %FirstStepSave
@onready var _first_step_completed: Label = %FirstStepCompleted
@onready var _first_step_dead_end: Label = %FirstStepDeadEnd
@onready var _fresh_new_game_copy: Label = %FreshNewGameCopy
@onready var _save_new_game_copy: Label = %SaveNewGameCopy
@onready var _save_world_copy: Label = %SaveWorldCopy
@onready var _completed_world_copy: Label = %CompletedWorldCopy
@onready var _dead_end_world_copy: Label = %DeadEndWorldCopy
@onready var _confirm_panel: VBoxContainer = %NewJourneyConfirm
@onready var _confirm_new_journey: Button = %ConfirmNewJourney
@onready var _cancel_new_journey: Button = %CancelNewJourney

var _has_save: bool = false
var _completed: bool = false
var _dead_end: bool = false
var _confirmation_open: bool = false


func enter(context: Dictionary) -> void:
	_has_save = bool(context.get("has_save", false))
	# A completion/dead-end bit without a valid save is an impossible context.
	# Fail closed to the ordinary fresh variant instead of inventing a journey.
	_completed = _has_save and bool(context.get("completed", false))
	_dead_end = _has_save and bool(context.get("dead_end", false))


func _ready() -> void:
	_new_game.pressed.connect(_on_new_game_pressed)
	_continue.pressed.connect(_on_continue_pressed)
	_world.pressed.connect(_on_world_pressed)
	_quit.pressed.connect(_on_quit_pressed)
	_confirm_new_journey.pressed.connect(_on_confirm_new_journey_pressed)
	_cancel_new_journey.pressed.connect(_on_cancel_new_journey_pressed)
	_configure_variant()


## R10-07 fresh/save 入口；R10-11 再消费 Main 下推的瞬态 `completed` / `dead_end` 投影。
## 菜单仍不读盘、不读 GameState、不重算 boss 或可行动判据。优先级是 dead-end > completed > ordinary
## save；fresh 隐藏 World，避免退化路径绕过说明卡指定的新游戏起点。全部中文来自 `.tscn text`。
func _configure_variant() -> void:
	_confirmation_open = false
	_confirm_panel.visible = false
	_confirm_new_journey.focus_mode = Control.FOCUS_NONE
	_cancel_new_journey.focus_mode = Control.FOCUS_NONE

	var ordinary_save: bool = _has_save and not _dead_end and not _completed
	_continue.visible = ordinary_save
	_world.visible = _has_save
	_new_game.visible = true
	_quit.visible = true
	_first_step_fresh.visible = not _has_save
	_first_step_save.visible = ordinary_save
	_first_step_completed.visible = _has_save and _completed and not _dead_end
	_first_step_dead_end.visible = _has_save and _dead_end
	_new_game.text = _save_new_game_copy.text if _has_save else _fresh_new_game_copy.text
	_world.text = _dead_end_world_copy.text if _dead_end else (
		_completed_world_copy.text if _completed else _save_world_copy.text)
	_continue.focus_mode = Control.FOCUS_ALL if ordinary_save else Control.FOCUS_NONE
	_world.focus_mode = Control.FOCUS_ALL if _has_save else Control.FOCUS_NONE
	_new_game.focus_mode = Control.FOCUS_ALL
	_quit.focus_mode = Control.FOCUS_ALL

	var focus_order: Array[Button] = [_new_game, _quit]
	if _dead_end:
		focus_order = [_new_game, _world, _quit]
	elif _completed:
		focus_order = [_world, _new_game, _quit]
	elif _has_save:
		focus_order = [_world, _continue, _new_game, _quit]
	_set_focus_cycle(focus_order)
	focus_order[0].grab_focus()


## Tab / Shift+Tab 与上下方向键共用同一条显式闭环；隐藏按钮不在数组里，也已被设为 FOCUS_NONE。
## 不依赖 Godot 据几何猜邻居，否则下一次调两栏宽度就可能静默改变键盘顺序。
func _set_focus_cycle(buttons: Array[Button]) -> void:
	for i in range(buttons.size()):
		var button: Button = buttons[i]
		var previous: Button = buttons[(i - 1 + buttons.size()) % buttons.size()]
		var next: Button = buttons[(i + 1) % buttons.size()]
		button.focus_previous = button.get_path_to(previous)
		button.focus_next = button.get_path_to(next)
		button.focus_neighbor_top = button.get_path_to(previous)
		button.focus_neighbor_bottom = button.get_path_to(next)


func _on_new_game_pressed() -> void:
	if not _has_save:
		SkeletonPresentationAudio.play(self, "confirm")
		new_game_requested.emit()
		return
	_open_new_journey_confirmation()


## Saved journeys require a local, cancel-first confirmation. No Main-facing
## signal is emitted until the explicit confirm button is pressed.
func _open_new_journey_confirmation() -> void:
	_confirmation_open = true
	for button in [_world, _continue, _new_game, _quit]:
		(button as Button).visible = false
		(button as Button).focus_mode = Control.FOCUS_NONE
	_confirm_panel.visible = true
	_confirm_new_journey.focus_mode = Control.FOCUS_ALL
	_cancel_new_journey.focus_mode = Control.FOCUS_ALL
	_set_focus_cycle([_cancel_new_journey, _confirm_new_journey])
	_cancel_new_journey.grab_focus()


func _on_cancel_new_journey_pressed() -> void:
	if not _confirmation_open:
		return
	_configure_variant()
	_new_game.grab_focus()


func _on_confirm_new_journey_pressed() -> void:
	if not _confirmation_open:
		return
	# Close the local gate before emitting so a duplicate pressed signal cannot
	# submit twice while Main is replacing this screen.
	_confirmation_open = false
	_confirm_new_journey.focus_mode = Control.FOCUS_NONE
	_cancel_new_journey.focus_mode = Control.FOCUS_NONE
	SkeletonPresentationAudio.play(self, "confirm")
	new_game_requested.emit()


func _on_continue_pressed() -> void:
	SkeletonPresentationAudio.play(self, "confirm")
	continue_requested.emit()


## WT7a：有档时的世界屏入口。R10-07 起 fresh variant 隐藏它；普通存档、完成态与死局态都保留，
## 只是文案按瞬态投影改口。按下仍只发既有意图，不在菜单里载入或改写存档。
func _on_world_pressed() -> void:
	SkeletonPresentationAudio.play(self, "confirm")
	world_requested.emit()


func _on_quit_pressed() -> void:
	quit_requested.emit()
