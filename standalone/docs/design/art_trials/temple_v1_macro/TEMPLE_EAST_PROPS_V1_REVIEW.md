# Temple east-shed prop pass V1

Date: 2026-10-01. Standalone project: `D:/Documents/Dev/jianghu-standalone-20260924`.

## Asset and scene decision

The normal Temple east-shed camera exposed three older bright props against the muted V19 forest. PixelLab Pro Flash created one 192×192 canopy and two 128×128 stone props, all isolated high top-down sprites using the exact approved `temple_forest_style_128.png` master crop for palette, pixel scale, outline and shading. The generated props were first mounted in an inherited candidate PackedScene. After same-camera native Godot review and a Main-host wild-forage interaction capture, the normal `ruined_temple_region_v1.tscn` directly overrides the inherited `WoodlandCanopy`, `MossyOutcrop` and `StoneLantern` prop textures with production copies. Their world positions and action anchors remain unchanged. The canopy gains a 40×17 rooted collision footprint; the outcrop offset is raised six pixels to align its new visual base with the prior one.

| Production PNG | PixelLab object / job | Native size | SHA-256 |
| --- | --- | --- | --- |
| `biome_props/temple_shaded_canopy_192.png` | `434d0a20-0335-4e1e-a534-bf29afc025f8` / `cd9bb208-6da6-4306-9572-08e88383e633` | 192×192 | `B61F70C64FA52AF7C6A8C6B75FE5A468C3A69795247D8FF5FAD1E013519B237C` |
| `biome_props/temple_weathered_outcrop_128.png` | `307e3f24-3925-48e6-b082-b0b80fc4afc5` / `5e73827b-2a6e-4835-83d4-2e5421dcf5da` | 128×128 | `ED2A10E852DC56AA13E8598734EA9A2B170042172D92C9F48F76CB5948F40124` |
| `biome_props/temple_weathered_lantern_128.png` | `0477ea47-e7ef-40a0-9b8d-14666e622b07` / `4f4b2ecb-cf59-4df7-a1e5-2baf3af29694` | 128×128 | `28815496296C78D070CC611853A4C1E520023E99BE4B76DAE42BA62E8C3DB263` |

Seed values were 2753, 2754 and 2755 respectively. A subsequent lantern edit job `3d0b383b-e007-4f3e-88ee-bcce9ad3fb0d` (seed 2756) produced RGBA pixels identical to the accepted lantern, so it was not used. Source sprites and candidate scenes remain in this folder; the three copied production PNGs have the same SHA-256 hashes. The current normal Temple scene SHA-256 is `F12D2E1C334D37D86C459D5D0BF6600D013E44FE116C5BA73BBCC220312451E2`.

## Visual and gameplay evidence

`temple_east_prop_before_v1.png` and `temple_east_prop_after_v1.png` were rendered at the same `(1700,900)` native Godot camera. Their SHA-256 values are `8ACC2B5EFA800E4A106D90B4566E8732742976FFCCF7F0481F3CC44D90784DE2` and `F64FE7A4316662CD3B6F4CD840DEC5FF400C05E1C6BF7BA603BF8E68A7048525`. The after image was visually inspected: the canopy and outcrop are closer to the dark forest material, and the lantern's cool gray stone no longer has fluorescent moss. The lantern is clean and geometric compared with the older weathered art, so further micro texture polish remains possible.

`temple_east_prop_action_v1.mp4` first verified the complete inherited candidate with ordinary movement and E at the shed. After promotion, `temple_wild_forage_normal_v2.mp4` repeated the same 551-frame route on the production scene; the two H.264 files have the same SHA-256 `B36904D7E9E2A14317056C9F6D2E8D53EF64423AD2FE80FF9CE16EC53C036D`. The Main-host driver confirms the exact production scene path, approach through collision including the new root, valid changed canonical state from scavenge, and scene persistence after receipt refresh. The receipt frame was visually inspected. This does not establish broad Temple art acceptance or world-map acquisition of the Temple tile.

Godot MCP Pro confirmed the standalone project path and compiled the preview/action driver scripts. After production promotion, focused Encounter GUT passed 24/24 tests with 1,005 assertions and focused Main GUT passed 191/191 tests with 1,760 assertions. The prior full 3,177-test suite predates this three-prop override; it was not rerun for this bounded visual change.
