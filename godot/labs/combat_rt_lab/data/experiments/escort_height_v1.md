# Detached M2: accounts hall and raised gallery

Entry: `res://labs/combat_rt_lab/demo/rt_escort_height_detached.tscn`.

This independent 14×10 experimental bundle follows the owner-requested indoor study and inspected [whole-screen concept](E:/Jianghu/design_review/indoor_height_20261013/README.md). It does not replace the launcher room, world geometry or D01. [ADR-0031](../../../../../docs/adr/0031-opt-in-indoor-height-and-stairs.md) defines the opt-in height/shot interpretation.

- `escort_height_trial_v1`: manual hero `[6,7]`, NPC melee guard `[8,6]`, NPC gallery archer `[11,6]`.
- `escort_height_measure_wall_v1`: hero `[8,4]`, stationary manual opponents; archer `[10,4]` behind wall `[9,4]`.
- `escort_height_measure_stairs_v1`: hero `[8,6]`, stationary manual opponents; archer `[10,6]` beyond a stair opening.

H1 open cells are x10–12/y1–8; other open cells are H0. Directed stair pairs at y2,3,6,7 connect `[9,y]` and `[10,y]`. Normal-speed stone steps cost 24 ticks up and 20 down. Base20/minimum4 and movement costs/rates are provisional tunings inherited from M1 plus up8/down4 stair extras.

Hero and guard cards reuse M1 definitions and timings. The new two-card archer deck copies the existing C02 six-tick-per-cell straight bolt under a distinct experimental skill ID. Its 65HP/attack3/defense1/speed12 profile reuses the former detached guard's candidate stats; this does not translate a world crossbow actor. Accuracy remains the existing deterministic skill/evasion policy. Geometry filters first.

The measurement opponents use manual control to remain stationary; session initialization still commits their ordinary opening offers. Synthetic measurement input, NPC encounter traces and human feel are separate evidence. No world settlement, reward, height damage/range bonus, jumping or dynamic door is enabled.

Production environment/character provenance remains in the original accounts-hall package and the independent `assets/escort_height_v1` manifest. The concept is never a runtime sprite sheet.
