# DEMO-V1-USABILITY-2 validation

Date: 2026-08-13

Baseline: `d2f51687fea81acece1828b3afc3ed5c56fc321b`

Capsule: `DEMO-V1-USABILITY-2`

## Product decision

This batch fixes the decision-language ambiguity observed in presentation Attempts C/D without changing canonical state, route/combat/survival numbers, authored map topology, loot, or RNG. The screen now exposes one keyboard intent, separates hover preview from focus, requires two visible route activations, clears rejected pending state atomically, labels battle provenance, and keeps arrival feedback out of the next-action area.

The five battle labels are a skeleton-only derived projection: menu drill, ambient encounter, pursuit, main goal, and synthetic fixture. They are supplied by the actual entry point and never inferred from encounter names, artwork, or outcomes. Missing/unknown provenance rejects replay before defeat feedback.

## Coherent batch strides

1. Reconciled clean product worktree, current EXEC capsule, PR topology, dirty set `[]`, contracts, reports, and protected README boundary.
2. Replayed Attempt C/D ambiguity into a focus/hover/pending/arrival/encounter taxonomy.
3. Added a fixed footer that names the actual focused control's Return intent.
4. Made mouse route activation focus the clicked node before emitting the existing intent.
5. Split neutral route prompt, read-only preview, and armed route copy without adding state.
6. Added `clear_pending_route()` and nailed the A-selected → B-terminal stale-visual regression.
7. Replaced the full-screen arrival cover with a compact, click-through top banner.
8. Added entry-provenance battle roles and a fixed encounter header; invalid roles fail before resolution/replay.
9. Kept menu/travel/pursuit/boss runtime entry roles explicit; fixed encounter captures remain visibly synthetic.
10. Updated focused tests for map panel, world screen, main routing, battle presentation, defeat diagnostics, shot parity, and font coverage.
11. Added a reusable Docker verify/VNC runner: source read-only snapshot, tmpfs project/cache, artifact-only writes, Xvfb framebuffer, ffmpeg capture, localhost/password VNC, crash scan, and digest manifest.
12. Captured and visually inspected a native 640×360 Docker framebuffer plus 90-frame H.264 boot recording.
13. Ran changed-GD gates and focused GUT; full import/GUT/docs/status gates are recorded below.
14. Ran the final clean exact-tip production New Game UI-only attempt through Docker/VNC; retained its honest main-goal defeat and stopped at the capsule boundary instead of tuning gameplay inside a usability batch.

## Docker/Xvfb development receipt

Command:

```powershell
tools/run_godot_vnc.ps1 -Mode verify -AllowDirty -SessionSeconds 3 -OutDir reports/raw/docker_vnc/dev-usability-2
```

- base image: `gamecraft-runner:4.6.2` / `sha256:90eaf3f8b60e15ea95de0c3e87e3276414c4cae1355b49471e9d2f52dddaa33d`
- derived image: `jianghu-godot-vnc:4.6.2` / see raw `host_manifest.json`
- framebuffer: 640×360, H.264, yuv420p, 30 fps, 90 frames, 3.0 s
- raw locator: `reports/raw/docker_vnc/dev-usability-2/`
- raw manifest includes dirty inputs and is development evidence, not exact-tip promotion evidence
- first failed display-start attempt is retained at `reports/raw/docker_vnc/dev-usability-2-failed-display/`; the runner now waits for `xdpyinfo` before launching Godot

## Verification

Focused gates and their exact totals are filled from the final run:

- `test_world_screen`: 132 tests / 1803 assertions
- `test_skeleton_battle_presentation`: 5 tests / 63 assertions
- `test_world_map_panel`: 29 tests / 509 assertions
- `test_shot_runner`: 98 tests / 319 assertions
- `test_skeleton_main`: 146 tests / 987 assertions
- `test_battle_defeat_feedback`: 12 tests / 466 assertions
- `test_font_coverage`: 11 tests / 39 assertions
- `check_gd.py`: 7 changed GDScripts / 0 failures
- `check_rng.py`: 7 changed GDScripts / 0 violations
- `check_lab_boundary.py`: 7 changed GDScripts / 0 violations
- Godot import: PASS
- full GUT: 2547 tests / 30195 assertions / 74 scripts / 112.613 s
- `check_docs.py`: 0 inconsistencies / 0 missing gates (111 aggregate reports)
- `check_status_freshness.py --threshold 0`: all 6 labs at 0 commits behind

## Honest gate status

- Autonomous Agent Completion Gate: **contradicted at this exact tip**. A fresh agent reached the visible main-goal battle from production New Game but lost before completion; no retry, seed change, state injection, or hidden planner was used.
- Demo Presentation Gate: **not promoted**. The revised map/focus/encounter semantics were understood, but the product path still failed before CTA/reload.
- Human acceptance: blocked behind both gates; exploratory feedback remains useful but is not acceptance.

## Clean exact-tip Docker/VNC receipt

- source commit: `9ea1c79cc6459911c1b8c66f00414d39c030625c`
- dirty paths at launch: `[]`
- raw locator: `reports/raw/docker_vnc/exact-tip-blind-9ea1c79/`
- runner mode: `vnc`; source mounted read-only; empty tmpfs project/user/cache; artifacts were the only writable bind
- framebuffer/video: 640×360, H.264, yuv420p, 30 fps, 15,787 frames, 526.234 s
- derived image: `jianghu-godot-vnc:4.6.2` / `sha256:78aeb30c4d4307810c0a567e6ae5d7f8ed6a840e966e08000129663bba5d6ad3`
- base image: `gamecraft-runner:4.6.2` / `sha256:90eaf3f8b60e15ea95de0c3e87e3276414c4cae1355b49471e9d2f52dddaa33d`
- raw manifest SHA-256: `f79243d1fa36fe78ed27aa8db61ae3b2532167d45b40c4ddd30c7f4e0292f163`
- continuous MP4 SHA-256: `625e621e9739e1411d4fe73efcb74f8ca035321e9f7c1c03d7ab13aabac0fd61`
- boot PNG SHA-256: `d322c0a66de0bc117f314b67213bf4af220412a1dba7482abbd261e3210a9d1d`
- crash scan: no `SCRIPT ERROR`, `Parse Error`, `signal 11`, `FATAL:`, or `out of bounds` match in Godot/import logs

Visible-only trace:

1. Fresh menu focus named New Game; agent activated it with Return.
2. Town → Bamboo hover exposed 2 days and satiety 100→60; first click armed the route and the second confirmed it.
3. Bamboo arrival was visible through day, satiety, material reserve, avatar position, and current-location changes.
4. Bamboo → Temple hover exposed 1 day and satiety 60→40; the same two-step confirmation worked.
5. Temple arrival auto-focused the visible main-goal challenge; the header identified `主线决战 · 破庙 · 金刚尊者`.
6. The replay ended in a clear loss: player 0/1 alive, enemy 1/1 alive. The agent stopped immediately and did not press Back.

First product blocker: the fresh route was understandable, but the visible action hierarchy did not lead the agent through any scavenge/equip/build preparation before auto-focusing the main-goal challenge. The loss report mentioned insufficient qi, cooldown, and misses; this evidence does not authorize combat-number tuning. It authorizes a separate preparation/build discoverability capsule that reuses existing player actions and previews.

## Reusable entry

`tools/run_godot_vnc.ps1` has two modes. `verify` exposes no ports and forces `--network none`. `vnc` publishes only `127.0.0.1:6080`, generates a one-time password in tmpfs, and never publishes port 5900. Both preserve the source mount read-only and write only the selected artifact directory.
