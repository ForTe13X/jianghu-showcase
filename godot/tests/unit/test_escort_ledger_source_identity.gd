extends GutTest
## Authored encounter initialization only. No live room ACT admission,
## ownership grant, random travel selection or terminal/reward proof is claimed.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const WorldEncounter = preload("res://labs/skeleton_lab/world_encounter.gd")
const Geometry = preload("res://labs/skeleton_lab/locations/escort_ledger_geometry.gd")
const TRIGGER_ID := "enc.qinghe.escort_ledger"
const ENCOUNTER_ID := "encounter.qinghe.escort_ledger"
const LEGACY_TRIGGER_ID := "enc.qinghe.escort_chain_grab"
const TILE_PATH := "res://labs/world_tile_lab/data/tiles/abandoned_escort.json"
const LOADOUT_ROOT := "res://labs/combat_lab/data/loadouts/"
const SKILL_ROOT := "res://labs/combat_lab/data/skills/"


func test_dedicated_room_trigger_resolves_without_changing_legacy_random_tile_table() -> void:
	assert_eq(WorldEncounter.resolve_trigger(TRIGGER_ID), ENCOUNTER_ID)
	var tile: WorldTileState = WorldTileState.from_json_string(FileAccess.get_file_as_string(TILE_PATH))
	assert_not_null(tile)
	if tile == null: return
	assert_eq(tile.id, Geometry.TILE_ID)
	assert_eq(Geometry.LOCATION_ID, "accounts_hall")
	assert_eq(Array(tile.encounter_tables), ["enc.qinghe.escort_looter", "enc.qinghe.escort_loot_split",
		"enc.qinghe.escort_chain_grab", "enc.qinghe.escort_ironclad"],
		"the room action is explicit; old random travel order/weights remain untouched")
	assert_false(tile.encounter_tables.has(TRIGGER_ID), "a dedicated room is not a new random travel roll")
	assert_eq(WorldEncounter.enemy_roster(TRIGGER_ID), PackedStringArray([
		"npc.qinghe.escort_ledger_saber", "npc.qinghe.escort_ledger_crossbow"]),
		"public roster lookup resolves actual new identities in authored order")


func test_new_authored_roster_is_parseable_and_all_loadout_skill_references_resolve() -> void:
	var template: EncounterSetup = WorldEncounter.load_template(ENCOUNTER_ID)
	assert_not_null(template)
	if template == null: return
	assert_eq(template.id, ENCOUNTER_ID)
	var units := _units_by_id(template)
	assert_eq(units.keys(), ["player", "saber", "crossbow"])
	assert_eq(units["saber"]["character"]["id"], "npc.qinghe.escort_ledger_saber")
	assert_eq(units["crossbow"]["character"]["id"], "npc.qinghe.escort_ledger_crossbow")
	assert_eq([units["saber"]["character"]["stats"]["hp"],
		units["crossbow"]["character"]["stats"]["hp"]], [65, 55])
	for actor_id: String in ["saber", "crossbow"]:
		var unit: Dictionary = units[actor_id]
		assert_eq(unit["side"], "enemy")
		assert_eq(unit["character"]["stats"]["inner"], 25)
		assert_true(Geometry.is_passable(Geometry.definition()["actor_anchors"][actor_id]))
		var loadout_id := String(unit["loadout_id"])
		var loadout_path := LOADOUT_ROOT.path_join(loadout_id.get_slice(".", 2) + ".json")
		assert_true(FileAccess.file_exists(loadout_path), loadout_id)
		var loadout: LoadoutDef = LoadoutDef.from_json_string(FileAccess.get_file_as_string(loadout_path))
		assert_not_null(loadout)
		if loadout == null: continue
		assert_eq(loadout.character_id, loadout_id)
		assert_false(loadout.slots.is_empty(), "the posted source must have real executable skill definitions")
		for slot: Dictionary in loadout.slots:
			var skill_id := String(slot["skill_id"])
			var skill_path := SKILL_ROOT.path_join(skill_id.get_slice(".", 2) + ".json")
			assert_true(FileAccess.file_exists(skill_path), skill_id)
			var skill: SkillDef = SkillDef.from_json_string(FileAccess.get_file_as_string(skill_path))
			assert_not_null(skill)
			if skill != null: assert_eq(skill.id, skill_id)


func test_public_world_assembly_preserves_actual_player_and_authored_enemy_records() -> void:
	var world := World.new_game(91)
	var before := world.duplicate(true)
	var template: EncounterSetup = WorldEncounter.load_template(ENCOUNTER_ID)
	assert_not_null(template)
	if template == null: return
	var template_before := template.to_dict()
	var setup: EncounterSetup = WorldEncounter.build_setup(TRIGGER_ID, world["player"])
	assert_not_null(setup)
	if setup == null: return
	var units := _units_by_id(setup)
	var original_units := _units_by_id(template)
	assert_eq(units["player"]["character"]["stats"], world["player"]["stats"])
	assert_eq(units["player"]["loadout_id"], world["player"]["loadout_id"])
	for actor_id: String in ["saber", "crossbow"]:
		assert_eq(units[actor_id], original_units[actor_id], "assembly cannot substitute a demo enemy")
	assert_eq(template.to_dict(), template_before)
	assert_eq(world, before, "read-only source construction allocates no battle/seed/record/reward")
	units["saber"]["character"]["stats"]["hp"] = 1
	assert_eq(WorldEncounter.load_template(ENCOUNTER_ID).to_dict(), template_before,
		"consumer-owned setup changes cannot alter the authored template")


func test_template_player_placeholder_cannot_override_real_player_stats_or_loadout() -> void:
	var world := World.new_game(91)
	var before := world.duplicate(true)
	var template: EncounterSetup = WorldEncounter.load_template(ENCOUNTER_ID)
	assert_not_null(template)
	if template == null: return
	# A factory-authored unit test deliberately varies only the placeholder.
	# This never installs a new build or writes the world player's resources.
	var raw := template.to_dict()
	for unit: Dictionary in raw["units"]:
		if unit["id"] != "player": continue
		unit["character"]["stats"]["hp"] = 999
		unit["character"]["stats"]["inner"] = 1
		unit["character"]["stats"]["attack"] = 999
		unit["loadout_id"] = "npc.qinghe.bailian_thug"
	var placeholder: EncounterSetup = EncounterSetup.from_dict(raw)
	assert_not_null(placeholder)
	if placeholder == null: return
	var setup: EncounterSetup = WorldEncounter.assemble(world["player"], placeholder)
	assert_not_null(setup)
	if setup == null: return
	var player: Dictionary = _units_by_id(setup)["player"]
	assert_eq(player["character"]["stats"], world["player"]["stats"])
	assert_eq(player["loadout_id"], world["player"]["loadout_id"])
	assert_ne(player["character"]["stats"]["hp"], 999)
	assert_ne(player["loadout_id"], "npc.qinghe.bailian_thug")
	assert_eq(world, before)
	assert_eq(_units_by_id(placeholder)["player"]["character"]["stats"]["hp"], 999,
		"the public assembler changes its setup copy, not either input")


func test_legacy_chain_identity_and_existing_defeat_record_remain_separate() -> void:
	assert_eq(WorldEncounter.resolve_trigger(LEGACY_TRIGGER_ID), "encounter.qinghe.escort_chain_grab")
	var legacy: EncounterSetup = WorldEncounter.load_template("encounter.qinghe.escort_chain_grab")
	assert_not_null(legacy)
	if legacy == null: return
	var original := legacy.to_dict()
	var old_units := _units_by_id(legacy)
	assert_eq(old_units.keys(), ["player", "chain", "looter"])
	assert_eq(old_units["chain"]["character"]["id"], "npc.qinghe.escort_chain")
	assert_eq(old_units["looter"]["character"]["id"], "npc.qinghe.escort_looter_b")
	var world := World.new_game(91)
	var record: Dictionary = world["record"].duplicate(true)
	var setup: EncounterSetup = WorldEncounter.build_setup(TRIGGER_ID, world["player"])
	assert_not_null(setup)
	assert_eq(world["record"], record, "initialization cannot mark old or new people defeated")
	assert_eq(WorldEncounter.load_template("encounter.qinghe.escort_chain_grab").to_dict(), original)
	assert_eq(WorldEncounter.enemy_roster(LEGACY_TRIGGER_ID), PackedStringArray([
		"npc.qinghe.escort_chain", "npc.qinghe.escort_looter_b"]))
	for identity: String in WorldEncounter.enemy_roster(TRIGGER_ID):
		assert_false(WorldEncounter.enemy_roster(LEGACY_TRIGGER_ID).has(identity),
			"new room records cannot reuse either legacy enemy's persistent identity")


func _units_by_id(setup: EncounterSetup) -> Dictionary:
	var result := {}
	for unit: Dictionary in setup.to_dict()["units"]:
		result[String(unit["id"])] = unit
	return result
