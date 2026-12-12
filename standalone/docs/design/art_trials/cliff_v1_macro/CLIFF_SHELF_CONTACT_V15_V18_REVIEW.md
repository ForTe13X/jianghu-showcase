# Cliff west shelf contact trials and V18 macro plan

Status: rejected V15–V17 runtime art studies, 2026-10-01. V18 is planning only. The normal Cliff scene and V14 opt-in candidate are unchanged.

## What the aligned camera revealed

The V14 native view at camera center `(750,790)` shows a long, nearly horizontal walkable shelf back edge. The apparent hole below the western painting is mostly **behind** that shelf. Filling the hidden wall alone cannot fix the visible contact. A coherent next pass must author the shelf contour, canyon wall, floor material, actor clearance and no-go collision as one macro system.

| Study | Source and exact-mask result | Runtime observation | Decision |
| --- | --- | --- | --- |
| V15 southwest canyon continuation | PixelLab job `e2a493bc-0557-4bfd-840d-a44268acd242`, gallery `e63d557e-8ec7-5fcc-bfeb-0e0ee2c2237c`. A 176×192 mask under the approved master changed 32,622 pixels, zero outside; result SHA-256 `682AE061628B5BA58725C31B641520934B6048CF5FDE8CEA2D001029BCEC809D`. | The generated rock looks coherent in `cliff_southwest_outpaint_v15.png`, but its intended world rectangle is hidden by the current walkable shelf. Placing it above the shelf would paint canyon over the route. | Retain as source study, do not mount on the V14 candidate. |
| V16 curved shelf and collision trial | A Bézier back contour and matching coarse void blocker were compiled by Godot MCP Pro in `cliff_region_curved_shelf_v16.tscn`. | Aligned `cliff_shelf_v16_native.png` and whole `cliff_shelf_v16_full.png` show a broad flat dark band and lost cliff detail. | Reject. No movement/action acceptance is claimed. |
| V17 camera-context rock-lip inpaint | PixelLab job `8e9fa985-3a37-4ae4-b8b1-ad1d291850b1`, gallery `b0152590-c6bf-5245-ae55-049b53e80d27`. A native Godot camera crop was **generation context only**; 310×90 mask changed 26,931 pixels, zero outside. Result SHA-256 `20863FEB3F01C2A7C06B15FEC88C2261DFE9D852C33F26FA9621950F25032740`. Only the generated mask was extracted into a transparent runtime overlay. | The source image looked plausible, but aligned `cliff_contact_v17_native.png` shows oversized rock blocks against the approved painting. | Reject. No movement/action acceptance is claimed. |

The generation inputs, masks, outputs, verification scripts, opt-in scene trials and aligned before/after images are retained here so the failure is reproducible. The V16 and V17 scenes are not wired into the normal map or V14 candidate.

## Region-scale decision

`CLIFF_LANDUSE_BLUEPRINT_V18.png`/`.svg` is a **planning diagram**, never a runtime texture. It uses the 2048×1152 world coordinates and V14 reviewed components. The next authored block is the west shelf back-edge system: one natural ledge/canyon boundary, world-aligned floor material, at least 48px clear actor corridor around the west guard route, and collision that follows the actual visible rim. The south landing's scree/road contact, upper ledge cap/face, and a sparse rooted wind-pine/moss margin are separate later blocks. The deep ravine remains a no-go void; planting a forest in it would weaken the cliff height read.

Before normal-map admission, capture the complete west route and guard E on a single candidate with the new boundary, test both sides of the rim for traversability, inspect moving-camera seams and the whole-region composition, then repeat all seven Cliff actions, cold Continue and broader regression. V8/V10/V11/V14 action clips establish prior candidate behavior only.
