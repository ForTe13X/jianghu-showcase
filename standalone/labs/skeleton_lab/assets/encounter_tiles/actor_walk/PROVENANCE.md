# Bamboo lookout walk sprite

`bailian_netter_walk_224x192.png` is production art for the existing `林间哨探` in Bamboo Pass. It derives from PixelLab character `45e49546-858c-4c3a-93ed-dc67b3f53ca0`, previously used as `assets/sprites/bailian_netter.png`. The new PixelLab animation group is `1fb8bf5b-99de-49de-993c-5d6b6d76e266` (`encounter_walk_4dir_20260925`), generated from `walking-6-frames` for south, west, east and north. Each direction also uses that character's idle rotation.

The 48×48 downloaded source frames and the packing script are retained at `../../../../../docs/design/art_trials/bamboo_netter_walk_20260925/`. Packing crops each direction to 32×48 without clipping nontransparent pixels. Rows are down, left, right, up; column 0 is idle and columns 1–6 are walking poses. The runtime PNG SHA-256 is `69E21DD84CA422247FB4656ABAB16579CF4A0E211F3665FB60E50D41B86EC34A`.

`encounter_tile_screen.gd` selects this sheet only for the lookout's existing static texture path. Atlas regions are per actor instance. Patrol motion, hostile awareness, encounter binding, Main state and RNG remain with their existing authorities. The original static sprite remains a fallback if the sheet cannot load.

## A He shared encounter sprite

The existing `qinghe_town_v3/actor_a_he.png` is a production PixelLab sheet from character `a51014d2-9fc7-4f49-8616-5a791b87563e` (SHA-256 `A172063AC93201A530A514EDAA13155355598CE479B2C3411DAEA1A3F63F01E6`). Its native 144×192 layout has four 48px direction rows and three columns: idle plus two walk poses. The encounter renderer takes a centered 32×48 region from each 48×48 cell, keeping the existing actor display box. Every source cell's visible pixels lie within that crop. This mapping applies wherever the existing `sprites/a_he.png` was used, including the Bamboo herbalist; stationary instances stay in an idle pose. No new character was generated for this reuse.
