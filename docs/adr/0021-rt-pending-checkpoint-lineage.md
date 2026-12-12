# ADR-0021 — Main owns realtime pending checkpoint lineage

Decision: engineering compatibility decision on 2026-10-09 under the owner-approved realtime direction in [ADR-0020](0020-realtime-default-and-legacy-boundary.md). Runtime evidence is tracked in [game/STATUS.md](../../godot/game/STATUS.md); this record does not approve world entry or settlement.

## Context

A checkpoint can carry valid content pins and a correct hash while containing a state that no RT reducer step produced. The earlier B02 seam accepted caller-provided opening checkpoint bytes and later accepted any pinned, nondecreasing self-hashed checkpoint. That evidence cannot authorize a world result. A paused pending session could also explicitly restore a different checkpoint and reset its own replay base; that route has been closed.

## Decision

Main constructs each new pending opening through the public RT factory from loaded content and the frozen dynamic scenario. It checks the current world player's HP, Qi and caps against the scenario before saving. The pending session sends each checkpoint together with the reducer transcript since its last successful write. Main obtains the replay base only from its own active record, content-restores it, independently recomputes the command segment, compares the submitted checkpoint to the resulting full state, then compare-and-saves the checkpoint sequence before promoting its in-memory world image. A failed write leaves the previous base authoritative, so the same segment can be retried.

Save envelope v10 keeps root GameState schema 4. Active-battle schema 3 marks attempts created by this Main-owned factory/replay path. Historical schema-2 pending records remain valid and loadable; they cannot be mounted through the cold pending context or submitted to the new checkpoint sink because their earlier command history cannot be proven. The v9→v10 state migration preserves those records, world fields and RNG cursors exactly, and rejects a v9 record that already claims schema 3. A valid shape or hash alone does not grant provenance.

This is an internal durable seam. The B01 start signal stays disabled while authoritative narrow-alley portal endpoints, inner walls and production content are unresolved. Main does not yet bind a live mounted session or perform a world settlement. A future live route must reassemble the actual world duel and compare the approved setup, freeze ordinary world actions during pending recovery, and bind checkpoint callbacks to that session before using a terminal result.

## Supersession and consumers

This supersedes the B02 caller-supplied opening and one-argument checkpoint-sink contract. It changes the RT session sink callback, the game-layer pending bridge, Main's commit/checkpoint/cold-context methods, the active-record schema validator, SaveManager's current envelope version, migration chain and locked no-write comparison, and their relevant tests and contracts. Existing saves, legacy automatic battle/report consumers, named RNG streams, and `standalone/` retain their existing behavior.

## Failure and rollback

On invalid content, setup, transcript, checkpoint, frozen world revision or stale disk state, Main does not promote a candidate. An identical already-saved checkpoint is an idempotent no-write only when a locked read still matches Main's committed image. If this seam is reverted, schema-2 historical records remain readable; schema-3 records require a reader that understands the new marker and must not be silently reclassified as schema 2.
