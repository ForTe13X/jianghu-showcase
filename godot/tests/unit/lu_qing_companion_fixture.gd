extends RefCounted
## Synthetic test construction only. Production Main must obtain locality from
## real input and publish departure together with an accepted TravelOffer.
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Geometry = preload("res://labs/skeleton_lab/locations/mass_grave_companion_geometry.gd")

static func town5(seed: int = 91) -> Dictionary:
	var state := World.new_hex_game(seed)
	var address := lu_address(state)
	var source = Life.compile_source(Layout.life_geometry())
	for direction: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]:
		var at := address.duplicate(true)
		at["cell"] = [address["cell"][0] + direction[0], address["cell"][1] + direction[1]]
		if not source.address_valid(at): continue
		var enabled := World.plan_enable_civil_response(state, Layout.life_geometry(), pose(at))
		if not enabled.get("ok", false): return {}
		var pursuit := World.plan_enable_civil_pursuit(enabled["candidate_state"], Layout.life_geometry())
		return pursuit.get("candidate_state", {})
	return {}

static func lu_address(state: Dictionary) -> Dictionary:
	for row: Dictionary in state["qinghe_town"]["life"]["residents"]:
		if row["id"] == "npc.qinghe.lu_qing": return {"site_id": row["site_id"], "floor_id": row["floor_id"], "cell": row["cell"].duplicate()}
	return {}

static func pose(address: Dictionary) -> Dictionary:
	return {"schema_version": 1, "screen": "town", "tile_id": World.WORLD_START_TILE, "site_id": address["site_id"],
		"floor_id": address["floor_id"], "player_position_milli": [address["cell"][0] * 16000 + 8000, address["cell"][1] * 16000 + 8000],
		"transition": "none", "facing_row": 0}

static func contact_world(seed: int = 91) -> Dictionary:
	var state := town5(seed)
	if state.is_empty(): return {}
	var adopted := World.plan_enable_lu_qing_companion(state, Layout.life_geometry())
	if not adopted.get("ok", false): return {}
	state = adopted["candidate_state"]
	var departed := World.plan_start_lu_qing_assignment(state, Layout.life_geometry(), lu_address(state))
	if not departed.get("ok", false): return {}
	# Declared unit input, not evidence of an actual travel edge or native input.
	state = Reducer.apply(departed["candidate_state"], [WorldDelta.from_dict({"target_path": "player_tile", "op": "set",
		"value": Geometry.TILE_ID, "source_system": "test", "reason": "arranged_actual_source_tile"})])
	var entered := World.plan_enter_mass_grave_companion(state, Geometry.definition())
	if not entered.get("ok", false): return {}
	state = entered["candidate_state"]
	for index in 3:
		var stepped := World.plan_step_mass_grave_companion(state, [0, -1], World.mass_grave_companion_visit(state)["cell"], Geometry.definition())
		if not stepped.get("ok", false): return {}
		state = stepped["candidate_state"]
	return state
