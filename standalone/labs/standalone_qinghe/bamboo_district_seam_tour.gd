extends "res://labs/standalone_qinghe/bamboo_district_candidate_tour.gd"
## Same real-input tour and objects as V35, with only the V36 ground repair.
## Retain the V35 script and source snapshot so its recording stays reproducible.

const REPAIRED_GROUND := "res://docs/design/art_trials/bamboo_v36/ground.png"


func _texture(path: String) -> Texture2D:
	if path == "res://docs/design/art_trials/bamboo_v35/ground.png":
		return super._texture(REPAIRED_GROUND)
	return super._texture(path)
