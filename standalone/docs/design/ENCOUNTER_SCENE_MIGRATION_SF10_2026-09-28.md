# Encounter Scene Migration: SF-10 Blackwind Foothill

**Status:** Implemented in the standalone copy. `tile.qinghe.blackwind_foothill` now mounts its editor-visible native Bandit Camp map through the shared Encounter host.

## Scene composition

`bandit_camp.tscn` instances the existing PixelLab-provenanced camp master, three patrol actors, six catalog-bound interaction anchors, the player and four scenery props. The six blocker shapes are grouped in the reusable `maps/components/bandit_camp_blockers.tscn`; tests compare each editor-visible body center and rectangle size against the catalog. Existing woodland canopy, rocky cache, dry scrub and bamboo boundary art adds distinct camp approaches around the center district. Main retains all gameplay authority.

The scene follows [Godot's scene-instancing guide](https://docs.godotengine.org/en/stable/getting_started/step_by_step/instancing.html): the location composes reusable PackedScenes for world content, while its layout and collision geometry remain editable in the scene tree.

## Verification and capture

The six focused migration suites pass **32/32 tests with 845 assertions**. Blackwind's Main test checks native selection, six action IDs/coordinates/kinds, all six blocker centers and shapes, interaction with the gate observation action, and unchanged canonical state and RNG.

`main_bandit_interaction.mp4` is a seeded, automated 1280×720 H.264 Movie Maker recording at 30 fps. It starts at the authored spawn, moves through the camp courtyard, and dispatches the ordinary player interaction handler for “观察寨门” through Main. The inspected still `main_bandit_receipt.png` shows both the current narrative and the camp interior. This does not claim human playtesting or a full World-screen travel route.

No raster art was generated for this slice; existing PixelLab provenance remains documented in `PIXELLAB_PROVENANCE.md`. Five of the six encounter templates now use native map scenes. Only Mass Grave remains on the legacy renderer. Full acceptance and the broader project reimplementation remain open. Test logs, media metadata and hashes are in `labs/standalone_qinghe/evidence/scene_migration_sf10/EVIDENCE.json`.
