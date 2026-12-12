# DEMO-V1 Presentation — implementation checkpoint and failed product gate

## Verdict

- Capsule: `DEMO-V1-PRESENTATION-1`
- Baseline: `e819f2531f05537462f49c653f96606126ec1ba9`
- Product branch: `codex/demo-v1-presentation-1`
- Implementation checkpoint: **complete**
- Autonomous Agent Completion Gate on this exact tip: **FAIL**
- Demo Presentation Gate: **FAIL / not demo-ready**
- Human acceptance: **NOT RUN**

This batch turns the engineering projection into a coherent pixel-wuxia presentation layer, but it does not
claim a playable demo. Four fresh production UI-only attempts were retained. The latest attempt reached the
Temple and entered multiple battles, yet never exposed the exact boss completion header, persistence CTA, or
completion reload. Static screenshots, strict replay tests, and a visually improved battle screen cannot replace
that missing player journey.

## Coherent 16-stride delivery

1. Reconciled the clean product worktree, baseline, active branches, dirty paths, contracts, and protected README block.
2. Froze the presentation boundary: read-only derived projections only; no local-map state, NPC schedule, biome, or balance changes.
3. Corrected menu click/Return intent handling and selected-versus-current map semantics.
4. Admitted only three reviewed scene backdrops with immutable source/blob/digest and rights boundaries.
5. Added world-owned `WorldTileDisplayFacts`, an exact-key, visibility-cropped player-safe projection.
6. Added StateHash-bound `SkeletonTileVignetteContext`; same input is deterministic and leaves state/RNG untouched.
7. Composed Qinghe Town, Bamboo Road, and Ruined Temple vignettes; the other four tiles retain an explicit generic fallback.
8. Added current-player marker, selected route, two-step travel confirmation, terminal-route guard, and arrival feedback.
9. Added derived travel/receipt/avatar animation without persisting presentation phase.
10. Added versioned `SkeletonBattleReplay.project(report, setup)` with fail-close event/reference/HP-ledger validation.
11. Ported only presentation semantics from `codex/board-art-pb@04de5f1`; no branch merge and no combat simulation changes.
12. Added battle backdrops, cards, portraits/sprites, HP bars, action/hit/down cues, and result banners.
13. Added deterministic, owner-authored UI/travel/hit/result tones with no sampled audio and no RNG.
14. Closed 640×360 geometry, focus, scroll, Back, malformed DTO, unknown character, and no-hidden-leak tests.
15. Captured true framebuffer reference frames and four continuous production-input attempts, retaining failures.
16. Restored the user's save ring byte-for-byte and closed the capsule as a reusable implementation checkpoint with red product gates.

## Architecture and authority boundaries

- Canonical state still changes only through existing reducers/validators.
- Travel visuals consume the existing authoritative `TravelOffer`; the UI does not recalculate BFS, days, satiety, or encounter RNG.
- `WorldTileDisplayFacts` exposes only visible tile identity, terrain, visibility, and known landmarks. Art never promotes a depicted
  stall, pedestrian, road, statue, or bamboo patch into a canonical POI or player action.
- `SkeletonTileVignetteContext` is an exact, derived composition bound to the same StateHash. Decorative animation is neither saved
  nor replay authority.
- Battle visuals consume one real `BattleReport + EncounterSetup`. The screen never reruns `BattleSim`; unknown events, broken refs,
  orphan hit/damage pairs, or an HP ledger that does not reconcile fail closed.
- A report `move` event has no path coordinates, so presentation only emits an abstract movement cue. Setup cells remain pre-battle
  arrangement, not evidence of canonical in-battle locomotion.

## Asset and research adoption

- Selective source: detached `codex/board-art-pb@04de5f1e5651381f4d65ac32b7fb31bfaf0bbe44`.
- Adopted: three scene backdrops, five reviewed character presentation sets, victory/defeat banners, and the abstract animation
  vocabulary. Every runtime asset is listed in `assets/AI_GENERATED_ASSETS.md`; usage and release-review boundaries are registered
  in `assets/LICENSES.md`.
- Not adopted: grid mechanics, local navigation, obstacles as cover/collision, Living Town runtime/data, NPC schedules, Lore canon,
  unreviewed assets, or whole-branch history.
- Living Town contributed only the projection principle: a closed, visibility-cropped view bound to an immutable source. No names,
  setting facts, code, or assets were copied.
- Lore/narrative material was not needed for these three authored environments and was not promoted into player/runtime authority.

## Reference frames

These PNG files are local ignored QA artifacts. They render production Controls/framebuffer from explicit shot-runner fixtures; they
are visual references, not proof of a continuous player-reachable journey.

| frame | local locator | SHA-256 |
|---|---|---|
| menu | `reports/raw/demo_v1_presentation/menu_final.png` | `639b3ee010c71443d04b87640ff14a24e22bf3b7763568b7fb5f0428f82f99f3` |
| Qinghe | `reports/raw/demo_v1_presentation/world_qinghe_final.png` | `81da39089afefb0030834dc3e0f73c05f9e32e6c5f350452f2067e9c19d4d0e4` |
| Bamboo | `reports/raw/demo_v1_presentation/world_bamboo_final.png` | `6af5a622c9b726e39c727092b977a19e83be617b2d36f29f100d45bdbc54660b` |
| Temple final layout | `reports/raw/demo_v1_presentation/world_temple_final.png` | `758e51ae9a578e364c27c4c867870e03accf9945c51fe3857b7bc952784936e5` |
| Bamboo action replay | `reports/raw/demo_v1_presentation/battle_bamboo_action.png` | `b16bf66a0236509f7f8d475ca1a745ac8a2b10a2ba5c4503a08c88b3f7dd51d7` |
| Temple result replay | `reports/raw/demo_v1_presentation/battle_temple_result.png` | `c5c1b8c63683437b2dbfee5adac9e6d5937485c2e10b3d1e2b8862febd84a481` |

## Production UI-only attempts

Each attempt started from an isolated empty save directory and used only the visible production window. The blind operator did not
read source, saves, logs, seed values, hidden identifiers, planner output, or private entrypoints; it did not inject state or switch
to a known-success seed. Raw videos are continuous desktop captures and remain ignored local artifacts.

| attempt | visible outcome | canonical receipt | video SHA-256 |
|---|---|---|---|
| A | Wrong route to Blackwind; satiety terminal before battle. | seed `1786595590065`; day 6; Blackwind; HP 120/120; satiety 0; battles 0. | `cf7381a152e83485899995eb52344831a4edca246d954cb45af5baa701f80eae` |
| B | Same decision failure after added confirmation; no battle. | seed `1786596661784`; day 6; Blackwind; HP 120/120; satiety 0; battles 0. | `057f560448bffb30bba249fa4f9514ed210b49e61acc95a4fdfd7f6954c8ed70` |
| C | Reached Temple alive, but did not identify/activate the main fight. | seed `1786597960901`; day 3; Temple; HP 120/120; satiety 40; battles 0. | `0c619298989b79b2a74144c16ec21ca2630cebb4b08764dba1de538686f2aa17` |
| D | Reached Temple and entered distinct battles; no completion/CTA/reload appeared. | seed `1786599040559`; day 3; Temple; HP 0/24; satiety 40; battles 4; record 1 win/3 losses; defeated only Bailian netter and thug B. | `d90bc75d815c2f329c76672098b4358aa4f31297cf811ee16e866115a90f7364` |

Attempt D `save.json` SHA-256 is `3dd46f02da94fa5c4925e09efd5a56c435f9b7d4797ab3db91756997b85cfa19`;
StateHash is `f9a12688cb263fa37dd704f8882c3f269c5367df16824c553a5d72cd679d1aba`. The exact defeated map contains
`npc.qinghe.bailian_netter:1` and `npc.qinghe.bailian_thug_b:1`; it contains no Jin'gang boss defeat. This receipt prevents
the visually distinct Temple battle from being misreported as slice completion.

Local attempt save artifacts:

- `%USERPROFILE%\AppData\Roaming\Godot\app_userdata\Jianghu\saves.demo_v1_20260813T122917`
- `%USERPROFILE%\AppData\Roaming\Godot\app_userdata\Jianghu\saves.demo_v1b_20260813T125004`
- `%USERPROFILE%\AppData\Roaming\Godot\app_userdata\Jianghu\saves.demo_v1c_20260813T131100`
- `%USERPROFILE%\AppData\Roaming\Godot\app_userdata\Jianghu\saves.demo_v1d_20260813T132954`

The user's original live save ring was restored after Attempt D with SHA-256:

- `save.json`: `36853f6a560ab6433131e5481b037961762cff4b737c23c5bf4fe965a1915ad3`
- `save.1.json`: `194f4b809a5c2682ec204d8f134c6c14a01d35fcac26295a733a9bccbcfec68a`
- `save.2.json`: `5964fde2a048f5fa0bc46bf3d7e08329f6c4c4668ba6fa7f9e2d4aa5bb9a79a1`

## First blocker and next product capsule

The route correction remains effective: Attempts C/D both reached the Temple on day 3 with satiety 40. The present blocker is the
player-visible action hierarchy. The operator could not reliably tell which control currently owned Return, whether a battle was an
ambient encounter or the main boss, or whether a post-battle return advanced the primary objective. The arrival banner helped but
covered too much of the map, while route/state text remained fine and crowded.

The next capsule is `DEMO-V1-USABILITY-2`: expose the current focused intent in plain text, distinguish ambient encounter from
`主线目标 · 金刚尊者`, reduce arrival-overlay obstruction, and prove click/Return parity. It must rerun one clean New Game
production path to exact completion header → persistence CTA → completed reload. No more art, route/balance tuning, Lore expansion,
or human acceptance should precede that gate.

## Verification

Final exact-tip command receipts:

- `check_gd.py`: 150 GDScript files, 0 failures.
- `check_rng.py`: 148 GDScript files, 0 violations.
- `check_lab_boundary.py`: 75 lab files, 0 violations.
- `check_content.py`: 232 content files, 0 violations.
- `check_project.py`: 10/10.
- Python `unittest discover`: 321 tests, PASS.
- Godot import: PASS.
- Focused integration after two-step-route test realignment: 155/155 tests, PASS.
- Full GUT: 74 scripts, 2543 tests, 30098 assertions, PASS; native/script crash scan PASS.
- `check_docs.py`, status freshness at threshold 0, and `git diff --check`: PASS at checkpoint commit.
