extends GutTest
## Real materialized openings and detached command traces; presentation evidence
## only, not human input, finished art, or profession balance acceptance.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Source = preload("res://game/battle/local_civilian_source_v2.gd")
const OldSource = preload("res://game/battle/local_civilian_source_v1.gd")
const CivilProjection = preload("res://labs/skeleton_lab/presentation/qinghe_life_projection.gd")
const LifeCatalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Board = preload("res://game/battle/local_civilian_board.gd")
const View = preload("res://labs/combat_rt_lab/presentation/board_view.gd")
const Session = preload("res://game/battle/local_civilian_session.gd")
const Hud = preload("res://game/battle/local_civilian_hud.gd")
const Packs = preload("res://game/battle/local_civilian_profession_catalog.gd")
const FONT = preload("res://assets/themes/jianghu_ui.gd").BODY_FONT
const TITLE_FONT = preload("res://assets/themes/jianghu_ui.gd").TITLE_FONT
const Town = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.gd")
const PROFESSIONS := ["npc.qinghe.shen_shuoshu", "npc.qinghe.lu_qing", "npc.qinghe.liang_sihai"]
var _unmounted_views: Array[Node] = []


func after_each() -> void:
	for view: Node in _unmounted_views:
		view.free()
	_unmounted_views.clear()
	await get_tree().process_frame


func _binding(world: Dictionary, id: String) -> Dictionary:
	var npc := CivilProjection.npc(world, id)
	var geometry := LifeCatalog.compile_geometry(QingheTownLayout.life_geometry())
	for direction: Vector2i in [Vector2i.RIGHT, Vector2i.LEFT, Vector2i.DOWN, Vector2i.UP]:
		var cell: Vector2i = npc["cell"] + direction
		if not geometry.address_valid({"site_id": npc["site_id"], "floor_id": npc["floor_id"], "cell": [cell.x, cell.y]}):
			continue
		var occupied := false
		for other: Dictionary in CivilProjection.roster(world):
			if other["site_id"] == npc["site_id"] and other["floor_id"] == npc["floor_id"] and other["cell"] == cell:
				occupied = true
		if not occupied:
			return {"schema_version": 2, "target_id": id, "site_id": npc["site_id"],
				"floor_id": npc["floor_id"], "player_source_cell": [cell.x, cell.y]}
	return {}


func _opening(id: String, old: bool = false) -> Dictionary:
	var world := World.new_hex_game(2417)
	var binding := _binding(world, id)
	assert_false(binding.is_empty())
	if binding.is_empty(): return {}
	var source := OldSource.project_source(world, QingheTownLayout.life_geometry(), binding) if old \
		else Source.project_source(world, QingheTownLayout.life_geometry(), binding)
	assert_true(source.get("ok", false), source.get("diagnostic", ""))
	if not source.get("ok", false): return {}
	var state: Variant = Factory.begin(source["content"], OldSource.SCENARIO_ID if old else Source.SCENARIO_ID,
		"rt.battle.profession_presentation", 47)
	assert_true(state is Dictionary)
	if not state is Dictionary: return {}
	return {"state": state, "source": source, "id": id,
		"pack": source["setup_snapshot"]["resident_combat_profile"].get("profession_pack", {})}


func _command(state: Dictionary, id: String, kind: String, payload: Dictionary) -> Dictionary:
	var seq := int(state["actors"][id]["last_command_seq"]) + 1
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "presentation_%s_%d" % [id, seq], "actor_id": id,
		"source": "manual" if id == "player" else "npc", "kind": kind, "payload": payload}


func _commit_draft(state: Dictionary) -> Dictionary:
	var commands: Array[Dictionary] = []
	for id: String in state["draft_pending_actors"]:
		var candidates: Array = state["actors"][id]["deck_state"]["candidates"]
		commands.append(_command(state, id, "draft_commit", {"card_instance_ids": [] if id == "player" else candidates.slice(0, 1)}))
	var result := Step.step(state, commands)
	assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
	return result.get("state", {})


func _profession_trace(opening: Dictionary) -> Dictionary:
	var state := _commit_draft(opening["state"])
	if state.is_empty(): return {}
	var attacked := Step.step(state, [_command(state, "player", "basic_attack", {"target_id": "resident"})])
	assert_true(attacked.get("ok", false))
	if not attacked.get("ok", false): return {}
	state = attacked["state"]
	assert_gte(int(state["actors"]["resident"]["retaliation_started_tick"]), 0)
	var samples: Dictionary = {}
	for _tick in range(240):
		var actor: Dictionary = state["actors"]["resident"]
		var instance := String(actor["action_card_instance_id"])
		var skill := String(actor["deck_state"]["skill_by_instance"].get(instance, ""))
		var phase := String(actor["action_phase"])
		if skill == opening["pack"]["skill_id"] and not samples.has(phase):
			samples[phase] = state.duplicate(true)
		if not state["projectiles"].is_empty() and not samples.has("projectile"):
			samples["projectile"] = state.duplicate(true)
		if samples.has_all(["windup", "active", "recovery"]) \
				and (opening["id"] != PROFESSIONS[0] or samples.has("projectile")):
			break
		if state["phase"] == "draft":
			state = _commit_draft(state)
		else:
			var result := Step.step(state, [])
			assert_true(result.get("ok", false), str(result.get("diagnostics", [])))
			if not result.get("ok", false): return {}
			state = result["state"]
			if not samples.has("contact"):
				for event: Dictionary in result["events"]:
					if event.get("kind", "") == "hit":
						samples["contact"] = state.duplicate(true)
						samples["contact_events"] = result["events"].duplicate(true)
						break
	return samples


func _mount_board(opening: Dictionary, state: Dictionary, dimensions: Vector2i) -> Control:
	var viewport := SubViewport.new()
	viewport.size = dimensions
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var board := Board.new()
	board.size = Vector2(dimensions)
	board.configure_source(opening["source"]["setup_snapshot"]["geometry_projection"], opening["id"], {}, {}, opening["pack"])
	viewport.add_child(board)
	# The actual board-view projection is reused without mounting a second
	# session or giving this test another canonical battle writer.
	var view := View.new()
	view.board_title = Label.new()
	view.board_subtitle = Label.new()
	view.add_child(view.board_title)
	view.add_child(view.board_subtitle)
	view.canvas = board
	_unmounted_views.append(view)
	board.present_walk_context(state["board"], {})
	board.present_height_facts(state["occupancy"], state["actors"])
	board.present_traversal_state(state, {})
	view.present_battle(state, "resident", {}, [], {"player": "陈羽", "resident": "对手"}, "player")
	await get_tree().process_frame
	await get_tree().process_frame
	return board


func test_session_admits_only_exact_materialized_v1_and_v2_tuples() -> void:
	var session := Session.new()
	for old: bool in [true, false]:
		var opening := _opening(PROFESSIONS[0], old)
		if opening.is_empty(): session.free(); return
		var scenario := OldSource.SCENARIO_ID if old else Source.SCENARIO_ID
		var directory := OldSource.CONTENT_DIRECTORY if old else Source.CONTENT_DIRECTORY
		session.set("_pending_entry", {"scenario_id": scenario, "content_directory": directory})
		session.set("_materialized_pending_content", opening["source"]["content"])
		assert_true(session.call("_supported_materialized_entry"))
		session.set("_pending_entry", {"scenario_id": scenario,
			"content_directory": Source.CONTENT_DIRECTORY if old else OldSource.CONTENT_DIRECTORY})
		assert_false(session.call("_supported_materialized_entry"), "mixed source tuple cannot mount")
	assert_false(session.call("_supports_civilian_tuple", Source.SCENARIO_ID, Source.CONTENT_DIRECTORY, OldSource.RULESET_ID))
	assert_false(session.call("_supports_civilian_tuple", "rt.scenario.unknown", Source.CONTENT_DIRECTORY, Source.RULESET_ID))
	session.free()


func test_both_supported_sources_keep_the_first_accepted_attack_checkpoint_barrier() -> void:
	var session := Session.new()
	for old: bool in [true, false]:
		var opening := _opening(PROFESSIONS[1], old)
		if opening.is_empty(): session.free(); return
		var state := _commit_draft(opening["state"])
		var result := Step.step(state, [_command(state, "player", "basic_attack", {"target_id": "resident"})])
		assert_true(result.get("ok", false))
		if not result.get("ok", false): session.free(); return
		session.content_directory = OldSource.CONTENT_DIRECTORY if old else Source.CONTENT_DIRECTORY
		assert_true(session.call("_source_checkpoint_barrier_required", state, result["state"]))
		assert_false(session.call("_source_checkpoint_barrier_required", result["state"], result["state"]))
		session.content_directory = Source.CONTENT_DIRECTORY if old else OldSource.CONTENT_DIRECTORY
		assert_false(session.call("_source_checkpoint_barrier_required", state, result["state"]))
	session.free()


func test_three_real_profession_traces_name_the_current_committed_action_and_clear_at_idle() -> void:
	for id: String in PROFESSIONS:
		var opening := _opening(id)
		if opening.is_empty(): return
		var samples := _profession_trace(opening)
		assert_true(samples.has_all(["windup", "active", "recovery"]), id + ": must reach three real phases")
		if not samples.has_all(["windup", "active", "recovery"]): return
		for phase: String in ["windup", "active", "recovery"]:
			var state: Dictionary = samples[phase]
			var before := var_to_bytes(state)
			var board := await _mount_board(opening, state, Vector2i(640, 360))
			var cue: Dictionary = board.call("profession_action_cue_facts")
			assert_eq(cue.get("phase"), phase)
			assert_eq(cue.get("skill_id"), opening["pack"]["skill_id"])
			assert_eq(cue.get("name"), state["skills"][opening["pack"]["skill_id"]]["display_name"])
			assert_true(String(cue["text"]).ends_with({"windup": "起手", "active": "出招", "recovery": "收势"}[phase]))
			assert_eq(cue["facing"], Vector2i(state["actors"]["resident"]["action_facing_x"], state["actors"]["resident"]["action_facing_y"]))
			if id == PROFESSIONS[0] and phase == "windup":
				assert_gt(cue["segments"].size(), 0, "H0 committed projectile needs a visible real source ray")
				for segment: Dictionary in cue["segments"]:
					assert_eq(segment["source"], "current_h0_cell_step")
					assert_false(segment.has("from_fp"), "no invented H1/fixed-point aim record")
			assert_eq(var_to_bytes(state), before, "draw and projection do not write canonical state")
		var idle := await _mount_board(opening, opening["state"], Vector2i(640, 360))
		assert_eq(idle.call("profession_action_cue_facts"), {}, "no persistent technique marker in draft/idle")


func test_melee_preview_is_cardinal_and_source_blocked_not_the_concept_sweep_square() -> void:
	for id: String in PROFESSIONS.slice(1):
		var opening := _opening(id)
		if opening.is_empty(): return
		var samples := _profession_trace(opening)
		assert_true(samples.has("windup"))
		if not samples.has("windup"): return
		var state: Dictionary = samples["windup"]
		var board := await _mount_board(opening, state, Vector2i(640, 360))
		var cue: Dictionary = board.call("profession_action_cue_facts")
		var actor: Dictionary = state["actors"]["resident"]
		var origin := Vector2i(actor["cell_x"], actor["cell_y"])
		assert_gt(cue["cells"].size(), 0)
		assert_lte(cue["cells"].size(), 4 if id == PROFESSIONS[2] else 1)
		for cell: Vector2i in cue["cells"]:
			assert_eq(absi(cell.x - origin.x) + absi(cell.y - origin.y), 1)
			assert_ne(String(state["board"]["terrain"][cell.y]).substr(cell.x, 1), "#")
			if id == PROFESSIONS[1]: assert_eq(cell - origin, cue["facing"])
		assert_eq(cue["segments"], [])


func test_real_shen_projectile_uses_the_existing_contact_point_and_only_resident_records() -> void:
	var opening := _opening(PROFESSIONS[0])
	if opening.is_empty(): return
	var samples := _profession_trace(opening)
	assert_true(samples.has("projectile"), "actual cast must emit its canonical projectile")
	if not samples.has("projectile"): return
	var state: Dictionary = samples["projectile"]
	var before := var_to_bytes(state)
	var board := await _mount_board(opening, state, Vector2i(1280, 720))
	var marks: Array = board.call("profession_projectile_facts")
	assert_gt(marks.size(), 0)
	assert_false((state["board"] as Dictionary).has("elevation"), "actual source remains H0")
	var expected: Array = []
	for shot: Dictionary in board.get("projectile_facts"):
		assert_false(shot.has("z0"), "the actual H0 view does not fabricate spatial projectile fields")
		if shot["owner_id"] == "resident": expected.append(board.call("civilian_projectile_motion", shot))
	assert_eq(marks, expected, "wood glyph replaces only the skin, never extends the shared wall/body cap")
	for mark: Dictionary in marks:
		assert_eq(mark["source"], "current_h0_cell_step")
	# Pure projection query against a genuine blocked source neighbor. This is
	# not a fabricated live cast or a claimed native wall-impact witness.
	var found_blocker := false
	var rows: Array = state["board"]["terrain"]
	for y: int in range(rows.size()):
		for x: int in range(String(rows[y]).length()):
			if String(rows[y]).substr(x, 1) == "#": continue
			for direction: Vector2i in [Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT]:
				var next := Vector2i(x, y) + direction
				if next.x < 0 or next.y < 0 or next.y >= rows.size() or next.x >= String(rows[y]).length(): continue
				if String(rows[next.y]).substr(next.x, 1) != "#": continue
				var contact: Dictionary = board.call("_h0_projectile_step_facts", Vector2i(x, y), direction, "enemy")
				assert_true(contact["blocked"])
				assert_eq(contact["target_id"], "")
				assert_eq(contact["cap_progress"], 0.5, "drawing stops at the actual cell boundary")
				found_blocker = true
				break
			if found_blocker: break
		if found_blocker: break
	assert_true(found_blocker, "actual materialized source supplies a wall probe")
	assert_eq(var_to_bytes(state), before)
	board.set("profession_pack", {})
	assert_eq(board.call("profession_projectile_facts"), [], "empty V1 metadata does not invent an occupation projectile")


func test_named_phase_copy_fits_and_avoids_actual_bodies_at_both_native_sizes() -> void:
	var opening := _opening(PROFESSIONS[2])
	if opening.is_empty(): return
	var samples := _profession_trace(opening)
	assert_true(samples.has("windup"))
	if not samples.has("windup"): return
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		var board := await _mount_board(opening, samples["windup"], dimensions)
		var found := false
		for label: Dictionary in board.call("depth_phase_label_facts"):
			if label["actor_id"] != "resident": continue
			found = true
			var rect: Rect2 = label["rect"]
			var factor := dimensions.x / 640.0
			assert_lte(FONT.get_string_size(label["text"], HORIZONTAL_ALIGNMENT_LEFT, -1, int(12 * factor)).x + 8 * factor, rect.size.x + 0.01)
			assert_true((board.call("board_projection_geometry")["play_safe_rect"] as Rect2).encloses(rect))
			for body: Dictionary in board.call("_depth_live_body_rects"):
				assert_false(rect.intersects(body["rect"]), "named cue must not cover a source actor")
		assert_true(found)


func test_role_header_uses_admitted_metadata_and_retains_explicit_six_static_fallbacks() -> void:
	var hud := Hud.new()
	hud.facts = {"names": {"resident": "陆青"}}
	assert_eq(hud.resident_header_facts(), {"name": "陆青", "annotation": "", "plaque": Rect2(8, 8, 198, 71)})
	var catalog := Packs.load_catalog()
	assert_true(catalog.get("ok", false))
	if not catalog.get("ok", false): hud.free(); return
	var fallback_count := 0
	var town := Town.new()
	var walks: Dictionary = town.resident_walk_paths()
	for id: String in catalog["profiles"]:
		var pack: Dictionary = catalog["profiles"][id]
		hud.profession_pack = pack.duplicate(true)
		hud.resident_idle_fallback = not walks.has(id)
		var header := hud.resident_header_facts()
		assert_true(String(header["name"]).contains(pack["role_label"]))
		assert_true(String(header["annotation"]).contains("试作"))
		if hud.resident_idle_fallback:
			fallback_count += 1
			assert_true(String(header["annotation"]).ends_with("静帧替代"))
		var extent := TITLE_FONT.get_string_size("清河客栈", HORIZONTAL_ALIGNMENT_LEFT, -1, 14).x
		extent += 16 + FONT.get_string_size(header["annotation"], HORIZONTAL_ALIGNMENT_LEFT, -1, 9).x
		assert_lte(extent, (header["plaque"] as Rect2).size.x - 8)
	assert_eq(fallback_count, 6)
	town.free()
	hud.free()


func test_contact_copy_only_uses_accepted_events_and_clears_after_its_existing_tick_lifetime() -> void:
	var opening := _opening(PROFESSIONS[1])
	if opening.is_empty(): return
	var samples := _profession_trace(opening)
	assert_true(samples.has("contact"))
	if not samples.has("contact"): return
	var state: Dictionary = samples["contact"]
	var before := var_to_bytes(state)
	var board := await _mount_board(opening, state, Vector2i(640, 360))
	assert_eq(board.call("profession_contact_facts"), [], "active pose alone is not a hit")
	board.call("present_room_events", samples["contact_events"])
	var marks: Array = board.call("profession_contact_facts")
	assert_gt(marks.size(), 0)
	for mark: Dictionary in marks:
		var matching := false
		for event: Dictionary in samples["contact_events"]:
			if event.get("kind") == mark["kind"] and event.get("target_id", event.get("actor_id", "")) == mark["target_id"]:
				matching = true
		assert_true(matching, "every mark has an accepted event at this exact step")
	board.set("combat_tick", int(state["combat_tick"]) + 25)
	assert_eq(board.call("profession_contact_facts"), [])
	assert_eq(var_to_bytes(state), before)
