extends GutTest
## Focused contract tests for the finite-horizon pursuit-policy audit.
##
## The audit compares only the law-pressure consequences already implemented by
## crime_law_lab. It must not grow battle, prison, inventory, economy, or product
## acceptance claims around those measurements.

const RUNNER := preload("res://labs/crime_law_lab/sim/pursuit_policy_audit_runner.gd")

const PLAYER_TILE: String = "tile.qinghe.town"
const SCHEDULE: String = (
	"crime.jailbreak@tile.qinghe.town:1,"
	+ "crime.murder@tile.qinghe.town:3,"
	+ "crime.robbery@tile.qinghe.town:5,"
	+ "crime.murder@tile.qinghe.town:7"
)
const EXCLUSIONS: Array = [
	"battle_outcome_generation",
	"hp_coin_inventory_or_prison_costs",
	"skeleton_product_loop",
	"economy_or_closed_loop_profit",
	"parameter_retuning",
	"human_or_product_acceptance",
]


func test_load_authored_fixture_uses_typed_defs_events_and_real_schedule() -> void:
	var fixture_v: Variant = RUNNER.load_authored_fixture(7)
	assert_not_null(fixture_v)
	if fixture_v == null:
		return
	var fixture: Dictionary = fixture_v
	_assert_exact_keys(fixture, ["crime_defs", "events", "initial_state", "schedule"], "fixture")
	assert_eq(fixture["schedule"], SCHEDULE)

	var events: Array = fixture["events"]
	assert_eq(events.size(), 4)
	assert_eq(_event_field(events, "instance_id"), [
		"crime#000001", "crime#000002", "crime#000003", "crime#000004",
	])
	assert_eq(_event_field(events, "crime_id"), [
		"crime.jailbreak", "crime.murder", "crime.robbery", "crime.murder",
	])
	assert_eq(_event_int_field(events, "day"), [1, 3, 5, 7])
	assert_eq(_event_int_field(events, "wanted_delta"), [150, 100, 50, 100],
		"CrimeEvent snapshot must match the authored CrimeDef used by the Ledger")
	for event_v in events:
		assert_true(event_v is ClCrimeEvent, "authored schedule must be parsed into ClCrimeEvent")

	var defs: Dictionary = fixture["crime_defs"]
	for crime_id in ["crime.jailbreak", "crime.murder", "crime.robbery"]:
		assert_true(defs.has(crime_id), "referenced CrimeDef must be loaded: %s" % crime_id)
		assert_true(defs[crime_id] is ClCrimeDef, "catalog values must be typed ClCrimeDef")

	var state: Dictionary = fixture["initial_state"]
	_assert_exact_keys(state, ["current_day", "player_tile", "wanted", "world"], "initial_state")
	assert_eq(state["current_day"], 0)
	assert_eq(state["player_tile"], PLAYER_TILE)
	assert_eq(((state["world"] as Dictionary)["tiles"] as Dictionary).keys(), [PLAYER_TILE])
	assert_eq(((state["world"] as Dictionary)["tiles"] as Dictionary)[PLAYER_TILE], {"law_heat": 0})
	assert_true(ClWantedState.is_valid(state["wanted"]))


func test_run_policy_is_exactly_deterministic_and_has_stable_shape() -> void:
	var fixture: Dictionary = RUNNER.load_authored_fixture(7)
	var before_events: Array = _event_dicts(fixture["events"])
	var before_defs: Array = _def_dicts(fixture["crime_defs"])
	var first_v: Variant = RUNNER.run_policy(100, 7, "escape", fixture["events"], fixture["crime_defs"])
	var second_v: Variant = RUNNER.run_policy(100, 7, "escape", fixture["events"], fixture["crime_defs"])
	assert_not_null(first_v)
	assert_not_null(second_v)
	if first_v == null or second_v == null:
		return
	var first: Dictionary = first_v
	assert_eq(first, second_v, "same seed, horizon, policy, events, and defs must replay exactly")
	_assert_run_shape(first, 7)
	assert_eq(first["seed"], "100")
	assert_eq(first["policy"], "escape")
	assert_eq(_event_dicts(fixture["events"]), before_events, "run_policy must not mutate events")
	assert_eq(_def_dicts(fixture["crime_defs"]), before_defs, "run_policy must not mutate CrimeDefs")


func test_escape_and_lose_take_distinct_existing_resolution_branches() -> void:
	var fixture: Dictionary = RUNNER.load_authored_fixture(7)
	var first_event: Array = [(fixture["events"] as Array)[0]]
	# crime seed 100 has first roll 416. Jailbreak produces wanted/5000 heat,
	# so the existing wanted chance 1500 triggers exactly once on day 1.
	var escape_v: Variant = RUNNER.run_policy(100, 1, "escape", first_event, fixture["crime_defs"])
	var lose_v: Variant = RUNNER.run_policy(100, 1, "lose", first_event, fixture["crime_defs"])
	assert_not_null(escape_v)
	assert_not_null(lose_v)
	if escape_v == null or lose_v == null:
		return
	var escape_summary: Dictionary = (escape_v as Dictionary)["summary"]
	var lose_summary: Dictionary = (lose_v as Dictionary)["summary"]
	for summary in [escape_summary, lose_summary]:
		assert_eq(summary["rolled_days"], 1)
		assert_eq(summary["triggered"], 1)
		assert_eq(summary["resolved"], 1, "every triggered pursuit must use the selected policy once")

	assert_eq(escape_summary["final_wanted_points"], 140, "escape applies existing -10 relief")
	assert_eq(escape_summary["final_wanted_tier"], "wanted")
	assert_eq(escape_summary["final_law_heat"], 3000, "escape applies existing -2000 heat relief")
	assert_eq(lose_summary["final_wanted_points"], 50, "capture applies existing -100 clearance")
	assert_eq(lose_summary["final_wanted_tier"], "suspect")
	assert_eq(lose_summary["final_law_heat"], 4000, "capture applies only existing -1000 heat relief")
	assert_ne(escape_v, lose_v, "policy selection must affect the real state trajectory")


func test_timeline_and_summary_auc_accounting_reconcile_exactly() -> void:
	var fixture: Dictionary = RUNNER.load_authored_fixture(30)
	var run: Dictionary = RUNNER.run_policy(100, 30, "lose", fixture["events"], fixture["crime_defs"])
	var timeline: Array = run["timeline"]
	var summary: Dictionary = run["summary"]
	var rolled_days := 0
	var triggered := 0
	var resolved := 0
	var wanted_auc := 0
	var heat_auc := 0
	var decay_wait_auc := 0
	for row_v in timeline:
		var row: Dictionary = row_v
		rolled_days += 1 if bool(row["rolled"]) else 0
		triggered += 1 if bool(row["triggered"]) else 0
		resolved += 1 if bool(row["resolved"]) else 0
		wanted_auc += int(row["wanted_points"])
		heat_auc += int(row["law_heat"])
		decay_wait_auc += int(row["decay_wait_days"])
	assert_eq(summary["rolled_days"], rolled_days)
	assert_eq(summary["triggered"], triggered)
	assert_eq(summary["resolved"], resolved)
	assert_eq(summary["wanted_points_auc"], wanted_auc)
	assert_eq(summary["law_heat_auc"], heat_auc)
	assert_eq(summary["decay_wait_auc"], decay_wait_auc)
	var final_row: Dictionary = timeline[-1]
	assert_eq(summary["final_wanted_points"], final_row["wanted_points"])
	assert_eq(summary["final_wanted_tier"], final_row["wanted_tier"])
	assert_eq(summary["final_law_heat"], final_row["law_heat"])
	assert_eq(summary["final_last_crime_day"], final_row["last_crime_day"])


func test_run_seed_and_rng_cursor_are_lossless_decimal_strings() -> void:
	var fixture: Dictionary = RUNNER.load_authored_fixture(7)
	var large_seed: int = 9007199254740993
	var run_v: Variant = RUNNER.run_policy(
		large_seed, 7, "escape", fixture["events"], fixture["crime_defs"])
	assert_not_null(run_v)
	if run_v == null:
		return
	var run: Dictionary = run_v
	assert_typeof(run["seed"], TYPE_STRING)
	assert_eq(run["seed"], "9007199254740993", "seed must remain exact beyond 2^53")
	var cursors: Dictionary = run["rng_cursors"]
	_assert_exact_keys(cursors, ["crime"], "run rng_cursors")
	assert_typeof(cursors["crime"], TYPE_STRING)
	assert_true(String(cursors["crime"]).is_valid_int(), "cursor must be a signed decimal int64 string")


func test_internal_rerun_mismatch_is_a_fail_loud_gate() -> void:
	assert_true(RUNNER._require_identical_reruns({"x": 1}, {"x": 1}))
	assert_false(RUNNER._require_identical_reruns({"x": 1}, {"x": 2}),
		"a mismatch must stop collection instead of publishing a false artifact")
	assert_push_error("internal rerun mismatch")


func test_public_run_rejects_metrics_outside_the_json_safe_integer_range() -> void:
	var fixture: Dictionary = RUNNER.load_authored_fixture(7)
	var huge_value: int = RUNNER.JSON_SAFE_INTEGER_MAX + 1
	var def_dict := ((fixture["crime_defs"] as Dictionary)["crime.theft"] as ClCrimeDef).to_dict()
	def_dict["wanted_delta"] = huge_value
	def_dict["law_heat_delta"] = 0
	def_dict["bounty_delta"] = 0
	var huge_def := ClCrimeDef.from_dict(def_dict)
	assert_not_null(huge_def)

	var event_dict := ((fixture["events"] as Array)[0] as ClCrimeEvent).to_dict()
	event_dict["crime_id"] = "crime.theft"
	event_dict["wanted_delta"] = huge_value
	var huge_event := ClCrimeEvent.from_dict(event_dict)
	assert_not_null(huge_event)
	if huge_def == null or huge_event == null:
		return
	assert_null(RUNNER.run_policy(1, 1, "escape", [huge_event], {"crime.theft": huge_def}),
		"JSON number metrics above 2^53 must be rejected instead of rounded by downstream consumers")
	assert_push_error("wanted_points exceeds")


func test_checked_metric_add_rejects_a_json_safe_operand_sum_overflow() -> void:
	assert_null(
		RUNNER._checked_metric_add(RUNNER.JSON_SAFE_INTEGER_MAX, 1, "auc_probe"),
		"individually safe operands must still fail when their sum exceeds 2^53 - 1")
	assert_push_error("auc_probe sum exceeds the JSON-safe integer range")


func test_collect_scope_exclusions_and_fixture_are_exact_and_json_safe() -> void:
	var large_seed: int = 9007199254740993
	var audit_v: Variant = RUNNER.collect_audit(large_seed, 2, 7)
	assert_not_null(audit_v)
	if audit_v == null:
		return
	var audit: Dictionary = audit_v
	_assert_exact_keys(audit, [
		"schema_version", "audit_id", "evidence_scope", "comparison_scope", "exclusions",
		"fixture", "seed_start", "seed_count", "days", "policies", "comparison", "determinism",
	], "collect_audit")
	assert_eq(audit["evidence_scope"], "finite_horizon_law_pressure_policy_audit")
	assert_eq(audit["comparison_scope"], "paired_seed_not_event_paired_after_state_divergence")
	assert_eq(audit["exclusions"], EXCLUSIONS)
	assert_typeof(audit["seed_start"], TYPE_STRING)
	assert_eq(audit["seed_start"], "9007199254740993")
	assert_eq(audit["seed_count"], 2)
	assert_eq(audit["days"], 7)

	var fixture: Dictionary = audit["fixture"]
	_assert_exact_keys(fixture, [
		"player_tile", "schedule_spec", "events", "authored_crime_defs",
	], "collect fixture")
	assert_eq(fixture["player_tile"], PLAYER_TILE)
	assert_eq(fixture["schedule_spec"], SCHEDULE)
	assert_eq(_dict_field(fixture["events"], "crime_id"), [
		"crime.jailbreak", "crime.murder", "crime.robbery", "crime.murder",
	])
	assert_eq(_dict_field(fixture["authored_crime_defs"], "id"), [
		"crime.jailbreak", "crime.murder", "crime.robbery",
	], "referenced CrimeDefs must be unique and id-sorted")
	_assert_json_safe(fixture, "fixture")


func test_collect_reruns_internally_and_keeps_paired_seed_rows_stable() -> void:
	var first_v: Variant = RUNNER.collect_audit(1, 3, 7)
	var second_v: Variant = RUNNER.collect_audit(1, 3, 7)
	assert_not_null(first_v)
	assert_not_null(second_v)
	if first_v == null or second_v == null:
		return
	var first: Dictionary = first_v
	assert_eq(first, second_v, "complete audit must be deterministic across external reruns")
	assert_eq(first["determinism"], {"rerun_identical": true})
	var policies: Dictionary = first["policies"]
	_assert_exact_keys(policies, ["escape", "lose"], "policies")
	for policy in ["escape", "lose"]:
		var policy_doc: Dictionary = policies[policy]
		_assert_exact_keys(policy_doc, ["aggregate", "daily_curve", "per_seed"], "%s policy" % policy)
		assert_eq((policy_doc["daily_curve"] as Array).size(), 7)
		assert_eq((policy_doc["per_seed"] as Array).size(), 3)
		assert_eq(_dict_field(policy_doc["per_seed"], "seed"), ["1", "2", "3"])
	assert_eq(
		_dict_field((policies["escape"] as Dictionary)["per_seed"], "seed"),
		_dict_field((policies["lose"] as Dictionary)["per_seed"], "seed"),
		"policies are paired by seed, not by post-divergence pursuit events")


func test_collect_comparison_is_raw_lose_minus_escape_accounting() -> void:
	var audit: Dictionary = RUNNER.collect_audit(1, 4, 30)
	var policies: Dictionary = audit["policies"]
	var comparison: Dictionary = audit["comparison"]
	_assert_exact_keys(comparison, ["lose_minus_escape"], "comparison")
	var deltas: Dictionary = comparison["lose_minus_escape"]
	assert_false(deltas.is_empty(), "comparison must expose raw metric deltas")
	var escape_aggregate: Dictionary = (policies["escape"] as Dictionary)["aggregate"]
	var lose_aggregate: Dictionary = (policies["lose"] as Dictionary)["aggregate"]
	for metric_v in deltas.keys():
		var metric := String(metric_v)
		assert_true(escape_aggregate.has(metric), "escape aggregate missing comparison metric %s" % metric)
		assert_true(lose_aggregate.has(metric), "lose aggregate missing comparison metric %s" % metric)
		if escape_aggregate.has(metric) and lose_aggregate.has(metric):
			assert_eq(int(deltas[metric]),
				int(lose_aggregate[metric]) - int(escape_aggregate[metric]),
				"%s must be raw lose minus escape" % metric)


func test_invalid_public_inputs_fail_loudly_without_partial_results() -> void:
	var fixture: Dictionary = RUNNER.load_authored_fixture(7)
	assert_null(RUNNER.run_policy(1, 0, "escape", fixture["events"], fixture["crime_defs"]))
	assert_push_error("days")
	assert_null(RUNNER.run_policy(1, 7, "surrender", fixture["events"], fixture["crime_defs"]))
	assert_push_error("policy")
	assert_null(RUNNER.run_policy(1, 7, "escape", [{}], fixture["crime_defs"]))
	assert_push_error("ClCrimeEvent")
	assert_null(RUNNER.collect_audit(1, 0, 7))
	assert_push_error("seed_count")
	assert_null(RUNNER.collect_audit(1, 1, 6))
	assert_push_error("days")


func test_parse_args_preserves_large_seed_and_rejects_invalid_cli_shapes() -> void:
	var parsed: Dictionary = RUNNER._parse_args([
		"--pursuit-policy-audit", "--seed-start", "9007199254740993",
		"--seed-count", "2", "--days", "7", "--out", "C:/tmp/pursuit.json",
	])
	_assert_exact_keys(parsed, [
		"mode", "seed_start", "seed_count", "days", "out", "help", "error",
	], "parsed args")
	assert_eq(parsed["error"], "")
	assert_eq(parsed["seed_start"], 9007199254740993)
	assert_eq(parsed["seed_count"], 2)
	assert_eq(parsed["days"], 7)
	assert_eq(parsed["out"], "C:/tmp/pursuit.json")
	assert_eq(RUNNER._parse_args(["--help"])["error"], "")
	assert_ne(RUNNER._parse_args(["--pursuit-policy-audit", "--seed-count", "0", "--out", "x"])["error"], "")
	assert_ne(RUNNER._parse_args(["--pursuit-policy-audit", "--days", "6", "--out", "x"])["error"], "")
	assert_ne(RUNNER._parse_args(["--seed-count", "1", "--out", "x"])["error"], "")


func test_cli_rejects_raw_int64_overflow_before_conversion() -> void:
	for flag in ["--seed-start", "--seed-count", "--days"]:
		for raw in ["9223372036854775808", "-9223372036854775809", "99999999999999999999",
				"+0009223372036854775808", "-0009223372036854775809"]:
			var parsed: Dictionary = RUNNER._parse_args([
				"--pursuit-policy-audit", "--seed-count", "1", "--days", "7",
				flag, raw, "--out", "C:/tmp/pursuit.json",
			])
			assert_eq(parsed["error"], "%s must be a signed int64 integer" % flag,
				"reject %s %s without clamping or wrapping" % [flag, raw])


func test_cli_accepts_exact_int64_endpoints_and_zero_padded_seeds() -> void:
	for pair in [
		["9223372036854775807", 9223372036854775807],
		["-9223372036854775808", -9223372036854775807 - 1],
		["+0009223372036854775807", 9223372036854775807],
		["-0009223372036854775808", -9223372036854775807 - 1],
		["000000000000000000000000001", 1], ["-0000000000000000000000", 0],
	]:
		var parsed: Dictionary = RUNNER._parse_args([
			"--pursuit-policy-audit", "--seed-start", pair[0],
			"--seed-count", "1", "--days", "7", "--out", "C:/tmp/pursuit.json",
		])
		assert_eq(parsed["error"], "", "valid signed int64 spelling remains accepted")
		assert_eq(parsed["seed_start"], pair[1], "preserve the exact requested seed")


func _assert_run_shape(run: Dictionary, days: int) -> void:
	_assert_exact_keys(run, [
		"seed", "days", "policy", "timeline", "summary", "rng_cursors", "final_state_hash",
	], "run_policy")
	assert_typeof(run["seed"], TYPE_STRING)
	assert_eq(run["days"], days)
	assert_eq((run["timeline"] as Array).size(), days)
	for row_v in run["timeline"] as Array:
		_assert_exact_keys(row_v, [
			"day", "wanted_points", "wanted_tier", "law_heat", "last_crime_day",
			"decay_wait_days", "rolled", "triggered", "resolved",
		], "timeline row")
	_assert_exact_keys(run["summary"], [
		"rolled_days", "triggered", "resolved", "wanted_points_auc", "law_heat_auc",
		"decay_wait_auc", "final_wanted_points", "final_wanted_tier", "final_law_heat",
		"final_last_crime_day",
	], "run summary")
	assert_eq(String(run["final_state_hash"]).length(), 64)


func _assert_exact_keys(value: Variant, expected: Array, context: String) -> void:
	assert_typeof(value, TYPE_DICTIONARY, "%s must be a Dictionary" % context)
	if typeof(value) != TYPE_DICTIONARY:
		return
	var actual: Array = (value as Dictionary).keys()
	actual.sort()
	var want: Array = expected.duplicate()
	want.sort()
	assert_eq(actual, want, "%s exact keys" % context)


func _assert_json_safe(value: Variant, path: String) -> void:
	match typeof(value):
		TYPE_NIL, TYPE_BOOL, TYPE_INT, TYPE_FLOAT, TYPE_STRING:
			pass
		TYPE_ARRAY:
			for i in (value as Array).size():
				_assert_json_safe((value as Array)[i], "%s[%d]" % [path, i])
		TYPE_DICTIONARY:
			for key_v in (value as Dictionary).keys():
				assert_typeof(key_v, TYPE_STRING, "%s JSON object key" % path)
				_assert_json_safe((value as Dictionary)[key_v], "%s.%s" % [path, String(key_v)])
		_:
			assert_true(false, "%s contains non-JSON-safe Variant type %d" % [path, typeof(value)])


static func _event_dicts(events: Array) -> Array:
	var out: Array = []
	for event_v in events:
		out.append((event_v as ClCrimeEvent).to_dict())
	return out


static func _def_dicts(defs: Dictionary) -> Array:
	var ids: Array = defs.keys()
	ids.sort()
	var out: Array = []
	for crime_id in ids:
		out.append((defs[crime_id] as ClCrimeDef).to_dict())
	return out


static func _event_field(events: Array, field: String) -> Array:
	var out: Array = []
	for event_v in events:
		out.append((event_v as ClCrimeEvent).get(field))
	return out


static func _event_int_field(events: Array, field: String) -> Array:
	var out: Array = []
	for event_v in events:
		out.append(int((event_v as ClCrimeEvent).get(field)))
	return out


static func _dict_field(rows: Variant, field: String) -> Array:
	var out: Array = []
	for row_v in rows as Array:
		out.append((row_v as Dictionary)[field])
	return out
