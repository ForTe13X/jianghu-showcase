# PixelLab understory transition review

Status: rejected for the current flat-ground Bamboo map. Retained as source evidence; not imported into runtime.

## Request and output

- PixelLab job: `4d283651-d6ff-4d20-a2a4-264b653fd5a5`
- 64×64, 25-tile pro top-down transition set, linking the Bamboo moss clearing to denser understory.
- Base tiles: lower `c5eff284-6fcc-4b9c-911d-c63358041fa7`; upper `24849d89-1b0f-474f-88d6-ac82e03dc7f9`.
- The generator metadata identifies the export as `tileset15_4x8` and explicitly describes it as cliff tiles, with a cliff face in the map cell below the terrain boundary.

## Review

The selected upper-ground crop is flat enough to assess as a standalone texture, but the transition and junction crops contain vertical cliff faces. The current Bamboo candidate uses a single flat ground plane and layered 2D surface meshes; it has no terrain elevation or matching wall/collision convention. The transition set therefore cannot be used as-is. Attractive tile pixels do not establish compatible height, collision, navigation, or map behavior.

This follows PixelLab cookbook Recipe 4: declare projection, tile size, and height convention, then inspect the edge combinations in map context. The set failed the height-convention check before runtime integration. A later transition attempt should use an explicitly flat contact treatment, be painted in a disposable map with corners, holes, and narrow passages, and have its collision/navigation authored and checked separately.

## Provenance

- `metadata.json` retains the prompt, generation settings, per-tile corner rules, and source tile IDs.
- `tileset.png` SHA-256: `2B66ABFAB1DDADDAC3A4250EC85B1A1F2839558381A5ABEE51D04A33B5DE2C9F`
- `upper_tile_64.png` SHA-256: `3F130D34033633DC4D3B9AF6058638D611CA3864A65B083D5500740E6F760B4C`
- `junction_tile_64.png` SHA-256: `767C3E2926B8DD7B818FC6CDA8E48065AEA0A2662994E46D3A2D5BDB97BA0A35`
- `transition_tile_64.png` SHA-256: `8EE2DD3852400919BD63EEC29055B8F39D244AEC39DED94EFB812DC4B7D6F125`
