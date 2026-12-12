extends SceneTree
## Read-only, lab-local audit of authored loot supply per independent attempt.
##
## This runner measures exact table weights plus finite deterministic samples.
## It deliberately does not claim long-term scarcity, net yield, or closed-loop
## economics; those require the product loop owned by skeleton_lab.
##
## CLI:
##   godot --headless --path godot \
##     -s res://labs/loot_lab/sim/loot_supply_audit_runner.gd -- \
##     --loot-supply-audit --out <abs.json> [--attempts N] [--seed N]

const TABLES_DIR: String = "res://labs/loot_lab/data/loot/"
const ITEMS_DIR: String = "res://labs/loot_lab/data/items/"
const DEFAULT_ATTEMPTS: int = 1000
const AUDIT_SEED: int = 1
const JSON_SAFE_INTEGER_MAX: int = 9007199254740991
const EXPECTED_AUTHORED_TABLE_COUNT: int = 5
const EXPECTED_AUTHORED_ITEM_COUNT: int = 32

const EXCLUSIONS: Array = [
	"closed_loop_economics",
	"finite_or_infinite_supply",
	"inventory_or_market_settlement",
	"multi_day_regeneration",
	"net_yield_or_profit",
	"player_policy",
	"travel_or_combat_cost",
]


func _initialize() -> void:
	var args: Dictionary = _parse_args(OS.get_cmdline_user_args())
	if not String(args.get("error", "")).is_empty():
		_print_usage(String(args["error"]))
		quit(2)
		return
	if bool(args.get("help", false)):
		_print_usage("")
		quit(0)
		return

	var loaded: Variant = load_authored_catalogs()
	if loaded == null:
		_fail("authored catalog load failed (see push_error above)")
		return
	var catalogs: Dictionary = loaded
	var audit: Variant = collect_audit(
		catalogs["tables"], catalogs["items"], int(args["attempts"]), int(args["seed"]))
	if audit == null:
		_fail("audit failed (see push_error above)")
		return
	if not _write_json(String(args["out"]), audit as Dictionary):
		_fail("cannot write deterministic JSON")
		return
	_print_summary(audit as Dictionary, String(args["out"]))
	quit(0)


## Load every authored JSON definition. Dictionaries are keyed by canonical id;
## malformed files, duplicate ids, and accidental scope changes fail loudly.
static func load_authored_catalogs() -> Variant:
	var tables: Variant = _load_catalog_directory(TABLES_DIR, "table")
	if tables == null:
		return null
	var items: Variant = _load_catalog_directory(ITEMS_DIR, "item")
	if items == null:
		return null
	if (tables as Dictionary).size() != EXPECTED_AUTHORED_TABLE_COUNT:
		push_error("LootSupplyAuditRunner.load_authored_catalogs: expected %d tables, got %d" % [
			EXPECTED_AUTHORED_TABLE_COUNT, (tables as Dictionary).size()])
		return null
	if (items as Dictionary).size() != EXPECTED_AUTHORED_ITEM_COUNT:
		push_error("LootSupplyAuditRunner.load_authored_catalogs: expected %d items, got %d" % [
			EXPECTED_AUTHORED_ITEM_COUNT, (items as Dictionary).size()])
		return null
	return {"tables": tables, "items": items}


## Full deterministic audit. Each table receives a fresh RngService(seed), so
## samples are replayable but are explicitly not statistically independent.
static func collect_audit(
		tables: Dictionary,
		items: Dictionary,
		attempts: int = DEFAULT_ATTEMPTS,
		seed: int = AUDIT_SEED,
	) -> Variant:
	if tables.is_empty() or items.is_empty() or attempts <= 0 or attempts > JSON_SAFE_INTEGER_MAX:
		push_error("LootSupplyAuditRunner.collect_audit: non-empty catalogs and JSON-safe attempts > 0 required")
		return null
	if seed < -JSON_SAFE_INTEGER_MAX or seed > JSON_SAFE_INTEGER_MAX:
		push_error("LootSupplyAuditRunner.collect_audit: seed must be a JSON-safe integer")
		return null
	if not _validate_catalogs(tables, items):
		return null
	# Validate the entire batch before any table can consume RNG or start its loop.
	for table_id in tables:
		if _validate_table_input(tables[table_id], items, attempts) == null:
			return null

	var first: Variant = _collect_once(tables, items, attempts, seed)
	if first == null:
		return null
	var second: Variant = _collect_once(tables, items, attempts, seed)
	if second == null:
		push_error("LootSupplyAuditRunner.collect_audit: internal rerun failed after first pass")
		return null
	if first != second:
		push_error("LootSupplyAuditRunner.collect_audit: internal rerun differs")
		return null
	var out: Dictionary = first
	out["determinism"] = {"internal_rerun_identical": true}
	return out


## Exact public alias for audit-oriented callers.
static func audit_catalog(
		tables: Dictionary,
		items: Dictionary,
		attempts: int = DEFAULT_ATTEMPTS,
		seed: int = AUDIT_SEED,
	) -> Variant:
	return collect_audit(tables, items, attempts, seed)


## Audit one table against one fresh RngService(seed). Weighted entries stay in
## authored order because reordering before roll would change seed-to-item maps.
static func audit_table(
		table: LtLootTableDef,
		items: Dictionary,
		attempts: int,
		seed: int,
	) -> Variant:
	if table == null or items.is_empty() or attempts <= 0 or attempts > JSON_SAFE_INTEGER_MAX:
		push_error("LootSupplyAuditRunner.audit_table: table/items invalid, attempts <= 0 or outside JSON-safe range")
		return null
	if seed < -JSON_SAFE_INTEGER_MAX or seed > JSON_SAFE_INTEGER_MAX:
		push_error("LootSupplyAuditRunner.audit_table: seed must be a JSON-safe integer")
		return null
	if table.id.is_empty() or table.roll_count < 0:
		push_error("LootSupplyAuditRunner.audit_table: invalid table identity or roll_count")
		return null
	if not _validate_items(items):
		return null

	var validated: Variant = _validate_table_input(table, items, attempts)
	if validated == null:
		return null
	var total_weight: int = validated["total_weight"]
	var referenced_ids: Dictionary = validated["referenced_ids"]
	var weighted_entries: Array = []

	for raw_entry in table.entries:
		var entry: Dictionary = raw_entry
		var item_id: String = String(entry["item_id"])
		var item: LtItemDef = items[item_id]
		var classification: Variant = classify_item(item)
		if classification == null:
			return null
		var basis_points: int = 0
		if total_weight > 0:
			basis_points = int((int(entry["weight"]) * 10000) / total_weight)
		weighted_entries.append({
			"item_id": item_id,
			"weight": int(entry["weight"]),
			# Per-random-draw weight share, not per-attempt occurrence probability.
			"weight_basis_points_floor": basis_points,
			"recovery": bool((classification as Dictionary)["recovery"]),
			"illegal": bool((classification as Dictionary)["illegal"]),
		})

	var guaranteed_classification: Array = []
	for raw_id in table.guaranteed:
		var item_id: String = String(raw_id)
		var classification_value: Variant = classify_item(items[item_id])
		if classification_value == null:
			return null
		var classification: Dictionary = classification_value
		guaranteed_classification.append({
			"item_id": item_id,
			"recovery": bool(classification["recovery"]),
			"illegal": bool(classification["illegal"]),
		})

	var counts: Dictionary = {}
	var reference_order: Array = referenced_ids.keys()
	reference_order.sort()
	for raw_id in reference_order:
		var item_id: String = String(raw_id)
		var classification_value: Variant = classify_item(items[item_id])
		if classification_value == null:
			return null
		var classification: Dictionary = classification_value
		counts[item_id] = {
			"random_count": 0,
			"guaranteed_count": 0,
			"recovery": bool(classification["recovery"]),
			"illegal": bool(classification["illegal"]),
		}

	var rng := RngService.new(seed)
	var before_raw: Dictionary = rng.snapshot_cursors().duplicate(true)
	var random_draw_count: int = 0
	var guaranteed_item_count: int = 0
	var recovery_item_count: int = 0
	var illegal_item_count: int = 0
	var attempts_with_recovery: int = 0
	var attempts_with_illegal: int = 0
	var random_items_per_attempt: int = table.roll_count if table.roll_count > 0 \
		and not table.entries.is_empty() else 0

	for attempt_index in attempts:
		var report_value: Variant = LtLootSystem.roll(table, rng)
		if typeof(report_value) != TYPE_DICTIONARY:
			push_error("LootSupplyAuditRunner.audit_table: roll %d returned non-Dictionary" % attempt_index)
			return null
		var report: Dictionary = report_value
		if String(report.get("from_table", "")) != table.id \
				or typeof(report.get("items", null)) != TYPE_ARRAY:
			push_error("LootSupplyAuditRunner.audit_table: malformed report at roll %d" % attempt_index)
			return null
		var report_items: Array = report["items"]
		var expected_count: int = random_items_per_attempt + table.guaranteed.size()
		if report_items.size() != expected_count:
			push_error("LootSupplyAuditRunner.audit_table: roll %d item count %d != %d" % [
				attempt_index, report_items.size(), expected_count])
			return null
		var attempt_recovery: bool = false
		var attempt_illegal: bool = false
		for item_index in report_items.size():
			var raw_id: Variant = report_items[item_index]
			if typeof(raw_id) != TYPE_STRING or not items.has(raw_id):
				push_error("LootSupplyAuditRunner.audit_table: unknown rolled item '%s'" % [raw_id])
				return null
			var item_id: String = String(raw_id)
			if not counts.has(item_id):
				push_error("LootSupplyAuditRunner.audit_table: output item '%s' not referenced by table" % item_id)
				return null
			var is_guaranteed: bool = item_index >= random_items_per_attempt
			if is_guaranteed:
				var guaranteed_index: int = item_index - random_items_per_attempt
				if item_id != String(table.guaranteed[guaranteed_index]):
					push_error("LootSupplyAuditRunner.audit_table: guaranteed order mismatch")
					return null
			var row: Dictionary = counts[item_id]
			if is_guaranteed:
				row["guaranteed_count"] = int(row["guaranteed_count"]) + 1
				guaranteed_item_count += 1
			else:
				row["random_count"] = int(row["random_count"]) + 1
				random_draw_count += 1
			counts[item_id] = row
			if bool(row["recovery"]):
				recovery_item_count += 1
				attempt_recovery = true
			if bool(row["illegal"]):
				illegal_item_count += 1
				attempt_illegal = true
		if attempt_recovery:
			attempts_with_recovery += 1
		if attempt_illegal:
			attempts_with_illegal += 1

	var after_raw: Dictionary = rng.snapshot_cursors().duplicate(true)
	var changed_streams: Array = _changed_streams(before_raw, after_raw)
	# Cursor is signed int64 and can exceed JSON's exact integer range (2^53).
	# Encode as decimal strings so the audit remains lossless across tools.
	var before: Dictionary = _encode_cursors(before_raw)
	var after: Dictionary = _encode_cursors(after_raw)
	var item_counts: Array = []
	for raw_id in reference_order:
		var item_id: String = String(raw_id)
		var row: Dictionary = counts[item_id]
		var random_count: int = int(row["random_count"])
		var guaranteed_count: int = int(row["guaranteed_count"])
		item_counts.append({
			"item_id": item_id,
			"random_count": random_count,
			"guaranteed_count": guaranteed_count,
			"total_count": random_count + guaranteed_count,
			"recovery": bool(row["recovery"]),
			"illegal": bool(row["illegal"]),
		})

	return {
		"table_id": table.id,
		"display_name": table.display_name,
		"roll_count": table.roll_count,
		"guaranteed": table.guaranteed.duplicate(),
		"total_weight": total_weight,
		"weighted_entries": weighted_entries,
		"guaranteed_classification": guaranteed_classification,
		"observed": {
			"attempts": attempts,
			"random_draw_count": random_draw_count,
			"guaranteed_item_count": guaranteed_item_count,
			"total_item_count": random_draw_count + guaranteed_item_count,
			"recovery_item_count": recovery_item_count,
			"illegal_item_count": illegal_item_count,
			"attempts_with_recovery": attempts_with_recovery,
			"attempts_with_illegal": attempts_with_illegal,
			"item_counts": item_counts,
		},
		"rng_cursors": {
			"before": before,
			"after": after,
			"changed_streams": changed_streams,
		},
	}


## Pure preflight for both public entry points; never samples or mutates tables.
static func _validate_table_input(table: LtLootTableDef, items: Dictionary, attempts: int) -> Variant:
	if table.id.is_empty() or table.roll_count < 0 or table.roll_count > JSON_SAFE_INTEGER_MAX:
		push_error("LootSupplyAuditRunner: invalid identity or non-JSON-safe roll_count")
		return null
	var random_per_attempt: int = table.roll_count if not table.entries.is_empty() else 0
	if random_per_attempt > JSON_SAFE_INTEGER_MAX - table.guaranteed.size():
		push_error("LootSupplyAuditRunner: item count exceeds JSON-safe range")
		return null
	var per_attempt: int = random_per_attempt + table.guaranteed.size()
	# Divide before multiplying so the bound calculation cannot itself overflow.
	@warning_ignore("integer_division")
	if per_attempt > 0 and attempts > JSON_SAFE_INTEGER_MAX / per_attempt:
		push_error("LootSupplyAuditRunner: item count exceeds JSON-safe range")
		return null
	var total_weight: int = 0
	var referenced_ids: Dictionary = {}
	for raw_entry in table.entries:
		if typeof(raw_entry) != TYPE_DICTIONARY:
			push_error("LootSupplyAuditRunner.audit_table: malformed entry in '%s'" % table.id)
			return null
		var entry: Dictionary = raw_entry
		var item_id: Variant = entry.get("item_id", null)
		var weight: Variant = entry.get("weight", null)
		if typeof(item_id) != TYPE_STRING or String(item_id).is_empty() \
				or typeof(weight) != TYPE_INT or int(weight) <= 0 or int(weight) > LtLootTableDef.WEIGHT_MAX:
			push_error("LootSupplyAuditRunner.audit_table: malformed weighted entry in '%s'" % table.id)
			return null
		if not items.has(item_id):
			push_error("LootSupplyAuditRunner.audit_table: missing item '%s' referenced by '%s'" % [
				item_id, table.id])
			return null
		if int(weight) > JSON_SAFE_INTEGER_MAX - total_weight:
			push_error("LootSupplyAuditRunner: total_weight exceeds JSON-safe range")
			return null
		total_weight += int(weight)
		referenced_ids[item_id] = true

	for guaranteed_id in table.guaranteed:
		if typeof(guaranteed_id) != TYPE_STRING or String(guaranteed_id).is_empty():
			push_error("LootSupplyAuditRunner.audit_table: malformed guaranteed id in '%s'" % table.id)
			return null
		if not items.has(guaranteed_id):
			push_error("LootSupplyAuditRunner.audit_table: missing guaranteed item '%s' in '%s'" % [
				guaranteed_id, table.id])
			return null
		referenced_ids[guaranteed_id] = true

	return {"total_weight": total_weight, "referenced_ids": referenced_ids}


## Classification is defined only by authored schema fields.
static func classify_item(item: LtItemDef) -> Variant:
	if item == null:
		push_error("LootSupplyAuditRunner.classify_item: item is null")
		return null
	return {
		"recovery": not item.consume_effects.is_empty(),
		"illegal": item.tags.has("illegal"),
	}


static func _collect_once(
		tables: Dictionary, items: Dictionary, attempts: int, seed: int) -> Variant:
	var table_ids: Array = tables.keys()
	table_ids.sort()
	var item_ids: Array = items.keys()
	item_ids.sort()
	var recovery_item_ids: Array = []
	var illegal_item_ids: Array = []
	for raw_id in item_ids:
		var item_id: String = String(raw_id)
		var classification_value: Variant = classify_item(items[item_id])
		if classification_value == null:
			return null
		var classification: Dictionary = classification_value
		if bool(classification["recovery"]):
			recovery_item_ids.append(item_id)
		if bool(classification["illegal"]):
			illegal_item_ids.append(item_id)

	var table_rows: Array = []
	var cursor_rows: Array = []
	var only_loot_stream_changed: bool = true
	for raw_id in table_ids:
		var table_id: String = String(raw_id)
		var row_value: Variant = audit_table(tables[table_id], items, attempts, seed)
		if row_value == null:
			return null
		var row: Dictionary = row_value
		table_rows.append(row)
		var cursors: Dictionary = row["rng_cursors"]
		for stream_name in (cursors["changed_streams"] as Array):
			if String(stream_name) != LtLootSystem.STREAM_NAME:
				only_loot_stream_changed = false
		cursor_rows.append({
			"table_id": table_id,
			"before": (cursors["before"] as Dictionary).duplicate(true),
			"after": (cursors["after"] as Dictionary).duplicate(true),
			"changed_streams": (cursors["changed_streams"] as Array).duplicate(),
		})

	return {
		"schema_version": 1,
		"audit_id": "loot_supply_open_loop_v1",
		"attempts": attempts,
		"seed": seed,
		"scope": {
			"evidence_scope": "open_loop_per_attempt",
			"unit": "independent_loot_table_attempt",
			"rng_replay": "fresh_same_seed_per_table",
			"cross_table_statistical_independence": false,
			"classification": {
				"recovery": "consume_effects_nonempty",
				"illegal": "tags_contains_illegal",
			},
		},
		"exclusions": EXCLUSIONS.duplicate(),
		"catalog": {
			"table_count": table_ids.size(),
			"table_ids": table_ids.duplicate(),
			"item_count": item_ids.size(),
			"item_ids": item_ids.duplicate(),
			"recovery_item_ids": recovery_item_ids,
			"illegal_item_ids": illegal_item_ids,
		},
		"tables": table_rows,
		"rng_cursors": {
			"by_table": cursor_rows,
			"only_loot_stream_changed": only_loot_stream_changed,
		},
	}


static func _validate_catalogs(tables: Dictionary, items: Dictionary) -> bool:
	if not _validate_items(items):
		return false
	for raw_key in tables:
		if typeof(raw_key) != TYPE_STRING or String(raw_key).is_empty():
			push_error("LootSupplyAuditRunner: table catalog has non-string/empty key")
			return false
		var value: Variant = tables[raw_key]
		if not (value is LtLootTableDef):
			push_error("LootSupplyAuditRunner: table '%s' is not LtLootTableDef" % raw_key)
			return false
		var table: LtLootTableDef = value
		if table.id != String(raw_key):
			push_error("LootSupplyAuditRunner: table key/id mismatch '%s'/'%s'" % [raw_key, table.id])
			return false
	return true


static func _validate_items(items: Dictionary) -> bool:
	for raw_key in items:
		if typeof(raw_key) != TYPE_STRING or String(raw_key).is_empty():
			push_error("LootSupplyAuditRunner: item catalog has non-string/empty key")
			return false
		var value: Variant = items[raw_key]
		if not (value is LtItemDef):
			push_error("LootSupplyAuditRunner: item '%s' is not LtItemDef" % raw_key)
			return false
		var item: LtItemDef = value
		if item.id != String(raw_key):
			push_error("LootSupplyAuditRunner: item key/id mismatch '%s'/'%s'" % [raw_key, item.id])
			return false
	return true


static func _load_catalog_directory(directory: String, kind: String) -> Variant:
	var dir := DirAccess.open(directory)
	if dir == null:
		push_error("LootSupplyAuditRunner: cannot open %s (DirAccess error %d)" % [
			directory, DirAccess.get_open_error()])
		return null
	var filenames: Array = []
	for filename in dir.get_files():
		if filename.ends_with(".json"):
			filenames.append(filename)
	filenames.sort()
	var out: Dictionary = {}
	for raw_filename in filenames:
		var filename: String = String(raw_filename)
		var path: String = directory + filename
		var text: String = FileAccess.get_file_as_string(path)
		var definition: Variant
		if kind == "table":
			definition = LtLootTableDef.from_json_string(text)
		elif kind == "item":
			definition = LtItemDef.from_json_string(text)
		else:
			push_error("LootSupplyAuditRunner: unknown catalog kind '%s'" % kind)
			return null
		if definition == null:
			push_error("LootSupplyAuditRunner: failed to load '%s'" % path)
			return null
		var definition_id: String = String(definition.id)
		if definition_id.is_empty() or out.has(definition_id):
			push_error("LootSupplyAuditRunner: empty/duplicate id '%s' from '%s'" % [
				definition_id, path])
			return null
		out[definition_id] = definition
	return out


static func _changed_streams(before: Dictionary, after: Dictionary) -> Array:
	var names: Dictionary = {}
	for key in before:
		names[key] = true
	for key in after:
		names[key] = true
	var ordered: Array = names.keys()
	ordered.sort()
	var changed: Array = []
	for key in ordered:
		if not before.has(key) or not after.has(key) or before[key] != after[key]:
			changed.append(key)
	return changed


static func _encode_cursors(cursors: Dictionary) -> Dictionary:
	var names: Array = cursors.keys()
	names.sort()
	var encoded: Dictionary = {}
	for raw_name in names:
		var name: String = String(raw_name)
		var cursor: Variant = cursors[raw_name]
		if typeof(cursor) != TYPE_INT:
			push_error("LootSupplyAuditRunner: cursor '%s' is not int" % name)
			return {}
		encoded[name] = str(int(cursor))
	return encoded


static func _is_int64_decimal(value: String) -> bool:
	if not value.is_valid_int():
		return false
	var limit := "9223372036854775808" if value.begins_with("-") else "9223372036854775807"
	var digits := value.trim_prefix("+").trim_prefix("-").lstrip("0")
	if digits.is_empty():
		return true
	return digits.length() < limit.length() or (
		digits.length() == limit.length() and digits.casecmp_to(limit) <= 0)


static func _parse_args(argv: Array) -> Dictionary:
	var out: Dictionary = {
		"loot_supply_audit": false,
		"out": "",
		"attempts": DEFAULT_ATTEMPTS,
		"seed": AUDIT_SEED,
		"help": false,
		"error": "",
	}
	var i: int = 0
	while i < argv.size():
		var arg: String = String(argv[i])
		match arg:
			"--loot-supply-audit":
				out["loot_supply_audit"] = true
				i += 1
			"--out", "--attempts", "--seed":
				if i + 1 >= argv.size():
					out["error"] = "%s requires a value" % arg
					return out
				var value: String = String(argv[i + 1])
				if arg == "--out":
					out["out"] = value
				elif not _is_int64_decimal(value):
					out["error"] = "%s requires an int64 decimal integer, got '%s'" % [arg, value]
					return out
				elif arg == "--attempts":
					out["attempts"] = value.to_int()
				else:
					out["seed"] = value.to_int()
				i += 2
			"--help", "-h":
				out["help"] = true
				i += 1
			_:
				out["error"] = "unknown argument '%s'" % arg
				return out
	if not bool(out["help"]):
		if not bool(out["loot_supply_audit"]):
			out["error"] = "missing --loot-supply-audit"
		elif int(out["attempts"]) <= 0 or int(out["attempts"]) > JSON_SAFE_INTEGER_MAX:
			out["error"] = "--attempts must be a positive JSON-safe integer"
		elif int(out["seed"]) < -JSON_SAFE_INTEGER_MAX or int(out["seed"]) > JSON_SAFE_INTEGER_MAX:
			out["error"] = "--seed must be within the JSON-safe integer range"
		elif String(out["out"]).is_empty():
			out["error"] = "missing --out <abs.json>"
		elif not String(out["out"]).is_absolute_path():
			out["error"] = "--out must be absolute, got '%s'" % String(out["out"])
		elif String(out["out"]).get_extension().to_lower() != "json":
			out["error"] = "--out must end in .json, got '%s'" % String(out["out"])
	return out


func _write_json(path: String, document: Dictionary) -> bool:
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		push_error("LootSupplyAuditRunner: cannot write %s (FileAccess error %d)" % [
			path, FileAccess.get_open_error()])
		return false
	file.store_string(JSON.stringify(document, "\t") + "\n")
	file.close()
	return true


func _fail(message: String) -> void:
	push_error("LootSupplyAuditRunner: " + message)
	print("[loot-supply-audit] failed: ", message)
	quit(1)


func _print_summary(document: Dictionary, out_path: String) -> void:
	print("=== loot_lab --loot-supply-audit ===")
	print("scope          : open_loop_per_attempt")
	print("tables/items   : %d/%d" % [
		int(document["catalog"]["table_count"]), int(document["catalog"]["item_count"])])
	print("attempts/table : %d" % int(document["attempts"]))
	print("seed/table     : %d (fresh replay; cross-table independence=false)" % int(document["seed"]))
	print("determinism    : internal rerun identical")
	print("JSON           : ", out_path)


func _print_usage(error: String) -> void:
	if not error.is_empty():
		print("[loot-supply-audit] argument error: ", error)
	print("Usage: godot --headless --path godot \\")
	print("       -s res://labs/loot_lab/sim/loot_supply_audit_runner.gd -- \\")
	print("       --loot-supply-audit --out <abs.json> [--attempts N] [--seed N]")
	print("  Measures exact authored weights and finite deterministic samples only.")
