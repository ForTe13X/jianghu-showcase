# B01 AC-09 read-only preflight evidence

Capture date: 2026-10-06. Engine: Godot 4.6.2-stable. Runtime inspection and input used Godot MCP Pro 1.16.0 on port 6511. The screenshots are in-game viewport captures from `world_sparring_preflight_demo.tscn` at 1280×720.

- [Archived Top of the blocker list](../../ARCHIVED_GENERATED_MEDIA.md#media-cbd1cfb7bdb4a677)
- [Archived Bottom of the blocker list](../../ARCHIVED_GENERATED_MEDIA.md#media-052f45b88121487f)

The preview assembles a detached fresh-start world state and runs the existing B01 mapper. It shows the canonical `npc.qinghe.chen_yu` build ID, HP/Qi at 120/120 and 60/60, mapping version/hash, and 13 mapper reasons. Runtime inspection confirmed that Start was disabled. Godot MCP input clicked “返回清河镇”; the runtime then reported that no scene was playing.

## Verification

- `test_world_sparring_preflight_view.gd`: PASS, 3/3 tests and 16 assertions.
- Godot MCP script validation: PASS for the view script, demo script and focused test.
- Godot MCP runtime tree/properties: PASS; all 13 blocker labels were present and Start was disabled.
- Close-button route: PASS through Godot MCP simulated input.

Focused test command (from `godot/`):

```powershell
& 'C:\Users\Administrator\AppData\Local\Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64_console.exe' --headless --path . -s res://addons/gut/gut_cmdln.gd -gconfig= -gtest=res://tests/unit/test_world_sparring_preflight_view.gd -gexit
```

## Provenance and limits

The repository HEAD before this slice was `a9364b86064c110e28dd95acc8d1ca9c244b7fa1`. The worktree was already dirty with other development; this evidence identifies the captured scripts by SHA-256:

| File | SHA-256 |
|---|---|
| `godot/game/battle/world_sparring_preflight_view.gd` | `3e0fc08d7f5b5f42f7d08c7747ed5bd365e05df4a58ef2e0c9a074e4854d89f0` |
| `godot/game/battle/world_sparring_preflight_demo.gd` | `67d7e46339ad23d52fc96af50d2eea12695c58c566f5d07d3c97c53bf898d9fb` |
| `godot/tests/unit/test_world_sparring_preflight_view.gd` | `07f2016cb6e7cff6b13767ab2000ddd76e23c7e4acf5264b308f9a2fc3bf261c` |
| `preflight_blocked_top.png` | `b962b9a2d1e5e4f15ed84704a108a45b8686657e276a634f7b23b46db743d225` |
| `preflight_blocked_bottom.png` | `2f687ba0ed5bf8aba938ee40b9172e6a7abc186d3b570a07fd1f85cfc56971c8` |

This is a UI gate capture from an isolated fresh-start preview, not live world-screen integration, a battle, a human playtest, or the requested narrated gameplay walkthrough. No save, canonical HP/date, battle RNG, or reward state was changed. Both real build inspections remain blocked, and B02 remains closed.
