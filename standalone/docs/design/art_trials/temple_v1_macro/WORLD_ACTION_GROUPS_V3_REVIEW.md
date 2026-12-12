# World Actions information groups V3

The previous production World Actions page put local forage, encounter entry, boss details and law status into one uninterrupted scroll column. `world_screen.gd` now groups those existing controls under three noninteractive headings: `此地事务` (local), `争斗` (combat), and `法度` (law). It reparents the same controls during screen construction; the same Main projections, signals, action availability and canonical state authorities remain. The fixed top tabs, bottom log, map page, page backdrop, and focus-follow scrolling are unchanged. The downed recovery controls remain the first actionable content in the local group.

The normal-render `world_action_groups_v3.mp4` repeats the seed-5 natural route: New Game, Town-market food acquisition, Bamboo and Temple Journeys, World inventory consumption at Temple, reverse painted Journey, and exact saved Bamboo return. The Movie Maker log exited 0 with 747 frames; ffprobe reports 1280×720, 60 FPS, H.264/AAC and 12.45 seconds. `world_action_groups_v3_frame_9.png` shows the Temple Actions page in that real route, with the three headings and buttons separated at the native 640×360 logical scale. The top local and combat controls are readable; law actions remain in the scroll area. This is a hierarchy improvement, not a claim that all action copy is concise or every resolution is signed off.

Godot MCP Pro reloaded the standalone project, opened the production World scene and compiled the revised script. The focused World suite passed 156/156 tests and 2,229 assertions; the focused Main suite passed 191/191 tests and 1,760 assertions. After the production edit, the complete GUT unit suite passed **3,179/3,179 tests and 98,861 assertions across 106 scripts**, exit 0. The first focused run found one 14px-versus-16px label-spacing regression; restoring the existing 4px within-group separation cleared it before these final runs.

| Artifact | SHA-256 |
| --- | --- |
| `world_action_groups_v3.mp4` | `88CBC46025659EACE2F5370FE14D116FCF0C4CE3ACA42B01A31C80C0D45E0065` |
| `world_action_groups_v3_frame_9.png` | `8E5C1E2DAD57CBDF7D5BA2419FCD16F062DE87DB208EC118F99046700BA9A194` |

The remaining World UI gate is content density and hierarchy inside each group, especially the long boss and local status sentences. It should be judged alongside the other Journey paintings and region scenes, not by the passing unit suite alone.
