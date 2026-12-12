# Bamboo south approach art V2 — layout review

Status: **rejected for normal runtime integration; retained as a visual study** (2026-09-29).

The curved route is collision-clear and the normal Main-host tour reached all 45 scripted targets, returned through the west loop, and displayed the catalog herbalist E narrative. The canonical state and world RNG cursors stayed unchanged. Those results establish movement and interaction reachability only.

Native gameplay frames show the 11px dirt stroke running through broad repetitive ground, crossing older vertical road strokes without forming a clear junction, and ending at the detailed district edge without a coherent shoulder or ground transition. This reproduces the awkward macro layout seen in the earlier west connector candidate. V2 is therefore removed from `bamboo_pass.tscn`; its art, scene, driver, capture and screenshots remain available for comparison. The verified collision route can guide a later road-aligned layout, but it does not authorize the current artwork.

The next layout pass should map the full 2048×1152 ground, road network, district boundary, biome masses, blocker footprints and canonical interaction approaches in one coordinate space. Establish where the loop joins the existing district trail and how it ties into the north–south spine before painting any new connector. Review a whole-map plan and moving 640×360 camera frames at each seam. Then build the terrain and road as shared authored layers or reusable PackedScenes, preserving Main as state/RNG/save authority. Resume small props only after the full route and biome blocks read as one continuous space.

## Capture evidence

- [Gameplay recording](south_approach_art_v2.mp4): Godot Movie Maker, 965 frames, H.264, 1280×720, 30 fps, 32.17 seconds. The capture log records all 45 waypoints and the final E receipt.
- [West connector](west_connector.png), [south bend](south_bend.png), [district join and interaction](district_join.png), and [herbalist E receipt](herbalist_e_receipt.png) are extracted from that recording.
- The geometry/collision run is separately documented in [route V2 evidence](../bamboo_south_approach_v2/EVIDENCE.md).
- This is a recorded visual review of the candidate. It is not production-art acceptance, full-map completion, or a full-project regression result.
