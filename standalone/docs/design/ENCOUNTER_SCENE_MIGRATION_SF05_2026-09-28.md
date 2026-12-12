# Encounter Scene Migration: SF-05 Main Bamboo View

**Status:** Implemented in the standalone project copy. Main now chooses the instanced Bamboo view for `tile.qinghe.bamboo_road`; other encounter templates continue using the legacy view.

## Main handoff

The existing `SkeletonEncounterTileScreen` remains Main's stable host and keeps its signal/API contract. It now constructs only the selected renderer. In Bamboo, the host instances `bamboo_movement_preview.tscn` as the native view; for all other encounter templates it lazily instances `legacy_encounter_view.tscn`. This prevents Main from running two competing renderers for the same location.

The native view converts Main's legacy public top-left position to the player-foot root using the established `(12,33)` offset, and converts it back on every action or return. The view emits only the selected catalog `action_id`. Main re-reads the live tile template, validates the action and proximity, and retains its existing narrative, scavenge ledger, encounter-table, battle, save, and RNG paths. Scavenge anchors reflect `can_act` and `scavenge_ready`; the native view does not hold reward or cooldown state. Exit clears the local position through Main's existing screen-exit handler.

For tests, `try_move` uses the actual CharacterBody2D 12×6 foot shape against the composed map, while E dispatches through the player's normal input handler. The collision-grid route check is separate and verifies reachability to all nine current Bamboo anchors. Test harnesses may place the transient actor at an action position to isolate Main's rule handoff from route traversal.

## Verification and evidence

Focused GUT suites passed 29/29 tests with 697 assertions: reusable actor/anchor behavior, full actor/action catalog binding, player and camera contracts, grid reachability, layered-region regressions, live Encounter regressions, Main's Bamboo action flows, narrative position return, and a non-Bamboo legacy selection check. The Main tests exercise narrative, scavenge, and battle through the existing canonical handlers and verify invalid/remote IDs do not mutate state or RNG.

`main_bamboo_interaction.mp4` is a 1280×720 H.264, 30 fps Godot Movie Maker capture of the real Main host opening the Bamboo scene, moving the native player, focusing the moving herbalist's `问路` anchor, and displaying the canonical narrative receipt. The capture harness starts Main at a fixed Bamboo tile state to keep the short recording deterministic; the player movement and E dispatch use the native controller and Main signal path. `main_receipt.png` is a verified frame from that MP4. This is automated evidence, not a human playtest or a full menu-to-town tour.

No new raster assets were generated in SF-05. The scene reuses existing PixelLab-produced Bamboo district/environment art, sprites, map props, pavilion, and furniture. The interaction itself is catalog-bound. The Godot instancing reference is [Creating instances — Godot Engine](https://docs.godotengine.org/en/stable/getting_started/step_by_step/instancing.html).

## Remaining

The same-view comparison against the retired renderer, broader pending success/failure/cancel/expiry/screen-switch tests, native reuse on the four other legacy templates, detailed interiors/furniture interactions across the wider game, export, and human playtest remain open. SF-06 later brought Stone Buddha Cliff onto the native host. The isolated SF-03 preview recording and the Main-route SF-05 recording cover different test surfaces.
