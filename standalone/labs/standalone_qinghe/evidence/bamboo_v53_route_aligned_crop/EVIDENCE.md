# Bamboo static camera composition crop V53

[`current_macro_crop.png`](current_macro_crop.png) is a Godot 4.6.2 Compatibility-renderer capture of the current `BambooPass` PackedScene in a fixed 640×360 world camera crop, displayed at 1280×720. The camera origin is world `(390,320)`; the existing district appears at screen `(290,64)`. The reusable encounter `PlayerActor` scene is placed at foot `(720,608)`, which appears at screen `(330,288)`.

This is a static composition review, not collision, interaction, canonical-state or gameplay evidence. V49 remains the ordinary Main-host movement recording. The crop exposed a route-design mismatch: V49's west-to-center reachability sweep travels from `(480,608)` to `(978,608)` across 499 pixels, but only 6 pixels overlap the separate road sprite alpha. The actor also crosses the dense district-edge bamboo in this view. Treat V49 as reachability coverage only; resolve the actual walkable route and its visual composition before using this crop for PixelLab terrain production.

The capture runner `capture_bamboo_v53_route_aligned_crop.gd` saves the current Godot viewport after the rendered frame. Godot MCP Pro validated the runner, loaded the full scene, saved the image, and reported zero editor errors after two compile fixes in `player_actor.gd` and `patrol_actor.gd`.

Screenshot SHA-256: `b89822cf0a778715d2c7d8ed3f682be0920c5241b92d13eb7e80181acb9c3d0c`.
