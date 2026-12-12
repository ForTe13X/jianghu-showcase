# ADR-0040: Seven Qinghe hexes enter their local scenes

Status: accepted for the current owner-directed slice (2026-10-13).

## Context

The owner wants a RimWorld-like world of hexagonal submaps. A selected hex must lead to an explorable local scene, while battle remains controller-first realtime ACT on an unrotated square grid. The current world already has seven durable Qinghe tile identities, six travel edges, six authored encounter-tile scenes and a separate Qinghe Town scene. Its older generated hex atlas is a read-only preview, not thousands of playable places. The owner chose to complete these seven before expanding the world. A world hex is a macro travel and entry container, not a one-landmark biome class: its local scene may be a large connected map with several named, explorable subareas and locations.

## Decision

World displays the seven canonical `tile.qinghe.*` locations as one contiguous flat-top hex cluster, scaled across the regional painting's settlement, road, escort, temple, foothill and grave terrain. A control is bound to each exact source tile ID. Current-location activation requests entry to that tile's existing local scene: Town opens the Town scene; the other six open their authored encounter-tile scene. The map receives current-scene eligibility from `WorldScreen`; an ineligible field entry is disabled and labelled, while Town's recovery scene remains enterable. Main rebuilds the context from the live state and checks the current tile. Entry changes the mounted view, not world time, resources, RNG or save bytes.

For expanded local maps, bamboo roads, Buddha cliffs, temples, foothills, escort bureaus and cemeteries are candidate subareas or locations inside a hex scene. They are not six mandatory hex types, and one local map may contain several of them along connected paths. Local location identity and local movement topology stay distinct from the parent hex identity, world adjacency and travel transaction.

Neighbor activation retains the existing two-press route quote and the Journey screen. Only Journey's confirmed travel can call the owning world transaction. A hex edge is visual geography; the source WorldGrid and validated travel offers still decide permitted routes. Unknown and nonneighbor sites cannot grant movement or reveal hidden world facts. Controller focus can reach the current hex as well as available neighbors, and the current hex communicates Enter separately from Travel. Region zoom focus transfers to the nearest source-authorized route only while the player still owns focus through the automatic camera-control handoff; choosing another tab or camera control cancels that transfer.

For this slice, the seven source coordinates are projected to curated axial hex cells. This is presentation state keyed by the supplied coordinates, so a changed source position moves its visual hex and route lines. It does not migrate the existing four-neighbor world topology or save schema. The generated 77×62 atlas and its dive panel remain detached inspection tools; they are never advertised as playable world content. The idealized [seven-hex concept](E:/Jianghu/design_review/world_battle_scale_revamp_20261013/concepts/qinghe_seven_hex_to_mass_grave_v3.png) guides geography and scale, but its labels and input hints do not author runtime facts or controls.

## Expansion seam

An eighth playable hex requires an authored canonical identity, local scene/content, world adjacency and travel offers, discovery/fog rules, and save compatibility before its control appears. The local scene contract must support a substantial explorable map and multiple internal named locations without minting a world hex for each point of interest. At that point, the current coordinate projection and four-neighbor grid must be deliberately replaced or migrated to a six-neighbor domain topology; a painted or generated hex alone cannot enter the world graph. Existing seven-tile saves and active battle identities remain valid through this first slice.

## Evidence boundary

Focused tests must cover all seven local entry intents, current-tile validation, route gating, coordinate projection and view-only entry. Native 640×360 and 1280×720 captures must show controller focus and actual local scene mounts. Separate initialization fixtures may demonstrate all seven entries, but must be labelled as such rather than presented as one continuous paid journey. Exact checks and any remaining visual limits belong in current STATUS and the E: evidence packet.
