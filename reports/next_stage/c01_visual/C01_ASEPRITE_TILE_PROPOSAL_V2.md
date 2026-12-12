# C01 Qinghe Causeway art proposal v2

**State:** approved and integrated as presentation art for `rt.scenario.rt10_2v3`. The proposal remains a visual layer; scenario terrain owns walkability and blockers.

## Visual contract

- Orthographic top-down view, 16×16 native pixels per tactical cell.
- 160×144 source canvas. The 8×7 board begins at `(16,16)` and keeps a 16px decorative margin.
- The only illustrated blockers are pillars at `(2,1)`, `(3,3)`, and `(4,5)`. The exit remains `(7,0)`.
- West and south water, bamboo at the east margin, and the roadside lantern stay outside the board. The exit gate sits above the exit cell.
- Stone paving uses low-contrast joints and sparse wear so actor silhouettes, telegraphs, and the existing cell overlay can stay prominent.

## Files and provenance

- `qinghe_causeway_arena_proposal_v2.aseprite` — editable four-layer Aseprite source: `Terrain`, `Stonework`, `Waterside & foliage`, and `Ruins & exit`.
- `qinghe_causeway_arena_proposal_v2.png` — 640×576 nearest-neighbor review export made from a temporary copy of the 160×144 source.
- Authored on 2026-10-06 through Aseprite MCP Pro 1.2.2 and Aseprite 1.3.18.6 on port 6517.
- The owner-provided game references informed composition and density only. No video frame, game sprite, logo, or interface was copied.

The 16px artwork cell matches the existing 8×7 blueprint. The live viewport expands each art cell to the current 80px board cell; the standalone 4× review image is for inspecting artwork detail. The recorded viewport shows the existing actor marks over the art, while animation and telegraph readability still need gameplay review. The proposal does not establish collision, walkability, or occlusion.

## Runtime integration and evidence

The approved 160×144 export is at `godot/labs/combat_rt_lab/assets/c01_qinghe/causeway_arena_v2.png`. Project nearest-neighbor filtering displays each 16px art cell across the existing 80px board cell. `BoardView` requires the C01 scenario ID, and `BoardCanvas` requires the exact 8×7 terrain rows before drawing the backdrop. Actor markers, telegraphs, and other overlays continue to draw above it. No scenario, collision map, battle rule, or runtime content definition changed.

The [Archived Godot viewport capture](../../ARCHIVED_GENERATED_MEDIA.md#media-55174354f61a15af) and [manifest](../../../godot/reports/next_stage/c01_qinghe_arena_v2_capture.json) record a 1280×720 C01 scene after a scripted three-card draft selection and confirm. This verifies the art on the live game viewport with the existing board contract. The route uses a GDScript runner and wired UI signals, so it is synthetic presentation evidence, not ordinary-input proof, a human playtest, a completed encounter, or an encounter-win result. Godot MCP's screenshot request timed out; the runner captured the in-game viewport texture directly.
