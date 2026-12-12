extends "res://labs/combat_rt_lab/presentation/escort_ledger_board.gd"
## Same accepted five actors and cardinal geometry in exploration and ACT.
## Existing production pixels only; Lu's walking/action frames remain static.
const HeroArt = preload("res://game/battle/escort_ledger_hero_art.gd")
const GraveGeometry = preload("res://labs/skeleton_lab/locations/mass_grave_companion_geometry.gd")
const CompanionProtocol = preload("res://game/battle/lu_qing_companion_battle_protocol.gd")
const LU = preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_lu_qing.png")
const SABER = preload("res://labs/skeleton_lab/assets/sprites/escort_looter.png")
const CROSSBOW = preload("res://labs/skeleton_lab/assets/sprites/bailian_crossbow.png")
const NETTER = preload("res://labs/skeleton_lab/assets/sprites/bailian_netter.png")
const HERO_ATTACK = preload("res://labs/skeleton_lab/assets/sprites/chen_yu_attack.png")
const HERO_DOWN = preload("res://labs/skeleton_lab/assets/sprites/chen_yu_down.png")
const GRAVE_ATLAS = preload("res://labs/combat_rt_lab/assets/d01_world_depth_v1/production_atlas.png")
const GRAVE_MANIFEST := "res://labs/combat_rt_lab/assets/d01_world_depth_v1/manifest.json"
var _grave_regions: Dictionary = {}
const CuePlacement = preload("res://game/battle/lu_qing_cue_placement.gd")
const WorldIcons = preload("res://labs/combat_rt_lab/presentation/d01_world_technique_icons.gd")
var _actor_ink_cache: Dictionary = {}
var _actor_image_cache: Dictionary = {}
var _cue_layout_key: Array = []
var _cue_layout: Dictionary = {}

func _ready() -> void:
	super._ready()
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(GRAVE_MANIFEST))
	if parsed is Dictionary: _grave_regions = parsed.get("regions", {}).duplicate(true)

func source_art_facts() -> Array[Dictionary]:
	return [{"actor_id":"player", "source_id":"player", "art_id":HeroArt.WALK.resource_path, "walk_fallback":false},
		{"actor_id":"lu_qing", "source_id":"npc.qinghe.lu_qing", "art_id":LU.resource_path, "walk_fallback":true},
		{"actor_id":"saber", "source_id":CompanionProtocol.PARTICIPANT_MAP["saber"], "art_id":SABER.resource_path, "walk_fallback":true},
		{"actor_id":"netter", "source_id":CompanionProtocol.PARTICIPANT_MAP["netter"], "art_id":NETTER.resource_path, "walk_fallback":true},
		{"actor_id":"crossbow", "source_id":CompanionProtocol.PARTICIPANT_MAP["crossbow"], "art_id":CROSSBOW.resource_path, "walk_fallback":true}]

func hero_locomotion_facts() -> Dictionary:
	var actor: Dictionary = traversal_state.get("actors", {}).get("player", {})
	var pose := depth_actor_pose("player")
	if actor.is_empty() or pose.is_empty(): return {}
	return HeroArt.locomotion(actor, int(traversal_state.get("spatial_tick", 0)),
		depth_project(pose["cell"], float(pose["z"])), float(_room_geometry()["cell_size"]), _live_scale())

func actor_art_facts(id: String) -> Dictionary:
	var actor: Dictionary = traversal_state.get("actors", {}).get(id, {})
	var pose := depth_actor_pose(id)
	if actor.is_empty() or pose.is_empty() or bool(actor.get("is_escaped", false)): return {}
	var foot := depth_project(pose["cell"], float(pose["z"]))
	var width := float(_room_geometry()["cell_size"])
	if id == "player":
		var age := -1
		for event: Dictionary in _room_events:
			if event.get("kind", "") == "hit" and event.get("target_id", "") == "player" \
					and int(event.get("damage", 0)) > 0 and not event.get("guarded", false) \
					and int(event.get("visible_until_tick", -1)) >= combat_tick:
				age = combat_tick - int(event.get("tick", combat_tick))
		var selected := HeroArt.select(actor, int(traversal_state.get("spatial_tick", 0)), foot, width, _live_scale(), age)
		if selected.get("handled", false): return selected
		# Existing single-direction packets remain explicit art fallbacks. They
		# never change facing, hitboxes or the accepted airborne foot position.
		var fallback := hero_locomotion_facts()
		var packet: Texture2D = HERO_DOWN if actor.get("is_downed",false) else HERO_ATTACK \
			if actor.get("action_phase", "") == "active" and actor.get("action_support_kind", "") != "self_shield" else null
		if packet != null:
			var packet_scale := width/48.0
			fallback["atlas_path"] = packet.resource_path
			fallback["region"] = Rect2(0,0,32,48)
			fallback["rect"] = Rect2(foot-Vector2(16,45)*packet_scale,Vector2(32,48)*packet_scale)
			fallback["feet_pivot"] = Vector2(16,45)*packet_scale
		fallback["fallback"] = true
		fallback["source"] = "existing_single_direction_action_or_idle_fallback"
		return fallback
	var texture: Texture2D
	match id:
		"lu_qing": texture = LU
		"saber": texture = SABER
		"netter": texture = NETTER
		"crossbow": texture = CROSSBOW
		_: return {}
	var direction := Vector2i(int(actor.get("facing_x", 0)), int(actor.get("facing_y", 1)))
	if bool(actor.get("is_moving", false)):
		direction = Vector2i(int(actor.get("move_to_x", 0))-int(actor.get("move_from_x", 0)), int(actor.get("move_to_y", 0))-int(actor.get("move_from_y", 0)))
	elif String(actor.get("action_phase", "idle")) in ["windup", "active", "recovery"]:
		direction = Vector2i(int(actor.get("action_facing_x", direction.x)), int(actor.get("action_facing_y", direction.y)))
	var row := 3 if direction.y < 0 else 0 if direction.y > 0 else 2 if direction.x > 0 else 1
	var region := Rect2(0, row*48, 48, 48) if id == "lu_qing" else Rect2(0, 0, 32, 48)
	var pivot := Vector2(24,45) if id == "lu_qing" else Vector2(16,45)
	var scale_value := width/48.0
	return {"actor_id":id, "atlas_path":texture.resource_path, "region":region,
		"rect":Rect2(foot-pivot*scale_value, region.size*scale_value), "foot":foot,
		"feet_pivot":pivot*scale_value, "facing":direction, "fallback":true,
		"source":"existing_directional_idle_static_fallback" if id == "lu_qing" else "existing_west_idle_static_fallback"}

func hero_art_facts() -> Dictionary:
	return actor_art_facts("player")

func depth_actor_hit_rect(actor: Dictionary) -> Rect2:
	var art := actor_art_facts(String(actor.get("unit_id", "")))
	return art["rect"] if not art.is_empty() else super.depth_actor_hit_rect(actor)

func _draw_room_actor(actor: Dictionary) -> void:
	var art := actor_art_facts(String(actor.get("unit_id", "")))
	if art.is_empty():
		super._draw_room_actor(actor)
		return
	var foot: Vector2 = art["foot"]
	_draw_room_actor_ground_mark(actor, foot, float(_room_geometry()["half_width"]))
	var tint := Color("#99998da0") if actor.get("is_downed", false) else Color.WHITE
	if not bool(actor.get("is_downed", false)):
		var mask: Dictionary = _art_ink_mask(art)
		if not mask.is_empty():
			var rim := Color(_actor_cue_color(String(actor.get("unit_id", ""))), 0.72)
			for direction: Vector2 in [Vector2.LEFT, Vector2.RIGHT, Vector2.UP, Vector2.DOWN]:
				draw_texture_rect(mask["texture"], Rect2(art["rect"].position + direction * _live_scale(), art["rect"].size), false, rim)
	draw_texture_rect_region(load(art["atlas_path"]) as Texture2D, art["rect"], art["region"], tint)
	var factor := _live_scale()
	var bar := Rect2(foot+Vector2(-14,5)*factor, Vector2(28,3)*factor)
	draw_rect(bar.grow(factor), Color("#1c211c"))
	var ratio := clampf(float(actor.get("hp", 0))/maxf(1,float(actor.get("hp_max", 1))),0,1)
	draw_rect(Rect2(bar.position,Vector2(bar.size.x*ratio,bar.size.y)),_actor_cue_color(String(actor.get("unit_id", ""))))

func _is_wall_cell(_cell: Vector2i) -> bool:
	return false # Each physical source blocker is drawn at its actual prism.

func surface_kind(cell: Vector2i) -> String:
	return GraveGeometry.surface_at([cell.x,cell.y])

func _draw_depth_floor(cell: Vector2i) -> void:
	if traversal_void_cell(cell): return
	var kind := surface_kind(cell)
	var polygon := board_cell_polygon(cell)
	var at := _room_center(Vector2(cell))
	var g := _room_geometry()
	var region: Dictionary = _grave_regions.get("stone_floor" if kind == "stone" else "earth_floor", {})
	draw_colored_polygon(polygon, Color("#575e4e"))
	if not region.is_empty():
		var r: Array = region["rect"]
		draw_texture_rect_region(GRAVE_ATLAS, Rect2(at-Vector2(g["half_width"],g["half_height"]),Vector2(g["cell_size"],g["cell_depth"])),Rect2(r[0],r[1],r[2],r[3]),Color("#b4b4a7"))
	if kind == "mud": draw_colored_polygon(polygon,Color("#58463288"))
	if _visual_height(cell)>0: draw_colored_polygon(polygon,Color("#c8c3a319"))
	_outline(polygon,Color("#b6b6a94d"),maxf(0.7,_live_scale()*0.65))

func _draw_depth_gallery_faces() -> void:
	# The source terrace is stone. Do not inherit the indoor timber apron.
	for surface: Dictionary in depth_surface_facts():
		var cell: Vector2i = surface["cell"]
		var level := _visual_height(cell)
		if level <= 0 or _visual_height(cell+Vector2i.DOWN) >= level: continue
		var left := depth_project(Vector2(cell)+Vector2(-0.5,0.5),level*128.0)
		var right := depth_project(Vector2(cell)+Vector2(0.5,0.5),level*128.0)
		var base_left := depth_project(Vector2(cell)+Vector2(-0.5,0.5),0)
		var base_right := depth_project(Vector2(cell)+Vector2(0.5,0.5),0)
		_draw_masonry_face(PackedVector2Array([left,right,base_right,base_left]),1.0,cell.x)
		draw_line(left,right,Color("#aaa28a"),_live_scale())
		draw_line(base_left,base_right,Color("#262b23"),_live_scale())

func _draw_masonry_face(face: PackedVector2Array, alpha: float, stagger: int) -> void:
	draw_colored_polygon(face,Color(0.28,0.29,0.25,alpha))
	for course: int in range(1,4):
		var t := float(course)/4.0
		var left := face[0].lerp(face[3],t)
		var right := face[1].lerp(face[2],t)
		draw_line(left,right,Color(0.13,0.17,0.14,alpha*0.8),_live_scale()*0.65)
		var joint := 0.32 if posmod(course+stagger,2)==0 else 0.68
		draw_line(left.lerp(right,joint),face[0].lerp(face[3],t-0.25).lerp(face[1].lerp(face[2],t-0.25),joint),
			Color(0.14,0.18,0.15,alpha*0.8),_live_scale()*0.65)

func _grave_prop(cell: Vector2i) -> String:
	# Sparse accepted pixels occupy real source blockers. Walls stay walls.
	if cell == Vector2i(11,2): return "shrine"
	if cell in [Vector2i(7,5),Vector2i(10,5)]: return "stone_lantern"
	if cell in [Vector2i(12,3),Vector2i(5,8)]: return "broken_fence"
	var top := int(walk_board.get("elevation",{}).get("blocker_top_rows",[])[cell.y][cell.x])
	if top-int(_visual_height(cell))*128 == 128:
		return "tomb_a" if posmod(cell.x+cell.y,2)==0 else "tomb_b"
	return ""

func _draw_depth_solid(cell: Vector2i) -> void:
	var solid := depth_solid_geometry(cell)
	if solid.is_empty(): return
	var bounds := Rect2(solid["cap"][0],Vector2.ZERO)
	for point: Vector2 in solid["pick_polygon"]: bounds=bounds.expand(point)
	var alpha := float(depth_occlusion_facts(cell,bounds)["alpha"])
	draw_colored_polygon(solid["base"],Color("#2b3028"))
	_draw_masonry_face(solid["front_face"],alpha,cell.x+cell.y)
	draw_colored_polygon(solid["cap"],Color(0.38,0.40,0.34,alpha))
	var material: Dictionary = _grave_regions.get("stone_floor",{})
	if not material.is_empty():
		var r: Array = material["rect"]
		draw_texture_rect_region(GRAVE_ATLAS,Rect2(solid["cap"][0],solid["cap"][2]-solid["cap"][0]),
			Rect2(r[0],r[1],r[2],r[3]),Color(0.72,0.74,0.65,alpha))
	_outline(solid["cap"],Color(0.18,0.23,0.19,alpha),_live_scale()*0.65)
	draw_line(solid["cap"][3],solid["cap"][2],Color(0.74,0.71,0.58,alpha),_live_scale()*0.8)
	var name := _grave_prop(cell)
	var row: Dictionary = _grave_regions.get(name,{})
	if not row.is_empty():
		var r: Array=row["rect"]
		var pivot: Array=row["ground_anchor"]
		var scale_value := float(_room_geometry()["cell_size"])/float(row["source_pixels_per_cell"])
		var foot := _room_center(Vector2(cell))
		draw_texture_rect_region(GRAVE_ATLAS,Rect2(foot-Vector2(pivot[0],pivot[1])*scale_value,Vector2(r[2],r[3])*scale_value),Rect2(r[0],r[1],r[2],r[3]),Color(1,1,1,alpha))


## Alpha masks are local rendering resources, derived from existing frames once.
## They are not new assets and never replace the source art or picking quad.
func _art_ink_mask(art: Dictionary) -> Dictionary:
	var path := String(art.get("atlas_path", ""))
	var region: Rect2 = art.get("region", Rect2())
	if path.is_empty() or not region.has_area(): return {}
	var key := path + ":" + str(region)
	if _actor_ink_cache.has(key): return _actor_ink_cache[key]
	if not _actor_image_cache.has(path):
		var texture: Texture2D = load(path)
		var image: Image = texture.get_image()
		if image.is_compressed(): image.decompress()
		image.convert(Image.FORMAT_RGBA8)
		_actor_image_cache[path] = image
	var source: Image = _actor_image_cache[path]
	var image := source.get_region(Rect2i(region))
	var used := image.get_used_rect()
	if not used.has_area(): return {}
	var mask := Image.create(image.get_width(), image.get_height(), false, Image.FORMAT_RGBA8)
	for y: int in range(image.get_height()):
		for x: int in range(image.get_width()):
			mask.set_pixel(x, y, Color(1, 1, 1, image.get_pixel(x, y).a))
	var result := {"texture": ImageTexture.create_from_image(mask), "used": Rect2(used)}
	_actor_ink_cache[key] = result
	return result


func _actor_cue_color(actor_id: String) -> Color:
	if actor_id == "player": return Color("#dec78b")
	if actor_id == "lu_qing": return Color("#8db8a2")
	return Color("#bd7c65")


func _prepared_icon_kind(skill_id: String) -> String:
	var world_kind := WorldIcons.kind_for_skill(skill_id)
	if not world_kind.is_empty(): return world_kind
	if skill_id == "rt.skill.escort_zhuifeng_v1": return "icon_lightness"
	return super._prepared_icon_kind(skill_id)


func prepared_icon_texture(skill_id: String) -> Texture2D:
	var texture := WorldIcons.texture_for_skill(skill_id)
	if texture != null: return texture
	return TechniqueIcons.ICONS.get(_prepared_icon_kind(skill_id), null)


## Actual visible ink bounds are for label avoidance, never hit/occupancy tests.
func actor_readability_facts() -> Array[Dictionary]:
	var result: Array[Dictionary] = []
	var ids: Array = traversal_state.get("actors", {}).keys()
	ids.sort()
	for actor_id: String in ids:
		var art := actor_art_facts(actor_id)
		if art.is_empty(): continue
		var mask := _art_ink_mask(art)
		if mask.is_empty(): continue
		var rect: Rect2 = art["rect"]
		var region: Rect2 = art["region"]
		var used: Rect2 = mask["used"]
		var ink := Rect2(rect.position + used.position * rect.size / region.size,
			used.size * rect.size / region.size)
		result.append({"actor_id": actor_id, "rect": rect, "ink_rect": ink,
			"foot": art["foot"], "region": region, "atlas_path": art["atlas_path"],
			"anchor": Vector2(ink.get_center().x, ink.position.y + minf(6 * _live_scale(), ink.size.y * 0.2)),
			"color": _actor_cue_color(actor_id), "source": "actual_rendered_source_art"})
	return result


func _accepted_phase_cue(actor: Dictionary) -> Dictionary:
	var phase := String(actor.get("action_phase", "idle"))
	var lightness := String(actor.get("lightness_phase", "idle"))
	var text := ""
	var color := Color("#9cb6b2")
	if lightness != "idle":
		text = "起跳" if lightness == "startup" else "腾空" if lightness == "air" else "落地"
	elif phase in ["windup", "active", "recovery", "hard_cc"]:
		text = "起手" if phase == "windup" else "出招" if phase == "active" else "收势" if phase == "recovery" else "受制"
		if phase == "windup":
			text = "蓄弩" if String(actor.get("action_shape", "")) == "line_projectile" else "起手"
			color = Color("#efbc81")
			var elapsed := int(traversal_state.get("spatial_tick", 0)) - int(actor.get("action_start_tick", -1))
			if bool(actor.get("action_can_counter", false)) and elapsed >= int(actor.get("action_counter_window_start", -1)) and elapsed < int(actor.get("action_counter_window_end", -1)):
				text = "窗口"
				color = Color("#f4d08c")
		elif phase == "active": color = Color("#ead9a8")
	return {"text": text, "phase": phase, "color": color}


## One layout owns both types of local cue, so they avoid each other as well as
## source sprite ink, minimap and clipped viewport. Returned facts are detached.
func readability_cue_facts() -> Dictionary:
	var factor := _live_scale()
	var bodies := actor_readability_facts()
	var key: Array = [size, factor, selected_target_id, traversal_state.get("phase", ""),
		traversal_state.get("terminal_result", ""), traversal_state.get("spatial_tick", -1), bodies]
	var actors: Dictionary = traversal_state.get("actors", {})
	var ids: Array = actors.keys()
	ids.sort()
	for actor_id: String in ids:
		var actor: Dictionary = actors[actor_id]
		key.append([actor_id, actor.get("action_phase", ""), actor.get("lightness_phase", ""),
			actor.get("is_downed", false), actor.get("action_start_tick", -1), actor.get("action_can_counter", false),
			actor.get("action_counter_window_start", -1), actor.get("action_counter_window_end", -1), actor.get("action_shape", "")])
	var hero: Dictionary = actors.get("player", {})
	var deck: Dictionary = hero.get("deck_state", {})
	key.append(deck.get("prepared", []).duplicate())
	if key == _cue_layout_key: return _cue_layout.duplicate(true)
	var safe := Rect2(Vector2.ZERO, size).grow(-4 * factor)
	var obstacles: Array[Rect2] = []
	var body_by_id: Dictionary = {}
	for body: Dictionary in bodies:
		obstacles.append(body["ink_rect"].grow(factor))
		body_by_id[body["actor_id"]] = body
	var overview := overview_facts()
	if overview.get("visible", false): obstacles.append(overview["rect"])
	var stack := {"visible": false, "actor_id": "player", "cards": []}
	var labels: Array[Dictionary] = []
	var action := String(traversal_state.get("phase", "")) == "action" and String(traversal_state.get("terminal_result", "")).is_empty()
	if action and body_by_id.has("player") and not hero.get("is_downed", false) and not hero.get("is_escaped", false):
		var prepared: Array = deck.get("prepared", [])
		if not prepared.is_empty():
			var body: Dictionary = body_by_id["player"]
			var head: Vector2 = body["anchor"]
			var front := Rect2(Vector2(head.x - 9 * factor, body["ink_rect"].position.y - 30 * factor), Vector2(18, 21) * factor)
			var cards: Array[Dictionary] = []
			var original := front
			for index: int in range(prepared.size()):
				var instance := String(prepared[index])
				var skill_id := String(deck.get("skill_by_instance", {}).get(instance, ""))
				var skill: Dictionary = traversal_state.get("skills", {}).get(skill_id, {})
				var rect := Rect2(front.position + Vector2(7, -5) * factor * index, front.size)
				original = original.merge(rect)
				cards.append({"index": index, "instance_id": instance, "skill_id": skill_id,
					"display_name": String(skill.get("display_name", "招式")), "rect": rect,
					"current": index == 0, "icon": _prepared_icon_kind(skill_id)})
			var placement := CuePlacement.place(original, safe, obstacles, factor, head)
			var bounds: Rect2 = placement["rect"]
			var shift := bounds.position - original.position
			for card: Dictionary in cards: card["rect"] = Rect2(card["rect"].position + shift, card["rect"].size)
			stack = {"visible": true, "actor_id": "player", "cards": cards, "bounds": bounds,
				"scale": factor, "foot": body["foot"], "anchor": head,
				"leader_start": CuePlacement.leader_start(bounds, head), "source": "own_prepared_order",
				"multiple_cards": cards.size() >= 2, "horizontal_shift": shift.x,
				"crowded": placement["crowded"], "overlap_area": placement["overlap_area"]}
			obstacles.append(bounds.grow(factor))
	if action:
		var priority: Array = ["player", selected_target_id, "lu_qing"]
		priority.append_array(ids)
		var visited: Array[String] = []
		var owner_copy := {"player": "羽", "lu_qing": "青", "saber": "刀", "netter": "网", "crossbow": "弩"}
		for actor_id: String in priority:
			if visited.has(actor_id) or not body_by_id.has(actor_id): continue
			visited.append(actor_id)
			var actor: Dictionary = actors[actor_id]
			if actor.get("is_downed", false) or actor.get("is_escaped", false): continue
			var cue := _accepted_phase_cue(actor)
			if String(cue["text"]).is_empty(): continue
			var text := String(owner_copy.get(actor_id, "客")) + "·" + String(cue["text"])
			var body: Dictionary = body_by_id[actor_id]
			var anchor: Vector2 = body["anchor"]
			var width := ROOM_FONT.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, int(11 * factor)).x + 8 * factor
			var preferred := Rect2(Vector2(anchor.x + 14 * factor, body["ink_rect"].position.y - 20 * factor), Vector2(width, 16 * factor))
			var placement := CuePlacement.place(preferred, safe, obstacles, factor, anchor)
			var rect: Rect2 = placement["rect"]
			labels.append({"actor_id": actor_id, "phase": cue["phase"], "text": text,
				"color": cue["color"], "owner_color": body["color"], "anchor": anchor, "rect": rect,
				"leader_start": CuePlacement.leader_start(rect, anchor), "crowded": placement["crowded"],
				"overlap_area": placement["overlap_area"], "source": "current_accepted_state"})
			obstacles.append(rect.grow(factor))
	_cue_layout_key = key.duplicate(true)
	_cue_layout = {"stack": stack, "labels": labels, "bodies": bodies, "scale": factor, "safe_rect": safe}
	return _cue_layout.duplicate(true)


func prepared_card_stack_facts() -> Dictionary:
	if not _live_viewport_enabled: return super.prepared_card_stack_facts()
	return readability_cue_facts()["stack"]


func depth_phase_label_facts() -> Array[Dictionary]:
	if not _live_viewport_enabled: return super.depth_phase_label_facts()
	var labels: Array[Dictionary] = []
	labels.assign(readability_cue_facts()["labels"])
	return labels


func _draw_phase_labels() -> void:
	if not _live_viewport_enabled:
		super._draw_phase_labels()
		return
	var factor := _live_scale()
	for label: Dictionary in depth_phase_label_facts():
		var rect: Rect2 = label["rect"]
		draw_line(label["leader_start"], label["anchor"], Color(label["owner_color"], 0.8), factor, true)
		draw_circle(label["anchor"], factor, label["owner_color"])
		draw_rect(rect, Color("#151d18ed"))
		draw_line(rect.position, rect.position + Vector2(0, rect.size.y), label["owner_color"], factor)
		draw_string(ROOM_FONT, rect.position + Vector2(4, 12) * factor, String(label["text"]), HORIZONTAL_ALIGNMENT_LEFT, -1, int(11 * factor), label["color"])


func _draw_prepared_card_stack() -> void:
	if not _live_viewport_enabled:
		super._draw_prepared_card_stack()
		return
	var stack := prepared_card_stack_facts()
	if not stack.get("visible", false): return
	var factor := float(stack["scale"])
	draw_line(stack["leader_start"], stack["anchor"], Color("#dec78bc9"), factor, true)
	draw_circle(stack["anchor"], factor * 1.25, Color("#dec78b"))
	var cards: Array = stack["cards"]
	for index: int in range(cards.size() - 1, -1, -1):
		var card: Dictionary = cards[index]
		var rect: Rect2 = card["rect"]
		var current := bool(card["current"])
		draw_rect(rect.grow(factor), Color("#101814"))
		draw_rect(rect, Color("#dec78b") if current else Color("#746f54"))
		draw_rect(rect.grow(-factor), Color("#2b332a") if current else Color("#20271f"))
		var texture := prepared_icon_texture(String(card["skill_id"]))
		if texture != null:
			draw_texture_rect(texture, Rect2(rect.position + Vector2(2, 2) * factor, Vector2(14, 14) * factor), false, Color.WHITE if current else Color("#aba890"))
		else:
			draw_line(rect.position + Vector2(5, 13) * factor, rect.position + Vector2(13, 5) * factor, Color("#d4c394"), factor * 2)
		if current:
			draw_string(ROOM_FONT, rect.position + Vector2(6, 20) * factor, "X" if _roles_controller_hints else "L", HORIZONTAL_ALIGNMENT_LEFT, -1, int(8 * factor), Color("#e9d89e"))


func _draw_room_actor_ground_mark(actor: Dictionary, foot: Vector2, width: float) -> void:
	if not _live_viewport_enabled or not _commit_display_enabled():
		super._draw_room_actor_ground_mark(actor, foot, width)
		return
	var actor_id := String(actor.get("unit_id", ""))
	var marker := midpoint_actor_marker(actor_id)
	if not marker.get("visible", false): return
	var canonical: Dictionary = traversal_state.get("actors", {}).get(actor_id, actor)
	var cell := Vector2(int(canonical.get("cell_x", 0)), int(canonical.get("cell_y", 0)))
	var z := float(_visual_height(Vector2i(cell))) * 128.0
	var color := _actor_cue_color(actor_id)
	var shape := FollowViewport.cell_mark(_room_geometry(), cell, z, 0.42)
	draw_set_transform(foot, 0.0, Vector2(1, 0.42))
	draw_circle(Vector2.ZERO, 5.5 * _live_scale(), Color("#0d151475"))
	draw_set_transform(Vector2.ZERO)
	draw_colored_polygon(shape, Color(color, 0.16))
	_outline(shape, color, _live_scale())
	if actor_id == "player":
		var heading := board_direction_screen(Vector2(float(actor.get("facing_x", 0)), float(actor.get("facing_y", 0))))
		if not heading.is_zero_approx():
			var center: Vector2 = marker["current_point"]
			var tip := center + heading * width * 0.85
			var side := heading.orthogonal() * width * 0.14
			draw_colored_polygon(PackedVector2Array([tip, tip - heading * width * 0.25 + side, tip - heading * width * 0.25 - side]), Color("#f0df9b"))
	if actor_id == selected_target_id:
		_outline(FollowViewport.cell_mark(_room_geometry(), cell, z, 0.80), Color("#e2b96a"), 1.5 * _live_scale())
