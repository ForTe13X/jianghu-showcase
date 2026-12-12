class_name JianghuRichLegacyBattleAdapter
extends RefCounted
## Lossless bridge for actual rich ownership into existing automatic consumers.
## No RNG, battle allocation, reducer, saver or preset substitution occurs here.

const OwnershipCatalogs = preload("res://game/build/ownership_catalog_compatibility.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const WorldEncounter = preload("res://labs/skeleton_lab/world_encounter.gd")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const GearCatalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const MartialCatalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const Martial = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const Resolver = preload("res://game/build/build_resolver.gd")
const BuildAssembler = preload("res://labs/loot_lab/build_assembler.gd")
const Law = preload("res://labs/crime_law_lab/law_sim.gd")
const PURSUIT_PLAYER_LOADOUT := "npc.qinghe.chen_yu.breakout_focus"


static func assemble(state: Dictionary, template: EncounterSetup,
		player_override: Dictionary = {}) -> Dictionary:
	if not World.is_valid(state) or not Inventory.is_valid(state.get(World.INVENTORY_KEY)) \
			or not state.has(World.MARTIAL_BUILD_KEY) or template == null:
		return _failed("legacy battle bridge requires the actual rich world and template")
	if not state[World.ACTIVE_BATTLE_KEY].is_empty():
		return _failed("a saved pending battle cannot enter another legacy battle")
	var gear := OwnershipCatalogs.load_for_inventory(state[World.INVENTORY_KEY])
	var martial := MartialCatalog.load_catalog()
	if not bool(gear.get("ok", false)) or not bool(martial.get("ok", false)):
		return _failed("actual legacy build sources are unavailable")
	var chosen := Martial.selection(state[World.MARTIAL_BUILD_KEY], state[World.INVENTORY_KEY]["equipped"])
	var resolved := Resolver.resolve(state["player"], state[World.INVENTORY_KEY],
		state[World.MARTIAL_BUILD_KEY], chosen, gear, martial)
	var compatible := Resolver.legacy_compatibility(state[World.MARTIAL_BUILD_KEY], chosen, resolved)
	if not bool(compatible.get("ok", false)):
		return _failed(String(compatible.get("diagnostic", "actual build has no lossless legacy mapping")))
	if state["player"]["loadout_id"] != compatible["loadout_id"]:
		return _failed("preserved player preset has no lossless rich legacy mapping")
	var loadout_id: String = compatible["loadout_id"]
	if not player_override.is_empty():
		if player_override.size() != 2 or not player_override.has_all(["stats", "loadout_id"]) \
				or not player_override["stats"] is Dictionary \
				or player_override["stats"] != state["player"]["stats"] \
				or typeof(player_override["loadout_id"]) != TYPE_STRING:
			return _failed("legacy override must preserve the exact current base player stats")
		for key: Variant in player_override["stats"]:
			if typeof(key) != TYPE_STRING or typeof(player_override["stats"][key]) != TYPE_INT:
				return _failed("legacy override must preserve the current integer stat types")
		if player_override["loadout_id"] != loadout_id:
			if player_override["loadout_id"] != PURSUIT_PLAYER_LOADOUT or not _actual_pursuit_template(template):
				return _failed("legacy loadout override is not the actual named pursuit mapping")
			loadout_id = PURSUIT_PLAYER_LOADOUT
	var setup := WorldEncounter.assemble({"stats": compatible["stats"], "loadout_id": loadout_id}, template)
	if setup == null:
		return _failed("legacy template could not carry the resolved current player")
	var image: Dictionary = setup.to_dict()
	for unit: Dictionary in image["units"]:
		if unit["side"] != "player":
			continue
		var projected: Variant = BuildAssembler.augment_projection(unit["character"],
			compatible["stats"], compatible["grant_status_ids"])
		if not projected is Dictionary:
			return _failed("legacy status projection is outside its core grammar")
		unit["character"] = projected
	var complete := EncounterSetup.from_dict(image)
	if complete == null:
		return _failed("complete lossless legacy setup is invalid")
	return {"ok": true, "setup": complete, "diagnostic": ""}


static func _actual_pursuit_template(template: EncounterSetup) -> bool:
	var checked: Dictionary = {}
	for trigger_id: String in Law.TIER_PURSUIT_ENC.values():
		if checked.has(trigger_id):
			continue
		checked[trigger_id] = true
		var encounter_id := WorldEncounter.resolve_trigger(trigger_id)
		if encounter_id != template.id:
			continue
		var actual := WorldEncounter.load_template(encounter_id)
		return actual != null and actual.to_dict() == template.to_dict()
	return false


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "setup": null, "diagnostic": reason}
