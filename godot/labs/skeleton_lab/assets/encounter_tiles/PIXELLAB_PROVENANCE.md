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

The six native landmark masters now sit inside 2048×1152 walkable encounter regions. The five fixed-column biome compositions retain PixelLab Pro tileset job `2f7b046c-27bb-4a57-95ae-430e1d04c562`, with `qinghe_forest_road_64.json` supplying its 4×8 atlas rectangles. Bamboo Pass uses the already reviewed Qinghe Town v3 flat dirt/grass atlas `../qinghe_town_v3/terrain_dirt_grass_wang16.png` (PixelLab job `5dcee0fd-cd1b-40fa-9874-9163d55069be`) at its native 16px cell size. Its Wang mask keeps grass as upper terrain and the path as lower terrain; a screen-local deterministic edge shader blends the 688×384 Bamboo district master into that field. Neither choice changes collision or canonical state.

Reusable transparent biome objects came from PixelLab map-object jobs: bamboo grove `7191eab2-440e-4377-9260-8192cc9154b3`, woodland canopy `b70ec921-e723-45e2-8b22-4b09c34d39a8`, mossy outcrop `c9ce3e99-b2f6-443f-8bcf-701cd176146b`, woodland pond `ea521154-9324-4b6b-95ee-a2833fc07c93`, and farmstead `f30e150a-cc0a-4025-9273-31e0756d4022`. Their deterministic placement and collision are presentation state derived from each existing template seed; they add no save field, canonical world fact, reducer action, or RNG cursor.
