extends Control
## Verify the production menu scene in all five menu states at native display size.

const MENU: PackedScene = preload("res://labs/skeleton_lab/screens/menu_screen.tscn")
const OUTPUT_DIR := "res://docs/design/art_trials/menu_layout_v1/"


func _ready() -> void:
	_run()


func _run() -> void:
	var contexts := [
		{"name": "fresh", "context": {"has_save": false}},
		{"name": "save", "context": {"has_save": true}},
		{"name": "completed", "context": {"has_save": true, "completed": true}},
		{"name": "dead_end", "context": {"has_save": true, "dead_end": true}},
		{"name": "confirm", "context": {"has_save": true}, "confirm": true},
	]
	for item in contexts:
		var menu := MENU.instantiate() as SkeletonMenuScreen
		menu.enter(item["context"])
		add_child(menu)
		if bool(item.get("confirm", false)):
			(menu.get_node("%NewGame") as Button).pressed.emit()
		for frame in 5:
			await get_tree().process_frame
		await RenderingServer.frame_post_draw
		var output: String = OUTPUT_DIR + String(item["name"]) + "_normal_1280x720.png"
		if get_viewport().get_texture().get_image().save_png(output) != OK:
			push_error("Menu normal screenshot failed: " + output)
			get_tree().quit(1)
			return
		print("Menu normal captured: ", output)
		remove_child(menu)
		menu.queue_free()
	get_tree().quit()
