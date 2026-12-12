# B02 durable pending-entry seam map

Date: 2026-10-07
Project root: `godot/`
Inspected HEAD: `adf1e7f` (`Clarify B01 selected range mapping blockers`)

This is the planned B02 inspect-first pass. It adds no runtime integration. B02 depends on B01, whose source-to-cell/contact and full build gates remain open.

## Existing code, callers, and coverage

| Surface | Existing code and actual caller | Verified behavior / remaining gap |
|---|---|---|
| Save envelope and slot lifecycle | [`SaveManager`](../../../core/save_manager.gd) owns the version-7 envelope, canonical-state hash, temporary write and three-slot rotation. `SkeletonMain._peek_save()` loads through it; `SkeletonMain._persist()` saves the current world dictionary. | Read/write and corrupt-slot fallback are covered by `test_save_manager.gd`. The envelope stores one dictionary; it does not itself define a battle transaction or a multi-writer revision/lease. |
| World state shape | [`SkeletonGameState`](../../../labs/skeleton_lab/game_state.gd) has state schema 2 and a strict `STATE_KEYS` unknown-key gate. `SkeletonMain` checks `is_valid` after load and before adopting reducer-produced candidates. | `STATE_KEYS` has no pending-battle field. An ad hoc extra key would fail the host shape gate. `schema_version` and SaveManager's `save_version` are separate version axes. |
| World mutation and save failure | `SkeletonMain._commit_inventory()` constructs a detached reducer result, validates and saves it, then adopts it only after `SaveManager.save()` succeeds. `_persist()` itself returns `void` and reports failure with `push_error`. | `test_skeleton_main.gd` covers world host behavior. A durable RT start needs an explicit return value for save-before-mount and must not mutate live state or RNG on failure. |
| Legacy seed | Existing legacy battle paths read `SkeletonGameState.next_seed`; reducer settlement advances the legacy battle counters and next seed. | `SkeletonMain` has no RT `attempt_id` or dynamic `battle_id` allocation path. RT needs one stable identity and seed per confirmed attempt, retained on retry and replaced only for a later attempt. |
| RT checkpoint | [`RtSnapshotCodec`](../../../labs/combat_rt_lab/runtime/snapshot_codec.gd) captures state, state hash, ruleset/content/scenario and RNG pins; `rtcp1:` encodes the version-1 checkpoint. [`RtBattleSession`](../../../labs/combat_rt_lab/presentation/battle_session.gd) can receive pending context plus a checkpoint sink, restore a checkpoint, and pause if a sink write fails. | `configure_pending_entry()` has no production caller. Checkpoint logic is not connected to `SaveManager` or `SkeletonMain`; its tests exercise the codec, not host persistence. |
| Settlement receipt | `RtBattleSession.present_settlement_receipt()` copies a dictionary into presentation state. | There is no caller in `godot/`, validation, durable receipt ledger, or exactly-once world commit on this path. Presentation receipt data cannot be treated as settlement authority. |
| Production screen mount | `WorldSparringPreflightDemo` displays the mapper result as a standalone route. | No `SkeletonMain` route configures or mounts the RT session. The preflight remains a read-only gate. |

## B02 acceptance still open

- AC-11 needs failed pending validation/write to leave live state and the previous save unchanged.
- AC-12 needs duplicate confirmation to reuse one stable attempt, with a later accepted attempt receiving a new identity and no UI-only RNG use.
- AC-13 needs a pending-only start with no future result, reward, defeat, or settlement fact.
- AC-14 needs durable pending recovery if scene/content mounting fails; it must remain visible and retryable without falling back to a demo.
- AC-15 needs an explicit same-slot single-writer rule or a tested revision/lease mechanism.

The acceptance matrix still correctly marks AC-11 through AC-15 `NOT_RUN`. No fault injection, production entry, or persistence test was run during this source audit.

## Implementation boundary

After B01 is ready, keep the world and active battle under one SaveManager authority and publish the pending state successfully before mounting the RT scene. Use the existing reducer and Main save path where their contracts fit; decide the minimal accepted GameState shape and state/envelope migration axis from the existing versioned code before changing it. No current source/API authorizes a second live writer or a settlement from UI callbacks.

The working tree contains unrelated uncommitted presentation/project edits, including changes to `battle_session.gd`; this audit did not edit or stage them.
