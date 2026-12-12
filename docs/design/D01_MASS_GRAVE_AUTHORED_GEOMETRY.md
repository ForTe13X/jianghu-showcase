# D01 Mass Grave authored RT geometry

Owner decision, 2026-10-11: use the center-throat version of the 3×6 D01
combat core. This resolves the cell geometry question for the detached D01
candidate. It does not open a D01 world route or approve final battle-scene
scale, art, group balance or settlement.

## Source and cell binding

The world trigger `enc.qinghe.grave_robbers` still assembles the existing
schema-1 `topology.arena.standoff`. It has two 3×3 zones, one contact edge,
three source units and interior starts. The separate schema-2
`topology.arena.standoff_rt_v2` is RT-only. Its player zone begins at global
`[0,0]` and its enemy zone at `[0,3]`. The sole portal joins player local
`[1,2]` to enemy local `[1,0]`. Blocked grave markers occupy player local
`[0,2]` and `[2,2]`; there is no additional cost or cover modifier.

```text
        x=0 1 2
  y=0        . P .     player deployment: [1,0]
  y=1        . p .     source player: [1,1]
  y=2        # . #     center portal at [1,2]
                     ↕
  y=3        . . .     center portal at [1,3]
  y=4        A . B     source robbers: [0,4], [2,4]
  y=5        e . e     enemy deployment: [0,5], [2,5]
```

Both bands declare minimum opponent distance four. The source actors retain
their interior legacy starts and are projected by the D01 adapter. Binding
the unchanged source encounter directly to the v2 legacy assembler would
reject those wave-zero starts against the outer deployment bands. The schema-1
encounter and legacy automatic battle therefore remain untouched.

`D01MassGraveGeometryProjection.project` checks the exact source zone graph,
source actor IDs/sides/local starts, authored zone origins, center portal,
blocked markers and bands. It returns global actor cells, RT terrain
`["...", "...", "#.#", "...", "...", "..."]`, empty cost/cover metadata,
source arena/setup hashes, the authored arena hash and a projection hash.
Readiness and detached candidate construction refuse drift rather than
silently falling back to the old open trial board. The candidate remains
`candidate_only=true` and `world_entry_allowed=false`.

## Current gameplay implication

The only cross-zone movement path passes through global `[1,2]` and `[1,3]`.
The two grave cells also stop released projectiles. RT action-start legality
checks cardinal range; a Liuye shot aligned from `[0,1]` toward robber A can
begin within its range and then expire on the blocked `[0,2]` marker without
contact or damage. This is deterministic kernel behavior and an explicit
detached playtest case, not a claim that legacy targeting has the same result.

## Remaining work

D01 group target/deck/timing/poise decisions, an interaction and balance
playtest, farm loot/time/cooldown settlement and live Start/Resume authority
are still separate gates. The owner also requested a wider playable battle
map and richer visible environment inspired by Tactics Ogre Reborn. That
prototype must preserve this exact 3×6 core as its baseline and label any
wider grid as a new candidate until reviewed.
