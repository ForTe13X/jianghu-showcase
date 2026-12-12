# Temple–Blackwind Journey art provenance

2026-10-03. This is an opt-in art trial in the standalone project. PixelLab usage was exhausted, so the two art passes used the built-in ImageGen asset factory. The original outputs remain at their generated-images paths; these copies retain source detail for review. No planning guide is used at runtime.

| Artifact | Role | SHA-256 |
| --- | --- | --- |
| [ImageGen first source](imagegen_source_2143x734.png) | Initial left woodland / right palisade composition; rejected because its distant horizon makes the 32-pixel caravan too small at the native Journey camera | `0D5228F58969D9D6027464CBE53587DF25C8F0060D1DCC6C4CBB7870A0D0417C` |
| [ImageGen edited source](imagegen_source_v2_2142x734.png) | Same landmarks in a close high three-quarter map projection | `F0508521FBF9C0EF7E817787D1DEAC2E5A610637FF4065D7827F739A7080A2E9` |
| [608×208 candidate](journey_temple_blackwind_nearest_608x208_v2.png) | Opaque game-scale panel used by the opt-in overlay | `89AD3E3A31D4364B4DAFE3E5E9A58879FDC3E6FCF2DB5097C80E77AFD202FF9D` |

The first prompt specified a 608:208 panorama, a single clear packed-earth Bézier road, dense ruined-temple woodland at left, rocky foothill transition, and Blackwind palisade at right, with no caravan, characters, UI, text, or border. The edit used that first image as composition input and the accepted [Bamboo–Escort panel](../../../../labs/skeleton_lab/assets/journey/qinghe_bamboo_escort_midpoint_608x208.png) as a style/projection/scale reference. It removed the distant mountain horizon and moved forest, ruin and palisade details into the same close game-map camera. The edit prompt explicitly asked for a clear 38–42-pixel road and no props in the cart lane. The source images themselves show a variable-width road; the numeric width is an art target, not a measured property or a gameplay collision rule.

The final panel was made with FFmpeg `scale=608:208:flags=neighbor` from the edited source. The opt-in [PackedScene](journey_paint_overlay_v1.tscn) selected only disclosed Ruined Temple ↔ Blackwind Foothill contexts, mirrored the panel on the return direction and drew the existing 32×32 caravan separately along three cubic Bézier segments. The subsequent normal integration copies that exact panel to `labs/skeleton_lab/assets/journey/` and instances a production paint layer in `journey_screen.tscn`. The art layer does not change travel offers, arrival effects, save state or RNG. See [review and normal gameplay evidence](REVIEW.md).
