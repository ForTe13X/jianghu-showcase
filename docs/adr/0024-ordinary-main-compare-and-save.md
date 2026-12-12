# ADR-0024 — Compare ordinary Main saves with the committed slot

Decision: 2026-10-09, scoped to skeleton Main's ordinary world writers after [ADR-0023](0023-rt-pending-world-hold.md).

## Context

The pending RT hold checks one Main instance before an ordinary action. A second Main can retain a valid but older world image and reach a legacy `SaveManager.save` writer after another instance commits an RT checkpoint. The slot writer lock serializes those writes but, without a state comparison, does not prevent the stale image from replacing the checkpoint. Some legacy paths also advance live state or named RNG streams before persistence, or show a battle report before its outcome is saved.

## Decision

Main remembers the last state it loaded or successfully saved. All ordinary world writers compute a candidate without promoting that state, then use `SaveManager.save_if_latest_matches` with skeleton's state migration chain and the remembered state's canonical hash. A truly absent slot uses new `SaveManager.save_if_absent` under the same lock. Cold New Game observes an existing compatible save as its intentional replacement base; a pending or unreadable occupied save is preserved. The core compare operations refuse a first readable future-version slot even when an older compatible backup exists.

Movement, scavenging and spoils use a working named `RngService` restored from the live cursor snapshot. Failed writes leave live state, cursor and transient receipts unchanged. The battle report is routed only after the battle candidate has saved. Movement and its triggered battle remain two commits; if the second fails, Main renders the already committed destination without presenting an unsaved report. A stale pending winner causes the losing Main to show the holding Menu. Main updates its remembered base after its own RT pending begin, checkpoint and terminal settlement writes so ordinary actions can resume once a verified settlement clears the active record.

## Scope and limits

This changes Main's save order, core's public first-save and future-version comparison behavior, and their contracts and tests. It keeps the current envelope, migrations, slot rotation, world rules, legacy report arithmetic and named RNG streams. `standalone/` is not synchronized. Direct callers of generic `SaveManager.save` outside ordinary Main writers remain outside this compare-and-save guarantee. A mounted player-facing RT recovery/return route and B01 world entry remain separate work; B01 still needs the approved source duel and authoritative alley portal endpoints and inner walls.
