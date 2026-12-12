# Verified local toolchain

Checked through 2026-10-03. The standalone project is
`D:/Documents/Dev/jianghu-standalone-20260924`; the original checkout is not a
runtime dependency.

| Component | Verified version / location | Purpose |
| --- | --- | --- |
| Godot | `4.6.2.stable.official.71f334935`, `%LOCALAPPDATA%/Programs/Godot/4.6.2/` | Play/edit; installed persistently from the same official binaries used for the captures |
| Godot MCP Pro | `1.16.0`, `addons/godot_mcp/` | Development validation and editor/runtime inspection |
| PixelLab | Prior MCP outputs pinned with assets; current usage exhausted | Existing production sprite/object/terrain sources and provenance |
| Built-in ImageGen | Codex image generator | New bitmap trials; generated sources copied into the project before use |
| Aseprite MCP Pro | v1.2.2 global 6517; task-local extension and client pinned to 6518 | Isolated GUI/editor WebSocket and read-only atlas inspection verified on 6518 (Aseprite 1.3.18.6, 122 commands); Codex's exposed Aseprite connector remains on 6517, so task-local calls use the 6518 stdio client; edit/export still untested |
| Blender Lab MCP | Blender 5.2.2 LTS at `D:/Program Files/Blender/blender.exe`; Blender Lab add-on 1.0.0 installed for 5.2 | Optional 3D scene work; current MCP call cannot connect because Blender is not running and `127.0.0.1:9876` has no listener |
| ffmpeg / ffprobe | `8.1.2-Jellyfin`, `%LOCALAPPDATA%/Programs/Jellyfin-FFmpeg/` | Convert Movie Maker AVI to H.264 MP4 and inspect media |
| Python | `3.10.10`, `C:/Users/Administrator/miniconda3/python.exe` | Native source assembly and evidence recipes; Pillow and NumPy are available |
| CairoSVG | `2.9.1`, available in the project Python environment | Render the current Bamboo road/district/action layout graphic from SVG |

The installed main Godot binary SHA-256 is
`975BF1D254B989EE12B64DF4D07DA692A31175F72424BAA180F1078BFC0D71B0`.
The console wrapper is installed beside it. `Run-Standalone.ps1` uses this
persistent installation and accepts `-Godot` for a different machine's path.
Its PowerShell syntax was parsed successfully. The normal-runtime movie was
recorded by launching the project directly without an active editor connection.

The editable project requires Godot and the project files. Python, ffmpeg,
PixelLab, ImageGen, Aseprite, Blender, and the MCP servers are development/capture
tools. The matching Godot 4.6.2 Windows export template is installed, and
`Export-Windows.ps1` reproduced an EXE+PCK pair. A launched export, packed
resource probe, hashes, and limits are in `docs/export_windows_v1/README.md`.
The exported EXE+PCK pair does not require these development tools.

The standalone game currently has no `.blend`, `.gltf`, `.glb`, `.fbx`, or
`.obj` source. Its layered Bézier terrain and reusable scenery live in Godot
2D scenes, so Blender is not on the current sprite/region acceptance path.
The [official Blender Lab MCP guide](https://www.blender.org/lab/mcp-server/)
describes the add-on and server for Blender scene analysis and Python API work.
The prior default-scene connection is recorded in `REIMPLEMENTATION_STATUS.md`;
the current disconnected check does not invalidate that historical result.
