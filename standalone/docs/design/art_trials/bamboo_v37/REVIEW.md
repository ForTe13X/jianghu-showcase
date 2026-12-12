# Bamboo V37 — native south join accepted for normal integration

Date: 2026-09-26. **Accept the local ground-and-district candidate for normal integration.** The matching moving-camera comparison removes V36's straight south cut and retains the improved north/east contacts. This decision covers the inspected local package. The recording still uses the V35 private overlay over the original Encounter renderer; it does not validate the new normal layered helper, full Bamboo map or the whole standalone goal.

## Exact native derivation

No new generation job was submitted for V37. [finish_south.py](finish_south.py) starts from V36's final extended ground and selects the existing shaded native PixelLab moss context into an irregular south collar. [south_finish.json](south_finish.json) records:

- **64,033 owned pixels**, with **57,766 changed pixels** relative to V36's extended ground.
- Same-coordinate source pixels throughout the collar, except **123 retired old-road pixels**, which use native moss exactly 64px to the left on the same row. This prevents the obsolete spine from reappearing beside the new stone bypass.
- Exact outer 32px ring and upper V34 interior, and **44,106 unchanged V35 road pixels** restored after the finish.
- No resampling, painting, recoloring or alpha blending in this derivation. The source already includes the inherited display shade.

The final 1042×512 ground SHA-256 is `41FC21A69F7921B288B41636418533583BCBCCECC2BD2706361B9318A2BCA37F`. World origin remains `(358,288)`; V35's object geometry and route remain unchanged. Source pixels come from the PixelLab terrain chain, never from a blueprint or review overlay. [EVIDENCE.json](EVIDENCE.json) pins all own art/recipes, V36 inputs, inherited V35 references, object files, pre-integration runtime hashes and independent decoded-pixel checks. Production-copy recipes created after capture are not recording inputs.

## Recording and inspected frames

[district_native_join_tour.mp4](district_native_join_tour.mp4): **H.264, 1280×720, 30 fps, 1,279 frames, 42.633333 seconds**. SHA-256: `7A91A7D8058B963D40648485579AAEAEF06BE2C041F8DF73F32BC3303F516251`.

All seven frames below were independently inspected. The two existing south/gap extraction times were confirmed by the capture operator; five additional stills were extracted directly from this MP4.

| Time | Still | Observed result |
| --- | --- | --- |
| 7.8s | [West connector](runtime_connector.png) | Actor and patrols remain readable on the connected district route, with separate vegetation and stones. |
| 12.5s | [South join](runtime_south_join.png) | The former straight line at world y768 is gone; moss extends through an irregular collar. The unchanged outer terrain still repeats. |
| 18.5s | [Post collision](runtime_pavilion_collision.png) | Actor contacts the front-left pavilion post. The log supplies blocked-input evidence; a still alone cannot prove collision. |
| 20.5s | [Pavilion receipt](runtime_pavilion_receipt.png) | Existing narrative receipt is visible below the open pavilion and shared ground. |
| 22.9s | [Open pavilion gap](runtime_pavilion_gap.png) | Actor stands between the posts beneath the bench; the ground remains continuous through the entrance. |
| 30.4s | [North approach](runtime_north_join.png) | Follow-camera shows the road and northern outer terrain; the repaired local contact remains below the approach. This does not inspect the entire regional north exit. |
| 41.1s | [Forage receipt](runtime_forage.png) | The completed canonical reward is visible after actual route traversal. |

The root capture operator also inspected the south and gap frames and accepted this package for normal integration. This is an observational local visual decision, not human acceptance or a new test result. The improved joins do not settle outer-ground repetition or the district tree's brighter foliage.

## Gameplay and validation scope

[bamboo_district_native_join_tour.gd](../../../../labs/standalone_qinghe/bamboo_district_native_join_tour.gd) extends the unchanged V35 driver and substitutes only V37 ground. It creates the real Main, stages the Bamboo tile and initial transient foot `(480,668)` in `user://bamboo_district_candidate_tour_saves`, enters via World, and dispatches real movement/E input. No inventory/resource reward is staged.

The rendered [log](district_native_join_tour.log) records **2336.39382624626 logical pixels of accepted movement**, **19 blocked pavilion push frames**, open-gap entry and both action returns. Before explore and forage, canonical state is valid, unchanged and equal to the save. The pavilion receipt `亭柱留有新磨出的绳痕，石阶旁还有被靴底压断的嫩竹。` leaves state unchanged. Forage returns `搜得：轻竹甲, 轻竹甲, 货资 2 份`; state changes, remains valid and matches the save. Both action returns preserve local position. Final foot is `(874.8223,631.8019)`, rendered camera `(555,408)`.

The capture operator reported Movie Maker exit 0; the disk log independently contains the complete route/action and 1,279-frame recording markers. ffprobe confirms the encoded movie geometry, codec, rate and duration. No separate V37 MCP compile result, new full GUT run, exported-build check or continuous Town acquisition/travel is claimed here.

The capture-time Encounter screen hash was saved before normal integration edits: `8988CCAF6911542E27462A24F193470D58CF881186BEF7D8405CA6BB8E937274`. Later normal source may differ. The private overlay's legacy selection, proxies and collision setup are inherited from V35; this evidence cannot prove a different helper's contact-based ownership, shade equivalence, shadow sizing or screen-recreation behavior.

## Next concrete gate

Copy the accepted native resources into production paths and validate the normal layer separately: retained whole boundary props, shared depth, actual bases and player shadow; normal World entry, both local joins, pavilion post/gap; pavilion narrative from foot `(1166,508)` across Main screen recreation; canonical forage and saved state. Capture a new MP4/screenshots and run the relevant checks against that final integrated source. Then complete Bamboo's forest/wetland/field/rock loops and the other five biomes.
