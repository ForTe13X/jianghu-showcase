# Qinghe street and teahouse slice

Standalone playable art and interaction blueprint, 2026-09-24. The source project's 640x360 native camera and 24x36 actor scale are retained. This slice uses a 1024x600 street with three landmarks on its north edge and an indoor 640x360 teahouse. It is a presentation prototype inside the copied project; it does not change the original game's save, economy, combat, or world state.

## Composition

- The teahouse, clinic, and wine shop face a broad east-west stone lane. A south footpath keeps the street open. The actor starts opposite the clinic, with the teahouse to the west and wine shop to the east.
- New PixelLab tea-cart and herb-display objects occupy distinct street pockets; existing PixelLab trees, buildings, actors, and furniture establish the shared high three-quarter view.
- Keep the cart, doorway, clinic rack, notice board, and teahouse furnishings readable at 1:1 source pixels. Do not slice planning art into runtime assets.

## Interaction contract

WASD/arrows move; E interacts with the nearest indicated object. Teahouse door changes to an interior with tea table, counter, innkeeper, and exit. Street cart serves tea; clinic herb rack provides a healing herb; notice board reveals a route clue; wine shop offers a conversation. Furniture blocks movement at its base. All interaction and inventory changes are local to this slice.

## Evidence gate

Capture a clean exterior screenshot, an interior screenshot after entering, and an MP4 that shows movement and at least two distinct interactions. Retain the PixelLab object IDs, PNG hashes, and any visual limitations in the evidence note.

## Canonical transfer: west-road notice board

The copied game's Qinghe street already has a solid 2x1 notice-board footprint at `(43,21)`. A native 48x64 PixelLab board replaces that atlas sprite without changing the road, buildings or collision. Standing beside it focuses a read action; E opens a read-only notice using Main's validated west-gate target name. The prototype's local `CLUE YES` flag is not copied into canonical state: the actual Bamboo Pass trail clue remains an encounter-region interaction. The board gives a route hint and directs the player to the west gate for the current travel quote.
