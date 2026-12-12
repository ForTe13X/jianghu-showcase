# Escort V27–V28: dedicated forest background trial

Date: 2026-10-03. Standalone opt-in scenes only. The normal Escort scene, approved courtyard painting, action anchors, collision, state and RNG code are unchanged. PixelLab was not called.

## Source and composition

Built-in ImageGen produced [a background-only forest painting](escort_imagegen_background_only_v27.png), 1678×937 RGB, SHA-256 `1E0FB239B52D271D3DA736C2380AD57643529EAE244D0C76F33DF0E4BC1B9243`. The approved 688×384 courtyard and V22 Godot north capture were supplied only as palette, angle and scale references. The request specified opaque, edge-to-edge damp forest and understory, dark olive/gray-green pixel clusters, a denser left side and lighter right side, with **no** architecture, actors, props, roads, sky, text or transparent holes. This is a distinct background asset, not an edited production source.

`escort_region_candidate_v27.tscn` inherits the V26 masked composition and swaps the prior whole-scene reinterpretation for that dedicated bitmap at the exact 688×384 pilot scale. `escort_region_candidate_v28.tscn` inherits V27 and raises the pilot 44 world pixels from `(680,384)` to `(680,340)` to test the exposed horizontal brown strip. Both retain the [binary architecture protection matte](ESCORT_NORTH_ROOF_MATTE_REVIEW.md). The approved courtyard PNG remains SHA-256 `FDAD80670254CC301A31C37805BCA741BEB08B69A6E6BE4044F6DCDD7F857782`.

## Native evidence

| Candidate | 1280×720 north camera | Whole map | Visual result |
| --- | --- | --- | --- |
| V27 | [north](escort_macro_candidate_v27_north.png), SHA-256 `7A60990C4EEA9BC3E4D49786BEC72C035FBF06E862B49D44029A303D598B8809` | [full](escort_macro_candidate_v27_full.png), SHA-256 `0616362A5BC000DCE67A950E0018A74F14654382D05148DF086EA91E6E65F185` | The independent forest removes ImageGen's redrawn courtyard, but a straight brown band remains above the high roof and pale gaps survive beside it. |
| V28 | [north](escort_macro_candidate_v28_north.png), SHA-256 `A0B7D6B5A44DD826F6CF0EB872BC16A914273411EAF9C8A622D1D48683CED6F3` | [full](escort_macro_candidate_v28_full.png), SHA-256 `558A2355FBD6B4E9C43BD5C93C9C72C4391E1B6C85C10532A8C15599BF6030A1` | Raising the underlay covers much of the brown band; pale rectangular sky beside and above the clipped center roof remains. The generated forest is softer and differently scaled than the surrounding native trees. |

Each PNG is an extracted frame from its eight-frame Godot 4.6.2 Movie Maker AVI at 60 FPS. The four capture processes exited 0, and `v27_capture_*.log` / `v28_capture_*.log` contain no `ERROR:` or `SCRIPT ERROR`. Godot MCP Pro opened V27, saw the inherited forest and new pilot background nodes, and returned zero current editor errors. Read-only RGB comparison to the aligned V19 north capture found zero changed pixels in protected central screen rectangle `(350,420)..(930,700)` for both V27 and V28. That sample is not a whole-mask equality proof.

## Verdict

**Reject V27 and V28 for normal-map admission.** V28 improves one horizontal contact but does not resolve the clipped roof/sky silhouette, nor match native-scale forest material at the neighboring edges. The required correction is a roof-cap and side-gap art composition authored to the protected matte and its 2048×1152 world context; moving the same backdrop again would not address it. Keep the matte as a useful protection contract and V19 as the ground diagnostic. These failed visual trials received no gameplay recording, and normal Escort remains unchanged.
