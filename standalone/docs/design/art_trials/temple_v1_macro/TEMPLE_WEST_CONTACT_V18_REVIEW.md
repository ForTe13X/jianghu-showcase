# Temple west contact and courtyard feather V17–V18 — 2026-09-30

## Bounded PixelLab repair

V16 left bare ground between the PixelLab west-wing foundation and the painted courtyard. An exact native 256×256 crop of the V16 Godot still supplied context. An irregular 3,120-pixel mask targeted only the ground wedge; PixelLab inpaint changed 3,094 mask pixels and zero pixels outside the mask. The raw result was reduced to a transparent overlay with alpha exactly equal to the mask and instanced at world `(704,458)` as `WestContact`. Source/job IDs, crop, seed and hashes are in `SOURCE_ASSETS.md`.

V17's native and whole-site stills showed a short strip of broken paving and stones between wing and courtyard. The 251-frame Main-host `talk` recording reached the live storyteller anchor by ordinary movement, pressed E, received the exact catalog narrative, and showed both east/west contact layers after Main's receipt refresh. State hash and named world RNG cursors were unchanged. Its moving frame exposed a sharp brown triangular wedge that the centered static view hid, so V17 is not accepted as a finished transition.

V18 inherits V17 and hides the hard-cut `CourtyardPiece`, replacing it with the 36px feathered `CourtyardFeather` PackedScene previously tested alone in V13. The combination was separately rendered and recorded. The V18 moving receipt frame shows a softer west transition and a softer east courtyard edge, while a broad brown wedge remains visible below the storyteller. The native and whole-site stills were also inspected. V18 is the preferred opt-in composition for this trial, not normal-map art admission.

Godot MCP Pro opened the full V18 candidate and reported separate hall, two wings, two contact overlays, courtyard feather, road, understory and Props children. It retains the canonical actors, blockers and anchors inherited from the normal Temple map. The normal map itself was not edited.

## Gameplay evidence and limits

The V18 Main-host H.264 Movie Maker capture is 251 frames at 1280×720/60fps (4.18 seconds). It reaches foot `(896.337,622.5706)` near the west wing and existing `talk` anchor, uses ordinary E input, receives the exact catalog detail, and retains both contact overlays after refresh. Pre/post canonical state hash and named world RNG cursors match. The inspected post-action frame shows the remaining brown wedge; the capture proves the action and refresh path, not polished ground contact or all building collision.

- V17 native still `temple_site_native_v17.png`: SHA-256 `BED721A5CAE619F6FAE5152EB6820D8BA6FC03315B175F26D0D4CE233ADFBB10`.
- V18 native still `temple_site_native_v18.png`: SHA-256 `9FEAF87C020AD2C31A9A8E2301A73B4DC79301FF7A6AF596E5EA2F6F6EEDF3CD`.
- V18 whole-site still `temple_site_preview_v18.png`: SHA-256 `0CADC86286E519469A2B7930E841E39A496042C05DF9F1FDBBBB91FBCE6AA912`.
- V17 `talk` MP4: SHA-256 `BCB245495D7BD66CE27272AC30BC9BF7EF2165BF38495E26B61C5D4ECE069805`.
- V18 `talk` MP4: SHA-256 `83474EDD67ECA259187C3B1C4B3E72E82CF35156DE9E1D6CDBAF2DE726794B86`.
- V18 complete PackedScene: SHA-256 `DD125806FDBC762AEA434301BBF49897920D8D31E3BDB2A2760EA95795C444AB`.

Remaining work includes the visible west wedge, repeated woodland/forest forms, Temple floor-to-road material contact, remaining actions and save/Continue. All V18 work stays in the standalone opt-in candidate.
