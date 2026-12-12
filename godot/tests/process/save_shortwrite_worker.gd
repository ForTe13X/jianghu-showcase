extends SceneTree

## Isolated SaveManager process worker for the E: OS file-size-limit probe.
## The Python supervisor owns the save directory and checks its exact bytes.

const OLD_STATE := {"n": 3}
const CANDIDATE_PAD_SIZE := 2048

var _mode := ""
var _save_dir := ""


func _initialize() -> void:
	for argument: String in OS.get_cmdline_user_args():
		if argument.begins_with("--mode="):
			_mode = argument.trim_prefix("--mode=")
		elif argument.begins_with("--save-dir="):
			_save_dir = argument.trim_prefix("--save-dir=")
	call_deferred("_run")


func _run() -> void:
	if _save_dir.is_empty() or not _mode in ["seed", "fault", "cold_before", "retry", "cold_after"]:
		_finish(false, "invalid worker arguments")
		return
	match _mode:
		"seed":
			for n in [1, 2, 3]:
				if not SaveManager.save(_save_dir, {"n": n}):
					_finish(false, "could not seed committed save %d" % n)
					return
			_finish(SaveManager.load_latest(_save_dir) == OLD_STATE,
					"seeded three generations")
		"fault":
			var candidate := _candidate()
			var expected_bytes := _envelope_bytes(candidate)
			var saved := SaveManager.save_if_latest_matches(_save_dir,
				StateHash.of(OLD_STATE), candidate)
			var latest: Variant = SaveManager.load_latest(_save_dir)
			_finish(not saved and latest == OLD_STATE,
				"attempted limited write",
				{"save_return": saved, "expected_candidate_bytes": expected_bytes,
				"latest_hash": StateHash.of(latest) if typeof(latest) == TYPE_DICTIONARY else ""})
		"cold_before":
			var latest: Variant = SaveManager.load_latest(_save_dir)
			_finish(latest == OLD_STATE, "cold load before retry",
				{"latest_hash": StateHash.of(latest) if typeof(latest) == TYPE_DICTIONARY else ""})
		"retry":
			var candidate := _candidate()
			var saved := SaveManager.save_if_latest_matches(_save_dir,
				StateHash.of(OLD_STATE), candidate)
			var latest: Variant = SaveManager.load_latest(_save_dir)
			_finish(saved and latest == candidate, "unlimited retry",
				{"save_return": saved, "latest_hash": StateHash.of(latest) if typeof(latest) == TYPE_DICTIONARY else ""})
		"cold_after":
			var latest: Variant = SaveManager.load_latest(_save_dir)
			_finish(latest == _candidate(), "cold load after retry",
				{"latest_hash": StateHash.of(latest) if typeof(latest) == TYPE_DICTIONARY else ""})


func _candidate() -> Dictionary:
	return {"n": 4, "pad": "x".repeat(CANDIDATE_PAD_SIZE)}


func _envelope_bytes(candidate: Dictionary) -> int:
	return JSON.stringify({"save_version": SaveManager.CURRENT_SAVE_VERSION,
		"state_hash": StateHash.of(candidate), "state": candidate}, "\t").to_utf8_buffer().size()


func _finish(ok: bool, detail: String, extra: Dictionary = {}) -> void:
	var result := {"ok": ok, "mode": _mode, "detail": detail,
		"pid": OS.get_process_id()}
	result.merge(extra)
	print("JH_SHORTWRITE_JSON=", JSON.stringify(result))
	quit(0 if ok else 1)
