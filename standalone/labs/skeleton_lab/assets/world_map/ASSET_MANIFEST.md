# World-map assets

## Regional marker and outdoor toolbox expansion

World marker provenance lives in `godot/assets/ui/world_map/pixellab_source.json`: PixelLab jobs `948ca5de-8edb-49c5-9cf3-421b4da1be0a` and `afbe0d3f-a3b9-4716-b633-0c4c1fcaed90` produced the 24px metropolitan gate and important-site shrine. The 16 64px outdoor vignettes come from PixelLab tile job `a10e71ed-23f0-4984-8c75-72d33647d732`, seed `61904`; exact per-file SHA-256 and semantic roles are recorded in `../outdoor_toolbox/pixellab_source.json`. All are presentation-only.

| File | Size | SHA-256 (first 16) | Source |
| --- | --- | --- | --- |
| `qinghe_caravan_32.png` | 32x32 | `bc6a4bcc39cb5bb7` | PixelLab `create_object_pro_flash`, object `74383c73-7b25-4fd8-af9a-10bd87af93b8`, 2026-09-18 |
| `qinghe_town_hex_32.png` | 32x32 | `17bd7738dc5abc32` | PixelLab `create_tiles_pro`, job `162fcb92-6423-40f4-8cbd-1be29ad1e722`, tile 0, 2026-09-19 |
| `bamboo_road_hex_32.png` | 32x32 | `a74a27ea844ccc00` | PixelLab `create_tiles_pro`, job `162fcb92-6423-40f4-8cbd-1be29ad1e722`, tile 4, 2026-09-19 |
| `ruined_temple_hex_32.png` | 32x32 | `7a4494b81d6e999d` | PixelLab `create_tiles_pro`, job `162fcb92-6423-40f4-8cbd-1be29ad1e722`, tile 8, 2026-09-19 |
| `abandoned_escort_hex_32.png` | 32x32 | `fcf785a8890947d7` | PixelLab `create_tiles_pro`, job `162fcb92-6423-40f4-8cbd-1be29ad1e722`, tile 10, 2026-09-19 |
| `mass_grave_hex_32.png` | 32x32 | `24268a7d86e4a0ca` | PixelLab `create_tiles_pro`, job `162fcb92-6423-40f4-8cbd-1be29ad1e722`, tile 12, 2026-09-19 |
| `blackwind_foothill_hex_32.png` | 32x32 | `59315316a14250bb` | PixelLab `create_tiles_pro`, job `162fcb92-6423-40f4-8cbd-1be29ad1e722`, tile 14, 2026-09-19 |
| `stone_buddha_cliff_hex_32.png` | 32x32 | `7177b5e3bc5dd5d6` | PixelLab `create_tiles_pro`, job `162fcb92-6423-40f4-8cbd-1be29ad1e722`, tile 15, 2026-09-19 |

`qinghe_caravan_32.png` is a low-top-down transparent route marker. It is presentation-only: it is shown only while a reachable route is armed and does not encode an additional position, local-map id, save field, or travel result.

The seven `*_hex_32.png` files are a curated subset of one 16-variation PixelLab terrain job. They are presentation-only reliefs keyed to already-revealed tile ids. Unknown or unregistered tiles never receive one, so the art cannot disclose hidden terrain, add topology, or grant travel.

## Planet biome atlas

All files below come from PixelLab `create_tiles_pro` job
`c11f70a9-9382-466f-aa29-ccd070486a1f`, seed `220913`, generated 2026-09-19.

| File | Size | SHA-256 (first 16) |
| --- | --- | --- |
| `planet/biome_00.png` | 64x64 | `a930c58cdae229c5` |
| `planet/biome_01.png` | 64x64 | `b7ecf629bb8cb2f3` |
| `planet/biome_02.png` | 64x64 | `b7cb258f72731e50` |
| `planet/biome_03.png` | 64x64 | `722d179229e7e790` |
| `planet/biome_04.png` | 64x64 | `bbbeee7181e4d028` |
| `planet/biome_05.png` | 64x64 | `cbaa30981d05c77d` |
| `planet/biome_06.png` | 64x64 | `a04c3f8620c9b210` |
| `planet/biome_07.png` | 64x64 | `18a0e1ac6a87be20` |
| `planet/biome_08.png` | 64x64 | `5097889267896849` |
| `planet/biome_09.png` | 64x64 | `ccbfe03e2c42756f` |
| `planet/biome_10.png` | 64x64 | `3e2c6b6ba2414ccf` |
| `planet/biome_11.png` | 64x64 | `8b9fa5c5ba40e5b1` |
| `planet/biome_12.png` | 64x64 | `0b4ca1e3d36cccf5` |
| `planet/biome_13.png` | 64x64 | `e86f65357c1fa669` |
| `planet/biome_14.png` | 64x64 | `0af4f3b637e4adc8` |
| `planet/biome_15.png` | 64x64 | `9bdf4a26392006ac` |

The atlas remains a curated source for the seven already revealed route landmarks. WORLD-MAP-CHINA-V2 retired it from global fill because repeating standalone dioramas broke geographic continuity. Unknown landmarks still receive no texture.

## Continuous China atlas and traveler

| File | Size | Source |
| --- | --- | --- |
| `china_concept_688x384.png` | 688x384 | PixelLab `create_image_pro`, job `91697a48-43f9-47cd-9ca7-b9c9eac2b006`, seed 1136, 2026-09-19 |
| `traveler/{south,east,north,west}.png` | 64x64 each | PixelLab character `7e59a5a7-4fa8-4e98-a8b8-cd59ca37dd50`, 2026-09-19 |
| `traveler/{south-east,north-east,north-west,south-west}.png` | 64x64 each | Same character; retained as authored expansion views |
| `china_concept_v8_688x384.png` | 688x384 | PixelLab `create_image_pro`, job `c5a9c04f-6e28-4c8e-b5c8-d2d5a46237a3`, seed 6142, SHA-256 `159bf2089f0ca71e…`, 2026-09-19 |

The continuous atlas is north-up and deliberately contains no labels or political borders. It provides pictorial geography only; it is not a historical boundary claim or gameplay topology. V8 samples the single texture through the full rectangular camera with linear filtering. Each of the 77x62 small hexes takes its color from the same atlas, so atomic cells visibly form one continuous geography instead of repeating unrelated biome art.

The traveler wears a late-Song-inspired cross-collar robe, cloth headwrap and boots, with a bamboo document tube, bedroll, and straight sword. Route selection only changes its facing. The eight images are visual state, never canonical position or movement state.

### Deep runtime grade

`china_concept_deep_688x384.png` and `qinghe_terrain_atlas_deep.png` are deterministic colour grades of their PixelLab source images, rebuilt by `build_deep_atlas.py`. They reduce bright green/yellow, deepen river/coast ink, and increase geographic contrast without resampling or changing composition. Source jobs remain authoritative in the adjacent JSON receipts.
