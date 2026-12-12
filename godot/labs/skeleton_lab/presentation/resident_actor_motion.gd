class_name SkeletonResidentActorMotion
extends RefCounted
## Read-only local poses from already accepted civil or ACT movement. This
## helper neither advances movement nor admits production art or world facts.

const CELL_SIZE := Vector2(48.0, 48.0)
const FEET_PIVOT := Vector2(24.0, 45.0)
const WALK_FRAME_COUNT := 6
const _IDLE_PATHS := {
	"npc.qinghe.a_he": "res://labs/skeleton_lab/assets/qinghe_town_v3/actor_a_he.png",
	"npc.qinghe.lin_wan": "res://labs/skeleton_lab/assets/qinghe_town_v3/actor_lin_wan.png",
	"npc.qinghe.lu_qing": "res://labs/skeleton_lab/assets/qinghe_town_v3/actor_lu_qing.png",
	"npc.qinghe.shen_shuoshu": "res://labs/skeleton_lab/assets/qinghe_town_v3/actor_storyteller.png",
}
## Reserved names only. art_selection requires the caller's exact explicit
## admission; declaring a path here neither loads nor qualifies a missing PNG.
const _WALK_PATHS := {
	"npc.qinghe.a_he": "res://labs/skeleton_lab/assets/qinghe_town_v3/actor_a_he_walk6.png",
	"npc.qinghe.lin_wan": "res://labs/skeleton_lab/assets/qinghe_town_v3/actor_lin_wan_walk6.png",
	"npc.qinghe.lu_qing": "res://labs/skeleton_lab/assets/qinghe_town_v3/actor_lu_qing_walk6.png",
	"npc.qinghe.shen_shuoshu": "res://labs/skeleton_lab/assets/qinghe_town_v3/actor_storyteller_walk6.png",
}


## A supplied ACT sample takes precedence even while ordinary civil time is
## held. Invalid ACT input stays idle; it cannot fall back to unrelated travel.
static func sample(civil: Variant, visual_phase: Variant, site_id: String,
		floor_id: String, retained_row: int = 0, civil_paused: bool = false,
		act_actor: Variant = null, act_visual_tick: Variant = 0) -> Dictionary:
	if act_actor != null:
		return act_sample(act_actor, act_visual_tick, retained_row)
	return civil_sample(civil, visual_phase, site_id, floor_id, retained_row, civil_paused)


static func civil_sample(civil: Variant, visual_phase: Variant, site_id: String,
		floor_id: String, retained_row: int = 0, paused: bool = false) -> Dictionary:
	var idle := _idle(retained_row, "civil")
	if paused or not civil is Dictionary or not _phase_valid(visual_phase) \
			or site_id.is_empty() or floor_id.is_empty():
		return idle
	var edges_v: Variant = civil.get("movement_edges", null)
	if not edges_v is Array or edges_v.is_empty() or edges_v.size() > 2:
		return idle
	var edges: Array = edges_v
	var previous_to: Dictionary = {}
	for edge_v: Variant in edges:
		if not edge_v is Dictionary:
			return idle
		var edge: Dictionary = edge_v
		if edge.get("kind", null) != "cardinal" or edge.get("link_id", null) != "" \
				or not _address_valid(edge.get("from", null), site_id, floor_id) \
				or not _address_valid(edge.get("to", null), site_id, floor_id):
			return idle
		var from: Dictionary = edge["from"]
		var to: Dictionary = edge["to"]
		if not previous_to.is_empty() and from != previous_to:
			return idle
		var dx := int(to["cell"][0]) - int(from["cell"][0])
		var dy := int(to["cell"][1]) - int(from["cell"][1])
		if absi(dx) + absi(dy) != 1:
			return idle
		previous_to = to
	var edge_phase := float(visual_phase) * edges.size()
	var edge: Dictionary = edges[mini(int(edge_phase), edges.size() - 1)]
	var from: Dictionary = edge["from"]
	var to: Dictionary = edge["to"]
	return _walk(_row(int(to["cell"][0]) - int(from["cell"][0]),
		int(to["cell"][1]) - int(from["cell"][1])), fposmod(edge_phase, 1.0), "civil")


static func act_sample(actor: Variant, visual_tick: Variant,
		retained_row: int = 0) -> Dictionary:
	var idle := _idle(retained_row, "act")
	if not actor is Dictionary or typeof(actor.get("is_moving", null)) != TYPE_BOOL:
		return idle
	var row := _actor_facing(actor, retained_row)
	if not actor["is_moving"]:
		return _idle(row, "act")
	for key: String in ["move_from_x", "move_from_y", "move_to_x", "move_to_y",
			"move_start_tick", "move_finish_tick"]:
		if typeof(actor.get(key, null)) != TYPE_INT or int(actor[key]) < 0:
			return idle
	if typeof(visual_tick) != TYPE_INT or int(visual_tick) < 0:
		return idle
	var start := int(actor["move_start_tick"])
	var finish := int(actor["move_finish_tick"])
	if finish <= start:
		return idle
	var dx := int(actor["move_to_x"]) - int(actor["move_from_x"])
	var dy := int(actor["move_to_y"]) - int(actor["move_from_y"])
	if absi(dx) + absi(dy) != 1:
		return idle
	row = _row(dx, dy)
	if int(visual_tick) < start or int(visual_tick) >= finish:
		return _idle(row, "act")
	var phase := float(int(visual_tick) - start) / float(finish - start)
	return _walk(row, phase, "act")


## Exact caller-owned admission selects a six-column walk atlas. Otherwise use
## the unchanged three-column idle atlas at column0. No resource lookup occurs.
static func art_selection(npc_id: String, motion: Dictionary,
		admitted_walk_paths: Dictionary = {}) -> Dictionary:
	var row := 0
	if typeof(motion.get("row", null)) == TYPE_INT:
		row = _safe_row(int(motion["row"]))
	var uses_walk := false
	var frame := 0
	var idle_path: String = _IDLE_PATHS.get(npc_id, "")
	var path := idle_path
	if not idle_path.is_empty() and motion.get("moving", null) == true \
			and typeof(motion.get("moving", null)) == TYPE_BOOL \
			and typeof(motion.get("frame", null)) == TYPE_INT \
			and int(motion["frame"]) >= 0 and int(motion["frame"]) < WALK_FRAME_COUNT \
			and typeof(admitted_walk_paths.get(npc_id, null)) == TYPE_STRING \
			and admitted_walk_paths[npc_id] == _WALK_PATHS[npc_id]:
		path = _WALK_PATHS[npc_id]
		frame = int(motion["frame"])
		uses_walk = true
	return {"path": path, "region": Rect2(Vector2(frame, row) * CELL_SIZE, CELL_SIZE),
		"uses_walk_art": uses_walk}


static func _address_valid(address: Variant, site_id: String, floor_id: String) -> bool:
	if not address is Dictionary or address.get("site_id", null) != site_id \
			or address.get("floor_id", null) != floor_id:
		return false
	var cell: Variant = address.get("cell", null)
	return cell is Array and cell.size() == 2 and typeof(cell[0]) == TYPE_INT \
		and typeof(cell[1]) == TYPE_INT and int(cell[0]) >= 0 and int(cell[1]) >= 0


static func _phase_valid(phase: Variant) -> bool:
	return typeof(phase) in [TYPE_INT, TYPE_FLOAT] and is_finite(float(phase)) \
		and float(phase) >= 0.0 and float(phase) < 1.0


static func _actor_facing(actor: Dictionary, retained_row: int) -> int:
	if typeof(actor.get("facing_x", null)) != TYPE_INT \
			or typeof(actor.get("facing_y", null)) != TYPE_INT:
		return _safe_row(retained_row)
	var dx := int(actor["facing_x"])
	var dy := int(actor["facing_y"])
	return _row(dx, dy) if absi(dx) + absi(dy) == 1 else _safe_row(retained_row)


static func _row(dx: int, dy: int) -> int:
	return 2 if dx > 0 else 1 if dx < 0 else 3 if dy < 0 else 0


static func _safe_row(row: int) -> int:
	return row if row >= 0 and row <= 3 else 0


static func _idle(row: int, source: String) -> Dictionary:
	return {"moving": false, "row": _safe_row(row), "frame": 0, "phase": 0.0, "source": source}


static func _walk(row: int, phase: float, source: String) -> Dictionary:
	return {"moving": true, "row": row, "frame": mini(WALK_FRAME_COUNT - 1,
		int(floor(phase * WALK_FRAME_COUNT))), "phase": phase, "source": source}
