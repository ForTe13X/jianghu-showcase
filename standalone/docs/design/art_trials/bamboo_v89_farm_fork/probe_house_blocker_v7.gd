extends SceneTree
## One-time isolated physics inspection of the houseward route's blocked foot.

const MAP := preload("res://docs/design/art_trials/bamboo_v89_farm_fork/bamboo_pass_v89_farm_union_v7.tscn")
const PLAYER := preload("res://labs/skeleton_lab/screens/encounter/components/player_actor.tscn")


func _initialize() -> void:
	call_deferred("_probe")


func _probe() -> void:
	var map := MAP.instantiate() as Node2D
	root.add_child(map)
	var actor := PLAYER.instantiate() as CharacterBody2D
	map.get_node("Props").add_child(actor)
	actor.set("input_enabled", false)
	await physics_frame
	await physics_frame
	for entry: Dictionary in [
		{"at": Vector2(1860, 344), "motion": Vector2(-15, 0)},
		{"at": Vector2(1860, 331), "motion": Vector2(-15, 0)},
		{"at": Vector2(1880, 360), "motion": Vector2(-45, -24)},
		{"at": Vector2(1835, 336), "motion": Vector2.ZERO},
	]:
		actor.global_position = entry["at"]
		var hit := KinematicCollision2D.new()
		var blocked := actor.test_move(actor.global_transform, entry["motion"], hit)
		var collider := hit.get_collider() as Node if blocked else null
		print("HOUSE_BLOCKER at=", entry["at"], " motion=", entry["motion"],
			" blocked=", blocked, " collider=", collider.get_path() if collider != null else "none",
			" contact=", hit.get_position() if blocked else Vector2.ZERO)
	quit(0)
