# Temple–Blackwind Journey scene contract

2026-10-02. This is a bounded extension of the existing Journey presentation, not a change to travel rules.

## Reachable direct links

`WorldGrid.NEIGHBOR_OFFSETS` uses four orthogonal neighbors. The seven configured tile coordinates yield six direct named links:

| Direct link | Current Journey presentation |
| --- | --- |
| Qinghe Town ↔ Bamboo Road | Native 608×208 PixelLab painting |
| Bamboo Road ↔ Ruined Temple | Native 608×208 PixelLab painting |
| Bamboo Road ↔ Abandoned Escort | Procedural fallback |
| Abandoned Escort ↔ Mass Grave | Procedural fallback |
| Ruined Temple ↔ Blackwind Foothill | Procedural fallback; this work package |
| Ruined Temple ↔ Stone Buddha Cliff | Procedural fallback |

The coordinate graph says these are adjacent, not that a fresh player can select every destination without discovery or other gates. Journey must retain the existing `target_redacted` test. Reverse travel mirrors the same production image only when both ends are disclosed.

## Native composition

- Exact opaque 608×208 world-pixel map panel. No image scaling or baked UI, text, caravan, action marker or map border.
- One 36–42px unobstructed road core across both horizontal edges, centered near image y=105. The existing 32×32 caravan remains a separate overlay and its painted-road row limits remain unchanged.
- Left: accepted Ruined Temple woodland palette and pixel density. Right: Blackwind foothill timber/palisade edge and dark teal forest. The transitions should be broad irregular ecology masses, with props outside the road.
- Planning guide `TEMPLE_CAMP_JOURNEY_LAYOUT_GUIDE_V1.png` marks land use and actor scale only. It is never loaded at runtime. `camp_style_192.png` is a crop of the accepted PixelLab camp master for style review, not a new painted asset.
- Review at the native Journey camera, including start/mid/end caravan positions and reverse orientation. Gameplay capture must enter from a disclosed world tile through Main, preserve Main travel/state/RNG/save authority, and verify the return route independently.

## PixelLab availability and generation

The service balance on 2026-10-02 showed 12 generations remaining, insufficient for a 20–40-generation `create_image_pro` call. A Pro request was rejected without starting a job. One 1-generation `create_image_pixen` job `5b19bc73-e6c2-4709-86d3-ec3b27a28f3b`, gallery asset `e6d888e4-583d-5169-81dc-96ffb1de6485`, produced `temple_camp_pixen_trial_v1.png`. The native image has a broad clear road but a flat top-down projection, evenly repeated firs and much lower material detail than the accepted Temple Journey. It is rejected as production art. The normal Journey selector and all six link behaviors are unchanged. See `REVIEW.md` for the separate reverse-route gameplay check.
