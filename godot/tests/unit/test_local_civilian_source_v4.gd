extends GutTest
## Genuine escaped-save public adoption/clock; source/presentation checks only.
const Helper = preload("res://tests/unit/support/civil_pursuit_test_world.gd")
const Source = preload("res://game/battle/local_civilian_source_v4.gd")
const Base = preload("res://game/battle/local_civilian_source_v2.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Participation = preload("res://labs/combat_rt_lab/runtime/rt_civil_participation_rules.gd")
const Hud = preload("res://game/battle/local_civilian_hud.gd")


func _ready_source() -> Dictionary:
	var ready: Dictionary = Helper.ready()
	assert_true(ready.get("ok", false), String(ready.get("diagnostic", "")))
	if not ready.get("ok", false): return {}
	var before := var_to_bytes(ready)
	var projected := Source.project_source(ready["world"], Layout.life_geometry(), ready["contact"])
	assert_true(projected.get("ok", false), String(projected.get("diagnostic", "")))
	assert_eq(var_to_bytes(ready), before, "source cannot mutate the actual ready job/world/contact")
	return {"ready": ready, "source": projected} if projected.get("ok", false) else {}


func test_actual_ready_source_contains_every_same_plane_window_body_once() -> void:
	var data := _ready_source()
	if data.is_empty(): return
	var world: Dictionary = data["ready"]["world"]
	var setup: Dictionary = data["source"]["setup_snapshot"]
	assert_eq(setup["source_version"], 4)
	assert_eq(setup["participant_map"]["officer"], "npc.qinghe.lu_qing")
	assert_false(setup["participant_map"].has("resident"))
	var geometry: Dictionary = setup["geometry_projection"]
	var expected: Array[String] = []
	for row: Dictionary in world["qinghe_town"]["life"]["residents"]:
		if row["site_id"] != geometry["site_id"] or row["floor_id"] != geometry["floor_id"]: continue
		var x: int = int(row["cell"][0]) - int(geometry["origin"][0])
		var y: int = int(row["cell"][1]) - int(geometry["origin"][1])
		if x >= 0 and y >= 0 and x < int(geometry["width"]) and y < int(geometry["height"]): expected.append(row["id"])
	var actual: Array = setup["participant_map"].values()
	actual.erase("player")
	actual.sort(); expected.sort()
	assert_eq(actual, Array(expected), "no body may be omitted or replaced by a wall")
	assert_eq(setup["source_participants"].size(), expected.size())
	assert_eq(setup["scenario"]["units"].size(), expected.size() + 1)
	var neutral: Array[String] = []
	for id: String in expected:
		if id != "npc.qinghe.lu_qing": neutral.append(id)
	for index in neutral.size(): assert_eq(setup["participant_map"]["resident_%02d" % index], neutral[index])


func test_opening_uses_actual_officer_hostility_without_a_new_assault_or_fake_report() -> void:
	var data := _ready_source()
	if data.is_empty(): return
	var ready: Dictionary = data["ready"]
	var projected: Dictionary = data["source"]
	var before := var_to_bytes(ready)
	var opening := Source.build_opening(ready["world"], Layout.life_geometry(), ready["contact"],
		projected["setup_snapshot"], "rt.battle.local_civilian_v4_000002", 47)
	assert_true(opening.get("ok", false), String(opening.get("diagnostic", "")))
	if not opening.get("ok", false): return
	var state: Dictionary = opening["state"]
	assert_false(state.has("civil_response"))
	assert_eq(state["civil_participation"]["offense_records"], [])
	assert_true(Participation.hostile(state, "officer"))
	assert_false(state["actors"]["officer"].has("retaliation_started_tick"))
	for actor_id: String in state["actors"]:
		if actor_id not in ["player", "officer"]: assert_false(Participation.hostile(state, actor_id))
	assert_eq(var_to_bytes(ready), before)
	assert_eq(state["ruleset"]["civil_participation_policy"], "neutral_retaliation_v1")
	assert_eq(state["civil_participation"]["memory_plan"]["observer_actor_id"], "officer")


func test_descriptor_and_frozen_setup_are_independently_rebuilt() -> void:
	var data := _ready_source()
	if data.is_empty(): return
	var ready: Dictionary = data["ready"]
	var setup: Dictionary = data["source"]["setup_snapshot"]
	assert_true(Source.content_for_setup(ready["world"], Layout.life_geometry(), setup["scene_binding"], setup)["ok"])
	var altered: Dictionary = ready["contact"].duplicate(true)
	altered["job_hash"] = "0".repeat(64)
	assert_false(Source.project_source(ready["world"], Layout.life_geometry(), altered)["ok"])
	var frozen := setup.duplicate(true)
	frozen["pursuit_contact"]["minute"] += 1
	assert_false(Source.content_for_setup(ready["world"], Layout.life_geometry(), frozen["scene_binding"], frozen)["ok"])


func test_actual_anchor_materialization_keeps_real_shared_window_and_original_entry_semantics() -> void:
	var data := _ready_source()
	if data.is_empty(): return
	var world: Dictionary = data["ready"]["world"]
	var setup: Dictionary = data["source"]["setup_snapshot"]
	var ordinary := Base.project_source(world, Layout.life_geometry(), setup["scene_binding"])
	assert_true(ordinary.get("ok", false), String(ordinary.get("diagnostic", "")))
	if not ordinary.get("ok", false): return
	assert_false(ordinary["setup_snapshot"].has("materialization_anchor"), "old source output shape must remain exact")
	for actor_id: String in setup["source_participants"]:
		var binding: Dictionary = setup["scene_binding"].duplicate(true)
		binding["target_id"] = setup["participant_map"][actor_id]
		var person := Base.project_source_for_anchor(world, Layout.life_geometry(), binding, "npc.qinghe.lu_qing")
		assert_true(person.get("ok", false), String(person.get("diagnostic", "")))
		if not person.get("ok", false): continue
		assert_eq(person["setup_snapshot"]["geometry_projection"]["selected_bounds"], setup["geometry_projection"]["selected_bounds"])
		assert_eq(person["setup_snapshot"]["npc_source"]["id"], binding["target_id"])
		assert_eq(person["setup_snapshot"]["materialization_anchor"]["id"], "npc.qinghe.lu_qing")


func test_no_exit_can_return_onto_a_real_outside_resident() -> void:
	var data := _ready_source()
	if data.is_empty(): return
	var world: Dictionary = data["ready"]["world"]
	for exit: Dictionary in data["source"]["setup_snapshot"]["authorized_exits"]:
		for row: Dictionary in world["qinghe_town"]["life"]["residents"]:
			assert_false(row["site_id"] == exit["to"]["site_id"] and row["floor_id"] == exit["to"]["floor_id"] \
				and row["cell"] == exit["to"]["cell"], "physical return cannot collide with an actual resident")


func test_dynamic_panel_has_real_hostility_and_never_claims_a_new_offense() -> void:
	var data := _ready_source()
	if data.is_empty(): return
	var ready: Dictionary = data["ready"]
	var setup: Dictionary = data["source"]["setup_snapshot"]
	var opening := Source.build_opening(ready["world"], Layout.life_geometry(), ready["contact"], setup,
		"rt.battle.local_civilian_v4_000002", 47)
	assert_true(opening.get("ok", false), String(opening.get("diagnostic", "")))
	if not opening.get("ok", false): return
	var profiles := {}
	for id: String in setup["source_participants"]: profiles[id] = setup["source_participants"][id]["combat_profile"]["profession_pack"]
	var hud := Hud.new()
	add_child_autofree(hud)
	hud.configure_pursuit_participants(setup["participant_map"], profiles)
	hud.present_room(opening["state"], "officer", false, "", {"player": "陈羽", "officer": "陆青"}, "保存并返回菜单", true)
	var facts: Dictionary = hud.response_status_facts()
	assert_true(facts["pending_conflict"])
	assert_false(facts["offense_recorded"], "existing pursuit never invents a new assault")
	assert_true(facts["text"].contains("官差拦路"))
	assert_eq(var_to_bytes(ready["contact"]), var_to_bytes(setup["pursuit_contact"]))
