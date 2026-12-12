# Bamboo → Temple Journey midpoint V1

The current `journey_screen.gd` uses a painted 608×208 Bamboo/Town scene only for that disclosed pair. Bamboo → Temple falls back to a 38×13 procedural grid: bamboo green on the left, ruin brown on the right, three drawn road strokes and sparse repeated marks. The New Game-to-Temple recording makes this mismatch visible between the authored world atlas and the composed Temple encounter.

## Native composition contract

- Canvas: 608×208 at the Journey screen's existing `MAP_RECT` `(16,72)..(624,280)`; no resizing or new UI geometry.
- Keep one uninterrupted 36px clear road core centered near local y=105, crossing both horizontal edges. The caravan remains a separate overlay and may observe only the painted-road y rows 5–7.
- Left ecology is the Bamboo road's ochre soil and bamboo; right ecology transitions irregularly into the approved Temple's muted woodland, stones and ferns. Large forest patches must frame the corridor without closing it.
- The Temple art appears only when both source and target are disclosed Bamboo/Temple neighbors. Reverse travel mirrors the same candidate. Unknown destinations retain the procedural fallback and existing redaction.
- This is presentation only: Journey button signals, TravelOffer, state/RNG, input and save ownership remain with Main. If the painted road fails road alignment, native pixel scale or forest/road boundary review, retain it as a trial and leave normal runtime unchanged.

PixelLab Pro job `783557cc-e79d-4ee5-a6c8-bfcde157c7aa` (seed 2761) used the native canvas. Its two references were the accepted `qinghe_bamboo_midpoint_608x208.png` for road geometry and `temple_forest_style_128.png` for the Temple palette/pixel density.

## Result and acceptance

PixelLab delivered one opaque 608×208 image, gallery asset `e0911921-a268-5d86-8dfe-00154829979f`; SHA-256 `7E47870CD671EF55BB74893145EAA33E761FF34ACC7D1908CDDF5DCF9D0AF573`. `temple_midpoint_candidate_608x208.png` is the trial source, and the byte-identical production copy is `labs/skeleton_lab/assets/journey/qinghe_bamboo_temple_midpoint_608x208.png`.

The native Journey comparison is `temple_world_entry_layout_v3_frame_3_2.png` (procedural) versus `temple_world_entry_midpoint_normal_v1_frame_3_2.png` (painted). The latter has a continuous earthen road under the separate caravan, broad irregular Bamboo-to-forest change, dark pines, fallen stones and varied understory. It fills the same 608×208 rectangle without UI changes. The opt-in candidate was first captured as `temple_midpoint_candidate_v1b.mp4`; its first attempt had a missing Godot texture import and was not used for acceptance. After editor import, the candidate clip completed the same world-entry route without errors.

The production `journey_screen.gd` now selects this image for disclosed Bamboo↔Temple travel, mirrors it on the return, and keeps redacted targets on the procedural fallback. Godot MCP Pro compiled the screen. Focused Journey GUT passed 9/9 tests, 53 assertions (`temple_midpoint_journey_gut_2.log`), including selection, redaction and painted-road row limits. The normal Main-host `temple_world_entry_midpoint_normal_v1.mp4` records New Game → Town gate → Bamboo Journey → World → Temple Journey with the new art → Temple encounter → `explore` E and exact receipt; 466 frames, 7.77 seconds, 1280×720 H.264 at 60 fps, SHA-256 `964B04557AD55291F2C34EF493A0E152F02D18F376F1A00056333556A7BE496A`. The driver asserts saved arrivals, valid state, unchanged narrative state/world RNG and production Temple scene persistence. Its log exits 0.

The forward view is accepted for normal presentation. Reverse orientation has a direction/redaction test but no native screenshot review yet. The caravan's row 5–7 bounds have automated coverage, while every x-position over the painted road has not been visually sampled. This does not validate other Journey pairs, broader UI polish, or full-game acceptance.
