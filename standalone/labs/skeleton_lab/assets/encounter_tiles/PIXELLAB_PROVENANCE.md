# Encounter tile field maps

These six source maps were generated with PixelLab Pro for the high top-down encounter layer. Every field uses a reviewed 688×384 master at its exact logical world size, so fine texture, light and shadow are not enlarged onto a coarse pixel grid. The runtime adds actors and interaction markers separately.

| file | PixelLab job | seed | SHA-256 | purpose |
|---|---|---:|---|---|
| `bamboo_wilderness_688x384.png` | `f3ddf48d-e406-4fe9-895f-0c065a5d67b4` | 171707 | `6C3C822FF608228E06D7A0BC0AEDDDC9AEE1D5F2BB16803B8E098D2C2268109D` | rain-wet bamboo road, filtered light, hut and herb pockets |
| `ruined_temple_wilderness_688x384.png` | `742f4017-3e2a-4f2f-8b91-2ff107ce818a` | 172247 | `42E464F249B5C0E7A2F5BE8BC1E22FFACDAAAA0F1FAB0A6FFC48B90736980970` | broken mountain temple, damp courtyard, carved stone and braziers |
| `bandit_camp_wilderness_688x384.png` | `a687ccfa-459c-4dd0-8a59-65b166d0caba` | 172761 | `AE8B226AA8B6DE408F45DE317E258B162B114292BFD0D4E2BD9DB88CD3E02B67` | dusk palisade camp, firelight, timber shelters and working yard |
| `escort_yard_wilderness_688x384.png` | `85c7d6fc-cda5-43a2-8038-8fe359e7af2a` | 173109 | `FDAD80670254CC301A31C37805BCA741BEB08B69A6E6BE4044F6DCDD7F857782` | storm-damaged escort agency, wet paving, cart and warehouse debris |
| `mass_grave_wilderness_688x384.png` | `c6c58e77-33be-4300-9023-903130c9ecbb` | 164117 | `D696E9C5BCB08E93408909B1DF8DE92F1D5CFAD9F9CB1BA31CD023517F18CA9A` | Pro master: wet mass-grave hillside, gravekeeper huts, collapsed spirit gate and excavation |
| `stone_cliff_wilderness_688x384.png` | `2b374b17-ac11-4761-9fda-8aa0ba54d9f0` | 164729 | `28CDD6C6542BD047C2F2D75C35EC77D54A192B2618771B0D3E64040DA66DAEED` | Pro master: moonlit cliff shrine, carved terraces, lanterns and deep ravine |

Prompt constraints shared by the set: directly overhead/high top-down game map, dense irregular wilderness boundary, readable walkable routes and activity pockets, ancient Chinese architecture, dark jade/earth palette, no text, no HUD, and no characters. The user-provided ZERO Sievert captures set the density and field-map composition target; no reference image bytes are stored in this repository.

The accepted Pro set requires fine material clusters, directional key light, readable ambient shadow, structure/foliage occlusion, atmospheric depth, and high local contrast. All retired 256×144 encounter sources are intentionally absent from runtime and the current repository tree after replacement.

## Town-scale biome expansion

The six native landmark masters now sit inside 2048×1152 walkable encounter regions. PixelLab Pro tileset job `2f7b046c-27bb-4a57-95ae-430e1d04c562` supplies the native 64px Qinghe forest/road Wang atlas; `qinghe_forest_road_64.json` is the service metadata used to verify its 4×8 layout and exact atlas rectangles. The runtime repeats only native cells, never enlarges them, and keeps each 688×384 landmark master at 1:1 scale.

Reusable transparent biome objects came from PixelLab map-object jobs: bamboo grove `7191eab2-440e-4377-9260-8192cc9154b3`, woodland canopy `b70ec921-e723-45e2-8b22-4b09c34d39a8`, mossy outcrop `c9ce3e99-b2f6-443f-8bcf-701cd176146b`, woodland pond `ea521154-9324-4b6b-95ee-a2833fc07c93`, and farmstead `f30e150a-cc0a-4025-9273-31e0756d4022`. Their deterministic placement and collision are presentation state derived from each existing template seed; they add no save field, canonical world fact, reducer action, or RNG cursor.

## Bamboo pass branch kit (2026-09-23)

Four transparent 1:1 objects were generated with PixelLab Pro Flash, each using an earlier native PixelLab prop as its style reference. No blueprint pixels were used as production art.

| file | PixelLab object | seed | size | SHA-256 | style reference |
| --- | --- | ---: | --- | --- | --- |
| `biome_props/bamboo_boundary_160.png` | `4ddbf834-cf6c-4236-9247-b0c175f99fed` | 170716 | 160×160 | `E1F940EDB762CE6D949371993CA3067BCB0B187E9C1BB0514A3A67CAFDBB285A` | bamboo grove |
| `biome_props/wetland_boardwalk_192x144.png` | `e3c88c92-75ea-483a-92f4-0523a60fc085` | 170713 | 192×144 | `A470ED478B30A6B3D932EF2E34212631C71D97EBDE0C5170E2889158F1455F79` | woodland pond |
| `biome_props/eastern_field_192.png` | `a2c59763-cc57-4e5a-9850-ae703d227fb1` | 170714 | 192×192 | `85705D32D84D24E49D8850748B0D73F6E1ADAEECC45D1102A0FC8FB274F6D538` | farmstead |
| `biome_props/rocky_cache_192x160.png` | `97749586-8b38-42c5-94b6-63257d42d8d4` | 170715 | 192×160 | `8A9CD7127D02FFC67D901B7B9DD90B8E5E395F13827F3863315919AB39C61668` | mossy outcrop |

The bamboo pass places these as native-size environmental landmarks. Wetland water and field rows have transient collision while the footboards, field gate, and cache approach remain open. The objects add no resource, encounter, save, or RNG authority.

## Temple wood route kit (2026-09-23)

Two transparent 1:1 PixelLab Pro Flash objects were reviewed in the north/west/east/south runtime captures. The incense shed matches the earlier farmstead's roof and timber style; the broken lantern matches the mossy outcrop's limestone and contact shadow. The route blueprint is planning evidence only.

| file | PixelLab object | seed | size | SHA-256 | style reference |
| --- | --- | ---: | --- | --- | --- |
| `biome_props/temple_incense_shed_192.png` | `0ba86184-815e-4011-82be-995c03fb0060` | 271816 | 192×192 | `D16BB55BE4F8B3E03D77277F72A6DB2220B3C399C45F6113558C171F22D9B976` | farmstead `f30e150a-cc0a-4025-9273-31e0756d4022` |
| `biome_props/temple_stone_lantern_128.png` | `98a7a929-5ba0-4184-9551-e4952c5cfe51` | 271817 | 128×128 | `17DDC8EC8CB333BF5F331C8D78EF9E450A79C76C6459DCEC8968157221B382F5` | mossy outcrop `c9ce3e99-b2f6-443f-8bcf-701cd176146b` |

The shed's roof/posts are transient blockers; the south doorway remains walkable. The lantern sits off the west path without closing the stone-lantern clue approach. Both are presentation-only and reuse the temple tile's existing activity authority.

### Temple east-shed palette pass (2026-10-01)

The normal Temple region now overrides three inherited props with a coordinated PixelLab Pro Flash set. All use the exact `temple_forest_style_128.png` crop of the approved Temple master as style reference; no blueprint pixels are runtime art. Production PNGs are copied from the reviewed source in `docs/design/art_trials/temple_v1_macro/`.

| file | PixelLab object / job | seed | native size | SHA-256 |
| --- | --- | ---: | --- | --- |
| `biome_props/temple_shaded_canopy_192.png` | `434d0a20-0335-4e1e-a534-bf29afc025f8` / `cd9bb208-6da6-4306-9572-08e88383e633` | 2753 | 192×192 | `B61F70C64FA52AF7C6A8C6B75FE5A468C3A69795247D8FF5FAD1E013519B237C` |
| `biome_props/temple_weathered_outcrop_128.png` | `307e3f24-3925-48e6-b082-b0b80fc4afc5` / `5e73827b-2a6e-4835-83d4-2e5421dcf5da` | 2754 | 128×128 | `ED2A10E852DC56AA13E8598734EA9A2B170042172D92C9F48F76CB5948F40124` |
| `biome_props/temple_weathered_lantern_128.png` | `0477ea47-e7ef-40a0-9b8d-14666e622b07` / `4f4b2ecb-cf59-4df7-a1e5-2baf3af29694` | 2755 | 128×128 | `28815496296C78D070CC611853A4C1E520023E99BE4B76DAE42BA62E8C3DB263` |

The canopy's new small trunk footprint is presentation collision. No item, save, reducer or world RNG authority changed. Same-camera Godot review, normal Main-host E gameplay and focused regressions are recorded in `docs/design/art_trials/temple_v1_macro/TEMPLE_EAST_PROPS_V1_REVIEW.md`.

## Wilderness action markers (2026-09-23)

Four native 24×24 PixelLab Pro Flash icons replace generic glyphs on outer-region actions. The button remains the existing action control, including its action ID, tooltip, proximity, disabled state, and atomic-tile authority. District actions retain their existing glyphs.

| file | PixelLab object | seed | SHA-256 | meaning |
| --- | --- | ---: | --- | --- |
| `action_markers/clue_24.png` | `24e175ad-337a-4265-81f6-a3f408ced1d5` | 2409231 | `84907248CF66BDB05D70CBF157CB365A4CB2D46E48B717D0280F27EC0988CF77` | route clue |
| `action_markers/forage_24.png` | `76d159c6-1918-42cb-a675-b5d36a5ce661` | 2409232 | `198C2C832258358DB7F4DC0589D1B31BD4A6B7E4E397C9D11E4AF188308E7C37` | existing resource search |
| `action_markers/cache_24.png` | `3f3950bb-8779-46ed-980b-73697e6e9146` | 2409233 | `F8CAE4D2ACEB5DCC57F7C49F9F802E613AC1D93B0E763F7896EA54E199BE76D8` | bamboo hidden cache |
| `action_markers/danger_24.png` | `7bc49c3c-611e-40ff-ae45-d56ab2762c44` | 2409234 | `87FAC1D03CA0D8068AB44AC5D72EDC65CFC0E3E3F51A8E9AF90CCC7B6CA6EF3E` | hostile encounter |

The shared prompt requested centered silhouettes, transparent backgrounds, crisp pixel outlines, and a jade/parchment/amber palette. The icons are displayed at native pixel size inside 32×32 buttons, with a dark circular backplate for contrast over the world field.

## Flat footpath terrain correction (2026-09-23)

`qinghe_path_32_atlas.png` is an exact 6×3 collation of the 18 native 32×32 PNGs from PixelLab path-kit job `07ca4181-ab02-49ee-8464-34fdf43a5cdf` (seed `2409242`), SHA-256 `581A25C17CE35425E2F744F1110FAC60CE5A4E11C623DEBD9E6C37EBA66ACCFE`. The source tile indices stay in order, left to right, top to bottom. Tile 1 is the plain ground; tile 0 is the isolated path; tiles 2–16 represent the N/E/S/W connection masks. The runtime bakes these source pixels into one native 2048×1152 field image without rescaling or per-cell tint variation.

The earlier 64px Wang terrain remains in the repository as a source/history asset, but it no longer renders in encounter regions. Its 1.0-depth transition created apparent cliff faces at road edges. A trial 0.25-depth replacement was visually rejected because its corner images produced rectangular road patches; that rejected atlas is absent from runtime and the repository. The accepted path kit keeps road and grass on one plane. Authored props are no longer mirrored because their doorway, lighting, and contact-shadow directions matter.

The Bamboo Pass v23 renderer uses tile 17's all-dirt pixels at native resolution inside a narrow curved route mask and tile 1 for the surrounding ground. No new terrain image or scaled pixels are introduced. Other encounter profiles continue to use the atlas's cardinal connection tiles.

## Pathside nature and farm detail (2026-09-23)

These native-size transparent PixelLab Pro Flash objects were reviewed in the wetland, field, and temple captures. Sparse deterministic placement keeps road tiles, landmark footprints, activity approaches, and the native district clear. The hare is visual wildlife only; the vegetable rows add no harvest action or inventory resource.

| file | PixelLab object | seed | size | SHA-256 |
| --- | --- | ---: | --- | --- |
| `nature/grass_clump_24.png` | `598986c3-05b3-4b08-98e8-3fec6b1cbd2a` | 2409255 | 24×24 | `1A13AC0433696D878C46CE64A6FD887F263353D8DCB1792FA18A78EAA6668F10` |
| `nature/wildflowers_24.png` | `251a9ced-da32-4f7a-9b1f-531ad28847ba` | 2409256 | 24×24 | `5CB3B75DC26B3FAE99EC472892662CEEBC80A828800E6FB6A9F17EA9E4725116` |
| `nature/vegetable_rows_96x64.png` | `5d9ee8bc-5b61-4645-b2ff-e00a005ec903` | 2409253 | 96×64 | `4B711E35D757155BB729F8A325B1207B4D5A7FEA5E18289AD127C3C975DBD2BC` |
| `nature/woodland_hare_profile_64x32.png` | `b0fccc58-0945-4557-b1f3-aa420902ed98` | 2409258 | 64×32 | `51E964B93F3807803F4EBE57CAF4229D7046CDEDE6D1CA1C7BAF8E0D13BDE3D1` |

The 48px grass and flowers and the larger front-facing hare were rejected at game scale and are absent from runtime and repository. Existing PixelLab woodland canopy art supplies the denser temple forest pockets.

## Bamboo Pass zone details (2026-09-23)

Five more transparent PixelLab Pro Flash objects were accepted at their native size for the attached region blueprint. They stay in the bamboo encounter region: reeds and an egret in the southwest wetland, hedges along the eastern cultivated margin, and scrub and pines at the southeast rocky pocket. Their placement is presentation only.

| file | PixelLab object | seed | size | SHA-256 |
| --- | --- | ---: | --- | --- |
| `nature/marsh_reeds_96x64.png` | `4ed732fc-c1f5-4396-82a9-fdfcdfab76b3` | 2409262 | 96×64 | `5792FF38FA51E6CE4EB8D057386911BC35D0CF82B6754F14C86325E7A3AC0BB7` |
| `nature/marsh_egret_48.png` | `b114d6dd-251c-45bb-957b-d0c056c40f85` | 2409265 | 48×48 | `A61416B6CDC941C8CC05E93CDC8FCF43B8ABE6A05DDCAAD6BB887307FBE08CF3` |
| `nature/farm_hedgerow_96x48.png` | `909b10ea-b70c-4184-bb3d-b37fc2b50747` | 2409264 | 96×48 | `76D42926C42BC5DE23A97504B88C68EB4DE9F2500AC840D71635A247C97C08C8` |
| `nature/dry_thorn_scrub_96x64.png` | `9280a863-ba92-47fd-8ec2-f921ca69292c` | 2409261 | 96×64 | `B0DA4E239DE3243B85E8C92B99400D5D27108F4AC0D0CF37C43EED0665DFBE44` |
| `biome_props/cliff_pine_128.png` | `e1274d80-fb44-452f-96b2-bf793cb9c0ab` | 2409263 | 128×128 | `B163D80BCDC520422131D6D45F6A24D284DE83DD42149DF38DBA6BA496F17F2D` |

The generated fox candidate was rejected after visual review and never enters runtime. The blueprint image remains planning evidence; none of its pixels became a production asset.

## Leafless bamboo correction (2026-09-23)

The old `bamboo_grove_160.png` had a bright, palm-like radial crown. The runtime now uses a leafless cane cluster for the shared `bamboo` prop, including Bamboo Pass, Temple Wood, and the other profiles that reference it. The Bamboo Pass boundary has a separate leafless version that keeps its narrow central opening. Both remain native 160×160 transparent PixelLab art.

| file | PixelLab job | seed | SHA-256 | notes |
| --- | --- | ---: | --- | --- |
| `biome_props/bamboo_culms_bare_160.png` | `0bd9fba2-eed1-4a62-817e-700c9566cc97` | 2409269 | `AC33A3531A5B49E2885613A5FBED414EDF43E96E44DCC76C784CC8702ABC3B77` | final Pixen edit of Pro Flash source `44989430-10b3-4ac0-a597-0652fc51db79`; removed the sharp diamond ground slab while retaining segmented canes |
| `biome_props/bamboo_boundary_bare_160.png` | `5b62409a-ef20-47af-8b34-fb97272f82d6` | 2409270 | `103620550565AB7FAC76E20CAC99211664CFBBDAC14FFE442F790182157875AF` | Pixen edit of the original boundary art; removed its radial leaf crown |

A trial edit `d2a86ccc-1c81-4fc1-8a3b-b18968e159a5` produced a bare twisted tree, which did not read as bamboo, so it was not admitted. The original crowned PNG files remain as source history but are no longer selected by the encounter renderer.

## Bamboo Block 1 canopy preview (2026-09-24)

The isolated 640×360 Block 1 preview uses `prototypes/bamboo_block1_canopy_v27.png`, a byte-for-byte copy of `docs/design/art_trials/bamboo_v27/canopy_edit_trial.png`: transparent 128×112, SHA-256 `67F1F3C8FD0F6316A870864D2B087A231CD2F52CAD2098FA723E846ACDF782AE`. PixelLab Pro Flash edit job `cae5c8bb-a1d5-4b59-a43b-6ccf95f20529`, seed `2409301`, used the 128×112 crop at `(128,0)` of `block1_camera_fullbleed.png` as source. The crop SHA-256 is `D875736BE7CDC6FDD83EE3F5A1E3D3DC80F3A7A5D6A829A282A01444EF7F1A4F`. The source full-camera art is itself PixelLab job `b98afbf3-d88d-4c24-bb6b-9061c70e5825` (see the V25 camera gate).

Map-object job `8b5c3803-2ae2-4aa2-9a55-0b1ea53567d2` from the same crop was rejected for a bright red, radial petal crown; its source trial is saved as `docs/design/art_trials/bamboo_v27/canopy_map_object_rejected.png`, SHA-256 `93813613C967A12C45813C9BDB54005CAE4C1A8FE28C7340EADDEAA947A8345C`. Neither the rejected object nor blueprint pixels render in the preview. The admitted transparent edit overlays the still-baked tree only in the isolated preview; the ground/trunk separation and normal encounter art gate remain open.

## Northwest bamboo culm variation V38 (2026-09-28)

PixelLab Pro Flash object `73cf7929-cdd6-409e-91e8-0f76ac10d2fb` (job `c8ff846c-b734-4d73-aebf-875c7820728f`, seed `260964`) produced a transparent 160×192 high-top-down segmented culm cluster. PixelLab `reduce_colors` job `e5e96b70-4b9e-466a-ae4b-b5d9e36a9a31` matched the exact palette from the accepted `bamboo_culms_bare_160.png` source with no dithering, yielding a 26-color PNG. The trial and native-size actor contact sheet are in `docs/design/art_trials/bamboo_v38/REVIEW.md`.

| file | PixelLab object/image | size | SHA-256 | status |
| --- | --- | --- | --- | --- |
| `biome_props/bamboo_culms_nw_v38.png` | object `73cf7929-cdd6-409e-91e8-0f76ac10d2fb`, palette image `e5e96b70-4b9e-466a-ae4b-b5d9e36a9a31` | 160×192 | `635883F39E40E06837859F9372C3E48D76D13E9BC707AA73A85F2E281C8AC7E2` | scoped-accepted through one `world_prop.tscn` instance in Bamboo's northwest scene; full northwest-loop and regional art acceptance remain open; see `labs/standalone_qinghe/evidence/scene_migration_sf07/BAMBOO_V38_EVIDENCE.json` |

Two accompanying Pro Flash explorations were rejected before runtime: object `bafc7539-d8ff-4fdb-8856-39d0138c5891` had radial palm crowns, and object `3d49d8e8-372f-4e6f-a585-800a3426da17` repeated that foliage shape as a low band. They are not project assets. This iteration does not add an interaction or alter any action anchor.
