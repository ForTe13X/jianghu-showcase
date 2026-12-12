# Blackwind foothill macro V1 review

2026-10-01. This is an opt-in geometry and evidence slice for the independent standalone Godot copy. The normal `bandit_camp.tscn`, catalog actions, state, save and RNG authorities were not changed.

## Source and layout contract

- The region is 2048 × 1152 logical pixels. The approved PixelLab camp painting remains at native 688 × 384, world rectangle `[680,384]–[1368,768]`.
- [Macro blueprint](BANDIT_FOOTHILL_MACRO_BLUEPRINT_V1.png) is a planning image, not a runtime asset. It reserves the south gate and supply exit, west watch-shed pocket, east grain road and patrol approach, north ridge and broad forest belts. Keep separate PackedScenes for terrain, route materials, camp architecture, forest, props and collision.
- The six existing catalog anchors remain authoritative: `explore` (976,660), `loot` (1038,598), `engage` (1126,610), `trail_clue` (1540,258), `wild_forage` (370,874) and `wild_engage` (1290,874). The southern gate stays between the two existing palisade blocker groups.
- `bandit_region_candidate_v1.tscn` inherits the normal camp scene and instances `bandit_route_network_v1.tscn`. The network uses three Curve2D centerlines with layered, feathered MeshInstance2D road bands. The borrowed PixelLab Temple woodland floor and Escort soil tile are test materials, not accepted Blackwind production art.

## Cookbook application

`D:/Documents/Dev/pixellab/COOKBOOK.md` recipes 4, 10 and 11 apply here: fix projection and native dimensions; design terrain transitions and large vegetation masses before detailed objects; use the accepted camp painting as visual context for a bounded outpaint; keep the watch shed, cargo and trees as independently placeable objects; inspect a representative asset and its collision at actual gameplay scale before making a pack. Recipe 3 will govern the shed interior only after its exterior footprint, door and navigation space are fixed. An attractive PixelLab preview alone will not admit collision, occlusion, interaction or scene persistence.

The next asset contract is a high top-down, native-pixel dark teal foothill ground with irregular forest-floor and soil transitions that meet the camp's south gate without an image rectangle. Generate one transition sample with accepted camp context, retain its PixelLab source ID/settings/hash/export, and inspect corners and junctions in Godot. Then make a compatible dense tree and low-cover family, an abandoned watch shed and cargo props at player scale. Do not scale the 688 × 384 master or use this blueprint as texture art.

## Evidence and finding

Godot MCP Pro compiled the new route and capture scripts. Godot Movie Maker produced [baseline](bandit_baseline_full.png), [candidate](bandit_candidate_v1_full.png) and a 1280 × 720 [Main-host gameplay recording](bandit_macro_tour_v1.mp4). The H.264 video is 1,804 frames / 30.0667 seconds. The scripted setup stages only `tile.qinghe.blackwind_foothill` in an isolated save and mounts the opt-in scene through Main. Ordinary input reached the south edge near (1052,1099), the west watch-shed anchor near (376,874), and the east clue near (1540,264). E returned the exact catalog clue; pre-action canonical state and world RNG remained unchanged, and the candidate remained mounted after the encounter refresh. This establishes candidate route reachability and that one narrative interaction, not natural world entry or complete Bandit action coverage.

The whole-region and moving frames at 5, 12, 20 and 29 seconds reject V1 as production art. A straight edge encloses the old camp painting, the borrowed woodland repeats over large empty areas, and the road mesh shows dark hatch/overlap marks at its feather and junctions. Existing bright tree/bamboo props are visually detached from the dark foothill palette. The west area has no built shed, the forest is sparse, and the south/east tracks lack landscape and material transitions. Keep V1 opt-in and use its centerlines as geometry references only.

SHA-256: blueprint PNG `71633E1B09319EDCB28C73EDC941D13275E9C28F20B3105E7577F47CBF2BC7E3`; baseline PNG `3840370252D63BF37650E603CD883708F4CDAD39B560AB97180C0689D43742D3`; candidate PNG `CC562C0F2E1F047E8C85F427AC386FAB17A4EDC0EEAF4C997AC00582B9708907`; MP4 `8037054610D6A776D95676E565DAE43DEB1532C31FC13A34D26D7E6F8B5CDF95`.

## Admission gates

1. PixelLab source provenance and accepted terrain transition at native camera scale; repair the road junction hatching and camp rectangle in moving frames.
2. Dense forest/scrub masses, watch shed, grain/cargo road cues and grounded prop silhouettes with root collision and occlusion checks.
3. Walk all three routes around palisade and prop blockers, then test all six existing actions through Main, including moving patrol and same-tile Battle, resource/cooldown/save authority and scene persistence.
4. Inspect full region and every action camera, save/Continue, natural World entry, and focused/broader regression before changing the normal map.
