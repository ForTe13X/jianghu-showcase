class_name SkeletonQingheCompoundLocalMaps
extends RefCounted
## Presentation-only compound maps projected from the public Qinghe source.
## The continuous renderer assembles native objects on one shared ground plane.
## Retained district metadata pins compatibility geometry, never a foreign
## encounter, resource pool, discovery fact or persistent location identity.

const ART := "res://labs/skeleton_lab/assets/encounter_tiles/"
const TOWN_ART := "res://labs/skeleton_lab/assets/qinghe_town_v3/"
const LANDSCAPE_ART := "res://labs/skeleton_lab/assets/compound_landscape_v1/"
const DEPTH_ART := "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/"
const FARMLAND_BANK_TEXTURES := [DEPTH_ART + "farmland_bank_west288x160.png",
	DEPTH_ART + "farmland_bank_south288x112.png", DEPTH_ART + "farmland_bank_east144x320.png"]
const FARMLAND_BANK_SIZES := [[288, 160], [288, 112], [144, 320]]
const LANDSCAPE_KIT_ID := "qinghe.compound_landscape_v1"
const WORLD_SIZE := [3072, 2048]
const PROFILE_SOURCE := {
	"town": "tile.qinghe.abandoned_escort",
	"bamboo_pass": "tile.qinghe.bamboo_road",
	"temple_wood": "tile.qinghe.ruined_temple",
	"bandit_foothill": "tile.qinghe.blackwind_foothill",
	"escort_farmland": "tile.qinghe.abandoned_escort",
	"burial_wetland": "tile.qinghe.mass_grave",
	"cliff_approach": "tile.qinghe.stone_buddha_cliff",
}
const SECONDARY_SOURCES := {
	"town": ["tile.qinghe.bamboo_road", "tile.qinghe.ruined_temple"],
	"bamboo_pass": ["tile.qinghe.ruined_temple", "tile.qinghe.abandoned_escort"],
	"temple_wood": ["tile.qinghe.stone_buddha_cliff", "tile.qinghe.bamboo_road"],
	"bandit_foothill": ["tile.qinghe.abandoned_escort", "tile.qinghe.stone_buddha_cliff"],
	"escort_farmland": ["tile.qinghe.bamboo_road", "tile.qinghe.ruined_temple"],
	"burial_wetland": ["tile.qinghe.ruined_temple", "tile.qinghe.abandoned_escort"],
	"cliff_approach": ["tile.qinghe.bamboo_road", "tile.qinghe.ruined_temple"],
}
const PROFILE_BENDS := {
	"town": [240, 760, 1900],
	"bamboo_pass": [360, 640, 1780],
	"temple_wood": [220, 820, 1820],
	"bandit_foothill": [460, 700, 1720],
	"escort_farmland": [300, 900, 1880],
	"burial_wetland": [420, 760, 1800],
	"cliff_approach": [560, 680, 1660],
}


static func compose(tile_id: String, definition: Dictionary, source_tile: Dictionary,
		base_templates: Dictionary) -> Dictionary:
	var profile := String(definition.get("local_profile", ""))
	if not PROFILE_SOURCE.has(profile) or String(definition.get("tile_id", "")) != tile_id:
		return {}
	var source_id := tile_id if base_templates.has(tile_id) else String(PROFILE_SOURCE[profile])
	var result := (base_templates[source_id] as Dictionary).duplicate(true)
	result["id"] = "encounter_tile.qinghe." + tile_id.get_slice(".", 2) + "_compound"
	result["display_name"] = String(definition.get("display_name", result["display_name"]))
	result["subtitle"] = "沿山径探索各处 · 屋舍可进入 · 交战需主动确认"
	result["world_size"] = WORLD_SIZE.duplicate()
	result["local_profile"] = profile
	result["local_definition_id"] = tile_id
	if definition.has("edge_ports"):
		result["edge_ports"] = (definition["edge_ports"] as Array).duplicate(true)
	# The existing primary source placement deliberately stays intact. New regions
	# reuse its native artwork and local collision without importing its authority.
	result["district_origin"] = [680, 384]
	if profile == "town":
		result["biome_profile"] = "escort_farmland"
	var seed := _tile_seed(tile_id)
	result["biome_seed"] = seed
	var extra_ids := SECONDARY_SOURCES[profile] as Array
	var origins := [[1192, 832], [2088, 1344]]
	var extras: Array = []
	for index in 2:
		var district_source := base_templates[String(extra_ids[index])] as Dictionary
		extras.append({
			"id": "district_%d" % (index + 2),
			"backdrop": district_source["backdrop"], "origin": origins[index],
			"size": [688, 384], "blockers": (district_source["blockers"] as Array).duplicate(true),
		})
	result["extra_districts"] = extras
	result["local_locations"] = _locations(definition)
	var authored_eastern := tile_id == SkeletonEasternFieldsLayout.TILE_ID
	var authored_bamboo := tile_id == SkeletonBambooRoadLayout.TILE_ID
	if authored_eastern or authored_bamboo:
		var bounds := SkeletonEasternFieldsLayout.location_bounds() if authored_eastern \
			else SkeletonBambooRoadLayout.location_bounds()
		for index in bounds.size():
			result["local_locations"][index]["bounds"] = bounds[index]["bounds"]
	if authored_eastern:
		result["route_paths"] = SkeletonEasternFieldsLayout.route_paths()
	elif authored_bamboo:
		result["route_paths"] = SkeletonBambooRoadLayout.route_paths()
	else:
		result["route_paths"] = _routes(profile, seed, result)
	for port_v: Variant in result.get("edge_ports", []) as Array:
		var port := port_v as Dictionary
		var points: Array = []
		for position_v: Variant in port["approach_points"] as Array:
			# Port coordinates are player origins; the road is centered under
			# their actual feet. Existing shared scenery guards read these paths.
			points.append(_add(position_v as Array, [12, 33]))
		(result["route_paths"] as Array).append({"half_width": 42.0,
			"points": points, "edge_port_id": port["id"]})
	result["region_blockers"] = _region_blockers(profile)
	result["region_props"] = _props(profile, seed, result)
	result["landscape_kit"] = _landscape_kit(profile, result)
	if authored_eastern or authored_bamboo:
		# Each coherent scene owns its authored vegetation/architecture. Keep the
		# exact keeper prop and legacy kit metadata for their existing consumers;
		# no old overlay, fake crop raster or duplicate keeper solid is admitted.
		result["region_props"] = [result["region_props"][0]]
		result["landscape_kit"]["field_patches"] = []
		result["landscape_kit"]["crop_positions"] = []
		if authored_eastern:
			result["eastern_fields_layout"] = SkeletonEasternFieldsLayout.definition()
		else:
			result["bamboo_road_layout"] = SkeletonBambooRoadLayout.definition()
	result["interiors"] = {"keeper_hut": _interior(profile)}
	if not base_templates.has(tile_id):
		_bind_source_actions(result, source_tile, base_templates)
	_author_actions(result, source_tile, definition)
	for actor_v: Variant in result["actors"] as Array:
		var actor := actor_v as Dictionary
		# Retained patrol diagonals clipped the original south solids. Give the
		# native actor foot a clear corner; no canonical character fact changes.
		if String(actor["name"]) == "拾荒客":
			actor["patrol"] = [[470, 196], [512, 224], [448, 224], [448, 244]]
		elif String(actor["name"]) == "断臂罗汉":
			actor["patrol"] = [[526, 124], [582, 142], [532, 144]]
	if tile_id == SkeletonGameState.BOSS_TILE:
		# This standing boss belongs to the host's explicit existing BOSS_TILE
		# relation, not the tile's random encounter table. Its own action kind
		# keeps that authority separate and still requires actual proximity.
		(result["actors"] as Array).append({"name": "金刚尊者", "role": "hostile",
			"texture": "res://labs/skeleton_lab/assets/sprites/guardian_jinzhong.png", "position": [328, 164],
			"patrol": [[328, 164]], "speed": 0, "awareness": 64})
		(result["actions"] as Array).append({"id": "challenge_boss", "kind": "boss",
			"label": "挑战金刚尊者", "detail": "靠近残殿供台，向金刚尊者请战。",
			"position": [340, 182], "encounter_id": SkeletonGameState.BOSS_ENC,
			"actor_name": "金刚尊者"})
	result["continuous_landscape"] = SkeletonContinuousFieldLayout.build(result)
	return result


static func _landscape_kit(profile: String, template: Dictionary) -> Dictionary:
	var patches: Array = []
	if profile in ["escort_farmland", "town"]:
		# Small cultivated clearings surround the existing districts. These are
		# visual soil only: no crop, resource, movement cost or collision identity.
		for rect: Array in [[96, 496, 352, 224], [480, 1376, 608, 288],
				[1760, 96, 352, 224], [2048, 992, 288, 192],
				[2080, 1840, 512, 144], [2656, 832, 288, 288]]:
			patches.append({"rect": rect.duplicate(), "corner_radius": 48})
	var crops: Array = []
	for patch_v: Variant in patches:
		var patch := patch_v as Dictionary
		var rect := patch["rect"] as Array
		for y in range(int(rect[1]) + 32, int(rect[1]) + int(rect[3]) - 95, 96):
			for x in range(int(rect[0]) + 64, int(rect[0]) + int(rect[2]) - 95, 128):
				if crop_placement_is_clear(Vector2(x, y), patch, template):
					crops.append([x, y])
	var kit := {"id": LANDSCAPE_KIT_ID, "cell_size": 32,
		"dirt_atlas": LANDSCAPE_ART + "dirt_grass_wang32.png",
		"field_atlas": LANDSCAPE_ART + "field_grass_wang32.png",
		"field_patches": patches, "crop_overlay": LANDSCAPE_ART + "short_crops64.png",
		"crop_positions": crops}
	if profile in ["escort_farmland", "town"]:
		kit["bank_patches"] = FARMLAND_BANK_TEXTURES.duplicate()
	return kit


static func crop_placement_is_clear(position: Vector2, patch: Dictionary, template: Dictionary) -> bool:
	var values := patch["rect"] as Array
	var inner := Rect2(float(values[0]), float(values[1]), float(values[2]), float(values[3])).grow(-32)
	var radius := maxf(0.0, float(patch["corner_radius"]) - 32.0)
	var core := inner.grow(-radius)
	# Center clearance plus the full half-diagonal conservatively protects every
	# pixel of the64px overlay from every route segment, including diagonal ones.
	if _near_route(position + Vector2(32, 32), template["route_paths"] as Array,
			80.0 + Vector2(32, 32).length()):
		return false
	# Five-by-five samples keep the overlay inside the rounded cultivated patch,
	# with32px to its boundary and80px route clearance (48px shoulder +32px).
	for y in range(0, 65, 16):
		for x in range(0, 65, 16):
			var point := position + Vector2(x, y)
			if not inner.has_point(point) or point.distance_to(point.clamp(core.position, core.end)) > radius:
				return false
	var crop_bounds := Rect2(position, Vector2(64, 64))
	for prop_v: Variant in template["region_props"] as Array:
		var prop := prop_v as Dictionary
		var prop_position := prop["position"] as Array
		var prop_size := prop["size"] as Array
		var prop_bounds := Rect2(float(prop_position[0]), float(prop_position[1]),
			float(prop_size[0]), float(prop_size[1])).grow(16)
		if crop_bounds.intersects(prop_bounds):
			return false
	return true


static func _locations(definition: Dictionary) -> Array:
	var result: Array = []
	var bounds := [[384, 256, 1024, 576], [1136, 784, 800, 512], [2032, 1296, 800, 512]]
	var locations := definition.get("locations", []) as Array
	for index in locations.size():
		var location := locations[index] as Dictionary
		result.append({"id": location["id"], "display_name": location["display_name"],
			"anchor": (location["anchor"] as Array).duplicate(),
			"bounds": bounds[index].duplicate()})
	result.append({"id": "location.qinghe." + String(definition["tile_id"]).get_slice(".", 2)
		+ ".keeper_hut", "display_name": "守路人小舍", "bounds": [336, 912, 320, 320],
		"anchor": [480, 1140]})
	return result


static func _routes(profile: String, seed: int, template: Dictionary) -> Array:
	var bends := PROFILE_BENDS[profile] as Array
	var west := mini(int(bends[0]) + posmod(seed, 5) * 16, 336)
	var north := int(bends[1]) / 4 + posmod(seed, 3) * 24
	var south := int(bends[2]) - posmod(seed, 4) * 16
	var primary_spawn := _add(template["district_origin"], template["player_spawn"])
	var extras := template["extra_districts"] as Array
	var second_x := 1480 if String(extras[0]["backdrop"]).contains("bamboo_wilderness") else 1536
	var third_x := 2376 if String(extras[1]["backdrop"]).contains("bamboo_wilderness") else 2432
	var second_width := 16.0 if second_x == 1480 else 28.0
	var third_width := 16.0 if third_x == 2376 else 28.0
	var second_points := [[1088, 1264], [second_x, 1264], [second_x, 992]]
	if second_x != 1536:
		second_points.append([1536, 992])
	var third_points := [[1928, 1264], [2432, 1264], [2656, 1216], [2864, 1264],
		[2944, 1440], [2912, 1640], [2864, 1768], [third_x, 1768], [third_x, 1504]]
	if third_x != 2432:
		third_points.append([2432, 1504])
	return [
		# Open-country connectors bend around the existing named places. Keep
		# graph junctions and final narrow approaches exact; these are actual
		# shared paint/clearance/bridge paths, not a cosmetic second road graph.
		{"half_width": 42.0, "points": [[64, 816], [west, 848], [640, 816],
			[1004, 816], [1088, 816], [1048, 1000], [1088, 1152], [1088, 1264],
			[1312, 1320], [1536, 1264], [1744, 1304], [1928, 1264],
			[2000, 1400], [2000, 1600], [1928, 1768], [2208, 1816],
			[2432, 1768], [2720, 1824], [3000, 1768]]},
		{"half_width": 16.0, "points": [primary_spawn, [1004, 816]]},
		# Feet lie 33px below the sprite position. Transfer y767 puts their
		# center at800, between original primary bottoms768 and extra tops832.
		# A24px half-width retains8px of actual corridor clearance on both sides.
		{"half_width": 24.0, "points": [[640, 816], [608, 680], [640, 512],
			[576, 400], [592, north + 100], [640, north], [864, north - 48],
			[1152, north + 32], [1472, north], [1536, north + 200],
			[1520, 450], [1472, 767], [1088, 767], [1088, 816]]},
		{"half_width": 24.0, "points": [[1088, 816], [1088, 767], [1472, 767],
			[1496, 656], [1472, 448], [1704, 400], [1816, 424], [1928, 448],
			[1984, 616], [1952, 848], [1928, 1024], [1928, 1264], [1536, 1264]]},
		{"half_width": second_width, "points": second_points},
		{"half_width": 34.0, "points": [[640, 816], [west, 864], [west - 32, 1040], [west, 1248],
			[480, 1248], [480, 1168], [480, 1140]]},
		{"half_width": 32.0, "points": [[480, 1248], [west, 1440], [west - 32, 1616], [west, south],
			[736, south + 32], [1088, south], [1312, maxi(south - 48, 1632)], [1536, south], [1928, 1768]]},
		{"half_width": third_width, "points": third_points},
		{"half_width": 34.0, "points": [[2432, 1264], [2544, 1040], [2496, 872],
			[2432, 720], [2720, 672], [2880, 704], [3008, 720]]},
	]


static func _region_blockers(profile: String) -> Array:
	# These short ridges and banks split the network into alternative corridors.
	# Their endpoints leave the authored junctions and district approaches open.
	match profile:
		"burial_wetland": return [[736, 1056, 256, 192], [1392, 1456, 336, 112], [2160, 592, 160, 320]]
		"cliff_approach": return [[736, 1056, 256, 256], [1392, 1456, 336, 128], [2128, 464, 192, 416]]
		"escort_farmland", "town": return [[704, 1072, 288, 160], [1440, 1456, 288, 112], [2160, 512, 144, 320]]
		"bandit_foothill": return [[752, 1040, 240, 240], [1392, 1456, 320, 144], [2160, 464, 160, 416]]
		_: return [[736, 1056, 256, 192], [1424, 1456, 304, 112], [2160, 512, 160, 320]]


static func _props(profile: String, seed: int, template: Dictionary) -> Array:
	var result: Array = []
	# A native farmstead is the explorable small-house exterior, with an explicit
	# entrance below its footprint. It is not a resized landmark district image.
	result.append(_prop(TOWN_ART + "house_granary.png", [384, 960], [192, 176],
		[[18, 44, 156, 112]]))
	if profile in ["escort_farmland", "town"]:
		result.append_array(_edge_ground_props(seed, template, result))
	return result


static func _edge_ground_props(seed: int, template: Dictionary, scenery: Array) -> Array:
	# Low vegetation connects retained district skirts and field margins. Its
	# native pixels stay outside the routes; no collider or resource is authored.
	var result: Array = []
	var strips := [[736, 320, 576, 32], [1368, 448, 32, 224],
		[2056, 1408, 32, 256], [2096, 960, 192, 32], [624, 1760, 448, 32]]
	var occupied: Dictionary = {}
	var districts: Array[Rect2] = [Rect2(_point(template["district_origin"]), Vector2(688, 384))]
	for district_v: Variant in template["extra_districts"] as Array:
		districts.append(Rect2(_point((district_v as Dictionary)["origin"]), Vector2(688, 384)))
	for strip_index in strips.size():
		var strip := strips[strip_index] as Array
		var horizontal := int(strip[2]) > int(strip[3])
		var length := int(strip[2] if horizontal else strip[3])
		for cluster in range(0, length - 31, 96):
			for member in 2:
				var along := mini(cluster + member * 32 + posmod(seed + strip_index * 19 + cluster, 17), length - 32)
				var position := Vector2(int(strip[0]) + (along if horizontal else 0),
					int(strip[1]) + (0 if horizontal else along))
				var bounds := Rect2(position, Vector2(32, 32))
				if SkeletonContinuousFieldLayout.point_is_water(bounds.get_center()):
					continue
				if _near_route(bounds.get_center(), template["route_paths"] as Array, 16.0 + Vector2(16, 16).length()):
					continue
				var clear := true
				for district in districts:
					clear = clear and not bounds.intersects(district)
				for prop_v: Variant in scenery:
					var prop := prop_v as Dictionary
					clear = clear and not bounds.intersects(Rect2(_point(prop["position"]), _point(prop["size"])).grow(8))
				if clear and not occupied.has(position):
					occupied[position] = true
					result.append({"texture": LANDSCAPE_ART + "grass_tufts32.png",
						"position": [int(position.x), int(position.y)], "size": [32, 32],
						"feet_anchor": [16, 16], "blockers": [], "ground_decal": true})
	return result


static func _point(values: Array) -> Vector2:
	return Vector2(float(values[0]), float(values[1]))


static func _interior(profile: String) -> Dictionary:
	var label := "守坟人小舍" if profile == "burial_wetland" else "守路人小舍"
	var furnishings: Array = [
		{"texture": LANDSCAPE_ART + "keeper_bed96.png", "position": [80, 86], "size": [96, 96], "feet_anchor": [48, 58]},
		{"texture": LANDSCAPE_ART + "keeper_hearth96.png", "position": [432, 86], "size": [96, 96], "feet_anchor": [48, 58]},
		{"texture": LANDSCAPE_ART + "keeper_desk80.png", "position": [280, 92], "size": [80, 64], "feet_anchor": [40, 40]},
	]
	# Taller north volume overhangs the physical floor without moving its wall.
	for x in range(0, 640, 128):
		furnishings.append({"texture": DEPTH_ART + "keeper_north_wall128.png",
			"position": [x, -32], "size": [128, 96], "feet_anchor": [64, 80]})
	for x in [0, 576]:
		for y in [-27, 85, 197, 309]:
			furnishings.append({"texture": DEPTH_ART + "keeper_corner64.png",
				"position": [x, y], "size": [64, 96], "feet_anchor": [32, 75]})
	for x in [16, 144, 368, 496]:
		furnishings.append({"texture": DEPTH_ART + "keeper_beam128.png",
			"position": [x, 360], "size": [128, 32], "feet_anchor": [64, 24]})
	furnishings.append({"texture": DEPTH_ART + "keeper_doorframe96.png",
		"position": [272, 309], "size": [96, 96], "feet_anchor": [48, 75]})
	return {"display_name": label, "entrance": [480, 1140], "return_position": [468, 1168],
		"world_size": [640, 416], "player_spawn": [308, 344],
		"presentation_bounds": [0, -32, 640, 448],
		"floor_texture": DEPTH_ART + "keeper_floor_long64_a.png", "floor_region": [0, 0, 64, 64],
		"floor_tile_size": [64, 64], "north_wall_texture": DEPTH_ART + "keeper_north_wall128.png",
		"blockers": [[0, 0, 640, 48], [0, 48, 32, 368], [608, 48, 32, 368],
			[32, 384, 248, 32], [360, 384, 248, 32], [80, 112, 96, 64], [432, 112, 96, 64],
			[280, 120, 80, 28]],
		"props": furnishings}


static func _author_actions(template: Dictionary, source_tile: Dictionary, definition: Dictionary) -> void:
	var encounters := source_tile.get("encounter_tables", []) as Array
	var pantry := (source_tile.get("loot_tables", []) as Array).has(WorldQingheHexRegion.PROVISIONS_TABLE_ID)
	var grain := int((source_tile.get("resource_pools", {}) as Dictionary).get("grain", 0))
	if encounters.is_empty():
		for key: String in ["actors", "wilderness_actors"]:
			var peaceful: Array = []
			for actor_v: Variant in template[key] as Array:
				if String((actor_v as Dictionary)["role"]) == "neutral":
					peaceful.append(actor_v)
			template[key] = peaceful
	for key: String in ["actions", "wilderness_actions"]:
		var kept: Array = []
		for action_v: Variant in template[key] as Array:
			var action := action_v as Dictionary
			if pantry and String(action["kind"]) == "scavenge":
				action["label"] = "检取田间留粮" if String(action["id"]) == "wild_forage" else "翻查粮房"
				action["detail"] = "留粮尚存，可取两份清河烧饼；田庄各处共用存粮与搜寻间隔。" if grain > 0 \
					else "留粮已经取尽；若还有布料，仅能搜集剩余物资。"
			if String(action["kind"]) != "battle" or encounters.has(String(action["encounter_id"])):
				kept.append(action)
		template[key] = kept
	var locations := definition.get("locations", []) as Array
	var outer := template["wilderness_actions"] as Array
	for index in locations.size():
		var location := locations[index] as Dictionary
		outer.append({"id": "local_clue_%d" % (index + 1), "kind": "narrative",
			"label": "察看" + String(location["display_name"]),
			"detail": "%s的道路、旧物与来往脚印，仍能辨认出这片地方的生活痕迹。" % String(location["display_name"]),
			"space": "region", "position": (location["anchor"] as Array).duplicate()})
	outer.append({"id": "keeper_notes", "kind": "narrative", "label": "翻看守路札记",
		"detail": "纸页记着雨后山路的塌方、渡沟与行人去向；此处屋舍和外面的道路同属这一片地方。",
		"space": "region", "area_id": "keeper_hut", "position": [320, 160]})
	# Move outer activities onto the authored south/west corridors. Their original
	# action ids and source encounter ids remain untouched.
	for action_v: Variant in outer:
		var action := action_v as Dictionary
		match String(action["id"]):
			"trail_clue": action["position"] = [640, 640]
			"wild_forage": action["position"] = [480, 1248]
			"wild_engage": action["position"] = [1928, 1264]
	var actors := template["wilderness_actors"] as Array
	if not actors.is_empty():
		var actor := actors[0] as Dictionary
		actor["position"] = [1912, 1230]
		actor["patrol"] = [[1912, 1230], [2024, 1230], [2024, 1150], [1912, 1150]]


static func _bind_source_actions(template: Dictionary, source_tile: Dictionary,
		base_templates: Dictionary) -> void:
	# Geography and scenery do not authorize combat. Only encounters explicitly
	# present in this parent source may supply a reusable actor/action set.
	var encounters := source_tile.get("encounter_tables", []) as Array
	for source_v: Variant in base_templates.values():
		var source := source_v as Dictionary
		var matched := false
		for action_v: Variant in source["actions"] as Array:
			var action := action_v as Dictionary
			if String(action["kind"]) == "battle" and encounters.has(String(action["encounter_id"])):
				matched = true
		if not matched:
			continue
		for key: String in ["actors", "wilderness_actors", "actions", "wilderness_actions"]:
			template[key] = (source[key] as Array).duplicate(true)
		var actors := template["actors"] as Array
		for index in actors.size():
			var actor := actors[index] as Dictionary
			var x := 640 + index * 288
			actor["space"] = "region"
			actor["position"] = [x, 688]
			actor["patrol"] = [[x, 688], [x + 64, 688]] if float(actor["speed"]) > 0.0 else [[x, 688]]
		for action_v: Variant in template["actions"] as Array:
			var action := action_v as Dictionary
			action["space"] = "region"
			action["position"] = [640, 720] if String(action["id"]) == "talk" else [1004, 720]
		return


static func _prop(texture: String, position: Array, size: Array, blockers: Array) -> Dictionary:
	return {"texture": texture, "position": position, "size": size,
		"blockers": blockers, "feet_anchor": [float(size[0]) * 0.5, float(size[1]) * 0.9]}


static func _tile_seed(tile_id: String) -> int:
	var value := 17
	for index in tile_id.length():
		value = posmod(value * 31 + tile_id.unicode_at(index), 100003)
	return value


static func _near_route(point: Vector2, routes: Array, clearance: float) -> bool:
	for route_v: Variant in routes:
		var route := route_v as Dictionary
		var points := route["points"] as Array
		for index in points.size() - 1:
			var start := Vector2(float(points[index][0]), float(points[index][1]))
			var finish := Vector2(float(points[index + 1][0]), float(points[index + 1][1]))
			var segment := finish - start
			if segment.length_squared() <= 0.001:
				continue
			var fraction := clampf((point - start).dot(segment) / segment.length_squared(), 0.0, 1.0)
			if point.distance_to(start + segment * fraction) <= float(route["half_width"]) + clearance:
				return true
	return false


static func _add(a: Array, b: Array) -> Array:
	return [float(a[0]) + float(b[0]), float(a[1]) + float(b[1])]
