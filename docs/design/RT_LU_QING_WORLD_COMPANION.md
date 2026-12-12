# Lu Qing — finite World companion slice

## Playable result

Meet the real Lu in Qinghe, confirm a short patrol, travel through the actual hex region, explore the same graveyard terrain later used for continuous ACT, give Lu concise paused orders, save/resume the same attempt, retain actual terminal resources and return to Town for paid rest. [ADR-0048](../adr/0048-real-lu-qing-assignment-and-terminal-resources.md) defines ownership and compatibility.

The first route is **Qinghe → South Fields → South Marsh → Southeast Terrace → Mass Grave**, returning along the same corridor. These are existing neighboring hexes with actual TravelOffers. This finite content does not certify arbitrary global party travel. The new encounter `enc.qinghe.mass_grave_companion` is an authored composition with real Lu and three source-backed enemies; it does not relabel C02 or old D01.

## Visual and interaction target

[Whole-screen concept](E:/Jianghu/design_review/lu_qing_world_companion_20261018_v2/whole_screen_concept_v1.png), generated before UI implementation with the built-in image tool; SHA256 `f9b076aa528145def706fac6b50a1d59aa2075c1b972e2f70dc32097335b097a`. [Prompt](E:/Jianghu/design_review/lu_qing_world_companion_20261018_v2/concept_prompt_v1.txt). This is aspirational composition, not an exact geometry export or runtime proof. Its48Qi hero illustration is not a fixed gameplay value. Existing production atlases supply runtime pixels; no concept slicing or new PixelLab credits are assumed.

- Jianghu graveyard materials, orthogonal cardinal directions, visible grid across earth/stone/mud, raised western terrace and genuine stair connections.
- Follow camera at44 logical pixels per cell; actors and costs remain canonical when the viewport changes. Far enemies keep their actual anchors rather than moving into a screenshot.
- Compact hero HP/Qi, Lu HP and accepted order; no fictitious Lu Qi bar. Small overhead prepared icons preserve order. X plays the head, Y cycles; movement/guard/action commitments remain realtime. Pause/draft supports decisions and reserves a real side rail.
- Actual Lu identity uses the existing black uniform/red sash atlas. Its4direction idle frames are a disclosed static walk/action fallback. The hero uses existing genuine directional art where applicable.

## Terrain and threat

Shared source18×12 retains the three-route graveyard's physical rows, two directed stairs, fast stone8000bp and east mud18000bp. Southern `[8,10]/[9,10]` are explicit exits. The western `[3,7]→[3,4]` lightness link requires the actual learned/selected paid ability; availability never grants it. Initial friendly anchors are `[8,10]/[9,10]`; the saber, netter and crossbow begin `[8,6]/[8,2]/[15,4]`. Actual exploration poses become battle poses.

Enemy profiles preserve the actual `bamboo_ambush` bandit_b85HP/16Qi and bandit_a65/16, plus `grave_robbers` robber_a120/10. Loadouts remain thug/netter/crossbow. New spatial phases, enemy35poise and net60tick root are explicit starting tunes; source costs/cooldowns and median base power are pinned. Lu's authored profession is Qinna,96HP/0Qi,25poise. No healing skill is inferred from an occupation.

## Verification state

Implementation and qualification are in progress. Exploratory11-only snapshots deliberately exclude unfinished SourceV5 consumers; their passes do not qualify the final integration. Final native walkthrough, exact source checks, full regression and PR delivery will be recorded in current STATUS with failures/NOT_RUN preserved. Controller feel, general balance, final animation and performance have no claim from scripted evidence alone.
