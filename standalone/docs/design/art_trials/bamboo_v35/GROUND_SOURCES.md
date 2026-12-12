# V35 ground and tree source work

This package is in the standalone copy, following `integration_plan.svg` and
`INTEGRATION_PLAN.md`. The plan is geometry/reference only; its pixels never
enter the terrain. Nothing in this note admits art to the normal renderer.

## Ground inputs

Godot MCP Pro played `bamboo_west_baseline.tscn` in its isolated save and exported
the actual current terrain texture as `runtime_base_terrain.png`, 2048×1152.
The `runtime_ground_context.png` crop is world `[358,288]..[1400,800]`, 1042×512,
with the original terrain modulate `(0.91,1.0,0.88,1.0)` applied. It contains no
district backdrop, props, actors or UI. The scene and owned editor were stopped.

`extend_ground.py` reproduces only the existing Shade color
`(0.018,0.022,0.017,0.12)` on that context as `runtime_shaded_context.png`, using
rounded RGB bytes. This is the inherited display reference for the outer ring,
not a global color adjustment on any new PixelLab source. Exact GPU compositing
equality has not been established by this CPU reproduction; review the live join.

The preserved outer 32px ring supplies neighbor context. The native V34 corrected
ground is placed at local `(32,32)`. Its first 32px of top/left are editable for
the seam; retained interior `[64,64]..[672,392]` stays identical. All merge masks
are binary. No image scaling, blended overlap or generated drawing from a plan
is used. A returned model edit outside its assigned mask is ignored and counted.

## PixelLab terrain jobs

| Stage | Native size | Job | Asset | Seed |
| --- | --- | --- | --- | --- |
| West | 512×512 | `461baac0-3571-436f-890f-5f08da82d54d` | `76f88fbe-7c14-5a5f-b44d-335f5dbc8bac` | 260952 |
| East | 512×512 | `c446e7c5-b0be-4fda-bede-cc5a4736ec73` | `2f370aef-ff06-5fb6-8213-8faa08084eee` | 260954 |
| Tail | 128×512 | `4b65984a-9e03-416f-a824-a9db73981907` | `b4dbab61-697a-57c6-9575-c0dd60d124c0` | 260956 |

The regular `inpaint_image` operation uses each saved `ground_*_input.png` and
`ground_*_mask.png`, with opaque output and `crop_to_mask:true`. Prompts request
flat shaded slate-olive forest moss, worn quiet ground, native fine pixel detail,
irregular material transitions, and exact preservation of unmasked pixels. New
roads, structures, tree silhouettes, water, terrain slabs, symbols and UI are
excluded. Roads are a later native-source-pixel ownership pass on audited routes.

The west return changes 64,992 pixels inside its 68,096-pixel mask and zero
outside. Its SHA-256 is
`3c8c740dc626b3b1724c635ce0dfb61e603b11137efebbf3099e93d03132e431`.
The merged result preserves the retained V34 interior and the exact outer ring.
Source inspection retains it for the wider composition review; this does not
establish a live seam or road-width transition.

The east return changes 158,465 pixels inside its 162,560-pixel mask and zero
outside; SHA-256 `371795424f5ae94c47e05173ae656f9ce565b8456a1f369513473bf13bbffa71`.
The tail changes 7,614 pixels inside its 8,064-pixel mask and zero outside;
SHA-256 `88878743e1abf3c400602a522afe19cb5e4a095fece21b7b7a45fe10e6f0aecd`.
All three jobs completed. The full 1042×512 `extended_ground.png` now has zero
unknown pixels; SHA-256 `70a31fe0dae1c5ea239aab8b48ad42cd1ad697126dede20d452556e72959df3f`.
Every merge rechecks the preserved V34 interior and inherited outer ring.

`assemble_roads.py` then places 44,106 native road-source pixels along the audited
routes and proposed stone bypass. It owns zero outer-ring pixels. Geometry
approval is separate from inspection of the narrowing shoulder and material join.
The wider ground and all three returned images were inspected. The dark moss and
quiet clearing connect across the former painted-district footprint; retain this
assembly for the live camera/motion gate. Outer terrain still retains its old
repeated texture. Source inspection alone does not complete that gate.

## Separate district tree

PixelLab Pro Flash object `458e0b02-97bd-44a3-a095-e490d20cfead`, job
`43bc3eb1-c310-4e49-9474-38ade3655a75`, seed `260955`, requests one native
224×256 transparent high top-down old tree with asymmetric dark foliage, exposed
roots and a small contact shadow. The style reference is the unscaled native
crop `(16,0)..(240,192)` of V34 `dense_bamboo.png`, saved as
`tree_style_reference.png`. Only palette, outline, shading and detail are copied.
The completed object's group is `1a4677bd-ba16-4df5-a1b8-323a3b30e615`.
`district_tree.png` SHA-256 is
`221CF8589138EE522E5C1ACFB05357F28EEFBDFF19C617A4B5CB53A0827F568A`.
The native source has an irregular asymmetric leafy silhouette and visible
trunk/roots without a terrain slab. Its lighter foliage differs from the western
tree but shares the bamboo's fine olive highlights; retain for live placement
review. In the first assembly it overlapped the north road. Moving it 56px left
places its top-left at world `(812,306)`, sort foot at `(924,542)`, and provisional
base at `[894,520,62,30]`. No source pixels were rescaled, flipped or recolored.

The first request used the wider original bamboo reference and was rejected by
the tool's native-canvas constraint before generating an object. The successful
request uses the bounded native crop above.

## Wider native assembly

`compose_candidate.py` produces `objects.json`, `district_composition.png`,
`district_footprint_review.png` and `composition_sources.json`. Fourteen separate
native objects use translation only; the current production actor sheet supplies
the 24×36 scale ruler. Object footprints and source bounds are separate. Pavilion
post/bench bases replace its old opaque building rectangle in the candidate;
the stone cluster has a proposed base `[1007,658,98,43]`, refined from its visible
lower rocks. These are development metadata until a live movement/depth review.
Canonical spawn, action positions, actor patrols and world-tile state are fixed.
