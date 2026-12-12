extends Node2D
## Instanced Town world boundary. The base painter draws terrain and architecture;
## interior objects are individual PackedScene children in a Y-sorted layer.

const DEPTH_VISUAL_SCENE: PackedScene = preload(
	"res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_depth_visual.tscn")
const FURNISHING_SCENE: PackedScene = preload(
	"res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_furnishing.tscn")
const BUILDING_SCENE: PackedScene = preload(
	"res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_building.tscn")
const PROP_SCENE: PackedScene = preload(
	"res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_prop.tscn")

var _visuals: Dictionary = {}
var _site_projection: Dictionary = {}

func _draw() -> void:
	var town := get_parent()
	if town != null:
		town.call("draw_world", self)


func refresh() -> void:
	if not is_inside_tree():
		return
	_sync_site_shell()
	_sync_depth_visuals()
	queue_redraw()
	$Overlay.queue_redraw()


func _sync_site_shell() -> void:
	var town := get_parent()
	if town == null:
		return
	var projection: Dictionary = town.call("_world_site_shell")
	var site_shell := $SiteShell as Node2D
	if projection.is_empty():
		_site_projection.clear()
		site_shell.visible = false
		return
	if projection == _site_projection:
		return
	_site_projection = projection.duplicate(true)
	site_shell.visible = true
	site_shell.call("configure", projection["entry"], String(projection["floor_id"]))


func _sync_depth_visuals() -> void:
	var town := get_parent()
	if town == null:
		return
	var descriptors: Array = town.call("_world_depth_items")
	var desired: Dictionary = {}
	for index in range(descriptors.size()):
		var record: Dictionary = descriptors[index]
		var visual_id := String(record["visual_id"])
		desired[visual_id] = true
		var visual: Node2D = _visuals.get(visual_id, null)
		if visual == null or not is_instance_valid(visual):
			var packed := DEPTH_VISUAL_SCENE
			match String(record["kind"]):
				"furnishing":
					packed = FURNISHING_SCENE
				"building":
					packed = BUILDING_SCENE
				"scenery", "market":
					packed = PROP_SCENE
			visual = packed.instantiate() as Node2D
			visual.name = visual_id.replace(":", "_").replace(".", "_")
			$DepthSort.add_child(visual)
			_visuals[visual_id] = visual
		visual.call("configure", town, record)
	for key_variant in _visuals.keys():
		var visual_id := String(key_variant)
		if desired.has(visual_id):
			continue
		var stale := _visuals[visual_id] as Node2D
		stale.visible = false
		stale.queue_free()
		_visuals.erase(visual_id)
