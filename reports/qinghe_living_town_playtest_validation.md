# QINGHE-LIVING-TOWN-PLAYTEST-1A validation

- Baseline: `f493a409b23316a84df266e5434b9699fd0d5d13` / tree `e5b084dfce9be4a15d709e87a8e55f4116c3278f`.
- ADR: `docs/adr/0013-qinghe-living-town-playtest.md`.
- Delivery state: candidate verified before commit; coordinator owns the final commit/transport receipt.

## Scope

One bounded hand-authored Qinghe Town projection with transient player coordinates. Existing GameState,
Reducer, named RNG streams, loot ledger, SaveManager and one Main-resolved BattleReport remain authoritative.
Three registered player-safe runtime NPC projection IDs (`npc.qinghe.a_he`, `npc.qinghe.lu_qing`,
`npc.qinghe.lin_wan`) are used; no new save fields, tags, formulas, LocalMapSpec, procedural map or second map.

## Verification ledger

Fresh focused receipts: `test_qinghe_town_screen` 7/7, 77 assertions, and `test_skeleton_main` 150/150,
1,058 assertions, exit 0. `test_loop_sim` is 166/166, 1,220 assertions, exit 0 after the inherited
`rival_requested` ledger alignment. Changed-file `check_gd`, `check_rng`, `check_lab_boundary`, `check_docs`,
`check_status_freshness --threshold 0`, and `git diff --check` are green. Full GUT was run fresh at
`%USERPROFILE%\AppData\Local\Temp\qinghe_same_screen_full_gut_a5f207_wip.log`: 78 scripts, 2,604/2,604 tests,
31,033 assertions, exit 0. Asset handoff hashes and manifest are preserved under
`godot/labs/skeleton_lab/assets/qinghe_town/`; rejected `chen_yu_sheet_source.png` is not referenced by runtime.
Generator verification completed with `OK: generated and verified 8 assets`; manifest JSON, Markdown and actual
SHA-256 values agree, including `composite_preview.png` `52808ad1bf22530aa6aa8792d9fc0b6651fa3d347e13c6591e04785490faaf58`.
Static battle-board P0 inspection: actor areas/sprites PASS by `battle_screen.tscn` Arena/PlayerCol/EnemyCol
and `_build_cards`; HP/status PASS by card/status rendering; beat/order and damage/remaining HP PASS by `_beats`,
`_animate_beat`, `_set_hp`; impact/hit/down feedback PASS by `_hit_feedback`/`_mark_down`; result/next action PASS
by result beat/banner and existing back flow; pause/continue/back controls PASS by `Pause`/`Back` nodes and focused
test assertions. Native visual observation is NOT_OBSERVED: the existing headless shot path cannot render Town or
produce a framebuffer here. Attempt log `%USERPROFILE%\AppData\Local\Temp\qinghe_town_shot_attempt.log` records
null framebuffer texture/save_png errors; no screenshot was retained. Therefore the visual verdict is
`VISUAL_BLOCKED`, and Human Acceptance and polished narrated presentation remain `NOT_RUN`.

The automated production-input-path test proves talk at the public NPC, scavenge at the market, and explicit
rival confirmation in that order. Market and rival signals are single-commit and no rival signal occurs merely
on arrival. This is headless test evidence only; the separate native visual attempt remains `VISUAL_BLOCKED`.
The anonymous rival projection is `npc.qinghe.rival` / `校场对手` with a separate deterministic
`rival_sheet.png`; it is not Lu Qing. Lu Qing, 阿禾 and 林晚 remain separate public-safe talk
projections. The deterministic input trace covers movement animation, top-building/water/lower-structure
collision, and ordinary routes to talk, market and rival zones. Talk is projection-only and emits neither
scavenge nor rival/navigation signals.

The proposed asset whitelist includes the normalized background, Chen/A-He/Lu Qing/Lin Wan/rival sheets,
props atlas, imports, manifest, preview and generator. It excludes `chen_yu_sheet_source.png` and its
`.import`; `qinghe_town_background_source.png` is retained only because the generator explicitly reads it.

## Known limits

Town coordinates reset after cold reload by design; persistent HP, inventory, record and RNG consequences must
match. BattleScreen is playback only. Scan runtime logs for `signal 11`, `FATAL`, and `out of bounds`.

The `godot/tests/unit/test_qinghe_town_screen.gd.uid` file was already tracked in the baseline and is not a
new candidate path. The unrelated import residue `godot/tests/unit/test_sim_runner_fail_closed.gd.uid` is
explicitly excluded from the commit; it is not evidence or product scope.

The Town-focused run reports 75 GUT orphans (MenuScreen 28, QingheTown 6, BattleScreen 36). This is the same
global lifecycle warning seen in the prior full receipt and is therefore inherited harness noise, not a new
Town-only leak; it is nonblocking while the test remains green.
