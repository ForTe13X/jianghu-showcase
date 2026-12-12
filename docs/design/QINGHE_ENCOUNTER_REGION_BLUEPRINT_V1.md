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
