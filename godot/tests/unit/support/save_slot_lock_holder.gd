extends SceneTree
## Child process fixture for the SaveManager cross-process lock regression.

const SaveManager := preload("res://core/save_manager.gd")
const HOLD_LIMIT_MSEC := 15000


func _initialize() -> void:
	var args := OS.get_cmdline_user_args()
	if args.size() != 3:
		quit(2)
		return
	var slot_dir := String(args[0])
	var ready_path := String(args[1])
	var release_path := String(args[2])
	var lock_path := SaveManager._acquire_write_lock(slot_dir)
	if lock_path.is_empty():
		_write_text(ready_path, "lock acquisition failed")
		quit(3)
		return
	if not _write_text(ready_path, str(OS.get_process_id())):
		SaveManager._release_write_lock(lock_path)
		quit(4)
		return
	var deadline := Time.get_ticks_msec() + HOLD_LIMIT_MSEC
	while not FileAccess.file_exists(release_path) and Time.get_ticks_msec() < deadline:
		OS.delay_msec(10)
	SaveManager._release_write_lock(lock_path)
	quit(0)


func _write_text(path: String, value: String) -> bool:
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		return false
	file.store_string(value)
	file.flush()
	file.close()
	return true
