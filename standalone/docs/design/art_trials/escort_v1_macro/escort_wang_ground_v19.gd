@tool
extends "res://docs/design/art_trials/escort_v1_macro/escort_wang_ground_v8.gd"
## Opt-in macro land use: soil follows the three roads and worked eastern plots.
## The approved yard sheet is still a separate instance above this mesh.


func _is_grass(point: Vector2, south: Curve2D, west: Curve2D, east: Curve2D) -> bool:
	var road_distance := minf(point.distance_to(south.get_closest_point(point)),
		minf(point.distance_to(west.get_closest_point(point)),
			point.distance_to(east.get_closest_point(point))))
	var shoulder := 46.0 + 4.0 * sin(point.x * 0.039 + point.y * 0.017)
	if road_distance < shoulder:
		return false

	# Preserve soil immediately under the separate yard painting, but avoid a
	# broad, rectangular brown outline around its whole 688 x 384 boundary.
	if point.x >= 680.0 and point.x <= 1368.0 and point.y >= 384.0 and point.y <= 768.0:
		return false
	var nearest := Vector2(clampf(point.x, 680.0, 1368.0),
		clampf(point.y, 384.0, 768.0))
	var yard_distance := point.distance_to(nearest)
	var yard_shoulder := 6.0 + 5.0 * sin(point.x * 0.033 + point.y * 0.014)
	if yard_distance < yard_shoulder:
		return false

	# Worked earth has irregular, continuous margins around both crop blocks.
	# Native 32 px Wang transitions smooth these boundaries without another
	# repeated full-frame road texture.
	var east_margin := (1705.0 + 18.0 * sin(point.y * 0.019)
		+ 10.0 * sin(point.y * 0.044 + 1.4))
	var north_top := 170.0 + 15.0 * sin(point.x * 0.022)
	var north_bottom := 604.0 + 17.0 * sin(point.x * 0.017 + 0.7)
	var south_top := 736.0 + 17.0 * sin(point.x * 0.022 - 0.3)
	var south_bottom := 1110.0 + 20.0 * sin(point.x * 0.018 + 1.1)
	if point.x > east_margin and point.x < 2094.0:
		if point.y > north_top and point.y < north_bottom:
			return false
		if point.y > south_top and point.y < south_bottom:
			return false

	# The forest and the broad southern approach keep uninterrupted grass cover.
	return true
