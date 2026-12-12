# AC-42 ordinary-input review

## Source and route

- Project root: `C:\Users\Administrator\.codex\worktrees\ffd2\jianghu\godot`
- Scene: `res://labs/combat_rt_lab/demo/rt_c01_group_decisions.tscn`
- Scenario: `rt.scenario.rt10_2v3`
- Godot: 4.6.2
- Input and capture: Godot MCP Pro 1.16.0, connected on port 6511. Mouse clicks and the `rt08_target_next` action were sent through the game's MCP input service; the image is from the Godot in-game viewport capture.
- HEAD at capture: `753a053250ba331db8b4a6d691df88ce69444da6`, with a dirty worktree. The actor-mark hunk tested in the run was committed immediately afterward as `93574f1ecc463157ef49028ac9552771f88b0396` (`C02: make compact actor marks readable`). Other ongoing worktree changes were not part of that commit.

## Input and observed state

The run used the ordinary draft controls to select three cards and confirm. During the live action phase it cycled the player target from `archer` to `blade`, opened Party Order, selected Focus, issued the order, and returned to the board. The game remained unpaused at `Engine.time_scale = 1.0`.

Readback after the input sequence reported `phase=action`, `combat_tick=488`, `paused=false`, and `time_scale=1.0`. The selected target was `blade`; the companion's canonical order was `focus_target` with target `archer`. The prepared queue contained `c01_close_01`, `c01_close_03`, and `c01_close_06`, displayed as `石桥快斩 | 横桥扫刀 | 石门断势`.

[Archived image: Godot in-game 2v3 action capture showing actor marks, prepared cards, selected target and visible exit](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-c2bb080dbbba6722)

The capture shows the hero, companion and three threats with distinct readable marks. The selected blade is ringed and named in the top status. The prepared-card strip is visible along the bottom, and the EXIT cell at the upper right remains unobstructed.

## Result and limits

The AC-42 interaction and readability checks passed for this isolated 2v3 lab route. Inputs were MCP-generated mouse/action events dispatched through the actual Godot input service, not direct state mutation. No independent human playtest or physical-controller test was run. This review does not establish a production world battle route or full-match balance.
