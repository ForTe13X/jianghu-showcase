class_name SkeletonEncounterLayeredRegion
extends Node2D
## Presentation only. Attach once after legacy scenery/actors have been built,
## before restoring a requested player position against the final blockers.

const FOOT_OFFSET := Vector2(12, 33)
const LEGACY_CONTACT := Vector2(0.5, 0.93)
const LEGACY_SHADE_SHADER := """
shader_type canvas_item;
uniform vec4 previous_shade : source_color;
void fragment() {
	COLOR.rgb = mix(COLOR.rgb, previous_shade.rgb, previous_shade.a);
}
"""

var last_error := ""
var _screen: SkeletonLegacyEncounterView
var _depth: Node2D
var _player_view: Sprite2D
var _shadow_view: Polygon2D
var _actor_views: Dictionary = {}
var _report: Dictionary = {}


## Convert an authored JSON manifest to a descriptor holding imported resources.
## An empty result means invalid geometry or a missing imported texture. Relative
## object paths resolve under base_dir; no source PNG decoding happens at runtime.
static func descriptor_from_manifest(manifest: Dictionary, ground: Texture2D,
		base_dir: String) -> Dictionary:
	var result := {
		"ground": ground,
		"ground_origin": _read_vector(manifest.get("ground_origin")),
		"ground_size": _read_vector(manifest.get("ground_size")),
		"ownership_core": _read_rect(manifest.get("ownership_core")),
		"objects": [],
	}
	var objects_v: Variant = manifest.get("objects")
	if not (objects_v is Array):
		return {}
	for object_v in objects_v as Array:
		if not (object_v is Dictionary):
			return {}
		var object := object_v as Dictionary
		var path := String(object.get("path", ""))
		if not path.begins_with("res://"):
			path = base_dir.path_join(path)
		if not path.begins_with("res://") or not ResourceLoader.exists(path, "Texture2D"):
			return {}
		var bases_v: Variant = object.get("world_footprints")
		if not (bases_v is Array):
			return {}
		var bases: Array[Rect2] = []
		for base_v in bases_v as Array:
			bases.append(_read_rect(base_v))
		(result["objects"] as Array).append({
			"name": String(object.get("name", "")),
			"texture": load(path) as Texture2D,
			"world_top_left": _read_vector(object.get("world_top_left")),
			"world_foot": _read_vector(object.get("world_foot")),
			"world_footprints": bases,
		})
	return result if validate_descriptor(result).is_empty() else {}


static func validate_descriptor(descriptor: Dictionary) -> String:
	if not descriptor.has_all(["ground", "ground_origin", "ground_size", "ownership_core", "objects"]):
		return "missing ground, ownership or objects"
	if not (descriptor["ground"] is Texture2D):
		return "missing imported ground texture"
	var ground := descriptor["ground"] as Texture2D
	if not _imported_texture(ground) or not _finite_vector(descriptor["ground_origin"]) \
			or not _finite_vector(descriptor["ground_size"]):
		return "invalid ground resource or placement"
	var size: Vector2 = descriptor["ground_size"]
	if size != ground.get_size() or size.x <= 0.0 or size.y <= 0.0:
		return "ground must use its native texture dimensions"
	if not _positive_rect(descriptor["ownership_core"]):
		return "invalid ownership core"
	var bounds := Rect2(descriptor["ground_origin"] as Vector2, size)
	if not bounds.encloses(descriptor["ownership_core"] as Rect2):
		return "ground must cover the ownership core"
	if not (descriptor["objects"] is Array) or (descriptor["objects"] as Array).is_empty():
		return "missing layered objects"
	var names: Dictionary = {}
	for object_v in descriptor["objects"] as Array:
		if not (object_v is Dictionary):
			return "invalid layered object"
		var object := object_v as Dictionary
		if not object.has_all(["name", "texture", "world_top_left", "world_foot", "world_footprints"]):
			return "incomplete layered object"
		var object_name := String(object["name"])
		if object_name.is_empty() or names.has(object_name) or not (object["texture"] is Texture2D):
			return "object names must be unique and textures must be imported resources"
		if not _imported_texture(object["texture"] as Texture2D):
			return "object texture must use an imported res:// resource"
		names[object_name] = true
		if not _finite_vector(object["world_top_left"]) or not _finite_vector(object["world_foot"]) \
				or not (object["world_footprints"] is Array):
			return "invalid object placement or bases"
		for base_v in object["world_footprints"] as Array:
			if not _positive_rect(base_v):
				return "object bases must be finite rectangles with positive dimensions"
	return ""


func attach(screen: SkeletonLegacyEncounterView, descriptor: Dictionary) -> bool:
	last_error = validate_descriptor(descriptor)
	if not last_error.is_empty():
		return false
	if _screen != null or get_parent() != null:
		last_error = "layered region must attach once to a fresh screen"
		return false
	if screen == null or screen.biome_profile() != "bamboo_pass":
		last_error = "this descriptor is for the Bamboo presentation"
		return false
	var core: Rect2 = descriptor["ownership_core"]
	if not core.encloses(screen._backdrop.get_rect()):
		last_error = "ownership must cover the entire retired district backdrop"
		return false
	for base_v in screen._template["blockers"] as Array:
		var district_base := _read_rect(base_v)
		district_base.position += screen._district_origin
		if not core.encloses(district_base):
			last_error = "ownership must cover every retired district base"
			return false
	var kept_props: Array[Dictionary] = []
	var kept_nature: Array[TextureRect] = []
	var retired_props := 0
	var retired_nature := 0
	# One selection drives both the retained visuals and their collision rebuild.
	# A canopy crossing the core boundary never owns its outside ground contact.
	for layer in [screen._prop_layer, screen._nature_layer]:
		for child in layer.get_children():
			if child.is_queued_for_deletion():
				continue
			var source := child as TextureRect
			if source == null or source.texture == null or source.material != null \
					or source.stretch_mode != TextureRect.STRETCH_KEEP_ASPECT_CENTERED:
				last_error = "legacy scenery must be an unshaded aspect-centered TextureRect"
				return false
			if not source.position.is_finite() or not source.size.is_finite() \
					or source.size.x <= 0.0 or source.size.y <= 0.0:
				last_error = "legacy scenery must have finite native placement"
				return false
			if not source.visible:
				continue
			if core.has_point(source.position + source.size * LEGACY_CONTACT):
				if layer == screen._prop_layer:
					retired_props += 1
				else:
					retired_nature += 1
				continue
			if layer == screen._prop_layer:
				var kind := _legacy_kind(source.texture.resource_path)
				if kind.is_empty():
					last_error = "unknown retained legacy prop source: " + source.texture.resource_path
					return false
				kept_props.append({"source": source, "kind": kind})
			else:
				kept_nature.append(source)
	# All fallible descriptor/source checks finish before screen mutation.
	_screen = screen
	name = "LayeredBambooRegion"
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	var ground := Sprite2D.new()
	ground.name = "Ground"
	ground.texture = descriptor["ground"] as Texture2D
	ground.centered = false
	ground.position = descriptor["ground_origin"] as Vector2
	add_child(ground)
	_depth = Node2D.new()
	_depth.name = "Depth"
	_depth.y_sort_enabled = true
	add_child(_depth)
	var legacy_material := ShaderMaterial.new()
	var shader := Shader.new()
	shader.code = LEGACY_SHADE_SHADER
	legacy_material.shader = shader
	legacy_material.set_shader_parameter("previous_shade",
		screen._shade.color * screen._shade.modulate * screen._shade.self_modulate)
	screen._blockers.clear()
	for item in kept_props:
		var source := item["source"] as TextureRect
		_add_legacy_view(source, legacy_material)
		screen._add_prop_blocker(String(item["kind"]), source.position, source.size)
	for source in kept_nature:
		_add_legacy_view(source, legacy_material)
	for object_v in descriptor["objects"] as Array:
		var object := object_v as Dictionary
		var view := _new_view(String(object["name"]))
		view.texture = object["texture"] as Texture2D
		var foot: Vector2 = object["world_foot"]
		(view.get_parent() as Node2D).position = foot
		view.position = (object["world_top_left"] as Vector2) - foot
		for base_v in object["world_footprints"] as Array:
			screen._blockers.append(base_v as Rect2)
	var final_bases: Array[Rect2] = []
	for base in screen._blockers:
		if not final_bases.has(base):
			final_bases.append(base)
	screen._blockers.assign(final_bases)
	_player_view = _new_view("PlayerView")
	_shadow_view = Polygon2D.new()
	_shadow_view.polygon = screen._player_shadow.polygon
	_shadow_view.color = screen._player_shadow.color
	_shadow_view.modulate = screen._player_shadow.modulate
	_shadow_view.self_modulate = screen._player_shadow.self_modulate
	var player_foot := _player_view.get_parent() as Node2D
	player_foot.add_child(_shadow_view)
	player_foot.move_child(_shadow_view, 0)
	for actor_name in screen._actors_by_name:
		_actor_views[actor_name] = _new_view("ActorView_" + String(actor_name))
	screen._world_root.add_child(self)
	screen._world_root.move_child(self, screen._shade.get_index() + 1)
	for original in [screen._backdrop, screen._prop_layer, screen._nature_layer,
			screen._actor_layer, screen._player, screen._player_shadow]:
		(original as CanvasItem).visible = false
	_report = {"retained_props": kept_props.size(), "retired_props": retired_props,
		"retained_nature": kept_nature.size(), "retired_nature": retired_nature,
		"objects": (descriptor["objects"] as Array).size(), "blockers": final_bases.size()}
	sync()
	return true


## Call after the screen updates movement, animation and patrols. AtlasTexture
## references and source positions remain owned by the original screen nodes.
func sync() -> void:
	if not is_instance_valid(_screen):
		return
	_sync_view(_screen._player, _player_view, FOOT_OFFSET)
	_shadow_view.position = _screen._player_shadow.position \
		- (_player_view.get_parent() as Node2D).position
	for actor_name in _actor_views:
		var source := _screen._actors_by_name.get(actor_name) as TextureRect
		var view := _actor_views[actor_name] as Sprite2D
		if not is_instance_valid(source):
			view.visible = false
			continue
		view.visible = source.visible
		_sync_view(source, view, Vector2(source.size.x * 0.5, source.size.y - 3.0))


func report() -> Dictionary:
	return _report.duplicate(true)


func _add_legacy_view(source: TextureRect, material: ShaderMaterial) -> void:
	var view := _new_view("Legacy_" + source.name)
	view.material = material
	_sync_view(source, view, source.size * LEGACY_CONTACT)


func _new_view(view_name: String) -> Sprite2D:
	var foot := Node2D.new()
	foot.name = view_name
	_depth.add_child(foot)
	var view := Sprite2D.new()
	view.centered = false
	foot.add_child(view)
	return view


static func _sync_view(source: TextureRect, view: Sprite2D, foot: Vector2) -> void:
	view.texture = source.texture
	var native_size := source.texture.get_size()
	var factor := minf(source.size.x / native_size.x, source.size.y / native_size.y)
	view.scale = Vector2.ONE * factor
	var padding := (source.size - native_size * factor) * 0.5 \
		if source.stretch_mode == TextureRect.STRETCH_KEEP_ASPECT_CENTERED else Vector2.ZERO
	(view.get_parent() as Node2D).position = source.position + foot
	view.position = padding - foot
	view.modulate = source.modulate
	view.self_modulate = source.self_modulate
	view.flip_h = source.flip_h
	view.flip_v = source.flip_v


static func _legacy_kind(path: String) -> String:
	for kind in SkeletonLegacyEncounterView.BIOME_PROP_PATHS:
		if String(SkeletonLegacyEncounterView.BIOME_PROP_PATHS[kind]) == path:
			return String(kind)
	return ""


static func _finite_vector(value: Variant) -> bool:
	return value is Vector2 and (value as Vector2).is_finite()


static func _imported_texture(texture: Texture2D) -> bool:
	return texture != null and texture.resource_path.begins_with("res://") \
		and ResourceLoader.exists(texture.resource_path, "Texture2D") \
		and texture.get_width() > 0 and texture.get_height() > 0


static func _positive_rect(value: Variant) -> bool:
	if not (value is Rect2):
		return false
	var rect := value as Rect2
	return rect.position.is_finite() and rect.size.is_finite() \
		and rect.size.x > 0.0 and rect.size.y > 0.0


static func _read_vector(value: Variant) -> Vector2:
	if not (value is Array) or (value as Array).size() != 2:
		return Vector2.INF
	var numbers := value as Array
	for number in numbers:
		if not (number is int or number is float):
			return Vector2.INF
	return Vector2(float(numbers[0]), float(numbers[1]))


static func _read_rect(value: Variant) -> Rect2:
	if not (value is Array) or (value as Array).size() != 4:
		return Rect2(Vector2.INF, Vector2.ZERO)
	var numbers := value as Array
	return Rect2(_read_vector(numbers.slice(0, 2)), _read_vector(numbers.slice(2, 4)))
