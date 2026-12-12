# Post Station furnishing blueprint V1

**Status:** placement and interaction plan reviewed before source creation on
2026-09-26. The native PixelLab source is accepted for the existing cell, and
normal Main/Town integration plus route-detail gameplay evidence were recorded
on 2026-09-27. See `docs/design/art_trials/post_station_20260926/GENERATION.md`
and `labs/standalone_qinghe/evidence/post_station_tour_EVIDENCE.json`. The
remaining scene-instance conversion is tracked in
`docs/design/GODOT_SCENE_INSTANCING_MIGRATION_V1.md`. The SVG/PNG remain planning
artifacts only.

## Actual gap and bounded replacement

The normal Town already has a native `240×224` Post Station exterior, **14**
native atlas furnishings, Zhao Yicheng's courier sprite, and authored dialogue.
The inspected atlas pieces provide coherent storage; they do not clearly identify
mail sorting or route records. There is no existing Post Station special sprite
or delivery/order transaction to reuse. The proposed change replaces one generic
cabinet, keeping the furnishing count and existing collision cells.

| Item | Existing / proposed value |
| --- | --- |
| Site / floor | `qinghe.post_station / floor_1` |
| Building cells / world rect | `[34,36,15,14]` / `[544,576,240,224]` |
| Replace | Existing furnishing **cell `(45,45)`, art index `34`** |
| Current source | `furniture_32.png`, atlas crop **`[64,128,32,32]`** |
| Proposed source | PixelLab `post_dispatch_ledger_32.png`, **32×32 RGBA**, native size |
| Logical solid cell | **`Rect2(720,720,16,16)`**, unchanged |
| Render rectangle / contact | **`Rect2(712,705,32,32)`** / bottom-center **`(728,736)`** |
| Furnishing interaction center | Cell center **`(728,728)`** |
| Courier | `npc.qinghe.zhao_yicheng`, cell **`(44,42)`**, foot **`(712,680)`** |
| Primary approach A | Cell **`(44,45)`**, player foot **`(712,728)`** |
| Secondary approach B | Cell **`(44,44)`**, player foot **`(712,712)`** |

A is 16px from the furnishing center and 48px from Zhao. B is 22.63px and 32px
away respectively. Both fit proposed furnishing focus **`<24px`** and the current
strict NPC focus **`<52px`**. Keep both checks plus the existing same-site/floor,
visible-NPC, projection, and modal/action guards. The nearer hall cabinet at
`(43,40)` was rejected for this slice because its art overlaps Zhao's nameplate.

## Native art brief

One compact, worn dark-wood dispatch cabinet: an open route ledger on its angled
top, two tied off-white paper packets, a small muted-red seal pad, and shallow
storage cubbies below. Match atlas 34's palette, pixel clusters, light direction,
and elevated 3/4 camera. Keep a grounded silhouette and transparent margins.
No readable text, literal route map, modern mailbox, people, floor slab, or second
standalone prop. The ledger and packets must read at **1×** beside the existing
actor. Approve the source separately before assigning the existing item an asset.

The PNG includes the actual atlas-34 crop at native 32×32 and a centered 32×48
inspection crop of Zhao's first frame. Town still renders its existing **48×48**
sheet cell with pivot `(24,45)`; the inspection crop changes no actor source.

## Corresponding interaction

At the cabinet, show **`E · 向赵驿丞查问驿路`** while the focused actor remains Zhao.
Keep `_primary_local_action()` on the existing `_talk` button and `_on_talk()`
path. Preserve the authored line:

> 赵驿丞：驿路仍由世界行程作准。

For this close cabinet context, the existing dialogue detail can append target,
quoted days, and satiety-before/after from the existing validated
`_town_exit_projection(QingheTownLayout.EXIT_WEST_GATE)` result. Main already
authors that offer through `town_exit_projection()`; the view must not invent
values or recompute rules. An unavailable/invalid projection shows an unavailable
route note. The normal West Gate → Journey confirmation remains the travel path.
No delivery inventory, order counter, reward, travel commit, or new RNG use.

## Access and admission

The source-derived approach is door `(41,36)` → `(41,44)` → `(44,44)` → `(44,45)`.
It passes the existing partition gap at `(41,42)`. A Python model of the authored
ring, eight partition cells, and 14 furnishing cells found **135/135 connected
walkable cells**, including both approaches. This is planning evidence; no Godot
movement or renderer capture was run during the full-suite test.

After approval: retain the PixelLab job/source hash; inspect native and live art;
The recorded route walks from street through the north door, reaches the cabinet
from approach A, captures cabinet E and route details, returns through the same
partition opening and exits normally. The final street check verifies that the
cabinet-specific proximity no longer applies. State hash, live RNG cursors and
saved state all remained unchanged. Approach B, ordinary courier dialogue away
from the cabinet and both-side native composition still merit coverage in a
later Town/site tour. The furnishing count and solid cell remain unchanged by
the implementation.

## Current source anchors

- `qinghe_town_layout.gd`: `BUILDINGS`, `NPCS`, `INTERIOR_FURNISHINGS`,
  `is_interior_solid()`, `cell_center()`.
- `qinghe_town_art.gd`: `draw_furnishing()` native bottom-center placement.
- `qinghe_town.gd`: `_nearest_visible_npc()`, `_on_talk()`,
  `_town_exit_projection()`, `_context_detail_facts()`.
- `main.gd`: `town_exit_projection()`; `battle_log.gd`: `talk_zhao_yicheng`.
- Existing atlas PixelLab job: `92baab04-ef71-4473-bb51-d28b0922915c`;
  SHA-256 `87c2d98996fd6cdad69b049954130559ee8053804114c8418feca0e0d1e025b4`.

The companion diagram is `POST_STATION_FURNISHING_BLUEPRINT_V1.svg`; the PNG is
`POST_STATION_FURNISHING_BLUEPRINT_V1.png`. Neither is a runtime asset.
