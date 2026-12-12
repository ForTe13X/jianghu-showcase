# Town scene instancing TS-06: street and market props

Date: 2026-09-28  
Project: standalone copy at `D:/Documents/Dev/jianghu-standalone-20260924`  
Acceptance: keep authored geometry and canonical actions in their existing authorities; render exterior scenery and market goods as editor-visible reusable scenes.

## Change

`qinghe_town_prop.tscn` now provides the shared exterior prop structure: root `Node2D`, contact-shadow child, and `ArtAnchor/Sprite2D`. `qinghe_town_prop.gd` configures the existing PixelLab texture, atlas region, destination rectangle and authored mirroring. Its root sort point comes from the same descriptor that previously fed Town's painter. The art descriptor covers houses, stalls, tea carts, decor, trees, yard objects, boats and street props. Market goods use the same scene component and their existing PixelLab cluster.

`QingheTownWorld` selects this scene for the current authored scenery and market records. `QingheTown` supplies the existing market anchor. No layout, reach radius, solid cell, focus gate, input mapping, resource pool, Main handler, save state or RNG ownership moved into a visual instance. Scene tests cover every authored scenery kind, market goods, valid textures and atlas regions.

## Verification

- Town screen: 54/54 tests, 1,413 assertions.
- Town density: 15/15 tests, 1,055 assertions.
- Town living actions: 37/37 tests, 1,409 assertions.
- Full unit suite: 3,171/3,171 tests, 98,508 assertions, 106 scripts; process exit 0.
- Godot 4.6.2 editor import completed; MCP Pro 1.16.0 started and registered 177 commands.
- Main/Town post station route tour: 697 frames, 1280×720, 30 fps. Real movement, doorway E, ledger focus, blocked solid-cell boundary, Main-owned route detail, and return E are exercised. State and saved state stay valid and equal; live world RNG is unchanged.
- Market goods route: 493 frames, 1280×720, 60 fps source encoded to H.264 MP4. Driver stages only the transient actor, approaches through Town's presentation movement and sends E through Town's normal input handler. Log confirms market context, enabled scavenge, changed state and a valid save matching runtime.
- Screenshot diff against TS-05: ledger prompt and route detail are pixel-identical. Exterior mean absolute RGB deltas are 0.3333, 0.3037 and 0.3430 per channel; about 27% of pixels differ, generally by one or two levels. The scene is visually aligned, but the exterior is not numerically pixel-identical.

Evidence files, run logs and SHA-256 manifest are in `labs/standalone_qinghe/evidence/scene_instancing_sf06/`. The market interaction is a local scavenge/save proof; it does not establish continuous play from the town spawn or a trading economy.

## Next slice

Continue with the remaining authored non-enterable house structures and street composition, then deepen the relevant actor scene components while preserving Town layout and Main/game-state authorities. Keep the full project reimplementation open; TS-06 covers one reusable visual category rather than the complete project plan.
