# Temple west wing PixelLab candidate V11 — 2026-09-30

## Cookbook decision

`D:/Documents/Dev/pixellab/COOKBOOK.md` identifies geometry before detail, accepted-reference reuse, native scale review, and representative playable-slice checks as ways to avoid wasted generations. Recipe 2 applies to the isolated architectural object; Recipe 11 requires the generated art to be checked in the game with collision, occlusion and interaction separately. The cookbook is a synthesis of recordings, not current PixelLab API documentation. The available PixelLab Pro schema was checked before generation.

The Temple hall and 688×384 district painting were the accepted visual references. The west wing was generated as one 184×280 transparent image using an exact native crop for footprint and perspective plus the accepted new hall for palette, outline, detail and shading. The prompt excluded forest, ground, characters and loose props so the architecture can be instanced independently. PixelLab source IDs, seed and SHA-256 are in `SOURCE_ASSETS.md`.

## Composition and gameplay

`temple_west_wing_pro_v11.tscn` places the new wing at world `(680,442)`. The opt-in `temple_runtime_candidate_v11.tscn` inherits the complete V9 map, hides `WestWingPiece` and instances `WestWingPro`; it keeps existing actors, blockers, anchors, Bézier route, forest and hall. Godot MCP Pro opened V11 and reported the inherited actor, blocker and seven-action-anchor hierarchy.

The inspected 1280×720 native-camera and wider site stills show a believable roof/column scale beside the traveler and main hall. The wing is visually stronger as a separate building, but the courtyard's left ground edge is still straight, the woodland floor repeats and the forest has repeated silhouettes. This is a candidate, not production art admission.

The 177-frame, 1280×720/60fps H.264 `temple_west_wing_v11.mp4` runs the full candidate through Main. Ordinary movement reaches the existing forecourt `explore` anchor, E shows the exact catalog narrative, and the post-receipt rebuilt map contains the new wing and hall while the old wing remains hidden. The driver confirms canonical state hash and named world RNG cursors are unchanged. A post-action frame at 1.6 seconds was inspected. This proves one interaction and refresh path; it does not prove west-wing navigation, other actions, save/Continue, or all collision and occlusion.

## Evidence

- Native still `temple_site_native_v11.png`: SHA-256 `131B81861289602D16A163139F45C68AA8D5FFCC28353CAC0F7677F366CBD132`.
- Wider still `temple_site_preview_v11.png`: SHA-256 `E2965B2173B1DFD3697AE5E9EA4F289E97D1ACFFD1CF254720BE5482D9FD5036`.
- Complete candidate PackedScene SHA-256: `FF38DE43363EA996736CF73FC2B2E3BDB2A9CC9489DA088835C09C18C0E020D4`.
- Gameplay MP4 SHA-256: `853B587F7EDFD5BB0083B0A50D8AF3631F42E4143CE20D3624CA5464816AC6CA`.
- `temple_west_wing_v11.log` records anchor reach, successful E receipt, scene persistence, state/RNG invariance and 177 captured frames.

The native Godot movie capture requires the OpenGL renderer; the initial `--headless --write-movie` attempt used a dummy renderer and crashed. The successful capture used the normal Godot console launch and completed without runtime errors.
