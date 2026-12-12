# Encounter Scene Migration: SF-02 Static Bamboo Scene

**Status:** Implemented in the standalone copy as an editor-visible authoring scene. At SF-02 completion the normal Main/Encounter route was unchanged. SF-05 now selects the instanced Bamboo view in Main while keeping other locations on the legacy renderer.

## Scene composition

`res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn` is a 2048×1152 region scene built from the current Bamboo catalog and layered-renderer output. It exposes a 64×36 `TileMapLayer` with 32px cells, the original atlas-backed grass, an atlas-derived transparent curve detail, the 688×384 district landmark, a `Props` y-sort group, `Spawn` at player-foot region `(978,691)` (legacy TextureRect top-left `(966,658)`), and nine action anchors in their existing region/district coordinate scopes.

The 56 scenery children are instances of `components/world_prop.tscn`: fourteen accepted Bamboo v1 objects and eighteen retained legacy props plus twenty-four legacy nature sprites. `WorldProp` carries each native texture and foot-relative placement. Its editor tool script builds collision shapes from the existing 36 scenery blocker bases; five district bases add five shapes, for 41 blocker rectangles total. The stone pavilion instance is labeled `察看石亭`. SF-04 adds three catalog-bound patrol actor instances and nine reusable interaction-anchor instances. SF-05 later mounts this map in Main for Bamboo only.

The bake runs the existing `LegacyEncounterView` for the Bamboo catalog entry and reads its finished layered composition. It generates only a route mask from the existing 32px path atlas and current curve painter. The mask references the saved PNG through a tiny `@tool` Sprite2D script, avoiding a 12MB raw embedded image. No new world content, encounter rules, state, RNG, or PixelLab art was introduced. The prior PixelLab Bamboo production art remains the source for the district layer.

The 32px atlas and 64×36 grid deliberately follow the current runtime. The older supplied SF-02 recipe names a 64px atlas and a 32×18 grid; using those would change the visible and editable terrain baseline.

## Verification and evidence

At the SF-02 evidence point, focused GUT runs passed: static map 1/1 test and 15 assertions; layered-region regression 4/4 and 87 assertions; Encounter screen regression 15/15 and 474 assertions. Later slices expanded these suites; the current composition and runtime set is 21 tests and 654 assertions.

The two PNGs in `labs/standalone_qinghe/evidence/scene_migration_sf02/` are renderer captures of the saved static scene: a full-region overview and a district detail at 1280×720. They are Godot SubViewport captures, not screenshots of the editor UI. The earlier SF-01 normal-runtime input capture remains available in `scene_migration_sf01/encounter_view_transition.mp4`; it shows the existing live Encounter view rather than this authoring scene.

The Godot MCP Pro 1.16.0 source add-on was already present and enabled in this standalone project; its 45 non-UID files match the supplied ZIP. Its companion server and Node dependencies are installed at `D:/Documents/Dev/godot-mcp-pro-v1.16.0/`, the bundled `doctor` succeeds, the TypeScript server builds, and the production dependency audit reports zero vulnerabilities after semver-compatible lockfile fixes. The project-scoped `.mcp.json` points to that server. During this slice the Codex Godot connector still reported the separate Living Town editor, so no MCP command was sent to that editor.

Exact commands, hashes and scope limits are recorded in `labs/standalone_qinghe/evidence/scene_migration_sf02/EVIDENCE.json`.

## Remaining

At SF-02 this scene had not replaced the runtime-generated Bamboo layers. SF-05 now mounts it through the stable Encounter host for Bamboo only and passes Main's existing narrative, scavenge, and battle handoff tests. Same-view review against the retired renderer, the other five encounter profiles, buildings/interiors, additional furniture interaction, export, and human playtest remain open.
