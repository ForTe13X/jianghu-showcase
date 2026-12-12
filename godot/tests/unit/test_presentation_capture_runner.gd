extends GutTest

const RUNNER := preload("res://labs/skeleton_lab/presentation_capture_runner.gd")


func test_parser_requires_explicit_audio_and_bounded_frames() -> void:
	var valid := RUNNER.parse_args(["--audio-out", "C:/tmp/main.wav", "--frames", "120"])
	assert_eq(String(valid["error"]), "")
	assert_eq(String(valid["audio_out"]), "C:/tmp/main.wav")
	assert_eq(int(valid["frames"]), 120)
	var missing := RUNNER.parse_args(["--frames", "120"])
	assert_string_contains(String(missing["error"]), "audio-out")
	var zero := RUNNER.parse_args(["--audio-out", "C:/tmp/main.wav", "--frames", "0"])
	assert_string_contains(String(zero["error"]), "1..")
	var too_large := RUNNER.parse_args(["--audio-out", "C:/tmp/main.wav", "--frames", "36001"])
	assert_string_contains(String(too_large["error"]), "1..")
	var max_ok := RUNNER.parse_args(["--audio-out", "C:/tmp/main.wav", "--frames", "36000"])
	assert_eq(String(max_ok["error"]), "")
	assert_eq(int(max_ok["duration_ms"]), 0, "omission preserves legacy frame-only mode")


func test_parser_accepts_bounded_duration_and_rejects_bad_values() -> void:
	for duration_ms in [1, 600000]:
		var valid := RUNNER.parse_args([
			"--audio-out", "C:/tmp/main.wav", "--frames", "36000",
			"--duration-ms", str(duration_ms),
		])
		assert_eq(String(valid["error"]), "")
		assert_eq(int(valid["duration_ms"]), duration_ms)
	for bad_value in ["0", "-1", "600001"]:
		var out_of_range := RUNNER.parse_args([
			"--audio-out", "C:/tmp/main.wav", "--frames", "36000",
			"--duration-ms", bad_value,
		])
		assert_string_contains(String(out_of_range["error"]), "1..600000")
	var non_integer := RUNNER.parse_args([
		"--audio-out", "C:/tmp/main.wav", "--frames", "36000",
		"--duration-ms", "1.5",
	])
	assert_string_contains(String(non_integer["error"]), "须为整数")
	var missing_value := RUNNER.parse_args([
		"--audio-out", "C:/tmp/main.wav", "--frames", "36000", "--duration-ms",
	])
	assert_string_contains(String(missing_value["error"]), "缺参数值")
	var invalid_frames := RUNNER.parse_args([
		"--audio-out", "C:/tmp/main.wav", "--frames", "0", "--duration-ms", "1000",
	])
	assert_string_contains(String(invalid_frames["error"]), "frames")


func test_help_is_clean_success_without_recording() -> void:
	var help := RUNNER.parse_args(["--help"])
	assert_true(bool(help["help"]))
	assert_eq(String(help["error"]), "")
	var source := FileAccess.get_file_as_string("res://labs/skeleton_lab/presentation_capture_runner.gd")
	assert_string_contains(source, "if bool(_spec.get(\"help\", false))")
	assert_string_contains(source, "quit(0)")
	assert_string_contains(RUNNER.usage(), "--duration-ms")
	assert_string_contains(RUNNER.usage(), "--frames")
	assert_string_contains(RUNNER.usage(), "--frames 始终是必填硬上限")
	assert_string_contains(RUNNER.usage(), "frame 上限先于 duration 到达，捕获失败")
	assert_string_contains(RUNNER.usage(), "不传 duration 时保持既有 frame 行为")


func test_parser_rejects_relative_non_wav_and_bad_ready_path() -> void:
	var relative := RUNNER.parse_args(["--audio-out", "tmp/main.wav", "--frames", "1"])
	assert_string_contains(String(relative["error"]), "绝对路径")
	var non_wav := RUNNER.parse_args(["--audio-out", "C:/tmp/main.mp3", "--frames", "1"])
	assert_string_contains(String(non_wav["error"]), ".wav")
	var bad_ready := RUNNER.parse_args([
		"--audio-out", "C:/tmp/main.wav", "--frames", "1", "--ready-file", "ready.txt"])
	assert_string_contains(String(bad_ready["error"]), "ready-file")
	var bad_stop := RUNNER.parse_args([
		"--audio-out", "C:/tmp/main.wav", "--frames", "1", "--stop-file", "stop.txt"])
	assert_string_contains(String(bad_stop["error"]), "stop-file")


func test_stop_file_rejects_collisions_and_stale_is_checked_before_recording() -> void:
	var same_audio := RUNNER.parse_args([
		"--audio-out", "C:/tmp/main.wav", "--frames", "1", "--stop-file", "c:/tmp/./main.wav"])
	assert_string_contains(String(same_audio["error"]), "重合")
	var same_ready := RUNNER.parse_args([
		"--audio-out", "C:/tmp/main.wav", "--frames", "1", "--ready-file", "C:/tmp/ready", "--stop-file", "C:/tmp/READY"])
	assert_string_contains(String(same_ready["error"]), "重合")
	var ready_matches_audio := RUNNER.parse_args([
		"--audio-out", "C:/tmp/main.wav", "--frames", "1", "--ready-file", "c:/tmp/./MAIN.wav"])
	assert_string_contains(String(ready_matches_audio["error"]), "重合")
	var source := FileAccess.get_file_as_string("res://labs/skeleton_lab/presentation_capture_runner.gd")
	assert_string_contains(source, "FileAccess.file_exists(String(_spec[\"stop_file\"]))")
	assert_string_contains(source, "_start_recording")
	assert_lt(
		source.find("FileAccess.file_exists(String(_spec[\"stop_file\"]))"),
		source.find("_start_recording"),
		"stale sentinel must fail before recording",
	)


func test_stop_decision_precedence_and_clock_regression() -> void:
	assert_eq(RUNNER.decide_stop(false, 1000, 999, 10, 20), {
		"action": "continue", "reason": "",
	})
	assert_eq(RUNNER.decide_stop(true, 1000, 1000, 20, 20), {
		"action": "success", "reason": "stop_file",
	}, "active sentinel wins every coincidence")
	assert_eq(RUNNER.decide_stop(false, 1000, 1000, 20, 20), {
		"action": "success", "reason": "duration",
	}, "duration wins a duration/frame-cap coincidence")
	assert_eq(RUNNER.decide_stop(false, 1000, 999, 20, 20), {
		"action": "failure", "reason": "frame_cap_before_duration",
	})
	assert_eq(RUNNER.decide_stop(false, 0, 0, 20, 20), {
		"action": "success", "reason": "frames",
	}, "legacy mode still succeeds at its frame cap")
	assert_eq(RUNNER.decide_stop(false, 1000, -1, 1, 20), {
		"action": "failure", "reason": "clock_regression",
	})
	assert_eq(RUNNER.decide_stop(false, 0, -1, 1, 20), {
		"action": "failure", "reason": "clock_regression",
	}, "clock regression fails closed in legacy mode too")
	assert_eq(RUNNER.decide_stop(true, 1000, -1, 1, 20), {
		"action": "success", "reason": "stop_file",
	}, "active stop remains highest precedence")


func test_harness_structurally_uses_real_main_and_only_audio_cleanup() -> void:
	var source := FileAccess.get_file_as_string("res://labs/skeleton_lab/presentation_capture_runner.gd")
	assert_string_contains(source, 'const MAIN_SCENE_PATH := "res://labs/skeleton_lab/main.tscn"')
	assert_string_contains(source, "load(MAIN_SCENE_PATH)")
	assert_string_contains(source, "AudioEffectRecord.new()")
	assert_string_contains(source, "AudioServer.remove_bus_effect(_record_bus, _record_effect_index)")
	assert_false(source.contains("BattleSim"), "capture harness must not resolve combat")
	assert_false(source.contains("new_game"), "capture harness must not inject state")
	assert_false(source.contains("set_run_seed"), "capture harness must not override seed")
	assert_false(source.contains("SkeletonGameState"), "capture harness must not own state")
	assert_false(source.contains("Reducer"), "capture harness must not mutate reducer state")
	assert_false(source.contains("RngService"), "capture harness must not consume RNG")
	assert_false(source.contains("Input."), "capture harness must not inject input")
	assert_false(source.contains("save_game"), "capture harness must not write saves")
	assert_false(source.contains("get_unix_time"), "duration must use a monotonic clock")
	assert_false(source.contains("Timer.new"), "duration must not use a scene timer")
	assert_false(source.contains("+= _delta"), "duration must not accumulate process delta")


func test_effect_cleanup_is_indexed_and_failure_path_also_cleans_up() -> void:
	var source := FileAccess.get_file_as_string("res://labs/skeleton_lab/presentation_capture_runner.gd")
	assert_string_contains(source, "_record_effect.set_recording_active(false)")
	assert_string_contains(source, "_record_effect = null")
	assert_string_contains(source, "_record_effect_index = -1")
	assert_string_contains(source, "if recording == null or recording.data.is_empty()")
	assert_string_contains(source, "frame_cap_before_duration")
	assert_string_contains(source, "[capture] failure reason=")
	assert_string_contains(source, "[capture] real Main frames=")


func test_stop_poll_is_ready_gated_and_frame_bound_remains_fallback() -> void:
	var source := FileAccess.get_file_as_string("res://labs/skeleton_lab/presentation_capture_runner.gd")
	assert_string_contains(source, "_main_loaded and _ready_written")
	assert_string_contains(source, "Time.get_ticks_msec()")
	assert_string_contains(source, "[capture] ready frame=")
	assert_string_contains(source, "[capture] stop reason=")
	assert_lt(
		source.find("_write_ready_marker"),
		source.find("Time.get_ticks_msec()"),
		"ready-marker write must precede the monotonic anchor",
	)
	assert_lt(
		source.find("_main = scene.instantiate()"),
		source.find("Time.get_ticks_msec()"),
		"real Main must be instantiated before the monotonic anchor",
	)
