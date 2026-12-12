# Cliff south ground context sample and ownership plan, V24–V27

2026-10-02. **Status:** art sample and planning overlay. V19 remains the playable opt-in candidate; the normal Cliff map is unchanged.

## Context sample

PixelLab Pro Flash inpaint rejected a 512×512 screenshot crop because its accepted size tops out at 256×256. V24 therefore used a **256×256 physical capture crop** at pixels `(608,464)..(864,720)` of the aligned V19 south camera, with an irregular white mask below the protected upper ground. The Godot project renders a 640×360 logical viewport at 1280×720 physical output, so this crop maps to only **128×128 logical/world pixels** at `x=1234..1362`, `y=952..1080`. It is a scree-shoulder sample, not the tested south route. Calling it native-size art in earlier notes was incorrect.

PixelLab job `9a6d1f19-dce8-4cbc-88c5-ad303df4cc82` returned a blue-gray irregular slate/gravel ground. Exact RGBA comparison against `cliff_south_context_v24.png` found **52,047 changed white-mask pixels and zero changed black-mask pixels**. The raw result has lower mean RGB over the mask than the original `(37.6,60.4,71.8)` versus `(45.2,71.3,82.7)`.

V25 instances a feathered cutout at half world scale in a separate `cliff_region_ground_v25.tscn`. The native Godot render shows varied stones but a dark bounded patch; its generated detail is also finer than the 1:1 district art because the source was a physical capture crop. V26 adds the measured per-channel mean difference `(8,11,11)` and widens the edge feather. Its aligned render reduces contrast but the patch boundary remains apparent. Godot MCP Pro opened `cliff_region_ground_v26.tscn` and confirmed the `CliffSouthInpaintOverlayV26` PackedScene child alongside the existing route, ledge material, collision and action nodes. V25/V26 have no movement or action evidence and are **not admitted** as runtime art.

## Whole-shelf ownership

`CLIFF_SOUTH_GROUND_BLUEPRINT_V27.png` overlays the whole V19 capture in 2048×1152 world coordinates. It assigns the west shelf to worn stone, the stair-to-south landing to mixed worn stone, and the eastern/forward shoulder to smaller scree. Yellow lines represent the existing tested Bézier corridors; white rings reserve the outcrop and lantern contact. The overlapping zone borders are intentional planning space, not final alpha masks.

Next: author the south landing and scree shoulder as neighboring 256 px contextual sections at the same pixel density, with the route corridor and the landmark contacts visible in source context. Review the combined normal Godot camera across the seam and front edge; then repeat movement/E and collision probes on the same final candidate. Do not tile the V24 sample or mount V26 alone.

## Evidence

| File | SHA-256 |
| --- | --- |
| `cliff_south_context_v24.png` | `717D813B5CA5C42C09436932DAC5AD5957EA7C296A6128529D27D9CC9B421C7E` |
| `cliff_south_context_mask_v24.png` | `FFE6B7896A9BD091A91E7CE0EA32D67C708CC9DC41BF31E9407B9CD62C8B04F1` |
| `cliff_south_inpaint_v24_raw.png` | `54921D1EF5EC2A9E6BE457296C665EF0A07A0A47B6B6B0D018B9ABED42B6D92D` |
| `cliff_ground_v26_south.png` | `A5ED1E9E14740119CF5DC815F3FD089BACFF3846DB1272DFA575F2C3CA766DD9` |
| `CLIFF_SOUTH_GROUND_BLUEPRINT_V27.png` | `EBE1D5792104EBE9B2866BEA6D9DA5AB4009CFA33935A15445B53E275820C728` |

The eight-frame V25/V26 AVI files are static-camera inspection clips, **not gameplay recordings**. Existing V19 gameplay MP4 evidence remains valid only for V19.
