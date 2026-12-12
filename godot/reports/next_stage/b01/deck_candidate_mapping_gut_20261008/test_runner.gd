extends Node

const GUT_RUNNER_SCENE: PackedScene = preload("res://addons/gut/gui/GutRunner.tscn")
const GUT_CONFIG_SCRIPT: Script = preload("res://addons/gut/gut_config.gd")


func _ready() -> void:
	var runner: Node = GUT_RUNNER_SCENE.instantiate()
	var config: Object = GUT_CONFIG_SCRIPT.new()
	var options: Dictionary = config.get("default_options").duplicate(true)
	options["tests"] = ["res://tests/unit/test_world_sparring_mapper.gd"]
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
	print("B01_DECK_MAPPER_GUT tests=%d assertions=%d failures=%d pending=%d" % [
		int(gut.call("get_test_count")), int(gut.call("get_assert_count")), failures, pending])
	get_tree().quit(1 if failures > 0 or pending > 0 else 0)
