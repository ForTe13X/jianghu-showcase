# D01 Mass Grave 1v2 detached trial

This bundle is experiment content. `D01MassGraveCandidateFactory` can construct
it only from the live world state's inspected `enc.qinghe.grave_robbers`
`EncounterSetup`. It has no Main route, pending save, settlement, reward, or
world Start/Resume consumer. The legacy Mass Grave action remains authoritative.

## Source facts retained

- Three source units remain `player`, `robber_a`, and `robber_b`, with separate
  assembled stats, Qi regeneration, speed, evasion, and actor-local RT streams.
- The robbers share the source crossbow loadout, whose sole 柳叶飞刀 slot chooses
  `nearest_enemy`. Chen Yu's own 柳叶飞刀 slot remains `priority_controller`.
  Neither robber has a source `controller` role, so an automatic player policy
  cannot treat that card as a nearest-enemy attack. In this realtime trial,
  `target_policy` chooses an automatic target; it is not a manual card-use
  restriction. Manual play, including an explicit input while assist is active,
  may aim at either robber when the same reducer checks for a living opponent,
  cardinal range, Qi and source card conditions pass. With no controller, auto
  skips that prepared card and uses its ordinary basic/movement fallback. This
  explicit RT control-policy interpretation does not change legacy automatic
  `TargetRules` or assign a controller role to a robber.
- The current player's HP and Qi come from the live world/assembled encounter.
  Equipped statuses are refused until their mechanics are mapped.
- Source loadouts, selected skills, 铁布衫, and 寒气 have semantic JSON pins.
  Any authored change requires a deliberate candidate review.

## Authored cell geometry and detached trial mapping

The source `standoff` arena defines two 3×3 zones and one zone contact edge,
without cell portal endpoints or obstacles. The separate approved
`topology.arena.standoff_rt_v2` stacks `player_line` at origin `[0,0]` and
`enemy_line` at `[0,3]`. The only inter-zone portal joins player local
`[1,2]` to enemy local `[1,0]`. Blocked grave markers occupy player local
`[0,2]` and `[2,2]`; neither has a cover or cost modifier. The north player
deployment band is `[1,0]`, the south enemy band is `[0,2]`/`[2,2]`, and the
minimum opponent distance is four global cells. Source units still open at
their legacy interior cells: player `[1,1]`, robber A `[0,1]` and robber B
`[2,1]` in their respective zones. The projection yields global `[1,1]`,
`[0,4]`, `[2,4]` and terrain `.../.../#.#/.../.../...`.

The factory validates the schema-1 graph and the exact v2 cells, then builds
only a detached `best_path_v1` candidate from those source openings. It pins
both arena hashes and the geometry projection hash. It does not bind the
legacy encounter to v2 assembly: its interior starts are outside the v2
deployment bands. A changed source arena, opening or authored RT cell requires
a new review. The 3×6 playable core is the current approved geometry baseline;
broader battle-scene scale and visual richness are a separate design pass.
This approval does not authorize D01 world entry.

## Remaining trial values

The deck uses two copies of each selected source skill (eight player cards,
two per robber). Poise starts at 40/25/25; no world poise source exists. The
action phases, per-skill poise damage, 600-tick draft interval and 8-tick cell
movement are trial values inherited from existing RT candidates. Source
damage uses the selected fixed-median `/5` mapping; hit chance uses the
deterministic RT legacy-skill-evasion policy; action phases scale by source
speed. The 30-tick legacy-turn cadence is a trial extension to D01 Qi
regeneration. These choices do not assert legacy fight equivalence or D01
production approval.

To promote this ordinary encounter, a reviewed 1v2 deck/timing/poise mapping,
group interaction playtest, and a separate
farm settlement chain covering existing drop, cooldown and time policy are
still required. B01's voluntary spar settlement does not grant D01 loot.
