extends RefCounted
## Real factory/life-kernel arrivals for source tests; no assigned NPC poses.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
static var _arrivals: Dictionary = {}


static func world_at_resident_cell(wanted_cell: Array) -> Dictionary:
	var key := str(wanted_cell)
	if _arrivals.has(key):
		return _arrivals[key].duplicate(true)
	var world := World.new_hex_game(91)
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	var source := Life.compile_source(geometry)
	var life: Dictionary = world[World.QINGHE_TOWN_KEY]["life"]
	var initial_life: Dictionary = life
	var initial_grain: int = world["world"]["tiles"][World.WORLD_START_TILE]["resource_pools"]["grain"]
	var grain := initial_grain
	for _minute in range(720):
		var next := Life.advance_minute_compiled(life, int(world["current_day"]),
			(int(life["minute_of_day"]) + 1) % 1440, source, grain)
		if not next["ok"]:
			return {}
		life = next["life"]
		grain -= int(next["grain_consumed"])
		for resident: Dictionary in Life.projection(life):
			if resident["id"] != "npc.qinghe.a_he" or resident["cell"] != wanted_cell \
					or resident["site_id"] != "qinghe.east_teahouse" or resident["floor_id"] != "floor_1":
				continue
			var delta := WorldDelta.from_dict({"target_path": WorldDelta.join_segments(
				["world", "tiles", World.WORLD_START_TILE, "resource_pools", "grain"]),
				"op": "add", "value": grain - initial_grain, "source_system": "skeleton_lab", "reason": "actual civil-kernel grain use in test initialization"})
			var committed: Variant = Reducer.apply_with_dictionary_transitions(world, [delta], [
				{"target_path": World.QINGHE_TOWN_KEY, "key": "life", "expected": initial_life, "value": life}])
			if not committed is Dictionary or not World.is_valid(committed) or not Life.validate_source(life, geometry):
				return {}
			_arrivals[key] = committed.duplicate(true)
			return committed
	return {}
