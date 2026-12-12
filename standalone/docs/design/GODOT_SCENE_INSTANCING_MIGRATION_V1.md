# Godot scene instancing migration

Date: 2026-09-27  
Project: `D:/Documents/Dev/jianghu-standalone-20260924`  
Status: All six Encounter profiles select native map PackedScenes. Town now composes its world, selected site shell, six enterable facades, furnishings, street props, market goods, actors and player from reusable scene instances. The implementation follows [Godot's instancing guide](https://docs.godotengine.org/en/stable/getting_started/step_by_step/instancing.html); remaining painter-backed content and project gameplay systems are still being migrated in reviewable slices.

## Reference and current structure

Godot's [Creating instances guide](https://docs.godotengine.org/en/stable/getting_started/step_by_step/instancing.html) recommends organizing the game around what the player sees and composing those visible elements from PackedScenes. Its open-world example nests rooms into houses, houses into a settlement, and the settlement into terrain. It also recommends keeping the game logic close to the scenes that represent those elements.

This copy applies the approach at both the screen boundary and inside visible worlds: `main.gd` instantiates packed menu, Town, Journey, World, Battle and Encounter screens; Town and all six Encounter maps compose reusable children in editor-visible PackedScenes. The normal Bamboo layer includes instanced PixelLab props with authored contact footprints.

Town still has painter-backed terrain and non-enterable structures around the selected cutaway. `qinghe_town.gd` retains HUD and interaction behavior, while `QingheTownLayout` owns site, floor, furnishing and collision records and `QingheTownArt` supplies existing raster regions. Its shared Y-sorted instance layer now handles the migrated buildings, furnishings, props, actors and player; remaining conversions must preserve foot-depth order, roof cutaway, and alignment between authored solid cells and interactions.

## Target scene tree

```text
Main
└─ current packed screen
   └─ Qinghe Town
      ├─ World
      │  ├─ ground and route layer
      │  └─ Y-sorted site objects
      │     ├─ enterable building instances
      │     │  └─ selected interior / floor
      │     │     ├─ furnishing instances
      │     │     └─ named actor instances
      │     ├─ street prop and house instances
      │     ├─ ambient actor instances
      │     └─ player instance
      └─ HUD CanvasLayer
```

Town layout records remain the geometry authority. The screen continues to ask Main for validated travel, inventory, law, recovery, rest and save actions. The scene instances own their visible sprite, shadow, animation frame and presentation pivot; they do not create a second game-state or RNG authority. A Y-sorted world layer must preserve the existing foot-contact ordering across actors and props.

## Migration slices and acceptance

1. **Town world, furnishing and actor composition — implemented.** TS-01 through TS-06 add the World boundary, shared depth layer, reusable furnishing/actor visuals, site and enterable facade scenes, and street/market prop scenes. Placement, collision, input, interaction and persistence remain with Town layout and Main.
2. **Encounter map composition — implemented across all six profiles.** SF-01 through SF-11 migrate all six map selections to editor-visible native PackedScenes. Reusable actors, players, blockers, props and catalog-bound action anchors keep presentation structure inspectable while Main/game-state services retain canonical actions and RNG.
3. **Continue the content migration.** Convert remaining painter-backed Town structures and deeper actor behavior as cohesive reusable scenes; extend corresponding object composition where remaining regions need it. Preserve art provenance, depth/contact behavior, footprints and authored layout ownership.
4. **Verify each accepted slice.** Keep focused scene and interaction tests, normal Main-host input recordings, inspected stills and provenance together. Run broad regression at stable integration points; do not treat one component conversion as project completion.

Each slice must keep current Main actions and persistent state authoritative, preserve pixel dimensions and art provenance, and include current screenshots plus a normal gameplay recording. Complete the full regression after a set of slices settles; do not call one prop conversion a project-wide refactor.

## Implemented Town slice

TS-01 added the `World` PackedScene under the Town screen. TS-02 added its Y-sort-enabled `DepthSort` layer and separate overlay for interior elements. TS-03 extended the same layer to exterior scenery, buildings, market objects, ambient actors and player. TS-04 moved the selected interior cutaway into `qinghe_town_site.tscn`, which composes separate Floor and Architecture drawing layers. TS-05 replaces the six enterable outdoor facade painters with `qinghe_town_building.tscn`, which composes a Sprite2D facade, contact shadow child and conditional Sprite2D porch. The exterior backdrop still paints terrain and non-selected structures around the selected cutaway; sorted child instances render at contact Ys; the overlay paints dimming, focus affordances and labels afterward. The HUD remains in its `CanvasLayer`. Town owns movement and transient projection values; `QingheTownLayout` owns local geometry; Main and game-state systems retain canonical actions, save and RNG ownership.

Furnishings instantiate `qinghe_town_furnishing.tscn`, which contains an inspector-visible `Sprite2D` and shadow painter. A sprite descriptor from `QingheTownArt` preserves the existing atlas region, destination rectangle and PixelLab special texture. Actors instantiate the reusable `qinghe_town_depth_visual.tscn` and retain the current sprite-sheet draw routines. A Town screen test checks the Y-sort layer, Post Station instance count, ledger scene identity and its layout-derived sort point.

The current depth-sorted scene collection covers interior furnishings/actors and exterior scenery, six facade scenes, market goods, street actors and player. A selected enterable interior's base floor and architecture live in a reusable site-shell scene; Town retains collision and authoritative layout records. TS-06 moves authored street scenery and junction market goods into `qinghe_town_prop.tscn`, exposing their PixelLab Sprite2D/atlas source, contact shadow and footprint while retaining placement, interaction and collision authority. Its full regression and gameplay captures are in `labs/standalone_qinghe/evidence/scene_instancing_sf06/`; the ledger prompt and route detail match TS-05 exactly, and the exterior has only small RGB pixel deltas. Remaining work includes additional non-enterable house/street structures, deeper actor scene composition, and the supplied plan's other world and interaction scope. Continue scene-by-scene against Godot's [official instancing practice](https://docs.godotengine.org/en/stable/getting_started/step_by_step/instancing.html), with reviewed production art and input-driven gameplay evidence.
