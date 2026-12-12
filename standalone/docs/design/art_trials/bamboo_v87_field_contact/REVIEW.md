# Bamboo V87 field and shared-road contact

**Verdict:** bounded **pass** for the opt-in east-field contact and `field_forage` route; **hold** for normal-map promotion and wider Bamboo art approval. The moved field, its existing collider, and a short same-material Bézier gate spur make a readable connection with the shared road. The former east shoulder blockage is gone in live physics and ordinary movement. Three preexisting outer district shoulder hits remain outside this local fix. This is separate from the rejected `bamboo_v87_imagegen_road` material study. The normal `bamboo_pass.tscn`, approved sprites, established route curves, nine catalog action anchors, Main, save, and RNG code are unchanged.

## Layout hypothesis

The V86 live `12×6` foot-shape audit found 15 east-branch shoulder hits on `Props/_TextureRect_10/Body`, all at the field fence near world x≈1697–1807, y≈474–501. It also found three outer district hits and no blocked route centers. V80 had moved the field sprite and its unchanged collider 16 px south to `(1774,526.56)`. V87 moves that same `WorldProp` instance 32 px north to `(1774,494.56)`, carrying art and collision together. Its collider becomes x=1694..1854, y=328..464. The unchanged 192×192 field sprite becomes x=1678..1870, y=316..508. The house painting ends near y=320 and the east road center runs near y=510–523 at the field gate, so the trial aims to connect those painted edges without moving the verified Bézier corridor or `field_forage` anchor `(1774,518)`.

The [static prediction](layout_prediction_v87.json) replays all 1,386 V86 query centers and offsets against the shifted rectangle. It predicts zero east-field hits, versus the 15 live V86 east hits. This is a rectangle calculation only; it is **not** a replacement for live Godot physics or ordinary movement.

## Evidence gate and result

1. Run `capture_shoulder_audit_v87.tscn` under Godot 4.6.2 Compatibility and compare all route offsets with V86. Its output must show zero center and east-field shoulder hits, no new blockers elsewhere, all nine action anchors, and unchanged canonical state/RNG.
2. Render aligned V85/V87 east-contact and V87 whole-map screenshots. Review whether the raised field fence, farmhouse apron and shared road actually meet at native gameplay scale, and whether a character on the formerly blocked shoulder is legible without passing through visible fence art.
3. Only if geometry and static presentation pass, run the short Main-host `capture_east_route_v87.tscn` ordinary-input approach, shoulder step, field-gate return and `field_forage` E action. Check receipt, cooldown, live/save equality and candidate remount. Convert the Movie Maker output to H.264 MP4 and inspect decoded frames.

All three checks ran in native Godot and passed within their stated scope:

- [Live shoulder audit](shoulder_audit_v87.json), [log](shoulder_audit_v87_final.log), and [former blocked shoulder pose](east_shoulder_pose_v87.png): 1,386 `12×6` foot-shape queries along five baked routes at offsets −36, −24, −12, 0, 12, 24, and 36 px. All 198 route centers were clear. The east branch had **0/70 hits at every offset**, compared with 15 east-field hits in V86. The three remaining hits are at the district's ±36 px outer shoulder (`DistrictBlockers/Base_01` and `Base_02`), as in V86. All nine action anchor IDs were present; canonical state and world RNG were unchanged by this geometry audit.
- [Aligned V85 baseline](east_contact_v85_baseline.png), [V87 east contact](east_contact_v87.png), and [whole-map view](macro_v87.png): the V85 fence and hay bales sat on the road shoulder. V87 exposes a walkable painted shoulder and joins the field gate to the road. The whole-map road network and forest masses remain legible. A short dark, fairly straight looking gate stub and repeated road/grass texture remain visible at this scale.
- [Short gameplay MP4](east_route_v87.mp4), [route log](east_route_v87.log), [walked shoulder](east_route_shoulder_v87.png), and [E-action receipt](field_receipt_v87.png): a Main-host staged World→Bamboo run followed 40 ordinary-input samples to the east-field approach, walked onto the formerly blocked shoulder at foot `(1737.689,499.594)`, returned to the field gate, and pressed E. The script checked `field_forage` resource/cooldown and live/save equality, then remounted the candidate and confirmed all nine anchors. The native Godot Movie Maker recording was converted to H.264 MP4 and decoded for frame inspection: 1280×720, 60 fps, 553 frames, 9.2167 s. No `ERROR:` or `SCRIPT ERROR` appeared in the runtime capture or audit logs.

The H.264 MP4 SHA-256 is `C6513E85F072FBF7631B55C0FD9D4136665F13710327A1CF2F07969537F3BA4D`.

## Limits and next gate

This is one local macro layout correction plus one action route. The 1,386 shape placements are sampled corridor checks, not a continuous swept-player proof or complete map collision audit. The route begins from a staged save in Main, not natural Town travel; it checks the field action only, not an end-to-end nine-action tour or cold Continue. The district's three outer hits need separate layout work. The short gate spur, repeated shared-road material, broad grass cover, and mixed house/field style still need an art pass before production promotion. No PixelLab or ImageGen assets were added in this layout-only trial.

A headless editor import exited 0 and started Godot MCP Pro 1.16.0, but its UI emitted popup-parent errors; direct MCP connection could not bind occupied ports 6505–6509. Native runtime scenes and screenshots ran through the Godot CLI. This review claims their observed results, not a clean MCP session or an error-free editor import.
