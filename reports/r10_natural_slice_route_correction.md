# R10 Natural Slice — route correction checkpoint

## Decision

- Capsule: `R10-NATURAL-SLICE-1`
- Baseline: `116928d7ed6a84b97dc3e31004d9dae668832e40`
- Retained failing seed: `1786528854170`
- Single product correction: `tile.qinghe.ruined_temple.travel_cost` `2 → 1`.
- Rejected alternatives: global satiety decay change, guaranteed recovery loot, market exception, commodity eating, terminal grace, combat tuning.

The correction is destination-costed. Bamboo → Temple is now one day; Temple → Bamboo remains two days. It changes no reducer op, RNG stream, save schema, ID/tag, combat value, loot weight, or market price.

## Before evidence

The immutable Day5 Bamboo save remains an old-v5 counterexample with embedded Temple cost 2:

- source save SHA-256: `194f4b809a5c2682ec204d8f134c6c14a01d35fcac26295a733a9bccbcfec68a`
- production UI diagnostic video: `reports/raw/r10_natural_slice/day5_checkpoint_ui_diagnostic_20260813T0042.mp4`
- video SHA-256: `01eede33cb0fe3f289604bdba6db9dfb4ca9b94f3bc59057584f3917a4d18b08`
- observed quote: `2 天 / 温饱 40→0 / 抵达即断粮终局`

This diagnostic proves the old checkpoint is impossible without supply. It is not a New Game completion attempt and is not rewritten by the correction.

## Corrected contract evidence

For newly created canonical states:

- Town → Bamboo → Temple: 3 days.
- Day3 Town state with satiety 80 → Temple: satiety 20, nonterminal.
- Day5 Bamboo state with satiety 40 → Temple: satiety 20, nonterminal.
- Temple → Bamboo: 2 days; the asymmetry is intentional because cost belongs to the entered tile.
- TravelOffer preview and real `move_to` agree on elapsed day, satiety after, and terminal state.
- UI route detail reads the same DTO and shows `路上 1 天` plus `温饱 40→20`.

## Compatibility boundary

GameState v5 embeds `world.tiles`; existing saves keep their authored snapshot. This checkpoint performs no v6 migration and no disk-data overlay.

## Deterministic diagnostic window

The predeclared sparse window was `1,8,15,22,29`, policy `boss_naive`, 60-day ceiling, with same-seed double runs:

- deterministic replay: 5/5 identical;
- reached Temple and pressed the boss action on day 3: 5/5;
- first ordinary battle: 4 wins, 1 loss (the loss is retained, not filtered);
- boss wins: 3/5;
- all five runs reached the survival terminal on day 5.

This separates the old route blocker from later combat/recovery behavior. It is not an autonomous-completion claim: the policy is scripted, the window is small and correlated, no production UI input was used, and no completion CTA/save reload was observed.

## Production New Game UI-only acceptance

Two independent fresh-save attempts ran on source commit `b1f065bc82e155db51c7b4c7c0b0eb5d0c5e9f25`
(tree `03e25aeb2ff94a58412da172f9b4df853fa01714`) with Godot
`4.6.2.stable.official.71f334935`. A separate blind mini-session received only the player goal. It used the
production `Jianghu (DEBUG)` window and visible mouse/keyboard input; it did not read source, tests, save files,
logs, seed values, route advice, or internal identifiers, and did not restart, inject state, or call a private
gameplay entrypoint.

- attempt 001: PASS — New Journey → Bamboo scavenge → equip Qingzhu armor → Temple scavenge → 18-turn boss win
  → completion CTA → menu → Continue Journey reload. Final reload: day 3, Temple, HP 40/120, satiety 40,
  one wound medicine, completion retained. The raw MP4 recorder was stopped without a `moov` index and is
  deliberately classified as invalid media, not accepted video evidence. Its save ring remains frozen.
- attempt 002: PASS — a second empty-save run reached Bamboo, scavenged/equipped, reached Temple on day 3 with
  satiety 40, equipped Huiyan sword, won the boss fight in 9 turns, used the completion CTA, and reloaded the
  completed state. Final `save.json`: SHA-256
  `ff8d163e788374d5e0d0f1c114f03e84cee69fa769bd085c53b6f6ae7394e76f`, StateHash
  `ed31df0b31d292ccbf6975796decd6bbf29ba41f18b8409e190a0979f9b5606b`, run seed
  `1786586406037`, day 3, Temple, HP 41/120, satiety 40, boss defeated once; world/loot cursors
  `-2436373257360085909` / `3388403249146836210`.
- continuous attempt-002 capture: raw MKV SHA-256
  `fe9d56b6c7d98c418cdcacafd5f9424a777f2f7c7af976d2b149e7279f2cbf96`; recovered MP4 SHA-256
  `20cc545c3ecd5beada0db060dfed8f34c09409256196f3f5b515d5b0b794b606`; 3284 H.264 frames,
  344.433 seconds, 7680×2160 desktop capture. Full decode passed. The final-frame PNG SHA-256 is
  `60b402a34cee41bc6ad97552a2d2bd51e722c2d6bad3fef5c990268569709db1`.
- local artifact locators: `reports/raw/r10_route_correction/fresh_new_game_attempt_002_20260813.mkv`,
  `reports/raw/r10_route_correction/fresh_new_game_attempt_002_20260813_recovered.mp4`, and
  `reports/raw/r10_route_correction/attempt002_reloaded_completion.png`. Raw artifacts are intentionally
  ignored; this committed receipt binds them by digest. Attempt 001's invalid MP4 remains quarantined at
  `reports/raw/r10_route_correction/fresh_new_game_attempt_001_20260813.mp4`, SHA-256
  `f670928521d49f6cceeaa31161a2927ab57d9d8238cdab966029f5dacd08def9`.
- save isolation: the user's pre-attempt ring was restored byte-for-byte (`save.1.json` `194f4b80…`,
  `save.2.json` `5964fde2…`, `save.json` `36853f6a…`). Both attempt rings remain in timestamped sibling
  directories; no save was deleted or overwritten.

Verdict: the Autonomous Agent Completion Gate is achieved for this correction checkpoint. The Demo Presentation
Gate is not achieved. Attempt 002 exposed a real focus/intent defect: the first mouse click appeared to focus
rather than activate, then Return triggered an unintended training/Blackwind action before the intended journey.
The gray text-heavy engineering presentation, selected-versus-current map ambiguity, and pessimistic boss damage
forecast also remain product-facing defects. They are inputs to the next presentation/UI capsule, not grounds for
silently widening this route correction.

## Verification checkpoint

- `check_content.py`: 232 content files, 0 violations.
- `check_project.py`: 10/10.
- `check_rng.py`: 136 GDScript files, 0 violations.
- `check_lab_boundary.py`: 69 lab files, 0 violations.
- focused GUT: `test_travel_resolver` 18/18; `test_world_tile_state` 34/34; `test_game_state`, `test_world_screen`, `test_loop_sim` 166/166; `test_skeleton_main` 146/146.
- `check_gd.py`: 138 GDScript files, 0 failures.
- Python gate self-tests: 270/270.
- full GUT: 2512/2512 tests, 29,559 assertions, 114.896 seconds, exit 0.
- full GUT log: `reports/raw/r10_route_correction_full_gut.log`, SHA-256 `71c29f6cbb52280dc758ba6bd456f9e0d8192b15cd4ebe3b7300c9745d765c55`.
- docs/status: 2,512 GUT tests, 9 gates, 68 test files, 8 ADRs, 109 reports; all six lab STATUS files at zero-behind.

Autonomous completion is green; presentation/input polish remains a separate red gate.
