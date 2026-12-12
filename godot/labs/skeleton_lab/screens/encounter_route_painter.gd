class_name SkeletonEncounterRoutePainter
extends Node2D
## Native Wang terrain. Compound fields are local scenery, not traversal rules.

const CELL_SIZE := 16
const ATLAS_PATH := "res://labs/skeleton_lab/assets/qinghe_town_v3/terrain_dirt_grass_wang16.png"
const COMPOUND_CELL_SIZE := 32
const COMPOUND_DIRT_ATLAS := "res://labs/skeleton_lab/assets/compound_landscape_v1/dirt_grass_wang32.png"
const COMPOUND_FIELD_ATLAS := "res://labs/skeleton_lab/assets/compound_landscape_v1/field_grass_wang32.png"
const FIELD_ROUTE_CLEARANCE := 48.0
const GRASS := 1
const PATH := 0
const FIELD := 2

var _texture: Texture2D
var _world_size := Vector2.ZERO
var _route_paths: Array = []
var _tint := Color.WHITE
var _seed := 0
var _cell_size := CELL_SIZE
var _atlas_path := ATLAS_PATH
var _field_texture: Texture2D
var _compound := false
var _field_patches: Array = []
var _compound_cells: Array = []
var _crop_texture: Texture2D
var _crop_positions: Array = []
var _shade_variation := true
var _continuous := false
var _continuous_masks := PackedInt32Array()


func configure(texture: Texture2D, world_size: Vector2, route_paths: Array,
		tint: Color, seed: int, shade_variation := true) -> void:
	_texture = texture
	_world_size = world_size
	_route_paths = route_paths.duplicate(true)
	_tint = tint
	_seed = seed
	_shade_variation = shade_variation
	_cell_size = CELL_SIZE
	_atlas_path = ATLAS_PATH
	_field_texture = null
	_compound = false
	_continuous = false
	_continuous_masks = PackedInt32Array()
	_field_patches = []
	_compound_cells = []
	_crop_texture = null
	_crop_positions = []
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	queue_redraw()


## Continuous fields use one native16 material decision at each shared world
## vertex. Legacy configure retains its quarter-cell samples and tint behavior.
func configure_continuous(texture: Texture2D, world_size: Vector2,
		route_paths: Array, seed: int) -> void:
	configure(texture, world_size, route_paths, Color.WHITE, seed, false)
	_continuous = true
	_build_continuous_masks()
	queue_redraw()


func configure_compound(texture: Texture2D, field_texture: Texture2D,
		world_size: Vector2, route_paths: Array, field_patches: Array,
		crop_texture: Texture2D = null, crop_positions: Array = []) -> void:
	# Separate entry point preserves the old16px preview and its visual semantics.
	configure(texture, world_size, route_paths, Color.WHITE, 0)
	_cell_size = COMPOUND_CELL_SIZE
	_atlas_path = COMPOUND_DIRT_ATLAS
	_field_texture = field_texture
	_compound = true
	_field_patches = field_patches.duplicate(true)
	_crop_texture = crop_texture
	_crop_positions = crop_positions.duplicate(true)
	_build_compound_cells()
	queue_redraw()


func crop_positions() -> Array:
	return _crop_positions.duplicate(true)


func cell_size() -> int:
	return _cell_size


func painted_cell_count() -> int:
	return _columns() * _rows()


func atlas_path() -> String:
	return _atlas_path


func atlas_mask_at_cell(cell: Vector2i) -> int:
	if not _valid_cell(cell):
		return -1
	if _compound:
		return int((_compound_cells[cell.y * _columns() + cell.x] as Dictionary)["mask"])
	if _continuous:
		return _continuous_masks[cell.y * _columns() + cell.x]
	var origin := Vector2(cell.x * CELL_SIZE, cell.y * CELL_SIZE)
	var corners: Array[Vector2] = [
		origin + Vector2(4.0, 4.0),
		origin + Vector2(12.0, 4.0),
		origin + Vector2(4.0, 12.0),
		origin + Vector2(12.0, 12.0),
	]
	var bit_values: Array[int] = [1, 2, 4, 8]
	var mask := 0
	for index in corners.size():
		# The Qinghe atlas encodes grass as upper terrain (1) and path as lower (0).
		if not point_on_route(corners[index], _route_paths):
			mask |= bit_values[index]
	return mask


func cell_plan_at(cell: Vector2i) -> Dictionary:
	if not _valid_cell(cell):
		return {}
	var mask := atlas_mask_at_cell(cell)
	var use_field := _compound and bool(
		(_compound_cells[cell.y * _columns() + cell.x] as Dictionary)["field"])
	var tint := Color.WHITE
	if not _compound:
		var shade := float(posmod(cell.x * 13 + cell.y * 19 + _seed, 5) - 2) * 0.018 if _shade_variation else 0.0
		tint = Color(_tint.r + shade, _tint.g + shade, _tint.b + shade, _tint.a)
	return {"mask": mask, "field": use_field,
		"atlas_path": COMPOUND_FIELD_ATLAS if use_field else _atlas_path,
		"source": Rect2((mask % 4) * _cell_size, (mask / 4) * _cell_size,
			_cell_size, _cell_size),
		"destination": Rect2(Vector2(cell * _cell_size), Vector2.ONE * _cell_size),
		"tint": tint}


func _columns() -> int:
	return int(ceil(_world_size.x / float(_cell_size)))


func _rows() -> int:
	return int(ceil(_world_size.y / float(_cell_size)))


func _valid_cell(cell: Vector2i) -> bool:
	return cell.x >= 0 and cell.x < _columns() and cell.y >= 0 and cell.y < _rows()


func _build_continuous_masks() -> void:
	var columns := _columns()
	var rows := _rows()
	var stride := columns + 1
	var vertices := PackedByteArray()
	vertices.resize(stride * (rows + 1))
	for y in rows + 1:
		for x in columns + 1:
			vertices[y * stride + x] = GRASS if not point_on_route(
				Vector2(x, y) * CELL_SIZE, _route_paths) else PATH
	_continuous_masks.resize(columns * rows)
	for y in rows:
		for x in columns:
			var index := y * stride + x
			_continuous_masks[y * columns + x] = int(vertices[index]) \
				| (int(vertices[index + 1]) << 1) \
				| (int(vertices[index + stride]) << 2) \
				| (int(vertices[index + stride + 1]) << 3)


func _build_compound_cells() -> void:
	# One shared vertex decision gives both neighboring cells the same edge bits.
	# The atlas provides material detail; no per-cell tint creates a checkerboard.
	var vertices: Dictionary = {}
	for y in _rows() + 1:
		for x in _columns() + 1:
			vertices[Vector2i(x, y)] = _compound_material_at(Vector2(x, y) * _cell_size)
	for y in _rows():
		for x in _columns():
			var materials: Array[int] = [vertices[Vector2i(x, y)],
				vertices[Vector2i(x + 1, y)], vertices[Vector2i(x, y + 1)],
				vertices[Vector2i(x + 1, y + 1)]]
			var use_field := materials.has(FIELD) and not materials.has(PATH)
			var lower := FIELD if use_field else PATH
			var mask := 0
			for index in 4:
				if materials[index] != lower:
					mask |= 1 << index
			_compound_cells.append({"mask": mask, "field": use_field})


func _compound_material_at(point: Vector2) -> int:
	if point_on_route(point, _route_paths):
		return PATH
	# Keep a grass shoulder between different lower materials. This also means
	# visual field edges cannot paint over the existing narrow approach corridors.
	if point_on_route(point, _route_paths, FIELD_ROUTE_CLEARANCE):
		return GRASS
	for patch_v: Variant in _field_patches:
		if point_in_field_patch(point, patch_v as Dictionary):
			return FIELD
	return GRASS


static func point_in_field_patch(point: Vector2, patch: Dictionary) -> bool:
	var values := patch.get("rect", []) as Array
	if values.size() != 4:
		return false
	var rect := Rect2(float(values[0]), float(values[1]), float(values[2]), float(values[3]))
	if not rect.has_point(point):
		return false
	var radius := float(patch.get("corner_radius", 32.0))
	var inner := rect.grow(-radius)
	return point.distance_to(point.clamp(inner.position, inner.end)) <= radius


static func point_on_route(point: Vector2, route_paths: Array, clearance: float = 0.0) -> bool:
	for route_value: Variant in route_paths:
		if not route_value is Dictionary:
			continue
		var route := route_value as Dictionary
		var half_width := float(route.get("half_width", 0.0)) + clearance
		var points := route.get("points", []) as Array
		for index in range(points.size() - 1):
			var start := points[index] as Vector2
			var finish := points[index + 1] as Vector2
			var segment := finish - start
			var length_squared := segment.length_squared()
			if length_squared <= 0.001:
				continue
			var amount := clampf((point - start).dot(segment) / length_squared, 0.0, 1.0)
			if point.distance_to(start + segment * amount) <= half_width:
				return true
	return false


func _draw() -> void:
	if _texture == null:
		return
	for y in _rows():
		for x in _columns():
			var cell := Vector2i(x, y)
			var plan := cell_plan_at(cell)
			var texture := _field_texture if bool(plan["field"]) else _texture
			if texture != null:
				draw_texture_rect_region(texture, plan["destination"] as Rect2,
					plan["source"] as Rect2, plan["tint"] as Color)
	if _crop_texture != null:
		for point_v: Variant in _crop_positions:
			var point := point_v as Array
			draw_texture(_crop_texture, Vector2(float(point[0]), float(point[1])))
