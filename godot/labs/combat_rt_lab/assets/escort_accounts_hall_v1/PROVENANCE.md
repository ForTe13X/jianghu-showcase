# Escort accounts hall v1 production art

Six independent reusable runtime PNGs made through the official PixelLab MCP on 2026-10-12. The prior whole-screen concept guides materials and room tone; none of its pixels are cropped, traced or repacked into these assets. This pack has not received a separate owner approval.

## Art contract

- Orthographic 2:1 isometric projection; logical ground cell 64×32 pixels.
- Muted cedar brown, charcoal, warm grey stone and restrained lantern amber.
- RGBA with transparent margins; nearest filtering, native pixel density.
- Floor anchor (32,32). Other per-file ground anchors and measured alpha bounds are in [manifest.json](manifest.json). Prop anchors are visual estimates to check in the native scene.
- Collision, door endpoints, pathfinding, targeting and occlusion rules are authored separately. Visual footprint metadata does not authorize gameplay.

## Source and licence

Five props use `create_image_pro_flash`; the pillar was reviewed first and supplies the wall/cargo/desk style reference. The small lantern uses the same text palette because the 64×96 pillar reference does not fit its 48×64 canvas. Job IDs, source IDs, no-auth PNG URLs and SHA-256 values are in the manifest. Exact prompts and parameters are retained in [the E: generation packet](E:/Jianghu/design_review/indoor_production_kit_20261012/generation_requests.json).

The floor uses PixelLab's free exact `pixelart_workbench`, drawing `399a3574-f4e0-4cc6-82cb-7c60cefadeaf`, gallery `28eb2c61-2949-4325-8820-62f96887ee93`; [floor_recipe.json](floor_recipe.json) preserves every pixel decision. A generated isometric slab was rejected for raised thickness. Its attempted flat AI replacement did not start because PixelLab had no generations or credits remaining; the flat exact drawing was selected for this prototype.

[PixelLab Terms of Service](https://www.pixellab.ai/termsofservice), last updated 2025-11-23, checked 2026-10-12: sections 1.3/3.3 allow use, modification and redistribution of creations; section 4 requires [OpenRAIL-M](https://github.com/CompVis/stable-diffusion/blob/main/LICENSE) compliance. This is service-output provenance, not a CC0 or third-party-reference licence claim. The E: packet retains the downloaded terms snapshot.

## Review and reuse limits

Dimensions, RGBA transparency and hashes checked; all six images inspected. Generated anchor instructions were not exact, so actual ground anchors are recorded rather than treating the canvas bottom as the feet. Cargo came out 54 pixels wide rather than a 2×2 pile; keep its native one-cell visual or arrange multiple authored objects. A whole-room native render must check floor seams, wall continuity, door clearance, depth ordering and actor visibility before claiming integration.

The room board assembles connected wall faces, beams, plaster wear and cutaway geometry in presentation code, using the wall PNG only as a small endcap detail. Authored blocked footprints remain independent of these visual shapes. Native review checked continuity, floor seams, doorway clearance and actor visibility at 640×360 and 1280×720; this does not establish final production quality or controller feel.

Existing `skeleton_lab/assets/sprites/escort_chain*.png`, `escort_looter*.png` and `chen_yu*.png` are reused without changing their bytes; no duplicate character generation was requested. Chen Yu is listed in the [Qinghe manifest](../../../skeleton_lab/assets/qinghe_town_v3/ASSET_MANIFEST.md). That manifest does not establish provenance for the two escort sprite sets; their inherited source/licence records need confirmation before production promotion. The prototype does not claim a new licence for them or complete directional animation coverage.
