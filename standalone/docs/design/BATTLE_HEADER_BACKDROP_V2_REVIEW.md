# Shared Battle encounter-title backing V2

Date: 2026-10-01. Standalone project only.

The earlier Battle spacing change separated the title, status and turn rows, but the Cliff V19 Battle recordings still placed the encounter title directly over a busy backdrop. `labs/skeleton_lab/screens/battle_screen.tscn` now adds an opaque dark `HeaderBackdrop` and a one-pixel gold `HeaderDivider` behind the first row. Both are noninteractive `ColorRect` nodes. No battle context, report, replay, input, canonical state or layout height changed.

`docs/design/art_trials/cliff_v1_macro/cliff_battle_header_before_after_v1.png` compares the same header area before/after. The inspected `cliff_guard_battle_header_v1_battle.png` shows the title legible, with the status and turn rows and bottom controls still visible. A fresh ordinary-input Main-host `cliff_guard_battle_header_v1.mp4` repeats the V19 bridge crossing, two void probes, west-rim probe and guard E entry to the declared same-tile Battle. It is H.264, 1280×720/60 FPS, 858 frames, SHA-256 `51DE983E4EB62D85CF44A68A647566FB383EFE9A1E6E445D73C5A43571244C4E`. Godot MCP Pro opened the edited Battle PackedScene and compiled `battle_screen.gd` successfully.

This is a visual presentation check at the captured window size, not broad Battle UI acceptance. The title and status still repeat the encounter name, and the process logs an ObjectDB leak warning at Battle exit. Other resolutions, longer localized names, replay phases and the broader regression remain unverified after this small scene edit.
