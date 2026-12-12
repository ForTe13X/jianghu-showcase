extends GutTest
## `LootSupplyAuditRunner` focused contract tests. This audit is deliberately
## open-loop: it measures one authored loot-table attempt and never upgrades
## those facts into scarcity, settlement, player-policy, or net-profit claims.

const RUNNER := preload("res://labs/loot_lab/sim/loot_supply_audit_runner.gd")

const ID_A: String = "item.consumable.audit_a"
const ID_B: String = "item.consumable.audit_b"
const ID_G: String = "item.consumable.audit_guaranteed"
const TABLE_ID: String = "loot.audit.weighted"

const TOP_KEYS := [
	"attempts", "audit_id", "catalog", "determinism", "exclusions",
	"rng_cursors", "schema_version", "scope", "seed", "tables",
]
const TABLE_KEYS := [
	"display_name", "guaranteed", "guaranteed_classification", "observed",
	"rng_cursors", "roll_count", "table_id", "total_weight", "weighted_entries",
]
const OBSERVED_KEYS := [
	"attempts", "attempts_with_illegal", "attempts_with_recovery",
	"guaranteed_item_count", "illegal_item_count", "item_counts",
	"random_draw_count", "recovery_item_count", "total_item_count",
]
const EXCLUSIONS := [
	"closed_loop_economics",
	"finite_or_infinite_supply",
	"inventory_or_market_settlement",
	"multi_day_regeneration",
	"net_yield_or_profit",
	"player_policy",
	"travel_or_combat_cost",
]


func _sorted_keys(value: Dictionary) -> Array:
	var keys: Array = value.keys()
	keys.sort()
	return keys


func _item(item_id: String, recovery: bool = false, illegal: bool = false) -> LtItemDef:
	var raw := {
		"id": item_id,
		"display_name": item_id,
		"item_type": "consumable",
		"tags": ["illegal"] if illegal else [],
	}
	if recovery:
		raw["consume_effects"] = {"hp": 1}
	var item := LtItemDef.from_dict(raw)
	assert_not_null(item, "synthetic item fixture must load")
	return item


func _items() -> Dictionary:
	return {
		ID_A: _item(ID_A, true, false),
		ID_B: _item(ID_B, false, true),
		ID_G: _item(ID_G, false, false),
	}


func _table() -> LtLootTableDef:
	var table := LtLootTableDef.from_dict({
		"id": TABLE_ID,
		"display_name": "9:1 audit fixture",
		"entries": [
			{"item_id": ID_A, "weight": 9},
			{"item_id": ID_B, "weight": 1},
		],
		"roll_count": 1,
		"guaranteed": [ID_G],
	})
	assert_not_null(table, "synthetic loot-table fixture must load")
	return table


func test_loads_the_six_authored_tables_and_complete_item_catalog() -> void:
	var loaded: Variant = RUNNER.load_authored_catalogs()
	assert_not_null(loaded)
	var catalog: Dictionary = loaded
	assert_eq(_sorted_keys(catalog), ["items", "tables"], "catalog wrapper shape is exact")
	assert_eq((catalog["tables"] as Dictionary).size(), 6, "five historical tables plus finite hex pantry")
	assert_eq(_sorted_keys(catalog["tables"]), [
		"loot.qinghe.bamboo_common",
		"loot.qinghe.blackwind_stash",
		"loot.qinghe.escort_scrap",
		"loot.qinghe.farmland_provisions",
		"loot.qinghe.market_common",
		"loot.qinghe.temple_relic",
	], "authored table ids are complete and stable")
	assert_eq((catalog["items"] as Dictionary).size(), 32, "every authored item is available for classification")
	assert_true((catalog["items"] as Dictionary).has("item.consumable.qinghe_shaobing"))
	var market: LtLootTableDef = catalog["tables"]["loot.qinghe.market_common"]
	var shaobing_entries := 0
	for entry in market.entries:
		if String(entry["item_id"]) == "item.consumable.qinghe_shaobing":
			shaobing_entries += 1
			assert_eq(entry["weight"], 60)
	assert_eq(shaobing_entries, 1)
	assert_false(market.guaranteed.has("item.consumable.qinghe_shaobing"))


func test_real_pantry_audit_reports_recipe_without_claiming_unlimited_world_supply() -> void:
	var loaded_v: Variant = RUNNER.load_authored_catalogs()
	assert_not_null(loaded_v)
	if not loaded_v is Dictionary:
		return
	var catalog: Dictionary = loaded_v
	var table: LtLootTableDef = catalog["tables"]["loot.qinghe.farmland_provisions"]
	var row_v: Variant = RUNNER.audit_table(table, catalog["items"], 7, 43)
	assert_not_null(row_v)
	if not row_v is Dictionary:
		return
	var row: Dictionary = row_v
	assert_eq(row["guaranteed"], ["item.consumable.qinghe_shaobing", "item.consumable.qinghe_shaobing"])
	assert_eq(row["observed"]["guaranteed_item_count"], 14)
	assert_eq(row["observed"]["recovery_item_count"], 14)
	assert_eq(row["observed"]["random_draw_count"], 0)
	assert_eq(row["rng_cursors"], {"before": {}, "after": {}, "changed_streams": []})
	assert_true(RUNNER.EXCLUSIONS.has("finite_or_infinite_supply"))
	assert_true(RUNNER.EXCLUSIONS.has("travel_or_combat_cost"))
	var audit_v: Variant = RUNNER.collect_audit(catalog["tables"], catalog["items"], 7, 43)
	assert_not_null(audit_v)
	if audit_v is Dictionary:
		assert_eq(audit_v["catalog"]["table_count"], 6)
		assert_eq(audit_v["catalog"]["item_count"], 32)
		assert_eq(_sorted_keys(audit_v), TOP_KEYS, "new source content does not change audit DTO schema")


func test_collect_audit_has_an_exact_stable_shape() -> void:
	var out: Variant = RUNNER.collect_audit({TABLE_ID: _table()}, _items(), 7, 23)
	assert_not_null(out)
	var audit: Dictionary = out
	assert_eq(_sorted_keys(audit), TOP_KEYS, "top-level DTO must not silently grow or lose fields")
	assert_eq(_sorted_keys((audit["tables"] as Array)[0]), TABLE_KEYS, "per-table DTO shape is exact")
	assert_eq(_sorted_keys((audit["tables"] as Array)[0]["observed"]), OBSERVED_KEYS,
		"observed DTO shape is exact")
	assert_eq(_sorted_keys(audit["catalog"]), [
		"illegal_item_ids", "item_count", "item_ids", "recovery_item_ids", "table_count", "table_ids",
	], "catalog summary shape is exact")
	assert_eq(_sorted_keys(audit["rng_cursors"]), ["by_table", "only_loot_stream_changed"],
		"top-level RNG evidence shape is exact")
	assert_eq(audit["determinism"], {"internal_rerun_identical": true})


func test_theoretical_weights_guaranteed_and_roll_count_are_reported_exactly() -> void:
	var row: Dictionary = RUNNER.audit_table(_table(), _items(), 1, 42)
	assert_eq(int(row["roll_count"]), 1)
	assert_eq(int(row["total_weight"]), 10)
	assert_eq(row["guaranteed"], [ID_G])
	assert_eq(row["weighted_entries"], [
		{"item_id": ID_A, "weight": 9, "weight_basis_points_floor": 9000, "recovery": true, "illegal": false},
		{"item_id": ID_B, "weight": 1, "weight_basis_points_floor": 1000, "recovery": false, "illegal": true},
	])
	assert_eq(row["guaranteed_classification"], [
		{"item_id": ID_G, "recovery": false, "illegal": false},
	])


func test_fixed_attempts_have_exact_deterministic_counts() -> void:
	# Same PCG stream as the existing LtLootSystem 9:1 / seed 42 / 100-draw golden.
	var observed: Dictionary = RUNNER.audit_table(_table(), _items(), 100, 42)["observed"]
	assert_eq(observed, {
		"attempts": 100,
		"random_draw_count": 100,
		"guaranteed_item_count": 100,
		"total_item_count": 200,
		"recovery_item_count": 94,
		"illegal_item_count": 6,
		"attempts_with_recovery": 94,
		"attempts_with_illegal": 6,
		"item_counts": [
			{"item_id": ID_A, "random_count": 94, "guaranteed_count": 0, "total_count": 94, "recovery": true, "illegal": false},
			{"item_id": ID_B, "random_count": 6, "guaranteed_count": 0, "total_count": 6, "recovery": false, "illegal": true},
			{"item_id": ID_G, "random_count": 0, "guaranteed_count": 100, "total_count": 100, "recovery": false, "illegal": false},
		],
	}, "fixed attempts must pin both weighted sampling and guaranteed accounting")


func test_only_the_loot_rng_stream_changes() -> void:
	var cursors: Dictionary = RUNNER.audit_table(_table(), _items(), 8, 9)["rng_cursors"]
	assert_eq(_sorted_keys(cursors), ["after", "before", "changed_streams"])
	assert_eq(cursors["before"], {}, "fresh audit starts with no instantiated streams")
	assert_eq(cursors["changed_streams"], ["loot"], "the audit may consume only the loot stream")
	assert_eq(_sorted_keys(cursors["after"]), ["loot"], "world/tile/encounter/battle/crime/survival stay untouched")
	assert_typeof(cursors["after"]["loot"], TYPE_STRING,
		"int64 cursors must use lossless decimal strings in JSON-facing evidence")
	assert_true(String(cursors["after"]["loot"]).is_valid_int(),
		"encoded cursor must round-trip through String.to_int()")
	var audit: Dictionary = RUNNER.collect_audit({TABLE_ID: _table()}, _items(), 8, 9)
	assert_true(bool(audit["rng_cursors"]["only_loot_stream_changed"]))
	assert_eq((audit["rng_cursors"]["by_table"] as Array)[0]["changed_streams"], ["loot"])


func test_same_inputs_double_run_and_alias_are_exactly_equal() -> void:
	var tables := {TABLE_ID: _table()}
	var items := _items()
	var first: Variant = RUNNER.collect_audit(tables, items, 37, 42)
	var second: Variant = RUNNER.collect_audit(tables, items, 37, 42)
	assert_eq(first, second, "no timestamp, elapsed time, or mutable state may leak into the evidence DTO")
	assert_eq(RUNNER.audit_catalog(tables, items, 37, 42), first, "audit_catalog is an exact public alias")
	assert_eq((first as Dictionary)["determinism"], {"internal_rerun_identical": true})


func test_scope_and_exclusions_forbid_closed_loop_overclaiming() -> void:
	var audit: Dictionary = RUNNER.collect_audit({TABLE_ID: _table()}, _items(), 3, 1)
	assert_eq(audit["scope"], {
		"evidence_scope": "open_loop_per_attempt",
		"unit": "independent_loot_table_attempt",
		"rng_replay": "fresh_same_seed_per_table",
		"cross_table_statistical_independence": false,
		"classification": {
			"recovery": "consume_effects_nonempty",
			"illegal": "tags_contains_illegal",
		},
	})
	assert_eq(audit["exclusions"], EXCLUSIONS,
		"an open-loop supply audit must not be cited as closed-loop economics")


func test_invalid_attempt_count_fails_loudly_without_a_partial_dto() -> void:
	assert_null(RUNNER.audit_table(_table(), _items(), 0, 1))
	assert_push_error("attempts <= 0")
	assert_null(RUNNER.collect_audit({TABLE_ID: _table()}, _items(), 0, 1))
	assert_push_error("attempts > 0")


func test_seed_outside_json_safe_integer_range_fails_loudly() -> void:
	var unsafe_seed: int = 9007199254740992
	assert_null(RUNNER.audit_table(_table(), _items(), 1, unsafe_seed))
	assert_push_error("seed must be a JSON-safe integer")
	assert_null(RUNNER.collect_audit({TABLE_ID: _table()}, _items(), 1, -unsafe_seed))
	assert_push_error("seed must be a JSON-safe integer")



func test_cli_rejects_integer_overflow_before_conversion() -> void:
	for value in ["9223372036854775808", "-9223372036854775809", "18446744073709551617", "99999999999999999999999999999999"]:
		for flag in ["--attempts", "--seed"]:
			var parsed := RUNNER._parse_args(["--loot-supply-audit", "--out", "D:/audit.json", flag, value])
			assert_string_contains(parsed["error"], "int64 decimal", value)


func test_cli_accepts_signed_zero_padding_and_json_safe_seed_endpoints() -> void:
	for seed in ["+0007", "-0007", "-0", "9007199254740991", "-9007199254740991"]:
		var parsed := RUNNER._parse_args(["--loot-supply-audit", "--out", "D:/audit.json", "--attempts", "+0007", "--seed", seed])
		assert_eq(parsed["error"], "")
		assert_eq(parsed["attempts"], 7)
		assert_eq(parsed["seed"], seed.to_int())
	for seed in ["9007199254740992", "-9007199254740992", "9223372036854775807", "-9223372036854775808"]:
		var parsed := RUNNER._parse_args(["--loot-supply-audit", "--out", "D:/audit.json", "--seed", seed])
		assert_string_contains(parsed["error"], "JSON-safe")


func test_attempts_above_json_safe_range_fail_in_both_public_apis() -> void:
	var attempts: int = 9007199254740992
	assert_null(RUNNER.audit_table(_table(), _items(), attempts, 1))
	assert_push_error("JSON-safe")
	assert_null(RUNNER.collect_audit({TABLE_ID: _table()}, _items(), attempts, 1))
	assert_push_error("JSON-safe")
	var parsed := RUNNER._parse_args(["--loot-supply-audit", "--out", "D:/audit.json", "--attempts", str(attempts)])
	assert_string_contains(parsed["error"], "JSON-safe")


func test_derived_count_overflow_rejects_before_any_sampling() -> void:
	var table := _table()
	var before := table.to_dict()
	# Two items per attempt: attempts fits, but the derived item total does not.
	assert_null(RUNNER.audit_table(table, _items(), 4503599627370496, 1))
	assert_push_error("item count exceeds JSON-safe")
	assert_null(RUNNER.collect_audit({TABLE_ID: table}, _items(), 4503599627370496, 1))
	assert_push_error("item count exceeds JSON-safe")
	assert_eq(table.to_dict(), before)
	table.roll_count = 9223372036854775807
	assert_null(RUNNER.audit_table(table, _items(), 1, 1))
	assert_push_error("roll_count")
	table.roll_count = 9007199254740991
	assert_null(RUNNER.audit_table(table, _items(), 1, 1))
	assert_push_error("item count exceeds JSON-safe")


func test_weight_validation_reuses_existing_loader_limit() -> void:
	var table := _table()
	table.entries[0]["weight"] = LtLootTableDef.WEIGHT_MAX
	assert_not_null(RUNNER.audit_table(table, _items(), 1, 1))
	for weight in [LtLootTableDef.WEIGHT_MAX + 1, 9223372036854775807]:
		table.entries[0]["weight"] = weight
		assert_null(RUNNER.audit_table(table, _items(), 1, 1))
		assert_push_error("malformed weighted entry")


func test_collect_preflights_late_invalid_table_before_earlier_sampling() -> void:
	var first := _table()
	first.guaranteed = []
	var last := _table()
	last.id = "loot.zzz.invalid"
	last.guaranteed = []
	last.entries[0]["item_id"] = "item.missing.reference"
	# The first table is numerically valid for this count. A delayed validation
	# would enter its huge loop; the whole batch must instead fail immediately.
	assert_null(RUNNER.collect_audit({first.id: first, last.id: last}, _items(), 9007199254740991, 1))
	assert_push_error("missing item")
