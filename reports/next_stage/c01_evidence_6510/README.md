# C01 Godot MCP capture on port 6510

These screenshots were captured from the rendered Godot game viewport using Godot MCP Pro 1.16.0 and its CLI connection on port 6510. The editor used the `godot/` project in this worktree and the isolated scene `res://labs/combat_rt_lab/demo/rt_c01_group_decisions.tscn`.

- [Archived Opening draft, tick 0](../../ARCHIVED_GENERATED_MEDIA.md#media-5a35abc588ca6b69)
- [Archived Second draft, tick 600](../../ARCHIVED_GENERATED_MEDIA.md#media-30d3bf7eb9a8e3d5)
- [Archived Automated pressure run ending in defeat, tick 1222](../../ARCHIVED_GENERATED_MEDIA.md#media-e80539f76dd644af)

MCP mouse input selected and confirmed the first two drafts. For the third draft, an engine script selected the first three offered cards and confirmed through the session callback; it then submitted `set_mode=auto` through the session command builder and deterministic `BattleStep` reducer. The terminal snapshot reads `defeat`, with the hero downed at 0 HP.

This is an automated isolated C01 lab trace, not an independent human playtest or a world sparring encounter. The working tree contained uncommitted user C01 scene, presentation, and runtime files at capture time; each manifest records the repository HEAD and route details. No direct computer-use capture was used.
