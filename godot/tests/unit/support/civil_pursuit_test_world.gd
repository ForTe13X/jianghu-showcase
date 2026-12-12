extends RefCounted
## Read-only genuine Save18 -> explicit opt-in -> actual joint civil minute.
## These are detached rule inputs, not human or native movement evidence.
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const FIXTURE := "res://data/saves/fixtures/save_v18_actual_response_escape.json"
const SHA := "275a385e1b1514d40f20692f160d1538056f253310dd8460cdf85b836475eb1a"


static func ready() -> Dictionary:
	if FileAccess.get_sha256(FIXTURE) != SHA: return {"ok": false, "diagnostic": "genuine Save18 bytes differ"}
	var envelope: Variant = SaveManager.read_envelope(FIXTURE)
	if not envelope is Dictionary or envelope.get("save_version") != 18: return {"ok": false, "diagnostic": "genuine envelope differs"}
	var migrated: Variant = SaveManager.migrate(envelope["state"], 18, 19, World.save_state_migrations())
	if not migrated is Dictionary or migrated != envelope["state"]: return {"ok": false, "diagnostic": "identity compatibility differs"}
	var enabled := World.plan_enable_civil_pursuit(migrated, Layout.life_geometry())
	if not enabled.get("ok", false): return enabled
	var world: Dictionary = enabled["candidate_state"]
	for _minute in range(12):
		var contact := World.civil_pursuit_contact(world, Layout.life_geometry())
		if not contact.get("ok", false): return contact
		if contact.get("eligible", false): return {"ok": true, "world": world, "contact": contact, "diagnostic": ""}
		var rng := RngService.new(World.run_seed(world))
		rng.restore_cursors(World.decode_rng_cursors(world[World.RNG_CURSORS_KEY]))
		var planned := World.plan_advance_civil_time(world, 1, Layout.life_geometry(), rng, world["qinghe_town"]["player_local_pose"])
		if not planned.get("ok", false): return planned
		world = planned["candidate_state"]
	return {"ok": false, "diagnostic": "actual case did not physically contact in twelve joint minutes"}
