# ADR-0026 — Offer the C02 group encounter as optional training

Decision: 2026-10-09, scoped to the detached realtime launcher route under [ADR-0020](0020-realtime-default-and-legacy-boundary.md).

## Context

The C01/C02 2v3 has a factory-loaded scene, group rules and scripted completion evidence, but players cannot reach it from the game launcher. The launcher exposes only the primary Causeway duel and legacy world. B01 world sparring still lacks authoritative narrow-alley cell portals and inner walls, so this scene cannot stand in for a world encounter or its save and reward path.

## Decision

Keep Causeway as the focused default entry and the legacy world route unchanged. Add a separately labeled 2v3 group training button to the launcher. Its allowlisted destination is a small wrapper of `rt_c02_initial_auto.tscn`; the wrapper sets the session's standalone Exit destination back to the launcher. The C02 scenario starts with the same stable hero identity under auto control, an independent companion, and three enemy roles. It may use the owner-approved C01 Qinghe arena art only when its 8×7 terrain exactly matches the C01 terrain; the board renderer retains the terrain guard.

This route does not allocate a world attempt, open a pending battle, write a world save, grant rewards, or settle a world result. The launcher says this before the player enters. The C02 scene remains a training encounter and does not relax B01's held geometry or production-content gates.

## Verification and limits

Static checks pin the declared route, wrapper inheritance, and no world writer in the launcher or wrapper. Engine smoke covers modal blocking, focused Causeway default, group button mount, C02 hero identity and initial mode, matching arena terrain, and Exit return. In-game 640×360 and 1280×720 capture plus ordinary-input review are separate evidence; a scripted or MCP input route does not by itself establish human timing or balance. No persistence or reward claim follows from this detached route.
