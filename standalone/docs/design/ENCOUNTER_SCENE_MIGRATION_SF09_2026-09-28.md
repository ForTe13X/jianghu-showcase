# Encounter Scene Migration: SF-09 Abandoned Escort Yard

**Status:** Implemented in the standalone copy. The catalog tile `tile.qinghe.abandoned_escort` now mounts its editor-visible `EscortYard` PackedScene through the shared Encounter host.

## Scene composition

`escort_yard.tscn` directly instances three catalog actors, the shared player, seven canonical interaction anchors and four PixelLab-provenanced rural props. Its five solid footprints live in the reusable `maps/components/escort_yard_blockers.tscn` scene and are checked against the exact catalog rectangles. The exterior uses the existing 688×384 PixelLab escort-yard master at native scale, with the documented eastern field, farmstead, hedgerow and dry scrub kit placed around it. Main continues to validate catalog actions and owns narrative, scavenge, battle, save, state and RNG effects.

The map follows [Godot scene-instancing practice](https://docs.godotengine.org/en/stable/getting_started/step_by_step/instancing.html): reusable content is authored as packed scenes and composed by an editor-visible location scene. The action anchors preserve their local-district versus region coordinate systems.

## Verification and capture

The six focused migration suites pass **32/32 tests with 805 assertions**. The Escort Yard Main test checks native selection, seven anchor coordinates and kinds, five blocker centers, reusable blocker scene identity, the authored patrol/prop scene counts, injured-escort talk and unchanged canonical state/RNG.

`main_escort_interaction.mp4` is a seeded, automated 1280×720 H.264 Movie Maker recording at 30 fps. It starts at the authored spawn, moves left to the injured escort and dispatches the normal player interaction handler through Main. The inspected `main_escort_receipt.png` shows the dialogue receipt and interaction prompt. This is not a human playtest and does not cover travel from the World screen.

Existing production art and its PixelLab provenance were reused; no new raster generation was needed. Four locations now use native maps (Bamboo, Stone Buddha Cliff, Ruined Temple, Escort Yard), while Blackwind Foothill and Mass Grave retain the legacy renderer. Full encounter migration and the broader reimplementation remain open. Logs, capture metadata and hashes are in `labs/standalone_qinghe/evidence/scene_migration_sf09/EVIDENCE.json`.
