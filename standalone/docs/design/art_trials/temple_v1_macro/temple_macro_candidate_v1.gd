extends Node2D
## Candidate-only material and route geometry around the native Temple district.

const TEMPLE := preload("res://labs/skeleton_lab/screens/encounter/maps/ruined_temple.tscn")
const WOODLAND_64 := preload("res://docs/design/art_trials/temple_v1_macro/temple_woodland_ground_64.png")
const WOODLAND_256 := preload("res://docs/design/art_trials/temple_v1_macro/temple_woodland_ground_256.png")
const PILGRIM_ROAD := preload("res://docs/design/art_trials/temple_v1_macro/temple_pilgrim_road_64.png")
const FOREST_BLOCK := preload("res://docs/design/art_trials/temple_v1_macro/temple_forest_block_v1.tscn")
const FOREST_FLOOR := preload("res://docs/design/art_trials/temple_v1_macro/temple_forest_floor_v1.gd")
const TREE_CONTACT := preload("res://docs/design/art_trials/temple_v1_macro/temple_tree_contact_v1.tscn")
const WALL_SAMPLE := preload("res://docs/design/art_trials/temple_v1_macro/temple_wall_sample_v1.tscn")
const RETAINING_WALL := preload("res://docs/design/art_trials/temple_v1_macro/temple_retaining_wall_128x64.png")
const TERRACE_FOUNDATION := preload("res://docs/design/art_trials/temple_v1_macro/temple_terrace_foundation_v1.tscn")
const FOREST_FRINGE := preload("res://docs/design/art_trials/temple_v1_macro/temple_forest_fringe_v17.tscn")
const FOREST_FRINGE_V18 := preload("res://docs/design/art_trials/temple_v1_macro/temple_forest_fringe_v18.tscn")
const UNDERSTORY_V18 := preload("res://docs/design/art_trials/temple_v1_macro/temple_understory_masses_v18.tscn")
const THRESHOLD_LANDING := preload("res://docs/design/art_trials/temple_v1_macro/temple_threshold_landing_v1.tscn")

@export var camera_center := Vector2(1024, 576)
@export var camera_zoom := Vector2(0.58, 0.58)
@export var use_large_ground := false
@export var optional_ground_texture: Texture2D
@export var forest_block_enabled := false
@export var forest_floor_enabled := false
@export var tree_contact_enabled := false
@export var optional_stair_contact_texture: Texture2D
@export var wall_sample_enabled := false
@export var wall_sample_scene: PackedScene
@export var foundation_sample_enabled := false
@export var terrace_foundation_enabled := false
@export var forest_fringe_enabled := false
@export var forest_fringe_v18_enabled := false
@export var understory_v18_enabled := false
@export var threshold_landing_enabled := false


func _ready() -> void:
	var map := TEMPLE.instantiate() as Node2D
	add_child(map)
	var old_ground := map.get_node("Ground") as CanvasItem
	old_ground.visible = false
	var woodland := TextureRect.new()
	woodland.name = "PixelLabWoodlandGroundV1"
	woodland.texture = optional_ground_texture if optional_ground_texture != null else (WOODLAND_256 if use_large_ground else WOODLAND_64)
	woodland.size = Vector2(2048, 1152)
	woodland.stretch_mode = TextureRect.STRETCH_TILE
	woodland.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	woodland.mouse_filter = Control.MOUSE_FILTER_IGNORE
	woodland.z_index = -11
	map.add_child(woodland)
	if understory_v18_enabled:
		map.add_child(UNDERSTORY_V18.instantiate())
	if forest_floor_enabled:
		print("Temple forest floor meshes: ", FOREST_FLOOR.install(map))
	var route := _make_south_road()
	map.add_child(route)
	if foundation_sample_enabled:
		var foundation := Sprite2D.new()
		foundation.name = "PixelLabTerraceFoundationSample"
		foundation.texture = RETAINING_WALL
		foundation.centered = false
		foundation.position = Vector2(808, 720)
		foundation.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		foundation.z_index = -10
		map.add_child(foundation)
	if terrace_foundation_enabled:
		map.add_child(TERRACE_FOUNDATION.instantiate())
	if threshold_landing_enabled:
		map.add_child(THRESHOLD_LANDING.instantiate())
	if optional_stair_contact_texture != null:
		var contact := Sprite2D.new()
		contact.name = "PixelLabStairContactCandidate"
		contact.texture = optional_stair_contact_texture
		contact.centered = false
		contact.position = Vector2(896, 680)
		contact.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		contact.z_index = -8
		map.add_child(contact)
	if forest_block_enabled:
		(map.get_node("Props") as Node2D).add_child(FOREST_BLOCK.instantiate())
	if tree_contact_enabled:
		(map.get_node("Props") as Node2D).add_child(TREE_CONTACT.instantiate())
	if forest_fringe_enabled:
		(map.get_node("Props") as Node2D).add_child(FOREST_FRINGE.instantiate())
	if forest_fringe_v18_enabled:
		(map.get_node("Props") as Node2D).add_child(FOREST_FRINGE_V18.instantiate())
	if wall_sample_enabled:
		var wall_scene: PackedScene = wall_sample_scene if wall_sample_scene != null else WALL_SAMPLE
		(map.get_node("Props") as Node2D).add_child(wall_scene.instantiate())
	var camera := Camera2D.new()
	camera.position = camera_center
	camera.zoom = camera_zoom
	add_child(camera)
	camera.make_current()
	print("Temple candidate: tiled PixelLab woodland and layered Bézier south route; forest block ", forest_block_enabled, " floor ", forest_floor_enabled, " tree contact ", tree_contact_enabled)
	for _frame in 6:
		await get_tree().process_frame
	get_tree().quit()


func _make_south_road() -> MeshInstance2D:
	var curve := make_south_curve()
	var points := curve.get_baked_points()
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for index in range(points.size() - 1):
		var a := points[index]
		var b := points[index + 1]
		var tangent := (b - a).normalized()
		var normal := Vector2(-tangent.y, tangent.x)
		for band in range(3):
			var offsets := [-42.0, -30.0, 30.0, 42.0]
			var alphas := [0.0, 0.92, 0.92, 0.0]
			var a0: Vector2 = a + normal * offsets[band]
			var a1: Vector2 = a + normal * offsets[band + 1]
			var b0: Vector2 = b + normal * offsets[band]
			var b1: Vector2 = b + normal * offsets[band + 1]
			_emit(builder, a0, alphas[band])
			_emit(builder, b0, alphas[band])
			_emit(builder, b1, alphas[band + 1])
			_emit(builder, a0, alphas[band])
			_emit(builder, b1, alphas[band + 1])
			_emit(builder, a1, alphas[band + 1])
	var road := MeshInstance2D.new()
	road.name = "PixelLabSouthPilgrimRoadV1"
	road.mesh = builder.commit()
	road.texture = PILGRIM_ROAD
	road.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	road.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	road.z_index = -10
	return road


static func make_south_curve() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 6.0
	curve.add_point(Vector2(1024, 768), Vector2.ZERO, Vector2(0, 52))
	curve.add_point(Vector2(1018, 833), Vector2(0, -36), Vector2(-68, 22))
	curve.add_point(Vector2(853, 893), Vector2(73, -23), Vector2(-36, 21))
	curve.add_point(Vector2(800, 972), Vector2(2, -55), Vector2(0, 70))
	curve.add_point(Vector2(800, 1152), Vector2.ZERO, Vector2.ZERO)
	return curve


func _emit(builder: SurfaceTool, point: Vector2, alpha: float) -> void:
	builder.set_color(Color(1, 1, 1, alpha))
	builder.set_uv(point / 64.0)
	builder.add_vertex(Vector3(point.x, point.y, 0))
