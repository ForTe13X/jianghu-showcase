# Qinghe encounter-region blueprint V1

![Qinghe Bamboo Pass region blueprint](QINGHE_ENCOUNTER_REGION_BLUEPRINT_V1.png)

This sheet is the visual anchor for the next encounter-map implementation pass. It describes composition, traversal, density, and activity rhythm before production assets or runtime layout code are changed. The current authority boundaries remain unchanged: the atomic world tile owns resources and encounters; the encounter screen owns transient local movement, patrols, collision, and camera state.

## Fixed spatial frame

- Region: 2048×1152 logical pixels.
- Planning grid: 32×18 cells at 64 pixels per cell.
- Landmark district: the existing native 688×384 detailed scene remains embedded near the center without scaling.
- Primary movement: one continuous north–south road joins both region exits.
- Secondary movement: a western bamboo loop and eastern field/rock loop reconnect to the main road. No decorative path may terminate without a readable destination, encounter, or return route.

## Biome composition

| Zone | Role | Required read |
| --- | --- | --- |
| Northwest bamboo | Dense boundary and patrol cover | Layered bamboo depth, two narrow entrances, intermittent sight-line breaks |
| Central district | Main visual anchor | Hamlet, pavilion/shrine, bridge, water edge, and road junction read as one resident place |
| Eastern fields | Satellite habitation | Cultivated plots, two small structures, forage space, and a clear connection to the district |
| Southwest wetland | Slow exploration pocket | Pond/reeds, raised footpath, forage node, and an alternate return to the spine |
| Southeast rocks | Risk and reward pocket | Cliff boundary, hostile camp, hidden cache, and controlled approach sightline |

## Activity rhythm

The first visit should reveal the district and exits immediately, while optional spaces unfold along the two loops:

1. A clue sits before the central junction and explains why the player may leave the road.
2. A patrol loop crosses cover instead of standing on an interaction marker.
3. Forage sites occupy the eastern field and wetland, both reusing the tile's canonical scavenge authority.
4. The battle pocket is visible before entry and has room for approach, warning, and explicit engagement.
5. The hidden cache sits beyond the battle sightline so discovery follows spatial exploration.

## Camera and visibility checks

- Every 640×360 logical camera frame should contain a navigable direction, one strong landmark, and no more than two competing action markers.
- Tall vegetation may cover a character's upper body but its collision footprint must preserve a readable route around the base.
- Road edges must use continuous PixelLab transitions. Whole-cell staircase turns are rejected until corner and junction tiles exist.
- Biome edges should overlap through vegetation, rocks, water, or cultivated margins rather than meet as bare rectangular bands.

## PixelLab production list

Produce and approve a small coherent kit before implementing the branch layout:

- road corners, T-junctions, narrow footpaths, and bridge approaches;
- bamboo boundary variants with matching trunks, canopy values, and contact shadows;
- wetland reeds, stepping boards, bank transitions, and shallow-water details;
- field rows, low fences, hay/produce props, and one satellite cottage variant;
- cliff ledges, broken stairs, shrine fragments, hostile cover, and a cache entrance;
- small clue, forage, cache, and danger markers matching the current concise HUD.

PixelLab remains the production asset factory. Generated concept art is planning evidence and must not be sliced into runtime assets.

## Admission checklist

- Runtime layout can be compared side-by-side with this sheet at world, region, and encounter zoom levels.
- Both exits and both loops are walkable with collision enabled.
- District, road, and biome transitions remain continuous at native scale.
- Clue, forage, cache, patrol, and battle anchors remain separated and reachable.
- The resulting map preserves save, RNG, resource, encounter, and topology contracts.

Blueprint PNG: 1672×941, SHA-256 `B92471BFFE90B33CC1B67F6132FC00487C5E52F94916919EA00279050EACDB72`.

Generation method: OpenAI built-in image generation, `infographic-diagram` concept sheet. Production terrain, structures, props, sprites, and UI continue to come from PixelLab.

## Bamboo pass implementation slice (2026-09-23)

The bamboo pass now has a western bamboo/wetland route and an eastern field/rock route. Both branch from the north road, go around the native district, and reconnect before the south exit. The runtime selects native road corners and junctions from the existing PixelLab 64px Wang atlas using its recorded corner layout; it never scales or slices the concept image. Existing PixelLab pond, farmstead, rock, and bamboo props were moved or cleared from the walkable branch corridors. The clue sits near the north junction; separate wetland, field, battle, and hidden-cache markers spread activity across the loops. All three collection markers share the atomic tile's existing scavenge pool and cooldown.

The focused GUT test walks both complete loops with collision enabled, checks both exits and outer marker density, and verifies movement and patrols do not advance canonical state or RNG. The first runtime comparison frame is `reports/shots/encounter_bamboo_branch_south_v13.png`.

The next art pass added four native-size PixelLab objects: a dense bamboo boundary, wetland footboards, cultivated field, and rocky cache entrance. Their reviewed source IDs and SHA-256 values are in `godot/labs/skeleton_lab/assets/encounter_tiles/PIXELLAB_PROVENANCE.md`. Collision follows the images' walkable openings, and generated groves stay clear of authored landmarks. Runtime evidence is captured in `reports/shots/encounter_bamboo_kit_wetland_v14.png`, `encounter_bamboo_kit_field_v14.png`, and `encounter_bamboo_kit_cache_v14.png`. Smaller marker icons and more varied transition details remain open for a later art pass.

## World-to-encounter readability pass (2026-09-23)

The four runtime captures in `reports/shots/RECIPES.md` now show one site at world, Qinghe, atomic-cell, and encounter scales. The world and region views locate Bamboo Road in Qinghe. Its atomic preview uses a forest palette and PixelLab bamboo landmark, labels the two loops, and displays their route overview. The encounter header repeats that overview and marks the player's current position as they walk.

Both overviews draw the branch lines from `SkeletonEncounterTileCatalog.BAMBOO_BRANCHES`, the same coordinates used by the encounter terrain. The atomic preview remains a deterministic 76×26 generated cell with continuous neighboring seams; the actual walkable route is the authored 32×18 encounter region. The overview makes that distinction visible without changing the world grid, save data, RNG, or encounter authority.

## Terrain readability correction (2026-09-23)

The earlier 64px Wang atlas rendered as a broad road with raised cliff-like verges. The runtime now paints the same authored 64px route coordinates onto a native 32px PixelLab path kit, using its actual N/E/S/W connection rules. Ground and road share one flat plane, short spurs reach the wetland, eastern field, rocky cache, and temple shed actions, and all 32px source tiles are copied into one field image at native scale. The district masters remain 688×384 at 1:1 scale. Directional props no longer flip horizontally. Visual evidence and tests are recorded in `reports/demo/encounter_routes_v18.md`.

## Zone alignment pass (2026-09-23)

The accepted reeds and egret now belong to the southwest wetland, hedges to the eastern field margins, and scrub and wind-bent pines to the southeast rocky pocket. Five additional bamboo groves thicken the northwest boundary. These are native PixelLab objects placed around, rather than over, the authored loops and action approaches. The completed captures, bamboo-only MP4, verification results, and remaining seam/road limitations are recorded in `reports/demo/encounter_bamboo_blueprint_v21.md`.

The following foliage correction removes the generic grove's radial palm-like crown and the boundary's top leaf rosettes using native PixelLab variants. A short alpha transition softens the district master's rectangular edge; route geometry and the 688×384 source pixels remain unchanged. The runtime comparison and recording are in `reports/demo/encounter_bamboo_foliage_v22.md`.

The next path pass paints the Bamboo Pass road with native dirt pixels from the approved 32px PixelLab atlas along rounded centerlines. It keeps the authored branch waypoints, loops, and gameplay authorities, while replacing whole-cell visual stair turns with narrow curves. The eastern field spur reaches the gate. The district backdrop edge now uses a wider irregular pixel fade. Screenshots, a 15-second route recording, tests, and remaining material-edge limitations are in `reports/demo/encounter_bamboo_curved_road_v23.md`.
