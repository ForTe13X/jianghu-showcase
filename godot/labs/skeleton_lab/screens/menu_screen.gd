class_name SkeletonMenuScreen
extends SkeletonScreen
## Main supplies a read-only save projection; this view emits intents only.
## The title shell and its modals never inspect disk or construct a world.

signal training_requested(training_id: String)

const TRAINING_IDS := ["causeway", "group", "indoor"]

@onready var _new_game: Button = %NewGame
@onready var _continue: Button = %Continue
@onready var _resume_rt: Button = %ResumeRt
@onready var _world: Button = %World
@onready var _quit: Button = %Quit
@onready var _training: Button = %Training
@onready var _help_button: Button = %HelpButton
@onready var _summary: Label = %SaveSummary
@onready var _first_step_fresh: Label = %FirstStepFresh
@onready var _first_step_save: Label = %FirstStepSave
@onready var _first_step_completed: Label = %FirstStepCompleted
@onready var _first_step_dead_end: Label = %FirstStepDeadEnd
@onready var _first_step_pending: Label = %FirstStepPending
@onready var _unsupported_save: Label = %UnsupportedSave
@onready var _unreadable_save: Label = %UnreadableSave
@onready var _overlay: Control = %ModalOverlay
@onready var _confirm_panel: VBoxContainer = %NewJourneyConfirm
@onready var _training_panel: VBoxContainer = %TrainingPanel
@onready var _help_panel: VBoxContainer = %HelpPanel
@onready var _confirm_new_journey: Button = %ConfirmNewJourney
@onready var _cancel_new_journey: Button = %CancelNewJourney
@onready var _close_training: Button = %CloseTraining
@onready var _close_help: Button = %CloseHelpButton
@onready var _causeway: Button = %RealtimeButton
@onready var _group: Button = %GroupTrialButton
@onready var _indoor: Button = %IndoorTrialButton

var _has_save := false
var _save_files_present := false
var _save_unreadable := false
var _save_summary := ""
var _completed := false
var _dead_end := false
var _pending_rt_attempt := false
var _pending_rt_resume_available := false
var _pending_rt_recovery_failed := false
var _unsupported_save_version := 0
var _confirmation_open := false
var _active_modal := ""
var _owned_controller_events: Array[Dictionary] = []


func enter(context: Dictionary) -> void:
	_has_save = bool(context.get("has_save", false))
	_save_files_present = _has_save or bool(context.get("save_files_present", false))
	_save_unreadable = _save_files_present and not _has_save \
		and bool(context.get("save_unreadable", false))
	_save_summary = String(context.get("save_summary", ""))
	_completed = _has_save and bool(context.get("completed", false))
	_dead_end = _has_save and bool(context.get("dead_end", false))
	_pending_rt_attempt = bool(context.get("pending_rt_attempt", false))
	_pending_rt_resume_available = _pending_rt_attempt and bool(
		context.get("pending_rt_resume_available", false))
	_pending_rt_recovery_failed = _pending_rt_attempt and bool(
		context.get("pending_rt_recovery_failed", false))
	_unsupported_save_version = int(context.get("unsupported_save_version", 0))


func _ready() -> void:
	_register_controller_button("ui_accept", JOY_BUTTON_A)
	_register_controller_button("ui_cancel", JOY_BUTTON_B)
	_new_game.pressed.connect(_on_new_game_pressed)
	_continue.pressed.connect(_on_continue_pressed)
	_resume_rt.pressed.connect(_on_resume_rt_pressed)
	_world.pressed.connect(_on_world_pressed)
	_quit.pressed.connect(_on_quit_pressed)
	_training.pressed.connect(show_training)
	_help_button.pressed.connect(show_help)
	_confirm_new_journey.pressed.connect(_on_confirm_new_journey_pressed)
	_cancel_new_journey.pressed.connect(_on_cancel_new_journey_pressed)
	_close_training.pressed.connect(_close_modal)
	_close_help.pressed.connect(_close_modal)
	_causeway.pressed.connect(func() -> void: request_training("causeway"))
	_group.pressed.connect(func() -> void: request_training("group"))
	_indoor.pressed.connect(func() -> void: request_training("indoor"))
	_configure_variant()


func _exit_tree() -> void:
	for added in _owned_controller_events:
		var action_name := String(added["action"])
		if InputMap.has_action(action_name):
			InputMap.action_erase_event(action_name, added["event"])
	_owned_controller_events.clear()


func _register_controller_button(action_name: String, button_index: int) -> void:
	if not InputMap.has_action(action_name):
		return
	var event := InputEventJoypadButton.new()
	event.device = -1
	event.button_index = button_index as JoyButton
	if InputMap.action_has_event(action_name, event):
		return
	InputMap.action_add_event(action_name, event)
	_owned_controller_events.append({"action": action_name, "event": event})


func _configure_variant() -> void:
	_confirmation_open = false
	_active_modal = ""
	_overlay.hide()
	for panel in [_confirm_panel, _training_panel, _help_panel]:
		(panel as Control).hide()
	for button in _modal_buttons():
		button.focus_mode = Control.FOCUS_NONE
		button.disabled = false
	var unsupported := _unsupported_save_version > 0
	var ordinary := _has_save and not _completed and not _dead_end
	_continue.visible = ordinary and not unsupported and not _pending_rt_attempt
	_world.visible = _has_save and (_completed or _dead_end) \
		and not unsupported and not _pending_rt_attempt
	_resume_rt.visible = _pending_rt_resume_available
	_new_game.visible = not unsupported and not _pending_rt_attempt and not _save_unreadable
	_training.visible = not unsupported and not _pending_rt_attempt
	_help_button.visible = not unsupported and not _pending_rt_attempt
	_quit.show()
	_first_step_fresh.visible = not _has_save and not _save_unreadable \
		and not unsupported and not _pending_rt_attempt
	_first_step_save.visible = ordinary and not unsupported and not _pending_rt_attempt
	_first_step_completed.visible = _has_save and _completed and not _dead_end \
		and not unsupported and not _pending_rt_attempt
	_first_step_dead_end.visible = _has_save and _dead_end \
		and not unsupported and not _pending_rt_attempt
	_first_step_pending.visible = _pending_rt_attempt
	_unsupported_save.visible = unsupported and not _pending_rt_attempt
	_unreadable_save.visible = _save_unreadable and not unsupported and not _pending_rt_attempt
	_first_step_pending.text = %PendingRecoveryFailedCopy.text \
		if _pending_rt_recovery_failed else (
			%PendingRecoveryReadyCopy.text if _pending_rt_resume_available \
			else %PendingRecoveryDefaultCopy.text)
	_unsupported_save.text = %UnsupportedSaveCopy.text % _unsupported_save_version
	_new_game.text = %SaveNewGameCopy.text if _save_files_present else %FreshNewGameCopy.text
	_world.text = %DeadEndWorldCopy.text if _dead_end else %CompletedWorldCopy.text
	_summary.visible = _has_save and not unsupported and not _pending_rt_attempt
	_summary.text = _save_summary if not _save_summary.is_empty() else %SavedSummaryCopy.text
	%ConfirmDescription.text = %SavedConfirmCopy.text
	var focus_order: Array[Button] = []
	if _pending_rt_attempt or unsupported:
		if _pending_rt_resume_available:
			focus_order.append(_resume_rt)
	elif _save_unreadable:
		focus_order = [_training, _help_button]
	elif _dead_end:
		focus_order = [_new_game, _world, _training, _help_button]
	elif _completed:
		focus_order = [_world, _new_game, _training, _help_button]
	elif _has_save:
		focus_order = [_continue, _new_game, _training, _help_button]
	else:
		focus_order = [_new_game, _training, _help_button]
	focus_order.append(_quit)
	for button in _main_buttons():
		button.focus_mode = Control.FOCUS_ALL if button.visible else Control.FOCUS_NONE
		button.disabled = false
	_set_focus_cycle(focus_order)
	focus_order[0].grab_focus()


func _main_buttons() -> Array[Button]:
	return [_world, _continue, _resume_rt, _new_game, _training, _help_button, _quit]


func _modal_buttons() -> Array[Button]:
	return [_confirm_new_journey, _cancel_new_journey, _causeway, _group, _indoor,
		_close_training, _close_help]


func _set_focus_cycle(buttons: Array[Button]) -> void:
	for index in range(buttons.size()):
		var button := buttons[index]
		var previous := buttons[(index - 1 + buttons.size()) % buttons.size()]
		var next := buttons[(index + 1) % buttons.size()]
		button.focus_previous = button.get_path_to(previous)
		button.focus_next = button.get_path_to(next)
		button.focus_neighbor_top = button.get_path_to(previous)
		button.focus_neighbor_bottom = button.get_path_to(next)
		button.focus_neighbor_left = button.get_path_to(previous)
		button.focus_neighbor_right = button.get_path_to(next)


func _unhandled_input(event: InputEvent) -> void:
	if event.is_echo():
		return
	if not _active_modal.is_empty():
		if event.is_action_pressed("ui_cancel"):
			_close_modal()
			get_viewport().set_input_as_handled()
		return
	if event is InputEventJoypadButton and event.pressed \
			and event.button_index == JOY_BUTTON_START:
		var focused := get_viewport().gui_get_focus_owner()
		if focused is Button and focused in _main_buttons() \
				and focused.is_visible_in_tree() and not (focused as Button).disabled:
			(focused as Button).pressed.emit()
			get_viewport().set_input_as_handled()


func _ordinary_intent_allowed() -> bool:
	return not _pending_rt_attempt and _unsupported_save_version <= 0 \
		and _active_modal.is_empty()


func _on_new_game_pressed() -> void:
	if not _ordinary_intent_allowed() or _save_unreadable:
		return
	if not _save_files_present:
		SkeletonPresentationAudio.play(self, "confirm")
		new_game_requested.emit()
		return
	_open_new_journey_confirmation()


func _open_new_journey_confirmation() -> void:
	_confirmation_open = true
	_open_modal("new", _confirm_panel, [_cancel_new_journey, _confirm_new_journey])


func _open_modal(modal_id: String, panel: Control, buttons: Array[Button]) -> void:
	_active_modal = modal_id
	_overlay.show()
	panel.show()
	for button in _main_buttons():
		button.focus_mode = Control.FOCUS_NONE
		button.disabled = true
	for button in buttons:
		button.focus_mode = Control.FOCUS_ALL
	_set_focus_cycle(buttons)
	buttons[0].grab_focus()


func _close_modal() -> void:
	var previous := _active_modal
	if previous.is_empty():
		return
	_configure_variant()
	if previous == "new":
		_new_game.grab_focus()
	elif previous == "training":
		_training.grab_focus()
	else:
		_help_button.grab_focus()


func _on_cancel_new_journey_pressed() -> void:
	if _confirmation_open and _active_modal == "new":
		_close_modal()


func _on_confirm_new_journey_pressed() -> void:
	if not _confirmation_open or _active_modal != "new":
		return
	# Retire the local request before the host can synchronously replace this view.
	_confirmation_open = false
	_confirm_new_journey.disabled = true
	_confirm_new_journey.focus_mode = Control.FOCUS_NONE
	_cancel_new_journey.focus_mode = Control.FOCUS_NONE
	SkeletonPresentationAudio.play(self, "confirm")
	new_game_requested.emit()


func _on_continue_pressed() -> void:
	if not _ordinary_intent_allowed() or not _has_save or _dead_end or _completed:
		return
	SkeletonPresentationAudio.play(self, "confirm")
	continue_requested.emit()


func _on_resume_rt_pressed() -> void:
	if not _pending_rt_attempt or not _pending_rt_resume_available \
			or not _active_modal.is_empty():
		return
	SkeletonPresentationAudio.play(self, "confirm")
	resume_rt_requested.emit()


func _on_world_pressed() -> void:
	# Retain the existing ordinary-world intent for compatibility callers; only
	# completed/dead-end saves expose a separate visible World action.
	if not _ordinary_intent_allowed() or not _has_save:
		return
	SkeletonPresentationAudio.play(self, "confirm")
	world_requested.emit()


func show_training() -> void:
	if _ordinary_intent_allowed():
		_open_modal("training", _training_panel, [_causeway, _group, _indoor, _close_training])


func request_training(training_id: String) -> bool:
	if _pending_rt_attempt or _unsupported_save_version > 0 \
			or _active_modal != "training" or training_id not in TRAINING_IDS:
		return false
	# Main independently allowlists and authorizes the route. No world is created.
	training_requested.emit(training_id)
	return true


func show_help() -> void:
	if _ordinary_intent_allowed():
		_open_modal("help", _help_panel, [_close_help])


func _on_quit_pressed() -> void:
	if _active_modal.is_empty():
		quit_requested.emit()
