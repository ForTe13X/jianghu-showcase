# Temple main hall PixelLab trial V6–V10 — 2026-09-30

## Asset and composition

One 340×192 native transparent main hall was generated with PixelLab Pro from an exact 340×192 crop of the established Temple painting. The prompt retained its blue-gray broken tiled roof, timber rafters, red-brown columns, three entry bays and shallow stone platform while omitting sky, people, trees, gravestones and loose props. PixelLab returned a single image with alpha bounds (16,6)..(321,190). Source IDs, seed, sizes and hashes are in `SOURCE_ASSETS.md`.

`temple_main_hall_pro_v6.tscn` instantiates the new PNG at world `(854,384)`. V6 exposed gaps where the old hall painting had also supplied connector walls. V7's full old-hall underlay hid the gaps but retained duplicate architecture; V8's fixed-width strips were too narrow. V9 instead uses a separate `HallContext` scene that samples the original source only outside the new hall's per-row opaque span. Full-region `temple_site_preview_v9.png` and native-camera `temple_site_native_v9.png` were inspected. The roof, doors and platform read at player scale, and the side walls join more coherently. The context still contains source-image wall pixels, so this is not a fully repainted district.

`temple_runtime_candidate_v9.tscn` is a complete opt-in native map PackedScene. Its root inherits the original Temple map, retains the canonical Spawn, Props, blocker bodies and seven action anchors, and adds separate woodland, understory, Bézier road, forest, west/east wing, courtyard, hall context and new hall instances. Godot MCP Pro opened the scene and reported these direct children. The normal `ruined_temple.tscn` and the approved master PNG were not modified.

## Main-host action and refresh

The V9 movement capture first mounted its art after the native view loaded. It reached the existing forecourt `explore` anchor by ordinary input and pressed E; Main returned the catalog narrative with no state or world RNG change. The receipt refresh rebuilt the default map, exposing a lifecycle problem in that trial.

V10 adds an optional, tile-keyed PackedScene override owned by Main and passed as view context. With no override, the existing map selection remains the default. The V10 driver registers the complete candidate map before entering the Temple. A new 177-frame, 1280×720/60fps H.264 Movie Maker recording `temple_hall_explore_v10.mp4` shows the hall before E and still present after Main's narrative refresh. The driver checks the refreshed map has `MainHallPro`, hides the rectangular backdrop, receives the exact catalog narrative, and keeps the canonical state hash and named world RNG cursors unchanged. It reached foot `(1015.391,555.9421)` before E. The post-action frame was visually inspected.

Focused regressions after the shared hook: `test_encounter_tile_screen.gd` passed 24/24 with 1,001 assertions; `test_skeleton_main.gd` passed 191/191 with 1,760 assertions. Godot MCP Pro compiled `main.gd`, `bamboo_movement_preview.gd` and the V10 driver. Logs sit beside this review.

## Evidence and limits

- New hall PNG SHA-256: `631B04A790BA419172B676C460EEB7360D99222EEB0284997C22821F404041C6`.
- Complete candidate map SHA-256: `F69300D820E125C0C258782C05A56FBB29D656C600D952643C753FF5A6C4B920`.
- Native still `temple_site_native_v9.png`: SHA-256 `144F8367397156B25BD17994EA9C8A6FDE6138FD7E8B476D54A7CDE79D369471`.
- V10 MP4: SHA-256 `B53FBF143C6C15C5B2F25C8B85BC08DF186AA02058130B7A97344201CDA946E4`.

This proves the recorded movement, catalog narrative, visual persistence and default-path regressions. It does not prove all Temple actions, battle return, save/Continue, side-wing quality, forest variation or full-game acceptance. The new hall remains an opt-in art candidate while the surrounding architecture and ground are unfinished.
