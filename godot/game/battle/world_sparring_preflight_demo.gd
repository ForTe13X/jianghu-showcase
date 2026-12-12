extends Control
## In-game B01 preview scene for the real starting build; inspection stays read-only.

const PreflightServiceScript = preload("res://game/battle/world_sparring_preflight_service.gd")
const PreflightViewScene = preload("res://game/battle/world_sparring_preflight_view.tscn")


func _ready() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var legacy_libs: Dictionary = BattleAssembler.load_libs()
	var item_defs: Dictionary = SkeletonGameState.load_item_defs()
	var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(state, item_defs)
	if source_setup == null:
		push_error("B01 preflight demo could not assemble the live Qinghe rival setup")
		return
	var inspection: Dictionary = PreflightServiceScript.inspect_duel(
		state, source_setup, legacy_libs, item_defs)
	var view: Control = PreflightViewScene.instantiate() as Control
	view.connect("close_requested", Callable(get_tree(), "quit"))
	add_child(view)
	view.call("present_inspection", inspection, false)
	if bool(inspection.get("ok", false)):
		push_error("B01 preflight demo expected the current real build to remain blocked")
