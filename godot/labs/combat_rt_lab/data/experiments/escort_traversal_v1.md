# Detached indoor M3 traversal content

Independent bundle: `escort_traversal_v1/` contains exactly four JSON documents. The launcher and previous room/M1/M2 bundles retain their current entries.

See [ADR-0032](../../../../../docs/adr/0032-opt-in-authored-lightness-traversal.md) for the opt-in compatibility and action meaning, and [the whole-screen reference](E:/Jianghu/design_review/indoor_traversal_20261013/README.md) for visual direction. Concept pixels are not runtime assets.

## Authored route

- Existing 14×10 hall and H1 side gallery, ordinary stairs at y2–3 and y6–7.
- One nonstanding drain at `[9,5]`, with no wall solid in that cell; flanking walls remain real.
- One directed `escort_drain_east_v1` link `[8,5]→[11,5]`, H0→H1, capability `zhuifeng`, arc192 and roof768.
- 追风纵: Qi8, fixed startup/flight/recovery 12/18/12. Two copies alongside two each of 寒潭掌、柳叶飞刀、破风刀; eight total, existing five-offer/three-prepared behavior.

## Scenarios

| Suffix after `rt.scenario.escort_traversal_` | Purpose |
| --- | --- |
| `trial_v1` | Manual player, ordinary melee enemy and gallery crossbow enemy; candidate encounter |
| `measure_walk_v1` | Stationary manual opponent, ordinary walk rate10000 |
| `measure_fast_v1` | Same fixture, only hero walk rate15000 |
| `measure_lightness_v1` | Same fixture/rate10000, committed head-card jump |

Measurement hero begins `[8,5]`; the manual gallery opponent begins `[12,5]`, leaving `[11,5]` empty. Both measurement actors have zero source-turn Qi regeneration so the committed fee remains visible. These are controlled fixtures, not substitutions for world characters. All three carry the same hero capability and deck; this is an action/walking-rate comparison, not acceptance of three different learned builds.

The ordinary comparison route `[8,5]→[8,6]→[9,6]→[10,6]→[11,6]→[11,5]` commits 20+18+24+18+20=100 walking ticks, or 14+12+16+12+14=68 at rate15000. Both native resolutions verified these durations and the shared preview/start result; explicit jump commitment is12+18+12=42 ticks and Qi8. Input delivery, waits, read holds, periodic drafts and ordinary pauses are separate. The scene's verified seed2813 at battleID `rt.battle.escort_traversal_2814` offers two actual lightness cards without forcing deck order. [Executed capture and limits](E:/Jianghu/evidence/indoor_traversal_20261013/README.md).

No world rewards, save writes, auto settlement, human feel or balance acceptance is implied.
