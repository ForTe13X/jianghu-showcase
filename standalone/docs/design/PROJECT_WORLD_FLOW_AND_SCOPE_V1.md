# Project world flow and visual scope

**Purpose:** macro-scale review index for the standalone scene-first reimplementation. This is a navigation and visual-composition map, not a new gameplay authority. Screen routing stays in `SkeletonMain`; world/state/action rules remain in the existing game systems; visual layouts may be reorganized through reusable scenes without changing those rules.

## Playable flow

```mermaid
flowchart LR
    Menu[Menu: New / Continue] --> Town[Qinghe Town]
    Menu --> World[World map]
    Town -->|street / interior action| Town
    World -->|tile movement / action| World
    Town -->|validated gate exit| Journey[Journey]
    World -->|validated travel offer| Journey
    Journey -->|arrival| World
    Journey -->|arrival at Qinghe| Town
    World -->|enter encounter tile| Encounter[Encounter tile host]
    Encounter -->|talk / inspect / gather| Encounter
    Encounter -->|engage / hostile contact| Battle[Battle presentation]
    Battle -->|return to origin| Encounter
    Battle -->|return to origin| World
    Battle -->|return to origin| Town
    Encounter -->|leave site| World
```

The menu routes new runs to Qinghe Town and Continue to the saved location. Town and World request travel through Main-owned validated offers; Journey is the travel presentation and may route an ambush through Battle. Encounter actions return a validated action id to Main. Battle receives an explicit return screen. The diagram summarizes current routing in `labs/skeleton_lab/main.gd`; it does not add transitions.

## Scene hierarchy at the current integration boundary

```text
SkeletonMain  [GameState, save, screen routing, canonical action requests]
└─ one active SkeletonScreen
   ├─ Menu
   ├─ World
   ├─ Journey
   ├─ Battle
   ├─ Qinghe Town
   │  └─ World / DepthSort
   │     ├─ enterable building and selected site/floor
   │     ├─ furnishing / actor / street-prop instances
   │     └─ player
   └─ Encounter tile host
      └─ one selected region map
         ├─ ground and route layers
         ├─ shared Y-sorted actors, props and player
         ├─ blockers and action anchors
         └─ camera and HUD
```

Current contracts are documented in `GODOT_SCENE_INSTANCING_MIGRATION_V1.md`, `QINGHE_BAMBOO_PASS_INTEGRATION_BLUEPRINT_V2.md`, and the plan ZIP's scene/action contracts. Map objects expose their art and authored footprint in scenes; Town and Main continue to own layout geometry, collision, interaction requests, state, save and RNG.

## Region coverage ledger

All six world-site profiles resolve through `labs/skeleton_lab/encounter_tile_catalog.gd` to the stable Encounter screen. The 688×384 landmark master, reusable scene, and 2048×1152 region are distinct scopes; accepting a master image or a local camera proves neither the complete region nor its traversable route.

| World site / profile | Main landmark and canonical actions | Current macro evidence | Next closure gate |
|---|---|---|---|
| Qinghe Bamboo / `bamboo_pass` | District, west loop, north/south exits; talk, inspect, forage, trail clue, east/southwest resources, cache and patrol | Normal Bamboo composition and interactions; V49 reaches both loops and exits with Main movement, but its test sweep includes a long off-road leg. V50–V52 terrain studies rejected. | Reconcile the painted road graph with blockers, actor-width clearance and action approaches; derive a road-following gameplay sweep, then plan the district joins, water/road boundaries and ecology blocks before recapturing accepted art. |
| Ruined Temple / `temple_wood` | Ruined hall, incense shed, lantern; talk, Buddha-seat inspect, offering search, clue, forage and scavenger | Native encounter map and local routes/actions exist. Region loop branches are authored. | Southern stair/courtyard contact; then route both loops and outer interactions through the region. |
| Escort Farmland / `escort_farmland` | Escort yard, broken cart/cargo; injured escort, cargo search, looter battle and patrol | Native map/profile exists; three farm placements are authored. | Front gate/cart approach and road exit; then connect milestone, cart search and patrol. |
| Bandit Foothill / `bandit_foothill` | Camp and palisade; gate, stolen goods and patrol actions | Native map/profile exists; camp and outskirts sources exist. | South entrance against collision; then connect supply clue, forage and watch-shed approaches. |
| Burial Wetland / `burial_wetland` | Grave/hut/spirit gate; gravekeeper, gate, coins, clue, search and battle | Native map/profile exists; current region art remains a master plus generic outskirts. | Western excavation and wet-soil/drainage contact; then connect the outer actions and battle approach. |
| Cliff Approach / `cliff_approach` | Cliff master, stairs/platforms; inscription, sheltered-crevice search and guard | Native Main-host screen and CliffApproach PackedScene are mounted. | Verify walkable terrace/stairs against solid ravine/cliff; traverse upper/lower approach and complete loop. |

Town is its own scope: six enterable buildings, eight furnished floors, street/market props, exterior houses and canonical Town actions. Its reusable scene migration covers the World/depth boundary, site shell, six facades, furnishing visuals, actor-depth visuals and street/market props. Remaining macro review is continuous entry→interior→interaction→exit coverage across all sites, plus the painter-backed street and non-enterable structures. See the Town table in `STANDALONE_REIMPLEMENTATION_REMAINING.md` for the exact action/evidence ledger.

## Work order and gates

1. **World shape:** keep this screen flow and site inventory tied to the current catalog and Main routes. Resolve any mismatch against source before redrawing layouts.
2. **Macro routes:** draw complete maps with exits, loops, roads, water/solid edges and action approaches at player scale. Walk each connector with normal collision/input.
3. **Meso scene composition:** divide visible blocks/sites/interiors into clear reusable PackedScenes; specify shared edges, ground/depth ownership and foot-contact collision before art production.
4. **Micro production art:** use PixelLab for the specific accepted composition's ground, sprite, building, furniture and prop variants. Review in its real camera and verify corresponding interactions remain Main-owned.
5. **Acceptance:** current screenshots and gameplay MP4, focused tests for changed collision/actions/state/RNG, then end-to-end travel, battle, return and save/Continue coverage.

### Current next camera/map review

Use the Bamboo 2048×1152 plan at [`QINGHE_BAMBOO_PASS_INTEGRATION_BLUEPRINT_V2.svg`](QINGHE_BAMBOO_PASS_INTEGRATION_BLUEPRINT_V2.svg) as the macro canvas. First reconcile the painted road alpha, collision blockers, actor-width clearance, district overlap, water/solid edges, both loops, exits and every action approach. Keep collision/action coordinates from the catalog authoritative. Do not continue V52 patch work: its 640×360 base missed the audited doorway and seam gate, and current PixelLab Pro Flash inpaint supports a maximum 256×256 source. Route topology and material ownership must be composed before local patch repair or prop polish.

The consolidated review graphic is [`QINGHE_BAMBOO_PASS_CURRENT_ROUTE_LAYOUT_V1.png`](QINGHE_BAMBOO_PASS_CURRENT_ROUTE_LAYOUT_V1.png), generated by `tools/build_bamboo_current_route_layout.py`. It overlays the live road alpha, district master, five catalog action anchors, V2 concept routes and V49's 22 reached player-foot positions. Nineteen sampled V49 positions are within 16px of separate painted road, but sampled points do not establish the path between them. The west-to-center test leg `(480,608)`→`(978,608)` is 499px long with only 6 pixels on road alpha. Its district-art portion crosses the landmark tree roots; a lower straight line at `y=640` crosses the fallen-log band. V49 is reachability evidence for the tested targets only; its connecting polyline is not a design route. The district master draws over some road pixels and has a brown clearing at its local `(298,224)`; a connector underlay trial was rejected as redundant. The PixelLab west-approach test is rejected because it flattens the roots into a stripe; details and the clearance image are in [`bamboo_west_approach_v1`](art_trials/bamboo_west_approach_v1/REVIEW.md). The road alpha skeleton is shown in [`QINGHE_BAMBOO_PASS_ROAD_CENTERLINE_V1.png`](QINGHE_BAMBOO_PASS_ROAD_CENTERLINE_V1.png). Its five terminal candidates need graph grouping and collision/prop clearance review; skeleton geometry alone does not establish a walkable route. The 640×360 camera capture in [`V53 evidence`](../../labs/standalone_qinghe/evidence/bamboo_v53_route_aligned_crop/EVIDENCE.md) is a static diagnostic, not a gameplay frame.

**Macro decision before micro-art:** V54 proved the north-spine approach into the district clearing and the herbalist E narrative. V56 subsequently reached all 26 existing regional test targets, connected to the clearing through the x=1056 north spine, and completed the same interaction with canonical state and world RNG unchanged. The V55 stall at `(978,493)` was a bad straight-north waypoint choice; its alternate tested x=1056 approach succeeds. V56's inspected frames still show the macro problem: broad repetitive ground, sparse detached biome art, and a west connector crossing the district-edge composition. Preserve these captures as target-reachability evidence, not an authored route. The next design pass should establish connected region paths and continuous ground/road/water/biome ownership across the 2048×1152 map, then verify interaction approaches and collision at actor scale. Lock the local crop and create new micro-art only after that macro composition is coherent.
## Source anchors

- Main routing and single active screen: `labs/skeleton_lab/main.gd`
- Six profiles, sites, actions, region size and district origin: `labs/skeleton_lab/encounter_tile_catalog.gd`
- Region/block rectangles and production-art gates: `docs/design/QINGHE_BAMBOO_PASS_INTEGRATION_BLUEPRINT_V2.md`
- Scene-instancing structure and state/layout boundaries: `docs/design/GODOT_SCENE_INSTANCING_MIGRATION_V1.md`
- Per-task remaining scope and current evidence: `docs/design/STANDALONE_REIMPLEMENTATION_REMAINING.md`
