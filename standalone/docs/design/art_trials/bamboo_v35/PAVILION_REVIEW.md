# Bamboo V35 — roadside stone pavilion source review

Scope: transparent native PixelLab architecture for the standalone district replacement. This is a source-art review, not normal runtime admission or collision evidence. The original project is untouched.

## Design and action contract

The V2 integration blueprint requires native source pixels, the district's high three-quarter camera, upper-left light, a 24×36 actor ruler, and structures separate from terrain. The current district painting supplies style only. Native roof crops at `(432,0)` are references; none of their pixels are extracted into the new source.

The catalog action `explore` is `察看石亭` and describes rope wear on the pavilion columns and damaged young bamboo by the steps. Its existing district position is `(454,150)`, world `(1134,534)`. The existing northeast district obstacle is world `(1112,396,218,132)`. These canonical action coordinates are not changed by source generation. A placement and collision review must keep the approach readable; the old whole-hut rectangle does not establish correct per-column collision for an open pavilion.

## Attempt 1 — rejected

- PixelLab Pro Flash object `c84a6fcf-b224-4cfb-bfe7-11614cd3ff5c`, group `8ee452c4-0cf7-4504-b3f7-eea3e490339d`.
- Job `6fb9ba47-5513-4c94-960f-1fe895bbb673`, seed `260951`, native `256×192`, high top-down request, one direction.
- Source: `stone_pavilion_rejected_gate.png`; SHA-256 `C88C7A93A87DC22D3AFBE4ACBEE1B124F2BADE99D007003B6491C77270DC58AA`.
- Visible alpha bounds `[6,9)..[247,176)`, binary alpha `{0,255}`, 27,428 transparent pixels.
- **Reject:** the symmetric roof elevation and two tall pillars read as a ceremonial gate. The approximately 80px visible column height is excessive beside the current 24×36 actor. The image lacks a convincing diagonal roof plan and clear rear support depth.
- Muted roof/stone materials and true transparency are useful, but do not satisfy the camera and human-scale gate.
- Review images: `pavilion_rejected_gate_native_contact.png`, `pavilion_rejected_gate_ground_contact.png`.

The initial request using the full 688×384 style image failed validation before a generation job was accepted because the style image exceeded the native output canvas. The successful first attempt uses a native 256×192 crop. This was a parameter validation failure, not a generated source candidate.

## Attempt 2 — architecture candidate; raw ground rejected

The second and final allocated generation uses a native 224×160 canvas with explicit diagonal rectangular plan, visible front and right roof planes, four short supports, and a native 224×160 crop of the original roof. Job and complete prompt are saved in `PAVILION_SOURCE_2.json`.

- PixelLab Pro Flash object `eb5842c3-2915-4025-b2b7-38d6b424ff2e`, group `1da490d1-26b7-40aa-87e1-664a6f011239`.
- Job `4f8a3dc7-0ef5-4eb7-8e5a-939038f7f6f0`, seed `260952`, native `224×160`, high top-down request, one direction.
- Source: `stone_pavilion.png`; SHA-256 `E3EFCBF0AD4E025EEC04492F1FC3DEFD0D391BA434487A03CB5EA588A780428B`.
- Visible alpha bounds `[22,1)..[201,157)`, binary alpha `{0,255}`, 16,440 transparent pixels.
- **Retain as an architecture candidate:** the roof has a clear receding plane, visible rear supports and a bench. The approximately 50px visible front columns are more plausible beside the existing actor; stone blocks and a modest step give readable contact detail. Tile highlights are restrained and stone is consistent with the shaded forest palette. This is an observational native contact-sheet judgment only.
- **Raw whole PNG rejected for terrain integration:** a warm opaque soil patch remains between the columns. It brings its own ground material, which visibly interrupts the V34 floor. The reviewed native binary mask below now removes that soil while retaining the architecture and compact contact details. The raw downloaded PNG is preserved unchanged.
- The building remains front-aligned instead of the requested diagonal cottage orientation. On review, that orientation is serviceable: the receding high roof planes fit the camera, and a building may face south within the shared world. This is not by itself a rejection. Live occlusion and movement remain unverified for this source.
- Review images: `pavilion_native_contact.png`, `pavilion_ground_contact.png`; all source, style, actor and contact hashes are in `pavilion_asset_metrics.json`.

## Provisional placement for the district assembly

Use native source top-left world **`(1092,370)`**, an approximate Y-sort ground anchor **`(1204,517)`** and no scale transform as an initial composition test. The visible alpha bound would be `[1114,371)..[1293,527)`. The left step is around world `(1158,520)`, leaving the unchanged explore marker `(1134,534)` about 28px away on its southwest approach. These are hand-reviewed source-coordinate estimates, not tested collision metadata.

The old district obstacle `[1112,396,218,132]` extends beyond the new roof and blocks the apparent open interior. The development candidate should replace that broad rectangle with individually reviewed post/bench bases, preserving a clear front approach and walkable low steps. Proposed native and world rectangles are in `pavilion_placement_candidate.json`; they still require live push, entry, occlusion and exit checks. This source subtask changed no collision, actions, state or RNG.

## Native floor separation — accepted for development assembly review

`separate_pavilion_floor.py` creates `pavilion_floor_removal_mask.png` and `stone_pavilion_clean.png`. The white ownership mask removes only the hand-reviewed under-roof soil pixels; preserved polygons retain the stone posts, rear bench/legs, low front-left steps and small contact details. The native 224×160 frame and all RGB values are unchanged. The clean source passes the isolated source/ground-contact review, and is a candidate for the root district assembly. It has no normal production admission yet.

- Removed opaque soil pixels: **3,307**.
- Changed RGB pixels: **0**; changed pixels outside mask: **0**.
- Retained opaque native source pixels: **16,093**; final alpha remains binary.
- Clean PNG SHA-256: `4D85E837477396CD285F192BE3AA61AB246A6FCAAE44DA3646B484B314B2DED2`.
- Mask SHA-256: `8B63C2040A02D2AF95FF117B67D90BF34B939F9AF92850E3A0B7303279D583E6`.
- Review pair `pavilion_floor_before_after.png` shows raw and cleaned source on identical V34 ground with the actor ruler. Both the pair and final native source/contact images were visually inspected. The warm soil rectangle is removed and the common ground is visible between supports.

There were exactly two successful generation jobs. No third generation, recolor, RGB repaint or source rescale was used. The only source derivation is the recorded binary alpha ownership mask.

## Review assembly

`review_pavilion_asset.py --asset stone_pavilion_clean.png` uses integer translation and native alpha composition on the V34 common ground. The pavilion is never scaled, mirrored, tinted or repainted; its soil alpha edit is separately recorded. The existing actor atlas cell `(8,0,32,48)` is displayed with nearest filtering at its current runtime size, 24×36. The contact sheet is a scale/material review, not a claim of final world placement. Source and reference hashes are recorded separately from contact-sheet hashes.
