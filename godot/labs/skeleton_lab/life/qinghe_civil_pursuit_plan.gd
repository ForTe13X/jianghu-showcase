class_name QingheCivilPursuitPlan
extends RefCounted
## DETACHED CANDIDATE ONLY. One decision is a candidate decision-minute, not a
## civil-clock command. This never advances life.minute_of_day, ordinary routines,
## jobs, needs, stock, RNG or saves. Only the copied officer pose/continuation and
## copied tracking change. A contact proposal does NOT authorize ACT or a crime.
## The caller must retain the returned preimage pins; tracking is a caller-owned
## candidate cursor, not authenticated causal history or a replacement job schema.
## This API cannot inspect World receipts/crime. A future consumer must validate
## those actual facts, replay the lineage and CAS before authorizing anything.

const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Jobs = preload("res://labs/skeleton_lab/life/qinghe_civil_response_jobs.gd")
const Catalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Hash = preload("res://core/state_hash.gd")
const Motion = preload("res://labs/skeleton_lab/life/qinghe_civil_pursuit_motion.gd")
const POLICY_ID := "qinghe.detached_physical_pursuit.v1"
const MAX_DECISIONS := 1000000000
const SIGHT_RANGE := 6
const EDGE_BUDGET := 2
const DIRECTIONS := [[0, -1], [1, 0], [0, 1], [-1, 0]]
const TRACKING_KEYS := ["schema_version", "policy_id", "job_id", "job_hash", "jobs_hash",
	"geometry_hash", "origin_life_hash", "current_life_hash", "decision_index", "phase",
	"last_known_player", "last_sighting", "search_minutes", "contact_proposal"]
const SIGHTING_KEYS := ["decision_index", "officer_address", "player_address"]
const CONTACT_KEYS := ["schema_version", "policy_id", "job_id", "job_hash", "officer_id",
	"crime_id", "decision_index", "officer_address", "player_pose", "geometry_hash",
	"pre_life_hash", "post_life_hash"]
const PHASES := ["tracking", "searching", "contact_ready", "exhausted"]


static func begin(life: Variant, jobs: Variant, job_id: Variant, geometry: Variant) -> Dictionary:
	var checked := _case(life, jobs, job_id, geometry, true)
	if not checked["ok"]: return _failed(checked["diagnostic"], life)
	var job: Dictionary = checked["job"]
	var tracking := {"schema_version": 1, "policy_id": POLICY_ID, "job_id": job_id,
		"job_hash": Hash.of(job), "jobs_hash": Hash.of(jobs), "geometry_hash": Hash.of(geometry),
		"origin_life_hash": Hash.of(life), "current_life_hash": Hash.of(life),
		"decision_index": 0, "phase": "searching" if job["phase"] == "arrived" else "tracking",
		"last_known_player": job["last_known_player"].duplicate(true), "last_sighting": {},
		"search_minutes": 0, "contact_proposal": {}}
	return _result(life, tracking, [], {}, _pins(life, jobs, {}, geometry))


static func advance(life: Variant, jobs: Variant, tracking: Variant,
		geometry: Variant, player_pose: Variant) -> Dictionary:
	if not tracking is Dictionary or not tracking.get("job_id") is String:
		return _failed("candidate tracking has no job identity", life, tracking)
	var checked := _case(life, jobs, tracking["job_id"], geometry)
	if not checked["ok"]: return _failed(checked["diagnostic"], life, tracking)
	var source: Catalog.SourceContext = checked["source"]
	var job: Dictionary = checked["job"]
	if not _tracking_valid(tracking, life, jobs, job, geometry, source):
		return _failed("candidate tracking is malformed, inconsistent or stale", life, tracking)
	if tracking["phase"] in ["contact_ready", "exhausted"]:
		return _failed("a terminal candidate requires an explicit new begin", life, tracking)
	if not Jobs.pose_valid(player_pose, source):
		return _failed("player pose is not actual source ground", life, tracking)
	var player: Dictionary = Jobs.pose_address(player_pose)
	if _occupied(player, life["residents"], ""):
		return _failed("player pose overlaps an actual resident", life, tracking)
	if int(tracking["decision_index"]) >= MAX_DECISIONS:
		return _failed("candidate decision index is exhausted", life, tracking)
	var preimage := _pins(life, jobs, tracking, geometry)
	var out_life: Dictionary = life.duplicate(true)
	var out: Dictionary = tracking.duplicate(true)
	out["decision_index"] = int(out["decision_index"]) + 1
	var officer := _row(out_life, job["officer_id"])
	officer["movement_edges"] = []
	var events: Array = []
	var edges: Array = []
	var motion := Motion.decide(out_life["residents"], job["officer_id"], out["last_known_player"],
		source, player, out["phase"] == "searching")
	if not motion["ok"]: return _failed(motion["diagnostic"], life, tracking)
	edges = motion["edges"].duplicate(true)
	out["last_known_player"] = motion["last_known_player"].duplicate(true)
	out["phase"] = {"approaching": "tracking", "arrived": "searching", "contact_ready": "contact_ready", "exhausted": "exhausted"}[motion["phase"]]
	out["search_minutes"] = 1 if out["phase"] == "exhausted" else 0
	if not motion["last_sighting"].is_empty():
		out["last_sighting"] = motion["last_sighting"].duplicate(true)
		out["last_sighting"]["decision_index"] = out["decision_index"]
	for event: Dictionary in motion["events"]:
		var copied := event.duplicate(true)
		copied["decision_index"] = out["decision_index"]
		events.append(copied)
	var endpoint: Dictionary = motion["officer_address"]
	officer["site_id"] = endpoint["site_id"]
	officer["floor_id"] = endpoint["floor_id"]
	officer["cell"] = endpoint["cell"].duplicate()
	if not edges.is_empty():
		if not _continue_routine(officer, out_life["residents"], source):
			return _failed("officer cannot retain its authored routine continuation", life, tracking)
		officer["movement_edges"] = edges
		officer["activity"] = "travel"
	if not Life.validate_response_compiled(out_life, jobs, source):
		return _failed("candidate endpoint violates existing life/job source invariants", life, tracking)
	out["current_life_hash"] = Hash.of(out_life)
	var contact: Dictionary = {}
	if out["phase"] == "contact_ready":
		contact = {"schema_version": 1, "policy_id": POLICY_ID, "job_id": out["job_id"],
			"job_hash": out["job_hash"], "officer_id": job["officer_id"], "crime_id": job["crime_id"],
			"decision_index": out["decision_index"], "officer_address": _address(officer),
			"player_pose": player_pose.duplicate(true), "geometry_hash": out["geometry_hash"],
			"pre_life_hash": preimage["life_hash"], "post_life_hash": out["current_life_hash"]}
		out["contact_proposal"] = contact.duplicate(true)
		events.append({"kind": "pursuit_contact_preview", "decision_index": out["decision_index"],
			"officer_id": job["officer_id"], "officer_address": _address(officer),
			"player_address": player.duplicate(true)})
	return _result(out_life, out, events, contact, preimage)


## Recompute from the actual preimages, not a self-hashed proposal. This validates
## only this detached preview transition: no world receipt, ACT, save or crime is
## authenticated by this helper. The original inputs must be retained by caller.
static func rederive_contact_proposal(life: Variant, jobs: Variant, tracking: Variant,
		geometry: Variant, player_pose: Variant, proposed: Variant) -> Dictionary:
	if not _exact(proposed, CONTACT_KEYS):
		return {"ok": false, "contact_proposal": {}, "diagnostic": "contact preview shape differs"}
	var planned := advance(life, jobs, tracking, geometry, player_pose)
	if not planned["ok"] or planned["contact_proposal"].is_empty() \
			or planned["contact_proposal"] != proposed:
		return {"ok": false, "contact_proposal": {}, "diagnostic": "contact differs from rederived candidate"}
	return {"ok": true, "contact_proposal": planned["contact_proposal"].duplicate(true), "diagnostic": ""}


static func _case(life: Variant, jobs: Variant, job_id: Variant, geometry: Variant,
		at_begin: bool = false) -> Dictionary:
	if not life is Dictionary or not jobs is Dictionary or not geometry is Dictionary \
			or typeof(job_id) != TYPE_STRING or not Jobs.is_valid(jobs) or not jobs.has(job_id):
		return {"ok": false, "diagnostic": "candidate requires explicit valid life/jobs/source/job identity"}
	var source := Life.compile_source(geometry)
	if source == null or not Life.validate_response_compiled(life, jobs, source):
		return {"ok": false, "diagnostic": "candidate requires valid joint Life3 and actual geometry"}
	var job: Dictionary = jobs[job_id]
	if job["schema_version"] != 1 or job["policy_id"] != Jobs.POLICY_ID \
			or job["phase"] not in ["approaching", "arrived"] or job["report_delivery"].is_empty() \
			or int(job["officer_capture_tick"]) >= 0:
		return {"ok": false, "diagnostic": "candidate requires a delivered uncaptured old approaching/arrived job"}
	var officer := _row(life, job["officer_id"])
	if not _same_plane(_address(officer), job["last_known_player"]) \
			or (at_begin and job["phase"] == "arrived" \
				and _distance(_address(officer), job["last_known_player"]) != 1):
		return {"ok": false, "diagnostic": "old job is not a same-plane physical approach/arrival"}
	return {"ok": true, "source": source, "job": job, "diagnostic": ""}


static func _tracking_valid(value: Variant, life: Dictionary, jobs: Dictionary,
		job: Dictionary, geometry: Dictionary, source: Catalog.SourceContext) -> bool:
	if not _exact(value, TRACKING_KEYS) or typeof(value["schema_version"]) != TYPE_INT \
			or value["schema_version"] != 1 or value["policy_id"] != POLICY_ID \
			or value["job_id"] != job["job_id"] or value["job_hash"] != Hash.of(job) \
			or value["jobs_hash"] != Hash.of(jobs) or value["geometry_hash"] != Hash.of(geometry) \
			or value["current_life_hash"] != Hash.of(life) or not _sha(value["origin_life_hash"]) \
			or not _integer(value["decision_index"], 0, MAX_DECISIONS) or value["phase"] not in PHASES \
			or not _integer(value["search_minutes"], 0, 1) \
			or not Jobs.address_valid(value["last_known_player"]) \
			or not source.address_valid(value["last_known_player"]): return false
	var officer := _address(_row(life, job["officer_id"]))
	if not _same_plane(officer, value["last_known_player"]): return false
	var sight: Variant = value["last_sighting"]
	if not sight is Dictionary: return false
	if sight.is_empty():
		if value["last_known_player"] != job["last_known_player"]: return false
	else:
		if not _exact(sight, SIGHTING_KEYS) \
				or not _integer(sight["decision_index"], 1, int(value["decision_index"])) \
				or not Jobs.address_valid(sight["officer_address"]) \
				or not Jobs.address_valid(sight["player_address"]) \
				or not source.address_valid(sight["officer_address"]) \
				or not source.address_valid(sight["player_address"]) \
				or sight["player_address"] != value["last_known_player"] \
				or not _see(sight["officer_address"], sight["player_address"], life["residents"], job["officer_id"], source):
			return false
	if int(value["decision_index"]) == 0 and (not sight.is_empty() \
			or value["origin_life_hash"] != value["current_life_hash"] \
			or value["phase"] != ("searching" if job["phase"] == "arrived" else "tracking")):
		return false
	if (value["phase"] == "exhausted") != (int(value["search_minutes"]) == 1): return false
	if value["phase"] in ["searching", "exhausted"] \
			and _distance(officer, value["last_known_player"]) != 1: return false
	if not value["contact_proposal"] is Dictionary: return false
	if value["phase"] == "contact_ready":
		return _exact(value["contact_proposal"], CONTACT_KEYS)
	return value["contact_proposal"].is_empty()


static func _see(a: Dictionary, b: Dictionary, rows: Array, officer_id: String,
		source: Catalog.SourceContext) -> bool:
	return Motion.can_see(a, b, rows, officer_id, source)


## Rebase only the copied officer's pre-existing authored goal through public
## source APIs. This is continuation metadata, never ordinary routine execution.
static func _continue_routine(row: Dictionary, rows: Array, source: Catalog.SourceContext) -> bool:
	var goal := Catalog.anchor(String(row["goal_anchor"]))
	if goal.is_empty(): return false
	var address := _address(goal)
	var leases := 0
	var occupants := 0
	for other: Dictionary in rows:
		if other["id"] == row["id"]: continue
		if _address(other) == address: occupants += 1
		if other["goal_anchor"] == goal["id"] \
				and (_address(other) == address or not other["route"].is_empty()): leases += 1
	row["activity_progress"] = 0
	row["blocked_reason"] = ""
	row["route"] = []
	if leases >= int(goal["capacity"]) or occupants >= int(goal["capacity"]):
		row["blocked_reason"] = "capacity"
		return true
	if _address(row) != address:
		row["route"] = source.route(_address(row), address)
		if row["route"].is_empty(): row["blocked_reason"] = "missing_route"
	return true


static func _row(life: Dictionary, id: String) -> Dictionary:
	for row: Dictionary in life["residents"]:
		if row["id"] == id: return row
	return {}


static func _address(row: Dictionary) -> Dictionary:
	return {"site_id": row["site_id"], "floor_id": row["floor_id"], "cell": row["cell"].duplicate()}


static func _same_plane(a: Dictionary, b: Dictionary) -> bool:
	return a["site_id"] == b["site_id"] and a["floor_id"] == b["floor_id"]


static func _distance(a: Dictionary, b: Dictionary) -> int:
	if not _same_plane(a, b): return 2147483647
	return absi(int(a["cell"][0]) - int(b["cell"][0])) + absi(int(a["cell"][1]) - int(b["cell"][1]))


static func _occupied(address: Dictionary, rows: Array, except_id: String) -> bool:
	for row: Dictionary in rows:
		if row["id"] != except_id and _address(row) == address: return true
	return false


static func _key(address: Dictionary) -> String:
	return JSON.stringify([address["site_id"], address["floor_id"], address["cell"]])


static func _exact(value: Variant, keys: Array) -> bool:
	return value is Dictionary and value.size() == keys.size() and value.has_all(keys)


static func _integer(value: Variant, minimum: int, maximum: int) -> bool:
	return typeof(value) == TYPE_INT and value >= minimum and value <= maximum


static func _sha(value: Variant) -> bool:
	if typeof(value) != TYPE_STRING or value.length() != 64: return false
	for character: String in value:
		if not "0123456789abcdef".contains(character): return false
	return true


static func _pins(life: Dictionary, jobs: Dictionary, tracking: Dictionary, geometry: Dictionary) -> Dictionary:
	return {"life_hash": Hash.of(life), "jobs_hash": Hash.of(jobs),
		"tracking_hash": "" if tracking.is_empty() else Hash.of(tracking), "geometry_hash": Hash.of(geometry)}


static func _result(life: Dictionary, tracking: Dictionary, events: Array,
		contact: Dictionary, preimage: Dictionary) -> Dictionary:
	return {"ok": true, "life": life.duplicate(true), "tracking": tracking.duplicate(true),
		"events": events.duplicate(true), "contact_proposal": contact.duplicate(true),
		"preimage": preimage.duplicate(true), "diagnostic": ""}


static func _failed(diagnostic: String, life: Variant, tracking: Variant = {}) -> Dictionary:
	return {"ok": false, "life": life.duplicate(true) if life is Dictionary else {},
		"tracking": tracking.duplicate(true) if tracking is Dictionary else {},
		"events": [], "contact_proposal": {}, "preimage": {}, "diagnostic": diagnostic}
