# Bamboo V34 — route-aligned layered camera study

Finalized local candidate evidence, 2026-09-25. The corrected PixelLab ground, separate vegetation, local traversal, root collision and existing forage action are recorded in the real Main/Encounter scene inside the standalone copy. This retains the camera as a reviewed development candidate; it does not admit replacement terrain to the normal Encounter renderer.

## Route correction

The [runtime route audit](ROUTE_AUDIT.md) found that the prior V28/Study 32 west road at screen x approximately 125–140 does not follow the actual Encounter west branch. With camera origin world `(390,320)`, the runtime branch is near screen x=89–91 below its upper bend. The north edge meets approximately `(154.03,0)` and the south edge `(88.95,360)`. A source image can improve composition while still placing the road in the wrong world location.

The district begins at screen `(290,64)`. Its existing west collision opening is x=290, y in `[260,316)`. The V34 connector at approximately `(90.89,288)→(290,288)→(500,288)`, continued to x=530 for the movement study, is newly authored visual road over existing walkable ground. It is not an existing painted branch or a change to canonical world topology. The geometry audit finds no existing blocker hits along that foot corridor; the actual movement observation is recorded separately below.

Encounter collision uses the actor's foot at sprite top-left `+[12,33]`. Earlier branch tests and the older route evidence runner passed their waypoints as sprite top-left positions. Those checks establish an offset traversable path, not feet aligned to the painted centerline. The new driver follows the `evidence_route_screen` foot coordinates in [runtime_route_audit.json](runtime_route_audit.json).

## Native PixelLab sources and decisions

[SOURCE_ASSETS.json](SOURCE_ASSETS.json) records provider operation, exact job/asset/object/group IDs where supplied, seed, source path, dimensions, byte count and actual SHA-256 for each source. The status applies to each named source, not to the entire camera.

| Source | Native size | Current decision |
| --- | --- | --- |
| `floor_sources/floor_0.png` through `floor_3.png` | 128×128 each | Reject as the production floor: flat color fields and widely spaced large marks do not match the district's material detail. |
| `floor_sources/floor_moss.png` | 128×128 | Reject the edit: isolated circular moss islands remain conspicuous. |
| `floor_sources/floor_grit.png` | 128×128 | Engineering-only input: the warm, noisy texture supports a route and layering test but does not meet the forest palette/composition gate. |
| `floor_sources/floor_palette_grit.png` | 128×128 | Reject the palette edit's circular texture. |
| `dense_bamboo.png` | 256×192 | Retain the transparent native source and current local-camera placement after rendered review. No production placement is approved. |
| `full_ground_source.png` | 640×360 | Better blue-green forest palette, but an unintended far-left path and shelf-like moss shapes remain. Superseded as the selected base by the bounded correction below; not accepted terrain. |
| `low_forest_edge.png` | 192×64 | Retain the transparent native source and current southern grouped-edge placement after rendered review. |
| `ground_correction_return.png` | 512×360 | Retain the native masked edit as the source of the rendered corrected camera base; regional integration remains open. |

The four initial floor variations used the existing 64×64 `../bamboo_v29/district_moss_style_28.png` crop as a style reference. The full camera generation used the production `bamboo_wilderness_688x384.png` as its reference. Their exact hashes are in the source manifest. Style references establish palette/detail intent; they are not new production assets.

The candidate also reuses native transparent V29 sources: the west bamboo mass, hero trunk and separate canopy, low understory, lateral bamboo and slim southern culms. Their original IDs, dimensions and decisions remain in [the V29 review](../bamboo_v29/REVIEW.md), and their actual file hashes are repeated in the V34 manifest. Reuse does not expand their former isolated-source acceptance into production admission.

## First engineering assembly

At the time of the first headless run, [assemble_layered_ground.py](assemble_layered_ground.py) quilted native pixels from `floor_grit.png` using deterministic 32px patches and 8px overlaps. It selected existing PixelLab earth pixels from `terrain_route_study_18.png` under the audited branch and the new connector. The route ownership mask chooses source pixels; it does not bake vegetation into the ground. This assembly is a technical experiment, and its warm texture remains visually unaccepted.

`objects.json` keeps native object top-left placement, ground-contact sorting point and collision footprint separate. The development driver places the candidate ground over the old district/props in this one camera, then draws separate vegetation with actor proxies under Y-sort. It retains the original actor nodes, animation, actions and canonical blockers, and appends the candidate footprints only to the transient Encounter instance. The normal Encounter source and catalog are not modified by this overlay.

The first southern bamboo placement overlapped the connector visually near x365–425, y288 even though its footprint sat below the road. The recorded composition replaces that tall southern placement with `low_forest_edge.png` at `(294,308)` and moves the distinct bent bamboo source southwest. The inspected connector frame shows the actor visible on the road above the southern edge, without the old tall foreground occlusion.

## Bounded correction and current base

PixelLab regular inpaint job `dc9fb292-1f55-43f4-b685-b2ce1789d72f`, asset `78f362aa-2ced-59ef-ab64-00e6110b8ed5`, seed `260941`, edited the native left 512×360 crop of `full_ground_source.png`. [prepare_ground_correction.py](prepare_ground_correction.py) records the crop and explicit binary ownership polygon in `ground_correction_input.png` and `ground_correction_mask.png`.

[merge_ground_correction.py](merge_ground_correction.py) places only mask-owned returned pixels back at `(0,0)` in the full 640×360 source. [ground_correction_report.json](ground_correction_report.json) reports **60,566 returned pixels changed inside the mask, zero returned changes outside, and zero assembled changes outside**. The operation introduces no scaling or alpha fade. Input, mask, returned image and resulting `corrected_ground_source.png` dimensions and hashes are in the manifest.

An independent RGBA comparison of the full source and assembled result confirmed **60,566 changed pixels inside and zero outside** the full-camera binary mask. All 23 image source/reference records in `SOURCE_ASSETS.json` were checked against their current file SHA-256 values.

The default assembly now uses `corrected_ground_source.png` and applies the same audited road-pixel ownership. The warm quilt remains an explicitly selectable `--quilt` engineering trial. `ground.png` and `layered_composition.png` were refreshed after the correction and object relocation. The corrected source improves the intended shaded forest material and keeps the connector visually open in the rendered local camera. [SOURCE_ASSETS.json](SOURCE_ASSETS.json) pins the final assembly, configuration, driver, movie and screenshots in its separate `outputs` section.

## Headless movement and canonical action observation

The development scene is [bamboo_west_layered_tour.tscn](../../../../labs/standalone_qinghe/bamboo_west_layered_tour.tscn), backed by [its driver](../../../../labs/standalone_qinghe/bamboo_west_layered_tour.gd). It starts the real Main scene, creates an isolated save in `user://bamboo_west_layered_tour_saves`, stages only the canonical Bamboo tile, enters through the real World entry, and places the transient actor at the audited starting foot. No inventory, resource quantity or cooldown is staged.

[headless_tour.log](headless_tour.log) reaches these observations for the first engineering assembly:

- Normal input-driven movement traverses the west loop from screen foot near `(89.58,340)` north to y100, returns south, crosses the existing district opening, reaches x approximately 527.51 on the connector, and returns to `(484.25,288.00)` by the existing forage action. Total accepted movement is **1097.397449 logical pixels**, including the root-probe detour.
- The hero-root push starts at approximately `(169.57,170.03)`, stops near `(189.23,170.03)`, and reports the next 4px rejected. The actor then walks back to the west loop before proceeding east. Candidate footprint-center checks are also logged, but those individual checks are geometric queries rather than visible movement tests.
- Before the action, the state hash is unchanged, `SkeletonGameState.is_valid` is true, and the persisted save equals the in-memory state.
- The existing live forage action runs after the actor reaches it. Main returns the receipt `搜得：轻竹甲, 轻竹甲, 货资 2 份`; the state changes, remains valid and equals its save. The overlay is recreated after Main's screen replacement, with the transient player position preserved.

This log proves the observed local movement/collision path and one existing canonical forage transaction. It does not render pixels. Its source-image loading warnings explicitly identify this development capture path as unsuitable for an exported build; these images have not been promoted to production resources.

## Rendered local candidate evidence

[layered_west_tour.mp4](layered_west_tour.mp4) records the corrected source and current object configuration through Godot Movie Maker: **717 frames, 23.9 seconds, 1280×720, 30 fps, H.264**, SHA-256 `639D864F70271414ADD875F1D18C7D9980AB730CA97BEAB3E933C099BB908BBD`. This is a scripted fixed-camera traversal in the real Main/World/Encounter flow, with the initial Bamboo tile and transient starting position staged in the isolated save described above.

The final [runtime log](layered_west_tour.log) records **1097.397449 logical pixels** of accepted movement through the normal input and collision path. The hero-root push records **14 blocked frames**, followed by a rejected next 4px step; the driver now fails unless at least three push frames are blocked and the next step is rejected. It walks back to the west loop before crossing the existing district opening. The candidate footprint queries remain separately labeled geometric observations.

Before interaction, the canonical state hash remains unchanged, state validity is true, and save equality is true. At the reached forage position, the driver sends **E through Godot's input dispatcher**. Main delivers `搜得：轻竹甲, 轻竹甲, 货资 2 份`; the changed final state is valid and matches its persisted save. No resource quantities, inventory or cooldown were staged. The updated driver loads native source images through `Image.load_from_file` using globalized paths for this development capture; no export-readiness claim follows.

Four stills were extracted from the final MP4 and visually inspected at the native 2× recording scale:

| Still | Movie time | Observed evidence |
| --- | --- | --- |
| [runtime_west_path.png](runtime_west_path.png) | 8.0s | The actor follows the route-aligned west path amid separately placed bamboo and tree layers. |
| [runtime_root_collision.png](runtime_root_collision.png) | 11.7s | The actor remains visible against the root-contact area during the blocked push. |
| [runtime_connector.png](runtime_connector.png) | 18.5s | The actor traverses the unobscured connector below the grove; the relocated southern foliage leaves the actor readable. |
| [runtime_forage.png](runtime_forage.png) | 22.7s | The actor stands beside the existing action anchor, the canonical loot receipt is visible, and the daily resource prompt is spent. |

The recorded ground SHA-256 is `D2C098920C33B1024E96FE3BB83ACBB10C1063376D6404E41408C5D03651B076`; `objects.json` is `AEBD89329011CFF26863838194E30F38D240CB7BB48227305CB0620C01B1ADAC`. The recorded driver is `79E97E60F17B3DA4CC4510A9F47C298D29BF433EC25F6951E402D9CABDDC742B`. All four screenshot hashes and the remaining output hashes are in the source manifest.

**Decision: retain the layered, route-aligned local candidate for continued integration.** This capture demonstrates local visual placement, accepted traversal, one blocked object-base approach and a canonical action/save result. It does not establish every object's collision/depth from all directions or a complete region-wide art replacement.

## Godot MCP Pro and normal-renderer comparison

Godot MCP Pro `validate_script` returned `valid: true`, `Script compiles successfully`, for both the final `bamboo_west_layered_tour.gd` and the separate [bamboo_west_baseline.gd](../../../../labs/standalone_qinghe/bamboo_west_baseline.gd). This is script compilation evidence, not a replacement for the rendered or state observations above.

The baseline scene stages the Bamboo tile and local actor in `user://bamboo_west_baseline_saves`, enters the normal Encounter renderer through World, and fixes the same logical camera without a terrain overlay. MCP `play_scene` and `get_game_screenshot` produced [runtime_baseline.png](runtime_baseline.png), an actual **1201×676** embedded-viewport capture. The content scale is **640×360** and world-root camera position is `(-390,-320)`. MCP `execute_game_script` observed phase 3, player top-left `(468.9034,457.8917)`, screen-local foot `(90.90335,170.8917)`, valid state, unchanged state hash and saved state equal to live state. The baseline changes no production renderer. The scene and owned editor were stopped after capture.

[runtime_west_comparison.png](runtime_west_comparison.png) is the corresponding candidate movie still at **10.50s**, **1280×720**. The images share the same logical camera and player foot, but have different display capture resolutions and NPC patrol phases; they are a composition comparison, not a pixel-difference test. Inspection shows the normal renderer's repeated open ground and abrupt painted-district contact, while the candidate puts separately drawn tree/bamboo layers and a readable connector over one shared ground camera. This supports continued development of the candidate, not a claim that its external joins are solved.

Baseline SHA-256: `81E11DA02DC20BADE63FDEACD086CD509D3D4C033927C6667D71977A2B6B056D`. Candidate comparison SHA-256: `0DF92E9177F30AFA487EBF6FD8932F83CC3514DED3E129E12A13BC143FDDC9DA`. Both captures and the baseline driver/scene are pinned in the manifest outputs.

## Open acceptance gates

Neither the 32px external north/south joins nor a continuous Town→Bamboo trip is established. The candidate camera overlays part of the old district, so it cannot by itself establish a full regional material or water/landmark ownership solution. Wider biome consistency, remaining interiors/props and normal Encounter integration remain unfinished. The earlier complete GUT run is not promoted into coverage of this newer development capture.

Keep the normal Encounter renderer unchanged until the complete applicable integration gates pass.
