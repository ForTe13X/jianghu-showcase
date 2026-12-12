# World text-page backing V2

Date: 2026-10-02. Standalone project: `D:/Documents/Dev/jianghu-standalone-20260924`.

The seed-5 natural Temple round-trip recording exposed text-heavy World inventory and action tabs over a nearly black, detailed scene backdrop. Their text and buttons were legible individually, but the page did not read as a coherent information surface. The map already uses the full canvas and should keep it.

`world_screen.tscn` now has a noninteractive `PageBackdrop` behind the text pages, bounded to logical x=2..638 and y=40..284. A 1px warm-gold top rule marks its edge. `world_screen.gd` shows this backing only on Build, Inventory and Actions tabs; the Map tab continues to expose the full atlas. The existing 42px top and 76px bottom scroll clearances, button order, focus behavior, Main intent signals and state authority are unchanged. This uses color and layout, not a newly generated art asset.

The new `world_page_backdrop_v2.mp4` repeats the same normal seed-5 route as `../journey_temple_camp_v1/natural_temple_roundtrip_v1.mp4`: Town market E scavenge, Temple arrival at satiety 40, real inventory consumption to 60, reverse painted Journey and a valid exact saved Bamboo state at 20. Godot Movie Maker exited 0; the H.264 file is 747 frames, 12.45 seconds, 1280×720/60. `world_page_backdrop_v2_frame_0.png` and `_frame_1.png` are inspected Inventory and Actions frames. Compare the former with `../journey_temple_camp_v1/natural_food_pre_0.png`; the colored backing separates copy from world art and improves readability. `_frame_2.png` confirms the map is still unobstructed. The action page remains a dense one-column scroll; that broader information hierarchy is still open.

Godot MCP Pro 1.16.0 connected to this standalone editor, opened `world_screen.tscn`, and validated `world_screen.gd`. The focused World GUT run passed **156/156 tests, 2,229 assertions**, exit 0 (`world_page_backdrop_v2_gut.log`). After clearing historical editor output and validating again, the editor reported zero current errors. This focused check and one route capture do not replace full-project regression or other resolutions.

| Artifact | SHA-256 |
| --- | --- |
| `world_page_backdrop_v2.mp4` | `EBE51C2170F5A3147264A4D7C4DF37880FEA3A0D900FE227418C101A6A374E20` |
| `world_page_backdrop_v2_frame_0.png` | `F91ED57BC2901E97F8369A55C4F678C2D54805B8ADFBE4294878CDA1DFB1680A` |
