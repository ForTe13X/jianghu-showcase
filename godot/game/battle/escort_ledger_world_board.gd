extends "res://labs/combat_rt_lab/presentation/escort_ledger_board.gd"
## Real actor IDs keep their identity. The hero reuses genuine directional art;
## retained enemy state art remains an explicitly labelled static-walk fallback.

const HeroArt = preload("res://game/battle/escort_ledger_hero_art.gd")


func source_art_facts() -> Array[Dictionary]:
	return [{"actor_id": "player", "source_id": "player", "art_id": HeroArt.WALK.resource_path, "walk_fallback": false},
		{"actor_id": "saber", "source_id": "npc.qinghe.escort_ledger_saber", "art_id": "escort_looter", "walk_fallback": true},
		{"actor_id": "crossbow", "source_id": "npc.qinghe.escort_ledger_crossbow", "art_id": "bailian_crossbow", "walk_fallback": true}]


func hero_locomotion_facts() -> Dictionary:
	var actor: Dictionary = traversal_state.get("actors", {}).get("player", {})
	var pose := depth_actor_pose("player")
	if actor.is_empty() or pose.is_empty(): return {}
	var foot := depth_project(pose["cell"], float(pose["z"]))
	var result := HeroArt.locomotion(actor, int(traversal_state.get("spatial_tick", 0)),
		foot, float(_room_geometry()["cell_size"]), _live_scale())
	result["source"] = "accepted_rt_walk_progress"
	result["frame_count"] = 2 # Compatibility: the original getter counts walking poses.
	return result


## Actual selected draw quad, including honest inherited art for unsupported actions.
func hero_art_facts() -> Dictionary:
	var actor: Dictionary = traversal_state.get("actors", {}).get("player", {})
	var pose := depth_actor_pose("player")
	if actor.is_empty() or pose.is_empty(): return {}
	var foot := depth_project(pose["cell"], float(pose["z"]))
	var hit_age := -1
	for event: Dictionary in _room_events:
		if String(event.get("kind", "")) != "hit" or String(event.get("target_id", "")) != "player" \
				or int(event.get("damage", 0)) <= 0 or bool(event.get("guarded", false)) \
				or int(event.get("visible_until_tick", -1)) < combat_tick:
			continue
		var age := combat_tick - int(event.get("tick", combat_tick))
		if age >= 0 and (hit_age < 0 or age < hit_age): hit_age = age
	var selected := HeroArt.select(actor, int(traversal_state.get("spatial_tick", 0)),
		foot, float(_room_geometry()["cell_size"]), _live_scale(), hit_age)
	if bool(selected.get("handled", false)): return selected
	var rect := super.depth_actor_hit_rect(actor)
	return {"visible": not bool(actor.get("is_escaped", false)), "handled": false,
		"actor_id": "player", "kind": "fallback", "atlas_path": "", "region": Rect2(),
		"rect": rect, "feet_pivot": foot - rect.position, "foot": foot,
		"facing": Vector2i(int(actor.get("action_facing_x", actor.get("facing_x", 0))),
			int(actor.get("action_facing_y", actor.get("facing_y", 1)))),
		"phase": String(actor.get("action_phase", "idle")), "source": "inherited_side_view_or_lightness",
		"frame_index": 0, "frame_count": 1, "directional": false, "fallback": true}


func depth_actor_hit_rect(actor: Dictionary) -> Rect2:
	if String(actor.get("unit_id", "")) == "player":
		var art := hero_art_facts()
		if not art.is_empty(): return art["rect"]
	return super.depth_actor_hit_rect(actor)


func _draw_room_actor(actor: Dictionary) -> void:
	if String(actor.get("unit_id", "")) == "player":
		var art := hero_art_facts()
		if bool(art.get("handled", false)):
			var foot: Vector2 = art["foot"]
			var width := float(_room_geometry()["half_width"])
			_draw_room_actor_ground_mark(actor, foot, width)
			draw_texture_rect_region(HeroArt.texture_for(art["atlas_path"]), art["rect"], art["region"])
			# Keep the existing strip consistent with inherited unsupported states.
			var bar_width := width * 1.30
			var bar := Rect2(foot + Vector2(-bar_width * 0.5, -_room_character_size().y - 8), Vector2(bar_width, 4))
			draw_rect(bar.grow(1), Color("#171917"))
			var hp := clampf(float(actor.get("hp", 0)) / maxf(1, float(actor.get("hp_max", 1))), 0, 1)
			draw_rect(Rect2(bar.position, Vector2(bar.size.x * hp, bar.size.y)), Color("#b76b58"))
			return
	if String(actor.get("unit_id", "")) != "crossbow":
		super._draw_room_actor(actor)
		return
	# This local binding only selects admitted art. The canonical actor ID,
	# current action, picking, hit query and source pose remain unchanged.
	var prior: Dictionary = {}
	for pose: String in ["", "_attack", "_hit", "_down"]:
		prior[pose] = _room_textures.get("escort_looter" + pose, null)
		_room_textures["escort_looter" + pose] = _room_textures.get("bailian_crossbow" + pose, null)
	super._draw_room_actor(actor)
	for pose: String in ["", "_attack", "_hit", "_down"]:
		_room_textures["escort_looter" + pose] = prior[pose]
