# D01 Mass Grave 12×8 detached battle layout

This is a directly launchable **experiment**, not a world encounter. Open
`res://labs/combat_rt_lab/demo/rt_d01_mass_grave_wide_12x8_detached.tscn`
to use the existing realtime session's manual draft, keyboard movement and
action controls. The content bundle is
`res://labs/combat_rt_lab/data/experiments/d01_mass_grave_wide_12x8_v1`.
It does not call `D01MassGraveCandidateFactory`, inspect a live world state,
write a save, settle loot or authorize D01 Start/Resume.

## Layout candidate

The approved 3×6 D01 center-throat core is copied exactly into global
`x=4..6, y=1..6`. Its two grave markers are `[4,3]` and `[6,3]`; the
central crossing is `[5,3]` to `[5,4]`. The wide experiment adds blocked
ground around that crossing. The only other row-3 crossings are west
`[0,3]` and east `[11,3]`, creating two longer flank routes. Four isolated
outer marker cells at `[2,0]`, `[9,0]`, `[2,7]` and `[9,7]` give the extra
field explicit terrain without changing the copied core.

```text
     012345678901
y0   ..#......#..
y1   ............
y2   .....P......
y3   .####.#####.
y4   ............
y5   ....A.B.....
y6   ............
y7   ..#......#..
```

`P`, `A` and `B` above mark source-profile **trial copies**, not terrain:
the actual y2/y5 terrain rows are all `.`. Actor starts are `[5,2]`,
`[4,5]` and `[6,5]`. Both opponents are four walkable cardinal steps from
the player by the center route; the flank alternatives are longer. The
blocked cells cannot overlap actor starts. No cost or cover metadata is
invented. The preexisting 3×6 authored arena, readiness hashes, schema-1
legacy encounter and world route remain separate and unchanged.

The earlier video audit considered a 9×10 layout. Implementation chose 12×8
for the owner's requested larger-playable-space prototype, with a wider
landscape playable field. It has less vertical depth than 9×10 and may
change pursuit timing and ranged pressure. Those effects need detached
gameplay review before any adoption.

## Rules and evidence limits

The experiment copies D01's prior card and skill definitions. Its separate
ruleset keeps the same timing, hit, resource, deck and navigation policies;
only its ID and `board_cell_limit` change. The cap is 96 because 12×8 has
96 cells, compared with the 64-cell cap of the prior 3×6 experiment.
The cloned scenario carries the same trial stats/poise/regen and control
modes with translated starts. These are laboratory values, not a new
projection of the live Mass Grave source or an approval of group balance.

Focused tests load the bundle, compare copied cards/rules, verify the exact
embedded core and all three crossing routes, enforce walkable nonoverlapping
starts, mount the existing session, commit a player draft and issue a real
manual keyboard move into the throat. Native 640×360 and 1280×720
pre-style draft/action frames are retained under
`E:\Jianghu\evidence\d01_wide_layout_raw_20261011`. The captures use a
scripted draft selection; they are rendering evidence, not a human playtest.

The opt-in presentation wrapper adds local procedural ground, distinct blocked
marker silhouettes, source-provenanced existing actor sprites, and the existing
Mass Grave world master behind the tactical board. [Styled native frames](E:/Jianghu/evidence/d01_wide_layout_styled_20261011/)
cover Draft and Action at both supported resolutions. The [2:50 Godot Movie
Maker walkthrough](E:/Jianghu/evidence/d01_wide_layout_movie_20261011/d01_wide_detached_walkthrough_subtitled.mp4)
preserves 5,119 native frames, adds Chinese subtitles and Edge TTS audio, and
shows one scripted automatic 1v2 `player_win` at tick 2,393 with Chen Yu at
50 HP. It tests a complete detached trajectory but no human feel, balance,
world state, save, or settlement. On 2026-10-12 the owner's video review
corrected the original route summary: robber B visibly uses the west outer
crossing around 22 seconds and reaches the hero's north-adjacent cell around 30 seconds,
while robber A remains south. This demonstrates one automatic detour and
pincer, followed by a long stationary exchange. It does not demonstrate
sustained terrain decisions or natural use of the east crossing. Playable art
remains a provisional repeated-cell study rather than a production tile set.
The [next three-route study](../../../../../docs/design/RT_D01_THREE_ROUTE_STUDY.md)
keeps this baseline and targets terrain-dependent choices at the same scale.
