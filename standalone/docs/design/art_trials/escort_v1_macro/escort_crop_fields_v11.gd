@tool
extends Node2D
## Candidate-only crop blocks; positions leave the east route and farmstead clear.

const ROWS: Texture2D = preload("res://labs/skeleton_lab/assets/encounter_tiles/nature/vegetable_rows_96x64.png")
const HEDGE: Texture2D = preload("res://labs/skeleton_lab/assets/encounter_tiles/nature/farm_hedgerow_96x48.png")

const BEDS := [
	{"origin": Vector2(1780, 230), "columns": 3, "rows": 5, "step": Vector2(87, 70)},
	{"origin": Vector2(1785, 805), "columns": 3, "rows": 4, "step": Vector2(87, 70)},
]
const HEDGES := [
	Vector2(1665, 675), Vector2(1755, 676), Vector2(1845, 678),
	Vector2(1935, 684), Vector2(1710, 1090), Vector2(1800, 1087),
	Vector2(1890, 1082), Vector2(1980, 1078),
]


func _ready() -> void:
	if get_child_count() > 0:
		return
	for bed_index in BEDS.size():
		var bed: Dictionary = BEDS[bed_index]
		var origin: Vector2 = bed["origin"]
		for row in int(bed["rows"]):
			for column in int(bed["columns"]):
				var plant := Sprite2D.new()
				plant.name = "Crop_%d_%d_%d" % [bed_index, row, column]
				plant.texture = ROWS
				plant.position = origin + Vector2(column * 87 + (row % 2) * 5, row * 70)
				plant.modulate = Color(0.90 + 0.025 * ((column + row) % 3), 0.94, 0.83)
				plant.z_index = -8
				add_child(plant)
				if Engine.is_editor_hint():
					plant.owner = self
	for index in HEDGES.size():
		var hedge := Sprite2D.new()
		hedge.name = "Hedge_%d" % index
		hedge.texture = HEDGE
		hedge.position = HEDGES[index]
		hedge.modulate = Color(0.84, 0.91, 0.78)
		hedge.z_index = -7
		add_child(hedge)
		if Engine.is_editor_hint():
			hedge.owner = self
