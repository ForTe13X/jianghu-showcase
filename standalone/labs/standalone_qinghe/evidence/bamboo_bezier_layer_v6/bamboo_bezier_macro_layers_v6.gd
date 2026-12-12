extends RefCounted
## Isolated V6 ecology composition on top of the V4 candidate route graph.

const V4 := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v4/bamboo_bezier_macro_layers_v4.gd")
const MASS_SCENE := preload("res://labs/skeleton_lab/screens/encounter/components/vegetation_mass_2d.tscn")
const GRASS_SCENE := preload("res://labs/skeleton_lab/screens/encounter/components/grass_cover_patch_2d.tscn")
const DENSE_BAMBOO := preload("res://labs/skeleton_lab/assets/bamboo_pass_v1/dense_bamboo.png")
const EDGE_BAMBOO := preload("res://labs/skeleton_lab/assets/bamboo_pass_v1/bamboo_edge_mass_candidate.png")
const LATERAL_BAMBOO := preload("res://labs/skeleton_lab/assets/bamboo_pass_v1/bamboo_lateral_corridor_v47.png")
const GRASS := preload("res://labs/skeleton_lab/assets/encounter_tiles/nature/grass_clump_24.png")


static func install(map: Node2D) -> Dictionary:
	var receipt: Dictionary = V4.install(map)
	var block := map.get_node_or_null("MacroVegetation/BambooNorthwestForestBlockV2") as Node2D
	if block == null:
		push_error("V6 northwest forest block missing")
		return receipt
	var floor := block.get_node_or_null("ForestFloor") as Polygon2D
	if floor == null:
		push_error("V6 northwest forest floor missing")
		return receipt
	var extension := _extension_polygon(block.position)
	var merged := Geometry2D.merge_polygons(floor.polygon, extension)
	if merged.size() != 1:
		push_error("V6 forest floor must form one connected polygon; got %d" % merged.size())
		return receipt
	floor.polygon = merged[0]
	floor.modulate = Color(0.82, 1.0, 0.76, 0.42)
	var coordinates := PackedVector2Array()
	for point in floor.polygon:
		coordinates.append(point + block.position)
	floor.uv = coordinates
	_add_mass(block, "SouthwestDenseBamboo", DENSE_BAMBOO, Vector2(410, 640), Vector2(1.28, 1.28), Vector2(68, 30), false)
	_add_mass(block, "EastForestEdgeBamboo", EDGE_BAMBOO, Vector2(590, 620), Vector2(1.16, 1.16), Vector2(44, 28), true)
	_add_mass(block, "WetlandEdgeBamboo", LATERAL_BAMBOO, Vector2(195, 710), Vector2(1.12, 1.12), Vector2(44, 28), true)
	var cover := GRASS_SCENE.instantiate() as Node2D
	cover.name = "ForestWetlandGrassCover"
	cover.position = Vector2(245, 590) - block.position
	cover.set("tuft_texture", GRASS)
	cover.set("coverage_size", Vector2(360, 210))
	cover.set("tuft_count", 550)
	cover.set("random_seed", 260962)
	cover.set("minimum_scale", 0.85)
	cover.set("maximum_scale", 1.25)
	cover.z_index = -9
	block.add_child(cover)
	receipt["v6_west_forest_extension"] = {
		"connected_floor_polygons": merged.size(),
		"pixel_lab_bamboo_masses": 3,
		"grass_tufts": 550,
		"new_trunk_colliders": 3,
	}
	return receipt


static func _add_mass(block: Node2D, name: String, source: Texture2D, world_position: Vector2, size: Vector2, footprint: Vector2, flip: bool) -> void:
	var mass := MASS_SCENE.instantiate() as Node2D
	mass.name = name
	mass.position = world_position - block.position
	mass.set("texture", source)
	mass.set("patch_scale", size)
	mass.set("trunk_footprint_size", footprint)
	mass.set("flip_h", flip)
	block.add_child(mass)


static func _extension_polygon(block_position: Vector2) -> PackedVector2Array:
	var curve := Curve2D.new()
	curve.bake_interval = 8.0
	# One broad forest-to-wetland contact. The top overlaps the original floor.
	var points := PackedVector2Array([
		Vector2(0, 440), Vector2(480, 450), Vector2(560, 505),
		Vector2(530, 590), Vector2(595, 650), Vector2(545, 735),
		Vector2(600, 785), Vector2(425, 810), Vector2(205, 770), Vector2(0, 755),
	])
	for index in range(points.size()):
		var before := points[maxi(index - 1, 0)]
		var after := points[mini(index + 1, points.size() - 1)]
		var tangent := (after - before) / 6.0
		curve.add_point(points[index], -tangent if index > 0 else Vector2.ZERO, tangent if index < points.size() - 1 else Vector2.ZERO)
	var result := PackedVector2Array()
	for point in curve.get_baked_points():
		result.append(point - block_position)
	return result
