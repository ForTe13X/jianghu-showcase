# QINGHE-BATTLE-LOG-PREFIX-A62

Status: adopted bounded implementation contract; implementation and exact-head acceptance are separate. Base A60 C1 `e9926199b518cae46835620a295ed9a42e86451d`, tree `b8dcd1d31f3943bf304882df3217c592c7d6a866`. Consumer: `SkeletonBattleScreen`, both normal automatic playback and deterministic snapshot projection. This changes presentation only, with no new gameplay/Report/Event/save schema, IDs, tags or simulation authority.

Implementation evidence (2026-09-07): six frozen files in CODE_READY SHA256904704cfedefaf14dad9ee4fd53680c1726fb985ea98ebe9a2a80232349e20cd, C0 2de95ff4314bae0df8aef8195cbe954a871030a3, root precommit tree a64b90dde87cc143d79d4d158f74d5425c62ff5c. Author package540deb566c96e8dfde0618db4dd927c718f298a23c6c7a3b607826e72d7fe7d0 passes5 GD compiles, targeted267/267 with6486 assertions, full isolated GUT2922/2922 with51040 assertions and static gates. Root Python379 tests OK/2skips. Independent REFUTE package6acf70e43dcb6db15461372c6c7c0fc94fd2b094d84cfd00eb503adfb238903e passes1423 own checks, kills7 target semantic mutants plus1 supplementary omission, and independently runs4 frozen regressions/96 assertions. Final code blobs must match the precommit tree. Native, final head/tree and Draft PR are separately bound by the coordinator FINAL_ADOPTION.json; headless checks grant no native/art/Human acceptance.

## Problem and intended behavior

The current `_ready` assigns `_compact_log(_render())`, the last three lines of the complete final report, to Log before replay. Later Zone layers currently obscure that corner, so the reviewed native A60 images do not show readable premature outcome text. A new layer order must not expose this latent issue. The result banner already waits for a result beat and retains that gate.

Before the first applied beat, the compact current-event Log shows a neutral ready/source message. During playback it shows at most three recent, already-applied replay events with useful actor/target names and current action text. Use only validated projected beat fields and stable display dictionaries. Empty presentation cues may be omitted or named with truthful event-kind labels. Do not inspect future beats or use the final formatter to populate this current-event surface.

Apply the same event append/result gate in normal and snapshot paths. Snapshot N means the existing applied prefix through N, clamped as currently supported; normal continues using its existing Timer/next-beat clock. Do not change timing, path/position/cue/HP behavior, actor pivots, result calculation or canonical commit order to satisfy UI checks. A first hit cannot appear before that hit beat has been applied.

Provide one explicit full-report detail surface accessible after the result beat, with a compact `战报` control and a close action. Before result the control is disabled and its handler refuses opening; the detail text remains empty. On the result beat enable it and make the existing complete formatter (including reasons, spoils, and applicable defeat observations) available. No hidden diagnostic data may grant a second route around that gate. Detail is presentation-only, scrollable, within the native viewport, keyboard/focus reachable after result, and closes without leaving battle or changing state. Result-detail availability must not depend on an optional banner texture loading successfully. Returning keeps the existing return-screen/committed-result semantics.

Remove the debug seed from the always-visible status line and retain it in the explicit completed-report detail. Preserve correct encounter/source meaning, including ordinary NPC assault rather than voluntary sparring. New UI copy belongs in the existing display dictionary and font coverage path. Preserve diagnostic messages for missing/malformed input; reject missing roles and invalid replay before showing a playable-looking board or enabling detail.

## Layout and information guarantees

Keep the 640x360 native logical composition and at least 500x250 battle Field. The compact Log remains inside Field, readable, at least150 and at most160 wide, at most48 high, and at most4 explicit lines; it must actually draw above the board panels. Preserve meaningful visibility and bounds of EncounterHeader, FocusBar, Log, Controls, Back, Pause, both roster rails and combatant markers. Place the new small report control within the existing control row. Do not delete existing composition assertions or hide required nodes to obtain a green check. A detail popup may temporarily cover the board only after explicit opening; it starts closed.

The A61 static art research remains HOLD for three furniture footprints. Its materials/thin HUD are design references, not exact layout or generated runtime assets. No PNG/atlas/import/archive/resource-admission changes, furniture repositioning, new roof/room code or full art acceptance is included here.

## Implementation ownership

Coordinator alone owns this document, skeleton CONTRACT/STATUS, EXEC_PLAN/BACKLOG, all Git/index/ref/PR writes and native capture. One Runtime Implementer owns only:

- `godot/labs/skeleton_lab/screens/battle_screen.gd`
- `godot/labs/skeleton_lab/screens/battle_screen.tscn`
- `godot/labs/skeleton_lab/battle_log.gd` (display-copy additions only; do not weaken or replace full formatter semantics)
- `godot/tests/unit/test_skeleton_battle_presentation.gd`
- `godot/tests/unit/test_skeleton_main.gd` (only battle log/result/loot display expectations affected by this timing contract)
- `godot/tests/unit/test_battle_defeat_feedback.gd` (coordinator-approved extension: only `test_fixed_visual_recipes_are_real_distinct_supported_losses`; keep all three actual loss/analyzer comparisons, add pre-result empty/locked and post-result same-observation checks)

The existing Main loot test currently expects spoils in Log immediately after entering battle. Replace that premature expectation with stronger paired assertions: inventory/save consequences are already committed, no spoils are readable before result, and the same reported spoils become readable in accessible detail after result. Preserve the loss/no-loot and boss/no-loot counterexamples and all canonical/save assertions. Do not alter Main runtime or report producers. Request a bounded lease extension from coordinator if a genuinely necessary different product path is found; do not self-expand.

## Falsifiable acceptance

1. Valid spatial NPC and non-spatial encounters: ready, first event, before/after damaging hit, just before result and result. No future outcome/death/loot text on readable current-event surfaces or in the unopened detail before result. Include a distinct injected final-spoils sentinel in the test context to detect future leakage without changing the underlying valid report.
2. Normal Timer observation and snapshot prefixes produce the same safe current-event sequence at equivalent applied prefixes; pause prevents new events while existing animations retain their current semantics. The supplied Report, event ordering, positions, canonical state and RNG data remain identical.
3. Result control: disabled/handler guarded before result; enabled after result; full report/seed/reasons/spoils available when opened; scrolling/close/focus recovery work; no accidental Back route. Missing banner texture still permits truthful final detail. Invalid role/missing report/rejected projection has no enabled report detail.
4. Preserve existing composition and add meaningful occlusion/layer checks plus native-scale inspection. Current-event text remains compact and readable. New popup is bounded and its complete content reachable. Existing body/FX/protected archive files remain byte-identical.
5. Run changed-GD compile, targeted presentation/Main/battle-log coverage, appropriate Python/static gates, and full isolated GUT. Every Godot process receives private APPDATA/LOCALAPPDATA/TEMP/TMP, with actual user:// measured. Keep expected-negative test logs distinct from clean normal gameplay logs. Independent REFUTE must use frozen candidate bytes and real mutants; coordinator alone performs exact-head normal native multi-frame review.

Stop at the bounded candidate, test receipts and frozen source manifest with token `A62_PREFIX_SAFE_BATTLE_UI_READY_FOR_REFUTE`. No push, PR, shared-doc edits, successor, visual promotion or Human claim. Full four-reference/my_ai_town art remains NOT_ESTABLISHED; Human NOT_RUN.
