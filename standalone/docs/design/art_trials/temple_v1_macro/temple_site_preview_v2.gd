extends Node2D
## Short static capture driver; the composed site scene remains independently playable.


func _ready() -> void:
	for _frame in 8:
		await get_tree().process_frame
	get_tree().quit()
