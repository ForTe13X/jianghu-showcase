# Temple ↔ Stone Buddha Cliff Journey art provenance

2026-10-03. This began as **opt-in review art** in the standalone project copy. PixelLab usage was exhausted, so the built-in ImageGen asset factory made one source image. After native and Main-host review, the exact panel was admitted to the normal Journey presentation; Main's travel authority was not changed.

| Artifact | Role | SHA-256 |
| --- | --- | --- |
| [ImageGen source](imagegen_source_2143x734.png) | 2143×734 retained source | `B3BC74417E87B77E1FF5D96EAA680FFBD3A74A540F5F1B35EDAACCE1C8B219B8` |
| [Native candidate](journey_temple_cliff_608x208_v1.png) | Exact opaque 608×208 panel for the opt-in overlay and byte-identical production copy | `23CE531EBB3CEEF2DDBE10132EDDE9667716A5424CA5BD906AF77710BCB9180E` |

[`build_panel.py`](build_panel.py) converts the source to RGB and performs only a deterministic nearest-neighbor resize to 608×208. The source aspect ratio is 2.9196:1; the final panel is 2.9231:1. No planning guide, caravan, UI, border or text is baked into the panel.

ImageGen received three locally inspected references:

| Reference | Role | SHA-256 |
| --- | --- | --- |
| `labs/skeleton_lab/assets/journey/qinghe_bamboo_temple_midpoint_608x208.png` | Accepted close Journey camera, pixel clusters and woodland-road massing | `7E47870CD671EF55BB74893145EAA33E761FF34ACC7D1908CDDF5DCF9D0AF573` |
| `labs/skeleton_lab/assets/journey/qinghe_bamboo_escort_midpoint_608x208.png` | Accepted road clearance and environmental transition detail | `D10BD4A30462D4CF53014EF36637808E8C9D262F9BF109C9041C01098D0AC564` |
| `labs/skeleton_lab/assets/encounter_tiles/stone_cliff_wilderness_688x384.png` | Cliff stone, pine, masonry and palette reference; no district composition copied | `28CDD6C6542BD047C2F2D75C35EC77D54A192B2618771B0D3E64040DA66DAEED` |

The exact built-in ImageGen prompt was:

> Use case: stylized-concept. Asset type: a new horizontal 608×208 game Journey panel source for Jianghu, approximately 3:1 aspect ratio, destined for nearest-neighbor pixel-art downsampling. Image 1 is the accepted Bamboo→Temple Journey panel: reference for close high three-quarter game-map view, crisp pixel cluster scale, dense rooted woodland and the one unobstructed left-to-right ochre road. Image 2 is the accepted Bamboo→Escort Journey panel: reference for authored material detail, broad irregular biome transitions and 32-pixel caravan scale. Image 3 is the Stone Buddha Cliff district painting: reference only for blue-gray layered stone, sparse wind-shaped pines, weathered masonry and a restrained stone lantern/roadside ruin; do not reproduce the huge cliff chasm or full monastery compound. Create a new travel transition from Ruined Temple woodland on the LEFT into the Stone Buddha Cliff approach on the RIGHT. A single gently curving packed-earth road enters and exits through the horizontal image edges, near y=104 in final 208-pixel height. Keep a continuous visibly clear 42–50-pixel-wide road core at final 608×208 size, including all three 32×32 caravan positions near x=64, x=304, x=576. Dense dark green temple conifers, mossy broken paving and one modest fallen stone marker sit outside the road on the left; the right grades into gray-blue stratified cliff shelves, smaller pines and a low stone roadside wall or weathered waymarker outside the road. This is an environmental transition, not a scenic panorama: close high three-quarter orthographic world-map camera, no horizon, no sky, no giant distant mountain, no vertical split, no overhead flat view. Keep road and all important details in the central three-to-one horizontal strip. Crisp pixel-art clusters and restrained palette compatible with the input Journey panels. Absolutely no people, caravan, characters, letters, labels, UI, frame, border, watermark, stairs across the road, giant roof, roadblocking vegetation or loose debris inside the caravan lane.

The numeric road width in the prompt is an art target, not a measured collision or gameplay result. Native Godot Movie Maker previews and the opt-in Main-host round trip were captured and reviewed; see [REVIEW.md](REVIEW.md) for their evidence and limits.
