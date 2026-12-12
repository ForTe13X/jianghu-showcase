# Qinghe Town macro door tour

Godot 4.6.2 / Godot MCP Pro 1.16.0. The driver instantiates the authoritative `main.tscn`, starts a fresh isolated save at the west gate, and routes through the exterior with regular directional input. The route focuses all six existing building entrances and checks the normal `进入` prompt.

All six approach targets were reached. Total accepted player movement was 4,198px. The canonical Main state hash and world RNG cursors matched before and after. The route did not press a building door action or mutate the authored layout. This is an automated movement and interaction-focus check, not human playtest or design approval.

| Building | Runtime frame |
| --- | --- |
| Yunshang Cloth | [Entrance](yunshang_cloth_entrance.png) |
| Huichun Clinic | [Entrance](huichun_clinic_entrance.png) |
| East Teahouse | [Entrance](east_teahouse_entrance.png) |
| Post Station | [Entrance](post_station_entrance.png) |
| Sihai Inn | [Entrance](sihai_inn_entrance.png) |
| Six Doors Office | [Entrance](six_doors_entrance.png) |

The source-derived town diagram remains a planning diagnostic. The [route driver](../../town_macro_door_tour.gd) and [layout note](../../../../docs/design/QINGHE_TOWN_MACRO_LAYOUT_DIAGNOSTIC_V1.md) describe the geometry and next macro-scale review.

The next block-scale review artifact is the planning-only [macro proposal overlay](../../../../docs/design/QINGHE_TOWN_MACRO_BLOCK_PROPOSAL_V1.png). It shows zone envelopes over the current source map without moving runtime coordinates.
