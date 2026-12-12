# DEMO-V1-RECOVERY-1 validation

Date: 2026-08-14

Baseline: `facf8bf9d6c36f6d71d16ee5ac2cb870fcae99a8`

Implementation checkpoint: `a43c61d7eee6901e3abef0c52fe96aa5896e5a64`

Capsule: `DEMO-V1-RECOVERY-1`

## Verdict

- Recovery presentation implementation: **complete**.
- Autonomous Agent Completion Gate at the exact checkpoint: **PASS in attempt 001**.
- Ordinary-loss recovery branch acceptance: **not exercised**; the retained ordinary encounter was a win.
- Demo Presentation Gate: **not promoted**.
- Human acceptance: **not run**.

The implementation fixes the exact presentation hierarchy exposed by the previous retained loss without changing any recovery rule. At
HP 0, strict existing healing-consumable rows are temporarily promoted above the permanent-max-HP Rally action. The same inventory
action is omitted from the long equipment section, keeps Main's authored order, emits the unchanged `consume_requested` intent, and is
still committed by the existing reducer path. Rally stays visible with its full cost. A pure navigation action can reveal existing
equipment/build controls but cannot consume, equip, or switch a build.

One clean exact-tip production New Game completed the full player loop through visible UI only. The agent scavenged, travelled, won an
ordinary encounter, equipped two items, studied one manual, changed build, defeated the real boss, used the completion CTA, and reloaded
the completed save from Continue. That is positive Autonomous Completion evidence for `a43c61d`. It is not evidence that a fresh player
will discover the new RecoveryPanel after an ordinary defeat, because this run never reached HP 0 before completion.

## Coherent batch strides

1. Reconciled charter, AGENTS, EXEC/BACKLOG, skeleton SPEC/CONTRACT/STATUS, inbox digest, Git/worktrees/PRs, and the latest scheduled review.
2. Preserved the root Lore overlay and protected README demo block by working only in the clean product worktree.
3. Replayed the retained PREP attempt into one narrow blocker: finite recovery existed below the fold while permanent Rally dominated.
4. Audited the existing consumables, Rally, equipment, build, focus, reducer, and save seams; rejected a new cross-lab recovery DTO.
5. Audited native 640x360 geometry and required medicine plus the full Rally price to be readable in the same viewport.
6. Added red nails for first focus, exact copy, action de-duplication, malformed rows, ordering, terminal behaviour, and normal-layout parity.
7. Added a normally hidden RecoveryPanel directly after the vitals line and before Rally.
8. Projected only exact-key, typed, usable healing rows; any malformed row fails the whole promoted surface closed.
9. Reused Main's order and the existing consume text/signal; no healing amount, stock, waste, or satiety rule is recalculated in the screen.
10. Removed promoted medicine from the lower equipment action list so one inventory intent has exactly one executable control.
11. Added pure focus navigation to existing equipment/build controls and proved that it emits no gameplay signal or state mutation.
12. Kept Rally present, fully priced, and first only when no finite healing action exists; alive state retains zero layout cost.
13. Proved the real button still reaches Main's existing consume/reducer/save-rebuild path and ran focused plus full repository gates.
14. Committed and pushed the clean implementation checkpoint to existing Draft PR #15 without touching any other branch or worktree.
15. Launched that exact commit through the source-read-only Docker/Xvfb/noVNC runner and retained one fresh UI-only attempt.
16. Finalized 1,044.934 seconds / 31,348 frames of native capture, crash-scanned logs, recorded hashes, and kept the unobserved recovery
    branch explicit instead of inferring it from a successful run.

## Implementation boundary

- Input is the existing skeleton `consumables` projection with exact keys `id`, `display_name`, `heal`, `satiety`, `usable`, `count`,
  `waste`, and `satiety_waste`.
- The promoted surface exists only while HP is below the action floor and the run is not terminal. It includes only rows with positive
  healing, positive stock, and `usable=true`.
- Invalid type, missing/extra key, negative count/effect/waste, or invalid id/name hides the promoted surface atomically.
- The panel never sorts by healing, waste, price, or inferred value. It does not choose a best medicine.
- `RecoveryPrepare` only moves focus to an existing equipment/build action. The player must still activate the real action.
- No GameState field, save version, reducer delta, RNG draw, content row, ID/tag, public cross-lab contract, asset, or gameplay number changed.
- The one-shot warm-gold-to-white tint is presentation-only and is not persisted.

## Verification

- changed GDScript compile gate: PASS, 4/4 files.
- changed GDScript RNG and lab-boundary gates: PASS, 0 violations.
- content/project/docs/status gates: PASS.
- gate-tool unit tests: 270/270 PASS.
- `test_world_screen`: 147/147 PASS, 1,892 assertions.
- `test_skeleton_main`: 147/147 PASS, 1,015 assertions.
- Godot import: PASS.
- full GUT: 74 scripts, 2,563/2,563 PASS.
- true-framebuffer log scan: no `SCRIPT ERROR`, `Parse Error`, `signal 11`, `FATAL:`, `out of bounds`, segmentation fault, or ALSA match.

An initial mixed shell invocation found `python` absent from PATH and therefore did not execute its three Python commands; only its final
Godot command ran. It was not counted as gate evidence. Every Python gate above was rerun with the explicit Python 3.12 executable and
returned exit code 0.

## Clean exact-tip Docker/VNC receipt

- raw locator: `reports/raw/docker_vnc/recovery-a43c61d-attempt001/`.
- source commit: `a43c61d7eee6901e3abef0c52fe96aa5896e5a64`; tree `ddb191dd246bb0520bbac773a22f6c902558b97e`.
- dirty paths at launch: `[]`.
- derived image: `jianghu-godot-vnc:4.6.2` / `sha256:d0bc629592bd6c09407f1b2389e6a17c9059641100e23bef3a9acb6581bd8b52`.
- base image: `gamecraft-runner:4.6.2` / `sha256:90eaf3f8b60e15ea95de0c3e87e3276414c4cae1355b49471e9d2f52dddaa33d`.
- Docker server 29.3.1; Godot 4.6.2; Xvfb `:477`; 640x360; 30 fps; H.264/yuv420p.
- recording: 1,044.934 s, 31,348 frames, 10,802,873 bytes.
- MP4 SHA-256: `7b715141f7c386d94291421529946c8cc886188bb4f1703048d03275bd207f86`.
- runner manifest SHA-256: `731cf03e380d2ab35d112369de52a30e431d95f7aa205d140728d57e5d279579`.
- host manifest SHA-256: `88a11c7128c77dd10124f56b4182d4a3a70f23f7605907aee490a68fcba466d2`.
- boot frame SHA-256: `d322c0a66de0bc117f314b67213bf4af220412a1dba7482abbd261e3210a9d1d`.
- extracted final frame SHA-256: `db3e4a8986e04f0dc3600c80b45ff64f7298b54433d04b59eb1a5e59970faf2a`.
- contact sheet SHA-256: `c9525ed28cc3d198c0cb75b241a20c1f857deb6db07282f8260b3ce4d7166b6c`.

The source was mounted read-only, the session lived in tmpfs, only the raw artifact directory was writable, and no repository credential
or Docker socket entered the container. noVNC was published only on localhost with a one-time password. The independent player received
no source, log, save, seed, hidden id, planner output, or private entry point. Browser policy required a separate confirmation before the
one-time password could be submitted; this delayed connection but did not alter gameplay.

The manifest is written before x11vnc/websockify cleanup fully closes, so those two log digests in the manifest can differ from their
post-cleanup files. The finalized MP4, manifests, Godot/ffmpeg logs, final frame, contact sheet, ffprobe result, and independent visible
trace are the promotion evidence. This known runner-maintenance issue does not affect the game verdict.

## Attempt 001 visible trace

1. Started the production New Game and read the individual goal and preparation framing.
2. Scavenged Qinghe and received Golden Wound Medicine, a Zhenlei Talisman, and goods.
3. Selected and confirmed Bamboo Road travel, then scavenged Light Bamboo Armor and other loot.
4. Entered a normal `Temple Scavenger` encounter and won in six rounds; no recovery surface appeared.
5. Reached the Temple alive, read the boss's thunder weakness and the explicit uncertainty of the current build, then scavenged again.
6. Equipped Light Bamboo Armor and Zhenlei Talisman, studied the Leiyin manual, and switched to the visible elemental one-shot build.
7. Used the two-stage main-goal Challenge, won the real boss fight in five rounds, and returned at HP 47/120.
8. Saw the exact completion state and save-preserving CTA, returned to menu, chose Continue, and recovered day 3 / Temple / HP 47/120 /
   current build / equipment / resistance / completion state.

The medicine was visible but correctly disabled at full HP. Rally never appeared. The agent did not restart, change seed, inject state,
or use hidden knowledge. This attempt therefore passes the global Autonomous Completion Gate at the exact commit and honestly leaves the
capsule's ordinary-loss recovery branch unobserved.

## Product and portfolio conclusion

This batch closes the implementation defect and restores a clean exact-tip autonomous completion result. It does not make the demo ready.
The final frame and contact sheet still show a dense, scroll-heavy text surface; learning/equipment controls require substantial downward
navigation, and the remaining four tiles still use generic visual fallback. Audio is still a small deterministic cue set, not a complete
mix. Demo Presentation and human acceptance remain blocked.

The next evidence step is one predeclared additional fresh production attempt, retained regardless of result, to seek ordinary-loss
coverage without choosing a seed or restarting after an outcome. If it reaches HP 0, acceptance is visible discovery and execution of a
finite recovery before Rally, followed by continued play. If it does not, the branch remains unit/Main-e2e green but production-unseen.
After that evidence boundary, the next product-level candidates are either the first newly observed blocker or the remaining tile/UI/audio
presentation pass; a causal Living Town/NPC/economy layer still requires its own design and contract and must not be faked by decoration.

## R10-RECOVERY-ATTEMPT-2 exact-tip evidence

Date: 2026-08-14 (pre-existing coordinator capture; no second run issued)

Baseline / source tip: `019d56562190a5db746fd79ca2e10be90c247f12`

Raw locator: `reports/raw/docker_vnc/recovery-019d565-attempt002/`

This is retained as the single predeclared attempt-2 capture. The directory has no runner `manifest.json`, input trace,
save copy, StateHash receipt, or RNG-cursor receipt; those fields remain **unverified**.

Machine-readable media facts:

- `session.mp4`: 640x360, 45,000 frames, 1,500.000 seconds, SHA-256
  `b6b1991b89d3d11c8360e69e313151c3370900699d4612bb2945fe7c6ff9cfc4`.
- final `frame.png`: SHA-256 `d322c0a66de0bc117f314b67213bf4af220412a1dba7482abbd261e3210a9d1d`.
- Source-read-only Docker/Xvfb/noVNC logs are present; no active Godot, Docker, ffmpeg, or VNC process remains.

Visible trace sampled from the retained recording:

1. Fresh menu at approximately 00:00:30.
2. Qinghe start, scavenging, and Bamboo Road selection are visible by approximately 00:05:00.
3. The player reaches Day 3 / Ruined Temple with the boss page visible by approximately 00:10:00.
4. The same Ruined Temple world page remains visible through the final sampled frames; no ordinary-loss report,
   recovery action, boss completion CTA, menu return, or Continue reload is evidenced.

Verdict: **incomplete; ordinary-loss recovery branch_not_observed; Autonomous Completion Gate not established**.
This is not a gameplay balance verdict: the capture does not prove a loss, a recovery failure, or a successful completion.
No retry, seed change, state injection, runtime edit, or Git operation was performed for this record.
