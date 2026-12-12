extends RefCounted
## Candidate runtime swap of seeded Sprite2D grass patches for MultiMesh batches.

const BATCHED_GRASS := preload("res://docs/design/art_trials/bamboo_v69_batched_grass/batched_grass_cover_v69.tscn")


static func install(map: Node2D) -> Dictionary:
	var vegetation := map.get_node_or_null("MacroVegetation")
	if vegetation == null:
		push_error("V70 macro vegetation is missing")
		return {"replaced_patches": 0, "tufts": 0}
	var legacy: Array[SkeletonGrassCoverPatch2D] = []
	_collect_legacy(vegetation, legacy)
	var count := 0
	for old in legacy:
		var parent := old.get_parent()
		var index := old.get_index()
		var batch := BATCHED_GRASS.instantiate() as Node2D
		batch.name = old.name
		batch.transform = old.transform
		batch.z_index = old.z_index
		batch.visible = old.visible
		batch.modulate = old.modulate
		batch.set("tuft_texture", old.tuft_texture)
		batch.set("coverage_size", old.coverage_size)
		batch.set("tuft_count", old.tuft_count)
		batch.set("random_seed", old.random_seed)
		batch.set("minimum_scale", old.minimum_scale)
		batch.set("maximum_scale", old.maximum_scale)
		count += old.tuft_count
		parent.remove_child(old)
		old.queue_free()
		parent.add_child(batch)
		parent.move_child(batch, index)
	return {"replaced_patches": legacy.size(), "tufts": count,
		"batch_instances": legacy.size()}


static func _collect_legacy(node: Node, found: Array[SkeletonGrassCoverPatch2D]) -> void:
	for child in node.get_children():
		if child is SkeletonGrassCoverPatch2D:
			found.append(child as SkeletonGrassCoverPatch2D)
		else:
			_collect_legacy(child, found)
