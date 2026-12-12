# C01 rooted status capture

- Scene: `res://labs/combat_rt_lab/demo/rt_c01_group_decisions.tscn`
- Scenario: `rt.scenario.rt10_2v3` (`rt.battle.rt10_preview`, seed `1701`)
- Ruleset: `rt.ruleset.c01_group_decisions` v2
- Godot: `4.6.2-stable (official)`
- Source revision: `c49ce4a` (`codex/jianghu-next-stage`); this capture also includes the working-tree presentation changes present at capture time.
- Primary evidence: `rooted_actor_status.png`, captured from the live Godot game viewport via Godot MCP at tick `929` (1280x720). The screen shows the companion card with `ROOTED 59 TICKS` and the board placement.
- Runtime readback: companion `root_until_tick=988`; label path `/root/RTC01GroupDecisions/Margin/Layout/MainRow/ActorScroll/ActorColumn/@PanelContainer@41/Padding/Facts/IdentityLabel` showed `ACTOR 同伴`, `CELL [3, 4]`, `STATE RECOVERY`, `ROOTED 59 TICKS`.
- Capture method: draft choices were made with Godot MCP viewport clicks. For a deterministic readable capture, `battle_session._advance_tick()` advanced the reducer one tick at a time with the session physics callback disabled after the draft. The valid recorded manual commands discarded prepared card `c01_netter_09`, then played `c01_netter_12` targeting `companion`; both used `battle_session._run_recorded_step()` and adopted its reducer result. The viewport content scale and actor-list scroll were adjusted at runtime to show the status panel.
- Evidence classification: supervised synthetic scene capture. It demonstrates the working-tree C01 status presentation and reducer effect. It is not a human playtest, world-build mapping proof, saved-battle proof, or B01 validation.

## Compact board marker

- Source revision: `e5c49a2` on `codex/jianghu-next-stage`, plus the working-tree presentation changes recorded in this section.
- Primary evidence: `rooted_compact_board_marker.png`, captured from the live Godot game viewport at tick `634` (1280×720). The compact 8×7 board shows the `缚` root marker above the companion; actor-card panels are hidden by the compact layout.
- Runtime readback: companion `root_until_tick=693`, `combat_tick=634`, 59 ticks remaining. The canvas receives the same actor deadline and computes the countdown from its current authoritative tick.
- Capture method: `rt_c01_group_decisions.tscn` was started in the connected Godot editor. The opening and periodic player drafts were confirmed through the wired draft controls. Session physics processing was disabled while `_advance_tick()` and `_run_recorded_step()` advanced the deterministic reducer. The netter discarded prepared instance `c01_netter_09`, then played `c01_netter_12` at the companion through a valid manual command envelope. Further reducer ticks applied the root effect. The image was saved with `Viewport.get_texture().get_image().save_png()`.
- Evidence classification: synthetic UI/reducer capture from the isolated C01 lab. It verifies board projection and visual placement at one runtime size; it is not normal-speed gameplay, human-playtest evidence, a world encounter, B01 mapping proof, or saved-battle proof.
