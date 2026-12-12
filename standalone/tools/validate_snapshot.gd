extends SceneTree
## Reproducible packaged-project smoke without overwriting saved evidence.

const COMBINED := preload("res://docs/design/art_trials/bamboo_v89_combined/bamboo_pass_v89_combined_v1.tscn")


func _initialize() -> void:
	call_deferred("_validate")


func _validate() -> void:
	var map := COMBINED.instantiate() as Node2D
	root.add_child(map)
	var ground := map.get_node_or_null("S1HabitatV4/TonalGroundMeshes/S1ContinuousWetlandGround") as MeshInstance2D
	var court := map.get_node_or_null("FarmRoadUnionV8/HousewardWalkableCenterline") as Path2D
	var anchors := map.get_node_or_null("ActionAnchors")
	var spawn := map.get_node_or_null("Spawn") as Marker2D
	if ground == null or ground.mesh == null or ground.texture == null \
			or court == null or court.curve == null or court.curve.point_count != 6 \
			or anchors == null or anchors.get_child_count() != 9 \
			or spawn == null or spawn.position != Vector2(978, 691):
		push_error("Packaged Bamboo S1/F1 scene failed to load or lost composition anchors")
		quit(1)
		return
	print("STANDALONE_SNAPSHOT_PASS scene=", COMBINED.resource_path,
		" anchors=", anchors.get_child_count(), " spawn=", spawn.position,
		" ground=", ground.texture.resource_path,
		" court_points=", court.curve.point_count)
	quit(0)
