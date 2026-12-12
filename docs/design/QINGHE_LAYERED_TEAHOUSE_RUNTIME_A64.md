# A64 — layered Qinghe teahouse runtime consumer

## One bounded change

Adopt the independently reviewed A63 room floor, permitted perimeter, four furniture silhouettes and four separate contact shadows into the existing report-only SkeletonBattleScreen. The known arena is `topology.arena.qinghe_east_teahouse_floor_1`. This is a presentation-resource consumer under ADR-0015/0016 and A62; it changes no gameplay model, Report/Event/arena/save schema, IDs/tags, canonical state, movement, RNG, crime, input model or animation timing. No new ADR or global autoload is needed for this bounded resource seam.

Base A62 C1 is `e1ab60b29bcb9f1a0a5343e9e4adaa07880a1e03` / tree `df8d019764003453b2af1db4c5e0272fddad09dd`, delivered as Draft PR61. A63 source adoption is frozen at `D:/Documents/Dev/Jianghu-outputs/qinghe-a63-coordinator-20260907/HANDOFF_MANIFEST.json`, SHA256 `60e69ba0b7ca56ca7170b021acbf155959c559607a725696fc82715580d440eb`. The isolated A64 branch is `codex/qinghe-layered-teahouse-a64`. Exact implementation HEAD/tree/PR are recorded only after current checks and root delivery.

## Source selection and closed runtime bundle

The adopted source manifest is `7811a2920202aada9bf017a0f7a5902aeb46f54015a1e6de401ac6dd57fad9f4` (189 members/8275869B). Independent source contract is `c8d1c8f4510efa4e64dd586e1f28787202b1a60b2e3147a68b18407c6824d385`; visual QA `d2ef464548c3b8ff1998b235bfa31ab167fa493a0269cb7d53d3faa76d21c6fc`; export REFUTE `4d8efa22d2722656973fb3a394e15e1915356ae3a7f01663a1cf3e408fa841db`. A63 establishes only room/furniture source acceptance; historical A61 generated-image HOLD remains unchanged.

Copy exactly the10 PNG resources listed in that coordinator's ROOM_SOURCE_SELECTION.json, byte-for-byte, into `res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/`. These are `floor_material.png`, `wall_perimeter.png`, and `furniture_<key>.png` / `contact_shadow_<key>.png` for tea_counter, teahouse_partition_upper, teahouse_partition_lower and east_tea_table. No resized/painted conversion is permitted. Supply a small strict manifest and provenance/selected-member record in this new namespace; hash-pinned text uses fixed LF. Godot import settings use nearest filtering at the consumer and lossless source policy, with generated imports confined to the new asset directory.

The new presentation-only manifest/consumer may only load this closed in-repository bundle. Validate exact file keys, paths, byte counts, hashes, PNG dimensions and expected source lineage atomically; never accept a partial pack or a path supplied by arbitrary replay data. Reject missing/corrupt/extra/wrong-sized/aliased entries, wrong namespace/source/provenance, and mismatched topology/layout. Keep original A60 battle manifest, all original body/FX PNGs and imports, source archive and seven historical obstacle cells byte-identical. No runtime reads from D: outputs or author recipes; no new source-generation dependencies are installed.

New texture imports disable process/fix_alpha_border, premultiplication, mipmaps and resizing; use lossless import and nearest rendering so decoded RGBA remains exact. Existing body/FX imports remain untouched. In-repository and clean-import closure must be tested. A standalone export/PCK is not established merely by a res:// path or by this contract; no export-system change is in scope.

Static HUD/portrait color slots, captions, flattened phase images, static route/contact/annotation rasters and protected debug placement layers are not runtime resources. Existing runtime portraits, actual text/controls, tactical badges, routes/contact/FX and original bodies remain authoritative.

## Exact geometry and activation

Only activate after valid existing report/spatial/battle-visual admission, exact target topology and actual supported arena geometry. Checking only the ID is insufficient: zone origins/sizes, obstacle keys/cells/costs/use modifiers, portal, entry/exit semantics and the resulting layout must still match the authored consumer. Unsupported or malformed context/pack/layout/viewport and visuals-disabled paths retain the old renderer fallback, without changing any replay/core fact or crashing.

At640x360 logical scale, Field is `[62,51,516,260]`; board `[70,54,500,250]`; two5x5 zones with origins[0,0]/[5,0]; cell50. Full floor/perimeter sources are640x360. Select Atlas region`[62,51,516,260]` at Field-local`[0,0,516,260]` without scaling/reencoding. Furniture and shadows are50x50 local sprites placed at the exact cell's top-left. No legacy32px centering or46px panel extent may silently resize the new sources.

| Obstacle | Global cell | Required meaning |
|---|---|---|
| tea_counter | [2,2] | costly, move_cost5, no tactical use |
| teahouse_partition_upper | [4,1] | blocked; chokepoint from[4,2], attack+1 |
| teahouse_partition_lower | [4,3] | blocked; no tactical use |
| east_tea_table | [7,1] | blocked; cover from[7,2], defense+1/evasion200 |

Portal global[4,2]↔[5,2] remains clear. All furniture/shadow alpha stays inside its exact cell; perimeter occupies only existing Field margins. Bodies remain48x48,pivot[24,44], original shadow pixels throughlocaly45; FX remains64x64 on the real target. No new collision, route, tactical rule, camera projection, actor position, source frame or pixel modification.

Current `_ready` draws topology/cards before its existing `await process_frame`. Final supported global-layout validation and room installation occur after that layout await and before the first beat, preserving existing Timer/120ms/normal/snapshot sequencing. Never falsely fall back because pre-layout global coordinates are unsettled.

## Effective layers and lifecycle

New floor must actually be visible below bodies/cues, not hidden by FieldBackdrop or opaque Zone/Cell backgrounds. Change only active-kit background drawing/style fills; do not hide or modulate an entire Zone or other parent, since that also suppresses real child labels/semantics. Keep quiet cell edges and meaningful traversal/tactical cues; no static prototype omission authorizes removing existing labels/badges.

The floor must draw after the opaque outer BattleScreen/Bg and FieldBackdrop. A global effective negative z would hide it behind Bg; a Field child at effective z0 before Zone/Cell siblings is compatible when active-only background fills are cleared. Existing negative-z cues keep their existing behavior.

Furniture contact shadows render below original bodies; furniture preserves existing obstacle depth and must not cover same-z cover/chokepoint badges. Reusing the existing `Obstacle_<key>/ObstacleArt` slot with50px size and parent-relative[-2,-2] is compatible with the parent panel's+2/46px inset, provided source alpha remains in-cell and the slot stays before UseKind siblings. Equivalent mapping must prove effective z and sibling order, not just `visible=true`.

Portal/routes/contact/technique effects and result banner keep their actual source coordinates and priorities. Real rosters remainz12; applied-prefix Log `[412,251,156,48]` remainsz14 and readable; Report dialog remainsz100. No GUI bounds, font, portrait, input/focus, A62 event append, result guard, or return/pause behavior is changed.

Room roots must survive intended card/unit rebuild cleanup, and repeated installation/reset/teardown must not duplicate textures, accumulate children or preserve stale active-kit state. Fallback restores existing styles/resources and removes only new owned nodes. Check early install, repeated `_build_cards`, normal/snapshot playback, screen replacement and supported→unsupported transitions. Protect A54 WeakRef/token cleanup and existing body/FX lifetimes.

## Falsifiable acceptance and ownership

Root owns shared documents, .gitattributes, branch/worktree/index/commit/push/PR and native capture. One runtime implementer gets an exact isolated baseline and path lease covering only the new room asset directory, one small room consumer/manifest, battle_screen.gd visual glue and focused room tests. No change to other labs/core/data/Main/old visual admission or existing UI files is implied.

Focused tests must fail for corrupt/missing/extra pack entries, wrong topology with the same ID, changed portal/counter semantics, unsupported dimensions,32px resampling, source-byte drift, floor hidden by effective backgrounds, badge occlusion, room deletion during unit cleanup, duplicate install, stale unsupported fallback and covered/future Log. Verify original PNG bytes against source; normal report/events/HP/positions and canonical hashes stay unchanged, including fallback arenas and malformed input. Test actual installed nodes/resources/style alpha/order and lifecycle, not merely returned descriptor dictionaries.

Run required per-change compile/RNG/boundary/static gates, focused GUT and full required GUT with actual exit/assertion counts. All Godot processes use registered task-private APPDATA/LOCALAPPDATA/TEMP/TMP and observed user://; diagnostic/cold-import output stays separate from accepted clean runs. Root performs independent review and fresh exact-head non-headless multi-frame observation after implementation lock. Headless/shot-runner/static A63 exports do not establish gameplay. Save/full-loop/audio/Human gaps remain explicit.

## State at contract adoption

A62 is delivered and A63 source-only acceptance is consumed. Independent A64 current-source contract manifest is `7f6b0050ca99ec872a69748ba5ed7d9b8d765d50372dea04dfdb38f5a1801c60` (111 members/2157415B): 196 direct checks and34 contract-model/image negative controls pass; these are not product tests. Its RESOURCE_CONTRACT, EXPECTED_RESOURCES, EXPECTED_ARENA, ACTIVATION_FALLBACK, LAYER_LIFECYCLE and14-case ACCEPTANCE_MATRIX freeze the implementation obligations. Final fixed-LF manifest/provenance/selected-member control texts and all ten new import sidecars must have exact byte/hash pins in the consumer, in addition to raw PNG and full decoded RGBA pins. No self-containing directory hash is permitted.

A64 implementation is frozen in28 product files, PRODUCT_FILES SHA256 `8e32729724b8c9627f005226b723d7bf14fe85a7a2a9b5bad20893c5d4bf6d2c`; full author packet `b2fb1bd9d0f1e4784f034cd9cd7a8fb9e474781e04c6eecf1a36fddb15634881` has238 members/2677970B. Root rehashed all members and reconciled every product byte with independent-review tree `5d4e25f659eb3299c95080cb8c7a6a9e060e44a4`. The author is STOP; eight untracked Godot-generated legacy UID files were preserved separately, verified untracked and removed after tests.

Actual engineering results: full GUT2931/2931 with51709 assertions (978.005s,exit0); new focused9/9 with667 assertions; existing body/FX visuals33/33 with2402; existing replay/presentation/view67/67 with3568. Seven distinct real-file corruption/lineage/import/extra-member cases each have24 passing fallback checks across the recorded runs. Full GUT contains expected negative errors. Required3-GD compile/import exits0, but direct battle_screen compilation emits a self-reference ext_resource diagnostic independently reproduced on exactC0; this is not an error-free compile claim. Helper/test and actual valid scene tests are clean. RNG/boundary/content/project/docs/status gates pass. Root tools suite ran379 cases in a clean source archive:376 passed,2 skipped and one Git-context error; that unchanged Git-context test was rerun in the actual worktree and passed. The combined result is377 passed/2 skipped, not a single clean archive suite run.

Final implementation normalizes only the trusted expected arena through the existing parser before complete typed equality. Active grid borders retain alpha0.16 and original costly/blocked obstacle borders remain; only background fills yield to original floor/shadow pixels. Nested RoomLayer transform notification and the existing layout signals handle later unsupported geometry without changing replay timing.

Independent candidate review, exact committed-head native observation and Git delivery are separately recorded in `D:/Documents/Dev/Jianghu-outputs/qinghe-a64-coordinator-20260907/FINAL_ADOPTION.json`. This source commit intentionally cannot predict those later results. Source/admission/transport evidence and remaining whole-art, export, full-journey and Human gaps belong in that coordinator packet.
