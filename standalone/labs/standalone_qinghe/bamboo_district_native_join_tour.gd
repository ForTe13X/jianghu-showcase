extends "res://labs/standalone_qinghe/bamboo_district_candidate_tour.gd"
## Ground-only V37 comparison; V35 route/objects/driver stay immutable.


func _texture(path: String) -> Texture2D:
	if path == "res://docs/design/art_trials/bamboo_v35/ground.png":
		return super._texture("res://docs/design/art_trials/bamboo_v37/ground.png")
	return super._texture(path)
