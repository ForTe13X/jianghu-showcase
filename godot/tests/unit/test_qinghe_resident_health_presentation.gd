extends GutTest
## UI fixtures reuse actual SourceV6 Step/replay/settled injuries and public civil
## minutes. Initial locality and Lu-only low-HP input remain declared fixtures;
## these tests do not claim native images, travel or physical-controller play.
const TOWN = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.tscn")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const LifeView = preload("res://labs/skeleton_lab/presentation/qinghe_life_projection.gd")
const Fixture = preload("res://tests/unit/lu_qing_companion_fixture.gd")
const Hash = preload("res://core/state_hash.gd")
const LIN := "npc.qinghe.lin_wan"
const A_HE := "npc.qinghe.a_he"
const LU := "npc.qinghe.lu_qing"
const Injury = preload("res://tests/unit/support/resident_injury_test_world.gd")
var _viewport: SubViewport
var _town: SkeletonQingheTownScreen


func after_each() -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
	await get_tree().process_frame


func _adopted_world() -> Dictionary:
	var state: Dictionary = Fixture.town5(314)
	assert_false(state.is_empty(), "public original Town5 fixture is available")
	if state.is_empty(): return {}
	var companion: Dictionary = World.plan_enable_lu_qing_companion(state, Layout.life_geometry())
	assert_true(companion.get("ok", false), str(companion.get("diagnostic", "")))
	if not companion.get("ok", false): return {}
	var adoption: Dictionary = World.plan_enable_resident_injury(companion["candidate_state"], Layout.life_geometry())
	assert_true(adoption.get("ok", false), str(adoption.get("diagnostic", "")))
	return adoption.get("candidate_state", {})


func _actual_recovery(npc_id: String, phase: String, progress: int = 0) -> Dictionary:
	var actual: Dictionary = Injury.at_recovery(npc_id, phase, progress)
	assert_true(actual.get("ok", false), str(actual.get("diagnostic", "")))
	if not actual.get("ok", false): return {}
	var state: Dictionary = actual["world"]
	assert_true(World.is_valid(state), "actual settled episode and physical recovery form a complete World")
	assert_true(World.validate_resident_injury_town(state, Layout.life_geometry()))
	return state


func _mount(state: Dictionary, npc_id: String, dimensions: Vector2i = Vector2i(640, 360)) -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
		await get_tree().process_frame
	_viewport = SubViewport.new()
	_viewport.size = dimensions
	_viewport.disable_3d = true
	add_child(_viewport)
	_town = TOWN.instantiate() as SkeletonQingheTownScreen
	_town.enter({"state": state, "location_projection": Layout.location_projection(), "a_he_tea_available": true})
	_viewport.add_child(_town)
	_town.set_process(false)
	var person: Dictionary = LifeView.npc(state, npc_id)
	assert_false(person.is_empty(), "health context is bound to the actual presented person")
	if person.is_empty(): return
	# Local scene fixture placement only, no controller/walking claim.
	if person["floor_id"] == Layout.FLOOR_EXTERIOR:
		_town.set("_site_id", Layout.SITE_STREET)
	else:
		_town.call("_enter_building", Layout.building(String(person["site_id"])))
	_town.set("_floor_id", person["floor_id"])
	_town.set("_player", Layout.npc_position(person))
	_town.call("_sync_location_projection")
	_town.call("_update_actions")
	await get_tree().process_frame
	await get_tree().process_frame


func test_unadopted_or_unsupported_person_has_no_invented_health_or_adoption() -> void:
	var original: Dictionary = Fixture.town5(315)
	var before := Hash.of(original)
	await _mount(original, LIN)
	assert_eq(_town.resident_health_view(LIN), {})
	assert_eq(_town.resident_health_context_facts(), {})
	assert_false((_town.get("_resident_health") as Control).visible)
	assert_eq(_town.resident_health_view("npc.qinghe.decorative_crowd"), {})
	assert_eq(Hash.of(original), before, "observing the original Town cannot adopt resources")
	assert_eq(Hash.of(_town.get("_context")["state"]), before)


func test_actual_nearby_injured_and_home_rest_rows_fit_both_sizes_without_changing_pose_or_world() -> void:
	for phase: String in ["returning", "resting"]:
		var state := _actual_recovery(LIN, phase, 27 if phase == "resting" else 0)
		if state.is_empty(): return
		var before := Hash.of(state)
		var body: Dictionary = LifeView.npc(state, LIN)
		var expected: Dictionary = World.resident_health_facts(state, LIN)
		for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
			await _mount(state, LIN, dimensions)
			var view := _town.resident_health_context_facts()
			assert_false(view.is_empty(), "actual nearby resident has a mounted health row")
			if view.is_empty(): return
			assert_eq(view["actor_id"], LIN)
			assert_eq(view["facts"], World.resident_health_facts(state, LIN))
			assert_eq(view["facts"]["hp"], expected["hp"])
			assert_true(String(view["text"]).contains("%d/%d" % [expected["hp"], expected["hp_max"]]))
			assert_false(String(view["text"]).contains("内息"), "zero-capacity Qi is not an extra resource row")
			assert_eq(view["status"], "返家休养" if phase == "returning" else "居家休养")
			if phase == "resting": assert_true(String(view["detail"]).contains("27"))
			var label := _town.find_child("ResidentHealthSummary", true, false) as Label
			assert_not_null(label)
			assert_true(Rect2(Vector2.ZERO, Vector2(640, 360)).encloses(view["panel_rect"]), "logical HUD panel remains in the composed viewport")
			assert_true((view["panel_rect"] as Rect2).encloses(view["summary_rect"]))
			assert_true((view["panel_rect"] as Rect2).encloses(view["meter_rect"]))
			var text_width := label.get_theme_font("font").get_string_size(label.text,
				HORIZONTAL_ALIGNMENT_LEFT, -1, label.get_theme_font_size("font_size")).x
			assert_lte(text_width, label.size.x, "the complete current HP/status text fits without ellipsis")
			assert_false((_town.get("_talk") as Button).disabled, "awake injured people may still talk")
			assert_eq(_town.call("_projected_npc", LIN), body, "UI does not relocate the injured actor or invent a patient pose")
			view["facts"]["hp"] = 999
			assert_eq(_town.resident_health_view(LIN)["facts"]["hp"], expected["hp"], "view facts are detached")
			assert_eq(Hash.of(_town.get("_context")["state"]), before)
			assert_eq(Hash.of(state), before)


func test_unconscious_actual_body_shows_remaining_minutes_and_cannot_talk_or_serve_tea() -> void:
	var state := _actual_recovery(A_HE, "unconscious", 17)
	if state.is_empty(): return
	var before := Hash.of(state)
	await _mount(state, A_HE)
	var view := _town.resident_health_context_facts()
	assert_false(view.is_empty())
	if view.is_empty(): return
	assert_eq(view["facts"]["unconscious_minutes_left"], 43)
	assert_true(String(view["text"]).contains("昏迷43分"))
	assert_true((_town.get("_talk") as Button).disabled)
	assert_true((_town.get("_tea") as Button).disabled)
	assert_false(_town.a_he_tea_context_allowed())
	var tea_requests: Array = []
	_town.a_he_tea_requested.connect(func() -> void: tea_requests.append(true))
	var notice_before: String = _town.get("_notice")
	_town.call("_on_talk") # Unit callback guard only, not an input claim.
	_town.call("_on_a_he_tea")
	assert_eq(tea_requests, [])
	assert_eq(_town.get("_notice"), notice_before, "an unconscious resident cannot answer a conversation")
	assert_eq(Hash.of(_town.get("_context")["state"]), before)
	assert_eq(Hash.of(state), before, "observing or requesting talk cannot wake, heal or advance time")


func test_lu_uses_the_sole_companion_health_owner_and_has_no_automatic_recovery_countdown() -> void:
	var state := _adopted_world()
	if state.is_empty(): return
	# Declared initialized low-health ready companion, not a battle/rest claim.
	state["companions"]["lu_qing"]["hp"] = 24
	assert_true(World.is_valid(state))
	var before := Hash.of(state)
	await _mount(state, LU)
	var view := _town.resident_health_context_facts()
	assert_false(view.is_empty())
	if view.is_empty(): return
	assert_eq(view["facts"], World.resident_health_facts(state, LU))
	assert_eq(view["facts"]["hp"], 24)
	assert_eq(view["facts"]["hp_max"], 96)
	assert_eq(view["status"], "客栈休整")
	assert_eq(view["facts"]["unconscious_minutes_left"], 0)
	assert_eq(view["facts"]["bed_minutes"], 0)
	assert_false(String(view["text"]).contains("内息"))
	assert_false(state["resident_resources"]["residents"].has(LU), "Lu is not copied into the seven-person owner")
	assert_eq(Hash.of(_town.get("_context")["state"]), before)
	assert_eq(Hash.of(state), before)
