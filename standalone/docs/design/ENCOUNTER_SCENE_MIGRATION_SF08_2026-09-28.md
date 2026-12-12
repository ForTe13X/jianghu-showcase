# Encounter Scene Migration: SF-08 Ruined Temple

**Status:** Implemented in the standalone copy. Ruined Temple now selects an editor-visible native PackedScene map through the shared Encounter host.

## Scene composition

`ruined_temple.tscn` directly composes the existing PixelLab-provenanced district art with reusable player, patrol, world-prop, and interaction-anchor scenes. Its five collision shapes are now grouped in `maps/components/ruined_temple_blockers.tscn`, an independently reusable PackedScene instanced under the map's `Blockers` node. The scene tree exposes the blocker collection and its child bodies while retaining the existing world coordinates and shapes. Existing Main action handlers remain authoritative for narrative, scavenge, battle, state, saves, and RNG.

This applies the project's [Godot scene-instancing migration proposal](GODOT_SCENE_INSTANCING_MIGRATION_V1.md) and the official [Creating instances guide](https://docs.godotengine.org/en/stable/getting_started/step_by_step/instancing.html): locations compose reusable visible scenes, and nested structures can own their presentation and collision layout.

## Verification and capture

The six focused migration suites pass **31/31 tests with 768 assertions**. The Temple Main test verifies native selection, the blocker PackedScene resource path, five blocker bodies, seven catalog-bound anchors, and canonical storyteller interaction without changing game state or RNG. The focused Encounter/Main suite passes 18/18 with 550 assertions. The generic route test keeps its deterministic movement check on Bamboo; Temple starts from Main's retained location position there, so this slice does not claim a Temple route traversal test.

`main_temple_interaction.mp4` is a seeded 1280×720 H.264 Godot Movie Maker capture at 30 fps. It starts at the authored Temple spawn, moves the player toward the Buddha seat, and dispatches the normal player interaction input through Main. `main_temple_receipt.png` is an inspected still extracted at the narrative receipt. This is automated evidence, not a human playtest or a full travel path.

No new raster art or PixelLab generation was needed: the location reuses the existing documented Temple master and props. Main now selects three native encounter scenes (Bamboo, Stone Buddha Cliff, Ruined Temple); Blackwind Foothill, Abandoned Escort Yard, and Mass Grave still use the legacy renderer. The remaining locations, full-project acceptance gates, and broader reimplementation remain open.

Test logs, media metadata, and hashes are recorded in `labs/standalone_qinghe/evidence/scene_migration_sf08/EVIDENCE.json`.
