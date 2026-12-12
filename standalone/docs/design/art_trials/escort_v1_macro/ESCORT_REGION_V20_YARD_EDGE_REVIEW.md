# Escort V20 yard silhouette trial: rejected

Date: 2026-10-03. Standalone opt-in scene: `escort_region_candidate_v20.tscn`, derived from V19. The original 688×384 Escort yard PNG, normal PackedScene, blockers, actors, action anchors, game state and RNG code were not edited. No PixelLab call was made.

## Trial

The V19 yard camera exposed a broad, straight brown band around the approved painting. V20 tested whether grass placed beneath a feathered image margin could make that contact natural. `escort_wang_ground_v20.gd` keeps the first 32px Wang grid row and side margins grassy beneath the image. `escort_backdrop_edge_v20.gdshader` varies the top/side alpha width and keeps the central roof opaque. Both are candidate-only layers; the approved yard pixels remain intact.

Four aligned native Godot Movie Maker stills were inspected: [V19 yard](escort_macro_candidate_v19_yard.png), [V20 yard](escort_macro_candidate_v20_yard.png), [V20 whole map](escort_macro_candidate_v20_full.png), and [V20 gate](escort_macro_candidate_v20_gate.png). Each 1280×720 eight-frame run exited 0 with no logged errors. The [V19 whole map](escort_macro_candidate_v19_full.png) and [V19 gate](escort_macro_candidate_v19_gate.png) use the same cameras. The V19 and V20 gate PNG files are byte-identical (SHA-256 `0E5714F10737DD30818E7A1E2540D94D46DDE5C2D3662D976FFF3437678D4036`), which is expected because this top/side treatment is outside that camera.

## Verdict

**Reject V20.** The brown border is reduced, but the yard camera now exposes a sharper horizontal join where green grass meets the painting's pale sky. The central roof reaches the source image's top edge; preserving it leaves a clipped skyline that still reads as a rectangular sheet. The whole-map capture confirms that the silhouette remains artificial. V20 does not improve the gate road wedge or repeated road material, and the unchanged gate capture provides no reason to run a new movement test. V19 remains the better opt-in diagnostic; V12 remains the route-proven Escort candidate. Neither is admitted to the normal Escort map.

The next yard-edge pass needs a coherent native-scale extension of the *background behind the buildings* and an irregular boundary that preserves roof, wall and gate pixels. Judge that representative north contact at a focused yard camera before applying it around the whole 688×384 sheet. If ImageGen is used, keep the original painting outside the masked extension byte-identical and reject geometry drift before scene integration. This visual gate precedes any finer furniture or prop pass.
