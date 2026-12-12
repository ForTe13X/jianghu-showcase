# Escort Yard ↔ Mass Grave Journey art provenance

2026-10-04. PixelLab usage was exhausted, so this Journey panel uses the built-in ImageGen asset factory. The reviewed candidate was copied byte-for-byte to the normal Journey art after native fixture and Main-host review. The scene blueprint remains separate from runtime art; [REVIEW.md](REVIEW.md) records the scoped admission.

| File | Role | SHA-256 |
| --- | --- | --- |
| [ImageGen source](imagegen_source_2145x733.png) | Retained 2145×733 RGB source | `FF2A649A0BA7F6A3CDEC5A0CD500994A7A9F479613368EF027453138765CBD4D` |
| [Native candidate](journey_escort_grave_608x208_v1.png) | Opaque 608×208 RGB opt-in panel | `04FD02B0DC78CFA72D23C120373AB5FAC20C66218212D9C11E8E3DFA2BE08B9B` |

[build_panel.py](build_panel.py) converts the source to RGB and applies only a deterministic nearest-neighbor resize to 608×208. The source aspect ratio is 2.9263:1; the output ratio is 2.9231:1. The caravan, UI, labels, and road interaction are separate.

ImageGen received three locally inspected references:

| Reference | Purpose | SHA-256 |
| --- | --- | --- |
| `labs/skeleton_lab/assets/journey/qinghe_bamboo_escort_midpoint_608x208.png` | Accepted Journey camera, pixel clusters, road and environmental transition | `D10BD4A30462D4CF53014EF36637808E8C9D262F9BF109C9041C01098D0AC564` |
| `labs/skeleton_lab/assets/encounter_tiles/escort_yard_wilderness_688x384.png` | Left-side Escort material and abandoned masonry | `FDAD80670254CC301A31C37805BCA741BEB08B69A6E6BE4044F6DCDD7F857782` |
| `labs/skeleton_lab/assets/encounter_tiles/mass_grave_wilderness_688x384.png` | Right-side burial wetland, roots, reeds and gravestones | `D696E9C5BCB08E93408909B1DF8DE92F1D5CFAD9F9CB1BA31CD023517F18CA9A` |

The exact ImageGen prompt was:

> Use case: stylized-concept. Asset type: a new extra-wide roughly 3:1 horizontal game Journey environment panel source for Jianghu, destined for deterministic nearest-neighbor resize to 608×208 pixels. The first attached image is an accepted Journey panel: use its close elevated three-quarter game-map camera, crisp pixel clusters, natural irregular terrain transitions, scale, edge-to-edge unobstructed ochre road and restrained detail. The second image is the Escort Yard regional painting: use its dark slate tile, broken gray masonry, abandoned carts and weathered gray-brown palette as LEFT-side environmental cues, but depict only a modest roadside ruined wall and cart wheel, not its large buildings or walled courtyard. The third image is the Mass Grave regional painting: use its olive marsh soil, reeds, dark mossy roots and small weathered grave stones as RIGHT-side environmental cues, but do not copy the large structures or excavation. Compose a coherent journey from abandoned Escort Yard outskirts on the LEFT into a damp burial wetland on the RIGHT. A SINGLE continuous packed-earth road, gently curving and at least 42-50 final pixels wide, enters and exits the horizontal edges near final y=104. Keep it clear beneath three separately drawn 32x32 caravan positions at final x=64, x=304 and x=576. Masses of dark forest, low reeds, moss, broken stone and a few modest grave markers remain outside the drivable road; blend dry stony ground through darker wet soil gradually, with small pools outside the road only. No horizontal water crossing or bridge. Close high three-quarter orthographic world-map view; full-bleed all-over terrain, no sky, horizon, distant panorama, vertical split or vignette. Art-directed dense, readable pixel art compatible with the references: crisp 2-4px clusters at final scale, defined silhouettes, earthy ochre road, dark desaturated green vegetation, gray-blue shadow. No people, characters, caravan, letters, labels, UI, border, watermark, giant building, hard-edged pasted source panel, roadblocking plant or debris in the lane.

Road width in the prompt is an art target, not a measured gameplay clearance. Native scene and Main-host review must establish actual fit before admission.
