extends SceneTree
## Read-only packed-resource admission for the three normal Journey paint layers.


func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	var errors: Array[String] = []
	for pair in [
		["Temple/Blackwind", "res://labs/skeleton_lab/assets/journey/qinghe_temple_blackwind_midpoint_608x208.png"],
		["Temple/Cliff", "res://labs/skeleton_lab/assets/journey/qinghe_temple_cliff_midpoint_608x208.png"],
		["Escort/Grave", "res://labs/skeleton_lab/assets/journey/qinghe_escort_grave_midpoint_608x208.png"],
	]:
		var texture := load(String(pair[1])) as Texture2D
		if texture == null or texture.get_size() != Vector2(608, 208):
			errors.append(String(pair[0]) + " panel missing or wrong size")
	var scene := load("res://labs/skeleton_lab/screens/journey_screen.tscn") as PackedScene
	if scene == null:
		errors.append("normal Journey PackedScene missing")
	else:
		var journey := scene.instantiate() as SkeletonJourneyScreen
		if journey == null:
			errors.append("normal Journey scene has wrong root script")
		else:
			for child_name in ["TempleBlackwindPaint", "TempleCliffPaint", "EscortGravePaint"]:
				var paint := journey.get_node_or_null(child_name) as Control
				if paint == null or paint.get_script() == null:
					errors.append(child_name + " production child missing")
			journey.free()
	if errors.is_empty():
		print("PACK_PROBE_JOURNEY_V4_PASS: normal Journey scene, three paint children and three 608x208 panels")
		quit(0)
	else:
		for error in errors:
			push_error(error)
		quit(1)
