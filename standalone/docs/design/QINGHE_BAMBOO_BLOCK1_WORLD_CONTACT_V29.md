# Bamboo Pass Block 1 — world-space contact card V29

Status: design and rejection gate, 2026-09-25. This card applies the [V2 integration blueprint](QINGHE_BAMBOO_PASS_INTEGRATION_BLUEPRINT_V2.md) and [V28 base-first order](QINGHE_BAMBOO_BLOCK1_BASE_FIRST_V28.md) to the actual district origin in the copied encounter catalog. It does not approve a runtime art change.

## Working camera coordinates

V2 asks for a first 640×360 review camera centered near world `(710,500)`. Taking that center literally gives camera origin `(390,320)`. The existing native 688×384 district is anchored at world `(680,384)`, so its upper-left starts at screen `(290,64)`. A 32px contact review spans roughly screen x=`258..322` across that west edge. The center is approximate; move it only when the resulting review still straddles the same world interface and keeps the west loop visible.

Study 18's north–south path at screen x≈`125..140` maps to world x≈`515..530`, just inside Block 1's west boundary. Its right water at screen x≈`480..556` maps to world x≈`870..946`, already within the present district painting. The existing district uses that camera area for detailed forest clearing, root, road and damp ground. A replacement water silhouette there cannot be admitted by inspecting the isolated plate alone.

## Visible contact failure

`art_trials/bamboo_v29/block1_world_contact_audit.png` places Study 18's left side against the existing district at those coordinates. At x≈290 the pale, sparsely textured moss meets dense blue-green bamboo with much finer pixel detail. The hard material and density step remains visible even with a transparent bamboo object over it. The contact image is a **design audit**, not a runtime screenshot or a production composite.

The first native PixelLab dark-bamboo object trial (`art_trials/bamboo_v29/district_edge_bamboo_trial_24.png`) was placed over that seam in a second audit image. Its green value is brighter than the district, its broad leaf crowns read as radial rosettes, and its base still leaves a bare rectangular material join. Reject it from production. Do not cover the seam with a single vegetation stamp.

The later Study 26 PixelLab slim-culm source has a better transparent silhouette, but its x≈290 contact still exposes the bare ground join. Its paired opaque ground generation formed a square, stone-heavy patch and was rejected. A Study 27 value-only darkening of the prior PixelLab moss reduced the brightness jump without adding the forest's missing pixel density. `art_trials/bamboo_v29/shared_ground_contact_26.png` and `art_trials/bamboo_v29/ground_value_comparison_27.png` are design comparisons, not runtime captures. See the V29 `REVIEW.md` for IDs, hashes and acceptance limits. Shared terrain and adjoining district-side ownership remain the next gate.

The new opt-in Godot contact preview uses the catalog district PNG as a separate layer at screen `(290,64)` and the transparent slim culms at `(214,101)`. Its 9.13-second actor MP4 and frame (`art_trials/bamboo_v29/ground_value_contact_godot_27.mp4` and `.png`) reveal a second hard contact: the district's **top edge at screen y≈64** ends abruptly over the sparsely textured northern ground. The next authored camera must solve both that top edge and x≈290 west edge. This preview did not enter normal gameplay, and the actor's scripted west-road pass does not validate route joins or collision.

Study 28's PixelLab 64px moss tiles failed direct repeat inspection because of a visible grid, copied motif and circular dirt patches. Studies 29–30 quilted selected native source pixels into a denser dark material and restored the original west-road pixels. The Godot actor capture `art_trials/bamboo_v29/moss_quilt_contact_30.mp4` shows improved ground density and a legible road, but broad moss lobes repeat and the y≈64 district top edge still cuts sharply across the camera. Keep this quilt as an isolated material candidate only. Its source IDs, scripts, exact hashes and recording limits are in the V29 `REVIEW.md`.

Studies 31–33 tested masked PixelLab edits on that exact world-contact camera. A narrow top mask left the bright cut intact. A broader mask that included district-side pixels produced a more continuous shaded canopy at y≈64; the 274-frame `art_trials/bamboo_v29/top_join_godot_32.mp4` shows it with the actor. The new art is a **composition reference**, because the old district objects and newly painted canopy remain fused into an opaque plate. A second west-edge inpaint in Study 33 overgrew that edge with baked bamboo and exposed a pale bottom artifact; reject it. The normal Encounter renderer remains unchanged. Details, masks, PixelLab job IDs and hashes are in the V29 `REVIEW.md`.

## V34 route correction and layered local evidence

The [V34 runtime route audit](art_trials/bamboo_v34/ROUTE_AUDIT.md) corrects an important assumption above: the historical Study 18/32 path at screen x≈125–140 is not the runtime west loop. With this same camera origin `(390,320)`, the real sampled west branch is near x≈89–91 below its upper bend, enters the north edge near `(154.03,0)` and leaves the south near `(88.95,360)`. Use the audited `branch_0` samples and collision-foot coordinates, not the old image corridor, for subsequent production alignment. The existing district west opening is x=290, y in `[260,316)`.

[V34 REVIEW.md](art_trials/bamboo_v34/REVIEW.md) records a corrected native PixelLab ground, separate vegetation layers and a new visual connector at y288 through that existing opening. Its real Main/Encounter 717-frame MP4 shows 1097.397449 logical pixels of accepted movement, 14 frames of blocked tree-root pushing, and E invoking the existing forage action with valid saved state. A Godot MCP Pro capture of the normal renderer provides a comparison at the same logical camera/player foot; display resolutions and patrol phases differ. The capture retains V34 as a reviewed local candidate while the normal Encounter renderer remains unchanged. The external 32px joins and full district water/landmark ownership still need separate acceptance.

## Next production slice

1. Extend the V34 shared-ground candidate using the district's palette and pixel density as an art reference. It must continue into adjacent ground without rectangular edge bands. Align the road with V34's audited runtime west-branch samples and existing district opening; do not preserve the rejected Study 18/32 image corridor as the runtime route.
2. Generate two or more distinct transparent bamboo/understory layers with narrow, non-radial leaf shapes and grounded bases. Review each against both the new ground and the existing district at 1:1. Keep object contacts and collision footprints separate from the terrain.
3. Rebuild the district-side ground and water ownership in the same material language before deciding the right-clearing water shape. Preserve the existing district's landmark positions and gameplay action anchors.
4. Capture an empty 640×360 base, an actor/vegetation composition, the x≈290 overlap, and a short collision-enabled entry/exit MP4. Check the 32px north/south joins and the two loop approaches before changing the normal encounter renderer.

The blueprint PNG remains planning evidence only. PixelLab source IDs, hashes, review captures and explicit acceptance decisions belong beside each generated source in `art_trials/bamboo_v29/REVIEW.md`.
