# Escort V3 gate-blend exact-scene interaction routes

Date: 2026-10-04. Two separate staged Escort tile runs mounted the exact [opt-in gate-blend PackedScene](escort_region_whole_candidate_v3_gate_blend.tscn) through Main's existing tile-specific map override. Both use ordinary movement and E input, confirm the mounted scene path and `RoadContactV3`, and record gameplay with Godot Movie Maker. They extend the [south-route result](GATE_BLEND_V3_REVIEW.md) to the east and west branches. They do not constitute a natural Town→Escort arrival, cold Continue, whole-map collision proof or visual admission to normal Escort.

## East milestone: narrative action

The [east driver](capture_escort_east_clue_v3_gate_blend.gd) inherits the established milestone route, uses a separate save directory, and requires the exact V3 candidate and instanced milestone before and after E. It traveled from the gate over 29 baked east Bézier samples to foot `(1530.355, 263.6214)`, pressed E, checked the exact catalog `trail_clue` detail, verified unchanged canonical state hash and world RNG cursors for approach/narrative, and confirmed the candidate persisted after Encounter refresh. Godot exited 0; stderr is empty and stdout has no `ERROR:` or `SCRIPT ERROR`.

[The H.264 gameplay clip](escort_v3_gate_blend_east_clue.mp4) is 730 frames, 1280×720 at 60 FPS, 12.166667 seconds, SHA-256 `927E9BA8AC6386E32142BEA8425BDFFEA426909E91FCDE054666CBACE29D799D`. Its [stdout receipt](escort_v3_gate_blend_east_clue.stdout.log) records the input and checks. Native frames show the [farm fork at 4 s](escort_v3_gate_blend_east_clue_4s.png), [field route at 8 s](escort_v3_gate_blend_east_clue_8s.png), and [milestone narrative at 11 s](escort_v3_gate_blend_east_clue_11s.png). The field beds and farm props remain sharper than the surrounding landscape.

## West wagon: forage action

The [west driver](capture_escort_west_forage_v3_gate_blend.gd) requires the exact V3 candidate and the wagon's texture/collision footprint before and after E. Its inherited route traveled the gate and 19 baked west Bézier samples to foot `(485.7448, 849.835)`, pressed E at `wild_forage`, verified a visible resource receipt, valid changed canonical state, advanced tile cooldown, matching saved state, and the remounted wagon. Approach movement left state hash and world RNG cursors unchanged. The earlier V10 driver received a configurable save directory with the same V10 default; this trial uses its own `user://escort_v3_gate_blend_west_forage_saves` path. Godot exited 0; stderr is empty and stdout has no `ERROR:` or `SCRIPT ERROR`.

[The H.264 gameplay clip](escort_v3_gate_blend_west_forage.mp4) is 484 frames, 1280×720 at 60 FPS, 8.066667 seconds, SHA-256 `2C6A9B6E464A1600C429019B2251BC0750751E20ED822A2B5BE2EDDDA8E6E31B`. Its [stdout receipt](escort_v3_gate_blend_west_forage.stdout.log) records the state/save checks. Native frames show the [west approach at 3 s](escort_v3_gate_blend_west_forage_3s.png), [wagon E prompt at 6 s](escort_v3_gate_blend_west_forage_6s.png), and [resource receipt at 7 s](escort_v3_gate_blend_west_forage_7s.png). The wagon is legible, but the crisp actor/tree sprites against the softer forest painting still need a shared pixel-scale treatment.

## Scope remaining

The exact V3 candidate now has one round-trip south movement recording and two separate outer action recordings. The moving views expose the rear-wing band, crop/ground scale mismatch and overlaid forest/road material contacts. Patrol Battle, yard actions, full collision coverage, cold Continue, natural arrival and export playback on this exact V3 scene remain unverified. Normal Escort stays on its existing scene.
