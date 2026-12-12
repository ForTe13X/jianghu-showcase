# C01 Aseprite tile proposal

**State:** review-only; this is not runtime art or gameplay evidence.

## Files

- `qinghe_causeway_aseprite_tile_proposal_v1.aseprite` — editable source.
- `qinghe_causeway_aseprite_tile_proposal_v1.png` — nearest-neighbor 4× review export.

## Layout

- Canvas: 160×144 pixels.
- Encounter: 8×7 cells, each 16×16 pixels, beginning at `(16,16)`.
- Border: 16 pixels on each side for decorative elements outside the tactical grid.
- Blockers: `(2,1)`, `(3,3)`, `(4,5)`.
- Exit: `(7,0)`.
- Layers: `Terrain`, `Stonework`, `Waterside & foliage`, and `Ruins & exit`.
- Water and bamboo sit outside the encounter grid. All terrain and paving inside the grid remain decorative; the three existing blocker cells are the only gameplay geometry represented by this proposal.

The cell placement follows `rt.scenario.rt10_2v3` and the reviewed 8×7 blueprint. The existing actors are not painted into this environment proposal.

## Provenance and evidence

The pixel art was newly drawn in Aseprite through Aseprite MCP Pro 1.2.2 with Aseprite 1.3.18.6. The user-provided videos informed the composition and visual direction only; no source frames, game sprites, logos, or third-party art were copied. The mood concept and layout blueprint in this folder are separate review references and were not sliced or traced into the Aseprite file.

Godot MCP Pro is configured on port 6510 and Aseprite MCP Pro on port 6517. The Aseprite original and PNG preview were saved and visually inspected. The tile proposal has not been imported into Godot, so there is no in-game capture, runtime collision check, or gameplay claim for it. A later read-only Blender Lab MCP 1.0.3 smoke passed on `127.0.0.1:9876` in an isolated Blender 5.2.2 background session. It did not create this 2D study, and the extension was not installed into the interactive Blender user's profile.

## Review gate

Review the shrine, stonework, water, bamboo, palette, and cell readability before runtime integration. Any approved refinement should preserve the exact encounter coordinates. Godot in-game capture is required for a runtime comparison; screenshots of this standalone proposal are only art-review evidence.
