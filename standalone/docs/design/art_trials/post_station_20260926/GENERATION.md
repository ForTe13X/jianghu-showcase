# Post Station dispatch cabinet source

The implementation agent inspected and accepted the placement/interaction plan
in `../../POST_STATION_FURNISHING_BLUEPRINT_V1.md` and its PNG on 2026-09-26.
This is one 32×32 source for existing furnishing cell `(45,45)`, atlas index34.
The blueprint is planning only and is not submitted as production art.

- PixelLab operation: `create_object_pro_flash`, high top-down, one direction.
- Native dimensions: 32×32; seed `260961`.
- Object ID: `c50dc3dc-c4eb-4c6c-9a2c-d28ae5f1dbbb`.
- Background job: `621dbedb-05d7-445b-8668-0bf08f294610`.
- Style: native crop `(64,128)..(96,160)` of existing PixelLab
  `labs/skeleton_lab/assets/qinghe_town_v3/furniture_32.png`, saved here as
  `furniture_reference_34.png`. Palette, outline, detail and shading enabled.

Prompt:

> One compact historical Chinese courier dispatch ledger cabinet, native32x32 pixel art transparent cutout. Match reference's small low dark reddish-brown wood cabinet, elevated three-quarter top-down game camera and fine crisp outline, warm worn wood palette. Shallow cubby drawers beneath a slanted top bearing one clearly readable OPEN OFF-WHITE LEDGER shape, two tied paper packets and a small muted-red sealing pad. Simple strong silhouette and purposeful grouped pixel detail that reads at32px, no readable lettering. Short working cabinet, not tall wardrobe. One unified furnishing, grounded bottom-center, transparent margin. No people, floor slab, room, scenery, signs, ornate roof, modern mailbox, floating symbols or drop shadow rectangle. This replaces the existing32pxcabinet beside a48pxhuman sprite.

## Completed source review

The job completed; group `21ac83d1-7e77-4cae-9800-2469d3b16599`.
`dispatch_candidate.png` is the unmodified native32×32 RGBA return, SHA-256
`6A04EEB77B1F995F09E8DFFB01E48F68741241821E74ACE91FBD047778F73C9D`.
Its opaque bounds are `[1,2)..[31,31)`, with alpha levels only0/255.

The implementation agent viewed the native PNG and nearest-pixel 8× inspection.
The off-white ledger, tied papers, muted-red seal and dark cabinet/cubbies are
legible at native size and match the existing storage palette. Retain this source
for live placement review. `dispatch_candidate_inspection_8x.png` is inspection
only; runtime must use the32×32 original without scaling.

## Normal Town integration and capture

The native source is bound to existing Post Station floor-1 cell `(45,45)`.
Its solid collision stays in the Town layout. The courier's ordinary E/talk
action retains `赵驿丞：驿路仍由世界行程作准。` and appends Main's validated
west-gate projection while the player is beside the cabinet. It displays
`竹林道`, 2 quoted days, and satiety `100→60`; reading the note does not travel
or mutate state, saves or RNG.

`labs/standalone_qinghe/evidence/post_station_tour.mp4` records a normal Main/Town
keyboard path from the exterior, through the interior partition opening, to the
cabinet, back to the door, and out again. The tour reached 472 logical pixels,
blocked 21 fixed-capture frames at the cabinet solid cell, and verified valid
unchanged GameState, matching save and unchanged live world-RNG cursors. Only
the transient Town foot is staged at the street before the continuous input
walk; canonical resources and location are not staged. Focus, detail and return
screenshots and hashes are indexed in
`labs/standalone_qinghe/evidence/post_station_tour_EVIDENCE.json`.

Godot MCP Pro compiled the changed Town, layout, art and tour scripts. The normal
MCP play run and Movie Maker run completed. This is one Town prop interaction;
it does not close the broader scene-instancing migration or regional work.
