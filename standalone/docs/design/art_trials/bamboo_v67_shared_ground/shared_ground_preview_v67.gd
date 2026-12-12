extends Node2D
## One continuous PixelLab moss ground with separate district road and water.

const MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn")
const LAYERS := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v7/bamboo_bezier_macro_layers_v7.gd")
const WATER := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/district_water_only_688x384.png")
const ROAD := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/district_road_only_688x384.png")
const WEST_CONTACT := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/west_road_contact_only_512x360.png")
const SOUTH_CONTACT := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/south_road_contact_only_512x360.png")
const EAST_CONTACT := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/east_road_contact_only_512x360.png")
const EAST_FOREST := preload("res://docs/design/art_trials/bamboo_v68_east_forest/east_forest_patch_v68.tscn")
const BATCH_MACRO_GRASS := preload("res://docs/design/art_trials/bamboo_v70_macro_grass/batched_macro_grass_v70.gd")
const FEATHERED_BIOME_FLOORS := preload("res://docs/design/art_trials/bamboo_v77_feathered_floors/feathered_biome_floors_v77.gd")

@export var camera_center := Vector2(1024, 576)
@export var camera_zoom := Vector2(0.3, 0.3)
@export var use_road_contacts := false
@export var east_forest_enabled := false
@export var optional_east_forest_scene: PackedScene
@export var batch_macro_grass_enabled := false
@export var materials_only := false
@export var optional_water_repair_texture: Texture2D
@export var optional_east_road_repair_texture: Texture2D
@export var optional_pavilion_ground_texture: Texture2D
@export var feathered_biome_floors_enabled := false


func _ready() -> void:
	var map := MAP_SCENE.instantiate() as Node2D
	add_child(map)
	LAYERS.install(map)
	if feathered_biome_floors_enabled:
		print("V77 feathered floors: ", FEATHERED_BIOME_FLOORS.install(map))
	var master := map.get_node_or_null("BambooDistrictLandmark") as Sprite2D
	if master == null:
		get_tree().quit(1)
		return
	master.visible = false
	_add_material(map, "PixelLabDistrictWaterV67", WATER, -3)
	if optional_water_repair_texture != null:
		_add_water_repair(map, optional_water_repair_texture)
	_add_material(map, "PixelLabDistrictRoadV67", ROAD, -2)
	if use_road_contacts:
		_add_contact(map, "PixelLabWestRoadContactV67", WEST_CONTACT, Vector2(518, 320))
		_add_contact(map, "PixelLabSouthRoadContactV67", SOUTH_CONTACT, Vector2(530, 570))
		_add_contact(map, "PixelLabEastRoadContactV67", EAST_CONTACT, Vector2(960, 320))
	if optional_east_road_repair_texture != null:
		_add_contact(map, "PixelLabEastRoadRepairV72", optional_east_road_repair_texture, Vector2(1280, 480))
	if optional_pavilion_ground_texture != null:
		_add_contact(map, "PixelLabPavilionGroundV75", optional_pavilion_ground_texture, Vector2(1088, 400))
	if east_forest_enabled:
		var forest_scene: PackedScene = optional_east_forest_scene if optional_east_forest_scene != null else EAST_FOREST
		map.add_child(forest_scene.instantiate())
	if batch_macro_grass_enabled:
		print("V70 grass batches: ", BATCH_MACRO_GRASS.install(map))
	if materials_only:
		for node_name: String in ["Props", "MacroVegetation", "ActionAnchors"]:
			var subject := map.get_node_or_null(node_name) as CanvasItem
			if subject != null:
				subject.visible = false
	var camera := Camera2D.new()
	camera.position = camera_center
	camera.zoom = camera_zoom
	camera.enabled = true
	add_child(camera)


func _add_material(map: Node2D, name: String, texture: Texture2D, depth: int) -> void:
	var sprite := Sprite2D.new()
	sprite.name = name
	sprite.texture = texture
	sprite.centered = false
	sprite.position = Vector2(680, 384)
	sprite.z_index = depth
	sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	map.add_child(sprite)


func _add_contact(map: Node2D, name: String, texture: Texture2D, at: Vector2) -> void:
	var sprite := Sprite2D.new()
	sprite.name = name
	sprite.texture = texture
	sprite.centered = false
	sprite.position = at
	sprite.z_index = -1
	sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	map.add_child(sprite)


func _add_water_repair(map: Node2D, texture: Texture2D) -> void:
	var sprite := Sprite2D.new()
	sprite.name = "PixelLabEastWaterContactV71"
	sprite.texture = texture
	sprite.centered = false
	sprite.position = Vector2(1152, 580)
	sprite.z_index = -3
	sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	map.add_child(sprite)
