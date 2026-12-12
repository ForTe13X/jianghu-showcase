extends GutTest
## Read-only art/layout checks over public World plans and real accepted Step
## states. Factory positioning/manual control is an explicit presentation fixture,
## never a production acquisition, native-input, balance or art-acceptance proof.

const ExplorerScene = preload("res://game/world/escort_ledger_explorer.tscn")
const WorldBoard = preload("res://game/battle/escort_ledger_world_board.gd")
const BoardViewScene = preload("res://labs/combat_rt_lab/presentation/board_view.tscn")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Geometry = preload("res://labs/skeleton_lab/locations/escort_ledger_geometry.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Hash = preload("res://core/state_hash.gd")
const DIRECTIONS := [Vector2i.DOWN, Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP]
const PALM_ID := "rt.skill.d01_hantan_zhang"
const SWEEP_ID := "rt.skill.d01_hengsao_qianjun"
const SCENARIO_ID := "rt.scenario.escort_ledger_source_v1"
const CONTENT_PATH := "res://labs/combat_rt_lab/data/rt_escort_ledger_source_v1"
var _content: Dictionary = {}
var _viewport: SubViewport
var _board: Control
var _projector: RtBoardView
var _explorer: SkeletonScreen
var _fixture_sequence := 0


func before_all() -> void:
	var loaded: Variant = Loader.load_directory(CONTENT_PATH)
	assert_true(loaded is Dictionary, "the actual ledger bundle must parse")
	if loaded is Dictionary: _content = loaded


func after_each() -> void:
	await _clear_mount()


func test_explorer_accepted_cardinal_edges_preserve_atlas_aspect_and_native_feet_at_both_sizes() -> void:
	var world := _entered_world()
	if world.is_empty(): return
	var world_hash := Hash.of(world)
	var unscaled_size := Vector2.ZERO
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		for direction: Vector2i in DIRECTIONS:
			await _mount_explorer(world, dimensions)
			var probe := World.probe_escort_ledger_step(world, [direction.x, direction.y], Geometry.definition())
			assert_true(probe.get("ok", false), str(probe.get("diagnostic", "")))
			if not probe.get("ok", false): return
			assert_true(_explorer.call("begin_step", probe["from_cell"], probe["to_cell"], probe["duration_ticks"]))
			_explorer.call("set_step_progress", 0.5)
			var board: Control = _explorer.get("board")
			var art: Dictionary = board.call("hero_art_facts")
			_assert_directional_art(art, direction, 48.0, Vector2(24, 45))
			assert_eq(art["kind"], "walk")
			assert_true(String(art["atlas_path"]).ends_with("qinghe_town_v3/actor_chen_yu.png"))
			var factor := float(dimensions.x) / 640.0
			if unscaled_size == Vector2.ZERO: unscaled_size = (art["rect"] as Rect2).size / factor
			assert_almost_eq((art["rect"] as Rect2).size / factor, unscaled_size, Vector2.ONE * 0.001)
			var pose: Dictionary = board.call("depth_actor_pose", "player")
			assert_almost_eq(Vector2(art["foot"]), board.call("depth_project", pose["cell"], pose["z"]), Vector2.ONE * 0.001)
			assert_eq(board.call("hero_art_facts"), art, "reading art cannot advance a stride")
			assert_eq(Hash.of(world), world_hash)
			assert_eq((_explorer.call("view_facts") as Dictionary)["visit"]["cell"], probe["from_cell"],
				"halfway presentation cannot publish a completed World edge")


func test_rt_walk_direction_uses_accepted_edge_without_overwriting_independent_combat_facing() -> void:
	var opening := _opening(Vector2i.RIGHT)
	if opening.is_empty(): return
	var state: Dictionary = opening["state"]
	assert_eq(Vector2i(state["actors"]["player"]["facing_x"], state["actors"]["player"]["facing_y"]), Vector2i.RIGHT)
	var moved := _step(state, [_command(state, "player", "move", {"cell": [12, 7]})])
	if moved.is_empty(): return
	state = moved["state"]
	for _index: int in range(8):
		moved = _step(state, [])
		if moved.is_empty(): return
		state = moved["state"]
	assert_true(state["actors"]["player"]["is_moving"])
	assert_eq(Vector2i(state["actors"]["player"]["facing_x"], state["actors"]["player"]["facing_y"]), Vector2i.RIGHT)
	var before := Hash.of(state)
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount_board(dimensions)
		_present(state)
		var art: Dictionary = _board.call("hero_art_facts")
		_assert_directional_art(art, Vector2i.UP, 48.0, Vector2(24, 45))
		assert_eq(art["kind"], "walk")
		assert_eq(_board.call("hero_art_facts"), art)
		assert_eq(Hash.of(state), before, "queries and resize preserve canonical pose, commitments and RNG")
		var completed := state
		for _tick: int in range(40):
			if not completed["actors"]["player"]["is_moving"]: break
			var result := _step(completed, [])
			if result.is_empty(): return
			completed = result["state"]
		assert_false(completed["actors"]["player"]["is_moving"])
		_present(completed)
		var idle: Dictionary = _board.call("hero_art_facts")
		_assert_directional_art(idle, Vector2i.RIGHT, 48.0, Vector2(24, 45))
		assert_eq(idle["kind"], "idle", "release returns to actual combat aim, not the last walking edge")


func test_real_hantan_commit_drives_four_direction_startup_active_recovery_art_and_clear_local_cues() -> void:
	for direction: Vector2i in DIRECTIONS:
		var opening := _opening(direction, true)
		if opening.is_empty(): return
		var state: Dictionary = opening["state"]
		var head: String = state["actors"]["player"]["deck_state"]["prepared"][0]
		assert_eq(state["actors"]["player"]["deck_state"]["skill_by_instance"][head], PALM_ID)
		var result := _step(state, [_command(state, "player", "play_prepared", {"card_instance_id": head, "target_id": "saber"})])
		if result.is_empty(): return
		state = result["state"]
		var samples := _action_samples(state)
		assert_eq(samples.size(), 3, "real accepted execution supplies windup, active and recovery")
		if samples.size() != 3: return
		for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
			await _mount_board(dimensions)
			for phase: String in ["windup", "active", "recovery"]:
				var sample: Dictionary = samples[phase]
				var before := Hash.of(sample)
				_present(sample)
				var art: Dictionary = _board.call("hero_art_facts")
				_assert_directional_art(art, direction, 68.0, Vector2(34, 55))
				assert_eq(art["kind"], "palm")
				assert_eq(art["phase"], sample["actors"]["player"]["action_phase"])
				assert_true(String(art["atlas_path"]).ends_with("chen_yu_palm_4dir.png"), "actual Hantan is the supported palm source")
				_assert_body_and_cues(sample, art)
				assert_eq(Hash.of(sample), before)


func test_real_unblocked_hits_select_all_four_reaction_rows_without_changing_the_hit_or_rng() -> void:
	for direction: Vector2i in DIRECTIONS:
		var opening := _opening(direction, false, false, true)
		if opening.is_empty(): return
		var state: Dictionary = opening["state"]
		# Both actions are accepted normally. The hero's own commitment establishes
		# its actual facing; the enemy hit is observed, never fabricated in a DTO.
		var started := _step(state, [_command(state, "player", "basic_attack", {"target_id": "saber"}),
			_command(state, "saber", "basic_attack", {"target_id": "player"})])
		if started.is_empty(): return
		state = started["state"]
		var hit: Dictionary = {}
		for _tick: int in range(150):
			for event: Dictionary in started.get("events", []):
				if event.get("kind") == "hit" and event.get("target_id") == "player" \
						and int(event.get("damage", 0)) > 0 and not bool(event.get("guarded", false)):
					hit = event.duplicate(true)
			if not hit.is_empty(): break
			var commands: Array = []
			if state["actors"]["saber"]["action_phase"] == "idle" and not state["actors"]["saber"]["is_downed"]:
				commands.append(_command(state, "saber", "basic_attack", {"target_id": "player"}))
			started = _step(state, commands)
			if started.is_empty(): return
			state = started["state"]
		assert_false(hit.is_empty(), "the source-derived enemy must actually produce an unguarded damaging hit")
		if hit.is_empty(): return
		var original := Hash.of(state)
		var event_hash := Hash.of(hit)
		for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
			await _mount_board(dimensions)
			_present(state, [hit])
			var art: Dictionary = _board.call("hero_art_facts")
			_assert_directional_art(art, direction, 80.0, Vector2(40, 61))
			assert_eq(art["kind"], "hit")
			assert_true(String(art["atlas_path"]).ends_with("chen_yu_hit_4dir.png"))
			assert_eq(_board.call("hero_art_facts"), art, "repeated reads cannot age an actual impact")
			assert_eq(Hash.of(state), original)
			assert_eq(Hash.of(hit), event_hash)


func test_nonmatching_real_sweep_keeps_explicit_fallback_and_readback_cannot_change_state() -> void:
	var opening := _opening(Vector2i.RIGHT, true, true)
	if opening.is_empty(): return
	var state: Dictionary = opening["state"]
	var deck: Dictionary = state["actors"]["player"]["deck_state"]
	var head: String = deck["prepared"][0]
	assert_eq(deck["skill_by_instance"][head], SWEEP_ID)
	var started := _step(state, [_command(state, "player", "play_prepared", {"card_instance_id": head, "target_id": "saber"})])
	if started.is_empty(): return
	state = started["state"]
	assert_eq(state["actors"]["player"]["action_phase"], "windup")
	var before := Hash.of(state)
	await _mount_board(Vector2i(640, 360))
	_present(state)
	var art: Dictionary = _board.call("hero_art_facts")
	assert_false(art["handled"])
	assert_true(art["fallback"], "an area sweep cannot borrow a named single-adjacent palm packet")
	assert_eq(art["kind"], "fallback")
	art["fallback"] = false
	art["foot"] = Vector2.ZERO
	var again: Dictionary = _board.call("hero_art_facts")
	assert_true(again["fallback"])
	assert_ne(again["foot"], Vector2.ZERO)
	assert_eq(Hash.of(state), before)


func test_actual_front_guard_block_does_not_borrow_an_unblocked_hit_reaction() -> void:
	var opening := _opening(Vector2i.RIGHT)
	if opening.is_empty(): return
	var state: Dictionary = opening["state"]
	var result := _step(state, [_command(state, "player", "guard", {}),
		_command(state, "saber", "basic_attack", {"target_id": "player"})])
	if result.is_empty(): return
	state = result["state"]
	var blocked: Dictionary = {}
	for _tick: int in range(100):
		for event: Dictionary in result.get("events", []):
			if event.get("kind") == "blocked" and event.get("target_id") == "player" and event.get("guarded", false):
				blocked = event.duplicate(true)
		if not blocked.is_empty(): break
		# Guard is a held per-Step defense intent. An empty command would release
		# it before the enemy's real windup reaches contact.
		result = _step(state, [_command(state, "player", "guard", {})])
		if result.is_empty(): return
		state = result["state"]
	assert_false(blocked.is_empty(), "this negative art case requires a genuine front-guard block")
	if blocked.is_empty(): return
	var before := Hash.of(state)
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount_board(dimensions)
		_present(state, [blocked])
		var art: Dictionary = _board.call("hero_art_facts")
		assert_ne(art["kind"], "hit", "a guarded impact is not an unblocked recoil")
		assert_false(String(art["atlas_path"]).ends_with("chen_yu_hit_4dir.png"))
		assert_eq(Hash.of(state), before)


func _assert_directional_art(art: Dictionary, direction: Vector2i, source_cell: float, source_pivot: Vector2) -> void:
	assert_true(art.get("visible", false))
	assert_true(art.get("handled", false))
	assert_true(art.get("directional", false))
	assert_false(art.get("fallback", true))
	assert_eq(art.get("actor_id"), "player")
	assert_eq(Vector2i(art["facing"]), direction)
	var region: Rect2 = art["region"]
	var rect: Rect2 = art["rect"]
	assert_eq(region.size, Vector2.ONE * source_cell)
	var scale_xy := rect.size / region.size
	assert_almost_eq(scale_xy.x, scale_xy.y, 0.0001, "source pixels must have one scale, not a compressed character quad")
	var row := DIRECTIONS.find(direction)
	assert_eq(region.position.y, row * source_cell, "north/south/east/west are actual source rows, without mirrored substitutes")
	assert_almost_eq(Vector2(art["feet_pivot"]), source_pivot * scale_xy, Vector2.ONE * 0.001)
	assert_almost_eq(rect.position + Vector2(art["feet_pivot"]), Vector2(art["foot"]), Vector2.ONE * 0.001)
	assert_gte(int(art["frame_index"]), 0)
	if art["kind"] == "walk":
		assert_true([1, 2].has(int(art["frame_index"])), "two moving poses follow the separate idle column0")
	elif art["kind"] == "idle":
		assert_eq(int(art["frame_index"]), 0)
	else:
		assert_lt(int(art["frame_index"]), int(art["frame_count"]))
	if region.has_area() and not String(art["atlas_path"]).is_empty():
		var atlas: Texture2D = load(String(art["atlas_path"])) as Texture2D
		assert_not_null(atlas)
		if atlas != null:
			assert_true(Rect2(Vector2.ZERO, atlas.get_size()).encloses(region), "selected frame lies inside the actual source atlas")


func _assert_body_and_cues(state: Dictionary, art: Dictionary) -> void:
	var hero_fact: Dictionary = {}
	for fact: Dictionary in _board.get("actor_facts"):
		if fact["unit_id"] == "player": hero_fact = fact
	assert_false(hero_fact.is_empty())
	if hero_fact.is_empty(): return
	var rect: Rect2 = art["rect"]
	assert_eq(_board.call("depth_actor_hit_rect", hero_fact), rect, "local picking protects the actual drawn quad")
	var occlusion: Dictionary = _board.call("depth_occlusion_facts", Vector2i(5, 5), Rect2())
	assert_eq(occlusion["protected_cues"]["player"][0], rect,
		"scenery fade protects the same drawn body as picking and head cues")
	assert_eq(_board.call("_actor_at_local_point", rect.get_center()), "player")
	var queue: Dictionary = _board.call("prepared_card_stack_facts")
	assert_true(queue.get("visible", false))
	if queue.get("visible", false):
		assert_false((queue["bounds"] as Rect2).intersects(rect), "prepared cards must not cover the enlarged actual hero")
		var order: Array = []
		for card: Dictionary in queue["cards"]: order.append(card["instance_id"])
		assert_eq(order, state["actors"]["player"]["deck_state"]["prepared"])
	var labels: Array = _board.call("depth_phase_label_facts")
	var own := labels.filter(func(label: Dictionary) -> bool: return label["actor_id"] == "player")
	assert_eq(own.size(), 1, "the current committed phase is available before drawing")
	if not own.is_empty():
		assert_false((own[0]["rect"] as Rect2).intersects(rect))
		if queue.get("visible", false): assert_false((own[0]["rect"] as Rect2).intersects(queue["bounds"]))
	for point: Vector2 in [Vector2(-1, 5), Vector2(5, -1), Vector2(_board.size.x, 5), Vector2(5, _board.size.y)]:
		assert_eq(_board.call("_actor_at_local_point", point), "", "enlarged art cannot make the clipped HUD area pickable")


func _action_samples(initial: Dictionary) -> Dictionary:
	var state := initial
	var samples: Dictionary = {}
	for _tick: int in range(120):
		var phase: String = state["actors"]["player"]["action_phase"]
		if phase in ["windup", "active", "recovery"] and not samples.has(phase): samples[phase] = state.duplicate(true)
		if samples.size() == 3: break
		var advanced := _step(state, [])
		if advanced.is_empty(): return {}
		state = advanced["state"]
	return samples


func _opening(direction: Vector2i, with_cards: bool = false, sweep_first: bool = false,
		unshielded_hit_fixture: bool = false) -> Dictionary:
	if _content.is_empty(): return {}
	var content := _content.duplicate()
	var scenario: Dictionary = content["scenarios"][SCENARIO_ID].to_dict()
	if with_cards:
		var cards: Array[Dictionary] = [{"instance_id": "read_palm_0", "skill_id": PALM_ID},
			{"instance_id": "read_palm_1", "skill_id": PALM_ID}, {"instance_id": "read_sweep", "skill_id": SWEEP_ID}]
		var deck := RtDeckDef.from_dict({"schema_version": 3, "id": "rt.deck.ledger_readability_fixture",
			"ruleset_id": scenario["ruleset_id"], "cards": cards}, content["rulesets"], content["skills"])
		assert_not_null(deck)
		if deck == null: return {}
		content["decks"] = content["decks"].duplicate()
		content["decks"][deck.id] = deck
	for unit: Dictionary in scenario["units"]:
		unit["control_mode"] = "manual"
		unit.erase("npc_role_profile")
		if unit["unit_id"] == "player":
			unit["cell"] = [12, 8]
			if with_cards: unit["deck_id"] = "rt.deck.ledger_readability_fixture"
			# Explicit Factory-only art fixture: keep the required reactions schema
			# with no entries so an actual positive unblocked hit is observable
			# without a long shield-drain battle. Stats, rules, RNG and skills stay
			# authored; no accepted battle dictionary is changed to make a hit.
			if unshielded_hit_fixture: unit["passive_reactions"] = {"schema_version": 1, "entries": []}
		elif unit["unit_id"] == "saber": unit["cell"] = [12 + direction.x, 8 + direction.y]
	var parsed := RtScenarioDef.from_dict(scenario, content["rulesets"], content["decks"])
	assert_not_null(parsed)
	if parsed == null: return {}
	content["scenarios"] = content["scenarios"].duplicate()
	content["scenarios"][SCENARIO_ID] = parsed
	_fixture_sequence += 1
	var initial: Variant = Factory.begin(content, SCENARIO_ID, "rt.battle.ledger_readability_%03d" % _fixture_sequence, 2813)
	assert_true(initial is Dictionary)
	if not initial is Dictionary: return {}
	var state: Dictionary = initial
	var commands: Array = []
	for actor_id: String in state["draft_pending_actors"]:
		var selected: Array = []
		if actor_id == "player" and with_cards:
			var offered: Array = state["actors"][actor_id]["deck_state"]["candidates"]
			var preferred := SWEEP_ID if sweep_first else PALM_ID
			for instance: String in offered:
				if state["actors"][actor_id]["deck_state"]["skill_by_instance"][instance] == preferred: selected.append(instance)
			for instance: String in offered:
				if not selected.has(instance): selected.append(instance)
		commands.append(_command(state, actor_id, "draft_commit", {"card_instance_ids": selected}))
	var drafted := _step(state, commands)
	if drafted.is_empty(): return {}
	assert_eq(drafted["state"]["phase"], "action")
	return {"state": drafted["state"], "content": content}


func _step(state: Dictionary, commands: Array) -> Dictionary:
	var result := Step.step(state, commands)
	assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
	return result if result.get("ok", false) else {}


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary) -> Dictionary:
	var sequence := int(state["actors"][actor_id]["last_command_seq"]) + 1
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": sequence, "request_id": "readability_%s_%d" % [actor_id, sequence],
		"actor_id": actor_id, "source": "manual", "kind": kind, "payload": payload}


func _entered_world() -> Dictionary:
	var state := World.new_game(91)
	var placement := WorldDelta.from_dict({"target_path": "player_tile", "op": "set", "value": Geometry.TILE_ID,
		"source_system": "test", "reason": "arranged_actor_readability_room_fixture"})
	state = Reducer.apply(state, [placement])
	var entered := World.plan_enter_escort_ledger(state, Geometry.definition())
	assert_true(entered.get("ok", false), str(entered.get("diagnostic", "")))
	return entered.get("candidate_state", {})


func _mount_explorer(state: Dictionary, dimensions: Vector2i) -> void:
	await _clear_mount()
	_viewport = SubViewport.new()
	_viewport.size = dimensions
	_viewport.disable_3d = true
	add_child(_viewport)
	_explorer = ExplorerScene.instantiate() as SkeletonScreen
	_explorer.enter({"state": state})
	assert_true(_explorer.call("configuration_result")["ok"])
	_viewport.add_child(_explorer)
	await get_tree().process_frame
	await get_tree().process_frame
	_explorer.set_process(false)


func _mount_board(dimensions: Vector2i) -> void:
	await _clear_mount()
	_viewport = SubViewport.new()
	_viewport.size = dimensions
	_viewport.disable_3d = true
	add_child(_viewport)
	_projector = BoardViewScene.instantiate() as RtBoardView
	_viewport.add_child(_projector)
	_projector.hide()
	var factor := float(dimensions.x) / 640.0
	var clip := Control.new()
	clip.position = Vector2(0, 36) * factor
	clip.size = Vector2(640, 292) * factor
	clip.clip_contents = true
	_viewport.add_child(clip)
	_board = WorldBoard.new()
	clip.add_child(_board)
	await get_tree().process_frame
	_board.call("configure_room_presentation", Geometry.definition())
	_board.call("configure_live_viewport", Rect2(Vector2.ZERO, clip.size), 44.0, Vector2(dimensions))


func _present(state: Dictionary, impacts: Array = []) -> void:
	_projector.present_battle(state, "saber")
	var source: RtBoardCanvas = _projector.canvas
	_board.call("present_battle", source.board_width, source.board_height, source.terrain_rows,
		source.actor_facts, source.selected_target_id, source.projectile_facts, source.impact_facts,
		source.combat_tick, source.scenario_objective)
	_board.call("present_walk_context", state["board"], {})
	_board.call("present_traversal_state", state, {})
	if not impacts.is_empty(): _board.call("present_room_events", impacts)


func _clear_mount() -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
		await get_tree().process_frame
	_viewport = null
	_board = null
	_projector = null
	_explorer = null
