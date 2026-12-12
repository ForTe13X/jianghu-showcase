# Qinghe Battle Board Demo Validation

## Scope

This receipt covers only the BattleReport playback projection on the Qinghe rival
route. The board consumes the exact report supplied by `SkeletonMain`; it does not
resolve, re-simulate, mutate canonical state, or introduce RNG. Town, combat rules,
balance, narrated presentation, and human acceptance are out of scope.

## Implemented projection

- Compact vertical roster rails expose report-backed display identity, side, portrait,
  numeric current/max HP, and localized 待机/受创/倒地 state.
- A central battlefield is the primary surface: actors use a deterministic formation
  projection derived from report side/order/cell facts, while the focus bar shows the
  sourced turn and actor-to-target action cue. Hit pulses, damage floats, target flash,
  and terminal result remain driven by replay beats only; no movement is simulated.
- The detailed log is a secondary lower strip, leaving the arena and actor topology
  readable at native 640x360.
- Pause/continue and return remain keyboard/mouse focusable at native 640x360.

## Evidence ledger

Exact baseline under test is `6cfa9c793e70f04f9b898b2342ce4d0516ba1453`
(tree `bf0f06403cbf7e7ffe49301a9269c0b88bc1d11b`); this uncommitted worktree must
not invent a final commit SHA. Focused presentation: 9/9 tests, 295 assertions;
battle-log localization: 35/35 tests, 854 assertions; focused battle-view: 20/20,
72 assertions; focused defeat feedback: 12/12, 514 assertions. Fresh full GUT:
78 scripts, 2,608/2,608 tests, 31,295 assertions, exit 0; raw log:
`%USERPROFILE%\AppData\Local\Temp\qinghe_battle_board_demo_full_gut_hierarchy4_final.log`.
`check_gd`, `check_rng`, `check_lab_boundary`, `check_docs`,
`check_status_freshness --threshold 0`, and `git diff --check` are green. The
coordinator synchronized both protected README aggregate-report counters at 116
without changing the first-screen demo media. A continuous Qinghe route capture has not been
rerun in this battle-only batch; the existing framebuffer shot path did produce
engineering frames on this exact WIP:

- `%USERPROFILE%\AppData\Local\Temp\qinghe_battle_board_demo_hierarchy4\duel_rival_beat_4_final.png`
  SHA256 `E494E434D0D44D39D8696E65F1B04A3D3BA049008F87B3E517946ED0D52634A6`
- `%USERPROFILE%\AppData\Local\Temp\qinghe_battle_board_demo_hierarchy4\bamboo_ambush_beat_4_final.png`
  SHA256 `110CB2F1217E2DA9B0C037C26400C30CA0AF2EF07BCA2E8B113451CCD9719D83`
- `%USERPROFILE%\AppData\Local\Temp\qinghe_battle_board_demo_hierarchy4\duel_rival_beat_9999_final.png`
  SHA256 `54B4E4B24F4CF7499A5AD78F36FF99A45AF7637D288A875EC4F6F0D007998518`
- `%USERPROFILE%\AppData\Local\Temp\qinghe_battle_board_demo_hierarchy4\encircle_1v6_beat_4_final2.png`
  SHA256 `8465AE7543746D1A078060117070EBE7850ED84C29C9960B2E780652EBAD78D9`

All are 1280x720 framebuffer outputs of the native 640x360 project surface. The
Qinghe frame uses the admitted rival sheet; the multi-actor frame uses a static
formation projection and neutral fallback only for unadmitted identities. They show
compact horizontal multi-actor side rails, central actor markers, numeric HP, turn/action focus, impact/down
state and terminal result. They are engineering screenshots, not the
continuous QINGHE route or polished presentation package. Human acceptance and
polished narrated presentation remain NOT_RUN.
Compared with the supplied composition reference, the information hierarchy now
prioritizes the central arena and symmetric roster rails; the lower log is secondary.
The remaining gap is art polish (simplified engineering sprites/props), not a claim of
copied reference art or final presentation quality.

## P0 visual check

| Cue | Result | Receipt |
|---|---|---|
| Distinct actor areas and visual subjects | PASS | `duel_rival_beat_4_final.png` (player sprite + admitted rival sheet) |
| Central arena / multi-actor formation bounds | PASS | `bamboo_ambush_beat_4_final.png`, `encircle_1v6_beat_4_final2.png`; deterministic side/order projection inside Field |
| HP/status readability | PASS | `duel_rival_beat_4_final.png`, `bamboo_ambush_beat_4_final.png`; compact fixed-slot rails |
| Neutral fallback geometry | PASS | `bamboo_ambush_beat_4_final.png`; code-native head/body/sash/blade silhouette |
| Action order and target | PASS | `duel_rival_beat_4_final.png`; one turn line plus sourced action cue |
| Impact/down and remaining HP | PASS | `duel_rival_beat_9999_final.png`; damage ledger, zero 气血, 倒地 state |
| Terminal result and return affordance | PASS | `duel_rival_beat_9999_final.png`; sourced result banner and 返回 |
| Full composed native bounds (header/rails/arena/log/result/controls) | PASS | focused 9/9 bounds regression; duel/1v3/1v6 active and duel terminal hierarchy4 frames |
| Pause/continue keyboard/mouse focus | PASS (static/tested) | focused presentation GUT and scene focus_mode |
| Continuous Town-to-battle playtest | NOT_OBSERVED | outside this shot-only engineering receipt |

## Limitations

If a report omits an event fact, the board omits that cue rather than inventing it.
The battle board is a truthful playback projection, not a combat-resolution or
balance-approval surface.
