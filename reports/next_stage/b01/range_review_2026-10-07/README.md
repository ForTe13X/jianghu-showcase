# B01 narrow-alley range review

Date: 2026-10-07

## Finding

The source encounter is `encounter.qinghe.duel_rival` on `topology.arena.narrow_alley`. Chen Yu starts in `exit_far`; the rival starts in `alley_entrance`, two authored zone edges apart. The legacy spatial action gate allows cell-Manhattan range inside one zone and cross-zone action only across one explicitly connected portal edge. It therefore rejects contact at these source starts even for Liuye Feidao's source range 3.

Both detached RT projections place the actors two board cells apart and give Liuye Feidao a range-3 `line_projectile`, so the candidate reaches at battle start. Projection A keeps all three cells of the player-stand seam open. Projection B blocks the two off-center cells and leaves a center throat. This changes passage width, not the opening range result.

## Selected B01 range policy

The owner selected RT board-cell range. Liuye Feidao's range 3 therefore reaches the two-cell opening in both projections. This is an intentional realtime adaptation: the legacy source action gate rejects the opening across two zone edges. The skill and topology candidates now pin this policy explicitly.

The numeric range policy is settled. The seam width, wall layout, projectile presentation, encounter feel and complete source build remain under review before runtime integration.

## Files

- `b01_narrow_alley_range_blueprint.blend` — editable Blender layout study.
- `b01_narrow_alley_range_blueprint.png` — rendered comparison of both projected seams.

The study was rendered in Blender 5.2.2 with EEVEE at 1600×900. It is a planning artifact, not production art, an in-game capture, or gameplay evidence.

## Source files reviewed

- `godot/game/battle/world_sparring_mapper.gd` — real source encounter and topology IDs.
- `godot/game/battle/data/rt_world_sparring_topology_candidate_v1.json` — projection A.
- `godot/game/battle/data/rt_world_sparring_topology_candidate_b_v1.json` — projection B.
- `godot/game/battle/data/rt_world_sparring_skill_candidates_v1.json` — Liuye Feidao's range-3 candidate.
- `godot/labs/combat_lab/battle_sim.gd` — legacy spatial action reach rule.
