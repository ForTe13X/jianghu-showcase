# C01 — experimental 2v3 group decisions

Status: **scenario implemented; C01 acceptance remains in progress**. This is an isolated combat-lab scenario, not a world encounter or a source of world rewards.

## Scenario slice

- The 8×7 board has three pillars and one declared exit cell. Stable actor IDs identify the hero, companion, blade, archer, and netter.
- The companion enters as an assist-controlled party member. Existing party orders are available in the battle UI.
- The archer uses a deck weighted toward line projectiles. The netter has a content-defined `root` effect on its net projectile.
- A net projectile roots only its hit target, for at most 60 ticks. The projectile retains its effect after its owner is interrupted. A rooted unit's move command is denied by the battle step and the actor card labels the remaining rooted time.
- The RT skill schema accepts one bounded `root` or `stun` effect when that effect is enabled by its ruleset. Effects may carry a basis-point chance; intermediate chances consume a per-actor RNG stream that is separate from deck shuffles and pinned in checkpoints. Other non-empty effects still fail closed. Both controls use existing protection and duration-budget rules, while only hard control interrupts an action.

## Verification

On Godot 4.6.2:

- `test_rt_c01_scenario`: 1/1 tests, 17 assertions.
- `test_rt_c01_net_effect`: 1/1 tests, 15 assertions. It loads the scenario, starts the net action, emits and advances the projectile, interrupts the shooter, roots the contact target, and confirms that target cannot move.
- `test_rt_c01_stun_effect`: 4/4 tests, 46 assertions. It verifies target-local interruption and expiry, projectile persistence after shooter interruption, ruleset opt-in, and deterministic intermediate chance rolls on an actor stream independent of deck shuffles. Checkpoint restore preserves the effect cursor, while deck-only legacy checkpoint pins keep their original protocol.
- `test_rt_c01_party_order_pressure`: 2/2 tests, 23 assertions. Through the real `RtBattleStep`, the companion's uncommanded first policy selects the nearest netter, while a focus order selects the blade. A second same-battle-ID/same-seed pair compares focus-netter with withdraw-to-`[0,5]`; the companion routes diverge, the focus run lands damage on the netter, and the incoming damage split between hero and companion differs.
- `c01_order_contrast_live_order_applied.png`: Godot in-game screenshot after ordinary mouse input set the companion order to `focus_target` on `netter`. The live state readback confirmed those fields at combat tick 556; the captured HUD shows the hero at 72/120 HP. `Engine.time_scale` was set to 0.05 for this command-path capture, so it does not establish normal-speed combat balance.
- `test_world_sparring_mapper`: 4/4 tests, 45 assertions. The mapper still blocks the starting world build because required world-to-RT mappings are unsupported.

These focused tests establish rule paths, a loadable scenario, and partial evidence for AC-34–AC-38. The live capture confirms that a player-facing Focus-on-netter command reaches canonical battle state. The same-seed route/pressure consequence remains scripted comparison evidence, not an ordinary-input comparison walkthrough. The scenario is not accepted as a balanced normal-speed playthrough; independent human observation and combat balance review remain open. Keep it explicitly experimental.

## AC-36 runtime policy-order trace — 2026-10-06

The [capture manifest](../../reports/next_stage/c01_ac36_policy_contrast_2026-10-06/capture_manifest.md) records a fresh Godot viewport run of the existing 2v3 scene. Godot MCP input opened the Party Orders panel and clicked the rendered Issue Order button; runtime UI controls were set by script for repeatable Focus-on-netter and Withdraw-to-`[0,5]` states. Readback confirms Focus at tick 14 and Withdraw at tick 1201. At tick 808 the companion was adjacent to the netter, the netter had 30 HP, and the hero had 46 HP. After Withdraw, the companion moved from `[3,4]` to `[2,4]`; the already-critical hero reached 0 HP and the battle ended in defeat at tick 1222.

This is a sequential single-run runtime trace. The same-seed paired test remains the comparison evidence for distinct routes and incoming-damage distribution. The run used Godot-controlled setup rather than ordinary human input, and the outcome does not demonstrate a successful retreat. AC-36 and independent player observations remain open.

## AC-34 catalog needle and target-local interruption — 2026-10-07

The dedicated [capture scene](../../godot/labs/combat_rt_lab/demo/rt_c01_ac34_target_local.tscn) now loads an authored C01 route with the real `rt.skill.c01_fly_needle` card and explicit actor decks. In this seeded route the player selects the needle, targets the netter, and sends it through the battle session. The projectile is present in the in-game trace before impact; the netter records hard-control ticks 604–609. At tick 610 the netter remains in its hard-control phase while the blade's original action ID `act_blade_598_rt09_blade_598` is active and unchanged. The projectile has been consumed. The focused regression also confirms that the blade's own strike resolves and that its action remains active with the same ID when the needle reaches the netter.

The [Godot capture manifest](../../godot/reports/next_stage/c01/c01_ac34_capture_manifest_20261007.json) pins the opening draft, projectile-flight screenshot and impact-overlap screenshot. The [focused GUT report](../../godot/reports/next_stage/c01/c01_ac34_gut_20261007.json) records 7 tests and 101 passing assertions, with no failures or pending checks. The existing [Archived 200.5-second C01 walkthrough](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-7a27ffa651eee476) includes synchronized burned-in captions, a separate SRT, and 192.79 seconds of Chinese Edge TTS narration; it documents the broader C01 prototype rather than this exact capture route.

**PASS:** The two changed C01 test files and the capture probe compile in Godot MCP Pro 4.6.2. The focused GUT run passes 7/7 tests and 101/101 assertions. The 1280×720 screenshots were captured from the running Godot viewport and visually inspected; the impact screenshot shows the selected netter, with the canonical readback confirming the exact overlap tick and continuing blade action.

**NOT RUN:** Full GUT, physical keyboard/controller input for this route, an independent human playtest, combat balance review, and world battle entry/save/settlement/reward behavior.

**LIMITS:** Draft choices and the card command were set through Godot MCP in-game script calls; this is synthetic route evidence, not ordinary-input usability or human acceptance. The scene remains isolated C01 lab content, and the wider AC-34–AC-38 acceptance work remains open.

**Next:** Continue the remaining C01 acceptance cases and seek ordinary-input/human observations for the encounter. Keep the B01 world-entry route blocked until authoritative cell portals and interior wall geometry are supplied and reviewed.

## AC-37 and AC-38 Godot playback — 2026-10-08

The [capture report](../../godot/reports/next_stage/c01/ac37_38_playback_20261008/capture_report.json) records 18 fresh 1280×720 images from the running C01 presentation scene at `HEAD=0580ebef0134c6bc09ae2829b695ea1177de4799`. AC-37 runs same-tick exit claims, occupied-cell feedback, escape cleanup, retry, and one-cell corridor follow through `RtBattleStep`. AC-38 shows simultaneous stun/root application and the tick-14 follow-up, where protection rejects renewed controls while HP damage and poise break still apply.

The [Archived two-minute walkthrough](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-d40d0f985e83f2a7) uses those Godot viewport frames with English Edge TTS narration, burned-in captions, and a matching [SRT transcript](../../reports/next_stage/c01/ac37_38_walkthrough_20261008/subtitles_en.srt). The fresh isolated C01 GUT run at the same revision passed 11/11 tests and 666/666 assertions across AC-34 through AC-38.

**PASS:** Godot MCP compiled the capture runner; the in-game capture completed without editor errors. AC-37 recorded no duplicate occupancy or ghost reservation, detected the occupied-cell diagnostic, cleared the exit after escape, and allowed retry. AC-38 retained 12 stun ticks and 60 root ticks, then rejected hard control as `protected` and root as `already_rooted`, while HP fell from 114 to 111 and poise reached zero. The video contains 3,677 H.264 frames at 1280×720 and 30 fps, with AAC audio and matching 122.544-second duration.

**LIMITS:** The GUT run was a focused run in an isolated project snapshot, not full GUT. The playback uses deterministic scripted commands and kernel calls; it does not establish ordinary-input usability, independent human observation, or balance. C01 remains experimental. B01 source geometry, world battle entry, and B02 stay blocked.

**Next:** Continue C01 player-facing acceptance and independent review. Preserve the B01 source-geometry hold and keep B02 closed.
