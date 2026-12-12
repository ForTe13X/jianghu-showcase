# Town scene instancing TS-01 — explicit World boundary

Date: 2026-09-28  
Project: `D:/Documents/Dev/jianghu-standalone-20260924`  
Status: TS-01 is a completed historical slice and has been extended by [TS-02](TOWN_SCENE_INSTANCING_TS02_2026-09-28.md); wider Town conversion remains active.

## Direction

This slice applies [Godot's official scene-instancing practice](https://docs.godotengine.org/en/stable/getting_started/step_by_step/instancing.html): compose visible game elements from PackedScenes and grow from reusable parts into larger places. The six Encounter maps already use editor-visible location PackedScenes. Qinghe Town previously kept its entire view in the scripted `Control` root's custom draw callback, so no explicit scene represented the visible world.

## Changes

- `qinghe_town.tscn` now directly instances `qinghe_town_world.tscn` beneath the existing Town root. Its `World` root is a `Node2D` with nearest-neighbor filtering.
- `qinghe_town_world.gd` delegates the draw pass to the Town screen. The pure painter still reads `QingheTownLayout`, uses the same sort order and positions, and keeps game state and action logic in their previous owners.
- Town redraw requests now invalidate the `World` instance. The isolated Town tour drivers that stage presentation coordinates now target that World instance too.
- The HUD remains in its own `CanvasLayer` at layer 10.
- The Town screen test now verifies the World scene is a real `PackedScene` child and the HUD remains a separate screen-space layer.

No production art or dependencies changed for this structural slice. The reviewed PixelLab dispatch-ledger sprite and its existing Town interaction were reused for gameplay verification.

## Validation and evidence

- Town screen GUT: 54/54 tests, 1,182 assertions, exit 0. Log: `labs/standalone_qinghe/evidence/scene_instancing_sf01/town_screen_gut.log`.
- Godot 4.6.2 headless editor import: exit 0, no script parse errors. Its log also records MCP Pro v1.16.0 startup and 177 registered commands.
- Main/Town Movie Maker input tour: 697 frames, 23.233 seconds, H.264 1280x720 at 30 fps. It enters Post Station with E, walks to the ledger, shows its real E prompt and Main's read-only route quote, pushes against the existing solid furnishing cell for 21 blocked frames, returns to the door, and exits with E. The capture verifies valid state, unchanged state hash, saved-state match, and unchanged world RNG cursor.
- Three stills from the new capture show the exterior, ledger prompt and route detail. The exterior and route-detail images were inspected for framing, pixel scale, text legibility and correct redraw.

The global Codex Godot connector currently resolves to `D:/Documents/Dev/living-town/game/`, not this standalone project. No MCP editor commands were sent to that other project. Validation and Movie Maker capture used the explicit standalone Godot 4.6.2 executable; the standalone project itself has the MCP Pro plugin enabled and its project-scoped `.mcp.json` configuration.

## Remaining work

This establishes a World scene boundary while retaining Town's monolithic painter. The next Town step is to split that painter into a shared depth-sorted layer before instancing the Post Station dispatch ledger as a furnishing scene. The authored furnishing cell, collision, same-floor range gate, prompt, E action and Main authority must remain aligned. Actors, buildings, other Town furnishings and expanded scene composition still require separate migration and verification.
