# Synced CC0 & Original PBR Material Ingredients (`rust/assets/pbr/`)

Binary `.ktx2` files (`162` total: `145` root PBR textures + `17` relative `shared_pbr/*.ktx2` GLB
dependencies, gitignored) and `4` curated classical interior/dockside `.glb` files under
`rust/assets/pbr/props/` are excluded from Git bloat and synced locally via:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools\art\sync_pbr_ingredients.ps1
```

## Provenance

- **Poly Haven CC0 scanned surface & shared PBR triples** (`grass_ground`, `forest_floor`,
  `brown_mud_dry`, `sandy_gravel`, `wood_floor`, `roof_tiles`, `roof_slates_02`, `red_brick_03`,
  `weathered_plank_siding`, `aged-wood`, `oak-timber`, `bare-steel`, `brass`, `copper`, `leather`,
  `linen-fabric`, `porcelain`): CC0 1.0 Universal (https://polyhaven.com/license).
- **Sibling `survival-lab-audit` original procedural/field PBR kits** (`regional-cut-turf`,
  `regional-pasture`, `woodland211-floor`, `natural-forest-litter`, `natural-dry-loam`,
  `park-setts`, `yard-drain-stone`, `tower-dressed-stone`, `corner-clay-setts`,
  `yard-graded-stone`, `residential-limestone`, `upper-limewash`, `library138-reading-oak`,
  `upper-strip-oak`, `auditorium-plaster`, `door-timber`, `water-nor_gl`, `oak-spray`,
  `birch-spray`, `oak-{bark,normal,arm}`, `birch-{bark,normal,arm}`, `woodland-bough`,
  `prairie-understory`, and weathering decals `curb-gutter-dirt-01/02`, `leaf-scatter-01/02`,
  `plinth-moss-01/02`, `plinth-damp-01`, `mud-track-01`, `puddle-01`): synced locally from
  `E:\Dev\Bevy\survival-lab-audit\bevy-survival-lab\assets\kits` (all documented in that repo's
  `assets/kits/README.md`).
- **Curated classical textured props (`props/*.glb`)**: `market-crates.glb` (Poly Haven *Wood
  Planks* CC0), `gallery-stoneware.glb`, `marsh-rug.glb` (original woven crane parlor rug), and
  `river-print.glb` (original blue-heron linocut wall print).
- **Proprietary assets**: none.
