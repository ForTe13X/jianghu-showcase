# Temple east wing PixelLab candidate V12 — 2026-09-30

## Macro art and scene structure

The east wing starts from an exact 188×280 native crop of the existing PixelLab district painting. The first generation used the west wing as a style source but copied its silhouette and reversed the east roof. It was rejected before integration. A second generation used the new main hall for style and specified the original east roof direction, right-side gable and courtyard-facing posts. PixelLab job/image IDs, seeds and hashes are in `SOURCE_ASSETS.md`.

The accepted trial PNG has a transparent 188×280 canvas with alpha bounds `(0,0)..(187,237)`. `temple_east_wing_pro_v12.tscn` places it at world `(1180,442)`. The complete opt-in `temple_runtime_candidate_v12.tscn` inherits V11, hides `EastWingPiece` and instances `EastWingPro`; V11 already replaces the west wing and main hall. Godot MCP Pro reopened V12 and reported separate `MainHallPro`, `WestWingPro`, `EastWingPro`, `CourtyardPiece`, forest, understory and Bézier road children. The normal Temple map remains unchanged.

This follows the official Godot [PackedScene instancing guide](https://docs.godotengine.org/en/stable/getting_started/step_by_step/instancing.html): the individual architecture scenes serve as reusable scene sources, while the complete Temple candidate composes them. The dense forest remains grouped separately, including its MultiMesh/placement work where appropriate.

The inspected 1280×720 native and wider images show the east roof with the intended slope and a distinct damaged gable. The full composition has a readable hall and two wings. The east foundation looks isolated from the painted courtyard and the right-side terrain edge is abrupt. Repeated woodland motifs and forest silhouettes also remain. V12 is a macro art candidate, not a production admission.

## Main-host proof

`capture_temple_east_wing_v12.gd` registers the complete V12 PackedScene before Main enters Temple. The 177-frame, 1280×720/60fps H.264 `temple_east_wing_v12.mp4` records ordinary movement to the existing forecourt `explore` anchor, E, and the exact catalog narrative. The driver checks both new wings and the hall after Main's receipt refresh, with the old wing pieces hidden. Canonical state hash and named world RNG cursors remain unchanged. A post-action frame at 1.6 seconds was visually inspected.

This verifies that one existing narrative action and the candidate architecture survive refresh. It does not verify building collision or occlusion, save/Continue, all Temple actions, or full-game acceptance.

A second Main-host capture, `temple_east_engage_v12.mp4`, specifically checks the east courtyard. Ordinary movement reaches the live `engage` anchor at foot `(1175.965,627.575)` beside the new wing with unchanged pre-action state hash and world RNG cursors. E enters Main's canonical Battle screen, and the battle-entry state is valid. The 209-frame, 3.48-second H.264 capture was inspected at approach and battle frames. This supports east-courtyard reachability along the tested route and the existing battle interaction; it does not establish collision around every side of the new building. The Battle UI still has overlapping Chinese labels and remains a separate polish issue.

## Evidence

- `temple_site_native_v12.png` SHA-256 `8493B566CA5F90CB4F5AC1DAC44E7CA4EC396786C5BF247AE635009CE50C9ACE`.
- `temple_site_preview_v12.png` SHA-256 `1A4D7AFD535F2C8B71C8857DE9AA4AE9D9F260D6E338A99E46DA49CBF1EB6F85`.
- `temple_runtime_candidate_v12.tscn` SHA-256 `2F303C235C8B57B5EE6F4BD84BC2895380E662EF85C0C4C0BD0EDC4ADA457394`.
- `temple_east_wing_v12.mp4` SHA-256 `513F5F2EBBA0EADC86DC5FB3A15661441A84DD8D7DBCCCCD8022B1D8BE55E022`.
- `temple_east_engage_v12.mp4` SHA-256 `437C90FBFA21E03568B3F939E1AF688DF78F34B334AE19931D3C2B183521C8F4`.
- `temple_east_wing_v12.log` records the action, scene persistence, state/RNG checks and 177 rendered frames.
- `temple_east_engage_v12.log` records the east anchor, E input, valid Battle entry and 209 rendered frames.
