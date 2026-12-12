# ADR-0044 — positive source action phases

Date: 2026-10-16. Status: implemented and locally qualified; production integration remains separate.

## Why

The actual Qingzhu/Xingxi/Tongxing build has speed17 and authored Huqi5/1/18. Retained source rounding gives zero active ticks, as does retained Hantan16/1/17 at that speed. Build variety needs an explicit compatible policy; source speed, selected cards and historical battle meanings remain authoritative.

## Decision

Ruleset schema15 admits `source_ratio_cumulative_positive_v2`. Earlier schemas and `source_ratio_v1` retain their admission, serialization, Burst behavior and rounding. Existing D01v1/v2 and B01 content remain byte-exact; B01's manual timing/poise hold continues.

For authored W>=1, A>=1, R>=0, positive reference q and speed s, define integer C(x)=ceil(x*q/s):

```text
end_w = max(1, C(W))
end_a = max(end_w + 1, C(W + A))
end_r = max(end_a + (1 if R > 0 else 0), C(W + A + R))
phases = end_w, end_a - end_w, end_r - end_a
```

Inputs and total endpoint are bounded by1,000,000; oversize output refuses. Positive phases retain at least one tick and zero recovery remains zero. These earliest legal cumulative endpoints may borrow from recovery or extend the total. At reference speed authored phases are exact. Release/completion endpoints are nonincreasing as speed rises, with possible plateaus.

Only the new policy caps transient Burst startup at `min(authored startup, existing Burst result)`, then applies speed once. The old six-tick Burst floor cannot slow an authored five-tick startup. Existing proportional counter mapping precedes source scaling; windows stay half-open inside windup. Started phases never retime. Movement, projectile travel, cooldown windows, control durations, hit retries and RNG streams retain their existing semantics.

## Interfaces and provenance

- `RtActionRules.preview_action_phases` gains an optional policy argument; five arguments retain v1. Basic, attack and support starts dispatch from the loaded ruleset, requiring schema15 for the new policy. Scenario speed checks cover initial and reinforcement units.
- `JianghuBuildResolver.resolve` and GameState profile Save/Apply accept optional owner-provided `timing_context={policy,reference_speed}`. Omission preserves the old v1/reference14 output/hash. Every explicit closed context is copied into the projection/hash, including explicit v1. UI selection cannot choose context or supply resolved timings.
- D01v3 loads and verifies its base first, derives context from the typed ruleset, retains authored skill phases and uses the shared preview query. Runtime scales once. Materialized hashes cover typed definitions and the new raw base hash. The earlier E-only V3 draft was never activated; first-live ruleset version remains1 with the new policy/schema.
- Codec restoration binds embedded rules, skills and decks to loaded new-policy content even with support/reaction/source-attack disabled. New timing injected under an old source refuses. Existing stored phase/window fields and replay/checkpoint shapes remain; host exact replay verifies history.

## Scope and checks

This slice implements independently reconstructed source-backed build routes. World registry, Main workspace, ordinary acquisition/Continue and rich reward settlement remain subsequent work. Canonical writes remain reducer-owned; no RNG stream or save envelope changes.

Executed checks cover old v1 refusals/traces and sealed hashes, phase bounds/monotonic endpoints, Burst/counters, real source Save/Apply/openings/effects for both builds, policy-only content forgery and cold checkpoint/replay. Exact grouped whole-suite regression covers4,094unique cases/233suites; the failed focus containers remain retained and excluded as documented. Current executed results and limits belong in `godot/game/STATUS.md`. This qualification does not activate the world route or accept controller feel/balance.
