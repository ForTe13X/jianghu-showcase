extends GutTest
## C02: the controlled actor identity does not depend on its current policy mode.

const BattleSession = preload("res://labs/combat_rt_lab/presentation/battle_session.gd")


func test_player_identity_survives_initial_auto_and_assist_modes() -> void:
	for mode in ["manual", "assist", "auto"]:
		var actors := {"hero": {"side": "player", "control_mode": mode}}
		assert_eq(BattleSession.resolve_player_actor_id(actors, "hero"), "hero",
			"the scene's player identity remains stable when policy mode is %s" % mode)


func test_player_identity_rejects_missing_or_opposing_actor() -> void:
	var actors := {
		"hero": {"side": "player", "control_mode": "auto"},
		"blade": {"side": "enemy", "control_mode": "npc"},
	}
	assert_eq(BattleSession.resolve_player_actor_id(actors, "missing"), "")
	assert_eq(BattleSession.resolve_player_actor_id(actors, "blade"), "")
