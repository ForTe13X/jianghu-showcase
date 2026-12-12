extends GutTest

## The V20 scene changes only how the 81 Temple trees inherit shared species
## defaults. Keep the artist-authored placements, rendering and blocking exact.

const ORIGINAL: PackedScene = preload(
	"res://docs/design/art_trials/temple_v1_macro/temple_forest_fringe_v19.tscn")
const INSTANCED: PackedScene = preload(
	"res://docs/design/art_trials/temple_v1_macro/temple_forest_fringe_v20.tscn")


func test_species_instances_preserve_each_tree_and_its_collider() -> void:
	var original := ORIGINAL.instantiate() as Node2D
	var revised := INSTANCED.instantiate() as Node2D
	var original_host := Node2D.new()
	var revised_host := Node2D.new()
	add_child_autofree(original_host)
	add_child_autofree(revised_host)
	original_host.add_child(original)
	revised_host.add_child(revised)
	assert_eq(original.name, revised.name)
	assert_eq(original.y_sort_enabled, revised.y_sort_enabled)
	assert_eq(original.texture_filter, revised.texture_filter)
	assert_eq(original.get_child_count(), 81)
	assert_eq(revised.get_child_count(), 81)
	for index in range(81):
		var before := original.get_child(index) as SkeletonWorldProp
		var after := revised.get_child(index) as SkeletonWorldProp
		assert_not_null(before)
		assert_not_null(after)
		if before == null or after == null:
			continue
		assert_eq(before.name, after.name)
		assert_eq(before.position, after.position)
		assert_eq(before.modulate, after.modulate)
		assert_eq(before.texture.resource_path, after.texture.resource_path)
		assert_eq(before.sprite_offset, after.sprite_offset)
		assert_eq(before.footprints, after.footprints)
		assert_eq(before.interaction_label, after.interaction_label)
		assert_true(after.scene_file_path.begins_with(
			"res://labs/skeleton_lab/screens/encounter/components/vegetation/"),
			"each V20 tree inherits a reusable species scene")
		assert_eq(before.owner == original, after.owner == revised)
		var before_body := before.get_node("Body") as StaticBody2D
		var after_body := after.get_node("Body") as StaticBody2D
		assert_eq(before_body.collision_layer, after_body.collision_layer)
		assert_eq(before_body.collision_mask, after_body.collision_mask)
		assert_eq(before_body.get_child_count(), after_body.get_child_count())
		for shape_index in range(before_body.get_child_count()):
			var before_shape := before_body.get_child(shape_index) as CollisionShape2D
			var after_shape := after_body.get_child(shape_index) as CollisionShape2D
			assert_eq(before_shape.position, after_shape.position)
			assert_eq((before_shape.shape as RectangleShape2D).size,
				(after_shape.shape as RectangleShape2D).size)

