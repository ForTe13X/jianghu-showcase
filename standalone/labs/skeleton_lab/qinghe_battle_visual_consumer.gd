class_name QingheBattleVisualConsumer
extends RefCounted
## Pure presentation adapter for an already-projected spatial battle replay.
##
## The adapter owns no combat facts. It turns exact character identities,
## projected positions, declared routes and exact technique pairs into disposable
## visual descriptors. Every returned Dictionary is detached from its input.

const CONSUMER := "QINGHE_REPORT_ONLY_BATTLE_VISUAL_RUNTIME_CONSUMER"
const DEFAULT_FACING := "south"
const FACINGS: PackedStringArray = ["south", "west", "east", "north"]
const VISIBLE_STATES: PackedStringArray = [
	"IDLE", "MOVING", "COVER_POSE", "CONTACT_POSE", "TECHNIQUE", "REACTION",
]


## Identity lookup has one input: the projected outcome unit's character_id.
## Other fields are deliberately ignored and cannot select a filename or alias.
static func actor_for_unit(projected_unit: Variant, catalog: Dictionary) -> Dictionary:
	if typeof(projected_unit) != TYPE_DICTIONARY:
		return {}
	var character_id_v: Variant = (projected_unit as Dictionary).get("character_id")
	if typeof(character_id_v) != TYPE_STRING:
		return {}
	return actor_for_character_id(String(character_id_v), catalog)


static func actor_for_character_id(character_id: String, catalog: Dictionary) -> Dictionary:
	var actors_v: Variant = catalog.get("actors")
	if typeof(actors_v) != TYPE_DICTIONARY:
		return {}
	var actor_v: Variant = (actors_v as Dictionary).get(character_id)
	return (actor_v as Dictionary).duplicate(true) if typeof(actor_v) == TYPE_DICTIONARY else {}


static func actor_atlas_path(character_id: String, catalog: Dictionary) -> String:
	var actor := actor_for_character_id(character_id, catalog)
	if actor.is_empty():
		return ""
	var files_v: Variant = catalog.get("files")
	if typeof(files_v) != TYPE_DICTIONARY:
		return ""
	var file_v: Variant = (files_v as Dictionary).get(String(actor.get("file_id", "")))
	return String((file_v as Dictionary).get("path", "")) \
		if typeof(file_v) == TYPE_DICTIONARY else ""


## Returns a detached, JSON-friendly exact atlas-cell descriptor.
static func frame_descriptor(character_id: String, clip_id: String, facing: String,
		ordinal: int, catalog: Dictionary) -> Dictionary:
	if not FACINGS.has(facing):
		return {}
	var actor := actor_for_character_id(character_id, catalog)
	if actor.is_empty():
		return {}
	var clips_v: Variant = actor.get("clips_by_id")
	if typeof(clips_v) != TYPE_DICTIONARY:
		return {}
	var clip_v: Variant = (clips_v as Dictionary).get(clip_id)
	if typeof(clip_v) != TYPE_DICTIONARY:
		return {}
	var clip: Dictionary = clip_v
	var by_facing_v: Variant = clip.get("facings_by_id")
	if typeof(by_facing_v) != TYPE_DICTIONARY:
		return {}
	var facing_v: Variant = (by_facing_v as Dictionary).get(facing)
	if typeof(facing_v) != TYPE_DICTIONARY:
		return {}
	var facing_entry: Dictionary = facing_v
	var frames_v: Variant = facing_entry.get("frames")
	if typeof(frames_v) != TYPE_ARRAY or (frames_v as Array).is_empty():
		return {}
	var frame_size_v: Variant = actor.get("frame_size")
	if typeof(frame_size_v) != TYPE_ARRAY or (frame_size_v as Array).size() != 2:
		return {}
	var frames: Array = frames_v
	var frame_offset := posmod(ordinal, frames.size())
	var column := int(frames[frame_offset])
	var width := int((frame_size_v as Array)[0])
	var height := int((frame_size_v as Array)[1])
	var path := actor_atlas_path(character_id, catalog)
	if path.is_empty():
		return {}
	return {
		"character_id": character_id,
		"clip_id": clip_id,
		"facing": facing,
		"frame_ordinal": frame_offset,
		"atlas_column": column,
		"atlas_row": int(clip.get("row", -1)),
		"atlas_path": path,
		"region": [column * width, int(clip.get("row", -1)) * height, width, height],
		"pivot": (actor.get("pivot", []) as Array).duplicate(),
		"fps": int(clip.get("fps", 0)),
		"loop": bool(clip.get("loop", false)),
		"ordered_frame_rgba_sha256": String(facing_entry.get(
			"ordered_frame_rgba_sha256", "")),
	}


static func snapshot_frame_ordinal(beat_index: int, frame_count: int) -> int:
	return posmod(beat_index, frame_count) if frame_count > 0 else -1


static func live_frame_ordinal(elapsed_seconds: float, fps: int, frame_count: int) -> int:
	if elapsed_seconds < 0.0 or fps <= 0 or frame_count <= 0:
		return -1
	return posmod(int(floor(elapsed_seconds * float(fps))), frame_count)


static func cardinal_facing_from_global_cells(previous: Variant, destination: Variant) -> String:
	if typeof(previous) != TYPE_ARRAY or typeof(destination) != TYPE_ARRAY:
		return ""
	var from_cell: Array = previous
	var to_cell: Array = destination
	if from_cell.size() != 2 or to_cell.size() != 2:
		return ""
	if not _is_int(from_cell[0]) or not _is_int(from_cell[1]) \
			or not _is_int(to_cell[0]) or not _is_int(to_cell[1]):
		return ""
	var dx := int(to_cell[0]) - int(from_cell[0])
	var dy := int(to_cell[1]) - int(from_cell[1])
	match Vector2i(dx, dy):
		Vector2i(0, 1):
			return "south"
		Vector2i(-1, 0):
			return "west"
		Vector2i(1, 0):
			return "east"
		Vector2i(0, -1):
			return "north"
	return ""


## Converts exact arena positions through the arena's public global-cell query.
## Empty means unresolved, zero, diagonal or more than one authored cell.
static func facing_between_positions(arena: Variant, previous: Variant,
		destination: Variant) -> String:
	if arena == null or typeof(previous) != TYPE_DICTIONARY \
			or typeof(destination) != TYPE_DICTIONARY:
		return ""
	if not arena.is_position(previous as Dictionary) \
			or not arena.is_position(destination as Dictionary):
		return ""
	return cardinal_facing_from_global_cells(
		arena.global_cell(previous as Dictionary), arena.global_cell(destination as Dictionary))


## Exact skill_id + animation_cue selection. basic_attack is deliberately
## separate and only accepts an empty skill id. Unknown pairs return no asset.
static func technique_descriptor(character_id: String, skill_id: String,
		animation_cue: String, facing: String, ordinal: int,
		catalog: Dictionary) -> Dictionary:
	var normalized_facing := facing if FACINGS.has(facing) else DEFAULT_FACING
	if skill_id.is_empty() and animation_cue == "basic_attack":
		var basic_body := frame_descriptor(character_id, "basic_attack",
			normalized_facing, ordinal, catalog)
		if basic_body.is_empty():
			return _technique_fallback(skill_id, animation_cue)
		return {
			"admitted": true,
			"kind": "basic_attack",
			"skill_id": "",
			"animation_cue": "basic_attack",
			"body": basic_body,
			"fx": {},
		}
	var cues_v: Variant = catalog.get("cues")
	if typeof(cues_v) != TYPE_DICTIONARY:
		return _technique_fallback(skill_id, animation_cue)
	var cue_v: Variant = (cues_v as Dictionary).get(_pair_key(skill_id, animation_cue))
	if typeof(cue_v) != TYPE_DICTIONARY:
		return _technique_fallback(skill_id, animation_cue)
	var cue: Dictionary = cue_v
	if String(cue.get("actor_character_id", "")) != character_id:
		return _technique_fallback(skill_id, animation_cue)
	var body := frame_descriptor(character_id, String(cue.get("body_clip_id", "")),
		normalized_facing, ordinal, catalog)
	var fx := _fx_descriptor(cue, ordinal, catalog)
	if body.is_empty() or fx.is_empty():
		return _technique_fallback(skill_id, animation_cue)
	return {
		"admitted": true,
		"kind": "skill",
		"skill_id": skill_id,
		"animation_cue": animation_cue,
		"body": body,
		"fx": fx,
	}


static func obstacle_descriptor(topology_id: String, obstacle_key: String,
		catalog: Dictionary) -> Dictionary:
	var bindings_v: Variant = catalog.get("obstacles")
	var files_v: Variant = catalog.get("files")
	if typeof(bindings_v) != TYPE_DICTIONARY or typeof(files_v) != TYPE_DICTIONARY:
		return {}
	var binding_v: Variant = (bindings_v as Dictionary).get(
		_pair_key(topology_id, obstacle_key))
	if typeof(binding_v) != TYPE_DICTIONARY:
		return {}
	var binding: Dictionary = binding_v
	var file_v: Variant = (files_v as Dictionary).get(String(binding.get("file_id", "")))
	if typeof(file_v) != TYPE_DICTIONARY:
		return {}
	return {
		"topology_id": topology_id,
		"obstacle_key": obstacle_key,
		"atlas_path": String((file_v as Dictionary).get("path", "")),
		"region": (binding.get("region", []) as Array).duplicate(),
	}


static func transition_for_beat(current: String, beat: Variant) -> Dictionary:
	if typeof(beat) != TYPE_DICTIONARY:
		return {"state": current, "settles_to": current}
	if current == "TERMINAL":
		return {"state": "TERMINAL", "settles_to": "TERMINAL"}
	var entry: Dictionary = beat
	var kind := String(entry.get("kind", ""))
	if kind == "result":
		return {"state": "TERMINAL", "settles_to": "TERMINAL"}
	if kind == "escape":
		return {"state": "HIDDEN", "settles_to": "HIDDEN"}
	for update_v in entry.get("unit_updates", []):
		if typeof(update_v) == TYPE_DICTIONARY \
				and String((update_v as Dictionary).get("gesture", "")) == "down":
			return {"state": "DOWN", "settles_to": "DOWN"}
	if current == "DOWN":
		return {"state": "DOWN", "settles_to": "DOWN"}
	match kind:
		"deploy", "reinforce":
			return {"state": "IDLE", "settles_to": "IDLE"}
		"move_cue":
			return {"state": "MOVING", "settles_to": "IDLE"}
		"obstacle_use":
			return {"state": "COVER_POSE", "settles_to": "IDLE"}
		"contact":
			return {"state": "CONTACT_POSE", "settles_to": "IDLE"}
		"technique":
			return {"state": "TECHNIQUE", "settles_to": "IDLE"}
		"hit", "miss", "shield", "stun", "dot", "reflect", "immune":
			return {"state": "REACTION", "settles_to": "IDLE"}
	return {"state": "IDLE" if current in VISIBLE_STATES else current,
		"settles_to": "IDLE" if current in VISIBLE_STATES else current}


## Builds a deterministic receipt/command map without modifying replay or arena.
## The input must already be the strict projector output used by the screen.
static func build_snapshot_commands(replay: Variant, arena: Variant,
		catalog: Dictionary, visuals_enabled: bool = true) -> Dictionary:
	if typeof(replay) != TYPE_DICTIONARY or arena == null:
		return {}
	var projected: Dictionary = replay
	var source_v: Variant = projected.get("source")
	var units_v: Variant = projected.get("units")
	var beats_v: Variant = projected.get("beats")
	if typeof(source_v) != TYPE_DICTIONARY or typeof(units_v) != TYPE_ARRAY \
			or typeof(beats_v) != TYPE_ARRAY:
		return {}
	var topology_id := String((source_v as Dictionary).get("topology_id", ""))
	var pack_active := visuals_enabled and not catalog.is_empty() \
		and topology_id == String(arena.id)
	var characters := {}
	var positions := {}
	var facings := {}
	var states := {}
	var actors: Array = []
	for unit_v in units_v as Array:
		if typeof(unit_v) != TYPE_DICTIONARY:
			return {}
		var unit: Dictionary = unit_v
		var unit_id := String(unit.get("unit_id", ""))
		if unit_id.is_empty() or characters.has(unit_id):
			return {}
		characters[unit_id] = String(unit.get("character_id", ""))
		facings[unit_id] = DEFAULT_FACING
		states[unit_id] = "HIDDEN"
		var actor := actor_for_unit(unit, catalog) if pack_active else {}
		actors.append({"unit_id": unit_id, "character_id": characters[unit_id],
			"asset_admitted": not actor.is_empty(),
			"atlas_path": actor_atlas_path(characters[unit_id], catalog)
				if not actor.is_empty() else ""})
	var obstacles := _snapshot_obstacles(topology_id, arena, catalog, pack_active)
	var commands: Array = []
	var terminal := false
	var beats: Array = beats_v
	for beat_index in range(beats.size()):
		var beat_v: Variant = beats[beat_index]
		if typeof(beat_v) != TYPE_DICTIONARY:
			return {}
		var beat: Dictionary = beat_v
		var kind := String(beat.get("kind", ""))
		var actor_id := String(beat.get("actor_id", ""))
		var command := {"beat_index": beat_index, "kind": kind,
			"source_event_refs": (beat.get("source_event_refs", []) as Array).duplicate(),
			"actor_id": actor_id, "target_id": String(beat.get("target_id", "")),
			"pack_active": pack_active}
		if terminal:
			command["ignored_after_terminal"] = true
			commands.append(command)
			continue
		match kind:
			"deploy", "reinforce":
				var revealed := _exact_actor_position_update(beat, actor_id, arena)
				if not revealed.is_empty() and characters.has(actor_id):
					positions[actor_id] = revealed.duplicate(true)
					states[actor_id] = "IDLE"
					command["position"] = revealed.duplicate(true)
					command["visual"] = frame_descriptor(characters[actor_id], "idle",
						String(facings[actor_id]), beat_index, catalog) if pack_active else {}
			"path":
				command["planned_positions"] = (beat.get("planned_positions", []) as Array).duplicate(true)
			"move_cue":
				var destination := _exact_actor_position_update(beat, actor_id, arena)
				var previous: Dictionary = positions.get(actor_id, {})
				var facing := facing_between_positions(arena, previous, destination)
				var cardinal := not facing.is_empty()
				if not destination.is_empty() and characters.has(actor_id):
					positions[actor_id] = destination.duplicate(true)
					if cardinal:
						facings[actor_id] = facing
					states[actor_id] = "IDLE"
					command["from"] = previous.duplicate(true)
					command["position"] = destination.duplicate(true)
					command["cardinal"] = cardinal
					command["facing"] = String(facings.get(actor_id, DEFAULT_FACING))
					var clip_id := "walk" if cardinal else "idle"
					command["visual"] = frame_descriptor(characters[actor_id], clip_id,
						String(facings[actor_id]), beat_index, catalog) if pack_active else {}
			"contact":
				var target_id := String(beat.get("target_id", ""))
				var contact_facing := facing_between_positions(arena,
					positions.get(actor_id, {}), positions.get(target_id, {}))
				if not contact_facing.is_empty() and characters.has(actor_id):
					facings[actor_id] = contact_facing
				command["facing"] = contact_facing
				command["moved"] = false
			"technique":
				var descriptor := technique_descriptor(
					String(characters.get(actor_id, "")), String(beat.get("skill_id", "")),
					String(beat.get("animation_cue", "")),
					String(facings.get(actor_id, DEFAULT_FACING)), beat_index, catalog) \
					if pack_active else _technique_fallback(
						String(beat.get("skill_id", "")), String(beat.get("animation_cue", "")))
				command["technique"] = descriptor
			"obstacle_use":
				command["obstacle_key"] = String(beat.get("obstacle_key", ""))
				command["use_kind"] = String(beat.get("use_kind", ""))
			"escape":
				if characters.has(actor_id):
					states[actor_id] = "HIDDEN"
			"result":
				terminal = true
		for update_v in beat.get("unit_updates", []):
			if typeof(update_v) != TYPE_DICTIONARY:
				continue
			var update: Dictionary = update_v
			var unit_id := String(update.get("unit_id", ""))
			var gesture := String(update.get("gesture", ""))
			if not characters.has(unit_id):
				continue
			if gesture == "down":
				states[unit_id] = "DOWN"
			elif gesture == "hit" and states.get(unit_id, "") != "DOWN":
				states[unit_id] = "IDLE"
			command.get_or_add("reported_updates", []).append({
				"unit_id": unit_id, "gesture": gesture,
				"hp_after": int(update.get("hp_after", 0))})
		commands.append(command)
	return {
		"consumer": CONSUMER,
		"pack_active": pack_active,
		"topology_id": topology_id,
		"actors": actors,
		"obstacles": obstacles,
		"commands": commands,
		"positions": positions.duplicate(true),
		"facings": facings.duplicate(true),
		"states": states.duplicate(true),
	}


static func _snapshot_obstacles(topology_id: String, arena: Variant,
		catalog: Dictionary, pack_active: bool) -> Array:
	var out: Array = []
	for obstacle_v in arena.obstacles:
		if typeof(obstacle_v) != TYPE_DICTIONARY:
			continue
		var obstacle: Dictionary = obstacle_v
		var art := obstacle_descriptor(topology_id, String(obstacle.get("key", "")), catalog) \
			if pack_active else {}
		out.append({
			"topology_id": topology_id,
			"obstacle_key": String(obstacle.get("key", "")),
			"zone": String(obstacle.get("zone", "")),
			"cell": (obstacle.get("cell", []) as Array).duplicate(),
			"traversal": String(obstacle.get("traversal", "")),
			"move_cost": int(obstacle.get("move_cost", 0)),
			"use_kind": String(obstacle.get("use_kind", "")),
			"use_cells": (obstacle.get("use_cells", []) as Array).duplicate(true),
			"art": art,
		})
	return out


static func _exact_actor_position_update(beat: Dictionary, actor_id: String,
		arena: Variant) -> Dictionary:
	var updates_v: Variant = beat.get("position_updates")
	if typeof(updates_v) != TYPE_ARRAY or (updates_v as Array).size() != 1:
		return {}
	var update_v: Variant = (updates_v as Array)[0]
	if typeof(update_v) != TYPE_DICTIONARY:
		return {}
	var update: Dictionary = update_v
	if String(update.get("unit_id", "")) != actor_id:
		return {}
	var position := {"zone": String(update.get("zone", "")),
		"cell": (update.get("cell", []) as Array).duplicate()}
	return position if arena.is_position(position) else {}


static func _fx_descriptor(cue: Dictionary, ordinal: int, catalog: Dictionary) -> Dictionary:
	var frames_v: Variant = cue.get("fx_frames")
	if typeof(frames_v) != TYPE_ARRAY or (frames_v as Array).is_empty():
		return {}
	var files_v: Variant = catalog.get("files")
	if typeof(files_v) != TYPE_DICTIONARY:
		return {}
	var file_v: Variant = (files_v as Dictionary).get(String(cue.get("fx_file_id", "")))
	if typeof(file_v) != TYPE_DICTIONARY:
		return {}
	var frames: Array = frames_v
	var frame_offset := posmod(ordinal, frames.size())
	var column := int(frames[frame_offset])
	var row := int(cue.get("fx_row", -1))
	return {
		"clip_id": String(cue.get("fx_clip_id", "")),
		"frame_ordinal": frame_offset,
		"atlas_column": column,
		"atlas_row": row,
		"atlas_path": String((file_v as Dictionary).get("path", "")),
		"region": [column * 64, row * 64, 64, 64],
		"pivot": [32, 32],
		"fps": int(cue.get("fx_fps", 0)),
		"loop": bool(cue.get("fx_loop", false)),
		"ordered_frame_rgba_sha256": String(cue.get(
			"fx_ordered_frame_rgba_sha256", "")),
	}


static func _technique_fallback(skill_id: String, animation_cue: String) -> Dictionary:
	return {"admitted": false, "kind": "truthful_generic_cue",
		"skill_id": skill_id, "animation_cue": animation_cue,
		"body": {}, "fx": {}}


static func _pair_key(first: String, second: String) -> String:
	return first + "\u001f" + second


static func _is_int(value: Variant) -> bool:
	return typeof(value) == TYPE_INT
