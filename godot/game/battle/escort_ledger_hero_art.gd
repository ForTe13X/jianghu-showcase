extends RefCounted
## Art selection only. Accepted state owns facing, displacement and phase.
## The padded action canvases keep the same native 48px character baseline.

const Motion = preload("res://labs/skeleton_lab/presentation/local_actor_motion.gd")
const WALK: Texture2D = preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_chen_yu.png")
const PALM: Texture2D = preload("res://labs/combat_rt_lab/assets/qinghe_action/chen_yu_palm_4dir.png")
const HEAVY_PALM: Texture2D = preload("res://labs/combat_rt_lab/assets/qinghe_action/chen_yu_heavy_palm_4dir.png")
const RISING_PALM: Texture2D = preload("res://labs/combat_rt_lab/assets/qinghe_action/chen_yu_jing_hong_palm_4dir.png")
const HIT: Texture2D = preload("res://labs/combat_rt_lab/assets/qinghe_action/chen_yu_hit_4dir.png")
const RECOIL_FRAMES := [2, 3, 4, 3, 2, 1, 0, 0]


static func texture_for(path: String) -> Texture2D:
	for texture: Texture2D in [WALK, PALM, HEAVY_PALM, RISING_PALM, HIT]:
		if texture.resource_path == path:
			return texture
	return null


static func locomotion(actor: Dictionary, tick: int, foot: Vector2,
		cell_size: float, display_scale: float) -> Dictionary:
	var moving := bool(actor.get("is_moving", false)) and not bool(actor.get("is_downed", false))
	var facing := Vector2i(int(actor.get("facing_x", 0)), int(actor.get("facing_y", 1)))
	if moving:
		facing = Vector2i(int(actor.get("move_to_x", 0)) - int(actor.get("move_from_x", 0)),
			int(actor.get("move_to_y", 0)) - int(actor.get("move_from_y", 0)))
	var column := 0
	if moving:
		var duration := maxi(1, int(actor.get("move_finish_tick", 1)) - int(actor.get("move_start_tick", 0)))
		var progress := clampf(float(tick - int(actor.get("move_start_tick", 0))) / duration, 0.0, 1.0)
		var motion := Motion.new()
		motion.accept_displacement(Vector2(facing) * progress * cell_size / maxf(0.001, display_scale))
		if progress > 0.0:
			column = int(motion.frame_region().position.x / 48.0)
	var result := _facts(WALK, 48, Vector2(24, 45), column, facing, foot, cell_size,
		"walk" if moving else "idle", String(actor.get("action_phase", "idle")),
		"accepted_edge_progress" if moving else "accepted_facing", 3)
	result["moving"] = moving
	result["walk_pose_count"] = 2
	result["walk_fallback"] = false
	return result


static func select(actor: Dictionary, tick: int, foot: Vector2, cell_size: float,
		display_scale: float, hit_age: int = -1) -> Dictionary:
	var phase := String(actor.get("action_phase", "idle"))
	# Lightness/downed keep their genuine existing packet; it is not a palm.
	if bool(actor.get("is_downed", false)) or bool(actor.get("is_escaped", false)) \
			or String(actor.get("lightness_phase", "idle")) != "idle":
		return {"handled": false}
	var facing := Vector2i(int(actor.get("facing_x", 0)), int(actor.get("facing_y", 1)))
	if hit_age >= 0:
		var frame: int = mini(5, hit_age + 2) if _row(facing) == 2 \
			else int(RECOIL_FRAMES[clampi(hit_age, 0, RECOIL_FRAMES.size() - 1)])
		return _facts(HIT, 80, Vector2(40, 61), frame, facing, foot, cell_size,
			"hit", phase, "actual_unblocked_hit", 7)
	# Ordinary attacks pin the consumed instance, not the support-only skill field.
	var deck: Dictionary = actor.get("deck_state", {})
	var skill_id := String(deck.get("skill_by_instance", {}).get(
		String(actor.get("action_card_instance_id", "")), ""))
	var texture: Texture2D = null
	match skill_id:
		"rt.skill.d01_hantan_zhang": texture = PALM
		"rt.skill.qinghe_po_gang": texture = HEAVY_PALM
		"rt.skill.qinghe_jing_hong": texture = RISING_PALM
	if texture != null and String(actor.get("action_shape", "")) == "single_adjacent" \
			and phase in ["windup", "active", "recovery"]:
		facing = Vector2i(int(actor.get("action_facing_x", actor.get("facing_x", 0))),
			int(actor.get("action_facing_y", actor.get("facing_y", 1))))
		var frame := _palm_frame(actor, tick)
		return _facts(texture, 68, Vector2(34, 55), frame, facing, foot, cell_size,
			"palm", phase, "named_palm_action:" + skill_id, 7)
	if phase != "idle":
		return {"handled": false}
	return locomotion(actor, tick, foot, cell_size, display_scale)


static func _palm_frame(actor: Dictionary, tick: int) -> int:
	var windup := maxi(1, int(actor.get("action_windup_ticks", 0)))
	var active := maxi(1, int(actor.get("action_active_ticks", 0)))
	var elapsed := tick - int(actor.get("action_start_tick", 0))
	match String(actor.get("action_phase", "idle")):
		"windup": return mini(3, floori(float(clampi(elapsed, 0, windup - 1) * 4) / windup))
		"active": return 4
		"recovery":
			var recovery := maxi(1, int(actor.get("action_recovery_ticks", 0)))
			var recovery_elapsed := clampi(elapsed - windup - active, 0, recovery - 1)
			var hold_ticks := mini(3, recovery)
			if recovery_elapsed < hold_ticks: return 4
			# Match the existing Qinghe selector: stable startup poses settle to idle.
			return clampi(4 - ceili(float((recovery_elapsed - hold_ticks + 1) * 4) \
				/ maxi(1, recovery - hold_ticks)), 0, 3)
	return 0


static func _row(facing: Vector2i) -> int:
	return 2 if facing.x > 0 else 1 if facing.x < 0 else 3 if facing.y < 0 else 0


static func _facts(texture: Texture2D, canvas: int, native_pivot: Vector2,
		frame: int, facing: Vector2i, foot: Vector2, cell_size: float,
		kind: String, phase: String, source: String, frame_count: int) -> Dictionary:
	# Uniform scale across every square source canvas. Padding is not a body stretch.
	var factor := cell_size / 48.0
	var pivot := native_pivot * factor
	var extent := Vector2.ONE * canvas * factor
	return {"visible": true, "handled": true, "actor_id": "player", "kind": kind,
		"atlas_path": texture.resource_path, "region": Rect2(frame * canvas, _row(facing) * canvas, canvas, canvas),
		"rect": Rect2(foot - pivot, extent), "feet_pivot": pivot, "foot": foot,
		"facing": facing, "phase": phase, "source": source, "frame_index": frame,
		"frame_count": frame_count, "directional": true, "fallback": false}
