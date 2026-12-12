extends RefCounted
## Optional ordinary-walk cell authority. No clocks, views, RNG or live writes.

const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const MAX_TICK := 2147483647


static func is_enabled(board: Variant) -> bool:
	return typeof(board) == TYPE_DICTIONARY \
		and board.get("movement_commit_policy", "end_step") == "midpoint_v1"


static func commit_tick(start: int, duration: int) -> int:
	@warning_ignore("integer_division")
	var half: int = (duration + 1) / 2
	return start + half


## This checks the last processed spatial boundary, not the next combat_tick.
## A self-hashed checkpoint must still prove an internally coherent commitment.
static func state_diagnostic(state: Dictionary) -> String:
	var board_value: Variant = state.get("board", null)
	var rule_value: Variant = state.get("ruleset", null)
	var board_declares: bool = typeof(board_value) == TYPE_DICTIONARY and board_value.has("movement_commit_policy")
	var rule_declares: bool = typeof(rule_value) == TYPE_DICTIONARY and rule_value.has("movement_commit_policy")
	var new_schema: bool = typeof(rule_value) == TYPE_DICTIONARY \
		and typeof(rule_value.get("schema_version", null)) == TYPE_INT and int(rule_value["schema_version"]) >= 12
	if not board_declares and not rule_declares and not new_schema:
		if typeof(state.get("actors", null)) == TYPE_DICTIONARY:
			for actor: Variant in state["actors"].values():
				if typeof(actor) == TYPE_DICTIONARY and (actor.has("move_commit_tick") or actor.has("move_committed")):
					return "legacy walk actor cannot carry midpoint fields"
		return ""
	if typeof(board_value) != TYPE_DICTIONARY or typeof(rule_value) != TYPE_DICTIONARY \
			or not new_schema or not board_declares or not rule_declares \
			or typeof(rule_value["movement_commit_policy"]) != TYPE_STRING \
			or rule_value["movement_commit_policy"] not in ["end_step", "midpoint_v1"] \
			or typeof(board_value["movement_commit_policy"]) != TYPE_STRING \
			or board_value["movement_commit_policy"] != rule_value["movement_commit_policy"]:
		return "walk commit policy differs between board and ruleset"
	if not is_enabled(board_value):
		if typeof(state.get("actors", null)) != TYPE_DICTIONARY:
			return "walk commit actor ledger is invalid"
		for actor: Variant in state["actors"].values():
			if typeof(actor) != TYPE_DICTIONARY or actor.has("move_commit_tick") or actor.has("move_committed"):
				return "end-step actor cannot carry midpoint fields"
		return ""
	var board: Dictionary = board_value
	if typeof(board.get("width", null)) != TYPE_INT or typeof(board.get("height", null)) != TYPE_INT \
			or int(board["width"]) < 1 or int(board["height"]) < 1 \
			or typeof(board.get("terrain", null)) != TYPE_ARRAY or board["terrain"].size() != int(board["height"]):
		return "walk commit board structure is invalid"
	for row: Variant in board["terrain"]:
		if typeof(row) != TYPE_STRING or row.length() != int(board["width"]):
			return "walk commit terrain row is invalid"
	if typeof(state.get("spatial_tick", null)) != TYPE_INT or typeof(state.get("combat_tick", null)) != TYPE_INT:
		return "walk commit sampled boundary is invalid"
	var tick: int = state["spatial_tick"]
	var next_tick: int = state["combat_tick"]
	if tick < 0 or next_tick < tick or next_tick - tick > 1 or next_tick > MAX_TICK:
		return "walk commit sampled boundary disagrees with next tick"
	if typeof(state.get("actors", null)) != TYPE_DICTIONARY \
			or typeof(state.get("occupancy", null)) != TYPE_ARRAY \
			or typeof(state.get("move_reservations", null)) != TYPE_ARRAY:
		return "walk commit actor/occupancy ledgers are invalid"
	var actors: Dictionary = state["actors"]
	var occupied := _ledger(state["occupancy"], board, actors)
	var reserved := _ledger(state["move_reservations"], board, actors)
	if not bool(occupied.get("ok", false)) or not bool(reserved.get("ok", false)):
		return "walk commit occupancy/reservation entry is invalid or duplicated"
	for key: String in reserved["cells"]:
		if occupied["cells"].has(key):
			return "walk commit reserved destination is already occupied"
	if typeof(state.get("terminal_result", null)) != TYPE_STRING \
			or (state.has("pending_terminal_result") and typeof(state["pending_terminal_result"]) != TYPE_STRING):
		return "walk commit terminal ledger is invalid"
	var terminal: bool = not String(state.get("terminal_result", "")).is_empty() \
		or not String(state.get("pending_terminal_result", "")).is_empty()
	for id: Variant in actors:
		if typeof(id) != TYPE_STRING or typeof(actors[id]) != TYPE_DICTIONARY:
			return "walk commit actor structure is invalid"
		var actor: Dictionary = actors[id]
		for field: String in ["cell_x", "cell_y", "move_start_tick", "move_finish_tick", "move_commit_tick",
				"move_from_x", "move_from_y", "move_to_x", "move_to_y", "root_until_tick", "hard_cc_until_tick"]:
			if typeof(actor.get(field, null)) != TYPE_INT:
				return "walk commit actor integer ledger is invalid"
		if int(actor["root_until_tick"]) < 0 or int(actor["hard_cc_until_tick"]) < 0:
			return "walk commit actor control expiry is invalid"
		if typeof(actor.get("is_moving", null)) != TYPE_BOOL or typeof(actor.get("move_committed", null)) != TYPE_BOOL:
			return "walk commit actor boolean ledger is invalid"
		if (actor.has("lightness_phase") and (typeof(actor["lightness_phase"]) != TYPE_STRING \
				or actor["lightness_phase"] not in ["idle", "startup", "air", "recovery"])) \
				or typeof(actor.get("is_escaped", null)) != TYPE_BOOL or typeof(actor.get("is_downed", null)) != TYPE_BOOL:
			return "walk commit actor phase/disabled ledger is invalid"
		var own_cell := [int(actor["cell_x"]), int(actor["cell_y"])]
		if not Grid.is_walkable(board, own_cell):
			return "walk commit actor anchor is not a standing cell"
		var phase: String = String(actor.get("lightness_phase", "idle"))
		var escaped: bool = bool(actor.get("is_escaped", false))
		var own_occupied: Array = occupied["by_actor"].get(id, [])
		var own_reserved: Array = reserved["by_actor"].get(id, [])
		if not bool(actor["is_moving"]):
			if int(actor["move_commit_tick"]) != 0 or bool(actor["move_committed"]):
				return "idle walk actor retains a midpoint commitment"
			if phase != "idle":
				continue # The owning traversal validator checks its separate phases.
			if not own_reserved.is_empty() or own_occupied.size() != (0 if escaped else 1) \
					or (not escaped and own_occupied[0] != own_cell):
				return "idle walk actor occupancy/reservation disagrees with anchor"
			continue
		if terminal or phase != "idle" or escaped or bool(actor.get("is_downed", false)):
			return "walk commitment conflicts with terminal/traversal/disabled actor"
		# New-policy hits cancel ordinary walking in their own boundary. Active
		# root/hard control plus a retained walk is therefore unreachable, even
		# when an attacker recomputes a checkpoint's own hash and cell ledger.
		if tick < int(actor["root_until_tick"]) or tick < int(actor["hard_cc_until_tick"]):
			return "walk commitment conflicts with active root or hard control"
		var start: int = actor["move_start_tick"]
		var finish: int = actor["move_finish_tick"]
		var commit: int = actor["move_commit_tick"]
		var from := [int(actor["move_from_x"]), int(actor["move_from_y"])]
		var to := [int(actor["move_to_x"]), int(actor["move_to_y"])]
		if start < 0 or finish <= start or finish - start > 1000000 or finish > MAX_TICK \
				or commit != commit_tick(start, finish - start) or tick < start or tick >= finish \
				or not Grid.can_walk_edge(board, from, to):
			return "walk commit locked geometry or timing is invalid"
		var committed: bool = actor["move_committed"]
		if committed != (tick >= commit) or own_cell != (to if committed else from) \
				or own_occupied.size() != 1 or own_occupied[0] != own_cell:
			return "walk commit cell/occupancy differs from sampled commitment"
		if (committed and not own_reserved.is_empty()) \
				or (not committed and (own_reserved.size() != 1 or own_reserved[0] != to)):
			return "walk commit reservation differs from sampled commitment"
	return ""


static func _ledger(entries: Array, board: Dictionary, actors: Dictionary) -> Dictionary:
	var cells: Dictionary = {}
	var by_actor: Dictionary = {}
	for entry: Variant in entries:
		if typeof(entry) != TYPE_STRING:
			return {"ok": false}
		var parts: PackedStringArray = entry.split("=", true)
		if parts.size() != 2 or not actors.has(parts[1]):
			return {"ok": false}
		var coordinates: PackedStringArray = parts[0].split(",", true)
		if coordinates.size() != 2 or not coordinates[0].is_valid_int() or not coordinates[1].is_valid_int():
			return {"ok": false}
		var cell := [int(coordinates[0]), int(coordinates[1])]
		var key: String = Grid.cell_key(cell)
		if not Grid.is_walkable(board, cell) or entry != Grid.occupancy_entry(cell, parts[1]) or cells.has(key):
			return {"ok": false}
		cells[key] = parts[1]
		if not by_actor.has(parts[1]):
			by_actor[parts[1]] = []
		by_actor[parts[1]].append(cell)
	return {"ok": true, "cells": cells, "by_actor": by_actor}
