# B01 paired participant preflight evidence

Capture date: 2026-10-06. Engine: Godot 4.6.2-stable. Godot MCP Pro 1.16.0 used port 6511. The preview runs `world_sparring_preflight_demo.tscn`; its source encounter comes from `SkeletonMain.menu_battle_setup`. Both 1280×720 screenshots were captured from the running Godot viewport by calling `Viewport.get_texture().get_image().save_png()` through Godot MCP `runtime exec`.

- [Archived Top of the combined blocker list](../../ARCHIVED_GENERATED_MEDIA.md#media-fcaa8d88e22d604d)
- [Archived Bottom of the combined blocker list](../../ARCHIVED_GENERATED_MEDIA.md#media-5fee01dd667837f4)

The scene shows Chen Yu's current build/resources and the actual authored Qinghe rival (`npc.qinghe.rival`, 135 HP / 50 Qi). Runtime inspection confirmed 22 blocker labels, including the explicit narrow-alley cell/portal mapping blocker, and `StartButton.disabled=true`. Godot MCP simulated input clicked “返回清河镇”; the runtime then reported that no scene was playing.

`WorldSparringMapper.inspect_duel` validates the assembled player against the supplied canonical preview, pins the encounter and topology, and emits independent player/rival setup hashes referencing one static RT `content_hash`. It keeps the rival's exact source slot order. Inspection remains blocked because both actors lack complete RT skill, target, stat/poise and deck mappings.

## Verification

- `test_world_sparring_mapper.gd`: PASS, 13/13 tests and 303 assertions.
- `test_world_sparring_preflight_view.gd`: PASS, 3/3 tests and 19 assertions.
- Godot MCP script validation: PASS for mapper, view, demo and both tests.
- Runtime inspection: PASS; opponent identity/resources rendered, all 22 blockers present and Start disabled.
- Close-button path: PASS through Godot MCP simulated input.
- `check_rng.py` on the two changed test scripts: PASS, 0 violations. `check_lab_boundary.py` on the changed paths scanned 0 eligible core/lab files because this slice is in `godot/game` and `godot/tests`.
- `check_docs.py`, `check_status_freshness.py`, and `git diff --check`: PASS.
- The repository `check_gd.py` helper is NOT_RUN because this environment has no configured `godot` PATH shim; Godot MCP script validation compiled all five changed GDScripts successfully.

Focused GUT commands (from `godot/`):

```powershell
& 'C:\Users\Administrator\AppData\Local\Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64_console.exe' --headless --path . -s res://addons/gut/gut_cmdln.gd -gconfig= -gtest=res://tests/unit/test_world_sparring_mapper.gd -gexit
& 'C:\Users\Administrator\AppData\Local\Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64_console.exe' --headless --path . -s res://addons/gut/gut_cmdln.gd -gconfig= -gtest=res://tests/unit/test_world_sparring_preflight_view.gd -gexit
```

## Provenance and limits

The repository HEAD before this slice was `c6dd955`. The worktree already had other changes; the following SHA-256 values identify the captured source and screenshots:

| File | SHA-256 |
|---|---|
| `godot/game/battle/world_sparring_mapper.gd` | `3F1C4F235AEBC3AF3C3588851772D59D67188FA99AEDCB659E308E4CD3758CE8` |
| `godot/game/battle/world_sparring_preflight_view.gd` | `3964D60E2A0B450DABD063178B4B33CB33A7D4A5B51DC7F3128687EA20E5F892` |
| `godot/game/battle/world_sparring_preflight_demo.gd` | `07CF8F715400C754911FD4E0EAFBDE2E7FFB9B74EC9A677F995E00B94BB88ECE` |
| `godot/tests/unit/test_world_sparring_mapper.gd` | `5FE34E430B621B72A1AEB7C82CF84C7200A80C59A442F100A578474CF96CBDA4` |
| `godot/tests/unit/test_world_sparring_preflight_view.gd` | `3187677E28E4AD5A21A9E156BA7EEAAB2D95037AAE43A69B7177F7E1C43F86A5` |
| `preflight_pair_blocked_top.png` | `38B7152FEAF9FC3FF12326112713469202ACD558DFF99E7268A4D52C441DCD07` |
| `preflight_pair_blocked_bottom.png` | `0B6E44D8980B638D779F07D5BCEAB8F6231DAC0175FF75093D54A62716534387` |

This is source-participant preflight evidence, not two playable RT builds, a live world-screen integration, a battle, a human playtest, or the narrated gameplay walkthrough. AC-10 and B02 remain open; no rewards or canonical world-state changes are claimed.
