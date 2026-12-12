extends Node
## Direct visual probe for the authored Battle room after shared header spacing.

const BATTLE = preload("res://labs/skeleton_lab/screens/battle_screen.tscn")
const ENCOUNTER = "res://labs/combat_lab/data/encounters/a_he_teahouse_assault.json"


func _ready() -> void:
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(ENCOUNTER))
	var context := SkeletonMain.battle_context(setup, 7,
		SkeletonMain.BATTLE_ROLE_QINGHE_RESIDENT_VIOLENCE, SkeletonScreen.TOWN)
	context["battle_visuals_enabled"] = true
	context["beat"] = 1
	var screen := BATTLE.instantiate() as SkeletonBattleScreen
	screen.enter(context)
	add_child(screen)
	for frame in range(24):
		await get_tree().process_frame
	print("Teahouse layout: field=", screen.get_node("%Field").get_global_rect(),
		" room_active=", screen.get("_room_active"))
	get_tree().quit()
