# Encounter Scene Migration: SF-04 Instanced Actors and Actions

**Status:** Implemented in the standalone copy's Bamboo authoring scene and native preview. SF-05 subsequently mounts the instanced view for the live Bamboo route; catalog action authority remains in Main.

## Scene composition

This slice follows Godot's packed-scene instancing practice: visible reusable game pieces are saved as scenes and composed into the map. `components/patrol_actor.tscn` packages a patrol character visual and its presentation-only waypoint movement. Bamboo instances it three times using existing catalog values for the herbalist, district scout, and wilderness bandit. Each instance receives the existing texture, role, speed, awareness radius, patrol points, and linked action ID. The actor scene has editor warnings for missing catalog bindings and never owns rewards or encounter rules.

`components/interaction_anchor.tscn` packages each map action point with its editor marker, preview label, and a disabled Area2D range shape. Nine anchors are instances in `bamboo_pass.tscn`; their IDs, labels, kinds, actor bindings, and coordinates mirror the current Bamboo catalog. `interaction_controller.gd` owns the exact inclusive 58 px distance check and stable nearest-anchor selection. Keyboard and pointer requests pass through that resolver. The Area2D is not used as the interaction authority.

Actor-bound anchors retain their authored offset as their patrol actor moves. Patrol positions, alert tint, focus labels, camera movement, and the preview receipt are all local presentation state. The scene does not add catalog actions or mutate game state, reward/cooldown data, saves, or RNG.

## Verification and evidence

The component tests pass 3/3 with 12 assertions: exact 58 px boundary, rejection outside the range, shared keyboard/pointer validation, presentation-only patrol movement, and dynamic anchor following. The static composition test was subsequently expanded to compare every placed actor and anchor against the catalog. The current player/camera, route, layered-region, and live Encounter regressions bring the six focused suites to 29 tests and 697 assertions.

The SF-03 renderer captures show the player, the three catalog actors, district props, and the map. `bamboo_player_tour.mp4` captures the preview scene at 1280×720/30 fps and includes the visible `问路` anchor focus and the local `预览互动：问路 · 世界状态未更改` receipt. It is an automated Movie Maker capture, not human playtest evidence.

## Scope limits

At SF-04 completion the resolver was wired into the isolated native preview. SF-05 connects that view to Main for Bamboo and verifies narrative/scavenge/battle handoff and position return. Broader success/failure/cancel/expiry coverage, other encounter templates, and whole-project cleanup remain open.
