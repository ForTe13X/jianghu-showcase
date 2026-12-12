class_name QingheCivilResponseJobs
extends RefCounted
## Town4 owns unfinished work. Life3 remains the only settled pose/route owner.
## These pure helpers authorize geometry and progress, not attack/replay facts.

const Catalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Motion = preload("res://labs/skeleton_lab/life/qinghe_civil_pursuit_motion.gd")
const Hash = preload("res://core/state_hash.gd")
const Presence = preload("res://labs/skeleton_lab/life/qinghe_resident_presence.gd")
const PURSUIT_POLICY_ID := "qinghe_physical_pursuit_v1"
const PURSUIT_EXTRA_KEYS := ["last_sighting", "contact", "last_interception_battle_id", "resolution"]
const PURSUIT_PHASES := ["messenger", "reporting", "approaching", "arrived", "contact_ready", "completed"]
const CONTACT_KEYS := ["schema_version", "day", "minute", "officer_address", "player_pose"]
const PURSUIT_TERMINAL_KEYS := ["schema_version", "battle_id", "setup_hash", "origin_job_id", "origin_job_hash",
	"actor_map", "actor_poses", "player_pose", "disposition", "last_known_player", "last_sighting_tick"]
const SCHEMA_VERSION := 1
const MAX_JOBS := 16
const POLICY_ID := "qinghe_physical_messenger_response_v1"
const PHASES := ["messenger", "reporting", "approaching", "arrived", "completed"]
const JOB_KEYS := ["schema_version", "job_id", "battle_id", "crime_id", "setup_hash",
	"source_origin_world_revision_hash", "policy_id", "resident_id", "reporter_id", "officer_id",
	"phase", "report_progress_ticks", "report_ticks_required", "report_tick",
	"officer_engage_tick", "officer_capture_tick", "last_known_player", "report_delivery",
	"officer_self_defense", "officer_self_defense_tick"]
const POSE_KEYS := ["schema_version", "screen", "tile_id", "site_id", "floor_id",
	"player_position_milli", "transition", "facing_row"]
const ADDRESS_KEYS := ["site_id", "floor_id", "cell"]
const ROLE_KEYS := ["resident", "reporter", "officer"]
const PROGRESS_KEYS := ["phase", "report_progress_ticks", "report_ticks_required", "report_tick",
	"officer_engage_tick", "officer_capture_tick", "last_known_player", "close_reason",
	"officer_self_defense", "officer_self_defense_tick"]
const TERMINAL_KEYS := ["schema_version", "battle_id", "setup_hash", "source_origin_world_revision_hash",
	"crime_id", "participant_map", "progress", "actor_poses", "player_pose", "disposition"]
const TICKS_PER_MINUTE := 60


static func pose_valid(pose: Variant, source: Catalog.SourceContext = null) -> bool:
	if not _keys(pose, POSE_KEYS) or pose["schema_version"] != 1 \
			or typeof(pose["schema_version"]) != TYPE_INT or pose["tile_id"] != "tile.qinghe.town" \
			or pose["screen"] != "town" or not _integer(pose["facing_row"], 0, 3) \
			or pose["transition"] not in ["none", "door_in", "door_out", "stairs_up", "stairs_down"] \
			or not pose["player_position_milli"] is Array or pose["player_position_milli"].size() != 2:
		return false
	for value: Variant in pose["player_position_milli"]:
		if not _integer(value, 0, 65535999): return false
	var address := pose_address(pose)
	return address_valid(address) and (source == null or source.address_valid(address))


static func pose_address(pose: Dictionary) -> Dictionary:
	return {"site_id": pose.get("site_id", ""), "floor_id": pose.get("floor_id", ""),
		"cell": [int(pose["player_position_milli"][0]) / 16000,
			int(pose["player_position_milli"][1]) / 16000]}


static func address_valid(value: Variant) -> bool:
	return _keys(value, ADDRESS_KEYS) and typeof(value["site_id"]) == TYPE_STRING \
		and not String(value["site_id"]).is_empty() and typeof(value["floor_id"]) == TYPE_STRING \
		and not String(value["floor_id"]).is_empty() and value["cell"] is Array \
		and value["cell"].size() == 2 and _integer(value["cell"][0], 0, 4095) \
		and _integer(value["cell"][1], 0, 4095)


static func is_valid(jobs: Variant) -> bool:
	if not jobs is Dictionary or jobs.size() > MAX_JOBS:
		return false
	var assigned := {}
	for id: Variant in jobs:
		var job: Variant = jobs[id]
		if typeof(id) != TYPE_STRING or not job is Dictionary:
			return false
		var version: Variant = job.get("schema_version")
		var keys: Array = JOB_KEYS + PURSUIT_EXTRA_KEYS if version == 2 else JOB_KEYS
		if not _keys(job, keys) or job["job_id"] != id or not String(id).begins_with("response.") \
				or not _integer(version, 1, 2) \
				or (version == 1 and (job["policy_id"] != POLICY_ID or job["phase"] not in PHASES)) \
				or (version == 2 and (job["policy_id"] != PURSUIT_POLICY_ID or job["phase"] not in PURSUIT_PHASES)):
			return false
		if version == 2 and not _pursuit_fields_valid(job):
			return false
		for key: String in ["battle_id", "crime_id", "resident_id", "reporter_id", "officer_id"]:
			if typeof(job[key]) != TYPE_STRING or String(job[key]).is_empty(): return false
		if not String(job["battle_id"]).begins_with("rt.battle.") \
				or not _crime_id(job["crime_id"]) or not _hash(job["setup_hash"]) \
				or not _hash(job["source_origin_world_revision_hash"]): return false
		var ids := [job["resident_id"], job["reporter_id"], job["officer_id"]]
		if ids[0] == ids[1] or ids[0] == ids[2] or ids[1] == ids[2]: return false
		for actor_id: String in ids:
			if actor_id not in Catalog.EXPANDED_NPC_IDS: return false
		if job["phase"] != "completed":
			for key: String in ["reporter_id", "officer_id"]:
				if assigned.has(job[key]): return false
				assigned[job[key]] = id
		if not _integer(job["report_ticks_required"], 1, 60000) \
				or not _integer(job["report_progress_ticks"], 0, int(job["report_ticks_required"])):
			return false
		for key: String in ["report_tick", "officer_engage_tick", "officer_capture_tick"]:
			if not _integer(job[key], -1, 1000000000): return false
		if typeof(job["officer_self_defense"]) != TYPE_BOOL \
				or not _integer(job["officer_self_defense_tick"], -1, 1000000000) \
				or job["officer_self_defense"] != (job["officer_self_defense_tick"] >= 0): return false
		if not address_valid(job["last_known_player"]): return false
		if job["phase"] in ["messenger", "reporting"] and int(job["report_tick"]) >= 0: return false
		var delivery: Variant = job["report_delivery"]
		if not delivery is Dictionary: return false
		if job["phase"] in ["messenger", "reporting"] and not delivery.is_empty(): return false
		if job["phase"] in ["approaching", "arrived", "contact_ready", "completed"]:
			if _keys(delivery, ["kind", "tick"]):
				if not _integer(delivery["tick"], 0, 1000000000): return false
				if delivery["kind"] == "battle_tick":
					if delivery["tick"] != job["report_tick"] or job["report_progress_ticks"] != job["report_ticks_required"]: return false
				elif delivery["kind"] == "self_defense":
					if not job["officer_self_defense"] or delivery["tick"] != job["officer_self_defense_tick"] \
							or job["report_tick"] >= 0: return false
				else: return false
			elif _keys(delivery, ["kind", "day", "minute"]):
				if delivery["kind"] != "civil_time" or not _integer(delivery["day"], 0, 9223372036854775807) \
						or not _integer(delivery["minute"], 0, 1439) \
						or job["report_progress_ticks"] != job["report_ticks_required"]: return false
			else: return false
	return true


static func validate_source(life: Dictionary, jobs: Variant, source: Catalog.SourceContext) -> bool:
	if source == null or not is_valid(jobs) or not Presence.valid(life): return false
	var rows := _rows(life)
	for job: Dictionary in jobs.values():
		for key: String in ["resident_id", "reporter_id", "officer_id"]:
			if not rows.has(job[key]): return false
		if job["phase"] != "completed":
			if not Presence.resident_available(life, String(job["reporter_id"])) \
					and not _injury_held(life, String(job["reporter_id"])): return false
			if not Presence.resident_available(life, String(job["officer_id"])) \
					and Presence.kind(life, String(job["officer_id"])) != "recovering" \
					and not _injury_held(life, String(job["officer_id"])): return false
		if not source.address_valid(job["last_known_player"]): return false
		for id: String in [job["reporter_id"], job["officer_id"]]:
			if not source.address_valid(_address(rows[id])): return false
		if job["schema_version"] == 2:
			var sight: Dictionary = job["last_sighting"]
			if not sight.is_empty():
				if not source.address_valid(sight["player_address"]): return false
				if sight["kind"] == "civil_time" and not source.address_valid(sight["officer_address"]): return false
			if job["phase"] == "contact_ready":
				if not pose_valid(job["contact"]["player_pose"], source) \
						or job["contact"]["officer_address"] != _address(rows[job["officer_id"]]): return false
	return true


static func held_actor_ids(jobs: Dictionary) -> Array:
	var out: Array = []
	for job: Dictionary in jobs.values():
		if job["phase"] in ["messenger", "reporting"]: out.append(job["reporter_id"])
		if job["phase"] != "completed": out.append(job["officer_id"])
	return out


static func has_unfinished(jobs: Dictionary) -> bool:
	for job: Dictionary in jobs.values():
		if job.get("phase") != "completed": return true
	return false


static func has_pursuit_contact(jobs: Dictionary) -> bool:
	for job: Dictionary in jobs.values():
		if job.get("schema_version") == 2 and job.get("phase") == "contact_ready": return true
	return false


## Explicit writer adoption only; loading never calls this function.
static func pursuit_job(job: Dictionary) -> Dictionary:
	var out := job.duplicate(true)
	out["schema_version"] = 2
	out["policy_id"] = PURSUIT_POLICY_ID
	out["last_sighting"] = {}
	out["contact"] = {}
	out["last_interception_battle_id"] = ""
	out["resolution"] = ""
	return out


static func _pursuit_fields_valid(job: Dictionary) -> bool:
	if typeof(job["last_interception_battle_id"]) != TYPE_STRING \
			or (job["last_interception_battle_id"] != "" and not pursuit_battle_id_valid(job["last_interception_battle_id"])) \
			or job["resolution"] not in ["", "search_exhausted", "captured", "officer_incapacitated"] \
			or (job["phase"] == "completed") != (job["resolution"] != ""):
		return false
	var sight: Variant = job["last_sighting"]
	if not sight is Dictionary: return false
	if not sight.is_empty():
		if sight.get("kind") == "civil_time":
			if not _keys(sight, ["kind", "day", "minute", "officer_address", "player_address"]) \
					or not _integer(sight["day"], 0, 9223372036854775807) or not _integer(sight["minute"], 0, 1439) \
					or not address_valid(sight["officer_address"]): return false
		elif sight.get("kind") == "battle_tick":
			if not _keys(sight, ["kind", "battle_id", "tick", "player_address"]) \
					or typeof(sight["battle_id"]) != TYPE_STRING \
					or not pursuit_battle_id_valid(sight["battle_id"]) \
					or not _integer(sight["tick"], 0, 1000000000): return false
		else: return false
		if not address_valid(sight["player_address"]) or sight["player_address"] != job["last_known_player"]: return false
	var contact: Variant = job["contact"]
	if not contact is Dictionary: return false
	if job["phase"] != "contact_ready": return contact.is_empty()
	return _keys(contact, CONTACT_KEYS) and typeof(contact["schema_version"]) == TYPE_INT \
		and contact["schema_version"] == 1 and _integer(contact["day"], 0, 9223372036854775807) \
		and _integer(contact["minute"], 0, 1439) and address_valid(contact["officer_address"]) \
		and pose_valid(contact["player_pose"]) and not sight.is_empty() and sight["kind"] == "civil_time" \
		and contact["day"] == sight["day"] and contact["minute"] == sight["minute"] \
		and contact["officer_address"] == sight["officer_address"] \
		and pose_address(contact["player_pose"]) == sight["player_address"] \
		and _adjacent(contact["officer_address"], sight["player_address"])


static func _advance_pursuit(life: Dictionary, job: Dictionary, source: Catalog.SourceContext,
		day: int, minute: int, current_player_pose: Dictionary) -> Dictionary:
	if job["phase"] in ["completed", "contact_ready"]: return {"ok": true, "events": []}
	if not current_player_pose.is_empty() and not pose_valid(current_player_pose, source): return _failed("invalid current pursuit pose")
	var current_player := {} if current_player_pose.is_empty() else pose_address(current_player_pose)
	var motion := Motion.decide(_present_rows(life), job["officer_id"], job["last_known_player"],
		source, current_player, job["phase"] == "arrived")
	if not motion["ok"]: return _failed(motion["diagnostic"])
	var officer: Dictionary = _rows(life)[job["officer_id"]]
	var endpoint: Dictionary = motion["officer_address"]
	officer["site_id"] = endpoint["site_id"]
	officer["floor_id"] = endpoint["floor_id"]
	officer["cell"] = endpoint["cell"].duplicate()
	if not motion["edges"].is_empty():
		officer["activity_progress"] = 0
		if not _rebuild_routine(officer, source, _present_rows(life)): return _failed("pursuit routine continuation failed")
		officer["movement_edges"] = motion["edges"].duplicate(true)
		officer["activity"] = "travel"
	job["last_known_player"] = motion["last_known_player"].duplicate(true)
	if not motion["last_sighting"].is_empty():
		job["last_sighting"] = {"kind": "civil_time", "day": day, "minute": minute,
			"officer_address": motion["last_sighting"]["officer_address"].duplicate(true),
			"player_address": motion["last_sighting"]["player_address"].duplicate(true)}
	job["phase"] = motion["phase"]
	if job["phase"] == "exhausted":
		job["phase"] = "completed"
		job["resolution"] = "search_exhausted"
	if job["phase"] == "contact_ready":
		job["contact"] = {"schema_version": 1, "day": day, "minute": minute,
			"officer_address": endpoint.duplicate(true), "player_pose": current_player_pose.duplicate(true)}
	var events: Array = []
	for event: Dictionary in motion["events"]:
		var copied := event.duplicate(true)
		copied["job_id"] = job["job_id"]
		copied["day"] = day
		copied["minute"] = minute
		events.append(copied)
	return {"ok": true, "events": events}


static func pursuit_terminal_export_valid(dto: Variant, source: Catalog.SourceContext = null) -> bool:
	if not _keys(dto, PURSUIT_TERMINAL_KEYS) or typeof(dto["schema_version"]) != TYPE_INT \
			or dto["schema_version"] != 1 or typeof(dto["battle_id"]) != TYPE_STRING \
			or not pursuit_battle_id_valid(dto["battle_id"]) \
			or not _hash(dto["setup_hash"]) or typeof(dto["origin_job_id"]) != TYPE_STRING \
			or not String(dto["origin_job_id"]).begins_with("response.") or not _hash(dto["origin_job_hash"]) \
			or dto["disposition"] not in ["escaped", "captured", "officer_incapacitated"] \
			or not pose_valid(dto["player_pose"], source) or not dto["actor_map"] is Dictionary \
			or not dto["actor_poses"] is Dictionary or not dto["actor_map"].has_all(["player", "officer"]) \
			or dto["actor_map"]["player"] != "player" or dto["actor_map"]["officer"] != "npc.qinghe.lu_qing": return false
	var seen := {}
	var cells := {}
	var npc_keys: Array = []
	for actor: Variant in dto["actor_map"]:
		if typeof(actor) != TYPE_STRING: return false
		if actor == "player": continue
		if actor != "officer" and (not String(actor).begins_with("resident_") \
				or String(actor).length() != 11 or String(actor)[9] not in "0123456789" \
				or String(actor)[10] not in "0123456789"): return false
		var id: Variant = dto["actor_map"][actor]
		if id not in Catalog.EXPANDED_NPC_IDS or seen.has(id): return false
		seen[id] = true
		npc_keys.append(actor)
	if not _keys(dto["actor_poses"], npc_keys): return false
	for actor: String in npc_keys:
		var address: Variant = dto["actor_poses"][actor]
		if not address_valid(address) or (source != null and not source.address_valid(address)) \
				or cells.has(_address_key(address)): return false
		cells[_address_key(address)] = true
	if not dto["last_known_player"] is Dictionary or not _integer(dto["last_sighting_tick"], -1, 1000000000): return false
	if dto["last_known_player"].is_empty(): return dto["last_sighting_tick"] == -1
	return dto["last_sighting_tick"] >= 0 and address_valid(dto["last_known_player"]) \
		and (source == null or source.address_valid(dto["last_known_player"]))


static func rebase_pursuit(life: Dictionary, jobs: Dictionary, dto: Dictionary,
		source: Catalog.SourceContext) -> Dictionary:
	if not validate_source(life, jobs, source) or not pursuit_terminal_export_valid(dto, source): return _failed("invalid pursuit terminal source")
	var id: String = dto["origin_job_id"]
	if not jobs.has(id) or jobs[id]["schema_version"] != 2 or jobs[id]["phase"] != "contact_ready" \
			or Hash.of(jobs[id]) != dto["origin_job_hash"]: return _failed("pursuit terminal job differs from ready origin")
	var out_life := life.duplicate(true)
	var out_jobs := jobs.duplicate(true)
	var rows := _rows(out_life)
	var changed: Array[Dictionary] = []
	for actor: String in dto["actor_poses"]:
		var npc_id: String = dto["actor_map"][actor]
		if not rows.has(npc_id) or not Presence.resident_present(life, npc_id): return _failed("pursuit terminal person is not present current life")
		var row: Dictionary = rows[npc_id]
		var address: Dictionary = dto["actor_poses"][actor]
		if _address(row) == address: continue
		row["site_id"] = address["site_id"]
		row["floor_id"] = address["floor_id"]
		row["cell"] = address["cell"].duplicate()
		row["movement_edges"] = []
		row["activity_progress"] = 0
		changed.append(row)
	var occupied := {}
	for row: Dictionary in _present_rows(out_life):
		var key := _address_key(_address(row))
		if occupied.has(key): return _failed("pursuit terminal bodies overlap")
		occupied[key] = true
	for row: Dictionary in changed:
		if not _rebuild_routine(row, source, _present_rows(out_life)): return _failed("pursuit terminal routine continuation failed")
	var job: Dictionary = out_jobs[id]
	job["last_interception_battle_id"] = dto["battle_id"]
	job["contact"] = {}
	if not dto["last_known_player"].is_empty():
		job["last_known_player"] = dto["last_known_player"].duplicate(true)
		job["last_sighting"] = {"kind": "battle_tick", "battle_id": dto["battle_id"],
			"tick": dto["last_sighting_tick"], "player_address": dto["last_known_player"].duplicate(true)}
	job["phase"] = "approaching" if dto["disposition"] == "escaped" else "completed"
	job["resolution"] = "" if dto["disposition"] == "escaped" else dto["disposition"]
	if not validate_source(out_life, out_jobs, source): return _failed("rebased pursuit source is invalid")
	return {"ok": true, "life": out_life, "response_jobs": out_jobs,
		"player_local_pose": dto["player_pose"].duplicate(true), "events": [], "diagnostic": ""}


static func terminal_export_valid(dto: Variant, source: Catalog.SourceContext = null) -> bool:
	if not _keys(dto, TERMINAL_KEYS) or not _integer(dto["schema_version"], 1, 1) \
			or typeof(dto["battle_id"]) != TYPE_STRING or not String(dto["battle_id"]).begins_with("rt.battle.") \
			or not _hash(dto["setup_hash"]) or not _hash(dto["source_origin_world_revision_hash"]) \
			or not _keys(dto["participant_map"], ROLE_KEYS) or not _keys(dto["actor_poses"], ROLE_KEYS) \
			or not _keys(dto["progress"], PROGRESS_KEYS) or not pose_valid(dto["player_pose"], source) \
			or dto["disposition"] not in ["escape", "player_win", "defeat", "draw", "timeout", "withdrawal"]:
		return false
	var seen := {}
	for role: String in ROLE_KEYS:
		var id: Variant = dto["participant_map"][role]
		var address: Variant = dto["actor_poses"][role]
		if typeof(id) != TYPE_STRING or id not in Catalog.EXPANDED_NPC_IDS or seen.has(id) \
				or not address_valid(address) or (source != null and not source.address_valid(address)): return false
		seen[id] = true
	var p: Dictionary = dto["progress"]
	if p["phase"] not in ["waiting_offense", "messenger", "reporting", "approaching", "engaged", "closed"] \
			or not _integer(p["report_ticks_required"], 1, 60000) \
			or not _integer(p["report_progress_ticks"], 0, int(p["report_ticks_required"])) \
			or not address_valid(p["last_known_player"]) \
			or (source != null and not source.address_valid(p["last_known_player"])): return false
	for key: String in ["report_tick", "officer_engage_tick", "officer_capture_tick"]:
		if not _integer(p[key], -1, 1000000000): return false
	if typeof(p["officer_self_defense"]) != TYPE_BOOL \
			or not _integer(p["officer_self_defense_tick"], -1, 1000000000) \
			or p["officer_self_defense"] != (p["officer_self_defense_tick"] >= 0): return false
	if typeof(p["close_reason"]) != TYPE_STRING or p["close_reason"] not in ["", "reporter_incapacitated", "officer_incapacitated"]: return false
	if (p["phase"] == "closed") == String(p["close_reason"]).is_empty(): return false
	if p["phase"] in ["waiting_offense", "messenger", "reporting"] and p["report_tick"] >= 0: return false
	if p["phase"] in ["approaching", "engaged"] and not p["officer_self_defense"] and (p["report_tick"] < 0 \
			or p["report_progress_ticks"] != p["report_ticks_required"]): return false
	var cause_tick: int = p["report_tick"] if p["report_tick"] >= 0 else p["officer_self_defense_tick"]
	if p["officer_engage_tick"] >= 0 and (cause_tick < 0 or p["officer_engage_tick"] < cause_tick): return false
	if p["officer_capture_tick"] >= 0 and (p["officer_engage_tick"] < 0 \
			or p["officer_capture_tick"] < p["officer_engage_tick"] or dto["disposition"] != "defeat"): return false
	if typeof(dto["crime_id"]) != TYPE_STRING: return false
	return (dto["crime_id"].is_empty() or _crime_id(dto["crime_id"])) \
		if p["phase"] == "waiting_offense" else _crime_id(dto["crime_id"])


## Mutates detached Life3/jobs only. Routine goals remain unchanged; after every
## accepted job edge the ordinary continuation is rebuilt from the actual cell.
static func advance_jobs(life: Dictionary, jobs: Dictionary, source: Catalog.SourceContext,
		new_day: int, new_minute: int, player_pose: Dictionary, current_player_pose: Dictionary = {}) -> Dictionary:
	if not validate_source(life, jobs, source): return _failed("invalid response job source")
	var events: Array = []
	var rows := _rows(life)
	var occupied_rows := _present_rows(life)
	var player_address := pose_address(player_pose)
	occupied_rows.append({"id": "player", "site_id": player_address["site_id"],
		"floor_id": player_address["floor_id"], "cell": player_address["cell"]})
	# Job1 retains its historical bookmark occupancy. New Job2 messengers only
	# avoid a player whose actual presence was supplied for this civil minute.
	var current_occupied_rows := _present_rows(life)
	if not current_player_pose.is_empty():
		for pending_job: Dictionary in jobs.values():
			if pending_job["schema_version"] != 2 or pending_job["phase"] not in ["messenger", "reporting"]: continue
			if not pose_valid(current_player_pose, source): return _failed("invalid current pursuit pose")
			var current_address := pose_address(current_player_pose)
			current_occupied_rows.append({"id": "player", "site_id": current_address["site_id"],
				"floor_id": current_address["floor_id"], "cell": current_address["cell"]})
			break
	var job_ids: Array = jobs.keys()
	job_ids.sort()
	for id: String in job_ids:
		var job: Dictionary = jobs[id]
		var reporter: Dictionary = rows[job["reporter_id"]]
		var officer: Dictionary = rows[job["officer_id"]]
		# Life4 incapacitated officer retains this actual job and body. A real
		# messenger can still deliver; no officer motion, sight, contact or
		# search progression occurs until the owning paid recovery releases him.
		if _injury_held(life, String(job["reporter_id"])) and job["phase"] in ["messenger", "reporting"]:
			continue
		if (Presence.kind(life, String(job["officer_id"])) == "recovering" or _injury_held(life, String(job["officer_id"]))) and job["phase"] not in ["messenger", "reporting", "completed"]:
			continue
		if job["schema_version"] == 2 and job["phase"] not in ["messenger", "reporting"]:
			var advanced := _advance_pursuit(life, job, source, new_day, new_minute, current_player_pose)
			if not advanced["ok"]: return advanced
			events.append_array(advanced["events"])
			continue
		if job["phase"] == "messenger":
			var messenger_occupants: Array = current_occupied_rows if job["schema_version"] == 2 else occupied_rows
			_move_towards(reporter, _address(officer), messenger_occupants, source, 2)
			if _adjacent(_address(reporter), _address(officer)):
				job["phase"] = "reporting"
				events.append({"kind": "civil_response_messenger_arrived", "job_id": id})
		elif job["phase"] == "reporting":
			if not _adjacent(_address(reporter), _address(officer)):
				job["phase"] = "messenger"
				job["report_progress_ticks"] = 0
			else:
				job["report_progress_ticks"] = mini(int(job["report_ticks_required"]),
					int(job["report_progress_ticks"]) + TICKS_PER_MINUTE)
				if job["report_progress_ticks"] == job["report_ticks_required"]:
					job["phase"] = "approaching"
					job["report_delivery"] = {"kind": "civil_time", "day": new_day, "minute": new_minute}
					events.append({"kind": "civil_response_report_delivered", "job_id": id,
						"delivery": job["report_delivery"].duplicate(true)})
		elif job["phase"] == "approaching":
			_move_towards(officer, job["last_known_player"], occupied_rows, source, 2)
			if _adjacent(_address(officer), job["last_known_player"]):
				job["phase"] = "arrived"
				events.append({"kind": "civil_response_arrived", "job_id": id,
					"officer_id": job["officer_id"], "address": _address(officer)})
		elif job["phase"] == "arrived":
			job["phase"] = "completed"
			events.append({"kind": "civil_response_search_completed", "job_id": id,
				"officer_id": job["officer_id"], "address": _address(officer)})
	return {"ok": true, "events": events, "diagnostic": ""}


## Replay authorization belongs to the transaction caller. This helper validates
## its explicit export and rebases actual source positions without saving.
static func rebase(life: Dictionary, jobs: Dictionary, dto: Variant,
		source: Catalog.SourceContext) -> Dictionary:
	if source == null or not terminal_export_valid(dto, source):
		return _failed("invalid response terminal export")
	var out_life := life.duplicate(true)
	var out_jobs := jobs.duplicate(true)
	if dto["disposition"] == "withdrawal":
		return {"ok": true, "life": out_life, "response_jobs": out_jobs,
			"player_local_pose": dto["player_pose"].duplicate(true), "events": [], "diagnostic": ""}
	var rows := _rows(out_life)
	var used := {}
	var changed_rows: Array[Dictionary] = []
	for role: String in ROLE_KEYS:
		var id: Variant = dto["participant_map"][role]
		var address: Variant = dto["actor_poses"][role]
		if not id is String or not rows.has(id) or not Presence.resident_present(life, id) \
				or used.has(id) or not address_valid(address) \
				or not source.address_valid(address): return _failed("terminal participant pose is not actual source ground")
		used[id] = true
		var row: Dictionary = rows[id]
		if _address(row) == address: continue
		row["site_id"] = address["site_id"]
		row["floor_id"] = address["floor_id"]
		row["cell"] = address["cell"].duplicate()
		row["movement_edges"] = []
		row["activity_progress"] = 0
		changed_rows.append(row)
	var occupied := {}
	for row: Dictionary in _present_rows(out_life):
		var key: String = str(_address(row))
		if occupied.has(key): return _failed("terminal resident positions collide")
		occupied[key] = true
	# All terminal bodies are installed before checking goal occupancy; a body
	# leaving a goal in this same export cannot create a false capacity block.
	for row: Dictionary in changed_rows:
		if not _rebuild_routine(row, source, _present_rows(out_life)):
			return _failed("terminal resident cannot resume its authored goal")
	var job_id := "response." + String(dto["battle_id"])
	out_jobs.erase(job_id)
	var progress: Dictionary = dto["progress"]
	if typeof(progress["close_reason"]) != TYPE_STRING or progress["close_reason"] not in ["", "reporter_incapacitated", "officer_incapacitated"]:
		return _failed("unknown response close reason")
	if progress["phase"] == "closed" and String(progress["close_reason"]).is_empty():
		return _failed("closed response export has no authorized close reason")
	if progress["phase"] != "closed" and not String(progress["close_reason"]).is_empty():
		return _failed("open response has a close reason")
	if int(progress["officer_capture_tick"]) < 0 and progress["phase"] not in ["waiting_offense", "closed"] \
			and not String(dto["crime_id"]).is_empty():
		var phase: String = String(progress["phase"])
		if phase == "engaged": phase = "approaching"
		var job := {"schema_version": 1, "job_id": job_id, "battle_id": dto["battle_id"],
			"crime_id": dto["crime_id"], "setup_hash": dto["setup_hash"],
			"source_origin_world_revision_hash": dto["source_origin_world_revision_hash"],
			"policy_id": POLICY_ID, "resident_id": dto["participant_map"]["resident"],
			"reporter_id": dto["participant_map"]["reporter"], "officer_id": dto["participant_map"]["officer"],
			"phase": phase}
		for key: String in PROGRESS_KEYS:
			if key not in ["phase", "close_reason"]: job[key] = progress[key].duplicate(true) if progress[key] is Dictionary else progress[key]
		job["report_delivery"] = {"kind": "battle_tick", "tick": progress["report_tick"]} \
			if int(progress["report_tick"]) >= 0 else {"kind": "self_defense", "tick": progress["officer_self_defense_tick"]} \
			if progress["officer_self_defense"] else {}
		if out_jobs.size() >= MAX_JOBS and not out_jobs.has(job_id):
			var oldest: Array = out_jobs.keys()
			oldest.sort()
			for old_id: String in oldest:
				if out_jobs[old_id]["phase"] == "completed":
					out_jobs.erase(old_id)
					break
			if out_jobs.size() >= MAX_JOBS: return _failed("response job capacity is occupied by unfinished work")
		out_jobs[job_id] = job
	if not validate_source(out_life, out_jobs, source): return _failed("rebased response job is invalid")
	return {"ok": true, "life": out_life, "response_jobs": out_jobs,
		"player_local_pose": dto["player_pose"].duplicate(true), "events": [], "diagnostic": ""}


static func _move_towards(row: Dictionary, target: Dictionary, residents: Array,
		source: Catalog.SourceContext, budget: int) -> void:
	row["movement_edges"] = []
	if _adjacent(_address(row), target): return
	var best: Array = []
	for direction: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]:
		var goal := {"site_id": target["site_id"], "floor_id": target["floor_id"],
			"cell": [int(target["cell"][0]) + direction[0], int(target["cell"][1]) + direction[1]]}
		if not source.address_valid(goal) or _occupied(goal, residents, row["id"]): continue
		var path: Array = _occupied_route(_address(row), goal, residents, source, row["id"])
		if _address(row) == goal: return
		if not path.is_empty() and (best.is_empty() or path.size() < best.size()): best = path
	var edges: Array = []
	for next: Dictionary in best.slice(0, budget):
		if _occupied(next, residents, row["id"]) or not source.edge_valid(_address(row), next): break
		edges.append(source.edge_descriptor(_address(row), next))
		row["site_id"] = next["site_id"]
		row["floor_id"] = next["floor_id"]
		row["cell"] = next["cell"].duplicate()
	_rebuild_routine(row, source, residents)
	row["movement_edges"] = edges
	if not edges.is_empty(): row["activity"] = "travel"


## The first slice is same-plane outdoor work. Public geometry admits every
## edge; live occupants participate in BFS, so a blocked direct lane can detour.
static func _occupied_route(start: Dictionary, target: Dictionary, residents: Array,
		source: Catalog.SourceContext, actor_id: String) -> Array:
	if start["site_id"] != target["site_id"] or start["floor_id"] != target["floor_id"]: return []
	var queue: Array = [start]
	var records := {_address_key(start): start}
	var parents := {_address_key(start): ""}
	var cursor := 0
	while cursor < queue.size() and records.size() <= 32768:
		var current: Dictionary = queue[cursor]
		cursor += 1
		var current_key := _address_key(current)
		if current == target:
			var path: Array = []
			var key := current_key
			while not String(parents[key]).is_empty():
				path.push_front(records[key].duplicate(true))
				key = parents[key]
			return path
		for direction: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]:
			var next := {"site_id": current["site_id"], "floor_id": current["floor_id"],
				"cell": [int(current["cell"][0]) + direction[0], int(current["cell"][1]) + direction[1]]}
			var next_key := _address_key(next)
			if parents.has(next_key) or not source.edge_valid(current, next) \
					or _occupied(next, residents, actor_id): continue
			parents[next_key] = current_key
			records[next_key] = next
			queue.append(next)
	return []


static func _rebuild_routine(row: Dictionary, source: Catalog.SourceContext, residents: Array) -> bool:
	var goal: Dictionary = Catalog.anchor(String(row["goal_anchor"]))
	if goal.is_empty(): return false
	var leases := 0
	var occupants := 0
	var target := _address(goal)
	for other: Dictionary in residents:
		if other["id"] == row["id"] or other["id"] not in Catalog.EXPANDED_NPC_IDS: continue
		if _address(other) == target: occupants += 1
		# Match the routine owner's lease rule: another actor's own committed
		# goal/activity claims capacity; an unrelated transit route does not.
		if other["goal_anchor"] == goal["id"] and (_address(other) == target \
				or not (other["route"] as Array).is_empty()): leases += 1
	if leases >= int(goal["capacity"]) or occupants >= int(goal["capacity"]):
		row["route"] = []
		row["activity"] = "waiting"
		row["activity_progress"] = 0
		row["blocked_reason"] = "capacity"
		return true
	row["blocked_reason"] = ""
	row["route"] = source.route(_address(row), _address(goal))
	if _address(row) != _address(goal) and row["route"].is_empty(): return false
	row["activity"] = row["goal_activity"] if row["route"].is_empty() else "travel"
	return true


static func _occupied(address: Dictionary, rows: Array, except_id: String) -> bool:
	for row: Dictionary in rows:
		if row["id"] != except_id and _address(row) == address: return true
	return false


static func _adjacent(a: Dictionary, b: Dictionary) -> bool:
	return a["site_id"] == b["site_id"] and a["floor_id"] == b["floor_id"] \
		and absi(int(a["cell"][0]) - int(b["cell"][0])) + absi(int(a["cell"][1]) - int(b["cell"][1])) == 1


static func _present_rows(life: Dictionary) -> Array:
	# Preserve dictionary references while the one owning minute mutates poses.
	var out: Array = []
	for row: Dictionary in life.get("residents", []):
		if Presence.resident_present(life, String(row["id"])): out.append(row)
	return out


static func _rows(life: Dictionary) -> Dictionary:
	var out := {}
	for row: Dictionary in life.get("residents", []): out[row["id"]] = row
	return out


static func _address(value: Dictionary) -> Dictionary:
	return {"site_id": value.get("site_id", ""), "floor_id": value.get("floor_id", ""),
		"cell": (value.get("cell", []) as Array).duplicate()}


static func _address_key(address: Dictionary) -> String:
	return JSON.stringify([address["site_id"], address["floor_id"], address["cell"]])


static func _keys(value: Variant, expected: Array) -> bool:
	return value is Dictionary and value.size() == expected.size() and value.has_all(expected)


static func _integer(value: Variant, low: int, high: int) -> bool:
	return typeof(value) == TYPE_INT and value >= low and value <= high


static func _hash(value: Variant) -> bool:
	if typeof(value) != TYPE_STRING or value.length() != 64: return false
	for letter: String in value:
		if letter not in "0123456789abcdef": return false
	return true


static func _crime_id(value: String) -> bool:
	if value.length() != 12 or not value.begins_with("crime#"): return false
	for index: int in range(6, 12):
		if value[index] not in "0123456789": return false
	return int(value.substr(6)) > 0


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "diagnostic": diagnostic}


## Explicit new source identity. Old V4 jobs retain their original trajectories.
static func pursuit_battle_id_valid(value: Variant) -> bool:
	return typeof(value) == TYPE_STRING and (String(value).begins_with("rt.battle.local_civilian_v4_") \
		or String(value).begins_with("rt.battle.local_civilian_v5_") \
		or String(value).begins_with("rt.battle.local_civilian_v6_"))


static func local_terminal_export_valid(dto: Variant, source: Catalog.SourceContext = null) -> bool:
	if not _keys(dto, ["schema_version", "battle_id", "setup_hash", "actor_map", "actor_poses", "player_pose"]) \
			or typeof(dto["schema_version"]) != TYPE_INT or dto["schema_version"] != 1 \
			or typeof(dto["battle_id"]) != TYPE_STRING or not (String(dto["battle_id"]).begins_with("rt.battle.local_civilian_v5_") \
				or String(dto["battle_id"]).begins_with("rt.battle.local_civilian_v6_")) \
			or not _hash(dto["setup_hash"]) or not pose_valid(dto["player_pose"], source) \
			or not dto["actor_map"] is Dictionary or not dto["actor_poses"] is Dictionary \
			or dto["actor_map"].get("player") != "player" or dto["actor_map"].size() < 2 or dto["actor_map"].size() > 9: return false
	var ids := {}
	var roles: Array = []
	var occupied := {}
	for role: Variant in dto["actor_map"]:
		if typeof(role) != TYPE_STRING: return false
		if role == "player": continue
		var id: Variant = dto["actor_map"][role]
		if id not in Catalog.EXPANDED_NPC_IDS or ids.has(id): return false
		ids[id] = true
		roles.append(role)
	if not _keys(dto["actor_poses"], roles): return false
	for role: String in roles:
		var address: Variant = dto["actor_poses"][role]
		if not address_valid(address) or (source != null and not source.address_valid(address)) \
				or occupied.has(_address_key(address)): return false
		occupied[_address_key(address)] = true
	return not occupied.has(_address_key(pose_address(dto["player_pose"])))


## Local source V5 rebases actual present bodies; it neither creates a report nor
## changes an existing job. Replay/source authority belongs to the transaction.
static func rebase_local(life: Dictionary, jobs: Dictionary, dto: Dictionary,
		source: Catalog.SourceContext) -> Dictionary:
	if not validate_source(life, jobs, source) or not local_terminal_export_valid(dto, source):
		return _failed("invalid local terminal source")
	var out: Dictionary = life.duplicate(true)
	var rows: Dictionary = _rows(out)
	var changed: Array[Dictionary] = []
	for actor: String in dto["actor_poses"]:
		var id: String = dto["actor_map"][actor]
		if not rows.has(id) or not Presence.resident_available(life, id): return _failed("local terminal body is absent or recovering")
		var row: Dictionary = rows[id]
		var address: Dictionary = dto["actor_poses"][actor]
		if _address(row) == address: continue
		row["site_id"] = address["site_id"]
		row["floor_id"] = address["floor_id"]
		row["cell"] = address["cell"].duplicate()
		row["route"] = []
		row["movement_edges"] = []
		row["activity_progress"] = 0
		changed.append(row)
	var occupied := {_address_key(pose_address(dto["player_pose"])): true}
	for row: Dictionary in _present_rows(out):
		var key: String = _address_key(_address(row))
		if occupied.has(key): return _failed("local terminal bodies/player overlap")
		occupied[key] = true
	for row: Dictionary in changed:
		if not _rebuild_routine(row, source, _present_rows(out)): return _failed("local terminal routine continuation failed")
	if not validate_source(out, jobs, source): return _failed("local terminal continuation is invalid")
	return {"ok": true, "life": out, "response_jobs": jobs.duplicate(true),
		"player_local_pose": dto["player_pose"].duplicate(true), "events": [], "diagnostic": ""}


static func _injury_held(life: Dictionary, npc_id: String) -> bool:
	return Presence.kind(life, npc_id) in ["unconscious", "injured_returning", "injured_resting"]
