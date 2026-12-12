extends SceneTree
## Headless command-line entry point for the source-bound B01 damage probe.

const DamageProbe = preload("res://game/battle/world_sparring_damage_probe.gd")


func _initialize() -> void:
	var result: Dictionary = DamageProbe.run_probe()
	print(JSON.stringify(result, "\t"))
	quit(0 if bool(result.get("ok", false)) else 1)
