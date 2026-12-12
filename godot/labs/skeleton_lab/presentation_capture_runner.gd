extends SceneTree
## Opt-in raw audio harness for the real product entry scene.
##
## This script deliberately owns no gameplay route: it loads `main.tscn`, starts a Master-bus
## AudioEffectRecord before the Main node is added, optionally writes a ready marker, then exits
## after an explicit frame bound or optional post-ready monotonic duration. External input
## tooling drives the ordinary visible UI.

const MAX_FRAMES: int = 36000
const MAX_DURATION_MS: int = 600000
const EXIT_USAGE: int = 2
const EXIT_CAPTURE: int = 1
const MAIN_SCENE_PATH := "res://labs/skeleton_lab/main.tscn"

var _spec: Dictionary = {}
var _frame: int = 0
var _record_effect: AudioEffectRecord = null
var _record_bus: int = -1
var _record_effect_index: int = -1
var _main: Node = null
var _ready_written := false
var _main_loaded := false
var _ready_monotonic_ms: int = -1
var _aborted := false


func _initialize() -> void:
	_spec = parse_args(OS.get_cmdline_user_args())
	if not String(_spec.get("error", "")).is_empty():
		_aborted = true
		_print_usage(String(_spec["error"]))
		quit(EXIT_USAGE)
		return
	if bool(_spec.get("help", false)):
		_aborted = true
		_print_usage("")
		quit(0)
		return
	if not String(_spec.get("stop_file", "")).is_empty() and FileAccess.file_exists(String(_spec["stop_file"])):
		_aborted = true
		_print_usage("--stop-file 已存在，拒绝使用陈旧 sentinel")
		quit(EXIT_USAGE)
		return
	var capture_error: String = _start_recording(String(_spec["audio_out"]))
	if not capture_error.is_empty():
		_quit_failure("audio_start", capture_error, -1, false)
		return
	var scene: PackedScene = load(MAIN_SCENE_PATH) as PackedScene
	if scene == null:
		_quit_failure("main_load", "无法加载真实 Main 场景", -1, true)
		return
	_main = scene.instantiate()
	root.add_child(_main)
	_main_loaded = true
	_ready_written = String(_spec.get("ready_file", "")).is_empty()


func _process(_delta: float) -> bool:
	if _aborted:
		return true
	_frame += 1
	if not _ready_written and not String(_spec.get("ready_file", "")).is_empty():
		var ready_error: String = _write_ready_marker(String(_spec["ready_file"]))
		if not ready_error.is_empty():
			_quit_failure("ready_file_write", ready_error, -1, true)
			return true
		_ready_written = true
	if not (_main_loaded and _ready_written):
		return false
	if _ready_monotonic_ms < 0:
		_ready_monotonic_ms = Time.get_ticks_msec()
		print("[capture] ready frame=%d monotonic_ms=%d duration_ms=%s" % [
			_frame, _ready_monotonic_ms, _duration_label(),
		])
	var now_ms: int = Time.get_ticks_msec()
	var elapsed_ms: int = now_ms - _ready_monotonic_ms
	var stop_active := (
		not String(_spec.get("stop_file", "")).is_empty()
		and FileAccess.file_exists(String(_spec["stop_file"]))
	)
	var decision := decide_stop(
		stop_active, int(_spec["duration_ms"]), elapsed_ms, _frame, int(_spec["frames"]))
	match String(decision["action"]):
		"success":
			_finish_success(String(decision["reason"]), elapsed_ms)
			return true
		"failure":
			var reason := String(decision["reason"])
			var detail := "单调时钟回退" if reason == "clock_regression" else "frame 上限先于 duration 到达"
			_quit_failure(reason, detail, elapsed_ms, true)
			return true
	return false


static func parse_args(argv: Array) -> Dictionary:
	var out := {
		"audio_out": "", "frames": 0, "duration_ms": 0, "duration_set": false,
		"ready_file": "", "stop_file": "", "help": false, "error": "",
	}
	var i := 0
	while i < argv.size():
		var arg: String = String(argv[i])
		match arg:
			"--audio-out", "--frames", "--duration-ms", "--ready-file", "--stop-file":
				if i + 1 >= argv.size():
					out["error"] = "%s 缺参数值" % arg
					return out
				var value: String = String(argv[i + 1])
				i += 2
				match arg:
					"--audio-out": out["audio_out"] = value
					"--ready-file": out["ready_file"] = value
					"--stop-file": out["stop_file"] = value
					"--frames":
						if not value.is_valid_int():
							out["error"] = "--frames 须为整数，得到 '%s'" % value
							return out
						out["frames"] = value.to_int()
					"--duration-ms":
						if not value.is_valid_int():
							out["error"] = "--duration-ms 须为整数，得到 '%s'" % value
							return out
						out["duration_ms"] = value.to_int()
						out["duration_set"] = true
			"--help", "-h":
				out["help"] = true
				i += 1
			_:
				out["error"] = "未知参数 '%s'" % arg
				return out
	if bool(out["help"]):
		return out
	var audio_error: String = _absolute_wav_error(String(out["audio_out"]))
	if not audio_error.is_empty():
		out["error"] = audio_error
		return out
	if int(out["frames"]) < 1 or int(out["frames"]) > MAX_FRAMES:
		out["error"] = "--frames 须在 1..%d 内" % MAX_FRAMES
		return out
	if bool(out["duration_set"]) and (int(out["duration_ms"]) < 1 or int(out["duration_ms"]) > MAX_DURATION_MS):
		out["error"] = "--duration-ms 须在 1..%d 内" % MAX_DURATION_MS
		return out
	if not String(out["ready_file"]).is_empty():
		if not String(out["ready_file"]).is_absolute_path():
			out["error"] = "--ready-file 须为绝对路径"
			return out
		if _paths_equal(String(out["ready_file"]), String(out["audio_out"])):
			out["error"] = "--ready-file 不得与 audio-out 重合"
			return out
	if not String(out["stop_file"]).is_empty():
		var stop_error: String = _stop_file_error(
			String(out["stop_file"]), String(out["audio_out"]), String(out["ready_file"]))
		if not stop_error.is_empty():
			out["error"] = stop_error
	return out


static func decide_stop(
		stop_active: bool, duration_ms: int, elapsed_ms: int, frame: int, frame_cap: int) -> Dictionary:
	if stop_active:
		return {"action": "success", "reason": "stop_file"}
	if elapsed_ms < 0:
		return {"action": "failure", "reason": "clock_regression"}
	if duration_ms > 0 and elapsed_ms >= duration_ms:
		return {"action": "success", "reason": "duration"}
	if frame >= frame_cap:
		if duration_ms <= 0:
			return {"action": "success", "reason": "frames"}
		return {"action": "failure", "reason": "frame_cap_before_duration"}
	return {"action": "continue", "reason": ""}


static func _absolute_wav_error(path: String) -> String:
	if path.is_empty():
		return "必须显式提供 --audio-out <absolute.wav>"
	if not path.is_absolute_path():
		return "--audio-out 须为绝对路径"
	if not path.to_lower().ends_with(".wav"):
		return "--audio-out 须以 .wav 结尾"
	return ""


static func _stop_file_error(stop_path: String, audio_path: String, ready_path: String) -> String:
	if not stop_path.is_absolute_path():
		return "--stop-file 须为绝对路径"
	if _paths_equal(stop_path, audio_path) or _paths_equal(stop_path, ready_path):
		return "--stop-file 不得与 audio-out 或 ready-file 重合"
	return ""


static func _paths_equal(left: String, right: String) -> bool:
	if left.is_empty() or right.is_empty():
		return false
	var a: String = left.replace("\\", "/").simplify_path()
	var b: String = right.replace("\\", "/").simplify_path()
	if OS.get_name() == "Windows":
		a = a.to_lower()
		b = b.to_lower()
	return a == b


func _start_recording(path: String) -> String:
	var path_error: String = _absolute_wav_error(path)
	if not path_error.is_empty():
		return path_error
	if not _ensure_parent_dir(path):
		return "无法创建 WAV 输出目录"
	_record_bus = AudioServer.get_bus_index("Master")
	if _record_bus < 0:
		return "找不到 Master 音频总线"
	_record_effect_index = AudioServer.get_bus_effect_count(_record_bus)
	_record_effect = AudioEffectRecord.new()
	_record_effect.format = AudioStreamWAV.FORMAT_16_BITS
	AudioServer.add_bus_effect(_record_bus, _record_effect)
	_record_effect.set_recording_active(true)
	return ""


func _finish_recording() -> String:
	if _record_effect == null:
		return ""
	_record_effect.set_recording_active(false)
	var recording: AudioStreamWAV = _record_effect.get_recording()
	var error_text := ""
	if recording == null or recording.data.is_empty():
		error_text = "Master 录音为空"
	else:
		var save_error: int = recording.save_to_wav(String(_spec["audio_out"]))
		if save_error != OK:
			error_text = "WAV 写入失败（错误 %d）" % save_error
	if _record_bus >= 0 and _record_effect_index >= 0:
		AudioServer.remove_bus_effect(_record_bus, _record_effect_index)
	_record_effect = null
	_record_bus = -1
	_record_effect_index = -1
	return error_text


func _finish_success(reason: String, elapsed_ms: int) -> void:
	var capture_error: String = _finish_recording()
	if not capture_error.is_empty():
		_quit_failure("audio_finalize", capture_error, elapsed_ms, false)
		return
	print("[capture] stop reason=%s frame=%d elapsed_ms=%d" % [reason, _frame, elapsed_ms])
	print("[capture] real Main frames=%d → %s" % [_frame, String(_spec["audio_out"])])
	quit(0)


func _quit_failure(reason: String, detail: String, elapsed_ms: int, finalize_recording: bool) -> void:
	var capture_error := _finish_recording() if finalize_recording else ""
	var combined := detail
	if not capture_error.is_empty():
		combined = "%s；%s" % [combined, capture_error]
	print("[capture] failure reason=%s frame=%d elapsed_ms=%d duration_ms=%s" % [
		reason, _frame, elapsed_ms, _duration_label(),
	])
	push_error("PresentationCapture: %s" % combined)
	print("[capture] 失败：", combined)
	quit(EXIT_CAPTURE)


func _duration_label() -> String:
	var duration_ms := int(_spec.get("duration_ms", 0))
	return str(duration_ms) if duration_ms > 0 else "none"


func _write_ready_marker(path: String) -> String:
	if not _ensure_parent_dir(path):
		return "无法创建 ready-file 目录"
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		return "ready-file 写入失败"
	file.store_string("main_ready frame=%d\n" % _frame)
	file.close()
	return ""


func _ensure_parent_dir(path: String) -> bool:
	var parent: String = path.get_base_dir()
	if parent.is_empty() or DirAccess.dir_exists_absolute(parent):
		return true
	return DirAccess.make_dir_recursive_absolute(parent) == OK


func _print_usage(error_text: String) -> void:
	if not error_text.is_empty():
		print("[capture] 参数错误：", error_text)
	print(usage())


static func usage() -> String:
	return "\n".join([
		"用法：godot --path godot -s res://labs/skeleton_lab/presentation_capture_runner.gd -- \\",
		"  --audio-out <absolute.wav> --frames <1..%d> [--duration-ms <1..%d>]" % [MAX_FRAMES, MAX_DURATION_MS],
		"  [--ready-file <absolute.path>] [--stop-file <absolute.path>]",
		"--duration-ms 从真实 Main ready 后的单调时钟起算；--frames 始终是必填硬上限。",
		"若 frame 上限先于 duration 到达，捕获失败；不传 duration 时保持既有 frame 行为。",
		"该 harness 只加载真实 main.tscn；玩家输入由外部真实输入工具驱动。",
	])
