# Escort V19: macro land-use mask trial

Date: 2026-10-03. Standalone project: `D:/Documents/Dev/jianghu-standalone-20260924`. This opt-in scene descends from V12. It leaves the normal Escort PackedScene, the approved yard painting, route curves, actors, action anchors, collision, save data and RNG ownership untouched. No PixelLab call was made.

## Composition and visual evidence

The [macro brief](ESCORT_V19_MACRO_BRIEF.md) sets the 2048×1152 composition. `escort_wang_ground_v19.gd` uses the existing native 32px Wang soil/grass atlas with narrow soil at the yard edge, soil tied to the three existing Bézier roads, irregular eastern worked-field margins and continuous west/south grass. V19 replaces only the candidate's V8 ground mesh and reuses the V13 edge feather on the separate yard backdrop. The mesh has no collision or interaction code.

Native Godot Movie Maker captured the [whole map](escort_macro_candidate_v19_full.png) and [south gate](escort_macro_candidate_v19_gate.png) at 1280×720; both eight-frame runs exited 0 without logged script or render errors. Compared with [V12 whole map](escort_macro_candidate_v12_full.png), V19 removes the isolated brown soil wedges northwest and southwest of the yard and narrows the rectangular soil halo. The western forest now sits on a more continuous grass mass. The yard painting still has a straight top and side silhouette. Both eastern crop blocks still read as rectangular brown plates. At the gate camera, a bright green wedge and obvious repeated crack clusters remain where the south road meets the side routes. V19 is a useful diagnostic of **ground ownership**, not an accepted region image. The agent's Godot MCP Pro client could not bind a port in 6505–6509, so its captures used the separate Godot 4.6.2 console process. The root task's Godot MCP Pro client subsequently compiled `escort_wang_ground_v19.gd` successfully and confirmed the standalone project connection.

## Gameplay evidence

The exact V19 candidate was mounted in Main for an ordinary-input south-gate walk over 12 baked Bézier samples to foot `(1051.891,1103.874)` and back into the yard. Godot exited 0 and logged unchanged canonical state and world RNG. The [503-frame H.264 recording](escort_south_route_v19.mp4) is 1280×720, 60 fps, 8.383333 seconds, SHA-256 `7B36DC0C590FC02497A48521ACB0562E33242A5CA5B7E1BBF9D19F17E0340EA2`. The reviewed [four-second frame](escort_south_route_v19_4s.png) confirms the moving-camera material defects. This run establishes south-route movement only; it does not retest the east milestone, west forage or patrol Battle on V19.

## Next macro ownership map

| Element | Next coherent pass |
| --- | --- |
| Yard silhouette | Resolve the 688×384 sheet edge against the surrounding grass and wall footing at native camera scale; keep the approved buildings and gate geometry. |
| South route taper | Coordinate the gate apron, road core, side shoulders and three-way junction as one continuous material family. Remove the bright wedge and repeated crack blocks visible in the V19 moving camera. |
| East field plates | Shape one connected agricultural zone around both crop blocks and farmstead with irregular margins, paths and hedges, then inspect the east milestone camera. |
| West shelterbelt | Retain a dense, navigable forest mass and add varied understory only after the route and ground boundaries read clearly. |
| Shared ground boundaries | Make soil/grass/road contacts from one native-scale palette and transition rule across the 2048×1152 map; check the same gate, west and east cameras before adding furnishings or props. |

Keep V12 as the currently route-proven Escort candidate and V19 as opt-in visual evidence. A new art pass must clear the whole-map silhouette and at least one representative gameplay camera before normal-map admission. The historic V12 east/west recordings cannot establish those actions on V19 by inheritance.
