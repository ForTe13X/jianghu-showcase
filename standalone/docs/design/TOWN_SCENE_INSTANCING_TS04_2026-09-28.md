# Town scene instancing TS-04 — reusable site shell

Date: 2026-09-28  
Project: `D:/Documents/Dev/jianghu-standalone-20260924`  
Status: the active interior cutaway is composed from an instanced site scene with separate floor and architecture layers. Existing gameplay authorities and all authored geometry remain in their established sources.

## Changes

- Added reusable `qinghe_town_site.tscn`. It holds a site projection and contains named `Floor` and `Architecture` drawing children. `QingheTownArt` now exposes these as separate pure render methods; the existing `draw_interior()` preserves their former call order.
- `QingheTownWorld` updates the site scene from a validated Town projection. The scene resolves its `site_id` back through `QingheTownLayout` and rejects a floor the site does not admit.
- Removed the selected interior's combined cutaway call from the Town backdrop painter. The shell scene draws after the street backdrop and before the shared Y-sorted props/actors; the focus/label/dimming overlay stays on top.
- Added coverage for the reusable scene's location in the tree, outdoor visibility, active Post Station configuration, every authored building/floor pair, and invalid-floor rejection.
- No art or dependency changes were needed. The scene reuses the existing PixelLab floor/furnishing assets and handcrafted layout data.

## Verification and evidence

- Focused Town suites: screen 54/54 (1,219 assertions), density 15/15 (1,055), living actions 37/37 (1,409). Total 106/106 and 3,683 assertions.
- Full project unit suite: **3,171/3,171 tests, 98,314 assertions** across 106 scripts; all passed.
- Headless Godot 4.6.2 editor import completed without parse errors and reported Godot MCP Pro 1.16.0 with 177 registered commands.
- Normal Main/Town input recording: 697 frames, 23.233 seconds, H.264 1280x720 at 30fps. It verifies E entry/exit, ledger contact prompt, solid-cell blocking, Main-owned route detail and no change to state hash, saved state or world RNG.
- Exterior, ledger prompt and route detail stills are pixel-identical to the prior capture. The exterior screenshot is visually inspected; ledger prompt and route quote remain visible and legible. Capture is automated and is not human playtesting.

The MP4, three stills, GUT logs, editor import log and SHA-256 manifest are under `labs/standalone_qinghe/evidence/scene_instancing_sf04/`.

## Limits and next work

The site scene owns its visual floor/architecture composition only. Town and `QingheTownLayout` still own entry/exit/stair transitions, solid geometry, local movement, NPC/action projection, and player state. Exterior facades are still painter-backed `TownDepthVisual` instances. Next, turn each exterior enterable facade into a composed building scene with a `Sprite2D`, contact shadow and porch child, preserving texture dimensions, authored footprint and depth ordering. Then continue the plan's wider reimplementation work.

Godot MCP Pro was verified on the standalone copy through its editor plugin import log. The global connector and MCP CLI still resolve to `D:/Documents/Dev/living-town/game/`, so they were not used to issue commands to that unrelated project.
