extends GutTest
## Detached rules tests use actual authored geometry. _place is an explicit
## diagnostic setup, not evidence that an NPC travelled to that position.

const Rules = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Catalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const A_HE := "npc.qinghe.a_he"
const LIN := "npc.qinghe.lin_wan"
const LU := "npc.qinghe.lu_qing"
const SHEN := "npc.qinghe.shen_shuoshu"


func _resident(life: Dictionary, id: String) -> Dictionary:
	for value in life["residents"]:
		if value["id"] == id:
			return value
	return {}


func _address(value: Dictionary) -> Dictionary:
	return {"site_id": value["site_id"], "floor_id": value["floor_id"],
		"cell": (value["cell"] as Array).duplicate()}


func _place(life: Dictionary, id: String, anchor_id: String, activity: String) -> void:
	var resident := _resident(life, id)
	var anchor := Catalog.anchor(anchor_id)
	resident["site_id"] = anchor["site_id"]
	resident["floor_id"] = anchor["floor_id"]
	resident["cell"] = anchor["cell"].duplicate()
	resident["goal_anchor"] = anchor_id
	resident["goal_activity"] = activity
	resident["activity"] = activity
	resident["route"] = []
	resident["movement_edges"] = []
	resident["activity_progress"] = 0
	resident["blocked_reason"] = ""
	resident["hunger"] = 0
	resident["fatigue"] = 0


func _quiet_needs(life: Dictionary) -> void:
	for resident in life["residents"]:
		resident["hunger"] = 0
		resident["fatigue"] = 70


## Cold-state diagnostic construction; subsequent motion must use real edges.
func _walking_home(life: Dictionary, id: String, address: Dictionary,
		home_anchor: String, source: Catalog.SourceContext) -> void:
	var resident := _resident(life, id)
	resident["site_id"] = address["site_id"]
	resident["floor_id"] = address["floor_id"]
	resident["cell"] = (address["cell"] as Array).duplicate()
	resident["goal_anchor"] = home_anchor
	resident["goal_activity"] = "sleep"
	resident["activity"] = "travel"
	resident["route"] = source.route(address, _address(Catalog.anchor(home_anchor)))
	resident["movement_edges"] = []
	resident["activity_progress"] = 0
	resident["blocked_reason"] = ""


func _next(life: Dictionary, source: Catalog.SourceContext, grain: int = 0) -> Dictionary:
	var minute := (int(life["minute_of_day"]) + 1) % 1440
	return Rules.advance_minute_compiled(life, 4 if minute != 0 else 5, minute, source, grain)


func test_initial_home_state_has_closed_roster_no_duplicate_day_and_no_free_food() -> void:
	var life := Rules.initial_state()
	assert_eq(life.keys(), ["schema_version", "minute_of_day", "residents", "kitchen"])
	assert_eq(life["minute_of_day"], 480)
	assert_eq(life["residents"].map(func(row: Dictionary): return row["id"]), [A_HE, LIN, LU, SHEN])
	assert_eq(life["kitchen"], {"escrow_grain": 0, "progress": 0, "servings": 0,
		"grain_spent": 0, "produced": 0, "eaten": 0})
	assert_true(Rules.is_valid(life))
	assert_true(Rules.validate_source(life, Layout.life_geometry()))
	for row in life["residents"]:
		assert_eq(_address(row), _address(Catalog.anchor(Catalog.profile(row["id"])["home_anchor"])))
		assert_false(row.has("current_day"))
		assert_eq(row["route"], [])
		assert_eq(row["movement_edges"], [])
	var second := Rules.initial_state()
	second["residents"][0]["cell"][0] += 1
	assert_ne(second, life, "Factories cannot share mutable home cells")


func test_strict_shape_and_conservation_refuse_malformed_cold_records_without_errors() -> void:
	var initial := Rules.initial_state()
	var bad: Array = [null, [], {}, {"schema_version": 1}]
	for field in ["minute_of_day", "schema_version"]:
		for invalid in [-1, 1440, 1.5, true, "1"]:
			var value := initial.duplicate(true)
			value[field] = invalid
			bad.append(value)
	for invalid in [null, "cell", [1], [1, 2, 3], [1.0, 2], [-1, 2]]:
		var value := initial.duplicate(true)
		value["residents"][0]["cell"] = invalid
		bad.append(value)
	var unknown := initial.duplicate(true)
	unknown["residents"][0]["private_bonus"] = 5
	bad.append(unknown)
	var swapped := initial.duplicate(true)
	swapped["residents"].reverse()
	bad.append(swapped)
	var minted := initial.duplicate(true)
	minted["kitchen"]["servings"] = 2
	bad.append(minted)
	var unbacked := initial.duplicate(true)
	unbacked["kitchen"]["produced"] = 2
	unbacked["kitchen"]["servings"] = 2
	bad.append(unbacked)
	for value in bad:
		assert_false(Rules.is_valid(value))
	assert_eq(initial, Rules.initial_state())


func test_work_counter_keeps_exact_duration_boundary_and_rejects_invalid_cold_progress() -> void:
	var life := Rules.initial_state()
	life["minute_of_day"] = 780
	_place(life, A_HE, "work_a_he", "work")
	_resident(life, A_HE)["activity_progress"] = 29
	assert_true(Rules.is_valid(life))
	for invalid in [-1, 30, 29.5, true]:
		var bad := life.duplicate(true)
		_resident(bad, A_HE)["activity_progress"] = invalid
		assert_false(Rules.is_valid(bad), "cold progress remains bounded and integer-only")
	var source := Rules.compile_source(Layout.life_geometry())
	var before := life.duplicate(true)
	var completed := _next(life, source)
	assert_true(completed["ok"], completed["diagnostic"])
	if not completed["ok"]:
		return
	assert_eq(_resident(completed["life"], A_HE)["activity_progress"], 0)
	assert_eq(_resident(completed["life"], A_HE)["activity"], "work")
	assert_eq(completed["events"], [{"kind": "activity_completed", "npc_id": A_HE,
		"activity": "work", "day": 4, "minute": 781}])
	assert_true(Rules.validate_compiled_source(completed["life"], source))
	assert_eq(life, before)


func test_source_validation_refuses_teleport_route_false_edge_and_foreign_bed() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	assert_not_null(source)
	var jump := Rules.initial_state()
	var actor := _resident(jump, A_HE)
	actor["goal_anchor"] = "cook_a_he"
	actor["goal_activity"] = "cook"
	actor["activity"] = "travel"
	actor["route"] = [_address(Catalog.anchor("cook_a_he"))]
	assert_true(Rules.is_valid(jump), "Structurally valid data still needs geometric admission")
	assert_false(Rules.validate_compiled_source(jump, source))
	var edge := Rules.initial_state()
	actor = _resident(edge, A_HE)
	actor["activity"] = "travel"
	var from := _address(actor)
	from["cell"][0] += 10
	actor["movement_edges"] = [{"from": from, "to": _address(actor), "kind": "cardinal", "link_id": ""}]
	assert_true(Rules.is_valid(edge))
	assert_false(Rules.validate_compiled_source(edge, source))
	var foreign := Rules.initial_state()
	_place(foreign, A_HE, "home_lin_wan", "sleep")
	# Move Lin diagnostically to his authored work position to isolate ownership.
	_place(foreign, LIN, "work_lin_wan", "work")
	assert_true(Rules.is_valid(foreign))
	assert_false(Rules.validate_compiled_source(foreign, source), "A legal cell is not another resident's bed authority")


func test_initial_departure_accepts_two_edges_without_work_or_grain_on_travel_minute() -> void:
	var geometry := Layout.life_geometry()
	var source := Rules.compile_source(geometry)
	var life := Rules.initial_state()
	var before := life.duplicate(true)
	var result := _next(life, source, 8)
	assert_true(result["ok"], result["diagnostic"])
	assert_eq(life, before)
	assert_eq(result.keys(), ["ok", "life", "grain_consumed", "events", "diagnostic"])
	assert_eq(result["grain_consumed"], 0)
	assert_eq(result["life"]["kitchen"]["progress"], 0)
	var moved := _resident(result["life"], A_HE)
	assert_eq(moved["activity"], "travel")
	assert_eq(moved["movement_edges"].size(), 2)
	assert_eq(moved["activity_progress"], 0)
	for accepted in moved["movement_edges"]:
		assert_true(source.edge_valid(accepted["from"], accepted["to"]))
	assert_true(Rules.validate_compiled_source(result["life"], source))
	assert_eq(_address(moved), moved["movement_edges"].back()["to"])


func test_committed_actual_home_to_cook_route_crosses_real_portal_and_reaches_goal_without_teleport() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var life := Rules.initial_state()
	var expected := source.route(_address(_resident(life, A_HE)), _address(Catalog.anchor("cook_a_he")))
	assert_gt(expected.size(), 2)
	var accepted: Array = []
	var saw_portal := false
	for _minute in 220:
		var result := _next(life, source, 0)
		assert_true(result["ok"], result["diagnostic"])
		if not result["ok"]:
			return
		life = result["life"]
		var actor := _resident(life, A_HE)
		for edge in actor["movement_edges"]:
			accepted.append(edge["to"].duplicate(true))
			saw_portal = saw_portal or edge["kind"] == "door"
			assert_true(source.edge_valid(edge["from"], edge["to"]))
		assert_lte(actor["movement_edges"].size(), 2)
		assert_eq(result["grain_consumed"], 0)
		if _address(actor) == _address(Catalog.anchor("cook_a_he")):
			break
	assert_eq(accepted, expected, "The committed route cannot change into a shortcut while travelling")
	assert_true(saw_portal)
	assert_eq(_address(_resident(life, A_HE)), _address(Catalog.anchor("cook_a_he")))
	assert_eq(life["kitchen"]["produced"], 0)
	# The long actual commute must still permit work, rather than an endless
	# exhausted return-home loop that would leave the food chain inert.
	for index in 12:
		var result := _next(life, source, 1 if index == 0 else 0)
		assert_true(result["ok"], result["diagnostic"])
		assert_eq(result["grain_consumed"], 1 if index == 0 else 0)
		life = result["life"]
	assert_eq(life["kitchen"]["produced"], 2)
	assert_eq(life["kitchen"]["grain_spent"], 1)


func test_cooking_reserves_one_real_grain_then_produces_two_after_twelve_active_minutes() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var life := Rules.initial_state()
	_quiet_needs(life)
	_place(life, A_HE, "cook_a_he", "cook")
	assert_true(Rules.validate_compiled_source(life, source))
	var grain := 1
	for index in 12:
		var before := life.duplicate(true)
		var result := _next(life, source, grain)
		assert_true(result["ok"], result["diagnostic"])
		assert_eq(life, before)
		assert_eq(result["grain_consumed"], 1 if index == 0 else 0)
		grain -= int(result["grain_consumed"])
		life = result["life"]
		assert_eq(life["kitchen"]["grain_spent"], 1)
		assert_eq(life["kitchen"]["produced"], 2 if index == 11 else 0)
		assert_eq(life["kitchen"]["escrow_grain"], 0 if index == 11 else 1)
	assert_eq(grain, 0)
	assert_eq(life["kitchen"], {"escrow_grain": 0, "progress": 0, "servings": 2,
		"grain_spent": 1, "produced": 2, "eaten": 0})
	assert_true(Rules.validate_compiled_source(life, source))


func test_partial_recipe_survives_rest_and_cold_copy_without_second_grain_debit() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var life := Rules.initial_state()
	_quiet_needs(life)
	_place(life, A_HE, "cook_a_he", "cook")
	for index in 3:
		life = _next(life, source, 1 if index == 0 else 0)["life"]
	assert_eq(life["kitchen"]["progress"], 3)
	assert_true(Rules.validate_compiled_source(life.duplicate(true), source))
	_resident(life, A_HE)["fatigue"] = 100
	var interrupted := _next(life, source, 0)
	assert_true(interrupted["ok"], interrupted["diagnostic"])
	assert_eq(interrupted["grain_consumed"], 0)
	assert_eq(interrupted["life"]["kitchen"], life["kitchen"])
	assert_eq(_resident(interrupted["life"], A_HE)["goal_activity"], "rest")
	life = interrupted["life"].duplicate(true)
	# Explicit diagnostic resume at the real work stance; no journey claim.
	_place(life, A_HE, "cook_a_he", "cook")
	for _index in 9:
		var result := _next(life, source, 0)
		assert_true(result["ok"], result["diagnostic"])
		assert_eq(result["grain_consumed"], 0)
		life = result["life"]
	assert_eq(life["kitchen"]["produced"], 2)
	assert_eq(life["kitchen"]["grain_spent"], 1)


func test_empty_grain_and_full_pantry_wait_without_production_or_free_needs() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var life := Rules.initial_state()
	_quiet_needs(life)
	_place(life, A_HE, "cook_a_he", "cook")
	var empty := _next(life, source, 0)
	assert_true(empty["ok"])
	assert_eq(empty["grain_consumed"], 0)
	assert_eq(empty["life"]["kitchen"], life["kitchen"])
	assert_eq(_resident(empty["life"], A_HE)["blocked_reason"], "no_grain")
	assert_eq(_resident(empty["life"], A_HE)["hunger"], 0)
	life["kitchen"] = {"escrow_grain": 0, "progress": 0, "servings": 8,
		"grain_spent": 4, "produced": 8, "eaten": 0}
	assert_true(Rules.validate_compiled_source(life, source))
	var full := _next(life, source, 1)
	assert_true(full["ok"])
	assert_eq(full["grain_consumed"], 0)
	assert_eq(full["life"]["kitchen"], life["kitchen"])
	assert_eq(_resident(full["life"], A_HE)["blocked_reason"], "pantry_full")


func test_eating_needs_real_serving_real_stance_and_eight_activity_minutes() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var life := Rules.initial_state()
	_quiet_needs(life)
	life["minute_of_day"] = 730
	_place(life, SHEN, "meal_shen_shuoshu", "eat")
	_resident(life, SHEN)["hunger"] = 60
	life["kitchen"] = {"escrow_grain": 0, "progress": 0, "servings": 2,
		"grain_spent": 1, "produced": 2, "eaten": 0}
	for index in 8:
		var result := _next(life, source, 0)
		assert_true(result["ok"], result["diagnostic"])
		life = result["life"]
		assert_eq(life["kitchen"]["eaten"], 1 if index == 7 else 0)
	assert_eq(life["kitchen"]["servings"], 1)
	assert_eq(_resident(life, SHEN)["hunger"], 20)
	assert_true(Rules.validate_compiled_source(life, source))
	var no_food := Rules.initial_state()
	no_food["minute_of_day"] = 730
	_place(no_food, SHEN, "meal_shen_shuoshu", "eat")
	_resident(no_food, SHEN)["hunger"] = 60
	var waiting := _next(no_food, source, 0)
	assert_true(waiting["ok"])
	assert_eq(_resident(waiting["life"], SHEN)["blocked_reason"], "no_food")
	assert_eq(_resident(waiting["life"], SHEN)["hunger"], 60)


func test_transit_through_empty_reserved_home_keeps_both_legal_committed_routes() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var life := Rules.initial_state()
	life["minute_of_day"] = 22
	_quiet_needs(life)
	_place(life, A_HE, "work_a_he", "work")
	_walking_home(life, A_HE, _address(_resident(life, A_HE)), "home_a_he", source)
	var home := _address(Catalog.anchor("home_a_he"))
	var approach := home.duplicate(true)
	approach["cell"] = [int(home["cell"][0]) + 1, int(home["cell"][1]) - 1]
	_walking_home(life, LU, approach, "home_lu_qing", source)
	var lu_route: Array = _resident(life, LU)["route"]
	assert_gte(lu_route.size(), 3)
	if lu_route.size() < 3:
		return
	assert_eq(lu_route[1], home, "the real two-edge approach must cross the empty reserved home")
	assert_true(Rules.validate_compiled_source(life, source))
	var before := life.duplicate(true)
	var result := _next(life, source)
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]:
		return
	var after: Dictionary = result["life"]
	assert_eq(life, before)
	assert_eq(_address(_resident(after, LU)), home, "transit occupies the actual accepted cell")
	assert_eq(_resident(after, LU)["goal_anchor"], "home_lu_qing")
	assert_eq(_resident(after, A_HE)["goal_anchor"], "home_a_he")
	assert_false((_resident(after, A_HE)["route"] as Array).is_empty())
	assert_ne(_address(_resident(after, A_HE)), home)
	assert_true(Rules.validate_compiled_source(after, source))
	var following := _next(after, source)
	assert_true(following["ok"], following["diagnostic"])
	if following["ok"]:
		assert_true(Rules.validate_compiled_source(following["life"], source))
		assert_ne(_address(_resident(following["life"], LU)), home)
	# Passing through a cell does not authorize claiming another resident's bed.
	var foreign := after.duplicate(true)
	var claimant := _resident(foreign, LU)
	claimant["goal_anchor"] = "home_a_he"
	claimant["activity"] = "sleep"
	claimant["route"] = []
	claimant["movement_edges"] = []
	assert_true(Rules.is_valid(foreign))
	assert_false(Rules.validate_compiled_source(foreign, source))


func test_duplicate_cold_walking_poses_with_different_goals_are_rejected() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var life := Rules.initial_state()
	var corridor := {"site_id": Catalog.RESIDENCE, "floor_id": "floor_1", "cell": [14, 95]}
	_walking_home(life, A_HE, corridor, "home_a_he", source)
	_walking_home(life, LU, corridor, "home_lu_qing", source)
	assert_true(Rules.is_valid(life), "each route and record has a legitimate shape")
	assert_false(Rules.validate_compiled_source(life, source), "different future goals cannot allow a physical overlap")
	var before := life.duplicate(true)
	var rejected := _next(life, source)
	assert_false(rejected["ok"])
	assert_eq(rejected["life"], before)
	assert_eq(life, before)


func test_full_capacity_preserves_waiting_pose_and_retry_uses_newly_free_route() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var life := Rules.initial_state()
	var lin := _resident(life, LIN)
	var cook := Catalog.anchor("cook_a_he")
	lin["site_id"] = cook["site_id"]
	lin["floor_id"] = cook["floor_id"]
	lin["cell"] = cook["cell"].duplicate()
	lin["route"] = source.route(_address(lin), _address(Catalog.anchor("home_lin_wan")))
	lin["activity"] = "travel"
	assert_true(Rules.validate_compiled_source(life, source))
	var home := _address(_resident(life, A_HE))
	var full := _next(life, source, 1)
	assert_true(full["ok"], full["diagnostic"])
	assert_eq(_address(_resident(full["life"], A_HE)), home)
	assert_eq(_resident(full["life"], A_HE)["blocked_reason"], "capacity")
	assert_eq(full["grain_consumed"], 0)
	assert_true(Rules.validate_compiled_source(full["life"], source))
	var retry := _next(full["life"], source, 1)
	assert_true(retry["ok"], retry["diagnostic"])
	assert_eq(_resident(retry["life"], A_HE)["activity"], "travel")
	assert_eq(_resident(retry["life"], A_HE)["movement_edges"].size(), 2)


func test_missing_source_route_does_not_teleport_or_reserve_grain() -> void:
	var geometry := Layout.life_geometry()
	for plane in geometry["planes"]:
		if plane["site_id"] != Catalog.RESIDENCE or plane["floor_id"] != "floor_1":
			continue
		var occupied: Dictionary = {}
		for cell in plane["solid_cells"]:
			occupied["%d,%d" % cell] = cell
		for cell in [[10, 96], [12, 96], [11, 95], [11, 97]]:
			occupied["%d,%d" % cell] = cell
		var solids: Array = occupied.values()
		solids.sort_custom(func(a: Array, b: Array): return int(a[1]) * 160 + int(a[0]) < int(b[1]) * 160 + int(b[0]))
		plane["solid_cells"] = solids
	var source := Rules.compile_source(geometry)
	assert_not_null(source, "Isolating a standing home cell must not corrupt the geometry DTO")
	if source == null:
		return
	var life := Rules.initial_state()
	assert_true(Rules.validate_compiled_source(life, source))
	var before := _address(_resident(life, A_HE))
	var blocked := _next(life, source, 1)
	assert_true(blocked["ok"], blocked["diagnostic"])
	assert_eq(_address(_resident(blocked["life"], A_HE)), before)
	assert_eq(_resident(blocked["life"], A_HE)["blocked_reason"], "missing_route")
	assert_eq(_resident(blocked["life"], A_HE)["movement_edges"], [])
	assert_eq(blocked["grain_consumed"], 0)
	assert_eq(blocked["life"]["kitchen"]["produced"], 0)


func test_compiled_source_is_private_snapshot_and_projection_cannot_mutate_life() -> void:
	var geometry := Layout.life_geometry()
	var source := Rules.compile_source(geometry)
	var life := Rules.initial_state()
	geometry["planes"].clear()
	assert_true(Rules.validate_compiled_source(life, source))
	assert_false(Rules.validate_source(life, geometry))
	assert_false(Rules.validate_compiled_source(life, Catalog.SourceContext.new()))
	assert_false(Rules.validate_compiled_source(life, null))
	var view := Rules.projection(life)
	view[0]["cell"][0] += 100
	view[0]["movement_edges"].append({"forged": true})
	assert_eq(life, Rules.initial_state())
	assert_false(_next(life, null, 0)["ok"])
	var rejected := Rules.advance_minute_compiled(life, 4, 480, source, 0)
	assert_false(rejected["ok"])
	assert_eq(rejected["life"], life)
	assert_eq(rejected["grain_consumed"], 0)
	assert_false(Rules.advance_minute_compiled(life, -1, 481, source, 0)["ok"])
	assert_false(Rules.advance_minute_compiled(life, 4, 481, source, -1)["ok"])


func test_same_minute_trace_is_deterministic_and_distinct_authored_work_has_no_free_wages() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var first := Rules.initial_state()
	var second := first.duplicate(true)
	for _minute in 90:
		var a := _next(first, source, 0)
		var b := _next(second, source, 0)
		assert_true(a["ok"], a["diagnostic"])
		assert_eq(a, b)
		if not a["ok"]:
			return
		first = a["life"]
		second = b["life"]
		assert_true(Rules.validate_compiled_source(first, source))
		assert_eq(first["kitchen"]["grain_spent"], 0)
		assert_eq(first["kitchen"]["produced"], 0)
	var jobs := Rules.initial_state()
	jobs["minute_of_day"] = 660
	_place(jobs, A_HE, "cook_a_he", "cook")
	_place(jobs, LIN, "work_lin_wan", "work")
	_place(jobs, LU, "patrol_lu_west", "patrol")
	_resident(jobs, LU)["activity"] = "travel" # First stationary patrol minute after arrival.
	_place(jobs, SHEN, "work_shen_shuoshu", "work")
	var working := _next(jobs, source, 1)
	assert_true(working["ok"], working["diagnostic"])
	assert_eq(Rules.projection(working["life"]).map(func(row: Dictionary): return row["activity"]),
		["cook", "work", "patrol", "work"])
	assert_eq(working["life"].keys(), ["schema_version", "minute_of_day", "residents", "kitchen"])
	assert_eq(working["grain_consumed"], 1)
	assert_eq(working["life"]["kitchen"]["produced"], 0)

## Diagnostic reproduction of the actual optimized05 three-day tea-door jam.
## Only Rules initialization is arranged here; all following moves use admitted
## source edges. Kitchen17 grains/32 produced/32 eaten/one escrow is retained.
func _blocked_tea_door_life(source: Catalog.SourceContext) -> Dictionary:
	var life := Rules.initial_state()
	life["kitchen"] = {"grain_spent": 17, "produced": 32, "eaten": 32,
		"escrow_grain": 1, "progress": 1, "servings": 0}
	var poses: Array = [
		{"id": A_HE, "site": "street", "floor": "exterior", "cell": [53, 21], "goal": "cook_a_he", "activity": "cook"},
		{"id": LIN, "site": "street", "floor": "exterior", "cell": [53, 20], "goal": "meal_lin_wan", "activity": "eat"},
		{"id": LU, "site": "street", "floor": "exterior", "cell": [53, 19], "goal": "meal_lu_qing", "activity": "eat"},
		{"id": SHEN, "site": Catalog.TEAHOUSE, "floor": "floor_1", "cell": [53, 18], "goal": "home_shen_shuoshu", "activity": "rest"}]
	for row: Dictionary in poses:
		var resident := _resident(life, row["id"])
		resident["site_id"] = row["site"]
		resident["floor_id"] = row["floor"]
		resident["cell"] = (row["cell"] as Array).duplicate()
		resident["goal_anchor"] = row["goal"]
		resident["goal_activity"] = row["activity"]
		resident["activity"] = "waiting"
		resident["blocked_reason"] = "occupied_route"
		resident["hunger"] = 100
		resident["fatigue"] = 100
		resident["route"] = source.route(_address(resident), _address(Catalog.anchor(row["goal"])))
	return life


func _assert_traffic_transition(before: Dictionary, after: Dictionary,
		source: Catalog.SourceContext) -> void:
	assert_true(Rules.validate_compiled_source(after, source))
	var occupied: Dictionary = {}
	for resident: Dictionary in after["residents"]:
		var position := _address(resident)
		var key := JSON.stringify(position)
		assert_false(occupied.has(key), "accepted movement never duplicates a full plane/cell")
		occupied[key] = true
		var previous := _address(_resident(before, resident["id"]))
		var edges: Array = resident["movement_edges"]
		assert_lte(edges.size(), 2, "a side step spends the same two-edge minute budget")
		for edge: Dictionary in edges:
			assert_eq(edge["from"], previous, "each recorded edge begins at the real prior accepted pose")
			assert_eq(edge, source.edge_descriptor(previous, edge["to"]))
			previous = edge["to"]
		assert_eq(position, previous, "no accepted edges means no changed pose")
	var kitchen: Dictionary = after["kitchen"]
	assert_eq(int(kitchen["grain_spent"]) * 2, int(kitchen["produced"]) + 2 * int(kitchen["escrow_grain"]))
	assert_eq(int(kitchen["produced"]), int(kitchen["servings"]) + int(kitchen["eaten"]))


func test_actual_tea_door_head_on_yields_off_the_contenders_exit_lane() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var life := _blocked_tea_door_life(source)
	assert_true(Rules.validate_compiled_source(life, source))
	var original := life.duplicate(true)
	var result := _next(life, source, 0)
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]:
		return
	var after: Dictionary = result["life"]
	_assert_traffic_transition(life, after, source)
	assert_eq(_resident(after, LU)["cell"], [54, 19],
		"west52,19 is Shen's second step; the real empty east pocket must be used")
	assert_eq(_resident(after, LU)["movement_edges"].size(), 1, "yield stops for the rest of this minute")
	assert_eq(_resident(after, LU)["goal_anchor"], "meal_lu_qing")
	assert_eq(_address(_resident(after, SHEN)), {"site_id": "street", "floor_id": "exterior", "cell": [52, 19]})
	assert_eq(_resident(after, SHEN)["movement_edges"].size(), 2)
	for id: String in [A_HE, LIN]:
		assert_eq(_address(_resident(after, id)), _address(_resident(life, id)), "the ordinary queue remains in place")
		assert_eq(_resident(after, id)["movement_edges"], [])
	assert_eq(after["kitchen"], life["kitchen"], "yield cannot cook, debit grain or grant food")
	assert_eq(result["grain_consumed"], 0)
	assert_eq(life, original)


func test_traffic_replay_finishes_owed_recipe_without_another_grain_or_pingpong() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var replay_source := Rules.compile_source(Layout.life_geometry())
	var life := _blocked_tea_door_life(source)
	var replay := life.duplicate(true)
	var original := life.duplicate(true)
	var grain_consumed := 0
	# Fatigue100 legitimately sends residents home before the suspended meal.
	# Allow the actual home/rest/return commute; no needs or stock are reset.
	for _minute in 480:
		var result := _next(life, source, 0)
		var repeated := _next(replay, replay_source, 0)
		assert_eq(result, repeated, "cold replay and independently warmed source caches remain exact")
		assert_true(result["ok"], result["diagnostic"])
		if not result["ok"]:
			return
		_assert_traffic_transition(life, result["life"], source)
		grain_consumed += int(result["grain_consumed"])
		life = result["life"]
		replay = repeated["life"]
	assert_eq(grain_consumed, 0, "the pre-existing one-grain escrow is never charged twice")
	assert_eq(life["kitchen"]["grain_spent"], 17)
	assert_eq(life["kitchen"]["produced"], 34, "the owed two servings must complete after legal circulation resumes")
	assert_eq(life["kitchen"]["escrow_grain"], 0)
	assert_eq(life["kitchen"]["progress"], 0)
	assert_ne(life["residents"], original["residents"], "the four-resident permanent queue must be broken")


func test_head_on_without_a_source_real_perpendicular_pocket_waits_without_swapping() -> void:
	var geometry := Layout.life_geometry()
	for plane: Dictionary in geometry["planes"]:
		if plane["site_id"] != "street" or plane["floor_id"] != "exterior":
			continue
		var solids: Array = plane["solid_cells"]
		for cell: Array in [[52, 19], [54, 19]]:
			if not solids.has(cell):
				solids.append(cell)
		solids.sort_custom(func(a: Array, b: Array) -> bool:
			return int(a[1]) * 160 + int(a[0]) < int(b[1]) * 160 + int(b[0]))
	var source := Rules.compile_source(geometry)
	assert_not_null(source, "diagnostic pocket blockers preserve all authored anchors and reciprocal portals")
	if source == null:
		return
	var life := _blocked_tea_door_life(source)
	assert_true(Rules.validate_compiled_source(life, source))
	var result := _next(life, source, 0)
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]:
		return
	_assert_traffic_transition(life, result["life"], source)
	for id: String in [A_HE, LIN, LU, SHEN]:
		assert_eq(_address(_resident(result["life"], id)), _address(_resident(life, id)))
		assert_eq(_resident(result["life"], id)["movement_edges"], [])
		assert_eq(_resident(result["life"], id)["blocked_reason"], "occupied_route")
	assert_eq(result["life"]["kitchen"], life["kitchen"])
	assert_eq(result["grain_consumed"], 0)


func test_non_opposing_tea_queue_waits_instead_of_side_stepping() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var life := _blocked_tea_door_life(source)
	var shen := _resident(life, SHEN)
	var work := Catalog.anchor("work_shen_shuoshu")
	shen["cell"] = work["cell"].duplicate()
	shen["route"] = source.route(_address(shen), _address(Catalog.anchor("home_shen_shuoshu")))
	assert_true(Rules.validate_compiled_source(life, source))
	var result := _next(life, source, 0)
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]:
		return
	_assert_traffic_transition(life, result["life"], source)
	for id: String in [A_HE, LIN]:
		assert_eq(_address(_resident(result["life"], id)), _address(_resident(life, id)))
		assert_eq(_resident(result["life"], id)["movement_edges"], [])
		assert_eq(_resident(result["life"], id)["blocked_reason"], "occupied_route")
	assert_eq(_resident(result["life"], LU)["movement_edges"].size(), 2,
		"the free lead resident still follows its original route")


func test_hunger_uses_absolute_ten_minute_boundaries_and_cold_copy_keeps_phase() -> void:
	var source := Rules.compile_source(Layout.life_geometry())
	var life := Rules.initial_state()
	life["minute_of_day"] = 488
	_place(life, A_HE, "cook_a_he", "cook")
	_resident(life, A_HE)["hunger"] = 59
	_resident(life, A_HE)["fatigue"] = 84
	var before := life.duplicate(true)
	var first := _next(life, source, 0)
	assert_true(first["ok"], first["diagnostic"])
	if not first["ok"]:
		return
	assert_eq(first["life"]["minute_of_day"], 489)
	assert_eq(_resident(first["life"], A_HE)["hunger"], 59)
	assert_eq(_resident(first["life"], A_HE)["fatigue"], 84)
	var cold: Dictionary = (first["life"] as Dictionary).duplicate(true)
	var boundary := _next(first["life"], source, 0)
	var reloaded := _next(cold, Rules.compile_source(Layout.life_geometry()), 0)
	assert_true(boundary["ok"], boundary["diagnostic"])
	assert_eq(boundary, reloaded, "the persisted minute supplies the phase; no hidden hunger counter exists")
	if not boundary["ok"]:
		return
	assert_eq(_resident(boundary["life"], A_HE)["hunger"], 60)
	assert_eq(_resident(boundary["life"], A_HE)["fatigue"], 85, "the existing five-minute fatigue boundary is unchanged")
	var following := _next(boundary["life"], source, 0)
	assert_true(following["ok"], following["diagnostic"])
	if following["ok"]:
		assert_eq(_resident(following["life"], A_HE)["hunger"], 60)
	assert_eq(life, before)


func test_legacy_four_person_first_day_reaches_all_jobs_and_both_tea_work_anchors_with_finite_grain() -> void:
	var state: Dictionary = SkeletonGameState.new_hex_game(43)
	var source_state_before := var_to_bytes(state)
	# Preserve the explicit historical schema1 route after production NewGame
	# adopts schema2. No resident is preplaced or its needs quieted here.
	var life: Dictionary = Rules.initial_state()
	var source := Rules.compile_source(Layout.life_geometry())
	assert_not_null(source)
	if source == null:
		return
	var opening_grain: int = int(state["world"]["tiles"][SkeletonGameState.WORLD_START_TILE]["resource_pools"]["grain"])
	var remaining_grain: int = opening_grain
	var jobs: Array = [
		{"id": A_HE, "anchor": "cook_a_he", "activity": "cook"},
		{"id": LIN, "anchor": "work_lin_wan", "activity": "work"},
		{"id": LU, "anchor": "work_lu_qing", "activity": "work"},
		{"id": SHEN, "anchor": "work_shen_shuoshu", "activity": "work"},
		{"id": A_HE, "anchor": "work_a_he", "activity": "work"},
	]
	var seen: Dictionary = {}
	var joint_tea_minute: int = -1
	assert_eq(life, Rules.initial_state(), "the historical factory initializes all four actual homes")
	assert_eq(opening_grain, 50, "the only cooking input is the actual factory's Town stock")
	for minute: int in range(481, 1440):
		var advanced: Dictionary = Rules.advance_minute_compiled(life,
			int(state["current_day"]), minute, source, remaining_grain)
		assert_true(advanced["ok"], advanced["diagnostic"])
		if not advanced["ok"]:
			return
		var consumed: int = int(advanced["grain_consumed"])
		assert_gte(consumed, 0)
		assert_lte(consumed, remaining_grain)
		remaining_grain -= consumed
		life = advanced["life"]
		assert_true(Rules.validate_compiled_source(life, source))
		assert_eq(remaining_grain + int(life["kitchen"]["grain_spent"]), opening_grain,
			"every cooking reservation debits the same finite source stock")
		assert_eq(int(life["kitchen"]["grain_spent"]) * 2,
			int(life["kitchen"]["produced"]) + int(life["kitchen"]["escrow_grain"]) * 2)
		assert_eq(int(life["kitchen"]["produced"]),
			int(life["kitchen"]["servings"]) + int(life["kitchen"]["eaten"]))
		for job: Dictionary in jobs:
			var resident := _resident(life, String(job["id"]))
			if not seen.has(job["anchor"]) and _address(resident) == _address(Catalog.anchor(String(job["anchor"]))) \
					and resident["activity"] == job["activity"] and (resident["movement_edges"] as Array).is_empty():
				seen[job["anchor"]] = minute
		if joint_tea_minute < 0 \
				and _address(_resident(life, A_HE)) == _address(Catalog.anchor("work_a_he")) \
				and _address(_resident(life, SHEN)) == _address(Catalog.anchor("work_shen_shuoshu")):
			joint_tea_minute = minute
	for anchor: String in ["cook_a_he", "work_lin_wan", "work_lu_qing", "work_shen_shuoshu", "work_a_he"]:
		assert_true(seen.has(anchor), "actual first-day attendance: " + anchor)
		if not seen.has(anchor):
			return
	for anchor: String in ["cook_a_he", "work_lin_wan", "work_lu_qing", "work_shen_shuoshu"]:
		assert_lt(int(seen[anchor]), 720, "the four morning duties must happen before lunch")
	assert_gte(int(seen["work_a_he"]), 780, "A He's authored service shift begins after lunch")
	assert_lt(int(seen["work_a_he"]), 1080)
	assert_gte(joint_tea_minute, 780, "legacy two-target tests require one real simultaneous attendance window")
	assert_gt(int(life["kitchen"]["produced"]), 0, "real first-day cooking must finish a paid recipe")
	assert_eq(var_to_bytes(state), source_state_before, "detached execution never edits the input production factory image")
