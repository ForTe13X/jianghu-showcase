# Task-local Aseprite MCP Pro trial

This folder isolates a copy of the Aseprite MCP Pro v1.2.2 extension under an
`ASEPRITE_USER_FOLDER` profile. Its Lua extension is pinned to port **6518**.
The installed global extension and Codex MCP configuration remain on **6517**.

The local `smoke.mjs` uses the package's installed Node dependencies and opens
one MCP stdio server on 6518. It waits for Aseprite's `get_server_info` command.
It does not write a sprite or touch the original Jianghu checkout.

## Initial result on 2026-10-03

- Global Aseprite PID 48104 connected to the first 6517 Node listener, PID
  20508. The Codex-exposed `aseprite_living_town` tool still returned
  `Aseprite is not connected`, because other stdio server instances do not own
  that editor WebSocket.
- A separate Aseprite launched with this task-local user folder while the
  6518 smoke server listened. No TCP connection to 6518 appeared in 30 seconds;
  the smoke command exited with code 1. That test editor was then closed.
- The package documents a possible first-run WebSocket permission dialog.
  Its presence was not confirmed in the task-local editor, and no permission
  prompt was accepted or dismissed.

## Working 6518 retry on 2026-10-03

I launched `smoke.mjs` as the only task-local Node MCP server on 6518, then
launched a visible Aseprite with `ASEPRITE_USER_FOLDER` pointing to this
folder's `user` profile. `smoke_retry_err.log` records the 6518 WebSocket
listener and `Aseprite connected`; `smoke_retry_out.log` records a successful
`get_server_info` response on attempt 28: Aseprite 1.3.18.6, extension
1.2.2, API 41, port 6518, `ui_available=true`, and 122 reported commands.
The smoke client closed normally after its response. This verifies the isolated
editor link. A second task-local MCP client (`probe.mjs`) used `open_sprite`,
`get_sprite_info`, `get_color_stats`, and `close_sprite` on the existing
`bandit_foothill_wang64.png` without saving or changing it. Its captured
`probe_bandit_out.log` reports a 256×256 RGBA, one-frame atlas with 29 unique
colors. This proves read-only native sprite inspection on 6518; edit/export
commands remain untested.

For a new session, start one `smoke.mjs` or other task-local stdio client on
6518 first, then launch the isolated Aseprite profile. Allow roughly 30 seconds
for first connection. Keep only one MCP stdio server bound to this port.
Codex's exposed `aseprite_living_town` connector remains a separate 6517
instance; use the task-local 6518 client for this project. The official
[Aseprite preferences-folder documentation](https://www.aseprite.org/docs/preferences-folder/)
confirms that `ASEPRITE_USER_FOLDER` selects an independent profile.
