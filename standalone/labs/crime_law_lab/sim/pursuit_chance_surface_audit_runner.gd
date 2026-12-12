extends SceneTree
## Headless, lab-contained audit for ClLawSim.roll_pursuit's authored chance surface.
##
## Public test seam / DTO contract:
##   probe_cell(world_seed, tier, law_heat) ->
##     {seed,tier,law_heat,rolled,triggered,chance,roll,enc_id,cursor_before,cursor_after,
##      stream_keys_before,stream_keys_after}
##   build_surface(witness_seed) ->
##     {witness_seed,heat_domain,total_cells_observed,complete_surface_hash,tiers};
##     each tier contains complete-domain counts, first-positive/max/distinct/window
##     summaries, monotonicity, a digest of all 10001 observed chances, small landmarks,
##     and cursor witnesses. Every cell is observed through ClLawSim.roll_pursuit; this
##     runner deliberately does not reproduce the chance formula.
##   collect_audit(seed_start, seed_count) -> stable JSON-safe audit document or null.
##
## All persisted seeds and RNG cursors are base-10 Strings. The runner contains no Node
## or scene dependency; SceneTree is used only as the `godot -s` CLI MainLoop.

const AUDIT_ID := "crime_pursuit_chance_surface_1"
const SCHEMA_VERSION := 1
const TILE_ID := "tile.qinghe.town"
const TOP_TIER := "kill_on_sight"
const HEAT_MIN := 0
const HEAT_MAX := ClLawSim.BASIS_POINTS_MAX
const DEFAULT_SEED_START := 1
const DEFAULT_SEED_COUNT := 100000
const MAX_SEED_COUNT := 1000000
const INT64_MAX := 9223372036854775807
const LANDMARK_HEATS: Array = [0, 1, 2, 3, 4, 10, 100, 1000, 2500, 3333, 5000, 7500, 9999, 10000]


func _initialize() -> void:
	var args := _parse_args(OS.get_cmdline_user_args())
	if not String(args["error"]).is_empty():
		_print_usage(String(args["error"]))
		quit(2)
		return
	if bool(args["help"]):
		_print_usage("")
		quit(0)
		return
	var doc: Variant = collect_audit(int(args["seed_start"]), int(args["seed_count"]))
	if doc == null:
		_fail("audit failed; see push_error above")
		return
	if not _write_json(String(args["out"]), doc as Dictionary):
		_fail("could not write --out")
		return
	print("[pursuit-chance-surface-audit] wrote ", String(args["out"]))
	quit(0)


## Observe exactly one authored roll endpoint call. Invalid input/API failure -> null.
static func probe_cell(world_seed: int, tier: String, law_heat: int) -> Variant:
	if not ClWantedState.TIERS.has(tier):
		push_error("PursuitChanceSurfaceAuditRunner.probe_cell: unknown wanted tier '%s'" % tier)
		return null
	if law_heat < HEAT_MIN or law_heat > HEAT_MAX:
		push_error("PursuitChanceSurfaceAuditRunner.probe_cell: law_heat %d outside [%d,%d]" % [law_heat, HEAT_MIN, HEAT_MAX])
		return null

	var wanted := ClWantedState.new_empty()
	wanted["wanted_tier"] = tier
	var state := {
		"player_tile": TILE_ID,
		"world": {"tiles": {TILE_ID: {"law_heat": law_heat}}},
		"wanted": wanted,
	}
	var rng := RngService.new(world_seed)
	var before_snapshot := rng.snapshot_cursors()
	var before_keys: Variant = _sorted_stream_keys(before_snapshot)
	if before_keys == null:
		return null
	if not (before_keys as Array).is_empty():
		push_error("PursuitChanceSurfaceAuditRunner.probe_cell: fresh RngService unexpectedly had instantiated streams %s" % [before_keys])
		return null
	var before: Variant = before_snapshot.get("crime", null)
	var result: Variant = ClLawSim.roll_pursuit(state, rng)
	if result == null:
		push_error("PursuitChanceSurfaceAuditRunner.probe_cell: ClLawSim.roll_pursuit failed for seed=%s tier=%s law_heat=%d" % [str(world_seed), tier, law_heat])
		return null
	if typeof(result) != TYPE_DICTIONARY:
		push_error("PursuitChanceSurfaceAuditRunner.probe_cell: roll endpoint returned non-Dictionary")
		return null
	var after_snapshot := rng.snapshot_cursors()
	var after_keys: Variant = _sorted_stream_keys(after_snapshot)
	if after_keys == null:
		return null
	if after_keys != [] and after_keys != ["crime"]:
		push_error("PursuitChanceSurfaceAuditRunner.probe_cell: roll endpoint instantiated unexpected stream set %s" % [after_keys])
		return null
	var after: Variant = after_snapshot.get("crime", null)
	if after != null and typeof(after) != TYPE_INT:
		push_error("PursuitChanceSurfaceAuditRunner.probe_cell: crime cursor was not int")
		return null

	var intent: Dictionary = result
	var triggered := not intent.is_empty()
	var rolled := after != null
	if triggered and not rolled:
		push_error("PursuitChanceSurfaceAuditRunner.probe_cell: pursuit triggered without consuming the crime stream")
		return null

	var chance: Variant = null
	var roll: Variant = null
	var enc_id := ""
	if triggered:
		for key in ["tile_id", "wanted_tier", "law_heat", "chance", "roll", "enc_id"]:
			if not intent.has(key):
				push_error("PursuitChanceSurfaceAuditRunner.probe_cell: triggered intent missing '%s'" % key)
				return null
		if typeof(intent["chance"]) != TYPE_INT or typeof(intent["roll"]) != TYPE_INT:
			push_error("PursuitChanceSurfaceAuditRunner.probe_cell: triggered chance/roll must be int")
			return null
		if String(intent["tile_id"]) != TILE_ID or String(intent["wanted_tier"]) != tier or int(intent["law_heat"]) != law_heat:
			push_error("PursuitChanceSurfaceAuditRunner.probe_cell: triggered intent echoed the wrong input cell")
			return null
		chance = int(intent["chance"])
		roll = int(intent["roll"])
		enc_id = String(intent["enc_id"])
	elif not rolled:
		# The endpoint's pre-RNG gate is the authoritative observation for chance == 0.
		chance = 0

	return {
		"seed": str(world_seed),
		"tier": tier,
		"law_heat": law_heat,
		"rolled": rolled,
		"triggered": triggered,
		# A rolled miss intentionally exposes neither chance nor roll in the runtime DTO.
		"chance": chance,
		"roll": roll,
		"enc_id": enc_id,
		"cursor_before": _cursor_to_json(before),
		"cursor_after": _cursor_to_json(after),
		"stream_keys_before": before_keys,
		"stream_keys_after": after_keys,
	}


## Exhaustively observe heat 0..10000 for every ClWantedState tier with a roll==1 seed.
## Positive chances therefore return the runtime chance in a triggered intent; zero chance
## is proven by the endpoint returning before the crime stream exists. No formula is copied.
static func build_surface(witness_seed: int) -> Variant:
	var witness: Variant = probe_cell(witness_seed, TOP_TIER, HEAT_MAX)
	if witness == null:
		return null
	var witness_d: Dictionary = witness
	if not bool(witness_d["triggered"]) or int(witness_d["roll"]) != 1:
		push_error("PursuitChanceSurfaceAuditRunner.build_surface: seed %s is not a roll==1 witness" % str(witness_seed))
		return null

	var tiers: Array = []
	var tier_hashes: Array = []
	var total_cells := 0
	for tier_v in ClWantedState.TIERS:
		var tier := String(tier_v)
		var observed: Variant = _observe_tier(witness_seed, tier)
		if observed == null:
			return null
		var tier_doc: Dictionary = observed
		tiers.append(tier_doc)
		tier_hashes.append({"tier": tier, "chance_vector_hash": String(tier_doc["chance_vector_hash"])})
		total_cells += int(tier_doc["observed_cell_count"])

	var complete_hash := StateHash.of({"tier_hashes": tier_hashes})
	if complete_hash.is_empty():
		push_error("PursuitChanceSurfaceAuditRunner.build_surface: could not hash complete surface")
		return null
	return {
		"witness_seed": str(witness_seed),
		"witness_roll": 1,
		"heat_domain": {"min": HEAT_MIN, "max": HEAT_MAX, "cells_per_tier": HEAT_MAX - HEAT_MIN + 1},
		"tier_count": ClWantedState.TIERS.size(),
		"total_cells_observed": total_cells,
		"complete_surface_hash": complete_hash,
		"tiers": tiers,
	}


## Find a roll==1 witness inside the finite seed window, build the surface twice from
## that same seed, and publish only if both independent runs are exactly identical.
static func collect_audit(seed_start: int, seed_count: int) -> Variant:
	if seed_count < 1 or seed_count > MAX_SEED_COUNT:
		push_error("PursuitChanceSurfaceAuditRunner.collect_audit: seed_count must be in [1,%d]" % MAX_SEED_COUNT)
		return null
	if seed_count > 1 and seed_start > INT64_MAX - (seed_count - 1):
		push_error("PursuitChanceSurfaceAuditRunner.collect_audit: seed window overflows int64")
		return null
	var witnesses: Variant = _find_witness_seeds(seed_start, seed_count)
	if witnesses == null:
		return null
	var witness_d: Dictionary = witnesses
	var roll_one_seed := int(witness_d["roll_one_seed"])
	var roll_max_seed := int(witness_d["roll_max_seed"])

	var surface_a: Variant = build_surface(roll_one_seed)
	var surface_b: Variant = build_surface(roll_one_seed)
	if surface_a == null or surface_b == null:
		return null
	if surface_a != surface_b:
		push_error("PursuitChanceSurfaceAuditRunner.collect_audit: same-seed surface rerun mismatch")
		return null

	var top_a: Variant = _top_threshold_witness(roll_max_seed)
	var top_b: Variant = _top_threshold_witness(roll_max_seed)
	if top_a == null or top_b == null:
		return null
	if top_a != top_b:
		push_error("PursuitChanceSurfaceAuditRunner.collect_audit: same-seed top-threshold rerun mismatch")
		return null

	var seed_end := seed_start + seed_count - 1
	return {
		"schema_version": SCHEMA_VERSION,
		"audit_id": AUDIT_ID,
		"evidence_scope": "finite_complete_tier_by_law_heat_pursuit_chance_surface_and_exact_rng_stream_cursor_discipline",
		"comparison_scope": "same_authored_endpoint_same_seed_independent_rerun_exact",
		"exclusions": [
			"parameter_retuning",
			"long_horizon_or_policy_outcomes",
			"battle_or_pursuit_resolution_outcomes",
			"hp_coin_inventory_prison_or_economy",
			"skeleton_or_ui_integration",
			"human_or_product_acceptance",
		],
		"authority": {
			"endpoint": "ClLawSim.roll_pursuit",
			"tier_source": "ClWantedState.TIERS",
			"observation_method": "runtime_endpoint_only_no_reimplemented_chance_formula_with_exact_stream_key_snapshots",
		},
		"seed_search": {
			"seed_start": str(seed_start),
			"seed_end_inclusive": str(seed_end),
			"seed_count": seed_count,
			"hard_limit": MAX_SEED_COUNT,
			"searched_count": int(witness_d["searched_count"]),
			"roll_one_seed": str(roll_one_seed),
			"roll_max_seed": str(roll_max_seed),
		},
		"surface": surface_a,
		"top_threshold_witness": top_a,
		"determinism": {
			"same_seed_independent_rerun_exact": true,
			"compared": ["complete_surface", "top_threshold_witness"],
		},
	}


static func _observe_tier(witness_seed: int, tier: String) -> Variant:
	var chances: Array = []
	var distinct: Dictionary = {}
	var landmark_cells: Dictionary = {}
	var first_positive: Variant = null
	var positive_cursor: Variant = null
	var zero_count := 0
	var positive_count := 0
	var rolled_count := 0
	var triggered_count := 0
	var max_chance := 0
	var monotonic := true
	var previous_chance := -1
	var window_count := 0

	for law_heat in range(HEAT_MIN, HEAT_MAX + 1):
		var cell_v: Variant = probe_cell(witness_seed, tier, law_heat)
		if cell_v == null:
			return null
		var cell: Dictionary = cell_v
		var chance := 0
		if bool(cell["rolled"]):
			rolled_count += 1
			if not bool(cell["triggered"]):
				push_error("PursuitChanceSurfaceAuditRunner._observe_tier: roll==1 missed tier=%s heat=%d; surface is not observable" % [tier, law_heat])
				return null
			if int(cell["roll"]) != 1 or typeof(cell["chance"]) != TYPE_INT:
				push_error("PursuitChanceSurfaceAuditRunner._observe_tier: positive cell did not expose roll==1 and int chance")
				return null
			chance = int(cell["chance"])
			if chance < 1 or chance > HEAT_MAX:
				push_error("PursuitChanceSurfaceAuditRunner._observe_tier: endpoint exposed chance outside [1,%d]" % HEAT_MAX)
				return null
			triggered_count += 1
			positive_count += 1
			if first_positive == null:
				first_positive = law_heat
				positive_cursor = cell["cursor_after"]
			elif cell["cursor_after"] != positive_cursor:
				push_error("PursuitChanceSurfaceAuditRunner._observe_tier: one-draw cursor differs across positive cells")
				return null
		else:
			if bool(cell["triggered"]) or int(cell["chance"]) != 0 or cell["cursor_after"] != null:
				push_error("PursuitChanceSurfaceAuditRunner._observe_tier: zero-gated cell violated zero-consumption DTO")
				return null
			zero_count += 1

		if previous_chance >= 0 and chance < previous_chance:
			monotonic = false
		if previous_chance < 0 or chance != previous_chance:
			window_count += 1
		previous_chance = chance
		max_chance = max(max_chance, chance)
		distinct[chance] = true
		chances.append(chance)
		if LANDMARK_HEATS.has(law_heat):
			landmark_cells[law_heat] = cell

	var dynamic_landmarks: Array = []
	if first_positive != null:
		var first_heat := int(first_positive)
		dynamic_landmarks.append(first_heat)
		if first_heat > HEAT_MIN:
			dynamic_landmarks.append(first_heat - 1)
	for law_heat_v in dynamic_landmarks:
		var law_heat := int(law_heat_v)
		if not landmark_cells.has(law_heat):
			var cell_v: Variant = probe_cell(witness_seed, tier, law_heat)
			if cell_v == null:
				return null
			landmark_cells[law_heat] = cell_v
	var landmark_heats: Array = landmark_cells.keys()
	landmark_heats.sort()
	var landmarks: Array = []
	for law_heat_v in landmark_heats:
		landmarks.append(landmark_cells[law_heat_v])

	var vector_hash := StateHash.of({"chances": chances})
	if vector_hash.is_empty():
		push_error("PursuitChanceSurfaceAuditRunner._observe_tier: chance vector hash failed")
		return null
	return {
		"tier": tier,
		"observed_cell_count": chances.size(),
		"zero_chance_cell_count": zero_count,
		"positive_chance_cell_count": positive_count,
		"rolled_cell_count": rolled_count,
		"triggered_cell_count": triggered_count,
		"first_positive_law_heat": first_positive,
		"max_chance": max_chance,
		"distinct_chance_count": distinct.size(),
		"window_count": window_count,
		"boundary_count": max(0, window_count - 1),
		"monotonic_non_decreasing": monotonic,
		"chance_vector_hash": vector_hash,
		"cursor_witnesses": {
			"zero_gate": landmark_cells[HEAT_MIN],
			"first_positive": null if first_positive == null else landmark_cells[int(first_positive)],
		},
		"landmarks": landmarks,
	}


static func _find_witness_seeds(seed_start: int, seed_count: int) -> Variant:
	var roll_one: Variant = null
	var roll_max: Variant = null
	var searched := 0
	for offset in range(seed_count):
		var seed := seed_start + offset
		searched += 1
		var cell_v: Variant = probe_cell(seed, TOP_TIER, HEAT_MAX)
		if cell_v == null:
			return null
		var cell: Dictionary = cell_v
		if not bool(cell["triggered"]):
			continue
		var chance := int(cell["chance"])
		if chance != HEAT_MAX:
			push_error("PursuitChanceSurfaceAuditRunner._find_witness_seeds: top-tier/full-heat runtime chance is %d, so roll==%d top witness is unavailable" % [chance, HEAT_MAX])
			return null
		var roll := int(cell["roll"])
		if roll == 1 and roll_one == null:
			roll_one = seed
		if roll == HEAT_MAX and roll_max == null:
			roll_max = seed
		if roll_one != null and roll_max != null:
			break
	if roll_one == null or roll_max == null:
		push_error("PursuitChanceSurfaceAuditRunner._find_witness_seeds: finite seed window [%s,%s] did not contain both roll==1 and roll==%d witnesses" % [str(seed_start), str(seed_start + seed_count - 1), HEAT_MAX])
		return null
	return {"roll_one_seed": roll_one, "roll_max_seed": roll_max, "searched_count": searched}


static func _top_threshold_witness(world_seed: int) -> Variant:
	var below_v: Variant = probe_cell(world_seed, TOP_TIER, HEAT_MAX - 1)
	var at_v: Variant = probe_cell(world_seed, TOP_TIER, HEAT_MAX)
	if below_v == null or at_v == null:
		return null
	var below: Dictionary = below_v
	var at_top: Dictionary = at_v
	if not bool(below["rolled"]) or bool(below["triggered"]):
		push_error("PursuitChanceSurfaceAuditRunner._top_threshold_witness: roll==%d must miss immediately below top heat" % HEAT_MAX)
		return null
	if not bool(at_top["rolled"]) or not bool(at_top["triggered"]) or int(at_top["roll"]) != HEAT_MAX or int(at_top["chance"]) != HEAT_MAX:
		push_error("PursuitChanceSurfaceAuditRunner._top_threshold_witness: roll==%d must hit exactly at top heat/chance" % HEAT_MAX)
		return null
	if below["cursor_after"] != at_top["cursor_after"]:
		push_error("PursuitChanceSurfaceAuditRunner._top_threshold_witness: same first draw produced different cursor witnesses")
		return null
	return {
		"seed": str(world_seed),
		"tier": TOP_TIER,
		"roll": HEAT_MAX,
		"below_top": below,
		"at_top": at_top,
		"same_first_draw_cursor": true,
	}


static func _cursor_to_json(cursor: Variant) -> Variant:
	return null if cursor == null else str(int(cursor))


static func _sorted_stream_keys(snapshot: Dictionary) -> Variant:
	var keys: Array = snapshot.keys()
	for key in keys:
		if typeof(key) != TYPE_STRING:
			push_error("PursuitChanceSurfaceAuditRunner: RNG snapshot contained non-String stream key")
			return null
	keys.sort()
	var out: Array = []
	for key in keys:
		out.append(String(key))
	return out


static func _parse_args(argv: Array) -> Dictionary:
	var out := {
		"mode": false,
		"seed_start": DEFAULT_SEED_START,
		"seed_count": DEFAULT_SEED_COUNT,
		"out": "",
		"help": false,
		"error": "",
	}
	var i := 0
	while i < argv.size():
		var arg := String(argv[i])
		match arg:
			"--pursuit-chance-surface-audit":
				out["mode"] = true
				i += 1
			"--seed-start", "--seed-count", "--out":
				if i + 1 >= argv.size():
					out["error"] = "%s requires a value" % arg
					return out
				var value := String(argv[i + 1])
				i += 2
				if arg == "--out":
					out["out"] = value
				elif not value.is_valid_int():
					out["error"] = "%s must be an integer, got '%s'" % [arg, value]
					return out
				elif arg == "--seed-start":
					out["seed_start"] = value.to_int()
				else:
					out["seed_count"] = value.to_int()
			"--help", "-h":
				out["help"] = true
				i += 1
			_:
				out["error"] = "unknown argument '%s'" % arg
				return out
	if not bool(out["help"]):
		if not bool(out["mode"]):
			out["error"] = "missing --pursuit-chance-surface-audit"
		elif int(out["seed_count"]) < 1:
			out["error"] = "--seed-count must be positive"
		elif int(out["seed_count"]) > MAX_SEED_COUNT:
			out["error"] = "--seed-count must be <= %d" % MAX_SEED_COUNT
		elif int(out["seed_count"]) > 1 and int(out["seed_start"]) > INT64_MAX - (int(out["seed_count"]) - 1):
			out["error"] = "seed window overflows int64"
		elif String(out["out"]).is_empty():
			out["error"] = "missing --out <json>"
		elif not String(out["out"]).is_absolute_path() or not String(out["out"]).to_lower().ends_with(".json"):
			out["error"] = "--out must be an absolute .json path"
	return out


static func _write_json(path: String, doc: Dictionary) -> bool:
	var text := JSON.stringify(doc, "\t", false) + "\n"
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		push_error("PursuitChanceSurfaceAuditRunner: cannot open '%s' for writing (error %d)" % [path, FileAccess.get_open_error()])
		return false
	file.store_string(text)
	file.flush()
	var write_error := file.get_error()
	file.close()
	if write_error != OK:
		push_error("PursuitChanceSurfaceAuditRunner: flush failed for '%s' (error %d)" % [path, write_error])
		return false

	var reader := FileAccess.open(path, FileAccess.READ)
	if reader == null:
		push_error("PursuitChanceSurfaceAuditRunner: cannot reopen '%s' for verification (error %d)" % [path, FileAccess.get_open_error()])
		return false
	var actual_bytes := reader.get_buffer(reader.get_length())
	var read_error := reader.get_error()
	reader.close()
	var expected_bytes := text.to_utf8_buffer()
	if read_error != OK:
		push_error("PursuitChanceSurfaceAuditRunner: verification read failed for '%s' (error %d)" % [path, read_error])
		return false
	if actual_bytes != expected_bytes:
		push_error("PursuitChanceSurfaceAuditRunner: verification mismatch for '%s' (expected %d bytes, got %d)" % [path, expected_bytes.size(), actual_bytes.size()])
		return false
	return true


func _fail(message: String) -> void:
	push_error("PursuitChanceSurfaceAuditRunner: " + message)
	print("[pursuit-chance-surface-audit] failed: ", message)
	quit(1)


func _print_usage(error: String) -> void:
	if not error.is_empty():
		print("[pursuit-chance-surface-audit] argument error: ", error)
	print("Usage: godot --headless --path godot -s res://labs/crime_law_lab/sim/pursuit_chance_surface_audit_runner.gd -- \\")
	print("  --pursuit-chance-surface-audit [--seed-start <int>] [--seed-count <positive int>] --out <json>")
