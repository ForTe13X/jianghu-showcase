# Resident actor motion and art selection

`SkeletonResidentActorMotion` is a pure presentation helper. It samples existing accepted movement; it cannot advance a resident, authorize a route, complete an action, consume resources or change a save, replay, RNG stream or simulation clock. It does not depend on SceneTree or load textures.

## Public samples

`sample(civil, visual_phase, site_id, floor_id, retained_row=0, civil_paused=false, act_actor=null, act_visual_tick=0)` returns a fresh dictionary with exactly `moving:bool`, `row:int`, `frame:int`, `phase:float`, `source:String`.

- Rows are0 south/down,1 west/left,2 east/right,3 north/up. Invalid retained rows fall back to0. Stopped ordinary travel keeps the supplied last accepted row.
- If any non-null ACT actor is supplied, `act_sample` runs before ordinary civil pause. Malformed ACT input remains ACT idle; it cannot fall back to an unrelated civil route. The caller selects the actual battle actor and retains ownership of its accepted ticks.
- Otherwise `civil_sample` reads `civil.movement_edges` and the same local `visual_phase` used for existing position interpolation. It accepts1–2 connected, integer, nonnegative, adjacent cardinal edges on the current site/floor, with an empty link ID. Every edge is inspected before selection. Any portal, mixed/wrong plane, malformed/disconnected/diagonal edge, no edges, nonfinite/out-of-range phase or ordinary pause returns retained idle. These are structural visual checks, not source geometry or collision authorization.
- Civil edge index is `floor(visual_phase * edge_count)`; within-edge progress is its fractional part. `act_sample` uses the actual flat actor keys `is_moving`, `move_from_x/y`, `move_to_x/y`, `move_start_tick`, `move_finish_tick`, `facing_x/y`. A moving actor needs an adjacent cardinal commitment, nonnegative integer coordinates/ticks and `finish>start`. It samples `(visual_tick-start)/(finish-start)` only within `[start,finish)`; before/after uses the commitment's idle facing. A stopped actor uses valid cardinal actor facing, otherwise retained facing.
- Active walk frame is `min(5,floor(progress*6))`; idle frame is0 and progress0. Re-reading an unchanged accepted phase/tick returns an equal sample. The helper has no private timer, interpolation state or saved phase. The caller freezes the accepted tick/phase while held. Ordinary `civil_paused` selects idle; ACT can retain its frozen walk pose while civil time is held.

`civil_sample(...)` and `act_sample(...)` are available separately with the same semantics. Inputs are borrowed read-only; returned dictionaries are detached.

## Art registry and admission

`art_selection(npc_id, motion, admitted_walk_paths={})` returns a fresh `{path:String,region:Rect2,uses_walk_art:bool}`. The registry recognizes only the existing four civil IDs: A-He, Lin Wan, Lu Qing and Shen Shuoshu. It never promotes crowd projections to canonical residents.

Existing directional idle stays in its original144×192, three-column atlas, always column0. Walk candidates are separate native288×192, six-column atlases at explicit `actor_a_he_walk6.png`, `actor_lin_wan_walk6.png`, `actor_lu_qing_walk6.png` and `actor_storyteller_walk6.png` paths under `qinghe_town_v3`. Cells remain48×48; rows remain down/left/right/up; feet pivot remains24,45. Unknown IDs return an empty path.

Those names are reserved strings, **not preloads, asset existence claims or production admission**. Walking art is selected only when the caller supplies that resident's exact reserved path in `admitted_walk_paths` and the sample has a valid active frame. Absent/wrong admissions retain the original idle. The integration owner must admit the actual PNG only after raw provenance, exact packing, dimensions, direction/identity, loop and feet-anchor review; the helper cannot infer those facts from a name. The caller loads only admitted existing textures, preserves nearest sampling/shadows and draws the returned native cell at its existing ground position.

## Boundaries and evidence

This helper does not implement new NPC routines, occupational effects, work animation, an eight-resident upgrade or universal civilian combat. The existing four canonical lives, kitchen conservation, source routes, Main CAS and battle authority remain their owners. A later projection may expose existing activity progress/anchor information without adding a second writer.

`test_resident_actor_motion.gd` exercises cardinal/two-edge turn phases, portal/invalid/pause fallbacks, ACT-before-civil-pause, accepted-tick holds, all six frames, exact explicit art admission and input/output isolation. Those synthetic pure checks do not establish image quality, actual gait playback, native screen integration, human controller feel or final art acceptance; the owning integration must record its actual checks separately.
