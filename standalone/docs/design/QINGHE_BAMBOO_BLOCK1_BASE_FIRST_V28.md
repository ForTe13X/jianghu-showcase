# Bamboo Pass Block 1 — base-first assembly V28

Status: design and acceptance contract, 2026-09-24. This revises the Block 1 build order in the [region blueprint V2](QINGHE_BAMBOO_PASS_INTEGRATION_BLUEPRINT_V2.md) after review of the baked V25–V27 camera studies. Those studies remain composition references, not the production layering model.

## Order and ownership

1. Generate **one 640×360 terrain-only base** at native pixels. It owns continuous moss/soil, the western worn footpath, shallow slate water and its bank, and low ground texture. No tree, bamboo cane, hedge, flower, vegetable, animal, trunk, branch, canopy, loose boulder, structure or object shadow is baked into this base.
2. Review the empty base alone with the 24×36 actor. The west footpath must remain a connected, irregular north–south line near the V26 corridor, with a compact center and broken shoulders. The right side may have an open damp clearing and low water, but it may not become a second oversized road or a raised terrain island.
3. Generate **distinct transparent vegetation objects** against the approved base and source palette: one hero tree with grounded trunk and separate upper canopy; two or more different bamboo edge masses; several individually drawn understory clusters. Record source IDs, dimensions, alpha coverage and hashes. No repeated single tree stamp, radial crown, petal spray or opaque background slab.
4. Place objects one by one with explicit ground contact, depth order and footprint collision. Keep the west route open; do not scatter vegetation by a uniform grid. Review each placement in the full camera before adding another.
5. Only after the single camera block passes, build its west-to-district terrain contact and top/bottom route continuation. Normal encounter integration remains gated on those joins.

## Terrain blueprint: 640×360 camera

| Zone | Approximate camera-space position | Base treatment | Later object layer |
| --- | --- | --- | --- |
| Western footpath | centerline `x≈125` at south, `x≈135–140` in middle/north; `y=0..360` | 28–34px compacted earth with irregular shoulders and grass intrusion, continuously walkable | sparse trail-edge grass only, never across the center |
| Northwest ground | `x=0..115, y=0..175` | dark moss and soil under a future dense bamboo edge | distinct bamboo trunks/canopies, spaced to form an entrance |
| Hero-tree pocket | around `(205,153)` | shaded soil and a small contact area, no tree shape in the base | one rooted trunk, a separately ordered upper canopy, nearby understory |
| Eastern damp clearing | `x≈320..610, y≈85..310` | muted moss, irregular soil and a shallow slate-water meander/bank | rocks, reeds and fallen wood as separate objects after base review |
| Southern transition | `y≈260..360` | route exits the frame without a horizontal texture band | vegetation thins to leave the exit readable |

Palette targets from V2: deep canopy `#172a27` for later vegetation; mid foliage `#354e3b`; moss `#475447`; worn soil `#765b3e`; wet soil `#4d473d`; water slate `#3c5a62`; warm light `#b49a6b`. The base should use restrained local variation, not large rectangular color patches. Lighting remains soft from upper left in the same high three-quarter view as the district.

## Player presentation gate

The V27 isolated preview slid a static right-facing `chen_yu.png` north. Use the existing `qinghe_town_v3/actor_chen_yu.png` 48×48-cell sheet (rows down/left/right/up; columns idle/walk 1/walk 2). Animate only on **accepted movement**, update facing with direction, and return to idle when stopped or blocked. Keep the visible body about 24×36 and anchor feet to the same corridor. Capture several consecutive movie frames to verify distinct leg poses, direction and a steady foot anchor.

**Presentation evidence:** the [V28 Godot capture](../../reports/demo/bamboo_block1_animation_gate_v28.md) records northbound alternating poses, accepted left/right steps and the return to idle in the isolated preview. It also adds a terrain-review flag that loads a trial PNG without admitting it to normal encounter art. Terrain generation remains blocked at the ground-only visual gate.

## Stop conditions

Reject a base with baked trees or prop shadows; hard horizontal/vertical patches; a broad or visually disconnected road; steep raised ground; a water area that reads as a separate pasted tile; or terrain texture dense enough to compete with the actor. Reject vegetation that repeats visibly or brings its own terrain slab. Code checks alone cannot admit the visual block.
