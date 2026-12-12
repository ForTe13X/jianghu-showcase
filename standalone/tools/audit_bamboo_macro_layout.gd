extends SceneTree

const MAP_PATH := "res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn"
const OUTPUT_PATH := "res://docs/design/QINGHE_BAMBOO_MACRO_LAYOUT_AUDIT_V1.json"


func _initialize() -> void:
	var packed: PackedScene = load(MAP_PATH)
	if packed == null:
		push_error("Could not load Bamboo map: " + MAP_PATH)
		quit(1)
		return
	var map_root: Node2D = packed.instantiate()
	root.add_child(map_root)
	await process_frame
	var terrain: TileMapLayer = map_root.get_node("Terrain")
	var terrain_cells: Array[Dictionary] = []
	for cell: Vector2i in terrain.get_used_cells():
		terrain_cells.append({
			"cell": [cell.x, cell.y],
			"source_id": terrain.get_cell_source_id(cell),
			"atlas": [terrain.get_cell_atlas_coords(cell).x, terrain.get_cell_atlas_coords(cell).y],
			"alternative": terrain.get_cell_alternative_tile(cell),
		})
	var props: Array[Dictionary] = []
	for prop: Node in map_root.get_node("Props").get_children():
		var sprite: Sprite2D = prop.get_node_or_null("Sprite") as Sprite2D
		if sprite == null:
			continue
		var texture_path := ""
		var texture_size := [0, 0]
		var visual_texture: Texture2D = prop.get("texture") as Texture2D
		if visual_texture == null and sprite.texture != null:
			visual_texture = sprite.texture
		if visual_texture != null:
			texture_path = visual_texture.resource_path
			texture_size = [visual_texture.get_width(), visual_texture.get_height()]
		var rects: Array = []
		var footprint_value: Variant = prop.get("footprints")
		if footprint_value is Array:
			for rect: Rect2 in footprint_value:
				rects.append([rect.position.x, rect.position.y, rect.size.x, rect.size.y])
		props.append({
			"name": str(prop.name),
			"position": [prop.position.x, prop.position.y],
			"sprite_offset": [prop.get("sprite_offset").x, prop.get("sprite_offset").y] if prop.get("sprite_offset") is Vector2 else [0, 0],
			"texture": texture_path,
			"texture_size": texture_size,
			"footprints": rects,
		})
	var actions: Array[Dictionary] = []
	for anchor: Node2D in map_root.get_node("ActionAnchors").get_children():
		actions.append({
			"id": str(anchor.get("action_id")),
			"label": str(anchor.get("action_label")),
			"kind": str(anchor.get("action_kind")),
			"position": [anchor.position.x, anchor.position.y],
		})
	var district: Sprite2D = map_root.get_node("BambooDistrictLandmark")
	var district_blockers: Array[Dictionary] = []
	for blocker: StaticBody2D in map_root.get_node("DistrictBlockers").get_children():
		for collision_shape: CollisionShape2D in blocker.get_children():
			if collision_shape.shape is RectangleShape2D:
				var rect_shape: RectangleShape2D = collision_shape.shape
				district_blockers.append({
					"name": str(blocker.name),
					"position": [collision_shape.global_position.x, collision_shape.global_position.y],
					"size": [rect_shape.size.x, rect_shape.size.y],
				})
	var result := {
		"scene": MAP_PATH,
		"scene_size": [2048, 1152],
		"terrain_used_cell_count": terrain_cells.size(),
		"terrain_cells": terrain_cells,
		"district": {
			"position": [district.position.x, district.position.y],
			"texture": district.texture.resource_path,
			"texture_size": [district.texture.get_width(), district.texture.get_height()],
		},
		"road_art": "res://labs/skeleton_lab/screens/encounter/maps/bamboo_road_detail.png",
		"props": props,
		"district_blockers": district_blockers,
		"actions": actions,
	}
	var file: FileAccess = FileAccess.open(OUTPUT_PATH, FileAccess.WRITE)
	file.store_string(JSON.stringify(result, "\t") + "\n")
	file.close()
	print("BAMBOO_LAYOUT_AUDIT_WRITTEN=" + OUTPUT_PATH)
	map_root.queue_free()
	quit()
