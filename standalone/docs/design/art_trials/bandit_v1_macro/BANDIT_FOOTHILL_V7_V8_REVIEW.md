# Blackwind foothill gate and watch shed V7–V8

2026-10-01. This continues the [macro blueprint and V2–V6 review](BANDIT_FOOTHILL_V2_V6_REVIEW.md) in the independent standalone Godot copy. V7 and V8 remain opt-in PackedScene candidates; the normal Bandit map and canonical Main/action/save/RNG authorities were not edited.

## PixelLab assets and contract

- **South gate contact:** PixelLab Pro Flash inpaint job `574de2d7-3700-4535-9f89-a6d215f4908f`, image `17ca611b-920d-51a2-bc5d-01f013fc262e`, native 256×256. `prepare_gate_contact_v7.py` built a source with the approved 688×384 camp's exact x216–472/y256–384 lower crop in its top half and the V3 PixelLab forest material below. Its mask covers y112–255, extending 16px into the approved gate for context. Exact RGBA comparison found **0 changed pixels outside** that mask and 35,401 changed inside. The source/mask are generation evidence, not runtime assets. Output `bandit_gate_contact_v7_pixellab.png` SHA-256 `2F642AF5BA0329DE10DD29DCD3EBB2878427A5C96C6D977D2FAAA4E78393EE6A`.
- The first full-width V7 overlay made a rectangular patch and was rejected in [before-fade screenshot](bandit_candidate_v7_before_fade.png). A candidate shader now preserves the exact upper crop while tapering the generated extension around the narrow central trail before the broad junction. [Final V7 whole-region](bandit_candidate_v7_full.png) and [moving gate frame](bandit_macro_tour_v7_20s.png) show a more continuous gate approach. The old painting's lower horizontal tonal contact remains visible at native scale, and the underlying broad road still needs a coordinated PixelLab material.
- **Abandoned west watch shed:** PixelLab Pro Flash object `cb823c1b-4991-4065-8777-b827278701c6`, job `f7f17505-bbd3-448e-9b39-a13094671410`, one transparent 192×160 high-top-down view. Its unscaled style crop `bandit_hut_style_crop_128.png` comes from the approved camp roof/wall. Export `bandit_watch_shed_192x160_v8.png` SHA-256 `1D8F6BD574438F1398F6D9F5B8E938749DBA6767C4B26C366A360B3BD921201C`. An editor-visible `SkeletonWorldProp` PackedScene places it at (370,835), facing the canonical `wild_forage` anchor (370,874), with an explicit 104×22 root collision. The prop is presentation art; it creates no new resource source or interaction authority.

## Runtime evidence

Godot MCP Pro opened the V7 and V8 scenes and compiled the route/scavenge/Battle drivers. Each capture staged only `tile.qinghe.blackwind_foothill` in an isolated save and mounted the candidate through Main; none proves natural World entry.

| Capture | Verified scope |
| --- | --- |
| [V7 three-route MP4](bandit_macro_tour_v7.mp4), H.264 1280×720, 1,804 frames / 30.0667s | Ordinary movement reached south exit, west watch-shed anchor and east clue; E returned the exact `trail_clue` detail. Pre-action canonical state/world RNG stayed unchanged; the V7 contact and forest remained after refresh. SHA-256 `1A8400A4403F813E7EE5C5D63D1E39F36CA3C30CCBCBAA16870833EA5A7FC69C`. |
| [V7 west forage MP4](bandit_west_forage_v7.mp4), 541 frames / 9.0167s | Candidate E scavenge produced a resource receipt, valid state/cooldown/save commit and persistent forest/contact; no shed was present yet. |
| [V7 outer patrol Battle MP4](bandit_outer_battle_v7.mp4), 391 frames / 6.5167s | Ordinary input caught the moving `wild_engage` anchor and entered valid same-tile Battle with E; the approach kept state/world RNG unchanged. SHA-256 `07151410F13847661B1AB20CF41296F1B14AC4E2F663DDB1687B512B10DC581B`. |
| [V8 west shed forage MP4](bandit_west_forage_v8.mp4), 541 frames / 9.0167s | Ordinary input reaches the live shed-side `wild_forage` E, receives resources and commits valid cooldown/save state. The driver confirms the shed's texture and collision, forest, and gate overlay still exist after the Encounter refresh. [Native before-action frame](bandit_west_forage_v8_7s.png) shows the doorway and prompt; [receipt frame](bandit_west_forage_v8_8s.png) was inspected. SHA-256 `858F19CDB334FB6FFE1CABB417CC93982326E2AF7644F39E7F29D840A7D5D8A4`. |

The [V8 full-region capture](bandit_candidate_v8_full.png), SHA-256 `4A6C9BE70CE6EBDEF32F2A3B4B1E2CD8ADE306518E54EDBE22BFE2ACA45A9BCD`, shows the shed correctly occupying the west pocket. The live 7-second camera shows its brown thatch and dark timber at player scale. The asset has no interior; the canonical action is an exterior scavenge at the road edge.

## Decision

V8 is a stronger macro candidate, not admitted production art. The gate contact still has a native-camera horizontal tonal seam, the wide three-way road is featureless, the 256px ground and one pine silhouette repeat, and the bright legacy canopy/bamboo/cache props conflict with the dark camp palette. The watch shed needs a dressed doorstep and nearby cargo/scavenge clues. Candidate evidence now covers `trail_clue`, `wild_forage`, and `wild_engage`; the inner `explore`, `loot`, and `engage` actions, natural World entry, cold Continue, all-biome coverage and full regression remain open. Follow the PixelLab cookbook's representative-asset and moving-camera checks before promotion.
