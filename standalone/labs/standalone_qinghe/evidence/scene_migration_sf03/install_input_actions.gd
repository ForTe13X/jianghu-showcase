extends SceneTree

func _initialize() -> void:
	var names := ["move_left", "move_right", "move_up", "move_down"]
	var sources := ["ui_left", "ui_right", "ui_up", "ui_down"]
	var wasm := [KEY_A, KEY_D, KEY_W, KEY_S]
	for index in names.size():
		var events: Array[InputEvent] = []
		for source_event in InputMap.action_get_events(sources[index]):
			events.append(source_event.duplicate())
		var physical := InputEventKey.new()
		physical.physical_keycode = wasm[index]
		events.append(physical)
		ProjectSettings.set_setting("input/" + names[index], {"deadzone": 0.2, "events": events})
	var interact := InputEventKey.new()
	interact.physical_keycode = KEY_E
	ProjectSettings.set_setting("input/interact", {"deadzone": 0.2, "events": [interact]})
	var error := ProjectSettings.save()
	print("INPUT_ACTIONS_SAVE ", error, " move actions=4 interact=E ui_event_sources=4")
	quit(1 if error != OK else 0)
