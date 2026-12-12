# C01 AC-36 companion policy trace

Date: 2026-10-06
Base revision: `6cbe697721a26b0a6212a6864bca87f01d39c59b`
Project root: `godot/`
Runtime: Godot 4.6.2, Godot MCP Pro 1.16.0
Scene: `res://labs/combat_rt_lab/demo/rt_c01_group_decisions.tscn`
Scenario: `rt.scenario.rt10_2v3`

## Capture method

The battle ran in the Godot game window. Godot MCP supplied in-game mouse clicks for draft confirmation and the visible **Issue Order** control. A runtime script selected the order, target, and retreat cell in their UI controls to make the two policy states reproducible. The reducer received the orders through the connected Party Orders signal. Screenshots were saved from `get_viewport().get_texture().get_image()` inside the running game; no desktop screenshot or external screen capture was used.

This is tool-driven runtime evidence. It is not an independent human playtest or a same-seed live pair. The same-seed paired route and pressure comparison is provided by `test_rt_c01_party_order_pressure`.

## Runtime observations

One battle was used sequentially. Focus was active first; the player then changed the companion to Withdraw after the later draft. The source test separately compares both orders from identical state, battle ID, and seed.

| Combat tick | Observation |
|---:|---|
| 14 | Canonical state stored `companion.party_order_kind=focus_target` and target `netter`. |
| 808 | Companion remained at `[3,4]`, adjacent to netter at `[4,4]`; netter HP was 30 and hero HP was 46. The focus order was active. |
| 1200 | After two periodic draft boundaries, the hero was at 4 HP and companion at 28 HP. |
| 1201 | Canonical state stored `withdraw` with destination `[0,5]`. |
| 1222 | Companion had moved to `[2,4]`; hero was downed at 0 HP and the battle ended in defeat. This demonstrates the retreat route starting, not a successful escape or survival. |

The paired test uses battle ID `rt.battle.c01_pressure_same_seed`, seed `811`, and 240 RT steps per order. It asserts distinct companion routes, positive companion damage to the focused netter, the withdraw route toward `[0,5]`, and different incoming-damage splits.

## Screenshots

- [Archived Opening board](../../ARCHIVED_GENERATED_MEDIA.md#media-311b21ab4a15d5a0) — tick-zero action view after draft.
- [Archived Focus order prepared](../../ARCHIVED_GENERATED_MEDIA.md#media-3263b6ce831c8aff) — Focus selected with `FOE netter` before submission.
- [Archived Focus observation](../../ARCHIVED_GENERATED_MEDIA.md#media-66a96bfcced6d3e6) — order and live HP at tick 808.
- [Archived Withdraw order prepared](../../ARCHIVED_GENERATED_MEDIA.md#media-50e1ad35219ff6d7) — Withdraw selected with destination X=0, Y=5.
- [Archived Withdraw outcome](../../ARCHIVED_GENERATED_MEDIA.md#media-9142be7ce85dc963) — Godot board after the companion moved one cell and the hero was defeated.

## Verification and limits

In an isolated copy of `godot/`, after its first asset/class import, Godot 4.6.2 with GUT 9.6.0 ran `test_rt_c01_party_order_pressure`: **2/2 tests passed, 23 assertions**. The source test is a deterministic simulation comparison; the viewport run adds the actual UI-to-reducer command path and rendered board result.

`python tools/check_status_freshness.py` and `git diff --check` pass. `python -m unittest tools.tests.test_check_docs` has four existing failures in gate-roster coverage for the unchanged root `README.md`, `RUN_TESTS.md`, and `CLAUDE.md`; no roster documentation changed in this C01 slice. The initial GUT launch in the isolated copy ran before its asset/class import and could not start; the import completed and the command above is the successful post-import run.

The existing [200.5-second C01 narrated walkthrough](../walkthrough_v3/README.md) has Chinese Edge TTS audio and burned-in subtitles, and shows Focus on the netter during a synthetic fight. This new policy trace does not add a narrated video and does not turn the existing capture into a Focus-versus-Withdraw player test.

AC-36 remains in progress. Human observations, a live same-seed comparison, a successful retreat, and the other C01 acceptance cases remain open. The isolated C01 lab is not a world encounter, and this result makes no balance, save, reward, or settlement claim.
