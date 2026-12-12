extends SceneTree
## Finite-horizon, lab-local comparison of the existing pursuit outcomes.
##
## The runner deliberately measures only the law-pressure state already owned by
## crime_law_lab.  It does not resolve combat, invent a prison/economy cost, tune
## constants, or claim that either policy is economically optimal.
##
## Public static surface (also used by focused GUT tests):
##   load_authored_fixture(days) -> {crime_defs, events, initial_state, schedule}
##   run_policy(world_seed, days, policy, events, crime_defs) -> one deterministic run
##   collect_audit(seed_start, seed_count, days) -> paired escape/lose audit DTO

const CRIME_SIM_RUNNER = preload("res://labs/crime_law_lab/sim/crime_sim_runner.gd")

const MODE_FLAG: String = "--pursuit-policy-audit"
const POLICY_ESCAPE: String = "escape"
const POLICY_LOSE: String = "lose"
const POLICIES: Array[String] = [POLICY_ESCAPE, POLICY_LOSE]
const DEFAULT_SEED_START: int = 1
const DEFAULT_SEED_COUNT: int = 100
const DEFAULT_DAYS: int = 30
const PLAYER_TILE: String = "tile.qinghe.town"
const SOURCE_SYSTEM: String = "pursuit_policy_audit"
const AUDIT_ID: String = "crime_law.pursuit_policy.finite_horizon.v1"
const EVIDENCE_SCOPE: String = "finite_horizon_law_pressure_policy_audit"
const COMPARISON_SCOPE: String = "paired_seed_not_event_paired_after_state_divergence"
const INT64_MAX: int = 9223372036854775807
## Every audit metric stays a JSON number.  Reject larger values instead of
## silently losing integer precision in common float64/JavaScript consumers.
const JSON_SAFE_INTEGER_MAX: int = 9007199254740991

const EXCLUSIONS: Array[String] = [
	"battle_outcome_generation",
	"hp_coin_inventory_or_prison_costs",
	"skeleton_product_loop",
	"economy_or_closed_loop_profit",
	"parameter_retuning",
	"human_or_product_acceptance",
]

const AUTHORED_SCHEDULE: String = (
	"crime.jailbreak@tile.qinghe.town:1,"
	+ "crime.murder@tile.qinghe.town:3,"
	+ "crime.robbery@tile.qinghe.town:5,"
	+ "crime.murder@tile.qinghe.town:7"
)

const SUMMARY_INT_KEYS: Array[String] = [
	"rolled_days",
	"triggered",
	"resolved",
	"wanted_points_auc",
	"law_heat_auc",
	"decay_wait_auc",
	"final_wanted_points",
	"final_law_heat",
	"final_last_crime_day",
]


func _initialize() -> void:
	var args := _parse_args(OS.get_cmdline_user_args())
	if not String(args.get("error", "")).is_empty():
		push_error("PursuitPolicyAuditRunner: %s" % String(args["error"]))
		quit(2)
		return
	if bool(args.get("help", false)):
		_print_usage()
		quit(0)
		return

	var audit: Variant = collect_audit(args["seed_start"], args["seed_count"], args["days"])
	if audit == null:
		quit(1)
		return
	var audit_doc: Dictionary = audit
	if not _write_json(String(args["out"]), audit_doc):
		quit(1)
		return
	quit(0)


## Load the real authored crime catalog and turn the fixed audit schedule into
## typed ClCrimeEvent objects through the existing CrimeSim parser.  No gameplay
## values are copied into this runner.
static func load_authored_fixture(days: int) -> Variant:
	if days < 7:
		push_error("PursuitPolicyAuditRunner.load_authored_fixture: days must be >= 7")
		return null
	var defs_v: Variant = CRIME_SIM_RUNNER._load_crime_defs()
	if defs_v == null or typeof(defs_v) != TYPE_DICTIONARY:
		push_error("PursuitPolicyAuditRunner.load_authored_fixture: authored crime catalog failed to load")
		return null
	var crime_defs: Dictionary = defs_v
	var parsed_v: Variant = CRIME_SIM_RUNNER._parse_crimes(AUTHORED_SCHEDULE, crime_defs, days)
	if parsed_v == null or typeof(parsed_v) != TYPE_DICTIONARY:
		push_error("PursuitPolicyAuditRunner.load_authored_fixture: authored schedule failed to parse")
		return null
	var parsed: Dictionary = parsed_v
	var parsed_events: Array = parsed.get("events", [])
	if parsed_events.size() != 4:
		push_error("PursuitPolicyAuditRunner.load_authored_fixture: expected 4 schedule events, got %d" % parsed_events.size())
		return null
	# CrimeSim's CLI parser intentionally leaves the event snapshot field at its
	# default.  This audit publishes events as evidence, so rebuild each typed
	# event with the actual authored wanted_delta required by CrimeEvent's contract.
	var events: Array = []
	for event_v in parsed_events:
		if not (event_v is ClCrimeEvent):
			push_error("PursuitPolicyAuditRunner.load_authored_fixture: parser returned a non-ClCrimeEvent")
			return null
		var parsed_event: ClCrimeEvent = event_v
		if not crime_defs.has(parsed_event.crime_id) or not (crime_defs[parsed_event.crime_id] is ClCrimeDef):
			push_error("PursuitPolicyAuditRunner.load_authored_fixture: missing authored def '%s'" % parsed_event.crime_id)
			return null
		var event_dict := parsed_event.to_dict()
		event_dict["wanted_delta"] = (crime_defs[parsed_event.crime_id] as ClCrimeDef).wanted_delta
		var normalized := ClCrimeEvent.from_dict(event_dict)
		if normalized == null:
			push_error("PursuitPolicyAuditRunner.load_authored_fixture: event snapshot normalization failed")
			return null
		events.append(normalized)
	var initial_state: Dictionary = CRIME_SIM_RUNNER._build_initial_state(events, PLAYER_TILE)
	if StateHash.of(initial_state).is_empty():
		push_error("PursuitPolicyAuditRunner.load_authored_fixture: initial state is not canonical")
		return null
	return {
		"crime_defs": crime_defs,
		"events": events,
		"initial_state": initial_state,
		"schedule": AUTHORED_SCHEDULE,
	}


## Run one fixed policy for one seed.  Day order is deliberately explicit:
## advance -> authored commits -> roll -> resolve triggered pursuit -> law decay.
## A later product loop may schedule these seams differently; this audit does not
## claim to be that product loop.
static func run_policy(
	world_seed: int,
	days: int,
	policy: String,
	events: Array,
	crime_defs: Dictionary,
) -> Variant:
	if days < 1:
		push_error("PursuitPolicyAuditRunner.run_policy: days must be positive")
		return null
	if days > JSON_SAFE_INTEGER_MAX:
		push_error("PursuitPolicyAuditRunner.run_policy: days exceed the JSON-safe integer range")
		return null
	if not POLICIES.has(policy):
		push_error("PursuitPolicyAuditRunner.run_policy: policy must be escape or lose, got '%s'" % policy)
		return null
	if events.is_empty():
		push_error("PursuitPolicyAuditRunner.run_policy: events must not be empty")
		return null
	if crime_defs.is_empty():
		push_error("PursuitPolicyAuditRunner.run_policy: crime_defs must not be empty")
		return null

	var by_day: Dictionary = {}
	for event_v in events:
		if not (event_v is ClCrimeEvent):
			push_error("PursuitPolicyAuditRunner.run_policy: events must contain ClCrimeEvent values")
			return null
		var event: ClCrimeEvent = event_v
		if event.day < 1 or event.day > days:
			push_error("PursuitPolicyAuditRunner.run_policy: event %s day %d is outside 1..%d" % [event.instance_id, event.day, days])
			return null
		if not crime_defs.has(event.crime_id) or not (crime_defs[event.crime_id] is ClCrimeDef):
			push_error("PursuitPolicyAuditRunner.run_policy: crime '%s' is missing from authored defs" % event.crime_id)
			return null
		if not by_day.has(event.day):
			by_day[event.day] = []
		(by_day[event.day] as Array).append(event)

	var state: Dictionary = CRIME_SIM_RUNNER._build_initial_state(events, PLAYER_TILE)
	var rng := RngService.new(world_seed)
	var timeline: Array = []
	var rolled_days := 0
	var triggered_count := 0
	var resolved_count := 0
	var wanted_points_auc := 0
	var law_heat_auc := 0
	var decay_wait_auc := 0

	for day in range(1, days + 1):
		var advanced_v: Variant = _advance_to_day(state, day)
		if advanced_v == null:
			return null
		state = advanced_v

		if by_day.has(day):
			for event_v in (by_day[day] as Array):
				var commit_v: Variant = ClCrimeLedger.commit(state, event_v as ClCrimeEvent, crime_defs)
				var committed_v: Variant = _apply_deltas(state, commit_v, "commit day %d" % day)
				if committed_v == null:
					return null
				state = committed_v

		var cursor_before: Variant = rng.snapshot_cursors().get("crime", null)
		var intent_v: Variant = ClLawSim.roll_pursuit(state, rng)
		if intent_v == null or typeof(intent_v) != TYPE_DICTIONARY:
			push_error("PursuitPolicyAuditRunner.run_policy: roll_pursuit failed on day %d" % day)
			return null
		var cursor_after: Variant = rng.snapshot_cursors().get("crime", null)
		var rolled: bool = cursor_before != cursor_after
		var intent: Dictionary = intent_v
		var triggered: bool = not intent.is_empty()
		var resolved := false
		if rolled:
			var rolled_next: Variant = _checked_metric_add(rolled_days, 1, "rolled_days")
			if rolled_next == null:
				return null
			rolled_days = rolled_next
		if triggered:
			var triggered_next: Variant = _checked_metric_add(triggered_count, 1, "triggered")
			if triggered_next == null:
				return null
			triggered_count = triggered_next
			var tile_id := String(intent.get("tile_id", ""))
			if tile_id.is_empty():
				push_error("PursuitPolicyAuditRunner.run_policy: triggered intent lacks tile_id on day %d" % day)
				return null
			var pursuit_v: Variant = ClLawSim.resolve_pursuit(state, policy, tile_id)
			var resolved_state_v: Variant = _apply_deltas(state, pursuit_v, "resolve pursuit day %d" % day)
			if resolved_state_v == null:
				return null
			state = resolved_state_v
			resolved = true
			var resolved_next: Variant = _checked_metric_add(resolved_count, 1, "resolved")
			if resolved_next == null:
				return null
			resolved_count = resolved_next

		var decay_v: Variant = ClLawSim.day_tick(state, rng)
		var decayed_state_v: Variant = _apply_deltas(state, decay_v, "law decay day %d" % day)
		if decayed_state_v == null:
			return null
		state = decayed_state_v

		var row_v: Variant = _timeline_row(state, day, rolled, triggered, resolved)
		if row_v == null:
			return null
		var row: Dictionary = row_v
		timeline.append(row)
		var wanted_auc_next: Variant = _checked_metric_add(
			wanted_points_auc, int(row["wanted_points"]), "wanted_points_auc")
		if wanted_auc_next == null:
			return null
		wanted_points_auc = wanted_auc_next
		var heat_auc_next: Variant = _checked_metric_add(
			law_heat_auc, int(row["law_heat"]), "law_heat_auc")
		if heat_auc_next == null:
			return null
		law_heat_auc = heat_auc_next
		var wait_auc_next: Variant = _checked_metric_add(
			decay_wait_auc, int(row["decay_wait_days"]), "decay_wait_auc")
		if wait_auc_next == null:
			return null
		decay_wait_auc = wait_auc_next

	if timeline.size() != days or triggered_count != resolved_count:
		push_error("PursuitPolicyAuditRunner.run_policy: incomplete timeline or unresolved pursuit")
		return null
	var last: Dictionary = timeline[-1]
	var final_hash := StateHash.of(state)
	if final_hash.is_empty():
		push_error("PursuitPolicyAuditRunner.run_policy: final state is not canonical")
		return null
	var cursors_v: Variant = _encode_cursors(rng.snapshot_cursors())
	if cursors_v == null:
		return null

	return {
		"seed": str(world_seed),
		"days": days,
		"policy": policy,
		"timeline": timeline,
		"summary": {
			"rolled_days": rolled_days,
			"triggered": triggered_count,
			"resolved": resolved_count,
			"wanted_points_auc": wanted_points_auc,
			"law_heat_auc": law_heat_auc,
			"decay_wait_auc": decay_wait_auc,
			"final_wanted_points": int(last["wanted_points"]),
			"final_wanted_tier": String(last["wanted_tier"]),
			"final_law_heat": int(last["law_heat"]),
			"final_last_crime_day": int(last["last_crime_day"]),
		},
		"rng_cursors": cursors_v,
		"final_state_hash": final_hash,
	}


## Collect the paired seed window twice.  The two policy arms start from the same
## seed, but policy-driven state changes alter later chance gates and therefore
## later cursor consumption; post-divergence events are not event-paired.
static func collect_audit(seed_start: int, seed_count: int, days: int) -> Variant:
	if seed_count < 1:
		push_error("PursuitPolicyAuditRunner.collect_audit: seed_count must be positive")
		return null
	if seed_count > JSON_SAFE_INTEGER_MAX:
		push_error("PursuitPolicyAuditRunner.collect_audit: seed_count exceeds the JSON-safe integer range")
		return null
	if days < 7:
		push_error("PursuitPolicyAuditRunner.collect_audit: days must be >= 7")
		return null
	if days > JSON_SAFE_INTEGER_MAX:
		push_error("PursuitPolicyAuditRunner.collect_audit: days exceed the JSON-safe integer range")
		return null
	if seed_start > INT64_MAX - (seed_count - 1):
		push_error("PursuitPolicyAuditRunner.collect_audit: seed window overflows int64")
		return null
	var fixture_v: Variant = load_authored_fixture(days)
	if fixture_v == null:
		return null
	var fixture: Dictionary = fixture_v
	var first_v: Variant = _collect_once(seed_start, seed_count, days, fixture)
	if first_v == null:
		return null
	var second_v: Variant = _collect_once(seed_start, seed_count, days, fixture)
	if second_v == null:
		return null
	var first: Dictionary = first_v
	var second: Dictionary = second_v
	if not _require_identical_reruns(first, second):
		return null
	return {
		"schema_version": 1,
		"audit_id": AUDIT_ID,
		"evidence_scope": EVIDENCE_SCOPE,
		"comparison_scope": COMPARISON_SCOPE,
		"exclusions": EXCLUSIONS.duplicate(),
		"fixture": _fixture_projection(fixture),
		"seed_start": str(seed_start),
		"seed_count": seed_count,
		"days": days,
		"policies": first["policies"],
		"comparison": first["comparison"],
		"determinism": {"rerun_identical": true},
	}


static func _collect_once(seed_start: int, seed_count: int, days: int, fixture: Dictionary) -> Variant:
	var policy_docs: Dictionary = {}
	for policy in POLICIES:
		var runs: Array = []
		for offset in seed_count:
			var run_v: Variant = run_policy(
				seed_start + offset,
				days,
				policy,
				fixture["events"],
				fixture["crime_defs"])
			if run_v == null:
				return null
			runs.append(run_v)
		var aggregate_v: Variant = _aggregate_runs(runs, days)
		if aggregate_v == null:
			return null
		policy_docs[policy] = aggregate_v

	var escape_aggregate: Dictionary = (policy_docs[POLICY_ESCAPE] as Dictionary)["aggregate"]
	var lose_aggregate: Dictionary = (policy_docs[POLICY_LOSE] as Dictionary)["aggregate"]
	var deltas: Dictionary = {}
	for key in SUMMARY_INT_KEYS:
		deltas[key] = int(lose_aggregate[key]) - int(escape_aggregate[key])
	return {
		"policies": policy_docs,
		"comparison": {"lose_minus_escape": deltas},
	}


static func _aggregate_runs(runs: Array, days: int) -> Variant:
	if runs.is_empty():
		push_error("PursuitPolicyAuditRunner._aggregate_runs: runs must not be empty")
		return null
	var aggregate: Dictionary = {"seed_count": runs.size()}
	for key in SUMMARY_INT_KEYS:
		aggregate[key] = 0
	var tier_counts: Dictionary = {}
	var daily_curve: Array = []
	for day in range(1, days + 1):
		daily_curve.append({
			"day": day,
			"wanted_points_sum": 0,
			"law_heat_sum": 0,
			"decay_wait_days_sum": 0,
			"rolled": 0,
			"triggered": 0,
			"resolved": 0,
			"wanted_tier_counts": {},
		})
	var per_seed: Array = []

	for run_v in runs:
		if typeof(run_v) != TYPE_DICTIONARY:
			push_error("PursuitPolicyAuditRunner._aggregate_runs: run must be a Dictionary")
			return null
		var run: Dictionary = run_v
		var summary: Dictionary = run["summary"]
		if int(summary["triggered"]) != int(summary["resolved"]):
			push_error("PursuitPolicyAuditRunner._aggregate_runs: triggered/resolved mismatch")
			return null
		for key in SUMMARY_INT_KEYS:
			var aggregate_next: Variant = _checked_metric_add(
				int(aggregate[key]), int(summary[key]), "aggregate.%s" % key)
			if aggregate_next == null:
				return null
			aggregate[key] = aggregate_next
		var final_tier := String(summary["final_wanted_tier"])
		var tier_count_next: Variant = _checked_metric_add(
			int(tier_counts.get(final_tier, 0)), 1, "final_wanted_tier_counts.%s" % final_tier)
		if tier_count_next == null:
			return null
		tier_counts[final_tier] = tier_count_next

		var timeline: Array = run["timeline"]
		if timeline.size() != days:
			push_error("PursuitPolicyAuditRunner._aggregate_runs: timeline length mismatch")
			return null
		for index in days:
			var source: Dictionary = timeline[index]
			var row: Dictionary = daily_curve[index]
			for pair in [
				["wanted_points_sum", int(source["wanted_points"])],
				["law_heat_sum", int(source["law_heat"])],
				["decay_wait_days_sum", int(source["decay_wait_days"])],
				["rolled", 1 if bool(source["rolled"]) else 0],
				["triggered", 1 if bool(source["triggered"]) else 0],
				["resolved", 1 if bool(source["resolved"]) else 0],
			]:
				var row_next: Variant = _checked_metric_add(
					int(row[pair[0]]), int(pair[1]), "daily_curve.%s" % String(pair[0]))
				if row_next == null:
					return null
				row[pair[0]] = row_next
			var day_tiers: Dictionary = row["wanted_tier_counts"]
			var tier := String(source["wanted_tier"])
			var day_tier_next: Variant = _checked_metric_add(
				int(day_tiers.get(tier, 0)), 1, "daily_curve.wanted_tier_counts.%s" % tier)
			if day_tier_next == null:
				return null
			day_tiers[tier] = day_tier_next

		per_seed.append({
			"seed": String(run["seed"]),
			"summary": summary.duplicate(true),
			"rng_cursors": (run["rng_cursors"] as Dictionary).duplicate(true),
			"final_state_hash": String(run["final_state_hash"]),
		})

	aggregate["final_wanted_tier_counts"] = _sorted_int_dict(tier_counts)
	for row_v in daily_curve:
		var row: Dictionary = row_v
		row["wanted_tier_counts"] = _sorted_int_dict(row["wanted_tier_counts"])
	return {
		"aggregate": aggregate,
		"daily_curve": daily_curve,
		"per_seed": per_seed,
	}


static func _advance_to_day(state: Dictionary, day: int) -> Variant:
	var delta := WorldDelta.from_dict({
		"target_path": "current_day",
		"op": "set",
		"value": day,
		"source_system": SOURCE_SYSTEM,
		"reason": "advance_day",
	})
	if delta == null:
		push_error("PursuitPolicyAuditRunner._advance_to_day: delta construction failed")
		return null
	return _apply_deltas(state, [delta], "advance day %d" % day)


static func _apply_deltas(state: Dictionary, deltas_v: Variant, context: String) -> Variant:
	if typeof(deltas_v) != TYPE_ARRAY:
		push_error("PursuitPolicyAuditRunner: %s returned non-Array deltas" % context)
		return null
	var applied_v: Variant = Reducer.apply(state, deltas_v as Array)
	if applied_v == null or typeof(applied_v) != TYPE_DICTIONARY:
		push_error("PursuitPolicyAuditRunner: Reducer rejected %s" % context)
		return null
	return applied_v


static func _timeline_row(
	state: Dictionary,
	day: int,
	rolled: bool,
	triggered: bool,
	resolved: bool,
) -> Variant:
	var wanted_v: Variant = state.get("wanted", null)
	if typeof(wanted_v) != TYPE_DICTIONARY or not ClWantedState.is_valid(wanted_v):
		push_error("PursuitPolicyAuditRunner._timeline_row: wanted state is invalid on day %d" % day)
		return null
	var wanted: Dictionary = wanted_v
	var world_v: Variant = state.get("world", null)
	if typeof(world_v) != TYPE_DICTIONARY:
		push_error("PursuitPolicyAuditRunner._timeline_row: world is invalid on day %d" % day)
		return null
	var tiles_v: Variant = (world_v as Dictionary).get("tiles", null)
	if typeof(tiles_v) != TYPE_DICTIONARY or not (tiles_v as Dictionary).has(PLAYER_TILE):
		push_error("PursuitPolicyAuditRunner._timeline_row: player tile is missing on day %d" % day)
		return null
	var tile_v: Variant = (tiles_v as Dictionary)[PLAYER_TILE]
	if typeof(tile_v) != TYPE_DICTIONARY:
		push_error("PursuitPolicyAuditRunner._timeline_row: player tile is invalid on day %d" % day)
		return null
	var heat_v: Variant = (tile_v as Dictionary).get("law_heat", null)
	if typeof(heat_v) != TYPE_INT:
		push_error("PursuitPolicyAuditRunner._timeline_row: law_heat is not int on day %d" % day)
		return null
	var last_crime_day := int(wanted["last_crime_day"])
	var wanted_points := int(wanted["wanted_points"])
	var law_heat := int(heat_v)
	var decay_wait_days: int = maxi(0, last_crime_day + ClLawSim.WANTED_DECAY_GRACE_DAYS - day)
	for pair in [
		["day", day],
		["wanted_points", wanted_points],
		["law_heat", law_heat],
		["last_crime_day", last_crime_day],
		["decay_wait_days", decay_wait_days],
	]:
		if not _is_json_safe_nonnegative_int(int(pair[1])):
			push_error("PursuitPolicyAuditRunner._timeline_row: %s exceeds the JSON-safe nonnegative range" % String(pair[0]))
			return null
	return {
		"day": day,
		"wanted_points": wanted_points,
		"wanted_tier": String(wanted["wanted_tier"]),
		"law_heat": law_heat,
		"last_crime_day": last_crime_day,
		"decay_wait_days": decay_wait_days,
		"rolled": rolled,
		"triggered": triggered,
		"resolved": resolved,
	}


static func _encode_cursors(cursors: Dictionary) -> Variant:
	var names: Array = cursors.keys()
	names.sort()
	var out: Dictionary = {}
	for name_v in names:
		var name := String(name_v)
		if typeof(cursors[name_v]) != TYPE_INT:
			push_error("PursuitPolicyAuditRunner._encode_cursors: cursor '%s' must be int" % name)
			return null
		out[name] = str(int(cursors[name_v]))
	return out


## Determinism failure is a gate, not a publishable artifact.  Keeping this as a
## small static helper makes the fail-loud branch directly mutation-testable.
static func _require_identical_reruns(first: Dictionary, second: Dictionary) -> bool:
	if first != second:
		push_error("PursuitPolicyAuditRunner: internal rerun mismatch")
		return false
	return true


static func _is_json_safe_nonnegative_int(value: int) -> bool:
	return value >= 0 and value <= JSON_SAFE_INTEGER_MAX


static func _checked_metric_add(total: int, value: int, context: String) -> Variant:
	if not _is_json_safe_nonnegative_int(total) or not _is_json_safe_nonnegative_int(value):
		push_error("PursuitPolicyAuditRunner: %s operand exceeds the JSON-safe nonnegative range" % context)
		return null
	if total > JSON_SAFE_INTEGER_MAX - value:
		push_error("PursuitPolicyAuditRunner: %s sum exceeds the JSON-safe integer range" % context)
		return null
	return total + value


static func _fixture_projection(fixture: Dictionary) -> Dictionary:
	var referenced: Dictionary = {}
	var events: Array = []
	for event_v in (fixture["events"] as Array):
		var event: ClCrimeEvent = event_v
		referenced[event.crime_id] = true
		events.append(event.to_dict())
	var ids: Array = referenced.keys()
	ids.sort()
	var defs: Array = []
	for crime_id_v in ids:
		var crime_id := String(crime_id_v)
		defs.append((fixture["crime_defs"] as Dictionary)[crime_id].to_dict())
	return {
		"player_tile": PLAYER_TILE,
		"schedule_spec": String(fixture["schedule"]),
		"events": events,
		"authored_crime_defs": defs,
	}


static func _sorted_int_dict(values: Dictionary) -> Dictionary:
	var keys: Array = values.keys()
	keys.sort()
	var out: Dictionary = {}
	for key_v in keys:
		out[String(key_v)] = int(values[key_v])
	return out


static func _is_int64_decimal(value: String) -> bool:
	if not value.is_valid_int():
		return false
	var limit := "9223372036854775808" if value.begins_with("-") else "9223372036854775807"
	var digits := value.trim_prefix("+").trim_prefix("-").lstrip("0")
	if digits.is_empty():
		return true
	return digits.length() < limit.length() or (
		digits.length() == limit.length() and digits.casecmp_to(limit) <= 0
	)


static func _parse_args(argv: Array) -> Dictionary:
	var out := {
		"mode": false,
		"seed_start": DEFAULT_SEED_START,
		"seed_count": DEFAULT_SEED_COUNT,
		"days": DEFAULT_DAYS,
		"out": "",
		"help": false,
		"error": "",
	}
	var i := 0
	while i < argv.size():
		var arg := String(argv[i])
		match arg:
			MODE_FLAG:
				out["mode"] = true
				i += 1
			"--seed-start", "--seed-count", "--days", "--out":
				if i + 1 >= argv.size():
					out["error"] = "%s requires a value" % arg
					return out
				var value := String(argv[i + 1])
				i += 2
				if arg == "--out":
					out["out"] = value
				elif not _is_int64_decimal(value):
					out["error"] = "%s must be a signed int64 integer" % arg
					return out
				elif arg == "--seed-start":
					out["seed_start"] = value.to_int()
				elif arg == "--seed-count":
					out["seed_count"] = value.to_int()
				else:
					out["days"] = value.to_int()
			"--help", "-h":
				out["help"] = true
				i += 1
			_:
				out["error"] = "unknown argument '%s'" % arg
				return out
	if bool(out["help"]):
		return out
	if not bool(out["mode"]):
		out["error"] = "missing %s" % MODE_FLAG
	elif int(out["seed_count"]) < 1:
		out["error"] = "--seed-count must be positive"
	elif int(out["seed_count"]) > JSON_SAFE_INTEGER_MAX:
		out["error"] = "--seed-count exceeds the JSON-safe integer range"
	elif int(out["days"]) < 7:
		out["error"] = "--days must be at least 7 for the authored schedule"
	elif int(out["days"]) > JSON_SAFE_INTEGER_MAX:
		out["error"] = "--days exceeds the JSON-safe integer range"
	elif int(out["seed_start"]) > INT64_MAX - (int(out["seed_count"]) - 1):
		out["error"] = "seed window overflows int64"
	elif String(out["out"]).is_empty():
		out["error"] = "missing --out <abs.json>"
	return out


static func _write_json(path: String, doc: Dictionary) -> bool:
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		push_error("PursuitPolicyAuditRunner: cannot write '%s'" % path)
		return false
	file.store_string(JSON.stringify(doc, "\t") + "\n")
	return true


static func _print_usage() -> void:
	print("Usage: --pursuit-policy-audit --seed-start N --seed-count N --days N --out <abs.json>")
