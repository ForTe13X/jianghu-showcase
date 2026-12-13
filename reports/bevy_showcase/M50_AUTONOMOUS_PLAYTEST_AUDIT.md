# M50 — Autonomous Long-Horizon Gameplay Testing & Defect-Hunter Audit

- **Date**: 2026-12-13
- **Architecture Blueprint**: [AUTONOMOUS_PLAYTESTER_ARCHITECTURE.md](../../docs/design/AUTONOMOUS_PLAYTESTER_ARCHITECTURE.md)
- **Implementation**: [playtester.rs](../../rust/crates/jianghu_sim/src/playtester.rs) (`jianghu_sim::playtester`) · CLI `-Action PlaytestM50` (`jianghu_bench --m50-playtest`)
- **Result**: **PASS — `90,000` real 60 Hz ticks in `17.61 s` (`5,110 ticks/s`), `0` defects, `det = true`, `hash = e1105b40a00b1244`, `68 / 68` Rust unit tests PASS, `0` clippy warnings**

## 1. Two-Tier Autonomous Playtesting Architecture

1. **Tier 1 (Headless Long-Horizon Simulation Defect-Hunter — Delivered in M50)**:
   - Drives real `SimWorld::step(PlayerIntent)` across **5 complementary autonomous gameplay personas** (`90,000` real 60 Hz ticks = `25` minutes of accelerated gameplay per run, `5,110 ticks/s` in release):
     - `ExplorerParkourist` (`轻功游侠`, `13,500` ticks): cross-region traversal across all 9 Song regions, *Qinggong* rooftop leaps, window breaches, warhorse mount/dismount, stairs & doorways, scout pulses.
     - `CombatMenpaiFuzzer` (`百战狂侠`, `13,500` ticks): cycles all menpai sects, 6 weapon classes, 10 menpai skills, delayed-cancel combos, ultimates, raid resets & boss engagements.
     - `ArtisanGastronomeBiopic` (`百工味圣`, `13,500` ticks): 5-stage Song gastronomy cooking, biopic progression, market trades, ore forging, inn resting, plus mid-session `SaveSnapshot` JSON serialize → deserialize → re-apply roundtrips every `2,500` ticks.
     - `SocialOutlawChaosMonkey` (`市井顽徒`, `13,500` ticks): all 13 living-world social/outlaw activities (`Eat`, `Drink`, `Steal`, `Robbery`, `Hostile`, `PickFruit`, `Humor`, etc.), multi-button fuzzing, hostile aggro & recovery.
     - `LongHorizonSoakBot` (`百年行者`, `36,000` ticks = 10 continuous minutes of 60 Hz play): rotates across all four persona behaviors continuously to expose slow memory leaks, unbounded queues, economy drift, bullwhip instability, or late-game soft-locks.
   - Evaluates **10+ live tick-by-tick Defect Oracles** (spatial bounds, vitals/gauges, action soft-lock, bounded ring/queue caps, zero-bullwhip ontology & day monotonicity, M45 autonomous living commonsense & Conatus bounds, mid-session `SaveSnapshot` JSON roundtrip integrity, indoor/tomb warhorse mount invariant, floor-level/elevation coherence, and bit-exact determinism cross-check) and emits minimized `DefectReproCapsule`s containing seed, tick, region, position, and the preceding 64-tick `PlayerIntent` ring buffer.
2. **Tier 2 (Live GPU-Rendered Autonomous Visual Patrol — Scheduled for M51)**:
   - Reuses the exact same `AutonomousPlayerBot` inside `jianghu_client` (`ShowcaseKind::AutonomousVisualPatrolM51`), pairing live gameplay driving with `track_qa.rs` + `frame_review_qa.py` CV + direct frame inspection to catch rendering, pop-in, occlusion, and UI defects in unscripted gameplay.

## 2. Three Genuine Bugs Exposed & Root-Cause Fixed on First Run!

On its very first `90,000`-tick defect hunt, M50 immediately caught **2 genuine `SimWorld` gameplay bugs** (and writing the regression test uncovered a **3rd genuine `AgentStore` edge-case panic**):

| # | Defect Caught | Failing Trigger / Repro | Root Cause | Permanent Fix |
|---|---|---|---|---|
| 1 | **`FLOOR_ELEVATION_MISMATCH`** (`EXPLORER_PARKOURIST` tick 441, `SOCIAL_OUTLAW_CHAOS` tick 881) | Leaping off a 2F/3F storey (`elevation_mm > terr_y + 1600`) left `active_building = None` while `floor_level = 1` (`elev = 3691..3909 mm`) | [sim.rs](../../rust/crates/jianghu_sim/src/sim.rs) cleared `self.player.active_building = None` while soaring mid-air without clearing `self.player.floor_level = 0`, breaking downstream indoor/floor invariants | Cleared `self.player.floor_level = 0` alongside `active_building = None` and enforced invariant `if self.player.active_building.is_none() { self.player.floor_level = 0; }` |
| 2 | **`MOUNTED_INDOOR_OR_TOMB_LEAK`** (`EXPLORER_PARKOURIST` tick 193) | Riding a warhorse onto a building threshold/courtyard apron (`pos=(-6068, 1314)`) kept `mounted_horse_idx = Some(0)` while `active_building = Some(0)` (`清河酒楼`) | [sim.rs](../../rust/crates/jianghu_sim/src/sim.rs) checked only `is_indoors || on_rooftop` (derived from `room_label_at_floor`) and ignored `active_building.is_some() || floor_level > 0 || active_tomb.active_inside` in `step()` and `toggle_warhorse_mount()` | Strengthened all three mount guards (`step()` pre-move, `step()` post-move, and `toggle_warhorse_mount()`) to forbid/dismount warhorses on `is_indoors || active_building.is_some() || floor_level > 0 || on_rooftop || active_tomb.active_inside` |
| 3 | **Small-Population `AgentStore` Panic** (`m50_regression_bugs` unit test with `population = 128`) | `AgentStore::generate` panicked at `clamp(160, 128)` and later `hit_flash[128]` out-of-bounds when `population < 160` | Canonical named NPCs across 9 Song regions grew to ~160 while `total_population.max(96)` pre-allocated only `128` slots | Raised `total_population.max(256)` and clamped `visible_crowd_target.clamp(160.min(max_t0), max_t0)` in [agents.rs](../../rust/crates/jianghu_sim/src/agents.rs) |

*(Oracle calibration note: `SimWorld.debris` is a pre-allocated fixed-capacity ring pool of `560` slots (`MAX_DEBRIS`), so `UnboundedQueueLeak` checks `debris.len() > 600 || active_debris > 560`.)*

## 3. Post-Fix 90,000-Tick Verification Results (`-Action PlaytestM50`)

| Persona | Ticks | Regions | Skills Fired | Activities | Save/Load Roundtrips | Peaks (`vfx / aud / dec / proj / log / transit`) | Defects | Final `StateHash` |
|---|---:|---:|---:|---:|---:|---|---:|---|
| `EXPLORER_PARKOURIST` (`轻功游侠`) | `13,500` | `9 / 9` | `0` | `0` | `0` | `5 / 5 / 15 / 0 / 7 / 83` | **`0`** | `2f60eca48a4caf2d` |
| `COMBAT_MENPAI_FUZZER` (`百战狂侠`) | `13,500` | `3` | `229` | `0` | `0` | `22 / 33 / 220 / 15 / 7 / 81` | **`0`** | `cc90ac52361640be` |
| `ARTISAN_GASTRONOME_BIOPIC` (`百工味圣`) | `13,500` | `7` | `0` | `0` | `5` (`0` drift) | `3 / 10 / 62 / 0 / 7 / 83` | **`0`** | `96d0b44ed1de880d` |
| `SOCIAL_OUTLAW_CHAOS` (`市井顽徒`) | `13,500` | `4` | `0` | `85` | `0` | `12 / 12 / 135 / 0 / 7 / 83` | **`0`** | `dbe27b00a115a9c9` |
| `LONG_HORIZON_SOAK` (`百年行者`) | `36,000` | `9 / 9` | `164` | `84` | `0` | `17 / 18 / 220 / 8 / 7 / 84` | **`0`** | `4f7bebba1ea95d46` |
| **Total / Determinism Cross-Check** | **`90,000`** | **`9 / 9`** | **`393`** | **`169`** | **`5`** | All strictly bounded (`0` leaks) | **`0`** | **`e1105b40a00b1244`** (`det = true`) |

- **Performance Sanity (100K Song World)**: `mean = 0.193 ms/tick`, `p50 = 0.205 ms`, `p95 = 0.217 ms`, dense SoA RAM `7.06 MiB` (`74.0 B/agent`), AVX-512/AVX2 bit-exact OK.
- **Unit & Lint Suite**: `68 / 68` Rust tests PASS (`13 jianghu_core + 45 jianghu_sim + 10 jianghu_world`, including `m50_five_persona_autonomous_playtest_exposes_zero_defects_and_is_deterministic` & `m50_regression_bugs_horse_threshold_and_airborne_floor_level_fixed`), `0` Clippy warnings (`-D warnings`).
