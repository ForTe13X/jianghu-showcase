# RT world-sparring persistence and terminal foundation — 2026-10-09

This bounded change was developed from `a386436` in the shared Jianghu worktree. Pre-existing edits to `docs/design/RT_WORLD_SPARRING_B00.md`, `godot/project.godot`, and the B01 range-review report were not included.

## Implemented

- GameState schema 4 and save envelope v9 persist `player.current_qi` separately from the `stats.inner` cap. The v8 migration derives current Qi from saved inner; for a pending battle it checks the old frozen-world hash before rebasing that hash to the migrated world. It preserves the checkpoint, setup, attempt identity, receipts, and RNG cursors.
- The detached B01 mapper uses current Qi for actor `qi` and effective inner for `qi_max`. Its candidate factory checks the pinned ruleset policies, fixed source-speed reference 14, required effects, 30-tick source-turn cadence, and both actors' Qi regeneration. These guards do not authorize production world entry.
- Main can reconstruct the public RT session entry context from a cold-loaded pending record without mounting a scene or changing a save. The core reducer can build one candidate with scalar deltas, a conditional active-record replacement, and a conditional receipt insertion.
- `WorldSparringOutcome.project` restores a content-backed terminal checkpoint, checks the exact two-actor setup and loaded ruleset, waits for released projectiles to drain, and yields a read-only candidate outcome and hash. It preserves the RT kernel's first terminal result when a late projectile downs the winner. The result carries `candidate_only=true` and `world_settlement_allowed=false`.

## Verification

Godot 4.6.2 / GUT 9.6.0 ran in this worktree. The [final full-suite log](gut_full_final.log) records **3,333/3,333 tests, 119,313 assertions, exit 0**. Focused runs passed: reducer 34/34 (121 assertions), mapper 30/30 (1,034), GameState 154/154 (12,268), SaveManager 57/57 (278), skeleton Main 205/205 (1,963), terminal projector 7/7 (67), and the corrected resident-violence suite 26/26 (920). The [resident-violence log](gut_qinghe_resident_violence.log) records the latter rerun. Expected error output in logs comes from refusal tests.

The [first full run](gut_full_initial_failed.log) passed 3,331/3,333 tests. Its two failures shared one legacy test fixture that set `stats.inner=0` while leaving the new `current_qi=60`. The fixture now sets both to zero, preserving the intended legacy no-Qi battle, and the final full run passed. Repository scans passed: `check_rng.py` (298 files, zero violations), `check_lab_boundary.py` (157 files, zero violations), `check_docs.py` (six documents, zero discrepancies), and `check_status_freshness.py` (six labs, zero stale). Changed scripts also passed direct Godot parse checks before the full regression.

## Limits and next step

The outcome test uses a synthetic two-actor C01-backed setup. Its late-projectile case steps the actual RT reducer from a synthetic released projectile; it does not prove a production Qinghe fight or authenticate the earlier command history. A checkpoint's hash proves internal consistency, not reducer provenance. No live world settlement, reward, scene mount, cold RT session restore, ordinary-input playtest, or new viewport recording ran in this storage/rules slice. Existing narrated in-game walkthrough evidence belongs to earlier B01 changes.

Authoritative alley portal endpoints and inner walls remain missing, so B01 production content and world entry stay blocked by the owner's selected geometry gate. The owner selected exact drained terminal HP/Qi for a later detached settlement candidate and one `battles_fought` increment with legacy `next_seed` unchanged; this change records those decisions but does not commit a world outcome. The next integration step is a read-only settlement plan, followed by production-content/session wiring and a single compare-and-save world/receipt transaction when the geometry gate can be met.
