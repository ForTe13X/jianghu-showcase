extends GutTest
## Real source routing and detached day traces. Explicit _place/_walking setups
## below are diagnostics, not claimed player trips or native visual evidence.

const Rules := preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Catalog := preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Layout := preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const View := preload("res://labs/skeleton_lab/presentation/qinghe_life_projection.gd")
const NEW_IDS := ["npc.qinghe.liu_yunniang", "npc.qinghe.liang_sihai",
	"npc.qinghe.song_sao", "npc.qinghe.zhao_yicheng"]
const NEW_HOMES := [[18, 7], [14, 39], [13, 41], [13, 45]]
const NEW_BEDS := [[18, 6], [14, 38], [12, 41], [12, 45]]
const BASE_KEYS := ["id", "site_id", "floor_id", "cell", "activity", "goal_activity",
	"goal_anchor", "hunger", "fatigue", "blocked_reason", "movement_edges"]
const OLD_FIXTURES := [
	"res://data/saves/fixtures/save_v14_civilian_prestate_rich_common.json",
	"res://data/saves/fixtures/save_v14_civilian_prestate_rich_pending_active4.json",
	"res://data/saves/fixtures/save_v14_civilian_prestate_rich_settled_receipt3.json"]


func _resident(life: Dictionary, npc_id: String) -> Dictionary:
	for resident: Dictionary in life["residents"]:
		if resident["id"] == npc_id:
			return resident
	return {}


func _address(value: Dictionary) -> Dictionary:
	return {"site_id": value["site_id"], "floor_id": value["floor_id"], "cell": value["cell"].duplicate()}


func _cell(value: Dictionary) -> Vector2i:
	return Vector2i(value["cell"][0], value["cell"][1])


func _place(life: Dictionary, npc_id: String, anchor_id: String, activity: String) -> void:
	var resident := _resident(life, npc_id)
	var anchor := Catalog.anchor(anchor_id)
	resident["site_id"] = anchor["site_id"]
	resident["floor_id"] = anchor["floor_id"]
	resident["cell"] = anchor["cell"].duplicate()
	resident["activity"] = activity
	resident["goal_activity"] = activity
	resident["goal_anchor"] = anchor_id
	resident["route"] = []
	resident["movement_edges"] = []
	resident["activity_progress"] = 0
	resident["blocked_reason"] = ""
	resident["hunger"] = 0
	resident["fatigue"] = 0


func _next(life: Dictionary, source: Catalog.SourceContext, grain: int = 0) -> Dictionary:
	return Rules.advance_minute_compiled(life, 3,
		(int(life["minute_of_day"]) + 1) % 1440, source, grain)


func test_expansion_is_explicit_and_default_four_person_factory_is_preserved() -> void:
	var old := Rules.initial_state()
	assert_eq(old["schema_version"], 1)
	assert_eq(old["residents"].size(), 4)
	assert_eq(Catalog.NPC_IDS, ["npc.qinghe.a_he", "npc.qinghe.lin_wan",
		"npc.qinghe.lu_qing", "npc.qinghe.shen_shuoshu"])
	assert_eq(Catalog.profiles().size(), 4)
	assert_eq(Rules.roster_ids(old), Catalog.NPC_IDS)
	var expanded := Rules.initial_expanded_state()
	assert_eq(expanded["schema_version"], 2)
	assert_eq(expanded["residents"].size(), 8)
	assert_eq(expanded["minute_of_day"], old["minute_of_day"])
	assert_eq(var_to_bytes(expanded["residents"].slice(0, 4)), var_to_bytes(old["residents"]))
	assert_eq(var_to_bytes(expanded["kitchen"]), var_to_bytes(old["kitchen"]))
	assert_eq(Rules.roster_ids(expanded), Catalog.EXPANDED_NPC_IDS)
	assert_eq(Catalog.expanded_profiles().slice(0, 4), Catalog.profiles())
	assert_true(Rules.is_valid(old))
	assert_true(Rules.is_valid(expanded))
	assert_true(Rules.validate_source(expanded, Layout.life_geometry()))
	expanded["residents"][4]["cell"][0] = 0
	assert_eq(Rules.initial_expanded_state()["residents"][4]["cell"], [18, 7])
	assert_eq(old, Rules.initial_state())


func test_new_homes_are_real_distinct_bed_approaches_and_jobs_keep_named_source_positions() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	assert_not_null(source)
	if source == null:
		return
	var homes_seen: Dictionary = {}
	for index in NEW_IDS.size():
		var profile := Catalog.profile(NEW_IDS[index])
		var home := Catalog.anchor(profile["home_anchor"])
		var work := Catalog.anchor(profile["work_anchor"])
		var original := Layout.npc(NEW_IDS[index])
		assert_eq(home["cell"], NEW_HOMES[index])
		assert_eq(home["floor_id"], "floor_2")
		assert_eq(home["capacity"], 1)
		assert_true(source.address_valid(_address(home)))
		assert_true(Layout.is_solid(Vector2i(NEW_BEDS[index][0], NEW_BEDS[index][1]), home["site_id"], home["floor_id"]))
		assert_eq(absi(NEW_HOMES[index][0] - NEW_BEDS[index][0]) + absi(NEW_HOMES[index][1] - NEW_BEDS[index][1]), 1)
		assert_eq(work["site_id"], original["site_id"])
		assert_eq(work["floor_id"], original["floor_id"])
		assert_eq(_cell(work), original["cell"])
		assert_eq(profile["work_activity"], "work", "new profession labels invent no recipe or wages")
		assert_eq(profile["patrol_anchors"], [])
		assert_false(homes_seen.has(JSON.stringify(_address(home))))
		homes_seen[JSON.stringify(_address(home))] = true
		if home["site_id"] == Catalog.INN:
			assert_false(Layout.sihai_inn_rest_zone().has_point(Layout.cell_center(_cell(home))),
				"assigned resident bed approaches cannot reuse the player's paid rest zone")
		var previous_end := 0
		for period: Dictionary in profile["schedule"]:
			assert_eq(period["start"], previous_end)
			assert_gt(period["end"], period["start"])
			previous_end = period["end"]
		assert_eq(previous_end, 1440)


func test_all_eight_home_routes_roundtrip_through_real_doors_stairs_and_free_cells() -> void:
	var geometry := Layout.life_geometry()
	var source := Rules.compile_source(geometry)
	assert_not_null(source)
	if source == null:
		return
	var before := var_to_bytes(geometry)
	for profile: Dictionary in Catalog.expanded_profiles():
		var home := _address(Catalog.anchor(profile["home_anchor"]))
		for field: String in ["work_anchor", "meal_anchor", "social_anchor"]:
			var target := _address(Catalog.anchor(profile[field]))
			for pair: Array in [[home, target], [target, home]]:
				var path := source.route(pair[0], pair[1])
				assert_false(path.is_empty(), String(profile["id"]) + " " + field)
				if path.is_empty():
					return
				assert_eq(path.back(), pair[1])
				var previous: Dictionary = pair[0]
				var stairs_seen := false
				for step: Dictionary in path:
					assert_true(source.edge_valid(previous, step))
					assert_false(Layout.is_solid(_cell(step), step["site_id"], step["floor_id"]))
					stairs_seen = stairs_seen or source.edge_descriptor(previous, step)["kind"] == "stairs"
					previous = step
				if NEW_IDS.has(profile["id"]):
					assert_true(stairs_seen, "actual floor2 homes require the authored stairs")
	assert_eq(var_to_bytes(geometry), before)


func test_opt_in_upgrade_preserves_old_partial_recipe_rows_and_counters_exactly() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var life := Rules.initial_state()
	_place(life, Catalog.NPC_IDS[0], "cook_a_he", "cook")
	for minute in 5:
		var step := _next(life, source, 1 if minute == 0 else 0)
		assert_true(step["ok"], step["diagnostic"])
		if not step["ok"]:
			return
		life = step["life"]
	assert_eq(life["kitchen"]["escrow_grain"], 1)
	assert_eq(life["kitchen"]["progress"], 5)
	var before := var_to_bytes(life)
	var upgraded := Rules.plan_expand_roster(life, Layout.life_geometry())
	assert_true(upgraded["ok"], upgraded["diagnostic"])
	if not upgraded["ok"]:
		return
	assert_false(upgraded["already_expanded"])
	var expanded: Dictionary = upgraded["life"]
	assert_eq(var_to_bytes(expanded["residents"].slice(0, 4)), var_to_bytes(life["residents"]))
	assert_eq(var_to_bytes(expanded["kitchen"]), var_to_bytes(life["kitchen"]))
	assert_eq(expanded["minute_of_day"], life["minute_of_day"])
	assert_eq(var_to_bytes(life), before)
	var repeated := Rules.plan_expand_roster(expanded, Layout.life_geometry())
	assert_true(repeated["ok"])
	assert_true(repeated["already_expanded"])
	assert_eq(repeated["life"], expanded)
	repeated["life"]["residents"][0]["hunger"] = int(expanded["residents"][0]["hunger"]) + 1
	assert_ne(repeated["life"], expanded)
	for _minute in 7:
		var step := _next(expanded, source)
		assert_true(step["ok"], step["diagnostic"])
		assert_eq(step["grain_consumed"], 0)
		if not step["ok"]:
			return
		expanded = step["life"]
	assert_eq(expanded["kitchen"]["grain_spent"], 1)
	assert_eq(expanded["kitchen"]["produced"], 2)


func test_unused_new_anchor_does_not_invalidate_legacy_geometry_but_upgrade_refuses_it() -> void:
	var geometry := Layout.life_geometry()
	for plane: Dictionary in geometry["planes"]:
		if plane["site_id"] == Catalog.INN and plane["floor_id"] == "floor_2":
			(plane["solid_cells"] as Array).append([14, 39])
			(plane["solid_cells"] as Array).sort_custom(func(a: Array, b: Array):
				return int(a[1]) * 160 + int(a[0]) < int(b[1]) * 160 + int(b[0]))
	var old := Rules.initial_state()
	assert_true(Catalog.geometry_valid(geometry), "schema1 has no unused new inn anchor gate")
	assert_true(Rules.validate_source(old, geometry))
	assert_false(Rules.validate_source(Rules.initial_expanded_state(), geometry))
	var before := var_to_bytes(old)
	var refused := Rules.plan_expand_roster(old, geometry)
	assert_false(refused["ok"])
	assert_false(refused.has("life"))
	assert_eq(var_to_bytes(old), before)


func test_upgrade_refuses_physically_occupied_new_home_without_moving_old_person() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var old := Rules.initial_state()
	var resident := _resident(old, Catalog.NPC_IDS[3])
	var occupied := Catalog.anchor("home_liu_yunniang")
	resident["site_id"] = occupied["site_id"]
	resident["floor_id"] = occupied["floor_id"]
	resident["cell"] = occupied["cell"].duplicate()
	resident["activity"] = "travel"
	resident["route"] = source.route(_address(resident), _address(Catalog.anchor("home_shen_shuoshu")))
	assert_true(Rules.validate_compiled_source(old, source))
	var before := var_to_bytes(old)
	var refused := Rules.plan_expand_roster(old, Layout.life_geometry())
	assert_false(refused["ok"])
	assert_false(refused.has("life"))
	assert_eq(var_to_bytes(old), before, "upgrade cannot clear a real old occupant or rebuild its route")


func test_schema_rosters_remain_closed_and_legacy_cannot_claim_new_anchor() -> void:
	var old := Rules.initial_state()
	var expanded := Rules.initial_expanded_state()
	var missing := old.duplicate(true)
	missing["schema_version"] = 2
	assert_false(Rules.is_valid(missing))
	var extra := expanded.duplicate(true)
	extra["schema_version"] = 1
	assert_false(Rules.is_valid(extra))
	for schema in [0, Rules.RESPONSE_SCHEMA_VERSION + 1, Rules.ASSIGNMENT_SCHEMA_VERSION + 1, 2.0, true]:
		var bad := expanded.duplicate(true)
		bad["schema_version"] = schema
		assert_false(Rules.is_valid(bad))
	var swapped := expanded.duplicate(true)
	(swapped["residents"] as Array).reverse()
	assert_false(Rules.is_valid(swapped))
	var duplicated := expanded.duplicate(true)
	duplicated["residents"][5] = duplicated["residents"][4].duplicate(true)
	assert_false(Rules.is_valid(duplicated))
	old["residents"][0]["goal_anchor"] = "home_liu_yunniang"
	assert_false(Rules.is_valid(old), "schema1 retains its original closed anchor vocabulary")
	assert_eq(Rules.projection(old), [])
	assert_eq(Rules.roster_ids({"schema_version": true}), [])
	assert_eq(Rules.roster_ids({"schema_version": Rules.RESPONSE_SCHEMA_VERSION}), Catalog.EXPANDED_NPC_IDS)
	# Life4 adds sparse presence; its roster remains the same eight actual
	# residents. A version number alone still cannot omit assignments.
	var response := expanded.duplicate(true)
	response["schema_version"] = Rules.RESPONSE_SCHEMA_VERSION
	var adoption: Dictionary = Rules.plan_enable_assignment_presence(response, {}, Layout.life_geometry())
	assert_true(adoption.get("ok", false), str(adoption.get("diagnostic", "")))
	if not adoption.get("ok", false): return
	var current: Dictionary = adoption["life"]
	assert_true(Rules.is_valid(current))
	assert_eq(current["schema_version"], Rules.ASSIGNMENT_SCHEMA_VERSION)
	assert_eq(current["assignments"], {})
	assert_eq(current["residents"], response["residents"], "presence adoption cannot introduce or replace residents")
	assert_eq(Rules.roster_ids(current), Catalog.EXPANDED_NPC_IDS)
	assert_eq(Rules.roster_ids(current).size(), 8)
	var no_assignments := current.duplicate(true)
	no_assignments.erase("assignments")
	assert_false(Rules.is_valid(no_assignments), "Life4 still requires its exact presence child")
	assert_eq(Rules.roster_ids({"schema_version": Rules.ASSIGNMENT_SCHEMA_VERSION}), Catalog.EXPANDED_NPC_IDS)
	assert_eq(Rules.roster_ids({"schema_version": Rules.INJURY_SCHEMA_VERSION}), Catalog.EXPANDED_NPC_IDS)
	assert_eq(Rules.roster_ids({"schema_version": Rules.INJURY_SCHEMA_VERSION + 1}), [])


func test_genuine_old_cold_lives_keep_exact_base_projection_and_never_expand_on_read() -> void:
	for path: String in OLD_FIXTURES:
		var envelope_v: Variant = SaveManager.read_envelope(path)
		assert_true(envelope_v is Dictionary)
		if not envelope_v is Dictionary:
			return
		var life: Dictionary = envelope_v["state"]["qinghe_town"]["life"]
		var before := var_to_bytes(life)
		assert_eq(life["schema_version"], 1)
		assert_true(Rules.validate_source(life, Layout.life_geometry()))
		var rows := Rules.projection(life)
		assert_eq(rows.size(), 4)
		for index in rows.size():
			var row: Dictionary = rows[index]
			assert_eq(row.keys(), BASE_KEYS)
			assert_eq(row["id"], Catalog.NPC_IDS[index])
			assert_eq(row["cell"], life["residents"][index]["cell"])
			assert_eq(row["movement_edges"], life["residents"][index]["movement_edges"])
		var enriched := Rules.activity_projection(life)
		assert_eq(Rules.projection(life), rows)
		assert_eq(enriched.size(), 4)
		assert_eq(var_to_bytes(life), before)
		var cold: Dictionary = bytes_to_var(var_to_bytes(life))
		assert_eq(cold, life)
		assert_eq(Rules.projection(cold), rows)


func test_activity_projection_uses_real_owner_progress_and_keeps_base_dto_unchanged() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var cases := [
		{"id": Catalog.NPC_IDS[0], "anchor": "cook_a_he", "activity": "cook", "minute": 480, "duration": 12},
		{"id": Catalog.NPC_IDS[1], "anchor": "meal_lin_wan", "activity": "eat", "minute": 720, "duration": 8},
		{"id": Catalog.NPC_IDS[3], "anchor": "social_shen_shuoshu", "activity": "social", "minute": 540, "duration": 20},
		{"id": Catalog.NPC_IDS[2], "anchor": "home_lu_qing", "activity": "sleep", "minute": 0, "duration": 60}]
	for example: Dictionary in cases:
		var life := Rules.initial_state()
		life["minute_of_day"] = example["minute"]
		_place(life, example["id"], example["anchor"], example["activity"])
		if example["activity"] == "eat":
			_resident(life, example["id"])["hunger"] = 70
			life["kitchen"] = {"escrow_grain": 0, "progress": 0, "servings": 2,
				"grain_spent": 1, "produced": 2, "eaten": 0}
		if example["activity"] == "sleep":
			_resident(life, example["id"])["fatigue"] = 86
		var advanced := _next(life, source, 1 if example["activity"] == "cook" else 0)
		assert_true(advanced["ok"], advanced["diagnostic"])
		if not advanced["ok"]:
			return
		life = advanced["life"]
		var before := var_to_bytes(life)
		var base := Rules.projection(life)
		var enriched := Rules.activity_projection(life)
		var index := Catalog.NPC_IDS.find(example["id"])
		assert_eq(enriched[index]["activity"], example["activity"])
		assert_eq(enriched[index]["activity_progress"], 1)
		assert_eq(enriched[index]["activity_duration"], example["duration"])
		assert_eq(enriched[index]["reserved_anchor"], Catalog.anchor(example["anchor"]))
		assert_eq(base[index].keys(), BASE_KEYS)
		if example["activity"] == "cook":
			assert_eq(life["residents"][index]["activity_progress"], 0)
			assert_eq(life["kitchen"]["progress"], 1)
		enriched[index]["reserved_anchor"]["cell"][0] = 0
		assert_eq(var_to_bytes(life), before)
		assert_eq(Rules.projection(life), base)
	assert_eq(Rules.activity_projection(null), [])


func test_activity_projection_distinguishes_real_route_lease_from_unadmitted_goal() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var old := Rules.initial_state()
	var walking := _next(old, source)
	assert_true(walking["ok"], walking["diagnostic"])
	if not walking["ok"]:
		return
	var row: Dictionary = Rules.activity_projection(walking["life"])[0]
	assert_eq(row["activity"], "travel")
	assert_eq(row["activity_progress"], 0)
	assert_eq(row["activity_duration"], 0)
	assert_eq(row["reserved_anchor"], Catalog.anchor("cook_a_he"))
	var blocked := Rules.initial_state()
	blocked["residents"][0]["goal_anchor"] = "cook_a_he"
	blocked["residents"][0]["goal_activity"] = "cook"
	blocked["residents"][0]["activity"] = "waiting"
	blocked["residents"][0]["blocked_reason"] = "missing_route"
	assert_true(Rules.validate_compiled_source(blocked, source))
	assert_eq(Rules.activity_projection(blocked)[0]["reserved_anchor"], {})


func test_view_bridge_projects_each_schema_person_once_and_old_statics_remain_legacy() -> void:
	for pair: Array in [[2, Rules.initial_state()], [3, Rules.initial_expanded_state()]]:
		var state := {"player_tile": Layout.TILE_ID,
			"qinghe_town": {"schema_version": pair[0], "a_he_tea_last_day": -1, "life": pair[1]}}
		var before := var_to_bytes(state)
		var roster := View.roster(state)
		assert_eq(roster.size(), 8)
		var seen: Dictionary = {}
		var civil_count := 0
		for npc: Dictionary in roster:
			assert_false(seen.has(npc["id"]))
			seen[npc["id"]] = true
			if npc.has("civil"):
				civil_count += 1
				assert_eq(npc["cell"], _cell(_resident(pair[1], npc["id"])))
				assert_true(npc["civil"].has_all(["activity_progress", "activity_duration", "reserved_anchor"]))
		assert_eq(civil_count, 4 if pair[0] == 2 else 8)
		assert_eq(var_to_bytes(state), before)
	var away := {"player_tile": "tile.qinghe.bamboo_road",
		"qinghe_town": {"schema_version": 3, "life": Rules.initial_expanded_state()}}
	assert_eq(View.roster(away), [], "away source cannot render a second named Town resident")


func test_expanded_actual_day_reaches_all_jobs_returns_home_and_conserves_one_finite_kitchen() -> void:
	var life := Rules.initial_expanded_state()
	var source := Rules.compile_source(Layout.life_geometry())
	assert_not_null(source)
	if source == null:
		return
	var opening := var_to_bytes(life)
	var grain := 50
	var seen_work: Dictionary = {}
	var left_home: Dictionary = {}
	var returned_home: Dictionary = {}
	var new_stairs: Dictionary = {}
	var cooked := false
	for step_index in 1440:
		if step_index == 379:
			var cold: Dictionary = bytes_to_var(var_to_bytes(life))
			assert_eq(_next(cold, source, grain), _next(life, source, grain), "cold copy preserves the next exact minute")
		var advanced := _next(life, source, grain)
		assert_true(advanced["ok"], advanced["diagnostic"])
		if not advanced["ok"]:
			return
		grain -= int(advanced["grain_consumed"])
		life = advanced["life"]
		assert_gte(grain, 0)
		assert_eq(grain + int(life["kitchen"]["grain_spent"]), 50)
		assert_eq(int(life["kitchen"]["grain_spent"]) * 2,
			int(life["kitchen"]["produced"]) + int(life["kitchen"]["escrow_grain"]) * 2)
		assert_eq(int(life["kitchen"]["produced"]), int(life["kitchen"]["servings"]) + int(life["kitchen"]["eaten"]))
		var occupied: Dictionary = {}
		for resident: Dictionary in life["residents"]:
			var npc_id: String = resident["id"]
			var profile := Catalog.profile(npc_id)
			var address := _address(resident)
			var home := _address(Catalog.anchor(profile["home_anchor"]))
			var key := JSON.stringify(address)
			assert_false(occupied.has(key), "eight physical residents cannot overlap")
			occupied[key] = true
			assert_lte((resident["movement_edges"] as Array).size(), 2)
			for edge: Dictionary in resident["movement_edges"]:
				assert_true(source.edge_valid(edge["from"], edge["to"]))
				if NEW_IDS.has(npc_id) and edge["kind"] == "stairs":
					new_stairs[npc_id] = true
			if address != home:
				left_home[npc_id] = true
			elif left_home.has(npc_id) and resident["activity"] in ["rest", "sleep"]:
				returned_home[npc_id] = true
			if address == _address(Catalog.anchor(profile["work_anchor"])) and resident["activity"] == "work":
				seen_work[npc_id] = true
		for event: Dictionary in advanced["events"]:
			if event["kind"] == "recipe_completed":
				cooked = true
				assert_eq(event["npc_id"], "npc.qinghe.a_he", "Song Sao's generic work cannot invent a second kitchen")
	for npc_id: String in Catalog.EXPANDED_NPC_IDS:
		assert_true(seen_work.has(npc_id), "actual work attendance: " + npc_id)
		assert_true(left_home.has(npc_id), "actual home departure: " + npc_id)
		assert_true(returned_home.has(npc_id), "actual night home return: " + npc_id)
	for npc_id: String in NEW_IDS:
		assert_true(new_stairs.has(npc_id), "accepted actual stair travel: " + npc_id)
	assert_true(cooked)
	assert_gt(life["kitchen"]["eaten"], 0)
	assert_true(Rules.validate_compiled_source(life, source))
	assert_eq(var_to_bytes(Rules.initial_expanded_state()), opening)
