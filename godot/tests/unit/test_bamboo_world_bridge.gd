extends GutTest
## Detached host integration only. Fixtures suppress startup visuals, scene
## instantiation and session mounting; they do not replace Main's source reach,
## visit ticks, transaction plans, replay verification, disk CAS or settlement.
## These tests do not claim rendered scene, native input or controller coverage.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Field = preload("res://game/world/bamboo_field_source.gd")
const Visit = preload("res://game/world/bamboo_field_visit.gd")
const Region = preload("res://game/battle/bamboo_scene_region.gd")
const Protocol = preload("res://game/battle/bamboo_battle_protocol.gd")
const Tx = preload("res://game/battle/bamboo_transaction.gd")
const Gear = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const Catalog = preload("res://labs/skeleton_lab/encounter_tile_catalog.gd")
const TownLayout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Hash = preload("res://core/state_hash.gd")
const DIR := "user://test_bamboo_world_bridge"
const OLD := "res://data/saves/fixtures/save_v17_actual_lu_pending_active7.json"
const OLD_SHA := "39db8fd07d6fc7a5b2817b51b8077ecd9f071359921083b419ed9bc45416cd20"
const MEDICINE := "item.consumable.jinchuang_yao"
var _source_world: Dictionary = {}
var _terminal_world: Dictionary = {}


class FieldView extends SkeletonEncounterTileScreen:
	var shown: Dictionary = {}
	var command := {"move": [0, 0], "run": false}
	var paused := false
	var owned := true
	var area := "exterior"
	var projected: Dictionary = {}
	var visual_position := Vector2.ZERO
	var projections := 0
	var edge_available := false
	var edge_releases := 0

	func _ready() -> void:
		set_process(false)
		set_physics_process(false)
		set_process_input(false)
		set_process_unhandled_input(false)
		set_process_unhandled_key_input(false)
		set_process_shortcut_input(false)

	func _notification(_what: int) -> void:
		pass

	func _input(_event: InputEvent) -> void:
		pass

	func _unhandled_key_input(_event: InputEvent) -> void:
		pass

	func _exit_tree() -> void:
		pass # No art, bindings or deferred presentation were created.

	func enter(context: Dictionary) -> void:
		shown = context.get("template", {}).duplicate(true)
		owned = context.get("bamboo_owned", false)
		area = context.get("local_area_id", "exterior")

	func encounter_template() -> Dictionary:
		return shown.duplicate(true)

	func local_area_id() -> String:
		return area

	func bamboo_owned_exterior() -> bool:
		return owned and area == "exterior"

	func civil_time_paused() -> bool:
		return paused

	func bamboo_command() -> Dictionary:
		return {} if paused else command.duplicate(true)

	func apply_bamboo_projection(projection: Dictionary, _running := false, _move: Array = [0, 0]) -> bool:
		projected = projection.duplicate(true)
		projections += 1
		var body: Array = projection["player"]["body_subpx"]
		visual_position = Vector2(body[0], body[1]) / 1000.0
		return true

	func player_position() -> Vector2:
		return visual_position

	func adjacent_edge_context_allowed() -> bool:
		return bamboo_owned_exterior() and not paused

	func adjacent_edge_request_available(_port_id: String) -> bool:
		return edge_available

	func release_edge_transition() -> void:
		edge_available = false
		edge_releases += 1

	func interaction_available(action_id: String) -> bool:
		return action_id in ["engage", "wild_engage"] and not paused and area == "exterior"


class MenuView extends SkeletonMenuScreen:
	func _ready() -> void:
		set_process(false)
		set_process_input(false)
		set_process_unhandled_input(false)
		set_process_unhandled_key_input(false)
	func _unhandled_input(_event: InputEvent) -> void:
		pass
	func _exit_tree() -> void:
		pass
	func enter(_context: Dictionary) -> void:
		pass


class WorldView extends SkeletonWorldScreen:
	func _ready() -> void:
		set_process(false)
		set_process_input(false)
		set_process_unhandled_input(false)
		set_process_unhandled_key_input(false)
	func _unhandled_key_input(_event: InputEvent) -> void:
		pass
	func _exit_tree() -> void:
		pass
	func enter(_context: Dictionary) -> void:
		pass


class Host extends SkeletonMain:
	var presented: Array = []
	var mount_requests := 0
	var legacy_battle_requests := 0

	func _ready() -> void:
		_item_defs = SkeletonGameState.load_item_defs()
		_crime_defs = SkeletonGameState.load_crime_defs()
		_loot_tables = SkeletonGameState.load_loot_tables()
		set_physics_process(false)
		set_process(false)

	func goto(screen_id: String, context: Dictionary = {}) -> bool:
		# Presentation substitution only. Actual callers still own all state,
		# source adoption, reach checks and SaveManager writes before this seam.
		if is_instance_valid(_current):
			remove_child(_current)
			_current.queue_free()
		var next: SkeletonScreen
		if screen_id == SkeletonScreen.ENCOUNTER:
			next = (SCREENS[SkeletonScreen.ENCOUNTER] as PackedScene).instantiate() as SkeletonScreen
			next.set_script(FieldView)
			next.encounter_action_requested.connect(_on_encounter_action_requested)
		elif screen_id == SkeletonScreen.MENU:
			next = (SCREENS[SkeletonScreen.MENU] as PackedScene).instantiate() as SkeletonScreen
			next.set_script(MenuView)
		else:
			next = (SCREENS[SkeletonScreen.WORLD] as PackedScene).instantiate() as SkeletonScreen
			next.set_script(WorldView)
		next.enter(context)
		add_child(next)
		_current = next
		_current_id = screen_id
		presented.append({"screen": screen_id, "context": context.duplicate(true)})
		return true

	func _mount_saved_rt_sparring() -> Dictionary:
		# The actual scene/session is deliberately not instantiated. Tests verify
		# this boundary was requested only after real admission and a disk commit.
		mount_requests += 1
		return {"ok": true, "diagnostic": ""}

	func _enter_world_battle(_enc_id: String, _presentation_role: String = "",
			_return_screen: String = "") -> void:
		legacy_battle_requests += 1


func before_all() -> void:
	var rich := World.plan_upgrade_rich_build(World.new_hex_game(91), Gear.load_v2())
	assert_true(rich.get("ok", false), str(rich.get("diagnostic")))
	if not rich.get("ok", false): return
	var state: Dictionary = Reducer.apply(rich["candidate_state"], [WorldDelta.from_dict({
		"target_path": "player_tile", "op": "set", "value": Field.TILE_ID,
		"source_system": "test", "reason": "explicit_bamboo_host_locality_fixture"})])
	var gear := Gear.load_v2()
	var grant := Ledger.plan_grant(state[World.INVENTORY_KEY], [
		{"definition_id": MEDICINE, "quantity": 1, "fixed_option_id": ""}],
		{"kind": "test_fixture", "source_id": "test.bamboo.host_recovery", "transaction_id": "synthetic.recovery_item"},
		gear["item_defs"], gear["affix_defs"])
	assert_true(grant.get("ok", false), str(grant.get("diagnostic")))
	if not grant.get("ok", false): return
	state = Reducer.apply_with_dictionary_transitions(state, [], [{"target_path": "", "key": World.INVENTORY_KEY,
		"expected": state[World.INVENTORY_KEY], "value": grant["inventory_after"]}])
	assert_true(World.is_valid(state))
	_source_world = state


func before_each() -> void:
	_clean()


func after_each() -> void:
	await get_tree().process_frame
	_clean()


func _clean() -> void:
	var directory := DirAccess.open(DIR)
	if directory == null: return
	for name: String in directory.get_files(): directory.remove(name)
	DirAccess.remove_absolute(DIR)


func _host(state: Dictionary = {}, write := true) -> Host:
	if write and not state.is_empty(): assert_true(SaveManager.save(DIR, state))
	var host := Host.new()
	host.set_save_dir(DIR)
	host._state = state.duplicate(true)
	host._last_saved_state = state.duplicate(true)
	add_child_autofree(host)
	return host


func _entered(body: Array = []) -> Dictionary:
	if _source_world.is_empty(): fail_test("source world fixture is unavailable"); return {}
	var context := Field.compile()
	var visit := Visit.create(context, "spawn")
	if not body.is_empty(): visit["player_body_subpx"] = body.duplicate()
	var planned := World.plan_set_bamboo_field_visit(_source_world, context, visit)
	assert_true(planned.get("ok", false), str(planned.get("diagnostic")))
	return planned.get("candidate_state", {})


func _field(host: Host) -> FieldView:
	host.call("_goto_encounter")
	var screen := host.current_screen() as FieldView
	assert_not_null(screen)
	return screen


func _slots() -> Dictionary:
	var result: Dictionary = {}
	for name: String in ["save.json", "save.1.json", "save.2.json"]:
		var path := DIR.path_join(name)
		if FileAccess.file_exists(path): result[name] = FileAccess.get_sha256(path)
	return result


func test_save22_genuine_pending_migrates_without_rebasing_or_adding_even_empty_visit() -> void:
	assert_eq(SaveManager.CURRENT_SAVE_VERSION, 23)
	assert_eq(FileAccess.get_sha256(OLD), OLD_SHA)
	var envelope: Variant = SaveManager.read_envelope(OLD)
	assert_true(envelope is Dictionary)
	if not envelope is Dictionary: return
	var old22: Variant = SaveManager.migrate(envelope["state"], 17, 22, World.save_state_migrations())
	assert_true(old22 is Dictionary)
	if not old22 is Dictionary: return
	assert_true(World.is_valid(old22))
	assert_false(old22[World.ACTIVE_BATTLE_KEY].is_empty())
	assert_false(old22.has(World.BAMBOO_FIELD_VISIT_KEY))
	var original: Dictionary = old22.duplicate(true)
	assert_true(SaveManager.save(DIR, old22, 22))
	var disk := _slots()
	var loaded: Variant = SaveManager.load_latest(DIR, World.save_state_migrations())
	assert_eq(loaded, original)
	assert_eq(Hash.of(loaded), Hash.of(original))
	assert_eq(loaded[World.ACTIVE_BATTLE_KEY], original[World.ACTIVE_BATTLE_KEY])
	assert_eq(loaded[World.RNG_CURSORS_KEY], original[World.RNG_CURSORS_KEY])
	assert_false(loaded.has(World.BAMBOO_FIELD_VISIT_KEY), "no automatic empty child may rebase pending source hashes")
	assert_eq(_slots(), disk)
	assert_eq(SaveManager.latest_readable_version(DIR), 22)
	assert_eq(FileAccess.get_sha256(OLD), OLD_SHA)


func test_save22_consumer_rejects_all_future_bamboo_facts_and_core_step_is_opaque() -> void:
	var original := _source_world.duplicate(true)
	var step: Callable = World.save_state_migrations()[22]
	assert_eq(step.call(original), original)
	for kind: String in ["empty_visit", "active14", "receipt13"]:
		var future := original.duplicate(true)
		match kind:
			"empty_visit": future[World.BAMBOO_FIELD_VISIT_KEY] = {}
			"active14": future[World.ACTIVE_BATTLE_KEY] = {"schema_version": 14}
			"receipt13": future[World.SETTLEMENT_RECEIPTS_KEY]["rt.battle.bamboo_000001"] = {"schema_version": 13}
		assert_null(step.call(future), "pre23 consumer refuses " + kind)
	var opaque := {"unknown_consumer": {"pending": "opaque", "version": 23}}
	var moved: Variant = SaveManager.migrate(opaque, 22, 23, SaveManager._migrations())
	assert_eq(moved, opaque)
	moved["unknown_consumer"]["version"] = 7
	assert_eq(opaque["unknown_consumer"]["version"], 23)


func test_main_owns_field_tick_pause_and_projection_while_view_positions_have_no_authority() -> void:
	var host := _host(_entered())
	var screen := _field(host)
	if screen == null: return
	var context := Field.compile()
	var saved := host.game_state().duplicate(true)
	var before: Dictionary = host._bamboo_live_visit.duplicate(true)
	screen.visual_position = Vector2(3000, 1900)
	screen.command = {"move": [1, 0], "run": true}
	var expected := Visit.step(context, before, screen.command)
	assert_true(expected.get("ok", false), str(expected.get("diagnostic")))
	host.call("_advance_bamboo_step")
	assert_eq(host._bamboo_live_visit, expected["visit"])
	assert_eq(screen.projected, Visit.project(context, expected["visit"]))
	assert_eq(host.game_state(), saved, "per-tick visit remains local until a host save barrier")
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), saved)
	assert_ne(screen.visual_position, Vector2(3000, 1900))
	var paused: Dictionary = host._bamboo_live_visit.duplicate(true)
	for reason: String in ["menu_overlay", "interior"]:
		screen.paused = reason == "menu_overlay"
		screen.area = "keeper_hut" if reason == "interior" else "exterior"
		host.call("_advance_bamboo_step")
		assert_eq(host._bamboo_live_visit, paused, reason + " advances neither player nor authored patrol clock")
	screen.area = "exterior"
	screen.paused = false
	host._bamboo_was_interior = false # Unit case ends before the separate door-return operation.


func test_menu_save_and_actual_cold_continue_restore_visit_without_replaying_held_input() -> void:
	var host := _host(_entered())
	var screen := _field(host)
	if screen == null: return
	screen.command = {"move": [1, 0], "run": false}
	for _tick in 11: host.call("_advance_bamboo_step")
	var live: Dictionary = host._bamboo_live_visit.duplicate(true)
	host.call("_open_menu")
	assert_eq(host.current_screen_id(), SkeletonScreen.MENU)
	var saved: Dictionary = SaveManager.load_latest(DIR, World.save_state_migrations())
	assert_eq(saved[World.BAMBOO_FIELD_VISIT_KEY], live)
	var cold := _host({}, false)
	cold.call("_on_continue_requested")
	assert_eq(cold.current_screen_id(), SkeletonScreen.ENCOUNTER)
	assert_eq(cold._bamboo_live_visit, live)
	var restored := cold.current_screen() as FieldView
	assert_not_null(restored)
	if restored == null: return
	assert_eq(restored.command, {"move": [0, 0], "run": false})
	assert_eq(restored.projected, Visit.project(Field.compile(), live))
	assert_eq(cold.game_state(), saved)


func test_local_engage_and_wild_engage_use_real_source_reach_then_commit_before_mount_request() -> void:
	for data: Array in [["engage", [1172000, 576560]], ["wild_engage", [1974000, 1246560]]]:
		_clean()
		var host := _host(_entered())
		var screen := _field(host)
		if screen == null: return
		var before := host.game_state().duplicate(true)
		screen.visual_position = Vector2(data[1][0], data[1][1]) / 1000.0
		screen.encounter_action_requested.emit(data[0])
		assert_eq(host.game_state(), before, "a spoofed view position cannot grant source reach")
		assert_eq(host.mount_requests, 0)
		var source := Field.compile()
		var adopted := World.plan_set_bamboo_field_visit(host.game_state(), source,
			_entered(data[1])[World.BAMBOO_FIELD_VISIT_KEY])
		assert_true(adopted.get("ok", false))
		if not adopted.get("ok", false): return
		# Explicit source-position fixture enters the same live-visit barrier; the
		# view bookmark above was deliberately insufficient.
		host._bamboo_live_visit = adopted["candidate_state"][World.BAMBOO_FIELD_VISIT_KEY].duplicate(true)
		assert_true(host.call("_commit_ordinary", adopted["candidate_state"]))
		screen.encounter_action_requested.emit(data[0])
		var pending := host.game_state()
		assert_eq(pending[World.ACTIVE_BATTLE_KEY]["schema_version"], 14)
		assert_eq(pending[World.ACTIVE_BATTLE_KEY]["trigger_id"], Protocol.TRIGGER_ID)
		assert_eq(host.mount_requests, 1)
		assert_eq(host.legacy_battle_requests, 0)
		assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), pending)
		assert_eq(pending[World.ACTIVE_BATTLE_KEY]["setup_snapshot"]["visit_before"], host._bamboo_live_visit)


func test_source_hotspot_radius_is_inclusive_at58px_and_rejects_one_millipixel_beyond() -> void:
	for row: Array in [["engage", [1172000, 576560]], ["wild_engage", [1974000, 1246560]]]:
		_clean()
		var host := _host(_entered(row[1]))
		if _field(host) == null: return
		var action := Catalog.action_for(Field.TILE_ID, row[0])
		assert_true(host.call("_bamboo_action_reachable", action), "actual 32x48 actor hotspot at exactly58px")
		host._bamboo_live_visit["player_body_subpx"][0] += 1
		assert_true(Visit.validate_snapshot(Field.compile(), host._bamboo_live_visit))
		assert_false(host.call("_bamboo_action_reachable", action), "one millipixel beyond the same actual hotspot")


func test_real_travel_roll_dispatches_bamboo_to_rt_without_legacy_resolution() -> void:
	var chosen: Dictionary = {}
	# Bounded deterministic search finds an actual source table outcome. No RNG
	# stream is patched; Main repeats exactly that genuine ordinary travel.
	for seed_value in range(1, 33):
		var rich := World.plan_upgrade_rich_build(World.new_hex_game(seed_value), Gear.load_v2())
		if not rich.get("ok", false): continue
		var candidate: Dictionary = rich["candidate_state"]
		var rng := RngService.new(World.run_seed(candidate))
		rng.restore_cursors(World.decode_rng_cursors(candidate[World.RNG_CURSORS_KEY]))
		var rolled := World.move_to(candidate, Field.TILE_ID, rng, TownLayout.life_geometry())
		if rolled["encounter"] == Protocol.TRIGGER_ID:
			chosen = candidate
			break
	assert_false(chosen.is_empty(), "an actual ordinary travel roll must be found within the fixed seed set")
	if chosen.is_empty(): return
	var host := _host(chosen)
	host.call("_on_move_requested", Field.TILE_ID)
	assert_eq(host.game_state()["player_tile"], Field.TILE_ID)
	assert_eq(host.game_state()[World.ACTIVE_BATTLE_KEY].get("schema_version"), 14)
	assert_eq(host.mount_requests, 1)
	assert_eq(host.legacy_battle_requests, 0)
	assert_true(Visit.validate_snapshot(Field.compile(), host.game_state()[World.BAMBOO_FIELD_VISIT_KEY]))
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), host.game_state())


func test_main_checkpoint_sink_duplicate_and_losing_disk_cas_preserve_authoritative_winner() -> void:
	var host := _host(_entered())
	assert_true(host.call("_begin_bamboo_pending", Protocol.TRIGGER_ID)["ok"])
	var pending := host.game_state().duplicate(true)
	var active: Dictionary = pending[World.ACTIVE_BATTLE_KEY]
	var prepared := Tx.prepare(pending)
	assert_true(prepared.get("ok", false), str(prepared.get("diagnostic")))
	if not prepared.get("ok", false): return
	var one := _segment(prepared["state"], 1)
	assert_false(one.is_empty())
	if one.is_empty(): return
	assert_true(host.call("_persist_rt_sparring_checkpoint", one["payload"], one["transcript"], active["battle_id"]))
	var saved := host.game_state().duplicate(true)
	var disk := _slots()
	assert_true(host.call("_persist_rt_sparring_checkpoint", one["payload"], one["transcript"], active["battle_id"]))
	assert_eq(host.game_state(), saved)
	assert_eq(_slots(), disk, "duplicate checkpoint does not rotate slots or increase sequence")
	var two := _segment(one["state"], 1)
	var three := _segment(one["state"], 2)
	var winner := Tx.checkpoint(saved, three["payload"], three["transcript"])
	assert_true(winner.get("ok", false), str(winner.get("diagnostic")))
	if not winner.get("ok", false): return
	assert_true(SaveManager.save(DIR, winner["candidate_state"]))
	assert_false(host.call("_persist_rt_sparring_checkpoint", two["payload"], two["transcript"], active["battle_id"]))
	assert_push_error("SaveManager.save_if_latest_matches: latest committed state changed; candidate rejected")
	assert_eq(host.game_state(), saved, "losing host never adopts its candidate")
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), winner["candidate_state"])
	var cold := _host(winner["candidate_state"], false)
	var entry: Dictionary = cold.call("_rt_sparring_pending_entry_context")
	assert_true(entry.get("ok", false), str(entry.get("diagnostic")))
	assert_eq(Tx.prepare(cold.game_state())["state"], three["state"])


func test_real_downing_settles_once_returns_exact_source_and_recovery_does_not_teleport() -> void:
	var terminal := _downed_terminal()
	assert_false(terminal.is_empty())
	if terminal.is_empty(): return
	var host := _host(terminal)
	var before := host.game_state().duplicate(true)
	var active: Dictionary = before[World.ACTIVE_BATTLE_KEY]
	var projected := Tx.project_terminal(before)
	assert_true(projected.get("ok", false), str(projected.get("diagnostic")))
	if not projected.get("ok", false): return
	host._rt_mounted_return_context = active["return_context"].duplicate(true)
	host.call("_finish_bamboo_exit")
	var after := host.game_state().duplicate(true)
	assert_eq(after[World.ACTIVE_BATTLE_KEY], {})
	assert_eq(after["battles_fought"], before["battles_fought"] + 1)
	assert_eq(World.player_hp(after), 0, "real accepted enemy actions produced the downing")
	assert_eq(host.current_screen_id(), SkeletonScreen.WORLD, "downed player gets the existing recovery surface")
	var outcome: Dictionary = projected["outcome"]
	var body: Array = outcome["visit_after"]["player_body_subpx"]
	assert_eq(after[World.BAMBOO_FIELD_VISIT_KEY], outcome["visit_after"])
	assert_true(Field.compile().body_is_walkable(body))
	assert_eq(after[World.BAMBOO_FIELD_VISIT_KEY]["elapsed_ticks"], before[World.BAMBOO_FIELD_VISIT_KEY]["elapsed_ticks"])
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), after)
	var slots := _slots()
	var retry: Dictionary = host.call("_settle_bamboo_terminal", active["battle_id"], active["attempt_seq"], projected["outcome_hash"])
	assert_true(retry.get("already_settled", false))
	assert_eq(host.game_state(), after)
	assert_eq(_slots(), slots)
	host.call("_on_consume_requested", MEDICINE)
	assert_gt(World.player_hp(host.game_state()), 0, "only the owned source medicine restores HP")
	assert_eq(host.game_state()[World.BAMBOO_FIELD_VISIT_KEY], after[World.BAMBOO_FIELD_VISIT_KEY])
	assert_eq(host.game_state()[World.INVENTORY_KEY]["stack_counts"].get(MEDICINE, 0), 0)
	host.call("_goto_encounter")
	var view := host.current_screen() as FieldView
	assert_not_null(view)
	if view != null:
		assert_eq(view.projected["player"]["body_subpx"], body)
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), host.game_state())


func test_edge_requires_owned_source_pose_even_when_view_and_latch_claim_the_real_port() -> void:
	var host := _host(_entered())
	var view := _field(host)
	if view == null: return
	var context := Field.compile()
	var port: Dictionary = Catalog.edge_ports(view.encounter_template())[0]
	var edge: Array = port["edge_position"]
	var forged := host._bamboo_live_visit.duplicate(true)
	forged["player_body_subpx"] = [roundi(edge[0] * 1000), roundi(edge[1] * 1000)]
	assert_true(Visit.validate_snapshot(context, forged), "the forged view uses a genuine physical port")
	view.apply_bamboo_projection(Visit.project(context, forged))
	view.edge_available = true
	var before := host.game_state().duplicate(true)
	var slots := _slots()
	host.call("_on_adjacent_edge_requested", String(port["id"]), view)
	assert_eq(host.game_state(), before, "screen projection cannot move the owned visit to the edge")
	assert_eq(_slots(), slots, "refusal precedes travel RNG/CAS")
	assert_eq(view.edge_releases, 1)
	assert_eq(host.mount_requests, 0)
	assert_eq(host.legacy_battle_requests, 0)
	# Explicit detached fixture at that same legal port proves the guard does not
	# disable a source-owned edge. This is not ordinary walking/input evidence.
	host.free()
	var actual := _host(_entered(forged["player_body_subpx"]))
	var actual_view := _field(actual)
	if actual_view == null: return
	actual_view.edge_available = true
	actual.call("_on_adjacent_edge_requested", String(port["id"]), actual_view)
	assert_eq(actual.game_state()["player_tile"], port["destination_tile_id"])
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), actual.game_state())


func test_historical_square_bamboo_retains_legacy_dispatch_without_field_adoption() -> void:
	# This fixture records which production route is requested. Its suppressed
	# legacy resolver does not claim a newly simulated legacy battle outcome.
	var square: Dictionary = Reducer.apply(World.new_game(91), [WorldDelta.from_dict({
		"target_path": "player_tile", "op": "set", "value": Field.TILE_ID,
		"source_system": "test", "reason": "historical_square_bamboo_locality_fixture"})])
	assert_true(World.is_valid(square))
	var host := _host(square)
	var view := _field(host)
	if view == null: return
	assert_false(view.bamboo_owned_exterior())
	assert_false(host.call("_ensure_bamboo_visit"))
	assert_false(host.game_state().has(World.BAMBOO_FIELD_VISIT_KEY))
	assert_eq(host._bamboo_live_visit, {})
	var slots := _slots()
	view.encounter_action_requested.emit("engage")
	assert_eq(host.legacy_battle_requests, 1)
	assert_eq(host.mount_requests, 0)
	assert_eq(host.game_state(), square)
	host.call("_present_committed_arrival", square, Field.TILE_ID, Protocol.TRIGGER_ID)
	assert_eq(host.legacy_battle_requests, 2, "historical rolled arrival also keeps its automatic route")
	assert_eq(host.mount_requests, 0)
	assert_false(host.game_state().has(World.BAMBOO_FIELD_VISIT_KEY))
	assert_eq(_slots(), slots, "no modern source adoption or allocation was smuggled into the historical route")


func _command(state: Dictionary, id: String, selected: Array) -> Dictionary:
	var sequence: int = state["actors"][id]["last_command_seq"] + 1
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": sequence, "request_id": "bamboo_host_%s_%d" % [id, sequence], "actor_id": id,
		"source": "manual" if id == "player" else "npc", "kind": "draft_commit",
		"payload": {"card_instance_ids": selected}}


func _segment(opening: Dictionary, steps: int) -> Dictionary:
	var state := opening.duplicate(true)
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	for _tick in steps:
		if Tx.terminal_drain_diagnostic(state).is_empty(): break
		var commands: Array[Dictionary] = []
		if state["phase"] == "draft":
			for id: String in state["draft_pending_actors"]:
				var offered: Array = state["actors"][id]["deck_state"]["candidates"]
				commands.append(_command(state, id, [] if id == "player" else offered.slice(0, mini(3, offered.size()))))
		var result := Step.step(state, commands)
		if not result.get("ok", false): fail_test(str(result.get("diagnostics"))); return {}
		var appended := Codec.append_step(transcript, state, commands, result)
		if not appended.get("ok", false): fail_test(str(appended.get("diagnostic"))); return {}
		transcript = appended["transcript"]
		state = result["state"]
	var captured := Codec.capture_checkpoint(state)
	if not captured.get("ok", false): fail_test("actual checkpoint capture refused"); return {}
	return {"state": state, "transcript": transcript, "payload": Codec.encode_checkpoint(captured["checkpoint"])}


func _downed_terminal() -> Dictionary:
	if not _terminal_world.is_empty(): return _terminal_world.duplicate(true)
	var begun := Tx.begin(_entered())
	assert_true(begun.get("ok", false), str(begun.get("diagnostic")))
	if not begun.get("ok", false): return {}
	var world: Dictionary = begun["candidate_state"]
	var prepared := Tx.prepare(world)
	if not prepared.get("ok", false): fail_test(str(prepared.get("diagnostic"))); return {}
	var state: Dictionary = prepared["state"]
	# Empty player drafts deliberately offer no attacks. Real source enemies,
	# ordinary movement and replayed accepted ticks must produce the downing.
	for _chunk in 200:
		if Tx.terminal_drain_diagnostic(state).is_empty():
			assert_eq(state["terminal_result"], "defeat")
			if state["terminal_result"] != "defeat": return {}
			_terminal_world = world
			return world.duplicate(true)
		var segment := _segment(state, 120)
		if segment.is_empty(): return {}
		var checkpoint := Tx.checkpoint(world, segment["payload"], segment["transcript"])
		if not checkpoint.get("ok", false): fail_test(str(checkpoint.get("diagnostic"))); return {}
		world = checkpoint["candidate_state"]
		state = segment["state"]
	fail_test("actual source enemies did not down the idle player within 24000 accepted steps")
	return {}
