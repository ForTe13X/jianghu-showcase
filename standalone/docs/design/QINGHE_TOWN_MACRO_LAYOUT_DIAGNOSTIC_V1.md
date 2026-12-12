# Qinghe Town macro layout diagnostic V1

**Purpose:** inspect the current authored urban blocks before changing any building, market, or furnishing detail. This is a source-derived diagnostic, not a proposed replacement layout, runtime screenshot, or procedural map asset.

## Current structure

The 96×56 layout uses 16-pixel cells. A four-cell east-west street forms its main spine; nine authored road rectangles connect a north market/service row, a junction branch, and a southern service lane. Six enterable buildings and eleven non-enterable backdrop houses frame those streets. Eight market stalls and fixed service anchors make the junction legible. The west gate at cell `(0,28)` is the only declared region exit, and the player spawns at `(2,28)`.

The current design is a hand-authored county seat. A city generator may help explore block proportions, but any candidate must preserve the named building doors, west exit, player spawn, market/junction, notice board, rival, NPC home sites, and existing interaction contracts. The algorithm should place district blocks around those fixed anchors; it must not invent new durable identities or interactions from visual output.

## Reachability check

Godot MCP Pro 1.16.0 evaluated `QingheTownLayout.is_reachable` from exterior spawn cell `(2,28)` to all six authored building door cells. The engine helper returned `true` for the cloth shop `(14,18)`, clinic `(33,18)`, teahouse `(53,18)`, inn `(17,36)`, post station `(41,36)`, and Six Doors office `(75,36)`. This is a cell-level flood check; the following normal-input route adds runtime collision and entrance-focus evidence.

The follow-up Main-host route now walks from the actual west-gate spawn to all six exterior door approaches using normal directional input and the live collision path. All six show the existing `进入` prompt from outside. The route accumulates 4,198px of movement and leaves the canonical state hash and world RNG cursors unchanged. It does not press the door action, alter the authored roads, or prove the street composition is aesthetically accepted. See the [six live entrance frames](../../labs/standalone_qinghe/evidence/town_macro_door_tour/EVIDENCE.md) and [route driver](../../labs/standalone_qinghe/town_macro_door_tour.gd).

## Diagnostic artifacts

- [Macro layout image](QINGHE_TOWN_MACRO_LAYOUT_DIAGNOSTIC_V1.png)
- [Machine-readable report](QINGHE_TOWN_MACRO_LAYOUT_DIAGNOSTIC_V1.json)
- [Rebuild tool](../../tools/build_qinghe_town_macro_layout.py)

The builder reads the current source constants, checks the expected authored counts (9 road rectangles, 6 enterable buildings, and 8 named residents), and writes only these diagnostic files. It requires Pillow, which is already available in the workspace's Python environment. No project dependency was added.

## Next macro gate

The entrance paths are now verified. Before changing local art, review a live overview against the source-derived diagram and inspect the east-west spine, north/south service lanes, west-gate arrival, junction/market, and canal/wall edge as one circulation plan. Mark any block-level revisions on a separate macro proposal first. After that layout is accepted, work inward in this order: district route and public-space flow; building frontage and entry; room plan; furniture groups; individual props and their interactions. Keep each reusable building, furnishing, and prop as an instanced PackedScene, with actions and durable state owned by Main.
