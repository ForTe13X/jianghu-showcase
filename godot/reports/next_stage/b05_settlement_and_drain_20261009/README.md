# Detached B05 settlement candidate and terminal projectile drain — 2026-10-09

This bounded change follows foundation commit `5fac290`. It leaves the pre-existing edits to `docs/design/RT_WORLD_SPARRING_B00.md`, `godot/project.godot`, and the B01 range-review report outside the commit.

## What changed

- `WorldSparringSettlementCandidate.plan(world_state)` projects the saved, content-backed terminal checkpoint itself. It checks the source starting HP/Qi and durable cap pins, then builds a read-only reducer candidate with the owner's exact terminal HP/Qi policy, one `battles_fought` increment, unchanged legacy `next_seed`, an emptied active record, and one battle-ID receipt. It never saves or promotes that candidate; `world_settlement_allowed=false` remains explicit.
- `RtBattleSession` now advances released projectiles after the first terminal result with empty command arrays. It preserves that first result, checkpoints the drained terminal once, blocks exit and new gameplay commands while the projectile queue remains, and retains failed-save pause/retry behavior. Pending and explicit restores reject malformed projectile ledgers and records before presentation.
- Contracts and current handoffs document these boundaries. No production Qinghe content, world route, settlement writer, reward, or save format was added in this slice.

## Verification

Godot 4.6.2 / GUT 9.6.0 passed the [final full suite](gut_full.log): **3,340/3,340 tests, 119,445 assertions, 142 scripts, exit 0** (604.93 seconds). The [pending-entry focused run](gut_pending_entry_focused.log) passed 9/9 tests and 151 assertions; the [settlement candidate focused run](gut_settlement_candidate_focused.log) passed 4/4 tests and 51 assertions. The first full run was [interrupted intentionally](gut_full_aborted_restore_audit.log) after read-only review found a malformed projectile-record restore trap; it is not a test result. The final run includes the fail-closed fix.

The [Godot in-game capture report](../b05_terminal_projectile_20261009/capture_report.json) records 135 viewport frames at 1280×720. Its synthetic C01-backed terminal state advances through the actual session physics callback from tick 6 to 8: projectile and view facts 1→1→0, hero HP 77→77→0, and the first `player_win` result remains. The [Archived 38.84-second narrated, subtitled clip](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-8514e19189c72998) uses those captured frames, Edge TTS audio, and a full-decode-checked H.264/AAC render. The [visual evidence README](../../../../reports/next_stage/b05_terminal_projectile_20261009/README.md) links keyframes, source hashes, subtitles, and reproduction commands.

Repository checks: `check_rng.py`, `check_lab_boundary.py`, `check_docs.py`, `check_status_freshness.py`, and staged `git diff --check` are recorded in the final commit verification. The core handoff was updated because it still described save version 7; it now states version 9 and the reducer transition seam.

## Limits and next step

The capture's two-actor C01 variant and released projectile are synthetic. It demonstrates engine-session rendering and drain behavior, not player input, the source-authored Qinghe duel, a world save, settlement, reward, or human playtest. The planner's hashed checkpoint is internally consistent but does not authenticate its earlier command history, and its read-only candidate is not live settlement authority.

Authoritative narrow-alley portal endpoints and inner walls remain missing, so the owner-selected B01 geometry gate keeps world entry closed. The next integration step, once production content and geometry are sourced, is a trusted session mount and Main-owned compare-and-save settlement that recomputes the outcome from the latest saved checkpoint, inserts one receipt, promotes only after a successful write, and handles an identical retry from that receipt.
