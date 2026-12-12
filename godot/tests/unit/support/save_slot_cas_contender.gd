extends SceneTree
## Separate-process contender for one compare-and-save after a dead lock.

const SaveManager := preload("res://core/save_manager.gd")
const WAIT_LIMIT_MSEC := 15000


func _initialize() -> void:
	var args := OS.get_cmdline_user_args()
	if args.size() != 6:
		quit(2)
		return
	var slot_dir := String(args[0])
	var ready_path := String(args[1])
	var start_path := String(args[2])
	var result_path := String(args[3])
	var expected_hash := String(args[4])
	var value := int(args[5])
	if not _write_text(ready_path, str(OS.get_process_id())):
		quit(3)
		return
	var deadline := Time.get_ticks_msec() + WAIT_LIMIT_MSEC
	while not FileAccess.file_exists(start_path) and Time.get_ticks_msec() < deadline:
		OS.delay_msec(5)
	if not FileAccess.file_exists(start_path):
		quit(4)
		return
	var accepted := SaveManager.save_if_latest_matches(slot_dir, expected_hash, {"n": value})
	if not _write_text(result_path, JSON.stringify({"pid": OS.get_process_id(),
			"accepted": accepted, "value": value})):
		quit(5)
		return
	quit(0)


func _write_text(path: String, value: String) -> bool:
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		return false
	file.store_string(value)
	file.flush()
	file.close()
	return true
