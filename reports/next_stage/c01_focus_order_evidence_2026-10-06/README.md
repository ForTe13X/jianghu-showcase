# C01 focus-order viewport evidence

The capture uses `rt_c01_group_decisions.tscn` on Godot 4.6.2. Its evidence runner selected three draft offers through the wired draft controls, switched the hero to auto through two registered `rt09_mode` actions, and submitted `companion → focus_target → netter` through the Party Orders controls and the session command route.

- [Archived Submitted order viewport](../../ARCHIVED_GENERATED_MEDIA.md#media-ce660009877a2b3c)
- [Archived Live board during companion windup against the netter](../../ARCHIVED_GENERATED_MEDIA.md#media-f2f49692be80c2b9)
- [Capture manifest and final actor state](capture_manifest.json)
- Reproduction scene: [c01_focus_order_evidence_runner.tscn](../../../godot/reports/next_stage/c01_focus_order_evidence_runner.tscn)

At tick 66, the canonical order remained `focus_target` for `netter`, and the companion's `action_target_id` was `netter` while its action phase was `windup`. The board frame was captured after hiding the Party Orders panel so actor positions and windup markers remain visible.

This is synthetic UI-signal setup and an automated isolated C01 lab trace captured from `Viewport.get_texture()`. It does not establish ordinary-input usability, human playtest, balance, or world encounter integration.
