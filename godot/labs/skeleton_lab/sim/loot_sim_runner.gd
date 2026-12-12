extends SceneTree
## L8 deterministic loot/build matrix evidence CLI. Inventory is ephemeral and only advances
## through LtLootLedger plus Reducer. The sole combat call is the public probe for its cursor.

const FIXTURE_PATH := "res://labs/skeleton_lab/evidence/loot_l8_build_matrix.json"
const ITEMS_DIR := "res://labs/loot_lab/data/items/"
const TABLES_DIR := "res://labs/loot_lab/data/loot/"
const ENCOUNTERS_DIR := "res://labs/combat_lab/data/encounters/"
const DEFAULT_TABLE := "loot.qinghe.bamboo_common"
const DEFAULT_SEED := 1
const DEFAULT_RUNS := 100
const FROZEN_ROW_COUNT := 5
const FROZEN_TABLE_COUNT := 5

var _items: Dictionary = {}
var _tables: Dictionary = {}
var _libs: Dictionary = {}

func _initialize() -> void:
	var args := _parse_args(OS.get_cmdline_user_args())
	if not String(args["error"]).is_empty():
		print("[lootsim] %s" % args["error"])
		quit(2)
		return
	var bundle_dir: String = String(args["out_bundle_dir"])
	if not _bundle_is_fresh(bundle_dir):
		print("[lootsim] --out-bundle-dir must be an existing empty absolute directory")
		quit(2)
		return
	var fixture: Variant = _load_fixture()
	if fixture == null:
		quit(1)
		return
	_items = _load_items()
	_tables = _load_tables()
	_libs = BattleAssembler.load_libs()
	if _items.is_empty() or _tables.is_empty() or _libs.is_empty():
		_fail("required content libraries failed to load")
		return
	if _tables.size() != FROZEN_TABLE_COUNT:
		_fail("loot table cardinality drift: expected %d, got %d" % [FROZEN_TABLE_COUNT, _tables.size()])
		return
	var table_id: String = args["table"]
	if not _tables.has(table_id):
		_fail("unknown loot table '%s'" % table_id)
		return
	var first: Variant = _run_sweep(fixture, table_id, args["seed"], args["runs"])
	var second: Variant = _run_sweep(fixture, table_id, args["seed"], args["runs"])
	if first == null or second == null or not _sweeps_equal(first, second):
		_fail("sweep or determinism rerun failed")
		return
	var doc: Dictionary = first
	doc["determinism"] = {"rerun_identical": true}
	doc["engine"] = Engine.get_version_info()["string"]
	if not _write_receipt_pair(bundle_dir, JSON.stringify(doc, "\t"), _render_markdown(doc)):
		_fail("report write failed")
		return
	print("[lootsim] wrote %s and %s" % [bundle_dir.path_join("matrix.json"), bundle_dir.path_join("matrix.md")])
	quit(0)

func _run_sweep(fixture: Dictionary, table_id: String, seed_start: int, runs: int) -> Variant:
	var rows: Array = fixture["rows"]
	if rows.size() != FROZEN_ROW_COUNT: return null
	var out_rows: Array = []
	for row_v in rows:
		if typeof(row_v) != TYPE_DICTIONARY: return null
		var row: Dictionary = row_v
		var cells: Array = []
		for role in ["advantage", "disadvantage"]:
			var cell: Variant = _run_cell(row, role, String(row.get("%s_cell" % role, "")), table_id, seed_start, runs)
			if cell == null: return null
			cells.append(cell)
		out_rows.append({"row_id": row["row_id"], "identity": row["identity"], "build_id": row["build_id"], "cells": cells})
	return {"schema_version": 1, "manifest_id": fixture["manifest_id"], "table_id": table_id, "seed_start": seed_start, "runs": runs, "rows": out_rows, "diversity_gate": {"existing_contract_min_spread_bp": 2000, "result": _diversity_result(out_rows)}}

func _run_cell(row: Dictionary, role: String, encounter_id: String, table_id: String, seed_start: int, runs: int) -> Variant:
	if encounter_id.is_empty() or not String(row.get("build_id", "")).begins_with("npc."): return null
	var results: Array = []
	var counts := {"win": 0, "escape": 0, "lose": 0, "timeout": 0, "error": 0}
	for index in runs:
		var one: Variant = _run_once(row, encounter_id, table_id, seed_start + index)
		if one == null: return null
		results.append(one)
		var result: String = one["battle"]["result"]
		counts[result] = int(counts.get(result, 0)) + 1 if counts.has(result) else int(counts["error"]) + 1
	var success := int(counts["win"]) + int(counts["escape"])
	return {"role": role, "encounter_id": encounter_id, "runs": results, "outcome_counts": counts, "success_bp": (success * 10000) / runs, "median_turns": _median_turns(results)}

func _run_once(row: Dictionary, encounter_id: String, table_id: String, seed: int) -> Variant:
	var loot_rng := RngService.new(seed)
	var loot_report: Variant = LtLootSystem.roll(_tables[table_id], loot_rng)
	if loot_report == null: return null
	var state: Dictionary = {"inventory": LtInventory.new_empty()}
	var grant: Variant = LtLootLedger.grant(state, loot_report)
	var reduced: Variant = Reducer.apply(state, grant) if grant != null else null
	if reduced == null: return null
	state = reduced
	for slot in LtInventory.EQUIP_SLOTS:
		var item_id: String = String(row["equipment"].get(slot, ""))
		if not _items.has(item_id): return null
		grant = LtLootLedger.grant(state, {"items": [item_id]})
		reduced = Reducer.apply(state, grant) if grant != null else null
		if reduced == null: return null
		state = reduced
		var equip: Variant = LtLootLedger.equip(state, _items[item_id], slot)
		reduced = Reducer.apply(state, equip) if equip != null else null
		if reduced == null: return null
		state = reduced
	if not LtInventory.is_valid(state["inventory"]): return null
	var inv_hash: String = StateHash.of(state)
	var setup: Variant = _project_setup(encounter_id, row["build_id"], state["inventory"])
	if inv_hash.is_empty() or setup == null: return null
	var arena: Variant = BattleAssembler.load_arena(setup.topology_id)
	var probe: Variant = BattleSim.resolve_probe(setup, seed, [], _libs, arena) if arena != null else null
	if probe == null or not probe.has("report") or probe["report"] == null: return null
	var cursor: Variant = _cursor_string(probe.get("rng_cursor", null))
	var loot_cursor: Variant = _snapshot_cursor(loot_rng, "loot")
	if cursor == null: return null
	var report: Dictionary = probe["report"]
	return {"seed": seed, "loot_report": loot_report, "inventory_state_hash": inv_hash, "loot_rng_cursor": loot_cursor, "battle": {"result": report.get("result", "error"), "objective_result": report.get("objective_result", ""), "turns": int(report.get("turns", 0)), "final_state_hash": report.get("final_state_hash", ""), "outcome": report.get("outcome", {}), "events": report.get("events", []), "rng_cursor": cursor}}

func _project_setup(encounter_id: String, build_id: String, inventory: Dictionary) -> Variant:
	var path := ENCOUNTERS_DIR + _encounter_filename(encounter_id)
	if path.is_empty() or not FileAccess.file_exists(path): return null
	var source := EncounterSetup.from_json_string(FileAccess.get_file_as_string(path))
	if source == null: return null
	var raw := source.to_dict()
	var players: Array = []
	for unit_v in raw["units"]:
		if String(unit_v.get("side", "")) == "player": players.append(unit_v)
	if players.size() != 1 or String(players[0].get("id", "")) != "player": return null
	var player: Dictionary = players[0]
	player["loadout_id"] = build_id
	var augmented: Variant = LtBuildAssembler.augment(player["character"], inventory, _items)
	if augmented == null: return null
	player["character"] = augmented
	return EncounterSetup.from_dict(raw)

static func _parse_args(argv: Array) -> Dictionary:
	var out := {"seed": DEFAULT_SEED, "runs": DEFAULT_RUNS, "table": DEFAULT_TABLE, "out_bundle_dir": "", "matrix": false, "error": ""}
	var i := 0
	while i < argv.size():
		var arg: String = argv[i]
		if arg == "--lootsim": i += 1
		elif arg == "--matrix": out["matrix"] = true; i += 1
		elif arg in ["--seed", "--runs", "--table", "--out-bundle-dir"]:
			if i + 1 >= argv.size(): out["error"] = "%s requires a value" % arg; return out
			var value: String = argv[i + 1]; i += 2
			if arg == "--out-bundle-dir": out["out_bundle_dir"] = value
			elif arg == "--table": out["table"] = value
			elif not value.is_valid_int(): out["error"] = "%s must be an integer" % arg; return out
			elif arg == "--seed": out["seed"] = value.to_int()
			elif value.to_int() < 1: out["error"] = "--runs must be positive"; return out
			else: out["runs"] = value.to_int()
		else: out["error"] = "unknown argument '%s'" % arg; return out
	if not argv.has("--lootsim"): out["error"] = "missing --lootsim"
	elif not _bundle_is_fresh(String(out["out_bundle_dir"])): out["error"] = "--out-bundle-dir must be an existing empty absolute directory"
	return out

static func _cursor_string(value: Variant) -> Variant:
	if typeof(value) != TYPE_INT: return null
	return str(value)

static func _snapshot_cursor(rng: RngService, stream: String) -> Variant:
	var cursors := rng.snapshot_cursors()
	return _cursor_string(cursors[stream]) if cursors.has(stream) else null

static func _sweeps_equal(a: Dictionary, b: Dictionary) -> bool:
	return a.get("rows") == b.get("rows") and a.get("table_id") == b.get("table_id") and a.get("seed_start") == b.get("seed_start") and a.get("runs") == b.get("runs")

static func _median_turns(runs: Array) -> int:
	var values: Array = []
	for run in runs: values.append(int(run["battle"]["turns"]))
	values.sort()
	return int(values[values.size() / 2])

static func _diversity_result(rows: Array) -> Dictionary:
	var rows_out: Array = []; var all_pass := true
	for row_v in rows:
		var cells: Array = row_v["cells"]
		var spread: int = abs(int(cells[0]["success_bp"]) - int(cells[1]["success_bp"]))
		var passed: bool = spread >= 2000
		all_pass = all_pass and passed
		rows_out.append({"row_id": row_v["row_id"], "spread_bp": spread, "pass": passed})
	return {"pass": all_pass, "rows": rows_out}

func _load_fixture() -> Variant:
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(FIXTURE_PATH))
	return parsed if typeof(parsed) == TYPE_DICTIONARY and _fixture_is_frozen(parsed) else null

static func _fixture_is_frozen(fixture: Dictionary) -> bool:
	if String(fixture.get("manifest_id", "")) != "L8-LOOTSIM-AUTHORIZED-MANIFEST-1": return false
	var rows: Variant = fixture.get("rows", null)
	if typeof(rows) != TYPE_ARRAY or rows.size() != FROZEN_ROW_COUNT: return false
	var ids: Dictionary = {}
	for row_v in rows:
		if typeof(row_v) != TYPE_DICTIONARY: return false
		var row: Dictionary = row_v; var row_id: String = row.get("row_id", "")
		if row_id.is_empty() or ids.has(row_id) or String(row.get("build_id", "")).is_empty(): return false
		ids[row_id] = true
		if String(row.get("advantage_cell", "")).is_empty() or String(row.get("disadvantage_cell", "")).is_empty() or row["advantage_cell"] == row["disadvantage_cell"]: return false
		if typeof(row.get("equipment", null)) != TYPE_DICTIONARY or row["equipment"].size() != LtInventory.EQUIP_SLOTS.size(): return false
		for slot in LtInventory.EQUIP_SLOTS:
			if String(row["equipment"].get(slot, "")).is_empty(): return false
	return true

static func _load_defs(path: String, parser: Callable, key_of: Callable) -> Dictionary:
	var dir := DirAccess.open(path); var out: Dictionary = {}
	if dir == null: return out
	var names: Array = []
	for name in dir.get_files():
		if String(name).ends_with(".json"): names.append(name)
	names.sort()
	for name in names:
		var def: Variant = parser.call(FileAccess.get_file_as_string(path + name))
		if def == null or out.has(key_of.call(def)): return {}
		out[key_of.call(def)] = def
	return out

static func _load_items() -> Dictionary: return _load_defs(ITEMS_DIR, func(text): return LtItemDef.from_json_string(text), func(def): return def.id)
static func _load_tables() -> Dictionary: return _load_defs(TABLES_DIR, func(text): return LtLootTableDef.from_json_string(text), func(def): return def.id)
static func _encounter_filename(encounter_id: String) -> String:
	var suffix := encounter_id.trim_prefix("encounter.qinghe.")
	return "%s.json" % suffix if not suffix.is_empty() and suffix != encounter_id else ""
static func _bundle_is_fresh(requested_dir: String) -> bool:
	if requested_dir.is_empty() or not requested_dir.is_absolute_path(): return false
	var bundle_dir := requested_dir.simplify_path()
	if not DirAccess.dir_exists_absolute(bundle_dir) or FileAccess.file_exists(bundle_dir): return false
	var dir := DirAccess.open(bundle_dir)
	return dir != null and dir.get_files().is_empty() and dir.get_directories().is_empty()

static func _write_new_text(path: String, text: String) -> bool:
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null: return false
	file.store_string(text)
	return true

static func _write_receipt_pair(bundle_dir: String, json_text: String, markdown_text: String) -> bool:
	# The Python wrapper exclusively reserves this empty leaf. Never repair or overwrite it.
	if not _bundle_is_fresh(bundle_dir): return false
	var json_path := bundle_dir.path_join("matrix.json")
	var markdown_path := bundle_dir.path_join("matrix.md")
	if not _write_new_text(json_path, json_text): return false
	if not _write_new_text(markdown_path, markdown_text): return false
	return true
static func _render_markdown(doc: Dictionary) -> String:
	var lines: Array = ["# L8 LootSim matrix report", "", "## Determinism", "- Same-seed rerun: PASS", "", "## Frozen matrix", "| row | cell | success_bp | median turns | outcomes |", "|---|---|---:|---:|---|"]
	for row_v in doc["rows"]:
		for cell_v in row_v["cells"]:
			lines.append("| %s | %s | %d | %d | %s |" % [row_v["row_id"], cell_v["encounter_id"], cell_v["success_bp"], cell_v["median_turns"], JSON.stringify(cell_v["outcome_counts"])])
	lines.append(""); lines.append("## Existing 20pp diversity gate (reported, not tuned)"); lines.append("- minimum spread: 2000 bp"); lines.append("- result: %s" % ("PASS" if doc["diversity_gate"]["result"]["pass"] else "FAIL"))
	return "\n".join(lines) + "\n"
func _fail(message: String) -> void:
	push_error("LootSimRunner: %s" % message)
	quit(1)
