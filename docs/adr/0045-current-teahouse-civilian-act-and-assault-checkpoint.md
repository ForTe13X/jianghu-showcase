# ADR-0045 — Current teahouse civilian ACT and assault checkpoint

Status: accepted implementation direction, 2026-10-16. Owner authorization: current-scene civilian conflict, first legal offensive start records assault, unified civil time, realtime controller combat.

## Scope

Rich-world Chen Yu can enter a realtime conflict with the actual projected A-He on the east teahouse floor. The complete public15×15 source plane supplies walls, tables and the partition gap. The existing Town remains the scene; only the two participants receive combat render overrides. Other residents and civil time pause. Concepts are references and supply no runtime pixels or geometry.

Source admission independently resolves the actual rich build and A-He's72HP, zero-Qi civilian source. A-He has one explicit zero-Qi basic self-defense card using the existing basic attack's1 damage,0 poise damage and10/3/15 phases. Starting poise40/25 and fixed20-tick walking are provisional parameters for this source. This does not accept B01's held balance values. Source speed scales the player's authored positive action phases; source skill accuracy uses the existing deterministic combat protocol.

## Accepted attack and target alert

Ruleset16/scenario18 explicitly opt into `player_offensive_start_v1`. A-He initially refuses offensive commands and NPC offensive policy. The first authorized player offensive `action_started` targeting A-He sets `retaliation_started_tick` in the same reducer batch. Movement, guard, support, speech and rejected attacks do not activate it. Normal NPC scheduling applies afterward.

`targeted_action_alert_v1` means the targeted resident is alerted by the accepted targeting and identifies the attacker, including a later miss. The named victim supplies the witness for the existing assault ledger. This is an explicit source rule, not a claim about physical sight lines or third-party witnesses. Bystanders, arrest arrival and persistent NPC injuries are subsequent work. Existing automatic-report witness consumers retain their meanings.

The session immediately submits that first step before another simulation step. Main independently rebuilds content and verifies the replay segment, derives the earliest accepted attack event, calls `ClCrimeLedger.commit`, and CAS-saves one complete reducer candidate containing both crime and checkpoint. Failure pauses input and preserves the submission. A hostility marker or UI intent alone never authorizes crime.

## Save ownership and compatibility

Save envelope15 adds active5 and receipt4; envelope14 migration is identity for genuine historical states and rejects historical claims of the new variants. Root world schema, old variants and named RNG streams are unchanged. Entry allocates one seed from the existing `battle` stream and saves it before mounting.

Active5 keeps an immutable source-origin revision and an updated owned revision. Only wanted and the affected Town tile are inverted to reconstruct the origin. Recovery independently reproduces the saved assault proof and law deltas and rejects other changes. The existing world revision hash still excludes only the three RT bookkeeping fields. A successful-save/failed-ack retry matches the complete segment and checkpoint identity.

Settlement uses the actual saved drained terminal, exact player HP/Qi within caps and existing collapse-bruising arithmetic. It grants no loot, changes no legacy record/seed/time, counts a battle once only after accepted offense, and stores receipt4 before clearing the attempt. NPC recovery is battle-local and nonlethal. Withdrawal is available before accepted offense; afterward the actual source door authorizes the existing90-tick escape commitment or combat reaches a terminal result. No generic post-offense cancellation or surrender is introduced.

The player returns to the saved terminal cell after an ordinary terminal, or to the reciprocal door's source-defined street destination after escape. Only withdrawal restores the initial pose. Receipt4 records this derived return bookmark before Main applies local navigation. Active5 continues to pin the original tea bookmark for pending recovery.

## Qualification

Source/kernel/save/transaction tests, affected integration and full regression are required before promotion. Native Godot capture must distinguish scripted input, save/replay evidence, sampled visual review and human/controller acceptance. Current results belong in `godot/game/STATUS.md`; this record makes no test or visual acceptance claim.
