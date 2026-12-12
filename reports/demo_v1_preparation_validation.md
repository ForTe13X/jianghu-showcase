# DEMO-V1-PREP-1 validation

Date: 2026-08-14

Baseline: `61262dc2a0da5f81b68d709a63fdbe029ce29024`

Implementation checkpoint: `bdb1564c582b21ef6884dac24b6e5ff33a5ce0f7`

Capsule: `DEMO-V1-PREP-1`

## Verdict

- Preparation/focus/confirmation implementation: **complete**.
- Autonomous Agent Completion Gate: **contradicted**.
- Demo Presentation Gate: **not promoted**.
- Human acceptance: **not run**.

The exact-tip failure from `DEMO-V1-USABILITY-2` was real: a fresh visible-only player followed the route, arrived at the Temple,
auto-focused Challenge, and entered the main-goal loss without using existing preparation actions. This batch corrected that local
presentation protocol without changing combat, loot, survival, travel, canonical state, save schema, RNG, IDs, or assets.

Two retained production attempts show that the correction materially changed player behaviour: both agents scavenged; the full-budget
attempt read the boss preparation summary, scavenged all three visited locations, understood the two-stage Challenge, and reached the
real boss. The product still did not complete. The next first blocker is recovery/preparation action discoverability after an ordinary
loss: the fold prominently exposes permanent-max-HP Rally while medicine and equipment actions remain far below the map and build text.

## Coherent batch strides

1. Reconciled the clean product worktree, current EXEC capsule, PR topology, contracts, raw prior failure, and protected README demo block.
2. Replayed the exact prior blind failure into three separate facts: action ordering, preparation disclosure, and challenge commitment.
3. Audited cross-lab ownership and proved the existing skeleton context already carried all honest facts needed for a minimal correction.
4. Audited the 640x360 fold and rejected a portrait/card expansion that lacked a boss-identity-to-asset contract.
5. Added red nails for fresh/spent Scavenge focus, exact preparation facts, malformed inputs, two-stage Challenge, and route-arm exclusion.
6. Added a skeleton-private preparation summary from the one current build, equipment rows, equippable rows, and existing scavenge gates.
7. Changed initial focus to Rally -> Scavenge -> Challenge -> map, retaining Challenge focus when the local scavenge action is spent.
8. Added a UI-local first-confirm/second-submit Challenge protocol; the first activation mutates no state and emits no gameplay signal.
9. Kept route and Challenge confirmation mutually exclusive and kept mouse/Return semantics identical.
10. Realigned the real screen-vs-loop-sim action-surface gate so it exercises both visible Challenge activations.
11. Ran focused gates, import, all repository Python gates, and the serial full 74-script GUT suite.
12. Committed the green implementation, then launched that clean exact tip through the source-read-only Docker/Xvfb/noVNC runner.
13. Retained an infrastructure-delayed visible-only attempt that still proved the preparation surface changed player behaviour.
14. Ran an independent full-budget visible-only attempt with no source/save/seed/planner access and retained its ordinary losses.
15. Finalized both native 640x360 continuous recordings, ffprobe receipts, digests, crash scans, contact sheets, and player traces.
16. Stopped at the capsule boundary and recorded recovery/action-hierarchy as the next product blocker instead of tuning Boss numbers here.

## Implementation and authority boundary

- `%BossPreparationLabel` is visible only when the existing boss offer says the boss is here.
- It reports only the unique current build display name, occupied/total equipment slots, currently equippable row count, and the existing
  local scavenge gate. Malformed rows fail closed as unverified; the screen does not invent zeros.
- If local Scavenge is actionable, it receives initial focus before Challenge. Once that action is spent, Challenge remains reachable and
  becomes the initial current-location action.
- First Challenge activation only arms visible confirmation copy. A matching second activation emits the unchanged `boss_requested`
  intent. Focus change, another action, route selection, screen rebuild, or submission clears the arm.
- No new context key, public signal, canonical field, reducer delta, save version, RNG draw, ID/tag, content row, or asset was introduced.
- No win probability, recommendation, hidden loot, enemy attack element, or inferred portrait identity is shown.

## Verification

- changed GDScript compile gate: PASS.
- changed GDScript RNG and lab-boundary gates: PASS, 0 violations.
- content/project/docs/status gates at the implementation checkpoint: PASS.
- `test_world_screen`: 139/139 PASS, 1839 assertions.
- `test_skeleton_main`: 146/146 PASS, 1008 assertions.
- `test_loop_sim`: 166/166 PASS, 1216 assertions.
- font coverage: 11/11 PASS, 39 assertions.
- final full GUT: 74 scripts, 2554/2554 PASS, 30276 assertions.
- true-framebuffer crash scan: no `SCRIPT ERROR`, `Parse Error`, `signal 11`, `FATAL:`, or `out of bounds` match.

One early full-suite run was invalidated by a timed-out wrapper leaving a concurrent Godot process on the shared `user://` test-save
surface. The isolated affected scripts then passed, and the final full suite passed serially with no second process. The invalidated run
is not counted as evidence.

## Clean exact-tip Docker/VNC receipts

Common provenance:

- source: clean `bdb1564c582b21ef6884dac24b6e5ff33a5ce0f7`; dirty paths at launch `[]`.
- derived image: `jianghu-godot-vnc:4.6.2` / `sha256:4b12ace52a28f9c27f0b5d983d4bc9a12d5a4fe7e63c37c6bbb91897ead996f7`.
- base image: `gamecraft-runner:4.6.2` / `sha256:90eaf3f8b60e15ea95de0c3e87e3276414c4cae1355b49471e9d2f52dddaa33d`.
- Docker server: 29.3.1; Godot: 4.6.2; Xvfb display `:477`; native viewport 640x360; 30 fps.
- source was mounted read-only; project/home/cache lived in tmpfs; only the selected raw artifact directory was writable.

### Attempt 001 — retained, infrastructure-delayed, incomplete

- raw locator: `reports/raw/docker_vnc/prep-bdb1564-attempt001/`.
- recording: 900.000 s, 27,000 frames, H.264, yuv420p.
- MP4 SHA-256: `14792db483c0a4beb3f4b965eeae80fa742635b6a76aa550f869bb2ca01dbdb1`.
- runner manifest SHA-256: `4618b7d555662937c23431a48d79d5c598307967a69b53a141a75a99342b239c`.
- contact sheet SHA-256: `89a72e0ad2636fae64c07cc99edb34afe4b5b19b7ffabdb2f9e396ac8337394f`.

Windows Computer Use could not establish a policy-verifiable Chrome URL and the Chrome-control extension was absent. Neither failed
connection started gameplay. The in-app browser later connected, leaving only the final part of this recording as player time. That
visible-only player started New Game, scavenged Town/Bamboo/Town, viewed build requirements, equipped Old Iron Sword and Light Bamboo
Armor, survived a Bamboo loss, and then returned to Town. The product correctly disabled a route whose quote would arrive at satiety 0.
The attempt ended before boss/CTA/reload and is evidence of changed preparation behaviour plus route-recovery risk, not a full time-boxed
completion verdict.

### Attempt 002 — independent full-budget attempt, FAIL/incomplete

- raw locator: `reports/raw/docker_vnc/prep-bdb1564-attempt002/`.
- recording: 1493.667 s, 44,810 frames, H.264, yuv420p.
- MP4 SHA-256: `3f204f22e5b11bcc4812a822fd61ea94827a61b2c3506e06a9bf5696d6bd80de`.
- runner manifest SHA-256: `a8d1c22bfc31ef1ff50b4f7a647a06ee8d0a8addfc38ec2f81a7c931ae3f18ec`.
- contact sheet SHA-256: `ba0a7be7936dae766692a280a110b3f298fdabfce9905196281dd2582492959a`.
- keyframe sheet SHA-256: `e826bd7e169fe59a7c525ec6c6f3863af713a890bbeb4c3b205f43943c29a813`.

The independent agent received no first-attempt trace, source, save, seed, hidden identifier, planner output, or private entry point. It:

1. started a fresh New Game and scavenged Town;
2. travelled through Bamboo, scavenged Bamboo, then reached the Temple alive on day 3 at HP 120/120 and satiety 40;
3. read the boss resistance/unknown-outcome copy and the new exact preparation line (`current build`, `0/5`, `2 equippables`);
4. scavenged the Temple, then used the visible two-stage Challenge and entered the real main-goal battle;
5. lost, returned at HP 0, and saw text saying medicine or Rally could restore action;
6. used the most prominent above-fold Rally, permanently lowering HP max, before discovering medicine/equipment much farther below;
7. entered a second loss, then finally found and used Golden Wound Medicine and equipped Light Bamboo Armor;
8. stopped at the 25-minute budget without completion, CTA, or completed-save reload.

The attempt retained ordinary failure and did not restart, switch seed, inject state, or use a hidden shortcut. It is therefore an honest
Autonomous Agent Completion contradiction at this exact tip.

The runner hashes `session.mp4`, the boot frame, STOP receipt, and logs before its process-cleanup trap fully closes the VNC/websocket
logs; those two infrastructure logs may grow during cleanup. Promotion evidence above uses the stable finalized MP4/manifest digests plus
an independent final crash scan. A later tools-maintenance baton should move manifest creation after all infrastructure writers close.

## Product conclusion and next capsule

`DEMO-V1-PREP-1` fixed the originally claimed local blocker: the player now notices preparation, scavenges before the boss, reads the
current build/equipment facts, and understands that Challenge takes two activations. It did not make the whole product complete.

The next product-level capsule is `DEMO-V1-RECOVERY-1`: make medicine/equipment/recovery actions visible at the moment an ordinary loss
returns the player at HP 0, before the irreversible Rally action dominates the fold. It must reuse existing actions and exact costs;
failure copy may navigate/focus but may not consume medicine automatically, hide Rally's cost, inject loot, recommend a hidden-success
build, change combat/survival numbers, or bypass reducer/RNG contracts. Its acceptance path is production New Game -> ordinary loss ->
visible reversible recovery/preparation -> boss -> completion CTA -> reload, with failures retained.

Art expansion, the remaining four tile vignettes, Living Town-style causal local scenes, and human acceptance remain deferred until the
Autonomous Completion Gate is green. The present screen is more game-like than the former engineering UI, but it is not demo-ready.
