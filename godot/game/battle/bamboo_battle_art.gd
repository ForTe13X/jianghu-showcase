extends RefCounted
## Read-only Bamboo body selection. Canonical action facing beats locomotion;
## source directions and missing animation remain explicit presentation facts.

const HeroArt = preload("res://game/battle/escort_ledger_hero_art.gd")
const HERO_DOWN: Texture2D = preload("res://labs/skeleton_lab/assets/sprites/chen_yu_down.png")
const NETTER_DOWN: Texture2D = preload("res://labs/skeleton_lab/assets/sprites/bailian_netter_down.png")
const THUG_DOWN: Texture2D = preload("res://labs/skeleton_lab/assets/sprites/bailian_thug_down.png")
const NETTER_ATTACK: Texture2D = preload("res://labs/skeleton_lab/assets/sprites/bailian_netter_attack.png")
const THUG_ATTACK: Texture2D = preload("res://labs/skeleton_lab/assets/sprites/bailian_thug_attack.png")
const SOURCE_ROOT := "res://labs/combat_rt_lab/assets/bamboo_actor_facing_v1/"
const COMMITTED_PHASES := ["windup", "active", "recovery"]
const ENEMY_IDLE := {
	"netter": [
		preload("res://labs/combat_rt_lab/assets/bamboo_actor_facing_v1/netter/idle/south.png"),
		preload("res://labs/combat_rt_lab/assets/bamboo_actor_facing_v1/netter/idle/west.png"),
		preload("res://labs/combat_rt_lab/assets/bamboo_actor_facing_v1/netter/idle/east.png"),
		preload("res://labs/combat_rt_lab/assets/bamboo_actor_facing_v1/netter/idle/north.png")],
	"thug": [
		preload("res://labs/combat_rt_lab/assets/bamboo_actor_facing_v1/thug/idle/south.png"),
		preload("res://labs/combat_rt_lab/assets/bamboo_actor_facing_v1/thug/idle/west.png"),
		preload("res://labs/combat_rt_lab/assets/bamboo_actor_facing_v1/thug/idle/east.png"),
		preload("res://labs/combat_rt_lab/assets/bamboo_actor_facing_v1/thug/idle/north.png")]
}


static func select(actor: Dictionary, tick: int, foot: Vector2) -> Dictionary:
	var id := String(actor.get("unit_id", ""))
	if id not in ["player", "netter", "thug"]: return {}
	var facing := _selected_facing(actor)
	var facing_source := "accepted_action_facing" if _committed(actor) else \
		"accepted_edge_direction" if _moving(actor) else "accepted_facing"
	var visible := not bool(actor.get("is_escaped", false))
	if bool(actor.get("is_downed", false)):
		var texture := HERO_DOWN if id == "player" else NETTER_DOWN if id == "netter" else THUG_DOWN
		return _packet(texture, Vector2(32, 48), Vector2(16, 45 if id == "player" else 41),
			0, "down_static_fallback", facing, facing_source,
			Vector2i.RIGHT if id == "player" else Vector2i.LEFT, false, true,
			"legacy_single_direction_down:" + id, visible)
	if id == "player":
		# The existing selector knows genuine named palms and accepted walking.
		# Unsupported cards never borrow an unrelated palm or cross-punch.
		var selected := HeroArt.select(actor, tick, foot, 48.0, 1.0)
		if bool(selected.get("handled", false)) and \
				(String(actor.get("action_phase", "idle")) == "idle" or \
				(_committed(actor) and String(selected.get("kind", "")) == "palm")):
			return _hero_packet(selected, facing_source, visible)
		if _basic(actor):
			var column := _basic_frame(actor, tick)
			var packet := _packet(HeroArt.PALM, Vector2(68, 68), Vector2(34, 55), column,
				"basic_strike", facing, facing_source, facing, true, false,
				"basic_hand_strike_shared_palm_pose", visible)
			packet["region"] = Rect2(column * 68, _row(facing) * 68, 68, 68)
			return packet
		var stance_actor := actor.duplicate(true)
		stance_actor["is_moving"] = false
		stance_actor["facing_x"] = facing.x; stance_actor["facing_y"] = facing.y
		var stance := HeroArt.locomotion(stance_actor, tick, foot, 48.0, 1.0)
		var packet := _hero_packet(stance, facing_source, visible)
		packet["kind"] = "directional_stance_fallback"
		packet["fallback"] = true
		packet["source"] = "hero_cardinal_idle_for_unsupported_phase:" + String(actor.get("action_phase", "idle"))
		return packet
	# The retained hostile pack has genuine cardinal rotations, but only a west
	# attack. That single attack frame is never labelled as an animation.
	if _committed(actor) and actor.get("action_phase", "") == "active" and facing == Vector2i.LEFT:
		return _packet(NETTER_ATTACK if id == "netter" else THUG_ATTACK,
			Vector2(32, 48), Vector2(16, 41), 0, "attack_static_fallback",
			facing, facing_source, Vector2i.LEFT, false, true,
			"legacy_west_attack:" + id, visible)
	var idle: Texture2D = ENEMY_IDLE[id][_row(facing)]
	var fallback := _committed(actor) or _moving(actor) or String(actor.get("action_phase", "idle")) != "idle"
	return _packet(idle, Vector2(48, 48), Vector2(24, 45), 0,
		"directional_stance_fallback" if fallback else "idle", facing, facing_source,
		facing, false, fallback, "pixellab_original_cardinal_idle:" + id, visible)


static func _hero_packet(selected: Dictionary, facing_source: String, visible: bool) -> Dictionary:
	var facing: Vector2i = selected["facing"]
	var packet := _packet(HeroArt.texture_for(selected["atlas_path"]), selected["rect"].size,
		selected["feet_pivot"], int(selected["frame_index"]), String(selected["kind"]),
		facing, facing_source, facing, selected["kind"] in ["palm", "hit"],
		bool(selected.get("fallback", false)), String(selected["source"]), visible)
	packet["region"] = selected["region"]
	return packet


static func _packet(texture: Texture2D, native_size: Vector2, feet_pivot: Vector2,
		column: int, kind: String, facing: Vector2i, facing_source: String,
		art_facing: Vector2i, action_animation: bool, fallback: bool,
		source: String, visible: bool) -> Dictionary:
	return {"texture": texture, "region": Rect2(Vector2.ZERO, texture.get_size()) if texture != null else Rect2(),
		"native_size": native_size, "feet_pivot": feet_pivot, "frame_index": column,
		"kind": kind, "facing": facing, "facing_source": facing_source,
		"art_facing": art_facing, "action_animation": action_animation,
		"fallback": fallback, "source": source, "visible": visible}


static func _basic(actor: Dictionary) -> bool:
	return _committed(actor) and actor.get("action_shape", "") == "single_adjacent" \
		and String(actor.get("action_skill_id", "")).is_empty() \
		and String(actor.get("action_card_instance_id", "")).is_empty()


static func _committed(actor: Dictionary) -> bool:
	return String(actor.get("action_phase", "idle")) in COMMITTED_PHASES \
		and not String(actor.get("action_id", "")).is_empty()


static func _moving(actor: Dictionary) -> bool:
	return bool(actor.get("is_moving", false)) and not bool(actor.get("is_downed", false)) \
		and not _committed(actor) and String(actor.get("action_phase", "idle")) == "idle"


static func _selected_facing(actor: Dictionary) -> Vector2i:
	if _committed(actor):
		return Vector2i(int(actor.get("action_facing_x", actor.get("facing_x", 0))),
			int(actor.get("action_facing_y", actor.get("facing_y", 1))))
	if _moving(actor):
		return Vector2i(int(actor.get("move_to_x", 0)) - int(actor.get("move_from_x", 0)),
			int(actor.get("move_to_y", 0)) - int(actor.get("move_from_y", 0)))
	return Vector2i(int(actor.get("facing_x", 0)), int(actor.get("facing_y", 1)))


static func _basic_frame(actor: Dictionary, tick: int) -> int:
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
			return clampi(4 - ceili(float((recovery_elapsed - hold_ticks + 1) * 4) \
				/ maxi(1, recovery - hold_ticks)), 0, 3)
	return 0


static func _row(facing: Vector2i) -> int:
	return 2 if facing.x > 0 else 1 if facing.x < 0 else 3 if facing.y < 0 else 0
