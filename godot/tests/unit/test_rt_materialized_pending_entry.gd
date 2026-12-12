extends GutTest
## Explicit host-built source content, rather than a static scenario template.

const Session = preload("res://labs/combat_rt_lab/presentation/battle_session.gd")
const Scene = preload("res://labs/combat_rt_lab/presentation/battle_lab.tscn")
const Admission = preload("res://game/battle/d01_world_encounter_source_admission.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")


func test_dynamic_source_restore_uses_injected_content_and_real_resources() -> void:
	var fixture := _source_fixture()
	if fixture.is_empty():
		return
	assert_false(Session.restore_pending_entry(fixture["context"],
		Loader.load_directory(Admission.CONTENT_DIRECTORY))["ok"], "static template cannot replace changed source")
	var node := _mount(fixture["context"], fixture["content"])
	await get_tree().process_frame
	assert_eq(node.state["actors"]["player"]["stats"]["hp"], 79)
	assert_eq(node.state["actors"]["player"]["stats"]["qi"], 23)
	assert_eq(node.state["actors"]["player"]["stats"]["attack"], 6)
	assert_eq(node.state["battle_id"], "rt.battle.materialized_source")
	assert_eq(node.get("_content_bundle")["content_hash"], Admission.CONTENT_HASH)


func test_invalid_explicit_content_refuses_without_static_fallback() -> void:
	var fixture := _source_fixture()
	if fixture.is_empty():
		return
	var broken: Dictionary = fixture["content"].duplicate(true)
	broken["content_hash"] = "different"
	var node := _mount(fixture["context"], broken)
	await get_tree().process_frame
	assert_true(node.state.is_empty())
	assert_true(node.status_label.text.contains("materialized content identity differs"))
	assert_true((node.get("_content_bundle") as Dictionary).is_empty())


func test_late_injection_refuses_and_does_not_replace_live_bundle() -> void:
	var fixture := _source_fixture()
	if fixture.is_empty():
		return
	var node := _mount(fixture["context"], fixture["content"])
	await get_tree().process_frame
	var before := StateHash.of(node.state)
	node.configure_materialized_pending_entry({}, {}, Callable(self, "_accept"))
	assert_push_error("RT source content must be configured before entering the tree")
	assert_eq(StateHash.of(node.state), before)
	assert_eq(node.get("_content_bundle")["content_hash"], Admission.CONTENT_HASH)


func _source_fixture() -> Dictionary:
	var world := World.new_game(83)
	world["player_tile"] = "tile.qinghe.mass_grave"
	world["player"]["stats"]["hp"] = 79
	world["player"]["stats"]["attack"] = 31
	world["player"]["current_qi"] = 23
	var plan := Admission.plan_start(world)
	assert_true(plan["ok"], plan["diagnostic"])
	if not plan["ok"]:
		return {}
	var prepared := Admission.content_for_setup(world, plan["request"]["setup_snapshot"])
	var opening := Admission.build_opening(world, plan["request"], "rt.battle.materialized_source", 501)
	assert_true(prepared["ok"], prepared["diagnostic"])
	assert_true(opening["ok"], opening["diagnostic"])
	if not prepared["ok"] or not opening["ok"]:
		return {}
	return {"content": prepared["content"], "context": {"schema_version": 1,
		"content_directory": Admission.CONTENT_DIRECTORY, "content_hash": Admission.CONTENT_HASH,
		"scenario_id": plan["request"]["scenario_id"], "battle_id": "rt.battle.materialized_source",
		"seed": 501, "checkpoint": opening["checkpoint_payload"], "player_actor_id": "player"}}


func _mount(context: Dictionary, content: Dictionary) -> RtBattleSession:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(1280, 720)
	add_child_autofree(viewport)
	var node: RtBattleSession = Scene.instantiate()
	node.configure_materialized_pending_entry(context, content, Callable(self, "_accept"))
	viewport.add_child(node)
	node.set_process(false)
	node.set_physics_process(false)
	return node


func _accept(_checkpoint: String, _segment: Variant) -> bool:
	return true
