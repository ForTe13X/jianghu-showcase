# Temple district silhouette V3–V4 review — 2026-09-30

## Macro change

The approved PixelLab source `ruined_temple_wilderness_688x384.png` remains byte-identical (SHA-256 `42E464F249B5C0E7A2F5BE8BC1E22FFACDAAAA0F1FAB0A6FFC48B90736980970`). `temple_district_silhouette_v3.tscn` instead samples it through a feathered, textured `MeshInstance2D` whose 8px grid follows a hand-authored hall/wing/terrace/stair outline. The original rectangular backdrop is hidden only in the opt-in V3/V4 composition. The woodland, understory, Bézier road, forest PackedScene, native actors, blockers and action anchors remain separate. This is Godot compositing of PixelLab art, not a new generated asset or a claim that the architecture is fully decomposed.

V3 removed the obvious sky rectangle, but its four earlier retaining-wall underlays read as detached modules in the moving south-stair camera. V4 inherits V3 and hides that underlay while preserving the painted terrace and route. Whole-region `temple_site_preview_v4.png` and moving frame `temple_site_instances_v4_action_0_5s.png` were inspected; they show a more coherent stair-to-road contact and no free-standing wall row. The full-region render still has a somewhat soft roof contour, two visibly repeated tree silhouettes, repeated woodland leaf motifs, and incomplete side/ground contact. V4 is a useful macro candidate, **not production art acceptance**. The normal Temple map and its original source image are unchanged.

## Runtime evidence

Godot MCP Pro compiled the silhouette and capture scripts and opened `temple_site_instances_v4.tscn`. Godot 4.6.2 Movie Maker recorded `temple_site_instances_v4_action.mp4` at 1280×720/60fps, 354 frames (5.9 seconds). In Main, ordinary movement reached the live `wild_engage` anchor; E entered the canonical Battle screen, the state remained valid, and pre-action state hash/world RNG cursors were unchanged. The recording tests this route and action only. It does not prove all Temple interactions, collision at the recontoured edges, save/Continue, end-to-end travel, or a human playtest.

## Reproducible files

- `temple_site_instances_v4.tscn` is the editor-visible opt-in PackedScene; SHA-256 `541EDF41DBF10B4B56565A1A2B100F92A062D14D2E2495704E735187AA11AFE9`.
- `temple_district_silhouette_v3.gd` contains the contour and mesh sampling; SHA-256 `766FF2FA7D785898F08D088E534A4E6F2B8AFF6E5E998A1B24704069F35EDBE5`.
- `temple_site_preview_v4.png` is the inspected full-region still; SHA-256 `E86C1B12C1211144DAC4664C7588660FF1AC10B20AA763A0752ECECCCBBB18FF`.
- `temple_site_instances_v4_action.mp4` is the inspected Main-host H.264 gameplay capture; SHA-256 `804D9503C72BE8245710D466388EBE8CCD1F5EFE3CC185DD71B777FFD3DFBDE6`.
- The matching `.log`, `.avi`, V3 comparison PNGs and native-scale `temple_site_native_v3.png` remain next to these files.

The next architecture step is to author true independent hall, west/east wing and courtyard assets at one agreed projection, then replace the temporary silhouette while keeping the scene-level interaction and blocker owners. The ground material needs a larger nonrepeating variation strategy before normal-scene admission.
