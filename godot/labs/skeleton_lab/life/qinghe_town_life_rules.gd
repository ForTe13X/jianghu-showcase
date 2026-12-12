class_name QingheTownLifeRules
extends RefCounted
## Pure, source-validated minute commands. Geometry and stock are caller inputs.
## The host commits returned life and the exact grain debit together.

const Catalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const ResponseJobs = preload("res://labs/skeleton_lab/life/qinghe_civil_response_jobs.gd")
const Presence = preload("res://labs/skeleton_lab/life/qinghe_resident_presence.gd")
const Resources = preload("res://labs/skeleton_lab/life/qinghe_resident_resources.gd")
const Hash = preload("res://core/state_hash.gd")
const SCHEMA_VERSION := 1
const EXPANDED_SCHEMA_VERSION := 2
const RESPONSE_SCHEMA_VERSION := 3
const ASSIGNMENT_SCHEMA_VERSION := 4
const INJURY_SCHEMA_VERSION := 5
const MINUTES_PER_DAY := 1440
const CELLS_PER_MINUTE := 2
const NEED_CAP := 100
const HUNGER_INTERVAL_MINUTES := 10
const HUNGER_SEEK := 60
const HUNGER_SATISFIED := 25
const FATIGUE_SEEK := 85
const FATIGUE_RESTED := 35
const FATIGUE_INTERVAL_MINUTES := 5
const MEAL_RELIEF := 40
const MAX_COUNTER := 1000000000
const MAX_ROUTE_CELLS := 4096
const LIFE_KEYS := ["schema_version", "minute_of_day", "residents", "kitchen"]
const RESIDENT_KEYS := ["id", "site_id", "floor_id", "cell", "activity", "goal_activity",
	"goal_anchor", "route", "activity_progress", "hunger", "fatigue", "blocked_reason", "movement_edges"]
const ASSIGNMENT_LIFE_KEYS := ["schema_version", "minute_of_day", "residents", "kitchen", "assignments"]
const INJURY_LIFE_KEYS := ["schema_version", "minute_of_day", "residents", "kitchen", "assignments", "recoveries"]
const KITCHEN_KEYS := ["escrow_grain", "progress", "servings", "grain_spent", "produced", "eaten"]
const ADDRESS_KEYS := ["site_id", "floor_id", "cell"]
const EDGE_KEYS := ["from", "to", "kind", "link_id"]
const GOAL_ACTIVITIES := ["rest", "sleep", "eat", "social", "work", "patrol", "cook"]
const BLOCK_REASONS := ["", "missing_route", "capacity", "occupied_route", "no_grain", "no_food", "pantry_full"]


static func initial_state() -> Dictionary:
	var residents: Array = []
	for profile_value in Catalog.profiles():
		var profile: Dictionary = profile_value
		var home: Dictionary = Catalog.anchor(String(profile["home_anchor"]))
		residents.append({"id": String(profile["id"]), "site_id": String(home["site_id"]),
			"floor_id": String(home["floor_id"]), "cell": (home["cell"] as Array).duplicate(),
			"activity": "rest", "goal_activity": "rest", "goal_anchor": String(home["id"]),
			"route": [], "activity_progress": 0, "hunger": 25, "fatigue": 20,
			"blocked_reason": "", "movement_edges": []})
	return {"schema_version": SCHEMA_VERSION, "minute_of_day": 480, "residents": residents,
		"kitchen": {"escrow_grain": 0, "progress": 0, "servings": 0,
			"grain_spent": 0, "produced": 0, "eaten": 0}}


## Explicit new content factory. Historical initial_state remains exactly4.
static func initial_expanded_state() -> Dictionary:
	var out := initial_state()
	_append_expanded_residents(out)
	return out


## Pure opt-in upgrade; neither a load nor a projection may call this implicitly.
## Existing4 rows, minute and kitchen are copied without rebuilding any fact.
static func plan_expand_roster(life: Variant, geometry: Dictionary) -> Dictionary:
	var source := compile_source(geometry)
	if not validate_compiled_source(life, source):
		return {"ok": false, "diagnostic": "invalid source life or geometry"}
	if int(life["schema_version"]) == EXPANDED_SCHEMA_VERSION:
		return {"ok": true, "life": (life as Dictionary).duplicate(true),
			"already_expanded": true, "diagnostic": ""}
	var out: Dictionary = (life as Dictionary).duplicate(true)
	_append_expanded_residents(out)
	if not validate_compiled_source(out, source):
		return {"ok": false, "diagnostic": "expanded homes or anchors are invalid or occupied"}
	for profile: Dictionary in Catalog.expanded_profiles().slice(Catalog.NPC_IDS.size()):
		var home := _address(Catalog.anchor(String(profile["home_anchor"])))
		for field: String in ["work_anchor", "meal_anchor", "social_anchor"]:
			var target := _address(Catalog.anchor(String(profile[field])))
			if home != target and (source.route(home, target).is_empty() or source.route(target, home).is_empty()):
				return {"ok": false, "diagnostic": "expanded resident destination has no reciprocal route"}
	return {"ok": true, "life": out, "already_expanded": false, "diagnostic": ""}


static func roster_ids(life: Variant) -> Array:
	if not life is Dictionary or typeof(life.get("schema_version", null)) != TYPE_INT:
		return []
	match int(life["schema_version"]):
		SCHEMA_VERSION: return Catalog.NPC_IDS.duplicate()
		EXPANDED_SCHEMA_VERSION: return Catalog.EXPANDED_NPC_IDS.duplicate()
		RESPONSE_SCHEMA_VERSION: return Catalog.EXPANDED_NPC_IDS.duplicate()
		ASSIGNMENT_SCHEMA_VERSION: return Catalog.EXPANDED_NPC_IDS.duplicate()
		INJURY_SCHEMA_VERSION: return Catalog.EXPANDED_NPC_IDS.duplicate()
	return []


static func _append_expanded_residents(life: Dictionary) -> void:
	for profile: Dictionary in Catalog.expanded_profiles().slice(Catalog.NPC_IDS.size()):
		var home := Catalog.anchor(String(profile["home_anchor"]))
		(life["residents"] as Array).append({"id": String(profile["id"]),
			"site_id": String(home["site_id"]), "floor_id": String(home["floor_id"]),
			"cell": (home["cell"] as Array).duplicate(), "activity": "rest", "goal_activity": "rest",
			"goal_anchor": String(home["id"]), "route": [], "activity_progress": 0,
			"hunger": 25, "fatigue": 20, "blocked_reason": "", "movement_edges": []})
	life["schema_version"] = EXPANDED_SCHEMA_VERSION


static func is_valid(life: Variant) -> bool:
	if not life is Dictionary or typeof(life.get("schema_version")) != TYPE_INT:
		return false
	var state: Dictionary = life
	var expected: Array = INJURY_LIFE_KEYS if state["schema_version"] == INJURY_SCHEMA_VERSION else \
		ASSIGNMENT_LIFE_KEYS if state["schema_version"] == ASSIGNMENT_SCHEMA_VERSION else LIFE_KEYS
	if not _keys(state, expected) \
			or not Presence.valid(state): return false
	if not _int_range(state["schema_version"], SCHEMA_VERSION, INJURY_SCHEMA_VERSION) \
			or not _int_range(state["minute_of_day"], 0, MINUTES_PER_DAY - 1) \
			or not state["residents"] is Array or not _valid_kitchen(state["kitchen"]):
		return false
	var residents: Array = state["residents"]
	var ids := roster_ids(state)
	if residents.size() != ids.size() or ids.is_empty():
		return false
	for index in ids.size():
		if not _valid_resident(residents[index], String(ids[index]), mini(int(state["schema_version"]), EXPANDED_SCHEMA_VERSION)):
			return false
		var row: Dictionary = residents[index]
		var presence := Presence.kind(state, String(row["id"]))
		if presence == "away" and (row["activity"] != "waiting" or not row["route"].is_empty() \
				or not row["movement_edges"].is_empty() or row["activity_progress"] != 0 \
				or row["blocked_reason"] != ""): return false
		if presence == "recovering" and (row["goal_activity"] != "rest" \
				or row["goal_anchor"] != Catalog.profile(String(row["id"]))["home_anchor"]): return false
		if presence in ["unconscious", "injured_returning", "injured_resting"]:
			if row["goal_activity"] != "rest" or row["goal_anchor"] != Catalog.profile(String(row["id"]))["home_anchor"]: return false
			if presence == "unconscious" and (row["activity"] != "waiting" or not row["route"].is_empty() \
					or not row["movement_edges"].is_empty() or row["activity_progress"] != 0 or row["blocked_reason"] != ""): return false
	return true


static func validate_source(life: Variant, geometry: Dictionary) -> bool:
	return validate_compiled_source(life, compile_source(geometry))


static func compile_source(geometry: Dictionary) -> Catalog.SourceContext:
	return Catalog.compile_geometry(geometry)


static func validate_compiled_source(life: Variant, source: Catalog.SourceContext) -> bool:
	if source == null or not source.is_valid() or not is_valid(life):
		return false
	var profiles := Catalog.expanded_profiles() if int(life["schema_version"]) >= EXPANDED_SCHEMA_VERSION else Catalog.profiles()
	for profile_value in profiles:
		var profile: Dictionary = profile_value
		var anchor_ids: Array = []
		for field in ["home_anchor", "work_anchor", "meal_anchor", "rest_anchor", "social_anchor"]:
			anchor_ids.append(profile[field])
		anchor_ids.append_array(profile["patrol_anchors"])
		for schedule_row in profile["schedule"]:
			anchor_ids.append(schedule_row["anchor_id"])
		for anchor_id in anchor_ids:
			var anchor: Dictionary = Catalog.anchor(String(anchor_id))
			if anchor.is_empty() or not source.address_valid(_address(anchor)):
				return false
	var residents: Array = life["residents"]
	var present := _present_resident_refs(life)
	var occupied: Dictionary = {}
	for resident_value in residents:
		var resident: Dictionary = resident_value
		var position := _address(resident)
		var position_key := _address_key(position)
		if not source.address_valid(position): return false
		var is_present := Presence.resident_present(life, String(resident["id"]))
		if is_present:
			if occupied.has(position_key): return false
			occupied[position_key] = true
		var goal: Dictionary = Catalog.anchor(String(resident["goal_anchor"]))
		if goal.is_empty() or not source.address_valid(_address(goal)) \
				or not _authored_goal(Catalog.profile(String(resident["id"])),
					String(resident["goal_activity"]), String(resident["goal_anchor"])):
			return false
		# An away address is retained history, not a body, route or goal lease.
		if not is_present or Presence.kind(life, String(resident["id"])) == "unconscious": continue
		var previous: Dictionary = position
		var seen: Dictionary = {_address_key(previous): true}
		for next_value in resident["route"]:
			var next: Dictionary = next_value
			var key := _address_key(next)
			if seen.has(key) or not source.edge_valid(previous, next):
				return false
			seen[key] = true
			previous = next
		if not (resident["route"] as Array).is_empty() and previous != _address(goal):
			return false
		if (resident["route"] as Array).is_empty() and position != _address(goal) \
				and not String(resident["blocked_reason"]) in ["missing_route", "capacity"]:
			return false
		var edges: Array = resident["movement_edges"]
		for index in edges.size():
			var edge: Dictionary = edges[index]
			if not source.edge_valid(edge["from"], edge["to"]) \
					or edge != source.edge_descriptor(edge["from"], edge["to"]):
				return false
			if index > 0 and edges[index - 1]["to"] != edge["from"]:
				return false
		if not edges.is_empty() and edges.back()["to"] != position:
			return false
		if (position == _address(goal) or not (resident["route"] as Array).is_empty()) \
				and _reservation_count(present, String(resident["id"]), goal) >= int(goal["capacity"]):
			return false
	return true


static func advance_minute(life: Variant, new_day: int, new_minute: int,
		geometry: Dictionary, available_grain: int) -> Dictionary:
	return advance_minute_compiled(life, new_day, new_minute,
		compile_source(geometry), available_grain)


static func advance_minute_compiled(life: Variant, new_day: int, new_minute: int,
		source: Catalog.SourceContext, available_grain: int) -> Dictionary:
	if new_day < 0 or available_grain < 0 or not validate_compiled_source(life, source) \
			or int(life["schema_version"]) >= RESPONSE_SCHEMA_VERSION:
		return _failed("invalid life, source geometry, day or available grain", life)
	if new_minute != (int(life["minute_of_day"]) + 1) % MINUTES_PER_DAY:
		return _failed("minute command must advance exactly one minute", life)
	var out: Dictionary = (life as Dictionary).duplicate(true)
	out["minute_of_day"] = new_minute
	var residents: Array = out["residents"]
	var kitchen: Dictionary = out["kitchen"]
	var events: Array = []
	var grain_consumed := 0
	for resident_value in residents:
		var resident: Dictionary = resident_value
		resident["movement_edges"] = []
		resident["blocked_reason"] = ""
		var profile: Dictionary = Catalog.profile(String(resident["id"]))
		if (resident["route"] as Array).is_empty():
			var desired := _desired_goal(resident, profile, new_minute, kitchen,
				available_grain - grain_consumed)
			_prepare_goal(resident, residents, desired, source)
		if not (resident["route"] as Array).is_empty():
			_move(resident, residents, source)
		elif _address(resident) == _address(Catalog.anchor(String(resident["goal_anchor"]))) \
				and String(resident["blocked_reason"]).is_empty():
			grain_consumed += _perform_activity(resident, kitchen,
				available_grain - grain_consumed, new_day, new_minute, events)
		else:
			resident["activity"] = "waiting"
			resident["activity_progress"] = 0
		_update_needs(resident, new_minute)
	if not is_valid(out) or not validate_compiled_source(out, source):
		return _failed("minute result exceeds a bounded life or source invariant", life)
	return {"ok": true, "life": out, "grain_consumed": grain_consumed,
		"events": events, "diagnostic": ""}


## Life3 preserves ordinary authored goals and routes. The explicit Town4 job
## owner holds assigned actors and chooses physical job edges; there is one pose.
static func validate_response_source(life: Variant, jobs: Variant, geometry: Dictionary) -> bool:
	return validate_response_compiled(life, jobs, compile_source(geometry))


static func validate_response_compiled(life: Variant, jobs: Variant,
		source: Catalog.SourceContext) -> bool:
	return validate_compiled_source(life, source) and int(life["schema_version"]) in [RESPONSE_SCHEMA_VERSION, ASSIGNMENT_SCHEMA_VERSION, INJURY_SCHEMA_VERSION] \
		and ResponseJobs.validate_source(life, jobs, source)


static func advance_response_minute_compiled(life: Variant, jobs: Variant, new_day: int,
		new_minute: int, source: Catalog.SourceContext, available_grain: int,
		player_pose: Dictionary, current_player_pose: Dictionary = {}) -> Dictionary:
	if new_day < 0 or available_grain < 0 or not validate_response_compiled(life, jobs, source) \
			or life["schema_version"] == INJURY_SCHEMA_VERSION \
			or not ResponseJobs.pose_valid(player_pose, source) \
			or (not current_player_pose.is_empty() and not ResponseJobs.pose_valid(current_player_pose, source)) \
			or new_minute != (int(life["minute_of_day"]) + 1) % MINUTES_PER_DAY:
		return _failed("invalid joint response minute or source", life)
	var out: Dictionary = life.duplicate(true)
	var out_jobs: Dictionary = jobs.duplicate(true)
	out["minute_of_day"] = new_minute
	var residents: Array = out["residents"]
	var kitchen: Dictionary = out["kitchen"]
	var occupancy := _present_resident_refs(out)
	if not current_player_pose.is_empty():
		var player_address := ResponseJobs.pose_address(current_player_pose)
		occupancy.append({"id": "player", "site_id": player_address["site_id"],
			"floor_id": player_address["floor_id"], "cell": player_address["cell"],
			"goal_anchor": "", "route": []})
	var held: Array = ResponseJobs.held_actor_ids(out_jobs)
	var events: Array = []
	var grain_consumed := 0
	for row: Dictionary in residents:
		if not Presence.resident_present(out, String(row["id"])): continue
		row["movement_edges"] = []
		if not held.has(row["id"]):
			row["blocked_reason"] = ""
			var profile: Dictionary = Catalog.profile(String(row["id"]))
			if (row["route"] as Array).is_empty():
				var desired := {"activity": "rest", "anchor_id": profile["home_anchor"]} \
					if Presence.kind(out, String(row["id"])) == "recovering" else \
					_desired_goal(row, profile, new_minute, kitchen, available_grain - grain_consumed)
				_prepare_goal(row, occupancy, desired, source)
			if not (row["route"] as Array).is_empty():
				_move(row, occupancy, source)
			elif _address(row) == _address(Catalog.anchor(String(row["goal_anchor"]))) \
					and String(row["blocked_reason"]).is_empty():
				grain_consumed += _perform_activity(row, kitchen, available_grain - grain_consumed,
					new_day, new_minute, events)
			else:
				row["activity"] = "waiting"
				row["activity_progress"] = 0
		_update_needs(row, new_minute)
	var advanced := ResponseJobs.advance_jobs(out, out_jobs, source, new_day, new_minute, player_pose, current_player_pose)
	if not advanced.get("ok", false) or not validate_response_compiled(out, out_jobs, source):
		return _failed("joint response minute violates source or life conservation", life)
	events.append_array(advanced["events"])
	return {"ok": true, "life": out, "response_jobs": out_jobs,
		"grain_consumed": grain_consumed, "events": events, "diagnostic": ""}


static func rebase_response(life: Variant, jobs: Variant, terminal_export: Variant,
		geometry: Dictionary) -> Dictionary:
	var source := compile_source(geometry)
	if not validate_response_compiled(life, jobs, source):
		return {"ok": false, "diagnostic": "response rebase requires valid joint Life3"}
	var rebased := ResponseJobs.rebase(life, jobs, terminal_export, source)
	if not rebased.get("ok", false): return rebased
	if not validate_response_compiled(rebased["life"], rebased["response_jobs"], source):
		return {"ok": false, "diagnostic": "rebased Life3 fails complete source validation"}
	return rebased


static func projection(life: Variant) -> Array:
	if not is_valid(life):
		return []
	var rows: Array = []
	for resident_value in life["residents"]:
		var resident: Dictionary = resident_value
		if not Presence.resident_present(life, String(resident["id"])): continue
		rows.append({"id": resident["id"], "site_id": resident["site_id"],
			"floor_id": resident["floor_id"], "cell": (resident["cell"] as Array).duplicate(),
			"activity": resident["activity"], "goal_activity": resident["goal_activity"],
			"goal_anchor": resident["goal_anchor"], "hunger": resident["hunger"],
			"fatigue": resident["fatigue"], "blocked_reason": resident["blocked_reason"],
			"movement_edges": (resident["movement_edges"] as Array).duplicate(true)})
	return rows


## View-only enrichment. Frozen source-v1/active5 keeps using projection().
static func activity_projection(life: Variant) -> Array:
	var rows := projection(life)
	var by_id: Dictionary = {}
	if is_valid(life):
		for resident: Dictionary in life.get("residents", []): by_id[resident["id"]] = resident
	for row: Dictionary in rows:
		var resident: Dictionary = by_id[row["id"]]
		var activity := String(resident["activity"])
		var goal := Catalog.anchor(String(resident["goal_anchor"]))
		var has_lease := _address(resident) == _address(goal) \
			or not (resident["route"] as Array).is_empty()
		var progress := int(resident["activity_progress"])
		if activity == "cook":
			progress = int(life["kitchen"]["progress"])
		row["activity_progress"] = progress
		row["activity_duration"] = _duration(activity) if activity in GOAL_ACTIVITIES else 0
		row["reserved_anchor"] = goal.duplicate(true) if has_lease else {}
	return rows


## Explicit Life3 -> Life4 adoption. The World owner atomically binds its child.
static func plan_enable_assignment_presence(life: Variant, jobs: Variant, geometry: Dictionary) -> Dictionary:
	var source := compile_source(geometry)
	if not validate_response_compiled(life, jobs, source): return _presence_failed("invalid assignment adoption source")
	var out: Dictionary = life.duplicate(true)
	if out["schema_version"] == RESPONSE_SCHEMA_VERSION:
		out["schema_version"] = ASSIGNMENT_SCHEMA_VERSION
		out["assignments"] = {}
	return _presence_plan(life, jobs, out, [])


static func resident_present(life: Variant, npc_id: String) -> bool:
	return is_valid(life) and Presence.resident_present(life, npc_id)


static func present_residents(life: Variant) -> Array:
	return _present_resident_refs(life).duplicate(true) if is_valid(life) else []


static func resident_available(life: Variant, npc_id: String) -> bool:
	return is_valid(life) and Presence.resident_available(life, npc_id)


static func plan_away(life: Variant, jobs: Variant, npc_id: String,
		assignment_id: String, geometry: Dictionary) -> Dictionary:
	var source := compile_source(geometry)
	if not validate_response_compiled(life, jobs, source) or life["schema_version"] not in [ASSIGNMENT_SCHEMA_VERSION, INJURY_SCHEMA_VERSION] \
			or npc_id != Presence.NPC_ID or not Presence.assignment_id_valid(assignment_id) \
			or not Presence.resident_available(life, npc_id) or ResponseJobs.has_unfinished(jobs):
		return _presence_failed("away requires available actual Lu Qing and no unfinished job")
	var out: Dictionary = life.duplicate(true)
	var row := _resident_ref(out, npc_id)
	_clear_presence_motion(row)
	out["assignments"][npc_id] = {"schema_version": 1, "assignment_id": assignment_id, "presence": "away"}
	if not validate_response_compiled(out, jobs, source): return _presence_failed("away source is invalid")
	return _presence_plan(life, jobs, out, [_presence_event("civil_assignment_away", npc_id, assignment_id, out)])


## The owning World proves actual Town arrival. This pure plan validates that
## explicit pose and chooses a free adjacent source cell; it owns no HP.
static func plan_return(life: Variant, jobs: Variant, npc_id: String, assignment_id: String,
		player_pose: Dictionary, geometry: Dictionary, recovering: bool = false) -> Dictionary:
	var source := compile_source(geometry)
	if not validate_response_compiled(life, jobs, source) \
			or not _assignment_matches(life, npc_id, assignment_id, "away") \
			or not ResponseJobs.pose_valid(player_pose, source): return _presence_failed("return assignment or actual pose differs")
	var player := ResponseJobs.pose_address(player_pose)
	var present := _present_resident_refs(life)
	if _occupants(present, "", player) > 0: return _presence_failed("return player pose overlaps a present resident")
	var chosen: Dictionary = {}
	for direction: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]:
		var next := player.duplicate(true)
		next["cell"] = [int(player["cell"][0]) + int(direction[0]), int(player["cell"][1]) + int(direction[1])]
		if source.edge_valid(player, next) and _occupants(present, npc_id, next) == 0:
			chosen = next
			break
	if chosen.is_empty(): return _presence_failed("no free source-valid adjacent return cell")
	var out: Dictionary = life.duplicate(true)
	var row := _resident_ref(out, npc_id)
	row["site_id"] = chosen["site_id"]
	row["floor_id"] = chosen["floor_id"]
	row["cell"] = chosen["cell"].duplicate()
	_clear_presence_motion(row)
	if recovering:
		out["assignments"][npc_id]["presence"] = "recovering"
	else:
		out["assignments"].erase(npc_id)
	_prepare_presence_routine(row, out, source, recovering)
	if not validate_response_compiled(out, jobs, source): return _presence_failed("returned body or routine is invalid")
	return _presence_plan(life, jobs, out, [_presence_event("civil_assignment_returned", npc_id, assignment_id, out)])


## A ready but injured resident can use another paid rest without relocating.
## World authenticates that resource state and publishes only the final service.
static func plan_begin_recovery(life: Variant, jobs: Variant, npc_id: String,
		assignment_id: String, geometry: Dictionary) -> Dictionary:
	var source := compile_source(geometry)
	if not validate_response_compiled(life, jobs, source) or life["schema_version"] not in [ASSIGNMENT_SCHEMA_VERSION, INJURY_SCHEMA_VERSION] \
			or npc_id != Presence.NPC_ID or not Presence.assignment_id_valid(assignment_id) \
			or not Presence.resident_available(life, npc_id):
		return _presence_failed("recovery requires available actual Lu Qing")
	var out: Dictionary = life.duplicate(true)
	out["assignments"][npc_id] = {"schema_version": 1, "assignment_id": assignment_id, "presence": "recovering"}
	var row := _resident_ref(out, npc_id)
	_clear_presence_motion(row)
	_prepare_presence_routine(row, out, source, true)
	if not validate_response_compiled(out, jobs, source): return _presence_failed("recovery routine is invalid")
	return _presence_plan(life, jobs, out, [_presence_event("civil_assignment_recovery_begun", npc_id, assignment_id, out)])


## Called only in the owner's successful paid-rest transaction. No healing here.
static func plan_release_recovery(life: Variant, jobs: Variant, npc_id: String,
		assignment_id: String, geometry: Dictionary) -> Dictionary:
	var source := compile_source(geometry)
	if not validate_response_compiled(life, jobs, source) \
			or not _assignment_matches(life, npc_id, assignment_id, "recovering"):
		return _presence_failed("recovery assignment differs")
	var out: Dictionary = life.duplicate(true)
	out["assignments"].erase(npc_id)
	var row := _resident_ref(out, npc_id)
	_clear_presence_motion(row)
	_prepare_presence_routine(row, out, source, false)
	if not validate_response_compiled(out, jobs, source): return _presence_failed("released routine is invalid")
	return _presence_plan(life, jobs, out, [_presence_event("civil_assignment_recovery_released", npc_id, assignment_id, out)])


static func _assignment_matches(life: Variant, npc_id: String, assignment_id: String, presence: String) -> bool:
	if not Presence.assignment_id_valid(assignment_id) or npc_id != Presence.NPC_ID: return false
	var assignment := Presence.assignment(life, npc_id)
	return assignment.get("assignment_id") == assignment_id and assignment.get("presence") == presence


static func _resident_ref(life: Dictionary, npc_id: String) -> Dictionary:
	for row: Dictionary in life["residents"]:
		if row["id"] == npc_id: return row
	return {}


static func _present_resident_refs(life: Dictionary) -> Array:
	var out: Array = []
	for row: Dictionary in life["residents"]:
		if Presence.resident_present(life, String(row["id"])): out.append(row)
	return out


static func _clear_presence_motion(row: Dictionary) -> void:
	row["route"] = []
	row["movement_edges"] = []
	row["activity_progress"] = 0
	row["activity"] = "waiting"
	row["blocked_reason"] = ""


static func _prepare_presence_routine(row: Dictionary, life: Dictionary,
		source: Catalog.SourceContext, recovering: bool) -> void:
	var profile := Catalog.profile(String(row["id"]))
	var desired := {"activity": "rest", "anchor_id": profile["home_anchor"]} if recovering else \
		_desired_goal(row, profile, int(life["minute_of_day"]), life["kitchen"], 0)
	_prepare_goal(row, _present_resident_refs(life), desired, source)
	if row["route"].is_empty() and row["blocked_reason"] == "" \
			and _address(row) == _address(Catalog.anchor(String(row["goal_anchor"]))):
		row["activity"] = row["goal_activity"]


static func _presence_plan(before: Dictionary, jobs: Dictionary, out: Dictionary, events: Array) -> Dictionary:
	return {"ok": true, "life": out, "pre_life_hash": Hash.of(before), "pre_jobs_hash": Hash.of(jobs),
		"events": events, "diagnostic": ""}


static func _presence_event(kind: String, npc_id: String, assignment_id: String, life: Dictionary) -> Dictionary:
	return {"kind": kind, "npc_id": npc_id, "assignment_id": assignment_id,
		"minute": life["minute_of_day"], "address": _address(_resident_ref(life, npc_id))}


static func _presence_failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "events": [], "diagnostic": diagnostic}


## Explicit Life4 -> Life5 adoption. Resources remain owned by the World child.
static func plan_enable_resident_recovery(life: Variant, jobs: Variant, geometry: Dictionary) -> Dictionary:
	var source: Catalog.SourceContext = compile_source(geometry)
	if not validate_response_compiled(life, jobs, source) or life["schema_version"] not in [ASSIGNMENT_SCHEMA_VERSION, INJURY_SCHEMA_VERSION]:
		return _presence_failed("resident recovery adoption requires valid Life4/5")
	var out: Dictionary = life.duplicate(true)
	if out["schema_version"] == ASSIGNMENT_SCHEMA_VERSION:
		out["schema_version"] = INJURY_SCHEMA_VERSION
		out["recoveries"] = {}
	return _presence_plan(life, jobs, out, [])


static func validate_injury_source(life: Variant, jobs: Variant, resources: Dictionary,
		geometry: Dictionary) -> bool:
	return validate_injury_compiled(life, jobs, resources, compile_source(geometry))


static func validate_injury_compiled(life: Variant, jobs: Variant, resources: Dictionary,
		source: Catalog.SourceContext) -> bool:
	if not validate_response_compiled(life, jobs, source) or life["schema_version"] != INJURY_SCHEMA_VERSION \
			or not Resources.is_valid(resources) or not Resources.recovery_rows_valid(life["recoveries"], resources): return false
	for id: String in life["recoveries"]:
		var recovery: Dictionary = life["recoveries"][id]
		var row: Dictionary = _resident_ref(life, id)
		if recovery["phase"] == "returning" and recovery["progress_minutes"] != 0: return false
		if recovery["phase"] == "resting":
			if not _injury_home_eligible(row, id): return false
			# Arrival retains its real edge/travel presentation for this minute.
			# It cannot already carry accumulated bed-rest minutes.
			if row["activity"] == "travel" and recovery["progress_minutes"] != 0: return false
	return true


## The caller replay-authenticates terminal resources. This plan binds their
## episode/person set to physical terminal endpoints and returns only a copy.
static func plan_resident_injury_terminal(life: Dictionary, jobs: Dictionary,
		terminal_export: Dictionary, resources_before: Dictionary, resources_after: Dictionary,
		recoveries_after: Dictionary, geometry: Dictionary) -> Dictionary:
	var source: Catalog.SourceContext = compile_source(geometry)
	if not validate_injury_compiled(life, jobs, resources_before, source) \
			or not Resources.is_valid(resources_after) or not Resources.recovery_rows_valid(recoveries_after, resources_after) \
			or not ResponseJobs.local_terminal_export_valid(terminal_export, source):
		return _presence_failed("invalid resident terminal resources or physical source")
	var involved: Dictionary = {}
	for actor: String in terminal_export["actor_poses"]:
		involved[terminal_export["actor_map"][actor]] = true
	for id: String in resources_before["residents"]:
		var before: Dictionary = resources_before["residents"][id]
		var after: Dictionary = resources_after["residents"][id]
		if before != after:
			if not involved.has(id) or after["last_battle_id"] != terminal_export["battle_id"]:
				return _presence_failed("resource transition is not a terminal participant")
			for key: String in ["character_id", "source_profile_hash", "profession_hash", "hp_max", "qi_max"]:
				if before[key] != after[key]: return _presence_failed("terminal resource identity/caps changed")
		elif life["recoveries"].get(id, {}) != recoveries_after.get(id, {}):
			return _presence_failed("unrelated recovery episode changed")
	var rebased: Dictionary = rebase_local(life, jobs, terminal_export, geometry)
	if not rebased.get("ok", false): return rebased
	var installed: Dictionary = plan_resident_recovery_on_rebased(rebased["life"], rebased["response_jobs"],
		terminal_export, resources_after, recoveries_after, geometry)
	if not installed.get("ok", false): return installed
	installed["pre_life_hash"] = Hash.of(life)
	installed["pre_jobs_hash"] = Hash.of(jobs)
	installed["pre_resources_hash"] = Hash.of(resources_before)
	return installed


## Response/pursuit callers have already installed their physical terminal DTO.
## This independently checks those exact bodies; it cannot move any endpoint.
static func plan_resident_recovery_on_rebased(life: Dictionary, jobs: Dictionary,
		terminal_export: Dictionary, resources_after: Dictionary, recoveries_after: Dictionary,
		geometry: Dictionary) -> Dictionary:
	var source: Catalog.SourceContext = compile_source(geometry)
	if not validate_response_compiled(life, jobs, source) or life["schema_version"] != INJURY_SCHEMA_VERSION \
			or not ResponseJobs.local_terminal_export_valid(terminal_export, source) \
			or not Resources.is_valid(resources_after) or not Resources.recovery_rows_valid(recoveries_after, resources_after):
		return _presence_failed("invalid post-rebase recovery source")
	var involved: Dictionary = {}
	var player: Dictionary = ResponseJobs.pose_address(terminal_export["player_pose"])
	for actor: String in terminal_export["actor_poses"]:
		var id: String = terminal_export["actor_map"][actor]
		if not Presence.resident_present(life, id) \
				or _address(_resident_ref(life, id)) != terminal_export["actor_poses"][actor]:
			return _presence_failed("post-rebase terminal body differs")
		involved[id] = true
	for row: Dictionary in _present_resident_refs(life):
		if _address(row) == player: return _presence_failed("post-rebase player overlaps a resident")
	for id: String in resources_after["residents"]:
		if not involved.has(id) and life["recoveries"].get(id, {}) != recoveries_after.get(id, {}):
			return _presence_failed("post-rebase changed an unrelated recovery")
		if involved.has(id) and resources_after["residents"][id]["last_battle_id"] != terminal_export["battle_id"]:
			return _presence_failed("post-rebase resource episode differs")
	var out: Dictionary = life.duplicate(true)
	out["recoveries"] = recoveries_after.duplicate(true)
	for id: String in involved:
		if not resources_after["residents"].has(id): continue
		var row: Dictionary = _resident_ref(out, id)
		_clear_presence_motion(row)
		if out["recoveries"].has(id):
			_prepare_injury_home(row, out, source, out["recoveries"][id]["phase"] == "unconscious")
		else:
			_prepare_presence_routine(row, out, source, false)
	if not validate_injury_compiled(out, jobs, resources_after, source):
		return _presence_failed("post-rebase injury continuation is not source-valid")
	var planned: Dictionary = _presence_plan(life, jobs, out, [])
	planned["response_jobs"] = jobs.duplicate(true)
	planned["player_local_pose"] = terminal_export["player_pose"].duplicate(true)
	return planned


## This is the only Life5 minute entry: World composes its returned resources,
## body/needs/kitchen and job changes in one canonical transaction.
static func advance_injury_minute_compiled(life: Variant, jobs: Variant, resources: Dictionary,
		new_day: int, new_minute: int, source: Catalog.SourceContext, available_grain: int,
		player_pose: Dictionary, current_player_pose: Dictionary = {}) -> Dictionary:
	if new_day < 0 or available_grain < 0 or not validate_injury_compiled(life, jobs, resources, source) \
			or not ResponseJobs.pose_valid(player_pose, source) \
			or (not current_player_pose.is_empty() and not ResponseJobs.pose_valid(current_player_pose, source)) \
			or new_minute != (int(life["minute_of_day"]) + 1) % MINUTES_PER_DAY:
		return _injury_failed("invalid resource-aware joint minute", life, jobs, resources)
	var out: Dictionary = life.duplicate(true)
	var out_jobs: Dictionary = jobs.duplicate(true)
	out["minute_of_day"] = new_minute
	var residents: Array = out["residents"]
	var kitchen: Dictionary = out["kitchen"]
	var occupancy: Array = _present_resident_refs(out)
	if not current_player_pose.is_empty():
		var player_address: Dictionary = ResponseJobs.pose_address(current_player_pose)
		occupancy.append({"id": "player", "site_id": player_address["site_id"],
			"floor_id": player_address["floor_id"], "cell": player_address["cell"], "goal_anchor": "", "route": []})
	var held: Array = ResponseJobs.held_actor_ids(out_jobs)
	var events: Array = []
	var consumed: int = 0
	for row: Dictionary in residents:
		var id: String = row["id"]
		if not Presence.resident_present(out, id): continue
		row["movement_edges"] = []
		if out["recoveries"].has(id):
			if out["recoveries"][id]["phase"] == "unconscious":
				_clear_presence_motion(row)
			else:
				row["blocked_reason"] = ""
				if row["route"].is_empty(): _prepare_injury_home(row, out, source, false, occupancy)
				if not row["route"].is_empty(): _move(row, occupancy, source)
				if _address(row) == _home_address(id):
					if row["movement_edges"].is_empty(): row["activity"] = "rest"
					row["activity_progress"] = 0
		elif not held.has(id):
			row["blocked_reason"] = ""
			var profile: Dictionary = Catalog.profile(id)
			if row["route"].is_empty():
				var desired: Dictionary = {"activity": "rest", "anchor_id": profile["home_anchor"]} \
					if Presence.kind(out, id) == "recovering" else \
					_desired_goal(row, profile, new_minute, kitchen, available_grain - consumed)
				_prepare_goal(row, occupancy, desired, source)
			if not row["route"].is_empty(): _move(row, occupancy, source)
			elif _address(row) == _address(Catalog.anchor(String(row["goal_anchor"]))) and String(row["blocked_reason"]).is_empty():
				consumed += _perform_activity(row, kitchen, available_grain - consumed, new_day, new_minute, events)
			else:
				row["activity"] = "waiting"
				row["activity_progress"] = 0
		_update_needs(row, new_minute)
	var advanced: Dictionary = ResponseJobs.advance_jobs(out, out_jobs, source, new_day, new_minute, player_pose, current_player_pose)
	if not advanced.get("ok", false): return _injury_failed("injury job progression failed", life, jobs, resources)
	events.append_array(advanced["events"])
	var at_home: Array = []
	for id: String in out["recoveries"]:
		var row: Dictionary = _resident_ref(out, id)
		if _injury_home_eligible(row, id): at_home.append(id)
	var recovery: Dictionary = Resources.advance_minute(resources, out["recoveries"], at_home)
	if not recovery.get("ok", false): return _injury_failed("resident recovery counter failed", life, jobs, resources)
	out["recoveries"] = recovery["recoveries"]
	# Wake plans a legal continuation but consumes no edge in this minute.
	for id: String in recovery["awakened_ids"]:
		_prepare_injury_home(_resident_ref(out, id), out, source, false, occupancy)
	for id: String in recovery["released_ids"]:
		var row: Dictionary = _resident_ref(out, id)
		_clear_presence_motion(row)
		_prepare_presence_routine(row, out, source, false)
	events.append_array(recovery["events"])
	if not validate_injury_compiled(out, out_jobs, recovery["resources"], source):
		return _injury_failed("injury minute violates source/body/recovery conservation", life, jobs, resources)
	return {"ok": true, "life": out, "response_jobs": out_jobs,
		"resident_resources": recovery["resources"], "grain_consumed": consumed, "events": events, "diagnostic": ""}


static func _injury_home_eligible(row: Dictionary, npc_id: String) -> bool:
	if _address(row) != _home_address(npc_id) or not row["route"].is_empty(): return false
	return row["activity"] in ["rest", "sleep"] or (row["activity"] == "travel" \
		and not row["movement_edges"].is_empty() and row["activity_progress"] == 0)


static func _home_address(npc_id: String) -> Dictionary:
	return _address(Catalog.anchor(String(Catalog.profile(npc_id)["home_anchor"])))


static func _prepare_injury_home(row: Dictionary, life: Dictionary, source: Catalog.SourceContext,
		unconscious: bool, occupancy: Array = []) -> void:
	var profile: Dictionary = Catalog.profile(String(row["id"]))
	row["goal_activity"] = "rest"
	row["goal_anchor"] = profile["home_anchor"]
	if unconscious:
		_clear_presence_motion(row)
		return
	_prepare_goal(row, _present_resident_refs(life) if occupancy.is_empty() else occupancy,
		{"activity": "rest", "anchor_id": profile["home_anchor"]}, source)
	if _address(row) == _home_address(String(row["id"])):
		row["activity"] = "rest"
		row["activity_progress"] = 0


static func _injury_failed(message: String, life: Variant, jobs: Variant, resources: Dictionary) -> Dictionary:
	var failed: Dictionary = _failed(message, life)
	failed["response_jobs"] = jobs.duplicate(true) if jobs is Dictionary else {}
	failed["resident_resources"] = resources.duplicate(true)
	return failed


static func _desired_goal(resident: Dictionary, profile: Dictionary, minute: int,
		kitchen: Dictionary, available_grain: int) -> Dictionary:
	var resting := String(resident["goal_activity"]) in ["rest", "sleep"] \
		and String(resident["activity"]) in ["rest", "sleep"]
	if int(resident["fatigue"]) >= FATIGUE_SEEK \
			or (resting and int(resident["fatigue"]) > FATIGUE_RESTED):
		return {"activity": "sleep" if minute < 360 or minute >= 1320 else "rest",
			"anchor_id": profile["rest_anchor"]}
	var eating := String(resident["goal_activity"]) == "eat" \
		and int(resident["hunger"]) > HUNGER_SATISFIED
	if int(resident["hunger"]) >= HUNGER_SEEK or eating:
		var recipe: Dictionary = Catalog.recipe()
		if String(resident["id"]) == String(recipe["worker_id"]) \
				and int(kitchen["servings"]) == 0 \
				and (int(kitchen["escrow_grain"]) > 0 or available_grain > 0):
			return {"activity": "cook", "anchor_id": recipe["anchor_id"]}
		return {"activity": "eat", "anchor_id": profile["meal_anchor"]}
	for row_value in profile["schedule"]:
		var row: Dictionary = row_value
		if minute < int(row["start"]) or minute >= int(row["end"]):
			continue
		var activity := String(row["activity"])
		var anchor_id := String(row["anchor_id"])
		if activity == "eat" and int(resident["hunger"]) <= HUNGER_SATISFIED:
			return {"activity": "social", "anchor_id": profile["social_anchor"]}
		if activity == "patrol" and String(resident["goal_activity"]) == "patrol":
			var patrol: Array = profile["patrol_anchors"]
			if patrol.has(String(resident["goal_anchor"])):
				anchor_id = String(resident["goal_anchor"])
			if not patrol.is_empty() and String(resident["activity"]) == "patrol" \
					and int(resident["activity_progress"]) == 0:
				var index := patrol.find(String(resident["goal_anchor"]))
				anchor_id = String(patrol[(index + 1) % patrol.size()])
		return {"activity": activity, "anchor_id": anchor_id}
	return {"activity": "rest", "anchor_id": profile["home_anchor"]}


static func _prepare_goal(resident: Dictionary, residents: Array, desired: Dictionary,
		source: Catalog.SourceContext) -> void:
	var changed := String(resident["goal_anchor"]) != String(desired["anchor_id"]) \
		or String(resident["goal_activity"]) != String(desired["activity"])
	resident["goal_anchor"] = String(desired["anchor_id"])
	resident["goal_activity"] = String(desired["activity"])
	if changed:
		resident["activity_progress"] = 0
	var goal: Dictionary = Catalog.anchor(String(resident["goal_anchor"]))
	# Starting a new route still requires actual room at the target. A passing
	# resident elsewhere on an already committed route is not a second goal lease.
	if _reservation_count(residents, String(resident["id"]), goal) >= int(goal["capacity"]) \
			or _occupants(residents, String(resident["id"]), _address(goal)) >= int(goal["capacity"]):
		resident["activity"] = "waiting"
		resident["blocked_reason"] = "capacity"
		return
	if _address(resident) == _address(goal):
		return
	var route: Array = source.route(_address(resident), _address(goal))
	if route.is_empty():
		resident["activity"] = "waiting"
		resident["blocked_reason"] = "missing_route"
		return
	resident["route"] = route.duplicate(true)
	resident["activity"] = "travel"
	resident["activity_progress"] = 0


static func _move(resident: Dictionary, residents: Array, source: Catalog.SourceContext) -> void:
	var route: Array = resident["route"]
	var edges: Array = []
	var goal: Dictionary = Catalog.anchor(String(resident["goal_anchor"]))
	for _step in CELLS_PER_MINUTE:
		if route.is_empty():
			break
		var previous := _address(resident)
		var next: Dictionary = route.front()
		if not source.edge_valid(previous, next):
			# Source validation normally refuses this before any minute can execute.
			resident["blocked_reason"] = "missing_route"
			break
		var capacity := int(goal["capacity"]) if next == _address(goal) else 1
		if _occupants(residents, String(resident["id"]), next) >= capacity:
			# Only a true opposing pair may yield. A queue must not wander out
			# of its lane, and a resident that already moved stops this minute.
			if edges.is_empty() and _yield_head_on(resident, residents, next, source):
				return
			resident["blocked_reason"] = "occupied_route"
			break
		edges.append(source.edge_descriptor(previous, next).duplicate(true))
		resident["site_id"] = next["site_id"]
		resident["floor_id"] = next["floor_id"]
		resident["cell"] = (next["cell"] as Array).duplicate()
		route.pop_front()
	resident["movement_edges"] = edges
	resident["activity"] = "travel" if not edges.is_empty() else "waiting"
	resident["activity_progress"] = 0


## One source-real side step breaks a mutual occupied-route pair. No swap,
## teleport, hidden timer or new resident field is introduced. The contender's
## next two cells stay clear so it can use the vacated cell before we return.
static func _yield_head_on(resident: Dictionary, residents: Array, occupied: Dictionary,
		source: Catalog.SourceContext) -> bool:
	var previous := _address(resident)
	var contender: Dictionary = {}
	for other: Dictionary in residents:
		if other["id"] != resident["id"] and _address(other) == occupied:
			contender = other
			break
	if contender.is_empty() or (contender["route"] as Array).is_empty() \
			or contender["route"][0] != previous:
		return false
	var dx := int(occupied["cell"][0]) - int(previous["cell"][0])
	var dy := int(occupied["cell"][1]) - int(previous["cell"][1])
	# A same-cell staircase has no perpendicular passage in this bounded rule.
	if absi(dx) + absi(dy) != 1:
		return false
	var offsets: Array = [[-1, 0], [1, 0]] if dy != 0 else [[0, -1], [0, 1]]
	var goal := _address(Catalog.anchor(String(resident["goal_anchor"])))
	for offset: Array in offsets:
		var pocket := previous.duplicate(true)
		pocket["cell"] = [int(previous["cell"][0]) + int(offset[0]),
			int(previous["cell"][1]) + int(offset[1])]
		if not source.edge_valid(previous, pocket) \
				or _occupants(residents, String(resident["id"]), pocket) > 0:
			continue
		var blocks_contender := false
		for index in mini(CELLS_PER_MINUTE, (contender["route"] as Array).size()):
			if contender["route"][index] == pocket:
				blocks_contender = true
		if blocks_contender:
			continue
		var rebuilt: Array = source.route(pocket, goal)
		if rebuilt.is_empty() and pocket != goal:
			continue
		if not rebuilt.is_empty() \
				and _occupants(residents, String(resident["id"]), rebuilt[0]) > 0:
			continue
		resident["cell"] = (pocket["cell"] as Array).duplicate()
		resident["route"] = rebuilt.duplicate(true)
		resident["movement_edges"] = [source.edge_descriptor(previous, pocket)]
		resident["activity"] = "travel"
		resident["activity_progress"] = 0
		resident["blocked_reason"] = ""
		return true
	return false


static func _perform_activity(resident: Dictionary, kitchen: Dictionary,
		available_grain: int, day: int, minute: int, events: Array) -> int:
	var activity := String(resident["goal_activity"])
	resident["activity"] = activity
	if activity == "cook":
		return _cook(resident, kitchen, available_grain, day, minute, events)
	if activity == "eat" and int(kitchen["servings"]) <= 0:
		resident["activity"] = "waiting"
		resident["activity_progress"] = 0
		resident["blocked_reason"] = "no_food"
		return 0
	var progress := int(resident["activity_progress"]) + 1
	var duration := _duration(activity)
	if progress >= duration:
		progress = 0
		if activity == "eat":
			kitchen["servings"] = int(kitchen["servings"]) - 1
			kitchen["eaten"] = int(kitchen["eaten"]) + 1
			resident["hunger"] = maxi(0, int(resident["hunger"]) - MEAL_RELIEF)
			events.append(_event("meal_eaten", resident, day, minute))
		elif activity in ["work", "patrol", "social"]:
			events.append(_event("activity_completed", resident, day, minute))
	resident["activity_progress"] = progress
	return 0


static func _cook(resident: Dictionary, kitchen: Dictionary, available_grain: int,
		day: int, minute: int, events: Array) -> int:
	var recipe: Dictionary = Catalog.recipe()
	resident["activity_progress"] = 0
	if String(resident["id"]) != String(recipe["worker_id"]) \
			or String(resident["goal_anchor"]) != String(recipe["anchor_id"]):
		resident["activity"] = "waiting"
		resident["blocked_reason"] = "no_grain"
		return 0
	var consumed := 0
	if int(kitchen["escrow_grain"]) == 0:
		if int(kitchen["servings"]) + 2 > int(recipe["capacity"]):
			resident["activity"] = "waiting"
			resident["blocked_reason"] = "pantry_full"
			return 0
		if available_grain < 1:
			resident["activity"] = "waiting"
			resident["blocked_reason"] = "no_grain"
			return 0
		kitchen["escrow_grain"] = 1
		kitchen["grain_spent"] = int(kitchen["grain_spent"]) + 1
		consumed = 1
		events.append(_event("grain_reserved", resident, day, minute))
	kitchen["progress"] = int(kitchen["progress"]) + 1
	if int(kitchen["progress"]) >= int(recipe["duration"]):
		kitchen["escrow_grain"] = 0
		kitchen["progress"] = 0
		kitchen["servings"] = int(kitchen["servings"]) + 2
		kitchen["produced"] = int(kitchen["produced"]) + 2
		var completed := _event("recipe_completed", resident, day, minute)
		completed["recipe_id"] = recipe["id"]
		completed["servings"] = 2
		events.append(completed)
	return consumed


static func _update_needs(resident: Dictionary, minute: int) -> void:
	if minute % HUNGER_INTERVAL_MINUTES == 0:
		resident["hunger"] = mini(NEED_CAP, int(resident["hunger"]) + 1)
	var activity := String(resident["activity"])
	if activity == "sleep":
		resident["fatigue"] = maxi(0, int(resident["fatigue"]) - 3)
	elif activity == "rest":
		resident["fatigue"] = maxi(0, int(resident["fatigue"]) - 2)
	elif minute % FATIGUE_INTERVAL_MINUTES == 0:
		resident["fatigue"] = mini(NEED_CAP, int(resident["fatigue"]) + 1)


static func _reservation_count(residents: Array, actor_id: String, anchor: Dictionary) -> int:
	var count := 0
	var target := _address(anchor)
	for value in residents:
		var other: Dictionary = value
		if String(other["id"]) == actor_id:
			continue
		# Only the actor's own committed goal or activity owns its future lease.
		# Physical transit occupancy is enforced separately by source validation
		# and _move; it cannot invalidate another actor's still-distant home route.
		if String(other["goal_anchor"]) == String(anchor["id"]) \
				and (_address(other) == target or not (other["route"] as Array).is_empty()):
			count += 1
	return count


static func _occupants(residents: Array, actor_id: String, address: Dictionary) -> int:
	var count := 0
	for value in residents:
		var other: Dictionary = value
		if String(other["id"]) != actor_id and _address(other) == address:
			count += 1
	return count


static func _valid_resident(value: Variant, expected_id: String, schema_version: int) -> bool:
	if not _keys(value, RESIDENT_KEYS):
		return false
	var resident: Dictionary = value
	if typeof(resident["id"]) != TYPE_STRING or resident["id"] != expected_id \
			or not _valid_address(_address(resident)):
		return false
	for field in ["activity", "goal_activity", "goal_anchor", "blocked_reason"]:
		if typeof(resident[field]) != TYPE_STRING:
			return false
	var activity := String(resident["activity"])
	var goal_activity := String(resident["goal_activity"])
	if not GOAL_ACTIVITIES.has(goal_activity) \
			or not [goal_activity, "travel", "waiting"].has(activity) \
			or not BLOCK_REASONS.has(resident["blocked_reason"]) \
			or Catalog.anchor_for_schema(String(resident["goal_anchor"]), schema_version).is_empty() \
			or not _int_range(resident["activity_progress"], 0, _duration(goal_activity) - 1) \
			or not _int_range(resident["hunger"], 0, NEED_CAP) \
			or not _int_range(resident["fatigue"], 0, NEED_CAP):
		return false
	if activity in ["travel", "waiting"] and int(resident["activity_progress"]) != 0:
		return false
	if not resident["route"] is Array or (resident["route"] as Array).size() > MAX_ROUTE_CELLS \
			or not resident["movement_edges"] is Array \
			or (resident["movement_edges"] as Array).size() > CELLS_PER_MINUTE:
		return false
	for address in resident["route"]:
		if not _valid_address(address):
			return false
	if not (resident["route"] as Array).is_empty() and not activity in ["travel", "waiting"]:
		return false
	for edge_value in resident["movement_edges"]:
		if not _keys(edge_value, EDGE_KEYS):
			return false
		var edge: Dictionary = edge_value
		if not _valid_address(edge["from"]) or not _valid_address(edge["to"]) \
				or typeof(edge["kind"]) != TYPE_STRING or not ["cardinal", "door", "stairs"].has(edge["kind"]) \
				or typeof(edge["link_id"]) != TYPE_STRING:
			return false
		if (edge["kind"] == "cardinal") != String(edge["link_id"]).is_empty():
			return false
	return (resident["movement_edges"] as Array).is_empty() or activity == "travel"


static func _valid_kitchen(value: Variant) -> bool:
	if not _keys(value, KITCHEN_KEYS):
		return false
	var kitchen: Dictionary = value
	for field in KITCHEN_KEYS:
		if not _int_range(kitchen[field], 0, MAX_COUNTER):
			return false
	var recipe: Dictionary = Catalog.recipe()
	var escrow := int(kitchen["escrow_grain"])
	return escrow <= 1 and int(kitchen["progress"]) < int(recipe["duration"]) \
		and (escrow == 1 or int(kitchen["progress"]) == 0) \
		and int(kitchen["servings"]) + 2 * escrow <= int(recipe["capacity"]) \
		and int(kitchen["grain_spent"]) * 2 == int(kitchen["produced"]) + escrow * 2 \
		and int(kitchen["produced"]) == int(kitchen["servings"]) + int(kitchen["eaten"])


static func _valid_address(value: Variant) -> bool:
	if not _keys(value, ADDRESS_KEYS):
		return false
	var address: Dictionary = value
	return typeof(address["site_id"]) == TYPE_STRING and not String(address["site_id"]).is_empty() \
		and typeof(address["floor_id"]) == TYPE_STRING and not String(address["floor_id"]).is_empty() \
		and address["cell"] is Array and (address["cell"] as Array).size() == 2 \
		and _int_range(address["cell"][0], 0, 4096) and _int_range(address["cell"][1], 0, 4096)


static func _keys(value: Variant, keys: Array) -> bool:
	if not value is Dictionary or (value as Dictionary).size() != keys.size():
		return false
	for key in value:
		if typeof(key) != TYPE_STRING or not keys.has(key):
			return false
	return true


static func _int_range(value: Variant, lower: int, upper: int) -> bool:
	return typeof(value) == TYPE_INT and int(value) >= lower and int(value) <= upper


static func _address(value: Dictionary) -> Dictionary:
	var cell: Variant = value["cell"]
	return {"site_id": value["site_id"], "floor_id": value["floor_id"],
		"cell": (cell as Array).duplicate() if cell is Array else cell}


static func _authored_goal(profile: Dictionary, activity: String, anchor_id: String) -> bool:
	if activity in ["rest", "sleep"]:
		return anchor_id in [profile["home_anchor"], profile["rest_anchor"]]
	if activity == "eat":
		return anchor_id == profile["meal_anchor"]
	if activity == "social":
		return anchor_id == profile["social_anchor"]
	if activity == "patrol" and (profile["patrol_anchors"] as Array).has(anchor_id):
		return true
	for value in profile["schedule"]:
		var row: Dictionary = value
		if row["activity"] == activity and row["anchor_id"] == anchor_id:
			return true
	return false


static func _address_key(value: Dictionary) -> String:
	return "%s|%s|%d,%d" % [value["site_id"], value["floor_id"], value["cell"][0], value["cell"][1]]


static func _duration(activity: String) -> int:
	return Catalog.activity_duration(activity)


static func _event(kind: String, resident: Dictionary, day: int, minute: int) -> Dictionary:
	return {"kind": kind, "npc_id": resident["id"], "activity": resident["goal_activity"],
		"day": day, "minute": minute}


static func _failed(diagnostic: String, life: Variant) -> Dictionary:
	return {"ok": false, "life": (life as Dictionary).duplicate(true) if life is Dictionary else {},
		"grain_consumed": 0, "events": [], "diagnostic": diagnostic}


## Actual local V5 terminal poses. World commits this and exact resources together.
static func rebase_local(life: Dictionary, jobs: Dictionary, terminal_export: Dictionary,
		geometry: Dictionary) -> Dictionary:
	var source := compile_source(geometry)
	if not validate_compiled_source(life, source): return {"ok": false, "diagnostic": "invalid local terminal life source"}
	var planned := ResponseJobs.rebase_local(life, jobs, terminal_export, source)
	if not planned.get("ok", false) or not validate_compiled_source(planned.get("life"), source):
		return {"ok": false, "diagnostic": String(planned.get("diagnostic", "invalid local terminal continuation"))}
	planned["pre_life_hash"] = Hash.of(life)
	planned["pre_jobs_hash"] = Hash.of(jobs)
	return planned
