extends RefCounted
## Presentation-only battle role labels shared by Main and BattleScreen.
## This vocabulary describes playback context; it does not authorize simulation
## or world-state changes.

const BATTLE_ROLE_MENU := "menu_drill"
const BATTLE_ROLE_WORLD := "ambient_encounter"
const BATTLE_ROLE_RIVAL := "qinghe_rival"
const BATTLE_ROLE_QINGHE_DISTURB := "qinghe_disturb"
const BATTLE_ROLE_QINGHE_RESIDENT_VIOLENCE := "qinghe_resident_violence"
const BATTLE_ROLE_PURSUIT := "pursuit"
const BATTLE_ROLE_MAIN := "main_goal"
const BATTLE_ROLE_FIXTURE := "synthetic_fixture"

const BATTLE_PRESENTATION_ROLES: PackedStringArray = [
	BATTLE_ROLE_MENU, BATTLE_ROLE_WORLD, BATTLE_ROLE_RIVAL, BATTLE_ROLE_PURSUIT,
	BATTLE_ROLE_MAIN, BATTLE_ROLE_FIXTURE, BATTLE_ROLE_QINGHE_DISTURB,
	BATTLE_ROLE_QINGHE_RESIDENT_VIOLENCE,
]
