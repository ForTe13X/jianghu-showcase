# ADR-0028: Make C02's authored exit a second training outcome

Status: Accepted, 2026-10-10. Scope: the optional detached C02 group trial under [ADR-0026](0026-optional-group-training-route.md).

## Context

The promoted 8×7 C02 board draws an exit at `[7,0]`, while its `defeat` objective ends only when one side falls. The next-stage group-training plan calls for a formal retreat route. An exit marker that cannot produce an outcome gives the player a false tactical choice.

## Decision

The promoted C02 scenario uses schema v11 and the explicit `defeat_or_escape` objective. This supersedes that bundle's v10 defeat-only objective. Enemy elimination continues through hit resolution; on a tick where the last enemy falls, it wins before exit progress. Otherwise the existing escape hold applies: each living player-side actor must reach the authored exit and hold for 90 uninterrupted ticks. An escaped actor frees the cell for the next party member. The hero's defeat still ends the battle, while a previously escaped hero counts as living if an ally later falls. The board labels the exit only when the objective permits escape.

Schemas v1–v10 retain their accepted objectives and serialized forms; version 10 cannot silently gain the mixed meaning. The C02 bundle's changed content hash rejects checkpoints pinned to its old defeat-only bytes. The original C01/C02 bundle, other defeat and escape scenarios, RNG streams, world saves, rewards and B01 pending settlement keep their existing authorities. The C02 Cards panel may show the live board beside prepared cards, and its local target selection still reaches the reducer only when a later action is submitted.

## Checks and limits

Tests cover versioned parsing, old defeat equivalence, same-tick outcome precedence, interrupted holds, sequential living-party escape, checkpoint replay, and a normal-NPC seed-1713 route from the promoted start. Native scripted input and gameplay capture are separate evidence. This decision does not establish human balance acceptance or authorize B01 world entry without its held source geometry and production setup.
