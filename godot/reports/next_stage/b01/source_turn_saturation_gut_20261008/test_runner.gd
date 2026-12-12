extends Node

const GUT_RUNNER_SCENE: PackedScene = preload("res://addons/gut/gui/GutRunner.tscn")
const GUT_CONFIG_SCRIPT: Script = preload("res://addons/gut/gut_config.gd")
const RESULT_EXPORTER_SCRIPT: Script = preload("res://addons/gut/result_exporter.gd")
const REPORT_PATH := "res://reports/next_stage/b01/source_turn_saturation_gut_20261008/gut_report.json"


func _ready() -> void:
	var runner: Node = GUT_RUNNER_SCENE.instantiate()
	var config: Object = GUT_CONFIG_SCRIPT.new()
	var options: Dictionary = config.get("default_options").duplicate(true)
	options["tests"] = ["res://tests/unit/test_rt_b01_jingang_source_statline.gd"]
	options["should_exit"] = false
	options["should_exit_on_success"] = false
	options["log_level"] = 1
	config.set("options", options)
	runner.set("gut_config", config)
	add_child(runner)
	var gut: Object = runner.get("gut")
	gut.connect("end_run", _on_gut_end.bind(runner))
	runner.call("run_tests", false)


func _on_gut_end(runner: Node) -> void:
	var gut: Object = runner.get("gut")
	var failures := int(gut.call("get_fail_count"))
	var pending := int(gut.call("get_pending_count"))
	var exporter: Object = RESULT_EXPORTER_SCRIPT.new()
	exporter.call("write_json_file", gut, REPORT_PATH)
	print("B01_SOURCE_TURN_GUT tests=%d assertions=%d failures=%d pending=%d" % [
		int(gut.call("get_test_count")), int(gut.call("get_assert_count")), failures, pending])
	print("B01_SOURCE_TURN_GUT_REPORT=%s" % REPORT_PATH)
	get_tree().quit(1 if failures > 0 or pending > 0 else 0)
