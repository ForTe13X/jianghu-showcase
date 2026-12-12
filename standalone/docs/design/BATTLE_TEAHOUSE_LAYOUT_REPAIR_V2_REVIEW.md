# Authored teahouse Battle room after shared header change

2026-10-02. A full standalone GUT run after the shared Battle header change reported 3,174/3,179 passing tests. All five failures came from `test_qinghe_teahouse_room_visuals.gd`: the authored room's Field had moved from the required global `Rect2(62,51,516,260)` to `Rect2(62,65,516,260)`, so its exact-layout admission guard left the room art inactive. The failing run is `art_trials/cliff_v1_macro/cliff_v31_full_gut.log` (process exit 1).

The Battle screen now applies compact top margin and row separation only when the actual resident-violence teahouse arena/replay qualifies for the authored room. Its focusable title label retains layout ownership; a same-text, noninteractive 11 px label draws the title one pixel lower so the compact header is not clipped at the top of the viewport. Other encounters keep the shared taller header layout.

Godot MCP Pro compiled `battle_screen.gd` successfully. Focused teahouse GUT passed **9/9 tests and 667 assertions** (`teahouse_header_room_gut_v2.log`, exit 0). A separate 24-frame 1280×720 Movie Maker capture reports Field `Rect2(62,51,516,260)` and `room_active=true`; the inspected `teahouse_room_layout_v2.png` shows the room floor, furniture, actors, title and bottom controls. This is direct Battle layout evidence, not an ordinary-input gameplay recording.

The complete standalone unit suite then passed **3,179/3,179 tests, 98,861 assertions across 106 scripts**, exit code 0, in `battle_teahouse_layout_full_gut_v2.log`. This checks the current code and data unit contracts; it does not admit the separate Cliff V32 art trial or establish every gameplay/visual gate in the full reimplementation objective.

`teahouse_room_layout_v2.png` SHA-256: `12D279899F80928BB113F15E82C7D22F6B5D47CEA13220E6D47E0F7324883B41`.

`teahouse_header_room_gut_v2.log` SHA-256: `F575D180FCA18B94A3268D28D50CE6FC87EAA3EA6ED18C2F1D8DD7B988DDD671`.

`battle_teahouse_layout_full_gut_v2.log` SHA-256: `672A59FB07537F7BA2E9B96A556C0E0712FCBCBE92CAFEA4A4743FAD639131BF`.
