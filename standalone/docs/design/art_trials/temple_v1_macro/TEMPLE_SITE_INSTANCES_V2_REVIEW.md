# Temple site PackedScene composition V2 — 2026-09-30

## Scope

`temple_site_instances_v2.tscn` is an opt-in editor-visible composition of the existing native Temple map and separate woodland ground, feathered understory, layered Bézier road, terrace foundation, and 81-tree forest PackedScenes. The architecture markers identify the hall, two wings, courtyard and south stair for later decomposition. The normal `ruined_temple.tscn` remains unchanged. V2 excludes the rejected 64px courtyard-floor apron.

The earlier MCP editor-save diagnostic `temple_site_instances_v1.tscn` serialized nested `@tool` meshes and children into 530,024 bytes. V2 references the component PackedScenes in 2,057 bytes. It was opened and inspected through Godot MCP Pro without resaving; the scene tree contains the native actors, collision, action anchors and all 81 forest instances. MCP Pro validated `temple_south_road_v2.gd` and `capture_temple_site_instances_v2.gd` as compiling. The road's reusable PackedScene builds the established layered mesh from the existing cubic Bézier curve.

## Visual evidence

Godot 4.6.2 rendered `temple_site_preview_v2.tscn` at 1280×720/60fps with the 640×360 native viewport scale. `temple_site_preview_v2.png` was extracted from its eight-frame Movie Maker output and inspected. The site visually matches the earlier V18b composition. The forest mass, stair, route, actors, and terrace layers appear, but the painted Temple master still makes a hard top/side rectangle against the woodland ground. The repeated leaf-litter material and two-tree family remain provisional. This screenshot supports component assembly and visual diagnosis, not art acceptance.

## Gameplay evidence

`capture_temple_site_instances_v2.tscn` mounts those same component PackedScenes under the Main-host native Temple map. Its Godot Movie Maker run recorded 354 frames at 1280×720/60fps; the H.264 file is `temple_site_instances_v2_action.mp4` (5.9 seconds). The driver moved the player by ordinary input from the south stair along the outer approach, followed the live `wild_engage` anchor, and pressed E. The log reports canonical Battle entry and a valid game state. Its pre-action state hash and world RNG cursors remained unchanged. Inspected frames at 1.5 and 3.5 seconds show the stair/route approach; the 5.3-second frame shows Battle. The recording does not prove a full travel loop, save/Continue, human playtest, or production art acceptance.

The battle frame still has overlapping labels; that is an existing UI defect outside this composition change.

## Files and checks

- `temple_site_instances_v2.tscn`: SHA-256 `21FC6FAEFC887B64222525D5005DB84E32784C499F162DBFEAEFEDF557C95D65`.
- `temple_site_preview_v2.png`: SHA-256 `125D11028A7A49B132FDEF01B8AD926C52472F750DDC6F047727A0B1C4BB589D`.
- `temple_site_instances_v2_action.mp4`: SHA-256 `C36471F33AA6F0B685D67A8E2195E2553FBEF90D2584C0F3C9FB8E6DA3DDF75A`.
- `temple_site_preview_v2.log` and `temple_site_instances_v2_action.log` hold the Godot run receipts.

Next macro gate: separate the painted courtyard and architecture from the rectangular master, then resolve their ground, elevation and forest contacts in the full-region composition. Review one connected transition at native moving-camera scale before generating furnishing or prop families.
